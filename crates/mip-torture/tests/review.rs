use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};

#[test]
fn prose_never_certifies_an_archive_or_forwards_unrelated_fields() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.amp/in/orb-backup");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("excerpt-{}.json", std::process::id()));
    let run = |input: Value| {
        fs::write(&file, input.to_string()).unwrap();
        Command::new(env!("CARGO_BIN_EXE_mip-torture")).args(["review", "--prose"]).arg(&file).output().unwrap()
    };
    let out = run(json!({"claim":"Promising.","evidence":"One pair.","label":"private"}));
    assert!(out.status.success());
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["archive_checked"], false);
    assert_eq!(report.get("correctness_clean"), Some(&Value::Null));
    assert_eq!(report["state"], json!({"claim":"Promising.","evidence":"One pair."}));
    assert_eq!(run(json!({"claim":"No evidence."})).status.code(), Some(2));
    fs::remove_file(file).unwrap();
}

#[test]
fn review_recomputes_even_when_the_checksums_match() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join(format!(".amp/in/orb-backup/review-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let mut plan = json!({"baseline":"a".repeat(40), "candidate":"b".repeat(40), "benchmark":"bench",
        "seeds":{"bench":7,"light":8,"wide":9}, "sha256":{}});
    let write = |plan: &mut Value, file: &str, data: String| {
        fs::write(dir.join(file), &data).unwrap();
        plan["sha256"][file] = json!(format!("{:x}", Sha256::digest(data.as_bytes())));
    };
    let mut handoff = json!({"baseline":plan["baseline"], "candidate":plan["candidate"], "baseline_worker":"old",
        "candidate_worker":"new", "threads":1,"mip_opportunistic_search":false,"claim":"A screen only.","observations":"One pair."});
    write(&mut plan, "handoff.json", handoff.to_string());
    let summary = |name: &str, seed: u64, failures: u64| {
        json!({"event":"summary","battery":name,"seed":seed,
        "cases":1,"candidate":"new","sandboxed":true,"failures":failures})
        .to_string()
    };
    write(&mut plan, "light.jsonl", summary("light", 8, 0));
    write(&mut plan, "wide.jsonl", summary("wide", 9, 0));
    let timing = json!({"event":"timing","instance":"123456789abcdef0","family":"blocks","seconds":[1.999,0.999],"states":["solved","solved"]});
    let mut comparison = json!({"event":"comparison","rounds":1,"baseline":"baseline","candidate":"candidate","shift":0.001,
        "at_least":0.0,"pairs":1,"instances":1,"failed":{"baseline":0,"candidate":0},"ratio":0.5,"low":0.5,"high":0.5,
        "verdict":"faster","leaning":"faster"});
    let end = json!({"event":"bench","battery":"bench","round":1,"seed":7,"cases":1,"ok":true,"processors_per_job":1,
        "baseline":"old","candidate":"new","sandboxed":true});
    let run = |plan: &Value, code: i32, message: &str| {
        fs::write(dir.join("plan.json"), plan.to_string()).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_mip-torture"))
            .current_dir(&root)
            .arg("review")
            .arg(dir.join("plan.json"))
            .arg(&dir)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        assert!(String::from_utf8_lossy(if code == 2 { &out.stderr } else { &out.stdout }).contains(message), "{out:?}");
    };
    write(&mut plan, "bench.jsonl", format!("{timing}\n{comparison}\n{end}"));
    run(&plan, 0, "offline");
    fs::write(dir.join("wide.jsonl"), "").unwrap();
    run(&plan, 2, "checksum mismatch");
    write(&mut plan, "wide.jsonl", summary("wide", 9, 1));
    run(&plan, 1, "\"correctness_clean\":false");
    write(&mut plan, "wide.jsonl", summary("wide", 8, 0));
    run(&plan, 2, "seed");
    write(&mut plan, "wide.jsonl", summary("wide", 9, 0));
    comparison["high"] = json!(0.6);
    write(&mut plan, "bench.jsonl", format!("{timing}\n{comparison}\n{end}"));
    run(&plan, 2, "high disagrees");
    handoff["mip_opportunistic_search"] = json!(true);
    write(&mut plan, "handoff.json", handoff.to_string());
    run(&plan, 2, "deterministic options");
    plan["seeds"].as_object_mut().unwrap().remove("wide");
    run(&plan, 2, "required battery");
    plan["candidate"] = plan["baseline"].clone();
    run(&plan, 2, "candidate SHA");
    fs::remove_dir_all(dir).unwrap();
}
