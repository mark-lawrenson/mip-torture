# mip-torture

Can AI agents make [HiGHS](https://github.com/ERGO-Code/HiGHS) solve mixed-integer
programs faster without introducing wrong answers? We let agents change
[a fork of HiGHS](https://github.com/mark-lawrenson/HiGHS) without human code
review. This repository measures the results.

HiGHS finds the best solution that satisfies a set of constraints. For example,
which warehouses should a company open to meet demand at the lowest cost? The
decision to open each warehouse is a yes or no, while shipments can vary in size.

- `run` checks proposed solutions and compares claims about the optimum with
  independent proofs where available. A pass covers only the problems tested.
- `speedup` times both builds on the same problems, including random variations
  of real models. We compare each change with the build it would replace.

We keep an optimisation only if it passes both checks. A bug fix must correct
the error and show no slowdown.

## Results so far

The fork at `e6a8d86` took **22.6% less time than HiGHS 1.16.1** on long MIPLIB
models and **6.9% less** on small ones. It was quicker on all 11 qualifying long
pairs and 34 of 42 small pairs. The 20,108 generated pairs showed no difference
by our 1% rule.

We measured this directly with `speedup --seed 14480351874079429821`. Of the 29
long models, 16 took both builds under 30 seconds and two timed out on both.
The fork solved a variant of `neos-1456979` that upstream timed out on.

Each ratio is the fork's time divided by the baseline's time on the same models,
with its 95% interval. Below 1 is faster. The baseline changes as the fork improves.

| Date | Fork commit | Baseline | Generated models | Small MIPLIB | Long MIPLIB (30 s to minutes) |
| --- | --- | --- | --- | --- | --- |
| 10 Dec 2026 | [`d8141fa`](https://github.com/mark-lawrenson/HiGHS/commit/d8141faf06f8abe2f71f012d12a20418c9a1fa2f) | HiGHS 1.16.1 | 0.996 (0.995 to 0.997) | 0.983 (0.961 to 1.005) | **0.861** (0.786 to 0.920) |
| 12 Dec 2026 | [`42c3b75`](https://github.com/mark-lawrenson/HiGHS/commit/42c3b75673383e6782814fbe1515fda459be8081) | `d8141fa` | 1.0010 (1.0002 to 1.0017) | 0.9822 (0.9697 to 0.9951) | **0.9236** (0.8949 to 0.9495) |
| 12 Dec 2026 | `42c3b75` repeat | `d8141fa` | 1.0008 (1.0001 to 1.0014) | 0.9858 (0.9702 to 1.0040) | **0.9086** (0.8834 to 0.9342) |
| 12 Dec 2026 | [`50f7188`](https://github.com/mark-lawrenson/HiGHS/commit/50f718821af2e66c7e942189c664ba872f0d482e) (export fix) | `42c3b75` | 1.0002 (0.9997 to 1.0007) | 1.0063 (0.9963 to 1.0210) | 0.9982 (0.9903 to 1.0059) |
| 12 Dec 2026 | [`335ca35`](https://github.com/mark-lawrenson/HiGHS/commit/335ca358e6760604b52dc470759cecba420c4c4b) | `50f7188` | 0.9986 (0.9980 to 0.9991) | 0.9827 (0.9736 to 0.9920) | **0.9418** (0.9187 to 0.9631) |
| 12 Dec 2026 | `335ca35` repeat | `50f7188` | 1.0004 (0.9998 to 1.0011) | 0.9887 (0.9725 to 1.0079) | **0.9427** (0.9183 to 0.9642) |
| 12 Dec 2026 | `335ca35` vs upstream | HiGHS 1.16.1 | 0.9957 (0.9950 to 0.9964) | **0.9439** (0.9265 to 0.9622) | **0.7787** (0.7258 to 0.8278) |
| 12 Dec 2026 | [`e6a8d86`](https://github.com/mark-lawrenson/HiGHS/commit/e6a8d86c36fe41ef4c6213b9f05e3868579151fb) | `335ca35` | 1.0000 (0.9994 to 1.0006) | 0.9913 (0.9801 to 1.0026) | **0.9596** (0.9463 to 0.9723) |
| 12 Dec 2026 | `e6a8d86` repeat | `335ca35` | 1.0018 (1.0012 to 1.0024) | 0.9898 (0.9783 to 1.0029) | **0.9699** (0.9626 to 0.9778) |
| 12 Dec 2026 | `e6a8d86` vs upstream | HiGHS 1.16.1 | 0.9967 (0.9962 to 0.9972) | **0.9311** (0.9080 to 0.9563) | **0.7741** (0.7217 to 0.8271) |
| 18 Dec 2026 | [`77c3c66`](https://github.com/mark-lawrenson/HiGHS/commit/77c3c668ee950023f7b4effb04fd7877c5c84acc), 8 threads, `mip_opportunistic_search` on | `d1febfb`, 8 threads | 0.995 (0.991 to 0.999) | 0.973 | **0.891** (0.847 to 0.937) |
| 18 Dec 2026 | `77c3c66` repeat, 8 threads, option on | `d1febfb`, 8 threads | 0.9941 | 0.9775 | **0.8361** (0.7742 to 0.8960) |
| 19 Dec 2026 | `77c3c66` vs upstream, 8 threads, option on | HiGHS 1.16.1, 8 threads | not run | not run | **0.624** (0.524 to 0.727) |
| 20 Dec 2026 | [`cecf8de`](https://github.com/mark-lawrenson/HiGHS/commit/cecf8de0f59826efcb78ad04bf18027cd3310948) vs upstream, 8 threads, deterministic (option off) | HiGHS 1.16.1, 8 threads | 1.0015 (0.9987 to 1.0040) | 0.9262 (0.8950 to 0.9645) | **0.7616** (0.6641 to 0.8383) |

The 8-thread rows time `speedup t8` (`bench-t8`, `corpus-bench-t8`, `long-bench-t8`),
where a long pair counts when either build took 20 seconds or more. `77c3c66` adds
`mip_opportunistic_search`, off by default: a round of the parallel tree search ends once
max(4, n/2) of its n workers finish, so node counts vary between runs. With it off, every
path is identical to `d1febfb`. Against 1.16.1 (seed `7573859908930740964`) the fork won
all 15 decided long pairs and solved 18 of 18 within 300 seconds, where upstream solved 14.

`e6a8d86` changed primal infeasibility checks, cut scaling and dual workspace reuse.
Those three changes alone failed to repeat their speedup. With paired dense row
pricing added, the build passed 188,371 correctness cases without skips. Seed
`14480351874079429821` needed two rounds: 27 of 29 long pairs ran faster across
20 distinct files. Seed `38471` passed in one round with 13 of 14 faster.

`335ca35` combined eight changes to row aggregation, bound calculations, conflict
scans and simplex routines. It passed all four correctness checks across 188,168
cases with no skips. It beat the previous build on 13 of 14 long pairs with seed
`5294956184316531844` and all 15 with seed `92741`. Both runs passed in one round.
The direct comparison with upstream used seed `641953` and a different set of
models from the `e6a8d86` run. Use the head-to-head rows to compare the two builds.

`42c3b75` sped up simplex iterations, factorization, cut generation and conflict
handling. It won all 26 long pairs. Both this build and `335ca35` used
[harness 8623eac](https://github.com/mark-lawrenson/mip-torture/commit/8623eacb139c8b3c1aaf2dd762b42ddadd80a45d).
Seed `15582175495213194488` yielded 14 qualifying long pairs and `81373` yielded 12.
Generated models took about 0.1% longer, below the benchmark's 1% threshold.

`d8141fa` sped up mod-k cut separation, a vector routine, the cMIR heuristic and
four simplex routines. All 19 long models ran faster. On two other machines,
seed 202 passed in one round at 0.908 (0.875 to 0.935) and seed 303 passed in four
at 0.870 (0.790 to 0.927). Seed 101 measured 0.873 (0.795 to 0.934), with 18 of
19 faster, but missed the threshold after four rounds. Without the seven changes,
the ratios were 0.998 and 0.997.

The fork fixes four solver bugs in HiGHS 1.16.1 and a separate [solution export
bug](#the-command-line-solver-can-lose-a-small-value). The benchmarks measure solve
time through the C API, so they don't measure the cost of writing the file.

What did not hold is as much a result as what did:

- A faster clique lookup searched identically on the MIPLIB files as they are, and
  was 1.4 to 1.7 times slower on rewritten neighbours of one of them. It was dropped.
- Changes to branching, to how much time heuristics get, and to the clique table
  gained nothing beyond what a change of the solver's random seed does.

### HiPO, the interior-point LP solver

The fork's HiPO stack at
[`9dd2cb4`](https://github.com/mark-lawrenson/HiGHS/commit/9dd2cb4ad2677b3eeb4ae16f12f41727d5046255)
took **13% to 23% less time** than the fork before it (`0592079`) on every LP battery,
the holdout included. It changes only `highs/ipm/hipo`: staged symbolic ordering,
fused and refined factorisation kernels, and reuse of permuted patterns.

| Date | Battery | Ratio (95% interval) | Pairs |
| --- | --- | --- | --- |
| 16 Dec 2026 | `hipo-corpus` | **0.7955** (0.747 to 0.851) | corpus LPs |
| 17 Dec 2026 | `hipo-bench` | **0.8743** (0.8724 to 0.8764) | 7,087 generated |
| 17 Dec 2026 | `hipo-energy` | **0.8529** (0.8082 to 0.9059) | 24, won 17, lost 2 |
| 17 Dec 2026 | `hipo-holdout`, run once | **0.7734** (0.7343 to 0.8168) | 9 |

Upstream HiPO in 1.16.1 gives wrong answers and errors on small generated LPs. Each
is stored under `bank/lp/upstream/` with a skip. The fork has fixed them, and the few
LPs it left without an answer, in order. Each change was gated so that no other bank
entry changes and HiPO is not slower:
[`ada5b4b`](https://github.com/mark-lawrenson/HiGHS/commit/ada5b4b7f9501f743ef878e35d5e320dbadcfd01),
[`5ecca27`](https://github.com/mark-lawrenson/HiGHS/commit/5ecca27cf9a5ca89555b1d8c2cedb1da440bdc48),
[`5d73df0`](https://github.com/mark-lawrenson/HiGHS/commit/5d73df037379776616a3d964b8d82a834bc0870d),
[`385f386`](https://github.com/mark-lawrenson/HiGHS/commit/385f386faccbd48892143bab8eeeb9b39ee7194a),
[`9505351`](https://github.com/mark-lawrenson/HiGHS/commit/95053518ecd52ee119a82debf781d613943d2928),
[`95b83d8`](https://github.com/mark-lawrenson/HiGHS/commit/95b83d81ce75d2aa80d2d56ab29b45a0e1927469),
[`1c93b7c`](https://github.com/mark-lawrenson/HiGHS/commit/1c93b7c9a5a2885e26b7e4db439d3968b6b8f5a7),
[`2090a8e`](https://github.com/mark-lawrenson/HiGHS/commit/2090a8e5a25969b182d057656de840049c9b7a47)
and [`18689e8`](https://github.com/mark-lawrenson/HiGHS/commit/18689e8e66a48424033fd4a13e49f73aa093a702).
On `7a697918` upstream says "infeasible" for an LP whose optimum, -25/2, is proven
exactly. The only open HiPO entry is a time limit (`ea704d42`).

The safe Rust port on the `rust` branch carries the same stack and fixes. Its
solver crate forbids `unsafe` code on every target. On reference BLAS it gives
byte-identical answers to the C++ fork on the 41 Netlib LPs and on the bank.

### The Rust port on the full MIPLIB 2017 benchmark

**The safe Rust port gave no wrong answer and never panicked or crashed on the
240 models of the MIPLIB 2017 benchmark set**, the set Mittelmann's MIP benchmark
uses. It did stop with a solver error on 7 models where C++ carries on. We ran it
once on 18 December 2026 to check that the port survives a full run, and we did
not tune anything on it. The programme still never tunes on these models.

Both builds ran every model at `--time_limit 600 --threads 1`, one solve per
physical core of an 8-core Xeon at 2.6 GHz with 32 GiB. Mittelmann's own table uses
7,200 seconds and 8 threads, so these numbers are a baseline for the port and not
comparable with his. The C++ fork ran under identical settings for context. These
times are not a speed verdict: only `speedup` gives one.

| Build | Solved | Time limit | Solver error | Other stop | Overran the limit | Panic or signal | Wrong answer | Shifted geometric mean |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Rust [`d757a1a`](https://github.com/mark-lawrenson/HiGHS/commit/d757a1a683ee834fb16c1cc3c1075e64dc125312) | 107 | 124 | 7 | 1 | 1 | 0 | 0 | 228.1 s |
| C++ [`18689e8`](https://github.com/mark-lawrenson/HiGHS/commit/18689e8e66a48424033fd4a13e49f73aa093a702) | 111 | 127 | 0 | 0 | 2 | 0 | 0 | 214.4 s |

The mean counts every unsolved model at 600 seconds, with a shift of 10 seconds.
Each point a solver returned was checked against the model with this harness's
tolerances, and each objective, bound and status against the published MIPLIB
optima. Every answer passed. On the 106 models both builds solved, they reached
the same objective, and the same node count on 102 of them.

What the run found:

- **Seven solver errors in the port.** The Rust build ends with "Solve error" and
  exit code 255 at the root or in the tree, where C++ carries on. Each repeats at
  the same node. C++ solved one of these models and returned a feasible point on
  the other six; the port returned none. The cause was a node LP that ended in an
  error: C++ keeps that node open and the port ended the solve. Fixed in
  [`bf43d63`](https://github.com/mark-lawrenson/HiGHS/commit/bf43d638a4946ac46ada6f90629b81d313aa4c7d),
  where all seven run on to the time limit with the same tree as C++.
- **One stop at an iteration limit nobody set.** On one model the port reports
  "Iteration limit reached" at the root after 460 seconds; C++ goes on to the time
  limit with the same bound.
- **A time-limit overrun from upstream.** On one model both builds, and upstream
  HiGHS 1.16.1, stay in the root rounding heuristic's propagation past the time
  limit and had to be stopped. C++ also overran by about 1,000 seconds on a second
  model, in the root analytic-centre LP, which upstream also starts with an
  iteration limit and no time limit. The port finished that model on time.

The port's errors went to its maintainer and the overrun to the C++ lane. Fixes
are checked on other models, so nothing here steers the solver toward this set.

## Quick start

You need Linux with unprivileged user namespaces, Rust and `jq`. `./shards` and
its test in `./ci` also need Python 3.11 or later. The build script
installs the rest with apt: CMake, Ninja, a C++ compiler, GMP, MPFR, Boost, zlib and
bubblewrap.

On Debian 13 amd64, `.agents/setup` first tries the [prebuilt solver cache](https://github.com/mark-lawrenson/mip-torture/releases/tag/orb-solvers-v1).
It checks the archive's SHA-256 before unpacking and stops on a mismatch. If the
download fails or a solver pin changes, it builds the missing solver from source.
The shim and harness always build locally. To build the libraries from source too,
run `toolchain/build.sh` with an empty `MT_TOOLCHAIN` directory.

```sh
toolchain/build.sh                       # upstream HiGHS 1.16.1, exact SCIP 10.1.0, the worker
cargo build --release -p mip-torture
./ci                                     # the harness checks itself: six minutes

toolchain/build.sh corpus                # 50 small MIPLIB models
toolchain/build.sh corpus-long           # 19 MIPLIB models that take 20 seconds to minutes
toolchain/build.sh corpus-long-wide      # 40 more, for acceptance verdicts only (long-wide-t8)
target/release/mip-torture certify corpus

eval "$(CANDIDATE_SRC=~/src/HiGHS toolchain/build.sh candidate)"   # build the solver to test
eval "$(BASELINE_SRC=~/src/HiGHS-main toolchain/build.sh baseline)" # optional: what to time it against
```

Without a candidate, the solver under test is upstream HiGHS. It is never called
faster than itself, and it passes the correctness runs. Its own known bugs are
skipped: see "Known bugs of upstream HiGHS".

## Is it still correct?

```sh
target/release/mip-torture run light     # 2 minutes, after every change
target/release/mip-torture run wide      # 2 minutes, models of a few hundred columns
target/release/mip-torture run cycles    # 2 minutes, up to 1,200 binary variables
target/release/mip-torture run gate      # 30 minutes, before a change is kept
target/release/mip-torture run corpus    # 4 minutes, real MIPLIB models
```

Exit code 0 means nothing failed, 1 means something did, and 2 means the harness
could not do its job.

To check a fork with GCC AddressSanitizer and UndefinedBehaviorSanitizer:

```sh
eval "$(CANDIDATE_SRC=~/src/HiGHS toolchain/build.sh sanitize)"
toolchain/check-sanitize.sh
target/release/mip-torture run light --sanitize
```

`check-sanitize.sh` tests the build on generated models and one replay. The
full `run` treats the instrumented build as a candidate, even if you built it
from upstream. HiGHS 1.16.1 fails five stored cases that the fork has fixed.

Only `run` and `replay` accept `--sanitize`. They require bubblewrap and use
`MT_SANITIZED` for the candidate. For an older bank entry, pass `--solver candidate`
to replay it with that worker. ASan reserves a large virtual address range, so
only this worker uses ASan's periodic resident memory check in place of the normal
address-space budget. This check is not a hard memory cap. Benchmarks ignore
`MT_SANITIZED`.

The solver runs as a separate process in a sandbox. Supply self-contained worker
executables: the sandbox mounts the files, not their parent directories. Keep
experiment data out of system directories and the library directories of
historical HiGHS releases, which workers can still read.
The harness believes nothing the solver says and checks everything:

- Every solution is checked against the model in exact rational arithmetic, at
  tolerances no option can change (1e-6 for rows and bounds, 1e-5 for integers).
- Every claim ("optimal", "infeasible", "unbounded", a bound) is checked against
  what is proven about the model. A proof is a certificate that a small kernel
  (`crates/kernel`) verifies itself, such as an exactly feasible point or a set of
  row multipliers.
- The solver gets each model several times, rewritten with other names, order,
  scaling, threads and presolve settings. Its answers must agree with each other.
- It must not crash, hang, overrun its time limit, or give up where upstream HiGHS
  finishes in a tenth of the time.

The models are generated together with their proofs, or made from real MIPLIB files
by random changes. A failure is shrunk to a small model, stored under `bank/`, and
run first on every later run.

`run cycles` tests larger models whose exact answer we know. Pick as many vertices
as possible without picking both ends of an edge. Each pentagon lets you pick two.
We add random edges between pentagons that leave one such choice intact. The kernel
checks that choice and enumerates each pentagon separately to prove the bound.
The linear relaxation can still take half of every vertex, scoring 25% more.
`light` and `gate` also draw small versions. The benchmark keeps its original mix.

After a crash or missed deadline, the next request starts a fresh worker. Each
worker gets at most 16 replacements per job, including while shrinking a failure.
If the last replacement dies, the job stops and keeps the last real failing case
for replay. Successful replies between crashes do not reset the count.
If a worker crashes while shrinking a different failure, the bank keeps both
inputs. `findings_seen` counts findings on generated cases. The summary lists
repeat attempts separately under `findings_during_shrinking`.

### Run a battery on several machines

Make one plan after setting `MT_CANDIDATE`. Give each worker the same plan,
checkout, binaries, bank and (for `corpus`) corpus. Each runs one numbered shard
from the repository root. No shared filesystem or scheduler is needed.

```sh
./shards plan light --seed 38471 --shards 2 --jobs 4 >plan.json
./shards run plan.json 0 results    # machine A
./shards run plan.json 1 results    # machine B
# Copy both results/* directories intact into one fresh results directory.
./shards collect plan.json results
```

Each shard runs the full battery with its own draws, one job by default. Set
`--seconds` on the plan to override the battery's duration per shard. Reusing
the plan and shard repeats the random streams, though the clock can stop them at
different points. A new plan, even with the same seed, starts a separate run.

Return the directory **even on failure**. Each contains `run.jsonl`, a completion
receipt and a private copy of the battery's regression bank with any new failures.
For each stored failure, use the `directory` and `solver` from the collector's
`finding` line: `target/release/mip-torture replay <directory> --solver <solver>`.
To replay a new failure on future runs, copy its directory into the original
bank before making the next plan.

Only `collect` gives the overall verdict: 0 for a clean set, 1 for findings,
2 for missing, duplicate, mismatched or damaged results. Keep exactly one attempt
per shard. Checksums catch transfer mistakes; use trusted workers and keep their
inputs unchanged during the run. This is for correctness, not `speedup`.

## Is it faster?

```sh
target/release/mip-torture speedup fast  # small models: 6 minutes
target/release/mip-torture speedup long  # models that take 30 seconds to minutes: 40 minutes or more
target/release/mip-torture speedup       # the verdict: exit 0 if the build is faster
```

The candidate and the baseline solve the same model one right after the other.
The result is the ratio of their times over many models, with a 95% interval.
The baseline is upstream HiGHS unless `$MT_BASELINE` names another build. A change
to a fork that is already faster than upstream is timed against that fork: being
faster than upstream says nothing about the change.

- `speedup fast` asks for a speedup on generated models and on small MIPLIB models,
  both.
- `speedup long` asks for a speedup on MIPLIB models that take 30 seconds to five
  minutes.
- `speedup` asks for a speedup on the long models and no slowdown on the small
  ones. This is the verdict the experiment uses.

### Planning the rounds before the run

`speedup` decides by itself when to stop: it times another round of a battery
while the answer leans one way, up to four. The fixed-round mode sets the number
of rounds before anything is timed, from the speedup you expect, and reads each
battery once, after its last round:

```sh
target/release/mip-torture speedup t8 --effect 0.15   # rounds planned for a build 15% faster
target/release/mip-torture speedup t8 --rounds 9      # or the rounds themselves
```

A difference still has to be more than 1%. Only the batteries that must show the speedup get the
planned rounds; one that must only not be slower is timed for one round. The output
says which mode gave the verdict (`mode`, `width`, `planned_rounds`, `effect`).

The fixed mode reads the interval at 1.5 times its width, where the default mode
reads it at twice its width. It reads once, so it does not need to pay for repeated
looks. It needs at least two rounds. `--effect` picks the rounds from this table,
sized for eight threads and simulated at the noise that seed-changed upstream shows
on the long models:

| Expected speedup | Rounds | Shown (8 threads / 1 thread) | Default mode shows it |
| ---: | ---: | --- | --- |
| 20% | 2 | 83% / 77% | 93% / 83% |
| 15% | 4 | 83% / 70% | 56% / 43% |
| 10% | 12 | 87% / 77% | 16% / 11% |
| 8% | 20 | 85% / 79% | 7% / 5% |

Seed-changed upstream, which is no faster, was called faster in 0.08% to 0.33% of
fixed verdicts. Two other readings were considered, with false "faster" rates over
2 to 20 rounds and the rounds for 80% at 8% / 10% / 15% at eight threads:

| Reading | False "faster" | Rounds at 8% / 10% / 15% | |
| --- | --- | --- | --- |
| Plain 95% interval | 0.8% to 2.3% | 10 / 6 / 3 | above the 1% ceiling |
| 1.25 times | 0.28% to 0.88% | 16 / 10 / 3 | too close to the ceiling |
| 1.5 times | 0.08% to 0.33% | 20 / 12 / 4 | chosen |

A speedup under 8% is refused: on the 29 long files no affordable number of rounds
showed it. The table was sized on those 29; the long set now has 19 files, without
MIPLIB benchmark files, and is redone as refills are screened.

A difference still has to be more than 1%. Only the batteries that must show the speedup get the
planned rounds; one that must only not be slower is timed for one round. The output
says which mode gave the verdict (`mode`, `width`, `planned_rounds`, `effect`).

The fixed mode reads the interval at 1.25 times its width, where the default mode
reads it at twice its width. It reads once, so it does not need to pay for repeated
looks. It needs at least two rounds. `--effect` picks the rounds from this table,
simulated at the noise that seed-changed upstream shows on the long models:

| Expected speedup | Rounds | Shown (1 thread / 8 threads) | Default mode shows it |
| ---: | ---: | --- | --- |
| 20% | 2 | 88% / 94% | 83% / 93% |
| 15% | 4 | 83% / 91% | 43% / 56% |
| 10% | 10 | 81% / 88% | 11% / 16% |
| 8% | 16 | 82% / 87% | 5% / 7% |

Seed-changed upstream, which is no faster, was called faster in 0.3% to 0.9% of
fixed verdicts. A speedup under 8% is refused: on the 29 long files of the
sizing no affordable number of rounds showed it.

### Building upstream as the best it can be

Headline runs compare like for like against the best build of upstream, not against
its portable default. `MT_BUILD_PROFILE=best` builds upstream 1.16.1, the baseline and
the candidate with the same flags: x86-64-v3, link-time optimisation, and
profile-guided optimisation trained on one recorded set of corpus files, for upstream
too.

```sh
eval "$(MT_BUILD_PROFILE=best toolchain/build.sh upstream)"                              # MT_BASELINE
eval "$(MT_BUILD_PROFILE=best CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)"
target/release/mip-torture speedup t8 --effect 0.15
```

The `bench` line names the profile of both workers, and `speedup` refuses two workers
built with different profiles. Inner-loop runs keep the default `portable` profile,
which is unchanged. A `best` build needs an x86-64-v3 processor and takes two builds
and a training run, about twice as long as a portable one.

### A fixed panel for a running tally

`--panel` also times the long battery of the verdict on the tracking panel of
`batteries/panel.toml`: one neighbour of each long file, drawn once from a seed of
its own. Every build is timed on the same texts, so changes of 1% each show as they
add up, where fresh draws would bury them in their own noise. The panel line
reports a ratio and interval without a verdict and does not change the exit code,
unless an answer on it is wrong. It says `"frozen": true` while it times the texts
the file records. A build could be fitted to a fixed panel, so a milestone is
claimed only on a fresh-draw `speedup t8` against upstream 1.16.1, never on the
panel, and the output says so. `speedup` refuses the panel's seed.

Where neither build solves a panel file within the limit, the time says nothing:
both count as the limit. For those pairs the panel also reports a tracking reading:
the candidate's primal-dual integral over the baseline's, and when the candidate's
gap first reached the baseline's final gap, or "never". It is for tracking only.
Verdicts, milestone claims and exit codes never read it. `bench --track` shows it on
any battery.

### Running a long comparison

Build both versions first. On a quiet machine, time the baseline against itself
before testing the change. With both variables set as in the quick start:

```sh
MT_CANDIDATE="$MT_BASELINE" target/release/mip-torture bench bench --jobs 2 > control.jsonl
target/release/mip-torture speedup --jobs 2 > comparison.jsonl
```

Check the control before starting the second command. Expect `no difference shown`,
`sandboxed: true` and two distinct processors in `held_on`. The harness uses
`taskset` and lock files in the temporary directory to keep concurrent benchmarks
off each other's processors. That doesn't keep a compiler or another app off them.

One long round takes about 40 to 60 minutes on four cores. Allow up to four rounds.
On an [Amp Box](https://ampcode.com/docs/boxes), use a dedicated machine and a
background service. Even `amp boxes exec --as-app` stops after at most an hour.
Keep the JSONL on persistent disk and discard interrupted runs. We haven't yet
verified bubblewrap, CPU pinning or timing noise on a Box.

### Timing at eight threads

`speedup t8` asks the same question with both builds at `threads = 8`, as on
Mittelmann's machine: `bench-t8` and `corpus-bench-t8` must not say "slower", and
`long-bench-t8` must say "faster". Each job of these benchmarks is held on eight
processors, one thread of a core each where the machine has eight cores, and no
other benchmark gets them. On a machine of 8 cores and 16 threads (an `a1.xxlarge`
orb) that is one job. The long bracket is 20 seconds instead of 30, since eight
threads take the long models in about 1/1.6 of the time one does.

```sh
target/release/mip-torture run light-t8   # the gates at eight threads, against upstream at eight
target/release/mip-torture run wide-t8
target/release/mip-torture speedup t8     # the verdict at eight threads
target/release/mip-torture speedup        # and still not slower on one thread
```

A change to the parallel search must pass both verdicts. `./ci` times upstream
against itself at eight threads where the machine has eight processors and wants
"no difference shown". The 1-thread batteries are unchanged.

### Did the solver do different work?

Before timing a patch, write down what it should change. Reusing a buffer should
leave the search alone. A branching rule aims to change it. Check that prediction
in a separate run. Collecting counters costs time, so only `bench` accepts this flag:

```sh
target/release/mip-torture bench bench --diagnostics --jobs 1 --cases 500 --seed 38471 > comparison.jsonl
jq 'select(.event == "comparison") | {rounds, ratio, verdict, diagnostics}' comparison.jsonl
```

For each measure, `compared` counts pairs in the time bracket that both solvers
solved and both reported the measure for. `changed` counts how many differed.
The `timing` lines give the values in solver order, baseline first:

- `nodes`, `lp_iterations`, `ipm_iterations` and `crossover_iterations` are the
  search nodes, simplex, interior point and crossover iterations HiGHS reports.
  Missing counters are `null`. Rebuild both workers with `toolchain/build.sh`
  after updating the shim.
- `answer` hashes the text of the status, objective, dual bound and point. Even a
  last-digit change or a different equally good point can change the hash.

For example, to find the first five completed pairs with different node counts:

```sh
jq -c 'select(.event == "timing" and .states == ["solved","solved"] and
       (.nodes | all(. != null)) and .nodes[0] != .nodes[1]) |
       {family, instance, seconds, nodes, lp_iterations, answer}' comparison.jsonl | head -5
```

This adapts [TZ-HiGHS's iteration and solution checks](https://github.com/transition-zero/TZ-HiGHS/blob/release/series/FORK.md#how-we-measured)
to a MIP search. Equal counts can hide different trees. Use a fixed seed to
investigate surprises, then run `speedup` with its default fresh seed to decide.
Neither the counters nor the hashes affect correctness, scoring or extra rounds.

### Checking LP changes independently

`run lp` exercises primal and dual simplex. `run hipo` varies the interior-point
system and crossover. Both use Hegel, the usual rewrites and a shared `bank/lp`
that stays out of MIP replay. Each generated LP has a checked optimum, proof of
infeasibility or improving ray. The flow family prices arcs from node potentials
and checks the planted flow and dual bound independently.

```sh
toolchain/lp-corpus.sh
target/release/mip-torture run lp
target/release/mip-torture speedup lp-bench lp-corpus
```

For HiPO, build **both** workers with HiPO enabled. Every HiPO build, upstream and
fork alike, links one pinned OpenBLAS (0.3.29 with pthreads) that
`toolchain/build.sh` builds from source and finds through RUNPATH. Debian's
`openblas-serial` does not lock, and HiPO's parallel tree calls BLAS from several
tasks at once, which corrupts factors at 8 threads. HiPO sets OpenBLAS to one
thread, so a job still computes on one processor. `./ci` checks that every HiPO
worker it finds links a thread-safe OpenBLAS, and that upstream's HiPO answers an
LP of many independent blocks the same twice at 8 threads. The default upstream worker does not include it, so `run hipo`
is held against `highs-hipo`, the pinned release built with HiPO. Its known bugs
are skips in `batteries/skips.toml` with entries in `bank/lp/upstream/`.

```sh
toolchain/build.sh highs-hipo
toolchain/build.sh highs-hipo-ref   # only for a candidate on reference BLAS: run hipo-ref, hipo-ref64
eval "$(BASELINE_SRC=~/src/highs-before CANDIDATE_SRC=~/src/highs-after toolchain/build.sh baseline-hipo candidate-hipo)"
target/release/mip-torture run hipo
# Only after the gate passes:
target/release/mip-torture speedup hipo-bench hipo-corpus
```

The named `speedup` commands require a win on both generated and repriced
Netlib models. The default MIP verdict is unchanged. The 15 LPs in `lp-corpus`
have no stored proofs: audits and comparisons can miss a shared wrong answer.
Reserve `speedup lp-holdout` or `speedup hipo-holdout` for a frozen finalist.
The nine other LPs are public, separated by model family, and repriced from
the build seed. Log every look. If results inform tuning, retire those families
to development and replace them before claiming another independent check.

### Sampling larger benchmarks

The [additional suites](experiments/benchmarks.md) add 103 models without
changing the acceptance sets. To try three randomly repriced energy LPs:

```sh
toolchain/expanded.sh lp-energy
target/release/mip-torture bench lp-energy --sample 3 --jobs 1 --diagnostics
```

`--sample` draws files without replacement **before loading them**. Repeat with
the printed `--seed` to reproduce both the selection and the perturbations.
A sample is for investigation only. `speedup` refuses the flag.

### How we limit overfitting

The models are public. We vary the inputs so that memorising the original files
helps less. A solver can still favour the kinds of problems in the corpus.

- The models are drawn from a seed, and the seed comes from the bytes of the build.
- A MIPLIB file is never timed as it is. Each run changes its costs and drops some
  of its rows, and on the small models it also fixes some integers.
- Every timed answer is checked like any other. A wrong answer counts as ten time
  limits.

### Solve times are noisy, so a close call is timed again

A MIP solver that takes another path through its search can be 30% faster or slower
on a model by luck. Upstream HiGHS with a different random seed shows exactly that.
With a dozen long models, luck alone looked like a speedup in about one run in
thirty. Two rules deal with it:

- A difference counts only when it is clear: the 95% interval, taken twice as wide,
  must still show it, and it must be more than 1%.
- When a result leans one way without being clear, new models are drawn and timed
  for another round, up to four rounds. All rounds are judged together.

A clear speedup takes one round, and so does a change that does nothing. We
measured the rules on a test solver that is different from the baseline and no
faster. Over 1,000 runs it was accepted once. The plain 95% interval would have
accepted it 40 times.

## Why believe the harness

Each of these can be rerun from a checkout.

- `./ci` runs 23 trials with solvers that are broken on purpose: a wrong bound, a
  false "infeasible", a hang, a build that recognises models by name. Each must be
  reported with exactly the expected kind of failure, and a correct solver must be
  accused of nothing.
- `run history` runs old HiGHS releases. The failures in `bank/` are proven wrong
  answers of releases 1.7.0 to 1.16.0. Every candidate must get them right.
- It found bugs nobody planted. While we were measuring timing noise, the benchmark
  convicted HiGHS 1.16.0 itself: its presolve calls a feasible model infeasible and
  reports a wrong optimum on another. Both are fixed in 1.16.1, which is the
  upstream this harness now compares against. The shrunk models have 15 and 19
  columns and are in `bank/`.
- Then the correctness runs convicted HiGHS 1.16.1 as well, four times. The
  smallest model has 6 columns. None of these is fixed upstream, so the fork starts
  with them: see "Known bugs of upstream HiGHS".
- `cargo mutants -p mt-kernel` changes the kernel one line at a time. Its tests are
  written to catch every change that can be observed.
- `bench bench-fitted --jobs 1` times a solver that is faster only on models it has
  seen before. The verdict must be "no difference shown".
- `speedup speedup-noise` times a solver that is different and no faster. Over many
  seeds it must not be called faster.

## Known bugs of upstream HiGHS

HiGHS 1.16.1 gives a wrong answer on a few generated models in a million. That is
enough to fail a two-minute run now and then: two runs of five here. A fork has
every bug upstream has.
A change cannot be blamed for those, so each known bug is a skip in
`batteries/skips.toml`, with the model that shows it in `bank/upstream/`. The fork
has fixed all four:

| Model | Columns | What HiGHS 1.16.1 says | What is proven | Fixed in the fork |
| --- | --- | --- | --- | --- |
| `wrong-false-optimal-d4b59521` | 8 | optimal at -6.075 | a point of -6.5 | [`4fc76cc`](https://github.com/mark-lawrenson/HiGHS/commit/4fc76ccdc759684757fd58182f26c50a72034c1a): a fractional implied bound went into a cut marked integral |
| `wrong-false-optimal-4ad66e2f` | 6 | optimal at -50.000003 | unbounded | [`3bdad90`](https://github.com/mark-lawrenson/HiGHS/commit/3bdad90f964be5a1b216e7467a61e167b19ab4f5): an unbounded LP at a leaf was called infeasible |
| `wrong-false-optimal-60f629d2` | 237 | optimal at -2.333 (maximising) | a point of -2 | [`ba29f93`](https://github.com/mark-lawrenson/HiGHS/commit/ba29f931642c2871973b496d526521c13db6f6ec): after a restart the cutoff was rounded to a grid the incumbent was not on |
| `wrong-false-infeasible-d95abb9c` | 205 | infeasible | a point of -725.25 | [`d6a9d7d`](https://github.com/mark-lawrenson/HiGHS/commit/d6a9d7da670b5f7f10c58e6f791391ea3a9ac560): presolve kept a clique that sums to 0 as one that sums to 1 |

A skip is narrow. A wrong answer of a skipped kind is let through only when upstream
gives the same kind of wrong answer on the same model with the same options, and the
harness asks upstream every time. A wrong answer that upstream does not give fails
the run as before. A skip also applies to one release of upstream only.

A skip ends when the fork fixes the bug without slowing HiGHS down. The skip is then
marked with the commit that fixed it. From then on only upstream itself is excused,
and every later build of the fork must get that model right.

### The command-line solver can lose a small value

On [this eight-column model](bank/cli/wrong-infeasible-point-233e5862/instance.mps),
the C API returns about 2.5e-14 for `x52568`. The HiGHS 1.16.1 solution file says
zero. That column has a coefficient of −320,000,000, so the exported point violates
row `a16924` by about 8e-6. The file labels the point feasible.

The [fix in the fork](https://github.com/mark-lawrenson/HiGHS/commit/50f718821af2e66c7e942189c664ba872f0d482e)
preserves all eight column values. The largest row violation in the exported file
fell from 8.000016e-6 to 3.2e-22 without changing any tolerance.

Run `sh bank/cli/wrong-infeasible-point-233e5862/repro.sh` to reproduce the failure
(exit 1). Use `--solver highs` instead of `--solver highs-cli` in the replay command
to check the C API. This case lives under `bank/cli` for manual replay because the
fork benchmarks use the C API. The smoke test still fails if it draws this bug.

## Limits

- A pass is evidence and not a proof. The solver was right on every model it was
  shown.
- Generated models have up to about 70 columns in `run light` and `run gate`, 260
  in `run wide`, 1,200 in `run cycles` and 100 in the benchmark. The small MIPLIB models are ones that
  upstream solves in 20 seconds. Nothing runs for hours, so a bug that needs a very
  long search or a very large model can pass.
- On MIPLIB models a feasible point is proven and the optimum is not.
- The long models are timed and their answers are checked against upstream's, but
  no correctness run solves a model for longer than 20 seconds.
- No generator here draws a model that takes minutes. The long benchmark uses
  changed versions of 19 public files, so a solver tuned to the kinds of model among
  them could pass it.
- On long models a small speedup is hard to see. A change that alters the search
  needs to be about 20% faster to be accepted most of the time.
- While a skip stands, a change that makes that known bug more frequent is not
  caught. Each run reports how many findings it skipped.
- A rare bug takes long runs to find. The presolve bug of HiGHS 1.16.0 shows on
  about one generated model of 250 columns in 3,500. The two-minute runs did not
  draw one. The benchmark did, because it checks every answer it times.
- The exact reference solver (SCIP in exact mode) is trusted but not proven, and it
  cannot certify unbounded models.
- The harness is written by AI too. Its defence is the small kernel, the mutation
  run, the broken solvers of `./ci` and the old releases.

## More

`AGENTS.md` has the rules in full: the tolerances, the kinds of failure, the
corpus, the benchmark, and the conventions for changing the harness.
