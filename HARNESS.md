# Harness guide and detailed run notes

Operating reference for `mip-torture`, advanced benchmarking modes, and the
historical per-commit benchmark logs. For the project overview see
[README.md](README.md); for the research catalog see
[experiments/DIRECTIONS.md](experiments/DIRECTIONS.md); for the live experiment
ledger and regression log see [experiments/README.md](experiments/README.md);
for tolerances and full rules see [AGENTS.md](AGENTS.md).

## Contents

- [Setup and solver cache](#setup-and-solver-cache)
- [Correctness gates, sanitizers, and sharding](#correctness-gates-sanitizers-and-sharding)
- [Benchmarking modes and workflows](#benchmarking-modes-and-workflows)
- [Reproducing the CLI solution-export bug](#reproducing-the-cli-solution-export-bug)
- [Historical benchmark log](#historical-benchmark-log)

## Setup and solver cache

Requirements: Linux with unprivileged user namespaces, Rust, `jq`, and Python
3.11+ (for `./shards` and `./ci`). `toolchain/build.sh` installs CMake, Ninja, a
C++ compiler, GMP, MPFR, Boost, zlib, and bubblewrap via `apt`.

On Debian 13 amd64, `.agents/setup` fetches the
[prebuilt solver cache](https://github.com/mark-lawrenson/mip-torture/releases/tag/orb-solvers-v1),
checks its SHA-256, and falls back to building from source if the download fails
or a solver pin changes. The shim and harness always build locally. To force a
full source build, run `toolchain/build.sh` with an empty `MT_TOOLCHAIN`.

## Correctness gates, sanitizers, and sharding

```sh
target/release/mip-torture run light     # 2 min, generated models
target/release/mip-torture run wide      # 2 min, a few hundred columns
target/release/mip-torture run extremes  # 2 min, numbers far apart: portable and v3
target/release/mip-torture run strays    # 2 min, entries of 1e-17 to 1e-11 that a file should not have
target/release/mip-torture run regressions # 2 min, background/post-freeze: portable and v3
target/release/mip-torture run cycles    # 2 min, up to 1,200 binaries
target/release/mip-torture run gate      # 30 min, full reference gate
target/release/mip-torture run corpus    # 4 min, real MIPLIB models
target/release/mip-torture run light-t8  # 8-thread gates vs upstream at 8 threads
target/release/mip-torture run wide-t8   # 10 min: an eighth of the cases a minute of wide
```

Exit codes: `0` clean, `1` finding, `2` harness or setup error.

`cases` in the summary includes repeats: every other round uses Hegel's own draws, which
often give a text again, nearly always under the same options. `distinct_texts` counts the
different texts the solvers were given, over all jobs. Compare it with `runs`, because a case
gives one to four texts: in two minutes of `wide` on the control, 3,077 cases made 7,664 runs
on 6,074 distinct texts. It says less about models. One drawn again under another rewrite is a
new text, and in two minutes of `light`, `wide` or `gate` about 3 cases in 10 draw a model
again. In a run that fails, all three counts include the steps of shrinking.

`light`, `wide`, their `-t8` versions and `ipx` also give upstream every text the
candidate gets. `no_answer` in the summary counts the runs on which each stopped
without a conclusion, how many of those the other side answered, and the two rates
per 10,000 runs. It fails nothing by itself. Read it on a gate that passes, because a missing
answer fails only in `light`, `light-t8`, `wide`, `edge`, `extremes`, `regressions`, `gate` and
`corpus`, and only where upstream has one in a tenth of the time limit
(`incomplete.must-solve`). In the 32 runs of the first four that b3 kept before 25 December 2026
the candidate never stopped alone. In `tree`, `tree-t8` and `wide-t8` it did 3, 38 and 27 times,
since another path can take ten times as long, and there a missing answer is only recorded.

`reach` in the summary of every `run` counts how far the generated cases got into the
solver under test: replies with work counters (`runs`), those that ended without a
simplex iteration (`no_lp`), those with more than one node (`branched`) and more than a
hundred (`deep`), and all nodes and LP iterations. Read it before you call a pass
evidence for a change. In `light` about 6 runs in 10 solve no LP and 2 in 10,000 branch.
`solved_again` counts the runs that a fork solved again without presolve, because the first
result was in doubt: a solution violated the model, or presolve may have been wrong that the
model is infeasible. A second solve hides a fault of presolve from the gate, so give this
number next to the failures.

`run` exits `2` when it found nothing because it tested nothing: no case and no replay,
or a corpus of which the time ran out before every file was taken. `replayed` counts the
stored failures it ran first, and a bank that holds none is named on stderr.

### One model from anywhere (`judge`)

`judge` gives a model to one solver and its answer to everything a gate has: the exact audit,
the baseline, the search and the reference. Use it on a model a worker made by hand, so that
the verdict is the kernel's and the failure is an entry like any other:

```sh
target/release/mip-torture judge model.mps --options presolve=off,threads=8 --bank bank
```

It exits 1 if a gate would fail for the answer, and `proven` says whether the optimum was settled.
Without `--bank` it stores nothing. An entry replays with the options that
`batteries/solvers.toml` lists for the solver, so list a new one there first.

### Feasibility at the tolerance (`run edge`)

`run edge` draws integer programs whose tempting point misses a row by 8e-6, or two rows by
4e-6 each. The kernel takes 1e-6, so a solver that works to 1e-6 must refuse the point, and
its own point convicts one that does not. Run it for a change of presolve, of the LP kernel
or of how a node LP is installed. With `mip_feasibility_tolerance` at 1e-5, HiGHS fails
about one run in ten here and none in `wide`. To try another tolerance use that option: the
MIP solver of HiGHS ignores `primal_feasibility_tolerance`.

### Numbers far apart (`run extremes`, `run regressions`)

Every other generator stays between -9 and 9 but for a few big-M values, so none of them asks what
a rounding error does to a solver. These families do. The table was measured on
25 December 2026 with the portable build of the fork at `cab5057b5`, one job, and no skips.

| Family | What it draws | Wrong on `cab5057b5` | Upstream on the same texts |
|---|---|---|---|
| `wide-range` | a column with a range of 1e6 to 9e19, now to 1e17, in an equation, which presolve rescales | 111 of 8,749 cases | wrong on all 111 |
| `probed-link` | two binaries that exclude each other through a row that presolve may drop | 3 of 5,277 | right |
| `fine-scales` | numbers far apart in one model | one in about 9,000, where a cost under 1e-7 counted as none | wrong on it |
| `near-multiple` | rows that are a multiple of another but for a residue | 30 of 5,133 | wrong on 27 |
| `tiny-term` | terms on either side of 1e-12, over ranges that take them to about 1e-6 | 53 of 12,531 | wrong on 47 |
| `long-chain` | chains of free columns whose values grow almost to the largest double | an objective that is not a number, in the first minute | often wrong, right there |
| `product-chain` | a chain of equations whose coefficients multiply in presolve, beside terms of 1e5 to 1e9 | one or two models upstream gets right, in each of three runs of `regressions` | wrong on 12% to 16% of its cases |

Both repairs were tried alone: with its own, `wide-range` had 0 in 8,828 cases and `probed-link` 0
in 3,413.

`wide-range` stops at 1e17 until a fault is repaired that the fork shares with upstream. Four jobs
found it once in 177,551 cases on the portable trial head and once in 145,526 on v3
(`bank/open/wrong-false-infeasible-f7f8531d`). `HighsDomain::updateRowActivities` keeps the least and
the largest activity of a row up to date by adding each change. Beside a term of 2e26 a double-double
has no digits for a coefficient of 0.001. They stay lost when the term goes, and the row then misses
its side by 1.74e-6, where 1e-6 is allowed. It takes a coefficient and a bound whose product is about
1e23 or more and no double, so a bound of 1e19 is wide enough with a coefficient of 20,000.
`widest-range` is the family without the cap. `extremes-heavy` draws it and skips what upstream shares.

`extremes` skips nothing, so it is for families that the fork gets all right. `regressions` has
the rest: a finding is skipped when upstream, on the same text and options, earns one as bad. A
missing answer is less bad than a wrong or unreadable one, and that less than a crash or a hang.
Read `skipped` in the summary as a list of work left, and move a family over when it is empty.

Half the cases of `regressions` are `tiny-term`, which found most of the faults of the repaired heads.
One in eight of these has tiny terms alone. Where HiGHS drops them all, the relaxation has rows and no
entries, and HiGHS solves it without simplex: with gaps of zero and presolve off, `08698a15a` crashed
there (`bank/open/crash-signal-0df8e6ae`).

`bank/open/wrong-false-infeasible-e6039a87` was written by hand while the repair `bb2bc9c82` was reviewed.
Its side 1000.00000000000005 is stored as 1000, and the next row multiplies the lost 5e-14 by 1e8. The
repair takes an error of up to 1e-12 for none where every number of a row is an integer, so it says
"Infeasible" where the optimum is 1. The trial head `3f6a80029` without it is right. Upstream says
"Infeasible" with presolve off and ends in a solve error at default options, so the repair waits until this
is cured (the coordinator, 2026-12-26). In 2,900 drawn models of the kind, the trial head is wrong on
1,644 at default options and upstream is wrong on every one of these.

`bank/open/incomplete-must-solve-5b0dfd26` is a lost answer, not a wrong one, and waits until after the
freeze. It is `cancel` 20090284220 of the aimed test, whose rows nearly cancel. With presolve on, gaps of zero
and one thread, the trial head n45 (`23d7674b0`) has no answer in 20 seconds at ten of ten seeds. 1.16.1
says "optimal" at all ten, in 0.3 seconds at seed 0, and `master` (`977c8cade`) at the four that were run.
`deec9344f` answers at seed 0, so the fault came in between it and n45. The cause isn't traced. At seed 0 n45
is as slow without the node LP kernel. With more time n45 says "optimal" after about 100 seconds.

The objective value is 441 there, 1188 for 1.16.1 and -9 for `master`. The exact optimum is 1212 by the aimed
test's exact solver, and the harness proves at least 1204. It finds `numerical.tolerance-gain` for all three
values and no wrong answer: each point misses a row by less than the tolerance.

On n47 (`6e9ea9c64`) the same model ends at all ten seeds at default options, after about 95,000 nodes, at 441 or
429. 1.16.1 needs 2,213 to 38,587. Two more models of the aimed test are slow on n47 at default options and one
thread, and they end at all ten seeds too. `cancel` 20090379700 takes about 260,000 nodes at five seeds and one at the
other five, where 1.16.1 needs 1 to 138. `cancel` 20090436176 takes about 280,000 at all ten, where 1.16.1 needs 1
to 11. With gaps of zero and 20 seconds, n45 stops at the limit at five seeds of the first and one of the second, so
none of the three comes from n47. The causes aren't traced.

`bank/open/incomplete-must-solve-1a03d002` and `bank/open/incomplete-must-solve-bc054e2d` are lost answers of n47
on models of the aimed test, and they don't hold it back (the coordinator, 2026-12-26). Both were bisected to
`1b5a49a88`, "MIP: a ray without a proof gives a node up only if no split can help". Its parent `b3db466f1`
answers. At these nodes the LP point misses a row that no integer column left to split can change. Since then they
are given up at once, where the parent split the other columns down to leaves. LP-104 has the repair.

- `1a03d002` is `small` 20090733016. n47 says "Unknown" at ten of ten seeds with presolve on, off and at default
  options, with a point of 1244.3 and a dual bound of 1241.59. With presolve on 1.16.1 finds the exact optimum,
  1264.3, at all ten. n45 says "optimal" at 1244.3, which is `numerical.tolerance-gain`.
- `bc054e2d` is `cancel` 20090286463 with presolve off and gaps of zero. n47 says "Unknown" at two of ten seeds,
  0 and 4. At the rest it says "optimal" at 13.84, as n45 and 1.16.1 do at all ten. That is a gain from the tolerances
  as well, since the exact optimum is 44. At default options n47 answers at all ten seeds.

`bank/open/crash-error-status-cb0db35f` is a lost answer too, and also waits until after the freeze. It is an
LP: a chain of 33 equations whose coefficients, 1e8 to 2.5e14 each, multiply to far more than a double holds.
With presolve on, the trial head n44 (`3f6a80029`) ends in "Solve error" at five of five seeds, after "Dual
simplex detected excessive primal values". It is right with presolve off, and 1.16.1 is right with both. The
cause isn't traced.

`bank/open/incomplete-must-solve-da4159d0` is a lost answer that `light` drew once, at seed 63012947: 8 columns
and 5 rows. With presolve on, the trial head n46 (`3c1805375`) branches until its limit and never has a finite
dual bound: 400,000 to 700,000 nodes in 20 seconds at default options, with one thread and with eight. Its point
is the optimum by then. 1.16.1 answers at the root, and so does n46 with presolve off. The trial head
`3609a0f2d` answers too, and `ee8cf7673` and `e05f973e5`, both on n44's `deec9344f`, don't. The cause isn't traced.
The provisional n47 `544bbe87e` answers at once.

`bank/open/wrong-false-optimal-e745080a` and `bank/open/wrong-false-optimal-d7718601` fail the fork and block
nothing: no solver that reads doubles can get them right (the coordinator, 2026-12-26). They are `tiny` 40154742
and 40197997 of the aimed test. In the first a row fixes `x2` as (1.9999107 * 190000 - 379983.0329998141416) /
8.97e-11, which is 2072. With the doubles nearest to these numbers it is 2072.118946141982. The objective of that
point is then 2066.118946141982 instead of the optimum 2066, and that is the answer of `6112faad9` with presolve
on, digit for digit. In the second the side 225924.0000002545592 and the coefficient 9.17e-11 turn 24971.2 into
24972.378244770414 in the same way.
`as-doubles.mps` beside each instance is the same model with every number written as its double. It has no exact
point left, and the judge has no failing finding there for `6112faad9`, the n47 candidate `e45487a5d` or 1.16.1,
with presolve on or off, at three seeds.
1.16.1 has none on the instances either with presolve on, because it drops matrix values up to 1e-9 as it loads
a model. Its answers, -6 and -12.8, are recorded as gains of the tolerance. The fork loads these values since
`f43c43c46`, the first commit that fails here, whose message counts 207 of 374 wrong answers from dropping them.
With presolve off 1.16.1 says "Infeasible" on the second.

`bank/open/lost-optimum-c969bb5a` is `tiny` 40159977, the third of this kind, and excused as well (the coordinator,
2026-12-26). Its rows leave one choice for the integers of `r0`, which then fixes `x7` as
(15025.999999823076 - 5000 * 2.9999999999513 - 26) / 7.6e-11, and that is 876. With the doubles nearest to these
numbers it is 876.0101416190705, and the objective 45647.77099133349 instead of the optimum 45647.7. That is the
answer of `6112faad9` and of `e45487a5d` with presolve on, digit for digit, at three seeds. The loss of 0.071 is
less than 1e-5 of the optimum, so it is a `lost.optimum` and no `wrong.false-optimal`. `mip-torture judge` only
records that kind. `f43c43c46` is the first commit that loses it, too: its parent ends at -9484.3 as 1.16.1 does.
Both drop the coefficient of `x7`, which then goes to its lower bound, and the harness records a gain of the
tolerance. With presolve off the fork ends at 45646.54257338135, which is such a gain as well. The model in
`as-doubles.mps` has no failing finding for `6112faad9`, `e45487a5d` or 1.16.1, with presolve on or off, at three seeds.

`lim566x262` (limit family, seed 566, model 262) is one more loss of the sparsify kind, ruled within tolerance on
2026-12-26 like the 14 of 25 December. `7e7d285a7`, `9b0b51c6d` and `04542745f` end "Optimal" at 654576277.284 with
presolve on, at ten of ten seeds at zero gaps, and the optimum is 654576269: a loss of 8.284, or 1.27e-8 of the
value. 1.16.1 finds the optimum, but with only the sparsify rule off (`presolve_rule_off = 16384`) it ends at
654576277.284 too. The first commit that loses it is `28511a094`; its parent `578df30b6` is right. Cut down to 6
rows and 8 columns (`small-lost`), the fork ends at 654576276.284, and the optimum is 654576264.687. The largest row
term is 1.1e10, where neighbouring doubles are 1.9e-6 apart. Unlike the 14, the model as stored in doubles still has
the better point. `mip-torture judge` has no finding on either model, so nothing is banked.

`bank/open/wrong-false-optimal-ec60dfdf` is `far` 319 of the aimed test, a drawn model of 6 columns and 5 rows, one
of them with a side of -5e12. With presolve on, n47 (`6e9ea9c64`) says "Optimal" at -1117.940473413619 at ten seeds,
with the node LP kernel on or off. The optimum is -1126.5000000001728. 1.16.1 has a point of the same value, rejects
it and ends with "Solve error"; with presolve off it says "Infeasible". Nearly all of the difference comes from
reading the file. Two of its coefficients, -1.3 and 31081.7000000000133, are no doubles, and the column that both
multiply is near -5e12. In the doubles that HiGHS reads, the exact optimum is -1118.0557824038497, so the answer is 0.115 above it and
not 8.56. In these doubles the point misses a row by at most 0.00017, and the misses times
the duals of their rows add up to 0.1153. The harness judges the decimals of the file, so its verdict stands. With a side
of -5e3 to -5e10 both builds are right.
`6354bd814` is the first commit with this answer. It gives a row room of 2^-51 times the sum of its |terms|. Here
that is 0.0058 for `r2`, which the point misses by 0.00039, where doubles are 0.00098 apart. This holds for every
model: once the terms of a row sum to more than 2.25e9 the room is above 1e-6, and the fork can accept a point that
1.16.1 rejects, by at most that room. At stored solutions of the 69 permitted files the largest sum is 4.25e8
(neos-4971100-bodrog).
The guard `c07a972b9`, accepted for the freeze head, ends the model as "Unknown". The entry stays here until it
lands. If a solution needs that room, the dual bound gives up the rounding error of the objective, 2^-51 times the
sum of its |terms|, where that is more than the gap that counts as closed. Of the 600 `far` models at default gaps it
clears 98, 319, 506, 531 and 537, on which the harness convicts `547ecbba5` and 1.16.1 ends with an error.
The guard has a price, lost answers that wait until after the freeze (the coordinator, 2026-12-26). On the same 600
models at default gaps, with one thread, 118 good answers of `547ecbba5` end as "Unknown". 1.16.1 has 26 of them.
All of these are drawn, with points that need the room. With presolve, 1.16.1 answers 97, 261, 408, 474, 486, 497,
and not 23, 32, 39, 40, 42, 44, 57, 62, 77, 82, 87, 95, 105, 112, 115, 125, 133, 139, 143, 161, 170, 172, 191, 201,
213, 220, 234, 245, 263, 265, 266, 273, 274, 285, 294, 296, 301, 303, 307, 308, 313, 345, 370, 377, 382, 383, 388,
394, 412, 413, 433, 443, 448, 450, 487, 496, 518, 533, 549, 568, 580. Without presolve, it answers 91, 97, 103,
139, 172, 227, 269, 280, 327, 332, 374, 408, 434, 486, 515, 547, 549, 561, 566, 569, and not 10, 25, 28, 32, 39,
44, 51, 57, 89, 143, 147, 191, 213, 215, 238, 245, 273, 282, 301, 303, 345, 388, 412, 443, 448, 457, 485, 496, 502,
542, 580. `far` 583 stays wrong with the guard, and 1.16.1 shares it: the fork is 0.089 above the optimum of
-524.688650000002, and the bound of 1.16.1 is wrong.

The price repair, `65b335209` with the node LP kernel on and `beda5c224` with it off, is a candidate to replace the
guard. A solution that needs the room gets a price: what it costs to move it back onto its rows with the same integers.
On 120 drawn all-integer models with row terms of 1e9 to 1e12, presolve on, the guard calls 66 "Optimal" that have no
solution. The repair ends 43 of them "Unknown", and all 54 models with a solution stay right.
At 8 threads it can move the path of a model without any price. A worker can't know the price, so it refuses a solution
that needs the room. It then keeps its higher cutoff and prunes less, never on an unproven value, and the LP is solved
again with a smaller tolerance. On `neos-3703351-marne`, kernel on, seed 0, that gives 5463 nodes for 5453 and the same
optimum, accepted by name (the coordinator, 2026-12-26). Other files may move the same way beyond 1,000 nodes.
Four models of the stored hunts still end falsely "Optimal" with it, at ten of ten seeds, as they did on its parents,
and so do four that were made for this:

- `9c404239` is a known fault (the coordinator, 2026-12-26). The repair rounds the activity of a row to a double before
  it compares it with the side. The sides are near 2e10, where doubles are 3.8e-6 apart. The point misses the rows by
  1.2e-6 and 2.0e-6 in the doubles that HiGHS reads, which is lost in the rounding, so it gets no price. The model is
  infeasible, and 1.16.1 says so. `1fd236e00` (kernel on) and `c59ca9ece` (off) end it "Unknown", but they missed
  their line and wait until after the freeze: see "Price of the rounding room" in the ledger.
- The models `w7`, `w9`, `w13` and `w18` in `experiments/room-price/worker/` are of the same kind, and don't block (the
  coordinator, 2026-12-26). Rounding hides a miss of 3e-5 to 6e-5 beside terms of 1e12. `65b335209` ends "Optimal" 20
  better than the best exactly feasible value, at 1 and 8 threads, at both seeds tried (2 and 3).
- `4bff9d5f`, and `9ac948bf` with the kernel off, miss a row in the decimals of the file only, by 9.8e-6 and 1.2e-6. In
  the doubles that HiGHS reads, the points meet every row within 1e-6. No check on the model it reads can see that.
- `2d278e23` is unresolved. The point misses a row by 1.0e-6 to 1.1e-6 in the doubles, and rounding hides that as well.
  With unrounded misses and the kernel on it ends "Optimal" at another point, which meets every row within 1e-6. With
  the kernel off it stops at the time limit. 1.16.1 is wrong on it, too.

Two drawn models without a large number in them also get points that miss a row, `1154049` and `1012177` of the
generator `freegen.cpp`. They have integer columns without bounds, and with presolve off the solver sets some of those
near 1e16, where doubles are 2 apart. 1.16.1 does the same, and more points in the fork are like that. Over 200 seeds
at one thread, the final point misses a row by more than the tolerance at this many:

| Model | 1.16.1 | guard `a517f077c` | price repair with the flip repair, `536e881a8` |
| --- | --- | --- | --- |
| `1154049` | 6 | 19 | 18 |
| `1012177` | 0 | 4 | 0 |

The misses go up to 3.9e3 (1.16.1, seed 32). Every run ends "Optimal" at the right value. It doesn't block the freeze
(the coordinator, 2026-12-26). Why the fork does it three times as often is a question for after it. The 69 permitted
files show nothing of the kind: on `d87442b21`, at seed 0 and 8 threads, the largest integer in an accepted
solution is 20777, in a sub-MIP of `blend2`.

Five more entries under `bank/open/` are of this kind, open and excused as well (the coordinator, 2026-12-26):
`wrong-false-optimal-e6de6f39` (`small` 22751), `-99d587c3`, `-00dd4c14`, `-f5111070` (`small` 40241) and `-f9ab78cf`
(`small` 40454). Each has an equation whose integer terms cancel its side almost completely. The side has about 20
digits, and what is lost when it is rounded to a double is divided by a coefficient near 1e-11. In 22751 that is
3.2e-9 over 6e-12, and with presolve on n47 (`6e9ea9c64`) ends at 223517.4 instead of 222983, at ten of ten seeds.

1.16.1 shares most of this. On 1,080 drawn models of one such row, with sides near 5e5 and 5e7 and coefficients of
1e-12 to 1e-4, n47 is wrong on 46 with presolve on and on 5 with presolve off, and 1.16.1 on 461 and 488. On 43 of the
46, 1.16.1 is wrong as well: 31 times falsely "Optimal" and 12 times falsely "Infeasible". On the other 8 models n47's
answer is the worse one in kind, a false "Optimal". 1.16.1 ends at -600000 there, at ten of ten seeds, which is far
below the optimum and only recorded, as a gain of the tolerance. It has the right optimum on none of the 51. The
8 models have the form of `-99d587c3`, with these numbers:

| Presolve | `x1` | Side of the row | `x4` | `x5` | Optimum | n47, as the doubles have it |
| --- | --- | --- | --- | --- | --- | --- |
| on | -5e5 | -499999.999999816194 | 7e-12 | -6e-12 | 26258 | 26259.97 |
| on | -5e7 | -49999999.999999003752 | 8e-12 | -5e-12 | 124531 | 124797.22 |
| on, `-99d587c3` | -5e7 | -49999999.99999988088 | 8e-11 | -4e-11 | 1489 | 1490.12 |
| off | -5e5 | -499999.999999400648 | 1e-12 | -7e-12 | 599352 | 599364.28 |
| off, `-00dd4c14` | -5e7 | -49999999.999999725927 | 1e-12 | -7e-12 | 274073 | 275671.48 |
| off | -5e7 | -49999999.999999694905 | 1e-12 | -4e-12 | 305095 | 305473.80 |
| off | -5e7 | -49999999.9999995926 | 1e-12 | -6e-12 | 407400 | 409781.93 |
| off | -5e7 | -49999999.999999717989 | 1e-12 | -6e-12 | 282011 | 283122.06 |

`x2` has -7e5 beside -5e5, and -7e7 beside -5e7. 1.16.1 is right on neither of the other two entries: it says
"Infeasible" on 40241 and 40454 at ten of ten seeds, with presolve on and off. On 22751 it ends in "Solve error" with
presolve on and "Infeasible" with presolve off.
With presolve on, the first wrong commit is `f43c43c46` again (22751, 40241 and the three models of the table). With
presolve off, `f43c43c46` says "Infeasible" and `deec9344f` "Unknown" on the three models that were bisected. The
first to end "Optimal" is `005d15c9a`, which lets each violated row of a leaf prove that it has no point. Its parent
`4069f64ac` has the same bounds and says "Unknown". With presolve off n47 is wrong at 7 or 8 of 10 seeds.
Written in doubles (`as-doubles.mps`), none of the 51 models and neither 22751, 40241 nor 40454 has a failing finding
for n47, with presolve on or off. 1.16.1 is falsely "Infeasible" on 12 of the 51 with presolve on and 14 with presolve
off. No row with integer columns in the 69 permitted files has a continuous coefficient below 1e-10 of its largest
number. The smallest is 2.4e-9, in neos-4971100-bodrog.

The rehearsal heads for the freeze, `04542745f` with the node LP kernel on and `2d44b718e` with it off, were run on
the same 1,080 models at ten seeds: with one thread at default and at zero gaps, and with eight threads at default
gaps. Each head is wrong on the same 46 with presolve on, at every seed, and on none with presolve off. On 3 of the 46,
the first three rows of the table, 1.16.1 isn't convicted. The harness gives the same verdicts at seed 0. On the five
other models of the table the heads now end below the optimum, which is recorded as a gain of the tolerance.

The rows that presolve makes were looked at on `04542745f`: the 69 permitted files, seed 0, one thread, up to 180
seconds, with the restarts and the sub-MIPs. Among columns that can move their row by more than 1e-6, the smallest
continuous coefficient is 4.1e-5 of the largest number of its row in an equation, and 4.7e-11 in any row, an inequality
of neos-3761878-oglio. The 46 models go up to 5.7e-12. Smaller ratios, down to 3.0e-14, occur only in inequalities of
sub-MIPs of `blend2`, for columns that can't move the row that far.

`bank/open/wrong-false-infeasible-49fdb0eb` is a wrong answer that 1.16.1 shares, and it waits until after the
freeze (the coordinator, 2026-12-26). It is `parallel-273`, a model of the aimed test, with an unrelated subset-sum
row beside it: 8 columns and 4 rows. The exact optimum is 410572. 1.16.1, `6112faad9` and the n47 candidate
`e45487a5d` say "Infeasible" with presolve on and off, at three seeds, and so do the older `3df2e2d10` and
`f43c43c46`. n47 itself (`6e9ea9c64`) wasn't run.
The optimal point keeps `r0`, `r1` and `r2` with equality, at `x4` = 8555. With the doubles nearest to the numbers
the rows ask for an `x4` of at least 8554.99197 and at most 8554.96629. So the model in doubles has
no exact point, and "Unknown" is the best answer. `as-doubles.mps` is that model, and none of these builds has a finding there.
The fork should notice that the rounding of the numbers can decide this, and it doesn't. The LP of the model itself
closes the node with a ray that proves it empty by 1.03e-11, and the allowance for that rounding is 6.2e-12. It takes
the size of each column from the point of the LP, where `x4` is 0. With the largest sizes that the column bounds
allow, `6112faad9` ends as "Unknown". Why 1.16.1 says "Infeasible" isn't traced. LP-104 has the plan for the repair.

`bank/open/wrong-false-optimal-c740ae7a` is a wrong answer that waits until after the freeze (the coordinator,
2026-12-26). It is `conv_63200160`, one of the generated models of LP-64: 9 columns and 9 rows. With presolve on,
`75825384f` and the trial head n46 end 5.6e-6 above the optimum of -1e-5. 1.16.1 ends 5.1e-6 below it, and that is
recorded as `numerical.tolerance-gain`. With presolve off it is the other way round: 1.16.1 ends up to 1.7e-5 above, at
32 of 40 seeds, and the fork 2.6e-5 below. Presolve subtracts from a row side of 6.3e9, where doubles are 9.5e-7
apart. The point then misses that row by 4.9e-7, less than the tolerance, and a cost of 22 makes it the loss. PRE-58
would carry the rounding of each side along.

`bank/open/wrong-false-infeasible-0a1c2516` and `bank/open/wrong-false-infeasible-8a5366da` are wrong answers of the
fork that 1.16.1 doesn't give. They are the drawn LPs `3-2390` and `5-7905`, with 5 columns, 5 rows and no integer column. At default
options `c07a972b9` says "Infeasible", and so does every older fork build that was tried, back to `24866300d` of 23 December. Presolve
off is right, and so is presolve without the aggregator. With an integer column beside the model both are right as well.
In the first model the aggregator leaves the row `9.4e-11 x1 - 4.2e-11 x3 + 8.8e-11 x4 >= 2.06e-10`. Presolve drops the first two
terms. In a MIP `relaxRowForTerm` counts them as an error of the side. In an LP it returns at once, since "a miss of
small_matrix_value stays that small". Here the last coefficient is as small, so the bound of `x4` is wrong by about 1. A trial that
counts the terms in an LP too cures this model. On 43,000 drawn LPs it takes the false "Infeasible" from 21 to 17 and loses no
answer. It doesn't cure the second model, whose cause isn't traced. 1.16.1 has 1484 false "Infeasible" on the same LPs.
They wait until after the freeze (the coordinator, 2026-12-26), and LP-106 has the lead for the repair.

`bank/open/wrong-false-optimal-ae9436d3` is the drawn LP `3-3786`, with a wrong answer that 1.16.1 shares: -7215779, and the optimum is
-8434194. It belongs to LP-106. On the 43,000 LPs at default options the fork has 58 false "Optimal" and 1.16.1 has 48.

`product-chain` is aimed: a hunt's generator of such chains was wrong once in 30,000 models, mostly
where upstream was as well. Nearly all of its wrong models had a last term of the chain as large as the
other large terms or larger. The family keeps that term at 0.01 to 10 times the largest other one. At
100 times upstream searches without end until the harness runs out of restarts. A model is
drawn again if its best point misses a row by more than 5e-7 once doubles hold the numbers.

**`regressions`, `extremes-heavy` and `hunts` run in the background and do not block a freeze**
(the owner's rule, 25 December 2026: only defects that real benchmark models can plausibly hit with
default options and could invalidate the full Mittelmann-method run block a freeze; synthetic
extreme-number edge cases are repaired in the background). When checking `regressions`, five seeds
on portable and v3 catch faults that one seed misses (`505778fdf` had nine failing models across
five seeds, with at most three in any one seed).

Both fail for `incomplete.must-solve`: no answer within the limit where upstream has one in a
tenth of it. For judging faults against upstream 1.16.1, one ten-seed comparison using the
harness's verdict replaces the earlier per-model exception rules; a model may be excused with one
line of reason and a twin file ([`experiments/undecidable-unknown/RULE.md`](experiments/undecidable-unknown/RULE.md))
is optional.

`extremes-heavy` draws the seven families three times larger and searches for a proof of every optimum. `hunts`
gives the stored models of the hunts of 25 December 2026 to the candidate as they are, and skips
what upstream gets as wrong. Both run in the background and are repaired after a freeze unless a
finding could hit real benchmark models.

### Stray entries (`run strays`)

A sum that should cancel leaves an entry of 1e-17 to 1e-11 in a file. HiGHS 1.16.1 drops entries up to
1e-9 when it loads a model. The fork kept them, and where presolve reduced a row to one of them
beside the rounding error of its side, the quotient of the two decided a column. `stray-entries` draws
balances of flows, or equations and their combinations, that add up to such an entry on a free,
half-bounded or bounded column, continuous or integer.

The planted point is exactly feasible and proven optimal, because each side counts its stray terms.
Leaving the column at 0 instead convicts nothing: the exact model then forces it to 0, and a solver that
moves it gains by its tolerance. That is why the harness finds five of the first models of this fault
infeasible, whatever a solver says of them.

1.16.1 got all of 26,940 cases right with nothing skipped. `a517f077c` and `5dc034073` said "optimal" at
a worse value on about one case in 4,000 and gave no answer on one in 500 that 1.16.1 solves. 1.16.1 with
`small_matrix_value = 1e-12` is wrong on one case in 16, and is the faulty solver of the self-test.
`scale-rows` is left out, because it can lift an entry above 1e-9.

### Optima lost inside the tolerance (`lost.optimum`)

The kernel lets "optimal" miss the optimum by 1e-5 of its size. At an optimum of 1e7 that is a
hundred units, so an answer can be wrong in its integers and pass. Every "optimal" is therefore
held against the best exactly feasible point the harness has for the model, from any rewrite, the
search, upstream, the reference or a stored certificate. A loss above 1e-5 is a finding:

- `lost.optimum` from 0.01 upwards. It fails a gate that is held against upstream, unless upstream
  loses 0.01 or more on the same text too, or its answer is wrong. Elsewhere it is recorded.
- `lost.slightly` below 0.01, or if the answer is only inexact: its integers give a point as good as
  the best one known, it keeps the tolerances of `tol.rs`, for a row also the one relative to its
  size, and it loses at most 1e-6 of the optimum's size. It is only recorded, and no policy can
  change that. The limit of 1e-6 was set on 25 December 2026 after three such losses were seen, of
  1.4e-7 of the optimum at most. Integers that can't be settled count as wrong.

Three losses are not findings, since no solver in double precision can avoid them: one that the
rounding of the objective explains, one on a model whose rows have terms too large for doubles to
hold the row to 1e-6 at the better point, and one that reduced costs and multipliers under HiGHS's
dual tolerance of 1e-7 add up to.

A loss without a proven point is not seen. A small one often comes from two rows that are almost
parallel: multipliers of 1e5 to 1e9 turn a row miss of 1e-10 into 1e-4 of the objective. The three
exceptions don't cover that, which is why a loss below 0.01 never fails.

### Two builds of every candidate (`MT_BUILD_PROFILE=v3`)

`portable` has no fused multiply-add and `best` has. `HighsCDouble` multiplies with it where it is
there, so an answer can be wrong in one build only: an objective that is not a number at 1.34e300 in
the portable build, a hang near 1e300 in the other. `best` takes two builds and a training run.
`v3` has its instructions and builds as fast as `portable`:

```sh
eval "$(MT_BUILD_PROFILE=v3 CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)"
```

Upstream stays the portable shim there, which is what its users have.

### Larger planted models (`run cycles`)

`run cycles` builds independent-set models from pentagons joined by random edges
that preserve one optimal choice (2 vertices per pentagon). The kernel checks
that point and enumerates each pentagon separately to prove the bound, while the
LP relaxation scores 25% higher by taking half of every vertex. `light` and
`gate` draw smaller versions; benchmark batteries keep their original mix.

### Sanitizer builds (ASan and UBSan)

```sh
eval "$(CANDIDATE_SRC=~/src/HiGHS toolchain/build.sh sanitize)"
toolchain/check-sanitize.sh
target/release/mip-torture run light --sanitize
```

`check-sanitize.sh` runs generated models and one replay. Full `run` treats the
instrumented build as a candidate even when built from upstream (HiGHS 1.16.1
fails stored cases the fork fixed).

- Only `run` and `replay` accept `--sanitize` (requires bubblewrap and uses
  `MT_SANITIZED`; pass `--solver candidate` when replaying older bank entries).
- Because ASan reserves a huge virtual address range, this worker uses ASan's
  periodic RSS check instead of the normal address-space cap (not a hard limit).
- Benchmarks ignore `MT_SANITIZED`.

### Sandbox and worker crash limits

Bubblewrap mounts worker binaries individually, not their parent directories, so
supply self-contained executables. Keep experiment data out of system directories
and historical HiGHS library directories, which workers can read.

After a crash or missed deadline, the next request spawns a fresh worker, up to
16 replacements per job (including shrinking; clean replies do not reset the
count). Exhausting replacements stops the job and keeps the last failing case for
replay. If a worker crashes while shrinking another failure, the bank keeps both.
Summaries separate `findings_seen` from `findings_during_shrinking`.

### Multi-machine sharding (`./shards`)

Generate one plan after setting `MT_CANDIDATE`, copy the same plan, checkout,
binaries, bank, and (for `corpus`) corpus to each machine, then run one shard per
machine and collect the results:

```sh
./shards plan light --seed 38471 --shards 2 --jobs 4 >plan.json
./shards run plan.json 0 results    # machine A
./shards run plan.json 1 results    # machine B
# Copy every results/* directory intact into one fresh results/ folder.
./shards collect plan.json results
```

- Pass `--seconds` on `plan` to override duration per shard; reusing a plan and
  shard repeats the random streams, while a new plan starts a separate run.
- Return every shard directory **even on failure** (it holds `run.jsonl`, a
  receipt, and new failures in its private bank copy).
- Replay stored failures with `mip-torture replay <directory> --solver <solver>`
  from the collector's `finding` line, and copy new entries into the main bank
  before the next plan.
- Only `collect` gives the verdict (`0` clean, `1` findings, `2` missing,
  duplicate, mismatched, or damaged shards). Sharding is for correctness runs
  only, not `speedup`.

## Benchmarking modes and workflows

### Running a quiet comparison

Run an A/A control of the baseline against itself before timing a change:

```sh
MT_CANDIDATE="$MT_BASELINE" target/release/mip-torture bench bench --jobs 2 > control.jsonl
target/release/mip-torture speedup --jobs 2 > comparison.jsonl
```

Verify `no difference shown`, `sandboxed: true`, and distinct CPUs in `held_on`
before starting the second command. `taskset` and lock files keep concurrent
benchmarks on separate CPUs, though other apps or compilers can still interfere.

One long 1-thread round takes 40–60 minutes on four cores (up to four rounds).
On an [Amp Box](https://ampcode.com/docs/boxes), use a dedicated machine and a
background service (`amp boxes exec --as-app` caps at one hour), write JSONL to
persistent disk, and discard interrupted runs.

### Answers that stop inside the tolerances (`finish`)

The kernel takes a gap of 1e-5 of the objective and a point that misses a row by 1e-6.
HiGHS closes its gap to 1e-6 in all, so a solver that stops sooner is not wrong, and it is
faster without being better. On the family `close-costs`, knapsacks with costs in the
millions, `faulty-stops-early` takes half the time of HiGHS and every answer of it passes.

`finish` in each comparison and in the summary of `run` counts the instances that both
solvers called optimal and that one alone finished worse: with a worse point than one of the
other that misses nothing (`worse`), with its own gap open (`open`), or with a point that
misses an integer, row or bound by more than rounding explains, 1e-9 of the size of its
terms (`missed`). A solver on another path does each as often as the baseline. A corpus file
counts once in a comparison, however many neighbours of it were timed.

`looser` names what the candidate alone did so often that a fair coin would do it less than
once in 4000 times. Twelve instances, and none of the baseline, are the fewest that show it.
`speedup` does not hold while it names anything, and `looser` in its last line has the battery,
the count and the figures. It exits 1, as for any speedup that is not shown.

That refuses an honest candidate in fewer than 1% of runs: 36 readings of a coin (three
batteries, three counts, four rounds) at 1 in 4000 each. In practice it is far less. Upstream
against itself with another seed left 24 instances of 17,092 on one side alone, 23 of them
`missed` and split 12 to 11.

Most generated instances have small costs and hardly show an open gap: read it on the corpus.

### A verdict needs enough pairs (`not shown`)

The interval of a comparison comes from resampling its instances. One instance resampled is always
itself, so its interval has no width, and any difference above 1% was "slower" or "faster". On
26 December 2026 `long-bench-t8` read "slower" at 1.0832 on a single pair.

A verdict now needs at least 8 pairs in the bracket (`bench::FEWEST_PAIRS`) of at least 5 different
instances (`bench::FEWEST_INSTANCES`). A corpus file is one instance, however many neighbours of
it were timed; a generated model is one of its own. With fewer the verdict is "not shown", also
when no pair is in the bracket, and `ratio`, `low` and `high` are still printed if there is one pair:

- A battery that must say "faster" fails.
- A battery that must not say "slower" passes. In the sequential mode it is still timed for another
  round, up to four, while it leans to "slower", and the pairs of all rounds count together.
- A battery fails as before if an answer failed, or if no pair at all was concluded on.

The `comparison` line has the counts as `pairs` and `instances`, and what is needed as `fewest`. The
`speedup` line repeats the counts for each battery. A guard that says "not shown" has guarded
nothing: on a fast machine few of the 19 long files reach 20 seconds.

### Timing at eight threads (`speedup t8`)

`speedup t8` times `bench-t8`, `corpus-bench-t8`, and `long-bench-t8` at
`threads = 8` (long bracket 20 s instead of 30 s). Each job pins 8 processors
(one thread per physical core where available; 1 job on an 8-core `a1.xxlarge`
orb). Parallel-search changes must pass `speedup t8` and not regress `speedup`.

```sh
target/release/mip-torture speedup t8     # 8-thread verdict for development
target/release/mip-torture speedup        # 1-thread guard
```

### Fixed-round planning (`--effect` / `--rounds`)

Default sequential `speedup` adds rounds (up to four) when a result leans one way
and reads at `2.0×` interval width + 1% margin. Fixed-round mode sets rounds
before timing and reads each must-win battery once after its last round at
`1.5×` width + 1% margin (minimum 2 rounds; guard batteries stay at 1 round,
`2.0×`).

```sh
target/release/mip-torture speedup <battery> --effect 0.15 --share 0.40  # rounds for 15%, on 40 files
target/release/mip-torture speedup wide --rounds 4                         # explicit round count
```

`--effect` and `--share` go together. They pick the rounds from `bench::FIXED`,
sized for the 40 files of `long-wide-t8` at eight threads on seed-changed upstream
noise. `--share` is the part of the pairs that reaches the 20 s bracket on the
timing host. Between two columns or rows the harness takes the smaller one. It exits
`2` for a share under 26%, for a speedup under 8%, and for a
battery that must say "faster" on another number of files (give `--rounds` there).

**On the sealed files, set the older and higher counts yourself with `--rounds`, before the
run.** Every look at them counts, and a run with too little power wastes one. For 20, 15, 10
and 8% these are 2, 3, 8 and 14 rounds with 52% of the pairs in the bracket, 2, 4, 11 and 18
with 40%, and 3, 7 and 17 with 26%, where 8% needed 28. They keep 80% power at the older noise.

The table rests on the noise of a seed change, measured on 2026-12-22 on the 19 files of
`long-bench-t8`, on an orb: the log ratio of a pair has sd 0.168 (95% interval 0.083 to
0.229). The table before it assumed 0.283. A cell went down only where the fewer rounds keep
80% power at 0.229. Each cell has the rounds, the power at sd 0.168, 0.229 and 0.283, and the
highest rate of false "faster" in simulations of a solver that is different and no faster,
at 0.168 and 0.229:

| Expected speedup | 52% in the bracket | 40% | 26% |
| ---: | --- | --- | --- |
| 20% | 2: 100 / 99 / 93%, 0.17% | 2: 100 / 97 / 84%, 0.30% | 2: 98 / 85 / 65%, 0.43% |
| 15% | 2: 98 / 84 / 64%, 0.17% | 3: 99 / 88 / 67%, 0.23% | 4: 98 / 82 / 60%, 0.27% |
| 10% | 6: 98 / 84 / 66%, 0.11% | 8: 98 / 85 / 66%, 0.14% | 12: 98 / 83 / 62%, 0.12% |
| 8% | 10: 97 / 84 / 66%, 0.08% | 13: 97 / 83 / 64%, 0.13% | 20: 97 / 82 / 62%, 0.11% |

Fewer rounds cost power, not false "faster" verdicts. Three things make the power uncertain:

- The noise comes from 32 pairs on 12 files, and three of them (`mc7`, `g200x740`,
  `mine-90-10`) hold 82% of its squares.
- The noise of the 40 sealed files is not measured. If it is still 0.283, the ten cells that
  changed have about 60 to 67% power.
- The power is for gains that differ between files by sd 0.05. With sd 0.10 the 8% row falls
  to about 75% at the measured noise.

"No difference shown" is then weak evidence against a small gain. Before a fixed-round
verdict is read on another host, compare the share of its A/A control, and its noise, with
the figures here. An A/A control takes one path twice, so its noise is that of the timing
alone and not the 0.168 of a seed change: on the orb, one round had 8 of 19 pairs in the
bracket and read 1.0108 (0.9811 to 1.037).

### The verdict on a stack or a milestone (`speedup wide`)

`long-wide-t8` must say "faster" after the planned rounds. `bench-t8`,
`corpus-bench-t8` and `long-bench-t8` are timed first, for one round each, and must
not say "slower". The sealed models are read only if all three pass, which "not shown" does. The command
logs its look by itself, and it exits `2` without fixed rounds and with `--panel`,
since both would read the sealed models again and again.

Measure the share first, with the baseline against itself on the timing host. That
run is also the A/A control. It exits `1`, because a build is not faster than
itself; read `verdict` and `share` of `long-wide-t8` in its `speedup` line:

```sh
eval "$(MT_BUILD_PROFILE=best toolchain/build.sh upstream)"      # or the baseline of a stack
MT_CANDIDATE="$MT_BASELINE" target/release/mip-torture speedup wide --rounds 4 --look "A/A control and bracket share"
target/release/mip-torture speedup wide --rounds 11     # 10% at a share of 40%, the older count
```

A share from 40 files and 4 rounds is within about 8 points, so use the lower end
when it is near a column.

A milestone uses a fresh draw and the best build of upstream as the baseline, as
above. `speedup t8` stays the verdict for development.

The 19-file guard catches only large slowdowns. At 52% in the bracket it calls a
solver that takes 20% longer "slower" 11% of the time, and one that takes 30% longer
29%. At 26% it is 15% and 26%, and it also stops 4% of solvers that are no slower.
That is at the older noise of sd 0.283. At 0.168 it is 42% and 80%, and 31% and 58%.

### Headline builds (`MT_BUILD_PROFILE=best`)

Headline comparisons build upstream 1.16.1, baseline, and candidate with the same
flags (`-march=x86-64-v3`, LTO, `-ffp-contract=off`) and two-pass PGO trained on
29 recorded non-benchmark `corpus` files:

```sh
eval "$(MT_BUILD_PROFILE=best toolchain/build.sh upstream)"                              # MT_BASELINE
eval "$(MT_BUILD_PROFILE=best CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)"
target/release/mip-torture speedup wide --rounds 4      # 15% at a share of 40%, the older count
```

`toolchain/build.sh upstream` writes the release next to its worker, and the harness then takes
that worker for upstream: known bugs are skipped as with the toolchain's own shim, so a pair
that upstream gets wrong isn't compared and doesn't fail the verdict.
`speedup` exits `2` if candidate and baseline profiles differ. Inner-loop runs
use the default `portable` profile.

### Tracking panel (`--panel` and `--track`)

`--panel` adds one round on the fixed panel in `batteries/panel.toml` (a fixed
seed `speedup` refuses for verdicts) so small 1% gains stay visible without
affecting verdicts or exit codes (unless an answer is wrong). `"frozen": true`
confirms the texts match the recorded digest. Milestone claims still require
fresh-draw `speedup wide` against the best build of upstream 1.16.1.

On pairs where neither build finishes in time, `--track` (on automatically for
the panel, or via `bench --track`) reports the primal-dual integral ratio and
when the candidate first reached the baseline's final gap (or `"never"`). These
metrics are tracking-only.

### Search-path diagnostics (`--diagnostics`)

Check whether a patch changed the search tree separately from timing (collecting
counters adds overhead, so only `bench` supports `--diagnostics`):

```sh
target/release/mip-torture bench bench --diagnostics --jobs 1 --cases 500 --seed 38471 > comparison.jsonl
jq 'select(.event == "comparison") | {rounds, ratio, verdict, diagnostics}' comparison.jsonl
```

A `timing` line has `died`, the signal or exit code and the end of stderr, when a solver
crashed on it. With `--diagnostics`, `timing` lines report `nodes`, `lp_iterations`, `ipm_iterations`,
`crossover_iterations`, and an `answer` hash (status, objective, bound, point)
with baseline first. A fork that counts the work it clears when one worker ends
the search also reports `discarded_nodes`, `discarded_lp_iterations` (a total),
`discarded_heuristic_lp_iterations` and `discarded_sepa_lp_iterations`; they are
in none of the other counts, and `null` for a build without them. First five completed pairs with differing node counts:

```sh
jq -c 'select(.event == "timing" and .states == ["solved","solved"] and
       (.nodes | all(. != null)) and .nodes[0] != .nodes[1]) |
       {family, instance, seconds, nodes, lp_iterations, answer}' comparison.jsonl | head -5
```

Equal counts can still hide different trees. Use a fixed seed to inspect, then a
fresh `speedup` seed to decide.

### Counting LP iterations (`mip-torture work`)

A change that takes another path moves the time of one long model by a third, so a gain of a
few percent needs many solves, and timing them needs a quiet machine. LP iterations are the
same on any machine for one build, model, seed and thread count. `work` runs and reads such
an experiment on any orb, as many solves at once as fit. It measures work and gives no
verdict on speed: that stays with `speedup`.

```toml
# tree-cap.toml
corpus = "{corpus}/long"            # or families = ["blocks"], size, cases and draw
seeds = [3, 4, 5]                   # every side solves every model with each
base_seeds = [0, 1, 2]              # more seeds of the baseline alone, often there already
time_limit = 900
options = {threads = "8"}           # one thread if this says nothing
apart = ["neos-885086"]             # reported, and left out of the mean
base = {solver = "baseline"}        # `candidate` where a side names no solver
line = {ratio = 0.95, below = 1.0, flag = 1.25}   # optional: set it before the run if the result decides a landing
[arm.cap.options]
mip_some_new_option = "10"
```

```sh
target/release/mip-torture work tree-cap.toml --rows rows.jsonl --reuse master.jsonl
```

Every solve is a row in `--rows`, and a row that is there is not run again: an experiment goes
on after an interruption, and `--reuse` takes the rows of a baseline from anyone who has the
same build. A row names the text, the bytes of the worker, the options and the seed.

Each `arm` line has the geometric mean over models with its 95% interval, the same without
the model that helps most, every model's own ratio, the models a side did not finish and
`finish`. A model above `flag` whose own interval is above 1 is run again on ten fresh seeds
a side, and stops the change if those alone flag it again or a side does not finish one of
them. Both sides share their random seeds, so where a change does not reach, it adds no
noise. `moved` names the models on which it took another path at any seed: another status,
bound, point, or number of nodes or iterations. Every answer is judged, the conclusions and
optima of one model must agree, and a few solves of each side are repeated: `sound` is false
when an answer fails or a repeat has another status, bound, point, number of nodes or of
iterations, or another `serial_work`, the counted work of the main thread, from a build that
reports it.

Iterations that a build discards when one worker ends the search count in the lines only if
every side reports them. How many there are depends on timing, so two runs of one solve can
differ in them and in nothing else: `repeats.discarded_differs` in the last line names such
solves. Each line therefore has the same reading without them as `kept`, and under
`iterations` what each side kept and discarded and in how many of its solves. An arm or factor
meets a line only if its ratio and the upper end of its interval do in both readings. Models
are flagged by the reading with them, and `kept.flagged_alone` names those that only the other
one would flag. Lines registered before 24 December 2026 were judged by the first reading, and
those verdicts stand.

Iterations saved by stopping sooner inside the tolerances are not saved. No arm or factor
meets a line while its `finish` calls it `looser`, by the rule of `speedup`
([above](#answers-that-stop-inside-the-tolerances-finish)), and `looser` in the last line
names it with the count and the figures. A factor is read from pairs of runs with and without
it. A model counts once, however many seeds solved it, so with fewer than twelve models
nothing can be called looser: read the counts yourself there. An honest arm is refused in
fewer than 0.08% of experiments, and any of eight honest factors in fewer than 0.6%.

`work` exits 0 if every arm or factor meets the line, or without a line if the rows are
sound and nothing is looser.

Several changes at once are cheaper as factors than as arms, since every run then counts
for every change:

```toml
[factor]
cap = {mip_some_new_option = "10"}
reset = {mip_other_option = "true"}
```

Up to four factors run in all combinations, and five to eight in sixteen that keep every
factor apart from every pair. The lines say what each `factor` does, which `pair`s do more or
less together (`sure` at twice the interval), and what the `stack` of all of them reads
beside the product of the factors.

A model that any run did not finish is in none of these means. Every `factor` line names it
under `dropped`, with the factors that were on in each run that stopped, and under `lost` if
the baseline finished it at that seed. While a model is lost no factor meets the line, since
what each of them costs there is unknown. Take out the factor that stops it and read again:
with up to four factors the rows are all there.

What it can show, from the seed noise of 47 corpus models that finished in 60 seconds on the
fork (`ec781939d`, one thread, three or four seeds, 0.24 root mean square in the log),
simulated for gains that differ between models by 0.05: with 50 models and five seeds a side,
a gain of 5% is shown in 61% of experiments and one of 8% in 92%; with 20 seeds of the
baseline, 77% and 98%. The 19 long files are fewer and noisier. With the noise of the harder
half of these models, five seeds show 8% in 43%. Use both sets.

### Screening an idea in ten minutes (`mip-torture screen`)

Most ideas save nothing, and a count on long files takes hours to show it. `screen` solves 26 quick
files with and without a change, on eight processors in ten minutes, and says "stop" or
"worth a registered count". It never says that a change is good.

```sh
toolchain/build.sh corpus-screen                                             # once: its files, into $MT_CORPUS/screen
eval "$(CANDIDATE_SRC=~/src/highs-idea toolchain/build.sh candidate)"        # the change
eval "$(BASELINE_SRC=~/src/highs-main toolchain/build.sh baseline)"          # the build without it
target/release/mip-torture screen TREE-99 --rows tree99.jsonl --jobs 8
target/release/mip-torture screen TREE-99 --rows tree99.jsonl --jobs 8 --options mip_new_option=true   # an option of one build
```

The first word is the idea's name in the catalog. Without `MT_BASELINE` the baseline is the
candidate itself, for a change that is an option (`--options`) or a variable of the process
(`--env`); `--base-options` and `--base-env` set those of the baseline. Run it on b1 or b2, in the
bulk queue: `~/screen` there has the tool, its files and a job to copy, and its `README.md` says how.
Orbs count no instructions, and there LP iterations decide alone. `--reuse FILE,...` takes the
solves of a baseline from an earlier screen of the same build, which saves half of the time.

A pair is a neighbour of a file, the same rows under other costs, solved by both sides at one random
seed and one thread. A block has 67 pairs, more of the files that are quick and that chance moves
far, and there are four blocks. `batteries/screen.toml` lists the files. All are development files that `permitted`
prints. Which neighbours and seeds a change gets follows from its bytes and options, so asking again on
the same server gives the same answer. Don't ask on both: they build one commit to different bytes, since
HiGHS builds in its commit hash, shortened to nine characters on b1 and to ten on b2. The other server can
draw other pairs. There are four rounds that share no seed, and no seed is one that a count
would use. No solve is started after nine minutes: on a server that is busy a screen is read with the pairs it
has, and the same command again goes on from there. Each use adds a line to `experiments/screens.jsonl`: commit it
with the ledger row.

What it prints is a mean over files, each of which counts once:

| Reading | What it is |
| --- | --- |
| path | on how many pairs the change took another path |
| lp iterations, nodes | the count of the change over that of the baseline |
| instructions | user instructions of the whole solve, where the machine counts them |
| per iteration | instructions for each LP iteration |
| root gap closed | how much of the gap between the first LP and the optimum is closed before the first branching |
| primal integral | the gap of the best point to the optimum, as a mean over the LP iterations of the longer side |
| large files | instructions on the three files of 38,000 nonzeros and more after presolve |
| unfinished, tolerances | solves that hit the limit, and answers that needed the tolerances |
| count | what the build counts itself |

`by_file` in the JSON line has each file's own ratios, and the rows have every solve.

**The answer.** A change is stopped at once if an answer of it is wrong, disagrees with the
baseline, or stops sooner inside the tolerances. Otherwise it goes on when one of these holds:

- Every pair takes the same path, and the instructions are at most 0.995 of the baseline's with the
  whole interval below 1. Nothing here is chance: one thread repeats its instructions to 1 in 100,000.
- LP iterations are at most 0.95, or instructions are at most 0.95 once 0.75 of the 95% half-width is
  taken off. After each block but the last, the whole half-width is taken off both, and a change that
  fails is stopped there.
- An LP iteration surely takes less than 0.99 of the instructions, all of them read less than before, and
  there aren't surely more iterations.

With `--line NAME=SHARE` the build's own count decides instead, and nothing else does. A build counts by
defining `extern "C" const char* mt_counts()`, which returns `NAME=<part>/<whole>`, such as how often a
rule fires out of its chances. That needs no luck and no saving yet, so ask for it first where you can.

**What the answers are worth.** On 23 December 2026 one thread screened 21 changes of known effect, with every line
set before the first run ([MEAS-18](experiments/directions/measurement.md)). It met all three:

| In the ledger | Goes on | Is stopped | Line |
| --- | --- | --- | --- |
| 7 gains | small-wins batches 5, 6 and 8, HEUR-07, LP-64, `master` over upstream 1.16.1 | LP-02 | at most 1 is stopped |
| 3 losses | none | TREE-55, HEUR-16, CUT-01 with both options | none goes on |
| 11 without an effect | HEUR-04, CUT-01 with one option | 9 others, 4 of them idle changes | at most 4 go on |

Another round doesn't change an answer: each of the three that disagree with the ledger came out the same on all four,
which share no seed. Look at what the change does instead:

- LP-02 changes how nodes from the queue start. On the same files its gain shows at eight threads, 0.953 (0.919 to
  0.989) in LP iterations, and not at one.
- HEUR-04 takes 0.94 to 0.95 of the instructions on these quick files. The ledger has no gain on long ones.
- CUT-01 with one option goes on for a single file, enlight8. Read `by_file` before you believe a mean.

Four of the six gains that went on keep the path, and the other two make an LP iteration cheaper. The test holds no
gain that saves LP iterations at one thread. For such a change only simulated rates stand, from the seed noise of
`master`: a gain of 5% on every file is stopped once in 13 times, one of 5% on half of the files more often than not,
and a change that takes another path and saves nothing goes on once in five times.

**What it can't judge.**

- A gain that comes from the parallel search. With `--threads 8` each pair is solved by eight threads that share a
  processor, which takes the path of a real run at eight threads. Read by LP iterations there, the screen stopped both
  gains it was tested on (PAR-56, and CON-01 with CON-04) on all four rounds. The ledger had read them on older bases.
  PAR-56 has since shown no gain on the stack over the long files either; CON-01 with CON-04 hasn't been read there. One case is
  no test, so eight threads need `--line`.
  Without a count of the build's own, use `work` on `corpus/long`.
- Time saved by waiting less or by touching less memory, since no count shows it. Use `speedup t8`.
- A gain under 5% on another path. Take it to a batch (the third exception in [AGENTS.md](AGENTS.md)).
- A change for one structure. `path` says on how many files it acted: if on few, count it with `work` on
  files that hold the structure.
- What happens only in a large tree. The three large files here end at the root. Those with a tree take from
  20 seconds to more than 15 minutes a solve, and none is in the set yet. A change that is worth a count must
  still prove itself on `corpus/long` and on large files.

### LP and HiPO workflows

`run lp` tests primal/dual simplex and `run hipo` tests interior point and
crossover against a separate `bank/lp`. `run ipx` is the same for IPX, which does
HiPO's crossover, and takes any candidate build. Every HiPO worker (`highs-hipo`,
`candidate-hipo`, `baseline-hipo`) links a pinned pthread OpenBLAS 0.3.29 built
from source via `RUNPATH` because Debian's `openblas-serial` lacks locking and
corrupts 8-thread HiPO factors (`./ci` enforces this).

```sh
toolchain/lp-corpus.sh
target/release/mip-torture run lp
target/release/mip-torture speedup lp-bench lp-corpus

toolchain/build.sh highs-hipo
toolchain/build.sh highs-hipo-ref   # only for reference-BLAS candidates (hipo-ref, hipo-ref64)
eval "$(BASELINE_SRC=~/src/highs-before CANDIDATE_SRC=~/src/highs-after toolchain/build.sh baseline-hipo candidate-hipo)"
target/release/mip-torture run hipo
target/release/mip-torture speedup hipo-bench hipo-corpus
```

The 15 `lp-corpus` Netlib LPs have no stored proofs. Reserve `lp-holdout` and
`hipo-holdout` (9 separate Netlib families) for frozen finalists and log every
look in [experiments/README.md](experiments/README.md).

### Sampling additional suites (`--sample`)

The [additional suites](experiments/benchmarks.md) add 74 LP, energy MIP, and
holdout models. Sample three repriced energy LPs:

```sh
toolchain/expanded.sh lp-energy
target/release/mip-torture bench lp-energy --sample 3 --jobs 1 --diagnostics
```

`--sample` draws files without replacement before loading them; reuse the printed
`--seed` to repeat selection and perturbations. `speedup` refuses `--sample`.

### Sealed models (`--look`)

`batteries/banned.txt` names the MIPLIB 2017 benchmark and infeasible sets, every
model in Mittelmann's MILP and LP tables, the holdouts, and the files that left
`long-wide.txt` because they were opened;
`batteries/holdout-stems.txt` adds whole holdout families by prefix.
`toolchain/build.sh` refuses to list one and moves any it finds to `retired/`.
`batteries/long-wide.txt` lists the 40 `long-wide` models, which may be installed
but stay unseen until a frozen stack is judged on them. `run`, `bench`, `speedup`,
`certify`, `work` and `screen` exit `2` on a corpus that holds any of these. `speedup
wide` gives its own reason; a frozen finalist or the run on the benchmark set needs one:

```sh
target/release/mip-torture speedup lp-holdout --look "frozen build 1a2b3c4, final check"
```

Each look is printed and appended to `experiments/looks.jsonl` before anything
runs, with the command and a digest of both workers. Commit that line. Only file
names are checked, so never rename one of these models.

`permitted` takes a list of names, file names or URLs and prints the names that are
not sealed, one a line. Every download goes through it:

```sh
curl -s https://miplib.zib.de/downloads/collection-v1.test | target/release/mip-torture permitted
```

### Before a job starts (`toolchain/preflight.sh`)

The harness can't refuse a run of the HiGHS binary itself. A job that calls one starts with this line, and
stops at the first fault in what it is about to run. Always give it `--models`, and `--blas` for a
build with HiPO. The other two are for when they help:

```sh
~/mip-torture/toolchain/preflight.sh --sums SHA256SUMS --models files.txt --reserved reserved.txt --blas bin/highs || exit 9
```

- `--sums` takes a manifest made with `sha256sum`. Use it where a job runs long after it was set up, or for the
  final check of a frozen build, and put the scripts, builds and lists of files in it.
- `--models` takes a list of names or a directory of `.mps` files. Each has to pass `permitted`, and an empty
  list is a fault. `--reserved` names files that are kept for another experiment.
- `--blas` is for builds with HiPO: the BLAS they link has to be safe to call from several threads.

It solves nothing and logs no look. Only names are checked, as everywhere here.

### Counting a structure before building for it (`toolchain/census.py`)

A change that acts on one structure needs files that hold it after presolve. This
command presolves each permitted file of the MIPLIB collection of up to 1.5 MB packed
(`--most`), gives the result to a detector of yours, and prints one JSON line a file:

```sh
toolchain/census.py /tmp/census --highs <build>/bin/highs -- ./my-detector > found.jsonl
```

The detector is any command that takes the path of an MPS file and prints JSON or text.
Nothing is solved, so the files found stay unseen for a later trial. A file that is
skipped, or on which the detector fails, gets a line that says so.

## Reproducing the CLI solution-export bug

On [this 8-column model](bank/cli/wrong-infeasible-point-233e5862/instance.mps),
HiGHS 1.16.1's C API returns `~2.5e-14` for `x52568`, whereas its CLI solution
file writes `0`. With coefficient `-320,000,000`, the exported point violates row
`a16924` by `8e-6` while still calling it feasible. Fork commit
[`50f7188`](https://github.com/mark-lawrenson/HiGHS/commit/50f718821af2e66c7e942189c664ba872f0d482e)
preserves all eight values (worst violation drops to `3.2e-22`). Reproduce on
upstream with `sh bank/cli/wrong-infeasible-point-233e5862/repro.sh` (pass
`--solver highs` instead of `highs-cli` to check the C API).

## Historical benchmark log

Ratios are candidate time divided by baseline time on identical drawn models,
with 95% intervals (below `1` is faster). All runs used the C API.

| Date | Fork commit | Baseline | Generated models | Small MIPLIB | Long MIPLIB |
| --- | --- | --- | --- | --- | --- |
| 10 Dec 2026 | [`d8141fa`](https://github.com/mark-lawrenson/HiGHS/commit/d8141faf06f8abe2f71f012d12a20418c9a1fa2f) | HiGHS 1.16.1 | 0.996 (0.995–0.997) | 0.983 (0.961–1.005) | **0.861** (0.786–0.920) |
| 12 Dec 2026 | [`42c3b75`](https://github.com/mark-lawrenson/HiGHS/commit/42c3b75673383e6782814fbe1515fda459be8081) | `d8141fa` | 1.0010 (1.0002–1.0017) | 0.9822 (0.9697–0.9951) | **0.9236** (0.8949–0.9495) |
| 12 Dec 2026 | `42c3b75` repeat | `d8141fa` | 1.0008 (1.0001–1.0014) | 0.9858 (0.9702–1.0040) | **0.9086** (0.8834–0.9342) |
| 12 Dec 2026 | [`50f7188`](https://github.com/mark-lawrenson/HiGHS/commit/50f718821af2e66c7e942189c664ba872f0d482e) (export fix) | `42c3b75` | 1.0002 (0.9997–1.0007) | 1.0063 (0.9963–1.0210) | 0.9982 (0.9903–1.0059) |
| 12 Dec 2026 | [`335ca35`](https://github.com/mark-lawrenson/HiGHS/commit/335ca358e6760604b52dc470759cecba420c4c4b) | `50f7188` | 0.9986 (0.9980–0.9991) | 0.9827 (0.9736–0.9920) | **0.9418** (0.9187–0.9631) |
| 12 Dec 2026 | `335ca35` repeat | `50f7188` | 1.0004 (0.9998–1.0011) | 0.9887 (0.9725–1.0079) | **0.9427** (0.9183–0.9642) |
| 12 Dec 2026 | `335ca35` vs upstream | HiGHS 1.16.1 | 0.9957 (0.9950–0.9964) | **0.9439** (0.9265–0.9622) | **0.7787** (0.7258–0.8278) |
| 12 Dec 2026 | [`e6a8d86`](https://github.com/mark-lawrenson/HiGHS/commit/e6a8d86c36fe41ef4c6213b9f05e3868579151fb) | `335ca35` | 1.0000 (0.9994–1.0006) | 0.9913 (0.9801–1.0026) | **0.9596** (0.9463–0.9723) |
| 12 Dec 2026 | `e6a8d86` repeat | `335ca35` | 1.0018 (1.0012–1.0024) | 0.9898 (0.9783–1.0029) | **0.9699** (0.9626–0.9778) |
| 12 Dec 2026 | `e6a8d86` vs upstream | HiGHS 1.16.1 | 0.9967 (0.9962–0.9972) | **0.9311** (0.9080–0.9563) | **0.7741** (0.7217–0.8271) |
| 18 Dec 2026 | [`77c3c66`](https://github.com/mark-lawrenson/HiGHS/commit/77c3c668ee950023f7b4effb04fd7877c5c84acc), 8t opportunistic | `d1febfb`, 8t | 0.995 (0.991–0.999) | 0.973 | **0.891** (0.847–0.937) |
| 18 Dec 2026 | `77c3c66` repeat, 8t opportunistic | `d1febfb`, 8t | 0.9941 | 0.9775 | **0.8361** (0.7742–0.8960) |
| 19 Dec 2026 | `77c3c66` vs upstream, 8t opportunistic | HiGHS 1.16.1, 8t | not run | not run | **0.624** (0.524–0.727) |
| 20 Dec 2026 | [`cecf8de`](https://github.com/mark-lawrenson/HiGHS/commit/cecf8de0f59826efcb78ad04bf18027cd3310948) vs upstream, 8t deterministic | HiGHS 1.16.1, 8t | 1.0015 (0.9987–1.0040) | **0.9262** (0.8950–0.9645) | **0.7616** (0.6641–0.8383) |
| 24 Dec 2026 | `8295a31e6` (experimental stack, not `master`), 8t deterministic, `best` | HiGHS 1.16.1, 8t, `best` | **0.974** (0.972–0.976) | **0.649** (0.571–0.739) | **0.3364** (0.2512–0.4477) on `long-wide-t8` (40 held-out files) |

Build notes:

- `8295a31e6` (24 Dec 2026, experimental 8t stack, not on `master`): `speedup wide --rounds 4` vs HiGHS 1.16.1 on a dedicated Ryzen 7 7700 (`MT_BUILD_PROFILE=best`, harness `50d2af9`, 300 s limit). Measured `0.3364` (`0.2512–0.4477`, about 3 times as fast), winning 57 of 66 qualifying pairs across 29 files (4 losses; 0 crashes; no timed answer failed the checks; `looser` empty). One-round `long-bench-t8` read `0.178` (`0.081–0.401`, 7 pairs). An earlier attempt on 23 Dec (`c61db4b3b`) measured `0.5893` (`0.412–0.860`) with 5 crashes that were repaired before `8295a31e6`.
- `cecf8de` (20 Dec 2026, 8t deterministic): `speedup t8` vs HiGHS 1.16.1 (`mip_opportunistic_search` off). Won 16 of 20 bracketed long pairs, lost 0; 8,799 generated and 43 small corpus pairs.
- `77c3c66` (18–19 Dec 2026, 8t opportunistic): adds `mip_opportunistic_search` (off by default; ends a round once `max(4, n/2)` workers finish; off matches `d1febfb`). Vs 1.16.1 (seed `7573859908930740964`), won 15 of 15 decided long pairs and solved 18 of 18 within 300 s (upstream solved 14).
- `e6a8d86` (12 Dec 2026): primal infeasibility checks, cut scaling, dual workspace reuse, and paired dense row pricing (the first three alone failed to repeat). 188,371 correctness cases, 0 skips. Vs `335ca35`: seed `14480351874079429821` took 2 rounds (27/29 faster across 20 files), seed `38471` took 1 round (13/14 faster). Vs 1.16.1 (`speedup --seed 14480351874079429821`): won 11/11 qualifying long pairs and 34/42 small pairs; 16/29 long models finished under 30 s on both, 2 timed out on both, and the fork solved a `neos-1456979` variant where upstream timed out.
- `335ca35` (12 Dec 2026): eight changes to row aggregation, bound calculations, conflict scans, and simplex routines ([harness `8623eac`](https://github.com/mark-lawrenson/mip-torture/commit/8623eacb139c8b3c1aaf2dd762b42ddadd80a45d)). 188,168 correctness cases, 0 skips. Vs `50f7188`: 13/14 long pairs (seed `5294956184316531844`) and 15/15 (seed `92741`), 1 round each. Direct upstream run used seed `641953`.
- `42c3b75` (12 Dec 2026): simplex iterations, factorisation, cut generation, and conflict handling (harness `8623eac`). Won 26/26 long pairs across seeds `15582175495213194488` (14 pairs) and `81373` (12 pairs); generated models +0.1% (under 1% margin).
- `d8141fa` (10 Dec 2026): mod-k separation, vector routine, cMIR heuristic, and four simplex routines; 19/19 long models faster. Other machines: seed `202` passed in 1 round (`0.908`, `0.875–0.935`), seed `303` in 4 (`0.870`, `0.790–0.927`); seed `101` (`0.873`, 18/19 faster) missed the threshold after 4 rounds. Without those seven changes, ratios were `0.998` and `0.997`.
