# Lines for LP-108, the rows of the basis updates, written before any whole solve with them

Thread T-01a2a9fa-23ed, 26 Dec 2026. Route: same path. Counted after the freeze, on the head that the coordinator (T-01a29a57) names then.

The coordinator accepted these lines on 26 December as sha256 `cbcb36fcdceb2ec1ec3138cea2822731c656448f0847be2cd402759b9e7ce70b`, gave the ID and amended L5 before any count. No other line has changed. L5 had asked for the default threads and for one thread.

## What is counted

The node LP kernel keeps its basis updates by row in a dense matrix, for BTRAN. Each new entry went to a cache line of its own there and was cleared again at the next refactorisation. BTRAN reads few of the rows. A row now enters the matrix when it is first read and takes new entries from then on; a list links the entries that it had before.

| Build | Hash |
|---|---|
| Base | `04542745f`, the rehearsal head with the kernel on |
| Change | `3cfc9b7bd` |
| Check build, never to land: the old matrix beside the new rows | the change with `check.py` applied |

If the head moves, the change is rebased, the new hashes go into an addendum before the count, and everything below is counted on them.

Setting: seed 0, both gaps 0, other options at their defaults, portable Release builds, b2 through its bulk queue. Files: the 69 of `names69.txt`, of which 19 are the long ones, all seen. Limits: 600 s at 1 thread, 300 s at 8. A file that a build doesn't finish is compared at half the nodes that the base had reached.

## Lines

- L1. d01a passes the commit.
- L2. Path: exit code, status, both bounds, nodes and LP iterations are identical on 69 of 69 files at 1 thread and at 8 threads. One moved path and it doesn't land.
- L3. Instructions, `perf stat` in user mode at 1 thread. This is the claim, and it is small: 0.999 is expected. So the base runs twice. The pooled ratio over the 19 long files is below 1 by more than three times the distance from 1 of the ratio between the two runs of the base. No file of the 69 is above 1.010.
- L4. Bits: the check build reports no difference on the 69 files at 1 thread, in the rows read and in the counts of updates. The numbers of comparisons are reported.
- L5. Every unit case but the three on `sp150x300d` passes at 1, 2, 3, 4, 5, 6 and 8 threads, each read from its log, and the 24 allowed ctests pass.
- L6. `light`, `wide`, `edge`, `light-t8` and `wide-t8`, seed from the hash: no failure that the base doesn't have on the same texts, and `looser` empty.
- L7. `speedup` against the base, once, alone on its server: no battery says "slower", and every timed answer passes.

Cycles are reported beside L3 as a mechanism figure. **They are no claim and no line.** If a route for cycles is registered later, it needs lines and counts of its own.

## Seen before this file

Replays of 18 recorded LP traces of the long files: the same bits in all 18, and 0.9980 of the kernel's instructions pooled, 0.9992 in the mean. The highest two are neos-885086 (1.0083) and noswot (1.0067), the lowest rmatr100-p5 (0.9841). Cycles on a loaded server were 0.983 pooled and 0.990 in the mean, with about 4% of noise a trace. The kernel is about 45% of a run, so L3 can only show a small part of 1%. The check build compared 15.2 million rows and 495,000 counts on these traces without a difference. 255,000 drawn LPs, about half of them with extreme entries, gave the same bits as the old kernel, with the rows of the inverse; 15,000 more ran under ASan and UBSan without an error. All 920 unit cases pass at the default threads and at one thread, and the 24 ctests. Each of six planted faults fails or hangs an existing unit case. A first form crashed in the unit case `node-lp-updates-same-bits`, which calls `clearE` on a kernel that never had a factor; the guard is back.
