# When "Unknown" is the right answer

**Rule.** An "Unknown" of the fork on a model that upstream ends as "Optimal" does not hold up a freeze if a
twin proves it: a second file that HiGHS reads to the same doubles, and whose exact optimum is lower by more than
max(1e-6, 1e-5 |z|), the harness's tolerance for two objective values. A solver sees the doubles and not the
text. So it can't tell the two files apart, and "Optimal" at the optimum of the first is a false claim for the second.

**Limits.**

- It needs a twin for each model. That the numbers are large is no proof.
- It covers "Unknown" with a feasible point and a dual bound that holds. It excuses no wrong value, no false
  "Infeasible", no false bound and no search without an end.
- The harness is unchanged and still convicts such a model (`incomplete.must-solve`). A gate that fails on one
  passes only after its twin is stored here and named in the ledger.
- It says nothing about upstream's answer to the first file, which is right.

**Made after seeing the models it excuses**, on 25 December 2026, by the coordinator. The owner had left it to the
coordinator to judge which faults are upstream's own or don't matter. It is to be reviewed before the full run.

**Where it came from.** RANGES give one side of a row as the other one plus or minus a number. If the two nearly
cancel, the rest keeps the rounding error of the larger one, and a coefficient of 1e-11 turns that into a large
error in its column. A repair of the fork (`0ae856e84`, not on `master`) counts this error. In 20,000 random models
with such rows, presolve on and off, it ended the false "Infeasible" answers, 1,049 to 0. But 149 solves of 133
models went from "Optimal" to "Unknown".

| Models | Upstream 1.16.1 | Ruling |
| ---: | --- | --- |
| 90 | not right | no loss against upstream |
| 33 | right, with a twin | excused by this rule |
| 10 | right, without a twin | losses, which hold up the freeze: 63728 65961 66176 67802 68172 68552 70368 74925 76459 77239 |

**Three more models**, the same day, from the hunt on numbers far apart (`far-45`, `far-141`, `far-279`), after a
repair of the values presolve gives back. The twin of `far-45` has an optimum lower by 0.0031, 3.9 times the
tolerance. The twins of the other two are unbounded: each of their costs is the exact value of its double, and the
column that was balanced at zero then gains 1e-13 a unit without end. An allowance for rounding (`c61e93f44`, not
merged) would have given "Optimal" on those two twins, so it was dropped.

**Evidence.** `pairs/` holds the 36 models and their twins, with a point and a ray for each twin that is unbounded.
`python3 check.py SCIP` reads each pair, compares the doubles and solves both files with exact SCIP, or checks the
point and the ray. For the first 33 the differences are 1.3 to 9,300 times the tolerance. The optima of the thread
that built the twins, from its own exact solver, are the same. Counts of the 20,000 models: that thread's report.
