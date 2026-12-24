# The time of LP-69 on LPs

Written on 24 December 2026, before anything was timed under these lines. Thread
[T-01a2a085](https://ampcode.com/threads/T-01a2a085-b626-727e-8baf-bfa7cf65fb4b). The line of `lp-energy` is the one in the catalog since
23 December. LP-69 lands without this: it needs the same path, its instruction counts and `speedup` and `speedup t8` not "slower".

**Question.** Does skipping the pivots without work save time on whole LPs, as it saves instructions (0.824 over 15 LPs)?

**Builds.** The base is a commit without LP-69, named when the run starts. The candidate is that commit with LP-69 and nothing else on top:
on `b483842cd` that is `3694eb3ee`. Both have the `portable` profile. Each solves with `solver = simplex` at one thread.

**Machine.** A timing host with nothing else beside the run. Each pair has one core to itself.

**Runs.** From the root of the harness, with `MT_BASELINE`, `MT_CANDIDATE` and `MT_CORPUS` set. Each is read once, after its last round.

```sh
target/release/mip-torture speedup experiments/lp69-timing/lp-energy.toml --rounds 2
target/release/mip-torture speedup experiments/lp69-timing/lp-extra.toml --rounds 2
```

**Lines.**

- `lp-energy`, 24 files: the ratio of times is at most **0.93**, and "faster" at 1.5 times the interval.
- `lp-extra`, 17 files: not "slower" at 1.5 times the interval. This one is a guard, so its exit code doesn't count.
- No answer fails, and `looser` names nothing.

**The batteries** are `lp-energy.toml` and `lp-extra.toml` of `batteries/` without `scip-exact`. For an LP the harness asks it to solve the
whole LP exactly after a timed answer, for up to 60 s, and it runs beside the next pair. Every point is still audited, and two answers that
contradict each other still fail.

**What was known before.** On a shared orb, best of three over 15 LPs, an earlier build of the same change took 0.90 of the time.
