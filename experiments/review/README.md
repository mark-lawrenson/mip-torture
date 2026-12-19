# Reviewing one campaign screen

`mip-torture review PLAN DIR` checks an unpacked handoff offline. Add `--live` to ask Jev about one self-contained claim. Run from a trusted repository root. Only `speedup` can qualify a speed improvement.

## What to supply

Put `handoff.json` and one unedited stdout log per battery (`light.jsonl`, `wide.jsonl`, `bench.jsonl`, etc.) in `DIR`. Use one sandboxed `run` per correctness log and one paired `bench` at the default shift. Keep the surrounding qualifications in `claim`; put workload, path observations and open issues in `observations`. For example, for an upstream control:

```json
{
  "candidate": "ae2dc9ee986af5687dc9c0bf2759f3d5e8b558da",
  "baseline": "ae2dc9ee986af5687dc9c0bf2759f3d5e8b558da",
  "candidate_worker": "/path/from/summary",
  "baseline_worker": "/path/from/bench",
  "threads": 1,
  "mip_opportunistic_search": false,
  "observations": "Upstream against itself on eight generated models.",
  "claim": "This control does not establish a speedup."
}
```

Supply a **separate trusted plan** with the expected build commits, draw seeds and SHA-256 digests recorded at collection. Replace the placeholders with lowercase hex from `sha256sum`. Don't regenerate the plan from an archive you are trying to verify.

```json
{
  "candidate": "ae2dc9ee986af5687dc9c0bf2759f3d5e8b558da",
  "baseline": "ae2dc9ee986af5687dc9c0bf2759f3d5e8b558da",
  "benchmark": "bench",
  "seeds": {"bench": 42, "light": 42, "wide": 42},
  "sha256": {"handoff.json": "...", "bench.jsonl": "...", "light.jsonl": "...", "wide.jsonl": "..."}
}
```

`light` and `wide` are mandatory, plus `light-t8` and `wide-t8` at eight threads. Include `gate`, `corpus` and any other required correctness batteries in the plan. The reviewer checks only planned files. It matches worker paths, SHAs and declared settings, not binary provenance or actual repeat determinism. It cannot tell whether a worker omitted an observation. This prototype reviews one development screen, not a multi-round `speedup` log or a complete milestone.

Rust replays `bench::report` from the timing pairs and checks counts, ratio, interval, diagnostics and verdict. Sampled comparisons must omit the verdict and leaning. Exit 0 means the checked evidence is consistent and the supplied correctness summaries have zero failures. Exit 1 means reported correctness failures. Exit 2 means invalid or incomplete evidence, a failed benchmark or unavailable requested inference. Semantic warnings never change those decisions.

## Live review and reproduction

With `TYPESAFE_API_KEY` configured and permission to disclose the prose:

```sh
uv sync --project experiments/jev --locked
cargo run --release -- review plan.json archive --live
mkdir -p out
for split in pilot held-out stress; do
    experiments/jev/.venv/bin/python -B experiments/review/evaluate.py "$split" >"out/review-$split.jsonl"
done
```

The offline `state` previews what `--live` sends: claim, observations and selected evidence, without worker paths, seeds, SHAs or raw logs. The second JSON line includes the request, input tokens, time and four Noul probabilities. Treat output as sensitive. Above 0.7 warns; 0.3 through 0.7 stays visible as uncertain. A reviewer decides what to do.

## Live test, 2026-12-19

The evaluation pairs a ledger excerpt with an invented overclaim against the same manually summarized evidence. Labels stay out of the request. A catch requires the intended warning; any warning on a control is a false alarm. These are selected examples, not a random sample of worker reports.

| Jev 1.16.0 | Intended warning | Controls flagged |
|---|---:|---:|
| Pilot, original proposal questions | 3/4 | 2/4 |
| Pilot, revised questions | 4/4 | 0/4 |
| Held-out rows, two per category | 8/8 | 0/8 |
| Synthetic stress pairs | 4/4 | 0/4 |

The original scope question mistook a request to check other families for a generalization. The revised wording asks whether the result is asserted to hold there. Three of eight held-out ledger excerpts still had an uncertain score. The stress set caught the 1.60× opportunistic result described as deterministic, but added an extra speed warning to the workload overclaim. The 16 held-out calls used 7,090 input tokens and 0.77 seconds of SDK time in total. Coordinator time savings remain unmeasured.

An end-to-end upstream control used seed 42, one job, two seconds each of `light` and `wide`, and `bench bench --cases 8 --diagnostics`. The interval was 0.9715–1.0034. Jev flagged both the win and the scope in “We have proven a speedup across all MIP workloads.” With a synthetic failure added to the light summary, both recommendations exited 1; only immediate integration triggered the correctness warning.
