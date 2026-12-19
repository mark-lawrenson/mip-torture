# Semantic LNS: can job descriptions pick a useful swap?

Jev recognized trades, but adding it to a cost-aware repair did not establish a gain over code alone. Keep this outside the solver. Standard `mip-torture` runs deliberately hide names.

## Travel costs changed the verdict

Mean objective across 200 synthetic schedules, lower is better. All rules started at 262.75. All 10,800 HiGHS repairs agreed with enumeration.

| Selection rule | After one repair | After six |
| --- | ---: | ---: |
| Closest duration | 256.95 | 235.180 |
| Shuffled Jev | 255.15 | 232.655 |
| Random | 255.31 | 230.095 |
| Shared trade row | 249.69 | 217.410 |
| Jev | 248.23 | 215.490 |
| Travel saving | 235.305 | 204.750 |
| Shared row + travel | 236.31 | 203.555 |
| Shuffled Jev + travel | 236.79 | 203.310 |
| Jev + travel | 235.61 | 202.900 |

Jev alone beat shared rows by 1.92 points (approximate 95% interval 0.76 to 3.08), but lost to travel by 10.74. With travel, Jev's advantage over shared rows was 0.655 (−0.42 to 1.73), and over shuffled labels 0.410 (−0.98 to 1.80). The latter reversed from +1.32 on seeds 0–99 to −0.50 on 100–199. The extra ranking variation could explain the hybrid result.

Intervals use 1.96 standard errors of paired final differences across schedules. They are exploratory, without multiple-comparison correction. All schedules reuse one vocabulary and one set of probabilities. This measures solution quality at equal repair counts, neither time to solution nor a `speedup` verdict.

## One move, offline by default

```sh
uv run --with highspy==1.16.1 --with typesafe-sdk==0.7.6 python experiments/semantic-lns/demo.py
uv run --with highspy==1.16.1 --with typesafe-sdk==0.7.6 python -m unittest discover -s experiments/semantic-lns
```

Two crews have three jobs each. The north crew has a storefront pane to replace. Code shortlists jobs on the opposite crew. Jev gets one independent yes/no question per candidate about the primary trade. Several jobs could match, so a forced choice would lose information. Code picks the highest probability above 0.7, breaking ties by column order. Otherwise it keeps the incumbent. A failed request raises an error.

HiGHS fixes the other four binaries and reoptimizes the two assignments and continuous overtime. Code checks the schedule and accepts only a cheaper one. The last output line runs every partner separately from the same start for comparison.

| Partner | Travel if swapped | Overtime charge | Best cost including staying put |
| --- | ---: | ---: | ---: |
| Electric shutter | 22 | 30 | 41 |
| Double-glazed skylight | 26 | 0 | 26 |
| Fuse box | 34 | 10 | 41 |

The fixture selects the skylight. **Live Jev abstained**: 0.12 for the shutter, 0.59 for the skylight and 0.03 for the fuse box. It ranked the useful match first but missed the threshold. Matching duration alone also wins. `--live` sends the four synthetic descriptions and question wording using `TYPESAFE_API_KEY`. No costs or solver state go to TypeSafe.

## A fixed repair budget tests the ranking

The larger screen uses the same Noul wording on 24 new jobs. It ranks candidates without a cutoff because every method gets six repairs, even when the best match is uncertain. The live `jev-1.16.0` matrix took 24 sequential requests, 46,896 input tokens and 1.38 seconds of client calls. Of 72 top-three slots, 71 held a job from the anchor's trade. A strict 0.7 cutoff kept 57 of the 72 true pairs and no false ones. These are directed pairs on one synthetic catalogue.

Replay offline from the repository root with Python 3.11+:

```sh
p=experiments/semantic-lns
uv run --with highspy==1.16.1 --with typesafe-sdk==0.7.6 python -B "$p/screen.py" "$p/jev.jsonl"
```

The screen writes per-seed costs to stdout and summaries to stderr. To collect fresh judgments with permission, run `collect.py NEW.jsonl` in the same environment and capture stdout for exact payloads. The collector resumes by anchor and checks request fingerprints. Replay uses the same check. API errors stop collection.

Each schedule assigns 12 jobs per crew, starting with two jobs per trade per crew. Travel costs are independent integers from 1 to 20 per job and crew. Durations range from 1 to 4 hours. Add 2 per hour of difference between crew totals and 12 per job above a crew's two-job allocation in each trade. The model exposes trade membership in constraint rows. This is a deliberately strong control: a solver can recover the groups without language.

Seeds 0–199 vary schedules, travel, hours, label permutations and anchor orders. Every rule sees the same start and six anchor draws per seed. Each frees the anchor, two other jobs on its crew and three on the other crew. HiGHS minimizes over these six assignments and continuous penalties. Enumeration of all 20 choices checks every repair. Only strict improvements survive.

Shared-row similarity is 1 for the same trade and 0 otherwise. Jev uses the directed probability. Shuffling permutes both axes together once per schedule. Hybrid rules add the travel saving from moving a job to 12 times its similarity, using the model's penalty. The seeded order breaks ties. The duration rule ranks by absolute hour difference.

## Where the semantic signal runs out

I sampled original files from the pinned manifests, before any harness rewrite. `lectsched-4-obj` and `gasprod1-1` use `C0000000` / `R0000000`; `drayage-25-23` uses `x0` / `c0`; `pypsa-de-elec-uc-2-8h` has integer `x32874` in `c0`. `rentacar` has codes like `A###E2`. None of these examples tells a person which jobs use the same trade. Even meaningful names can disappear in `import.rs` and the random renaming in `transform.rs`. Bounds, integrality, coefficients and row incidence still support a structural baseline.

## When to reopen

Reopen on independently sourced descriptions with overlapping qualifications, where no single row gives the trade. Keep the mapping from job to original assignment columns at model creation. Use shared eligibility and shift rows to shortlist jobs; expand each selected job to **all** its crew alternatives. Precompute and freeze Jev judgments outside the sandbox. Without descriptions, use the structural baseline. Never give a worker network access or expose the bank.

Compare equal-sized repairs from identical incumbents against random, shared-row, duration-matched and shuffled-description groups. Hold out entire schedules. Count improvements and objective gain at equal node budgets, then compare time to the same target including cold API cost and cached reuse separately. Stop if the best code-only rule matches Jev or shuffling preserves the gain.

Only then try an opt-in sibling to `RINS` in `highs/mip/HighsPrimalHeuristics.cpp`. Map surviving columns through `postSolveStack.getOrigColIndex`, skip eliminated or ambiguous groups, and rebuild after restarts. Fix other integers to a compatible incumbent in copied local bounds. Reuse `solveSubMip` and its `trySolution` path. A repair supplies a point only, never a global bound. Keep standard correctness gates and `speedup` separate from this named-input experiment.
