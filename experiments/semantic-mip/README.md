# Jev-directed property-based MIP test generation

**Steering generation by Jev's reading of a HiGHS diff did not find regressions faster than
drawing every family evenly, on two blind held-out sets. The nine new families did make
generation faster.** Over 38 regressions written without sight of the map, every family
drawn evenly (`all`) found the first failure sooner than `light` in 134 pairs and later in
92 (sign test p 0.006). No Jev-directed design beat `all`:

| Design | Against `all` | Held-out set |
| --- | --- | --- |
| v2: Jev's families weighted 4 to 1 | 29 / 50, p 0.024 (worse) | first |
| focus: Jev's families alone | 67 / 66, p 1, and missed 12 runs `all` caught | second |
| split: half `all`, half focus | 39 / 33, p 0.56 (pre-registered primary) | second |
| split, run afterwards | 26 / 31, p 0.60 | first (seen; secondary) |
| focus, run afterwards | 39 / 45, p 0.59 | first (seen; secondary) |

Jev names the edited mechanism well. The failures, however, mostly come from broad
families (`planted-witness`, `knapsack`, `blocks`, `set-cover`, `big-m`) whatever the
mechanism, so routing draws toward "matching" families buys nothing. On three real bugs
of the fork, the first trial's narrow design found 3 of 24 runs and every other arm none,
but the same design was worse than `light` on both blind sets.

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

## The first held-out test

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

## The second held-out test: the split did not help

A second blind subagent wrote 20 one-line edits (`fresh2/`), told not to repeat any of the
27 seen before. Jev's answers (`jev-preview`, answered as `jev-1.16.0`), the arms and the
tests were committed in `fresh2/PLAN.md` before any ran. Same protocol: seeds 1 to 10,
20 s, one job, every failure replayed on upstream (5 of them dropped as shared).

| Comparison, 20 regressions × 10 seeds | First sooner / second sooner / tie | Caught only by first / second | p |
| --- | --- | --- | --- |
| split against all (primary) | 39 / 33 / 128 | 0 / 2 | 0.56 |
| split against light | 84 / 62 / 54 | 5 / 3 | 0.082 |
| focus against all | 67 / 66 / 67 | 0 / 12 | 1 |
| all against light | 83 / 62 / 55 | 5 / 1 | 0.096 |
| v1 against light (exploratory) | 10 / 20 / 170 | 0 / 11 | 0.099 |

On the first held-out set, run after it had been seen, split and focus also tied `all`
(26 to 31 and 39 to 45; `results/fresh-split-compare-validated.jsonl`). Over both sets
split against `all` is 65 to 64.

Many split pairs tie because on odd seeds split runs `all` first, with the same draws.
Per regression, `focus` won big where Jev's families held the bug (singleton row 0.1 s
against 4.6 s for `all`; clique substitution 4.2 against 11.5) and lost everything where
they did not: on `s2-objective-integrality-mixed` it found nothing in 10 seeds, where
`all` found it in all 10. Over the 18 regressions where focus differed from `all`, 66 of
336 first failures in `light` and `all` came from a focus family; `planted-witness` alone
gave 79. Per-regression times are in `results/fresh2-compare-validated.jsonl`.

`light` was sometimes fastest (`s2-fixed-col-row-upper` 3.1 s against 11.3 s for `all`,
`s2-probing-implied-lower` 4.1 against 11.8): adding nine families halves how often the
gate families that find those bugs are drawn.

## Real bugs of the fork, again

Upstream 1.16.1 run with `--no-skips` stands in for builds that revert three fork fixes,
with 8 seeds and 60 s per run. A hit counts only if the build with that fix gets the
instance right.

The harness reports one failure per solver and kind in a run. Upstream's own `near-miss`
bug is a `wrong.false-optimal`, as all three reverted bugs are, so any arm that drew
`near-miss` could have its real find hidden. The rerun leaves `near-miss` out of every
arm (`compare.py --drop near-miss`; `results/real-compare-drop*.jsonl`); `light` and v1
never draw it, so their earlier runs stand.

| Fix | light | v1 | v2 | all | focus | split |
| --- | --- | --- | --- | --- | --- | --- |
| `3bdad90f9` unbounded leaf LP | 0/8 | 2/8, 31 s and 29 s | 0/8 | 0/8 | 0/8 | 0/8 |
| `4fc76ccdc` implied-bound rounding | 0/8 | 1/8, 75 s | 0/8 | 0/8 | 0/8 | 0/8 |
| `cf31fceb1` infinite implied bounds | 0/8 | 0/8 | 0/8 | 0/8 | 0/8 | 0/8 |

Only v1 found any, through `planted-ray` and `planted-optimum` alone. The v2 map gives
these diffs four to six families each, which spreads the same draws too thin. Three hits
in 24 runs, on bugs v1's map was written around, do not outweigh its losses on both blind
sets.

## Conclusion

For differential solver testing in `mip-torture`, the gain is in what the generators can
draw, not in choosing among them per diff. The experiment supports adding `near-miss`,
`decimal-bounds` and the other extra families to a gate battery (a change to what `light`
means, which needs Mark's decision and the full `./ci`), with care for the gate families
it dilutes. It does not support Jev-directed selection as built here. A different use of
Jev, such as choosing solver options or neighbours rather than families, would need its
own held-out test.

## The first trial, for reference

On the four regressions the first trial wrote itself, directed runs were faster: 35 to 16,
p 0.011 (`results/synthetic-compare.jsonl`; replay found no upstream failures among them).
That trial's map and questions were written by the same thread as the regressions. The
held-out tests above are the ones to believe.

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
