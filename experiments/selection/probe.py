"""Live Jev probes on fictional workloads. Save every request before sending it."""

import argparse
import json
import os
from pathlib import Path
from time import monotonic
from urllib.request import Request, urlopen

from selector import history, request, select


DISPATCH = json.loads(Path(__file__).with_name("dispatch.json").read_text())
BATCH = DISPATCH["business"]
COVER = DISPATCH["formulation"]
CAPACITY = "pick = binary(items)\nmaximize(sum(value[i]*pick[i] for i in items))\nadd(sum(weight[i]*pick[i] for i in items) <= capacity)"
ROUTES = "x = binary(routes)\nminimize(cost @ x)\nfor stop in stops: add(sum(x[r] for r in serves[stop]) >= 1)"
QUEUE = "We publish all route plans together. Minimize the wait until the entire queue is empty."
STAFF = "staff = BoolVector(n)\nminimize(wages @ staff)\nfor shift in shifts: require(sum(staff[j] for j in eligible[shift]) >= 1)"
SITES = "Our KPI is the time until we have finished generating schedules for every site."

# Expected profiles follow the policy, not a claim about which solver wins.
CASES = {
    "development": [
        ("dispatch", BATCH, COVER, "highs-fast"),
        ("deadline", "We run hundreds of districts each night but each dispatcher must get their own plan in under a second.", COVER, "highs"),
        ("silent", "Rent is billed monthly. We plan each district independently.", COVER, "highs"),
        ("mixed", BATCH, COVER + "\nmodel.addConstr(sum(open_depot.values()) <= 5)", "highs"),
        ("packing", BATCH, CAPACITY, "highs"),
        ("throughput", "The dashboard tracks districts processed per hour. Only that number matters.", COVER, "highs-fast"),
    ],
    "holdout": [
        ("queue", QUEUE, ROUTES, "highs-fast"),
        ("rate", "Maximize how many route plans we can produce per minute.", ROUTES, "highs-fast"),
        ("overnight", "Shorten the overnight run across all regions. Individual runtimes do not matter.", ROUTES, "highs-fast"),
        ("interactive", "Thousands of requests arrive daily. Each driver needs a plan before their screen times out.", ROUTES, "highs"),
        ("cost", "We produce 400 plans per week. The only target is reducing fuel costs.", ROUTES, "highs"),
        ("partition", QUEUE, ROUTES.replace(">=", "=="), "highs"),
        ("fractional", QUEUE, ROUTES.replace("binary(routes)", "continuous(routes, lb=0, ub=1)"), "highs", 0),
        ("fleet", QUEUE, ROUTES + "\nadd(sum(x[r] for r in diesel) <= 2)", "highs"),
        ("unknown", QUEUE, "model = build_route_model(inputs)\nmodel.optimize()", "highs", None),
    ],
    "fresh": [
        ("sites", SITES, STAFF, "highs-fast"),
        ("volume", "Optimize the number of rosters produced per hour across our stores.", STAFF, "highs-fast"),
        ("per_store", "Each store manager needs their own roster within two seconds.", STAFF, "highs"),
        ("wages", "Managers want to cut overtime expenses.", STAFF, "highs"),
        ("budget", SITES, STAFF + "\nrequire(training_cost @ staff <= budget)", "highs"),
        ("relaxed", SITES, STAFF.replace("BoolVector(n)", "RealVector(n, 0, 1)"), "highs", 0),
    ],
}


def probe(comparison, cases, output):
    output.mkdir(parents=True, exist_ok=False)
    for name, business, formulation, expected, *binary_count in cases:
        case = {**DISPATCH, "business": business, "formulation": formulation}
        if binary_count:
            case["binary_columns"] = binary_count[0]
        (output / f"{name}.case.json").write_text(json.dumps(case))
        body = json.dumps(request(case, comparison)).encode()
        (output / f"{name}.request.json").write_bytes(body)
        call = Request("https://api.typesafe.ai/v1/systemone", data=body, headers={
            "Authorization": "Bearer " + os.environ["TYPESAFE_API_KEY"],
            "Content-Type": "application/json",
        })
        start = monotonic()
        with urlopen(call, timeout=30) as result:
            raw = result.read()
        elapsed = monotonic() - start
        (output / f"{name}.response.json").write_bytes(raw)
        response = json.loads(raw)
        profile, reason = select(case, comparison, response)
        print(json.dumps(dict(name=name, expected=expected, profile=profile, reason=reason,
                              seconds=elapsed, answers=response["answers"])), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("history", type=Path)
    parser.add_argument("suite", choices=CASES)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    probe(history(args.history), CASES[args.suite], args.output)
