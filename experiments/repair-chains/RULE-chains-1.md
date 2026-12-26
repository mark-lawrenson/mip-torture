# Do repair chains make the early solutions better? The line, written before any code and any run

Thread T-01a2ab16, 26 December 2026. The coordinator T-01a29a57 allowed the build; the idea is the first of T-01a2b216's review. This rule ends with its reading. Nothing of it is for this freeze.

**The change.** The early search dives in four lanes beside presolve until one has a solution, and then goes on diving. With chains, the lanes start repair chains from the best solution of all lanes once there is one. A chain moves one column, mends each broken row by moving another, and never turns a column back. An LP may set the continuous columns. A new option of `HighsEarlySearch.cpp`, off by default, on a branch of the freeze head.

**Closest entries.** HEUR-35 changed at most four columns, with reduced costs, on each new incumbent: here a chain has no such limit, and the review's screen says that the limit costs most. HEUR-47 left long chains unbuilt, judged where a search had stalled: here they start at early solutions, far from the best ones. HEUR-57's repair mends a dive that has no solution yet: here one exists. HEUR-38 and HEUR-28 move one column at a time.

**The thread is counted.** Both arms are whole HiGHS solves on 8 threads: `control` with today's early search, `chains` with the new option too. The chains get no thread and no second of their own. They use the four lanes that dive in the control, and end where the dives end: with presolve, or after 3 s. If development finds a better end, the line stays the same, since all of its cost is inside the 8 threads and the seconds that are read.

**Files.** `chains-1.files`, 40 names, sha256 `c9bf8bb1f560720bf432a6779d146ad56e28602bc8602ef1a728e043b87d315e`. They are numbers 181 to 228 of `pool-order-1b.txt`, an order that a hash fixed before count 1, without the six that this track or the review has used since, and the first 40 of the 42 that are left. No early search and no chain has run on any. All pass `mip-torture permitted`, and none is in `banned.txt`, `holdout-stems.txt` or `long-wide.txt` of `main` at `2023b7d`. No file is replaced.

**Runs.** One solve of each arm and file, `random_seed` 7601, zero gaps, 30 s, back to back, with the order changing from file to file: 40 x 2 x 30 s x 8 threads, at most 5.3 thread-hours. On b1 after HEUR-63's job, on threads that no freeze check needs. Never on b3, b4, b5 or t1 after Monday 28 December, 03:00Z.

**Measure.** P is the mean over the 30 s of the penalty of MIPFEAS: 2 without a solution, 1 with the wrong sign, else |z - z*| / max(|z|, |z*|, 1). z* is the best known value, or a better one if either arm finds it. Every reported solution counts at its time. R is the geometric mean over files of (P chains + 0.001) / (P control + 0.001). The files of a MIPLIB group are averaged first, in logarithms, with a 95% bootstrap over the groups.

**Line, all four needed.**
1. R is at most 0.95, and its whole interval is below 1.
2. Without the group that gains most, R is below 0.97.
3. The root node starts at most 2% later, as a geometric mean.
4. At least 30 files count, and no fault belongs to `chains` alone. A fault is a run that ends in another way than optimal or at its limit, a point that breaks the kernel's tolerances, or a result that contradicts the best known value.

An interval that reaches across 1 is unresolved. Unresolved or missed parks the chains. It is read once.

**neos-885086.** The review's gain in idle lanes leaned on this file. It has been used, so it isn't among the 40, and R is the figure without it. The report says so beside the total. Development figures on seen files are given with it and without it.

**Also reported, without a line:** the share of the gap that is left when the early search ends, on files where the control has a solution then; the time to within 1% of z*; and R on files where presolve takes more than 0.5 s.

**Before the runs.** Development uses the review's seen files only. Then an addendum names the commit, the binaries, the scripts and their hashes, and goes to the coordinator. It changes no file, seed, measure or limit. On seen files the option must leave the path of the MIP search as it is, at 8 threads and 1.

**Power.** The review reads 0.93 (0.85 to 0.99) on 42 files at 8 threads, over 40 s and with the chains' thread free. If that were the truth here, this line would be met about half of the time. These files are larger, with longer presolves, which gives chains more time. That they gain more there is a guess.

**After a pass.** The option stays, off by default, and chains in idle lanes come next. On by default needs what the early search still owes: the gates, the tail check and `speedup`.
