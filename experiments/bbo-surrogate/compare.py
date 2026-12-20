"""Compare the jev-1.14.0 run (runs/) with the jev-preview rerun (runs-preview/).

Prints Markdown: served model IDs, latency and failures from the call logs,
then each premise and bbo metric side by side. No TypeSafe calls.
"""

import gzip
import json
import statistics
import sys
from pathlib import Path

HERE = Path(__file__).parent
OLD, NEW = HERE / "runs", HERE / "runs-preview"


def rows(path):
    text = gzip.decompress(path.read_bytes()).decode() if path.suffix == ".gz" else path.read_text()
    return [json.loads(line) for line in text.splitlines() if line.strip()]


def calls_summary(calls, phase):
    calls = [c for c in calls if c["tag"].startswith(phase + ":")]
    secs = sorted(c["response"]["seconds"] for c in calls)
    models = sorted({f'{c["request"]["model"]} -> {c["response"]["model"]}' for c in calls})
    tokens = sum(c["response"]["usage"]["input_tokens"] for c in calls)
    return dict(models=", ".join(models), calls=len(calls), tokens=tokens,
                median_ms=1000 * statistics.median(secs), p95_ms=1000 * secs[int(0.95 * (len(secs) - 1))])


def by_domain(path):
    return {r["domain"]: r for r in rows(path)}


def fmt(x):
    return f"{x:.2f}" if isinstance(x, float) else str(x)


def main():
    old_calls, new_calls = rows(OLD / "calls.jsonl.gz"), rows(NEW / "calls.jsonl.gz")
    print("| Phase | Run | Served model | Calls | Input tokens | Median ms | p95 ms |")
    print("| --- | --- | --- | ---: | ---: | ---: | ---: |")
    for phase in ("premise", "bbo"):
        for name, calls in (("before", old_calls), ("after", new_calls)):
            s = calls_summary(calls, phase)
            print(f"| {phase} | {name} | {s['models']} | {s['calls']} | {s['tokens']:,} | {s['median_ms']:.0f} | {s['p95_ms']:.0f} |")

    keys = ["repeat_rank_rho", "validity_holistic_rho", "validity_decomposed_rho", "mono_agree_holistic",
            "mono_agree_decomposed", "order_rank_rho", "bundled_rank_rho_vs_isolated", "pair_accuracy",
            "pair_ece", "cyclic_triads", "pair_sum_mean", "pair_position_shift"]
    old, new = by_domain(OLD / "premise.jsonl"), by_domain(NEW / "premise.jsonl")
    print("\n| Domain | Premise metric | jev-1.14.0 | jev-preview | Δ |")
    print("| --- | --- | ---: | ---: | ---: |")
    for d in new:
        for k in keys:
            if k in old[d] and k in new[d]:
                a, b = old[d][k], new[d][k]
                print(f"| {d} | {k} | {fmt(a)} | {fmt(b)} | {b - a:+.2f} |")

    old, new = by_domain(OLD / "bbo.jsonl"), by_domain(NEW / "bbo.jsonl")
    print("\n| Domain | Method | Regret@5 before → after | Regret@25 before → after | Top-1% before → after |")
    print("| --- | --- | --- | --- | --- |")
    for d in new:
        for m, b in new[d]["methods"].items():
            a = old[d]["methods"][m]
            print(f"| {d} | {m} | {a['regret@5'][0]:.2f} → {b['regret@5'][0]:.2f} | "
                  f"{a['regret@25'][0]:.2f} → {b['regret@25'][0]:.2f} | "
                  f"{a['found_top1pct']:.0%} → {b['found_top1pct']:.0%} |")


if __name__ == "__main__":
    sys.exit(main())
