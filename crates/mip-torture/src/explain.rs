//! Exploratory only. Never call a model from a solver or a qualification run.
use crate::{bench, USAGE};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

const EFFECTS: [&str; 8] = [
    "same_work",
    "cheaper_lp",
    "fewer_nodes",
    "fewer_iterations",
    "less_separation",
    "earlier_incumbent",
    "same_reductions",
    "busier_workers",
];
const COUNTERS: [&str; 5] = ["nodes", "lp_iterations", "ipm_iterations", "crossover_iterations", "answer"];
type Rows = BTreeMap<String, Value>;

#[derive(Default, Serialize)]
struct Measure {
    compared: usize,
    changed: usize,
    delta: Option<i128>,
    control_changed: Option<usize>,
    control_delta: Option<i128>,
    control_abs_delta: Option<i128>,
}

// A ledger entry is a published observation, never a reconstructed set of pairs.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Ledger {
    source: String,
    time_ratio: Option<f64>,
    nodes_ratio: Option<f64>,
    path_changed: Option<bool>,
}

#[derive(Default, Serialize)]
struct Evidence {
    ledger: Option<Ledger>,
    solved: usize,
    excluded: usize,
    failed: bool,
    time_ratio: Option<f64>,
    control_time_ratio: Option<f64>,
    counters: BTreeMap<&'static str, Measure>,
}

fn read(path: &str) -> Result<Rows, String> {
    let mut rows = Rows::new();
    let file = File::open(path).map_err(|e| format!("{path}: {e}"))?;
    for line in BufReader::new(file).lines() {
        let row: Value = serde_json::from_str(&line.map_err(|e| e.to_string())?).map_err(|e| format!("{path}: {e}"))?;
        match row["event"].as_str() {
            Some("timing") => {
                let id = row["instance"].as_str().ok_or("missing instance")?.to_owned();
                for key in ["states", "seconds"].into_iter().chain(COUNTERS) {
                    if (key == "states" || key == "seconds" || !row[key].is_null())
                        && row[key].as_array().map(Vec::len) != Some(2)
                    {
                        return Err(format!("{id}: expected baseline and candidate for {key}"));
                    }
                }
                for i in 0..2 {
                    if !matches!(row["states"][i].as_str(), Some("solved" | "unsolved" | "failed"))
                        || !row["seconds"][i].as_f64().is_some_and(|s| s >= 0.)
                    {
                        return Err(format!("{id}: invalid state or time"));
                    }
                }
                if rows.insert(id, row).is_some() {
                    return Err("duplicate instance".into());
                }
            }
            Some("bench") if row["ok"] != true || row["cases"] != rows.len() => return Err("failed or incomplete bench".into()),
            _ => (),
        }
    }
    if rows.is_empty() {
        return Err(format!("{path}: no timing rows"));
    }
    Ok(rows)
}

fn measure(rows: &Rows, control: Option<&Rows>) -> Result<Evidence, String> {
    if control.is_some_and(|c| !c.keys().eq(rows.keys())) {
        return Err("control instances differ".into());
    }
    let mut e = Evidence::default();
    let mut logs = 0.;
    let mut noise = 0.;
    for (id, row) in rows {
        let other = control.map(|c| &c[id]);
        let mut exclude = false;
        for pair in std::iter::once(row).chain(other) {
            e.failed |= pair["states"].as_array().unwrap().iter().any(|s| s == "failed");
            exclude |= pair["states"] != json!(["solved", "solved"]) || pair["skipped"].as_array().is_some_and(|s| !s.is_empty());
        }
        if exclude {
            e.excluded += 1;
            continue;
        }
        e.solved += 1;
        let log = |r: &Value| bench::log_ratio(r["seconds"][0].as_f64().unwrap(), r["seconds"][1].as_f64().unwrap(), 0.001);
        logs += log(row);
        if let Some(c) = other {
            noise += log(c);
        }
        for key in COUNTERS {
            let m = e.counters.entry(key).or_default();
            let base = &row[key][0];
            let new = &row[key][1];
            if base.is_null() || new.is_null() || other.is_some_and(|c| c[key][0].is_null() || c[key][1].is_null()) {
                continue;
            }
            if other.is_some_and(|c| c[key][0] != *base) {
                return Err(format!("{id}: control baseline differs for {key}"));
            }
            m.compared += 1;
            m.changed += usize::from(base != new);
            let count = |v: &Value| v.as_u64().map(i128::from).ok_or_else(|| format!("{id}: invalid {key}"));
            if key != "answer" {
                *m.delta.get_or_insert(0) += count(new)? - count(base)?;
            }
            if let Some(c) = other {
                *m.control_changed.get_or_insert(0) += usize::from(base != &c[key][1]);
                if key != "answer" {
                    let delta = count(&c[key][1])? - count(base)?;
                    *m.control_delta.get_or_insert(0) += delta;
                    *m.control_abs_delta.get_or_insert(0) += delta.abs();
                }
            }
        }
    }
    if e.solved > 0 {
        e.time_ratio = Some((logs / e.solved as f64).exp());
        e.control_time_ratio = control.map(|_| (noise / e.solved as f64).exp());
    }
    Ok(e)
}

fn triage(e: &Evidence, effects: &[&str]) -> Vec<String> {
    let mut notes = Vec::new();
    let has = |name| effects.contains(&name);
    let ledger = e.ledger.as_ref();
    let nodes = ledger.and_then(|l| l.nodes_ratio);
    let path = ledger.and_then(|l| l.path_changed);
    let changed = |key: &str| e.counters.get(key).is_some_and(|m| m.changed > 0);
    let moved = path == Some(true) || nodes.is_some_and(|r| r != 1.) || COUNTERS[..4].iter().any(|k| changed(k));
    if e.failed {
        notes.push("Failed solve: investigate correctness first.");
    }
    if changed("answer") {
        notes.push("Answer fingerprints differ: inspect witnesses and bounds before interpreting speed.");
    }
    if effects.is_empty() {
        notes.push("No confirmed predictions. Specify --effects to check a mechanism.");
    }
    if has("same_work") && (has("fewer_nodes") || has("fewer_iterations")) {
        notes.push("Conflicting predictions: review the mapping.");
    }
    if has("same_work") || has("cheaper_lp") || has("busier_workers") {
        if moved {
            notes
                .push("Search work changed: isolate path effects before attributing time savings to cheaper work or scheduling.");
        } else if path.is_none() {
            notes.push("Search identity unknown: matching counts alone cannot establish it.");
        }
    }
    if has("less_separation")
        && (nodes.is_some_and(|r| r > 1.) || e.counters.get("nodes").and_then(|m| m.delta).is_some_and(|d| d > 0))
    {
        notes.push("Tree grew: check whether extra nodes offset separation savings.");
    }
    let fewer_nodes = nodes.is_some_and(|n| n < 1.) || e.counters.get("nodes").and_then(|m| m.delta).is_some_and(|d| d < 0);
    if has("fewer_nodes") && fewer_nodes && e.time_ratio.or_else(|| ledger.and_then(|l| l.time_ratio)).is_some_and(|r| r > 1.) {
        notes.push("Fewer nodes but slower: profile idle time and cost per node.");
    }
    for (effect, missing) in [
        ("cheaper_lp", "Missing node LP timings."),
        ("less_separation", "Missing separator calls and time."),
        ("earlier_incumbent", "Missing incumbent trajectory."),
        ("same_reductions", "Missing reduced-model fingerprint."),
        ("busier_workers", "Missing worker utilization."),
    ] {
        if has(effect) {
            notes.push(missing);
        }
    }
    let mut notes: Vec<_> = notes.into_iter().map(String::from).collect();
    for (effect, key, name, ratio) in
        [("fewer_nodes", "nodes", "Nodes", nodes), ("fewer_iterations", "lp_iterations", "Iterations", None)]
    {
        if !has(effect) {
            continue;
        }
        let m = e.counters.get(key);
        let delta = m.and_then(|m| m.delta);
        let finding = match delta.map(|d| d < 0).or_else(|| ratio.map(|r| r < 1.)) {
            None => "change unknown.",
            Some(false) => "did not decrease.",
            Some(true) => match delta.zip(m.and_then(|m| m.control_abs_delta)) {
                None => "decreased; seed variation unknown.",
                Some((d, c)) if -d <= c => "decreased within observed control swing.",
                _ => "decreased beyond this control swing; repeat with fresh seeds.",
            },
        };
        notes.push(format!("{name} {finding}"));
    }
    notes
}

fn live(hypothesis: &str) -> Result<BTreeMap<String, f64>, String> {
    let mut child = Command::new("python3")
        .args(["-c", include_str!("../../../experiments/explain/map_effects.py")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    child.stdin.take().unwrap().write_all(hypothesis.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("mapping failed; retry offline with --effects".into());
    }
    serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
}

pub fn run(args: &[String]) -> Result<bool, String> {
    let [path, hypothesis, options @ ..] = args else {
        return Err(USAGE.into());
    };
    let (control, rest) = match options {
        [flag, file, tail @ ..] if flag == "--control" => (Some(read(file)?), tail),
        _ => (None, options),
    };
    if hypothesis.trim().is_empty() {
        return Err("empty hypothesis".into());
    }
    let evidence = if path == "-" && control.is_none() {
        let ledger: Ledger = serde_json::from_reader(std::io::stdin()).map_err(|e| e.to_string())?;
        if ledger.time_ratio.is_some_and(|r| r <= 0.) || ledger.nodes_ratio.is_some_and(|r| r < 0.) {
            return Err("invalid ledger ratio".into());
        }
        Evidence { ledger: Some(ledger), ..Evidence::default() }
    } else {
        measure(&read(path)?, control.as_ref())?
    };
    let mut probabilities = None;
    let effects: Vec<&str> = match rest {
        [] => vec![],
        [flag] if flag == "--live" => {
            let scores = probabilities.insert(live(hypothesis)?);
            EFFECTS.into_iter().filter(|k| scores[*k] > 0.7).collect()
        }
        [flag, names] if flag == "--effects" => names.split(',').collect(),
        _ => return Err(USAGE.into()),
    };
    if effects.iter().any(|k| !EFFECTS.contains(k)) {
        return Err(format!("expected effects from {EFFECTS:?}"));
    }
    let notes = triage(&evidence, &effects);
    let uncertain: Vec<_> = probabilities.iter().flatten().filter(|(_, p)| (0.3..=0.7).contains(*p)).map(|(k, _)| k).collect();
    let data = evidence.ledger.as_ref().map_or_else(|| json!(evidence), |l| json!({"ledger": l}));
    let report = json!({"exploratory":true, "hypothesis":hypothesis, "effects":effects, "probabilities":probabilities,
                        "uncertain":uncertain, "evidence":data, "notes":notes});
    println!("{report}");
    Ok(!evidence.failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(nodes: Value) -> Value {
        json!({"states":["solved","solved"], "seconds":[1.999,0.999], "nodes":nodes})
    }

    #[test]
    fn only_common_solves_count_and_opposite_seed_swings_do_not_cancel() {
        let mut rows = Rows::from([
            ("a".into(), pair(json!([10, 7]))),
            ("b".into(), pair(json!([10, 9]))),
            ("c".into(), pair(json!([100, 1]))),
            ("d".into(), pair(json!([100, 0]))),
        ]);
        let mut control = rows.clone();
        control.get_mut("a").unwrap()["nodes"] = json!([10, 12]);
        control.get_mut("b").unwrap()["nodes"] = json!([10, 8]);
        control.get_mut("c").unwrap()["states"] = json!(["solved", "unsolved"]);
        rows.get_mut("d").unwrap()["nodes"] = json!([100, null]);
        let e = measure(&rows, Some(&control)).unwrap();
        assert_eq!((e.solved, e.excluded), (3, 1));
        assert!((e.time_ratio.unwrap() - 0.5).abs() < 1e-12);
        let nodes = &e.counters["nodes"];
        assert_eq!((nodes.compared, nodes.changed, nodes.delta), (2, 2, Some(-4)));
        assert_eq!((nodes.control_delta, nodes.control_abs_delta), (Some(0), Some(4)));
        assert!(triage(&e, &["fewer_nodes"])[0].contains("within"));
        assert!(triage(&e, &["cheaper_lp"])[0].contains("Search work changed"));
        assert_eq!(e.counters["lp_iterations"].delta, None);
        control.get_mut("b").unwrap()["nodes"] = json!([11, 8]);
        assert!(measure(&rows, Some(&control)).is_err());
        control.remove("b");
        assert!(measure(&rows, Some(&control)).is_err());
    }

    #[test]
    fn matching_counts_do_not_confirm_the_path() {
        let rows = Rows::from([("a".into(), pair(json!([0, 0])))]);
        let e = measure(&rows, None).unwrap();
        assert!(triage(&e, &["same_work"])[0].contains("unknown"));
        assert!(triage(&e, &["fewer_nodes"])[0].contains("did not decrease"));
        assert!(triage(&e, &["fewer_iterations"])[0].contains("unknown"));
    }
}
