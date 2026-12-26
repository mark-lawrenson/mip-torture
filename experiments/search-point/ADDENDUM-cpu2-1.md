# Addendum 1 to RULE-point-cpu-2.md (`43859c19`), 26 December 2026, before any run for it

The coordinator allowed one repeat and asked that each arm's line record how many other workers were busy. No file, seed, limit or line changes.

- **Busy workers.** Each arm logs, at its start and at its end, how many other workers of the round had neither finished their part nor slept to wait for another. Outside a round it logs -1. The number depends on timing, so the probe only prints it and decides nothing by it.
- **Reported beside the reading, without a line:** the mean number of busy workers for each arm and for each place in the order, and each ratio by how busy the others were. If the arms T, P and C differ by more than 0.35 busy workers (5% of 7) in the mean over the calls in rounds, that is said with the verdict.
- **The six orders** take turns on each worker. A worker starts at its own number plus the seed, so that no order is ahead because most workers make few calls.
- **Equal use** means that each order has between 0.9 and 1.1 times a sixth of all calls logged.
- **T against the solve's own call:** compared where neither was cut by the time limit, in what they pay, their nodes and their counted work.
- **Side readings of ADDENDUM-cpu-1.md:** given again, without the 5 heavy and without all 9 touched runs, so that the readings can be laid side by side. The verdict is that of all 26 runs.
- **Limits.** 26 runs of 200 s are 11.6 thread-hours, and no run starts that would pass that. The build and the path check on five files come on top, about half a thread-hour. The job runs after RULE-goon and gives way to earlier jobs between solves.
