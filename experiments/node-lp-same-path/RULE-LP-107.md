# Lines for the repair of two steps to an infinite bound and for LP-107, written before any whole solve with either

Thread T-01a2a9fa-23ed, 26 Dec 2026. This file replaces `RULE-LP-106.md` (`f10749e3…`) and its two addenda (`ebc7aa85…`, `fb2b22be…`), which were written for LP-107 under its earlier ID and never used. Route: same path, agreed with the coordinator (T-01a29a57).

## What is counted

| Build | Kernel on | Kernel off |
|---|---|---|
| Head of the freeze | `a517f077c` | `5dc034073` |
| Repair: no variable moves to a bound that it doesn't have, in `primal()` and in the ratio test of `solve()` | `89466b0f9` | `8dad52042` |
| LP-107 on the repair, four commits | `b5c549557` | `983c4a801` |
| Check build, never to land: old code beside new | `e1a0206eb` | none |

**LP-107's lines use the head with the repair.** If the repair is refused, LP-107 is rebased onto the head alone, the new hashes go into an addendum, and everything below is counted again. If either head moves, the same holds.

Setting: seed 0, both gaps 0, other options at their defaults, portable Release builds, b2 through its bulk queue. Files: the 69 of `names69.txt`, of which 19 are the long ones. Limits: 600 s at 1 thread, 300 s at 8. A file that a build doesn't finish is compared at half the nodes that the head had reached.

## The repair

It may change paths, and no saving is claimed.

- R1. d01a and b626 pass `89466b0f9` and `8dad52042`.
- R2. On both heads, 69 files at 1 and at 8 threads, against the head: every file whose status, bounds, nodes or LP iterations differ is named, with both rows. No file ends with another objective, and none that the head solves stays unsolved. These rows go to the coordinator before those of LP-107.
- R3. On both heads: every unit case but the three on `sp150x300d`, at the default threads and at one thread, and the 24 allowed ctests pass. Known failure of the head, not counted: `node-lp-kernel-rounded-objective` at one thread on `a517f077c`, whose test aef36ca8f repairs.
- R4. On both heads: `light`, `wide`, `edge`, `light-t8` and `wide-t8`, seed from the hash, harness `7cea2dc`: no failure but the named `9b75b68e`, and `looser` empty.

## LP-107

- L1. d01a passes each of the four commits.
- L2. Path: against the repair, exit code, status, both bounds, nodes and LP iterations are identical on 69 of 69 files at 1 thread and at 8 threads, on both heads. One moved path and it doesn't join.
- L3. Instructions, `perf stat` in user mode at 1 thread, kernel on: over the 19 long files the geometric mean is at most 0.990 and the pooled ratio is below 1. No file of the 69 is above 1.010.
- L4. Bits: the check build reports no difference on the 69 files at 1 thread. The number of comparisons of each part is reported, and a part that compared nothing doesn't count as shown.
- L5. As R3, on both heads.
- L6. As R4, on both heads.
- L7. `speedup` against the repair, kernel on, once, alone on b5: no battery says "slower", and every timed answer passes.

Cycles and branch misses are reported without a line, since the server is shared. No time is claimed from L3, and none from L7 unless `speedup` says "faster".

## Seen before this file

Replays of 18 recorded LP traces (same bits; about 0.955 of the instructions pooled, 0.970 of the user time in the mean), drawn LPs, and unit cases. The traces never step in `primal()`, so they say nothing about the repair there. How often a real solve takes such a step isn't known. d01a passed LP-107's four commits on `b0a3a3a7c`; on the repaired heads they differ from those in one line, the slope test in `groups()`. In drawn LPs they differ from the old kernel only where values pass 1e150, and only through the new scan of the ratio test. No whole solve has been run with either change.
