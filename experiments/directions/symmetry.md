# Symmetry

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### SYM-01 · Full stabilizer for orbital fixing · Active

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (speedup oracle)
- **Cross-examined by:** a second Opus 5.6 thread builds and tests it
- **Mechanism:** After branching, HiGHS keeps only the generators that happen to fix the branched columns. Computing a fuller stabilizer from random products of generators keeps more symmetry, so more columns can be fixed at nodes. Also called: Schreier elements, `SYMSTAB`.
- **Evidence:** Oracle, 1 thread, seeds 3-9, time: neos-1430701 0.488, qiu 0.557 with the aggregator off in both arms, rout 0.663, others 1.02 to 1.04. New build, 8 threads, seed 0, 19 long files: wall 0.918 and LP iterations (count) 0.886, or 0.978 and 0.949 without neos-1430701.
- **Decision:** Active; seeds 1-2 are running. The gain is concentrated on a few symmetric files.
- **Reopen if:** Not applicable while it runs.
- **Links:** [build](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e), [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### SYM-02 · Presolve that keeps symmetry · Active

- **Theme:** Symmetry
- **Proposed by:** Opus 5.6 (speedup oracle)
- **Cross-examined by:** a second Opus 5.6 thread builds and tests it
- **Mechanism:** The aggregator can substitute columns in a way that destroys the model's symmetry. A guard compares symmetry before and after, and presolves without the aggregator when it would be lost. Also called: symmetry guard, symmetry lost in presolve.
- **Evidence:** The guard fires on 2 of 69 files, one of them qiu. 8 threads, seed 0, 19 long files: wall 0.943, but 1.000 without qiu, which reads 0.329. Together with SYM-01: wall 0.840, LP iterations (count) 0.810, and wall 0.895 without qiu.
- **Decision:** Active; seeds 1-2 are running. Turning the aggregator off everywhere is not free: neos-3703351-marne needs 1.198 of its LP iterations over 3 seeds.
- **Reopen if:** Not applicable while it runs.
- **Links:** [build](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e), [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### SYM-03 · Work limit on symmetry detection · Active

- **Theme:** Symmetry
- **Proposed by:** Opus 5.5 (Track 5 worker)
- **Cross-examined by:** the Track 5 gates, together with the hand-off it travels with
- **Mechanism:** Stop the search for symmetry after a fixed amount of deterministic work (1e8), so that a large model does not spend its time there. Also called: symmetry cap, `mip_symmetry_detection_work`.
- **Evidence:** On widden, detection took 81 s of a 281 s solve. With the cap widden runs at 0.696 of its time at 8 threads and 0.746 at 1 thread, 3 seeds each, with the same optimum.
- **Decision:** Active as part of Track 5, the hand-off of the first root LP to the interior point solver. The figures for the package are mostly the hand-off's, and the cap has no verdict of its own.
- **Reopen if:** Not applicable while Track 5 is in its gates. SYM-02 needs a similar limit, since detection on an original model can also run long.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L251), [Track 5](https://ampcode.com/threads/T-01a29a62-3559-77e7-bdac-980a8e3e7abe), [first Track 5 thread](https://ampcode.com/threads/T-01a2904e-4bcd-7534-bc8d-61fa05341441)

### SYM-04 · Orbitopes on mixed columns · Reopened

- **Theme:** Symmetry
- **Proposed by:** Opus 5.5 (presolve and root probe) built the first prototype
- **Cross-examined by:** Opus 5.6 found it unsound, and its own first repair too
- **Mechanism:** HiGHS uses orbitopes only on binary columns. Extend them to blocks that also hold integer and continuous columns, ordering the copies to remove equivalent branches. Also called: mixed-orbitope symmetry, `symthr`, `symord`.
- **Evidence:** Prototype, 8 threads, wall: neos-1430701 0.41, noswot 0.58. In tests it lost a solution family in 100 of 400 trees, `symthr` in 241 of 400, `symord` in 0 of 460. `symord`, 3 seeds, LP iterations (count): noswot 0.112, neos-1430701 0.334, mkc1 1.000, neos-3703351-marne 1.345; overall 0.4742 (0.157 to 1.437). On top of SYM-01, 3 seeds, critical path: noswot 0.122, neos-1430701 0.610, marne 1.051, mkc1 1.161.
- **Decision:** Parked by pre-screen, then reopened by Opus 5.6. The first form is unsound and must not be reused. The repair adds [x > t] to the order for a branching on a general-integer row, and each queued node carries its orbitope branchings as they were made. It gave no wrong answer on 4,400 random models. Without noswot it is worth only 1 to 2% over 19 files, so it is a second step for the SYM-01 thread, chosen per component.
- **Reopen if:** Already reopened. Any new counterexample to `symord` closes it again.
- **Links:** [repair](https://ampcode.com/threads/T-01a29a72-32f6-717d-ab0a-cd4f61d48e27), [prototype](https://ampcode.com/threads/T-01a2979f-1f36-7708-ac2b-ef19a7f6a47c)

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
