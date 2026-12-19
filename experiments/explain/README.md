# Explain a benchmark screen

Use `explain` to decide what to measure next. It never runs a worker, changes a
verdict or authorizes skipping qualification. Record the prediction before the
screen. Check the mapped effects before interpreting the numbers.

```sh
cargo build --release
b=target/release/mip-torture
h='Reduce the cost of node LP re-solves without changing search.'
# With MT_BASELINE and MT_CANDIDATE set to the workers under study:
$b bench bench --diagnostics --seed 38471 --jobs 1 --cases 500 > screen.jsonl
# Offline: omit --effects for measurements alone. No Python or key required.
$b explain screen.jsonl "$h" --effects cheaper_lp,same_work | jq
# Optional: use the same harness seed and baseline with only solver seed changed
# on the candidate side of control.jsonl. --control also works offline.
uv run --project experiments/jev --locked "$b" explain screen.jsonl "$h" --control control.jsonl --live | jq
```

Only `--live` uses `TYPESAFE_API_KEY`. It sends the hypothesis, the fixed
protocol definition and [eight Noul questions](map_effects.py) to `jev-1.16.0`.
No logs or decisions leave the machine. Effects may overlap, so a single Choice
would lose information. Above 0.7 selects an effect, 0.3 through 0.7 marks it
uncertain. A missing key, SDK or failed request exits 2; rerun without `--live`.
Manual effects are `same_work`, `cheaper_lp`, `fewer_nodes`, `fewer_iterations`,
`less_separation`, `earlier_incumbent`, `same_reductions`, `busier_workers`.

## What Rust measures

Use a single two-solver `bench` JSONL per file. The control must have exactly
the same unique instance hashes and matching baseline diagnostics. Verify build
and option identity separately. Only common solved, unskipped pairs contribute.
`time_ratio` is the geometric mean of candidate time over baseline with 1 ms
added to each time on that subset, without qualification brackets or penalties.
It need not match `bench`. Missing counters on either side of either comparison
exclude that instance for that counter. `changed/compared` counts differences;
`delta` sums candidate minus baseline. `control_abs_delta` sums the magnitudes
of the control changes so opposite swings cannot cancel. A net reduction beyond
that single observed swing warrants replication, not a significance claim.

Any work change matters for a mechanical prediction. Differences in answer hashes
need inspection, even if the answers are both valid. Equal counts cannot identify
a tree. A node increase alongside reduced separation is a warning to measure
separator work, not evidence of causation. No phase times, incumbent history,
reduced-model fingerprints or worker occupancy are inferred from totals.

## Live replay: useful warnings, no demonstrated savings

```sh
python3 experiments/explain/evaluate.py  # same evidence, manual labels
uv run --project experiments/jev --locked python experiments/explain/evaluate.py --live
```

[Cases and labels](evaluate.py) reference the [ledger](../README.md) at `3ddbb2f`.
These are 14 retrospective descriptions from 13 rows, some paraphrased, with
author-assigned labels. `explain -` reads a ledger summary from stdin (`source`,
optional `time_ratio`, `nodes_ratio`, `path_changed`). The summaries retain
published observations, including path changes recorded by researchers. They
are not raw traces or proof the evidence was available before qualification.
Jev saw no outcomes. Rust applied the same warning rules as for raw diagnostics.

| Evidence in the ledger | What the live replay flagged |
| --- | --- |
| Node bases and cut-round weights (25, 51) | Both mechanical changes moved search. Neither long ratio was a win. |
| First-node separation (48) | Wall ratio 0.964 with 20.5% more nodes. Measure separator cost before claiming a gain. |
| One prepared node (48) | 11.8% fewer nodes, wall ratio 1.235. Check idle time. |
| Ramp-up (49) | Direct ratio 0.853 with a changed first branch. Isolate the two parts. Formal t8 later showed no difference (0.926, 0.782–1.105). |
| LP hand-off (50) | No covered mechanism. The 0.655 screen also failed to qualify. The tool missed this risk. |

Initial wording matched 5/8 effect sets and caught 3/5 labeled warnings. Defining
“Mechanical” from the protocol and asking for specific predictions improved this
to 7/8 and 5/5. Six further rows yielded 5/6 exact sets. Overall **12/14 exact**;
Jev inferred an earlier incumbent for ramp-up and unchanged work from unchanged
answers for HiPO. No mismatch warnings fired on the other nine cases, many of
which lack the counters to fire one. All five warning cases were in development,
so 5/5 is not a held-out recall estimate. Five fresh paraphrases of those same
cases kept all warnings but added two unintended effects to ramp-up.

Separately, rerunning the ledger seed control (65) against an upstream self-pair
reproduced **76/500** simplex, **5/497** node and **54/500** answer changes versus
zero for the self-pair. To reproduce, run the example with both worker variables
unset, then repeat with `[candidate.options]` seed `1` first in an isolated copy
of `batteries/solvers.toml`. With the example hypothesis and the seed change
standing in for a candidate, Jev selected `same_work` and `cheaper_lp`; Rust
flagged changed work and missing LP timings. This tests detection, not speed.

**Zero qualification runs demonstrably saved.** First-node separation already
stopped at screening. Ramp-up is a possible earlier intervention, but the ledger
does not date the branch evidence. Manual effects reproduced every labeled warning.
Use Jev to draft the list, then confirm it. For a prospective comparison record
the predicted effects and intended next run before revealing the report, then
log changed decisions, time to next experiment and actual runs avoided.
