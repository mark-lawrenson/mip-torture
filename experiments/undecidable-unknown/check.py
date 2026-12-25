"""check.py SCIP: the evidence of RULE.md. Both files of every pair read to the same doubles, and by exact SCIP the optimum of
the twin is lower by more than max(1e-6, 1e-5 |z|). A twin with a `.ray` file is unbounded instead: the file has a feasible
point and a ray, both checked here. Prints one line for each pair and fails at the first that is no twin."""

import re
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

SETTINGS = ["exact enable TRUE", "separating emphasis off", "exact safedbmethod e", "limits gap 0", "limits absgap 0", "limits time 60", "numerics feastol 1e-9"]


def number(word):
    try:
        return float(word)
    except ValueError:
        return word


def optimum(path):
    commands = [f"set {setting}" for setting in SETTINGS] + [f"read {path}", "optimize", "quit"]
    run = subprocess.run([sys.argv[1]] + [part for command in commands for part in ("-c", command)], capture_output=True, text=True)
    log = run.stdout + run.stderr
    if "ERROR" in log or "optimal solution found" not in log:
        sys.exit(f"{path}: no exact optimum")
    primal, dual = (Fraction(re.search(rf"Exact {side} Bound *: *(\S+)", log)[1]) for side in ("Primal", "Dual"))
    if primal != dual:
        sys.exit(f"{path}: the bounds differ")
    return primal


def unbounded(path, proof):
    """Whether the point and the ray of `proof`, one column a line, show that `path` has no lowest value."""
    entries, sides, senses, bounds, integers, inside, section = {}, {}, {}, {}, set(), False, None
    for line in path.read_text().splitlines():
        words = line.split()
        if not line.startswith(" "):
            section = words[0]
        elif section == "ROWS":
            senses[words[1]] = words[0]
        elif section == "COLUMNS" and words[1] == "'MARKER'":
            inside = words[2] == "'INTORG'"
        elif section == "COLUMNS":
            integers |= {words[0]} if inside else set()
            bounds.setdefault(words[0], [Fraction(0), None])
            entries.setdefault(words[1], {})[words[0]] = Fraction(words[2])
        elif section == "RHS":
            sides[words[1]] = Fraction(words[2])
        elif section == "BOUNDS" and words[0] in ("LO", "UP"):
            bounds[words[2]][words[0] == "UP"] = Fraction(words[3])
        elif section == "BOUNDS" and words[0] == "FR":
            bounds[words[2]] = [None, None]
        else:
            sys.exit(f"{path}: not read: {line}")
    lines = [line.split() for line in proof.read_text().splitlines()]
    point, ray = ({name: Fraction(words[part]) for name, *words in lines} for part in (0, 1))
    if point.keys() != bounds.keys() or any(point[name].denominator != 1 for name in integers):
        return False
    for name, (low, high) in bounds.items():
        if low is not None and (point[name] < low or ray[name] < 0) or high is not None and (point[name] > high or ray[name] > 0):
            return False
    for row, sense in senses.items():
        at, along = (sum(value * x[name] for name, value in entries.get(row, {}).items()) for x in (point, ray))
        over = at - sides.get(row, 0)
        if sense == "N" and along >= 0 or sense in "LE" and (over > 0 or along > 0) or sense in "GE" and (over < 0 or along < 0):
            return False
    return "N" in senses.values()


pairs = sorted((Path(__file__).parent / "pairs").glob("*-twin.mps"))
for twin in pairs:
    model = twin.with_name(twin.name.replace("-twin", ""))
    words, others = model.read_text().split(), twin.read_text().split()
    if len(words) != len(others) or any(number(a) != number(b) for a, b in zip(words, others)):
        sys.exit(f"{twin}: reads to other doubles")
    best, proof = optimum(model), twin.with_suffix(".ray")
    if proof.exists():
        if not unbounded(twin, proof):
            sys.exit(f"{twin}: not shown to be unbounded")
        print(f"{model.stem}  optimum {float(best):.12g}  twin unbounded")
        continue
    lower = optimum(twin)
    limit = max(Fraction(1, 10**6), abs(best) / 10**5)
    if best - lower <= limit:
        sys.exit(f"{twin}: the optima differ by less than the tolerance")
    print(f"{model.stem}  optimum {float(best):.12g}  twin lower by {float(best - lower):.3g}, {float((best - lower) / limit):.3g} times the tolerance")
print(f"{len(pairs)} pairs hold")
