# Select a profile once per batch

This experiment recommends `highs` or `highs-fast` for small MIPs.
Only `probe.py` calls TypeSafe. In `bench`, both profiles use
one thread, seed 0 and automatic presolve. The fast profile disables feasibility
jump. A batch can finish sooner even if some individual plans take longer.

The harness knows the generator in `family.rs` and records paired times, dimensions,
family and a hash of the rewritten MPS in `bench`. It doesn't have the customer's
planning brief or original modeling code. `dispatch.json` supplies a fictional
brief, formulation snippet and dimensions before rewriting. For a known generator
and an explicit batch objective, use the metadata directly and skip Jev.

## Replay from the repository root (Python 3.11+)

```sh
e=experiments/selection
mkdir -p out
target/release/mip-torture bench "$e/cover.toml" --jobs 1 --cases 300 --seed 193 > out/cover.jsonl
python3 "$e/selector.py" out/cover.jsonl "$e/dispatch.json" > out/request.json
python3 "$e/selector.py" out/cover.jsonl "$e/dispatch.json" "$e/simulated.json"
python3 -B -m unittest discover -s "$e"
```

Inspect `out/request.json` before sharing anything. The optional last argument
is a saved System One response for that exact request. `simulated.json` contains
invented probabilities. Keep each request with its matching response. Errors
stop replay. No model output supplies option names or values.

Jev judges whether the brief states a timing priority, which priority it names,
and how closely the formulation matches historical set cover. Code requires
each relevant probability to exceed 0.7, including the highest Score level's
mass. Unclear priorities, individual deadlines, mixed formulations and models
outside 1–80 columns or 1–64 rows keep `highs`. So does history without at
least 300 clean pairs, a faster benchmark verdict and lower total time.

## Live probes caught a false match

With permission to use `TYPESAFE_API_KEY`, run the following after collecting
history. Each suite sends fictional briefs, snippets and aggregate benchmark
times to Jev 1.16.0. Use a new output directory for each run. Each directory
holds the exact requests, responses and local cases for offline replay.

```sh
for suite in development holdout fresh; do
    python3 -B experiments/selection/probe.py out/cover.jsonl "$suite" "out/$suite" > "out/$suite.jsonl" || break
done
```

The first wording missed a plans-per-hour goal (5/6 development cases).
Defining throughput explicitly brought that to 6/6. On the next nine cases,
Jev gave a continuous relaxation 0.95 probability of matching binary cover.
The policy now requires the caller's binary column count to equal the total.
Missing counts keep `highs`. Get counts from the model before rewriting;
the examples supply them, and the timing log lacks them.

The final run matched the intended policy on 6/6 development, 9/9 previously
examined route cases and 6/6 new staffing cases. Only the staffing cases were
unseen after the fix. Jev still gave relaxed staffing a 0.97 match probability.
The column check prevented the switch. These labels test routing, not speed.

## What the timings establish

Upstream 1.16.1, sandboxed on one processor, 300 distinct set-cover pairs per seed:

| Seed | `highs` total | `highs-fast` total | Both solved | Shifted ratio (95% interval) |
| --- | ---: | ---: | ---: | ---: |
| 193, history | 1.4441 s | 0.7736 s | 300 | 0.5673 (0.5350–0.6048) |
| 817, fresh | 1.7916 s | 1.0190 s | 300 | 0.5506 (0.5215–0.5842) |
| 3901, after selection | 1.5034 s | 0.9070 s | 300 | 0.5882 (0.5549–0.6229) |

The `sites` brief selected `highs-fast`. Applying that decision to seed 3901
costs an estimated 1.004 s: 0.907 s in solver time plus one 97 ms request.
This is a projection onto generated cover models, not a timed staffing service.
Fixed `highs-fast` wins by the request cost. Median request time was 69 ms
over the final 21 probes, far too long for a call per solve.
To measure Jev's added value, freeze
the policy and compare it with both fixed profiles and a metadata-only rule on
unseen mixed workloads. Include judgment latency once per batch and audit every
answer. Keep judgments outside workers and timed pairs. Only `speedup` can
establish a solver speedup.
