# Rust port

See [Research directions](../DIRECTIONS.md) for the index, the statuses and the rules.

### RUST-01 · Rust speed milestones 1 to 5: simplex loops, cut loops and factor solves · Parked

- **Theme:** Rust port
- **Proposed by:** Opus 5.5 (Rust lead)
- **Cross-examined by:** the lead timed the chain with a byte-identical copy as control
- **Mechanism:** Remove bounds checks and pointer reloads by giving the compiler slices of known length, in safe Rust only. Also called: m1 to m5, speed-m1, `fd5bf1c`, `91e40ff`, `0e79856`, `9fc2601`, `7350e53`.
- **Evidence:** 1 thread, identical paths. Milestone 1 cut instructions on mik-250 by 4.1%, and milestone 4 cut h50x2450 by 2.27%. The whole chain in time: mik 0.975 (0.961 to 0.986), 17 long models 0.986 (0.975 to 0.997), h50 0.990 (0.971 to 1.008).
- **Decision:** Parked with the lane, not rejected, and not pushed. About 1.5 to 3% faster, less than the instruction saving suggests. Six long models are untimed.
- **Reopen if:** The Rust lane resumes. Then time those six models and choose milestone 6 from the profile.
- **Links:** [ledger L167](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L167), [ledger L318](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L318), [ledger L319](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L319), [ledger L320](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L320), [ledger L321](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L321), [ledger L322](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L322), [Rust lead](https://ampcode.com/threads/T-01a27b8a-8408-7464-b8e6-49174cff7586)

### RUST-02 · Keep porting the C++ gains to Rust · Parked

- **Theme:** Rust port
- **Proposed by:** the owner's direction; decided by the coordinator and the HiGHS Research Space
- **Cross-examined by:** a benchmark of the two languages on identical paths
- **Mechanism:** The Rust port follows C++ decision for decision, so every C++ gain must be ported again. Porting later in one batch saves that repeated work. Also called: Rust lane, parity ports, `rust` at `311d462`.
- **Evidence:** On identical paths Rust takes 1.131 (1.102 to 1.159) of the C++ time at 1 thread, on 23 long models and 3 seeds, from 32% more instructions. At 8 threads the long benchmark read 1.1549 (1.1326 to 1.1792), with equal nodes and LP iterations on every pair both concluded.
- **Decision:** Parked on 2026-12-20 so that the workers could go to the C++ tracks. Correctness ports pause too, unless one changes an answer that the C++ evidence depends on.
- **Reopen if:** Someone with the authority to set direction decides so, once C++ gains have accumulated. Presolve milestone 2 and everything later is not ported.
- **Links:** [ledger L66](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L66), [ledger L157](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L157), [ledger L166](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L166), [ledger L167](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L167), [ledger L204](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L204), [Rust lead](https://ampcode.com/threads/T-01a27b8a-8408-7464-b8e6-49174cff7586)

### RUST-03 · Rust port in safe code with the same search path as C++ · Landed

- **Theme:** Rust port
- **Proposed by:** Astra 6.3 led the port first; Opus 5.5 took it over
- **Cross-examined by:** a full run on 240 benchmark models, approved by the owner once and not used for tuning
- **Mechanism:** A port of the solver without `unsafe`, held to the same answers, nodes and LP iterations as the C++ build. Fixes for time limits, HiPO stalls, wrong cuts and presolve order were ported one by one. Also called: `rust` branch, parity rounds, `d757a1a`, `bf43d63`, `311d462`.
- **Evidence:** 240 models, 600 s, 1 thread: Rust solved 107 and C++ 111, with no panic or wrong answer in 480 solves. Seven "Solve error" exits were then fixed. At `5b2b667` all 50 corpus models match C++ in status, nodes and LP iterations at 1 thread.
- **Decision:** Landed on the `rust` branch of the fork, not on master. It matches C++ `0fe00a0` and no later version.
- **Reopen if:** Not needed; landed. New ports wait for RUST-02.
- **Links:** [ledger L52](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L52), [ledger L58](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L58), [ledger L60](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L60), [ledger L62](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L62), [ledger L63](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L63), [ledger L64](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L64), [ledger L65](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L65), [ledger L66](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L66), [ledger L242](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L242), [ledger L243](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L243), [ledger L247](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L247), [Opus lead](https://ampcode.com/threads/T-01a27b8a-8408-7464-b8e6-49174cff7586), [Astra lead](https://ampcode.com/threads/T-01a278c4-41c6-770d-b831-9d302686ecb5), [240 models](https://ampcode.com/threads/T-01a287fa-bbe2-77d0-9bdd-646f80db9028)

### RUST-04 · Opportunistic parallel search in Rust · Landed

- **Theme:** Rust port
- **Proposed by:** Opus 5.5 (Rust lead), porting the C++ option
- **Cross-examined by:** compared with C++ with the option off
- **Mechanism:** Port `mip_opportunistic_search`, which ends a parallel round early, with a shared atomic count in safe Rust. Also called: `ff5e7a5`.
- **Evidence:** `speedup t8` against the Rust version before it: long 0.897 (0.857 to 0.935) over 2 rounds and 32 pairs. With the option off, the path equals C++ on 23 of 23 long models at 1 and 8 threads.
- **Decision:** Landed on the `rust` branch as an option, off by default. Rust takes 2 to 22% longer than C++ at 8 threads.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L56](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L56), [`ff5e7a5`](https://github.com/mark-lawrenson/HiGHS/commit/ff5e7a5)

### RUST-05 · Cheaper Rust builds and inner loops, same path · Landed

- **Theme:** Rust port
- **Proposed by:** Opus 5.5 (Rust speed hillclimb worker)
- **Cross-examined by:** each step was timed against C++ `18689e8` or the previous Rust version
- **Mechanism:** Four steps: skip locks nobody contends for, build with full link-time optimisation, stop copying the whole clique table in presolve, and slice the factor arrays once per solve. Also called: `29221e3`, `4721678`, `f86c582`, `eddc38c`.
- **Evidence:** The Rust to C++ ratio at 1 thread fell from 1.165 to 1.130 with the locks, and from 1.149 to 1.114 with the build change. On one large model presolve's first line came at 32 s instead of 474 s. The factor slices gave 0.977 (0.963 to 0.992) at 1 thread.
- **Decision:** All four landed on the `rust` branch.
- **Reopen if:** Not needed; landed.
- **Links:** [ledger L245](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L245), [ledger L246](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L246), [ledger L248](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L248), [ledger L249](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L249), [hillclimb](https://ampcode.com/threads/T-01a287f9-abc4-76e7-af15-0b97b86514f1)

### RUST-06 · Interleaved factor rows and a faster floor in Rust · Killed

- **Theme:** Rust port
- **Proposed by:** Opus 5.5 (Rust speed hillclimb worker)
- **Cross-examined by:** none recorded
- **Mechanism:** Store each index of L beside its value, and round with a floating-point version of `fast_floor` that gives the same bits as C++.
- **Evidence:** Instructions at the roots of three models, same path: interleaved rows -0.2%; `fast_floor` -1.3% on pg, -0.3% and -0.2% on the others.
- **Decision:** Rejected without timing, because both are under the 1% bar. The hyper-sparse solve loses its time in loops that read only indices, so moving the values does not help. The remaining excess is under 1% per function.
- **Reopen if:** A profile shows one function that carries several percent of the gap.
- **Links:** [ledger L244](https://github.com/mark-lawrenson/mip-torture/blob/57f05b955b68ca40be26070ebb1eea1d1b22f580/experiments/README.md?plain=1#L244), [hillclimb](https://ampcode.com/threads/T-01a287f9-abc4-76e7-af15-0b97b86514f1)
