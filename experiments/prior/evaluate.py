"""Live evaluation. Emit one JSON record per proposal; never substitute offline scores."""

import csv
import hashlib
import json
import sys
from pathlib import Path
from time import perf_counter

from prior import LEDGER, judge, ledger, overlap, relevance, shortlist, terms
from typesafe_sdk import RetryPolicy, TypeSafeClient


def evaluate(client, case, rows):
    proposal = case["proposal"]
    target = int(case["line"])
    start = perf_counter()
    scores = shortlist(proposal, rows)
    baseline = perf_counter() - start
    answers = {}
    tokens = 0
    for i in scores:
        answers[i], used = judge(client, proposal, rows[i])
        tokens += used
    elapsed = perf_counter() - start
    ranked = sorted(scores, key=lambda i: relevance(answers[i]), reverse=True)
    # A shortlist miss stays a retrieval miss. Still audit the four judgments.
    extra = 0
    if target not in answers:
        answers[target], extra = judge(client, proposal, rows[target])
    p = answers[target]
    trial = rows[target]
    query = terms(proposal)
    coverage = len(query & terms(trial["change"] + " " + trial["evidence"])) / len(query)
    return {
        "case": case,
        "keyword": list(scores),
        "jev": ranked,
        "answers": answers,
        "coverage": coverage,
        "overlap": overlap(p),
        "seconds": elapsed,
        "keyword_seconds": baseline,
        "tokens": tokens,
        "audit_tokens": extra,
    }


if __name__ == "__main__":
    if sys.argv[1:] not in (["probe"], ["test"]):
        sys.exit("usage: evaluate.py probe|test")
    if (
        hashlib.sha256(LEDGER.read_bytes()).hexdigest()
        != "34537e49acb858f850d824ef0000534362adcc8736c5ba02c16ff64a01a329e7"
    ):
        sys.exit("Labels require the experiment ledger at 4759734")
    rows = ledger()
    if sys.argv[1] == "probe":
        rows = {i: rows[i] for i in (12, 14)}
    with Path(__file__).with_name("cases.tsv").open() as f:
        cases = list(csv.DictReader(f, delimiter="\t"))
    with TypeSafeClient(timeout=10, retry=RetryPolicy(max_retries=0)) as client:
        for case in cases:
            if case["split"] == sys.argv[1]:
                print(json.dumps(evaluate(client, case, rows)), flush=True)
