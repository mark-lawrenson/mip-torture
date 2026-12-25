//! mip-torture: a randomised correctness and speed test harness for MILP solvers.
//!
//! ```text
//! mip-torture run <battery> [--seed N] [--shard K] [--jobs J] [--seconds S] [--bank DIR] [--sanitize]
//! mip-torture bench <battery> [--seed N | --seed-from FILE] [--cases N] [--seconds S] [--jobs J] [--shift SECONDS]
//! mip-torture work <experiment.toml> --rows FILE [--reuse FILES] [--jobs J]   (LP iterations of changes: see work.rs)
//! mip-torture screen <idea> --rows FILE [--options K=V,...] [--env K=V,...]   (stops a dead idea in ten minutes: see screen.rs)
//! mip-torture certify <battery> [--seconds S] [--jobs J]   (stores an exact point next to each corpus file)
//! mip-torture import <file.mps>                     (restates a file in the strict MPS subset)
//! mip-torture permitted < names                     (prints the models of a list that any run may use)
//! mip-torture selftest
//! mip-torture judge <file.mps> [--solver NAME] [--options KEY=VALUE,...] [--bank DIR]
//! mip-torture replay <bank entry> [--solver NAME] [--sanitize]
//! mip-torture worker <kind> <solver binary>          (runs inside the sandbox)
//! mip-torture faulty <mode> <worker command...>      (runs inside the sandbox)
//! ```
//!
//! `run` and `selftest` exit with 0 when nothing failed, 1 when something did, and
//! 2 when the harness itself could not do its job.

mod bank;
mod bench;
mod case;
mod cliworker;
mod engine;
mod exact;
mod family;
mod faulty;
mod import;
mod neighbour;
mod pool;
mod protocol;
mod screen;
mod sealed;
mod transform;
mod work;

use engine::{Battery, Engine, Failure, SolverSpec};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const USAGE: &str =
    "usage: mip-torture run <battery> [--seed N] [--shard K] [--jobs J] [--seconds S] [--bank DIR] [--no-skips] [--sanitize] [--allow-unsandboxed]
       mip-torture bench <battery> [--seed N | --seed-from FILE] [--cases N | --sample N] [--seconds S] [--jobs J] [--shift SECONDS] [--diagnostics] [--track]
       mip-torture speedup [fast | long | t8 | wide | <battery>...] [--seed N | --seed-from FILE] [--jobs J] [--shift SECONDS]
                           [--effect FRACTION --share FRACTION | --rounds N] [--panel]
       mip-torture work <experiment.toml> --rows FILE [--reuse FILE,...] [--jobs J]
       mip-torture screen <idea> --rows FILE [--reuse FILE,...] [--options K=V,...] [--env K=V,...] [--base-options K=V,...]
                          [--base-env K=V,...] [--line NAME=SHARE [--threads 8]] [--round N] [--jobs J]
       mip-torture certify <battery> [--seconds S] [--jobs J]
       mip-torture import <file.mps>
       mip-torture permitted < names
       mip-torture selftest [--allow-unsandboxed]
       mip-torture judge <file.mps> [--solver NAME] [--options KEY=VALUE,...] [--bank DIR] [--allow-unsandboxed]
       mip-torture replay <bank entry> [--solver NAME] [--sanitize] [--allow-unsandboxed]
run, bench, speedup, work, screen, certify and judge refuse banned, holdout and long-wide models without --look \"<why>\", which is logged in experiments/looks.jsonl";

/// Where every use of `--look` is logged.
const LOOKS: &str = "experiments/looks.jsonl";
/// Where every use of `screen` is logged, so that its verdicts can be held against what came of the ideas.
const SCREENS: &str = "experiments/screens.jsonl";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let io = |result: std::io::Result<()>| result.map(|()| true).map_err(|error| error.to_string());
    let result = match args.first().map(String::as_str) {
        Some("worker") if args.len() == 3 => io(cliworker::run(&args[1], &args[2])),
        // `saboteur` is the earlier name, kept for older solver files.
        Some("faulty" | "saboteur") if args.len() >= 3 => io(faulty::run(&args[1], &args[2..])),
        Some("import") if args.len() == 2 => restate(&args[1]),
        Some("permitted") if args.len() == 1 => permitted(),
        Some("run" | "bench" | "speedup" | "work" | "screen" | "certify" | "selftest" | "judge" | "replay") => command(&args),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("mip-torture: {message}");
            ExitCode::from(2)
        }
    }
}

struct Context {
    toolchain: PathBuf,
    candidate: PathBuf,
    /// What a benchmark times the candidate against: `$MT_BASELINE`, or upstream.
    baseline: PathBuf,
    /// The build profile of each, from the `profile` file `toolchain/build.sh` writes
    /// beside a worker: `portable`, or `best-<id>`. A worker without one is portable.
    profiles: [String; 2],
    /// Where `{corpus}` in a battery points: `$MT_CORPUS`. No worker can see it.
    corpus: PathBuf,
    /// The solvers that are upstream as it is (`is_upstream`): the candidate without
    /// `$MT_CANDIDATE`, the baseline without `$MT_BASELINE`, and either of them when it
    /// was given a worker of `toolchain/build.sh upstream`.
    upstream: Vec<String>,
    solvers: BTreeMap<String, SolverSpec>,
    sandbox: pool::Sandbox,
    flags: BTreeMap<String, String>,
}

impl Context {
    /// A build with other flags is faster or slower for its flags, not for its change.
    fn one_profile(&self) -> Result<(), String> {
        let [candidate, baseline] = &self.profiles;
        let refused = || {
            format!("the candidate is built with profile {candidate} and the baseline with {baseline}: build both with the same MT_BUILD_PROFILE")
        };
        (candidate == baseline).then_some(()).ok_or_else(refused)
    }

    fn number(&self, flag: &str) -> Result<Option<u64>, String> {
        self.flags.get(flag).map(|text| text.parse().map_err(|_| format!("--{flag} needs a number"))).transpose()
    }
}

/// `batteries/skips.toml`: the known bugs of upstream HiGHS.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Skips {
    /// The solvers of `solvers.toml` that are upstream as it is.
    solvers: Vec<String>,
    #[serde(default)]
    skip: Vec<Skip>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Skip {
    kind: String,
    /// The release of upstream it was seen on. A skip is for that release and no other.
    upstream: String,
    /// The stored instance that shows it: `<bank>/upstream/<entry>`.
    entry: String,
    /// The bank whose `upstream/` holds the entry: the bank of the batteries that replay it.
    #[serde(default = "Skip::default_bank")]
    bank: String,
    /// The upstream solver, or solvers, it was shown on, when it is a bug of those builds
    /// alone: only a battery held against one of them gets it. Without it, every battery
    /// held against upstream does.
    #[serde(default, deserialize_with = "one_or_more")]
    solver: Vec<String>,
    /// What is known about it, for whoever fixes it.
    about: String,
    /// The commit of the fork that fixed it. Upstream still has the bug, so the skip
    /// stays, for upstream alone: any other solver must get the entry right.
    fixed: Option<String>,
}

impl Skip {
    fn default_bank() -> String {
        "bank".into()
    }
}

/// A name, or a list of names.
fn one_or_more<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Names {
        One(String),
        More(Vec<String>),
    }
    Ok(match Names::deserialize(deserializer)? {
        Names::One(name) => vec![name],
        Names::More(names) => names,
    })
}

impl Skips {
    /// A skip that names no stored instance of its kind is a belief, and is refused.
    fn shown(&self, root: &Path) -> Result<(), String> {
        for skip in &self.skip {
            let entry = bank::load(&root.join(&skip.bank).join(UPSTREAM).join(&skip.entry))?;
            let said = !skip.about.trim().is_empty() && skip.fixed.as_ref().is_none_or(|commit| !commit.trim().is_empty());
            if entry.failure.kind != skip.kind || !said {
                return Err(format!("skips.toml: {} must be a stored {} and say what is known about it", skip.entry, skip.kind));
            }
        }
        Ok(())
    }

    /// The commit that fixed the bug a stored entry shows, if a skip says so.
    fn fixed(&self, entry: &str) -> Option<&str> {
        self.skip.iter().find(|skip| skip.entry == entry).and_then(|skip| skip.fixed.as_deref())
    }

    /// The solver a battery is held against, if that is upstream.
    fn against<'a>(&self, battery: &'a Battery) -> Option<&'a String> {
        battery.baseline.as_ref().or(battery.solvers.first()).filter(|solver| self.solvers.contains(solver))
    }

    /// The kinds a battery skips, and the kinds it knows as fixed: those of the skips
    /// for the release `pinned`, if the battery is held against upstream by its
    /// baseline or, as a benchmark is, by its first solver. A skip that is fixed is
    /// one like any other for the `control`, a battery of upstream alone, which still
    /// has the bug. For any other battery its kind is skipped only while another skip
    /// that is not fixed names it.
    fn kinds(&self, battery: &Battery, pinned: &str, control: bool) -> (Vec<String>, Vec<String>) {
        let against = self.against(battery);
        if against.is_none() {
            return (Vec::new(), Vec::new());
        }
        // A skip is for the batteries that replay its entry.
        let bank = battery.bank.as_deref().unwrap_or("bank");
        let seen = || {
            self.skip
                .iter()
                .filter(|skip| skip.upstream == pinned && skip.bank == bank)
                .filter(|skip| skip.solver.is_empty() || against.is_some_and(|name| skip.solver.contains(name)))
        };
        let skipped: BTreeSet<&String> = seen().filter(|skip| control || skip.fixed.is_none()).map(|skip| &skip.kind).collect();
        let fixed: BTreeSet<&String> = seen().map(|skip| &skip.kind).filter(|kind| !skipped.contains(kind)).collect();
        (skipped.into_iter().cloned().collect(), fixed.into_iter().cloned().collect())
    }
}

impl Context {
    /// A battery by its name in `batteries/`, or by the path of its file.
    fn battery(&self, name: &str) -> Result<Battery, String> {
        let path = if name.ends_with(".toml") { PathBuf::from(name) } else { PathBuf::from(format!("batteries/{name}.toml")) };
        let mut battery: Battery = parse(&path)?;
        battery.diagnostics = self.flags.contains_key("diagnostics");
        battery.track = self.flags.contains_key("track");
        battery.look = self.flags.contains_key("look");
        if let Some(dir) = &mut battery.corpus {
            *dir = dir.replace("{corpus}", &self.corpus.to_string_lossy());
        }
        if let Some(skips) = self.skips()? {
            // The release the toolchain's HiGHS is, which `toolchain/build.sh` wrote down.
            let pinned = std::fs::read_to_string(self.toolchain.join("shim/version")).unwrap_or_default();
            let (skipped, fixed) = skips.kinds(&battery, pinned.trim(), self.control(&skips, &battery));
            battery.skip.extend(skipped);
            battery.fixed.extend(fixed);
            // No list says which optima upstream loses: it is asked each time.
            if skips.against(&battery).is_some() {
                battery.skip.push(engine::LOST_OPTIMUM.into());
            }
        }
        Ok(battery)
    }

    /// The known bugs of upstream, or nothing with `--no-skips`.
    fn skips(&self) -> Result<Option<Skips>, String> {
        if self.flags.contains_key("no-skips") {
            return Ok(None);
        }
        let mut skips: Skips = parse(Path::new("batteries/skips.toml"))?;
        skips.shown(Path::new(""))?;
        skips.solvers.extend(self.upstream.iter().cloned());
        Ok(Some(skips))
    }

    /// Whether every solver of the battery is upstream itself: one that the skips name
    /// as such, or the candidate or the baseline when no other was given.
    fn control(&self, skips: &Skips, battery: &Battery) -> bool {
        battery.solvers.iter().all(|name| skips.solvers.contains(name))
    }

    /// Which job of how many this process is; alone, it is the first of one.
    fn job(&self) -> Result<(u64, u64), String> {
        Ok((self.number("job")?.unwrap_or(0), self.number("of")?.unwrap_or(1)))
    }
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn parse<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    toml::from_str(&read(path)?).map_err(|error| format!("{}: {error}", path.display()))
}

/// Prints a file from the wild as strict MPS text, which is then the instance.
fn restate(path: &str) -> Result<bool, String> {
    let instance = import::read(&read(Path::new(path))?).map_err(|reason| format!("{path}: {reason}"))?;
    print!("{}", mt_kernel::mps::write(&instance)?);
    Ok(true)
}

/// Prints the models of the list on standard input that are not sealed, for a script that downloads them.
fn permitted() -> Result<bool, String> {
    let list = std::io::read_to_string(std::io::stdin()).map_err(|error| error.to_string())?;
    for name in sealed::permitted(&list) {
        println!("{name}");
    }
    Ok(true)
}

fn command(args: &[String]) -> Result<bool, String> {
    let mut positional = Vec::new();
    let mut flags = BTreeMap::new();
    let mut rest = args[1..].iter();
    while let Some(arg) = rest.next() {
        match arg.strip_prefix("--") {
            Some(flag @ ("allow-unsandboxed" | "no-replay" | "no-skips" | "sanitize" | "diagnostics" | "panel" | "track")) => {
                drop(flags.insert(flag.to_string(), String::new()))
            }
            Some(flag) => drop(flags.insert(flag.to_string(), rest.next().ok_or(USAGE)?.clone())),
            None => positional.push(arg.as_str()),
        }
    }
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let toolchain = std::env::var_os("MT_TOOLCHAIN").map_or(home.join(".cache/mip-torture"), PathBuf::from);
    let shim = toolchain.join("shim/highs-shim");
    let given = |variable: &str, what: &str| {
        let worker = std::env::var_os(variable).map_or(shim.clone(), PathBuf::from);
        worker.canonicalize().map_err(|error| format!("the {what} {}: {error}", worker.display()))
    };
    // The solver under test. Without $MT_CANDIDATE it is upstream itself, which is the control.
    let sanitize = flags.contains_key("sanitize");
    let candidate = if sanitize {
        if !matches!(args[0].as_str(), "run" | "replay") {
            return Err("--sanitize is only for run and replay".into());
        }
        let worker = std::env::var_os("MT_SANITIZED").ok_or("set MT_SANITIZED with toolchain/build.sh sanitize")?;
        PathBuf::from(worker).canonicalize().map_err(|error| format!("the sanitized candidate: {error}"))?
    } else {
        given("MT_CANDIDATE", "candidate")?
    };
    // What a benchmark times it against. Without $MT_BASELINE that is upstream.
    let baseline = given("MT_BASELINE", "baseline")?;
    let corpus = std::env::var_os("MT_CORPUS").map_or(home.join(".local/share/mip-torture/corpus"), PathBuf::from);
    let mut solvers: BTreeMap<String, SolverSpec> = parse(Path::new("batteries/solvers.toml"))?;
    // Mount executables, not their parents: a worker may sit beside seeds or a bank.
    let mut read_only = vec![exe.clone(), candidate.clone(), baseline.clone()];
    for path in [&candidate, &baseline] {
        if !path.is_file() {
            return Err(format!("expected a worker file: {}", path.display()));
        }
    }
    // HiPO workers find the pinned threaded OpenBLAS through RUNPATH; its directory holds only the library.
    if let Ok(entries) = std::fs::read_dir(&toolchain) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("openblas-") && name.ends_with("-pthread") {
                read_only.push(entry.path().join("lib"));
            }
        }
    }
    for part in solvers.values_mut().flat_map(|spec| &mut spec.command) {
        if let Some(binary) = part.strip_prefix("{toolchain}/") {
            read_only.push(toolchain.join(binary));
            // The old HiGHS wheels load shared libraries relative to bin/highs.
            if let Some(release) = binary.strip_prefix("old/").and_then(|s| s.strip_suffix("/bin/highs")) {
                let root = toolchain.join("old").join(release);
                read_only.extend([root.join("lib"), root.join("lib64")]);
            }
        }
        *part = part
            .replace("{toolchain}", &toolchain.to_string_lossy())
            .replace("{self}", &exe.to_string_lossy())
            .replace("{candidate}", &candidate.to_string_lossy())
            .replace("{baseline}", &baseline.to_string_lossy());
    }
    let enabled = pool::Sandbox::available();
    if sanitize && !enabled {
        return Err("--sanitize requires the bubblewrap sandbox".into());
    }
    if !enabled && !flags.contains_key("allow-unsandboxed") {
        return Err("this host cannot build the bubblewrap sandbox; pass --allow-unsandboxed to run solvers without it".into());
    }
    read_only.sort();
    read_only.dedup();
    read_only.retain(|path| path.exists());
    let shim = shim.canonicalize().unwrap_or_default();
    if sanitize && (candidate == shim || candidate == baseline) {
        return Err("MT_SANITIZED must be a separate build from upstream and the baseline".into());
    }
    let upstream = solvers.iter().filter(|(_, spec)| is_upstream(spec, &shim)).map(|(name, _)| name.clone()).collect();
    // A run counts how far its instances get into the solver under test (`engine::Reach`). The
    // sanitized worker is told by its command, which therefore stays as it is.
    if args[0] == "run" && !sanitize {
        for spec in solvers.values_mut().filter(|spec| spec.command == [candidate.to_string_lossy()]) {
            spec.command.splice(..0, ["/usr/bin/env".into(), "MT_WORK_COUNTERS=1".into()]);
        }
    }
    if flags.contains_key("sample") && args[0] != "bench" {
        return Err("--sample is for bench only; speedup needs the full battery".into());
    }
    if flags.contains_key("diagnostics") {
        if args[0] != "bench" {
            return Err("--diagnostics is for bench only; keep instrumented runs out of speedup".into());
        }
        // Set this inside the sandbox. Old workers see the same request as before.
        for spec in solvers.values_mut() {
            spec.command.splice(..0, ["/usr/bin/env".into(), "MT_WORK_COUNTERS=1".into()]);
        }
    }
    // The tracking reading of the panel: the shim reports its primal-dual integral and
    // the falls of its gap. It installs a callback for that, so a verdict never asks.
    if flags.contains_key("track") {
        if args[0] != "bench" {
            return Err("--track is for bench, and for the panel of speedup; keep it out of verdicts".into());
        }
        for spec in solvers.values_mut() {
            spec.command.splice(..0, ["/usr/bin/env".into(), "MT_TRACK_GAP=1".into()]);
        }
    }
    let sandbox = pool::Sandbox { enabled, read_only, memory_mb: 4096, sanitized: sanitize.then(|| candidate.clone()) };
    let profile = |worker: &Path| {
        let file = worker.parent().map(|dir| dir.join("profile"));
        file.and_then(|file| std::fs::read_to_string(file).ok()).map_or("portable".to_string(), |text| text.trim().to_string())
    };
    let profiles = [profile(&candidate), profile(&baseline)];
    // The one verdict the long-wide models are kept for is a reason to read them, and is logged.
    if args[0] == "speedup" && positional == ["wide"] {
        flags.entry("look".to_string()).or_insert("the verdict of speedup wide".to_string());
    }
    let context = Context { toolchain, candidate, baseline, profiles, corpus, upstream, solvers, sandbox, flags };
    let looked = || match context.flags.get("look") {
        Some(why) if !context.flags.contains_key("job") => look(&context, args, why),
        _ => Ok(()),
    };
    // `speedup` can still refuse to run, and logs its look once it knows that it will.
    if args[0] != "speedup" {
        looked()?;
    }
    match (args[0].as_str(), positional.as_slice()) {
        ("run", [battery]) => run(&context, battery),
        ("bench", [battery]) => {
            let track = context.flags.contains_key("track");
            Ok(benchmark(&context, battery, seed(&context, None)?, 0, Some(bench::SURE), track, &mut Vec::new())?.0)
        }
        ("speedup", batteries) => speedup(&context, batteries, looked),
        ("work", [experiment]) => count_work(&context, Path::new(experiment)),
        ("screen", [idea]) => screen(&context, idea),
        ("certify", [battery]) => certify(&context, battery),
        ("selftest", []) => selftest(&context),
        ("judge", [file]) => judge(&context, Path::new(file)),
        ("replay", [entry]) => replay(&context, Path::new(entry)),
        _ => Err(USAGE.to_string()),
    }
}

/// Whether a solver is upstream as it is: the toolchain's own shim, or a worker that
/// `toolchain/build.sh upstream` built from the same release, such as its `best` build.
fn is_upstream(spec: &SolverSpec, shim: &Path) -> bool {
    let [command] = spec.command.as_slice() else { return false };
    let release = |file: PathBuf| std::fs::read_to_string(file).ok().map(|text| text.trim().to_string());
    let pinned = release(shim.with_file_name("version")).filter(|pinned| !pinned.is_empty());
    Path::new(command) == shim || (pinned.is_some() && release(Path::new(command).with_file_name("upstream")) == pinned)
}

/// Writes a look at sealed models down before it is taken, in the log and in the output:
/// one that fails half way was still a look.
fn look(context: &Context, args: &[String], why: &str) -> Result<(), String> {
    if why.trim().is_empty() || why.starts_with("--") {
        return Err("--look needs the reason for it".into());
    }
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let worker = |path: &Path| {
        let digest = fingerprint(&path.to_string_lossy())?;
        Ok::<_, String>(json!({"path": path, "digest": format!("{digest:016x}")}))
    };
    let line = json!({"event": "look", "unix_seconds": seconds, "why": why, "command": args,
                      "candidate": worker(&context.candidate)?, "baseline": worker(&context.baseline)?});
    append(LOOKS, &line.to_string())?;
    println!("{line}");
    Ok(())
}

/// Adds text to a log of the repository. On a server without the repository the log starts there.
fn append(path: &str, text: &str) -> Result<(), String> {
    let folder = Path::new(path).parent().map_or(Ok(()), std::fs::create_dir_all);
    let log = folder.and_then(|()| OpenOptions::new().create(true).append(true).open(path));
    log.and_then(|mut log| log.write_all(format!("{text}\n").as_bytes())).map_err(|error| format!("{path}: {error}"))
}

/// The seed of one Hegel run: a pure function of the master seed, the shard, the job
/// and the round, so machines and processes never repeat each other's work.
fn mix(seed: u64, words: [u64; 3]) -> u64 {
    let mut state = seed;
    for word in words {
        state = (state ^ word).wrapping_add(0x9e37_79b9_7f4a_7c15);
        state = (state ^ (state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        state = (state ^ (state >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        state ^= state >> 31;
    }
    state
}

fn kinds(found: &[mt_kernel::rules::Finding]) -> Vec<&'static str> {
    found.iter().map(|finding| finding.kind).collect()
}

fn summary(engine: &Engine, seconds: f64) -> Value {
    let stats = &engine.stats;
    json!({
        "cases": stats.cases,
        "distinct_texts": stats.texts.len(),
        "runs": stats.runs,
        "reference_calls": stats.reference_calls,
        "searches": stats.searches,
        "polished": stats.polished,
        "settled": stats.settled,
        "open": stats.open,
        "respawns": engine.respawns(),
        "seconds": (seconds * 10.0).round() / 10.0,
        "cases_per_second": (stats.cases as f64 / seconds.max(1e-9)).round(),
        "findings_seen": stats.kinds,
        "findings_during_shrinking": stats.shrink_kinds,
        "findings_by_solver": stats.by_solver,
        "skips": engine.skips(),
        "skipped": stats.skipped,
        "first_of_each_kind": stats.examples,
        "no_answer": stats.answers,
        "finish": stats.answers.finishes.json(),
        "reach": stats.reach,
    })
}

/// Why a run that found nothing did not test what it was asked to, if it did not: no case
/// was drawn and none replayed, or time ran out before every file of a corpus was taken.
fn untested(battery: &Battery, line: &Value) -> Option<String> {
    let count = |value: &Value| value.as_u64().unwrap_or(0);
    if count(&line["failures"]) > 0 {
        return None;
    }
    if count(&line["cases"]) + count(&line["replayed"]) == 0 {
        return Some("no case was tested and none replayed".into());
    }
    // Each job takes its share of the files, rounded up.
    let share = count(&line["corpus"]["files"]).div_ceil(count(&line["jobs"]).max(1)) * battery.passes;
    let (taken, all) = (count(&line["corpus_taken"]), share * count(&line["jobs"]));
    (battery.families.is_empty() && taken < all)
        .then(|| format!("time ran out after {taken} of {all} turns of the corpus: give it more --seconds"))
}

/// The counts of `engine::Answers` with the two rates they are for, or null for a battery
/// that does not compare them.
fn no_answer(counts: &Value) -> Value {
    let count = |key: &str| counts[key].as_u64().unwrap_or(0);
    if count("runs") == 0 {
        return Value::Null;
    }
    let rate = |key: &str| (count(key) as f64 * 1e6 / count("runs") as f64).round() / 100.0;
    let mut line = counts.clone();
    line["per_10000"] = json!({"solvers": rate("solvers"), "baseline": rate("baseline")});
    line
}

/// What a battery's corpus holds: its files, how many have a proven bound, and the ones left out.
fn corpus(engine: &Engine) -> Value {
    let (files, proven, _, refused) = engine.corpus();
    let refused: BTreeMap<&str, &str> = refused.iter().map(|(name, reason)| (name.as_str(), reason.as_str())).collect();
    json!({"files": files, "proven": proven, "refused": refused})
}

fn run(context: &Context, name: &str) -> Result<bool, String> {
    let battery = context.battery(name)?;
    let seconds = context.number("seconds")?.unwrap_or(battery.seconds);
    let clock = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos() as u64);
    let seed = context.number("seed")?.unwrap_or(clock);
    let shard = context.number("shard")?.unwrap_or(0);
    let job = context.number("job")?;
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u64);
    let jobs = match context.number("jobs")?.unwrap_or(battery.jobs) {
        0 => cores,
        jobs => jobs,
    };
    // The failures of a battery with a corpus stay with the corpus, out of the repository.
    let bank = match (context.flags.get("bank"), &battery.corpus) {
        (Some(bank), _) => PathBuf::from(bank),
        (None, Some(corpus)) => Path::new(corpus).join("bank"),
        (None, None) => PathBuf::from(battery.bank.as_deref().unwrap_or("bank")),
    };
    let mut engine = Engine::new(battery.clone(), &context.solvers, &context.sandbox)?;
    // Without a point `fix` changes nothing and no answer meets a proof, so a pass would say little.
    let (files, proven, ..) = engine.corpus();
    if files > 0 && proven == 0 && battery.neighbours.iter().any(|name| name == "fix") {
        return Err(format!(
            "none of the {files} corpus files of {name} has a stored point, which `fix` needs: run `mip-torture certify {name}` first"
        ));
    }
    let (mut failures, mut replayed) = (0, 0);

    // The regression bank goes first: every stored instance, on every solver of the battery.
    // Those under `upstream/` are of bugs upstream has, and only they can be skipped. One
    // that the fork has fixed is skipped for upstream itself and for nobody else.
    // A battery with `regressions` skips what upstream gets as wrong here too.
    let skips = context.skips()?;
    let control = skips.as_ref().is_some_and(|skips| context.control(skips, &battery));
    let upstream = bank.join(UPSTREAM);
    let stored = if context.flags.contains_key("no-replay") { Vec::new() } else { bank::entries(&bank) };
    let known = if context.flags.contains_key("no-replay") { Vec::new() } else { bank::entries(&upstream) };
    'replays: for (dir, known) in stored.into_iter().map(|dir| (dir, false)).chain(known.into_iter().map(|dir| (dir, true))) {
        let entry = bank::load(&dir)?;
        replayed += 1;
        let fixed = skips.as_ref().and_then(|skips| skips.fixed(&entry.id)).filter(|_| known);
        let skippable = battery.regressions || known && (control || fixed.is_none());
        for solver in engine.solver_names() {
            let options = engine.replay_options(&solver, &entry.failure.options);
            let found = engine.check_open(&entry.failure.text, &solver, &options, &entry.failure.certificates, skippable)?;
            let all: Vec<&str> = found.iter().map(|(finding, _)| finding.kind).collect();
            let skipped: Vec<&str> = found.iter().filter(|(_, skipped)| *skipped).map(|(finding, _)| finding.kind).collect();
            let fails = found.iter().any(|(finding, skipped)| battery.fails(finding.kind) && !skipped) && !entry.quarantined;
            failures += u64::from(fails);
            let mut line = json!({"event": "replay", "id": entry.id, "solver": solver, "kinds": all,
                                  "quarantined": entry.quarantined, "fails": fails});
            if known {
                line["upstream"] = json!(true);
                line["skipped"] = json!(skipped);
                // Whether the solver still does what the entry was stored for.
                line["reproduced"] = json!(all.contains(&entry.failure.kind.as_str()));
                line["fixed"] = json!(fixed);
            }
            println!("{line}");
            if engine.exhausted() {
                break 'replays;
            }
        }
    }

    if replayed == 0 && !context.flags.contains_key("no-replay") {
        eprintln!("mip-torture: {} holds no stored failure, so none was replayed", bank.display());
    }

    // The counts of a run are of its generated cases.
    engine.stats = engine::Stats::default();
    if job.is_none() && jobs > 1 && !engine.exhausted() {
        drop(engine);
        return fan_out(context, name, &battery, seed, shard, jobs, seconds, &bank, [failures, replayed]);
    }
    let (job, of) = context.job()?;
    engine.deal(seed, job, of);
    let started = Instant::now();
    let mut round = 0;
    let until = started + Duration::from_secs(seconds);
    while Instant::now() < until && !engine.dealt() && !engine.exhausted() {
        let primary = engine.run_cases(mix(seed, [shard, job, round]), battery.cases_per_round, Some(until));
        for failure in primary.into_iter().chain(engine.take_incidental_crashes()) {
            failures += 1;
            engine.mark_reported(&failure);
            let mut extra = vec![
                ("battery", json!(name)),
                ("seed", json!(seed)),
                ("shard", json!(shard)),
                ("job", json!(job)),
                ("round", json!(round)),
                ("sandboxed", json!(context.sandbox.enabled)),
            ];
            if let Some(worker) = &context.sandbox.sanitized {
                extra.push(("sanitized", json!(worker)));
            }
            let mut line = bank::verdict(&failure, &extra);
            line["event"] = json!("failure");
            // A failure of the harness itself has no instance to keep.
            if !failure.text.is_empty() {
                line["dir"] = json!(bank::store(&bank, &failure, &extra)?);
            }
            println!("{line}");
        }
        // What was skipped is kept too, with the instances of upstream's bugs: a skip
        // that nobody can run again is a belief.
        for skipped in engine.take_skipped() {
            let extra =
                [("battery", json!(name)), ("seed", json!(seed)), ("skipped", json!(battery.baseline)), ("round", json!(round))];
            let mut line = bank::verdict(&skipped, &extra);
            line["event"] = json!("skipped");
            line["dir"] = json!(bank::store(&upstream, &skipped, &extra)?);
            println!("{line}");
        }
        round += 1;
    }
    if engine.exhausted() {
        if failures == 0 {
            return Err("worker respawn limit reached before the run finished".into());
        }
        eprintln!("stopping job {job}: worker respawn limit reached");
    }
    let mut line = summary(&engine, started.elapsed().as_secs_f64());
    line["event"] = json!("summary");
    line["battery"] = json!(name);
    line["seed"] = json!(seed);
    line["shard"] = json!(shard);
    line["jobs"] = json!(1);
    line["rounds"] = json!(round);
    line["failures"] = json!(failures);
    line["replayed"] = json!(replayed);
    line["sandboxed"] = json!(context.sandbox.enabled);
    line["candidate"] = json!(context.candidate);
    if battery.corpus.is_some() {
        line["corpus"] = corpus(&engine);
        line["corpus_taken"] = json!(engine.corpus().2);
    }
    line["no_answer"] = no_answer(&line["no_answer"]);
    // One of several jobs reports to the process that started it, which prints the total.
    let alone = !context.flags.contains_key("job");
    line["event"] = json!(if alone { "summary" } else { "job-summary" });
    if !alone {
        // Jobs can draw the same text, so their counts do not add up.
        line["texts"] = json!(engine.stats.texts);
    }
    println!("{line}");
    match untested(&battery, &line).filter(|_| alone) {
        Some(reason) => Err(reason),
        None => Ok(failures == 0),
    }
}

/// Runs this program again once per job, each with its own `--job`, so that a job is
/// exactly a single-process run. Lines a job prints are passed on as they come,
/// except those of the `kept` events, which are returned per job.
///
/// With `held`, each job is held on `each` of those processors in turn, and its
/// workers with it.
fn spawn_jobs(
    context: &Context,
    args: &[String],
    jobs: u64,
    kept: &'static [&'static str],
    held: &[usize],
    each: usize,
) -> Result<Vec<Vec<Value>>, String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut children = Vec::new();
    for job in 0..jobs {
        let mut command = match held.chunks(each.max(1)).nth(job as usize) {
            Some(processors) => {
                let list: Vec<String> = processors.iter().map(usize::to_string).collect();
                let mut command = Command::new("taskset");
                command.args(["-c", &list.join(",")]).arg(&exe);
                command
            }
            None => Command::new(&exe),
        };
        command.args(args).args(["--job", &job.to_string(), "--of", &jobs.to_string(), "--jobs", "1"]);
        for flag in ["allow-unsandboxed", "no-skips", "sanitize", "diagnostics"] {
            if context.flags.contains_key(flag) {
                command.arg(format!("--{flag}"));
            }
        }
        if let Some(why) = context.flags.get("look") {
            command.args(["--look", why]);
        }
        let mut child = command.stdout(Stdio::piped()).spawn().map_err(|error| format!("cannot start job {job}: {error}"))?;
        let stdout = child.stdout.take().ok_or("a job has no output")?;
        let reader = std::thread::spawn(move || {
            let mut lines = Vec::new();
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                match serde_json::from_str::<Value>(&line) {
                    Ok(value) if kept.iter().any(|event| value["event"] == *event) => lines.push(value),
                    _ => println!("{line}"),
                }
            }
            lines
        });
        children.push((job, child, reader));
    }
    let mut out = Vec::new();
    for (job, mut child, reader) in children {
        let status = child.wait().map_err(|error| error.to_string())?;
        let lines = reader.join().map_err(|_| format!("the output of job {job} could not be read"))?;
        if !matches!(status.code(), Some(0 | 1)) {
            return Err(format!("job {job} did not finish ({status})"));
        }
        out.push(lines);
    }
    Ok(out)
}

/// Runs randomised cases with one process per job and adds up what they report.
#[allow(clippy::too_many_arguments)]
fn fan_out(
    context: &Context,
    name: &str,
    battery: &Battery,
    seed: u64,
    shard: u64,
    jobs: u64,
    seconds: u64,
    bank: &Path,
    [replay_failures, replayed]: [u64; 2],
) -> Result<bool, String> {
    let started = Instant::now();
    let mut args: Vec<String> = ["run", name, "--no-replay", "--bank"].map(String::from).to_vec();
    args.push(bank.to_string_lossy().into_owned());
    for (flag, value) in [("seed", seed), ("shard", shard), ("seconds", seconds)] {
        args.extend([format!("--{flag}"), value.to_string()]);
    }
    let reports = spawn_jobs(context, &args, jobs, &["job-summary"], &[], 1)?;
    let mut total = json!({"event": "summary", "battery": name, "seed": seed, "shard": shard, "jobs": jobs,
                           "sandboxed": context.sandbox.enabled, "findings_seen": {}, "findings_by_solver": {},
                           "findings_during_shrinking": {}, "skipped": {}, "first_of_each_kind": {}});
    let mut failures = replay_failures;
    let mut finishes = bench::Finishes::default();
    let mut texts = BTreeSet::new();
    for (job, report) in reports.into_iter().enumerate() {
        let Some(summary) = report.into_iter().next_back() else {
            return Err(format!("job {job} did not report"));
        };
        failures += summary["failures"].as_u64().unwrap_or(0);
        for key in ["cases", "runs", "reference_calls", "searches", "polished", "settled", "open", "respawns", "rounds"] {
            total[key] = json!(total[key].as_u64().unwrap_or(0) + summary[key].as_u64().unwrap_or(0));
        }
        texts.extend(summary["texts"].as_array().into_iter().flatten().filter_map(Value::as_u64));
        if !summary["corpus"].is_null() {
            total["corpus"] = summary["corpus"].clone();
            total["corpus_taken"] =
                json!(total["corpus_taken"].as_u64().unwrap_or(0) + summary["corpus_taken"].as_u64().unwrap_or(0));
        }
        for counts in ["findings_seen", "findings_during_shrinking", "skipped"] {
            for (kind, count) in summary[counts].as_object().into_iter().flatten() {
                let seen = &mut total[counts][kind];
                *seen = json!(seen.as_u64().unwrap_or(0) + count.as_u64().unwrap_or(0));
            }
        }
        for (key, count) in summary["no_answer"].as_object().into_iter().flatten().filter(|(_, count)| count.is_u64()) {
            total["no_answer"][key] = json!(total["no_answer"][key].as_u64().unwrap_or(0) + count.as_u64().unwrap_or(0));
        }
        for (key, count) in summary["reach"].as_object().into_iter().flatten() {
            total["reach"][key] = json!(total["reach"][key].as_u64().unwrap_or(0) + count.as_u64().unwrap_or(0));
        }
        finishes.add(&summary["finish"]);
        total["skips"] = summary["skips"].clone();
        for (solver, counts) in summary["findings_by_solver"].as_object().into_iter().flatten() {
            for (kind, count) in counts.as_object().into_iter().flatten() {
                let seen = &mut total["findings_by_solver"][solver][kind];
                *seen = json!(seen.as_u64().unwrap_or(0) + count.as_u64().unwrap_or(0));
            }
        }
        for (kind, example) in summary["first_of_each_kind"].as_object().into_iter().flatten() {
            if total["first_of_each_kind"][kind].is_null() {
                total["first_of_each_kind"][kind] = example.clone();
            }
        }
    }
    let elapsed = started.elapsed().as_secs_f64();
    total["distinct_texts"] = json!(texts.len());
    total["seconds"] = json!((elapsed * 10.0).round() / 10.0);
    total["cases_per_second"] = json!((total["cases"].as_u64().unwrap_or(0) as f64 / elapsed.max(1e-9)).round());
    total["no_answer"] = no_answer(&total["no_answer"]);
    total["finish"] = finishes.json();
    total["failures"] = json!(failures);
    total["replayed"] = json!(replayed);
    total["candidate"] = json!(context.candidate);
    println!("{total}");
    untested(battery, &total).map_or(Ok(failures == 0), Err)
}

/// The numbers of a list as Linux writes one: "0-3,8" is 0, 1, 2, 3, 8.
fn listed(text: &str) -> Vec<usize> {
    let range = |part: &str| {
        let (first, last) = part.split_once('-').unwrap_or((part, part));
        Some(first.trim().parse::<usize>().ok()?..=last.trim().parse::<usize>().ok()?)
    };
    text.trim().split(',').filter_map(range).flatten().collect()
}

/// Processors in the order jobs are given them: the first thread of every core, then
/// the others, so that two jobs share a core only when there are more jobs than cores.
/// `siblings` are the threads of the core a processor is on.
fn cores_first(allowed: &[usize], siblings: impl Fn(usize) -> Vec<usize>) -> Vec<usize> {
    let first = |processor: &usize| siblings(*processor).iter().filter(|other| allowed.contains(other)).min() == Some(processor);
    let (mut order, rest): (Vec<usize>, Vec<usize>) = allowed.iter().copied().partition(first);
    order.extend(rest);
    order
}

/// The processors the jobs of a benchmark are held on, `each` per job. Two processes that
/// take turns can sit on two processors for a whole run, and one processor can be the
/// slower for all of it: the thread next to a busy one, or one the host gives less of.
/// That reads as a difference between two solvers that are the same. A job held on one
/// processor runs both solvers of every pair there. Empty where this cannot be done:
/// the jobs then run where the scheduler puts them, and the output says so.
/// The files are the locks of `take`: the processors are this benchmark's while they live.
fn processors(jobs: u64, each: u64) -> Result<(Vec<usize>, Vec<Held>), String> {
    let read = |path: String| std::fs::read_to_string(path).unwrap_or_default();
    let status = read("/proc/self/status".into());
    let allowed = status.lines().find_map(|line| line.strip_prefix("Cpus_allowed_list:")).map(listed).unwrap_or_default();
    if !allowed.is_empty() && jobs * each > allowed.len() as u64 {
        return Err(format!(
            "--jobs {jobs} of {each} processors each exceeds the number of allowed processors ({})",
            allowed.len()
        ));
    }
    let siblings = |processor| listed(&read(format!("/sys/devices/system/cpu/cpu{processor}/topology/thread_siblings_list")));
    let order = cores_first(&allowed, siblings);
    let holds = |processor: &usize| {
        let probe = Command::new("taskset").args(["-c", &processor.to_string(), "true"]).output();
        probe.is_ok_and(|output| output.status.success())
    };
    if order.first().is_some_and(holds) {
        take(&order, (jobs * each) as usize, &std::env::temp_dir())
    } else {
        Ok((Vec::new(), Vec::new()))
    }
}

/// The lock on a processor. It is given back by name and not by closing the file: a child
/// that another thread has just forked holds a copy of the file until it runs its program,
/// and the lock would last as long as that copy.
struct Held(File);

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

/// The first `wanted` processors of `order` that no other benchmark on this machine
/// holds. Two benchmarks on one processor take turns on it, and each times the
/// other's work as its own: three sweeps of one job each all sat on processor 0, and
/// the same instances gave ratios 0.06 apart. A lock on a file in `locks` says a
/// processor is taken, and it ends with the process that has it. With too few left
/// the benchmark is refused: it is not timed on a processor it shares.
fn take(order: &[usize], wanted: usize, locks: &Path) -> Result<(Vec<usize>, Vec<Held>), String> {
    let (mut taken, mut held) = (Vec::new(), Vec::new());
    for processor in order {
        if taken.len() == wanted {
            break;
        }
        let path = locks.join(format!("mip-torture-processor-{processor}"));
        // A file of another user's benchmark can still be locked when it can only be read.
        let file =
            OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&path).or_else(|_| File::open(&path));
        match file.as_ref().map(File::try_lock) {
            Ok(Err(TryLockError::WouldBlock)) => continue,
            Ok(Ok(())) => held.extend(file.map(Held)),
            // Where nothing can be locked, nothing says the processor is taken.
            _ => {}
        }
        taken.push(*processor);
    }
    if taken.len() < wanted {
        return Err(format!(
            "another benchmark on this machine holds processors: {} of {} are free, and this one needs {wanted}",
            taken.len(),
            order.len()
        ));
    }
    Ok((taken, held))
}

/// A stable hash of a file, so that a seed can depend on what is being measured.
fn fingerprint(path: &str) -> Result<u64, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{path}: {error}"))?;
    Ok(bank::digest(bytes.into_iter()))
}

/// Runs an experiment on LP iterations: see `work`.
fn count_work(context: &Context, path: &Path) -> Result<bool, String> {
    let experiment: work::Experiment = parse(path)?;
    let id = path.to_string_lossy();
    let (lines, met) = in_lab(context, &experiment, &id, |cases, lab| work::run(&experiment, cases, lab, &id))?;
    lines.iter().for_each(|line| println!("{line}"));
    Ok(met)
}

/// `KEY=VALUE,...` of a flag.
fn pairs(context: &Context, flag: &str) -> Result<BTreeMap<String, String>, String> {
    let given = context.flags.get(flag).into_iter().flat_map(|pairs| pairs.split(','));
    let pair = |text: &str| text.split_once('=').map(|(key, value)| (key.to_string(), value.to_string()));
    given.map(|text| pair(text).ok_or_else(|| format!("--{flag} needs KEY=VALUE,..."))).collect()
}

/// Takes a first look at a change: see `screen`. The baseline is `$MT_BASELINE`, or without one the
/// candidate itself, when the change is an option or a variable of it. `idea` is its name in the
/// catalog, for the log.
fn screen(context: &Context, idea: &str) -> Result<bool, String> {
    let mut set: screen::Set = parse(Path::new("batteries/screen.toml"))?;
    set.threads = context.flags.get("threads").unwrap_or(&set.threads).clone();
    set.check()?;
    let apart = std::env::var_os("MT_BASELINE").is_some();
    if apart {
        context.one_profile()?;
    }
    let solver = if apart { "baseline" } else { "candidate" };
    let base = json!({"solver": solver, "options": pairs(context, "base-options")?, "env": pairs(context, "base-env")?});
    let change = json!({"solver": "candidate", "options": pairs(context, "options")?, "env": pairs(context, "env")?});
    // The change decides which pairs it gets, so that asking again gives the same answer.
    let told = json!([change, fingerprint(&context.candidate.to_string_lossy())?]).to_string();
    let round = context.number("round")?.unwrap_or(bank::digest(told.bytes())) % set.rounds;
    let experiment = json!({"corpus": set.corpus, "files": set.instances(round), "seeds": set.seeds(round), "time_limit": set.time_limit,
                            "options": {"threads": set.threads}, "held": true, "repeats": screen::REPEATS, "base": base, "arm": {"change": change}});
    let experiment: work::Experiment = serde_json::from_value(experiment).map_err(|error| error.to_string())?;
    let line = pairs(context, "line")?;
    let share = |(name, least): (&String, &String)| Some((name.clone(), least.parse::<f64>().ok()?));
    let line = line.iter().next().map(|line| share(line).ok_or("--line needs NAME=SHARE")).transpose()?;
    let line = line.as_ref().map(|(name, least)| (name.as_str(), *least));
    if line.is_none() && !set.alone() {
        return Err("LP iterations at eight threads failed their test on known results: give the build a count of its own and --line NAME=SHARE".into());
    }
    let (mut line, worth) =
        in_lab(context, &experiment, "screen", |cases, lab| screen::run(&set, round, line, &experiment, cases, lab))?;
    line["idea"] = json!(idea);
    println!("{line}");
    // The log has the readings, and the rows have what each file did.
    line.as_object_mut().map(|line| line.remove("by_file"));
    line["unix_seconds"] = json!(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs()));
    append(SCREENS, &line.to_string())?;
    Ok(worth)
}

/// Loads the instances of an experiment as a battery's are, so that a sealed model is refused here
/// too, takes the processors it needs, and hands both to `read`.
fn in_lab<T>(
    context: &Context,
    experiment: &work::Experiment,
    id: &str,
    read: impl FnOnce(Vec<case::Case>, &work::Lab) -> Result<T, String>,
) -> Result<T, String> {
    experiment.check().map_err(|reason| format!("{id}: {reason}"))?;
    let rows = context.flags.get("rows").ok_or("this needs --rows FILE, which keeps every solve")?;
    let source = json!({"solvers": ["candidate"], "corpus": experiment.corpus, "families": experiment.families,
                        "neighbours": [], "size": experiment.size});
    let mut battery: Battery = serde_json::from_value(source).map_err(|error| error.to_string())?;
    battery.look = context.flags.contains_key("look");
    if let Some(dir) = &mut battery.corpus {
        *dir = dir.replace("{corpus}", &context.corpus.to_string_lossy());
    }
    let engine = Engine::new(battery, &context.solvers, &context.sandbox)?;
    for (name, reason) in engine.corpus().3 {
        eprintln!("mip-torture: left out {name}: {reason}");
    }
    let jobs = context.number("jobs")?;
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u64);
    // The processors stay this experiment's until it ends, so that no other one is held there too.
    let (processors, _held) = match experiment.held {
        true => processors(jobs.unwrap_or(cores), 1)?,
        false => Default::default(),
    };
    let lab = work::Lab {
        sandbox: &pool::Sandbox { memory_mb: experiment.memory_mb, ..context.sandbox.clone() },
        solvers: &context.solvers,
        jobs,
        processors,
        rows: Path::new(rows),
        reuse: context.flags.get("reuse").into_iter().flat_map(|files| files.split(',')).map(Path::new).collect(),
    };
    read(engine.cases(experiment.draw, experiment.cases)?, &lab)
}

/// The seed of a benchmark: `--seed`, or one made of the files `--seed-from` names, or
/// else `unseeded`, or the clock.
fn seed(context: &Context, unseeded: Option<u64>) -> Result<u64, String> {
    let clock = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos() as u64);
    Ok(match (context.number("seed")?, context.flags.get("seed-from")) {
        (Some(seed), _) => seed,
        // Several files are given with commas between them.
        (None, Some(files)) => {
            files.split(',').try_fold(0, |seed, file| Ok::<u64, String>(mix(seed, [fingerprint(file)?, 0, 0])))?
        }
        (None, None) => unseeded.unwrap_or(clock),
    })
}

/// Times the solvers of a battery against its first one for one round, adds the
/// timings to `pool`, and returns whether every timed answer of the pool passed and the
/// comparisons over it, read at `read` times the interval's width. Every round after
/// the first has a seed of its own, made of `seed`. A round that is not read (`None`)
/// prints no comparison: see `speedup`.
fn benchmark(
    context: &Context,
    name: &str,
    seed: u64,
    round: u64,
    read: Option<f64>,
    track: bool,
    pool: &mut Vec<Value>,
) -> Result<(bool, Vec<Value>), String> {
    let mut battery = context.battery(name)?;
    let seconds = context.number("seconds")?.unwrap_or(battery.seconds);
    let cases = context.number("cases")?;
    let seed = if round == 0 { seed } else { mix(seed, [2, round, 0]) };
    if let Some(count) = context.number("sample")? {
        if cases.is_some() || battery.corpus.is_none() || !battery.families.is_empty() || battery.passes != 1 {
            return Err("--sample requires a single-pass corpus benchmark without --cases".into());
        }
        battery.sample = Some((seed, count));
    }
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u64);
    // Half the cores by default: a solver being timed should not have to fight for one.
    let each = battery.processors.max(1);
    let jobs = context.number("jobs")?.unwrap_or((cores / 2 / each).max(1));
    if jobs == 0 {
        return Err("a benchmark needs at least one job".into());
    }
    let shift = match context.flags.get("shift") {
        Some(text) => text.parse::<f64>().ok().filter(|shift| *shift >= 0.0).ok_or("--shift needs seconds")?,
        None => 0.001,
    };
    if battery.solvers.len() < 2 {
        return Err("a benchmark compares the solvers of its battery with the first, so it needs at least two".into());
    }

    if context.flags.contains_key("job") {
        let (job, _) = context.job()?;
        let mut engine = Engine::new(battery.clone(), &context.solvers, &context.sandbox)?;
        let claims = context.flags.get("queue").ok_or("a job of a benchmark needs the --queue of its run")?;
        engine.queue(seed, PathBuf::from(claims));
        let until = Instant::now() + Duration::from_secs(seconds);
        let (mut round, mut done) = (0, 0);
        let mut failed = false;
        while Instant::now() < until && cases.is_none_or(|cases| done < cases) {
            let rest = cases.map_or(battery.cases_per_round, |cases| (cases - done).min(battery.cases_per_round));
            // A battery of corpus files alone takes one file a round: the next that no job
            // of this run has taken. What is drawn for it follows from the seed and its
            // turn, so the same seed times the same instances whatever the number of jobs.
            let (drawn, wanted) = match engine.take()? {
                Some(turn) => (mix(seed, [1, turn as u64, 0]), 1),
                None if engine.dealt() => break,
                None => (mix(seed, [0, job, round]), rest),
            };
            // Two processes of one solver can differ by 3% for as long as they live, so
            // none is kept for longer than a round.
            engine.renew()?;
            for case in engine.measure(drawn, wanted, Some(until))? {
                failed |= case.runs.iter().any(|run| run.kinds.iter().any(|kind| battery.fails(kind)));
                println!("{}", bench::line(&battery, &case));
                done += 1;
            }
            if engine.exhausted() {
                // Let the parent score the failed timings. A truncated clean run must never pass.
                if !failed {
                    return Err("worker respawn limit reached before the benchmark finished".into());
                }
                eprintln!("stopping benchmark job {job}: worker respawn limit reached");
                break;
            }
            round += 1;
        }
        return Ok((true, Vec::new()));
    }

    // Started once here only to learn what the corpus holds; the jobs start their own.
    let mut corpus = corpus(&Engine::new(battery.clone(), &context.solvers, &context.sandbox)?);
    let mut args: Vec<String> =
        ["bench", name, "--seed", &seed.to_string(), "--seconds", &seconds.to_string()].map(String::from).to_vec();
    if let Some(cases) = cases {
        args.extend(["--cases".to_string(), cases.div_ceil(jobs).to_string()]);
    }
    if let Some((_, count)) = battery.sample {
        corpus["sampled"] = json!(true);
        args.extend(["--sample".to_string(), count.to_string()]);
    }
    let (held, _locks) = processors(jobs, each)?;
    // The jobs take the files of a corpus from one queue: see `engine::Queue`.
    let queue = std::env::temp_dir().join(format!("mip-torture-queue-{}-{seed:016x}", std::process::id()));
    std::fs::create_dir_all(&queue).map_err(|error| format!("{}: {error}", queue.display()))?;
    args.extend(["--queue".to_string(), queue.to_string_lossy().into_owned()]);
    if track {
        args.push("--track".to_string());
    }
    let started = Instant::now();
    let reports = spawn_jobs(context, &args, jobs, &["timing"], &held, each as usize);
    let _ = std::fs::remove_dir_all(&queue);
    let timings: Vec<Value> = reports?.into_iter().flatten().collect();
    // The raw measurements come first, so that anyone can redo the arithmetic.
    for timing in &timings {
        println!("{timing}");
    }
    let cases = timings.len();
    if let Some((_, count)) = battery.sample {
        if cases as u64 != count {
            return Err(format!("timed only {cases} of {count} sampled models"));
        }
    }
    pool.extend(timings);
    let width = read.unwrap_or(bench::SURE);
    let mut comparisons = bench::report(&battery.solvers, pool, shift, battery.at_least, seed, width);
    let mut clean = !comparisons.is_empty();
    clean &= pool.iter().all(|timing| timing["states"].as_array().into_iter().flatten().all(|state| state != "failed"));
    if read.is_none() {
        comparisons.clear();
    }
    for comparison in &mut comparisons {
        clean &= comparison["failed"]["baseline"] == 0 && comparison["failed"]["candidate"] == 0;
        // The comparison is over every round so far.
        comparison["rounds"] = json!(round + 1);
        if battery.sample.is_some() {
            comparison["exploratory"] = json!(true);
            let fields = comparison.as_object_mut().unwrap();
            fields.remove("verdict");
            fields.remove("leaning");
        }
        println!("{comparison}");
    }
    let unblamed: Vec<&Value> = pool.iter().flat_map(|timing| timing["unblamed"].as_array().into_iter().flatten()).collect();
    clean &= unblamed.iter().all(|kind| !battery.fails(kind.as_str().unwrap_or_default()));
    let line = json!({"event": "bench", "battery": name, "seed": seed, "round": round + 1, "jobs": jobs, "cases": cases, "ok": clean,
                      "seconds": (started.elapsed().as_secs_f64() * 10.0).round() / 10.0, "time_limit": battery.time_limit,
                      "size": battery.size, "corpus": corpus, "candidate": context.candidate, "baseline": context.baseline,
                      "profiles": {"candidate": context.profiles[0], "baseline": context.profiles[1]},
                      "sandboxed": context.sandbox.enabled,
                      "held_on": held, "processors_per_job": each});
    println!("{line}");
    Ok((clean, comparisons))
}

/// The batteries of the fast mode: instances that take milliseconds to seconds.
/// Where a bank keeps the instances of bugs upstream has: `bank/upstream/<id>/`.
const UPSTREAM: &str = "upstream";
const FAST: [&str; 2] = ["bench", "corpus-bench"];
/// The battery of the long mode: neighbours of files that take upstream 20 seconds to minutes.
const LONG: &str = "long-bench";
/// The same three at eight threads, each job held on eight processors: `speedup t8`.
const FAST_T8: [&str; 2] = ["bench-t8", "corpus-bench-t8"];
const LONG_T8: &str = "long-bench-t8";
/// The sealed set that `speedup wide` asks for "faster" on.
const WIDE_T8: &str = "long-wide-t8";

/// One verdict on a claimed speedup. `fast` asks for "faster" on generated instances
/// and on neighbours of the corpus both; `long` asks for it on neighbours of the long
/// corpus; batteries named ask for it on each. Without any, it must show on the long
/// models and must not be a slowdown on the fast ones, which are timed first: they
/// take minutes, and a verdict that is lost is not worth the batteries that are left.
/// `wide` is the verdict on a frozen stack or a milestone: "faster" on the 40 sealed
/// models at eight threads, and not "slower" on any battery of `t8`. It is never
/// sequential, since that would look at the sealed models up to four times.
/// Without a seed the instances follow from the bytes of the candidate, so that no
/// build is timed on instances that existed before it did.
///
/// In the sequential mode, today's, a battery whose answer could still change is
/// timed for another round, on other instances, and the rounds are read together:
/// see `bench::Part::open`. In the fixed mode (`--effect` or `--rounds`) the number of
/// rounds of each battery that must show the speedup is set before anything is timed,
/// from the effect expected and the share of pairs in the bracket (`bench::FIXED`), and
/// it is read once, after its last round. A battery that must only not be a slowdown is timed for one round.
///
/// `--panel` also times the batteries that must show it on the tracking panel of
/// `batteries/panel.toml`: the same neighbours every time, for a running tally. It
/// decides nothing.
fn speedup(context: &Context, names: &[&str], looked: impl Fn() -> Result<(), String>) -> Result<bool, String> {
    let plan: Vec<(&str, bool)> = match names {
        [] => FAST.iter().map(|name| (*name, false)).chain([(LONG, true)]).collect(),
        ["fast"] => FAST.iter().map(|name| (*name, true)).collect(),
        ["long"] => vec![(LONG, true)],
        ["wide"] => FAST_T8.iter().chain([&LONG_T8]).map(|name| (*name, false)).chain([(WIDE_T8, true)]).collect(),
        ["t8"] => FAST_T8.iter().map(|name| (*name, false)).chain([(LONG_T8, true)]).collect(),
        named => named.iter().map(|name| (*name, true)).collect(),
    };
    let fraction = |flag: &str, what: &str| {
        let read = |text: &String| text.parse::<f64>().ok().filter(|value| *value > 0.0 && *value < 1.0);
        context.flags.get(flag).map(|text| read(text).ok_or(format!("--{flag} needs {what}"))).transpose()
    };
    let effect = fraction("effect", "the expected speedup as a fraction of the time, such as 0.08 for a candidate 8% faster")?;
    let share = fraction("share", "the fraction of the pairs that reach the bracket, such as 0.4")?;
    let fixed = match (effect.zip(share), context.number("rounds")?) {
        (None, _) if effect.is_some() || share.is_some() => {
            return Err("--effect and --share go together: the rounds that show a speedup depend on the share of the \
                        pairs that reach the bracket, which a run of the baseline against itself on this host reports"
                .into())
        }
        (Some(_), Some(_)) => return Err("give --effect or --rounds, not both".into()),
        (Some((effect, share)), None) => Some(bench::fixed_rounds(effect, share).ok_or_else(|| {
            format!("no rounds are planned for a speedup of {effect} with {share} of the pairs in the bracket: see bench::FIXED, or give --rounds")
        })?),
        (None, Some(rounds)) if rounds < bench::FIXED_MIN_ROUNDS => {
            return Err(format!("a fixed-round verdict needs at least {} rounds", bench::FIXED_MIN_ROUNDS))
        }
        (None, rounds) => rounds,
    };
    if plan.iter().any(|(name, _)| *name == WIDE_T8) {
        if fixed.is_none() {
            return Err(format!(
                "{WIDE_T8} is read once, after rounds set before the run: give --effect and --share, or --rounds"
            ));
        }
        if context.flags.contains_key("panel") {
            return Err(format!("{WIDE_T8} has no tracking panel: the same draw every time would wear the sealed models out"));
        }
    }
    if effect.is_some() {
        for (name, _) in plan.iter().filter(|(_, must_show)| *must_show) {
            let files = Engine::new(context.battery(name)?, &context.solvers, &context.sandbox)?.corpus().0;
            if files != bench::FIXED_FILES {
                return Err(format!(
                    "--effect plans its rounds for {} corpus files, and {name} has {files}: give --rounds",
                    bench::FIXED_FILES
                ));
            }
        }
    }
    context.one_profile()?;
    let panel = context.flags.contains_key("panel").then(Panel::load).transpose()?;
    let seed = seed(context, Some(mix(0, [fingerprint(&context.candidate.to_string_lossy())?, 0, 0])))?;
    if seed == Panel::load()?.seed {
        return Err("that seed is the tracking panel's, and a verdict is never timed on the panel".into());
    }
    looked()?;
    let mut parts: Vec<bench::Part> = Vec::new();
    for (name, must_show) in &plan {
        if parts.last().is_some_and(|part| !part.passed()) {
            break;
        }
        let (mut pool, mut rounds) = (Vec::new(), 0);
        parts.push(loop {
            let planned = fixed.map(|rounds| if *must_show { rounds } else { 1 });
            let read = match planned {
                None => Some(bench::SURE),
                Some(_) if !must_show => Some(bench::SURE),
                Some(planned) => (rounds + 1 == planned).then_some(bench::FIXED_WIDTH),
            };
            let (clean, comparisons) = benchmark(context, name, seed, rounds, read, false, &mut pool)?;
            rounds += 1;
            let part = bench::Part { battery: name.to_string(), clean, comparisons, must_show: *must_show, rounds };
            match planned {
                Some(planned) if rounds < planned => continue,
                Some(_) => break part,
                None if rounds == bench::ROUNDS || !part.open() => break part,
                None => continue,
            }
        });
    }
    let mut line = bench::speedup(&parts);
    line["not_run"] = json!(plan[parts.len()..].iter().map(|(name, _)| name).collect::<Vec<_>>());
    line["held"] = json!(line["held"] == true && parts.len() == plan.len());
    line["mode"] = json!(if fixed.is_some() { "fixed" } else { "sequential" });
    line["profile"] = json!(context.profiles[0]);
    line["width"] = json!(if fixed.is_some() { bench::FIXED_WIDTH } else { bench::SURE });
    if let Some(rounds) = fixed {
        line["planned_rounds"] = json!(rounds);
        line["effect"] = json!(effect);
        line["share"] = json!(share);
    }
    if let Some(panel) = &panel {
        let mut tallies = Vec::new();
        for (name, _) in plan.iter().filter(|(_, must_show)| *must_show) {
            let tally = panel.time(context, name)?;
            line["held"] = json!(line["held"] == true && tally["ok"] == true);
            tallies.push(tally);
        }
        line["panel"] = json!(tallies);
    }
    println!("{line}");
    Ok(line["held"] == true)
}

/// `batteries/panel.toml`: the tracking panel, a set of neighbours drawn once from a
/// seed of its own and timed again for every build, so that changes of 1% that add up
/// show in a running tally. It is the same set each time, so a build could be fitted
/// to it: it is never a verdict, and a milestone is claimed only on fresh draws.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Panel {
    /// Drawn once. No build's seed, and so no verdict, is ever this one.
    seed: u64,
    rounds: u64,
    /// For each battery, the digest of the texts its panel times. Another digest means
    /// another panel, and a tally does not span two.
    digest: BTreeMap<String, String>,
}

/// What a panel says about milestones, in its output.
const PANEL_CLAIMS: &str =
    "tracking only: a milestone is claimed on a fresh-draw `speedup wide` against upstream 1.16.1, never on the panel";

impl Panel {
    fn load() -> Result<Panel, String> {
        parse(Path::new("batteries/panel.toml"))
    }

    /// Times the panel of one battery and reports it, without a verdict.
    fn time(&self, context: &Context, name: &str) -> Result<Value, String> {
        let (mut pool, mut comparisons) = (Vec::new(), Vec::new());
        for round in 0..self.rounds {
            let read = (round + 1 == self.rounds).then_some(bench::SURE);
            comparisons = benchmark(context, name, self.seed, round, read, true, &mut pool)?.1;
        }
        // A panel with no pair in the bracket shows nothing, and that is no failure; a wrong answer is.
        let clean = pool.iter().all(|timing| timing["states"].as_array().into_iter().flatten().all(|state| state != "failed"));
        let mut texts: Vec<&str> = pool.iter().filter_map(|timing| timing["instance"].as_str()).collect();
        texts.sort_unstable();
        let digest = format!("{:016x}", bank::digest(texts.join("\n").bytes()));
        let recorded = self.digest.get(name);
        let frozen = recorded == Some(&digest);
        if recorded.is_none() {
            eprintln!("mip-torture: batteries/panel.toml records no panel of {name}, whose texts hash to {digest}");
        } else if !frozen {
            eprintln!("mip-torture: the panel of {name} timed other texts than batteries/panel.toml records ({digest}); it starts a new tally");
        }
        let seen: Vec<Value> = comparisons
            .iter()
            .map(|comparison| {
                let of = |key: &str| comparison[key].clone();
                json!({"candidate": of("candidate"), "pairs": of("pairs"), "instances": of("instances"),
                       "ratio": of("ratio"), "low": of("low"), "high": of("high")})
            })
            .collect();
        let tally = json!({"event": "panel", "battery": name, "seed": self.seed, "rounds": self.rounds, "digest": digest,
                           "frozen": frozen, "ok": clean, "comparisons": seen, "unsolved": bench::unsolved(&pool),
                           "claims": PANEL_CLAIMS});
        println!("{tally}");
        Ok(tally)
    }
}

/// Stores, next to each file of a battery's corpus, the best proof about it that the
/// battery's baseline leads to: its point, made exact. Every later load checks it.
fn certify(context: &Context, name: &str) -> Result<bool, String> {
    let battery = context.battery(name)?;
    // The baseline gets the battery's time limit, or the seconds asked for.
    let asked = context.number("seconds")?;
    let limit = asked.map_or(battery.time_limit, |seconds| seconds as f64);
    let mut engine = Engine::new(battery.clone(), &context.solvers, &context.sandbox)?;
    let files = engine.corpus().0 as u64;
    if context.flags.contains_key("job") {
        let (job, of) = context.job()?;
        for index in (0..files).filter(|index| index % of == job) {
            let (file, baseline, improved) = engine.prove(index as usize, limit)?;
            println!("{}", json!({"event": "certified", "file": file, "baseline": baseline, "improved": improved}));
        }
        return Ok(true);
    }
    drop(engine);
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u64);
    let jobs = context.number("jobs")?.unwrap_or((cores / 2).max(1)).min(files.max(1));
    let mut args = vec!["certify".to_string(), name.to_string()];
    if let Some(seconds) = asked {
        args.extend(["--seconds".to_string(), seconds.to_string()]);
    }
    spawn_jobs(context, &args, jobs, &[], &[], 1)?;
    // Loaded again, so that what is reported is what the kernel accepts of what was written.
    let held = corpus(&Engine::new(battery, &context.solvers, &context.sandbox)?);
    println!("{}", json!({"event": "certify", "battery": name, "limit": limit, "corpus": held}));
    Ok(true)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Trial {
    name: String,
    /// The kind the trial must fail with; without it, the trial must not fail at all.
    expect: Option<String>,
    /// A kind of which a finding must have been skipped, so that a skip is seen to be one.
    skipped: Option<String>,
    /// A kind that must have been seen and not failed, so that recording it is seen to work.
    recorded: Option<String>,
    #[serde(default = "Trial::default_rounds")]
    rounds: u64,
    /// Time the battery's solvers as a benchmark does, in place of testing them: the
    /// kind it fails with is the first that a timed answer failed for.
    #[serde(default)]
    bench: bool,
    /// What a benchmark must call the second solver looser in, or nothing at all if this is
    /// empty: see `bench::Finish`.
    looser: Option<Vec<String>>,
    /// The harness must refuse the battery, with an error that says this, and run nothing.
    refused: Option<String>,
    battery: Battery,
}

impl Trial {
    fn default_rounds() -> u64 {
        5
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selftest {
    /// The policy of every trial that states none.
    policy: BTreeMap<String, String>,
    trial: Vec<Trial>,
}

/// Proves the harness on solvers that are broken on purpose: each must be caught
/// with exactly the expected kind, and an unbroken one must not be accused.
fn selftest(context: &Context) -> Result<bool, String> {
    let selftest: Selftest = parse(Path::new("batteries/selftest.toml"))?;
    let out = Path::new("out/selftest");
    let _ = std::fs::remove_dir_all(out);
    let mut passed = true;
    for mut trial in selftest.trial {
        if trial.battery.policy.is_empty() {
            trial.battery.policy = selftest.policy.clone();
        }
        let started = Instant::now();
        if let Some(wanted) = &trial.refused {
            let error = Engine::new(trial.battery.clone(), &context.solvers, &context.sandbox).err();
            let ok = error.as_ref().is_some_and(|error| error.contains(wanted.as_str()));
            println!(
                "{}",
                json!({"event": "trial", "trial": trial.name, "expected": format!("refused: {wanted}"),
                                  "got": error.map(|error| format!("refused: {error}")), "ok": ok})
            );
            passed &= ok;
            continue;
        }
        let mut engine = Engine::new(trial.battery.clone(), &context.solvers, &context.sandbox)?;
        let mut failure: Option<Failure> = None;
        let mut timed = None;
        let mut timings = Vec::new();
        for round in 0..trial.rounds {
            if trial.bench {
                let measured = engine.measure(mix(0x5e1f_7e57, [1, 0, round]), trial.battery.cases_per_round, None)?;
                let failed = measured.iter().flat_map(|case| &case.runs).flat_map(|run| &run.kinds);
                timed = failed.copied().find(|kind| trial.battery.fails(kind)).map(String::from);
                timings.extend(measured.iter().map(|case| bench::line(&trial.battery, case)));
                if timed.is_some() {
                    break;
                }
                continue;
            }
            failure = engine.run_cases(mix(0x5e1f_7e57, [0, 0, round]), trial.battery.cases_per_round, None);
            if failure.is_some() {
                break;
            }
        }
        let got = failure.as_ref().map(|failure| failure.kind.clone()).or(timed);
        let mut ok = got == trial.expect;
        ok &= trial.skipped.as_ref().is_none_or(|kind| engine.stats.skipped.contains_key(kind.as_str()));
        ok &= trial.recorded.as_ref().is_none_or(|kind| engine.stats.kinds.contains_key(kind.as_str()));
        let mut line = summary(&engine, started.elapsed().as_secs_f64());
        if let Some(looser) = &trial.looser {
            let compared = bench::report(&trial.battery.solvers, &timings, 0.001, 0.0, 1, bench::SURE);
            line["finish"] = compared.first().map_or(Value::Null, |comparison| comparison["finish"].clone());
            let named = line["finish"]["looser"].as_array().cloned().unwrap_or_default();
            ok &= looser.iter().all(|count| named.contains(&json!(count))) && looser.is_empty() == named.is_empty();
        }
        if let Some(failure) = &failure {
            line["detail"] = json!(failure.detail);
            if !failure.text.is_empty() {
                let dir = bank::store(out, failure, &[("trial", json!(trial.name))])?;
                // As in `replay`, start fresh even if shrinking used up every replacement.
                let mut replay = Engine::new(trial.battery, &context.solvers, &context.sandbox)?;
                replay.mark_target(&failure.kind);
                let again = replay.check(&failure.text, &failure.solver, &failure.options, &failure.certificates)?;
                let reproduces = kinds(&again).contains(&failure.kind.as_str());
                let size = mt_kernel::mps::parse(&failure.text).map(|instance| (instance.cols.len(), instance.rows.len()))?;
                line["shrunk_to"] = json!({"columns": size.0, "rows": size.1, "dir": dir});
                line["reproduces"] = json!(reproduces);
                ok &= reproduces;
            }
        }
        if trial.expect.as_deref().is_some_and(|kind| matches!(kind, engine::CRASH_SIGNAL | engine::CRASH_EXIT)) {
            // The harness must have survived the crashes and replaced the worker.
            ok &= engine.respawns() > 0;
        }
        line["event"] = json!("trial");
        line["trial"] = json!(trial.name);
        line["expected"] = json!(trial.expect);
        line["got"] = json!(got);
        line["ok"] = json!(ok);
        println!("{line}");
        passed &= ok;
    }
    println!("{}", json!({"event": "selftest", "ok": passed, "sandboxed": context.sandbox.enabled}));
    Ok(passed)
}

/// Judges one solver's answer to a model from anywhere, such as one that a worker found by hand,
/// with everything a gate has: the certificates beside it, the baseline, the search and the
/// reference. The first finding that would fail a gate is stored in `--bank`, if one is given.
fn judge(context: &Context, path: &Path) -> Result<bool, String> {
    let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    if !sealed::sealed(std::slice::from_ref(&name)).is_empty() && !context.flags.contains_key("look") {
        return Err(format!("{name} is a sealed model, which is read only with --look \"<why>\""));
    }
    let text = read(path)?;
    let instance = mt_kernel::mps::parse(&text).or_else(|_| import::read(&text))?;
    let certificates = match std::fs::read_to_string(path.with_extension("cert.json")) {
        Ok(stored) => case::Certificates::from_json(&serde_json::from_str(&stored).map_err(|error| error.to_string())?)?,
        Err(_) => case::Certificates::default(),
    };
    let solver = context.flags.get("solver").map_or("candidate", String::as_str);
    let mut options = protocol::Fields::new();
    for option in context.flags.get("options").into_iter().flat_map(|options| options.split(',')) {
        let (key, value) = option.split_once('=').ok_or("--options needs KEY=VALUE,...")?;
        options.push(protocol::field(key, value));
    }
    let battery = json!({"solvers": [solver], "reference": "scip-exact", "baseline": "highs", "time_limit": 60, "reference_time_limit": 60,
                         "memory_mb": 16384, "policy": {"numerical.*": "record", "incomplete.*": "record",
                                                        "reference.unavailable": "record"}});
    let battery: Battery = serde_json::from_value(battery).map_err(|error| error.to_string())?;
    let mut engine = Engine::new(battery.clone(), &context.solvers, &context.sandbox)?;
    // A replay drops the options of a solver that `solvers.toml` does not list for it.
    let kept = engine.replay_options(solver, &options);
    if context.flags.contains_key("bank") && options.iter().any(|option| !kept.contains(option)) {
        eprintln!("mip-torture: list these options under {solver} in solvers.toml, or a replay will not use them");
    }
    for (key, value) in kept {
        if protocol::get(&options, &key).is_none() {
            options.push((key, value));
        }
    }
    let text = mt_kernel::mps::write(&instance)?;
    let found = engine.check(&text, solver, &options, &certificates)?;
    let mut failure = None;
    for finding in &found {
        let fails = battery.fails(finding.kind);
        println!("{}", json!({"event": "finding", "kind": finding.kind, "detail": finding.detail, "fails": fails}));
        if fails && failure.is_none() {
            failure = Some(finding);
        }
    }
    let stored = match (failure, context.flags.get("bank")) {
        (Some(finding), Some(bank)) => {
            let failure = Failure {
                kind: finding.kind.into(),
                detail: finding.detail.clone(),
                family: format!("judge:{name}"),
                solver: solver.into(),
                options: options.clone(),
                text,
                certificates,
            };
            Some(bank::store(Path::new(bank), &failure, &[])?)
        }
        _ => None,
    };
    println!(
        "{}",
        json!({"event": "judge", "model": name, "solver": solver, "options": options.iter().cloned().collect::<BTreeMap<_, _>>(),
               "ok": failure.is_none(), "stored": stored,
               "proven": engine.stats.settled > 0, "sandboxed": context.sandbox.enabled})
    );
    Ok(failure.is_none())
}

/// Runs one stored failure again. Succeeds when the failure is gone.
fn replay(context: &Context, dir: &Path) -> Result<bool, String> {
    let entry = bank::load(dir)?;
    let solver = context.flags.get("solver").unwrap_or(&entry.failure.solver);
    // The reference and the baseline take part when this host has them.
    let has = |name: &str, binary: &str| context.solvers.contains_key(name) && context.toolchain.join(binary).exists();
    let reference = has("scip-exact", "scip/bin/scip").then_some("scip-exact");
    let baseline = has("highs", "shim/highs-shim").then_some("highs");
    let battery = json!({"solvers": [solver], "reference": reference, "baseline": baseline});
    let mut battery: Battery = serde_json::from_value(battery).map_err(|error| error.to_string())?;
    // What convicted it then must be able to convict it now: the reference, the search
    // and the baseline get what the battery that found it gave them, if it is still here.
    if let Some(found_by) = entry.battery.as_deref().and_then(|name| context.battery(name).ok()) {
        battery.reference_time_limit = found_by.reference_time_limit;
        battery.search_nodes = found_by.search_nodes;
        battery.must_solve_factor = found_by.must_solve_factor;
        battery.grace = found_by.grace;
        battery.memory_mb = found_by.memory_mb;
    }
    let mut engine = Engine::new(battery, &context.solvers, &context.sandbox)?;
    // A crash that comes and goes is given the same chances it had when it was found.
    engine.mark_target(&entry.failure.kind);
    let options = engine.replay_options(solver, &entry.failure.options);
    let found = engine.check(&entry.failure.text, solver, &options, &entry.failure.certificates)?;
    for finding in &found {
        println!("{}", json!({"event": "finding", "kind": finding.kind, "detail": finding.detail}));
    }
    let reproduced = kinds(&found).contains(&entry.failure.kind.as_str());
    println!(
        "{}",
        json!({"event": "replay", "id": entry.id, "solver": solver, "expected": entry.failure.kind,
                          "reproduced": reproduced, "sandboxed": context.sandbox.enabled})
    );
    Ok(!reproduced)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn battery(value: Value) -> Battery {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn the_wide_long_set_changes_only_the_corpus_and_the_time_it_may_take() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../batteries");
        let mut long: toml::Table = parse(&dir.join("long-bench-t8.toml")).unwrap();
        let mut wide: toml::Table = parse(&dir.join("long-wide-t8.toml")).unwrap();
        assert_eq!(long.remove("corpus"), Some("{corpus}/long".into()));
        assert_eq!(wide.remove("corpus"), Some("{corpus}/long-wide".into()));
        long.remove("seconds");
        wide.remove("seconds");
        assert_eq!(wide, long);
    }

    #[test]
    fn a_battery_at_eight_threads_changes_only_the_solvers_and_their_processors() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../batteries");
        let bench = [("baseline", "baseline-t8"), ("candidate", "candidate-t8")];
        let gate = [("highs-fast", "highs-t8"), ("candidate-fast", "candidate-t8")];
        let pairs = [("bench", bench), ("corpus-bench", bench), ("long-bench", bench), ("light", gate), ("wide", gate)];
        for (name, names) in pairs {
            let mut one: toml::Table = parse(&dir.join(format!("{name}.toml"))).unwrap();
            let mut eight: toml::Table = parse(&dir.join(format!("{name}-t8.toml"))).unwrap();
            let solvers = |table: &mut toml::Table| table.remove("solvers").unwrap().try_into::<Vec<String>>().unwrap();
            let rename = |solver: &String| names.iter().find(|(one, _)| one == solver).unwrap().1.to_string();
            assert_eq!(solvers(&mut eight), solvers(&mut one).iter().map(rename).collect::<Vec<_>>(), "{name}");
            if one.remove("baseline").is_some() {
                // A gate: held against upstream at eight threads, on fewer jobs.
                assert_eq!(eight.remove("baseline"), Some("highs-t8".into()), "{name}");
                assert_eq!(eight.remove("jobs"), Some(2.into()), "{name}");
                if name == "wide" {
                    assert_eq!((one.remove("seconds"), eight.remove("seconds")), (Some(120.into()), Some(600.into())));
                    // At eight threads another path can take ten times as long, so a missing answer is recorded.
                    assert_ne!(one.remove("policy"), eight.remove("policy"));
                }
            } else {
                // A benchmark: every job on eight processors, with room for eight threads.
                assert_eq!(eight.remove("processors"), Some(8.into()), "{name}");
                assert_eq!(eight.remove("memory_mb"), Some(16384.into()), "{name}");
            }
            if name == "long-bench" {
                assert_eq!((one.remove("at_least"), eight.remove("at_least")), (Some(30.into()), Some(20.into())));
            }
            assert_eq!(eight, one, "{name}");
        }
        // The solvers at eight threads are those at one, but for the threads.
        let solvers: toml::Table = parse(&dir.join("solvers.toml")).unwrap();
        for (one, eight) in [("candidate", "candidate-t8"), ("baseline", "baseline-t8"), ("highs", "highs-t8")] {
            let (mut one, mut eight) = (solvers[one].clone(), solvers[eight].clone());
            for table in [&mut one, &mut eight] {
                table.as_table_mut().unwrap()["options"].as_table_mut().unwrap().remove("threads");
            }
            assert_eq!(one, eight);
        }
        for eight in ["candidate-t8", "baseline-t8", "highs-t8"] {
            assert_eq!(solvers[eight]["options"]["threads"], toml::Value::Array(vec!["8".into()]));
        }
    }

    #[test]
    fn a_skip_is_for_one_release_and_for_a_battery_held_against_upstream() {
        let skip = |kind: &str, upstream: &str, fixed: Option<&str>| Skip {
            kind: kind.into(),
            upstream: upstream.into(),
            entry: format!("{kind}-{}", fixed.unwrap_or("open")),
            bank: "bank".into(),
            solver: Vec::new(),
            about: "a".into(),
            fixed: fixed.map(String::from),
        };
        let mut skips = Skips {
            solvers: vec!["highs".into()],
            skip: vec![
                skip("wrong.b", "1.16.1", None),
                skip("wrong.a", "1.16.1", None),
                skip("wrong.a", "1.16.1", None),
                skip("wrong.c", "1.16.0", None),
            ],
        };
        let kinds = |skips: &Skips, value: Value, pinned: &str| skips.kinds(&battery(value), pinned, false).0;
        let gate = json!({"solvers": ["candidate"], "baseline": "highs"});
        assert_eq!(kinds(&skips, gate.clone(), "1.16.1"), ["wrong.a", "wrong.b"]);
        // Another release, or a toolchain that does not say which it is: nothing is skipped.
        assert_eq!(kinds(&skips, gate.clone(), "1.16.0"), ["wrong.c"]);
        assert!(kinds(&skips, gate.clone(), "1.17.0").is_empty());
        assert!(kinds(&skips, gate.clone(), "").is_empty());
        // A benchmark is held against its first solver.
        assert_eq!(kinds(&skips, json!({"solvers": ["highs", "candidate"]}), "1.16.1").len(), 2);
        // Not held against upstream: another baseline, or upstream as the second solver only.
        assert!(kinds(&skips, json!({"solvers": ["candidate"]}), "1.16.1").is_empty());
        assert!(kinds(&skips, json!({"solvers": ["candidate"], "baseline": "scip"}), "1.16.1").is_empty());
        assert!(kinds(&skips, json!({"solvers": ["highs-1.7.0", "highs"]}), "1.16.1").is_empty());
        assert!(kinds(&skips, json!({"solvers": ["highs"], "baseline": "scip"}), "1.16.1").is_empty());
        // A skip shown on one upstream solver is for the batteries held against it alone.
        skips.solvers.push("highs-hipo".into());
        skips.skip.push(Skip { solver: vec!["highs-hipo".into()], ..skip("wrong.d", "1.16.1", None) });
        assert_eq!(kinds(&skips, gate.clone(), "1.16.1"), ["wrong.a", "wrong.b"]);
        skips.skip.last_mut().unwrap().bank = "bank/lp".into();
        let hipo = json!({"solvers": ["candidate-hipo"], "baseline": "highs-hipo", "bank": "bank/lp"});
        assert_eq!(kinds(&skips, hipo, "1.16.1"), ["wrong.d"]);
        // Nor for a battery of another bank, though held against that solver.
        assert!(kinds(&skips, json!({"solvers": ["candidate-hipo"], "baseline": "highs-hipo"}), "1.16.1")
            .iter()
            .all(|kind| kind != "wrong.d"));
        // A skip shown on several builds is for the batteries held against any one of them.
        skips.solvers.extend(["highs-hipo-ref".into(), "highs-hipo-ref64".into()]);
        skips.skip.push(Skip {
            solver: vec!["highs-hipo-ref".into(), "highs-hipo-ref64".into()],
            bank: "bank/lp".into(),
            ..skip("wrong.e", "1.16.1", None)
        });
        let against = |baseline: &str| json!({"solvers": ["candidate-hipo"], "baseline": baseline, "bank": "bank/lp"});
        assert_eq!(kinds(&skips, against("highs-hipo-ref"), "1.16.1"), ["wrong.e"]);
        assert_eq!(kinds(&skips, against("highs-hipo-ref64"), "1.16.1"), ["wrong.e"]);
        assert_eq!(kinds(&skips, against("highs-hipo"), "1.16.1"), ["wrong.d"]);
        skips.skip.truncate(skips.skip.len() - 1);

        // The fork fixed one of the two bugs of kind a, and the only one of kind b.
        skips.skip[1].fixed = Some("abc1234".into());
        skips.skip[0].fixed = Some("def5678".into());
        skips.skip[1].entry = "fixed-entry".into();
        let both = |control: bool| skips.kinds(&battery(gate.clone()), "1.16.1", control);
        // A candidate is still excused for a, which an open skip names, and no longer for b.
        assert_eq!(both(false), (vec!["wrong.a".to_string()], vec!["wrong.b".to_string()]));
        // Upstream itself has both bugs as before.
        assert_eq!(both(true), (vec!["wrong.a".to_string(), "wrong.b".to_string()], Vec::new()));
        assert_eq!(
            (skips.fixed("fixed-entry"), skips.fixed("wrong.a-open"), skips.fixed("nothing")),
            (Some("abc1234"), None, None)
        );
    }

    #[test]
    fn a_worker_is_upstream_only_if_it_was_built_from_the_pinned_release() {
        let root = std::env::temp_dir().join(format!("mip-torture-upstream-{}", std::process::id()));
        let place = |dir: &str, file: &str, text: &str| {
            std::fs::create_dir_all(root.join(dir)).unwrap();
            std::fs::write(root.join(dir).join(file), text).unwrap();
        };
        place("shim", "version", "1.16.1\n");
        place("best", "upstream", "1.16.1\n");
        place("older", "upstream", "1.16.0\n");
        place("fork", "profile", "best-1\n");
        let spec = |words: &[&str]| SolverSpec {
            command: words.iter().map(|word| root.join(word).to_string_lossy().into_owned()).collect(),
            options: BTreeMap::new(),
        };
        let shim = root.join("shim/highs-shim");
        let is = |words: &[&str]| is_upstream(&spec(words), &shim);
        assert!(is(&["shim/highs-shim"]) && is(&["best/highs-shim"]));
        assert!(!is(&["older/highs-shim"]) && !is(&["fork/highs-shim"]) && !is(&["best/highs-shim", "more"]));
        // A toolchain that doesn't say its release vouches for no other worker.
        std::fs::remove_file(root.join("shim/version")).unwrap();
        place("best", "upstream", "");
        assert!(is(&["shim/highs-shim"]) && !is(&["best/highs-shim"]));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_run_that_tested_nothing_or_too_little_did_not_pass() {
        let generated = battery(json!({"solvers": ["a"], "families": ["knapsack"]}));
        let line = |cases: u64, replayed: u64, failures: u64| json!({"cases": cases, "replayed": replayed, "failures": failures, "jobs": 2});
        assert!(untested(&generated, &line(0, 0, 0)).is_some());
        assert!(untested(&generated, &line(1, 0, 0)).is_none() && untested(&generated, &line(0, 1, 0)).is_none());
        // What failed did test something, however early it stopped.
        assert!(untested(&generated, &line(0, 0, 1)).is_none());
        // Five files twice over by two jobs: three files a job, so twelve turns.
        let files = battery(json!({"solvers": ["a"], "corpus": "c", "passes": 2}));
        let taken = |turns: u64, failures: u64| json!({"cases": turns, "replayed": 0, "failures": failures, "jobs": 2, "corpus": {"files": 5}, "corpus_taken": turns});
        assert!(untested(&files, &taken(11, 0)).unwrap().contains("11 of 12"));
        assert!(untested(&files, &taken(12, 0)).is_none() && untested(&files, &taken(11, 1)).is_none());
    }

    #[test]
    fn jobs_are_given_one_thread_of_every_core_before_a_second_of_any() {
        assert_eq!(listed("0-3,8\n"), [0, 1, 2, 3, 8]);
        assert_eq!(listed("5"), [5]);
        assert!(listed("").is_empty());
        // Two cores of two threads each, numbered as Linux numbers them here, and as it does elsewhere.
        let pairs = |processor: usize| vec![processor - processor % 2, processor - processor % 2 + 1];
        assert_eq!(cores_first(&[0, 1, 2, 3], pairs), [0, 2, 1, 3]);
        let halves = |processor: usize| vec![processor % 2, processor % 2 + 2];
        assert_eq!(cores_first(&[0, 1, 2, 3], halves), [0, 1, 2, 3]);
        // A core whose first thread this process may not use is still a core.
        assert_eq!(cores_first(&[1, 2, 3], pairs), [1, 2, 3]);
        // A machine that says nothing about its cores: every processor is one.
        assert_eq!(cores_first(&[0, 1, 2], |_| Vec::new()), [0, 1, 2]);
    }

    #[test]
    fn a_processor_is_one_benchmarks_alone() {
        let locks = std::env::temp_dir().join(format!("mip-torture-take-test-{}", std::process::id()));
        std::fs::create_dir_all(&locks).unwrap();
        let order = [0, 2, 1, 3];
        let first = take(&order, 1, &locks).unwrap();
        assert_eq!(first.0, [0]);
        // A second benchmark gets the next ones in the order, and never the one that is taken.
        let second = take(&order, 2, &locks).unwrap();
        assert_eq!(second.0, [2, 1]);
        // One is left: a benchmark of two jobs is refused, and what it reached for is free again.
        assert!(take(&order, 2, &locks).is_err());
        assert_eq!(take(&order, 1, &locks).unwrap().0, [3]);
        // A processor is free when the benchmark that had it is over.
        drop(first);
        assert_eq!(take(&order, 2, &locks).unwrap().0, [0, 3]);
        drop(second);
        let _ = std::fs::remove_dir_all(&locks);
    }

    #[test]
    fn every_skip_of_this_repository_names_a_stored_instance_of_its_kind() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut skips: Skips = parse(&root.join("batteries/skips.toml")).unwrap();
        assert_eq!(skips.shown(&root), Ok(()));
        // One that names an instance of another kind, or none at all, is refused.
        skips.skip[0].kind = "wrong.objective".into();
        assert!(skips.shown(&root).is_err());
        skips.skip[0].entry = "nothing".into();
        assert!(skips.shown(&root).is_err());
        // Nor one that is called fixed without the commit that fixed it.
        let mut skips: Skips = parse(&root.join("batteries/skips.toml")).unwrap();
        skips.skip[0].fixed = Some(" ".into());
        assert!(skips.shown(&root).is_err());
    }
}
