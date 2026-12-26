# Parallel search

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### PAR-01 · Early round end at dive boundaries · Landed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (parallel worker P), as the repair for the half-finisher round end
- **Cross-examined by:** Opus 5.6 re-read the old kills, built the first prototype and added a lookahead, because the registered rule makes workers wait
- **Mechanism:** Once 4 of 8 workers have finished their prepared nodes, each other worker stops at its next dive boundary, inside a plunge, and its open nodes go back to the queue. Work clocks decide, so the search stays deterministic. Also called: dive-boundary round end, roadmap rank 1 repair, `k8db`, `k8dbl`.
- **Evidence:** With eight prepared nodes it reads 0.835 (0.769 to 0.906) of master's critical path, a count, with LP iterations 1.062: 17 files, 3 seeds, 8 threads, worker's figures. The round end on top of eight nodes reads 0.920. marne reads 1.232, and neos-885086 seed 2 hit the limit where master finished; that file and ab67-40-100 are not scored. First wall timing of the prototype, 19 files and 3 seeds: both changes 0.927 (0.831 to 1.034) of master, eight nodes alone 0.944 (0.878 to 1.015), and the round end on top of eight nodes 0.982 (0.929 to 1.037). neos-885086 reads 1.81 and marne 1.35. On ten fresh seeds neither file loses. Second timing, 19 files, seeds 16-21: both changes 0.921 (0.873 to 0.971) of master, the round end on top of eight nodes 0.931 (0.890 to 0.973), eight nodes alone 0.990 (0.924 to 1.061), the same build twice 1.018 (0.997 to 1.039). Leaving out one file moves the first between 0.911 and 0.934. neos-885086 stays erratic: both changes take 896 s on one seed where master takes 180 s, and summed over all runs both take 5,599 s against 5,421 s. **Clean build** `24e70f952`, 19 files, seeds 3-5: 0.901 (0.833 to 0.974) of master `adf216d8f`, LP iterations 1.019 (0.951 to 1.092), the same build twice 1.008 (0.990 to 1.027), all 171 answers optimal and equal.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`9e04c6947`](https://github.com/mark-lawrenson/HiGHS/commit/9e04c69474f2f74257b30102c7f92162b0ad9483); PAR-57 has since replaced its clock. The clean build had passed its line on seeds 3-5 (at most 0.97). It got no `speedup t8` of its own. Eight nodes alone showed no speedup on seeds 16-21, so they are worth keeping only together with the round end.
- **Reopen if:** Workers wait at the end of a round again. Sync time is not where the counted gain went: it is 2.1% of wall on master and 2.3% with both changes.
- **Links:** [ledger L145](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L145), [ledger L154](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L154), [thread](https://ampcode.com/threads/T-01a29ac1-47ee-72bd-802b-df9c27e391be), [thread](https://ampcode.com/threads/T-01a29a72-32f6-717d-ab0a-cd4f61d48e27)

### PAR-02 · Why 8 threads do more work than 1: worker start-up and shared pseudocosts · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (work-inflation oracle, then the T4 diagnostic)
- **Cross-examined by:** Opus 5.5 tested the first two repairs; Opus 5.6 is isolating the cause
- **Mechanism:** The 8-thread tree is larger. The current suspect is that workers start without shared pseudocosts and each pays for them again. Also called: 8-thread work inflation, T4, proof-tree gap, ramp-up study.
- **Evidence:** With opportunistic search on, 23 long models and 3 seeds a side, 8 threads took 1.73 times (1.50 to 2.01) the core-seconds of 1, nodes 1.47 and LP iterations 1.59; removing all of it is worth 1.51 times in wall. A finished count loads one part of a 100-node serial warm-up at a time, on 18 long files at 8 threads, and leaves out the warm-up's own cost. Critical path over master on seeds 3-5, seeds 6-8 and all six: pseudocosts 0.925, 1.039 and 0.980 (0.864 to 1.113); open nodes with the incumbent 0.913, 0.984 and 0.948 (0.823 to 1.092); incumbent alone 1.018, 0.985 and 1.001. On seeds 3-5 only: cuts 1.013, conflicts 1.003, everything together 0.820 (0.736 to 0.913). The cuts test was weak, because none of the warm-up's new cuts were in its LP. A count by Fable 5.2 (17 long files, seed 0, first 1,024 nodes or 90 s) names a mechanism: the strong-branching budget is already spent at 59.8% of branching decisions at 8 threads and 31.6% at 1, and the chosen column has a direction never tried in 37.7% and 23.9%. Workers check the budget against the last sync, so together they overspend it early. Tested since with heuristics off (the optimum was meant to be given and was not, see MEAS-10), on 10 files and seeds 0-1 with simulated threads: spending the budget early is mostly a symptom. A quarter budget at 1 thread is spent at 47% of decisions, more than the 37% at 8 threads, and nodes grow by only 3%, or 12% on 13 files and seeds 5-6 (line: 15%). Four times the budget on both sides leaves nodes at 1.46 and LP iterations at 1.54, against 1.55 and 1.49. A partial effect on some models is not excluded.
- **Decision:** Killed by its line, written before any diagnostic run: a part at 0.95 or below had to repeat under 0.97 on seeds 6-8, stay at 0.95 or below over six seeds, and stay there with an eighth of the warm-up's cost added. Pseudocosts fail all three. Open nodes fail the first (0.984) and the last (0.976). This rejects supplying one part of the warm-up. It does not explain the extra work at 8 threads, whose cause is still not isolated. Counts only, on `cc9d0efb8` without A1 and T1.
- **Reopen if:** There is a way to build the whole warm-up state while all eight workers are busy. Everything together reads 0.847 (0.761 to 0.944) with an eighth of the cost, but 1.031 with all of it, on seeds 3-5 only, so repeat it on fresh seeds first. A shared or larger strong-branching budget, no cut-pool ageing at the sync and shorter first rounds have been tried without gain.
- **Links:** [ledger L51](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L51), [ledger L230](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L230), [write-up](https://ampcode.com/artifacts/8-thread-work-inflation-3bf8b685-4ba9-4f03-8d15-8ee440938241), [thread](https://ampcode.com/threads/T-01a28c97-3fd3-7341-bbe4-494ba43c6c42), [thread](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3), [thread](https://ampcode.com/threads/T-01a29aa5-bfe4-761b-83f6-e1e59f863ef0), [Opus 5.6 round two](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### PAR-03 · Stack of parked gains: eight prepared nodes, S2 and Track 1 · Landed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (research coordination)
- **Cross-examined by:** none recorded
- **Mechanism:** Build one candidate from changes that were each too small or too noisy to accept alone, and check whether their gains multiply. The parts are I1 (`9e08c98b3`, PAR-04), S2 node selection (`e0427fef2`), the Track 1 primal engine (`9c3c06e25`), A1 with T1 (`8432df2c4`) and network cuts (`f2780a1dd`). Warm node installs (LP-02) follow once their rebase is gated.
- **Evidence:** Stage A, `cc9d0efb8`, 19 long files, seeds 0-2, 8 threads, wall over master: I1 0.952 (0.881 to 1.028), S2 0.978 (0.922 to 1.037), Track 1 0.945 (0.875 to 1.021), the three together 0.912 (0.832 to 1.0004). LP iterations of the stack 1.040, without discarded work. By seed the stack reads 0.821, 0.880 and 1.051. On neos-885086 at seed 2 it took 911 s against 74 s. Stage B, the stack over the stack without one part, same files and seeds: I1 0.981 (0.874 to 1.100), S2 0.962 (0.905 to 1.023), Track 1 0.994 (0.946 to 1.044). The loss on neos-885086 needs I1 and Track 1 together. Earlier single readings, each against the fork. I1: long-bench-t8 0.9629 (0.8808 to 1.0218). S2: 0.95337 (0.89040 to 1.02078) against a line of 0.95. Track 1 at 8 threads: corpus 0.9799 (0.9575 to 0.9993), long 0.9946 (0.9543 to 1.0318). The rebased I1 matches its old counts on 33 of 33 runs. Stage C, `e1f08c451` (seven parts, no round end) over `adf216d8f`, 19 long files, fresh seeds 3-5, 8 threads: wall 0.751 (0.623 to 0.906), LP iterations 0.799 (0.663 to 0.964). By seed 0.734, 0.761 and 0.758. The base against itself reads 1.007 (1.0001 to 1.014). The gain sits in a few files: without mc7, qiu and neos-885086 it is 0.860 (0.753 to 0.981). Without warm installs the stack reads 0.810 (0.680 to 0.966).
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`34f328930`](https://github.com/mark-lawrenson/HiGHS/commit/34f3289308ac89964aff404f5e5a3a260ce95638): by then the stack also held the node LP kernel (LP-64), PAR-57 and the lanes (HEUR-37). The verdict is that of the whole (MEAS-01), and these parts have no figure of their own. *Before that:* stage C was the first reading whose interval stays below 1. It is a development reading on files everyone has seen, not a claim: at twice its width the interval still reaches 1.09. Stage A had read 0.912 with three parts, and stage B showed no part to suspect. The early round end (PAR-01) joined it, and the weight carry (LP-05) left it when the kernel came in. The parked shift change is left out because it measured 0.9992.
- **Reopen if:** One of its parts has to be judged alone.
- **Links:** [ledger L24](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L24), [ledger L252](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L252), [thread](https://ampcode.com/threads/T-01a29aa5-cefd-7630-9083-dae4a32af85b)

### PAR-04 · Eight prepared nodes per worker per round · Landed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (parallel MIP scaling worker); the idle-core analysis (Opus 5.5) proposed it again as item I1
- **Cross-examined by:** Sol 6.1 ran the dedicated timing; Opus 5.6 judged that verdict too weak to refute the gain
- **Mechanism:** Give each worker up to eight nodes a round instead of two, so one whose plunges end early takes the next node and doesn't wait at the barrier. Also called: I1, prep8, `mip_search_prepared_nodes`, `9e08c98b3`.
- **Evidence:** Barrier waits by workers that ran out of nodes are 18.4% of 8-thread capacity. Direct wall time against two nodes, 11 long files and 3 seeds: 0.874 (0.825 to 0.925). Dedicated long-bench-t8: 0.9629 (0.8808 to 1.0218), 18 pairs, 4 rounds. An earlier `speedup t8` read 0.968 (0.913 to 1.019). The latest critical-path count is 0.8742. The latest wall timing, 19 files and 3 seeds, reads 0.944 (0.878 to 1.015): 0.894 (0.822 to 0.973) on the 11 older files and 1.017 (0.892 to 1.159) on the 8 refills, so the gain is not shown to transfer.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`c158bdfe7`](https://github.com/mark-lawrenson/HiGHS/commit/c158bdfe707166c9cee5102d62f6c258530b4a05), with PAR-01. Alone it is not shown to help: `speedup t8` did not say "faster", which a true 0.874 would have passed in only 9 to 11% of cases.
- **Reopen if:** A figure for it alone is wanted. That needs a fixed-round verdict with enough rounds.
- **Links:** [ledger L53](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L53), [ledger L252](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L252), [thread](https://ampcode.com/threads/T-01a287da-4bf3-76e9-8368-3d4c1b24f003), [idle cores report](https://ampcode.com/artifacts/idle-cores-at-8-threads-0b4c0852-8f56-4a6f-bf40-27fe1ead3c14), [thread](https://ampcode.com/threads/T-01a294da-0357-71bc-849b-53a92f34c4ad), [thread](https://ampcode.com/threads/T-01a29ac1-47ee-72bd-802b-df9c27e391be)

### PAR-05 · LP-iteration budget per worker per round · Parked

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (tree and 8-thread gap hunt)
- **Cross-examined by:** Opus 5.6 repeated it on seeds 3 to 5
- **Mechanism:** A worker starts no further plunge once its LP iterations in the round pass 150% of the mean, so one busy worker holds up the barrier less. Also called: T3, 150% round LP budget, RoundMaxLP budget.
- **Evidence:** Counts at 8 threads on the long files, on top of A1 and T1. Seeds 0 to 2: the slowest worker's LP iterations summed over rounds 0.958 (0.924 to 0.992), total LP iterations 1.015. Seeds 3 to 5, 52 pairs: 0.949 (0.921 to 0.977) and 0.993 (0.974 to 1.013). Critical-path LP over six seeds and 106 pairs is 0.963 (0.937 to 0.991 over models).
- **Decision:** It passed the brief's kill line on fresh seeds but missed the worker's 0.95 keep line on the critical path. It waits on the shelf for a stack, without wall timing.
- **Reopen if:** A stack is built. The dive-boundary round end attacks the same wait, so test this again on top of it rather than alone.
- **Links:** [thread](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3), [thread](https://ampcode.com/threads/T-01a29a62-6367-7525-a303-0d083b472d37)

### PAR-06 · Suspended plunges across rounds with two prepared nodes · Parked

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (deterministic parallel efficiency track)
- **Cross-examined by:** The coordinator (Opus 5.5) checked the control behind the park and found it correct
- **Mechanism:** Each round ends at an equal work budget. A worker keeps its unfinished plunge and resumes it next round, so nobody waits for one long plunge. The work clock counts LP work plus a factor term.
- **Evidence:** 12-file draw, seeds 0 to 2, 8 threads, deterministic: time 0.971 over the 10 files with a solve, by seed 1.018, 0.956 and 0.938. The seed null has a standard deviation of 7.4%. Per file it runs from 0.841 to 1.041. In an earlier form, 8 prepared nodes added 12.7% nodes and 15.5% stale evaluations; 2 added about 3%.
- **Decision:** Parked because the reading is inside seed noise. The clock became rule 1 of the tree-search rebuild, which was later rejected.
- **Reopen if:** The dive-boundary round end (PAR-01) saves wall time and long plunges still set the round length.
- **Links:** [ledger L236](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L236), [thread](https://ampcode.com/threads/T-01a29037-13a7-7340-adc8-6323794a403b)

### PAR-07 · Idle threads solve strong-branching LPs during ramp-up · Parked

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (research coordination)
- **Cross-examined by:** none recorded
- **Mechanism:** While the tree is too narrow for 8 workers, spare threads solve strong-branching LPs. It works only inside `mip_opportunistic_search`, on models of 200 columns or more. Also called: Track B Part 1, `b8c6d96`.
- **Evidence:** Together with PAR-08's root tasks, direct wall time against the option on was 0.853 over 46 pairs on 23 long models, fresh seeds. Without this part it was 0.934. For both parts `speedup t8` read long 0.926 (0.782 to 1.105) over 12 pairs, not held.
- **Decision:** Parked as a component and rebased for a dedicated batch. It changes the first branching: `eil33-2` closes at node 1 in the base and takes 475 nodes with it. A narrower form that only pre-solves the serial loop's children kept that path but cost 1.76 to 1.83 times there, and still moved `ns1830653` through alternative optimal LP vertices.
- **Reopen if:** Dedicated timing is available for the opportunistic mode, or strong-branching solves become independent of the LP vertex they start from.
- **Links:** [ledger L232](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L232), [ledger L314](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L314), [thread](https://ampcode.com/threads/T-01a28c0c-aefe-760d-b7ac-9e7388a132e3)

### PAR-08 · Root sub-MIPs beside the cut loop · Parked

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (architecture oracle), as the parallel root
- **Cross-examined by:** A second Opus 5.5 worker (Track B) repaired it with a RENS rerun inside the opportunistic mode
- **Mechanism:** Run the root's reduced-cost and RENS sub-MIPs on idle cores while the main thread separates cuts, then join. Also called: M2, Option A, `8b68392`, Track B Part 2, `a9f7dad`.
- **Evidence:** Deterministic form at 8 threads: the root ran 1.71 times faster over 29 long models, but `speedup t8` read long 0.958 (0.842 to 1.120) and corpus 0.841. RENS from an early LP point left a worse incumbent (`nexp` 424 against 231), and one model that then skipped its restarts was 2.60 times slower. Inside the opportunistic mode with a RENS rerun, direct time was 0.934.
- **Decision:** The deterministic default form was rejected and its lane closed. The repaired form is parked as a component of the opt-in mode, because `speedup t8` for both Track B parts was not held.
- **Reopen if:** A design keeps the serial incumbent and restart decision, or the opt-in mode gets a dedicated timing batch.
- **Links:** [ledger L250](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L250), [ledger L232](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L232), [ledger L314](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L314), [thread](https://ampcode.com/threads/T-01a288c5-4f33-76d6-95ba-8fa18351ff5b), [thread](https://ampcode.com/threads/T-01a28c0c-aefe-760d-b7ac-9e7388a132e3)

### PAR-09 · Root sub-MIPs as deterministic tasks while the tree starts · Parked

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (5x roadmap, revision 13)
- **Cross-examined by:** Opus 5.5 built it, and Fable 5.2 repriced it when the tasks delivered late
- **Mechanism:** Reduced-cost and RENS run as one task on an idle worker, launched at the first root LP, and merge at a work stamp, so the tree need not wait for them. Also called: rebuild step 1, first-LP launch, ROOTDRAIN, `mip_search_root_tasks`.
- **Evidence:** Simulation in the rebuilt search priced it at 0.767 of today's wall. On master's rounds, 6 models and 3 seeds at 8 threads: 0.986, or 0.973 with ROOTDRAIN; `mas76` was 1.07 slower in both. The worker's `speedup t8` of the first-LP form called bench-t8 slower at 1.0175, with corpus 0.8976 and long 0.9843. After a repair, `mine-90-10` read 1.160 against a cap of 1.15.
- **Decision:** It failed on its own and was kept only as a parked candidate. Heuristics started from the first LP find weaker incumbents, and the changed root path alters restarts.
- **Reopen if:** The root arms can start from final-root inputs without making the tree wait, or incumbents no longer depend on the starting LP.
- **Links:** [ledger L163](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L163), [ledger L164](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L164), [ledger L165](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L165), [ledger L326](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L326), [thread](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc)

### PAR-10 · Four search threads plus helpers against eight · Parked

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (results analyst), as brief 28
- **Cross-examined by:** Sol 6.1 took over the run and kept both scoring scripts
- **Mechanism:** Time `threads=4` against `threads=8`. If four searchers lose little, the other four cores could do work that keeps the path, such as edge weights or sibling LPs. The arms are master and the eight-node build of PAR-04. Also called: brief 28.
- **Evidence:** 209 of 228 solves were saved on 19 long files with seeds 0 to 2. No full result was read. The registered line stops the idea if 4 threads take more than 1.15 times the time of 8. One early file, aflow40b at seed 0, took 1.42 times.
- **Decision:** The global quota hold of 2026-12-20 stopped the count, so there is no verdict. One file does not decide it.
- **Reopen if:** Someone finishes the missing solves and runs the saved scorer. The sibling-LP helper failed on its own (PAR-33), which weakens the case.
- **Links:** [thread](https://ampcode.com/threads/T-01a29362-6075-767b-84fb-21f8d59699b8), [thread](https://ampcode.com/threads/T-01a294cd-bbdd-747a-a510-8f1e9ce18f87)

### PAR-11 · Remove the single-worker penalty of the multi-worker path · Unexplored

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (work-inflation oracle), as swing 3
- **Cross-examined by:** Opus 5.6 traced the record and found that neither proposed test was ever run
- **Mechanism:** The search does more work even when only one worker of the multi-worker code gets nodes. Equalise one difference at a time against `threads=1`, starting with the conflict score weight and then the restart vote. Also called: swing 3.
- **Evidence:** On 23 long models and 3 seeds, one worker in that path took 1.10 times the nodes, 1.21 times the LP iterations and 1.31 times the work of 1 thread. The ceiling is 1.09 times in 8-thread wall.
- **Decision:** No cause has been isolated, and swing 3 was listed below its 1.15 bar. Parts have been tried under other names. A1 repairs the conflict weight, but node inflation only went from 1.5485 to 1.4963 on noswot. Returning cuts to the worker's own pool (T2, G5) failed at 8 threads on fresh seeds.
- **Reopen if:** A1 lands and the penalty remains, or a cause is found that also exists with one worker. The ramp-up study (PAR-02) closed without naming one.
- **Links:** [ledger L230](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L230), [thread](https://ampcode.com/threads/T-01a28c97-3fd3-7341-bbe4-494ba43c6c42), [thread](https://ampcode.com/threads/T-01a29a72-32f6-717d-ab0a-cd4f61d48e27), [thread](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3)

### PAR-12 · Start all eight workers sooner in ramp-up · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (idle-core analysis), as item I3
- **Cross-examined by:** none recorded
- **Mechanism:** Spawn all 8 workers earlier, or give the missing workers other work, while the queue holds fewer nodes than workers.
- **Evidence:** Ramp-up without the first tree node is 5.4% of 8-thread capacity on 29 long files and seeds 0 to 2, an upper bound of 0.945 in time. On today's 19 files at seed 0 it is 4.7%, an upper bound of 0.953. Two related tests exist. Starting all eight in the first round of the simulated rebuild cut ramp-up idle time, but the idle time moved to empty queues and window waits. Shorter first rounds on master gave LP iterations of 1.144 on 12 pairs with the optimum as cutoff. On master at seed 0, 17 long files, rounds with fewer than 8 workers are 0.165 (0.106 to 0.224) of the estimated wall (PAR-54). This includes the first round, one node on one worker, which the 5.4% leaves out and which is 0.072. Count on the stack with the round end, simulated workers, 17 long files, seeds 0-2: these rounds are 0.196 (0.148 to 0.244) of the estimated wall: the first round 0.094, the ramp 0.085, later rounds short of nodes 0.017. The ramp is 2.7 rounds a tree. Mostly the queue holds 2 nodes and then 4, since each node is given one step and leaves two children; every open node had a worker. Strong branching is 0.044 of the wall in the ramp and separation 0.035. Eight useful nodes from the second round on would give 0.962 (0.951 to 0.974) of the wall at best, with one more node a worker charged for opening them, and 0.937 (0.919 to 0.956) with nothing charged. A phase clock on 12 large permitted files (t1, 8 threads, seeds 601 and 602, `c61db4b3b` without PAR-56 and PAR-57) gives the first strong branching 0.058 and the rounds with 2 to 7 workers 0.053 of the wall, together 0.110 (0.064 to 0.161). The long files read 0.140 and the line was 0.26, so the kill holds for large models too.
- **Decision:** Killed at its ceiling: the line was 0.93 or lower, written before the count, and 0.962 misses it. No design was made. About half of the time lies in the first round, which this idea doesn't touch; spreading that over eight workers too would give 0.878 (0.844 to 0.913) at best, which is PAR-34's ground.
- **Reopen if:** The ramp takes about twice its share of the wall, for example after full rounds get much faster, or an idea also shortens the first round.
- **Links:** [ledger L162](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L162), [thread](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3), [idle cores report](https://ampcode.com/artifacts/idle-cores-at-8-threads-0b4c0852-8f56-4a6f-bf40-27fe1ead3c14), [thread](https://ampcode.com/threads/T-01a29362-6075-767b-84fb-21f8d59699b8), [count](https://ampcode.com/threads/T-01a29ddb-9208-7069-a8cf-8428bd16d3e7)

### PAR-13 · Shorten or overlap the serial sync between rounds · Landed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (idle-core analysis), as item I4; profile and patch by Opus 5.6
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the profile, the paths, the instructions and the timing of g200x740 from the raw rows with scripts of its own, and read the four commits and the log of the failed allocations. The crash-repair thread (Opus 5.6) proposed the guard for exceptions, picked the commits onto the base of the 2x stack and ran injected failures there
- **Mechanism:** Between rounds one thread merges the pools, propagates the global domain, flushes the queue and prepares nodes, while the other workers wait. The patch shortens that step and leaves its result alone, so the path stays. Four commits on `b41c75965`: `f2bd0f45b`, a domain keeps the buffer of its propagation between calls; `0b3380cf7`, each worker's domains take in the new conflicts, and are reset, in a task of their own; `3fa59cf2d`, the node queue keeps the open nodes of one bound in vectors; `43ce11a73`, new workers solve the LP they start from in their first round.
- **Evidence:** **What the step costs:** 3.54% of the wall on eight cores of c1, stack `c61db4b3b`, 17 long files, seeds 601 to 603, 51 pairs. A trial version with four changes removed 2.31% (1.02 to 3.60), with a total time of 0.978 (0.962 to 0.995). Without noswot and neos-3703351-marne it removed 1.51% (1.01 to 2.00). **The final patch,** `43ce11a73` over `b41c75965` (the stack with PAR-57, without PAR-56): the same path on 19 of 19 long files at 1 thread and at 8, and one-thread instructions of 0.9993 pooled, 1.0008 at most. **g200x740,** which the trial had slowed to 1.056 on c1, takes 0.979 (0.975 to 0.983) of the base's time on t1. The slowdown came from a buffer that `HighsDomain::propagate` allocated on every call, for which glibc mapped new heaps thousands of times a solve; the first commit cures it. That timing was of `5bd85eb22`, the patch before its guard for exceptions. **No time was measured on the 19 files for the final patch.** **Failed allocations:** 818 solves at 8 threads, each with a failure in the middle of the sync: no crash, no sanitizer report, no failed assertion.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`0eacc1d73`](https://github.com/mark-lawrenson/HiGHS/commit/0eacc1d731bde8596d1431e8261ef8668569d1b1), [`75d09cbcf`](https://github.com/mark-lawrenson/HiGHS/commit/75d09cbcf220b4a4b00723a3b8471b6a5543fbee), [`c117a8a75`](https://github.com/mark-lawrenson/HiGHS/commit/c117a8a751fc39617b19eeaa4e17403b8c2e9318) and [`271956c35`](https://github.com/mark-lawrenson/HiGHS/commit/271956c351e1891ecbe0270393818727d5504a49). The patch meets the lines for a change that keeps the path, on `b41c75965`: the same path at 1 and 8 threads on every allowed file, pooled instructions down, no file up by more than 1%. Its second commit had a line of its own, at most 1.00 on g200x740, and meets it. All four are in the base of the 2x stack, `1c1f8708c`, as `b8add60c7`, `c87a77f3e`, `a3e6fc4ac` and `85fad02da`. On that base they keep the path as well: 19 of 19 long files at 1 thread and at 8, with 0.9993 of the instructions pooled and 1.0005 at most. The copies of the pseudocosts remove less than 0.1% of the wall and stay out.
- **Reopen if:** Rounds become shorter or more frequent, so that the serial step costs more again. In the trial 1.14% of the wall was left: 0.42% merges the conflict pools, 0.42% the cut pools and 0.14% is the node queue.
- **Links:** [idle cores report](https://ampcode.com/artifacts/idle-cores-at-8-threads-0b4c0852-8f56-4a6f-bf40-27fe1ead3c14), [first analysis](https://ampcode.com/threads/T-01a29362-6075-767b-84fb-21f8d59699b8), [profile, trial and patch](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603), [crash repairs](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b), PAR-01, PAR-54, PAR-57

### PAR-14 · Hand open nodes out of plunges when the queue is starved · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (idle-core analysis), as item I5
- **Cross-examined by:** none recorded
- **Mechanism:** When fewer than 8 nodes are open, take open nodes from the workers' current plunges and give them to idle workers.
- **Evidence:** Starved stretches, in mid-run and at the end of the tree, are 2.7% of 8-thread capacity on 29 long files and seeds 0 to 2, an upper bound of 0.973 in time. `eil33-2` alone loses 35% of its capacity this way. A full split of 8-thread capacity on today's 19 long files, seed 0, puts empty seats after ramp-up at 0.5%, all at the end of the tree.
- **Decision:** Killed on its ceiling: 0.5% of capacity is left to win. No test of this form was found. Work stealing inside the opportunistic mode (PAR-19) is related and failed, because idle time became work on stale incumbents.
- **Reopen if:** The early round end is accepted and a new count shows seats empty in mid-search.
- **Links:** [idle cores report](https://ampcode.com/artifacts/idle-cores-at-8-threads-0b4c0852-8f56-4a6f-bf40-27fe1ead3c14), [thread](https://ampcode.com/threads/T-01a29362-6075-767b-84fb-21f8d59699b8)

### PAR-15 · Opportunistic parallel search, `mip_opportunistic_search` · Landed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (parallel MIP scaling worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Each worker prepares up to 8 nodes, and a round ends once max(4, n/2) of its n workers finish. Others stop at their next node or dive. Fewer cores wait, but node counts vary from run to run.
- **Evidence:** 8 threads against the fork before it: long-bench-t8 0.891 (0.847 to 0.937) over 62 pairs and 0.836 (0.774 to 0.896) over 17 pairs; the fast batteries were not slower. Against upstream 1.16.1, long-bench-t8 reads 0.624. With the option off, nodes and LP iterations match on 23 of 23 long models at 1 and 8 threads. Node counts vary up to 1.99 times between runs, median 1.21.
- **Decision:** Landed as an option, off by default. The plan to make it the default was dropped, because the default must stay deterministic (STR-09). A Rust port also landed.
- **Reopen if:** Not needed; landed. Its deterministic successor is PAR-01.
- **Links:** [ledger L54](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L54), [ledger L56](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L56), [ledger L157](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L157), [ledger L158](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L158), [`77c3c66`](https://github.com/mark-lawrenson/HiGHS/commit/77c3c66), [thread](https://ampcode.com/threads/T-01a287da-4bf3-76e9-8368-3d4c1b24f003)

### PAR-16 · Scheduler no longer strands a task · Landed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (parallel worker P, which hit the hang)
- **Cross-examined by:** The coordinator (Opus 5.5) gated it again at the exact commit
- **Mechanism:** A worker that registers as a sleeper checks once more for a task it can steal, behind a fence paired with the publisher's. A split made for a sleeping worker is now always published. Also called: pool fix, lost wakeup.
- **Evidence:** Master hung on 5 first-LP light cases in 85,350, and in 20 of 20 fresh cycles of a stress test. The fix had 0 hangs. Cost at 8 threads: bench-t8 0.9978 (0.9958 to 0.9999), corpus-bench-t8 0.9868 (0.9691 to 1.0017), no difference shown.
- **Decision:** Landed as a correctness fix, not a speedup. Two earlier versions were withdrawn: a 1 ms time cap fired too early, and an unpublished split still hung.
- **Reopen if:** Not needed; landed. A new hang where a task spins without a sync would be the reason to look again.
- **Links:** [ledger L71](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L71), [`9eba405c1`](https://github.com/mark-lawrenson/HiGHS/commit/9eba405c1), [thread](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc)

### PAR-17 · End every round on a deterministic work clock · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (parallel MIP scaling worker)
- **Cross-examined by:** Opus 5.5 (worker P) and Opus 5.6 used this result when they designed the later round ends
- **Mechanism:** End a round when workers reach equal work and not after 100 nodes each, to copy the gain of the opportunistic mode with a repeatable path. The clock is fitted from simplex and MIP counters.
- **Evidence:** 23 long models at 8 threads, all deterministic: simplex plus MIP clock 1.072, free counts 1.044, node clock 0.952 (0.884 to 1.026). The full counter orders 98.4% of same-round worker pairs correctly but costs 1.030 (1.023 to 1.037) at 1 thread, over the 1% bar.
- **Decision:** Rejected. The better the clock measured work, the slower the search, because ending at equal work stops workers in mid-plunge. This rejects the equal-work rule, not every deterministic round end.
- **Reopen if:** Workers can keep a stopped plunge at no cost. PAR-01 avoids the fault by stopping only the slow workers, at dive boundaries.
- **Links:** [ledger L55](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L55), [thread](https://ampcode.com/threads/T-01a287da-4bf3-76e9-8368-3d4c1b24f003)

### PAR-18 · End the round when half the workers finish, at prepared-node boundaries · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (5x roadmap, revision 42)
- **Cross-examined by:** Opus 5.5 (parallel worker P) counted it and named the cause of failure
- **Mechanism:** When 4 of 8 workers have finished, each other worker stops at its first prepared-node boundary past the 4th finisher's work stamp, never inside a plunge. Also called: roadmap rank 1, `mip_search_round_end_half`.
- **Evidence:** Simulated 8 workers, 11 long files and seeds 0 to 2, against eight prepared nodes without the rule: predicted wall 0.977, LP iterations 1.010, nodes 0.997. The rule applied in all 603 eligible rounds and stopped workers in 341.
- **Decision:** Killed at its count: the wall line was 0.96. The slowest worker is usually in one long plunge that a stop between prepared nodes can't touch. This rejects only where the stop happens.
- **Reopen if:** Not on its own. The repair that stops inside a plunge is PAR-01.
- **Links:** [ledger L145](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L145), [thread](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc), [thread](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130)

### PAR-19 · Barrier-free tree search with work stealing · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (architecture oracle), as asynchronous tree search
- **Cross-examined by:** none recorded
- **Mechanism:** Inside the opportunistic mode, idle workers steal nodes and continue into their own subtrees, so the rest of the round barrier disappears. Also called: Track A, async search.
- **Evidence:** 23 long models at 8 threads with the option on: barrier plus sync is 16.9% of capacity, so removing it is worth at most about 1.20 times. Direct time against option on was 1.013 and 1.007 for stealing with continuation, and 1.010 for stealing with a round end and a shared cutoff. `mas76` went from 322k to 490k nodes.
- **Decision:** Rejected. Idle time became work on stale incumbents. The code was kept as components. This rejects these implementations; the small ceiling limits any other.
- **Reopen if:** Extra concurrent nodes stop inflating the tree, for example after PAR-02 finds and fixes the cause.
- **Links:** [ledger L228](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L228), [thread](https://ampcode.com/threads/T-01a28c0c-a61a-74e2-a6a1-19200e445b55), [thread](https://ampcode.com/threads/T-01a287ff-4534-7570-8395-b437fb51dcd9)

### PAR-20 · Share the incumbent cutoff during a round · Parked

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (barrier-free search worker and coordinator)
- **Cross-examined by:** Fable 5.2 found independently that stale incumbents have a ceiling of 1.026
- **Mechanism:** Workers read a shared atomic cutoff as soon as one of them finds a better solution, and prune with it before the next sync.
- **Evidence:** Direct time at 8 threads against the opportunistic option on, 23 long models: 0.966, with 12 models faster and 11 slower. A second baseline pass read 0.990, and single models moved up to 13%. **Counted again on 2026-12-23** on 19 long and 12 large permitted files (`1c1f8708c`, seed 0, 8 threads). A cutoff delivered at the stamp of PAR-57's round-end clock could spare 0.031 (0.012 to 0.056) and 0.032 (0.009 to 0.064) of all LP iterations. That is a ceiling: the waits for the other workers' clocks aren't in it. A cutoff that reached everyone at once would touch 0.060 and 0.066.
- **Decision:** Parked as a possible part of a batch, by lines set before the count. The old reading of 0.966 stays below its bar of 0.95, and its noise was larger than this gain. The earlier decision: Rejected because it missed the 0.95 bar and the reading is close to noise. It is timing-dependent as built, so it could serve only the opt-in mode.
- **Reopen if:** A batch of small changes to the path has room for it, and a count shows what the waits for the stamp cost.
- **Links:** [ledger L228](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L228), [ledger L230](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L230), [thread](https://ampcode.com/threads/T-01a28c0c-a61a-74e2-a6a1-19200e445b55), [count of 2026-12-23](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a)

### PAR-21 · Hand out fewer nodes per round: one or two prepared nodes · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (work-inflation oracle), as swing 1
- **Cross-examined by:** Opus 5.5 tested it; Fable 5.2's gap hunt repeated the one-node cap on master
- **Mechanism:** Neighbouring nodes handed out in one batch grow the tree, so give each worker fewer. On master this means one prepared node instead of two. Also called: cap 1, cap 2, `PREP=1`, "1 prepared node".
- **Evidence:** Simulated 8 workers, 23 long models and 3 seeds: with cap 1 nodes stayed at 1.583 times 1 thread, against a stop line of 1.40. Real 8 threads in the opportunistic mode, seed 0: wall 1.235 for cap 1 and 1.108 for cap 2. On master, one node instead of two: LP iterations 1.308 on 6 pairs.
- **Decision:** Killed twice. The tree grows with the number of concurrent searches, not with nodes per round, and the cap costs more idle time than it saves.
- **Reopen if:** Don't. Evidence points the other way, toward more prepared nodes (PAR-04).
- **Links:** [ledger L231](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L231), [thread](https://ampcode.com/threads/T-01a28d38-63f4-725e-a629-7e9e9ec1b596), [thread](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3)

### PAR-22 · Node limit of 25 per worker instead of 100 · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (tree and 8-thread gap hunt)
- **Cross-examined by:** The work-inflation oracle (also Fable 5.2) had run a 25-node round earlier, on simulated workers
- **Mechanism:** Lower the node budget a worker has in a round, so rounds are shorter and results are shared sooner.
- **Evidence:** 8 threads on top of A1 and T1, 10 pairs of long files: LP iterations 1.167, pooled 1.328, nodes 1.041. The number of rounds rose only 1.10 times. The earlier simulation, seed 0 and 23 models, had nodes at 1.48 times 1 thread with 25 and 1.62 with 100, but work at 1.61 against 1.73.
- **Decision:** Killed by pre-screen. A round ends when each worker's two prepared nodes have finished their plunges, about 19 nodes each, so the limit rarely decides anything. The test was stopped early and is small.
- **Reopen if:** Prepared nodes per worker rise to eight by default, since the node limit then matters more. That condition holds now. Its cheapest form is PAR-66, killed.
- **Links:** [thread](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3), [thread](https://ampcode.com/threads/T-01a28c97-3fd3-7341-bbe4-494ba43c6c42), [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4)

### PAR-23 · Separate only at each worker's first node of a round · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (work-inflation oracle), as swing 2
- **Cross-examined by:** Opus 5.5 tested it in simulation and on 8 real threads
- **Mechanism:** At 8 threads the search separates 2.07 times as often as at 1 thread. Run cut separation only at the first node each worker takes in a round, to bring the rate back.
- **Evidence:** Simulated 8 workers, 23 long models and 3 seeds: 3.1% fewer core-seconds against a bar of 6%, with 11.8% more nodes against a limit of 10%. Real 8 threads in the opportunistic mode, seed 0: wall 0.964, nodes 1.205, and about 3.1 times the nodes on `g200x740` and `binkar10_1`.
- **Decision:** Killed on both lines. Fewer cuts made the tree larger, and the saved separation time did not pay for it.
- **Reopen if:** A per-model rule can tell where node cuts don't move the bound. That belongs to separation by yield, in the Cuts theme. Tested as CUT-58, killed.
- **Links:** [ledger L230](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L230), [ledger L231](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L231), [thread](https://ampcode.com/threads/T-01a28d38-63f4-725e-a629-7e9e9ec1b596), [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4)

### PAR-24 · Deferred probing at the sync · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (tree and 8-thread gap hunt), as G2
- **Cross-examined by:** none recorded
- **Mechanism:** Workers can't probe columns during a round, because shared tables are locked. Collect those columns and probe them on one thread at the sync.
- **Evidence:** An indirect test only. Turning node probing off in the serial search changed little: LP iterations 0.996, pooled 0.940, and nodes 0.972, over 56 pairs on the long files, seeds 0 to 2. No 8-thread result with deferred probing was found; the findings say it was not run at 8 threads.
- **Decision:** Killed by pre-screen on the ground that probing at nodes is no lever even at 1 thread, so restoring it at 8 threads can't gain much. The implementation itself was not measured.
- **Reopen if:** A model family turns up where node probing at 1 thread clearly reduces LP iterations.
- **Links:** [thread](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3)

### PAR-25 · Tree heuristics during ramp-up · Parked

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (tree and 8-thread gap hunt), as H1
- **Cross-examined by:** none recorded
- **Mechanism:** At 8 threads RINS and RENS stay off in the tree until the node limit reaches 100 a worker, about 1,127 nodes in. Allow them from the start of ramp-up, as the serial search does.
- **Evidence:** 4 runs at 8 threads on top of A1 and T1. Three were identical. The fourth, neos-885086 at seed 0, hit its limit with 7,048 nodes against 1,138. **Counted again on 2026-12-23**, same runs as PAR-20. From the first moment in ramp-up at which a worker could call RINS or RENS, nodes and trials above the cutoff of the run's best solution hold 0.0498 (0.0188 to 0.0873) and 0.0444 (0.0106 to 0.0874) of all LP iterations. That is what a call would spare that finds the best solution at once, tells everyone and costs nothing. mkc1 holds 0.26 and opm2-z7-s8 0.23; without the largest file the means are 0.038 and 0.028.
- **Decision:** Parked as a possible part of a batch. The line for a brief was 0.05, and the long files miss it by 0.0002. HEUR-37 searches in ramp-up on idle threads and isn't in the counted build, so the head that holds it has less left. The earlier decision: Killed by pre-screen. Four runs are a small test: they show no gain, not that the idea can never help. neos-885086 also swings widely by seed.
- **Reopen if:** The same count on a head with HEUR-37 reads at least 0.05 in one set.
- **Links:** [thread](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3), [count of 2026-12-23](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a)

### PAR-26 · Fixed serial warm-up of 100 nodes before ramp-up · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (T4 diagnostic)
- **Cross-examined by:** Opus 5.6 built it alone and moved on to the cause when the wider counts came in
- **Mechanism:** One worker runs the serial path until 100 nodes are done, so all workers start from its pseudocosts and cuts. Also called: N=100, `kSerialWarmupNodes`, `t4-serial-warmup.patch`.
- **Evidence:** 8 threads against A1 and T1. On ten models picked for a large 8-thread penalty, six seeds: LP iterations 0.862 (0.787 to 0.945), critical path 0.931 (0.859 to 1.009). On 17 long files without neos-885086, seeds 0 to 2: LP iterations 0.889 (0.816 to 0.968), critical path 0.975 (0.911 to 1.043). With 300 nodes, one informal wall check read 1.040.
- **Decision:** Killed by the coordinator before timing. Seven cores idle during the warm-up, and on trees of a few hundred to 2,000 nodes the critical path rises 11 to 14%. This rejects the fixed node count, not giving workers a better start.
- **Reopen if:** The whole warm-up state can be supplied with all workers busy. PAR-02 found no single part that helps on fresh seeds. There the warm-up itself reads 0.795 on the critical path with its cost left out and 1.023 (0.922 to 1.134) with it, over seeds 3-8. PAR-70 is the first count of a state that is supplied while all workers are busy, from a tree that seven idle threads open beside the root. It misses its line at 0.911 (0.786 to 1.044) of the critical path, and 22 of its 51 openings came too late to be used. Hiding the warm-up behind the root's sub-MIPs is no such way. Counted on paper from existing tables (the worker's figures, 2026-12-23), it leaves 0.893 (0.813 to 0.994) of the critical path, and taking the same sub-MIPs off the path and leaving the tree alone reads 0.857 (0.792 to 0.917), which HEUR-37 tries. The two tables come from different builds, and the warm-up had the incumbent of the sub-MIPs, which it wouldn't have here. Both make the 0.893 look better than it is.
- **Links:** [thread](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3), [thread](https://ampcode.com/threads/T-01a29aa5-bfe4-761b-83f6-e1e59f863ef0)

### PAR-27 · Forked subtree forest · Killed

- **Theme:** Parallel search
- **Proposed by:** Astra 6.3 (big swings oracle)
- **Cross-examined by:** Fable 5.2 priced it beside racing roots; a Sol 6.2 thread was refused by its provider's safety check, and Opus 5.5 ran the screen
- **Mechanism:** Split a dive into independent subtrees with private copies of the parent's state, solve them on separate cores and join them in tree order. Also called: forked proof forest.
- **Evidence:** 9 fresh models and 3 seeds, simulated on one core and projected against today's 8-thread search. Nodes were 1.59 to 2.04 times 1 thread, where today's search takes 1.42. Projected speed was 0.53 to 0.73 times today's (higher is better). The parent's basis cut a task's first LP from 142 to 223 iterations down to 27 to 32, and didn't change the verdict.
- **Decision:** Every arm failed the stop rule set before the run. Subtrees can't share pruning or conflicts, and copying state costs about 5 ms a child. The tree-search rebuild replaced it.
- **Reopen if:** Tasks can share cuts, conflicts and incumbents cheaply, or the optimum is already known at the split.
- **Links:** [ledger L161](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L161), [thread](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159), [thread](https://ampcode.com/threads/T-01a29094-6404-7110-8fd3-4beacef83bad)

### PAR-28 · Rebuild the tree search with owned queues and delayed packets · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (5x roadmap, revision 9)
- **Cross-examined by:** A second Opus 5.5 thread added the packet delay a threaded build must have
- **Mechanism:** Each worker owns the nodes it opens and runs on its own work clock. Workers exchange stamped packets at a fixed lag L and hand nodes over by best bound, so the round barrier goes. Also called: tree-search rebuild, slot search, `detpar`.
- **Evidence:** Simulated on 23 long models and 3 seeds. Without delay, predicted wall at L = 2 was 0.875 of today's: 0.777 on 12 large trees and 0.995 on 11 small ones, against a bar of 1.25 times faster. With real delay on the 12 large trees it was 0.846 (0.772 to 0.927) at L = 1 and 0.881 (0.799 to 0.971) at L = 2. The hand-over reserve made it 0.913 and 0.948.
- **Decision:** Rejected: every delayed form is above the 0.82 line. The delay costs idle time, not extra work. This rejects the packet design as specified.
- **Reopen if:** The clean search coordinator (STR-02) makes a prototype cheap and PAR-02 has removed part of the tree inflation.
- **Links:** [ledger L161](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L161), [ledger L162](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L162), [ledger L163](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L163), [thread](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc), [thread](https://ampcode.com/threads/T-01a292df-8758-72e2-a8e0-e1b6e073004c)

### PAR-29 · Worker roles: four hunters, four provers · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (5x roadmap, revision 11)
- **Cross-examined by:** Opus 5.5 ran the arm; Fable 5.2 read the results and closed the rule
- **Mechanism:** Some workers plunge to find incumbents. The rest always take the best-bound node, whose work can't go stale. H is the number of hunters. Also called: roles arm, H = 4.
- **Evidence:** Simulated inside the rebuilt search, H = 4 against H = 8 on 22 models: time to the final incumbent 0.999, nodes 0.821, LP iterations 1.077. Predicted wall over today was 0.932, against 0.875 for eight hunters.
- **Decision:** Closed by the roadmap. Four hunters find the incumbent as fast as eight, but provers pay a cold LP at nearly every node. The saved parent basis that should have fixed this saved no LP iterations (PAR-30). There is no ledger row for the verdict.
- **Reopen if:** Warm node installs (Brief 2) land. They start a queued node at 0.210 of the cold LP iterations in a shadow count, which removes the stated cause of loss. Warm installs are in. The order of the queue has at most 0.028 of LP iterations to win, 0.042 with a second look (PAR-64), so it stays killed.
- **Links:** [ledger L163](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L163), [ledger L151](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L151), [thread](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130), [thread](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc), [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4)

### PAR-30 · Row-keyed parent basis for queued nodes, without the parent's cut rows · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (5x roadmap), as step 2 of the rebuild
- **Cross-examined by:** The warm-install shadow (Opus 5.5) later separated the basis from the missing cut rows
- **Mechanism:** Save the parent's basis on the node, keyed by row identity, and install it when a worker takes the node from the queue. Also called: `mip_node_basis`, NBNOREPAIR.
- **Evidence:** 6 models and 3 seeds at 8 threads, wall over master: basis alone 1.061, slower on every model; only where it maps without repair 1.054; with root tasks 1.004. Of 33k installs, 2.3% are exact, 25% map cleanly and 72% need repair, because the parent's cut rows are gone.
- **Decision:** Rejected. Even exact starts changed the LP vertex and the path, and saved no LP iterations. This rejects a basis without its rows.
- **Reopen if:** Already superseded. Brief 2, warm node installs, restores the cut rows with the basis; it is Active and catalogued with the LP work.
- **Links:** [ledger L184](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L184), [ledger L151](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L151), [thread](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc), [thread](https://ampcode.com/threads/T-01a29a62-0954-7071-aff2-5776c2356082)

### PAR-31 · Depth-two sibling release with ordered commits · Killed

- **Theme:** Parallel search
- **Proposed by:** Astra 6.3 (gap list item 7)
- **Cross-examined by:** Opus 5.5 ran the probe; Fable 5.2 checked the projection's inflation assumption
- **Mechanism:** While a worker dives, release the sibling nodes two levels down as tasks for other workers, and commit their results in a fixed order. Also called: rebuild #7, `HIGHS_DSR`.
- **Evidence:** Simulated 8 workers, seed 0, 28 long models. Nodes over master at 1 thread: 2.345 on 20 large trees, against 1.411 for master's own 8 workers. Projected 8-thread wall over master's: 1.078, or 1.086 with heuristics, with 13 to 14 of 27 models slower. Worst node ratios: pg 9.8, ran12x21 6.8, binkar10_1 6.4.
- **Decision:** Rejected. The rule was to build at a node inflation of 1.4 or less and to park above master's 1.56.
- **Reopen if:** Siblings can exchange the incumbent within a task. The ledger lists that form as unexplored.
- **Links:** [ledger L185](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L185), [thread](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc), [thread](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130)

### PAR-32 · Best-bound tree order until the root tasks deliver · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (5x roadmap, revision 16)
- **Cross-examined by:** Opus 5.5 found the structural reason it can't act
- **Mechanism:** Root sub-MIPs that run as tasks deliver their incumbent late. Until then, let all workers, or all but one hunter, take best-bound nodes, whose work can't be wasted. Also called: rebuild repair 3.
- **Evidence:** Simulated, 8 models and 3 seeds. Best bound for all workers: 1.000 on 24 of 24 runs, with identical paths. One hunter: 0.966, with mixed signs.
- **Decision:** Rejected. The window before the stamp holds 0 or 1 nodes, because the first tree round is the root's strong branching on one worker. There is nothing for an order rule to change.
- **Reopen if:** Task results are merged at strong branching's commit points. The ledger notes that form as unexplored, worth about 0.047 on six models, and it changes the path.
- **Links:** [ledger L164](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L164), [ledger L183](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L183), [thread](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc)

### PAR-33 · Solve the second child's LP on a helper · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (combinations oracle), as brief 10
- **Cross-examined by:** The Search worker (Opus 5.5) proved bit-identical replay before timing, and P (Opus 5.5) reviewed the side-task design
- **Mechanism:** While a worker handles a node's first child, a side task solves the second child's LP on a copy. On backtrack the worker installs the result if nothing relevant changed. Also called: `mip_sibling_lp`, R+b10.
- **Evidence:** Qualifying second-child LPs are 6.71% of the 8-thread critical path. The screen against placebo R, 11 long files at 8 threads, read wall 1.0364 (1.0046 to 1.0691), worst model 1.141, with 46 of 66 runs finished.
- **Decision:** Killed at its registered line, which stopped it above 0.97 or with any model above 1.05. The ledger row still says Registered. The path was identical in every pair, so this is pure overhead.
- **Reopen if:** LP copies become cheap, for example through an LP session (STR-03). The time spent copying and waiting was being instrumented when the thread handed over.
- **Links:** [ledger L253](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L253), [thread](https://ampcode.com/threads/T-01a2932c-6500-74fd-9bc6-1bb09cff90d6), [thread](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54)

### PAR-34 · Parallel strong branching at the root · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (research coordination), after the parallel worker's finding
- **Cross-examined by:** Fable 5.2 measured a ceiling from its own logs
- **Mechanism:** The first tree node runs on one worker while seven wait. Split its strong-branching candidates over all workers and commit results in serial order, so the path stays the same.
- **Evidence:** 29 long models at 8 threads: 4.6% of summed wall, ceiling 0.949, or 0.952 per call with perfect prediction. The later idle-core count gives the first tree node 5.4% of 8-thread capacity. Fable 5.2's earlier logs on 23 models gave 7.4% of wall. A phase clock on 12 large permitted files (t1, 8 threads, seeds 601 and 602, `c61db4b3b` without PAR-56 and PAR-57) gives the first strong branching 0.058 and the rounds with 2 to 7 workers 0.053 of the wall, together 0.110 (0.064 to 0.161). The long files read 0.140 and the line was 0.26, so the kill holds for large models too.
- **Decision:** Rejected before building, because it is under the 5% kill line. This is a size limit on this set, not a fault in the design.
- **Reopen if:** Root strong branching takes a much larger share on a set that matters, or cuts and root LPs get faster and leave it exposed.
- **Links:** [ledger L183](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L183), [thread](https://ampcode.com/threads/T-01a291c8-9989-718d-80d4-d5cc151359fc), [thread](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130)

### PAR-35 · Race concurrent roots with different seeds · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (architecture oracle), as racing ramp-up with shared incumbents
- **Cross-examined by:** Astra 6.3 agreed to test its forest without a race
- **Mechanism:** Solve the root on idle cores with five seeds, then keep the best one, either at the end of the root or after some nodes. Also called: racing, portfolio, concurrent root.
- **Evidence:** Simulated on 23 long models at 8 threads, time ratios: 1.027 at the root, 1.016 after 100 nodes, 0.995 after 300 and 1.163 after 1,000. The best of five seeds, known afterwards, is 0.73 of seed 0. Root bound and root incumbent don't predict a seed's time (rank correlations 0.01 and 0.13). Pooling the cuts and points of several roots, instead of keeping one root, was read from existing runs on 2026-12-23: base runs of the settings thread (binary `7f32baf11399`), 91 files with a gap at the first LP, seeds 0-2, 1 thread, 60 s. At the end of the last root the best of three seeds has closed 36% of the root gap and a single seed 34%; the median file gains 0.2 points. Among files that all three seeds solve, the seed with the better root point was the faster one in 16 of 42 pairs, and the one with the better root bound in 11 of 17.
- **Decision:** Rejected. No rule that reads counts can find the fast seed, waiting for the slowest of five roots costs about 5% of wall, and races after the root take cores from the tree.
- **Reopen if:** Someone finds an early signal that predicts which seed will be fast. The one follow-up kept was to share only the best checked incumbent before the forest splits, and that forest is dead (PAR-27). PAR-67 raced whole solves and needed no winner, and failed on waiting.
- **Links:** [ledger L205](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L205), [thread](https://ampcode.com/threads/T-01a287ff-4534-7570-8395-b437fb51dcd9), [thread](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### PAR-36 · Race HiPO on eight threads against simplex for the first root LP · Killed

- **Theme:** Parallel search
- **Proposed by:** not recorded; it was in the backlog on 2026-12-18 as a root race on idle cores
- **Cross-examined by:** Astra 6.3 measured it; the coordinator (Opus 5.5) later doubted the BLAS build used
- **Mechanism:** While one core runs dual simplex on the first root LP, HiPO runs on the others and the first to finish wins.
- **Evidence:** With hindsight, HiPO saves 0.224 s in total over 33 completed simplex first LPs. Three PyPSA files hit the cap.
- **Decision:** Rejected on size. The completed LPs were small, so this doesn't speak for energy models whose root LP runs for minutes. The journal also says the build's BLAS was unknown and asks for a recheck on the pinned OpenBLAS; no recheck was found.
- **Reopen if:** The target is LP-bound energy roots. Track 5's budgeted hand-off to HiPO is Active there, in the LP theme, and doesn't need a race.
- **Links:** [ledger L206](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L206), [thread](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### PAR-37 · Run serial phases outside the tree on idle cores · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (research coordination), as Track C
- **Cross-examined by:** none recorded
- **Mechanism:** Pick the largest serial phase and make it parallel: a root LP race, probing or presolve, re-solves after restarts, or the root cut rounds with separators side by side. Also called: serial-phase lane.
- **Evidence:** 23 long models with the opportunistic option on, share of 8-thread capacity: root cut rounds 6.8%, first root LP 1.7%, work redone after restarts 1.4%, presolve 0.6%, probing 0.6%. Root RENS (11.4%) and root reduced cost (5.3%) belong to PAR-08. Running separators side by side could save only 2.6% of root wall on six root-heavy models, because one separator dominates each round. A second count (2026-12-23, [presolve thread](https://ampcode.com/threads/T-01a2a085-c940-77e7-8a82-450a195845cc), `cece0c955`, deterministic, 60 s): root presolve is 0.9% of 8-thread wall time on 12 of the 19 long files, and presolve inside sub-MIPs 1.5% of CPU. On the 26 of 165 pool files where presolve takes over 5 s, its largest part, probing, is 24% of it. A phase clock on 12 large permitted files (t1, 8 threads, seeds 601 and 602) gives the root cut rounds, LPs and separators together, 0.137 (0.067 to 0.216) of the wall, and 0.091 (0.042 to 0.151) without air04 and uccase8; the long files read 0.131. That meets the "Reopen if" for this one phase. It is a reason to count on the present stack, which 510-01 does for the separators, and no permission to build. The first root LP (0.033) and presolve (0.048) stay below. Separators alone hold 0.10: path 0.034, mod-k 0.030, tableau 0.020, the rest 0.017.
- **Decision:** Closed before code. No phase reached the 8% line, and removing all of them caps the gain at about 1.11 times.
- **Reopen if:** The tree gets much faster and one of these phases passes 8% of capacity, or the target set moves to root-bound models.
- **Links:** [ledger L229](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L229), [ledger L250](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L250), [thread](https://ampcode.com/threads/T-01a28c97-3589-746a-ad96-b439f3c2f9db)

### PAR-38 · Hand separator rows to idle workers · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (combinations oracle)
- **Cross-examined by:** The profiler (Opus 5.5) counted it
- **Mechanism:** Separator rows that add no cut and draw no random number don't affect the path, so idle workers could process them. Also called: profiler separator column.
- **Evidence:** 25 allowed files at 8 threads. Such silent rows are 44% (tableau, long files), 3% (path, long files), 17% and 5% (energy files) of row work, against a line of 90%. They are at most 1.18% of busy CPU.
- **Decision:** Killed at its count. Most path rows draw in `findRow` and most tableau rows draw in `determineCover`, so farming them out would change the random stream and the path.
- **Reopen if:** Separators get a random stream per row, which itself changes the path and needs its own test. The CPU share would still limit the gain.
- **Links:** [ledger L124](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L124), [thread](https://ampcode.com/threads/T-01a2932c-097a-7533-8278-c7ee910697fa), [thread](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54)

### PAR-39 · Prepare the restarted root on an idle core · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (combinations oracle), as brief 11
- **Cross-examined by:** The primal engine worker (Opus 5.5) counted it, and Fable 5.2 then closed its own brief
- **Mechanism:** While the tree still runs, a spare core solves the root that a restart would need, so the restart costs no wall time. Also called: speculative restart.
- **Evidence:** From the source and partial counts: restarted roots take 16% and 28% of wall on air04 and mine-166-5, but only 2.4% and 4.0% repeats earlier work.
- **Decision:** Rejected as infeasible as designed. A restart clears the open nodes, so running the root ahead saves no wall time. This rejects the design, not the size of the target.
- **Reopen if:** Restarts keep the open nodes, so the tree can go on while the new root is prepared.
- **Links:** [ledger L102](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L102), [thread](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54)

### PAR-40 · Detach tree sub-MIPs from the search round · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (combinations oracle), as brief 24
- **Cross-examined by:** Opus 5.5 found contrary cases on energy files; Sol 6.1 began an energy count
- **Mechanism:** A round waits when one worker is inside a RINS or RENS sub-MIP. Run the sub-MIP as its own task. Also called: tree arms as tasks, B2.
- **Evidence:** 10 long files at 8 threads, seed 0: such waits are 3.24% of wall (repeat 3.26%), noswot 17.2%. An idle-core count on 29 files puts the saving at 2.6%. On energy files one sub-MIP held the search for 546 s. An energy screen stopped at 10 of 26 files, with 12.55% of wall under its broad definition of a stall and 1.13% under a narrow one.
- **Decision:** Killed on long files, under the 5% line, and not built. The coordinator reopened it for energy files only; the quota hold stopped that count without a verdict, and nobody is working on it now.
- **Reopen if:** The energy count is finished and passes 5%. A work budget for tree sub-MIPs is the cheaper repair to try first.
- **Links:** [ledger L122](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L122), [ledger L163](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L163), [thread](https://ampcode.com/threads/T-01a29362-6d9f-76ae-a772-90b995bac86d), [thread](https://ampcode.com/threads/T-01a29364-d6e2-75b2-a743-7c92449a1915), [thread](https://ampcode.com/threads/T-01a294cd-e763-706e-b5fe-76bdc770087f)

### PAR-41 · Run a root sub-MIP's own tree on the parent's idle workers · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.5 (research coordination), as brief 26
- **Cross-examined by:** Fable 5.2 predicted which kill line would fire; the brief 25 trace (Opus 5.5) confirmed it; the coordinator (Opus 5.6) set the lines of the second count and read its table
- **Mechanism:** Every sub-MIP uses one worker, because `getMaxNumWorkers()` returns 1 for it. Let a root sub-MIP search its tree with the seven idle cores.
- **Evidence:** 11 files at 8 threads, seed 0. A root sub-MIP's wall is 78.5% nested sub-MIPs, 14.0% its own root and 5.8% its own tree, against a line of 40%. Only 1.09 threads are runnable during root sub-MIPs. *Counted again on 2026-12-25, after HEUR-04 had limited the nesting:* `c65247844`, 20 files at 8 threads, 100 s, seed 0. **On the eight files where lone sub-MIPs hold at least 5% of the wall, their own tree is 7% of that wall, line 40%. With that tree on eight threads without loss 0.994 of the time would be left over 45 files, line 0.95.** Their own presolve and root take 47% and nested sub-MIPs 46%.
- **Decision:** Killed at its count and not built. The time is in nested sub-MIPs, not in the tree that would run in parallel. The second count closes it again: nested sub-MIPs take less than before, but the rest is presolve and root, not the tree. The ledger and its briefs number this 26 and the anatomy count 25; early messages have them the other way round.
- **Reopen if:** A lone sub-MIP's own tree holds at least 40% of its wall. Less nesting alone doesn't bring that about: HEUR-04 landed, and it is 7%.
- **Links:** [ledger L131](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L131), [ledger L132](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L132), [thread](https://ampcode.com/threads/T-01a29328-315d-724c-98a8-1bb6492ffc58), [second count](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), HEUR-04, HEUR-59

### PAR-42 · Run root reduced cost and RENS as two parallel tasks · Killed

- **Theme:** Parallel search
- **Proposed by:** the HiGHS Research Space, as brief 27 variant A (model not recorded); Fable 5.2 designed the count
- **Cross-examined by:** The coordinator (Opus 5.5) first closed it as a repeat of PAR-08, then allowed a count; Opus 5.5 (idle-core LNS worker) ran it
- **Mechanism:** Start both root sub-MIPs from the same saved LP point and merge their results in a fixed order, so the second one costs an idle core and no wall time. Also called: root arms in parallel, brief 27 A.
- **Evidence:** 10 long files and seeds 0 to 2 at 8 threads, emulated without new code. The first-pass incumbent is worse than master's on 8 of 30 runs, against a line of more than 3. The saving is 3.14% of pooled wall, or 1.51% without the runs where the gate skips RENS.
- **Decision:** Killed at its count. Without reduced cost's cutoff and fixings, RENS starts from a worse state.
- **Reopen if:** RENS no longer depends on reduced cost's result, or a rule can tell in advance when the pair is independent.
- **Links:** [ledger L142](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L142), [thread](https://ampcode.com/threads/T-01a29362-4db5-71c5-86af-6d6b8850ed05)

### PAR-43 · Run nested sub-MIP pairs side by side · Killed

- **Theme:** Parallel search
- **Proposed by:** the HiGHS Research Space, as brief 27 variants B and C (model not recorded); Fable 5.2 designed the count
- **Cross-examined by:** none recorded
- **Mechanism:** Inside a root sub-MIP, its nested reduced-cost and RENS sub-MIPs run together when both start from identical input, so the path stays the same. B covers level 2, C all depths.
- **Evidence:** 11 files at 8 threads, seed 0, an upper bound from logs. Level 2 saves 0.00% of pooled wall. All depths save 0.21%, with 1 file over 3% (mine-90-10 at 4.47%). Of 59 level-2 reduced-cost calls, 46 had no RENS after them.
- **Decision:** Killed at step 0: the line was 2%. Nested work comes as chains, not as sibling pairs. Variant D, the top-level pair with identical input, was already dead.
- **Reopen if:** The gate before nested RENS opens far more often, so that real pairs exist.
- **Links:** [ledger L139](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L139), [thread](https://ampcode.com/threads/T-01a29328-315d-724c-98a8-1bb6492ffc58)

### PAR-44 · Start nested sub-MIPs beside the parent sub-MIP's cut loop · Killed

- **Theme:** Parallel search
- **Proposed by:** Fable 5.2 (5x roadmap, revision 42), as rank 2
- **Cross-examined by:** Opus 5.5 counted it from traces
- **Mechanism:** Inside a root sub-MIP, launch its nested sub-MIPs from its first LP, next to its own cut loop, and join them in a fixed order. Also called: depth overlap in the root arms.
- **Evidence:** 11 files at 8 threads, seed 0, an upper bound with no loss for late delivery. Pooled over the 10 long files it saves 2.48%, against a line of 3%. The best files are mod011 at 8.02%, mine-166-5 at 7.45% and mine-90-10 at 4.96%.
- **Decision:** Killed at its count. The nested chain is 3 to 4 times longer than the gap it could hide in. PAR-08 also shows that sub-MIPs started from an early LP find worse incumbents.
- **Reopen if:** Nested chains get much shorter, or the target is a family like mod011 where the bound is high.
- **Links:** [ledger L144](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L144), [thread](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130), [thread](https://ampcode.com/threads/T-01a29328-315d-724c-98a8-1bb6492ffc58)

### PAR-45 · Remove allocation and false sharing at 8 threads · Killed

- **Theme:** Parallel search
- **Proposed by:** Neon (gap hunt against COPT and Gurobi)
- **Cross-examined by:** a diagnostic thread measured its share of CPU; a second thread recorded the call sites on the stack with the node-LP kernel
- **Mechanism:** Keep propagation's buffer between calls instead of allocating it each time, write the conflict-age flags only when they change, and reset worker domains in parallel. Also called: N6 Part A, `mmap` and TLB shootdowns.
- **Evidence:** The work it would remove is 0.14% of CPU, as reported by the diagnostic thread. The proposal claimed a gain of 1.04 to 1.12 times. **On the stack system time is 1.33% of the CPU time** (`0f8321664` with the same-path batch, 8 threads, seed 0, mean of 17 long files; highest 4.3% on mkc1, rule R3b). The call sites that allocate take 0.29% of the CPU time (highest 1.40% on mkc1). With every stack that perf couldn't name and every site below the end of its list the most it can be is 0.80%. Shares of system time, page faults and CPU time by site: the arrays of a cut or conflict pool grow in `HighsDynamicRowMatrix::addRow` 7.5%, 22.7%, 0.12%; `HighsNodeLp::snapshot` 2.5%, 11.5%, 0.04%; `HighsNodeLp::refactor` 2.1%, 7.6%, 0.03%; `HighsNodeLp::load` 1.3%, 4.2%, 0.02%; `HighsNodeLp::updateFactor` 1.6%, 5.3%, 0.01%; `HFactor::setupGeneral` 1.1%, 4.9%, 0.02%; stacks without a name 14.6%, 17.0%, 0.24%. Waking and locking take 0.15% of the CPU time. Two things aren't in these figures. libc takes 5.2% of the user cycles, and its callers weren't read. And a share of CPU time doesn't say what an allocation costs in the serial step, where the other workers wait: PAR-13 without its commit that keeps propagation's buffer takes 1.036 times as long on g200x740.
- **Decision:** Killed: too small to matter even if it cost nothing. The mean on the stack stays below the 1% that would reopen it, so models of this size need no further look at system time.
- **Reopen if:** A profile on much larger models shows allocation or cache-line contention above 1% of CPU.
- **Links:** [measurement](https://ampcode.com/threads/T-01a299f4-4b6c-743e-a839-99b162c1bbc0), [proposal](https://ampcode.com/threads/T-01a2987f-fd4c-739a-90ea-619fc8dccb09), [call sites on the stack](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), PAR-13

### PAR-46 · Give each worker's LP the binding cut rows of the others · Parked

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (COPT-gap oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the default-mode table of the first probe
- **Mechanism:** At each sync between rounds, a worker's LP also gets the cut rows that are binding in another worker's LP and that it lacks. Today a worker's new cuts reach the others only through the global pool, and a pool cut enters an LP only when that LP's solution violates it, or when a node from the queue brings its parent's binding rows (`mip_warm_install`). Also called: shared cut rows, `LPU=1`, `mip_share_cut_rows`.
- **Evidence:** Real threads on the stack head `c61db4b3b`, 17 long files, seeds 21 to 25, 8 threads, zero gaps, registered and read once, 170 raw logs, rescored by the coordinator, all Optimal: LP iterations with discarded work 0.996 (0.956 to 1.039), nodes 0.898 (0.839 to 0.960), cut rows per LP solve 1.486 (1.324 to 1.669). The tree shrinks, and each node costs 1.11 times the LP iterations. No file is flagged; n7-3 is the worst at 1.17 (1.09 to 1.25), and g200x740 reads 1.00 (0.76 to 1.32). No times were taken. The first probe, 8 simulated workers on `6c6770cd0` with the node-LP kernel, seeds 2-3, had read LP iterations 0.923 (0.840 to 1.014), nodes 0.784 (0.654 to 0.940) and estimated 8-core wall 0.939 (0.864 to 1.021), with g200x740 at 1.27 in wall.
- **Decision:** Parked on this stack: the line was LP iterations at most 0.95 with the whole interval below 1.00. No further seeds, and no variant with another cut age. Three differences from the first probe's base could explain the smaller effect, and none was tested: a node from the queue now brings its parent's binding cut rows (`mip_warm_install`); rounds now end early; and the global copy of a shared row now counts as in an LP, so a worker that drops the row can't separate it again before the next sync. The first reading could also have been chance, as its interval holds 1.00. Close to CUT-12 and CUT-29, which moved cuts between pools and not into LPs.
- **Reopen if:** A count shows which of the added rows cost the extra LP iterations per node, and a rule set beforehand leaves them out and keeps the smaller tree. Or a worker may separate a global cut that only another LP holds (`e1c2844b6`, a part of the small-win batch) and that change passes: then a shared row is no longer lost to a worker that drops it.
- **Links:** [first probe](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603), [real threads](https://ampcode.com/threads/T-01a2a037-8d97-7235-80e7-a3e2ab647a25), PAR-56

### PAR-47 · Where the extra LP work at many threads goes · Landed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (oracle), after PAR-02 left the cause open
- **Cross-examined by:** rescored by the coordinator from the 102 raw logs
- **Mechanism:** Count the LP iterations that a search with many workers adds over one thread, by cause: nodes solved under an outdated cutoff, a later final incumbent, ramp-up, discarded rounds, and strong branching or separation repeated by several workers. A repair is chosen from the largest part.
- **Evidence:** Upstream 1.16.1, 17 long files, seeds 0-2, 12 simulated workers over 1 thread, zero gaps, all Optimal: LP iterations 1.833 (1.505 to 2.233), nodes 1.842 (1.524 to 2.226). The release leaves out work discarded when one worker ends the search, so this is on the low side. As a mean over files the added work is 1.09 of the 1-thread total, 0.77 before the final incumbent is found and 0.33 after it; in the median file 0.52 and 0.03. By kind: node LPs 0.72, strong branching 0.14, separation 0.14, heuristics 0.08. Counted again on par57 `8f304c60c`, ordinary search with heuristics, 8 real threads over 1, 17 long files, seeds 0-1, all optimal (worker's figures): LP iterations 1.324 (1.117 to 1.571), without neos-3703351-marne 1.286 (1.085 to 1.524); nodes 1.147 (0.847 to 1.553); tree work in counted work 1.516. As a mean over files the extra is 0.45 of the one-thread total: 0.23 at nodes at or above the final cutoff, 0.12 node LPs below it, 0.06 heuristics, 0.04 cut rounds, 0.02 strong branching. Without marne 29% of the extra is above the cutoff, not 50%.
- **Decision:** The measurement is done, and no thread works on it. Split by cause on master `adf216d8f`, seeds 0-2, 1.80 (1.48 to 2.17): no cause leads by the rule written beforehand. Nodes above the final optimum hold 52% of the extra work before the final incumbent in the mean file and little in the median file. In the split by logarithm no part is above 34%, so removing any one of them whole would leave at least 0.82 times the LP iterations. HEUR-35 takes nodes above the optimum and LP-02 the first LPs of queued nodes. Which late results grow the proof tree was then counted with sharing at once, heuristics off, a cutoff at or just below the optimum, 11 files, seeds 0-2: 8 workers take 1.374 (1.080 to 1.748) times the LP iterations of one thread, and 1.001 (0.865 to 1.157) with everything shared. One part is named by the rule written beforehand, pseudocosts: 1.184 (1.029 to 1.362) when it is the first part shared and 1.092 (0.998 to 1.196) when it is the last. Conflicts (1.104 and 1.091) and what the parallel lock switches off (1.107 and 1.107) are not shown and not ruled out. At 12 workers pseudocosts read 1.159 (1.054 to 1.275). Sharing in the count has no delay, so this is the most a real build could save. PAR-50 found later that a shared cut or conflict pool is never aged in this kind of probe. The arms that share cuts or conflicts (kL2, kL4 and kL6) probably carry that fault, and so do the readings of a part as the last one shared; this wasn't measured and nothing was run again. Pseudocosts as the first part shared (1.184) aren't touched. Whether a deterministic build can get near it is for the oracle to answer.
- **Reopen if:** A deterministic build shares pseudocosts faster than once a round, or the split is wanted on a head with the lanes (HEUR-37).
- **Links:** [oracle](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603), [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4)

### PAR-48 · Apply the workers' dual proofs at the sync · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (oracle)
- **Cross-examined by:** a second Opus 5.6 thread ran the count on the oracle's prototype and repeated its 22 seed-0 base runs exactly
- **Mechanism:** At one thread, the dual proof of a node LP tightens global bounds and adds cliques. While workers run, the parallel lock turns this off. Keep each proof with its worker and apply it at the sync, in worker order. Also called: lock proofs, `CLQ=2`.
- **Evidence:** Proof mode, 11 long files, seeds 0-2, 8 simulated workers, LP iterations over today: 0.985 (0.956 to 1.016). It kept 88,362 proofs, and 23 of 33 runs did not change at all. The best file is mkc1 at 0.87. At one thread, dropping the proofs reads 0.982 (0.937 to 1.029) and turning node probing off 0.956 (0.919 to 0.995), so losing either costs nothing there. With the whole lock off in the simulation, today reads 1.107 (0.992 to 1.236) over it; taking away proofs reads 1.034 (0.979 to 1.091) and probing 1.018 (0.987 to 1.050).
- **Decision:** Killed: the line was at most 0.95 with the upper end below 1.00. Ordinary search was not run. No part of the lock is shown to cost LP iterations over three seeds. This agrees with TREE-02 and PAR-24, which found no lever in node probing.
- **Reopen if:** A model family turns up where dropping the proofs at one thread clearly costs LP iterations.
- **Links:** [count](https://ampcode.com/threads/T-01a29d64-1235-75d8-b62b-51dbd2ac616f), [prototype](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603)

### PAR-49 · Exchange what workers learn inside a round · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (oracle)
- **Cross-examined by:** a second Opus 5.6 thread ran the registered screen on the oracle's prototype; the coordinator (Opus 5.6) rescored its LP iterations and nodes from the raw logs
- **Mechanism:** Every 100 units of work each worker stops, all exchange pseudocosts, conflicts, cuts and incumbents, and each continues its dive. A unit is an LP iteration; a node counts 5 and a separation round 100. Unlike PAR-17 the plunge survives the stop, and unlike PAR-20 more than the cutoff is shared, at a repeatable point. Also called: mid-round exchange, `XQ=100 XB=71`. Its ceiling, `LIVE=63`, shares everything without delay and can't be built. The ceiling shares five things that the exchange doesn't: (1) one LP, so every cut row and the last basis serve all workers; (2) global bounds that a worker finds; (3) what the parallel lock turns off, such as cliques from dual proofs and bounds from probing; (4) cuts that never entered an LP; (5) no delay at all, and more than that: simulated workers run one after another, so a later one sees the whole round of an earlier one. Part 5 can't be built, and its share of the gain is unknown.
- **Evidence:** Ordinary search, 17 long files, seeds 0-2, 8 simulated workers, node-LP kernel on, LP iterations over today: exchange 0.921 (0.863 to 0.983), ceiling 0.744 (0.651 to 0.850), ceiling over exchange 0.808 (0.705 to 0.927). Estimated 8-core wall of the exchange: 1.058 (0.936 to 1.196) if each worker waits for the results its path used. By kind of work, in logarithms: the ceiling saves 0.296, of which 0.213 is at nodes below the final optimum, mostly node LPs after the final incumbent (0.129) and separation (0.041). The exchange saves 0.082. It matches the ceiling on nodes solved under an outdated cutoff (0.033 against 0.025) and on repeated strong branching (0.012 against 0.014), and saves only 0.025 at nodes below the optimum, with an interval that includes 0.
- **Decision:** Killed: the line was at most 0.90. Faster news of incumbents, pseudocosts, conflicts and LP cuts isn't what most of the ceiling's gain comes from. The logs show which work the ceiling saves, and can't show which of the five parts saves it; no arm shared one part alone. PAR-48 found no gain from dual proofs in proof mode, which speaks against that piece of part 3. Part 1 is the nearest to PAR-46, whose count on other seeds was 0.923 (0.840 to 1.014).
- **Reopen if:** An ablation of the ceiling in ordinary search, on one binary, shows that a part which can be built carries the gain.
- **Links:** [screen](https://ampcode.com/threads/T-01a29d64-00c9-7312-a85f-dc8e7862fd70), [prototype](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603)

### PAR-50 · Pseudocosts that all workers share · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (research coordination), from PAR-47's count by part
- **Cross-examined by:** the coordinator (Opus 5.6) rescored LP iterations and nodes from the raw logs
- **Mechanism:** Workers learn pseudocosts alone during a round and share them at the sync. Share them earlier, with a fixed lag on the work clock, so that nobody waits and the search stays deterministic. Then use the same data better, for example by not repeating strong branching that another worker has claimed. Unlike PAR-49 it shares one part. The median prior and other strong-branching budgets failed in PAR-02.
- **Evidence:** PAR-47 in proof mode, 11 files, 8 workers: late pseudocosts cost 1.184 in LP iterations as the first part shared and 1.092 as the last. That was sharing with no delay. In ordinary search, highs-v23 with the node-LP kernel, 17 long files, seeds 30-32, 8 simulated workers, LP iterations with discarded work over today's, shared with no delay: pseudocosts 0.863 (0.803 to 0.927), better by at least 5% on 12 files and worse than 1.05 on none; with conflicts 0.840 (0.762 to 0.926); everything except pseudocosts 0.781 (0.695 to 0.877); everything 0.663 (0.575 to 0.764). Worker's figures for estimated wall: 0.930, 0.957, 0.865 and 0.774. None of these arms can be built: a simulated worker also sees the whole round of the workers before it. With the workers interleaved every 25 units of work, pseudocosts read 0.912 (0.848 to 0.981). The other parts, each left out of full sharing: conflicts, cuts, global bounds, one shared LP, tree probing and cliques from dual proofs aren't shown to cost anything. What the parallel lock switches off is, 1.367 as the last part, and its unsplit rest 1.314 (1.138 to 1.518). Of five groups of that rest only pool ages meet the line, 1.210 (1.050 to 1.394) and 1.191 (1.035 to 1.371) on fresh seeds 33-35. The probe caused much of that: it never aged a shared cut pool, which today's search ages after each round. With that ageing, in a check outside the rule, pool ages read 1.096 (1.028 to 1.168) on seeds 30-32 and 1.027 (0.929 to 1.136) on seeds 33-35, and the whole rest 1.189 (1.110 to 1.274), seeds 30-32 only.
- **Decision:** Killed as built. Step 1 passed its line of 0.95, but the form that can be built, PAR-51, found no gain in estimated wall once waits are counted (0.999, against a line of 0.97). The rest of the lock is spread over several parts, none shown alone on fresh seeds once the probe ages its cut pool as today's search does. "Not shown" for conflicts and cuts isn't "saves nothing": the intervals reach 1.121 and 1.099. PAR-49's "Reopen if" isn't met. One thing seen on the way has its own entry, PAR-56.
- **Reopen if:** Workers can hear each other's pseudocosts without waiting for one another.
- **Links:** [thread](https://ampcode.com/threads/T-01a29d64-1f7d-7206-b4b5-c1ec2f3bc104)

### PAR-51 · Exchange with a fixed lag in which nobody waits · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (research coordination), from PAR-49
- **Cross-examined by:** a second Opus 5.6 thread, which wrote the threaded design for pseudocosts and found that heard conflicts aged a worker's own scores twice; that was repaired before the runs below
- **Mechanism:** What a worker learns in period k reaches the others in period k+2 or later, read from work clocks (LP iterations). The package is pseudocosts, conflicts, incumbents, global bounds and the binding cut rows of the others' LPs (PAR-46), or a part of it. Nobody waits for the latest period, but a worker still waits when another is more than a period behind. PAR-49 shared after every period and lost its gain to waiting. PAR-28 lost its gain to idle time too.
- **Evidence:** Development runs only, rescored by the coordinator from the raw logs: simulator on `staged/stack` with the early round end, 11 of the 17 long files, seeds 1-3, 17 settings, over the same binary without the exchange. Best estimated wall, waits counted: pseudocosts, conflicts, incumbents and global bounds at period 400, 0.999 (0.945 to 1.056), with LP iterations 0.920 (0.864 to 0.979). Pseudocosts alone: best at period 1600, wall 1.002 (0.966 to 1.039), LP iterations 0.987 (0.961 to 1.014). Adding cut rows inside the round showed no gain and made noswot need 1.25 to 1.28 times the LP iterations. **On PAR-57's counted clock**, the first condition below, the waits were counted by replaying logged rounds, 17 long files, seed 0, 8 simulated workers, new clock over old at a period worth 400 iterations. If a worker shows its clock only at nodes the ratio is 0.90 (0.72 to 1.02); if the clock moves evenly inside a step it is 0.17 (0.08 to 0.28). The code shows its clock between steps, so the truth lies between them, and the line set beforehand, at most 0.37 with the upper end below 0.6, is neither met nor missed. PAR-57's own simulated run with an exchange every 10 ms on that clock, same files and seed, reads 1.044 (0.952 to 1.146) in estimated wall and 0.949 (0.804 to 1.120) in LP iterations over the clock alone.
- **Decision:** Killed as built, by the stop rule set before these runs were read: no fresh seeds if the best development setting is above 0.97 of the wall. The screen on seeds 52-54 and the confirmation never ran, so the line of 0.93 was not tested. Short periods save LP iterations and lose the time to waits; long ones wait little and save little. The counted clock doesn't bring it back: at a period of 40 ms the best case is 3% to 4% of the wall, which 17 files can't show, and a period of 10 ms loses time. A simulation at 40 ms was not run for that reason.
- **Reopen if:** Waits of at most 1.7% of the wall are measured, not replayed, at a period that still saves 8% of the LP iterations. Or tree work becomes so large a share of the wall that 8% fewer LP iterations are worth more than 5% of it. Or PAR-50's interleaved runs name a part that can be built and isn't in this package.
- **Links:** [thread](https://ampcode.com/threads/T-01a29d64-00c9-7312-a85f-dc8e7862fd70), [threaded design](https://ampcode.com/threads/T-01a29ddb-9208-7069-a8cf-8428bd16d3e7), [ablation](https://ampcode.com/threads/T-01a29d64-1f7d-7206-b4b5-c1ec2f3bc104)

### PAR-52 · Split the tree between workers in a better way · Killed

- **Theme:** Parallel search
- **Proposed by:** the owner asked for a change of structure; Opus 5.6 (research coordination) wrote the brief
- **Cross-examined by:** none recorded
- **Mechanism:** Hand out nodes that are far apart and never two from one plunge, let a worker keep a subtree for several rounds, or let the number of diving workers follow the gap. Close to PAR-10, 19, 27, 29, 31 and 32.
- **Evidence:** No split was built or simulated. Count of the overlap between workers, probe build on `6c6770cd0` with the node-LP kernel, 17 long files, seeds 0-2, 8 simulated workers. Share of LP iterations spent at nodes that a sibling's conflicts, global bounds or incumbent of the same round exclude, mean file, with two prepared nodes and with eight. In time, the sibling already had the result by its work clock: 4.1% (1.9 to 6.3) and 4.5% (2.2 to 6.8). Serial, a lower-numbered worker found it at any time in the round: 5.5% (1.6 to 9.3) and 5.7% (2.2 to 9.3). Any sibling at any time, mutual cases counted twice: 8.2% (3.3 to 13.1) and 8.5% (3.8 to 13.1); mkc1 and n7-3 carry this one. In time, the median file reads 2.9% and 3.4%, and before and after the final incumbent the mean file splits into 2.8 and 1.2 points, and 3.5 and 1.0. Late incumbents are 3.4 of the 4.1 points and 3.8 of the 4.5. With two nodes, 86% of the LP work is in dives whose start node shares half of its branchings with a sibling's dive, and these hold 94% of the avoidable work on the last reading, so nearness doesn't single it out. The coordinator recomputed the three readings for two nodes and for eight. Rows and siblings' cuts are not counted, so all readings are low by an unknown amount. Counted again on par57 `8f304c60c` with cuts, results in time by the work clocks, 17 long files, seeds 0-1 and 2-3 (worker's figures): strong branching and cuts that a worker repeats after another worker of the same round are 0.016 and 0.018 of counted work. Nodes dealt to different workers are closer relatives than chance (0.63 and 0.61, chance is 0.5) and near pairs repeat more, but what closeness explains is 0.004 and 0.005 of counted work, against a line of 0.04. That is the count the reopen line asked for, so it stays killed.
- **Decision:** Killed at its count: in time, the reading the 8% line is meant for, is 4.1% and 4.5%, and PAR-49's exchange already gets most of that. The thread had fixed its stop on the last reading, which passes at 8.2%; the coordinator overruled that, because it counts mutual cases twice and rests on two files.
- **Reopen if:** A count that includes rows and siblings' cuts reads 8% or more in time.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ddb-9208-7069-a8cf-8428bd16d3e7), [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4)

### PAR-53 · A round-end clock that follows time better than LP iterations · Parked

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (parallel-search oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) ruled which of two definitions of the ceiling counts and recomputed the measured walls and the paths; the replay is the worker's
- **Mechanism:** The early round end (PAR-01) balances LP iterations between workers. Seconds per iteration differ, and separation, factorisation and strong branching cost time that LP iterations don't count. Weigh counts that a worker already has into one deterministic clock with the same weights for every file.
- **Evidence:** Real threads, 17 long files, seeds 0-2, no node-LP kernel. A replay of the round end with each worker's true seconds as its clock takes 0.959 (0.948 to 0.970) of the wall with LP iterations. Without the waits for published seconds it takes 0.936 (0.919 to 0.953); that definition came after a trial on four of the files. The replay keeps the logged rounds, so it can't show how another clock would change the tree. The projection of PAR-54 promised more than the wall gave (0.830 against 0.894 on these runs) for two reasons: unequal time per LP iteration, about five eighths of the gap, and waits inside the rule, about a third. No slowdown from shared memory showed, in a test that understates it. In a round, the dearest worker's second per LP iteration is typically 1.4 to 4.1 times the cheapest's, by file.
- **Decision:** Parked: the line was 5% of the wall and the ceiling is 4.1%. A fitted clock would keep only part of that. None was fitted.
- **Reopen if:** A round end needs less waiting, so that a replay of these logs with every wait charged saves at least 5% with true seconds. Or the node-LP kernel, which changes what an LP iteration costs, makes the same count on the merged stack reach 5%.
- **Links:** [count](https://ampcode.com/threads/T-01a29ac1-47ee-72bd-802b-df9c27e391be), [oracle](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603)

### PAR-54 · Where the wall goes at 8 workers · Landed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (parallel-search oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) recomputed the shares from the raw logs with a second parser
- **Mechanism:** Estimated wall is the main thread's CPU outside the rounds plus the slowest worker of each round. Split it into parts and say what each could give at most. Also called: critical path.
- **Evidence:** `adf216d8f`, 17 long files, seed 0, 8 simulated workers. Outside the rounds 0.281 (0.153 to 0.409), rounds with fewer than 8 workers 0.165 (0.106 to 0.224), waiting in rounds with all workers 0.272 (0.191 to 0.353), work in them 0.282 (0.191 to 0.374). LP iterations 1.374 times one thread. Oracle's figures, not recomputed: on top of the round end and eight prepared nodes, taken one after another, no waiting leaves 0.88 of the wall, the tree work of one thread 0.74, and rounds with fewer workers spread over all cores 0.59. Helpers for strong branching give 0.945 (0.919 to 0.971) at most, root sub-MIPs beside the first rounds 0.949 (0.917 to 0.982) at most.
- **Decision:** A diagnostic. Changes to the parallel search are judged by estimated wall, since a saving in LP iterations counts for about half in wall. Neither helper idea gets a brief alone. The first agrees with PAR-34.
- **Reopen if:** The stack is frozen, or the node-LP kernel lands: both move the shares.
- **Links:** [thread](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603)

### PAR-55 · Idle cores do a busy worker's strong branching and separator rows · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (parallel-search oracle), as the combined design asked for by the coordinator
- **Cross-examined by:** the coordinator reran the thread's own scorers on the raw logs, and the replayed ratios, path counts and exactness counts agree; the separator cost on two cores and the reading of PAR-07 were not checked
- **Mechanism:** At the start of a strong-branching call or a separator phase the worker stores its state. Idle cores then solve the LPs that the loop is predicted to want, or work off separator rows, each from that state and with its own random stream. The worker takes the results in today's order, so neither who computed them nor when can change the path. Pseudocosts, conflicts, cuts and incumbents still wait for the sync, and nodes, prepared nodes and round ends stay as they are. Also called: idle-core service.
- **Evidence:** Replay of logged runs on the stack with the node-LP kernel and PAR-01's early round end, 17 long files, seeds 0-2, 8 simulated workers, estimated wall: strong branching in rounds with fewer than 8 workers 0.921 (0.891 to 0.952), separator rows in those rounds, at the root and in its sub-MIPs 0.906 (0.861 to 0.954) after that, both 0.835 (0.779 to 0.894). Without the round end, as in the builds frozen on 2026-12-22, both read 0.836 (0.780 to 0.895). Costs come from real threads: two threads solve the LPs of a call in 0.551 of one thread's time, copies included, with 0 of 3,101 LPs different; separator rows cost 1.23 times today's seconds on one core and 0.73 on two. In ordinary runs 5,407 of 5,407 LPs solved on a copy equal the loop's own bit for bit. Whole runs with a team of four threads on separator rows equal those with one, 17 of 17 files, seed 0. PAR-07's opportunistic form of the first part read 0.898 over 20 pairs on real threads. Making the units independent changes the path once: LP iterations over today 0.994 (0.905 to 1.091), seeds 0-2 of the probe. **The built step 1, on fresh seeds 501 to 512 and 17 files, costs 1.068 (1.010 to 1.130)**, rescored by the coordinator from the 408 raw logs; without mc7 1.055 (1.001 to 1.112), and no single file decides it. On 8 physical cores, lines and script fixed before the run, rescored by the coordinator from the raw lines: a team of eight needs 0.235 of one thread's time for 961 predicted LPs of five files, none different, and 0.210 of today's seconds for separator rows to the end of the root. The replay had assumed 0.21 and 0.18. A second run reads 0.222 and 0.214. mc7 alone is above the line for the LPs, at 0.310 and 0.306; the line is on the pooled figure. The separator figure compares two root paths, with other LP iterations.
- **Decision:** Killed. Step 1, the independent units on one thread, missed both lines set before the count: a mean of at most 1.03 and an upper end of at most 1.10. Step 2, the service, was not built. By the worker's estimate about 0.985 of the wall would be left if real threads keep half of the replayed gain, as they did for PAR-01. No arm had one part alone, so the count can't say which part costs the work. The strong-branching part alone would end near 0.96 by the same estimate, before any cost of its path, so a second count was not ordered. The patch is not pushed.
- **Reopen if:** A form of the service keeps today's path exactly.
- **Links:** [thread](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603), PAR-07, PAR-33, PAR-34, PAR-37, PAR-38 (each named a condition that now holds), PAR-28 (rolling rounds, the next step: 0.942 at most after this one)

### PAR-56 · Release a worker's own cuts when they leave its LP · Parked

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (PAR-50's thread), from its last ablation
- **Cross-examined by:** the coordinator (Opus 5.6) read the code of `master` `2ce5c51e0`, and rescored the count on real threads from the raw logs
- **Mechanism:** With several workers, a cut from a worker's own pool gets the age -1, "in an LP", when it is added. When it leaves the LP, `lpCutRemoved` returns early because the parallel lock is on, and leaves the change of age to the next `performAging` of that pool. For a worker's pool that hardly ever comes. The cut then can't be separated again from that pool, the duplicate check refuses a new copy, and it never ages out, so it also stays in propagation. Only that worker writes to its pool, so it could release the cut at once. Cuts that are in an LP at the end of a round also have a copy in the global pool, which every worker separates from; those that left earlier in the round don't. This is the change of CUT-29 (arm G5), found again without knowing of it.
- **Evidence:** Simulated 8 workers, seed 30, noswot, ran12x21, ran13x13 and g200x740: 45,488 cuts left their last LP in the workers' own pools and none was released, with no ageing of those pools. In the global pool 20,620 of 21,241 were. PAR-50's 1.19 for pool ages is no estimate of the cost, because that comes from one shared pool. Count on real threads, `2ce5c51e0`, 17 files, 8 threads, seed 30: 94,232 own cuts left their last LP, all were held back and none was released; 23,750 of them (25%) had no copy in the global pool then. In 34.9% of node separation rounds, as a mean over files, at least one held-back cut without a copy is violated, from 0 on six files to 92.7% on noswot. A violated cut isn't always one that would be chosen, so this says how often there is something to gain and not how much. The release on `2ce5c51e0`, without the node-LP kernel, read 0.933 (0.900 to 0.968) in LP iterations on seeds 30 to 32 and 0.952 (0.923 to 0.983) on seeds 36 to 41, no file flagged in either. No time was measured. The build that ships is `0f8321664` on `8f304c60c`: one thread takes the same path as `8f304c60c` on 19 files, two runs at 8 threads are identical on 17, 56,933 cuts were released, ten fault counts on the workers' pools are 0, and ThreadSanitizer reports nothing on three files. `light-t8`, `wide-t8` and `tree-t8` against upstream, two seeds each: 0 failures in 63,036 cases; 7,484 of the 8,701 in `tree-t8` have no proven optimum, so there the answers are audited and compared only. **On this build it reads 1.0016 (0.978 to 1.026) in LP iterations over `8f304c60c`**, seeds 701 to 705, 17 files, 8 threads, no file flagged; estimated wall 0.998 (0.982 to 1.013). CUT-29 had read 1.002 (0.961 to 1.045) on seeds 0 to 5 on an older base. Weighted by their intervals, CUT-29 and the readings on seeds 36 to 41 and 701 to 705 give 0.986 (0.971 to 1.002).
- **Decision:** It passed on `2ce5c51e0`: the count met its line of 5%, and LP iterations were below 1.00 on seeds 30 to 32 and again on seeds 36 to 41 read alone, with no file above 1.02 and its interval above 1. So it was to go into the next stack on top of PAR-57. On that build it misses the line of rule R2, a mean below 1.00 on seeds 701 to 705, and leaves the batch of small wins (MEAS-17). The coordinator leaves it out of the next stack: rule R2 was set before the runs and read the build that ships. Rule R7 (MEAS-17) still has it as a switch, and its figure there decides nothing.
- **Reopen if:** A stack without the node-LP kernel is to ship, or a count on the stack shows that own cuts held back are violated and would be chosen, and not only violated.
- **Links:** [thread](https://ampcode.com/threads/T-01a29d64-1f7d-7206-b4b5-c1ec2f3bc104) [small-win batch](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), CUT-29

### PAR-57 · A round-end clock of counted work · Landed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (parallel redesign thread); PAR-53 is the earlier form
- **Cross-examined by:** the coordinator (Opus 5.6) rescored seeds 1 to 3 from the raw logs with the thread's scorers, and the LP iterations with a script of its own. It read both commits, the scorer and the logs of the first seven gates, and rescored the deciding run from all 380 logs
- **Mechanism:** The early round end (PAR-01) stops a worker once enough others have finished before its own clock, and the clock is LP iterations. A second buys a different number of them in each worker of a round. Use a weighted sum of counts instead: kernel iterations, factor entries, rows refactored, LP size, entries propagated and separated, nodes. One fixed set of integer weights serves all files, so wrong weights cost waiting and never repeatability.
- **Evidence:** **Timed on the stack `c61db4b3b`, 19 long files, seeds 601 to 610, 8 threads on eight real cores: wall 0.956 (0.929 to 0.985) of the stack without it, LP iterations 0.984 (0.959 to 1.010), no file flagged.** At twice its width the interval reaches 1.014. Before the build, as an estimate: simulated 8 workers on the stack with the node-LP kernel and PAR-01, 17 long files, seeds 1 to 3, both sides with PAR-55's service: estimated wall 0.926 (0.883 to 0.972), by seed 0.952, 0.906 and 0.922, against a line of 0.95 set before these runs. LP iterations 0.961 (0.911 to 1.014), so fewer aren't shown. Without ran13x13 the wall reads 0.943 (worker's figure). These are estimates, not timings; PAR-01 kept about half of its own. PAR-53's ceiling of 0.959 had no kernel and kept the logged rounds, so it can't show a changed tree. From the same logs, by the worker: a round without any waiting would give 0.822 of the wall, and perfectly spread rounds with every result shared at once 0.603, so no redesign of the rounds alone gives 3x to 5x. The timing kept about 60% of that estimate. At one thread the path is the same on 19 files and instructions are 1.0002. All gates pass with 0 failures. tree-t8 is the one that tests the round end: 6,189 of its 29,588 runs have more than one node, against 56 of 211,514 in light-t8 and wide-t8. No run crashed, in portable builds; the base `c61db4b3b` did on sealed files in the `best` build (MEAS-01).
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`a3171f0ed`](https://github.com/mark-lawrenson/HiGHS/commit/a3171f0ed3d6fe3c38e1e6b1384741b9c537966a) and [`ea65b3d98`](https://github.com/mark-lawrenson/HiGHS/commit/ea65b3d982e36ee730032cc54ab931dfd9899998). It had passed its lines: wall at most 0.97 with the whole interval below 1, LP iterations at most 1.03, no file flagged, set before the build. The timing says nothing about `master` or upstream.
- **Reopen if:** Workers wait at the end of a round again. After a change to the node-LP kernel, propagation or separation the weights may fit seconds less well; that costs waiting, never repeatability.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-d6d0-709e-9874-e09952660634), PAR-01, PAR-17, PAR-51, PAR-53, PAR-55

### PAR-58 · Let a worker separate global cuts that only other workers' LPs hold · Active

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (small-win batch), from commit `b097cdb71` of upstream HiGHS (#3986) by Mark Turner; T-01a2a1cf-d1ba found it in the code on its own
- **Cross-examined by:** a hunter of the same thread wrote the repair a second time, with the same pool states in 700 of 700 mocked runs; a reviewer found that the unit test no longer compiled, and it does now
- **Mechanism:** While the workers run, the global pool skips every cut with the age -1, "in some LP at the last sync". A worker so can't get a violated cut that its own LP lacks as long as another worker's LP holds it, and the duplicate check refuses a copy that it finds itself. Skip only the rows of the worker's own LP. Upstream's other half gives each worker its own conflict scores and isn't taken. Also called: held cuts, hidden cuts.
- **Evidence:** A count on 17 long files (8 threads, one seed): 69% of the separations of the global pool leave out such a cut. **On 28 files with 32 runs each at 8 threads, LP iterations read 0.991 (0.964 to 1.018) and the counted critical path 0.987 (0.969 to 1.005), no file flagged (rules R7 and R7d).** **Six repairs and TREE-61 together read 0.917 (0.832 to 1.010) in LP iterations on 29 files and seeds that none of them had seen, no file flagged (rule R9).** Upstream's author reports 5% on his own test set.
- **Decision:** `593fb7637`, and `7cef1c032` on the next 2x stack. It met its count line (5%), its line in R7 and, with the others, the line of R9. **On that stack the set reads 0.881 (0.816 to 0.951) in LP iterations, on 19 long files and seeds 1301 to 1320, no file flagged (rule R10, see CUT-56).** **With the kernel off, as `master` has it, the nine commits of part B read 0.872 (0.813 to 0.934) on the same files at seeds 1501 to 1510 (rule R15).** The whole interval had to be below 1.00, so they stay together. They land only after a timed test with more parts. No speedup of the set is claimed.
- **Reopen if:** Not applicable while active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), PAR-56, PAR-62

### PAR-59 · Keep the pseudocosts of the last round at a tree restart · Parked

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (small-win batch); T-01a2a1cf-d1ba found it in the code on its own
- **Cross-examined by:** two hunters of the same thread found it without knowing of it; a reviewer of the same thread (Opus 5.6) read the code and found no wrong answer, no race and no dependence on timing
- **Mechanism:** The global pseudocosts take over what the workers learnt at the start of each round. A tree restart comes at the end of a round and copies the global ones for the new root, so the samples, inferences and conflict scores of the last round of all workers are lost. Sync them first.
- **Evidence:** The tree restarts on 3 of 17 long files and on 1 of the 12 files of `corpus` with at least 500 nodes, once each (8 threads, one seed). Such a restart loses 558 to 868 samples, 1.3% to 2.5% of those of the whole run.
- **Decision:** Parked. `8b2c50d6a` is built and reviewed, but four files are too few to read a gain or a loss.
- **Reopen if:** A rule that restarts the tree more often is taken up, or at least ten permitted files restart in the tree.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), CON-23

### PAR-60 · Shared incumbent written from a worker, and the acquire order of popSleeper · Landed

- **Theme:** Parallel search
- **Proposed by:** T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46; the second part is upstream #3992
- **Cross-examined by:** the coordinator read the diffs and rescored the paths from the raw logs
- **Mechanism:** (1) When all integer columns of a node are fixed and its LP has failed, `HighsSearch::branch` solves a fresh LP. That LP had no worker, so in a parallel round a feasible point of it, when it is unbounded, went to the shared incumbent from a worker thread. It now goes to the worker. The write after rounding can't be reached there, because no integer column is fractional. (2) `popSleeper` read `nextSleeper` after a relaxed load. Both loads now acquire.
- **Evidence:** (1) Without the change a unit case trips the `!parallelLockActive()` assertion in a debug build. (2) has no unit case: on x86 the release binary is byte for byte the same with and without it. Status, bounds, nodes and LP iterations are identical on the 19 long files at 8 threads and at 1 thread, seed 0, on both bases. How often a real model reaches (1) was not counted.
- **Decision:** `e96599ade` and `9e70beb7b` landed in the second set of PRE-11, whose gates ran once on its last commit, `ba6844b28`. The lines were met on `bf89766c0` and again on `adb857943`. No speed effect is expected.
- **Reopen if:** an incumbent is written while the parallel lock is on
- **Links:** [thread](https://ampcode.com/threads/T-01a29dd6-f358-7304-b114-64bde0174dcb), [finder](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46)

### PAR-62 · Four repairs of what a worker doesn't see during a round · Active

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (small-win batch); T-01a2a1cf-d1ba found (a) and (b) in the code on its own
- **Cross-examined by:** a reviewer of the same thread (Opus 5.6) read the code and found no wrong answer, no race and no dependence on timing
- **Mechanism:** (a) Slack bounds: a worker's domain knows no least activity for a cut that isn't propagated, so the separators lack a bound for its slack. (b) Node counts: before a round each worker takes up to eight nodes out of the queue, and the counts of open nodes per column that rank reasons, covers and ties lack them. (c) Unlink: a sync adds cuts before it brings the ages up to date, so cuts in use lose their propagation. (d) One choice: the cuts that a worker takes from its own pool shut out better cuts of the global pool.
- **Evidence:** Counts on 17 long files (8 threads, one seed): (a) 38% of the slack bounds asked for are missing, (b) a round takes 75% of the open nodes, (c) 13 files unlink cuts at a sync, 15% of them in use, (d) in 63% of the separations of the global pool a better cut loses. **On 28 files with 32 runs each at 8 threads, LP iterations read (a) 1.002 (0.975 to 1.030), (b) 0.979 (0.953 to 1.005), (c) 0.997 (0.960 to 1.035) and (d) 0.968 (0.926 to 1.012), no file flagged (rules R7 and R7d).** The counted critical path reads 1.008, 1.000, 1.006 and 0.978. (c) shows no gain of its own: its figure leaves out mine-166-5, because R7's rows missed that it can act there, and with that file it reads 1.001 (0.965 to 1.039). (d) takes 1.242 times the LP iterations on lectsched-4-obj, and a file is flagged from 1.25. **Six repairs and TREE-61 together read 0.917 (0.832 to 1.010) in LP iterations on 29 files and seeds that none of them had seen, no file flagged (rule R9).** lectsched-4-obj reads 1.024 there.
- **Decision:** All four met their count lines: `5240a185c`, `3463b5ab9`, `686fb9477` and `a583e454d`. (a) missed its line in R7, a mean below 1.00, and is out. (b), (c) and (d) met it and, with the others, the line of R9. On the next 2x stack they are `af8c13683`, `cffdec740` and `20be17936`. **On that stack the set reads 0.881 (0.816 to 0.951) in LP iterations, on 19 long files and seeds 1301 to 1320, no file flagged (rule R10, see CUT-56).** **With the kernel off, as `master` has it, the nine commits of part B read 0.872 (0.813 to 0.934) on the same files at seeds 1501 to 1510 (rule R15).** The whole interval had to be below 1.00, so they stay together. They land only after a timed test with more parts. No speedup of the set is claimed.
- **Reopen if:** Not applicable while active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), PAR-58, PAR-63, CUT-29

### PAR-63 · Sync proofs of infeasibility as proofs, and reset ages in a worker's own pool at once · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (small-win batch); T-01a2a1cf-d1ba found both in the code on its own
- **Cross-examined by:** a reviewer of the same thread (Opus 5.6) read the code and found no wrong answer, no race and no dependence on timing
- **Mechanism:** (a) The sync copies a worker's long proofs of infeasibility into the global pool as ordinary cuts, which are too long to propagate. (b) In a worker's own pool the reset of a cut's age waits for the sync, though nobody else uses that pool, so a cut can be deleted soon after it propagated.
- **Evidence:** On 17 long files (8 threads, one seed): (a) 1.0% of the cuts that a sync copies are such proofs, at most 11.5% (mine-90-10); (b) 0.2% of the cuts that these pools delete had propagated and have no global copy.
- **Decision:** Killed at the count. Both lines were 5%. `cba76f763` and `e860356bb` work and take the path of their switches.
- **Reopen if:** (a) Proofs become a larger share, for example because more nodes are pruned by an infeasible LP. (b) A smaller pool limit makes the pools delete younger cuts.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), PAR-62, the fix for reused cut slots ([thread](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c))

### PAR-64 · What node order, switching and dispatch could give at most · Landed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (node selection thread), for the Space's request of 2026-12-23
- **Cross-examined by:** the coordinator (Opus 5.6) read `ceiling.py`, reran the scripts on the raw logs and got the same 0.470, 0.434 and 0.355; a second scorer, written from the definitions before this one was opened, reads 0.478 on seeds 0-1 as well and found no error; it named what the three leave out, and the line for the wider claim was raised to it before any one-thread log existed
- **Mechanism:** Log every node, strong-branching LP, deal, round and restart check on an unchanged path, then take three costs off the critical path, each perfectly and for free: nodes at or above the final cutoff (order), what a queued node costs over a sibling of the same tree, depth and gap (switching), and all waiting (dispatch). Also called: count A, ceilings, `ceiling.py`.
- **Evidence:** par57 `8f304c60c`, 17 long files (not neos-885086, ab67-40-100), 8 threads, seeds 0-3, 68 solves, all optimal; five files keep nodes, LP iterations and objective of the plain build. Critical path left, counted work, geometric mean over files: order 0.913, switching 0.711, no waiting 0.722, **all three 0.470, so these three give 2.1 times at best**. On the judging seeds 2-3 it reads 0.462; without neos-3703351-marne 0.467 over all four seeds. With the cut rounds of queued nodes left in, since the tree grew without them on 13 of 16 files in Track 3's knockouts, 0.570. In seconds instead of counted work the three leave 0.52 on seeds 0-1, with today's sync. With the tree of one thread in place of the one that eight workers built (34 one-thread solves, seeds 0-1, all optimal) the three leave 0.434 (0.338 to 0.557). With restarts and every other sized item perfect too, and 27% of the later root passes gone, 0.355 (0.266 to 0.472) is left, or 0.397 with the cut rounds of queued nodes kept: **2.8 and 2.5 times**. A tree that also fills the seven threads beside the root would leave 0.299, or 0.341 with the cut rounds kept. All of this takes the proof tree of one thread as given; what another order teaches branching and cuts isn't covered (TREE-51, TREE-55). The main thread alone takes over a third of the path on 8 of the 17 files, so there a free tree would miss 3 times too. Of the whole path 0.313 is the root on the main thread, 0.114 the first round of each tree and 0.090 the rounds until eight workers have nodes. A queued node costs 15.4 times the counted work of a sibling and 7.0 times its LP iterations, strong branching on new columns left out; 56% of the work is its cut rounds. That excess is 0.141 (0.111 to 0.172) of all LP iterations and 0.273 (0.215 to 0.332) of counted work on seeds 2-3, against a line of 0.10. Work that a better order of the queue could have put off is 0.012 and 0.028 of LP iterations on seeds 0-1 and 2-3, and 0.023 and 0.042 with a second look after the first LP, against a line of 0.08.
- **Decision:** A diagnostic. Read by the lines settled before any one-thread log existed (0.39 to 0.46 for the 0.434): node selection, plunging, restarts and dispatch can't give 3 times on these files as a mean, with everything perfect. A tree that runs beside the root isn't covered and could close the rest on paper. No design for one of the four met its line (CUT-57, CUT-58, PAR-65, PAR-66, TREE-10).
- **Reopen if:** Cut rounds at nodes or the main thread's part get much cheaper; both move the shares.
- **Links:** [findings](https://ampcode.com/artifacts/node-search-findings-41ee0bd3-1d98-4bfa-ac0f-4245fdf8dcdf), [thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4), PAR-09, PAR-47, PAR-52, PAR-54, PAR-57, TREE-51, TREE-55

### PAR-65 · Workers share the strong branching of the few open nodes · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (node selection thread)
- **Cross-examined by:** none recorded
- **Mechanism:** While fewer nodes are open than there are workers, all eight form one team a node. Each member installs the node and tests its slice of the columns; the owner repeats the tests that closed a side, and branches. Unlike PAR-55 no state is copied inside a call. Also called: team tests.
- **Evidence:** Replay of the logs of PAR-64. Rounds with fewer than 8 workers are 0.22 of the critical path, 0.114 of it the first round, most of that strong branching. With the measured cost of a team (PAR-55) the critical path reads 0.942 on seeds 0-1 and 0.948 on seeds 2-3 in CPU time; the first round alone 0.954 and 0.959. PAR-01 and PAR-55 kept about half of a replayed gain on real threads, so 0.97 is expected. A phase clock on 12 large permitted files (t1, 8 threads, seeds 601 and 602, `c61db4b3b` without PAR-56 and PAR-57) gives the first strong branching 0.058 and the rounds with 2 to 7 workers 0.053 of the wall, together 0.110 (0.064 to 0.161). The long files read 0.140 and the line was 0.26, so the kill holds for large models too.
- **Decision:** Killed at its replay, before any build.
- **Reopen if:** The rounds before all workers are busy take about twice their share, or a team's tests can keep today's path.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4), PAR-07, PAR-12, PAR-34, PAR-55

### PAR-66 · A worker that has used its nodes works on until the round is over · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (dispatch audit)
- **Cross-examined by:** the lead wrote the replay and found the audit's own estimate, 0.92, too good
- **Mechanism:** A worker at its 100 nodes reports its finish and takes its next prepared node, or its plunge's open siblings, until the fourth worker ends the round. The round's end doesn't move. Answers PAR-22, whose condition (eight prepared nodes by default) holds. Also called: go on, `mip_search_go_on`.
- **Evidence:** Replay of the logs of PAR-64, critical path: 0.996 on seeds 0-1 and 0.998 on seeds 2-3 if the later cut rounds of the open siblings are still paid, 0.983 and 0.983 if they are saved. In a full round 1.5 to 1.6 workers of 8 have used their nodes and go on.
- **Decision:** Killed at its line, 0.90.
- **Reopen if:** Most workers end a full round at their node limit.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4), PAR-01, PAR-04, PAR-19, PAR-22

### PAR-67 · Whole solves with other settings beside the root · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (portfolio and primal-first thread), for the Space's request of 2026-12-23
- **Cross-examined by:** the coordinator (Opus 5.6) added the line for uneven clocks, the group of long models and the memory log before any run at the judging seeds
- **Mechanism:** While the root runs on one thread, up to four idle threads each solve the whole model with other settings: branching alone, no root cuts with more sub-MIPs, no restarts, the default with another seed. The first proof ends the solve, and a scout without one is stopped when the tree starts. PAR-35 had to pick a winner among its roots; here nobody picks. Also called: scouts, root race, deterministic portfolio, concurrent MIP, `RULE-ends`.
- **Evidence:** Counts on `bc67fbff2`, 8 threads, zero gaps, 68 permitted files, seeds 1101 and 1102, main thread charged 10% while scouts run. **A proof that ends the solve at once: counted critical path 0.832 (0.749 to 0.912), but 1.007 (0.962 to 1.037) on the 17 long files. A race that repeats: 1.035 (0.941 to 1.124).** It repeats only if the main thread reads the scouts by their work clocks and waits until each has come far enough. The clocks tick unevenly: the log of the root's rate over that of its scouts has a spread of 0.46, and 0.23 between the scouts of one model. Fewer scouts wait as long: 1.034, 1.019 and 1.020 with one, two and three.
- **Decision:** Killed at its line of 0.92 for a race that repeats. Its line for uneven clocks was missed too, 0.904 against 0.90. Even without waiting it gives nothing on the 17 long files.
- **Reopen if:** The work clock ticks far more evenly at the root. In the same model the race reads 0.908 when the spread of all five rates falls to 0.35 of today's. With a perfect rate for the root alone it reads 0.945, so pricing the root's work isn't enough. Both take the best share on the same files, which flatters them.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a317-1417-725f-8bfa-41208a07bec9), PAR-02, PAR-08, PAR-09, PAR-35, PAR-57, PAR-68, HEUR-14, HEUR-34, HEUR-44

### PAR-68 · Even prices for the work of the root's cut rounds · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (portfolio and primal-first thread), after PAR-67 had failed on uneven clocks
- **Cross-examined by:** the coordinator (Opus 5.6) asked for a ceiling before any code and accepted the line before the reading; the lanes thread (Opus 5.6) found that 21 of the runs were missing
- **Mechanism:** HEUR-37's lanes search beside the root's cut rounds, held to a share of the work that the main thread counts in each window. That clock ticks unevenly: the log of its rate over the lanes' rate has a spread of 0.59 over 3,106 windows. So the share is kept low, at 0.35, or the main thread would wait for lanes. Fitted prices would allow a higher share with the same waiting. Also called: root clock, prices for the root's work, `HighsWorkClock`, `RULE-clock`.
- **Evidence:** No code. HEUR-37's second build at two root shares, 8 threads, zero gaps, seeds 0 and 1. The counted critical path holds no waits, so a higher share shows there what a clock without waiting would give. **A share of 0.75 instead of 0.35, which is 2.26 times the root work, reads 0.962 (0.922 to 1.009) on 17 long files.** In a model on the logs of HEUR-37's timed run a perfect clock allows 1.9 times the work that today's allows at the same waiting. So this is a ceiling if a second doubling of the work is worth no more than the first. Nine small files read 0.815 (0.711 to 0.923) with 1.71 times the work, and a perfect clock allows 2.0 times there. Waiting itself is small on t1: 0.0024 of the solve on the long files and 0.0127 on the small ones.
- **Decision:** Killed at its ceiling: the line was 0.95 on the long files, set when seed 0 was known (0.982 on 16 of them) and before seed 1 was read. Real prices would keep only part of the 4%, and a timed test could hardly tell that from noise.
- **Reopen if:** Small models matter enough that a gain on them alone is worth the code, or another job for the threads that idle beside the root gains more from the same work than the lanes do. Start from `3491827f0` or later: its rule that keeps lanes closed in short windows reads the same clock.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a317-1417-725f-8bfa-41208a07bec9), [share look](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b), HEUR-37, PAR-53, PAR-57, PAR-67

### PAR-69 · Idle threads take the separator rows on today's exact path · Parked

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (solo-worker wall thread), for the Space's request of 2026-12-23
- **Cross-examined by:** the coordinator (Opus 5.6) asked for teams smaller than eight, stopped a wake-up test that hung before any row was measured, and asked what is left to share beside a cheaper path separator. The coordinator scored the rows again and got the same figures
- **Mechanism:** While one thread separates at the root or in one of its sub-MIPs, idle threads transform rows and build cuts on private copies, and the cuts are added in today's order. This is PAR-55's separator part with today's path kept. Each unit of work draws at most one random number, and whether it draws is known before the number matters, so its place in the stream can be counted. A scout walks the paths of the path separator ahead, on the continuous columns. A unit is done again if an earlier cut moved a bound that it reads, ended a path, or left a tie to break with another number. Also called: separator team, exact rows, path scout, `RULE-rows`, `510-01`.
- **Evidence:** A count on `bc67fbff2`, no build: every unit logged on 19 long files, seeds 614 to 616, to the end of the root, and replayed with wake-up, copies and slowdown measured on eight real cores. **A team of eight needs 0.276 of today's seconds and leaves 0.919 (0.878 to 0.955) of the wall.** Teams of 2, 4 and 6 leave 0.964, 0.934 and 0.924: the second thread takes off 3.6%, the third and fourth 1.5% each, the next two 0.5%, the last two 0.2%. air04 gains most; without it eight threads leave 0.935 (0.906 to 0.961). The main root alone gives 0.944, the path separator alone 0.959, tableau and mod-k alone 0.960. With commits at three times today's cost 0.923 is left, with nothing thrown away 0.915. Path steps must be handed out one by one: with whole start rows, lost random numbers cost about half of the path separator's gain (seed 610, the seed on which the design was chosen). Limits: the replay takes for granted that a build keeps the path, and the shares of the wall are those of `c61db4b3b`.
- **Decision:** Parked, no build. Both lines, 0.35 and 0.93, were set before the count and are met. But a test that skips path rows without a cut (T-01a2a480-4221, `2daea6905`) is on trial and would take about a third of the gain. If all such calls cost nothing, sharing still saves 5.6% (2.6% to 9.6%) of the wall then left, not registered. If real threads keep half of that, as in PAR-01, 0.972 is left. That is too little for a path scout, private copies and ordered commits. HEUR-37's lanes also use these threads at the root, and a team of four leaves 0.934, which misses 0.93.
- **Reopen if:** The test that skips path rows without a cut is killed, and a count beside HEUR-37's lanes, with only the threads they leave, reads at most 0.93.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a316-f7e2-771a-887a-a206c29e0776), PAR-37, PAR-38, PAR-55 (this is the form that its "Reopen if" asks for, for the separator rows), CUT-36, HEUR-37

### PAR-70 · Open the tree on idle threads while the root still cuts · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (solo-worker wall thread), for the Space's request of 2026-12-23
- **Cross-examined by:** the coordinator (Opus 5.6) asked for real workers, seconds measured on the server and a charge on dropped openings before the count, read the repair of the probe, and scored the raw rows again with a scorer of its own: the same figures. It read the report of the second form, didn't recount it, and kept the status
- **Mechanism:** At the first LP of the root pass that leads to the tree, a second search opens the tree on seven idle threads, without the root's cuts, without sub-MIPs and without restarts. When the root ends, the main search takes over its open nodes, pseudocosts, conflicts and incumbent, and starts with eight workers. An opening whose first round ends after the root is dropped. PAR-02 and PAR-26 name this as their condition: a warm-up state that is built while all workers are busy. Also called: opening, overlapped ramp-up, `RULE-opening`, `HighsOpenProbe`, `510-02`; the second form: opening from the first root LP, `opening.py`.
- **Evidence:** A count on `bc67fbff2`, no build. The opening is a solve of its own with seven real workers. It stops when its counted work fills the seconds that the rest of the root takes, and an ordinary run loads its state where its own tree starts. 17 long files, seeds 621 to 623, 8 threads. **The critical path reads 0.911 (0.786 to 1.044) and LP iterations 0.914 (0.782 to 1.049).** 22 of 51 openings were dropped, because their first round ended after the root: all three of mine-166-5, air04, n7-3, rmatr100-p5, mine-90-10 and aflow40b, two of neos-3703351-marne, and one each of mc7 and uccase8. The root's slowdown beside seven busy threads costs about 0.04 of the ratio: without it the reading is 0.874 (0.761 to 0.994). Pseudocosts alone read 0.964 (0.857 to 1.068). Files lie between 0.448 (mod011, where two openings end the solve) and 1.635 (neos-1430701). By a split made after the reading, the 29 openings that came in time read 0.820 and the 22 others 1.047. The last root pass after its first LP, all that an opening can overlap, is 0.089 of the critical path on average. *Second form, a replay without a build:* the opening starts after the first root LP instead of the last root pass, its open nodes are carried over root restarts, and idle threads share its strong-branching trials as in PAR-72. The logs are of 26 files on `master` `a4c26e36e` with the node LP kernel off, seed 7601, 8 threads, and the tree is held fixed. **It leaves 0.861 (0.815 to 0.911) of the critical path on all files, and 0.918 (0.847 to 0.996) on the nine that the count above hadn't used.** With the window of the count above and the same sharing 0.917 (0.883 to 0.952) is left. The replay is kind to the second form: it prices the opening's LPs as if they had the root's cuts and solutions, and doesn't charge a change of path. *Read after both lines were missed, decides nothing:* if an opening that finishes the tree before the root ends could end the solve, 0.803 (0.698 to 0.924) is left, a gain that comes nearly all from air04, and still 0.918 on the nine files. *A third reading, run without knowledge of the second form, with the kernel on:* `a4c26e36e` with the node LP kernel on, 1 thread, root sub-MIPs off. The process forks at the first LP of the last root pass; one half opens the tree there and the other finishes the root. The helpers of PAR-72 are priced on paper. **On 17 fresh permitted files (counted as 14, 51 solves) every opening comes in time without any help, so shared trials have nothing to repair: the line, a gain of at least 0.15 from them, is missed.** On this entry's own 17 files at seed 0 four are late, all of them among its six: air04, mine-166-5, mine-90-10 and rmatr100-p5. Helpers at half of their gain bring only air04 in time, and at the full gain rmatr100-p5 too. None of the fresh files is as large as those six, so the "Reopen if" isn't met. (`RULE-opening-count.md`, worker's figures, [thread](https://ampcode.com/threads/T-01a2aa32-beb4-77e7-b84a-c8ad08d2e9e9).)
- **Decision:** Killed by its rule: the upper end of the critical path had to lie below 1.00. No other start, node count or part of the state is tried on these files. The opening comes too late where one thread works alone for longest: on six files its first round, a single node on the LP without the root's cuts, takes longer than the rest of the root. Where it comes in time, the search takes another path, and that alone scatters the files too widely for three seeds. The second form was meant to answer the "Reopen if" below. It had to leave at most 0.85 on all files and at most 0.90 on the nine others, and missed both, so no count was registered. Its lines were written before the replay, but after the shares of the root and of the first rounds had been read from the same logs.
- **Reopen if:** The first round of a tree gets so short that openings come in time on files like those six. The count then needs files other than these 17.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a316-f7e2-771a-887a-a206c29e0776), [second form](https://ampcode.com/threads/T-01a2aa32-aabc-7002-a9ef-e4f66a91da4c), PAR-02, PAR-08, PAR-09, PAR-12, PAR-26, PAR-67, PAR-72

### PAR-71 · Rolling epochs without a round barrier, with live plunges · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (8-thread coordinator thread), for the Space's request of 2026-12-24
- **Cross-examined by:** the coordinator (Opus 5.6) read the rule and the report and accepted the end; it ran the player again on the 14 logs and got the same tables. The thread's own queue player took back most of its first replay
- **Mechanism:** No round barrier. Each worker keeps its plunge and its clock. What a worker learns in epoch k of the counted clock reaches the others at their first node start in epoch k + 2 or later, and open nodes pass by a rule that all compute alike. Unlike PAR-28 a worker's clock is visible inside a step, and unlike PAR-51 plunges survive. Also called: rolling epochs, live plunges, `RULE-rolling`, `rolling.py`, `playq.py`, `590-10`.
- **Evidence:** Replays on the 2x head `8295a31e6`, no build, search tree held fixed, 8 threads, zero gaps, over the counted critical path. **Seven large files, seeds 5901 and 5902, one registered reading: 0.975 (0.919 to 1.036) is left.** 16 long files, seeds 5902 and 5903: 0.853 (0.812 to 0.896) by the first rule, but that replay let no worker run out of nodes. With the queue played it is 0.925 (0.890 to 0.963) for the best of four queue rules. The player reads 1.058 and 1.095 on today's own rule, so it is too slow by that much; over today as played the large files read 0.891 (0.831 to 0.956). A scheduler that never waits leaves 0.851 (0.801 to 0.905) on the long files and 0.883 (0.819 to 0.952) on the large ones.
- **Decision:** Killed before any build. The line was at most 0.88 with the upper end below 0.94 on the large files, written before any of their logs existed. A free node can be used only once the news of it is old enough, so workers wait for nodes instead of for each other. No other queue rule, epoch length or set of files is tried.
- **Reopen if:** On other files a scheduler that never waits, with the node queue played, leaves at most 0.80 of the path.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d80b-7147-ac03-73c78a720d29), PAR-01, PAR-17, PAR-28, PAR-49, PAR-51, PAR-55, PAR-57

### PAR-72 · Idle cores solve the next strong-branching trials from one fixed start · Active

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (structural LP-engine thread, Brief B), as the repaired strong-branching half of PAR-55
- **Cross-examined by:** the coordinator (Opus 5.6) read the brief and the diff, set the lines, counted line L from the raw files with a script of its own and read line B3; T-01a2a528-d80b ran its own replay of the same idea
- **Mechanism:** While a worker does strong branching, threads without a node solve the trials that its loop will ask for next, and the worker takes the results in today's order. A trial today starts from the orders of lists that the trial before it left behind, so a copy can't know them. Every trial now starts from the kernel's snapshot alone, bit for bit, whoever solves it. That moves the path once. Second children come later as a step of their own. First children can't be hidden in this way: a worker needs 0.1 to 0.6 ms between two LPs of a dive on most files, so an idle core that knew the branching at once could save 0.6% of the wall (c2, 8 threads on six cores). PAR-33 copied a whole HiGHS LP for each second child; one copy here serves a call of 1.5 to 15 trials. Also called: trials ahead, Brief B, `lp/fixed-trials`, `84fc811fa`, `lp/trials-ahead`, `mip_search_trials_ahead`.
- **Evidence:** Replay of 57 solves (19 long files, seeds 0 to 2, `5c549f9d2`, c2 with 8 threads on six cores) with the copy prices of PAR-55 and the heuristic lanes as they run: 0.951 (0.931 to 0.972) of the wall with trials ahead, 0.935 with second children too. Real threads have kept about half of such replays. 21,096 trials solved again from the fixed start take 1.0003 (0.998 to 1.002) times the pivots (15 files, 1 thread, seed 0). The fixed start costs 0.5% of a one-thread run on average over 11 files, or 0.18% with a list that undoes the trial's moves, with the same bits (`e1a8bd778`). Step B1, a count with a rule written before it: 18 long files, seeds 8101 to 8112, 8 threads, two arms of 216 solves. **LP iterations read 0.990 (0.964 to 1.016), and no file is flagged.** The line was at most 1.03 with the upper end at most 1.10. At the registered price of helpers the trials leave 0.927 (0.895 to 0.960) of the counted critical path, and 0.949 (0.922 to 0.976) of it in processor seconds of c2, where each solve had one processor and shared its core with another solve. Step B2, the helpers, `4db479c09` on `c299d50cc` with the fixed starts: at seed 0 status, bounds, nodes, LP iterations and solution are the same with helpers and without, on the 18 files at 8 threads and on 12 of them at 4 and at 2, also with helpers that fail, throw or come late. 6,835 trials that the worker solved again itself end with the same bits. When others solve a worker's trials, its round ends sooner than the counted work says and waits for its heuristic lanes, so the lanes are now offered less time where a thread is free. That moves the path, and line L counted what it costs: the 18 files at the fresh seeds 8201 to 8206, 8 threads, 216 solves, all Optimal and none with a discarded LP iteration. **LP iterations read 1.014 (0.987 to 1.042), and no file is flagged.** The highest is ran12x21 at 1.24 (0.99 to 1.56). 81 of the 108 pairs take the same path. That compares every count of the solving report, the bounds and the solution file. By nodes and LP iterations alone it is 83: mod011 at seeds 8203 and 8204 ends at another point of the same value. Line B3 read the time on t1 (Ryzen 7 7700), 8 threads on eight cores, seeds 8201 to 8203. **With helpers the search takes 0.944 (0.919 to 0.967) of the seconds, on the same path in all 54 pairs.** qiu reads 0.826, rmatr100-p5 0.837 and n7-3 0.879. The worst file is neos-1430701 at 1.004. The 54 solves without helpers take the same path on t1 as on c2. A review of the diff found that a worker alone in the tree writes cliques to the table that helpers read. In 4 of 20 solves a helper was reading at that moment, and no path or crash showed it. The worker now shuts them out first. The same commits on `master` `34f328930` with the node LP kernel on (`2776124bc`) keep the path with and without helpers in 294 solves at seed 0, and neither AddressSanitizer nor ThreadSanitizer reports anything. Its gate `wide` left 10 of 34,460 runs without an answer, against 5 of 35,350 on plain `master`. All 15 are one generated model, which was drawn five times in a row. At 160 fresh seeds on each of two of its texts the commits take 1.040 (0.968 to 1.117) times the LP iterations, which shows no difference. Of 35,801 texts that both builds solve, 11 take another number of nodes. Helpers cost memory: the peak of uccase8 goes from 2.42 to 3.41 GB at 8 threads. Without `mip_node_lp_kernel`, which is off by default on `master` since `34f328930`, no helper starts and the commits change nothing.
- **Decision:** B1 and both lines of `RULE-trials-ahead.md` (sha256 `2abb0aa6…`, written before any run at its seeds) are met. LP iterations had to be at most 1.03 with the upper end at most 1.10, with and without discarded ones, and no file flagged twice. Seconds with helpers over seconds without had to be at most 0.985 with the upper end below 1, and no file above 1.02 at every seed. The rule had expected 0.96. It waits for the node LP kernel, which the helpers solve with, to be repaired and on again. Then the commits go onto that `master`, pass their path checks, sanitizers and gates again, and join a batch, which `speedup t8` times. On `a4c26e36e` they are `3a90dab12`, not pushed; only unit cases and five files have been run there. Helpers for HiGHS's own simplex would need a fixed start for its trials, because its random stream runs on from one LP to the next, a copy of the LP and its factor for each thread, and a way to put a result into the search's LP. That isn't planned: it is of no use once the kernel is back.
- **Reopen if:** Not applicable while active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), [briefs](https://ampcode.com/artifacts/lp-engine-briefs-19847ad1-60cf-4daa-add0-c9fbb343da0c), PAR-07, PAR-33, PAR-55, PAR-65, PAR-74

### PAR-73 · Idle cores race each node LP with other pivot rules · Parked

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (structural LP-engine thread)
- **Cross-examined by:** none recorded
- **Mechanism:** The same LP from the same start takes very different numbers of pivots under rules that are equally good on average. While fewer than eight workers have a node, idle threads solve each LP of a worker with another scaling rule each, and the search goes on from the one that needs the least counted work. It would also shorten LPs that nobody can solve ahead: children, cut rounds and nodes from the queue. PAR-35 and PAR-67 raced whole solves, LP-52 different solvers. Also called: LP race.
- **Evidence:** Replay on `5c549f9d2`, 1 thread, seed 0, LPs of 17 long files solved from the same basis under 12 scaling rules. The best of four rules takes 0.820 of today's pivots, of eight 0.795, with the rules for a file picked on other files. Three threads are idle for 32% to 100% of a file's LP time on the critical path (57 solves, c2 with 8 threads on six cores). That makes 4.0% of the 8-thread wall for four rules, and 2.2% without the trials and second children that PAR-72 solves ahead. Nothing is charged for copying the state to the helpers and the winner's state back, or for the wait until no other rule can win. PAR-67 failed on that wait, because the work clock ticked unevenly.
- **Decision:** Parked behind PAR-72, which wants the same idle threads and saves more with them.
- **Reopen if:** PAR-72 lands with its helpers, and the kernel's counted work follows its time within about 10% for each LP.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), LP-52, LP-77, LP-83, PAR-35, PAR-67, PAR-72

### PAR-74 · Run a tree's first sub-MIP beside the tree and hand its solution over later · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (solo-worker wall thread)
- **Cross-examined by:** the structural LP-engine thread (Opus 5.6) ran the count and worked the counted path out twice more from the raw logs; the coordinator (Opus 5.6) ran the readers again and read the LP iterations with a script of its own: the same figures
- **Mechanism:** In a tree's first round one worker runs a RENS or RINS sub-MIP, and all others wait for it at the round's end. Treat this sub-MIP as if it had a thread of its own. The tree goes on without its solution and takes it once the tree has done as much counted work, or has nodes for all eight workers. HEUR-14 adds sub-MIPs on idle cores; this moves one that runs anyway. Also called: held-back sub-MIP, late sub-MIP, `mip_search_submip_beside`, `late-submip-510`, `b3363bd08`, `510-03`.
- **Evidence:** A replay on today's path had left 0.945 (0.912 to 0.971) of the counted critical path, 18 long files, seeds 851 to 853. A count with a rule written before it, on 18 long files, seeds 8101 to 8112, 8 threads, 864 solves of four arms: **with the fixed starts of PAR-72 it reads 0.918 (0.852 to 0.988) of the counted path and 1.105 (0.930 to 1.313) of the LP iterations.** Alone it reads 0.977 (0.920 to 1.036) and 1.111 (0.938 to 1.317). uccase8 takes 4.3 times the LP iterations with it (3.00 to 6.13 alone, 3.18 to 5.81 in the pair). Its sub-MIP takes only 8 to 11 counted seconds, and at all twelve seeds the tree takes the solution right after the first round. But that round is searched at a gap of 4% to 9%, which the solution closes to 0.03% to 0.05%. After the fact, the pair reads 0.898 and 1.020 without uccase8.
- **Decision:** Killed by its rule. The pair had to read at most 0.90 of the counted path and at most 1.03 of the LP iterations, and missed both. uccase8 was flagged, but its ten fresh seeds weren't run, because both lines are missed whatever they show. No other way to hold the solution back is tried on these seeds.
- **Reopen if:** Something known before the first round says which sub-MIPs the tree can't do without, and a rule built on it holds on files other than these 18.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a316-f7e2-771a-887a-a206c29e0776), [count](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490), HEUR-14, HEUR-37, PAR-70, PAR-72

### PAR-75 · Run a tree's later sub-MIPs one at a time on a thread of their own · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (8-thread coordinator thread), for the Space's request of 2026-12-24
- **Cross-examined by:** the coordinator (Opus 5.6) read the diff and the rule before the count, and added the stop for futility that ended it
- **Mechanism:** Eight workers read the budget for heuristics in the same round, with the counts of the last sync. So nobody calls RENS or RINS for many rounds, then seven or eight workers do at once, and the round waits for the longest. With the change the budget is read at the sync, and one worker may call. The call leaves its round and counts as if it had a thread of its own, while seven workers go on. The tree takes the result at the first sync after it has done twice the call's counted work, because a counted second in such a call takes about 1.6 times as long as one of the tree's. A tree's first sub-MIP stays in its round, unlike in PAR-74. HEUR-11 also let one worker call, but its round still waited. Also called: sub-MIP slot, the slot, `mip_search_submip_slot`, `aa0e4262b`, `RULE-slot.md`, `590-70`, `590-71`.
- **Evidence:** A replay with the tree held fixed had left 0.930 (0.841 to 1.029) of the counted critical path on seven large files, seeds 5903 to 5906, against a line of 0.95 for a proposal. The count: 25 files, 8 threads, zero gaps, base `c299d50cc` with the shared trials of PAR-72 read into both arms, one build with one switch between them. Its rule had one stop for futility, after seeds 59101 and 59102 on all files: LP iterations with discarded work above 1.04, or the counted path above 1.00. **The path crossed its limit, and the count stopped.** *Read after the stop, describes, decides nothing:* at these two seeds the path reads 1.017 (0.980 to 1.056), 1.7% above the limit, and LP iterations read 0.984 (0.930 to 1.042). *Read after the stop, describes, decides nothing:* on the 24 files that have all of seeds 59101 to 59105 the path reads 1.010 (0.988 to 1.032) and LP iterations 0.979 (0.949 to 1.010). neos-2669500-cust is left out there, and its two seeds read 0.888 and 1.123. *Read after the stop, describes, decides nothing:* by file, path and LP iterations: uccase8 1.000 and 1.000, because it makes no later call; the three that fell most in LP iterations are qiu 0.926 and 0.858, neos-4724674-aorere 1.033 and 0.865, mkc1 0.930 and 0.869; the three that rose most are aflow40b 1.141 and 1.143, sp98ic 1.124 and 1.100, g200x740 1.081 and 1.058. None of the 672 calls on the slot proved its sub-MIP infeasible.
- **Decision:** Killed by its stop for futility, which the rule counts as a miss (`RULE-slot.md`, sha256 `1706698d…`, with `AMENDMENT-slot-1.md`, `f2f6a7fc…`). None of its four lines was read. *Read after the stop, describes, decides nothing:* fewer LP iterations didn't shorten the path, because a call keeps a thread from the rounds until its result is taken. On the six files named above the calls had lengthened today's rounds by 2% to 8% of the path, and the missing thread costs 2% to 7%, more than the calls had on the three files that rose. The replay had charged the thread only for as long as a call computes. In the count it is away for 1.4 to 2.7 times the call's counted work.
- **Reopen if:** A later sub-MIP can run on a thread that has no node anyway, so that no round loses a worker for it.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d80b-7147-ac03-73c78a720d29), HEUR-11, HEUR-37, PAR-40, PAR-72, PAR-74, PRE-45

### PAR-76 · Search on beside a sub-MIP as if it finds nothing, and throw that work away if it does · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (thread on ideas outside the node LP kernel), for the Space's request of 2026-12-24
- **Cross-examined by:** the coordinator (Opus 5.6) read the brief and set the status
- **Mechanism:** While a sub-MIP runs, the threads beside it go on with the root or the tree as if it will find nothing. If it does find nothing, that work is kept and the path is today's; otherwise it is thrown away. Unlike PAR-74 and PAR-75 it never changes the path. Also called: speculation beside sub-MIPs, exact-path betting.
- **Evidence:** No code, no replay; figures of two other threads. With T-01a2a316's measurements, main-level sub-MIPs take about 0.03 of the wall at the root and 0.087 in a tree's first round, those that find something included. At the root 16 of 22 passes improve the incumbent, and in the first round 15 of 34 calls do. In later rounds seven or eight workers often start a sub-MIP at once, so no thread is free beside them.
- **Decision:** Killed on paper. Only calls that find nothing can save time, and they are a part of the 0.087 in the first round and of the 0.03 at the root.
- **Reopen if:** Sub-MIPs that find nothing hold at least 0.10 of the counted critical path while threads are free beside them.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), [sub-MIP shares](https://ampcode.com/threads/T-01a2a316-f7e2-771a-887a-a206c29e0776), [later rounds](https://ampcode.com/threads/T-01a2a528-d80b-7147-ac03-73c78a720d29), PAR-08, PAR-09, PAR-74, PAR-75, STR-04

### PAR-77 · Idle threads take separator rows inside sub-MIPs and small rounds too · Parked

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (idle-thread work-sharing thread), for the Space's request of 2026-12-24
- **Cross-examined by:** the coordinator (Opus 5.6) read the first report, killed it and accepted the "Reopen if", which the second reading met. It counted step 0 and the deciding run again from the rows, with the thread's reader. Nobody has recounted the tables of the first report
- **Mechanism:** PAR-69 lets idle threads take the path, tableau and mod-k rows of the root and of its sub-MIPs, on today's path. This does the same wherever a thread works while others have no node: also in the first round of a tree, in the sub-MIP that runs there, and in rounds of 2 to 7 workers. At first idle threads were to solve strong-branching trials ahead inside sub-MIPs too, which PAR-72 leaves out. There are none to solve: HiGHS sets `mip_pscost_minreliable = 0` for every sub-MIP. Also called: rows for the solo thread, `service.py`.
- **Evidence:** **Cut down to the rows of tableau and mod-k, it still misses its gate.** `a3f4b26c7` on `cf58e9429` (trial head n43), 1,022 added lines in place of about 1,900, the path separator as it was. 16 files, seed 7601 (development), 8 threads on eight cores of b5 with nothing else on it, six arms, each twice, least of two, HiGHS's own time, 192 solves, every one on the base's path. A separator gets a team if its calls take at least 0.2, 0.5 or 1 ms on average:

  | Least length | Processor time, pooled | neos-3703351-marne | 15 files without air04 | All 16 |
  | --- | --- | --- | --- | --- |
  | Limit | 1.05 | 1.00 | 0.96 | none |
  | 0.2 ms, chosen by the rule | 1.040 | 1.012 | 0.966 (0.940 to 0.992) | 0.940 (0.884 to 1.000) |
  | 0.5 ms | 1.033 | 1.004 | 0.970 (0.946 to 0.994) | 0.944 (0.888 to 1.004) |
  | 1 ms | 1.029 | 1.002 | 0.975 (0.953 to 0.997) | 0.949 (0.892 to 1.008) |

  air04 (0.633) and mine-166-5 (0.861) gain most at 0.2 ms, and six of the 16 files stay within 1% of the base. Helpers used to spin for 5 ms after each call; a worker that only helped now keeps its earlier idle time, which takes the pooled processor time from 1.078 to 1.040 at 0.2 ms. At 1 thread the same change on `3f6a80029` (`47a95023c`) keeps the path on 69 files, instructions 1.00001 pooled and 1.0017 at most. On `a3f4b26c7` no unit test fails that passes without it. Not run on the reduced build: the 69 files at 8 threads, helpers that leave at random, the gates and `speedup`.
  **Marne's loss in the full build was the path separator's own work on the main thread.** Three profiles on c2: 26.19 s became 28.84, of which its calls took 2.32. A cut ends its path there, so the random numbers drawn ahead are wrong, and 80% of the windows of rows break off.
  **The full build before it kept the path and missed all three lines of its deciding run.** Base `277735a19`, kernel on, against head `e0ca30615`; 16 files, seed 7601, 8 threads on eight cores of b3 with nothing else on the machine, each solve twice, with and without a counter:

  | Line | Limit | Read |
  | --- | --- | --- |
  | Seconds of the three separators, 16 files pooled | at most 0.60 | 0.704, without air04 0.860 |
  | Wall, 15 files without air04, least of two | at most 0.925 | 0.955 (0.922 to 0.989) |
  | No file's wall above | 1.05 | neos-3703351-marne 1.065 |
  | Same path | every solve | 128 of 128 |

  With air04 the wall reads 0.929 (0.869 to 0.994). air04 gains most, 0.617, and its separators keep 0.297 of their seconds. On marne they take 1.258 times as long, and it is slower in both repeats. Separators gain nothing on mod011 (1.018; wall 1.042) and mc7 (1.020; wall 1.009). In one repeat each, the candidate took 0.6 s longer on mod011 and 0.5 s on qiu, unexplained; the least of two leaves them out. **Step 0**, the replay on that base, had left 0.893 (0.840 to 0.950), without air04 0.915 (0.881 to 0.950), so real threads keep about half of the replayed saving there. **Step 1**, first read on the older head `8c327e9c6` over 26 files: wall 0.966 (0.926 to 1.007) against 0.97, without air04 0.983 (0.961 to 1.005). In that head a lane that helped stayed for the whole separation round, and the search round waited for it. The repair brought three bugs, all fixed in `e0ca30615`: trials left over when every helper had gone were mixed with serial rows (another path), helpers were invited between rounds (a crash), and copies weren't checked after rows done without the team (found by reading). The repeated path check on the orb found the first two: `chk8.sh`, 9 files, 8 threads, 60 nodes, 81 solves, helpers leaving at random in 54. It shows no difference and no crash on that head. ThreadSanitizer, with 8 threads, 10 nodes and helpers leaving at random in half of the solves, reported nothing on that head on three files: ran13x13, neos-1430701 and mkc1. Not run: the units, the gates and `speedup` on that head, and what the helpers cost in processor time. The code: windows of rows are worked out on private copies, and one thread commits them in today's order. *The replays before the build.* Logs of `master` `a4c26e36e` with the node LP kernel off, 16 long files, seed 7601, 8 threads, critical path in CPU seconds, tree held fixed, a team at the cost that PAR-69 measured. **With only the threads that HEUR-37's lanes leave, and with CUT-65 in the base, sharing the rows leaves 0.954 (0.921 to 0.988) of the critical path.** Without the lanes and CUT-65 it leaves 0.933 (0.895 to 0.972). Trials ahead (PAR-72) and rows together leave 0.899 (0.852 to 0.948) and 0.867 (0.819 to 0.919). The sub-MIPs of all 16 files solved no strong-branching LP. Limits: one seed; a shared server, and for ten files the seconds of an orb with one processor, on the same path. The replay takes for granted that a build keeps the path. On this `master` some rounds wait for the lanes, rmatr100-p5 for 0.30 of its wall, so the share of the threads that they leave is in doubt. **With the kernel on it leaves 0.917 (0.874 to 0.962), on the same files and seed.** That is the one reading its "Reopen if" allowed, by a rule and scripts fixed before the logs existed. The kernel makes LPs cheaper, so rows hold more of what is left: 0.173 of the critical path is rows that a thread works on alone or in a small round, against 0.107 with the kernel off. Trials and rows together leave 0.874 (0.825 to 0.925). Three limits, all read after the verdict. air04 (0.708) carries the mean: without it 0.933 (0.903 to 0.965) is left, the median file reads 0.947 and 6 of the 16 are at 0.93 or below. The replay charges no fixed cost for a separation round; half a millisecond each would leave 0.924, one millisecond 0.931. If real threads keep half of the saving, as in PAR-01, 0.960 is left. PAR-72 read 0.944 on eight real cores, where its replays had said 0.93 to 0.95.
- **Decision:** Parked. The reduced build misses both parts of a gate that its thread fixed before the run (`QUIET.md`, sha256 `298cb30d…`), and no other least length would have passed. The interval of the 15 files reaches across 0.96 and one seed was read, so this disproves nothing. A line for fresh seeds was drafted and never registered or run; seeds 7801 to 7803 are unread. *The full build:* the deciding run was set by the coordinator for the repaired head, to be read once: `RULE-par77-head2.md` (sha256 `881e5ea0c87a7cf703d54bc8e195b8f0522764baa4b7e92a354cbd73d78b2add`). Any missed line meant Parked, with no more repairs before the freeze. So line 2 of the build's own rule, seeds 7603 and 7604, was never run (`RULE-par77-build.md`, sha256 `9568414a8ac3c0104b48f9cfbd52ab9c733ff7ed98ee717e00b09b9289be3589`). How it got there: killed at its ceiling with the kernel off, at 0.954 against 0.93, a line the thread wrote down after it had seen rows alone on nine of the 16 files; Parked when the kernel-on replay met its "Reopen if"; reopened on 2026-12-25 by the coordinator for the milestone build. The gain of 4.5% without air04 was read on one seed and is no claim.
- **Reopen if:** The path separator gets random numbers of its own for each start row, so that windows no longer break off and one team serves all three separators; then time the team and the path rows as one change on fresh seeds. Or a rule picks calls by the length they will have: 680 of the 3,772 calls shorter than 0.2 ms got a team, because the rule goes by the average of earlier calls, and on marne such calls grew from 0.037 to 0.089 s.
- **Links:** [reduced build](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), [full build](https://ampcode.com/threads/T-01a2aa32-aabc-7002-a9ef-e4f66a91da4c), reports `b3:~/reports/T-01a2aa32-aabc-20261224T2352Z.md` and `T-01a2aa32-aabc-20261225T0320Z.md`, rows `b3:~/T-01a2aa32-aabc/out77head2/rows.jsonl` (sha256 `07ab604dbd308e9706d2448bb7496ad23f74eb89f77b99380e66c68d47b24c2e`), code `b3:~/T-01a2aa32-aabc/rows77try/rows-try.bundle` (sha256 `ba128462733c72f24c3ff433dbeaf6d871fe67d4acedfe38b9b3621ceba1bba8`, needs `277735a19`; `rows/build` is `e0ca30615`, `rows/buildlog` has the counter), PAR-38, PAR-55, PAR-69, PAR-72, PAR-76, CUT-65, HEUR-37

### PAR-78 · Stop proving and race eight searches when only a solution is missing · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (new adaptive mechanisms thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the proposal and set the conditions for the count on fresh files, which was never reached. It counted the rows again after the look: 0.72 at the kindest, averaged a little differently, and 1.23 or more for all 32 charged combinations
- **Mechanism:** If the first root cut loop ends without a solution and the LP bound hasn't moved since the first LP, the root stops. Eight one-thread searches with other seeds and settings run in equal windows of counted work, and the first proof ends the solve. If the race fails, the root goes on. PAR-35 had to pick a winner and PAR-67 waited for the root; this needs neither. Also called: search race, search or prove, `RULE-race`, `990-2`.
- **Evidence:** *The signal*, finished runs of 135 files with the node LP kernel off, seeds 0 to 2: 8 files show it, each at all three seeds, and a solution for free at that moment would leave 0.146 (0.102 to 0.206) of their critical path and 0.892 (0.816 to 0.959) over all files. *The look*, `59bccc046` with a probe, kernel on, those 8 seen files, 60 s: 288 one-thread solves (six kinds of search, seeds 9101 to 9106) and the base at 8 threads, seeds 9001 and 9002. All 16 base runs show the signal. **At its kindest the race leaves 0.729 of the counted critical path:** racers share the start, nobody waits, a failed race is free, and each file takes the best of its 36 racers in hindsight. **With each racer's own start, failed races and waiting charged, all 32 combinations of racers and work limit are slower than the base, at 1.22 or more.** Four files gain at the kindest: acc-tight4 0.35, nh97_tension 0.49, acc-tight5 0.54 and neos-3703351-marne 0.87. On neos-3761878-oglio and nh97_potential the 8-thread base ends before the best racer. On fhnw-binpack4-77 and neos-5125849-lopori no racer finds a solution.
- **Decision:** Killed on the look, before a rule was registered or a fresh file solved. The thread's stop was 0.60 on these files, written into its saved instructions before any racer was read. The registered line would have asked for 0.50 on fresh files. A solution is worth much in this state, but HiGHS's own searches with other settings seldom find one sooner than the solve does. That says nothing about another kind of search.
- **Reopen if:** A search of another kind finds a solution at the bound on at least two of the four files without a gain, within the work that the root has cost by then.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), [proposal](https://ampcode.com/artifacts/search-race-proposal-141cd1ee-04ab-4787-b4c5-15d0430e83e0), PAR-35, PAR-67, HEUR-44, HEUR-50, HEUR-57, STR-11, TREE-75

### PAR-79 · Real prices for the main thread's work at the root, so that large models don't wait for lanes · Killed

- **Theme:** Parallel search
- **Proposed by:** Opus 5.6 (thread on ideas outside the node LP kernel), after HEUR-59 had failed at its count
- **Cross-examined by:** the coordinator (Opus 5.6) asked for the ceiling before any build, and allowed the count of the prices alone
- **Mechanism:** At the root a lane of HEUR-37 is due 0.35 of the main thread's counted time. On some large models that time is many times the real one, so the lanes get far more work than fits beside the root and the search waits for them. HiGHS's simplex is charged for every row in every iteration, and probing for implied bounds for every entry of a column whose bound changes. Real prices would make the lanes' due as long as intended. The difference would go to `HighsWorkClock::share()`, so no other budget would change. PAR-68 wanted even prices for the opposite reason, to give lanes a larger share of small rounds, and HEUR-59 wanted new prices of the lanes' own steps. Also called: root prices, `count/price`, `MT_PRICE_LOG`, `PRICE.md`.
- **Evidence:** *Ceiling, `1bf797e86`, 8 threads, 300 s, seed 0:* 0.964 of the time over 45 long models if lanes never held the wall, 0.981 without neos-565672, and 0.991 if only the 10 files that finish can get faster. *The waits:* in the first cut round the counted time of the main thread is 21 times the real one on neos-565672, 4 times on opm2-z12-s8 and 6 times on fhnw-schedule-pairb400. **The explanation registered for them held for neither of its two files:** opm2-z12-s8 is charged no worse than the controls, and on neos-565672 at least four of six lanes stopped before their due, after 100 boxes without a better point. *Count of the prices:* **with one price for each kind of work, fitted on the 19 long files, one of the three files lies within a factor of 2 of real, and 7 of 11 others.** The first needed all three, the second 80%. The long files can't price probing: only one of them spends 0.1 s in it. Its price is 0.08 to 0.17 of today's on opm2-z12-s8, neos-5149806-wieprz and fhnw-schedule-pairb400, but 1.01 on neos-4972437-bojana. HiGHS's simplex costs 0.3 to 1.1 ns for a unit of its own work count, on the root LPs of six long files and in the rounds of two others, where its price by rows is off by 25 to 48 times. *Seen on the way, not tested:* the main thread takes 5.7 s for the first round of neos-565672 without lanes and 14.0 s with six beside it, and 11.0 and 26.4 s on opm2-z12-s8, for the same counted work. The two runs had different builds, and other jobs on the server.
- **Decision:** Killed at its count, in this form: four prices from the 19 long files. No price was changed, and nothing was built for the freeze of December 2026.
- **Reopen if:** The prices are fitted on files where probing and HiGHS's simplex carry the root, and read on files that no fit and no reading has used. Ask first whether lanes slow the main thread as much as the two runs suggest: one build with lanes on and off would show it, and then fewer lanes on large models may be worth more than right prices.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), HEUR-37, HEUR-59, PAR-68
