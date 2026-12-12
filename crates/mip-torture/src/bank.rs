//! The regression bank: one directory per failure, holding the instance the solver
//! was given, a machine-readable verdict and the command that replays it.

use crate::case::Certificates;
use crate::engine::Failure;
use crate::protocol::{field, Fields};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Entry {
    pub id: String,
    pub failure: Failure,
    /// The battery that found it, by the name or path it was run under.
    pub battery: Option<String>,
    /// A person has accepted this failure for now: it is replayed and reported, but does not fail a run.
    pub quarantined: bool,
}

/// A hash of bytes that is the same on every machine and in every version (FNV-1a).
pub fn digest(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// A stable name for a failure: its kind and a hash of what was run.
pub fn id(failure: &Failure) -> String {
    let hash = digest(failure.solver.bytes().chain([0]).chain(failure.text.bytes()));
    format!("{}-{:08x}", failure.kind.replace('.', "-"), hash >> 32)
}

pub fn verdict(failure: &Failure, extra: &[(&str, Value)]) -> Value {
    let size =
        mt_kernel::mps::parse(&failure.text).map(|instance| (instance.cols.len(), instance.rows.len())).unwrap_or_default();
    let options: Map<String, Value> = failure.options.iter().map(|(key, value)| (key.clone(), json!(value))).collect();
    let id = id(failure);
    let mut verdict = json!({
        "id": id,
        "kind": failure.kind,
        "detail": failure.detail,
        "family": failure.family,
        "solver": failure.solver,
        "options": options,
        "columns": size.0,
        "rows": size.1,
        "certificates": failure.certificates.to_json(),
        "tolerances": {
            "feasibility": "1e-6",
            "integrality": "1e-5",
            "objective": "max(1e-6, 1e-5 * max(|a|, |b|)) + 1e-13 * max(1, |a|, |b|)",
        },
        "harness": env!("CARGO_PKG_VERSION"),
    });
    for (key, value) in extra {
        verdict[*key] = value.clone();
    }
    verdict
}

/// Writes the failure to `bank/<id>/` and returns its directory.
pub fn store(bank: &Path, failure: &Failure, extra: &[(&str, Value)]) -> Result<PathBuf, String> {
    let dir = bank.join(id(failure));
    let write = |name: &str, content: String| fs::write(dir.join(name), content).map_err(|error| error.to_string());
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let mut verdict = verdict(failure, extra);
    let flag = if verdict.get("sanitized").is_some() { " --sanitize" } else { "" };
    let repro = format!("cargo run --release -q -p mip-torture -- replay {}{flag}", dir.display());
    verdict["repro"] = json!(repro);
    write("instance.mps", failure.text.clone())?;
    write("verdict.json", format!("{verdict:#}\n"))?;
    write("repro.sh", format!("#!/bin/sh\n{repro}\n"))?;
    Ok(dir)
}

pub fn load(dir: &Path) -> Result<Entry, String> {
    let read = |name: &str| fs::read_to_string(dir.join(name)).map_err(|error| format!("{}/{name}: {error}", dir.display()));
    let verdict: Value = serde_json::from_str(&read("verdict.json")?).map_err(|error| error.to_string())?;
    let text = |key: &str| verdict[key].as_str().map(str::to_string).ok_or_else(|| format!("verdict.json has no {key}"));
    let options: Fields = verdict["options"]
        .as_object()
        .map(|options| options.iter().filter_map(|(key, value)| Some(field(key, value.as_str()?))).collect())
        .unwrap_or_default();
    let failure = Failure {
        kind: text("kind")?,
        detail: text("detail")?,
        family: text("family")?,
        solver: text("solver")?,
        options,
        text: read("instance.mps")?,
        certificates: Certificates::from_json(&verdict["certificates"])?,
    };
    let battery = verdict["battery"].as_str().map(str::to_string);
    Ok(Entry { id: text("id")?, failure, battery, quarantined: dir.join("quarantined").exists() })
}

/// The entries of a bank, in a stable order.
pub fn entries(bank: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(bank)
        .map(|listing| listing.flatten().map(|entry| entry.path()).filter(|path| path.join("verdict.json").exists()).collect())
        .unwrap_or_default();
    dirs.sort();
    dirs
}
