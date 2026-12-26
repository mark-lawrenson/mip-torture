# The work of the search-point policy in processor seconds, second try

Thread T-01a2aa21-9b99, 26 December 2026, for the coordinator T-01a29a57. Written after RULE-point-cpu.md (`e29654aa`) read void, with its figures known, and before any run for this one. It replaces that reading and settles line 3 of RULE-point.md (`bb4aa37f`), whose number, 1.2, stays.

**What went wrong.** The arms always ran in the order today, policy, control. The control took 0.830 of today's processor time, and 0.9 to 1.1 was allowed. In a round the later arms run while more of the other workers are already idle, and then the same work takes less processor time. The control's share falls from 0.96, when most other workers were estimated to be busy, to 0.59, when almost none were. Outside rounds, where few of the calls are, it reads 0.88 to 1.59 by file. b2 also has two kinds of core. The fixed order therefore favours the policy over today's search and the control over the policy.

**What changes.** After each call the probe solves the same sub-MIP three times and throws all three away: T, which repeats today's search, P with the policy, and C with another seed. The solve's own call is no longer an arm of this reading. The six orders of T, P and C take turns, by a count of the calls on that worker, so no arm is favoured by its place. Everything else is as before: the probe's processor time with the analytic centres, 13 files, seeds 7421 and 7422, 8 threads, 200 s, one solve at a time, 26 runs, 11.6 thread-hours.

**Score.** Summed over both seeds of a file, over the calls that count by RULE-point.md and in which T was finished too: P's processor time over T's, and over C's. Then the geometric mean over files.

**Line, both needed:** P over T at most 1.2, and P over C at most 1.2.

**Void** if C over T isn't within 0.9 to 1.1, if the six orders aren't within 10% of equal use over all calls, if T differs from the solve's own call in what it pays, its nodes or its counted work, or if a call that this reading and the first one both hold uncut differs for P or C.

**Reading.** Once, after the last run. Met: line 3 of RULE-point.md is met, and the policy goes on to a line for whole solves, with a detector as the owner's direction of 26 December allows. Missed: Parked. Void again: Parked too, since a third try would be shopping for a result.
