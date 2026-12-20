"""Compare routing on historical edits, stripped comments and reversions."""

import argparse
import json
from pathlib import Path
import re
import subprocess

import plan


# Labels stay local. Jev sees neither commit messages nor regression tests.
EDITS = {
    "cf31fceb1": "infinite_bound",
    "4fc76ccdc": "integer_rounding",
    "b0bb223a4": "integer_rounding",
    "ba29f9316": "objective_cutoff",
    "3bdad90f9": "unbounded_status",
    "d6a9d7da6": "clique_fixing",
    "d1febfb56": None,  # Time limit in feasibility heuristics
    "ab14fb636": None,  # Interrupt during rounding
    "8c8e62a83": None,  # Conflict watches
    "6c3891e6c": None,  # Time limit in the same file as the objective cutoff
    "2a4971446": None,  # Binary activity update next to an infinity check
    "9e922b7b4": None,  # Substitution, not clique propagation
    "1f68a5cb8": None,  # Finite row sides, not variable bounds
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("highs", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--live", action="store_true", help="send three requests per edit after approval")
    args = parser.parse_args()
    for rev, label in EDITS.items():
        command = ["git", "-C", args.highs, "show", "--format=", "--no-color", "-U6", rev]
        paths = ["--", "highs/mip", "highs/presolve"]
        diff = subprocess.check_output(command + paths, text=True)
        reverse = subprocess.check_output(command + ["-R"] + paths, text=True)
        # Preserve hunk sizes and +/- markers so the code has identical context.
        bare = re.sub(r"^([+ -])[ \t]*//.*$", r"\1", diff, flags=re.MULTILINE)
        for variant, text in [("original", diff), ("bare", bare), ("reverse", reverse)]:
            out = args.output / rev / variant
            selected = plan.write_plan(plan.request(text), out, live=args.live)
            if args.live:
                # Labels name the first six mechanisms; the others may overlap them.
                first = plan.mechanisms(json.loads((out / "answers.json").read_text()), plan.V1)
                match = first == ([label] if label else [])
                print(rev, variant, "match" if match else "miss", label, first, selected, flush=True)


if __name__ == "__main__":
    main()
