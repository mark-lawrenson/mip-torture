# Optimisation model linting with Jev

**One Jev question per rule catches documentation and code that disagree, on real
models as well as synthetic ones.** The question asks whether a rule's code correctly
implements its documentation. On 26 real open-source models (PuLP, OR-Tools, JuMP,
python-mip, Pyomo) with 102 injected bugs, it caught 87 bugs with 3 false alarms
among 26 tricky valid rewrites (precision 0.97, recall 0.85). On the untouched models
it flagged 14 to 17 of 109 rules, and 3 or 4 of those flags are genuine existing
mismatches, such as a tutorial that says "maximise happiness" above a model that
minimises. The decomposed pipeline adds little as a detector, but names the right
kind of bug for 72 of the 84 bugs the gate catches, so it works as the explanation.
Each rule costs about 780 input tokens and 50 ms.

## Real models

`bench/real/` holds 109 rules from 26 open-source models at pinned commits:
8 from PuLP and OR-Tools samples, 9 from JuMP tutorials, 9 from python-mip and Pyomo
examples. Each rule keeps its verbatim code and the developer's own documentation
exactly as written: an adjacent comment (37 rules), tutorial prose (56), a LaTeX
line (7), only the constraint's name (9). The gate sees the file's own header and
verbatim declarations, the documentation, and the code. Separate agents transcribed
the models and injected the bugs; neither saw the questions, thresholds or results.
All answers came from `jev-preview`, served as `jev-1.16.0`. Each file records its
source repository, commit, path and licence (MIT, Apache-2.0, MPL-2.0, EPL-2.0,
BSD-3-Clause, and CC-BY-SA-4.0 for JuMP's power systems tutorial).

### Untouched models: 4 genuine mismatches, about 11 false alarms

The untouched run flagged 17 of 109 rules; a second run on the same rules flagged 14,
with 5 decisions changing near 0.5. [`results/real-untouched/triage.md`](results/real-untouched/triage.md)
checks every flag by hand:

- **Genuine mismatches (4):** PuLP's wedding tutorial says "maximise the total
  happiness" but the model minimises a spread; python-mip's bandwidth docs say
  "the number of different channels used" but the code minimises the highest
  channel; the JuMP unit commitment objective adds fixed costs its prose never
  mentions; python-mip's same-node spacing docs and code differ by one channel.
- **Convention or coverage (2):** channels numbered from 0 in code and 1 in the
  LaTeX; a JuMP mass balance built only for rows present in a joined table.
- **False alarms (11):** prose fragments and one sentence shared by four rules,
  Pyomo's tuple constraint form with only a name, and the correct half of a
  two-sided rule.

How a rule is documented decides most of this:

| Documentation | Rules | Untouched flags | Bugs caught |
|---|---|---|---|
| Code comment | 37 | 1 | 32 of 34 |
| Tutorial prose | 56 | 9 to 10 | 48 of 55 |
| LaTeX line | 7 | 2 to 3 | 5 of 6 |
| Name only | 9 | 2 to 3 | 2 of 7 |

### Injected bugs: close to the synthetic benchmark, weaker on bare names

| Benchmark | Gate precision | Gate recall | Explanation names the bug kind |
|---|---|---|---|
| Synthetic held-out (formula and glossary) | 0.98 | 0.98 | 40 of 51 caught |
| Real models, injected cases only | 0.97 | 0.85 | 72 of 84 caught |
| Real models, all rules, genuine mismatches counted as correct | 0.87 | 0.85 | |

- **Recall by kind:** all wrong-bound, missing-index and objective-term bugs; 16 of 20
  equality mismatches; 7 of 10 off-by-one; 4 of 6 wrong-index.
- **Misses** cluster where the documentation cannot show the bug: name-only Pyomo
  rules (5 of 7 missed), prose that documents several rules at once, and the
  bandwidth case where the LaTeX itself writes `c·x`, so the injected `c*x` looks right.
- **All 3 false alarms on valid rewrites** sit on rules whose original was already
  flagged, so they come from the documentation, not the rewrite.
- **Code against transcription:** on the 223 transcribed items, the question on
  the verbatim code (0.84 precision, 0.87 recall) and the question on the clean
  formula and glossary (0.86, 0.91) perform about the same. Transcription is not
  needed for the gate.
- **The pipeline alone** reaches 0.67 precision at 0.86 recall, as on the synthetic set.
- **Cost:** $0.0039 for 237 gate questions at the current rate; p50 latency 48 ms.

## Held-out synthetic result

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

## Limits of these tests

- **Agents wrote the bugs.** Synthetic items came from one agent and the real-model
  bugs from another. Real bugs from version history would be a stronger test.
- **One author wrote all 135 synthetic items.** The bugs are realistic in form, but they come
  from one agent's idea of a subtle bug. Rules from real model files, with their
  real comments, would be a stronger test.
- **Descriptions are precise.** Each was written so that a careful reader could judge
  the formula from it. The real models show the cost: name-only
  and shared prose documentation produce most misses and false alarms.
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
- `lint/real.py` runs the gate, the formula question and the pipeline on real models.
- `bench/dev/` is the one tuning model. `bench/heldout/` is the synthetic held-out
  benchmark. `bench/real/` holds the real models with their injected cases.
- `results/` has the run summaries, and for run 1 and the controls the exact
  payload and answers of every request, so any result can be rerun.

From `experiments/model-linting`:

```sh
uv run --locked python -m lint.bench bench/heldout/*.toml        # parse and code checks only
uv run --locked python -m lint.run bench/heldout/*.toml --baseline --out results/run
uv run --locked python -m lint.controls bench/heldout/*.toml
uv run --locked python -m lint.real bench/real/*.toml --out results/real-run
```

`TYPESAFE_API_KEY` must be set. The client requests `jev-preview`; every result records the version that answered. All runs so far were answered by `jev-1.16.0`.
