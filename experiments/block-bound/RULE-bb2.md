# bb2: does the repaired block bound finish files that time out? (CUT-72)

Thread T-01a2a9fa-13ac, 26 December 2026. Written before the build exists and before any run of it. **Nothing runs before the coordinator's yes on the hashes of this file and of `bb2-files.tsv`, and a second yes on those of the build.**

**Why again.** In the first count, bb1, the build judged a block structure by the value of its LP over the blocks even while the prices were held in a box, when that value is no ceiling. Two rules did this: the one that drops a structure, and the one that picks between structures. That leaves 50 of bb1's 163 files undecided. Both rules are repaired (`22704b004` and `a574e6eef` on `53cf62454`).

## Build

One binary, `mip_block_bound` on against off: the freeze head once it is named, with the block bound (`d366b6528`, ported), a limit on its LPs (`LIMIT.md`, sha256 `dfe3f390…`) and both repairs. An addendum with the commit and the hashes of the binary, the scripts and the models goes to the coordinator before the first run. No other change goes in.

## Files

`bb2-files.tsv`, 57 files, sha256 `acf027b773b3cd5dc1f1b15f0189f821c9d37a033ae26e53bc191179c801df92`, all from bb1: the 49 other files that a fault left undecided, and the eight that kept a structure and that neither fault touched. The eight are there so that the cost is read on the same kind of file as in bb1. They include chromaticindex128-5, which missed bb1's cost line.

**Excluded by name: neos-1593097.** Both faults were found on it, and both repairs were tried on it. It is the only file that ran while either repair was written. The development files of bb1's `RULE.md` are excluded as before.

**snp-10-004-052 runs and counts for harm and cost, but can't be a gain.** The limit on the LPs was written because of its log in bb1. The limit never ran on it, nor on any other of the 57.

## Before any file counts

1. The harness passes `light`, `wide` and `edge` with the bound on, exit 0 each. This is done twice: as counted, with the bound starting after five counted seconds of search, and with the bound from the start of the search, because few of these models search for five seconds. The harness gets builds of the same source in which only these two defaults differ.
2. With the bound from the start it also passes `repeated-blocks`, `repeated-blocks-t8`, `kinds-in-bins`, `tree`, `tree-t8` and `light-t8`.
3. The fuzz runs find no wrong bound, and `proofcheck.py` refuses every proof that `proofmut.py` spoils.
4. With the proofs switched off, the search keeps its path on generated models with blocks.
5. No development file that the frozen build of bb1 ended by a proof is lost.

A failure is repaired and all five are done again. The files of the count don't run before that.

## Runs

8 threads, deterministic, 300 s, zero gaps, seeds 7301 to 7305, both arms of a file one after the other. Seed 7301 runs on every file in both arms, in full. The other four seeds run where either arm finishes seed 7301. A file that neither finishes can't meet line 1 and is listed with both bounds.

## Lines, read once when all runs have ended

1. **Gain:** at least two files from two MIPLIB groups finish on 4 or 5 of 5 seeds with the bound and on at most 1 without it.
2. **Harm:** no file finishes on 3 or more fewer seeds with the bound.
3. **Cost:** over the files that finish in both arms and keep a structure, the geometric mean of the ratios of times is at most 1.05, and no file's own mean is above 1.25.
4. **Answers:** none is wrong, by line 8 of bb1's `RULE.md` as amended (`AMENDMENT.md`, sha256 `e2a1eb08…`), and `proofcheck.py` accepts every proof that ends a search. One wrong answer or refused proof stops the count.

All met: the coordinator decides on landing it as an option that is off by default. Line 1 missed: CUT-72 is closed. Line 1 met and line 2 or 3 missed: CUT-72 is Parked with the figures. An interval or a file at a line is not run again on other seeds.

## No file counts twice

21 of the 57 files are also in the count of block bounds of thread T-01a2ab25 (`RULE-blocks.md`, sha256 `84476ca9…`, and its `ADDENDUM-1.md`, `c84a3e73…`): all 15 of its part 1 and all six of its part 3. The column "part of RULE-blocks.md" marks them. None is in its part 2. The two counts ask different things, and each reading of a file counts for different entries:

- **`RULE-blocks.md` asks whether the bound reaches the best known value.** Its reading counts for CUT-62 and CUT-63 only. It neither reopens nor closes CUT-72. It may name files on which the build is worth a run, as its addendum says, but bb2's list doesn't change for that.
- **bb2 asks whether the solver finishes.** Its reading counts for CUT-72 only. It neither reopens nor closes CUT-62 or CUT-63, also when a file finishes.
- The same holds for any of the 57 files that `RULE-blocks.md` adds later.

The addendum lets the coordinator decide from its figures whether to close all three entries. For CUT-72, bb2 decides instead.

## Known when this was written

bb1's results on all 57 files with the faulty build, on seeds 7201 to 7205. The block bounds that the counts of CUT-62 and CUT-63 computed for some of them, in `bb2-files.tsv`. On allcolor10 and allcolor58 that bound equals the first LP and the best known value, so blocks can't make them a gain. The repaired build without the limit on the LPs ends neos-1593097 on 5 of 5 seeds in 31 to 50 s. The bounds of `RULE-blocks.md` will be known before bb2 runs; they change neither the files nor the lines.

## Cost

After the freeze. At most 76 thread-hours for seed 7301, and about 100 in all.
