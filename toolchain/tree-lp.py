"""Prints an LP in MPS whose factorisation has many independent subtrees, so that HiPO's
parallel tree runs: 48 blocks of 160 rows and 240 columns, each A_k x_k = b_k with x >= 0,
joined by 2 rows over every column. b = A x0 for a positive x0 and the costs are positive,
so the LP is feasible and bounded. The numbers come from a fixed seed: the same text always."""

import random

rng = random.Random(20261220)
BLOCKS, ROWS, COLS, LINKS = 48, 160, 240, 2
entries = {}  # column -> list of (row, value)
rhs = {}
x0 = {}
for k in range(BLOCKS):
    for j in range(COLS):
        column = f"x{k}_{j}"
        x0[column] = rng.randint(1, 9)
        rows = rng.sample(range(ROWS), 4)
        entries[column] = [(f"r{k}_{i}", rng.randint(-9, 9) or 1) for i in rows]
        entries[column] += [(f"l{t}", rng.randint(1, 3)) for t in range(LINKS)]
for column, pairs in entries.items():
    for row, value in pairs:
        rhs[row] = rhs.get(row, 0) + value * x0[column]
lines = ["NAME tree", "ROWS", " N cost"]
lines += [f" E {row}" for row in rhs]
lines.append("COLUMNS")
for column, pairs in entries.items():
    lines.append(f" {column} cost {rng.randint(1, 20)}")
    lines += [f" {column} {row} {value}" for row, value in pairs]
lines.append("RHS")
lines += [f" rhs {row} {value}" for row, value in rhs.items()]
lines.append("ENDATA")
print("\n".join(lines))
