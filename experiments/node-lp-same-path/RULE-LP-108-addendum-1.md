# LP-108, first addendum: the review, a wrong count of threads, and one known failure

Thread T-01a2a9fa-23ed, 26 December 2026, before any count. The lines are `RULE-LP-108.md`, sha256 `c168cb4d46385588e45410adbad570ac6fd23b0b6920246721a45ae7772d7527`.

- **L1 is met for `3cfc9b7bd`.** T-01a2a528-d01a passed it. If a rebase changes more than context in `HighsNodeLp.h`, it is reviewed again.
- **Correction.** The rule file says under "Seen before this file" that all 920 unit cases pass "at the default threads and at one thread". The second run used two threads. HiGHS takes one thread for each physical core that it may use, and the script gave it two processors, which on b2 are two cores.
- **At one thread, 918 of 919 cases pass.** `node-lp-kernel-rounded-objective` fails: it stops at its limit of 1,000 nodes. It fails in the same way on `b5c549557`, which lacks LP-108, and T-01a2a528-d01a saw it fail on the base. `HighsExternalDeps-reload` was left out, since that machine had no copy of the library folder. It passes in the other runs.
- **L5, how it is run from now on.** Each thread count has as many physical cores, and the count is read from the log of HiGHS on the same cores before the cases start. The base runs beside the change.
- **L5, proposed and not yet accepted.** A case that fails at a thread count on the base too, with the same message, is named and not counted. Without this L5 can't be met on `04542745f`.
- **L4, more evidence and no new line.** Beside the check build, one more build with T-01a2a528-d01a's `audit.py` compares every row, list and slot after each partial clear, after each stored factor that is put back and at every 16th update, on the 69 files up to 300 nodes at 1 thread. `check.py` alone misses a skipped step of the list, because no row is read wrongly by it.
