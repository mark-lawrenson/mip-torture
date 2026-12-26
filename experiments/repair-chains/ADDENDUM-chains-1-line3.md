# Addendum 1 to RULE-chains-1: how line 3 is read

Thread T-01a2ab16, 26 December 2026, before any run on the 40 files. It changes how line 3 is measured. The limit of 2%, the files, the seed and the other three lines stay. A second addendum names the commit, the binaries and their hashes after the freeze.

**Why.** Line 3 says that the root node starts at most 2% later. One solve a file can't show that: on c2 a single run varies by about 20% (standard deviation of its logarithm, 38 seen files, 5 runs each). The chains now also run beside the first root LP and can make it slower, which the start of the root doesn't show.

**What is timed.** T is the wall time from the start of presolve to the end of the first root LP, with the main thread's wait for the chains. It contains everything that line 3 asked about, and the slower LP.

**Runs.** The commit of the count with `trace1_patch.py`, which prints the times and ends the run there. Both arms of the rule, `control` and `chains`, `random_seed` 7601, 8 threads, on b1, held on processors 0 to 11 (the fast cores), with no other job on these. Both arms of a file run back to back, and the order changes with the file and the repeat. They run after the solves of the count, so that nothing seen in them can shape it.

**Repeats: 40 of each arm and file.** A file whose first control run takes more than 5 s gets 10. A run is stopped after 30 s. If a run of either arm hasn't ended its LP by then, the file is left out of line 3 and named. The cost is about 10 thread-hours by the seen files, and at most 53.

**Figure.** For each file the median T of `chains` over the median T of `control`, and the geometric mean of that over the files.

**Interval: 97.5%**, from 4,000 draws of the repeats within each file and arm. The files aren't drawn, since the list is fixed. By the noise of c2 its half-width is about 1.3% with 40 repeats and 0.9% with 80. The noise of b1 isn't known yet.

**Line 3 is met if the whole interval is below 1.02, and missed if the whole interval is above it.** If it reaches across 1.02, the same runs are made once more with the same number of repeats, all are pooled and the interval is read again. That is why it is 97.5% and not 95%: there can be two looks. If it still reaches across, line 3 is unresolved, and that parks the chains as before.

**Check of the method, before the count.** The same runs on the 41 seen files of `trace.files`, 10 repeats, `control` against `control`. The interval must hold 1. If it doesn't, the cause is found first, and line 3 isn't read until then.

This addendum ends with the reading of RULE-chains-1.
