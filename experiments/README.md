# Solver experiments

Search before repeating a trial: `git grep -inE 'clique|stuffing|rejected' -- experiments`.
Record losses and inconclusive trials alongside wins. The [TransitionZero screen](transition-zero.md)
lists ideas still waiting for a measurement.

| Decision | Change and hypothesis | Evidence and next step |
| --- | --- | --- |
| Accepted | `335ca35` → `e6a8d86`: reuse dual workspace, streamline infeasibility and cut checks, pair dense row pricing to reduce cost per iteration. | 188,371 correctness cases, no skips. Long ratios 0.9596 and 0.9699, seeds 14480351874079429821 and 38471. The first three changes alone did not repeat. No historical work counters. [Intervals and controls](../README.md#results-so-far). |
| Rejected | Mechanical: cheaper clique lookup should preserve the tree. | Same search on originals, but 1.4–1.7× slower on rewritten neighbours of one model. Check neighbours before repeating. [Source](../README.md#results-so-far). |
| Rejected | Algorithmic: change branching or heuristic budgets to reduce tree size. | Gains stayed within random-seed variation. No archived node counts. [Source](../README.md#results-so-far). |
| Deferred | Mechanical: [TZ #38](transition-zero.md#38-hash-powers) precomputes hash powers during presolve. | Estimated saving: 0.093% of MIP solve CPU. Three LPs account for 70% of the Netlib opportunity. Check other LP families first. |
| Deferred | Mechanical: [TZ #9](transition-zero.md#9-serial-hipo-scratch) reuses HiPO scratch buffers. | Allocation took 0.25% of Netlib and 0.27% of PyPSA solve time. Require a passing LP gate and fresh evidence of higher setup costs. |
| Deferred | Mechanical: [TZ #49](transition-zero.md) avoids rescanning unchanged singleton columns. | Identical reduced models on 63 inputs, but only 0.039% of MIP presolve CPU in the target. Profile larger LPs before a timed trial. |
| Accepted | HiPO stack `0592079` → [`9dd2cb4`](https://github.com/mark-lawrenson/HiGHS/commit/9dd2cb4ad2677b3eeb4ae16f12f41727d5046255): staged symbolic ordering, fused and refined factorisation, permuted pattern reuse, hoisted supernode solves. Same answers, less time. | Byte-identical to staged ordering alone on 39 LPs. `hipo-corpus` 0.7955 (0.747–0.851), `hipo-bench` 0.8743 (0.8724–0.8764), `hipo-energy` 0.8529 (0.8082–0.9059), `hipo-holdout` once 0.7734 (0.7343–0.8168). [Results](../README.md#hipo-the-interior-point-lp-solver). |
| Accepted | Correctness: fix upstream HiPO wrong answers, errors and no-answers, `ada5b4b` through `18689e8`. LP claims of infeasibility need a Farkas certificate; stalls and blown-up directions are repaired inside the IPM; no simplex fallback overrides `run_crossover=off`. | Each fix changed only its own bank entries from fail to pass on OpenBLAS and reference BLAS at 32 and 64 bits. `run hipo`, `hipo-ref` and `hipo-ref64` seeds 7–10 clean; `hipo-bench` and `hipo-corpus` never slower. Open: time limit `ea704d42`. |
| Rejected | Algorithmic: HiPO system choice plus a fresh IPX restart (S+P), with a stall guard for repriced `pypsa-de-sec`. | Guard v3 fixed both timeouts, but `hipo-energy` read 0.8643 (0.7822–0.9402) after 4 rounds, no difference. Its spread caps the verdict at 1.004 even if the target file reached 0.66. v4 (immediate NE restart) was slower. Patch kept; reopen only with a change that wins across energy. |
| Rejected | Mechanical: carry steepest-edge weights with node bases (Track A), skip unchanged dual computation (Track B). | A: long 1.036 (0.893–1.198), larger trees on `air04` and `mas76`, repair ceiling 0.901. B: removable share ≤ 2% + 1.1%. |
| Rejected | Algorithmic: tableau node budget for cut aggregation (Track C), alone and with probing undo and presolve RHS scaling. | Long 0.9561 and 0.9852, no difference; `neos-1456979` 1.65× slower every time. Held as components. |
| Rejected | Stop rules met before timing: strong-branching lookahead (ceiling 2.7%), sparse FTRAN-DSE closure (L+U work 0.64), HiPO→crossover hand-off (pushes cost more than they save), HiPO pattern reuse and solve kernels alone (`hipo-corpus` 0.99 and 0.95), SCIP cut-class attribution (best family 2.7 points), separation kernels (0.9–2.4% of solve). | Each stopped on its own rule. The path-identical HiPO pieces were folded into the HiPO stack above. |
| Measured | Real `threads=8` against `threads=1`, HiGHS `2090a8e`, 23 long MIPs, 8-core orb. | 1.61× geomean, 1.51× where simulation bounded it at 2.69×. Same work as simulated, but only 2.75 of 8 cores busy; `pg` and `cod105` slower. All 46 runs optimal and repeatable. Parallel lane opened to fix the idle time. |
| Measured | Correctness, Rust: one full run of the 240 MIPLIB 2017 benchmark models (Mittelmann's set) on `rust` [`d757a1a`](https://github.com/mark-lawrenson/HiGHS/commit/d757a1a683ee834fb16c1cc3c1075e64dc125312), with C++ `18689e8` under identical settings for context. Human-approved exception; no tuning on these models. | 600 s, 1 thread, 8 pinned cores. Rust solved 107, C++ 111; 0 panics, signals or wrong answers in 480 solves, every point audited and checked against the published optima. Rust: 7 deterministic "Solve error" exits and 1 unset iteration limit, sent to the Rust lane. Both builds and upstream 1.16.1 overrun the time limit in root rounding propagation on one model; C++ also on another. Not a speed verdict. [Details](../README.md#the-rust-port-on-the-full-miplib-2017-benchmark). |
| In progress | Parallel, now the primary target: 8-thread wall clock. Prepare up to 8 nodes per worker per round instead of 2 (fork `18689e8`), deterministic. | Pooled over 8 × wall on the 23 long MIPs: busy 31%, waiting at the round barrier 28%, serial outside the tree 24%, ramp-up 13%. Direct runs 0.947 geomean with identical repeats; `speedup t8`: bench-t8 1.001 and corpus-bench-t8 0.989 not slower, long-bench-t8 0.968 (0.913–1.019) on 11 pairs, not shown. Kept as the base for a work budget or node hand-out at the barrier. |
| In progress | Algorithmic: give cold dual simplex a deterministic work budget, then hand LPs without a basis to HiPO with crossover. | Counter fitted outside the test LPs; on 29 LPs of 5 s or more, 0.655× with worst 1.01× and none under 5 s moved, after one pre-registered floor repair. Gate: new solver-chooses LP batteries. |
| Rejected | Mechanical: carry dual steepest-edge weights across cut rounds (fork `18689e8` + `a5fdeec`, with staleness recompute and density carry). | New-row weights match a recompute to 1e-15; the saving is 1–10% of solve. `bench` 1.0045, `corpus-bench` 0.931, long 1.074 (0.912–1.295), all no difference; `mip-energy` 1.216 (0.958–1.753) on 8 pairs, leaning slower: the carried weights move the search path (gasprod1-2 and a pypsa model go unsolved at 300 s), and on `mc11` the tree follows last-bit weight differences. light, wide and gate clean. Parked; patch kept. |
| Rejected | Algorithmic: better multi-row path aggregation in the cut separator, where SCIP wins on tree size. | Scoped only, fork `18689e8`, SCIP 10.1.0, 23 long models, 80 runs: oracle lift 2.3% of solve, −3.8% after seed noise; adding all SCIP aggregation cuts is 12.1% slower. SCIP's cuts on these models are mostly single-row bases, as HiGHS's. Parked lead: single-row cMIR quality on `pg` (0.38×, 3.6% of the set net of noise, one model). |
| Rejected | Algorithmic: build single-row cMIR cuts by SCIP 10.1.0's rule (roadmap track 4, fork `18689e8`). | Scoped offline, root only, 28 long models, four seeds: SCIP's rule closes +0.79 points more root gap (per seed +1.75, +0.69, −0.55, +1.29), against a bar of 3; a seed change alone moves a model 2.4–4.2 points. On 5.25 M identical base rows HiGHS's rule gives the more efficacious cut 15,011 times to 2,860 (`pg` 1,732 to 47). The `neos-1582420` and `pg` leads were seed and path noise. Below the bar: starting from slack rows lifts `ns1830653` by 6–7 points, one model. |
| Accepted | Correctness: root time limits (fork `18689e8` → [`6c3891e`](https://github.com/mark-lawrenson/HiGHS/commit/6c3891e6c3d465cde4c79da9f93f5535ae88faf1)). The central-rounding line search checks the limits before each step and while it tries a rounded point; the analytic-centre interior-point solve gets the time the MIP has left. Upstream 1.16.1 has both bugs. | `neos-662469` (mip-extra) at a 5 s limit stops at 5.00 s instead of 30.86 s (33.16 → 5.01 at 8 threads); an energy model at a 30 s limit stops at 30.02 s instead of 75.69 s. With no limit hit, status, nodes, LP iterations and bounds are identical on all 29 long models at 1 and 8 threads. light, wide, gate, light-t8 and wide-t8 clean; a new callback test fails without the fix. |
| Accepted | Correctness, Rust: port of the root time-limit fixes (`rust` `eddc38c` → [`3b05ed4`](https://github.com/mark-lawrenson/HiGHS/commit/3b05ed4d0d834a8fc7cabce55ee34740a71a6a00)), as C++ `6c3891e`. | `neos-662469` at a 5 s limit stops at 5.01 s instead of 41.8 s (C++ 5.00 s); an energy model at a 30 s limit stops at 30.03 s instead of 79.9 s (C++ 30.02 s). With no limit hit, all 50 corpus models match C++ `6c3891e` in status, nodes and LP iterations at 1 thread. 666 unit tests at 32 and 64 bit; light, wide and gate clean; the ported callback test fails without the change. |
| Rejected | Mechanical, Rust: the remaining per-node gap after `eddc38c`, ranked by instruction counts against C++ on the `rmatr100-p5`, `pg` and `mas76` roots. Interleaved index and value in the rows of L; a floating-point `fast_floor` bit-identical to C++'s cast (298 M values checked) with one bounds check per cMIR loop. | Same path on every root. Interleaved rows: −0.2% instructions, since the excess in the hyper-sparse solve is in loops that read only indices. `fast_floor`: −1.3% on `pg`, −0.3% and −0.2% elsewhere. Both are under the 1% bar and inside what an 8-thread panel resolves, so neither was timed. The rest of the excess is spread at under 1% per function. Per-node tuning stops here; Rust speed now comes from porting the C++ parallel work. |
| Accepted | Mechanical, Rust: slice the per-pivot factor arrays once per solve in the L and U solves, and price rows in pairs (`rust` `f86c582` → [`eddc38c`](https://github.com/mark-lawrenson/HiGHS/commit/eddc38c1d39becd1f36446b1b609470d77b83178)). Same arithmetic and order; an index out of range still panics. | 23 long-kit models against `4721678`: 1 thread, two seeds 0.977 (0.963–0.992), same path on 46 of 46; 8 threads, wall 0.981 (0.961–1.001), same path on 23 of 23. light, wide and gate clean; 669 unit tests at 32 and 64 bit. At the `rmatr100-p5` root both languages do the same 21,147 LP iterations, but Rust executes 38% more instructions, from bounds checks and pointer reloads in the factor scatter loops: the rest of the gap is code generation. |
| Accepted | Mechanical, Rust: presolve's clique cover snapshots only its own variables instead of cloning the whole clique count table on every call (`rust` `bf43d63` → [`f86c582`](https://github.com/mark-lawrenson/HiGHS/commit/f86c58221584eb1d05934f5b014850be73eac564)). Same candidate order as C++. | On a large model where presolve ran 23× slower than C++ (70% of it copying memory), Rust's first heuristic line now comes at 32 s instead of 474 s (C++ 19 s), with identical presolve reductions. All 50 corpus models match C++ at 1 thread; light, wide and gate clean; 665 unit tests at 32 and 64 bit. |
| Accepted | Correctness, Rust: parity with C++ after the full MIPLIB 2017 run (`rust` `4721678` → [`bf43d63`](https://github.com/mark-lawrenson/HiGHS/commit/bf43d638a4946ac46ada6f90629b81d313aa4c7d)). A node LP that ends in an error leaves the node open, as in C++, instead of ending the solve; presolve walks rows in C++'s order; a separation round uses an upper limit found during the round. | All seven "Solve error" models run on to the time limit, with tree events identical to C++ where compared. All 50 corpus models match C++ in status, nodes and LP iterations at 1 thread, and 49 of 50 at 8 (one hit the limit under load, with identical events); `noswot`, `qiu` and `beasleyC3` now match. 665 unit tests at 32 and 64 bit, Netlib 41/41 byte-identical, light, wide and gate clean. |
| Accepted | Build, Rust: release with fat LTO and one codegen unit, as the C++ build uses `-flto` (`rust` `29221e3` → [`4721678`](https://github.com/mark-lawrenson/HiGHS/commit/4721678eb99b8073dceb6af835f991b73230742c)). Same path, less time; no PGO. | 23 long-kit models. 8 threads, wall: 0.973 (0.954–0.993), same path on 23 of 23; Rust/C++ `18689e8` 1.131 → **1.102** (1.072–1.133). 1 thread, CPU, two seeds: 0.971 (0.951–0.991), 46 of 46 same path; Rust/C++ 1.149 → 1.114. light, wide and gate clean; 668 unit tests at 32 and 64 bit. |
| Accepted | Mechanical, Rust: skip uncontended locks on pool inboxes and conflict watches, format debug log messages only when printed (`rust` `d757a1a` → [`29221e3`](https://github.com/mark-lawrenson/HiGHS/commit/29221e369e72970eecaa81f487aec0aceea3e82a)). Same path, less time. | Identical node and iteration counts on 43 long-kit pairs at 1 thread. Rust/C++ `18689e8`: 1.165 → **1.130** (1.106–1.156); with PGO for both 1.129. `bench` 0.966 and `corpus-bench` 0.924 faster against `d757a1a`; light, wide and gate clean. PGO stays out of benchmark builds: it trains on the corpus-bench files. |
| Control | Change only HiGHS `random_seed` from 0 to 1 on 1.16.1. | `bench bench --diagnostics --seed 38471 --jobs 1 --cases 500`: 76/500 simplex counts, 5/497 node counts and 54/500 answers changed. No speed claim. |

## Recording a trial

Before running, name the owner, prediction and cheapest reason to stop. Profile
how often the target occurs and its share of solve time. Even removing a loop
that costs 0.04% cannot alone save 1% on the same work. Record early stops too.

- Mechanical: same work, less time. Investigate changed counts or answers on
  rewritten inputs. Matching counts can hide different trees or timing noise.
- Algorithmic: predict which counters should move, in which direction and on
  which families. Check whether the effect exceeds variation from changing only
  the baseline solver seed on the same inputs. The control above is one example.
- Numerical: different arithmetic or stopping behaviour. Check residuals, status,
  bounds and exact witnesses first. A matching iteration count cannot clear it.

Use fixed harness seeds for `bench --diagnostics`. [Samples](benchmarks.md) and
diagnostics are screens only. Keep their logs separate from formal runs. Report
`changed/compared` for each measure. Missing means unknown, never zero.

Add a row here and link details: both solver revisions, build options, harness
revision, battery, jobs, harness and solver seeds, failures, skips, outside pairs,
rounds, ratios and intervals. Record the decision, why and when to revisit it.

```sh
jq -c 'select(.event == "comparison" or .event == "bench" or .event == "summary") | del(.by_family)' diagnostic.jsonl formal.jsonl
```

Keep all correctness checks and existing `speedup` thresholds. Time uninstrumented
builds on fresh paired perturbations. Report MIP, simplex and HiPO verdicts
separately. Reserve holdout families for frozen builds, log even failed access
and replace exposed families before claiming independent evidence again.

## Proposed pilot: stage confirmation for seven new MIP stacks

Change scheduling only. Before the primary run, freeze the candidate, current
fork baseline and two distinct fresh harness seeds. Run the usual self-control
and full `speedup`. Only after a primary pass, independently rebuild both on a
fresh machine, repeat the control and run full `speedup` with the second seed.
Require both passes. Never retry a miss with new seeds.

Record machine-hours by stage including failed attempts, and each winner's wait
from primary pass to confirmation. Aim to avoid at least two repeats with no
single-pass approvals. Of stacks 3–9, three missed on the primary (3, 5, 9).
Stack 7 passed the primary but missed on confirmation.
