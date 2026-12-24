# One check on a sample of Mittelmann's files (MEAS-01)

Written on 24 December 2026, before any of these files was downloaded for it. Coordinator, thread
[T-01a29a57](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f). The owner approved it (23 and 24 December).
It is the one exception to the rule that these files are never run. **It is read once, and nothing is chosen, tuned or repeated on it.**

**Question.** The frozen head `8295a31e6` took 0.336 of upstream's time on our sealed files. How much of that is left on the files
of the public benchmark, scored in Mittelmann's way?

**Builds.** The two workers of the second 2x verdict, unchanged, checked by hash before every file:
upstream 1.16.1 `1a63f7d3…` and `8295a31e6` `ae2ca688…`, both in the `best` profile.

**Files.** 30 of the 240 names of MIPLIB 2017 benchmark-v2 (`benchmark-v2.test`, sha256 `0ee9758d…`), drawn by `draw.py`.
- The seed is the hash of the candidate's worker, built the day before this was written.
- 86 of the names occur in our repository outside the ban lists (`seen.txt`). Some were timed before the ban. The rest were never
  named here, but an older full run timed all 240 on other builds, so they aren't unseen by everyone.
- The seven files of the holdout families are left out. That leaves 79 named and 154 unnamed files; 10 and 20 are drawn, in proportion.
- A drawn file is replaced by the next one of its stratum in `order.txt` if it can't be downloaded, has an INDICATORS section
  (the owner keeps those out), or the harness refuses it at load. All of this is settled before any solve, or for a refusal at
  load before that file's first solve, and every replacement is reported.

**Runs.** Server t1 (Ryzen 7 7700), nothing else beside a run, 8 threads on eight cores, seed 0, zero gaps, **3,600 s**, 48 GB of
address space. One solve a build and file. The file is whole; rows, columns and names are shuffled once, and both builds get the
same text. Our build goes first on every file, and each has fresh, warmed-up processes. Other jobs may run between two files. A solve that
ignores its limit is stopped at four times the limit. A run stopped from outside is
started again from its first solve; a finished one never is.

**Where this differs from Mittelmann.** He runs all 240 files of v1 with 12 threads, two hours and one more presolve on a Ryzen 9 5900X.

**Score**, by `score.py`, once all 30 files are done. It prints nothing before that.
- A solve that doesn't conclude, crashes or gives a wrong answer counts as 3,600 s and as not solved.
- *First figure:* the shifted geometric mean of the times, shift 10 s, ours over upstream's, over all 30 files, those that neither
  build solves included. The 95% interval is a bootstrap over files within the strata, 10,000 draws, seed 1.
- Beside it: files solved by each build, wrong answers and crashes, the same figure by stratum, and over the files that at least one build solves.
- An objective that differs from MIPLIB's published optimum by more than 1e-4 of its size is named and looked into.

**Reading.**
- *The 2x carries over:* the figure is at most 0.50, the upper end is below 1, and no answer of ours is wrong.
- *Faster, but less than 2x:* the upper end is below 1 and the figure is above 0.50.
- *Not shown:* anything else.
- With 30 files the interval will be about a third either way, so a figure near 0.50 decides little.

**What follows from it.** It tells the owner whether a full run is worth its cost. It isn't a claim on the public benchmark. Only
sums go into the ledger. Results by file stay in the raw log, and no worker reads them. A wrong answer or crash is
traced on permitted models. The model files are deleted after the reading.
