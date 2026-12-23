#!/usr/bin/env python3
"""Runs a detector on every permitted file of the MIPLIB 2017 collection after presolve, and prints one JSON
line a file. It solves nothing: a count of a structure costs minutes, and says whether a change has files to act on.

    toolchain/census.py <directory> [--highs BINARY] [--most MB] [--jobs N] -- <detector> [argument...]

The detector is any command. It gets the path of the presolved model as its last argument, and what it prints is
the `found` of the line: a JSON value, or else text. `mip-torture permitted` chooses the names before anything is
downloaded. Files stay in <directory>/files and presolved models in <directory>/presolved, for a detector to read again.
HiGHS writes a column that presolve found to be integer as a continuous one, so a detector that needs integers misses it.
"""

import argparse
import http.client
import json
import os
import re
import subprocess
import sys
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MIPLIB = "https://miplib.zib.de"
TOOLCHAIN = Path(os.environ.get("MT_TOOLCHAIN", Path.home() / ".cache/mip-torture"))


def permitted():
    listed = urllib.request.urlopen(f"{MIPLIB}/downloads/collection-v1.test", timeout=60).read()
    harness = ROOT / "target/release/mip-torture"
    return subprocess.run([harness, "permitted"], input=listed, stdout=subprocess.PIPE, check=True).stdout.decode().split()


def download(name, path, most):
    """Whether the file is there. One of more than `most` bytes is not fetched."""
    if path.exists():
        return path.stat().st_size <= most
    with urllib.request.urlopen(f"{MIPLIB}/WebData/instances/{name}.mps.gz", timeout=600) as reply:
        if int(reply.headers["Content-Length"]) > most:
            return False
        part = path.with_suffix(".part")
        part.write_bytes(reply.read())
        part.rename(path)
    return True


def presolve(highs, path, out):
    """The status of presolve. The presolved model, if there is one, is written to `out`."""
    out.unlink(missing_ok=True)
    options = out.with_suffix(".options")
    options.write_text(f"write_presolved_model_file = {out}\nlog_file = {out.parent / 'Highs.log'}\n")
    run = subprocess.run([highs, "--options_file", options, "--time_limit", "300", path], capture_output=True, text=True)
    options.unlink()
    said = re.search(r"^Presolve status: *(.*)$", run.stdout, re.M) or re.search(r"^ERROR: *(.*)$", run.stdout, re.M)
    return said[1] if said else f"exit {run.returncode}"


def line(name, args):
    packed, out = args.directory / "files" / f"{name}.mps.gz", args.directory / "presolved" / f"{name}.mps"
    try:
        if not download(name, packed, args.most * 1e6):
            return {"model": name, "presolve": "skipped: larger than --most"}
        found = {"model": name, "presolve": presolve(args.highs, packed, out)}
        if out.exists():
            run = subprocess.run([*args.detector, out], capture_output=True, text=True)
            if run.returncode:
                return found | {"failed": run.stderr.strip()[-300:]}
            try:
                found["found"] = json.loads(run.stdout)
            except ValueError:
                found["found"] = run.stdout.strip()
        return found
    except (OSError, http.client.HTTPException) as error:
        return {"model": name, "presolve": f"skipped: {error}"}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("directory", type=lambda text: Path(text).resolve())
    parser.add_argument("--highs", default=TOOLCHAIN / "highs-cli/bin/highs", help="the build that presolves; upstream without it")
    parser.add_argument("--most", type=float, default=1.5, help="the largest packed file to fetch, in MB")
    parser.add_argument("--jobs", type=int, default=os.cpu_count())
    parser.add_argument("detector", nargs="+")
    args = parser.parse_args()
    for part in ("files", "presolved"):
        (args.directory / part).mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(args.jobs) as pool:
        for found in pool.map(lambda name: line(name, args), permitted()):
            print(json.dumps(found), flush=True)


if __name__ == "__main__":
    sys.exit(main())
