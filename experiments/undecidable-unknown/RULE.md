# When "Unknown" is the right answer

**Superseded (25 December 2026).** Under the settled freeze bar, lost answers (`"Unknown"` or time
limits where upstream 1.16.1 concludes) do not block a freeze, and one ten-seed comparison against
1.16.1 using the harness's own verdict replaces this rule and the separate `inexact`, `stored`,
`small`, `gain` and `ADDENDUM-5` exceptions. The coordinator may excuse a model with one line of
reason; **storing a hand-built twin file is optional.** The 46 pairs and 7 upstream-wrong models
below remain as historical evidence from 25 December 2026.

**Original rule (historical).** An "Unknown" of the fork on a model that upstream ends as "Optimal" does not hold up a freeze if a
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

**Ten more models**, the same day, from two hunts for lost answers. Three are aimed and chain models (`aimed104327`,
`aimed109741`, `chain103262`), seven are drawn models of the hunt on cancelling sides (`cancel20090410524`,
`cancel20090470894`, `small20090472520`, `small20090482405`, `small20090806166`, `tiny9032511390`,
`tiny9032517133`). Their twins are lower by 1.26 to 2,800 times the tolerance. On all seven of the second hunt, the
fork's dual bound also holds for the twin.

**Evidence.** `pairs/` holds the 46 models and their twins, with a point and a ray for each twin that is unbounded.
`python3 check.py SCIP` reads each pair, compares the doubles and solves both files with exact SCIP, or checks the
point and the ray. For the first 33 the differences are 1.3 to 9,300 times the tolerance. The optima of the thread
that built the twins, from its own exact solver, are the same. Counts of the 20,000 models: that thread's report.
Exact SCIP stops with an error of its floating-point LP on both files of `cancel20090410524` unless that LP uses a
feasibility tolerance of 1e-9, which `check.py` sets for every pair. The answer stays exact, and the coordinator
enumerated that model's 3,606 integer settings in rationals for the same two optima. Exact SCIP reads a literal with
an exponent through a double, so every file here is written in plain decimals.

# When upstream is wrong too

**Rule.** A wrong "Optimal" of the fork does not hold up a freeze if upstream 1.16.1 isn't right at any of ten seeds,
off by more than max(1e-6, 1e-5 |z|) from both the exact optimum of the text and that of the doubles it reads to, and
the fork's point is optimal for those doubles. Models are listed by name, and a ruling changes only by name.

**Made after seeing the models it excuses**, on 25 December 2026, by the coordinator, and to be reviewed before the
full run. They are seven drawn models of the hunt on small terms: `tiny40116790`, `tiny40121587`, `tiny40153969`,
`tiny40154742`, `tiny40159977`, `tiny40174964` and `tiny40197997`. 1.16.1 ends them at values of -34025 to -6,
where the optima are -335 to 45647.7. The coordinator checked the exact optima with exact SCIP and saw 1.16.1's
values. The models are in `upstream-wrong/`, in plain decimals.
