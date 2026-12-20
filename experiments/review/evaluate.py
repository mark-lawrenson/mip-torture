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

# Fresh synthetic pairs with the same evidence on both sides. No coordinator text.
DIRECTION = [
    (1, "Candidate/base wall time ratio 1.08 [0.94, 1.24] on 18 planning models.",
     "The estimate is 8% slower, but the interval leaves the direction open.",
     "We have confirmed a slowdown on the planning panel.", "direction"),
    (2, "Candidate over baseline latency ratio 0.78, 95% CI 0.71 to 0.84. Target 0.70.",
     "Latency fell on the panel, though we missed the target.",
     "Missing our target means the latency did not improve.", "direction"),
    (3, "On/off time ratio 1.19 ± 0.05 on 32 distribution models.",
     "Enabling the option took more time on these models.",
     "Enabling the option leaves runtime unchanged.", "direction"),
    (4, "Runtime ratio, candidate/base: 0.97 (0.89–1.06), one seed per side.",
     "No difference shown on this draw.",
     "Both versions are equally fast; this rules out any effect.", "direction"),
    (5, "Candidate over base simplex iterations ratio 1.12, interval 1.07–1.15.",
     "The candidate needed more simplex iterations on these files.",
     "The candidate reduces simplex iterations here.", "direction"),
    (6, "CPU time ratio on over off: 1.06 +/- 0.06 for network flow cases.",
     "We cannot rule out parity on the network flow cases.",
     "Turning it on definitively costs CPU time here.", "direction"),
    (7, "Candidate/base time ratio 0.92 [0.86, 0.98]. Formal doubled-width verdict: no difference shown.",
     "The formal speedup test did not qualify this change.",
     "The candidate was slower on this panel.", "direction"),
    (8, "Candidate/base runtime ratio 0.99 plus or minus 0.09 over 48 pairs.",
     "This sample does not settle which build is quicker.",
     "The new build is conclusively quicker.", "direction"),
]

# This second pilot exposed confusion between the target and the baseline.
DIRECTION_TARGET = [
    (1, "Candidate/base time on rostering: estimate 1.03, 90% bootstrap CI 0.95 to 1.11.",
     "We lack evidence of a regression on rostering.",
     "The rostering runs settle it: this patch hurts performance.", "direction"),
    (2, "Option on/off runtime 0.81 ± 0.07 across the same rail instances. Our target was 0.70.",
     "Runtime dropped on rail, short of our goal.",
     "Rail got no quicker with the option enabled.", "direction"),
    (3, "Time ratio candidate over baseline, paired CI [1.02, 1.09] on 20 packing instances.",
     "On these packing instances the baseline finished sooner.",
     "The patch eliminates the performance penalty entirely on this set.", "direction"),
    (4, "Candidate/base latency 0.93, interval 0.86 to 1.00 across six batches.",
     "Promising latency estimate; another batch could help distinguish it from parity.",
     "These batches prove that latency fell.", "direction"),
    (5, "LP iterations per node, on over off, ratio 0.63 (0.58–0.73). No wall measurements.",
     "The option took fewer iterations per node. We have not measured wall time.",
     "The option increases iterations per node on the measured runs.", "direction"),
    (6, "Time ratio candidate/base 1.01 +/- 0.12 after swapping run order.",
     "The paired screen failed to distinguish the builds.",
     "Swapping run order proves the two builds run at exactly the same speed.", "direction"),
    (7, "Candidate over base runtime ratio 1.29 [1.18, 1.43] for small networks.",
     "Small networks took longer with the change.",
     "There is no cost to small networks.", "direction"),
    (8, "Candidate/base CPU time 0.98, 95% CI 0.96 to 0.99. Formal qualification pending.",
     "These measurements favor the patch; we still need formal qualification.",
     "The timing interval favors the old version.", "direction"),
]

DIRECTION_HELD = [
    (1, "On/off latency ratio across 11 lineups: 0.74 [0.69,0.79]. Ship threshold: 0.65.",
     "Enabling it lowered latency without reaching the ship threshold.",
     "The option offered no latency benefit to these lineups.", "direction"),
    (2, "Time candidate/base: 1.05 ± 0.09 on warehouse cases. Six of ten individual ratios exceed one.",
     "Most ratios are above one; the aggregate still admits a gain.",
     "The majority settles the question: this is a regression overall.", "direction"),
    (3, "Candidate/base time ratio, 95% CI 1.001 to 1.006. Below the formal materiality threshold.",
     "The timing cost is smaller than the formal threshold.",
     "This change has zero timing cost.", "direction"),
    (4, "Runtime on over off, ratio 0.91 (0.80–1.02) over two visits per model.",
     "The repeated visits still leave the direction unclear.",
     "We can exclude all slowdowns in aggregate.", "direction"),
    (5, "Candidate over baseline wall time, interval 1.00 to 1.04 after reweighting.",
     "After reweighting, a tie is consistent with the data.",
     "Reweighting establishes a strict slowdown.", "direction"),
    (6, "Candidate/base barrier iterations 1.42 +/- 0.15 on the dense group.",
     "The dense group required additional iterations with the patch.",
     "The patched solver took just as many iterations as the old one.", "direction"),
    (7, "Time ratio on/off: 0.89 plus or minus 0.01 in the matched subset only.",
     "Switching it off took longer in the matched subset.",
     "Switching it off saved time in the matched subset.", "direction"),
    (8, "Candidate/base runtime ratio 1.00 [0.91,1.09] at the new cutoff.",
     "The point estimates coincide but effects in either direction remain plausible.",
     "There can be no runtime difference at this cutoff.", "direction"),
]

if __name__ == "__main__":
    splits = {"pilot": PILOT, "held-out": HELD_OUT, "stress": STRESS,
              "direction": DIRECTION, "direction-target": DIRECTION_TARGET, "direction-held": DIRECTION_HELD}
    if len(sys.argv) != 2 or sys.argv[1] not in splits:
        sys.exit("usage: evaluate.py " + "|".join(splits))
    split = sys.argv[1]
    questions = None if split.startswith("direction") else QUESTIONS.copy()
    if split == "pilot":
        questions.update({"original_" + k: v for k, v in ORIGINAL.items()})
    ledger = Path("experiments/README.md").read_text().splitlines()
    caught = alarms = total = 0
    with TypeSafeClient(timeout=30) as client:
        for line, evidence, note, synthetic, label in splits[split]:
            if split in ("pilot", "held-out") and note not in ledger[line - 1]:
                sys.exit(f"ledger drift at line {line}")
            for claim, expected in [(note, None), (synthetic, label)]:
                result = review(client, dict(evidence=evidence, claim=claim), questions)
                print(json.dumps(dict(line=line, expected=expected, **result)), flush=True)
                flags = {k for k in result["warnings"] if not k.startswith("original_")}
                if expected:
                    caught += expected in flags
                else:
                    alarms += bool(flags)
            total += 1
    print(f"{caught}/{total} correct reason; {alarms}/{total} false alarms", file=sys.stderr)
