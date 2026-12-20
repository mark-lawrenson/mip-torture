# Jev 1.14.0 against jev-preview (1.16.0)

Of the five completed Jev experiments, only BBO objective surrogacy ran on
`jev-1.14.0`. The other four already pinned `jev-1.16.0`, the model that
`jev-preview` serves today, so switching changes nothing for them. On
BBO, `jev-preview` cut tail latency by more than half, but it did not
improve search: ranking by Jev got worse on `bread`, `family_hidden` and
`misled`, and the one HiGHS gain is a single tie-break.

## Which model each experiment ran on

| Experiment | Branch | Model it ran on | Evidence | Rerun on jev-preview? |
| --- | --- | --- | --- | --- |
| `mip-torture prior` | `experiments/prior` | `jev-1.16.0` | `prior.py` pins `MODEL = "jev-1.16.0"` | No: same model |
| `mip-torture explain` | `experiments/explain` | `jev-1.16.0` | `map_effects.py` sends `model='jev-1.16.0'`; README says so | No: same model |
| BBO objective surrogacy | `experiments/bbo-surrogate` | `jev-1.14.0` | all 5,721 logged calls: `jev-latest` → `response.model` `jev-1.14.0` | **Yes** |
| Semantic LNS | `experiment/semantic-lns` | `jev-1.16.0` | `demo.py` pins `MODEL = "jev-1.16.0"`; README says so | No: same model |
| Jev algorithm selection | `experiment/jev-batch-selection` | `jev-1.16.0` | `selector.py` sends `"model": "jev-1.16.0"` | No: same model |

`jev-preview` returned `response.model` = `jev-1.16.0` on all 5,697 calls of
the rerun (20 December 2026). The four pinned branches did not log
`response.model`, so their model is what they requested.

## BBO surrogacy: before and after

Same code, same candidates, same seeds and the committed HiGHS timings; only
`JEV_MODEL=jev-preview`. No call failed in either run. Regret is mean of 30
trials (lower is better; 1 = a median candidate), standard error in brackets.

| Measure | jev-1.14.0 | jev-preview | Changed? |
| --- | ---: | ---: | --- |
| Latency per request, premise, median / p95 | 57 / 209 ms | 48 / 85 ms | Better tail |
| Latency per request, bbo, median / p95 | 44 / 151 ms | 48 / 95 ms | Better tail |
| Input tokens, premise + bbo | 3.67 M | 3.65 M | Same |
| Failed calls | 0 | 0 | Same |
| `bread`, `jev_rank` regret@5 | 0.02 (0.01) | 0.24 (0.02) | **Worse** |
| `bread`, `jev_rank` top-1% found | 100% | 83% | **Worse** |
| `family_hidden`, `jev_rank` regret@5 | 0.02 (0.01) | 0.10 (0.02) | **Worse** |
| `family_hidden3`, `jev_rank` regret@5 | 0.11 (0.03) | 0.25 (0.05) | Worse |
| `misled`, `jev_rank` regret@25 | 0.59 (0.01) | 0.69 (0.02) | **Worse** (failure case deepens) |
| `misled`, `jev_warm_rf` regret@25 | 0.14 (0.03) | 0.10 (0.03) | Same within noise |
| `highs`, `jev_rank` regret@5 | 0.71 | 0.30 | One ordering, see below |
| `highs`, `jev_filter_rf` top-1% found | 0% | 100% | One ordering, see below |
| `family`, `sales`, `abstract`, all Jev methods | 0.00–0.03 | 0.00–0.02 | Same |

Every HiGHS trial ranks the same 121 settings, so its 30 trials are one Jev
order with tie-breaks (standard error 0). Its jumps are one outcome. They
are not 30 wins, and `highs` regret@25 for `jev_rank` still trails random
search (0.27 against 0.18).

The two failure cases of the original write-up stand on 1.16.0: with a
misleading brief, ranking by Jev never found a top-1% candidate (0% → 0%),
and on HiGHS settings Jev's order is still worse than random by 25
evaluations.

Premise metrics (single runs; repeat ρ on 1.16.0 is 0.94 to 0.98, so moves
under about 0.05 are noise):

| Domain | Validity ρ, Score | Validity ρ, decomposed | Pair accuracy | Cyclic triads | Edits moving the Score right |
| --- | --- | --- | --- | --- | --- |
| `family` | 0.79 → 0.83 | 0.84 → 0.77 | 80% → 90% | 2 → 3 | 79% → 77% |
| `sales` | 0.71 → 0.71 | 0.93 → 0.89 | 80% → 82% | 1 → 6 | **74% → 38%** (Score flat on 68% of edits) |
| `bread` | 0.62 → 0.57 | 0.72 → 0.68 | 83% → 85% | 7 → 10 | 90% → 80% |
| `abstract` | **0.69 → 0.43** | 0.11 → 0.12 | 60% → 66% | 17 → 11 | 80% → 50% |
| `highs` | 0.33 → 0.36 | 0.39 → 0.44 | 67% → 66% | 1 → 2 | 3 edits → 5, not comparable |

## Cost

5,697 TypeSafe requests, 3.65 million input tokens, $0.153. 1,815 BBO
answers that premise had already fetched for the same requests came from
the cache. The TypeSafe limit was not reached.

## Reproduce

```sh
cd experiments/bbo-surrogate
export JEV_MODEL=jev-preview JEV_LOG=runs-preview/calls.jsonl
uv run --locked python premise.py family sales bread abstract highs --out runs-preview/premise.jsonl
uv run --locked python bbo.py family family_hidden family_hidden3 misled sales bread abstract highs --out runs-preview/bbo.jsonl
gzip -9 runs-preview/calls.jsonl
uv run --locked python compare.py   # every metric, before and after, from the logs
```
