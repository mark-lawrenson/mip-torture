"""Controls for the one-question baseline on the held-out set.

no_desc: the description is replaced by a neutral line, so only the formula is judged.
swapped: each original valid formula is paired with another rule's description from the same model.
Run from experiments/model-linting: uv run --locked python -m lint.controls bench/heldout/*.toml
"""
import asyncio, json, sys
from dataclasses import replace
from pathlib import Path


from typesafe_sdk import AsyncTypeSafeClient
from lint import questions as Q
from lint.bench import items
from lint.run import baseline_item, rates

OUT = Path("results/controls")


async def main():
    its = [it for p in sys.argv[1:] for it in items(Path(p))]
    sem = asyncio.Semaphore(8)
    nodesc = [replace(it, rule=replace(it.rule, description="(no description given)")) for it in its]
    swapped = []
    for p in sys.argv[1:]:
        orig = [it for it in items(Path(p)) if it.note == "as written" and it.rule.id != "objective"]
        for k, it in enumerate(orig):
            other = orig[(k + 1) % len(orig)]
            swapped.append(replace(it, rule=replace(it.rule, description=other.rule.description), label="bug", bug="swapped"))
    async with AsyncTypeSafeClient(model=Q.MODEL) as c:
        a = await asyncio.gather(*(baseline_item(c, sem, it) for it in nodesc))
        b = await asyncio.gather(*(baseline_item(c, sem, it) for it in swapped))
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "nodesc.jsonl").write_text("".join(json.dumps(r) + "\n" for r in a))
    (OUT / "swapped.jsonl").write_text("".join(json.dumps(r) + "\n" for r in b))
    print("no description:", rates([(r["p_ok"] < 0.5, r["label"] == "bug") for r in a]))
    print("swapped descriptions flagged below 0.5:", sum(r["p_ok"] < 0.5 for r in b), "of", len(b))
    print("tokens", sum(r["tokens"] for r in a + b))


if __name__ == "__main__":
    asyncio.run(main())
