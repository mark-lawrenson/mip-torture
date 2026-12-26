"""check.py MODEL.mps[.gz] SOLUTION : an exact audit of the point in a HiGHS raw solution file, by the tolerances of crates/kernel/src/tol.rs.
Every literal of the model and every printed value is read as its exact decimal value. Prints one JSON line; `ok` is false for a wrong point.
A row or bound may be missed by 1e-6, or as a recorded violation by 1e-6 * max(1, |side|, largest |a x|); an integer by 1e-5; the objective by 1e-9 * size."""
import gzip, json, re, sys
from fractions import Fraction as Q
INF = None
def number(t):
    if t.lower().lstrip('+-') in ('inf', 'infinity', '1e30', '1e+30', '1.0e+30', '1e31'): return INF
    v = Q(t.replace('D', 'E').replace('d', 'e')); return INF if abs(v) >= Q(10) ** 30 else v
def read_mps(path):
    """Columns are split at blanks (free MPS), as HiGHS reads these files. An integer column between markers without any bound is binary."""
    sense, obj, offset = 1, None, Q(0); kind, order = {}, []; cols, cost, integer = {}, {}, set(); rhs, rng = {}, {}; lo, up, bounded = {}, {}, set(); sec = None; inint = False
    for l in (gzip.open if path.endswith('.gz') else open)(path, 'rt', errors='replace'):
        if l.startswith('*') or not l.strip(): continue
        w = l.split()
        if not l[0].isspace():
            sec = w[0].upper()
            if sec == 'OBJSENSE' and len(w) > 1: sense = -1 if w[1].upper().startswith('MAX') else 1
            if sec == 'ENDATA': break
            continue
        if sec == 'OBJSENSE': sense = -1 if w[0].upper().startswith('MAX') else 1
        elif sec == 'ROWS':
            if w[0].upper() == 'N': obj = obj or w[1]; kind[w[1]] = 'N'
            else: kind[w[1]] = w[0].upper(); order.append(w[1])
        elif sec == 'COLUMNS':
            if "'MARKER'" in l: inint = 'INTORG' in l; continue
            c = cols.setdefault(w[0], []); integer.update([w[0]] if inint else [])
            for r, v in zip(w[1::2], w[2::2]):
                if r == obj: cost[w[0]] = cost.get(w[0], 0) + number(v)
                elif kind[r] != 'N': c.append((r, number(v)))
        elif sec in ('RHS', 'RANGES'):
            if len(w) % 2: w = w[1:]
            for r, v in zip(w[::2], w[1::2]):
                if r == obj: offset = -number(v) if sec == 'RHS' else offset
                elif kind.get(r) != 'N': (rhs if sec == 'RHS' else rng)[r] = number(v)
        elif sec == 'BOUNDS':
            t = w[0].upper(); novalue = t in ('FR', 'MI', 'PL', 'BV')
            c, v = (w[2] if len(w) > 2 else w[1], None) if novalue else (w[-2], number(w[-1]))
            if novalue and c not in cols: c = w[1]
            bounded.add(c)
            if t in ('LI', 'UI', 'BV', 'SC', 'SI'): integer.add(c)
            if t in ('SC', 'SI'): raise SystemExit('semi-continuous column')
            if t in ('LO', 'LI'): lo[c] = v
            elif t in ('UP', 'UI'):
                up[c] = v
                if v is not INF and v < 0 and c not in lo: lo[c] = INF
            elif t == 'FX': lo[c] = up[c] = v
            elif t == 'FR': lo[c] = up[c] = INF
            elif t == 'MI': lo[c] = INF
            elif t == 'PL': up[c] = INF
            elif t == 'BV': lo[c], up[c] = Q(0), Q(1)
    for c in integer - bounded: up[c] = Q(1)
    sides = {}
    for r in order:
        b = rhs.get(r, Q(0)); k = kind[r]; R = rng.get(r)
        L, U = (b, b) if k == 'E' else (INF, b) if k == 'L' else (b, INF)
        if R is not None:
            if k == 'E': L, U = (b, b + R) if R >= 0 else (b + R, b)
            elif k == 'L': L = b - abs(R)
            else: U = b + abs(R)
        sides[r] = (L, U)
    return sense, cols, cost, offset, integer, {c: (lo.get(c, Q(0)), up.get(c, INF)) for c in cols}, sides
def size(model): return len(model[6]), len(model[1]), sum(map(len, model[1].values())), len(model[4])
def read_solution(path):
    t = open(path).read(); m = re.search(r'# Primal solution values\n(\w+)\nObjective (\S+)\n(?:\w+ \S+\n)*# Columns (\d+)\n', t)
    if re.search(r'# Primal solution values\nNone\n', t): return None, None
    if not m: raise ValueError(f'{path} is not a solution file that this can read')   # never take it for a file without a point
    L = t[m.end():].split('\n')[:int(m[3])]; return Q(m[2]), {a: Q(b) for a, b in (l.rsplit(' ', 1) for l in L)}
def rounds(model, x):
    """Does the point hold with its integers rounded and nothing else changed, by the same limits? One that doesn't may live on the integrality tolerance alone
    (6 units through an arc whose binary is 2.5e-7) and proves nothing. Returns None or the worst row or bound that breaks."""
    sense, cols, cost, offset, integer, bounds, sides = model
    act = dict.fromkeys(sides, Q(0)); size = dict.fromkeys(sides, Q(0)); worst = (Q(0), None)
    def miss(name, L, U, v, s):
        nonlocal worst
        for d, side in ((L - v if L is not INF else 0, L), (v - U if U is not INF else 0, U)):
            if d > worst[0] and d > Q(1, 10**6) * max(1, abs(side), s): worst = (d, name)
    for c, v in x.items():
        if c in integer: v = Q(round(v))
        miss(c, *bounds[c], v, Q(0))
        if v:
            for r, a in cols[c]: act[r] += a * v; size[r] = max(size[r], abs(a * v))
    for r, (L, U) in sides.items(): miss(r, L, U, act[r], size[r])
    return None if worst[1] is None else f'{worst[1]} by {float(worst[0]):.3g}'
def audit(model, solution):
    objective, x = read_solution(solution)
    if x is None: return dict(ok=True, point=False)
    sense, cols, cost, offset, integer, bounds, sides = model
    if set(x) != set(cols): return dict(ok=False, point=True, why=f'names differ: {len(set(x) ^ set(cols))}')
    worst = dict(row=Q(0), bound=Q(0), integer=Q(0)); bad = []; act = dict.fromkeys(sides, Q(0)); size = dict.fromkeys(sides, Q(0))
    def miss(what, name, L, U, v, s):
        for d, side in ((L - v if L is not INF else 0, L), (v - U if U is not INF else 0, U)):
            if d > 0: worst[what] = max(worst[what], d)
            if d > 0 and d > Q(1, 10**6) * max(1, abs(side), s) + Q(1, 10**13) * max(1, abs(side), s): bad.append(f'{what} {name} by {float(d):.3g}')
    for c, v in x.items():
        miss('bound', c, *bounds[c], v, abs(v) if False else Q(0))
        if c in integer:
            d = abs(v - round(v)); worst['integer'] = max(worst['integer'], d)
            if d > Q(1, 10**5) + Q(1, 10**13) * max(1, abs(v)): bad.append(f'integer {c} by {float(d):.3g}')
        if v:
            for r, a in cols[c]: act[r] += a * v; size[r] = max(size[r], abs(a * v))
    for r, (L, U) in sides.items(): miss('row', r, L, U, act[r], size[r])
    z = offset + sum(a * x[c] for c, a in cost.items()); s = 1 + abs(offset) + sum(abs(a * x[c]) for c, a in cost.items())
    if abs(z - objective) > Q(1, 10**9) * s: bad.append(f'objective {float(objective)!r}, exactly {float(z)!r}')
    return dict(ok=not bad, point=True, objective=float(z), sense=sense, unrounded=rounds(model, x), over_1e6=any(worst[k] > Q(1, 10**6) * Q(10**7 + 1, 10**7) for k in ('row', 'bound')), **{k: float(v) for k, v in worst.items()}, **(dict(why='; '.join(bad[:5])) if bad else {}))
if __name__ == '__main__':
    r = audit(read_mps(sys.argv[1]), sys.argv[2]); print(json.dumps(r)); sys.exit(not r['ok'])
