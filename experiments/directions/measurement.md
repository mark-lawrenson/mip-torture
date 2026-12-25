# Measurement

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### MEAS-01 · Standing of the fork against upstream 1.16.1 · Active

- **Theme:** Measurement
- **Proposed by:** the owner's speed target; the current run is by Opus 5.6
- **Cross-examined by:** the coordinator recomputed the check of eight files from raw logs
- **Mechanism:** Time the fork and upstream 1.16.1 on the same files at 8 threads, deterministic, with an A/A control beside them. Also called: milestones 1.5x, 2x, 3x and 5x, north star, baseline row, twox.
- **Evidence:** The second 2x verdict, of the stack `8295a31e6`, 2026-12-24, passed: 0.336 (0.251 to 0.448) on the sealed files, about 3.0 times as fast as upstream, with no failed answer and no guard slower. The first, of `c61db4b3b`, 2026-12-23, missed: 0.589 (0.412 to 0.860) on the sealed files, with five crashes of the stack on three files and no wrong answer. Before it: 19 long files, seeds 0-2, `cc9d0efb8`: time 0.725 (0.659 to 0.798), so 1.38x upstream; control 0.995. Seed 0 on 18 files had read 0.793 (0.682 to 0.920). An older `speedup t8` for `cecf8de` gave long 0.7616 (0.6641 to 0.8383), on a set that still held benchmark files. Of master's 8-thread core time, 26% is workers waiting for the slowest in a round and 10% is seats with no open node; 3.1 of 8 cores are busy. A full split at seed 0 shows that those seats are the first tree node (6.1 points) and ramp-up (4.0), and gives, as the mean of files: tree work 30.6, round waiting 24.1, heuristics that hold up the search 17.3, root cuts and LPs 6.7, presolve 6.1, ramp-up 4.7, root strong branching 4.5, restarts 3.7, sync 1.8, later empty seats 0.5. On eight files that looked worse at seed 0, seeds 3 to 8 gave 0.967 (0.886 to 1.055) LP iterations.
- **Decision:** The 2x milestone is met inside the programme, by `8295a31e6`. Its parts are on `master` since 2026-12-24 (`34f328930`), with the node LP kernel off by default because it gives wrong answers on generated models. That build hasn't been timed against upstream, so it carries no 2x claim. The owner's one check on a sample of Mittelmann files is read (`experiments/mini-mittelmann/RULE.md`): `8295a31e6` takes 0.445 (0.339 to 0.586) of upstream's time on 30 files, so the 2x carries over by its rule. Next come the repair of the kernel, a sealed verdict on the repaired build and the full run by Mittelmann's method. A further milestone needs a fresh `speedup wide` against the best upstream build. For planning, 2x means "faster" with a ratio of at most 0.50 over four rounds; the external claim is a run by Mittelmann's method (the owner, 2026-12-22).
- **Reopen if:** Already open. Do not search for a cause of one bad seed: the three seeds read 0.794, 0.754 and 0.637.
- **Links:** [ledger L12](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L12), [ledger L160](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L160), [ledger L203](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L203), [current run](https://ampcode.com/threads/T-01a29a72-1edc-7636-a41c-b7a5c9ea01e9)

### MEAS-02 · Work counts miss the workers that lose the race · Landed

- **Theme:** Measurement
- **Proposed by:** not recorded
- **Cross-examined by:** the coordinator recomputed the RINS counts with the lost heuristic work added
- **Mechanism:** When one worker ends the search, HiGHS drops the other workers' statistics from the last round. Reported nodes and LP iterations are then too low, most of all on neos-885086. Also called: lost statistics, dropped last-round work.
- **Evidence:** For the RINS pair on neos-885086, 8 threads, seeds 0, 1 and 2, LP iterations read 0.046, 0.316 and 0.990 as reported, and 0.023, 0.557 and 0.990 with heuristic work counted. For the conflict-weight change the file reads 0.680 reported and 0.822 with the lost work counted.
- **Decision:** Landed on 2026-12-22 as [`d372ab9ff`](https://github.com/mark-lawrenson/HiGHS/commit/d372ab9ff184251c6262cc8ae14939935d0cfd0f): four separate counters that the search doesn't read, and `bench --diagnostics` prints them. Lost tree work differs between identical runs, so it is a size and not an identity check. In one seed, neos-885086 reported 567,482 LP iterations and discarded 613,014 more. Counts from older builds still leave it out, so give those with and without neos-885086.
- **Reopen if:** The search starts to read the counters, or a build with them takes another path.
- **Links:** [ledger L9](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L9), [ledger L17](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L17), [conflict weight](https://ampcode.com/threads/T-01a29a61-db1b-75b2-84b4-372d444dd757), [heuristic count](https://ampcode.com/threads/T-01a294ca-e8f2-7761-814c-ab50b4498f4c)

### MEAS-03 · Published solver logs: how much of the gap the root closes · Parked

- **Theme:** Measurement
- **Proposed by:** Fable 5.2 (5x roadmap, probe E1)
- **Cross-examined by:** Sol 6.1 ran it and found that the measure does not match the question
- **Mechanism:** Read published HiGHS and COPT logs in aggregate and compare how much of the gap each closes at the root. It would show whether cuts deserve a larger share of the roadmap. Also called: roadmap E1, root-bound closure. No model is run and no file is named.
- **Evidence:** It missed its line of +10 percentage points. The figures are kept private.
- **Decision:** Unresolved. The first printed bound is not a common LP bound before cuts, so this is only a proxy. Do not move the roadmap share of cuts because of it.
- **Reopen if:** Logs with a verified LP bound before cuts become available for both solvers.
- **Links:** [ledger L19](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L19), [ledger L157](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L157), [findings](https://ampcode.com/artifacts/published-log-probes-5fb4f68c-bd60-4c33-85cc-0b33b26b3ac0?version=1)

### MEAS-04 · Speedup verdicts: sequential, fixed rounds and seed noise · Landed

- **Theme:** Measurement
- **Proposed by:** the Research Space chose the fixed-round mode; Opus 5.5 (harness worker) built it
- **Cross-examined by:** the harness worker simulated false positives and power before the reading was chosen
- **Mechanism:** `speedup` times both builds on fresh neighbours of the files. The sequential mode asks for more rounds while the answer is close. The fixed mode sets the rounds first and reads once. `speedup wide` is the verdict on a stack or a milestone: "faster" on the 40 sealed `long-wide` files in fixed rounds, and not "slower" on `bench-t8`, `corpus-bench-t8` and the 19 long files. Also called: `--effect`, `--share`, `--rounds`, `speedup t8`, SURE, seed null, 40-file verdict.
- **Evidence:** A path change must overcome seed noise: for 23 models at 8 threads two standard deviations are 12%, 7% and 5% at one, three and five seeds a side. Simulated on 40 files at 8 threads, a real gain of 20, 15, 10 or 8% shows at least 80% of the time in 2, 2, 6 or 10 rounds with 52% of the pairs in the 20 s bracket, in 2, 3, 8 or 13 with 40%, and in 2, 4, 12 or 20 with 26%, at a noise of sd 0.168 a pair and at the upper end of its interval, 0.229. False "faster" is at most 0.43%. The table before it assumed sd 0.283 and had 2, 3, 8, 14; 2, 4, 11, 18; and 3, 7, 17. At that noise the ten changed cells have about 60 to 67% power. The sequential mode calls a seed change alone "faster" about 4 times in 1,000 at 8 threads. The old table, for 29 files, showed its gains 62 to 74% of the time on today's 19. The 19-file guard catches only large slowdowns: a 30% one 29% of the time at sd 0.283.
- **Decision:** A stack or a milestone needs `speedup wide`; a milestone also needs a fresh draw and the best upstream build. `speedup t8` stays for development. The share comes from a logged run of the baseline against itself on the timing host, before any candidate is timed there. On the sealed files the older, higher counts are set with `--rounds`, because their noise is not measured. Below 8% the fixed mode refuses, so small path changes must be bundled or measured by counts.
- **Reopen if:** The share measured on the timing host is under 26%, its noise or share differs from the orb's, or its A/A control calls a build faster or slower than itself. The owner approved the 40-file verdict on 2026-12-22.
- **Links:** [ledger L160](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L160), [ledger L212](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L212), [ledger L214](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L214), [ledger L254](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L254), [harness](https://ampcode.com/threads/T-01a29371-fd29-755c-aca1-ffcfd52a0cae), [new noise](https://ampcode.com/threads/T-01a29a62-261a-72cf-9ac9-113c657b7895), [rules](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/AGENTS.md)

### MEAS-05 · Landing rule with a placebo for changes that remove cost but move the path · Landed

- **Theme:** Measurement
- **Proposed by:** the HiGHS Research Space
- **Cross-examined by:** its first use, on carried pricing weights, was held before timing
- **Mechanism:** If a change saves cost but also changes the search, compare it with a placebo: the same change plus the old cost, paid and thrown away. Then check the path in counts and guard against the real baseline. Also called: three-part rule, P1 rule.
- **Evidence:** The first placebo matched its change in nodes and LP iterations on 29 of 29 long files at 8 threads. The change itself moves LP work by a third per model at random, so a plain `speedup t8` could not have shown its expected 0.93. The path part used to fail a change if any one model passed a set ratio. Simulated with a limit of 1.15, 19 models and five seeds, that fails a change with no effect 99% of the time. Asking for the model's own interval as well gives 37%, and a second look on fresh seeds about 1%.
- **Decision:** In force in `AGENTS.md`. Since 2026-12-22 a model fails the path part only if its own 95% interval shows the loss, and shows it again on ten fresh seeds. The placebo must be proven to follow the same path first, and all lines are registered before the run. Changes of search strategy still need a "faster" verdict.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L80](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L80), [rules](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/AGENTS.md)

### MEAS-06 · Small-wins pipeline and how results are scored · Landed

- **Theme:** Measurement
- **Proposed by:** Mark asked for it; the coordinator wrote the rules
- **Cross-examined by:** none recorded
- **Mechanism:** A change that keeps answers, nodes and LP iterations lands on gates and on instructions saved, without timing. A change that moves the path sets its kill line first and is timed in a bundle. Also called: identity items, batches, tally, Mittelmann scoring.
- **Evidence:** An identity item needs a whole-solve instruction saving of 0.5%, or 5% of its subsystem, with identity on 50 corpus and 29 long files. Neither build solves 32 of the 67 files of the old broad pool at 8 threads, so counting those as 1 would hide any milestone past about 2x.
- **Decision:** In force. Time-outs count at the limit in the shifted geometric mean, with the solved count beside it. COPT's published figures are the reference, and no benchmark file is run for them.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L73](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L73), [ledger L74](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L74), [pipeline](https://ampcode.com/artifacts/small-wins-pipeline-7dda7067-c2d7-444c-834a-6f771e8ef3f1)

### MEAS-07 · Test files without benchmark or holdout models · Landed

- **Theme:** Measurement
- **Proposed by:** the HiGHS Research Space, enforcing the owner's rule
- **Cross-examined by:** a later Sol audit found that the first list of banned names was incomplete
- **Mechanism:** No battery may hold a model from the MIPLIB benchmark set or Mittelmann's tables, so that no change is fitted to them. New files came from a seeded screen of the MIPLIB collection. Also called: option A, refills, allowed list, `corpus`, `corpus-long`, `corpus-long-wide`.
- **Evidence:** 21 of 50 corpus files and 18 of 29 long files left. The sets are now 50 corpus files, 19 long and 40 long-wide, the last for acceptance only. The full exclusion list has 327 names; the first one had 40.
- **Decision:** On mip-torture main. Verdicts from before 2026-12-20 stand, but they include neighbours of benchmark files, so do not compare their ratios with later ones.
- **Reopen if:** Not needed; landed. Siblings of benchmark files are allowed, holdout families are not.
- **Links:** [ledger L36](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L36), [ledger L91](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L91), [ledger L214](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L214), [ledger L215](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L215), [ledger L218](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L218), [harness](https://ampcode.com/threads/T-01a29371-fd29-755c-aca1-ffcfd52a0cae)

### MEAS-08 · Two build profiles: portable for work, best for headlines · Landed

- **Theme:** Measurement
- **Proposed by:** Mark, through the HiGHS Research Space
- **Cross-examined by:** none recorded
- **Mechanism:** Daily comparisons use portable builds. Headline runs build both sides with the same best flags: x86-64-v3, link-time optimisation, and profile-guided optimisation trained on the same files. Also called: `MT_BUILD_PROFILE=best`, build flags, PGO, LTO.
- **Evidence:** The best build has 10,331 AVX2/FMA instruction hits against 2,785. `speedup` refuses to compare two builds with different profiles. How much faster the best upstream build is has not been measured.
- **Decision:** On mip-torture main. A milestone reports two numbers: fork against upstream with both on the best flags, and best flags against portable for each. PGO trains on 29 corpus files that are in no benchmark set.
- **Reopen if:** Not needed; landed. A new flag list makes a new profile, so results with the old one do not carry over.
- **Links:** [ledger L83](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L83), [ledger L213](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L213), [harness](https://ampcode.com/threads/T-01a29371-fd29-755c-aca1-ffcfd52a0cae)

### MEAS-09 · Tracking panel and a reading for unsolved pairs · Landed

- **Theme:** Measurement
- **Proposed by:** the HiGHS Research Space; Opus 5.5 (harness worker) built it
- **Cross-examined by:** the harness worker ran upstream against itself on three files
- **Mechanism:** Every build is timed on the same fixed texts, so gains of 1% add up visibly. Where neither build solves a file, the panel shows the primal-dual integral and the time to reach the baseline's final gap. Also called: `--panel`, `--track`, `MT_TRACK_GAP`.
- **Evidence:** Upstream against itself at a 5 s limit gave integral ratios of 0.9977, 0.9623 and 1.0007. One pair can thus differ by about 4% from timing alone.
- **Decision:** On mip-torture main, for tracking only. It has no verdict and never decides a landing. A milestone needs fresh draws.
- **Reopen if:** Not needed; landed. The tally restarted when the long set changed, so check the panel's digest before comparing two readings.
- **Links:** [ledger L116](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L116), [ledger L212](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L212), [ledger L215](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L215), [ledger L217](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L217), [harness](https://ampcode.com/threads/T-01a29371-fd29-755c-aca1-ffcfd52a0cae)

### MEAS-10 · Harness faults that made results wrong · Landed

- **Theme:** Measurement
- **Proposed by:** Opus 5.5 (HiPO and harness workers)
- **Cross-examined by:** each fix has a self-test or a control run in the harness
- **Mechanism:** Six repairs: one pinned OpenBLAS for every HiPO build, no run when the baseline worker is missing, skips for upstream simplex bugs in the `lp` battery, replays that keep a recorded iteration limit, and a memorisation check (`bench-fitted`) that can see a fitted solver, with a positive control, and timed MIP texts that keep the symmetry of their file. A seventh fault was in a probe script and not in the harness: HiGHS resets `objective_bound` to infinity for a MIP, so it cannot hand over an optimum. Also called: proof mode, openblas-serial race, baseline-missing, exit 2, bench-fitted-control, class pricing, `neighbour::Classes`.
- **Evidence:** With Debian's single-threaded OpenBLAS, HiPO's parallel tree gave 4 different solutions in 4 runs at 8 threads; with the pinned one, 8 runs were identical. Without `shim-hipo`, `run hipo` reported 27 failures. `bench-fitted` was blind from 10 to 22 December 2026. Repaired, it reads 0.9008 (0.8882 to 0.9125), "faster", on files as they are, and 1.0051 (0.9941 to 1.0168), no difference, on their neighbours. Priced by class, the 7 long files with symmetry keep some in 225 of 280 draws, against 93 before. A remembered solution helps slightly more on the new texts: 0.9733 (0.9116 to 1.0132) in LP iterations, against a line of 0.95. `objective_bound`: mkc1 takes 9,774 nodes and 323,245 LP iterations with it and without it, mod011 1,444 and 131,691 (`adf216d8f`, 1 thread, seed 0, heuristics off).
- **Decision:** On mip-torture main. HiPO timings at 8 threads from before the pin are suspect. No path accepted a corrupted answer. `bench-fitted` covers a solver that knows a model by its costs, bounds and size, not one that knows its rows and columns alone or remembers a solution. Ratios on corpus MIPs from before and after class pricing cannot be pooled. To give the optimum, use `--read_solution_file` with a feasible point on a build with TREE-62, or the user-solution callback, and check that the first log line shows it as BestSol. Without TREE-62 the cutoff of a start is one step too high where the log says `Objective function is integral` (MEAS-16). Affected: the "optimum given" runs of the Opus 5.6 oracle (TREE-01, TREE-13, TREE-51, CUT-35, the 1-thread part of CUT-01, mkc1 in PRE-25). Both arms were treated alike, so the ratios stand for searches with heuristics off. No kill is reopened on this alone.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L103](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L103), [ledger L208](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L208), [ledger L209](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L209), [ledger L210](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L210), [ledger L211](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L211), [ledger L216](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L216), [harness](https://ampcode.com/threads/T-01a29371-fd29-755c-aca1-ffcfd52a0cae), [bench-fitted](https://ampcode.com/threads/T-01a29a62-261a-72cf-9ac9-113c657b7895), [objective_bound](https://ampcode.com/threads/T-01a29c9e-5b7d-75cd-917a-81d01acbeb2e)

### MEAS-11 · Final timing on rented dedicated hardware · Landed

- **Theme:** Measurement
- **Proposed by:** not recorded
- **Cross-examined by:** each batch times upstream or the base against itself
- **Mechanism:** Shared cloud machines are noisy, so verdicts run on a rented server with every job pinned to its own physical cores. Also called: Cherry, batch 1, batch 2, A/A control.
- **Evidence:** Batch 1: upstream against itself 0.9992 (0.9973 to 1.0010) on long models, largest gap on a pair 0.84%, for €1.22. Of its three candidates none was held. In batch 2 the control on long models read 1.0012 (0.9999 to 1.0025).
- **Decision:** In use. A tight control shows that the machine is quiet. It does not show that a change of path is an improvement, because search paths still differ by seed.
- **Reopen if:** Not needed; in use. Renting needs a cost cap and a scheduled deletion.
- **Links:** [ledger L24](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L24), [ledger L38](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L38), [ledger L72](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L72)

### MEAS-12 · Published solver logs: when the final incumbent is found · Killed

- **Theme:** Measurement
- **Proposed by:** Fable 5.2 (5x roadmap, probe A1)
- **Cross-examined by:** Sol 6.1 ran it and widened the interval for log rounding
- **Mechanism:** Compare how late in its run each solver finds its final incumbent, from published HiGHS and COPT logs in aggregate. A large lead for COPT would put more effort on primal heuristics. Also called: roadmap A1. It is not the conflict-weight change A1.
- **Evidence:** It missed its line of +20 percentage points. The figures are kept private.
- **Decision:** Failed its line at the resolution of the logs. It assumes that the logs print every new solution. It says nothing about the quality of incumbents.
- **Reopen if:** Logs with exact solution times are published.
- **Links:** [ledger L18](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L18), [ledger L157](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L157), [findings](https://ampcode.com/artifacts/published-log-probes-5fb4f68c-bd60-4c33-85cc-0b33b26b3ac0?version=1)

### MEAS-13 · Census of model structures in the permitted MIPLIB files · Landed

- **Theme:** Measurement
- **Proposed by:** Opus 5.6 (coordinator), after the owner asked to collect gains on single structures
- **Cross-examined by:** none recorded
- **Mechanism:** Read every permitted file of the MIPLIB 2017 collection and record which structures it holds before and after presolve. It gives each one-structure change its list of real files, and shows which structures are common enough to be worth a cut or a reduction.
- **Evidence:** Worker's figures. 722 files with about 50 counts a file; 650 have counts before and after presolve by `ec781939d`, 72 as given only. Files that hold a structure with a worker after presolve: network 93 (CUT-05), triangles 19 (CUT-37), one machine 13 (CUT-39), edge rows with an odd closed walk 29 (CUT-40), telescoped rows 22 (PRE-26), a weight to raise 38 (PRE-29), small lattice models 8 (PRE-03), mixed blocks 63 (SYM-04). Structures without one, counted at the first LP before HiGHS's own cuts: a violated star cut that no single row gives in 28 files, a cut-set over all commodities in 10, and 8 files whose largest independent part has at most half of the columns. Covers with precedences add something in 5 files, four of them PRE-26's, and covers with cliques in 2 of 60. Four of the 722 files are banned since 2026-12-25 (n9-3, neos-5075914-elvire, rococoC11-011100, toll-like). Without them network has 92 files and triangles 18; the other counts named here stay.
- **Decision:** Worth a brief, in this order: star cuts over rows that share their other part; solving independent blocks apart, which answers the "Reopen if" of PRE-20; cut-sets over all commodities. A count is not a gain: whether HiGHS's own cuts already reach these bounds was not tested. PRE-29's "Reopen if" is not met, because of 18 files that need a tree only mkc has uneven weights in bin-packing rows.
- **Reopen if:** A detector is found to miss or miscount a structure, presolve changes what it leaves, or more files become permitted.
- **Links:** [census](https://ampcode.com/threads/T-01a29d44-abb3-7239-ad28-9fd8553765e3)

### MEAS-14 · Solvers that finish less, and what a gate reaches · Landed

- **Theme:** Measurement
- **Proposed by:** Opus 5.6 (harness audit), asked for by the owner
- **Cross-examined by:** the coordinator (Opus 5.6) read the 13 commits, sent one back for a missed factor line that passed, and set four checks for the refusal
- **Mechanism:** The kernel's tolerances are wider than what HiGHS works to, so a solver can save time inside them. Count how each side finished the pairs both called optimal, and refuse a speedup whose candidate alone finishes less. Also: `reach` counts how far gate cases get into the solver, and `run edge` draws rows missed by 8e-6. Also called: `looser`, `finish`, stops-early, close-costs, tolerance-edge.
- **Evidence:** See the ledger. In samples, about 62% of the runs of `light` solve no LP and none of 3,051 in `wide` branched.
- **Decision:** Landed. A tolerance of 1e-5 is seen by `edge` and hardly by the other gates. The MIP solver of HiGHS ignores `primal_feasibility_tolerance`; use `mip_feasibility_tolerance`.
- **Reopen if:** `looser` names an honest build. Bring the pairs before changing the limit.
- **Links:** [thread](https://ampcode.com/threads/T-01a29d4f-9360-73b2-8cfc-896b509b7fbb)

### MEAS-15 · clang++ with PGO as the best build · Killed

- **Theme:** Measurement
- **Proposed by:** the owner, through the HiGHS Research Space, after a replay of recorded factor solves
- **Cross-examined by:** the coordinator, on the plan and the line
- **Mechanism:** Replace g++ 14.2 by clang++ 19 in the `best` profile, with the same x86-64-v3 flags, no floating-point contraction and the same PGO training. Also called: LLVM, clang PGO, full LTO.
- **Evidence:** Replayed alone, factor solves took 0.946 of g++ v3 time warm with clang++ PGO. Whole solves do not follow: on the 19 long files at 1 thread clang++ took 1.051 (1.030 to 1.072) of `best` with PGO and 1.035 (1.013 to 1.058) with PGO and LTO. The search path is the same, so this compares compilers and not searches. Why the replay's gain is lost was not measured.
- **Decision:** `best` stays on g++. Not timed at 8 threads, by the line set beforehand.
- **Reopen if:** another compiler release, or a profile of whole solves that names the functions clang++ slows down and a build that mixes compilers by file.
- **Links:** [thread](https://ampcode.com/threads/T-01a29fa0-d071-75e6-94a8-fcdf5a31f44c); closest entry MEAS-08

### MEAS-16 · A start gets a cutoff one step too high when the objective is integral · Landed

- **Theme:** Measurement
- **Proposed by:** Opus 5.6 (tree-size diagnosis), from a review of its cut prototype and, apart from that, from the rows of a study
- **Cross-examined by:** the coordinator (Opus 5.6) read the code and repeated p0201
- **Mechanism:** If every objective value is a multiple of some step, HiGHS looks only for points at least one step better than its incumbent. `runSetup` adds a start solution before `checkObjIntegrality()` has found the step. The cutoff is then the value of the start less 1e-6, and nothing sets it again until a better point is found. If the start is optimal none is, so the tree has to raise its bound by up to a whole step more than an ordinary search that holds the optimum. Every run given its optimum with `--read_solution_file` or `setSolution` therefore measured too large a proof tree on the files whose log says `Objective function is integral`. Two probes that wrote the optimum into `upper_limit` left out the step as well. The repair is TREE-62. Also called: proof mode, optimum given, start cutoff, integral objective, `computeNewUpperLimit`.
- **Evidence:** `c61db4b3b` with and without the repair, optimum given, 1 thread, seed 0, heuristics and tree restarts off, 60 s, 142 permitted MIPLIB files chosen without looking at solve times. 78 of them have an integral objective, and both builds solve 46 of those. Each solves one more alone. The fault costs 1.42 times the LP iterations (1.14 to 1.76) and 1.59 times the nodes (1.18 to 2.15, 10 added to each count). On the 16 of the 46 with more than 10 nodes before the repair it costs 2.23 (1.29 to 3.88) and 3.8 (1.9 to 7.6). pigeon-08 is the worst, 438,026 LP iterations against 6,573. Three of these 16 take more with the repair, aligninq the most, 1.49 times. No optimum differs. Of the 69 development files 30 have an integral objective; ab67-40-100, aflow40b, air04, mc7 and noswot are the long ones.
- **Decision:** The repair is on `master` as TREE-62, [`50d4ff859`](https://github.com/mark-lawrenson/HiGHS/commit/50d4ff85903bffda6489dcd9dfaa0e3cd9795142). To give the optimum, use a build with TREE-62 and `--read_solution_file`, or the user-solution callback, whose first call comes after the step is known. A probe that sets `upper_limit` itself must take the value from `computeNewUpperLimit` after `checkObjIntegrality()`. No entry is reopened: none that rests on such runs missed its line narrowly. **Rest on a start file:** CUT-18 (Killed, nodes 1.23 against 0.75; qiu, mine-90-10 and mine-166-5 are not integral, and the fourth file is a benchmark file and was not checked), TREE-38 (Killed, 0.37% against 20%, some of its 23 files integral), SYM-14 (Killed, 2.4% on rout against 5%; rout and enlight8 integral), SYM-15 (Killed, 1.037 against 0.90; integral: noswot 0.920, enlight8 0.885, neos-3075395-nile 1.000, rout 1.370) and SYM-13 (Parked; it met both its lines, 0.734 against 0.90 and 0.844 against 0.95 without noswot, and waits for SYM-04). **Rest on a patched limit without the step:** TREE-54 (Killed, LP iterations 1.044; 4 of its 17 files integral, and which 7 were read is not recorded), PRE-28 (Killed, 1.048; integral: aflow40b 1.11 and noswot 1.09, but the loss that decided is 2.20 on neos-1430701, which is not) and SYM-08 (Killed, 6.9 on neos-1430701; integral: noswot 0.91). In these three the step came in once the search found the optimum itself. **Right cutoff:** PAR-47, PAR-48 and the first step of PAR-50, whose table of cutoffs has the step for noswot, the only integral one of their 11 files. **Quoted beside a decision that rests on ordinary runs:** TREE-13, TREE-10, TREE-29, TREE-52, PAR-12, PAR-28, STR-01 and the reading of SYM-04 over SYM-13. The estimates of what a known optimum is worth (TREE-01, STR-01, the ledger row of TREE-52) are too low, if anything. **Not touched:** the ceiling of HEUR-37, where the point came at the end of the root, PRE-27, and the runs that never had the optimum (MEAS-10).
- **Reopen if:** one of the readings above is needed for its size and not only for its side of the line. Repeat it with the repair in both arms.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), MEAS-10, TREE-62

### MEAS-17 · Many small changes in one factorial experiment · Landed

- **Theme:** Measurement
- **Proposed by:** Opus 5.6 (small-win batch)
- **Cross-examined by:** the coordinator (Opus 5.6) checked that no switch is mixed with a pair of switches, and found that the pairs share columns with each other and with the seeds
- **Mechanism:** Put up to 16 changes behind switches in one binary and give each file 32 runs over 8 seeds, with half of the switches on in every run. Every run then says something about every change, so each is read from 16 runs with it and 16 without. Also called: fractional factorial, resolution IV, rule R7.
- **Evidence:** Rows with known effects are read back, and simulated intervals hold the truth in 95% to 97% of readings. The first use, rule R7, read 12 switches from 896 runs on 28 files in about four hours of one server. The intervals over files are +-2.5% to 5.3%, wider where a switch does much on a few files. Two of eight repairs fell out, and no pair stood out in any of the eight columns. Five seeds a side for each switch over one shared base would have taken 1,820 runs.
- **Decision:** The method is done, from R7 to R10, and its set goes on as part B of the next batch (PAR-58). The coordinator accepted it in place of trials with five seeds a side for each repair, and scored R7 again with its own script. A line of "mean below 1.00" lets a switch that does nothing pass half of the time, so a pass is weak evidence, and the last comparison on fresh seeds has to show the gain. The seven switches that were left read 0.917 (0.832 to 1.010) together on 29 files, where their single figures multiply to 0.881 (R9). On the 2x stack, on other seeds, they read 0.881 (0.816 to 0.951) on 19 files (R10). A diagnostic clock must also be printed at the end of the solve: R7's was printed at the end of a tree search and missed the root after a restart in 42 runs. And it must leave out what the other workers still do after one has ended the solve, because that depends on timing: 90 of the 896 runs had such work. R7d counts up to a worker's first question after that clock, and all 896 runs repeated. Rule R7 has 12 switches: eight repairs, PAR-56, TREE-61 (best-first strong branching) and two settings. Conditions: every switch alone takes the path of its own commit; a pair is read only in a column that no seed uses, and no joint effect is claimed before a two-by-two on fresh seeds; the interval of every switch is reported with the number tested; the chosen set, all on against all off, has to be below 1.00 in LP iterations on unused seeds with no file flagged before anything is timed.
- **Reopen if:** Several small changes to the path are ready together. They then share one factorial experiment by the conditions above.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), PAR-58, PAR-62, CON-28, TREE-08, TREE-64, CUT-56

### MEAS-18 · Ten-minute screen that stops dead ideas · Landed

- **Theme:** Measurement
- **Proposed by:** the owner, through the HiGHS Research Space
- **Cross-examined by:** the coordinator (Opus 5.6), on the design, the lines, the server time and the files shared with TREE-05
- **Mechanism:** Solve neighbours of 26 quick permitted files with and without a change, paired by instance and seed, one thread a solve, on eight processors. Judge by counts that a busy server doesn't move: user instructions, LP iterations and instructions for each LP iteration, as a mean over files. Say "stop" at once for a wrong answer and after any block that leaves no hope of a gain of 5%, and otherwise "worth a registered count". With `--line` a count of the build's own decides. Also called: fast screen, kill-fast screen, `mip-torture screen`, `batteries/screen.toml`. Its registration (sha256 `3e8d36c8…`) calls itself number 16.
- **Evidence:** Held against 28 changes of known effect. At one thread 6 of 7 gains go on, 0 of 3 losses and 2 of 11 changes without an effect; the lines were at least 6, none and at most 4. At eight threads it stops everything: two gains, where the line allowed none, two losses and three without an effect. The five answers that disagree with the ledger repeat on all four rounds. LP-02 reads 0.992 to 1.003 in LP iterations at one thread and 0.953 (0.919 to 0.989) at eight. A screen took 46 to 439 s on b2.
- **Decision:** In use at one thread. At eight the tool refuses to judge without `--line`. "Stop" says nothing about a gain that comes from the parallel search. The test holds no gain that saves LP iterations at one thread, so for such a change only simulated rates stand (HARNESS.md). "Worth a registered count" is a lead and no gain.
- **Reopen if:** (1) CON-01 with CON-04 is read on the stack over the long files: that tells whether eight threads missed it. PAR-56 was read there after the screen, 1.0016 (0.978 to 1.026), so the screen didn't miss a gain on that build. (2) Someone registers a set with large trees, and tests it anew. Three permitted files that aren't in it end on one processor in 42, 59 and 66 s (stack `c61db4b3b`, one solve each, [list](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a)): l2p12, opm2-z7-s8 and dale-cta, with 47,000 to 93,000 nonzeros after presolve and 2,000 to 5,800 nodes. Together they would add about 1,340 processor-seconds to a screen, which has 4,320 and uses up to 3,160.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-d9d3-73bb-82f4-298547ced70e); closest entries MEAS-04, MEAS-14 and MEAS-17

### MEAS-19 · Where 8 threads lose their time on the 2x head · Landed

- **Theme:** Measurement
- **Proposed by:** the HiGHS Research Space, in its request of 2026-12-24
- **Cross-examined by:** nobody outside the thread yet
- **Mechanism:** It is measured on development seeds and carries no claim. Log each round, worker and node of the 8-thread search. Split the time that eight threads are held into work, waits in rounds of 8, rounds of fewer than 8 workers, and the main thread alone. Replay the log with one loss taken out at a time, and compare the tree with that of one thread at the same seed. Counted work runs at another rate on the main thread than on the workers, so the main thread is weighed by a clock. Also called: loss table, 8-thread scaling loss, perfect coordinator, `DEFINITIONS.md`, `lossread.py`, `table.py`, `reweigh.py`, `e418130df`.
- **Evidence:** `8295a31e6`, zero gaps, seeds 5901 to 5903; 16 long files, and in brackets seven large ones. **A coordinator without waits, idle seats or extra tree work would leave 0.516 (0.421 to 0.633) of the critical path [0.634 (0.458 to 0.877)].** The main thread alone takes 0.250 of the thread time [0.335], rounds of fewer than 8 workers 0.255 [0.132] and waits in rounds of 8 0.099 [0.120]. News that comes late costs 0.016 of the path [0.015], and discarded work is 0. Eight threads do 1.313 (1.023 to 1.685) times the tree work of one [1.370 (0.671 to 2.796)] and 1.116 (0.882 to 1.413) times its LP iterations. A queued node costs 17 times another node, mostly for its cut rounds. At the price of a sibling 0.757 (0.679 to 0.843) of the path would be left [0.780].
- **Decision:** It serves to choose what to build, and nothing passes or fails by it. The largest losses are the time in which one thread works alone, the first rounds of a tree and its growth. Replays on these logs ended PAR-71 and CUT-68. The growth was looked for in the conflict scores (CON-25, CON-32) and in a start that knows too little (TREE-76), and neither explains it.
- **Reopen if:** The 2x stack changes how rounds, node cuts or the root work. Then run the same readers on it, on fresh seeds.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d80b-7147-ac03-73c78a720d29), CON-25, CON-32, CUT-68, PAR-49, PAR-51, PAR-57, PAR-64, PAR-71, TREE-76

### MEAS-20 · What eight real threads pay in cycles for the work of eight simulated workers · Killed

- **Theme:** Measurement
- **Proposed by:** Fable 5.2 (5x gap thread), for the Space's request of 2026-12-24
- **Cross-examined by:** the coordinator ran the samples on t1 and recomputed the reading from the table; it has not rerun the split by function and line. The kernel thread had tried one record a position before (LP-86) and read 0.8% more cycles in a one-thread replay. The next-wave kernel thread (Opus 5.6) read the same samples again with the published scripts and got the update's share of all 14 files to three decimals; the coordinator read its split of the update against this entry
- **Mechanism:** Gains estimated on simulated workers keep about half on real threads (LP-64, PAR-57, PAR-01), and nobody had counted what eight workers lose in user mode to one shared cache and two memory channels. Run the same search twice, eight workers on eight threads and eight simulated workers on one, without the early round end and the lanes, which simulated workers can't have. Sample cycles, instructions and cache misses with `perf` in user mode and put each sample in a bucket by the chain of inlined calls at its address, so that a thread that spins is not work. The tax of a file is work cycles after the root, real over simulated. The brief that followed: one 64-byte record for each basic position of the node LP kernel, in place of eight vectors, for the update after a pivot. Also called: count 2, memory tax, real against simulated workers, `count2.py`, `classify.py`, `groups.py`, c2-kit.
- **Evidence:** `8295a31e6` with the node LP kernel on, t1 (Ryzen 7 7700), one solve at a time, seed 631, 10 large files and 4 controls picked on b1 by a registered rule. All 14 take the same path in both arms and read 0.992 to 1.001 of the instructions. **Large files 1.221 (1.008 to 1.922), median 1.160; controls 1.139 (1.020 to 1.335).** Two files reach 1.40, rmatr200-p10 at 1.507 and neos-4306827-ravan at 1.922; without ravan the other nine read 1.161. Read after the verdict from the same samples: the node LP kernel holds 0.54 to 0.99 of the extra cycles on 12 files. L2 misses are the same in both arms and each costs 1 to 38 cycles more on real threads, 90 on ravan, where there are also 1.22 times as many. The tax goes with the rows of the presolved model (rank correlation 0.74 over 14 files) and not with its nonzeros (0.02). The kernel's update of the basic positions after a pivot holds 0.37 of the tree's work cycles on rmatr200-p10 and 0.41 on neos-885086, with 183 L2 misses per 1000 cycles on its lines, and 0.08 or less on nine files. With the whole tax gone the tree rounds are 1.22 times as fast and the solve 1.09 times at most; with that update free of charge, 1.05 times at most. **The update by source line, read on 25 December from the same samples** (shares of the tree's work cycles on eight real threads):

  | File | One basic position after the other | Sum over a slack row | Counting and zeroing |
  | --- | ---: | ---: | ---: |
  | rmatr200-p10 | 0.251 | 0.089 | 0.043 |
  | neos-885086 | 0.117 | 0.282 | 0.018 |
  | iis-hc-cov | 0.193 | 0.003 | 0.041 |

  The first column is what reads and writes the eight vectors, and a record changes nothing else. The sum (`HighsNodeLp.h` line 2283) reads a row of the matrix, the position of each column and the solution vector. On neos-885086 the first column has the same share on simulated workers, 0.119, so it holds about 11% of the cycles that real threads add there. The sum holds about 37% of them. The cycles event isn't precise: a sample can land a line or two late, on a neighbouring line. The three columns can add up to a little more than the update's 0.37, 0.41 and 0.21, because samples in `std::max` now belong to the line that calls it.
- **Decision:** The measurement stands. **The record is killed on paper**, by the test that this entry set for it: at least 12% fewer of the tree's work cycles on both rmatr200-p10 and neos-885086. On neos-885086 a record that made its part free would save 11.7%, and it still has to do the arithmetic. So the count of reach that was to come first didn't run. No build was made and no candidate file was solved. The patch would also have sped up code that `master` has off by default since the kernel's wrong answers on generated models. The tax with the kernel off hasn't been measured. It is no track to 5x.
- **Reopen if:** Somebody has another change, one that also makes the sum over a slack row cheaper. That is a lead and not a plan: the sum holds 0.282 on neos-885086 and 0.089 on rmatr200-p10, and at most 0.045 on the other twelve files. It needs its own proposal, with a count of reach before any build.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a6ed-d545-77c5-b6e1-35c00491dc56), [the split by line](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758), LP-64, LP-86, LP-88, MEAS-19, PAR-45, CUT-23, PAR-57, PAR-01

### MEAS-21 · Does a tree node get dearer through a run on hard files · Killed

- **Theme:** Measurement
- **Proposed by:** Fable 5.2 (5x gap thread), for the Space's request of 2026-12-24
- **Cross-examined by:** the coordinator reviewed the rule before the run, recomputed the median from the table of growths and set the status. The growths themselves were recounted from the logs only inside the thread, without the reader's code, on nine runs and with the same result
- **Mechanism:** The sealed verdict loses most where neither build finishes. If the counted work of a node grew through such a run, the cost that holds the growth would be a track: a pool that fills, an LP that gains rows, a queue that gets dear. Log every node of an 8-thread search with the units of each of the 16 costs of the work clock, put the nodes in the order of the search, and read the mean work of a node in the last three tenths over that in the first three tenths, outside the heuristics. No time is taken from it. Also called: count 1, node cost through a run, growth, tail track, `read1.py`, `c1-units`, `0ae2b215e`.
- **Evidence:** `0ae2b215e`: the node log `e418130df` on the 2x head `8295a31e6`, with the node LP kernel on, and one commit that writes the units. It keeps the path on n7-3 and g200x740 and, to a limit of 500 nodes, on 11 of the 16 files; the other 5 were stopped by the clock and not compared. b1, 8 threads, 16 files that an older build didn't finish in 900 s at one thread, 300 s at seed 631 and the first 8 again at seed 632. **Median growth 0.964 over the 12 files read (0.491 to 2.190). At least 2.0 on one, neos-3209519-ruhr at 2.190, where the top cost holds 0.497 of the rise.** Six read under 1 and three at 1.3 or more. Three files have under 1,000 nodes, and one run died at the 16 GB limit; the reader as registered read that run as well and printed 0.898 over 13. Of three runs of 1,500 s one died, physiciansched5-3 reads 1.587 (0.765 in 300 s) and neos-4165869-wannon 0.741 (1.029). Control, 11 of the 19 long files: median 1.121 (0.540 to 1.696). CPU per unit of counted work, late over early, has a median of 0.905 (0.481 to 1.957), so the clock hides no cost that grows, unless on proteindesign121pgb11p9 at 1.957; b1's fast and slow cores can shift that ratio. Read after the verdict: where a node gets dearer it takes about twice the LP iterations late (ruhr, neos-5076235-embley, cmflsp40-24-10-7).
- **Decision:** Closed by its line, a median under 1.3. The prediction of about 1.4 was too high. On these 12 files, in their first 300 s, nodes mostly don't get dearer as the run goes on. For them, in that window, the tail is a matter of the size of the tree or of a node that is dear from the start, as the rule said this entry would say, and no track follows from growth. The two runs of 1,500 s differ, 1.587 and 0.741, so the count says little about longer runs. The files were chosen for being hard, and each has one or two seeds.
- **Reopen if:** Runs of an hour or more on files that nobody finishes show growth of at least 2.0 on a third of them, with one cost holding half of it on half of those. The one sign of that here is physiciansched5-3, which rose from 0.765 to 1.587 between 300 s and 1,500 s.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a6ed-d545-77c5-b6e1-35c00491dc56), MEAS-19, PAR-54, PAR-64, PAR-47, CUT-04, CON-03, CON-11

### MEAS-23 · The MIPFEAS score from our own logs · Parked

- **Theme:** Measurement
- **Proposed by:** Claude (thread "good plans quickly")
- **Cross-examined by:** the coordinator accepted the page
- **Mechanism:** P(T), the mean penalty over T seconds as Mittelmann's feasibility page has it, split into the wait for a first solution and the gap after it. For tracking only: no verdict, round or exit code reads it.
- **Evidence:** The formula gives the published score on all 1,398 traces of six open-source solvers. HiGHS 1.16.0 scores 0.0336, and 0.0126 for the wait alone.
- **Decision:** The change to `bench --track` waits for the build freeze.
- **Reopen if:** The freeze is over.
- **Links:** https://ampcode.com/artifacts/good-plans-quickly-98b02deb-f33a-44f6-99f1-c49c383a3fb2

### MEAS-24 · Gates for numbers far apart, and why the faults of December got through · Landed

- **Theme:** Measurement
- **Proposed by:** the owner, through the HiGHS Research Space; Opus 5.6 (harness gaps) built it on the generators and models of the fault hunts
- **Cross-examined by:** the coordinator, who read the families, the skip rule and the logs
- **Mechanism:** Draw the numbers that the other families leave out: ranges up to 1e17, and to 9e19 in `extremes-heavy`, rows that are a multiple of another but for a residue, terms at the size presolve drops, probing through a row that may be dropped, chains that reach 1e300, and equations whose coefficients multiply in presolve beside large terms. `extremes` skips nothing, `regressions` skips what upstream gets as wrong, and both run on a portable and an x86-64-v3 build at every landing. `extremes-heavy` and `hunts` run before a freeze. A missing answer that upstream has in a tenth of the time fails `light`, `light-t8`, `wide` and `edge`. Two dead or hung solves are no longer the same in `work`. Also called: wide-range, widest-range, near-multiple, tiny-term, probed-link, long-chain, product-chain, v3 profile, MT_BUILD_PROFILE=v3.
- **Evidence:** See the ledger and the table under "Numbers far apart" in HARNESS.md. But for a few big-M values every gate drew coefficients between -9 and 9, and none a number above 1e8. The row-sum fault was upstream's as well, so a comparison with upstream alone would have excused it. Drawing the hunts' own models hit too rarely for a gate of two minutes, hence families aimed at one mechanism each. `product-chain` comes from the hunt's generator of 27 wrong models, narrowed to the draws that 25 of them shared. While its range was tuned it found two wrong answers of the trial head `1d225a5e6` that 1.16.1 and `cab5057b5` get right: `e060c55a` and `dd0e440a`.
- **Decision:** Landed with the coordinator's review. The node LP kernel is off by default and not covered: with it on at `cab5057b5`, 330 cases of `big-m`, `multi-knapsack` and others had no wrong answer, and `near-multiple` had 25 in 2,885, against 26 in 3,022 with it off. Its check stays the exact one of the kernel hunt, inside the solver, until it is on by default and every gate runs it.
- **Reopen if:** `regressions` skips nothing in a family any more: move the family to `extremes`. Or a wrong answer lands that none of the families draws. Or the fork gets `wrong-false-infeasible-f7f8531d` right: take the cap off `wide-range`.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ad30-256c-7519-b509-d188474f8d9e), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f); closest entries MEAS-10, MEAS-14, PRE-11
