# check.py MODELS OUT...: exact check of each answer. For Optimal: worst primal miss, worst dual miss
# with every column counted, and the exact gap that the duals prove. For Infeasible: exact feasibility
import sys, itertools
from fractions import Fraction as F
inf = float('inf')
def load(f):
    M = {}
    for l in open(f):
        w = l.split(); m, n = int(w[1]), int(w[2])
        v = [inf if z == 'inf' else -inf if z == '-inf' else F(float.fromhex(z)) for z in w[3:]]
        p = 0; parts = []
        for k in (n, n, n, m, m): parts.append(v[p:p + k]); p += k
        M[w[0]] = (m, n, *parts, [v[p + i * n:p + i * n + n] for i in range(m)])
    return M
def solve(B, b):                                   # exact Gauss, None if singular
    k = len(b); T = [r[:] + [q] for r, q in zip(B, b)]
    for c in range(k):
        p = next((i for i in range(c, k) if T[i][c]), None)
        if p is None: return None
        T[c], T[p] = T[p], T[c]; T[c] = [z / T[c][c] for z in T[c]]
        for i in range(k):
            if i != c and T[i][c]: T[i] = [a - T[i][c] * q for a, q in zip(T[i], T[c])]
    return [t[k] for t in T]
def exact(M, room=0):                              # best vertex value within room, None if no vertex
    m, n, c, lo, up, rl, ru, A = M
    G = [[F(int(i == j)) for j in range(n)] for i in range(n)] + A
    L = [z - room if z != -inf else z for z in lo + rl]; U = [z + room if z != inf else z for z in up + ru]
    best = None
    for S in itertools.combinations(range(n + m), n):
        for v in itertools.product(*[sorted({z for z in (L[i], U[i]) if abs(z) != inf}) for i in S]):
            x = solve([G[i] for i in S], list(v))
            if x is None: break
            if all(L[i] <= sum(a * b for a, b in zip(G[i], x)) <= U[i] for i in range(n + m)):
                o = sum(a * b for a, b in zip(c, x)); best = o if best is None or o < best else best
    return best
def cert(M, x, y):
    m, n, c, lo, up, rl, ru, A = M
    act = [sum(a * b for a, b in zip(r, x)) for r in A]
    miss = max([F(0)] + [q for v, l, u in zip(x + act, lo + rl, up + ru) for q in ((l - v) if l != -inf else F(0), (v - u) if u != inf else F(0))])
    d = [c[j] - sum(y[i] * A[i][j] for i in range(m)) for j in range(n)]
    bound, dm = F(0), F(0)
    for q, l, u, v in zip(d + y, lo + rl, up + ru, x + act):
        s = l if q > 0 else u
        if q and abs(s) == inf: dm = max(dm, abs(q)); s = v
        bound += q * s if q else 0
    return miss, dm, sum(a * b for a, b in zip(c, x)) - bound
if __name__ == '__main__':
    M = load(sys.argv[1]); names = {7: 'Opt', 8: 'Inf', 9: 'UnbInf', 10: 'Unb', 4: 'Err', 15: 'Unk'}
    R = {}
    for f in sys.argv[2:]:
        T = {}; bad = []
        for l in open(f):
            w = l.split(); s = int(w[1]); st = names.get(s, str(s)); m, n = M[w[0]][:2]
            if s == 7:
                v = [F(float.fromhex(z)) if 'n' not in z else F(10**30) for z in w[2:]]
                p, q, g = cert(M[w[0]], v[:n], v[n:]); obj = sum(a * b for a, b in zip(M[w[0]][2], v))
                if p > F(2, 10**6): st = 'OPT-MISS'
                if q > F(2, 10**6) : st = 'OPT-DUAL'
                if g > max(1, abs(obj)) * F(1, 10**5): st = 'OPT-GAP' + ('-DUAL' if q > F(2, 10**6) else '')
                if st != 'Opt': bad.append((w[0], st, float(p), float(q), float(g), float(obj)))
            if s == 8:
                e = exact(M[w[0]])
                if e is not None: st = 'FALSE-INF'; bad.append((w[0], st, float(e)))
            T[st] = T.get(st, 0) + 1; R.setdefault(w[0], []).append(st)
        print(f, dict(sorted(T.items())))
        for b in bad[:12]: print('   ', *b)
    if len(sys.argv) > 3:
        P = {}
        for k, v in R.items():
            if len(set(v)) > 1: P.setdefault(tuple(v), []).append(k)
        for k, v in sorted(P.items(), key=lambda z: -len(z[1])): print(len(v), k, v[:4])
