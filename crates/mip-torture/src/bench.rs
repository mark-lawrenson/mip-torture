//! Benchmarking: is one solver faster than another, and how sure is that?
//!
//! The answer is a ratio of times with a confidence interval, built so that it cannot
//! be bought by fitting a solver to the instances:
//!
//! - The instances are drawn from the seed, and the seed can be taken from the bytes
//!   of the solvers under test (`--seed-from`), so every change to a solver is timed
//!   on instances it has never been run on.
//! - Every draw of a timed instance is moved by a number from the seed
//!   (`Draw::seeded`). Hegel opens each run with its simplest case and repeats small
//!   ones, whatever the seed, and a solver could know those: before this, one timed
//!   instance in nine was a repeat. No text is timed twice now, and `./ci` checks it.
//! - Both solvers get the identical text of one random rewrite of each instance, with
//!   fresh names and row and column order, one right after the other. Who is first
//!   changes with every pair and with every round. Whatever disturbs the machine
//!   disturbs both.
//! - Both run on one processor: a job of a benchmark is held on one (`taskset`), and
//!   its solvers with it, the jobs on one thread of every core before a second of
//!   any. Left to the scheduler, a solver process was seen on every processor of the
//!   machine within 15 seconds, and upstream against itself came out between 0.993
//!   and 1.008 over twelve runs; held, between 0.995 and 1.001 on the same seeds.
//! - Fresh processes: no process is timed for longer than a round (`Engine::renew`).
//!   Two processes of one solver can differ by 2 to 3% for as long as they live,
//!   whatever they are given. Of 200 runs of upstream against itself, each with one
//!   pair of processes, three were that far from 1 and one was called "slower".
//!   Started again before every round, such a pair is one round of a run: on the
//!   same seeds no run was more than 1.5% from 1 and none was called anything.
//! - Each fresh process solves a model of two columns before it is timed. Its first
//!   answer waits for the process to start, and the second process starts meanwhile:
//!   the first pair of a job read 0.55.
//! - Time is what the harness measured from request to reply. Nothing a solver says
//!   about its own work counts.
//! - Every timed answer is judged like any other. A run that earns a failing finding
//!   is scored as ten times the time limit, and a run without a conclusion as the
//!   time limit, however early it gave up. Being wrong is never fast.
//! - A corpus file is never timed as it is, but as a drawn neighbour of it
//!   (`neighbour.rs`): other costs, some integers fixed, some rows left out. Knowing
//!   the file, or its optimum, by heart is worth nothing. The neighbours of one file
//!   are alike, so their ratios are averaged into one before anything is resampled:
//!   the interval is over files, and a file cannot count twice.
//! - `speedup` is one verdict over several benchmarks, in two modes. `fast` asks for
//!   "faster" on the generated instances and on neighbours of the corpus both: what
//!   only one of them shows is fitted to it. `long` asks for it on neighbours of the
//!   files that take upstream 20 seconds to minutes, which no generator reaches. The
//!   default asks for it there and for no slowdown on the fast ones.
//! - Only the pairs in the bracket are compared, as in the time brackets of
//!   Achterberg and Wunderling: those that at least one of the two solvers concluded
//!   on, and of which at least one took `at_least` seconds. A neighbour of a long
//!   model is often a short one, and a pair that neither concludes on says nothing
//!   about which is faster. Both conditions treat the two sides alike.
//! - The verdict is the interval, not the point, and the interval is read twice as
//!   wide as it is (`SURE`): "faster" only if the 95% interval of the ratio, at twice
//!   its width above the ratio, is still below 0.99. A solver that only takes another
//!   path through the search moves the time of a long model by a third, and on a
//!   dozen such models the plain 95% interval called one such solver in thirty
//!   "faster". A verdict that is asked for after every change must not be won by
//!   asking often.
//! - `speedup` asks again where it is worth it. A difference that the interval shows
//!   at half its width (`HINT`) and not at twice is neither there nor absent, so the
//!   battery is timed for another round on other instances, the rounds are put
//!   together, and the same rule reads the result: up to `ROUNDS` times. A clear
//!   speedup costs one round and so does none at all.
//! - A few pairs are no evidence, however far apart their times are. The interval comes
//!   from resampling, and one instance resampled is always itself: its interval has no
//!   width, and any difference on it above 1% was "slower" or "faster". Below
//!   `FEWEST_PAIRS` pairs or `FEWEST_INSTANCES` instances the verdict is "not shown".
//! - A difference under 1% is not called one: with thousands of instances the
//!   interval gets narrower than what the order of two processes in memory does to
//!   their times.

use crate::engine::{Battery, Measured};
use mt_kernel::num::{approx, Ext};
use mt_kernel::rules::{Assessment, Claim, Status};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// How an answer called optimal was finished. The kernel takes any that is within its
/// tolerances, and they are wider than what HiGHS works to: 1e-5 of the objective where
/// HiGHS closes the gap to 1e-6. A solver that uses up the difference is not wrong, and
/// not faster at the same work either.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Finish {
    /// The value of its point, on the scale on which smaller is better.
    pub value: f64,
    /// How far the bound it states is below that.
    pub open: f64,
    /// The most its point misses an integer, or a row or bound over the size of its terms.
    pub missed: f64,
}

impl Finish {
    pub fn of(claim: &Claim, assessment: &Assessment) -> Option<Finish> {
        let (Status::Optimal, Some(audit), Some(upper)) = (claim.status, &assessment.audit, &assessment.upper) else {
            return None;
        };
        let value = upper.value.finite()?;
        // The first bound an assessment lists is the one the solver stated, if it stated one.
        let stated = (assessment.lower.len() > 1).then(|| &assessment.lower[0].value);
        let open = match stated {
            Some(Ext::Finite(bound)) => approx(&(value - bound)),
            Some(Ext::NegInf) | None => f64::INFINITY,
            Some(Ext::PosInf) => 0.0,
        };
        Some(Finish { value: approx(value), open, missed: approx(&audit.scaled_violation).max(approx(&audit.integrality)) })
    }

    /// What HiGHS leaves open when it is asked for no gap, and room for rounding in the value.
    fn slack(&self) -> f64 {
        2e-6 + 1e-9 * self.value.abs()
    }

    /// Whether its point misses something by more than rounding can explain. A miss of 1e-16
    /// is on one side or the other by chance, and says nothing about a solver.
    fn misses(&self) -> bool {
        self.missed > 1e-9
    }

    pub fn json(&self) -> Value {
        json!({"value": self.value, "open": self.open, "missed": self.missed})
    }

    pub fn read(value: &Value) -> Option<Finish> {
        // An open gap without a bound is infinite, which JSON has no number for.
        let open = value["open"].as_f64().unwrap_or(f64::INFINITY);
        Some(Finish { value: value["value"].as_f64()?, open, missed: value["missed"].as_f64()? })
    }
}

/// How two solvers finished the same texts: of the instances that both called optimal, those
/// on which one alone was looser, first the baseline and then the other.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finishes {
    pub pairs: u64,
    /// Its point is worse than one of the other that misses nothing.
    pub worse: [u64; 2],
    /// Its own bound leaves its gap open.
    pub open: [u64; 2],
    /// Its point needs the tolerances to be feasible.
    pub missed: [u64; 2],
}

/// A side is called looser when a fair coin would give its count one time in this many. A
/// `speedup` of three batteries reads the three counts of each after every one of up to
/// `ROUNDS` rounds, which is 36 times, and `speedup wide` 12 times. However those readings hang
/// together, a solver that is looser as often as its baseline is called so in fewer than 36 of
/// 4000 runs, 0.9%. Twelve instances on one side and none on the other are the fewest that show it.
const LOOSER: f64 = 4000.0;

/// The chance that a fair coin comes up `most` times or more in `most + least` throws.
fn coin(most: u64, least: u64) -> f64 {
    let throws = most + least;
    let mut term = -(throws as f64) * std::f64::consts::LN_2;
    let mut chance = 0.0;
    for heads in 0..=throws {
        if heads >= most {
            chance += term.exp();
        }
        term += ((throws - heads) as f64 / (heads + 1) as f64).ln();
    }
    chance.min(1.0)
}

impl Finishes {
    pub fn count(&mut self, baseline: Finish, other: Finish) {
        let sides = [(baseline, other), (other, baseline)];
        let worse = sides.map(|(one, other)| !other.misses() && one.value - other.value > one.slack());
        let open = sides.map(|(one, _)| one.open > one.slack());
        let missed = sides.map(|(one, _)| one.misses());
        self.pairs += 1;
        for (counts, seen) in [(&mut self.worse, worse), (&mut self.open, open), (&mut self.missed, missed)] {
            for side in 0..2 {
                counts[side] += u64::from(seen[side] && !seen[1 - side]);
            }
        }
    }

    /// Adds the pairs of one instance, which counts for the side that was looser on more of
    /// them. Neighbours of one corpus file are no independent witnesses: see `per_instance`.
    pub fn vote(&mut self, instance: &Finishes) {
        self.pairs += instance.pairs;
        let each = [(&mut self.worse, instance.worse), (&mut self.open, instance.open), (&mut self.missed, instance.missed)];
        for (counts, [base, new]) in each {
            counts[0] += u64::from(base > new);
            counts[1] += u64::from(new > base);
        }
    }

    /// The counts, and what the second solver is looser in, if in anything.
    pub fn json(&self) -> Value {
        let each = [("worse", self.worse), ("open", self.open), ("missed", self.missed)];
        let looser: Vec<&str> = each
            .iter()
            .filter(|(_, [base, new])| new > base && coin(*new, *base) * LOOSER < 1.0)
            .map(|(name, _)| *name)
            .collect();
        let mut out = json!({"pairs": self.pairs, "looser": looser});
        for (name, [baseline, candidate]) in each {
            out[name] = json!({"baseline": baseline, "candidate": candidate});
        }
        out
    }

    /// The counts `json` calls looser, with their figures, as a verdict gives them for its reason.
    pub fn looser(finish: &Value) -> Vec<Value> {
        let figures = |count: &Value| {
            let alone = &finish[count.as_str().unwrap_or_default()];
            json!({"count": count, "candidate_alone": alone["candidate"], "baseline_alone": alone["baseline"],
                   "pairs": finish["pairs"]})
        };
        finish["looser"].as_array().into_iter().flatten().map(figures).collect()
    }

    /// Adds counts that `json` wrote.
    pub fn add(&mut self, value: &Value) {
        let count = |value: &Value| value.as_u64().unwrap_or(0);
        self.pairs += count(&value["pairs"]);
        for (name, counts) in [("worse", &mut self.worse), ("open", &mut self.open), ("missed", &mut self.missed)] {
            counts[0] += count(&value[name]["baseline"]);
            counts[1] += count(&value[name]["candidate"]);
        }
    }
}

/// What one run counts as, in seconds, and what it was.
pub fn score(battery: &Battery, run: &crate::engine::Timed) -> (f64, &'static str) {
    let limit = battery.time_limit;
    match run.seconds {
        _ if run.kinds.iter().any(|kind| battery.fails(kind)) => (10.0 * limit, "failed"),
        Some(seconds) if run.concluded => (seconds, "solved"),
        _ => (limit, "unsolved"),
    }
}

/// One measured case as a line of output.
pub fn line(battery: &Battery, case: &Measured) -> Value {
    let scored: Vec<(f64, &str)> = case.runs.iter().map(|run| score(battery, run)).collect();
    let mut line = json!({
        "event": "timing",
        "family": case.family,
        // What was timed, so that two runs can be seen to have timed the same instances or others.
        "instance": format!("{:016x}", case.text),
        "columns": case.cols,
        "rows": case.rows,
        "seconds": scored.iter().map(|(seconds, _)| *seconds).collect::<Vec<f64>>(),
        "states": scored.iter().map(|(_, state)| *state).collect::<Vec<&str>>(),
        "kinds": case.runs.iter().map(|run| run.kinds.clone()).collect::<Vec<_>>(),
        "unblamed": case.unblamed,
        "skipped": case.skipped,
        "finish": case.runs.iter().map(|run| run.finish.map(|finish| finish.json())).collect::<Vec<_>>(),
    });
    if battery.diagnostics {
        line["nodes"] = case.runs.iter().map(|run| json!(run.nodes)).collect();
        line["lp_iterations"] = case.runs.iter().map(|run| json!(run.lp_iterations)).collect();
        line["ipm_iterations"] = case.runs.iter().map(|run| json!(run.ipm_iterations)).collect();
        line["crossover_iterations"] = case.runs.iter().map(|run| json!(run.crossover_iterations)).collect();
        for (index, key) in crate::engine::DISCARDED.into_iter().enumerate() {
            line[key] = case.runs.iter().map(|run| json!(run.discarded[index])).collect();
        }
        line["answer"] = case.runs.iter().map(|run| json!(run.answer)).collect();
    }
    if case.runs.iter().any(|run| run.died.is_some()) {
        line["died"] = case.runs.iter().map(|run| json!(run.died)).collect();
    }
    if battery.track {
        line["integral"] = case.runs.iter().map(|run| json!(run.integral)).collect();
        line["gap"] = case.runs.iter().map(|run| json!(run.gap)).collect();
        if scored.iter().all(|(_, state)| *state == "unsolved") {
            line["tracking"] = tracking(&case.runs);
        }
    }
    line
}

/// The tracking reading of a pair that no solver concluded on, where the time says
/// nothing: for each candidate, its primal-dual integral over the baseline's, and when
/// its gap first reached the baseline's final gap, by HiGHS's clock ("never" if it did
/// not). For the panel only: no verdict, leaning, round or exit code reads it.
fn tracking(runs: &[crate::engine::Timed]) -> Value {
    let base = &runs[0];
    let reading = |run: &crate::engine::Timed| {
        let ratio = match (run.integral, base.integral) {
            (Some(new), Some(old)) if old > 0.0 => json!(rounded(new / old)),
            _ => Value::Null,
        };
        let reach = match (base.gap.filter(|gap| gap.is_finite()), &run.gap_trace) {
            (Some(target), Some(trace)) => {
                trace.iter().find(|(_, gap)| *gap <= target).map_or(json!("never"), |(seconds, _)| json!(seconds))
            }
            _ => Value::Null,
        };
        (ratio, reach)
    };
    let (ratios, reaches): (Vec<Value>, Vec<Value>) = runs[1..].iter().map(reading).unzip();
    json!({"integral_ratio": ratios, "reach_seconds": reaches, "baseline_gap": base.gap})
}

/// The tracking readings of a panel's unsolved pairs, for each candidate: how many
/// there were, the geometric mean of the integral ratios, and how many reached the
/// baseline's final gap and how many never did.
pub fn unsolved(timings: &[Value]) -> Value {
    let readings: Vec<&Value> = timings.iter().filter_map(|timing| timing.get("tracking")).collect();
    let candidates = readings.iter().map(|reading| reading["integral_ratio"].as_array().map_or(0, Vec::len)).max().unwrap_or(0);
    let each = |candidate: usize| {
        let logs: Vec<f64> = readings
            .iter()
            .filter_map(|reading| reading["integral_ratio"][candidate].as_f64())
            .filter(|ratio| *ratio > 0.0)
            .map(f64::ln)
            .collect();
        let ratio = (!logs.is_empty()).then(|| rounded((logs.iter().sum::<f64>() / logs.len() as f64).exp()));
        let reach = |reading: &&&Value| reading["reach_seconds"][candidate].clone();
        json!({"pairs": readings.len(), "integral_ratio": ratio,
               "reached": readings.iter().filter(|reading| reach(reading).is_number()).count(),
               "never": readings.iter().filter(|reading| reach(reading) == "never").count()})
    };
    json!((0..candidates).map(each).collect::<Vec<_>>())
}

/// The time of a candidate relative to a baseline over the same instances.
#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    pub instances: usize,
    /// The geometric mean of `(candidate + shift) / (baseline + shift)`: below 1, the candidate is faster.
    pub ratio: f64,
    /// The 95% interval of that mean, from resampling the instances.
    pub low: f64,
    pub high: f64,
}

/// The least difference that is called one: 1%.
pub const MARGIN: f64 = 0.01;
/// A difference is believed when the interval shows it at this many times its width.
pub const SURE: f64 = 2.0;
/// The fewest pairs, and the fewest instances they are of, that a verdict of "faster", "slower" or
/// "no difference shown" is read from. The files of a corpus are its instances. With fewer it is
/// `TOO_FEW`: no speedup where one must show, and no slowdown where there must be none.
pub const FEWEST_PAIRS: usize = 8;
pub const FEWEST_INSTANCES: usize = 5;
pub const TOO_FEW: &str = "not shown";
/// It is worth another round when the interval shows it at this part of its width.
pub const HINT: f64 = 0.5;
/// The most rounds `speedup` times a battery for.
pub const ROUNDS: u64 = 4;

/// How a fixed-round verdict reads its interval: at 1.5 times its width, with the 1%
/// margin. It is read once, so it pays for no repeated looks, only for what changing
/// the path does to a long model. Simulated at the noise of seed-changed upstream on
/// the long models, a solver that is no faster was called "faster" in 0.08 to 0.33% of
/// verdicts of 2 to 20 rounds. At 1.25 times it was 0.28 to 0.88%, too near a ceiling
/// of 1%, and the plain interval 0.8 to 2.3%. See `experiments/README.md`.
pub const FIXED_WIDTH: f64 = 1.5;

/// The fewest rounds of a fixed-round verdict.
pub const FIXED_MIN_ROUNDS: u64 = 2;

/// The fixed-round mode of `speedup`: for the share of pairs that reach the bracket, and
/// for a speedup expected to take this fraction off the time, the fewest rounds of
/// `long-wide-t8` that show it 80% of the time at `FIXED_WIDTH`. Simulated at the upper end
/// of the noise of a seed change (sd 0.168 of a pair's log ratio at eight threads, 95%
/// interval 0.083 to 0.229) and with gains that differ between files by sd 0.05; HARNESS.md
/// has the power and the false "faster" of each entry, and when to plan more rounds.
pub const FIXED: [(f64, &[(f64, u64)]); 3] = [
    (0.52, &[(0.20, 2), (0.15, 2), (0.10, 6), (0.08, 10)]),
    (0.40, &[(0.20, 2), (0.15, 3), (0.10, 8), (0.08, 13)]),
    (0.26, &[(0.20, 2), (0.15, 4), (0.10, 12), (0.08, 20)]),
];
/// The corpus files `FIXED` was sized on. Power follows from the number of files, so on
/// any other number the rounds would promise what they do not give.
pub const FIXED_FILES: usize = 40;

/// The rounds for an expected effect where `share` of the pairs reach the bracket: those
/// of the largest share and the largest effect of `FIXED` that are no larger than given.
pub fn fixed_rounds(effect: f64, share: f64) -> Option<u64> {
    let (_, effects) = FIXED.iter().find(|(planned, _)| share >= *planned)?;
    effects.iter().find(|(planned, _)| effect >= *planned).map(|(_, rounds)| *rounds)
}

impl Comparison {
    /// What the interval shows when each end is taken `width` times as far from the ratio.
    pub fn shows(&self, width: f64) -> &'static str {
        let end = |end: f64| self.ratio * (end / self.ratio).powf(width);
        match (end(self.high) < 1.0 - MARGIN, end(self.low) > 1.0 + MARGIN) {
            (true, _) => "faster",
            (_, true) => "slower",
            _ => "no difference shown",
        }
    }

    /// The difference that more instances could make believed: there or not, it is one that `shows(SURE)` gives too.
    pub fn leaning(&self) -> &'static str {
        self.shows(HINT)
    }
}

const RESAMPLES: usize = 2000;

/// A splitmix64 stream: resampling needs numbers that are spread evenly, not secrets.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut word = *state;
    word = (word ^ (word >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    word = (word ^ (word >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    word ^ (word >> 31)
}

/// The log of the ratio of one pair of times. `shift` is added to both, so that
/// differences far below it, which are noise, do not count as ratios.
pub fn log_ratio(baseline: f64, candidate: f64, shift: f64) -> f64 {
    ((candidate + shift) / (baseline + shift)).ln()
}

/// Compares over instances: `logs` holds the mean log ratio of each.
pub fn compare(logs: &[f64], seed: u64) -> Option<Comparison> {
    let count = logs.len();
    if count == 0 {
        return None;
    }
    let mean = |values: &mut dyn Iterator<Item = f64>| values.sum::<f64>() / count as f64;
    let mut state = seed;
    let mut means: Vec<f64> =
        (0..RESAMPLES).map(|_| mean(&mut (0..count).map(|_| logs[(next(&mut state) % count as u64) as usize]))).collect();
    means.sort_by(f64::total_cmp);
    let at = |fraction: f64| means[((RESAMPLES - 1) as f64 * fraction).round() as usize].exp();
    Some(Comparison { instances: count, ratio: mean(&mut logs.iter().copied()).exp(), low: at(0.025), high: at(0.975) })
}

/// What a pair is a pair of. Every draw of a corpus file is a neighbour of the same
/// instance; a generated case is an instance of its own.
fn instance(family: &str, index: usize) -> String {
    if family.starts_with("corpus:") {
        family.to_string()
    } else {
        index.to_string()
    }
}

/// One mean log ratio per instance.
pub fn per_instance(cases: &[(&str, f64)]) -> Vec<f64> {
    let mut groups: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for (index, (family, log)) in cases.iter().enumerate() {
        groups.entry(instance(family, index)).or_default().push(*log);
    }
    groups.values().map(|logs| logs.iter().sum::<f64>() / logs.len() as f64).collect()
}

fn rounded(value: f64) -> Value {
    json!((value * 10_000.0).round() / 10_000.0)
}

/// Compare only completed solves. A timeout can look like less work just because it stopped early.
fn diagnostics(timings: &[&Value], candidate: usize) -> Value {
    let solved = timings.iter().filter(|t| t["states"][0] == "solved" && t["states"][candidate] == "solved");
    let changes = |key: &str| {
        let mut compared = 0;
        let mut changed = 0;
        for timing in solved.clone() {
            let (base, new) = (&timing[key][0], &timing[key][candidate]);
            if !base.is_null() && !new.is_null() {
                compared += 1;
                changed += usize::from(base != new);
            }
        }
        json!({"compared": compared, "changed": changed})
    };
    json!({"nodes": changes("nodes"), "lp_iterations": changes("lp_iterations"), "answer": changes("answer"),
           "ipm_iterations": changes("ipm_iterations"), "crossover_iterations": changes("crossover_iterations")})
}

/// The report: every solver after the first against the first, overall and per family.
/// Only the pairs in the bracket are compared: those that one side at least concluded
/// on, and of which one side took `at_least` seconds. The verdict reads the interval at
/// `width` times its width: `SURE`, or `FIXED_WIDTH` for a fixed-round verdict. It is `TOO_FEW`
/// for few pairs or none. Only where no pair was concluded on, which is no run at all, is there no report.
pub fn report(solvers: &[String], timings: &[Value], shift: f64, at_least: f64, seed: u64, width: f64) -> Vec<Value> {
    let times = |timing: &Value, solver: usize| timing["seconds"][solver].as_f64().unwrap_or(f64::NAN);
    let mut out = Vec::new();
    for candidate in 1..solvers.len() {
        // An answer that failed counts wherever it was given, in the bracket or outside it.
        let failed = |solver: usize| timings.iter().filter(|timing| timing["states"][solver] == "failed").count();
        let failed = [failed(0), failed(candidate)];
        let every = timings.len();
        // The longer of the two times decides, whichever side it is on: choosing by the
        // baseline's time alone would keep the pairs it was slow on and call that a speedup.
        // A pair that neither concluded on says nothing about which of them is faster.
        let concluded = |timing: &&Value| [0, candidate].iter().any(|solver| timing["states"][*solver] != "unsolved");
        let long = |timing: &&Value| times(timing, 0).max(times(timing, candidate)) >= at_least;
        if !timings.iter().any(|timing| concluded(&timing)) {
            continue;
        }
        let timings: Vec<&Value> = timings.iter().filter(concluded).filter(long).collect();
        let compared = |cases: &[&Value]| {
            let logs: Vec<(&str, f64)> = cases
                .iter()
                .map(|timing| {
                    (timing["family"].as_str().unwrap_or_default(), log_ratio(times(timing, 0), times(timing, candidate), shift))
                })
                .collect();
            compare(&per_instance(&logs), seed)
        };
        let overall = compared(&timings);
        let count = overall.as_ref().map_or(0, |overall| overall.instances);
        let figure = |of: fn(&Comparison) -> f64| overall.as_ref().map_or(Value::Null, |overall| rounded(of(overall)));
        let enough = timings.len() >= FEWEST_PAIRS && count >= FEWEST_INSTANCES;
        let mut instances: BTreeMap<String, Finishes> = BTreeMap::new();
        for (index, timing) in timings.iter().enumerate() {
            let finish = |solver: usize| Finish::read(&timing["finish"][solver]);
            if let (Some(baseline), Some(other)) = (finish(0), finish(candidate)) {
                let family = timing["family"].as_str().unwrap_or_default();
                instances.entry(instance(family, index)).or_default().count(baseline, other);
            }
        }
        let mut finishes = Finishes::default();
        instances.values().for_each(|pairs| finishes.vote(pairs));
        let mut families: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
        for timing in timings.iter().copied() {
            // Corpus instances are one family each; they are reported together.
            let family = timing["family"].as_str().unwrap_or_default();
            families.entry(family.split(':').next().unwrap_or(family).to_string()).or_default().push(timing);
        }
        let by_family: BTreeMap<&String, Value> = families
            .iter()
            .filter_map(|(family, cases)| Some((family, cases.len(), compared(cases)?)))
            .map(|(family, pairs, part)| {
                let value = json!({"pairs": pairs, "instances": part.instances, "ratio": rounded(part.ratio),
                                   "low": rounded(part.low), "high": rounded(part.high)});
                (family, value)
            })
            .collect();
        let states = |solver: usize, state: &str| timings.iter().filter(|timing| timing["states"][solver] == state).count();
        let total = |solver: usize| rounded(timings.iter().map(|timing| times(timing, solver)).sum());
        let wins = |faster: usize, slower: usize| {
            timings.iter().filter(|timing| times(timing, faster) + shift < (times(timing, slower) + shift) * 0.9).count()
        };
        let mut comparison = json!({
            "event": "comparison",
            "baseline": solvers[0],
            "candidate": solvers[candidate],
            "pairs": timings.len(),
            // The bracket, and the pairs that were timed and are outside it.
            "at_least": at_least,
            "outside": every - timings.len(),
            "instances": count,
            "fewest": {"pairs": FEWEST_PAIRS, "instances": FEWEST_INSTANCES},
            "ratio": figure(|overall| overall.ratio),
            "low": figure(|overall| overall.low),
            "high": figure(|overall| overall.high),
            "verdict": overall.as_ref().filter(|_| enough).map_or(TOO_FEW, |overall| overall.shows(width)),
            "width": width,
            "leaning": overall.as_ref().map_or(TOO_FEW, Comparison::leaning),
            "shift": shift,
            "seconds": {"baseline": total(0), "candidate": total(candidate)},
            "solved": {"baseline": states(0, "solved"), "candidate": states(candidate, "solved")},
            "unsolved": {"baseline": states(0, "unsolved"), "candidate": states(candidate, "unsolved")},
            "failed": {"baseline": failed[0], "candidate": failed[1]},
            "finish": finishes.json(),
            // Cases one side won by more than a tenth.
            "wins": {"baseline": wins(0, candidate), "candidate": wins(candidate, 0)},
            "by_family": by_family,
        });
        if timings.first().is_some_and(|timing| timing.get("answer").is_some()) {
            comparison["diagnostics"] = diagnostics(&timings, candidate);
        }
        out.push(comparison);
    }
    out
}

/// One benchmark of a verdict on a speedup.
pub struct Part {
    pub battery: String,
    /// Whether every timed answer passed.
    pub clean: bool,
    pub comparisons: Vec<Value>,
    /// Whether the speedup must show here. Where it need not, it must not be a slowdown.
    pub must_show: bool,
    /// How many rounds were timed; the comparisons are over all of them together.
    pub rounds: u64,
}

impl Part {
    fn every(&self, key: &str, holds: impl Fn(&Value) -> bool) -> bool {
        self.clean && !self.comparisons.is_empty() && self.comparisons.iter().all(|comparison| holds(&comparison[key]))
    }

    /// Whether every comparison says "faster" and no timed answer failed.
    pub fn shown(&self) -> bool {
        self.every("verdict", |verdict| verdict == "faster")
    }

    /// The counts in which a candidate finished less than the baseline, with their figures.
    /// The time it saves by that is no speedup, so the verdict does not stand on it.
    fn looser(&self) -> Vec<Value> {
        let mut named: Vec<Value> =
            self.comparisons.iter().flat_map(|comparison| Finishes::looser(&comparison["finish"])).collect();
        named.iter_mut().for_each(|count| count["battery"] = json!(self.battery));
        named
    }

    /// Whether this benchmark leaves the verdict standing.
    pub fn passed(&self) -> bool {
        if !self.looser().is_empty() {
            false
        } else if self.must_show {
            self.shown()
        } else {
            self.every("verdict", |verdict| verdict != "slower")
        }
    }

    /// Whether another round could change `passed`: a speedup that must show and only
    /// leans that way, or a slowdown that would fail and only leans that way.
    pub fn open(&self) -> bool {
        if !self.looser().is_empty() {
            false
        } else if self.must_show {
            !self.shown() && self.every("leaning", |leaning| leaning == "faster")
        } else {
            self.passed() && !self.every("leaning", |leaning| leaning != "slower")
        }
    }
}

/// One verdict over several benchmarks. A speedup holds only if it shows on every
/// benchmark that asks for it, and is not a slowdown on any of the others: what one
/// kind of instance shows and another takes back is fitted to the first.
pub fn speedup(parts: &[Part]) -> Value {
    // The part of the pairs that was in the bracket: what `--share` plans the rounds from.
    let share = |comparison: &Value| {
        let (inside, outside) = (comparison["pairs"].as_f64()?, comparison["outside"].as_f64()?);
        Some(rounded(inside / (inside + outside)))
    };
    let listed: Vec<Value> = parts
        .iter()
        .map(|part| {
            let seen: Vec<Value> = part
                .comparisons
                .iter()
                .map(|comparison| {
                    let of = |key: &str| comparison[key].clone();
                    json!({"candidate": of("candidate"), "pairs": of("pairs"), "instances": of("instances"),
                           "ratio": of("ratio"), "low": of("low"), "high": of("high"),
                           "verdict": of("verdict"), "leaning": of("leaning"), "share": share(comparison),
                           "looser": comparison["finish"]["looser"]})
                })
                .collect();
            let asked = if part.must_show { "faster" } else { "not slower" };
            json!({"battery": part.battery, "ok": part.clean, "asked": asked, "rounds": part.rounds, "shown": part.shown(),
                   "passed": part.passed(), "comparisons": seen})
        })
        .collect();
    let held = parts.iter().any(|part| part.must_show) && parts.iter().all(Part::passed);
    let looser: Vec<Value> = parts.iter().flat_map(Part::looser).collect();
    json!({"event": "speedup", "held": held, "looser": looser, "parts": listed})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Measured, Timed};

    #[test]
    fn a_speedup_holds_only_if_every_benchmark_shows_it_and_no_answer_failed() {
        let part = |name: &str, clean: bool, verdicts: &[&str]| Part {
            battery: name.to_string(),
            clean,
            comparisons: verdicts.iter().map(|verdict| json!({"verdict": verdict})).collect(),
            must_show: true,
            rounds: 1,
        };
        let held = |parts: &[Part]| speedup(parts)["held"].clone();
        assert_eq!(held(&[part("random", true, &["faster"]), part("perturbed", true, &["faster"])]), true);
        // Fitted to the kinds of model the corpus holds, or to what the generator draws.
        assert_eq!(held(&[part("random", true, &["no difference shown"]), part("perturbed", true, &["faster"])]), false);
        assert_eq!(held(&[part("random", true, &["faster"]), part("perturbed", true, &["no difference shown"])]), false);
        assert_eq!(held(&[part("random", true, &["faster"]), part("perturbed", true, &["slower"])]), false);
        // Faster everywhere, with an answer that failed.
        assert_eq!(held(&[part("random", true, &["faster"]), part("perturbed", false, &["faster"])]), false);
        // Nothing was timed, so nothing was shown.
        assert_eq!(held(&[]), false);
        assert_eq!(held(&[part("random", true, &["faster"]), part("perturbed", true, &[])]), false);
        // Every candidate of a battery must show it.
        assert_eq!(held(&[part("random", true, &["faster", "slower"])]), false);
        let line = speedup(&[part("random", true, &["faster"]), part("perturbed", true, &["slower"])]);
        assert_eq!(
            line["parts"][0],
            json!({"battery": "random", "ok": true, "asked": "faster", "rounds": 1, "shown": true, "passed": true, "comparisons": [
            {"candidate": null, "pairs": null, "instances": null, "ratio": null, "low": null, "high": null, "verdict": "faster", "leaning": null, "share": null,
             "looser": null}]})
        );
        assert_eq!(line["parts"][1]["shown"], false);
    }

    #[test]
    fn where_a_speedup_need_not_show_it_must_not_be_a_slowdown() {
        let part = |must_show: bool, clean: bool, verdicts: &[&str]| Part {
            battery: "any".to_string(),
            clean,
            comparisons: verdicts.iter().map(|verdict| json!({"verdict": verdict})).collect(),
            must_show,
            rounds: 1,
        };
        let held = |parts: &[Part]| speedup(parts)["held"].clone();
        // Faster on the long models, and on the small ones no difference or faster too.
        assert_eq!(held(&[part(false, true, &["no difference shown"]), part(true, true, &["faster"])]), true);
        assert_eq!(held(&[part(false, true, &["faster"]), part(true, true, &["faster"])]), true);
        // Bought with a slowdown on the small ones.
        assert_eq!(held(&[part(false, true, &["slower"]), part(true, true, &["faster"])]), false);
        // Not shown where it was asked for, however fast it is elsewhere.
        assert_eq!(held(&[part(false, true, &["faster"]), part(true, true, &["no difference shown"])]), false);
        // An answer that failed where nothing was asked for still fails, and so does timing nothing there.
        assert_eq!(held(&[part(false, false, &["no difference shown"]), part(true, true, &["faster"])]), false);
        assert_eq!(held(&[part(false, true, &[]), part(true, true, &["faster"])]), false);
        // Not being slower anywhere is not a speedup.
        assert_eq!(held(&[part(false, true, &["faster"]), part(false, true, &["faster"])]), false);
        let line = speedup(&[part(false, true, &["no difference shown"]), part(true, true, &["faster"])]);
        let guard = &line["parts"][0];
        assert_eq!((&guard["asked"], &guard["shown"], &guard["passed"]), (&json!("not slower"), &json!(false), &json!(true)));
    }

    #[test]
    fn a_speedup_does_not_hold_for_a_solver_that_finishes_less_and_says_in_what() {
        let part = |must_show: bool, verdict: &str, finish: Value| Part {
            battery: "b".into(),
            clean: true,
            comparisons: vec![json!({"verdict": verdict, "leaning": verdict, "finish": finish})],
            must_show,
            rounds: 1,
        };
        let even = json!({"pairs": 40, "looser": [], "open": {"baseline": 0, "candidate": 11}});
        let early = json!({"pairs": 40, "looser": ["open"], "open": {"baseline": 0, "candidate": 14}});
        assert_eq!(speedup(&[part(true, "faster", even.clone())])["held"], true);
        let refused = speedup(&[part(true, "faster", early.clone())]);
        assert_eq!((&refused["held"], &refused["parts"][0]["shown"]), (&json!(false), &json!(true)));
        let why = json!([{"battery": "b", "count": "open", "candidate_alone": 14, "baseline_alone": 0, "pairs": 40}]);
        assert_eq!(refused["looser"], why);
        // It does not matter where it shows, and no further round is timed to look again.
        let guard = part(false, "no difference shown", early.clone());
        assert_eq!(speedup(&[part(true, "faster", even), guard])["held"], false);
        assert!(!part(true, "leaning", early).open());
    }

    #[test]
    fn a_difference_is_believed_at_twice_the_interval_and_worth_a_round_at_half() {
        let read = |ratio: f64, low: f64, high: f64| {
            let comparison = Comparison { instances: 12, ratio, low, high };
            (comparison.shows(SURE), comparison.leaning())
        };
        let nothing = "no difference shown";
        // A fifth faster, the interval a tenth above: twice that is 0.8 x 1.1 x 1.1 = 0.968.
        assert_eq!(read(0.8, 0.7, 0.88), ("faster", "faster"));
        // An eighth above: 0.8 x 1.125 x 1.125 = 1.0125 is not below 0.99, and the plain
        // interval, which ends at 0.9, called this "faster". Half of it ends at 0.849.
        assert_eq!(read(0.8, 0.7, 0.9), (nothing, "faster"));
        // 3% faster with an interval that ends at 1: half of it ends at 0.985. One that ends at 1.02: at 0.9947.
        assert_eq!(read(0.97, 0.94, 1.0), (nothing, "faster"));
        assert_eq!(read(0.97, 0.94, 1.02), (nothing, nothing));
        // The same the other way: 1.25 / 1.21 = 1.033 is above 1.01, 1.25 / 1.2656 = 0.988 is not.
        assert_eq!(read(1.25, 1.25 / 1.1, 1.4), ("slower", "slower"));
        assert_eq!(read(1.25, 1.25 / 1.125, 1.4), (nothing, "slower"));
        assert_eq!(read(1.03, 0.98, 1.08), (nothing, nothing));
        // Within the margin nothing is a difference, however narrow the interval.
        assert_eq!(read(0.995, 0.995, 0.995), (nothing, nothing));
        assert_eq!(read(1.005, 1.005, 1.005), (nothing, nothing));
    }

    #[test]
    fn another_round_is_timed_only_where_it_could_change_the_answer() {
        let part = |must_show: bool, clean: bool, read: &[(&str, &str)]| Part {
            battery: "any".to_string(),
            clean,
            comparisons: read.iter().map(|(verdict, leaning)| json!({"verdict": verdict, "leaning": leaning})).collect(),
            must_show,
            rounds: 1,
        };
        let nothing = "no difference shown";
        // Where a speedup must show: settled if it is believed, and if it does not even lean that way.
        assert!(!part(true, true, &[("faster", "faster")]).open());
        assert!(part(true, true, &[(nothing, "faster")]).open());
        assert!(!part(true, true, &[(nothing, nothing)]).open());
        assert!(!part(true, true, &[(nothing, "slower")]).open());
        assert!(!part(true, true, &[("slower", "slower")]).open());
        // Every candidate must show it, so one that does not lean that way settles it.
        assert!(part(true, true, &[("faster", "faster"), (nothing, "faster")]).open());
        assert!(!part(true, true, &[(nothing, "faster"), (nothing, nothing)]).open());
        // Where it must only not be a slowdown: open while it leans to one that is not believed.
        assert!(part(false, true, &[(nothing, "slower")]).open());
        assert!(!part(false, true, &[("slower", "slower")]).open());
        assert!(!part(false, true, &[(nothing, nothing)]).open());
        assert!(!part(false, true, &[(nothing, "faster")]).open());
        assert!(!part(false, true, &[("faster", "faster")]).open());
        assert!(part(false, true, &[("faster", "faster"), (nothing, "slower")]).open());
        // An answer that failed is not made good by another round, and nothing timed is nothing to ask about again.
        assert!(!part(true, false, &[(nothing, "faster")]).open());
        assert!(!part(false, false, &[(nothing, "slower")]).open());
        assert!(!part(true, true, &[]).open());
        assert!(!part(false, true, &[]).open());
    }

    #[test]
    fn a_fixed_round_verdict_plans_more_rounds_for_a_smaller_effect_or_share_and_refuses_too_small_ones() {
        // Between two entries, of the effect or of the share, the smaller one counts: more rounds and never fewer.
        assert_eq!(fixed_rounds(0.12, 0.52), Some(6));
        assert_eq!(fixed_rounds(0.10, 0.51), Some(8));
        assert_eq!(fixed_rounds(0.10, 0.39), Some(12));
        assert_eq!(fixed_rounds(0.9, 1.0), Some(2));
        assert_eq!(fixed_rounds(0.079, 0.52), None);
        assert_eq!(fixed_rounds(0.08, 0.26), Some(20));
        assert_eq!(fixed_rounds(0.20, 0.25), None);
        assert!(FIXED.windows(2).all(|pair| pair[0].0 > pair[1].0));
        for (_, effects) in FIXED {
            assert!(effects.windows(2).all(|pair| pair[0].0 > pair[1].0 && pair[0].1 <= pair[1].1));
            assert!(effects.iter().all(|(_, rounds)| *rounds >= FIXED_MIN_ROUNDS));
        }
    }

    #[test]
    fn diagnostics_do_not_score_work_or_count_missing_and_partial_solves_as_matches() {
        let solvers = ["base", "one", "two"].map(String::from);
        let pair = json!({"seconds": [40, 20, 80], "states": ["solved", "solved", "solved"],
                          "nodes": [0, 0, 1], "lp_iterations": [7, 8, null], "answer": ["a", "b", "a"],
                          "ipm_iterations": [9, 9, 10], "crossover_iterations": [6, 4, 6]});
        let mut short = pair.clone();
        short["seconds"] = json!([1, 2, 3]);
        let mut partial = pair.clone();
        partial["states"][0] = json!("unsolved");
        let mut timings = [pair, short, partial];
        let reports = report(&solvers, &timings, 0.0, 30.0, 1, SURE);
        let same = json!({"compared": 1, "changed": 0});
        let changed = json!({"compared": 1, "changed": 1});
        assert_eq!(
            reports[0]["diagnostics"],
            json!({"nodes": same, "lp_iterations": changed, "answer": changed,
            "ipm_iterations": same, "crossover_iterations": changed})
        );
        assert_eq!(
            reports[1]["diagnostics"],
            json!({"nodes": changed, "lp_iterations": {"compared": 0, "changed": 0}, "answer": same,
                "ipm_iterations": changed, "crossover_iterations": same})
        );
        for timing in &mut timings {
            for key in ["nodes", "lp_iterations", "ipm_iterations", "crossover_iterations", "answer"] {
                timing.as_object_mut().unwrap().remove(key);
            }
        }
        for (mut old, mut new) in report(&solvers, &timings, 0.0, 30.0, 1, SURE).into_iter().zip(reports) {
            old.as_object_mut().unwrap().remove("diagnostics");
            new.as_object_mut().unwrap().remove("diagnostics");
            assert_eq!(old, new);
        }
    }

    #[test]
    fn only_the_pairs_in_the_bracket_are_compared() {
        let solvers = ["old".to_string(), "new".to_string()];
        let state = |seconds: f64| if seconds < 300.0 { "solved" } else { "unsolved" };
        let pair = |family: &str, old: f64, new: f64| json!({"family": family, "seconds": [old, new], "states": [state(old), state(new)]});
        let of = |line: &Value, key: &str| line[key].clone();
        // Two short pairs on which the new solver is ten times slower, and two long ones on which it takes half the time.
        let timings = [
            pair("corpus:a", 1.0, 10.0),
            pair("corpus:b", 2.0, 20.0),
            pair("corpus:c", 100.0, 50.0),
            pair("corpus:d", 60.0, 30.0),
        ];
        let all = &report(&solvers, &timings, 0.0, 0.0, 1, SURE)[0];
        assert_eq!((of(all, "pairs"), of(all, "outside"), of(all, "verdict")), (json!(4), json!(0), json!("not shown")));
        assert!((all["ratio"].as_f64().unwrap() - 5.0_f64.sqrt()).abs() < 1e-3);
        let long = &report(&solvers, &timings, 0.0, 30.0, 1, SURE)[0];
        assert_eq!((of(long, "pairs"), of(long, "outside"), of(long, "instances")), (json!(2), json!(2), json!(2)));
        assert_eq!((of(long, "ratio"), of(long, "verdict"), of(long, "at_least")), (json!(0.5), json!("not shown"), json!(30.0)));
        assert_eq!((&long["seconds"]["baseline"], &long["solved"]["candidate"]), (&json!(160.0), &json!(2)));
        // Either side can put a pair in the bracket: 20 and 40 seconds count whichever solver took the 40.
        let either = [pair("corpus:a", 20.0, 40.0), pair("corpus:b", 40.0, 20.0), pair("corpus:c", 20.0, 29.0)];
        let even = &report(&solvers, &either, 0.0, 30.0, 1, SURE)[0];
        assert_eq!((of(even, "pairs"), of(even, "outside"), of(even, "ratio")), (json!(2), json!(1), json!(1.0)));
        // A pair that neither concluded on is left out, with or without a bracket; one that only one did is not.
        let limits = [pair("corpus:a", 300.0, 300.0), pair("corpus:b", 300.0, 100.0), pair("corpus:c", 75.0, 300.0)];
        for at_least in [0.0, 30.0] {
            let line = &report(&solvers, &limits, 0.0, at_least, 1, SURE)[0];
            assert_eq!((of(line, "pairs"), of(line, "outside")), (json!(2), json!(1)));
            assert_eq!((of(line, "ratio"), &line["unsolved"]), (json!(1.1547), &json!({"baseline": 1, "candidate": 1})));
        }
        // An answer that failed outside the bracket is still counted as one.
        let mut wrong = pair("corpus:e", 1.0, 2.0);
        wrong["states"] = json!(["solved", "failed"]);
        let failed = &report(&solvers, &[timings[2].clone(), wrong], 0.0, 30.0, 1, SURE)[0];
        assert_eq!((of(failed, "pairs"), of(failed, "outside")), (json!(1), json!(1)));
        assert_eq!(failed["failed"], json!({"baseline": 0, "candidate": 1}));
        // Nothing in the bracket, nothing compared; nothing that either concluded on is no report.
        let none = &report(&solvers, &timings, 0.0, 1000.0, 1, SURE)[0];
        assert_eq!((of(none, "pairs"), of(none, "outside"), of(none, "instances")), (json!(0), json!(4), json!(0)));
        assert_eq!(
            (of(none, "ratio"), of(none, "verdict"), of(none, "leaning")),
            (Value::Null, json!("not shown"), json!("not shown"))
        );
        assert!(report(&solvers, &limits[..1], 0.0, 0.0, 1, SURE).is_empty());
    }

    #[test]
    fn a_verdict_needs_eight_pairs_of_five_files() {
        let solvers = ["old".to_string(), "new".to_string()];
        // `pairs` neighbours of `files` files, on each of which the new solver takes `factor` times as long.
        let read = |pairs: usize, files: usize, factor: f64| {
            let pair = |index: usize| json!({"family": format!("corpus:{}", index % files), "seconds": [100.0, 100.0 * factor], "states": ["solved", "solved"]});
            let timings: Vec<Value> = (0..pairs).map(pair).collect();
            report(&solvers, &timings, 0.0, 20.0, 1, SURE).remove(0)
        };
        let part = |comparison: Value, must_show: bool| Part {
            battery: "b".into(),
            clean: true,
            comparisons: vec![comparison],
            must_show,
            rounds: 1,
        };
        for (factor, verdict) in [(1.0832, "slower"), (0.5, "faster")] {
            assert_eq!(read(8, 5, factor)["verdict"], verdict);
            // One pair, one pair less than enough, and enough pairs of one file less.
            for (pairs, files) in [(1, 1), (7, 7), (7, 5), (8, 4), (40, 4)] {
                let line = read(pairs, files, factor);
                assert_eq!((&line["verdict"], &line["pairs"]), (&json!("not shown"), &json!(pairs)));
                assert_eq!((&line["instances"], &line["fewest"]), (&json!(files), &json!({"pairs": 8, "instances": 5})));
                assert!(part(line.clone(), false).passed() && !part(line, true).passed());
            }
        }
        assert!(!part(read(8, 5, 1.0832), false).passed() && part(read(8, 5, 0.5), true).passed());
        // The sequential mode still asks again where the few pairs lean to what would fail or hold.
        assert!(part(read(1, 1, 1.0832), false).open() && part(read(1, 1, 0.5), true).open());
    }

    fn logs(baseline: &[f64], candidate: &[f64], shift: f64) -> Vec<f64> {
        baseline.iter().zip(candidate).map(|(base, new)| log_ratio(*base, *new, shift)).collect()
    }

    #[test]
    fn equal_times_show_no_difference_and_a_constant_factor_shows_exactly_itself() {
        let base = [0.5, 2.0, 0.125, 8.0];
        let same = compare(&logs(&base, &base, 0.01), 1).unwrap();
        assert_eq!((same.ratio, same.low, same.high, same.shows(SURE)), (1.0, 1.0, 1.0, "no difference shown"));
        // Twice the time on every case: every resample has the same mean, so the interval is a point.
        let double: Vec<f64> = base.iter().map(|seconds| 2.0 * seconds).collect();
        let slower = compare(&logs(&base, &double, 0.0), 1).unwrap();
        assert!((slower.ratio - 2.0).abs() < 1e-12 && (slower.low - 2.0).abs() < 1e-12 && (slower.high - 2.0).abs() < 1e-12);
        assert_eq!((slower.shows(SURE), slower.instances), ("slower", 4));
        let faster = compare(&logs(&double, &base, 0.0), 1).unwrap();
        assert!((faster.ratio - 0.5).abs() < 1e-12);
        assert_eq!(faster.shows(SURE), "faster");
        assert_eq!(compare(&[], 1), None);
    }

    #[test]
    fn a_difference_that_depends_on_which_cases_were_drawn_is_not_a_verdict() {
        // Twice as slow on one case, twice as fast on the other: the mean ratio is 1,
        // and a resample that draws one case twice sees 2 or 1/2.
        let mixed = compare(&logs(&[1.0, 1.0], &[2.0, 0.5], 0.0), 7).unwrap();
        assert!((mixed.ratio - 1.0).abs() < 1e-12);
        assert!((mixed.low - 0.5).abs() < 1e-12 && (mixed.high - 2.0).abs() < 1e-12);
        assert_eq!(mixed.shows(SURE), "no difference shown");
    }

    #[test]
    fn a_difference_under_one_percent_is_not_called_one() {
        let verdict = |factor: f64| {
            let base = [0.5, 2.0, 0.125, 8.0];
            let other: Vec<f64> = base.iter().map(|seconds| factor * seconds).collect();
            compare(&logs(&base, &other, 0.0), 1).unwrap().shows(SURE)
        };
        assert_eq!(verdict(1.005), "no difference shown");
        assert_eq!(verdict(0.995), "no difference shown");
        assert_eq!(verdict(1.02), "slower");
        assert_eq!(verdict(0.98), "faster");
    }

    #[test]
    fn the_shift_silences_differences_far_below_it() {
        // 1 ms against 2 ms is a factor of two, but with a shift of one second it is one part in a thousand.
        assert!((log_ratio(0.001, 0.002, 1.0).exp() - 1.002 / 1.001).abs() < 1e-12);
        assert!((log_ratio(0.001, 0.002, 0.0).exp() - 2.0).abs() < 1e-12);
    }

    #[test]
    fn a_corpus_file_drawn_many_times_counts_once() {
        // One file four times slower on each of three draws, one generated case four times faster.
        let (slow, fast) = (4f64.ln(), 0.25f64.ln());
        let cases = [("corpus:a", slow), ("knapsack", fast), ("corpus:a", slow), ("corpus:a", slow)];
        let mut instances = per_instance(&cases);
        instances.sort_by(f64::total_cmp);
        assert_eq!(instances, [fast, slow]);
        assert!((compare(&instances, 1).unwrap().ratio - 1.0).abs() < 1e-12);
        // Generated cases of one family are instances of their own.
        assert_eq!(per_instance(&[("knapsack", slow), ("knapsack", fast)]).len(), 2);
    }

    #[test]
    fn the_tracking_reading_of_an_unsolved_pair_never_changes_a_verdict() {
        let mut battery: Battery = toml::from_str("solvers = [\"a\", \"b\"]\ntime_limit = 10.0").unwrap();
        battery.track = true;
        let run = |seconds: f64, concluded: bool, integral: f64, gap: f64, trace: &[(f64, f64)]| Timed {
            seconds: Some(seconds),
            concluded,
            integral: Some(integral),
            gap: Some(gap),
            gap_trace: Some(trace.to_vec()),
            ..Timed::default()
        };
        let case = |text: u64, runs: Vec<Timed>| Measured {
            family: format!("corpus:{text}"),
            text,
            cols: 1,
            rows: 1,
            runs,
            unblamed: Vec::new(),
            skipped: Vec::new(),
        };
        // Nine solved pairs where the candidate is no faster, and one that neither solved,
        // where the candidate's integral is a quarter or four times the baseline's.
        let timings = |integral: f64| {
            let mut cases: Vec<Measured> = (0..9)
                .map(|text| {
                    case(
                        text,
                        vec![run(4.0, true, 1.0, 0.0, &[]), run(if text % 2 == 0 { 4.1 } else { 3.9 }, true, 1.0, 0.0, &[])],
                    )
                })
                .collect();
            let base = run(10.0, false, 8.0, 0.02, &[(1.0, 0.5), (7.0, 0.02)]);
            cases.push(case(10, vec![base, run(10.0, false, 8.0 * integral, 0.01, &[(0.5, 0.3), (3.5, 0.015), (6.0, 0.01)])]));
            cases.iter().map(|case| line(&battery, case)).collect::<Vec<Value>>()
        };
        let solvers = ["a".to_string(), "b".to_string()];
        let (better, worse) = (timings(0.25), timings(4.0));
        assert_eq!(better[9]["tracking"], json!({"integral_ratio": [0.25], "reach_seconds": [3.5], "baseline_gap": 0.02}));
        assert_eq!(worse[9]["tracking"]["integral_ratio"], json!([4.0]));
        assert!(better[..9].iter().all(|timing| timing.get("tracking").is_none()));
        // The comparison, its verdict, leaning and interval are the same whichever it is.
        assert_eq!(report(&solvers, &better, 0.001, 0.0, 7, SURE), report(&solvers, &worse, 0.001, 0.0, 7, SURE));
        assert_eq!(report(&solvers, &better, 0.001, 0.0, 7, SURE)[0]["verdict"], "no difference shown");
        assert_eq!(unsolved(&better), json!([{"pairs": 1, "integral_ratio": 0.25, "reached": 1, "never": 0}]));
        // A candidate whose gap stays above the baseline's final gap never reaches it.
        let mut never = timings(1.0);
        never[9]["tracking"]["reach_seconds"] = json!(["never"]);
        assert_eq!(unsolved(&never)[0]["never"], 1);
    }

    #[test]
    fn a_coin_is_as_unlikely_as_the_binomial_says() {
        // 10 of 10 is 2^-10; 9 or more of 10 is 11 of 1024; half or more of an even count is over a half.
        assert!((coin(10, 0) - 1.0 / 1024.0).abs() < 1e-12);
        assert!((coin(9, 1) - 11.0 / 1024.0).abs() < 1e-12);
        assert!((coin(2, 2) - 11.0 / 16.0).abs() < 1e-12);
        assert_eq!(coin(0, 0), 1.0);
        assert!((coin(3000, 3000) - 0.5).abs() < 0.01 && coin(3300, 2700) < 1e-13);
    }

    #[test]
    fn a_solver_that_uses_up_the_tolerances_is_called_looser_and_one_on_another_path_is_not() {
        let done = |value: f64, open: f64, missed: f64| Finish { value, open, missed };
        let of = |pairs: &[(Finish, Finish)]| {
            let mut all = Finishes::default();
            pairs.iter().for_each(|(baseline, other)| all.count(*baseline, *other));
            all
        };
        let (tight, early) = (done(1000.0, 0.0, 0.0), done(1000.008, 0.009, 1e-16));
        // Within what HiGHS itself leaves, nothing is looser.
        assert_eq!(of(&[(tight, done(1000.000002, 0.000002, 1e-10))]), Finishes { pairs: 1, ..Finishes::default() });
        // Stopping early leaves the gap open and can leave the point worse.
        assert_eq!(of(&[(tight, early)]), Finishes { pairs: 1, worse: [0, 1], open: [0, 1], missed: [0, 0] });
        // A value that only the tolerances give makes nobody else's point worse.
        assert_eq!(of(&[(tight, done(990.0, 0.0, 9e-7))]), Finishes { pairs: 1, missed: [0, 1], ..Finishes::default() });
        // Both loose is a pair that says nothing.
        assert_eq!(of(&[(early, early)]), Finishes { pairs: 1, ..Finishes::default() });
        assert_eq!(of(&[(tight, early); 11]).json()["looser"], json!([]));
        assert_eq!(of(&[(tight, early); 12]).json()["looser"], json!(["worse", "open"]));
        // The other way round it is the baseline that is looser, which is nothing against the candidate.
        assert_eq!(of(&[(early, tight); 50]).json()["looser"], json!([]));
        let mixed: Vec<_> = (0..60).map(|index| if index % 2 == 0 { (tight, early) } else { (early, tight) }).collect();
        assert_eq!(of(&mixed).json()["looser"], json!([]));
        // Many pairs of one instance are one witness, for the side that was looser on more of them.
        let mut votes = Finishes::default();
        votes.vote(&of(&[(tight, early), (tight, early), (early, tight)]));
        votes.vote(&of(&[(tight, early), (early, tight)]));
        assert_eq!(votes, Finishes { pairs: 5, worse: [0, 1], open: [0, 1], missed: [0, 0] });
        // Counts of several jobs add up.
        let (half, mut sum) = (of(&[(tight, early); 6]), Finishes::default());
        sum.add(&half.json());
        sum.add(&half.json());
        assert_eq!(sum, of(&[(tight, early); 12]));
        assert_eq!(Finish::read(&early.json()), Some(early));
        let boundless = done(1.0, f64::INFINITY, 0.0);
        assert_eq!(Finish::read(&boundless.json()), Some(boundless));
        assert_eq!(Finish::read(&Value::Null), None);
    }

    #[test]
    fn a_wrong_answer_costs_ten_limits_and_giving_up_costs_one() {
        let battery: Battery =
            toml::from_str("solvers = [\"a\"]\ntime_limit = 4.0\n[policy]\n\"incomplete.*\" = \"record\"").unwrap();
        let run =
            |seconds, concluded, kinds: &[&'static str]| Timed { seconds, concluded, kinds: kinds.to_vec(), ..Timed::default() };
        assert_eq!(score(&battery, &run(Some(0.25), true, &[])), (0.25, "solved"));
        // A recorded kind does not disqualify; a failing one does, however fast the answer came.
        assert_eq!(score(&battery, &run(Some(0.25), false, &["incomplete.no-answer"])), (4.0, "unsolved"));
        assert_eq!(score(&battery, &run(Some(0.25), true, &["wrong.objective"])), (40.0, "failed"));
        assert_eq!(score(&battery, &run(None, true, &["crash.signal"])), (40.0, "failed"));
        assert_eq!(score(&battery, &run(None, true, &[])), (4.0, "unsolved"));
    }
}
