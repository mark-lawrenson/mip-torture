"""Time to first failure: Jev-directed against undirected generation on the same broken builds.

Each run is `mip-torture run` on one job, with its own fresh bank, for paired seeds.
The arm `light` is undirected `light`; any other arm is `<plans>/<name>/<arm>.toml`, as
plan.py wrote it from Jev's answers for that regression's diff. Prints one JSON line per run.

  python experiments/semantic-mip/compare.py <plans dir> <out dir> --seeds 1-8 --seconds 20 \
      --parallel 4 name...
"""

import argparse
import json
import os
import subprocess
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKERS = Path(os.environ.get("MT_TOOLCHAIN", Path.home() / ".cache/mip-torture")) / "regressions"


def one(name, arm, battery, seed, args):
    tag = args.out / f"{name}.{arm}.{seed}"
    env = dict(os.environ, MT_CANDIDATE=str(args.worker or WORKERS / name / "highs-shim"))
    command = [str(ROOT / "target/release/mip-torture"), "run", str(battery), "--seed", str(seed),
               "--jobs", "1", "--seconds", str(args.seconds), "--bank", f"{tag}.bank"]
    command += ["--no-skips"] * args.no_skips
    first, kinds, summary, found = None, set(), {}, []
    started = time.monotonic()
    with open(f"{tag}.jsonl", "w") as log, subprocess.Popen(command, env=env, cwd=ROOT, text=True,
                                                          stdout=subprocess.PIPE, stderr=subprocess.DEVNULL) as run:
        for line in run.stdout:
            log.write(line)
            event = json.loads(line)
            if event.get("event") == "failure":
                kinds.add(event["kind"])
                found.append({"seconds": round(time.monotonic() - started, 2), "kind": event["kind"],
                              "family": event.get("family"), "dir": event.get("dir")})
                first = first or found[-1]
            elif event.get("event") == "summary":
                summary = event
    return {"regression": name, "arm": arm, "seed": seed, "first": first, "kinds": sorted(kinds),
            "failures": summary.get("failures"), "cases": summary.get("cases"), "exit": run.returncode, "found": found}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plans", type=Path, help="plan.py output directories, one per regression")
    parser.add_argument("out", type=Path)
    parser.add_argument("names", nargs="+")
    parser.add_argument("--seeds", default="1-8")
    parser.add_argument("--seconds", type=int, default=20)
    parser.add_argument("--parallel", type=int, default=1)
    parser.add_argument("--arms", default="light,v1,v2,all")
    parser.add_argument("--worker", type=Path, help="one worker for every name, such as upstream for real fixes")
    parser.add_argument("--no-skips", action="store_true", help="fail on known upstream bugs too")
    args = parser.parse_args()
    low, high = map(int, args.seeds.split("-"))
    args.out.mkdir(parents=True)
    runs = [(name, arm, battery, seed)
            for name in args.names
            for seed in range(low, high + 1)
            for arm in args.arms.split(",")
            for battery in [ROOT / "batteries/light.toml" if arm == "light" else args.plans / name / f"{arm}.toml"]]
    with ThreadPoolExecutor(args.parallel) as pool:
        for result in pool.map(lambda run: one(*run, args), runs):
            print(json.dumps(result), flush=True)


if __name__ == "__main__":
    main()
