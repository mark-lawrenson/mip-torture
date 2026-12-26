# draw.py SEED COUNT > FILE: small LPs with nearly parallel rows, as in the unit case solve-without-scaling
import random, sys
seed, count = int(sys.argv[1]), int(sys.argv[2])
r = random.Random(seed)
inf = float('inf')
h = lambda z: 'inf' if z == inf else '-inf' if z == -inf else float(z).hex()
def val(): 
    k = r.random()
    v = r.choice([1, r.randint(1, 9), round(r.uniform(.1, 99), 3), round(10 ** r.uniform(-3, 4), 4)])
    return v * r.choice([1, -1])
for t in range(count):
    n = r.randint(2, 5); m = r.randint(2, 5)
    A = [[val() if r.random() < .8 else 0. for _ in range(n)] for _ in range(m)]
    for i in range(1, m):
        if r.random() < .7:                       # nearly a combination of earlier rows
            k = r.randrange(i); f = val(); g = val() if i > 1 and r.random() < .4 else 0; k2 = r.randrange(i)
            eps = 10 ** r.uniform(-12, -5)
            A[i] = [f * A[k][j] + g * A[k2][j] for j in range(n)]
            for j in range(n):
                if A[i][j] and r.random() < .5: A[i][j] *= 1 + eps * r.uniform(-1, 1)
    big = 10 ** r.uniform(0, 7)
    lo = [r.choice([0, 0, -inf, -round(big, 2)]) for _ in range(n)]
    up = [r.choice([inf, round(big, 2), 10 * round(big, 2)]) for _ in range(n)]
    x = [max(l, min(u, r.choice([0, r.uniform(0, 1) * big, l if l > -inf else 0, u if u < inf else big]))) for l, u in zip(lo, up)]
    rl, ru = [], []
    for i in range(m):
        a = sum(p * q for p, q in zip(A[i], x))
        s = r.choice([0, 0, 1e-6, 1e-3, .0148, 1, -1e-5 if r.random() < .3 else 0])   # a few miss the drawn point
        k = r.random()
        if k < .35: rl.append(a); ru.append(a)
        elif k < .7: rl.append(a - s); ru.append(inf)
        else: rl.append(-inf); ru.append(a + s)
    c = [r.choice([0, 1, -1, val()]) for _ in range(n)]
    print(f'{seed}-{t}', m, n, *map(h, c), *map(h, lo), *map(h, up), *map(h, rl), *map(h, ru), *(h(a) for row in A for a in row))
