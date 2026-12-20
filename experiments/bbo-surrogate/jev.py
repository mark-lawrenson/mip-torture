"""The only module that calls TypeSafe. Every request and response is logged.

`ask_many` sends requests concurrently and returns answers in request order.
`cached` keys answers by the exact request, so a candidate scored once is not
paid for again; repeatability tests pass `fresh=True` to bypass it.
A failed call raises: it is never read as an answer.
"""

import gzip
import hashlib
import json
import os
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from time import monotonic

from typesafe_sdk import TypeSafeClient

MODEL = os.environ.get("JEV_MODEL", "jev-latest")
PRICE_PER_TOKEN = 0.042 / 1e6  # USD per input token (docs.typesafe.ai/go/models, Dec 2026)
HERE = Path(__file__).parent
LOG = Path(os.environ.get("JEV_LOG", HERE / "runs" / "calls.jsonl"))
CACHE = HERE / "runs" / "cache.jsonl"

_lock = threading.Lock()
_client = None
_cache = None
TOTALS = {"calls": 0, "cached": 0, "input_tokens": 0, "seconds": 0.0}


def _key(request):
    return hashlib.sha256(json.dumps(request, sort_keys=True).encode()).hexdigest()


def _load_cache():
    global _cache
    with _lock:  # threads of ask_many must not see a half-loaded cache
        if _cache is None:
            cache = {}
            packed = CACHE.with_suffix(".jsonl.gz")  # the committed copy
            if not CACHE.exists() and packed.exists():
                CACHE.write_bytes(gzip.decompress(packed.read_bytes()))
            if CACHE.exists():
                for line in CACHE.read_text().splitlines():
                    row = json.loads(line)
                    cache[row["key"]] = row["response"]
            _cache = cache
    return _cache


def ask(state, questions, fresh=False, tag=""):
    """One request. Returns the response as a plain dict (model, answers, usage, seconds)."""
    global _client
    request = {"model": MODEL, "state": state, "questions": questions}
    key = _key(request)
    cache = _load_cache()
    if not fresh and key in cache:
        with _lock:
            TOTALS["cached"] += 1
        return cache[key]
    with _lock:
        if _client is None:
            _client = TypeSafeClient(model=MODEL)
    start = monotonic()
    response = _client.system_one(state=state, questions=questions)
    seconds = monotonic() - start
    answers = {k: v.model_dump() for k, v in response.answers.items()}
    out = {"model": response.model, "answers": answers, "usage": response.usage.model_dump(), "seconds": seconds}
    with _lock:
        TOTALS["calls"] += 1
        TOTALS["input_tokens"] += out["usage"]["input_tokens"]
        TOTALS["seconds"] += seconds
        LOG.parent.mkdir(parents=True, exist_ok=True)
        with LOG.open("a") as f:
            f.write(json.dumps({"tag": tag, "key": key, "request": request, "response": out}) + "\n")
        if not fresh:
            cache[key] = out
            with CACHE.open("a") as f:
                f.write(json.dumps({"key": key, "response": out}) + "\n")
    return out


def ask_many(requests, fresh=False, tag="", workers=16):
    """requests: list of (state, questions). Returns responses in the same order."""
    with ThreadPoolExecutor(workers) as pool:
        return list(pool.map(lambda r: ask(r[0], r[1], fresh=fresh, tag=tag), requests))


def cost():
    return dict(TOTALS, usd=TOTALS["input_tokens"] * PRICE_PER_TOKEN)


def expected(score_answer):
    """Expected level of a Score answer, from its level probabilities."""
    return sum(int(k) * p for k, p in score_answer["probabilities"].items())
