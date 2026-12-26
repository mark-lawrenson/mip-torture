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
