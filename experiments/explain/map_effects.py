"""The only network boundary. Input is a hypothesis, never benchmark output."""
import json
import os
import sys

QUESTIONS = {
    'same_work': 'Does the worker describe a mechanical change intended to preserve search work?',
    'cheaper_lp': 'Does the hypothesis specifically target the time cost of individual node LP solves?',
    'fewer_nodes': 'Does the worker predict a smaller branch-and-bound tree overall?',
    'fewer_iterations': 'Does the hypothesis explicitly predict a drop in the number of simplex iterations?',
    'less_separation': 'Does the worker plan to do less cut separation?',
    'earlier_incumbent': 'Does the worker predict finding a good feasible solution sooner?',
    'same_reductions': 'Does the hypothesis specifically mention preserving presolve reductions?',
    'busier_workers': 'Does the worker aim to leave parallel workers idle less often?',
}


def main():
    if not os.getenv('TYPESAFE_API_KEY'):
        sys.exit('TYPESAFE_API_KEY missing')
    try:
        from typesafe_sdk import Noul, TypeSafeClient
    except ImportError:
        sys.exit('use uv run --project experiments/jev --locked for --live')
    state = {'protocol': 'In this MIP solver experiment, Mechanical means same work, less time. '
                         'Algorithmic changes intentionally change the work.',
             'hypothesis': sys.stdin.read()}
    request = dict(model='jev-1.16.0', state=state,
                   questions={k: Noul(instructions=q) for k, q in QUESTIONS.items()})
    try:
        with TypeSafeClient() as client:
            response = client.system_one(**request)
        print(json.dumps({k: response.nouls[k].noul for k in QUESTIONS}))
    except Exception as error:
        sys.exit(f'Jev unavailable: {type(error).__name__} {getattr(error, "status", "")}')


if __name__ == '__main__':
    main()
