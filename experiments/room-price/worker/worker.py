"""worker.py N K SEED OUT: a model in which only a worker's own check misses a price.
Core: a knapsack with N binaries and K rows, the best of it is T. Beside it: A r + x - D b + e z = C, r integer near 8e8, x <= U, b binary with a gain of G = 20, z >= 0 with a cost of 1.
With b = 1 the row lacks m (3e-5 to 6e-5), which the double of A r hides. Only z can give that, and it costs m / e, more than the gain. So the optimum has b = 0 and is T.
Prints T's model name and the price."""
import random, sys
from fractions import Fraction as Q
from decimal import Decimal
N, K, seed, out = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
R = random.Random(seed)
w = [[R.randint(1, 1000) for _ in range(N)] for _ in range(K)]; cap = [sum(v) // 2 for v in w]; c = [sum(w[k][i] for k in range(K)) // K + R.randint(0, 500) for i in range(N)]  # as Chu and Beasley
U, e, G = 8.0, 1e-6, 20
while True:
    A = R.uniform(1000, 2000); r1 = R.randint(700000000, 900000000); near = A * r1; m = Q(near) - Q(A) * r1
    if Q(3, 100000) < m < Q(6, 100000) and near < 2 ** 41: break
C = near + U / 2; assert Q(C) == Q(near) + 4
price = float(m / Q(e)); f = lambda v: format(Decimal(v), 'f')
def write(name, gadget):
    L = ['NAME m', 'ROWS', ' N obj'] + [' L k%d' % k for k in range(K)] + ([' E big'] if gadget else []) + ['COLUMNS', " M1 'MARKER' 'INTORG'"]
    for i in range(N): L += [' y%d obj %d' % (i, -c[i])] + [' y%d k%d %d' % (i, k, w[k][i]) for k in range(K)]
    if gadget: L += [' b obj %d' % -G, ' b big -4', ' r big ' + f(A)]
    L += [" M2 'MARKER' 'INTEND'"]
    if gadget: L += [' x big 1', ' z obj 1', ' z big ' + f(e)]
    L += ['RHS'] + [' RHS k%d %d' % (k, cap[k]) for k in range(K)] + ([' RHS big ' + f(C)] if gadget else []) + ['BOUNDS'] + [' UP B y%d 1' % i for i in range(N)]
    if gadget: L += [' UP B b 1', ' LO B r 0', ' UP B r 2000000000', ' UP B x 8', ' UP B z 10000']
    open(name, 'w').write('\n'.join(L + ['ENDATA', '']))
write(out + '.mps', True); write(out + '-core.mps', False); print(out, 'A', A, 'r', r1, 'm %.3g' % float(m), 'price %.4g' % price)
