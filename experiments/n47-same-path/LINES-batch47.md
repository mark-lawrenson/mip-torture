# Two same-path savings on n47 (T-01a2acd0-4e66)

Written on 26 December 2026, before any count. Base `6e9ea9c64`, saving 1 `cc10e921f` (lane boxes: a multiplication before a division), saving 2 `8aa8fddcd` = saving 1 and `step()` of the node LP kernel four positions at a time (`8b56a9f46` alone). Lines set by the coordinator (T-01a29a57) on 26 December.
Profiles: `rel` is portable; `v3` has the flags of `best` (x86-64-v3, LTO, no contraction) without its training run. All runs on b1.

1. **Boxes, saving 1.** `boxbench.cpp`, 24 boxes on each of 4 lanes, on the 12 files of `box12.txt`: every file where HighsBox takes 2% of wall or more in the profile of n47. Two starts each (the first feasible point, and the best of 20 s) and seeds 5 and 6: 48 pairs a profile. The files and starts are named with their hashes in `SHA256SUMS`.
   The hash of a run takes in the raw bits of every box model, every point, the bounds and the work clock, also the sign of a zero. **The line, in each profile: all 48 pairs bit-identical, and instructions below 0.95 pooled.** None of the 12 files was used while saving 1 was written.
2. **Paths.** `pathsb1.py`, 69 files, seed 1, zero gaps, kernel on, both profiles: status, both bounds, nodes, LP iterations with their three parts.
   1 thread, n47, saving 1 and saving 2; 8 threads, n47 and both savings. **The line: no file on another path, and no run without a result.** If a file parts at 8 threads, n47 runs it three more times to see whether it parts from itself, and saving 1 runs alone.
   Instructions at 1 thread, in each profile: saving 1 against n47, no file above 1.01 and pooled below 1.002, since lanes don't run there. Saving 2 against saving 1: **below 1 pooled, no file above 1.01**. Both against n47: the same.
   Cycles are recorded and reported, but have no line: other jobs share the server.
3. **Units.** Every unit case but the three on a banned file, and the 24 ctests, both profiles, on `8aa8fddcd` and n47. **The line: no case fails on `8aa8fddcd` that passes on n47.**

A saving that misses its line leaves the batch; the other then runs its paths alone. Gates are not part of this. Speed is not claimed.

## Amendment, 26 December 07:05Z, before any of the three jobs had started
The review of T-01a2a528 found that the header doesn't compile with MSVC and /arch:AVX2. The guard of the AVX2 loop was repaired, so saving 2 is now `0acd0d2ff` in place of `8aa8fddcd`; the kernel compiled alone gives the same assembly from both, in both profiles. `b0a3a3a7c` adds the unit case node-lp-step-same-bits and changes nothing else. Paths and counts run on `0acd0d2ff`, the unit cases and ctests on `b0a3a3a7c`. No line changes.

## Repair of the counting, 26 December 07:25Z
Box job 309a said MISSED because of the script. perf began to count before taskset had moved the run to a performance core, so most counts covered 99% of the run, and the readers take only 100%. On ran12x21 perf scaled such a count up by 0.4%. taskset now comes before perf: six of six trial counts cover 100%.
Seen before this repair: pooled instructions of the pairs with full counts, 0.8229 (rel) and 0.7497 (v3). Of the paths, only how many runs had ended. All box runs and paths start again, in box2 and paths2; the first ones count for nothing. No line, file, seed, build or reader rule changes.
