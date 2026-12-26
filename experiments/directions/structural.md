# Structural

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### STR-01 · Own three layers inside HiGHS, no rewrite · Landed

- **Theme:** Structural
- **Proposed by:** Opus 5.6 (clean-sheet feasibility study); Mark approved it and asked for a heuristic layer too
- **Cross-examined by:** none recorded
- **Mechanism:** Replace whole subsystems inside HiGHS and stop patching around them. The order is the LP session, the search coordinator and the LP engine, with a heuristic scheduler beside them. Also called: Path A, structural track.
- **Evidence:** A reading of the code and existing measurements, with no new solver runs. No HiGHS structure was found that blocks an important speedup. On 23 long models a tree that is 89% busy with no duplicated work gives about 2.8 times over upstream, and about 4.0 times with the optimum known. Its judgment for Path A is a realistic ceiling of 2 to 2.5 times.
- **Decision:** Decided on 2026-12-21 and carried out. The search coordinator is a class of its own on `master` (STR-02), the LP session layer was measured and not built (STR-03), and the heuristic layer is killed (STR-04). It promised places to put algorithms, not a speedup.
- **Reopen if:** A change needs a layer that isn't there. The triggers for a rewrite are in STR-06 and STR-07.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aae-ca4e-70f3-844a-8e3c6ff0a3e4)

### STR-02 · Search coordinator as its own class, `HighsTreeSearch` · Landed

- **Theme:** Structural
- **Proposed by:** Opus 5.6 (clean-sheet feasibility study)
- **Cross-examined by:** the coordinator (Opus 5.6) compared the moved code with master's token by token and rescored the identity runs
- **Mechanism:** `HighsMipSolver::run()` holds the parallel search as about 25 lambdas over shared state. Move choosing nodes, running a round, ending it and syncing into one component, so round designs can be swapped without touching the rest.
- **Evidence:** No speed evidence, by design. `f26c24ea4` on `d372ab9ff`: status, bounds, nodes, LP iterations and solutions are identical on 66 of 66 runs at 1 and 8 threads and on 91 of 91 option cases, and instructions are 1.00002 of master's. The four short gates pass with 0 failures, and so do the 30-minute gate (288,727 cases) and corpus (64 cases). ThreadSanitizer reports nothing on 13 runs at 8 threads. A port of the early round end gave the same path as its prototype on 11 of 11 models at 8 threads, worker's figures.
- **Decision:** Landed as [`f26c24ea4`](https://github.com/mark-lawrenson/HiGHS/commit/f26c24ea4a0a0731d3c5f6ee5dec49cb4969f350), as a change that keeps the search path; no speedup is claimed. The stack's parts touch a line or two of the moved code each and are ported onto it. A debug assert at `HighsCutGeneration.cpp:768` fails on some pigeon-10 runs: no invalid cut was found in 56 captured failures. `postprocessCut` refused all 56, whose coefficients are about 1e-14. Five of the first 23 could not be reproduced exactly.
- **Reopen if:** Not needed; landed. If ThreadSanitizer finds a race that master doesn't have, look first at the atomic and the task group, whose scope changed.
- **Links:** [thread](https://ampcode.com/threads/T-01a29acf-b70b-74ad-aa34-888f626ac68a), [thread](https://ampcode.com/threads/T-01a29aae-ca4e-70f3-844a-8e3c6ff0a3e4)

### STR-03 · LP session layer for the tree search · Killed

- **Theme:** Structural
- **Proposed by:** Opus 5.6 (clean-sheet feasibility study); the results analyst (Fable 5.2) had earlier proposed a hot node LP session
- **Cross-examined by:** none recorded
- **Mechanism:** Replace the general `Highs` call at each node with a session that holds node-owned bases, stable row identities and several saved factors.
- **Evidence:** LP work is 62% of CPU, and preparing re-solves is 23%: steepest-edge weights 12.4%, set-up 5.5%, factorisation 4.7%. Older parts failed alone. A basis without its cut rows read 1.061 of master's wall (PAR-30), and mapping refused bases had 1.3 to 1.5% of work available. A stack of saved factors saved 5.8% of CPU, but its peak memory passed the 1.25 times limit. With warm installs and the weight carry in, work only a session could remove is 4.13% of CPU (3.27 to 4.91 over files; 4.32 without neos-885086; 3.94 pooled), on 19 long files, 3 seeds, 8 threads. On master alone it is 3.15% (seed 0). This is a ceiling that charges nothing for copying factors.
- **Decision:** Stopped under its registered 5% line, with no design and no build. Another 4.64% is set-up inside the simplex code, which was classed before the measurement as removable without a session. Repeated work that local patches can remove moved to LP-15.
- **Reopen if:** An LP kernel about twice as fast lands. By arithmetic alone the share would then be about 5.05%, so measure it again first.
- **Links:** [ledger L31](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L31), [ledger L184](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L184), [thread](https://ampcode.com/threads/T-01a29acf-c6f1-7363-89b6-2d822b76ca50), [thread](https://ampcode.com/threads/T-01a29aae-ca4e-70f3-844a-8e3c6ff0a3e4)

### STR-04 · Heuristic and LNS scheduler as a layer · Killed

- **Theme:** Structural
- **Proposed by:** Mark, as an addition to the structural track; designed by Opus 5.6
- **Cross-examined by:** none recorded
- **Mechanism:** One component decides which heuristic runs, when, on which worker, with what LP budget, and when it stops paying. Today those calls are spread over the root and the round code.
- **Evidence:** A free, perfect incumbent at 8 threads would give about 1.65 times, which is a ceiling. Hindsight waste in heuristics is 11.5652% of CPU, but one file supplies about 77% of it; without that file it is 4.1352%.
- **Decision:** Killed at the measurement; nothing was built. On `740516bd0`, 19 long files, 3 seeds, 8 threads, a realistic policy saves an estimated 1.6% of wall without neos-885086 against a 5% line. None of six policies that ran beat master: 1.007 to 1.304. Skipping every failed call with perfect foresight reads 0.925. In 39 of 57 runs the last incumbent came from a tree node's LP, and in 10 from a sub-MIP. This covers when and whether today's RENS, RINS and reduced-cost calls run, not a new heuristic. HEUR-33 asks whether agreement between searches is a better signal than silence.
- **Reopen if:** A new neighbourhood or node-local search shows a gain by itself first. The design must differ from idle LNS, the root effort gates and the Track 1 bandit, which showed no accepted speedup.
- **Links:** [ledger L17](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L17), [thread](https://ampcode.com/threads/T-01a29acf-a754-747d-af47-c9b876a34ece)

### STR-05 · Speed target from algorithms on eight CPUs · Active

- **Theme:** Structural
- **Proposed by:** Mark
- **Cross-examined by:** Fable 5.2 (architecture and roadmap oracles) sized it several times; Opus 5.6 did so again in the clean-sheet study
- **Mechanism:** Aim for 5 times over upstream 1.16.1 at 8 threads on 8 CPUs, like for like, from new MIP algorithms and not more cores. Milestones are 1.5, 2, 3 and 5 times, then COPT parity. The current sprint aims at 2 times. Also called: north star, six algorithm tracks, 5x roadmap.
- **Evidence:** Fork `cecf8de` read 0.7616 (0.6641 to 0.8383) of upstream's time on long-bench-t8, and 0.917 on a broad pool of 67 models. The latest standing is 0.793 (0.682 to 0.920) on 18 files at seed 0. Fable 5.2 found no 5 times from parallelism alone on 8 CPUs.
- **Decision:** In force. The 16-CPU question was dropped, and a low estimate is a reason to look for bigger ideas, not to lower the target.
- **Reopen if:** Already open. Only Mark changes it.
- **Links:** [ledger L157](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L157), [ledger L159](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L159), [ledger L160](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L160), [ledger L203](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L203), [roadmap](https://ampcode.com/artifacts/5-mip-algorithm-roadmap-03b62cca-80f7-4b72-a9c1-a53ae63a3806), [thread](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130), [thread](https://ampcode.com/threads/T-01a29a72-1edc-7636-a41c-b7a5c9ea01e9)

### STR-06 · New MIP engine on the HiGHS LP solvers · Parked

- **Theme:** Structural
- **Proposed by:** the HiGHS Research Space, for Mark; model not recorded
- **Cross-examined by:** Opus 5.6 (clean-sheet feasibility study)
- **Mechanism:** Write presolve, propagation, cuts, conflicts, heuristics and the parallel search from scratch and keep HiGHS's simplex and HiPO underneath. Also called: Path B.
- **Evidence:** Estimates, not measurements. It means about 53k lines, speed parity in 1 to 3 months and the same ceiling as STR-01, reached later. It would keep the LP engine, which the study calls the weakest layer, and rewrite the parts where the seven known upstream MIP bugs sit.
- **Decision:** Not now. It was never tried, so nothing here disproves it.
- **Reopen if:** All three hold. A prototype on the same LP engine takes at most 0.67 of today's 8-thread time on the allowed long files at three seeds. The HiGHS build, after one repair, keeps less than half of that gain. Traces blame shared HiGHS state in at least two subsystems.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aae-ca4e-70f3-844a-8e3c6ff0a3e4)

### STR-07 · Whole new solver, LP and MIP · Parked

- **Theme:** Structural
- **Proposed by:** Mark, as a question; laid out as Path C by the HiGHS Research Space
- **Cross-examined by:** Opus 5.6 (clean-sheet feasibility study)
- **Mechanism:** Build simplex, interior point, presolve and MIP search from scratch, in C++ or Rust. Also called: Path C, clean sheet.
- **Evidence:** Estimates, not measurements. It means about 115k lines and several months to parity, which the study could not bound. The Rust port is no precedent: it matched 136k lines in about nine days because each step could be checked against C++, and it runs 13 to 15% slower on long models.
- **Decision:** Not now. It has the highest ceiling in theory and is the least likely to get there. The LP numerics are the main added risk.
- **Reopen if:** A new LP kernel is at least 3 times faster than HiGHS's with no wrong answers, and the LP session layer (STR-03) can't host it.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aae-ca4e-70f3-844a-8e3c6ff0a3e4)

### STR-08 · Replaceable LP engine · Unexplored

- **Theme:** Structural
- **Proposed by:** Opus 5.6 (clean-sheet feasibility study)
- **Cross-examined by:** none recorded
- **Mechanism:** Treat simplex and the root LP solver as a kernel behind a narrow interface, so a new one can replace it without changing the MIP search.
- **Evidence:** The case for it is size. LP work is 62% of CPU. No interface or replacement kernel has been designed or measured.
- **Decision:** Third in the study's order, and the place it recommends for clean-sheet work. Kernel speedups and an LP benchmark are Active in their own thread and catalogued with the LP work, but that thread improves today's kernel and doesn't make it replaceable.
- **Reopen if:** The LP session (STR-03) settles an interface, or the kernel thread builds a prototype that can't fit into the present simplex code.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aae-ca4e-70f3-844a-8e3c6ff0a3e4), [thread](https://ampcode.com/threads/T-01a29ae6-6590-7230-a0a1-78ce6ef2ba0e)

### STR-09 · Deterministic search by default · Landed

- **Theme:** Structural
- **Proposed by:** Mark, who tied the choice to whether Gurobi is deterministic by default
- **Cross-examined by:** none recorded
- **Mechanism:** The same input, seed and thread count always give the same path, as in Gurobi, COPT and CPLEX. Every speed track ships deterministic by default and is measured deterministic against deterministic at 8 threads.
- **Evidence:** A decision, not a measurement. Its price is known. The non-deterministic option (PAR-15) reads 0.624 of upstream's time on long-bench-t8, where the deterministic fork reads 0.7616.
- **Decision:** In force on master. `mip_opportunistic_search` stays opt-in and the approved plan to flip the default was dropped. Upstream 1.16.1 has no non-deterministic parallel MIP option to compare with.
- **Reopen if:** The owner accepts a path that varies between runs. Otherwise look for deterministic forms of the same gain, such as PAR-01 and PAR-04.
- **Links:** [ledger L157](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L157), [ledger L158](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L158), [ledger L203](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L203)

### STR-10 · Read INDICATORS sections as big-M rows · Parked

- **Theme:** Structural
- **Proposed by:** Opus 5.6 (reformulation thread)
- **Cross-examined by:** none recorded
- **Mechanism:** HiGHS refuses an MPS file with an INDICATORS section, where a binary switches a row on. The reader can put the binary into the row with a big-M: the most by which the column bounds let the row miss its side. An equation becomes two rows. `HMpsFF::loadProblem` could do this before `fillMatrix`, when all bounds are known, and go on refusing a file with an infinite M. It helps files only, because the C and Python interfaces have no call for such a row. Also called: indicator constraints, logical constraints.
- **Evidence:** 39 of the 720 permitted files counted for PRE-33 have the section. 36 of them are MiniZinc Challenge models, and MIPLIB says that it also holds those compiled with big-Ms. On 38 of the 39 every one of the 655,837 switched rows has a finite M, at most 10,729. The 39th, gfd-schedulen180f7d50m30k18-16i, was too large to count on the orb. The 12 smallest were rewritten this way outside HiGHS. The stack `c61db4b3b`, 1 thread, seed 0, zero gaps, 60 s, reads all 12 and solves 6, each at MIPLIB's optimum, and nothing it says about the other six contradicts MIPLIB's value. Worker's figures.
- **Decision:** No speedup is claimed and none can be shown. Upstream reads none of these files, so `speedup` has nothing to compare and no verdict counts them. It would let people solve models that HiGHS refuses today, and waits for a decision whether the fork should do that. The owner decided on 2026-12-23 to leave it out of this sprint: HiGHS keeps upstream's behaviour and refuses these files.
- **Reopen if:** The fork is to read such files. Line, set before any code: all 39 files are read. Runs at 8 threads and 300 s on seeds 31 to 33 solve at least 10 of them, and no answer contradicts MIPLIB's value. The harness's `import` writes the same rows, so that the kernel judges them. A file with an infinite M is refused by the name of the row. All gates pass, and every file without the section gives the same model as before.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b4-0f40-7562-a73f-8a761b64c371), PRE-33

### STR-11 · Measure the search while it runs and let a policy change its decisions · Landed

- **Theme:** Structural
- **Proposed by:** Mark, who asked for a layer that adaptive rules can be built on; designed by Opus 5.6
- **Cross-examined by:** the coordinator (Opus 5.6) approved the design with bounds on what a policy can do, and set the acceptance lines
- **Mechanism:** Two parts in `mip/HighsSearchControl.h`. The telemetry counts what root cut rounds, cuts at nodes, sub-MIPs and plunges have cost and brought, when each bound last moved, the critical path and the waiting in parallel rounds. Everything is counted work, so it repeats. A policy can change seven decisions: another root cut round (CUT-69), a root restart (TREE-75), cuts at a node (CUT-14, CUT-58), another cut round there (CUT-56), heuristics (HEUR-16), a sub-MIP of RENS or RINS, nested ones too (HEUR-55, HEUR-04), and how many observations make a pseudocost reliable (TREE-08). During a round a worker sees the state after the last round and its own counts, never those of another worker. Without a policy the search is unchanged, and no option sets one. It differs from TREE-05, which chose settings from features of the model before the search. Also called: search control, adaptive control framework, telemetry layer, policy hooks.
- **Evidence:** **On the fork's `master` since 2026-12-26 as `4664c0c21`, on `977c8cade`.** There 138 of 138 pairs keep the path (69 files, 1 and 8 threads), instructions at 1 thread are 1.00000 pooled and 1.00036 at most, 725 unit cases and 24 ctests pass, and `light`, `wide`, `edge`, `light-t8`, `corpus`, `wide-t8` and `gate` pass without a failure. **The speed guard missed one of its six batteries:** `long-bench` at 1 thread says "slower", 1.0452 (1.0302 to 1.0604) on 2 pairs, neighbours of uccase8 (35.0 against 37.1 s) and neos-885086 (82.3 against 84.8 s). The other five show no difference. All 19 texts of that battery, drawn again, give the same reply in both builds (nodes, LP iterations, work, point), with 1.00000 of the instructions. **The 4.5% isn't the build's.** Timed again on t1 with nothing beside them, four rounds with a copy of the base as control, the two texts take 1.0049 (uccase8, the copy 1.0019) and 1.0031 (neos-885086, the copy 1.0000) of the base's median cycles, against a limit of 1% set before the run. About 0.3% may be real, from where the code lies in memory. The likely cause of the miss is the timing, though that wasn't tested: by a rebuild of the round, the new build ran first in both pairs with more solves beside it, 6.1 against 2.2 and 2.3 against 1.0. A policy that decides at random, on the trial head `e05f973e5`, gave 3 failures in 9,144 cases, and that head gives all three without the layer too. History: the patch was tested first as `f82f85f13` on `8b413fead`. It is the unchanged patch of `d6a794deb`, which was written on an older part A, `e68e8d74b`. On an orb with one processor 13 small MIPs keep their path at 1 and 8 threads at two seeds, 52 comparisons, and on the older base all 192 cases of `TestMipSolver.cpp` pass. **Line 4 was missed on this pair.** The hooks' unit cases pass 20 of 20 times, ThreadSanitizer reports nothing and the planted fault is caught, but AddressSanitizer stops at its first report, in `std::stable_sort` in clique merging. The cause is the test program: `check/TestOutOfMemory.cpp` replaces the global `operator new` and `operator delete`, but not the `nothrow` form that `std::stable_sort` uses, so under AddressSanitizer the two don't match. Fifteen lines without HiGHS give the same report. **On the milestone stack all four lines are met,** `c76b7d019` on `0d5764a07`, with a sanitizer build that can't give the two false reports. A first commit, `3caf3482e`, was withdrawn before any count, because no policy could reach the test that stops nested sub-MIPs. **Two ideas for a policy were read on finished runs, and neither is worth writing.** *TREE-61 on or off for each model:* chosen on one set of seeds and read on another, over TREE-61 on everywhere, 25 files. The line was below 1.00 both ways. **LP iterations read 1.003 (0.971 to 1.036)** when chosen on seeds 801 to 808 and read on 41 to 50, and 0.995 (0.963 to 1.027) the other way round. Two limits: the sets were run on different bases, `7d469ab7c` and `c61db4b3b`, and the figures for seeds 41 to 50 are rounded means for each file, not raw rows. *A round budget for the root cut loop that depends on the model* (`RULE-rootloop.md`, sha256 `3e5bbcb1…`, before the rows were seen): CUT-69's runs, split by what ended the first loop. **Halving the budget alone would take about 0.968 (0.950 to 0.984) of the critical path** over the 135 files, and 1.005 (0.982 to 1.028) of the LP iterations. That meets the line of 0.97 narrowly: without any one file it is 0.966 to 0.972. It is an estimate from runs that also ended loops sooner on a stall. *After the reading, not registered:* choosing the budget for each file on two seeds and reading the third gives 1.003 (0.997 to 1.008) of the path of the halved budget everywhere, and a choice in hindsight 0.997. So the fixed setting is enough. Both neos-3046601-motu (path 1.23, LP iterations 1.42) and enlight8 (0.97 and 1.70) end on the halved budget. **What a perfect choice could save, read from finished runs for all seven decisions (a diagnosis, no line):** the most is node cuts on or off, 0.880 in hindsight (CUT-14), and fresh runs didn't confirm that choice (TREE-05). Heuristics read 0.957 (0.940 to 0.974) of the critical path if every call in the tree that brings no better solution is dropped, 509 of 646 on 26 files of `8295a31e6` with the kernel on. A rule that stops after one failed call reads 0.981 and loses 60 of the 137 calls that found a better one. Beyond the best fixed setting the other decisions read 0.963 to 0.993 in hindsight and 0.992 to 1.001 on seeds that didn't choose. Extra trials on idle threads ended as TREE-81. **The plunges of a run don't tell whether a model wants node cuts, so no node-cut policy gets written** (`RULE-plunge.md`, before the runs; `f82f85f13` with a probe that refuses the cuts of half of the queued nodes; 18 files, seeds 11 to 13, 8 threads, 54 runs). The rank correlation between the signal and TREE-05's figures for cuts off is -0.269, and the line was at most -0.47. Cuts off where the signal asks for it reads 0.983 of the LP iterations, which meets the other part, but both had to hold. A perfect choice would read 0.924 on these figures. The coordinator got the same two figures from the raw logs. noswot at seed 13 ended at the 50,000 nodes; such a run counts, but the runner hadn't marked it as done, so the reader ran on it after a note.
- **Decision:** No gain claimed. The owner set the bar on 2026-12-24: it doesn't have to make the solver faster, and it must not slow or break it. The lines were: the same path without a policy and with the log on, at most 1.001 of the instructions pooled and no file above 1.01, each hook works and repeats, all gates pass, and no battery of `speedup` or `speedup t8` says "slower". All held but the last. **On 2026-12-26 the owner chose to land it despite the miss on `long-bench`.** The first run stays a miss and isn't read again. The cycles were below the limit, so no repair is needed, and no second `long-bench` run is registered. The layer landed without a policy; other threads build those on it. TREE-61 as a choice for each model is ended; as a fixed option it stays in part B. The halved root budget is timed alone, as a fixed option, by the thread that has CUT-69 now. A hook reopens nothing by itself: a rule for one of the entries above needs an answer to that entry's "Reopen if" and lines of its own.
- **Reopen if:** A one-job run on a quiet server shows more than 1% on long models, or a policy needs a decision that no hook reaches.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aa21-9b99-75a8-8c5f-469d863796d8), TREE-05, CUT-14, CUT-56, CUT-58, CUT-69, TREE-08, TREE-75, HEUR-04, HEUR-16, STR-04, TREE-61, TREE-81
