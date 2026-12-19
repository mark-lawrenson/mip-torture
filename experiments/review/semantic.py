"""Advisory only. Input is a claim with its evidence, never the archive."""
import json
import sys
import time

from typesafe_sdk import Noul, TypeSafeClient, TypeSafeError


QUESTIONS = {
    "win": "Does the claim assert a proven runtime speedup when timings are preliminary or inconclusive? Count an opportunistic result presented as a deterministic win.",
    "scope": "Does the claim assert that the observed result holds on untested workloads? Proposing further tests leaves that question open.",
    "path": "Does the claim say the solver did identical search work despite evidence of changed branching, nodes or iterations?",
    "correctness": "Does the claim recommend proceeding with integration while a correctness failure remains unresolved? Waiting for a fix is not proceeding.",
}


def review(client, state, questions=QUESTIONS):
    request = dict(model="jev-1.16.0", state=state,
                   questions={k: Noul(instructions=q) for k, q in questions.items()})
    started = time.monotonic()
    result = client.system_one(**request)
    probabilities = {k: result.nouls[k].noul for k in questions}
    if not all(0 <= p <= 1 for p in probabilities.values()):
        raise ValueError("invalid probability")
    return dict(request={**request, "questions": {k: q.model_dump(exclude_none=True)
                                                for k, q in request["questions"].items()}},
                seconds=time.monotonic() - started, tokens=result.usage.input_tokens,
                probabilities=probabilities,
                warnings=[k for k, p in probabilities.items() if p > .7],
                uncertain=[k for k, p in probabilities.items() if .3 <= p <= .7])


if __name__ == "__main__":
    try:
        state = json.load(sys.stdin)
        questions = QUESTIONS.copy()
        if isinstance(state["evidence"], str):
            questions["mismatch"] = "Does the claim contradict a specific fact in the evidence? A proposal to test a hypothesis is not a factual assertion."
        with TypeSafeClient(timeout=30) as client:
            print(json.dumps(review(client, state, questions)))
    except (TypeSafeError, KeyError, ValueError) as error:
        sys.exit(f"Jev unavailable: {type(error).__name__}")
