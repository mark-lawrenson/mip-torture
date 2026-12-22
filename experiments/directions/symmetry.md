# Symmetry

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### SYM-01 · Full stabilizer for orbital fixing · Killed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (speedup oracle)
- **Cross-examined by:** a second Opus 5.6 thread builds and tests it
- **Mechanism:** After branching, HiGHS keeps only the generators that happen to fix the branched columns. Computing a fuller stabilizer from random products of generators keeps more symmetry, so more columns can be fixed at nodes. Also called: Schreier elements, `SYMSTAB`.
- **Evidence:** Oracle, 1 thread, seeds 3-9, time: neos-1430701 0.488, qiu 0.557 with the aggregator off in both arms, rout 0.663, others 1.02 to 1.04. New build, 8 threads, 19 long files, seeds 0-2, over master: wall 1.011, nodes 0.976, LP iterations (count) 0.987; without neos-1430701 1.040, 1.011 and 1.014. LP by seed 0.886, 0.932 and 1.163. Seed 2 took 2.45 times the LP iterations on neos-3703351-marne, and neos-885086 hit the 300 s limit. Correct in tests: 349,107 stabilizer elements on 5,000 small models were true symmetries, by the worker's count. Its test of queued nodes with general integers was still too weak.
- **Decision:** Killed. It missed all three parts of the line written before the 8-thread runs: LP iterations at most 0.97 and wall at most 0.98, no loss without the best file, and no file above 1.20 in both. Most of the gain on neos-1430701 was seed 0. This rejects the stabilizer applied to every model.
- **Reopen if:** A rule fixed in advance picks the models that gain, and it holds on unseen seeds.
- **Links:** [build](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e), [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### SYM-02 · Presolve that keeps symmetry · Active

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (speedup oracle)
- **Cross-examined by:** a second Opus 5.6 thread built and tested it
- **Mechanism:** The aggregator can substitute columns in a way that destroys the model's symmetry. When it leaves no interchangeable binary column in a model that had a confirmed symmetry, presolve starts again from the original model without the aggregator. All checks share one deterministic work limit. Also called: symmetry guard, symmetry lost in presolve.
- **Evidence:** The guard acts on 2 of 69 files, qiu and p0201. 8 threads, 19 long files, seeds 3-5: LP iterations (count) 0.957 and wall 0.972, all of it from qiu at 0.445 and 0.523 (LP by seed 0.167, 1.128, 0.468, so the three seeds alone do not settle qiu). The other 18 files keep master's path, at wall 1.006. Seeds 0-2 read 0.945 and 0.960. p0201 reads 0.375 in LP iterations on seeds 3-5. All gates pass.
- **Decision:** With the stack (PAR-03), as `ea67334a2` on `f26c24ea4`. It passed its line on seeds 0-2 and again on seeds 3-5, but one long file carries the whole gain. Neighbours of that file, as `long-bench` draws them, lose their symmetry, so `speedup` cannot confirm it. Turning the aggregator off everywhere is not free: neos-3703351-marne needs 1.198 of its LP iterations over 3 seeds.
- **Reopen if:** A model is found where presolving again costs more than the symmetry saves, or a benchmark is added whose changes keep symmetry.
- **Links:** [build](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e), [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### SYM-03 · Work limit on symmetry detection · Parked

- **Theme:** Symmetry
- **Proposed by:** Opus 5.5 (Track 5 worker)
- **Cross-examined by:** the Track 5 gates, together with the hand-off it travels with
- **Mechanism:** Stop the search for symmetry after a fixed amount of deterministic work (1e8), so that a large model does not spend its time there. Also called: symmetry cap, `mip_symmetry_detection_work`.
- **Evidence:** On widden, detection took 81 s of a 281 s solve. With the cap widden runs at 0.696 of its time at 8 threads and 0.746 at 1 thread, 3 seeds each, with the same optimum.
- **Decision:** Parked and taken out of Track 5. The limit of 1e8 was chosen from neos-4722843-widden, the only file that reached it. That model is in MIPLIB benchmark-v2, on which nothing here may be tuned. It was measured before those files were ruled out on 20 December, and the value was not looked at again.
- **Reopen if:** An allowed or generated model shows detection that takes a large share of the solve. Set the limit from such models only. SYM-02 has a limit of its own.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L251), [Track 5](https://ampcode.com/threads/T-01a29a62-3559-77e7-bdac-980a8e3e7abe), [first Track 5 thread](https://ampcode.com/threads/T-01a2904e-4bcd-7534-bc8d-61fa05341441)

### SYM-04 · Orbitopes on mixed columns · Active

- **Theme:** Symmetry
- **Proposed by:** Opus 5.5 (presolve and root probe) built the first prototype
- **Cross-examined by:** Opus 5.6 found it unsound, and its own first repair too; a second Opus 5.6 thread rebuilt the repaired form; the coordinator (Opus 5.6) rescored it from raw logs
- **Mechanism:** HiGHS uses orbitopes only on binary columns. Extend them to blocks that also hold integer and continuous columns, ordering the copies to remove equivalent branches. A branching on a general integer enters the order as [x > t], and a queued node carries its branchings in the order they were made. Also called: mixed-orbitope symmetry, `symthr`, `symord`, `mip_mixed_orbitope_max_width`.
- **Evidence:** `fe4837e18` on `adf216d8f`, width limit 10, 8 threads, LP iterations (count) over master, 19 long files. Seeds 6-11: 0.888, and 0.994 (0.934 to 1.057) without noswot. By file: noswot 0.118, neos-1430701 0.643 (0.390 to 1.059), n7-3 1.000, neos-3703351-marne 1.072, mkc1 1.294 (0.982 to 1.705) with nodes at 1.397 (1.077 to 1.812). Seeds 3-5: 0.863, and 0.967 without noswot. The other 14 files keep master's path. All gates pass, but they do not test the code: 1 mixed orbitope in 827,330 generated solves, and it changed no bound. Outside the harness, 12,000 models of repeated blocks against exact optima gave no wrong answer; 3,684 of them had a mixed orbitope. The first generated family written to reach the code then found a wrong answer within 15 seconds: 329 called optimal where 333 is feasible (`wrong-false-optimal-237333f4`). Master, upstream and width 0 all give 333. Rebuilt as `6a09b7a71` on `1e69b7909`, it passes the new generated family `repeated-blocks` for 30 minutes each at 1 and 8 threads, 2,280,727 and 275,378 cases with 0 failures. The family builds a mixed orbitope in about 12% of its cases, and the old build fails on it 114 times. There is no speed figure for the new build.
- **Decision:** `fe4837e18` is unsound and stays out of the stack. An orbitope row can be an "at most one zero" row. While only packing rows have been branched on, one routine puts the copy holding the zero first; after any other branching a second routine wants it last, and valid nodes are cut off. Master has the same two routines for binary orbitopes. Whole solves go wrong there too: upstream 1.16.1 and master call 371 optimal on a model of 15 binaries whose optimum is 381. That fix has landed as SYM-10, and SYM-04 is rebuilt on top. The seeds above were run on unsound code and do not carry over. The first form is unsound too and must not be reused. The rebuild is judged as a change for one model structure, by the five-part rule in `AGENTS.md`, on fresh seeds. First come the regular gates, the check that width 0 repeats master, and the list of permitted files that hold a mixed orbitope.
- **Reopen if:** Already open. Any counterexample to the row order closes it.
- **Links:** [build](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e), [repair](https://ampcode.com/threads/T-01a29a72-32f6-717d-ab0a-cd4f61d48e27), [prototype](https://ampcode.com/threads/T-01a2979f-1f36-7708-ac2b-ef19a7f6a47c)

### SYM-05 · Near-symmetry · Killed

- **Theme:** Symmetry
- **Proposed by:** not recorded (alternative to gap pick #4)
- **Cross-examined by:** a certifier proved 757 moves again by enumeration on 300 tiny models
- **Mechanism:** Find pairs of columns that can almost be swapped, certify the swap with a small repair at the root, and use it at nodes or as ordering rows. Also called: approximate column swaps.
- **Evidence:** 95 fresh neighbours, 10 with a certified pair. At 1 thread the moves cover 1 of 1,128 sampled nodes, so the ceiling is about 1.000 times against a target of 1.5 (a speedup, higher is better). Ordering rows made two models worse: seymour1 1,896 nodes against 1,229, mas76 248,672 against 102,565.
- **Decision:** Killed (Opus 5.5): real nodes almost never get tight enough for a certified move. It covers pairs of binaries only.
- **Reopen if:** Moves on larger groups or on general integers can be certified cheaply.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L196), [trial](https://ampcode.com/threads/T-01a2927c-0ff3-7117-a7ef-f3b0cebf7a6b)

### SYM-06 · Turn off dual-fix probing to keep symmetry · Killed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (speedup oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Dual-fix probing fixes one of several equivalent columns and so removes symmetry before the search can use it. Switching it off would keep the generators.
- **Evidence:** One file loses 49 generators to this rule, but it solves at the root either way. The files tested over 3 seeds showed no clear gain, and at least two kept identical nodes and LP iterations.
- **Decision:** Dropped by the oracle. The aggregator is the rule that matters, and SYM-02 covers it.
- **Reopen if:** A file is found that needs a tree and loses its symmetry to dual-fix probing.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### SYM-07 · Symmetry handling switched off, as a measure of its worth · Killed

- **Theme:** Symmetry
- **Proposed by:** Fable 5.2 (roadmap oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Run with `mip_detect_symmetry` off, to see what symmetry handling earns today and so whether stronger handling could be worth building.
- **Evidence:** On 13 pool files with symmetry, at 1 thread, the same six are solved, in 0.822 of the time on those six and 0.914 over all 13. It is not safe everywhere: cod105 times out without symmetry and neos5 takes 2.46 times as long.
- **Decision:** Closed as "no swing", which also shelved stronger symmetry handling at that time. The later work in SYM-01, SYM-02 and SYM-04 contradicts that conclusion on a few files.
- **Reopen if:** Someone wants a rule that skips detection where it can't pay. SYM-03 bounds its cost instead.
- **Links:** [roadmap](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130)

### SYM-08 · Static symmetry-breaking rows · Killed

- **Theme:** Symmetry
- **Proposed by:** Fable 5.2 (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the counts from the raw logs
- **Mechanism:** Compute the symmetry group once, then add rows `x_leader >= x_j` along a chain of stabilisers. Static rows do not depend on the thread count. Also called: Schreier-Sims rows. Close to SYM-01 and SYM-04.
- **Evidence:** 1 thread, optimum given, sub-MIPs and feasibility jump off, seeds 0-2, LP iterations over master, rows added to the presolved model: neos-1430701 6.9, noswot 0.91. Worker's figures on the original model: neos-1430701 7.6, and qiu 0.52, which is the gain SYM-02 gets another way.
- **Decision:** Killed as a general rule. Orbital fixing on the full group is better wherever HiGHS sees the group.
- **Reopen if:** SYM-02 costs too much on some model whose symmetry presolve destroys.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29c9e-ea12-732c-92e4-0d342b528101), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66)

### SYM-09 · Clique merging that keeps symmetry · Active

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (toy gap study)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the registered runs from the per-run rows and checked 3,196 of the 4,000 against their solver logs
- **Mechanism:** `HighsCliqueTable::runCliqueMerging` extends cliques in a random order, so copies of one conflict row are extended differently and stop being interchangeable. Give each column a key from colour refinement on the model matrix, and sort candidates and cliques by it. SYM-02 also restores symmetry that presolve breaks, but by presolving without the aggregator.
- **Evidence:** Prototype on `adf216d8f`, worker's figures, 30 shuffled generated models, 1 thread, seeds 0-2. LP iterations 0.25 (0.21 to 0.29) on jobs with identical crews, 0.65 (0.36 to 1.19) on graph colouring and 1.37 (1.00 to 1.89) on bin packing with conflicts. On the 69 allowed files the symmetry found changes on two, neos18 and neos-885086, and the path on 22. LP iterations there: 1.03 over the 47 files that finished, one seed. A second fault sits beside it: `isFullOrbitope` takes its first two columns by index, so it rejects valid orbitopes when a model's columns are shuffled. With that fixed on top of the merging, 0.818 (0.679 to 0.985) at 1 thread on 30 generated models and 0.677 (0.531 to 0.863) at 8 threads on 38; it changes no counts on the allowed files. An earlier 8-thread set is void, because the probe merged cliques while workers ran. **Registered runs,** 200 new generated models, 8 threads, seeds 201-205, LP iterations over master `1e69b7909`: merging with SYM-11 and any column order reads 0.113 (0.072 to 0.177) on colouring and crew and 0.785 (0.636 to 0.969) on bin packing; merging alone reads 0.185 (0.139 to 0.246) and 0.963 (0.875 to 1.059). All optima agree. The bin-packing gain comes from six models that master never finished in 300 s at any seed and that the full change always solved; on the other 154 it reads 0.980. neos18, five seeds: 1.272 (0.662 to 2.445) at 8 threads.
- **Decision:** Passes its count lines: at most 0.60 on colouring and crew with the whole interval below 0.70, and at most 1.10 on bin packing. Merging and recognition go forward as one change, `6fa6ca577`; merging alone (`b76bbc054`) is the fallback. It sits on SYM-10, the fix for wrong optima on binary orbitopes, since it lets more models use orbitopes. Still open: gates, exact tests, at most 1.02 on the 19 long files, real files listed before any is solved, and `speedup` as a guard.
- **Reopen if:** Already open.
- **Links:** [build](https://ampcode.com/threads/T-01a29d2f-4252-74cf-8bb1-1dc760250371), [study](https://ampcode.com/threads/T-01a29cd7-a726-7594-b94f-ccd379aa96f1)

### SYM-10 · Order rows with one zero the same way in both orbitope routines · Landed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6, while repairing SYM-04
- **Cross-examined by:** the coordinator (Opus 5.6) read the change and checked the raw gates and the 19 long files
- **Mechanism:** While only packing rows are branched on, orbital fixing puts the copy that holds the zero of an "at most one zero" row first. Once another row is branched on, the fixing for full orbitopes wanted it last and cut off valid nodes. Both now order such rows the same way. A wrong answer of upstream 1.16.1.
- **Evidence:** Two models of 15 binaries and 5 rows: upstream calls 371 and 520 optimal where 381 and 525 are feasible (`wrong-false-optimal-f7cd796f`, `wrong-false-optimal-ca2fde9f`). Of 3,000 generated models aimed at the fault, upstream is wrong on 17 with default options and the fix on none. Nodes and LP iterations are identical on the 19 long files at 8 threads, seed 0. All gates pass.
- **Decision:** Landed on the fork as `1e69b7909`. No speed effect is expected.
- **Reopen if:** A model with an orbitope gives a wrong optimum again.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e)

### SYM-11 · Leave unmoved columns out of the last symmetry component · Active

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (census of permitted files)
- **Cross-examined by:** the coordinator (Opus 5.6) read the code and rescored the runs from the per-run rows
- **Mechanism:** `HighsSymmetryDetection::computeComponentData` stops at the first column that no symmetry moves, but closes the last component at the number of all active columns. The unmoved columns are counted in, so `isFullOrbitope` rejects that component even when it is a valid orbitope. Close the component where the loop stopped. Beside SYM-09, which repairs another reason for rejecting valid orbitopes.
- **Evidence:** Built as `651fe6c51` together with recognition for any column order. On 200 new generated models, 8 threads, seeds 201-205, it changes nothing by itself: LP iterations 1.000 on colouring and crew and 1.004 (0.998 to 1.010) on bin packing. On top of the merging of SYM-09 the two read 0.113 against 0.185 and 0.785 against 0.963. The census (MEAS-13) counts 29 permitted files that gain one orbitope each after presolve. That is a count, not a gain.
- **Decision:** Goes forward with SYM-09 as one change, `6fa6ca577`. First count the files where recognition changes, then gates and the generated family of repeated blocks, since more models will use orbitopes.
- **Reopen if:** Already open.
- **Links:** [census](https://ampcode.com/threads/T-01a29d44-abb3-7239-ad28-9fd8553765e3), [SYM-09 build](https://ampcode.com/threads/T-01a29d2f-4252-74cf-8bb1-1dc760250371)
