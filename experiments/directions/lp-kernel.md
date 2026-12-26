# LP kernel

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### LP-01 · Hand a stuck first root LP from simplex to an interior-point solver · Landed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (roadmap oracle)
- **Cross-examined by:** Sol 6.1 rescored the energy line; Opus 5.6 repaired builds without HiPO
- **Mechanism:** When dual simplex passes a deterministic work budget on the first root LP, the MIP stops it and solves the LP with HiPO and crossover, or with IPX in a build without HiPO. Also called: Track 5, root-LP hand-off, `simplex_work_limit`, `mip_root_lp_handoff_work`.
- **Evidence:** Energy line, 26 files, seeds 2 and 3, 1 thread, 300 s: better primal bound 11 to 3, better dual bound 16 to 1, time 0.980 on 16 pairs that both finished. Long models, no difference shown: 1.0026 (0.9961 to 1.0071) at 1 thread on dedicated hardware (`8ef9e6089`), 0.9895 (0.9591 to 1.0184) at 8 threads on 6 pairs (`217283c4a`). Those builds and the energy line's (`1eb1ce481`) also had the symmetry cap (SYM-03). Without it, `978cb7371` against `534ba56db` at 1 thread, in a build without HiPO: bench 0.9988 (0.9984 to 0.9992, 79,341 pairs, 0 outside, rounds 1), no difference shown; corpus-bench 0.9836 (0.9719 to 0.9944, 44 pairs, 2 outside, rounds 1), no difference shown; long-bench 0.9904 (0.9569 to 1.0294, 6 pairs, 13 outside, rounds 1), no difference shown. The same patches as `3964a54de` keep master's path on all 19 long files. Without HiPO in the build, the IPX fallback (`3918f9236`, with the cap) reads time 0.366 on 6 energy roots at 8 threads (worst 1.377) and 0.450 at 1 thread (worst 1.707).
- **Decision:** Landed as [`978cb7371`](https://github.com/mark-lawrenson/HiGHS/commit/978cb73711a99a4f7114760b866bc7a649bde208), without the symmetry cap. Its gates pass; gate and corpus with HiPO ran on `3964a54de`, the same patches on an older master. The energy line used the files the budget was fitted on, so it tests fresh seeds and not unseen models. The budget, 1.25e10, sits between two allowed files, trex_vopt-uc-20-168h and gasprod2-2; irish-electricity, banned since, was in the same screen and did not set it. No gain is claimed on long files, where the first root LP is 1.18% of wall. Two known limits. On `ffa06a45`, with the budget forced to 300, 3 of 8 seeds take 9 to 19 s where master takes 0.6 to 1.5 s, with the right answer; at the default of 1.25e10 the path is master's. The flag that stops the IPM when simplex finishes first is not checked in HiPO's factorisation, basiclu, or the simplex clean-up after crossover. The longest wait seen on the long files is 0.17 s, but the clean-up ran up to 78 s on an energy root.
- **Reopen if:** Not applicable while active. `gasprod2-2` is the case to start from: its root LP takes longer with the IPX fallback than with simplex.
- **Links:** [ledger L20](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L20), [ledger L146](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L146), [ledger L224](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L224), [ledger L251](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L251), [`77e1d2d`](https://github.com/mark-lawrenson/HiGHS/commit/77e1d2d), [current thread](https://ampcode.com/threads/T-01a29a62-3559-77e7-bdac-980a8e3e7abe), [Sol thread](https://ampcode.com/threads/T-01a2950b-ab07-774e-af8e-8249f216e4cb), [first worker](https://ampcode.com/threads/T-01a2904e-4bcd-7534-bc8d-61fa05341441)

### LP-02 · Warm LP starts for nodes taken from the queue · Landed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Fable 5.2 (gap hunt) traced a wrong answer; Opus 5.6 fixed it and duplicate cut rows
- **Mechanism:** A node taken from the queue normally starts its LP cold. This restores the cut rows the node had, maps the parent's basis by row identity and starts warm. Also called: Brief 2, L1, warm node installs, `mip_warm_install`.
- **Evidence:** Shadow count, 11 long files, seeds 0-2, 8 threads, 12,729 installs: LP iterations 0.210 of a cold start and CPU 0.440, against a line of 0.5. Solves, 19 long files, 8 threads, LP iterations of option on over off, discarded work counted: seeds 0-2 0.862 (0.782 to 0.944), fresh seeds 3-5 0.877 (0.795 to 0.960) and 0.901 without neos-885086. mkc1 reads 0.771 on seeds 0-2, 1.315 on 3-5 and 1.000 (0.878 to 1.139) on 6-17. There it takes 0.75 of the nodes and 1.34 times the LP iterations a node. Main cause: an install adds the parent's cut rows and keeps those the worker's previous node left, so the LPs hold 1.98 times the cut rows. A diagnostic build that drops the leftover rows reads 1.02 times the rows and 0.96 times the iterations a node, but 1.09 times the nodes and 1.04 times the total, so it saves nothing on mkc1. Child LPs came back only about a third of the way, which is not explained, and neither is the 1.315 on seeds 3-5. Over all 19 files, seeds 0-2, dropping the rows left by the previous node was tried and closed: CPU 1.006 (0.924 to 1.095) of keeping them, nodes 1.105, with 0.580 of the cut rows per LP. Time on seeds 0-2 is 0.965 (0.950 to 0.981) of a placebo on the same path, and the net saving 1.06% of thread time.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`cf6bd43a3`](https://github.com/mark-lawrenson/HiGHS/commit/cf6bd43a311ba10be69ea52d9008691bf4339793), and on by default since [`2c1627a11`](https://github.com/mark-lawrenson/HiGHS/commit/2c1627a11b56a72b2fe3553ef65d59cd0f85f75b). The Space waived the mkc1 limit on 2026-12-22, for the stack only, and the verdict is that of the whole stack (MEAS-01). Seeds 3-5 pass 0.92 pooled and 1.00 without the best file, but mkc1 breaks the registered limit of 1.30 per file, and that line stands as failed. The reading of the 12 further seeds was fixed before they ran, and their interval lies wholly below 1.30, which is what the waiver rests on. Two faults are fixed and tested, one of them a wrong answer (`89adefc3`). The gates pass with 0 failures on `6c6770cd0`. No speed is claimed for it alone.
- **Reopen if:** A stack loses with it. Don't start from the cut rows an install leaves in the LP then: dropping them saved nothing.
- **Links:** [ledger L15](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L15), [ledger L151](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L151), [current thread](https://ampcode.com/threads/T-01a29a62-0954-7071-aff2-5776c2356082), [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e), [Sol build](https://ampcode.com/threads/T-01a294ca-db39-76fc-b214-58df336be61c), [first build](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc), [briefs](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### LP-03 · Dual simplex kernel speedups with a dedicated LP benchmark · Killed

- **Theme:** LP kernel
- **Proposed by:** the HiGHS Research Space, for Mark
- **Cross-examined by:** planned: the Astra 6.3 and Fable 5.2 oracles receive the profile and look for kernel ideas
- **Mechanism:** Record the LPs that the MIP solves, with basis, bound changes and options, and replay them pivot for pivot. Then profile time inside a solve (factorisation, triangular solves, pricing, ratio test) and prototype the largest item. Also called: LP kernel lane, LP harness.
- **Evidence:** No speed result yet. On node LPs with warm installs and the weight carry, pivoting and factorisation are about 62% of LP solve time. Triangular solves are 33.3%, per-solve passes 26.6% and fresh weights 2.9%; on master they are 27.5%, 21.8% and 19.4%. On standalone LPs triangular solves are 39.8%, or 56.0% pooled. These are sampled shares, worker's figures, from 16 long files at one seed and 23 standalone LPs. All 129,532 profiled solves repeated their status, iterations and objective; the check of every pivot is not finished. The earlier Fable gap hunt put LP at 62.6% of CPU in the mean of 19 long files (seed 0, 8 threads): pivoting 28.4%, steepest-edge weights from scratch 11.6%, factorisation 3.0%, other per-solve passes 19.6%. That hunt verified no single LP change worth 10 to 25%.
- **Decision:** Its thread ended on 2026-12-22 with every candidate stopped: Devex by model (LP-60, parked), refactorising at another rate, and FTRANs solved side by side. That sinks these candidates and not the aim. The node LP kernel (LP-64) and LP-69 took over the work inside a solve. The recorder and the replay were never put on `main`; they are in the thread's archive `lpk-final.tgz`.
- **Reopen if:** The LPs of a MIP have to be replayed pivot for pivot again. Take the recorder from the archive.
- **Links:** [kernel thread](https://ampcode.com/threads/T-01a29ae6-6590-7230-a0a1-78ce6ef2ba0e), [LP session](https://ampcode.com/threads/T-01a29acf-c6f1-7363-89b6-2d822b76ca50), [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e)

### LP-04 · Skip most of the dual ratio test when the first group suffices · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (tree and LP oracle)
- **Cross-examined by:** the LP kernel thread (Opus 5.6) profiled the ratio test and stopped it
- **Mechanism:** The bound-flipping ratio test gathers all candidates and scans them again to group them. Keep up to 32 tight candidates during the first scan. If the first group already covers the infeasibility, choose from it and flip nothing; otherwise run today's code. Also called: ratio-test shortcut, CHUZC bypass, BFRT shortcut.
- **Evidence:** Shadow count on 19 long files, seed 0, 8 threads, partial solves: the shortcut applied in 598,252 of 688,210 ratio tests and could avoid 74.1% of candidate revisits, with no mismatch in the chosen column. That counts visits and not CPU. In a profile of node LPs from 16 long files, the two routines take 2.6% of LP solve time on master, 3.1% with warm installs and the weight carry, and at most 8.5% on one file (air04).
- **Decision:** Killed on size, before a build. Removing both routines entirely would save about 1.6 to 1.9% of CPU, and the revisits sit in `chooseFinal`, which is only 0.8 to 0.9% of LP solve time.
- **Reopen if:** The ratio test takes well over 10% of solve time on a class of LPs that matters.
- **Links:** [proposal](https://ampcode.com/threads/T-01a29ae6-73f6-70b6-9b05-76fe3aa5f3c1), [LP kernel thread](https://ampcode.com/threads/T-01a29ae6-6590-7230-a0a1-78ce6ef2ba0e)

### LP-05 · Carry dual steepest-edge weights across node restores and cut rounds · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (second wave for node bases, sixth wave for cut rounds); Opus 5.5 (Search worker) for the P1 design
- **Cross-examined by:** Fable 5.2 reopened it after a same-LP test; Opus 5.6 now owns it
- **Mechanism:** HiGHS recomputes pricing weights from scratch after a basis restore or cut round. This keeps them with the basis. Also called: P1, Track A, DSE carry, `a5fdeec`, reopen-p1.
- **Evidence:** Same LP from the same basis with fresh and carried weights, 19 files, 1 thread, seed 0: pooled iterations (count) 1.0000 over 1.86M, worst file 1.0055. Earlier times: Track A 1.036 (0.893 to 1.198) on long files; cut rounds 1.074 (0.912 to 1.295) on long files, 1.216 (0.958 to 1.753) on energy. Whole-solve iterations at simulated 8 threads read 1.012 (0.914 to 1.120) on 51 pairs, without neos-885086. On that file the carry used at least 10.5, 2.2, 19.1 and 0.81 times the iterations on seeds 0, 1, 2 and 4 (two runs hit the 3,600 s limit), at least 4.35 in geomean; seed 3 had not finished. With the file in, seeds 0 to 2 read at least 1.13 (0.96 to 1.34) on 54 pairs. Real 8-thread runs on that file, seeds 0 to 9, then read 4.84 (1.40 to 16.68), and fresh seeds 10 to 19 read 1.20 (0.34 to 4.28), all optimal. Both sets together, a reading nobody registered, give 2.41 (1.01 to 5.73). Same LP on 26 energy files, 1 thread, seed 0, carried over fresh iterations: 1.0034 pooled over 107,762 restores and 0.9942 over 17,500 cut rounds; no line failed.
  Ceiling with the kernel off, on the stack `3a665aa77`, orb figures of one thread and one seed, 19 long files, zero gaps. No gain is claimed. Of the CPU, 35.9% is outside the LP, 29.6% in the pivots, 12.6% in fresh weights and 21.9% in all other work around the pivots, where no function takes more than about 1.5%. Free weights would speed up the whole solve by 1.147. With 80% of the weights and an assumed 30% of the other work saved it is 1.203, and with everything but the pivots free 1.548. The kernel gives 1.40 per LP iteration on the same files.
  The carry extended to warm installs, seeds 0 to 2, one thread on the orb: time per LP iteration 0.898 (0.865 to 0.933), and fresh weights fall to 1.7% of CPU. Total time is 0.910 (0.802 to 1.031) and LP iterations 1.013 (0.896 to 1.145), so no gain is shown. mc7 takes 1.63 times the iterations and ran13x13 1.65 times. Four of the files hit the 200 s limit in some run. No unit case or gate was run on it.
- **Decision:** P1 was rejected on a weight-error clause for energy files, not on time. Fable 5.2 reopened it because wrong weights did not cost iterations. The ceiling is about 7.3% of CPU. The orb timing against a placebo on the same path passed: 0.906 (0.864 to 0.949) of wall on 19 long files at 8 threads, seed 0, with neos-885086 stopped at 2,000 nodes. That is the saving alone, not a gain over master. The path part then failed its registered line on neos-885086, so the rest of it was not started. Ten fresh seeds a side did not flag the file again, so the carry is not closed, but it has not passed either: the interval still allows a fourfold loss. The Research Space allowed the registered path part on the other 18 files on 2026-12-22, with the failed line left standing and the carry kept out of the stack until that is read. It has now been read: LP iterations 0.997 (0.947 to 1.050) of master over those 18 files, seeds 0 to 9, no file flagged. The Space then allowed the carry in the stack only, once its energy test and all gates pass. Both have passed, as `70ef9b0af` on `adf216d8f`. It stays only if the stack is better with it than without it. If it drops out, LP-60 is the fallback. `speedup t8` against the placebo is still owed. With the node-LP kernel (LP-64) on, HiGHS's own simplex spends 0.09% of CPU on fresh weights, against 13.1% on the stack alone (seed 0, worker's figures), so the carry left the stack on 2026-12-22, when the kernel entered it. The 0.09% leaves out the weights that the kernel works out itself. Those take 4.1% of all instructions, and loads and cold starts together 5.9% (1 thread, seed 0, 18 long files; 5.7% of 270,879 kernel solves start cold; [kernel thread](https://ampcode.com/threads/T-01a2a1b3-ef30-7292-92b4-55730c591d47)'s figures, not rescored). It is tried again only if the kernel drops out. With warm installs in the same build, 1.36% of CPU still goes on weights rejected at installs as belonging to another basis (3 seeds); joining the two is a second step, only if the carry passes. If it loses, the carry needs a rule that leaves such models alone, set on other files and tested on unused seeds. Fable 5.2 puts its chance at 0.35, down from 0.4. On 2026-12-25 the coordinator stopped a second look at it, as a replacement for the kernel: 1.14 to 1.20 can't replace 1.40, and neos-885086 is still open. It stays Parked.
- **Reopen if:** The node LP kernel stays off by default, as on `master` since [`34f328930`](https://github.com/mark-lawrenson/HiGHS/commit/34f3289308ac89964aff404f5e5a3a260ce95638): HiGHS's simplex solves the node LPs there, so the reason for leaving it out is gone. It then needs a port of `70ef9b0af` to that `master`, its gates, a count with the kernel off and an answer for neos-885086. Close it if the saving over the placebo is under 2% of wall, or energy files need more iterations.
- **Links:** [ledger L48](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L48), [ledger L90](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L90), [ledger L117](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L117), [ledger L234](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L234), [ledger L235](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L235), [ledger L317](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L317), [current thread](https://ampcode.com/threads/T-01a29ac1-5ec6-758c-8db9-243398c3a1fb), [reopening](https://ampcode.com/threads/T-01a29a72-45aa-7724-b853-0763f42f7ec9), [P1 worker](https://ampcode.com/threads/T-01a29362-6d9f-76ae-a772-90b995bac86d), [Track A](https://ampcode.com/threads/T-01a27c21-6f8e-774f-a32a-50405dc767b1), [cut rounds](https://ampcode.com/threads/T-01a2872a-58bf-77ba-9e0c-c454b69246b7), [ceiling](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b)

### LP-06 · Split the steepest-edge weight recompute over idle workers · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Sol 6.1 prepared the timed build; Opus 5.6 diagnosed the double solving and repaired it
- **Mechanism:** Computing fresh weights needs one triangular solve per row. With 8 threads, idle workers can take chunks of rows with identical results. Also called: Brief 3, row-chunk split, `3b3df165f`, `e4f3551fa`.
- **Evidence:** The recompute is 20.8% of root sub-MIP wall pooled over 11 files (8.3% without gasprod2-1) and 9.7% of 8-core time with tree restores. Long models on dedicated hardware, 8 threads, 4 rounds, 16 pairs: time 0.9540 (0.9199 to 0.9874), and 0.9954 for the same build against itself. On air04, 97% of rows were solved twice; the repair cuts that to 4%, but does not cut it on g200x740, mc7 or aflow40b. The repaired build reads time 0.931 on 8 files, a screen with two runs a file and no control. Its path and weights are identical to master's.
- **Decision:** Near miss: it leans faster, but the doubled interval does not show it. It waits for the weight carry, which removes most of the work it speeds up. On top of the carry it reads 0.993 (0.977 to 1.008) in wall on 19 long files, so it adds nothing shown there. Without the carry, on the same path, it reads 0.976 (0.935 to 1.019).
- **Reopen if:** The weight carry fails its path test. If the carry lands, close this.
- **Links:** [ledger L131](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L131), [repair](https://ampcode.com/threads/T-01a29a62-3559-77e7-bdac-980a8e3e7abe), [Sol build](https://ampcode.com/threads/T-01a294cc-3327-7005-87aa-343a5f907116), [first build](https://ampcode.com/threads/T-01a2932c-31dc-73c0-a2c2-eaea0eca3057)

### LP-07 · HiGHS's parallel dual simplex for stuck energy roots · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (combinations and repairs oracle, brief 9)
- **Cross-examined by:** Opus 5.6 recomputed the screen from its raw logs and compared it with the interior-point hand-off
- **Mechanism:** HiGHS already has a parallel dual simplex (`simplex_strategy=2`). A rule would switch it on for the first root LP of energy MIPs where serial simplex is stuck. Also called: 9c, PAMI, SIP, tasks strategy.
- **Evidence:** 10 energy roots, 8 threads, 3 repeats, one seed, 600 s cap: median serial over parallel time 1.3327 (higher is better) against a line of 1.25, range 0.793 to 1.932. Dropping any one of five roots gives 1.239. Two pypsa-eur roots lose in every repeat. Against the hand-off to HiPO, parallel simplex takes 3.73 times as long.
- **Decision:** Parked before a rule was written. The long set cannot pay for it, and the hand-off reaches the same roots with a large lead. The energy half of the value test is unfinished.
- **Reopen if:** The hand-off to HiPO does not land. Finish the energy value test and seed study first.
- **Links:** [ledger L13](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L13), [recheck](https://ampcode.com/threads/T-01a29a62-42f0-72ae-87a5-2487b97d8361), [screen](https://ampcode.com/threads/T-01a29420-fd0e-7786-94f5-0d1409ce0bad)

### LP-08 · Choose primal or Devex simplex for the clean-up after crossover · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (HiPO and Simplex workers)
- **Cross-examined by:** Sol 6.1 reconciled the repaired source and registered the guard; Opus 5.6 ran the guard
- **Mechanism:** Crossover can leave a basis that needs simplex clean-up. The change picks primal or dual simplex for it, and Devex pricing where that is cheaper. Also called: batch 19, sw-cleanup2, `5264236b0`.
- **Evidence:** Correctness is complete: MIP identity 66/66, LP identity 256/256, six clean gates. Instructions are 1.000018034706 of the base in geomean on 12 files. The original savings on four roots predate a repair. In the repaired guard, de-uc-2-36h read 1.079 and then 0.990.
- **Decision:** Held, not rejected. The timing guard stopped after 2 of 31 models because the same build timed against itself differed by 3.6%, over the 3% limit. No partial ratio from it counts.
- **Reopen if:** Dedicated hardware is available for the registered guard: per-model time at most 1.05 and clean-up halved on at least 3 of 4 roots.
- **Links:** [ledger L14](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L14), [guard](https://ampcode.com/threads/T-01a29a62-261a-72cf-9ac9-113c657b7895), [Sol guard set-up](https://ampcode.com/threads/T-01a294cc-0c17-76d7-b16e-63cf50b93ffb), [HiPO worker](https://ampcode.com/threads/T-01a2932d-1624-770f-81a1-02d14785a9c8)

### LP-09 · HiPO system choice by cost, with a fresh IPX restart · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (fifth wave to 2x)
- **Cross-examined by:** Opus 5.5 built four guard versions; no other model checked it
- **Mechanism:** HiPO can solve either the normal equations or the augmented system. The change picks the augmented system when normal equations cost over 1.3 times the operations, and restarts IPX from its own point when HiPO stalls. Also called: S+P, Track S, guard v3.
- **Evidence:** Guard v3 fixed both timeouts on repriced `pypsa-de-sec`. `hipo-energy` reads time 0.8643 (0.7822 to 0.9402) after 4 rounds, with no difference shown. Guard v4, an immediate restart on normal equations, was slower.
- **Decision:** Parked. The spread between files caps the verdict at 1.004 even if the target file reached 0.66. The rebased patch passed light, wide, lp and hipo.
- **Reopen if:** A change wins across the energy files and not only on one. H2, which forces the augmented system, has since lost on four of five roots.
- **Links:** [ledger L47](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L47), [ledger L313](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L313), [worker](https://ampcode.com/threads/T-01a27f30-3b72-73a8-b56b-759533cc47fc), [fifth wave](https://ampcode.com/threads/T-01a27ea6-72e7-7417-95fe-86812051f4bb)

### LP-10 · Work budget on cold dual simplex, then HiPO, for standalone LPs · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (sixth wave to 2x)
- **Cross-examined by:** none recorded
- **Mechanism:** An LP without a starting basis gets a fixed amount of dual simplex work. If that runs out, HiPO with crossover takes over. The redesign of 2026-12-24, `solver_select_strategy = 9`, counts the budget (1.25e10) in master's own work ticks, so an LP that finishes inside it keeps its path, and from two threads it starts HiPO beside simplex. Also called: M1r, Track 1 of the sixth wave, simplex-to-HiPO hand-off, `77c3c66`. The MIP root version is a separate entry.
- **Evidence:** Redesign, one commit, timed on `b483842cd` without LP-69: **on gasprod2-1, an LP relaxation of `mip-energy`, the hand-off takes 1.616 times as long as simplex** (1.605, 1.639, 1.607 and 1.612 in four rounds in turns, 5.65 s against 3.50 s in the mean, two threads, nothing else on the machine). All four rounds have the rows and columns in the file's own order, so they repeat one path: simplex needs 1.64e10 ticks and is stopped at three quarters of its work. **In 20 random orders simplex ends inside the budget each time, at 9.7e9 to 1.21e10 ticks**, and the hand-off never comes. Single runs on a shared orb: pypsa-eur-elec-50 29 s against 272 s, ethos-7tp-12seg 44 against 110, ethos-48tp 25 against 47. Of 56 LPs, 46 finish inside the budget with master's iterations and bytes, and 10 are handed over and end Optimal. Its gates have 0 failures, on `50d4ff859` and on `b483842cd`. First design: 29 LPs of 5 s or more 0.655 in time; `lp-energy-choose` 0.873 (0.772 to 0.976) after 4 rounds, where only 7 of 24 files gain, all PyPSA.
- **Decision:** Parked by the coordinator, who knew of the fault in the pair script. The run isn't the registered one, so this is a decision on the file as a user would solve it and not the verdict of that rule. Line 3, set before this was timed, allows no relaxation of `mip-energy` above 1.10. It is missed on the file as it is, and by the counts would not be on the same LP in another order. The rest of the timing (`lp-energy`, `lp-extra`, 25 other relaxations) was not run, so no gain is shown and none is disproved. The code is `90c97f650`, on LP-69 and `b483842cd`, and is not pushed. The timing job, harness commit `151fb78`, isn't landed. Its rule promises a fresh order in each round and its pair script gives none, so repair that before it is used.
- **Reopen if:** A hand-off that doesn't stop a simplex solve that is about to end. It needs a sign of how much work is left that costs nothing to read and wasn't fitted to these files. Test it over several orders of each LP. A race that counts the work of both solvers was simulated: worst case 1.25 against 1.64 for the budget, with constants fitted to these files, so it was dropped.
- **Links:** [ledger L233](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L233), [ledger L316](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L316), [worker](https://ampcode.com/threads/T-01a28776-d925-7318-8dbf-e1af6e7e7192)

### LP-11 · Keep a stack of simplex iterates with their factors at nodes · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (roadmap, Track 4) for factor reuse; Opus 5.5 (Track 4 worker) for the stack
- **Cross-examined by:** Fable 5.2 (gap hunt) proposed a cheaper format; a later hot-child count checked the remaining exposure
- **Mechanism:** Keep recent simplex iterates, with factor and weights, so that a return to a nearby node skips refactorisation. Also called: Track 4 stack, factor stack, kept iterates, `4fcd19f`.
- **Evidence:** Shadow screen, 23 long models, 8 threads. CPU saved is 5.82% in geomean at 128 MB per worker, with the worst peak memory at 2.66 times, and 5.22% at 8 MB (1.27 times). One kept iterate saves 2.4%. A cut-row weight carry adds a ceiling of 2.82%. The later count puts strictly removable work at 1.1520% of eight-core wall, or 2.2885% with fresh weights.
- **Decision:** Below the 8% CPU bar at acceptable memory. The measurements and patch are kept.
- **Reopen if:** A cheaper format, without row copies and with packed weights, fits 64 entries in 8 MB, or a remeasured stack plus carry passes 8%.
- **Links:** [ledger L25](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L25), [ledger L235](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L235), [Track 4](https://ampcode.com/threads/T-01a29037-02ba-7250-8c42-442c5990891c), [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e)

### LP-12 · Compute fresh steepest-edge weights by columns · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (LP gap hunt)
- **Cross-examined by:** none recorded
- **Mechanism:** Fresh weights need one backward solve per row. When few rows have a nonbasic slack, summing squared entries over those columns gives the same weights with fewer solves. It falls back to rows when a weight exceeds 1e12. Also called: L4, weights by columns.
- **Evidence:** Shadow on master's path, 19 long files, seed 0, 8 threads: it saves 1.6% of CPU, and matches master's weights on well-conditioned bases.
- **Decision:** Waits. It is small, exact and ready to build, but a restore that carries its weights does not need it.
- **Reopen if:** The weight carry is rejected again. Its lines are a relative error of at most 1e-9 and a saving of at least 1% of wall against a placebo.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e)

### LP-13 · Small identical-path simplex items waiting to land · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (Simplex and LP relaxation workers)
- **Cross-examined by:** Sol 6.1 successor threads took over the items
- **Mechanism:** Three changes that keep every pivot the same. dsenz sums a steepest-edge weight over its nonzeros only. P25 and P27 cheapen the dual objective and avoid copying right-hand sides. P26 skips fixed columns in the LP relaxation. Also called: `69303daf2`, `56bb591b6`, P25+P27, P26.
- **Evidence:** Whole-solve instructions: dsenz saves 0.948% over 6 files, and P25 with P27 saves 0.630% over 8 files. P26 saves 0.335% over 12 files and 19.78% of the LP relaxation's own instructions, almost all of it on air04.
- **Decision:** Reopened on 2026-12-22. On 2026-12-23 all of it (dsenz, P25, P26 and P27) is in the batch of same-path savings, `5576d6101` on `c64f0a3de`, which met its lines and landed that day as part of [`50d4ff859`](https://github.com/mark-lawrenson/HiGHS/commit/50d4ff85903bffda6489dcd9dfaa0e3cd9795142). There the set of nine commits takes 0.949 of the instructions of `ba6844b28` on the 19 long files, on the same paths. The batch counts 0.950178 of master's instructions on 12 files and keeps the paths of all 95 allowed files at 1 and 8 threads, both read on `43b7b8e45`; on `c64f0a3de` the paths of the 19 long files are the same too. No gate failed and no battery was "slower". On the stack with the kernel of LP-64 the batch counts only 0.995 (rule R1). P26 alone counts 0.997011, almost all of it on air04, read on `2c8e54013`; the others have no fresh figure of their own. If node LPs move to the kernel of LP-64, P26 still saves, and dsenz, P25 and P27 save only on solves HiGHS still does (read from the code of `6db69a304`, not measured). Before that: They wait for integration. P25+P27 later needed a pointer repair, and its figure predates that. P26 is below the 0.5% whole-solve bar but meets the subsystem bar.
- **Reopen if:** Not needed; landed.
- **Links:** [Simplex worker](https://ampcode.com/threads/T-01a2932c-31dc-73c0-a2c2-eaea0eca3057), [Simplex successor](https://ampcode.com/threads/T-01a294cc-3327-7005-87aa-343a5f907116), [LP relaxation worker](https://ampcode.com/threads/T-01a29362-7f9c-72cf-a5ca-2102f6e23259), [LP relaxation successor](https://ampcode.com/threads/T-01a294cc-20dc-77a4-9af4-90604c93e10c), [same-path batch](https://ampcode.com/threads/T-01a29d44-bbfb-71d3-9a2a-85852586aad7)

### LP-14 · Reuse HiPO scratch buffers · Parked

- **Theme:** LP kernel
- **Proposed by:** the Transition Zero list (item 9)
- **Cross-examined by:** Astra 6.3 measured the headroom
- **Mechanism:** Serial HiPO allocates work vectors again for each solve. Keeping them would save the allocation. Also called: TZ #9, serial HiPO scratch.
- **Evidence:** Allocation took 0.25% of solve time on Netlib and 0.27% on PyPSA.
- **Decision:** Deferred, because the headroom is too small to justify a patch.
- **Reopen if:** The LP gate passes and a fresh profile shows higher set-up costs.
- **Links:** [ledger L43](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L43), [diagnostic](https://ampcode.com/threads/T-01a26cd1-dd61-7792-91f5-ee5dc7d7a9f8)

### LP-15 · Fewer whole-LP passes in each node re-solve · Landed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (LP gap hunt)
- **Cross-examined by:** Opus 5.6 (LP session thread) measured it again on 3 seeds and built it
- **Mechanism:** A re-solve changes a few bounds, then runs about a dozen passes over the whole LP. The brief would restore the solution after strong branching instead of re-solving, keep the scaled LP between solves, keep the random vectors, and skip the repeated KKT check. Also called: L2, per-solve passes, stages B and C.
- **Evidence:** Built on `78a55e767` in four parts. All parts together save 2.40% of process CPU (1.36 to 3.40), mean over 19 long files, seeds 0-2, 8 threads; 2.04, 2.13 and 2.98 by seed. Status, bounds, nodes, LP iterations and solution match master on 57 of 57 pairs. The saving by part, from a profile at seed 0: KKT check 1.00, row-wise matrix 0.60, scaling 0.53, random vectors 0.27. Before the build, counts only, seed 0: The ceiling is 18.9% of CPU. The named items add to about 4% pooled and 6% in the mean file. The KKT check is 1.33% and zero-iteration hot solves are 1.6%. A second count, mean over the same files, gives 5.80% of CPU with warm installs and the weight carry in (3 seeds): KKT check 2.28, scaling 1.51, random vectors 1.16, row-wise matrix in hot solves 0.85. On master it is 5.07% (seed 0). These are ceilings.
- **Decision:** Reopened on 2026-12-22. On 2026-12-23 it is in the batch of same-path savings, `5576d6101` on `c64f0a3de`, which met its lines and landed that day as part of [`50d4ff859`](https://github.com/mark-lawrenson/HiGHS/commit/50d4ff85903bffda6489dcd9dfaa0e3cd9795142). There the set of nine commits takes 0.949 of the instructions of `ba6844b28` on the 19 long files, on the same paths. The batch counts 0.950178 of master's instructions on 12 files and keeps the paths of all 95 allowed files at 1 and 8 threads, both read on `43b7b8e45`; on `c64f0a3de` the paths of the 19 long files are the same too. No gate failed and no battery was "slower". On the stack with the kernel of LP-64 the batch counts only 0.995 (rule R1). It has no fresh figure of its own. Its first port could return a wrong optimum: it knew the matrix by a version, addresses and sizes, and a change of the matrix format and back reorders columns with none of these changing. It now compares the unscaled matrix with a copy at each solve, and the unit test `resolve-reordered-matrix` fails without that. The kernel of LP-64 would leave it only the solves HiGHS still does (read, not measured). Before that: Parked, not landed: the line, written before the code, was 3.0% of CPU on the point estimate. The saving is real and the search path does not change. The branches are kept in a bundle and were not pushed. `light` and `wide` did not run. Its first stage, dropping cost perturbation, was killed earlier.
- **Reopen if:** A change of the simplex LP is found that the comparison misses.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e), [LP session](https://ampcode.com/threads/T-01a29acf-c6f1-7363-89b6-2d822b76ca50), [same-path batch](https://ampcode.com/threads/T-01a29d44-bbfb-71d3-9a2a-85852586aad7)

### LP-16 · Reuse the dual workspace and pair dense row pricing · Landed

- **Theme:** LP kernel
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Reuse the dual simplex workspace between solves, streamline infeasibility and cut checks, and price dense rows in pairs, so that each iteration costs less. Also called: `335ca35` to `e6a8d86`.
- **Evidence:** Long models: time 0.9596 and 0.9699 on two seeds. 188,371 correctness cases passed with no skips.
- **Decision:** Accepted, on master. The first three changes alone did not repeat, so the gain belongs to the whole set.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L39](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L39)

### LP-17 · HiPO factorisation stack · Landed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 for the solve-kernel part (Track J, fourth wave) and the third-wave tracks; other parts not recorded
- **Cross-examined by:** Opus 5.5 workers tested pattern reuse and solve kernels alone before they were combined
- **Mechanism:** Order the matrix in stages, fuse and refine the numeric factorisation, reuse the permuted pattern, and hoist registers in the supernode solves. The interior-point path keeps the same answers in less time. Also called: HiPO stack, cand2 + fused-v4 + R + J.
- **Evidence:** Time: `hipo-corpus` 0.7955 (0.747 to 0.851), `hipo-bench` 0.8743 (0.8724 to 0.8764), `hipo-energy` 0.8529 (0.8082 to 0.9059), and `hipo-holdout`, read once, 0.7734 (0.7343 to 0.8168). Results are byte-identical to staged ordering alone on 39 LPs.
- **Decision:** Accepted. Pattern reuse and solve kernels each failed their own line and landed only inside this stack.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L45](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L45), [ledger L50](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [`9dd2cb4`](https://github.com/mark-lawrenson/HiGHS/commit/9dd2cb4), [Track R](https://ampcode.com/threads/T-01a27da0-2c77-7452-843a-2c36b1349849), [Track J](https://ampcode.com/threads/T-01a27e00-36e8-73e9-84ca-bbe0af3101a6)

### LP-18 · Small wins batches, LP items · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (HiPO, LU kernels, Simplex, LP relaxation and Propagation workers)
- **Cross-examined by:** the integrator reran identity and the gates for each batch
- **Mechanism:** Changes that keep the search path the same and cost fewer instructions. Batch 4: no zero-filling of HiPO copy buffers. Batch 5: LU and vector kernels. Batch 6: IPX triangular solve. Batch 7: the build flag `-fno-semantic-interposition`. Batch 8: simplex reuse and buffers. Batch 10: LP relaxation rows and `computeDualProof`. Batch 17: P3+, which keeps simplex solves and work vectors across solves, and one `hyperSolve` rule.
- **Evidence:** Whole-solve instructions on 12 files, each against the batch before: batch 5 0.97853, batch 6 0.98919 (about half from the cut items in it), batch 7 0.97786, batch 8 0.97913, batch 10 0.99580, batch 17 0.99151. Batch 4 cuts HiPO instructions to 0.896 on 15 Netlib LPs and leaves MIP unchanged.
- **Decision:** All landed as identity batches. These are instruction counts, not times. Batch 7 is a compiler-flag gain and is reported apart. Batch 17 also stops hawea at its time limit.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L82](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L82), [ledger L84](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L84), [ledger L94](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L94), [ledger L95](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L95), [ledger L104](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L104), [ledger L115](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L115), [ledger L155](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L155), [`2f28a4282`](https://github.com/mark-lawrenson/HiGHS/commit/2f28a4282), [LU worker](https://ampcode.com/threads/T-01a2932c-22d0-7344-8a93-ffb011220b00)

### LP-19 · Restore factor and weight status with a stored iterate · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (Track 4 worker)
- **Cross-examined by:** none recorded
- **Mechanism:** A stored simplex iterate now brings back the factor's update count, freshness and edge-weight status with the basis. Before this, a restored solve read a stale update count. Also called: getIterate fix, `8d25b88`, `6c03b4f`.
- **Evidence:** Time with 1 thread: long 0.993 (0.913 to 1.070), corpus 0.9859. With 8 threads: long 1.0035, corpus 0.9926. No battery says slower.
- **Decision:** Accepted as a correctness fix. It changes the search path and claims no speedup.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L223](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L223), [`6c03b4f`](https://github.com/mark-lawrenson/HiGHS/commit/6c03b4f), [Track 4](https://ampcode.com/threads/T-01a29037-02ba-7250-8c42-442c5990891c)

### LP-20 · Keep HiPO's BLAS calls on one thread when OpenBLAS has no locks · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (HiPO worker)
- **Cross-examined by:** the integrator reran the gates
- **Mechanism:** HiPO's parallel tree calls BLAS from several tasks. A single-threaded OpenBLAS without locks races there and corrupts the factors. HiGHS now detects that library and keeps the calls on one thread. Also called: batch 14, BLAS guard, `e74f9c6bf`.
- **Evidence:** 15 Netlib LPs, 8 threads, 3 repeats: 11 of 15 repeated the same answer without the guard, and 15 of 15 with it. MIP instructions are 1.00000 of batch 13.
- **Decision:** Accepted as a bug fix, and the toolchain now pins an OpenBLAS with locks. HiPO timings at 8 threads from before the fix are suspect. That matters when reading older root-LP results.
- **Reopen if:** Not needed; landed. The guard covers only Linux with GCC or Clang.
- **Links:** [ledger L103](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L103), [ledger L134](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L134), [`abda32f4e`](https://github.com/mark-lawrenson/HiGHS/commit/abda32f4e), [bug note](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/UPSTREAM-HIPO-BUGS.md)

### LP-21 · HiPO and LP correctness fixes · Landed

- **Theme:** LP kernel
- **Proposed by:** not recorded for each fix; the later stall fixes came from the Opus 5.5 HiPO worker
- **Cross-examined by:** the harness replays each stored failure on several BLAS builds. For the four HiPO repairs [another thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b) (Opus 5.6) ran the gates, and the coordinator (Opus 5.6) counted again that none of the 308,269 undecided answers of `readray.py` was "unbounded" before
- **Mechanism:** Fixes for wrong answers, errors and stalls: a Farkas certificate for infeasibility claims and repair of blown-up directions (`ada5b4b` to `18689e8`); the stagnation test (`9487c0d`); the augmented-system restart and IPX gap stall (`8ae02cd`); a check of the point against the original rows after postsolve (`cecf8de`); a recomputed A·x at limits (`9cf75be`); the batch 18 stall fixes (`cc9d0efb8`); and a stall of the gap in IPX that counts as no progress, no longer as a sign of an unbounded LP (`b483842cd`), which takes back a side effect of `8ae02cd`. A stop for IPX (`22defecd7`): it ends with "no progress" after 50 iterations in a row in which neither residual (above its tolerance), nor the complementarity gap, nor the objective gap fell to 0.9 of its best value. Before, a step of medium length set the count of bad iterations back to zero, also if it changed nothing, so IPX could go on until the time limit. Four repairs to HiPO, one commit each. `2e2ca480d`: after a direction that fails, HiPO starts the iteration again from the predictor, where it solved the same broken right-hand side on another linear solver. `6a2db1b17`: a pivot that is nan stops HiPO at its best iterate, where it ended with an error. `05b240bba`: a scaling of a bound that overflows counts as a stall, where HiPO could go on until the time limit. `442ef5fb7`: on an LP that it finds dual infeasible, HiPO reports the activities of its point, where rounding far along the ray kept HiGHS from saying "unbounded". Three more came with landing 3 (PRE-11). *Ratio tests:* if a distance to a bound or a dual value is above about 1e9, adding the tolerance doesn't change it, so the row or the candidate that limits the step could fail its own limit by a rounding error. Primal simplex then said "Unbounded" (`1ceb1b18f`: max x + y, 3x + 2y <= 1e12), and dual simplex gave up with a solve error (`cc1a1702f`: min 1584893192 x, 2.7 x >= 9.2). Both now keep that row or candidate. *Stored iterates:* strong branching could restore the simplex iterate of another LP and write past its vectors, which aborted a MIP of 18 rows at 81 of 300 seeds (`63d55c7cc`). *Memory:* after memory ran out in a solve, the next one could crash, use a dead pointer or return a doubtful result as "Optimal" or "Infeasible" (`5338cbc22`, `11c969f9d`, `b2424f5e1`, `808df68c6`). 1.16.1 has the faults of `63d55c7cc`, `11c969f9d` and both ratio tests.
- **Evidence:** Each named failure (21ecb0e3, 40582713, 2584a628, f855d57b, 8d8959ca, a25efb91, 537d5d5c, 7a697918, bc6728fd, bdf89afb, 5f10a593) replays clean. Speed comparisons showed no difference. Batch 18 costs 1.000012023880 of the instructions, pooled. For `b483842cd`: `fe69eb10`, an LP of 30 columns with the optimum -4 that the fork called unbounded, is right. The battery `ipx` finds nothing at two seeds that upstream or `50d4ff859` doesn't earn on the same text, and `hipo` has 0 failures of 127,073 cases. For the four HiPO repairs: `c3efe8f1`, which ended "Unknown", `673d929e`, which ended with an error, and `175fe88e`, on which the first two repairs alone ran into the time limit, all end Optimal. The 15 unbounded LPs whose answer changed in round 2 are called "unbounded" in 470 of 600 orders of their rows and columns, and in 79 before. **HiGHS 1.16.1 has all four faults, the third on reference BLAS** ([notes](../UPSTREAM-HIPO-BUGS.md)). The three LPs are in `bank/lp/upstream/`, so every `hipo`, `lp` and `ipx` run replays them. They met their lines in the third round of ten `hipo` seeds: round 1 failed one seed, which led to the third repair, and round 2 missed the rule on statuses, which led to the fourth. No speedup is claimed. For the stop of IPX: on `167d2f6a`, with HiPO as it was before `2e2ca480d` and on reference BLAS, IPX made 152,445 iterations in 5 seconds, and with the stop the LP ends Optimal after 55. HiGHS 1.16.1 has the fault: built against it, the unit case ends at its limit of 1,000 iterations ([notes](../UPSTREAM-HIPO-BUGS.md)). **That LP and a unit case are the only evidence that it works.** In 4,135,564 generated runs none went 50 iterations without progress, and the longest stretch was 17, so status, objective and counts are the same with and without it. For the ratio tests: 96,000 solves of LPs with a known optimum, up to 5 rows and 5 columns and numbers up to 1e15, had 1,739 false "Unbounded" answers before and none after. One long file moves, neos-3703351-marne, by 1.005 in LP iterations over seeds 1 to 5 at 8 threads. For the memory repairs, unit tests let each allocation of a solve fail in turn.
- **Decision:** Accepted. Batch 18 also closes the stall f169d3bc, which the ledger lists as an open bug in an older row. The A·x check was never timed cleanly. `b483842cd` landed with the third set of repairs (PRE-11), and the seven commits on ratio tests, stored iterates and memory with landing 3, [`045bc0f87`](https://github.com/mark-lawrenson/HiGHS/commit/045bc0f878f9c97d174cd7dccd5932b757325d2a). The four HiPO repairs landed as `442ef5fb7` on 2026-12-24. Known effect of `6a2db1b17`: a pivot that is nan at HiPO's starting point ends as an error also when the time limit has passed, where it ended as a time limit. The coordinator accepted that. The stop of IPX landed as `22defecd7` and closes the skip `167d2f6a`.
- **Reopen if:** Not needed; landed. If timing shows that the A·x check is slow, limit it to top-level solves.
- **Links:** [ledger L23](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L23), [ledger L46](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L46), [ledger L59](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L59), [ledger L61](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L61), [ledger L68](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L68), [ledger L135](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L135), [ledger L219](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L219), [ledger L324](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L324), [ledger L336](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L336), [ledger L337](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L337), [ledger L338](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L338), [ledger L339](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L339), [ledger L340](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L340), [ledger L341](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L341), [ledger L342](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L342), [ledger L343](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L343), [ledger L344](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L344), [ledger L345](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L345), [`cc9d0efb8`](https://github.com/mark-lawrenson/HiGHS/commit/cc9d0efb8), [`cecf8de`](https://github.com/mark-lawrenson/HiGHS/commit/cecf8de), [`b483842cd`](https://github.com/mark-lawrenson/HiGHS/commit/b483842cd9602fda1ce99aba60f9fca38168ad32), [IPX stall and the four HiPO repairs](https://ampcode.com/threads/T-01a2a085-bf9c-76ca-aeff-e38ce5664ab7), [`442ef5fb7`](https://github.com/mark-lawrenson/HiGHS/commit/442ef5fb794cd13fc77baac288e7b7e230d10540), [ratio tests](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), [stored iterates](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a), [memory](https://ampcode.com/threads/T-01a2a0a0-4b2d-720d-871c-a71036dc6872), [`22defecd7`](https://github.com/mark-lawrenson/HiGHS/commit/22defecd783f07ea570adadae97161980613dfdb)

### LP-22 · Walk back to a stored basis by forced pivots · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (LP gap hunt)
- **Cross-examined by:** Opus 5.6 re-priced the model from pivot-distance counts and a shadow build
- **Mechanism:** A stored node basis differs from the live one by a median of about 15 variables. Entering those by forced pivots, with no pricing, could avoid a new factorisation. Also called: L3, basis walk-back at node restore.
- **Evidence:** The proposal modelled a saving of 4.0 to 5.8% of CPU, mostly from keeping the weights. Without the weights, the ceiling is 1.14% of CPU on average (qiu 2.75%). Always walking back loses 4.80% if a forced pivot costs a full iteration and 1.84% at half. Choosing perfectly gains 0.16% or 0.25%.
- **Decision:** Under its 3% line, so the worker stopped it. This rejects the walk-back, not the stored weights, which the weight carry covers.
- **Reopen if:** Factorisation at restores takes well over 3% of CPU on some model class, or the weight carry fails and exact stored weights need this route.
- **Links:** [verdict](https://ampcode.com/threads/T-01a29a62-0954-7071-aff2-5776c2356082), [proposal](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e)

### LP-23 · Lazy steepest-edge weights, with a cut-row weight carry · Killed

- **Theme:** LP kernel
- **Proposed by:** Neon (Brief D); an Opus 5.5 Track 4 worker for the earlier lazy form
- **Cross-examined by:** Opus 5.5 built both parts and a placebo
- **Mechanism:** Start re-solves without exact weights and compute one only when pricing needs it. A second part keeps weights when cut rows change. Also called: Brief D, lazy DSE, standalone cut-row carry, `436a9533e`.
- **Evidence:** Brief D, 19 long files, seeds 0-2, 8 threads. Lazy weights cut backward solves by 79%, but LP iterations rise to 1.431 and wall to 1.062. Both parts together: 1.356 and 1.028. The cut-row carry alone: iterations 1.050, time 0.970 of its placebo. The earlier lazy form, 23 long models, 3 seeds, 1 thread: time 1.107 (1.040 to 1.178).
- **Decision:** Lazy weights are rejected twice, since missing weights cost more pivots than they save. The standalone cut-row carry is rejected as too small, and it also failed its line on path change.
- **Reopen if:** A batched recompute at refactorisation is untested. A cheap starting estimate was tried and failed (LP-59).
- **Links:** [ledger L177](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L177), [screen](https://ampcode.com/threads/T-01a2979f-0aca-768f-9983-b8efd1e9df6d), [Neon brief](https://ampcode.com/threads/T-01a296ee-d251-718f-9d70-547374f0e78c), [briefs D to F](https://ampcode.com/artifacts/dec-23-mip-briefs-d-f-966a722c-de2d-446c-996f-0e914231561a?version=1)

### LP-24 · Approximate steepest-edge update without the extra forward solve · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (LP gap hunt)
- **Cross-examined by:** none recorded
- **Mechanism:** Each pivot does an extra forward solve (FTRAN-DSE) to update the weights exactly. This skips it and updates approximately. Also called: approximate DSE without FTRAN-DSE, `MT_ASE`.
- **Evidence:** FTRAN-DSE is 8.3% of CPU in the mean long file and 34.5% on neos-885086. Without it, LP iterations per node rose 1.5 times on noswot and 6.2 times on neos-885086, which took 274 s against 110 s.
- **Decision:** Stopped after two files. The extra pivots cost far more than the solve.
- **Reopen if:** An approximation with a proven error bound holds the iteration count on neos-885086.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e)

### LP-25 · No cost perturbation on warm node solves · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M31) and later Fable 5.2 (LP gap hunt)
- **Cross-examined by:** the later live trial agreed with the earlier exposure count
- **Mechanism:** HiGHS perturbs costs to avoid stalling, then removes the perturbation and recomputes duals. Short warm solves may not need it. Also called: M31, L2 stage A, NOPERTURB.
- **Evidence:** Gap hunt, 21 pairs on long files, 8 threads: LP iterations 1.005, nodes 1.076, wall time 1.016. M31, 14 models at 1 thread: the exposed CPU is 0.39964% on average, against a 10% threshold, and no family reaches 5%.
- **Decision:** Killed. There is almost nothing to save, and the live trial showed no gain.
- **Reopen if:** A model class spends over 5% of CPU on perturbation, the second dual computation and clean-up.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-54ef-73a4-bdb3-3b616421980e), [M31](https://ampcode.com/threads/T-01a278e3-57d5-7687-987f-1fde422085e0)

### LP-26 · Devex pricing for node re-solves · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M24); Opus 5.5 (Track 4) built it
- **Cross-examined by:** the two threads measured it separately
- **Mechanism:** Devex weights are cheaper than steepest-edge weights, so short node solves might not need the exact ones. Also called: M24, plain Devex at nodes, `2106abbc2`.
- **Evidence:** 23 long models, 3 seeds, 1 thread, 69 pairs: time 1.000 (0.951 to 1.050), nodes 0.979, LP iterations 1.011. The earlier M24 count, 14 models at 1 thread, put the free-deletion ceiling at 4.908% of CPU, under its 5% threshold.
- **Decision:** Misses the 5% bar. This rejects plain Devex with no switch back. Path changes dominate the pairs, from 0.38 to 1.88.
- **Reopen if:** Someone tests the variant that switches back to steepest edge on long solves, which is unexplored.
- **Links:** [ledger L176](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L176), [Track 4](https://ampcode.com/threads/T-01a29037-02ba-7250-8c42-442c5990891c), [M24](https://ampcode.com/threads/T-01a27839-9d28-7505-a52f-747eed183834)

### LP-27 · Rule for switching between steepest edge and Devex on stuck roots · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (Simplex worker)
- **Cross-examined by:** none recorded
- **Mechanism:** HiGHS switches to Devex when weight error grows. A better rule, or a weight recompute in place of the switch, might shorten stuck energy roots.
- **Evidence:** The default switch always fires on weight error. The recompute rule makes ethos-12seg, one of its own design roots, 18% worse, and one recompute moves it from 90k to 157k iterations.
- **Decision:** Rejected. The design roots want three different policies, so a threshold would be fitted to each model.
- **Reopen if:** A signal read early in the solve predicts the right policy on roots it was not designed on.
- **Links:** [ledger L106](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L106), [Simplex worker](https://ampcode.com/threads/T-01a2932c-31dc-73c0-a2c2-eaea0eca3057)

### LP-28 · Restrict the steepest-edge forward solve to the rows it needs · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (third wave)
- **Cross-examined by:** Opus 5.5 counted the work on energy LPs
- **Mechanism:** The weight update reads only some rows, so a forward solve limited to the closure of those rows could skip work and stay bit-identical. Also called: Track D, sparse FTRAN-DSE closure.
- **Evidence:** 8 energy LPs: the restricted solve still does 64.4% of the L and U column work on average, against a 60% line, and five of eight are above it. The values matched bit for bit over 165,686 calls.
- **Decision:** Killed before a build. The closure covers few rows but reaches the dense columns that hold most of the work. If pivot steps and closure cost also count, the average is 43%, but one file is at 107%.
- **Reopen if:** A new registered metric that counts pivot steps, with a timing probe, shows the saving.
- **Links:** [ledger L50](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [worker](https://ampcode.com/threads/T-01a27d7f-442d-72d8-8d41-34cfa27b390c), [third wave](https://ampcode.com/threads/T-01a27d4c-f70b-7237-bf73-0e7bbf9a423d)

### LP-29 · Parallel triangular solves and parallel factorisation · Killed

- **Theme:** LP kernel
- **Proposed by:** the HiGHS Research Space
- **Cross-examined by:** Opus 5.5 (LU kernels worker) built and timed it
- **Mechanism:** Split the upper-triangular forward solve (ftranU) and the refactorisation (INVERT) across threads with bit-identical results. Forms tried: a level-scheduled gather, a chunked unit-row pass and a split spike scatter.
- **Evidence:** 98.7% of U's pivots are empty unit rows, so memory latency limits the solve. The gather takes 26.5 to 31.4 s against 16.0 s. The splits read between −2.6% and +2.3% on real roots, inside run-to-run spread. INVERT is 2.6 to 5% of root wall.
- **Decision:** Rejected, both parts. There is too little arithmetic to share out.
- **Reopen if:** Models appear whose U factor is mostly dense, or INVERT takes a much larger share of wall.
- **Links:** [ledger L105](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L105), [LU worker](https://ampcode.com/threads/T-01a2932c-22d0-7344-8a93-ffb011220b00)

### LP-30 · Split simplex row loops across the thread pool · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (combinations and repairs oracle, brief 9: helper kernels); the coordinator after an LU profile
- **Cross-examined by:** Opus 5.5 (Simplex worker) built and timed stage 1
- **Mechanism:** On LPs with at least 40k rows of work, split row choice (CHUZR) and the primal update into 16 parts. Also called: row kernels, `da3b9e6e9`, StayWarm.
- **Evidence:** 8 threads, 30,000 iterations, two rounds: ethos-8-168ts is 8.8% slower cold and 9.1% warm (same build against itself 3.5%); de-trex_vopt is 5.7% and 10.0% slower. The primal update halves, but CHUZR doubles from waiting.
- **Decision:** Rejected. Kernel calls last 15 to 90 microseconds, less than a thread wake-up (18 to 250) can pay for. Stage 2, column choice and dual update, was not built.
- **Reopen if:** Calls grow well beyond wake-up cost on much larger LPs. Coarser work, such as the weight recompute, is a separate entry.
- **Links:** [ledger L120](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L120), [Simplex worker](https://ampcode.com/threads/T-01a2932c-31dc-73c0-a2c2-eaea0eca3057), [briefs](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### LP-31 · Vector and batched kernels for the upper-triangular forward solve · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (four routes to 2x) for middle density; Sol 6.2 for grouped loads
- **Cross-examined by:** Opus 5.5 finished the middle-density path that a Sol 6.2 thread had started
- **Mechanism:** Keep the pivots the same but run ftranU faster, by grouping index loads and batching unit rows, or with a special path for middle-density inputs. Also called: FTRAN-U screen, ftranU v2.
- **Evidence:** Grouped loads on 12 freshly drawn models, 1 thread: time 1.0085 (0.998 to 1.019), same build against itself 0.998. Middle-density path: 0.989 on LPs (control 0.998) and 0.999 on 14 MIP models.
- **Decision:** Both rejected. That part of ftranU takes at most 4.7% of MIP time, so no kernel there can win much. A later profile puts all of ftranU, with its sparse path, at 18.3% of LP solve time on 18 long files, about 11% of whole-run CPU by conversion. The two shares are not comparable, and it came with no new mechanism, so this stays closed.
- **Reopen if:** A new mechanism for the plain loop is proposed. A larger share of time alone is not enough.
- **Links:** [grouped loads](https://ampcode.com/threads/T-01a290a5-c4fe-711a-b951-d500f83de1e8), [ledger L237](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L237), [middle density](https://ampcode.com/threads/T-01a27b6c-8dfa-74a6-84b9-3870638e784b)

### LP-32 · Predict solve density to choose sparse or dense kernels · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (LU kernels worker)
- **Cross-examined by:** a placebo build explained the apparent gain
- **Mechanism:** Learn from recent solves whether the next FTRAN or BTRAN will be sparse, and pick the hyper-sparse or plain solve from that. Also called: sw-fill, LU density predictor, `9d4d126f`.
- **Evidence:** The share of time in `solveHyper` rose from 10.50% to 13.11%. Offline rules lost up to 7.3% on some files, against a ceiling of 0.5 to 7% of cycles.
- **Decision:** Killed on its second line. The `hyperSolve` refactor written for it kept the same path and landed in batch 17.
- **Reopen if:** A predictor beats the current rule offline on every file, with its own cost charged.
- **Links:** [ledger L136](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L136), [LU worker](https://ampcode.com/threads/T-01a2932c-22d0-7344-8a93-ffb011220b00)

### LP-33 · Share factor reads between forward solves of one pivot · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M14)
- **Cross-examined by:** independent CPU sampling in the same thread
- **Mechanism:** One dual pivot does several forward solves on the same factor. Reading the factor once for two right-hand sides saves memory traffic. Also called: M14, paired FTRAN.
- **Evidence:** 14 models, 1 thread: 95.50% of pivots do several forward solves and 41.71% of U reads repeat, but the estimated saving is 1.06% of CPU, or 0.71% by sampling. Outputs were byte-identical.
- **Decision:** Stopped as too small. A related attempt, a fused FTRAN in batch 5, cost 0.689% more instructions. Priced again on 18 long files with the weight carry: 3.18% of LP solve time, or 2.0% of whole-run CPU against a line of 3%. That stop rests on a charge for the joint pass whose size was set after registration; with no charge the figure is 8.21%, or 5.1%.
- **Reopen if:** Triangular solves take a much larger share, as on large root LPs.
- **Links:** [ledger L84](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L84), [M14](https://ampcode.com/threads/T-01a277bb-cbed-718b-ae4e-ba795d95f50f)

### LP-34 · Avoid zero-step pivots by positive-edge pricing · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M18)
- **Cross-examined by:** none recorded
- **Mechanism:** Degenerate pivots change the basis without moving the objective. Positive-edge pricing prefers rows that avoid them. Also called: M18.
- **Evidence:** 14 models, 1 thread, 7,631,476 dual pivots: runs of consecutive zero-step pivots take 0.114% of CPU, against a 5% threshold. One model holds 98% of that. All exact-zero pivots together take 0.400%.
- **Decision:** Stopped before any replay, since even free removal saves almost nothing.
- **Reopen if:** A model class shows zero-step runs above 5% of CPU.
- **Links:** [M18](https://ampcode.com/threads/T-01a277de-31fd-7403-b5ef-3379866b71dd)

### LP-35 · Prefer sparse entering columns in the ratio test · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M28)
- **Cross-examined by:** none recorded
- **Mechanism:** When several columns can enter with nearly the same quality, take the one with fewest nonzeros to keep later solves cheap. Also called: M28.
- **Evidence:** 14 models, 1 thread, 5,447,879 pivots: the selector would switch 1.095% of them. Net exposed CPU is 2.618% on average against a 10% threshold, and 0.705% without the strongest family.
- **Decision:** Stopped at the count. One model supplied nearly all the switches.
- **Reopen if:** Several model families, not one, show large exposure.
- **Links:** [M28](https://ampcode.com/threads/T-01a278a0-6e05-7507-92aa-bc7e9ec8245a)

### LP-36 · Skip dual recomputation when nothing changed · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (second wave)
- **Cross-examined by:** Opus 5.5 counted what could be removed
- **Mechanism:** After a rebuild, HiGHS recomputes dual values that are often unchanged. Skipping them, or skipping refactorisations that prove nothing new, keeps the path. Also called: Track B.
- **Evidence:** The removable share is at most 2% for the first part. The second could skip 1.10% of solve time on the development kit and 1.15% on long files.
- **Decision:** Closed without code, under its 3% bar. HiGHS already skips the refactorisation when a residual check confirms optimality.
- **Reopen if:** Set-up work around node solves is cut elsewhere and this share grows above 3%.
- **Links:** [ledger L48](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L48), [Track B](https://ampcode.com/threads/T-01a27c21-6f8e-774f-a32a-50405dc767b1)

### LP-37 · Keep the factor when a node basis is recovered · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M11)
- **Cross-examined by:** Opus 5.6 later measured factorisation at restores as 1.14% of CPU, in line with this
- **Mechanism:** Retain LU factors so that recovering a basis needs no refactorisation. Also called: M11, basis retention.
- **Evidence:** 14 models, 1 thread, 1,276 CPU seconds: refactorisations after basis recovery take 1.29% of CPU, all factorisations 4.08%, and repeated starting bases 0.27%.
- **Decision:** Closed for lack of headroom. HiGHS already keeps factors across bound changes and strong branching.
- **Reopen if:** Models with expensive factorisation dominate the target set. A stack that also keeps weights is a separate, parked entry.
- **Links:** [M11](https://ampcode.com/threads/T-01a27795-8fbf-7217-8195-5aefd159e2e6), [later figure](https://ampcode.com/threads/T-01a29a62-0954-7071-aff2-5776c2356082)

### LP-38 · Start the sibling node from the outgoing basis · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 worker thread (M27)
- **Cross-examined by:** a related search variant, the second child from the first child's final basis, was also rejected (Tree size)
- **Mechanism:** When the search moves to a sibling, keep the basis it just left and skip restoring the parent's basis. Also called: M27, outgoing basis for sibling.
- **Evidence:** The free-deletion ceiling was 17.77% of CPU over 14 models, with 12 of 13 families above 5%. In the replay on aflow40b, 1,222 siblings needed 229,225 pivots from the outgoing basis against 108,912 from the parent's.
- **Decision:** Rejected at the replay. The restore is worth its cost, because the parent's basis is much closer.
- **Reopen if:** A cheap test can tell in advance which siblings are nearer to the outgoing basis.
- **Links:** [M27](https://ampcode.com/threads/T-01a27886-357c-7403-96b4-45b697864e1d)

### LP-39 · Reuse the LP result when recursion only tightens bounds · Killed

- **Theme:** LP kernel
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Node evaluation can call the LP again after fixing nonbasic columns at their current values. The old result still holds, so the call might be skipped. Also called: recursive LP reuse, bound-only LP reuse.
- **Evidence:** 44 rewritten small models and 29 long models capped at 20 s: 33,204 such calls take 0.26% of solve time. Even there, basis status changed 14 times and duals five times.
- **Decision:** Stopped permanently. It is tiny, and zero iterations do not guarantee an unchanged solver state.
- **Reopen if:** Recursive calls grow to several percent of time.
- **Links:** [probe](https://ampcode.com/threads/T-01a26cbf-44f3-7515-9ee3-c94a7a9ddeeb)

### LP-40 · Skip node LPs that need no pivots · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Some node solves end without a pivot. Detecting them first would avoid their set-up. Also called: zero-pivot solves.
- **Evidence:** 18 long files, 1 thread, seed 0: these solves take 1.8% of CPU on average and 3.2% on the worst file.
- **Decision:** Too small. The same census found no way to skip or shorten node LPs that reaches a 1.15x speedup.
- **Reopen if:** Set-up per solve becomes much more expensive, or a class appears where most solves are empty.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### LP-41 · Map a refused saved basis by row identity · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** Sol 6.1 ran the count
- **Mechanism:** When a saved node basis no longer matches the LP's rows, HiGHS refuses it. Mapping it by stable row identity would rescue it. Also called: Brief 8, bases keyed by row identity.
- **Evidence:** 19 models at 1 thread plus four at 8 threads. Only 301 of 63,296 and 52 of 11,910 restores mismatch. The mapping is clean in 94.02% and 100% of cases, but LP iterations are 0.953492 and 0.993109 of today's, against a 0.8 line. Affected work is 1.4850% and 1.2999%, against 3%.
- **Decision:** Rejected on both saving and opportunity. After a refusal the live basis stays in place, so the start is not cold as assumed.
- **Reopen if:** A change to cut handling makes row mismatches common. The row-identity map lives on in warm node installs.
- **Links:** [ledger L31](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L31), [count](https://ampcode.com/threads/T-01a294cc-4356-7654-825c-753b46f61ac2), [briefs](https://ampcode.com/artifacts/combination-and-repair-ideas-0e79b4ce-527c-484c-a3f0-edba17d5828c)

### LP-42 · Drop fixed columns from pricing, with two path-neutral companions · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (third wave)
- **Cross-examined by:** a worker tested each part; the Fable 5.2 oracle later measured that fixed columns are 25.5% of sampled row-pricing work, but pricing is only about 3% of CPU, so the ceiling is under 1%
- **Mechanism:** F removes fixed nonbasic columns from the priced row. Z skips LP calls that cannot move the vertex. G is a third path-neutral piece. Also called: F+Z+G, `zgl.patch`.
- **Evidence:** F changes the row density that drives bound checks and the switch to Devex, so the path moves: cod105 went from 1,313 to 1,293 nodes. Z+G keeps the path on 14 models and reads time 0.989 (0.978 to 0.9999, 15 pairs) on one long round. With separation kernels added, the stack is about 0.982.
- **Decision:** F was dropped for changing the path, not for being slow. Z+G was too small to clear the speed rule and is kept as a component.
- **Reopen if:** F is tried as a path-changing item under the placebo rule, which did not exist then, with the density measure kept as it was.
- **Links:** [ledger L50](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [worker](https://ampcode.com/threads/T-01a27d8e-eb6b-7217-ba20-dcd442254d56), [oracle](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba)

### LP-43 · Scan columns in the dual proof · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (LP relaxation worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Build `computeDualProof` by scanning columns instead of rows. Also called: dps v2.
- **Evidence:** It adds 5.0M instructions on aflow30a (the function's own count rises 2.0%) and 6.4M on pypsa-2-84h. The function is 0.43% of aflow30a.
- **Decision:** Rejected: slower, and under the 0.5% materiality bar.
- **Reopen if:** Dual proofs become a much larger share of a solve.
- **Links:** [ledger L121](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L121), [LP relaxation worker](https://ampcode.com/threads/T-01a29362-7f9c-72cf-a5ca-2102f6e23259)

### LP-44 · Second KKT pass visits only infeasible variables · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (Track 4 worker)
- **Cross-examined by:** none recorded
- **Mechanism:** The optimality check walks all variables twice. The second walk needs only those found infeasible. Also called: Track 4 piece 2, `4fafa5f66`.
- **Evidence:** Time: `lp-bench` 0.997, `lp-corpus` 1.005, `lp-energy` 0.982, `hipo-bench` 0.999, `hipo-energy` 0.979, all with no difference shown. No answer failed.
- **Decision:** Correct but buys no LP time, so it was left out to keep the code simpler.
- **Reopen if:** The check matters inside MIP. The gap hunt put it at 1.33% of CPU there, and its brief removes the check rather than speeding it up.
- **Links:** [ledger L178](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L178), [Track 4](https://ampcode.com/threads/T-01a29037-02ba-7250-8c42-442c5990891c)

### LP-45 · Parallel dual simplex panels for the root LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (big swings oracle)
- **Cross-examined by:** Opus 5.5 replayed the root LPs and charged the schedule; two more seeds confirmed the stop
- **Mechanism:** Eight workers solve and price several leaving rows against one frozen factor, then apply up to 8 dependent pivots in order with corrections. Also called: quarter-root, root LP panel engine, gap list #10, dependent dual panels, panels beyond PAMI.
- **Evidence:** 14 LP-heavy roots, 8 workers, time over today's: even a perfect ceiling reads 0.315 and the realistic schedule 0.379, against a target of 0.25. The per-LP schedule speedup is about 3.2 to 4.5 times (higher is better), against a bar of 5. HiGHS's own PAMI reads a median 0.99x.
- **Decision:** Rejected with no engine built. Work outside the LP alone passes a quarter of the time on 4 roots. The replay is optimistic, with no failed panels.
- **Reopen if:** The target drops to about 3 times on PyPSA roots, or someone tests a 16-worker panel or shared solves for several right-hand sides, both unexplored.
- **Links:** [ledger L179](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L179), [ledger L180](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L180), [panel thread](https://ampcode.com/threads/T-01a29105-3782-743c-8132-b5b48a22e7ce), [Astra oracle](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159), [brief](https://ampcode.com/artifacts/root-lp-panel-engine-0e1229ff-765a-4db7-a593-924e10eaccb4?version=1)

### LP-46 · Jump an LP to a basis seen before and repair it · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (big novel MIP ideas)
- **Cross-examined by:** Sol 6.1 traced the LP calls
- **Mechanism:** If the same net basis change recurs, jump straight to the earlier end basis, fix it with low-rank updates and validate it. Also called: guarded LP repair jumps, long shot.
- **Evidence:** 36 draws at 1 thread. Giving every hit its whole LP time for free projects a 1.01687x speedup (higher is better), and no pool reaches 1.023x, against a 1.5x line. Large LPs hold 1,583 CPU seconds, but hits cover 9.06 s of them.
- **Decision:** Rejected for bases observed in HiGHS's own path. No jump was built.
- **Reopen if:** Alternate optimal bases, partial patterns or lifts between LP sizes show many more hits. Those are untested.
- **Links:** [ledger L189](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L189), [ideas](https://ampcode.com/artifacts/big-novel-mip-ideas-6374b864-47e2-4cfb-8283-da5f6c0b77f1), [probe](https://ampcode.com/threads/T-01a2923b-4265-7428-84e9-f30ac7b6c399)

### LP-47 · Dense LP engine for models with few rows · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (literature gap pick 1)
- **Cross-examined by:** Opus 5.5 measured exposure and the split of node time
- **Mechanism:** For models with at most about 200 rows after presolve, a small dense tableau could solve node LPs faster than sparse factors. Also called: few-row engine, gap pick #1.
- **Evidence:** 7 of 29 long files are that small, but only 4 of 21 draws have tiny node LPs. On mas76 the LP is 35 to 36% of node time, so a free LP gives at most 1.55x and one five times faster gives 1.4x (higher is better), under the 2x bar.
- **Decision:** Rejected with no kernel built. Separation costs as much as the LP on those models.
- **Reopen if:** Separation and propagation on few-row models get much cheaper, or the bar is lowered for that class.
- **Links:** [ledger L199](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L199), [probe](https://ampcode.com/threads/T-01a29218-7fb4-7100-b311-0dc4396530e3), [literature oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64)

### LP-48 · Decompose energy root LPs into blocks with a master · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (oracle idea list)
- **Cross-examined by:** Opus 5.5 finished the evidence
- **Mechanism:** Energy models repeat similar time blocks. Solve blocks in parallel and join them through a master LP with Farkas and optimality cuts. Also called: block master, Benders-style root decomposition.
- **Evidence:** 18 profiles, three seeds. No master converged, so each figure is an upper bound on speedup (higher is better): PyPSA 0.4397 to 1.0562x against dual simplex, and Irish rebalanced 1.07 to 1.22x against IPX. ETHOS84 read 5.54 to 6.79x, but with 261 to 388 cuts dropped. The serial share was 71.36 to 90.41%.
- **Decision:** Rejects this prototype on PyPSA DE and the Irish rebalances. The original Irish partitions and all ETHOS84 trials are incomplete, not rejected.
- **Reopen if:** Blocks named by time period replace the graph partition, and a master converges on one real root.
- **Links:** [ledger L202](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L202), [probe](https://ampcode.com/threads/T-01a291cd-ca0d-7647-8e30-93a13030ebac)

### LP-49 · First-order LP methods on stuck roots · Killed

- **Theme:** LP kernel
- **Proposed by:** the HiGHS Research Space
- **Cross-examined by:** Opus 5.5 ran it; the coordinator set the comparison against the hand-off to HiPO
- **Mechanism:** Run a first-order method, cuPDLP-C or HiPDLP, and reach a basis by IPX crossover and simplex clean-up, or use its point to warm-start simplex. Also called: PDLP root.
- **Evidence:** 10 slow energy roots, each capped at the best existing time (25 to 157 s): no route reached an optimal basis on any root, also at 1.5 times the cap. The closest had gap and primal residual of 4e-5 to 1.4e-4, 400 to 1,400 times the tolerance.
- **Decision:** Rejected on CPU.
- **Reopen if:** A GPU becomes part of the target, since GPU PDLP was not explored, or crossover accepts far rougher points.
- **Links:** [ledger L127](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L127), [worker](https://ampcode.com/threads/T-01a29328-315d-724c-98a8-1bb6492ffc58)

### LP-50 · IPX instead of HiPO as the default root hand-off · Killed

- **Theme:** LP kernel
- **Proposed by:** the P17 verdict suggested the probe; model not recorded
- **Cross-examined by:** the rerun on a thread-safe OpenBLAS overturned the first reading
- **Mechanism:** Send stuck roots to IPX with crossover, not to HiPO. Also called: IPX probe arm of C1.
- **Evidence:** 12 stuck roots, 8 threads. IPX takes 1.389 times as long as the HiPO route. On the old racing BLAS library, IPX had looked 1.090 faster. IPX still wins on ethos-12seg, 34.5 s against 52.5 s.
- **Decision:** Rejected as the default. IPX remains the fallback in builds without HiPO.
- **Reopen if:** HiPO's convergence on the target roots gets worse.
- **Links:** [ledger L92](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L92), [ledger L103](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L103), [ledger L130](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L130), [worker](https://ampcode.com/threads/T-01a29377-f3c9-7130-af31-45b646a12323)

### LP-51 · Pick the root LP solver per model · Killed

- **Theme:** LP kernel
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Choose for each model between the simplex-to-HiPO hand-off and IPX alone. Also called: per-model root-LP choice.
- **Evidence:** 19 long and 26 energy files, 8 cores: a perfect choice saves 19.7 s of 870.3 s of root wall, 2.27%, against a 3% line. Only ethos-12seg wins clearly (53.2 s to 34.4 s).
- **Decision:** Killed by the count, with no build. A failed HiPO KKT check marks exactly the two ethos roots, but only about 5 s in.
- **Reopen if:** More roots appear where HiPO fails to converge. Fixing HiPO there is the better first step.
- **Links:** [ledger L147](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L147), [worker](https://ampcode.com/threads/T-01a29377-f3c9-7130-af31-45b646a12323)

### LP-52 · Race simplex, IPX and HiPO on the root LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 for the HiPO race; proposer of P17 not recorded
- **Cross-examined by:** two separate threads measured hindsight ceilings
- **Mechanism:** Run several root LP solvers and keep the first to finish, by work or by threads. Also called: P17, root LP work race, HiPO8 race.
- **Evidence:** On 37 files, the best of three solvers adds 1.031 over the fixed-budget hand-off (energy 1.042, long 1.006), and only 1 file reads under 0.8. HiPO with 8 threads and perfect hindsight saves 0.224 s in total over 33 completed first LPs. Its 37 files were 26 from mip-energy and 11 long ones, none of them among the 15 files on which the first root LP holds 90% of the path, and the first LP itself is shown to hold the path on five of those: air03, manna81, neos-1223462, neos-885086 and uccase8. That is too few for its "Reopen if", so it stays Killed (the coordinator, 2026-12-24).
- **Decision:** Rejected by both counts. The hand-off's fixed budget already takes nearly all of the gain.
- **Reopen if:** The target set gains many models whose root LP dominates and whose best solver is hard to predict.
- **Links:** [ledger L92](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L92), [ledger L206](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L206), [Astra oracle](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### LP-53 · Force HiPO's augmented system on trex roots · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (HiPO worker)
- **Cross-examined by:** Sol 6.1 ran the screen
- **Mechanism:** On five energy roots the normal equations cost more operations, so force the augmented system or lower the threshold that selects it. Also called: H2.
- **Evidence:** Forced over default root time: 0.74348, 1.20403, 10.47314, 1.17057 and 9.85120, geomean 2.55137. The line needed three roots to gain 20%, and one did.
- **Decision:** Rejected, so no threshold was built. The two large losses are diagnosed: IPX makes no progress, the basis is lost, and simplex cleans up in over 200,000 iterations.
- **Reopen if:** The basis survives the IPX hand-over on the two DFP roots.
- **Links:** [ledger L32](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L32), [screen](https://ampcode.com/threads/T-01a294cc-0c17-76d7-b16e-63cf50b93ffb)

### LP-54 · Stop HiPO early when it is heading for IPX · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.5 (HiPO worker)
- **Cross-examined by:** Sol 6.1 ran it twice, in both orders
- **Mechanism:** On the ethos roots, HiPO stalls and hands over to IPX. Stopping it sooner saves the wasted iterations. Also called: E1 (HiPO), `a78310277`. The ledger's row on E1 root-bound closure is a different E1.
- **Evidence:** HiPO's iterations fall from 28 to 6 or 7. Time saved is 10.9% on ethos-12seg and 6.7% on ethos-8, against a 15% line. The IPX path and crossover counts do not change.
- **Decision:** Rejected on its line. All 18 runs were optimal with matching objectives.
- **Reopen if:** IPX's own 65 iterations after the stop get shorter, or the line is set for a stack with other HiPO changes.
- **Links:** [screen](https://ampcode.com/threads/T-01a294cc-0c17-76d7-b16e-63cf50b93ffb)

### LP-55 · Shorten the root's wait on the analytic centre · Killed

- **Theme:** LP kernel
- **Proposed by:** the Profiler thread's P21 item; model not recorded
- **Cross-examined by:** Opus 5.5 (HiPO worker) measured it
- **Mechanism:** At 8 threads, the root can wait for the IPX analytic centre. Exit earlier, loosen IPX's optimality tolerance, or fuse its residual updates. Also called: P21, P21a.
- **Evidence:** The root waits on 2 of 10 heavy energy files, 15 to 16 s each, and an early exit saves under 1 s. The loose tolerance lost centring on 5 of 17 centres. The fused update used 1.0035 to 1.0045 of the instructions.
- **Decision:** All three rejected.
- **Reopen if:** The centre can be skipped or replaced with no loss to the root heuristics and fixing that use it.
- **Links:** [ledger L88](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L88), [HiPO worker](https://ampcode.com/threads/T-01a2932d-1624-770f-81a1-02d14785a9c8)

### LP-56 · Hand HiPO's point to crossover sooner · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (third wave)
- **Cross-examined by:** Opus 5.5 built three variants
- **Mechanism:** After HiPO finishes, IPX refines the point before crossover. Skip that, or stop HiPO at its first optimal point. Also called: Track H.
- **Evidence:** Seven PyPSA LPs. Extra crossover pushes and clean-up cost 1.04 to 1.85 times the time saved, against a limit of 0.5. The removable part is 12.9% of time, not the 16.8% first profiled.
- **Decision:** Rejected. A rougher point moves the cost into crossover.
- **Reopen if:** Crossover becomes much cheaper on imprecise points.
- **Links:** [ledger L50](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [worker](https://ampcode.com/threads/T-01a27d7f-3ab4-77e9-b715-722d6aaf642d), [third wave](https://ampcode.com/threads/T-01a27d4c-f70b-7237-bf73-0e7bbf9a423d)

### LP-57 · Cache the symbolic reach in IPX crossover solves · Killed

- **Theme:** LP kernel
- **Proposed by:** Astra 6.3 (four routes to 2x)
- **Cross-examined by:** the implementing thread measured reuse before building
- **Mechanism:** Sparse solves in IPX's crossover first find which entries they reach. Cache that when the factor and input pattern repeat. Also called: ipx-reach.
- **Evidence:** 8 development LPs: exact repeats cover 0.8% of the symbolic work on ethos, about 0.06% of solve time. Ignoring the factor version raises it to about 0.14%.
- **Decision:** Closed as negligible.
- **Reopen if:** Not on current evidence. A cheaper transposed L solve is a separate idea, still in the backlog and untested.
- **Links:** [probe](https://ampcode.com/threads/T-01a27c07-1e1d-7330-ae16-776a570f229e)

### LP-58 · Safe dual bounds when an LP is infeasible after unscaling · Killed

- **Theme:** LP kernel
- **Proposed by:** Neon (gap hunt against COPT and Gurobi)
- **Cross-examined by:** Opus 5.6 read the callers and counted how often it happens
- **Mechanism:** An LP can be optimal when scaled and dual infeasible after unscaling, and HiGHS then skips the bound update and reduced-cost fixing. Compute a valid bound from the exact residuals and the node's bounds instead. Also called: N6 Part B, Neumaier-Shcherbina bound, `mip_lp_dual_recovery`.
- **Evidence:** 61 solves of the 19 long files at 8 threads: seeds 0-2, plus 4 control runs. None of the node, strong-branching or sub-MIP LPs ended in such a status, so no bound was lost.
- **Decision:** Killed at the count. The line was 3 of 19 files with more than 1% of node LPs affected.
- **Reopen if:** Energy or badly scaled models show the status. They were not counted, and neither were the LPs of the root cut loop.
- **Links:** [count](https://ampcode.com/threads/T-01a29a62-6367-7525-a303-0d083b472d37), [proposal](https://ampcode.com/threads/T-01a2987f-fd4c-739a-90ea-619fc8dccb09)

### LP-59 · Cheap random estimate of fresh steepest-edge weights · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (tree and LP oracle)
- **Cross-examined by:** Astra 6.3 audited the logs; it agrees with stopping, on narrower evidence
- **Mechanism:** Computing exact weights from scratch needs one backward solve per row. Estimate them from a few forward solves of random ±1 vectors, then update them exactly. Also called: sketch weights, random-sketch DSE.
- **Evidence:** 18 long files, 1 thread, seed 0, 40 s. Exact weights with added noise equal to k samples, LP iterations per solve over master without neos-885086, mc7 and qiu: 1.349 at k=4 (uccase8 3.43), 1.191 at k=16, 1.161 at k=64. At k=64 g200x740 reads 1.39. The neos-885086 figures are struck: its noisy runs never left the root. The noise was independent for each weight, unlike a real sketch's error, so this does not rule out every unbiased estimate. The real estimator on ran13x13 cost 0.20 of the exact weight time at k=16, but simplex CPU rose.
- **Decision:** Killed as built. With the error of 64 samples g200x740 breaks the 1.30 line that LP-23 set for every file, and the real estimator still paid for much of the exact work.
- **Reopen if:** An estimate is much more accurate than 64 samples at a small part of the exact cost.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba), [audit](https://ampcode.com/threads/T-01a29ae6-73f6-70b6-9b05-76fe3aa5f3c1)

### LP-60 · Choose steepest edge or Devex per model for node LPs · Parked

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (tree and LP oracle)
- **Cross-examined by:** the LP kernel thread (Opus 5.6) tests it on identical recorded LPs
- **Mechanism:** Devex iterations are cheaper but there are more of them. Pick one pricing for a model from its first few hundred warm solves, and never switch inside a solve. Also called: U2, per-model Devex.
- **Evidence:** 18 long files, 1 thread, seed 0, 40 s, Devex on every warm start over master: iterations per solve 1.615, simplex CPU per iteration 0.652, CPU per solve 1.054. Devex was cheaper on 9 of 18, from 0.70 (mc7) to 2.31 (uccase8). The best choice per file in hindsight is 0.956 of whole-run CPU. The arms followed different paths.
- **Decision:** Parked. With the weight carry (LP-05) and warm installs in place, the held-out choice saves 1.05% of LP solve time (0.30 to 1.98), or 0.66% of whole-run CPU against a line of 3%. On master without them it saves 11.88% (6.69 to 17.72), or 7.44%. These come from replaying recorded LPs of 18 long files, one seed, one thread, choosing on half of each stream's solves and scoring on the other half. The effect on the tree is not measured.
- **Reopen if:** The weight carry (LP-05) is closed. Then test it on master in full solves. LP-26 rejected Devex on every model.
- **Links:** [proposal](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba), [LP kernel thread](https://ampcode.com/threads/T-01a29ae6-6590-7230-a0a1-78ce6ef2ba0e)

### LP-61 · Hyper-sparse solves for the basis-inverse rows that cuts use · Killed

- **Theme:** LP kernel
- **Proposed by:** Fable 5.2 (tree and LP oracle)
- **Cross-examined by:** the Opus 5.6 oracle found that no MIP code reaches the constant; the coordinator (Opus 5.6) confirmed it in the source
- **Mechanism:** `basisSolveInterface` always passes an expected density of 1, so `btranL` and `btranU` run the plain loop over all rows even for a unit vector. Pass the density seen in recent solves instead. Also called: U1, `getBasisInverseRowSparse`, `expected_density`.
- **Evidence:** The rows that cuts use take 2.3% of CPU on 18 long files at 1 thread, but they don't pass through `basisSolveInterface`. Both MIP callers, `HighsTableauSeparator.cpp:144` and `HighsLpRelaxation.cpp:307`, call `getBasisInverseRowSparse`, which passes the measured `row_ep_density`.
- **Decision:** Killed by reading the source: the cut code already does what this proposes.
- **Reopen if:** MIP code starts to call `basisSolveInterface`.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba), [Opus 5.6 round two](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### LP-62 · HiPO stops without an answer on a five-column LP · Unexplored

- **Theme:** LP kernel
- **Proposed by:** the Track 5 thread (Opus 5.6), from a gate failure
- **Cross-examined by:** the coordinator read the instance and the verdict, but did not replay it
- **Mechanism:** A bug to fix, not a speedup. With presolve and crossover off, HiPO reports "No progress" and returns Unknown on an LP of 5 columns and 25 rows. Also called: HiPO stall, `incomplete-no-answer-c81d6dc1`.
- **Evidence:** 1 of 328,258 cases of the `hipo` battery, seed 2026122231. Master `cc9d0efb8` stops the same way in 3 of 3 replays. Upstream 1.16.1 returns an error on it. All figures are the worker's. `41e2d67f`, drawn at the same battery seed on the forcing-row branch, looked alike and is not: it is a wrong presolve result (PRE-11).
- **Decision:** Open, and nobody owns it. It gives no answer, not a wrong one, and needs settings the MIP does not use by default. No skip was added, because only a person adds one.
- **Reopen if:** Already open. Start by finding the iteration at which the dual residual stops falling, and check that the root hand-off (LP-01) goes back to simplex after such a stop.
- **Links:** [found by](https://ampcode.com/threads/T-01a29a62-3559-77e7-bdac-980a8e3e7abe)

### LP-63 · Refactorise more or less often · Killed

- **Theme:** LP kernel
- **Proposed by:** the LP kernel thread (Opus 5.6)
- **Cross-examined by:** the coordinator rescored it from the raw records
- **Mechanism:** Change how many updates the dual simplex makes before it factorises the basis again, by an update limit of 25, 50 or 100 or by scaling the clock that triggers it by 0.5 to 2.
- **Evidence:** Replay of recorded node LPs, setting chosen on one stream and scored on others, 17 long files: time 0.997 (0.989 to 1.004) with the weight carry and 0.991 (0.976 to 1.003) on master. Standalone, the setting chosen on 14 smaller LPs takes 1.063 (0.884 to 1.306) of the time on six energy LPs. **Asked again on 2026-12-24 for the node LP kernel,** whose updates have another form. Recorded node LPs of 17 long files, replayed from the same start on `5c549f9d2`, c2, 1 thread, 6 rounds, kernel time over today's 48 updates between INVERTs: 1.026 (1.011 to 1.042) at 32, 1.017 (0.993 to 1.051) at 40, 1.010 (0.993 to 1.031) at 64 and 1.023 (0.993 to 1.053) at 80. The same setting twice reads 0.999. uccase8 alone wants more, 0.883 at 80. A fresh factor before a node's first strong-branching trial, if its snapshot has 12 updates or more, reads 0.974 (0.953 to 0.989) with 0.999 of the pivots. That is about 1% of the 8-thread wall and changes the path, so it could only be a part of PAR-72's fixed start.
- **Decision:** Killed. The lines were 4.8% of LP solve time on node LPs and 10% on standalone LPs. One energy LP gained, at 0.744, and that is one model.
- **Reopen if:** The update form or the factor's fill changes enough to move the balance between updates and factorisations.
- **Links:** [LP kernel thread](https://ampcode.com/threads/T-01a29ae6-6590-7230-a0a1-78ce6ef2ba0e), [replay of 2026-12-24](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), PAR-72

### LP-64 · A dual simplex kernel written for node LPs · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (COPT-gap oracle)
- **Cross-examined by:** a second Opus 5.6 thread found that the first patch did not certify its answers, added the certificate and timed it on real threads; the coordinator (Opus 5.6) rescored that timing from the raw logs
- **Mechanism:** Solve the short warm-started LPs of the tree with a small dual simplex of its own instead of the general HiGHS simplex, and hand anything it cannot certify back to HiGHS. Also called: node-LP kernel, `NK`.
- **Evidence:** Certified build, 19 long files, seeds 3-5, 8 real threads: wall 0.765 (0.613 to 0.955), LP iterations 0.850 (0.618 to 1.169), all answers equal, A/A 1.005. neos-885086 reads 0.155; without it, a reading nobody registered, wall is 0.836 (0.736 to 0.949). The worst file is neos-1430701, 1.437. Wall per LP iteration is 0.901 (0.783 to 1.036), a smaller gain than the 0.75 estimated from the earlier simulated runs (their 0.72 is serial seconds per LP iteration, another measure; both are the oracle's figures), and the cause is not known. A root LP that passes the kernel's limit of 2,000 iterations goes to HiGHS and can end at another optimal basis: at seed 0 with 8 simulated workers that moves neos-3703351-marne from 141,740 to 615,564 LP iterations and mine-166-5 from 46,855 to 40,737, one seed each. The certificate takes 3.9% of kernel time, and 0.08% of kernel solves went back to HiGHS (1 thread, seed 0, up to 120 s). light and wide had 0 failures, worker's figures. Fresh seeds 6-11, read alone, the same frozen build, 247 runs, rescored by the coordinator: wall 0.762 (0.669 to 0.869), LP iterations 0.911 (0.800 to 1.037), nodes 1.010 (0.834 to 1.222), worker's figure for wall per LP iteration 0.837 (0.758 to 0.925). The gain that shows is in time per iteration. aflow40b is the worst file at 1.176. A/A 1.0005. The certificate is repaired since (`dc18eaf06`), and the repair changes the path on 5 of the 19 files. The repaired build on fresh seeds 46-51, 285 runs, rescored by the coordinator: wall 0.729 (0.640 to 0.830), LP iterations 0.876 (0.761 to 1.008), nodes 1.010 (0.751 to 1.357), all answers equal, A/A 1.0012; without neos-885086 wall is 0.754 (0.673 to 0.845). Its nine gate batteries have 0 failures. Applying the updates to four rows at a time keeps the path and takes wall to 0.9653 (0.9484 to 0.9825) of the kernel before it, 19 long files, seeds 0 to 2, 8 threads. Its short gates have 0 failures, and it joins the stack at the next rebase. The kernel's updated values left integer columns of incumbents slightly off an integer (up to 6e-12 on the two files traced), which big-M rows of small models showed as misses up to 3.6e-7. `b4466d08b` rounds them. It changes the path slightly on 4 of 19 long files at seed 0, and no file needs more LP iterations by the flag rule over seeds 1 to 5. Eleven more same-path commits (`0ee83a4ca`) take wall to 0.902 (0.882 to 0.922) of the kernel before them, 19 long files, seeds 5 to 8, 8 threads, A/A 1.0007. **New models:** on 30,913 generated models, 1 thread, 2 s, there is none where only the kernel loses 0.01 or more of the optimum (`75825384f` against the same build without it, block 63, 2026-12-26). One answer counts against it by the line written beforehand, and the coordinator excused it, because 1.16.1 gives the same one. It misses an answer that the other arm has on 6 models with presolve and 13 without, against 7 and 24 the other way round. The ledger row has the rest.
- **Decision:** On `master` since 2026-12-24 and off by default ([`34f328930`](https://github.com/mark-lawrenson/HiGHS/commit/34f3289308ac89964aff404f5e5a3a260ce95638)), because it gives wrong answers on generated models (MEAS-01). It is being repaired, and a rule for turning it on is being written. *Before that:* the fresh test passes its line, wall at most 0.90 with the upper end below 1.00, which was set before the runs and is looser than the first line, missed by 0.005 on seeds 3-5. It passes the first line too, but that miss stands and nothing is pooled. The certificate had a hole: it did not charge the rounding error of the reduced costs, so on columns with very large bounds it could accept a false infeasibility or a bound above the optimum. That is repaired, and since the path changes, the repaired build was timed on its own on seeds 46-51 against the same line. It passed, and its gates are clean, so it enters the stack, and the weight carry (LP-05) leaves it. The stack was timed with it (MEAS-01). On 2026-12-26 its head `75825384f` held the line on wrong answers for new models.
- **Reopen if:** Already open. It touches the same solves as LP-02 and LP-05, so their gains may overlap. Models where many solutions tie, or where an integral LP solution violates big-M rows, still end sooner without the kernel. The bound repair `89452e8e5` ([thread](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758)) is for the first kind: on the small models whose path it changes, n46 with it takes 0.926 of the LP iterations with presolve (1,072 models) and 0.910 without (2,247), and no answer is wrong only with it. `2d39e8b6a` repairs the second kind and waits until the freeze is over.
- **Links:** [build](https://ampcode.com/threads/T-01a29ce6-05ff-76a0-a980-4423434b60d5), [oracle](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603) , [timing of the repair](https://ampcode.com/threads/T-01a29df8-e481-747b-830c-84b1fd0bbe27)

### LP-65 · Simplex ends Unknown when cleaning up after unscaling · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (presolve correctness thread), from false "Infeasible" answers on generated MIPs
- **Cross-examined by:** the thread of the third repair set reviewed the repair and gated it with the other commits of that set
- **Mechanism:** Dual simplex solves the scaled LP to optimality. After unscaling a few rows are violated, so it goes on with the unscaled LP. That second solve stops as "possibly dual unbounded" with one row or bound still violated by 8 to 23 times the feasibility tolerance, and the LP ends Unknown. If it is the LP that repairs a MIP point, the repair counts as failed and a feasible MIP can end as Infeasible. `simplex_scale_strategy` set on the MIP is not passed on to the repair LP. Also called: the dual simplex stop, unscaled cleanup, 6-224.
- **Evidence:** The repair ([thread](https://ampcode.com/threads/T-01a2a085-c940-77e7-8a82-450a195845cc), worker's figures on `ecb61fd1e`): of 74 generated MIPs that an earlier build got wrong, 65 were right before it and 69 after. Four models reduced from them, with 5 or 6 rows, are wrong without the repair and right with it. Of 1,192 feasible models with chosen margins, solved with presolve off, 502 end "Infeasible" before it and 469 after; with default presolve none does below row terms of 1e9, where 1.16.1 has the first at 1e4. On 140,000 generated models with small coefficients it changes no answer. Before the repair: four of 331 generated MIPs with a known exact optimum, on `ecfe347fc`. The violation left is 7.9e-6 on one row (6-224), 1.58e-5 on one row (6-226 and 6-227) and 2.32e-5 on one bound (15-10). It happens with and without LP presolve. With scaling off in the repair LP all four are right. Saved to a file and solved from scratch, the repair LPs of the three 6-22x models end Optimal, so the start basis plays a part. How often it happens on MIPLIB files was not counted. Traced on 2026-12-22 for two models, one of which is feasible only as stored in doubles, not as written. The node LP is Optimal, but its point fails in the original model. The LP that repairs it (`HighsMipSolverData::feasibleInOriginalSpace`) has its infeasibility claim refused by LP-66 and ends Unknown, so the MIP discards the point and prunes the node. Before LP-66 the repair LP said "Infeasible", with the same end. Of 2,100 small generated MIPs, 244 are feasible as written. With presolve off, upstream 1.16.1 calls all 244 "Infeasible" and the fork (`3333acd9c`, and `978cb7371` before it) 165. In all 165 the repair LP ends Unknown, the point is discarded and the node with every integer fixed is pruned. The other 79 end "Optimal" at -1, a point that relies on the tolerances, since the exact optimum is far higher. With default presolve both call all 244 "Infeasible", and on the fork presolve itself says so: a separate fault. Which presolve rule does it is not known. The 244 need row terms of 6.5e11 to 3.3e18 at any feasible point, where doubles lose more than the tolerance. In a sweep of 1,192 feasible models with chosen margins nearly all are right with terms up to 1e5 and none from 1e13 on; with default presolve 160 of them end in "Solve error", on upstream and the fork. The fault also hits models that doubles handle well. Smallest for the repair LP: x = 1000 t, x - 999.9999999 t >= 5e-5, 0 <= t <= 1000, one binary z, min t - z; optimum 499 at (500000, 500, 1); there the repair LP ends in a solve error. Smallest for presolve: the same with 999.999999 and t <= 100; optimum 49 at (50000, 50, 1). The coordinator got the same answers on both small models, on `8d8370bf5` and `3333acd9c`.
- **Decision:** Landed for the LP that repairs a MIP point, in the third set of repairs, as [`4f37dacf4`](https://github.com/mark-lawrenson/HiGHS/commit/4f37dacf4865bd38e84a57c848265f114fee0f66). If that LP ends unknown or in an error with presolve and without, it is solved once more without scaling. No speedup is claimed. Any other LP can still end Unknown for the same reason. LP-58 is close: it looked at LPs that are dual infeasible after unscaling and found none on the 19 long files. This is the primal side.
- **Reopen if:** A node LP or an LP of a user ends Unknown with one row violated after unscaling. One cause is traced on two generated LPs: the ratio test refuses a pivot that is small against the largest entry of its row, also if that entry belongs to a fixed column, which can't enter the basis. A trial that leaves fixed columns out of that comparison waits for the next set.
- **Links:** logs `nine/log-6-224.txt`, `log-6-226.txt`, `log-6-227.txt` and `log-15-10.txt` in the backup folder of [this thread](https://ampcode.com/threads/T-01a29a62-5469-7208-8691-1db7c13fddee)

### LP-66 · Refuse an LP infeasibility proof that data errors could undo · Landed

- **Theme:** LP kernel
- **Proposed by:** the coordinator, from a wrong optimum on neos-3761878-oglio with a feasible start, traced by [this thread](https://ampcode.com/threads/T-01a29d49-2ee3-766a-9cc8-8aa3b3dfea8f)
- **Cross-examined by:** the node-LP kernel thread (T-01a29d75) gave counterexamples that made the test stricter; the coordinator read the code
- **Mechanism:** Simplex proves an LP infeasible by a combination of rows whose gap must exceed the tolerance. The gap can come from rounding, or from multipliers so large that a change of 1e-17 in the data removes it. The test now forms the reduced costs from exact products, charges the rounding of terms and multipliers, and asks for a gap that survives moving each side and bound by 1e-3 of the tolerance. Primal phase 1 claimed infeasibility with no proof and takes the same test. After a refusal the LP is solved once from scratch with the other simplex algorithm. All callers share this path, strong branching and sub-MIPs included. Also called: oglio repair, LP verdict, `proofOfPrimalInfeasibility`, `solveAfterRefusedInfeasibility`.
- **Evidence:** Oglio with a feasible start is right at seeds 0 to 9 at one thread, where `512de4012` was wrong at 1 and 2. The 19 long files and the 50 corpus files keep their paths, with no verdict newly refused. No timing battery says "slower"; the long ones rest on 6 and 8 pairs.
- **Decision:** Two commits, `bd482a1ba` and `3333acd9c` on `8d8370bf5`. An LP that stays Unknown keeps its node open, with the bound of the first basis where that is dual feasible. The conflict-analysis proof (`storeDualInfProof`) doesn't use the new test. `HighsSearch::branch` still declares a node infeasible, with a warning, when all integers are fixed and every retry fails; the warning appeared 0 times in the counts and the oglio runs. `bd482a1ba` brought in a fault of its own, cured by `fb6cefc41` ([thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c)). Phase 1 of primal simplex perturbs its costs by up to 5e-7, so a dual value that should be zero can be 3e-8. If its column has no bound, the proof fails, and an infeasible LP ended "Unknown". If the perturbed costs give no proof, the costs 1 and -1 are tried now. On 300,000 random small LPs, solved by simplex without presolve, `b483842cd` left 12 infeasible ones "Unknown" that 1.16.1 answers, and none is left with the same change.
- **Reopen if:** A false "Infeasible" is found whose proof passes the test, or a model spends noticeable time in second solves.
- **Links:** [thread](https://ampcode.com/threads/T-01a29da6-1a6b-718e-a32c-a8ea04262e02), ledger row of 2026-12-22

### LP-67 · Keep the basis when HiPO stalls next to an optimum · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (HiPO thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the present patch and found no fault, rescored the 66 path comparisons from the raw rows, read the raw logs of the landing gates and repeated the range-diff of the landing head; nobody has checked the older gates
- **Mechanism:** HiPO can reach an optimal point and then fail to bring it within the crossover tolerance. It repeats one iterate, IPX stops with no progress, crossover never runs and simplex starts from nothing. HiPO now stops after 3 iterations that don't improve an optimal point, or 3 long steps that change nothing. IPX refines that point until its first bad iteration, not its fifth, and crosses over, also from a no-progress point within 10,000 times its tolerances. LP-56 skipped refinement that worked; this acts where it has failed.
- **Evidence:** `10baf80d5` and `0046316d1` on `8738cc070`, the IPX repair of LP-21. *Gates, 0 failures each:* `hipo` 7103 and 7104 (134,336 cases), `lp` 7302 (79,164), `gate` 7401 (79,023, on a bank without the eight entries that failed LP-68's `gate`), `corpus` 7501 (52), and the split `ipx` line on 8503 and 8504. fe69eb10 is right. *Wrong answers and crashes on 8503 and 8504,* asked again over 339,387 cases: no wrong answer, and upstream shares all 24 solve errors. *Paths,* HiPO at 2 threads: 60 of 66 LPs keep theirs (`lp` 12 of 15, `lp-extra` 16 of 17, `lp-energy` 23 of 24, MIP roots 9 of 10), and every LP is solved. *Time,* one quiet run a side on the orb at 2 threads, so only an indication: pypsa-de-elec-uc-2-12h 33.6 to 19.2 s, pypsa-de-elec-uc-2-8h 62.9 to 38.3 s and trex_vopt-uc-10-168h 15.1 to 10.2 s, with simplex iterations from 46,616, 66,378 and 18,271 to 704, 212 and 82. **The limit of one bad iteration was chosen on the first two and trex_copt-dfp-50-168h, before seeds 8503 and 8504 were read.** The first version (`feca7fa0a`, `744e8dd08`) crossed over at once and lost on trex_copt-dfp-50-168h, with 14,837 crossover iterations where the base needs 9,732; now that LP keeps the path of the base. The one MIP root that moves, trex_vopt-uc-50, goes from 83 HiPO, 0 IPX and 11,216 crossover iterations to 71, 6 and 6,271 on b1, and doesn't move on the orb. *Timed* (8 threads on c1, HiPO with crossover, five rounds, 4,080 solves, all optimal, read by a second script of another thread. The control, one build twice, reads 0.997 (0.986 to 1.009). The 8 processors, 0, 2, ..., 14, are 8 cores, checked after the timing: a program takes 1.47 to 1.49 times as long beside one on the other processor of a pair 2k and 2k+1, and on processor 0 at most 1.01 times beside one on any of 2 to 15): `ef98c5d4e` over `3c96f2abd`, trex_vopt-uc-10-168h 0.688 of the time (0.686 to 0.691), uc-2-12h 0.580 (0.574 to 0.586) and uc-2-8h 0.614 (0.611 to 0.617). None of the 41 LPs of `lp-energy` and `lp-extra` is flagged, and 39 keep their counts. As MIPs the three LPs it was developed on solve their root by simplex, so it doesn't count toward the 2x milestone. *Landing gates,* with LP-68, `d73d66d87` on `424fe7dce`: ten gates without a failure, and `ipx` at two seeds with none that the base doesn't share. On the first head, `e51afdf2c`, the 19 long files keep their paths at 1 and 8 threads. That head missed `lp` on `c1924aea`, a fault of presolve that upstream shares (ledger rows of 2026-12-24).
- **Decision:** The timing lines are met: each of the three LPs at most 0.75 with its interval below 0.85, and none of the 41 others above 1.05 with its interval above 1. They were set on 2026-12-24 before anything was timed. The build that was timed is `e9f9a51f0` and `ef98c5d4e` on `50d4ff859`. The gates have passed for LP-67 with LP-68, plain IPX included. No battery of `speedup` or `speedup t8` is "slower". Landed on `master` with LP-68 on 2026-12-24 as `3b47cb343` to [`78dc9adab`](https://github.com/mark-lawrenson/HiGHS/commit/78dc9adab9a615b252dbfc9121edd71b5baa3d38), the first two of them LP-67.
- **Reopen if:** Not needed; landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-bf9c-76ca-aeff-e38ce5664ab7), LP-01, LP-21, LP-53, LP-56

### LP-68 · Correct HiPO's directions, then a second-order corrector · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (HiPO thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the four repairs and found no fault, rescored 0.931 and the c1 timing from the raw rows, and recounted the 20 orders and the builds that leave one repair out; read the raw logs of the landing gates; nobody has checked 0.967, the older gates or the corrector
- **Mechanism:** Four faults in the augmented system, in upstream too: static regularisation swapped between primal and dual pivots, the sign of the wrong column after a pivot swap, a 1x1 pivot regularised twice with one recorded, and a wrong sign in the refinement residual. Each is one commit with a unit test that fails before it. The corrector was a second step: Mehrotra's second-order term, with GMRES and a switch to the augmented system where a direction breaks.
- **Evidence:** *Gates:* `fe7bb7986` passed `hipo` 7111 and 7112, `lp` 7311, the split `ipx` line on 7211 and 7212 and `corpus` 7511 with no failure. `gate` 7411 failed there on 8 stored entries that its old base fails too, and is clean on the rebased `d84375fc5` (67,375 cases). *Iterations,* line at most 1.02 over 23 LPs of `lp-energy` and 10 MIP roots: 0.931 counting HiPO's, **0.967 with IPX's**, because an early stop of HiPO reads as a saving in the first. No LP loses its answer. *Timed* (8 threads on c1, HiPO with crossover, five rounds, 4,080 solves, all optimal, read by a second script of another thread. The control, one build twice, reads 0.997 (0.986 to 1.009). The 8 processors, 0, 2, ..., 14, are 8 cores, checked after the timing: a program takes 1.47 to 1.49 times as long beside one on the other processor of a pair 2k and 2k+1, and on processor 0 at most 1.01 times beside one on any of 2 to 15): over LP-67 `lp-energy` 0.972 (0.887 to 1.065), `lp-extra` 0.991 (0.976 to 1.006), both 0.980 (0.930 to 1.032). At that spread only a slowdown of about 21% on `lp-energy` would have been seen. **pypsa-power+ely-co2-1-1h takes 2.234 times as long (2.220 to 2.248) in the file's own order.** HiPO stops at iteration 30, after five short steps in a row, though its gap is still falling, and IPX needs 33 more; with LP-67 HiPO ends alone after 90. The fourth repair moves the path, the other three don't matter there, and the order decides: over 20 random orders of rows and columns HiPO stops early in 17 with LP-67 and in 7 with LP-68 (p = 0.006). The rule that stops it is upstream's, see LP-91. pypsa-de-sec-10-168h needs 570 simplex iterations after crossover where LP-67 needs none; over 8 orders 6 need more than 400 with either build. OEMOF-v4 loses its crossover to 22,891 simplex iterations; the two ethos roots lose 16,583 and 55,568. *The corrector, a prototype:* time 0.70 on five MIP roots it was developed on, but 1.37 over 15 LPs of `lp-energy`. **A fault that they brought, now repaired:** `37ca3642`, an LP of 6 columns and 15 rows that misses feasibility by 3.8e-6. Without presolve and crossover HiPO ended without an answer, where 1.16.1 says "infeasible". It came up once in 435,365 cases of `hipo` seed 8901. The second repair, `1d4825b6d`, brought it: with all four, 8 of 200 random orders of the rows and columns got no answer, and without that one none. HiPO proves such an LP infeasible once its multipliers have grown enough, and each step adds the square of the miss divided by the pivot of that row. In the augmented system that pivot is now the 1e-10 that was asked for, where it was 1e-12. In the normal equations it stays at 1e-12, but the kernel tested whether a pivot is too small with the same number, and that test had 1e-10 before. So nine pivots were raised to 2.6e-11 and more at iteration 44, where the build without the repair finds its proof. The commit message says that the normal equations keep the 1e-12 that they had, which is true of what is added and not of the test. The LP that HiPO asks last does find the least violation, but its multipliers don't pass the test of a proof. `9c00459b6` tests with 1e-10 again and still adds 1e-12: none of the 200 orders is without an answer, and none of 500 fresh ones, where 21 were. *Still open since the four repairs:* `cd3c9b88` in `bank/open`, an LP of 1 column and 7 rows that is infeasible by little. It got an answer in 100 of 100 orders before them and in none since, and 1.16.1 gives an infeasible point there.
- **Decision:** The four repairs landed for correctness, with no speedup claimed: gates clean, iterations within 1.02, and not "slower" than LP-67. The co2 LP doesn't hold them back, since its order is luck. `2b84b7b99` to `d84375fc5` on LP-67, and on `master` since 2026-12-24 as `9431d0bed` to [`78dc9adab`](https://github.com/mark-lawrenson/HiGHS/commit/78dc9adab9a615b252dbfc9121edd71b5baa3d38). The corrector isn't built. `37ca3642`, which they brought, is repaired by [`9c00459b6`](https://github.com/mark-lawrenson/HiGHS/commit/9c00459b676705b849f7cb7a2bf3cfe7ce6c3b5e). `cd3c9b88` is open; an idea for it is that the last LP which HiPO asks minimises the largest violation, not their sum.
- **Reopen if:** For the corrector: a test finds the LPs on which HiPO only crawls early enough, on LPs it wasn't tuned on.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-bf9c-76ca-aeff-e38ce5664ab7), LP-01, LP-67, LP-91

### LP-69 · Plain triangular solves visit only pivots with work · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (root LP thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the patch and asked for one repair, a negative zero that the AVX2 scan keeps and the scalar scan clears; the counts are the worker's
- **Mechanism:** At each factorisation, list the pivots of L, of row-wise L and of U that have entries or a pivot value other than one. A plain `ftranL`, `btranL` or `ftranU` loops over that list, and one scan by row then drops tiny values and collects the indices. The path stays the same. LP-31 grouped loads during the solve; this removes the visits before it. The caller of `btranL` that computes a steepest edge weight afresh gets a dense result sorted by row, because it reads it by row. Also called: `plain-solves`, full pivots.
- **Evidence:** `74b87793e` against its base, `78dc9adab`, over whole runs at one thread: 19 long MIPs take 0.9232 of the instructions, from 0.8712 (rmatr100-p5) to 0.9985 (ab67-40-100), and 15 LPs 0.8562, from 0.7498 (OEMOF-v3) to 0.9936 (ken-13). Status, bounds, nodes, LP iterations and solution files are equal on all 19 files at 1 thread and at 8, at zero gaps. An earlier head, `0161a0e89`, took 1.0220 on qiu: it put dense results in pivot order for a caller that reads them by row. The repair reads 0.9102 there. All this is with the node LP kernel off, as `master` has it. With the kernel on, five MIPs of the 2x stack `c61db4b3b` read 0.9997, before the repair, because the kernel leaves few plain solves. Don't multiply LP-69 into the ratio of a build with the kernel on.
- **Decision:** Landed on `master` as two commits, `1e47b8166` and [`cab5057b5`](https://github.com/mark-lawrenson/HiGHS/commit/cab5057b5f77c2bbfddd82ae53288318163a5cc4). Eleven gates passed on `74b87793e`, and the range-diffs of the three rebases are equal. No battery of `speedup` or `speedup t8` is "slower". Its time on `lp-energy`, one thread, is a separate claim, at most 0.93, and isn't timed yet: [rule](../lp69-timing/RULE.md).
- **Reopen if:** Not needed; landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), LP-31

### LP-70 · Triangular crash basis for the cold dual simplex · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (root LP thread)
- **Cross-examined by:** none
- **Mechanism:** Start the dual simplex from a triangular basis of structural columns in the equality rows instead of the slack basis.
- **Evidence:** Worker's figures, single runs on a shared orb. pypsa-eur-elec-50, seeds 0 to 2: 135, 180 and 131 s against 272, 312 and 280 s. pypsa-eur-elec-dfp-50: 203 s against 174 s. It loses time on power+ely, OEMOF-v1 and pilot, and is about even on FINE-2.
- **Decision:** Killed. HiPO with crossover needs 27 s on the best model of the crash.
- **Reopen if:** A cold LP must be solved by simplex, or the crash helps a family where the interior point fails.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), LP-10

### LP-71 · Move to a less fractional optimal vertex of the root LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (essay-leads worker), from popso's "flat root LPs", SCIP's solution polishing and cuOpt's `degenerate_pivots.cpp`
- **Cross-examined by:** the coordinator (Opus 5.6) recomputed the ratios of the prototype's two arms from the raw rows, and those of the root form with a budget
- **Mechanism:** A root LP often has many optimal vertices, and HiGHS keeps the first. Hold every column and row with a nonzero dual, price integer columns toward their nearest integer, and pivot with primal simplex. The bound and the duals stay; cuts, RENS, RINS and branching start from a point with fewer fractional columns. Not LP-34, which avoids zero-step pivots. Also called: `mip_lp_polish`, solution polishing, pump-reduce, degenerate moves, optimal face.
- **Evidence:** Prototype on `2ce5c51e0`, 8 threads, seeds 0-2, LP iterations over the base, on the 18 of 69 development files whose first LP point loses a tenth or more of its fractional columns. Root: 0.896 (0.767 to 1.047) on 16 models, 0.928 without neos-3761878-oglio; drayage-100-12 is flagged and fails again on ten fresh seeds at 1.565 (1.172 to 2.089). RENS and RINS dives: 1.040 (0.911 to 1.188). Root form with a budget, `2bdefd150` on `43b7b8e45`, polishing held to a tenth of the LP iterations spent so far, all 69 files, seeds 21 to 25: 1.006 (0.964 to 1.049) on 67 files, 1.013 without neos-3703351-marne. The 16 reached files 0.944 (0.869 to 1.026), the others 1.026 (0.977 to 1.077). No file is flagged, drayage-100-12 included (0.888). pigeon-10 stops at 600 s three times in five without polishing and never with it; neos-885086 three times on each side. 315 of 779 calls removed a tenth or more of the fractional columns. The final gaps of the base's six stopped solves (neos-885086 at seeds 21, 22 and 25, pigeon-10 at seeds 21, 24 and 25) were not logged, though the registration lists them.
- **Decision:** Killed in both forms. The line was LP iterations below 1.00 over all 69 files, also without the best one. A flagged file was to be run on seeds 26 to 35 and to close the change only if those alone flagged it again or a side didn't finish one; so was a file that polishing left unfinished more often. Neither rule was needed. Polishing does remove fractional columns, and the solves don't get shorter. The result neither shows a loss nor rules out a gain of a few percent.
- **Reopen if:** A form that leaves models alone that end at or near the root (n2seq36f went from 958 to 16,228 LP iterations on one seed) reads below 1.00 on permitted files outside these 69, with a rule set beforehand for solves that don't finish.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0a0-4b2d-720d-871c-a71036dc6872), LP-34

### LP-72 · Skip a row of the inverse if what ruled its dual out last time still does · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (kernel thread, planning subagent)
- **Cross-examined by:** the same thread fixed the end lines before any run, and a count on seeds not used before tested them
- **Mechanism:** After a node LP `computeBasicDegenerateDuals` solves for a row of the basis inverse for every basic integer column at a bound, and most rows are thrown away because one nonbasic row or column with a zero dual rules the reduced cost out. The idea remembers that row or column and leaves the solve out while it still rules the dual out with the old entry of the tableau. A wrong guess loses a reduced cost, so the path changes. Also called: shadow rows, blocker memory, idea 1 of the kernel plan.
- **Evidence:** Counts only, the worker's figures, on the solver's own path (`path-1-shadow-rows.patch` on `0cc0ee3a6`). qiu, seeds 1 to 3, 1 thread: 96,026 rows, 76,551 rejected and 19,475 accepted. The rule foresees 61.7% of the rejections (line 75%), and would lose 2,092 accepted duals, 10.7% (line 8% on a file with 1,000 or more). It saves 0.12% of that file's ticks. On the recorded node LPs of 18 files the price is 0.7 to 1.0% of pooled instructions, an estimate, against a line of 1.5%, once the rows are solved side by side. The other 18 files of the count were not run.
- **Decision:** Killed on the first file, since one failed line ends it.
- **Reopen if:** A test that proves the rejection, and does not guess it, for less than the solve costs. The rows then have to stop feeding `densB`, which picks between two paths through the factor, so that needs a line for path changes too.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-ef30-7292-92b4-55730c591d47)

### LP-73 · Skip zero values when a node LP's point is checked and priced · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (small-win batch), from a hunt through the code around the node LPs
- **Cross-examined by:** a subagent of the small-win batch (Opus 5.6) reviewed the first version and found the fault below; the coordinator (Opus 5.6) read the repair, and scored the counts of the first version again from the raw rows, with the same figures
- **Mechanism:** After each optimal node LP the search looks through the integer columns for fractional values and adds up the objective in double-double arithmetic. It adds up the objective again after each strong branching LP. Most values are zero. They are integral and add nothing, so skip them. The result is the same to the last bit. Columns without cost must not be skipped: if one has an infinite value, the objective has to become `nan`, or the search takes the point as its incumbent. Also called: zero skip, rule R8.
- **Evidence:** `b777b1d66` on CUT-65 (`46bf304e4`), 19 long files, seed 0, 1 thread, neos-885086 to 1,000 nodes: 0.99802 of the instructions (geometric mean; pooled 0.99829), and no file rises. Lowest mkc1 0.993, neos-3703351-marne 0.993 and uccase8 0.996. Status, bounds, nodes and LP iterations are the same on all 19. *The first version,* `e9d5e08e0`, skipped columns without cost too and read 0.9961 (pooled 0.9964; rule R8, on the stack with PAR-57, `7d469ab7c`). It met every line on speed and path, because no allowed file has an infinite LP value. On four of 16 made-up MIPs whose values pass 1e308 it ended "Optimal" with the objective `nan` when presolve was off, where `a4c26e36e` and 1.16.1 end at -11.
- **Decision:** Killed by its line, set before the runs: at most 0.998 of the instructions. The repaired version misses it by 0.00002. The coordinator had allowed one count of it, and a miss ends it. About half of what the first version saved came from the test that was wrong. It has left part A of the next batch (see the ledger). `b777b1d66`, not pushed. Its unit case, `mip-lp-values-overflow`, has a model that shows the fault.
- **Reopen if:** The LP's solution comes with a list of its nonzero values, so that neither loop looks at the zeros at all. An infinite value has to stay in that list, whatever its column costs.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), LP-64, CUT-64

### LP-74 · Carry the work around a node's LP over from the last node · Killed

- **Theme:** LP kernel
- **Proposed by:** the coordinator (Opus 5.6), after a profile of the wall outside the node LP by T-01a2a480-4221
- **Cross-examined by:** the worker (Opus 5.6) worked the figures out a second way; the coordinator read the rule, the reader and its tables, and did not rescore the raw rows
- **Mechanism:** Around each node LP the relaxation layer (`HighsLpRelaxation`) and the hook of the node LP kernel (`NodeLpHook`) work out reduced costs, row activities, dual proofs and degenerate duals and look for fractional columns. When the LP takes two or three iterations, most of the inputs are those of the last node. Keep the results and work out again only what has changed. LP-72 guesses that a row of the inverse stays useless; this only takes over what is proven to be the same. Also called: repeated work, tiny LPs, `RULE-tiny`, `480-50`.
- **Evidence:** A build on `5c549f9d2` that compares every input with the last one, bit by bit, 8 threads, zero gaps. If all repeated work were free, the critical path would get shorter by 1.77% of the wall (standard error 0.33) on the 19 long files, three seeds, and by 2.02% (0.80) on 33 others. neos-1112782 alone reads 26.4%, at 2.3 LP iterations a node; without it the others read 1.26%. About 60% of the elements that the matrix pass, the dual proofs and the scan for fractional columns look at are unchanged, but the two layers together are only 4.0% and 3.7% of the wall.
- **Decision:** Killed at its count, by the line set before the build existed: below 3.0% on both sets. No build.
- **Reopen if:** The target files spend much of their wall at two or three LP iterations a node, as neos-1112782 does, or the node LP itself gets so cheap that the two layers pass 10% of the wall.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a480-4221-75a4-9819-68514c05c3ca), LP-72, LP-73

### LP-75 · Take the error of a product from a fused multiply-add · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on the time outside the node LP), which wrote the change
- **Cross-examined by:** the small-win batch (Opus 5.6) checked the arithmetic, set the lines and counted; the coordinator (Opus 5.6) read the commit, found no fault and scored the logs and counter files with its own scripts: the same figures
- **Mechanism:** `HighsCDouble` keeps a number as the sum of two doubles. Activities, reduced costs, dual proofs and cuts are added up in it. The error of a product took 17 operations, and one fused multiply-add gives the same number. The class uses it only where the compiler says that the target has the instruction (`FP_FAST_FMA`), because elsewhere it is a slow library call. Also called: `fma`, patch B, rule R11.
- **Evidence:** `c252d83bc` on `5c549f9d2`, 19 long files, seed 0, 1 thread: 0.9862 of the instructions in a build for x86-64-v3 (geometric mean; pooled 0.9886), and 0.9867 (0.9889) in a `best` build. At most 0.9991, on ab67-40-100. Lowest neos-3703351-marne 0.975, noswot 0.977 and mkc1 0.978. **The portable build gains nothing:** plain x86-64 has no such instruction, so its program stays the same byte for byte. The path is the same on 19 files at 1 thread in both of the other builds, and on 17 at 8 threads for v3. Together with CUT-67 on `03addbab4` it is the same on all 69 allowed files at 1 and 8 threads. 146 million random operations of the class give the same bits.
- **Decision:** **Landed on `master` on 2026-12-25 in part A, [`2d12c4104`](https://github.com/mark-lawrenson/HiGHS/commit/2d12c41047d1346af9f5fc0498d61e9a48b662b0).** The ledger has its gates, the one that was missed, and the speed guard. It meets its lines, set before the runs, and joins the 2x stack with CUT-67: `fc81099bb` on `fdc6c6807`, the same patch, not built yet. The gates have to run on a `best` build as well, because the portable one doesn't have the change. The gain is there only on processors with a fused multiply-add, in a build that may use it. No time is claimed.
- **Reopen if:** Not applicable, it landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), [first version](https://ampcode.com/threads/T-01a2a480-4221-75a4-9819-68514c05c3ca), CUT-67, LP-73, LP-74

### LP-77 · Break ties of the ratio test by the length of the column · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the code and found no fault; it has not rescored the replays
- **Mechanism:** Several columns often tie for the smallest dual ratio, above all where many reduced costs are zero, and any of them may enter. The node LP kernel takes the one with the largest pivot. Take the one with the largest pivot for the length of its column instead, since a step that repairs the leaving row then moves the other basic variables least. Eight random projections through a fresh factor estimate all lengths at once, again every 1,000 pivots. An error in a length costs pivots and never an answer. LP-35 preferred sparse columns; LP-59 used random projections for the leaving row, where an error counts at every pivot. Also called: tie rule, Brief C, `lp/ties`, `0ebb36c9a`.
- **Evidence:** Node LPs solved again from the same basis with and without the rule, 1 thread, on `5c549f9d2`. Pivots over today's: 0.907 (0.85 to 0.97), 0.921 (0.87 to 0.97) and 0.910 (0.85 to 0.97) on 18 long files at seeds 0, 2 and 3, and 0.910 (0.87 to 0.95) and 0.939 (0.90 to 0.98) on 50 other files at seeds 1 and 3. The rule was chosen on the first of these alone. Line C1, set before the run: 0.921 (0.88 to 0.96) on the 50 other files at seed 4, 86,383 LPs, against 0.97. Nine of those 86,383 LPs end with another status than under today's choice. Of 5,695 LPs from four of the files, whose objective values were logged as well, six end as optimal one way and above the cutoff the other way, and none of them contradicts the other. By those pivots it is worth 1.5% of the 8-thread wall (c2, 8 threads on six cores), since it does most where node LPs hold least. `mip-torture screen`, 26 quick files, 268 pairs, 1 thread: LP iterations 0.926 (0.868 to 0.987), nodes 0.919 (0.796 to 1.061). One small file loses: neos-3046601-motu reads 1.39 (1.19 to 1.62) on 60 seeds of its own, because the base closes it at the root after restarts on 31 of them and the rule on none. Line C2, whole solves of the 18 long files on c2, 8 threads, seeds 8101 to 8112, 216 solves against the base runs of PAR-74: LP iterations 0.952 (0.840 to 1.078), the same with discarded ones. All answers agree and four repeats are the same. g200x740 was flagged at 1.263 (1.009 to 1.580) and again on ten fresh seeds at 1.319 (1.009 to 1.724). Over all 22 seeds, read after the fact, it takes 1.29 (1.10 to 1.51) times the LP iterations, 1.13 times the nodes and 1.14 times the iterations a node, though the same LPs solved again from the same basis take 0.98 to 1.00 of the pivots. So the loss isn't in the pivots of a given LP. The likely cause is the points and bases where the LPs end, since branching and the next LPs start from them; nobody has tested that. The kernel is no less sound with the rule: it handed 24 of 815,419 LPs back to HiGHS against 82 of 813,659, and made 2.26 fresh factors per 100 pivots both ways (108 solves).
- **Decision:** Killed as built by line C2 of `RULE-ties.md` (sha256 `ead5a8db…`), set before the runs: LP iterations below 1.00, which it met, and no file flagged twice, which it missed. No other rule for ties is tried on these seeds.
- **Reopen if:** The pivots can be saved where the end point doesn't matter, as in trials of strong branching and in LPs that end above the cutoff, or a rule for ties also ends at vertices that branch as well as today's. Either needs new seeds, for about 1% of the wall.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), [briefs](https://ampcode.com/artifacts/lp-engine-briefs-19847ad1-60cf-4daa-add0-c9fbb343da0c), LP-35, LP-59

### LP-78 · Keep the kernel's scales, weights and factor when cut rows come and go · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread, Brief A)
- **Cross-examined by:** the coordinator (Opus 5.6) read the brief and its lines before any code was written
- **Mechanism:** When a cut round adds rows or aging removes some, the node LP kernel loads the LP again, works out all scales, factorises and recomputes all weights. Keep the scales of the old rows and columns, the weights and the factor instead, and add only what is new. LP-05 and LP-23 did this for HiGHS's own simplex. Also called: rows in place, Brief A, `lp/keep-rows`.
- **Evidence:** If row changes cost nothing it would save 3.8% of the 8-thread wall (57 solves, 19 long files, seeds 0 to 2, c2 with 8 threads on six cores), and 3.1% where the basis stays. Killing test A2 on `b4a369c6c`, 1 thread, seed 6101, 12,378 LPs of 18 long files solved twice from the same basis: the first LP after a change of rows takes 1.057 (1.051 to 1.062) times today's pivots. Four files read above 1.10: neos-1430701 1.303, neos-3703351-marne 1.218, neos-885086 1.217, noswot 1.122. The old scales are enough to explain it: where the weights had to be made fresh the figure is 1.067 (2,381 LPs), and where both were kept 1.052 (9,997 LPs). LP-77 doesn't cure it. Under its rule for ties, kept scales take 1.049 (1.015 to 1.102) times the pivots of new ones in the first LP after a change of rows (17 files, seed 0), against 1.086 under today's.
- **Decision:** Killed by line A2, set before the run: at most 1.02 pooled and 1.10 for each file. No count was started. One commit of it stands on its own: `80bf07a76` loads an LP in 12 passes over the matrix instead of 17 with the same bits. It takes 0.9990 of the instructions (cachegrind, 1 thread, 18 long files, each of them below 1), keeps the path on 18 of 18 files at 1 and at 8 threads, and passes `light`, `wide` and `edge`. The coordinator has read it and taken it into the batch of same-path changes for the next 2x stack.
- **Reopen if:** Weights can be carried over to new scales, or new cut rows barely change the scales of the columns.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-05, LP-11, LP-23, LP-37

### LP-79 · Leave far slack rows asleep in a node LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** the kernel thread (Opus 5.6) had replayed a form of it on its older kernel and also read a loss
- **Mechanism:** Work on slack rows and active rows takes 8.4% of the 8-thread wall (c2, 8 threads on six cores). Give each basic slack row a bound on how far the primal point can move before the row can be violated, and don't touch it until then. Also called: sleeping rows, lazy rows, compressed active rows.
- **Evidence:** Shadow counts on `8295a31e6`, 1 thread, seed 0, 16 long files. A row that wakes needs its exact weight, which takes one BTRAN. With that charged the kernel takes 48.5% more time on average, and the best file, neos-3703351-marne, 7.6% more. Without exact weights nothing is won either: 2.5% more on average, since on half of the files the rows are read as often as before. Keeping weights only for infeasible slack rows takes 1.17 to 1.19 times the pivots.
- **Decision:** Killed in the replay. No build.
- **Reopen if:** The weight of a woken row costs much less than a BTRAN.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-23, LP-28

### LP-80 · Choose the leaving row of a node LP by its real gain · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** Steepest edge estimates which row gains most. Work out the ratio test for the best 2, 4 or 8 rows, or for all of them, and take the row with the largest gain in the objective. Or replace the length of the row by an exact measure of what it does to the reduced costs. Also called: row look-ahead, greatest improvement.
- **Evidence:** Node LPs solved again from the same basis, 1 thread, seed 0. Pivots over today's on 13 long files: 0.995 with 2 rows, 1.013 with 4, 1.053 with 8 and 1.321 with all. Four exact measures read 0.940 to 0.972 on 8 files and took about 12 times today's time, worked out anew at each pivot. There is an end to what any rule can win: an LP takes 1.406 pivots for each variable that is in its last basis and not in its first (18 files, seed 0). If each pivot brought in one that stays, 10.3% of the 8-thread wall would be saved (c2, 8 threads on six cores).
- **Decision:** Killed in the replay. The rows are already chosen as well as this allows; the choice of the entering column isn't (LP-77).
- **Reopen if:** An exact measure can be updated from pivot to pivot for less than a tenth of a pivot's work and still reads 0.94.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-24, LP-77

### LP-81 · Several pivots of a node LP share one pass through the factor · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread), after the suboptimization of parallel dual simplex codes
- **Cross-examined by:** none recorded
- **Mechanism:** Solve for the rows of the 4 best leaving candidates in one BTRAN and price them together, then pivot on them one after another as long as their merit holds. LP-33 shared the reads of one pivot's solves, LP-45 did this in parallel for the root.
- **Evidence:** Replay, 1 thread, seed 0, 13 long files. A panel of 4 that goes on while the merit is at least 0.9 of what it was takes 1.022 times the pivots and 0.67 passes a pivot. If additional right-hand sides and carrying the waiting rows cost nothing, that saves 11.1% of the kernel's time, or 15.0% with the products for the slack rows, which is 4.6% of the 8-thread wall (c2, 8 threads on six cores). Looser rules save less, because they need up to 1.55 times the pivots.
- **Decision:** Killed at its ceiling. What the ceiling leaves out costs more than a third of a pass.
- **Reopen if:** The kernel solves for several right-hand sides at nearly the price of one.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-31, LP-33, LP-45

### LP-82 · A second core works inside every node LP · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** the coordinator (Opus 5.6) had cleared it as a possible third brief; the thread dropped it at its own ceiling
- **Mechanism:** Idle cores take half of the bit-identical work of a node LP: the weight solve beside the column solve, slack rows, and INVERT started early. LP-30 and LP-29 split loops and solves over the thread pool, whose hand-overs cost too much. This one uses one spinning partner. Also called: partner core, `second.py`.
- **Evidence:** Replay of 57 solves (19 long files, seeds 0 to 2, c2 with 8 threads on six cores) with today's bits. With free hand-overs a node LP loses 22.4% of its time, and 5 of 18 files pass 25%; at 0.3 µs a hand-over it is 20.8%. On two real cores of a quiet server a round trip to a spinning partner costs 0.5 to 0.7 µs with 60 active rows, 0.4 to 3.1 µs with 250 and 6 to 23 µs with 1,000. A quarter off each LP on the critical path would be 4.5% of the wall.
- **Decision:** Dropped before a brief: under its line of a quarter off an LP at the best price, and it wants the idle cores that PAR-72 uses.
- **Reopen if:** Trials ahead on idle cores (PAR-72) fail, and a partner on the same core complex hands over in 0.3 µs at 1,000 active rows.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-06, LP-29, LP-30

### LP-83 · Scale each row over the columns that can move · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** Fixed columns can't enter the basis, so give each row the length 1 over its other columns when an LP is loaded, and leave the columns unscaled. Shorter rows then get the attention that steepest edge would give them. Also called: rL, rows over loose columns.
- **Evidence:** Replay on `5c549f9d2`, 1 thread, the best of 11 scaling rules on 18 long files: 0.938 (0.89 to 0.99) of the pivots at seed 0 and 0.944 (0.89 to 0.99) at seed 3. On 49 other files, seed 3, it reads 0.977 (0.937 to 1.020), and on neos4, 14 of 65 LPs can't start and 7 end as infeasible though they aren't. The best of 12 rules picked for each file on the first third of its LPs reads 0.912 on the other two thirds of 17 long files. The tie rule alone reads 0.923 there, and the best of today's rule, ties, this one and both, picked in the same way, 0.913.
- **Decision:** Killed: it doesn't hold on files it wasn't chosen on, and it breaks one.
- **Reopen if:** A form that keeps the column scales holds on files outside of the long set.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-77

### LP-84 · Let columns that can't enter a node LP sleep · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** PRICE, the ratio test and the update of the dual values go over all columns that aren't fixed, and take 5.2% of the 8-thread wall (all shares of the wall here: c2, 8 threads on six cores). A column with a large reduced cost for its length can't enter in this LP, so leave it out as fixed columns are left out, and work out its dual value again at the end, which the check of the result does anyway. Unlike a row, a column that wakes needs no weight (LP-79). Also called: sleeping columns, `colsleep`.
- **Evidence:** Shadow counts on `5c549f9d2`, 1 thread, seed 0, 32,912 LPs of 18 long files. A proof by the norms of the leaving row and of the column spares 4.7% of the priced entries. With hindsight, the columns that lay further off than any candidate of the LP hold 53% of them, which is 2.2% of the wall, but only 21% on mod011 and 39% on n7-3, where PRICE costs most. With the distance learned from the last 4 LPs a candidate sleeps in 18% of the LPs, and the others save 0.8% of the wall. With the last 16 it is 5.5% and 0.5%. The way back after a wrong guess and the moves in the lists aren't charged.
- **Decision:** Killed at its ceiling. No build.
- **Reopen if:** Something known before the LP says which columns will be candidates, and leaves out half of the priced entries with a miss in fewer than 1 of 100 LPs.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-04, LP-42, LP-79

### LP-85 · Stop a node LP before its optimum and let the next LP go on from there · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** The last pivots of a dual simplex solve add little to the bound. Stop a node LP when most of its gain is there, branch, and leave the rest of the work to the LPs that start from it. The dual value at the stop is a valid bound. TREE-49 stops strong-branching trials early, whose bases nobody goes on from. Also called: unfinished node LPs, lazy node LPs.
- **Evidence:** Replay on `5c549f9d2`, 1 thread, seed 0, 16 long files, 9,656 LPs that start from 5,809 sampled nodes. Each was solved from the node's optimum, as today, and from where the node would have stopped, to the same share of its own gain. The gain was known in advance, which no rule can do. Stopping at 95% of the gain takes 0.954 (0.891 to 1.021) of the pivots, at 90% 0.914 (0.853 to 0.979) and at 50% 0.616 (0.560 to 0.676). Node LPs without the trials take 0.971 at 95%, which is 0.6% of the 8-thread wall (c2, 8 threads on six cores). The bounds of all nodes are then weaker by about 0.05, 0.11 and 1 times the gain of one branching. If a level doubles the tree, it grows 1.04, 1.08 and 2 times, and nothing of the saving is left.
- **Decision:** Killed in the replay. No build.
- **Reopen if:** A model class takes hundreds of pivots a node and most of them are undone by the next branching.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), TREE-49

### LP-86 · Store the matrix of a node LP in half the space · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread), for the Space's request of 2026-12-24
- **Cross-examined by:** the kernel thread (Opus 5.6) had tried another layout, one record for all that belongs to a position, and read 0.8% more cycles
- **Mechanism:** The node LP kernel keeps the scaled matrix by column and by row, with 4 bytes an index and 8 a value, and streams of its factor with 16 bytes an entry. With smaller entries each pass reads fewer cache lines. Use 2 bytes an index, 4 a value where the scaled value is exactly a float, and 12 an entry of the factor. Also called: compact layout, cache-friendly matrix, `layout_patch.py`, `580-12`.
- **Evidence:** Recorded node LPs of 16 long files replayed on c2, one thread beside other jobs, 8 rounds, portable build: CPU time over today's 1.000 with 2-byte indices, 0.993 (0.990 to 0.995) with 4-byte values too and 0.989 (0.987 to 0.992) with the smaller factor as well. A build for x86-64-v3 reads 1.000, 0.994 and 0.994. So the best form saves 0.4% of the 8-thread wall (c2, 8 threads on six cores). A matrix twice as wide as today's costs 4.2% and 6.2%, so the replay does see the memory. The smallest form leaves the same bits as today after each of the 17,149 recorded calls, in both builds. Two files are left out: uccase8 has more positions than 2 bytes can number, and mkc1's scaled values aren't floats.
- **Decision:** Killed in the replay. No build.
- **Reopen if:** The active part of a node LP outgrows the second-level cache on permitted files that spend much of their wall in node LPs.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-31, LP-69

### LP-87 · Follow the steepest-edge weights with random projections · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** Exact steepest-edge weights hold 9.8% of the 8-thread wall (both shares of the wall here: c2, 8 threads on six cores): a second FTRAN at each pivot, its values on the slack rows, and fresh weights after cold starts. Keep 16 or 32 random projections of each row of the inverse instead. The entering column alone updates them, as it updates the primal values, and their length estimates the weight. LP-59 estimated only the weights at the start, and LP-24 left the product of two rows out of the update. Also called: sketched weights, `rays3_twin.py`, `noweights.txt`.
- **Evidence:** Node LPs solved again from the same basis on `5c549f9d2`, 1 thread, seed 5, 17 long files. With 16 projections they take 1.162 (1.12 to 1.21) times the pivots and 0.983 (0.94 to 1.03) of the time, both without the start; with 32 it is 1.095 (1.07 to 1.12) and 1.022 (0.98 to 1.07). neos-885086 takes 1.42 and 1.25 times the pivots, rmatr100-p5 1.2 times the time. A build for x86-64-v3 reads 0.967 and 0.980 of the time on 13 files. The start gets cheaper too, so 16 projections would save 1.3% of the wall, before their copies in the snapshots are charged. On 8 files at seed 0 nothing else does better. Today's update with the exact weight of the leaving row and a projected product takes 1.099 times the pivots with 16 projections. A parametric path takes 1.238 times as many at best and Devex 1.376. On all files but mod011 the FTRAN can be left out at 0% to 8% of the pivots if no weight may change by much.
- **Decision:** Killed in the replay. No build. It saves no more than LP-77 and takes a sixth more pivots.
- **Reopen if:** 16 numbers a row, or fewer, hold the pivots within 1.05 of today's on neos-885086 and rmatr100-p5.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-23, LP-24, LP-26, LP-59, LP-60, LP-77

### LP-88 · Put the solver's memory in 2 MB pages · Killed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** A 4 KB page covers few of the lists that a pivot touches, so misses in the page tables could hold up both the node LP kernel and the rest of the search. Give the kernel, or the whole solver, memory in huge pages. Also called: huge pages, THP, `HighsPages.h`, `580-14`.
- **Evidence:** An orb, 1 thread, `5c549f9d2`, the same path in every run, CPU time over today's in turns. Memory of its own in huge pages for the kernel alone reads 0.999 (0.988 to 1.011) on 12 long files, the same memory in small pages 0.998 (0.989 to 1.008), and huge pages for all of the solver 0.994 (0.982 to 1.006). glibc's own setting for huge pages, with heaps that grow by 64 MB, reads 0.986 (0.974 to 0.998) on 17 files, but it is an environment variable that has to be set before the program starts. c2 hands out huge pages by default, and a running solve held 0% to 44% of its memory in them. Nothing was timed there.
- **Decision:** Killed. Nothing that the program can do itself shows a gain.
- **Reopen if:** A profile on the timing host puts more than 5% of the cycles into page-table walks.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-86

### LP-89 · Give up a tableau row of the degenerate duals before it is formed · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the code and found no fault
- **Mechanism:** At the optimum of a node, `computeBasicDegenerateDuals` forms a row of the tableau for each basic integer variable that could move at no cost, and gives most of these rows up at the first column that spoils them. Sum the row first in plain doubles from the kernel's own rows, which cost a fraction, and give it up when such a column is certain in spite of rounding. A call in which few rows are given up stops asking. LP-72 guessed which rows would fall and left out the solve with the basis inverse too; this keeps that solve and only gives up what is certain to fall, so the path stays. Also called: degenerate-duals screen, `lp/degenerate-screen`, `b5936eeaa`.
- **Evidence:** On `5c549f9d2`. Status, bounds, nodes and LP iterations are the base's on 18 of 18 long files at 1 and at 8 threads, seed 0. Instructions, 1 thread, runs stopped after a fixed number of nodes: 0.9988 as a geometric mean over 18 files and 0.9972 pooled, from 0.9818 on air04 to 1.0001 on mc7, n7-3 and rmatr100-p5. Time on 7 files, 3 rounds in turns: 0.991 (0.976 to 1.002), air04 0.951. The routine holds 1.4% of the 8-thread wall, 9.7% on air04 (c2, 8 threads on six cores). `light`, `wide` and `edge` at seed 20261226 each end with six failures, all replays of stored bugs of upstream. `5c549f9d2` fails the same six, and the fork's `master` has repaired them since. None of the 155,157 generated cases fails.
- **Decision:** The coordinator has read it and taken it, with `80bf07a76` (LP-78), into the batch of same-path changes for the next 2x stack. On `master` the batch has to pass `light`, `wide` and `edge` with those six replays clean, or this commit leaves it.
- **Reopen if:** Not applicable while active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-72, LP-78

### LP-91 · Let HiPO go on while short steps still improve its best iterate · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (HiPO thread), from LP-68's slow LP
- **Cross-examined by:** the coordinator (Opus 5.6) read the diff, the registered lines and the timing script and found no fault, and recomputed both looks from their rows: the ratios of the four LPs, the pooled ones, and the 39 and 19 in 2,041 runs
- **Mechanism:** After five steps in a row shorter than 0.05 HiPO takes itself for stalled. It changes its linear solver, or leaves the LP to IPX. On pypsa-power+ely-co2-1-1h those steps still halved the violation of the best iterate in the median, and an iteration of IPX costs two to four of HiPO's. They now count as a stall only if the violation of the best iterate is still at least 0.9 of what it was before them. 1.16.1 has the old rule. LP-67 stops HiPO earlier, where steps change nothing; this keeps it going where they do. Also called: short-step rule, `hipo-short-steps`, `7dcb89f94`.
- **Evidence:** **No registered line was read.** What follows are two looks on orders and seeds that don't count. The 0.9 was chosen after pypsa-power+ely-co2-1-1h was seen and before the others. On a stack with LP-67, LP-68 and the four HiPO repairs of LP-21, 66 files at one thread, all solved: the rule acts on four LPs of `lp-energy` and three MIP roots, and the other 59 keep their counts. *First look, time over ten random orders of each of the four* (one thread on a shared orb, so only an indication; intervals over the orders): co2 0.545 (0.396 to 0.748), OEMOF-v4 0.907 (0.822 to 1.002), trex_vopt-dfp-50 1.021 (0.991 to 1.052) and FINE-spatial 1.136 (1.017 to 1.270). **Pooled 0.870, but 1.017 without co2: the gain rests on the LP that the rule was made for.** On FINE-spatial at 4 threads, in 2 of 10 other orders, HiPO goes on to a point from which IPX makes no progress; crossover is skipped and simplex needs 11,178 and 11,269 iterations. *Second look, statuses* (b1, `hipo` seeds 34870094 to 34870097): in 2,041 runs where the rule acts 39 unbounded LPs go to the stronger answer and 19 to the weaker one, 9.3 per 1,000 where line 2 allows 1; no answer is lost.
- **Decision:** Parked by the coordinator on 2026-12-24 before its lines were run, on the two looks alone, one of them timed at one thread on a shared orb. A gain on the one LP that the rule was made for doesn't pay for a night of servers. The five lines stand in `RULE-LP91.md` (registration sha256 `dcb83465fb8c5603186e50613c18ed0d35c0ad68c75214bf677cd4604ca700f3`). By the looks it would have missed the second, at most 1 weaker answer per 1,000 runs, and probably the fourth, no LP above 1.10 with its interval above 1.
- **Reopen if:** A rule that also stops HiPO before the points on FINE-spatial from which IPX makes no progress reads below 1 without the LP that gains most, on LPs that weren't used to choose it. It needs new lines and fresh orders. The 0.9 isn't tuned on these four.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-bf9c-76ca-aeff-e38ce5664ab7), LP-56, LP-67, LP-68. Commit `7dcb89f94` on `d84375fc5`, not pushed: `hipo-short-steps.bundle` in b3 `~/T-01a2a085-bf9c/lp91`, with the rule in `in/` and the looks in `looks/` (`rows.jsonl`, `read.txt`, `b1.log`)

### LP-92 · Relax dual proofs for every small term they drop · Landed

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (audit of the node LP kernel's hand-over), from the first false step of a wrong optimum
- **Cross-examined by:** the coordinator (Opus 5.6) read the commit, its unit cases, the rule and the addendum before any run, and ran the speed guard
- **Mechanism:** A dual proof adds rows with the multipliers of a node LP. `storeDualInfProof`, `computeDualProof` and `computeBasicDegenerateDuals` dropped a coefficient whose term stays within 1e-9 over the global bounds, and left the right-hand side as it was. So each dropped term made the proof too strong by up to 1e-9. That matters where all coefficients of a proof are small, since clique extraction and propagation divide by them. The repair relaxes the right-hand side by the term's least value over the global bounds. A sum that cancelled is still no term. HiGHS 1.16.1 has the same fault. Also called: dropped terms, `termIsZero`, dual proof, ray proof.
- **Evidence:** `907982920` on `34f328930`. It is a correctness repair, and no speed is claimed. Lines and seeds were hashed before any run (`RULE-lp92.md`, `63bed0df…`, and its addendum, `d0a7d861…`).
  Line 1, met: ordinary-200 8217938982 without presolve, with the node LP kernel on, ends at the optimum 52080.182322 at seeds 0 to 9. The base ends at 52087.849 at seed 2. There a ray's coefficients cancelled from 10 to 4e-4, the dropped terms added 1.1e-9, and clique extraction fixed a binary at 0 that is 1 in the optimum.
  Line 2, met: 6,000 ordinary models, presolve and kernel each on and off, both builds, seed 0. On the eight models whose answers don't all agree the harness gives both builds the same verdict in all 64 judgements. Five are wrong without presolve on both builds, and three differ within the tolerances.
  Line 3, reported: **15 of the 19 long files take another path at 1 thread and 12 of 19 at 8 threads (seed 59201), so most paths depend on terms below 1e-9.** Every file that both builds finish has the same optimum. LP iterations over the base on that one seed: 0.976 to 2.163 at 1 thread and 0.872 to 1.379 at 8. One seed shows no gain and no loss.
  Line 4, met: 19 long files, 8 threads, 300 s, seeds 59201 to 59205, 190 solves, all Optimal with the same optima. No file is above 1.25 and none is flagged. The highest is mkc1 at 1.031 (0.958 to 1.110). The mean is 0.987 (0.969 to 1.005), which shows no gain. 16 of the 19 files move at some seed. Line 5 had nothing to run, since both builds finish every file.
  Line 6, gates on harness `c8e493e`, seed 55521929: `light`, `wide`, `light-t8`, `corpus`, `edge`, `tree`, `tree-t8`, `wide-t8` and `gate` pass with 0 failures, nothing skipped and `looser` empty. Solves without an answer, repair and base, each with upstream's on the same texts in brackets: `tree` 44 (45) of 9,996 and 37 (38) of 8,549, `tree-t8` 25 (23) of 7,844 and 26 (22) of 5,939, none in the others that count them, where upstream has 3 in `light`.
  Guard, `speedup` and `speedup t8` on t1, run by the coordinator, ratios of time over the base with their 95% intervals: `bench` 0.9995 (0.9995 to 0.9996, 140,081 pairs), `bench-t8` 1.0007 (0.9995 to 1.0018, 17,633), `corpus-bench` 1.0045 (0.9912 to 1.0171, 45), `corpus-bench-t8` 0.9971 (0.9810 to 1.0147, 45), `long-bench` 1.144 (0.818 to 1.830, 3) and `long-bench-t8` 1.253 (0.790 to 2.062, 7, two rounds). None says "slower", no answer failed and `looser` is empty. **The two long batteries compared only 3 and 7 pairs, so they rule out no slowdown on long models.** Line 4 is the better evidence there, in LP iterations: 0.987 (0.969 to 1.005) over 190 solves.
  Two unit cases fail without the repair, with the kernel on and off, and each function's repair is caught by its own case only. No model was found on which the third function alone changes an answer.
  **It doesn't cure the five wrong answers without presolve that upstream shares** (`bank/open`: 48b22653, 419e66f5, 318a1500, edddd0df, 372403c1). In the audit's debug build the same relaxation in the first two functions cured none of 15 wrong ends among 30,000 models.
  **Kernel against simplex, on the base:** over 90,000 ordinary models at seed 0, presolve on and off, the exact judge finds four models wrong only with the node LP kernel on (7850022039, 7850027914, 7850027939, 6650025546) and three wrong only with it off (7850024673, 7850032966, 7850038216). One-sided p is 0.5, so this shows no difference. It replaces the earlier statement, from 6,000 models, that the kernel changes no model's optimum. The repair is wrong wherever the base is.
- **Decision:** `907982920` on `34f328930`, all lines and the guard met. Rebased onto landing 3 (`045bc0f87`) as `424fe7dce` with an equal range-diff; there 712 unit cases (all but the three that solve `sp150x300d`) and the 24 allowed ctests pass. Landed on `master` as [`424fe7dce`](https://github.com/mark-lawrenson/HiGHS/commit/424fe7dcec559bb478714188bf1eda8f33694e02) on 2026-12-24.
- **Reopen if:** Not needed; landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a5a4-3e73-700a-a8ce-02a55a11bf8b), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-64, PRE-11

### LP-93 · Give a refused node LP a second try inside the kernel · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (next-wave node LP kernel thread), for the Space's request of 2026-12-24
- **Cross-examined by:** the coordinator (Opus 5.6) set three additions to the lines of the first count and accepted those of the second; no one has repeated a count. The second was read once by its hashed reader, over names fixed in a hashed addendum. For the count of whole searches he accepted the lines and added the one on the gap
- **Mechanism:** The node LP kernel hands an LP back when its certificate refuses the claimed optimum or cutoff, and HiGHS then solves it again. Most refusals come from reduced costs of the wrong sign inside the dual tolerance, times wide ranges. Go on from the kernel's last basis instead. After an optimum: fresh factor, one step of refinement for the primal and the dual values, then primal simplex priced by reduced cost times range, until the wrong signs fit the certificate. After a cutoff: dual simplex with a dual tolerance of 1e-11. At most 500 pivots or a quarter of the first try's, then the same certificate with the same limits. Refused rays, LPs at the iteration limit and singular bases keep today's path. Also called: sharpen, second try, refused LPs, `kernel/refused`, `NODE_SHARP_OFF`.
- **Evidence:** `a4c26e36e` with `mip_node_lp_kernel` on, 1 thread, seed 9301, 60 s. Files, lines and readers were hashed before each count.
  First count, 40 files, first version (`3bd2beee…`): price missed. Instructions per refused LP over today's are 0.192 on neos-4650160-yukon, 0.257 on neos-5182409-nasivi, 0.964 on neos-5078479-escaut and 1.667 on arki001; the line was at most 0.5 on two thirds of them. Cure stayed open with 3 of 4 files, since it asks for five. 405 of 407 LPs agree with HiGHS, and it had no answer on the other two. The version held only the total cost of the wrong signs, so on arki001 the certificate refused 1,738 of 1,794 LPs again for a single value above 1e-6.
  Second count, 170 names, second version (`6d80a884…`), which holds each value to half of the certificate's limit: **all four lines met.** 168 names are read, 110 reach the kernel, and 10 have at least 20 refused optima or cutoffs. Reach: those LPs with their second solve by HiGHS take 3.25% of the instructions on average and 2.52% without the largest file (lines 0.5% and 0.2%). Cure: at most half are refused again on 9 of 10 files. Right: 645 of 647 LPs agree with HiGHS, none disagrees, and it had no answer on 2. Price: 9 of 10 files are at 0.033 to 0.265 of today's instructions per refused LP (line 0.5).
  bg512142 misses cure and price, with 178 of 205 refused again and 1.469. The second try made 3 pivots on it in all, because the wrong signs already cost less than its limit, and the certificate still saw a gap. Looked for afterwards: 236 of 240 refused gaps are mostly rounding of 5e-12 in the reduced costs of basic columns, times ranges of up to 3.3e7. No pivot cures that. Second tries take 0.13% of its run.
  The gain sits on few files. From the shares and prices it is about 67% of the run on sct5, 40% on neos-4264598-oueme, 27% on msc98-ip, 22% on milo-v12-6-r1-75-1 and 1.5% on average. That is an estimate from counts of one thread and 60 s, and not a measured speedup.
  Seen beside it, on one file used to look for the cause: most LPs that neos-5078479-escaut hands back have a singular basis. The pivots of its factors run from 1e-14 to 1 without a gap. With a limit of 1e-14 instead of 1e-10, 233 instead of 408 come back in 24 s, but an LP takes 2.8 times the pivots.
  Whole searches where HiGHS goes on from the last basis of a refused LP ([thread](https://ampcode.com/threads/T-01a2a5a4-3e73-700a-a8ce-02a55a11bf8b)), which makes the other arm cheaper than in the counts above (`921d0bc67` on `0d5764a07`, second try on against off in one binary, 8 simulated threads, fixed node limits, seeds 77001 to 77005), on the 14 files with at least 20 refused LPs in either count: **all four lines met.** Instructions 0.933 (0.892 to 0.976 over seeds), and 0.968 without sct5. No file is above 1.25 (neos-5078479-escaut 1.110 is the highest), and none has its whole interval above 1. No bound contradicts a point in 140 solves. The gap at the node limit is 1.000 of today's (line 1.05). Pivots, without a line, are 0.953 (0.876 to 1.037).
  How far that carries: only sct5 (0.575) and arki001 (0.814) have their own interval below 1, and without these two and msc98-ip the ratio is 1.000. sct5 ends with a larger gap at 4 of 5 seeds, 1.352 on average, at the same nodes and dual bound, so its 0.575 overstates the gain. msc98-ip's one good seed holds the gap at 1.000; without that file it is 1.031. The files were chosen because LP-93 reaches them, so this isn't an average gain, and no time was measured.
  Gates on `921d0bc67`, seed 153211068: `light`, `wide`, `edge`, `corpus`, `light-t8` and `wide-t8` met, 0 failures. With the option off, creuse, ticino and bc1 keep the path of the base at 1 and 8 simulated threads.
  Trials ahead: a second try after a cutoff lowers the dual tolerance for a while, and a helper that copied the LP then took it over. Found by reading and repaired. ThreadSanitizer on whole searches reports nothing, but it reports nothing with that race put back either. A direct run with two copying threads sees it: 0 reports and 768 equal trials as committed, one report and 26 other results with the race. A unit case without threads guards it.
  41 known bad models, 20 seeds: none is wrong at more seeds with the second try, and at seeds 0 to 2 only 7 reach one. Most of those tries are on h11126, whose time swings both ways: over 300 s against 4.8 s at seed 0, 2.6 s against 129 s at seed 8. Of ten seeds at 300 s, two reach the limit with the second try and none without it, and no answer is wrong. 30,000 generated models with wide ranges: 4,229 second tries, all certified. On 15 the second try, the first try alone and no kernel end differently. In 14 no answer is worse than a point with exact integers; in the last no such point was found, and the second try changes nothing.
- **Decision:** By its rule it may join the milestone stack, as one commit with its own option, `mip_node_lp_second_try`. It is `07cea37e9` in a rehearsal of that merge, with the same kernel files, and the hash changes with the final set. Not on `master`, and no speedup is claimed. Still open: the hunt on fresh numbers and the gates of the final stack.
- **Reopen if:** Not closed. It stays out if the hunt finds a wrong answer that comes with the second try. Afterwards, a file where second tries are often refused again, other than by rounding as on bg512142.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758), LP-64

### LP-94 · Compute fresh steepest-edge weights eight rows at a time · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (node LP ceiling, for the coordinator)
- **Cross-examined by:** the coordinator (Opus 5.6) asked for identical bits, for a rule that keeps today's loop on sparse factors, and for the count with the node LP kernel on, which decided
- **Mechanism:** A fresh weight is the squared norm of a row of the basis inverse, and HiGHS's own simplex solves for one row after the other. Sort the rows by their pivot in L and take eight of them through L together, in two AVX2 registers, with one read of each entry of the factor. The node LP kernel already works out its weights in groups. Also called: weights by eights, `shadow.patch`, `btranRowNorms`, `lp94/eight`, `f2353561f`.
- **Evidence:** A scratch loop timed beside today's on the same factors, on the stack `3a665aa77` with the kernel off, 18 of the 19 long files (ab67-40-100 has almost no simplex), up to 30 s each. These are orb figures of one thread and one seed, and no gain is claimed. On 13 files the eight rows take 0.32 to 0.76 of today's time: neos-885086 0.32, n7-3 0.35, ran12x21 0.36, ran13x13 0.36, neos-3703351-marne 0.38, air04 0.39, aflow40b 0.40, qiu 0.40, g200x740 0.44, mc7 0.48, neos-1430701 0.51, noswot 0.60 and mod011 0.76. On 5 files with sparse rows they lose: rmatr100-p5 1.07, mine-90-10 1.72, mkc1 2.09, mine-166-5 5.85 and uccase8 8.64. With today's loop kept on those five, the shares of CPU give 1.056 on the whole solve. That is calculated and was not timed. The weights agree with today's within 7e-12, but on many rows not to the last bit.
  *Built,* [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f): `f2353561f` on `cab5057b5` and the five savings of CUT-76, not pushed. It gives the same bits as today. Only a row whose solves with U and L are both plain today can have them, because a hyper-sparse solve adds in the order of its search. So one sweep takes the whole basis by eights, today's order is replayed, and the batch's result counts only for such rows. The batch runs if at least half of the rows were plain at the last fresh weights. A test build ran today's loop beside it on whole runs of the 19 long files: no other bit in 96.8 million rows.
  *Kernel off,* 1 thread, 19 long files, against the five savings alone: 0.99630 of the instructions pooled, 0.99042 in the geometric mean, 0.919 at best on qiu, no file above 1.0015. *Kernel on,* on its head `75825384f`: 0.99999 pooled and 1.0002 at most. HiGHS's own simplex computed fresh weights 10 times on all 19 files together. The path is the same in both.
- **Decision:** Parked on 25 December 2026. The freeze build runs the kernel by default, and there it saves nothing. The coordinator had set that condition before the count.
- **Reopen if:** a build with the node LP kernel off has to be fast. `f2353561f` is ready then. With all rows in the batch the orb's cycles read 0.957, but the bits change, so that version needs the lines for a change of path.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), LP-05, LP-06, LP-12, LP-23, LP-64

### LP-95 · Fewer steps in the loops after each node LP · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on ideas outside the node LP kernel)
- **Cross-examined by:** the coordinator (Opus 5.6) read the commit and found no fault. It noted that the conversion to `int64_t` isn't defined from 2^63 on, and asked for the guard
- **Mechanism:** After each LP, `resolveLp()` looks at every integer column and adds up the objective over all columns. Most values are integers, which a conversion to an integer and back shows without a call of `round()`. Most terms of the objective are zero, and the sum skips them. A value from 1e200 on is still added, and the conversion is used only below 1e15. This takes up LP-73, which missed its line by 0.00002 on another base, in another form. It doesn't do what LP-73's "Reopen if" asks for, a list of nonzero values. Also called: `s6`, `t6`, `3696a72b9`, `bfb1f6f72`.
- **Evidence:** *The first form,* `3696a72b9`, read 0.99719 of the instructions pooled on the 19 long files, on the same path, and was wrong: it skipped every term whose product is zero. In the portable build a value above 1.34e300 makes the sum `nan` even at cost zero, because the error term of `HighsCDouble` overflows, and the search ignores that point. The first form took it, and `chain3.mps` hangs where the base ends at -22. A test for infinite values alone doesn't see this. *The repaired form,* `bfb1f6f72`, adds every value from 1e200 on. It was never run, also not on `chain3.mps`. It only guards the case that was found: the cause is that the sum of the objective overflows at such values.
- **Decision:** Parked by the coordinator on 25 December 2026, before the build for the sealed 4x run was frozen. It leaves the batch with CUT-76 and HEUR-60.
- **Reopen if:** the sum of the objective is first made right for LP values near the largest double, as a repair of its own, so that a term with cost zero adds nothing. Then a loop that skips such terms needs no limit. `bfb1f6f72` doesn't come back as it is.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), LP-73

### LP-96 · Remove unused work from the analytic centre · Killed

- **Theme:** LP kernel
- **Proposed by:** the coordinator (Opus 5.6), after HEUR-62's profile
- **Cross-examined by:** Opus 5.6 (thread on wrong answers) counted it before writing code
- **Mechanism:** Find work inside the IPX call of the analytic centre whose result never reaches the point or its status, such as copies, repeated scaling, figures for the log or a second solve of the same model, and remove it with the point unchanged bit for bit. LP-55 changed the point, and HEUR-13 left the centre out of sub-MIPs.
- **Evidence:** HiGHS `3f6a80029`, node LP kernel on, the 19 long files, seed 0, 1 thread, zero gaps. The centre takes 4.0% of the instructions summed over the files. **The largest unused piece that could be removed is 0.07%, against a threshold of 0.5% set before the count.** It is the last matrix product of each conjugate-residual solve, made before the residual is tested; the costly solves take 23 to 58 iterations, so one product is little. Solves that fail take 0.28%, but nobody knows that before they fail. Copying, loading and scaling take 0.04%, log lines 0.01%, and one of 322 centres repeats a model of its run. *One seed, and instructions, not time.*
- **Decision:** Killed before any code.
- **Reopen if:** Conjugate-residual solves of fewer than about five iterations take most of the centre's instructions on a wider set of files, or a sign seen before a solve tells that it will fail.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), report `b1:~/T-01a2a1b4-04ec/accentre/REPORT.md`, sha256 `3e1230ef…`, HEUR-13, HEUR-62, LP-55

### LP-98 · Fewer instructions for the node LP kernel's solves with its factor, on the same path · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on root LP, factor and simplex speed), after a profile of the kernel
- **Cross-examined by:** the coordinator (Opus 5.6) read the choice of the processor and accepted the lines as registered. No one has repeated the count
- **Mechanism:** The default build is for any x86-64 processor, so `ftran` and `btran` of the kernel work on two values at a time. Compile them a second time for AVX2 and ask the processor once which version to run, as `HFactor` does since LP-69. There are no fused operations and no sum changes its order, so the results have the same bits. Beside that, a pair of pivots is one vector, `updateFactor` writes its entries at once, and the pass through U, the slack rows and the update of the duals are unrolled. Also called: `wide`, `hasWide`, kernel-solve.
- **Evidence:** `1f48b1017` on `cf58e9429`, kernel on, default options, seed 0. The lines were registered before any count (`LINES.md`, sha256 `650f3969…`) and read once. **All three are met.** Same path: status, bounds, nodes and LP iterations are identical on 69 of 69 files at 1 thread, at 8 threads, and at 1 thread with AVX2 switched off. Instructions at 1 thread on the 19 long files: 0.9595 pooled (line 0.990), from 0.899 (rmatr100-p5) to 1.000 (ab67-40-100), none above 1.010 (line). Beside the lines: 0.9822 over all 69 files, and 0.9928 on the 19 without AVX2, so most of it needs that processor.
  Cycles, without a line, three runs a build on a shared machine: 0.985 (0.970 to 0.999). The time gain is therefore nearer 1.5% than 4%, and no time is claimed.
  882 of 884 unit cases pass. The two that fail, `mip-solve-again-many-nodes` and `mip-solution-of-lp-of-model`, fail on the base too. 24 ctests pass. Four deliberate errors in the new code were all caught by the cases that compare bits.
  With 23ed's `92bf10376`, which shortens other functions of the kernel, the two together count 0.9388 on the 19 files, on the same path on 19 of 19 at 1 thread.
- **Decision:** Accepted by the coordinator for the trial head after n44. Not on `master`. The claim is the instruction count.
- **Reopen if:** Not closed. It leaves the head if a path differs on another processor.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), LP-64, LP-69, LP-94

### LP-99 · Fewer instructions for the node LP kernel's update after a pivot, on the same path · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (next-wave node LP kernel thread), after a profile of whole solves
- **Cross-examined by:** the author of LP-98 (Opus 5.6) read an earlier version and found the wrong sign of a zero. The coordinator read the gates. No one has repeated the count
- **Mechanism:** After each pivot the kernel changes the values, steepest-edge weights and infeasibilities of the basic variables. It now does two rows at a time (SSE2, so any x86-64 processor), stops the count of nonzeros early where the result can't matter, and finds the columns that moved by 64 flags at a time. No sum changes its order, so the results have the same bits. Also called: `dseAndUpdate`, `restore`, `setActive`.
- **Evidence:** `b9be1ddd4` on `cf58e9429`, kernel on, default options, seed 0. The coordinator had the lines before any count: at most 0.990 pooled, no file above 1.010, the same path everywhere. **All three are met.** Instructions at 1 thread on the 19 long files: 0.9776 pooled, from 0.924 (rmatr100-p5) to 1.000 (ab67-40-100). On the other 50 files 0.9918, at most 1.0002. Status, bounds, nodes and LP iterations are identical on 69 of 69 files at 1 and at 8 threads.
  Again on the trial head n45 (`888d28876` on `23d7674b0`), with the same result on all three lines: 0.9762 pooled, from 0.915 to 1.000, and 0.9921 on the other 50, at most 1.0011 (neos-913984). With LP-98 the two take 0.9330 of the instructions of the head without either.
  A test build ran the old update beside the new one: 2,875,610 updates on `cf58e9429` and 2,907,686 on n45, and no value, weight or list differs in a bit. On an earlier version the same comparison shows both of its faults, the order of ties and the sign of a zero.
  On n45, 889 unit cases and 24 ctests pass. `light`, `edge` and `light-t8` at one seed end with 0 failures. `looser` names `missed` in `light` and `edge` with the update and without it, at the same rate, so that fault is the head's.
  Without a line: at 8 threads instructions say nothing, because idle threads spin and the base alone varies by up to a third. The kernel alone takes 0.986 of the time on 18 recorded traces, pooled, least user time of five runs. `speedup`, `wide` and `gate` were not run, and no time is claimed.
- **Decision:** Accepted by the coordinator for the freeze build. Not on `master`. The claim is the instruction count.
- **Reopen if:** Not closed. It leaves the head if a path differs on another processor.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758), LP-64, LP-78, LP-94, LP-98

### LP-102 · Scan 64 variables at once in seven passes of the HiGHS simplex, on the same path · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (symmetry thread, on the coordinator's speed task), after a profile of the 19 long files
- **Cross-examined by:** none recorded. No one has repeated the count
- **Mechanism:** In every LP solve the HiGHS simplex looks several times at each variable of the LP, to count infeasibilities, add up an objective, correct duals or check the solution, though few variables matter. A test of 64 variables at a time (AVX2, chosen at run time) now names those that can matter, and the old arithmetic treats them in the old order. Without AVX2 every variable is treated, as before. It isn't LP-73 or LP-95: those skip values after the LP, in the MIP search, and lost infinite or very large values, while this scan names every value that isn't a number and every product that isn't zero. `fda2c39d4` has `computeSimplexDualInfeasible`, `computeSimplexPrimalInfeasible`, `computeDualObjectiveValue` and `computePrimalObjectiveValue`; `4e4397189` on top has `correctDualInfeasibilities`, `computeDualInfeasibilitiesWithFixedVariableFlips` and the first pass of `getKktFailures`. Also called: `heads-passes`, `heads-passes2`, `HighsBlockScan.h`.
- **Evidence:** On `cab5057b5`, seed 0, node LP kernel off, as `master` has it. The lines of each commit were hashed before its first run (`LINES.md`, sha256 `4cd62dd3…`; `LINES-2.md`, `b7a2cdd3…`). **All four are met.**
  1. *Same bits.* A test build runs the old loops beside the new ones: no difference on 19 of 19 long files at 1 and at 8 threads, for either commit, nor on five files with the scan off. All seven planted faults are caught, the two that miss a free variable only on models generated for that case.
  2. *Same path.* Status, bounds, nodes and LP iterations are identical on 69 of 69 files at 1 and at 8 threads, for either commit.
  3. *Instructions,* 1 thread, 19 long files, against at most 0.990 pooled and no file above 1.010: the first commit 0.9850, **both 0.9786**, from 0.925 (neos-3703351-marne) to 1.000 (ab67-40-100). The second takes 0.9935 of the first, against at most 0.998. The base counted twice reads 1.0000.
  4. *Tests.* 24 of 24 ctests and 721 of 721 unit cases, without the three on `sp150x300d`.

  **With the node LP kernel on, the saving is about 0.02%.** Without a line, callgrind on seven node-limited runs of the same two builds at 1 thread: both commits take 0.9994 (mkc1) to 1.0000 of the base, where the same runs with the kernel off read 0.940 to 0.987. The kernel solves the node LPs that these passes served. The path with the kernel on is the same on 19 of 19 long files at 1 and at 8 threads.
  Not run: the harness gates, `speedup`, and a full count with the kernel on or on a trial head. No time is claimed.
- **Decision:** Parked by the coordinator on 26 December 2026. Both had been accepted for the trial head n47 on the count with the kernel off. The heads n44 and n45 have the kernel on by default, and with it the saving is about 0.02%, so both stay out. Not on `master`.
- **Reopen if:** a build has the node LP kernel off by default, or a change of the kernel leaves the HiGHS simplex doing node LPs again.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aa5-7fa1-7505-a369-54340f657a9e), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-64, LP-73, LP-95, LP-98, LP-99

### LP-103 · An LP or a node of the tree closes only on what row multipliers prove · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (Path A thread), after the coordinator ruled that a repair must remove its cause: 30 of 56 judged bounds were above the exact optimum in the control run of an earlier repair
- **Cross-examined by:** T-01a2a1b4-04ec (Opus 5.6) read the ray and own-LP repairs and found a hole in each of two versions. T-01a2a085-c940 found a stand-in value that raised a bound, and then fuzzed 400,000 LPs against the repaired head. T-01a2a528-d01a gave the counterexample on repaired multipliers, and the kernel's own certificate. T-01a2a9fa-23ed wrote the rule for the kernel's bound, which was reviewed here
- **Mechanism:** A node was closed on the simplex solver's word, with its tolerances. Now the row multipliers are rounded to signs that a side of the row allows, the reduced costs are computed again with their rounding errors, and only that sum counts as a bound, a proof of infeasibility or a ray. A basis repair (`repairMultipliers`) saves a proof that rounding spoils. A node without a proof is split beside its solution. A leaf without one is judged by the LP of the model itself, and if that fails too, the search ends as "Unknown" with `unproven_bound`. Last, the final solution is solved again so that it uses no tolerance where it needs none (the polish). Also called: proof rule, `HighsLpProof.h`, `proveLp`, `boundOfOwnModel`, `giveUp`, `rayProven`, repairs R, B and C, `path-a/n47-final`.
- **Evidence:** `6112faad9` on the trial head n46 (`3c1805375`), node LP kernel on, default options. Each line was written into its job before the run, and all are met.
  1. *Tests.* 900 unit cases, 24 ctests and 258 runs of crash models pass. `light`, `wide`, `edge`, `light-t8` and `wide-t8` have no failure and don't call it looser. 80 of 80 runs of searches that had no end are right. AddressSanitizer and UBSan report nothing in 65,637 runs of `light`, 18,394 of `wide` and the crash models.
  2. *Cost of the polish and the last repairs,* over `1c0f15b45`, 69 files, seed 0: **instructions x1.0014 in the geometric mean at 1 thread, and dsbmip x1.0518, which the coordinator accepted before the run.** No other file is above x1.01. Nodes and LP iterations are the same on every file at 1 and at 8 threads.
  3. *Cost of repairs R, B and C.* `1c0f15b45` over n46, which also has the bound repair of LP-100 and two parts of PRE-57: x1.0023 on the 48 files with the same path, at most x1.0115. The path moves on 21 files at 1 thread, and no answer is lost. T-01a2ab25-e7f3 traced the moves by bisection: `eceb1c623` (PRE-57) moves 18 files and the repair of LP-100 4, with mod011 moved by both. R, B and C move none.
  4. *Answers that need a tolerance where the other solver needs none,* against 1.16.1, five seeds together: 26 to 2,895 in 819,108 pairs of `light`, 1,985 to 18,674 in 378,739 of `edge`. **Without the polish the harness calls the fork looser:** 375 to 89 in 1,084,813 pairs, and 14,016 to 11,418 in 502,635.
  5. *Models of earlier hunts.* 138 models, presolve on and off, 3 seeds, 828 runs: two models fail with presolve, `tiny40154742` and `tiny40197997`, and `tiny40159977` loses 0.071 of its optimum of 45647.7. All three are excused and in `bank/open`: the rounding of their text to doubles moves the optimum. 12 end without an answer where 1.16.1 has one. That answer is wrong on 4, right on 4 and unproven on 4.
  6. *600 models with numbers far apart,* judged by z3: none is wrong without presolve. With it 35 are, as many as before the last repairs. 1.16.1 fails on each of these, and on 266 in all.
- **Decision:** In the freeze candidate n47, `6e9ea9c64`, with the polish. n47 has the commits up to `815950ea7` as they are and the last two as `457cfc34f` and `544bbe87e`. The figures above are those of `6112faad9`. n47 has 13 more commits by others, some of which move paths, and its own gates are with T-01a2a1cf-e2cb. Not on `master`, which waits for n47. It is a repair of wrong answers, and no gain in speed is claimed.
- **Reopen if:** A real model ends as "Unknown" or without end where 1.16.1 is right, or a bound is above an exact optimum. Four generated models do lose a right answer: `cancel20090410524` and `cpair111995` without presolve, `far-141` and `far-279` with and without. They wait until after the freeze, as do the two lost answers and the false "Infeasible" of LP-104.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aa32-beb4-77e7-b84a-c8ad08d2e9e9), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), PRE-11, PRE-57, LP-64, LP-97, LP-100, `check/TestMipSolver.cpp` cases `mip-lp-repaired-multipliers`, `mip-restart-keeps-unproven-bound`, `mip-final-solution-without-tolerance`

### LP-104 · Count the rounding of a row at the sizes its columns can have, then settle stuck nodes by the model's own LP · Parked

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (Path A thread), from two lost answers that T-01a2a0a0-4b2d found on n47 and bisected to `1b5a49a88`
- **Cross-examined by:** the coordinator (Opus 5.6) set the order of the two repairs and that both wait for the end of the freeze
- **Mechanism:** Two repairs of the proof rule (LP-103), in this order. Both act without presolve, which includes the second solve after presolve.
  1. *The allowance.* `boundOfOwnModel()` closes a leaf if a ray proves that it has no point by more than the rounding of the model's numbers can make up. That rounding grows with the size of each column, and the size is taken from the point of the LP. A point of the model can have far larger columns. The exact point isn't known to the solver, so the size has to be the largest one that the rows and bounds leave.
  2. *Stuck nodes,* `2e09e8d26` on n47 (`6e9ea9c64`). The LP point misses a row of the model, and no integer column that is left can change that row. Since `1b5a49a88` such a node is given up, and the search ends as "Unknown". Now the LP of the model itself is asked again: a ray in which no open column has a part counts as at a leaf, and otherwise the node is split at a fractional column of that LP's point. This gives the ray rule more nodes, so the allowance comes first.

  Also called: `row_moves`, rounding allowance, `mip-stuck-node-own-model`.
- **Evidence:** On `6112faad9`, whose `HighsSearch` files are those of n47, 1 thread, gaps of zero, generated models only.
  1. *The allowance.* `bank/open/wrong-false-infeasible-49fdb0eb` ends as "Infeasible" and has an exact optimum of 410572. The ray proves it by 1.03e-11 with an allowance of 6.2e-12. The LP's point has `x4` = 0 there and the exact point 8555. Two experiments took the bounds of the columns as sizes, and both end as "Unknown" there. For the ray alone: of 2,762 stored models without presolve, 3 s each, three go from "Optimal" to "Unknown" and no other answer changes, apart from runs at the time limit. One of the three is `bank/open/incomplete-must-solve-fca5c3ff`, whose answer was right. For every use of the allowance: 226 answers move and seven are lost, because it also widens the rows of the model's own LP.
  2. *Stuck nodes.* Both lost answers, `bank/open/incomplete-must-solve-1a03d002` and `-bc054e2d`, end as "Optimal" at ten of ten seeds. Of the 2,762 models no other one changes, with presolve on or off, apart from the time limit. 347 of 347 cases of `TestMipSolver` pass. An unrelated subset-sum row beside stored models forces such nodes: of 4,264, seven go from "Unknown" to an answer. The harness accepts six, and one is a false "Infeasible" by the allowance.
  3. *Together,* with column bounds as sizes for the ray: no false "Infeasible" on that model or its bank sister, and `bc054e2d` stays cured. **`1a03d002` is "Unknown" again.** A column has a bound of 97 there, and the rows hold it at 14.
- **Decision:** Waits until the freeze is over (the coordinator, 26 December 2026). Both lost answers are on drawn models, and 1.16.1 shares the false "Infeasible". Nothing is on n47 or `master`.
- **Reopen if:** The freeze is over. Build the allowance first, with sizes from the range that the rows leave each column, for example from two LPs a column where the proof is close. Column bounds alone would lose `1a03d002` and `fca5c3ff`. Then `2e09e8d26` on top, with units, paths on the 69 files and gates.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aa32-beb4-77e7-b84a-c8ad08d2e9e9), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), LP-103, `b2:~/reports/T-01a2aa32-beb4-stuck/` with `beb4-stuck-nodes-n47.bundle`, sha256 `bff8df0f…`

### LP-97 · LP proofs count the error of storing an integer · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a1cf-d1ba)
- **Cross-examined by:** the coordinator (Opus 5.6) read the code, set the line and checked the figures
- **Mechanism:** A node is closed by a proof from its LP's duals, with room for the rounding error of each row. That room took an integer coefficient or side as exact, although it can be the double nearest to a fraction. `88b6a1817` counts an integer with a quarter of the error of other numbers in a row, and with half a unit in the last place in the proof of the model itself. Also called: `rowRoundingError`, `lp-proof-stored-side`.
- **Evidence:** Generated models with a side stored as an integer were closed wrongly; the unit case `lp-proof-stored-side` holds one. 7,507 generated models, none wrong. LP iterations over `deec9344f`, 69 files, 1 thread, zero gaps. **Seed 0 missed the line of 1.01: 1.266 pooled.** The proof of a node's bound moves 32 of the 35 changed paths there. Five fresh seeds, with their reading written down before the run, met it: 0.965 (0.899 to 1.009), mean 0.980 (0.955 to 1.001), all answers the same. mkc1 alone was flagged, 1.214 (1.040 to 1.418), and not again at seeds 6 to 15: 0.991 (0.805 to 1.219).
- **Decision:** In the freeze candidate n47 as `428558f8c`. `master` gets it with n47. It is a repair, and no speedup is claimed.
- **Reopen if:** A proof closes a node that holds a better exact point.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a), PRE-57, PRE-11

### LP-101 · Fewer steps in propagation and dual proofs for the same results · Killed

- **Theme:** LP kernel
- **Proposed by:** the coordinator (Opus 5.6), from a profile in which propagation, cliques and conflicts took 7.2 points on one thread; built by Opus 5.6 (T-01a2a1cf-d1ba)
- **Cross-examined by:** the coordinator set the line and read the counts
- **Mechanism:** Compute the same values with fewer instructions, with no change of path. Four commits, `014080c63` to `b615c5d93`: the rounding error of an LP row asks only its large terms for integers; activities and dual proofs multiply two doubles as such instead of making one a `HighsCDouble` first; a bound change asks once, not for every row, whether it relaxes or tightens; one loop updates the cut activities for lower and upper bounds. Also called: `rowRoundingError`, `updateRowActivities`, `computeDualProof`, same-path saving.
- **Evidence:** HiGHS `82a1d659c`, node LP kernel on, 1 thread, seed 0, zero gaps, user instructions. The line was written down before the counts: at most 0.990 pooled over the 19 long files, no file of the 69 above 1.010, the same path on all 69. **Three tries, and the line is missed.** (1) The four commits: **0.99020**. Alone, in order, 0.9942, 0.9977, 0.9991 and 0.9992 of the build before. Over all 69 files 0.9905, the worst file 1.0029. The first and a part of the second are LP proofs, not propagation. (2) A fifth commit, which doesn't round a bound of 0 or 1: 1.0001 of the four. (3) A sixth, `51f9e3b5e`, which puts a cheap comparison first in `updateRedundantSides` and `rowRoundingError`: 1.0008 of the four, so **0.99103**. Every try kept the path of 69 of 69 files. What is left after the four, in shares of the instructions: `computeBasicDegenerateDuals` 2.99%, `computeDualProof` 1.47%, `updateRowActivities` 1.26%, `updateRedundantSides` 0.69%, `rowRoundingError` 0.59%, `propagateConflict` 0.49%, `updateActivityUbChange` 0.47%, `queryNeighbourhood` 0.43%, `LpRow::get` 0.38%, `explainBoundChangeLeq` 0.31%. *One seed, and instructions, not time. Unit cases, gates and paths at 8 threads were not run.*
- **Decision:** Killed as built, on its line. The four commits are kept for after the freeze: `b2:~/handout/LP-101.bundle`, sha256 `ba4e4694…`, on `cf58e9429`.
- **Reopen if:** A fresh line is registered for the four commits under the rule for small gains, on seeds or files not used here. The figures above can't be read again for it.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), PRE-41, PRE-43, LP-95, LP-97

### LP-100 · Let HiGHS's own proof decide where only the kernel's bound falls short · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (next-wave node LP kernel thread), from four generated models that needed over 40,000 nodes with the kernel and that the drawn-model thread (T-01a2a0a0) found
- **Cross-examined by:** the owner of `computeObjectiveBound()` (T-01a2aa32-beb4) agreed to `eae0a7e2c` and then to `89452e8e5` from reading. The owner of the kernel's certificate (T-01a2a528-d01a) doesn't object, ran it against n46 and named the risk under Evidence. The author of block 63 (T-01a29af8-afd4) sent the models that showed a fault in each of two earlier versions
- **Mechanism:** The kernel's certificate charges each row and continuous column for a move of 1e-9 and adds up in doubles. With large dual values or objectives its bound ends below the LP objective that the same duals prove. If that objective is the incumbent's, no node closes. Now, only where the LP objective is past the limit and the kernel's bound is not, `computeObjectiveBound()` goes on to the proof that an LP solved by HiGHS gets, with the kernel's duals. The proof counts only if it closes the node; otherwise the LP keeps the kernel's bound and duals. The certificate stays as it is. A correctness and node-count safeguard; no speedup is claimed.
- **Evidence:** `eae0a7e2c`, `ba9b02579` and `89452e8e5` on the trial head n46 (`3c1805375`), kernel on, zero gaps. The trial head n47 (`6e9ea9c64`) has them as `601016a8e` (from `eae0a7e2c`), `457cfc34f` (from `ba9b02579`) and `544bbe87e` (from `89452e8e5`). `ba9b02579` has the same patch-id there. The other two add and remove the same lines as their originals and differ only in context, because the head's proofs also carry row values; `computeObjectiveBound()` and the three new unit cases end the same but for that argument. The figures below are of n46 unless another head is named. The conditions were set by the coordinator and the rule for reading them was written before the runs. *Paths on the 69 files,* n46 to the repair. At 1 thread all 69 end Optimal at the same objective and 65 keep nodes and LP iterations. Moved: rentacar (1 node both, LP iterations 8,716 to 8,687), mod011 (1,259 nodes both, 179,542 to 179,534), mine-90-10 (nodes 27,132 to 24,826, LP iterations 575,229 to 596,659) and mine-166-5 (643 to 616, 36,556 to 36,356). At 8 threads all 69 end Optimal at the same objective and 68 keep the path; only rentacar moves (4,179 to 4,178, 1 node both). uccase8 at 8 threads ended in neither build within 300 s and was run again with 830 s: Optimal in both, 3,823 nodes and 546,327 LP iterations.
  893 of 893 unit cases (without the three on `sp150x300d`) and 24 of 24 ctests pass. `light`, `edge` and `light-t8` at one seed (143938280) end with 0 failures. One-sided misses, upstream / candidate, with the repair and then on n46 alone: `light` 12 / 36 and 10 / 34, `edge` 944 / 1,115 and 858 / 1,023, `light-t8` 3 / 17 and 3 / 14. `looser` names `missed` in `edge` for both builds and in `light` for n46 alone. On the 41 known bad models no run ends wrong in either build, at 10 seeds in each of 164 settings (presolve and kernel on and off). With the kernel on 7 runs end without an answer, against 9 on n46. On 20,000 drawn models with exact optima (presolve off, kernel on, 1 thread, 2 s) 19,044 answers are right against 19,039 on n46, 382 end without an answer against 387, 570 have no exact optimum to compare with, and 4 miss a row or bound by more than 2.1e-6, the same four in both. None is falsely infeasible or unbounded, and none has a wrong bound. 44 models go from right to no answer, all at the time limit, and 49 the other way. Of the models right in both, 138 take another number of nodes: 108 fewer, 30 more.
  *Reach.* On n45 at 1 thread, 2,696 kernel LPs of the main search end above the limit on the 69 files, and 4 of them stayed open only because of the kernel's bound (khb05250 2, mod011 1, rentacar 1). That count missed the strong-branching trials whose own solution becomes the incumbent, because the limit moves after the LP. The repair closes 12 of those on mine-166-5 and 1 on mine-90-10: at objectives of 6e8 the kernel's bound falls about 4e-6 short, and the limit is 1e-6 below the objective. That is why these two files move, which was not expected.
  *What it cures:* two generated models of 27 and 29 columns end after at most 1 node at ten seeds, where n46 takes 1 to 47,343. Four models of block 63 end Optimal at the right objective in 160 of 160 runs of up to 20 s, and again on `544bbe87e`, where `drop_63001140` below is Optimal in 80 of 80.
  *Risk,* named by T-01a2a528-d01a: a solution of the MIP that misses a row by more than rounding explains and by less than 1e-9 can now be cut off at a basis with huge dual values, because HiGHS's proof charges the rounding alone. Every LP that simplex solves already carries that risk, and the repair exposes more LPs to it. The 1e-9 was put there for `mup2_76`, where multipliers reached 2e11 and a known solution missed a row by 7.4e-10. That model ended wrong at 0 of 200 runs without the 1e-9 anywhere, which doesn't show that the search still reaches the old basis.
  *Cost:* `drop_63200335` takes more nodes at 29 of 40 seeds and fewer at 1; the median goes from 7,902 on n46 to 28,246. Over the 30,913 drawn models of block 63 it isn't typical (T-01a29af8-afd4, `89452e8e5` against n46, 1 thread, 2 s, one seed a model). Right answers with presolve 30,589 against 30,585, without 30,540 against 30,540; wrong 9 and 4, the same models in both builds. 13 answers are lost and 17 gained, and all 13 lost ones end at the time limit. Models that both solve on another path take 0.926 of the nodes with presolve (1,072 models) and 0.811 without (2,247).
  T-01a2a528-d01a's runs of `eae0a7e2c` against n46: the same ends on three hard models at 100 seeds, 0 wrong in 164 settings of the known bad models at 10 seeds, and 6 of 2,400 verdicts changed on 600 models with extreme numbers, none to a wrong one and three more right.
  Two earlier versions had faults. `eb838a014` left a node open if HiGHS's proof ended within the tolerance but not above the kernel's bound. `ba9b02579` took a better bound that closed nothing: on `drop_63001140` all integer columns were then fixed, and the node was given up as "Unknown" at 36 of 40 seeds, where n46 and `89452e8e5` are Optimal at 40.
  *Not cured:* if the LP of a node itself, and not a trial, gives the incumbent, its bound was computed against the old limit and is still the kernel's. That can cost nodes, but it makes no answer wrong. T-01a2aa32-beb4 found no extra nodes from it on 244 small models.
- **Decision:** The coordinator keeps it in the freeze build (26 December 2026): every condition is met, by the rule written before the runs. It is in the trial head n47 (`6e9ea9c64`) as `601016a8e`, `457cfc34f` and `544bbe87e`. Not on `master`. The three commits belong together, because the first two alone have the fault above. The coordinator had the risk and the cost above before it decided. No speedup is claimed.
- **Reopen if:** a model is wrong only with it, which would be the risk under Evidence. `2ba6eac1e` of T-01a29af8-afd4 repairs the same fault inside the certificate; only one of the two is needed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758), LP-64, LP-92, LP-93

### LP-105 · The node LP kernel updates four positions at a time after a pivot, on the same path · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (thread on C++ performance), after a profile of n47
- **Cross-examined by:** a reviewer for the coordinator (Opus 5.6, T-01a2a528) read it, compared 2.1 million random steps in a test of its own, and found that the header didn't compile with MSVC and `/arch:AVX2`. That is repaired
- **Mechanism:** LP-99 updates values, weights and infeasibilities two rows at a time. With AVX2 this now takes four, in portable builds too, by asking the processor. No fused operations, and the infeasible rows are listed in the same order. Also called: `stepFours`, `step`.
- **Evidence:** `0acd0d2ff` on HEUR-65, with the unit case `node-lp-step-same-bits` in `b0a3a3a7c`; `experiments/n47-same-path/LINES-batch47.md`. Instructions at 1 thread on 69 files: **0.99634 pooled in the portable build and 0.99772 with the flags of `best`, no file above 1.0003, against a line of 1.** The best file is rmatr100-p5, 0.974 and 0.983. Status, bounds, nodes and LP iterations are identical on 69 of 69 files at 1 and 8 threads in both builds. The unit case sees 11 of 11 planted faults. Cycles were recorded on a shared server and are noise, so no time is claimed.
- **Decision:** Active: all lines are met. The coordinator decides whether it joins the freeze build. The gain is small. No gate has run.
- **Reopen if:** Open now. It leaves the head if a path differs on another processor.
- **Links:** [thread](https://ampcode.com/threads/T-01a2acd0-4e66-7778-8669-d37a3b0bb4a0), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [review](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-98, LP-99, HEUR-65

### LP-106 · An "Optimal" LP misses a row by far more than HiGHS reports · Unexplored

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (T-01a2a1b4), from the review of the rebased LP-65, on a question of the coordinator
- **Cross-examined by:** none recorded
- **Mechanism:** If rows are nearly parallel, the basis is nearly singular, and the point that simplex returns can miss a row of the model by far more than the tolerance. HiGHS still reports no violation, because its own row values are not the values of the rows at that point. That last step is read from the numbers; the code wasn't traced. A repair would compute the rows again from the point in extended precision before it says "Optimal", and correct the point or say "Unknown". Also called: the row miss.
- **Evidence:** 43,000 drawn LPs with 2 to 5 rows and columns, most with nearly parallel rows, read in exact arithmetic. "Optimal" with a row missed by more than 0.001: at default options 67 on `c07a972b9` and 46 on released 1.16.1, all 46 among the 67; with presolve off 85 on each, 82 of them the same. *Why the fork has 21 more at default options:* on 9 of them presolve of 1.16.1 drops a nearly parallel row that the fork keeps, on 10 it says "Infeasible", and on 2 both keep as many rows. With presolve off 1.16.1 has the miss on 18 of the 21. The size of the terms isn't the cause: the smallest case has terms of 2e5, and `3-3786` misses a row with terms of 1.4e10 by 26.5 on both builds. Its answer is also 14% worse than the optimum (`bank/open/wrong-false-optimal-ae9436d3`). *Two faults of the fork alone,* found on the same LPs, where 1.16.1 is right: `3-2390` and `5-7905` end "Infeasible" at default options, and each has an exactly feasible point (`bank/open/wrong-false-infeasible-0a1c2516` and `wrong-false-infeasible-8a5366da`). The cause of `3-2390`: the aggregator leaves a row of terms near 1e-10, presolve drops two of them, and `relaxRowForTerm` returns at once for an LP, so nothing counts them; in a MIP it does. `5-7905` is not traced. Over all 43,000, false "Infeasible": 21 on the fork, 1484 on 1.16.1. *How near real models come:* on the LP relaxations of the 69 development files, with presolve on and off, the worst miss is 9.4e-8 on both builds, within the tolerance of 1e-7, and the largest term is 4.3e8. *MIPs:* on 15,000 drawn MIPs at default gaps no answer of the fork misses a row by more than the tolerance and rounding, and one of 1.16.1 does.
  *Answers that the kernel-off head gives up:* `5dc034073` differs from the kernel-on head `a517f077c` in few answers. Of the 294 known hard rows, `chain` with presolve off ends "Unknown". Of the 15,000 drawn MIPs at default gaps, 13-36 is lost with presolve on, and 11-4763, 12-82, 12-4574 and 13-4871 with presolve off. One is gained, and no changed answer is wrong. The kernel setting causes this: the older head `c07a972b9` with `mip_node_lp_kernel` off ends "Unknown" on the same six, and right or within the tolerance with it on. 1.16.1 has the right answer for `chain`. At the settings where the head loses the other five, it says "Infeasible" for three that have a solution or have one within the tolerance, and ends "Optimal" on 13-36 and 13-4871. The models and the ends of all three builds are in [`experiments/lp-row-miss/kernel-off`](../lp-row-miss/kernel-off).
- **Decision:** Waits until after the freeze (the coordinator, 2026-12-26): 1.16.1 shares the row miss, and none of the 69 files reaches it. The two false "Infeasible" wait as well: they are pure LPs, the run to protect is of MIPs, and on the relaxations of the 69 files the fork agrees with 1.16.1 on every objective.
- **Reopen if:** The freeze is over, or an LP from an application ends "Optimal" with a row missed. Trace first where simplex gets the row values from. For `3-2390` start with `relaxRowForTerm` in `HPresolve.cpp`: without the test `mipsolver == nullptr` in its first line that model is right, and the false "Infeasible" go from 21 to 17 with no answer lost on the 43,000. No unit case, gate or path was run on that trial. A limit on the rounding allowed for a row isn't enough in the refinement of the rebased LP-65: it lost 36 or 37 of 15,000 MIP answers, against 24 without it.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), models, tools and tables in [`experiments/lp-row-miss`](../lp-row-miss), LP-65

### LP-107 · Cheaper ratio tests, refactorisations and scaling in the node LP kernel, on the same path · Active

- **Theme:** LP kernel
- **Proposed by:** Opus 5.6 (next-wave node LP kernel thread), after a profile of the kernel by source line
- **Cross-examined by:** T-01a2a528 (Opus 5.6) read the four commits and found three differences in bits. All are repaired, each with a unit case, and it passed the result on both heads. T-01a2a1b4 (Opus 5.6) compared 9.6 million calls of the old and the new kernel and found one difference, the sign of a NaN
- **Mechanism:** Four changes. (1) The dual ratio test first looks for one small group of candidates, with a step that only shrinks. If a second group may follow, or if the last test took many candidates, the old test runs. (2) Nonzeros are packed into lists without branches, and the test for tiny values works on the bits. (3) A refactorisation finds its columns and the misplaced variables without branches that can't be foreseen. (4) The powers of two that scale an LP come from the bits of a double, not from `frexp` and `ldexp`. Also called: `firstGroup`, `fewTaken`, `notTiny`, `listMisplaced`, `nearestPower`.
- **Evidence:** `b5c549557` on `89466b0f9` with the kernel on, `983c4a801` on `8dad52042` with it off, seed 0. [The lines](../node-lp-same-path/RULE-LP-107.md) were with the coordinator before any count, and **all are met**. Instructions at 1 thread on the 19 long files: **0.9832 in the mean (line 0.990) and 0.9781 pooled**, from 0.953 (n7-3) to 1.000. On the other 50 files 0.9924 pooled. No file of the 69 is above 1.0005 (line 1.010). Status, bounds, nodes and LP iterations are identical on 69 of 69 files at 1 and at 8 threads, on both heads.
  A test build ran the old code beside the new one: no bit differs in 7.5 million ratio tests, 4.0 billion dual values, 5.1 billion tests for tiny values, 171,822 refactorisations and 46 million scales.
  `speedup` against `89466b0f9`, alone on b5: "no difference shown" in all three batteries, `bench` 0.9998, `corpus-bench` 0.9993, `long-bench` 0.995 from one pair. So no time is claimed.
- **Decision:** Active: all lines are met and the reviewers passed it. The coordinator decides whether it joins the freeze build. The claim is the instruction count.
- **Reopen if:** Not closed. It leaves the head if a path differs on another processor. LPs with values beyond 1e150 can take another path, only through (1).
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-23ed-77fb-b06c-22767a07c758), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [review](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), [second review](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), LP-98, LP-99, LP-105
