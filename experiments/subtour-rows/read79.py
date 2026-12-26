"""read79.py ROWS FILES NEVER: part 3 of LINES.md (CUT-79). ROWS: rows of pair79.py. FILES: the closed list, a file a line. NEVER: those never run by the author.
Figure of a file: LP iterations if all its ten solves end as Optimal, otherwise the final gap |P - D| / max(|P|, |D|), taken as 1 without a point or above 1 and as 1e-4 below that. A solve that
dies in one arm has the figure 1 there; a file that dies in both arms in every solve leaves the mean. Ratio on over off for each seed, geometric mean and 95% interval by t over the five seeds.
Met: the geometric mean over the files is below 1.00, at least two never-run files have their whole interval below 1, and no answer is wrong."""
import json, math, sys
SEEDS = ['7901', '7902', '7903', '7904', '7905']; T4 = 2.7764451052
def died(r): return r['status'] == 'died' or r['rc'] not in (0, 1) and r['status'] != 'Optimal' and r['dual'] is None and r['primal'] is None
def gap(r):
    if died(r): return 1.0
    if r['status'] == 'Optimal': return 1e-4
    P, D = r['primal'], r['dual']
    if P is None or D is None or r['checked'] is None: return 1.0
    m = max(abs(P), abs(D)); return 1e-4 if m == 0 else min(1.0, max(1e-4, abs(P - D) / m))
def read(R, files, never):
    out = []; wrong = [(r['file'], r['arm'], r['seed'], r['wrong']) for r in R if r['wrong']]; by = {(r['file'], r['arm'], r['seed']): r for r in R}
    for f in files:
        S = [[by.get((f, a, s)) for a in ('off', 'on')] for s in SEEDS]
        if any(r is None for p in S for r in p): out.append(dict(file=f, state='unfinished')); continue
        rows = [r for p in S for r in p]
        if all(died(r) or r['status'] == 'not read' for r in rows): out.append(dict(file=f, state='died in both arms')); continue
        lp = all(r['status'] == 'Optimal' for r in rows); v = (lambda r: max(1.0, float(r['lp']))) if lp else gap
        x = [math.log(v(b) / v(a)) for a, b in S]; m = sum(x) / 5; h = T4 * math.sqrt(sum((q - m) ** 2 for q in x) / 4 / 5)
        out.append(dict(file=f, state='read', figure='lp' if lp else 'gap', ratio=math.exp(m), low=math.exp(m - h), high=math.exp(m + h), never=f in never, off=[v(a) for a, _ in S], on=[v(b) for _, b in S], died=[sum(died(r) for r in q) for q in zip(*S)], places=max((int(p[0]) for r in rows for p in r['places']), default=0)))
    use = [r for r in out if r['state'] == 'read']; mean = math.exp(sum(math.log(r['ratio']) for r in use) / len(use)) if use else None
    better = [r['file'] for r in use if r['never'] and r['high'] < 1]; full = all(r['state'] != 'unfinished' for r in out)
    return out, mean, better, wrong, 'MISSED: a wrong answer' if wrong else 'unfinished' if not full else 'MET' if mean is not None and mean < 1 and len(better) >= 2 else 'MISSED'
if __name__ == '__main__':
    R = [json.loads(l) for l in open(sys.argv[1])]; files, never = (open(p).read().split() for p in sys.argv[2:4]); out, mean, better, wrong, verdict = read(R, files, set(never)); n = lambda q: ' '.join(f'{z:.4g}' for z in q)
    for r in out: print(f"{r['file']:26} {r['state']}" if r['state'] != 'read' else f"{r['file']:26} {'never run' if r['never'] else 'run in bb1'} {r['figure']:3} {r['ratio']:.3f} ({r['low']:.3f} to {r['high']:.3f}) places {r['places']} died {r['died']} | off {n(r['off'])} | on {n(r['on'])}")
    print('mean', mean and round(mean, 4), '| never-run files better:', better, '| wrong:', wrong, '|', verdict)
