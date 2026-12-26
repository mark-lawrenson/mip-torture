"""read_tours.py FILE...: part 1 of LINES.md (CUT-79). One file a seed. Geometric mean over the models of (LP iterations + 10) with the rows over without; with several files the interval by t over the seeds. An answer that failed is printed.
First look: 5 seeds, 95%. Second and last look (addendum in LINES.md): seeds 9901 to 9920 alone, 97.5%. It is met only if all 20 seeds have 20 models, no answer failed and the whole interval is below 0.70"""
import json, math, os, sys
T = {5: (95, 2.776), 20: (97.5, 2.4334)}; L = []; N = []; failed = 0   # seeds: level, quantile of t
for p in sys.argv[1:]:
    R = [json.loads(l) for l in open(p) if l.startswith('{')]; X = [r for r in R if r.get('event') == 'timing']; bad = [r for r in X if any(s not in ('solved', 'unsolved', 'stopped') for s in r['states'])]; q = []
    for r in X:
        a, b = r['lp_iterations']
        if a is None or b is None: bad.append(r); continue
        q.append(math.log((b + 10) / (a + 10)))
    m = sum(q) / len(q); L.append(m); N.append(len(q)); failed += len(bad); S = [''.join(s[0] for s in r['states']) for r in X]
    print(f"{p}: {len(q)} models, ratio {math.exp(m):.3f}, off/on states {S}, seconds {sum(r['seconds'][0] for r in X):.0f} / {sum(r['seconds'][1] for r in X):.0f}, failed {len(bad)}", *[json.dumps(r)[:300] for r in bad[:5]])
    print('  ', *(f"{r['lp_iterations'][0]}>{r['lp_iterations'][1]}" for r in X))
if len(L) in T:
    n = len(L); level, t = T[n]; m = sum(L) / n; h = t * math.sqrt(sum((x - m) ** 2 for x in L) / (n - 1) / n); print(f'{n} seeds: {math.exp(m):.3f}, {level}% interval {math.exp(m - h):.3f} to {math.exp(m + h):.3f}, failed answers {failed}; the line wants the whole interval below 0.70')
    if n == 20: whole = sorted(os.path.basename(p) for p in sys.argv[1:]) == [f'tours.{k}.jsonl' for k in range(9901, 9921)] and N == [20] * 20; print('SECOND LOOK:', 'NOT COMPLETE, no verdict' if not whole and not failed else 'MET' if whole and not failed and math.exp(m + h) < 0.70 else 'MISSED')
elif len(L) > 1: print(len(L), 'seeds: no interval is defined for this number')
