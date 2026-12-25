# Upstream HiPO bugs

## HiPO calls a single-threaded OpenBLAS from several threads

**Affects:** upstream HiGHS 1.16.1 and fork master up to e9d3962fe, built with HiPO against a single-threaded OpenBLAS without `USE_LOCKING`, such as Debian's `libopenblas0-serial` 0.3.29 (`openblas_get_config()`: `SINGLE_THREADED`, `openblas_get_parallel() == 0`). `toolchain/build.sh` pinned this library for HiPO builds.

**Symptom:** at `threads > 1`, OpenBLAS sometimes prints `BLAS : Bad memory unallocation! : 256 0x…`. This happens in uninterrupted solves and in solves stopped mid-factorisation. HiPO's factors come out wrong:

- The Newton direction's backward error (`max_res` in the `log_dev_level=1` iteration log) is 1.0 at every iteration, against 1e-16 to 1e-10 normally.
- Steps shrink to 1–4%, HiPO stalls, kktCheck fails at its best iterate (often iteration 0), and the solve hands over to IPX.
- Iterates differ from run to run, so 8-thread HiPO is nondeterministic.

**Cause:** HiPO's parallel tree factorisation, parallel dense updates (node) and parallel solves call BLAS from several tasks at once. An OpenBLAS built with `USE_THREAD=0` and without `USE_LOCKING=1` races in its buffer pool when called that way. The message comes from OpenBLAS's `blas_memory_free` failing to find the buffer. The bug is in the combination, not in HiGHS's or HiPO's code.

**Reproduce:** the MIP-presolved root of `mip-energy/pypsa-eur-elec-uc-50-168h` (CLI option `write_presolved_model_file`), solved with `solver=hipo, solve_relaxation=true, threads=8, log_dev_level=1, ipm_iteration_limit=4`:

| BLAS | max_res, iterations 1–4 | Steps | Repeats |
|---|---|---|---|
| openblas-serial | 1.0, 1.0, 1.0, 1.0 | 0.01–0.04 | differ |
| openblas-pthread, `LD_LIBRARY_PATH=/usr/lib/x86_64-linux-gnu/openblas-pthread` | 8e-16, 6e-16, 5e-16, 9e-16 | 0.44, 0.48, 0.85, 0.77 | identical, and equal to 1 thread |
| openblas-serial with `hipo_parallel_forbid=32` (tree off) | 5e-10 to 3e-7 | 0.44, 0.48, 0.85 | – |

Regularisation was not tested against the race: a run with HiPO's dual regularisation at 1e-6 used a normal-equations root, where FactorHighs applies only the primal value, so it left the factor unchanged.

**Not a wrong-answer risk** as far as the code shows:

- The analytic centre always uses IPX, which calls no BLAS.
- The MIP takes only HiPO's basis and lets simplex re-solve from it.
- Standalone HiPO judges optimality on residuals computed from A and the iterate, then on kktCheck, IPX crossover (basiclu) or a Farkas check, never on the factor.

**Fixes:**
- Harness: link a thread-safe OpenBLAS (pinned 0.3.29 source build with `USE_THREAD=1`, which reports `parallel() == 1`).
- HiGHS: the guard in fork commit 824f1359c. When `openblas_get_parallel() == 0` (read through a weak symbol, Linux/GCC) and `threads > 1`, HiPO keeps tree, node and the parallel solves off.

**Effect on the 10 slow energy roots** (C2 set, full HiPO route with crossover, 8 threads, same binary): 1,194.6 s with the serial library against 834.5 s with the thread-safe one, geomean ratio 0.655, objectives identical.

## FactorHighs regularises each sign with the other's value

**Symptom:** none found in answers. FactorHighs adds HiPO's primal regularisation to the pivots it expects to be positive (the rows of the augmented system, and every pivot of the normal equations) and the dual regularisation to the pivots it expects to be negative (the columns). Its header documents the opposite, and HiPO's other factoriser follows the documentation. With HiPO's defaults (primal 1e-12, dual 1e-10), the augmented system's columns get -1e-10 and its rows +1e-12, where the documentation says -1e-12 and +1e-10.

**Code** (HiGHS fork at 8ef82b44b; upstream has had this convention since before the fork, and 11a8a9d9b "Group FH options into a struct" kept it):

- `highs/ipm/hipo/factorhighs/FactorHighs.h`, the comment above `setRegularisation`: "Pivots with negative expected sign are regularised with -reg_p, pivots with positive expected sign are regularised with +reg_d."
- `highs/ipm/hipo/factorhighs/DenseFactKernel.cpp`, `staticReg`, which applies the regularisation to every accepted pivot: `if (sign > 0) pivot += options.reg_p; else pivot -= options.reg_d;`, the reverse of the comment.
- Same file, `blockBunchKaufman`: the trial value of the first pivot, `Ajj = sign_j > 0 ? A + reg_d : A - reg_p`, follows the comment. The trial value of the second, `Arr = sign_r > 0 ? A + reg_p : A - reg_d`, follows `staticReg`. So the 1×1 versus 2×2 test uses one convention for column j and the other for column r.
- `highs/ipm/hipo/ipm/UpLookingSolver.cpp`, the diagonal: `if (signs_[row] > 0) d += regul_.dual; else d -= regul_.primal;`, as documented.
- `highs/ipm/hipo/ipm/FactorHighsSolver.cpp` passes sign -1 for the n columns of the augmented system and +1 for its m rows, and +1 for every normal-equations pivot. `Iterate::getReg` reads back the regularisation actually applied, so HiPO's residuals and backward error stay consistent with the factor whichever convention applies.

**Effect measured:** on the MIP-presolved root of `mip-energy/ethos-fine-multi-regional-7tp-12seg-8-84ts` (HiPO, augmented system, 1 thread, thread-safe OpenBLAS, `log_dev_level=1`), the Newton direction's backward error reaches 1.0 at iteration 5 under the defaults. Applying the documented convention instead (rows 1e-10, columns 1e-12, in a debug build that overrides both values) only delays it to iteration 9. Larger values on either side (1e-10 to 1e-6, and both at 1e-8) delay it to iterations 8–10. So the swap does not cause that breakdown. The breakdown is in the dual-feasibility rows of interior columns with both bounds, and HiPO hands the solve to IPX as designed.

**Fix:** none made. Choosing one convention changes every HiPO path through FactorHighs, so it is upstream's call. The smallest consistent change is to make `staticReg` and the `Arr` line follow the header, as `Ajj` and UpLookingSolver do, then retune the default values if needed.

## HiPO solves a failed corrector again with the right-hand side that failed

**Affects:** upstream HiGHS 1.16.1 and fork `master` up to `34f328930`.

**Symptom:** HiPO gives no answer on a feasible LP that it is about to solve. The LP is `check/instances/hipo-broken-predictor.mps` in the fork, 14 columns and 36 rows with the optimum 140.25. 1.16.1 prints "Direction is nan", "Switching to FactorHighs because of bad direction" and "Direction is nan" again, and ends with the model status "Solve error". The fork also tried the augmented system and ended "Unknown".

**Cause:** `Solver::solveNewtonSystem` in `highs/ipm/hipo/ipm/Solver.cpp` answers a direction that is nan by switching the linear solver and solving the same right-hand side again. The right-hand side of a corrector is built from the predictor. Here the up-looking factorisation, at iteration 9, gives a predictor that is finite, so it passes the check, but has entries up to 1e289. The corrector's right-hand side built from it is nan, and no linear solver can solve that.

**Reproduce:** `solver=hipo, presolve=off, run_crossover=off, threads=1` on OpenBLAS 0.3.29. The path depends on the BLAS and the processor. 1.16.1 was run on an Intel Xeon (an orb), the fork there and on an AMD Ryzen 7 7700.

**Fix:** fork commit `2e2ca480d`. After a switch HiPO goes back to its best iterate, computes residuals and scaling again, and starts the iteration again from the predictor. If no direction fails it does the same work as before. The unit case `test-hipo-broken-predictor` fails without it.

## A pivot that is nan makes HiPO write outside the matrix, or end with an error

**Affects:** upstream HiGHS 1.16.1. The fork has not written outside the matrix since `6d54e0be0`, but ended with an error up to `34f328930`.

**Symptom:** on `check/instances/hipo-invalid-pivot.mps` in the fork, 10 columns and 24 rows with the optimum 283.625, HiPO has an optimal point and ends without it. 1.16.1 aborts with "free(): invalid pointer". The fork ended with "Error in factorise phase" and the model status "Solve error".

**Cause:** just past the optimum HiPO stagnates on the up-looking factorisation, goes back to its best iterate and switches to FactorHighs, whose first factorisation meets a block with only nan on its diagonal. In 1.16.1 `blockBunchKaufman` finds no largest diagonal entry and calls `swapCols` with column -1, seen in a debugger, which writes outside the matrix. The fork rejects the pivot instead. But `Factorise::run` returned 1 for every failure, so HiPO took the rejected pivot for a failed factorisation, and with no solver left to switch to it ended with an error.

**Reproduce:** `solver=hipo, hipo_system=augmented, presolve=off, run_crossover=off, threads=1` on OpenBLAS 0.3.29.

**Fix:** fork commits `6d54e0be0` and `6a2db1b17`. FactorHighs returns the reason of a failure, as its header says. HiPO treats a pivot that is nan as it treats a direction that is nan: it switches, or stops at its best iterate and judges that by the usual checks. A stop at the time limit, a wrong call and a missing child stay errors. The unit cases `test-hipo-invalid-pivot` and `test-hipo-factorise-error` fail without it.

## HiPO doesn't stop at an optimum where rounding keeps the gap above its tolerance

**Affects:** upstream HiGHS 1.16.1 and the fork up to `6a2db1b17`. On the LP below 1.16.1 fails on reference BLAS, at 32 and 64 bits. On OpenBLAS 1.16.1 and the fork before the two repairs above meet the tolerances by chance after 43 iterations.

**Symptom:** on `check/instances/hipo-scaling-overflow.mps` in the fork, 2 columns and 35 rows with the optimum 173.875, HiPO runs until the time limit: the fork for 159,104 iterations in 5 seconds on OpenBLAS, 1.16.1 for 18,771 in 2 seconds on reference BLAS.

**Cause:** `Iterate::stagnation` in `highs/ipm/hipo/ipm/Iterate.cpp` looks for small steps, tiny directions and infeasibilities that jump back up. Here rounding keeps the gap at 1e-6, every step is full, and mu falls 100 times in each iteration. Near 1e-300 the scaling z / x of a bound overflows and the Newton system loses that bound. The dual infeasibility then jumps, on most LPs by more than the limit of 1e12, and that stops HiPO. Here it jumps by 4e11, comes back and jumps again, without end. On 1.16.1 it goes to 148, falls to 1.5e-6 in two iterations and jumps back.

**Reproduce:** `solver=hipo, presolve=off, threads=1` on 1.16.1 with reference BLAS 3.12.1, or on `6a2db1b17` with OpenBLAS 0.3.29.

**Fix:** fork commit `05b240bba`. An overflowed scaling counts as stagnation: HiPO switches the linear solver, or stops at its best iterate and judges that by the usual checks. The unit case `test-hipo-scaling-overflow` fails without it.

## "Unbounded" or "infeasible or unbounded" depends on rounding, far along a ray

**Affects:** upstream HiGHS 1.16.1 and the fork up to `34f328930`.

**Symptom:** without crossover, HiPO ends an unbounded LP with "Unbounded" or with "Primal infeasible or unbounded", as the order of its rows and columns decides. Neither is wrong, but the second says less. 15 LPs, proven unbounded in exact arithmetic, were each written in 40 random orders: 1.16.1 says "Unbounded" for 76 of the 600, `d6e716fa3` for 79.

**Cause:** HiPO stops at a point that has run off along the ray, of size 1e7 and more. `lpKktCheck` in `highs/lp_data/HighsSolution.cpp` says "Unbounded" if that point breaks no bound and its row values differ from A x by at most 1e-7. `ipxSolutionToHighsSolution` takes the row values from HiPO's slacks, and at that size rounding alone sets them further apart.

**Reproduce:** `check/instances/hipo-far-ray.mps` in the fork, 8 columns and 20 rows, with `solver=hipo, hipo_system=augmented, presolve=off, run_crossover=off, threads=1`.

**Fix:** fork commit `442ef5fb7`. When HiPO finds an LP dual infeasible it reports the activities of the point itself, so that only the bounds it breaks count. That gives "Unbounded" for 470 of the 600. In the others the point breaks a bound by more than 1e-7, or by a lot. The unit case `test-hipo-far-ray` fails without it.

## IPX doesn't stop when rounding keeps a residual where it is

**Affects:** upstream HiGHS 1.16.1 and the fork up to `2d12c4104`.

**Symptom:** HiPO hands its point to IPX for crossover, and IPX runs until the time limit. On `bank/lp/upstream/incomplete-no-answer-167d2f6a`, 2 columns and 25 rows, the fork at `0161a0e89` makes 152,445 iterations in 5 seconds on reference BLAS. 1.16.1 gives no answer there either.

**Cause:** `IPM::MakeStep` in `highs/ipm/ipx/ipm.cc` counts bad iterations, and `IPM::Driver` stops at five in a row. A step of medium length sets the count back to zero, also if it changed nothing. The point here has duals of 4e9, so rounding keeps the dual residual at 0.0078 whatever step IPX takes. Every few iterations the dual step has a medium length, and the count starts again.

**Reproduce:** the unit case `test-ipx-no-progress` in the fork gives IPX that point. Built against 1.16.1 it ends at its limit of 1,000 iterations. A solve reaches the point only on reference BLAS, and in the fork only before `2e2ca480d`.

**Fix:** fork commit `22defecd7`. IPX also ends with "no progress" after 50 iterations in a row in which neither residual, nor the complementarity gap, nor the objective gap fell to 0.9 of its best value. In 4,135,564 generated runs none went that long, so the answers there are the same.
