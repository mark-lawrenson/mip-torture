"""How repeatable is the HiGHS objective itself? Compares the timed-twice settings."""

import json
import math
from pathlib import Path

import numpy as np
from scipy.stats import spearmanr

from domains import HIGHS_MODELS

rows = [json.loads(l) for l in (Path(__file__).parent / "runs" / "highs_pool.jsonl").read_text().splitlines()]
t = {}
for r in rows:
    t.setdefault((r["config"], r["rep"]), {})[r["instance"]] = r["par2"]
twice = sorted(c for (c, rep), v in t.items() if rep == 1 and len(v) == len(HIGHS_MODELS) and len(t[(c, 0)]) == len(HIGHS_MODELS))
obj = lambda times: -float(np.mean([math.log(x + 0.1) for x in times.values()]))
a = np.array([obj(t[(c, 0)]) for c in twice])
b = np.array([obj(t[(c, 1)]) for c in twice])
done = [c for (c, rep), v in t.items() if rep == 0 and len(v) == len(HIGHS_MODELS)]
spread = np.array([obj(t[(c, 0)]) for c in done])
print(json.dumps(dict(timed_twice=len(twice), rank_rho=float(spearmanr(a, b)[0]),
                      mean_abs_diff=float(np.abs(a - b).mean()), objective_sd_across_settings=float(spread.std()),
                      settings=len(done), best=float(spread.max()), default=obj(t[(0, 0)]),
                      timeouts=sum(r["status"] != "Optimal" for r in rows if r["rep"] == 0))))
