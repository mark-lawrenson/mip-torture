"""Paired dispatch LNS screen. No API calls. Lower cost is better."""

import json
import sys
from itertools import combinations
from pathlib import Path
from random import Random
from statistics import mean, stdev

import highspy
from collect import JOBS, load

INDICES = range(len(JOBS))
TRADES = [frozenset(range(i, i + 4)) for i in INDICES[::4]]
RULES = (
    "random",
    "duration",
    "shared",
    "shuffled",
    "jev",
    "travel",
    "shuffled+travel",
    "shared+travel",
    "jev+travel",
)


class Schedule:
    def __init__(self, seed):
        rng = Random(seed)
        self.start = frozenset(
            j for group in TRADES for j in rng.sample(sorted(group), 2)
        )
        self.hours = [rng.randint(1, 4) for _ in INDICES]
        self.north = [rng.randint(1, 20) for _ in INDICES]
        self.south = [rng.randint(1, 20) for _ in INDICES]
        self.shuffle = rng.sample(INDICES, len(JOBS))
        self.orders = [rng.sample(INDICES, len(JOBS)) for _ in range(6)]

    def cost(self, plan):
        travel = sum(self.north[j] if j in plan else self.south[j] for j in INDICES)
        imbalance = 2 * sum(self.hours[j] for j in plan) - sum(self.hours)
        excess = sum(abs(len(plan & group) - 2) for group in TRADES)
        return travel + 2 * abs(imbalance) + 12 * excess

    def select(self, plan, order, scores, rule):
        anchor = order[0]
        group = TRADES[anchor // 4]

        def priority(j):
            saving = (
                self.north[j] - self.south[j]
                if j in plan
                else self.south[j] - self.north[j]
            )
            if rule == "duration":
                return -abs(self.hours[j] - self.hours[anchor])
            if rule.startswith("shuffled"):
                similarity = scores[self.shuffle[anchor]][self.shuffle[j]]
            elif rule.startswith("shared"):
                similarity = int(j in group)
            elif rule.startswith("jev"):
                similarity = scores[anchor][j]
            else:
                similarity = 0
            return 12 * similarity + (saving if rule.endswith("travel") else 0)

        ranked = sorted(order[1:], key=priority, reverse=True)
        same = [j for j in ranked if (j in plan) == (anchor in plan)]
        other = [j for j in ranked if (j in plan) != (anchor in plan)]
        return [anchor] + same[:2] + other[:3]

    def repair(self, plan, free):
        # Substitute fixed jobs rather than rebuilding all 24 binary columns.
        fixed = plan.difference(free)
        solver = highspy.Highs()
        solver.silent()
        solver.setOptionValue("threads", 1)
        x = {j: solver.addBinary() for j in free}
        solver.addConstr(sum(x.values()) == 3)
        hours = sum(self.hours[j] for j in fixed) + sum(
            self.hours[j] * x[j] for j in free
        )
        imbalance = solver.addVariable(lb=0)
        solver.addConstr(imbalance >= 2 * hours - sum(self.hours))
        solver.addConstr(imbalance >= sum(self.hours) - 2 * hours)
        objective = (
            sum((self.north[j] - self.south[j]) * x[j] for j in free) + 2 * imbalance
        )
        for group in TRADES:
            if group.isdisjoint(free):
                continue
            count = len(group & fixed) + sum(x[j] for j in free if j in group)
            excess = solver.addVariable(lb=0)
            solver.addConstr(excess >= count - 2)
            solver.addConstr(excess >= 2 - count)
            objective += 12 * excess
        solver.minimize(objective)
        if solver.getModelStatus() != highspy.HighsModelStatus.kOptimal:
            raise RuntimeError(solver.modelStatusToString(solver.getModelStatus()))
        result = fixed.union(j for j in free if solver.val(x[j]) > 0.5)
        best = min(self.cost(fixed.union(triple)) for triple in combinations(free, 3))
        if len(result) != 12 or self.cost(result) != best:
            raise ValueError("HiGHS disagrees with exhaustive repair")
        return result if best < self.cost(plan) else plan

    def run(self, scores, rule):
        plan = self.start
        costs = [self.cost(plan)]
        for order in self.orders:
            plan = self.repair(plan, self.select(plan, order, scores, rule))
            costs.append(self.cost(plan))
        return costs


def report(rows):
    for rule in RULES:
        print(
            rule,
            [mean(row[rule][i] for row in rows) for i in range(7)],
            file=sys.stderr,
        )
    for semantic, control in (
        ("jev", "shuffled"),
        ("jev", "shared"),
        ("jev", "travel"),
        ("jev+travel", "shuffled+travel"),
        ("jev+travel", "travel"),
        ("jev+travel", "shared+travel"),
    ):
        delta = [row[semantic][-1] - row[control][-1] for row in rows]
        radius = 1.96 * stdev(delta) / len(rows) ** 0.5
        print(
            f"{semantic} minus {control}: {mean(delta):.3f} +/- {radius:.3f}",
            file=sys.stderr,
        )


if __name__ == "__main__":
    scores = load(Path(sys.argv[1]))
    if len(scores) != len(JOBS):
        raise ValueError("Incomplete response matrix")
    rows = []
    for seed in range(200):
        schedule = Schedule(seed)
        row = {rule: schedule.run(scores, rule) for rule in RULES}
        rows.append(row)
        print(json.dumps({"seed": seed, **row}), flush=True)
    report(rows)
