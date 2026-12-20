"""Benchmark items: every constraint and objective of a model file is a valid
item, and every `[[cases]]` entry replaces one of them with its own `expr`."""

from __future__ import annotations

import sys
from dataclasses import dataclass, replace
from pathlib import Path

from .parse import Model, Rule, load, parse_constraint, parse_objective


@dataclass
class Item:
    id: str
    model: Model
    rule: Rule
    label: str  # "valid" or "bug"
    bug: str | None
    note: str


def items(path: Path) -> list[Item]:
    model = load(path)
    rules = {r.id: r for r in model.constraints} | {"objective": model.objective}
    out = [Item(f"{model.name}/{r.id}", model, r, "valid", None, "as written") for r in rules.values()]
    for n, case in enumerate(model.raw.get("cases", []), start=1):
        base = rules[case["target"]]
        out.append(
            Item(
                f"{model.name}/{base.id}#{n}",
                model,
                replace(base, expr=case["expr"], code=case.get("code", base.code)),
                case["label"],
                case.get("bug"),
                case.get("note", ""),
            )
        )
    return out


def parse(item: Item):
    if item.rule.id == "objective":
        return parse_objective(item.model, item.rule)
    return parse_constraint(item.model, item.rule)


def main(paths: list[str]) -> int:
    """Parse every item and print its deterministic findings."""
    bad = 0
    for p in paths:
        for it in items(Path(p)):
            if not it.rule.expr:
                print(f"      {it.label:5} {it.bug or '':16} {it.id}  (no transcription; linted from code only)")
                continue
            try:
                c = parse(it)
            except (SyntaxError, KeyError) as e:
                print(f"PARSE  {it.id}: {e}")
                bad += 1
                continue
            flag = "code" if c.problems else "    "
            print(f"{flag}  {it.label:5} {it.bug or '':16} {it.id}  {'; '.join(c.problems)}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
