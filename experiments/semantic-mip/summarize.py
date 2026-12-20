"""Summarize compare.py output: per regression and arm, seeds caught and median time to first failure,
then paired comparisons pooled over every regression and seed.

A run with no failure counts as infinitely slow, so a run that found one, even after its budget
while shrinking, beats it. A pair is a tie when the two times are within 0.5 s or both arms missed. The p-value is a two-sided sign test
over the pairs that are not ties.

  python summarize.py compare.jsonl
"""

import json
import statistics
import sys
from math import comb

TIE = 0.5
INF = float("inf")
PAIRS = [("split", "all"), ("split", "light"), ("focus", "all"), ("all", "light"), ("focus", "light"),
         ("v2", "light"), ("v2", "all"), ("v1", "light"), ("directed", "undirected")]


def sign_test(wins, losses):
    n, k = wins + losses, min(wins, losses)
    return min(1.0, 2 * sum(comb(n, i) for i in range(k + 1)) / 2**n) if n else 1.0


def main(path):
    by = {}
    for line in open(path):
        run = json.loads(line)
        first = run["first"]
        by.setdefault(run["regression"], {}).setdefault(run["arm"], {})[run["seed"]] = (
            first["seconds"] if first else INF)
    arms = sorted({arm for runs in by.values() for arm in runs}, key=lambda arm: [a for p in PAIRS for a in p].index(arm))
    print("| Regression | " + " | ".join(f"{arm}: caught, median s" for arm in arms) + " |")
    print("| --- |" + " --- |" * len(arms))
    for name, runs in by.items():
        cells = []
        for arm in arms:
            times = list(runs.get(arm, {}).values())
            caught = sum(t < INF for t in times)
            cells.append(f"{caught}/{len(times)}, {statistics.median(times):.1f}".replace("inf", "none") if times else "–")
        print(f"| {name} | " + " | ".join(cells) + " |")
    print()
    print("| Comparison | First / second first / tie | Caught only by first / only by second | p |")
    print("| --- | --- | --- | --- |")
    for one, other in PAIRS:
        if one not in arms or other not in arms:
            continue
        wins = losses = ties = only_one = only_other = 0
        for runs in by.values():
            for seed in sorted(set(runs.get(one, {})) & set(runs.get(other, {}))):
                a, b = runs[one][seed], runs[other][seed]
                if a == b or abs(a - b) <= TIE:
                    ties += 1
                elif a < b:
                    wins += 1
                else:
                    losses += 1
                only_one += a < INF == b
                only_other += b < INF == a
        print(f"| {one} vs {other} | {wins} / {losses} / {ties} | {only_one} / {only_other} | {sign_test(wins, losses):.3g} |")


if __name__ == "__main__":
    main(sys.argv[1])
