//! A first look at a change: ten minutes that stop a dead idea before it costs hours.
//!
//! Most changes to a solver save nothing, and `work` shows that after hours of long solves. This shows it
//! on quick files, each solved with and without the change, many at once. It says "stop" or "worth a
//! registered count", and never that a change is good: a count on seeds it has not used says that.
//!
//! - A pair is a file of `batteries/screen.toml` under other costs (`neighbour::numbered`), solved by both
//!   sides at one random seed, at one thread or, with `--threads 8`, at eight that share a processor. It
//!   is judged by counts, so a busy machine changes nothing but how many solves end in time.
//! - Where both sides take the same path, their instructions differ by what the change costs or saves
//!   and by nothing else. Where they don't, chance alone moves a pair by a quarter, so many are read
//!   together, and a file counts once however many pairs it has.
//! - A change is stopped when even the lucky end of what was measured is no gain of `WIN`. A real gain
//!   of that size is rarely stopped, then, and a change that does nothing passes now and then. How often
//!   each happens is in HARNESS.md.
//! - A build that counts how often a rule fires, or how much it could save at most, needs no luck: its
//!   counts (`mt_counts` in the shim) are read as shares, and with `--line NAME=SHARE` they decide.
//! - Which pairs a change gets follows from the change itself. Asked again, the answer is the same, and
//!   two versions of an idea are not tuned to the same pairs.

use crate::bench::{Finish, Finishes};
use crate::case::Case;
use crate::work::{passes, Bench, Experiment, Lab, Reading, Solve, DROPPED, SHIFT};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

/// The gain on another path that a change must rarely be stopped with.
const WIN: f64 = 0.95;
/// How far the truth may lie from the last reading of the instructions in the change's favour, in half-widths
/// of its 95% interval. That stops a real gain of `WIN` about once in twelve times.
const HOPE: f64 = 0.75;
/// What a change that takes the same path must bring the instructions down to.
const SAVED: f64 = 0.995;
/// What an LP iteration must surely cost less than, of what it did, for a change to pass by that alone.
const CHEAPER: f64 = 0.99;
/// From how many nonzeros after presolve a file is a large one.
const LARGE: u64 = 38_000;
/// The random seeds of the screen start here. A registered count takes others.
const SEEDS: u64 = 9000;
/// How far apart the seeds are at which a block solves one file more than once.
const TURN: u64 = 1000;
/// How many instances are solved again on both sides, to see that the counts repeat themselves.
pub const REPEATS: usize = 2;

/// `batteries/screen.toml`: the files, and which of their neighbours are quick.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Set {
    pub corpus: String,
    pub time_limit: f64,
    /// After so many seconds no further solve is started, and what is there is read.
    pub seconds: f64,
    /// Threads of every solve: one, unless a change to the parallel search asks for more.
    #[serde(default = "Set::one")]
    pub threads: String,
    /// How many times a round solves every file, for each number of threads it can have.
    pub blocks: BTreeMap<String, u64>,
    pub rounds: u64,
    pub file: BTreeMap<String, File>,
}

/// What a file is to the master of the day the set was chosen, as a median over its neighbours.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    /// Nonzeros after presolve, nodes, and seconds on one processor.
    pub nonzeros: u64,
    pub nodes: u64,
    pub seconds: f64,
    /// The numbers of its neighbours that are quick. Without any, the file itself is solved.
    #[serde(default)]
    pub near: Vec<u64>,
    /// How many pairs of it a block has: more of a file that is quick and that chance moves far.
    #[serde(default = "File::once")]
    pub times: u64,
}

impl File {
    fn once() -> u64 {
        1
    }
}

impl Set {
    fn one() -> String {
        "1".into()
    }

    pub fn check(&self) -> Result<(), String> {
        let blocks = self.blocks.get(&self.threads).copied().unwrap_or(0);
        let full = (1..TURN).contains(&(blocks * self.rounds)) && self.file.len() >= 3;
        full.then_some(())
            .ok_or_else(|| format!("a screen at {} threads needs blocks, rounds and three files or more", self.threads))
    }

    /// Whether every solve has one thread.
    fn alone(&self) -> bool {
        self.threads == "1"
    }

    /// The random seeds of a round, one for each block.
    pub fn seeds(&self, round: u64) -> Vec<u64> {
        let blocks = self.blocks[&self.threads];
        (0..blocks).map(|block| SEEDS + round * blocks + block).collect()
    }

    /// What a block solves of a file: its next neighbours, each at a seed of its own.
    fn solves(&self, name: &str, seed: u64) -> impl Iterator<Item = (String, u64)> + '_ {
        let (file, name) = (&self.file[name], name.to_string());
        (0..file.times).map(move |turn| {
            let next = (seed - SEEDS) * file.times + turn;
            let near = file.near.get(next as usize % file.near.len().max(1));
            (near.map_or(name.clone(), |number| format!("{name}~{number}")), seed + TURN * turn)
        })
    }

    /// The instances of a round.
    pub fn instances(&self, round: u64) -> BTreeSet<String> {
        let seeds = self.seeds(round);
        self.file
            .keys()
            .flat_map(|name| seeds.iter().flat_map(|seed| self.solves(name, *seed).map(|(instance, _)| instance)))
            .collect()
    }
}

/// One instance at one seed, solved without the change and with it.
struct Pair<'a> {
    file: &'a str,
    base: &'a Value,
    new: &'a Value,
}

impl Pair<'_> {
    fn sides(&self) -> [&Value; 2] {
        [self.base, self.new]
    }

    /// Whether the sides took different paths. Where both ran into the limit nobody knows.
    fn moved(&self) -> bool {
        !Bench::same(self.base, self.new) && self.sides().iter().any(|row| row["status"] != "limit")
    }

    /// The log of what the change costs over what the baseline costs. What a solve had cost when it was
    /// stopped is the least that it costs, and a pair with one such solve says no more than that.
    fn ratio(&self, cost: impl Fn(&Value) -> Option<f64>) -> Option<f64> {
        let log = (cost(self.new)? / cost(self.base)?).ln();
        match self.sides().map(|row| row["status"] == "limit") {
            [false, false] => Some(log),
            [true, false] => Some(log.min(0.0)),
            [false, true] => Some(log.max(0.0)),
            [true, true] => None,
        }
    }

    /// The LP iterations of a side, with those it dropped where both sides count them.
    fn iterations(&self, row: &Value) -> Option<f64> {
        let dropped = if self.sides().iter().all(|row| row[DROPPED].is_u64()) { row[DROPPED].as_f64()? } else { 0.0 };
        Some(row["lp_iterations"].as_f64()? + dropped + SHIFT)
    }

    /// The optimum, by either side.
    fn best(&self) -> Option<f64> {
        self.sides().into_iter().find(|row| row["status"] == "optimal")?["objective"].as_f64()
    }

    /// How much of the gap between the first LP and the optimum each side closed before it branched.
    /// For both the gap starts at the weaker of the two first bounds.
    fn closed(&self) -> Option<[f64; 2]> {
        let best = self.best()?;
        let gap = |row: &Value, key: &str| Some((best - row[key].as_f64()?).abs());
        let first = gap(self.base, "first_bound")?.max(gap(self.new, "first_bound")?);
        let closed = |row: &Value| Some((1.0 - gap(row, "root_bound")? / first).clamp(0.0, 1.0));
        (first > 1e-6 * best.abs().max(1.0)).then_some(())?;
        Some([closed(self.base)?, closed(self.new)?])
    }

    /// The primal integral of each side: its gap to the optimum as a mean over the LP iterations of the
    /// longer side. The gap is 1 before the first point, and 0 once a solve has ended.
    fn primal(&self) -> Option<[f64; 2]> {
        let best = self.best()?;
        let end = |row: &Value| row["lp_iterations"].as_f64();
        let whole = end(self.base)?.max(end(self.new)?).max(1.0);
        let mean = |row: &Value| {
            let (mut area, mut from, mut gap) = (0.0, 0.0, 1.0);
            for point in row["incumbents"].as_str().unwrap_or_default().split(',').filter(|point| !point.is_empty()) {
                let (at, value) = point.split_once(':')?;
                let (at, value): (f64, f64) = (at.parse().ok()?, value.parse().ok()?);
                area += gap * (at - from);
                from = at;
                gap = if value * best < 0.0 { 1.0 } else { (value - best).abs() / value.abs().max(best.abs()).max(1e-9) };
            }
            Some((area + gap * (end(row)? - from)) / whole)
        };
        Some([mean(self.base)?, mean(self.new)?])
    }
}

fn instructions(row: &Value) -> Option<f64> {
    row["instructions"].as_f64().filter(|count| *count > 0.0)
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// What the build of the change counted, as a share of its whole.
fn share(row: &Value, name: &str) -> Option<f64> {
    let [part, whole] = [0, 1].map(|index| row["counts"][name].get(index).and_then(Value::as_f64));
    Some(if whole? > 0.0 { part? / whole? } else { 0.0 })
}

/// The mean of a quantity over files, each of which counts by its own mean over pairs.
fn over_files(pairs: &[Pair], of: impl Fn(&Pair) -> Option<f64>) -> Option<Reading> {
    let mut files: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for pair in pairs {
        if let Some(value) = of(pair) {
            files.entry(pair.file).or_default().push(value);
        }
    }
    Reading::of(&files.values().map(|values| mean(values)).collect::<Vec<_>>())
}

/// What decides about a change: logs of its cost over that of the baseline, or a count of its own.
struct Look<'a> {
    pairs: usize,
    moved: usize,
    iterations: Option<Reading>,
    instructions: Option<Reading>,
    /// Instructions for each LP iteration, which chance moves far less than either count.
    each: Option<Reading>,
    /// The count that decides, the share it needs and the share it has.
    share: Option<(&'a str, f64, Option<Reading>)>,
}

impl<'a> Look<'a> {
    fn of(pairs: &[Pair], line: Option<(&'a str, f64)>) -> Look<'a> {
        Look {
            pairs: pairs.len(),
            moved: pairs.iter().filter(|pair| pair.moved()).count(),
            iterations: over_files(pairs, |pair| pair.ratio(|row| pair.iterations(row))),
            instructions: over_files(pairs, |pair| pair.ratio(instructions)),
            each: over_files(pairs, |pair| {
                let each = |row: &Value| Some(instructions(row)? / pair.iterations(row)?);
                Some((each(pair.new)? / each(pair.base)?).ln())
            }),
            share: line.map(|(name, least)| (name, least, over_files(pairs, |pair| share(pair.new, name)))),
        }
    }

    /// Whether the change is worth a count, and why. Before the last block it is, unless the whole interval
    /// leaves nothing to hope for. Instructions decide only when solves run `alone`, at one thread: with
    /// more, they count the waiting too, which is the clock's.
    fn verdict(&self, last: bool, alone: bool) -> Result<(bool, String), String> {
        let hope = if last { HOPE } else { 1.0 };
        if let Some((name, least, share)) = &self.share {
            let share =
                share.ok_or_else(|| format!("the change does not count {name}=<part>/<whole>: see mt_counts in the shim"))?;
            let why = format!("{name} is {}, and its line is {:.1}%", percent(&share), 100.0 * least);
            return Ok((share.log + hope * share.half >= *least, why));
        }
        if self.moved == 0 {
            // Then the instructions are all that can differ.
            let same = format!("all {} pairs take the same path", self.pairs);
            if !alone {
                return Err(format!("{same}, and no count shows whether they wait less: screen it at one thread, or time it"));
            }
            let cost = self.instructions.ok_or(format!("{same}, and this machine counts no instructions: ask one that does"))?;
            let worth = cost.log <= SAVED.ln() && cost.log + cost.half < 0.0;
            let hint = if worth {
                ""
            } else {
                ". If it never acts here, one for the parallel search needs --threads 8, and one for a structure needs files that hold it"
            };
            return Ok((worth, format!("{same}, for {} of the instructions{hint}", shown(&cost))));
        }
        // Instructions are all that a change costs. LP iterations leave some of it out and chance moves them
        // further, so at the end they must read a gain themselves, unless nothing else decides.
        let instructions = self.instructions.filter(|_| alone);
        let own = if last && instructions.is_some() { 0.0 } else { hope };
        let read = [("instructions", instructions, hope), ("LP iterations", self.iterations, own)];
        let read: Vec<(&str, Reading, f64)> =
            read.into_iter().filter_map(|(name, reading, hope)| Some((name, reading?, hope))).collect();
        let list = |of: &[(&str, Reading, f64)]| {
            of.iter().map(|(name, it, _)| format!("{name} {}", shown(it))).collect::<Vec<_>>().join(", ")
        };
        let (hopes, _): (Vec<_>, Vec<_>) =
            read.iter().partition(|(_, reading, hope)| reading.log - hope * reading.half <= WIN.ln());
        if !hopes.is_empty() {
            let sure = hopes.iter().any(|(_, reading, _)| reading.log + reading.half < 0.0);
            return Ok((true, format!("{}: {}", if sure { "it saves work" } else { "a gain of 5% is possible" }, list(&hopes))));
        }
        // More iterations that each cost less are no gain, so there must not be more, and all must cost less.
        let more = self.iterations.is_some_and(|reading| reading.log - reading.half > 0.0);
        let less = instructions.is_some_and(|reading| reading.log < 0.0) && !more;
        match self.each.filter(|each| each.log + each.half < CHEAPER.ln() && less) {
            Some(each) => Ok((true, format!("an LP iteration takes {} of the instructions", shown(&each)))),
            None => Ok((false, format!("a gain of 5% is unlikely: {}", list(&read)))),
        }
    }
}

/// A ratio with its 95% interval.
fn shown(reading: &Reading) -> String {
    let [low, high] = [-1.0, 1.0].map(|side| (reading.log + side * reading.half).exp());
    format!("{:.3} ({low:.3} to {high:.3})", reading.log.exp())
}

/// A share with its 95% interval.
fn percent(share: &Reading) -> String {
    let [mean, low, high] = [share.log, share.log - share.half, share.log + share.half].map(|share| 100.0 * share);
    format!("{mean:.2}% ({low:.2} to {high:.2})")
}

/// What is wrong with the answers of the change, if anything is. It is stopped for that before all else.
fn wrong(bench: &Bench, solves: &[Solve], pairs: &[Pair]) -> Option<String> {
    let failed = |row: &Value| -> BTreeSet<String> {
        row["kinds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|kind| !passes(kind))
            .map(String::from)
            .collect()
    };
    // A bug that the baseline has on the same text is no fault of the change.
    let faults = pairs.iter().flat_map(|pair| {
        failed(pair.new).difference(&failed(pair.base)).map(|kind| format!("{kind} on {}", pair.new["model"])).collect::<Vec<_>>()
    });
    let faults: BTreeSet<String> = faults.collect();
    if !faults.is_empty() {
        return Some(format!("wrong answers: {}", faults.into_iter().collect::<Vec<_>>().join(", ")));
    }
    let known: Vec<&Value> = pairs.iter().filter(|pair| !failed(pair.base).is_empty()).map(|pair| &pair.base["model"]).collect();
    let faults = bench.faults(solves);
    let disagree = faults["disagree"].as_array().into_iter().flatten().filter(|model| !known.contains(model));
    let disagree: Vec<&Value> = disagree.collect();
    if !disagree.is_empty() {
        return Some(format!("two answers disagree, so one is wrong: {}", json!(disagree)));
    }
    let less = looser(pairs);
    (!less.is_empty()).then(|| format!("it stops sooner inside the tolerances: {}", json!(less)))
}

/// What the change finishes less than the baseline does. A file is one witness, however many pairs it has.
fn looser(pairs: &[Pair]) -> Vec<Value> {
    let mut files: BTreeMap<&str, Finishes> = BTreeMap::new();
    for pair in pairs {
        if let [Some(base), Some(new)] = pair.sides().map(|row| Finish::read(&row["finish"])) {
            files.entry(pair.file).or_default().count(base, new);
        }
    }
    let mut all = Finishes::default();
    files.values().for_each(|file| all.vote(file));
    Finishes::looser(&all.json())
}

/// The readings of a round, for a script and for a reader.
struct Report {
    line: Value,
    table: Vec<String>,
}

impl Report {
    fn say(&mut self, key: &str, value: Value, text: String) {
        self.line[key] = value;
        self.table.push(format!("  {:18}{text}", key.replace('_', " ")));
    }

    fn ratio(&mut self, key: &str, reading: Option<Reading>) {
        if let Some(reading) = reading {
            self.say(key, reading.json(), shown(&reading));
        }
    }

    /// A share that each side has of something, and the difference in points.
    fn shares(&mut self, key: &str, pairs: &[Pair], of: impl Fn(&Pair) -> Option<[f64; 2]>) {
        let side = |side: usize| over_files(pairs, |pair| Some(100.0 * of(pair)?[side]));
        let more = over_files(pairs, |pair| of(pair).map(|[base, new]| 100.0 * (new - base)));
        if let (Some(base), Some(new), Some(more)) = (side(0), side(1), more) {
            let [base, new, points, low, high] = [base.log, new.log, more.log, more.log - more.half, more.log + more.half];
            let text = format!("{base:.1}% to {new:.1}%, {points:+.2} points ({low:.2} to {high:.2})");
            self.say(key, json!({"baseline": base, "candidate": new, "points": points, "low": low, "high": high}), text);
        }
    }
}

fn report(set: &Set, pairs: &[Pair]) -> Report {
    let look = Look::of(pairs, None);
    let mut report = Report { line: json!({"event": "screen"}), table: Vec::new() };
    let files = |of: &mut dyn Iterator<Item = &Pair>| of.map(|pair| pair.file).collect::<BTreeSet<_>>().len();
    let (all, moved) = (files(&mut pairs.iter()), files(&mut pairs.iter().filter(|pair| pair.moved())));
    let path = json!({"pairs": look.pairs, "moved": look.moved, "files": all, "files_moved": moved});
    report.say("path", path, format!("moved on {} of {} pairs, in {moved} of {all} files", look.moved, look.pairs));
    report.ratio("lp_iterations", look.iterations);
    report.ratio("instructions", look.instructions);
    report.ratio("per_iteration", look.each);
    report.ratio("nodes", over_files(pairs, |pair| pair.ratio(|row| Some(row["nodes"].as_f64()? + SHIFT))));
    report.shares("root_gap_closed", pairs, |pair| pair.closed());
    report.shares("primal_integral", pairs, |pair| pair.primal());
    let large: Vec<Pair> =
        pairs.iter().filter(|pair| set.file[pair.file].nonzeros >= LARGE).map(|pair| Pair { ..*pair }).collect();
    let on_large = Look::of(&large, None);
    report.ratio("large_files", on_large.instructions.or(on_large.iterations));
    let number = |of: &dyn Fn(&Value) -> bool| [0, 1].map(|side| pairs.iter().filter(|pair| of(pair.sides()[side])).count());
    let [base, new] = number(&|row| row["status"] == "limit");
    report.say("unfinished", json!({"baseline": base, "candidate": new}), format!("{base} and {new} solves"));
    let missed = |row: &Value| {
        row["kinds"].as_array().into_iter().flatten().any(|kind| kind.as_str().is_some_and(|kind| kind.starts_with("numerical.")))
    };
    let [base, new] = number(&missed);
    report.say("tolerances", json!({"baseline": base, "candidate": new}), format!("{base} and {new} answers need them"));
    let names: BTreeSet<&String> =
        pairs.iter().filter_map(|pair| pair.new["counts"].as_object()).flat_map(|counts| counts.keys()).collect();
    for name in names {
        let total: f64 = pairs.iter().filter_map(|pair| pair.new["counts"][name].as_f64()).sum();
        match over_files(pairs, |pair| share(pair.new, name)) {
            Some(share) => report.say(
                &format!("count_{name}"),
                json!([share.log, share.log - share.half, share.log + share.half]),
                percent(&share),
            ),
            None => report.say(&format!("count_{name}"), json!(total), total.to_string()),
        }
    }
    let blind = match (set.alone(), look.instructions) {
        (true, Some(_)) => "a change that acts only in the parallel search (--threads 8 does), or time saved in memory access",
        (true, None) => "a change that acts only in the parallel search (--threads 8 does), or costs beside LP iterations: this machine counts no instructions",
        (false, _) => "time saved by waiting less, which no count shows",
    };
    report.say("cannot_judge", json!(blind), blind.into());
    // Each file by itself, so that a reader can split the readings as the question asks.
    let by_file = set.file.iter().filter_map(|(name, file)| {
        let own: Vec<Pair> = pairs.iter().filter(|pair| pair.file == name).map(|pair| Pair { ..*pair }).collect();
        let look = Look::of(&own, None);
        let ratio = |reading: Option<Reading>| reading.map(|reading| (reading.log.exp() * 10_000.0).round() / 10_000.0);
        let line = json!({"nonzeros": file.nonzeros, "nodes": file.nodes, "pairs": look.pairs, "moved": look.moved,
                          "lp_iterations": ratio(look.iterations), "instructions": ratio(look.instructions)});
        (look.pairs > 0).then(|| (name.clone(), line))
    });
    report.line["by_file"] = by_file.collect();
    report
}

/// Solves the pairs of a round, a block at a time, and stops early when the answer is sure to be "stop".
/// Returns the line to print and whether the change is worth a count.
pub fn run(
    set: &Set,
    round: u64,
    line: Option<(&str, f64)>,
    experiment: &Experiment,
    cases: Vec<Case>,
    lab: &Lab,
) -> Result<(Value, bool), String> {
    let started = Instant::now();
    let mut bench = Bench::open(experiment, cases, lab, "screen")?;
    let sides = bench.sides();
    if sides[0] == sides[1] {
        return Err("both sides are the same worker with the same options: set MT_BASELINE, --options or --env".into());
    }
    bench.until = Some(started + Duration::from_secs_f64(set.seconds));
    // The long solves of a block go first, so that its end does not wait for one of them.
    let mut files: Vec<(&String, &File)> = set.file.iter().collect();
    files.sort_by(|(_, one), (_, other)| other.seconds.total_cmp(&one.seconds));
    let (mut solves, mut names) = (Vec::new(), Vec::new());
    let mut end = None;
    for seed in set.seeds(round) {
        let block = solves.len();
        for (name, _) in &files {
            for (instance, seed) in set.solves(name, seed) {
                let model = bench.index(&instance).ok_or_else(|| format!("screen: there is no model {instance}"))?;
                names.push(name.as_str());
                solves.extend([0, 1].map(|setting| Solve { model, setting, seed, again: false }));
            }
        }
        bench.run(solves[block..].to_vec())?;
        if block == 0 {
            let repeats = bench.repeats();
            bench.run(repeats.clone())?;
            if started.elapsed().as_secs_f64() >= set.seconds {
                return Err(format!(
                    "{} s are up in the first block: give it more --jobs, or run it again to go on",
                    set.seconds
                ));
            }
            if bench.steady(&repeats) < repeats.len() {
                return Err("a solve that was repeated did other work, so the counts mean nothing".into());
            }
        }
        let pairs = paired(&bench, &names, &solves);
        end = match (wrong(&bench, &solves, &pairs), Look::of(&pairs, line).verdict(false, set.alone())?) {
            (Some(why), _) | (None, (false, why)) => Some((false, why)),
            (None, (true, _)) => None,
        };
        if end.is_some() {
            break;
        }
    }
    let pairs = paired(&bench, &names, &solves);
    let (worth, why) = end.map_or_else(|| Look::of(&pairs, line).verdict(true, set.alone()), Ok)?;
    let verdict = if worth { "worth a registered count" } else { "stop" };
    let Report { line: mut out, table } = report(set, &pairs);
    let whole = set.seeds(round).len() as u64 * set.file.values().map(|file| file.times).sum::<u64>();
    eprintln!("screen: round {round}, threads {}, {} of {whole} pairs", set.threads, pairs.len());
    table.iter().for_each(|row| eprintln!("{row}"));
    eprintln!("{verdict}: {why}");
    for (key, value) in [
        ("verdict", json!(verdict)),
        ("why", json!(why)),
        ("round", json!(round)),
        ("seeds", json!(set.seeds(round))),
        ("seconds", json!(started.elapsed().as_secs())),
        ("sides", sides),
        ("rows", json!(lab.rows)),
    ] {
        out[key] = value;
    }
    Ok((out, worth))
}

/// The pairs that both sides solved.
fn paired<'a>(bench: &'a Bench, names: &[&'a str], solves: &[Solve]) -> Vec<Pair<'a>> {
    let row = |solve: &Solve| bench.row(solve.model, solve.setting, solve.seed);
    let pair = |(file, sides): (&&'a str, &[Solve])| Some(Pair { file, base: row(&sides[0])?, new: row(&sides[1])? });
    names.iter().zip(solves.chunks(2)).filter_map(pair).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pool::Sandbox;
    use mt_kernel::mps;

    /// A worker that says what its options ask for. On another path it needs a fifth more or less than
    /// 10000 LP iterations, by the seed and the number of the file, and as much either way over two seeds.
    /// With `loose` it leaves its gap open at the seeds from there on.
    const WORKER: &str = r#"while read verb id path options; do
        name=$(sed -n '1s/NAME *m//p' "$path")
        other=off percent=100 cost=1000 loose=99999 answer="status=optimal objective=1 dual_bound=1 x=1"
        for option in $options; do case $option in
            seed=*) seed=${option#*=};;
            other=on) other=on;;
            percent=*) percent=${option#*=};;
            cost=*) cost=${option#*=};;
            loose=*) loose=${option#*=};;
            none=*) answer="status=${option#*=}";;
        esac; done
        [ "$seed" -ge "$loose" ] && answer="status=optimal objective=1 dual_bound=0.999995 x=1"
        nodes=5 work=10000
        if [ $other = on ]; then nodes=6 work=$(((name + seed) % 2 ? 12000 : 8333)); fi
        work=$((work * percent / 100))
        echo "done $id $answer nodes=$nodes lp_iterations=$work instructions=$((work * cost)) count_fired=$cost/10000"
    done"#;

    /// Screens the change that has these options on twelve files of one column, each twice in a block.
    fn ask(options: &str, line: Option<(&str, f64)>) -> Result<(Value, bool), String> {
        let names: Vec<String> = (0..12).map(|index| format!("m{index}")).collect();
        let file = |name: &String| (name.clone(), json!({"nonzeros": 1, "nodes": 1, "seconds": 1, "times": 2}));
        let set = json!({"corpus": "x", "time_limit": 5, "seconds": 60, "blocks": {"1": 4}, "rounds": 2,
                         "file": names.iter().map(file).collect::<serde_json::Map<_, _>>()});
        let set: Set = serde_json::from_value(set).unwrap();
        let rows = std::env::temp_dir().join(format!("mip-torture-screen-{}-{options}", std::process::id()));
        let options: BTreeMap<&str, &str> = options.split(' ').filter_map(|option| option.split_once('=')).collect();
        let experiment = json!({"corpus": "x", "files": set.instances(1), "seeds": set.seeds(1), "time_limit": 5,
                                "repeats": REPEATS, "arm": {"change": {"options": options}}});
        let experiment: Experiment = serde_json::from_value(experiment).unwrap();
        let case = |name: &String| {
            let text = format!("NAME {name}\nROWS\n N c\n L r\nCOLUMNS\n x{name} c 1\n x{name} r 1\nRHS\n b r 1\nENDATA\n");
            Case::certify(&format!("corpus:{name}"), mps::parse(&text).unwrap(), Default::default()).unwrap()
        };
        let sandbox = Sandbox { enabled: false, read_only: vec![], memory_mb: 1024, sanitized: None };
        let solvers = serde_json::from_value(json!({"candidate": {"command": ["bash", "-c", WORKER]}})).unwrap();
        let lab = Lab { sandbox: &sandbox, solvers: &solvers, jobs: Some(4), processors: vec![], rows: &rows, reuse: vec![] };
        let cases = names.iter().map(case).collect();
        let read = run(&set, 1, line, &experiment, cases, &lab);
        let _ = std::fs::remove_file(&rows);
        read
    }

    fn look(options: &str, line: Option<(&str, f64)>) -> (Value, bool) {
        ask(options, line).unwrap()
    }

    #[test]
    fn a_change_is_stopped_once_no_gain_is_left_to_hope_for() {
        let pairs = |line: &Value| line["path"]["pairs"].as_u64().unwrap();
        // Another path that saves nothing: one block can't tell, and two can.
        let (line, worth) = look("other=on", None);
        assert_eq!((worth, pairs(&line), &line["path"]["moved"]), (false, 48, &json!(48)), "{line}");
        // One that saves a fifth is worth a count, and one that costs a third is stopped after a block.
        let (line, worth) = look("other=on percent=80", None);
        assert!(worth && line["why"].as_str().unwrap().contains("saves work"), "{line}");
        let (line, worth) = look("other=on percent=133", None);
        assert_eq!((worth, pairs(&line)), (false, 24), "{line}");
        // On the same path a percent of the instructions is a gain, and a thousandth is none.
        assert!(look("cost=990", None).1);
        let (line, worth) = look("cost=999", None);
        assert_eq!((worth, pairs(&line), &line["path"]["moved"]), (false, 24, &json!(0)), "{line}");
        // An LP iteration that costs a twentieth less shows through any path.
        let (line, worth) = look("other=on cost=950", None);
        assert!(worth && (line["per_iteration"]["ratio"].as_f64().unwrap() - 0.95).abs() < 1e-3, "{line}");
        // It does not when there are more of them, whether that costs less in all or not.
        for options in ["other=on percent=103 cost=950", "other=on percent=106 cost=960"] {
            let (line, worth) = look(options, None);
            assert_eq!((worth, pairs(&line)), (false, 48), "{line}");
        }
        // A count decides by itself: the rule fires on a tenth of its chances.
        assert!(look("cost=1000 other=on", Some(("fired", 0.05))).1);
        let (line, worth) = look("cost=1000 other=on", Some(("fired", 0.2)));
        assert_eq!((worth, pairs(&line)), (false, 24), "{line}");
        // One that the build does not make is no reason to read the others instead.
        assert!(ask("cost=1000 other=on", Some(("fried", 0.05))).unwrap_err().contains("does not count fried"));
    }

    #[test]
    fn a_change_that_answers_otherwise_is_stopped_however_much_it_saves() {
        for options in ["percent=50 none=infeasible", "percent=50 none=infeasible_or_unbounded"] {
            let (line, worth) = look(options, None);
            assert!(!worth && line["why"].as_str().unwrap().contains("two answers disagree"), "{line}");
            assert_eq!(line["path"]["pairs"], 24);
        }
        // Answers that stop sooner, at every seed or only where a block solves a file again: a file is one witness.
        for options in ["percent=50 loose=9000", "percent=50 loose=10000"] {
            let (line, worth) = look(options, None);
            let why = line["why"].as_str().unwrap();
            assert!(!worth && why.contains("stops sooner") && why.contains(r#""candidate_alone":12"#), "{line}");
        }
    }

    #[test]
    fn the_gaps_are_those_of_the_root_and_of_the_points_over_the_search() {
        let row = |first: f64, root: f64, iterations: u64, points: &str| {
            json!({"status": "optimal", "objective": 100, "first_bound": first, "root_bound": root,
                   "lp_iterations": iterations, "incumbents": points})
        };
        // The gap starts at 60, the weaker first bound: 40 wide, of which 20 and 30 were closed.
        let (base, new) = (row(60.0, 80.0, 200, "50:200,150:100"), row(70.0, 90.0, 100, "50:125"));
        let pair = Pair { file: "a", base: &base, new: &new };
        assert_eq!(pair.closed(), Some([0.5, 0.75]));
        // Of 200 iterations: 50 without a point, 100 at a gap of a half. And 50 without one, 50 at a fifth.
        let [one, other] = pair.primal().unwrap();
        assert!((one - 100.0 / 200.0).abs() < 1e-12 && (other - 60.0 / 200.0).abs() < 1e-12, "{one} {other}");
    }

    #[test]
    fn no_two_rounds_of_a_set_share_a_seed_and_a_file_goes_through_its_neighbours() {
        let file = |near: &[u64], times: u64| json!({"nonzeros": 1, "nodes": 1, "seconds": 1, "near": near, "times": times});
        let set = json!({"corpus": "x", "time_limit": 5, "seconds": 60, "blocks": {"1": 2}, "rounds": 2,
                         "file": {"a": file(&[3, 5, 8], 1), "b": file(&[], 2), "c": file(&[1, 2, 4, 7, 9], 2)}});
        let set: Set = serde_json::from_value(set).unwrap();
        set.check().unwrap();
        assert_eq!([set.seeds(0), set.seeds(1)], [vec![9000, 9001], vec![9002, 9003]]);
        assert_eq!(set.instances(0).into_iter().collect::<Vec<_>>(), ["a~3", "a~5", "b", "c~1", "c~2", "c~4", "c~7"]);
        assert_eq!(set.instances(1).into_iter().collect::<Vec<_>>(), ["a~3", "a~8", "b", "c~1", "c~2", "c~4", "c~9"]);
        // Twice in a block is twice at other seeds, so that no solve of a set is there two times.
        assert_eq!(set.solves("b", 9001).collect::<Vec<_>>(), [("b".to_string(), 9001), ("b".to_string(), 10001)]);
        let all = [0, 1].into_iter().flat_map(|round| set.seeds(round)).flat_map(|seed| ["a", "b", "c"].map(|name| (name, seed)));
        let all: Vec<_> = all.flat_map(|(name, seed)| set.solves(name, seed)).collect();
        assert_eq!((all.len(), all.iter().collect::<BTreeSet<_>>().len()), (20, 20));
    }
}
