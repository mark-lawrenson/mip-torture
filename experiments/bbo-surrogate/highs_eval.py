"""The expensive objective of the HiGHS domain: solve time of one settings vector.

Each (settings, instance) solve runs in its own process pinned to one processor,
on one thread, so solves on different processors do not share a core.
"""

import argparse
import gzip
import json
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from time import monotonic

LIMIT = 30.0  # seconds; a solve that does not conclude scores 2 x LIMIT (PAR2)
INSTANCES = ["enlight8", "fiber", "mik-250-20-75-1", "neos17", "pigeon-10"]
SPACE = {
    "presolve": ["choose", "off"],
    "mip_heuristic_effort": [0.0, 0.05, 0.2, 0.5],
    "mip_detect_symmetry": [True, False],
    "mip_allow_restart": [True, False],
    "mip_pscost_minreliable": [0, 4, 8, 16],
    "mip_heuristic_run_feasibility_jump": [True, False],
    "mip_lp_age_limit": [5, 10, 20],
    "mip_allow_cut_separation_at_nodes": [True, False],
}
DEFAULT = {"presolve": "choose", "mip_heuristic_effort": 0.05, "mip_detect_symmetry": True, "mip_allow_restart": True,
           "mip_pscost_minreliable": 8, "mip_heuristic_run_feasibility_jump": True, "mip_lp_age_limit": 10,
           "mip_allow_cut_separation_at_nodes": True}


def pool(n, seed):
    """The default plus n distinct random settings vectors."""
    import random
    rng = random.Random(seed)
    seen, out = {json.dumps(DEFAULT, sort_keys=True)}, [DEFAULT]
    while len(out) < n + 1:
        s = {k: rng.choice(v) for k, v in SPACE.items()}
        if json.dumps(s, sort_keys=True) not in seen:
            seen.add(json.dumps(s, sort_keys=True))
            out.append(s)
    return out


def solve(path, settings):
    """Run in a child process: solve one instance and print a JSON line."""
    import highspy

    h = highspy.Highs()
    h.setOptionValue("output_flag", False)
    h.setOptionValue("threads", 1)
    h.setOptionValue("time_limit", LIMIT)
    with tempfile.NamedTemporaryFile(suffix=".mps") as f:
        f.write(gzip.open(path).read())
        f.flush()
        h.readModel(f.name)
    for key, value in settings.items():
        h.setOptionValue(key, value)
    start = monotonic()
    h.run()
    seconds = monotonic() - start
    info = h.getInfo()
    status = h.modelStatusToString(h.getModelStatus())
    print(json.dumps(dict(seconds=seconds, status=status, objective=info.objective_function_value,
                          nodes=info.mip_node_count, gap=info.mip_gap)))


def run(path, settings, cpu):
    out = subprocess.run(["taskset", "-c", str(cpu), sys.executable, "-I", __file__, "solve", str(path), json.dumps(settings)],
                         capture_output=True, text=True, check=True, timeout=LIMIT * 3)
    result = json.loads(out.stdout.strip().splitlines()[-1])
    result["par2"] = result["seconds"] if result["status"] == "Optimal" else 2 * LIMIT
    return result


def sweep(jobs, cpus):
    """jobs: list of (key, path, settings). Yields (key, result) as they finish."""
    free = list(cpus)
    from threading import Lock
    lock = Lock()

    def one(job):
        key, path, settings = job
        with lock:
            cpu = free.pop()
        try:
            return key, run(path, settings, cpu)
        finally:
            with lock:
                free.append(cpu)

    with ThreadPoolExecutor(len(cpus)) as pool:
        yield from pool.map(one, jobs)


if __name__ == "__main__":
    if sys.argv[1] == "solve":
        solve(sys.argv[2], json.loads(sys.argv[3]))
        sys.exit(0)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["defaults", "pool"])
    parser.add_argument("instances", type=Path, help="directory of MIPLIB .mps.gz files")
    parser.add_argument("--cpus", default="1,2,3")
    parser.add_argument("--size", type=int, default=120)
    parser.add_argument("--repeat", type=int, default=10, help="pool: settings timed a second time, for noise")
    args = parser.parse_args()
    cpus = [int(c) for c in args.cpus.split(",")]
    if args.mode == "defaults":
        files = sorted(args.instances.glob("*.mps.gz"))
        for key, result in sweep([(f.name, f, {}) for f in files], cpus):
            print(json.dumps(dict(instance=key, **result)), flush=True)
    else:
        # Appends to runs/highs_pool.jsonl and skips solves already in it, so a restart resumes.
        out = Path(__file__).parent / "runs" / "highs_pool.jsonl"
        done = {(r["config"], r["instance"], r["rep"]) for r in map(json.loads, out.read_text().splitlines())} if out.exists() else set()
        settings = pool(args.size, seed=2026)
        jobs = [((i, name, 0), args.instances / f"{name}.mps.gz", s) for i, s in enumerate(settings) for name in INSTANCES]
        jobs += [((i, name, 1), args.instances / f"{name}.mps.gz", settings[i]) for i in range(args.repeat) for name in INSTANCES]
        jobs = [j for j in jobs if j[0] not in done]
        with out.open("a") as f:
            for (i, name, rep), result in sweep(jobs, cpus):
                f.write(json.dumps(dict(config=i, settings=settings[i], instance=name, rep=rep, **result)) + "\n")
                f.flush()
