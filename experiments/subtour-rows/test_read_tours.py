"""Each condition of the second look missed alone must be seen, on made-up rows"""
import json, math, os, statistics, subprocess, sys, tempfile
H = os.path.dirname(os.path.abspath(__file__))
def look(ratios, seeds=range(9901, 9921), models=20, state=None):
    with tempfile.TemporaryDirectory() as d:
        P = []
        for s, r in zip(seeds, ratios):
            P.append(f'{d}/tours.{s}.jsonl')
            with open(P[-1], 'w') as f:
                for k in range(models if s == 9903 else 20): f.write(json.dumps(dict(event='timing', lp_iterations=[99990, round(1e5 * r) - 10], states=['solved', state if state and s == 9907 and k == 3 else 'solved'], seconds=[1, 1])) + '\n')
        return subprocess.run([sys.executable, '-I', H + '/read_tours.py', *P], capture_output=True, text=True, check=True).stdout.strip().split('\n')[-2:]
spread = lambda mid, w: [mid * math.exp(w if k % 2 else -w) for k in range(20)]
sd = .45 * math.sqrt(20 / 19); up = lambda mid, t: mid * math.exp(t * sd / math.sqrt(20))
a, b = look(spread(.5, .45)); assert b.endswith(': MET') and f'to {up(.5, 2.4334):.3f}' in a, (a, b)
mid = .70 / math.exp(2.25 * sd / math.sqrt(20)); assert up(mid, 2.093) < .70 < up(mid, 2.4334); assert look(spread(mid, .45))[1].endswith('MISSED')      # met at 95%, not at 97.5%
assert look(spread(.5, .45), state='failed')[1].endswith('MISSED')
assert 'NOT COMPLETE' in look(spread(.5, .45), models=19)[1] and 'NOT COMPLETE' in look(spread(.5, .45), seeds=range(9902, 9922))[1]
assert 'no interval' in look(spread(.5, .45)[:19])[-1]; print('ok')
