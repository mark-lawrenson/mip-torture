# Cuts

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### CUT-01 · Root cut-round stopping rule · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6, from a lead in the N4 screen
- **Cross-examined by:** the Opus 5.6 oracle found a small gain for a milder setting at 1 thread
- **Mechanism:** HiGHS stops the root cut loop after a few stalled rounds and after a round budget. Letting the loop run longer may close more of the root gap and shrink the tree. Also called: stall rounds, rounds factor, root rounds.
- **Evidence:** In the lead, stalled rounds allowed went from 3 to 20 and the rounds factor from 2 to 1000. Root gap closed rose by 6.13 points on average over 16 files. One file, mkc1, gave 61.7 of its own; without it the mean is about 2.4. Whole solves, 19 long files, seeds 0-2, 8 threads, wall over master: stall 20 reads 1.087 (0.964 to 1.227), factor 1000 reads 1.030 (0.960 to 1.105), both 1.287 (1.104 to 1.502). Nodes fall about 10% with stall and with both, but LP iterations per node rise 8% and 15%, and root time rises 1.30 and 2.32 times. Root gap misled: mkc1 and mod011 gained the most and read 1.62 and 2.56 with both. A milder setting, stall 6 and factor 4, was tried only at 1 thread with heuristics off (the optimum was not given, though the runs were first described so, see MEAS-10): nodes 0.87, LP iterations 0.92 (one standard error 0.87 to 0.98), time 0.94 on 12 files and 45 pairs, seeds 1-4. LP by seed 0.85, 0.84, 0.91, 1.09; rmatr100-p5 loses at 1.25. Added to a quarter strong-branching budget on seeds 5-6 it changed LP iterations by 0.996 (13 files), which is weak evidence against it. The root stall limit also applies inside sub-MIPs, so runs with heuristics off could not show that cost. The 8-thread test of that setting, seeds 3-5, 19 long files: wall 1.071 (0.960 to 1.196), 1.095 without mc7, LP iterations 1.087 (0.941 to 1.254), root time 1.243. The same setting again on 135 permitted files, seeds 0-2, 8 threads, against the 2x head `8295a31e6` as it is: 1.038 (1.003 to 1.074) of the counted critical path, 1.067 on the 19 long files, and LP iterations 0.995 (0.922 to 1.080). It brings six of the 54 files that need more than 100 nodes under 100: blend2, drayage-25-32, enlight8, mc7, n2seq36f and neos-555884. But 57 of the 107 files with a cut loop take a longer path and only 24 a shorter one. Choosing between this setting and the default for each file reads 0.993 (0.967 to 1.015) on the seed left out.
- **Decision:** Killed. None of the four settings met the line written before its runs: wall at most 0.97, at most 0.99 without the best file, LP iterations (count) at most 1.00 and no extra time-outs. The milder setting was the last test: its plan closes the idea to other settings and to a variant limited to the main root. It shows no gain, and its interval does not prove a loss. Why the 1-thread test looked better is not known. No stopping rule was built. The count on 135 files agrees. The shorter loop is CUT-69.
- **Reopen if:** Root cut rounds become much cheaper.
- **Links:** [screen](https://ampcode.com/threads/T-01a29a71-b48b-75ac-8bf6-0b459b96496a), [lead](https://ampcode.com/threads/T-01a29a54-8a46-7079-9d19-92a6de0b34cc), [count](https://ampcode.com/threads/T-01a2a480-4bd0-74c6-a109-7fdfcd5d7a40), CUT-69

### CUT-02 · Looser root parallelism limit, maxpar 0.85 · Killed

- **Theme:** Cuts
- **Proposed by:** Neon (gap hunt against commercial solvers)
- **Cross-examined by:** Opus 5.5 checked the brief; Opus 5.6 screens it
- **Mechanism:** At the root, cut selection rejects a cut that is too parallel to one already chosen, at a fixed limit of 0.1. A limit of 0.85 at the root would admit more strong cuts. Also called: N1, maxpar, root orthogonality.
- **Evidence:** The check found that 88% of efficacious candidates are rejected at 0.1, and that 62% would pass at 0.85. 19 long files, 8 threads, LP iterations over base (count): 1.172 on seed 0 and 1.156 on seed 1, together 1.164 (1.02 to 1.35), and 1.192 without mine-166-5. neos-3703351-marne reads 2.61 and g200x740 1.96 over the two seeds.
- **Decision:** Killed by its early-drop rule, written before the seeds: seed 2 would have needed 0.653 to reach 0.96. An older, milder form, maxpar 0.3, also failed its line (CUT-24).
- **Reopen if:** Extra root cuts become much cheaper to carry in the LP. More admitted cuts alone don't help.
- **Links:** [screen](https://ampcode.com/threads/T-01a29a58-0e6e-727e-b997-06f445998c6d), [brief](https://ampcode.com/threads/T-01a29873-ff21-767f-9ece-dd1dccd3ddba), [check of the brief](https://ampcode.com/threads/T-01a2987f-c654-75ae-aad5-312696b170bc)

### CUT-03 · Hybrid root cut score · Killed

- **Theme:** Cuts
- **Proposed by:** Neon (gap hunt against commercial solvers)
- **Cross-examined by:** Opus 5.5 checked the brief; Opus 5.6 screens it
- **Mechanism:** Rank root cuts by a mix of efficacy, objective parallelism, distance to the incumbent and integer support, instead of the present score that divides by the number of active nonzeros. Also called: N1 hybrid score, commercial cut selection.
- **Evidence:** 19 long files, 8 threads, LP iterations over base (count): 1.023, 0.916 and 1.302 on seeds 0, 1 and 2. neos-885086 reads 2.21 and 0.16 on the first two and hits the 1,500 s limit on seed 2, at 18 times base's iterations. Seeds 0-2 together: 1.054 (0.95 to 1.17) on the 56 pairs both finished, 1.119 with the time-out counted at the work it had done.
- **Decision:** Killed: it misses both parts of its line, 0.96 overall and 1.00 without the best file. The gain on seed 1 was one file and did not repeat.
- **Reopen if:** A different score, fixed in advance, holds on neos-885086 over several seeds.
- **Links:** [screen](https://ampcode.com/threads/T-01a29a58-0e6e-727e-b997-06f445998c6d), [brief](https://ampcode.com/threads/T-01a29873-ff21-767f-9ece-dd1dccd3ddba), [check of the brief](https://ampcode.com/threads/T-01a2987f-c654-75ae-aad5-312696b170bc)

### CUT-04 · Age LP cuts by how much they bloat the LP · Killed

- **Theme:** Cuts
- **Proposed by:** Neon (gap hunt against commercial solvers)
- **Cross-examined by:** Opus 5.6 screens it
- **Mechanism:** Remove idle cut rows from the LP sooner when the cuts have made the LP much larger than the original model, and later when they have not. The aim is cheaper LPs without losing useful cuts. Also called: N1 LP cut aging, bloat-adaptive aging.
- **Evidence:** 19 long files, 8 threads, LP iterations over base (count): 1.061 on seed 0 and 1.027 (0.934 to 1.154) on seed 1, together 1.044, and 1.058 without n7-3. ran12x21 reads 1.72 and g200x740 1.44 over the two seeds.
- **Decision:** Killed by its early-drop rule, written before the seeds: seed 2 would have needed 0.812, below 0.85, to reach 0.96. The nearest earlier trials also failed: fixed cut-pool ages of 15 and 60 (CUT-24), and leaving idle cut rows out of node LPs (CUT-25).
- **Reopen if:** A model class shows LPs bloated by cuts where dropping rows saves time and not only rows.
- **Links:** [screen](https://ampcode.com/threads/T-01a29a58-0e6e-727e-b997-06f445998c6d), [brief](https://ampcode.com/threads/T-01a29873-ff21-767f-9ece-dd1dccd3ddba)

### CUT-05 · Gated fixed-charge network cuts · Landed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (literature pick 1)
- **Cross-examined by:** Opus 5.5 built and measured it; Fable 5.2 reopened it; Opus 5.6 added the gate
- **Mechanism:** Find a fixed-charge network in the model and separate directed cut-set cuts by max flow. The gate keeps the separator only if half of the tested nodes are violated and half of the fractional columns lie on arcs. Also called: `HighsNetworkCutSeparator`, cut-set long shot, Pick 1.
- **Evidence:** First form: ran13x13 over 13 seeds at 1.171 (0.92 to 1.49) in time against a cap of 1.10. Gated form, six seeds, LP iterations (count): mc7 0.308 (0.126 to 0.752), g200x740 0.713 (0.519 to 0.980), the other 17 files identical; 19 files 0.919, 0.990 without mc7.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`506902c6c`](https://github.com/mark-lawrenson/HiGHS/commit/506902c6c6b29fc84b23c7f3a46abf12daa72983) and [`7e39568af`](https://github.com/mark-lawrenson/HiGHS/commit/7e39568af222e9a2b8cbd21dcccc941ef2c8b0a6). It has no timing against `master`; the verdict is that of the whole stack (MEAS-01). A cut now needs a demand above ten times the feasibility tolerance summed over what it aggregates. With demands of 2e-6 and 2e-5, 11 of 32 answers are still worse than master's and 11 are better; all are `numerical.tolerance-gain`, as master's are. A registered check on generated network models read 0.803 (0.712 to 0.905) on the 35 models where the gate opened, but failed one point: on 9 of 105 runs the gate shut again after a restart.
- **Reopen if:** A figure for it alone is wanted. That needs more independent network families.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L96), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L201), [gated form](https://ampcode.com/threads/T-01a29aa5-9d51-7627-841d-0070042640e6), [re-examination](https://ampcode.com/threads/T-01a29a72-45aa-7724-b853-0763f42f7ec9), [first build](https://ampcode.com/threads/T-01a29328-315d-724c-98a8-1bb6492ffc58), [literature oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64)

### CUT-06 · Tableau node budget for cut aggregation · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.5 (Track C)
- **Cross-examined by:** rerun as part of a combined patch, and rebased for dedicated timing
- **Mechanism:** Limit how many rows the tableau separator tries at nodes, because most tries there give no cut. The c4 form applies the limit only while under 2% of node tableau cuts enter an LP. Also called: Track C, c3, c4, reject hopeless node cut aggregations.
- **Evidence:** On the development panel c3 read 0.923 and c4 0.925. On `long-bench` they read 0.9561 and 0.9852 in time, no difference shown. neos-1456979 is 1.65 times slower every time. Exact rejection without a budget can save at most 0.2%.
- **Decision:** Held as a component, not accepted. The rebased form is combined with probing undo (PRE-05) and presolve scaling (PRE-06), and waits for dedicated timing.
- **Reopen if:** The cause of the neos-1456979 loss is found, or the combined patch gets its fixed-round timing.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L49), [parked list](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L315), [Track C](https://ampcode.com/threads/T-01a27c21-7ac4-762a-8ccc-161683a22b22)

### CUT-07 · Node separation on or off, from paired shadow subtrees · Killed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** compared with Track 3's separate knockout choice; a second Fable 5.2 review asked for the rerun
- **Mechanism:** At sampled nodes, solve the same subtree twice for 2 s of CPU, with and without node separation, and keep the cheaper setting for that model. Also called: Brief 13, shadow subtrees.
- **Evidence:** Clean rerun on the fixed build, 10 allowed long models, seeds 0-2, 8 threads, 90 runs, all on the plain path. With shadows held to a tenth of each run's core-seconds, the rule (off at a CPU ratio of 1.05 or more) disagrees with the whole-run choice on 5 of 10 models, against a line of more than 2, and ran12x21 wrongly reads off at every seed. No margin from 1.00 to 1.15 passes both lines. The control, with separation on in both children, reads 0.967 to 1.019. Without the cap the rule disagrees on 2 of 10, but the shadows then cost 0.51 of core-seconds. ran13x13 reads 0.683 uncapped, the reverse of its whole runs. The first run, on a build that may have started pairs from the wrong node, disagreed on 8 of 10.
- **Decision:** Killed at step 1; the 8 refill files were not run. A tenth of the work buys only 1 to 7 pairs a run on five models, and the first pairs of ran12x21 point the wrong way. This rejects paired 2 s shadows at that budget, not the per-model prize. The whole-run reference comes from an older build (`9eba405c1`) and was not measured again. The Opus 5.6 oracle's runs also show the better mode changing between seeds on mkc1 and neos-1430701.
- **Reopen if:** A paired estimate gets the same answer from about a fifth of the CPU of these shadows, and something explains ran13x13's reversal. A new margin alone is not enough.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L140), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L141), [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54), [rerun](https://ampcode.com/threads/T-01a29b08-3b17-7498-bc6d-662653749ba6), [review](https://ampcode.com/threads/T-01a29a72-45aa-7724-b853-0763f42f7ec9)

### CUT-08 · Price of node cuts as a share of tree CPU · Parked

- **Theme:** Cuts
- **Proposed by:** not recorded
- **Cross-examined by:** Sol 6.1 (Cuts worker) repeated the count and kept both readings
- **Mechanism:** A count, not a change: how much of tree CPU goes into separation at nodes, and how much dearer each LP iteration becomes with cuts. It decides whether cheaper node cuts are worth building. Also called: cut node price, node-price count.
- **Evidence:** Ten clean pairs give 18.83% of tree CPU without the LP re-solves and 27.38% with them. The iteration-price ratio of mod011 moved from 1.14201 to 1.19388 in a repeat with the same counts, across the 1.15 line.
- **Decision:** Held. The original line, a quarter of the tree, did not say whether re-solves count or how files are pooled, so neither reading may close it afterwards. No solver change is authorised from this count.
- **Reopen if:** The scope is fixed in writing first and the count is repeated on a quiet machine.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L34), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L26), [Cuts worker](https://ampcode.com/threads/T-01a294cc-6c72-73a0-ab8e-ea78e6b3f2ab)

### CUT-09 · Path separator off at nodes · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.5 (Track 3 worker)
- **Cross-examined by:** Opus 5.6 screened it on the old line and timed the separator
- **Mechanism:** Switch off only the path separator at nodes and keep the others, as was done for mod-k cuts. It would help if path cuts cost more than they save on some models. Also called: `nopath`, no-path arm, `mip_path_separation_at_nodes`.
- **Evidence:** 8 threads, seeds 0-2, on `d372ab9ff`. CPU time with the separator over CPU time without it: mod011 1.011 (1.148, 0.906, 0.994), qiu 1.186 (1.218, 1.269, 1.079), rmatr100-p5 1.023 (1.044, 1.009, 1.017). All answers agree. On rmatr100-p5 nodes and LP iterations are the same with and without it. On mod011 LP iterations rise 13% without it. The separator takes 7.1% of node time and 6.1% of solve CPU, pooled over the 19 long files at seed 0. It is over 10% of solve CPU on aflow40b, n7-3, qiu, ran12x21 and ran13x13. The first rule fixed in advance was tried in TREE-67: path separator off, at the root and at nodes, when no continuous column is left after presolve. LP iterations 1.205 (0.979 to 1.483) on 44 files in 39 families, seeds 3 and 4, 1 thread, 30 s, unfinished runs charged up to the first time they reach the larger final gap; 1.102 (0.924 to 1.315) by the script's older rule. Off on dense models (30 or more nonzeros a row) reads 1.291 (98.33% interval 0.817 to 2.041) on 21 files in 15 families. Neither meets the "Reopen if". Off at nodes alone was not tried.
- **Decision:** Killed on its old line: under 1.08 on 2 of the 3 files. The 19-file step did not run. If node calls cost nothing and the path stayed the same, CPU over the 19 files would read 0.929. The line was close to the ceiling on two files: the direct saving alone could give at most about 1.08 on mod011 and 1.04 on rmatr100-p5.
- **Reopen if:** A rule fixed in advance can tell where node path cuts do nothing, or removing them is shown to shrink LP work as well. A cheaper separator with the same cuts is a different idea: CUT-36.
- **Links:** [screen](https://ampcode.com/threads/T-01a29a62-261a-72cf-9ac9-113c657b7895), [Track 3](https://ampcode.com/threads/T-01a29036-f585-74bf-97a5-7c147d28c983), [successor](https://ampcode.com/threads/T-01a294ca-f752-7582-807f-a02a4623c119), [settings screen](https://ampcode.com/threads/T-01a2a037-a0cf-73f0-b254-a2fb82295ede)

### CUT-10 · Skip mod-k cuts at nodes · Landed

- **Theme:** Cuts
- **Proposed by:** Opus 5.5 (Track 3 worker)
- **Cross-examined by:** none recorded
- **Mechanism:** At nodes, mod-k cuts almost never move the bound, so the separator is skipped there. Also called: Track 3, `mip_separation_by_yield`.
- **Evidence:** Time against the fork before it: 1 thread `bench` 1.0016, `corpus-bench` 0.9985, `long-bench` 0.9723 (0.71 to 1.23); 8 threads 1.0055, 1.0152, 1.0352 (0.91 to 1.21). `light` 80,473 and `wide` 8,762 cases, 0 failures.
- **Decision:** Landed as an option, on by default. Every battery said "no difference shown", so it was accepted as not slower, not as a proven speedup.
- **Reopen if:** Not needed; landed. A model family whose node bounds move on mod-k cuts would argue for switching it off.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L220), [`771fd6c`](https://github.com/mark-lawrenson/HiGHS/commit/771fd6c68d745192bb62c8108c19dfa67eec2bbb), [Track 3](https://ampcode.com/threads/T-01a29036-f585-74bf-97a5-7c147d28c983)

### CUT-11 · Small wins, cut items · Landed

- **Theme:** Cuts
- **Proposed by:** Opus 5.5 (Cut kernels worker)
- **Cross-examined by:** the small-wins integrator repeated identity and gates
- **Mechanism:** Same path, less work. LP aggregation and untransform call `termIsZero` only for values small enough to be zero, and aggregation collects a row's first touches in scratch. Also called: batch 6, cuts trio.
- **Evidence:** Identical on 95 of 95 MIP runs. Instructions on the 12-file set 0.98919 for the whole batch, about −0.49% of it from the cuts trio.
- **Decision:** Landed on identity and instruction counts, without a claim about time. The other half of the batch is an interior point item.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L94), [`f6c62ec00`](https://github.com/mark-lawrenson/HiGHS/commit/f6c62ec001deda406944d0283a4ca8690853fe18), [Cut kernels](https://ampcode.com/threads/T-01a2932c-4e63-761c-9643-e6c8b2ed3c0b)

### CUT-12 · Sync cuts that have already left a worker's LP · Killed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (tree gap hunt)
- **Cross-examined by:** none recorded
- **Mechanism:** Also send cuts to the global pool that a worker found and then dropped before the sync. Also called: G6.
- **Evidence:** LP iterations 1.006, measured against the G5 arm (CUT-29) and not against master, at 8 threads.
- **Decision:** Closed: nothing on top of an idea that itself failed.
- **Reopen if:** Dropped cuts are shown to be violated again at other workers' nodes.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3)

### CUT-13 · Age the cut pool once per separation round · Killed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (tree gap hunt)
- **Cross-examined by:** none recorded
- **Mechanism:** Change when cuts in the pool grow older, so that ageing follows separation rounds. Also called: G4.
- **Evidence:** LP iterations 1.036 with one worker. The thread text read here gives no file or seed count.
- **Decision:** Closed as a loss before any 8-worker run was found.
- **Reopen if:** The cut pool rules are redesigned in the Cuts theme.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3)

### CUT-14 · Switch node separation off per model from an online signal · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.5 (Track 3 worker)
- **Cross-examined by:** the Analyst thread rescored the 116 knockout logs
- **Mechanism:** Watch the gap closed per round, or separation's share of LP iterations early in the run (`frac`), and turn node separation off where it does not pay. Also called: Track 3 probe 2, adaptive node separation.
- **Evidence:** 8 threads, 600 s. Separation off everywhere is 1.227 times slower over 35 models; the better mode per model in hindsight is 0.880 on 23 long models. The `frac` rule read 0.942 in sample and 0.980 on seed 2 against a line of 0.95, and neos5 lost at 1.49 against 1.25.
- **Decision:** Killed out of sample. This rejects these signals, not the per-model prize. Track 3 ended with CUT-10. Later oracle runs support it: on mkc1 and neos-1430701 the better mode changes with the seed.
- **Reopen if:** A signal separates losers from gainers on unseen seeds. CUT-07 tried paired shadow subtrees and failed too. The yield of a tree's first ten nodes was tested as CUT-58, killed.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L76), [Track 3](https://ampcode.com/threads/T-01a29036-f585-74bf-97a5-7c147d28c983), [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4)

### CUT-15 · Pooled rule that switches tableau cuts off at nodes · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.5 (Track 3 worker)
- **Cross-examined by:** timed again on dedicated hardware
- **Mechanism:** Sample tableau separation at nodes, pool the results over workers, and switch it off where it does not pay. Also called: pooled tableau rule.
- **Evidence:** 8 threads, 23 long models, 3 seeds: 1.002 over 69 pairs, and 0.965 on the five switched-off models against a line of 0.95. 1 thread: 0.948 on the quiet panel, then 0.9985 (0.8954 to 1.1306) on 9 pairs in the dedicated `speedup`.
- **Decision:** Killed at 8 threads by its line. The 1-thread form was closed because it cannot move the 8-thread target; the 1-thread question itself is not resolved.
- **Reopen if:** 1-thread speed becomes a goal, or tableau separation takes a much larger share of 8-thread CPU.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L221), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L197), [Track 3](https://ampcode.com/threads/T-01a29036-f585-74bf-97a5-7c147d28c983)

### CUT-16 · Incremental path separation · Killed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (literature oracle, pick 3)
- **Cross-examined by:** Opus 5.5 (Track 3) made the count
- **Mechanism:** Skip a start row of the path separator when none of its inputs changed since the last call and that call added no cut. Also called: gap #3.
- **Evidence:** 23 long models, seed 0. 1 thread: 31% of start rows can be skipped, but only 1.6% of path start-row time, against a 30% kill rule; the check itself costs 5.6%. 8 threads: 37% of rows, 2.1% of time, check 5.9%.
- **Decision:** Killed at the count; nothing was built. The time is in the rows that change. It also cannot be exact, because skipping a row shifts the random stream.
- **Reopen if:** The random stream is made independent per row and the expensive rows turn out to repeat.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L222), [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64), [Track 3](https://ampcode.com/threads/T-01a29036-f585-74bf-97a5-7c147d28c983)

### CUT-17 · Local cuts from node bounds, and disjunctive cuts · Killed

- **Theme:** Cuts
- **Proposed by:** not recorded; Astra 6.3 proposed the earlier subtree form, M20
- **Cross-examined by:** Opus 5.5 (Track 2) built both forms after M20 had failed
- **Mechanism:** Separate with the node's tighter bounds, so that cuts hold only in that subtree, or derive cuts from strong-branching duals. Also called: Track 2, `mip_local_cuts`, M20.
- **Evidence:** Local cuts, 1 thread, 23 long models, 5 seeds: time 0.960, LP iterations 0.965, nodes 0.952, inside the seed noise. Disjunctive cuts cover 7.5% of the tree by weight (rule 10%) and close 0.3% of the node gap (rule 10%). M20 counted a net −0.162% on 14 models.
- **Decision:** Killed. Locality adds 1.06 times per LP iteration over global cuts at the same node, which is too little.
- **Reopen if:** Another change needs local rows in the LP, so that their cost is already paid.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L207), [Track 2](https://ampcode.com/threads/T-01a29036-da68-734e-bb12-2dccf04e86de), [M20](https://ampcode.com/threads/T-01a277f8-7b41-7482-8f3f-9b3759213249)

### CUT-18 · Rank-1 cuts from several bases · Killed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (literature oracle)
- **Cross-examined by:** Opus 5.5 (Track 3) tested it
- **Mechanism:** Collect rank-1 Gomory mixed-integer cuts from many LP bases and add them at the root, to lift the first bound without high-rank cuts. Also called: Track 3 pick #6, multi-basis cuts.
- **Evidence:** Proof mode, 8 threads, 5 seeds, nodes with cuts over plain: qiu 1.19, mine-90-10 1.47, seymour1 1.66, mine-166-5 0.78; 1.23 over the four against a line of 0.75. Time is 1.9 to 3.3 times worse on every model.
- **Decision:** Killed. The rows lift the first LP bound but crowd out HiGHS's own cuts and grow the tree.
- **Reopen if:** Cut selection can choose between these rows and HiGHS's own, instead of taking them as fixed model rows.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L194), [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64), [Track 3](https://ampcode.com/threads/T-01a29036-f585-74bf-97a5-7c147d28c983)

### CUT-19 · Multi-row path aggregation as in SCIP · Killed

- **Theme:** Cuts
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Combine several rows better before cut generation, since SCIP wins some models on tree size.
- **Evidence:** Scoped only: 23 long models, 80 runs against SCIP 10.1.0. The oracle lift is 2.3% of solve time, and −3.8% after seed noise. Adding all of SCIP's aggregation cuts to HiGHS is 12.1% slower. SCIP 10.1.0's root with and without its aggregation separator, 91 discovery files in 71 families, seeds 1 to 5 (AGG.md, sha256 4bd2de77): 17 families lose 5 points of root gap or more without it, each with its interval above zero, and none loses as much with it. Of the three files of the census, maxgasflow repeats (21.1) and air04 and core2536-691 read 0.0. The 25 files of those 17 families again with single rows only (`maxaggrsroot = 0`; AGG2.md, sha256 0c4861b1): combining rows is worth 5 points or more in 9 families, from 6.1 (mtest4ma) to 21.0 (a1c1s1). HiGHS's own root (one seed) is 5 points or more behind SCIP's in only two of them, maxgasflow (55.6 against 63.7) and aflow40b (60.6 against 65.7). Without toll-like, banned since 2026-12-25, the same 17 families remain, of 70 with 90 files.
- **Decision:** Killed at the scope (Opus 5.5). SCIP's cuts on these models come mostly from single rows, as HiGHS's do. The parked lead on `pg`, 0.38 in time, was seed and path noise in the next trial (CUT-20). The old "Reopen if" was met, and the cuts are real, but HiGHS already gets most of them with `HighsPathSeparator`. The line asked for three families where HiGHS is behind, so the entry stays Killed.
- **Reopen if:** A third family turns up where combining rows is worth 5 points to SCIP and HiGHS's root is 5 points behind over several seeds of both, or a trace shows which combined row HiGHS misses on maxgasflow and aflow40b.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L238), [scope](https://ampcode.com/threads/T-01a287ee-e345-700c-977e-4fe875cba108), [root tuning thread](https://ampcode.com/threads/T-01a2a037-a0cf-73f0-b254-a2fb82295ede)

### CUT-20 · Single-row cMIR cuts by SCIP's rule · Killed

- **Theme:** Cuts
- **Proposed by:** not recorded (roadmap track 4)
- **Cross-examined by:** tested on four seeds, which exposed the earlier leads as noise
- **Mechanism:** Choose the bound substitutions and the divisor of a mixed-integer rounding cut as SCIP 10.1.0 does.
- **Evidence:** Offline, root only, 28 long models, four seeds: SCIP's rule closes +0.79 points more root gap (per seed +1.75, +0.69, −0.55, +1.29), against a bar of 3. On 5.25 M identical rows HiGHS's rule gives the more efficacious cut 15,011 times to 2,860.
- **Decision:** Killed (Opus 5.5): below the bar, and a seed change alone moves a model by 2.4 to 4.2 points.
- **Reopen if:** The slack-row start, which lifts ns1830653 by 6 to 7 points, shows on more than one model.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L239), [trial](https://ampcode.com/threads/T-01a288e6-48f9-77ec-bdeb-44fa36aaca2f)

### CUT-21 · SCIP cut-class attribution · Killed

- **Theme:** Cuts
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Switch SCIP's cut families on and off to learn which family HiGHS lacks and should gain.
- **Evidence:** The best family is worth 2.7 points.
- **Decision:** Stopped by its own rule before any timing (Opus 5.5). It rejects copying a whole SCIP cut family on this model set.
- **Reopen if:** The model set changes, for example towards network design, where CUT-05 shows a missing family can matter.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [trial](https://ampcode.com/threads/T-01a27e34-8d55-760f-b5dc-ee999542b099)

### CUT-22 · Faster separation kernels and transform bound cache · Killed

- **Theme:** Cuts
- **Proposed by:** not recorded
- **Cross-examined by:** Sol 6.1 (Cuts worker) did the later instruction count
- **Mechanism:** Same cuts, less time: tighter loops in separation, or a cache of the bounds that the LP transform reads. Also called: separation kernels, cuts transform-bound cache.
- **Evidence:** Separation kernels are 0.9 to 2.4% of solve time. For the cache on qiu, 30 nodes at one thread, bound reads take 6.0044% of the transform's instructions, and at most 9.2086% on a generous attribution, against a 15% line.
- **Decision:** Killed at the counts; no cache was built. The small exact items that did pay are in CUT-11.
- **Reopen if:** A profile shows separation taking a much larger share of CPU.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L26), [Cuts worker](https://ampcode.com/threads/T-01a294cc-6c72-73a0-ab8e-ea78e6b3f2ab)

### CUT-23 · Store pool cuts as records · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.5 (Cut kernels worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Keep each cut's index and value side by side in the cut pool (array of structs), for fewer cache misses on the same path. Also called: P10, `sw-cuts-aos`.
- **Evidence:** Root only, 1 thread, 5 alternating repeats, identical paths. CPU geomean 0.9975 over 4 gas files against a line of 0.98 or less; best file gasprod2-1 at 0.9817. Controls qiu 1.0103 and mod011 1.0016.
- **Decision:** Killed by its line. It rejects this layout for these files.
- **Reopen if:** Cut pool scans take a much larger share of the profile.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L114), [Cut kernels](https://ampcode.com/threads/T-01a2932c-4e63-761c-9643-e6c8b2ed3c0b)

### CUT-24 · Cut pool score, parallelism 0.3 and pool age · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.5 (Tuning worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Try other constants in cut selection: score by efficacy, or by efficacy over the root of the active nonzeros, parallelism limit 0.3, and pool ages 15 and 60.
- **Evidence:** 29 long files, 2 seeds, 1 thread: the best setting reads 0.963 and wins on 16 of 29 files, against a line of 0.93 and 18 of 29. mine-90-10 is over 1.5 times slower under efficacy scoring.
- **Decision:** Killed by its line. It rejects these constants, not every change to selection.
- **Reopen if:** A new selection or ageing rule shows a gain at 8 threads. The related Neon screens (CUT-02, CUT-03, CUT-04) did not.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L100), [Tuning](https://ampcode.com/threads/T-01a2932d-20b4-7065-a60e-c159c655c670)

### CUT-25 · Leave idle cut rows out of node LPs · Killed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** the proposer itself rated it low before the count
- **Mechanism:** Cut rows with a zero dual (slack basic) carry no bound at the node, so drop them from the node LP to make each node cheaper. Also called: Brief 14, zero-dual rows, thin cut rows in dives.
- **Evidence:** 8 threads, 3 seeds, five files. Zero-dual rows are 0.43 to 0.84 of cut rows at the median node, so that line passes. A shadow LP without them saves a median 8.9% of wall per node against a line of 15%; only ran13x13 clears it, at 33.8%.
- **Decision:** Killed at its count, on the second line. The LP is only 41 to 87% of node wall time.
- **Reopen if:** Node time outside the LP falls, or the saving shows on more than one family.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L148), [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54)

### CUT-26 · Lazy precedence rows · Killed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (combinations and repairs oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Keep two-nonzero ordering rows in the model and in propagation, but out of the LP until a solution violates them. Also called: Brief 23.
- **Evidence:** 74 allowed files after presolve, 3 seeds. Such rows are 99.2% of mine-90-10 and 99.5% of mine-166-5, but 90.7 to 98.8% of them are tight at some optimal LP in a run (line 40%), and 60 to 63% at the median sampled LP (line 25%).
- **Decision:** Killed at the count; not built. Each node needs few rows, since 5 to 7% have a nonzero dual, but a run needs most of them.
- **Reopen if:** A model family has many ordering rows that stay slack for the whole run.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L123), [oracle](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54)

### CUT-27 · RENS and RINS copies age out cuts they never pinned · Killed

- **Theme:** Cuts
- **Proposed by:** Track 1 worker, from reading the code (model not recorded)
- **Cross-examined by:** a detector build and a positive control
- **Mechanism:** A suspected bug: the heuristics' copy of the LP might release cuts it never held, so that the pool deletes a cut another LP still uses. Also called: `heurlp` cut-pin claim.
- **Evidence:** The copies only call `removeObsoleteRows(false)`, which never notifies the pool. A detector that aborts on the fault found nothing on `light` 20,490, `wide` 2,151 and 50 corpus files at 1 and 2 threads. A control build with the fault aborts on 13 of 50.
- **Decision:** Refuted; there is nothing to fix. 8 threads were not checked directly.
- **Reopen if:** Someone lets the copies call `performAging` or `removeCuts()`.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L186)

### CUT-28 · Four-anchor RLT cuts at the root · Killed

- **Theme:** Cuts
- **Proposed by:** Astra 6.3 (big swings oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Multiply rows by four chosen binaries and their complements (reformulation-linearisation) and use the results as root cuts. Also called: RLT, root swings round two.
- **Evidence:** 15 files: a median lift of 0.48% of the residual gap on 9 of them, six runs hit their caps, and 0 of 55 roundings improved.
- **Decision:** Killed at the measurement; no separator was built. The same ledger row also covers a race of HiPO at the root and probing before queueing, which belong to other themes.
- **Reopen if:** A family with strong products of binaries shows a lift that is worth the added rows.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L206), [oracle](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### CUT-29 · Return stranded cuts to the worker's own pool · Killed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (tree and 8-thread gap hunt)
- **Cross-examined by:** the same thread repeated it on fresh seeds
- **Mechanism:** At 8 threads, a cut that leaves a worker's LP is lost to that worker. Give it back to the worker's own pool. Also called: T2, G5, stranded cuts.
- **Evidence:** LP iterations (count) at 8 threads: 0.975 on seeds 0-2, 1.030 on seeds 3-5, and 1.002 (0.961 to 1.045) on all six.
- **Decision:** Killed on fresh seeds; the first three seeds were noise. Two neighbours in the same hunt fell too: G4, cut-pool aging, at 1.036 with one worker, and G6, syncing cuts already dropped, at 1.006 against G5. The same change was built again on 2026-12-23 as PAR-56, on a newer base, and is read there.
- **Reopen if:** Cut sharing changes so that many more cuts are stranded.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3)

### CUT-30 · Keep the tighter of two duplicate pool cuts · Killed

- **Theme:** Cuts
- **Proposed by:** Neon
- **Cross-examined by:** none recorded
- **Mechanism:** The pool's duplicate check compares coefficients and ignores the right-hand side, so it may throw away a tighter copy of a cut it already holds. Also called: tighter-RHS drops, `isDuplicate`.
- **Evidence:** A root-only count on 19 allowed files found 82 strictly tighter cuts among about 260,000 duplicates.
- **Decision:** Killed by the count as noise. The fault is real but far too rare to matter for speed.
- **Reopen if:** Another change makes the separators produce the same row with different sides much more often.
- **Links:** [census](https://ampcode.com/threads/T-01a296ee-d251-718f-9d70-547374f0e78c)

### CUT-31 · Stall detector `+=` fix on its own · Killed

- **Theme:** Cuts
- **Proposed by:** Neon (part of brief N1)
- **Cross-examined by:** Opus 5.5 checked the claim
- **Mechanism:** The root loop's stall test keeps a running average direction, and one line assigns where it should add. The brief expected the slip to end the cut loop too early. Also called: N1 stall-detector fix.
- **Evidence:** The harmful case, a negative round, occurred in 0 of 587 rounds. The fix alone gave about +0.2 points of root gap, against a line of +2.5.
- **Decision:** Killed as a speedup on its own. The code slip may still be worth cleaning up. How long the loop should run is tested directly in CUT-01.
- **Reopen if:** Negative rounds appear on another model set.
- **Links:** [check](https://ampcode.com/threads/T-01a2987f-c654-75ae-aad5-312696b170bc), [brief](https://ampcode.com/threads/T-01a29873-ff21-767f-9ece-dd1dccd3ddba)

### CUT-32 · N4 separator repairs: GMI, Strong-CG, flow cover, mod-k, cover order · Killed

- **Theme:** Cuts
- **Proposed by:** Neon
- **Cross-examined by:** Opus 5.6 tested each part
- **Mechanism:** A bundle of repairs to HiGHS's separators: textbook GMI and Strong-CG rounding, flow covers, no early return in mod-k, another cover order, and a guard against basic values scaled away. Also called: N4 cut work.
- **Evidence:** 16 files, 1 seed, mean points of root gap: GMI +4.03, but on 3 files where 4 were needed; flow cover +1.52; mod-k −0.02; cover order −0.28; Strong-CG added nothing. Values were scaled away in 0 of 24,278 cases. A looser tableau filter raised LP iterations 55 to 62% on 3 of 4.
- **Decision:** Killed as written. The thread's lead on longer root rounds became CUT-01.
- **Reopen if:** GMI's gain shows on a fourth independent file and over more seeds.
- **Links:** [brief](https://ampcode.com/threads/T-01a2987f-fd4c-739a-90ea-619fc8dccb09), [test](https://ampcode.com/threads/T-01a29a54-8a46-7079-9d19-92a6de0b34cc)

### CUT-33 · Swap cuts within a root batch · Killed

- **Theme:** Cuts
- **Proposed by:** Astra 6.3 (performance oracle)
- **Cross-examined by:** a second Astra 6.3 thread ran the screen
- **Mechanism:** Root selection takes cuts in score order, so one early cut can block two cuts that fit together. Exchange it for that pair when the pair makes a stronger batch. Also called: M22, root cut batch swaps.
- **Evidence:** 14 development models: 5 of 380 batches (1.3%) had a qualifying exchange, and eleven models had none. Bound gain per LP iteration was +13.75% on aflow40b, −4.42% on g200x740 and −15.91% on timtab1.
- **Decision:** Killed at the shadow screen: too rare, with the gain on one model.
- **Reopen if:** Selection changes (CUT-02, CUT-03) leave many more near-equal candidates.
- **Links:** [screen](https://ampcode.com/threads/T-01a2781e-a38b-72f1-ac18-a74350d9b2c0)

### CUT-34 · Reuse shared row prefixes in the mod-k separator · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.5 (experiment backlog)
- **Cross-examined by:** none recorded
- **Mechanism:** Mod-k aggregations that start with the same rows could share the partial sum instead of building it again. Also called: mod-k partial-aggregate reuse.
- **Evidence:** 22 models: it could save at most 0.11% of CPU.
- **Decision:** Killed at the count; nothing was built. Mod-k separation at nodes has been off by default since CUT-10, so the possible saving is smaller still.
- **Reopen if:** Mod-k separation takes a visible share of CPU again.
- **Links:** [trial](https://ampcode.com/threads/T-01a27bbe-fe86-7775-9b97-43c8aa20bd6d)

### CUT-35 · Cut rounds inside a plunge · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the raw table
- **Mechanism:** HiGHS separates once when a worker takes a node from the queue, then plunges for up to 100 nodes. Separate again every 10 nodes without leaving the plunge. Close to CUT-07 and PAR-23.
- **Evidence:** 1 thread, heuristics off, 10 long files, seeds 0-1. The optimum was meant to be given and was not (see MEAS-10): these are ordinary searches with those heuristics off. Full round every 10 nodes: nodes 0.79, LP iterations 1.05, time 1.06. Every 30 nodes: 0.94, 1.10, 1.08. Cuts from the pool only: 0.91, 1.11, 1.02. Tried again on 2026-12-23 with saved bases mapped across the cut round, as "Reopen if" asks (prototype `ad1d696b2` on the stack `c61db4b3b`, not pushed). At most every 5 nodes and only where a node's bound is half way to the cutoff or further, optimum given with the right cutoff, 1 thread, seed 0, 20 files: LP iterations 0.820 (0.708 to 0.950), CPU 1.03 (0.90 to 1.17). At most every 10 nodes at any level, default search with 8 simulated workers, 7 files, seed 0: LP iterations 1.10 (0.82 to 1.48), CPU 1.33 (1.00 to 1.77), both lower bounds because one run with the cuts stopped at its limit. It saves LP iterations at one thread and no time. (Worker's figures, [tree-size diagnosis](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), not rescored.) neos-5075914-elvire, banned since 2026-12-25, is one of the 40 files of that trial. The notes don't say which 20 the figure takes: with elvire among them it becomes 0.814, otherwise it stays.
- **Decision:** Killed. The tree shrinks, but the extra LP work costs more. The probe replaced saved bases that a cut round made stale, which costs some of this.
- **Reopen if:** Bases saved higher in the plunge can be mapped across a cut round, as warm node installs do for queued nodes (LP-02), and that saves over 5% of LP iterations.
- **Links:** [report](https://ampcode.com/artifacts/tree-size-oracle-findings-44b5520e-52e8-4241-b35c-695887ecf80b), [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### CUT-36 · Faster path separator with the same cuts · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (coordinator), from the cost measured for CUT-09
- **Cross-examined by:** Opus 5.6 profiled it and timed the replacements beside the original code
- **Mechanism:** Make the path separator's calls at nodes cheaper without changing a cut, a random draw or the search path. Unlike CUT-16 it skips no row.
- **Evidence:** 8 threads, seed 0, on `d372ab9ff`. Seven files were profiled; they hold 84% of the separator's node time over the 19 long files. Bound substitution takes 29.6% of that time, the cMIR search 21.0%, cover cuts 15.5%, the path mixing cut 7.3%, row aggregation 7.0%, and set-up per call 0.2%. Removable with the same cuts: 20.5% pooled (18.3 to 23.2, depending on the 12 files not profiled). The largest parts are a one-pass bound substitution, 9.1%, and a packed cMIR loop with a quick bound, 6.7%. A slack test for covers costs more than it saves. Best file qiu, 30.7%. The coordinator reproduced the pooled figure and its range from the per-file shares; the shares themselves are the worker's.
- **Decision:** Killed on the line set before the profile: under 40%. It would save about 1.3% of CPU over the 19 files. No speedup was built.
- **Reopen if:** An exact test, with the same random draws, can rule out failing rows before bound substitution. Cut generation calls that give no cut take about 69% of the separator's node time.
- **Links:** [profile](https://ampcode.com/threads/T-01a29a62-261a-72cf-9ac9-113c657b7895)

### CUT-37 · Triangle cuts for linearised products of binaries · Parked

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the probe, the generated screen and the 150 real-file runs from the raw logs with its own parser
- **Mechanism:** When three binaries have all three pairwise products in the model, tied by McCormick rows, add the violated ones of four triangle inequalities. Each is a zero-half cut, but the mod-k separator finds only those violated by exactly one half. Also called: BQP cuts, boolean quadric polytope, `HighsTriangleSeparator`.
- **Evidence:** Build `1396b8e07` on `adf216d8f`, option off by default, 8 threads, seeds 0-4. On 30 generated models drawn after the freeze: LP iterations 0.138 (0.098 to 0.196), wall 0.236 (0.179 to 0.313), all 150 pairs equal. Only models on which master needs at least 1,000 LP iterations were scored. All 69 allowed files keep their counts at 1 and 8 threads. On 15 real files listed beforehand, 1,800 s: geomean 0.991, without toll-like 1.013, and no file with its 95% interval below 1. The five files that both arms always solve read LP 1.011 and wall 1.014. toll-like ends with the smaller gap on four of five seeds, but on seed 3 master solves it and the cuts do not: 0.733 (0.002 to 226). toll-like is banned since 2026-12-25; the 14 other files are the 1.013 above.
- **Decision:** Parked. It fails the real-file part of the rule for changes that serve one structure, which asks for two files with an interval below 1. The gain on generated models stands and did not carry over to these files. The correctness gates run so far pass; the long gates and `speedup` were not run.
- **Reopen if:** Permitted real files turn up whose variables are mostly linearised products with many triangles, like the generated family, and two of them improve on five fresh seeds. fhnw-schedule-pairb400, neos-5129192-manaia and academictimetablebig hold at least 20 inequalities after presolve and were never solved with the cuts.
- **Links:** [build](https://ampcode.com/threads/T-01a29ce3-e436-77c4-adc8-c2dbccf85c87), [oracle](https://ampcode.com/threads/T-01a29c9e-ea12-732c-92e4-0d342b528101), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66)

### CUT-38 · A second family of network cuts · Killed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 (tree-size oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** The multi-commodity extended formulation bounds what all directed cut-set inequalities together can reach at the first LP. Compare it with the bound the root already ends at.
- **Evidence:** Worker's figures. aflow40b: 1,037.7 against a root of 1,103 and an optimum of 1,168. g200x740: 36,433 against 43,619 and 44,316. On mc7 plain cut-set cuts close 99.7% of the first LP gap, which CUT-05 already covers.
- **Decision:** Killed. On these files no further cut-set family can beat the root bound of today.
- **Reopen if:** Network models with little or no capacity join the pool.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29c9e-ea12-732c-92e4-0d342b528101), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66)

### CUT-39 · Single-machine cuts with nested release dates · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (tree-size oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** For jobs that one machine runs one at a time, bound each start time by its release date plus the work of the jobs that run before it, for every release date in turn. On master, `HighsMachineSchedSeparator` runs once, on one clique, with one release date for the whole machine. The change covers all ordered pairs with cliques and separates them in every round. Pairs whose order is decided stay in the clique as constants, so restarts don't break it up.
- **Evidence:** Real files recomputed by the coordinator, the rest are the worker's figures. `316b7d60c` on `1e69b7909`, 8 threads, LP iterations over the base. Generated family, 120 models: 0.283 (0.187 to 0.428 by t over five seeds). Real files, seeds 101-105: neos16 0.448 (0.382 to 0.525); each of the other eight files that can count has an interval that includes 1. The mean over 12 of 13 files is 0.846, a partial figure: icir97_potential was stopped after the line had been missed. On fhnw-schedule-paira200 the base found a point on four of five seeds and the change on one. No wrong cut found: 8,000 enumerated models, all gates, and an audit of every real point. The 66 allowed files without a clique are unchanged, and no battery is slower.
- **Decision:** Killed as built. The line asked for two files that nobody had run to improve, and one did. The family `one-machine` and the battery `machine` stay in the harness. neos16 has eight cliques of seven jobs that hold all its order binaries, integer starts from 1 to 7, a big-M no larger than that range and one common release date, so nested dates may not be what helps it. No run separated the effect of many cliques, repeated rounds and nested dates.
- **Reopen if:** At least two permitted files that nobody has run hold a structure like that of neos16 after presolve: several small cliques of jobs that contain most of the order binaries, with a big-M close to the range of the start times. neos16 itself has been seen and can't count again. Start from the same build and register a new line first.
- **Links:** [build](https://ampcode.com/threads/T-01a29d2f-54e7-7048-ac08-f1e9c290fdc1), [oracle](https://ampcode.com/threads/T-01a29c9e-5b7d-75cd-917a-81d01acbeb2e), real files [A](https://ampcode.com/threads/T-01a29dc4-5ead-72f5-8c0e-195a49ce3090), [B](https://ampcode.com/threads/T-01a29dc4-5f08-746e-ad82-a024bda288f6), [C](https://ampcode.com/threads/T-01a29dc4-5f40-717a-b51e-bdb7da841757), [D](https://ampcode.com/threads/T-01a29dc4-5e6c-7421-aa2c-fb64228d6e54), [E](https://ampcode.com/threads/T-01a29dc4-6098-77d9-985d-ffed712b10c9)

### CUT-40 · Zero-half cuts that pay for slack, behind a root gate · Killed

- **Theme:** Cuts
- **Proposed by:** Fable 5.2 and Opus 5.6 (tree-size oracles)
- **Cross-examined by:** a second Opus 5.6 thread counted three gates that it wrote down beforehand; the coordinator (Opus 5.6) rescored them from the per-run rows
- **Mechanism:** Each row mod 2 is an edge between two odd columns that costs the row's slack plus the LP values of its other odd columns. A shortest odd closed walk of cost below 1 is a violated cut. `HighsModkSeparator` takes only tight rows and finds only cuts violated by one half. A signal known at the root should keep the separator on for stable-set models and off where it loses. Close to CUT-10, CUT-32, CUT-34 and CUT-37. Also called: zero-half separation by shortest paths, `ZH=1`.
- **Evidence:** `ec781939d`, 8 threads, five seeds, LP iterations over the same binary without the cuts: 0.795 (0.742 to 0.851) on 20 generated stable-set models and 1.033 (0.974 to 1.094) on the 69 allowed files, with rout at 1.86, misc07 at 1.64 and f2gap201600 at 1.64. On the half of the models that sets the threshold, a losing file scores above the weakest stable-set model on every signal: share of edge rows 0.99 (mine-90-10) against 0.18, violation of the first round 0.50 (n2seq36f) against 0.10, bound gained by zero-half rounds at the end of the root 0.44 (f2gap201600) against 0.03. On 78 discovery files, 68 of them new to this entry, 1 thread, 60 s, seeds 0-2 (GMI.md, sha256 cf91f8b0): with the edge-share gate at 0.09, fixed beforehand, 0.717 (0.457 to 0.966) over the 18 gated families outside the 69 files (corrected on 2026-12-23: the script had charged the run with the larger final gap all of its work, and gave 1.041). That meets the ratio in the line and not the solves, 19 against 23 of 63 pairs, and without pw-myciel4 it is 0.871 (0.753 to 0.998). The line was 0.92 with the upper end below 1.00. Not registered: with no gate, 0.800 (0.662 to 0.950) over 61 families, but 57 solves against 63: it wins 3 and loses 9, one of them rout again. The measure counts unfinished runs by their gap, so a method that closes gap early and finishes less looks good on it. **Without toll-like, banned since 2026-12-25:** the gated 0.717 stays, and with no gate the ratio is 0.819 (0.679 to 0.968), with 57 solves against 63 as before.
- **Decision:** Killed at the count; no gate was built. The rule calls any file above 1.00 a loser, 34 files, many of them within seed noise. With only rout and the four files whose own interval is above 1, violation and bound gain still fail, and edge share gets a threshold of 0.09 and fails at one held-back file, cap6000 (1.040, 1.015 to 1.066). The gate has now failed on fresh seeds and fresh files, so that way of reopening is used up.
- **Reopen if:** The cuts without a gate are registered on files and seeds not named here, with solved files counted by their total LP iterations and no loss of solves allowed.
- **Links:** [count](https://ampcode.com/threads/T-01a29d2f-6818-7002-b86d-23f241e88a3c), [oracle](https://ampcode.com/threads/T-01a29c9e-5b7d-75cd-917a-81d01acbeb2e), [test of the gate](https://ampcode.com/threads/T-01a2a037-a0cf-73f0-b254-a2fb82295ede)

### CUT-41 · Path separator through integer columns of periodic rows · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (toy gap study)
- **Cross-examined by:** Opus 5.6 scanned the permitted files with its own filter and recomputed the prototype's ratios from its run tables
- **Mechanism:** `HighsPathSeparator` combines rows only through continuous columns, so in periodic timetabling rows with integer event times it never forms the cycles whose rounding gives strong cuts. Also project out an integer column with a range above 1 that sits in two or more equations with an integer coefficient at least twice its own, whose column appears in no other row. Close to CUT-19, CUT-09, CUT-16, CUT-36 and PRE-22. Also called: `PATHINT`, mode 4.
- **Evidence:** 898 permitted MIPLIB files, nothing solved. After presolve one holds the structure, neos-3373491-avoca (90 columns in 30 rows), and the eight rows read there are half-sums and balances, not periods. neos-3661949-lesse holds it only before presolve. timtab2, a real periodic timetabling file, has continuous event times, which the separator already combines through. 12 large files were counted before presolve only. Prototype with a looser gate (mode 3) on `adf216d8f`, seeds 0-2, 8 files a family, one generator design, LP iterations: 0.35, 0.45 and 0.61 at 1 thread and 0.29, 0.32 and 0.49 at 8 threads. That gate reads 1.62 on blend2. The gate named here has never been run in a full solve. With inequality rows allowed as well, 17 more files hold the pattern after presolve, among them five `mik-250` and five `lectsched` files. A root count on four of them, 1 thread, seeds 0-4, gave these changes in root gap closed, in points: mik-250-1-100-1 +3.95 (1.30 to 6.61), lectsched-4-obj 0 with the gap closed either way, neos-3594536-henty 0 with no cut found, blend2 +8.30 (-4.98 to 21.58). Every gated column on mik and blend2 is an implied integer that is continuous in the original file.
- **Decision:** Parked at the scan, on the line set before it: fewer than two real files. The gain on generated models is not disproved and not confirmed on a second generator. No code was written for the fork. The inequality form is dropped: its line asked for 3 points on two of mik, lectsched and henty, and only mik has them. What moved mik and blend2 is CUT-42.
- **Reopen if:** Two permitted real files turn up whose presolved model has integer event times in periodic equations. Check first that the event times are not continuous. Then the line stands: LP iterations at most 0.70 with the whole 95% interval below it, on a second generator, 8 threads, five fresh seeds.
- **Links:** [scan](https://ampcode.com/threads/T-01a29d2f-76f1-73de-82a4-83c9f4fa1f10), [study](https://ampcode.com/threads/T-01a29cd7-a726-7594-b94f-ccd379aa96f1)

### CUT-42 · Keep combining rows through implied integers · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (scan for CUT-41)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the root count from the raw logs
- **Mechanism:** Presolve marks some continuous columns as implied integers, and `HighsPathSeparator` then stops combining rows through them, since it projects out only continuous columns. Let it keep using columns that were continuous in the original file. Close to CUT-41, whose gate took these columns in by accident.
- **Evidence:** Root count on `ec781939d`, 1 thread, seeds 0-4, change in root gap closed at the end of the first cut loop, in points: mik-250-1-100-1 +3.95 (1.30 to 6.61) through one column, blend2 +8.30 (-4.98 to 21.58) through 53. Full solves on `1e69b7909`, six files, 8 threads, seeds 5-9, LP iterations: 1.118 (0.855 to 1.462 over files). The change reaches two of them: blend2 1.883 (1.607 to 2.206 over seeds) with 0.66 times the nodes, and mik-250-1-100-1 1.038 (0.339 to 3.173). The four mik-250-20-75 files have no such column and keep their paths.
- **Decision:** Killed on the line set before the runs: at most 0.90 with the 95% interval below 1.00 and no file above 1.25. On blend2 the better root bound cuts the nodes by a third, but the solve takes 1.88 times the LP iterations, most of the increase in strong branching. Only two files were reached, so this says little about other models.
- **Reopen if:** Permitted files other than blend2 are found where presolve turns many linking continuous columns into implied integers, and a rule fixed in advance tells them from blend2.
- **Links:** [thread](https://ampcode.com/threads/T-01a29d2f-76f1-73de-82a4-83c9f4fa1f10)

### CUT-43 · Star cuts over rows that share their other part · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (structure census), after Atamtürk, Nemhauser and Savelsbergh 2000 and Günlük and Pochet 2001
- **Cross-examined by:** none recorded
- **Mechanism:** Several rows have the same other part and a binary each. Combine them into one inequality that no single row gives. HiGHS mixes rows only along paths. Close to CUT-32 and CUT-41. Also called: star inequalities, mixing over a common part.
- **Evidence:** Census counts at the first LP, before HiGHS's own cuts: 28 permitted files have a violated star cut that no single row gives. After the root of `1e69b7909`, 8 threads, seeds 0-2, worker's figures: 27 of 42 files scored. Only neos-565672 gains, 31.1% of the remaining gap, and HiGHS solves its presolved model at node 1 without the cuts. On the others the bound moves by at most 0.01%.
- **Decision:** Killed: the line was 5% of the remaining root gap on three files from two sources, and one file reached it.
- **Reopen if:** At least two more permitted files from other sources gain 5% of the gap after HiGHS's own root.
- **Links:** [count](https://ampcode.com/threads/T-01a29dd6-ea50-7463-af08-fa5f9030c89b), [census](https://ampcode.com/threads/T-01a29d44-abb3-7239-ad28-9fd8553765e3)

### CUT-44 · Cut-sets on shared capacity in multi-commodity networks · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (census, MEAS-13)
- **Cross-examined by:** the coordinator (Opus 5.6) recomputed the shares of the trial from its logs
- **Mechanism:** Commodities share the capacity of an arc, bought in integer units. Add the flow rows of one commodity over a node set, replace flows by the arcs' capacity rows and round (after Achterberg, Raack 2010, who sum over commodities). CUT-05 needs one variable upper bound for each arc, so it does not reach these rows. Close to CUT-38. Also called: MCF separator.
- **Evidence:** An outside program closes 27 to 73% of the gap left after the root on five files. A trial separator that rounds with HiGHS's own cut generation closes 41.9, 0.7, 22.6, 34.8 and 27.3% with node pairs, and less than that on four of the five with single sets. n9-3, one of the unrun files that hold the structure, is banned since 2026-12-25. Its contributor has six others there.
- **Decision:** The trial met its line on two files of five, and four were needed. Unregistered diagnosis on seed 0: the cut generation refuses most useful rows on ger50 and ta1-UUM, and on dfn-bwin-DBE the cut pool rarely picks the long cuts it is given. The outside figures stand; this way of building the cuts does not reach them.
- **Reopen if:** A separator does its own rounding and has a way past the pool's preference for short cuts, with a line set before its first run. The five files have been seen, so they can only show that the build works. Part 3 of the rule for one model structure still needs unrun files from two contributors.
- **Links:** [count, design and trial](https://ampcode.com/threads/T-01a29dd6-ea50-7463-af08-fa5f9030c89b), [design](https://ampcode.com/artifacts/cut-44-separator-design-a5ecf941-7b21-4c11-aae0-7822affd403c), [census](https://ampcode.com/threads/T-01a29d44-abb3-7239-ad28-9fd8553765e3)

### CUT-45 · Keep integral cuts on columns without a bound · Landed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (trace of the stall on `1869ace2`)
- **Cross-examined by:** the coordinator (Opus 5.6) read the loop and limited the repair to an error of exactly 0
- **Mechanism:** `HighsCutGeneration::postprocessCut` scales a cut to integral coefficients and uses a column bound to absorb each rounding error. It asked for a finite bound also when the error was exactly 0, and so threw away valid cuts on integer columns without a lower bound. On `1869ace2` the lost cut is x0 + x2 >= 9. Without it the LP value 23.368 repeats along a direction of zero cost (x0 +9, x2 -9, x4 +4), and branching follows it: after 5 s the search had reached x2 = -35,994 with the bound unmoved. Three fork runs that finish were logged, and each ended when a deep node happened to give the same cut. Upstream 1.16.1 has the same code. Also called: stalled dual bound, unbounded integers.
- **Evidence:** `bf5bede2d` on `534ba56db`. `1869ace2` at seeds 0-7 on 1 and 2 threads: 1 of 16 missed at 5 s before, none after, each in 1 node. 19 long files at 1 and 8 threads: identical, since none has an integer column with an infinite bound. `bench` 0.9999 (0.9996 to 1.0002), `corpus-bench` 0.9999 (0.979 to 1.022). On 2,198 generated MIPs where the change keeps a cut, misses at 2 s fall from 303 to 51, with one model lost and no wrong answer found. Gates are in the ledger.
- **Decision:** Landed as a repair, `be25488c6`. It is not a speedup and does not count toward 2x. `1869ace2` is banked with it.
- **Reopen if:** A permitted real file with unbounded integers stalls this way. Then look at the cuts still dropped for errors around 1e-17, where the bound is needed for a valid cut.
- **Links:** [thread](https://ampcode.com/threads/T-01a29a62-5469-7208-8691-1db7c13fddee)

### CUT-48 · Implied bounds summed over a clique · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (separator audit)
- **Cross-examined by:** the coordinator (Opus 5.6) read the code of the prototype and found no fault; rescored the count from the raw rows with its own script
- **Mechanism:** Binaries x_j each force y >= l_j, and at most one of them can be 1. Then y >= L + sum (l_j - L) x_j. `separateImpliedBounds` adds only the cuts with one binary. Close to CUT-43. Also called: `MT_CAIB`, clique-aggregated variable bounds.
- **Evidence:** Root count on 32 files with no solve on record, seeds 0-2, 1 thread, 1,200 s. No file of the 19 with a score gains 5 points of the root gap; dws008-03 gains 2.81 and b2c1s1 1.11, both on every seed, and the mean is 0.16. The cuts were found in the main solve on 8 of the 19. Eight larger files didn't end their root in either arm. Before the count, on files already seen: drayage-25-27 gained 3.15 points, and its full solves read 1.29, 1.31 and 0.55 in LP iterations on seeds 1-3.
- **Decision:** Killed. The line asked for four files from three families, and none passed.
- **Reopen if:** Permitted files turn up, not run before, where these cuts close 5 points of the root gap over three seeds, in three families.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0ed-60b4-75f9-9344-7ca334ca527a), CUT-43

### CUT-49 · Rounding with cliques in place of single bounds · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (separator audit)
- **Cross-examined by:** none
- **Mechanism:** Where a clique row is tight, subtract it from the base row before the mixed-integer rounding, so that its binaries share one bound. Close to PRE-21 and the clique covers of MEAS-13. Also called: GUB covers, `MT_GUB`.
- **Evidence:** Finds cuts HiGHS misses in the main solve: pigeon-10 2,810, tbfp-bigm 899, prod1 443, aflow40b 334. Full solves that finished, LP iterations: 1.11 (0.92 to 1.34) over 8 files and 17 pairs, seeds 0-2, limits of 14 and 60 s; aflow30a and rout worse on both seeds.
- **Decision:** Parked. No line was set before the probe, and the interval includes 1, so it is neither shown nor ruled out. Not worth a build now.
- **Reopen if:** Permitted files turn up where these cuts close 5 points of root gap over several seeds.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0ed-60b4-75f9-9344-7ca334ca527a), PRE-21, MEAS-13

### CUT-50 · Lift cuts with the clique table · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (separator audit)
- **Cross-examined by:** none
- **Mechanism:** Before a cut enters the pool, give a coefficient to binaries outside it that conflict with its members. No row is added. Also called: `MT_CLIFT`.
- **Evidence:** Lifts 42% of cuts on neos18, 41% on neos-585467, 18% on drayage-25-27, under 10% on 13 other files. Full solves that finished, LP iterations: 1.03 (0.87 to 1.21) over 6 files and 13 pairs.
- **Decision:** Killed. It was parked behind CUT-48, which needs the same clique queries, and CUT-48 missed its count. No gain was shown here either, and the interval does not rule one out.
- **Reopen if:** Another direction pays for the same clique queries at the root. Then 20 files where at least 5% of cuts are lifted, five seeds, 8 threads, read once: LP iterations at most 0.95 with the upper end below 1.00 and no file above 1.25.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0ed-60b4-75f9-9344-7ca334ca527a), CUT-48

### CUT-51 · Relax a cut for the tiny coefficients that are dropped · Landed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (the stack thread), from a wrong optimum that `edge` found on the frozen stack `d2e00b7b6`
- **Cross-examined by:** a second Opus 5.6 thread gated it; the coordinator read the code and the raw gate logs and rescored neos-885086
- **Mechanism:** `HighsTransformedLp::untransform` writes a cut back to the model's columns. It dropped a coefficient whose term is at most 1e-9 and kept the right-hand side, so the cut was too tight by that much. Scaling the cut to integers and rounding the side down can turn this into a whole unit. The side is now relaxed by the least value of the term. Also called: cut fix, `2793ed118`, `40bd68ae8`, `c2575a58`.
- **Evidence:** The model `c2575a58`, 9 columns, was called optimal at 10 with an optimum of 9, on upstream too. LP iterations over the parent, 19 long files, 8 threads, seed 0 and seeds 1 to 5 on the 16 files that moved: 1.015 (0.929 to 1.109), and 0.979 (0.934 to 1.025) without neos-885086. neos-885086 is flagged: on fresh seeds 6 to 15 one solve of the parent stopped at 1,800 s, and the registered line flags the file for any unfinished solve. The paired ratio of LP iterations is 2.29 (0.73 to 7.21), and the repair did more work on 14 of 16 seeds in all. On its root cuts at seed 2 the sides move by at most 1.2e-11 and no cut is lost (worker's).
- **Decision:** Landed on 2026-12-23 as [`08a0e26ac`](https://github.com/mark-lawrenson/HiGHS/commit/08a0e26ac0fefadd8c2da6c4c26b1b9a9053e61a), **with a waiver by the coordinator for the flag on neos-885086**, because it repairs a wrong optimum. A placebo with random signs on the same side changes will show whether the cost on that file is the fix or the disturbed path.
- **Reopen if:** The placebo costs clearly less than the fix on neos-885086, or a cut is again too tight after a coefficient was dropped.
- **Links:** [repair](https://ampcode.com/threads/T-01a29aa5-cefd-7630-9083-dae4a32af85b), [gates](https://ampcode.com/threads/T-01a29d75-fdc2-7026-887e-5d8b82dbafc9)

### CUT-52 · Second pass for Gomory rows that every filter rejects · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (root tuning), from a SCIP 10.1.0 root-bound census (reopens CUT-21, then CUT-32)
- **Cross-examined by:** the coordinator recounted the runs, the solves and the optima from the per-run rows; the work ratios are the worker's
- **Mechanism:** `HighsTableauSeparator` drops tableau rows before trying them: row weight ratio over 1e4, coefficient ratio over 1e6, more than 1000 + 0.1 n columns. When a root round tried no row (`g1`) or gave no cut (`g2`), run a second pass without the last two and with ratio 1e7, using the textbook Gomory cut. Also drop rounding residue on non-pivot basic columns up to 1e-11 of the largest coefficient (`res`, part of both); exact arithmetic gives zero there. CUT-32 loosened the filter for every row. Also called: `PROBE_FB`, `PROBE_RES`, `PROBE_GMI`, arms res, g1, g2.
- **Evidence:** The filters do cost bound at the root. In 42 of 96 discovery files with a tableau round (33 families) at least one round of the first root drops every fractional row. The first root's last bound rises by 3.66 (0.72 to 7.63) points of the gap with `g1`, by 5 or more on 7 files. Search work doesn't follow. Full solves, 1 thread, 60 s, seeds 0-2, 67 files, work ratio over base without the four families that shaped the change: `res` 1.058 (0.859 to 1.319), `g1` 0.949 (0.810 to 1.115), `g2` 1.018 (0.873 to 1.180) (corrected on 2026-12-23: the script had charged the run with the larger final gap all of its work, and gave 1.108, 0.999 and 1.022). With those families 0.997, 0.932 and 0.947, each interval across 1. Solves 20 to 19, 51 to 52 and 59 to 58. mine-90-10 gains 19 points at the root and takes 3.4 times the work.
- **Decision:** Killed. GMI.md (sha256 cf91f8b0) asked for at most 0.92 with the upper end below 1.00. All three arms miss it, and no confirmation file was run.
- **Reopen if:** Someone has a reason, stated before the run, why bound gained at the root should save work on a named class. aligninq and mine-90-10 gain 19 to 28 points and take more work, so root bound alone is no such reason.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a037-a0cf-73f0-b254-a2fb82295ede)

### CUT-53 · Cuts from rows with a free integer column · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (root tuning), tracing why neos-3594536-henty gets no cuts
- **Cross-examined by:** none
- **Mechanism:** `HighsTransformedLp::transform` returns false for a row with a column that has no finite bound, so no separator that uses it gives a cut there. A rounding cut stays valid with a free integer column whose scaled coefficient is integral, and the pivot of a tableau row always has one. Keep the column, shifted by the floor of its value, and allow only divisors that leave its coefficient integral. It also covers part of CUT-41, whose event times are often free. Also called: `PROBE_FREE`.
- **Evidence:** neos-3594536-henty, seed 0, 1 thread: 1,558 of 1,570 tries fail for this in the first round; the bound after 25 s is 396,222 against 383,748 at 30 s without the change (MIPLIB's best point is 401,092, open). Scan of 530 further permitted files without solving them: canche, lopori, ns1631475 and tokyometro have free integer columns and ns1456591 has integers without a lower bound. After presolve only henty (5,758) and tokyometro (461 columns, in 3,628 of 5,186 rows) keep any.
- **Decision:** Parked on the coordinator's rule: two files.
- **Reopen if:** Another permitted file keeps free integer columns after presolve, or CUT-41 is taken up. tokyometro has not been solved.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a037-a0cf-73f0-b254-a2fb82295ede)

### CUT-54 · Round both values of the variable bound of an integer column · Landed

- **Theme:** Cuts
- **Proposed by:** the coordinator, from a reading of `strengthenVarBound`; repaired by [this thread](https://ampcode.com/threads/T-01a2a085-c940-77e7-8a82-450a195845cc) (Opus 5.6)
- **Cross-examined by:** the coordinator read the diff and the raw log
- **Mechanism:** Cut generation replaces an integer column x by its distance to a variable bound c + a y, with y binary, and takes that distance for an integer. `strengthenVarBound` returned early when c was an integer and could leave a fractional, so a cut could remove the optimum. The bound is now rounded at y = 0 and at y = 1, also when a is infinite, and the line through the two is stored. A bound that the feasibility tolerance loosens loses its origin row, because presolve rewrites that row from the bound. Also called: fractional variable bound, vub rounding, `vubfuzz`.
- **Evidence:** `variable-bound-small.mps` (9 rows, 8 columns, optimum 25) ends at 26 with probing off, on the fork at seeds 0 and 2 and on upstream 1.16.1 at seed 2. On `bf89766c0`: 140,000 plain and 140,000 small generated models with no answer changed, and 19 long files at 1 and 8 threads, seed 0, with identical paths. In the second set (`ecb61fd1e` against `e758991d8`, job `354a-seven`), 20,000 generated models were solved with probing off in eight settings each: 25 models end at a wrong optimum in at least one setting without the two commits, 57 of 160,000 runs, and none with them. SCIP exact proves the optimum of all 25. At default options both builds give the same answer on all 20,000: the best exactly feasible point of any run, or infeasible in every run on 173 of them. An earlier count of 18 in 20,000 is withdrawn: it solved again only the models whose first solve used a fractional bound, so it missed those that go wrong only at another seed or setting. On 140,000 plain and 140,000 small models with fresh ids no answer changed: both builds are wrong on the same 35 plain and 315 small ones, from other faults. The 19 long files have identical status, bounds, nodes and LP iterations at 1 and 8 threads, seed 0. Of those runs 3 files end Optimal at 1 thread and 2 at 8 threads; the others stopped at node limits (500 at 1 thread, 200 at 8, 1 for ab67-40-100, 2 for uccase8). No failure is known at default options: in 4,400 generated models none used a fractional bound in a cut. One can't be ruled out in the parallel tree search, which skips the probing that hides the fault.
- **Decision:** `72ceec9a3` landed in the second set of PRE-11. A correctness repair: no speed is claimed.
- **Reopen if:** A cut built from a variable bound removes a feasible point, or a model fails at default options without this repair.
- **Links:** `VUB-CHAIN.md`, `vub/`, `b3/310-vubdepth/` and `b3/354a-seven/` in the thread's backup folder; the 25 models are in `vub/wrong25/`, their proven optima in `vub/wrong25.txt`

### CUT-55 · Read the bounds of integral columns after the clean-up that tightens them · Landed

- **Theme:** Cuts
- **Proposed by:** upstream's fix; found missing in the fork by T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46 (#3985)
- **Cross-examined by:** the coordinator read the diffs and rescored the paths from the raw logs
- **Mechanism:** `HighsTransformedLp` read the bounds of an integral column before `cleanupVarbounds`, which can tighten them. The distances then belonged to old bounds, and an infinite one could give infinity minus infinity.
- **Evidence:** Without the change a unit case gets an infinite distance where 145 is right. Status, bounds, nodes and LP iterations are identical on the 19 long files at 8 threads and at 1 thread, seed 0, on both bases. On two sets of 140,000 generated "small" models, one on each base, no model went from right to wrong. The runs test the repair very little: a counting build saw a stale bound 2 times in the first set, 1 time in the second and never on the long files (1 thread, 120 s, counted on `bf89766c0` only). The one model of the second set, key 5205798, is the only answer that changed: 35.0000036727 became 35.0000030850, the same integer point with a smaller integrality error (7.3e-7 to 4.4e-7).
- **Decision:** `38ece72e8` landed in the second set of PRE-11, whose gates ran once on its last commit, `ba6844b28`. The lines were met on `bf89766c0` and again on `adb857943`. No speed effect is expected.
- **Reopen if:** a separator gets a distance that is infinite or not a number for a column with finite bounds
- **Links:** [thread](https://ampcode.com/threads/T-01a29dd6-f358-7304-b114-64bde0174dcb), [finder](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46)

### CUT-56 · Stop cut rounds at a node that gain little · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (small-win batch), from the options of TREE-12
- **Cross-examined by:** the coordinator (Opus 5.6) took it from a list of five settings and closed the other three. It recounted both timed tests from the raw rows. A second Opus 5.6 thread timed it twice more on 119 files, and the coordinator read the last reading on its own
- **Mechanism:** At a node HiGHS separates another round as long as the last one raised the distance of the LP bound from the first root LP by more than 1%. Ask for 10%: `mip_node_sepa_progress_factor` 1.01 to 1.1. Fewer rounds make a node cheaper and its bound weaker, so what this saves depends on what a node LP costs. Also called: node progress factor.
- **Evidence:** In rule R7, 28 files with 32 runs each at 8 threads, LP iterations read 0.984 (0.945 to 1.026), and mc7 is flagged at 1.41 (1.17 to 1.71). **That misses its line.** Its author then looked at the seconds in the logs, without a rule, on a server that ran up to two jobs at once: 0.866 (0.813 to 0.923) on the 28 files and 0.891 (0.834 to 0.952) on the 16 long ones, 27 of 28 files below 1, mc7 1.085, with 1.134 times the nodes. The coordinator got the same figures. The counted critical path, first read on all files in rule R7d, agrees: 0.884 (0.838 to 0.931). A round of cuts costs time that LP iterations don't show. Node separation off everywhere reads 1.227 over 35 models, and the better mode for each model in hindsight 0.880 (CUT-14). **Rule R10, on the 2x stack with the node LP kernel on: 0.914 (0.864 to 0.968) of the seconds, and 0.911 (0.863 to 0.962) with the small-win batch on. No file is flagged.** That is 19 long files, seeds 1301 to 1320, 8 threads, one solve at a time on a dedicated machine. It takes 1.229 (1.067 to 1.415) times the nodes there. **Rule R12, with the kernel off: 0.973 (0.932 to 1.017) of the seconds, and mc7 is flagged at 1.261 (1.109 to 1.434).** The files, the machine and the number of seeds are the same, the seeds are 1401 to 1420, and it takes 1.277 (1.073 to 1.520) times the nodes. **Timed again with the kernel on (`RULE-cut-effort.md`), `0d5764a07`, 119 files with more than one node, 8 threads, seeds 2301 and 2302, alone on t1 and b4:** 0.936 (98.3%: 0.902 to 0.971) of the seconds, 0.979 on the 60 new files, 1.020 of the LP iterations. It missed on unfinished runs, 16 against 14. **On fresh seeds, which decide alone (`RULE-N-fresh.md`), `4b5823f81` with half the root cut budget, seeds 2351 to 2355, alone on t1:** 0.944 (0.904 to 0.986) of the seconds, with 0.911 on the 19 long files, 0.994 on the 60 new and 0.889 on the 40 old, and 1.032 of the LP iterations. **15 of 595 runs are unfinished at 300 s with it and 10 without.** neos-3373491-avoca has 4 of 5 against 1, neos-935234 4 against 3, supportcase20 1 against none; neos-3762025-ognon has 1 and dale-cta 5 in both. Six runs end only without it and one only with it, which chance alone gives in one test of eight (sign test 0.125). In seconds avoca reads 2.44, a2c1s1 1.43, gsvm2rl3 1.38, supportcase20 1.36 and neos-5079731-flyers 1.29. None had a second look, since a line had failed. 24 of 1,785 solves met a login. Without their files at those seeds it reads 0.941 (0.904 to 0.980), 11 unfinished against 8, and the verdict is the same. *12 hard files:* all unsolved with it and without it.
- **Decision:** **Killed as a fixed default, with the kernel on as well.** It saves about 6% of the seconds on average and next to nothing on new files, and it leaves more runs unfinished. It missed that line twice; the second run was the only one allowed, and its rule said that anything but a pass kills it. It isn't in the freeze build. *Before that:* **With the node LP kernel on it met the lines of a timed test (R10). With the kernel off it missed the first of them (R12), and `master` has the kernel off. So the default stays at 1.01, and the change left the next stack.** Before that it had missed the line of R7, and R10 was chosen after a look at R7's seconds. The line in R7 was the whole 95% interval below 1.00 for LP iterations and for the counted critical path, no file flagged. After the look the coordinator approved one timed test, rule R10 (sha256 `02c0f491…` with its addition `0b0b498c…`, both before its runs). Only its own seeds count in it, nothing of R7. It timed the 2x stack with and without the small-win batch, each at 1.01 and at 1.1, and was read once after the last seed. CUT-65 was in every arm, because 31% of the time it saves lies in the rounds that this change ends sooner. Lines: the whole interval of the seconds below 1.00 with no file flagged, and a mean below 1.00 in the form that would ship. Both are met, so it was to join the next 2x stack with 1.1 as the default. That stack starts from `master`, where the kernel is off, so rule R12 (`cacd5224…`, before its runs) asked again there, with the first of these lines. It is parked and not killed because R10 stands for a build with the kernel on. No other value was tried.
- **Reopen if:** The harm on neos-3373491-avoca is explained and repaired, or something known before the rounds tells which models need them. No further seeds, values or files for the fixed setting.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), CUT-07, CUT-14, LP-64, TREE-12, CUT-69, [re-check of old verdicts](https://ampcode.com/threads/T-01a2aac0-80c4-76f1-8e72-65f95648635a)

### CUT-57 · Place the cut rounds at nodes by the work expected below them · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (node selection thread)
- **Cross-examined by:** none recorded
- **Mechanism:** Skip the cut rounds of a queued node where the subtree expected below costs less than the rounds, start them later in the plunge, or move some into deep plunges. The expected subtree comes from finished subtrees with the same share of the gap closed.
- **Evidence:** Replays of the logs of PAR-64, with the loss of skipped rounds set from Track 3's knockouts of older builds. Critical path, seeds 0-1 and 2-3 with the same constants: skipped by price 0.977 and 0.975, started later 0.986 and 0.985, some moved into deep plunges 0.980 and 0.977. LP iterations 0.994 to 1.002.
- **Decision:** Killed at its replay: each saves under 3%, before anything is lost on real threads.
- **Reopen if:** Cut rounds at nodes take a much larger share of the path than 0.16.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4), CUT-07, CUT-08, CUT-35, PAR-23

### CUT-58 · Stop cutting at nodes once ten nodes' cut rounds didn't move the bound · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (node selection thread)
- **Cross-examined by:** the test, its files and its line were hashed before the outcomes were opened; they came from the settings thread
- **Mechanism:** Count the queued nodes of a tree whose cut rounds raised the LP bound. After ten of them, if fewer than five did, nodes of that tree get no more cut rounds. It answers the "Reopen if" of CUT-14 and PAR-23. Also called: still cuts.
- **Evidence:** Chosen on seeds 0-1 of the 17 long files, where the count is 0 of 10 on neos-3703351-marne, noswot, mkc1 and neos-1430701 and at least 7 of 10 on 12 others; on seeds 2-3 16 of 17 files keep their flag. Tested on 118 discovery files in 89 families that it wasn't chosen on, 1 thread, 30 s, LP iterations without node cuts over with them, seeds 0-2: flagged families 0.869 (0.589 to 1.287, 10 families), the others 1.048 (0.992 to 1.111, 80), Welch t -0.88 against a line of -2. The rule over all families reads 0.988 (0.944 to 1.029) (corrected on 2026-12-23: the script had charged the run with the larger final gap all of its work, and gave 0.972, 1.055 and 0.997). railway_8_1_0 is flagged and takes 2.8, 5.1 and 1.2 times the work without its cuts. Without toll-like, banned since 2026-12-25, the flagged families keep 0.869 and the others read 1.049, t -0.88.
- **Decision:** Killed by its registered test. That cuts leave the bound of the first ten nodes alone doesn't show that the tree can do without them.
- **Reopen if:** A signal looks at the subtree below a node and not at the node's own bound, and costs less than CUT-07's shadows.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4), [settings thread](https://ampcode.com/threads/T-01a2a037-a0cf-73f0-b254-a2fb82295ede), CUT-07, CUT-14, PAR-23, TREE-05

### CUT-59 · Cut from the objective with the cutoff as its right side · Unexplored

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (SCIP comparison), from SCIP's `sepa_aggregation.c`
- **Cross-examined by:** none recorded
- **Mechanism:** Once there is a solution, every better one satisfies `cost x <= cutoff`. SCIP gives that row to its aggregation separator before the model rows (line 1318), adds up to twice the usual number of rows to it, and cuts from each sum. No separator of HiGHS reads it. In HiGHS it is a call of `cutGen.generateCut` with the costs and `upper_limit` before line 175 of `HighsPathSeparator.cpp`. Such a cut also removes feasible points that are no better than the incumbent. Also called: objective cutoff row, `objcmir`, `objlci`, `objflowcover`.
- **Evidence:** By reading only. The row has a slack as large as the gap, and rounding loses about half a divisor for each fractional column in it, so a long objective should give nothing. 26 of the 69 development files have an integral objective on integer columns alone.
- **Decision:** Not counted. Estimate 0 to 1 point of root gap, and 0.98 to 1.02 in LP iterations.
- **Reopen if:** A root-only run with the optimum given as cutoff closes 3 points more of the root gap on average over the 69 files. That is its best case, since the row is tightest then.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a21b-55b5-7716-916d-cbb651c747bf), [report](https://ampcode.com/artifacts/scip-comparison-report-d7fdfb4e-08b3-4ee4-ac05-70708024c0ab), PRE-25, TREE-35, CUT-19, CUT-42

### CUT-60 · Choice rows times a state, for linearised products · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (dual-bound thread)
- **Cross-examined by:** none recorded
- **Mechanism:** `x >= k (y_a + y_b - 1)` costs the LP nothing while y_a + y_b <= 1. When b runs over a row that must hold a 1, the products of a with that row must pay: the sum of x/k over the products, plus the y without a product, is at least y_a. That is the choice row times y_a with products the model already has. Not CUT-28 (four chosen binaries times rows), CUT-37 (triangles need all three products) or CUT-48. Also called: RLT-1, 520-3, `prodrow.py`.
- **Evidence:** Rows added to the model text, no solver code. `cd74be790`, 1 thread, optimum given, heuristics and tree restarts off, 200 s, seeds 0 to 4, 40 runs. No finished run ended off the optimum. Gap left at the end over that of the model as it is: neos-3665875-lesum 0.21, neos-3660371-kurow 1.02. The controls finish on every seed, with LP iterations 1.04 (0.66 to 1.63) on neos18 and 0.43 (0.37 to 0.48) on neos-3759587-noosa. **Reach:** 21 of 685 permitted files hold such rows.
- **Decision:** Parked by its line, which asked for half the gap on both stalled files.
- **Reopen if:** Two more permitted files with such products turn up that need a tree, and on both the rows leave at most half of the gap or save half of the LP iterations.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a317-02fa-7364-8192-72beef1a01f9), CUT-28, CUT-37, CUT-48

### CUT-61 · Rows for one optimal solution on fixed-charge networks · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (dual-bound thread)
- **Cross-examined by:** a review inside the thread, before any run, found counterexamples to the first row maker (integer flows with fractional data, semi-continuous columns, capacities just short of the demand) and faults in the first count. Both were repaired.
- **Mechanism:** Switched flows (x <= u y, cost on y) admit rows that hold at one optimal solution but not at every feasible point: an open arc into a node without demand needs an open arc out, at most one open arc enters a node when there is one source and nothing binds, an open arc carries at least the smallest demand behind it. No separator can find them, because they cut off feasible points. Not CUT-05 or CUT-38, whose rows are valid everywhere. Also called: optimality rows, 520-1b, `lean.py`.
- **Evidence:** Rows added to the model text, no solver code. `cd74be790`, 1 thread, optimum given, heuristics and tree restarts off, 120 s, seeds 0 to 4, 19 files, 190 runs. No finished run ended off the optimum. The three files that need a tree and finish read 0.978 (0.889 to 1.099) in LP iterations and 0.900 (0.840 to 0.996) in instructions. The five that don't finish on every seed leave 0.862 (0.493 to 1.282) of the gap, all of it from g200x740, which finishes four seeds instead of one; p500x2988 leaves 1.50 times the gap. The eleven that end at the root read 1.116 (0.672 to 1.855) and split: beasleyC2 0.21, p500x2988c 0.45, mtest4ma 0.68 and beasleyC1 0.70 against berlin 5.77, mc7 2.38, nexp-150-20-1-5 2.19 and p500x2988d 1.69.
- **Decision:** Parked by its line. A brief needed 0.70 on at least four files that need a tree, and the count holds three. Adding every row at once is the wrong form: the same rows save four fifths of the work on one network and cost six times as much on another.
- **Reopen if:** The rows are added only when the LP violates them, and on the same 19 files no one gets worse than 1.25 while beasleyC2, p500x2988c and g200x740 keep their gains.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a317-02fa-7364-8192-72beef1a01f9), CUT-05, CUT-38

### CUT-62 · One row a block from the Dantzig-Wolfe bound, for identical blocks · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (dual-bound thread). The idea is known: Chen, Günlük and Lodi (Operations Research 73(2), 2025) prove that one row a block brings the Dantzig-Wolfe bound back into the LP, Bergner et al. (Mathematical Programming 149, 2015) reformulate general models automatically, and GCG does the whole reformulation as a solver on top of SCIP. HiGHS has none of it.
- **Cross-examined by:** SCIP 10.1.0 confirms the block rows, and weak duality in exact rationals the bounds, of the six files of the first table and the four of the second. The coordinator read 520-8 and its second part again from the raw rows. No other thread has attacked the idea.
- **Mechanism:** A model of q equal blocks (bins, machines, colours, periods) and linking rows has an LP that treats a block as its relaxation. Column generation prices one block as a small MIP and gives a multiplier for each linking row. With them `(c - pi A) x_b >= sigma` holds for each block b, and q such rows lift the LP to the Dantzig-Wolfe bound; the tree goes on as before. `blocks.py` finds the blocks by colour refinement and proves them equal entry by entry. It answers the "Reopen if" of TREE-39: clear blocks, a bound far above the LP, computed once at the root and not at open nodes. LP-48 split LPs for speed; SYM-04 uses the same symmetry but doesn't move the root bound. Also called: pattern bound, 520-5, 520-5c, 520-8, `dwbound.py`, `dwreach.py`.
- **Evidence:** Rows added to the model text, no solver code. `cd74be790`, 1 thread, optimum given to both arms, heuristics and tree restarts off, zero gaps.

  **On the files it was made on** (520-5, 520-5c, seeds 0 to 4): of nine stalled files the bound rounds to the optimum on six, from three families, and with the rows each of the six ends at the root in at most 3.1 s on every seed. The plain model finishes none of its 35 runs, although its limit was 120 s plus the seconds of the bound.

  | file | optimum | first LP | bound | seconds of the bound | plain model at its limit |
  |---|---|---|---|---|---|
  | neos-3426085-ticino | 225 | 221.78 | 224.12 | 1.6 | 222 after 122 s |
  | neos-3426132-dieze | 407 | 402.00 | 406.08 | 3.5 | 402 after 125 s |
  | neos-826650 | 29 | 28 | 29.00 | 42 | 28 after 162 s |
  | cvs16r89-60 (max) | -65 | -89 | -65.67 | 218 | -76 to -79 after 338 s |
  | cvs16r70-62 (max) | -42 | -70 | -42.997 | 251 | -58 to -60 after 371 s |
  | cvs16r106-72 (max) | -81 | -106 | -81.22 | 490 | -94 to -97 after 610 s |

  cvs08r139-94 isn't finished, but the rows leave 0.43 of the gap; neos-1442119 and neos-5178119-nalagi gain nothing, and the two controls lose nothing. The first tool failed on dieze (a solve error in its master LP), so dieze counts with the repaired one only.

  **On files nobody had run** (520-8, 600 s an arm): 24 files from 17 MIPLIB groups, eleven of them open in MIPLIB; 23 have a known point and count. The tree finishes eight. On four of the rest the bound closes a quarter or more of the gap that the tree leaves. A fifth, nj1, is left out: its share would be 0.61, but SCIP neither confirmed nor refuted its block row. Then the rows ran on these four and nj1, seeds 0 to 4. One saves time: neos-1593097 takes at most 0.090 (0.084 to 0.096) of the plain model's time, the bound included. The plain model was run only where the rows finished a seed.

  | file | source | share of the gap | bound | tree after 600 s | best known | plain model finishes | with the rows, 300 s |
  |---|---|---|---|---|---|---|---|
  | neos-1593097 | pseudoapplication-77 | 1.00 | 23135.99 after 18 s | 4880 | 23136 | 0 of 5 in 318 s | 5 of 5 at the root in 8 to 12 s |
  | graph20-80-1rand | graphs | 0.96 | -10 after 115 s | -114 | -6 | not run | 0 of 5, bound still -10 |
  | neos-3581454-haast | pseudoapplication-14 | 0.80 | 2244 after 177 s | 2045 | 2295 | not run | 0 of 5, bound still 2244 |
  | shiftreg2-7 | shiftreg | 0.35 | 230.326 after 96 s | 230.055 | 230.829 | not run | 0 of 5, bound still 230.326 |

  **The rows can cost more than they save** where the bound doesn't close the gap. Not registered and not rescored, on seen files that HiGHS finishes, seeds 0 to 2, LP iterations with the rows over without: neos-1430701 0.76, qiu 1.5, rout 4.1, neos-555884 at least 6.5. On rout all 290 nonzero reduced costs of the LP vanish with them. When the bound fixes binaries instead and the rows are left out, rout takes 0.34 (135 of 300 binaries fixed) and neos-555884 0.22 (150 of 2,900). The bound and the fixing took 8 s on rout, longer than its whole solve, and 6 s on neos-555884, a third of it. On neos-1442119, neos-5178119-nalagi, cvs08r139-94, qiu, mkc and mkc1 this fixes nothing. On two unseen files it would fix 264 of 2,376 binaries (shiftreg2-7) and 117 of 16,146 (graph20-80-1rand), on neos-3581454-haast none; no solve was run with them.

  **Ceiling:** over the 142 pool files a geometric mean of 0.94 in time, with the plain model's limits as its times, and 0.83 if it needed an hour on each of the six. Tried since, on these seen files, on another machine and without a registration: the known point's patterns as first columns and a loose stop for the pricing bring the six bounds to 1.2, 2.3, 4.7, 61, 96 and 103 s, which makes 0.90 and 0.80. The multiplier of a linking row that the blocks make tight can grow without limit, and the error of the pricing with it (one generated model gave 5.6e12 for an optimum of -17), so each block must pay for the solver's tolerances. **Reach:** 47 of 538 permitted files read have at least half of their columns in identical blocks. HiGHS solves eleven of them within 60 s. Of the 24 files with this structure that stall, the bound ends seven. Three of 45 more files read since have a share of their columns in identical blocks near 1: neos-3695882-vesdre, neos-4533806-waima and neos-4555749-wards. They were not run, and about 105 permitted files are still unread. The block bounds of these three were never computed, and the cheap first step is vesdre's, because waima and wards come from one source. Three of the 142 pool files are banned since 2026-12-25 (n9-3, neos-5075914-elvire, rococoC11-011100). None of the six gains is among them, and over 139 files the ceiling rounds to the same 0.94 and 0.83.
- **Decision:** Parked by the rule set for a count in between: two unseen files from two sources had to save time, each with its own interval below 1, and one does. **The limit of the idea:** the rows lift the root to the block bound at once, and branching then doesn't move it. On graph20-80-1rand, neos-3581454-haast and shiftreg2-7 the bound after 300 s and up to 2,835 nodes is still the block bound. So the idea finishes a model only where that bound reaches the optimum's value.
- **Reopen if:** A branching rule or a cut moves the bound once the rows are in, on two of the three files where it stood still. Or two more permitted files from two other sources turn up on which the tree stalls and the block bound has the optimum's value; the unread files are the place to look. Or the bound, used to fix binaries in place of the rows, halves the LP iterations on two files it wasn't tried on.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a317-02fa-7364-8192-72beef1a01f9), CUT-63, TREE-39, LP-48, SYM-04

### CUT-63 · One row a block from the Dantzig-Wolfe bound, for blocks of any kind · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (dual-bound thread). A known idea, with the literature of CUT-62.
- **Cross-examined by:** Nobody. The four bounds weren't checked before the count was read. Afterwards SCIP 10.0 confirmed every block row of the four files, and weak duality in exact rationals their bounds; that is a check by the same thread and not part of the registration.
- **Mechanism:** CUT-62 prices one block and uses it for q equal ones. Here the blocks may differ: items, periods, machines, plants. One or two classes of linking rows are left out so that independent blocks remain, each block is priced as a MIP on a thread of its own, and each gets its own row `(c - pi A) x_b >= sigma_b`. It answers the "Reopen if" of TREE-39, as CUT-62 does. Also called: 520-7, `dwmulti.py`.
- **Evidence:** The bound against the tree on 38 stalled files with such a structure, both with 4 threads and 120 s, the choice of the structure charged, `cd74be790`, optimum given to both, heuristics and tree restarts off, seed 0. Share is the part of the gap left by the tree that the bound closes.

  | file | blocks | bound, ready after | tree after 120 s | optimum | share |
  |---|---|---|---|---|---|
  | nsa | 4 | 119.9999, 7.6 s | 107.96 | 120 | 1.00 |
  | neos-631517 | 29 | 11,490,655, 10.8 s | 8,989,890 | 11,490,667 | 1.00 |
  | neos-4650160-yukon | 4 | 54.51, 103 s | 30.00 | 59.885 | 0.82 |
  | neos-5182409-nasivi | 4 | 96.5, 70 s | 16.7 | 302 | 0.28 |

  The tree is better on each of the other 17 that could be compared, most of them networks and lot sizing. It finished seven, and on ten no block was harder than its LP. No bound passed an optimum. On nsa, neos-631517 and yukon the first pricing, with the multipliers of the first LP, already gave the whole bound. **Without the three files banned since 2026-12-25** (n9-3, neos-5075914-elvire, rococoC11-011100) 35 remain, with the same four in the table. The tree is better on 16 others, finished six, and on nine no block was harder than its LP.
- **Decision:** Parked by its line, which asked for a quarter of the gap on six files from four sources; it was four files from four sources. The second part, the solver with the rows, was not run, so no saving is known.
- **Reopen if:** CUT-62 is built, because the same code can then try one pricing round on blocks that differ; or two more stalled permitted files reach a quarter of the gap.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a317-02fa-7364-8192-72beef1a01f9), CUT-62, TREE-39, LP-48

### CUT-64 · Order a pool's propagated cuts by birth instead of age · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (small-win batch), from a hunt through the cut pool
- **Cross-examined by:** a mock of the pool gave the same state with the old and the new order in 700 of 700 runs; the thread's main agent read the patch for ties and for cuts in an LP
- **Mechanism:** A cut pool keeps its propagated cuts in a set ordered by age, so that the oldest lose propagation first. Each pass that ages the pool changes nearly every key, and so takes out and puts back nearly every node of the set. Ordered by the pass at which a cut had age 0, the set stays as it is and the order is the same. The hash of a cut is kept too, where it was computed again when the cut left the pool. Also called: birth keys, rule R8.
- **Evidence:** On the stack with PAR-57 (`7d469ab7c`), 19 long files, seed 0, 1 thread: 0.9984 of the instructions (geometric mean; pooled 0.9990), and no file rises. Lowest ran13x13 0.992 and neos-1430701 0.994. The path is the same on 19 of 19 files at 1 thread and on 17 of 17 at 8 threads.
- **Decision:** Killed by its line, set before the runs: at most 0.998 of the instructions. The saving is there and too small to carry. `66f85f2bc`, not pushed.
- **Reopen if:** A profile shows that ageing the cut pools takes more than 1% of the instructions, for example with much larger pools.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), LP-73

### CUT-65 · Skip rows of the path separator that no cut can come from · Landed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (thread on the time outside the node LP), from the "Reopen if" of CUT-36
- **Cross-examined by:** the coordinator (Opus 5.6) read the commit and set four conditions, among them the shadow build
- **Mechanism:** All cuts that HiGHS makes from one aggregated row are valid for the integer hull of that row. If the LP point lies in this hull, none of them can cut it off. The test looks for a proof before the row's bounds are substituted: it rounds the fractional integers at random so that each keeps its LP value on average, raises the lowest part of the row first, and asks whether the row is then exceeded by no more than its slacks allow. A row that passes is left alone, and the random number that the full code would have drawn is drawn. A comparison that is too close to call goes to the full code. Also called: hull test, `HighsTransformedLp::screen`, `nodecost-hull`, `RULE-hull.md`.
- **Evidence:** `2daea6905` on the 2x head `8295a31e6`. The path separator took 15% of the wall there at 8 threads (19 long files), and 97% of its calls of the cut code gave no cut. With the test every path is the same at 1 and 8 threads on the 69 allowed files. It stops 91.3% of 79.1 million calls, and a shadow build that ran each stopped call to its end found none that gives a cut or leaves another state. The counted critical path gets shorter by 7.6% of the wall (standard error 1.8 over the files, seeds 851 to 853, 57 pairs), most on n7-3 with 30.6% and aflow40b with 21.3%. Instructions: 0.926 pooled at 8 threads, 0.939 at 1, at most 1.0003 on a long file and 1.0014 on a corpus file. The coordinator scored the raw rows again and got the same figures.
- **Decision:** **Landed on `master` on 2026-12-25 in part A, [`2d12c4104`](https://github.com/mark-lawrenson/HiGHS/commit/2d12c41047d1346af9f5fc0498d61e9a48b662b0).** The ledger has its gates, the one that was missed, and the speed guard. All three lines set before the runs are met (at least 3.0% of the wall; the same path; no file above 1.01). The path check was repeated on the head of the next 2x stack, `b63765837`: `5c549f9d2` keeps every path there too, in 138 pairs of runs, and 738 shadow runs find no wrong stop. It is on that stack now, which has not been gated yet. 30.9% of the stopped time lies in the second and later cut rounds of a node: if CUT-56 ends those rounds sooner, that part of the saving goes with them. No test covers the tolerance for LP values outside their bounds; a looser one can lose a cut but can't make an answer wrong. For rows of the tableau and mod-k separators the same test saves under 0.6% each, so they don't use it.
- **Reopen if:** Not applicable, it landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a480-4221-75a4-9819-68514c05c3ca), CUT-36, CUT-22, CUT-56, PAR-54

### CUT-66 · The best cuts from splits on one binary, given for free at the root · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (dual-side root-gap thread)
- **Cross-examined by:** the coordinator (Opus 5.6) set the seeds, the node limit, the second ratio and the check of the starting point before any arm ran, and rescored all 216 runs with its own script: the same figures
- **Mechanism:** For the LP point and each fractional binary, one LP finds the most violated lift-and-project cut. This repeats until none is left or 120 s are over. The tight rows join the presolved model for good, and their making isn't charged. PRE-42 kept only bounds from probing, and CUT-17 and CUT-18 did not search for the best multipliers. Also called: RG-1, lift-and-project closure, `closure.py`.
- **Evidence:** `50d4ff859`, 1 thread, optimum given, heuristics off, zero gaps, at most 20,000 nodes, seeds 10 to 12, 36 permitted files that need more than 100 nodes with the optimum given, 216 runs. **One file falls under 100 nodes, aligninq (866 to 46). LP iterations 1.317 (1.082 to 1.597) over the 30 files that both arms finish.** Four files are no longer finished: g200x740, gsvm2rl3, misc07 and neos-1430701. Over complete closures 1.060 (0.984 to 1.139) and, with unfinished runs at what they had used, 1.490 (1.079 to 2.228). *Flaw:* on 10 files the arm started below HiGHS's own root bound, because HiGHS's root cuts were left out of the model. Without them the two closing ratios read 1.099 (0.991 to 1.206) and 1.752 (1.142 to 2.891), so the verdict stands. The closure adds more than 3 points of the gap to HiGHS's root on only two of the 10, mod011 and enlight8. *Not registered:* on the 15 finished files that started at least 5 points above HiGHS's root, nodes read 0.92 (0.56 to 1.34), and 1.13 (0.94 to 1.43) without aligninq.
- **Decision:** Killed by its line: fewer than 3 files under 100 nodes, and both ratios above 0.90 over complete closures. This closes rows from splits on one binary that stay in the model. It says nothing about splits on general integers or on several columns, which Gomory cuts are; TREE-77 counted those that close a node alone. 20 of the 36 closures stopped on their budget and are lower bounds.
- **Reopen if:** Two more permitted files from other sources fall under 100 nodes with these rows, as aligninq does. Or the rows are given together with HiGHS's root cuts and leave the LP when slack, and LP iterations then read at most 0.80.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a5a4-35f2-77b7-8922-ababce0f53a0), PRE-42, CUT-17, CUT-18, CUT-42, CUT-52

### CUT-67 · Take the hash of a coefficient from its bits · Landed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (thread on the time outside the node LP), which wrote the change
- **Cross-examined by:** the small-win batch (Opus 5.6) compared the old and the new hash, set the lines and counted; the coordinator (Opus 5.6) read the commit, found no fault and scored the logs and counter files with its own scripts: the same figures
- **Mechanism:** Every cut that is offered to a pool is hashed to find its copies, and so are the rows and columns in the search for parallel ones. For each coefficient the hash called `frexp` and `ldexp` to get the exponent and the 15 leading bits. For a normal number both are in its bits. No hash changes. CUT-64 kept the hash of a cut to save the second computation; this makes each one cheaper. Also called: `hash`, `double_hash_code`, patch C, rule R11.
- **Evidence:** `8eba913ee` on `5c549f9d2`, portable build, 19 long files, seed 0, 1 thread: 0.9957 of the instructions (geometric mean; pooled 0.9971), at most 0.9996, on rmatr100-p5. Lowest ran13x13 0.985, neos-1430701 0.988 and mkc1 0.992. The path is the same on 19 files at 1 thread and on 17 at 8. Together with LP-75 on `03addbab4` it is the same on all 69 allowed files at 1 and 8 threads. Old and new hash agree at both ends of all 67 million classes of normal numbers, on 200 million subnormal ones, and on zero, infinity and NaN.
- **Decision:** **Landed on `master` on 2026-12-25 in part A, [`2d12c4104`](https://github.com/mark-lawrenson/HiGHS/commit/2d12c41047d1346af9f5fc0498d61e9a48b662b0).** The ledger has its gates, the one that was missed, and the speed guard. It meets its line, set before the runs: the same path on every file, at most 0.998 of the instructions and no file above 1.01. It joins the 2x stack with LP-75: `c299d50cc` on `fdc6c6807`, the same patch, not built yet. No gate has run, and no time is claimed.
- **Reopen if:** Not applicable, it landed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), [first version](https://ampcode.com/threads/T-01a2a480-4221-75a4-9819-68514c05c3ca), CUT-64, LP-75

### CUT-69 · Stop the root cut loop earlier · Active

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (root-to-proof thread)
- **Cross-examined by:** the coordinator (Opus 5.6) scored the path again from the raw rows with a reader of its own, got the same figures and decided against a confirming run. A second Opus 5.6 thread ran the two halves apart, and the coordinator read the gates
- **Mechanism:** HiGHS ends the root cut loop after three rounds in a row without progress and, before the first restart, also at a round budget: twice the square root of log2 of the estimated tree size. Here two rounds without progress end it, or half the budget, by options alone (`mip_root_sepa_stall_rounds` 2, `mip_root_sepa_rounds_factor` 1). CUT-01 is the longer loop. Also called: arm `q0`, shorter cut loop, stall rounds, rounds factor, round budget.
- **Evidence:** 135 permitted files, 8 threads, seeds 0 to 2, counted critical path over the default of `8295a31e6`. The 107 files with a cut loop were run, the others count as unchanged, and sub-MIPs get the same settings. **The shorter loop reads 0.944 (0.916 to 0.971), and 0.951 without pigeon-08**, with 0.953, 0.955 and 0.925 at the three seeds. That meets the registered line for a lead: at most 0.95, the interval below 1, at most 0.97 without the best file, no group above 1.02 and no more unsolved runs (40 against 42). It reads 0.957 on the 81 files that close in 100 nodes, 0.925 on the 54 others and 0.969 on the 19 long files. At every seed 13 files are faster by more than a tenth, and one is slower by more than a tenth: neos-3046601-motu, at 1.23. **It saves serial work of the root and no LP iterations:** 1.010 (0.969 to 1.052), and 1.068 (0.980 to 1.191) on the long files. enlight8 takes 1.69 times the LP iterations and neos-3046601-motu 1.41 times, both above 1.2 at every seed. Nodes read 1.066 (0.980 to 1.159). *A split made after the reading:* the path reads 0.846 on the 22 files whose loop ends on the round budget at seed 0 or 1, and 0.965 on the other 113. At seed 2, which didn't form the split, it reads 0.881 and 0.934. LP iterations on the 22 read 0.994 (0.890 to 1.112), and 1.138 at seed 2 alone. **No fresh seed has confirmed the lead**, and `8295a31e6` is older than the next 2x stack. **The two halves apart, timed (`RULE-cut-effort.md`), on `0d5764a07`, node LP kernel on, 8 threads, seeds 2301 and 2302, alone on t1 and b4:** half the budget takes 0.964 (98.3%: 0.940 to 0.987) of the seconds on 151 files, 0.970 on the 60 new ones and 0.917 (0.867 to 0.969) on the 64 it reaches. LP iterations 0.997, no file above 1.25, 15 unfinished runs with it and 15 without. Two stalled rounds in place of three take 1.022 (0.975 to 1.071) and 1.090 of the LP iterations. *Counted again (`RULE-root-phase.md`), three seeds, on the same head with STR-11's telemetry:* half the budget reads 0.974 (0.951 to 0.997) of the path and 1.002 of the LP iterations. Two short files were flagged and ran again on ten fresh seeds, which decide alone: neos-3762025-ognon reads 0.856 (95%: 0.532 to 1.378) and bienst2 1.020 (0.823 to 1.266) of the path. Neither is confirmed as slower, so half the budget holds all six counted lines. *12 hard files:* all unsolved at 300 s with it and without it, so they say nothing about harm. *Guard* on n46 (`4b5823f81` on `3c1805375`): no battery says "slower" and no answer fails, but `long-bench-t8` compared a single pair. **At one thread the guard's long files read 1.236 (1.089 to 1.403) in seconds after one round, from two pairs, with 17 outside the bracket: not called slower, but leaning that way. A count on four fresh draws of the same files reads 1.024 (0.947 to 1.108) in LP iterations. A cost at one thread is neither shown nor ruled out.** *On n47 (`8c307acab` on `6e9ea9c64`):* 24 ctests, 906 unit cases, `light`, `light-t8` and `wide-t8` without a failure or a looser count, and on 69 files at 1 and 8 threads the path of n47 with the option set.
- **Decision:** Half the round budget (`mip_root_sepa_rounds_factor` 1) meets every line of the timed test and is accepted by the coordinator for the freeze build, on the head with the kernel. Not on `master`. The claim is 0.964 of the seconds at 8 threads with the node LP kernel on, and nothing for one thread or the kernel off. Two stalled rounds (`mip_root_sepa_stall_rounds` 2) are killed: they miss lines 1, 2, 4 and 5.
- **Reopen if:** Not closed. With the kernel off it needs a timed test of its own. A budget chosen for each model isn't worth one: the best choice in hindsight saves 0.3% over the fixed one.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a480-4bd0-74c6-a109-7fdfcd5d7a40), [diagnosis](https://ampcode.com/artifacts/root-to-proof-diagnosis-43b4ddde-a468-4fd7-8aa1-1c43cce551b5), CUT-01, TREE-75, PAR-69, [re-check of old verdicts](https://ampcode.com/threads/T-01a2aac0-80c4-76f1-8e72-65f95648635a), CUT-56

### CUT-68 · No new cut rounds at a node that a round's end cut out of its plunge · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (8-thread coordinator thread), for the Space's request of 2026-12-24
- **Cross-examined by:** nobody outside the thread yet
- **Mechanism:** At 8 threads a round's end or a node limit cuts a plunge, and each node that it puts aside gets new cut rounds when a worker takes it. One thread has no such ends: it separates at the start of a plunge of up to 100 nodes. So 8 threads separate at 1.17 to 1.61 times as many nodes, for each node of the tree, on the ten files with trees of over a thousand nodes. The change lets a plunge's 100 nodes go on: what is left of them is shared out among the nodes put aside, and a node with a share dives on without cut rounds. With that rule 8 threads separate as often as one thread, within 0.76 to 1.11. Also called: shared allowance, `cutsplit.py`, `RULE-cut-plunge.md` (a draft, never used).
- **Evidence:** Replays on `8295a31e6`, 16 long files, seeds 5901 to 5903, 8 threads. With the tree held fixed the rule leaves 0.887 (0.850 to 0.926) of the critical path in CPU seconds and 0.925 (0.903 to 0.948) in counted work, and spares 0.43 of the queued nodes. The path separator takes 0.46 of these cut rounds' seconds. With half of that gone (CUT-65) and CUT-56 on, 0.959 (0.948 to 0.971) is left. Free trees without any node cuts, a stronger change made of today's options, read 0.925 (0.757 to 1.130) of the counted path on 15 files where the replay says 0.839. Their nodes read 2.35 times and aflow40b 2.96 times the path. g200x740 was stopped by hand at 5.2 times the path and 9.1 times the LP iterations of today's whole solve. If the rule takes its share of that growth, 0.98 to 1.03 is left on top of CUT-56.
- **Decision:** Killed before any build. What CUT-65 and CUT-56 leave of the saving is about as large as the expected growth of the tree. No rule was registered and nothing was built.
- **Reopen if:** CUT-56 is killed for another reason than a larger tree, and a switch on the head that carries CUT-65 leaves at most 0.93 of the counted critical path with a free tree on g200x740, aflow40b, ran12x21 and ran13x13, the files that need their node cuts most.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d80b-7147-ac03-73c78a720d29), CUT-14, CUT-56, CUT-57, CUT-65, PAR-23, TREE-51

### CUT-70 · Substitute a variable bound whose controlling column is a general integer · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (thread on multi-column splits), from a reading of the separators
- **Cross-examined by:** the coordinator (Opus 5.6) read the rule and the scan before it ran, and asked what the 59 errors were
- **Mechanism:** Before it rounds a row, HiGHS replaces a continuous column x by its distance to a variable bound x ≤ u y, but keeps such bounds only where y is binary. With y a general integer, as in lots, trucks or batches, the same step could give rounding cuts for capacities in modules. Also called: scan D, `reach_d.py`, `rows3`, job `610-2`, general-integer variable bounds.
- **Evidence:** A scan, nothing solved or built. `50d4ff859` presolves each of the 685 permitted and unreserved pool files. **One file, neos4, has a row that holds three such columns or more, apart from the bounds themselves (2 rows).** Its 36 controlling columns are continuous in the file and become integers in presolve. 12 more files have such bounds, 10 to 9,020 of them, but never three in a row: splan1, four `snp`, two `shs`, neos-4335793-snake, neos-4306827-ravan, neos-4260495-otere, neos-4724674-aorere and rout. 59 files gave an error. HiGHS can't read 48 of them, and the other 11 ran into the time limits of the scan (ledger).
- **Decision:** Killed for lack of reach by its rule: fewer than five files, or fewer than three families. The scan takes the whole model after presolve. Where presolve stopped at its limit of 60 s, it takes the model as far as presolve had got, and it doesn't record which files those are.
- **Reopen if:** Permitted files turn up, from three families or more, in which several continuous columns with such bounds share a row, as in network design with modules of capacity. `reach_d.py` finds them.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a6ed-c372-76e3-aec1-6bf124b2a946), CUT-53, CUT-54, TREE-77

### CUT-71 · Bounds from overlapping clusters of rows, solved as small MIPs · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (hard-model thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the score files of the deciding test and found the same figures, but recomputed no bound. SCIP 10.0 confirms one bound, the 18 of neos-933562; no second solver has checked another. No other thread has attacked the idea.
- **Mechanism:** CUT-62 and CUT-63 need blocks that share no column. Here the rows are split into clusters that may share columns. Cluster S gets the objective `pi_S A_S` plus a share of the reduced costs and is solved as a small MIP over its own rows and some neighbouring ones. Its dual bound is valid for the whole model, and the bounds of all clusters add up. The bound may only end a solve or fix columns, because such rows in the LP make a tree dearer (CUT-62; prod1 here, one seed: 193,592 nodes and unfinished, against 40,131). It differs from TREE-39 by the overlap and by running at the root only, from TREE-40 by adding the clusters' bounds up, and from LP-48 by solving MIPs. Also called: cluster bounds, `cluster.py`, `cluster2.py`, root2.
- **Evidence:** 31 seen files. *One of them, rocococ11-011100, was banned on 2026-12-25, after these runs: it is in version 1 of the MIPLIB 2017 benchmark set.* The bound gained nothing on it in the pilot or in the deciding test. Scored again without it, the 30 others give the same files, the same shares and the same decision.

  **Pilot**, upstream 1.16.1, 1 thread, four settings, the best picked afterwards: on 11 files the bound closes at least 10% of what HiGHS's root leaves. Four beat the bound of the plain tree after 60 s: neos-933562, nsa, berlin_5_8_0 and neos-3665875-lesum.

  **Deciding test**, `a4c26e36e` with a probe, 8 threads, 60 s, seed 0, one setting fixed beforehand, from HiGHS's own root LP with its cuts. A file counts if the bound closes at least 10% of the gap that the tree leaves when the bound is ready. Three files count beyond the six named beforehand, so the line to go on was met.

  | file | share when ready | ready after | share at 60 s, clusters charged | binaries fixed |
  |---|---|---|---|---|
  | neos-631517 | 0.95 | 43.0 s | 0.94 | 0 of 852 |
  | nsa | 0.55 | 2.4 s | 0.25 | 0 of 36 |
  | berlin_5_8_0 | 0.19 | 62.6 s | not ready | 0 of 794 |
  | neos-3660371-kurow, new | 0.18 | 30.4 s | 0.07 | 0 of 140 |
  | neos-691058, new | 0.21 | 66.7 s | not ready | 0 of 1,288 |
  | mkc1, new | 1.00 | 1.1 s | the tree finishes in 7.3 s | 15 of 2,485 |

  **The bound ends no solve on any of the 31 files.** *The two columns on the right were read after the result was known.* Binaries are fixed by the cluster MIPs against the incumbent that the tree had. Reduced costs of the LP with the cluster rows fix none on any of the six. With the clusters charged, prod1 takes 1.15 times its time.

  **What a fixed rule finds depends on the clusters.** On neos-933562, with the pilot's eight clusters, three prove the optimum of 18 within 60 s (one seed) and two within 30 s; the quickest takes 6 to 15 s on 3 of 3 seeds, and SCIP 148 s. The fixed setting picks a block structure there and gets nothing. It gets nothing either on neos-3665875-lesum and neos-4650160-yukon. HiGHS 1.16.1 alone finishes neos-933562 in 145 s at one thread (one seed), so that file is slow and not stuck.
- **Decision:** Parked by the coordinator on 2026-12-25 against a met line, after the result was read. The line asked only whether a rule for unseen files is worth writing. The bound ends no solve, only nsa and neos-631517 keep 10% at the limit once the clusters are charged, and CUT-63 has both. prod1 at 1.146 misses the 1.05 that the draft rule asks for. That wasn't worth 28 thread-hours. **The 40 files of the draft (`RULE-UNSEEN.md`, never registered) are unread: no cluster bound was computed on them, so nothing is known about them.**
- **Reopen if:** A way to choose clusters, fixed beforehand, brings the bound to the optimum on two stalled files that CUT-62 and CUT-63 don't reach. Or the bound is used at open nodes and prunes there.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), CUT-62, CUT-63, TREE-39, TREE-40, LP-48

### CUT-72 · The Dantzig-Wolfe bound beside the tree, proven before it ends a solve · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (hard-model thread), from CUT-62 and CUT-63
- **Cross-examined by:** nobody yet
- **Mechanism:** CUT-62 and CUT-63 found that the bound of a block structure reaches the optimum on several files that stall, and that its rows in the LP make a tree dearer. So nothing enters the LP here. When the search has done five counted seconds of work, HiGHS looks for rows whose removal leaves many small blocks, prices those rows by column generation, and solves each block as a small MIP. Equal blocks are solved once. All of this takes a sixteenth of the search's work while nobody knows whether the best prices can pass the incumbent, a quarter if they can, a thirty-second if not, and up to as much as the search while the bound rises fast. The search never uses the bound. It ends only when the bound is proven to pass the incumbent. The MIPs of the blocks can be wrong by HiGHS's tolerances, so they don't count as a proof: each block gets a search tree of its own, and row multipliers with rounding charged close its leaves. `mip_block_bound_proof_file` writes the trees, and a separate program replays them in exact rationals. Also called: block bound, `mip_block_bound`, `HighsBlockBound`, `proofcheck.py`.
- **Evidence:** `53cf62454` on `277735a19`, not pushed. **On its count it ends no solve.** Of 163 permitted files that it had never run on, 29 keep a structure (8 threads, 300 s): 10 of these end with and without the bound, 19 with neither, and no file is lost. On four of the 19 it closes much of the gap that the tree leaves, on one seed: neos-3695882-vesdre 0.91, neos-3581454-haast 0.54, shiftreg2-7 0.44, and neos-4650160-yukon all but 7e-5 of 2.5. On yukon the proof was not finished at 300 s.
  It costs too much as well. chromaticindex128-5 takes 1.254 of the time over five seeds. One LP over the blocks takes 33 to 71 s on the three snp files, and these LPs took 137 to 207 s of each solve. Two of the three had kept no structure by then.
  Development runs, 8 threads, one seed: seven of nine files that stalled in earlier runs end with an exact proof, in 3 to 62 s (ticino, dieze, neos-826650, nsa and three of the four cvs files). neos-631517 stops 0.0001% short of the optimum, and cvs08r139-94 far from it. **Without a kept structure the search is the same:** equal nodes and LP iterations on 74 of 74 files at 8 threads and 70 of 70 at 1 thread. Where one is kept and doesn't help, a file at 1 thread takes up to 1.20 of the time. The harness had no failure in eight batteries with the bound from the start of the search, and a checker refused all 67 proofs that were spoiled on purpose. **A fault on the way:** in builds before `53cf62454` the unproven bound could end a search when a new solution met it. Six of 150 generated models showed it with the proofs switched off, none since the repair, and no wrong answer was seen.
  **A second fault, found after the verdict (2026-12-26): the count leaves 50 files undecided.** The build judges a block structure by the value of its LP over the blocks. While the prices are held in a box that value is no ceiling, and two rules didn't look at the box. The first drops a structure whose value is too low against the tree. On the first seed it dropped the last structure of 36 files that way. The second picks between structures that compete. On 31 of the 49 files with several, a loser still had its box active. Together that is 50 files, 17 of them by both rules, and 21 are among the 29 above. Sixteen of the 50 end anyway, 34 don't. The counts of CUT-62 and CUT-63 have a block bound for 11 of the 34 and none for the other 23 ([`bb2-files.tsv`](../block-bound/bb2-files.tsv)). On allcolor10 and allcolor58 that bound equals the first LP and the optimum, so blocks can't help there. One of the 11 is neos-1593097. There the build took the wrong one of two structures and dropped it after 0.5 s at a bound of 4424, where CUT-62 has 23,135.99, which is the optimum. **The repair takes two conditions** (`22704b004` and `a574e6eef` on `53cf62454`, not pushed). With both, neos-1593097 ends at the optimum on 5 of 5 seeds in 31 to 50 s, and `proofcheck.py` accepts all five proofs; with the bound off all five seeds time out at 300 s. The first condition alone leaves seed 7201 unfinished. These runs are exploratory, 8 threads and 300 s, on the file where the faults were found. graph20-80-1rand was never looked at: its search was still at the root after 300 s, and the detector waits for five counted seconds of tree search.
- **Decision:** Killed as built: 29 unseen files kept a structure at least for a while, none ends because of it, and the cost lines are missed. This sinks the build and not the bound, which still ends the development files. The count says nothing about the 50 files that the two rules left undecided. A count of the repaired build is registered as bb2 ([`RULE-bb2.md`](../block-bound/RULE-bb2.md)).
- **Reopen if:** The proof gets cheap enough to end yukon on 4 of 5 seeds, or a build with both rules repaired ends two permitted files from two MIPLIB groups that time out on the current head without it. The 49 other files that this count left undecided may be among them. Development files may not, nor neos-1593097, on which the faults were found. Either way the LPs over the blocks need a limit first. One is written and was tried on development files only (`LIMIT.md`, sha256 `dfe3f390…`).
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), CUT-62, CUT-63, TREE-39, LP-48

### CUT-73 · Rows for chains of ordered times, optional boxes and shared arcs · Parked

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (hard-model thread), tested by a subagent of the thread
- **Cross-examined by:** nobody outside the thread
- **Mechanism:** Three structures whose LP bound one to 14 rows close. (1) *Chains:* rows `t_j >= t_i + w` with w > 0, switched on by a binary `x_ij`, where at most one chosen arc enters and at most one leaves each time. For a set S of times, with p_j the least weight into j and H the window, `x(A(S)) <= |S| - max(1, ceil(sum p / H))`. (2) *Optional boxes in one line:* if every two chosen boxes must be ordered, `sum p_i z_i <= H`. (3) *Demands that share undirected arcs:* contract the nodes into classes, then the arcs between classes number at least the classes less the components of the demand graph. Also called: structural rows, chain rows, `detect.py`, `chain.py`, `pig.py`, `part.py`.
- **Evidence:** 72 permitted files that stall for 60 s at one thread. Rows were added to the model text and solved by `1bf797e86`, 1 thread, one seed, on a machine with other work. **Six files end at the root:** neos-5140963-mincio with 14 rows, pigeon-13, pigeon-16 and pigeon-20 with one row each, neos-1330346 and neos-1324574 with rows of the third kind. Without the rows none of the six ends. They come from three sources. On berlin_5_8_0, neos-3660371-kurow and neos-3665875-lesum other rows raise the bound and end nothing. **Reach:** of 95 models, the chain is in one, shared arcs in two, and the box form was found in three pigeons by reading, not by a detector. That detector missed chains whose times come in copies, one a vehicle. A scan of 761 permitted texts (`reach2.py`, `reach3.py` in [`subtour-rows`](../subtour-rows/LINES.md)) finds the chain in 13 files that HiGHS reads, and order rows of the pigeons' shape, nine entries with optional jobs, in pigeon models only. **Where the rows come from:** all are read off the model's own rows, without an optimum or a known bound. The pigeon row says that at most 12, 15 or 19 jobs of length 10, which must run one after another, fit in the window.
- **Decision:** Parked for kinds 2 and 3: about 250 lines for each, and one or two known sources. Nothing was built. Kind 1 goes on as CUT-79.
- **Reopen if:** for the box form, order rows with optional jobs turn up in a permitted file of another source than the pigeons. For the shared arcs, `detect.py` finds them in permitted files of two more sources, and the rows close half of what the root leaves there over five seeds.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), CUT-26, CUT-38, CUT-39, CUT-44, CUT-60, CUT-79, PRE-39

### CUT-74 · Cuts from the leaves of a partial tree, then a new tree · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (hard-model thread), tested by a subagent of the thread
- **Cross-examined by:** nobody outside the thread
- **Mechanism:** Grow a tree of K leaves, cut the root LP to the hull of the leaves' LPs, and begin a new tree from the higher root. CUT-66 did this with splits on one row. Also called: tree cuts, V-polyhedral cuts, `ideal.py`.
- **Evidence:** 18 of 72 stalled permitted files, presolved models with HiGHS's root cuts where they could be captured (10 files), the optimum as cutoff, strong branching on ten candidates, 1 thread. As a ceiling, each node of the second tree got the best bound over the first tree's leaves, which is every such cut for nothing. **On seven files the ceiling with 2K leaves in total does about as much as one tree of 2K leaves, and less than one of 4K leaves on six.** Examples, as shares of the gap that the root cuts leave: gen-ip021 0.132 against 0.133 and 0.175; prod2 0.471 against 0.463 and 0.550; neos-1112787 0.771 against 0.780 and 0.806. Real cuts did worse than a plain tree of equal LP iterations on gen-ip021, gen-ip036, prod2 and neos-3072252-nete.
- **Decision:** Killed: no file of the 72 would end by it, even with free cuts.
- **Reopen if:** With free cuts, 16 leaves and then 16 more beat one tree of 128 leaves on two files from two sources.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), CUT-18, CUT-62, CUT-66, TREE-28

### CUT-75 · Rounding residue that rejects Gomory rows · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (hard-model thread), tested by a subagent of the thread
- **Cross-examined by:** nobody outside the thread
- **Mechanism:** `HighsLpAggregator` keeps entries of 1e-10 to 1e-19 on columns with large or infinite bounds. The tableau separator then rejects the row for a ratio of coefficients above 1e6. In the first round of creuse and gsvm2rl5 that is every row. The repair drops such an entry and moves the side by what it could be worth. It is the `res` arm of CUT-52 with a tighter limit.
- **Evidence:** 1 thread, one seed, the optimum as cutoff in the trees, `1bf797e86` changed in memory. The repair lifts the root of creuse from 19.067 to 20.254 (optimum 20.571) and that of gsvm2rl5 from 0.20 to 0.80 (optimum 5.42). **Neither file ends, and gsvm2rl5's tree is no further after 123,000 LP iterations** (1.19 against 1.31). With SCIP's own root rows creuse ends on 3 of 3 seeds, so its Gomory cuts are better for a reason that wasn't found. The number of cuts changes on 4 of 68 stalled files.
  SCIP's root was read on the same files. It is ahead by cover and flow cover cuts on bienst2 and breastcancer-regularized and by multi-commodity cuts on ta1-UUM, and its rows end none of those within 60 s.
- **Decision:** Killed for this purpose: two files with a higher root and no solve ended.
- **Reopen if:** Someone finds what makes SCIP's Gomory cuts on creuse stronger, or the repair ends one of creuse, gsvm2rl5, a2c1s1 and arki001 on 3 of 5 seeds.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), CUT-44, CUT-52, TREE-73

### CUT-76 · Cheaper rows for the path separator, same path · Landed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (thread on ideas outside the node LP kernel), from a profile of the 19 long files
- **Cross-examined by:** the coordinator (Opus 5.6) read the commits and found no fault
- **Mechanism:** Four commits. (1) Most paths of rows end without a cut, because the right side of their first or second row can't give one. Bounds on that right side show this before the rows are transformed, so the path ends there. (2) `transform()` reads what becomes of a column from the terms that the row screen of CUT-65 has stored, and works it out again only for the rest. (3) `getCurrentAggregation()` read each sum twice, once to drop terms that are almost zero and once to copy the rest. One pass does both and keeps the order. (4) The rows of a path are copied into the memory of the path before. Also called: `endsEarly`, `boundPathRhs`, stored terms, `land/five`, `samepath/five`.
- **Evidence:** `3609a0f2d` on `master` `cab5057b5`, together with HEUR-60: 0.98652 of the instructions pooled on the 19 long files at 1 thread with the node LP kernel on, 0.99472 with it off, no file above 0.9986. The path is the same on 69 files at 1 and 8 threads. The old code run beside the new differs in none of 6.4 million calls of `transform()` and 15.2 million of the aggregation, and none of the 1.16 million paths that end early gives a cut. Alone, on the older base `ea7d1f04b` with the kernel on: 0.99595 for (1), 0.99577 for (2), 0.99712 for (3) and 0.99992 for (4), almost nothing.
- **Decision:** **Landed on `master` on 2026-12-26, [`977c8cade`](https://github.com/mark-lawrenson/HiGHS/commit/977c8cade125ebe352cb5ef8199cf0c9a2de5811).** Every line is met, and so is the coordinator's speed guard: no battery says "slower".
- **Reopen if:** a repair changes how `transform()` treats a column. `setScreenTerms()` and `setPathTerm()` have to follow it, and the check that runs old and new code side by side shows whether they do.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), CUT-65, CUT-36, CUT-77, CUT-78, HEUR-60

### CUT-77 · Screen a base row and its negation in one pass · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (thread on ideas outside the node LP kernel), which wrote it
- **Cross-examined by:** the coordinator (Opus 5.6) read the commit and found no fault. The count decided
- **Mechanism:** The path separator offers each aggregated row twice, as it is and negated. One pass over the columns can add up the screen of CUT-65 for both signs. Also called: two-sided screen, `s8`, `a1713347f`.
- **Evidence:** `a1713347f` on `65090dc18`, the withdrawn head without it, 19 long files, 1 thread, kernel on: the same path on all of them, 1.00159 of the instructions pooled and 1.00141 as a geometric mean. n7-3 reads 0.984; mkc1 1.015, ran12x21 1.008 and ran13x13 1.008. In the orb, on dcmulti and gt2 alone, it had looked like a saving.
- **Decision:** Killed. The line asked for a saving above the noise and no file above 1.01. My guess at the cause, not measured: when one side is settled early, the pass still carries both.
- **Reopen if:** a version ends each side alone as early as the one-sided screen does, and mkc1 is counted first.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), CUT-65, CUT-76

### CUT-78 · Give up a scale of the cMIR search once it can't beat the best one · Killed

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (thread on ideas outside the node LP kernel), which wrote it
- **Cross-examined by:** none recorded
- **Mechanism:** The cMIR search tries several scales of a row. While the violation of one is added up, a bound on what the rest can add may show that it can't win. Also called: cMIR early stop, `s1`, `s9`, `f45658597`, `32bcc7250`.
- **Evidence:** The first form, `f45658597`, took another path on 6 of 19 long files, because its bound fails when the best efficacy starts below zero, and 1.0115 of the instructions on air04. The repaired form agrees with the old search on random rows, and saves nothing on gt2, dcmulti and flugpl. It didn't run on the long files.
- **Decision:** Killed by the author before its registered run: the wrong form was already above the limit of 1.01 on air04, and the repair adds a test to it.
- **Reopen if:** a profile shows that most of the search's time goes to scales that lose by a wide margin.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), CUT-76

### CUT-79 · Subtour rows over sets of places, from order times with big-M · Active

- **Theme:** Cuts
- **Proposed by:** Opus 5.6 (hard-model thread), from kind 1 of CUT-73
- **Cross-examined by:** none recorded
- **Mechanism:** Models of tours and vehicle routes keep the order with rows `t_j >= t_i + w`, w > 0, that a binary `x_ij` switches on through a big-M. Chosen arcs raise the time, so they form no cycle, and at most one enters each place. Then `x(A(S)) <= |S| - 1` for every set S of places. A place is a set of times, one a vehicle, of which one at-most-one row shows that one copy at most is used, directly or through up to three balance rows. The rows are separated by minimum cut at the root. `HighsPathSeparator` adds up rows along a path and closes simple cycles only, `HighsMachineSchedSeparator` wants one binary for both orders of a pair, and `HighsNetworkCutSeparator` wants flow columns. Also called: Miller-Tucker-Zemlin rows, MTZ, subtour elimination, chain rows, `reach3.py`, `subtour.py`.
- **Evidence:** Exploratory, one seed, 1 thread, `1bf797e86`, rows added to the model text, bound at the end of the root without and with them: neos-5261882-treska 29,777 and 40,086 (best known 51,615), ns1702808 4,120 and 6,000, neos-5140963-mincio 10,488 and 14,393, which is the optimum, neos-3209519-ruhr 362.69 and 362.98. Every cycle row of any length leaves mincio's LP at 9,921.5. **Reach:** of 761 permitted texts, 18 hold a strong component of three or more places. HiGHS can't read five of them for their section INDICATORS, four are those above, and nine are left for the count. A second look with the registered script added neos-3572885-glina, and 108 larger texts added ns2137859. **Rows checked:** all 2,954 rows that the separator adds to 7,000 small random models hold in their model, and eight planted faults are seen (`fuzz.py`, `mutants.sh`). Weak spot: only 23 of these rows come from the 2,000 models with separate arrival and departure times.
- **Decision:** Built under the second exception as `HighsSubtourSeparator`, `e78502b04` on n46, off by default (`mip_subtour_cuts`). Of the five parts of [`LINES.md`](../subtour-rows/LINES.md), part 2 is met: 68 of 68 files take the same path at 1 and 8 threads, and the structure is found on none. **Part 1, first look, not met:** seeds 7901 to 7905, LP iterations 0.472 (0.268 to 0.833) against a whole interval below 0.70, no failed answer; time over the 100 models 599 s without the rows and 515 s with them, and the benchmark calls no seed faster. A second and last look on seeds 9901 to 9920 decides alone, with a 97.5% interval, and a miss parks this entry. Parts 3 and 4 are not read yet; [`ADDENDUM.md`](../subtour-rows/ADDENDUM.md) closes the list of files.
- **Reopen if:** not closed.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), CUT-73, CUT-39, CUT-26, CUT-44, SYM-04
