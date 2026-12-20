# Additional benchmarks

Choose a workload before trying a patch. These sets extend coverage without
changing the default verdict. The 74 additional files include related variants,
so a win on several PyPSA configurations is not evidence from independent families.

| Battery | Files | What varies |
| --- | ---: | --- |
| `lp-extra`, `hipo-extra` | 17 | More Netlib families including Kennington. Reprice only. |
| `lp-energy`, `hipo-energy` | 24 | Dispatch, storage, investment and transmission LPs. Reprice only. |
| `mip-energy` | 26 | Energy MIPs including unit commitment and gas networks. Reprice only. |
| `mip-holdout` | 7 | Same perturbations, reserved for a frozen build. Both satellite variants stay together. |

## Running a screen

Build the pinned toolchain first. `toolchain/lp-corpus.sh` installs all Netlib
sets. `toolchain/expanded.sh` installs the other four directories, or just those
named on the command line. Both check existing files as well as downloads.

```sh
toolchain/expanded.sh lp-energy mip-energy
target/release/mip-torture bench mip-energy --jobs 1 --sample 5 --diagnostics
target/release/mip-torture bench lp-energy --jobs 1 --sample 3 --seed 38471
# With both HiPO workers configured, compare the same models and perturbations:
target/release/mip-torture bench hipo-energy --jobs 1 --sample 3 --seed 38471
```

Use one job on a small machine. Each job holds its own exact models in memory.
`--sample N` loads the first N files in the seeded queue for a single-pass
corpus. Unlike `--cases`, it applies once across all jobs. The `bench` line
marks `corpus.sampled` and reports the number loaded. A refused draw or a run
cut short is an error. On a corpus where all files import, increasing N keeps
the earlier draws. A fresh seed changes the queue and the neighbours.

Sampled comparisons show the ratio and interval, set `exploratory: true` and
omit `verdict` and `leaning`. A single noisy pair can look decisive because
resampling one file always selects that same file. Do not select the best seed
or add sampled runs to the acceptance evidence.
The 300-second energy and MIP limits do not imply all models finish. Pairs
where neither build finishes are outside the comparison. There are no stored
points here. Keep [holdout access](README.md) separate from tuning, including
the original nine Netlib holdouts. Replace exposed families before reusing
the result as independent evidence.

## Sources and conversions

- [Netlib](https://netlib.org/lp/data/readme) and its Kennington collection:
  see `toolchain/lp-corpus.sh` for the decoder and hashes.
- [MIPLIB 2017](https://miplib.zib.de/): the holdout was screened using
  [published HiGHS times](https://plato.asu.edu/ftp/milp_tables/12threads.res),
  file size, successful import and at least 20 priced columns. It stays sealed.
  `mip-extra`, screened the same way, was dropped on 2026-12-20: all 28 of its
  files are MIPLIB 2017 benchmark files, and its screen used Mittelmann's
  per-instance times. `mip-energy` dropped `irish-electricity`, a benchmark file.
- [Open Energy Benchmark](https://openenergybenchmark.org/dashboard/benchmark-problem-set),
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Credits: Daniele
  Lerede and Fabrizio Finozzi (PyPSA), Vamsi Priya Goli (FINE, OEMOF and SWITCH),
  Daniele Lerede (Temoa), Open Energy Transition, the FINE developers, and Mark
  Turner and Oscar Dowson (MIPLIB energy problems). See the [source metadata](https://github.com/open-energy-transition/solver-benchmark/blob/main/results/metadata.yaml)
  for individual contributors and model descriptions.

`toolchain/expanded.sha256` lists the directory, source filename, compressed
SHA256 and installed MPS SHA256. The pinned HiGHS CLI writes `.lp` inputs as
MPS before solving, with a zero time limit. Its decimal output defines the
input to the harness. Both timed solvers receive the same strict rewritten
MPS. Models with too few priced columns, including the TIMES inputs screened,
were left out rather than relaxing the repricing rule.
