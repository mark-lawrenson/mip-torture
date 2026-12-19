//! Check one screen against the coordinator's plan. Never issue a speedup verdict.
use crate::{bench, parse, Battery, USAGE};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    baseline: String,
    candidate: String,
    benchmark: String,
    seeds: BTreeMap<String, u64>,
    sha256: BTreeMap<String, String>,
}

fn comparison(rows: &[Value], battery: &Battery, seed: u64) -> Result<Value, String> {
    let [timings @ .., claimed, end] = rows else { return Err("missing comparison".into()) };
    if end["event"] != "bench"
        || end["round"] != 1
        || end["cases"] != timings.len()
        || end["ok"] != true
        || end["processors_per_job"] != battery.processors
        || claimed["event"] != "comparison"
        || claimed["rounds"] != 1
        || claimed["shift"] != 0.001
        || claimed["at_least"] != battery.at_least
        || !(battery.solvers == ["baseline", "candidate"] || battery.solvers == ["baseline-t8", "candidate-t8"])
    {
        return Err("expected a clean single-round paired benchmark with default shift".into());
    }
    for t in timings {
        if t["event"] != "timing"
            || !t["family"].is_string()
            || !t["instance"].is_string()
            || !t["states"].as_array().is_some_and(|a| a.len() == 2 && a.iter().all(|s| s == "solved" || s == "unsolved"))
            || !t["seconds"].as_array().is_some_and(|a| a.len() == 2 && a.iter().all(|s| s.as_f64().is_some_and(|v| v >= 0.0)))
        {
            return Err("invalid or failed timing pair".into());
        }
    }
    let mut actual =
        bench::report(&battery.solvers, timings, 0.001, battery.at_least, seed).pop().ok_or("no comparable pairs")?;
    if end["corpus"]["sampled"] == true {
        actual["exploratory"] = json!(true);
        let fields = actual.as_object_mut().unwrap();
        fields.remove("verdict");
        fields.remove("leaning");
    }
    for key in [
        "baseline",
        "candidate",
        "pairs",
        "instances",
        "failed",
        "ratio",
        "low",
        "high",
        "verdict",
        "leaning",
        "exploratory",
        "diagnostics",
    ] {
        if claimed.get(key) != actual.get(key) {
            return Err(format!("{key} disagrees with timings"));
        }
    }
    Ok(json!({"pairs": actual["pairs"], "ratio": actual["ratio"], "low": actual["low"], "high": actual["high"],
        "battery_verdict": actual["verdict"], "sampled": actual["exploratory"] == true, "diagnostics": actual["diagnostics"]}))
}

fn check(plan: Plan, dir: &Path) -> Result<(Value, bool), String> {
    let read = |file: &str| -> Result<String, String> {
        let digest = plan.sha256.get(file).ok_or_else(|| format!("missing checksum for {file}"))?;
        let path = dir.join(file);
        if path.is_symlink() || !path.is_file() {
            return Err(format!("missing regular file {file}"));
        }
        let text = fs::read_to_string(path).map_err(|e| format!("{file}: {e}"))?;
        if &format!("{:x}", Sha256::digest(text.as_bytes())) != digest {
            return Err(format!("checksum mismatch: {file}"));
        }
        Ok(text)
    };
    let handoff: Value = serde_json::from_str(&read("handoff.json")?).map_err(|e| e.to_string())?;
    for (role, sha) in [("baseline", &plan.baseline), ("candidate", &plan.candidate)] {
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) || handoff[role] != *sha {
            return Err(format!("invalid or unexpected {role} SHA"));
        }
    }
    for field in ["claim", "observations", "candidate_worker", "baseline_worker"] {
        if !handoff[field].as_str().is_some_and(|v| !v.trim().is_empty()) {
            return Err(format!("missing {field}"));
        }
    }
    let name = &plan.benchmark;
    let mut required = vec!["light", "wide", name.as_str()];
    if handoff["threads"] == 8 {
        required.extend(["light-t8", "wide-t8"]);
    }
    for key in required {
        if !plan.seeds.contains_key(key) {
            return Err(format!("missing required battery seed: {key}"));
        }
    }
    if plan.sha256.len() != plan.seeds.len() + 1 {
        return Err("expected one checksum per battery and one for handoff.json".into());
    }
    let mut evidence = json!({"scope":"One development screen, not formal speedup qualification", "benchmark":name,
        "observations":handoff["observations"], "failures":{}});
    let mut clean = true;
    for (key, seed) in &plan.seeds {
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err("invalid battery name".into());
        }
        let battery: Battery = parse(Path::new(&format!("batteries/{key}.toml")))?;
        let log = read(&format!("{key}.jsonl"))?;
        let rows: Vec<Value> =
            log.lines().map(serde_json::from_str).collect::<Result<_, _>>().map_err(|e| format!("{key}: {e}"))?;
        let end = rows.last().ok_or_else(|| format!("empty {key}"))?;
        if end["battery"] != *key
            || end["seed"] != *seed
            || end["candidate"] != handoff["candidate_worker"]
            || end["sandboxed"] != true
            || end["cases"].as_u64().unwrap_or(0) == 0
        {
            return Err(format!("{key}: check battery, seed, worker, sandbox and case count"));
        }
        if key == name {
            if end["baseline"] != handoff["baseline_worker"]
                || handoff["threads"] != battery.processors
                || handoff["mip_opportunistic_search"] != false
            {
                return Err("check baseline worker, threads and deterministic options".into());
            }
            evidence["threads"] = handoff["threads"].clone();
            evidence["mip_opportunistic_search"] = json!(false);
            evidence["measurement"] = comparison(&rows, &battery, *seed)?;
        } else {
            if end["event"] != "summary"
                || !end["failures"].is_u64()
                || rows.iter().filter(|r| r["event"] == "summary").count() != 1
            {
                return Err(format!("{key}: expected one correctness summary"));
            }
            clean &= end["failures"] == 0;
            evidence["failures"][key] = end["failures"].clone();
        }
    }
    Ok((json!({"claim":handoff["claim"], "evidence":evidence}), clean))
}

pub fn run(args: &[String]) -> Result<bool, String> {
    let [file, dir, flags @ ..] = args else { return Err(USAGE.into()) };
    if !flags.is_empty() && flags != ["--live"] {
        return Err(USAGE.into());
    }
    let prose = file == "--prose";
    let (state, clean) = if prose {
        let input: Value = serde_json::from_slice(&fs::read(dir).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        for key in ["claim", "evidence"] {
            if input[key].as_str().unwrap_or_default().trim().is_empty() {
                return Err(format!("missing prose {key}"));
            }
        }
        (json!({"claim": input["claim"], "evidence": input["evidence"]}), None)
    } else {
        let plan = serde_json::from_slice(&fs::read(file).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let (state, clean) = check(plan, Path::new(dir))?;
        (state, Some(clean))
    };
    println!(
        "{}",
        json!({"event":"review", "state":state, "archive_checked":!prose, "correctness_clean":clean, "semantic": if flags.is_empty() {"offline"} else {"requested"}})
    );
    if !flags.is_empty() {
        let mut child = Command::new("experiments/jev/.venv/bin/python")
            .arg("experiments/review/semantic.py")
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Jev unavailable: {e}"))?;
        serde_json::to_writer(child.stdin.take().unwrap(), &state).map_err(|e| e.to_string())?;
        if !child.wait().map_err(|e| e.to_string())?.success() {
            return Err("semantic review unavailable".into());
        }
    }
    Ok(clean != Some(false))
}
