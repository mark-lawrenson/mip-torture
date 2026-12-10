//! Untrusted solvers as sandboxed worker processes.
//!
//! A worker is a long-lived process that speaks `protocol`. It runs under bubblewrap
//! with no network, a read-only view of the system and the toolchain, and one private
//! scratch directory in shared memory. It never sees the harness, its seeds or what
//! is known about a case. A worker that dies or misses its deadline is replaced.

use crate::protocol::{Fields, Reply, Request};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Sandbox {
    /// Without bubblewrap a worker is only a separate process with a memory limit.
    pub enabled: bool,
    /// Directories the worker may read, besides the system's.
    pub read_only: Vec<PathBuf>,
    pub memory_mb: u64,
}

impl Sandbox {
    /// Whether this host lets an unprivileged process build the sandbox.
    pub fn available() -> bool {
        let probe = ["--unshare-all", "--ro-bind", "/usr", "/usr", "--ro-bind", "/lib", "/lib", "--ro-bind", "/lib64", "/lib64"];
        Command::new("bwrap").args(probe).args(["/usr/bin/true"]).output().is_ok_and(|output| output.status.success())
    }

    fn command(&self, worker: &[String], scratch: &Path) -> Command {
        let limit = format!("--as={}", self.memory_mb * 1024 * 1024);
        if !self.enabled {
            let mut command = Command::new("prlimit");
            command.arg(limit).arg("--").args(worker).current_dir(scratch);
            return command;
        }
        let mut command = Command::new("bwrap");
        command.args(["--unshare-all", "--die-with-parent", "--new-session", "--clearenv"]);
        command.args(["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
        let system = ["/usr", "/lib", "/lib64", "/bin"].map(PathBuf::from);
        for dir in system.iter().chain(&self.read_only).filter(|dir| dir.exists()) {
            command.arg("--ro-bind").arg(dir).arg(dir);
        }
        command.arg("--bind").arg(scratch).args(["/work", "--chdir", "/work"]);
        command.args(["/usr/bin/prlimit", &limit, "--"]).args(worker);
        command
    }
}

/// What came back from one request.
#[derive(Debug)]
pub enum Raw {
    Reply {
        fields: Fields,
        seconds: f64,
    },
    /// The worker process died. Under the sandbox a signal arrives as exit code 128 + signal.
    Died {
        signal: Option<i32>,
        code: Option<i32>,
        stderr: String,
    },
    /// No reply by the deadline; the worker was killed.
    Hung {
        seconds: f64,
    },
}

pub struct Worker {
    command: Vec<String>,
    sandbox: Sandbox,
    scratch: PathBuf,
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    serial: u64,
    pub respawns: u64,
}

const MODEL_FILE: &str = "case.mps";
const STDERR_FILE: &str = "stderr.log";
static SCRATCH_SERIAL: AtomicU64 = AtomicU64::new(0);

fn start(command: &[String], sandbox: &Sandbox, scratch: &Path) -> io::Result<(Child, ChildStdin, Receiver<String>)> {
    let stderr = File::create(scratch.join(STDERR_FILE))?;
    let mut child =
        sandbox.command(command, scratch).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::from(stderr)).spawn()?;
    let stdin = child.stdin.take().ok_or_else(|| io::Error::other("worker has no stdin"))?;
    let stdout = child.stdout.take().ok_or_else(|| io::Error::other("worker has no stdout"))?;
    let (sender, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if line.map_or(true, |line| sender.send(line).is_err()) {
                break;
            }
        }
    });
    Ok((child, stdin, lines))
}

impl Worker {
    pub fn spawn(command: &[String], sandbox: &Sandbox) -> io::Result<Worker> {
        let root = if Path::new("/dev/shm").is_dir() { PathBuf::from("/dev/shm") } else { std::env::temp_dir() };
        let serial = SCRATCH_SERIAL.fetch_add(1, Ordering::Relaxed);
        let scratch = root.join(format!("mip-torture-{}-{serial}", std::process::id()));
        fs::create_dir_all(&scratch)?;
        let (child, stdin, lines) = start(command, sandbox, &scratch)?;
        Ok(Worker { command: command.to_vec(), sandbox: sandbox.clone(), scratch, child, stdin, lines, serial: 0, respawns: 0 })
    }

    /// Ends the process and starts another. `respawns` counts those the worker forced.
    pub fn renew(&mut self) -> io::Result<()> {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let (child, stdin, lines) = start(&self.command, &self.sandbox, &self.scratch)?;
        (self.child, self.stdin, self.lines) = (child, stdin, lines);
        Ok(())
    }

    fn respawn(&mut self) -> io::Result<()> {
        self.respawns += 1;
        self.renew()
    }

    /// Sends one instance and waits for the reply, at most until `deadline`. An error
    /// means the harness could not run the worker at all.
    pub fn solve(&mut self, mps: &str, options: &Fields, deadline: Duration) -> io::Result<Raw> {
        fs::write(self.scratch.join(MODEL_FILE), mps)?;
        self.serial += 1;
        let id = self.serial.to_string();
        let request = Request { id: id.clone(), path: MODEL_FILE.into(), options: options.clone() };
        let started = Instant::now();
        // A worker that already died shows up as a closed stream below.
        let _ = writeln!(self.stdin, "{}", request.encode()).and_then(|()| self.stdin.flush());
        loop {
            let left = deadline.saturating_sub(started.elapsed());
            match self.lines.recv_timeout(left) {
                // Anything that is not the reply to this request is solver chatter.
                Ok(line) => match Reply::parse(&line) {
                    Some(reply) if reply.id == id => {
                        return Ok(Raw::Reply { fields: reply.fields, seconds: started.elapsed().as_secs_f64() });
                    }
                    _ => continue,
                },
                Err(RecvTimeoutError::Timeout) => {
                    self.respawn()?;
                    return Ok(Raw::Hung { seconds: started.elapsed().as_secs_f64() });
                }
                Err(RecvTimeoutError::Disconnected) => {
                    let status = self.child.wait()?;
                    let log = fs::read(self.scratch.join(STDERR_FILE)).unwrap_or_default();
                    let stderr = String::from_utf8_lossy(&log[log.len().saturating_sub(2000)..]).into_owned();
                    let code = status.code();
                    let signal = status.signal().or(code.filter(|code| *code > 128).map(|code| code - 128));
                    self.respawn()?;
                    return Ok(Raw::Died { signal, code, stderr });
                }
            }
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.scratch);
    }
}
