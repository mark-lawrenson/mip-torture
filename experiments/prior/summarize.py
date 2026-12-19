"""Compare retrieval and pair review on a complete evaluation stream."""

import csv
import json
import statistics
import sys
from pathlib import Path

from prior import QUESTIONS

results = [json.loads(line) for line in sys.stdin]
with Path(__file__).with_name("cases.tsv").open() as f:
    expected = [c for c in csv.DictReader(f, delimiter="\t") if c["split"] == "test"]
if [r["case"] for r in results] != expected:
    sys.exit("Expected the complete test split in fixture order")

for method in ("keyword", "jev"):
    for k in (1, 3):
        hits = sum(int(r["case"]["line"]) in r[method][:k] for r in results)
        print(method, f"top {k}: {hits}/{len(results)}")

for key in QUESTIONS:
    correct = sum(
        (r["answers"][r["case"]["line"]][key] > 0.5) == int(r["case"][key]) for r in results
    )
    print(key, f"{correct}/{len(results)}")

for key in ("coverage", "overlap"):
    top = sorted(results, key=lambda r: r[key], reverse=True)[:5]
    print(
        key,
        "false alerts in first five:",
        [r["case"]["family"] for r in top if r["case"]["label"] != "repeat"],
    )

for key in ("keyword_seconds", "seconds"):
    print(key, "median", statistics.median(r[key] for r in results))
print(
    "input tokens",
    sum(r["tokens"] for r in results),
    "extra audit tokens",
    sum(r["audit_tokens"] for r in results),
)
