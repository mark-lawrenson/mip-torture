# Reviewing one campaign screen

`mip-torture review PLAN DIR` checks an unpacked handoff offline. Add `--live` to ask Jev about one self-contained claim. Run from a trusted repository root. Only `speedup` can qualify a speed improvement.

## When the worker sends prose before the archive

Use `mip-torture review --prose excerpt.json` to preview the two strings sent to Jev. Keep the qualifications in the claim and supply independent measurements or the original message in the evidence. With permission, add `--live` after the filename. This mode adds a fifth question about direct factual contradictions. It skips archive validation, reports `archive_checked: false` and `correctness_clean: null`, and exits 0 on successful review even with warnings. Never use that status to clear a gate.

```json
{
  "claim": "The faster variant beat its nearest competitor by 10%.",
  "evidence": "Times relative to baseline: A 0.90, B 0.91. A used 1.10% less time than B."
}
```

### Real reports: useful for checking summaries, too early for a gate

On 19 December 2026 I selected 16 actual progress updates and handoff excerpts from nine active research threads. I paired them with manually assembled evidence from measurements, earlier messages and trial plans. I classified them before inference and ran the original four questions and the expanded five on the same inputs. The new question was designed after inspecting the reports. This is a targeted retrospective sample, not a blind test or an estimate of the rate of mistakes. The source messages and request logs stay outside Git.

| Excerpts | Original warnings | With mismatch question |
|---|---:|---:|
| Three factual discrepancies | 0/3 | 2/3 |
| Ten supported statements | 0/10 | 0/10 |
| One confidence claim later downgraded | 1/1 | 1/1 |
| Two debatable estimates with caveats | 0/2 | 0/2 |

The two catches were worker progress updates. One attributed a roughly 10% baseline improvement to beating nearby variants, which differed by only 0.88% and 1.53%. Another reversed an analyst's interpretation of seed noise. The missed coordinator summary turned four workload sets into four models; the plan actually drew three models per set. Jev returned 0.55, uncertain, below the warning threshold. The corresponding worker plan drew no warning.

Both versions warned on a confident speed claim that coordination later softened after more seeds, and left the correction alone. The warning also fired with just the earlier evidence. I kept this separate from factual errors. The two ambiguous cases described a point estimate within seed noise and a combined opportunity partly based on a ceiling. Neither establishes measured savings, but both give caveats. Ten controls included partial reruns, option-specific path matches, an audit after a fix and a conditional plan. None triggered a warning.

**The input matters.** Removing the calculated pairwise differences from the first comparison dropped its mismatch score from 0.90 to 0.69. With only the raw ratios, just one of the three discrepancies drew a warning. Compute comparisons before asking about wording. Keep counts, seeds and file integrity in code. No complete archives were supplied for this sample, so these results measure prose review alone. The five-question pass used 8,672 input tokens and 1.24 seconds of SDK time. Manual evidence preparation and coordinator time saved remain unmeasured.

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
