"""Print a Jev request or replay a saved response. No network or solver calls."""

import argparse
import json
from pathlib import Path
import tomllib


QUESTIONS = {
    "priority_stated": {
        "type": "noul",
        "instructions": "Does `business` specify a performance target for processing plans?",
        "criteria": {
            "true": "The brief prioritizes throughput or response time.",
            "false": "The brief describes operations without a speed goal.",
        },
    },
    "priority": {
        "type": "choice",
        "instructions": "What does `business` measure success by?",
        "criteria": {
            "batch": "Throughput across plans: processing more plans per unit time or finishing the entire queue sooner.",
            "individual": "Response time for an individual plan.",
        },
    },
    "match": {
        "type": "score",
        "instructions": "How closely does `formulation` match `history.formulation`?",
        "criteria": [
            "The main constraints describe a different problem, such as a capacity budget.",
            "Coverage is part of the model alongside other constraints, such as shift limits.",
            "The model only minimizes the cost of binary selections covering each requirement at least once.",
        ],
    },
}
THRESHOLD = 0.7


def request(case, comparison):
    return {
        "model": "jev-1.16.0",
        "state": {
            "business": case["business"],
            "formulation": case["formulation"],
            "history": {
                "formulation": "Minimize total cost of binary selections. Each row requires at least one selected item from a subset. No other constraints.",
                "paired_solves": comparison["pairs"],
                "seconds_by_profile": {comparison[k]: v for k, v in comparison["seconds"].items()},
            },
        },
        "questions": QUESTIONS,
    }


def select(case, comparison, response):
    answers = response["answers"]
    for name, question in QUESTIONS.items():
        if answers[name]["type"] != question["type"]:
            raise ValueError(f"Unexpected answer type for {name}")
    stated = answers["priority_stated"]["noul"]
    batch = answers["priority"]["probabilities"]["batch"]
    match = answers["match"]["probabilities"]["2"]
    if not all(type(p) in (int, float) and 0 <= p <= 1 for p in (stated, batch, match)):
        raise ValueError("Invalid probability")
    if not (1 <= case["columns"] <= 80 and 1 <= case["rows"] <= 64):
        return "highs", "outside training size"
    if case.get("binary_columns") != case["columns"]:
        return "highs", "training models require verified binary columns"
    if min(stated, batch, match) <= THRESHOLD:
        return "highs", "need a clear batch priority and a pure cover formulation"
    if (comparison["verdict"] != "faster" or comparison["pairs"] < 300
            or comparison["outside"] or any(comparison["failed"].values())
            or any(comparison["unsolved"].values())
            or comparison["seconds"]["candidate"] >= comparison["seconds"]["baseline"]):
        return "highs", "no clean batch win"
    return "highs-fast", "matched batch with lower total time"


def history(path):
    *timings, comparison, bench = map(json.loads, path.read_text().splitlines())
    if not (bench["event"] == "bench" and bench["size"] == 8 and bench["sandboxed"]
            and comparison["event"] == "comparison" and comparison["baseline"] == "highs"
            and comparison["candidate"] == "highs-fast" and comparison["rounds"] == 1
            and len(timings) == bench["cases"] == len({t["instance"] for t in timings})
            and all(t["event"] == "timing" and t["family"] == "set-cover" for t in timings)):
        raise ValueError("Expected one paired cover.toml benchmark")
    return comparison


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("history", type=Path)
    parser.add_argument("case", type=Path)
    parser.add_argument("response", type=Path, nargs="?")
    args = parser.parse_args()
    case = json.loads(args.case.read_text())
    comparison = history(args.history)
    if args.response is None:
        print(json.dumps(request(case, comparison), indent=2))
    else:
        profile, reason = select(case, comparison, json.loads(args.response.read_text()))
        solvers = Path(__file__).resolve().parents[2] / "batteries/solvers.toml"
        options = tomllib.loads(solvers.read_text())[profile]["options"]
        print(json.dumps({"profile": profile, "reason": reason,
                          "bench_options": {k: v[0] for k, v in options.items()}}))
