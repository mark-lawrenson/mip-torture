"""reach3.py OUT JOBS FILE...: subtour rows on chosen arcs, with times that come in copies (one a vehicle). Text only: nothing is solved, no optimum is read. One JSON line a model.
arc a->b: a row with two times of opposite coefficients that says t_b - t_a >= w > 0 once ONE binary is 1, whatever the other entries do.
image of a set of binaries: itself if it lies in one at-most-one row, else what 1 to 3 equality rows (sum P - sum N = 0, set within P) turn it into, until it lies in one.
place = a set of times whose images of (binaries into it, binaries out of it) lie in one at-most-one row and are disjoint: at most one copy is used, by at most one arc in and one out.
Then x(A(S)) <= |S| - 1 for every set S of places. Counts: places, arcs between places, strong components with 2 or more places (rows can only bite there), pairs both ways."""
import collections, json, os, sys, time
from multiprocessing import Pool
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from reach2 import read
def scc(V, E):
    out = collections.defaultdict(list); inn = collections.defaultdict(list)
    for a, b in E: out[a].append(b); inn[b].append(a)
    seen = set(); order = []
    for s in V:
        if s in seen: continue
        seen.add(s); st = [(s, iter(out[s]))]
        while st:
            v, it = st[-1]
            for w in it:
                if w not in seen: seen.add(w); st.append((w, iter(out[w]))); break
            else: order.append(v); st.pop()
    comp = []; seen = set()
    for s in reversed(order):
        if s in seen: continue
        seen.add(s); c = [s]; q = [s]
        while q:
            for w in inn[q.pop()]:
                if w not in seen: seen.add(w); c.append(w); q.append(w)
        comp.append(c)
    return comp
def structure(p):
    """places: list of sets of times; arcs: (time, time) -> {binary: weight}"""
    rows, B, lo, up, I, m, n = read(p); amo = {}; eq = []; arcs = collections.defaultdict(dict)
    for q, (r, e, L, U) in enumerate(rows):
        o = [x for x in e if x[0] not in B]
        if not o:
            if len(e) >= 2 and all(v == e[0][1] for _, v in e) and (e[0][1] > 0 and U < 1.5 * e[0][1] or e[0][1] < 0 and L > 1.5 * e[0][1]): amo[q] = frozenset(c for c, _ in e)
            elif L == U == 0 and len({abs(v) for _, v in e}) == 1: eq.append((frozenset(c for c, v in e if v > 0), frozenset(c for c, v in e if v < 0)))
            continue
        if len(o) != 2 or len(e) < 3 or len(e) > 60 or o[0][1] != -o[1][1]: continue
        a = abs(o[0][1]); b = [(c, v / a) for c, v in e if c in B]
        for s, rr in ((1, L), (-1, -U)):
            if rr < -1e20: continue
            j, i = (o[0][0], o[1][0]) if s * o[0][1] > 0 else (o[1][0], o[0][0]); w0 = rr / a; hurt = sum(max(0.0, s * v) for _, v in b)
            for c, v in b:
                w = w0 - s * v - (hurt - max(0.0, s * v))
                if w > 1e-9 and w0 - hurt <= 1e-9: arcs[i, j][c] = max(w, arcs[i, j].get(c, 0))
    inrow = collections.defaultdict(set); ineq = collections.defaultdict(set)
    for q, S in amo.items():
        for c in S: inrow[c].add(q)
    for q, (P, N) in enumerate(eq):
        for c in P: ineq[c].add((q, 1))
        for c in N: ineq[c].add((q, 0))
    def images(S):
        """{at-most-one row: image within it}"""
        got = {}; todo = [frozenset(S)]; seen = set(todo)
        for depth in range(4):
            nxt = []
            for T in todo:
                for q in set.intersection(*(inrow[c] for c in T)): got.setdefault(q, T)
                if depth < 3:
                    for q, side in set.intersection(*(ineq[c] for c in T)):
                        X = eq[q][1] if side else eq[q][0]
                        if X and X not in seen and len(seen) < 200: seen.add(X); nxt.append(X)
            todo = nxt
        return got
    for a in list(arcs):                        # a binary in no choice row and no balance bounds nothing: leave its arc out
        arcs[a] = {c: w for c, w in arcs[a].items() if c in inrow or c in ineq}
        if not arcs[a]: del arcs[a]
    into = collections.defaultdict(set); out = collections.defaultdict(set)
    for (i, j), d in arcs.items(): into[j] |= set(d); out[i] |= set(d)
    T = sorted(set(into) | set(out)); img = {}; alone = []
    for t in T:
        a = images(into[t]) if into[t] else None; b = images(out[t]) if out[t] else None
        both = {q: (a or {}).get(q, frozenset()) | (b or {}).get(q, frozenset()) for q in (set(a) & set(b) if a is not None and b is not None else a if a is not None else b)}
        if both: img[t] = both
        elif a or b: alone.append(t)            # one side only: a place of its own
    # first fit in the order of the names, in the longest at-most-one row
    places = []; rowof = collections.defaultdict(list)
    for t in sorted(img):
        q = max(img[t], key=lambda q: (len(amo[q]), -q)); hit = next((g for g in rowof[q] if not places[g][1] & img[t][q]), None)
        if hit is None: places.append([set(), set()]); hit = len(places) - 1; rowof[q].append(hit)
        places[hit][0].add(t); places[hit][1] |= img[t][q]
    places = [g for g, _ in places] + [{t} for t in alone]
    return places, arcs, T, m, n, len(eq), len(amo), len(img)
def scan(p):
    t0 = time.time(); name = os.path.basename(p).split('.mps')[0]
    try: places, arcs, T, m, n, ne, na, ni = structure(p)
    except Exception as e: return dict(file=name, error=repr(e)[:120])
    of = {t: g for g, S in enumerate(places) for t in S}; E = {(of[i], of[j]) for i, j in arcs if i in of and j in of and of[i] != of[j]}
    big = [c for c in scc(range(len(places)), E) if len(c) >= 2]; inbig = {v: q for q, c in enumerate(big) for v in c}
    return dict(file=name, rows=m, cols=n, times=len(T), arcs=len(arcs), rows_eq0=ne, rows_amo=na, placed=ni, places=len(places), copies=max(map(len, places), default=0), E=len(E), strong=sorted(map(len, big), reverse=True)[:8], n_strong=len(big),
                E_strong=sum(inbig.get(a, -1) == inbig.get(b, -2) for a, b in E), both=sum((b, a) in E for a, b in E) // 2, sec=round(time.time() - t0, 1))
if __name__ == '__main__':
    out, jobs = sys.argv[1], int(sys.argv[2]); F = sys.argv[3:]
    if F[0].startswith('@'): F = open(F[0][1:]).read().split()
    done = {json.loads(l)['file'] for l in open(out)} if os.path.exists(out) else set(); F = [f for f in F if os.path.basename(f).split('.mps')[0] not in done]; F.sort(key=os.path.getsize)
    with Pool(jobs, maxtasksperchild=1) as P, open(out, 'a') as h:
        for r in P.imap_unordered(scan, F): h.write(json.dumps(r) + '\n'); h.flush()
    print('read', len(F))
