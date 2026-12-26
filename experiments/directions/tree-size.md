# Tree size

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### TREE-01 · Fresh oracle round on shrinking the tree · Killed

- **Theme:** Tree size
- **Proposed by:** the HiGHS Research Space, for Mark
- **Cross-examined by:** each oracle attacked the other two reports in round two; the coordinator (Opus 5.6) rescored Opus's round two from the raw runs
- **Mechanism:** Three models look independently for broad ways to shrink trees on the 19 allowed long files: bound closure, cut strength, branching and reliability scoring, and conflict-driven search. This entry is a search for ideas, not one mechanism. Each idea that survives should get its own entry.
- **Evidence:** Astra 6.3 and Fable 5.2 finished round one and found no broad lever. Their ideas are TREE-46, LP-04, LP-59 to LP-61, PRE-22 and PRE-25. The earlier Fable 5.2 tree gap hunt reported that no new 10% tree-shrinking change showed up at 8 threads, and the earlier Opus 5.6 round found no way to skip or shorten node LPs that reaches 1.15x (a speedup, higher is better).
- **Decision:** Closed: three models, two rounds each, and no idea or combination worth 1.15x. Astra's last screen, TREE-47, missed its line. Fable's two, TREE-48 and TREE-49, died on theirs. Opus 5.6 finished round one with no broad change either ([report](https://ampcode.com/artifacts/tree-size-oracle-findings-44b5520e-52e8-4241-b35c-695887ecf80b)): it adds TREE-51 and CUT-35, and a milder root setting to CUT-01. Its runs are timings and counts, not verified answers: the tables store the printed dual bound, and whether its check against the optimum could have failed is unresolved. Its round two attacked the other reports. It puts better branching information (TREE-46, 47, 49 and 50 together) at about 1.13x at most, before paying for it, but that figure comes from ordinary searches with heuristics off, not from proof trees as it was described (MEAS-10), so it does not bound the proof tree; and its one combination that could reach 1.15x failed on unseen seeds (TREE-13).
- **Reopen if:** A new round has the target of 2026-12-22, LP iterations per solve and not nodes. Private evidence says that a mechanism has to save LP work while hunting for the optimum and while proving it alike. One known part is the extra LP work of HiGHS's own parallel search, which PAR-47 has split by cause. Changes here that cut only nodes (TREE-51, CUT-35, a larger strong-branching budget) saved no LP work.
- **Links:** [Astra 6.3](https://ampcode.com/threads/T-01a29ae6-73f6-70b6-9b05-76fe3aa5f3c1), [Fable 5.2](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba), [Opus 5.6](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231), [earlier Fable hunt](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3)

### TREE-02 · Local binary probing at tree nodes with 8 threads · Killed

- **Theme:** Tree size
- **Proposed by:** Neon (gap hunt against COPT and Gurobi)
- **Cross-examined by:** Fable 5.2 measured serial node probing first; Opus 5.6 screens the idea
- **Mechanism:** HiGHS turns probing off while the parallel lock is held. Probing on each worker's own local domain, without the lock, could fix more binaries at nodes. Also called: N2 probe, local probing, node presolve probing unlock.
- **Evidence:** The brief says 56% of 8-thread probing calls are gated off, skipping 84k binaries. Fable's count says probing is worth little even where it runs: serial LP iterations (count) are 0.996 without node probing. The screen, 19 long files, 8 threads, LP iterations with probing's CPU charged: 1.023 on seed 0 and 1.025 on seed 1, together 1.024, and 1.036 without ran13x13. Without the charge: 1.016, 1.019 and 1.018.
- **Decision:** Killed by its early-drop rule, written before the seeds: seed 2 would have needed 0.844, below 0.85, to reach 0.96. The margin is thin, since without the CPU charge it would have needed 0.854, but both seeds are above 1.00 either way. Fable had already closed the related form, probing deferred to the sync, for lack of a lever.
- **Reopen if:** A model class where serial node probing clearly pays.
- **Links:** [screen](https://ampcode.com/threads/T-01a29a58-0e6e-727e-b997-06f445998c6d), [brief](https://ampcode.com/threads/T-01a29873-ff21-767f-9ece-dd1dccd3ddba), [Fable's count](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3)

### TREE-03 · Keep bounds implied by both strong-branching children · Parked

- **Theme:** Tree size
- **Proposed by:** Neon for the current form; an earlier trial ran in an Astra 6.3 thread
- **Cross-examined by:** Opus 5.6 (count screen); the coordinator recomputed the count
- **Mechanism:** When strong branching solves both children of a candidate, any bound that holds in both also holds at the parent. Keep it. Also called: N2 harvest, strong-branching bound harvest, common strong-branch deductions.
- **Evidence:** Seed 0, 19 long files, 60 s each, 8 threads: 268 common bounds from 1,987 candidates with both children solved (13.5%), on 11 files, 206 of them on n7-3 and aflow40b. Over 134,975 branching decisions the bounds cut off the LP solution 3 times. The earlier trial, on 29 rewritten long neighbours at 30 s, found common tightenings in 143 of 3,379 opposite-direction pairs.
- **Decision:** Held, not worth full solves at this exposure. It is not rejected, because its written drop line (under 2% of candidates, or fewer than 4 files) was not met.
- **Reopen if:** A change makes strong branching solve both children much more often.
- **Links:** [ledger L10](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L10), [count](https://ampcode.com/threads/T-01a29a58-0e6e-727e-b997-06f445998c6d), [earlier trial](https://ampcode.com/threads/T-01a26c43-b9b1-7064-b92e-d4ec1b4cfcee)

### TREE-04 · Node-selection weights between lower bound and estimate · Landed

- **Theme:** Tree size
- **Proposed by:** Opus 5.5 (Search worker)
- **Cross-examined by:** Sol 6.1 (successor thread) ran the screen
- **Mechanism:** HiGHS ranks open nodes with fixed weights, for example an even split between lower bound and estimate. Other weights may reach the proof with less work. Also called: S2, node-selection constants. The thread text read here does not state the exact weights tried.
- **Evidence:** Wall time 0.95337 (95% interval 0.89040 to 1.02078). The worst model stayed inside the 1.30 guard, but nodes rose overall. The two Search screens each finished 77 runs with agreeing optimal answers. On par57 `8f304c60c` any order of the queue has at most 0.028 of LP iterations to win, 0.042 with a second look after the first LP (PAR-64). That bounds any other weights too.
- **Decision:** Landed on `master` with the 2x stack on 2026-12-24, as [`ea7b01821`](https://github.com/mark-lawrenson/HiGHS/commit/ea7b01821d19c97ebc7bf23b5cb036ae0d353130), without a line of its own. Alone it was a near miss against 0.95. Only the `light` gate finished (155,976 cases, 0 failures); `wide` was interrupted and neither 8-thread stage launched. The gates of the whole stack cover it.
- **Reopen if:** Other weights have a count that beats the ceiling of PAR-64.
- **Links:** [screen](https://ampcode.com/threads/T-01a294cd-83b6-707e-af79-097a69f713a8), [proposal](https://ampcode.com/threads/T-01a2932c-6500-74fd-9bc6-1bb09cff90d6), [stack](https://ampcode.com/threads/T-01a29aa5-cefd-7630-9083-dae4a32af85b), [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4)

### TREE-05 · Size of the per-model settings prize (four arms) · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.5 (Track 3 worker)
- **Cross-examined by:** Fable 5.2 (results analyst) read interim figures; the coordinator (Opus 5.6) rescored all 216 runs from the raw logs with its own script
- **Mechanism:** Run every model with four settings (default, node separation off, sub-MIPs off, both off) and measure how much a correct per-model choice would save. This sizes automatic tuning before anyone builds a selector. Also called: knock5, probe 1 extended.
- **Evidence:** 18 allowed long files, 8 threads, 600 s, seeds 0 to 2, four arms (default, node cuts off, sub-MIPs off, both off). Two seeds choose the arm, the third is read. All 18 files, wall time: best of four 0.808 (0.699 to 0.935); node cuts on or off alone 0.849 (0.759 to 0.950); sub-MIPs on or off alone 1.000 (0.937 to 1.067). LP iterations: best of four 0.909 (0.771 to 1.072), node cuts alone 0.897 (0.763 to 1.055). On the first 10 files the best of four reads 0.775 in time, on the 8 refills 0.852 (0.651 to 1.115). Each arm used everywhere loses. Step 1 of the follow-up, 40 fresh discovery files, one a family, seeds 3 to 5, node cuts on or off, LP iterations: 1.043 (0.917 to 1.187) on 39 files, where at most 0.95 with the interval below 1.00 was asked; off everywhere 1.999 (1.431 to 2.791). Two signals for the files that want node cuts off were fixed in advance and failed on 118 discovery files at 1 thread and 30 s: fixed-charge rows, 0.995 with them and 1.048 without, t -0.87; and CUT-58's "cuts still move the bound", 0.869 (95% bootstrap interval 0.589 to 1.287) with it and 1.048 without, t -0.88. Step 2, the 18 long files on seeds 3 to 5: 0.951 (0.856 to 1.057) in LP iterations, the same line missed; 0.909 (0.814 to 1.015) in instructions. Picking the better setting of each file in hindsight would give 0.924 there and 0.922 on step 1's files. The main ratio is rescored by the coordinator. toll-like, banned since 2026-12-25, is one of the 118 files; without it neither signal moves by more than 0.001.
- **Decision:** Killed for node cuts on or off per file: the choice misses its line on 39 fresh files and, on fresh seeds, on the 18 files that suggested it. Two signals for finding the files failed as well. The first line, 0.88 for the best of four, was met in wall time at seeds 0 to 2 only. The two arms without sub-MIPs were not run again; sub-MIPs on or off alone read 1.000. A gain near 10% is not excluded: instructions, which see the cost of separation, read 0.909 (0.814 to 1.015) in step 2. Learned defaults by model class stay closed. ran12x21 and ran13x13 pick opposite settings of node cuts in wall time only (off over on 1.26 and 0.63 at seeds 0 to 2); in LP iterations both do better with node cuts (1.97 and 1.06 at seeds 0 to 2, 1.80 and 1.29 at seeds 3 to 5).
- **Reopen if:** A signal other than the two that failed is fixed in advance and picks the setting on files that did not suggest it, with the interval below 1, or a clean wall-time run on fresh seeds shows a gain that LP iterations can't see.
- **Links:** [first-part figures](https://ampcode.com/threads/T-01a2935b-eb39-74fa-833f-9a5d9b861e54), [ledger L141](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L141), [ledger L76](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L76), [Track 3](https://ampcode.com/threads/T-01a29036-f585-74bf-97a5-7c147d28c983), [successor](https://ampcode.com/threads/T-01a294ca-f752-7582-807f-a02a4623c119), [steps 1 and 2](https://ampcode.com/threads/T-01a2a037-a0cf-73f0-b254-a2fb82295ede)

### TREE-06 · Probe fractional binaries against the incumbent before queueing · Parked

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (big swings oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Before a node enters the queue, probe 16 fractional binaries against the incumbent and keep the free fixings. Also called: pre-queue probing, root swings round two.
- **Evidence:** 12 files, seeds 0-2: it triggered consistently only on mine-166-5. There the fixings cut LP iterations by 19% and gave 1.22x at 8 threads (speedup, higher is better). After charging the probes' ideal 8-way cost, 1.11x is left there and about 1.008x across the pool.
- **Decision:** Held as an idea, not started: 0 to 1% expected, with regression risk. The two other ideas in the same ledger row (racing HiPO at the root and RLT cuts) belong to other themes and are closed.
- **Reopen if:** At least two new families close 5% of the residual gap with lower charged work over three seeds. Any exclusion needs dual or Farkas validation on global rows.
- **Links:** [ledger L206](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L206), [oracle](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### TREE-07 · Trial trees on idle root cores to choose settings · Unexplored

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (literature pick 5)
- **Cross-examined by:** none recorded
- **Mechanism:** While the root runs, idle cores each start a short tree with different settings, and the solver commits to the best. Also called: learned menu, T5 menu.
- **Evidence:** No measurement found. The oracle expected 1.0 to 1.06x (speedup, higher is better). It was routed to Track 5 as a 2,000-node prefix probe, with kill rules recorded. For node cuts on or off, a count from finished runs: racing both settings to 5% or 10% of the run and keeping the leader reads 0.981 and 0.995 with the loser free, against a line of 0.90 (118 files, 1 thread, 30 s; worker's figures). Nine more settings, 118 discovery files, 1 thread, 30 s, chosen on seed 0 at 10%, 25% or 50% of the shorter run and read on seed 1. With the raced work charged, the lowest of 30 readings is 1.063, against a line of 0.90. With the losers free, as on idle cores, the menu of nine reads 0.966, 0.876 and 0.886, each interval across 1 (corrected on 2026-12-23: the script had charged the run with the larger final gap all of its work, and gave 0.991 for the race of node cuts, 1.057, and 0.932, 0.851 and 0.854). **Without toll-like, banned since 2026-12-25:** the best free reading is 0.880 (0.719 to 1.077), the lowest charged one stays 1.063, and racing node cuts reads 0.979 and 0.995.
- **Decision:** Queued behind Track 5's root LP hand-off, and no run was found. Related evidence is discouraging: an online signal failed (CUT-14) and paired shadow subtrees missed their line (CUT-07).
- **Reopen if:** TREE-05's test at 8 threads shows the prize on files outside the long ones, and an early lead there predicts the better setting. TREE-05 met its line on the long files, but the race above did not find the arm. Step 1 of TREE-05 missed on fresh files (1.043, 0.917 to 1.187), so for node cuts there is no prize shown that trial trees could win. Step 2 missed too, on the long files (0.951, 0.856 to 1.057).
- **Links:** [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64), [root tuning thread](https://ampcode.com/threads/T-01a2a037-a0cf-73f0-b254-a2fb82295ede)

### TREE-08 · Reliability threshold driven by measured LP work · Active

- **Theme:** Tree size
- **Proposed by:** Neon (gap hunt against COPT and Gurobi)
- **Cross-examined by:** none recorded
- **Mechanism:** Scale `minreliable`, the number of observations before a pseudocost is trusted, by the LP work seen so far. It is one part of a deterministic telemetry controller that also throttles node separation and sizes conflict pools. Also called: N3 telemetry controller, Phase-1 telemetry, `rel`.
- **Evidence:** One fixed threshold of 4 instead of 8 reads 0.971 (0.944 to 0.998) in LP iterations and 0.978 (0.959 to 0.998) in the counted critical path, on 28 files with 32 runs each at 8 threads, no file flagged (rules R7 and R7d). No measurement of a threshold that follows the work was found. The brief expected 1.10 to 1.18x (speedup) for the whole controller. A lower threshold tests fewer candidates, as TREE-13's smaller budgets did. Those cost nodes: a quarter of the budget read 1.12 in nodes, 0.96 in LP iterations and 1.04 in time, and half of it broke its guard on qiu and g200x740. **More trials only when a thread is free: ended by a count.** On 26 files at 8 threads with the node LP kernel on (seed 7601), 607 of 111,238 branchings below the root, 0.55%, fall in a round that began with fewer than 8 workers. The line, written before the logs were opened, was 10%. The mean of the files' own shares is 0.123, because air04 and mine-166-5 branch only 9 and 24 times and always with a free thread; by the rule it decides nothing. The figures are those of [the STR-11 thread](https://ampcode.com/threads/T-01a2aa21-9b99-75a8-8c5f-469d863796d8).
- **Decision:** The N1-N3 screen lists this arm as not queued. Only the conflict pool part is being screened (CON-03). First step: one fixed lower threshold, `mip_pscost_minreliable` 8 to 4, as a switch in rule R7 (MEAS-17) at 8 threads. Line, set before the runs: the whole 95% interval below 1.00 for LP iterations and for the counted critical path, no file flagged, and the same again on fresh seeds. The first reading meets it. The same again on fresh seeds is still to come, by a rule of its own, with the repairs of the small-win batch on in both arms. It isn't part of that batch. A screen by model class at one thread had the value 2 as an arm, and its lead on mostly continuous models didn't repeat (TREE-67).
- **Reopen if:** Not applicable while active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), [brief](https://ampcode.com/threads/T-01a29873-ff21-767f-9ece-dd1dccd3ddba), [N1-N3 screen](https://ampcode.com/threads/T-01a29a58-0e6e-727e-b997-06f445998c6d)

### TREE-09 · Backdoor branching priorities · Unexplored

- **Theme:** Tree size
- **Proposed by:** considered by Fable 5.2 (literature oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Find a small set of integer variables that decides the rest, and give them branching priority.
- **Evidence:** No run on HiGHS found. The oracle's note gives a published result of 0.98 of CPLEX's time.
- **Decision:** Considered and not picked, because the published gain is small. This is a judgement from the literature, not a test.
- **Reopen if:** A class of models we care about has small backdoors that are cheap to find at the root.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64)

### TREE-10 · Restart when a tree-size estimate says so · Killed

- **Theme:** Tree size
- **Proposed by:** considered by Fable 5.2 (literature oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Estimate the final tree size during the search and restart when the estimate is bad, instead of using fixed restart rules.
- **Evidence:** No run on HiGHS found. The oracle's note gives a gain of 4% overall. Related HiGHS figures: with the optimum given, restarts switched off read 1.03, and repeated roots are 5.2% of 8-thread wall (Fable, 3 seeds). Counted on par57 `8f304c60c`: 5 tree restarts in 68 solves, on 4 of 17 files, none of them on seeds 2-3. A restart at 30% inactive integers could touch 0.035 of LP iterations. One of the five went against the pooled data, because a quarter of the workers can force a restart (`checkWorkerRestartVotes`). A ceiling for restarts early in the tree, read on 2026-12-24 from the default runs of TREE-75 (`8295a31e6`, 135 permitted files, seeds 0-2; no rule registered; the coordinator read the two ceilings below again with its own reader, the same): 19 of the 248 runs that start a tree restart in it, on 11 files and after a median of 4,094 nodes. Of the 54 files that need more than 100 nodes or hit a limit, 50 reach node 100 on two seeds or more. By then the median one has 1.6% of its integer columns fixed globally, and 14 have 10% or more. If all work after node 100 were free wherever at least 2.5% are fixed, which is the limit at the end of the root, 0.919 (0.882 to 0.952) of the counted critical path would be left, and 0.966 with a limit of 10%. The 19 restarts at node 100 instead would leave 0.987 at best.
- **Decision:** Killed at its count. The line asked for 4 files with restarts at the wrong moment that keep their sign on fresh seeds, and on fresh seeds the tree didn't restart. The three restart changes that were tested before all lost (TREE-27, TREE-28, TREE-29).
- **Reopen if:** A count shows restarts at the wrong moment on several files.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64), [roadmap oracle](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130), [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4), [root-to-proof thread](https://ampcode.com/threads/T-01a2a480-4bd0-74c6-a109-7fdfcd5d7a40), TREE-75

### TREE-11 · Faster branching candidate and pseudocost scoring · Landed

- **Theme:** Tree size
- **Proposed by:** Opus 5.5 (Search worker)
- **Cross-examined by:** the small-wins integrator reran identity and gates
- **Mechanism:** Candidate selection reads the tolerance and node queue once and reuses its score buffers. Pseudocost scoring computes its column-independent denominators once per pass. The tree is unchanged. Also called: small wins batch 3.
- **Evidence:** Identical on 95 of 95 runs. Instructions on the 12-file set 0.99989; `HighsSearch::` self instructions 0.8971. All gates had 0 failures.
- **Decision:** Landed as an identity item. A node-queue pruning skip (`0e0be6350`) was dropped at 2.0% of its subsystem, below the bar.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L81](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L81), [`aa590dd34`](https://github.com/mark-lawrenson/HiGHS/commit/aa590dd34021d8e2bdb19cd2c179b98219780c93), [thread](https://ampcode.com/threads/T-01a2932c-6500-74fd-9bc6-1bb09cff90d6)

### TREE-12 · Expose cut-round, node-round and restart constants as options · Landed

- **Theme:** Tree size
- **Proposed by:** Opus 5.5 (Tuning worker)
- **Cross-examined by:** the small-wins integrator reran identity and gates
- **Mechanism:** Twelve fixed MIP constants for cut rounds, node rounds and restarts become options, and `simplex_update_limit` reaches the LP relaxation, so that settings can be screened without a rebuild. Also called: batch 13, Tuning options.
- **Evidence:** Every default equals the old constant. Identity 66 of 66 at defaults and 192 of 192 on 32 Netlib LPs. Instructions 1.00004 against batch 12, the cost of reading options.
- **Decision:** Landed with no speed claim. CUT-01 has since screened `mip_root_sepa_stall_rounds` at 6 and 20 and `mip_root_sepa_rounds_factor` at 4 and 1000, and closed both to other settings. A screen by model class at one thread has both in two of its arms ([thread](https://ampcode.com/threads/T-01a2a037-a0cf-73f0-b254-a2fb82295ede)). `mip_node_sepa_progress_factor` is tested as CUT-56. No screen of the other nine options is recorded.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L129](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L129), [`854fd295b`](https://github.com/mark-lawrenson/HiGHS/commit/854fd295ba7fa53ec6da41d14258ee0c3ce29123), [thread](https://ampcode.com/threads/T-01a2932d-20b4-7065-a60e-c159c655c670)

### TREE-13 · Size of the strong-branching budget (none, half, larger, shared, full) · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.5 (Search worker) for the half budget; Fable 5.2 for the full, zero, larger and shared budgets
- **Cross-examined by:** Sol 6.1 ran the half-budget screen
- **Mechanism:** Spend more or fewer LP iterations on testing branching candidates, or let the 8 workers share one budget. Also called: S1, full SB, no SB, SB budget probe.
- **Evidence:** Half budget: wall time 1.08760, with qiu 1.8803 and g200x740 1.3171. With the optimum given, 3 seeds: full strong branching 0.970 time and 0.891 nodes; none 1.03 time and 2.26x nodes; the best choice per model in hindsight 0.879. At 8 threads: shared budget 1.044 LP iterations (8 pairs); larger budget 0.851 nodes but 1.128 LP iterations (11 pairs). With heuristics off and no optimum given (it was meant to be, see MEAS-10), 10 files and seeds 0-1, four times the budget reads 0.99 nodes and 1.32 LP iterations at 1 thread, and 0.93 and 1.36 at 8 simulated threads; sixteen times reads 0.77 and 1.61 at 8. A quarter of the budget at 1 thread reads 1.03 nodes and 0.87 LP on those runs, but 1.12 nodes, 0.96 LP and 1.04 time on 13 files and seeds 5-6. There nodes grow most on air04 (1.75), qiu (1.44), mkc1 (1.42), neos-1430701 (1.42) and mc7 (1.34). In the same oracle's runs, keeping strong branching on for degenerate LPs moved three files materially (nodes, then time): mkc1 0.87 and 1.05, noswot 1.32 and 1.50, neos-1430701 1.03 and 0.97. With the optimum really given, 8 threads, ten easier files: none reads 3.44 and 3.41 times the nodes on seeds 71 and 73, and 0.970 and 1.039 of the LP iterations. air04 alone goes from 1 node to 890 and 1,641. Trials on the 8 best columns by pseudocost at every node, whatever their samples, on 2026-12-23: optimum given with the right cutoff, 1 thread, seed 0, 9 files that end within a minute, a pilot without a line. Nodes 0.211 (0.129 to 0.345), LP iterations 1.678 (0.981 to 2.871), 0.467 without the trials, time 1.178 (0.754 to 1.840). With 4 columns: LP iterations 1.590, time 1.304 (0.701 to 2.428). If idle cores solved the trials of an ordinary search at 8 threads, the wall would be 1.005 (0.837 to 1.207), estimated on 5 files at seed 1 against a line of 0.80 (`wide/RULE.md`, sha256 `643972e8…`, written before the runs). Stopped after those 5 of 9 files for futility. (Worker's figures, [tree-size diagnosis](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), not rescored.)
- **Decision:** S1 broke its registered 1.30 guard on two models. The shared and larger budgets were dropped as doing nothing or harm. A quarter budget with root rounds 6 and 4 (CUT-01) missed its line of 0.87: LP 0.96 and time 1.04, with g200x740, mc7 and qiu above 1.30. This rejects each global setting. A budget chosen per model was never built. TREE-52 asks the narrower question of which trials to stop.
- **Reopen if:** A signal known early in the solve predicts which models want more strong branching.
- **Links:** [S1 screen](https://ampcode.com/threads/T-01a294cd-83b6-707e-af79-097a69f713a8), [optimum-given round](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130), [8-thread arms](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3), [Opus 5.6 round two](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### TREE-14 · Strong-branching lookahead (stop after candidates that do not improve) · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.5 (first climb thread); the later replay came from the second wave of ideas, model not recorded
- **Cross-examined by:** a second Opus 5.5 thread replayed recorded decisions offline
- **Mechanism:** Test unreliable candidates best pseudocost first, and stop after 8 in a row that do not change the best one. Also called: L8, L4, Track D (first use of that name).
- **Evidence:** Offline replay: a ceiling of 2.70% of solve on average for a lookahead of 8. A lookahead of 4 reads 3.84% on paper, mostly root strong branching on 5 models. The earlier live trial did not hold up against upstream; its ratio was not recovered.
- **Decision:** Stopped by its own rule, a ceiling under 3% of the solve, before any timing.
- **Reopen if:** Strong branching becomes a much larger share of the solve, for example after node LPs get cheaper.
- **Links:** [ledger L50](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L50), [replay](https://ampcode.com/threads/T-01a27d3f-6857-76c7-ac23-4abd4193978f), [first trial](https://ampcode.com/threads/T-01a25ef2-75e4-755e-b6c2-42b91fc64372), TREE-61 (the same order, stopped by expected gains and not by a count of tests)

### TREE-15 · Early changes to branching and heuristic budgets · Killed

- **Theme:** Tree size
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** The first climbing rounds changed branching rules and heuristic budgets to shrink the tree.
- **Evidence:** Gains stayed within the variation from changing the random seed. No node counts were archived. For scale, changing only the seed on upstream 1.16.1 changed 5 of 497 node counts on generated instances.
- **Decision:** Rejected as a group. The ledger does not list the individual settings, so this row cannot rule out a specific rule.
- **Reopen if:** A specific rule is named, with a predicted counter and at least 3 seeds a side.
- **Links:** [ledger L41](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L41), [ledger L254](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L254), [climb thread on long models](https://ampcode.com/threads/T-01a25ef2-75e4-755e-b6c2-42b91fc64372)

### TREE-16 · Dive into the child with more inferences per objective loss first · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (experiment backlog thread)
- **Cross-examined by:** Sol 6.2 repeated it on a second seed; Opus 5.6 (lanes and diving thread) screened another score for the same choice
- **Mechanism:** Pick which child a main-tree dive visits first by `kHybridInferenceCost` (inferences per predicted objective loss) instead of `kRootSol`. Also called: M25, dive child-visit order.
- **Evidence:** 14 development models. Seed 0: nodes 15.04% lower, LP iterations 7.90% lower, CPU 8.13% lower, but 4.91% without aflow40b. Seed 1: CPU 2.38% higher, and 10.09% higher without pg. *A second score, 2026-12-23:* visit first the child with the higher cutoff risk, which is the share of that side's trials that were cut off plus its expected gain over what is left to the cutoff. On saved states the side it picks was dead 0.560 of the time and the other one 0.045, a look after the count. Screened once with `mip-torture screen`, 1 thread, 67 pairs on 26 quick files, `dc42573bd` on `8f304c60c`, `RULE-child.md` set before it: LP iterations 1.025 (0.956 to 1.099), instructions 1.022 (0.963 to 1.084), nodes 1.075, 46 pairs moved. **"Stop".** So the score knows which child dies, but going there first saves nothing.
- **Decision:** Missed the line of more than 5% without the strongest family on seed 0, narrowly, and failed clearly on seed 1. It never got a ledger row. TREE-17 later tried the same rule at 8 threads and also failed. The cutoff-risk rule of 2026-12-23 is killed as built by its own line, "stop".
- **Reopen if:** A new child-choice signal exists. More seeds of either rule are not worth it.
- **Links:** [seed 0](https://ampcode.com/threads/T-01a27850-60f4-749f-af7e-b9511572ea0d), [seed 1](https://ampcode.com/threads/T-01a27942-68c1-7134-b2c4-4a55d47fb9d7), [audit](https://ampcode.com/threads/T-01a27928-c701-77fc-83da-d66d409126c1), [cutoff risk](https://ampcode.com/threads/T-01a2a1b3-e728-74a7-9ae1-6a39291bb40b)

### TREE-17 · Split workers between finding solutions and proving the bound · Killed

- **Theme:** Tree size
- **Proposed by:** not recorded (one of the lettered briefs next to Neon's A to C)
- **Cross-examined by:** Opus 5.5 built and screened it
- **Mechanism:** Half the workers choose dive children by `kHybridInferenceCost`, the other half by `kRootSol`, so that the group both hunts and proves. Also called: Brief E.
- **Evidence:** Three arms, each 57 runs (19 long files, seeds 0-2, 8 threads, 300 s). The brief's design did better on 1 model and worse on 6, with nodes to optimal 0.965, ran12x21 wall 1.20, the pooled critical path in LP iterations 1.093, and 65 restarts against 53. The figures of the other two arms were not recovered.
- **Decision:** All three arms failed the kill line, with no wrong answers. The build left out strong-branching tie-breaks and the brief's blended node score, so it rejects this simplified form.
- **Reopen if:** The split itself, with the missing parts, shows fewer LP iterations on most models rather than one.
- **Links:** [screen](https://ampcode.com/threads/T-01a2979f-145c-76ee-96a6-ec916bd2f66e)

### TREE-18 · Score branching candidates by tree growth · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (research coordination thread)
- **Cross-examined by:** none recorded
- **Mechanism:** Rank candidates by how fast the subtree is expected to grow, instead of by the product of gains. Also called: M21.
- **Evidence:** 14 development models, seed 0, run by Astra 6.3: time 2.51% lower, but nodes 12.98% higher. Without the strongest family, ns1830653, time is 0.43% higher and nodes 18.45% higher.
- **Decision:** Screened out on the first seed, below the required 5%. It never got a ledger row. TREE-19 tested a more exact tree-size score later and lost by more.
- **Reopen if:** Not worth repeating as a ranking rule. See TREE-19 for the parts that remain untested.
- **Links:** [thread](https://ampcode.com/threads/T-01a27808-30b2-7451-a4a4-765b21f08d89), [proposal](https://ampcode.com/threads/T-01a26d19-f159-74ef-8bc6-d3edf794c759)

### TREE-19 · SVTS branching score (binomial tree-size estimate) · Killed

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (literature pick 7)
- **Cross-examined by:** Sol 6.1 built and measured it
- **Mechanism:** Rank the final candidates by an estimate of the tree needed to close the gap, exact to depth 100 and then extrapolated, with the native score as tie-breaker.
- **Evidence:** 27 fresh texts, 25 comparable pairs to equal primal and dual targets: charged work 1.1639, LP iterations 1.1719, nodes 1.2864. mas76 1.787, blend2 1.425, aflow30a 1.231, mod011 1.000. The rule changed 9.29% to 15.95% of choices, so it had enough exposure.
- **Decision:** No family saved 5%. This rejects the scoped form only: main tree, final ranking. Dominance filtering, SCIP's fallback rules, evaluation order and hybrids are untested.
- **Reopen if:** One of those untested parts is measured alone and lowers nodes on at least two families.
- **Links:** [ledger L174](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L174), [probe](https://ampcode.com/threads/T-01a29218-9a3f-74be-9c34-b21037e8a4ff), [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64)

### TREE-20 · Ancestral pseudocosts · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (gap list 5, from SCIP)
- **Cross-examined by:** Sol 6.1 built and measured it
- **Mechanism:** After both children are solved, credit the parent's branching with 0.2 of the smaller child gain, scaled by its displacement. It needs no extra LP solves.
- **Evidence:** 48 fresh draws at 3 seeds. 7.09% of branching choices changed. On the 24 affected draws, to equal targets: charged work 1.00335 (0.98867 to 1.01610), LP iterations 1.00307, nodes 1.00034.
- **Decision:** No saving. This rejects the variant with weight 0.2, not the idea. One near miss, nu25-pr12 at 0.899, depends on how the work is charged.
- **Reopen if:** Another weight or a deeper ancestor rule changes nodes by several percent on two or more families.
- **Links:** [ledger L173](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L173), [probe](https://ampcode.com/threads/T-01a291d1-da03-77e0-a0dc-a3cb210f592a), [gap list](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### TREE-21 · Record a cutoff observation when a child LP exceeds the bound · Killed

- **Theme:** Tree size
- **Proposed by:** Neon (algorithm briefs)
- **Cross-examined by:** a second Neon thread ran the count
- **Mechanism:** When a child's LP is solved to optimality but its value is past the cutoff, HiGHS does not count it as a cutoff in the pseudocosts. Counting it should steer branching to variables that prune. Also called: Brief A2.
- **Evidence:** 57 runs, 19 long files, seeds 0-2, 8 threads. Together with A1 (CON-01) LP iterations are 0.9605, against 0.9602 for A1 alone.
- **Decision:** Dropped: no gain over A1 alone, and it breaks 1-thread identity. It was tested only on top of A1, never alone.
- **Reopen if:** A1 is not landed, or a new scoring rule uses cutoff counts more strongly.
- **Links:** [count](https://ampcode.com/threads/T-01a296ee-e0bf-7574-b29e-84079b6ca2cf), [brief](https://ampcode.com/threads/T-01a2954f-8f60-74aa-9cd1-afa79354d4bf)

### TREE-22 · Share pseudocosts across symmetric columns · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (speedup oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Columns in the same symmetry orbit behave alike, so a branching observation on one could count for all of them.
- **Evidence:** 1.14 in time and in LP iterations, on 7 files and 20 pairs, seeds 3-9, 1 thread, without the full stabilizer. With it, 1.10 in time and 1.08 in LP iterations.
- **Decision:** Stopped early by the oracle.
- **Reopen if:** A new rule says which columns stay interchangeable at a node. The full stabilizer (SYM-01) landing is not enough, since it was already tried with it.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### TREE-23 · Branch on small integer sums of linked variables · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (big swings oracle)
- **Cross-examined by:** Sol 6.1 measured it; Fable 5.2 asked whether the control was restarted the same way, and it was
- **Mechanism:** Branch on the sum of a few tightly linked integer variables instead of on one variable. Also called: linked sums, small-integer-sum branching.
- **Evidence:** Fixed panel of mitre, mas76, mik-250-20-75-4 and six random controls, 3 seeds, all work charged: overall 1.0432, families 1.0330 to 1.1993. mas76 gained 6.9x weaker-child bound per LP tick and still spent 23% more work.
- **Decision:** No family at or below 0.85. Strong local child bounds did not carry into the search. Scope: the first level only, with children restarted without root conflicts, pseudocosts or cliques.
- **Reopen if:** An in-place version that keeps conflicts and pseudocosts is cheap to build. Local bound gain alone is not a reason.
- **Links:** [ledger L168](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L168), [ledger L170](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L170), [probe](https://ampcode.com/threads/T-01a291cd-9bfc-7675-bdd0-28016e2b0f9b), [oracle](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### TREE-24 · Balanced group branching · Killed

- **Theme:** Tree size
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** In a binary row where exactly one variable is 1, split the variables still free into two groups and branch on the group, so that both children change by a similar amount. Also called: M16.
- **Evidence:** 14 development models in an Astra 6.3 thread. On worst-child bound gain per LP iteration, group branching won 21 paired probes, tied 4 and lost 42. Only three models had eligible branches, and only eil33-2 looked good.
- **Decision:** Stopped because the benefit sat on one model. It never got a ledger row.
- **Reopen if:** The pool gains several families with large set-partitioning rows.
- **Links:** [thread](https://ampcode.com/threads/T-01a277bd-2246-76a6-8d47-d4813594411b)

### TREE-25 · Branch on tableau (GMI) disjunctions as new integer columns · Killed

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (literature pick 5)
- **Cross-examined by:** Opus 5.5 built and measured it
- **Mechanism:** Add 20 integer columns z = πx, taken from root tableau rows, and let strong branching choose them. Also called: d20, general disjunctions.
- **Evidence:** ran12x21, ran13x13 and aflow30a, seeds 0-2. Nodes at 8 threads: 1.31, 1.03 and 1.84 against a line of 0.75 on two of three. Branching on z saves 12 to 20% of nodes, but the added rows alone cost 1.07 to 1.76.
- **Decision:** Tried and failed with evidence. Branching on z works; the rows it needs cost more than it saves. TREE-77 counted splits that are a row of the two child LPs only, where both sides close at once: with an oracle's choice 0.934 is left. Branching on a split whose sides stay open hasn't been counted.
- **Reopen if:** Disjunctions can be used per node with local rows, which is the published form, or without rows in every node LP.
- **Links:** [ledger L200](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L200), [probe](https://ampcode.com/threads/T-01a29328-57f3-73db-8ccd-67867ce13a28), [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64)

### TREE-26 · Keep one worker away from its neighbours' subtrees · Killed

- **Theme:** Tree size
- **Proposed by:** Neon (algorithm briefs)
- **Cross-examined by:** a second Neon thread ran the count
- **Mechanism:** With 8 workers the round hands out closely related nodes. Slot 0 is given a more distant node, to cut duplicated work. Also called: Brief A Phase B, slot-0 anti-clustering.
- **Evidence:** 57 runs, 19 long files, seeds 0-2, 8 threads, on top of A1: LP iterations 0.9504, pooled 0.9571, nodes 0.9338. Pooled LP iterations are 1.061x those of A1 alone. 56 of 57 runs finished, against 57 for the other arms. The share of close cousins fell from 10.0% to 3.6%.
- **Decision:** Missed the kill line of 0.94 and the advance line of 0.92.
- **Reopen if:** The study of the 8-thread proof tree in the Parallel theme shows that clustering causes the extra work.
- **Links:** [count](https://ampcode.com/threads/T-01a296ee-e0bf-7574-b29e-84079b6ca2cf), [brief](https://ampcode.com/threads/T-01a2954f-8f60-74aa-9cd1-afa79354d4bf)

### TREE-27 · Let all workers vote on restarts at the same time · Killed

- **Theme:** Tree size
- **Proposed by:** Neon (algorithm briefs)
- **Cross-examined by:** a second Neon thread ran the count
- **Mechanism:** At 8 threads the restart test can starve, because each worker's votes are counted apart. Judge restarts once per sync over all workers, and repair the `gapReduction` reset. Also called: Brief C1 (not the conflict pool's C1, CON-04), joint post-sync restart cadence.
- **Evidence:** 57 runs, 19 long files, seeds 0-2, 8 threads: LP iterations 1.0150, pooled 1.0338, nodes 1.0129. Tree restarts went from 7 to 11.
- **Decision:** Failed its kill line (LP iterations above 0.97).
- **Reopen if:** A count shows files where a missing restart costs work. The hint was mc7 at seed 0, and mc7 showed no excess on fresh seeds: 1.011 of upstream's LP iterations over seeds 3 to 8.
- **Links:** [count](https://ampcode.com/threads/T-01a296ee-e0bf-7574-b29e-84079b6ca2cf), [brief](https://ampcode.com/threads/T-01a2954f-8f60-74aa-9cd1-afa79354d4bf), [ledger L12](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L12)

### TREE-28 · Restart after a new incumbent fixes many columns · Killed

- **Theme:** Tree size
- **Proposed by:** Neon (algorithm briefs)
- **Cross-examined by:** a second Neon thread ran the count
- **Mechanism:** When a new incumbent lets reduced costs fix many columns in mid-search, restart with a fresh presolve. Also called: Brief C2, post-incumbent fixing restart, aggressive mid-solve restarts.
- **Evidence:** 57 runs, 19 long files, seeds 0-2, 8 threads, on top of C1: LP iterations 1.0687, pooled 1.1707, nodes 1.0652. It made 63 fixing restarts on 11 files.
- **Decision:** Failed its kill line (LP iterations above 0.94) by a wide margin. It was tested only together with C1.
- **Reopen if:** Restarts become much cheaper, for example by keeping cuts, pseudocosts and conflicts and by skipping repeated root work.
- **Links:** [count](https://ampcode.com/threads/T-01a296ee-e0bf-7574-b29e-84079b6ca2cf), [brief](https://ampcode.com/threads/T-01a2954f-8f60-74aa-9cd1-afa79354d4bf)

### TREE-29 · Keep the live search tree instead of restarting after branching · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (experiment backlog thread)
- **Cross-examined by:** a separate Astra 6.3 thread measured it
- **Mechanism:** When HiGHS would restart after branching has begun, keep the open tree, so that finished work is not thrown away. Also called: M23, post-branching tree restarts.
- **Evidence:** 14 development models, seed 0: CPU time 3.15% higher. The baseline made five main-tree restarts on four models, and CPU left after the first restart averaged 17.86% across the panel.
- **Decision:** Rejected against a required saving of 5%. The restarts HiGHS makes pay for themselves here. It never got a ledger row.
- **Reopen if:** The pool contains models where restarts clearly lose. With the optimum given, switching all restarts off read 1.03 in Fable's later round. Any such build must follow SYM-12: global bounds that hold only for the copy the tree kept must not meet the root's symmetry group.
- **Links:** [thread](https://ampcode.com/threads/T-01a27827-c2e6-72fb-a32c-517b76a720b0), [backlog](https://ampcode.com/threads/T-01a26d21-186a-718d-b7bf-9d2a13d6869e)

### TREE-30 · Take nearby queued subtrees first · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (research coordination thread)
- **Cross-examined by:** the backlog thread reproduced the ceiling
- **Mechanism:** Choose the next queued node close to the last one, so that its first LP starts from a similar basis. Also called: M19, nearby subtree selection.
- **Evidence:** 14 development models: making every eligible first LP free would save 3.28% of whole-solve CPU on average.
- **Decision:** Stopped at the ceiling, below the 5% threshold. No ordering trial ran, and it never got a ledger row.
- **Reopen if:** Queue installs become a larger share. A later count put them at 17.1% of LP work at 8 threads, which warm node installs in the LP kernel theme address directly.
- **Links:** [thread](https://ampcode.com/threads/T-01a277ea-4b20-7771-abc0-dfbb4e129699), [ledger L151](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L151)

### TREE-31 · Start the second child from the first child's final basis · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.5 (Search worker)
- **Cross-examined by:** none recorded
- **Mechanism:** In a plunge, warm-start the sibling from the basis the first child ended with, instead of the parent's. Also called: plunge variant, `d32143ef2`.
- **Evidence:** 11 allowed long files, 3 seeds, 1 thread: time 1.016 (0.912 to 1.131) against a line of 0.95. LP iterations per node rose by 20 to 40% on most models.
- **Decision:** Rejected. The parent's basis is the better start for the sibling.
- **Reopen if:** The first child ends very close to the sibling's bounds, which is rare after a dive.
- **Links:** [ledger L99](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L99), [Search](https://ampcode.com/threads/T-01a2932c-6500-74fd-9bc6-1bb09cff90d6)

### TREE-32 · Propagation-only probing at main-tree nodes · Killed

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (literature pick 4)
- **Cross-examined by:** started on Sol 6.1 and finished on Opus 5.5; a further Opus 5.5 thread was opened for 8-core timing
- **Mechanism:** Probe fractional binaries by propagation alone, without LPs, and pause a worker's probing once a failed literal costs more than 3 nodes of ordinary propagation. Also called: gap pick 4 in the ledger, node probing.
- **Evidence:** 42 frozen neighbours, 8 deterministic threads, seeds 0-3 near the line, charged work: enlight_hard 0.778 to 0.802, pg 1.000 with the trigger, noswot 1.021 to 1.072, air05 1.085 to 1.088, awhea 1.31 to 1.34.
- **Decision:** Stopped before timing because only one family gains. Seed changes alone move a 9-pair family to 0.55 to 0.66.
- **Reopen if:** A second independent family gains at a full charge. TREE-02 is the related Active screen.
- **Links:** [ledger L191](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L191), [probe](https://ampcode.com/threads/T-01a29218-8d63-764b-88bc-0c3b91a99b86), [8-core timing](https://ampcode.com/threads/T-01a29274-2e55-7697-9160-e3a36f68d131)

### TREE-33 · Probe overlapping pairs of binaries · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (gap list 4)
- **Cross-examined by:** started on Sol 6.1 and finished on Opus 5.5
- **Mechanism:** Try the four value combinations of two related binaries and keep only deductions that seem worth committing. Also called: binary pairs, gap pick 4 repair.
- **Evidence:** 66 fresh neighbours (22 families, 3 seeds), 1 thread: 1.030 (0.916 to 1.176) against a line of 0.98. Draws that committed deductions read 1.001. Ranking costs about 3x on air03 with no pair run.
- **Decision:** Both kill thresholds failed, and the result is not limited by noise. Committed deductions lengthened the tree on ns1830653, puriri, mine-90-10 and ic97.
- **Reopen if:** Someone follows the two leads (ic97 seed 184723901 at 0.086, lectsched at 0.45 and 0.74) with more seeds and a cheap ranking step.
- **Links:** [ledger L193](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L193), [probe](https://ampcode.com/threads/T-01a291d1-c299-71fe-b0bd-43dda6314de8), [gap list](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### TREE-34 · Two-row propagation at tree nodes · Killed

- **Theme:** Tree size
- **Proposed by:** not recorded; an Astra 6.3 coordination thread is likely but was not confirmed
- **Cross-examined by:** none recorded
- **Mechanism:** Combine two rows before each ordinary node LP to derive bounds that single-row propagation misses. Also called: M26.
- **Evidence:** 14 rewritten development models. Exposure passed: baseline CPU remaining at the first verified hit averaged 19.80%, and 13.89% without timtab1, against a threshold of 5%. That measures how often it could act, not a speedup. The figures of the next step were not recovered.
- **Decision:** The backlog thread records that the Space closed it without trying live deductions. The reason was not found, so this is a stop, not a measured loss.
- **Reopen if:** A charged count shows node LPs avoided. Two-row bound strengthening at the root later tightened only 5 bounds in total on the 19 long files.
- **Links:** [thread](https://ampcode.com/threads/T-01a27870-26cf-70ef-b233-2b95e7d43bd7), [backlog](https://ampcode.com/threads/T-01a26d21-186a-718d-b7bf-9d2a13d6869e)

### TREE-35 · Predict cut-off children from reduced-cost rows, and tighten the root to the cutoff · Killed

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (literature picks 8 and 10)
- **Cross-examined by:** Sol 6.1 built and measured it
- **Mechanism:** Keep reduced-cost rows from earlier LPs and use them to skip child LPs whose bound must pass the cutoff. Also tighten root bounds to the cutoff as extra root tasks.
- **Evidence:** 48 fresh draws, three affected models. Simplex work at equal progress: exp-1-500-5-5 1.164, rentacar 1.515, ran13x13 1.605. The rows predicted 81 of 3,190 child LPs, and every prediction held.
- **Decision:** Rejects this scoped build. The predictions are right but rare, and the root tasks cost more than they saved. The 3% rule on whole solves is unsettled, because the proxy leaves out LP setup, propagation and separation.
- **Reopen if:** A cheaper test reaches many more child LPs than 81 of 3,190.
- **Links:** [ledger L175](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L175), [probe](https://ampcode.com/threads/T-01a29218-af15-77e0-a088-ed5383be390b), [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64)

### TREE-36 · Prune nodes with recent LP dual multipliers · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (research coordination thread)
- **Cross-examined by:** the backlog thread reproduced the count
- **Mechanism:** Before solving a node LP, test whether one of the four latest dual vectors already proves that the node is cut off. Also called: M17, dual-multiplier node pruning.
- **Evidence:** 14 development models: 9,614 usable calls, 38,431 screens, no LP call newly avoided. Estimated net effect on the whole solve -1.03%.
- **Decision:** Stopped below the 1% threshold. It never got a ledger row. TREE-37 repeated the idea later with 32 saved duals and cuts, with the same result.
- **Reopen if:** See TREE-37. Do not repeat the single-vector form.
- **Links:** [thread](https://ampcode.com/threads/T-01a277cc-2a2c-71f1-9b75-a6a88c7076d1), [backlog](https://ampcode.com/threads/T-01a26d21-186a-718d-b7bf-9d2a13d6869e)

### TREE-37 · Cross-node proof cover · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (big ideas, long shot 1)
- **Cross-examined by:** Sol 6.1 built it; the coordinator had cut duals added before the verdict
- **Mechanism:** Split a node virtually on six binaries and let each of the assignments take its best proof from the last 32 saved duals. A covered node needs no LP.
- **Evidence:** 36 fresh neighbours, 1 thread, 24,438 captured duals, 1,047 sampled nodes. The cover tightened 37 bounds. Its only cutoff was already given by one saved dual. No LP was avoidable, so the free speedup is 1.000x.
- **Decision:** Rejects the capped serial version. The full 8-thread version, with sub-MIP and Farkas proofs and sharing between workers, is unmeasured.
- **Reopen if:** Someone shows cheaply that sub-MIP or Farkas proofs close real nodes that one saved dual does not.
- **Links:** [ledger L188](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L188), [probe](https://ampcode.com/threads/T-01a2923b-2c3e-738b-98ee-d15e7ccc0f8b), [oracle](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### TREE-38 · Sibling proof replay · Killed

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (literature oracle, long shot)
- **Cross-examined by:** Opus 5.5 built and measured it
- **Mechanism:** When one child's subtree closes, replay its leaf proofs on the other child's box to close it without LPs.
- **Evidence:** 29 long neighbours at 1 thread with the optimum given: 0.37% of tree LP iterations could be saved, median 0. A stored proof holds on the sibling for 3.7% of leaves, and 13% with propagation. 89% of leaves close by an LP stopped at the objective limit, whose proof has almost no slack.
- **Decision:** Both kill rules fired. Late and batched replays looked better but were biased upward, by up to 49% on timtab1.
- **Reopen if:** Running the dual simplex past the objective limit gives proofs enough slack. Leaf rates would need to rise about sevenfold.
- **Links:** [ledger L195](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L195), [probe](https://ampcode.com/threads/T-01a2928f-cf32-7494-9465-046c19351635), [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64)

### TREE-39 · Lagrangian bounds at open nodes · Killed

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (literature pick 2)
- **Cross-examined by:** Opus 5.5 measured it, then computed the exact dual ceiling to separate the method from the step rule
- **Mechanism:** Relax linking rows, solve the blocks and use the block Lagrangian bound to prune nodes. Also called: Lagrangian node prover, pick 2.
- **Evidence:** The root bound improved on 5 of 23 models, and only after column generation and a KaHyPar partition; as specified it was 1 of 23. Prune ceiling over the 23 at 1 thread: 1.055x if the bound were free and 0.736x when charged (speedups, higher is better), against a target of 1.3 to 1.5x. **On models with clear blocks (2026-12-25, its old "Reopen if"):** a pilot in HiGHS branches on the blocks' columns and prices again at every open node, with new columns and with the gains of eight candidates measured, the optimum as cutoff, 8 threads, one seed, four development files where the block bound beats the first LP and doesn't end the search. The bound stands still on three: neos-631517 11,490,655.16 after 68 nodes in 100 s (optimum 11,490,666.67), mkc -564.7507 after 242 nodes in 147 s (-563.846), qiu -175.04 after 33 nodes in 123 s (-132.87). On cvs08r139-94 the root alone took 145 s to reach -121.04 (-116), and one node followed, which says nothing. A likely reason, not checked: the gap sits in many blocks at once, so one branching leaves the bound almost where it was.
- **Decision:** Rejected. Only mine-90-10 gains much. No bound exceeded an optimum, so the method is sound.
- **Reopen if:** A branching over several blocks at once, or cuts on the linking rows, moves the block bound by a tenth of its gap within 50 nodes on two of the files above.
- **Links:** [pilot at open nodes](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), CUT-62, [ledger L89](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L89), [probe](https://ampcode.com/threads/T-01a29328-3fd1-7707-b90a-dee7f1a0dd45), [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64)

### TREE-40 · Paired shrinking LPs · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (big ideas, long shot 2)
- **Cross-examined by:** started on Sol 6.1 and finished on Opus 5.5
- **Mechanism:** Run one side that relaxes groups of rows and one that restricts columns, and refine both until their bounds meet.
- **Evidence:** 36 fresh neighbours, 81 LP snapshots, three refinements: the two sides met in none. Rounds that relaxed rows lost a median 60.97% of the bound.
- **Decision:** The ceiling is 1.000x (speedup) against a kill line of 1.5x. This rejects the cheap construction. Stronger clustering, several directions and a charged anchor repair are untested.
- **Reopen if:** A clustering method keeps most of the bound with far fewer rows.
- **Links:** [ledger L187](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L187), [probe](https://ampcode.com/threads/T-01a2923b-36b8-7673-9549-fb67deb4a373), [oracle](https://ampcode.com/threads/T-01a2907d-9159-770a-ba29-8f67a9df0159)

### TREE-41 · Reduced-cost layers · Killed

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (literature oracle, long shot)
- **Cross-examined by:** Opus 5.5 measured it
- **Mechanism:** Fix columns with a large reduced cost, solve the sparse MIP that is left, then raise the threshold layer by layer. Each layer closes its bound with the cutoff.
- **Evidence:** 10 fresh long neighbours, one seed, LP iterations of all layers over one default 1-thread solve: above one solve on 9 of 10, and eight were at 2x or more. neos-1456979 at 0.61 was the only win. The largest single sparse MIP takes 0.77 to 2.58 of today's 8-thread wall.
- **Decision:** The registered kill rule fired (it needed 7 of 10).
- **Reopen if:** Trees and cuts can be kept from layer to layer. That, thresholds per model, and sparse MIPs at 8 threads are untested.
- **Links:** [ledger L192](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L192), [probe](https://ampcode.com/threads/T-01a2928f-e145-739a-8c79-25d44442af5d), [oracle](https://ampcode.com/threads/T-01a29201-a76d-7547-8603-b9bcd5a11b64)

### TREE-42 · Leave slack rows out of node LPs · Killed

- **Theme:** Tree size
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Drop original inequalities that are slack at the parent, solve a smaller LP, and put violated rows back. Also called: M15, smaller node LPs.
- **Evidence:** 14 development models in an Astra 6.3 thread, 31,977 sampled node LPs: the 24,842 eligible LPs took 26.65 s as they are and 45.48 s with rows left out and restored. 0 of 14 models had a net saving.
- **Decision:** Stopped below the 1% threshold. It never got a ledger row. Two later counts failed as well: brief 14 for slack cut rows, and brief 23 for two-nonzero rows.
- **Reopen if:** Rows can be added and removed without solving the LP again from a repaired basis.
- **Links:** [thread](https://ampcode.com/threads/T-01a277bd-197a-7088-a10a-ed06471418c9), [ledger L148](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L148), [ledger L123](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L123)

### TREE-43 · Solve both children while the parent's factor is live · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (speedup oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Solve the second child's LP straight after the first, before the parent's factorization is lost, so that a later backtrack finds it done.
- **Evidence:** The oracle's ceiling is about 4% on average and 11% at most, on 15 long files, seed 0, 1 thread.
- **Decision:** Too small to build. Brief 10, which solved the sibling on another core, belongs to the Parallel theme and was killed in a timed screen.
- **Reopen if:** Refactorization after a backtrack takes a much larger share of the time.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### TREE-44 · Reuse child LPs already solved in strong branching · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (speedup oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** When strong branching has already solved the chosen child, keep that result instead of solving the child's LP again.
- **Evidence:** The oracle's ceiling is 0.1% on average and 0.2% at most, on 15 long files, seed 0, 1 thread.
- **Decision:** Too small to build.
- **Reopen if:** Strong branching solves many more children to optimality.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### TREE-45 · Use a worker's own cutoff in objective propagation · Parked

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (tree gap hunt)
- **Cross-examined by:** none recorded
- **Mechanism:** Let a worker propagate the objective against its own newest incumbent at once, instead of waiting for the global cutoff at the next sync. Also called: G3.
- **Evidence:** At 8 threads, 12 of 13 pairs were count-identical. **Counted again on 2026-12-23**, same runs as PAR-20. A worker spends 0.019 (0.010 to 0.028) and 0.032 (0.010 to 0.058) of all LP iterations in a round after it found a better cutoff itself. Pruning uses that cutoff already, so propagation can spare only a part of them.
- **Decision:** Parked as a possible part of a batch, by lines set before the count. The earlier decision: Closed for lack of effect.
- **Reopen if:** PAR-20 goes into a batch; this needs no waiting and belongs with it.
- **Links:** [gap hunt](https://ampcode.com/threads/T-01a29866-5de8-74b4-aba6-72feb7d15ff3), [count of 2026-12-23](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a)

### TREE-46 · Better starting pseudocost for a direction never branched on · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (tree and LP oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) read the logs and asked for a test against a simpler rule, the half-global prior
- **Mechanism:** When a column has no history in one direction, score that direction with the median unit gain of other columns in the same direction, merged in a fixed worker order. Columns with history keep their score. Also called: unseen-direction prior, directional median prior.
- **Evidence:** Partial solves, 19 long files, seed 0, 8 threads: 1,265 branching choices where the rules disagreed, with both child LPs solved for each (5,144 LPs). Against today's rule the median rule gains 1.19 percentage points and wins on 5 of 9 qualifying models; against the simpler rule it gains 3.75 and wins on 6 of 9. Without neos-885086, mc7 and qiu the gains are 5.21 and 7.09.
- **Decision:** Killed by its line, fixed before the run: at least 5 points and two thirds of the models against each rule, on both sets of files. The simpler rule lost to today's by 4.77 points. The median rule had a lower absolute error, but a median minimises that error on the samples it is fitted to, and many gains are zero. That guarantees neither better predictions of later gains nor better choices. Whether a better estimate of the mean gain would choose better was not tested. This is one seed, and only choices where the rules disagreed, so it stops this rule and not the mechanism. Better branching information as a whole is worth about 1.13x at most (TREE-01).
- **Reopen if:** A rule picks better children across most models, and not only predicts their gains better.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ae6-73f6-70b6-9b05-76fe3aa5f3c1)

### TREE-47 · Rank branching candidates by the cost of repairing one tableau row · Killed

- **Theme:** Tree size
- **Proposed by:** Astra 6.3 (tree and LP oracle, round two)
- **Cross-examined by:** the coordinator (Opus 5.6) set the conditions of the screen
- **Mechanism:** For each candidate, use its row of the simplex tableau to estimate what the first dual step costs on both sides of the branching, and prefer the largest balanced cost. This needs no history for the column. Also called: one-row tableau repair, first-pivot penalty.
- **Evidence:** Headroom only, on the 1,257 choices kept from TREE-46, 8 threads: a perfect choice would give 1.526 times the balanced child gain of today's rule at the median, or 1.560 without neos-885086, mc7 and qiu. A better choice exists in 631 of the 1,257. The ranking recovered half of the available gain on 5 of 9 models (6 needed), and on 5 of 7 without neos-885086, mc7 and qiu (5 needed). It changed 545 choices: 403 better, 136 worse, 6 tied. Two models lost over 5%: mc7 at -6.7% and ran13x13 at -18.3%, where one choice cost more than all the better ones gained.
- **Decision:** Killed by its frozen line: half of the available gain on two thirds of the models, and no model losing over 5%. It is a miss on two clauses, not a fault in the estimate, and it was not tuned afterwards. CPU cost, a second seed and trees were not measured, so the mechanism is not closed. The ceiling in TREE-01 is why no whole-solve test is funded.
- **Reopen if:** A new rule, fixed before scoring and tested on fresh seeds, keeps the gain and avoids the rare large losses.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ae6-73f6-70b6-9b05-76fe3aa5f3c1), TREE-60 (the same row cost combined with the pseudocost, on whole trees)

### TREE-48 · Stop workers testing the same branching column twice in a round · Killed

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (tree and LP oracle, round two)
- **Cross-examined by:** none recorded
- **Mechanism:** Within a round each worker has its own pseudocosts, so several could strong-branch the same column and direction past the 8 samples needed and drain the shared budget. Remove the repeats and keep the budget. Also called: R2-1, strong-branching overshoot.
- **Evidence:** Count, 18 long files, seed 0, first 1,024 nodes or 90 s, 8 threads: repeats are 16.0% of 659,768 strong-branching iterations, and 18.0% without neos-885086, mc7 and qiu. Three files are above 25%; ran12x21, ran13x13, qiu, mc7, mine-90-10 and g200x740 have none.
- **Decision:** Killed by its line, written before the count: 25% pooled, and 6 files above 25%. Workers overspend the budget on different columns.
- **Reopen if:** A change makes workers test the same columns far more often.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba)

### TREE-49 · Cap the iterations of each strong-branching LP · Parked

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (tree and LP oracle, round two)
- **Cross-examined by:** Astra 6.3 narrowed what the Opus 5.6 oracle's solves show; the coordinator confirmed it in the probe patch
- **Mechanism:** These LPs have only the general dive limit, so a few long ones could use up the budget. Cap each at twice the file's median and score it with the objective reached. Also called: R2-2.
- **Evidence:** Same runs as TREE-48. Iterations above the cap are 24.5% on the median of 16 files, with 8 files above 25%, and 29.5% without neos-885086, mc7 and qiu. The Opus 5.6 oracle, without knowing of this, stopped these LPs after 10, 25 or 50 pivots on three files (1 thread, one seed, heuristics off; the optimum was not given, see MEAS-10): air04 took 1.31 and 1.63 times the LP iterations at 25 and 50, and ran13x13 2.0 times at 10. mc7 hit the 90 s limit at 10 and 25 with nodes 0.99 and 1.07 and LP iterations 0.96 and 1.16 of the base, which is no evidence of harm. By Fable's count, not rechecked, the median trial takes 58, 44 and 52 pivots on air04, mc7 and ran13x13, so most of these caps cut the typical trial and not only the long ones. That probe counted each stopped LP as a reliable pseudocost sample at the gain it had reached, or at zero if that gain was invalid, so it tests only that form. **Counted again on 2026-12-23**, same runs as PAR-20. Iterations of a trial above twice the median of the trials that the worker knows hold 0.024 (0.010 to 0.040) and 0.023 (0.008 to 0.040) of all LP iterations, and 0.014 and 0.011 of the wall. What a stopped LP no longer tells the branching isn't in it. **Counted a third time on 2026-12-24.** On the objective after every pivot of each trial: 10 long files, 1 thread, seed 0, 60 s, `8295a31e6`. A cap of 50 pivots saves 29.0% of the trials' time and loses 7.5% of the gain; a cap of 100 saves 13.9% and loses 2.6%. Rules that stop a trial when its gain has slowed down do no better: 14.7% saved for 5.7% lost, or 33.3% for 11.2%. A rule that knew the final gain and kept 95% of it would save 22.0% of the trials' time, which is 2.0% of the 8-thread wall (c2, 8 threads on six cores).
- **Decision:** Parked as a possible part of a batch, by lines set before the count. The earlier decision: Killed by its line, 25% on the median file on both sets. The full set misses by half a point. The line was written after the totals were seen but before the tail was. Its proposer puts the gain under 1.05x, because full strong branching saves only 11% of nodes (TREE-13). Strong branching is 18% of LP iterations in the Opus 5.6 oracle's runs, so removing a quarter of it saves about 4% directly. The oracle's solves reject only caps that count a stopped LP as a reliable sample. A cap that keeps such gains out of the pseudocosts was not solved; the count above is what stops it.
- **Reopen if:** TREE-61 is settled, and a cap on top of it still finds 0.01 of the LP iterations. Keep stopped LPs from counting as reliable samples.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba), [narrowing](https://ampcode.com/threads/T-01a29ae6-73f6-70b6-9b05-76fe3aa5f3c1), [count of 2026-12-23](https://ampcode.com/threads/T-01a2a1cf-d1ba-7435-b2bb-e8a992b5645a), [count of 2026-12-24](https://ampcode.com/threads/T-01a2a528-d01a-7113-92e6-6b02f7941490)

### TREE-50 · Keep the pseudocosts learned in RENS and RINS dives · Killed

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (tree and LP oracle, round two)
- **Cross-examined by:** the coordinator (Opus 5.6) confirmed that both copy-back lines are commented out in `HighsPrimalHeuristics.cpp`
- **Mechanism:** These dives branch with a private copy of the pseudocosts and then drop it. Adopt their observations for directions the tree has never branched on.
- **Evidence:** Counted on the stack head `c61db4b3b` with counters only, 19 long files, seeds 0 to 2, 8 threads, 57 runs, all Optimal, read by the worker and rescored by the coordinator from the raw logs. Strong branching LPs on directions that a dive had filled before take 0.10% of all LP iterations as a mean over files. The largest file is qiu at 1.75%, and no other is above 0.03%. Counting every direction that a dive took new samples of, seen by the tree or not, gives 0.12%. The dives filled 1,025 unseen directions in 57 runs, 869 of them on mkc1, and the tree later tested 67 of the 1,025. Separately, a probe on the stack trial `7366ac873` that adopts the means seen by RENS and RINS dives and by sub-MIPs (KEEP3, `BP_KEEP=3`), 8 threads, 22 development files, seeds 1-2: LP iterations 0.973 (0.883 to 1.073), 0.995 without ran13x13, against a line of 0.95 to go on to fresh seeds.
- **Decision:** Killed at the count, without a build. The line was at least 5% of all LP iterations on at least 4 of the 19 files, and no file reaches it on any reading. RENS and RINS run about 9 times a run, and the tree seldom tests what they fill. The count covers LP iterations of strong branching, not whether better branching choices would make a smaller tree.
- **Reopen if:** RENS and RINS dives come to fill many more directions that the tree later tests, for example because many more of them run, and a new count meets the same line.
- **Links:** [proposal](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba), [count](https://ampcode.com/threads/T-01a2a037-8d97-7235-80e7-a3e2ab647a25), TREE-01, TREE-13, [probe](https://ampcode.com/threads/T-01a2a037-9725-754d-a1e5-557020b6583c)

### TREE-51 · Plunge length · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the raw table
- **Mechanism:** After taking a node from the queue, HiGHS dives for up to 100 nodes before it picks again. Make that shorter or longer, for every model or chosen per model.
- **Evidence:** 1 thread, heuristics off, 10 long files (9 at length 1), seeds 0-1. The optimum was meant to be given and was not (see MEAS-10): these are ordinary searches with those heuristics off. Lengths 1, 10 and 1,000 give nodes 0.52, 0.69 and 1.61, and LP iterations 1.34, 1.23 and 1.18. With node cuts off, length 10 leaves nodes at 0.99 and LP iterations at 1.41, so jumping alone saves no nodes and costs LP work. Every run also had to find its solutions, so node order can act through them, and the figures say nothing about the proof tree alone. The extra cut rounds are the likely cause of the smaller tree, but the control can't exclude that node order and cuts work together. Chosen per model on one seed and scored on the other: LP iterations 1.09 both ways. On par57 `8f304c60c`, which has warm installs on, 17 long files, 8 threads, seeds 0-3, a node from the queue still takes 7.0 times the LP iterations of a sibling and 15.4 times its counted work, and 56% of that work is cut rounds. So a distant node no longer starts cold, but it isn't cheap (PAR-64). This is a price, not a run with other plunges; the runs themselves are given below. Its "Reopen if" asked for warm node installs, which the stack `c61db4b3b` has. Counted again there: 13 development files with trees of 1,000 nodes or more, 1 thread, default heuristics, zero gaps, seeds 0 and 1. Plunges of 10 nodes read 0.963 (0.775 to 1.197) in LP iterations and 0.627 in nodes. A plunge of one dive reads about 1.4 on seed 0, where pigeon-10 takes 34 times the LP iterations and stops at the limit.
- **Decision:** Killed. 100 is close to the best single value, and a choice per model does not carry over between seeds. Killed again. Plunges of 10 lost the selection to the rule of TREE-55, and that rule failed on fresh seeds.
- **Reopen if:** A rule tells in advance on which models a short plunge pays, and holds on seeds it was not chosen on. Cheaper queued nodes are no longer a reason.
- **Links:** [report](https://ampcode.com/artifacts/tree-size-oracle-findings-44b5520e-52e8-4241-b35c-695887ecf80b), [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231), [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4), [SCIP comparison](https://ampcode.com/threads/T-01a2a21b-55b5-7716-916d-cbb651c747bf)

### TREE-52 · Stop strong-branching trials that do not prune · Killed

- **Theme:** Tree size
- **Proposed by:** GPT-6.3 Astra (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored its runs from the raw logs
- **Mechanism:** Count, for each strong-branching trial, its LP iterations, bound gain and whether it cut off a child. After a run of expensive trials that prune nothing, stop testing until the incumbent improves. Root trials always run. TREE-13 changed the budget for the whole solve; this reacts inside it. Close to TREE-08.
- **Evidence:** Shadow count on `adf216d8f`, master's path, 19 long files, seeds 0-2, 8 threads deterministic (rescored by the coordinator from the raw logs). Rule, written first: with an incumbent, stop once at least 20 trials in a row pruned nothing and together cost at least 20 times the LP work of an average node; start again when the incumbent improves. The trials it would skip hold 1.91% of LP iterations, 1.34% without mc7, not counting trials that cut off a child or gave the branched child a better bound. Stopping at once whenever an incumbent exists reads 10.27% and 8.91%. Every trial below the root that cut off no child holds 10.76% and 9.23%, which bounds every rule that keeps root trials. Counting only trials with no objective gain at all, the rule reads 0.26%. Before the count, turning strong branching off on the six files where it looked wasteful, chosen on seed 73 with the optimum given, read 0.918 of the LP iterations on seed 71 with the optimum given, but 0.955 in ordinary search over ten files.
- **Decision:** Killed by its line, 12% and 10% without the best file. No threshold could pass it, so nothing was built. A third of strong branching's LP work is at the root, and below it the work is concentrated: neos-3703351-marne, mod011, mc7 and n7-3 lead. The count prices the trials themselves and not how the tree would change without them.
- **Reopen if:** Strong branching below the root becomes a clearly larger share of LP iterations than the 12.4% measured here, for example after node LPs get cheaper.
- **Links:** [build](https://ampcode.com/threads/T-01a29ce3-b068-70c4-b4bf-88fb3536fdf6), [thread](https://ampcode.com/threads/T-01a29c9e-f7ba-7724-af71-5aad29cda5eb), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66)

### TREE-53 · Prefer variables that stay fractional along the path · Parked

- **Theme:** Tree size
- **Proposed by:** GPT-6.3 Astra (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored its runs from the raw logs
- **Mechanism:** Favour a branching that also cuts off the LP points of the last one to three ancestors: multiply the branching score by one plus their number. It costs no extra LP solve. Also called: persistent fractionality, persistent splits, cloud branching without the cloud.
- **Evidence:** 8 threads, seed 71, 60 s, ten files that both arms solve: nodes 0.995, LP iterations 1.052, wall 1.038. It would change 27,928 of 119,330 decisions (worker's figure). It solved 12 files against 10, but on seed 72 one of the two timed out on both arms and the other took 1.142 times the LP iterations (worker's figures).
- **Decision:** Parked. It changes many decisions and shrinks no tree.
- **Reopen if:** Another score uses the ancestors' LP points and shows fewer nodes on fresh seeds. Branching on a cloud of optimal points of one LP was not tested here.
- **Links:** [thread](https://ampcode.com/threads/T-01a29c9e-f7ba-7724-af71-5aad29cda5eb), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66)

### TREE-54 · Always restart at the end of the first root · Killed

- **Theme:** Tree size
- **Proposed by:** Fable 5.2 (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the counts from the raw logs
- **Mechanism:** HiGHS restarts there only when a column became inactive. Restart anyway, so that presolve and probing see the cut rows as model rows. Close to TREE-27 to TREE-29.
- **Evidence:** 1 thread, optimum given, sub-MIPs and feasibility jump off, seeds 0-2. On the 7 of 17 files that had no such restart: nodes 0.975, LP iterations 1.044.
- **Decision:** Killed.
- **Reopen if:** Presolve gains a reduction that acts on cut rows.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29c9e-ea12-732c-92e4-0d342b528101), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66)

### TREE-55 · Stop a plunge at a node with a poor bound · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (oracle), from the split of the extra parallel work in PAR-47
- **Cross-examined by:** a worker (Opus 5.6) ran the screen on seeds 0-2; the coordinator (Opus 5.6) rescored its LP iterations and nodes from the raw logs
- **Mechanism:** With an incumbent, a node whose bound lies in the top quarter between the global lower bound and the cutoff goes back to the queue and is not dived on. The first node of a plunge is always worked on. Off in heuristics and sub-MIPs. Also called: PLQ, `PLQ=0.75`, plunge quotient; SCIP's `maxplungequot` is similar. TREE-51 limited plunges by length, for every node alike.
- **Evidence:** Probe on `6c6770cd0` with the node-LP kernel, 17 long files, seeds 0-2, zero gaps, 204 runs, all Optimal with equal optima. LP iterations with discarded work: 1.114 (0.994 to 1.247) at 1 thread and 1.229 (1.018 to 1.483) at 8 simulated workers; on seeds 1-2 alone 1.100 and 1.201. Without qiu, the worst file (3.81 at 8 workers), 1.080 and 1.145. Nodes fall to 0.630 and 0.718, but LP iterations a node rise to 1.77 and 1.71 times. LP iterations above the final optimum at 8 workers fall by 5% as a mean over files, from 0.420 to 0.398 of the 1-thread total, and those below it rise from 1.026 to 1.524. On par57 `8f304c60c`, which has warm installs on, 17 long files, 8 threads, seeds 0-3, a node from the queue still takes 7.0 times the LP iterations of a sibling and 15.4 times its counted work, and 56% of that work is cut rounds. So a distant node no longer starts cold, but it isn't cheap (PAR-64). This is a price, not a run with other plunges; the runs themselves are given below. Read again on the stack `c61db4b3b`, which starts queued nodes warm, with a trial that tests the child before its LP is solved (`plunge-trial` `a8e87cacb`; the first form solved that LP twice). It was the best of four arms on seeds 0 and 1, at 0.912 (0.772 to 1.079). On fresh seeds 2 to 7, 13 development files, 1 thread, zero gaps: LP iterations 1.052 (0.873 to 1.266), nodes 0.625 (0.457 to 0.855). rout 2.11 (1.20 to 3.73) and misc07 1.90 (1.23 to 2.93) are flagged. pigeon-10 stops at 300 s in both arms on two seeds; without it 1.056. Cut rounds take 2.4 times the LP iterations, and with the extra ones free the rule would still read 0.963 (0.807 to 1.148). The work up to the final solution rises from 0.53 to 0.69 of the stack's total, and the work after it stays at 0.47. SCIP's own setting, which dives only in the lowest quarter of the gap, read 1.123 (0.867 to 1.455) on seeds 0 and 1.
- **Decision:** Killed by its line: at most 0.93 at 1 thread and at 8 workers, and a third fewer LP iterations above the final optimum. No clean build was made. A node taken from the queue now leads to 14 nodes, against 54 at 1 thread and 36 at 8 workers, so more of the tree starts from a distant node with its own cut round; that is the likely reason for the dearer nodes. After the final incumbent is found, the top quarter holds nodes the proof needs, and putting them back only delays them. Killed again by its line, 0.85 at 1 thread. The part at 8 threads was registered to run only below 1.00, so it did not run.
- **Reopen if:** A rule tells in advance on which models it pays, and holds on seeds it was not chosen on. Used only on the files where seeds 0 and 1 liked it, it reads 1.07 on seeds 2 to 7.
- **Links:** [screen](https://ampcode.com/threads/T-01a29d63-ee73-76ed-923c-8f57207d4cac), [oracle](https://ampcode.com/threads/T-01a29af8-afd4-70f9-82d0-a64aa2462603), [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4), [SCIP comparison](https://ampcode.com/threads/T-01a2a21b-55b5-7716-916d-cbb651c747bf)

### TREE-56 · Prune a node whose LP strip has no integral point · Landed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6, from the missing answers of the node-LP kernel stack
- **Cross-examined by:** the coordinator (Opus 5.6) read the patch, rescored the unseen seeds from the raw rows and asked for the guard on the scaled error
- **Mechanism:** The LP of a node can be feasible arbitrarily far out along two integer columns without a bound, with no integer point there, such as 35 x + 20 y = 19. Strong branching then closes one side after the other and `HighsSearch::branch()` does not return. After 100 infeasible strong-branching LPs in one call, reduce their infeasibility proofs to those columns, scale to coprime integers, round, and prune the node when two proofs contradict each other. The LP closes the sides, not propagation, as was first reported. Also called: the stall in branch(), strip repair, endless strong branching.
- **Evidence:** Upstream 1.16.1 stalls too. Cases on master: `wide` models 3972213196941961806, 4916711996634411621 and 16127820699890137951, and 11297699875000808968 before `be25488c6`. Against `ecaaacf41`, 8 threads, 400 solves of the first two models: longest call 40.6 to 0.705 s, no wrong optimum. The 19 long files keep an identical path. An earlier version missed its line on calls of up to 6.73 s, because it compared proofs with different overall factors. A cap on rounds alone is not enough, since the node must be refuted.
- **Decision:** Landed as `cece0c955` after its lines and gates. It is a repair and claims no speedup. Long calls remain on one `wide` model at 1 thread: 3.0 and 4.6 s, against 11.1 and 7.2 s without it. The model of the unit test still loops at 2 threads, with about 47,000 closings in one call against 66,540; an earlier build was traced there, and its closing LPs stopped at the objective bound and left no usable proof.
- **Reopen if:** A call of `branch()` with over 100 closings takes more than 10 s, a strip needs three or more open columns or coefficients above 1000, the closing LPs stop at the objective bound and so leave no proof, or a wrong answer is traced to a pruned strip. The guard charges `epsilon` once for all dropped terms; counting them would close that.
- **Links:** [thread](https://ampcode.com/threads/T-01a29d75-fdc2-7026-887e-5d8b82dbafc9), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f)

### TREE-60 · Score branching candidates by pseudocost and tableau row together · Parked

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (branching worker), from TREE-47
- **Cross-examined by:** the coordinator (Opus 5.6) read the result and set the status; the runs were not repeated
- **Mechanism:** The expected gain of a side is the geometric mean of its pseudocost gain and the least cost of repairing the candidate's row of the simplex tableau, the row part capped at the open gap. It is used for reliable columns, for the order of the strong-branching tests and for the pick. Tests go best first and stop as in TREE-61. Unlike TREE-47 it keeps the pseudocost, ranks every candidate and was counted on whole trees. Also called: R1S1, `BP_ROW=1`, row score; L8 and L16 with rows for the best 8 or 16 candidates only.
- **Evidence:** Probe on the stack trial `7366ac873`, 8 threads, zero gaps, all Optimal with equal optima. Offline, 27 files, seed 1: the pick gets 0.475 of the best child gain, today's 0.325. Whole trees on fresh seeds 11-15, 27 files: **LP iterations 0.900 (0.836 to 0.969), but 0.995 (0.926 to 1.069) with the rows charged by CPU**, process CPU 1.015 (0.943 to 1.093), nodes 0.894 (0.709 to 1.128), strong branching 0.722; g200x740 1.309 (1.013 to 1.691). The price was changed from wall to CPU after 8 development files had been read, which favours it: by wall it reads 1.170. Rows computed and ignored need 1.110 times the CPU over 27 files, 1.38 on air04 and 1.53 on neos-3703351-marne. A cheaper row needs 1.24 and 1.43 on those two; on the second the triangular solves alone take 16% of the base's CPU. Rows for the best 16 candidates: 0.931 (0.837 to 1.036), 0.959 charged, seeds 1-2. **Buying rows only where they pay, counted on paper on 2026-12-26, no solve and no line:** on the same solves of seeds 11-15, rows only on the files where they are cheap leave at best 0.977 (0.921 to 1.036) with the rows charged, and 0.988 (0.927 to 1.054) in process CPU. That is the best of seven price limits, picked afterwards; the prices come from seed 1. On the 19 cheap files alone it is 0.967 (0.889 to 1.052). Within a solve, the fifth of the branching calls with the largest open gap holds 0.51 of the nodes below branchings, and the best possible fifth 0.66 (20 files, node logs of T-01a2a528). If a better choice saves the same share at every branching, rows bought by the gap would leave 0.954, and 0.924 if each file's own gain were known beforehand. That model is kind: the pick by rows gets 1.6 to 2.4 times today's share of the best child gain at nodes that need up to 30 more branchings like the best one, but only 1.10 (0.94 to 1.29) at those that need more (10 files, seed 1).
- **Decision:** Parked. The line was a charged ratio of at most 0.93 with the upper end below 1.00, and it was missed. The score saves LP work and its rows cost as much. The cheaper row missed its line of 1.15 a file, and the short lists missed 0.95 on seeds 1-2.
- **Reopen if:** A row becomes much cheaper: computed and ignored, rows need at most 1.04 of the CPU over the files above 3 s and at most 1.15 on each. The row itself has to be cheap at every node; a rule that buys fewer rows gives up the gain with the cost. Then fresh seeds, not 0-2 or 11-15. `btran` of the node-LP kernel updates `densB`, which picks its dense or sparse solve, so an extra row solve changes the path unless `densB` is restored. Do not prune with the row cost: it exceeded the true gain on 3 of 124,624 logged sides, unexplained.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a037-9725-754d-a1e5-557020b6583c), [spending count](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9) with `where.py`, `gapsplit.py` and `gate.py` in b2 `~/handout/ab25-rows/`, TREE-47, TREE-61

### TREE-61 · Test strong-branching candidates best first and stop when none can win · Active

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (branching worker)
- **Cross-examined by:** the coordinator (Opus 5.6) set the lines of the second test after the first had missed, compared ab67-40-100 with the option off at 8 threads, rescored the second reading from its 540 raw logs with a script of its own, and read the commit and the summaries of the gates
- **Mechanism:** Strong branching tests the candidate with the best expected gain first. It stops when no untested candidate would beat the best tested one, even at (1 + 1/sqrt(n + 1)) times its pseudocost gain, n being its samples on that side. TREE-14 stopped after 8 tests without a better one, whatever the others could still give. Option `mip_best_first_strong_branching`, off by default. Also called: S1, SKIP1, `BP_ORD=1 BP_SKIP=1`.
- **Evidence:** First reading, probe on the stack trial `7366ac873`, 8 threads, zero gaps, seeds 31-35, 26 files, 130 pairs, all Optimal with equal optima: LP iterations 0.955 (97.5% interval 0.884 to 1.032), 0.978 without qiu, strong branching 0.773 (0.674 to 0.887), nodes 0.985 (0.807 to 1.203), process CPU 0.960 (0.890 to 1.035). It missed the line for a build (at most 0.93, upper end below 1.00) and its author's line for a batch part (upper end below 1.00). Seeds 1-2, which chose it, read 0.931 (0.858 to 1.011). **Second reading, the option on `c61db4b3b`, seeds 41-50, 26 files, 260 pairs, all Optimal with equal optima: LP iterations 0.954 (95% interval 0.900 to 1.011), 0.976 (0.940 to 1.013) without qiu; process CPU 0.981 (0.930 to 1.036), 1.003 (0.971 to 1.035) without qiu.** Strong branching 0.770 (0.684 to 0.866), nodes 0.979 (0.888 to 1.079). LP iterations are lower on 17 of 26 files. mine-90-10 was flagged at 1.338 (1.057 to 1.693). On seeds 51-60, which decide alone, it reads 1.167 (0.943 to 1.444) and is not flagged again. Both sets together, for information, give 1.249 (1.079 to 1.447), worse on 15 of 20 seeds, so the change probably does more LP work on this file. With the option off the path is the one of `c61db4b3b` on 19 of 19 long files at 1 and at 8 threads. All seven gates have 0 failures with the option on, but only 4,873 of their 741,444 runs had more than one node, 11 of them at 8 threads, so they say little about branching. The option's unit test and the 24 allowed ctests pass on `bf138c4eb`.
- **Decision:** It meets the lines of a batch part, set by the coordinator before these seeds: means of LP iterations and process CPU below 1.00, no file flagged twice, all gates clean. It is a switch in the experiment of MEAS-17 and does not land alone. **The pass shows less LP work on average and does not yet show less time:** the intervals of LP iterations and of CPU both include 1, and without qiu the CPU is even. The first miss stands, and the two readings are not pooled. On the next 2x stack `b6376583` it is `f7ed024c3`, on top of the repairs of the small-win batch. With the option off it keeps their path there on 9 files at 8 threads and on 7 at 1. **In rule R7 on another base (`7d469ab7c`, the 26 of 28 files where it acts, seeds 801 to 808) LP iterations read 0.981 (0.930 to 1.034), and mine-90-10 is flagged again, at 1.31 (1.04 to 1.65).** On seeds 821 to 830, which decide alone, it reads 1.033 (0.800 to 1.332) and isn't flagged again. The counted critical path reads 0.974 (0.941 to 1.009) in rule R7d. **On together with six repairs it met the line of R9, 0.917 (0.832 to 1.010) in LP iterations on 29 files, where mine-90-10 reads 0.821.** **In rule R10 the same set, with this option on, reads 0.881 (0.816 to 0.951) in LP iterations on the 2x stack, on 19 long files and seeds 1301 to 1320, no file flagged (CUT-56).** **With the kernel off, as `master` has it, the nine commits of part B read 0.872 (0.813 to 0.934) on the same files at seeds 1501 to 1510 (rule R15).** The whole interval had to be below 1.00, so they stay together. They land only after a timed test with more parts. The gates used harness `bc08d6c`, which `c61db4b3b` itself had passed, and do not cover two faults of that head: those repaired by `1ee20d15c` (`wrong-self-inconsistent-749e7d69`) and `f266c7f26` (`wrong-false-optimal-1c1040a9`, `wrong-false-optimal-85f0b6e6`). `b41c75965` has both repairs. A batch that holds this change therefore needs its own gates, `tree` and `tree-t8` among them.
- **Reopen if:** Not applicable while active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a037-9725-754d-a1e5-557020b6583c), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), TREE-14, TREE-52, TREE-64, MEAS-17. PAR-55, which also changed strong branching, is killed, and the two were never run together

### TREE-62 · Take the cutoff of a start from the integral objective · Landed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (tree-size diagnosis)
- **Cross-examined by:** the coordinator (Opus 5.6) read the commit, repeated p0201 and read the path lines from the raw logs
- **Mechanism:** Check whether the objective is integral before a start solution is added, so that the start gets the cutoff of the next better step. An incumbent that is carried over a restart gets its limits again too, because presolve can make the objective integral or its step wider. MEAS-16 describes the fault. Upstream 1.16.1 has it. A user who hands over a good start feels it, and an ordinary search only after a restart. Also called: MIP start, `mip start cutoff`, `checkObjIntegrality`, `computeNewUpperLimit`.
- **Evidence:** On the model of the unit test, 14 columns and 3 rows, upstream 1.16.1 takes 1 node and 4 LP iterations alone, and 16 nodes and 204 LP iterations when it is given the optimum. The fork without the repair takes 20 and 262, with it 1 and 4. With the optimum given, the fault costs 2.23 times the LP iterations (1.29 to 3.88) on the 16 permitted files with an integral objective and a tree of more than 10 nodes (MEAS-16). **Path lines against `bf89766c0`, set by the coordinator before the runs, are met** (at most 1.02 in the mean, no file flagged, equal optima). At 1 thread, seed 0, all 19 long files keep their path. At 8 threads, seeds 1 to 5, LP iterations read 0.9999 (0.9997 to 1.0001) and no file is flagged. All 228 runs are Optimal. Six of the 114 pairs differ: mine-90-10 at seeds 1, 2, 4 and 5 (1.057, 0.973, 0.965 and 0.997), mine-166-5 at seed 5 (0.9993) and ran12x21 at seed 3 (one LP iteration). All six come from rounding, not from an integral objective. A restart moves the limits with the offset of the model, and setting them again lowers them by a rounding error: 6e-8 on mine-90-10, 5e-8 on mine-166-5 and 1e-13 in two sub-MIPs of ran12x21 that restart. If a difference within the feasibility tolerance is ignored, all six take the path of the base again. **The gain on `edge` is the same rounding.** The head of the next repair set, `ffc67fdae`, whose last commit is this one, misses 19.9 fewer limits per 10,000 pairs than `ba6844b28` (16.6 to 23.2 fewer, five seeds, the coordinator's reading). On 28,913 models drawn like those of `edge` (worker's count, 1 thread, `ba6844b28` with the pump repair and this one), 1,953 answers need the tolerances, and 2,018 if that difference is ignored. On 61 of the 66 that only the second build misses, its point costs exactly 1e-6 less than the other, as much as the limit asks of a better solution. So the last digit of the limit decides.
- **Decision:** Lines met, and landed as [`50d4ff859`](https://github.com/mark-lawrenson/HiGHS/commit/50d4ff85903bffda6489dcd9dfaa0e3cd9795142), the last commit of the next repair set. It is a correctness repair and claims no speedup. All seven gates and the paths of the set are clean.
- **Reopen if:** a start whose value is no multiple of the step gets a cutoff that loses a better point.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), MEAS-16

### TREE-63 · Offer the integral solution of a root separation round · Parked

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (stack thread), from the trace of the stored wrong answer `4946151d`
- **Cross-examined by:** the coordinator (Opus 5.6) set the lines before the build, read the patch, rescored line 3 from the raw rows and gave the waiver on line 1
- **Mechanism:** `evaluateRootLp` offers an integral LP solution as an incumbent only if it solved the LP itself. A root separation round solves the LP too, and nothing looked at its solution. The objective of that solution can exceed the upper limit by what the LP allows its bounds, and the root was then pruned without it. The change offers the solution of the last LP that the round solved. The root ends optimal on the same terms as in `evaluateRootLp`, and if the point is refused, the old flow goes on. A second version (tree-size diagnosis) offers the rounded point, solved again for the continuous columns, and only in the main MIP and where the root would be pruned although the solution is better than the incumbent. Also called: root offer, lost root point.
- **Evidence:** Commit `002d04b23` against `adb857943`. Line 1, `4946151d` ends at its optimum 27 at seeds 0 to 4 with presolve off: **missed as written, and waived for seeds 1 and 4 of this model only**. Seeds 0, 2 and 3 go from 28 to 27.0000072. Seeds 1 and 4 end at 23 before and after; the judge accepts that point and records `numerical.tolerance-gain` on both builds, so the change neither causes nor worsens it. Line 2, met by the worker's count: of 311,443 generated models (seed 0, 1 thread, half with presolve off) none goes from right to wrong and one is cured. Line 3, met: on the 19 long files at seed 0, all 19 keep their path at 8 threads and 17 at 1 thread. The other two at seeds 1 to 5, 8 threads, LP iterations: g200x740 1.0001 (0.9998 to 1.0004) and ran13x13 1.0000 (0.9998 to 1.0001), mean 1.0000 against a line of 1.02, none flagged, same optima. Line 4, offers in the main MIP: 7,767 on the generated models, with 7,668 new incumbents and 2 refused, and **none on the 19 long files**. Sub-MIPs of the long files made 37 offers with 31 new incumbents at 1 thread, and 30 with 25 at 8. LP time was not measured. **It loosens `edge`:** `30bd0d5df`, which adds it to the next repair set, misses 61.6 more limits per 10,000 pairs than the head before it (five fresh seeds, the coordinator's reading). It stores the LP point as it is. On 23,106 models drawn like those of `edge` (1 thread, worker's count), 153 answers need the tolerances with it and not without it, 20 the other way. In 152 of the 153 an integer column is up to 1e-6 off, and in the last one a bound is missed. 13 cost 1 to 6 less than the exact answer that `ba6844b28` gives. **Second version,** `5876c0ced` on `ba6844b28`: 28,908 such models have the nodes, LP iterations and misses of `ba6844b28`. `4946151d` ends at exactly 27 at seeds 0, 2 and 3. Of 60,000 models drawn near it, with the optimum known by enumeration, `ba6844b28` gets 83 wrong: 37 end above the optimum and 46 in a solve error. Both versions cure the same 28 of the 37 and harm none. The other nine still end one above the optimum. The second is exact on all 28 and needs the tolerances on no model that did not need them before, the first on 3,522. Its unit case, which asks for 27 + 1e-9, fails without it, and the 24 allowed ctests, `light` (9,886 cases) and two minutes of `edge` (15,421 cases) have no failure.
- **Decision:** The first version, `002d04b23`, left the next repair set because of `edge`. The second waits for a later set, and no thread works on it. Its paths on the 19 long files and `edge` on five fresh seeds are still to be run. The first made no offer in the main MIP of those files, so no change of path is expected. It is a repair and claims no speedup. Offering every integral solution as a rounded point was tried and is worse on `edge` than the first version, 147 against 70 more per 10,000 on 2,848 pairs: the LP for the continuous columns, which runs presolve, can leave a row missed by 1e-6. A point of the second version can miss a row in the same way.
- **Reopen if:** A root is pruned although its LP had an integral solution. One such case is not covered: an LP that stops at the upper limit before it has a solution. The waiver holds for no other model or seed.
- **Links:** [thread](https://ampcode.com/threads/T-01a29aa5-cefd-7630-9083-dae4a32af85b), [second version](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), TREE-56, PRE-11

### TREE-64 · Pseudocost samples: test only the side that lacks them, and count a branching once · Active

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (small-win batch)
- **Cross-examined by:** a reviewer of the same thread found that (a) needs the change that samples a free rounding once at a node, so the two are one switch
- **Mechanism:** (a) Strong branching tests both directions of a column as long as one of them has too few samples, also the one that has enough. Test only the other one. With it, a column that several LPs of a node round for free gets one sample of zero, not one from each. (b) A node that is evaluated again, because its own LP fixed a column, adds the same branching to the pseudocosts a second time. Count it once. Also called: one side with repeat, again.
- **Evidence:** Counts on 17 long files (8 threads, one seed): (a) 4.3% of the LP iterations test such a direction, and 2.2% of the samples are repeats; (b) 25% of the samples are second ones. **With 32 runs a file at 8 threads, LP iterations read (a) 0.976 (0.946 to 1.006) on 25 files and (b) 1.033 (1.004 to 1.064) on 28, no file flagged (rules R7 and R7d).** The counted critical path reads 0.983 (0.964 to 1.003) and 1.009 (0.994 to 1.024). **Six repairs and TREE-61 together read 0.917 (0.832 to 1.010) in LP iterations on 29 files and seeds that none of them had seen, no file flagged (rule R9).** Counted again without the repeats, by another thread that built (a) on its own (`2cdb9ea01` on par57 `8f304c60c`, option `mip_pscost_reliable_by_side`, not pushed; worker's figures), 17 long files, 8 threads: such tests are 0.049 and 0.046 of all LP iterations on seeds 0-1 and 2-3, and 0.019 and 0.021 without neos-3703351-marne, where they are 0.39, 0.68, 0.71 and 0.17 at seeds 0 to 3 and one side of one column is tested up to 366 times. What the rule saves for certain on seeds 2-3 is 0.013 without marne and 0.44 of marne. In 118 discovery solves (1 thread, 30 s) it is at least 0.05 in marne's family and two others, against a line of three others. With the option on, marne reads 0.844 and 0.325 in LP iterations at seeds 0 and 1 with the same optimum, and noswot at 1 thread, seed 0, 1.026. No other file was run with it on.
- **Decision:** (a) `2ed3ca284` on `9f283100e` and (b) `9e91d2188` met their count lines (1% and 3%). In R7 the line was LP iterations below 1.00 with no file flagged. (b) missed it and is out. (a) met it and, with the others, the line of R9. On the next 2x stack it is `ca912caf2` and `9fb7cfb9a`. **On that stack the set reads 0.881 (0.816 to 0.951) in LP iterations, on 19 long files and seeds 1301 to 1320, no file flagged (rule R10, see CUT-56).** **With the kernel off, as `master` has it, the nine commits of part B read 0.872 (0.813 to 0.934) on the same files at seeds 1501 to 1510 (rule R15).** The whole interval had to be below 1.00, so they stay together. They land only after a timed test with more parts. No speedup of the set is claimed. The repeats alone missed their line of 5%. The second build gets no run of its own, because `2ed3ca284` holds the same condition.
- **Reopen if:** Not applicable while active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), TREE-08, TREE-13, TREE-61, [node selection thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4)

### TREE-65 · Keep the pseudocosts of a sub-MIP that restarts · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (small-win batch)
- **Cross-examined by:** a reviewer of the same thread (Opus 5.6) read the code and found no wrong answer, no race and no dependence on timing
- **Mechanism:** A restart caps the samples of each pseudocost at `mip_pscost_minreliable`. Sub-MIPs run with 0 there, so a sub-MIP that restarts sets all its counts to 0, which means unknown.
- **Evidence:** On 17 long files (8 threads, one seed) 0.1% of the LP iterations in sub-MIPs come after such a restart, all of them on g200x740.
- **Decision:** Killed at the count: the line was 5%. `6f512b02c` is one line and works.
- **Reopen if:** Sub-MIPs restart more often.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46), TREE-50

### TREE-66 · Count an integer column once in the restart rate · Parked

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (restart audit of the node selection thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the raw logs of 8 of the 17 files, both seeds: only neos-3703351-marne has a substitution at a check
- **Mechanism:** `HighsMipSolverData::percentageInactiveIntegers` takes all substitutions of the clique table off the integer columns that are left. A substituted column that is fixed later has already left that list, so it counts as inactive twice and the rate reads too high. The rate decides the restarts after the first root LP, in the root's cut loop and at the end of the root, and it scales the votes on a restart in the tree. The repair takes off only the substitutions whose column isn't fixed. Also called: double count.
- **Evidence:** A count on today's path, no gain (worker's figures): par57 `8f304c60c` with a log of every check (`b05c131db`, not pushed), 17 long files with uccase8 and air04 among them, 8 threads, seeds 0-1, 34 solves with the nodes, LP iterations and objective of the runs without that log. **A decision differs on 0 files, against a line of 3**, in 1,360 checks in the root, 1,724 in sub-MIPs and 4,544 votes in the tree. Only neos-3703351-marne has substitutions at a check: at most 4, at most 2 of them fixed, so the rate is at most 0.18 points too high. Its nearest case reads 2.79% where 2.70% is right, against a limit of 2.5%. As a control, the 50 corpus files at 1 thread, seed 0: 5 of them count a column twice, the rate is at most 2.1 points too high, and no restart differs.
- **Decision:** Missed its line, so it gets no path runs. The repair is one line and hasn't been built.
- **Reopen if:** A model turns up where it moves a restart, or another change edits this function and can take the repair along.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-fb70-7086-88dc-ac83375e7da4), TREE-10, PAR-59, PAR-64

### TREE-67 · Root and search settings chosen by model structure · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (root tuning), from the owner's request for structure-driven tuning of the first phase
- **Cross-examined by:** the coordinator (Opus 5.6) scored the raw rows of the repeat with its own script, found that the worker's script did not follow the registered text, and repeats the "first" figures of the repeat, the dense repeat, the wider rule and the correlations
- **Mechanism:** HiGHS uses the same cut rounds, separators, heuristic effort and reliability threshold on every model. Read 13 classes from the presolved model and the first root (pure binary, mostly continuous, fixed charge, dense, degenerate and others) and change a setting only in the class where it pays. Close to CUT-09, TREE-05, TREE-07, TREE-08. Also called: settings screen, `nopath`, `sb2`, PLAN.md.
- **Evidence:** PLAN.md charges an unfinished run up to the first time it reaches the larger of the two final gaps ("first"). The script charged the run with the larger gap all of its work ("total"). The first two leads were chosen and repeated by "total", the dense one by "first". Every figure below names its rule. The screen: 118 discovery files, 89 families, seeds 0 and 1, 1 thread, 30 s, LP iterations, nine settings by 13 classes, 108 pairs tested. By "total" two leads: path separator off on pure-binary models 0.883 (0.768 to 1.015), and `mip_pscost_minreliable` 2 on mostly continuous models 0.886 (0.804 to 0.977). By "first" also two, and not the same: path separator off on pure-binary models 0.884 (0.770 to 1.014), elsewhere 1.430, raw p 0.0010, corrected p 0.131; and path separator off on dense models 0.877 (0.701 to 1.098), elsewhere 1.342, raw p 0.0096, corrected p 0.615. No setting helps everywhere by either. The repeat: Seeds 3 and 4, each setting in its class only, 244 runs (REPEAT.md, sha256 c39d8651). Path separator off on pure-binary models: "total" 1.097 (97.5% interval 0.857 to 1.403), "first" 1.124 (0.891 to 1.418), 25 families, solved 13 to 13. `minreliable` 2 on mostly continuous models: "total" 0.963 (0.814 to 1.138), "first" 0.919 (0.826 to 1.021), 24 families, solved 10 to 11. No optimum disagrees. The dense repeat: Path separator off on dense models, seeds 3 and 4, 21 files in 15 families (DENSE.md, sha256 40057fed, hashed before its 36 new runs): "first" 1.291 (98.33% interval 0.817 to 2.041), "total" 1.235 (0.741 to 2.058), solved 11 to 10, no optimum disagrees. 11 of the families had been read at these seeds before the registration, at 1.001. The four new ones read 2.595 (95% interval 0.673 to 10.010). swath reads 8.45 and is slower in all four of its pairs; without it the class reads 1.129 (95% interval 0.891 to 1.430). The wider rule: "No continuous column after presolve" adds 18 files with general integers (ADDED18.md, sha256 c9ae2dfa). Seeds 3 and 4: "total" 1.112 (95% interval 0.780 to 1.585), "first" 1.363 (0.829 to 2.241). All 44 files of the rule: "total" 1.102 (0.924 to 1.315), "first" 1.205 (0.979 to 1.483). Not registered: By "first", a family's ratio carries over from seeds 0 and 1 to seeds 3 and 4: correlation 0.47 (0.18 to 0.68, 39 families) for the path separator and 0.52 (0.15 to 0.76, 24 families) for `minreliable` 2. By "total" they are -0.02 and 0.36. So files do seem to differ in what they prefer, and the classes don't tell which. **Without toll-like, banned since 2026-12-25, by "first":** path separator off on pure-binary models reads 0.867 (0.755 to 0.996) in the screen, corrected p 0.084, and 1.130 (97.5% interval 0.886 to 1.440) in the repeat. On dense models the screen keeps 0.877, but its raw p goes from 0.0096 to 0.0100, so it wouldn't have been a lead; its repeat had no banned file. No setting helps everywhere.
- **Decision:** Killed. None of the three leads met the line by either rule: at most 0.92 with the interval below 1, at 97.5% for the first two and 98.33% for the dense one. The intervals are wide: a gain of 10% in a class is not excluded, only not shown.
- **Reopen if:** A per-file choice of setting holds on fresh seeds in longer runs (step 1 of TREE-05 at 8 threads tests this for node cuts), and a signal fixed in advance picks it on files that did not suggest the signal.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a037-a0cf-73f0-b254-a2fb82295ede), CUT-09, TREE-05, TREE-07, TREE-08

### TREE-68 · Bound a node by adding up Gomory rows · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (SCIP comparison)
- **Cross-examined by:** a second reader derived the validity conditions and checked them on 194 random tableaux in exact fractions
- **Mechanism:** After a node's LP, build the Gomory rows of its fractional basic columns and climb in their multipliers from the LP's dual solution. The sum is a valid bound without a simplex iteration. If it passes the cutoff, the node closes before strong branching. Also called: additive bounding, one-row penalties, count A.
- **Evidence:** Counted on 14 development files, seed 0, 12 of them with 200 branched nodes or more. All rows, until nothing moves, save 2.4% of LP iterations pooled (0.0 to 6.3) before the rows are paid for. Five rows save 0.6%, and -5.0% after paying half an iteration a row. No bound was wrong.
- **Decision:** Killed. The line was 20% with all rows and 10% net with five. The nodes it closes are the last level of the tree.
- **Reopen if:** A bound from the node's own basis closes nodes with large subtrees, not only leaves.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a21b-55b5-7716-916d-cbb651c747bf), [report](https://ampcode.com/artifacts/scip-comparison-report-d7fdfb4e-08b3-4ee4-ac05-70708024c0ab), TREE-35, TREE-36, TREE-37, TREE-47, CUT-35

### TREE-69 · Close several strong-branching sides before the next LP · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (SCIP comparison), from SCIP's `branch_relpscost.c`
- **Cross-examined by:** none recorded
- **Mechanism:** SCIP collects up to five bound changes from closed strong-branching sides at one LP point, then propagates and solves again. HiGHS moves to the other child and solves after the first. Also called: maxbdchgs, count C.
- **Evidence:** LP iterations spent on solving a node again inside `branch()`: 2.4%, mean of 12 files, 8.7% at most. That is the ceiling.
- **Decision:** Killed. Under 3% it is no small win either. The line was written after two of the 12 files had been seen.
- **Reopen if:** Strong branching closes several sides at one node much more often than on these files.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a21b-55b5-7716-916d-cbb651c747bf), [report](https://ampcode.com/artifacts/scip-comparison-report-d7fdfb4e-08b3-4ee4-ac05-70708024c0ab), TREE-03, TREE-44, TREE-52

### TREE-70 · Return to the cut loop after root strong branching fixes a column · Unexplored

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (SCIP comparison), from SCIP's `solve.c`
- **Cross-examined by:** none recorded
- **Mechanism:** SCIP gives the root one more cut round, and the restart test, for every five columns that strong branching fixes there. HiGHS solves the LP only. Above one thread both children at depth 1 get a cut loop on the new bounds, which takes most of the gain.
- **Evidence:** By reading only. On 13 logs a side closed at the root on 5 files, and moved the bound by at most 7.3% of the gap left.
- **Decision:** Not counted. Estimate 0.99 to 1.02.
- **Reopen if:** At least 4 of the 69 development files fix 2.5% of their integers there on two of three seeds.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a21b-55b5-7716-916d-cbb651c747bf), [report](https://ampcode.com/artifacts/scip-comparison-report-d7fdfb4e-08b3-4ee4-ac05-70708024c0ab), TREE-28, TREE-54, CUT-01, PRE-25

### TREE-72 · Putting back the open nodes of a deep dive ignores the time limit · Parked

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (dual-bound thread), found as a run that did not stop
- **Cross-examined by:** the coordinator (Opus 5.6) read the "Timing" lines of the runs itself. Its first guess, a run of nodes that close without an LP, was tested and does not hold.
- **Mechanism:** When a dive ends, `HighsSearch::stashOpenNodes` puts its open nodes back into the queue one by one. Each costs up to three calls of `HighsDomain::propagate` and one walk over the whole stack of bound changes (`getReducedDomainChangeStack`), and nothing in that loop looks at the clock. With one thread a dive may hold 10,000 nodes (`maxNodesPerWorkerLim`), with several threads 100 (`kMaxNodesPerWorker`). `propagate` itself has no limit on slow progress: integer columns with a wide range in a cycle of big-M rows move by a few units a pass until their bounds cross. Also called: the railway hang, 520-0.
- **Evidence:** railway_8_1_0 with its 618 times declared integer and bounded by 4,348 (arm I of 520-4), optimum given, heuristics and tree restarts off, limit 60 s, seeds 0 to 9. "Timing" in seconds at 1 thread:

  | build | past 62 s | seeds 0 to 9 |
  |---|---|---|
  | upstream 1.16.1 | 7 of 10 | 174.9, 199.5, 114.0, 201.0, 60.0, 60.4, 152.0, 281.8, 117.0, 60.0 |
  | `ba6844b28` | 5 of 10 | 199.5, 60.0, 60.0, 69.7, 60.0, 61.2, 193.7, 131.1, 235.4, 60.0 |
  | `bc67fbff2` | 8 of 10 | 117.6, 68.2, 176.4, 201.3, 258.7, 60.0, 166.7, 114.2, 60.0, 65.1 |
  | `cd74be790` | 6 of 10 | 60.0, killed at 400, 258.2, 60.8, 92.2, 60.2, 61.5, 117.8, 63.8, 129.7 |

  At 8 threads, seeds 0 to 3, the first three builds end between 60.0 and 60.6 s, but for one run of `ba6844b28` at 62.9 s. Read with a debugger in two runs of `bc67fbff2`, 7 s apart: no node and no LP iteration is added, while the open nodes on the stack fall from 4,911 to 4,535 to 4,153 and from 7,741 to 7,479 to 7,167, about 40 to 55 a second, over a stack of about 300,000 bound changes. One call of `propagate` in `cd74be790` changed 452 bounds 128,726 times. **Reach:** none on unchanged models so far. In 265 runs of 53 unchanged permitted models the worst was 7.3 s past its limit (uccase8, at the root, another cause). Of the models changed for 520-4, railway_8_1_0 ran over on five seeds of five and berlin_5_8_0 on one.
- **Decision:** Parked. The fault is upstream's, it costs time and no answer, and no permitted model shows it as it is. Proposed repair, not built: once time is up, an open node goes back with the bound it has, without `propagate`. That bound stays valid.
- **Reopen if:** An unchanged permitted model ends well past its limit for this reason, or a repair joins a later set.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a317-02fa-7364-8192-72beef1a01f9), PRE-39

### TREE-73 · Propagate the dual bound through the objective row · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (tree-size diagnosis), from SCIP's `prop_pseudoobj.c`
- **Cross-examined by:** none; the figures are the worker's, not rescored
- **Mechanism:** Every solution costs at least the dual bound. SCIP propagates that row (`propagateLowerbound`), so a better bound tightens the columns that carry the cost, and the cuts of the next round start from tighter bounds. HiGHS propagates the objective only against the cutoff. The prototype gives the root's cut loop the row with a margin of half the feasibility tolerance and goes on as long as the bound moves. CUT-59 cuts from the same row on its cutoff side. Also called: `TP_DUALZ`, dual bound feedback, bound on the objective column.
- **Evidence:** Prototype on the stack `c61db4b3b`, 1 thread, not pushed. It was found by tracing one file on which SCIP's root bound is far ahead: with SCIP's whole pseudo-objective propagator off, SCIP loses about two thirds of its lead there (one run each). Root alone on 27 permitted files, seed 0: the root bound rises on 4, by 14 to 51 points of the gap, and in all four a single column carries the whole cost. Full solves on two of the four, with the same margin: LP iterations 0.81 of the base at seed 0 on one; 0.90 and 1.44 at seeds 0 and 1 on the other. With the tolerance scaled by the bound as margin they read 0.78, 0.88 and 1.40. Counted without a solver, with the best known value in place of the bound, which is the most it can ever be: a column tightens by 1% or more, or gets a finite bound, on 33 of 133 pool files and on 5 of 64 development files. **Without rococoC11-011100, banned since 2026-12-25,** the root bound rises on 4 of 26 files, and a column tightens on 32 of 130 pool files. Two more of the four newly banned names were in that pool, and no column of theirs tightens.
- **Decision:** Killed on reach. It had no registered line. The root bound moves on 4 of 27 files and the gain in a full solve isn't sure on either of the two that were tried.
- **Reopen if:** A set of permitted files turns up in which one column carries the cost and cuts move the root bound, or CUT-59 is built, which needs the same row.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), CUT-59, CON-29, TREE-45

### TREE-74 · A rejected solution makes an infeasible MIP end as optimal · Landed

- **Theme:** Tree size
- **Proposed by:** the coordinator (Opus 5.6), after `edge` failed on a repair set; Opus 5.6 (tree-size diagnosis) traced and repaired it
- **Cross-examined by:** the coordinator read `bb676bc3b`, found no fault and got the same `edge` figures from the raw logs
- **Mechanism:** While HiGHS has no feasible solution, it keeps the last one that it rejected for missing a tolerance. `solution_objective_` is finite then, and `upper_bound` is not. When presolve at a restart finds the MIP infeasible, `performRestart` took the finite `solution_objective_` for a feasible solution in hand and turned "Infeasible" into "Optimal". If the saved solution misses only integrality, the run ends "Optimal" with an infinite primal bound and no usable solution. If it misses a row or a bound, the final check turns that into "Solve error". The repair drops those lines, because `cleanupSolve` checks the three violations before it says "Optimal". Three more places made the same mistake: `objective_target` stopped a solve at a rejected solution, an unbounded root LP was reported as "Unbounded" although the MIP may be infeasible, and so was an unbounded node. Upstream 1.16.1 has the first three. The test at an unbounded node came with the fork's own `3bdad90f9`. New code should ask `upper_bound` or the three violations whether a feasible solution exists, never `solution_objective_` or `solution_`. Also called: `wrong-self-inconsistent-1ce2dfc5`, false optimal, primal bound inf, saved infeasible solution, `mip-saved-solution-not-feasible`.
- **Evidence:** The pump repair of HEUR-41 brought it to light: with it, a 13-column model ends "Optimal" without a usable solution at 3 of 61 seeds. At each of the three, presolve at the second restart says infeasible, and the saved solution misses integrality by 1.00000000014e-6 where 1e-6 is allowed. The right answer is infeasible: in exact arithmetic none of the 1,944 integer points is feasible. **The pump repair is not the cause.** On 3,000 models drawn near that one, 10 seeds each, 1 thread, `ba6844b28` ends 63 of 30,000 solves "Optimal" at a rejected solution. Upstream 1.16.1 does so in 11 of 5,000, on the first 500 of these models, and `ba6844b28` in 9 of the same 5,000. All 58 models concerned are infeasible in exact arithmetic. With the repair none of the 30,000 solves does so: those 63 end "Infeasible" and the other counts stay. The other form shows on planted models: 76 of 5,871 solves end in "Solve error" on `ba6844b28`, and with the repair all 76 end "Infeasible". On one planted model the restart, the target and the unbounded root each give a wrong status at 40 of 40 seeds, on `ba6844b28` and on upstream, and at no seed with the repair. No model is known that reaches an unbounded node with a rejected solution. The repair keeps every path: status, bounds, nodes and LP iterations are those of `ba6844b28` on the 50 files of `corpus`, at 1 thread (seed 0) and at 8 threads (seed 1), two of them under a node limit. On `edge`, five fresh seeds, it has 0 failures and misses 1.1 (-5.7 to 8.0) more limits per 10,000 pairs than `ba6844b28`. With the whole third set 30,000 solves of 3,000 models drawn near it end without a wrong answer. All but the `edge` figures are the workers' counts.
- **Decision:** A correctness repair; no speedup is claimed. It landed in the third set of repairs ([thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c)) as [`dbceab049`](https://github.com/mark-lawrenson/HiGHS/commit/dbceab049fba55ccc6a15e281ce1261d5f7b43e1), which holds the `performRestart` part and the unit case. That set repairs the other three places in its own form, which tests the three violations (`86e773e70`). It also ends a restart as "Solve error" if its presolve empties the model and the solution that this gives is rejected (`48c20aa6a`); before, the bound of that solution was claimed. The unit case hands its solution over once. The set solves such a MIP again without presolve, and there the same solution is feasible within the tolerances. `bb676bc3b` on `ba6844b28` repairs all four places and isn't pushed.
- **Reopen if:** a run ends "Optimal" with an infinite primal bound, or a model reaches an unbounded node with a rejected solution.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b3-dd37-77ab-8335-4158964d542c), [coordinator](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), PRE-11, HEUR-41

### TREE-75 · Restart the root less often, or more often · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (root-to-proof thread)
- **Cross-examined by:** the coordinator (Opus 5.6) asked before the first run for a limit on the 19 long files, for the default beside any confirming run, and for hashes of everything the reading uses, and scored the path again from the raw rows with the same figures. A second Opus 5.6 thread counted the fewer restarts again on fresh seeds and 60 new files
- **Mechanism:** HiGHS restarts the root when 10% of the integer columns have become inactive, and at the end of the root at 2.5%, the first time at any. Other thresholds, by options alone. Fewer restarts: 20%, 10% and never at just any. More: 5% and 1%. Also called: arms `p1` and `p2`, root restart policy, fixing rate.
- **Evidence:** 135 permitted files, 8 threads, seeds 0 to 2, counted critical path over the default of `8295a31e6`. The 79 files that restart were run, and the others count as unchanged. **Fewer restarts read 0.959 (0.926 to 0.990), and 0.967 without pigeon-08**, with 0.957, 0.958 and 0.961 at the three seeds. That meets the registered line for a part of a batch: at most 0.98, the interval below 1, no group above 1.02 and no more unsolved runs (18 against 23). The tree pays for it. LP iterations read 1.033 (0.960 to 1.134) and nodes 1.220 (1.048 to 1.470), on the long files 1.182 and 2.122. neos-3703351-marne and neos-3761878-oglio close at one node by default. Without the restarts they take 4,203 to 9,698 nodes and about six times the LP iterations. On the long files the path reads 1.013. More restarts read 1.009 (0.988 to 1.030). *After the reading, on the same runs (STR-11):* fewer restarts only where a solution is known when the two paths part would read 0.958 (0.928 to 0.986) of the path and 0.969 (0.923 to 1.017) of the LP iterations over the 135 files. It spares neos-3703351-marne and neos-3761878-oglio, which have no solution yet at that point. But the 19 long files read 1.000 (0.970 to 1.029), and neos-3046601-motu and drayage-25-27 are slower at all three seeds, at 1.57 and 1.66. **Counted again as a fixed default (`RULE-root-phase.md`), on `0d5764a07` with STR-11's telemetry, node LP kernel on, 151 files, 8 threads, seeds 2301, 2302 and 2304:** fewer restarts read 0.990 (98.3%: 0.953 to 1.029) of the path and 1.043 (0.974 to 1.117) of the LP iterations. The 40 files seen before read 0.934, the 60 new ones 1.042. With half the root cut budget (CUT-69) as well: 0.967 (0.914 to 1.023), 1.029 on the new files, 1.057 of the LP iterations. Slower at every seed: neos-826650 3.44, neos-691058 3.29 (10.1 with the half budget), bab5 1.42 and neos-3762025-ognon 1.40. On ten fresh seeds neos-3703351-marne takes 0.91 (0.79 to 1.04) of the path and 3.77 (2.41 to 5.90) times the LP iterations, and neos-3046601-motu 1.28 (1.21 to 1.35) of the path. Unfinished runs: 5 in each arm.
- **Decision:** Killed as a fixed default, alone and with half the root cut budget: both miss the lines on the path, the new files, the groups and the LP iterations, so neither was timed. This sinks the fixed setting and not a rule that picks the models. More restarts gained nothing.
- **Reopen if:** Something known before the restart tells files like neos-3703351-marne, where it saves the tree, from those where it only repeats the root.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a480-4bd0-74c6-a109-7fdfcd5d7a40), [diagnosis](https://ampcode.com/artifacts/root-to-proof-diagnosis-43b4ddde-a468-4fd7-8aa1-1c43cce551b5), TREE-10, TREE-28, TREE-54, PAR-39, CUT-69, [second count](https://ampcode.com/threads/T-01a2aac0-80c4-76f1-8e72-65f95648635a), STR-11

### TREE-77 · Close a node with one split over several columns · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (thread on multi-column splits), for the HiGHS Research Space
- **Cross-examined by:** the coordinator (Opus 5.6) read the rule and scripts before the run and asked for four repairs, so that a missing answer can't cause a verdict; the worker scored the raw rows again with a second reader that shares no code: the same verdicts and figures
- **Mechanism:** Branch a node on πx ≤ k or πx ≥ k + 1, where π covers several integer columns, general integers too. If both sides close, the whole subtree goes. The split is a row of its two child LPs only, which is the form that TREE-25 asks for. The candidates are pairs of columns with coefficients 1 and -1, and Gomory splits of one tableau row or of the sum or difference of two. Also called: count B, `RULE-B.md`, `closers.py`, `multicut/probe`, S2, SG, `net5`, job `610-1`, general disjunctions, multi-column splits.
- **Evidence:** A count on finished trees, nothing was built. `1eedadfab`, a log on `c299d50cc`, 1 thread, seed 1, optimum given, heuristics off, at most 20,000 nodes or 300 s. 38 of 54 hard permitted files are read, up to 40 nodes each, 1,456 in all. The figure is the LP iterations of the solve that are left, over the same figure for the best split on one column. **If the solver knew the right node and split and paid only for its two LPs, 0.934 (0.882 to 0.977) would be left, and 0.933 (0.875 to 0.980) on the 35 files whose trees ended. Trying the five best candidates at every node leaves 2.080 (1.729 to 2.509).** Leaving out the 3 nodes with an LP that gave no answer changes nothing, and no clock stopped a test on a split. *Not registered:* three files carry the gain, n2seq36f (0.48), neos-574665 (0.57) and neos-555884 (0.60). The other 35 read 0.978 (0.966 to 0.989). On neos-574665 and neos-555884 the splits that close higher than one column does nearly all use general integers, 34 of 36. Five candidates read below 0.90 on neos-555884 alone (0.68).
- **Decision:** Killed by its line: the ceiling is 0.90 or more over all files and over the ended ones, in both readings. The kill holds only for splits among the tried candidates that close a node alone. It says nothing about many weak splits together, such as a cut loop, or about branching on a split whose sides stay open and close further down. *Departure from a rule:* count A read PAR-64's node logs (17 long files): if half of the root's gap closed for free, 0.640 of the tree's LP iterations would be left at 8 threads and 0.576 at 1. `RULE-A.md` says that below 0.70 a root closure over general and two-column splits earns its own count. None was asked for, and the coordinator agreed. CUT-66 gave the best closure over one binary away for free, and LP iterations rose to 1.317. Four files, air04, noswot, mine-166-5 and mc7, carry much of the 0.640.
- **Reopen if:** Something known before the LPs are solved picks out files like n2seq36f, neos-574665 and neos-555884, and permitted files from two more families behave like them. Or another source of splits than the tableau closes nodes higher up.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a6ed-c372-76e3-aec1-6bf124b2a946), TREE-25, TREE-68, CUT-17, CUT-66, PRE-42

### TREE-76 · Start the tree again from its root with all it has learnt · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (8-thread coordinator thread), for the Space's request of 2026-12-24
- **Cross-examined by:** nobody outside the thread yet. Its own check with heuristics off found the wrong answers
- **Mechanism:** At the first sync at which the tree has 100 nodes, drop it and start again from the root. Pseudocosts, conflict scores, conflicts, cuts, global bounds and the incumbent stay. PAR-26 and PAR-02 ask for such a start, built with all workers busy. No presolve and no new root, unlike TREE-10, TREE-27 to TREE-29 and TREE-54. Also called: `SCOUT`, `SCOUT=100`, informed root, arm again, `fad43d21f`.
- **Evidence:** **The switch cuts off optimal solutions of models with symmetry, and nothing in the log shows it.** On qiu with heuristics off it ends "Optimal" at 95.19 at all three seeds, and the optimum is -132.87. On 30 random circulant covering models it is wrong 29 times when the first tree is dropped at the first sync with 3 nodes, never with 10 and once with 30. On 38 such models whose costs break the symmetry it is never wrong. It carried over the bounds of the first tree and also the symmetry group found before that tree. The bounds may hold only for one of several equivalent solutions, and the group then cuts that one off. That is read from the code, not proven. A restart of HiGHS clears the symmetries and detects them again on the reduced model. So the first reading on all 16 long files, 0.889 (0.725 to 1.090) of the counted critical path, is void. On the ten of them where HiGHS uses no symmetry the path reads 1.024 (0.946 to 1.108) and LP iterations 0.987 (0.899 to 1.083). Without the dropped tree the path of these ten would be 0.686 (0.562 to 0.838). The split was made after the reading. 8 threads on `8295a31e6`, zero gaps, seeds 5901 to 5903.
- **Decision:** Killed. The line was 0.93 of the path. A cheaper first tree was the way that the rule left open, and PAR-70 has counted one: 0.911, killed. No other node count was run. The switch must not go into any build.
- **Reopen if:** Symmetry is detected again before the second tree, so that the answers above come out right, and either the first tree costs at most a tenth of the path or files with symmetry read at most 0.90 on fresh seeds.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a528-d80b-7147-ac03-73c78a720d29), PAR-02, PAR-12, PAR-26, PAR-70, TREE-10, TREE-54

### TREE-78 · Prune a node when other values of its fixed columns are cheaper and use no more of any row · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (thread on ideas outside the node LP kernel), for the Space's request of 2026-12-24
- **Cross-examined by:** the coordinator (Opus 5.6) read the brief and set the status; it hasn't read the probe's raw output
- **Mechanism:** Solve a small MIP over the columns that are fixed at a node, for values that cost strictly less and leave every row at least as much room. If there are any, no optimal solution lies below the node. A row that the free columns can't break is passed over. A second form also breaks ties, by one random order. Also called: dominated nodes, pruning moves, node dominance, Fischetti and Salvagnin, `dominance.py`.
- **Evidence:** No HiGHS code and no corpus file. A plain branch and bound on small generated models, with the optimum given and without cuts. The strict form leaves **0.993 of the nodes** as the mean of six families, over 32 trees of 20 nodes or more; the lowest family reads 0.922. With ties broken and larger loading and assignment models it leaves 0.970 over 23 trees, and 0.672 on the best tree, of 61 nodes. The test agrees with enumeration on 1,000 models in its last form.
- **Decision:** Killed before a count on real files, by a probe that wasn't registered. The models were small, generated and without cuts, so this says little about large models. It says that the effect isn't common enough to build for on what we have.
- **Reopen if:** The PRE-46 trees, solved again with their saved binary to get the node boxes back, leave at most 0.90 of the LP iterations with the test free of charge, on at least three files from different contributors.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-1b40-74dc-8055-ba4a4dc6430f), PRE-37, PRE-46, TREE-36, TREE-37, TREE-38, HEUR-19

### TREE-79 · Remember strong-branching results along the path · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (Path A thread)
- **Cross-examined by:** the coordinator (Opus 5.6) counted the raw logs again with a script of its own: the same figures. A subagent that searched the literature proposed the split that killed it
- **Mechanism:** Test the 8 best columns at every node, as in TREE-13's pilot, but keep each result for the nodes near it on the path and test a column again only when its last trial is several branchings away. TREE-20 credits ancestors in the pseudocosts, and TREE-44 reuses the LP of the chosen child. Also called: trial memory, `PM_MODE`, `PM_AGE`, `RULE-trialmem.md`.
- **Evidence:** A remembered score keeps the choice of a column, but not a side that the trial closed. So the first count ran all trials and ignored what they closed. `a4c26e36e` with the node LP kernel on, 1 thread, seed 0, optimum given, heuristics off, zero gaps, seven permitted files, LP iterations without those of the trials. **With the closed sides used 0.655 (0.441 to 0.972) is left, and with them ignored 0.892 (0.565 to 1.407), or 1.012 without drayage-25-27.** With the trials charged the first reads 1.481 (0.868 to 2.527), and 0.936 (0.549 to 1.594) of the CPU seconds. neos18 is worse in both arms, at 1.45 and 2.17 without the trials. Before the split, on the development file ran13x13, the memory itself read 1.13 to 1.29 with ages of 1 to 30 branchings, and 1.24 with none.
- **Decision:** Killed by its line, 0.75 without the trials, set before the count and after 13 runs on two development files. Most of what trials at every node save comes from the sides they close, and memory can't keep those. The two arms with memory were stopped and not read on the seven files. One seed and wide intervals: this shows no saving to pay for a memory with, and doesn't show that there is none.
- **Reopen if:** On other files and three seeds, trials at every node whose closed sides are ignored leave at most 0.75 of the other LP iterations.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aa32-beb4-77e7-b84a-c8ad08d2e9e9), TREE-13, TREE-20, TREE-44, TREE-52, TREE-61

### TREE-80 · Test the side that will probably close before choosing the branching column · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (Path A thread), from the split of the trial-memory count
- **Cross-examined by:** the coordinator (Opus 5.6) counted the raw logs again with a script of its own: the same figures
- **Mechanism:** With an incumbent, a side of a fractional column whose pseudocost gain is at least twice the gap to the cutoff gets a trial before the ordinary choice of a column. If the side closes, the node goes on with the other side and no branching is spent on it. The first trial that doesn't close ends the search for more. TREE-16 used a similar score to choose which child to visit first, and PRE-46 probed nonbasic columns. Also called: closers, `PM_MODE=3`, `PM_THETA`, `RULE-closers.md`.
- **Evidence:** `a4c26e36e` with the node LP kernel on, 1 thread, optimum given, heuristics off, zero gaps. The setting was the best of six on ran13x13 and noswot. On ten other permitted files, seeds 1 and 2, 20 pairs, each run twice for the clock, all Optimal at equal objectives: **LP iterations 1.007 (0.846 to 1.199), 1.072 without misc07.** g200x740 reads 1.61 and 1.40. CPU seconds 0.934 (0.782 to 1.116), 0.996 without misc07. Most of the trials do close their side, 93% or more on aflow30a, misc07, mod011, qiu and ran12x21, and 42% to 81% on the other five. HiGHS doesn't count a side that a trial closes as a node, so the nodes, 0.555, are no evidence. A form that closed all such sides of an LP point at once crashed on noswot with an unknown cause and was dropped before the test.
- **Decision:** Killed by two of its three lines, set before the first run: LP iterations at most 0.90 with the upper end below 1.00, and no file above 1.25 at both seeds. The pseudocost mostly knows which sides close, and closing them early saves nothing on average. That the tree would have closed them for the same price a little later is the likely reason and wasn't measured.
- **Reopen if:** A signal finds sides whose closing saves more than the one LP that the tree would have spent on them. Another threshold or another stop isn't one.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aa32-beb4-77e7-b84a-c8ad08d2e9e9), TREE-13, TREE-16, TREE-35, TREE-52, TREE-61, TREE-69, PRE-46

### TREE-81 · Test more branching columns where a thread would otherwise be idle · Killed

- **Theme:** Tree size
- **Proposed by:** the coordinator (Opus 5.6), for the 4x target; the rule by Opus 5.6 (search control thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the rule and both readings; it hasn't counted the logs again
- **Mechanism:** In a round that begins with fewer than eight workers, a branching tests its best columns until 8 are tested, also where the trial budget is spent. Idle threads solve the trials from PAR-72's fixed start, so a run repeats. The price of all extra trials stays at or below 1/32 of the critical path so far. PAR-72 solves today's trials sooner and TREE-13 tested 8 columns at every node; this pays with idle threads only. Also called: idle trials, `RULE-idletrials.md`.
- **Evidence:** A replay on finished logs, no solve. `8295a31e6` with the node LP kernel on, 8 threads, seeds 5901 to 5903, the 22 files with 100 nodes or more, tree held fixed. The work below a branching with extra trials falls towards 0.467, what trials everywhere left of the other LP iterations in TREE-13's pilot, the kindest case. `RULE-idletrials.md`, sha256 `8786119a…`, was written before these logs were opened and after a look at other logs, and the coordinator saw it only with the result. **As registered, the policy leaves 0.964 (0.948 to 0.979) of the critical path against a line of 0.93, and 0.936 (0.914 to 0.958) with the trials for free against 0.90.** A second form, which tests wherever the subtree looks worth it, leaves 0.978 (0.966 to 0.991) against 0.93. *Read afterwards, with a fault repaired:* the registered script left out the first node of each tree, whose log line has no count of fractional columns. With those nodes the three read 0.953 (0.933 to 0.973), 0.925 (0.899 to 0.952) and 0.971 (0.956 to 0.987), so every line is still missed. Where trials save less, 0.655 or 0.892 as in TREE-79, the repaired policy leaves 0.977 and 1.001.
- **Decision:** Killed by its rule, without a solve. The reason is reach: threads are idle where little of the tree lies below. Weighted by work, the extra trials touch only 0.148 of the branchings above a node even when they are free, and 0.120 as registered. By the rule a bound above 0.90 also ends every other form that pays with idle threads alone.
- **Reopen if:** Rounds with fewer than eight workers hold branchings above much more of the work, or trials at every node leave at most a third of the other LP iterations, which is what the repaired policy would need to meet 0.93.
- **Links:** [thread](https://ampcode.com/threads/T-01a2aa21-9b99-75a8-8c5f-469d863796d8), STR-11, TREE-13, TREE-61, TREE-79, TREE-80, PAR-55, PAR-65, PAR-72

### TREE-82 · Refute objective targets below the optimum, one after the other · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (hard-model thread), tested by a subagent of the thread
- **Cross-examined by:** nobody outside the thread
- **Mechanism:** To prove `z >= t`, look for a solution with an objective of at most t, by the cutoff alone, with the objective as a row, or without an objective. Then raise t. HEUR-23 and HEUR-24 used such targets to find solutions. Also called: destructive bounds, target ladder.
- **Evidence:** 1 thread, one seed, 18 stalled permitted files. A target 5% into the gap that is left was refuted on 14 of 18, on 11 of them with at most a fifth of the LP iterations that a 60 s run had spent without reaching it. **The last target, one step below the optimum, was refuted on 0 of 10 files.** The objective row adds a little on csched010 and bienst2 and nothing on danoint, berlin_5_8_0 and bppc8-09. Presolve with the row raises the first LP bound on 0 of 68 files.
- **Decision:** Killed. Low targets are cheap because HiGHS doesn't take the lowest nodes first. The last target is the solve that can't be ended. So the bound at a time limit is also a poor score for an idea that should end solves.
- **Reopen if:** The objective row ends three of berlin_5_8_0, csched010, danoint, bppc8-09 and bienst2 at the last target, three seeds, with at most half of the iterations of the cutoff alone.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), HEUR-23, HEUR-24, HEUR-34, PAR-64, TREE-28

### TREE-83 · Branching candidates that gain on one side only all tie · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (hard-model thread), found by a subagent of the thread
- **Cross-examined by:** nobody outside the thread
- **Mechanism:** `selectBestScore` in `HighsSearch::selectBranchingCandidate` cuts both gains to `minScore` when one of them is zero, so a column that gains (0, 9) ties with one that gains (0, 0). A change would take the largest one-sided gain when no candidate gains on both sides, about 20 lines.
- **Evidence:** Choices at which no candidate gains on both sides, and those where a known gain was hidden: neos-1442119 68 of 74 (45), neos-631517 57 of 88 (54), bppc8-09 39 of 634 (25), neos2 0 of 89. The rule was tried in SCIP on bppc8-09, four seeds: the bound reaches 447 (optimum 472) after 39,000 to 86,000 LP iterations, and today's rule doesn't within 64,000 to 154,000. On neos-1442119 neither moves the bound.
  **Better branching alone ends no stalled file.** Full strong branching in SCIP, with the optimum as cutoff, reaches a given bound with 1.5 to 4 times fewer nodes on danoint, neos-5140963-mincio, k16x240b and neos-3072252-nete, with 7 times fewer on prod2 at equal LP iterations, and with far fewer on bppc8-09, where 128 nodes still leave 24 of the gap. Branching on sums of columns helps gen-ip016 alone.
  **Built and counted, 2026-12-25:** option `mip_branch_one_sided_gain`, off by default, 8 threads, 69 permitted files, seeds 0 to 2. LP iterations read 0.998 (0.991 to 1.005) against a line of 0.97. The option changes 12 files, which read 0.988 (0.944 to 1.033) and swing both ways, from 0.58 to 1.85 a pair. Every solve ended with a right answer. On 112 permitted files outside those 69, 57 branch in the main tree and the choice changes on 18.
  **Behind a switch, 2026-12-26, read from the same rows:** on for a file and seed only if the file's other two seeds gained, it reads 1.028 (0.977 to 1.083) over the 13 files whose LP iterations it changes, discarded ones counted. Choosing the files after the fact reads 0.971. Files on which it changes 5% or more of the choices, 10 of 57 that branch, were not run with it.
- **Decision:** Killed as built, on its first count, as its registered rule says for a miss of line 1. Step 2 was not run. A count on fresh seeds of files where the choice does change was prepared and withdrawn before it ran, because it could at best have led to a batch. `8e7758f4c` isn't pushed.
- **Reopen if:** A batch of path changes has room, or a set of bin-packing models like bppc8-09 needs it. The count on fresh seeds is ready: `FRESH.md`, six files, seeds 10 to 21.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a9fa-13ac-76ef-9b21-fc0638f6c350), [count](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9), PAR-64, PRE-03, TREE-13, TREE-23, TREE-25, TREE-51, TREE-77

### TREE-84 · Restart the tree again only if the last restart paid · Parked

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (adaptive-search thread), from the logs of a census of slow files
- **Cross-examined by:** the coordinator (Opus 5.6) accepted the lines before the first run and said that meeting them lands nothing
- **Mechanism:** The first restart from the tree is as today. A later one needs one of three: the root after the last restart closed at least 1% of the gap, it had at least 2% fewer integer columns, or at least 2% of the integer columns are inactive now. Option `mip_search_adapt` 1, `499729354`, not pushed. Also called: restart by payoff, `treeRestartPaid`.
- **Evidence:** In the census, 52 of 66 files that don't finish or barely finish restart their tree, up to 8 times, and trees after a restart that didn't pay often leave the bound where it is for minutes. A replay on those logs refuses 88 of 144 restarts. **The replay didn't carry over.** Whole solves of 8 of the 15 registered files, 8 threads deterministic, seed 9501, stopped at 200 counted seconds: the critical path to the weaker final bound reads 1.073 (0.813 to 1.415) against a line of 0.92. set3-09 and set3-15, near copies, gain (0.67 and 0.76). maxgasflow (1.89), mkc (1.34) and neos-1067731 (1.34) lose, and three files don't change. No run ends as optimal in either arm.
  **One more restart, forced, 2026-12-26.** Forked after 30 s in the tree and given 30 s more on one thread, 41 stalled files gain more than 1 point of the gap on 10 and lose on 25. The best of 28 rules, at most one restart so far and at most 30% closed, restarts 17 files and reads 1.002 (0.573 to 1.751) by family: it tells where a restart hurts, not where it helps. `RULE-young.md` for a second look was withdrawn before it ran, because it would have passed 17% of the time with the gain as seen.
- **Decision:** Parked at its first reading, under the owner's rule for early items. The registered rule drops it too: 1.00 or more in the look. The look was stopped after 8 files, and the seeds of the count were not run. A restart that raises nothing at once still gives some files a better tree.
- **Reopen if:** Something known at the restart tells files like set3 from those like maxgasflow.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9), TREE-10, TREE-27, TREE-28, TREE-29, TREE-75, TREE-76

### TREE-85 · Weigh conflicts and inferences more, or pseudocosts later, when choosing the branching column · Killed

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (correctness thread), for files that time out in the tree
- **Cross-examined by:** the coordinator (Opus 5.6) accepted the rule before the table was read
- **Mechanism:** `HighsPseudocost::getScore` adds the pseudocost gain, 0.01 times a conflict score and 0.0001 times the scores for cutoffs and inferences. Where pseudocosts hardly tell columns apart, conflicts might. The arm "infer" gives the other scores 1000 times the weight and pseudocosts a thousandth. The arm "sb" trusts a pseudocost after 64 trials and gives strong branching 1000 times its budget. Also called: branching weights, conflict weight.
- **Evidence:** A probe forked each stalled solve once, after 30 s in its tree, and gave every arm 30 s of processor time from the same state (one thread, one seed). The score is the points of the gap closed plus 1, over the mean of two arms that differ from today at most in the seed. 37 files in 31 families, near copies counted once and the four files seen before the rule left out. **"infer" reads 1.028 (0.773 to 1.398), and 0.903 without its two best files; the line was 1.15.** It swings from 11.49 (neos-5078479-escaut), 3.91 (ta1-UUM) and 3.22 (maxgasflow) to 0.29 (neos-1067731) and 0.14 (control30-3-2-3). **"sb" reads 0.631 (0.456 to 0.828): more strong branching closes less of the gap.** Intervals are 97.5%, over families.
- **Decision:** Killed, as the registered rule says when no arm passes. Whole solves were not run. The weights exist as options in `1e70b5b4c`, not pushed; at their defaults the path is the same on 69 of 69 files at 1 thread and on 68 of 68 at 8 (uccase8 at 8 threads was not run).
- **Reopen if:** Something known during the solve tells files like neos-5078479-escaut and ta1-UUM from those like control30-3-2-3 and neos-1067731, shown on files outside this table.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a1b4-04ec-76bb-b1fe-42ddd070ee4c), [probe](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9), CON-25, CON-32, TREE-13, TREE-18, TREE-19, TREE-83

### TREE-86 · Solve an expensive subtree as a model of its own · Parked

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (adaptive-search thread), for files that time out in the tree
- **Cross-examined by:** nobody outside the thread; the coordinator (Opus 5.6) held the first run back and then let it go ahead on 2026-12-26
- **Mechanism:** On a model that doesn't finish, a subtree that has cost a set amount of work leaves the tree. A worker takes its bounds and the cutoff, presolves it again, gives it a root with cuts of its own and searches it; the tree goes on with the rest. Only the subtree's own cost switches it on. PRE-17 presolved at every subtree entry, on models that finish, and the setup cost more than it saved. Here only subtrees that are already expensive pay for it. PAR-27 gave every subtree private state from the start and lost pruning; its "Reopen if" names a known optimum at the split, which these files have. Also called: `RULE-sub.md`, arms "own" and "ownobj".
- **Evidence:** Missed. 41 stalled files outside the tail check, five random open nodes each after 30 s in the tree, one thread, one seed. On the 89 nodes that the tree doesn't close in 5 s, over 26 model families, **the model of its own takes 0.916 (0.724 to 1.160) of the tree's time, and 1.068 (0.818 to 1.394) with the objective limit as a row.** The line was 0.67 with the 97.5% interval below 1.00. It closes 5 nodes that the tree leaves open, and the tree 2 that it leaves open (4 with the row, which also closes 5). Without root cuts it reads 1.086 (0.877 to 1.344). The tree with another seed against itself reads 0.977 (0.944 to 1.010). Files go both ways: neos-4333464-siret 0.30, neos-1442119 0.44, neos-5182409-nasivi 0.50 and neos-3426085-ticino 0.53, against 1.71 for the pigeon family, a1c1s1 2.13 and neos-3426132-dieze 4.23. Outside the rule: on the 111 cheap nodes it takes 1.30 (0.91 to 1.86) of the tree's time, so it isn't a way to treat every node either. With the row, all five nodes of supportcase20 take 0.39 to 0.62 of the tree's time; that is one file, seen afterwards. Before the count: starting the whole model again after 30 s in the tree is far worse than going on (0.052 of its score, 41 files), and TREE-82 found that presolve with the objective row raises the first LP bound on 0 of 68 files.
- **Decision:** Parked at its first reading. No policy was built and no whole solve was run. Nodes without an end in 20 s of processor time are projected from the share of their gap that was closed, so the ratio is an estimate. The 16 nodes that both close read 0.89, no nearer to the line.
- **Reopen if:** Something known before the subtree is handed over picks the files where it wins, shown on files or seeds that weren't used to find it.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9), probe `2f539ef51` (not pushed), rule and files b1 `~/handout/ab25-sub/`, runs `result.tgz` there, sha256 `56921a9e…`, `RULE-sub.md` sha256 `d14dc970…`, set `ba9eeca7…`, PRE-17, PAR-27, TREE-76, TREE-82, TREE-84

### TREE-87 · Branch by the size of the subtrees a column has led to · Parked

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (adaptive-search thread), from the node logs of T-01a2a528
- **Cross-examined by:** the coordinator (Opus 5.6) accepted the rule before any solve
- **Mechanism:** Every branching score is a forecast from LP gains, and nobody looks at what the subtree then cost. This does. When all that lies below a branching ends within one plunge, the logarithm of its number of nodes, less what is usual in this solve at the same gap and depth, is the column's excess. The column's score is multiplied by exp(-w × its mean excess), with four excesses of zero in the mean. Workers exchange the sums at the sync like pseudocosts, and nothing is set for a model. TREE-18 and TREE-19 forecast the tree from the same LP gains, TREE-20 credits ancestors with LP gains, and TREE-85 weighs scores that exist already; none measures a finished subtree. Also called: learnt branching, `mip_branch_subtree_weight`, `RULE-learnt.md`.
- **Evidence:** **Missed its first line.** LP iterations over the same build with w = 0: **1.017 (0.934 to 1.107) at w = 3 and 1.025 (0.914 to 1.150) at w = 10**; the line was 0.97 for the better one. 16 long files in 14 groups, 1 thread, zero gaps, seeds 9601 and 9602, 96 solves, all optimal, nodes 0.991 and 0.981. The policy did act: at w = 10 the logarithm of a column's factor spreads by 0.6 to 2.7. Wins and losses are as wide as those of a new seed: at w = 10 mc7 reads 0.58 and 0.93 and mkc1 0.97 and 0.66, against noswot 1.46 and 1.70 and neos-3703351-marne 1.32 and 1.38. *What spoke for it, from logs alone:* of two children of one node, the one whose column had the larger excess before gets the larger subtree, with a slope of 0.49 beside the solver's own score, above 0 on 16 of 16 files, and it explains as much of the difference between siblings as that score does (0.035 of the variance). *Checks:* w = 0 keeps nodes, LP iterations and bounds of n47 on five files at 1 and at 8 threads, and w = 10 repeats at 8 threads. Unit tests and gates were not run.
- **Decision:** Parked at step 1, as the rule says; no other weight was tried. The 28 fresh files of step 2 were not run and stay unseen by this policy. The likely reason, not tested: the search takes such a column where nothing better is fractional, so its large subtrees tell of the place in the tree and not of the column. The same trap waits for any score learnt from the search's own choices.
- **Reopen if:** The effect of a column is measured apart from its place, for instance on a small share of nodes where the column is drawn at random among the good candidates, and there its past excess still predicts the subtree. A slope from the search's own choices, however steady, isn't a reason.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9), `1a53f39b6` and probe `f6c327c5a` on n47 `6e9ea9c64` (not pushed), rule, lists, reader, bundle and runs b3 and b4 `~/handout/ab25-learnt/`, `RULE-learnt.md` sha256 `958198b3…`, TREE-05, TREE-13, TREE-18, TREE-19, TREE-20, TREE-53, TREE-85

### TREE-88 · Race a few policies from one state of a stalled tree and keep the leader · Parked

- **Theme:** Tree size
- **Proposed by:** Opus 5.6 (adaptive-search thread), from its fork table of stalled trees and the runs of TREE-86
- **Cross-examined by:** the coordinator (Opus 5.6) accepted the rule before any run and the addendum before any reading
- **Mechanism:** After 30 s in the tree, copies of the same tree state go on under different policies for 30 s: today's, more weight on conflicts and inferences ("infer"), no cuts at nodes, a restart. The leader is kept with its work if it is at least 1.15 times ahead, otherwise today's tree goes on. PAR-78 raced fresh searches for a missing solution and PAR-35 raced seeds from the root; here the state is shared, the arms are policies and nobody looks for a solution. Also called: race of arms, `RULE-race.md`.
- **Evidence:** **The registered line is met, and it asked the wrong question.** 37 stalled files in 33 families, n47 with a probe, one thread a copy, seed 9402. At 120 s the kept tree has closed 1.274 (1.107 to 1.466) times today's points of the gap; the line was 1.20 with the interval above 1.00. A stray process ran beside ten files, only in their copies without node cuts and with a restart; the other 27 read 1.255 (1.060 to 1.486), the same verdict. 20 files keep a challenger, 17 of them are ahead at 120 s. The control, a second seed as the only challenger, reads 1.016, and the choice made on another family's file 0.917. *Worked out afterwards, without a line:* **the lead is a head start and not a faster tree.** It is 1.451 at 30 s, 1.307 at 60 s and 1.274 at 120 s, and what is closed after the race reads 0.985 (0.786 to 1.234) of today's. **The line charged nothing for the other copies, which cost 90 s of a thread.** At equal cost the kept tree at 30 s reads 0.762 (0.625 to 0.929) of today's at 120 s, both measured, and at 120 s 0.980 (0.841 to 1.142) of today's at 210 s, drawn on from its last stretch. Also, today's tree ran without its own later restarts, which favours the arm that restarts. Each arm used everywhere loses: 0.897, 0.803 and 0.871. *Noise:* two seeds of today's tree differ by 10% in the median file at 120 s and by far more on a few; b2 has two kinds of cores, but the speed of a copy hardly goes with its points (correlation 0.13).
- **Decision:** Parked. The second reading that the pass had earned, the same line on stalled files outside the table, was not run, because the line doesn't show a gain at equal cost. No policy was written. Some files do gain for good: neos-3665875-lesum with "infer", neos-5182409-nasivi, supportcase20 and ta1-UUM with a restart. A race of 30 s doesn't tell them from those whose lead melts, such as maxgasflow, sct31 and neos-3592146-hawea.
- **Reopen if:** Something seen in the race tells a lasting lead from a head start, or a race costs a third of this one and keeps its choices. The line has to charge every copy, let today's tree restart as it does, and read what is closed after the race. Give the copies of a file the same kind of core.
- **Links:** [thread](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9), probe `5b495fb7d` on n47 `6e9ea9c64` (not pushed), b2 `~/handout/ab25-race/`: `RULE-race.md` sha256 `f43bd74a…`, `ADDENDUM-race.md` `a2ec2ead…`, runs `race-runs.tgz` `dd91a614…`, `check.py` and `charge.py`; PAR-35, PAR-78, TREE-05, TREE-07, TREE-84, TREE-85, TREE-86, CUT-07
