"""score.py NAMES OUT_DIR [OPTIMA]: the reading of RULE.md. Prints nothing but what is missing until all 30 files are done."""
import json, math, os, random, sys
LIMIT, SHIFT = 3600.0, 10.0
rows = [l.split() for l in open(sys.argv[1]) if l.strip()]
missing = [n for _, _, n, _ in rows if not os.path.exists(os.path.join(sys.argv[2], n + ".jsonl"))]
if len(rows) != 30 or missing: sys.exit(f"{len(rows)} files drawn, {len(missing)} not done: nothing is read")
opt = {}
if len(sys.argv) > 3:
    for l in open(sys.argv[3]):
        w = l.split()
        if len(w) == 3 and w[0] == "=opt=": opt[w[1].lower()] = float(w[2])
data = []
for s, _, n, _ in rows:
    t = [json.loads(l) for l in open(os.path.join(sys.argv[2], n + ".jsonl")) if '"event":"timing"' in l]
    assert len(t) == 1 and t[0]["family"].lower() == "corpus:" + n.lower(), n
    t = t[0]; ok = [x == "solved" for x in t["states"]]
    data.append((s, n, [min(sec, LIMIT) if o else LIMIT for sec, o in zip(t["seconds"], ok)], ok, t))
def sgm(v): return math.exp(sum(math.log(max(1.0, x + SHIFT)) for x in v) / len(v)) - SHIFT
def ratio(d): return sgm([r[2][1] for r in d]) / sgm([r[2][0] for r in d])
def read(label, d):
    strata = [[r for r in d if r[0] == s] for s in ("named", "unnamed")]; strata = [s for s in strata if s]
    rng = random.Random(1); boot = sorted(ratio([x for s in strata for x in rng.choices(s, k=len(s))]) for _ in range(10000))
    lo, hi = boot[249], boot[9749]
    print(f"{label}: {ratio(d):.4f} ({lo:.4f} to {hi:.4f}), {len(d)} files, upstream {sgm([r[2][0] for r in d]):.1f} s, ours {sgm([r[2][1] for r in d]):.1f} s, solved {sum(r[3][0] for r in d)} and {sum(r[3][1] for r in d)}")
    return ratio(d), hi
q, hi = read("all files, the first figure", data)
for s in ("named", "unnamed"): read(s, [r for r in data if r[0] == s])
read("files that a build solves", [r for r in data if any(r[3])])
wrong = [0, 0]
for _, n, _, ok, t in data:
    for i, who in enumerate(("upstream", "ours")):
        kinds = t["kinds"][i]
        if t["states"][i] == "failed": print("FAILED", who, n, kinds); wrong[i] += any(not k.startswith(("crash.", "hang.", "limit.")) for k in kinds)
        f = t["finish"][i]
        if ok[i] and f and n.lower() in opt and abs(abs(f["value"]) - abs(opt[n.lower()])) > 1e-4 * max(1.0, abs(opt[n.lower()])): print("LOOK", who, n, f["value"], "published", opt[n.lower()])
print("reading:", "the 2x carries over" if q <= 0.5 and hi < 1 and not wrong[1] else "faster, but less than 2x" if hi < 1 and not wrong[1] else "not shown")
