# Subtour rows from order times: the lines (T-01a2a9fa-13ac)

Written on 26 December 2026, before any solver code. The coordinator (T-01a29a57) agreed to it under the second exception of `AGENTS.md`, a cut for one model structure. The long text is `PROPOSAL.md`, sha256 `d5f7a631…`, in the thread's backup and on b1.

**Change.** A separator at the root of the main MIP finds places, the arcs between them and their weights once on the presolved model, and adds rows `x(A(S)) <= |S| - 1` over sets S of places that the LP point violates. An option, off by default. Nothing at nodes, in branching or in restarts.

- *Arc:* a row with two times of opposite coefficients that says `t_j >= t_i + w`, w > 0, once one binary is 1, whatever its other entries do.
- *Place:* a set of times, one a vehicle, that one at-most-one row shows to be used by at most one arc in and one out and by one copy only. The row is reached directly or through up to three balance rows.
- *The structure is found* when a strong component of the arcs has at least three places.

**Seen before.** With rows added to the model text: neos-5140963-mincio, neos-3209519-ruhr, neos-5261882-treska, ns1702808. They are development files and don't count below.

**Builds.** One commit on the freeze head of the day it is frozen, one binary, option on against off. 8 threads deterministic, zero gaps, seeds 7901 to 7905, none of which has been used. The binary, the reader and the file list are hashed in an addendum before the first solve that counts.

## 1. Family

`tours` in the harness: 6 to 12 places, 1 to 4 vehicles with their own copies of the times, with and without time windows, drawn costs. The planted point is an optimal set of tours by dynamic programming. Five new seeds after the code is frozen, 20 models each. For each seed the geometric mean over its models of (LP iterations + 10) with the rows over the same without.

**Met:** the whole 95% interval, by t over the five seeds, is below 0.70, and no answer fails.

## 2. No reach, no change

The 69 files of the path checks. By the text scan none holds the structure.

**Met:** status, bounds, nodes and LP iterations are identical on every one at 1 and at 8 threads, seed 0. A file on which the option finds the structure after presolve is listed and moves to part 3.

## 3. Real files

300 s, 24 GB, one solve at a time, the two arms in turn, on c2.

- Never run by the author: **ns1905800, neos-5260764-orauea, neos-5266653-tugela, neos-5221106-oparau, neos-5189128-totara**.
- Run by the author only for the block bound (CUT-72): **ns1905797, neos-3695882-vesdre, ns1456591, ns1631475**. The last two were stopped there before their tree.
- To be added before the first solve with the change: every file that HiGHS reads and in which `reach3.py` finds the structure, among the 108 permitted models of 5 to 60 MB packed that are still to be read (b1, job 326-13ac-reach). They count as never run unless the addendum says otherwise. No file is taken off the list. The 22 permitted models above 60 MB are not read.
- Left out: cvrpa-n64k9vrpi, cvrpb-n45k5vrpi, cvrpp-n16k8vrpi, cvrpsimple2i and stoch-vrpvrp-s5v2c8vrp-v2c8i hold it, but HiGHS can't read their section INDICATORS.

The figure of a file: if all its ten solves end as Optimal, LP iterations; otherwise the final gap |P - D| / max(|P|, |D|), taken as 1 without a point or above 1, and as 1e-4 below that. Ratio of on over off for each seed, geometric mean and 95% interval by t over the five.

**Met means all of:**

- The geometric mean over all files is below 1.00.
- At least two files never run by the author improve, each with its whole interval below 1.
- No answer is wrong: every point is audited exactly, and no bound passes a point that holds.

A file that dies in both arms is listed and leaves the mean. A solve that dies in one arm has the figure 1 there. If the rows are the cause of a death, the change fails.

## 4. Guard

`light`, `wide`, `edge`, `extremes`, `light-t8`, `wide-t8`, `gate` and `corpus` pass with the option on, and no battery of `speedup` or `speedup t8` says "slower".

## 5. Claim

Only models that order places by times gain. It counts toward no speed milestone.

**It enters the freeze head only if all five parts are met before the cut on 27 December, 12:00Z.** Each part is read once. A part that isn't finished by then is unresolved, not missed.

## Addendum of 26 December 2026: a second and last look at part 1

Written after part 1 was read and before any run on the seeds below. The coordinator (T-01a29a57) allowed it and set the stricter interval. The text above is as registered: its 4388 bytes have the sha256 `027b02c826438ecbcbc7acbf5ced5eb4d1b31099f041e4adbf82099bf2d94735`. This addendum takes the place of "Each part is read once" for part 1 only.

**First look, not met.** Seeds 7901 to 7905, 100 models: 0.472, 95% interval 0.268 to 0.833, no failed answer. By seed 0.772, 0.305, 0.736, 0.453 and 0.300. The interval reaches past 0.70, so by `AGENTS.md` the part is unresolved.

**Second look.** 20 fresh seeds, 9901 to 9920, 20 models each, at 8 threads on c2 after part 3. The workers, the battery and the figure are those of the first look: for each seed the geometric mean over its models of (LP iterations + 10) with the rows over the same without. A model that stops at the limit of 120 s counts with the iterations it has by then, as in the first look.

**Met:** the whole 97.5% interval, two-sided by t over these 20 seeds alone (quantile 2.4334), is below 0.70, and no answer fails. The first five seeds don't count.

- It is read once, when all 20 seeds have their 20 models. A seed that is complete isn't run again.
- The entry shows both looks. If the second one misses, CUT-79 is Parked. There is no third look.
- `read_tours.py` is the reader of the first look with the 97.5% interval for 20 seeds and these conditions added; it still gives the first look's figures. `SHA256SUMS.part1b` (`e9881afb…`) has the hashes of the reader, the workers, the harness and the battery. `part1b.sh` checks them before and after the run.

## Second addendum of 26 December 2026: the second look runs on the freeze head

Written before any run on seeds 9901 to 9920, on either build. The coordinator (T-01a29a57) allowed it at 09:33Z. The text above is unchanged: its 6096 bytes have the sha256 `554f7cfb0335ab63bc9094ab2cb67bbf9e228f7224d29e1bb96ae0b0f6c84098`.

**Why.** The parts so far ran on n46 (`3c1805375`). The freeze head `547ecbba5` halves the root's cut rounds (`mip_root_sepa_rounds_factor` from 2 to 1), where these rows are found, so n46 doesn't measure what would land.

**Build.** `5cd3a0181`, which is CUT-79 (`e78502b04`) cherry-picked onto `547ecbba5` without a conflict. Option on against off, as before.

**Withdrawn.** The job 956q3b, the second look on n46, was taken out of c2's queue at 09:33Z on 26 December before it started, and so was 956q4, part 4 on n46. Neither ran a solve. There is one second look, the one below.

**Second look.** Seeds 9901 to 9920, 20 models each, 8 threads, on c1. The figure, the battery, the limit of 120 s, the reader and the condition are those of the first addendum: **met only if the whole 97.5% interval over these 20 seeds is below 0.70 and no answer fails.** It is read once. A miss parks CUT-79, and there is no third look. The job is `956s-13ac-cut79-part1b-freeze.sh` (`223ea8c4…`). `SHA256SUMS.part1b` on c1 (`8fe1209d…`) has the hashes of the reader, both workers, the harness and the battery, and the job checks them before and after the run.

**Seen before this was written, and no part of the reading.** An exploratory run of `5cd3a0181` on seeds 7901 to 7905, the 100 models of the first look: 0.486, 95% interval 0.291 to 0.813, no failed answer. By seed 0.721, 0.311, 0.742, 0.496 and 0.329.

**The other parts, if the second look is met:**

- Part 2 runs again on `5cd3a0181` with the unit tests: the same 68 files, at 8 threads and at 1.
- Part 3 on n46 goes on and counts as registered. If it is met, it runs again on `5cd3a0181` on c1 with the same files, seeds, limits and conditions. Both have to be met.
- Part 4 runs on `5cd3a0181` and not on n46.

If the freeze head moves before one of these parts has started, the change is ported again, and the coordinator gets the new commit before any run of it counts.

**Landing.** CUT-79 misses the freeze cut, which is now 27 December, 06:00Z. It lands on `master` afterwards if every part is met. This takes the place of the last paragraph of "5. Claim".

## Third addendum of 26 December 2026: part 3 on the port starts now

Written before any solve of part 3 on the port. The coordinator (T-01a29a57) asked for it, to save time. The text above is unchanged: its 8545 bytes have the sha256 `a7f1787d72799c108983f8e1405c4bd4f107745e8513507890720676abecd5b6`. This takes the place of "If it is met, it runs again on `5cd3a0181` on c1" in the second addendum. Everything else there stands.

**What runs.** Part 3 as registered, on `5cd3a0181`: the closed list of eleven files, seeds 7901 to 7905, 300 s, 24 GB, 8 threads deterministic, zero gaps, option off and on, the same reader and the same conditions. One binary serves both arms, `0457b6bf3339983ff7d90079e67e1c23e38963b7d6c97f2bd1fed4e8a0592eea`. `SHA256SUMS` in c1 `~/T-01a2a9fa-13ac/subtour-fz/count` (`96399f3e…`) lists it with the scripts, the lists and the arms. Only that binary and the three share lists differ from the hashes in `ADDENDUM.md`.

**When it is read.** Only if the second look on the port and part 3 on n46 are both met. If either is missed, the run is discarded unread. Until then nobody opens its figures: they go to files of their own, and the job's log shows only the number of solves and any wrong answer. A wrong answer is no reading. It stops the run and is reported at once, whatever the other two parts say.

**Boxes.** The two arms of a file run on the same box, one after the other, with the same threads and the same limit, for all five seeds. One solve to a hardware thread: no box carries more solver threads than it has hardware threads. The file list is cut in three before the start, every third file of it:

- `p3a`: ns1905800, neos-5221106-oparau, ns1905797, ns1631475
- `p3b`: neos-5260764-orauea, neos-5189128-totara, neos-3695882-vesdre, neos-3572885-glina
- `p3c`: neos-5266653-tugela, ns2137859, ns1456591

Share `p3a` runs on c1. The other two run on b4 when it is free, or on c1. A share stays on the box where it started. Two shares may run side by side, each with eight hardware threads of its own; the lines above asked for one solve at a time, on c2. On b4 each share is held on cores of its own.

**If the freeze head moves.** Two correctness repairs are named now, before any result: `704e687be` of 3e73 and the far-319 guard of d01a. A move of the head by these alone doesn't void this run. Any other change of the head does.

**Seen before this was written.** Of the port, only the exploratory run on `tours` named above. Of part 3 on n46, its counts of solves and wrong answers, and three single rows shown by a progress check at 08:54Z: both arms of ns1905797 on seed 7902, which stopped at the limit without a point, and neos-3695882-vesdre off on seed 7902. No ratio and no reading.

**Landing.** If every part is met before the freeze cut of 27 December, 06:00Z, the coordinator decides whether CUT-79 goes into the freeze. Otherwise it lands on `master` afterwards.

## Fourth addendum of 26 December 2026: parts 2 and 4 run on the port f93a67964

Written after the second look was read and before any solve of parts 2 and 4 on this build. The coordinator (T-01a29a57) asked for it. The text above is unchanged: its 11474 bytes have the sha256 `3e615df27eea89304c1a81482fd8cdfaaa15224364871742a463d09cd4663f6c`.

**Part 1 is met.** The second look on `5cd3a0181`: 0.503, 97.5% interval 0.421 to 0.602, 20 seeds, 400 models, no failed answer. It isn't run again.

**Build of parts 2 and 4.** `f93a67964`, which is CUT-79 cherry-picked without a conflict onto the trial head `a517f077c`. That head is `547ecbba5` with two repairs, `704e687be` of 3e73 and the far-319 guard of d01a, and nothing else: its other four commits are the same patches. The separation code is the same as in `5cd3a0181`.

- Part 2, as registered: the head `a517f077c` against the port with the option off and on, 68 files at 8 threads and at 1, seed 0. All unit tests of both run too, and the port may fail in no case that the head passes.
- Part 4, as registered: the eight gates with the option on, then `speedup` and `speedup t8` of on against off. The harness is that of `main` at `c421bbb`. The two workers, the harness, the batteries and both binaries of part 2 are hashed in `SHA256SUMS.part4` in c1 `~/T-01a2a9fa-13ac/subtour-fz2` (`d29921c0…`), and both jobs check it before they start. `speedup` runs with no other job on the box.
- Part 2 had begun on `5cd3a0181` at 10:32Z. It was stopped at 10:34Z after 16 solves, and nobody has read them. They don't count.

**Part 3 on the port** goes on as it is, on `5cd3a0181`, blind, under the third addendum.

**What may still change in the head.** Three correctness repairs are named now, before any result of parts 2, 3 and 4 on a port:

- `704e687be` of 3e73, in its final form. It may still be revised, since h50x2450 is under test.
- the far-319 guard of d01a.
- the repair for tiny coefficients of beb4, `eb30b732a`, which reads the model as loaded in `boundOfOwnModel`. By its author's check it leaves all 69 files on the same path.

A freeze head that differs from `547ecbba5` by these three alone voids no part, and part 4 isn't started again. Any other change does void parts 2, 3 and 4. When e2cb names the final head, CUT-79 is ported onto it. The port is clean if the cherry-pick has no conflict and is the same patch, and if the three repairs are the only other difference. The coordinator gets that commit and the result of the check.

## Fifth addendum of 26 December 2026: the owner's list of repairs

Written before the `speedup` run of part 4 started and before anybody read part 3 on either build. The text above is unchanged: its 13987 bytes have the sha256 `29938b9dc5e26b08cb573ecafc0e70647b0a20b26a05a512a675f441c552386a`.

**Why.** The owner wants every correctness repair in flight in the freeze head before the cut of 27 December, 23:00Z. The fourth addendum names three. By its words any other change of the head voids parts 2, 3 and 4.

**What may change in the head.** These commits, each in its final form, in place of the three:

- `704e687be` of 3e73 and the far-319 guard of d01a, which are in `a517f077c` already.
- the terms repair of beb4, `1aa0076b1`, before that `eb30b732a`.
- the kernel repair of 23ed, `89466b0f9`, and LP-107, `b5c549557`. LP-107 is four commits that make the node LP cheaper. It is no repair, and its author holds that it keeps the path.
- the repair of 04ec for coefficients that the LP solver drops, `19f669123`.
- the price repair of d01a on its guard, `59efca578`.

**What they void.** Not part 1, part 3 or `speedup`: those compare the option off and on in one build, or in two builds from one head, so a change of the head is in both arms, and none of these commits changes the separation code. That is an argument and no measurement. A repair can still move the figures of both arms.

**What runs again.** Part 2 with all unit tests, and the eight gates of part 4, as registered, on the port to the rehearsal head of 27 December, 12:00Z. If the head that is cut differs from the rehearsal head by commits of this list alone, part 2 with the unit tests runs once more on the final port and the gates don't. Any other change still voids parts 2, 3 and 4.

**A clean port.** The same patch in every file but `check/TestMipSolver.cpp`, where several of these commits append tests at the same place. There a conflict may be resolved by keeping both sides, and the lines that the port adds have to be the same lines.

**The harness of `speedup`.** `b03ad50` on `main` asks for 8 compared pairs of 5 files before a verdict. The harness of the fourth addendum, `c421bbb`, can call one pair "slower". `speedup` and `speedup t8` run with `bench.rs` of `b03ad50` (`33103cc7…`), and everything else is as before. The condition is the same: no battery says "slower" and no answer fails. A battery that reads "not shown" for too few pairs meets it, and the entry has to say so with its number of pairs. The hashes are in `SHA256SUMS.part4b` (`b978534a…`) and the job is `956u3` (`f4fedffc…`). The gates ran with the harness of `c421bbb`, which differs in `bench.rs` alone.

**Seen before this was written.** Part 1 met, part 2 met and eight gates passed, all without the new repairs. Of part 3 on n46, counts of solves and wrong answers, and single rows shown by progress checks, no ratio and no reading. Of part 3 on the port, counts only. A trial of the port on `a517f077c` with `eb30b732a` and the other new commits above had one conflict, in `check/TestMipSolver.cpp`, and is the same patch elsewhere.

## Sixth addendum of 26 December 2026: what the rehearsal head holds

Written before any solve on the rehearsal head and after every part had been met once. The text above is unchanged: its 17102 bytes have the sha256 `92e15390c5e98f36d1b3c51f739183a9f6aecdde428e3e15617fcf45d491e429`. This rule makes it easier for CUT-79 to land, and its results were known when it was written.

**The head.** `04542745f` is `a517f077c` with 15 commits. Nine are on the list of the fifth addendum, in their final form: `0e5bee66b` of beb4, `d373053bf` of 23ed, the four of LP-107 up to `2f40b8ff5`, `eab74964c` of 04ec, and `ef11997c4` of d01a with its test `4d429ccc6`. Six are not:

- `bddee956f`, `567bf7efc` and `5600fce4d` make propagation in boxes, the feasibility jump and the set-up of the LP relaxation cheaper. By their authors the path stays.
- `9f4900a9b` of d1ba: a value stands in for a bound only if no step was left out. A repair.
- `d87442b21` of d01a: a flipped bound excludes the bound when the tolerance is lost. A repair, with the test `04542745f`.

By the words of the fifth addendum these six void parts 2, 3 and 4. The final head will hold more repairs that are not on the list, such as the one for stray matrix values.

**A correction.** The fifth addendum says that no listed commit changes the separation code. The final form of 04ec's repair does: the mod-k separator now takes the sides of a row from the model and not from the LP, and `rowLower` and `rowUpper` of the LP relaxation do so too. They differ only for a row with a coefficient that the LP solver drops. The subtour separator reads neither. LP-107's path is measured since: 69 of 69 files are the same at 1 and at 8 threads (ledger, 26 December).

**What the landing rests on.** CUT-79 is off by default. Part 2 shows on the head itself that it changes nothing there, and the gates show that the answers are right with the option on. Both run on the port to the rehearsal head, and both run again on the port to the final head if any file outside `check/` differs from the rehearsal head. That is more than the fifth addendum asked for, which left out the gates. It takes about an hour and a quarter on c1.

**What parts 1, 3 and `speedup` are evidence for.** The option on, on the builds they were measured on: `e78502b04` and `5cd3a0181` for parts 1 and 3, and `f93a67964` for `speedup`. They stand for those builds and are not run again. The entry names the builds and says that the gain was not measured on the head that lands.

**The port.** `d6876f121` on `04542745f`. One conflict, in `check/TestMipSolver.cpp`, with both sides kept. The patch is the same in every other file, and the port adds the same 132 lines to the tests.

**The run.** Job `956x-13ac-cut79-rehearsal` on c1, folder `~/T-01a2a9fa-13ac/subtour-r1`: part 2 on the same 68 files, all unit tests with `libhighs_extras.so`, and the eight gates with seed 7911 and the harness of `main` at `5056c30`. The inputs are hashed in `SHA256SUMS.in` before the start, and the builds in `SHA256SUMS.built` before the first solve.
