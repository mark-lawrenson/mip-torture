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

### SYM-02 · Presolve that keeps symmetry · Landed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (speedup oracle)
- **Cross-examined by:** a second Opus 5.6 thread built and tested it
- **Mechanism:** The aggregator can substitute columns in a way that destroys the model's symmetry. When it leaves no interchangeable binary column in a model that had a confirmed symmetry, presolve starts again from the original model without the aggregator. All checks share one deterministic work limit. Also called: symmetry guard, symmetry lost in presolve.
- **Evidence:** The guard acts on 2 of 69 files, qiu and p0201. 8 threads, 19 long files, seeds 3-5: LP iterations (count) 0.957 and wall 0.972, all of it from qiu at 0.445 and 0.523 (LP by seed 0.167, 1.128, 0.468, so the three seeds alone do not settle qiu). The other 18 files keep master's path, at wall 1.006. Seeds 0-2 read 0.945 and 0.960. p0201 reads 0.375 in LP iterations on seeds 3-5. All gates pass.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`39da9cd5e`](https://github.com/mark-lawrenson/HiGHS/commit/39da9cd5e36a74f42db5a5f1d17b151d97f0004d), with a repair, [`a1d4c9898`](https://github.com/mark-lawrenson/HiGHS/commit/a1d4c9898f3258a9a22a6fb78f8e65c91f18ccf9). It passed its line on seeds 0-2 and again on seeds 3-5, but one long file carries the whole gain. Neighbours of that file, as `long-bench` draws them, lose their symmetry, so `speedup` cannot confirm it. Turning the aggregator off everywhere is not free: neos-3703351-marne needs 1.198 of its LP iterations over 3 seeds.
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

### SYM-09 · Clique merging that keeps symmetry · Killed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (toy gap study)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the 4,000 registered runs and the 540 real-file runs from the per-run rows, and read the unfinished files by gap
- **Mechanism:** `HighsCliqueTable::runCliqueMerging` extends cliques in a random order, so copies of one conflict row are extended differently and stop being interchangeable. As built, columns get a key by colour refinement of the model. Rows whose literals have equal keys are merged one after the other and choose literals by key; every other row keeps its place and its random choice, and sub-MIPs are left alone. A second commit lets `isFullOrbitope` accept valid orbitopes whatever the order of the columns. SYM-02 also restores symmetry that presolve breaks, but by presolving without the aggregator.
- **Evidence:** With SYM-11, 8 threads, seeds 201-205, LP iterations over master `1e69b7909`. **Generated models pass:** 0.113 (0.072 to 0.177) on 40 colouring and crew models, and 0.785 (0.636 to 0.969) on 160 bin packing models, where the gain comes from six models that master never finished and the other 154 read 0.980. Merging alone reads 0.185 and 0.963. **Real files miss:** 0.960 (0.859 to 1.073) over 54 permitted files, but none of the 49 unrun ones improves on its own. Read by final gap, none of the 38 unfinished files improves either, and sorrell7 is worse, 1.380 (1.283 to 1.484): its presolved model keeps 2,869 rows against 2,276, its root bound starts at -288 against -237.4, and no run leaves the root node. The 19 long files read 1.014, all of it from mkc1, 1.296 (0.683 to 2.458), whose path changes although no new symmetry is found. Gates pass and no wrong optimum comes from the change. Visiting the copies together is needed: with the choice by key but in table order, colouring reads 1.19 of master's LP iterations against 0.37 (development models, 1 thread, two seeds). An earlier prototype changed the path on 22 of the 69 allowed files.
- **Decision:** Killed as built. It had 49 unrun files with the structure, and the rule needs two that improve. The family `repeated-blocks` stays in the harness. The code is `6fa6ca577`, not pushed; merging alone is `b76bbc054`.
- **Reopen if:** permitted, unrun files turn up that finish within the limit and hold copies of rows that clique merging pulls apart, as in the colouring and crew models, where the change read 0.113. Keep the root bound on sorrell7 and the path on mkc1.
- **Links:** [build](https://ampcode.com/threads/T-01a29d2f-4252-74cf-8bb1-1dc760250371), [study](https://ampcode.com/threads/T-01a29cd7-a726-7594-b94f-ccd379aa96f1), [census](https://ampcode.com/threads/T-01a29d44-abb3-7239-ad28-9fd8553765e3)

### SYM-10 · Order rows with one zero the same way in both orbitope routines · Landed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6, while repairing SYM-04
- **Cross-examined by:** the coordinator (Opus 5.6) read the change and checked the raw gates and the 19 long files
- **Mechanism:** While only packing rows are branched on, orbital fixing puts the copy that holds the zero of an "at most one zero" row first. Once another row is branched on, the fixing for full orbitopes wanted it last and cut off valid nodes. Both now order such rows the same way. A wrong answer of upstream 1.16.1.
- **Evidence:** Two models of 15 binaries and 5 rows: upstream calls 371 and 520 optimal where 381 and 525 are feasible (`wrong-false-optimal-f7cd796f`, `wrong-false-optimal-ca2fde9f`). Of 3,000 generated models aimed at the fault, upstream is wrong on 17 with default options and the fix on none. Nodes and LP iterations are identical on the 19 long files at 8 threads, seed 0. All gates pass.
- **Decision:** Landed on the fork as `1e69b7909`. No speed effect is expected.
- **Reopen if:** A model with an orbitope gives a wrong optimum again.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e)

### SYM-11 · Leave unmoved columns out of the last symmetry component · Killed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (census of permitted files)
- **Cross-examined by:** the coordinator (Opus 5.6) read the code and rescored the runs from the per-run rows
- **Mechanism:** `HighsSymmetryDetection::computeComponentData` stops at the first column that no symmetry moves, but closes the last component at the number of all active columns. The unmoved columns are counted in, so `isFullOrbitope` rejects that component even when it is a valid orbitope. Close the component where the loop stopped. Beside SYM-09, which repairs another reason for rejecting valid orbitopes.
- **Evidence:** After presolve 29 permitted files gain one orbitope each (MEAS-13). With any column order as well, tpl-tub-ss16 goes from 11 orbitopes over 534 columns to 16 over 5,011. That is a count, not a gain. On generated models the two recognition repairs change nothing by themselves (`651fe6c51`): LP iterations 1.000 on colouring and crew and 1.004 (0.998 to 1.010) on bin packing. Together with SYM-09's merging, its 29 real files read 1.021 (0.966 to 1.079), from the seven that at least one build finished on some seed. None improves on its own, by LP iterations or by final gap. The best is nh97_tension, 0.945 (0.870 to 1.028). No wrong answer in 110,000 exact solves of `651fe6c51`. Recognition needs SYM-10 below it: without that fix, any column order alone gave 224 wrong optima in 80,000 solves.
- **Decision:** Killed as built, with SYM-09. All 29 files were unrun and none improves. The repair alone is `9d2fc4d2c`, not pushed.
- **Reopen if:** permitted, unrun files turn up that finish within the limit and hold copies of rows that clique merging pulls apart, as in the colouring and crew models, where the change read 0.113. Without that merging, the repair has shown no gain.
- **Links:** [census](https://ampcode.com/threads/T-01a29d44-abb3-7239-ad28-9fd8553765e3), [SYM-09 build](https://ampcode.com/threads/T-01a29d2f-4252-74cf-8bb1-1dc760250371)

### SYM-12 · Keep the symmetry group in step with the global box · Parked

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (symmetry study)
- **Cross-examined by:** nobody yet
- **Mechanism:** `HighsNodeQueue::pruneInfeasibleNodes` makes a bound global once every open node has it. With symmetry handling that bound holds only for the copy the tree kept. A feature that drops the nodes but keeps those bounds and the root's group lets orbital fixing spread them over a whole orbit. So whenever the tree is dropped or re-rooted, first drop every generator that does not map the global bounds to themselves, recompute `globalOrbits`, and split orbitopes whose copies have different bounds. A safety rule with no speed effect. Also called: group and global box, `PG_SYMFIX`.
- **Evidence:** Worker's figures. It explains the wrong optimum of the proof-tree probe (`PG_SOFT`) on neos-1430701, 1 thread, started from a point of -76 where the optimum is -77, restarts after 50 and after 200 nodes. On seed 1, the only one of seeds 0-2 where symmetric columns had been tightened, the probe ends at -76 and -76.33. Without bound-change conflicts it is still wrong, -76 twice, so learned conflicts are not the cause. With only the generators that map the global box to itself there is no wrong answer; one of those runs stopped at 25 s with -77 found. Ordinary HiGHS detects symmetry again when it restarts, so this fault does not reach it. Not tested: `PG_PEEK`, orbitopes, 8 threads, so the orbitope part is reasoning and not a result.
- **Decision:** Parked until a change restarts, reuses or splits the tree without a new detection. It goes in with the first of those and not alone. Lines: identical paths on the 69 files at 1 and 8 threads while that feature is off, and no wrong answer in `repeated-blocks` with a restart forced every 5 nodes, where the build without the rule must fail.
- **Reopen if:** a brief keeps global bounds after dropping or re-rooting the tree and does not detect symmetry again.
- **Links:** [study](https://ampcode.com/threads/T-01a2a0ed-48d8-73c8-bf77-4277f675cd88)

### SYM-13 · Lexicographic reduction in branching order · Parked

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (symmetry study), after van Doornmalen and Hojny's work in SCIP
- **Cross-examined by:** nobody yet
- **Mechanism:** For each generator outside an orbitope, keep only solutions whose branched columns, in branching order, are at least as large as their image. Unlike orbital fixing it covers general integer columns. The form tested adds up to 60 products of generators. Also called: lexred, `lexset`, `mip_lexicographic_reduction`.
- **Evidence:** Worker's figures. `21eb77d65` on `9b74bdc01`, mixed orbitopes off, 1 thread, heuristics off, best known point given, 120 s, ten files, LP iterations over the base. Fresh seeds 11-15: 0.734 (0.453 to 1.189), 0.844 without noswot, against a line of 0.90, or 0.95 without the best. noswot 0.207 and rout 0.210 carry it; the other eight read 1.005, not registered. neos-3703351-marne probably loses a little. **With SYM-04 on at width 10 it leaves 27 of 30 runs identical**, seeds 0-2: SYM-04 leaves no generator outside an orbitope on six of the ten files. `repeated-blocks`: 47,130 cases, 0 failures, and a build with the order reversed fails.
- **Decision:** Parked, because SYM-04 covers what it gains. Don't build it beside SYM-04.
- **Reopen if:** SYM-04 is killed, or permitted files that need a tree keep generators outside orbitopes with SYM-04 on and improve there. Rebase it first: its base lacks `97501e0fd` and `2ce5c51e0` and so fails two bank entries. It has not run at 8 threads.
- **Links:** [study](https://ampcode.com/threads/T-01a2a0ed-48d8-73c8-bf77-4277f675cd88)

### SYM-14 · One strong-branching test for each orbit · Killed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (symmetry study)
- **Cross-examined by:** nobody yet
- **Mechanism:** Columns of one orbit have the same strong-branching result at a node, so test one and reuse the answer for the others.
- **Evidence:** Worker's count, ten files with generators outside orbitopes, seeds 0-2 pooled, 1 thread, heuristics off, best known point given. LP iterations spent on an orbit already tested at the same node in the same direction: rout 2.4% of all (3.4% on its highest seed), enlight8 0.9%, the other eight under 0.1%. The line needed 5% on three files. The counter misses tests that close a side; if every iteration it missed were a repeat, two files would pass 5%, neos-3703351-marne at 7.8% and rout at 5.7%. Three files do no strong branching that counts: drayage-25-27, mkc1 and neos-3075395-nile.
- **Decision:** Killed at the count; the saving is too small to build for.
- **Reopen if:** three permitted files each spend at least 5% of their LP iterations on such repeats.
- **Links:** [study](https://ampcode.com/threads/T-01a2a0ed-48d8-73c8-bf77-4277f675cd88)

### SYM-15 · Copies of learned conflicts under symmetry · Killed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (symmetry study)
- **Cross-examined by:** nobody yet
- **Mechanism:** Map each learned conflict through the generators and store the copies too, at most five each. Also called: conflict images, symmetric learning, `img5`.
- **Evidence:** Worker's figures. `21eb77d65` on `9b74bdc01`, 1 thread, heuristics off, best known point given, ten files, seeds 0-2: LP iterations 1.037 (0.899 to 1.198) over the base, line 0.90. rout is the worst that all runs finish, 1.370 (1.00 to 1.88).
- **Decision:** Killed as built.
- **Reopen if:** conflicts explain symmetry fixings instead of keeping them as literals, which makes them shorter. HiGHS gives those fixings no reason today.
- **Links:** [study](https://ampcode.com/threads/T-01a2a0ed-48d8-73c8-bf77-4277f675cd88)

### SYM-16 · Round the fractional column, not the branching column of the orbitope · Landed

- **Theme:** Symmetry
- **Proposed by:** upstream's fix; found missing in the fork by T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46 (#3873)
- **Cross-examined by:** the coordinator read the diffs and rescored the paths from the raw logs
- **Mechanism:** When an orbitope moves the branching column, `resolveLp` rounded the column it had moved to. The fractional one kept its value, and the point was offered although it was not integral. Rounding now keeps its own table of columns.
- **Evidence:** Without the change a unit case is offered a column at 0.5. Status, bounds, nodes and LP iterations are identical on the 19 long files at 8 threads and at 1 thread, seed 0, on both bases. No answer changed on two sets of 140,000 generated "small" models, one on each base. These runs say nothing about the repair itself: a counting build reached it on none of the generated models and on none of the long files (1 thread, 120 s).
- **Decision:** `5ef561b1e` landed in the second set of PRE-11, whose gates ran once on its last commit, `ba6844b28`. The lines were met on `bf89766c0` and again on `adb857943`. No speed effect is expected.
- **Reopen if:** a rounded point with a fractional integer column is offered
- **Links:** [thread](https://ampcode.com/threads/T-01a29dd6-f358-7304-b114-64bde0174dcb), [finder](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46)

### SYM-17 · Replace symmetric continuous columns by one · Unexplored

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (SCIP comparison)
- **Cross-examined by:** none recorded
- **Mechanism:** If every column of an orbit is continuous, the average of a solution over the symmetry group is feasible with the same cost, so all columns of the orbit may be set equal and replaced by one. For integer columns this is wrong: the largest stable set of a six-cycle has 3 nodes, but with all six columns equal each is at most 1/2, so only the empty set is left. SCIP 10.1.0 has no presolver for it either.
- **Evidence:** None. No scan was made for permitted files with an orbit of continuous columns that presolve leaves.
- **Decision:** Not counted.
- **Reopen if:** A text scan finds such orbits on at least four permitted files from two contributors, after HiGHS's presolve.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a21b-55b5-7716-916d-cbb651c747bf), [report](https://ampcode.com/artifacts/scip-comparison-report-d7fdfb4e-08b3-4ee4-ac05-70708024c0ab), SYM-02, SYM-04, SYM-13

### SYM-18 · Record a symmetry as soon as it is known · Landed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (catalog synthesis)
- **Cross-examined by:** the coordinator (Opus 5.6) read both commits in full and found no fault, and ruled how to read the seeds on which neither detection ends before they ran again
- **Mechanism:** After the first leaf, the search for symmetries walks down to another leaf for every symmetry and compares the whole graph there, although most symmetries move a few vertices. On neos-4306827-ravan that takes 878 levels for each of 1,520 symmetries. Count the vertices that share a cell with others and stood in another cell on the first path. At zero, the rest of the walk would repeat the first one, so the map is known. Look up the edges of the vertices that it moves and record it there. The symmetries, their order and the orbitopes stay the same, and a search with a work limit (SYM-02) stays as it was. Also called: early automorphism, `findEarlyAutomorphism`.
- **Evidence:** Lines in `RULE.md`, sha256 `19b8922e…`, before any whole solve. **Every path is the same:** 69 allowed files at 1 and at 8 threads on `master` and at 8 on the stack head, and up to six large files stopped at 200 nodes. **Instructions at 1 thread 0.99985 pooled over 68 files,** the highest 1.00079 on gt2. The symmetries are the same on 1,399,996 generated models, where none of 9,058,682 maps checked by brute force breaks its model, and on all 648 permitted files that could be compared. On four seeds with entries that stand twice or with cut hashes neither detection ends in 300 s, and both had found the same. The edge check alone: 5,000,000 cases, none wrong except all 364,458 with an edge that stands twice, which no model in HiGHS can hold. *Detection alone, one core:* 42.0 to 0.84 s on neos-4306827-ravan and 53.5 to 1.27 s on neos-4724674-aorere, where the root waits for it for 0.29 of the wall at 8 threads (phase clock, stack `c61db4b3b`). It gains little on neos-913984 and the graph40 models, whose symmetries move many vertices (SYM-19).
- **Decision:** **Landed on `master` on 2026-12-25 in part A, [`2d12c4104`](https://github.com/mark-lawrenson/HiGHS/commit/2d12c41047d1346af9f5fc0498d61e9a48b662b0).** The ledger has its gates, the one that was missed, and the speed guard. The coordinator scored the raw rows with its own script and got the same paths, instructions and symmetry counts. Lines 1, 2 and 4 are met. Line 3 is met, except on 4 of the seeds with doubled entries or cut hashes, where today's detection doesn't end either. It is on the next 2x stack as `39eee56d5` and `5221cf568`; the gates run once for the whole stack. It answers the "Reopen if" of SYM-03, a permitted model where detection takes a large share of the solve, without a limit on the work. No speedup is claimed: published logs put detection at 0.2% of the time over the benchmark set.
- **Reopen if:** Not applicable, it landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a), SYM-02, SYM-03, SYM-07, SYM-19

### SYM-19 · Refine a cell by its touched vertices alone · Landed

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (catalog synthesis)
- **Cross-examined by:** the coordinator (Opus 5.6) read `f97fe6eec` in full and found no fault
- **Mechanism:** To refine a cell, symmetry detection looks at every vertex of it to find those with a changed neighbour. On neos-913984 it looks at 1.2 billion vertices to find 34 million. Link the changed vertices to their cell when they change, and move and sort only these; keep the hash values in an array instead of a hash table. The order of the vertices inside a cell may change, and nothing reads it: the search distinguishes the smallest vertex of a cell, hash values are sums, and at a leaf every cell holds one vertex. It serves the files where SYM-18 gains little, because their symmetries move many vertices. Also called: touched vertices, `touchVertex`.
- **Evidence:** Lines in `RULE.md`, sha256 `a25915a7…`, before any whole solve; the base is SYM-18. **Every path is the same:** 69 allowed files at 1 thread on `master` and at 8 on the stack head, and two large files stopped at 200 nodes. **Instructions at 1 thread 0.99973 pooled over 68 files,** the highest 1.00006 on ic97_tension, the lowest 0.962 on neos-3045796-mogo. The symmetries are the same on 1,399,999 generated models, where none of 9,046,617 maps breaks its model, and on all 648 permitted files that could be compared. On one seed with entries that stand twice neither detection ends in 300 s, and both had found the same 22. Eight planted faults were all caught. *Detection alone, one core, SYM-18 against both:* 89.2 to 38.2 s on graph40-40-1rand, 16.7 to 5.0 s on neos-913984, 9.3 to 3.2 s on graph40-20-1rand. Summed over the seven files above 5 s it falls to 0.67 on a shared server, where about half was predicted.
- **Decision:** **Landed on `master` on 2026-12-25 in part A, [`2d12c4104`](https://github.com/mark-lawrenson/HiGHS/commit/2d12c41047d1346af9f5fc0498d61e9a48b662b0).** The ledger has its gates, the one that was missed, and the speed guard. The coordinator scored the raw rows with its own script and got the same paths, instructions and symmetry counts. Lines 1 and 2 are met. Line 3 is met, except on 1 of the seeds with doubled entries, where SYM-18's detection doesn't end either. It is on the next 2x stack as `b63765837`, on top of SYM-18, which doesn't need it. No speedup is claimed.
- **Reopen if:** Not applicable, it landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a), SYM-18, SYM-02, HEUR-37
