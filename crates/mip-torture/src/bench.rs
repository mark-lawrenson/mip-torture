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
//!   fresh names and row and column order, one right after the other, in an order
//!   that alternates. Whatever disturbs the machine disturbs both.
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
//! - `speedup` is one verdict over the generated instances and the neighbours of
//!   the corpus: a candidate is faster only if both say so. What only one of them
//!   shows is fitted to it.
//! - The verdict is the interval, not the point: "faster" only if the whole 95%
//!   interval of the ratio is below 0.99. A difference under 1% is not called one:
//!   with thousands of instances the interval gets narrower than what the order of
//!   two processes in memory does to their times, and a verdict that is asked for
//!   after every change must not be won by asking often.

use crate::engine::{Battery, Measured};
use serde_json::{json, Value};
use std::collections::BTreeMap;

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
    json!({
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
    })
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

impl Comparison {
    pub fn verdict(&self) -> &'static str {
        match (self.high < 1.0 - MARGIN, self.low > 1.0 + MARGIN) {
            (true, _) => "faster",
            (_, true) => "slower",
            _ => "no difference shown",
        }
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

/// One mean log ratio per instance. Every draw of a corpus file is a neighbour of
/// the same instance; a generated case is an instance of its own.
pub fn per_instance(cases: &[(&str, f64)]) -> Vec<f64> {
    let mut groups: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for (index, (family, log)) in cases.iter().enumerate() {
        let key = if family.starts_with("corpus:") { family.to_string() } else { index.to_string() };
        groups.entry(key).or_default().push(*log);
    }
    groups.values().map(|logs| logs.iter().sum::<f64>() / logs.len() as f64).collect()
}

fn rounded(value: f64) -> Value {
    json!((value * 10_000.0).round() / 10_000.0)
}

/// The report: every solver after the first against the first, overall and per family.
pub fn report(solvers: &[String], timings: &[Value], shift: f64, seed: u64) -> Vec<Value> {
    let times = |timing: &Value, solver: usize| timing["seconds"][solver].as_f64().unwrap_or(f64::NAN);
    let mut out = Vec::new();
    for candidate in 1..solvers.len() {
        let compared = |cases: &[&Value]| {
            let logs: Vec<(&str, f64)> = cases
                .iter()
                .map(|timing| {
                    (timing["family"].as_str().unwrap_or_default(), log_ratio(times(timing, 0), times(timing, candidate), shift))
                })
                .collect();
            compare(&per_instance(&logs), seed)
        };
        let all: Vec<&Value> = timings.iter().collect();
        let Some(overall) = compared(&all) else {
            continue;
        };
        let mut families: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
        for timing in timings {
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
        out.push(json!({
            "event": "comparison",
            "baseline": solvers[0],
            "candidate": solvers[candidate],
            "pairs": timings.len(),
            "instances": overall.instances,
            "ratio": rounded(overall.ratio),
            "low": rounded(overall.low),
            "high": rounded(overall.high),
            "verdict": overall.verdict(),
            "shift": shift,
            "seconds": {"baseline": total(0), "candidate": total(candidate)},
            "solved": {"baseline": states(0, "solved"), "candidate": states(candidate, "solved")},
            "unsolved": {"baseline": states(0, "unsolved"), "candidate": states(candidate, "unsolved")},
            "failed": {"baseline": states(0, "failed"), "candidate": states(candidate, "failed")},
            // Cases one side won by more than a tenth.
            "wins": {"baseline": wins(0, candidate), "candidate": wins(candidate, 0)},
            "by_family": by_family,
        }));
    }
    out
}

/// One verdict over several benchmarks. `parts` holds, for each battery, its name,
/// whether every timed answer passed, and its comparisons. A speedup holds only if
/// every comparison of every battery says "faster". One that neighbours of the corpus
/// show and generated instances do not is fitted to the kinds of model the corpus
/// holds; the other way round, to what the generator draws.
pub fn speedup(parts: &[(String, bool, Vec<Value>)]) -> Value {
    let shows = |clean: bool, comparisons: &[Value]| {
        clean && !comparisons.is_empty() && comparisons.iter().all(|comparison| comparison["verdict"] == "faster")
    };
    let listed: Vec<Value> = parts
        .iter()
        .map(|(battery, clean, comparisons)| {
            let seen: Vec<Value> = comparisons
                .iter()
                .map(|comparison| {
                    let of = |key: &str| comparison[key].clone();
                    json!({"candidate": of("candidate"), "ratio": of("ratio"), "low": of("low"), "high": of("high"),
                           "verdict": of("verdict")})
                })
                .collect();
            json!({"battery": battery, "ok": clean, "shown": shows(*clean, comparisons), "comparisons": seen})
        })
        .collect();
    let held = !parts.is_empty() && parts.iter().all(|(_, clean, comparisons)| shows(*clean, comparisons));
    json!({"event": "speedup", "held": held, "parts": listed})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Timed;

    #[test]
    fn a_speedup_holds_only_if_every_benchmark_shows_it_and_no_answer_failed() {
        let part = |name: &str, clean: bool, verdicts: &[&str]| {
            (name.to_string(), clean, verdicts.iter().map(|verdict| json!({"verdict": verdict})).collect::<Vec<Value>>())
        };
        let held = |parts: &[(String, bool, Vec<Value>)]| speedup(parts)["held"].clone();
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
            json!({"battery": "random", "ok": true, "shown": true, "comparisons": [
            {"candidate": null, "ratio": null, "low": null, "high": null, "verdict": "faster"}]})
        );
        assert_eq!(line["parts"][1]["shown"], false);
    }

    fn logs(baseline: &[f64], candidate: &[f64], shift: f64) -> Vec<f64> {
        baseline.iter().zip(candidate).map(|(base, new)| log_ratio(*base, *new, shift)).collect()
    }

    #[test]
    fn equal_times_show_no_difference_and_a_constant_factor_shows_exactly_itself() {
        let base = [0.5, 2.0, 0.125, 8.0];
        let same = compare(&logs(&base, &base, 0.01), 1).unwrap();
        assert_eq!((same.ratio, same.low, same.high, same.verdict()), (1.0, 1.0, 1.0, "no difference shown"));
        // Twice the time on every case: every resample has the same mean, so the interval is a point.
        let double: Vec<f64> = base.iter().map(|seconds| 2.0 * seconds).collect();
        let slower = compare(&logs(&base, &double, 0.0), 1).unwrap();
        assert!((slower.ratio - 2.0).abs() < 1e-12 && (slower.low - 2.0).abs() < 1e-12 && (slower.high - 2.0).abs() < 1e-12);
        assert_eq!((slower.verdict(), slower.instances), ("slower", 4));
        let faster = compare(&logs(&double, &base, 0.0), 1).unwrap();
        assert!((faster.ratio - 0.5).abs() < 1e-12);
        assert_eq!(faster.verdict(), "faster");
        assert_eq!(compare(&[], 1), None);
    }

    #[test]
    fn a_difference_that_depends_on_which_cases_were_drawn_is_not_a_verdict() {
        // Twice as slow on one case, twice as fast on the other: the mean ratio is 1,
        // and a resample that draws one case twice sees 2 or 1/2.
        let mixed = compare(&logs(&[1.0, 1.0], &[2.0, 0.5], 0.0), 7).unwrap();
        assert!((mixed.ratio - 1.0).abs() < 1e-12);
        assert!((mixed.low - 0.5).abs() < 1e-12 && (mixed.high - 2.0).abs() < 1e-12);
        assert_eq!(mixed.verdict(), "no difference shown");
    }

    #[test]
    fn a_difference_under_one_percent_is_not_called_one() {
        let verdict = |factor: f64| {
            let base = [0.5, 2.0, 0.125, 8.0];
            let other: Vec<f64> = base.iter().map(|seconds| factor * seconds).collect();
            compare(&logs(&base, &other, 0.0), 1).unwrap().verdict()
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
    fn a_wrong_answer_costs_ten_limits_and_giving_up_costs_one() {
        let battery: Battery =
            toml::from_str("solvers = [\"a\"]\ntime_limit = 4.0\n[policy]\n\"incomplete.*\" = \"record\"").unwrap();
        let run = |seconds, concluded, kinds: &[&'static str]| Timed { seconds, concluded, kinds: kinds.to_vec() };
        assert_eq!(score(&battery, &run(Some(0.25), true, &[])), (0.25, "solved"));
        // A recorded kind does not disqualify; a failing one does, however fast the answer came.
        assert_eq!(score(&battery, &run(Some(0.25), false, &["incomplete.no-answer"])), (4.0, "unsolved"));
        assert_eq!(score(&battery, &run(Some(0.25), true, &["wrong.objective"])), (40.0, "failed"));
        assert_eq!(score(&battery, &run(None, true, &["crash.signal"])), (40.0, "failed"));
        assert_eq!(score(&battery, &run(None, true, &[])), (4.0, "unsolved"));
    }
}
