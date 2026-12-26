"""fourread.py OUT FILES: reads LINES-four.md parts 1 and 2 from OUT/COMMIT-PROFILE/MODEL.START.SEED.PASS.{out,perf,load}. T-01a2acd0-4e66"""
import sys
from math import exp, log
from pathlib import Path
O, N = "b0a3a3a7c", "015d2ca1f"
EV = ("cycles", "instructions", "branch-misses")
def counts(p):
    got = {}
    for l in p.read_text().splitlines():
        f = l.split(",")
        for e in EV:
            if len(f) > 4 and e in f[2] and f[0].isdigit() and float(f[4]) == 100: got[e] = int(f[0])
    return [got[e] for e in EV] if len(got) == 3 else None
def read(out, files):
    bad, loads, missing = [], [], 0
    for v, line in (("v3", 0.97), ("rel", 1.0)):
        ratio, pool = {}, [[0] * 3, [0] * 3]
        for m in files:
            total = [[0] * 3, [0] * 3]
            for k in ("first", "best"):
                for s in (9, 10):
                    results = set()
                    for i, c in enumerate((O, N)):
                        runs = []
                        for p in range(1, 7):
                            q = f"{out}/{c}-{v}/{m}.{k}.{s}.{p}"
                            try:
                                x = Path(q + ".out").read_text().split(); n = counts(Path(q + ".perf")); w = Path(q + ".load").read_text().split()
                            except FileNotFoundError: x = n = None
                            if not x or len(x) < 7 or not n: missing += 1; print("NO RESULT", q); continue
                            results.add((x[0], x[4], x[6])); runs.append(n); loads += map(float, w)
                        if runs:
                            for e in range(3): total[i][e] += min(r[e] for r in runs)
                    if len(results) > 1: bad.append(f"bits {v} {m} {k} {s}"); print("ANOTHER RESULT", v, m, k, s, results)
            if missing: continue
            ratio[m] = [total[1][e] / total[0][e] for e in range(3)]
            for i in (0, 1):
                for e in range(3): pool[i][e] += total[i][e]
        if missing: continue
        print(f"{v}: file, cycles, instructions, branch misses, new over old")
        for m, r in ratio.items(): print("  %-14s %.4f %.4f %.4f" % (m, *r))
        mean = [exp(sum(log(r[e]) for r in ratio.values()) / len(ratio)) for e in range(3)]
        print("  geometric mean %.4f %.4f %.4f" % tuple(mean)); print("  pooled         %.4f %.4f %.4f" % tuple(pool[1][e] / pool[0][e] for e in range(3)))
        if mean[0] >= line: bad.append(f"mean {v}")
        bad += [f"file {v} {m}" for m, r in ratio.items() if r[0] > 1.05]
    if missing: print(missing, "runs are missing: no verdict"); return 5
    print(f"load average {min(loads):.2f} to {max(loads):.2f} over {len(loads) // 2} runs, mean {sum(loads) / len(loads):.2f}")
    print("BITS AND CYCLES MET" if not bad else "BITS OR CYCLES MISSED: " + ", ".join(bad)); return int(bool(bad))
if __name__ == "__main__": sys.exit(read(sys.argv[1], Path(sys.argv[2]).read_text().split()))
