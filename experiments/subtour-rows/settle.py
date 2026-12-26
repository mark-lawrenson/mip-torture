"""settle.py HIGHS MODEL POINT... : is there a true point behind one that lives on the integrality tolerance? For every point (a HiGHS solution file or a
published name-value list, also .gz) the integers are rounded and fixed, and the linear program that is left is solved with tolerances of 1e-10.
Prints the exact value of the point found if it holds with its integers rounded, or that the program is infeasible. The better value counts against a claim as any other point."""
import gzip, os, subprocess, sys, tempfile
from fractions import Fraction as Q
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import check
def read(p, cols):
    if not p.endswith('.gz') and open(p).read(12) == 'Model status': return check.read_solution(p)[1]
    x = dict.fromkeys(cols, Q(0))
    for l in (gzip.open if p.endswith('.gz') else open)(p, 'rt'):
        w = l.split()
        if len(w) > 1 and w[0] in x: x[w[0]] = Q(w[1])
    return x
def write(model, fixed, path):
    sense, cols, cost, offset, integer, bounds, sides = model; n = lambda v: repr(float(v)); L = ['NAME fixed', 'ROWS', ' N OBJ_']; rhs, rng = [f' RHS_ OBJ_ {n(-offset)}'], []
    for r, (a, b) in sides.items():
        k = 'N' if a is None and b is None else 'E' if a == b else 'L' if a is None else 'G'; L.append(f' {k} {r}')
        if k != 'N': rhs.append(f' RHS_ {r} {n(b if k == "L" else a)}')
        if k == 'G' and b is not None: rng.append(f' RNG_ {r} {n(b - a)}')
    L.append('COLUMNS')
    for c, es in cols.items(): L += [f' {c} OBJ_ {n(sense * cost.get(c, 0))}'] + [f' {c} {r} {n(a)}' for r, a in es]
    L += ['RHS'] + rhs + (['RANGES'] + rng if rng else []) + ['BOUNDS']
    for c, (a, b) in bounds.items():
        if c in fixed: L.append(f' FX B_ {c} {n(fixed[c])}'); continue
        L += [f' MI B_ {c}'] if a is None else [f' LO B_ {c} {n(a)}'] if a else []
        if b is not None: L.append(f' UP B_ {c} {n(b)}')
    open(path, 'w').write('\n'.join(L + ['ENDATA', '']))
def settle(highs, model, x):
    """(value, None) of a point that holds, or (None, why)"""
    sense, cols, cost, offset, integer, bounds, sides = model
    with tempfile.TemporaryDirectory() as d:
        write(model, {c: Q(round(x[c])) for c in integer}, f'{d}/m.mps')
        open(f'{d}/o', 'w').write(f'primal_feasibility_tolerance = 1e-10\ndual_feasibility_tolerance = 1e-10\nwrite_solution_to_file = true\nsolution_file = {d}/s\n')
        t = subprocess.run([highs, '--options_file', f'{d}/o', f'{d}/m.mps'], capture_output=True, text=True, cwd=d).stdout
        s = open(f'{d}/s').read().split('\n')[1]
        if s != 'Optimal': return None, s
        y = check.read_solution(f'{d}/s')[1]; b = check.rounds(model, y)
        return (None, 'breaks ' + b) if b else (float(offset + sum(a * y[c] for c, a in cost.items())), None)
if __name__ == '__main__':
    model = check.read_mps(sys.argv[2])
    for p in sys.argv[3:]: print(p.split('/')[-1], *settle(sys.argv[1], model, read(p, model[1])))
