# Addendum 1 to RULE-goon.md (`c01f7489`), 26 December 2026, before any run of the 9 files

No file, seed, limit or line changes. Coding the probe and the reader showed what the rule leaves open:

- **A round's paying call with the best point** is taken among the calls that a limit ended, the first in the log on a tie. S covers the others, since it is never worse than any paying call of the same round as today's search returned it.
- **A call outside a round** is a round of its own kind: the stretch of the main thread up to the next update of the path.
- **The end of a call** on the path is the end of its round. If the path ends before *w* has passed, the event is left out.
- **Points** are compared in the main MIP's terms, relative to max(1, |S|).
- **Processor time in line 3:** *w* in processor seconds over the same critical path in counted seconds, as the rule is written. Processor over counted seconds of *w* is reported beside it.
- **Best known value** of a file: the best point in any of its logs here.
- **The probe must act and repeat.** Before the counting runs it solves five long corpus files for 60 s. At least one call must go on, and every repeated call must reach its first limit at the same kind of limit and node as today's. If not, nothing counts. The same test on the counting runs: if more than 1% of calls differ, the reading is void.
- **Yielding:** between two solves the job stops and queues itself again if an earlier job in b2's queue could start on its threads. Finished runs are kept.
