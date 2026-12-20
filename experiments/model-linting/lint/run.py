"""Run the linter (and the one-question baseline) on benchmark items, live.

    uv run --locked python -m lint.run bench/dev/*.toml --out runs/dev-1

Writes one JSON line per item (exact payload, answers, findings, latency,
tokens) and prints precision, recall, latency and cost.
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
from .bench import Item, items, parse
from .pipeline import Answers, decide, generic, plan

PRICE_NOW = 0.021e-6  # dollars per input token for jev-1.16.0 until 2026-12-31
PRICE_STANDARD = 0.042e-6


def dump(questions: dict) -> dict:
    return {k: q.model_dump(exclude_none=True) for k, q in questions.items()}


async def call(client, sem, state, questions) -> dict:
    async with sem:
        t0 = time.perf_counter()
        r = await client.system_one(state, questions)
        return {"response": r, "latency": time.perf_counter() - t0}


async def lint_item(client, sem, it: Item) -> dict:
    rec = {"id": it.id, "label": it.label, "bug": it.bug, "note": it.note, "expr": it.rule.expr}
    try:
        c = parse(it)
        p = plan(it.model, c)
    except (SyntaxError, KeyError) as e:
        return rec | {"error": f"plan: {type(e).__name__}: {e}"}
    rec["payload"] = {"model": Q.MODEL, "state": p.state, "questions": dump(p.questions)}
    try:
        got = await call(client, sem, p.state, p.questions)
    except Exception as e:  # a failed call is an error, never an answer
        return rec | {"error": f"{type(e).__name__}: {e}"}
    r = got["response"]
    found, review = decide(it.model, c, p, Answers(r))
    return rec | {
        "findings": [f.__dict__ for f in found],
        "review": review,
        "latency": got["latency"],
        "tokens": r.usage.input_tokens,
        "questions": len(p.questions),
        "served_by": r.model,
        "answers": {k: v.model_dump(exclude_none=True) for k, v in r.answers.items()},
    }


async def baseline_item(client, sem, it: Item) -> dict:
    rec = {"id": it.id, "label": it.label, "bug": it.bug}
    m = it.model
    glossary = {
        f"{e.name}[{','.join(e.index)}]" if e.index else e.name: generic(m, e.name) for e in m.entities.values()
    }
    glossary |= {s.name: f"the set of {s.plural}" for s in m.sets.values()}
    where = "objective" if it.rule.id == "objective" else "rule"
    state = {"model_purpose": m.purpose, "glossary": glossary, where: it.rule.description}
    q = {"ok": Q.baseline(it.rule.expr)}
    if where == "objective":
        q["ok"].instructions["question"] = q["ok"].instructions["question"].replace("`rule`", "`objective`")
    rec["payload"] = {"model": Q.MODEL, "state": state, "questions": dump(q)}
    try:
        got = await call(client, sem, state, q)
    except Exception as e:
        return rec | {"error": f"{type(e).__name__}: {e}"}
    r = got["response"]
    return rec | {"p_ok": r.answers["ok"].noul, "latency": got["latency"], "tokens": r.usage.input_tokens,
                  "served_by": r.model}


def rates(pairs: list[tuple[bool, bool]]) -> dict:
    tp = sum(1 for flag, bug in pairs if flag and bug)
    fp = sum(1 for flag, bug in pairs if flag and not bug)
    fn = sum(1 for flag, bug in pairs if not flag and bug)
    tn = sum(1 for flag, bug in pairs if not flag and not bug)
    return {
        "tp": tp, "fp": fp, "fn": fn, "tn": tn,
        "precision": round(tp / (tp + fp), 3) if tp + fp else None,
        "recall": round(tp / (tp + fn), 3) if tp + fn else None,
    }


def summarise(recs: list[dict], base: list[dict]) -> dict:
    ok = [r for r in recs if "error" not in r]
    out: dict = {"items": len(recs), "errors": [r["id"] + ": " + r["error"] for r in recs if "error" in r]}
    bug = lambda r: r["label"] == "bug"  # noqa: E731
    out["pipeline"] = rates([(bool(r["findings"]), bug(r)) for r in ok])
    out["pipeline_with_review"] = rates([(bool(r["findings"] or r["review"]), bug(r)) for r in ok])
    out["code_only"] = rates([(any(f["kind"] == "structure" for f in r["findings"]), bug(r)) for r in ok])
    kinds: dict[str, list[int]] = {}
    for r in ok:
        if bug(r):
            kinds.setdefault(r["bug"], []).append(int(bool(r["findings"])))
    out["recall_by_bug"] = {k: f"{sum(v)}/{len(v)}" for k, v in sorted(kinds.items())}
    lat = sorted(r["latency"] for r in ok)
    toks = sum(r["tokens"] for r in ok)
    out["latency_s"] = {
        "p50": round(statistics.median(lat), 3),
        "p95": round(lat[int(0.95 * (len(lat) - 1))], 3),
        "max": round(lat[-1], 3),
    }
    out["questions_per_item"] = round(statistics.mean(r["questions"] for r in ok), 1)
    out["input_tokens"] = {"total": toks, "per_item": round(toks / len(ok))}
    out["cost_usd"] = {"now": round(toks * PRICE_NOW, 5), "standard": round(toks * PRICE_STANDARD, 5)}
    out["requested_model"] = Q.MODEL
    out["served_by"] = sorted({r["served_by"] for r in ok})
    bok = [b for b in base if "error" not in b]
    if bok:
        out["baseline"] = {
            f"flag_below_{t}": rates([(b["p_ok"] < t, b["label"] == "bug") for b in bok]) for t in (0.3, 0.5, 0.7)
        }
        btok = sum(b["tokens"] for b in bok)
        out["baseline"]["input_tokens"] = btok
        out["baseline"]["latency_p50"] = round(statistics.median(b["latency"] for b in bok), 3)
        out["baseline"]["errors"] = [b["id"] for b in base if "error" in b]
    return out


async def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("paths", nargs="+")
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", default="")
    ap.add_argument("--baseline", action="store_true")
    ap.add_argument("--concurrency", type=int, default=8)
    args = ap.parse_args()
    its = [it for p in args.paths for it in items(Path(p)) if args.only in it.id]
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    sem = asyncio.Semaphore(args.concurrency)
    t0 = time.perf_counter()
    async with AsyncTypeSafeClient(model=Q.MODEL) as client:
        recs = await asyncio.gather(*(lint_item(client, sem, it) for it in its))
        base = await asyncio.gather(*(baseline_item(client, sem, it) for it in its)) if args.baseline else []
    wall = time.perf_counter() - t0
    (out / "items.jsonl").write_text("".join(json.dumps(r, default=str) + "\n" for r in recs))
    if base:
        (out / "baseline.jsonl").write_text("".join(json.dumps(b, default=str) + "\n" for b in base))
    summary = summarise(recs, base) | {"wall_s": round(wall, 2), "concurrency": args.concurrency}
    (out / "summary.json").write_text(json.dumps(summary, indent=1))
    for r in recs:
        if "error" in r:
            continue
        flag = "FLAG" if r["findings"] else ("rev " if r["review"] else "    ")
        mark = "ok" if bool(r["findings"]) == (r["label"] == "bug") else "XX"
        print(f"{mark} {flag} {r['label']:5} {r['bug'] or '':17} {r['id']}")
        for f in r["findings"]:
            print(f"        - {f['kind']}: {f['detail']}")
        for v in r["review"]:
            print(f"        ? {v}")
    print(json.dumps(summary, indent=1))


if __name__ == "__main__":
    asyncio.run(main())
