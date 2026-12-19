"""Turn a reviewed HiGHS diff into an extra mip-torture run battery."""

import argparse
import json
from pathlib import Path

from typesafe_sdk import RetryPolicy, TypeSafeClient


LIGHT = Path(__file__).resolve().parents[2] / "batteries/light.toml"
THRESHOLD = 0.7
# Mechanisms can overlap. A question concerns the edit, not the surrounding code.
TARGETS = {
    "infinite_bound": (
        "Does the edit change a check for whether a variable bound is finite?",
        ["planted-witness", "planted-optimum", "planted-ray"],
    ),
    "integer_rounding": (
        "Does the edit change how a bound on an integer variable is rounded?",
        ["planted-optimum", "tolerance-trap"],
    ),
    "row_feasibility": (
        "Does the edit change how much row violation the solver accepts as feasible?",
        ["tolerance-trap", "big-m"],
    ),
    "objective_cutoff": (
        "Does the edit change how the solver computes an objective cutoff from an incumbent solution?",
        ["odd-cycles", "blocks", "knapsack"],
    ),
    "unbounded_status": (
        "Does the edit change when the solver declares a mixed-integer problem unbounded?",
        ["planted-ray"],
    ),
    "clique_fixing": (
        "Does the edit change when one true clique literal forces the other literals in that clique to false?",
        ["odd-cycles", "cycle-cutoff"],
    ),
}


def request(diff):
    if not diff.startswith("diff --git ") or "\n@@ " not in diff or len(diff.encode()) > 16_000:
        raise ValueError("Supply a focused git diff with context (up to 16,000 bytes)")
    return {
        "model": "jev-1.16.0",
        "state": {
            "solver": "HiGHS mixed-integer solver. feastol is the feasibility tolerance; kHighsInf denotes infinity.",
            "edit": "Lines marked - are removed, + are added. Unmarked context is unchanged.",
            "cpp_diff": diff,
        },
        "questions": {key: {"type": "noul", "instructions": text} for key, (text, _) in TARGETS.items()},
    }


def mechanisms(probabilities):
    if not isinstance(probabilities, dict) or probabilities.keys() != TARGETS.keys() or any(
        type(p) not in (int, float) or not 0 <= p <= 1 for p in probabilities.values()
    ):
        raise ValueError("Expected one probability per mechanism")
    return [key for key in TARGETS if probabilities[key] > THRESHOLD]


def write_plan(payload, output, *, live=False, answers=None):
    output.mkdir(parents=True)
    (output / "request.json").write_text(json.dumps(payload, indent=2) + "\n")
    if live:
        with TypeSafeClient(retry=RetryPolicy(max_retries=0)) as client:
            response = client.system_one(**payload)
        (output / "response.json").write_text(response.model_dump_json(indent=2) + "\n")
        probabilities = {key: answer.noul for key, answer in response.answers.items()}
    elif answers:
        probabilities = json.loads(answers.read_text())
    else:
        return
    selected = mechanisms(probabilities)
    families = sorted({name for key in selected for name in TARGETS[key][1]})
    prefix = f"families = {json.dumps(families)}\n" if families else ""
    (output / "answers.json").write_text(json.dumps(probabilities, indent=2) + "\n")
    (output / "focused.toml").write_text(prefix + LIGHT.read_text())
    return selected


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("diff", type=Path)
    parser.add_argument("output", type=Path, help="new directory for the request and run files")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--answers", type=Path, help="offline probability JSON")
    mode.add_argument("--live", action="store_true", help="send this diff to TypeSafe once, after approval")
    args = parser.parse_args()
    write_plan(request(args.diff.read_text()), args.output, live=args.live, answers=args.answers)


if __name__ == "__main__":
    main()
