"""pair79.py NAME SHARE [LIMIT] [judge]: pair9.py of the block bound's count for part 3 of CUT-79 (LINES.md), with three changes: every file gets every seed, whether or not it is finished;
there is no arm that others wait for, no early stop and no proof file; and the best known values come from best79.tsv and settled.tsv of NAME.
NAME/ holds arms.json {arm: [binary, {option: value}]}, seeds.txt and SHARE.txt (one file a line). For every seed and file both arms solve the model one after the other with THREADS threads (default 8)
and at most 24 GB; who goes first changes with every pair. Every answer is audited exactly by check.py. It stops at the first wrong one: a point that fails the audit, a proven bound past a point that
holds with its integers rounded and its rows and bounds held to 1e-10 (settle.py, solved by SETTLER, which is upstream HiGHS), or Optimal with a worse point. A claim that only an unrounded or
unsettled point contradicts is printed as SOFT. Rows go to NAME/out/rows.SHARE.jsonl; a second start goes on where it stopped. With `judge` every stored row is judged again and nothing is solved."""
import gzip, json, os, re, shutil, subprocess, sys, time
H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H); import check, settle
SETTLER = os.environ['SETTLER']; JUDGE = sys.argv[-1] == 'judge'
THREADS = int(os.environ.get('THREADS', 8))
name, share = sys.argv[1:3]; limit = int(sys.argv[3]) if len(sys.argv) > 3 and sys.argv[3] != 'judge' else 300
D = f'{H}/{name}'; os.makedirs(f'{D}/out', exist_ok=True); os.makedirs(f'{D}/work', exist_ok=True); rows = f'{D}/out/rows.{share}.jsonl'
arms = json.load(open(f'{D}/arms.json')); seeds = open(f'{D}/seeds.txt').read().split(); files = open(f'{D}/{share}.txt').read().split()
best = dict(l.rstrip('\n').split('\t')[::3] for l in open(f'{D}/best79.tsv') if l.strip())
R = [json.loads(l) for l in open(rows)] if os.path.exists(rows) else []; done = {(r['file'], r['arm'], r['seed']) for r in R}
# settled.tsv (settleall.py): the best value of the published points once they are settled. It is all that MIPLIB's points say against a claim
hard = {}
for l in open(f'{D}/settled.tsv'):
    w = l.rstrip('\n').split('\t')
    if len(w) == 4 and w[2] != 'None': hard[w[0]] = float(w[2])
def find(f):
    p = [q for q in (f'{H}/models/{f}.mps.gz', f'{H}/../models/{f}.mps.gz', f'{H}/../../reach/all/{f}.mps.gz', f'{H}/../../count/models/{f}.mps.gz') if os.path.exists(q)]
    return p[0] if p else sys.exit(f'no model of {f}')
def solve(f, arm, seed, x):
    b = f'{D}/out/{f}.{arm}.{seed}'; binary, options = arms[arm]
    if os.path.exists(b + '.sol'): os.remove(b + '.sol')
    o = dict(random_seed=seed, threads=THREADS, parallel='on', mip_rel_gap=0, mip_abs_gap=0, time_limit=limit, write_solution_to_file='true', solution_file=b + '.sol', **options)
    open(b + '.opt', 'w').write(''.join(f'{k} = {v}\n' for k, v in o.items())); t = time.time()
    with open(b + '.log', 'w') as h: p = subprocess.Popen(['bash', '-c', f'ulimit -v 25165824; exec timeout -s KILL {2 * limit} {H}/{binary} --options_file {b}.opt {x}'], stdout=h, stderr=subprocess.STDOUT, cwd=f'{D}/out')
    rc = p.wait()
    w = time.time() - t; T = open(b + '.log', errors='replace').read()
    g = lambda p: (re.findall(p, T, re.M) or [None])[-1]
    v = lambda s: None if s is None or 'inf' in s else float(s.split()[0])
    # the status that HiGHS returns: with two solving reports it can differ from that of the last one
    returned = open(b + '.sol').read(200).split('\n')[1] if os.path.exists(b + '.sol') else None
    return dict(file=f, arm=arm, seed=seed, status='not read' if 'Error loading file' in T else returned or g(r'^  Status +(\S.*)$') or 'died', reported=g(r'^  Status +(\S.*)$'), rc=rc, wall=round(w, 2), seconds=v(g(r'^  Timing +(\S+)')), primal=v(g(r'^  Primal bound +(\S+)')), dual=v(g(r'^  Dual bound +(\S+)')),
                nodes=g(r'^  Nodes +(\d+)'), lp=g(r'^  LP iterations +(\d+)'), reports=len(re.findall(r'^Solving report', T, re.M)), places=re.findall(r'^Subtour separator: (\d+) places, (\d+) arcs', T, re.M), sets=sum(map(int, re.findall(r'^Subtour separator: (\d+) rows', T, re.M))))
cache = {}
def settled(model, q):
    """The best value with the integers of this point, and rows and bounds held to 1e-10"""
    k = q['file'], q['arm'], q['seed']
    if k not in cache:
        try: cache[k] = settle.settle(SETTLER, model, check.read_solution(f"{D}/out/{k[0]}.{k[1]}.{k[2]}.sol")[1])
        except Exception as e: cache[k] = None, repr(e)[:200]
    return cache[k]
def judge(r, model):
    if r['status'] == 'not read': return dict(r, checked=None, wrong=[])
    if model is None: return dict(r, checked=None, wrong=['the point can\'t be audited: the model was not read here'])
    s = f"{D}/out/{r['file']}.{r['arm']}.{r['seed']}.sol"; a = check.audit(model, s) if os.path.exists(s) else dict(ok=True, point=False); wrong = [] if a['ok'] else [a['why']]
    sense = model[0]; r['checked'] = a.get('objective') if a['ok'] else None; r['unrounded'] = a.get('unrounded')
    own = [q for q in R + ([] if any(q is r for q in R) else [r]) if q['file'] == r['file'] and q['checked'] is not None]
    listed = [float(d[r['file']].strip('*')) for d in (best,) if d.get(r['file'], '').strip('*')]; sure = [hard[r['file']]] if r['file'] in hard else []
    def against(points):
        out = []; top = min((sense * k for k in points), default=None); room = 0 if top is None else 1e-5 * max(1, abs(top))
        if top is not None and r['dual'] is not None and sense * r['dual'] > top + room: out.append(f"bound {r['dual']} past a point of {sense * top}")
        if r['status'] == 'Optimal' and r['checked'] is not None and sense * r['checked'] > top + room: out.append(f"Optimal at {r['checked']}, a point of {sense * top} is known")
        if r['status'] in ('Infeasible', 'Unbounded', 'Primal infeasible or unbounded') and points: out.append(r['status'] + ' with a known point')
        if r['checked'] is not None:
            for q in R:
                if q is not r and q['file'] == r['file'] and q['dual'] is not None and sense * q['dual'] > sense * mine + 1e-5 * max(1, abs(mine)): out.append(f"a point of {mine} below the bound {q['dual']} of {q['arm']} {q['seed']}")
        return out
    mine = r['checked']; hits = against(sure + listed + [q['checked'] for q in own]); r['soft'] = []
    if hits:
        for q in own:
            v, why = settled(model, q)
            if v is not None: sure.append(v)
            elif why != 'Infeasible': wrong.append(f"the point of {q['arm']} {q['seed']} can't be settled: {why}")
            if q is r: mine = v if v is not None else sense * float('inf')
        real = against(sure); wrong += real; r['soft'] = [] if real else hits
    if r['status'] == 'Optimal' and r['checked'] is None: wrong.append('Optimal without a point that holds')
    r['audit'] = {k: a[k] for k in ('row', 'bound', 'integer', 'over_1e6') if k in a}; r['wrong'] = wrong; return r
again = [r for r in R if JUDGE or r['wrong']]; bad = False
if again:
    with open(f'{D}/out/rejudged.{share}.jsonl', 'w') as o:
        for r in again:
            if r['status'] != 'not read':
                try: model = check.read_mps(find(r['file']))
                except Exception: model = None
                judge(r, model)
            o.write(json.dumps(r) + '\n')
            if r['wrong'] or r.get('soft'): print('judged again:', r['file'], r['arm'], r['seed'], f"WRONG: {r['wrong']}" if r['wrong'] else f"SOFT: {r['soft']}", flush=True)
            bad = bad or bool(r['wrong'])
if bad: sys.exit('this count has stopped at a wrong answer')
if JUDGE: print(len(again), 'rows judged again, none wrong'); sys.exit()
print('START', time.strftime('%FT%TZ', time.gmtime()), name, share, len(files), 'files', len(seeds), 'seeds', flush=True); bad = False
for i, seed in enumerate(seeds):
    for j, f in enumerate(files):
        order = list(arms) if (i + j) % 2 == 0 else list(arms)[::-1]
        todo = [a for a in order if (f, a, seed) not in done]
        if not todo: continue
        m = find(f); x = f'{D}/work/{share}.{f}.mps'
        with (gzip.open if m.endswith('.gz') else open)(m, 'rb') as s, open(x, 'wb') as o: shutil.copyfileobj(s, o)
        # a section that HiGHS doesn't read, such as INDICATORS, isn't read here either
        try: model = check.read_mps(x)
        except Exception as e: model = None; print(f, 'not read here:', repr(e), flush=True)
        for a in todo:
            r = judge(solve(f, a, seed, x), model); R.append(r); bad = bad or bool(r['wrong'])
            with open(rows, 'a') as o: o.write(json.dumps(r) + '\n')
            print(f"{f:28} {a:8} {seed:6} {r['wall']:7.1f} {r['status']:20} primal {r['primal']} dual {r['dual']} nodes {r['nodes']} lp {r['lp']} sets {r['sets']}" + (f"  WRONG: {r['wrong']}" if r['wrong'] else '') + (f"  SOFT: {r['soft']}" if r.get('soft') else ''), flush=True)
        os.remove(x)
        if bad: print('STOP: a wrong answer', flush=True); sys.exit(1)
print('END', time.strftime('%FT%TZ', time.gmtime()), f"{sum(r['wall'] for r in R) * THREADS / 3600:.1f} thread-hours", flush=True)
