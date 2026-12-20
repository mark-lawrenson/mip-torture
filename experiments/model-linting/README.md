# Optimisation model linting with Jev

**One Jev question per rule beats the decomposed pipeline.** The question asks whether
the formula correctly implements its plain-English description. On a held-out benchmark
of 135 rules from 8 MIP models it found 51 of 52 bugs with 1 false alarm. The pipeline,
which asks 18 targeted questions per rule and decides in code, found 42 bugs with 18
false alarms. Both cost under a cent for the whole benchmark and answer in about 50 ms
per rule.

## Held-out result

The benchmark in `bench/heldout/` was written by a separate agent that saw only
`FORMAT.md` and the grammar, never the questions, thresholds or dev model. Run 1 is
the frozen headline run: nothing was changed after seeing it.

| Method | Precision | Recall | Tokens per rule | p50 latency |
|---|---|---|---|---|
| Single question, flag below 0.5 (run 1) | 0.98 | 0.98 | 610 | 0.046 s |
| Single question, flag below 0.5 (run 2) | 1.00 | 0.96 | 610 | |
| Pipeline (run 1) | 0.70 | 0.81 | 1,900 | 0.053 s |
| Pipeline (run 2) | 0.68 | 0.77 | | |
| Deterministic checks alone | n/a | 0 of 52 | 0 | |

- **Cost:** all 135 rules cost $0.0017 with the single question and $0.0054 with the
  pipeline, at jev-1.16.0's introductory rate of $0.021 per million input tokens. The
  standard rate from 2027 doubles both.
- **Bugs:** 52 across all ten kinds in `FORMAT.md`. Valid rules: the 60 originals plus
  23 tricky rewrites, such as standard MTZ, big-M in `x - M*y <= 0` form, `< 3` for
  "at most 2" on integers, reindexed balances and complements `1 - y`.
- **The single question misses** `bin_packing/capacity#2` (a dropped capacity term,
  0.87) and, in run 2, `multicommodity_network/capacity#3` (0.64). Its false alarm is
  `bin_packing/symmetry#9` in run 1 (0.25, then 0.87 in run 2).
- **Answers repeat closely.** Between the two runs, 2 of 135 single-question
  decisions moved, and both had probabilities within 0.25 of 0.5 in one run.

## The single question really reads the description

Two controls on the held-out set rule out a formula-only shortcut.

- **No description:** with the description replaced by "(no description given)",
  precision falls to 0.55. Jev then calls 39 of 83 valid formulas wrong.
- **Wrong description:** each original valid formula paired with another rule's
  description from the same model is flagged in 50 of 52 cases.

## Why the pipeline loses

The pipeline follows the "judgments from Jev, decisions in code" pattern. Code
parses and normalises each rule and describes each term in English. Jev answers
whether each term is described, which way it pushes the rule, which period it
refers to, how each set is treated and which number is the limit. A decision table
in code turns the answers into findings.

Its false alarms come from judging term by term what is only clear for the
whole rule:

- **Equivalent rewrites split badly.** "Corn may make up no more than 40% of the batch" written as
  `0.6*q_corn - 0.4*sum{f != corn} q[f] <= 0` produces terms the description never
  names.
- **Pairs and specific members confuse set treatment.** "At most one of the two"
  over two named items reads as adding up items and as one particular item at once.
- **Parameters fixed by another rule look missing.** `minfrac[n]*B` is right only
  because another rule fixes the batch total at B, so "the batch weight" gets
  flagged as a missing term.
- **Shifted indices in symmetry breaking** (`y[b] >= y[b+1]`) read as "a later
  period than described".

It also misses 5 of 8 off-by-one bugs and 3 of 6 wrong-index bugs. Those needed
the number or the index to be compared with the description, and the questions
for them were not settled often enough to act on.

## What the pipeline is still good for

It explains the bugs. Of the 51 bugs the single question caught, the pipeline gave
a finding for 41, and 40 of those name the right kind of bug, such as "the
warehouse capacity counts against the rule" or "window of 3 periods; description
says any 2 consecutive years". A practical linter would gate on the single question
and show the pipeline's findings as the reason.

## Limits of this test

- **One author wrote all 135 items.** The bugs are realistic in form, but they come
  from one agent's idea of a subtle bug. Rules from real model files, with their
  real comments, would be a stronger test.
- **Descriptions are precise.** Each was written so that a careful reader could judge
  the formula from it. Real documentation is often vaguer, which would push more
  answers into the middle band.
- **The single question sees a glossary of every symbol.** Real models would need
  that glossary extracted from their declarations and comments.
- **Thresholds were not tuned.** 0.5 for the single question and 0.7/0.3 for the
  pipeline are defaults. The dev set has 19 items, too few to tune on.

## Files and commands

- `lint/parse.py` parses, type-checks, normalises and renders rules.
- `lint/questions.py` holds every question and threshold.
- `lint/pipeline.py` builds each request and holds the decision table.
- `lint/run.py` runs the pipeline and the single question live and scores them.
- `lint/controls.py` runs the two controls.
- `bench/dev/` is the one tuning model. `bench/heldout/` is the held-out benchmark.
- `results/` has the run summaries, and for run 1 and the controls the exact
  payload and answers of every request, so any result can be rerun.

From `experiments/model-linting`:

```sh
uv run --locked python -m lint.bench bench/heldout/*.toml        # parse and code checks only
uv run --locked python -m lint.run bench/heldout/*.toml --baseline --out results/run
uv run --locked python -m lint.controls bench/heldout/*.toml
```

`TYPESAFE_API_KEY` must be set. The client requests `jev-preview`; every result records the version that answered. All runs so far were answered by `jev-1.16.0`.
