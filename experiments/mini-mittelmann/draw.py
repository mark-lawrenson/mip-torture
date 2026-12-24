"""draw.py BENCHMARK_V2_TEST: the sample of RULE.md. Names only; it opens no model.

Strata: names of the MIPLIB 2017 benchmark set that this repository names outside its ban lists (seen.txt), and the rest.
Holdout families are left out. The seed is the sha256 of the candidate's worker, which was built on 23 December 2026."""
import hashlib, os, random, sys
here = os.path.dirname(os.path.abspath(__file__))
SEED = int("ae2ca688872a129e17f8923778923760714de13bce1654d5e10a87ae64d00b22", 16)
assert hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest() == "0ee9758dba64bb1689cc121c794ee547992a046bcabe1cce9ea79158375dabd5"
asis = {l.strip().replace(".mps.gz", "").lower(): l.strip().replace(".mps.gz", "") for l in open(sys.argv[1]) if l.strip()}  # the download needs the capitals
names = sorted(asis)
words = lambda p: [l.split()[0].lower() for l in open(p) if l.strip() and not l.startswith("#")]
stems = words(os.path.join(here, "../../batteries/holdout-stems.txt"))
seen = set(words(os.path.join(here, "seen.txt")))
pool = [n for n in names if not any(n.startswith(s) for s in stems)]
rng = random.Random(SEED)
strata = {"named": [n for n in pool if n in seen], "unnamed": [n for n in pool if n not in seen]}
assert [len(strata["named"]), len(strata["unnamed"])] == [79, 154]
for s in ("named", "unnamed"): rng.shuffle(strata[s])
for s in ("named", "unnamed"):
    for i, n in enumerate(strata[s]): print(s, i, asis[n])
