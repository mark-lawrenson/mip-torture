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
