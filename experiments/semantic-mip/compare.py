"""Time to first failure: Jev-directed against undirected generation on the same broken builds.

Each run is `mip-torture run` on one job, with its own fresh bank, for paired seeds.
The arm `light` is undirected `light`; `split` is half all.toml, half focus.toml; any other
arm is `<plans>/<name>/<arm>.toml`, as plan.py wrote it from Jev's answers for that
regression's diff. Prints one JSON line per run.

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

from plan import GATE_FAMILIES

ROOT = Path(__file__).resolve().parents[2]
WORKERS = Path(os.environ.get("MT_TOOLCHAIN", Path.home() / ".cache/mip-torture")) / "regressions"


def without(battery, drop, path):
    """`battery` with the families in `drop` left out; light's families are the gate families."""
    text = battery.read_text()
    head, _, rest = text.partition("\n") if text.startswith("families = ") else ("", "", text)
    families = json.loads(head.removeprefix("families = ")) if head else GATE_FAMILIES
    kept = [family for family in families if family not in drop]
    Path(path).write_text(f"families = {json.dumps(kept)}\n" + rest)
    return Path(path)


def one(name, arm, seed, args):
    """One run. `split` runs all.toml and focus.toml for half the time each, one after the
    other, all first on odd seeds; a failure's time counts from the start of the run."""
    tag = args.out / f"{name}.{arm}.{seed}"
    env = dict(os.environ, MT_CANDIDATE=str(args.worker or WORKERS / name / "highs-shim"))
    plans = args.plans / name
    if arm == "light":
        segments = [(ROOT / "batteries/light.toml", args.seconds)]
    elif arm == "split":
        halves = [plans / "all.toml", plans / "focus.toml"]
        segments = [(battery, args.seconds / 2) for battery in (halves if seed % 2 else halves[::-1])]
    else:
        segments = [(plans / f"{arm}.toml", args.seconds)]
    if args.drop:
        segments = [(without(battery, args.drop, f"{tag}.{part}.toml"), seconds)
                    for part, (battery, seconds) in enumerate(segments)]
    first, kinds, found, cases, failures, code = None, set(), [], 0, 0, 0
    offset = 0.0
    with open(f"{tag}.jsonl", "w") as log:
        for part, (battery, seconds) in enumerate(segments):
            command = [str(ROOT / "target/release/mip-torture"), "run", str(battery), "--seed", str(seed),
                       "--jobs", "1", "--seconds", f"{seconds:g}", "--bank", f"{tag}.bank{part or ''}"]
            command += ["--no-skips"] * args.no_skips
            started = time.monotonic()
            with subprocess.Popen(command, env=env, cwd=ROOT, text=True, stdout=subprocess.PIPE,
                                  stderr=subprocess.DEVNULL) as run:
                for line in run.stdout:
                    log.write(line)
                    event = json.loads(line)
                    if event.get("event") == "failure":
                        kinds.add(event["kind"])
                        found.append({"seconds": round(offset + time.monotonic() - started, 2), "kind": event["kind"],
                                      "family": event.get("family"), "dir": event.get("dir"), "battery": battery.stem})
                        first = first or found[-1]
                    elif event.get("event") == "summary":
                        cases += event.get("cases") or 0
                        failures += event.get("failures") or 0
            code = max(code, run.returncode)
            # Shrinking can overrun a segment; the next one starts when this one ends.
            offset += time.monotonic() - started
    return {"regression": name, "arm": arm, "seed": seed, "first": first, "kinds": sorted(kinds),
            "failures": failures, "cases": cases, "exit": code, "found": found}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plans", type=Path, help="plan.py output directories, one per regression")
    parser.add_argument("out", type=Path)
    parser.add_argument("names", nargs="+")
    parser.add_argument("--seeds", default="1-8")
    parser.add_argument("--seconds", type=float, default=20)
    parser.add_argument("--parallel", type=int, default=1)
    parser.add_argument("--arms", default="light,v1,v2,all")
    parser.add_argument("--worker", type=Path, help="one worker for every name, such as upstream for real fixes")
    parser.add_argument("--no-skips", action="store_true", help="fail on known upstream bugs too")
    parser.add_argument("--drop", type=lambda text: text.split(","), default=[], help="comma-separated " "families to leave out of every arm: the harness "
                        "reports one failure per kind, so a family that trips a bug of the worker's own hides others")
    args = parser.parse_args()
    low, high = map(int, args.seeds.split("-"))
    args.out.mkdir(parents=True)
    runs = [(name, arm, seed) for name in args.names for seed in range(low, high + 1) for arm in args.arms.split(",")]
    with ThreadPoolExecutor(args.parallel) as pool:
        for result in pool.map(lambda run: one(*run, args), runs):
            print(json.dumps(result), flush=True)


if __name__ == "__main__":
    main()
