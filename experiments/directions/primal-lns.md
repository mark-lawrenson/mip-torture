# Primal/LNS

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### HEUR-01 · RINS fixes columns by the tree node's LP · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Neon (Programme A gap hunt)
- **Cross-examined by:** Opus 5.5 checked the code claim and counted exposure; the coordinator recomputed the figures of the Opus 5.6 screen
- **Mechanism:** RINS compares the incumbent with its own global LP, not with the LP of the node it was called from. The change uses the node's LP and adds a missing propagation step in the fractional loop. Also called: N7, the N7 pair, Wave 2 N7, `relaxationsol` against `currlpsol`, rinsN, rinsP.
- **Evidence:** Exposure: 6.3% of the fixings disagree with the node LP. Pair, 19 long files, seeds 0-2, 8 threads: LP iterations 0.945 (0.802 to 1.048), but 1.018 without neos-885086. Node LP alone, same runs: 0.947 (0.804 to 1.052), but 1.020 without that file; by seed 0.892, 0.940 and 1.012. neos-885086 reads 0.046, 0.316 and 0.990 as reported, and 0.557 on seed 1 with lost heuristic work counted. Propagation alone: 1.001.
- **Decision:** Killed, both the pair and the node LP half. Each met 0.96 overall and missed 1.00 without the best file, so neither gets seeds 3-5. The line was not blind: most of seed 0 had been seen.
- **Reopen if:** A rule fixed in advance picks the models that gain, and it holds on unseen seeds. More seeds of the same change are not enough.
- **Links:** [ledger L9](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L9), [screen](https://ampcode.com/threads/T-01a29a58-0e6e-727e-b997-06f445998c6d), [diagnostic](https://ampcode.com/threads/T-01a299f4-4b6c-743e-a839-99b162c1bbc0), [brief](https://ampcode.com/artifacts/programme-a-briefs-n7-n9-84ec934d-ab19-4009-8fde-b4b5f69212fa?version=1)

### HEUR-02 · Repaired Feasibility Jump, objective-aware and seeded from the root LP · Parked

- **Theme:** Primal/LNS
- **Proposed by:** Neon (Programme A gap hunt)
- **Cross-examined by:** Opus 5.6 confirmed the code defect, rebuilt the brief's version and removed its parts one at a time
- **Mechanism:** After Feasibility Jump raises the weight of the objective it forgets to refresh its list of good moves, so it picks columns at random. The repair makes jumps aware of the objective, takes a good move after the bump, and adds a second jump from the rounded root LP. Also called: N8, `updateGoodMoves`, fj15 (fj31 adds cost scaling, which did nothing).
- **Evidence:** LP iterations on the critical path, 8 threads, seeds 0-5: 1.003 (0.980 to 1.027) on 18 long files without neos-885086, 0.990 (0.957 to 1.023) on 13 corpus files. It ends neos-885086 at one node on 10 of 10 seeds. Its "Reopen if" was met on 2026-12-23 by such files outside the development set. The repaired jump, rebuilt from the brief, was tried on 8 of them at seeds 0 and 1, 1 thread, 60 s: it needs at most half of the default's LP iterations at both seeds on neos-1223462 alone (0.16 and 0.37), also with 16 times the effort. The line was two files. (Worker's figures, [tree-size diagnosis](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), not rescored.)
- **Decision:** Parked as a fix that one model needs. It is neutral elsewhere on average, though g200x740 read 1.146 (1.030 to 1.275). A gain on a second model could not be tested: none of the 26 energy files has an optimal root bound and a late incumbent on master. Two seen files do: the repair changes nothing on neos-3703351-marne and reads 0.849 (0.692 to 1.043) on lectsched-4-obj.
- **Reopen if:** An allowed model outside the development set has its root bound at the optimum while master spends most of the solve finding the point.
- **Links:** [screen](https://ampcode.com/threads/T-01a29a62-6367-7525-a303-0d083b472d37), [proposal](https://ampcode.com/threads/T-01a2989f-2295-7433-81f0-4f0e960b1792), [brief](https://ampcode.com/artifacts/programme-a-briefs-n7-n9-84ec934d-ab19-4009-8fde-b4b5f69212fa?version=1)

### HEUR-03 · Stop heuristic calls that do not pay · Killed

- **Theme:** Primal/LNS
- **Proposed by:** not recorded (coordination assigned the count)
- **Cross-examined by:** Opus 5.5 started the count, Sol 6.1 finished it and corrected the logging; Opus 5.6 now measures what each call saves
- **Mechanism:** Find how much heuristic time was useless in hindsight, then stop such calls early. Also called: heuristic waste, whole-solve yield count, roadmap A3 (stop sub-MIPs once the final incumbent is held).
- **Evidence:** 57 runs, seeds 0-2, 8 threads: hindsight waste is 757.033 s of 6,545.8 process CPU s, or 11.5652%. RINS supplies 10.4648 points and RENS 0.7008. One file, neos-885086, supplies about 77%; without it the figure is 4.1352%. Six other files exceed 5% of their own CPU on every seed.
- **Decision:** The count passed its 5% screen with a warning about concentration. That was hindsight, which knows which calls failed. Killed: a policy that uses only what is known when a call starts was worth 1.6% in STR-04, against its 5% line.
- **Reopen if:** A new signal, known when the call starts, separates useful calls from useless ones on files other than neos-885086.
- **Links:** [ledger L17](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L17), [count](https://ampcode.com/threads/T-01a294ca-e8f2-7761-814c-ab50b4498f4c), [scheduler](https://ampcode.com/threads/T-01a29acf-a754-747d-af47-c9b876a34ece)

### HEUR-04 · At most one nested RENS or RINS inside a sub-MIP · Landed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.5 (Track 1 worker), from a trace of nexp-150-20-8-5
- **Cross-examined by:** the coordinator (Opus 5.5) made it a separate item; Sol 6.1 ran the dedicated timing; Opus 5.6 counted whether its reason holds
- **Mechanism:** Inside a sub-MIP, RENS and RINS often start another sub-MIP that returns nothing. The guard allows one nested launch and then dives. Its stated reason is that a later launch is usually the earlier one again. **That doesn't hold. What the guard does save is cost** (the count of 2026-12-24 below). Also called: nesting guard, Track 1 guard, `6607f8069`, `b13841f90`, `9c3c06e25`, `a6a3bbb55`, and just "Track 1" in the stack.
- **Evidence:** On master's own path, 58 of the first 118 sub-MIPs of one nexp run were nested launches without improvement. Alone, at 1 thread: nexp 1.012 over 5 seeds and pooled long LP iterations 0.972. Dedicated `speedup t8`: corpus 0.9799 (0.9575 to 0.9993), long 0.9946 (0.9543 to 1.0318), with 5 comparable pairs. **Count of its reason, 2026-12-24:** the 19 long files at seed 0, 8 threads, at most 60 s, without and with the guard; ten files have enough calls. *Repeats:* 13% of the later launches have the fixings of an earlier one in the same sub-MIP. *Cost:* the guard's dives take 0.358 of the LP iterations that the later launches take, per sub-MIP of the main MIP. *Gain:* 8.3% of the launches with new fixings improve the sub-MIP's point, against 4.0% of the dives. Over all later launches, repeats included, it is 8.2%, or 26 of 613 pooled, against 12 of 410 dives. One file carries most of that: on ran13x13 0.56 of the launches improve, and without it launches improve 3.0% of the time and dives 3.8%. **Tail check, 2026-12-25: no file fails.** 41 permitted hard files, `a4c26e36e` with the guard against `e7a78f746` without it, 8 threads, 300 s, seeds 7101 to 7103 and two more where the guard had more bad solves. Each side finishes 43 of its 123 solves of the first three seeds. The guard has more bad solves on two files, both by points more than 1% off the best known one: rmatr200-p20 with 2 of 5 against 0, and proteindesign121pgb11p9 with 2 of 5 against 1. A flag takes at least three more of five, so neither was run again. *Best values read again on 2026-12-26:* one of the 41 is wrong, neos-4232544-orira, and it changes no count, because no solve found a point there. *Not registered, seen after the reading:* where the two points of a pair of the first three seeds differ by more than 1e-5, the guard's is the worse one in 16 of 20 pairs, on nine files.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`b5bcd67f6`](https://github.com/mark-lawrenson/HiGHS/commit/b5bcd67f648851845a1a92c36a74996a07e41386). Alone it had been parked: the fast guards passed and the long models showed no gain. The count had three lines, and a change to the guard needed all of them: under 50% repeats (held), dives that cost more than the launches (missed), and launches with new fixings that improve more often than dives (held). So nothing is proposed, and the guard stays as it is. One seed on 19 files is a lead and no verdict. The tail check that a change to sub-MIPs needs was run afterwards, on 2026-12-25, and passes.
- **Reopen if:** A permitted file stops finishing because of it. A change to it needs a line of its own and fresh seeds on permitted files.
- **Links:** [ledger L24](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L24), [ledger L79](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L79), [stack](https://ampcode.com/threads/T-01a29aa5-cefd-7630-9083-dae4a32af85b), [Track 1](https://ampcode.com/threads/T-01a29036-c4b2-7218-bff3-630e622cafeb), [count](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), [tail check](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350)

### HEUR-05 · Smaller node and leaf limits for sub-MIPs at depth 1 · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.5 (Track 1 worker)
- **Cross-examined by:** Fable 5.2 supplied two kill lines; the coordinator replaced one line after seed 0 had been read
- **Mechanism:** Sub-MIPs nested three deep give more improvements per LP iteration than the levels above them. The rule gives a depth-1 sub-MIP a quarter of master's node and leaf limits, so the chain gets cheaper. Also called: rule N, N1, N2 (depth 2), N1r (repair), nested effort rule. It is not Neon's N1 or N2.
- **Evidence:** Counts at 1 thread, seeds 0-2, 28 files. N1: total LP iterations 0.840, carried improvements 226 against 219, work to the 0.1% target 0.859, but ran13x13 seed 2 at 4.99. N2: 4.82 improvements per 1e5 LP iterations against 4.84. Count at 8 threads, 19 long files, seeds 0-2: with HEUR-04, 21.2% of the time that holds up the search comes after a depth-1 sub-MIP passes a quarter of its limits (22.4% without neos-3703351-marne), and 22.1% on master. That time is 3.0% of capacity.
- **Decision:** Killed. The count missed its line of 30% with HEUR-04 in the build, so N1 (`1dc62a1f8`) was not rebased or timed at 8 threads. Its 1-thread counts stand. N2 failed its count, and N1r was rejected by construction, because its extension never fires.
- **Reopen if:** On another set of files, at least 30% of the time that holds up the search comes after a depth-1 sub-MIP passes a quarter of its limits. More seeds on these files are not enough.
- **Links:** [ledger L149](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L149), [ledger L150](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L150), [ledger L152](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L152), [ledger L29](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L29), [Track 1](https://ampcode.com/threads/T-01a29036-c4b2-7218-bff3-630e622cafeb), [Track 1 successor](https://ampcode.com/threads/T-01a294cc-5458-7451-a0ba-9cc63e50bdf7)

### HEUR-06 · Track 1 primal engine: LP budgets for sub-MIPs and a bandit over neighbourhoods · Parked

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (5x roadmap, track 1)
- **Cross-examined by:** Fable 5.2 set the band rule and read the results; the dedicated batch timed the core
- **Mechanism:** The engine used a bandit to choose between RINS, mutation, crossover and local branching, and ran 1-opt on new incumbents. The core that remains caps LP work per sub-MIP and skips the analytic centre inside sub-MIPs. Also called: `mip_primal_engine`, `mip_primal_engine_arms`, primal ledger, `2ba04c4f8`.
- **Evidence:** Full engine: LP iterations to an incumbent within 0.1% read 0.885 (0.817 to 0.957) over 300 pairs. Core at 1 thread: 0.971 ±3.6% over 176 pairs; dedicated long 0.9429 (0.8344 to 1.0586). At 8 threads: long 0.968 (0.858 to 1.126).
- **Decision:** The engine missed the line for continuing, so the bandit, the chain on new incumbents and guided plunging went behind an option that is off by default. Neither `speedup` was held for the core. An ablation put the whole energy gain on skipping the analytic centre (see HEUR-13); the budgets alone read 1.014.
- **Reopen if:** The heuristic scheduler needs its parts, or an arm brings the final incumbent at half of today's work.
- **Links:** [ledger L159](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L159), [ledger L182](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L182), [ledger L325](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L325), [ledger L72](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L72), [Track 1](https://ampcode.com/threads/T-01a29036-c4b2-7218-bff3-630e622cafeb), [roadmap](https://ampcode.com/artifacts/5-mip-algorithm-roadmap-03b62cca-80f7-4b72-a9c1-a53ae63a3806)

### HEUR-07 · Faster Feasibility Jump inner loop, same path · Landed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.5 (Profiler worker)
- **Cross-examined by:** Sol 6.1 took over the identity check and found that empty prefixes had been counted as matches
- **Mechanism:** Compute a constraint's score once per move and not once per neighbour, and drop a temporary vector in `updateValue`. Also called: P23, post-swap identity, `2ecf050dc`.
- **Evidence:** The function is 2.90% of pooled instructions on the profile set. The change reads 0.9933461 of pooled instructions. Light and wide passed 177,127 cases with 0 failures. Identity: 73 of 74 pairs qualify at 1 thread and 59 of 74 at 8 threads, with no difference in any qualified pair.
- **Decision:** Reopened on 2026-12-22. On 2026-12-23 it is in the batch of same-path savings, `5576d6101` on `c64f0a3de`, which met its lines and landed that day as part of [`50d4ff859`](https://github.com/mark-lawrenson/HiGHS/commit/50d4ff85903bffda6489dcd9dfaa0e3cd9795142). There the set of nine commits takes 0.949 of the instructions of `ba6844b28` on the 19 long files, on the same paths. The batch counts 0.950178 of master's instructions on 12 files and keeps the paths of all 95 allowed files at 1 and 8 threads, both read on `43b7b8e45`; on `c64f0a3de` the paths of the 19 long files are the same too. No gate failed and no battery was "slower". On the stack with the kernel of LP-64 the batch counts only 0.995 (rule R1). It has no fresh figure of its own. The identity check is finished inside the batch and not for this change alone: on `2c8e54013` all 95 files, the heavy energy files included, had something to compare at 1 and 8 threads, and none differed. Before that: Held, not disproved. The remaining pairs are heavy energy files whose capped runs produced nothing to compare, and the quota stop ended the recovery.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L29](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L29), [Track 1 successor](https://ampcode.com/threads/T-01a294cc-5458-7451-a0ba-9cc63e50bdf7), [Profiler](https://ampcode.com/threads/T-01a2932c-097a-7533-8278-c7ee910697fa), [same-path batch](https://ampcode.com/threads/T-01a29d44-bbfb-71d3-9a2a-85852586aad7)

### HEUR-08 · Use restarted roots for LNS jobs and helpers · Parked

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Opus 5.5 counted it
- **Mechanism:** After a restart the solver runs a root again, this time with an incumbent and with most cores idle. LNS jobs or parallel kernels could use that time. Also called: brief 19.
- **Evidence:** Restarted roots take 4.61% of wall on the long files and 3.40% on the energy files, with about 1 runnable thread. The kill line was under 3% of wall or more than 4 runnable threads.
- **Decision:** The count did not kill it, but nothing was built. Its most direct use has failed since: idle LNS v3 opened its window at every restarted root (HEUR-14).
- **Reopen if:** A heuristic is found that pays at a root with an incumbent, or parallel LP kernels can use the window.
- **Links:** [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54), [count](https://ampcode.com/threads/T-01a292df-8758-72e2-a8e0-e1b6e073004c), [brief](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### HEUR-09 · Do not lower the fixing rate after a sub-MIP that only the cutoff emptied · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Neon (Programme A gap hunt)
- **Cross-examined by:** Opus 5.5 counted the cases; Opus 5.6 found that the cutoff labels in that count are unreliable
- **Mechanism:** When a sub-MIP ends infeasible, the next one fixes fewer columns. But it often ends infeasible only because nothing beats the incumbent, which says nothing about the fixings. Also called: N7 fixing-rate controller, `determineTargetFixingRate`, cutoff-poisoned rate.
- **Evidence:** 19 long files, one seed, 15 s, 8 threads: 692 of 1,898 sub-MIPs ended infeasible. Only 37 were proven to come from the cutoff, which gives 3.1% and would kill the idea. Another 604 were unclassified; counting them gave 34.9%. Full solves, same files, seed 0, 8 threads, each infeasible sub-MIP solved again without the cutoff: of 2,865 sub-MIPs 991 ended infeasible, 534 only because of the cutoff, 451 without it too and 6 undecided. That is 18.6% of all sub-MIPs. aflow40b and noswot supply 465 of the 534.
- **Decision:** Killed by the brief's line: the cutoff cases plus stops with no solution had to reach 25% of sub-MIPs. The stops were not counted in the full solves; at the earlier rate of 21 in 1,898 the sum is about 19.7%.
- **Reopen if:** A class of models shows a much larger share. Then a new rule for the rate needs its own screen.
- **Links:** [diagnostic](https://ampcode.com/threads/T-01a299f4-4b6c-743e-a839-99b162c1bbc0), [N7 screen](https://ampcode.com/threads/T-01a29a58-0e6e-727e-b997-06f445998c6d), [brief](https://ampcode.com/artifacts/programme-a-briefs-n7-n9-84ec934d-ab19-4009-8fde-b4b5f69212fa?version=1)

### HEUR-10 · Feasibility Jump and the feasibility pump stop at the time limit · Landed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.5 (time-limit worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Feasibility Jump's progress callback also checks the limits, and the pump checks before each round and every 1024 columns. Upstream 1.16.1 has both gaps. An earlier fix, `6c3891e`, made central rounding and the analytic-centre solve at the root obey the limit.
- **Evidence:** At a 3 s limit and 1 thread, an energy model stops at 3.43 s instead of 5.06 s, and `neos-3988577-wolgan` at 3.18 s instead of 4.22 s. With no limit hit, paths are identical on all 29 long models at 1 and 8 threads.
- **Decision:** Landed as a correctness fix, with no speed claim. The five gates were clean. It was also ported to Rust.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L240](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L240), [ledger L241](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L241), [ledger L242](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L242), [`d1febfb`](https://github.com/mark-lawrenson/HiGHS/commit/d1febfb), [fix](https://ampcode.com/threads/T-01a2894d-70f2-7798-b1cb-7967087e4c19)

### HEUR-11 · Limit how many workers run RINS at once · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Neon (algorithm briefs)
- **Cross-examined by:** a second Neon thread ran the count
- **Mechanism:** At 8 threads several workers may start RINS in the same round. Allow one slot for RINS, or two before the first incumbent. Also called: Brief B, B1, B2, heuristic stampede gating.
- **Evidence:** 57 runs, 19 long files, seeds 0-2, 8 threads: heuristic LP iterations fell to 0.5306, but total LP iterations read 1.0163 and nodes 1.0558.
- **Decision:** B1 failed both kill lines (LP iterations above 0.96, nodes above 1.05). B2, which skips further RINS calls, was not run, because it could only delay incumbents more. The kill list names B2 as killed, but it has no measurement.
- **Reopen if:** The heuristic scheduler in the Structural theme finds calls that never pay.
- **Links:** [count](https://ampcode.com/threads/T-01a296ee-e0bf-7574-b29e-84079b6ca2cf), [brief](https://ampcode.com/threads/T-01a2954f-8f60-74aa-9cd1-afa79354d4bf)

### HEUR-12 · Proximity search and local branching at the root · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (combinations and repairs oracle) as brief 15; Neon again as N9
- **Cross-examined by:** Opus 5.5 screened brief 15; Opus 5.6 screened N9 and redid its first runs after a memory bug
- **Mechanism:** Search near the incumbent without choosing which columns to fix. Proximity search minimises the distance under a cutoff, and local branching limits the distance with one row. Also called: brief 15, proximity jobs, N9, soft-fixing LNS.
- **Evidence:** Brief 15, in its best case, passed on 2 of 11 models against a line of 6 and cost a median 5.1 times the base work. N9, 8 threads, seeds 0-2, critical-path LP iterations: local branching 1.056 (0.952 to 1.171) over 54 pairs, proximity 1.264 (1.051 to 1.522) over 53. With that work free: 0.939 (0.859 to 1.026) and 1.002 (0.939 to 1.068).
- **Decision:** Killed as built, against a line of 0.94. Running root sub-MIPs in parallel, the third part of N9, had a ceiling of 1.5% of wall against a 4% line and was not built. Better root solutions did not shorten the solve.
- **Reopen if:** Local branching becomes far cheaper, since it reads 0.939 when its own work is free. Idle cores would not rescue proximity search, as the free case shows.
- **Links:** [N9 screen](https://ampcode.com/threads/T-01a29a62-6367-7525-a303-0d083b472d37), [brief 15 screen](https://ampcode.com/threads/T-01a29036-c4b2-7218-bff3-630e622cafeb), [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54), [brief 15](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### HEUR-13 · No analytic centre inside sub-MIPs · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.5 (Track 1 worker)
- **Cross-examined by:** Opus 5.5 (Tuning worker) tested the wider version, with the centre off everywhere
- **Mechanism:** The interior-point solve that finds the analytic centre costs a lot on energy models, so skip it inside sub-MIPs. Also called: noac, AC-off, `a4a05dd45`, `ce9000a6d`, `mip_find_analytic_centre=false`.
- **Evidence:** In the Track 1 ablation the centre gave the whole energy gain, 0.869. But nexp-150-20-8-5 read 1.515 over 5 seeds at 1 thread, and 1.552 over 4 seeds with the nesting guard. The global version read 1.014 on small corpus models and 0.900 (0.774 to 1.039) on long ones, at 1 thread.
- **Decision:** Rejected. Without the centre, nexp's sub-MIPs return worse early incumbents and the tree grows. No measured, deterministic signal separates nexp from the energy models.
- **Reopen if:** A deterministic cost proxy, such as the parent's interior-point iterations times LP nonzeros, is registered first and then holds on files other than these.
- **Links:** [ledger L79](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L79), [ledger L182](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L182), [Track 1](https://ampcode.com/threads/T-01a29036-c4b2-7218-bff3-630e622cafeb), [Tuning](https://ampcode.com/threads/T-01a2932d-20b4-7065-a60e-c159c655c670)

### HEUR-14 · LNS jobs on idle cores beside the tree search · Killed

- **Theme:** Primal/LNS
- **Proposed by:** not recorded
- **Cross-examined by:** Fable 5.2 (combinations and repairs oracle) set the guard lines and ordered the effort curve first
- **Mechanism:** Run RINS, RENS, local branching, crossover and proximity sub-MIPs on cores the 8-thread search leaves idle, and merge their incumbents at fixed points. Also called: Idle LNS v1, v2 and v3, idle-core LNS, root-window LNS, `HighsIdleLns`, `e4f576153`.
- **Evidence:** v1 ran at 1.346 of master's wall time and stopped after 4 models. v2 read 1.006 on time to 1% and 1.042 on wall, and used 12 to 15 threads. v3, on 7 late models, seeds 0 to 4, 8 threads: time to the 0.1% target 1.182 against a line of 0.95, with mod011 at 2.05.
- **Decision:** All three versions failed. The tree never waits for the jobs, but merged incumbents and job CPU change its path. Where jobs did nothing, thread start and lost parallel clique queries still cost 5 to 11%.
- **Reopen if:** A neighbourhood is first shown to pay on LP iterations with its work charged, and the fixed overhead is gone.
- **Links:** [ledger L125](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L125), [Idle LNS](https://ampcode.com/threads/T-01a29362-4db5-71c5-86af-6d6b8850ed05), [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54)

### HEUR-15 · Chain root heuristics past the effort gate · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Opus 5.5 built it and tested each form and one repair
- **Mechanism:** At the root, reduced cost and RENS run only while heuristic work stays under a budget. A chain lets one follow the other past that budget, or links them once across a root restart. Also called: brief 17, forms B and B-r, repair (a), root heuristic gate, `mip_root_heuristic_chain`, `854fd295b`.
- **Evidence:** On all four named pairs, the gate at effort 0.05 blocks the call that finds effort 0.4's final incumbent. Form B passed on work to target, 0.929, but whole-solve wall at 8 threads was 1.098 on rmatr100-p5 and 1.202 on mod011. B-r read 1.354 and 1.283 on air04. Repair (a) read 1.071 wall and 1.027 LP iterations on air04, against a line of 1.00.
- **Decision:** All forms failed their whole-solve line. The last link of a chain always wastes its work, and on air04 the sub-MIPs cost more than the tree they replace.
- **Reopen if:** A signal known before the call says whether the next link will improve the incumbent.
- **Links:** [ledger L126](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L126), [ledger L133](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L133), [ledger L137](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L137), [ledger L138](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L138), [worker](https://ampcode.com/threads/T-01a29362-4db5-71c5-86af-6d6b8850ed05), [briefs](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### HEUR-16 · Raise heuristic effort from 0.05 to 0.4 · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (combinations and repairs oracle) as the free-effort curve
- **Cross-examined by:** Opus 5.5 (Tuning) tested it as a default; Sol 6.1 finished the test of an automatic rule
- **Mechanism:** Give sub-MIPs eight times today's share of LP work, so the final incumbent arrives earlier and the tree shrinks. Also called: brief 5(b), `mip_heuristic_effort` 0.4, he04, screen F.
- **Evidence:** On 11 models with late incumbents, 5 seeds, 8 threads, tree-only LP iterations to the target fell to 0.553 (0.519 to 0.646 leaving one model out). Wall to target read 0.943 on 7 of them. But `corpus-bench` read 1.044 with 2 wins against 12, and the 1-thread screen of long-running models read 1.2887 (1.0747 to 1.4709) with two time-outs.
- **Decision:** Rejected as a default and as a rule for long-running models. The first figures were taken on models chosen for late incumbents, stopped at the target, so they leave out the cost of proving optimality.
- **Reopen if:** Something known early in the solve identifies the models with late incumbents.
- **Links:** [ledger L125](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L125), [effort curve](https://ampcode.com/threads/T-01a29362-4db5-71c5-86af-6d6b8850ed05), [Tuning](https://ampcode.com/threads/T-01a2932d-20b4-7065-a60e-c159c655c670), [screen F](https://ampcode.com/threads/T-01a294cb-04fe-75c6-960c-ab47961951a5)

### HEUR-17 · Turn RINS, RENS or root reduced cost off · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.5 (Tuning worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Save sub-MIP work by switching one heuristic off by default, or only on models with a small root LP. Early climbing rounds had also changed heuristic budgets without a gain above seed noise.
- **Evidence:** RINS off grows nexp's time to at least 2.17 times. The other settings read 1.023 to 1.051 on `long-bench`. Losing a source of early incumbents grows the tree 2.5 to 11 times.
- **Decision:** Rejected as defaults and in gated form. No threshold on root LP work separates small models from long ones. The early budget changes were rejected too, with no node counts archived.
- **Reopen if:** The scheduler (HEUR-03) predicts, call by call, which runs will not pay.
- **Links:** [ledger L107](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L107), [ledger L41](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L41), [Tuning](https://ampcode.com/threads/T-01a2932d-20b4-7065-a60e-c159c655c670)

### HEUR-18 · Agreement neighbourhoods: DINS, crossover and graph balls · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Opus 5.5 (Track 1 worker) screened it
- **Mechanism:** Fix the columns on which good solutions or the LP agree and search the rest, hoping the final incumbent lies in that neighbourhood. Also called: brief 5(a), DINS, last-two agreement, constraint-graph ball.
- **Evidence:** On 11 models with late incumbents, the neighbourhood held the final incumbent on 2, one of them trivially, against a line of 7. DINS held it on 1 and crossover agreement on 2. The graph ball covers every integer column on 9. The incumbent halfway through the work differs from the final one in only 0.0 to 11.2% of the integers.
- **Decision:** Closed as quality neighbourhoods. The final incumbent is close, but no rule found which columns to free.
- **Reopen if:** A new rule for choosing columns holds the final incumbent on at least 7 of the 11.
- **Links:** [Track 1](https://ampcode.com/threads/T-01a29036-c4b2-7218-bff3-630e622cafeb), [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54), [briefs](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### HEUR-19 · Cap sub-MIP nesting and cache empty regions · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Opus 5.5 (Track 1 worker) counted it from traces
- **Mechanism:** Stop sub-MIPs from nesting beyond depth 2, and skip a sub-MIP whose region an earlier one already proved empty. Also called: brief 6, depth cap, dominated sub-MIPs, no heuristics at depth 2.
- **Evidence:** At 1 thread, dominated work is 2.8% of sub-MIP LP iterations, or 1.4% on the allowed files. Depth 3 or deeper takes 30.3%, but 153 of 271 improvements that reach the top come through such chains. On the allowed files it is 49 of 66.
- **Decision:** Both halves are closed. The cache has too little to save, and the cap would cut the depth that yields most per LP iteration. The finding led to smaller limits at depth 1 (HEUR-05).
- **Reopen if:** A trace on other files shows that deep chains rarely improve the top-level incumbent.
- **Links:** [Track 1](https://ampcode.com/threads/T-01a29036-c4b2-7218-bff3-630e622cafeb), [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54), [briefs](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### HEUR-20 · Reach deep neighbourhoods directly from the top level · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Opus 5.5 read it from the Track 1 trace and from the idle LNS jobs
- **Mechanism:** Improvements often come from small sub-MIPs three levels down. Let the top level fix that many columns at once, and so pay for one sub-MIP set-up and not three. Also called: brief 18, compounded fixing rate.
- **Evidence:** The median compounded fixing rate behind 57 carried improvements was 0.921. But jobs that fixed 0.9 or more of the columns directly brought 0 improvements over 114,826 LP iterations, against 2 over 263,609 at rates of 0.5 to 0.7. The line asked for twice the yield.
- **Decision:** Rejected. High fixing rates did not pay when applied directly. The oracle had warned that the presolve and cuts between levels may be what makes the deep fixings good.
- **Reopen if:** A way is found to choose the deep fixings without solving the levels between.
- **Links:** [ledger L108](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L108), [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54), [Idle LNS](https://ampcode.com/threads/T-01a29362-4db5-71c5-86af-6d6b8850ed05)

### HEUR-21 · Favour reduced-cost sub-MIPs in deep chains · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Opus 5.5 read it twice, in the Track 1 trace and in the idle LNS jobs
- **Mechanism:** If the reduced-cost neighbourhood finds most of the deep improvements, give it more of the budget. Also called: brief 22, RC arm.
- **Evidence:** 28 files with sub-MIPs, 1 thread, seed 0: 18 of 63 deepest improving calls are reduced cost (0.29), 39 are RENS and 6 RINS. In the idle LNS jobs reduced cost gave 14.5 improvements per million LP iterations against 8.6 for the other arms.
- **Decision:** Both readings missed their lines, half of the deep finders and twice the yield of the other arms.
- **Reopen if:** The scheduler's per-call figures show a larger advantage over several seeds.
- **Links:** [ledger L113](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L113), [Idle LNS](https://ampcode.com/threads/T-01a29362-4db5-71c5-86af-6d6b8850ed05), [Track 1](https://ampcode.com/threads/T-01a29036-c4b2-7218-bff3-630e622cafeb)

### HEUR-22 · Stand-alone guided and pseudocost dives · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (5x roadmap, probe A2)
- **Cross-examined by:** none recorded
- **Mechanism:** Start separate dives from tree nodes, only to find incumbents. Also called: roadmap A2, shadow dives.
- **Evidence:** 11 models with late incumbents, 3 seeds, 8 threads: 5,438 dives, of which 0.6% came within 0.1% of the optimum. Dives lead the base run on 1 model at two seeds of three, against a line of 4. They cost 0.48 of the base LP iterations.
- **Decision:** Rejected. When a dive wins, the worker at that node usually finds the same point in the same round.
- **Reopen if:** A dive uses information the tree search does not have. Changing only the scoring rule is not enough.
- **Links:** [ledger L87](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L87), [roadmap](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130)

### HEUR-23 · Search under a guessed cutoff · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (5x roadmap, probe A4)
- **Cross-examined by:** Fable 5.2 (combinations and repairs oracle) checked the estimate against each class of guess
- **Mechanism:** At the end of the root, assume the optimum lies 90% of the way from the bound to the incumbent, and prune with that value. A failed guess costs its own run plus a normal one. Also called: roadmap A4, guessed cutoff, c = z_lb + 0.9 (z_inc − z_lb).
- **Evidence:** 11 long files, 3 seeds, 8 threads: LP iterations with failures charged 1.130, or 1.067 without noswot, against a line of 0.90. 13 of 33 guesses fell below the optimum and read 1.684. Valid guesses read 0.872. What a perfect guess gives without a point, 2026-12-23: the optimum as cutoff on 8 files whose solve is mostly a search for it, 1 thread, seeds 0 and 1, 60 s, no line set. No file is shown to need fewer LP iterations at both seeds, and three stay unsolved in both arms. There the solution is what's missing, and knowing its value isn't shown to help. (Worker's figures, [tree-size diagnosis](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), not rescored.)
- **Decision:** Rejected. A valid cutoff does shorten the proof, but wrong guesses cost more than right ones save.
- **Reopen if:** A rule predicts the optimum far more reliably, or a failed guess can keep most of its work.
- **Links:** [ledger L98](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L98), [roadmap](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130), [screen](https://ampcode.com/threads/T-01a292df-8758-72e2-a8e0-e1b6e073004c)

### HEUR-24 · A task that hunts incumbents under a cutoff level · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Opus 5.5 (delayed-packet worker) measured the cutoff curve
- **Mechanism:** One task searches with an artificial cutoff to find a better point sooner while the main search goes on. Also called: brief 16, cutoff-level hunter.
- **Evidence:** On 11 models with late incumbents, reaching a point under the level took 0.468 of the default's work at level +0.10, and more than 0.15 on 10 of the 11. Levels below the optimum were proven infeasible in 138 of 138 runs, at 0.41 to 0.54 of a whole solve.
- **Decision:** Rejected. The same curve closes the version in which the level limits the main search and a failure restarts it.
- **Reopen if:** A hunter needs under 0.15 of the default's work on most of these models.
- **Links:** [ledger L97](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L97), [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54), [curve](https://ampcode.com/threads/T-01a292df-8758-72e2-a8e0-e1b6e073004c)

### HEUR-25 · Band search with a level fixed at the root · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Sol 6.1 finished the screen and repeated five runs on another orb
- **Mechanism:** Fix a level part of the way up the gap, search only nodes below it, and release the held nodes when the level is lifted. It avoids the lost work of a wrong guess (HEUR-23). Also called: brief 21, un-pruning.
- **Evidence:** 33 runs, 11 long files: LP iterations 1.078220 against a line of 0.97. The 7 runs that lifted from an empty queue read 1.315850 and the 22 valid starts 0.998886. Nodes fell to 0.832, but node LP work per node rose to 1.227.
- **Decision:** Failed all three lines of the first step. All 33 answers were right. It rejects a static level, not a moving one.
- **Reopen if:** A moving level does not raise LP work per node or the number of restarts. A new choice of F needs fresh seeds.
- **Links:** [ledger L118](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L118), [screen](https://ampcode.com/threads/T-01a294cc-4356-7654-825c-753b46f61ac2), [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54)

### HEUR-26 · Objective pump, root repair sub-MIP and pool crossover · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Neon (Dec 23 briefs)
- **Cross-examined by:** Opus 5.5 ran the three parts together and one at a time
- **Mechanism:** Three ways to reach a good incumbent early: a feasibility pump that keeps the objective, a small sub-MIP that repairs violated rows, and a crossover of stored incumbents. Also called: Brief F, Objective FP 2.0, violated-row repair, pool crossover.
- **Evidence:** 19 long files, seeds 0-2, 8 threads, 57 runs an arm. The line asked for a better or much earlier final incumbent on 5 models; every arm scored 0. For all parts, pump, repair and crossover: nodes 0.790, 1.045, 0.969 and 0.893; critical-path LP iterations 1.011, 1.010, 1.018 and 1.030. No wrong answers. The pump part never tested a working pump: it blended the model's objective into the costs of `HighsPrimalHeuristics::feasibilityPump` and kept that function's signs. At its base `cc9d0efb8`, `highs/mip/HighsPrimalHeuristics.cpp:1688-1691` gives an integer column at or above its rounded value the cost -1 and one below it +1, which pushes the LP away from the rounded point (HEUR-41). The repair and the crossover each ran alone as well, so their figures don't depend on it.
- **Decision:** Killed. Repair and crossover raised the incumbent 17 and 53 times, but the tree reaches those points anyway. The pump improved it once in 33 runs.
- **Reopen if:** A repair brings solutions the tree does not find by itself, shown by an earlier final incumbent on 5 models.
- **Links:** [screen](https://ampcode.com/threads/T-01a2979f-145c-76ee-96a6-ec916bd2f66e), [proposal](https://ampcode.com/threads/T-01a296ee-d251-718f-9d70-547374f0e78c), [brief](https://ampcode.com/artifacts/dec-23-mip-briefs-d-f-966a722c-de2d-446c-996f-0e914231561a?version=1), HEUR-41

### HEUR-27 · Turn Feasibility Jump off inside sub-MIPs · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Neon (Programme A gap hunt)
- **Cross-examined by:** Opus 5.5 checked the code and counted the calls
- **Mechanism:** Feasibility Jump also runs in every sub-MIP. If it seldom finds a point there, skip it. Also called: N7 second part, sub-MIP FJ disable.
- **Evidence:** 19 long files, one seed, 15 s runs, 8 threads: it found a feasible point in 74% of 1,398 calls and took 5.5% of sub-MIP time.
- **Decision:** Killed at the count. The brief's own rule says to keep it on. Such short runs say little about sub-MIPs late in the tree, and a feasible point is not always an improvement.
- **Reopen if:** A count over whole solves shows that these points seldom improve the top-level incumbent.
- **Links:** [diagnostic](https://ampcode.com/threads/T-01a299f4-4b6c-743e-a839-99b162c1bbc0), [brief](https://ampcode.com/artifacts/programme-a-briefs-n7-n9-84ec934d-ab19-4009-8fde-b4b5f69212fa?version=1)

### HEUR-28 · Pure-integer Feasibility Jump seeded from the LP under a cutoff · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Neon (big-swing hunt)
- **Cross-examined by:** none recorded
- **Mechanism:** Start Feasibility Jump from the root LP solution, with a cutoff on the objective, to improve the incumbent before the tree. Also called: LP-seeded cutoff Feasibility Jump, pure-integer FJ.
- **Evidence:** A root-only count on 19 long files improved 1 of them, mine-166-5. No timing was taken.
- **Decision:** Ruled out by its proposer after that count. It rejects this version at the root only. The repaired jump that knows the objective (HEUR-02) is a different change and is still being tested.
- **Reopen if:** HEUR-02 shows a gain on files other than neos-885086.
- **Links:** [count](https://ampcode.com/threads/T-01a296ee-d251-718f-9d70-547374f0e78c)

### HEUR-29 · Near-feasible RINS, clique construction and kernel search · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Astra 6.3 (big-swings gap list)
- **Cross-examined by:** a Fable audit found 3 of 90 files exposed; Opus 5.5 built the arms and counted exposure
- **Mechanism:** Three ways to a first incumbent on hard models: RINS from points that are almost feasible, building a solution clique by clique and repairing it, and a MIP on a small kernel of columns. Also called: gap list #1, #6 and #9, `track1-arms`.
- **Evidence:** At 1 thread #1 fires on 6 of 96 files, #6 on 7 and #9 on 2. The time before the first incumbent on #1's and #6's files is 2.6% of the total. The ceilings are 0.3%, 0.7% and 0.1%, and #9 never fires at 8 threads.
- **Decision:** Rejected on exposure without a screen. The arms are built, off by default, and unpushed.
- **Reopen if:** The target set gains many models on which HiGHS finds no incumbent for a long time.
- **Links:** [ledger L181](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L181), [gap list](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159), [Track 1](https://ampcode.com/threads/T-01a29036-c4b2-7218-bff3-630e622cafeb)

### HEUR-30 · Charge sub-MIPs by success rate · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Fable 5.2 (an oracle) suggested the charge; Opus 5.5 (Track 1 worker) built the arms
- **Cross-examined by:** the oracle set the 2% line before the runs
- **Mechanism:** Two changes to the effort rule of the Track 1 core (HEUR-06): drop the rule that scales effort by success, and charge a sub-MIP stopped by its budget 1.27 times its work, so that savings are not spent on more sub-MIPs. Also called: effort-rule arms, `moreHeuristicsAllowed`, `8dfd7dba5`.
- **Evidence:** 60 files, 3 seeds a side, 1 thread, against the core: no success rule 0.994 ±0.9%, the charge 0.992 ±1.7%, both 0.991 ±1.5%. The control read 1.001 ±1.9%.
- **Decision:** No arm beat the core by 2%, so the core keeps its rule.
- **Reopen if:** The scheduler replaces the rule as a whole. Small changes to this one are not worth another run.
- **Links:** [ledger L182](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L182), [Track 1](https://ampcode.com/threads/T-01a29036-c4b2-7218-bff3-630e622cafeb)

### HEUR-31 · One shared work budget for nested sub-MIPs · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Sol 6.2 (an earlier thread that stalled)
- **Cross-examined by:** Opus 5.5 finished it, explained the near miss and repaired it twice
- **Mechanism:** Give a whole tree of nested sub-MIPs one LP and node allowance, not one for each sub-MIP. Also called: shared MIP heuristic budget, heur-budget v2, v3 and v4.
- **Evidence:** 14 models, 2 seeds, 1 thread, CPU: v2 0.975 and v4 1.027 over 28 pairs each, with noise of about ±11%. Sub-MIPs take a median of 12% of solve time, so removing them at no cost would give 0.879.
- **Decision:** Rejected. In v2 the first nested sub-MIP spent about 95% of the allowance, and the effort rule then started more weak sub-MIPs. The repair helped cod105 and slowed other models.
- **Reopen if:** The scheduler measures a share of heuristic time large enough to beat this ceiling.
- **Links:** [worker](https://ampcode.com/threads/T-01a27b6c-9739-7341-b6c2-d1f5d1967a1b), [start](https://ampcode.com/threads/T-01a27992-708b-7710-ab10-17a9680aa1f9)

### HEUR-32 · Join pieces of failed sub-MIPs whose violations cancel · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Astra 6.3 (big-ideas list, number 5)
- **Cross-examined by:** Opus 5.5 ran a control that favours the idea; the roadmap's admission rule gave the same answer
- **Mechanism:** Two failed partial solutions may break the same row in opposite directions. Combining patches from them could give a feasible point. Also called: residual cancelling, patch joining, long shot 5.
- **Evidence:** The control hands the solver its final incumbent for free, with RINS, RENS and root reduced cost off. On 12 fresh neighbours at 8 threads it is 1.243 times as fast as master, higher being better, against a line of 1.5. The long pool alone reads 1.515.
- **Decision:** Killed at this control, with no join code written. Even a perfect hunter would miss the line. Only one of three seeds was timed.
- **Reopen if:** A hunter brings the optimum at well under a quarter of today's work.
- **Links:** [ledger L190](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L190), [control](https://ampcode.com/threads/T-01a2927c-1c58-706a-ae7d-d7d014972595)

### HEUR-33 · Pause neighbourhood searches that agree · Killed

- **Theme:** Primal/LNS
- **Proposed by:** GPT-6.3 Astra (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) first declined it on the evidence of STR-04; Opus 5.6 then counted it
- **Mechanism:** At each sync, pause an arm whose objective and integer fixings matched those of a running challenger at two syncs in a row. Reopen it when the incumbent improves or the challenger's result changes. Also called: LNS pause, reversible pause.
- **Evidence:** Shadow count on master's path, `adf216d8f`, 19 long files, seeds 0-2, 8 threads (rescored by the coordinator from the raw traces). The rule skips 0 of 581 calls; the loosest of nine settings skips 0.31% of LP iterations. Even skipping exactly the calls that improve nothing saves 7.2%, or 5.8% without neos-885086. Two calls of one round share a median 0.62 of their fixings, and 43 of 1,248 pairs reach the 0.8 the rule asks for.
- **Decision:** Killed at the count, against lines of 8% and 6%; nothing was built. Most arms run once or twice in a run, so there is almost nothing left to pause once agreement has been seen. The count can't say whether agreement predicts better than silence, because both skip too few calls.
- **Reopen if:** A change makes the arms run many times per solve, so that calls that improve nothing hold at least 8% of LP iterations, and 6% without the best file.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ce3-beb4-76aa-9273-e9a8d14cff2c), [oracle](https://ampcode.com/threads/T-01a29c9e-f7ba-7724-af71-5aad29cda5eb), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66)

### HEUR-34 · One search just above the root bound, on an idle core · Parked

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the counts from the per-run rows
- **Mechanism:** While the root is serial, a free core searches with a cutoff just above the root bound, limited to the LP iterations the root took. It ends the solve when the optimum equals that bound. HEUR-23 and HEUR-24 tried cutoffs inside the gap and not the bound itself. Close to HEUR-14 and HEUR-25.
- **Evidence:** Probe on `adf216d8f`, simulated from separate runs, with misses free. 65 allowed files, seeds 1 and 2: hits on 3 files, lectsched-4-obj, neos-3761878-oglio (over the limit on one seed) and neos-3703351-marne; LP iterations on the critical path 0.967. 34 files drawn at random from the permitted pool, seed 1: no hit within the limit, 1.000. Charged to the main search instead, 0.996 and 1.054 (1.031 to 1.079). The sample first held four sealed `long-wide` files, solved by mistake; they are left out here and logged in `experiments/looks.jsonl`. No answer was wrong.
- **Decision:** Parked before a build. Even with misses free it is worth 3% on files we know and nothing on fresh ones, and one of the 19 long files gains.
- **Reopen if:** A cheap root signal predicts the hits, or at least 3 of 60 fresh pool files hit within the limit.
- **Links:** [thread](https://ampcode.com/threads/T-01a29c9e-5b7d-75cd-917a-81d01acbeb2e)

### HEUR-35 · Exchange a few integer columns on each new incumbent · Parked

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (early-incumbent oracle)
- **Cross-examined by:** LP iterations rescored by the coordinator from the raw logs
- **Mechanism:** Take a feasible point and change at most 3 integer columns, 4 on pure-integer models, to get a better one. Without continuous columns, a depth-first repair of violated rows pruned by the root's reduced costs. With them, fix the integers, solve the LP, rank changes by its reduced costs and repair with the columns the dual ray names. Eight lanes, never in sub-MIPs. HEUR-06 changed one column at a time, HEUR-12 and HEUR-18 searched near the incumbent with sub-MIPs, and this solves none.
- **Evidence:** Prototype on `adf216d8f`, 8 threads, LP iterations over the base. Seed 0, 18 long files: 0.701 (0.449 to 1.094); without neos-885086 0.848 (0.690 to 1.041); also without neos-3703351-marne 0.911 (0.787 to 1.055). Seed 1, nine files: 0.857 (0.716 to 1.025). All optima agree. Charged with the longest lane's iterations, worker's figures at seed 0: 0.920 and 0.982 without those files, but the search on the three pure-integer files is charged nothing. ran12x21 reads 1.55 at seed 0 and 1.00 at seed 1.
- **Decision:** Parked as built, by the coordinator, 2026-12-23. `60db679e7` on `ecaaacf41` was timed at 8 threads against that master: `corpus-bench-t8` reads 1.203 (1.116 to 1.312), "slower", with the largest loss on models that take under 0.5 s. A second reason is `looser` in `light`: points that need the feasibility tolerance on 31 instances against 3 for upstream, and 28 against 2 with a second seed. No wrong answer in the gates that ran, `light`, `light-t8`, `wide` and `wide-t8`. The registered line was never run on seeds 6 to 8. The likely cause on short models is the flat budget of 10,000 LP iterations a lane; that is a hypothesis, not measured. `60db679e7` was written without approval, on top of the rebased `73ed87a42`: it ends the root node when the exchange has already closed the gap, because the next heuristic often moved the point 1e-6 into the tolerance. It cut the first count from 201 to 31. Development only, seed 0, 18 long files without neos-885086: LP iterations 0.926 (0.772 to 1.111) charged with the longest lane and 0.854 (0.701 to 1.040) uncharged; also without neos-3703351-marne, 0.987 (0.865 to 1.126) and 0.916 (0.799 to 1.051). Earlier: a first build that searched models with continuous columns only after the root cut loop was stopped and its runs voided, because it lost the finish at the root on neos-3703351-marne. The false "infeasible" on neos-3761878-oglio, a fault of master and upstream, is repaired on master, and the rebased build reaches the optimum there on seeds 0 to 7. On 20 generated fixed-charge models at seed 0, the prototype with two root calls saves nothing (1.000, 0.879 to 1.138) and reads 1.589 (1.235 to 2.044) with its own iterations charged. A budget of 15% of the LP iterations so far reads 1.085 (1.018 to 1.157) there and missed its line of 1.05.
- **Reopen if:** There is a budget rule tied to the work the solve has already done, registered on fresh seeds, that keeps `corpus-bench-t8` from reading "slower" and leaves `looser` empty in `light`. It must differ from the 15% rule that failed at 1.085.
- **Links:** [build](https://ampcode.com/threads/T-01a29d49-2ee3-766a-9cc8-8aa3b3dfea8f), [oracle](https://ampcode.com/threads/T-01a29ce1-dd8a-7672-a2ce-3b7c6f2703a7)

### HEUR-36 · Reroute from an incumbent by one LP · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (early-incumbent oracle)
- **Cross-examined by:** the same thread, on 20 generated models after the move was built; the coordinator (Opus 5.6) rescored that figure from the raw logs
- **Mechanism:** Take a feasible point, push one integer column that is away from its cheap bound one unit back, and relax the other integers. Charge a new departure from a cheap bound its full price per unit of its LP value (up to three rounds of slope scaling), and give back only part of the price of a departure already paid. Round the LP's answer, fix the integers and solve the rest. One trial can open and close many columns. It shares lanes and budget with the exchange search (HEUR-35), which changes at most four columns at a time. Also called: second move, brief 2, `PO_REROUTE`, arms mix and mixend.
- **Evidence:** Prototype on `adf216d8f`, 8 threads, reroute and exchange over the exchange alone, both with two root calls and the same 10,000 iterations a lane. 20 generated fixed-charge models (transportation, network, facility location, lot sizing), seed 0: LP iterations charged with the search 0.981 (0.913 to 1.053), uncharged 0.975 (0.894 to 1.063), all optima equal. Worker's figures on long files: 1.004 (1.000 to 1.008) charged on seven that did not shape it, up to three seeds. The four that did, seeds 0 to 2 in order: ran12x21 0.46, 0.59 and 1.04; ran13x13 1.46, 0.90 and 1.00; mc7 0.52 and 1.00; g200x740 0.97 and 1.00.
- **Decision:** Killed. It missed its line, 0.95 charged on the generated models with the interval under 1.00, written before any arm but the base had run on them. Its large gains are on two files that shaped it, ran12x21 and mc7, and neither repeats on every seed.
- **Reopen if:** On a set of models that nobody has shaped it on, chosen before the run, it reads at most 0.95 charged over the exchange alone with the interval under 1.00.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ce1-dd8a-7672-a2ce-3b7c6f2703a7), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66)

### HEUR-37 · Many small neighbourhoods in the idle time of parallel rounds · Landed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (primal-heuristics thread); redesigned by Opus 5.6 (lanes and diving thread)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the count of the first build and the timed reading of the second from the raw logs with its own scripts; T-01a2a1b3-dd37 ran the first build on files it had never seen; subagents reviewed the code before the freeze and again on the stack head, where the faults they proved were repaired before it joined the 2x stack
- **Mechanism:** A thread that has finished its part of a round, or got none, becomes a lane and searches small boxes around the incumbent. A box fixes most integer columns and is searched depth first on the node LP kernel, without presolve, cuts or a sub-MIP, so it can stop at any time and go on in a later round. The columns left free are drawn at random, as a ball in the constraint graph, where an LP point or an older point differs from the incumbent, or where an LP point is fractional. Counted work decides which points count, so runs repeat: a lane is held to half of the window that it has in a round, less 0.2 ms. The second build also runs lanes beside the root's cut rounds, held to 0.35 of each, and a root that has an incumbent then skips its sub-MIPs. The repair keeps lanes closed while windows are too short on average to offer them work. HEUR-14 ran a few large jobs beside the tree and added threads; this uses only threads that wait. Also called: idle-time lanes, idle-core LNS, `mip_heuristic_run_lanes`, `HighsLanes`, `PL_WAIT`, v17.
- **Evidence:** All on 8 threads and zero gaps, over PAR-57's `8f304c60c`. *Idle time:* 0.472 (0.357 to 0.588) of thread time in rounds, 51 runs, line 0.25. *First build, `8b95d32be`, lanes in rounds alone:* counted critical path 0.917 (0.866 to 0.965) on 17 long files, seeds 810 to 840; 0.938 (0.887 to 0.977) on 36 unseen files, between that test's lines. The scorer takes the last round to be as long as its longest worker, even where another worker had ended the solve, so the two means can lie anywhere from 0.915 to 0.921 and from 0.932 to 0.944. *Second build, `9d697a904`, read once in seconds on t1, seeds 850 to 880:* **0.824 (0.720 to 0.932) on 17 long files, 0.840 without neos-3703351-marne, 0.663 (0.480 to 0.916) on nine extra files where root sub-MIPs matter or could.** All five lines met, no file flagged. The first build read 0.906 (0.844 to 0.969) and 0.951 there. The root's own part isn't shown on the long files, 0.910 (0.805 to 1.013). Best: mine-166-5 0.453, mine-90-10 0.473. Three files are slower on all four seeds. drayage-25-32, 1.606, and noswot, 1.367, owe most of it to one seed. **rmatr100-p5, 1.146 (1.029 to 1.276), is the only one whose own interval lies above 1.** Its root skips its sub-MIPs, and then one runs in the first round of the tree, on one thread while seven wait. That round takes 3.7 to 4.8 s, against 2.6 to 2.7 s with lanes in rounds alone. *Repaired build, `9d4ad2110`, `RULE-open.md`:* **it meets the same five lines, at 0.824, 0.840 and 0.661 (0.478 to 0.916).** On all 100 rows of the 25 files other than cap6000 it takes the path of the timed build, so t1's seconds stand for those. cap6000 takes another path, because the repair keeps 4 to 13 windows a run closed there. Timed again on t1 it reads 0.374 (0.329 to 0.427), on the same paths as on b2. **The first text of the rule was missed:** it asked for all 104 rows to be equal, and cap6000 already differed on development seeds. The third text is the one that was met. It asks for the 100 rows and for new seconds of cap6000, and was written after that miss but before the repaired build ran on seeds 850 to 880. *Port to the 2x stack, `7cce54244`, `15e19a669` and `d260a834c` on `1c1f8708c`:* light, wide, edge, light-t8, wide-t8 and tree-t8 pass with 0 failures on `3491827f0`, whose path the last repairs keep on 19 long files. *On the stack head, a development look at seeds 0 and 1 (`e65b1a5f7`, b2, scored again by the coordinator):* counted critical path 0.783 (0.719 to 0.847) on the 17 long files and 0.615 (0.417 to 0.832) on the nine extra ones, LP iterations 0.723 (0.508 to 0.957) and 0.681 (0.470 to 0.948). This count flatters the lanes a little: on the timed seeds it reads 0.806 and 0.603 where t1's seconds read 0.824 and 0.663. *Cost:* with their points thrown away, lanes of the first build take 1.027 of the time on t1, mostly because eight busy cores run at a lower clock. *Small models:* on generated models of `bench-t8` the second build is slower than without lanes, 1.145 (1.130 to 1.162) and 1.124 (1.107 to 1.143) at development seeds 21 and 22 on a busy server. Its root woke all threads for windows that offered them nothing. After the repair 150 such models read 0.979 (0.916 to 1.045) on a 2-CPU machine, against 1.095 (1.006 to 1.191) before it, a development look. *Waits for symmetry detection:* the root without sub-MIPs can reach its end while detection still runs. A neighbour of neos-913984 waited 24 s that way at 2 threads. In a count of 151 pairs of models at 8 threads no wait was longer than 10% of the solve and one second (line: 3 pairs), so nothing was repaired. *Looked at and dropped:* lanes that look for a first incumbent around rounded LP points found one on 1 of 10 files whose root ends without any (seed 0). *Earlier prototype, `7b8dc5088`, sub-MIPs run after the round:* LP iterations 0.821 (0.688 to 0.934), estimated seconds 0.936 (0.855 to 1.003), so it missed its line. Two faults to avoid: fixing a box through the shared conflict and cut pools changed the tree, and without a least gain lanes moved the incumbent 1e-6 into the tolerance.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`ee742ba84`](https://github.com/mark-lawrenson/HiGHS/commit/ee742ba8443511ad4b0e2120b2910e721051a529), [`658fe65bf`](https://github.com/mark-lawrenson/HiGHS/commit/658fe65bffcbaca448c032dcd495e6dc6c1fffd6) and [`4f276fc0a`](https://github.com/mark-lawrenson/HiGHS/commit/4f276fc0aa8a32d4a3eb8dd200ca9b7fd6a0ffdc). The head of the stack, `8295a31e6`, reads 0.336 (0.251 to 0.448) of upstream's time on the sealed files (MEAS-01). That verdict belongs to the whole stack, and the part of the lanes in it isn't measured. The lanes' share at the root stays 0.35 (PAR-68). **RINS stays in the tree, also in its first round, where seven threads can wait for one sub-MIP.** Without it in that round alone (`e747b0469`, a look at seeds 0 and 1, 26 files) the counted critical path is 0.989 (0.960 to 1.020) of the one with lanes, against a line of 0.95 set before the runs, and LP iterations are 1.087 (1.000 to 1.197). If nothing but the first rounds changed, it would read 0.943. The rest of the path grows, mostly on files where the skipped sub-MIP had brought a better point: there later sub-MIPs or the tree do more work. RINS left out of the whole tree isn't proposed either: in the look on the stack head it reads 0.947 (0.881 to 1.023) of the critical path with lanes and 1.040 (0.908 to 1.228) times the LP iterations on the long files, with g200x740, uccase8 and mc7 at 1.20, 1.25 and 1.29. **The `speedup t8` verdict on the lanes alone, `d260a834c` against `1c1f8708c`, 2026-12-24: not "faster" on `long-bench-t8`, 0.540 (0.226 to 0.956) on the 10 pairs of 76 that reach its bracket, and "faster" on both small batteries (0.984 and 0.804). So the lanes didn't land by themselves but with the stack.**
- **Reopen if:** Another rule for what a lane does meets a line of its own (HEUR-51, HEUR-52 and HEUR-53 did not).
- **Links:** [redesign](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b), [design](https://ampcode.com/artifacts/idle-core-lanes-design-5a91a67d-43d6-40a0-bed8-4ec24f7dc788), [unseen files](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), [prototype](https://ampcode.com/threads/T-01a2a037-8d97-7235-80e7-a3e2ab647a25), HEUR-08, HEUR-12, HEUR-14, HEUR-17, HEUR-18, HEUR-33, HEUR-35, HEUR-50, STR-04, PAR-08, PAR-55, PAR-68

### HEUR-38 · Local-MIP beside HiGHS · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (essay-leads worker), from popso, whose author reports 102 to 109 of 126 solved with it
- **Cross-examined by:** none
- **Mechanism:** Weighted local search with tight, lift and breakthrough moves (Lin, Zou and Cai, MIT licence), without an LP. HEUR-02 and HEUR-28 are jump searches; HEUR-35 exchanges up to four columns.
- **Evidence:** Authors' code, 1 thread, on a loaded machine. Alone for 30 s on the 19 long files it reaches the optimum on noswot only. Started from the fork's point after 5 s, it improves 2 of the 12 points that were not optimal, by 0.2% or less, in 20 s. Its "Reopen if" was met on 2026-12-23. After 10 s at seed 0, Local-MIP holds a point on 20 of 131 permitted files that is at least 0.1% better than HiGHS's at the end of its root, or any point where HiGHS has none; CP-SAT without its LP does on 21. Then the better of the two points was handed to HiGHS free of charge, 1 thread, seeds 1 to 3, 59 files of which 38 count as 1.00: LP iterations 0.855 (0.651 to 1.009), and 0.963 (0.898 to 1.024) without acc-tight5. Line, set before the run: at most 0.90 with the interval below 1.00, and at most 0.95 without the best file. Missed. On 8 files whose solve is mostly a search for the optimum, CP-SAT without its LP reached the optimum on 3 in 60 s, SCIP on 2 and Local-MIP on 1, against a line of 4. (Worker's figures, [tree-size diagnosis](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), not rescored.) rococoC11-011100, banned since 2026-12-25, is one of the 20 and one of the 21, and three of the 131 files are banned now. The 59 files of the deciding run hold none of them. A recount from the stored rows gives 18 and 16 with it, not 20 and 21, and the difference isn't explained.
- **Decision:** Killed at the count. The last step to the optimum is what saves work (HEUR-35's oracle), and it does not make it.
- **Reopen if:** A set of permitted files turns up where HiGHS has no point after the root and Local-MIP finds one.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0a0-4b2d-720d-871c-a71036dc6872), HEUR-02, HEUR-28, HEUR-35

### HEUR-39 · Propagate RENS and RINS boxes without touching the pools' ages · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (primal-heuristics thread) as a question from HEUR-37; set up as a count by the coordinator (Opus 5.6)
- **Cross-examined by:** the coordinator checked the means against the per-file table
- **Mechanism:** RENS and RINS fix columns on a copy of the worker's domain, which propagates the global cut and conflict pools. What fires there has its age reset, so it stays in the pool longer. The change would leave the ages alone. HEUR-37's lanes had this effect and changed the tree without finding anything.
- **Evidence:** The effect exists: `HighsDomain::propagate` calls `HighsCutPool::resetAge` and `HighsConflictPool::resetAge` on the box's domain (HighsDomain.cpp:2851, 366, 379 on `43b7b8e45`). It is tiny. Count on `43b7b8e45`, 16 long files, seeds 9 and 10, 8 threads: only a RENS or RINS box resets 0.03% of the cuts and conflicts that are reset, as a mean over files (largest 0.25%, noswot); with those the tree reset too it is 0.07%. Without resets by separation 0.13% and 0.30%, and with the conflict resets that master drops 0.02% and 0.23%. RENS and RINS ran about 9 times a run, where HEUR-37's lanes solved 170 to 220 boxes.
- **Decision:** Killed at the count, against a line of 5% set before the runs. Nothing was built.
- **Reopen if:** A change makes the search propagate hundreds of boxes a run through the shared pools. HEUR-37 is one, and its lanes already leave the ages alone.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a037-8d97-7235-80e7-a3e2ab647a25), HEUR-37, PAR-50, PAR-56

### HEUR-40 · Keep an exact solution over one that gains only the cutoff step · Parked

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6, from its trace of the count `missed` in the `light` gate; all figures here are its own
- **Cross-examined by:** the coordinator ruled on the argument and did not repeat the runs
- **Mechanism:** The search holds an exact optimum, then replaces it with a point that is at most 1e-6 cheaper and misses a row or an integer by up to 1e-6. The harness counts that point under `missed`. The rule would not store a new point if it is better than the stored one by at most 1.5e-6 and its largest violation is above both 1e-9 and the stored one's. The search would still use the new objective as its bound, so its path would not change. The place is `HighsMipSolverData::transformNewIntegerFeasibleSolution`. Never built.
- **Evidence:** `light` counted 11 misses for the fork and 0 for upstream 1.16.1 at one seed. All 11 come from the step above, and six commits brought them in, none of them faulty (first table). Upstream takes the same step: over four other seeds it misses on 13 different texts and the fork on 14 (second table, one of whose seeds has 9 hits to 1 against upstream). With seed 2026122389, which raised the question, it is 13 against 24. Read on paper from the logged incumbents, the rule removes the miss in 38 of 39 texts; the 39 include the two of the run that was cut short.
- **Decision:** Parked, not built. Upstream does the same, so the fork is not shown to be worse. The rule also trades one small miss for another: the reported objective could lie 1.5e-6 above the dual bound with status "Optimal". The harness allows 1e-6 or 1e-5 of the value, whichever is larger, so below an objective of about 0.15 it would convict the answer. Moving the dual bound to hide that would be worse. The count in `finish` stays as it is, because `speedup` does not time a text twice.
- **Reopen if:** The fork's count of different texts exceeds upstream's over five new seeds together by more than chance gives, or `looser` names `missed` in a `speedup` run.
- **Links:** [trace and proposal](https://ampcode.com/threads/T-01a29d75-fdc2-7026-887e-5d8b82dbafc9)

The 11 texts of the gate at seed 2026122389. Upstream's value is exact in each. "Miss" is the largest violation of a row, bound or integer at `c64f0a3de`, absolute.

| Text | Presolve, threads, solver seed | Upstream | Fork | Miss | First commit with the miss |
| --- | --- | ---: | ---: | ---: | --- |
| `0a2a29be` | off, 1, 3 | 105 | 104.999999 | 2e-7 | `b4ee240f9` |
| `80a5d461` | choose, 2, 3 | 21.875 | 21.875001 | 1e-6 | `be25488c6` |
| `60d8f812` | choose, 1, 0 | 21 | 20.999999 | 6.2e-8 | `bd482a1ba` |
| `b535a3fb` | choose, 1, 2 | 5 | 4.999999 | 2.4e-7 | `bd482a1ba` |
| `eabb0ed1` | choose, 1, 2 | 5 | 4.999999 | 2.4e-7 | `bd482a1ba` |
| `932cd0d8` | choose, 1, 3 | 5 | 4.999999 | 3.1e-8 | `63aba28fa` |
| `e2c14995` | choose, 1, 2 | 12 | 11.999999 | 2.1e-8 | `63aba28fa` |
| `e7f097d7` | choose, 2, 2 | 33 | 32.999999 | 3.1e-7 | `63aba28fa` |
| `387d0f2c` | choose, 1, 1 | -5.5 | -5.499999778 | 2.2e-7 | `97501e0fd` |
| `f3544b74` | choose, 1, 1 | 5.5 | 5.499999778 | 1.1e-7 | `97501e0fd` |
| `669d999f` | choose, 1, 0 | 842 | 842 | 1.3e-7 | `08a0e26ac` |

Misses in `light` by seed, 150 seconds each, on `c64f0a3de`. A text can be hit more than once. The run at 2026122389 is a repeat and met 10 of the 11 texts above.

| Seed | Hits, upstream | Hits, fork | Texts, upstream | Texts, fork |
| --- | ---: | ---: | ---: | ---: |
| 2026122387 | 9 | 1 | 6 | 1 |
| 2026122388 | 3 | 5 | 3 | 3 |
| 2026122389 | 0 | 14 | 0 | 10 |
| 2026122392 | 1 | 5 | 1 | 5 |
| 2026122393 | 3 | 8 | 3 | 5 |

A run at seed 2026122391 was stopped before it finished and is not counted. It had 2 texts for the fork and none for upstream by then.

### HEUR-41 · Put the cost signs of the feasibility pump right · Parked

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (tree-size diagnosis) and, apart from it, the audit of the lanes thread
- **Cross-examined by:** the coordinator (Opus 5.6) read `feasibilityPump`, rescored the 99 logs of the pilot with its own script and read the `edge` logs of the repair
- **Mechanism:** The pump rounds the LP solution and then prices the integer columns so that the next LP lands closer to the rounded point. HiGHS has the two signs swapped: a column at or above its rounded value gets the cost -1. The LP minimises, so the column moves further away. Swapping the signs alone would be wrong too, because a binary that sits at 1 needs -1 to stay there. The probe gives +1 to a column above its rounded value or rounded to its lower bound, and -1 to one below it or rounded to its upper bound. It also gives -1 to a general integer that sits on its rounded value between its bounds, which pushes it off. The commit `df1b66aae` gives that one 0, because no linear cost can hold it there. The pump runs at the end of the root of the main solve, and only without an incumbent. Upstream 1.16.1 has the same lines. Also called: FP, `feasibilityPump`, pump signs, letter F.
- **Evidence:** Pilot on 11 permitted files whose root had ended without a solution at seed 0 or 1: root alone, seeds 0 to 2, 1 thread, probe `a8722bb39` on the stack `c61db4b3b` with the repair of the cutoff for start solutions, not pushed. Line, fixed before the first run (`LINE.md`, sha256 `9bf94ae3…`): with the probe the root ends with a solution on at least 3 files where today's code has none at the same seed, each on two seeds or more. **Missed: 1 file, neos-3373491-avoca.** As the code is, the LP moved away from the rounded point in all 176 rounds. With the probe it moved closer in 442 of 445 rounds on the 8 files without general integers, and never away. None of these 8 gained a solution on two seeds; 22433 gained one at seed 0 and lost one at seed 2. On the 3 files with general integers the LP still moved away in 98 of 108 rounds, so the pilot doesn't show what a right pump does there. avoca is one of them, and its solutions are 16% above the best known value; neos-2652786-brda, another, gained one at a single seed. Ten times the effort, for information only, gave a solution on 3 files at two seeds or more, for 1.4 times the LP iterations of the root, and those solutions are poor. The probe itself takes 0.98 of the LP iterations of the root. **What the repair costs:** it ends more infeasible models as optimal, at a point within the tolerances. `ba6844b28` and `df1b66aae`, which holds the repair of TREE-74 as well, solved the same 100,000 models, drawn like those of `edge`, at 1 thread, and the exact answers come from enumeration (the worker's count). 28,108 of the models are exactly infeasible. `ba6844b28` ends 60 of them "Optimal" and `df1b66aae` 88: 42 only with the pump repair and 14 only without it (sign test, p = 0.0002). The other build says "Infeasible" each time. TREE-74 alone answers all 56 as `ba6844b28` does. None of these answers is wrong by the rules of the harness. On the 71,892 models with an exact solution both builds are optimal every time, at most 3.2e-8 above the exact optimum. `edge` can't show the cost, because it counts only texts that upstream calls optimal too. There, over five fresh seeds, `df1b66aae` has 0 failures and misses 1.0 (-3.6 to 5.6) more limits per 10,000 pairs than `ba6844b28`. **Without neos-5075914-elvire, banned since 2026-12-25,** 10 files remain and avoca is still the one that gains. Ten times the effort still gives 3 files, for 1.5 times the LP iterations. The counts of rounds include elvire.
- **Decision:** Parked. As a source of speed it missed its line. The commit with the right signs, `df1b66aae` on `bb676bc3b`, was to go in for correctness alone, and the coordinator leaves it out: the extra answers within the tolerances are not noise, and no gain pays for them. It has a unit case, `feasibility-pump`, and isn't pushed. In a repair set, as `353a66e03`, it brought TREE-74 to light.
- **Reopen if:** another idea builds on the pump, or a root without a solution turns out to cost much on files with general integers. Either starts from `df1b66aae`, needs files outside these 11, and has to gain more than those answers cost.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), HEUR-26, TREE-74

### HEUR-42 · SCIP's rounding heuristics in every root cut round · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (SCIP comparison) and the tree-gap thread, which found iskar's optimum by SCIP's shifting
- **Cross-examined by:** the tree-gap thread, on SCIP's own logs
- **Mechanism:** HiGHS's `shifting` and `ziRound` are off by default and differ from SCIP's. They recompute all rows at each step, move integers by one unit and stop after 5 steps without progress. A rewrite keeps the rows up to date, moves by what the row misses, prefers few locks, and runs in every cut round with 1-opt. Also called: `mip_heuristic_run_shifting`, `HIGHS_ROUND=new`.
- **Evidence:** On 138 permitted files with a known best value, none ends SCIP's root with the optimum by shifting, intshifting, rounding, randrounding or 1-opt while HiGHS's root lacks it. HiGHS holds the best value at the end of its root on 51 files, SCIP on 26. The rewrite, 69 development files, seed 0: within 0.1% of the best value seen on 63 files against 59; better on 12, worse on 6.
- **Decision:** Killed: the line was 10 files. The trial stopped after seed 0.
- **Reopen if:** A set of models turns up on which HiGHS ends its root far from a point that rounding finds.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a21b-55b5-7716-916d-cbb651c747bf), [report](https://ampcode.com/artifacts/scip-comparison-report-d7fdfb4e-08b3-4ee4-ac05-70708024c0ab), HEUR-06, HEUR-26, HEUR-35

### HEUR-43 · A work limit for line-search rounding · Landed

- **Theme:** Primal/LNS
- **Proposed by:** the earlier primal work, which noticed that `linesearchRounding` has no work limit
- **Cross-examined by:** a subagent of the lanes thread (Opus 5.6) wrote the rule and the count of the cap; the thread added up the 34 rows again. The coordinator (Opus 5.6) read the diff of the repair in full and found no fault
- **Mechanism:** `linesearchRounding` goes from one point to another in up to about 100 steps, rounds the integer columns at each step, propagates the result and solves an LP for the continuous columns if it survives. Central rounding calls it three times at a root, and the feasibility pump once in every iteration. It stops at the time limit, but no amount of work ends it. The cap would have ended a call after a fixed multiple of the counted work of its first step. **The repair** keeps the work and makes it cheap: propagation looks for the first two literals of a conflict that aren't active yet, and started at the front of the conflict every time. For a conflict of 64 literals or more it now goes on where the last scan stopped, as long as no bound of the domain got looser. A domain drops the place that it kept when it is told that a new conflict took the slot. During a sync the pool holds its changes back from the workers' domains (`HighsConflictPool::Deferral`), but `tellDeferred` replays each one through the same `conflictAdded`, so they drop it there too. The lanes of HEUR-37 copy bounds and never a domain. Also called: LSR, `centralRounding`, `lsr-count`, `limit.diff`; the repair: S, `scan-resume`, `numRelaxed_`.
- **Evidence:** *Cap:* 17 long files, seeds 0 and 1, 8 threads, zero gaps, par57 `8f304c60c` with a log. 0.253% of the CPU goes into the line search, and 0.243% comes after the last step that improved the incumbent, against a line of 1.0%. At the root it takes 1.0% of the wall time or more in 3 of 34 solves, against a line of 4: neos-3703351-marne at both seeds, 3.84% at most, and rmatr100-p5 at one. Its second "Reopen if" is met on two files. Root alone, 28 permitted files, 1 thread, seed 0: one call of central rounding takes 14.0 of the 16.1 s of neos-5045105-creuse (79 steps, 3,158 integer columns) and 7.0 of the 23.7 s of a second file, and finds no solution on either. On the other 26 files it takes 0.1 s at most. Reach is 2 of 28, so this is evidence and no proposal. (Worker's figures, [tree-size diagnosis](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), not rescored.) *Repair:* at seed 0 square23 spent 633 of its 716 s at 8 threads in one line search at the root, where every step scanned the conflicts of all earlier steps again. Lines in `RULE.md`, sha256 `4794b7b3…`, before any whole solve on a server; the base is `1c1f8708c`. **Every path is the same:** 70 files, seed 0, at 1 thread, and at 8 threads together with PRE-41. It is also the same on `5c549f9d2`, the next 2x stack as it stood without them: 70 files at 8 threads with both changes. **Instructions at 1 thread are 0.678 pooled over the 19 long files and square23, and 0.998 without square23.** Of all 70 files the highest is 1.0046 (pigeon-10) and the lowest are 0.277 (square23, from 3,997 to 1,106 billion), 0.516 (cap6000) and 0.785 (air03). *Generated cases:* 1,000,000 models, no difference; all ten planted faults were caught. *Whole solves with the check behind every scan:* 18 of the 19 long files at 8 threads for up to 60 s, and ab67-40-100 at 1 thread, no difference. *Roots alone, no line:* PRE-41 has the count of 215 permitted files. The repair alone ran on the 11 where both changes together are at 0.9 or less, and reads 0.502 on cap6000, 0.631 on gmut-75-50, 0.771 on neos-4165869-wannon, 0.785 on air03, 0.859 on gmut-76-50, 0.925 on neos-3426085-ticino and 1.00 on the other five. The root of square23 falls from 452 to 86 s on the orb, one core. **That saving belongs to the path of `1c1f8708c`:** at 8 threads square23 takes 716 s there and 57 s with both changes, and on `5c549f9d2`, where the search goes another way, 92 and 72 s (single runs, busy server). *Share of the line search before the repair, a profile and no speedup* (worker's figures, [per-node cost thread](https://ampcode.com/threads/T-01a2a480-4221-75a4-9819-68514c05c3ca), `2daea6905` on `8295a31e6`, 8 threads, one seed, up to 45 s a file): 0.9% of the wall on the 19 long files and 3.7% on 35 other permitted files. The most is 34% on neos-5051588-culgoa, 28% on neos-5045105-creuse, 14% on piperout-d20, 12% on neos-3703351-marne and 9% on gasprod2-1. It overlaps with the share that PRE-41 gives for row propagation, because the line search propagates.
- **Decision:** **The repair landed on `master` on 2026-12-25 in part A, [`2d12c4104`](https://github.com/mark-lawrenson/HiGHS/commit/2d12c41047d1346af9f5fc0498d61e9a48b662b0).** The ledger has its gates, the one that was missed, and the speed guard. **The repair:** lines 1 to 3 are met. The coordinator scored the raw rows with its own script, those on the stack too, and got the same paths and ratios. It is on the next 2x stack as `83eb8d2d6`, with PRE-41 on top of it; the gates run once for the whole stack. **The cap** stays closed: Killed as a source of speed, and it was not built. It would also change paths, because every point that is tried adds conflicts and cuts. No speedup is claimed.
- **Reopen if:** For the cap: the line search takes 1% of the CPU over a set of models, or a single call takes seconds at a root with the repair in place. The draft of the cap is in the backup of the lanes thread, `swarm/lsr/limit.diff`.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b), HEUR-26, HEUR-41, [repair](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a), PRE-41

### HEUR-44 · What an earlier solution could give at most · Landed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (portfolio and primal-first thread), for the Space's request of 2026-12-23
- **Cross-examined by:** a second program of the thread gave the same figures; the 1-thread count of the [tree-size diagnosis](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c) finds the gain in the same kind of model
- **Mechanism:** Solve each file again and hand over the final solution of the first solve at a chosen moment, free of charge. Then see what is left of the critical path. A second arm has the solution from the start and runs no heuristics, like a solver that knows it is the best. A third runs no heuristics and gets the base's own solutions when the base had found them. Also called: primal ceiling, optimum given, gift arms, `RULE-gifts`.
- **Evidence:** 8 threads, zero gaps, `bc67fbff2`, seed 1101, 42 to 44 files, counted critical path. **Solution after the first root LP 0.512 (0.347 to 0.708), from the start without heuristics 0.397 (0.269 to 0.558).** **A split chosen after the reading** puts the gain in one kind of model. On 15 files the solution alone ends the solve: 0.220 (0.096 to 0.472). On the 27 that still need a tree the two arms read 0.817 (0.682 to 0.979) and 0.654 (0.558 to 0.773); on 16 long files of that kind 0.929 and 0.723. Heuristics taken off the critical path read 0.878 (0.770 to 1.008), undecided by its line, and 0.947 in CPU seconds on the long files.
- **Decision:** A diagnostic. On these files a perfect and free search for solutions gives about 1.5 times where a tree is needed, and 1.4 times on the long ones. Both figures rest on the split chosen after the reading, so a new count has to confirm them before a design relies on them. A design that aims at three times has to work on models where the solution alone ends the solve. HEUR-37 takes what the heuristics cost on the main thread.
- **Reopen if:** Better cuts or branching move the shares. A new search for solutions should be judged first on models of the first kind.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a317-1417-725f-8bfa-41208a07bec9), [lanes](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b), HEUR-34, HEUR-37, HEUR-38, HEUR-41, HEUR-50, PAR-64, PAR-67, STR-04

### HEUR-45 · Conflict dives: round a column to the side that learned conflicts call risky · Parked

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (lanes and diving thread), from the conflict diving of Witzig and Gleixner in SCIP
- **Cross-examined by:** a subagent wrote the bench and ran the count under lines set before any long file was dumped; the thread checked the sign of the scores in `HighsDomain.cpp` and in the bench
- **Mechanism:** HiGHS keeps a conflict score for each side of a column and never reads one side alone. A dive after a plunge takes the fractional column with the highest one-sided score, rounds it to that side, fails early and learns a conflict from each failure. In published tests on SCIP 6 that saved 2% over all models and 7% above 100 seconds, and most of it came from the conflicts. HEUR-22's dives looked for points; these are meant to teach the tree.
- **Evidence:** Bench on saved states of `par57`, 17 long files, seed 0, at most 40 open nodes a state, both children of every pick solved on the node LP kernel. `RULE-dive.md`, sha256 `fd6d24c3…`, hashed before the first dump. **Void by its own rule: 9 files had the 20 usable nodes it asks for, and it needs 10.** What can be read is against the idea. The side with the higher score was dead 0.196 of the time and the other side 0.290, a ratio of 0.677 (0.315 to 1.406) against a line of at least 1.3. Dives of up to 30 steps reached 10.7 dead ends per 1,000 LP iterations and today's rule 15.6, a ratio of 0.688 (0.549 to 0.851) against a line of 1.5. Row locks read 0.692 and 0.896 on the same two lines. From an open node a dive by the bench's copy of today's rule is dead after 3.8 steps on average, a conflict dive after 7.6. In 539 dives a rule, conflicts, the mix and today's rule found one better point each, locks and random none.
- **Decision:** Parked, not built. A void count gives no verdict. To pass, a repeat would have to more than double a ratio whose interval ends at 0.851, so the thread advises against one: a plunge already fails sooner than a conflict dive does, and that leaves no cheaper source of conflicts. The bench learns no conflicts itself, so what learned ones would prune is not measured. **A look afterwards, on the same states, so it decides nothing:** dividing a conflict score by how often the side was tried doesn't repair it (0.63). The share of tries in which a side was cut off, plus its expected gain over the gap to the cutoff, does pick the side that dies: dead 0.560 of the time against 0.045, with 1.77 times (1.19 to 2.72) today's dead ends per LP iteration. TREE-16 used that score to choose the side of each branching and stopped at its screen.
- **Reopen if:** A score for one side of a column picks the child that dies at least 1.3 times as often as the other one, on ten or more long files whose states were not used to choose it. The one to count is the cutoff rate plus the expected gain, for dives alone: it did nothing for the order of children (TREE-16).
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b), [paper](https://arxiv.org/pdf/1902.02615), HEUR-22, CON-17, TREE-16

### HEUR-46 · Dives from the incumbent, steered by the proofs of dead leaves · Parked

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (subagent of the lanes and diving thread)
- **Cross-examined by:** the lanes thread, which chose not to build it; then a second thread, which built it and looked at it on five files. Nobody has counted the looks again
- **Mechanism:** The LP that ends a leaf proves a row that every point below the cutoff has to meet. HiGHS makes one conflict of it and drops the row. A dive in an idle lane starts at the incumbent, asks for a slightly better cost, gives the integer columns their incumbent values one by one, propagates the model and the leaf rows with the least slack there, and turns its last decision whenever a row breaks. Also called: dive-1, `mip_target_dives`, `mip_heuristic_leaf_dives`, branch `heur46`.
- **Evidence:** Built on the boxes and lanes of HEUR-37, `851e676b5` on `152a55eee`, not pushed, off by default; the old patch dive-1 was not used. **No count was run.** In development looks, four of the eight lanes dive and three arms replay the lanes of one tree at equal counted work: today's lanes, dives with the root's row alone, dives with leaf rows too. The looks give ten pairs of file and seed, from five files that were used to design the dives. **No arm with dives had the final cost before the tree on any of them, and leaf rows never changed when an arm had it.** Today's lanes had it first on one: on n6-3 at seed 4691 after 0.39 of the LP iterations, against 0.97 with dives. *Late rows explain little of this.* Leaf rows existed before the tree had the final cost on nine of the ten pairs, and on seven for at least a quarter of the LP iterations. *The toy test is no evidence for leaf rows.* They found the best known cost on 52 of 63 generated models and the root's row alone on 49, which is within chance. The script of those models isn't among the files. The one toy script that is there takes its "duals of the tree" from a subgradient method at the root, without any tree. Its models are binary, with 50 to 104 columns, and its dives start at a random feasible point. Keeping rows from dive to dive was worse there, 20 of 96 against 29.
- **Decision:** Parked by the coordinator before the count, 2026-12-25. **This doesn't prove the idea wrong:** five files that shaped the design can't speak for others, and three of the ten pairs ran only before a fault in the last LP of a dive was repaired. The count needs at least 5 of 22 unseen files on which leaf rows bring the final cost clearly before today's lanes, and nothing in the looks points that way. Meeting it would land nothing by itself and would come too late for the milestone build. The reason to look at all still stands: in a count without lines on `c299d50cc` the final point comes after 0.7 of the time on 15 of the 26 finishing files of 5 s or more, although lanes ran.
- **Reopen if:** Dives find final points before the tree on files that weren't used for the design. Early leaf rows are no grounds: on mine-90-10 the first came after 0.06 of the LP iterations, the tree had the final cost after 0.55, and dives added nothing. The count to run then is written down in `RULE-heur46.md`, sha256 `f17e8d66…`: 27 files, of which 22 unseen, three arms, seeds 4601 to 4603, which are still unused. It runs on the kernel-on stack of that day, today `59bccc046`, to which the dives have not been moved.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aaec-3ce1-75b4-9116-5db9e2d67da8), [lanes thread](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), rule, scripts, looks and `heur46.bundle` in `c2:~/reports/T-01a2aaec-3ce1-heur46/`, HEUR-22, HEUR-35, HEUR-37, HEUR-44, HEUR-51, HEUR-52, HEUR-53, TREE-36

### HEUR-47 · Dives from the incumbent by propagation alone · Unexplored

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (subagent of the lanes and diving thread)
- **Cross-examined by:** the thread, which chose not to build it
- **Mechanism:** Treat the cutoff as a row that the incumbent breaks. Move one column towards lower cost, then mend each broken row with the column that costs least per unit mended, and propagate. A refuted step is forbidden and undone. No LP is needed, so a dive costs 0.02 to 1.6 ms on toy models against 2 to 13 ms for a box. Also called: dive-2, ejection chains with propagation.
- **Evidence:** No run in HiGHS. Walks between successive incumbents of seed 0 show how long such a chain has to be: a median of 6 to 17 right decisions on ran12x21, 14 to 52 on mine-90-10, 21 to 50 on ran13x13, 31 to 287 on neos-1430701, qiu and n7-3. The rule would take the known right step 0 to 1% of the time on mine-90-10 and 17 to 83% elsewhere. So the chance that one descent makes the whole chain is at most 1e-2 on mine-90-10 and ran12x21, and 0 on the other five files. Only one better point is known in each case, so these chances are lower bounds.
- **Decision:** Not built, because a late improvement takes too many right steps in a row.
- **Reopen if:** The count that is written down passes: from a point where a lane has stalled, dives alone must beat the same lane on at least 1 in 5 stall points and on at least 4 files. It needs five CPU minutes and no solve.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b), HEUR-22, HEUR-28, HEUR-32, HEUR-35, HEUR-38

### HEUR-48 · Start some plunges at the open nodes nearest to a new incumbent · Unexplored

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (subagent of the lanes and diving thread)
- **Cross-examined by:** the thread, which chose not to build it
- **Mechanism:** After each new incumbent, the next 32 plunges of up to 3 of the 8 workers start at the open node whose bounds exclude the fewest of the incumbent's integer values, and visit the incumbent's side first. The nodes are the tree's own, so nothing is searched twice. Also called: dive-3, `mip_search_near_plunges`.
- **Evidence:** No run. At most 29% of LP work lies above the final optimum (TREE-55), and the lanes hunt in the same place.
- **Decision:** Not built. With the lanes in place most of the gain it could have is gone.
- **Reopen if:** The lanes are dropped. The count is written as a patch that only logs (`count3.diff`, `score3.py`, about 8 thread-hours): the LP iterations it would have saved, less those it would have wasted, have to be at least 0.05 of the run, 0.03 without the best file, and more than for the best estimate and for a random order.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b), HEUR-22, PAR-29, TREE-16, TREE-51, TREE-55

### HEUR-49 · Dive rules of other solvers inside the lanes' boxes · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (lanes and diving thread), for the request of 2026-12-23 to hold HiGHS's dives against those of commercial solvers
- **Cross-examined by:** nobody outside the thread, which read the second seed apart from the first
- **Mechanism:** The lanes of HEUR-37 search each box depth first. They branch on the column with the largest product of expected gains and take the side that is expected to cost less. Eleven other rules took the place of this one: fractional (the column closest to an integer), guided (closest to the incumbent, towards it), coefficient (fewest locks on one side), vector length (least cost for each row of the column) and pseudocost dives (least expected loss); fractional, guided and pseudocost dives until the box has its first leaf only; the present column with the incumbent's side or the nearer side first; and a mix over the lanes. Also called: coefdive, guideddive, fracdive, veclendive, pscostdive.
- **Evidence:** A look without lines set beforehand. 26 saved states of 12 long files, seeds 0 and 1, seven lanes with 400 counted ms each, 624 runs. The measure is the gap to the best known point, as a share of the gap at the start and as a mean over that time. The present rule reads 0.403. Over it, fractional dives read +0.033 (0.002 to 0.065), guided +0.052 (-0.003 to 0.113), coefficient -0.008 (-0.044 to 0.032), vector length +0.039 (-0.002 to 0.080) and pseudocost +0.060 (0.005 to 0.116). Coefficient dives led by 0.049 at seed 0 and trailed by 0.033 at seed 1. The best of the eleven, the present column with the incumbent's side first, reads -0.039 (-0.128 to 0.020), better on six files and worse on five.
- **Decision:** Killed for the lanes: no rule beats the one that is there. For dives by the workers of the tree, HEUR-22 and HEUR-45 stand.
- **Reopen if:** A rule leads by at least 0.05, with its whole interval below 0, on states of files that were not used here.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b), HEUR-22, HEUR-37, HEUR-43, HEUR-45

### HEUR-50 · Lanes before the first solution: charge for broken rows · Parked

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (lanes and diving thread), for a question of the root-to-proof thread
- **Cross-examined by:** the root-to-proof thread priced the same rows on its own files, and the coordinator repeated that price on another machine with the same result
- **Mechanism:** The lanes of HEUR-37 need a solution to search around. If HiGHS has none when its root LP is solved, round the LP point with propagation and give every row slacks that cost as much as the row is broken. The rounded point then solves the model with slacks, and lanes improve it until no slack is left. When 100 boxes have been searched to the end without a gain, the rows that are still broken cost more. HEUR-26 repaired such rows with one sub-MIP. Also called: slack form, start search, `phase1.cpp`, rule 100.
- **Evidence:** A program outside the solver, on the lanes of `d260a834c`: seven lanes, 5 counted seconds each, seeds 1 to 3. *What it finds:* a solution on 19 of 27 permitted files, and the best known one on every seed on 22433, ab71-20-100, acc-tight2, aligninq, mod010, neos-555001, nh97_potential, nh97_tension, supportcase17 and swath2. It finds none on acc-tight4, acc-tight5, neos-3373491-avoca, neos-3761878-oglio, neos-5075914-elvire and neos-5078479-escaut, and none in 12 s on fhnw-binpack4-77 and neos-5125849-lopori. *What that could save at most:* the 2x head `8295a31e6` with TREE-62 against itself with the optimum as start solution, 43 permitted files of a second or more, 8 threads, zero gaps, seeds 1 to 3, wall time on b2 beside other jobs, read once. The search would run only where the head has no solution when its root LP is solved, on 13 files on most seeds. Charged its own CPU seconds there, and then as fast as the run with the optimum, **it reads 0.947 (0.894 to 0.988), and 0.968 (0.933 to 0.993) without nh97_tension.** Eight files carry that, nh97_tension with 0.38 and swath2 with 0.55. **The margin to the lines is smaller than the noise.** The runs of the head take the paths of an earlier count, when b2 was quieter, and with their seconds of that time it reads 0.959 and 0.972. By the work clock it reads 0.925 and 0.951, but that clock counts 4 to 8 times the seconds on neos-5051588-culgoa. The root-to-proof thread's price is 0.959 to 0.968 of the counted critical path on 126 files, and 0.940 to 0.950 on the 79 of a second or more. With the optimum for free on those runs it would read 0.732 (0.550 to 0.921). Over half of the difference is acc-tight4 and acc-tight5, where the search finds nothing. If it also closed those two after 4 CPU seconds, the ceiling would read 0.922, and 0.942 without the best file. *Where lanes should start:* at HiGHS's own first solution, as they do now. On the 40 files that have one, seeds 1 and 2, the mean gap to the optimum over a lane's first 3 counted seconds is higher by 0.075 (0.029 to 0.141) from the slack form, and by 0.003 (0.002 to 0.005) with half of the lanes on each. That leaves out the time until HiGHS has its solution. *An optimum from the start, all 43 files:* 0.488 (0.322 to 0.692). A split made after the runs puts most of it in seven files that then need no tree, at 0.040 (0.017 to 0.120): 22433, acc-tight4, acc-tight5, neos-555343, neos-555424, neos-935769 and nh97_tension. The other 36 read 0.793 (0.660 to 0.917). HEUR-44 read 0.817 on files that still need a tree, before HiGHS had lanes. An earlier count of these ceilings is void, because its head lacked TREE-62 (MEAS-16). neos-5075914-elvire is banned since 2026-12-25: 19 of 26 files without it. It isn't in the runs of the ceiling.
- **Decision:** Parked by the coordinator. The count meets both lines, 0.95 with the interval below 1 and 0.97 without the best file. With the seconds of the earlier runs it misses both, and a build would get less than this ceiling. `speedup` can't show so small a gain. Nothing was built into the solver.
- **Reopen if:** A batch of small heuristic changes has a free switch, or the ceiling repeats on fresh seeds at 0.95 or below.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b), [root-to-proof thread](https://ampcode.com/threads/T-01a2a480-4bd0-74c6-a109-7fdfcd5d7a40), HEUR-12, HEUR-26, HEUR-29, HEUR-37, HEUR-38, HEUR-44, CON-31, MEAS-16

### HEUR-51 · Lanes that take fresh LP points after a stall · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (thread on primal heuristics beyond HEUR-37)
- **Cross-examined by:** the coordinator (Opus 5.6), which accepted the lines, the files and the stop before any figure was read, and repeated the reading of the LP iterations from the logs
- **Mechanism:** The lanes of HEUR-37 copy the workers' LP points, the bounds and the branching costs when the incumbent changes, and sleep after 100 boxes without a gain. In a long wait they work with old copies or sleep. With the change all lanes begin again at the incumbent with new copies once a set number of boxes has ended since the last copy. Counted boxes decide, so runs should repeat. Also called: refresh, stale inputs, `LN_REFRESH`.
- **Evidence:** What suggested it is one count without lines: 80 permitted files, seed 1, 8 threads, 120 s, `c299d50cc` with a log. On files of 5 s or more, lanes sleep 0.184 of the time before the last improvement. On 39 files the best LP point flags 0.80 of the columns that change in the next better point, at a size of 0.31 of the free columns, and on 14 of them the lanes had a single LP point in the longest wait. *The look*, `LOOK-refresh.md`, sha256 `59dfd781…`, a development look with its lines set beforehand: a refresh after 200 boxes, one build with a switch on `c299d50cc`, the 44 finishing files of that count that a refresh can reach, seeds 1 and 2, 8 threads, zero gaps. Lines on the counted critical path: below 0.97 goes on to fresh seeds, 1.00 or more ends it. **It reads 1.013 (0.990 to 1.045), and 1.017 without the best file.** LP iterations read 1.007 (0.952 to 1.068), and 1.004 (0.946 to 1.065) with discarded ones. neos-935769 gains most, 0.864; neos-555424 and neos-555343 lose most, 1.503 and 1.495. *Why:* lanes took fresh points in 82 of the 88 runs, and in 63 of these the search ended on the same path as without them. The first count had rococoC11-011100, banned since 2026-12-25. Without it lanes sleep 0.163 of that time, and the best LP point flags 0.81 on 38 files. The look didn't use it.
- **Decision:** Killed. On these files fresher LP points rarely lead a stalled lane to a better solution. It is the third change to what a lane does that ends without a shorter solve: HEUR-52 found nothing better than today's lanes on saved states, and HEUR-53 missed its line.
- **Reopen if:** A count shows that a refresh brings better points on most of the files where the search waits longest.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a6ed-cc72-71a4-bb24-512734e34ec5), HEUR-37, HEUR-52, HEUR-53

### HEUR-52 · Lanes that move sideways, and other kinds of boxes · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (thread on primal heuristics beyond HEUR-37)
- **Cross-examined by:** nobody outside the thread
- **Mechanism:** The lanes of HEUR-37 take strictly better points only and draw four kinds of boxes with equal chance. Six changes, one at a time: after 20 boxes without a gain a lane goes to another point of the same cost, found under noise on the costs of the box (plateau), or to one that costs up to 0.1 or 0.5 of the gap more (slack1, slack5); boxes made of whole rows; balls that start at a column which is paid for; and drawing the kinds by what they have gained (bandit). A seventh lets lanes go on after 100 boxes without a gain. Also called: walks, annealing, `LN_WALK`, `LN_SLACK`, `LN_ARMS`, `LN_BANDIT`, `lanebench`.
- **Evidence:** A look without lines set beforehand. Saved states of 40 permitted files, mostly the one whose incumbent the search kept longest, from `c299d50cc` at seed 1; seven lanes, 1 counted second each, two draws. The measure is the gap to the best point of that solve, as a share of the gap at the start and as a mean over that time. Today's lanes read 0.609. Over them: plateau +0.026 (-0.015 to 0.076), slack1 +0.031 (-0.019 to 0.087), slack5 +0.042 (0.000 to 0.094), rows +0.010 (-0.049 to 0.068), paid +0.008 (-0.021 to 0.038), bandit -0.014 (-0.074 to 0.044), no sleep -0.014 (-0.035 to 0.001). The lanes do move: on neos-555343 829 times in 1,452 boxes, without a gain.
- **Decision:** No change beats today's lanes, and the walks lean the wrong way. One counted second is short: on the longest waits a lane has 2 to 20. The boxes had the two defects that HEUR-53 repairs, in every arm alike.
- **Reopen if:** One of them leads by at least 0.05 with its whole interval below 0, on states of files that were not used here.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a6ed-cc72-71a4-bb24-512734e34ec5), HEUR-18, HEUR-33, HEUR-37, HEUR-49, HEUR-51

### HEUR-53 · Cheaper boxes for the lanes: idle row scans and singular bases · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (thread on primal heuristics beyond HEUR-37)
- **Cross-examined by:** the coordinator (Opus 5.6), which read both commits and checked the runs that failed to load before it allowed the scoring
- **Mechanism:** Two defects in the boxes of HEUR-37, repaired in separate commits. *Scans:* a box fixes thousands of columns one by one, and a row was scanned after nearly every fixing if it holds a continuous column, although a bound that takes less than 0.3 of a continuous range is refused. The box now has the rule of `HighsDomain`, and a scanned row no longer queues itself again with its old limits. *Basis:* the first LP of a box starts from its part of the root's basis, which is almost always singular, so that the kernel started from the slacks. The part is now made triangular. Also called: `LN_SKIP`, `LN_BASIS`, `triangulate`, capacity, idle scans.
- **Evidence:** Development on 43 saved states of 40 permitted files, seed 1, seven lanes, 1 counted second, two draws; no lines. The measure is the gap left, as a share of the gap at the start and as a mean over that time. The stack reads 0.639. The scans alone read -0.062 (-0.120 to -0.016) over it. With a repaired basis, there also carried over from earlier boxes, they read -0.081 (-0.152 to -0.013). On 63 other states of 37 of the files, which nothing was tuned on, both repairs without the carrying read -0.049 (-0.104 to 0.000). A cap that starts only after the first LP adds -0.025 (-0.074 to 0.011) there and is dropped by the condition set for it. On uccase8 seven lanes made 14 boxes in 3 counted seconds and make 1,095. On most small files the scans change nothing. *Answers:* in 860 boxes no integer bound and no refused fixing differs; in 1,695 boxes the first LP ends at the same optimum as from the slacks, or both find none below the cutoff, with 0.59 times the pivots. *In the solver*, seed 1, 8 threads, 20 permitted files, no line for a gain: the counted critical path over the stack reads 1.014 (0.982 to 1.049) for the scans, 1.023 (0.988 to 1.062) for the bases and 1.013 (0.969 to 1.062) for both, and LP iterations 1.011, 1.008 and 1.052 (0.954 to 1.175). With both, the final solution comes sooner on 7 files and later on 4. *The rule*, `RULE-boxes.md`, sha256 `d30c9b57…`, on fresh seeds 5321 and 5322, 8 threads, 30 s: 29 larger files chosen for many continuous columns. The measure is the gap to the best point of any run, as a mean over counted time. Line 1: at most 0.90 of the stack's with the whole interval below 1.00, and at most 0.95 without the best file. **It reads 1.050 (0.944 to 1.189), and 1.072 without the best file: missed.** *A fault of the scorer, found after that reading:* it placed points that were found inside a round or beside lanes at the root too early, more often for the stack (24 runs against 16). Placed right, the figure is 0.940 (0.883 to 0.991) to 0.946 (0.895 to 0.993), and 0.961 to 0.962 without the best file. That misses line 1 too. HiGHS refuses to load 2 of the 29 files, for coefficients of 1e15 and more, in both arms alike; each counts as 1. **Without the files banned since 2026-12-25:** line 1 reads 1.051 (0.937 to 1.210) on 27 files without n9-3 and neos-5075914-elvire, and 1.075 without the best file. With the points placed right it is 0.934 (0.873 to 0.987) and 0.956, where 0.940 and 0.961 stood. It is still missed. In the look on unused states 61 states of 36 files remain without rococoC11-011100, at -0.051 (-0.107 to -0.001) for both repairs and -0.026 (-0.078 to 0.011) for the cap.
- **Decision:** Killed as built. The boxes are cheaper and no answer is lost, but the search hardly gains: with the points placed right, the mean gap is 5% to 6% smaller on files chosen for many continuous columns, and look 3 showed no shorter solve. The 50 files that finish were not run, because the rule stops at a missed line 1. By the rule the miss is final for these two commits.
- **Reopen if:** Someone writes the boxes anew for another reason. Then both repairs belong in from the start, under that change's own rule.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a6ed-cc72-71a4-bb24-512734e34ec5), `794d433cc`, `f678cfbc5`, HEUR-37, HEUR-49, HEUR-51, HEUR-52

### HEUR-55 · Let a sub-MIP start its own sub-MIPs after an improving point if 60% of the columns are fixed · Killed

- **Theme:** Primal/LNS
- **Proposed by:** ERGO-Code/HiGHS #3970; brought here by Opus 5.6 (thread on ideas outside the node LP kernel)
- **Cross-examined by:** the coordinator (Opus 5.6) changed the line and accepted the definitions before any run
- **Mechanism:** Inside a sub-MIP, RENS and RINS dive instead of starting a nested sub-MIP once the sub-MIP has found an improving solution. Upstream #3970, merged on 2026-12-23, keeps that only below a fixing rate of 0.6. Our fork has one more condition, a nested sub-MIP that has returned before, and it stays. Also called: nesting, nested LNS, `nestedLnsReturned`, #3970.
- **Evidence:** `RULE.md`, sha256 `049269e0…`, before the run. `a4c26e36e`, the 19 long files, 8 threads, zero gaps, seed 0, 60 s; 18 files finish. The logging build takes the same path as the base in 14 of 14 pairs of runs. **The test alone blocks 4 of 606 nested calls, 0.7%, and at least 5% on one file.** 2 of 279 RENS calls and 2 of 327 RINS calls. 258 calls start a sub-MIP, 316 are blocked because a nested sub-MIP has returned before, 15 have an improving point and a fixing rate below 0.6, and 13 have a rate below 0.1. The 606 calls reach the test 810 times.
- **Decision:** Killed by its line, 5% pooled and on at least three files. The fork's own condition, that a nested sub-MIP has returned before, stops 79 times as many calls, so the change from upstream would reach almost nothing here.
- **Reopen if:** The condition on nested sub-MIPs that have returned goes, or a count on other permitted files finds at least 5% of the nested calls blocked by this test alone.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), [brief](https://ampcode.com/artifacts/ideas-outside-the-kernel-8fb9d0a5-435d-4af9-b277-53d55e0224e4), [upstream #3970](https://github.com/ERGO-Code/HiGHS/pull/3970), HEUR-04, HEUR-05, HEUR-19

### HEUR-56 · Feasibility Jump on the original model while presolve runs · Active

- **Theme:** Primal/LNS
- **Proposed by:** Claude (thread "good plans quickly")
- **Cross-examined by:** none recorded
- **Mechanism:** Trivial points and Feasibility Jump start after presolve today. Run them on the original model on a thread that waits during presolve, report what they find, and return it if a limit stops the search first. The search never sees the points, so its path can stay. Also called: early search, `HighsEarlySearch`, arm O.
- **Evidence:** Count 1b: 0.839 (0.781 to 0.894) of HiGHS's penalty until its first solution, 0.850 without the best file. A point on 27 of 98 files, at least 1 s ahead of HiGHS on 14. A prototype on `2d12c4104` changed the path at 8 threads on 18 of 27 development files read: its open task makes `HighsMipSolver::ownThreads()` false, so the root has no lanes. The build, `1e4ae2e03`, ends the search before the root node and keeps the path on 62 of 62 development files. With the dives of HEUR-57 it reads 0.515 (0.438 to 0.601) of the penalty without it, on 80 files that this track had not run, and the MIP search's own first solution comes 0.6% later. Contradictions: an early solution that shows a result to be wrong makes HiGHS solve the model again. On two stored failures, `bank/upstream/wrong-false-optimal-1c1040a9` and `wrong-false-optimal-85f0b6e6`, the result was the exact optimum and the early point was better by 4 and 2 units only because it missed the row by 4e-7 and 7.2e-7. Whether that happens depends on time. A higher threshold can't separate such points, since a tolerance on a row is worth whole units with integer columns. None of the generated models and none of the 62 development files contradicted. A repair, not tested: `d8e3ae59b` on `1e4ae2e03`, local. Only a point that keeps every row and bound in doubles, without a tolerance, can deny a result. The others are still reported and returned at a limit. That leaves the check on most large models: 26 of 32 early points on development files hold without a tolerance, 13 of the 19 with continuous columns, and the other 6 miss by 4.7e-10 at most. Where the point misses, HiGHS behaves as it does without the search.
- **Decision:** `1e4ae2e03` joins the build of 27 December, off by default. The coordinator ruled on 25 December that one contradiction by the tolerance keeps it off. The repair joins the same build as `1ce2b5a46`. It was tested on `30fc4076b` on 26 December by `RULE-strict.md` (sha256 `51484147…`, hashed on 25 December at 11:16Z before a build of it had run), and **S0 to S5 hold**. S0: a control shows that the check still acts. S1: off keeps the path on 62 files at 8 and 1 threads. S2: four gate batteries with at least 1,000 runs with a solution each, and both sanitizers with 300, 0 failures, seed 1983. S3: no contradiction stands against a right result. S4: on keeps the path at 8 threads. S5: on 40 larger files at least half of the early solutions need no tolerance; it was 19 of 25. S6, not run yet: `speedup t8` says nothing "slower". It lands on S0 to S5. It may go on by default with S6, if on also keeps the path on the 41 files of the HEUR-04 tail check and adds at most 3 s before the root node on each (S4b, `RULE-strict-2.md`). Otherwise a full tail check is owed first. **S4b failed as first read, on ab67-40-100 and tanglegram4, so the option stays off and the full tail check is owed.** The reader took the early search's own trivial solutions, printed as z and u, for lines of the search. With that corrected all 41 files keep the path and the most time added is 1.24 s, but the correction came after the result, and the coordinator keeps the first reading.
- **Reopen if:** Not needed while it is active.
- **Links:** HEUR-02, HEUR-28, HEUR-57

### HEUR-57 · Fix-and-propagate dives on the original model, before any LP · Active

- **Theme:** Primal/LNS
- **Proposed by:** Claude (thread "good plans quickly")
- **Cross-examined by:** none recorded
- **Mechanism:** Fix the integer columns one by one, propagate, turn a column once when a row breaks, and let a short jump repair the end. One LP sets the continuous columns. Later dives have to beat the lane's best point. Seven lanes with other orders and values, at most 5 s each. Also called: arm E; arm D is the same on the presolved model.
- **Evidence:** Count 1b: with the jump, 0.652 (0.561 to 0.743) of the penalty with the jump alone, 0.675 without the best file. A point on 59 of 98 files, at least 1 s ahead of HiGHS on 38, 14 of them files where HiGHS has none in 60 s. No point on 39 files; HiGHS finds one on 16 of those. Arm D reads 0.783 and isn't built. *Repairing a dead end, `RULE-repair-1.md` (sha256 `313b1dec…`, hashed before the count):* where both values of a column fail, shift fixed columns of the broken rows, each time the one that breaks the others least, and propagate again, at most five times a dive. cuOpt does this too; the code is new. Same 98 files, four lanes of 3 s, seeds 1 to 3. **Two files gained a first solution, neos-1593097 and sct32, and none lost one; the line was three.** Runs with a point went from 181 to 188 of 294. The mean penalty over the 3 s was 0.978 (0.929 to 1.028) of that without a repair, better on 23 files and worse on 20.
- **Decision:** Built with HEUR-56 in `1e4ae2e03`, as four lanes at 8 threads for at most 3 s: more lanes than half of the threads found little more. It joins the build of 27 December, off by default, for the reason given there. Repairing dead ends is parked by its line and not built.
- **Reopen if:** Not needed while it is active. For the repair of dead ends: a cheaper one. Each repair starts the dive again, which may be why 20 files got worse; that wasn't checked. The count took each lane's thread as free. In the build presolve takes up to 1.8 times as long on c2, where 12 threads share 6 cores, and as long as before if each thread has its own core.
- **Links:** HEUR-29, HEUR-38, HEUR-47, HEUR-50, HEUR-56

### HEUR-58 · Give the early search's solution to the MIP search before the root node · Killed

- **Theme:** Primal/LNS
- **Proposed by:** the coordinator (Opus 5.6), as a question to the new adaptive mechanisms thread
- **Cross-examined by:** the coordinator read the rule, the readers and the probe before the count. It counted the 310 rows again with its own script and got the same figures
- **Mechanism:** The search of HEUR-56 and HEUR-57 ends before the root node, and the MIP search never sees its solutions. Hand over the best one between presolve and setup, as a start solution, so that it can fix columns, prune nodes and save heuristics. Presolve can cut that very point off (5 of 32 development files); its value is a valid cutoff all the same. HEUR-44 and HEUR-50 gave the optimum instead. Also called: early point, `RULE-early-gain`, arm `start`, `996-3`.
- **Evidence:** A ceiling: the point is free. `1bf797e86` with a probe, node LP kernel on, 8 threads, zero gaps, 60 s of search, seeds 9301 to 9305. 52 permitted files drawn by hash, 39 of them large or hard; `1e4ae2e03` has a point on 31, and the others count as 1. A pair is read by the counted critical path until both runs have the same gap. **Path 0.921 (0.817 to 0.999) over 51 files, and 0.966 (0.924 to 1.008) without fhnw-binschedule2, which reads 0.084; the line was 0.95 with the interval below 1, both times.** LP iterations 0.899 (0.752 to 1.017), and 0.965 (0.899 to 1.036). On the 38 large or hard files the path reads 0.912, and 0.973 without the best file. No run dropped a solution, no answer is wrong. *Read after the verdict:* the gain is in the solutions and not in the bound. The final dual bound is higher with the point in 19 pairs, lower in 19 and equal in 114. The final solution is better in 47 pairs, worse in 32 and equal in 73, if the run without the point is credited with it. 143 of 310 runs were still at the root when they ended. Development, 62 files, seeds 1 to 3: 0.954 (0.898 to 0.993), and 0.978 without the best file.
- **Decision:** Closed by the rule: line 1 is missed without the best file, and a build would get less than this ceiling. No option was built. The early search keeps its worth for the user, who has a solution sooner.
- **Reopen if:** An early search finds clearly better solutions on large files than `1e4ae2e03` does. Then count again on fresh files, since these 52 are seen now.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [early search](https://ampcode.com/threads/T-01a2ab16-51b9-7525-a156-47144197c8fb), HEUR-12, HEUR-17, HEUR-44, HEUR-50, HEUR-56, HEUR-57, PAR-78

### HEUR-59 · Charge the lanes more for boxes on large models · Killed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (thread on ideas outside the node LP kernel), after a profile of 45 long models
- **Cross-examined by:** the coordinator (Opus 5.6) set the lines before the count and read its table
- **Mechanism:** HEUR-37's lanes should use only idle time, but on some large models the search waits for them. The counted clock was thought to charge a box too little there: a matrix entry costs the same whatever the size of the model, `setBounds` pays for half of a column, and `fixColumns` pays nothing for a column that is fixed already. New prices would make a lane stop sooner. PAR-68 asked for even prices of the main thread's work at the root; this is about the lanes' own. Also called: lane prices, `lanes/price`, `MT_LANE_LOG`.
- **Evidence:** *Profile, `1bf797e86`, 8 threads, 300 s, seed 0:* in 3.0% (1.1 to 5.9%) of the wall of 45 models only lanes work, and on seven of them it is more than 5%. *Count, log-only build `c65247844`, 100 s:* **a counted second of a lane takes 0.80 s on those seven files and 0.75 s on five controls, a ratio of 1.06 against a line of 2.** The seven range from 0.24 on neos-1603965 to 1.39 on neos-4966258-blicks, the controls from 0.61 to 1.08. Single steps are uneven: over the 14 files with a log, starting a box's LP takes 2.6 to 7.0 s for a counted second and searching it 0.1 to 1.1. Lanes alone still hold 49.5% of the wall on neos-565672 and 11.4% on opm2-z12-s8.
- **Decision:** Killed at its count. No price was changed. Lanes aren't charged less on the files where the search waits for them, so new prices wouldn't end the waiting.
- **Reopen if:** Another reason for the waits is found and a price of a single step is part of it.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), HEUR-37, PAR-68, PAR-77

### HEUR-60 · Feasibility Jump updates the moves of a row's variables in one loop · Landed

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (thread on ideas outside the node LP kernel)
- **Cross-examined by:** the coordinator (Opus 5.6) read the commit and found no fault
- **Mechanism:** When a variable jumps, the moves of the other variables of each of its rows change. Each of them looked up the row's sense, side and weight again. They are now read once a row, with one loop for each sense. The arithmetic and its order are the same. Also called: `ac7d1d938`, `s1`, `e804af3d2`.
- **Evidence:** 19 long files, 1 thread, kernel on, on the older base `ea7d1f04b`: 0.99818 of the instructions pooled, neos-885086 0.975, at most 0.9998. In the batch with CUT-76 every path is the same on 69 files at 1 and 8 threads.
- **Decision:** **Landed on `master` on 2026-12-26, [`4dde1b88f`](https://github.com/mark-lawrenson/HiGHS/commit/4dde1b88fff4a3ea0b91ee9b6e2562520e73c90a), in the batch that ends with [`977c8cade`](https://github.com/mark-lawrenson/HiGHS/commit/977c8cade125ebe352cb5ef8199cf0c9a2de5811).** Its lines and the speed guard are those of CUT-76.
- **Reopen if:** Not applicable, it landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), HEUR-07, CUT-76

### HEUR-61 · Lane boxes: a row in one cache line, and its data asked for ahead · Active

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (thread on C++ performance)
- **Cross-examined by:** the coordinator (Opus 5.6) approved the lines of both runs
- **Mechanism:** The lanes propagate inside boxes, and a box read each row from several arrays. Now all that a row needs lies in one cache line, and the lane asks for the next columns and rows before it reads them. HEUR-53 looked for idle row scans; this changes only where the data lies. Also called: `442d6dd06`, `HighsBox.h`, `HighsLane.h`.
- **Evidence:** `442d6dd06` on `422d9af6a`. *First run,* `LINES-cycles2.md`, sha256 `6726a201…`: time to the same log line, 8 threads, three seeds, on the three of 23 profiled files whose solve waits for lanes in more than 10% of the wall. neos-565672 0.664 (0.532 to 0.830), neos-4966258-blicks 0.889 (0.729 to 1.085), neos-4736745-arroux 1.080 (0.864 to 1.351) against a limit of 1.02. Other jobs ran on the server. In a benchmark of the box code alone, on one core, arroux takes 0.89 to 0.91 of the time with equal results. The script that read the log lines was repaired after this run: it had called one pair another path, and a full solve of that case is the same line by line. *Second run,* `LINES-boxes4.md`, sha256 `3009d165…`, new seeds on a server with no other job: the script reported another path on neos-565672 seed 5 and stopped, so no speed was read for any file. That report was false. The 90 second limit had stopped both runs, and the script took a closing line of a stopped run, which shows where the clock cut it off, for a step of the path. All lines before the stop are the same. On another server two runs of `422d9af6a` and two of `442d6dd06` on that seed are the same line by line to the end, 481,433 LP iterations. The old build against itself on arroux reads 0.999 (0.982 to 1.017). *Third run,* [`LINES-boxes5.md`](../lane-boxes/LINES-boxes5.md), sha256 `1e99ae2c…`, `581c2a9c1` on n46 `3c1805375`, seeds 21 to 28, on a server with no other job: neos-565672 0.811 (0.756 to 0.870), neos-4966258-blicks 0.971 (0.966 to 0.975), neos-4736745-arroux 0.996 (0.993 to 0.998). All 24 pairs are on one path as far as both runs got; for neos-565672 seed 24 that is the first 7 seconds. Paths on 69 files, node-LP kernel on and off: at 8 threads no file on another path, and at 1 thread none either, with pooled instructions of 0.99991 with the kernel on and 0.99992 with it off, highest file 1.00026.
- **Decision:** Active: both parts of the line are met, and the boxes join the trial build n47. They are not on `master` yet, and the gates of n47 are still to come. The gain is the time on three files chosen because their solve waits for lanes, and not a mean over a benchmark. The first run missed its line on arroux, with an interval that doesn't tell a slowdown from noise. The second missed its line by a fault of the script that read it, not of the boxes, and was not read again.
- **Reopen if:** Open now. If a gate of n47 fails because of the boxes, they leave it until that is repaired.
- **Links:** [thread](https://ampcode.com/threads/T-01a2acd0-4e66-7778-8669-d37a3b0bb4a0), HEUR-53, HEUR-59

### HEUR-62 · Cheaper sub-MIP setup on the same path · Killed

- **Theme:** Primal/LNS
- **Proposed by:** the coordinator (Opus 5.6), after a profile in which sub-MIPs were the largest serial phase at 8 threads
- **Cross-examined by:** Opus 5.6 (thread on wrong answers) counted it before writing code
- **Mechanism:** Every sub-MIP copies the model, builds a new solver, presolves and sets up its search before it starts its root node. Remove work that is done twice there and keep status, bounds, nodes and LP iterations the same.
- **Evidence:** HiGHS `3f6a80029`, node LP kernel on, the 19 long files, seed 0, 1 thread, zero gaps, one `perf` sample for every 20 million user instructions, 168,170 samples, all solves Optimal. **Everything before the root of a sub-MIP takes 1.8% of the instructions summed over the files, and 2.3% as the mean over files; the line, set before the count, was a saving of 1.0% of the sum.** Presolve takes 1.76% and copying, construction and setup 0.06%. The work found twice, where enumeration and probing each prepare the model and tidy the clique table, is about 0.3% at most. neos-3703351-marne has the largest share, 11.5%, and mine-166-5 has 9.3%. *One seed, and instructions, not time.* Leaving out the second preparation wasn't tried.
- **Decision:** Killed before any code. More than half of all sub-MIP setup would have to go, and it is spread over many functions.
- **Reopen if:** Presolve in sub-MIPs takes more than 4% of the summed instructions on a wider set of files, or one function in it takes more than 1%.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), report `b1:~/T-01a2a1b4-04ec/subsetup/REPORT.md`, sha256 `e5d712fd…`, with the raw stacks in `out/`, HEUR-13, PRE-38

### HEUR-63 · Lane boxes that grow while they find nothing · Active

- **Theme:** Primal/LNS
- **Proposed by:** the coordinator (Opus 5.6) and, independently, Opus 5.6 (thread on good solutions fast)
- **Cross-examined by:** the threads on C++ performance (the code) and on good solutions fast (the reading) checked each other's part before a run; the coordinator approved the proposal
- **Mechanism:** The work limit of a lane's box is fixed at 5, 10, 20 or 40 counted ms by the number of the lane, and a lane sleeps after 100 boxes without a better point. Now the limit doubles after 25 such boxes, up to four times (16x), the marks of kinds that were too large are cleared with each step, and the 100 quiet boxes count at the last size only. A better point doesn't take the growth back. HEUR-52 let lanes go on after 100 quiet boxes at the same size, which read -0.014 (-0.035 to 0.001); here the boxes get larger instead. Why x2 after 25 and not x4 after 100, chosen before any reading: it reaches 16x after 375 first limits of lane work instead of 500, and in a round a lane gets half of the time that is left after its worker. Also called: `kMaxDoubled`, `ccc7d8f81` (the older x4 draft).
- **Evidence:** `089f3164f` on the n47 candidate `085836ce3`. *Before it,* a ceiling without a line, one seed, 20 development files, the tree stopped and a lane on each of 8 threads for 30 s: boxes of 16x from the start were better than today's on 14 files and worse on 3, D -0.204 (-0.329 to -0.083). That says nothing about lanes at their usual share or about the cost to the tree. *Paths,* 69 files, seed 1: with the number of steps at 0 no file is on another path, at 1 and 8 threads, node-LP kernel on and off. With growth two runs at 8 threads are the same on all 69, and 5 of them leave the path of the base. *First reading,* `RULE-grow-1.md`, on the same 20 files, which are seen, so it can only park: from one state of a normal solve at 20 s of counted path, 60 s more with growth and without. Parked if the mean of D, the incumbent's distance to the best known value, isn't below that of the control, if the bound closes over 1.5 points less of the gap, or if lanes get above the first size on fewer than 5 files. The rule was `42ab9c27…`. On 26 December at 05:00Z, before any run, its paragraph on cost was changed with the coordinator's yes, from b4 after another reading to b5 without that order; it is `49f15397…` since. Nothing else in it changed. Result, 18 files that count in 14 MIPLIB groups, no faults: D -0.079 (-0.201 to -0.003), better on 9 files and worse on 3; the bound closed 2.96 points more (-1.86 to 7.26); lanes got above the first size on 17 files and to 16x on 15. **One file, ta1-UUM, carries most of it: without it D is -0.026 (-0.059 to 0.005)**, worked out afterwards. On 5 files growth stays on the path of the base. Lanes did 828 counted seconds of work instead of 450, and a second of counted path took 0.47 s against 0.49 s. The control was the mean of today's lanes and an arm `seed` with other random numbers in the tree. That arm was weak: it took the same path as today's lanes on 9 of the 18 files, so it hardly shows noise. The arm with growth also begins every lane again at the fork, so part of the gain can come from that.
- **Decision:** Active: the first reading didn't park it, and could not pass it. The passing reading is set in `RULE-grow-2.md`, sha256 `9579fccb…` (`7f99b08d…` before its paragraph on power was corrected, before any run): 40 files that no lane change has seen, two seeds of the solve in place of the arm `seed`. D has to be below 0 with its whole interval, and below -0.02 without the best group; the bound may lose 1.5 points at most (interval above -4); and growth has to beat lanes that only begin again. Then come LP iterations, the gates, the tail check and `speedup t8`. Nothing so far says that a solve gets shorter.
- **Reopen if:** Open now.
- **Links:** [code](https://ampcode.com/threads/T-01a2acd0-4e66-7778-8669-d37a3b0bb4a0), [reading](https://ampcode.com/threads/T-01a2ab16-51b9-7525-a156-47144197c8fb), rule, probe and reader in `b1:~/handout/980-grow1/`, HEUR-37, HEUR-52, HEUR-59, HEUR-61

### HEUR-64 · Heuristics in the tree choose their neighbourhood by what has paid · Parked

- **Theme:** Primal/LNS
- **Proposed by:** the owner asked for adaptive heuristics; designed by Opus 5.6 (thread on good solutions fast)
- **Cross-examined by:** the adaptive-search thread (the payoff rule, and corrected best values); the coordinator approved the line's place and servers
- **Mechanism:** A policy on the layer of STR-11, option `mip_search_adapt`, off by default. Where RINS would run at a node of the tree, it draws one of five neighbourhoods of the incumbent and solves it as a sub-MIP: RINS, a ball in the graph of rows and columns, random columns, columns that differ between recent incumbents, or columns that differ from the relaxation. Each is drawn in proportion to the better solutions it has found for its work on this model, with older calls counting less, and none is ruled out. Its size grows when a sub-MIP was searched in vain and shrinks when one stopped at a limit. Sub-MIPs may go beyond today's effort while they pay, up to a third of the work, and get less after 40 in a row without a better solution. **A sub-MIP pays only if it closes more than a ten-thousandth of the gap:** many return the incumbent again, better by a rounding error, and a first build counted those as paid. HEUR-16 and HEUR-04 changed how much effort heuristics get; this changes where it goes. Also called: adaptive LNS, `HighsPayoffPolicy`, `HighsNeighbourhoods`.
- **Evidence:** *Ceilings without a line,* one seed, 20 development files, the tree stopped and one kind of work on all 8 threads for 30 s from the same state; share of the gap to the best known value that is left, less that of the tree (0.833): ball -0.327 (-0.488 to -0.163), relaxed -0.209, crossover -0.187 and random -0.187 (all three clear of 0), RINS +0.006. So the ball starts with half of the draws. *First reading,* `RULE-policy-1.md`, sha256 `f4d5f3dd…`, written before any run, commit `a819aa70a` with a probe: from one state at 20 s of counted path in the tree, 60 s more in four arms, on permitted files that no build with a policy had seen. `adapt` stays within today's effort, `beyond` is the policy as built, `base` and `seed` are the control. An arm passes if the 97.5% interval of D, the incumbent's distance to the best known value, is below 0, and the bound loses at most 1.5 points (interval above -4). **Neither arm passes: line 1 is unresolved for both, line 2 is met.** 40 files, 32 groups, read once. `beyond`: D -0.016 (-0.042 to 0.002), the bound -0.28 points (-1.04 to 0.43), D better on 7 files and worse on 4. `adapt`: D -0.012 (-0.036 to 0.004), the bound +0.12 (-0.42 to 0.75), better on 7 and worse on 3. The line's author had expected -0.05 to -0.10. The one early look, after 20 files, could only park and read -0.045 and -0.036. Two files were faults, snip10x10-35r1budget17 and ns1849932: 400 s of clock ended them before 60 s of counted path, in the control too, and the next files of the list took their places. *Why so little, worked out afterwards:* **on 25 of the 40 files no sub-MIP could help within the 60 s.** The main cause is the start-up of the parallel tree (PAR-25): RINS and RENS stay off there for about the first 1,127 nodes, whatever the policy says. Large models take most of the minute or more for that. On 23 files the first full round didn't end within the 60 s. On the other two, tbfp-bigm and neos-827015, the effort rule stopped them after sub-MIPs that brought nothing. On 15 files none ran up to the end of the run. On 10 the first ones ran, 8 to 14 of them in the base, in a round that began 31 to 54 s after the fork and ended after the 60 s, up to 125 s later. A round hands over its solutions only when its last worker is done, so nothing they found could count. (This entry first said that no sub-MIP ran on any of the 25, and gave the effort spent at the root as the cause. The count had left out the round that crosses the 60 s, and the cause hadn't been checked in the code.) "Reopen if" has the split. All four arms of a file ran on one server: b4 for the files at places 1 to 23 and 46 to 65 of `policy.files` and 72, 76, 78 and 82, b5 for those at 25 to 42 and 69, 71, 77, 79, 83 and 85. The test began in two jobs on b4 and was shared out again at 05:46Z and 06:28Z on 26 December, before anything was read. **The arm `seed` is a weak control:** it took the same path as `base` on 30 of the 40 files, so it adds little noise to compare with.
- **Decision:** Parked at its first reading. An unresolved arm doesn't go on from these runs, and what is left of the gain, about 2% of the distance to the best known value, isn't worth a second set of files. It says that which neighbourhood is searched matters less than whether heuristics may run at all. The code is one commit, off by default, `a17b9a5af` on the freeze candidate n47 (`6e9ea9c64`), not pushed and never built there. On `085836ce3` the same lines pass the 905 allowed unit cases with the option off.
- **Reopen if:** Heuristics may run while the tree starts up, with a share of its work for themselves and a limit for each sub-MIP, and sub-MIPs then run on most files that stall. The neighbourhoods and the draw are ready for it. The reason is exploratory, split after the reading: on the 15 files where a round with sub-MIPs ends within the 60 s, D reads -0.046 (-0.099 to -0.002, 95%) for `beyond` and -0.036 (-0.086 to 0.003) for `adapt`, and on the other 25 it reads 0.001 for both. It passes nothing. Test a new rule on files that this reading didn't use. **Tried as HEUR-66:** sub-MIPs then run on most files, and its development look didn't reach its line.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ab16-51b9-7525-a156-47144197c8fb), [adaptive-search thread](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9), STR-11, HEUR-04, HEUR-16, HEUR-37, HEUR-63, PAR-25; rule, probe, reader and raw logs in b1 `~/T-01a2ab16/policy-1/`

### HEUR-65 · Lane boxes: a multiplication rules out most columns of a row · Active

- **Theme:** Primal/LNS
- **Proposed by:** Opus 5.6 (thread on C++ performance), after a profile of n47: lanes take 11.7% of wall on the 19 long files
- **Cross-examined by:** the coordinator (Opus 5.6) set the lines. No one else has read the code
- **Mechanism:** A row tightens a column only if it leaves less room than the range of the column. The box now asks that first, with a multiplication and a margin far above rounding errors, and divides only for the columns that pass. HEUR-61 changed where the data lies; this changes what is computed. Also called: `HighsBox::propagateRow`, `integralBounds_`.
- **Evidence:** `cc10e921f` on n47 `6e9ea9c64`, `experiments/n47-same-path/LINES-batch47.md`. Instructions of a benchmark of the box code alone, on the 12 files where boxes take 2% of wall or more, two starts and two seeds: **0.7721 pooled in the portable build and 0.7123 with the flags of `best`, against a line of 0.95.** All 96 pairs have the same bits. The gain is on few files: in `best` mkc1 takes 0.51, rmatr100-p5 0.47, uccase8 0.75, n7-3 0.89, g200x740 0.93, and the other seven take 0.99 to 1.01. Lanes don't run at 1 thread, and there whole solves take 1.00004 and 1.00038 pooled, no file above 1.002. With LP-105 the path is the same on 69 of 69 files at 1 and 8 threads in both builds.
  A first benchmark run was thrown away: the count began before the run was on a performance core. No time was measured in whole solves.
- **Decision:** Active: all lines are met. The coordinator decides whether it joins the freeze build. No gate has run.
- **Reopen if:** Open now. It leaves the head if a path differs or a gate fails because of it.
- **Links:** [thread](https://ampcode.com/threads/T-01a2acd0-4e66-7778-8669-d37a3b0bb4a0), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), HEUR-53, HEUR-61, LP-104

### HEUR-66 · Heuristics in the tree have their own share of its work, from its start · Parked

- **Theme:** Primal/LNS
- **Proposed by:** the HiGHS Research Space, on the lead that HEUR-64 left; designed by Opus 5.6 (thread on good solutions fast)
- **Cross-examined by:** none recorded; the coordinator agreed to ask PAR-25 a new question
- **Mechanism:** RINS and RENS stay off for about the first 1,127 nodes of the parallel tree (PAR-25), and today's effort rule can stop them after that. Here a sub-MIP may run from the second round of the tree. Heuristics get a share of its work that starts at a quarter, grows by half with each call that brings a better solution and falls by a twentieth with each other one, between 2% and 50%. A sub-MIP stops after a set part of the path so far, so that its round ends. The neighbourhood is drawn as in HEUR-64. HEUR-16 gave a fixed share of 0.4 and left the start-up closed. PAR-25 asked what early calls spare on files that finish; this asks whether solutions get better sooner on files that don't. Also called: `HighsTreeHeuristics`, `heuristicsInRampUp`, `subMipWork`, `tree-share`.
- **Evidence:** `1dd4754f9` on the fork's `master` `15ccf8c47` with a probe, option `mip_search_adapt`. *A development look, exploratory:* 14 files that HEUR-64's reading had used, seed 7411, 8 threads, from one state at 20 s of counted path or the start of the tree, 60 s more in each arm. The line, set before the look: an arm goes on to fresh files only if D, the incumbent's distance to the best known value as a share of that at the fork, falls by more than 0.02 on average. 13 files count, in 12 groups, no faults. **No arm got there.** A limit of 5% of the path for a sub-MIP: D -0.019 (-0.055 to 0.006), the bound -1.00 points (-2.51 to -0.06). A limit of a seventh: -0.018 (-0.050 to 0.002), -1.18 points. No limit: -0.017 (-0.048 to 0.000), -1.38 points. **One file, neos-4760493-puerua, carries it: without it the three read -0.004, -0.003 and -0.003.** *The start-up is no longer in the way.* With the 5% limit the first round with a sub-MIP ended within the 60 s on 10 of the 13 files, and in the base on none. The arm made 96 calls there, and 16 found a better solution, on 5 files. The other two arms made 52 and 44 calls, of which 14 and 12 did. So the limit doubles the calls and changes D by 0.002, far less than the noise. It may also end a call before its solution: in the logs of a [reading of stuck sub-MIPs](https://ampcode.com/threads/T-01a2aa21-9b99-75a8-8c5f-469d863796d8), calls at the root and after the start-up, solutions come late in a call. On ns1828997 one round takes 1,049 s of path, and no arm can act.
- **Decision:** Parked by the line of the look. It missed by less than the noise, so this doesn't kill it. HEUR-64 took the start-up for the obstacle. With that gone, sub-MIPs run on most files that stall, and most bring nothing: 5 in 6 with the 5% limit, 8 in 11 without one. The next gain has to come from what a call searches, not from more calls. The list of 113 fresh files drawn for its first reading wasn't run and stays unseen. All 729 allowed unit cases pass with the option off; no path check and no gate has run.
- **Reopen if:** On files that stall and with the 5% limit, a neighbourhood or a local search finds a better solution in clearly more than one call in six. The share and the limit are ready for it.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ab16-51b9-7525-a156-47144197c8fb), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), HEUR-64, HEUR-16, PAR-25, STR-11; logs, probe, reader and a bundle of the branch in b1 `~/T-01a2ab16/share-1/`
