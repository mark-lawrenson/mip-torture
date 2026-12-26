"""reach2.py OUT JOBS FILE...: which models hold ordered times. Text only: nothing is solved, no optimum is read. One JSON line a model.
time = non-binary column. A row with two times of opposite coefficients and binaries says t_j - t_i >= w. An ARC i->j has w > 0 once one binary takes a value, whatever the others do.
A (chosen arcs, CUT-73 kind 1): arcs with y = 1 whose binaries sit in an at-most-one row for each head (in) or each tail (out). Then x(A(S)) <= |S| - 1 for a set S of such times.
B (ordered pairs, kind 2): a pair of times with an arc-like row in both directions (w > 0 once its strongest binary is set and none of the others hurts, and not without it). By what decides the order:
  one   the same binary in both directions (HighsMachineSchedSeparator reads these if the row has three entries)
  two   two literals of which a row with nothing else in it asks for at least one
  opt   two literals that help the same row together with others (optional jobs, or several dimensions)
  none  two binaries without such a row
clique = the largest greedy clique of the pairs of kinds one, two, opt; free = its times without a finite range"""
import collections, gzip, json, os, sys, time
from multiprocessing import Pool
def read(p):
    kind = {}; rows = collections.defaultdict(list); rhs = {}; rng = {}; s = None; lo = {}; up = {}; integer = set(); on = False; neg = set()
    f = gzip.open(p, 'rt', errors='replace') if p.endswith('gz') else open(p, errors='replace')
    for l in f:
        if l[0] == '*' or not l.strip(): continue
        if l[0] not in ' \t': s = l.split()[0].upper(); continue
        t = l.split()
        if s == 'COLUMNS':
            if len(t) >= 3 and "MARKER" in t[1]: on = 'INTORG' in l; continue
            if on: integer.add(t[0])
            for i in range(1, len(t) - 1, 2):
                v = float(t[i + 1])
                if v: rows[t[i]].append((t[0], v))
        elif s == 'ROWS': kind[t[1]] = t[0].upper()
        elif s in ('RHS', 'RANGES'):
            t = t[1:] if len(t) % 2 else t; d = rhs if s == 'RHS' else rng
            for i in range(0, len(t) - 1, 2): d[t[i]] = float(t[i + 1])
        elif s == 'BOUNDS':
            k = t[0].upper()
            if k in ('FR', 'MI', 'PL', 'BV'): c = t[2] if len(t) > 2 else t[1]; v = 0.0
            else: c, v = (t[2], float(t[3])) if len(t) > 3 else (t[1], float(t[2]))
            if k == 'BV': lo[c], up[c] = 0.0, 1.0; integer.add(c)
            elif k == 'FR': lo[c] = -1e30; up[c] = 1e30
            elif k == 'MI': lo[c] = -1e30
            elif k == 'PL': up[c] = 1e30
            else:
                if k in ('LI', 'UI'): integer.add(c)
                if k in ('UP', 'UI', 'FX'): up[c] = v
                if k in ('LO', 'LI', 'FX'): lo[c] = v
    obj = next((r for r in kind if kind[r] == 'N'), None); out = []
    for r, e in rows.items():
        k = kind.get(r)
        if k in (None, 'N'): continue
        b = rhs.get(r, 0.0); L, U = (b, b) if k == 'E' else (-1e30, b) if k == 'L' else (b, 1e30)
        if r in rng:
            g = rng[r]
            if k == 'E': L, U = (b, b + g) if g > 0 else (b + g, b)
            elif k == 'L': L = b - abs(g)
            else: U = b + abs(g)
        out.append((r, e, L, U))
    B = {c for c in integer if lo.get(c, 0.0) == 0.0 and up.get(c, 1.0 if c not in lo else 1e30) == 1.0}
    return out, B, lo, up, integer, len(kind) - 1, len({c for r in rows.values() for c, _ in r})
def scan(p):
    t0 = time.time(); name = os.path.basename(p).split('.mps')[0]
    try: rows, B, lo, up, I, m, n = read(p)
    except Exception as e: return dict(file=name, error=repr(e)[:90])
    amo = collections.defaultdict(set); atleast = {}; arcs = collections.defaultdict(dict); order = collections.defaultdict(dict); times = set(); three = collections.Counter(); link = collections.defaultdict(list); cand = []
    for q, (r, e, L, U) in enumerate(rows):
        o = [x for x in e if x[0] not in B]
        if not o:
            if len(e) >= 2 and all(v == e[0][1] for _, v in e) and e[0][1] > 0 and U < 1.5 * e[0][1]:
                for c, _ in e: amo[c].add(q)
            continue
        if len(o) != 2 or len(e) < 3 or len(e) > 60 or o[0][1] != -o[1][1]: continue
        a = abs(o[0][1]); b = [(c, v / a) for c, v in e if c in B]
        for s, rr in ((1, L), (-1, -U)):
            if rr < -1e20: continue
            j, i = (o[0][0], o[1][0]) if s * o[0][1] > 0 else (o[1][0], o[0][0]); w0 = rr / a; hurt = sum(max(0.0, s * v) for _, v in b)   # t_j - t_i >= w0 - sum s v y
            if hurt < w0: continue                                   # an arc without any binary
            best = w0 + max(max(0.0, -s * v) for _, v in b)   # its strongest binary set, the harmful ones out of the way
            if best <= 1e-9: continue
            times |= {i, j}
            for c, v in b:
                v *= s
                for z, w in ((1, w0 - v - (hurt - max(0.0, v))), (0, w0 - (hurt - max(0.0, v)))):
                    if w > 1e-9: arcs[i, j][c, z] = max(w, arcs[i, j].get((c, z), 0))
            c, v = max(b, key=lambda x: abs(x[1])); order[i, j][c, 0 if s * v > 0 else 1] = len(e); three[len(e)] += 1
    # A
    into = collections.defaultdict(set); outof = collections.defaultdict(set); A = {}
    for (i, j), d in arcs.items():
        for (c, z), w in d.items():
            if z: into[j].add(c); outof[i].add(c); A[i, j] = min(w, A.get((i, j), 1e30))
    def one(d): return {t for t, cs in d.items() if len(cs) >= 2 and set.intersection(*(amo.get(c, set()) for c in cs))}
    ain, aout = one(into), one(outof); best = max((ain, aout), key=len); inside = [e for e in A if e[0] in best and e[1] in best]
    g = {}
    def f(x):
        while g.setdefault(x, x) != x: x = g[x]
        return x
    for i, j in inside: g[f(i)] = f(j)
    size = collections.Counter(f(x) for e in set(inside) for x in e and {e[0], e[1]}); comp = collections.defaultdict(set)
    for i, j in inside: comp[f(i)] |= {i, j}
    back = sum((j, i) in A for i, j in inside)
    # B
    pairs = {}; want = {}; first = {}
    for (i, j), d in order.items():
        if i < j and (j, i) in order:
            x, y = d, order[j, i]
            if any((c, 1 - z) in y for c, z in x): pairs[i, j] = 'one'
            else:
                pairs[i, j] = 'none'
                for a in x:
                    for b in y: want[frozenset((a[0], b[0]))] = (i, j, a[1], b[1]); first[frozenset((a[0], b[0]))] = a[0]
    if want:
        inv = collections.defaultdict(set)
        for k in want:
            for c in k: inv[c].add(k)
        for r, e, L, U in rows:
            if len(e) > 400: continue
            v = dict(e); hit = {k for c in v if c in inv for k in inv[c] if all(x in v for x in k)}
            for k in hit:
                i, j = want[k][:2]; a, b = (v[x] for x in k)
                c1, c2 = k
                za, zb = want[k][2:] if first[k] == c1 else want[k][:1:-1]
                kind = None
                for s, low in ((1, L), (-1, -U)):
                    if low < -1e20: continue
                    x, y = s * a * (1 if za else -1), s * b * (1 if zb else -1); low -= sum(s * v[c] for c, z in ((c1, za), (c2, zb)) if not z)   # in terms of the literals
                    if x > 0 and y > 0: kind = 'two' if len(e) == 2 and low > 1e-9 else 'opt' if len(e) > 2 else kind
                if kind and pairs[i, j] != 'two': pairs[i, j] = kind
    nb = collections.defaultdict(set)
    for (i, j), k in pairs.items():
        if k != 'none': nb[i].add(j); nb[j].add(i)
    K = []
    for x in sorted(nb, key=lambda x: -len(nb[x]))[:40]:
        Q = [x]; C = set(nb[x])
        while C: y = max(C, key=lambda c: (len(nb[c] & C), c)); Q.append(y); C &= nb[y]
        if len(Q) > len(K): K = Q
    kinds = collections.Counter(pairs.values()); inK = collections.Counter(k for (i, j), k in pairs.items() if i in K and j in K)
    return dict(file=name, rows=m, cols=n, times=len(times), A_nodes=len(best), A_by='in' if best is ain else 'out', A_arcs=len(inside), A_back=back, A_parts=sorted((len(c) for c in comp.values()), reverse=True)[:6], arcs1=len(A), B=dict(kinds), clique=len(K), K=dict(inK), free=sum(up.get(x, 1e30) >= 1e20 for x in K), width=dict(three.most_common(3)), sec=round(time.time() - t0, 1))
if __name__ == '__main__':
    out, jobs = sys.argv[1], int(sys.argv[2]); F = sys.argv[3:]
    if F[0].startswith('@'): F = open(F[0][1:]).read().split()
    done = {json.loads(l)['file'] for l in open(out)} if os.path.exists(out) else set(); F = [f for f in F if os.path.basename(f).split('.mps')[0] not in done]; F.sort(key=os.path.getsize)
    with Pool(jobs, maxtasksperchild=1) as P, open(out, 'a') as h:
        for r in P.imap_unordered(scan, F): h.write(json.dumps(r) + '\n'); h.flush()
    print('read', len(F))
