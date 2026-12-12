# TransitionZero patch screen

This is a source review of [TZ-HiGHS at 7b5a461](https://github.com/transition-zero/TZ-HiGHS/blob/7b5a461d68798999f7af2749b933ddf1774fd65d/FORK.md).
Only #49 has a local trial. Their results on energy models do not establish a
speedup here. Start with #38 on presolve-heavy MIPs and #9 on serial HiPO once
the LP gate passes. Profile the target before changing solver code.

| Patch numbers | What would make a trial worthwhile? |
| --- | --- |
| 38, 49 | Repeated hash powers or singleton scans consume measurable presolve time. Check reduced matrices before timing. |
| 9, 8, 14 | HiPO spends time allocating scratch, rebuilding patterns or refining. Start with scratch alone. Check IPM and crossover counts. |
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

## #49 removes visits but has little MIP headroom

On `e6a8d86`, a trial cache skipped unchanged rows in singleton-column stuffing.
Across 50 original MIPLIB inputs, column visits fell from 185,054 to 78,033.
The original loop used 3.676 ms out of 9,349.797 ms of presolve CPU. On 13 LPs
it used 1.614 ms out of 86.073 ms, almost all on `80bau3b`.

All 5,794 skips matched independent row snapshots. All 63 reduced models matched
byte for byte. That checks these inputs only. These were presolve profiles on
original files, not `speedup` runs. Keep the trial out of the fork unless fresh
LP workloads show enough repeated work to pay for invalidating the cache.
