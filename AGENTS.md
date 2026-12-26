# mip-torture

This project builds faster, verified open-source MIP optimisation in MIT-licensed HiGHS so public-good users (grid planners, hospitals, humanitarian logistics, and researchers) can solve hard models without commercial licences. The goal is a fork that is fast and correct out of the box; every rule here serves that goal. A public claim needs a measurement set up beforehand and exact verification.

[HiGHS](https://github.com/ERGO-Code/HiGHS) solves mathematical optimisation problems. We measure whether AI changes to [its mixed-integer programming solver](https://github.com/mark-lawrenson/HiGHS) reduce solve time while preserving correct answers. `run` checks solutions, bounds and solver status against the model and available proofs. `speedup` compares two builds on identical problems, usually against the previous fork build.

`README.md` is the short version. This file has the rules in full.

## What needs a line set beforehand, and what doesn't

Profile, count, trace, tune and try things on the permitted files without a rule file, a hash or anyone's yes. Say
"exploratory" when you report it.

- **Three things need a line written before the run:** a landing that rests on a noisy measurement, a milestone or public
  claim, and the final check of a frozen build. Fresh seeds and a line keep twenty threads that try many ideas from
  calling luck "faster". The line is one short message to the coordinator or one commit: what is run, and what counts as
  met. It needs no manifest of hashes, no addenda and no answer before you start.
- **A count without noise needs no line.** One thread repeats its instructions to 1 in 100,000, so a change that keeps the
  path and takes fewer is a saving, however small. Give it to the next batch.
- **An interval that reaches across the line is unresolved: neither met nor missed.** Run more seeds, or park it. One seed
  never decides for a file, and a limit for a file has to be wider than that file's noise. An unresolved change doesn't land.
- **New seeds are always allowed.** Pool them with the old ones and say how many times you looked; for a landing the new
  ones decide alone. What isn't allowed is to read the same runs again until they pass, or to report only the good seeds.
- **A line that measures the wrong thing may be corrected after the result.** Say what you had seen, and decide on fresh seeds.
- **Hours, seed counts and dates that a thread sets for itself are estimates, not limits.** Go past them while the work is
  useful. The same goes for an estimate the coordinator gave, unless somebody waits for the server.
- **Don't leave a server idle for a rule.** Only a timing run may keep other jobs off a machine, and only while it runs.
  Build on the servers, not on a small orb.
- **A new rule says what it protects and when it ends.** One that is made in a thread for one result ends with that result.

## Before you start an experiment

- Search [`experiments/DIRECTIONS.md`](experiments/DIRECTIONS.md), the catalog of every direction tried or proposed, so that you don't repeat one by accident. Say in a sentence what you do differently. That is enough to retry a killed idea too; its "Reopen if" line is advice.
- Never run, name or tune on a Mittelmann or MIPLIB benchmark-v2 file or a holdout file (the owner's rule): a gain has to hold on models we never fitted to. Their published logs may be read in aggregate. Don't run the unfiltered `ctest` of HiGHS: some of its tests load such files. `^(flugpl|gt2|dcmulti)--` is the allowed set. Name the cases when you run `unit_tests`: the three `highs-callback-mip-user-solution`, `-user-set-solution` and `-user-set-partial-solution` solve the banned `sp150x300d`. Delete `check/instances/sp150x300d.mps` first if you run them all.
- The 19 files of `corpus/long` are development files, and all of them have been seen. Workers leave `corpus/long-wide` alone, so that it stays unseen until a frozen build is tested on it. Before you download any model, pass its name through `mip-torture permitted`, and fetch only what it prints. Don't write a filter of your own: `holdout-stems.txt` holds prefixes, and in `long-wide.txt` a hash follows each name. The harness can't refuse a run of the HiGHS binary itself, so a job that calls it starts with `toolchain/preflight.sh`: see HARNESS.md.
- The harness refuses a corpus that holds a banned, holdout or `long-wide` model: `run`, `bench`, `speedup` and `certify` exit 2. `--look "<why>"` is only for a frozen finalist, the baseline's control run on the timing host, or the run on the benchmark set, and the coordinator decides on it. Commit the line it adds to `experiments/looks.jsonl`.
- Never rename or link a model to get past that check: it reads file names only.
- Run Gurobi and other commercial solvers on toy models only, never on a corpus file. Keep every Gurobi and COPT figure, and every conclusion about how either performs, also one drawn from published logs, in Amp threads and private Space artifacts: none goes in the ledger, the catalog, other files here or in the fork, a commit message or a pull request (the owner, 2026-12-22).
- Workers don't push to `main` here or to `master` of the fork. The coordinator does, after reading the raw evidence.
- **A bug is not tuning.** You may run any permitted file to find out why a solve is wrong, slow or stuck, also one on a list that is kept for checking (the tail check, a count's fresh files), and repair the cause. Say so, and judge the repair on other files. For a sealed `long-wide` file ask the coordinator first, since the file is replaced afterwards.
- When you finish, send the coordinator the ledger row and the catalog entry, new or changed, with a bundle of the commits and the raw logs in your backup folder.

## Long-running experiments in Amp

- Before a long run and after a useful result, refresh a checkpoint under `.amp/in/orb-backup/<task>/` in the primary workspace. Write long-run output there as it arrives. Keep seeds, partial results and failing bank entries, not credentials or build trees.
- Amp saves at most 100 MB of `.amp/in/orb-backup/` when it replaces an orb. Check with `du -sm`; keep raw logs on a server and only scripts, rules, scores and bundles there.
- A checkpoint holds the base SHA, the command, what passed or failed, the next step, and the work itself as a Git bundle or patch for each checkout, including HiGHS. A local SHA alone won't restore another orb. Keep unfinished work off shared branches.
- Message the coordinator at once only if you can't go on without an answer, if you found something that affects others (a wrong answer on `master`, a sealed file, a server in trouble), or if you need or free a server. Put the verdict or question first, then the figure, the commit and where the evidence is. Go on with other work while you wait.
- Put any other result in `~/reports/<thread>-<UTC time>.md` on the server you use. The coordinator reads those files at each pass.
- A queued job is stopped after `# minutes: N` (default 480), or after `# quiet: N` minutes without processor time (default 15). Give a job that waits for a download or another job `# quiet: 0`.
- Coordinators: on interruption, check for a pending retry, a live job or an existing successor first. Recover permitted work once, from the latest verified checkpoint. Respect provider stops and report any blocked work. Archive the old thread only after accounting for unique changes and evidence and confirming who owns the next step.

## Commands

```sh
toolchain/build.sh                 # pinned HiGHS 1.16.1, SCIP 10.1.0 exact, the worker shim (idempotent)
toolchain/build.sh highs-old       # eight older HiGHS releases, for the history battery
toolchain/build.sh corpus          # a starting corpus of 50 MIPLIB files, into $MT_CORPUS
toolchain/build.sh corpus-long     # 19 MIPLIB files of 20 seconds to minutes, into $MT_CORPUS/long
toolchain/build.sh corpus-long-wide # 40 more, into $MT_CORPUS/long-wide: `speedup wide` only
toolchain/build.sh corpus-screen   # the 26 files of `screen`, into $MT_CORPUS/screen
toolchain/build.sh corpus-hunts    # the models of `run hunts`, from batteries/hunts.tgz into $MT_CORPUS/hunts
./ci                               # the harness's own checks, about six minutes
./ci quick                         # format, lint, tests and the faulty-solver self-tests only
cargo test --workspace             # unit and property tests only
target/release/mip-torture selftest
target/release/mip-torture run <battery> [--seed N] [--shard K] [--jobs J] [--seconds S] [--bank DIR] [--no-skips] [--sanitize]
target/release/mip-torture bench <battery> [--seed N | --seed-from FILES] [--cases N] [--seconds S] [--jobs J]
                                   # each `timing` line has `instance`, a hash of the text that was timed
target/release/mip-torture speedup [fast | long | t8 | wide | <battery>...] [--seed N | --seed-from FILES] [--jobs J] [--shift SECONDS]
                                   # exit 0 only if the candidate is faster: see "Benchmarking"
                                   # [--effect FRACTION --share FRACTION | --rounds N]: fixed rounds, read once; [--panel]: the tracking panel
target/release/mip-torture replay bank/<id> [--solver NAME] [--sanitize]
target/release/mip-torture work <experiment.toml> --rows FILE [--reuse FILE,...] [--jobs J]
                                   # LP iterations of changes over files and seeds, resumable: see HARNESS.md
target/release/mip-torture screen <idea> --rows FILE [--options KEY=VALUE,...] [--env KEY=VALUE,...] [--line NAME=SHARE [--threads 8]]
                                   # ten minutes on b1 or b2: "stop" or "worth a registered count", see HARNESS.md.
                                   # One thread can't see a gain that comes from the parallel search
target/release/mip-torture judge <file.mps> [--options KEY=VALUE,...] [--bank DIR]   # one model from anywhere
target/release/mip-torture certify <battery>      # store an exact point next to each file of its corpus
target/release/mip-torture import <file.mps>      # a file from the wild, restated in the strict subset
target/release/mip-torture permitted < names      # the models of a list that any run may use: ask before every download
```

After a gate that passes, read `no_answer` in the summaries of `light`, `wide`, `light-t8` and
`wide-t8`: how often the candidate and upstream stopped without a conclusion on the same texts.
A missing answer fails the first three where upstream has one in a tenth of the time limit
(`incomplete.must-solve`), and `wide-t8`, which takes ten minutes, only counts it.

Run `./ci quick` before calling any change done. A change to `crates/kernel`,
`batteries/selftest.toml` or `faulty.rs` also needs the full `./ci`.

## Gating a candidate

The solver under test is the `candidate` entry of `batteries/solvers.toml`: the worker
that `$MT_CANDIDATE` points at. Without it the candidate is the upstream shim, which
is the control and must pass.

For a separate diagnostic build, use `toolchain/build.sh sanitize` as described in `HARNESS.md`. Use `MT_SANITIZED` only with `run` and `replay`; keep instrumented builds out of timings.

```sh
eval "$(CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)"   # builds the fork and its shim, sets MT_CANDIDATE
eval "$(MT_BUILD_PROFILE=v3 CANDIDATE_SRC=~/src/highs-fork toolchain/build.sh candidate)" # the same for x86-64-v3, for gates
eval "$(BASELINE_SRC=~/src/highs-main toolchain/build.sh baseline)"     # for a change to a fork: the fork as it was, sets MT_BASELINE
eval "$(MT_BUILD_PROFILE=best toolchain/build.sh upstream)"            # headline runs: upstream as the best it can be, sets MT_BASELINE
target/release/mip-torture run light      # every change: 2 minutes, no reference solver
target/release/mip-torture run wide       # every change: 2 minutes, instances of a few hundred columns
target/release/mip-torture run edge       # presolve, LP kernel or node LPs changed: does it still work to 1e-6?
target/release/mip-torture run extremes   # every change: 2 minutes, numbers far apart; nothing is skipped
target/release/mip-torture run strays     # every change: 2 minutes, matrix entries of 1e-17 to 1e-11; nothing is skipped
target/release/mip-torture run regressions # background/post-freeze: 2 minutes, wrong where upstream is right?
                                          # portable and v3 builds (see "Two builds" in HARNESS.md);
                                          # `extremes` blocks a landing from the one that brings the repairs of
                                          # f5dbdf77, f62e9585, 0e139390 and 7050e4db; `regressions`,
                                          # `extremes-heavy` and `hunts` run in the background and do not
                                          # block a freeze unless a finding could invalidate the full run
target/release/mip-torture run extremes-heavy # background/post-freeze: the same families larger, 30 minutes
target/release/mip-torture run hunts      # background/post-freeze: 1,058 models that some build got wrong
target/release/mip-torture run gate       # before accepting: 30 minutes, reference and must-solve
target/release/mip-torture run corpus     # real instances, each once: see "The corpus"
target/release/mip-torture speedup fast   # is it faster on small models? six minutes
target/release/mip-torture speedup long   # is it faster on models of 30 seconds to minutes? 40 minutes to an hour a round
target/release/mip-torture speedup        # the verdict: faster on the long ones, not slower on the small
```

`speedup` is the one verdict on speed, seeded from the bytes of the candidate. `fast`
is `bench bench` (random instances) and then `bench corpus-bench` (perturbed corpus
files), and both must say "faster". `long` is `bench long-bench` (perturbed files of
the long corpus), which must say "faster". Without a mode it runs all three: the two
fast ones must not say "slower" and the long one must say "faster". Every timed answer
must pass in each, and it stops at the first battery that does not let the verdict stand.
A battery whose answer is close is timed again, for up to four rounds: see "Benchmarking".

Exit code 0 means nothing failed, 1 that something did, 2 that the harness could not
do its job. A failure is stored under `bank/` and replayed first by every later run.

## Layout

- `crates/kernel` (`mt-kernel`): the trusted core. Exact rationals, the MPS subset,
  the point audit, certificates and the verdict rules. No I/O, no `unsafe`, no
  dependency beyond `num-*`.
- `crates/mip-torture`: everything else, none of it trusted.
  - `family.rs` (generators), `transform.rs` (metamorphic rewrites), `case.rs`.
  - `neighbour.rs`: drawn changes that make another instance out of a corpus file.
  - `engine.rs` (the randomised test loop and the timing loop), `pool.rs` (sandboxed workers),
    `protocol.rs`, `cliworker.rs` (HiGHS and SCIP command-line adapters).
  - `exact.rs`: an exact rational simplex and branch and bound that looks for
    certificates on cases their own certificates leave open.
  - `bench.rs` (the comparison and its interval), `import.rs` (MPS files from the wild).
  - `work.rs` (experiments on LP iterations), `screen.rs` (the first look at an idea).
  - `faulty.rs`, `bank.rs`, `main.rs`.
- `workers/highs-shim/shim.cpp`: the persistent HiGHS worker. It uses only
  `highs_c_api.h`, so it builds against upstream, a fork or a sanitizer build.
- `batteries/*.toml`: `solvers.toml` names the solvers; each other file is a battery.
  `light`, `wide` and `gate` gate a candidate, `bench` times it, `smoke` and `selftest` check
  the harness, `history` runs old HiGHS releases, `scip` runs floating-point SCIP,
  `bench-selftest` checks the benchmark and `speedup-selftest` the verdict on a
  speedup. `speedup-noise` asks whether a solver that is different and not faster
  is called faster, and `speedup-slight` whether a small speedup gets its rounds;
  both are for many seeds and not in `./ci`. `corpus` and `corpus-bench` gate and time it on neighbours of the files of
  `$MT_CORPUS`, `long-bench` times it on neighbours of the files of `$MT_CORPUS/long`,
  `bench-fitted` checks that fitting a solver to those files wins nothing, and
  `bench-fitted-control` that the check can see such a solver;
  `fine-scales` draws numbers far apart, which upstream fails on, so it is no gate, only a
  part of `regressions`;
  `repeated-blocks` and `repeated-blocks-t8` draw copies of one block, for a change to
  symmetry code, at one and eight threads. They are apart from `light` because they need
  every copy left alike, which `flip-signs` and `scale-rows` undo, and upstream fails them;
  `variable-bounds` draws columns that a binary switches between two values, for a change to
  the presolve rule that puts the binary in their place;
  `tours` draws vehicles that visit customers, ordered by times with a big-M, for a change to the
  subtour rows, and is apart because `flip-signs` hides the structure;
  `tree` and `tree-t8` draw models that branch, for a change to node LPs, node selection,
  restarts or pruning, at one and eight threads;
  `extremes` and `regressions` draw numbers far apart, for every change: the fork gets all of the
  first right and nothing is skipped there, and the second skips what upstream gets as wrong;
  `extremes-heavy` draws both larger and `hunts` runs the stored models of the fault hunts;
  `kinds-in-bins` draws items of a few kinds for bins, for a presolve that merges like
  columns, and is apart for the same two transforms;
  `selftest-corpus/` is the one-file corpus of two trials.
- `bank/<id>/`: one stored failure: `instance.mps`, `verdict.json`, `repro.sh`.
  `replay` gives the reference, the search and the baseline the limits of the battery
  that found it. A `simplex_iteration_limit` the entry records is kept on a replay with
  simplex, so a stop at a limit replays deterministically, and dropped for another method.
  An empty file `bank/<id>/quarantined` keeps an entry replaying without failing a run.
  Only a person adds that file.
  The entries here are wrong answers of old HiGHS releases and of floating-point
  SCIP, which every candidate must get right; one of the exact reference
  (`reference-wrong-dcc61c92`), which the harness must not believe; and an answer of
  upstream at the edge of a tolerance (`wrong-self-inconsistent-510a096c`), which it
  must not convict.
- `bank/upstream/<id>/`: a failure of the pinned upstream itself, which the fork starts
  with. `batteries/skips.toml` has a skip for each: see "Known bugs of upstream".
  `bank/lp/upstream/<id>/` holds those of upstream's HiPO, for the lp batteries.
- `bank/open/<id>/`: failures that nobody has repaired, most of them shared with upstream. No
  battery replays them and they have no skip, because an open skip would excuse the kind in every
  gate. `replay` takes them. With the repair, move the entry to `bank/upstream/` and add its skip
  with `fixed`, or to `bank/` or `bank/lp/` if upstream gets it right.

## Known bugs of upstream

Upstream HiGHS 1.16.1 gives wrong answers on a few generated instances, and a fork has
every bug upstream has. `run light` on upstream failed on 2 seeds of 5 and `run wide`
on 1 of 3 before skips. A candidate cannot pass a gate that upstream fails, so each
known bug is a skip in `batteries/skips.toml` until the fork fixes it.

- A skip names a kind of finding, the release of upstream it was seen on, and the
  entry under `bank/upstream/` that shows it (`bank` names another bank, such as
  `bank/lp`). A skip without a stored instance of its kind is refused.
- A skip does not excuse the kind. A finding of a skipped kind is skipped only when
  the battery's baseline earns the same kind in the place of the run that is blamed:
  the same text, the same options, next to the same other runs
  (`Engine::skipped`). The harness asks the baseline every time. The same kind on a
  text the baseline gets right fails as before.
- A battery gets the skips only when its baseline is upstream (`highs`, `highs-fast`,
  `highs-cli`, `highs-hipo`, `highs-hipo-ref`, `highs-hipo-ref64`, `highs-t8`, `highs-simplex`, `highs-ipx`), or, for a benchmark, its first solver. A baseline that
  `toolchain/build.sh upstream` built counts as upstream too. `light`, `wide`, `gate`, `corpus` and `smoke`
  name a baseline for this, `lp` names `highs-simplex`, `ipx` names `highs-ipx`, and `hipo` names `highs-hipo` (`toolchain/build.sh highs-hipo`).
  A battery replays every entry of its bank's `upstream/` on its own solvers, so one without
  such a baseline fails an entry whose bug its own solver shares.
  `hipo-ref` and `hipo-ref64` are `hipo` for a candidate on Netlib reference BLAS, such as
  the Rust port, held against `highs-hipo-ref` and `highs-hipo-ref64`: upstream on that
  BLAS at 32- and 64-bit HighsInt (`toolchain/build.sh highs-hipo-ref`). HiPO answers
  depend on the BLAS, and upstream on OpenBLAS shares one of their skips of their own.
  A skip with `solver` is for the batteries held against that solver alone: the HiPO
  skips excuse nothing in the MIP gates.
- A battery whose baseline worker is missing, or does not answer the two-column model
  every worker is warmed up on, is not run: `run`, `bench` and `speedup` exit 2
  (`Engine::new`). Run anyway, each bug of upstream it was there to excuse would fail
  the candidate: a missing `shim-hipo` turned the HiPO bugs a candidate shares with
  upstream into its own failures. `toolchain/build.sh candidate-hipo` warns when
  `shim-hipo` is absent. The `baseline-missing` and `baseline-dead` trials of
  `selftest.toml` check it.
- A skip is for one release. `toolchain/build.sh` writes the release it built to
  `$MT_TOOLCHAIN/shim/version`, and a skip for another release does not apply. After
  a change of the pin, show each bug again or delete its skip.
- The summary of a run lists `skips` (the kinds asked about) and `skipped` (how many
  findings were). The first skipped instance of each kind is stored under `upstream/`
  in the run's bank and printed as a `skipped` event. Commit one only if it shows
  what the stored ones do not; delete the others.
- Entries under `bank/upstream/` are replayed first like the rest of the bank. One
  whose finding the baseline shares is skipped; one that the baseline gets right
  fails. `reproduced: false` on the replay line says the solver no longer does what
  the entry was stored for.
- In a benchmark whose first solver is upstream, a pair on which the first solver
  earns a skipped kind is not compared and nobody fails for it: it counts as `outside`.
- `--no-skips` runs a battery without them. `replay` never uses them.
- Report nothing to the HiGHS project yet: no issue, pull request, mail or comment. Fix the bug
  in the fork and keep the reproducer, the notes and the patch here. The owner reviews them
  together at the end of the work and decides then (2026-12-22).
- To end a skip: fix the bug in the fork, see `replay bank/upstream/<entry>` pass on
  it, and add `fixed = "<commit of the fork>"` to the skip. A fix must also not slow
  HiGHS down: `speedup` must not say "slower".
- A fixed skip and its entry stay, because upstream still has the bug. It skips as
  before in a battery whose solvers are all upstream (the control: `highs`,
  `highs-fast`, `highs-cli`, and the candidate and the baseline when `$MT_CANDIDATE`
  and `$MT_BASELINE` are not set). For
  any other solver the entry must replay right, and the kind is skipped only while
  a skip without `fixed` names it. In a benchmark upstream is not failed for a fixed
  kind, and the candidate is.
- A benchmark held against a fork gets a skip only through upstream named as its
  `baseline`, and only where both builds and upstream share the kind: see
  "Benchmarking".
- Only a person, or a thread that was asked to, adds a skip. A candidate's own wrong
  answer is never one: upstream gets that text right, and the rule sees it.

## The one rule

Every statement about an instance is a bound on one number: its optimum z* in
min-form (maximisation negated; +inf if infeasible, -inf if unbounded).

- Proven facts (`rules::Facts.lower/upper`) come only from certificates the kernel
  checked itself: an exactly feasible point, row multipliers (weak duality, Farkas),
  a ray from a feasible point, a branching tree with multipliers at every leaf,
  exhaustive enumeration, or a relaxation that falls into blocks small enough to
  enumerate (`cert::separable_bound`).
- Who offers a certificate does not matter: a generator, a solver's own point, the
  harness's search (`exact.rs`) or the reference. An offer the kernel refuses from
  the search is `harness.search-rejected`; one from the reference is `reference.wrong`.
- The exact reference solver (SCIP exact) is trusted but not proven. Its points are
  audited and become proofs; its bounds are kept apart as `reference_lower/upper`.
- A solver's reply is a claim. `rules::assess` turns it into bounds, `rules::confront`
  convicts it when it contradicts a fact, and `rules::compare` reports two claims
  that contradict each other when nothing settles the case.
- A point that is feasible only within tolerance proves nothing, because it can beat
  the true optimum. It feeds the `numerical.*` kinds only. The engine first tries to
  polish it into an exact point with the same integers: with its own simplex, or, on
  an instance above 60 columns or rows, by giving the reference the linear program
  that fixing the integers leaves.
- A case left open after polishing goes to the search (`search`, default every case)
  and then to the reference (`reference_audit`, default 5%, always on a dispute).

## The corpus

`$MT_CORPUS` (default `~/.local/share/mip-torture/corpus`) is a directory of `.mps`
files, with `<name>.cert.json` next to those that have a proof. A battery names it as
`corpus = "{corpus}"`.

The corpus is public, and nothing here depends on anyone not knowing it. What keeps
a solver from being fitted to it, or from knowing it by heart, is that no solver is
given its files: every case is a drawn neighbour of one (`neighbour.rs`), and the
draws come from the seed. Read any failure, replay it and fix it.

- The corpus is outside the repository only for its size, and outside the toolchain
  because workers can read that: a worker must not find the stored points.
- A neighbour is the file after every one of the battery's `neighbours` (default all):
  `reprice` (the costs of 25%, 50% or all of the columns multiplied by 1/2 to 2),
  `fix` (10% to 50% of the integer columns fixed at their values in the stored
  point) and `drop-rows` (2% to 10% of the rows left out). `fix` and `drop-rows`
  each do nothing half the time; `reprice` always changes costs, so a battery that
  lists it never gives a solver a file as it is.
- When a repriced corpus file with integer columns is timed, costs are drawn by class, and
  `flip-signs` and `scale-rows` treat the columns or rows of a class alike
  (`Engine::whole`). Gates, generated cases and LPs draw for each column and row.
- A class (`neighbour::Classes`) is a set of columns that colour refinement cannot tell
  apart: the same bounds, type and cost, and the same coefficients in rows that are alike
  in turn. Interchangeable columns are always in one class, so repricing and the rewrites
  do not separate them. `drop-rows` and `fix` choose one by one and may.
- A timed file whose costs fall into fewer than 20 classes has drawn columns set apart until
  there are 20. That is how many classes can be priced, not how many are: at a share of
  25% about one draw in fifty changes a single one of twenty.
- A battery that lists `reprice` refuses a file with a cost on fewer than 20 columns
  (`neighbour::REPRICED`) and lists it under `corpus.refused`: with one such column
  repricing only scales the objective, and with a few a draw often touches none.
  That leaves 46 of the 50 files to `corpus-bench`. `corpus.toml` takes all 50.
- Each keeps the stored point feasible, so it still proves an upper bound; `fix`
  keeps it optimal if it was. `corpus.toml` uses `fix` alone for that reason, the
  benchmark all three.
- A new neighbour must keep the stored point feasible and say so in a test.
- `bench bench-fitted --jobs 1` is the check that fitting does not pay: a solver
  that is faster only on models it has seen must get "no difference shown".
  Read it only beside `bench bench-fitted-control --jobs 1`, the same without neighbours,
  where that solver must be called "faster". From 10 to 22 December 2026 it could not
  recognise a file, since every file got fresh processes, and the check showed nothing.
  `./ci` now runs a small control.
- Any `.mps` file can be added. One outside the strict subset is restated by `import`
  on load; one that cannot be is listed under `corpus.refused` in the summary.
- `$MT_CORPUS/long` is a corpus of its own, for `long-bench` alone: the files upstream
  does not solve in 20 seconds and solves in five minutes. It has no stored points,
  and needs none: `long-bench` fixes no column, since that makes of a long model a
  short one.
- `mip-torture certify <battery>` gives each file to the battery's baseline, makes its
  point exact (the reference solves the linear program left when the integers are
  fixed) and stores it when the kernel accepts it. Every load checks it again, so a
  stored point is a proof and never a belief. Run it after a change to the corpus.
  `run` exits 2 on a battery that lists `fix` when no file of its corpus has a point.
- A stored point is an upper bound on z*. It convicts a dual bound above it,
  "infeasible", and "optimal" at a worse value. Nothing proves a lower bound on these
  instances: an answer better than every known point has only its own audit, its
  other rewrites and, on a dispute, the reference to face.
- A battery of corpus files alone takes every file `passes` times (default once), in
  an order the seed decides, shared out between the jobs. `corpus_taken` in the
  summary says how many it got through before `seconds` ran out. The shares are
  rounded up, so a few files can be taken twice.
- The jobs of a benchmark take the files from one queue instead (`engine::Queue`),
  each file exactly `passes` times: with a share each, the job that drew the long
  models was left with them. What is drawn for a file follows from the seed and its
  place in the queue, so a seed times the same instances whatever `--jobs` is.
- `shrink_seconds = 0` turns shrinking off. Hegel's shrinker costs minutes of a core
  on a rewrite of a file with thousands of names, before it runs a single solve.
- Its failures are stored in `$MT_CORPUS/bank`, not in `bank/`, and replayed first by
  every later run of a corpus battery. In `bank/` each would add megabytes to the
  repository and up to a time limit of 20 seconds to every `run light`. While a
  failure shrinks the file stays the same; only its neighbour, rewrite and options
  shrink, and `corpus.toml` does not shrink at all.

## Tolerances

They are constants in `crates/kernel/src/tol.rs`. No option, battery or solver can
change them, and a change to them is a change to what the gate means: ask first.

- Row and bound violation: 1e-6. Integrality: 1e-5.
- A violation above 1e-6 but within 1e-6 x max(1, |violated side|, largest |a_ij x_j|)
  is `numerical.violation` (recorded). Above that it is `wrong.infeasible-point`.
- Two objective values or bounds contradict each other when they differ by more than
  max(1e-6, 1e-5 x max(|a|, |b|)), and room for rounding.
- A reported objective must match the exact objective of the reported point within
  1e-9 x max(1, sum of |c_j x_j| + |offset|).
- Each feasibility and integrality limit has room for double-precision rounding:
  1e-13 x max(1, |violated side|, largest |a_ij x_j|), or 1e-13 x max(1, |x_j|) for
  integrality. A solver that enforces 1e-6 in doubles returns `0.999999`, which
  misses 1 by 1e-6 and 2.9e-17 in exact arithmetic; upstream HiGHS does exactly that.
- The objective limit has the same room: 1e-13 x max(1, |a|, |b|). HiGHS stops when
  its bound is 1e-6 from its point in doubles, and on `bank/wrong-self-inconsistent-510a096c`
  that is 1e-6 and 1e-15: "optimal" at -0.0625 with a bound of -0.06250100000000103.
- Runs state `rel_gap` and `abs_gap` (default 0, as in Mittelmann's runs). The kernel
  judges "optimal" against the gap the run was given, never against a solver default.

## Finding kinds

A finding is a dotted kind plus a detail. A battery's `[policy]` maps a kind, a
group (`numerical.*`) or `*` to `fail` or `record`; unlisted kinds fail.

- `wrong.*`: proven wrong answers (`infeasible-point`, `objective`, `false-infeasible`,
  `false-optimal`, `dual-bound`, `false-unbounded`, `false-infeasible-or-unbounded`,
  `self-inconsistent`).
- `disagree.*`: unproven contradictions between runs (`status`), or with the reference.
- `crash.*` (`signal`, `exit`, `error-status`, `malformed-output`), `hang.deadline`,
  `limit.time-exceeded`: process-level failures.
- `numerical.*`: `violation`, `tolerance-gain`, `feasible-only-within-tolerance`.
- `incomplete.no-answer` (recorded), and `incomplete.must-solve` (fails): no answer
  where the battery's `baseline` solver, under the same options, concluded in
  `1 / must_solve_factor` of the time.
- `lost.optimum`: "optimal" where an exactly feasible point is better by 0.01 or more, but by less
  than the kernel's tolerance, which is a hundred units at 1e7. It is recorded, and it fails only in
  a battery held against upstream where upstream loses nothing on the same text. `lost.slightly` is
  the same from 1e-5 to 0.01, or an answer with the right integers that loses at most 1e-6 of the
  optimum's size, and no policy can fail it. See "Optima lost inside the tolerance"
  in HARNESS.md for what is left out.
- `reference.unavailable`, `reference.wrong`.
- `harness.*`: the harness contradicted itself. Always a bug here, never in a solver.

To add a category: emit a new kind from a check and add a policy line. Kernel kinds
are listed in `rules::kind`; engine kinds at the top of `engine.rs`.

## Benchmarking

A speedup is accepted by `speedup` and by nothing else, in one of two modes. Every
instance is timed as a pair with the baseline on the identical text.

One exception, set by the HiGHS Research Space on 2026-12-20: a change that removes
cost and also changes the search path, where the saving can be isolated by a placebo,
lands on three parts instead of a "faster" verdict. Examples are carried weights, kept
iterates and cut-row carries. The placebo is the change plus the old cost, paid and
discarded, so it follows the change's path.

1. Saving: `speedup t8` of the change against the placebo. Before this part counts,
   the placebo must follow the change's path exactly, with identical deterministic
   counts (nodes, LP iterations).
2. Path: total LP iterations per model against the real baseline, 8 threads
   deterministic, at least five seeds a side, against a ratio set before the run. A
   model is flagged when it is above that ratio and its own 95% interval over seeds
   also lies above 1. Run each flagged model again on ten fresh seeds a side. It fails
   the change if the fresh seeds alone flag it again. List every model above the
   ratio, flagged or not.
3. Guard: `speedup t8` against the real baseline, with no battery "slower" and no
   failed answer.

Each part's line is set before the run, as described at the top of this file. A change of
search strategy, rather than a removal of cost, still needs `speedup` "faster" or the
fixed-round verdict. A stack or a milestone needs `speedup wide`. A milestone is claimed on
a fresh draw, against the best build of upstream (`MT_BUILD_PROFILE=best`).

A second exception, set by the coordinator on 2026-12-22 under the owner's standing
approval of better methods: a cut or a reduction for one model structure, which
`speedup` cannot show because the allowed files hardly hold it. It lands on five parts,
each with its line set before the run.

1. Family: a generated family in the harness, with certificates, drawn from new seeds
   after the code is frozen. LP iterations over the baseline, 8 threads deterministic,
   five seeds, with the whole 95% interval below the line. The line is at most 0.70.
2. No reach, no change: identical status, bounds, nodes and LP iterations at 1 and 8
   threads on every allowed file where the structure is not detected.
3. Real files: list every permitted file that holds the structure before any is solved
   with the change. Over the whole list LP iterations are below 1.00, and at least two
   files that the author had not run improve, each with its own interval over five seeds
   below 1.
   A file that either arm fails to solve at the limit, set beforehand, is read by its
   final gap instead, for better or worse.
4. Guard: all gates pass, and no battery of `speedup` or `speedup t8` says "slower".
5. Claim: the entry says which structure gains. The gain is not counted toward the 2x
   milestone, which `speedup wide` alone decides.

A change that passes parts 1, 2 and 4 and has fewer than two unrun files for part 3 is
Parked, not Killed: the entry keeps its commit, its detector, its family and the
structure to look for. It is read again when permitted files with that structure turn up.
One that has the files and fails on them is Killed as built, and its family stays.

A third exception, for gains of 1% to 5% (the owner's direction, 2026-12-22: collect
small wins that multiply, and don't drop them because each is too small for the average).
There are two routes. The first needs no line beyond what it says here, since its counts have no noise.

- Same path: the change removes cost and nothing else. Status, bounds, nodes and LP
  iterations are identical at 1 and 8 threads on every allowed file, compared at the last
  common point where a run stops at a limit. Pooled instructions over the profile set fall,
  no model's rise by more than 1%, all gates pass and no battery of `speedup` says
  "slower". It lands alone or with others of its kind. The claim is the instruction count,
  not a time. No smallest gain is asked for: don't add one.
- Another path: the change joins a batch, never `master` alone. To join, it passes the
  gates, its mechanism meets a count line, and on seeds it was not tuned on its LP
  iterations are below 1.00 with no model flagged by the rule for path changes above. The
  batch is frozen and timed as one against the build without it, on dedicated hardware,
  with rounds set beforehand. Time it once the table under "Benchmarking" can show the
  gain expected of it: about 10% for eight rounds. "Faster" lands all of it; otherwise
  none of it lands. A part leaves only for a fault. A batch that failed may be split,
  and its parts read on fresh seeds for the next batch, never again on the same ones. The
  claim belongs to the batch, and no entry of a part repeats it.

A change to a heuristic, to a sub-MIP or to their budgets also gets a tail check (the
owner's direction, 2026-12-24). A mean over files can read faster while one file that used
to finish now stops at the limit. The check asks only about that and is no evidence of a gain.

- Files: a fixed list of permitted hard files, each at 60 seconds or more or unsolved at 8
  threads. It is chosen without looking at the change. Don't pick a setting by what it does on
  these files. Running one to find a bug or see why it is slow is fine.
- Runs: the build with the change and the one without it, 8 threads deterministic, 300
  seconds, the same five seeds. They may run on any server that solves two at a time, since
  a limit is far from a small difference in time.
- A solve is bad if it stops at the limit while the file is one that either build finishes,
  if it ends without a feasible point, or if its point is more than 1% worse than the best
  one known. Each of the three is counted alone.
- A file is flagged when the change has at least three more bad solves of five than the
  build without it. It runs again on ten fresh seeds a side, and fails the change if it has
  at least five more there. Read alone, those ten decide.
- The entry lists every flagged file and both counts, also when the change passes. A change
  that fails is Parked with the file named. A repair of it takes this check again on fresh seeds.
- If the builds are equal, one of these counts fails a file at most once in 880 times. Over
  forty files and three counts that is a false failure in at most 13% of checks, and in far
  fewer when most files are bad always or never. A file that goes from 10% bad solves to 90%
  is caught 92% of the time, one that goes from 20% to 80% in 55%.

A result that was seen under an older or stricter line doesn't land by a new reading of the
same runs. Run fresh seeds under the rules as they are now.

- The baseline is the `baseline` entry of `solvers.toml`: the worker `$MT_BASELINE`
  points at, and upstream without it. A change to a fork is timed against the fork
  as it was (`toolchain/build.sh baseline`, built as a candidate is). A fork that is
  13% faster than upstream makes everything built on it "faster" than upstream,
  whatever the change adds, and a change that slows the fork by less than that too.
  The `bench` line of the output names both workers.
- With another baseline the gates are as before: `light`, `wide`, `gate` and `corpus`
  hold a candidate against upstream and against what is proven. In a benchmark the
  answer a candidate is held against is the baseline's, and no known bug of upstream
  is skipped for either, with one exception. A benchmark that names upstream as its
  `baseline` (`hipo-bench` names `highs-hipo`) does not compare a pair, and fails
  neither build, when all of these hold: both builds earn the same kind; upstream,
  asked at run time in the place of each as `Engine::skipped` asks it, earns that kind
  on the identical text and options; and an open skip names the kind for the
  battery's bank and that solver (`Engine::shared`). The pair counts as `outside`.
  Everything else fails as before: a kind one build earns alone, or that upstream gets
  right. The `bench-skip-*` trials of `selftest.toml` check each case.

- `speedup fast` is for what a solver does in milliseconds to seconds. It must show
  on generated instances and on neighbours of the corpus files. One that only the
  corpus shows is fitted to the kinds of model the corpus holds; one that only the
  generator shows, to what it draws; one that shows only on files as they are, to
  the files. All three fail.
- `speedup long` is for models that take 30 seconds to minutes, where other code runs
  than on small ones: the tree, the cuts, restarts. It must show on neighbours of the
  files of `$MT_CORPUS/long`. No generator here draws such a model, so there is no
  random half, and what stands against fitting is the neighbours alone and the fast
  batteries of `speedup`.
- A neighbour of a long model is often a short one, or one that nobody solves.
  `long-bench` therefore has a bracket, `at_least = 30`, under a limit of 300 seconds:
  a pair is compared only if one of the two solvers took 30 seconds or more, and the
  comparison counts the rest as `outside`. The longer time of the pair decides.
  Choosing by upstream's time alone would keep the pairs upstream was slow on, and
  call identical solvers "faster".
- In every benchmark, a pair that neither solver concluded on is not compared: it
  says nothing about which is faster, and counted as equal it hides a difference.
  It is `outside` too. An answer that failed counts wherever it was given.
- `speedup` without a mode is the verdict to climb on: "faster" on the long models,
  and not "slower" on either fast battery. A speedup on large models alone holds; one
  bought with a slowdown on small ones fails.
- To ask about one kind of instance alone, name the battery: `speedup corpus-bench`.
- `speedup t8` is the same verdict at eight threads: `bench-t8` and `corpus-bench-t8`
  must not say "slower" and `long-bench-t8` must say "faster". Each `-t8` battery is
  its 1-thread battery with `candidate-t8` and `baseline-t8` (or `highs-t8`), which
  differ from theirs only in `threads = 8`, and `long-bench-t8` brackets at 20 seconds,
  not 30. A benchmark's `processors` (default 1) holds each job on that many
  processors, taken as one processor is (`take`, `cores_first`), so the 1-thread
  batteries keep one each. `light-t8` and `wide-t8` gate the parallel search against
  upstream at eight threads. A change to the parallel search must pass `speedup t8`
  and must not be "slower" in `speedup`; `./ci` holds upstream against itself in
  `bench-t8` where the machine has eight processors. `speedup t8` is for development.
- `speedup wide` is the verdict on a frozen stack or a milestone (approved by the owner
  on 2026-12-22). `long-wide-t8`, neighbours of 40 files that nobody develops on, must
  say "faster"; `bench-t8`, `corpus-bench-t8` and `long-bench-t8` must not say "slower",
  one round each, and are timed first. It runs only with rounds set before it, by
  `--effect` with `--share`, or by `--rounds`: a sequential run would look at the sealed
  files up to four times. Each run is a look, logged in `experiments/looks.jsonl`. Set the
  older, higher counts that HARNESS.md lists with `--rounds`: the noise of these files is
  not measured.
  The 2x milestone is met inside the programme when it says "faster" with a ratio of at most 0.50
  over four rounds (the owner, 2026-12-22). A claim made outside needs a run by Mittelmann's method.
- `--share` is the part of the pairs that reaches the 20 second bracket on the timing
  host. Measure it with `speedup wide --rounds N` of the baseline against itself, before
  any candidate is timed there. That run is the A/A control and is logged as a look.
- The 19 files of `long-bench-t8` are a guard against large slowdowns only. Simulated for
  one round at twice the interval: with 52% of the pairs in the bracket, a solver that
  takes 20% longer is called "slower" 11% of the time and one that takes 30% longer 29%.
  With 26% it is 15% and 26%, and a solver that is no slower is stopped 4% of the time.
  That is at the older noise, sd 0.283; at the noise measured since, more is seen.
- What the long verdict can see is limited by the solver, not by the clock. Of the 29
  neighbours of the long set before its MIPLIB benchmark files were dropped, 12 to
  18 were in the bracket; the 19 files of today put about 10 in a round. Upstream against itself differs by 2% on
  such a pair. Upstream against upstream with another `random_seed` differs by about
  30%: it takes another path through the search, as a changed solver does. Read as it
  is, the 95% interval over a dozen such pairs calls one such solver in thirty "faster".
- So a difference is believed only when the interval still shows it at twice its
  width (`bench::SURE`), and `speedup` asks again where that could change its answer.
  While the interval shows a difference at half its width (`bench::HINT`) that is not
  believed, the battery is timed for another round, with a seed made of the first
  one. The rounds are put together and read by the same rule, at most four times
  (`bench::ROUNDS`). A corpus file counts once, however many rounds drew a neighbour
  of it. Where a speedup must show, another round is timed only while it leans to
  "faster"; where it must only not be a slowdown, only while it leans to "slower".
- What that buys at one thread, from resampling the 95 pairs measured with seven other
  solver seeds: a seed change alone is called "faster" in under one attempt in a thousand.
  Those pairs are from before the long files were replaced and like columns priced alike.
  At eight threads, from 32 pairs on today's files and texts, it is about 4 in 1,000. The
  rest is from the one-thread pairs.
  A speedup that changes the path is accepted 15% of the time if it is 10%, half the
  time at 15%, 84% at 20% and 96% at 25%. One that keeps the path shows at a few
  percent in one round. A change that does nothing costs 1.3 rounds on average.
- The same was asked of the binary, on generated instances with 16 pairs a round and
  a solver that is late by another amount on every model (`speedup-noise`,
  `speedup-slight`). Different and not faster: accepted in 1 of 1000 runs, where the
  plain interval accepted 40, at 1.3 rounds a run. About 12% faster behind that
  noise: accepted in 84 of 300, at 2.9 rounds a run. A small speedup on long models
  is expensive to show, and most of the time it is not shown.

- Build profiles: `portable` (the default, unchanged, for every inner-loop `speedup`)
  and `best` (`MT_BUILD_PROFILE=best`), for headline runs against "the best upstream
  can be". Under `best`, `toolchain/build.sh upstream`, `baseline` and `candidate`
  build with one flag set (`BEST_FLAGS`: x86-64-v3, LTO, no floating-point
  contraction) and PGO trained on one recorded set (`PGO_TRAINING`: the 29 `corpus`
  files in no MIPLIB benchmark set and no Mittelmann table, at 1 and 8 threads). Each
  worker's directory has a `profile` file (`portable`, or `best-<hash of flags,
  training and compiler>`); the `bench` line names both, and `speedup` exits 2 when
  they differ.
- The fixed-round mode (`--effect F` or `--rounds N`) sets, before anything is timed,
  how many rounds each battery that must show the speedup gets. `bench::FIXED` maps the
  share of pairs in the bracket and the expected speedup to the fewest rounds that show
  it 80% of the time on the 40 files of `long-wide-t8`, and `--effect` exits 2 on a
  battery with another number of files. Each is read once, after its last round, at
  `FIXED_WIDTH` (1.5) times the interval with the 1% `MARGIN`, and with at least
  `FIXED_MIN_ROUNDS` (2) rounds; a battery that must only not be slower gets one round,
  read at `SURE`, and passes if that has too few pairs for a verdict. No comparison is printed before the last round. The `speedup` line
  records `mode` (`sequential` or `fixed`), `width`, `planned_rounds`, `effect` and
  `share`. Rounds for 20/15/10/8%, simulated at eight threads with the noise of a seed
  change (sd 0.168 of a pair's log ratio, 0.083 to 0.229) and gains that differ between
  files by sd 0.05: 2/2/6/10 with 52% in the bracket, 2/3/8/13 with 40%, and 2/4/12/20
  with 26%. They have 80% power at sd 0.229 too. A share under 26% and a speedup under 8%
  are refused. A solver that is different and no faster is called "faster" in at most
  0.43% of verdicts, against a ceiling of 1%. HARNESS.md has every cell and its limits.
- `--panel` times each battery that must show the speedup on the tracking panel too
  (`batteries/panel.toml`): one round drawn from a seed fixed once, never a build's
  and refused by `speedup`, so that every build is timed on the same texts and 1%
  items add up visibly in a tally. Its `panel` line has a ratio and no verdict,
  `frozen` while its texts hash to the recorded `digest`, and `claims`: a milestone
  needs a fresh-draw `speedup wide` against upstream 1.16.1. A wrong answer on the
  panel fails the run; nothing else on it counts toward `held`.
- The panel also takes a tracking reading for unsolved pairs (Direction row,
  2026-12-20): its jobs run with `--track`, which has the shim report the
  primal-dual integral HiGHS prints, its final gap and each fall of the gap
  (`MT_TRACK_GAP`, an interrupt callback, so no verdict run takes it). A timing line
  where no solver concluded gets `tracking`: each candidate's integral over the
  baseline's, and when its gap first reached the baseline's final gap, or "never".
  The `panel` line sums them up under `unsolved`. Nothing in `bench::report`,
  `leaning`, rounds or an exit code reads them. `bench --track` takes it too.

`bench` times every solver of a battery against its first on the same drawn
instances and prints the ratio of times with a 95% interval; `bench.rs` states the
rules. What keeps the answer from being fitted to:

- Instances come from the seed, and `--seed-from` takes the seed from the bytes of
  the candidate, so every build is timed on instances it was never run on. A corpus
  (`corpus = "<dir>"`) adds real files, each as a drawn neighbour under a fresh rewrite.
- Every draw of a timed instance is moved by a number from the seed (`Draw::seeded`).
  Hegel opens each run with its simplest case whatever the seed, and a benchmark must
  not time an instance that could be known in advance. `./ci` fails if a text is timed twice.
- Both solvers get the identical text, back to back. Who goes first changes with
  every pair and with every round. Time is what the harness measured.
- A job of a benchmark is held on one processor (`taskset`), and its solvers with it;
  the jobs get one thread of every core before a second of any (`held_on` in the
  output). Left to the scheduler the processes wander, and upstream against itself
  spread two to three times as wide from run to run. A benchmark therefore times one
  thread.
- A processor is one benchmark's alone. A second benchmark on the same machine takes
  the next ones, and exits 2 when too few are left (`take` in `main.rs`; the locks are
  files in the temporary directory and end with the process). Before that, three
  sweeps of one job each all sat on processor 0, and the same seed gave ratios 0.06
  apart. Under `taskset`, a benchmark has only the processors it was allowed.
- A job starts its solver processes again before every round (`Engine::renew`): 100
  pairs of generated instances, or one corpus file. Two processes of one solver can
  differ by 2 to 3% for as long as they live, whatever they are given: about one pair
  in 170 did. Kept for a whole run, one such pair had upstream called "slower" than
  itself. Each fresh process solves a model of two columns before it is timed,
  because its first answer waits for the process to start.
- `./ci` fails if upstream against itself is called faster or slower. That is a
  fault of the harness or of the machine: keep `out/bench.jsonl`.
- Every timed answer is judged. A failing finding scores ten time limits, no
  conclusion scores one. `bench` exits 1 if any timed answer failed.
- "Faster" needs the interval, at twice its width above the ratio, below 0.99, and
  "slower" the same above 1.01 (`bench::SURE`, `bench::MARGIN`). `low` and `high` in
  the output are the 95% interval as it is; `verdict` is what is believed and
  `leaning` what half the width shows. A difference under 1% is not called one: a
  verdict asked for after every change must not be won by asking often. Run it on a
  quiet machine; the default is half the cores.
- A verdict needs at least 8 compared pairs (`bench::FEWEST_PAIRS`) of at least 5 instances
  (`FEWEST_INSTANCES`); a corpus file is one instance. With fewer it is "not shown", in both
  directions: that fails a battery that must say "faster" and passes one that must not say
  "slower". `pairs`, `instances` and `fewest` are on the `comparison` line, and the first two in
  `speedup`'s line. Read them for a guard: "not shown" says that it saw too little, not that
  nothing got slower. One pair has an interval without a width, so any difference on it above
  1% used to be a verdict.
- A speedup that comes from finishing less is none. `speedup` does not hold while `looser`
  names a count: worse points, open gaps, or points that need the tolerances, on instances where
  the baseline did better. See "Answers that stop inside the tolerances" in HARNESS.md.
  No line of `work` is met by such a change either.
- Both times of a pair get `--shift` seconds added (default 0.001), so that noise far
  below it does not count. Most generated instances solve in a millisecond or two, so
  a difference shows there at about four fifths of its size: a solver that answers a
  fifth sooner measured 0.84 on them and 0.83 on the corpus. Identical solvers still
  measured 1.000, between 0.995 and 1.005.
- `corpus-bench` is the same comparison on neighbours of the corpus files. It can be
  run after every change: no two builds are timed on the same instances. What it
  cannot rule out is a solver fitted to the kinds of model the corpus holds, so a
  wider corpus is a better benchmark. Any `.mps` file can be added.

## Conventions

- The MPS text is the specification of an instance. Each decimal literal means its
  exact rational value; solvers and the kernel all read the same text. Generators
  must only use numbers with a finite decimal expansion (`mps::write` refuses others).
- `mps::parse` refuses files whose meaning depends on the MPS dialect (an integer
  column without both bounds, a negative upper bound without a lower bound). Files
  from the wild go through `import`, whose strict output is then the instance.
- Never link a solver into the harness. Solvers are worker processes under
  bubblewrap: no network, read-only system, one scratch directory, and no view of
  seeds, certificates or the bank. Everything a worker prints is unchecked input.
- Every run sees fresh random names and row/column order unless a battery says otherwise.
- A family returns an instance with certificates; `Case::certify` rejects any
  certificate the kernel cannot verify, and that is a harness bug, not a finding.
- A transform must keep the min-form optimum exactly and say how certificates move.
  The engine checks on every use that moved certificates prove the same facts.
- Every other round of a test run draws as the benchmark does (`Draw::seeded`): each
  draw is moved by a number from the seed, so that every value of a range is as
  likely as any other. Hegel's own draws favour small and simple values, and what
  they do not draw the gate would never see. A failure of a moved round is stored
  as it was found: it does not shrink.
- Draws are arranged so that smaller draws mean simpler instances; Hegel shrinks
  toward small draws. Use `Draw::int`, `flag` and `pick` in order of dependence, and
  `Draw::count` for how many columns, rows or blocks: a battery's `size` scales it.
- A solver entry in `solvers.toml` lists the options to vary; the first value of
  each is the one failures shrink toward and the one `bench` uses.
- Hegel (`hegeltest`) is pinned to an exact version: it is in beta.
- Tests state the expected value independently of the code under test. Do not make
  a failing faulty-solver trial pass by changing what it expects.
- A new failure class gets a faulty solver and a trial in `selftest.toml` that proves the
  harness catches it. A new kernel rule gets tests that catch its mutants:
  `cargo mutants -p mt-kernel` should leave only equivalent ones.
- Everything must run on a small sandbox with `./ci`. The hosted check
  (`.github/workflows/check.yml`) runs `./ci quick`, and builds the fork's master and runs
  its 24 allowed tests, on every push here. It replaces no gate and times nothing. Leave
  Actions off on the fork: upstream's workflows would run tests on banned files.

## Known limits

- A pass is evidence, not a proof: the solver was right on every instance it was
  shown. Generated instances have up to about 70 columns in `light` and `gate`, 260
  in `wide` and 100 in the benchmark. The starting corpus is 50 MIPLIB files that upstream solves in 20
  seconds, and the gates run nothing longer. The long corpus is timed, not gated:
  its answers are audited and held against upstream's, with no stored point.
  Nothing here runs models for hours.
- On the corpus no optimum is proven, only a point: see "The corpus". In the
  benchmark the proof against a candidate is upstream's own answer to the same text.
- About 2% of heavy-mode cases stay open: no proof of the optimum was found. Their
  answers are still audited point by point and held against each other.
- The reference runs with separation off and cannot certify unbounded instances:
  SCIP 10.1.0 exact loops forever on `bank/reference/scip-exact-separation-hang.mps`.
- The reference solves an exact LP at each node (`set exact safedbmethod e`). By default
  SCIP 10.1.0 exact bounds most nodes by shifting floating-point duals, and that is wrong
  at times without an error line. On 7,200 small generated models an exactly feasible point
  contradicted 15 of its answers: 12 feasible models were "infeasible", such as
  `bank/reference/scip-exact-false-infeasible.mps`, and 3 optima were too high. With exact
  LPs no answer was contradicted. `./ci` asks the reference for that model. Gates before
  25 December 2026 ran with the default, so a wrong answer that only the reference could
  convict may have passed them.
- The reference can be wrong. SCIP 10.1.0 exact stated a dual bound of 1921/96 on
  `bank/reference-wrong-dcc61c92`, where a point of 1117/56 is exactly feasible, and
  with heuristics off it finds that point itself. The kernel refused the bound
  (`reference.wrong`), which fails a gate: the reference is trusted, so its being
  wrong is not a thing to record and pass by. In each of nine such runs SCIP printed
  "ERROR: cannot branch on all-fixed LP", dropped the node and went on to "optimal
  solution found"; an answer of the exact reference with an error in what it printed
  is therefore no answer (`reference.unavailable`). A wrong bound without such a line
  would still be believed wherever no proven point stands against it: it can fail
  a solver that is right, as a dispute, and it excuses nothing that a proof convicts.
- HiGHS 1.16.1 itself earns `numerical.tolerance-gain` on big-M instances. It is
  recorded, not failed, so a candidate may do the same.
- `regressions = true` in a battery skips every finding that upstream matches, listed or not. That
  is for families upstream fails on by the hundred, and it hides a fault that both have: the
  fork's row sums drifted after a scaling on 111 cases of 8,749, and upstream's did on the same
  111. Move a family to a battery without it as soon as the fork gets all of it right.
- Upstream is not clean: see "Known bugs of upstream". A skip hides from the gate
  every instance of a skipped kind that upstream shares, so a change that makes a
  known bug more frequent is not seen while the skip stands. `skipped` in the summary
  is the count to watch.
- A rare bug takes long runs to find. The presolve of HiGHS 1.16.0 gives wrong
  answers on about one generated instance of 250 columns in 3,500: "infeasible" for a
  feasible model, "optimal" at a value that is not. 140,000 cases of the gates at up
  to 70 columns never drew one, and neither did 22,000 of Hegel's own draws at 250
  columns; the benchmark did, three times in 10,500 instances, because its draws are
  moved and every timed answer is judged. Every other round of a gate now draws that
  way. The shrunk failures are in `bank/`; 1.16.1 has none of those three.
- Why two processes of one solver can differ by 2 to 3% for as long as they live is
  not known. With address randomisation off none of 200 pairs did, and at one pair
  in 170 that happens three times in ten anyway. The benchmark does not need the
  answer, only that no process is timed for longer than a round. A difference of
  that size between two builds, from where the linker put the code, would last, and
  was not looked for.
- The plain 95% interval of a benchmark is a little narrow. Of 200 runs of upstream
  against itself on 250 pairs each, 19 had an interval without 1, where 10 are owed.
  The verdict reads it at twice its width and wants 1% more: none of 330 such runs
  with fresh processes was called faster or slower.
- Floating-point SCIP 10.1.0 fails `batteries/scip.toml` with `wrong.infeasible-point`
  on big-M instances, so that battery is not part of `./ci`.
- Not built: soak and determinism checks, network-flow and storage families, the Mittelmann battery at
  full scale, VIPR certificates from the reference.
