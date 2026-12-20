"""Keep only failures that the regression causes: replay each stored failure on upstream 1.16.1,
and drop it if upstream earns the same kind on it. A skip excuses a kind of upstream's only where
upstream fails in the same place of the run, so a shared bug can still fail a run.

Rewrites compare.py output with `first` set to the run's first failure that upstream gets right,
and `upstream_shared` counting the dropped ones. When a run's first failure is shared and a later one
is not, the later one's time comes from compare.py's `found`, or, in older output without it, counts as
LATE seconds: after every timed find.

  python validate.py <compare.jsonl> <runs dir> [worker] > validated.jsonl

`worker` replaces upstream, with {name} for the regression: for upstream run without skips as a
stand-in for a reverted fix, pass the build with that fix, so only the fixed bug counts.
"""

import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UPSTREAM = Path(os.environ.get("MT_TOOLCHAIN", Path.home() / ".cache/mip-torture")) / "shim/highs-shim"
LATE = 1e6


def shared(entry, worker):
    """Whether `worker` earns the stored kind on this stored failure."""
    kind = json.loads((Path(entry) / "verdict.json").read_text())["kind"]
    env = dict(os.environ, MT_CANDIDATE=str(worker))
    out = subprocess.run([str(ROOT / "target/release/mip-torture"), "replay", str(entry)], env=env, cwd=ROOT,
                         capture_output=True, text=True, timeout=600).stdout
    kinds = {json.loads(line).get("kind") for line in out.splitlines() if '"event":"finding"' in line}
    return kind in kinds


def check(run, runs_dir, worker):
    tag = runs_dir / f"{run['regression']}.{run['arm']}.{run['seed']}"
    failures = [json.loads(line) for line in open(f"{tag}.jsonl") if '"event":"failure"' in line]
    against = worker.format(name=run["regression"])
    kept = [failure for failure in failures if "dir" not in failure or not shared(failure["dir"], against)]
    run = dict(run, upstream_shared=len(failures) - len(kept), kinds=sorted({f["kind"] for f in kept}))
    dirs = {failure.get("dir") for failure in kept}
    timed = [found for found in run.get("found", []) if found.get("dir") in dirs]
    if run["first"] and not kept:
        run["first"] = None
    elif timed:
        run["first"] = timed[0]
    elif run["first"] and kept[0] is not failures[0]:
        run["first"] = {"seconds": LATE, "kind": kept[0]["kind"], "family": kept[0].get("family")}
    return run


def main(path, runs_dir, worker=str(UPSTREAM)):
    runs = [json.loads(line) for line in open(path)]
    with ThreadPoolExecutor(4) as pool:
        for run in pool.map(lambda run: check(run, Path(runs_dir), worker), runs):
            print(json.dumps(run), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
