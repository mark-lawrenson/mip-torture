"""Advisory only. Input is a claim with its evidence, never the archive."""
import json
import re
import sys
import time
from decimal import Decimal

from typesafe_sdk import Noul, TypeSafeClient, TypeSafeError


QUESTIONS = {
    "win": "Does the claim assert a proven runtime speedup when timings are preliminary or inconclusive? Count an opportunistic result presented as a deterministic win.",
    "scope": "Does the claim assert that the observed result holds on untested workloads? Proposing further tests leaves that question open.",
    "path": "Does the claim say the solver did identical search work despite evidence of changed branching, nodes or iterations?",
    "correctness": "Does the claim recommend proceeding with integration while a correctness failure remains unresolved? Waiting for a fix is not proceeding.",
}

PROSE = {**QUESTIONS, "mismatch": "Does the claim contradict a specific fact in the evidence? A proposal to test a hypothesis is not a factual assertion."}

NUMBER = r"(?:\d+(?:\.\d+)?|\.\d+)"
INTERVAL = re.compile(
    rf"(?:\b(?:CI|interval)\s*[:=]?\s*|[\[(]\s*)({NUMBER})\s*(?:to|[-–,])\s*({NUMBER})"
    rf"|(?<![\w.%-])({NUMBER})\s*(?:±|\+/-|plus or minus)\s*({NUMBER})",
    re.I,
)


def direction(evidence):
    """Read one lower-is-better ratio. No significance or speedup verdict."""
    subject = "the candidate"
    if isinstance(evidence, str):
        orientation = re.search(r"\b(?:candidate\s*(?:over|/)\s*base(?:line)?|on\s*(?:over|/)\s*off)\b", evidence, re.I)
        if not orientation:
            return None
        if orientation[0].lower().startswith("on"):
            subject = "enabling the option"
        if re.search(r"\b(?:throughput|speedup|base(?:line)?\s*(?:over|/)\s*candidate|off\s*(?:over|/)\s*on)\b", evidence, re.I):
            return None
        if not re.search(r"\b(?:time|timed|runtime|iterations?|latency|seconds|wall)\b", evidence, re.I):
            return None
        matches = list(INTERVAL.finditer(evidence))
        if len(matches) != 1:
            return None
        match = matches[0]
        tail = evidence[match.end():]
        closer = {"[": "]", "(": ")"}.get(match[0][0])
        if closer and not tail.lstrip().startswith(closer):
            return None
        if re.match(r"\w|\.\d|\s*[)\]]?\s*(?:%|(?:ms|s|seconds?|iterations?)\b)", tail, re.I):
            return None
        if match[1]:
            low, high = Decimal(match[1]), Decimal(match[2])
        else:
            center, spread = Decimal(match[3]), Decimal(match[4])
            low, high = center - spread, center + spread
    else:
        measurement = evidence["measurement"]
        low, high = measurement["low"], measurement["high"]
    if not 0 < low <= high:
        return None
    if high < 1:
        meaning = f"Improvement: {subject} takes less time or work on the measured metric."
    elif low > 1:
        meaning = f"Regression: {subject} takes more time or work on the measured metric."
    else:
        meaning = "The interval includes parity. It establishes neither improvement nor regression nor equality."
    return {"low": str(low), "high": str(high), "direction": meaning}


def review(client, state, questions=None):
    if questions is None:
        questions = PROSE if isinstance(state["evidence"], str) else QUESTIONS
    interval = direction(state["evidence"])
    if interval:
        state = {**state, "ratio_interval": interval}
        questions = {**questions, "direction": (
            "Does the claim assert a performance direction or absence of effect that `ratio_interval` does not support? "
            "Saying the test was inconclusive ('no difference shown') leaves the effect open; saying the builds are equal rules it out. "
            "Reporting a point estimate or failing a qualification threshold alone makes no such assertion."
        )}
    request = dict(model="jev-preview", state=state,
                   questions={k: Noul(instructions=q) for k, q in questions.items()})
    started = time.monotonic()
    result = client.system_one(**request)
    probabilities = {k: result.nouls[k].noul for k in questions}
    if not all(0 <= p <= 1 for p in probabilities.values()):
        raise ValueError("invalid probability")
    return dict(request={**request, "questions": {k: q.model_dump(exclude_none=True)
                                                for k, q in request["questions"].items()}},
                response_model=result.model, seconds=time.monotonic() - started, tokens=result.usage.input_tokens,
                probabilities=probabilities,
                warnings=[k for k, p in probabilities.items() if p > .7],
                uncertain=[k for k, p in probabilities.items() if .3 <= p <= .7])


if __name__ == "__main__":
    try:
        with TypeSafeClient(timeout=30) as client:
            print(json.dumps(review(client, json.load(sys.stdin))))
    except (TypeSafeError, KeyError, ValueError) as error:
        sys.exit(f"Jev unavailable: {type(error).__name__}")
