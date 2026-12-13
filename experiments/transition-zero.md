# TransitionZero patch screen

This is a source review of [TZ-HiGHS at 7b5a461](https://github.com/transition-zero/TZ-HiGHS/blob/7b5a461d68798999f7af2749b933ddf1774fd65d/FORK.md).
Local profiles cover #38, #9 and #49. None establishes a speedup. Profile the
target before changing solver code.

| Patch numbers | What would make a trial worthwhile? |
| --- | --- |
| 38, 49 | Repeated hash powers or singleton scans consume measurable presolve time. Check reduced matrices before timing. |
| 9, 8, 14 | HiPO spends time allocating scratch, rebuilding patterns or refining. Measure each separately. Check IPM and crossover counts. |
| 35 | IPX matching is hot. Requires an IPX workload, not HiPO. |
| 11, 12, 41, 43, 61, 66, 67 | Small dense kernels dominate on the target CPU and BLAS. Check residuals after changes to arithmetic order. |
| 33, 44, 54, 64, 69 | Repeated vector or matrix passes dominate memory traffic. Measure one pass at a time. |
| 42 | Up-looking factorization occurs often enough in the selected system. |
| 46, 58, 60, 39 | Crossover dominates. Separate basis changes from cheaper iterations by comparing crossover on and off. |
| 23, 34 | Policy improves work distribution across model families. Treat as algorithmic. |
| 15, 17, 30, 45 | Large instances spend substantial time in symbolic analysis. Small LPs cannot answer this. |
| 10, 13, 18, 29, 31, 32, 36, 55, 57, 63, 65, 70 | Parallel scheduling needs a separate multicore study. Current jobs have one CPU. |
| 16, 48, 50, 51, 52, 53, 62 | Measure peak memory and allocation pressure before treating memory savings as speed. |
| 1, 2, 3, 5, 6, 74, 75, 76 | Correctness first. Reproduce against the current fork and bank any failure before porting. |
| 19, 20, 21, 22, 24, 25, 26, 27, 28, 56, 68, 71 | Coupled numerical changes need independent residual and status checks. Avoid importing the bundle as a single timing experiment. |
| 47, 59 | Check BasicLU version and upstream fixes before changing vendored code. |
| 40, 72 | Platform-specific. Require matching hardware or build conditions. |
| 7; 4, 37, 73 | Superseded; withdrawn. Leave out. |

## #38: hash powers

On HiGHS `0592079` and harness `26fa269`, a diagnostic worker repeated the
hash loop in `detectParallelRowsAndCols` with powers computed once per row
and column. Both hash arrays matched. The worker kept the original results.
All 88 original inputs produced byte-identical reduced models.

`bench --diagnostics --no-skips --jobs 1 --seed 38471` measured one thread.
The estimate divides the difference in loop CPU time, including setup and
teardown, by solve CPU time excluding the repeat. The repeat ran second on
warm data, so this does not predict an end-to-end gain.

| Battery | Solved pairs | Solve CPU | Hash loop | Estimated saving |
| --- | ---: | ---: | ---: | ---: |
| `corpus-bench` | 43/44 | 166.682 s | 0.240% | 0.093% |
| `lp-corpus` and `lp-extra` | 32/32 | 8.152 s | 2.020% | 1.076% |
| `lp-energy --sample 3` | 2/3 | 5.410 s | 0.473% | 0.205% |

Answer fingerprints and iteration counts matched on solved pairs, as did MIP
node counts. Both workers timed out on `neos-3381206-awhea` and the PyPSA LP.
We excluded two batches with broken logging and the `mip-energy --sample 3`
run that exited 137 without verdicts. The LP, light and wide gates passed
without skips. Three LPs (`pds-10`, `osa-14`, `cre-b`) account for 70% of the
Netlib saving. Defer until other LP families show comparable costs.

## #9: serial HiPO scratch

On the same revisions, `bench --diagnostics --jobs 1` audited `baseline-hipo`
against itself (Release, serial OpenBLAS, default solver seed, crossover on,
automatic system and factor selection). All 15 `hipo-corpus` draws at seed
38471 and one `hipo-energy` draw each at seeds 3 and 38471 passed. Excluding
four unbounded Netlib draws left 13 optima. Each probe reproduced the audited
reply byte for byte, including IPM, crossover and simplex counts.

| Draws | Control wall time | Allocation | Vector setup | IPM / crossover |
| --- | ---: | ---: | ---: | ---: |
| Netlib, 11 optima | 3,798 ms | 9.56 ms (0.25%) | 46.67 ms (1.23%) | 411 / 474 |
| SWITCH, seed 3 | 13.27 ms | 0 | 0 | 28 / 35 |
| PyPSA transmission, seed 38471 | 70,597 ms | 188.35 ms (0.27%) | 801.94 ms (1.14%) | 62 / 10,145 |

The probes overlap. Allocation includes the handler and permutation. Vector
setup excludes those but includes allocation, zeroing and copies. Neither
includes destruction. We subtracted clock overhead and used per-model medians
of three replays per probe except for PyPSA, which ran once per probe.
The two main buffers in `denseFactFP2FH` and `denseFactFH` took 38.88 ms on
Netlib and 639.55 ms on PyPSA. Even eliminating their entire setup would save
about 1% or less. Revisit after the LP gate passes only if fresh profiles
show more time in those buffers.

## #49 removes visits but has little MIP headroom

On `e6a8d86`, a trial cache skipped unchanged rows in singleton-column stuffing.
Across 50 original MIPLIB inputs, column visits fell from 185,054 to 78,033.
The original loop used 3.676 ms out of 9,349.797 ms of presolve CPU. On 13 LPs
it used 1.614 ms out of 86.073 ms, almost all on `80bau3b`.

All 5,794 skips matched independent row snapshots. All 63 reduced models matched
byte for byte. That checks these inputs only. These were presolve profiles on
original files, not `speedup` runs. Keep the trial out of the fork unless fresh
LP workloads show enough repeated work to pay for invalidating the cache.
