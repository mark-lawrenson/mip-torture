"""lanes.py: seconds to the same progress line with the old and the new boxes, 8 threads. T-01a2acd0-4e66.

    python3 -I lanes.py run  OUT OLD NEW --models DIR --names A,B --seeds 1,2,3 --rounds 2 --limit 90 [--minutes M]
    python3 -I lanes.py read OUT
    python3 -I lanes.py check

Both builds keep one path, so their logs show the same lines until the time limit ends one of them. A pair is one model with one seed, both builds in
turn on the processors of $CPUS, one a core; its ratio is new over old at the last line that both print. A line that differs before that is another path."""
import argparse, json, math, os, re, statistics, subprocess, sys, time
from pathlib import Path
CPUS = os.environ.get("CPUS", "0-7")
T = [0, 12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228]


def lines(text, limit=math.inf):
    """the progress lines of a log, each with its time"""
    out = []
    for l in text.splitlines():
        m = re.match(r"^(.*?)\s+([\d.]+)s$", l.rstrip())
        if m and len(m[1].split()) >= 8:
            out.append((" ".join(m[1].split()), float(m[2])))
        elif l.startswith("Solving report"):
            break
    # A run that the time limit ends closes with lines that show where the clock stopped it and not the path: all that it
    # prints from the limit on, and one text two or three times. The first can have a letter for the source of a new solution
    if out and re.search(r"^  Status +Time limit reached", text, re.M):
        def bare(line):
            return re.sub(r"^[A-Za-z] ", "", line[0])
        last = bare(out[-1])
        while out and (bare(out[-1]) == last or out[-1][1] >= limit):
            out.pop()
    return out


def pair(old, new):
    """ratio at the last common line, that line, and whether the logs part before one of them ends"""
    n = 0
    for a, b in zip(old, new):
        if a[0] != b[0]:
            return None, old[n - 1][0] if n else "", True
        n += 1
    return (new[n - 1][1] / old[n - 1][1], old[n - 1], False) if n else (None, "", True)


def run(a):
    a.out.mkdir(parents=True, exist_ok=True)
    plan = {"names": a.names.split(","), "seeds": a.seeds, "rounds": a.rounds, "limit": a.limit, "sha256": [subprocess.run(["sha256sum", b], capture_output=True, text=True, check=True).stdout.split()[0] for b in (a.old, a.new)]}
    f = a.out / "plan.json"
    if f.exists() and json.loads(f.read_text()) != plan:
        print("the folder has another plan")
        return 9
    f.write_text(json.dumps(plan))
    begin, turn = time.time(), 0
    for i in range(a.rounds):
        for s in a.seeds:
            for m in plan["names"]:
                turn += 1
                if (a.out / f"{m}.{s}.{i}.done").exists():
                    continue
                if time.time() - begin > 60 * a.minutes:
                    return 75
                opt = a.out / "opt"
                opt.write_text(f"threads = 8\nparallel = on\nrandom_seed = {s}\nmip_rel_gap = 0\nmip_abs_gap = 0\ntime_limit = {a.limit}\nmip_min_logging_interval = 0\nlog_file = \nmip_node_lp_kernel = true\n")
                for b in ("old", "new") if turn % 2 else ("new", "old"):
                    with open(a.out / f"{m}.{s}.{i}.{b}", "w") as log:
                        subprocess.run(["taskset", "-c", CPUS, a.old if b == "old" else a.new, "--options_file", opt, a.models / f"{m}.mps"], stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
                (a.out / f"{m}.{s}.{i}.done").write_text("")
    return 0


def read(out):
    plan = json.loads((out / "plan.json").read_text())
    parted = 0
    for m in plan["names"]:
        rs, note = [], []
        for s in plan["seeds"]:
            for i in range(plan["rounds"]):
                if not (out / f"{m}.{s}.{i}.done").exists():
                    print(f"{m}.{s}.{i} is missing")
                    return 5
                r, at, part = pair(*(lines((out / f"{m}.{s}.{i}.{b}").read_text(), plan["limit"]) for b in ("old", "new")))
                if part:
                    print(f"ANOTHER PATH: {m} seed {s} round {i} after {at}")
                    parted = 1
                    continue
                if r is None:
                    print(f"NO COMMON LINE: {m} seed {s} round {i}")
                    parted = 1
                    continue
                rs.append(r)
                note.append(f"{s}:{r:.3f}@{at[1]:.0f}s")
        v = list(map(math.log, rs))
        if len(v) < 2:
            print(f"{m:26s} {len(v)} pairs, no interval")
            continue
        c, h = statistics.fmean(v), T[min(len(v) - 1, 10)] * statistics.stdev(v) / math.sqrt(len(v))
        print(f"{m:26s} {math.exp(c):.3f} ({math.exp(c-h):.3f} to {math.exp(c+h):.3f})  " + " ".join(note))
    return parted


def check():
    a = [("a b c d e f g h", 1.0), ("a b c d e f g i", 10.0), ("x", 20.0)]
    assert pair(a, [(x, t / 2) for x, t in a[:2]]) == (0.5, a[1], False)
    assert pair(a, [a[0], ("other", 3.0)])[2] and pair([], a)[2]
    assert lines(" L   1  2 3   4 5 6 7 8   9.5s\nSolving report\n 1 2 3 4 5 6 7 8 9 1.0s") == [("L 1 2 3 4 5 6 7 8", 9.5)]
    stop = " L   1  2 3   4 5 6 7 8   9.5s\n 1 2 3 4 5 6 7 8 9 91.0s\n 1 2 3 4 5 6 7 8 9 91.0s\nSolving report\n  Status            "
    assert len(lines(stop + "Time limit reached")) == 1 and len(lines(stop + "Optimal")) == 3
    # the logs of neos-565672 seed 5 on t1: the first closing line is a new solution, and its text differs by the L only
    line = " L       0       0         0   0.00%   78474.852305    134495.600402     41.65%      494    149      7     87256    89.2s\n"
    new = "       0       0         0   0.00%   78474.852305    129397.272886     39.35%      636    178      7     87256    91.8s\n"
    log = line + " L" + new + "  " + new + "  " + new + "Solving report\n  Status            "
    assert [x[1] for x in lines(log + "Time limit reached")] == [89.2] and len(lines(log + "Optimal")) == 4
    # a closing line with a text of its own, printed after the limit
    late = line + line.replace("89.2s", "90.3s").replace("87256", "87300") + "  " + new + "Solving report\n  Status            "
    assert len(lines(late + "Time limit reached", 90)) == 1 and len(lines(late + "Time limit reached", 95)) == 2 and len(lines(late + "Optimal", 90)) == 3
    print("ok")


p = argparse.ArgumentParser(); q = p.add_subparsers(dest="do", required=True)
r = q.add_parser("run"); r.add_argument("out", type=Path); r.add_argument("old"); r.add_argument("new"); r.add_argument("--models", type=Path, required=True); r.add_argument("--names", required=True)
r.add_argument("--seeds", type=lambda x: [int(y) for y in x.split(",")], required=True); r.add_argument("--rounds", type=int, required=True); r.add_argument("--limit", type=float, required=True); r.add_argument("--minutes", type=float, default=1e9)
r = q.add_parser("read"); r.add_argument("out", type=Path); q.add_parser("check")
a = p.parse_args(); sys.exit(run(a) if a.do == "run" else read(a.out) if a.do == "read" else check())
