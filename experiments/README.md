# Solver experiments

Search before repeating a trial: `git grep -inE 'clique|stuffing|rejected' -- experiments`.
Record losses and inconclusive trials alongside wins. The [TransitionZero screen](transition-zero.md)
lists ideas still waiting for a measurement.

| Decision | Change and hypothesis | Evidence and next step |
| --- | --- | --- |
| Accepted | `335ca35` → `e6a8d86`: reuse dual workspace, streamline infeasibility and cut checks, pair dense row pricing to reduce cost per iteration. | 188,371 correctness cases, no skips. Long ratios 0.9596 and 0.9699, seeds 14480351874079429821 and 38471. The first three changes alone did not repeat. No historical work counters. [Intervals and controls](../README.md#results-so-far). |
| Rejected | Mechanical: cheaper clique lookup should preserve the tree. | Same search on originals, but 1.4–1.7× slower on rewritten neighbours of one model. Check neighbours before repeating. [Source](../README.md#results-so-far). |
| Rejected | Algorithmic: change branching or heuristic budgets to reduce tree size. | Gains stayed within random-seed variation. No archived node counts. [Source](../README.md#results-so-far). |
| Deferred | Mechanical: [TZ #49](transition-zero.md) avoids rescanning unchanged singleton columns. | Identical reduced models on 63 inputs, but only 0.039% of MIP presolve CPU in the target. Profile larger LPs before a timed trial. |
| Control | Change only HiGHS `random_seed` from 0 to 1 on 1.16.1. | `bench bench --diagnostics --seed 38471 --jobs 1 --cases 500`: 76/500 simplex counts, 5/497 node counts and 54/500 answers changed. No speed claim. |

## Recording a trial

Start with a cheap rejection test. Profile a representative workload and estimate
how much solve time the change could save. If a loop accounts for 0.04% of the
time, even removing it entirely cannot clear the 1% margin on that workload.
Record that result before moving on. For a change that might alter the search,
use a [random sample](benchmarks.md) to look for changed work or regressions.
Only the full correctness gates and uninstrumented `speedup` decide acceptance.

Add a row here and link a longer note if needed. Include both solver revisions,
harness revision, battery, build options, jobs, seeds, failures and skips. Write
the prediction before running:

- Mechanical: same work, less time. Investigate changed counts or answers.
- Algorithmic: different work. Predict which count or model group should move.
- Numerical: different arithmetic or stopping behaviour. Check residuals, status,
  bounds and exact witnesses first. A matching iteration count cannot clear it.

Keep diagnostic and formal logs separate. Capture the comparison, including
missing observations, intervals, rounds and outside pairs:

```sh
jq -c 'select(.event == "comparison" or .event == "bench" or .event == "summary") | del(.by_family)' diagnostic.jsonl formal.jsonl
```

Record the decision, why it followed, and what would justify another trial.
Log holdout access even if the run failed. An absent measurement is unknown.
