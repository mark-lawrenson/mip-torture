# mip-torture

Can AI agents make [HiGHS](https://github.com/ERGO-Code/HiGHS) solve mixed-integer
programs faster without introducing wrong answers? Agents edit
[a fork of HiGHS](https://github.com/mark-lawrenson/HiGHS) (C++ and a safe
[Rust port](https://github.com/mark-lawrenson/HiGHS/tree/rust)) without human code
review. This repository checks correctness and measures speed.

- `run` audits every solution in exact rational arithmetic and checks solver
  claims against independent proofs.
- `speedup` times candidate and baseline builds back to back on identical models,
  including fresh random variations of real MIPLIB files.

An optimisation lands only after passing both checks (or keeping the exact search
path while cutting verified instruction counts). A bug fix must eliminate the
failure without slowing the solver down.

## Results so far

### Experimental 8-thread stack (about 3 times as fast on unseen MIPLIB models)

An experimental 8-thread build (`8295a31e6`) cuts
deterministic solve time to **0.3364×** of upstream **HiGHS 1.16.1** (**about 3
times as fast**, 95% CI `0.2512–0.4477`), beating our goal of half of upstream's
time:

- Tested on **40 public MIPLIB models** kept out of development (`speedup wide`,
  4 rounds, 8 deterministic threads, 300 s limit, dedicated Ryzen 7 7700, same
  PGO/LTO build profile on both builds).
- **57 wins, 4 losses** across 66 pairs that reached the 20 s time floor across
  29 models, with **0 crashes** and **no timed answer failing the checks** (on
  these files the harness checks answers mainly against upstream's, not against
  an exact proof).
- Faster on the smaller suites too: `0.974×` on generated models (`bench-t8`),
  `0.649×` on small MIPLIB models (`corpus-bench-t8`), and `0.178×` on the 19
  development long models (`long-bench-t8`, 7 pairs).
- Caveats: the figure belongs to that build only. Later tests found wrong answers
  from its new LP kernel on generated models. `master` has had the rest of the stack
  since 24 December 2026 (`34f328930`) with the kernel off by default, and that
  build has not been timed against upstream yet. The 40 held-out models are not a
  public benchmark.

**In progress:** a single run of this exact build against HiGHS 1.16.1 on 30
MIPLIB 2017 benchmark models (8 threads, 3,600 s limit;
[experiments/mini-mittelmann/RULE.md](experiments/mini-mittelmann/RULE.md)) to
check whether the speedup carries over to standard benchmarks, alongside work
toward larger structural speedups.

### Landed on HiGHS `master`

`master` is separate from the experimental stack above. Earlier verified
head-to-head `speedup` runs against **HiGHS 1.16.1** measured **23–24% lower
solve time** on long MIPLIB models in deterministic mode (`e6a8d86` at 1 thread,
`cecf8de` at 8 threads), and **37.6% lower solve time** with opt-in
opportunistic 8-thread search (`77c3c66`). Each ratio is fork time divided by
HiGHS 1.16.1 time on identical models, with its 95% interval (below `1` is
faster):

| Mode | Fork commit | Generated | Small MIPLIB | Long MIPLIB |
| --- | --- | --- | --- | --- |
| 1 thread, deterministic | [`e6a8d86`](https://github.com/mark-lawrenson/HiGHS/commit/e6a8d86c36fe41ef4c6213b9f05e3868579151fb) (12 Dec 2026) | 0.9967 (0.9962–0.9972) | **0.9311** (0.9080–0.9563) | **0.7741** (0.7217–0.8271) |
| 8 threads, deterministic | [`cecf8de`](https://github.com/mark-lawrenson/HiGHS/commit/cecf8de0f59826efcb78ad04bf18027cd3310948) (20 Dec 2026) | 1.0015 (0.9987–1.0040) | **0.9262** (0.8950–0.9645) | **0.7616** (0.6641–0.8383) |
| 8 threads, `mip_opportunistic_search` on | [`77c3c66`](https://github.com/mark-lawrenson/HiGHS/commit/77c3c668ee950023f7b4effb04fd7877c5c84acc) (19 Dec 2026) | not run | not run | **0.624** (0.524–0.727) |

- Deterministic 8-thread `cecf8de` won 16 of 20 qualifying long pairs (20 s or
  longer) and lost 0.
- `mip_opportunistic_search` (off by default) ends a parallel round once
  `max(4, n/2)` workers finish, so node counts vary between runs. Against 1.16.1
  it won all 15 decided long pairs and solved 18 of 18 models within 300 s
  (upstream solved 14); against the prior fork build (`d1febfb`) it passed all
  three batteries twice (`0.891` and `0.8361` on long models).
- Since `cecf8de`, `master` (now at [`cab5057b5`](https://github.com/mark-lawrenson/HiGHS/commit/cab5057b5f77c2bbfddd82ae53288318163a5cc4))
  has landed a set of repairs and small savings ([`50d4ff859`](https://github.com/mark-lawrenson/HiGHS/commit/50d4ff85903bffda6489dcd9dfaa0e3cd9795142)),
  a `HighsTreeSearch` refactor, root LP hand-off to HiPO/IPX, and extensive
  presolve, simplex, clique-table, and restart correctness fixes through
  [`b483842cd`](https://github.com/mark-lawrenson/HiGHS/commit/b483842cd9602fda1ce99aba60f9fca38168ad32)
  and [`d6e716fa3`](https://github.com/mark-lawrenson/HiGHS/commit/d6e716fa32ee7653358c5ec88b7416080081ddec),
  the stack above with its kernel off, HiPO repairs, 20 commits that repair
  wrong answers, crashes and searches without end, and a presolve step that
  merges interchangeable columns. All **49** recorded
  failing MIP cases of upstream HiGHS 1.16.1 in `batteries/skips.toml` are now
  fixed on `master`.
- Nineteen regressions from accepted fork changes have been recorded in total (twelve
  in HiPO, one in IPX, one MIP clique-table crash fixed in [`cdb210c`](https://github.com/mark-lawrenson/HiGHS/commit/cdb210c74c7ffca692918d8b277544e4224df220),
  one primal-simplex issue fixed in [`fb6cefc`](https://github.com/mark-lawrenson/HiGHS/commit/fb6cefc41c6dba1e19ec77e13d1454831352fc5a),
  one in the MIP solver's bound propagation, and three in MIP solves with presolve);
  all but five are fixed: HiPO gives no answer on `cd3c9b88`, an infeasible LP of one
  column, for which upstream gives an infeasible point,
  and the MIP solver gets four small generated models wrong, `acfc3620` without
  presolve and `7aec6af3`, `743cfdd7` and `fa93b301` with it.
  `master` still has other known
  open faults, among them false "infeasible" answers on some generated models with
  terms of 1e9 or more, and the failures in `bank/open/`.
- Ideas that failed to hold: a faster clique lookup matched unmodified MIPLIB
  files yet ran 1.4–1.7× slower on rewritten neighbours; branching, heuristic
  budget, and deterministic work-clock tweaks failed to beat random-seed noise.

See [HARNESS.md](HARNESS.md#historical-benchmark-log) for the commit-by-commit
timing history, [experiments/DIRECTIONS.md](experiments/DIRECTIONS.md) for the
research catalog, and [experiments/README.md](experiments/README.md) for the
live experiment ledger and regression log.

### HiPO, the interior-point LP solver

At [`9dd2cb4`](https://github.com/mark-lawrenson/HiGHS/commit/9dd2cb4ad2677b3eeb4ae16f12f41727d5046255),
changes inside `highs/ipm/hipo` (staged symbolic ordering, fused factorisation
kernels, and permuted pattern reuse) cut solve time by **13% to 23%** over the
prior fork build (`0592079`) across every LP battery:

| Battery | Ratio (95% interval) | Scope |
| --- | --- | --- |
| `hipo-corpus` | **0.7955** (0.747–0.851) | Repriced Netlib LPs |
| `hipo-bench` | **0.8743** (0.8724–0.8764) | 7,087 generated LPs |
| `hipo-energy` | **0.8529** (0.8082–0.9059) | 24 energy LPs (17 faster, 2 slower) |
| `hipo-holdout` (run once) | **0.7734** (0.7343–0.8168) | 9 held-out Netlib LPs |

Upstream HiGHS 1.16.1's HiPO produces wrong answers, crashes, and stalls on small
generated LPs (`bank/lp/upstream/`). The fork fixes **39 upstream HiPO skips**
(all wrong-answer, crash, error, and several stall cases) and **1 simplex
postsolve error** ([`184c44c`](https://github.com/mark-lawrenson/HiGHS/commit/184c44c91b59ca86a8054cdd73d7ee2ba8880be6))
in `batteries/skips.toml`, plus two stall cases in Batch 18
([`cc9d0efb8`](https://github.com/mark-lawrenson/HiGHS/commit/cc9d0efb85c87e27c0a5db005bcdaf3b7f62ebfb))
and 11 of the 12 HiPO fork regressions logged in
[experiments/README.md](experiments/README.md#regressions-from-accepted-changes).
One upstream HiPO and three upstream simplex `incomplete.no-answer` skips, three
upstream IPX skips and a false "infeasible" that every LP solver of upstream gives
remain open.

### The Rust port on the full MIPLIB 2017 benchmark

The safe Rust port (`rust` branch, currently parked at C++ `0fe00a0` parity while
C++ work continues) forbids `unsafe` code on every target and matches C++ byte for
byte on reference BLAS across all 41 Netlib LPs and the LP bank. On 18 December
2026 we ran it once on all **240 MIPLIB 2017 benchmark models** (600 s, 1 thread,
1 solve per physical core) to check stability; we never tune on this set.

| Build | Solved | Time limit | Solver error | Overran limit | Panic or signal | Wrong answer | Shifted geomean |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust [`d757a1a`](https://github.com/mark-lawrenson/HiGHS/commit/d757a1a683ee834fb16c1cc3c1075e64dc125312) | 107 | 124 | 7 | 1 | 0 | 0 | 228.1 s |
| C++ [`18689e8`](https://github.com/mark-lawrenson/HiGHS/commit/18689e8e66a48424033fd4a13e49f73aa093a702) | 111 | 127 | 0 | 2 | 0 | 0 | 214.4 s |

Every returned solution passed a feasibility check within tolerances, made in
floating-point arithmetic by a separate script and not by the exact kernel, and no
answer contradicted the published optima (same objective on all 106 mutually solved models, same node count on 102).
Rust's 7 deterministic "Solve error" exits were fixed in
[`bf43d63`](https://github.com/mark-lawrenson/HiGHS/commit/bf43d638a4946ac46ada6f90629b81d313aa4c7d),
and upstream's root time-limit overruns were fixed on both branches. On identical
8-thread paths (`0299053` vs C++ `cecf8de`), Rust took ~15% longer on long models
(`1.1549`) and ran 10% faster on small generated models (`0.8975`).

## How it works

Solvers run inside a bubblewrap sandbox with no network and no view of seeds,
proofs, or the regression bank.

- A small, I/O-free, `#![forbid(unsafe_code)]` kernel (`crates/kernel`) audits
  every point in exact rational arithmetic (`1e-6` row/bound tolerance, `1e-5`
  integrality) and verifies certificates (feasible points, dual multipliers, rays,
  separable bounds). Open cases fall back to an exact solver and exact SCIP 10.1.0.
- Each model runs several times with randomised names, row/column order, scaling,
  threads, and presolve settings; failures shrink to small models in `bank/` and
  replay first on every later run.
- `speedup` pairs candidate and baseline back to back on identical text,
  alternating order on dedicated CPU cores with fresh processes per round.
- Instances come from a seed hashed from the candidate binary; MIPLIB files are
  always repriced and perturbed, and MIPLIB 2017 benchmark and Mittelmann files
  are excluded from all tuning and verdict corpora.
- A speed change counts only above 1% and outside twice the 95% interval (`1.5×`
  in fixed-round mode, read once), adding up to four rounds on close calls so
  seed-noise luck fails about 99.6% of the time at eight threads. Any wrong answer
  fails the run.

## Quick start

Requires Linux with unprivileged user namespaces, Rust, `jq`, and Python 3.11+
(for `./shards` and `./ci`). `toolchain/build.sh` installs CMake, Ninja, C++
tools, GMP, MPFR, Boost, zlib, and bubblewrap via `apt`.

```sh
toolchain/build.sh                       # pinned HiGHS 1.16.1, exact SCIP 10.1.0, worker shim
cargo build --release -p mip-torture
./ci                                     # harness self-check (~6 min)

toolchain/build.sh corpus                # 50 small non-benchmark MIPLIB models
toolchain/build.sh corpus-long           # 19 MIPLIB models (20 s to 5 min)
toolchain/build.sh corpus-long-wide      # 40 more, acceptance verdicts only
toolchain/build.sh corpus-screen         # 26 quick MIPLIB models, for `mip-torture screen`
target/release/mip-torture certify corpus

eval "$(CANDIDATE_SRC=~/src/HiGHS toolchain/build.sh candidate)"
eval "$(BASELINE_SRC=~/src/HiGHS-main toolchain/build.sh baseline)"  # optional

target/release/mip-torture run light     # 2 min correctness gate
target/release/mip-torture run wide      # 2 min larger generated models
target/release/mip-torture run corpus    # 4 min real MIPLIB models
target/release/mip-torture run gate      # 30 min full reference gate

target/release/mip-torture speedup       # 1-thread verdict (long faster, fast not slower)
target/release/mip-torture speedup t8    # 8-thread verdict for development
target/release/mip-torture speedup wide --rounds 11  # full stack check: 40 held-out models
```

Without `MT_CANDIDATE`, the harness tests upstream HiGHS 1.16.1 itself.

## Why believe the harness

- `./ci` runs **37 faulty-solver and harness trials** (`batteries/selftest.toml`)
  covering wrong bounds, false infeasibility, crashes, hangs, name-memorising
  cheats, tolerance-loosening cheats, and missing baselines; each must trigger
  the exact expected finding.
- `run history` replays proven wrong answers from HiGHS 1.7.0–1.16.0 in `bank/`,
  `cargo mutants -p mt-kernel` tests the kernel against mutations, `bench-fitted`
  rejects memorised-model cheats, and `speedup-noise` accepted a no-faster solver
  once in 1,000 runs (vs 40 under a plain 95% interval).
- The harness caught real bugs nobody planted: two presolve bugs in HiGHS 1.16.0
  (fixed in 1.16.1), **49 recorded failing MIP cases** in HiGHS 1.16.1 (all fixed
  on `master`), a CLI export bug, and dozens of LP and HiPO bugs.

### Known bugs of upstream HiGHS 1.16.1

Proven 1.16.1 failures are listed as narrow skips in `batteries/skips.toml`
(`bank/upstream/`): a skip applies only when upstream gives the same wrong
finding on the exact same model and options. Once fixed, only upstream stays
excused and every fork build must pass it.

All **49** recorded failing MIP cases of upstream 1.16.1 in `batteries/skips.toml`
(covering wrong optima, false infeasibility, inconsistent dual bounds, solve
errors, and an endless cover loop) are fixed on `master`, leaving **0 open**
there. `bank/open/` holds 8 more wrong answers and an LP without an answer, whose causes
are not repaired yet.
Early representative cases:

| Case | Cols | HiGHS 1.16.1 says | Proven fact | Status in fork |
| --- | ---: | --- | --- | --- |
| `wrong-false-optimal-d4b59521` | 8 | optimal at -6.075 | point of -6.5 | Fixed [`4fc76cc`](https://github.com/mark-lawrenson/HiGHS/commit/4fc76ccdc759684757fd58182f26c50a72034c1a) |
| `wrong-false-optimal-4ad66e2f` (+ `3b630edd`) | 6 | optimal at -50.000003 | unbounded | Fixed [`3bdad90`](https://github.com/mark-lawrenson/HiGHS/commit/3bdad90f964be5a1b216e7467a61e167b19ab4f5) |
| `wrong-dual-bound-d4418cf3` (+ `wrong-self-inconsistent-12534ffb`), same bug | 6 | unbounded, with a finite dual bound | unbounded | Fixed `3bdad90` (one thread) and [`184c44c`](https://github.com/mark-lawrenson/HiGHS/commit/184c44c91b59ca86a8054cdd73d7ee2ba8880be6) (more) |
| `wrong-false-optimal-60f629d2` | 237 | optimal at -2.333 (max) | point of -2 | Fixed [`ba29f93`](https://github.com/mark-lawrenson/HiGHS/commit/ba29f931642c2871973b496d526521c13db6f6ec) |
| `wrong-false-infeasible-d95abb9c` | 205 | infeasible | point of -725.25 | Fixed [`d6a9d7d`](https://github.com/mark-lawrenson/HiGHS/commit/d6a9d7da670b5f7f10c58e6f791391ea3a9ac560) |
| `wrong-false-optimal-96ad1462` | 26 | optimal (bound 239.917) | point of 239.25 | Fixed [`b0bb223`](https://github.com/mark-lawrenson/HiGHS/commit/b0bb223a4770d645337d49b463d59482c1d60f4a) |
| `wrong-false-infeasible-db242d40` | 201 | infeasible | point of 352.5 | Fixed [`cf31fce`](https://github.com/mark-lawrenson/HiGHS/commit/cf31fceb1c5529d61db82c839515e409cb3aa4bd) |
| `wrong-false-infeasible-c2d4a351` | 291 | infeasible | point of 470 | Fixed [`6c6770c`](https://github.com/mark-lawrenson/HiGHS/commit/6c6770cd0e65e99fe22fb5bf3690b53f42676103) |

A separate CLI solution-export bug (`bank/cli/wrong-infeasible-point-233e5862`)
is fixed in [`50f7188`](https://github.com/mark-lawrenson/HiGHS/commit/50f718821af2e66c7e942189c664ba872f0d482e)
([repro steps](HARNESS.md#reproducing-the-cli-solution-export-bug)).

## Limits

- Passing proves correctness only on the models tested: up to 70 columns (`light`,
  `gate`), 260 (`wide`), 1,200 (`cycles`), and MIPLIB models under 20 seconds.
- On MIPLIB models, a feasible point is proven while the global optimum is not.
- Long-model timing perturbs 19 public files in development (`corpus-long`). A full
  stack check runs on 40 other public files kept out of development
  (`corpus-long-wide`), with the 19 checked first for large slowdowns: one of 30%
  is caught 29% to 80% of the time, depending on the noise. A speedup of 8% needs
  10 rounds or more to beat search-path noise.
- While an upstream skip stays open, a change that triggers that bug more often
  is not failed (watch `skipped` in run summaries).
- Exact SCIP 10.1.0 is trusted rather than proven and cannot certify unbounded
  models; the harness itself is AI-written and backed by its kernel, mutation
  suite, and 37 selftest trials.

## More

| Document | Contents |
| --- | --- |
| [HARNESS.md](HARNESS.md) | Operating guide: sanitizers, sharding, fixed-round planning, `MT_BUILD_PROFILE=best`, tracking panel, diagnostics, LP/HiPO workflows, and full benchmark history. |
| [experiments/DIRECTIONS.md](experiments/DIRECTIONS.md) | Research catalog: every idea tried or proposed, its current status, and reopen conditions. |
| [experiments/README.md](experiments/README.md) | Live experiment ledger, parked queue, and regression table. |
| [experiments/benchmarks.md](experiments/benchmarks.md) | 74 additional LP, energy MIP, and holdout models. |
| [AGENTS.md](AGENTS.md) | Full rules: tolerances, finding kinds, corpus policy, and contributor conventions. |
