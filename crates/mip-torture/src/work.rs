//! Experiments on deterministic work: how many LP iterations does a change save?
//!
//! A change that takes another path through the search moves the time of one long model by
//! a third, so a gain of a few percent needs many solves, and timing them needs a quiet
//! machine. The LP iterations of HiGHS do not depend on the machine: the same build, model,
//! seed and thread count give the same number anywhere. Those that a build discards when one
//! worker ends the search do: how far the others get before they stop depends on timing. This
//! module runs such solves on any machine, as many at once as it holds, and reads them by the
//! rules of `AGENTS.md`:
//!
//! - Every solve is a row in a file. A row that is there is not run again, so an experiment
//!   can be stopped and continued, and the rows of the baseline can be shared by everyone
//!   who compares with it (`--reuse`).
//! - The runs of a file at one seed share the random seed on every side. Where a change does
//!   not reach, both sides do the same work, and the file adds no noise.
//! - Several changes can be tried together: with `[factor]`s the runs follow a fractional
//!   factorial design, in which every run counts for every change. See `design`.
//! - Every answer is judged as in a gate, and the conclusions and optima of one model must agree.
//! - A solver that stops inside the tolerances of the kernel saves iterations and is no better:
//!   no line is met by one that finishes less, by the rule of `speedup` (`bench::Finishes`).
//! - How many iterations are discarded depends on timing, so a line has to hold with them and
//!   without them. `kept` is the reading without them.
//! - Some runs are repeated. If a repeat has another status, bound, point, number of nodes or of
//!   kept iterations, or another serial clock, the counts mean nothing and the reading says so.
//!
//! It measures work and not time: what a verdict on speed is stays with `speedup`.

use crate::bench::{Finish, Finishes};
use crate::case::Case;
use crate::engine::{SolverSpec, CRASH_EXIT, CRASH_SIGNAL, HANG, NO_ANSWER};
use crate::neighbour::numbered;
use crate::pool::{Raw, Sandbox, Worker};
use crate::protocol::{self, field, get, Fields};
use mt_kernel::mps;
use mt_kernel::num::{from_f64, Ext};
use mt_kernel::rules::{assess, exceeds, kind, verdict, Gap, Status};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Added to both counts of a ratio, so that three iterations against nine are no factor of three.
pub const SHIFT: f64 = 10.0;
/// The reply key of the LP iterations a build dropped.
pub const DROPPED: &str = "discarded_lp_iterations";
/// The reply key of the work a build counts on the main thread outside its parallel rounds.
const SERIAL: &str = "serial_work";
/// How many fresh seeds a side a flagged model is looked at again on.
const FRESH: u64 = 10;
/// The most factors of a design, which is what sixteen runs a file keep apart.
const FACTORS: usize = 8;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experiment {
    /// A directory of `.mps` files, each solved as it is; `{corpus}` is `$MT_CORPUS`.
    pub corpus: Option<String>,
    /// The files to take, by name. Without any, all. `mkc1~3` is the third neighbour of `mkc1`: the
    /// same rows under other costs, and the same instance on every machine (`neighbour::numbered`).
    #[serde(default)]
    pub files: Vec<String>,
    /// Or `cases` instances of these families, drawn from the seed `draw` at size `size`.
    #[serde(default)]
    pub families: Vec<String>,
    #[serde(default = "Experiment::one")]
    pub size: i64,
    #[serde(default)]
    pub cases: u64,
    #[serde(default)]
    pub draw: u64,
    /// The random seeds each side solves every model with.
    pub seeds: Vec<u64>,
    /// More seeds for the baseline alone, whose rows are often there already.
    #[serde(default)]
    pub base_seeds: Vec<u64>,
    /// On how many models each side is run twice, to see that its work is deterministic.
    #[serde(default = "Experiment::two")]
    pub repeats: usize,
    pub time_limit: f64,
    #[serde(default = "Experiment::memory")]
    pub memory_mb: u64,
    /// Options of every run, such as `threads`.
    #[serde(default)]
    pub options: BTreeMap<String, String>,
    /// Hold each solve on one processor, however many threads it has. They take turns there, which
    /// changes no path and wastes no processor on threads that wait for each other.
    #[serde(default)]
    pub held: bool,
    #[serde(default)]
    pub base: Side,
    /// What is compared with `base`, by name.
    #[serde(default)]
    pub arm: BTreeMap<String, Side>,
    /// Or changes to try together: the options that turn each on, on top of `base`.
    #[serde(default)]
    pub factor: BTreeMap<String, BTreeMap<String, String>>,
    /// Models that are reported and left out of every mean.
    #[serde(default)]
    pub apart: Vec<String>,
    /// What was registered before the run.
    pub line: Option<Line>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Side {
    /// A solver of `solvers.toml`, for its command alone; `candidate` if none is named.
    pub solver: Option<String>,
    #[serde(default)]
    pub options: BTreeMap<String, String>,
    /// Variables of its process, for a prototype that has a switch and no option yet.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    /// The most the ratio may be.
    pub ratio: f64,
    /// What the upper end of its 95% interval must be below.
    #[serde(default = "Line::even")]
    pub below: f64,
    /// A model is flagged above this ratio, if its own interval shows a loss too.
    #[serde(default = "Line::flagged")]
    pub flag: f64,
}

impl Line {
    fn even() -> f64 {
        1.0
    }
    fn flagged() -> f64 {
        1.25
    }
}

impl Experiment {
    fn one() -> i64 {
        1
    }
    fn two() -> usize {
        2
    }
    fn memory() -> u64 {
        16384
    }

    pub fn check(&self) -> Result<(), String> {
        let wrong = |ok: bool, reason: &str| if ok { Ok(()) } else { Err(reason.to_string()) };
        wrong(self.corpus.is_some() != !self.families.is_empty(), "an experiment has a corpus or families, and not both")?;
        wrong(self.families.is_empty() || self.cases > 0, "families need a number of `cases`")?;
        wrong(!self.seeds.is_empty(), "an experiment needs `seeds`")?;
        wrong(self.arm.is_empty() != self.factor.is_empty(), "an experiment has arms or factors, and not both")?;
        wrong(self.factor.len() <= FACTORS, "sixteen runs a file keep at most eight factors apart")?;
        wrong(self.factor.is_empty() || self.base_seeds.is_empty(), "`base_seeds` are for arms: a design has no baseline")?;
        let mut keys: Vec<&String> = self.factor.values().flat_map(BTreeMap::keys).collect();
        let options = keys.len();
        keys.sort();
        keys.dedup();
        wrong(keys.len() == options, "two factors set the same option, so they cannot be on together")
    }

    fn threads(&self) -> u64 {
        self.options.get("threads").and_then(|text| text.parse().ok()).unwrap_or(1).max(1)
    }
}

/// Which factors are on in each run of a design, for `count` factors: all combinations of up
/// to four, and from five a fraction of sixteen runs (resolution IV). There the fifth is on
/// when an odd number of the first three is, and so on, so no effect of one factor is mixed
/// with another's or with what two do together. Every design holds the run with all off,
/// which is the baseline, and the one with all on, which is the stack.
fn design(count: usize) -> Vec<Vec<bool>> {
    const MADE_OF: [[usize; 3]; 4] = [[0, 1, 2], [1, 2, 3], [0, 2, 3], [0, 1, 3]];
    let basic = count.min(4);
    let row = |run: usize| {
        let mut on: Vec<bool> = (0..basic).map(|factor| run >> factor & 1 == 1).collect();
        for of in MADE_OF.iter().take(count - basic) {
            on.push(of.iter().filter(|factor| on[**factor]).count() % 2 == 1);
        }
        on
    };
    (0..1 << basic).map(row).collect()
}

/// The runs of a design without `factor`, each beside one with it, by their numbers. The two
/// differ in that factor alone, and from five factors on in others too, which are then on as
/// often in the one as in the other.
fn partners(runs: &[Vec<bool>], factor: usize) -> Vec<[usize; 2]> {
    // Turning over what is on in one run makes another run of the design out of every run, and
    // its number too, since that is made of the first four factors.
    let on = |run: &usize| runs[*run].iter().filter(|on| **on).count();
    let turn = (0..runs.len()).filter(|run| runs[*run][factor]).min_by_key(on).unwrap_or(0);
    (0..runs.len()).filter(|run| !runs[*run][factor]).map(|run| [run, run ^ turn]).collect()
}

/// One side as it is run: a worker and the options it always gets.
#[derive(Clone, Debug)]
struct Setting {
    command: Vec<String>,
    /// A hash of the worker, so that a row is only used for the build that made it.
    digest: String,
    options: BTreeMap<String, String>,
    env: BTreeMap<String, String>,
}

/// One solve: a model, a setting and a random seed; `again` marks a repeat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Solve {
    pub model: usize,
    pub setting: usize,
    pub seed: u64,
    pub again: bool,
}

struct Model {
    name: String,
    case: Case,
    text: String,
    digest: String,
}

pub struct Lab<'a> {
    pub sandbox: &'a Sandbox,
    pub solvers: &'a BTreeMap<String, SolverSpec>,
    pub jobs: Option<u64>,
    /// The processors that solves are held on, one each, if the experiment asks for that.
    pub processors: Vec<usize>,
    /// Where rows are read from and added to, and files whose rows are only read.
    pub rows: &'a Path,
    pub reuse: Vec<&'a Path>,
}

pub struct Bench<'a> {
    experiment: &'a Experiment,
    models: Vec<Model>,
    settings: Vec<Setting>,
    rows: HashMap<String, Value>,
    /// Whether the work includes the LP iterations a build drops when one of its workers ends
    /// the search. Only a build with that counter says how many, so the sides of a comparison
    /// must all have it: otherwise it would be held against the build that is honest about it.
    dropped: bool,
    /// After this no further solve is started, and those that were not are left out.
    pub until: Option<Instant>,
    lab: &'a Lab<'a>,
}

impl<'a> Bench<'a> {
    /// The instances of an experiment, its settings and the rows that are there already. The
    /// baseline is setting 0, and after it come the arms, or the other runs of the design.
    pub fn open(experiment: &'a Experiment, cases: Vec<Case>, lab: &'a Lab<'a>, id: &str) -> Result<Bench<'a>, String> {
        let mut cases = cases;
        for wanted in &experiment.files {
            // A file that has such a name itself is taken as it is.
            let known =
                |cases: &[Case], name: &str| cases.iter().position(|case| case.family.strip_prefix("corpus:") == Some(name));
            if let (None, Some((file, number))) = (known(&cases, wanted), wanted.rsplit_once('~')) {
                let index = known(&cases, file).ok_or_else(|| format!("{id}: there is no model {file}"))?;
                let number = number.parse().map_err(|_| format!("{id}: {wanted} is no neighbour of {file}"))?;
                cases.push(numbered(&cases[index], number)?);
            }
        }
        let mut models = cases
            .into_iter()
            .enumerate()
            .map(|(index, case)| {
                let text = mps::write(&case.instance)?;
                // A family draws many models, and a file is one.
                let name = case.family.strip_prefix("corpus:").map_or_else(|| format!("{}-{index}", case.family), str::to_string);
                Ok(Model { name, digest: format!("{:016x}", crate::bank::digest(text.bytes())), text, case })
            })
            .collect::<Result<Vec<_>, String>>()?;
        // A name that is not there is a model someone believes was measured.
        if let Some(name) =
            experiment.files.iter().chain(&experiment.apart).find(|name| !models.iter().any(|model| model.name == **name))
        {
            return Err(format!("{id}: there is no model {name}"));
        }
        models.retain(|model| experiment.files.is_empty() || experiment.files.contains(&model.name));
        let counters = format!("MT_INSTRUCTIONS={}", core_types());
        let setting = |side: &Side, more: &[&BTreeMap<String, String>]| {
            let name = side.solver.as_deref().unwrap_or("candidate");
            let spec = lab.solvers.get(name).ok_or_else(|| format!("unknown solver {name:?}"))?;
            let mut options = experiment.options.clone();
            options.extend(side.options.clone());
            more.iter().for_each(|more| options.extend((*more).clone()));
            // Left to HiGHS, the number of threads and with it the path would be the machine's.
            options.entry("threads".into()).or_insert("1".into());
            // What the row says must be all that was asked, so the limits are part of it.
            options.insert("time_limit".into(), experiment.time_limit.to_string());
            let mut command: Vec<String> =
                ["/usr/bin/env", "MT_WORK_COUNTERS=1", "MT_TRACK_SEARCH=1", &counters].map(String::from).into();
            command.extend(side.env.iter().map(|(name, value)| format!("{name}={value}")));
            command.extend(spec.command.iter().cloned());
            Ok::<_, String>(Setting { command, digest: identity(&spec.command)?, options, env: side.env.clone() })
        };
        let runs = design(experiment.factor.len());
        let mut settings = vec![setting(&experiment.base, &[])?];
        for side in experiment.arm.values() {
            settings.push(setting(side, &[])?);
        }
        // The first run of a design has every factor off, which is the baseline again.
        for on in runs.iter().skip(1) {
            let chosen: Vec<_> = experiment.factor.values().zip(on).filter(|(_, on)| **on).map(|(options, _)| options).collect();
            settings.push(setting(&experiment.base, &chosen)?);
        }
        let mut rows = HashMap::new();
        for path in lab.reuse.iter().copied().chain([lab.rows]).filter(|path| path.exists()) {
            let text = std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
            // A line cut off by an interruption is a solve that is run again.
            for row in text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
                rows.insert(json!([row["text"], row["worker"], row["options"], row["again"]]).to_string(), row);
            }
        }
        Ok(Bench { experiment, models, settings, rows, dropped: false, until: None, lab })
    }

    fn options(&self, solve: &Solve) -> BTreeMap<String, String> {
        let mut options = self.settings[solve.setting].options.clone();
        options.insert("seed".into(), solve.seed.to_string());
        options
    }

    /// All that was asked of a solve, as its row says it: its options, and its variables as `$NAME`.
    fn asked(&self, solve: &Solve) -> BTreeMap<String, String> {
        let env = self.settings[solve.setting].env.iter().map(|(name, value)| (format!("${name}"), value.clone()));
        self.options(solve).into_iter().chain(env).collect()
    }

    /// What a row is a row of. Two experiments that ask for the same solve ask for the same key.
    fn key(&self, solve: &Solve) -> String {
        let setting = &self.settings[solve.setting];
        json!([self.models[solve.model].digest, setting.digest, self.asked(solve), solve.again]).to_string()
    }

    pub fn row(&self, model: usize, setting: usize, seed: u64) -> Option<&Value> {
        self.rows.get(&self.key(&Solve { model, setting, seed, again: false }))
    }

    /// The work of a row, if its solve ended with a conclusion, with what it dropped or without.
    fn done(&self, row: &Value, dropped: bool) -> Option<f64> {
        let dropped = if dropped { row[DROPPED].as_u64()? } else { 0 };
        (row["status"] != "limit").then_some(())?;
        Some((row["lp_iterations"].as_u64()? + dropped) as f64 + SHIFT)
    }

    /// Whether two rows did the same work and gave the same answer. Two solves that died or
    /// hung gave none, so nothing says that they went the same way.
    pub fn same(one: &Value, other: &Value) -> bool {
        one["answer"].is_string() && ["status", "nodes", "lp_iterations", "answer"].iter().all(|key| one[*key] == other[*key])
    }

    /// Runs every solve that has no row, on as many workers at once as there are jobs.
    pub fn run(&mut self, solves: Vec<Solve>) -> Result<(), String> {
        let mut seen = std::collections::HashSet::new();
        let missing: VecDeque<Solve> = solves
            .into_iter()
            .filter(|solve| !self.rows.contains_key(&self.key(solve)) && seen.insert(self.key(solve)))
            .collect();
        if missing.is_empty() {
            return Ok(());
        }
        let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u64);
        let jobs = match self.experiment.held {
            true => self.lab.processors.len().max(1) as u64,
            false => self.lab.jobs.unwrap_or(cores / self.experiment.threads()).max(1),
        };
        let jobs = jobs.min(missing.len() as u64);
        eprintln!("mip-torture: {} solves to run, {jobs} at a time", missing.len());
        if let Some(dir) = self.lab.rows.parent() {
            std::fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
        }
        let log = OpenOptions::new().create(true).append(true).open(self.lab.rows);
        let log = Mutex::new(log.map_err(|error| format!("{}: {error}", self.lab.rows.display()))?);
        let (queue, made) = (Mutex::new(missing), Mutex::new(Vec::new()));
        let bench = &*self;
        let job = |job: usize| -> Result<(), String> {
            let processor = bench.lab.processors.get(job).copied();
            let mut workers: HashMap<usize, Worker> = HashMap::new();
            loop {
                if bench.until.is_some_and(|until| Instant::now() >= until) {
                    return Ok(());
                }
                let next = queue.lock().map_err(|_| "a job died")?.pop_front();
                let Some(solve) = next else {
                    return Ok(());
                };
                let row = bench.solve(&solve, &mut workers, processor).inspect_err(|_| {
                    // The other jobs stop after the solve they are at.
                    let _ = queue.lock().map(|mut queue| queue.clear());
                })?;
                let mut log = log.lock().map_err(|_| "a job died")?;
                writeln!(log, "{row}").map_err(|error| format!("{}: {error}", bench.lab.rows.display()))?;
                made.lock().map_err(|_| "a job died")?.push((bench.key(&solve), row));
            }
        };
        std::thread::scope(|scope| {
            let job = &job;
            let jobs: Vec<_> = (0..jobs as usize).map(|number| scope.spawn(move || job(number))).collect();
            jobs.into_iter().try_for_each(|job| job.join().map_err(|_| "a job died".to_string())?)
        })?;
        self.rows.extend(made.into_inner().map_err(|_| "a job died")?);
        Ok(())
    }

    fn solve(&self, solve: &Solve, workers: &mut HashMap<usize, Worker>, processor: Option<usize>) -> Result<Value, String> {
        let (model, setting) = (&self.models[solve.model], &self.settings[solve.setting]);
        let limit = self.experiment.time_limit;
        // A process of its own for every solve: what it does must not depend on what came before.
        let failed = |error: std::io::Error| format!("cannot run a worker: {error}");
        let worker = match workers.entry(solve.setting) {
            std::collections::hash_map::Entry::Occupied(entry) => {
                let worker = entry.into_mut();
                worker.renew().map_err(failed)?;
                worker
            }
            std::collections::hash_map::Entry::Vacant(entry) => {
                let held = processor.map(|processor| ["/usr/bin/taskset".into(), "-c".into(), processor.to_string()]);
                let command: Vec<String> = held.into_iter().flatten().chain(setting.command.iter().cloned()).collect();
                entry.insert(Worker::spawn(&command, self.lab.sandbox).map_err(failed)?)
            }
        };
        let options = self.options(solve);
        let mut request: Fields = vec![field("rel_gap", 0), field("abs_gap", 0)];
        request.extend(options.iter().map(|(key, value)| field(key, value)));
        let raw = worker.solve(&model.text, &request, Duration::from_secs_f64(1.5 * limit + 60.0)).map_err(failed)?;
        let mut row = json!({"event": "row", "model": model.name, "text": model.digest,
                             "worker": setting.digest, "options": self.asked(solve), "again": solve.again});
        let (fields, seconds) = match raw {
            Raw::Reply { fields, seconds } => (fields, seconds),
            Raw::Hung { seconds } => {
                (row["kinds"], row["seconds"], row["status"]) = (json!([HANG]), json!(seconds), json!("hung"));
                return Ok(row);
            }
            // `env` says so when it cannot start the worker, which is no crash of a solver.
            Raw::Died { signal: None, code: Some(126 | 127), stderr } => {
                return Err(format!("cannot run a worker: {}", stderr.trim()));
            }
            Raw::Died { signal, code, stderr } => {
                let kind = if signal.is_some() { CRASH_SIGNAL } else { CRASH_EXIT };
                (row["kinds"], row["status"], row["code"], row["stderr"]) =
                    (json!([kind]), json!("died"), json!(signal.or(code)), json!(stderr));
                return Ok(row);
            }
        };
        row["seconds"] = json!((seconds * 1000.0).round() / 1000.0);
        for key in ["nodes", "lp_iterations", "discarded_nodes", DROPPED, SERIAL, "root_iterations", "instructions"] {
            row[key] = json!(get(&fields, key).and_then(|text| text.parse::<u64>().ok()));
        }
        for key in ["objective", "first_bound", "root_bound"] {
            row[key] = json!(get(&fields, key).and_then(|text| text.parse::<f64>().ok()));
        }
        row["incumbents"] = json!(get(&fields, "incumbents"));
        let counts = fields.iter().filter_map(|(key, value)| Some((key.strip_prefix("count_")?.to_string(), counted(value)?)));
        row["counts"] = counts.collect();
        let bytes =
            ["status", "objective", "dual_bound", "x"].into_iter().flat_map(|key| get(&fields, key).unwrap_or("-").bytes());
        row["answer"] = json!(format!("{:016x}", crate::bank::digest(bytes)));
        row["status"] = json!(get(&fields, "status").unwrap_or_default());
        let kinds = match protocol::claim(&fields) {
            Err(_) => vec![kind::MALFORMED],
            Ok(claim) => {
                let assessment = assess(&model.case.instance, &claim, &Gap::zero());
                let mut kinds: Vec<&str> =
                    verdict(&model.case.facts, &assessment).into_iter().map(|finding| finding.kind).collect();
                if claim.status == Status::Limit {
                    kinds.push(NO_ANSWER);
                }
                row["finish"] = Finish::of(&claim, &assessment).map_or(Value::Null, |finish| finish.json());
                kinds
            }
        };
        row["kinds"] = json!(kinds);
        Ok(row)
    }
}

/// What a build counts itself: a number, or a part of a whole as `12/9968`.
fn counted(text: &str) -> Option<Value> {
    match text.split_once('/') {
        Some((part, whole)) => Some(json!([part.parse::<f64>().ok()?, whole.parse::<f64>().ok()?])),
        None => Some(json!(text.parse::<f64>().ok()?)),
    }
}

/// Whether an answer with this finding still counts: it needed the tolerances, or there is none.
pub fn passes(kind: &str) -> bool {
    kind.starts_with("numerical.") || kind == NO_ANSWER
}

/// The 97.5% point of Student's t with `freedom` degrees of freedom.
fn student(freedom: f64) -> f64 {
    const TABLE: [f64; 30] = [
        12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160, 2.145, 2.131, 2.120, 2.110,
        2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056, 2.052, 2.048, 2.045, 2.042,
    ];
    // Between two entries the smaller number of degrees counts: the wider interval.
    match freedom as usize {
        0 => f64::INFINITY,
        whole @ 1..=30 => TABLE[whole - 1],
        _ => 1.96 + 2.5 / freedom,
    }
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// The variance of the mean of `values`, and its degrees of freedom.
fn spread(values: &[f64]) -> (f64, f64) {
    let (count, mean) = (values.len() as f64, mean(values));
    let squares: f64 = values.iter().map(|value| (value - mean).powi(2)).sum();
    (squares / (count - 1.0) / count, count - 1.0)
}

/// A mean log ratio with half the width of its 95% interval, which is infinite when there
/// are too few values to tell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub log: f64,
    pub half: f64,
}

impl Reading {
    pub fn of(logs: &[f64]) -> Option<Reading> {
        if logs.is_empty() {
            return None;
        }
        let half = if logs.len() < 3 { f64::INFINITY } else { student(logs.len() as f64 - 1.0) * spread(logs).0.sqrt() };
        Some(Reading { log: mean(logs), half })
    }

    fn high(&self) -> f64 {
        (self.log + self.half).exp()
    }

    pub fn json(&self) -> Value {
        let round = |value: f64| if value.is_finite() { json!((value * 10_000.0).round() / 10_000.0) } else { Value::Null };
        json!({"ratio": round(self.log.exp()), "low": round((self.log - self.half).exp()), "high": round(self.high())})
    }

    /// Whether a model with this reading is a loss: above `limit`, and surely above 1.
    fn flagged(&self, limit: f64) -> bool {
        self.log.exp() > limit && self.log - self.half > 0.0
    }
}

/// The work of one side of a model over the other's, both as logs over seeds, with Welch's interval.
fn against(base: &[f64], new: &[f64]) -> Reading {
    let log = mean(new) - mean(base);
    if base.len() < 2 || new.len() < 2 {
        return Reading { log, half: f64::INFINITY };
    }
    let ((one, free), (other, freed)) = (spread(base), spread(new));
    let both = one + other;
    if both == 0.0 {
        return Reading { log, half: 0.0 };
    }
    let freedom = both.powi(2) / (one.powi(2) / free + other.powi(2) / freed);
    Reading { log, half: student(freedom) * both.sqrt() }
}

/// What the models of an experiment say about one change: the mean over models, the same
/// without the model that helps it most, and the models that lose.
struct Tally {
    models: BTreeMap<String, Reading>,
    apart: Vec<String>,
}

impl Tally {
    fn logs(&self, without: Option<&str>) -> Vec<f64> {
        let counted = |name: &String| !self.apart.contains(name) && Some(name.as_str()) != without;
        self.models.iter().filter(|(name, _)| counted(name)).map(|(_, reading)| reading.log).collect()
    }

    fn reading(&self) -> Option<Reading> {
        Reading::of(&self.logs(None))
    }

    /// The mean and the models that lose, for the reading without what was dropped. Beside `all`, the
    /// reading that flags a model, it names those that it alone would flag.
    fn brief(&self, limit: f64, all: &Tally) -> Value {
        let mut line = self.reading().map_or(json!({}), |reading| reading.json());
        let (flagged, known) = (self.flagged(limit), all.flagged(limit));
        line["flagged_alone"] = flagged.iter().filter(|name| !known.contains(name)).cloned().collect();
        line["flagged"] = json!(flagged);
        line
    }

    fn flagged(&self, limit: f64) -> Vec<String> {
        self.models.iter().filter(|(_, reading)| reading.flagged(limit)).map(|(name, _)| name.clone()).collect()
    }

    fn json(&self, limit: f64) -> Value {
        let mut line = self.reading().map_or(json!({}), |reading| reading.json());
        line["models"] = json!(self.logs(None).len());
        let best = self.models.iter().filter(|(name, _)| !self.apart.contains(name)).min_by(|a, b| a.1.log.total_cmp(&b.1.log));
        if let Some((name, rest)) = best.and_then(|(name, _)| Some((name, Reading::of(&self.logs(Some(name)))?))) {
            line["without_best"] = rest.json();
            line["without_best"]["model"] = json!(name);
        }
        line["flagged"] = json!(self.flagged(limit));
        line["by_model"] = self.models.iter().map(|(name, reading)| (name.clone(), reading.json())).collect();
        line
    }
}

impl Bench<'_> {
    fn name(&self, model: usize) -> String {
        self.models[model].name.clone()
    }

    /// The logs of the work of a setting on a model, or `None` if a solve did not conclude.
    fn logs(&self, model: usize, setting: usize, seeds: &[u64], dropped: bool) -> Option<Vec<f64>> {
        seeds.iter().map(|seed| Some(self.done(self.row(model, setting, *seed)?, dropped)?.ln())).collect()
    }

    /// The LP iterations that these settings kept and dropped at the seeds of the experiment, and in
    /// how many of their solves they dropped any.
    fn apart(&self, settings: &[usize]) -> Value {
        let solves = settings.iter().flat_map(|setting| (0..self.models.len()).map(move |model| (model, *setting)));
        let rows: Vec<&Value> = solves
            .flat_map(|(model, setting)| self.experiment.seeds.iter().filter_map(move |seed| self.row(model, setting, *seed)))
            .collect();
        let sum = |key: &str| rows.iter().filter_map(|row| row[key].as_u64()).sum::<u64>();
        let dropping = rows.iter().filter(|row| row[DROPPED].as_u64() > Some(0)).count();
        json!({"kept": sum("lp_iterations"), "discarded": sum(DROPPED), "solves": rows.len(), "discarding": dropping})
    }

    /// Whether two settings did the same work at every one of these seeds.
    fn unmoved(&self, model: usize, [one, other]: [usize; 2], seeds: &[u64]) -> bool {
        seeds.iter().all(|seed| {
            matches!((self.row(model, one, *seed), self.row(model, other, *seed)), (Some(one), Some(other)) if Self::same(one, other))
        })
    }

    /// One setting against the baseline, setting 0, over the models of `only`. Also returns
    /// the models on which a side did not conclude, by which side that was.
    fn compare(&self, setting: usize, only: &[usize], seeds: &[u64], base: &[u64], dropped: bool) -> (Tally, Value) {
        let mut models = BTreeMap::new();
        let mut unsolved = json!({"baseline": [], "candidate": []});
        for model in only.iter().copied() {
            let name = self.name(model);
            let (old, new) = (self.logs(model, 0, base, dropped), self.logs(model, setting, seeds, dropped));
            for (side, logs) in [("baseline", &old), ("candidate", &new)] {
                if logs.is_none() {
                    if let Some(list) = unsolved[side].as_array_mut() {
                        list.push(json!(name));
                    }
                }
            }
            let (Some(old), Some(new)) = (old, new) else {
                continue;
            };
            // The sides share their seeds, so a run the change does not reach is a pair of the
            // same work. More seeds of the baseline break the pairs, but not where it never does.
            let pairs = || new.iter().zip(&old).map(|(new, old)| new - old).collect::<Vec<_>>();
            let reading = match (seeds == base, self.unmoved(model, [0, setting], seeds)) {
                (true, _) => Reading::of(&pairs()),
                (false, true) => Some(Reading { log: 0.0, half: 0.0 }),
                (false, false) => Some(against(&old, &new)),
            };
            models.extend(reading.map(|reading| (name, reading)));
        }
        (Tally { models, apart: self.experiment.apart.clone() }, unsolved)
    }

    /// The contrast of a design along `signs`, one for each of its runs: the work of the runs
    /// with a plus over those with a minus, for every model on which all of them concluded.
    fn contrast(&self, signs: &[bool], dropped: bool) -> Tally {
        let mut models = BTreeMap::new();
        for model in 0..self.models.len() {
            let seeds = &self.experiment.seeds;
            let Some(runs) = (0..signs.len()).map(|run| self.logs(model, run, seeds, dropped)).collect::<Option<Vec<_>>>() else {
                continue;
            };
            let side = |sign: bool| -> Vec<f64> {
                runs.iter().zip(signs).filter(|(_, on)| **on == sign).flat_map(|(logs, _)| logs.clone()).collect()
            };
            models.insert(self.name(model), against(&side(false), &side(true)));
        }
        Tally { models, apart: self.experiment.apart.clone() }
    }

    /// The runs of a design that did not conclude: for each model, which run at which seed.
    fn stopped(&self, runs: usize) -> BTreeMap<usize, BTreeSet<(usize, u64)>> {
        let mut stopped: BTreeMap<usize, BTreeSet<(usize, u64)>> = BTreeMap::new();
        for model in 0..self.models.len() {
            for (run, seed) in (0..runs).flat_map(|run| self.experiment.seeds.iter().map(move |seed| (run, *seed))) {
                if self.row(model, run, seed).and_then(|row| self.done(row, self.dropped)).is_none() {
                    stopped.entry(model).or_default().insert((run, seed));
                }
            }
        }
        stopped
    }

    /// How the second setting of each of these pairs finished the models, beside the first at the
    /// same seed. A model counts once, for the side that finished less on more of its pairs: its
    /// seeds are no independent witnesses, as the neighbours of a file are none in a benchmark.
    fn finishes(&self, pairs: &[[usize; 2]]) -> Value {
        let mut all = Finishes::default();
        for model in 0..self.models.len() {
            let mut one = Finishes::default();
            for (pair, seed) in pairs.iter().flat_map(|pair| self.experiment.seeds.iter().map(move |seed| (pair, *seed))) {
                let finish = |setting: usize| self.row(model, setting, seed).and_then(|row| Finish::read(&row["finish"]));
                if let (Some(old), Some(new)) = (finish(pair[0]), finish(pair[1])) {
                    one.count(old, new);
                }
            }
            all.vote(&one);
        }
        all.json()
    }

    /// What is wrong with the rows of the experiment: answers that failed, and models whose
    /// conclusions or optima do not agree between solves.
    pub fn faults(&self, solves: &[Solve]) -> Value {
        let mut failed = Vec::new();
        let mut optima: BTreeMap<usize, Vec<f64>> = BTreeMap::new();
        // What the answers leave possible: an optimum (1), no point (2) or points without end (4).
        let mut possible: BTreeMap<usize, u8> = BTreeMap::new();
        for solve in solves {
            let Some(row) = self.rows.get(&self.key(solve)) else {
                continue;
            };
            let passed = |kind: &Value| kind.as_str().is_some_and(passes);
            if !row["kinds"].as_array().is_some_and(|kinds| kinds.iter().all(passed)) {
                failed.push(
                    json!({"model": row["model"], "options": row["options"], "worker": row["worker"], "kinds": row["kinds"]}),
                );
            }
            *possible.entry(solve.model).or_insert(7) &= match row["status"].as_str() {
                Some("optimal") => 1,
                Some("infeasible") => 2,
                Some("unbounded") => 4,
                Some("infeasible_or_unbounded") => 6,
                _ => 7,
            };
            if let Some(value) = Finish::read(&row["finish"]).map(|finish| finish.value) {
                optima.entry(solve.model).or_default().push(value);
            }
        }
        let differ = |values: &Vec<f64>| {
            let bound = |value: Option<&f64>| value.and_then(|value| from_f64(*value)).map(Ext::Finite);
            let (least, most) =
                (bound(values.iter().min_by(|a, b| a.total_cmp(b))), bound(values.iter().max_by(|a, b| a.total_cmp(b))));
            matches!((least, most), (Some(least), Some(most)) if exceeds(&most, &least))
        };
        let apart = |(model, left): &(&usize, &u8)| **left == 0 || optima.get(*model).is_some_and(differ);
        let disagree: Vec<String> = possible.iter().filter(apart).map(|(model, _)| self.name(*model)).collect();
        json!({"failed": failed, "disagree": disagree})
    }

    /// The solves to repeat on every side: the models that took the baseline the least time.
    pub fn repeats(&self) -> Vec<Solve> {
        let seed = self.experiment.seeds[0];
        let time = |model: &usize| self.row(*model, 0, seed).and_then(|row| row["seconds"].as_f64()).unwrap_or(f64::INFINITY);
        // A model without a tree or an LP would repeat itself whatever the solver did.
        let tells = |model: &usize| self.row(*model, 0, seed).is_some_and(|row| row["nodes"].as_u64() > Some(1));
        let mut models: Vec<usize> = (0..self.models.len()).collect();
        models.sort_by(|a, b| tells(b).cmp(&tells(a)).then(time(a).total_cmp(&time(b))));
        models.truncate(self.experiment.repeats);
        let sides = 0..self.settings.len();
        sides.flat_map(|setting| models.iter().map(move |model| Solve { model: *model, setting, seed, again: true })).collect()
    }
}

impl Bench<'_> {
    /// The first solve and the repeat of each of these.
    fn twice<'b>(&'b self, repeats: &'b [Solve]) -> impl Iterator<Item = [&'b Value; 2]> {
        let both = |again: &Solve| Some([self.row(again.model, again.setting, again.seed)?, self.rows.get(&self.key(again))?]);
        repeats.iter().filter_map(both)
    }

    /// How many of these repeats did the work of the first solve again. A build with a clock of
    /// counted work must read the same on its main thread too. What it dropped need not be the same.
    pub fn steady(&self, repeats: &[Solve]) -> usize {
        self.twice(repeats).filter(|[first, again]| Bench::same(first, again) && first[SERIAL] == again[SERIAL]).count()
    }

    /// The repeats that dropped another number of LP iterations than the first solve.
    fn wavering(&self, repeats: &[Solve]) -> Value {
        let differ = self.twice(repeats).filter(|[first, again]| first[DROPPED] != again[DROPPED]);
        differ.map(|[first, again]| json!({"model": first["model"], "kept": first["lp_iterations"], "discarded": [first[DROPPED], again[DROPPED]]})).collect()
    }

    /// The number of the instance of this name.
    pub fn index(&self, name: &str) -> Option<usize> {
        self.models.iter().position(|model| model.name == name)
    }

    /// What each side is: its worker, its options and its variables.
    pub fn sides(&self) -> Value {
        self.settings.iter().map(|side| json!({"worker": side.digest, "options": side.options, "env": side.env})).collect()
    }
}

/// A hash of a worker: of the bytes of every file its command names, and of its other words.
/// Where a build lies does not matter, so the rows of one orb serve another.
fn identity(command: &[String]) -> Result<String, String> {
    let mut parts = Vec::new();
    for part in command {
        match Path::new(part).is_file() {
            true => parts.push(format!("{:016x}", crate::fingerprint(part)?)),
            false => parts.push(part.clone()),
        }
    }
    Ok(format!("{:016x}", crate::bank::digest(parts.join("\0").into_bytes().into_iter())))
}

/// The perf types of this machine's kinds of core, for the worker's count of its instructions.
fn core_types() -> String {
    let of = |kind: &&str| std::fs::read_to_string(format!("/sys/bus/event_source/devices/{kind}/type")).ok();
    let types: Vec<String> = ["cpu_core", "cpu_atom"].iter().filter_map(of).map(|text| text.trim().to_string()).collect();
    if types.is_empty() {
        "0".into()
    } else {
        types.join(",")
    }
}

/// Runs what is missing of an experiment and reads it. Returns the lines to print and whether
/// its line was met, or, without a line, whether the rows can be trusted and nothing is looser.
pub fn run(experiment: &Experiment, cases: Vec<Case>, lab: &Lab, id: &str) -> Result<(Vec<Value>, bool), String> {
    let factors: Vec<&String> = experiment.factor.keys().collect();
    let runs = design(factors.len());
    let mut bench = Bench::open(experiment, cases, lab, id)?;
    let (count, sides) = (bench.models.len(), bench.settings.len());
    let every: Vec<usize> = (0..count).collect();
    let mut base: Vec<u64> = experiment.seeds.iter().chain(&experiment.base_seeds).copied().collect();
    base.sort();
    base.dedup();
    let planned = |models: &[usize], settings: &[usize], seeds: &[u64], base: &[u64]| -> Vec<Solve> {
        // Seeds go first, so that what an interrupted run leaves is of every model.
        let mut all = Vec::new();
        for seed in base {
            for model in models {
                for setting in settings.iter().filter(|setting| **setting == 0 || seeds.contains(seed)) {
                    all.push(Solve { model: *model, setting: *setting, seed: *seed, again: false });
                }
            }
        }
        all
    };
    let mut solves = planned(&every, &(0..sides).collect::<Vec<_>>(), &experiment.seeds, &base);
    bench.run(solves.clone())?;
    let rows = || solves.iter().filter_map(|solve| bench.rows.get(&bench.key(solve)));
    bench.dropped = rows().filter(|row| row["lp_iterations"].is_u64()).all(|row| row[DROPPED].is_u64());
    let repeats = bench.repeats();
    bench.run(repeats.clone())?;
    let repeated = bench.steady(&repeats);

    let limit = experiment.line.map_or(Line::flagged(), |line| line.flag);
    let (mut lines, mut met) = (Vec::new(), true);
    let mut looser: Vec<Value> = Vec::new();
    // How much is dropped depends on timing, so a line has to hold without it too.
    let met_line = |tally: &Tally, kept: &Option<Tally>, losers: &[String]| {
        experiment.line.map(|line| {
            let holds = |reading: Reading| reading.log.exp() <= line.ratio && reading.high() < line.below;
            losers.is_empty() && std::iter::once(tally).chain(kept).all(|tally| tally.reading().is_some_and(holds))
        })
    };
    for (index, name) in experiment.arm.keys().enumerate() {
        let setting = index + 1;
        let (tally, unsolved) = bench.compare(setting, &every, &experiment.seeds, &base, bench.dropped);
        let kept = bench.dropped.then(|| bench.compare(setting, &every, &experiment.seeds, &base, false).0);
        // A model is flagged by chance one time in three, over nineteen of them, so each is
        // looked at again on fresh seeds alone.
        let flagged: Vec<usize> =
            every.iter().copied().filter(|model| tally.flagged(limit).contains(&bench.name(*model))).collect();
        let mut again = json!({});
        let (mut losers, mut unread) = (Vec::new(), json!({}));
        if !flagged.is_empty() {
            let from = base.iter().max().map_or(0, |seed| seed + 1);
            let fresh: Vec<u64> = (from..from + FRESH).collect();
            let more = planned(&flagged, &[0, setting], &fresh, &fresh);
            bench.run(more.clone())?;
            solves.extend(more);
            let (second, unsolved) = bench.compare(setting, &flagged, &fresh, &fresh, bench.dropped);
            // Only a reading clears a model: one that a side did not finish there stays flagged.
            let cleared = |name: &String| second.models.get(name).is_some_and(|reading| !reading.flagged(limit));
            losers = flagged.iter().map(|model| bench.name(*model)).filter(|name| !cleared(name)).collect();
            unread = unsolved;
            again = second.models.iter().map(|(name, reading)| (name.clone(), reading.json())).collect();
        }
        let finish = bench.finishes(&[[0, setting]]);
        let less = Finishes::looser(&finish);
        let mut line = tally.json(limit);
        let held = met_line(&tally, &kept, &losers)
            .map(|held| held && less.is_empty() && unsolved["candidate"].as_array().is_some_and(Vec::is_empty));
        met &= held.unwrap_or(true);
        // Equal counts are not yet the same path: nodes, bounds, status and point must agree too.
        let moved = every.iter().filter(|model| !bench.unmoved(**model, [0, setting], &experiment.seeds));
        let moved: Vec<String> = moved.map(|model| bench.name(*model)).collect();
        line["unmoved"] = json!(count - moved.len());
        line["moved"] = json!(moved);
        line["event"] = json!("arm");
        line["arm"] = json!(name);
        line["unsolved"] = unsolved;
        line["flagged_again"] = json!({"seeds": FRESH, "by_model": again, "unsolved": unread, "failed": losers});
        if let Some(kept) = kept {
            line["kept"] = kept.brief(limit, &tally);
            line["iterations"] = json!({"baseline": bench.apart(&[0]), "candidate": bench.apart(&[setting])});
        }
        line["finish"] = finish;
        line["met"] = json!(held);
        lines.push(line);
        looser.extend(less.into_iter().map(|mut count| {
            count["arm"] = json!(name);
            count
        }));
    }
    let signs = |factor: usize| runs.iter().map(|on| on[factor]).collect::<Vec<bool>>();
    let stopped = bench.stopped(runs.len());
    let on = |run: usize| factors.iter().zip(&runs[run]).filter(|(_, on)| **on).map(|(name, _)| *name).collect::<Vec<_>>();
    let dropped = stopped.iter().map(|(model, stops)| {
        let stops = stops.iter().map(|(run, seed)| json!({"on": on(*run), "seed": seed}));
        (bench.name(*model), stops.collect::<Value>())
    });
    let dropped: Value = dropped.collect();
    // No contrast sees a model that some run did not finish, so what any factor costs there is
    // unknown. While the baseline finished it, no line is met, whatever is saved on the others.
    let lost = stopped.iter().filter(|(_, stops)| stops.iter().any(|(_, seed)| !stops.contains(&(0, *seed))));
    let lost: Vec<String> = lost.map(|(model, _)| bench.name(*model)).collect();
    let mut together = 0.0;
    for (factor, name) in factors.iter().enumerate() {
        let tally = bench.contrast(&signs(factor), bench.dropped);
        let kept = bench.dropped.then(|| bench.contrast(&signs(factor), false));
        together += tally.reading().map_or(0.0, |reading| reading.log);
        let mut line = tally.json(limit);
        let finish = bench.finishes(&partners(&runs, factor));
        let less = Finishes::looser(&finish);
        let held = met_line(&tally, &kept, &tally.flagged(limit)).map(|held| held && less.is_empty() && lost.is_empty());
        met &= held.unwrap_or(true);
        line["event"] = json!("factor");
        line["factor"] = json!(name);
        if let Some(kept) = kept {
            let side = |sign: bool| (0..runs.len()).filter(|run| runs[*run][factor] == sign).collect::<Vec<usize>>();
            line["kept"] = kept.brief(limit, &tally);
            line["iterations"] = json!({"without": bench.apart(&side(false)), "with": bench.apart(&side(true))});
        }
        line["dropped"] = dropped.clone();
        line["lost"] = json!(lost);
        line["finish"] = finish;
        line["met"] = json!(held);
        lines.push(line);
        looser.extend(less.into_iter().map(|mut count| {
            count["factor"] = json!(name);
            count
        }));
    }
    if !factors.is_empty() {
        // Two factors do more or less together than apart when the runs with both or neither
        // differ from those with one. Pairs that the design cannot tell apart share a line.
        let mut pairs: BTreeMap<Vec<bool>, Vec<String>> = BTreeMap::new();
        for one in 0..factors.len() {
            for other in one + 1..factors.len() {
                let both = signs(one).iter().zip(signs(other)).map(|(one, other)| *one == other).collect();
                pairs.entry(both).or_default().push(format!("{} x {}", factors[one], factors[other]));
            }
        }
        for (signs, names) in &pairs {
            if let Some(reading) = bench.contrast(signs, bench.dropped).reading() {
                let mut line = reading.json();
                line["event"] = json!("pair");
                line["pairs"] = json!(names);
                // At 95% one pair in twenty shows something by chance, so a sure one is one at twice the width.
                line["sure"] = json!(reading.log.abs() > 2.0 * reading.half);
                lines.push(line);
            }
        }
        let stack = |dropped: bool| bench.compare(runs.len() - 1, &every, &experiment.seeds, &experiment.seeds, dropped);
        let (tally, unsolved) = stack(bench.dropped);
        let mut line = tally.json(limit);
        if bench.dropped {
            line["kept"] = stack(false).0.brief(limit, &tally);
            line["iterations"] = json!({"baseline": bench.apart(&[0]), "candidate": bench.apart(&[runs.len() - 1])});
        }
        line["event"] = json!("stack");
        line["from_factors"] = json!((together.exp() * 10_000.0).round() / 10_000.0);
        line["unsolved"] = unsolved;
        lines.push(line);
    }
    let faults = bench.faults(&solves);
    let sound = ["failed", "disagree"].iter().all(|key| faults[*key].as_array().is_some_and(Vec::is_empty));
    let steady = repeated == repeats.len();
    let workers: BTreeMap<&String, usize> = bench.settings.iter().rev().map(|setting| (&setting.digest, 0)).collect();
    let line = json!({"event": "work", "experiment": id, "models": count, "settings": sides, "solves": solves.len(),
                      "seeds": experiment.seeds, "base_seeds": base, "threads": experiment.threads(),
                      "workers": workers.keys().collect::<Vec<_>>(), "rows": lab.rows, "measure": if bench.dropped { "lp_iterations with discarded" } else { "lp_iterations" }, "shift": SHIFT,
                      "repeats": {"run": repeats.len(), "same": repeated, "discarded_differs": bench.wavering(&repeats)}, "failed": faults["failed"],
                      "disagree": faults["disagree"], "sound": sound && steady,
                      "looser": looser, "met": experiment.line.map(|_| met && sound && steady)});
    lines.push(line);
    Ok((lines, met && sound && steady && looser.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(one: f64, other: f64) -> bool {
        (one - other).abs() < 1e-3
    }

    #[test]
    fn every_factor_of_a_design_is_read_apart_from_the_others_and_from_every_pair() {
        for count in 1..=FACTORS {
            let runs = design(count);
            assert_eq!(runs.len(), 1 << count.min(4));
            assert!(runs[0].iter().all(|on| !on), "the first run is the baseline");
            assert!(runs[runs.len() - 1].iter().all(|on| *on), "the last run is the stack");
            let sign = |run: &Vec<bool>, factor: usize| if run[factor] { 1 } else { -1 };
            let sum =
                |of: &[usize]| runs.iter().map(|run| of.iter().map(|factor| sign(run, *factor)).product::<i32>()).sum::<i32>();
            for one in 0..count {
                assert_eq!(sum(&[one]), 0, "each factor is on in half of the runs");
                for two in one + 1..count {
                    assert_eq!(sum(&[one, two]), 0);
                    for three in two + 1..count {
                        assert_eq!(sum(&[one, two, three]), 0, "{one} is mixed with {two} and {three} together");
                    }
                }
                // Every run is in one pair, and what else differs in a pair does so both ways alike.
                let pairs = partners(&runs, one);
                let mut met: Vec<usize> = pairs.iter().flatten().copied().collect();
                met.sort();
                assert_eq!(met, (0..runs.len()).collect::<Vec<_>>());
                assert!(pairs.iter().all(|[without, with]| !runs[*without][one] && runs[*with][one]));
                for other in (0..count).filter(|other| *other != one) {
                    let only = |[on, off]: [usize; 2]| {
                        pairs.iter().filter(|pair| runs[pair[on]][other] && !runs[pair[off]][other]).count()
                    };
                    assert_eq!(only([0, 1]), only([1, 0]), "{other} is on more often on one side of {one}");
                    assert!(count > 4 || only([0, 1]) == 0, "{other} could have been left as it is");
                }
            }
        }
    }

    #[test]
    fn two_solves_that_died_did_not_go_the_same_way() {
        let solved = json!({ "status": "optimal", "nodes": 3, "lp_iterations": 40, "answer": "a1" });
        let died = json!({ "status": "died", "nodes": null, "lp_iterations": null, "answer": null });
        assert!(Bench::same(&solved, &solved.clone()));
        assert!(!Bench::same(&solved, &died));
        assert!(!Bench::same(&died, &died.clone()));
    }

    #[test]
    fn intervals_are_those_of_student_and_welch() {
        // Mean 3, variance of the mean 4/3 with two degrees of freedom: 4.303 of its root.
        let reading = Reading::of(&[1.0, 3.0, 5.0]).unwrap();
        assert!(close(reading.log, 3.0) && close(reading.half, 4.303 * (4.0_f64 / 3.0).sqrt()));
        assert_eq!(Reading::of(&[1.0, 2.0]).unwrap().half, f64::INFINITY);
        assert_eq!(Reading::of(&[]), None);
        // Means 1 and 3, variances of the means 1 and 4/3: 2.88 degrees of freedom, read as two.
        let reading = against(&[0.0, 2.0], &[1.0, 3.0, 5.0]);
        assert!(close(reading.log, 2.0) && close(reading.half, 4.303 * (7.0_f64 / 3.0).sqrt()));
        assert!(!Reading { log: 0.5, half: 0.6 }.flagged(1.25) && Reading { log: 0.5, half: 0.4 }.flagged(1.25));
        assert!(!Reading { log: 0.1, half: 0.0 }.flagged(1.25), "a sure loss of a tenth is under the limit");
    }

    /// A worker that says how much work it did by a rule: 1000 iterations and ten for each step
    /// of the seed, times what the options ask for; `drift` adds a number that is never the same.
    const WORKER: &str = r#"while read verb id path options; do
        seed=0 work=1000 drift=0 nodes=5 counts= status=optimal bound=1
        if [ "$TENTH" = on ]; then work=900; fi
        for option in $options; do case $option in
            seed=*) seed=${option#*=};;
            half=on) work=$((work / 2));;
            tenth=on) work=$((work * 9 / 10));;
            worse=on) if grep -q hard "$path"; then work=$((work * 2)); fi;;
            stops=on) if grep -q hard "$path"; then status=limit; fi;;
            stops=late) if [ $seed -gt 3 ] && grep -q hard "$path"; then status=limit; fi;;
            nodes=on) nodes=6;;
            early=on) bound=0.999995;;
            status=*) status=${option#*=};;
            counts=on) counts=discarded_lp_iterations=1000;;
            counts=none) counts=discarded_lp_iterations=0;;
            counts=vary) counts=discarded_lp_iterations=$(date +%N | sed 's/^0*//');;
            serial=on) counts=serial_work=7;;
            serial=vary) counts=serial_work=$(date +%N | sed 's/^0*//');;
            drift=on) drift=$(date +%N | sed 's/^0*//');;
        esac; done
        echo "done $id status=$status objective=1 dual_bound=$bound x=1 nodes=$nodes lp_iterations=$((work + 10 * seed + drift)) $counts"
    done"#;

    /// Runs an experiment over four models of one column on that worker, with the rows in `file`.
    fn trial(experiment: &str, file: &Path) -> (Vec<Value>, bool) {
        trial_of(&["easy", "hard", "last", "other"], experiment, file)
    }

    fn trial_of(models: &[&str], experiment: &str, file: &Path) -> (Vec<Value>, bool) {
        attempt(models, experiment, file).unwrap()
    }

    fn attempt(models: &[&str], experiment: &str, file: &Path) -> Result<(Vec<Value>, bool), String> {
        let experiment: Experiment = toml::from_str(experiment).unwrap();
        experiment.check().unwrap();
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 1024, sanitized: None };
        let spec = json!({"candidate": {"command": ["bash", "-c", WORKER]}, "gone": {"command": ["/no/such/worker"]}});
        let solvers = serde_json::from_value(spec).unwrap();
        let case = |name: &str| {
            let text =
                format!("NAME {name}\nROWS\n N cost\n L row\nCOLUMNS\n x{name} cost 1\n x{name} row 1\nRHS\n r row 1\nENDATA\n");
            Case::certify(&format!("corpus:{name}"), mps::parse(&text).unwrap(), Default::default()).unwrap()
        };
        let lab = Lab { sandbox: &sandbox, solvers: &solvers, jobs: Some(2), processors: vec![], rows: file, reuse: vec![] };
        run(&experiment, models.iter().map(|name| case(name)).collect(), &lab, "trial")
    }

    #[test]
    fn an_experiment_reads_what_its_changes_do_and_is_continued_from_its_rows() {
        let dir = std::env::temp_dir().join(format!("mip-torture-work-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let rows = |name: &str| dir.join(name);
        let repeats = |same: u64| json!({"run": 4, "same": same, "discarded_differs": []});
        let arms = "families = ['x']\ncases = 1\ntime_limit = 5\nseeds = [1, 2, 3]\nline = {ratio = 0.6}\n";
        let (lines, met) = trial(&format!("{arms}[arm.half.options]\nhalf = 'on'\n"), &rows("half"));
        // (510 + 10 seed) / (1010 + 10 seed), a little over a half at each seed, on every model.
        assert!(met, "{lines:?}");
        assert!(lines[0]["ratio"].as_f64().is_some_and(|ratio| (0.51..0.52).contains(&ratio)));
        assert_eq!((&lines[0]["models"], &lines[1]["repeats"]), (&json!(4), &repeats(4)));
        // An interruption cuts the last line off: only that solve is run again.
        let text = std::fs::read_to_string(rows("half")).unwrap();
        assert_eq!(text.lines().count(), 4 * 3 * 2 + 4);
        std::fs::write(rows("half"), &text[..text.len() - 20]).unwrap();
        assert!(trial(&format!("{arms}[arm.half.options]\nhalf = 'on'\n"), &rows("half")).1);
        assert_eq!(std::fs::read_to_string(rows("half")).unwrap().matches("\"event\":\"row\"").count(), 4 * 3 * 2 + 5);
        // Under a line that asks for nothing else, one model that surely loses still stops a change.
        let easy = arms.replace("0.6", "10, below = 1e9");
        assert!(trial(&format!("{easy}[arm.half.options]\nhalf = 'on'\n"), &rows("half")).1);
        let (lines, met) = trial(&format!("{easy}[arm.worse.options]\nworse = 'on'\n"), &rows("worse"));
        assert_eq!((&lines[0]["flagged_again"]["failed"], &lines[0]["unmoved"], met), (&json!(["hard"]), &json!(3), false));
        // So does one that is flagged and that the fresh seeds cannot clear, since it stops on them.
        let (lines, met) = trial(&format!("{easy}[arm.late.options]\nworse = 'on'\nstops = 'late'\n"), &rows("late"));
        assert_eq!((&lines[0]["flagged_again"]["failed"], met), (&json!(["hard"]), false));
        // A change can be a variable of the process as well as an option.
        let (lines, _) = trial(&format!("{arms}[arm.tenth.env]\nTENTH = 'on'\n"), &rows("env"));
        assert!(lines[0]["ratio"].as_f64().is_some_and(|ratio| (0.90..0.91).contains(&ratio)), "{lines:?}");
        // A worker that cannot be started is no solver that crashes.
        let gone = attempt(&["easy"], &format!("{arms}[arm.gone]\nsolver = 'gone'\n"), &rows("gone"));
        assert!(gone.unwrap_err().contains("cannot run a worker"));
        // Another number of nodes is another path, although the LP iterations are the same.
        let (lines, _) = trial(&format!("{arms}[arm.nodes.options]\nnodes = 'on'\n"), &rows("nodes"));
        assert_eq!((&lines[0]["ratio"], &lines[0]["unmoved"]), (&json!(1.0), &json!(0)));
        assert_eq!(lines[0]["moved"], json!(["easy", "hard", "last", "other"]));
        // Nothing proves these models feasible, but two sides that disagree cannot both be right.
        let (lines, met) = trial(&format!("{arms}[arm.none.options]\nstatus = 'infeasible'\n"), &rows("none"));
        assert_eq!(
            (&lines[1]["disagree"], &lines[1]["sound"], met),
            (&json!(["easy", "hard", "last", "other"]), &json!(false), false)
        );
        // Two changes tried together come apart again, and do nothing more as a pair.
        let factors = "families = ['x']\ncases = 1\ntime_limit = 5\nseeds = [1]\n";
        let (lines, met) =
            trial(&format!("{factors}[factor]\nhalf = {{half = 'on'}}\ntenth = {{tenth = 'on'}}\n"), &rows("both"));
        let ratio = |line: usize| lines[line]["ratio"].as_f64().unwrap();
        assert!(met && (0.50..0.52).contains(&ratio(0)) && (0.90..0.91).contains(&ratio(1)), "{lines:?}");
        assert!((0.99..1.01).contains(&ratio(2)) && (0.46..0.47).contains(&ratio(3)), "{lines:?}");
        // Each factor has to meet the line: a gain of a tenth is none of two fifths.
        let both = |ratio: f64| {
            format!("{factors}line = {{ratio = {ratio}}}\n[factor]\nhalf = {{half = 'on'}}\ntenth = {{tenth = 'on'}}\n")
        };
        let (lines, met) = trial(&both(0.6), &rows("both"));
        assert_eq!(
            (&lines[0]["met"], &lines[1]["met"], &lines[4]["met"], met),
            (&json!(true), &json!(false), &json!(false), false)
        );
        assert!(trial(&both(0.95), &rows("both")).1);
        // One that stops a model at its limit has not met it either, whatever it saves on the others.
        let stops = format!(
            "{factors}line = {{ratio = 0.95}}\n[factor]\nhalf = {{half = 'on'}}\ntenth = {{tenth = 'on', stops = 'on'}}\n"
        );
        let (lines, met) = trial(&stops, &rows("stops"));
        assert!(
            (0.90..0.91).contains(&lines[1]["ratio"].as_f64().unwrap()) && lines[1]["high"].as_f64().unwrap() < 1.0,
            "{lines:?}"
        );
        assert_eq!((&lines[1]["met"], &lines[4]["met"], met), (&json!(false), &json!(false), false));
        let stopped = json!({"hard": [{"on": ["tenth"], "seed": 1}, {"on": ["half", "tenth"], "seed": 1}]});
        assert_eq!((&lines[1]["dropped"], &lines[1]["lost"], &lines[0]["met"]), (&stopped, &json!(["hard"]), &json!(false)));
        // Without it the other is read from the rows that are there. A model that the baseline
        // does not finish either is named, and takes nothing from a change.
        let text = std::fs::read_to_string(rows("stops")).unwrap();
        assert!(trial(&stops.replace("tenth = {tenth = 'on', stops = 'on'}\n", ""), &rows("stops")).1);
        assert_eq!(std::fs::read_to_string(rows("stops")).unwrap(), text);
        let never = format!("{factors}line = {{ratio = 0.6}}\noptions = {{stops = 'on'}}\n[factor]\nhalf = {{half = 'on'}}\n");
        let (lines, met) = trial(&never, &rows("never"));
        let stopped = json!({"hard": [{"on": [], "seed": 1}, {"on": ["half"], "seed": 1}]});
        assert_eq!((&lines[0]["dropped"], &lines[0]["lost"], met), (&stopped, &json!([]), true));
        // Work that one side alone counts is not held against it; what both count is.
        let (lines, _) = trial(&format!("{factors}[arm.counts.options]\ncounts = 'on'\n"), &rows("one"));
        assert_eq!((&lines[0]["ratio"], &lines[1]["measure"]), (&json!(1.0), &json!("lp_iterations")));
        let (lines, _) = trial(&format!("{factors}options = {{counts = 'on'}}\n[arm.half.options]\nhalf = 'on'\n"), &rows("two"));
        assert!(lines[0]["ratio"].as_f64().is_some_and(|ratio| (0.75..0.76).contains(&ratio)), "{lines:?}");
        // What each side kept is read apart: 1010 and 510 iterations on each of four models.
        assert!(lines[0]["kept"]["ratio"].as_f64().is_some_and(|ratio| (0.50..0.52).contains(&ratio)), "{lines:?}");
        let side = |kept: u64| json!({"kept": kept, "discarded": 4000, "solves": 4, "discarding": 4});
        assert_eq!(lines[0]["iterations"], json!({"baseline": side(4040), "candidate": side(2040)}));
        // Counts that do not repeat themselves are no measurement.
        let (lines, met) = trial(&format!("{factors}[arm.drift.options]\ndrift = 'on'\n"), &rows("drift"));
        assert_eq!((&lines[1]["repeats"], &lines[1]["sound"], met), (&repeats(2), &json!(false), false));
        // What a build drops can depend on timing: that is named, and the rest still holds. Its serial
        // clock can not.
        let half =
            |option: &str| trial(&format!("{factors}options = {{{option}}}\n[arm.half.options]\nhalf = 'on'\n"), &rows(option));
        let (lines, met) = half("counts = 'vary'");
        assert!(met && lines[0]["kept"]["ratio"].as_f64().is_some_and(|ratio| (0.50..0.52).contains(&ratio)), "{lines:?}");
        let differs = lines[1]["repeats"]["discarded_differs"].as_array().map(Vec::len);
        assert_eq!((&lines[1]["repeats"]["same"], differs), (&json!(4), Some(4)));
        assert_eq!(
            (&half("serial = 'on'").0[1]["repeats"], &half("serial = 'vary'").0[1]["repeats"]),
            (&repeats(4), &repeats(0))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_line_has_to_hold_with_what_was_dropped_and_without_it() {
        let dir = std::env::temp_dir().join(format!("mip-torture-kept-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // Every solve of the baseline keeps 1010 iterations and drops 1000.
        let read = |seeds: &str, line: &str, change: &str| {
            let head = "families = ['x']\ncases = 1\ntime_limit = 5\noptions = {counts = 'on'}\n";
            trial(&format!("{head}seeds = {seeds}\nline = {{{line}}}\n{change}"), &dir.join("rows"))
        };
        for side in ["[arm.change]\noptions = ", "[factor]\nchange = "] {
            let met = |line: &str, change: &str| {
                let (lines, met) = read("[1]", line, &format!("{side}{change}\n"));
                assert_eq!(lines[0]["met"], met, "{lines:?}");
                met
            };
            // Keeping half reads 0.75 with what was dropped and 0.51 without it, dropping nothing 0.50 and 1.
            assert!(met("ratio = 0.8", "{half = 'on'}"));
            assert!(!met("ratio = 0.6", "{half = 'on'}"), "it holds without what was dropped alone");
            assert!(!met("ratio = 0.8", "{counts = 'none'}"), "it holds with what was dropped alone");
            // With one model at 1 the intervals end at 1.013 and 1.031.
            let mixed = |below: &str| met(&format!("ratio = 0.9, below = {below}"), "{half = 'on', worse = 'on'}");
            assert!(mixed("1.04") && !mixed("1.02"), "the upper end counts in both readings");
        }
        // Models are flagged with what was dropped: the hard one reads 1.5 with it and 2 without it.
        let worse = |flag: &str| {
            let line = format!("ratio = 10, below = 1e9, flag = {flag}");
            let (lines, met) = read("[1, 2, 3]", &line, "[arm.worse]\noptions = {worse = 'on'}\n");
            (lines[0]["flagged"].clone(), lines[0]["kept"]["flagged_alone"].clone(), met)
        };
        assert_eq!(worse("1.6"), (json!([]), json!(["hard"]), true));
        assert_eq!(worse("1.25"), (json!(["hard"]), json!([]), false));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_neighbour_is_solved_under_its_number_and_must_be_one_of_a_file_that_is_there() {
        let columns: String = (0..20).map(|col| format!(" x{col} cost {}\n x{col} row 1\n", col + 1)).collect();
        let text = format!("NAME wide\nROWS\n N cost\n L row\nCOLUMNS\n{columns}RHS\n r row 1\nENDATA\n");
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 1024, sanitized: None };
        let solvers = serde_json::from_value(json!({"candidate": {"command": ["bash"]}})).unwrap();
        let lab =
            Lab { sandbox: &sandbox, solvers: &solvers, jobs: None, processors: vec![], rows: Path::new(""), reuse: vec![] };
        let open = |files: &str| {
            let experiment = format!("corpus = 'x'\ntime_limit = 5\nseeds = [1]\nfiles = {files}\n[arm.same]\n");
            let experiment: Experiment = toml::from_str(&experiment).unwrap();
            let case = Case::certify("corpus:wide", mps::parse(&text).unwrap(), Default::default()).unwrap();
            let bench = Bench::open(&experiment, vec![case], &lab, "trial")?;
            Ok::<_, String>(bench.models.iter().map(|model| (model.name.clone(), model.digest.clone())).collect::<Vec<_>>())
        };
        let made = open("['wide', 'wide~1', 'wide~2']").unwrap();
        assert_eq!(made.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["wide", "wide~1", "wide~2"]);
        assert!(made[0].1 != made[1].1 && made[1].1 != made[2].1 && made[0].1 != made[2].1, "{made:?}");
        assert_eq!(open("['wide~2']").unwrap(), made[2..]);
        for (files, why) in [("['other~1']", "there is no model other"), ("['wide~x']", "wide~x is no neighbour of wide")] {
            assert!(open(files).unwrap_err().contains(why));
        }
    }

    #[test]
    fn work_that_is_saved_by_finishing_less_is_not_saved() {
        let dir = std::env::temp_dir().join(format!("mip-torture-less-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let names: Vec<String> = (0..12).map(|index| format!("m{index}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let head = "families = ['x']\ncases = 1\ntime_limit = 5\n";
        // It leaves half of what the kernel allows open on all of twelve models, and answers nothing wrong.
        let arms = format!("{head}seeds = [1, 2, 3]\nline = {{ratio = 0.6}}\n[arm.early.options]\nhalf = 'on'\nearly = 'on'\n");
        let (lines, met) = trial_of(&names, &arms, &dir.join("arms"));
        assert!(lines[0]["ratio"].as_f64().unwrap() < 0.6 && lines[0]["high"].as_f64().unwrap() < 1.0, "{lines:?}");
        let why = json!({"arm": "early", "count": "open", "candidate_alone": 12, "baseline_alone": 0, "pairs": 36});
        assert_eq!((&lines[1]["looser"], &lines[1]["sound"]), (&json!([why]), &json!(true)));
        assert_eq!((&lines[0]["met"], &lines[1]["met"], met), (&json!(false), &json!(false), false));
        // It is refused without a line too. Eleven models are too few to tell, whatever the number of seeds.
        assert!(!trial_of(&names, &arms.replace("line = {ratio = 0.6}\n", ""), &dir.join("arms")).1);
        let (lines, met) = trial_of(&names[1..], &arms, &dir.join("arms"));
        assert_eq!((&lines[0]["finish"]["open"]["candidate"], &lines[1]["looser"], met), (&json!(11), &json!([]), true));
        // Of two factors the one that does it is named, and the other meets its line. So of five,
        // where the runs that are compared differ in more than one.
        for more in ["", "a = {a = '1'}\nb = {b = '1'}\nc = {c = '1'}\n"] {
            let factors =
                format!("{head}seeds = [1]\nline = {{ratio = 1}}\n[factor]\nhalf = {{half = 'on'}}\ntenth = {{tenth = 'on', early = 'on'}}\n");
            let (lines, met) = trial_of(&names, &format!("{factors}{more}"), &dir.join("factors"));
            let line = |name: &str| lines.iter().find(|line| line["factor"] == name).unwrap();
            assert_eq!((&line("half")["met"], &line("tenth")["met"], met), (&json!(true), &json!(false), false), "{lines:?}");
            let looser = lines[lines.len() - 1]["looser"].as_array().unwrap();
            assert!(looser.len() == 1 && looser[0]["factor"] == "tenth" && looser[0]["count"] == "open", "{looser:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_experiment_that_could_not_be_read_is_refused() {
        let refused = |text: &str| toml::from_str::<Experiment>(text).unwrap().check().is_err();
        let base = "corpus = 'x'\ntime_limit = 1\n";
        assert!(!refused(&format!("{base}seeds = [1]\n[arm.a]\n")));
        assert!(refused(&format!("{base}seeds = []\n[arm.a]\n")));
        assert!(refused(&format!("{base}seeds = [1]\n")), "nothing is compared");
        assert!(refused(&format!("{base}seeds = [1]\nfamilies = ['blocks']\ncases = 1\n[arm.a]\n")));
        assert!(refused(&format!("{base}seeds = [1]\n[factor]\na = {{x = '1'}}\nb = {{x = '2'}}\n")));
    }
}
