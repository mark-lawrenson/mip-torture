//! The test loop: draw a case, run solvers on rewrites of it, and judge what they claim.
//!
//! The engine holds no mathematics. It moves instances to workers, hands their
//! replies to the kernel, and applies the battery's policy to the kernel's findings.

use crate::bench::{Finish, Finishes};
use crate::case::{Case, Certificates};
use crate::exact::{self, Lp};
use crate::family::{Draw, Family, FAMILIES, LP_FAMILIES, NAMED_FAMILIES};
use crate::import;
use crate::neighbour::{neighbour, repriced, spread, Change, NEIGHBOURS, REPRICED};
use crate::pool::{Raw, Sandbox, Worker};
use crate::protocol::{self, field, get, Fields};
use crate::sealed::sealed;
use crate::transform::{pull, push, scramble, Link, Mapped, Transform, TRANSFORMS};
use hegel::{Database, HealthCheck, Hegel, Phase, Settings, TestCase, Verbosity};
use mt_kernel::audit::{audit, exact_point, Tier};
use mt_kernel::cert::{proves_unbounded, tree_bound};
use mt_kernel::model::{Instance, Row, Sense};
use mt_kernel::mps;
use mt_kernel::num::{approx, parse_decimal, q, ratio, Ext, Q};
use mt_kernel::rules::{assess, compare, exceeds, kind, verdict, Assessment, Basis, Claim, Facts, Finding, Gap, Status, Upper};
use num_traits::Signed;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

// The kinds of finding the engine adds to the kernel's.
pub const CRASH_SIGNAL: &str = "crash.signal";
pub const CRASH_EXIT: &str = "crash.exit";
pub const HANG: &str = "hang.deadline";
/// "Optimal" where a proven point is better by 0.01 or more, inside the kernel's tolerance: see `lost`.
pub const LOST_OPTIMUM: &str = "lost.optimum";
/// The same for a loss between 1e-5 and 0.01, or one that is only inexact, which no policy can fail.
pub const LOST_SLIGHTLY: &str = "lost.slightly";
pub const TIME_EXCEEDED: &str = "limit.time-exceeded";
pub const NO_ANSWER: &str = "incomplete.no-answer";
pub const MUST_SOLVE: &str = "incomplete.must-solve";
pub const REFERENCE_UNAVAILABLE: &str = "reference.unavailable";
pub const HARNESS_ERROR: &str = "harness.error";
/// The solver of a run that the battery's baseline takes the place of.
const BASELINE: usize = usize::MAX;
/// The name findings are counted under when they blame no run.
const HARNESS: &str = "harness";
pub const SEARCH_REJECTED: &str = "harness.search-rejected";
/// What the stored certificates of a corpus file `<name>.mps` are called: `<name>.cert.json`.
const CERTIFICATE: &str = "cert.json";

/// What a process solves before it is timed: two columns, and a relaxation that is
/// not integral. It is never timed and never judged.
const WARM: &str =
    "NAME warm\nROWS\n N obj\n G r\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n x r 1\n MARKER 'MARKER' 'INTEND'\n \
                    y obj 1\n y r 1\nRHS\n RHS r 1.5\nBOUNDS\n LO BND x 0\n UP BND x 3\n LO BND y 0\n UP BND y 1\nENDATA\n";

/// A worker command and the options to vary on it. Each option is sent with one of
/// its values, drawn per run; a failure shrinks toward the first value.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SolverSpec {
    pub command: Vec<String>,
    #[serde(default)]
    pub options: BTreeMap<String, Vec<String>>,
}

/// A battery: what to generate, what to run it on, for how long, and what fails.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Battery {
    pub solvers: Vec<String>,
    #[serde(skip)]
    pub diagnostics: bool,
    /// The tracking reading of the panel: integral and gap of each run (`--track`).
    #[serde(skip)]
    pub track: bool,
    /// Whether this run may read models that `sealed` holds back (`--look`).
    #[serde(skip)]
    pub look: bool,
    /// Benchmark seed and number of files to load, in queue order.
    #[serde(skip)]
    pub sample: Option<(u64, u64)>,
    /// Regression bank for generated models. LP methods must not replay MIPs as relaxations.
    pub bank: Option<String>,
    /// The exact solver consulted when the certificates of a case leave its optimum open.
    pub reference: Option<String>,
    /// The solver that says what must be solved: when a run stops without a
    /// conclusion and this solver reaches one on the same text in a fraction of the
    /// time, the run fails with `incomplete.must-solve`. Normally pinned upstream.
    pub baseline: Option<String>,
    /// The fraction: the baseline gets `time_limit / must_solve_factor` seconds.
    #[serde(default = "Battery::default_must_solve_factor")]
    pub must_solve_factor: f64,
    /// Kinds of finding that a run is not failed for when the baseline earns the same
    /// in its place: on the same text, under the same options, next to the same other
    /// runs. The baseline's own bugs are not a change's. `batteries/skips.toml` lists
    /// those of upstream, and a battery held against upstream gets them from there.
    #[serde(default)]
    pub skip: Vec<String>,
    /// Hold a solver to what the baseline gets right and to nothing else: any finding that
    /// fails is skipped when the baseline, in the place of the run it blames, earns one that
    /// is as bad (`harm`). For families that upstream fails on by the hundred, where a list
    /// of its known bugs would never end. Nothing that is skipped so is stored.
    #[serde(default)]
    pub regressions: bool,
    /// Kinds the first solver of a benchmark is known for and a change of it has fixed:
    /// the first solver is not failed for one, the pair is not compared, and every
    /// other solver is failed for it as for any kind.
    #[serde(default)]
    pub fixed: Vec<String>,
    /// Give the baseline every text a solver gets too, and count how often each gives no
    /// answer: see `Answers`. It decides nothing, and costs up to a third of the cases.
    #[serde(default)]
    pub compare_answers: bool,
    /// Seconds a solver may take beyond its limit before that is a finding.
    #[serde(default = "Battery::default_grace")]
    pub grace: f64,
    /// The address space, in megabytes, a worker and its solver may use.
    #[serde(default = "Battery::default_memory_mb")]
    pub memory_mb: u64,
    /// Empty means every one of `FAMILIES`, or none if the battery has a corpus.
    #[serde(default)]
    pub families: Vec<String>,
    /// A directory of `.mps` files to take instances from as well; `{corpus}` is
    /// `$MT_CORPUS`. Files outside the strict subset are restated by `import`. What is
    /// proven about a file is what `<name>.cert.json` next to it proves, which
    /// `mip-torture certify` writes and the kernel checks on every load. A battery of
    /// corpus files alone takes them in turn, in an order the seed decides.
    #[serde(default)]
    pub corpus: Option<String>,
    /// The changes that make a neighbour of a corpus file, each applied to a case with
    /// probability one half: see `neighbour.rs`. A corpus is public, and what keeps a
    /// solver from being fitted to it is that it is never given the files themselves.
    /// A battery that lists `reprice` therefore refuses a file that has too few columns
    /// with a cost for repricing to change it.
    #[serde(default = "Battery::all_neighbours")]
    pub neighbours: Vec<String>,
    /// The bracket of a benchmark: a pair of times is compared only if one of the two
    /// solvers took at least this many seconds. A neighbour of a long model is often a
    /// short one, and a verdict on long models must not be made of those. Which of
    /// the two took long does not matter, so identical solvers still come out even.
    /// With or without it, a pair that neither solver concluded on is not compared.
    #[serde(default)]
    pub at_least: f64,
    /// The processors each job of a benchmark is held on. One by default: both solvers
    /// of every pair run on the processor of their job. A battery that times solvers
    /// with several threads gives each job as many processors as they use, one thread of
    /// a core each where the machine has that many cores, and no other job gets them.
    #[serde(default = "Battery::default_processors")]
    pub processors: u64,
    /// How often a battery of corpus files alone takes each file before it is done.
    #[serde(default = "Battery::default_passes")]
    pub passes: u64,
    /// Multiplies the most columns, rows and blocks a family may draw. At 1 an instance
    /// has at most a dozen columns and most are solved in presolve; larger sizes reach
    /// the cuts, the heuristics and the tree.
    #[serde(default = "Battery::default_size")]
    pub size: i64,
    #[serde(default = "Battery::all_transforms")]
    pub transforms: Vec<String>,
    /// Whether every run sees fresh random names. Off only to demonstrate what it defeats.
    #[serde(default = "Battery::yes")]
    pub scramble: bool,
    /// The least and the most runs per case.
    #[serde(default = "Battery::default_runs")]
    pub runs: [i64; 2],
    /// The time limit, in seconds, given to a solver for one run.
    #[serde(default = "Battery::default_time_limit")]
    pub time_limit: f64,
    /// The time limit, in seconds, given to the reference. Small cases take it
    /// milliseconds; the ones it cannot settle, such as unbounded ones, take it all.
    #[serde(default = "Battery::default_reference_time_limit")]
    pub reference_time_limit: f64,
    /// How many of every hundred cases that their certificates leave open are searched
    /// for a proof by the harness's own exact branch and bound. A case on which two
    /// runs contradict each other is always searched.
    #[serde(default = "Battery::default_search")]
    pub search: i64,
    /// The most parts one search explores.
    #[serde(default = "Battery::default_search_nodes")]
    pub search_nodes: u64,
    /// How many of every hundred cases that are still open after that go to the
    /// reference. A case on which two runs contradict each other always goes.
    #[serde(default = "Battery::default_reference_audit")]
    pub reference_audit: i64,
    /// Processes to test with, each on its own shard of the seed. Zero means one per core.
    #[serde(default)]
    pub jobs: u64,
    /// The longest a failure is shrunk for, in seconds. What is kept is the smallest
    /// failing instance found by then.
    #[serde(default = "Battery::default_shrink_seconds")]
    pub shrink_seconds: f64,
    /// The testing budget in seconds.
    #[serde(default = "Battery::default_seconds")]
    pub seconds: u64,
    #[serde(default = "Battery::default_cases")]
    pub cases_per_round: u64,
    /// `fail` or `record` per kind, or per group as `group.*`. Unlisted kinds fail.
    #[serde(default)]
    pub policy: BTreeMap<String, String>,
}

impl Battery {
    fn all_neighbours() -> Vec<String> {
        NEIGHBOURS.iter().map(|(name, _)| name.to_string()).collect()
    }
    fn all_transforms() -> Vec<String> {
        TRANSFORMS.iter().map(|(name, _)| name.to_string()).collect()
    }
    fn yes() -> bool {
        true
    }
    fn default_size() -> i64 {
        1
    }
    fn default_passes() -> u64 {
        1
    }
    fn default_processors() -> u64 {
        1
    }
    fn default_runs() -> [i64; 2] {
        [1, 3]
    }
    fn default_time_limit() -> f64 {
        5.0
    }
    fn default_reference_time_limit() -> f64 {
        1.0
    }
    fn default_must_solve_factor() -> f64 {
        10.0
    }
    fn default_grace() -> f64 {
        2.0
    }
    fn default_memory_mb() -> u64 {
        4096
    }
    fn default_search() -> i64 {
        100
    }
    fn default_search_nodes() -> u64 {
        300
    }
    fn default_reference_audit() -> i64 {
        5
    }
    fn default_shrink_seconds() -> f64 {
        60.0
    }
    fn default_seconds() -> u64 {
        60
    }
    fn default_cases() -> u64 {
        200
    }

    pub fn fails(&self, kind: &str) -> bool {
        // A lost optimum fails only where upstream, asked as for any skip, has none.
        let asks = || self.regressions || self.skip.iter().any(|skip| skip == LOST_OPTIMUM);
        if kind == LOST_SLIGHTLY || (kind == LOST_OPTIMUM && !asks()) {
            return false;
        }
        let group = format!("{}.*", kind.split('.').next().unwrap_or(kind));
        let action = self.policy.get(kind).or_else(|| self.policy.get(&group)).or_else(|| self.policy.get("*"));
        action.is_none_or(|action| action != "record")
    }

    /// Whether a finding of this kind is one to ask the baseline about before it fails a run.
    pub fn skips(&self, kind: &str) -> bool {
        (self.regressions || self.skip.iter().any(|skip| skip == kind)) && self.fails(kind)
    }
}

/// How bad a finding is for whoever asked the solver: 1 for no answer, 2 for a wrong one or one
/// that cannot be read, 3 for a process that ended or never did.
fn harm(kind: &str) -> u8 {
    match kind {
        CRASH_SIGNAL | CRASH_EXIT | HANG => 3,
        kind::ERROR_STATUS | TIME_EXCEEDED | NO_ANSWER | MUST_SOLVE => 1,
        _ => 2,
    }
}

/// Whether the value `one` is worse than `other` by more than 1e-5, whatever their size.
fn behind(one: &Ext, other: &Ext) -> bool {
    matches!((one, other), (Ext::Finite(one), Ext::Finite(other)) if one - other > ratio(1, 100_000))
}

/// What "optimal" at the point `x`, worth `value` in min-form, lost to the proven point `best`, and
/// the kind of finding that is. The kernel allows 1e-5 of the objective, which is a hundred units
/// at 1e7. Nothing is lost where
/// - the loss is at most 1e-5, or what the objective of `x` can be off by in doubles;
/// - the terms of a row are so large at `best` that doubles can't hold it to 1e-6, so that a solver
///   may refuse the point;
/// - reduced costs and multipliers under HiGHS's dual tolerance, 1e-7, explain the loss.
fn lost(instance: &Instance, x: &[Q], value: &Q, best: &[Q]) -> Option<(&'static str, Q)> {
    let loss = value - instance.min_form(&instance.objective(best));
    // Each term and each addition can be off by 2^-52 of the sum of the absolute terms.
    let rounding = |terms: usize, size: Q| ratio(terms as i64 + 2, 1 << 52) * size;
    let costs: Vec<Q> = instance.cols.iter().zip(x).map(|(col, value)| (&col.cost * value).abs()).collect();
    let room = rounding(costs.iter().filter(|cost| **cost > q(0)).count(), costs.iter().sum::<Q>() + instance.offset.abs());
    if loss <= ratio(1, 100_000) + room {
        return None;
    }
    let size = |row: &Row| row.coefs.iter().map(|(col, coef)| (coef * &best[*col]).abs()).sum::<Q>();
    if instance.rows.iter().any(|row| rounding(row.coefs.len(), size(row)) > ratio(1, 1_000_000)) {
        return None;
    }
    let columns: Q = x.iter().zip(best).map(|(one, other)| (one - other).abs()).sum();
    let rows: Q = instance.rows.iter().map(|row| (instance.activity(row, x) - instance.activity(row, best)).abs()).sum();
    if loss <= ratio(1, 10_000_000) * (columns + rows) {
        return None;
    }
    Some((if loss < ratio(1, 100) { LOST_SLIGHTLY } else { LOST_OPTIMUM }, loss))
}

/// Whether an answer `x` worth `value` that lost to a point worth `best` may be inexact only: it keeps
/// the tolerances, that of a row relative to its size, and loses at most 1e-6 of the optimum's size.
/// Its integers decide.
fn maybe_inexact(instance: &Instance, x: &[Q], value: &Q, best: &Q) -> bool {
    value - best <= best.abs() * ratio(1, 1_000_000) && audit(instance, x).tier <= Tier::Soft
}

/// A finding that fails the battery, with everything needed to reproduce it.
#[derive(Clone, Debug)]
pub struct Failure {
    pub kind: String,
    pub detail: String,
    pub family: String,
    pub solver: String,
    pub options: Fields,
    /// The MPS text the solver was given.
    pub text: String,
    pub certificates: Certificates,
}

#[derive(Debug, Default)]
pub struct Stats {
    pub cases: u64,
    /// A hash of every text these cases gave a solver. Hegel's own draws repeat themselves.
    pub texts: BTreeSet<u64>,
    pub runs: u64,
    pub reference_calls: u64,
    /// Exact searches for a proof, and points that were polished into exact ones.
    pub searches: u64,
    pub polished: u64,
    /// Cases that ended with their optimum proven, and cases that did not.
    pub settled: u64,
    pub open: u64,
    /// Generated cases and shrink attempts have different sampling distributions.
    pub kinds: BTreeMap<&'static str, u64>,
    pub shrink_kinds: BTreeMap<&'static str, u64>,
    /// The first finding of each kind, so that recorded kinds are not just a count.
    pub examples: BTreeMap<&'static str, String>,
    /// The same counts per solver; findings that blame no run are under "harness".
    pub by_solver: BTreeMap<String, BTreeMap<&'static str, u64>>,
    /// How many of them were skipped: the baseline earned the same in the run's place.
    pub skipped: BTreeMap<&'static str, u64>,
    pub answers: Answers,
    pub reach: Reach,
}

/// How far into the solver the runs of a battery got, by its own work counters. A gate
/// that passes says nothing about code its instances never reach, and most of them end in
/// presolve or at the root.
#[derive(Debug, Default, Serialize)]
pub struct Reach {
    /// Replies that stated their work.
    pub runs: u64,
    /// Runs that ended without one simplex iteration, in presolve or before the first LP.
    pub no_lp: u64,
    /// Runs with more than one node in the search tree, and with more than a hundred.
    pub branched: u64,
    pub deep: u64,
    pub nodes: u64,
    pub lp_iterations: u64,
    /// Runs that solved the model again without presolve, because their first result was in
    /// doubt. The second solve hides a fault of presolve that the first one had.
    pub solved_again: u64,
}

impl Reach {
    fn count(&mut self, fields: &Fields) {
        let count = |key| get(fields, key).and_then(|text| text.parse::<u64>().ok());
        self.solved_again += count("solved_again").unwrap_or(0);
        let Some(iterations) = count("lp_iterations") else {
            return;
        };
        // A model without integers has no tree, and its reply no count of nodes.
        let nodes = count("nodes").unwrap_or(0);
        self.runs += 1;
        self.no_lp += u64::from(iterations == 0);
        self.branched += u64::from(nodes > 1);
        self.deep += u64::from(nodes > 100);
        self.nodes += nodes;
        self.lp_iterations += iterations;
    }
}

/// How often the solvers of a battery and its baseline gave no answer, on the same texts
/// under the same options. No answer is recorded and fails nothing, so a change that made
/// it more frequent would pass unseen; and how frequent it is depends on the seed and the
/// machine, so only the baseline's count beside it says whether it did.
#[derive(Debug, Default, Serialize)]
pub struct Answers {
    pub runs: u64,
    /// Runs without an answer, of the solvers and of the baseline.
    pub solvers: u64,
    pub baseline: u64,
    /// Those of them that the other side answered.
    pub solvers_alone: u64,
    pub baseline_alone: u64,
    /// How the baseline and the solvers finished the texts both called optimal.
    #[serde(skip)]
    pub finishes: Finishes,
}

/// One instance as every solver of the battery answered it, for `bench`.
#[derive(Clone, Debug)]
pub struct Measured {
    pub family: String,
    /// A hash of the text every solver was given.
    pub text: u64,
    pub cols: usize,
    pub rows: usize,
    /// In the order of the battery's solvers.
    pub runs: Vec<Timed>,
    /// Findings that blame no run.
    pub unblamed: Vec<&'static str>,
    /// Kinds the battery skips that the first solver earned here: the pair is not compared.
    pub skipped: Vec<&'static str>,
}

/// The reply keys for work a solver did and left out of `nodes` and `lp_iterations`. The
/// second is a total that includes the heuristic and separation iterations after it.
pub const DISCARDED: [&str; 4] =
    ["discarded_nodes", "discarded_lp_iterations", "discarded_heuristic_lp_iterations", "discarded_sepa_lp_iterations"];

#[derive(Clone, Debug, Default)]
pub struct Timed {
    /// From the request to the reply, as the harness saw it.
    pub seconds: Option<f64>,
    pub nodes: Option<u64>,
    pub lp_iterations: Option<u64>,
    pub ipm_iterations: Option<u64>,
    pub crossover_iterations: Option<u64>,
    /// The counts of `DISCARDED`, in its order.
    pub discarded: [Option<u64>; 4],
    /// With `--track`: the primal-dual integral HiGHS reports, its final relative gap,
    /// and each (seconds by its clock, gap) at which the gap fell.
    pub integral: Option<f64>,
    pub gap: Option<f64>,
    pub gap_trace: Option<Vec<(f64, f64)>>,
    /// A fingerprint of the answer text alone, independent of request id and work counters.
    pub answer: Option<String>,
    /// Whether the solver reached a conclusion.
    pub concluded: bool,
    /// How it finished, if it called its answer optimal.
    pub finish: Option<Finish>,
    pub kinds: Vec<&'static str>,
    /// The signal or exit code of a solver that died, and the end of what it wrote to stderr.
    pub died: Option<String>,
}

impl Timed {
    fn observe(raw: &Raw) -> Self {
        let Raw::Reply { fields, seconds } = raw else { return Self { concluded: true, ..Self::default() } };
        let count = |key| get(fields, key).and_then(|text| text.parse().ok());
        let number = |key| get(fields, key).and_then(|text| text.parse::<f64>().ok()).filter(|value| !value.is_nan());
        let trace = get(fields, "gap_trace").and_then(|text| {
            let fall = |pair: &str| {
                let (seconds, gap) = pair.split_once(':')?;
                Some((seconds.parse::<f64>().ok()?, gap.parse::<f64>().ok()?))
            };
            text.split(',').map(fall).collect::<Option<Vec<_>>>()
        });
        let bytes = ["status", "objective", "dual_bound", "x"]
            .into_iter()
            .flat_map(|key| get(fields, key).unwrap_or_default().bytes().chain([0]));
        Self {
            seconds: Some(*seconds),
            nodes: count("nodes"),
            lp_iterations: count("lp_iterations"),
            ipm_iterations: count("ipm_iterations"),
            crossover_iterations: count("crossover_iterations"),
            discarded: DISCARDED.map(count),
            integral: number("integral"),
            gap: number("gap"),
            gap_trace: trace,
            answer: Some(format!("{:016x}", crate::bank::digest(bytes))),
            concluded: true,
            finish: None,
            kinds: Vec::new(),
            died: None,
        }
    }
}

#[derive(Clone)]
struct Run {
    /// Which of the battery's solvers, or `BASELINE`.
    solver: usize,
    options: Fields,
    instance: Instance,
    text: String,
    certificates: Certificates,
    /// How its columns come from those of the case.
    links: Vec<Link>,
}

/// The turns of a benchmark of corpus files alone, which the jobs of one run take
/// from one queue: with a share each, the job that drew the long files was left
/// with them while the others had finished. A turn belongs to the job that creates
/// the file of its number in `claims`, a directory made for the run.
pub struct Queue {
    claims: std::path::PathBuf,
    next: usize,
    end: usize,
}

impl Queue {
    pub fn new(claims: std::path::PathBuf, end: usize) -> Queue {
        Queue { claims, next: 0, end }
    }

    /// The next turn that no job has taken, which is then this one's; `None` when all are taken.
    pub fn take(&mut self) -> Result<Option<usize>, String> {
        while self.next < self.end {
            let turn = self.next;
            self.next += 1;
            match std::fs::OpenOptions::new().write(true).create_new(true).open(self.claims.join(turn.to_string())) {
                Ok(_) => return Ok(Some(turn)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(format!("the queue {}: {error}", self.claims.display())),
            }
        }
        Ok(None)
    }
}

pub struct Engine {
    battery: Battery,
    families: Vec<(&'static str, Family)>,
    transforms: Vec<Transform>,
    neighbours: Vec<Change>,
    solvers: Vec<(String, SolverSpec, Worker)>,
    reference: Option<Worker>,
    baseline: Option<(String, SolverSpec, Worker)>,
    pub stats: Stats,
    /// The kind being shrunk: once a failure is found, only this kind counts.
    target: Option<&'static str>,
    /// The solver being shrunk against, so that a failure cannot shrink into another solver's.
    culprit: Option<String>,
    last: Option<Failure>,
    /// How many rounds have been tested or timed. Every other tested one draws as the
    /// benchmark does, and who is timed first changes with the round.
    rounds: u64,
    corpus: Vec<Case>,
    /// Corpus files that were left out, each with the reason.
    pub refused: Vec<(String, String)>,
    /// The order a battery of corpus files alone takes them in, how many it has
    /// taken, and the turn of the last one that was not a step of shrinking.
    order: Vec<usize>,
    turn: usize,
    pinned: usize,
    /// The turns this job's share of the corpus begins and ends at.
    share: [usize; 2],
    /// The queue a benchmark's jobs take their turns from, and whether the turn in
    /// `pinned` was taken from it and is still to be timed.
    queue: Option<Queue>,
    held: bool,
    /// Observations in execution order, before findings are assigned to solvers.
    clock: Vec<Timed>,
    measured: Vec<Measured>,
    /// When to stop generating cases. Shrinking a failure already found goes on past it,
    until: Option<Instant>,
    /// but only until here.
    shrink_until: Option<Instant>,
    /// Solver and kind of what this session has reported, which later rounds only count.
    reported: BTreeSet<(String, String)>,
    incidental_crashes: Vec<Failure>,
    /// The first skipped finding of each kind, as the failure it would have been.
    skipped: Vec<Failure>,
    /// Whether a benchmark is timing: its baseline is asked about skipped kinds alone.
    measuring: bool,
    /// What the baseline said to the texts of the case judged last, by run: see `witness`.
    witnessed: BTreeMap<usize, Witness>,
    /// The best proven point of the case that was judged last, in the columns of the case, and its
    /// min-form value; and for each run that lost an optimum, that point in the columns of the run.
    best: Option<(Q, Vec<Q>)>,
    convicting: BTreeMap<usize, Vec<Q>>,
}

/// The baseline's answer to the text of one run.
#[derive(Clone, Debug, Default)]
struct Witness {
    /// Whether it stopped without a conclusion.
    silent: bool,
    finish: Option<Finish>,
    /// An exactly feasible point of the run's instance, if its answer led to one.
    point: Option<Vec<Q>>,
}

impl Witness {
    fn new(run: &Run, claim: &Claim) -> (Witness, Assessment) {
        // The gap decides only what "optimal" claims, and nothing is held against the baseline here.
        let assessment = assess(&run.instance, claim, &Gap::zero());
        (Witness { silent: claim.status == Status::Limit, finish: Finish::of(claim, &assessment), point: None }, assessment)
    }
}

fn named<T: Copy>(wanted: &[String], all: &[(&'static str, T)], what: &str) -> Result<Vec<(&'static str, T)>, String> {
    let find =
        |name: &String| all.iter().find(|(known, _)| known == name).copied().ok_or_else(|| format!("unknown {what} {name:?}"));
    wanted.iter().map(find).collect()
}

fn finding(kind: &'static str, detail: String) -> Finding {
    Finding { kind, detail }
}

impl Engine {
    pub fn new(battery: Battery, specs: &BTreeMap<String, SolverSpec>, sandbox: &Sandbox) -> Result<Engine, String> {
        let sandbox = &Sandbox { memory_mb: battery.memory_mb, ..sandbox.clone() };
        if let Some(path) = &sandbox.sanitized {
            if !battery.solvers.iter().all(|name| specs.get(name).is_some_and(|spec| spec.command == [path.to_string_lossy()])) {
                return Err("--sanitize requires only candidate solvers (candidate or candidate-fast)".into());
            }
        }
        let spawn = |name: &String| {
            let spec = specs.get(name).ok_or_else(|| format!("unknown solver {name:?}"))?;
            let worker = Worker::spawn(&spec.command, sandbox).map_err(|error| format!("cannot start {name}: {error}"))?;
            Ok::<_, String>((name.clone(), spec.clone(), worker))
        };
        let solvers = battery.solvers.iter().map(spawn).collect::<Result<Vec<_>, _>>()?;
        if solvers.is_empty() || battery.runs[0] < 1 || battery.runs[1] < battery.runs[0] {
            return Err("a battery needs at least one solver and at least one run per case".into());
        }
        let reference = battery.reference.as_ref().map(spawn).transpose()?.map(|(_, _, worker)| worker);
        let mut baseline = battery.baseline.as_ref().map(spawn).transpose()?;
        // A baseline that cannot answer shares no bug, so every bug of upstream it was
        // there to excuse would fail the solver under test: the harness cannot do its job.
        if let Some((name, spec, worker)) = &mut baseline {
            let options: Fields = spec.options.iter().filter_map(|(key, values)| Some(field(key, values.first()?))).collect();
            let missing = spec.command.first().filter(|path| path.starts_with('/') && !std::path::Path::new(path).exists());
            match (missing, worker.solve(WARM, &options, Duration::from_secs(60))) {
                (None, Ok(Raw::Reply { .. })) => {}
                (Some(path), _) => return Err(format!("the baseline {name} is missing: no worker at {path}")),
                (None, Ok(raw)) => return Err(format!("the baseline {name} failed its warm-up solve: {raw:?}")),
                (None, Err(error)) => return Err(format!("the baseline {name} failed its warm-up solve: {error}")),
            }
        }
        let (mut corpus, mut refused) = (Vec::new(), Vec::new());
        if let Some(dir) = &battery.corpus {
            let reprices = battery.neighbours.iter().any(|name| name == "reprice");
            let mut files: Vec<_> = std::fs::read_dir(dir)
                .map_err(|error| format!("corpus {dir}: {error}"))?
                .filter_map(|entry| Some(entry.ok()?.path()))
                .filter(|path| path.extension().is_some_and(|extension| extension == "mps"))
                .collect();
            files.sort();
            let names: Vec<String> =
                files.iter().filter_map(|path| Some(path.file_stem()?.to_string_lossy().into_owned())).collect();
            let held = sealed(&names);
            if !held.is_empty() && !battery.look {
                return Err(format!(
                    "corpus {dir} holds {} sealed models, which are read only with --look \"<why>\", such as {}",
                    held.len(),
                    held[..held.len().min(5)].join(", ")
                ));
            }
            if let Some((seed, count)) = battery.sample {
                if count == 0 || count > files.len() as u64 {
                    return Err(format!("--sample needs 1 to {} files in {dir}", files.len()));
                }
                // Draw the prefix of the full queue before parsing large exact models.
                let mut order: Vec<_> = (0..files.len()).collect();
                order.sort_by_key(|index| spread(seed, *index));
                files = order[..count as usize].iter().map(|&i| files[i].clone()).collect();
            }
            for path in files {
                let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                let loaded = std::fs::read_to_string(&path)
                    .map_err(|error| error.to_string())
                    // A file the kernel refuses is restated under the conventions of `import`.
                    .and_then(|text| {
                        mps::parse(&text).or_else(|strict| import::read(&text).map_err(|loose| format!("{strict}; {loose}")))
                    })
                    // A battery that reprices takes only the files that repricing changes.
                    .and_then(|instance| match reprices && !repriced(&instance) {
                        true => Err(format!("fewer than {REPRICED} of its columns have a cost, so repricing leaves it as it is")),
                        false => Ok(instance),
                    })
                    .and_then(|instance| {
                        let stored = match std::fs::read_to_string(path.with_extension(CERTIFICATE)) {
                            Ok(text) => {
                                let value = serde_json::from_str(&text).map_err(|error| format!("its certificates: {error}"))?;
                                Certificates::from_json(&value)?
                            }
                            Err(_) => Certificates::default(),
                        };
                        // A stored proof the kernel refuses is of another version of the file.
                        Case::certify(&format!("corpus:{name}"), instance, stored).map_err(|reason| {
                            format!("{reason}; if the file changed, delete its .{CERTIFICATE} and certify again")
                        })
                    });
                match loaded {
                    Ok(case) => corpus.push(case),
                    Err(reason) => refused.push((name, reason)),
                }
            }
            if battery.sample.is_some() && !refused.is_empty() {
                return Err(format!("sampled file {} refused: {}", refused[0].0, refused[0].1));
            }
            if corpus.is_empty() {
                let reasons: Vec<String> = refused.iter().map(|(name, reason)| format!("{name}: {reason}")).collect();
                return Err(format!("corpus {dir} has no instance that can be used\n{}", reasons.join("\n")));
            }
        }
        let families = match (battery.families.is_empty(), corpus.is_empty()) {
            (true, true) => FAMILIES.to_vec(),
            (true, false) => Vec::new(),
            (false, _) => named(&battery.families, &[&FAMILIES[..], &LP_FAMILIES[..], &NAMED_FAMILIES[..]].concat(), "family")?,
        };
        let transforms =
            named(&battery.transforms, &TRANSFORMS, "transform")?.into_iter().map(|(_, transform)| transform).collect();
        let neighbours = named(&battery.neighbours, &NEIGHBOURS, "neighbour")?.into_iter().map(|(_, change)| change).collect();
        Ok(Engine {
            battery,
            families,
            transforms,
            neighbours,
            solvers,
            reference,
            baseline,
            stats: Stats::default(),
            target: None,
            culprit: None,
            last: None,
            rounds: 0,
            order: (0..corpus.len()).collect(),
            turn: 0,
            pinned: 0,
            share: [0, usize::MAX],
            queue: None,
            held: false,
            corpus,
            refused,
            clock: Vec::new(),
            measured: Vec::new(),
            until: None,
            shrink_until: None,
            reported: BTreeSet::new(),
            incidental_crashes: Vec::new(),
            skipped: Vec::new(),
            measuring: false,
            witnessed: BTreeMap::new(),
            best: None,
            convicting: BTreeMap::new(),
        })
    }

    /// Puts the corpus in the order of `seed` and starts this job of `jobs` at its own
    /// place in it, so that the jobs of one run share out the files between them.
    pub fn deal(&mut self, seed: u64, job: u64, jobs: u64) {
        self.order.sort();
        if self.battery.sample.is_none() {
            self.order.sort_by_key(|index| spread(seed, *index));
        }
        let share = self.corpus.len().div_ceil(jobs.max(1) as usize);
        self.turn = job as usize * share;
        self.share = [self.turn, self.turn + share * self.battery.passes as usize];
    }

    /// Puts the corpus in the order of `seed`, for a benchmark whose jobs take the
    /// files from one queue: see `Queue`. Every job is given the same seed and directory.
    pub fn queue(&mut self, seed: u64, claims: std::path::PathBuf) {
        self.deal(seed, 0, 1);
        self.queue = Some(Queue::new(claims, self.share[1]));
    }

    /// For a battery of corpus files alone with a queue: takes the next turn of it,
    /// which the next case measured is then of. `None` when there is none to take.
    pub fn take(&mut self) -> Result<Option<usize>, String> {
        let taken = match &mut self.queue {
            Some(queue) if self.families.is_empty() => queue.take()?,
            _ => None,
        };
        if let Some(turn) = taken {
            (self.pinned, self.held) = (turn, true);
        }
        Ok(taken)
    }

    /// Whether a battery of corpus files alone has taken every file of its share, or,
    /// with a queue, has no turn that it took and has not timed.
    pub fn dealt(&self) -> bool {
        self.families.is_empty() && !self.held && (self.queue.is_some() || self.turn >= self.share[1])
    }

    /// The files of the corpus, how many have a proven bound on their optimum, how
    /// many this job has taken, and the files that were left out with the reason.
    pub fn corpus(&self) -> (usize, usize, usize, &[(String, String)]) {
        let proven = self.corpus.iter().filter(|case| case.facts.upper != Ext::PosInf || case.facts.lower == Ext::PosInf);
        (self.corpus.len(), proven.count(), self.turn - self.share[0], &self.refused)
    }

    /// Looks for a better proof about one corpus file than the stored one: the
    /// baseline is given the file as it is and `limit` seconds, and its point is made
    /// exact. A point the kernel accepts that beats what is proven is stored next to
    /// the file. Returns the file's name, what the baseline said and whether the proof
    /// got better.
    pub fn prove(&mut self, index: usize, limit: f64) -> Result<(String, String, bool), String> {
        let case = self.corpus[index].clone();
        let name = case.family.trim_start_matches("corpus:").to_string();
        let deadline = self.patience(limit).1;
        let Some((_, _, worker)) = &mut self.baseline else {
            return Err("a battery needs a baseline to certify its corpus with".into());
        };
        let options = vec![field("time_limit", limit), field("rel_gap", 0), field("abs_gap", 0)];
        let raw = worker.solve(&mps::write(&case.instance)?, &options, deadline);
        let Raw::Reply { fields, .. } = raw.map_err(|error| format!("cannot run the baseline: {error}"))? else {
            return Ok((name, "no reply".into(), false));
        };
        let status = get(&fields, "status").unwrap_or_default().to_string();
        let claimed = protocol::claim(&fields).ok().and_then(|claim| claim.point);
        let Some(point) = claimed.and_then(|point| exact_point(&case.instance, &point)) else {
            return Ok((name, status, false));
        };
        let offer = match audit(&case.instance, &point).tier {
            Tier::Exact => Offer { point: Some(point), ..Offer::none() },
            _ => self.polish(&case.instance, &point)?,
        };
        let (point, ray) = (offer.point.clone(), offer.ray.clone());
        let mut facts = case.facts.clone();
        let better = learn(&case.instance, &mut facts, offer).is_ok() && facts.upper < case.facts.upper;
        if better {
            let ray = ray.filter(|_| facts.upper == Ext::NegInf);
            let certificates = Certificates { point, ray, ..case.certificates };
            self.corpus[index] = Case::certify(&case.family, case.instance, certificates.clone())?;
            let dir = self.battery.corpus.clone().unwrap_or_default();
            let path = std::path::Path::new(&dir).join(format!("{name}.{CERTIFICATE}"));
            std::fs::write(&path, format!("{:#}\n", certificates.to_json()))
                .map_err(|error| format!("{}: {error}", path.display()))?;
        }
        Ok((name, status, better))
    }

    /// Treats `kind` as the failure being looked for, as it is during shrinking.
    pub fn mark_target(&mut self, kind: &str) {
        self.target = [CRASH_SIGNAL, CRASH_EXIT].into_iter().find(|known| *known == kind);
    }

    /// Stops later rounds from failing on what has been reported: one failure per solver and kind.
    pub fn mark_reported(&mut self, failure: &Failure) {
        self.reported.insert((failure.solver.clone(), failure.kind.clone()));
        if failure.kind.starts_with("harness.") || failure.kind.starts_with("reference.") {
            self.reported.insert((HARNESS.to_string(), failure.kind.clone()));
        }
    }

    /// The kinds this battery asks its baseline about before they fail a run.
    pub fn skips(&self) -> Vec<&str> {
        self.battery.skip.iter().map(String::as_str).filter(|kind| self.baseline.is_some() && self.battery.skips(kind)).collect()
    }

    pub fn solver_names(&self) -> Vec<String> {
        self.solvers.iter().map(|(name, _, _)| name.clone()).collect()
    }

    /// LP methods share a bank. Keep shared settings such as presolve when switching
    /// methods. For other incompatible workers only the standard fields transfer.
    /// An iteration limit the entry records is part of what was run: a stop at a
    /// limit is deterministic only by its count. It is kept for the method that
    /// counted it, and means nothing to another.
    pub fn replay_options(&self, solver: &str, recorded: &Fields) -> Fields {
        const STANDARD: [&str; 3] = ["time_limit", "rel_gap", "abs_gap"];
        const COUNTED: [(&str, &str); 1] = [("simplex_iteration_limit", "simplex")];
        let declared = self.solvers.iter().find(|(name, _, _)| name == solver).map(|(_, spec, _)| &spec.options);
        let known = |key: &String| STANDARD.contains(&key.as_str()) || declared.is_some_and(|options| options.contains_key(key));
        let mut options: Fields =
            if let Some(method) = declared.and_then(|options| options.get("solver")).and_then(|choices| choices.first()) {
                let counted = |key: &String| {
                    COUNTED.iter().any(|(limit, by)| key == limit && by == method && get(recorded, "solver") == Some(*by))
                };
                let mut shared: Fields =
                    recorded.iter().filter(|(key, _)| key != "solver" && (known(key) || counted(key))).cloned().collect();
                shared.push(field("solver", method));
                shared
            } else if recorded.iter().all(|(key, _)| known(key)) {
                recorded.clone()
            } else {
                recorded.iter().filter(|(key, _)| STANDARD.contains(&key.as_str())).cloned().collect()
            };
        for (key, value) in [("time_limit", self.battery.time_limit), ("rel_gap", 0.0), ("abs_gap", 0.0)] {
            if get(&options, key).is_none() {
                options.push(field(key, value));
            }
        }
        options
    }

    /// Starts every solver process again and has each solve `WARM`, untimed. What a
    /// process is dealt at its start it keeps for as long as it lives, and its first
    /// answer waits for it to start: see "Fresh processes" in `bench.rs`.
    pub fn renew(&mut self) -> Result<(), String> {
        for solver in 0..self.solvers.len() {
            let options = self.options(solver, None);
            let (name, _, worker) = &mut self.solvers[solver];
            let warmed = worker.renew().and_then(|()| worker.solve(WARM, &options, Duration::from_secs(60)));
            warmed.map_err(|error| format!("cannot start {name}: {error}"))?;
        }
        Ok(())
    }

    pub fn respawns(&self) -> u64 {
        self.solvers.iter().map(|(_, _, worker)| worker.respawns).sum()
    }

    pub fn exhausted(&self) -> bool {
        self.solvers.iter().chain(&self.baseline).any(|(_, _, worker)| worker.exhausted())
            || self.reference.as_ref().is_some_and(Worker::exhausted)
    }

    /// One Hegel run of at most `cases` test cases, none started after `until`.
    /// Returns the first failure, shrunk if the draws of the round were Hegel's own.
    ///
    /// Every other round draws as the benchmark does: each draw is moved by a number
    /// from the seed, so that every value of a range is as likely as any other. Hegel's
    /// own draws favour small and simple values. They shrink well, and in 22,000
    /// instances of 250 columns they never drew one on which the presolve of HiGHS
    /// 1.16.0 is wrong, where moved draws gave three in 10,500. A moved case has no
    /// smaller neighbour to shrink to, so its failure is kept as it is.
    pub fn run_cases(&mut self, seed: u64, cases: u64, until: Option<Instant>) -> Option<Failure> {
        self.target = None;
        self.culprit = None;
        self.last = None;
        self.until = until;
        self.shrink_until = None;
        let moved = self.rounds % 2 == 1;
        self.rounds += 1;
        let budget = if moved { Duration::ZERO } else { Duration::from_secs_f64(self.battery.shrink_seconds) };
        let mut drawn = 0;
        // Without a budget there is no shrinking phase at all. Hegel's shrinker does work
        // of its own between steps that grows with the square of the choices a case
        // took, which on a rewrite of a large corpus file is minutes of a core.
        let phases = if budget.is_zero() { vec![Phase::Generate] } else { vec![Phase::Generate, Phase::Shrink] };
        let settings = Settings::new()
            .test_cases(cases)
            .seed(Some(seed))
            .phases(phases)
            .database(Database::Disabled)
            .verbosity(Verbosity::Quiet)
            .print_blob(false)
            .suppress_health_check(HealthCheck::all());
        let run = std::panic::AssertUnwindSafe(|| {
            let test = |tc: TestCase| {
                // Once the shrinking budget is spent, every further step is called a failure
                // without being run. The shrinker then takes whatever it tries and is done in
                // a few steps; refused, it would go through every choice of a large instance.
                // What is kept is the last failure that was real.
                let spent = self.exhausted() || self.shrink_until.is_some_and(|limit| Instant::now() >= limit);
                drawn += 1;
                let draw = match moved {
                    true => Draw::seeded(&tc, self.battery.size, spread(seed, drawn)),
                    false => Draw::sized(&tc, self.battery.size),
                };
                let outcome = if spent { Ok(self.last.take()) } else { self.examine(&draw) };
                match outcome {
                    Ok(None) => {}
                    Ok(Some(failure)) => {
                        let kind = failure.kind.clone();
                        self.last = Some(failure);
                        self.shrink_until.get_or_insert_with(|| Instant::now() + budget);
                        panic!("{kind}");
                    }
                    Err(message) => {
                        // Shrinking a crash can use up the workers. The failure it started from stays.
                        let found = self.last.as_ref().filter(|found| self.exhausted() && found.kind != HARNESS_ERROR);
                        if let Some(failure) = found {
                            panic!("{}", failure.kind);
                        }
                        self.target = Some(HARNESS_ERROR);
                        self.shrink_until.get_or_insert_with(|| Instant::now() + budget);
                        self.last = Some(Failure {
                            kind: HARNESS_ERROR.into(),
                            detail: message,
                            family: String::new(),
                            solver: String::new(),
                            options: Fields::new(),
                            text: String::new(),
                            certificates: Certificates::default(),
                        });
                        panic!("{HARNESS_ERROR}");
                    }
                }
            };
            Hegel::new(test).settings(settings).run();
        });
        let outcome = std::panic::catch_unwind(run);
        // The last failure that was run is of the smallest failing test case found: Hegel's
        // replay of it, or, if the shrinking budget ran out, the last step that got smaller.
        match (self.last.take(), outcome) {
            (Some(failure), _) => Some(failure),
            (None, Ok(())) => None,
            (None, Err(panic)) => Some(Failure {
                kind: HARNESS_ERROR.into(),
                detail: hegel::run_lifecycle::panic_message(&panic),
                family: String::new(),
                solver: String::new(),
                options: Fields::new(),
                text: String::new(),
                certificates: Certificates::default(),
            }),
        }
    }

    /// One test case. An error is a bug in the harness, never in a solver.
    fn examine(&mut self, draw: &Draw) -> Result<Option<Failure>, String> {
        // No new case after the deadline, or once every file of a corpus was taken.
        if self.target.is_none() && (self.until.is_some_and(|until| Instant::now() >= until) || self.dealt()) {
            return Ok(None);
        }
        let case = self.draw_case(draw)?;
        let proven = case.certificates.facts(&case.instance)?;
        let mut runs = Vec::new();
        for _ in 0..draw.int(self.battery.runs[0], self.battery.runs[1]) {
            let solver = draw.int(0, self.solvers.len() as i64 - 1) as usize;
            let options = self.options(solver, Some(draw));
            runs.push(self.rewrite(&case, &proven, draw, solver, options)?);
        }
        // Small draws look deeper, so a failure that needs a proof keeps it while it shrinks.
        let depth = draw.int(0, 99);
        let effort = Effort { searched: depth < self.battery.search, audited: depth < self.battery.reference_audit };
        self.stats.cases += 1;
        self.stats.texts.extend(runs.iter().map(|run| crate::bank::digest(run.text.bytes())));
        let found = self.judge(&case.instance, &case.facts, &runs, effort)?;
        let witnessed = std::mem::take(&mut self.witnessed);
        let convicting = self.convicting.clone();
        let finished: Vec<Option<Finish>> = self.clock.iter().map(|timed| timed.finish).collect();
        let skipped = self.skipped(&case.instance, &case.facts, &runs, effort, &found)?;
        // Counted only while nothing is being shrunk, so the counts are of generated cases.
        let counting = self.target.is_none();
        if counting && self.battery.compare_answers {
            self.compare_answers(&runs, &found, &witnessed, &finished)?;
        }
        let blame = |blamed: &Option<usize>| blamed.map_or(HARNESS, |index| &self.solvers[runs[index].solver].0).to_string();
        let failure = |blamed: &Option<usize>, finding: &Finding| {
            // A finding that blames no run is kept with the first one, so that it can be replayed.
            let index = blamed.unwrap_or(0);
            let run = &runs[index];
            let mut certificates = run.certificates.clone();
            // The point that convicts goes with the failure, so that a replay needs nobody to find it again.
            if let Some(point) = witnessed.get(&index).and_then(|witness| witness.point.clone()) {
                certificates.point = Some(point);
            }
            if let Some(point) = convicting.get(&index).filter(|_| finding.kind == LOST_OPTIMUM) {
                certificates.point = Some(point.clone());
            }
            Failure {
                kind: finding.kind.to_string(),
                detail: finding.detail.clone(),
                family: case.family.clone(),
                solver: self.solvers[run.solver].0.clone(),
                options: run.options.clone(),
                text: run.text.clone(),
                certificates,
            }
        };
        for ((blamed, finding), skipped) in found.iter().zip(&skipped) {
            let solver = blame(blamed);
            self.stats
                .examples
                .entry(finding.kind)
                .or_insert_with(|| format!("{solver} on a {} case: {}", case.family, finding.detail));
            if counting {
                *self.stats.kinds.entry(finding.kind).or_default() += 1;
                *self.stats.by_solver.entry(solver).or_default().entry(finding.kind).or_default() += 1;
            } else {
                *self.stats.shrink_kinds.entry(finding.kind).or_default() += 1;
            }
            if counting && *skipped {
                let seen = self.stats.skipped.entry(finding.kind).or_default();
                *seen += 1;
                if *seen == 1 && !self.battery.regressions {
                    self.skipped.push(failure(blamed, finding));
                }
            }
        }
        let failing =
            found.iter().zip(&skipped).filter(|(_, skipped)| !**skipped).map(|(found, _)| found).filter(|(blamed, finding)| {
                self.battery.fails(finding.kind) && !self.reported.contains(&(blame(blamed), finding.kind.to_string()))
            });
        let mut chosen = None;
        for (blamed, finding) in failing {
            let solver = blame(blamed);
            if self.target.is_none_or(|target| finding.kind == target) && self.culprit.as_ref().is_none_or(|s| *s == solver) {
                chosen.get_or_insert((blamed, finding));
            }
            // Keep the first input for a different crash without changing what Hegel shrinks.
            if matches!(finding.kind, CRASH_SIGNAL | CRASH_EXIT)
                && !chosen.is_some_and(|(b, f)| f.kind == finding.kind && blame(b) == solver)
                && !self.incidental_crashes.iter().any(|f| f.kind == finding.kind && f.solver == solver)
            {
                self.incidental_crashes.push(failure(blamed, finding));
            }
        }
        let Some((blamed, finding)) = chosen else {
            return Ok(None);
        };
        self.target = Some(finding.kind);
        self.culprit = Some(blame(blamed));
        Ok(Some(failure(blamed, finding)))
    }

    /// Gives the baseline the text and options of every run, and counts who gave no answer.
    fn compare_answers(
        &mut self,
        runs: &[Run],
        found: &[(Option<usize>, Finding)],
        witnessed: &BTreeMap<usize, Witness>,
        finished: &[Option<Finish>],
    ) -> Result<(), String> {
        for (index, run) in runs.iter().enumerate() {
            let solver = found.iter().any(|(blamed, finding)| *blamed == Some(index) && finding.kind == NO_ANSWER);
            let Witness { silent: baseline, finish, .. } = match witnessed.get(&index) {
                Some(witness) => witness.clone(),
                None => self.ask_baseline(run)?.map(|claim| Witness::new(run, &claim).0).unwrap_or_default(),
            };
            let answers = &mut self.stats.answers;
            answers.runs += 1;
            answers.solvers += u64::from(solver);
            answers.baseline += u64::from(baseline);
            answers.solvers_alone += u64::from(solver && !baseline);
            answers.baseline_alone += u64::from(baseline && !solver);
            if let (Some(baseline), Some(solver)) = (finish, finished.get(index).copied().flatten()) {
                answers.finishes.count(baseline, solver);
            }
        }
        Ok(())
    }

    /// The baseline's claim about the text of a run, under the options of the run.
    fn ask_baseline(&mut self, run: &Run) -> Result<Option<Claim>, String> {
        let counted = self.stats.runs;
        let (_, claim) = self.ask(&Run { solver: BASELINE, ..run.clone() })?;
        self.stats.runs = counted;
        Ok(claim)
    }

    /// Asks the baseline about the texts of a case that is still open, and returns whether
    /// it contradicts a claim. Its word proves nothing, but an exactly feasible point is a
    /// proof whoever found it. Without one, "optimal" at a value that is not is only seen
    /// when another run of the same solver does better, and a solver that makes the same
    /// mistake on every rewrite is not seen at all.
    fn witness(
        &mut self,
        runs: &[Run],
        assessments: &[(usize, Assessment)],
        facts: &mut Facts,
        found: &mut Vec<(Option<usize>, Finding)>,
    ) -> Result<bool, String> {
        // A benchmark has its baseline among its runs, and the point stored next to a
        // corpus file is the baseline's own.
        if self.baseline.is_none() || self.measuring || self.families.is_empty() {
            return Ok(false);
        }
        let mut doubted = false;
        for (index, assessment) in assessments {
            let run = &runs[*index];
            let Some(claim) = self.ask_baseline(run)? else {
                continue;
            };
            let (mut witness, other) = Witness::new(run, &claim);
            doubted |= compare(assessment, &other).is_some();
            if let Some(point) = claim.point.and_then(|point| exact_point(&run.instance, &point)) {
                let offer = match audit(&run.instance, &point).tier {
                    Tier::Exact => Offer { point: Some(point), ..Offer::none() },
                    Tier::Hard => Offer::none(),
                    Tier::Clean | Tier::Soft => self.polish(&run.instance, &point)?,
                };
                let offered = offer.point.clone();
                self.accept(&run.instance, Some(&run.links), facts, offer, found);
                let value = |point: &Vec<Q>| Ext::Finite(run.instance.min_form(&run.instance.objective(point)));
                witness.point = offered.filter(|point| value(point) == facts.upper);
            }
            self.witnessed.insert(*index, witness);
        }
        Ok(doubted)
    }

    /// Which findings are skipped: those of a kind the battery skips that the baseline
    /// earns too when it takes the place of the run they blame, on the same text, under
    /// the same options and next to the same other runs. A bug the baseline has is not
    /// held against a change of it. The same kind where the baseline is right is. With
    /// `regressions`, the baseline shares a finding when it earns any that is as bad. A lost
    /// optimum is shared by a baseline that loses more than the kernel allows, too.
    fn skipped(
        &mut self,
        base: &Instance,
        proven: &Facts,
        runs: &[Run],
        effort: Effort,
        found: &[(Option<usize>, Finding)],
    ) -> Result<Vec<bool>, String> {
        let mut skipped = vec![false; found.len()];
        if self.baseline.is_none() {
            return Ok(skipped);
        }
        let blamed: BTreeSet<usize> =
            found.iter().filter(|(_, finding)| self.battery.skips(finding.kind)).filter_map(|(blamed, _)| *blamed).collect();
        let convicting = self.convicting.clone();
        for index in blamed {
            let mut runs = runs.to_vec();
            runs[index].solver = BASELINE;
            let mut proven = proven.clone();
            // The run that is replaced may have led to the point that convicts it.
            if let Some(point) = convicting.get(&index) {
                let instance = &runs[index].instance;
                proven.learn_upper(Ext::Finite(instance.min_form(&instance.objective(point))));
                runs[index].certificates.point = Some(point.clone());
            }
            // The case was counted when it was judged.
            let counted = (self.stats.settled, self.stats.open);
            let shared = self.judge(base, &proven, &runs, effort)?;
            (self.stats.settled, self.stats.open) = counted;
            let shares = |kind: &str| {
                shared.iter().filter(|(blamed, _)| *blamed == Some(index)).any(|(_, finding)| {
                    let as_bad = || self.battery.fails(finding.kind) && harm(finding.kind) >= harm(kind);
                    finding.kind == kind
                        || (kind == LOST_OPTIMUM && finding.kind == kind::FALSE_OPTIMAL)
                        || (self.battery.regressions && as_bad())
                })
            };
            for (skipped, (blamed, finding)) in skipped.iter_mut().zip(found) {
                *skipped |= *blamed == Some(index) && self.battery.skips(finding.kind) && shares(finding.kind);
            }
        }
        Ok(skipped)
    }

    /// The kinds a pair of a benchmark held against a fork is not compared for: those
    /// the battery skips that every solver of the pair earns, and that upstream, the
    /// battery's baseline, earns too in the place of each, as `skipped` asks it. Such a
    /// bug is upstream's, and neither build's. A kind one solver earns alone, or that
    /// upstream gets right in the place of any of them, is not one.
    fn shared(
        &mut self,
        case: &Case,
        runs: &[Run],
        effort: Effort,
        found: &[(Option<usize>, Finding)],
    ) -> Result<Vec<&'static str>, String> {
        if !found.iter().any(|(blamed, finding)| blamed.is_some() && self.battery.skips(finding.kind)) {
            return Ok(Vec::new());
        }
        let excused = self.skipped(&case.instance, &case.facts, runs, effort, found)?;
        // Asking upstream is not timed.
        self.clock.clear();
        let mut kinds: Vec<&'static str> = Vec::new();
        for (_, finding) in found {
            if kinds.contains(&finding.kind) || !self.battery.skips(finding.kind) {
                continue;
            }
            let everywhere = (0..runs.len()).all(|turn| {
                let mine = || {
                    found.iter().zip(&excused).filter(|((blamed, other), _)| *blamed == Some(turn) && other.kind == finding.kind)
                };
                mine().next().is_some() && mine().all(|(_, excused)| *excused)
            });
            if everywhere {
                kinds.push(finding.kind);
            }
        }
        Ok(kinds)
    }

    /// The first skipped finding of each kind since this was last asked, each as the
    /// failure it would have been.
    pub fn take_skipped(&mut self) -> Vec<Failure> {
        std::mem::take(&mut self.skipped)
    }

    pub fn take_incidental_crashes(&mut self) -> Vec<Failure> {
        std::mem::take(&mut self.incidental_crashes)
    }

    /// Whether what is interchangeable in `case` is priced and rewritten alike, so that the
    /// timed text is as symmetric as the file (`neighbour::Classes`). Only for a timed,
    /// repriced corpus file with integer columns: a gate is there to try odd texts, and
    /// generated cases and LPs are timed on the texts they always were.
    fn whole(&self, case: &Case) -> bool {
        self.measuring
            && case.family.starts_with("corpus:")
            && self.battery.neighbours.iter().any(|name| name == "reprice")
            && case.instance.cols.iter().any(|col| col.integer)
    }

    /// A generated case, or a drawn neighbour of a corpus file. A battery of corpus
    /// files alone takes them in turn, so that none is left out, and stays on the file
    /// a failure was found on while that failure is shrunk: only its neighbour,
    /// rewrite and options shrink.
    fn draw_case(&mut self, draw: &Draw) -> Result<Case, String> {
        if self.families.is_empty() {
            // A turn taken from a queue is already in `pinned`.
            if self.target.is_none() && !std::mem::take(&mut self.held) {
                self.pinned = self.turn;
                self.turn += 1;
            }
            let file = &self.corpus[self.order[self.pinned % self.order.len()]];
            return neighbour(file, &self.neighbours, draw, self.whole(file));
        }
        let pick = draw.int(0, (self.families.len() + self.corpus.len()) as i64 - 1) as usize;
        match self.families.get(pick) {
            Some((_, family)) => family(draw),
            None => {
                let file = &self.corpus[pick - self.families.len()];
                neighbour(file, &self.neighbours, draw, self.whole(file))
            }
        }
    }

    /// The options of one run: a drawn value of everything the solver lets vary, or
    /// the first value of each, which is the one failures shrink toward.
    fn options(&self, solver: usize, draw: Option<&Draw>) -> Fields {
        let mut options = vec![field("time_limit", self.battery.time_limit)];
        for (key, choices) in &self.solvers[solver].1.options {
            options.push(field(key, draw.map_or_else(|| choices[0].clone(), |draw| draw.pick(choices))));
        }
        // The gap a solver may stop at is always stated, so the kernel knows what "optimal" claims.
        for gap in ["rel_gap", "abs_gap"] {
            if get(&options, gap).is_none() {
                options.push(field(gap, 0));
            }
        }
        options
    }

    /// One run on a drawn rewrite of the case.
    fn rewrite(&self, case: &Case, proven: &Facts, draw: &Draw, solver: usize, options: Fields) -> Result<Run, String> {
        let mut mapped = Mapped::identity(case.instance.clone()).whole(self.whole(case));
        for transform in &self.transforms {
            if draw.flag() {
                mapped = transform(mapped, draw);
            }
        }
        if self.battery.scramble {
            mapped = scramble(mapped, draw);
        }
        // A transform must leave what is proven exactly as it was.
        let certificates = mapped.push(&case.certificates);
        if certificates.facts(&mapped.instance)? != *proven {
            return Err(format!("a transform changed what is proven about a {} case", case.family));
        }
        let text = mps::write(&mapped.instance)?;
        Ok(Run { solver, options, instance: mapped.instance, text, certificates, links: mapped.cols })
    }

    /// Times every solver of the battery on the same `cases` drawn instances: each
    /// gets the identical text of one rewrite and the first value of each of its
    /// options, in an order that rotates from case to case. Every answer is judged
    /// as in a test run.
    pub fn measure(&mut self, seed: u64, cases: u64, until: Option<Instant>) -> Result<Vec<Measured>, String> {
        self.measured.clear();
        self.rounds += 1;
        self.until = until;
        self.target = None;
        let mut error = None;
        let settings = Settings::new()
            .test_cases(cases)
            .seed(Some(seed))
            .database(Database::Disabled)
            .verbosity(Verbosity::Quiet)
            .print_blob(false)
            .suppress_health_check(HealthCheck::all());
        self.measuring = true;
        let run = std::panic::AssertUnwindSafe(|| {
            let test = |tc: TestCase| {
                if error.is_none() && !self.exhausted() {
                    // No timed instance may be one that could be known before the seed was.
                    let draw = Draw::seeded(&tc, self.battery.size, spread(seed, self.measured.len()));
                    error = self.time(&draw).err();
                }
            };
            Hegel::new(test).settings(settings).run();
        });
        let ended = std::panic::catch_unwind(run).map_err(|panic| hegel::run_lifecycle::panic_message(&panic));
        self.measuring = false;
        ended?;
        error.map_or(Ok(std::mem::take(&mut self.measured)), Err)
    }

    /// The instances of an experiment on work, which solves each many times: every file of the
    /// corpus as it is, or `count` cases of the families, drawn as a benchmark draws them.
    pub fn cases(mut self, seed: u64, count: u64) -> Result<Vec<Case>, String> {
        if self.families.is_empty() {
            return Ok(self.corpus);
        }
        let mut cases = Vec::new();
        let settings = Settings::new()
            .test_cases(count)
            .seed(Some(seed))
            .database(Database::Disabled)
            .verbosity(Verbosity::Quiet)
            .print_blob(false)
            .suppress_health_check(HealthCheck::all());
        let run = std::panic::AssertUnwindSafe(|| {
            let test = |tc: TestCase| {
                cases.push(self.draw_case(&Draw::seeded(&tc, self.battery.size, spread(seed, cases.len()))));
            };
            Hegel::new(test).settings(settings).run();
        });
        std::panic::catch_unwind(run).map_err(|panic| hegel::run_lifecycle::panic_message(&panic))?;
        cases.into_iter().collect()
    }

    fn time(&mut self, draw: &Draw) -> Result<(), String> {
        if self.until.is_some_and(|until| Instant::now() >= until) || self.dealt() {
            return Ok(());
        }
        let case = self.draw_case(draw)?;
        let proven = case.certificates.facts(&case.instance)?;
        let first = self.rewrite(&case, &proven, draw, 0, Fields::new())?;
        let count = self.solvers.len();
        // Who goes first changes with every pair and with every round: a round of the
        // corpus is one pair, and the first pair after a start is not like the others.
        let order: Vec<usize> = (0..count).map(|turn| (turn + self.measured.len() + self.rounds as usize) % count).collect();
        let runs: Vec<Run> = order
            .iter()
            .map(|solver| Run {
                solver: *solver,
                options: self.options(*solver, None),
                instance: first.instance.clone(),
                text: first.text.clone(),
                certificates: first.certificates.clone(),
                links: first.links.clone(),
            })
            .collect();
        let depth = draw.int(0, 99);
        let effort = Effort { searched: depth < self.battery.search, audited: depth < self.battery.reference_audit };
        self.stats.cases += 1;
        let found = self.judge(&case.instance, &case.facts, &runs, effort)?;
        let mut timed = std::mem::take(&mut self.clock);
        // Undo the cyclic shift so each observation stays with its solver.
        timed.rotate_right(order[0]);
        // A known kind that the first solver earns on this text is its own bug, and not
        // its failure here: the pair is not compared, since what the time of a wrong
        // answer is of, nobody knows. Another solver that earns the same kind there is
        // excused too, unless the kind is one it was to have fixed.
        let baseline = order.iter().position(|solver| *solver == 0);
        let fixed = |kind: &str| self.battery.fixed.iter().any(|fixed| fixed == kind) && self.battery.fails(kind);
        let skipped: Vec<&'static str> = if self.baseline.is_some() {
            self.shared(&case, &runs, effort, &found)?
        } else {
            found
                .iter()
                .filter(|(blamed, finding)| *blamed == baseline && (self.battery.skips(finding.kind) || fixed(finding.kind)))
                .map(|(_, finding)| finding.kind)
                .collect()
        };
        if !skipped.is_empty() {
            timed.iter_mut().for_each(|run| run.concluded = false);
        }
        let mut unblamed = Vec::new();
        for (blamed, finding) in &found {
            *self.stats.kinds.entry(finding.kind).or_default() += 1;
            let excused = skipped.contains(&finding.kind) && (*blamed == baseline || self.battery.skips(finding.kind));
            match blamed {
                Some(_) if excused => *self.stats.skipped.entry(finding.kind).or_default() += 1,
                Some(turn) => {
                    let run = &mut timed[order[*turn]];
                    run.concluded &= finding.kind != NO_ANSWER;
                    run.kinds.push(finding.kind);
                }
                None => unblamed.push(finding.kind),
            }
        }
        let (cols, rows) = (case.instance.cols.len(), case.instance.rows.len());
        let text = crate::bank::digest(first.text.bytes());
        self.stats.texts.insert(text);
        self.measured.push(Measured { family: case.family, text, cols, rows, runs: timed, unblamed, skipped });
        Ok(())
    }

    /// Runs one stored instance on one solver and returns everything found.
    pub fn check(
        &mut self,
        text: &str,
        solver: &str,
        options: &Fields,
        certificates: &Certificates,
    ) -> Result<Vec<Finding>, String> {
        Ok(self.check_open(text, solver, options, certificates, false)?.into_iter().map(|(finding, _)| finding).collect())
    }

    /// The same, and with `open`, whether each finding is skipped: see `skipped`.
    pub fn check_open(
        &mut self,
        text: &str,
        solver: &str,
        options: &Fields,
        certificates: &Certificates,
        open: bool,
    ) -> Result<Vec<(Finding, bool)>, String> {
        let solver =
            self.solvers.iter().position(|(name, _, _)| name == solver).ok_or_else(|| format!("unknown solver {solver:?}"))?;
        let case = Case::certify("replay", mps::parse(text)?, certificates.clone())?;
        let run = Run {
            solver,
            options: options.clone(),
            instance: case.instance.clone(),
            text: text.to_string(),
            certificates: case.certificates.clone(),
            links: Mapped::identity(case.instance.clone()).cols,
        };
        let effort = Effort { searched: true, audited: true };
        let found = self.judge(&case.instance, &case.facts, std::slice::from_ref(&run), effort)?;
        // Whether an optimum that is lost fails always depends on the baseline.
        let mut skipped = vec![false; found.len()];
        if open || found.iter().any(|(_, finding)| finding.kind == LOST_OPTIMUM) {
            let shared = self.skipped(&case.instance, &case.facts, &[run], effort, &found)?;
            skipped = shared.iter().zip(&found).map(|(shared, (_, f))| *shared && (open || f.kind == LOST_OPTIMUM)).collect();
        }
        Ok(found.into_iter().map(|(_, finding)| finding).zip(skipped).collect())
    }

    /// The findings of a set of runs on rewrites of one instance, each with the run it
    /// blames. A case that its certificates leave open is worked on in three steps,
    /// each only if the one before left it open: points that are feasible only within
    /// tolerance are polished into exact ones, the harness searches for a proof itself,
    /// and the reference is asked.
    fn judge(
        &mut self,
        base: &Instance,
        proven: &Facts,
        runs: &[Run],
        effort: Effort,
    ) -> Result<Vec<(Option<usize>, Finding)>, String> {
        let mut found = Vec::new();
        let mut facts = proven.clone();
        self.clock.clear();
        self.witnessed.clear();
        self.best = None;
        self.convicting.clear();
        let mut assessments: Vec<(usize, Assessment)> = Vec::new();
        let mut points: Vec<(usize, Vec<f64>)> = Vec::new();
        // The points called optimal.
        let mut optima: Vec<(usize, Vec<Q>)> = Vec::new();
        // A wrong answer outranks no answer.
        let mut silent = Vec::new();
        for (index, run) in runs.iter().enumerate() {
            // Keep the crash already found: on an earlier rewrite of this case, or on the run in
            // whose place the baseline is asked now (`skipped`).
            if run.solver != BASELINE
                && self.solvers[run.solver].2.exhausted()
                && runs.iter().enumerate().any(|(i, r)| r.solver == BASELINE || (i < index && r.solver == run.solver))
            {
                continue;
            }
            let (findings, claim) = self.ask(run)?;
            found.extend(findings.into_iter().map(|finding| (Some(index), finding)));
            let Some(claim) = claim else {
                continue;
            };
            let number =
                |key: &str| get(&run.options, key).and_then(parse_decimal).ok_or_else(|| format!("option {key} is not a number"));
            let gap = Gap { relative: number("rel_gap")?, absolute: number("abs_gap")? };
            let assessment = assess(&run.instance, &claim, &gap);
            if let Some(timed) = self.clock.last_mut() {
                timed.finish = Finish::of(&claim, &assessment);
            }
            // A stop at an iteration limit the run set is what it asked for, and only
            // its point is judged.
            if claim.status == Status::Limit && get(&run.options, "simplex_iteration_limit").is_none() {
                silent.push((Some(index), finding(NO_ANSWER, "the solver stopped without a conclusion".into())));
                found.extend(self.must_solve(run)?.map(|finding| (Some(index), finding)));
            }
            // A rewrite has the same optimum, so an exact point of any run is a proof for all.
            facts.learn(&assessment);
            if let Some(x) = claim.point.as_ref().and_then(|x| exact_point(&run.instance, x)) {
                if let Some(Upper { value: Ext::Finite(value), basis: Basis::ExactPoint }) = &assessment.upper {
                    self.keep(value, || pull(&run.links, &x));
                }
                if claim.status == Status::Optimal {
                    optima.push((index, x));
                }
            }
            if let (Some(Upper { basis: Basis::TolerancePoint, .. }), Some(point)) = (&assessment.upper, claim.point) {
                points.push((index, point));
            }
            assessments.push((index, assessment));
        }
        // A point that is feasible only within tolerance proves nothing, but the exact
        // point with the same integers does, if there is one.
        for (index, point) in &points {
            let run = &runs[*index];
            let value = assessments.iter().find(|(run, _)| run == index).and_then(|(_, assessment)| assessment.upper.as_ref());
            let improves = value.is_some_and(|upper| exceeds(&facts.upper, &upper.value) || behind(&facts.upper, &upper.value));
            if facts.lower == facts.upper || !improves {
                continue;
            }
            let Some(point) = exact_point(&run.instance, point) else {
                continue;
            };
            let offer = self.polish(&run.instance, &point)?;
            self.accept(&run.instance, Some(&run.links), &mut facts, offer, &mut found);
        }
        // Claims that nothing settles can only be held against each other.
        let mut disputes = Vec::new();
        if facts.lower != facts.upper {
            for (position, (index, one)) in assessments.iter().enumerate() {
                if let Some(finding) = assessments[..position].iter().find_map(|(_, other)| compare(one, other)) {
                    disputes.push((Some(*index), finding));
                }
            }
        }
        let mut disputed = !disputes.is_empty();
        if facts.lower != facts.upper && (effort.searched || disputed) && self.battery.search_nodes > 0 && exact::tractable(base)
        {
            self.stats.searches += 1;
            let search = exact::solve(base, self.battery.search_nodes);
            let offer = Offer { point: search.point, ray: search.ray, refused: SEARCH_REJECTED };
            self.accept(base, None, &mut facts, offer, &mut found);
            if let Some(tree) = &search.tree {
                facts.learn_lower(tree_bound(base, tree));
            }
            if search.complete && facts.lower != facts.upper {
                let detail = format!("a finished search left {} <= z* <= {}", facts.lower, facts.upper);
                found.push((None, finding(SEARCH_REJECTED, detail)));
            }
        }
        if facts.lower != facts.upper {
            disputed |= self.witness(runs, &assessments, &mut facts, &mut found)?;
        }
        if facts.lower != facts.upper && (effort.audited || disputed) && self.reference.is_some() {
            self.consult(base, &mut facts, &mut found)?;
        }
        // The reference settles a case too, though by its word and not by a proof.
        let resolved =
            facts.lower.clone().max(facts.reference_lower.clone()) == facts.upper.clone().min(facts.reference_upper.clone());
        *(if resolved { &mut self.stats.settled } else { &mut self.stats.open }) += 1;
        found.extend(facts.defects().into_iter().map(|finding| (None, finding)));
        for (index, assessment) in &assessments {
            found.extend(verdict(&facts, assessment).into_iter().map(|finding| (Some(*index), finding)));
        }
        self.lose(runs, &assessments, &optima, &facts, &mut found)?;
        if !resolved {
            found.extend(disputes);
        }
        found.extend(silent);
        Ok(found)
    }

    /// Adds what the answers called optimal lost to the best proven point: see `lost`. An answer
    /// that the kernel convicts for its value, or whose point is infeasible, is left out.
    fn lose(
        &mut self,
        runs: &[Run],
        assessments: &[(usize, Assessment)],
        optima: &[(usize, Vec<Q>)],
        facts: &Facts,
        found: &mut Vec<(Option<usize>, Finding)>,
    ) -> Result<(), String> {
        for (index, x) in optima {
            let assessment = assessments.iter().find(|(run, _)| run == index).map(|(_, assessment)| assessment);
            let claims =
                assessment.filter(|a| a.upper.is_some()).and_then(|a| a.lower.iter().find(|l| l.kind == kind::FALSE_OPTIMAL));
            let Some(claimed) = claims.map(|lower| &lower.value) else {
                continue;
            };
            if !behind(claimed, &facts.upper) || exceeds(claimed, &facts.upper) {
                continue;
            }
            for run in runs {
                if let Some(point) = &run.certificates.point {
                    self.keep(&run.instance.min_form(&run.instance.objective(point)), || pull(&run.links, point));
                }
            }
            let run = &runs[*index];
            let (Some((optimum, best)), Ext::Finite(value)) = (self.best.clone(), claimed) else {
                continue;
            };
            let best = push(&run.links, &best);
            if let Some((mut kind, loss)) = lost(&run.instance, x, value, &best) {
                let mut detail = format!(
                    "\"optimal\" at z* = {:e}, but a proven feasible point is better by {:e}",
                    approx(value),
                    approx(&loss)
                );
                if maybe_inexact(&run.instance, x, value, &optimum) && self.reaches(&run.instance, x, &best, &optimum)? {
                    kind = LOST_SLIGHTLY;
                    detail += ", which its integers reach";
                }
                found.push((Some(*index), finding(kind, detail)));
                self.convicting.insert(*index, best);
            }
        }
        Ok(())
    }

    /// Whether the integers of `x` give a point as good as `best`, which is worth `optimum`.
    fn reaches(&mut self, instance: &Instance, x: &[Q], best: &[Q], optimum: &Q) -> Result<bool, String> {
        if instance.cols.iter().zip(x.iter().zip(best)).all(|(col, (one, other))| !col.integer || one.round() == *other) {
            return Ok(true);
        }
        let point = self.polish(instance, x)?.point;
        Ok(point.is_some_and(|point| {
            audit(instance, &point).tier == Tier::Exact && instance.min_form(&instance.objective(&point)) <= *optimum
        }))
    }

    /// Keeps a proven point of the case if it is better than the one kept.
    fn keep(&mut self, value: &Q, point: impl FnOnce() -> Vec<Q>) {
        if self.best.as_ref().is_none_or(|(best, _)| value < best) {
            self.best = Some((value.clone(), point()));
        }
    }

    /// Learns from an offer and keeps its point, or reports what is wrong with it. `links` are
    /// those of the rewrite it is for, and nothing if it is for the case itself.
    fn accept(
        &mut self,
        instance: &Instance,
        links: Option<&[Link]>,
        facts: &mut Facts,
        offer: Offer,
        found: &mut Vec<(Option<usize>, Finding)>,
    ) {
        let point = offer.point.clone();
        match (learn(instance, facts, offer), point) {
            (Err(finding), _) => found.push((None, finding)),
            (Ok(()), Some(point)) => {
                let value = instance.min_form(&instance.objective(&point));
                self.keep(&value, || links.map_or(point.clone(), |links| pull(links, &point)));
            }
            (Ok(()), None) => {}
        }
    }

    /// The latest a solver given `limit` seconds may answer, and the latest before it is stopped.
    fn patience(&self, limit: f64) -> (f64, Duration) {
        (1.5 * limit + self.battery.grace / 2.0, Duration::from_secs_f64(4.0 * limit + self.battery.grace))
    }

    /// Whether a run that gave no answer had to give one: the baseline solver is given
    /// the same text, the same settings and a fraction of the time, and a conclusion
    /// from it is the proof.
    fn must_solve(&mut self, run: &Run) -> Result<Option<Finding>, String> {
        let given = get(&run.options, "time_limit").and_then(|text| text.parse::<f64>().ok()).unwrap_or(self.battery.time_limit);
        let budget = given / self.battery.must_solve_factor;
        let deadline = self.patience(budget).1;
        let Some((name, spec, worker)) = &mut self.baseline else {
            return Ok(None);
        };
        // A benchmark's baseline is upstream, asked about skipped kinds and not about this.
        if self.measuring {
            return Ok(None);
        }
        // Under the settings of the run, as far as the baseline has them: without
        // presolve, say, it needs longer too, and that is no fault of the run.
        let shared = |key: &str| key == "rel_gap" || key == "abs_gap" || spec.options.contains_key(key);
        let mut options = vec![field("time_limit", budget)];
        options.extend(run.options.iter().filter(|(key, _)| shared(key)).cloned());
        let raw = worker.solve(&run.text, &options, deadline).map_err(|error| format!("cannot run the baseline: {error}"))?;
        let Raw::Reply { fields, seconds } = raw else {
            return Ok(None);
        };
        let concluded =
            matches!(get(&fields, "status"), Some("optimal" | "infeasible" | "unbounded" | "infeasible_or_unbounded"));
        let detail = format!(
            "no conclusion in {given} s, but {name} concluded \"{}\" in {seconds:.3} s with a limit of {budget} s",
            get(&fields, "status").unwrap_or_default()
        );
        Ok((concluded && seconds <= budget).then(|| finding(MUST_SOLVE, detail)))
    }

    /// Sends one run to its worker. Process-level failures are findings; a claim is returned for the kernel.
    fn ask(&mut self, run: &Run) -> Result<(Vec<Finding>, Option<Claim>), String> {
        if matches!(get(&run.options, "solver"), Some("simplex" | "hipo" | "ipx")) && run.instance.cols.iter().any(|c| c.integer)
        {
            return Err("a forced LP solver cannot check an integer model".into());
        }
        // The limit the solver was actually given, which for a replay is the recorded one.
        let limit = get(&run.options, "time_limit").and_then(|text| text.parse::<f64>().ok()).unwrap_or(self.battery.time_limit);
        let (latest, deadline) = self.patience(limit);
        // An intermittent crash is given several chances to show itself while it is being shrunk.
        let attempts = if self.target == Some(CRASH_SIGNAL) || self.target == Some(CRASH_EXIT) { 8 } else { 1 };
        let died = |signal: Option<i32>, code: Option<i32>, context: &str| match signal {
            Some(signal) => finding(CRASH_SIGNAL, format!("the solver died from signal {signal}{context}")),
            None => finding(CRASH_EXIT, format!("the solver exited with code {code:?}{context}")),
        };
        let mut outcome = (Vec::new(), None);
        for _ in 0..attempts {
            let worker = match (run.solver, &mut self.baseline) {
                (BASELINE, Some((_, _, worker))) => worker,
                (BASELINE, None) => return Err("a run of the baseline, and the battery has none".into()),
                (solver, _) => &mut self.solvers[solver].2,
            };
            let raw = worker.solve(&run.text, &run.options, deadline).map_err(|error| format!("cannot run a worker: {error}"))?;
            self.stats.runs += 1;
            if let (Raw::Reply { fields, .. }, true, None) = (&raw, run.solver != BASELINE, self.target) {
                self.stats.reach.count(fields);
            }
            self.clock.push(if self.battery.diagnostics || self.battery.track {
                Timed::observe(&raw)
            } else {
                let seconds = match &raw {
                    Raw::Reply { seconds, .. } => Some(*seconds),
                    _ => None,
                };
                Timed { seconds, concluded: true, ..Timed::default() }
            });
            outcome = match raw {
                Raw::Hung { seconds } => {
                    (vec![finding(HANG, format!("no answer after {seconds:.1} s; the limit was {limit} s"))], None)
                }
                Raw::Died { signal, code, stderr } => {
                    let context =
                        if stderr.trim().is_empty() { String::new() } else { format!("; stderr ends: {}", stderr.trim()) };
                    let death = died(signal, code, &context);
                    self.clock.last_mut().expect("pushed above").died = Some(death.detail.clone());
                    return Ok((vec![death], None));
                }
                Raw::Reply { fields, .. } if get(&fields, "status") == Some("crashed") => {
                    let number = |key: &str| get(&fields, key).and_then(|text| text.parse::<i32>().ok());
                    return Ok((vec![died(number("signal"), number("code"), "")], None));
                }
                Raw::Reply { fields, .. } if get(&fields, "status") == Some("error") => {
                    let reason = get(&fields, "reason").unwrap_or("no reason given");
                    (vec![finding(kind::ERROR_STATUS, format!("the solver reported an error: {reason}"))], None)
                }
                Raw::Reply { fields, seconds } => {
                    let mut findings = Vec::new();
                    if seconds > latest {
                        findings.push(finding(TIME_EXCEEDED, format!("answered after {seconds:.1} s; the limit was {limit} s")));
                    }
                    match protocol::claim(&fields) {
                        Ok(claim) => (findings, Some(claim)),
                        Err(reason) => {
                            findings.push(finding(kind::MALFORMED, reason));
                            (findings, None)
                        }
                    }
                }
            };
        }
        Ok(outcome)
    }

    /// The best exactly feasible point with the integer values that `x` rounds to, and
    /// a ray if there is no best one: what a point that is feasible only within
    /// tolerance was trying to be. The harness's own simplex looks for it, or, on an
    /// instance too large for that, the reference, which is given the instance with
    /// those integers fixed. Either way what comes back is an offer for the kernel to
    /// check, so the reference is not trusted here.
    fn polish(&mut self, instance: &Instance, x: &[Q]) -> Result<Offer, String> {
        if exact::tractable(instance) {
            self.stats.polished += 1;
            let (point, ray) = match exact::polish(instance, x) {
                Lp::Optimal { x, .. } => (Some(x), None),
                Lp::Unbounded { x, ray } => (Some(x), Some(ray)),
                Lp::Infeasible { .. } | Lp::GaveUp => (None, None),
            };
            return Ok(Offer { point, ray, refused: SEARCH_REJECTED });
        }
        let Some(worker) = &mut self.reference else {
            return Ok(Offer::none());
        };
        let mut fixed = instance.clone();
        for (col, value) in fixed.cols.iter_mut().zip(x).filter(|(col, _)| col.integer) {
            let value = Ext::Finite(value.round());
            if value < col.lower || value > col.upper {
                return Ok(Offer::none());
            }
            (col.lower, col.upper) = (value.clone(), value);
        }
        self.stats.polished += 1;
        self.stats.reference_calls += 1;
        let limit = self.battery.reference_time_limit;
        let options = vec![field("time_limit", limit)];
        let raw = worker.solve(&mps::write(&fixed)?, &options, Duration::from_secs_f64(2.0 * limit + 2.0));
        let point = match raw.map_err(|error| format!("cannot run the reference: {error}"))? {
            Raw::Reply { fields, .. } => protocol::exact_claim(&fields).ok().and_then(|claim| claim.point),
            _ => None,
        };
        Ok(Offer { point, ray: None, refused: kind::REFERENCE_WRONG })
    }

    /// Asks the exact reference solver about the base instance. Its point is checked
    /// and becomes a proof; its bound is trusted.
    fn consult(&mut self, base: &Instance, facts: &mut Facts, found: &mut Vec<(Option<usize>, Finding)>) -> Result<(), String> {
        let Some(worker) = &mut self.reference else {
            return Ok(());
        };
        let limit = self.battery.reference_time_limit;
        let options = vec![field("time_limit", limit)];
        let raw = worker.solve(&mps::write(base)?, &options, Duration::from_secs_f64(2.0 * limit + 2.0));
        self.stats.reference_calls += 1;
        let mut unavailable = |reason: String| {
            found.push((None, finding(REFERENCE_UNAVAILABLE, reason)));
            Ok(())
        };
        let fields = match raw.map_err(|error| format!("cannot run the reference: {error}"))? {
            Raw::Reply { fields, .. } => fields,
            other => return unavailable(format!("the reference did not answer: {other:?}")),
        };
        let claim = match protocol::exact_claim(&fields) {
            Ok(claim) => claim,
            Err(reason) => return unavailable(format!("the reference's answer was not understood: {reason}")),
        };
        let to_min = |value: Ext| if base.sense == Sense::Min { value } else { value.affine(&q(-1), &q(0)) };
        let mut objective: Option<Q> = None;
        if let Some(point) = claim.point.filter(|point| point.len() == base.cols.len()) {
            let audit = audit(base, &point);
            if audit.tier != Tier::Exact {
                let detail = format!("the reference's point is not exactly feasible (worst at {:?})", audit.worst);
                found.push((None, finding(kind::REFERENCE_WRONG, detail)));
                return Ok(());
            }
            let value = base.min_form(&audit.objective);
            facts.learn_upper(Ext::Finite(value.clone()));
            self.keep(&value, || point);
            objective = Some(value);
        }
        match (claim.status, objective) {
            (Status::Optimal, Some(objective)) => {
                facts.reference_lower = claim.dual_bound.map(to_min).unwrap_or(Ext::Finite(objective));
            }
            (Status::Infeasible, None) => facts.reference_lower = Ext::PosInf,
            (Status::Unbounded, _) => facts.reference_upper = Ext::NegInf,
            (status, _) => {
                let reason = get(&fields, "reason").map_or(String::new(), |reason| format!(": {reason}"));
                return unavailable(format!("the reference reached no conclusion ({status:?}{reason})"));
            }
        }
        Ok(())
    }
}

/// How far to go for a case that its certificates leave open.
#[derive(Clone, Copy)]
struct Effort {
    searched: bool,
    audited: bool,
}

/// A point and a ray that someone offers as certificates.
struct Offer {
    point: Option<Vec<Q>>,
    ray: Option<Vec<Q>>,
    /// The kind of finding it is when the kernel refuses them: whoever offers only
    /// what should be exactly feasible is at fault.
    refused: &'static str,
}

impl Offer {
    fn none() -> Offer {
        Offer { point: None, ray: None, refused: SEARCH_REJECTED }
    }
}

/// Takes an offered point and ray as certificates, if the kernel accepts them. One it
/// refuses is a fault of the harness's search or of the reference, and is reported.
fn learn(instance: &Instance, facts: &mut Facts, offer: Offer) -> Result<(), Finding> {
    let Offer { point: Some(point), ray, refused } = offer else {
        return Ok(());
    };
    let audit = audit(instance, &point);
    if point.len() != instance.cols.len() || audit.tier != Tier::Exact {
        let detail = format!("an offered point is not exactly feasible (worst at {:?})", audit.worst);
        return Err(finding(refused, detail));
    }
    facts.learn_upper(Ext::Finite(instance.min_form(&audit.objective)));
    match ray {
        Some(ray) if proves_unbounded(instance, &ray) => facts.learn_upper(Ext::NegInf),
        Some(_) => return Err(finding(refused, "an offered ray proves nothing".into())),
        None => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn like_columns_are_kept_alike_only_in_a_timed_repriced_mip_of_the_corpus() {
        let specs = toml::from_str(include_str!("../../../batteries/solvers.toml")).unwrap();
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
        let text = include_str!("../../../batteries/selftest-corpus/fixed-charge.mps");
        for (family, integer, neighbours, measuring, whole) in [
            ("corpus:a", true, "'reprice', 'drop-rows'", true, true),
            ("corpus:a", true, "'reprice', 'drop-rows'", false, false),
            ("corpus:a", true, "'fix'", true, false),
            ("corpus:a", false, "'reprice'", true, false),
            ("knapsack", true, "'reprice'", true, false),
        ] {
            let battery = toml::from_str(&format!("solvers = ['candidate-simplex']\nneighbours = [{neighbours}]")).unwrap();
            let mut engine = Engine::new(battery, &specs, &sandbox).unwrap();
            engine.measuring = measuring;
            let mut instance = import::read(text).unwrap();
            instance.cols.iter_mut().for_each(|col| col.integer &= integer);
            let case = Case::certify(family, instance, Certificates::default()).unwrap();
            assert_eq!(engine.whole(&case), whole, "{family} integer {integer} [{neighbours}] measuring {measuring}");
        }
    }

    #[test]
    fn an_optimum_is_lost_by_units_and_not_against_the_objective() {
        // min x + y, x + y >= 1e8, the second row being `big` (y - z) <= 0.
        let model = |cost: &str, big: &str| {
            let text = format!(
                "NAME a\nROWS\n N obj\n G r\n L s\nCOLUMNS\n x obj {cost}\n x r 1\n y obj {cost}\n y r 1\n y s {big}\n z s -{big}\n\
                 RHS\n RHS r 1e8\nENDATA\n"
            );
            mps::parse(&text).unwrap()
        };
        let best = [q(100_000_000), q(0), q(0)];
        let kind = |instance: &Instance, by: Q, best: &[Q]| {
            let x = [&best[0] + by, best[1].clone(), best[2].clone()];
            lost(instance, &x, &instance.objective(&x), best).map(|(kind, _)| kind)
        };
        let plain = model("1", "1");
        // 3 units at 1e8, which the kernel allows, and both sides of 0.01 and of 1e-5 with its room
        // of 4 * 2^-52 * 1e8, which is 9e-8.
        assert!(!exceeds(&Ext::Finite(q(100_000_003)), &Ext::Finite(q(100_000_000))));
        assert_eq!(kind(&plain, q(3), &best), Some(LOST_OPTIMUM));
        assert_eq!(kind(&plain, ratio(1, 100), &best), Some(LOST_OPTIMUM));
        assert_eq!(kind(&plain, ratio(99, 10_000), &best), Some(LOST_SLIGHTLY));
        assert_eq!(kind(&plain, ratio(1012, 100_000_000), &best), Some(LOST_SLIGHTLY));
        assert_eq!(kind(&plain, ratio(1004, 100_000_000), &best), None);
        // A better answer has lost nothing.
        assert_eq!(kind(&plain, q(-3), &best), None);
        // The second row has terms of 1e9 and of 1e8 at another best point: 4 * 2^-52 * 2e9 is
        // 1.8e-6, and of 2e8 it is 1.8e-7.
        let level = [q(0), q(100_000_000), q(100_000_000)];
        assert_eq!(kind(&model("1", "10"), q(3), &level), None);
        assert_eq!(kind(&model("1", "1"), q(3), &level), Some(LOST_OPTIMUM));
        // A cost of 1.9e-7 moves x and one row, which 1e-7 each explains, and one of 2.1e-7 is over.
        assert_eq!(kind(&model("0.00000019", "1"), q(1_000_000), &best), None);
        assert_eq!(kind(&model("0.00000021", "1"), q(1_000_000), &best), Some(LOST_OPTIMUM));
    }

    #[test]
    fn a_loss_is_inexact_up_to_a_millionth_of_the_optimum_and_within_the_tolerances() {
        // min x, x >= 1e6, and x + y = 1e6 + 2, whose terms are large enough for a relative tolerance of 1.
        let text = "NAME a\nROWS\n N obj\n G r\n E s\nCOLUMNS\n x obj 1\n x r 1\n x s 1\n y s 1\nRHS\n RHS r 1000000\n RHS s 1000002\nENDATA\n";
        let instance = mps::parse(text).unwrap();
        let inexact = |loss: Q, miss: Q| {
            let x = [q(1_000_000) + &loss, q(2) - &loss + miss];
            maybe_inexact(&instance, &x, &x[0], &q(1_000_000))
        };
        assert!(inexact(q(1), q(0)));
        assert!(!inexact(ratio(1_000_001, 1_000_000), q(0)));
        assert!(inexact(q(1), ratio(9, 10_000_000)));
        // Relative to the size of the row, 1,000,002, the limit is 1.000002.
        assert!(inexact(q(1), q(1)));
        assert!(!inexact(q(1), ratio(11, 10)));
    }

    #[test]
    fn the_integers_decide_whether_a_loss_is_only_inexact() {
        // min x + 0.05 k, 100000 <= x <= 200000, with binaries k and free, which has no cost.
        let text = "NAME a\nROWS\n N obj\n L r\nCOLUMNS\n x obj 1\n x r 1\n M 'MARKER' 'INTORG'\n k obj 0.05\n k r 1\n free r 1\n \
                    M 'MARKER' 'INTEND'\nRHS\n RHS r 300000\nBOUNDS\n LO B x 100000\n UP B x 200000\n LO B k 0\n UP B k 1\n LO B free 0\n UP B free 1\nENDATA\n";
        let kinds = |x: &str| {
            let reply = format!("status=optimal objective=100000.05 dual_bound=100000.05 x={x}");
            let script = format!("while read verb id rest; do echo done $id {reply}; done");
            let spec = SolverSpec { command: ["sh", "-c", &script].map(String::from).into(), options: BTreeMap::new() };
            let battery: Battery = toml::from_str("solvers = ['fixed']\nfamilies = ['knapsack']").unwrap();
            let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
            let mut engine = Engine::new(battery, &BTreeMap::from([("fixed".into(), spec)]), &sandbox).unwrap();
            let options = engine.options(0, None);
            let certificates = Certificates { point: Some(vec![q(100_000), q(0), q(0)]), ..Certificates::default() };
            let found = engine.check(text, "fixed", &options, &certificates).unwrap();
            found.iter().map(|finding| finding.kind).collect::<Vec<_>>()
        };
        assert_eq!(kinds("100000.05,0,0"), [LOST_SLIGHTLY]);
        // Other integers that give the optimum as well, and integers that can't.
        assert_eq!(kinds("100000.05,0,1"), [LOST_SLIGHTLY]);
        assert_eq!(kinds("100000,1,0"), [LOST_OPTIMUM]);
    }

    #[test]
    fn a_lost_optimum_fails_only_where_upstream_can_be_asked() {
        let battery = |fields: &str| toml::from_str::<Battery>(&format!("solvers = ['a']\n{fields}")).unwrap();
        assert!(!battery("").fails(LOST_OPTIMUM));
        assert!(battery("skip = ['lost.optimum']").skips(LOST_OPTIMUM));
        assert!(battery("regressions = true").skips(LOST_OPTIMUM));
        assert!(!battery("regressions = true").fails(LOST_SLIGHTLY));
    }

    #[test]
    fn switching_lp_methods_keeps_presolve_off() {
        let specs = toml::from_str(include_str!("../../../batteries/solvers.toml")).unwrap();
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
        for (from, to, specific) in [("hipo", "simplex", "run_crossover"), ("simplex", "hipo", "simplex_strategy")] {
            let solver = format!("candidate-{to}");
            let battery = toml::from_str(&format!("solvers = ['{solver}']")).unwrap();
            let engine = Engine::new(battery, &specs, &sandbox).unwrap();
            let recorded =
                vec![field("solver", from), field("presolve", "off"), field(specific, if from == "hipo" { "on" } else { "4" })];
            let options = engine.replay_options(&solver, &recorded);
            assert_eq!(get(&options, "solver"), Some(to));
            assert_eq!(get(&options, "presolve"), Some("off"));
            assert_eq!(get(&options, specific), None);
        }
    }

    #[test]
    fn replay_keeps_an_iteration_limit_for_the_method_that_counted_it() {
        let specs = toml::from_str(include_str!("../../../batteries/solvers.toml")).unwrap();
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
        let recorded = |method: &str| vec![field("solver", method), field("simplex_iteration_limit", "65400")];
        for (from, solver, kept) in [
            ("simplex", "candidate-simplex", true),
            ("simplex", "highs-simplex", true),
            ("simplex", "candidate-hipo", false),
            ("hipo", "candidate-simplex", false),
            ("simplex", "candidate", false),
        ] {
            let battery = toml::from_str(&format!("solvers = ['{solver}']")).unwrap();
            let engine = Engine::new(battery, &specs, &sandbox).unwrap();
            let options = engine.replay_options(solver, &recorded(from));
            assert_eq!(get(&options, "simplex_iteration_limit").is_some(), kept, "{from} replayed on {solver}");
        }
    }

    #[test]
    fn work_is_optional_and_separate_from_the_answer() {
        let observe = |line| {
            let fields = protocol::Reply::parse(line).unwrap().fields;
            Timed::observe(&Raw::Reply { fields, seconds: 0.5 })
        };
        let base = observe("done 1 status=optimal objective=3 x=1,0 nodes=4294967296 lp_iterations=0");
        assert_eq!((base.nodes, base.lp_iterations), (Some(4294967296), Some(0)));
        assert_eq!(base.discarded, [None; 4], "a build without the counters is not one that discarded nothing");
        let counted = observe("done 3 status=optimal objective=3 x=1,0 discarded_sepa_lp_iterations=4 discarded_nodes=0");
        assert_eq!((counted.discarded, &counted.answer), ([Some(0), None, None, Some(4)], &base.answer));
        let bad = observe("done 2 x=1,0 objective=3 status=optimal nodes=-1 lp_iterations=bogus");
        assert_eq!((bad.nodes, bad.lp_iterations), (None, None));
        assert_eq!(base.answer, bad.answer);
        assert_ne!(base.answer, observe("done 1 status=optimal objective=3 x=0,1").answer);
        assert_ne!(base.answer, observe("done 1 status=optimal objective=3 x=1,0 dual_bound=3").answer);
    }

    #[test]
    fn reach_counts_who_solved_an_lp_and_who_branched() {
        let mut reach = Reach::default();
        for reply in [
            "done 1 status=optimal nodes=0 lp_iterations=0",
            "done 2 status=optimal nodes=1 lp_iterations=7",
            "done 3 status=optimal nodes=2 lp_iterations=20",
            "done 4 status=limit solved_again=1 nodes=101 lp_iterations=900",
            // A model without integers, and a solver that says nothing about its work.
            "done 5 status=optimal lp_iterations=3",
            "done 6 status=optimal",
        ] {
            reach.count(&protocol::Reply::parse(reply).unwrap().fields);
        }
        assert_eq!((reach.runs, reach.no_lp, reach.branched, reach.deep), (5, 1, 2, 1));
        assert_eq!((reach.nodes, reach.lp_iterations, reach.solved_again), (104, 930, 1));
    }

    #[test]
    fn a_crash_while_shrinking_keeps_both_inputs() {
        let battery: Battery = toml::from_str("solvers = ['broken']\nruns = [1, 1]\nfamilies = ['knapsack']").unwrap();
        let script = "read verb id rest; echo done $id status=error; while read verb id rest; do echo done $id status=crashed signal=11; done";
        let spec = SolverSpec { command: ["sh", "-c", script].map(String::from).into(), options: BTreeMap::new() };
        let specs = BTreeMap::from([("broken".into(), spec)]);
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
        let mut engine = Engine::new(battery, &specs, &sandbox).unwrap();
        let original = engine.run_cases(1, 1, None).unwrap();
        assert_eq!(original.kind, kind::ERROR_STATUS);
        assert_eq!(engine.stats.kinds, BTreeMap::from([(kind::ERROR_STATUS, 1)]));
        assert!(engine.stats.shrink_kinds[CRASH_SIGNAL] > 0);
        let crashes = engine.take_incidental_crashes();
        assert_eq!(crashes.len(), 1);
        let crash = &crashes[0];
        assert_eq!(crash.kind, CRASH_SIGNAL);
        let found = engine.check(&crash.text, &crash.solver, &crash.options, &crash.certificates).unwrap();
        assert_eq!(found[0].kind, CRASH_SIGNAL);
    }

    #[test]
    fn exhausting_a_worker_mid_case_keeps_a_replayable_crash() {
        let battery: Battery = toml::from_str("solvers = ['broken']\nruns = [18, 18]\nfamilies = ['knapsack']").unwrap();
        let spec = SolverSpec {
            command: ["sh", "-c", "read request; echo panic >&2; exit 101"].map(String::from).into(),
            options: BTreeMap::new(),
        };
        let specs = BTreeMap::from([("broken".into(), spec)]);
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
        let mut engine = Engine::new(battery.clone(), &specs, &sandbox).unwrap();
        let failure = engine.run_cases(1, 1, None).unwrap();
        assert!(engine.exhausted());
        assert_eq!(engine.stats.runs, 17);
        assert_eq!(failure.kind, CRASH_EXIT);
        assert!(failure.detail.contains("panic"));
        let mut replay = Engine::new(battery, &specs, &sandbox).unwrap();
        let findings = replay.check(&failure.text, &failure.solver, &failure.options, &failure.certificates).unwrap();
        assert_eq!(findings[0].kind, CRASH_EXIT);
    }

    #[test]
    fn a_crash_that_uses_up_its_worker_is_kept_when_the_baseline_is_asked() {
        let battery: Battery = toml::from_str(
            "solvers = ['broken']\nbaseline = 'silent'\nregressions = true\nruns = [2, 2]\nfamilies = ['knapsack']",
        )
        .unwrap();
        let spec = |script: &str| SolverSpec { command: ["sh", "-c", script].map(String::from).into(), options: BTreeMap::new() };
        let silent = "while read verb id rest; do echo done $id status=limit; done";
        let specs = BTreeMap::from([("broken".into(), spec("read request; exit 101")), ("silent".into(), spec(silent))]);
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 256, sanitized: None };
        let mut engine = Engine::new(battery, &specs, &sandbox).unwrap();
        let failure = engine.run_cases(1, 1, None).unwrap();
        assert!(engine.exhausted());
        assert_eq!((failure.kind.as_str(), failure.detail.contains("101")), (CRASH_EXIT, true));
        assert!(!failure.text.is_empty());
    }

    #[test]
    fn the_jobs_of_a_run_take_every_turn_of_its_queue_once_between_them() {
        let claims = std::env::temp_dir().join(format!("mip-torture-queue-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&claims);
        std::fs::create_dir_all(&claims).unwrap();
        let mut jobs = [Queue::new(claims.clone(), 7), Queue::new(claims.clone(), 7), Queue::new(claims.clone(), 7)];
        // The first job takes three turns before the others start; then they take turns in turn.
        let mut took: Vec<Vec<usize>> = vec![(0..3).map(|_| jobs[0].take().unwrap().unwrap()).collect(), Vec::new(), Vec::new()];
        for step in 1..13 {
            if let Some(turn) = jobs[step % 3].take().unwrap() {
                took[step % 3].push(turn);
            }
        }
        assert_eq!(took, [vec![0, 1, 2, 5], vec![3, 6], vec![4]]);
        assert!(jobs.iter_mut().all(|job| job.take().unwrap().is_none()));
        // A queue that cannot be written to is an error, not a queue that is used up.
        std::fs::remove_dir_all(&claims).unwrap();
        assert!(Queue::new(claims, 7).take().is_err());
    }
}
