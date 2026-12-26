"""subtour.py FILE[.gz] [OUT.mps] : LP bound with the rows x(A(S)) <= |S| - 1 over the places of reach3.structure (text only, no optimum), and the model with the rows that bind at the end.
Separation: grow a set from each strong pair, greedily by the arc values. Also prints the rows by size."""
import sys, os, time, tempfile, collections, gzip, numpy as np, highspy
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from reach3 import structure, scc
p = sys.argv[1]; places, arcs, T, *_ = structure(p); of = {t: g for g, S in enumerate(places) for t in S}
if p.endswith('gz'): q = tempfile.mkdtemp() + '/model.mps'; open(q, 'wb').write(gzip.open(p).read())
else: q = p
h = highspy.Highs(); h.setOptionValue('output_flag', False); h.setOptionValue('threads', 1); h.readModel(q); lp = h.getLp(); ix = {c: i for i, c in enumerate(lp.col_names_)}; n = lp.num_col_
kinds = list(lp.integrality_)
for j in range(n): h.changeColIntegrality(j, highspy.HighsVarType.kContinuous)
A = collections.defaultdict(set)
for (i, j), d in arcs.items():
    if i in of and j in of and of[i] != of[j]: A[of[i], of[j]] |= {ix[c] for c in d}
comp = {v: q for q, c in enumerate(scc(range(len(places)), A)) if len(c) > 1 for v in c}
A = {e: sorted(c) for e, c in A.items() if comp.get(e[0], -1) == comp.get(e[1], -2)}; V = sorted({v for e in A for v in e}); near = collections.defaultdict(set)
for i, j in A: near[i].add(j); near[j].add(i)
def solve(): h.run(); return h.getInfo().objective_function_value, np.array(h.getSolution().col_value)
z, x = solve(); z0 = z; t0 = time.time(); have = {}; print('places', len(V), 'arcs', len(A), 'LP', round(z, 4), flush=True)
for it in range(60):
    X = collections.defaultdict(float)
    for (i, j), c in A.items(): X[frozenset((i, j))] += x[c].sum()
    new = set()
    for e0 in sorted(X, key=X.get, reverse=True)[:150]:
        S = set(e0); f = X[e0]; best = (1e-4, None)
        while True:
            if f - len(S) + 1 > best[0]: best = (f - len(S) + 1, frozenset(S))
            g = [(sum(X.get(frozenset((u, s)), 0) for s in S if s in near[u]), u) for u in set().union(*(near[s] for s in S)) - S]
            if not g or max(g)[0] <= 1e-9: break
            a, u = max(g); S.add(u); f += a
        if best[1] and best[1] not in have: new.add(best[1])
    if not new: break
    for S in new:
        c = sorted({q for (i, j), d in A.items() if i in S and j in S for q in d}); have[S] = c; h.addRow(-1e30, len(S) - 1, len(c), np.array(c, dtype=np.int32), np.ones(len(c)))
    z, x = solve()
    if time.time() - t0 > 40: break
print('rounds', it, 'rows', len(have), 'LP', round(z, 4), 'from', round(z0, 4), 'sizes', dict(collections.Counter(map(len, have))), round(time.time() - t0, 1), 's')
if len(sys.argv) > 2:
    keep = [(S, c) for S, c in have.items() if x[c].sum() > len(S) - 1 - 1e-6]
    g = highspy.Highs(); g.setOptionValue('output_flag', False); g.readModel(q)
    for S, c in keep: g.addRow(-1e30, len(S) - 1, len(c), np.array(c, dtype=np.int32), np.ones(len(c)))
    g.writeModel(sys.argv[2]); print('kept', len(keep))
