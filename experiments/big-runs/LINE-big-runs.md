# Lines of the two big runs of the freeze head, Monday 28 December 2026, 04:00Z

Thread T-01a2a1cf-e2cb, for the coordinator T-01a29a57. Registered before either run. The harness is mip-torture `b03ad50`. In it a battery with fewer than 8 pairs of 5 files reads "not shown". The head is the commit in `HEAD`, named by the coordinator by 03:30Z; if it is named late, both runs wait for it. Both builds use the `best` profile, the same bytes on every server, against upstream 1.16.1.

The files that set and read the runs, by sha256:
- `mitt.toml`, the battery of the Mittelmann-method run: `e1b0e80dad314f2a1a1d08ae2c34365b3afd80e6e054b319c535642d3e69cfa7`
- `trigger.py`, which reads the trigger: `851ad58b3c7ec0d1bb79f9a49c32844e33887da1d4df317933fd335c19e02890`
- `mitt_score.py`, which scores the Mittelmann-method run: `9d25ec96c0f92e280e335a3a1933f58baa648340a0052cf57f13ba9d14a613a1`

## 1. Sealed run, t1
`speedup wide --rounds 4 --jobs 1`, one look, harness `b03ad50`. The trigger is met if all of these hold: exit 0 or 1 with one verdict line; the verdict is held; `long-wide-t8` says "faster"; `looser` is empty; the ratio on `long-wide-t8` is at most 0.20. A guard that reads "not shown" passes, and the report flags it as "guard saw too little", with its pairs and files. The run is started once. If a guard stops it, the sealed files aren't read, and only the coordinator can have it tried again.

## 2. Mittelmann-method run, b3, b4, b5, and t1 after the sealed run
- Files: the 240 of `benchmark-v1.test`, each once, whole, with both builds one after the other on the same server, 8 threads, 7,200 s, zero gaps, seed 20261228. All 240 (the owner's exception for this run, 26 Dec: "Just do them all"). Seven of them are of the holdout families of `batteries/holdout-stems.txt`; the ban on these stands for everything else. Files with an INDICATORS section, or that the harness can't restate, are set aside, and the report says how many: "n of 240". A file that can't be fetched, or gives no timing, is tried once more after the others and then reported as missing.
- Score: shifted geometric mean with shift 10 s, ours over upstream's. A solve that doesn't end, or whose answer fails a check, counts as the limit. The same times are scored at 3,600 s too. Interval: 95%, bootstrap over files.
- Order: random, from the seed, fixed before the run and dealt out to the servers. Readings are taken on Monday at 07:00Z and 20:00Z and at the end. No reading stops, extends or changes a run.
- What it counts for: the run goes on whatever the sealed run reads.
  - Trigger met: its score is the result.
  - Sealed ratio above 0.20 and up to 0.23, sealed ratio above 0.23, or trigger missed for another reason: its score is reported as a measurement, labelled "trigger not met", with the reason.
- Partial readings leave out the pair that is running and are called partial.
- Differences from Mittelmann's own runs: Ryzen 7 7700 servers, zero gaps, and the harness's own limits and checks. It is a run by his method and not one of his tables.

## 3. Approval and handling of the files
The owner, for this run only, relayed by the coordinator on 26 December 2026: "Ummmmm sure?? I don't care that much". It covers the start beside the sealed run and downloading and running the 240 files. On the holdout families, the same day: "Just do them all". That is his exception to their ban, for this run only. Each file that is started is a look in `experiments/looks.jsonl`, with these words; one that is started again is another look. A file is fetched just before its pair, on the one server that runs it, and deleted right after. When a shard ends, no copy is left, also none in its bank of failures.
