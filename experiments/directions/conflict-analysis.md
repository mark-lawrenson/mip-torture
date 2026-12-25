# Conflict analysis

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### CON-01 · Sync the conflict weight between workers at 8 threads · Landed

- **Theme:** Conflict analysis
- **Proposed by:** Neon (algorithm briefs)
- **Cross-examined by:** a second Neon thread counted it; Fable 5.2 combined it with T1; Opus 5.6 is landing the pair
- **Mechanism:** The global `conflict_weight` stays at 1.0 with 8 threads, so old conflict scores never decay in branching. The fix replays the workers' conflict count in `flushPseudoCost`. Also called: A1, Brief A1, conflict_weight sync.
- **Evidence:** 8 threads, count only. Alone, 57 runs on 19 files, seeds 0-2: LP iterations 0.9602, pooled 0.9021, nodes 0.9570; 1-thread runs are identical. With T1 (CON-04), seeds 0-5, discarded work counted, intervals by file: 0.946 (0.897 to 0.997) on 17 files and 0.961 (0.920 to 1.003) without noswot; 0.955 (0.910 to 1.003) on all 19. neos-885086, left out of the 17, is 0.825 on seeds 0-2, 1.420 on seeds 3-5 and 1.082 on all six.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, in one commit with CON-04, [`42fa6e3a2`](https://github.com/mark-lawrenson/HiGHS/commit/42fa6e3a27af9087bc7c8c9dcd37facb9b4579d6). The pair has no timing of its own; the verdict is that of the whole stack (MEAS-01). It was qualified on correctness as `8432df2c4` on `78a55e767`. light, wide, light-t8 and wide-t8 pass on it; the 30-minute gate and corpus passed on `998f9a520`, the same change on `cc9d0efb8`. Its paths equal master's at 1 thread (38 pairs) and those of `998f9a520` at 8 threads (57 pairs).
- **Reopen if:** Conflict scores lose their use at 8 threads again. CON-32 tried the opposite, each worker with its own scores, and is killed.
- **Links:** [brief](https://ampcode.com/threads/T-01a2954f-8f60-74aa-9cd1-afa79354d4bf), [count](https://ampcode.com/threads/T-01a296ee-e0bf-7574-b29e-84079b6ca2cf), [Fable](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3), [landing](https://ampcode.com/threads/T-01a29a61-db1b-75b2-84b4-372d444dd757)

### CON-02 · Cheap recursive minimization of learned clauses · Parked

- **Theme:** Conflict analysis
- **Proposed by:** Neon (gap hunt against COPT and Gurobi)
- **Cross-examined by:** Opus 5.6 counted the possible shortening before building it
- **Mechanism:** Remove literals from a learned conflict when the remaining ones already imply them, as SAT solvers do. Shorter conflicts propagate more often. The cheap version looks only at reason rows of 12 nonzeros or fewer. Also called: N5, recursive 1-UIP minimization, clause minimization.
- **Evidence:** Shadow count on one seed. The full version shortens conflicts by 21.5% on average, by at least 15% on 13 of 18 files, and by up to 60.5% on mine-90-10. The cheap version gives 19.9%. Built (`948dc1fdd` on `cc9d0efb8`) and solved on 18 long files, seeds 0-5, 8 threads: wall 0.989 (0.884 to 1.071), LP iterations 0.955 (0.826 to 1.053). Without neos-885086 they read 1.034 and 1.016. It costs about 0.21% of CPU, 1.03% at worst.
- **Decision:** Parked by its line, written before the runs: wall at most 0.97 and one interval below 1.00. The small gain comes from one file, so it gets no dedicated timing. The gates were not run.
- **Reopen if:** Conflict propagation becomes a much larger share of CPU, or new seeds show a gain without neos-885086. Rebase it and run the gates first. The other half of N5 is dead (CON-18).
- **Links:** [count and build](https://ampcode.com/threads/T-01a29a54-8a46-7079-9d19-92a6de0b34cc), [brief](https://ampcode.com/threads/T-01a2987f-fd4c-739a-90ea-619fc8dccb09)

### CON-03 · Size the conflict pool by the model · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Neon (gap hunt against COPT and Gurobi)
- **Cross-examined by:** the coordinator noted that it interacts with A1 and T1; Opus 5.6 screens it
- **Mechanism:** Replace the fixed conflict pool limit of 10,000 with one that scales with the model. On most of the 19 long files that means a smaller pool. Also called: N3, model-sized conflict pools.
- **Evidence:** 19 long files, seed 0, 8 threads: LP iterations (count) 1.007 (0.998 to 1.020), 1.008 without its best file, and 13 of 19 files unchanged. Master ends above the new limit on 12 files. The largest losses are neos-1430701 (1.09, pool 9,658 down to 1,330) and noswot (1.08, 9,716 down to 4,592). A first run was void: presolve replaces the global pool with one fixed at 10,000 (`HPresolve.cpp:1317`), which the brief had missed. The nearest earlier test, a fixed limit of 2,500, also changed almost nothing (CON-11).
- **Decision:** Killed on seed 0, as its line said: LP iterations at most 0.96, and at most 1.00 without the best file. The count can't show propagation CPU, which was not measured.
- **Reopen if:** Conflict propagation becomes a large share of CPU. A1 and T1 don't make it one: about 3% of CPU with and without them, on the six files where their pool peaks highest (seeds 3-5, `cc9d0efb8`). The pool does pass its soft limit of 10,000, up to 51,527 on master, because conflicts newer than 5 syncs always stay.
- **Links:** [screen](https://ampcode.com/threads/T-01a29a58-0e6e-727e-b997-06f445998c6d), [brief](https://ampcode.com/threads/T-01a29873-ff21-767f-9ece-dd1dccd3ddba)

### CON-04 · Apply the workers' buffered conflict age resets · Landed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.5 (conflict pool worker) as C1; Fable 5.2 proposed it again as T1
- **Cross-examined by:** Opus 5.5 retested it on other files; Opus 5.6 is landing it with A1
- **Mechanism:** While the parallel lock is on, `resetAge` only sets a flag, and `performAging` applies the flag only with `thread_safe` true, which no caller passed. Conflicts that prune in parallel search therefore still age out. Also called: C1, T1, G1, `performAging(true)`.
- **Evidence:** C1 alone, 8 threads. First screen, 29 long and 3 energy files: nodes 0.998, LP iterations 1.002, time 0.993. Retest, 15 files, seeds 0-2: time 0.990, with 13 files on an identical path. With A1 (CON-01), discarded work counted: LP iterations 0.946 (0.897 to 0.997) on 17 files, 0.955 (0.910 to 1.003) on all 19. No newer figure for T1 alone was found.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, in one commit with CON-01, [`42fa6e3a2`](https://github.com/mark-lawrenson/HiGHS/commit/42fa6e3a27af9087bc7c8c9dcd37facb9b4579d6). As C1 alone it had missed a time line of 0.97. The pair's result does not show that this half helps by itself.
- **Reopen if:** Its share has to be known. A count with A1 alone against A1 and T1 on the same seeds would settle it.
- **Links:** [ledger L85](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L85), [ledger L143](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L143), [C1](https://ampcode.com/threads/T-01a29362-8be3-748d-bbda-170cce0282f8), [T1](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3), [landing](https://ampcode.com/threads/T-01a29a61-db1b-75b2-84b4-372d444dd757)

### CON-05 · Conflict rows with general integers · Parked

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.5 (conflict pool worker)
- **Cross-examined by:** Sol 6.1 took it over, and the probe was found to use stale row indices
- **Mechanism:** Learn conflict rows that keep general integer columns, and count how many later nodes they would prune. Also called: C5.
- **Evidence:** Log-only count, stopped at 66 of 78 runs over 26 models. Nodes pruned: 1.034% pooled and 0.354% by the same worker. mkc1 (9.92%) and noswot (2.52%) reach 2%. The earlier partial figure of 0.96% is invalid: the probe's rows survived presolve restarts with old column indices (neos-3703351-marne seed 1: 8,100 columns when built, 2,247 current).
- **Decision:** Parked without a verdict because the run was stopped. As it stood, two files reached 2% where the line needs three.
- **Reopen if:** The last 12 runs are finished with the repaired probe under the unchanged lines, or CON-16's general-integer coverage is pursued.
- **Links:** [ledger L28](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L28), [Sol](https://ampcode.com/threads/T-01a294cd-9eab-7725-a639-c415b3f1c13b), [Opus](https://ampcode.com/threads/T-01a29362-8be3-748d-bbda-170cce0282f8)

### CON-06 · Stop aging the global conflict pool more than once per sync · Parked

- **Theme:** Conflict analysis
- **Proposed by:** Neon (algorithm briefs)
- **Cross-examined by:** a second Neon thread counted it
- **Mechanism:** At 8 threads the global conflict pool is aged repeatedly for the same step, so conflicts expire too soon. Skipping the duplicate aging keeps them longer. Also called: A3, Brief A3, duplicate global conflict-pool aging.
- **Evidence:** Counted only together with A1 (CON-01), 8 threads: LP iterations 0.9358, pooled 0.8611, nodes 0.9242. A1 alone reads 0.9602 and 0.9021 pooled.
- **Decision:** Parked: the pool is no longer bounded in this form, so it needs a limit before it can land. T1 (CON-04) was taken as the bounded alternative, at about 1% worse. A3 was never counted alone.
- **Reopen if:** The A1 and T1 pair lands or fails, or model-sized pools (CON-03) supply a safe limit.
- **Links:** [count](https://ampcode.com/threads/T-01a296ee-e0bf-7574-b29e-84079b6ca2cf), [brief](https://ampcode.com/threads/T-01a2954f-8f60-74aa-9cd1-afa79354d4bf)

### CON-07 · Pseudo-Boolean conflict worker for binary models · Parked

- **Theme:** Conflict analysis
- **Proposed by:** Fable 5.2 (literature pick 9)
- **Cross-examined by:** Opus 5.6 (dual-bound thread) counted what a stronger prover than we would build first gets done
- **Mechanism:** Give one thread to a pseudo-Boolean solver that learns conflicts on pure binary models and shares them with the tree search.
- **Evidence:** CP-SAT 9.15 stood in for the worker (520-2): pure-integer models, the objective held below the optimum, so that "infeasible" is the whole proof, 60 s, seed 0, one server. Of the 19 pool files that HiGHS doesn't finish in 60 s with the optimum given, one worker without an LP, which is the nearest to this idea, proves **none**. One worker with a full LP proves neos16 in 0.03 s, without a single conflict: presolve reads eight all-different sets from its order binaries, and 28 cuts do the rest. One core-guided worker proves neos-1324574 and neos-1330346, in 35 and 45 s; they come from one modeller. Eight workers prove those three. None of the seven models called infeasible is so at the optimum. On the 19 files with costs that HiGHS does finish, the worker without an LP is ahead on four; three of them are trivial, since no point can have a value below 0. A free race, the faster of the two on each file, reads 0.785 of HiGHS's time over 38 files, on cores that differ, and most of it comes from those three and chromaticindex32-8. The proposal had expected at most 1.025x (speedup, higher is better). rococoC11-011100, banned since 2026-12-25, is one of the 19 that HiGHS doesn't finish. No worker proves it, so 18 files give the same counts.
- **Decision:** Not killed and not worth a brief, by the line set before the runs: a brief needed 5 of the 19 for the worker without an LP, a kill fewer than 3 for eight workers. What is proved is done by an LP with all-different sets or by core-guided bounds, not by learned pseudo-Boolean rows.
- **Reopen if:** Two permitted files from other sources need a tree and hold what the three proved files hold: sets of jobs whose order binaries make their starts all different, or a cost that counts the edges of a connected subgraph. The zero savings of CON-16 should be read first.
- **Links:** [literature list](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64), [count](https://ampcode.com/threads/T-01a2a317-02fa-7364-8192-72beef1a01f9), CON-16, CUT-39

### CON-08 · Skip buffered-reset flags when the pool was not locked · Landed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.5 (conflict pool worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Aging walked the buffered-reset flags even when no parallel lock had been held. Now it skips them. The search path is unchanged. Also called: C2, small wins batch 9.
- **Evidence:** Instructions inside `HighsConflictPool::` fell from 838.4M to 480.7M (0.5734). Whole-solve instructions are 0.99986 on the retired set and 0.99754 on noswot. Identity held on 95 of 95.
- **Decision:** Landed as an identical-path item on the subsystem rule. The whole-solve effect is under the whole-solve bar.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L109](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L109), [`e2e69331c`](https://github.com/mark-lawrenson/HiGHS/commit/e2e69331c41d64c8a680f6c47a01cef4597c3efa), [thread](https://ampcode.com/threads/T-01a29362-8be3-748d-bbda-170cce0282f8)

### CON-09 · Conflict watches in per-column arrays, with prefetch · Landed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.5 (propagation and conflicts climb)
- **Cross-examined by:** none recorded
- **Mechanism:** Each column bound keeps its watched literals in an array instead of a linked list, and propagation fetches the next conflicts ahead of time. The commit also makes activity updates read each nonzero once. Order and search path are unchanged.
- **Evidence:** The thread reports `long-bench` "faster" at 0.9075 (0.869 to 0.940) in one round, 1 thread, for the whole commit.
- **Decision:** Landed on master as `5a7662f1a`. It has no ledger row. The thread's own commit, `9be0d7444`, has the same message on another base; the two diffs were not compared. The share of the watch arrays alone was not found.
- **Reopen if:** Not needed; landed. CON-13 and CON-15 tried to go further.
- **Links:** [`5a7662f1a`](https://github.com/mark-lawrenson/HiGHS/commit/5a7662f1a22e1d2aec29a9c90a83d6e5857b44ff), [thread](https://ampcode.com/threads/T-01a261bb-df45-73e9-b470-a13ffbaeca72)

### CON-10 · Find the first two inactive conflict literals in order · Landed

- **Theme:** Conflict analysis
- **Proposed by:** Astra 6.3 (conflict propagation scans climb)
- **Cross-examined by:** none recorded
- **Mechanism:** When a conflict is propagated, each scan stops at the next inactive literal and uses it directly, with the same watch order. It also prefetches conflicts whose first literals cross a cache line.
- **Evidence:** The thread calls the improvement by itself modest. Its figures were not recovered.
- **Decision:** Landed on master as `8c8e62a83`, with no ledger row found.
- **Reopen if:** Not needed; landed.
- **Links:** [`8c8e62a83`](https://github.com/mark-lawrenson/HiGHS/commit/8c8e62a83679c369cd338572be384c5352cf2758), [thread](https://ampcode.com/threads/T-01a268fb-295d-717e-9c63-1c2719d20d65)

### CON-11 · Smaller conflict pool, soft limit 2500 · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.5 (conflict pool worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Lower the pool's soft limit from 10000 to 2500, so that propagation visits fewer stored conflicts. Also called: C3.
- **Evidence:** 29 long files at 8 threads: nodes 1.010, LP iterations 1.012, time 1.001.
- **Decision:** Failed the line of time under 0.99. This rejects one smaller fixed size. It does not test a larger pool or one sized by the model, which is CON-03.
- **Reopen if:** Conflict propagation becomes a large share of CPU on a class of models, so that a smaller pool has something to save.
- **Links:** [ledger L86](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L86), [thread](https://ampcode.com/threads/T-01a29362-8be3-748d-bbda-170cce0282f8)

### CON-12 · Sync only conflicts that fired in their worker · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.5 (conflict pool worker)
- **Cross-examined by:** none recorded
- **Mechanism:** At a sync, copy into the global pool only the conflicts that propagated something in the worker that learned them, so the shared pool holds fewer useless ones. Also called: C4.
- **Evidence:** 29 long files at 8 threads, alone and with C1 (CON-04): time 1.000 and 0.999, nodes 1.056 and 1.051.
- **Decision:** Rejected: no time saved, and more nodes. The extra nodes suggest that conflicts which never fired at home still help other workers.
- **Reopen if:** A different filter is proposed that a count shows does not drop conflicts other workers use.
- **Links:** [ledger L101](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L101), [thread](https://ampcode.com/threads/T-01a29362-8be3-748d-bbda-170cce0282f8)

### CON-13 · Compact conflict watch lists sooner · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.5 (propagation worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Remove dead entries from the conflict watch lists earlier, so that propagation walks shorter lists. The search path stays the same.
- **Evidence:** Four settings were tried. Every one adds watch instructions, from +1.2% to +13% on mas76.
- **Decision:** Rejected: compacting costs more than the shorter lists save. With C1, C4 and CON-15, the ledger later closed the whole conflict-watch line of work.
- **Reopen if:** A profile shows dead watch entries dominating propagation on some family.
- **Links:** [ledger L93](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L93), [thread](https://ampcode.com/threads/T-01a2932c-3d29-74be-be91-2df61a1c5d2f)

### CON-14 · Stop worker global domains watching the global conflict pool · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.5 (propagation worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Each worker's global domain keeps watch lists for the global conflict pool. They looked like duplicate work that could be dropped.
- **Evidence:** Read from the code: every local domain copies these watch lists when it resets. No timing is recorded.
- **Decision:** Disproved: the lists are the template for the local domains and not waste.
- **Reopen if:** Local domains stop being copied from the worker's global domain.
- **Links:** [ledger L93](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L93), [thread](https://ampcode.com/threads/T-01a2932c-3d29-74be-be91-2df61a1c5d2f)

### CON-15 · Drop conflict watches that never fire locally · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.5 (propagation worker)
- **Cross-examined by:** none recorded
- **Mechanism:** In a worker's domain, stop watching conflicts that have never propagated there. Also called: Propagation item 3, the watch rule.
- **Evidence:** 8 threads. Watch work is 7.9% of CPU on noswot and 6.2% on mine-90-10, and 82 to 99% of local watch work is on conflicts that never fire locally. But local domains are copied again from the worker's template every 23 to 130 node installs, so dropped watches return. The best simulated trade saves about 2.4% of CPU on noswot and 1.6% on mine-90-10, and loses 6 to 9% of local firings.
- **Decision:** It passed its first kill line, then was not built because the saving is below what a timed comparison resolves.
- **Reopen if:** Local domains stop being copied from the template so often, or watch work is a much larger share on a new family.
- **Links:** [ledger L112](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L112), [thread](https://ampcode.com/threads/T-01a2932c-3d29-74be-be91-2df61a1c5d2f)

### CON-16 · Cut-based conflict resolution through a model row · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Astra 6.3 (gap list 8)
- **Cross-examined by:** Sol 6.1 built the probe
- **Mechanism:** Resolve a conflict by combining it with one global model row that caused it, as pseudo-Boolean solvers do, instead of only collecting bound changes. The probe covers binary rows with exact fractional replay. Also called: gap list 8, cut-conflict probe.
- **Evidence:** 36 fresh draws at 3 seeds. A sibling LP was reached on 1 of 36 (cap6000), and 0 of its 328 LP iterations were avoided. Immediate global sharing avoided 0 of 8,193 iterations on 4 of 36.
- **Decision:** Exposure times saving is 0%, under the 2% line. This rejects the binary form only.
- **Reopen if:** Someone tests the general-integer form. It would add 80% of main-tree model reason-row visits, which are 13.8% of all reason visits, and the ledger names that as the evidence for reopening.
- **Links:** [ledger L171](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L171), [report](https://ampcode.com/artifacts/cut-conflict-probe-0f6c1e2f-a94e-4c1e-993a-2aa17a650aa5?version=1), [probe](https://ampcode.com/threads/T-01a291d1-ead3-70fb-89d8-24957dd2aede), [gap list](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### CON-17 · Selective rapid learning · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Astra 6.3 (gap list 2)
- **Cross-examined by:** Sol 6.1 built the probe and repaired it to follow the conflicts
- **Mechanism:** Run short bursts of search without LPs, up to 256 conflicts, on degenerate trees with infeasible leaves, and keep the conflicts they learn. Also called: gap list 2, conflict bursts.
- **Evidence:** 219 fresh draws at 3 seeds; 5 triggered, in 4 families. LP iterations before any burst cost: +1.0% on drayage-25-23, +11.3% on noswot, -2.0% on neos18, and +0.7% and 0% on app1-1. Validation on 100 tiny models passed.
- **Decision:** Rejected: no family saves 10%. The ledger says this rejects the implementation and not the idea in general.
- **Reopen if:** A different trigger or burst reaches many more families, and a count shows the learned conflicts cut LP iterations.
- **Links:** [ledger L172](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L172), [probe](https://ampcode.com/threads/T-01a291d1-b1b7-71ac-8bd9-d61d4c67d1ff), [gap list](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### CON-18 · Rescue conflict analyses aborted by infinite global bounds · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Neon (gap hunt against COPT and Gurobi)
- **Cross-examined by:** Opus 5.6 counted how often the abort happens
- **Mechanism:** The brief claimed that conflict analysis often gives up because a global bound is infinite, and that repairing this would yield more conflicts. Also called: N5 global-infinity aborts, the first half of N5.
- **Evidence:** 0 such aborts on all 18 files, over 62,266 dual proofs, 35,591 LP conflict analyses and 1.54M bound explanations.
- **Decision:** Disproved: the event does not happen on these files, so there is nothing to repair. The minimization half of N5 lives on as CON-02.
- **Reopen if:** A model family with many unbounded columns shows such aborts in a count.
- **Links:** [count](https://ampcode.com/threads/T-01a29a54-8a46-7079-9d19-92a6de0b34cc), [brief](https://ampcode.com/threads/T-01a2987f-fd4c-739a-90ea-619fc8dccb09)

### CON-19 · Keep expired conflicts for later reuse · Killed

- **Theme:** Conflict analysis
- **Proposed by:** not recorded; it ran in an Astra 6.3 thread
- **Cross-examined by:** none recorded
- **Mechanism:** Keep conflicts that aged out of the pool and check whether they would still prune nodes before their LPs are solved. Also called: M10.
- **Evidence:** 14 models, 44,565 sampled node LP calls. Expired conflicts could directly remove an estimated 0.047% of whole-solve CPU on average. Possible bound improvements touched 2.89%, concentrated on two models.
- **Decision:** Killed: the ceiling is far too small. It never got a ledger row.
- **Reopen if:** Pool overflow (CON-03) proves to lose conflicts that matter. This count says that, on these models, it does not.
- **Links:** [thread](https://ampcode.com/threads/T-01a27795-5f43-74fe-8d51-f30e3ec2eb9f)

### CON-20 · Faster allocation of conflicts in the pool · Killed

- **Theme:** Conflict analysis
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Speed up `allocateConflict`, the routine that finds room for a new conflict. Also called: P14.
- **Evidence:** The routine is at most 0.13% of instructions.
- **Decision:** Closed: too small to matter even if it cost nothing.
- **Reopen if:** A profile shows a much larger share, for example after much larger pools.
- **Links:** [ledger L86](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L86)

### CON-21 · Separate learned conflicts as LP cuts · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.6 (conflict, propagation and clique audit)
- **Cross-examined by:** none recorded
- **Mechanism:** A learned conflict over binaries says that its literals can't all hold, which is also a linear row. HiGHS only propagates it. At each separation round, offer the conflicts that the LP point breaks to the cut pool. Close to CON-16, which resolves conflicts through a row but adds no cut from the stored ones. Also called: CP_SEP, conflict separation.
- **Evidence:** Worker's figures, probe on `2ce5c51e0`. Reach, plain runs of 40 s on seed 0: the LP point breaks a conflict in at least 10% of rounds on 18 of 29 files with a tree. LP iterations, 1 thread, heuristics off, gap 1e-4, 16 files: 0.954 (0.871 to 1.046) on seeds 0-3, 0.988 without enlight8. The arm was picked on seed 0; seeds 1-3 alone read 1.024 (0.941 to 1.115). At 8 threads on seed 1, line written before the run (at most 0.95 with the upper end below 1.00): 0.981 (0.895 to 1.075), **missed**. The runs were meant to have the optimum and did not: `objective_bound` is reset for a MIP. They say nothing about the proof tree.
- **Decision:** Killed as built: the gain on seed 0 is gone on fresh seeds at 1 thread, and the 8-thread line is missed.
- **Reopen if:** A family with many short violated conflicts, as enlight8 has (0.57), turns up twice among permitted files, or a filter by length and violation is shown to pick the cuts that help.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0ed-5659-7256-b428-2af62b6f1a25)

### CON-22 · Keep the dual proof as the reason for reduced-cost fixings · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.6 (conflict, propagation and clique audit)
- **Cross-examined by:** none recorded
- **Mechanism:** Reduced-cost fixings in batches over 100, or on general integers, enter the domain with no reason, so conflict analysis stops at them. Store the dual proof once and explain each fixing from it when asked. The second form does so for every batch and stores no conflict for them. Also called: CP_RC, lazy reasons.
- **Evidence:** Worker's figures, probe on `2ce5c51e0`, 1 thread, heuristics off, gap 1e-4. The second form lowers the share of conflicts with an unexplained literal from 57% to 18% on ran12x21 and from 55% to 33% on rout, but only from 39% to 35% on neos-1430701. LP iterations, 16 files: 0.969 (0.901 to 1.043) on seeds 0-3, and 1.055 (0.977 to 1.139) on seeds 1-3 alone, since it was picked on seed 0. The first form, ten files, seed 0: 0.979 (0.872 to 1.099). At 8 threads on seed 1, same line: 1.049 (0.919 to 1.198), **missed**. The runs were meant to have the optimum and did not: `objective_bound` is reset for a MIP. They say nothing about the proof tree. Its "Reopen if" asked for a source of the unexplained literals that is cheap to explain. There is one: reduced-cost fixings of degenerate basic columns, whose coefficient in the batch's proof is zero. They sit in 86% of the conflicts of ran12x21, 82% of ran13x13, 79% of g200x740, 78% of aflow40b, 75% of aflow30a and 56% of rout, against 0% to 15% for the kind CON-22 explained. Each was given its own proof, from the tableau row that `computeBasicDegenerateDuals` computes and drops. LP iterations 1.038 (0.893 to 1.281) on 7 files, seeds 0 to 2; with dead literals resolved as well 0.977 (0.758 to 1.240).
- **Decision:** Killed as built: no gain on fresh seeds at 1 thread, and the 8-thread line is missed. Killed again. The line for a second set of seeds was 0.95. The conflicts keep 43 to 53 literals either way.
- **Reopen if:** Conflicts become short on these models, for example because the proof itself uses few branchings.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0ed-5659-7256-b428-2af62b6f1a25), [SCIP comparison](https://ampcode.com/threads/T-01a2a21b-55b5-7716-916d-cbb651c747bf)

### CON-23 · Keep conflicts through a restart · Parked

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.6 (conflict, propagation and clique audit)
- **Cross-examined by:** none recorded
- **Mechanism:** Presolve replaces the conflict pool at every restart, so all learned conflicts are lost. Translate those over binaries to original columns and put back the ones whose columns survive. Close to TREE-29, which keeps the tree. Also called: CP_KEEP.
- **Evidence:** Worker's figures, probe on `2ce5c51e0`. 6 of 29 files with a tree restart inside it in plain runs of 40 s, seed 0, and misc07 drops 19,606 conflicts. LP iterations on pigeon-10, ic97_tension and misc07, seeds 0-2, 1 thread, heuristics off, gap 1e-4: 0.991 (0.738 to 1.330). By file 0.91, 1.13 and 0.95. misc07 restarted inside the tree on one of the three seeds. The runs were meant to have the optimum and did not: `objective_bound` is reset for a MIP. They say nothing about the proof tree.
- **Decision:** Parked. Three files can't show a gain or rule one out, and no line was set before the runs.
- **Reopen if:** Someone counts it on every permitted file that restarts inside the tree, with a line set first.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0ed-5659-7256-b428-2af62b6f1a25)

### CON-24 · Four small policies for conflicts and propagation · Parked

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.6 (conflict, propagation and clique audit)
- **Cross-examined by:** none recorded
- **Mechanism:** (a) Put learned conflicts of two binary literals in the clique table. (b) Drop conflicts longer than 15% of the columns, close to the length limit SCIP uses. (c) Explain bound changes with literals from shallow depths first. (d) Accept a new continuous bound that gains 5% of the range, where HiGHS asks for 30%. Also called: CP_CLQ2, CP_LEN, CP_ORDER, CP_CONT.
- **Evidence:** Worker's figures, probe on `2ce5c51e0`, LP iterations, 1 thread, heuristics off, gap 1e-4. (a) 0.991 (0.945 to 1.041), ten files, seed 0. (b) 1.007 (0.952 to 1.065), 15 files. (c) 1.058 (0.829 to 1.351), 15 files. (d) 1.068 (0.866 to 1.316), 16 files. (b) to (d) have seed 0 on all files and seed 1 on ten. pigeon-10 seed 1 reached the 90 s limit under (c) and (d) and counts with the iterations it had. The runs were meant to have the optimum and did not: `objective_bound` is reset for a MIP. They say nothing about the proof tree.
- **Decision:** Parked: none shows a gain, and no line was set before the runs. The intervals of (c) and (d) are too wide to rule one out.
- **Reopen if:** A count on fresh seeds, with a line set first, puts one of them at 0.95 or less.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0ed-5659-7256-b428-2af62b6f1a25)

### CON-25 · Count the workers' conflicts of a round as equally recent · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.6 (small-win batch); T-01a2a1cf-d1ba found it in the code on its own
- **Cross-examined by:** a reviewer of the same thread (Opus 5.6) read the code and found no wrong answer, no race and no dependence on timing
- **Mechanism:** The sync adds each worker's conflict scores to the global ones, one worker after the other, and lets all scores decay by that worker's conflicts first. So it decays the workers before it too. At 1.02 a conflict, 100 conflicts of the last worker leave 14% of the scores of the one before. Let the global scores decay by the conflicts of all workers, then add each worker's scores at full weight. Also called: equal recency.
- **Evidence:** On 17 long files (8 threads, one seed) the new scores come in effect from 0.633 times as many workers as with equal recency, from 0.34 (noswot) to 1.00 (air04). On the 2x head `8295a31e6`, with more conflicts a round, the same count reads 0.54 with the true conflicts of each worker (16 long files, seeds 5901 to 5903), which met the old "Reopen if" of 0.6. **The change was then built there and run (`db4253191`, `CSCORE=1`): LP iterations 0.984 (0.956 to 1.013), counted critical path 0.994 (0.972 to 1.016).** supportcase34, whose tree work is 3.39 times that of one thread, does 1.09 times as much with it.
- **Decision:** Killed twice. At the first count the line, set before the runs, was at most 0.6. `e9bef0aa4` works and takes the path of its switch. On the 2x head the lines, written after the switch was built and before its first run, were 0.96 for LP iterations and 0.97 for the path. Uneven recency is real and doesn't make the tree larger.
- **Reopen if:** Something shows that branching itself follows these scores wrongly at 8 threads, not only that they are uneven.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), [second count](https://ampcode.com/threads/T-01a2a528-d80b-7147-ac03-73c78a720d29), CON-04, CON-32, PAR-50

### CON-26 · Limit the depth of the recursion through implications · Landed

- **Theme:** Conflict analysis
- **Proposed by:** upstream issues #3709 and #3838; the repair is upstream's `7955a25ea` by Mark Turner, taken over with a test by [this thread](https://ampcode.com/threads/T-01a2a085-c940-77e7-8a82-450a195845cc) (Opus 5.6)
- **Cross-examined by:** the coordinator read the diff and the raw log
- **Mechanism:** Fixing a binary applies its implications inside the same call, and each of those can fix the next, so a long chain overflows the stack. Past a depth of 256 the implications now wait in a queue. Also called: stack overflow in `changeBound` and `addImplications`, implication chain.
- **Evidence:** A chain of N binaries (`tools/chain.py`): `bf89766c0` solves N = 40,000 and crashes at 60,000, 100,000 and 200,000, at 1 and 8 threads. With the repair all four end at the right optimum. 280,000 generated models without a changed answer and 19 long files with identical paths, at the node limits given under CUT-54. The generated families reach a depth of 4 against the limit of 256, so they never use the queue. With the limit forced to 1 and to 2 the same 280,000 models queued 48,236 and 722 implications and gave the same answers. In the second set (`ecb61fd1e` against `e758991d8`, job `354a-seven`) the chains end the same way, right on all four with the repair and crashing from 60,000 without it. Another 280,000 generated models and the 19 long files show no changed answer or path, as given under CUT-54.
- **Decision:** `ecb61fd1e` landed in the second set of PRE-11, with Mark Turner as its author. No speed is claimed.
- **Reopen if:** A path or an answer depends on the depth limit, or another recursion overflows the stack.
- **Links:** `VUB-CHAIN.md`, `vub/forced-depth.txt` in the thread's backup folder

### CON-27 · Explain a bound change only by a cut on its side · Landed

- **Theme:** Conflict analysis
- **Proposed by:** two threads that found the fault apart and wrote the same condition: Opus 5.6 (tree-size diagnosis), from a review of its cut prototype, and the small-win thread
- **Cross-examined by:** the coordinator (Opus 5.6) read the diff and found no fault
- **Mechanism:** A bound change remembers the cut it came from by the cut's slot in the pool. The cut can age out while the bound change still stands, and the next cut takes the slot. `explainBoundChangeLeq` then reads the new cut without asking whether it bounds the column on the same side, and can explain x >= 1 by x + z <= 1. The conflict learned from that can cut off feasible points. The repair refuses such a cut. A cut on the right side that implies the bound is still accepted, even if it is not the one that moved the bound, because every cut in the pool is valid. Two neighbours need no test. Only lower sides of model rows reach `explainBoundChangeGeq`, and a model row keeps its index. The index of a stored conflict can be reused too, but `explainBoundChangeConflict` accepts one only if the negation of its entry on that column implies the bound change and every other entry held before that change. Also called: conflict slot, reused cut slot, `mip-conflict-reason-in-reused-cut-slot`.
- **Evidence:** Upstream 1.16.1 has the same lines. The unit case builds the state by hand, and without the repair HiGHS learns a conflict there that cuts off a feasible point. No real solve is known to go wrong. On one small model the small-win thread counted 1,628 explanations by a cut: 2 used a reused slot, and neither was accepted. Paths against the build without it on the 19 long files, seed 0, are identical at 1 and at 8 threads (38 of 38).
- **Decision:** `e758991d8` landed in the second set of PRE-11. A correctness repair: no speed is claimed.
- **Reopen if:** a wrong answer is traced to a conflict whose reason is a cut that had left the pool.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), [small-win thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46)

### CON-28 · Learn a conflict when repropagation prunes a node · Active

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.6 (small-win batch)
- **Cross-examined by:** a reviewer of the same thread found that it meets reused cut slots more often than the base does, so it needs the fix for reused cut slots ([thread](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c))
- **Mechanism:** When the search backtracks, it propagates the parent again, because conflicts learnt since may make it infeasible. Such a prune wasn't analysed for a conflict. Analyse it.
- **Evidence:** A count: 5.2% of the leaves on 17 long files (8 threads, one seed), most on neos-3703351-marne (36%). **On 27 files with 32 runs each at 8 threads, LP iterations read 0.984 (0.954 to 1.016) and the counted critical path 0.984 (0.965 to 1.002), no file flagged (rules R7 and R7d).** **Six repairs and TREE-61 together read 0.917 (0.832 to 1.010) in LP iterations on 29 files and seeds that none of them had seen, no file flagged (rule R9).**
- **Decision:** `428987913`, and `bcacd0c47` on the next 2x stack. It met its count line (3%), its line in R7 and, with the others, the line of R9. **On that stack the set reads 0.881 (0.816 to 0.951) in LP iterations, on 19 long files and seeds 1301 to 1320, no file flagged (rule R10, see CUT-56).** **With the kernel off, as `master` has it, the nine commits of part B read 0.872 (0.813 to 0.934) on the same files at seeds 1501 to 1510 (rule R15).** The whole interval had to be below 1.00, so they stay together. They land only after a timed test with more parts. No speedup of the set is claimed.
- **Reopen if:** Not applicable while active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), CON-22

### CON-29 · Propagate the objective again when the cutoff improves · Killed

- **Theme:** Conflict analysis
- **Proposed by:** two hunters of Opus 5.6 (small-win batch), each on its own
- **Cross-examined by:** a reviewer of the same thread (Opus 5.6) read the code and found no wrong answer, no race and no dependence on timing
- **Mechanism:** The objective counts as propagated until a bound changes. A better cutoff changes no bound, so it isn't propagated through the objective before something else happens.
- **Evidence:** On none of 17 long files (8 threads, one seed) would propagating the objective have tightened a bound of the global domain after an improving solution: the reduced costs of the root had done it already.
- **Decision:** Killed at the count: the line was 3 of the 17 files.
- **Reopen if:** Root reduced-cost fixing is weakened or taken out, or models without a root LP bound matter.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46)

### CON-30 · Resolve conflict literals that can never fire · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.6 (SCIP comparison), from SCIP's `isBoundchgUseless`
- **Cross-examined by:** none recorded
- **Mechanism:** `HighsConflictPool::addConflictCut` stores a continuous literal `x <= b` as `x <= b - 1e-6`. If b is the column's lower bound, as after closing an arc, no node can satisfy it, so the conflict never prunes or fixes anything. SCIP always resolves such a bound into its reason, here `y <= 0`. Also called: dead literals, `HIGHS_CONFLICT=1`.
- **Evidence:** Share of the conflicts that can prune: ran13x13 49%, ran12x21 47%, aflow30a 29%, aflow40b 26%, rout 23%, g200x740 16%, mc7 12%, at most 2% on 12 others; h50x2450 and nexp-50-20-1-1 have 2 conflicts each and are left out. With the repair, LP iterations read 0.948 (0.778 to 1.139) on 7 files and seeds 0 to 2, and 0.979 (0.864 to 1.137) on the four files with most dead conflicts and fresh seeds 3 to 12. No file is flagged. Files without dead literals keep the stack's path.
- **Decision:** Killed. It missed the count line (half the conflicts on two of three files: 49%, 52% and 30% with literals that only sleep), so it can't join a small-wins batch either, although it is below 1.00 on fresh seeds with nothing flagged. The interval can't show a gain of a few percent. No gates were run.
- **Reopen if:** A set of fixed-charge files with many dead conflicts turns up, or the small-wins owner registers a new count line on seeds not used here (0 to 12).
- **Links:** [thread](https://ampcode.com/threads/T-01a2a21b-55b5-7716-916d-cbb651c747bf), [report](https://ampcode.com/artifacts/scip-comparison-report-d7fdfb4e-08b3-4ee4-ac05-70708024c0ab), CON-02, CON-22

### CON-31 · A clause-learning search without LPs beside the root · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.6 (root-to-proof thread)
- **Cross-examined by:** the coordinator (Opus 5.6) set conditions when 194 of the 441 runs had finished and one had been read, and rescored the result from the raw rows. The conditions: one calibration for the two clocks, the files that chose the settings left out, and the line met in both readings of the clock
- **Mechanism:** Three of the seven threads that idle during the root each run a search that never solves an LP of the whole model. It branches, propagates the rows, learns a clause from each conflict, jumps back and restarts, as a SAT solver does. The first one to finish ends the solve. Also called: `RP_CDCL`, `RpCdcl.h`, LP-free search.
- **Evidence:** 49 permitted files that the search had never seen, six seeds, 4 counted seconds a run. It closes lectsched-2 on all six seeds and decomp1 on three; the fork solves both at one node. Over 144 files the counted critical path reads 0.953 on seeds 0 to 2 and 0.975 on seeds 3 to 5. With the optimum as its cutoff it closes the same two files and no third, so it lacks the proofs, not only the solutions. On the development files it had read 0.943, with four files at half the path or less. Seven of those files chose its settings, and without them it reads 0.971 with one file. **Without the files banned since 2026-12-25:** 47 files, because all 12 runs on rococoC11-011100 and toll-like ended at the limit, as did the 6 with the optimum. The two closed files stay. All four banned files are among the 144 and count as 1, so 140 files read 0.952 and 0.974 (by arithmetic, not from the rows).
- **Decision:** Killed. The line was at most 0.97, and at least three files from two model families at half the path or less, on both triples of seeds. The better triple has two such files and the worse has one.
- **Reopen if:** Three permitted files from two sources turn up that take the fork more than 100 nodes and that a search without LPs closes in a few seconds, with settings chosen on other files. chromaticindex32-8, enlight8, railway_8_1_0 and neos18 don't count, because they chose the settings here.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a480-4bd0-74c6-a109-7fdfcd5d7a40), [diagnosis](https://ampcode.com/artifacts/root-to-proof-diagnosis-43b4ddde-a468-4fd7-8aa1-1c43cce551b5), CON-07, CON-17, PAR-67

### CON-32 · Let each worker branch by its own conflict scores · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.6 (8-thread coordinator thread), for the Space's request of 2026-12-24
- **Cross-examined by:** nobody outside the thread yet
- **Mechanism:** At each sync a worker gets the conflict scores of all workers in place of its own. One thread always branches by its own last conflicts. Let a worker keep its scores through a sync. Pseudocosts, inferences and cutoffs are shared as today. Also called: own scores, `CSCORE=2`, `db4253191`.
- **Evidence:** 8 threads on `8295a31e6`, zero gaps, 16 long files, seeds 5901 to 5903: **LP iterations 0.993 (0.944 to 1.045), counted critical path 0.996 (0.958 to 1.035).** Files lie between 0.79 (mine-90-10) and 1.12 (neos-1430701) in LP iterations. supportcase34, whose tree work is 3.39 times that of one thread, does 1.15 times as much with it.
- **Decision:** Killed at its count. The lines, written after the switch was built and before its first run, were 0.96 for LP iterations and 0.97 for the path.
- **Reopen if:** Workers keep subtrees of their own for many rounds, so that their conflicts really differ.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d80b-7147-ac03-73c78a720d29), CON-25, PAR-50

### CON-33 · Full conflict learning for stalled solves · Killed

- **Theme:** Conflict analysis
- **Proposed by:** Opus 5.6 (hard-model thread), tested by a subagent of the thread
- **Cross-examined by:** nobody outside the thread
- **Mechanism:** Would the learning that HiGHS lacks end stalled solves: cut-based resolution, other dual proofs, no limit on length, restarts after conflicts? SCIP has all of it.
- **Evidence:** SCIP 10.0 with everything on, 1 thread, seed 0, the optimum as cutoff, about 60 s of processor time, 12 stalled permitted files. **It ends none and halves no gap.** Its gap is within 0.02 of HiGHS's on eight of the 12, smaller on neos-3660371-kurow (0.793 against 0.863), neos-631517 (0.228 against 0.258, where it learned nothing) and iis-glass-cov (0.224 against 0.333, and 0.196 without learning), larger on neos-1324574. With HiGHS's own learning off, the bound after 9 s is the same on 6 of 11 files, better on 3 and worse on 2.
- **Decision:** Killed for this purpose. A conflict closes nodes, and a flat bound rises only when every node at its level is closed.
- **Reopen if:** SCIP with learning ends, or halves the gap of, three stalled files from two sources where SCIP without it doesn't.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), CON-07, CON-16, CON-31, TREE-76
