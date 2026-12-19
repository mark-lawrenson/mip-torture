"""Read the experiment ledger. Only --jev sends data off the machine."""

import argparse
import math
import os
import re
import sys
from collections import Counter
from pathlib import Path

LEDGER = Path(__file__).resolve().parents[1] / "README.md"
MODEL = "jev-1.16.0"
QUESTIONS = {
    "mechanism": "Does the proposal change the same specific solver operation as the prior trial?",
    "waste": "Do both target the same source of wasted computation?",
    "new": "Does the proposal specify a concrete test condition missing from the prior trial?",
    "repair": "Does the proposed change directly counter a cause of failure recorded in the prior evidence?",
}


def ledger():
    rows = {}
    for line, text in enumerate(LEDGER.read_text().splitlines(), 1):
        if text.startswith("## "):
            break
        if text.startswith("| ") and text.split("|")[1].strip() not in {
            "Decision",
            "---",
            "Direction",
        }:
            decision, change, evidence = text.strip("| ").split(" | ")
            rows[line] = {"decision": decision, "change": change, "evidence": evidence}
    return rows


def terms(text):
    text = re.sub(r"\[([^]]+)\]\([^)]+\)", r"\1", text.lower())
    return set(re.findall(r"[a-z0-9]+", text)) - {
        "a",
        "an",
        "the",
        "in",
        "at",
        "after",
        "for",
        "from",
        "to",
        "only",
        "by",
        "of",
        "on",
        "or",
        "and",
        "as",
        "with",
        "is",
        "it",
        "each",
        "per",
        "that",
        "this",
    }


def shortlist(proposal, rows):
    docs = {i: terms(row["change"] + " " + row["evidence"]) for i, row in rows.items()}
    counts = Counter(t for doc in docs.values() for t in doc)
    weights = {
        t: math.log((1 + len(rows)) / counts[t]) for t in sorted(terms(proposal)) if counts[t]
    }
    scores = {i: sum(w for t, w in weights.items() if t in doc) for i, doc in docs.items()}
    return {i: scores[i] for i in sorted(scores, key=scores.get, reverse=True)[:6] if scores[i]}


def judge(client, proposal, trial):
    from typesafe_sdk import Noul

    response = client.system_one(
        model=MODEL,
        state={"proposal": proposal, "prior": trial},
        questions={k: Noul(instructions=q) for k, q in QUESTIONS.items()},
    )
    p = {k: response.nouls[k].noul for k in QUESTIONS}
    if not all(0 <= value <= 1 for value in p.values()):
        raise ValueError("invalid probability")
    return p, response.usage.input_tokens


def relevance(p):
    # A targeted repair makes a prior failure especially relevant to read.
    return p["mechanism"] + p["waste"] + p["repair"]


def overlap(p):
    return min(p["mechanism"], p["waste"], 1 - p["new"], 1 - p["repair"])


def rerank(proposal, rows, ids):
    if not os.getenv("TYPESAFE_API_KEY"):
        print("No TYPESAFE_API_KEY; using keywords.", file=sys.stderr)
        return {}
    try:
        from typesafe_sdk import RetryPolicy, TypeSafeClient, TypeSafeError
    except ImportError:
        print("Install typesafe-sdk==0.7.6 for Jev; using keywords.", file=sys.stderr)
        return {}

    try:
        with TypeSafeClient(timeout=5, retry=RetryPolicy(max_retries=0)) as client:
            return {i: judge(client, proposal, rows[i])[0] for i in ids}
    except (TypeSafeError, OSError, KeyError, ValueError, TypeError) as error:
        # Never compare partial scores or print request headers from SDK errors.
        print(f"Jev unavailable ({type(error).__name__}); using keywords.", file=sys.stderr)
        return {}


def main():
    parser = argparse.ArgumentParser(prog="mip-torture prior")
    parser.add_argument(
        "--jev", action="store_true", help="send proposal and up to six trials to TypeSafe"
    )
    parser.add_argument("proposal")
    args = parser.parse_args()
    rows = ledger()
    ids = list(shortlist(args.proposal, rows))
    if not ids:
        print("No keyword matches. Try another solver term.")
        return
    answers = rerank(args.proposal, rows, ids) if args.jev else {}
    if answers:
        ids.sort(key=lambda i: relevance(answers[i]), reverse=True)
        print("Jev evidence ranking. Overlap is a review score, not a verdict.")
    else:
        print("Keyword matches")
    for i in ids[:3]:
        row = rows[i]
        print(f"\nexperiments/README.md:{i} [{row['decision']}] {row['change']}")
        if answers:
            p = answers[i]
            print(" ".join(f"{k}={v:.3f}" for k, v in p.items()), f"overlap={overlap(p):.3f}")
        print(row["evidence"])


if __name__ == "__main__":
    main()
