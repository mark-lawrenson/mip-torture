"""Turn a reviewed HiGHS diff into extra mip-torture run batteries.

Jev answers one Noul per mechanism about the diff. Code reads them:

- v1.toml: the six questions and families of the first trial. Only the selected families.
- v2.toml: every question below. The selected families get WEIGHT draws each, and every
  family, of the gates and the extra ones, keeps one. A wrong map then costs a constant
  factor, where v1 could leave out the family that finds the bug.
- all.toml: every family once, whatever Jev says. The control for the extra families.
- focus.toml: the families the v2 questions select, alone; every family when none is selected.
  compare.py's `split` arm runs half its time on all.toml and half on this.

A mechanism is selected above THRESHOLD. With none selected, v1 is `light` and v2 is all.
"""

import argparse
import json
from pathlib import Path

from typesafe_sdk import RetryPolicy, TypeSafeClient


LIGHT = Path(__file__).resolve().parents[2] / "batteries/light.toml"
# The alias Mark asked for: jev-1.16.0 or newer. The version that answered is kept in
# answers.json, because the alias can move.
MODEL = "jev-preview"
THRESHOLD = 0.7
WEIGHT = 4
GATE_FAMILIES = ["planted-witness", "planted-optimum", "farkas-infeasible", "planted-ray", "knapsack", "blocks",
                 "set-cover", "big-m", "tolerance-trap", "odd-cycles", "cycle-cutoff"]
EXTRA_FAMILIES = ["near-miss", "decimal-bounds", "free-optimum", "free-ray", "scaled-grid", "clique-packing",
                  "strengthen", "doubleton", "twin-columns"]
# The first six, with their v1 families, are the first trial's, word for word.
V1 = {
    "infinite_bound": ["planted-witness", "planted-optimum", "planted-ray"],
    "integer_rounding": ["planted-optimum", "tolerance-trap"],
    "row_feasibility": ["tolerance-trap", "big-m"],
    "objective_cutoff": ["odd-cycles", "blocks", "knapsack"],
    "unbounded_status": ["planted-ray"],
    "clique_fixing": ["odd-cycles", "cycle-cutoff"],
}
# Mechanisms can overlap. A question concerns the edit, not the surrounding code.
TARGETS = {
    "infinite_bound": (
        "Does the edit change a check for whether a variable bound is finite?",
        ["free-optimum", "free-ray", "planted-witness", "planted-ray"],
    ),
    "integer_rounding": (
        "Does the edit change how a bound on an integer variable is rounded?",
        ["decimal-bounds", "strengthen", "tolerance-trap"],
    ),
    "row_feasibility": (
        "Does the edit change how much row violation the solver accepts as feasible?",
        ["near-miss", "tolerance-trap", "big-m"],
    ),
    "objective_cutoff": (
        "Does the edit change how the solver computes an objective cutoff from an incumbent solution?",
        ["scaled-grid", "knapsack", "blocks", "planted-optimum"],
    ),
    "unbounded_status": (
        "Does the edit change when the solver declares a mixed-integer problem unbounded?",
        ["free-ray", "planted-ray"],
    ),
    "clique_fixing": (
        "Does the edit change when one true clique literal forces the other literals in that clique to false?",
        ["clique-packing", "odd-cycles", "planted-optimum"],
    ),
    "bound_tolerance": (
        "Does the edit change how far a value may lie outside its variable bounds, or away from an integer, "
        "and still be accepted?",
        ["near-miss", "decimal-bounds", "tolerance-trap"],
    ),
    "objective_grid": (
        "Does the edit change how the solver detects or uses that every feasible objective value is a multiple "
        "of a fixed step?",
        ["scaled-grid", "knapsack", "set-cover"],
    ),
    "infeasible_status": (
        "Does the edit change when the solver declares a problem or a node infeasible?",
        ["farkas-infeasible", "cycle-cutoff", "decimal-bounds", "near-miss"],
    ),
    "coefficient_tightening": (
        "Does the edit change how a coefficient or a side of a row is tightened?",
        ["strengthen", "big-m", "decimal-bounds"],
    ),
    "activity_propagation": (
        "Does the edit change how the minimum or maximum activity of a row is used to tighten variable bounds?",
        ["decimal-bounds", "strengthen", "free-optimum"],
    ),
    "equation_substitution": (
        "Does the edit change how presolve uses an equation to substitute a variable out of the problem?",
        ["doubleton", "planted-optimum"],
    ),
    "column_domination": (
        "Does the edit change how presolve fixes or removes a column by comparing it with another column "
        "or by the sign of its objective coefficient?",
        ["twin-columns", "free-optimum", "planted-optimum"],
    ),
    "cut_generation": (
        "Does the edit change how a cutting plane is derived from rows or from the LP solution?",
        ["knapsack", "blocks", "odd-cycles", "decimal-bounds"],
    ),
    "reduced_cost_fixing": (
        "Does the edit change how variable bounds are fixed or tightened from reduced costs and the "
        "objective bound?",
        ["scaled-grid", "knapsack", "planted-optimum"],
    ),
    "conflict_learning": (
        "Does the edit change how the solver derives a conflict or a learned constraint from an infeasible node?",
        ["knapsack", "set-cover", "clique-packing"],
    ),
    "postsolve": (
        "Does the edit change how a solution of the reduced problem is mapped back to the original problem?",
        ["doubleton", "twin-columns", "free-optimum", "planted-optimum"],
    ),
}
assert all(set(families) <= set(GATE_FAMILIES + EXTRA_FAMILIES) for _, families in TARGETS.values())


def request(diff):
    if not diff.startswith("diff --git ") or "\n@@ " not in diff or len(diff.encode()) > 16_000:
        raise ValueError("Supply a focused git diff with context (up to 16,000 bytes)")
    return {
        "model": MODEL,
        "state": {
            "solver": "HiGHS mixed-integer solver. feastol is the feasibility tolerance; kHighsInf denotes infinity.",
            "edit": "Lines marked - are removed, + are added. Unmarked context is unchanged.",
            "cpp_diff": diff,
        },
        "questions": {key: {"type": "noul", "instructions": text} for key, (text, _) in TARGETS.items()},
    }


def mechanisms(probabilities, keys=TARGETS):
    if not isinstance(probabilities, dict) or not set(keys) <= probabilities.keys() or any(
        type(probabilities[key]) not in (int, float) or not 0 <= probabilities[key] <= 1 for key in keys
    ):
        raise ValueError("Expected one probability per mechanism")
    return [key for key in keys if probabilities[key] > THRESHOLD]


def batteries(probabilities):
    """The families line of each battery: v1, v2, all, and focus (v2's selected families alone)."""
    v1 = sorted({name for key in mechanisms(probabilities, V1) for name in V1[key]})
    chosen = {name for key in mechanisms(probabilities) for name in TARGETS[key][1]}
    every = GATE_FAMILIES + EXTRA_FAMILIES
    v2 = [name for name in every for _ in range(WEIGHT if name in chosen else 1)]
    focus = [name for name in every if name in chosen] or every
    return {"v1": v1, "v2": v2, "all": every, "focus": focus}


def write_plan(payload, output, *, live=False, answers=None):
    output.mkdir(parents=True)
    (output / "request.json").write_text(json.dumps(payload, indent=2) + "\n")
    if live:
        with TypeSafeClient(retry=RetryPolicy(max_retries=0)) as client:
            response = client.system_one(**payload)
        (output / "response.json").write_text(response.model_dump_json(indent=2) + "\n")
        probabilities = {key: answer.noul for key, answer in response.answers.items()}
        probabilities["model"] = response.model
    elif answers:
        probabilities = json.loads(answers.read_text())
    else:
        return None
    (output / "answers.json").write_text(json.dumps(probabilities, indent=2) + "\n")
    for name, families in batteries(probabilities).items():
        prefix = f"families = {json.dumps(families)}\n" if families else ""
        (output / f"{name}.toml").write_text(prefix + LIGHT.read_text())
    return mechanisms(probabilities)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("diff", type=Path)
    parser.add_argument("output", type=Path, help="new directory for the request and run files")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--answers", type=Path, help="offline probability JSON")
    mode.add_argument("--live", action="store_true", help="send this diff to TypeSafe once")
    args = parser.parse_args()
    print(json.dumps(write_plan(request(args.diff.read_text()), args.output, live=args.live, answers=args.answers)))


if __name__ == "__main__":
    main()
