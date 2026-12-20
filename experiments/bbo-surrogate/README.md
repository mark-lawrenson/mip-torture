# Jev as a surrogate objective for black-box search

Jev is a strong ranker whenever a person reading the candidate could judge it: on
offsite plans and bread recipes its ranking alone reaches a near-best candidate in
1 to 5 expensive evaluations, where random search and a numeric surrogate need 25
and still trail. It is only as good as the brief, though. With a misleading brief,
ranking by Jev never found a top-1% candidate, and on HiGHS settings, where its
prior is weak, ranking by it did worse than random search. The safer way to use it
is as extra features for a learned surrogate, which recovers when the prior is
wrong, after a slower start.

Everything here runs from this directory with `uv run --locked python <script>`.
Only `jev.py` calls TypeSafe; it logs every exact request and response to
`runs/calls.jsonl` (committed as `runs/calls.jsonl.gz`) and caches answers by
request. Model: `jev-1.14.0` via `jev-latest`, December 2026.

## Domains

All true objectives were written from the briefs before any Jev call and not
tuned afterwards (`domains.py`).

| Domain | Candidate | True objective |
| --- | --- | --- |
| `family` | offsite plan, 7 categorical attributes (22,400 plans) | utility traced to a brief: 40 parents, two wheelchair users, tight budget, no alcohol focus |
| `sales` | the same plans | the opposite brief: luxury, sun, wine, adventure |
| `family_hidden`, `family_hidden3` | the same plans, family brief | family utility plus unstated tastes, N(0, 1.5) or N(0, 3) per attribute level |
| `misled` | the same plans, family brief | the sales utility: the brief Jev reads is wrong |
| `bread` | sourdough recipe, 5 numbers | squared distance from bakers' norms (72% water, 2% salt, ~4 h proof, 240 °C, bake time coupled to oven) |
| `abstract` | the bread numbers rescaled to x1..x5 in [0, 1] | weighted distance from targets stated in the brief, so Jev has the formula but no meaning |
| `highs` | 8 HiGHS 1.16.1 MIP settings | minus log geometric-mean PAR2 time over 5 MIPLIB models, one thread, 30 s limit (`highs_eval.py`) |

## Phase 1: Jev is repeatable, and its validity depends on the domain

`premise.py`, 40 candidates per domain. Holistic = one Score question with five
levels; decomposed = one Noul per need in the brief, averaged in code (for
HiGHS, one Score per non-default setting). Pairwise = two Nouls in one request,
"is A better" and "is B better", over all 120 pairs of 16 candidates.

| Domain | Repeat rank ρ | Validity ρ, Score | Validity ρ, decomposed | Edits that move the right way (Score / decomposed) | Field-order ρ | Bundled vs isolated ρ | Pair accuracy | Pair ECE | Cyclic triads of 560 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `family` | 0.98 | 0.79 | 0.84 | 79% / 92% of 115 | 0.89 | 0.82 | 80% | 0.12 | 2 |
| `sales` | 0.96 | 0.71 | 0.93 | 74% / 86% of 125 | 0.91 | 0.86 | 80% | 0.07 | 1 |
| `bread` | 0.98 | 0.62 | 0.72 | 90% / 95% of 40 | 0.88 | 0.59 | 83% | 0.14 | 7 |
| `abstract` | 0.98 | 0.69 | 0.11 | 80% / 68% of 40 | 0.88 | 0.81 | 60% | 0.18 | 17 |
| `highs` | 0.99 | 0.33 | 0.39 | 33% / 33% of 3 | 0.98 | 0.85 | 67% | 0.09 | 1 |

What holds up:

- **Repeatability is excellent.** Identical requests never return byte-identical
  answers, but the drift is tiny: rank correlation between repeats is 0.96 to 0.99,
  and the Score moves by 0.01 to 0.05 levels.
- **Decomposed Nouls beat the holistic Score** wherever the brief lists needs
  (validity 0.72 to 0.93 against 0.62 to 0.79), and single-attribute edits move them
  the right way 86 to 95% of the time. This matches the TypeSafe guidance of asking
  for one judgment per question and combining in code.
- **Pairwise answers are almost transitive**: 1 to 7 cyclic triads of 560 on the
  meaningful domains.

Where it breaks:

- **The holistic Score is compressed and ignores the brief's direction.** On the
  same 40 plans the truth under the family and sales briefs correlates at −0.34.
  Jev's decomposed answers flip with it (−0.50), but its holistic Score does not
  (+0.14): it partly rates plans as "nice" regardless of who they are for. Sales
  scores never rose above level 0.56 of 4.
- **Field order and bundling move answers.** Reversing the order of the fields
  gives rank ρ 0.88 to 0.98 against the original; scoring all 40 candidates in one
  request gives ρ 0.59 to 0.86 against isolated requests. Score each candidate in
  its own request.
- **Pairwise Nouls are underconfident and position-biased.** Pairs Jev puts at
  0.6 to 0.8 were right 90% of the time on `family`; pairs at 0.8 to 1.0 were right
  every time. The two orders of a question do not sum to 1 (0.96 to 1.09), and
  which plan is shown first shifts the answer by up to 0.2 (`abstract`). On
  `abstract`, where only the stated numbers matter, pairwise accuracy fell to 60%
  with 17 cyclic triads: Jev compares numbers poorly, as its jaggedness page says.
- **Strong stochastic transitivity fails often** (22 to 41% of chains): the
  probabilities are ordinal, not magnitudes.

## Phase 2: as a prior it accelerates search, until the prior is wrong

`bbo.py`: 30 trials per domain, each a random pool of 200 from 600 candidates
and a budget of 25 expensive evaluations. Regret is the gap from the pool's best,
divided by the gap from best to median (1 = no better than a median candidate).
Jev scores every pool candidate once, in its own request with all questions.

Regret after 5 evaluations (mean of 30 trials; lower is better, 1 = median candidate):

| Domain | `random` | `rf` | `jev_rank` | `jev_rank_dec` | `jev_warm_rf` | `jev_filter_rf` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `family` | 0.51 | 0.51 | **0.00** | 0.00 | 0.00 | 0.00 |
| `sales` | 0.63 | 0.63 | **0.02** | 0.03 | 0.03 | 0.03 |
| `bread` | 0.44 | 0.44 | 0.02 | **0.01** | **0.01** | **0.01** |
| `abstract` | 0.41 | 0.41 | **0.00** | 0.01 | 0.01 | 0.01 |
| `family_hidden` | 0.59 | 0.59 | **0.02** | 0.08 | 0.08 | 0.08 |
| `family_hidden3` | 0.63 | 0.63 | **0.11** | 0.20 | 0.20 | 0.20 |
| `misled` | **0.63** | **0.63** | 1.00 | 1.11 | 1.11 | 1.11 |
| `highs` | **0.47** | **0.47** | 0.71 | 0.50 | 0.50 | 0.50 |

Regret after 25 evaluations (mean of 30 trials; lower is better, 1 = median candidate):

| Domain | `random` | `rf` | `jev_rank` | `jev_rank_dec` | `jev_warm_rf` | `jev_filter_rf` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `family` | 0.21 | 0.12 | **0.00** | **0.00** | **0.00** | **0.00** |
| `sales` | 0.35 | 0.14 | **0.00** | **0.00** | 0.00 | 0.00 |
| `bread` | 0.23 | 0.07 | **0.00** | **0.00** | **0.00** | **0.00** |
| `abstract` | 0.22 | 0.05 | **0.00** | **0.00** | **0.00** | **0.00** |
| `family_hidden` | 0.29 | 0.11 | 0.01 | 0.01 | **0.01** | 0.01 |
| `family_hidden3` | 0.27 | 0.09 | 0.06 | 0.07 | **0.03** | 0.05 |
| `misled` | 0.35 | **0.14** | 0.59 | 0.67 | 0.14 | 0.54 |
| `highs` | 0.18 | 0.09 | 0.30 | 0.30 | **0.05** | 0.27 |

Trials that found a top-1% candidate within 25 evaluations:

| Domain | `random` | `rf` | `jev_rank` | `jev_rank_dec` | `jev_warm_rf` | `jev_filter_rf` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `family` | 27% | 43% | 97% | 97% | 97% | 100% |
| `sales` | 23% | 60% | 100% | 100% | 97% | 100% |
| `bread` | 10% | 73% | 100% | 100% | 100% | 100% |
| `abstract` | 10% | 63% | 100% | 100% | 100% | 100% |
| `family_hidden` | 23% | 67% | 97% | 97% | 93% | 93% |
| `family_hidden3` | 17% | 77% | 57% | 50% | 80% | 57% |
| `misled` | 23% | 60% | 0% | 0% | 67% | 0% |
| `highs` | 17% | 67% | 0% | 0% | 77% | 0% |

Jev's cost per 200-candidate pool: 570 to 675 input tokens per candidate,
$0.005 for the whole pool, 40 to 58 ms median latency per request (p95 under
0.18 s), all requests in parallel. Against any objective that takes seconds,
that is free.

- When the objective is what the brief says (`family`, `sales`, `bread`, and even
  `abstract`), **ranking by Jev alone is the best method**: regret 0 to 0.02 after 5
  evaluations against 0.4 to 0.6 for random search and the extra-trees surrogate.
- **Unstated tastes erode the lead but do not reverse it.** With hidden effects as
  large as the stated ones (`family_hidden`), Jev ranking still leads or ties at every budget.
  At twice that size (`family_hidden3`) it leads up to 10 evaluations, and the
  Jev-warm-started forest is best at 25.
- **A wrong brief is a trap for every method that trusts Jev's order.** On `misled`
  ranking by Jev is worse than random at every budget and never finds a top-1%
  candidate; filtering to Jev's top 30% fails the same way. Only `jev_warm_rf`, which
  gives the forest Jev's answers as features, recovers: it trails the plain forest
  after 10 evaluations (0.57 against 0.39) and matches it at 25 (0.14).
- The learned methods add little on top of a good prior within 25 evaluations.

## HiGHS settings: the prior is weak

The objective here is real and clean. Ten settings timed twice rank the same at
ρ 0.95, with a mean difference of 0.03 in log time, against a spread of 0.36
across the 121 settings. The best setting solves the five models 1.6 times
faster than the defaults (geometric mean). Jev's answers repeat just as well
(ρ 0.99), but they track the truth weakly: ρ 0.29 for the Score and 0.28
decomposed over all 121 settings. Its pairwise Nouls mostly say that neither
setting is faster: the two orders of a question sum to 0.30 on average, and 111
of 120 pairs sit between 0.4 and 0.6.

Average effect of each setting on the objective, against Jev's Score (both
centred on the pool mean; positive is faster):

| Setting | True effect | Jev's Score |
| --- | --- | --- |
| presolve off | −0.11 | −0.46 |
| heuristic effort 0 / 0.5 | +0.16 / −0.23 | −0.38 / +0.24 |
| restarts not allowed | −0.13 | 0.00 |
| no strong branching (`mip_pscost_minreliable` 0) | −0.23 | −0.08 |
| symmetry detection off | −0.03 | −0.24 |
| cut separation at root only | −0.10 | −0.11 |

Jev's prior amounts to "defaults on, more effort is better". It weights presolve
four times too heavily, gets heuristic effort backwards (on models solved to
optimality, effort spent on heuristics is lost time), and misses restarts.
Ranking by it is worse than random: no trial found the best setting, and after
25 evaluations its regret is 0.30 against 0.18 for random search. The
warm-started forest again does no harm (0.05 ± 0.02 against 0.09 ± 0.03 for the
plain forest, within noise). Every HiGHS trial uses the same 121 settings, so
the Jev-ordered methods repeat one sequence apart from tie-breaks.

This is a tuning set of five models with 30-second limits: a configuration that
wins here is not a recommendation for HiGHS defaults, and it is outside
`mip-torture speedup`. The single-setting edit test is not meaningful for HiGHS:
only 3 edits of the base candidates were in the pool.

## What this means for using Jev in a search loop

- Use Jev for objectives that a person could judge from the candidate's
  description: plans, layouts, recipes, written content. There, one request per
  candidate (well under a cent per 200 candidates, about 50 ms each) replaces most
  of the expensive evaluations.
- Ask one Noul per need in the brief and combine them in code, rather than one
  holistic Score; score each candidate in its own request, with fields in a fixed
  order.
- Never let Jev's order be the search. Feed its answers to a learned surrogate as
  features (`jev_warm_rf`): when the prior is right, the forest follows it; when it
  is wrong, as on `misled` and HiGHS, the forest learns to ignore it and catches
  up with the plain forest by 25 evaluations. Its warm start still costs early
  on: on `misled` its regret after 5 evaluations is 1.11 against 0.63.
- Treat pairwise Nouls as an order, not a magnitude: average both presentation
  orders, and don't read 0.7 as 70%. They are underconfident where Jev knows the
  domain and collapse to 0.5 where it doesn't.
- Jev is no help where only numbers carry the meaning: on `abstract` its
  decomposed per-setting answers had ρ 0.11 against the truth, and its pairwise
  accuracy was 60%.

## Reproduce

```sh
uv run --locked python highs_eval.py pool /path/to/miplib   # ~40 min on 3 processors; needs the 5 .mps.gz files
uv run --locked python premise.py family sales bread abstract highs
uv run --locked python bbo.py family family_hidden family_hidden3 misled sales bread abstract highs
uv run --locked python highs_noise.py
```

The MIPLIB files come from `https://miplib.zib.de/WebData/instances/<name>.mps.gz`.
`bbo.py` replays from the committed answers in `runs/cache.jsonl.gz` without
calling TypeSafe; `premise.py` always sends fresh requests, since it measures
their repeatability. TypeSafe spend for everything here, including runs that
were superseded: 5,721 requests, 3.67 million input tokens, $0.15.
