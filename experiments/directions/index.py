#!/usr/bin/env python3
"""Check the entries in this directory and rewrite the index in ../DIRECTIONS.md.

usage: python3 experiments/directions/index.py [--check]   (--check changes nothing)
Exits 1 and names each entry that breaks the format."""
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PAGE = HERE.parent / "DIRECTIONS.md"
BEGIN, END = "<!-- index begin -->", "<!-- index end -->"
STATUSES = ["Active", "Reopened", "Parked", "Unexplored", "Landed", "Killed"]
FIELDS = ["Theme", "Proposed by", "Cross-examined by", "Mechanism", "Evidence", "Decision", "Reopen if", "Links"]
THEMES = {
    "TREE": ("Tree size", "tree-size"), "PAR": ("Parallel search", "parallel-search"),
    "LP": ("LP kernel", "lp-kernel"), "CUT": ("Cuts", "cuts"), "PRE": ("Presolve", "presolve"),
    "CON": ("Conflict analysis", "conflict-analysis"), "SYM": ("Symmetry", "symmetry"),
    "HEUR": ("Primal/LNS", "primal-lns"), "STR": ("Structural", "structural"),
    "MEAS": ("Measurement", "measurement"), "RUST": ("Rust port", "rust-port"),
}
HEADING = re.compile(r"### (([A-Z]+)-\d{2,3}) · (.+) · (\w+)")


def anchor(heading):
    """GitHub's anchor for a heading."""
    return re.sub(r"[^\w\- ]", "", heading.lower()).replace(" ", "-")


def main():
    errors, seen, sections = [], {}, []
    for prefix, (theme, name) in THEMES.items():
        path, rows = HERE / f"{name}.md", []
        for block in re.split(r"(?m)^(?=### )", path.read_text())[1:]:
            lines = block.splitlines()
            match = HEADING.fullmatch(lines[0])
            if not match:
                errors.append(f"{path.name}: bad heading: {lines[0]}")
                continue
            ident, own, title, status = match.groups()
            fields = dict(re.findall(r"(?m)^- \*\*(.+?):\*\* (\S.*)$", block))
            if own != prefix or ident in seen:
                errors.append(f"{path.name}: {ident}: wrong prefix or used twice")
            if status not in STATUSES:
                errors.append(f"{path.name}: {ident}: unknown status {status}")
            if list(fields) != FIELDS or fields.get("Theme") != theme:
                errors.append(f"{path.name}: {ident}: needs exactly {', '.join(FIELDS)}, with theme {theme}")
            seen[ident] = status
            rows.append((ident, title, status, fields, anchor(lines[0][4:])))
        sections.append((theme, name, rows))
    known = {i: s for i, s in seen.items()}
    for path in sorted(HERE.glob("*.md")):
        for ident in set(re.findall(rf"\b(?:{'|'.join(THEMES)})-\d{{2,3}}\b", path.read_text())) - known.keys():
            errors.append(f"{path.name}: refers to {ident}, which does not exist")
    if errors:
        sys.exit("\n".join(errors))

    out = [BEGIN, "", "| Theme | " + " | ".join(STATUSES) + " | All |", "| --- |" + " ---: |" * (len(STATUSES) + 1)]
    for theme, name, rows in sections:
        counts = [sum(r[2] == s for r in rows) for s in STATUSES]
        out.append(f"| [{theme}](#{anchor(theme)}) | " + " | ".join(map(str, counts)) + f" | {len(rows)} |")
    totals = [sum(s == t for s in seen.values()) for t in STATUSES]
    out.append("| All | " + " | ".join(map(str, totals)) + f" | {len(seen)} |")
    for theme, name, rows in sections:
        out += ["", f"## {theme}", "", "| ID | Direction | Status | Proposed by |", "| --- | --- | --- | --- |"]
        for ident, title, status, fields, link in rows:
            proposer = re.sub(r"\[([^]]+)\]\([^)]*\)", r"\1", fields["Proposed by"]).replace("|", "/")
            out.append(f"| [{ident}](directions/{name}.md#{link}) | {title.replace('|', '/')} | {status} | {proposer} |")
    out += ["", END]
    page = PAGE.read_text()
    new = page[: page.index(BEGIN)] + "\n".join(out) + page[page.index(END) + len(END):]
    if "--check" in sys.argv[1:]:
        sys.exit(0 if new == page else "the index in DIRECTIONS.md is out of date: run experiments/directions/index.py")
    PAGE.write_text(new)
    print(f"{len(seen)} directions: " + ", ".join(f"{n} {s}" for n, s in zip(totals, STATUSES)))


main()
