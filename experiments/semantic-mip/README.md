# Jev-directed property-based MIP test generation

**Weighting generation by Jev's reading of a HiGHS diff did not find regressions faster on a
held-out set. Nine new families did.** On 18 regressions written without sight of the map,
every family drawn evenly (`all`) found the first failure sooner than `light` in 51 pairs and
later in 30 (p 0.026). Weighting the families Jev selected (`v2`) was no better than `light`
(45 to 37, p 0.44) and worse than `all` (29 to 50, p 0.024). Jev named the mechanism of an
edit almost every time. The failures, however, mostly came from generic families
(`blocks`, `knapsack`, `planted-witness`, `big-m`), whatever mechanism the edit touched.
On three real bugs of upstream, only the first trial's narrow design, which runs Jev's
selected families alone, found any: three of 24 runs, against none for every other arm.

Everything here is an extra run. `light`, `wide` and the gates draw as before: the new
families are drawn only by a battery that names them. Jev sees one diff and nothing else.
All of its answers came from `jev-1.16.0`. `plan.py` now asks for `jev-preview`, which
resolves to that version today, and records the version that answered.

## What was built

- Nine families in `EXTRA_FAMILIES` (`crates/mip-torture/src/family.rs`), each certified by
  the kernel like the others:

  | Family | What it exercises |
  | --- | --- |
  | near-miss | A point that misses a row by 1e-5 to 9e-5, between HiGHS's tolerance and a loosened one |
  | decimal-bounds | Implied integer bounds that are exact integers in rationals but not in doubles (0.3 / 0.1) |
  | free-optimum, free-ray | Planted optima and rays on mostly unbounded columns |
  | scaled-grid | Knapsack, cover and blocks with the objective scaled by 1/8 to 3 |
  | clique-packing | Set packing with complemented literals and partition rows |
  | strengthen | A big coefficient on a binary beside small decimal coefficients and fractional bounds |
  | doubleton | Chains of two-column integer equations |
  | twin-columns | Columns that are equal or proportional in every row |

- `plan.py` v2: 17 Nouls, the first trial's six word for word. Selected families get four
  draws each, and every other family keeps one.
- `validate.py`: replays every stored failure on upstream 1.16.1 and drops it if upstream
  fails the same way.

## The new families closed both gaps of the first trial

On the first trial's regressions, a 25 s run of the matching family caught what no family
had caught before. `near-miss` caught both loosened incumbent row checks (1e-4 and 1e-3).
`decimal-bounds` caught rounding with no tolerance and rounding with the tolerance on the
wrong side. `round-nearest` is still uncaught, and no family can catch it. `floor(x + 0.5)`
is never below `floor(x + 1e-6)`, so the edit only weakens bounds.

## The held-out test

A subagent that saw neither this directory nor the families wrote 20 regressions
(`fresh/`, labels in `fresh/labels.json`). Twelve are one-line edits to 1.16.1. Eight
reverse real upstream bug fixes. The map, the questions and the analysis were committed in
`fresh/PLAN.md` before any of them ran. Two edits overlap regressions the map had been
revised after, so they are reported but kept out of the pooled tests. The protocol was
the same for every run: seeds 1 to 10, one job, 20 s, a fresh bank. A run's time is its
first failure that upstream gets right; a miss counts as infinitely slow.

| Comparison, 18 regressions × 10 seeds | First sooner / second sooner / tie | p |
| --- | --- | --- |
| v2 (Jev-weighted) against light | 45 / 37 / 98 | 0.44 |
| all (every family, no Jev) against light | 51 / 30 / 99 | 0.026 |
| v2 against all | 29 / 50 / 101 | 0.024 |
| v1 (first trial's design) against light | 15 / 18 / 147 | 0.73 |

Per regression (caught out of 10, median seconds):

| Regression | light | v1 | v2 | all |
| --- | --- | --- | --- | --- |
| syn-clique-extraction-threshold | 10, 22.0 | **0**, none | 10, 10.8 | 10, 2.9 |
| syn-cmir-coefficient-rounding | 10, 22.1 | 10, 18.0 | 10, 14.8 | 10, 10.6 |
| syn-conflict-explanation-target | 7, 16.6 | 8, 16.5 | 8, 21.3 | 8, 19.4 |
| syn-domcol-ranged-row | 10, 5.6 | 10, 5.8 | 10, 7.8 | 10, 3.4 |
| syn-doubleton-int-rhs | 10, 6.4 | 10, 6.2 | 10, 2.2 | 10, 2.2 |
| syn-dualfix-lock-count | 10, 6.0 | 10, 6.2 | 10, 10.4 | 10, 7.1 |
| syn-postsolve-forcing-col | 7, 15.3 | 10, 1.4 | 10, 4.1 | 10, 5.9 |
| syn-redcost-ub-rounding | 1, none | 0, none | 1, none | 0, none |
| syn-singleton-row-redundant | 10, 1.4 | 10, 1.4 | 10, 1.7 | 10, 1.2 |
| syn-strengthen-maxviolation | 10, 23.6 | 10, 23.3 | 10, 24.5 | 10, 22.0 |
| 8 reversed upstream fixes | 0 each | 0 each | 0 each | 0 each |
| *Overlap:* syn-cutoff-integral-objective | 10, 3.0 | 10, 5.4 | 10, 2.5 | 10, 2.9 |
| *Overlap:* syn-domprop-lb-rounding | 10, 2.4 | 10, 1.2 | 10, 1.4 | 10, 0.8 |

v1 ran the selected families alone and missed the clique edit on every seed. Jev routed
that edit to clique fixing, and `blocks` found it in 13 of 20 runs of `light` and `all`.

## Jev mostly routes right; mechanism-to-family is the weak link

Jev's selected mechanisms included the subagent's own label on 9 of 12 synthetic edits.
It sent the cMIR edit to rounding and tightening rather than cut generation, the doubleton
edit to infeasibility and tightening rather than substitution, and the dual-fixing edit to
reduced-cost fixing. On the earlier set of 13 real commits, the first
six questions now match all 39 variants (`results/real-routing-v2.log`).

The trouble is the step after routing. For each synthetic edit, the table below counts how
many first failures in `light` and `all` came from a family v2 had weighted:

| Edit | First failures from weighted families | Families that found it |
| --- | --- | --- |
| clique extraction | 2 of 20 | blocks 13 |
| cMIR rounding | 3 of 20 | knapsack 6, blocks 3, odd-cycles 3 |
| singleton row | 0 of 20 | big-m 7, planted-witness 4 |
| doubleton rounding | 0 of 20 | doubleton 6, planted-witness 6 |
| postsolve forcing column | 16 of 17 | free-optimum 8, planted-optimum 8 |

A wrong reduction shows on any model that reaches the code, and the broad families reach
most code. A weight on three or four families takes draws from the families that would have
found the bug.

## The upstream reverts went uncaught by every arm

None of 320 runs on the eight reversed upstream fixes found a failure that upstream 1.16.1
gets right. Two runs did fail, but upstream 1.16.1 fails the same instances. A skip
excuses a kind of upstream's only where upstream fails in the same place of the run, so
these failures still counted until `validate.py` replayed them. These bugs came from user
models in issues; 20 s on 1 to 70 columns does not reach them.

## Upstream 1.16.1 fails two near-miss instances

`near-miss` found a wrong answer in upstream itself (`results/upstream-near-miss/`). The
model is three integer columns and one row, with presolve off. HiGHS says "optimal" at 34,
yet 16 is exactly feasible and 11 is feasible within 1e-6. A rewrite scaled the row down
until its miss fell below 1e-6. No skip has been added for it.

## Real bugs of the fork, again

Upstream 1.16.1 run with `--no-skips` stands in for builds that revert three fork fixes,
with 8 seeds and 60 s per run (`results/real-compare.jsonl`, `results/real-compare-v2.jsonl`).
A hit counts only if upstream with that fix applied gets the instance right.

| Fix | light | v1 | v2 | all |
| --- | --- | --- | --- | --- |
| `3bdad90f9` unbounded leaf LP | 0/8 | 2/8, 31 s and 29 s | 0/8 | 0/8 |
| `4fc76ccdc` implied-bound rounding | 0/8 | 1/8, 75 s | 0/8 | 0/8 |
| `cf31fceb1` infinite implied bounds | 0/8 | 0/8 | 0/8 | 0/8 |

Only v1, which runs the selected families alone, found these bugs, on the same seeds as
in the first trial. v2 and `all` failed 12 runs on `near-miss`, but each of those was
upstream's own near-miss bug above, and replay on the fixed build dropped it. Narrow focus
pays when a mechanism maps to one family, as unbounded status does to `planted-ray`, and
fails when it does not, as with the clique edit. Spreading draws over twenty families
gives up that focus.

## Next

Split each run's time: half on `all`, half on the families Jev selects, alone. On this
evidence that would keep v1's hits on the real bugs and `all`'s speed on the rest. It
needs its own held-out set; this one has been seen.


## The first trial, for reference

On the four regressions the first trial wrote itself, directed runs were faster: 35 to 16,
p 0.011 (`results/synthetic-compare.jsonl`; replay found no upstream failures among them).
That trial's map and questions were written by the same thread as the regressions. The
held-out test above is the one to believe.

## Reproduce

From the repository root, with the toolchain built and a HiGHS worktree at 1.16.1:

```sh
git -C ../repos/HiGHS worktree add --detach ../highs-1.16.1 ae2dc9ee986af5687dc9c0bf2759f3d5e8b558da
REGRESSIONS=$PWD/experiments/semantic-mip/fresh experiments/semantic-mip/build_regressions.sh ../highs-1.16.1
py="uv run --project experiments/jev --locked python"
for d in experiments/semantic-mip/fresh/*.diff; do
  $py experiments/semantic-mip/plan.py "$d" out/plans/$(basename "$d" .diff) --live
done
$py experiments/semantic-mip/compare.py out/plans out/fresh --seeds 1-10 --seconds 20 --parallel 4 \
  --arms light,v1,v2,all $(cd experiments/semantic-mip/fresh && ls *.diff | sed 's/\.diff$//') > out/fresh.jsonl
$py experiments/semantic-mip/validate.py out/fresh.jsonl out/fresh > out/fresh-validated.jsonl
python3 experiments/semantic-mip/summarize.py out/fresh-validated.jsonl
$py -m unittest discover -s experiments/semantic-mip
```

`--live` sends one request per diff to TypeSafe with `TYPESAFE_API_KEY`, without retries.
Replay its `answers.json` with `--answers` to plan offline. All requests in both trials used
about 180,000 input tokens, under a cent.
