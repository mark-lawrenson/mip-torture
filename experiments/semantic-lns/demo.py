"""One destroy/repair move on a synthetic field-service schedule."""

import argparse
import json

import highspy
from typesafe_sdk import Noul, RetryPolicy, TypeSafeClient

# Each job goes to one of two crews. The incumbent sends the first three north.
JOBS = (
    "Replace a cracked storefront pane",
    "Adjust door hinges",
    "Patch drywall",
    "Repair the shop window's electric roller shutter",
    "Fit a double-glazed skylight",
    "Rewire a fuse box",
)
HOURS = (4, 2, 2, 1, 4, 3)
NORTH_COST = (10, 2, 3, 1, 2, 6)
SOUTH_COST = (2, 6, 7, 12, 9, 5)
START = (1, 1, 1, 0, 0, 0)
ANCHOR = 0
PARTNERS = [i for i, north in enumerate(START) if north != START[ANCHOR]]
MODEL = "jev-1.16.0"
THRESHOLD = 0.7


def questions(jobs, partners):
    return {
        f"job_{i}": Noul(
            instructions=f"Is the primary trade for “{jobs[i]}” the same as for `anchor_job`?",
            criteria={
                "true": "A specialist in the anchor job's trade normally does both jobs.",
                "false": "The other job normally needs a different specialist, even on the same site.",
            },
        )
        for i in partners
    }


def judge(live):
    state = {"anchor_job": JOBS[ANCHOR]}
    qs = questions(JOBS, PARTNERS)
    print(
        json.dumps(
            {
                "model": MODEL,
                "state": state,
                "questions": {k: q.model_dump() for k, q in qs.items()},
            }
        ),
        flush=True,
    )
    if not live:
        # Hand-written routing fixture, not a measurement of Jev.
        return {3: 0.5, 4: 0.9, 5: 0.1}
    with TypeSafeClient(retry=RetryPolicy(max_retries=0)) as client:
        reply = client.system_one(model=MODEL, state=state, questions=qs)
    return {i: reply.nouls[f"job_{i}"].noul for i in PARTNERS}


def choose(probabilities):
    best = max(PARTNERS, key=probabilities.__getitem__)
    return best if probabilities[best] > THRESHOLD else None


def cost(plan):
    if sum(plan) != 3 or any(x not in (0, 1) for x in plan):
        raise ValueError("Each crew must take three jobs")
    travel = sum(
        n if x else s for x, n, s in zip(plan, NORTH_COST, SOUTH_COST, strict=True)
    )
    north_hours = sum(h * x for h, x in zip(HOURS, plan))
    return travel + 10 * abs(north_hours - 8)  # 16 hours total, 8 per crew


def repair(partner):
    if partner is None:
        return START
    free = {ANCHOR, partner}
    solver = highspy.Highs()
    solver.silent()
    solver.setOptionValue("threads", 1)
    solver.setOptionValue("mip_max_nodes", 50)
    x = [solver.addBinary(name=f"north_{i}") for i in range(len(JOBS))]
    for i, value in enumerate(START):
        if i not in free:
            solver.changeColBounds(i, value, value)
    solver.addConstr(sum(x) == 3)
    hours = sum(h * v for h, v in zip(HOURS, x))
    overtime = solver.addVariable(lb=0, name="overtime")
    solver.addConstr(overtime >= hours - 8)
    solver.addConstr(overtime >= 8 - hours)
    travel = sum(n * v + s * (1 - v) for n, s, v in zip(NORTH_COST, SOUTH_COST, x))
    solver.minimize(travel + 10 * overtime)
    if solver.getModelStatus() != highspy.HighsModelStatus.kOptimal:
        raise RuntimeError(solver.modelStatusToString(solver.getModelStatus()))
    plan = tuple(round(solver.val(v)) for v in x)
    if any(plan[i] != old for i, old in enumerate(START) if i not in free):
        raise ValueError("Repair changed a fixed job")
    return plan if cost(plan) < cost(START) else START


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--live", action="store_true", help="send synthetic jobs to TypeSafe"
    )
    args = parser.parse_args()
    probabilities = judge(args.live)
    partner = choose(probabilities)
    plan = repair(partner)
    print(
        json.dumps(
            {
                "source": MODEL if args.live else "fixture",
                "probabilities": probabilities,
                "partner": partner,
                "before": cost(START),
                "after": cost(plan),
                "north": plan,
            }
        )
    )
    # Counterfactuals, never inputs to the selection above.
    print(json.dumps({"cost_by_partner": {i: cost(repair(i)) for i in PARTNERS}}))
