"""fuzz.py HIGHS FROM TO JOBS: random small models around the places, arcs and rows that detect() reads, each solved with the rows and without. The optima must agree. Degree rows are missing, wrong side only, shared between copies, reached through balances, or bound two at a time; weights may be zero or negative; arcs share binaries.
A build of mutants.sh also holds each row against the presolved model by a second solve.
Prints every disagreement, how many models had the structure and how many rows were added"""
import os, random, re, subprocess, sys, tempfile
from concurrent.futures import ProcessPoolExecutor
exe = sys.argv[1]
def model(seed):
    R = random.Random(seed); n = R.randint(3, 7); K = R.choice([1, 1, 2, 3]); rows = []; cost = {}; bnd = {}; ints = []
    kind = [R.choice(['in', 'in', 'out', 'both', 'both', 'none']) if R.random() < 0.4 else None for _ in range(n)]; common = R.choice(['in', 'out', 'both', 'both'])
    kind = [k or common for k in kind]; dens = R.choice([1, 1, 0.8, 0.6]); H = R.choice([n, 3 * n, 40]); M0 = R.choice([1, 1, 1, 7]); neg = R.random() < 0.3
    halves = 10**6 <= seed < 2 * 10**6; level = R.randint(2, n) if 2 * 10**6 <= seed < 3 * 10**6 else 0; split = seed >= 3 * 10**6                                      # from seed 1e6 on: places with one side bounded meet places with the other one, and nearly every arc pays. From 2e6 on: the arcs between the first `level` places take no time, so they may form cycles. From 3e6 on: arrival and departure are two times, what comes in goes out, and only some places say that departure is later
    if halves: n = R.randint(4, 7); h = R.randint(1, n - 1); kind = ['in' if i < h else 'out' for i in range(n)]; R.shuffle(kind); dens = R.choice([1, 1, 0.8]); H = R.choice([n, 3 * n])
    y = {}
    for k in range(K):
        for i in range(n):
            for j in range(n):
                if i != j and R.random() < dens:
                    v = 'y%d_%d_%d' % (k, i, j)
                    if y and R.random() < 0.04: v = R.choice(list(y.values()))       # one binary, two arcs
                    y[k, i, j] = v; cost.setdefault(v, -R.randint(1, 30) if R.random() < 0.9 else R.randint(0, 9))
    T = {(k, i): 't%d_%d' % (k, i) for k in range(K) for i in range(n)}; whole = R.random() < 0.3
    for (k, i), t in T.items():
        lo = R.choice([0, 0, R.randint(0, H // 2)]); bnd[t] = (lo, R.choice([H, H, R.randint(lo, H)])); cost[t] = R.choice([0, 0, 0, R.randint(-1, 1)])
        if whole: ints.append(t)
    D = dict(T)
    if split:
        kind = ['both'] * n
        for i in range(n):
            if R.random() < 0.8:
                for k in range(K):
                    D[k, i] = d = 't%d_%dd' % (k, i); bnd[d] = bnd[T[k, i]]; cost[d] = 0
                    if whole: ints.append(d)
                    if R.random() < 0.3: rows.append(({d: 1, T[k, i]: -1}, 'G', 0))
            for k in range(K):
                e = {v: 1 for (kk, a, b), v in y.items() if kk == k and b == i}
                for (kk, a, b), v in y.items():
                    if kk == k and a == i: e[v] = e.get(v, 0) - 1
                if e: rows.append((e, 'E', 0))
    for (k, i, j), v in y.items():
        w = R.randint(-2, 0) if neg and R.random() < 0.3 else R.choice([1, 1, R.randint(1, 5), 0.5]); w = 0 if max(i, j) < level else w; big = (bnd[D[k, i]][1] + w - bnd[T[k, j]][0]) * M0
        if big <= 0: continue
        e = {T[k, j]: 1, D[k, i]: -1, v: -big}
        if R.random() < 0.1 and (k, j, i) in y and y[k, j, i] != v: e[y[k, j, i]] = e.get(y[k, j, i], 0) + R.randint(-3, 3)   # a second binary in the row tightens or loosens it
        s = R.choice([1, 1, -1, 2]); rows.append(({c: s * a for c, a in e.items()}, 'G' if s > 0 else 'L', s * (w - big)))
    if halves or R.random() < 0.15:                             # at most one way between two places: a choice row that says nothing about either place
        for (k, i, j), v in y.items():
            if i < j and (k, j, i) in y and y[k, j, i] != v: rows.append(({v: 1, y[k, j, i]: 1}, 'L', 1))
    q = 1 if R.random() < 0.85 else 2; zc = 0
    for i in range(n):
        for side in ('in', 'out'):
            if kind[i] not in (side, 'both'): continue
            per = [[v for (k, a, b), v in y.items() if k == kk and (b if side == 'in' else a) == i] for kk in range(K)]
            form = R.choice(['joint', 'joint', 'each', 'balance', 'chain'])
            if form in ('balance', 'chain'):                       # sum over the arcs of a copy = a visit binary, or two, bounded together
                take = []
                for p in per:
                    if not p: continue
                    z = ['z%d' % (zc + a) for a in range(R.choice([1, 2]))]; zc += len(z)
                    for a in z: cost[a] = R.randint(-9, 9)
                    rows.append(({**{c: 1 for c in p}, **{a: -1 for a in z}}, 'E', 0))
                    if form == 'chain': z2 = ['z%d' % zc]; zc += 1; cost[z2[0]] = 0; rows.append(({**{a: 1 for a in z}, z2[0]: -1}, 'E', 0)); z = z2
                    take += z
                if take: rows.append(({c: 1 for c in take}, R.choice('LE') if q == 1 and R.random() < 0.3 else 'L', q))
            elif form == 'joint':
                p = sorted(set(sum(per, [])))
                if p: rows.append(({c: 1 for c in p}, 'L', q))
            else:
                for p in per:
                    if p: rows.append(({c: 1 for c in set(p)}, 'L', R.choice([1, 1, q])))
    if R.random() < 0.3: V = sorted(cost); rows.append(({c: R.randint(1, 9) for c in R.sample(V, min(len(V), 6)) if c[0] != 't'} or {V[0]: 1}, 'L', R.randint(5, 30)))
    return cost, bnd, ints, rows
def write(p, cost, bnd, ints, rows):
    col = {}
    for r, (e, _, _) in enumerate(rows):
        for c, a in e.items():
            if a: col.setdefault(c, []).append((r, a))
    with open(p, 'w') as f:
        f.write('NAME f\nROWS\n N o\n' + ''.join(' %s r%d\n' % (s, r) for r, (_, s, _) in enumerate(rows)) + 'COLUMNS\n')
        for whole in (0, 1):
            if whole: f.write(" M0 'MARKER' 'INTORG'\n")
            for c in sorted(cost):
                if (c[0] != 't' or c in ints) != bool(whole): continue
                f.write(' %s o %g\n' % (c, cost[c]) + ''.join(' %s r%d %g\n' % (c, r, a) for r, a in col.get(c, [])))
            if whole: f.write(" M1 'MARKER' 'INTEND'\n")
        f.write('RHS\n' + ''.join(' R r%d %g\n' % (r, b) for r, (_, _, b) in enumerate(rows) if b) + 'BOUNDS\n' + ''.join(' LO B %s %g\n UP B %s %g\n' % (c, *bnd.get(c, (0, 1))[:1], c, bnd.get(c, (0, 1))[1]) for c in sorted(cost)) + 'ENDATA\n')
def go(seed):
    with tempfile.TemporaryDirectory() as d:
        write(d + '/m.mps', *model(seed)); a = []; info = (0, 0, 0, 0, 0)
        for on in ('false', 'true'):
            pre = random.Random(seed + 1).choice(['on', 'choose', 'off']); open(d + '/o', 'w').write('threads = 1\nmip_rel_gap = 0\nmip_abs_gap = 0\ntime_limit = 30\nmip_subtour_cuts = %s\nlog_dev_level = 1\npresolve = %s\nrandom_seed = %d\n' % (on, pre, seed % 7))
            r = subprocess.run([exe, '--options_file', d + '/o', d + '/m.mps'], capture_output=True, text=True); x = r.stdout; g = lambda k: (re.findall(r'^  %s +(.*?)\s*$' % k, x, re.M) or ['-'])[-1]; a.append((r.returncode, g('Status'), g('Primal bound')))
            if on == 'true': rows = re.findall(r'^ROW (.*?) most', x, re.M); info = (len(re.findall(r'Subtour separator: \d+ places', x)) > 0 and 'separator: 0 places' not in x, sum(map(int, re.findall(r'Subtour separator: (\d+) rows', x))), rows.count('holds'), rows.count('Infeasible'), len(rows) - rows.count('holds') - rows.count('Infeasible'))
        (r0, s0, p0), (r1, s1, p1) = a; same = r0 == r1 and s0 == s1 and (p0 == p1 or abs(float(p0) - float(p1)) <= 1e-5 * max(1, abs(float(p0))))
        return seed, same, a, info
if __name__ == '__main__':
    lo, hi, jobs = map(int, sys.argv[2:5]); bad = found = rows = held = empty = wrong = 0
    with ProcessPoolExecutor(jobs) as P:
        for seed, same, a, i in P.map(go, range(lo, hi), chunksize=8):
            found += bool(i[0]); rows += i[1]; held += i[2]; empty += i[3]; wrong += i[4]
            if i[4]: print('INVALID ROW', seed, i, flush=True)
            if not same: bad += 1; print('DIFFERS', seed, a, i, flush=True)
    print('models', hi - lo, 'with the structure', found, 'rows added', rows, 'disagreements', bad, '| with a build of mutants.sh: rows that hold', held, 'of a model without a point', empty, 'INVALID', wrong)
