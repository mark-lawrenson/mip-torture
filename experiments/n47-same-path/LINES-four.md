# Lane boxes rule out four columns of a row at a time (T-01a2acd0-4e66)

Written on 26 December 2026, before any count. Base `b0a3a3a7c` (the batch that joins the freeze), change `015d2ca1f`, which touches highs/mip/HighsBox.h alone. The coordinator (T-01a29a57) agreed to these lines and set the claim: cycles only, never instructions.
Profiles: `rel` is portable; `v3` has the flags of `best` (x86-64-v3, LTO, no contraction) without its training run. All runs on b1.
Seen before this was written: looks at seed 1 on the same 12 files and starts, with other jobs on b1. Cycles 0.912 and 0.927, instructions 0.926 and 0.923 as geometric means; 0.998 pooled in instructions, and 1.08 on uccase8. Seeds 7 and 8 were used on another machine to compare bits, never cycles.

1. **Bits.** `boxbench.cpp`, 24 boxes on each of 4 lanes, the 12 files of `box12.txt`, two starts each (first feasible point, best of 20 s), **seeds 9 and 10**: 48 cases a profile, six runs a build. The hash takes in the raw bits of every box model, every point, the bounds and the work clock, also the sign of a zero. **The line: in each profile all 12 runs of a case have the same result.**
2. **Cycles,** from the same runs. One run at a time, pinned to core 2 (processor 4), in six passes over all cases; old and new run back to back, and which goes first changes with every pass. A case counts with its fastest run, a file with the sum of its four cases. **The line: the geometric mean over the 12 files of new over old is below 0.97 in `v3` and below 1.00 in `rel`, and no file is above 1.05 in either.**
   A run starts only when no other job of b1's queue runs and the load average of the last minute is below 3. A run during which another job starts is void and runs again at once. The load average before and after every run is recorded and its range reported.
   Reported without a line: instructions and branch misses for each file and pooled, with the rise of uccase8 named in the entry.
3. **Paths and units.** `pathsb1.py`, 69 files, **seed 2**, zero gaps, kernel on, both profiles, 1 and 8 threads: status, both bounds, nodes, LP iterations with their three parts. **The line: no file on another path, and no run without a result.** If a file parts at 8 threads, the base runs it three more times to see whether it parts from itself.
   At 1 thread lanes don't run, so instructions there have a guard: no file above 1.01 and pooled below 1.002.
   Every unit case but the three on a banned file, and the 24 ctests, both profiles, both commits. **The line: no case fails on `015d2ca1f` that passes on the base.**

It joins the freeze only if all three parts are met and it rebases cleanly onto the freeze head before Sunday 27 December 06:00Z; else it waits until after the freeze. Gates are not part of this. A run is read once, when all its runs are there.
