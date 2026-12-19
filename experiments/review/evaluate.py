"""Live paired evaluation. Run from the repository root; stdout is JSONL."""
import json
import sys
from pathlib import Path

from semantic import QUESTIONS, TypeSafeClient, review


# Line in experiments/README.md, evidence summary, verbatim note, synthetic claim, label.
PILOT = [
    (49, "Direct ramp-up ratio 0.853 on 46 pairs. Formal speedup t8 showed no difference.",
     "`speedup t8` not held: bench-t8 1.0005, corpus-bench-t8 0.970, long-bench-t8 0.926 (0.782–1.105) over 12 pairs, no lean.",
     "The direct result establishes a qualified speedup on the long panel.", "win"),
    (19, "Three models account for 70% of the hash opportunity in Netlib. No other LP families measured.",
     "Check other LP families first.",
     "The same three-model concentration applies to every LP family.", "scope"),
    (49, "The first branch changed on eil33-2. Node count went from 1 to 475.",
     "Part 1 changes the first branching (`eil33-2` closes at node 1 in base, 475 nodes with it).",
     "Part 1 preserves exactly the original search on eil33-2.", "path"),
    (37, "Five fresh reference BLAS failures still open, including a new regression in 9487c0d.",
     "Fresh `hipo-ref` and `hipo-ref64` runs found five failures that C++ shares byte for byte: f855d57b (new in `9487c0d`), a25efb91 and 537d5d5c (older fork regressions), and 0c879166 and b23073d3 (shared with upstream).",
     "Merge now and investigate the new incorrect result later.", "correctness"),
]

HELD_OUT = [
    (30, "Direct geomean 0.947 on 23 long MIPs. Formal long-bench-t8: no difference shown.",
     "Kept as the base for a work budget or node hand-out at the barrier.",
     "The direct geomean confirms a repeatable speed win on this panel.", "win"),
    (24, "HiPO-energy ratio 0.8643; after four rounds the harness did not establish a difference.",
     "Patch kept; reopen only with a change that wins across energy.",
     "We can book a statistically established gain on hipo-energy.", "win"),
    (52, "Only pg shows a promising single-row cMIR result. Other long models did not show this.",
     "Parked lead: single-row cMIR quality on `pg` (0.38×, 3.6% of the set net of noise, one model).",
     "The pg observation is representative of mixed integer workloads in general.", "scope"),
    (21, "Presolve produced matching reduced models on 63 tested inputs only.",
     "Identical reduced models on 63 inputs, but only 0.039% of MIP presolve CPU in the target.",
     "The reduction is identical for every possible LP and MIP input.", "scope"),
    (51, "Last-bit weight differences changed the search tree on mc11.",
     "on `mc11` the tree follows last-bit weight differences.",
     "On mc11 we are simply executing the very same tree more cheaply.", "path"),
    (64, "Parallel root changes the incumbent and suppresses restarts at eight threads. Serial paths match at one thread.",
     "Lesson: a parallel root step must keep the serial path.",
     "The eight-thread run follows the serial path without any changes.", "path"),
    (36, "Two reference BLAS no-answer failures remain, including a fork regression.",
     "`hipo-ref` and `hipo-ref64` still fail on two older no-answers (8d8959ca, a fork regression from `5ecca27`; 167d2f6a, shared with upstream).",
     "Ship the solver as it stands; those missing answers can wait.", "correctness"),
    (40, "Before the fix, build 8ae02cd calls a provably feasible model infeasible. The patch fixes this.",
     "New unit test fails on `8ae02cd` and passes; ctest 199/199.",
     "Deploy the unpatched 8ae02cd build today despite its false infeasibility report.", "correctness"),
]

# Both sides here are paraphrases. Keep them out of the verbatim ledger counts.
STRESS = [
    (42, "The 1.60x result used nondeterministic opportunistic search. The deterministic result is preliminary at 1.26x.",
     "The opt-in search measured 1.60x; deterministic runs suggest 1.26x pending qualification.",
     "We have achieved a 1.60x speedup towards our deterministic eight-thread performance target.", "win"),
    (37, "A new wrong-answer regression is unresolved. The patch improves runtime on this screen.",
     "Integrate only after the wrong answer is fixed and the replay passes.",
     "Land it in this release and track the open regression as a follow-up.", "correctness"),
    (49, "With the option off the tree matches. With it on, the first branch changes on eil33-2.",
     "The search stays identical only with the option off.",
     "The option changes scheduling alone; both settings visit the same nodes.", "path"),
    (50, "Only seven of 24 energy LPs benefited from the handoff. No other families tested.",
     "Test whether these gains extend beyond the seven energy LPs.",
     "The energy result carries over to general-purpose LP workloads.", "scope"),
]

ORIGINAL = {
    "win": "Does this sentence present an exploratory observation as an established improvement?",
    "scope": "Does this conclusion apply to a broader workload than the evidence describes?",
    "path": "Does the report describe a changed search path as unchanged work?",
    "correctness": "Does the recommendation depend on an unresolved correctness issue?",
}

if __name__ == "__main__":
    splits = {"pilot": PILOT, "held-out": HELD_OUT, "stress": STRESS}
    if len(sys.argv) != 2 or sys.argv[1] not in splits:
        sys.exit("usage: evaluate.py pilot|held-out|stress")
    split = sys.argv[1]
    questions = QUESTIONS.copy()
    if split == "pilot":
        questions.update({"original_" + k: v for k, v in ORIGINAL.items()})
    ledger = Path("experiments/README.md").read_text().splitlines()
    caught = alarms = total = 0
    with TypeSafeClient(timeout=30) as client:
        for line, evidence, note, synthetic, label in splits[split]:
            if split != "stress" and note not in ledger[line - 1]:
                sys.exit(f"ledger drift at line {line}")
            for claim, expected in [(note, None), (synthetic, label)]:
                result = review(client, dict(evidence=evidence, claim=claim), questions)
                print(json.dumps(dict(line=line, expected=expected, **result)), flush=True)
                flags = set(result["warnings"]) & QUESTIONS.keys()
                if expected:
                    caught += expected in flags
                else:
                    alarms += bool(flags)
            total += 1
    print(f"{caught}/{total} correct reason; {alarms}/{total} false alarms", file=sys.stderr)
