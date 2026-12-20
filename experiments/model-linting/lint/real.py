"""Lint rules from real open-source models, live.

    uv run --locked python -m lint.real bench/real/*.toml --out results/real-1

For every item (each untouched rule, and each injected case) it runs:
  gate      the single question on the verbatim code, the file's header and
            declarations, and the developer's own documentation;
  formula   the single question on the transcribed formula and glossary, as on
            the synthetic benchmark;
  pipeline  the decomposed questions, as the explanation of a flag.
A rule is flagged when the gate's probability is below GATE.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import statistics
import time
from pathlib import Path

from typesafe_sdk import AsyncTypeSafeClient

from . import questions as Q
from .bench import Item, items
from .run import PRICE_NOW, PRICE_STANDARD, baseline_item, call, dump, lint_item, rates

GATE = 0.5

# which finding kinds name each injected bug kind
EXPLAINS = {
    "sign_flip": {"sign", "objective_term"},
    "wrong_bound": {"bound", "off_by_one", "missing_term", "term_not_described", "sign"},
    "off_by_one": {"off_by_one", "window", "bound"},
    "missing_term": {"missing_term"},
    "extra_term": {"term_not_described"},
    "missing_index": {"index", "term_not_described"},
    "wrong_index": {"timing", "index", "term_not_described", "structure"},
    "objective_sense": {"objective_sense"},
    "objective_term": {"objective_term", "missing_term", "term_not_described"},
    "equality_mismatch": {"equality_mismatch"},
}


async def gate_item(client, sem, it: Item) -> dict:
    src = it.model.raw.get("source", {})
    where = "objective" if it.rule.id == "objective" else "rule"
    state = {
        "model_purpose": src.get("header", it.model.purpose),
        "declarations": src.get("declarations", ""),
        where: it.rule.description,
    }
    q = {"ok": Q.from_code(it.rule.code, where)}
    rec = {"payload": {"model": Q.MODEL, "state": state, "questions": dump(q)}}
    try:
        got = await call(client, sem, state, q)
    except Exception as e:  # a failed call is an error, never an answer
        return rec | {"error": f"{type(e).__name__}: {e}"}
    r = got["response"]
    return rec | {"p_ok": r.answers["ok"].noul, "latency": got["latency"], "tokens": r.usage.input_tokens,
                  "served_by": r.model}


async def one(client, sem, it: Item) -> dict:
    rec = {"id": it.id, "label": it.label, "bug": it.bug, "doc": it.rule.doc, "note": it.note,
           "description": it.rule.description, "code": it.rule.code}
    rec["gate"] = await gate_item(client, sem, it)
    if it.rule.expr:
        rec["formula"] = await baseline_item(client, sem, it)
        rec["pipeline"] = await lint_item(client, sem, it)
    return rec


def flagged(r: dict) -> bool:
    return r["gate"]["p_ok"] < GATE


def summarise(recs: list[dict]) -> dict:
    errors = [f"{r['id']} {k}: {r[k]['error']}" for r in recs for k in ("gate", "formula", "pipeline")
              if k in r and "error" in r[k]]
    ok = [r for r in recs if "error" not in r["gate"]]
    out: dict = {"items": len(recs), "errors": errors}
    untouched = [r for r in ok if r["note"] == "as written"]
    out["untouched_flag_rate_by_doc"] = {
        d: f"{sum(flagged(r) for r in untouched if r['doc'] == d)}/{sum(r['doc'] == d for r in untouched)}"
        for d in sorted({r["doc"] for r in untouched})
    }
    documented = [r for r in ok if r["doc"] != "none"]
    cases = [r for r in documented if r["note"] != "as written"]
    out["gate_on_cases_only"] = rates([(flagged(r), r["label"] == "bug") for r in cases])
    out["gate_all_documented"] = rates([(flagged(r), r["label"] == "bug") for r in documented])
    both = [r for r in documented if "formula" in r and "error" not in r["formula"] and "error" not in r["pipeline"]]
    out["on_transcribed"] = {
        "items": len(both),
        "gate": rates([(flagged(r), r["label"] == "bug") for r in both]),
        "formula_question": rates([(r["formula"]["p_ok"] < GATE, r["label"] == "bug") for r in both]),
        "pipeline": rates([(bool(r["pipeline"]["findings"]), r["label"] == "bug") for r in both]),
    }
    caught = [r for r in both if r["label"] == "bug" and flagged(r)]
    out["explanation"] = {
        "caught_bugs": len(caught),
        "with_a_finding": sum(bool(r["pipeline"]["findings"]) for r in caught),
        "finding_names_bug_kind": sum(
            any(f["kind"] in EXPLAINS.get(r["bug"], set()) for f in r["pipeline"]["findings"]) for r in caught
        ),
    }
    kinds: dict[str, list[int]] = {}
    for r in documented:
        if r["label"] == "bug":
            kinds.setdefault(r["bug"], []).append(int(flagged(r)))
    out["gate_recall_by_bug"] = {k: f"{sum(v)}/{len(v)}" for k, v in sorted(kinds.items())}
    toks = sum(r["gate"]["tokens"] for r in ok)
    out["gate_cost"] = {
        "input_tokens_per_rule": round(toks / len(ok)),
        "usd_now": round(toks * PRICE_NOW, 5),
        "usd_standard": round(toks * PRICE_STANDARD, 5),
        "latency_p50": round(statistics.median(r["gate"]["latency"] for r in ok), 3),
        "latency_max": round(max(r["gate"]["latency"] for r in ok), 3),
    }
    ptoks = sum(r["pipeline"]["tokens"] for r in both) + sum(r["formula"]["tokens"] for r in both)
    out["other_tokens"] = ptoks
    out["requested_model"] = Q.MODEL
    out["served_by"] = sorted({r["gate"]["served_by"] for r in ok} | {r["pipeline"]["served_by"] for r in both})
    return out


async def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("paths", nargs="+")
    ap.add_argument("--out", required=True)
    ap.add_argument("--concurrency", type=int, default=8)
    args = ap.parse_args()
    its = [it for p in args.paths for it in items(Path(p))]
    sem = asyncio.Semaphore(args.concurrency)
    t0 = time.perf_counter()
    async with AsyncTypeSafeClient(model=Q.MODEL) as client:
        recs = await asyncio.gather(*(one(client, sem, it) for it in its))
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "items.jsonl").write_text("".join(json.dumps(r, default=str) + "\n" for r in recs))
    summary = summarise(recs) | {"wall_s": round(time.perf_counter() - t0, 2)}
    (out / "summary.json").write_text(json.dumps(summary, indent=1))
    for r in recs:
        if "error" in r["gate"]:
            continue
        mark = "ok" if flagged(r) == (r["label"] == "bug") else "XX"
        print(f"{mark} {r['gate']['p_ok']:.2f} {r['label']:5} {r['bug'] or '':17} {r['doc']:9} {r['id']}")
    print(json.dumps(summary, indent=1))


if __name__ == "__main__":
    asyncio.run(main())
