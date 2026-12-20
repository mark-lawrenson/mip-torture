# Held-out evaluation plan

Committed after the v2 map, the extra families and Jev's answers on these diffs, and before
any of these regressions was built or run. Nothing in `plan.py`, the families or the map
changes on account of these results.

The diffs come from a subagent that did not see `experiments/` or the families: 12
one-line edits to HiGHS 1.16.1 (`syn-*`) and 8 reversed upstream bug fixes (`up-*`).
`labels.json` holds its own description of each. Two overlap regressions the map was
revised after, `syn-cutoff-integral-objective` (as `cutoff-grid`) and
`syn-domprop-lb-rounding` (half of `round-sign`); they are reported apart and kept out of
the pooled comparisons.

Arms, on each regression, seeds 1 to 10, one job, 20 s, a fresh bank per run:

- `light`: undirected, the gate families.
- `v1`: the first trial's six questions and map; selected families alone, else `light`.
- `v2`: seventeen questions; selected families four draws each, every other gate and
  extra family one.
- `all`: every gate and extra family once, without Jev.

Primary: `v2` against `light`, pooled over regressions and seeds, by time to first
failure (a miss is infinitely slow; within 0.5 s is a tie), two-sided sign test.
Secondary: `v2` against `all` (what Jev adds beyond the new families), `all` against
`light` (what the families add), `v1` against `light` (the first trial again).

A regression that no arm catches on any seed is reported and adds only ties.
