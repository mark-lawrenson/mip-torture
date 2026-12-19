"""Summarize compare.py output: per regression and arm, seeds caught and median time to first failure.

A run with no failure is censored at the budget; the median counts it as the budget.
The paired column counts seeds where the directed arm failed first, the other arm first, or tied
within 0.5 s.
"""

import json
import statistics
import sys

BUDGET_SLACK = 0.5


def main(path, budget):
    runs = [json.loads(line) for line in open(path)]
    by = {}
    for run in runs:
        by.setdefault(run["regression"], {}).setdefault(run["arm"], {})[run["seed"]] = run
    print("| Regression | Caught, undirected | Caught, directed | Median s, undirected | Median s, directed | Directed first / undirected first / tie |")
    print("| --- | --- | --- | --- | --- | --- |")
    for name, arms in by.items():
        seeds = sorted(set(arms["undirected"]) & set(arms["directed"]))
        time = {arm: [arms[arm][s]["first"]["seconds"] if arms[arm][s]["first"] else float(budget) for s in seeds]
                for arm in ("undirected", "directed")}
        caught = {arm: sum(arms[arm][s]["first"] is not None for s in seeds) for arm in time}
        wins = [0, 0, 0]
        for u, d in zip(time["undirected"], time["directed"]):
            wins[2 if abs(u - d) <= BUDGET_SLACK else 0 if d < u else 1] += 1
        print(f"| {name} | {caught['undirected']}/{len(seeds)} | {caught['directed']}/{len(seeds)} | "
              f"{statistics.median(time['undirected']):.1f} | {statistics.median(time['directed']):.1f} | "
              f"{wins[0]} / {wins[1]} / {wins[2]} |")


if __name__ == "__main__":
    main(sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 20)
