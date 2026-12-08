# mip-torture

A correctness harness for mixed-integer programming solvers that trusts nothing a
solver says, and a benchmark built on it. It exists to gate a fork of
[HiGHS](https://github.com/ERGO-Code/HiGHS) whose code is written by AI and reviewed
by nobody: a solver that passes had its answers checked, not believed.

## What a pass means

For every instance the solver was shown:

1. Every point it returned satisfies every row, bound and integrality requirement of
   the MPS text, computed in exact rational arithmetic at tolerances no solver or
   option can change (1e-6 feasibility, 1e-5 integrality).
2. Every status and bound it reported agrees with what is proven about the instance.
3. Where nothing is proven, its answers agree with each other across runs on
   rewrites of the same instance: other names, order, signs, scaling, threads,
   presolve settings and seeds.
4. It never crashed, hung, overran its time limit, or gave no answer where upstream
   HiGHS concludes in a tenth of the time.

A pass is evidence and not a proof of the solver: it was right on what it was shown.
See "Limits".

## How it works

Every statement about an instance is a bound on one number, its optimum z\*. A bound
is a proven fact only if it comes with a certificate that a small kernel
(`crates/kernel`: exact rationals, no I/O, no `unsafe`, no solver) checked itself: an
exactly feasible point, row multipliers, a Farkas proof, a ray, a branching tree with
multipliers at every leaf, or exhaustive enumeration. Who offers the certificate does
not matter.

Instances are generated with their certificates, or are drawn neighbours of real
MIPLIB files that carry a stored exact point. Each is rewritten at random and given to
the solver as a worker process in a sandbox with no network and no view of seeds,
certificates or stored failures. Its reply is a claim, and a claim that contradicts a
proven fact is a failure with a dotted kind such as `wrong.false-optimal`. A failure
is shrunk, stored under `bank/` and replayed first by every later run.

`AGENTS.md` has the rules in full: the tolerances, the finding kinds, the corpus, the
benchmark and the conventions for changing the harness.

## Use

It needs Linux with unprivileged user namespaces, Rust and `jq`. `toolchain/build.sh`
installs what else it needs with apt: CMake, Ninja, a C++ compiler, GMP, MPFR, Boost,
zlib and bubblewrap.

```sh
toolchain/build.sh                       # pinned HiGHS 1.16.0, SCIP 10.1.0 exact, the worker shim
cargo build --release -p mip-torture
./ci                                     # the harness's own checks, about six minutes

eval "$(CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)"   # the solver under test
target/release/mip-torture run light     # every change: 2 minutes
target/release/mip-torture run gate      # before accepting: 30 minutes, with the exact reference
toolchain/build.sh corpus                # once: 50 MIPLIB files
target/release/mip-torture certify corpus
target/release/mip-torture run corpus    # real instances
```

Exit code 0 means nothing failed, 1 that something did, 2 that the harness could not
do its job. Without a candidate the solver under test is upstream HiGHS, which is the
control and passes.

## Is it faster?

```sh
target/release/mip-torture speedup fast  # on small models: six minutes
target/release/mip-torture speedup long  # on models of 30 seconds to minutes: about 45 minutes
target/release/mip-torture speedup       # exit 0 only if the candidate is faster
```

`speedup` times the candidate against upstream as pairs on the identical text and
prints the ratio of their times with a 95% interval. It has two modes:

- `fast` asks for "faster" on random generated instances (`bench bench`) and on
  perturbed corpus files (`bench corpus-bench`), both.
- `long` asks for "faster" on perturbed files of the long corpus (`bench long-bench`):
  29 MIPLIB files that upstream takes 20 seconds to five minutes for. A perturbed
  file is often solved in a second or not in five minutes, so only the pairs that
  one solver at least solved, and that one took 30 seconds or more for, are compared.

Without a mode it asks for "faster" on the long models and "not slower" on the fast
ones. Nothing about it is secret, and it is built so that fitting a solver to it wins
nothing:

- The instances come from a seed, and `--seed-from` takes the seed from the bytes of
  the build, so every build is timed on instances that did not exist before it did.
- A corpus file is never timed as it is, only as a drawn neighbour: other costs, some
  rows left out and, on the small ones, some integers fixed. A file with a cost on
  fewer than 20 columns is not timed at all, since other costs would not change it.
- Every timed answer is judged like any other, and a wrong one scores ten time limits.
- "Faster" needs the whole interval below 0.99. In fast mode a speedup that shows
  only on the corpus, or only on what the generator draws, fails. A speedup on long
  models that is paid for with a slowdown on small ones fails too.

## Why believe it

Each of these can be rerun from a checkout.

- `./ci` runs 19 trials in which a deliberately broken solver (a wrong bound, a false
  "infeasible", a hang, a cheat that recognises instances) must be reported with
  exactly the expected kind, and an unbroken one accused of nothing.
- `run history` runs old HiGHS releases. The 13 failures in `bank/` are proven wrong
  answers of releases 1.7.0 to 1.15.1, which every candidate must get right.
- `cargo mutants -p mt-kernel` changes the kernel a line at a time; its tests are
  meant to catch every change that can be observed.
- `bench bench-fitted --jobs 1` times a solver that is faster only on models it has
  seen before, and must say "no difference shown". `./ci` checks that `speedup`
  accepts a speedup that is there and fails one that a second battery does not show.

## Limits

- Generated instances have up to about 70 columns in the gate and 100 in the
  benchmark. The starting corpus is 50 MIPLIB files that upstream solves in 20
  seconds. Nothing runs models for hours, so a bug that needs a long search or a very
  large model can pass.
- On corpus instances a feasible point is proven and the optimum is not.
- No generator draws a model that takes minutes, so the long mode has no random
  half: its instances are neighbours of 29 public files, and a speedup fitted to
  the kinds of model among them would pass it.
- The long corpus is timed and not gated. Its answers are audited and held against
  upstream's on the same text, but no gate runs a model for longer than 20 seconds.
- The exact reference (SCIP in exact mode) is trusted but not proven, and cannot
  certify unbounded instances.
- The harness is itself written by AI. Its defence is the small kernel, the mutation
  run, the broken solvers of `./ci` and the old releases.
