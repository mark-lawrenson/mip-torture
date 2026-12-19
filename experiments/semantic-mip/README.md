# Semantic MIP fuzzing

Use a HiGHS edit to focus an **extra** run. Keep `light`, `wide` and the acceptance gates unchanged. Jev reads one focused C++ diff, never a generated problem or a solver answer. Four independent Nouls let the same edit touch several mechanisms or none. Code takes the union of families for answers above 0.7. Lower and uncertain answers add nothing. An empty union gives ordinary `light`; missing answers or API errors stop planning.

| Edit | What the generators exercise | Example to label before a live trial |
| --- | --- | --- |
| Infinite bounds | Mixed columns with missing bounds, including proven optima and unbounded rays | `cf31fceb1` guards implied cuts. Nearby rounding code is unchanged. |
| Integer bound rounding | Fractional bounds on integer columns and near-integer row sides | `4fc76ccdc` rounds before forming a cut. |
| Row feasibility | Small infeasibilities and large coefficients | Synthetic change from 1e-6 to 1e-3 |
| Incumbent cutoff | Integer solutions separated from the LP bound | `ba29f9316` handles an off-grid incumbent. |
| No match | All families | `d1febfb56` checks time limits in feasibility heuristics. |

These are hypotheses about exposure. For example, `cycle-cutoff` is infeasible, so it cannot supply an incumbent. Even the selected families need not trigger a restart. The Rust harness still owns generation, rewrites, certificates, shrinking, verdicts and replay.

## Run offline from the repository root

```sh
work=$(mktemp -d -p out)
git -C ../repos/HiGHS show --format= -U6 cf31fceb1 -- highs/mip > "$work/change.diff"
echo '{"infinite_bound":0.9,"integer_rounding":0.5,"row_feasibility":0.1,"objective_cutoff":0.1}' > "$work/mock.json"
uv run --with typesafe-sdk==0.7.6 python experiments/semantic-mip/plan.py \
  "$work/change.diff" "$work/plan" --answers "$work/mock.json"
target/release/mip-torture run "$work/plan/focused.toml" --seed 17 --jobs 1 --seconds 4 --bank "$work/bank"
uv run --with typesafe-sdk==0.7.6 python -m unittest discover -s experiments/semantic-mip
```

Create `out` first if needed. Without `MT_CANDIDATE` this checks upstream, regardless of the diff. Set it to the matching worker to test a fork. Use separate banks for comparisons so replay cannot reveal the other run's failures.

Omit `--answers` for a request preview only. Review `request.json` for private code and comments. Only after approval of data and budget, use `--live` with a fresh output directory and `TYPESAFE_API_KEY`. It sends one request without retries. Replay `answers.json` with `--answers` to regenerate the battery offline.

## What would justify using it?

First check the five labels above individually. Then freeze the questions and use unseen regressions, including edits without explanatory comments. Compare focused runs against ordinary `light` and a filename-only rule on the same broken builds, paired seeds, jobs and time budgets. Count distinct regressions reproduced and time to first confirmed failure, including planning time. Replay on the fixed builds. Repeated findings of one fault count once.

Offline smoke test, seed 17: the infinite-bound example settled 1,141 upstream cases without failure. With synthetic row-feasibility answers and `saboteur-loose-tolerance` substituted for `candidate-fast`, both focused and ordinary runs caught `wrong.infeasible-point`. The focused run shrank one to one row and one column with a 1e-4 violation. This checks the wiring only. Neither Jev's accuracy nor an advantage over ordinary fuzzing has been measured.
