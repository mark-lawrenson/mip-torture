"""Phase 1: is Jev consistent enough to stand in for an objective?

For each domain: repeatability of identical requests, invariance to field order,
isolated against bundled scoring, agreement with the true objective,
monotonicity under single-attribute edits, and for pairwise Nouls: order bias,
antisymmetry, transitivity and calibration.
"""

import argparse
import itertools
import json
import sys
from pathlib import Path

import numpy as np
from scipy.stats import kendalltau, spearmanr

import jev
from domains import all_domains, sample_pool

N, REPEATS, BASES, PAIR_N = 40, 3, 8, 16


def candidates(domain):
    if domain.name == "highs":
        return domain.pool()[:N]
    return sample_pool(domain, N, seed=7)


def bundled_request(domain, configs):
    states = [domain.state(c) for c in configs]
    shared = {k: v for k, v in states[0].items() if all(s[k] == v for s in states)}
    item = next(k for k in states[0] if k not in shared)
    state = {**shared, "candidates": {f"c{i:02d}": s[item] for i, s in enumerate(states)}}
    questions = {}
    for i, c in enumerate(configs):
        questions[f"c{i:02d}"] = domain.questions(c, subject=f"candidates.c{i:02d}")["holistic"]
    return state, questions


def rho(a, b):
    return float(spearmanr(a, b)[0])


def premise(domain):
    configs = candidates(domain)
    truth = np.array([domain.true(c) for c in configs])
    tag = f"premise:{domain.name}"
    out = {"domain": domain.name, "n": len(configs)}

    # Repeatability: identical requests sent REPEATS times.
    reps = [jev.ask_many([(domain.state(c), domain.questions(c)) for c in configs], fresh=True, tag=tag)
            for _ in range(REPEATS)]
    hol = np.array([[jev.expected(r["answers"]["holistic"]) for r in rep] for rep in reps])
    dec = np.array([[domain.decomposed(r["answers"]) for r in rep] for rep in reps]) if domain.needs or domain.name == "highs" else None
    out["repeat_sd_holistic"] = float(hol.std(axis=0, ddof=1).mean())
    out["holistic_range"] = [float(hol.mean(0).min()), float(hol.mean(0).max())]
    out["repeat_rank_rho"] = float(np.mean([rho(hol[i], hol[j]) for i, j in itertools.combinations(range(REPEATS), 2)]))
    out["identical_answer_share"] = float(np.mean([all(json.dumps(reps[0][k]["answers"], sort_keys=True) ==
                                                       json.dumps(reps[i][k]["answers"], sort_keys=True)
                                                       for i in range(1, REPEATS)) for k in range(len(configs))]))
    out["validity_holistic_rho"] = rho(hol.mean(0), truth)
    out["validity_holistic_tau"] = float(kendalltau(hol.mean(0), truth)[0])
    out["validity_single_call_rho"] = float(np.mean([rho(h, truth) for h in hol]))
    if dec is not None:
        out["repeat_sd_decomposed"] = float(dec.std(axis=0, ddof=1).mean())
        out["validity_decomposed_rho"] = rho(dec.mean(0), truth)
        out["repeat_rank_rho_decomposed"] = float(np.mean([rho(dec[i], dec[j]) for i, j in itertools.combinations(range(REPEATS), 2)]))

    # Presentation: the same candidate with its fields in reverse order.
    var = jev.ask_many([(domain.state(c, variant=True), domain.questions(c)) for c in configs], fresh=True, tag=tag)
    hv = np.array([jev.expected(r["answers"]["holistic"]) for r in var])
    out["order_rank_rho"] = rho(hv, hol[0])
    out["order_mean_abs_shift"] = float(np.abs(hv - hol.mean(0)).mean())

    # Bundled: all candidates in one state, one question each.
    state, questions = bundled_request(domain, configs)
    b = jev.ask(state, questions, fresh=True, tag=tag)
    hb = np.array([jev.expected(b["answers"][f"c{i:02d}"]) for i in range(len(configs))])
    out["bundled_rank_rho_vs_isolated"] = rho(hb, hol.mean(0))
    out["bundled_validity_rho"] = rho(hb, truth)
    out["bundled_input_tokens"] = b["usage"]["input_tokens"]
    out["isolated_input_tokens_per_candidate"] = float(np.mean([r["usage"]["input_tokens"] for r in reps[0]]))

    # Monotonicity: single-attribute edits of BASES candidates. A Jev step counts as
    # agreeing when it moves the same way as the truth; steps within the repeat SD are "flat".
    bases = configs[:BASES]
    edits = [(i, e) for i, c in enumerate(bases) for e in domain.edits(c)]
    er = jev.ask_many([(domain.state(e), domain.questions(e)) for _, e in edits], tag=tag)
    noise = out["repeat_sd_holistic"]
    rows = []
    for (i, e), r in zip(edits, er):
        dt = domain.true(e) - truth[i]
        dj = jev.expected(r["answers"]["holistic"]) - hol[:, i].mean()
        dd = domain.decomposed(r["answers"]) - dec[:, i].mean() if dec is not None else None
        rows.append((dt, dj, dd))
    rows = np.array([(a, b, np.nan if c is None else c) for a, b, c in rows])
    moved = np.abs(rows[:, 0]) >= np.quantile(np.abs(rows[:, 0]), 0.5)  # the larger half of true steps
    out["mono_edits"] = int(moved.sum())
    out["mono_agree_holistic"] = float(np.mean(np.sign(rows[moved, 1]) == np.sign(rows[moved, 0])))
    out["mono_flat_holistic"] = float(np.mean(np.abs(rows[moved, 1]) <= noise))
    out["mono_step_rho_holistic"] = rho(rows[:, 1], rows[:, 0])
    if dec is not None:
        out["mono_agree_decomposed"] = float(np.mean(np.sign(rows[moved, 2]) == np.sign(rows[moved, 0])))
        out["mono_step_rho_decomposed"] = rho(rows[:, 2], rows[:, 0])

    # Pairwise Nouls: every pair of PAIR_N candidates, both orders in one request, twice.
    sub = list(range(PAIR_N))
    pairs = list(itertools.combinations(sub, 2))

    def pq():
        return {"a_better": {"type": "noul", "instructions": domain.pair_q[0]},
                "b_better": {"type": "noul", "instructions": domain.pair_q[1]}}

    prs = [jev.ask_many([(domain.pair_state(configs[i], configs[j]), pq()) for i, j in pairs], fresh=True, tag=tag)
           for _ in range(2)]
    pab = np.array([[r["answers"]["a_better"]["noul"] for r in rep] for rep in prs])
    pba = np.array([[r["answers"]["b_better"]["noul"] for r in rep] for rep in prs])
    # Swapped presentation: the same pair with b shown first, once.
    sw = jev.ask_many([(domain.pair_state(configs[j], configs[i]), pq()) for i, j in pairs], fresh=True, tag=tag)
    sab = np.array([r["answers"]["b_better"]["noul"] for r in sw])  # P(i better), i shown second
    psym = (pab.mean(0) + (1 - pba.mean(0))) / 2
    out["pair_repeat_sd"] = float(pab.std(axis=0, ddof=1).mean())
    out["pair_sum_mean"] = float((pab + pba).mean())  # 1.0 if antisymmetric; > 1 leans to yes
    out["pair_antisym_err"] = float(np.abs(pab + pba - 1).mean())
    out["pair_position_shift"] = float(np.abs(pab.mean(0) - sab).mean())  # same question, other position
    out["pair_first_bias"] = float((pab.mean(0) - sab).mean())  # + means the first-shown plan is favoured
    dt = np.array([truth[i] - truth[j] for i, j in pairs])
    decided = dt != 0
    y = (dt[decided] > 0).astype(float)
    p = psym[decided]
    out["pair_decided"] = int(decided.sum())
    out["pair_accuracy"] = float(np.mean((p > 0.5) == (y > 0.5)))
    out["pair_accuracy_raw_single"] = float(np.mean((pab[0][decided] > 0.5) == (y > 0.5)))
    out["pair_brier"] = float(np.mean((p - y) ** 2))
    bins = np.clip((p * 5).astype(int), 0, 4)
    out["pair_calibration"] = [dict(bin=f"{b / 5:.1f}-{(b + 1) / 5:.1f}", n=int((bins == b).sum()),
                                    mean_p=float(p[bins == b].mean()), observed=float(y[bins == b].mean()))
                               for b in range(5) if (bins == b).any()]
    out["pair_ece"] = float(sum((bins == b).sum() * abs(p[bins == b].mean() - y[bins == b].mean())
                                for b in range(5) if (bins == b).any()) / len(p))
    score_diff = np.array([hol[:, i].mean() - hol[:, j].mean() for i, j in pairs])
    out["pair_agrees_with_score"] = float(np.mean(np.sign(psym - 0.5) == np.sign(score_diff)))
    # Transitivity of the majority tournament and strong stochastic transitivity.
    P = np.full((PAIR_N, PAIR_N), 0.5)
    for (i, j), q in zip(pairs, psym):
        P[i, j], P[j, i] = q, 1 - q
    cyclic = sst = sst_n = 0
    for a, b, c in itertools.permutations(sub, 3):
        if P[a, b] > 0.5 and P[b, c] > 0.5:
            sst_n += 1
            if P[a, c] < 0.5:
                cyclic += 1
            if P[a, c] < max(P[a, b], P[b, c]):
                sst += 1
    triads = len(list(itertools.combinations(sub, 3)))
    out["cyclic_triads"] = cyclic // 3  # each cycle is counted once per starting vertex
    out["cyclic_triad_share"] = cyclic / 3 / triads
    out["sst_violation_share"] = sst / sst_n if sst_n else None
    out["truth_ties_in_pairs"] = int((~decided).sum())
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("domains", nargs="+")
    parser.add_argument("--out", type=Path, default=Path(__file__).parent / "runs" / "premise.jsonl")
    args = parser.parse_args()
    ds = all_domains()
    for name in args.domains:
        before = dict(jev.TOTALS)
        result = premise(ds[name])
        spent = {k: jev.TOTALS[k] - before[k] for k in before}
        result["jev"] = dict(spent, usd=spent["input_tokens"] * jev.PRICE_PER_TOKEN,
                             mean_seconds=spent["seconds"] / max(1, spent["calls"]))
        with args.out.open("a") as f:
            f.write(json.dumps(result) + "\n")
        print(json.dumps(result, indent=1), flush=True)
    print("total", jev.cost(), file=sys.stderr)
