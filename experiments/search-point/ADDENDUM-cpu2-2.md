# Addendum 2 to RULE-point-cpu-2.md (`43859c19`), 26 December 2026, before any run for it

The runs move from b2 to b5. The rule names no machine for them. The coordinator offered b5 because it has one kind of core and, from about 16:00Z on 26 December until 03:00Z on 28 December, no other job. No file, seed, limit, arm or line changes.

- **Nothing had run on b2.** The job was in b2's queue from 14:54Z to 15:22Z, too early by a fault in the script that was to wait for RULE-goon, and it never started.
- **The solves must be the same on b5.** The first reading and its checks were made on b2. So the path check on the five files must also give b2's values on b5: status, objective, bound, nodes, LP iterations, counted work and solution. If one differs, nothing counts on b5, and the job goes back to b2 behind RULE-goon.
- **Alone.** One solve at a time, and no other job beside it. The load of the machine is logged before every run. If it shows another job, that is said with the reading.
- **The end.** No run starts after 02:30Z on 28 December. If runs are missing then, there is no reading.
- **The reading names the machine:** processor, kinds of core, compiler and C library.
- The arms still take turns and log the busy workers, since the eight workers of a solve still differ in how long they are busy.
