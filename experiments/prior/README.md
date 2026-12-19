# Search before repeating a trial

Keep keyword search as the default. On 15 reconstructed proposals it put the
designated failure in the first three every time. Jev moved the cap-one trial
from first to fourth, hiding the evidence that wall time rose to 1.235×.

Build in this checkout and keep it in place: the prototype runs Python 3
from the build's source tree. Only `--jev` needs an SDK and `TYPESAFE_API_KEY`.

```sh
cargo build --release -p mip-torture
target/release/mip-torture prior 'Reduce prepared nodes per worker'
uv run --with typesafe-sdk==0.7.6 target/release/mip-torture prior --jev \
  'Restrict the simplex to HiPO handoff to root LPs of energy MIPs, where root time dominates.'
```

The lookup reads the [trial table](../README.md), excluding roadmap directions.
It ranks rows by the sum of the inverse document frequency weights of matching
terms. With `--jev`, TypeSafe receives the proposal and one original trial per
request, up to six. All four independent questions share that state. A missing
key, missing SDK or failed request leaves the entire keyword ranking intact.
The command displays three rows with their original evidence, including stop
rules and links relative to the ledger. It never approves or blocks work.

Relevance adds mechanism, wasted work and repair scores. Overlap ranks possible
repeats by the weakest of same mechanism, same waste, no new condition and no
repair. Neither score is a calibrated duplicate probability. A targeted fix
can make an old failure more relevant while reducing duplication risk.

## Live comparison, 2026-12-19

[Cases](cases.tsv) pair a manually reconstructed proposal with one ledger line
at `4759734`. Each family has a paraphrase, a different intervention and a
narrower reopening. These are retrospective examples, not a log of independent
submissions. The energy root restriction comes from the roadmap; other variants
include hypothetical responses to recorded failures. The probe saw only two
presolve rows. Questions and scoring stayed fixed for all five test families:
batch caps, work clocks, LP handoff, edge weights and cut generation.

| Held-out measure | Keywords | Jev 1.16.0 |
| --- | ---: | ---: |
| First result | 11/15 | 9/15 |
| First three | 15/15 | 14/15 |
| False alerts among five highest-ranked pairs | 1 (LP race) | 1 (parallel recomputation) |
| Median lookup, warm process | 2 ms | 286 ms |

The alert comparison ranks the 15 labelled pairs separately, by fraction of
proposal terms matched versus overlap, with the same five review slots. The
CLI emits no alerts. Neither ranking put a narrower reopening in those slots.
For the energy MIP restriction Jev moved the general handoff from second to
first and scored the new condition 0.77. Against the binary labels, treating
values above 0.5 as yes for evaluation only, mechanism matched 14/15, waste
11/15, new condition 11/15 and repair 12/15. These judgement calls need
independent review on fresh proposals before drawing a wider conclusion.

The 90 test requests used 61,631 input tokens, about $0.0013 at the
[introductory price](https://docs.typesafe.ai/go/models.md) of $0.021 per
million. Timing includes retrieval and sequential requests, excluding process
startup. No researcher decisions or machine-hours saved were measured.

```sh
python3 -B -m unittest discover -s experiments/prior
uv run --with typesafe-sdk==0.7.6 python -B experiments/prior/evaluate.py probe
uv run --with typesafe-sdk==0.7.6 python -B experiments/prior/evaluate.py test \
  | tee out/prior.jsonl | python3 -B experiments/prior/summarize.py
```

The evaluation requires the pinned ledger contents. Each record includes the
proposal, row numbers and answers. Reconstruct requests from `judge` and the
original rows. Shortlist misses stay misses even when scored separately for
the pair audit. The evaluation stops on API failure and rejects partial runs.
