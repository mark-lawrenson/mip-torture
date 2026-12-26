# tame.py OUT N: small models with terms up to 1e6 whose planted point misses a row by just over 1e-6, inside the room for rounding errors.
# kind i: integers only; kind c: a continuous column can repair the row. Prints how each program ends.
import random, subprocess, sys, os, collections
out, n = sys.argv[1], int(sys.argv[2]); bins = [b.split('=') for b in sys.argv[3:]]; os.makedirs(out, exist_ok=True)
tally = collections.Counter(); bad = []
for k in range(n):
    r = random.Random(77000 + k); kind = 'ic'[k % 2]; ni = r.randint(2, 4); T = 10 ** r.uniform(*map(float, os.environ.get('TD', '3,6').split(',')))
    x = [r.randint(1, 9) for _ in range(ni)]; a = [r.choice([-1, 1]) * max(1, round(T / 9 * r.random())) for _ in range(ni)]
    size = sum(abs(p * q) for p, q in zip(a, x)); room = 2 * 2.220446049250313e-16 * size
    act = sum(p * q for p, q in zip(a, x)); d = 1e-6 + room * r.uniform(0.3, 0.7) + 1e-13 * max(1, abs(act)) * 0
    side = act + d; sense = r.choice('GE') if kind == 'i' else 'G'
    f = f'{out}/{kind}{k}.mps'
    L = ['NAME m', 'ROWS', ' N o', f' {sense} r', ' L s', 'COLUMNS', " M0 'MARKER' 'INTORG'"]
    for j in range(ni): L += [f' x{j} o {r.randint(-9, 9)}', f' x{j} r {a[j]}', f' x{j} s {r.randint(1, 5)}']
    L += [" M1 'MARKER' 'INTEND'"]
    if kind == 'c': L += [f' y o {r.randint(1, 50)}', f' y r {r.choice([0.01, 1, 7])}']
    L += ['RHS', f' R r {side!r}', f' R s {sum(x) * 5}', 'BOUNDS'] + [f' UP B x{j} 9' for j in range(ni)]
    if kind == 'c': L += [' UP B y 1e-3' if r.random() < .5 else ' UP B y 10']
    open(f, 'w').write('\n'.join(L + ['ENDATA', '']))
    ends = {}
    for name, b in bins:
        for p in ('choose', 'off'):
            open(out + '/o', 'w').write(f'threads = 1\npresolve = {p}\ntime_limit = 5\nmip_rel_gap = 0\nmip_abs_gap = 0\n')
            if os.path.exists(out + '/s'): os.remove(out + '/s')
            e = subprocess.run([b, '--options_file', out + '/o', '--solution_file', out + '/s', f], capture_output=True, text=True, env={**os.environ, 'RP': '1'})
            s = open(out + '/s').read().split('\n') if os.path.exists(out + '/s') else ['', 'none']
            v = next((l.split()[1] for l in s if l.startswith('Objective ')), '-')
            ends[name, p] = (s[1], v if s[1] == 'Optimal' else '-'); tally[kind, name, p, s[1]] += 1
            if 'RP cols' in e.stderr: tally[kind, name, p, 'path taken'] += 1
    if len({e[0] for e in ends.values()}) > 1: bad.append((f, ends))
for t in sorted(tally.items()): print(*t[0], t[1])
for b in bad[:12]: print(b)
