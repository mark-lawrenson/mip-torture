//! Solvers under test as sandboxed worker processes.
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
    /// Executables and runtime dependencies the worker may read besides the system's.
    pub read_only: Vec<PathBuf>,
    pub memory_mb: u64,
    /// Only this worker needs room for ASan shadow memory.
    pub sanitized: Option<PathBuf>,
}

impl Sandbox {
    /// Whether this host lets an unprivileged process build the sandbox.
    pub fn available() -> bool {
        let probe = ["--unshare-all", "--ro-bind", "/usr", "/usr", "--ro-bind", "/lib", "/lib", "--ro-bind", "/lib64", "/lib64"];
        Command::new("bwrap").args(probe).args(["/usr/bin/true"]).output().is_ok_and(|output| output.status.success())
    }

    fn command(&self, worker: &[String], scratch: &Path) -> Command {
        let mut limit = format!("--as={}", self.memory_mb * 1024 * 1024);
        if !self.enabled {
            let mut command = Command::new("prlimit");
            command.arg(limit).arg("--").args(worker).current_dir(scratch);
            return command;
        }
        let mut command = Command::new("bwrap");
        command.args(["--unshare-all", "--die-with-parent", "--new-session", "--clearenv"]);
        command.args(["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
        let system = ["/usr", "/lib", "/lib64", "/bin"].map(PathBuf::from);
        for path in system.iter().filter(|dir| dir.exists()).chain(&self.read_only) {
            command.arg("--ro-bind").arg(path).arg(path);
        }
        command.arg("--bind").arg(scratch).args(["/work", "--chdir", "/work"]);
        if self.sanitized.as_ref().is_some_and(|path| worker == [path.to_string_lossy()]) {
            // ASan reserves about 20 TiB on x86-64. Have its watchdog check resident
            // memory instead. Persistent workers are stopped, so no exit-time leak scan.
            limit = format!("--as={}", 32_u64 << 40);
            command
                .args(["--setenv", "ASAN_OPTIONS"])
                .arg(format!("hard_rss_limit_mb={}:detect_leaks=0:print_legend=0", self.memory_mb));
        }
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
    /// No reply by the deadline; the worker was stopped.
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
    dead: bool,
    pub respawns: u64,
}

// Per worker, including shrinking. A solver can answer some requests between crashes.
const MAX_RESPAWNS: u64 = 16;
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
        Ok(Worker {
            command: command.to_vec(),
            sandbox: sandbox.clone(),
            scratch,
            child,
            stdin,
            lines,
            serial: 0,
            dead: false,
            respawns: 0,
        })
    }

    pub fn exhausted(&self) -> bool {
        self.dead && self.respawns >= MAX_RESPAWNS
    }

    /// Ends the process and starts another. `respawns` counts those the worker forced.
    pub fn renew(&mut self) -> io::Result<()> {
        if self.exhausted() {
            return Err(io::Error::other("worker respawn limit reached"));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let (child, stdin, lines) = start(&self.command, &self.sandbox, &self.scratch)?;
        (self.child, self.stdin, self.lines) = (child, stdin, lines);
        if self.dead {
            self.respawns += 1;
            self.dead = false;
        }
        Ok(())
    }

    /// Sends one instance and waits for the reply, at most until `deadline`. An error
    /// means the harness could not run the worker at all.
    pub fn solve(&mut self, mps: &str, options: &Fields, deadline: Duration) -> io::Result<Raw> {
        // Report the death first, even if starting its replacement will fail.
        if self.dead {
            self.renew()?;
        }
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
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    self.dead = true;
                    return Ok(Raw::Hung { seconds: started.elapsed().as_secs_f64() });
                }
                Err(RecvTimeoutError::Disconnected) => {
                    let status = self.child.wait()?;
                    let log = fs::read(self.scratch.join(STDERR_FILE)).unwrap_or_default();
                    let stderr = String::from_utf8_lossy(&log[log.len().saturating_sub(2000)..]).into_owned();
                    let code = status.code();
                    let signal = status.signal().or(code.filter(|code| *code > 128).map(|code| code - 128));
                    self.dead = true;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worker_recovers_but_cannot_restart_forever() {
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
        let script = r#"while read verb id path; do
            if grep -q crash "$path"; then echo panic >&2; exit 101; fi
            echo "done $id status=limit"
        done"#;
        let mut worker = Worker::spawn(&["sh".into(), "-c".into(), script.into()], &sandbox).unwrap();
        let mut solve = |text| worker.solve(text, &Fields::new(), Duration::from_secs(2));
        for _ in 0..16 {
            assert!(matches!(solve("crash").unwrap(), Raw::Died { code: Some(101), stderr, .. } if stderr == "panic\n"));
            assert!(matches!(solve("ok").unwrap(), Raw::Reply { .. }));
        }
        assert!(matches!(solve("crash").unwrap(), Raw::Died { code: Some(101), .. }));
        assert!(solve("ok").is_err());
        assert_eq!(worker.respawns, 16);
    }
}
