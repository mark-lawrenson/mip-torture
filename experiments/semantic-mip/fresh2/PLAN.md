# Second held-out evaluation plan

Committed after Jev answered on these diffs (`jev-preview`, which answered as `jev-1.16.0`;
`results/fresh2-plans/`) and before any of them was built or run. The questions, the map,
the families and `focus.toml` are as in commit f2c9f57 and do not change on account of
these results.

The diffs come from a subagent that saw neither `experiments/` nor the families, and was
told not to repeat any edit of the 27 regressions used before. All 20 are one-line edits
to HiGHS 1.16.1 (`labels.json`). None is excluded.

Arms, on each regression, seeds 1 to 10, one job, 20 s, a fresh bank per run, no family
dropped:

- `light`: undirected, the gate families.
- `all`: every gate and extra family once, without Jev.
- `focus`: the families Jev's answers select, alone; every family when none is selected.
- `split`: `all` for 10 s and `focus` for 10 s, `all` first on odd seeds.

Every stored failure is replayed on upstream 1.16.1 and dropped if upstream fails the same
way (`validate.py`). A run's time is its first failure that remains; a miss is infinitely
slow; within 0.5 s is a tie. Two-sided sign tests, pooled over regressions and seeds.

Primary: `split` against `all`. Secondary: `split` against `light`, `focus` against `all`,
`all` against `light` (a replication of the first held-out set).

A regression that no arm catches on any seed adds only ties and is reported.
