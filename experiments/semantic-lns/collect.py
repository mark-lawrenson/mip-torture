"""Collect a directed trade similarity matrix once, outside the solver."""

import hashlib
import json
import sys
from pathlib import Path
from random import Random
from time import monotonic

from demo import MODEL, questions
from typesafe_sdk import RetryPolicy, TypeSafeClient

# Four jobs per trade. The index within this list never goes into the state.
JOBS = (
    "Install a new circuit breaker",
    "Replace a burnt wall socket",
    "Run wiring for a ceiling light",
    "Test the building's earthing system",
    "Unblock a bathroom drain",
    "Replace a leaking kitchen tap",
    "Connect a toilet to the soil pipe",
    "Fix a burst water supply line",
    "Hang a hardwood door",
    "Build a fitted bookcase",
    "Repair a wooden staircase",
    "Fit timber skirting boards",
    "Repoint a brick chimney",
    "Build a garden wall from bricks",
    "Replace crumbling mortar in a stone wall",
    "Lay concrete blocks for a garage wall",
    "Apply primer to bedroom walls",
    "Repaint a metal railing",
    "Roll emulsion onto a plaster ceiling",
    "Strip flaking paint from window frames",
    "Recharge refrigerant in an air conditioner",
    "Clean a furnace blower assembly",
    "Repair a heat pump compressor",
    "Balance airflow in ventilation ducts",
)


def request(i):
    partners = [j for j in range(len(JOBS)) if j != i]
    Random(i).shuffle(partners)
    qs = questions(JOBS, partners)
    return {"model": MODEL, "state": {"anchor_job": JOBS[i]}, "questions": qs}


def fingerprint(payload):
    return hashlib.sha256(
        json.dumps(payload, default=lambda q: q.model_dump()).encode()
    ).hexdigest()


def load(path):
    rows = []
    for i, line in enumerate(path.read_text().splitlines()):
        record = json.loads(line)
        if record["sha256"] != fingerprint(request(i)):
            raise ValueError(f"Request changed at anchor {i}")
        rows.append(
            [0 if i == j else record["scores"][f"job_{j}"] for j in range(len(JOBS))]
        )
    return rows


if __name__ == "__main__":
    path = Path(sys.argv[1])
    start = len(load(path)) if path.exists() else 0
    with (
        TypeSafeClient(retry=RetryPolicy(max_retries=0)) as client,
        path.open("a") as output,
    ):
        for i in range(start, len(JOBS)):
            payload = request(i)
            print(json.dumps(payload, default=lambda q: q.model_dump()), flush=True)
            before = monotonic()
            reply = client.system_one(**payload)
            row = {
                "sha256": fingerprint(payload),
                "seconds": monotonic() - before,
                "tokens": reply.usage.input_tokens,
                "scores": {k: reply.nouls[k].noul for k in payload["questions"]},
            }
            print(json.dumps(row), file=output, flush=True)
