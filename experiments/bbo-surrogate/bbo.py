"""Phase 2: does Jev make a pool-based black-box search reach good candidates sooner?

Each trial draws a pool of candidates and spends a budget of expensive (true)
evaluations on them. Methods:

  random        evaluate in random order
  rf            5 random, then extra-trees UCB on the numeric encoding
  jev_rank      evaluate in order of Jev's holistic Score (no learning)
  jev_rank_dec  evaluate in order of the decomposed Jev answers combined in code
  jev_warm_rf   start from the 5 best by decomposed Jev, then extra-trees UCB
                with the Jev answers as extra features
  jev_filter_rf extra-trees UCB restricted to the top 30% by decomposed Jev,
                started from its 5 best

Jev scores every pool candidate once (one request with the holistic and the
decomposed questions); its cost is reported next to the evaluation counts.
"""

import argparse
import json
import random
import sys
from pathlib import Path

import numpy as np
from sklearn.ensemble import ExtraTreesRegressor

import jev
from domains import all_domains, sample_pool

METHODS = ["random", "rf", "jev_rank", "jev_rank_dec", "jev_warm_rf", "jev_filter_rf"]
INIT, KAPPA, FILTER = 5, 1.0, 0.3


def jev_features(domain, configs):
    responses = jev.ask_many([(domain.state(c), domain.questions(c)) for c in configs], tag=f"bbo:{domain.name}")
    hol = np.array([jev.expected(r["answers"]["holistic"]) for r in responses])
    dec = np.array([domain.decomposed(r["answers"]) for r in responses])
    extra = []
    for r in responses:
        a = r["answers"]
        row = [jev.expected(a[k]) if a[k]["type"] == "score" else a[k]["noul"] for k in sorted(a) if k.startswith("need_")]
        extra.append(row)
    seconds = [r["seconds"] for r in responses]
    tokens = [r["usage"]["input_tokens"] for r in responses]
    return hol, dec, np.array(extra) if extra and extra[0] else np.zeros((len(configs), 0)), seconds, tokens


def ucb_search(X, y_true, budget, start, allowed, rng):
    """Extra-trees UCB over the rows in `allowed`, after evaluating `start`."""
    seen = list(start)
    while len(seen) < budget:
        left = [i for i in allowed if i not in seen] or [i for i in range(len(y_true)) if i not in seen]
        model = ExtraTreesRegressor(n_estimators=50, min_samples_leaf=1, random_state=rng.randrange(1 << 30))
        model.fit(X[seen], y_true[seen])
        per_tree = np.stack([t.predict(X[left]) for t in model.estimators_])
        acq = per_tree.mean(0) + KAPPA * per_tree.std(0)
        seen.append(left[int(np.argmax(acq))])
    return seen


def order_by(score, rng):
    noise = np.array([rng.random() * 1e-9 for _ in score])  # random tie-break
    return list(np.argsort(-(score + noise)))


def trial(domain, configs, hol, dec, extra, budget, seed):
    rng = random.Random(seed)
    y = np.array([domain.true(c) for c in configs])
    X = np.array([domain.features(c) for c in configs])
    XJ = np.hstack([X, hol[:, None], dec[:, None], extra])
    n = len(configs)
    picks = {}
    perm = list(range(n))
    rng.shuffle(perm)
    picks["random"] = perm[:budget]
    picks["rf"] = ucb_search(X, y, budget, perm[:INIT], range(n), rng)
    picks["jev_rank"] = order_by(hol, rng)[:budget]
    by_dec = order_by(dec, rng)
    picks["jev_rank_dec"] = by_dec[:budget]
    picks["jev_warm_rf"] = ucb_search(XJ, y, budget, by_dec[:INIT], range(n), rng)
    top = by_dec[:max(budget, int(FILTER * n))]
    picks["jev_filter_rf"] = ucb_search(X, y, budget, top[:INIT], top, rng)
    hi, med = y.max(), np.median(y)
    top_k = set(np.argsort(-y)[:max(1, n // 100)])
    out = {}
    for m, seq in picks.items():
        best = np.maximum.accumulate(y[seq])
        # 0 at the pool's best; 1 at its median candidate; above 1 when worse than the median.
        regret = (hi - best) / (hi - med) if hi > med else np.zeros_like(best)
        hit = next((t + 1 for t, i in enumerate(seq) if i in top_k), None)
        out[m] = dict(regret=regret.tolist(), hit_top1pct=hit)
    return out


def summarise(domain_name, results, budget, cost):
    rows = {}
    for m in METHODS:
        R = np.array([r[m]["regret"] for r in results])
        hits = [r[m]["hit_top1pct"] for r in results]
        rows[m] = {f"regret@{t}": [float(R[:, t - 1].mean()), float(R[:, t - 1].std(ddof=1) / np.sqrt(len(R)))]
                   for t in (1, 5, 10, budget)}
        rows[m]["mean_regret_auc"] = float(R.mean())
        rows[m]["found_top1pct"] = float(np.mean([h is not None for h in hits]))
        found = [h for h in hits if h is not None]
        rows[m]["median_evals_to_top1pct"] = float(np.median(found)) if found else None
    return {"domain": domain_name, "trials": len(results), "budget": budget, "methods": rows, "jev": cost}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("domains", nargs="+")
    parser.add_argument("--trials", type=int, default=30)
    parser.add_argument("--pool", type=int, default=200)
    parser.add_argument("--budget", type=int, default=25)
    parser.add_argument("--out", type=Path, default=Path(__file__).parent / "runs" / "bbo.jsonl")
    args = parser.parse_args()
    ds = all_domains()
    for name in args.domains:
        d = ds[name]
        before = dict(jev.TOTALS)
        if name == "highs":
            universe = d.pool()
        else:
            universe = sample_pool(d, 600, seed=11)
        hol, dec, extra, seconds, tokens = jev_features(d, universe)
        spent = {k: jev.TOTALS[k] - before[k] for k in before}
        # Cached answers keep the tokens and latency of the call that fetched them.
        cost = dict(new_calls=spent["calls"], usd_all_candidates=float(np.sum(tokens)) * jev.PRICE_PER_TOKEN,
                    usd_per_trial_pool=float(np.mean(tokens)) * (len(universe) if name == "highs" else args.pool) * jev.PRICE_PER_TOKEN,
                    tokens_per_candidate=float(np.mean(tokens)), seconds_per_call_median=float(np.median(seconds)),
                    seconds_per_call_p95=float(np.percentile(seconds, 95)), candidates=len(universe))
        results = []
        for t in range(args.trials):
            rng = random.Random(1000 + t)
            idx = list(range(len(universe))) if name == "highs" else rng.sample(range(len(universe)), args.pool)
            pick = lambda a: a[idx]
            results.append(trial(d, [universe[i] for i in idx], pick(hol), pick(dec), extra[idx], args.budget, 2000 + t))
        summary = summarise(name, results, args.budget, cost)
        with args.out.open("a") as f:
            f.write(json.dumps(summary) + "\n")
        print(json.dumps(summary, indent=1), flush=True)
    print("total", jev.cost(), file=sys.stderr)
