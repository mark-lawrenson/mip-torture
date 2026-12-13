# Solver experiments

Search before repeating a trial: `git grep -inE 'clique|stuffing|rejected' -- experiments`.
Record losses and inconclusive trials alongside wins. The [TransitionZero screen](transition-zero.md)
lists ideas still waiting for a measurement.

| Decision | Change and hypothesis | Evidence and next step |
| --- | --- | --- |
| Accepted | `335ca35` → `e6a8d86`: reuse dual workspace, streamline infeasibility and cut checks, pair dense row pricing to reduce cost per iteration. | 188,371 correctness cases, no skips. Long ratios 0.9596 and 0.9699, seeds 14480351874079429821 and 38471. The first three changes alone did not repeat. No historical work counters. [Intervals and controls](../README.md#results-so-far). |
| Rejected | Mechanical: cheaper clique lookup should preserve the tree. | Same search on originals, but 1.4–1.7× slower on rewritten neighbours of one model. Check neighbours before repeating. [Source](../README.md#results-so-far). |
| Rejected | Algorithmic: change branching or heuristic budgets to reduce tree size. | Gains stayed within random-seed variation. No archived node counts. [Source](../README.md#results-so-far). |
| Deferred | Mechanical: [TZ #38](transition-zero.md#38-hash-powers) precomputes hash powers during presolve. | Estimated saving: 0.093% of MIP solve CPU. Three LPs account for 70% of the Netlib opportunity. Check other LP families first. |
| Deferred | Mechanical: [TZ #9](transition-zero.md#9-serial-hipo-scratch) reuses HiPO scratch buffers. | Allocation took 0.25% of Netlib and 0.27% of PyPSA solve time. Require a passing LP gate and fresh evidence of higher setup costs. |
| Deferred | Mechanical: [TZ #49](transition-zero.md) avoids rescanning unchanged singleton columns. | Identical reduced models on 63 inputs, but only 0.039% of MIP presolve CPU in the target. Profile larger LPs before a timed trial. |
| Control | Change only HiGHS `random_seed` from 0 to 1 on 1.16.1. | `bench bench --diagnostics --seed 38471 --jobs 1 --cases 500`: 76/500 simplex counts, 5/497 node counts and 54/500 answers changed. No speed claim. |

## Recording a trial

Before running, name the owner, prediction and cheapest reason to stop. Profile
how often the target occurs and its share of solve time. Even removing a loop
that costs 0.04% cannot alone save 1% on the same work. Record early stops too.

- Mechanical: same work, less time. Investigate changed counts or answers on
  rewritten inputs. Matching counts can hide different trees or timing noise.
- Algorithmic: predict which counters should move, in which direction and on
  which families. Check whether the effect exceeds variation from changing only
  the baseline solver seed on the same inputs. The control above is one example.
- Numerical: different arithmetic or stopping behaviour. Check residuals, status,
  bounds and exact witnesses first. A matching iteration count cannot clear it.

Use fixed harness seeds for `bench --diagnostics`. [Samples](benchmarks.md) and
diagnostics are screens only. Keep their logs separate from formal runs. Report
`changed/compared` for each measure. Missing means unknown, never zero.

Add a row here and link details: both solver revisions, build options, harness
revision, battery, jobs, harness and solver seeds, failures, skips, outside pairs,
rounds, ratios and intervals. Record the decision, why and when to revisit it.

```sh
jq -c 'select(.event == "comparison" or .event == "bench" or .event == "summary") | del(.by_family)' diagnostic.jsonl formal.jsonl
```

Keep all correctness checks and existing `speedup` thresholds. Time uninstrumented
builds on fresh paired perturbations. Report MIP, simplex and HiPO verdicts
separately. Reserve holdout families for frozen builds, log even failed access
and replace exposed families before claiming independent evidence again.

## Proposed pilot: stage confirmation for seven new MIP stacks

Change scheduling only. Before the primary run, freeze the candidate, current
fork baseline and two distinct fresh harness seeds. Run the usual self-control
and full `speedup`. Only after a primary pass, independently rebuild both on a
fresh machine, repeat the control and run full `speedup` with the second seed.
Require both passes. Never retry a miss with new seeds.

Record machine-hours by stage including failed attempts, and each winner's wait
from primary pass to confirmation. Aim to avoid at least two repeats with no
single-pass approvals. Of stacks 3–9, three missed on the primary (3, 5, 9).
Stack 7 passed the primary but missed on confirmation.
