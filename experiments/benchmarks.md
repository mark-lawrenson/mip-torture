# Additional benchmarks

These suites add 74 LP, energy MIP, and holdout models without changing the
default acceptance verdicts. Pick a workload before trying a patch. Several
entries are related PyPSA variants, so a win across them counts as one family.

| Battery | Files | What varies |
| --- | ---: | --- |
| `lp-extra`, `hipo-extra` | 17 | More Netlib families including Kennington (reprice only). |
| `lp-energy`, `hipo-energy` | 24 | Dispatch, storage, investment, and transmission LPs (reprice only). |
| `mip-energy` | 26 | Energy MIPs including unit commitment and gas networks (reprice only). |
| `mip-holdout` | 7 | Reserved for frozen builds (both satellite variants stay together). |

## Running a screen

Build the pinned toolchain first. `toolchain/lp-corpus.sh` installs Netlib sets;
`toolchain/expanded.sh` installs the rest (or only the named suites) and verifies
hashes on both downloads and existing files:

```sh
toolchain/expanded.sh lp-energy mip-energy
target/release/mip-torture bench mip-energy --jobs 1 --sample 5 --diagnostics
target/release/mip-torture bench lp-energy --jobs 1 --sample 3 --seed 38471
# With both HiPO workers configured, compare the same draws:
target/release/mip-torture bench hipo-energy --jobs 1 --sample 3 --seed 38471
```

Rules for sampled runs:
- Use `--jobs 1` on small machines (each job holds exact models in memory).
- `--sample N` loads the first `N` files from the seeded queue across all jobs;
  increasing `N` keeps earlier draws when all files import, and a fresh seed
  changes both order and perturbations. Refused draws or cut-short runs error.
- Sampled output marks `exploratory: true` and omits `verdict` and `leaning`. Do
  not cherry-pick seeds or treat sampled runs as acceptance evidence.
- Energy and MIP models have a 300 s limit and no stored points; pairs where
  neither build finishes count as `outside`.
- Keep [holdout access](README.md) separate from tuning (including the nine
  Netlib holdouts), and replace any exposed family before claiming another
  independent check.

## Sources and conversions

- [Netlib](https://netlib.org/lp/data/readme) and Kennington: decoded and hashed
  in `toolchain/lp-corpus.sh`.
- [MIPLIB 2017](https://miplib.zib.de/): `mip-holdout` was screened using
  [published HiGHS times](https://plato.asu.edu/ftp/milp_tables/12threads.res),
  file size, clean import, and at least 20 priced columns, and stays sealed.
  `mip-extra` (all 28 files benchmark-v2) and `irish-electricity` from
  `mip-energy` were removed on 2026-12-20.
- [Open Energy Benchmark](https://openenergybenchmark.org/dashboard/benchmark-problem-set)
  ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)): PyPSA (Daniele
  Lerede, Fabrizio Finozzi), FINE/OEMOF/SWITCH (Vamsi Priya Goli), Temoa (Daniele
  Lerede), Open Energy Transition, the FINE developers, and MIPLIB energy models
  (Mark Turner, Oscar Dowson); see
  [source metadata](https://github.com/open-energy-transition/solver-benchmark/blob/main/results/metadata.yaml).

`toolchain/expanded.sha256` records every source file, compressed SHA-256, and
installed MPS SHA-256. The pinned HiGHS CLI converts `.lp` inputs to MPS at a
zero time limit, and both timed solvers receive the same strict rewritten MPS.
Models with fewer than 20 priced columns (including screened TIMES inputs) are
excluded.
