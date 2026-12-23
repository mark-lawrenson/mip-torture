# Presolve

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### PRE-01 · Skip rescaling a row that rounding leaves unchanged · Parked

- **Theme:** Presolve
- **Proposed by:** Opus 5.5 (Presolve worker)
- **Cross-examined by:** two dedicated timing batches; Opus 5.6 traced the losing files to two skipped side effects
- **Mechanism:** Presolve rescales integral rows even when the factor changes nothing, and each such rescale resets implied bounds and starts work again. Skip it, but still queue the row's columns. Also called: presolve step 2, milestone 3 step 2, M3 step 2.
- **Evidence:** Presolve CPU falls 36% on `pypsa-eur-elec-uc-50-168h` and 44% on `pypsa-de-elec-uc-2-8h`. Reduced models are identical on 72 of 96 files. Dedicated batch 1, 1 thread, long: 1.0221 (0.9968 to 1.0575), 13 pairs. Batch 2, four rounds: 0.9048 (0.8186 to 0.9961), 25 pairs from 9 of 27 files; the same without irish-electricity, a benchmark file that never gave a pair but was used in the design. LP iterations (count) on fresh seeds, only where both builds finished: 1.002 over the four losing models, 1.116 on gasprod1-2 (about 0.92 to 1.35).
- **Decision:** Parked: a near miss in time, and gasprod1-2 narrowly met the registered rule for a systematic loss. The path changes because the skipped rescale also resets the column bounds implied by the row and reorders the row's entries. Replaying those two restores master's path on 5 of 5 texts, but keeps only 40% of the saving on `pypsa-de-elec-uc-2-8h`, against a line of 50%.
- **Reopen if:** A form gives the same bounds and row order as the reset for much less work, or new evidence on unseen files clears the gasprod1-2 loss.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L33), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L72), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L227), [parked list](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L323), [current thread](https://ampcode.com/threads/T-01a29a62-5469-7208-8691-1db7c13fddee), [Presolve worker](https://ampcode.com/threads/T-01a2904c-f6d6-704b-bea5-46a495b2c2fd)

### PRE-02 · Work budget for probing in presolve · Parked

- **Theme:** Presolve
- **Proposed by:** Opus 5.5 (Presolve worker)
- **Cross-examined by:** the Idle LNS thread found the air03 side effect; Sol 6.1 took the work over
- **Mechanism:** Charge each probe that deletes no column and makes no substitution for the domain changes it caused, and stop probing when the charge passes 20 times the nonzeros. Also called: probing budget, `presolve-probebudget`.
- **Evidence:** Saving part, on ab67-40-100 and fresh neighbours: whole-solve time 0.459, worst 0.581, against a line of 0.80. Guard: 0.9986, 1.0036, 1.0019 at 1 thread and 0.9976, 0.9875, 0.9458 at 8 threads, no difference shown and no failed answer.
- **Decision:** Both timing parts pass, but landing is blocked. On air03 probing stops after 273 of 1,001 probes and LP iterations (count) go from 583 to 590, though the reduced model is identical. The code is `452c17955`, not pushed.
- **Reopen if:** The air03 path change is explained or accepted.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L69), [Presolve successor](https://ampcode.com/threads/T-01a294cd-ca7c-7478-84b4-badaecd568bf), [Presolve worker](https://ampcode.com/threads/T-01a2904c-f6d6-704b-bea5-46a495b2c2fd)

### PRE-03 · Lattice reformulation for small general-integer models · Parked

- **Theme:** Presolve
- **Proposed by:** Fable 5.2 (literature pick 4)
- **Cross-examined by:** Sol 6.1 repaired the in-solver build of Opus 5.5; Opus 5.6 tested its trigger on the census files
- **Mechanism:** Replace x by U·y, with U unimodular from basis reduction, so that branching follows the thin directions of the feasible set. Also called: lattice reformulation, rangespace, basis reduction.
- **Evidence:** One permitted file is known to gain: the in-solver build solves gen-ip016 to optimality 6 of 6 times in 5.37 to 8.66 s. The structure census (MEAS-13) found seven more files of the right shape: ej, enlight8, gen-ip021, gen-ip036, gt2, neos-1425699 and p0201. The build triggers on none of them in 35 runs (8 threads, seeds 0-4, up to 900 s). gen-ip021 and gen-ip036 reach the width test, and no reduced direction is thinner than the thinnest column (ratio 1, needed under 0.7). In ej and enlight8 every row is an equation, which the reduction leaves out, so it finds only a permutation. gt2 and neos-1425699 solve in one node, p0201 in 9 to 17. On gen-ip016 the test depends on the incumbent: offline the ratio is 0.51 with a cut 0.5% worse than the optimum and 0.88, not applied, at the optimum. gen-ip054 and gen-ip002 are on the banned list, so nothing may be claimed or tuned on them.
- **Decision:** Parked again on 2026-12-22. The line asked for two unrun files that need a tree and trigger, and there are none. The build `0ed03fdc1` was not rebased or timed. Its structure gate fires on 34% of `bench` instances, but the gate says only that a model has the right shape.
- **Reopen if:** At least two permitted files that it was never run on need a tree and pass the width test, not only the structure gate. A form that also reduces over equation rows would be a new build with its own line.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L77), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L27), [trigger check](https://ampcode.com/threads/T-01a29dd6-fe09-752c-9466-d875b17ad30d), [Sol 6.1](https://ampcode.com/threads/T-01a294cd-d659-7122-ae81-eec34b2e4e27), [Opus 5.5](https://ampcode.com/threads/T-01a29328-4caf-742f-aba3-61b4238a4df0)

### PRE-04 · Check the time limit inside clique merging · Parked

- **Theme:** Presolve
- **Proposed by:** not recorded
- **Cross-examined by:** none recorded
- **Mechanism:** Clique merging and clique partitioning can run long past the time limit. Check the clock between complete merges and between complete neighbourhood queries. Also called: clique-loop fix, `presolve-clique-limit`.
- **Evidence:** The code exists as `e53c58888`, 8 files, not pushed. No completed identity, gate or guard result was found.
- **Decision:** Queued as a correctness fix and stopped by a hold on solver work, not by a measurement. A guard result once quoted for it belongs to the probing budget (PRE-02).
- **Reopen if:** The Presolve owner has time: it needs identity on the allowed files when no limit binds, then the gates and the guard.
- **Links:** [Presolve successor](https://ampcode.com/threads/T-01a294cd-ca7c-7478-84b4-badaecd568bf)

### PRE-05 · First-write undo log for probing row activities · Reopened

- **Theme:** Presolve
- **Proposed by:** a profile-backed list, "Four routes to 2×" (model not recorded)
- **Cross-examined by:** later included in the combined patch of Track C
- **Mechanism:** After each probe the solver restores row activities by revisiting every incident row. Save each activity at its first change and copy it back instead. Also called: probing undo.
- **Evidence:** 32 paired solves at 600 s follow identical paths. CPU is 0.990 over the panel, and 0.988 to 0.996 when any one model is left out. Only app1-2 gains, at about 0.92. `light` 55,194 and `wide` 10,986 cases, 0 failures.
- **Decision:** Reopened on 2026-12-22 for one batch of same-path savings, under the rule for small gains in `AGENTS.md`, with fresh counts. Before that: Safe but neutral on its own, so it is kept as a component (Opus 5.5). It sits in the patch with CUT-06, waiting for dedicated timing.
- **Reopen if:** The combined patch is timed, or probing-heavy models enter the target set.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L49), [trial](https://ampcode.com/threads/T-01a27bb7-a6ef-70c9-a08c-b6b1a7c57120)

### PRE-06 · Row scaling for the dependent-equation check · Reopened

- **Theme:** Presolve
- **Proposed by:** a profile-backed list, "Four routes to 2×" (model not recorded)
- **Cross-examined by:** row-space and optimality checks asked for by the coordinator
- **Mechanism:** Presolve factorises the equations to find dependent ones, and can waste its time pivoting on a dense row. Scaling by the right-hand side avoids that pivot. Also called: presolve RHS scaling, dependent-equation core.
- **Evidence:** One LP with many dependent equations takes 0.62 of its CPU time and a second 0.90. The other models follow the same paths as before. Both correctness checks are clean.
- **Decision:** Reopened on 2026-12-22 for one batch of same-path savings, under the rule for small gains in `AGENTS.md`, with fresh counts. Before that: Held as a component (Opus 5.5). A battery chosen to favour such models would be fitted to them, so it never got its own verdict. It is in the combined patch with CUT-06.
- **Reopen if:** The combined patch is timed, or users report slow dependent-equation checks.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L49), [trial](https://ampcode.com/threads/T-01a27bc3-22a5-7171-b371-8656e0e5b6c5)

### PRE-07 · Rebuild the clique table in bulk · Parked

- **Theme:** Presolve
- **Proposed by:** Opus 5.5 (Presolve worker)
- **Cross-examined by:** none recorded
- **Mechanism:** When presolve shrinks the problem it rebuilds the clique table one insertion at a time. Building it in one pass would be faster, but must keep the same iteration order or the search path changes. Also called: clique-table rebuild.
- **Evidence:** A profile only: 22% of presolve on mzzv11 after milestone 2, and 27% in a later reading.
- **Decision:** Parked in the ledger, because the hash tree orders equal hash chunks by insertion. The one small attempt, presizing the edge table, is killed in PRE-13.
- **Reopen if:** An order-preserving bulk build is designed, or a path change here is judged worth a `speedup` verdict.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L226), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L198), [Presolve worker](https://ampcode.com/threads/T-01a2904c-f6d6-704b-bea5-46a495b2c2fd)

### PRE-08 · Do not rescan unchanged singleton columns · Parked

- **Theme:** Presolve
- **Proposed by:** not recorded (transition-zero list)
- **Cross-examined by:** none recorded
- **Mechanism:** Presolve looks at singleton columns again although nothing around them changed; remember that and skip the scan. Also called: TZ #49, singleton cache.
- **Evidence:** Reduced models are identical on 63 inputs, but only 0.039% of MIP presolve CPU is in the target.
- **Decision:** Deferred: far too small for MIP.
- **Reopen if:** A profile of larger LPs shows a real share; the ledger asks for that before any timed trial.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L44)

### PRE-09 · Faster clique merging and subsumption · Landed

- **Theme:** Presolve
- **Proposed by:** Opus 5.5 (Presolve worker)
- **Cross-examined by:** shadow builds repeated the full search after every shortcut
- **Mechanism:** Search only literals that gained a neighbour since the clique was last maximal, skip subsumption where no subset can have changed, and start with the members in fewest cliques. Also called: presolve milestones 1 and 2.
- **Evidence:** Reduced models are identical on 96 of 96 files, with 0 mismatches in 1.73M shadow answers. Presolve CPU, 1 thread: milestone 1 mzzv11 0.67, mzzv42z 0.77, neos-787933 0.55; milestone 2 on top of it mzzv11 0.75, widden 0.75, mzzv42z 0.86.
- **Decision:** Landed on identity and gates. `speedup t8` was not run, since with one path it could only show presolve time.
- **Reopen if:** Not needed; landed. What is left is PRE-07.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L225), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L226), [`0fe00a0`](https://github.com/mark-lawrenson/HiGHS/commit/0fe00a0f60da3e9c3929dcf763e5fcf670624167), [`d8d337b`](https://github.com/mark-lawrenson/HiGHS/commit/d8d337b50bb992dc469f0d5473749d66e96968b2), [Presolve worker](https://ampcode.com/threads/T-01a2904c-f6d6-704b-bea5-46a495b2c2fd)

### PRE-10 · Small wins, presolve and propagation items · Landed

- **Theme:** Presolve
- **Proposed by:** Opus 5.5 (Presolve and Propagation workers)
- **Cross-examined by:** the small-wins integrator repeated identity and gates
- **Mechanism:** Same result, less work: stop a dual-fixing bound early (milestone 3 step 1), share one `okFromCSC` term (milestone 8), find size-two clique subsets by edge (batch 1), erase dominated lurking bounds directly (batch 2), compute hash monomials once (batch 11, P6, the idea of TZ #38), cheaper bound terms (batch 12, P2a and P8), and inlined dual-fix probing checks (batch 20, P28).
- **Evidence:** Presolve CPU: milestone 8 0.951 on pypsa-eur-uc-50; batch 1 −5.6% on mzzv42z and −6.9% on mzzv11. Whole-solve instructions: batch 2 0.99994, batch 11 0.99870, batch 12 0.99903, batch 20 0.99990, and 0.94221 on air03.
- **Decision:** All landed on identity, without a wall-time claim. The ledger still holds an older row that defers TZ #38.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L227), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L70), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L75), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L78), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L119), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L42), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L128), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L11), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L16), [`fef3e7e`](https://github.com/mark-lawrenson/HiGHS/commit/fef3e7eea9915e6be218244bf79e43d8e8706020), [`b6ae2f5`](https://github.com/mark-lawrenson/HiGHS/commit/b6ae2f567), [`4f4679677`](https://github.com/mark-lawrenson/HiGHS/commit/4f46796772c5fa7582c0f4ba9cf89187f8adf6e1), [`decc5f2d3`](https://github.com/mark-lawrenson/HiGHS/commit/decc5f2d356e7f18035974ff2b78c37d68b51928), [`8ef82b44b`](https://github.com/mark-lawrenson/HiGHS/commit/8ef82b44b38dc841cdd5a25d9cbe2ffc517a57be), [`64abf0b53`](https://github.com/mark-lawrenson/HiGHS/commit/64abf0b532b58c8082dd34634974a6d442692783), [`740516bd0`](https://github.com/mark-lawrenson/HiGHS/commit/740516bd05e1869b7dd923e8d16a9ba4053f52e3), [Propagation](https://ampcode.com/threads/T-01a2932c-3d29-74be-be91-2df61a1c5d2f)

### PRE-11 · MIP correctness fixes · Landed

- **Theme:** Presolve
- **Proposed by:** the harness found each wrong answer; Opus 5.5 fixed the two landed ones
- **Cross-examined by:** gates, stored failures and unit tests that fail without each fix
- **Mechanism:** Upstream bugs, by number. (1) `96ad1462`: round an integer column's implied bounds before strengthening coefficients. (2) `db242d40`: build implied bound cuts only from finite bounds. (3) `c2d4a351`: a false "Infeasible" from enumeration probing in presolve. (4) transportmoment: an unbounded root resolve is treated as an LP failure. (5) Four presolve tests took misses up to the feasibility or dual tolerance: column stuffing, weakly dominated columns, the implied-integer test and the implied bound of a singleton column. They now take rounding errors only. (6) The same for dual fixing, parallel columns, doubleton equations, the aggregator, forcing columns and forcing rows, which took misses up to a tolerance or dropped small costs that were real. The repair LP also solves again, from a fresh factor and then without presolve, before a feasible MIP ends as "Infeasible". (7) Four older faults: bounds on a row dual that cross, the shared test for an implied bound, bounds crossed by a rounding error in Feasibility Jump, and propagation that moves a bound to the opposite one. (8) `15d12a03`: when postsolve splits a merged integer column, it takes one partner from its bound and always rounded the other down, which could put the first outside its bound by 1. It now rounds so that both stay inside. (9) `a124239a`, shrunk from `42d7a7c7`: after a root restart, sparsify and the parallel row rule used a cut as an equation, and variable bound aggregation and lifting for probing dropped rows of the model because of a cut. The cut then left the model and the rows were too weak, so the bound was wrong; the point was optimal. Dependent equations never run for a MIP, and zero-cost singletons are safe with a valid cut. (10) `342ef6b6`, in the cuts, not in presolve: the path separator dropped coefficients of 1e-9 or less from a path mixing cut and left the right-hand side, so the cut could remove the optimum of a model whose columns range widely. It now drops zeros only. (11) `d6731013`: dual-fix probing took a row side as redundant when it was missed by up to the feasibility tolerance. It fixed a column on that, the row stayed, and propagating it cut off the optimum. It now takes rounding errors only. (12) When the limits on a column that Fourier-Motzkin removed cross by a miss within the tolerance, postsolve now takes the value with the smallest largest violation, not the lower limit. (13) Four places dropped or ignored a small coefficient whatever the range of its column. MIP scaling pushed coefficients below 1e-9, where they are dropped (`4aac6ee5`); it now scales such a row or column only as far as they stay above that. The clique table and the conflicts from degenerate duals dropped small terms and kept the right-hand side; they now relax it by what the terms can add. The domination test took coefficients up to 1e-9 apart as equal (`4f8a50ff`); it now allows a relative difference of 1e-12. (16) `276fba9b`, the coefficients that presolve itself makes: when a substitution, a row addition or Fourier-Motzkin elimination left 1e-9 or less, the term was dropped whatever the range of its column, and a row that needed it was then empty. Presolve now carries an error bound for each nonzero (`Aerror`), which grows with every product and sum. It drops a leftover only if that is within its bound or negligible over the bounds of the column, and scales a row that keeps one up, so that loading the LP does not drop it. Comparing the leftover with the last summand alone was tried and refused: when three terms cancel, the error comes from the largest, and the noise became a bound at 0. The same item has a second fault: a singleton row turned 500.000003 into the integer bound 501, because the division by a small coefficient magnifies its rounding error. An integer that misses the row by at most 1e-9 and is within 1e-2 of the bound now stays. (17) Five more places where presolve or the MIP setup lost small terms. `e002f4175`: a row with coefficients within 1e-9 of integers counted as integral and its sides were rounded, whatever the bounds of its columns. `24866300d`: a cover coefficient could become 0, and the loop over covers in `strengthenInequalities` then never ended; it now stays at least 1. `d03b1f1c5`: a Chvatal-Gomory row replaced the original one though it was weaker by more than the tolerance allows. `ffcbd9a9b`: a decimal row on an unbounded column is tightened again, since a few units in the last place come from storing the coefficient. `43b7b8e45`: a row whose integral coefficients or sides are beyond 2^53 is not scaled. (18) `f266c7f26`: a worst-case bound on an integer column was rounded with the feasibility tolerance, so that 3.0000002 became 3 where 4 is safe. Dual fixing then gave up the solutions beyond it for one that misses the row, and a later reduction cut that one off. It now allows for rounding errors only, 5e-15 times the size of the side and the residual. The change covers dual fixing and dominated columns; only dual fixing has a model that fails. neg-562 and pos-1017 are right with it, and upstream 1.16.1 has the fault. The allowance is smaller than the rounding that rows collect in presolve: over the 19 long files at seed 0, 1,221 of 661,886 bounds round differently, and 1,186 of these lie within 1e-9 of the integer. In aflow40b, 6.0000000000001084 now rounds to 7 where 6 was meant. That only gives up a tightening and can't make an answer wrong. A wider allowance (1e-9) is not tried; it would let a smaller form of the same miss back in. (19) `8e89f97af`: "Optimal" with objective nan. The aggregator tested the implied bound on a row dual, then `isImpliedIntegral` rounded a side of that row outward, such as -36.0000007 to -36, which resets the implied bounds. The row was not tested again, and the aggregator took its missing side, an infinite value. It now tests again, and so does the free column substitution of `singletonCol`, where no failing model is known. Nine of the first 40,000 aimed models had it, five of them on upstream 1.16.1; the stricter slack tests of `26995fe9d` uncovered three more and `f266c7f26` the ninth, 29481. Upstream gives nan on those four too when its dual fixing is switched off. Also called: cancellation, small coefficients, `isCancelled`, `kCoefficientError`. (21) `ff1d111d0`: strengthening a row stored the new coefficients rounded to the nearest double, and dropped one of at most 1e-9 without giving its share back to the side. Both could leave the row tighter than before. In `504-3520` the row was 1.8e-15 too tight and another term had the coefficient 1.4e-9, so probing fixed a binary at the wrong bound: 25 for 20. `97501e0fd` brought that model in. Coefficients and side are now rounded outward, and the dropped term is given back. (22) `ec59ee472`, the guard: a coefficient near 1e-9 divides the rounding error of its row, which could move the bound of an integer column past an integer, in presolve or in propagation. Such a bound is now loosened by 1e-14 times the largest of 1, the side and the activity, divided by the coefficient, if that exceeds the tolerance. (23) `86e8b348b`: a term of at most 1e-9 that a substitution or a row addition drops is given back to the sides of an inequality of a MIP; the row had been up to 1e-9 too tight. (24) `c366da14a`: a column is substituted only if its coefficient is above the feasibility tolerance times the largest one of the row. Dividing by 4e-10 had given other rows numbers of 1e10. (25) `c64f0a3de`: sparsify counted every coefficient of at most 1e-9 as cancelled, while `addToMatrix` keeps one that still counts over the range of its column. Of two such terms one could be dropped and the other kept. Both now use the same test.
- **Evidence:** For (18) and (19), gated as one set, the gates had 0 failures, no generated model went from right to wrong with both in, and `bench` read 1.0015, `corpus-bench` 1.000. Of 17 generated models that upstream gets right and `43b7b8e45` wrong, the pair gives 8 a right answer at 5 of 5 seeds and changes none of the other 9 (the coordinator's build, 1 thread). One of the 8, `dumpm-2050-1739`, is right only because a later step no longer hits it: its own fault, the merge of parallel columns, is still there. For (17), all 19 long files keep their path, the gates had 0 failures, and wrong answers on 36,000 generated models fell from 1,025 to 1,020. For (1) and (2) no battery was "slower" and the gates had 0 failures. For (3), upstream is wrong 12 of 12 times with presolve on and right 12 of 12 with it off. Its fix has a 1-thread guard of 1.0006, 1.0088 and 1.0161, the last on 4 long pairs. For (6), all gates had 0 failures and 0 skips, `bench` read 1.0025 and `corpus-bench` 0.9847, both "no difference shown", and failing cases of the `fine-scales` family fell from 1,560 to 107 of 87,578, with 7 newly wrong, each from an older fault. For (7), `bench` read 1.0002 and `corpus-bench` 1.0004, both "no difference shown". The gates had one failure, `1869ace2`, a timeout that `1e69b7909` shares. For (10), LP iterations on the 19 long files read 1.0219 of master's against a line of 1.02, a miss from marne alone. A retest of marne on ten new seeds, ordered after that, read 1.0361 (0.8853 to 1.2124). All gates had 0 failures; `bench` read 0.9999 and `corpus-bench` 0.9981, both "no difference shown". For (13), the last commit takes the same path as its base on all 19 long files, so they show neither harm nor gain. The scaling and domination repairs each correct a generated model that upstream gets wrong. No wrong answer is known for the clique and conflict repairs, which rest on the argument alone. All gates had 0 failures; `bench` read 0.9992 and `corpus-bench` 0.9987, both "no difference shown". For (16), upstream, the base and the repair are wrong on 63, 63 and 6 of 350 two-row models, 32, 32 and 0 of 184 models of other shapes, and 572, 572 and 3 of 1,200 denser ones. On 5,300 models with an exactly redundant row they are wrong on 89, 86 and 86, all from one generator with coefficients of 1e6 and more, cause not traced. No model goes from right to wrong. The refused first version, `032c42ae2`, made 38 of 500 such models wrong that the base gets right. All 19 long files keep their path. All gates had 0 failures, hipo included; `bench` read 1.0010, `corpus-bench` 1.0091 and `long-bench` 1.0080 on 4 pairs, all "no difference shown". For (21) to (25), landed as one set: `mip-torture judge` finds 684 of 140,000 generated models with small coefficients wrong on `08a0e26ac` and 374 on `c64f0a3de`. 318 are cured and 8 newly wrong. Judged by the coordinator on the 692 models that either build gets wrong.
- **Decision:** (1) and (2) landed. (3) landed as [`6c6770cd0`](https://github.com/mark-lawrenson/HiGHS/commit/6c6770cd0e65e99fe22fb5bf3690b53f42676103), and its skip is marked fixed. (4) landed as [`78a55e767`](https://github.com/mark-lawrenson/HiGHS/commit/78a55e7674981a053651f1bddb047fedec75d127), the same patch as `d55193215`, and its skip is marked fixed. (5) landed as four commits up to [`adf216d8f`](https://github.com/mark-lawrenson/HiGHS/commit/adf216d8f06af27f5c6f0a51f0bd15dec31f42d3). (6) landed as nine commits up to [`ec781939d`](https://github.com/mark-lawrenson/HiGHS/commit/ec781939de3dcb4b43c5a9d56d1d6441f9a92d11), which fix `66be8f80` and `f3eba214` (forcing row). (7) landed as four commits up to [`534ba56db`](https://github.com/mark-lawrenson/HiGHS/commit/534ba56db5af6eee451a39c498624275a46e60ab), which fix `bc97f23c`, `41e2d67f` and the shared implied-bound test. (8) landed as [`02f3016ae`](https://github.com/mark-lawrenson/HiGHS/commit/02f3016ae9e90779c1fccf4c1dcdb9e91500b8d5), and its skip is marked fixed. (9) landed as `c96ad098e` and [`512de4012`](https://github.com/mark-lawrenson/HiGHS/commit/512de40129d06130458ebf788cf5d7ba4e599005), and its skip is marked fixed. (10) landed as [`8d8370bf5`](https://github.com/mark-lawrenson/HiGHS/commit/8d8370bf5bbbc08230f2f4991bf00b15cede6ccd), and its skip is marked fixed. (11) and (12) landed as [`5bd7c75ef`](https://github.com/mark-lawrenson/HiGHS/commit/5bd7c75ef1c0207200fcdc1b77df0e7c7007c318) and [`63aba28fa`](https://github.com/mark-lawrenson/HiGHS/commit/63aba28fa154eb2a1707742f6e6f51b02e0b3a57). The skip of (11) is marked fixed. (13) landed as four commits up to [`2c8e54013`](https://github.com/mark-lawrenson/HiGHS/commit/2c8e54013a4517fded47c14206699a515fcee659), and the skips of `4aac6ee5` and `4f8a50ff` are marked fixed. (16) landed as [`be8536354`](https://github.com/mark-lawrenson/HiGHS/commit/be85363545917132e0def5dd3eac6f66beb9e391) and [`ecaaacf41`](https://github.com/mark-lawrenson/HiGHS/commit/ecaaacf41566aec0c56b04a6a2aa9e6025509c29), and the skip of `276fba9b` is marked fixed. Its limits: (a) the error bounds start again at 1e-14 of the value in each new presolve, after a restart or in a sub-MIP, so noise that an earlier presolve left could be kept as a coefficient, though no model shows it; (b) a dropped nonzero forgets its bound, and if its place is filled again only the new terms count; (c) noise above 1e-9 stays a coefficient, as before; (d) no unit test reaches the part that scales a row up; the stored entry `f469cd9c`, which runs with presolve off, is wrong on `2c8e54013` and right since (16), and probably reaches it, though it was not traced. (14) and (15) landed together as [`97501e0fd`](https://github.com/mark-lawrenson/HiGHS/commit/97501e0fd038afa1ca97ff0797e4cde090d83cc1) and [`2ce5c51e0`](https://github.com/mark-lawrenson/HiGHS/commit/2ce5c51e04cd62ffe04fd73255efe98ab3439621), and the skips of `f8be889d` and `3774c050` are marked fixed. (14) Coefficient strengthening stored a new coefficient by adding a difference to the old one, so 316.2465 set over 1e12 became 316.24646 while the side of the row stayed exact. Upstream and `2c8e54013` call 10 optimal on a model of three columns whose optimum is 1, and their bound on neos-4703857-ahuroa is above the cost of a feasible point. Presolve now stores the new coefficient itself. (15) Scaling a row to integers (`checkScaleRow`) replaced a coefficient by the nearest integer without moving the side by all the row can lose. It now moves the sides by the change over both bounds of each column. (17) landed as five commits up to [`43b7b8e45`](https://github.com/mark-lawrenson/HiGHS/commit/43b7b8e45). Still open: model 126251 of the generated set is newly wrong. It is infeasible by 0.0059 on a row of 1.1e14, where both sides round to the same double, so presolve takes the row as forcing and answers "Optimal". Three more are newly wrong in the same way, 5904, 104217 and 123625: each is infeasible and called optimal at a point that misses a row of 1e14 or more by 0.005 to 0.055, less than half the spacing of doubles there. The storage-error test in the MIP setup and in the Chvatal-Gomory rows has no unit test of its own; the test of the scaling covers the shared helper. (18) and (19) landed as two commits up to [`8e89f97af`](https://github.com/mark-lawrenson/HiGHS/commit/8e89f97afc179b696a3192ef043924fb15e1f743). (20) landed as [`1ee20d15c`](https://github.com/mark-lawrenson/HiGHS/commit/1ee20d15c7e819400dc11ee38639e03d75ef098b), and the skip of `749e7d69` is marked fixed. A forcing row fixes its columns one after the other. Fixing the first could move the bounds of the next through a clique, so that column was fixed at a value the row forbids, and the row was gone already. Presolve now stores the forced values first and answers infeasible if one no longer fits. Three faults on `master` that upstream 1.16.1 does not have are traced. All have ordinary numbers, and in all of them a row is dropped as redundant although a point misses it, within the full tolerance of 1e-6. `int-100133-3349`: upstream ends at the proven optimum 42 on 5 of 5 seeds, `8e89f97af` in "Solve error" on 5 of 5, and presolve off is right. It came in with `97501e0fd`; its parent `cece0c955` is right. Reduction 1 strengthens two coefficients of row r1 from 12.5 to 11.5 and moves the side. `97501e0fd` stores both accurately, which keeps the exact optimum and, within 1e-6, a point of 40. The parent stored the row 7e-15 too tight. That cut off every exact solution of the presolved model, and the point of 40 with them, so its right answer was luck. Reduction 12 then drops the row, which has come down to -1.0000000010e-6 x0 <= -9.9999999e-7, because x0 = 0 misses it by less than the tolerance. The point misses the original row by exactly 1e-6, HiGHS computes 1.00000000458e-6, and its final check refuses it. The three aimed models below end the same way, on upstream too. `int-130025-320`: "Solve error" since `97501e0fd`, for the optimum 10. Reduction 1 strengthens r1, and reduction 5 drops it although x2 = x6 = 1 exceeds it by 1e-6. The point of 9 that is left misses r1 by 1.00000000103e-6. `eq-130002-1424`: 14 for 11, older than `cece0c955`. Probing records that x3 = 1 forces x1 = 1. Row r0 has come down to -3e-9 x1 = -3e-9 and is dropped, because x1 = 0 misses it by 3e-9. The cost then fixes x1 at 0, and the recorded implication fixes x3 at 0. Without the enumeration rule the answer is 11. `a1e556c24` cures it on top of the chain and is not landed yet: probing no longer stores an implication that rests on a miss within the tolerance. The two solve errors have no repair. A redundancy test that allows rounding errors only is not the way: [another thread](https://ampcode.com/threads/T-01a2a085-c940-77e7-8a82-450a195845cc) built nearly that, for the rows of MIPs, and dropped it, because it gave 31 more wrong answers on the first 20,000 models of its harder family. What the two share is the strengthened row that is dropped later, so the place to look is the strengthening step, where `97501e0fd` changed the rows. The generated models 101750, 107088 and 113899 are called infeasible since `97501e0fd` (101750) or a commit between it and `8e89f97af`, although the kernel proves points of 26.89, -5 and 4. No presolve rule is at fault: HiGHS reads the sides, of size 1e12 to 4.4e13, as doubles, and with those no point satisfies the rows. The best one misses by 2.4e-5, 3.9e-4 and 1.25e-4. With presolve off `cece0c955` calls them infeasible too; its presolve was loose enough to let the points through. The statements for (14) to (19) that no generated model, or only a named one, went from right to wrong on the 36,000 rest on a judge that reads the sides as doubles, while the MPS text means exact decimals. By `mip-torture judge`, asked on the 355 models whose status or value changed between `cece0c955`, `97501e0fd` and `8e89f97af` (four more hang on `cece0c955`), 150 were cured from the first to the last and these three became wrong. It records 5904, 104217, 123625 and 126251 as within tolerance and convicts none of them. Of those 359 models, 11 have a feasible point as decimals and none as doubles, and 15 have another optimum as doubles. Also open: the merge of parallel columns in `detectParallelRowsAndCols`, which takes coefficients 9 and 8.9999999997 as equal, keeps the side of the row, and so raises the exact optimum of `dumpm-2050-1739` from 15 to 17, with (18) and (19) in place too; no model is known that it still makes wrong; three aimed models, 4692, 18949 and 42987, that end in "Solve error" on upstream too, at a point that misses a row by 1e-6 and a rounding error; the simplex stop of LP-65; a row that would need a scale above 1,024 to keep a coefficient above 1e-9 when the LP is loaded, which (16) leaves alone; and 35 generated lot-sizing models, not run again with (16), that a diagnostic build without that drop still answers worse than the same model in plain units, unexplained and not proven wrong. (21) to (25) landed as five commits up to [`c64f0a3de`](https://github.com/mark-lawrenson/HiGHS/commit/c64f0a3de665483f7fbdba07e89bb50422346123), with a waiver of the line that no model goes from right to wrong. Newly wrong and known: 26227, 36443, 71027, 102468, 107890 and 129280 (false infeasible), 44771 and 52510 (solve error). Traced by the substitution thread, not repeated by the coordinator: in 44771 and 52510 sparsify adds a multiple of one equation to another, and a point that misses the first within the tolerance misses the second by that multiple; an integer column with a coefficient below 1e-6 makes such a point possible. In 26227 sparsify leaves a term of 3e-10 that is dropped from an equation, whose sides stay, the case that (23) leaves out. 129280 is an older fault of the parallel-row rule, which upstream shares and (25) uncovers. The first two commits also broke, on their own older base: `eq-100124-651`, by (22), false infeasible with no number above 162, because the guard sizes its allowance by the current side of the row and not by its former size; 108404 (-6 for -7) and 124608 (false infeasible), by (22), with coefficients of 1e12 and more; and 121269, by (21), false infeasible, where an implied bound of 2.9999999999999996 is multiplied by 1e14. Built and not landed: `13e59a38d` for `eq-100124-651` and `020b0ac79` for 121269. 108404 and 124608 have no repair. The 374 that stay wrong are the next target: on a build with two more repairs 313 of them are still wrong, and `small_matrix_value=1e-12` gives a right answer on 277 of those and a wrong one on f20609. The cause isn't traced, and no other model was tried with that value.
- **Reopen if:** A new wrong answer from presolve turns up. The bank replays (1) to (4), (7), (8), (10), (11), the scaling and domination parts of (13), the first fault of (16), (14), (15), (18) and (20), with presolve on and off, in every gate, and unit tests hold (5) to (9), (11), (12), the same two parts of (13) and both faults of (16), (18), (19) and (20). For (16), start from noise that survives a restart or a sub-MIP. For (9), only `replay` and `repeated-blocks` run the stored entry under options that show the bug.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L57), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L67), [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L156), [`b0bb223`](https://github.com/mark-lawrenson/HiGHS/commit/b0bb223a4770d645337d49b463d59482c1d60f4a), [`cf31fce`](https://github.com/mark-lawrenson/HiGHS/commit/cf31fceb1c5529d61db82c839515e409cb3aa4bd), [96ad1462](https://ampcode.com/threads/T-01a28dfe-a085-733b-8fb3-79be884b6bea), [db242d40](https://ampcode.com/threads/T-01a28eea-d557-752d-a66a-aa21a8beef61), [c2d4a351](https://ampcode.com/threads/T-01a29a62-261a-72cf-9ac9-113c657b7895), [transportmoment](https://ampcode.com/threads/T-01a29a62-5469-7208-8691-1db7c13fddee)

### PRE-12 · Cheaper clique lookup · Killed

- **Theme:** Presolve
- **Proposed by:** not recorded
- **Cross-examined by:** rerun on rewritten neighbours, which overturned the first reading
- **Mechanism:** Answer "are these two literals in a common clique" with less work, keeping the tree the same.
- **Evidence:** The search is the same on original files, but 1.4 to 1.7 times slower on rewritten neighbours of one model.
- **Decision:** Killed. It rejects this lookup, and it is the standing example of a change that looks fine only on the files as they are.
- **Reopen if:** A new lookup is checked on neighbours first.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L40)

### PRE-13 · Presize the edge table in the clique rebuild · Killed

- **Theme:** Presolve
- **Proposed by:** Opus 5.5 (Presolve worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Reserve the hash table for clique edges at its final size, so that the rebuild does not grow it repeatedly. Also called: P11a.
- **Evidence:** Instructions in presolve at 1 thread on 66 allowed files: 0.9988 over the set. The best file is misc07 at −3.9%, and none reaches 5%. Reduced models are identical.
- **Decision:** Killed, below the bar. An earlier −6.0% was on a file that is now excluded.
- **Reopen if:** Folded into a full bulk rebuild (PRE-07).
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L110), [Presolve worker](https://ampcode.com/threads/T-01a2904c-f6d6-704b-bea5-46a495b2c2fd)

### PRE-14 · Keep row origins through clique merging · Killed

- **Theme:** Presolve
- **Proposed by:** Opus 5.5 (Presolve worker)
- **Cross-examined by:** none recorded
- **Mechanism:** A clique remembers the row it came from, and the rebuild forgets it. Keeping the origin might let merging delete more redundant rows. Also called: origin shadow count.
- **Evidence:** On 66 allowed files, the most rows any merge would delete is 11 of 245k; on 52 files it is none. With kept origins a row clique could delete itself against its own mapped copy, 2,652 to 12,051 times per pypsa file.
- **Decision:** Killed at the count. The reset is needed for correctness.
- **Reopen if:** Not worth another try without a different way to tell a clique from its own copy.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L111), [Presolve worker](https://ampcode.com/threads/T-01a2904c-f6d6-704b-bea5-46a495b2c2fd)

### PRE-15 · Faster member loop in clique merging · Killed

- **Theme:** Presolve
- **Proposed by:** Opus 5.5 (Presolve worker)
- **Cross-examined by:** none recorded
- **Mechanism:** In `runCliqueMerging`, test candidates against one marked neighbourhood instead of intersecting hash sets for each member. Also called: presolve m9.
- **Evidence:** Presolve CPU, best of 3: mzzv11 0.961 against a line of 0.90, mzzv42z 0.997, pypsa-eur-uc-50 0.976, irish 1.019. Reduced models are identical on 96 of 96 files.
- **Decision:** Killed by its line; the gates were not run. Raising the marking threshold gave nothing either.
- **Reopen if:** A subset index for clique subsumption is built, which the ledger names as untried.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L198), [Presolve worker](https://ampcode.com/threads/T-01a2904c-f6d6-704b-bea5-46a495b2c2fd)

### PRE-16 · Stop probing by its yield · Killed

- **Theme:** Presolve
- **Proposed by:** Fable 5.2 (roadmap oracle)
- **Cross-examined by:** the Presolve worker made the count
- **Mechanism:** Stop presolve probing when recent probes have found nothing: no fixing, deletion, clique or implication. Also called: probe-yield stop.
- **Evidence:** Work after the last useful probe is 1.0% by domain changes, 7.3% by clique entries and 3.1% by time over 7 set-packing models, against a line of 30%. Nearly all the yield is new cliques: on ab67-40-100, 6,963 of 7,011 useful probes give only cliques.
- **Decision:** Killed at its count: probing keeps yielding, so the rule would never fire early enough.
- **Reopen if:** The value of the cliques it finds can be judged. PRE-02 limits work instead of waiting for no yield.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L153), [roadmap](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130)

### PRE-17 · Presolve again at subtree entry · Killed

- **Theme:** Presolve
- **Proposed by:** not recorded
- **Cross-examined by:** repaired several times in the same thread before it was closed
- **Mechanism:** Presolve the node's problem before searching its subtree, by removing fixed columns and redundant rows or by splitting components. Also called: subtree re-presolve.
- **Evidence:** The best form removes only fixed columns. Median wall time over baseline is 1.1916 on neos-911970 and 1.1820 on neos18. Splitting adds 4.7% and 16.4% on its two best cases. Removing 1,487 redundant rows on neos18 cut instructions to 0.677, on one family.
- **Decision:** Killed (Sol 6.1): setup and audits cost more wall time than they save. One part is parked: deleting rows and basic slacks from the existing LU, whose cost per row was never measured.
- **Reopen if:** Row deletion from the live factor is shown to be cheap.
- **Links:** [ledger](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L169), [trial](https://ampcode.com/threads/T-01a291cd-b3ba-700a-9b73-9e51b31685ae)

### PRE-18 · Two-row bound strengthening in presolve · Killed

- **Theme:** Presolve
- **Proposed by:** not recorded
- **Cross-examined by:** Opus 5.5 measured it with an exact LP over every pair of rows
- **Mechanism:** Combine two rows to derive bounds that neither row gives alone. Also called: two-row presolve, `tworowbnd`.
- **Evidence:** After single-row propagation to a fixpoint, all row pairs together tighten 5 integer bounds on 19 long files, all on neos-3703351-marne.
- **Decision:** Killed by pre-screen: even a perfect version finds almost nothing on these files. An earlier exposure screen at tree nodes, M26, was closed separately and is in the Tree size theme.
- **Reopen if:** A new model set has many overlapping knapsack or equality rows.
- **Links:** [presolve and root probe](https://ampcode.com/threads/T-01a2979f-1f36-7708-ac2b-ef19a7f6a47c), [report](https://ampcode.com/artifacts/presolve-and-root-swing-probe-ae59c0ea-7eda-48c6-9f21-8d132621afcb)

### PRE-19 · Copy SCIP's presolve · Killed

- **Theme:** Presolve
- **Proposed by:** not recorded
- **Cross-examined by:** measured twice, by Fable 5.2 (roadmap) and Opus 5.5
- **Mechanism:** Give HiGHS the model as SCIP presolves it, to see whether SCIP's reductions are worth adding. Also called: SCIP presolve copy.
- **Evidence:** 18 files: 1.024 in wall time and 0.970 in LP iterations (count). SCIP's extra multi-row presolvers change almost nothing: statistics are identical on 16 files. The roadmap quotes 0.97 in time on the 11 models where the presolved size changes.
- **Decision:** Killed by pre-screen. The two figures differ in sign, because the second counts only the models that change, but neither shows a gain worth the work.
- **Reopen if:** A family appears where SCIP's presolved model is much smaller and the gain holds over several seeds.
- **Links:** [presolve and root probe](https://ampcode.com/threads/T-01a2979f-1f36-7708-ac2b-ef19a7f6a47c), [roadmap](https://ampcode.com/threads/T-01a28f9a-1ce6-72c8-a4e5-b78a97540130)

### PRE-20 · Split the model into connected components · Parked

- **Theme:** Presolve
- **Proposed by:** Neon
- **Cross-examined by:** an earlier Opus 5.5 count, D1, had looked at the same thing
- **Mechanism:** If the presolved model falls into independent blocks, solve each block alone and add up the results. Also called: connected-component decomposition, D1.
- **Evidence:** 17 of 19 long files stay a single component at the root. Only neos-1430701 has 4 components that are not trivial. D1 found splits on 4 files, covering at most 2.9% of the nonzeros. The census (MEAS-13) then found eight permitted files whose largest part has at most half of the columns after presolve: bts4-cta, neos-1516309, neos-3075395-nile, neos-3696678-lyvia, neos-4703857-ahuroa, nsa, sorrell8 and vpphard2. Counted with a driver on `1e69b7909`, 8 threads, seeds 301 to 305, parts over whole: nsa 0.003 in LP iterations; by final gap at 1,800 s bts4-cta 0.568, sorrell8 0.250 and vpphard2 0.250, the last two at the floor of the rule. Mean 0.105, and 0.329 without nsa. neos-4703857-ahuroa is left out, because presolve gives a wrong bound on it (PRE-11, item 14), and three files need no tree. Files whose largest part holds most of the model gain nothing: neos-1430701 1.022, neos-1442119 1.000. On sorrell8, the one file with copies in number, symmetry handling (SYM-09, SYM-11) reads 0.931 on the whole model.
- **Decision:** Meets its count line of 0.80 with two files below 1. A gain on one structure, not a broad speedup. Parked, because the rule for one structure needs two files that were not run, and a search found one. 428 more public files were taken from older MIPLIB sets and the MIPLIB 2010 contributions, all checked against the sealed lists, presolved with `2c8e54013` and not solved. 368 could be counted, 52 have the size of a known MIPLIB file and were skipped, and 8 could not be read or presolved in 10 minutes. Of the large contributed folders that hold one family each, six files were taken. The one that qualifies is a pseudo-Boolean rewrite of the linear program recipe, with 8 parts and 39.9% of the columns in the largest; it is an artificial model. A rewrite of fome11 just misses, with 50.01% in the larger of two parts. Six small neos files related to neos-1430701 have 62.7% in one part. Code for this must round the integers of each part and check the point on the original model: the driver did not, and a miss of 2.4e-7 times a coefficient of 1e12 broke rows after postsolve.
- **Reopen if:** A user or a benchmark brings two or more models, not run before, whose largest part has at most half of the columns after presolve.
- **Links:** [census](https://ampcode.com/threads/T-01a296ee-d251-718f-9d70-547374f0e78c), [count](https://ampcode.com/threads/T-01a29dd6-f358-7304-b114-64bde0174dcb)

### PRE-21 · Clique-aware row activities · Killed

- **Theme:** Presolve
- **Proposed by:** Neon
- **Cross-examined by:** none recorded
- **Mechanism:** At most one binary of a clique can be 1, so a row that contains several has a tighter activity bound than HiGHS computes. Cliques that are the row itself give nothing new. Also called: non-self clique row-activity tightening.
- **Evidence:** A root census on 19 allowed long files found 12 bound changes in all.
- **Decision:** Killed by pre-screen.
- **Reopen if:** A model family has knapsacks over many overlapping cliques. The census covered the root only, not nodes.
- **Links:** [census](https://ampcode.com/threads/T-01a296ee-d251-718f-9d70-547374f0e78c)

### PRE-22 · Implied integrality from network structure · Killed

- **Theme:** Presolve
- **Proposed by:** Opus 5.6 (speedup oracle)
- **Cross-examined by:** Fable 5.2 measured the ceiling on the unchanged path
- **Mechanism:** Continuous columns that form a network matrix with integral data must be integral at a vertex, so the objective may be integral too and nodes can be cut off by rounding. Also called: `NETINT`, network implied integrality.
- **Evidence:** It applies: 252 continuous columns on ran12x21 and 169 on ran13x13. Node ratios swung both ways across seeds, on five network files and three corpus files. LP iterations on seeds 0 and 1: ran13x13 0.84 and 1.25, ran12x21 1.10 and 0.79, g200x740 0.54 and 1.19, mc7 1.00 on both. A shadow count on four files, 1 thread, 3 seeds, found that rounding would remove 2.26% of node evaluations but only 0.37% of LP iterations (at most 0.82%).
- **Decision:** Dropped by the oracle as too small or too noisy. The later shadow count settles it as too small, whatever the noise.
- **Reopen if:** It is combined with the network cuts of CUT-05, which find the same structure.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231)

### PRE-23 · Pass local continuous fixings to the node LP · Killed

- **Theme:** Presolve
- **Proposed by:** Astra 6.3 (performance oracle)
- **Cross-examined by:** gpt-6.2-sol repaired the replay and checked the two disputed prunes exactly
- **Mechanism:** Propagation at a node can fix continuous columns that the node LP still treats as free. Pass the fixings on and the LP needs fewer pivots. Also called: M29.
- **Evidence:** Isolated replay on 14 development models: pivots saved +2.580%, CPU −1.228%, a loss. Proving the fixings cost 38.997 s, against 27.028 s saved in the LPs.
- **Decision:** Killed: it is valid but costs more than it saves. The two status changes that stopped the first run were correct prunes.
- **Reopen if:** The fixings come for free from work that is done anyway.
- **Links:** [first screen](https://ampcode.com/threads/T-01a278b5-a192-7115-b721-e17ac44ea70e), [repair](https://ampcode.com/threads/T-01a27942-e8ab-7795-a289-2c5604b03682)

### PRE-24 · Skip blocks of row entries in propagation · Killed

- **Theme:** Presolve
- **Proposed by:** Astra 6.3 (performance oracle)
- **Cross-examined by:** none recorded
- **Mechanism:** Split each row into blocks of 16 entries and skip a block when a cheap bound shows that no entry in it can be tightened. Also called: M30, propagation block skipping.
- **Evidence:** 14 models: 35.45% of visited entries could be skipped, but the net whole-solve CPU is 0.09104% against a line of 10%. No family reaches 5%.
- **Decision:** Killed at the shadow screen, with no replay.
- **Reopen if:** Propagation over long rows becomes a large share of CPU on a new model set.
- **Links:** [screen](https://ampcode.com/threads/T-01a278cd-713b-774d-bb7f-fd61b865561b)

### PRE-25 · Tighten continuous and general-integer bounds with LPs (OBBT) · Killed

- **Theme:** Presolve
- **Proposed by:** Fable 5.2 (tree and LP oracle)
- **Cross-examined by:** Astra 6.3 audited the logs and narrowed the claim; Opus 5.6 reran it without the lost incumbents and restarts; Opus 5.6 (reformulation thread) measured its ceiling and a cheap form
- **Mechanism:** Minimise and maximise each column over the whole LP with a cutoff row, and keep the tighter bounds. Better bounds might give a stronger root. The cheap form bounds only columns that are the big-M of a switched row. It stops each LP after 100 dual simplex iterations, takes HiGHS's own root incumbent as cutoff, and restarts if at most 95% of the range is left. Also called: OBBT, optimality-based bound tightening, truncated bounding.
- **Evidence:** Done offline with the best printed incumbent as cutoff, which was not always the optimum, 1 thread, 12 of 19 long files complete. Many columns tighten (591 of 1,364 on aflow40b), but tightening changed the root on only 2 of 12 files, mkc1 and neos-3703351-marne. On mkc1 it moves from -611.85 to -609.39 (optimum -607.21). There, with the cutoff that the root heuristic finds, nodes fall from 2500, 955 and 1703 to 737, 781 and 804, but time does not improve. On neos-3703351-marne the dual bound stays put, yet LP iterations fall from 51,399 to 7,033 and it solves at the root, after 7,648 offline LPs. The rerun covers seeds 0-4, mkc1 with heuristics off (the optimum was not given to the search, see MEAS-10) and marne in the default search, as LP iterations over the original, then with the bound LPs counted. marne: 0.08 and 1.49 with a cutoff 0.003% above the optimum, 0.74 and 3.94 at 1%, 0.85 and 3.85 at 10%, 0.71 and 1.89 with none. mkc1: 0.39 and 0.59 with a near-optimal cutoff, 0.59 and 0.78 with the root heuristic's, which is better on 3 of 5 seeds. **Cheap form**, stack `c61db4b3b`, 8 threads, seeds 40 to 42, LP iterations over the 12 long files that have such columns: 1.023 (0.924 to 1.133) with the cost of the bounds and the restart, 0.946 (0.893 to 1.002) without it, and no file with its own interval below 1. On aflow40b it fixes 533, 504 and 440 of 1,325 binaries, and HiGHS's own root restart fixes 533, 502 and 447 from the same incumbents. On marne its bounds cost 1 to 4% and shorten nothing. **Ceiling**, same build, or `cd74be790` where the optimum is given, seeds 40 and 41, every bound that the root LP proves given away free: 0.853 (0.629 to 1.157) over 17 long files without a cutoff, and 0.982 (0.914 to 1.055) without marne. With the optimum given to both arms 0.617 (0.389 to 0.980) over 16, and 0.650 (0.401 to 1.053) without marne. **Price:** where bounds change, the bound LPs take a median of 1.1 times the LP iterations of the solve without a cutoff and 3.1 times with the optimum. With it only mine-90-10 (0.82, no cutoff) and noswot (0.92 and 0.97) stay below 1. **Reach:** the free bounds move the root LP on 2 of 18 long files, the two mine files, and on 5 of 17 with the optimum. A pilot with the root's reduced costs as bounds on continuous columns, 1 thread, 20 corpus files: 0.990 (0.875 to 1.120), and 1.017 (0.911 to 1.136) on the six above 20,000 iterations.
- **Decision:** Stays killed, on cost and on reach. The cheap form is the only one a solver could run today, and it missed its line: at most 0.90 with the cost, and three files with their own interval below 1. The ceiling isn't a prize to be had. With the optimum it leans on three files, ab67-40-100 (0.08, one seed only), mine-166-5 (0.09) and marne (0.28), and reads 0.889 (0.741 to 1.066) without them. It also needs an incumbent that nobody has at the root. Without a cutoff nothing is left without marne.
- **Reopen if:** The bounds become almost free. Given an incumbent close to the optimum at the end of the root, the bound LPs and the restart together may cost at most 11% of the LP iterations of the solve for the ceiling to read 0.90, and 20% to break even, over the 14 files whose own solve takes 5,000 LP iterations or more. On the 11 of them where bounds change they cost a median of 2.8 times the solve, and they would have to be about 33 times cheaper. Without a cutoff no price is low enough once marne is left out. Or a model class shows a clear root gain.
- **Links:** [thread](https://ampcode.com/threads/T-01a29ae6-da1b-72fa-a650-85fd55a72aba), [audit](https://ampcode.com/threads/T-01a29ae6-73f6-70b6-9b05-76fe3aa5f3c1), [Opus 5.6 round two](https://ampcode.com/threads/T-01a29a58-1a34-74f1-b934-8ec7ac249231), [ceiling and cheap form](https://ampcode.com/threads/T-01a2a1b4-0f40-7562-a73f-8a761b64c371)

### PRE-26 · Telescoped knapsack rows for cumulative formulations · Killed

- **Theme:** Presolve
- **Proposed by:** Fable 5.2 (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) read the pass and rescored the mining and census runs from the raw logs
- **Mechanism:** Capacity rows on differences of cumulative integer variables, `sum a_i (x_i,t - x_i,t-1) <= u_t`, hide a knapsack. Presolve adds the sums over time before its first reduction. A row joins a chain only if its negative entries are exactly the positive entries of the row before it. Coefficients are copied, the right-hand side is rounded up if the sum is not exact, and sums that the column bounds imply are left out. The sums are implied, so the LP bound stays. Also called: telescoping, implied cumulative knapsack.
- **Evidence:** Built as `presolve_telescoped_rows`, 8 threads, seeds 3-7, LP iterations: mine-166-5 0.215 (0.164 to 0.283), mine-90-10 0.668 (0.564 to 0.792). The gate was chosen after runs on both, so they show only that it works where it was designed. Same path on the other 67 allowed files. A looser gate adds 4,282 rows to lectsched-4-obj for 0.953 (0.373 to 2.436) and was dropped. Outside mining: the frozen census line fails. 18 files, seeds 8-12, 30 minutes: mean 0.9642, no file with its own interval below 1, where two were needed; none is worse beyond noise and all answers agree. The four rmine files, also mining models, show no clear gain. By the worker's check after scoring, on seven files the model already holds a row that implies every added one.
- **Decision:** Killed as built by the one-structure rule: it had the files and failed on them. The family `cumulative` stays. The pass goes into no further stack; `staged/all-978` holds it switched on, so a reading of that branch includes the two mining files it was designed on. All gates pass, so the pass is correct; it is not shown to help outside the two files it was designed on. `long-bench` draws leave rows out, which can break a chain, so `speedup` will show less. The pass tries one predecessor for each row; on decomp1 that is the other half of an equality, and it misses the chain.
- **Reopen if:** Permitted files turn up that have the chain, do not already hold the cumulative rows, and get past the root in the time limit, enough of them for a fresh line. nucorsav is one unrun candidate; the structure was seen there after presolve, and the pass runs before. A new version should first skip sums that an existing row implies.
- **Links:** [build](https://ampcode.com/threads/T-01a29ce3-cbf4-774d-b191-86da5b4972fd), [oracle](https://ampcode.com/threads/T-01a29c9e-ea12-732c-92e4-0d342b528101), [census](https://ampcode.com/threads/T-01a29d44-abb3-7239-ad28-9fd8553765e3), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66)

### PRE-27 · Tighten variable upper bound coefficients with the LP · Killed

- **Theme:** Presolve
- **Proposed by:** Fable 5.2 (tree-size oracle)
- **Cross-examined by:** Opus 5.6 (reformulation thread) found the fault in the first count and repeated it
- **Mechanism:** In each row `x <= u*y`, replace u by the largest x the LP relaxation allows, with the objective cutoff as a row. Close to PRE-25.
- **Evidence:** Counted again on 2026-12-23, because the first count was wrong. Its script, `vubtight.py`, set the cost back before it read the model status. That clears the status, so it skipped all 3,209 rows and printed 0. The old "0 of 3,209 with or without the optimum as cutoff" is withdrawn. With the status read first, on the same five files and LPs: without a cutoff 0 of 3,209 rows tighten. With the optimum as cutoff 595 of the 740 rows of g200x740 tighten and 119 of them are at least halved, and none of the 2,469 rows of qiu, ran12x21, ran13x13 and mc7 does. Worker's count.
- **Decision:** Stays killed, now because of reach and price: without a cutoff the LP tightens nothing, and with the optimum it helps one file of five. What that is worth on g200x740 stands in PRE-25: all bounds at the optimum cut its LP iterations to 0.38 and cost 3.1 times the solve, and the cheap form at the root's own incumbent reads 0.98 (0.57 to 1.69) with its cost.
- **Reopen if:** A model class turns up whose flows the LP alone, without a cutoff, keeps well below their arc capacities. For a form with a cutoff, the price in PRE-25 applies.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29c9e-ea12-732c-92e4-0d342b528101), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66), [new count](https://ampcode.com/threads/T-01a2a1b4-0f40-7562-a73f-8a761b64c371)

### PRE-28 · Lifting for probing · Killed

- **Theme:** Presolve
- **Proposed by:** Fable 5.2 (tree-size oracle)
- **Cross-examined by:** the coordinator (Opus 5.6) rescored the counts from the raw logs; Opus 5.6 (reformulation thread) ran the second level
- **Mechanism:** The upstream option `mip_lifting_for_probing`, off by default, lifts row coefficients with what probing learns. Level 0 changes only coefficients that a row already has, and level 1 may add new ones.
- **Evidence:** Level 0: 1 thread, optimum given, sub-MIPs and feasibility jump off, seed 0, 17 files, LP iterations over default: 1.048, with 12 files unchanged. aflow40b 1.11, noswot 1.09, neos-1430701 2.20, mkc1 0.92, qiu 0.91. Level 1: stack `c61db4b3b`, 8 threads, seeds 60 to 64, on the four files where a count without a solver found lifts on at least 15% of the rows, neos-885086 left out beforehand for its spread. LP iterations over default 1.79 (0.31 to 10.2), against a line of 0.95 for more files. neos-1430701 9.23 (4.87 to 17.5), ic97_tension 1.11 (0.69 to 1.80), mod011 1.00 (1.00 to 1.00). neos18 can't change, because HiGHS looks for lifts only if 2% of the columns are continuous; without it the mean is 2.17.
- **Decision:** Killed at both levels. The files that it changes lose more than they gain, and the files chosen to favour level 1 lose most.
- **Reopen if:** More seeds on mkc1 and qiu show a gain at level 0. The second level has been tried and is no longer a reason.
- **Links:** [oracle](https://ampcode.com/threads/T-01a29c9e-ea12-732c-92e4-0d342b528101), [roadmap](https://ampcode.com/artifacts/tree-size-5x-roadmap-3c574cd5-5ecf-4bfe-b3bd-f8768ad49d66), [second level](https://ampcode.com/threads/T-01a2a1b4-0f40-7562-a73f-8a761b64c371)

### PRE-29 · Raise knapsack weights to what the capacity can really use · Parked

- **Theme:** Presolve
- **Proposed by:** Opus 5.6 (toy gap study)
- **Cross-examined by:** none recorded
- **Mechanism:** In a knapsack row, raise a weight to the capacity minus the largest sum that the other weights can reach in what is left beside it. No integer point is lost and the LP relaxation gets tighter. Close to PRE-18, PRE-21 and PRE-26. Also called: weight lifting.
- **Evidence:** Worker's figures, prototype on `adf216d8f`, 1 thread. 72 fresh generated models in 6 families, seeds 0-1: LP iterations 0.70 (0.52 to 0.95). Two families give the gain, at 0.14 and 0.78; the other four read 0.98 to 1.10. Of 69 allowed files after presolve, 11 have a row it can read and four a weight it can raise (gen, mod010, mitre, neos-3437289-erdre). All four solve in one node with it and without it, seeds 0-2.
- **Decision:** Parked with its prototype. No allowed file can show a gain. The census finished without meeting the reopen line: of 38 files with a weight to raise, 18 need a tree, and only mkc among them has uneven weights in bin-packing rows. 11 files were undecided at 600 s.
- **Reopen if:** The structure census (MEAS-13) finds at least two permitted files that need a tree and have bin-packing rows with large, uneven weights.
- **Links:** [study](https://ampcode.com/threads/T-01a29cd7-a726-7594-b94f-ccd379aa96f1)

### PRE-30 · One work budget for probing that grows with what it finds · Killed

- **Theme:** Presolve
- **Proposed by:** Opus 5.6 (presolve thread)
- **Cross-examined by:** the coordinator (Opus 5.6) read the brief only
- **Mechanism:** Replace the two counters that stop probing outside sub-MIPs. A probe that removes nothing is charged its work; each removed column adds 2 nnz to the budget and each new clique 100. PRE-02 only cuts probing short and PRE-16 stops by yield. Also called: earning budget, `probing-work-budget`.
- **Evidence:** `7910e5b93` on `43b7b8e45`, not pushed; columns and CPU rescored by the coordinator. The count line, read once on one thread: of 78 files not used before, 70 gave a reading, and their presolved columns fall to 0.965 (0.925 to 0.994), or 0.979 (0.952 to 0.996) without neos-876808, against 0.985. **Pooled presolve CPU is 1.491, against 1.45: missed.** 28 files change and 7 lose 5% or more of their columns. bab3 alone adds 177 s, and without it the CPU is 1.252. On bab3 one round of 197,901 probes took about 170 s and removed 1.5% of the columns. The budget ended at ten times the work done, and 98% of it was credit for removed columns. Earlier, on `cece0c955`: LP iterations 0.876 (0.716 to 1.044) on 27 files whose size changes, and 0.940 without neos-932721, not shown.
- **Decision:** Killed as built, by the line registered before the run. The credit for a removed column grows with the nonzeros of the model, so on a large model a few columns pay for minutes of probing. The count came first and failed, so LP iterations on seeds 31 to 35, the gates and the repeats at 8 threads were not run. Files that keep their size but change path, such as air03, were never measured.
- **Reopen if:** The credit depends on the share of the model that a column is, not on its nonzeros, with constants chosen on files already seen, and the same count line is met on permitted files that no version has run on.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-c940-77e7-8a82-450a195845cc), PRE-02, PRE-16

### PRE-31 · Factor repeated row parts through a new column · Parked

- **Theme:** Presolve
- **Proposed by:** Opus 5.6 (presolve thread)
- **Cross-examined by:** none
- **Mechanism:** When many rows share the same part, define one new column equal to it and use the column in each row, which removes nonzeros.
- **Evidence:** Worker's figures. 53 of 162 permitted files could lose 10% or more of their nonzeros. CPU of node LPs on 36 affected files: 0.929 (0.820 to 1.044), and 0.962 without bppc6-06.
- **Decision:** Parked: no saving is shown, and one file carries most of the mean.
- **Reopen if:** A model class turns up where the shared part is large and node LPs dominate the time.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a085-c940-77e7-8a82-450a195845cc)

### PRE-32 · Replace x by y when y = 1 makes the only blocking row redundant · Active

- **Theme:** Presolve
- **Proposed by:** Opus 5.6 (essay-leads worker), from popso v0.7.0
- **Cross-examined by:** the coordinator (Opus 5.6) read the patch and found no fault; the counts are the worker's
- **Mechanism:** `HPresolve::dualFixing` replaces a column with one blocking row by a binary of that row if the row is redundant with the binary at 0, as in `x + y <= 1`. The mirror, `x <= y`, is not tested; the paper the code follows (Achterberg et al. 2020, section 4.4) states only the first. Also called: dual aggregation onto a variable upper bound.
- **Evidence:** After presolve by `2ce5c51e0`, 18 of 434 permitted MIPLIB files hold such a column. With the patch, presolve leaves 19% fewer rows on neos-3696678-lyvia, 6% on neos-555343 and 5% on neos-555424, and changes the others by 1% or less. No file was solved with it.
- **Decision:** Waits for the repair of dual fixing, which edits the same function. Then it needs a generated family that holds the pattern, all gates, and LP iterations below 1.00 on the 18 files, 8 threads, seeds 31 to 35, with no model flagged at 1.25. It can only join a batch.
- **Reopen if:** Not applicable while active.
- **Links:** [thread](https://ampcode.com/threads/T-01a2a0a0-4b2d-720d-871c-a71036dc6872), PRE-11
