# Let a sub-MIP that is finding solutions go on: first reading

Thread T-01a2aa21-9b99, 26 December 2026, for the coordinator T-01a29a57. Written before the probe is coded and before any run for it.

**Why.** A sub-MIP ends at a fixed number of nodes, leaves or stalled nodes, whether or not it is finding solutions. In STR-13's logs 55 of the 56 calls that improved the main solution ran for 200 nodes or more, the smallest node limit, and 48 found their last point in the second half of their work. In STR-14's logs it is 79 of 81. So these calls were probably cut off while they still found something. The logs don't say which limit ended them. Paying calls are few, so letting them go on should cost little. This lead was read on the files below, at other seeds.

**Policy, from inside the running sub-MIP.** The main MIP's sub-MIP gets its limits as today. When one of the three is reached and the call has found a better point since its present allotment began, all three are counted anew from there. It ends at the first allotment that brings nothing, or after eight more allotments. Until the first limit nothing changes. Nested sub-MIPs, the box, the guard and all other limits stay.

**Closest entries.**
- STR-12 and STR-13 end work that looks stuck, and lost work that was about to succeed. This one ends nothing sooner. Its signal is a solution found, not a quiet stretch.
- HEUR-05 cut the limits at depth 1 to a quarter. Its repair with an extension never fired.
- HEUR-06 and HEUR-31 set or share budgets before a call starts. HEUR-63 lets lane boxes grow while they find nothing.
- STR-14 changes what a sub-MIP searches around, not how long.

**What this reading does.** The solve is n47 (`6e9ea9c64`), keeps its path, and is what runs today. After each call of the main MIP that returns a point below the cutoff it started with, and that one of the three limits ended, the probe solves the same sub-MIP again with the policy and throws the result away. *w* is the counted work that the policy adds after today's end.

**Files** (9): b2c1s1, gen-ip016, gsvm2rl5, markshare1, neos-1067731, neos-3426085-ticino, physiciansched3-4, set3-15, set3-09. They are those of the 14 in RULE-point.md where the solve's own calls paid in either set of logs. The other five gave the policy nothing to act on, so the result holds only for models where sub-MIPs pay. None is in the tail check or among ab16's fresh files.

**Runs.** Seeds 7431, 7432 and 7433, 8 threads, node LP kernel on, zero gaps, 200 s, one solve at a time: 27 runs, 12 thread-hours, at most 13.5. First the probe must keep n47's path on five corpus files at 8 threads, or nothing counts.

**Scores.**
- *E* is the policy's final point. *S* is the best point the solve holds once its critical path has grown by *w* from the end of the call's round. All eight threads work on S, so the comparison favours today's search.
- *Win:* E is better than S by more than 1e-6 relative. *Loss:* S is better than E by as much. Otherwise a tie, which costs *w* and decides nothing.
- *Counted events:* in each round the paying call with the best point, and only if the round begins after the window *w* of the last counted event has ended. So no improvement is counted twice. An event whose E or S is cut by the time limit is left out.
- At most the first 10 decided events of a file count, by seed and then in order.
- *Cost:* for each round the largest *w* of its calls, counted or not, summed over the run, over the run's critical path. The mean over seeds, then over all 9 files. This is an upper bound for what the policy adds to the path.

**Lines, all needed:**
1. Enough to read: at least 25 decided events from at least 5 files.
2. Going on beats going back: wins at least twice losses, one-sided binomial p at most 0.05, more files for than against. **And without the file with the most wins, wins are still at least 1.5 times losses.**
3. Cheap: cost at most 0.05, and at most 0.15 on any one file.

**Reading.** Once, after the last run. A miss of line 1 alone decides nothing. A miss of line 2 or 3 parks the policy, and the number of allotments isn't tuned on these files. If all are met nothing lands: next is a hook on STR-11's layer, off by default, and whole solves on files and seeds unused here, under a line of its own on how soon good solutions come and how large the gap is at the limit. Then the gates and the tail check. It isn't for this freeze.

**Reported beside it, without a line:** which limit ended the calls, allotments used, how often E improves on today's end at all, how much of the distance to the best known value it closes, and each file's figures.

**What it can't show.**
- The search is held fixed, so what a better point changes afterwards isn't followed. This is no speedup.
- Counted work leaves out Feasibility Jump and the analytic centre. Both run mostly at a sub-MIP's start, which *w* doesn't hold, but nested sub-MIPs have them too. The probe therefore logs the processor time of *w* as well. **If line 3 is met on the counted clock but not when *w* is taken in processor seconds, it is open, not met.**
- It helps find good solutions sooner. It doesn't help a model that has the best solution and lacks the proof.
