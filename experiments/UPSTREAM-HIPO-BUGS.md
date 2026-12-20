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

Raising HiPO's dual regularisation to 1e-6 changes nothing.

**Not a wrong-answer risk** as far as the code shows:

- The analytic centre always uses IPX, which calls no BLAS.
- The MIP takes only HiPO's basis and lets simplex re-solve from it.
- Standalone HiPO judges optimality on residuals computed from A and the iterate, then on kktCheck, IPX crossover (basiclu) or a Farkas check, never on the factor.

**Fixes:**
- Harness: link a thread-safe OpenBLAS (pinned 0.3.29 source build with `USE_THREAD=1`, which reports `parallel() == 1`).
- HiGHS: the guard in fork commit 824f1359c. When `openblas_get_parallel() == 0` (read through a weak symbol, Linux/GCC) and `threads > 1`, HiPO keeps tree, node and the parallel solves off.

**Effect on the 10 slow energy roots** (C2 set, full HiPO route with crossover, 8 threads, same binary): 1,194.6 s with the serial library against 834.5 s with the thread-safe one, geomean ratio 0.655, objectives identical.
