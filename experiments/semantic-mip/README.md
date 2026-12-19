# Jev-directed property-based MIP test generation

Jev reads one HiGHS C++ diff and says which mechanisms it touches. Code maps those
mechanisms to generator families and runs `light` on those families alone. On HiGHS
1.16.1 that found injected regressions faster on three of four, and rediscovered
three real bugs that undirected `light` missed at the same seeds and budget. It was
slower where the family map in code is wrong. The routing itself was nearly always
right: the map needs the work.

This is an **extra** run. `light`, `wide` and the acceptance gates do not change.
Jev sees a diff and nothing else: no generated problem, no solver answer, no
commit message. The Rust harness still owns generation, rewrites, certificates,
shrinking, verdicts and replay.

## How it works

`plan.py` asks six Nouls about the diff, one per mechanism (`TARGETS`). Code takes the
union of families for every answer above 0.7. If no answer is above 0.7, the run is
ordinary `light`. A failed call stops planning; it is never read as "no".

| Mechanism | Families |
| --- | --- |
| infinite_bound | planted-witness, planted-optimum, planted-ray |
| integer_rounding | planted-optimum, tolerance-trap |
| row_feasibility | tolerance-trap, big-m |
| objective_cutoff | odd-cycles, blocks, knapsack |
| unbounded_status | planted-ray |
| clique_fixing | odd-cycles, cycle-cutoff |

The questions and this map are as the earlier threads left them, frozen before any
of the runs below.

## Jev routed 45 of 46 diffs correctly

On the seven synthetic regressions, the intended mechanism was the only answer above
0.7 every time (0.94 to 0.98; `results/synthetic-routing.json`). On 13 real fork commits,
as the diff, with its comments stripped and reversed, 38 of 39 matched their labels,
including all 21 non-matching edits (`results/real-routing.log`). The miss is the
reversed clique fix `d6a9d7da6`, which selected nothing and so falls back to `light`.
Those labels come from the thread that wrote the questions, which may have seen some of
them; the synthetic diffs were written afterwards.

All requests together used about 72,000 input tokens.

## Directing found three injected regressions faster and one slower

Each regression in `regressions/` is one edit to 1.16.1. Every run is one job, 20 s,
with its own bank, on seeds 1 to 16 for both arms (`results/synthetic-compare.jsonl`).
Times include shrinking, which the harness does before it prints a failure; uncaught
runs count as 20 s. The p-value is a two-sided sign test over seeds that did not tie.

| Regression | Edit | Caught, undirected | Caught, directed | Median s, undirected | Median s, directed | Directed first / undirected first / tie | p |
| --- | --- | --- | --- | --- | --- | --- | --- |
| infinite-side | Objective propagation tests the wrong side's bound for infinity | 15/16 | 16/16 | 11.1 | 3.3 | 14 / 2 / 0 | 0.004 |
| round-sign | Integer bounds rounded with the tolerance on the wrong side | 16/16 | 16/16 | 1.8 | 0.8 | 9 / 1 / 6 | 0.02 |
| round-exact | Integer bounds rounded with no tolerance | 13/16 | 16/16 | 12.4 | 6.8 | 9 / 5 / 2 | 0.42 |
| cutoff-grid | Cutoff skips the next value of an integral objective | 15/15 | 15/15 | 2.8 | 7.9 | 3 / 7 / 5 | 0.34 |

`cutoff-grid` is slower because the map is wrong, not the routing. Undirected runs
caught it first on `tolerance-trap`, `set-cover` and `planted-optimum`, all outside
the objective_cutoff families.

Three more regressions went uncaught in all 48 runs of either arm, so they say
nothing about direction:

- `round-nearest` rounds integer bounds to the nearest integer.
- `row-slack` and `row-slack-1e3` let the incumbent check accept row violations of
  1e-4 and 1e-3. The only sign was more recorded `numerical.tolerance-gain`, about
  8,700 against 900 on upstream. `tolerance-trap` misses each row by 1e-4 to 5e-4,
  and no family draws a near-miss between 1e-6 and 1e-4.

## Directing rediscovered three real upstream bugs that undirected runs missed

Upstream 1.16.1 still has the bugs that these fork commits fixed. With `--no-skips`,
it stands in for a build that reverted them. Each Jev plan for the original diff ran
against undirected `light`, 8 seeds, 60 s, one job (`results/real-compare.jsonl`).

| Fix | Plan | Undirected | Directed |
| --- | --- | --- | --- |
| `3bdad90f9` unbounded leaf LP | planted-ray | 0/8 | 2/8, at 32 s and 27 s |
| `4fc76ccdc` implied-bound rounding | planted-optimum, tolerance-trap | 0/8 | 1/8, at 73 s after shrinking |
| `cf31fceb1` infinite implied bounds | planted-witness, planted-optimum, planted-ray | 0/8 | 0/8 |

Every hit was replayed on 1.16.1 plus its own fix alone and on 1.16.1 plus the other
fix alone. Each passed only with its own. The `4fc76ccdc` hit is the stored entry
`wrong-false-optimal-d4b59521` itself. The undirected arm ran 24 times on the same 8
seeds and found nothing. `cf31fceb1` was first found in `wide`; `light`'s instances
may be too small for it.

## The map, not Jev, limits the gain

The stored entries show which family exposed each real bug. The plan's families
include it for four of six fixes. Both misses are `planted-optimum`: `ba29f9316`
(objective cutoff) and `d6a9d7da6` (clique fixing). With `cutoff-grid`, that is three
cutoff or clique cases where the map routes away from the family that finds the bug.
Fixing the map on these cases would be fitting it to them. A fair test needs a map
revised on its stated reasons, judged on regressions that neither of us has seen.

## Reproduce

From the repository root, with the toolchain built and a HiGHS worktree at 1.16.1:

```sh
git -C ../repos/HiGHS worktree add --detach ../highs-1.16.1 ae2dc9ee986af5687dc9c0bf2759f3d5e8b558da
experiments/semantic-mip/build_regressions.sh ../highs-1.16.1
py="uv run --project experiments/jev --locked python"
for d in experiments/semantic-mip/regressions/*.diff; do
  $py experiments/semantic-mip/plan.py "$d" out/live/synthetic/$(basename "$d" .diff) --live
done
$py experiments/semantic-mip/compare.py out/live/synthetic out/compare --seeds 1-16 --seconds 20 \
  --parallel 4 infinite-side round-exact round-sign cutoff-grid > out/compare.jsonl
python3 experiments/semantic-mip/summarize.py out/compare.jsonl
(cd experiments/semantic-mip && $py study.py ../../../repos/HiGHS ../../out/live/study --live)
$py -m unittest discover -s experiments/semantic-mip
```

For the real fixes, link `out/live/study/<rev>/original` as `<plans>/<rev>`, then run
`compare.py` with `--worker ~/.cache/mip-torture/shim/highs-shim --no-skips --seconds 60`.
`--live` sends one request per diff to TypeSafe with `TYPESAFE_API_KEY`, without retries.
Replay its `answers.json` with `--answers` to plan offline.
