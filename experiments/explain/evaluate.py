"""Run from repo root. No calls unless --live is supplied."""
import argparse
import json
import subprocess

# Line numbers in experiments/README.md at 3ddbb2f. Short descriptions are
# retrospective. Labels describe intent, not the eventual speedup verdict.
# Each warning is a prefix, or None where the evidence cannot show a mismatch.
CASES = [
    (17, 'Mechanical: cheaper clique lookup should preserve the tree.',
     'same_work', dict(path_changed=False), None),
    (18, 'Algorithmic: change branching or heuristic budgets to reduce tree size.',
     'fewer_nodes', {}, None),
    (25, 'Mechanical: carry steepest-edge weights with node bases.',
     'same_work', dict(time_ratio=1.036, path_changed=True), 'Search work changed'),
    (48, 'Cut 8-thread work inflation by separating only at each worker’s first node of a round.',
     'less_separation', dict(time_ratio=0.964, nodes_ratio=1.205), 'Tree grew'),
    (48, 'Hand out fewer nodes per round to reduce the total number of nodes searched.',
     'fewer_nodes', dict(time_ratio=1.235, nodes_ratio=0.882), 'Fewer nodes but slower'),
    (49, 'Idle threads solve strong-branching LPs during ramp-up and run root sub-MIPs beside the cut loop.',
     'busier_workers', dict(time_ratio=0.853, path_changed=True), 'Search work changed'),
    (50, 'Give cold dual simplex a deterministic work budget, then hand LPs without a basis to HiPO with crossover.',
     '', dict(time_ratio=0.655), None),
    (51, 'Mechanical: carry dual steepest-edge weights across cut rounds.',
     'same_work', dict(time_ratio=1.074, path_changed=True), 'Search work changed'),
    # Additional ledger rows first run after the questions were frozen.
    (16, 'Reuse dual workspace and streamline infeasibility and cut checks to reduce cost per iteration.',
     'same_work', dict(time_ratio=0.9596), None),
    (21, 'Mechanical: avoid rescanning unchanged singleton columns.',
     'same_work', {}, None),
    (22, 'Staged symbolic ordering, fused and refined factorisation, permuted pattern reuse, hoisted supernode solves. Same answers, less time.',
     '', dict(time_ratio=0.7955), None),
    (30, 'Prepare up to 8 nodes per worker per round instead of 2 to keep workers busy.',
     'busier_workers', dict(time_ratio=0.947), None),
    (31, 'End rounds after half the workers finish to reduce idle time, allowing the node count to vary.',
     'busier_workers', dict(time_ratio=0.891), None),
    (32, 'Make the default 8-thread search end each round on a deterministic work clock instead of after 100 nodes per worker.',
     '', dict(time_ratio=1.072), None),
]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--live', action='store_true')
    args = parser.parse_args()
    for line, hypothesis, label, data, warning in CASES:
        options = ['--live'] if args.live else (['--effects', label] if label else [])
        result = subprocess.run(['target/release/mip-torture', 'explain', '-', hypothesis, *options],
                                input=json.dumps(dict(source=f'3ddbb2f:{line}', **data)),
                                capture_output=True, text=True)
        if result.returncode:
            raise SystemExit(result.stderr)
        report = json.loads(result.stdout)
        warnings = [note for note in report['notes'] if note.startswith(
            ('Search work changed', 'Tree grew', 'Fewer nodes but slower', 'Nodes did not', 'Iterations did not'))]
        correct = report['effects'] == ([label] if label else [])
        caught = any(note.startswith(warning) for note in warnings) if warning else not warnings
        print(json.dumps(dict(line=line, exact=correct, expected_warning=warning,
                              warning_match=caught, **report)), flush=True)
        if not args.live and not (correct and caught):
            raise SystemExit(f'Unexpected offline result for {hypothesis}')


if __name__ == '__main__':
    main()
