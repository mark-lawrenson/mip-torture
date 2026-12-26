# Research directions

Every idea we have had for making HiGHS faster, what happened to it, and what would make it worth another try.
Read this before you propose or start anything. Each ID links to the full entry: the mechanism, the evidence,
why it passed or failed, who proposed it and who checked it.

## Find something

Entries live in [`directions/`](directions/), one file a theme. Old names (brief letters, track numbers, option names,
commits) are in the entries, so search for any of them:

```sh
rg -i 'mip_node_basis|warm install' experiments/directions   # an idea, under any name it had
rg '^### .* · Killed$' experiments/directions                # everything with one status
rg -l 'Fable' experiments/directions                         # themes where a model took part
```

| Status | Meaning |
| --- | --- |
| Active | A thread is working on it now |
| Reopened | It was parked or killed, and a thread is working on a changed version |
| Parked | It waits for a machine, more seeds, a dependency or a decision. Nothing disproved it. A line missed by less than the noise belongs here |
| Unexplored | Proposed, with no test yet |
| Landed | On the fork's master, or on this repository's main for a measurement |
| Killed | The evidence says it doesn't work: the interval leaves no useful gain, or the cause of the loss is known. The entry says whether that sinks the idea or one version of it |

## Rules

- Search here first, and say in a sentence what you do differently.
- A killed idea may come back with a new reason, a repair or a changed solver around it. "Reopen if" is advice, not a condition.
- Many older entries were killed by a line on the size of the gain. A gain that was real and small is a part for a batch, so
  reopen it if it costs little to carry.
- Results from one model go to the others to attack. "Cross-examined by" records who did, and what they did.
- The coordinator updates this catalog when a round finishes. Workers send a draft entry with their result.
- Edit the entry, not the index: `python3 experiments/directions/index.py` checks every entry and rewrites the index.
- New results get a row in the [ledger](README.md) with the full numbers. The entry here gives the current state and links it.

An entry looks like this:

```md
### CUT-00 · A name someone would search for · Killed

- **Theme:** Cuts
- **Proposed by:** the model, and its role or thread
- **Cross-examined by:** who checked, repeated or attacked it, and how; or "none recorded"
- **Mechanism:** what it changes and why that should help. Also called: every other name it had.
- **Evidence:** the decisive numbers, with threads, seeds, file count and interval
- **Decision:** why it passed, failed or waits, against which line
- **Reopen if:** the change or finding that would justify another try
- **Links:** ledger rows, commits, threads
```

## Index

<!-- index begin -->

| Theme | Active | Reopened | Parked | Unexplored | Landed | Killed | All |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Tree size](#tree-size) | 3 | 0 | 13 | 3 | 6 | 59 | 84 |
| [Parallel search](#parallel-search) | 3 | 0 | 16 | 1 | 11 | 49 | 80 |
| [LP kernel](#lp-kernel) | 10 | 0 | 15 | 2 | 17 | 61 | 105 |
| [Cuts](#cuts) | 2 | 0 | 13 | 1 | 10 | 51 | 77 |
| [Presolve](#presolve) | 4 | 0 | 19 | 2 | 9 | 24 | 58 |
| [Conflict analysis](#conflict-analysis) | 1 | 0 | 6 | 0 | 7 | 19 | 33 |
| [Symmetry](#symmetry) | 1 | 0 | 3 | 1 | 5 | 9 | 19 |
| [Primal/LNS](#primallns) | 6 | 0 | 14 | 2 | 7 | 39 | 68 |
| [Structural](#structural) | 2 | 0 | 6 | 1 | 4 | 2 | 15 |
| [Measurement](#measurement) | 1 | 0 | 2 | 0 | 16 | 4 | 23 |
| [Rust port](#rust-port) | 0 | 0 | 2 | 0 | 3 | 1 | 6 |
| All | 33 | 0 | 109 | 13 | 95 | 318 | 568 |

## Tree size

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [TREE-01](directions/tree-size.md#tree-01--fresh-oracle-round-on-shrinking-the-tree--killed) | Fresh oracle round on shrinking the tree | Killed | the HiGHS Research Space, for Mark |
| [TREE-02](directions/tree-size.md#tree-02--local-binary-probing-at-tree-nodes-with-8-threads--killed) | Local binary probing at tree nodes with 8 threads | Killed | Neon (gap hunt against COPT and Gurobi) |
| [TREE-03](directions/tree-size.md#tree-03--keep-bounds-implied-by-both-strong-branching-children--parked) | Keep bounds implied by both strong-branching children | Parked | Neon for the current form; an earlier trial ran in an Astra 6.3 thread |
| [TREE-04](directions/tree-size.md#tree-04--node-selection-weights-between-lower-bound-and-estimate--landed) | Node-selection weights between lower bound and estimate | Landed | Opus 5.5 (Search worker) |
| [TREE-05](directions/tree-size.md#tree-05--size-of-the-per-model-settings-prize-four-arms--killed) | Size of the per-model settings prize (four arms) | Killed | Opus 5.5 (Track 3 worker) |
| [TREE-06](directions/tree-size.md#tree-06--probe-fractional-binaries-against-the-incumbent-before-queueing--parked) | Probe fractional binaries against the incumbent before queueing | Parked | Astra 6.3 (big swings oracle) |
| [TREE-07](directions/tree-size.md#tree-07--trial-trees-on-idle-root-cores-to-choose-settings--unexplored) | Trial trees on idle root cores to choose settings | Unexplored | Fable 5.2 (literature pick 5) |
| [TREE-08](directions/tree-size.md#tree-08--reliability-threshold-driven-by-measured-lp-work--active) | Reliability threshold driven by measured LP work | Active | Neon (gap hunt against COPT and Gurobi) |
| [TREE-09](directions/tree-size.md#tree-09--backdoor-branching-priorities--unexplored) | Backdoor branching priorities | Unexplored | considered by Fable 5.2 (literature oracle) |
| [TREE-10](directions/tree-size.md#tree-10--restart-when-a-tree-size-estimate-says-so--killed) | Restart when a tree-size estimate says so | Killed | considered by Fable 5.2 (literature oracle) |
| [TREE-11](directions/tree-size.md#tree-11--faster-branching-candidate-and-pseudocost-scoring--landed) | Faster branching candidate and pseudocost scoring | Landed | Opus 5.5 (Search worker) |
| [TREE-12](directions/tree-size.md#tree-12--expose-cut-round-node-round-and-restart-constants-as-options--landed) | Expose cut-round, node-round and restart constants as options | Landed | Opus 5.5 (Tuning worker) |
| [TREE-13](directions/tree-size.md#tree-13--size-of-the-strong-branching-budget-none-half-larger-shared-full--killed) | Size of the strong-branching budget (none, half, larger, shared, full) | Killed | Opus 5.5 (Search worker) for the half budget; Fable 5.2 for the full, zero, larger and shared budgets |
| [TREE-14](directions/tree-size.md#tree-14--strong-branching-lookahead-stop-after-candidates-that-do-not-improve--killed) | Strong-branching lookahead (stop after candidates that do not improve) | Killed | Opus 5.5 (first climb thread); the later replay came from the second wave of ideas, model not recorded |
| [TREE-15](directions/tree-size.md#tree-15--early-changes-to-branching-and-heuristic-budgets--killed) | Early changes to branching and heuristic budgets | Killed | not recorded |
| [TREE-16](directions/tree-size.md#tree-16--dive-into-the-child-with-more-inferences-per-objective-loss-first--killed) | Dive into the child with more inferences per objective loss first | Killed | Astra 6.3 (experiment backlog thread) |
| [TREE-17](directions/tree-size.md#tree-17--split-workers-between-finding-solutions-and-proving-the-bound--killed) | Split workers between finding solutions and proving the bound | Killed | not recorded (one of the lettered briefs next to Neon's A to C) |
| [TREE-18](directions/tree-size.md#tree-18--score-branching-candidates-by-tree-growth--killed) | Score branching candidates by tree growth | Killed | Astra 6.3 (research coordination thread) |
| [TREE-19](directions/tree-size.md#tree-19--svts-branching-score-binomial-tree-size-estimate--killed) | SVTS branching score (binomial tree-size estimate) | Killed | Fable 5.2 (literature pick 7) |
| [TREE-20](directions/tree-size.md#tree-20--ancestral-pseudocosts--killed) | Ancestral pseudocosts | Killed | Astra 6.3 (gap list 5, from SCIP) |
| [TREE-21](directions/tree-size.md#tree-21--record-a-cutoff-observation-when-a-child-lp-exceeds-the-bound--killed) | Record a cutoff observation when a child LP exceeds the bound | Killed | Neon (algorithm briefs) |
| [TREE-22](directions/tree-size.md#tree-22--share-pseudocosts-across-symmetric-columns--killed) | Share pseudocosts across symmetric columns | Killed | Opus 5.6 (speedup oracle) |
| [TREE-23](directions/tree-size.md#tree-23--branch-on-small-integer-sums-of-linked-variables--killed) | Branch on small integer sums of linked variables | Killed | Astra 6.3 (big swings oracle) |
| [TREE-24](directions/tree-size.md#tree-24--balanced-group-branching--killed) | Balanced group branching | Killed | not recorded |
| [TREE-25](directions/tree-size.md#tree-25--branch-on-tableau-gmi-disjunctions-as-new-integer-columns--killed) | Branch on tableau (GMI) disjunctions as new integer columns | Killed | Fable 5.2 (literature pick 5) |
| [TREE-26](directions/tree-size.md#tree-26--keep-one-worker-away-from-its-neighbours-subtrees--killed) | Keep one worker away from its neighbours' subtrees | Killed | Neon (algorithm briefs) |
| [TREE-27](directions/tree-size.md#tree-27--let-all-workers-vote-on-restarts-at-the-same-time--killed) | Let all workers vote on restarts at the same time | Killed | Neon (algorithm briefs) |
| [TREE-28](directions/tree-size.md#tree-28--restart-after-a-new-incumbent-fixes-many-columns--killed) | Restart after a new incumbent fixes many columns | Killed | Neon (algorithm briefs) |
| [TREE-29](directions/tree-size.md#tree-29--keep-the-live-search-tree-instead-of-restarting-after-branching--killed) | Keep the live search tree instead of restarting after branching | Killed | Astra 6.3 (experiment backlog thread) |
| [TREE-30](directions/tree-size.md#tree-30--take-nearby-queued-subtrees-first--killed) | Take nearby queued subtrees first | Killed | Astra 6.3 (research coordination thread) |
| [TREE-31](directions/tree-size.md#tree-31--start-the-second-child-from-the-first-childs-final-basis--killed) | Start the second child from the first child's final basis | Killed | Opus 5.5 (Search worker) |
| [TREE-32](directions/tree-size.md#tree-32--propagation-only-probing-at-main-tree-nodes--killed) | Propagation-only probing at main-tree nodes | Killed | Fable 5.2 (literature pick 4) |
| [TREE-33](directions/tree-size.md#tree-33--probe-overlapping-pairs-of-binaries--killed) | Probe overlapping pairs of binaries | Killed | Astra 6.3 (gap list 4) |
| [TREE-34](directions/tree-size.md#tree-34--two-row-propagation-at-tree-nodes--killed) | Two-row propagation at tree nodes | Killed | not recorded; an Astra 6.3 coordination thread is likely but was not confirmed |
| [TREE-35](directions/tree-size.md#tree-35--predict-cut-off-children-from-reduced-cost-rows-and-tighten-the-root-to-the-cutoff--killed) | Predict cut-off children from reduced-cost rows, and tighten the root to the cutoff | Killed | Fable 5.2 (literature picks 8 and 10) |
| [TREE-36](directions/tree-size.md#tree-36--prune-nodes-with-recent-lp-dual-multipliers--killed) | Prune nodes with recent LP dual multipliers | Killed | Astra 6.3 (research coordination thread) |
| [TREE-37](directions/tree-size.md#tree-37--cross-node-proof-cover--killed) | Cross-node proof cover | Killed | Astra 6.3 (big ideas, long shot 1) |
| [TREE-38](directions/tree-size.md#tree-38--sibling-proof-replay--killed) | Sibling proof replay | Killed | Fable 5.2 (literature oracle, long shot) |
| [TREE-39](directions/tree-size.md#tree-39--lagrangian-bounds-at-open-nodes--killed) | Lagrangian bounds at open nodes | Killed | Fable 5.2 (literature pick 2) |
| [TREE-40](directions/tree-size.md#tree-40--paired-shrinking-lps--killed) | Paired shrinking LPs | Killed | Astra 6.3 (big ideas, long shot 2) |
| [TREE-41](directions/tree-size.md#tree-41--reduced-cost-layers--killed) | Reduced-cost layers | Killed | Fable 5.2 (literature oracle, long shot) |
| [TREE-42](directions/tree-size.md#tree-42--leave-slack-rows-out-of-node-lps--killed) | Leave slack rows out of node LPs | Killed | not recorded |
| [TREE-43](directions/tree-size.md#tree-43--solve-both-children-while-the-parents-factor-is-live--killed) | Solve both children while the parent's factor is live | Killed | Opus 5.6 (speedup oracle) |
| [TREE-44](directions/tree-size.md#tree-44--reuse-child-lps-already-solved-in-strong-branching--killed) | Reuse child LPs already solved in strong branching | Killed | Opus 5.6 (speedup oracle) |
| [TREE-45](directions/tree-size.md#tree-45--use-a-workers-own-cutoff-in-objective-propagation--parked) | Use a worker's own cutoff in objective propagation | Parked | Fable 5.2 (tree gap hunt) |
| [TREE-46](directions/tree-size.md#tree-46--better-starting-pseudocost-for-a-direction-never-branched-on--killed) | Better starting pseudocost for a direction never branched on | Killed | Astra 6.3 (tree and LP oracle) |
| [TREE-47](directions/tree-size.md#tree-47--rank-branching-candidates-by-the-cost-of-repairing-one-tableau-row--killed) | Rank branching candidates by the cost of repairing one tableau row | Killed | Astra 6.3 (tree and LP oracle, round two) |
| [TREE-48](directions/tree-size.md#tree-48--stop-workers-testing-the-same-branching-column-twice-in-a-round--killed) | Stop workers testing the same branching column twice in a round | Killed | Fable 5.2 (tree and LP oracle, round two) |
| [TREE-49](directions/tree-size.md#tree-49--cap-the-iterations-of-each-strong-branching-lp--parked) | Cap the iterations of each strong-branching LP | Parked | Fable 5.2 (tree and LP oracle, round two) |
| [TREE-50](directions/tree-size.md#tree-50--keep-the-pseudocosts-learned-in-rens-and-rins-dives--killed) | Keep the pseudocosts learned in RENS and RINS dives | Killed | Fable 5.2 (tree and LP oracle, round two) |
| [TREE-51](directions/tree-size.md#tree-51--plunge-length--killed) | Plunge length | Killed | Opus 5.6 (tree-size oracle) |
| [TREE-52](directions/tree-size.md#tree-52--stop-strong-branching-trials-that-do-not-prune--killed) | Stop strong-branching trials that do not prune | Killed | GPT-6.3 Astra (tree-size oracle) |
| [TREE-53](directions/tree-size.md#tree-53--prefer-variables-that-stay-fractional-along-the-path--parked) | Prefer variables that stay fractional along the path | Parked | GPT-6.3 Astra (tree-size oracle) |
| [TREE-54](directions/tree-size.md#tree-54--always-restart-at-the-end-of-the-first-root--killed) | Always restart at the end of the first root | Killed | Fable 5.2 (tree-size oracle) |
| [TREE-55](directions/tree-size.md#tree-55--stop-a-plunge-at-a-node-with-a-poor-bound--killed) | Stop a plunge at a node with a poor bound | Killed | Opus 5.6 (oracle), from the split of the extra parallel work in PAR-47 |
| [TREE-56](directions/tree-size.md#tree-56--prune-a-node-whose-lp-strip-has-no-integral-point--landed) | Prune a node whose LP strip has no integral point | Landed | Opus 5.6, from the missing answers of the node-LP kernel stack |
| [TREE-60](directions/tree-size.md#tree-60--score-branching-candidates-by-pseudocost-and-tableau-row-together--parked) | Score branching candidates by pseudocost and tableau row together | Parked | Opus 5.6 (branching worker), from TREE-47 |
| [TREE-61](directions/tree-size.md#tree-61--test-strong-branching-candidates-best-first-and-stop-when-none-can-win--active) | Test strong-branching candidates best first and stop when none can win | Active | Opus 5.6 (branching worker) |
| [TREE-62](directions/tree-size.md#tree-62--take-the-cutoff-of-a-start-from-the-integral-objective--landed) | Take the cutoff of a start from the integral objective | Landed | Opus 5.6 (tree-size diagnosis) |
| [TREE-63](directions/tree-size.md#tree-63--offer-the-integral-solution-of-a-root-separation-round--parked) | Offer the integral solution of a root separation round | Parked | Opus 5.6 (stack thread), from the trace of the stored wrong answer `4946151d` |
| [TREE-64](directions/tree-size.md#tree-64--pseudocost-samples-test-only-the-side-that-lacks-them-and-count-a-branching-once--active) | Pseudocost samples: test only the side that lacks them, and count a branching once | Active | Opus 5.6 (small-win batch) |
| [TREE-65](directions/tree-size.md#tree-65--keep-the-pseudocosts-of-a-sub-mip-that-restarts--killed) | Keep the pseudocosts of a sub-MIP that restarts | Killed | Opus 5.6 (small-win batch) |
| [TREE-66](directions/tree-size.md#tree-66--count-an-integer-column-once-in-the-restart-rate--parked) | Count an integer column once in the restart rate | Parked | Opus 5.6 (restart audit of the node selection thread) |
| [TREE-67](directions/tree-size.md#tree-67--root-and-search-settings-chosen-by-model-structure--killed) | Root and search settings chosen by model structure | Killed | Opus 5.6 (root tuning), from the owner's request for structure-driven tuning of the first phase |
| [TREE-68](directions/tree-size.md#tree-68--bound-a-node-by-adding-up-gomory-rows--killed) | Bound a node by adding up Gomory rows | Killed | Opus 5.6 (SCIP comparison) |
| [TREE-69](directions/tree-size.md#tree-69--close-several-strong-branching-sides-before-the-next-lp--killed) | Close several strong-branching sides before the next LP | Killed | Opus 5.6 (SCIP comparison), from SCIP's `branch_relpscost.c` |
| [TREE-70](directions/tree-size.md#tree-70--return-to-the-cut-loop-after-root-strong-branching-fixes-a-column--unexplored) | Return to the cut loop after root strong branching fixes a column | Unexplored | Opus 5.6 (SCIP comparison), from SCIP's `solve.c` |
| [TREE-72](directions/tree-size.md#tree-72--putting-back-the-open-nodes-of-a-deep-dive-ignores-the-time-limit--parked) | Putting back the open nodes of a deep dive ignores the time limit | Parked | Opus 5.6 (dual-bound thread), found as a run that did not stop |
| [TREE-73](directions/tree-size.md#tree-73--propagate-the-dual-bound-through-the-objective-row--killed) | Propagate the dual bound through the objective row | Killed | Opus 5.6 (tree-size diagnosis), from SCIP's `prop_pseudoobj.c` |
| [TREE-74](directions/tree-size.md#tree-74--a-rejected-solution-makes-an-infeasible-mip-end-as-optimal--landed) | A rejected solution makes an infeasible MIP end as optimal | Landed | the coordinator (Opus 5.6), after `edge` failed on a repair set; Opus 5.6 (tree-size diagnosis) traced and repaired it |
| [TREE-75](directions/tree-size.md#tree-75--restart-the-root-less-often-or-more-often--killed) | Restart the root less often, or more often | Killed | Opus 5.6 (root-to-proof thread) |
| [TREE-77](directions/tree-size.md#tree-77--close-a-node-with-one-split-over-several-columns--killed) | Close a node with one split over several columns | Killed | Opus 5.6 (thread on multi-column splits), for the HiGHS Research Space |
| [TREE-76](directions/tree-size.md#tree-76--start-the-tree-again-from-its-root-with-all-it-has-learnt--killed) | Start the tree again from its root with all it has learnt | Killed | Opus 5.6 (8-thread coordinator thread), for the Space's request of 2026-12-24 |
| [TREE-78](directions/tree-size.md#tree-78--prune-a-node-when-other-values-of-its-fixed-columns-are-cheaper-and-use-no-more-of-any-row--killed) | Prune a node when other values of its fixed columns are cheaper and use no more of any row | Killed | Opus 5.6 (thread on ideas outside the node LP kernel), for the Space's request of 2026-12-24 |
| [TREE-79](directions/tree-size.md#tree-79--remember-strong-branching-results-along-the-path--killed) | Remember strong-branching results along the path | Killed | Opus 5.6 (Path A thread) |
| [TREE-80](directions/tree-size.md#tree-80--test-the-side-that-will-probably-close-before-choosing-the-branching-column--killed) | Test the side that will probably close before choosing the branching column | Killed | Opus 5.6 (Path A thread), from the split of the trial-memory count |
| [TREE-81](directions/tree-size.md#tree-81--test-more-branching-columns-where-a-thread-would-otherwise-be-idle--killed) | Test more branching columns where a thread would otherwise be idle | Killed | the coordinator (Opus 5.6), for the 4x target; the rule by Opus 5.6 (search control thread) |
| [TREE-82](directions/tree-size.md#tree-82--refute-objective-targets-below-the-optimum-one-after-the-other--killed) | Refute objective targets below the optimum, one after the other | Killed | Opus 5.6 (hard-model thread), tested by a subagent of the thread |
| [TREE-83](directions/tree-size.md#tree-83--branching-candidates-that-gain-on-one-side-only-all-tie--killed) | Branching candidates that gain on one side only all tie | Killed | Opus 5.6 (hard-model thread), found by a subagent of the thread |
| [TREE-84](directions/tree-size.md#tree-84--restart-the-tree-again-only-if-the-last-restart-paid--parked) | Restart the tree again only if the last restart paid | Parked | Opus 5.6 (adaptive-search thread), from the logs of a census of slow files |
| [TREE-85](directions/tree-size.md#tree-85--weigh-conflicts-and-inferences-more-or-pseudocosts-later-when-choosing-the-branching-column--killed) | Weigh conflicts and inferences more, or pseudocosts later, when choosing the branching column | Killed | Opus 5.6 (correctness thread), for files that time out in the tree |
| [TREE-86](directions/tree-size.md#tree-86--solve-an-expensive-subtree-as-a-model-of-its-own--parked) | Solve an expensive subtree as a model of its own | Parked | Opus 5.6 (adaptive-search thread), for files that time out in the tree |
| [TREE-87](directions/tree-size.md#tree-87--branch-by-the-size-of-the-subtrees-a-column-has-led-to--parked) | Branch by the size of the subtrees a column has led to | Parked | Opus 5.6 (adaptive-search thread), from the node logs of T-01a2a528 |
| [TREE-88](directions/tree-size.md#tree-88--race-a-few-policies-from-one-state-of-a-stalled-tree-and-keep-the-leader--parked) | Race a few policies from one state of a stalled tree and keep the leader | Parked | Opus 5.6 (adaptive-search thread), from its fork table of stalled trees and the runs of TREE-86 |

## Parallel search

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [PAR-01](directions/parallel-search.md#par-01--early-round-end-at-dive-boundaries--landed) | Early round end at dive boundaries | Landed | Opus 5.5 (parallel worker P), as the repair for the half-finisher round end |
| [PAR-02](directions/parallel-search.md#par-02--why-8-threads-do-more-work-than-1-worker-start-up-and-shared-pseudocosts--killed) | Why 8 threads do more work than 1: worker start-up and shared pseudocosts | Killed | Fable 5.2 (work-inflation oracle, then the T4 diagnostic) |
| [PAR-03](directions/parallel-search.md#par-03--stack-of-parked-gains-eight-prepared-nodes-s2-and-track-1--landed) | Stack of parked gains: eight prepared nodes, S2 and Track 1 | Landed | Opus 5.6 (research coordination) |
| [PAR-04](directions/parallel-search.md#par-04--eight-prepared-nodes-per-worker-per-round--landed) | Eight prepared nodes per worker per round | Landed | Opus 5.5 (parallel MIP scaling worker); the idle-core analysis (Opus 5.5) proposed it again as item I1 |
| [PAR-05](directions/parallel-search.md#par-05--lp-iteration-budget-per-worker-per-round--parked) | LP-iteration budget per worker per round | Parked | Fable 5.2 (tree and 8-thread gap hunt) |
| [PAR-06](directions/parallel-search.md#par-06--suspended-plunges-across-rounds-with-two-prepared-nodes--parked) | Suspended plunges across rounds with two prepared nodes | Parked | Opus 5.5 (deterministic parallel efficiency track) |
| [PAR-07](directions/parallel-search.md#par-07--idle-threads-solve-strong-branching-lps-during-ramp-up--parked) | Idle threads solve strong-branching LPs during ramp-up | Parked | Opus 5.5 (research coordination) |
| [PAR-08](directions/parallel-search.md#par-08--root-sub-mips-beside-the-cut-loop--parked) | Root sub-MIPs beside the cut loop | Parked | Fable 5.2 (architecture oracle), as the parallel root |
| [PAR-09](directions/parallel-search.md#par-09--root-sub-mips-as-deterministic-tasks-while-the-tree-starts--parked) | Root sub-MIPs as deterministic tasks while the tree starts | Parked | Fable 5.2 (5x roadmap, revision 13) |
| [PAR-10](directions/parallel-search.md#par-10--four-search-threads-plus-helpers-against-eight--parked) | Four search threads plus helpers against eight | Parked | Fable 5.2 (results analyst), as brief 28 |
| [PAR-11](directions/parallel-search.md#par-11--remove-the-single-worker-penalty-of-the-multi-worker-path--unexplored) | Remove the single-worker penalty of the multi-worker path | Unexplored | Fable 5.2 (work-inflation oracle), as swing 3 |
| [PAR-12](directions/parallel-search.md#par-12--start-all-eight-workers-sooner-in-ramp-up--killed) | Start all eight workers sooner in ramp-up | Killed | Opus 5.5 (idle-core analysis), as item I3 |
| [PAR-13](directions/parallel-search.md#par-13--shorten-or-overlap-the-serial-sync-between-rounds--landed) | Shorten or overlap the serial sync between rounds | Landed | Opus 5.5 (idle-core analysis), as item I4; profile and patch by Opus 5.6 |
| [PAR-14](directions/parallel-search.md#par-14--hand-open-nodes-out-of-plunges-when-the-queue-is-starved--killed) | Hand open nodes out of plunges when the queue is starved | Killed | Opus 5.5 (idle-core analysis), as item I5 |
| [PAR-15](directions/parallel-search.md#par-15--opportunistic-parallel-search-mip_opportunistic_search--landed) | Opportunistic parallel search, `mip_opportunistic_search` | Landed | Opus 5.5 (parallel MIP scaling worker) |
| [PAR-16](directions/parallel-search.md#par-16--scheduler-no-longer-strands-a-task--landed) | Scheduler no longer strands a task | Landed | Opus 5.5 (parallel worker P, which hit the hang) |
| [PAR-17](directions/parallel-search.md#par-17--end-every-round-on-a-deterministic-work-clock--killed) | End every round on a deterministic work clock | Killed | Opus 5.5 (parallel MIP scaling worker) |
| [PAR-18](directions/parallel-search.md#par-18--end-the-round-when-half-the-workers-finish-at-prepared-node-boundaries--killed) | End the round when half the workers finish, at prepared-node boundaries | Killed | Fable 5.2 (5x roadmap, revision 42) |
| [PAR-19](directions/parallel-search.md#par-19--barrier-free-tree-search-with-work-stealing--killed) | Barrier-free tree search with work stealing | Killed | Fable 5.2 (architecture oracle), as asynchronous tree search |
| [PAR-20](directions/parallel-search.md#par-20--share-the-incumbent-cutoff-during-a-round--parked) | Share the incumbent cutoff during a round | Parked | Opus 5.5 (barrier-free search worker and coordinator) |
| [PAR-21](directions/parallel-search.md#par-21--hand-out-fewer-nodes-per-round-one-or-two-prepared-nodes--killed) | Hand out fewer nodes per round: one or two prepared nodes | Killed | Fable 5.2 (work-inflation oracle), as swing 1 |
| [PAR-22](directions/parallel-search.md#par-22--node-limit-of-25-per-worker-instead-of-100--killed) | Node limit of 25 per worker instead of 100 | Killed | Fable 5.2 (tree and 8-thread gap hunt) |
| [PAR-23](directions/parallel-search.md#par-23--separate-only-at-each-workers-first-node-of-a-round--killed) | Separate only at each worker's first node of a round | Killed | Fable 5.2 (work-inflation oracle), as swing 2 |
| [PAR-24](directions/parallel-search.md#par-24--deferred-probing-at-the-sync--killed) | Deferred probing at the sync | Killed | Fable 5.2 (tree and 8-thread gap hunt), as G2 |
| [PAR-25](directions/parallel-search.md#par-25--tree-heuristics-during-ramp-up--parked) | Tree heuristics during ramp-up | Parked | Fable 5.2 (tree and 8-thread gap hunt), as H1 |
| [PAR-26](directions/parallel-search.md#par-26--fixed-serial-warm-up-of-100-nodes-before-ramp-up--killed) | Fixed serial warm-up of 100 nodes before ramp-up | Killed | Fable 5.2 (T4 diagnostic) |
| [PAR-27](directions/parallel-search.md#par-27--forked-subtree-forest--killed) | Forked subtree forest | Killed | Astra 6.3 (big swings oracle) |
| [PAR-28](directions/parallel-search.md#par-28--rebuild-the-tree-search-with-owned-queues-and-delayed-packets--killed) | Rebuild the tree search with owned queues and delayed packets | Killed | Fable 5.2 (5x roadmap, revision 9) |
| [PAR-29](directions/parallel-search.md#par-29--worker-roles-four-hunters-four-provers--killed) | Worker roles: four hunters, four provers | Killed | Fable 5.2 (5x roadmap, revision 11) |
| [PAR-30](directions/parallel-search.md#par-30--row-keyed-parent-basis-for-queued-nodes-without-the-parents-cut-rows--killed) | Row-keyed parent basis for queued nodes, without the parent's cut rows | Killed | Fable 5.2 (5x roadmap), as step 2 of the rebuild |
| [PAR-31](directions/parallel-search.md#par-31--depth-two-sibling-release-with-ordered-commits--killed) | Depth-two sibling release with ordered commits | Killed | Astra 6.3 (gap list item 7) |
| [PAR-32](directions/parallel-search.md#par-32--best-bound-tree-order-until-the-root-tasks-deliver--killed) | Best-bound tree order until the root tasks deliver | Killed | Fable 5.2 (5x roadmap, revision 16) |
| [PAR-33](directions/parallel-search.md#par-33--solve-the-second-childs-lp-on-a-helper--killed) | Solve the second child's LP on a helper | Killed | Fable 5.2 (combinations oracle), as brief 10 |
| [PAR-34](directions/parallel-search.md#par-34--parallel-strong-branching-at-the-root--killed) | Parallel strong branching at the root | Killed | Opus 5.5 (research coordination), after the parallel worker's finding |
| [PAR-35](directions/parallel-search.md#par-35--race-concurrent-roots-with-different-seeds--killed) | Race concurrent roots with different seeds | Killed | Fable 5.2 (architecture oracle), as racing ramp-up with shared incumbents |
| [PAR-36](directions/parallel-search.md#par-36--race-hipo-on-eight-threads-against-simplex-for-the-first-root-lp--killed) | Race HiPO on eight threads against simplex for the first root LP | Killed | not recorded; it was in the backlog on 2026-12-18 as a root race on idle cores |
| [PAR-37](directions/parallel-search.md#par-37--run-serial-phases-outside-the-tree-on-idle-cores--killed) | Run serial phases outside the tree on idle cores | Killed | Opus 5.5 (research coordination), as Track C |
| [PAR-38](directions/parallel-search.md#par-38--hand-separator-rows-to-idle-workers--killed) | Hand separator rows to idle workers | Killed | Fable 5.2 (combinations oracle) |
| [PAR-39](directions/parallel-search.md#par-39--prepare-the-restarted-root-on-an-idle-core--killed) | Prepare the restarted root on an idle core | Killed | Fable 5.2 (combinations oracle), as brief 11 |
| [PAR-40](directions/parallel-search.md#par-40--detach-tree-sub-mips-from-the-search-round--killed) | Detach tree sub-MIPs from the search round | Killed | Fable 5.2 (combinations oracle), as brief 24 |
| [PAR-41](directions/parallel-search.md#par-41--run-a-root-sub-mips-own-tree-on-the-parents-idle-workers--killed) | Run a root sub-MIP's own tree on the parent's idle workers | Killed | Opus 5.5 (research coordination), as brief 26 |
| [PAR-42](directions/parallel-search.md#par-42--run-root-reduced-cost-and-rens-as-two-parallel-tasks--killed) | Run root reduced cost and RENS as two parallel tasks | Killed | the HiGHS Research Space, as brief 27 variant A (model not recorded); Fable 5.2 designed the count |
| [PAR-43](directions/parallel-search.md#par-43--run-nested-sub-mip-pairs-side-by-side--killed) | Run nested sub-MIP pairs side by side | Killed | the HiGHS Research Space, as brief 27 variants B and C (model not recorded); Fable 5.2 designed the count |
| [PAR-44](directions/parallel-search.md#par-44--start-nested-sub-mips-beside-the-parent-sub-mips-cut-loop--killed) | Start nested sub-MIPs beside the parent sub-MIP's cut loop | Killed | Fable 5.2 (5x roadmap, revision 42), as rank 2 |
| [PAR-45](directions/parallel-search.md#par-45--remove-allocation-and-false-sharing-at-8-threads--killed) | Remove allocation and false sharing at 8 threads | Killed | Neon (gap hunt against COPT and Gurobi) |
| [PAR-46](directions/parallel-search.md#par-46--give-each-workers-lp-the-binding-cut-rows-of-the-others--parked) | Give each worker's LP the binding cut rows of the others | Parked | Opus 5.6 (COPT-gap oracle) |
| [PAR-47](directions/parallel-search.md#par-47--where-the-extra-lp-work-at-many-threads-goes--landed) | Where the extra LP work at many threads goes | Landed | Opus 5.6 (oracle), after PAR-02 left the cause open |
| [PAR-48](directions/parallel-search.md#par-48--apply-the-workers-dual-proofs-at-the-sync--killed) | Apply the workers' dual proofs at the sync | Killed | Opus 5.6 (oracle) |
| [PAR-49](directions/parallel-search.md#par-49--exchange-what-workers-learn-inside-a-round--killed) | Exchange what workers learn inside a round | Killed | Opus 5.6 (oracle) |
| [PAR-50](directions/parallel-search.md#par-50--pseudocosts-that-all-workers-share--killed) | Pseudocosts that all workers share | Killed | Opus 5.6 (research coordination), from PAR-47's count by part |
| [PAR-51](directions/parallel-search.md#par-51--exchange-with-a-fixed-lag-in-which-nobody-waits--killed) | Exchange with a fixed lag in which nobody waits | Killed | Opus 5.6 (research coordination), from PAR-49 |
| [PAR-52](directions/parallel-search.md#par-52--split-the-tree-between-workers-in-a-better-way--killed) | Split the tree between workers in a better way | Killed | the owner asked for a change of structure; Opus 5.6 (research coordination) wrote the brief |
| [PAR-53](directions/parallel-search.md#par-53--a-round-end-clock-that-follows-time-better-than-lp-iterations--parked) | A round-end clock that follows time better than LP iterations | Parked | Opus 5.6 (parallel-search oracle) |
| [PAR-54](directions/parallel-search.md#par-54--where-the-wall-goes-at-8-workers--landed) | Where the wall goes at 8 workers | Landed | Opus 5.6 (parallel-search oracle) |
| [PAR-55](directions/parallel-search.md#par-55--idle-cores-do-a-busy-workers-strong-branching-and-separator-rows--killed) | Idle cores do a busy worker's strong branching and separator rows | Killed | Opus 5.6 (parallel-search oracle), as the combined design asked for by the coordinator |
| [PAR-56](directions/parallel-search.md#par-56--release-a-workers-own-cuts-when-they-leave-its-lp--parked) | Release a worker's own cuts when they leave its LP | Parked | Opus 5.6 (PAR-50's thread), from its last ablation |
| [PAR-57](directions/parallel-search.md#par-57--a-round-end-clock-of-counted-work--landed) | A round-end clock of counted work | Landed | Opus 5.6 (parallel redesign thread); PAR-53 is the earlier form |
| [PAR-58](directions/parallel-search.md#par-58--let-a-worker-separate-global-cuts-that-only-other-workers-lps-hold--active) | Let a worker separate global cuts that only other workers' LPs hold | Active | Opus 5.6 (small-win batch), from commit `b097cdb71` of upstream HiGHS (#3986) by Mark Turner; T-01a2a1cf-d1ba found it in the code on its own |
| [PAR-59](directions/parallel-search.md#par-59--keep-the-pseudocosts-of-the-last-round-at-a-tree-restart--parked) | Keep the pseudocosts of the last round at a tree restart | Parked | Opus 5.6 (small-win batch); T-01a2a1cf-d1ba found it in the code on its own |
| [PAR-60](directions/parallel-search.md#par-60--shared-incumbent-written-from-a-worker-and-the-acquire-order-of-popsleeper--landed) | Shared incumbent written from a worker, and the acquire order of popSleeper | Landed | T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46; the second part is upstream #3992 |
| [PAR-62](directions/parallel-search.md#par-62--four-repairs-of-what-a-worker-doesnt-see-during-a-round--active) | Four repairs of what a worker doesn't see during a round | Active | Opus 5.6 (small-win batch); T-01a2a1cf-d1ba found (a) and (b) in the code on its own |
| [PAR-63](directions/parallel-search.md#par-63--sync-proofs-of-infeasibility-as-proofs-and-reset-ages-in-a-workers-own-pool-at-once--killed) | Sync proofs of infeasibility as proofs, and reset ages in a worker's own pool at once | Killed | Opus 5.6 (small-win batch); T-01a2a1cf-d1ba found both in the code on its own |
| [PAR-64](directions/parallel-search.md#par-64--what-node-order-switching-and-dispatch-could-give-at-most--landed) | What node order, switching and dispatch could give at most | Landed | Opus 5.6 (node selection thread), for the Space's request of 2026-12-23 |
| [PAR-65](directions/parallel-search.md#par-65--workers-share-the-strong-branching-of-the-few-open-nodes--killed) | Workers share the strong branching of the few open nodes | Killed | Opus 5.6 (node selection thread) |
| [PAR-66](directions/parallel-search.md#par-66--a-worker-that-has-used-its-nodes-works-on-until-the-round-is-over--killed) | A worker that has used its nodes works on until the round is over | Killed | Opus 5.6 (dispatch audit) |
| [PAR-67](directions/parallel-search.md#par-67--whole-solves-with-other-settings-beside-the-root--killed) | Whole solves with other settings beside the root | Killed | Opus 5.6 (portfolio and primal-first thread), for the Space's request of 2026-12-23 |
| [PAR-68](directions/parallel-search.md#par-68--even-prices-for-the-work-of-the-roots-cut-rounds--killed) | Even prices for the work of the root's cut rounds | Killed | Opus 5.6 (portfolio and primal-first thread), after PAR-67 had failed on uneven clocks |
| [PAR-69](directions/parallel-search.md#par-69--idle-threads-take-the-separator-rows-on-todays-exact-path--parked) | Idle threads take the separator rows on today's exact path | Parked | Opus 5.6 (solo-worker wall thread), for the Space's request of 2026-12-23 |
| [PAR-70](directions/parallel-search.md#par-70--open-the-tree-on-idle-threads-while-the-root-still-cuts--killed) | Open the tree on idle threads while the root still cuts | Killed | Opus 5.6 (solo-worker wall thread), for the Space's request of 2026-12-23 |
| [PAR-71](directions/parallel-search.md#par-71--rolling-epochs-without-a-round-barrier-with-live-plunges--killed) | Rolling epochs without a round barrier, with live plunges | Killed | Opus 5.6 (8-thread coordinator thread), for the Space's request of 2026-12-24 |
| [PAR-72](directions/parallel-search.md#par-72--idle-cores-solve-the-next-strong-branching-trials-from-one-fixed-start--active) | Idle cores solve the next strong-branching trials from one fixed start | Active | Opus 5.6 (structural LP-engine thread, Brief B), as the repaired strong-branching half of PAR-55 |
| [PAR-73](directions/parallel-search.md#par-73--idle-cores-race-each-node-lp-with-other-pivot-rules--parked) | Idle cores race each node LP with other pivot rules | Parked | Opus 5.6 (structural LP-engine thread) |
| [PAR-74](directions/parallel-search.md#par-74--run-a-trees-first-sub-mip-beside-the-tree-and-hand-its-solution-over-later--killed) | Run a tree's first sub-MIP beside the tree and hand its solution over later | Killed | Opus 5.6 (solo-worker wall thread) |
| [PAR-75](directions/parallel-search.md#par-75--run-a-trees-later-sub-mips-one-at-a-time-on-a-thread-of-their-own--killed) | Run a tree's later sub-MIPs one at a time on a thread of their own | Killed | Opus 5.6 (8-thread coordinator thread), for the Space's request of 2026-12-24 |
| [PAR-76](directions/parallel-search.md#par-76--search-on-beside-a-sub-mip-as-if-it-finds-nothing-and-throw-that-work-away-if-it-does--killed) | Search on beside a sub-MIP as if it finds nothing, and throw that work away if it does | Killed | Opus 5.6 (thread on ideas outside the node LP kernel), for the Space's request of 2026-12-24 |
| [PAR-77](directions/parallel-search.md#par-77--idle-threads-take-separator-rows-inside-sub-mips-and-small-rounds-too--parked) | Idle threads take separator rows inside sub-MIPs and small rounds too | Parked | Opus 5.6 (idle-thread work-sharing thread), for the Space's request of 2026-12-24 |
| [PAR-78](directions/parallel-search.md#par-78--stop-proving-and-race-eight-searches-when-only-a-solution-is-missing--killed) | Stop proving and race eight searches when only a solution is missing | Killed | Opus 5.6 (new adaptive mechanisms thread) |
| [PAR-79](directions/parallel-search.md#par-79--real-prices-for-the-main-threads-work-at-the-root-so-that-large-models-dont-wait-for-lanes--killed) | Real prices for the main thread's work at the root, so that large models don't wait for lanes | Killed | Opus 5.6 (thread on ideas outside the node LP kernel), after HEUR-59 had failed at its count |
| [PAR-80](directions/parallel-search.md#par-80--count-highss-simplex-at-the-root-by-its-own-work-where-that-is-less-than-its-rows--parked) | Count HiGHS's simplex at the root by its own work where that is less than its rows | Parked | Opus 5.6 (new adaptive mechanisms thread), from logs of slow roots |
| [PAR-81](directions/parallel-search.md#par-81--random-numbers-of-its-own-for-each-start-row-of-the-path-separator-so-that-idle-threads-can-take-the-rows--killed) | Random numbers of its own for each start row of the path separator, so that idle threads can take the rows | Killed | Opus 5.6 (thread on the serial share at 8 threads), as the first condition in PAR-77's "Reopen if" |

## LP kernel

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [LP-01](directions/lp-kernel.md#lp-01--hand-a-stuck-first-root-lp-from-simplex-to-an-interior-point-solver--landed) | Hand a stuck first root LP from simplex to an interior-point solver | Landed | Fable 5.2 (roadmap oracle) |
| [LP-02](directions/lp-kernel.md#lp-02--warm-lp-starts-for-nodes-taken-from-the-queue--landed) | Warm LP starts for nodes taken from the queue | Landed | Fable 5.2 (combinations and repairs oracle) |
| [LP-03](directions/lp-kernel.md#lp-03--dual-simplex-kernel-speedups-with-a-dedicated-lp-benchmark--killed) | Dual simplex kernel speedups with a dedicated LP benchmark | Killed | the HiGHS Research Space, for Mark |
| [LP-04](directions/lp-kernel.md#lp-04--skip-most-of-the-dual-ratio-test-when-the-first-group-suffices--killed) | Skip most of the dual ratio test when the first group suffices | Killed | Astra 6.3 (tree and LP oracle) |
| [LP-05](directions/lp-kernel.md#lp-05--carry-dual-steepest-edge-weights-across-node-restores-and-cut-rounds--parked) | Carry dual steepest-edge weights across node restores and cut rounds | Parked | Fable 5.2 (second wave for node bases, sixth wave for cut rounds); Opus 5.5 (Search worker) for the P1 design |
| [LP-06](directions/lp-kernel.md#lp-06--split-the-steepest-edge-weight-recompute-over-idle-workers--parked) | Split the steepest-edge weight recompute over idle workers | Parked | Fable 5.2 (combinations and repairs oracle) |
| [LP-07](directions/lp-kernel.md#lp-07--highss-parallel-dual-simplex-for-stuck-energy-roots--parked) | HiGHS's parallel dual simplex for stuck energy roots | Parked | Fable 5.2 (combinations and repairs oracle, brief 9) |
| [LP-08](directions/lp-kernel.md#lp-08--choose-primal-or-devex-simplex-for-the-clean-up-after-crossover--parked) | Choose primal or Devex simplex for the clean-up after crossover | Parked | Opus 5.5 (HiPO and Simplex workers) |
| [LP-09](directions/lp-kernel.md#lp-09--hipo-system-choice-by-cost-with-a-fresh-ipx-restart--parked) | HiPO system choice by cost, with a fresh IPX restart | Parked | Fable 5.2 (fifth wave to 2x) |
| [LP-10](directions/lp-kernel.md#lp-10--work-budget-on-cold-dual-simplex-then-hipo-for-standalone-lps--parked) | Work budget on cold dual simplex, then HiPO, for standalone LPs | Parked | Fable 5.2 (sixth wave to 2x) |
| [LP-11](directions/lp-kernel.md#lp-11--keep-a-stack-of-simplex-iterates-with-their-factors-at-nodes--parked) | Keep a stack of simplex iterates with their factors at nodes | Parked | Fable 5.2 (roadmap, Track 4) for factor reuse; Opus 5.5 (Track 4 worker) for the stack |
| [LP-12](directions/lp-kernel.md#lp-12--compute-fresh-steepest-edge-weights-by-columns--parked) | Compute fresh steepest-edge weights by columns | Parked | Fable 5.2 (LP gap hunt) |
| [LP-13](directions/lp-kernel.md#lp-13--small-identical-path-simplex-items-waiting-to-land--landed) | Small identical-path simplex items waiting to land | Landed | Opus 5.5 (Simplex and LP relaxation workers) |
| [LP-14](directions/lp-kernel.md#lp-14--reuse-hipo-scratch-buffers--parked) | Reuse HiPO scratch buffers | Parked | the Transition Zero list (item 9) |
| [LP-15](directions/lp-kernel.md#lp-15--fewer-whole-lp-passes-in-each-node-re-solve--landed) | Fewer whole-LP passes in each node re-solve | Landed | Fable 5.2 (LP gap hunt) |
| [LP-16](directions/lp-kernel.md#lp-16--reuse-the-dual-workspace-and-pair-dense-row-pricing--landed) | Reuse the dual workspace and pair dense row pricing | Landed | not recorded |
| [LP-17](directions/lp-kernel.md#lp-17--hipo-factorisation-stack--landed) | HiPO factorisation stack | Landed | Fable 5.2 for the solve-kernel part (Track J, fourth wave) and the third-wave tracks; other parts not recorded |
| [LP-18](directions/lp-kernel.md#lp-18--small-wins-batches-lp-items--landed) | Small wins batches, LP items | Landed | Opus 5.5 (HiPO, LU kernels, Simplex, LP relaxation and Propagation workers) |
| [LP-19](directions/lp-kernel.md#lp-19--restore-factor-and-weight-status-with-a-stored-iterate--landed) | Restore factor and weight status with a stored iterate | Landed | Opus 5.5 (Track 4 worker) |
| [LP-20](directions/lp-kernel.md#lp-20--keep-hipos-blas-calls-on-one-thread-when-openblas-has-no-locks--landed) | Keep HiPO's BLAS calls on one thread when OpenBLAS has no locks | Landed | Opus 5.5 (HiPO worker) |
| [LP-21](directions/lp-kernel.md#lp-21--hipo-and-lp-correctness-fixes--landed) | HiPO and LP correctness fixes | Landed | not recorded for each fix; the later stall fixes came from the Opus 5.5 HiPO worker |
| [LP-22](directions/lp-kernel.md#lp-22--walk-back-to-a-stored-basis-by-forced-pivots--killed) | Walk back to a stored basis by forced pivots | Killed | Fable 5.2 (LP gap hunt) |
| [LP-23](directions/lp-kernel.md#lp-23--lazy-steepest-edge-weights-with-a-cut-row-weight-carry--killed) | Lazy steepest-edge weights, with a cut-row weight carry | Killed | Neon (Brief D); an Opus 5.5 Track 4 worker for the earlier lazy form |
| [LP-24](directions/lp-kernel.md#lp-24--approximate-steepest-edge-update-without-the-extra-forward-solve--killed) | Approximate steepest-edge update without the extra forward solve | Killed | Fable 5.2 (LP gap hunt) |
| [LP-25](directions/lp-kernel.md#lp-25--no-cost-perturbation-on-warm-node-solves--killed) | No cost perturbation on warm node solves | Killed | Astra 6.3 worker thread (M31) and later Fable 5.2 (LP gap hunt) |
| [LP-26](directions/lp-kernel.md#lp-26--devex-pricing-for-node-re-solves--killed) | Devex pricing for node re-solves | Killed | Astra 6.3 worker thread (M24); Opus 5.5 (Track 4) built it |
| [LP-27](directions/lp-kernel.md#lp-27--rule-for-switching-between-steepest-edge-and-devex-on-stuck-roots--killed) | Rule for switching between steepest edge and Devex on stuck roots | Killed | Opus 5.5 (Simplex worker) |
| [LP-28](directions/lp-kernel.md#lp-28--restrict-the-steepest-edge-forward-solve-to-the-rows-it-needs--killed) | Restrict the steepest-edge forward solve to the rows it needs | Killed | Fable 5.2 (third wave) |
| [LP-29](directions/lp-kernel.md#lp-29--parallel-triangular-solves-and-parallel-factorisation--killed) | Parallel triangular solves and parallel factorisation | Killed | the HiGHS Research Space |
| [LP-30](directions/lp-kernel.md#lp-30--split-simplex-row-loops-across-the-thread-pool--killed) | Split simplex row loops across the thread pool | Killed | Fable 5.2 (combinations and repairs oracle, brief 9: helper kernels); the coordinator after an LU profile |
| [LP-31](directions/lp-kernel.md#lp-31--vector-and-batched-kernels-for-the-upper-triangular-forward-solve--killed) | Vector and batched kernels for the upper-triangular forward solve | Killed | Astra 6.3 (four routes to 2x) for middle density; Sol 6.2 for grouped loads |
| [LP-32](directions/lp-kernel.md#lp-32--predict-solve-density-to-choose-sparse-or-dense-kernels--killed) | Predict solve density to choose sparse or dense kernels | Killed | Opus 5.5 (LU kernels worker) |
| [LP-33](directions/lp-kernel.md#lp-33--share-factor-reads-between-forward-solves-of-one-pivot--killed) | Share factor reads between forward solves of one pivot | Killed | Astra 6.3 worker thread (M14) |
| [LP-34](directions/lp-kernel.md#lp-34--avoid-zero-step-pivots-by-positive-edge-pricing--killed) | Avoid zero-step pivots by positive-edge pricing | Killed | Astra 6.3 worker thread (M18) |
| [LP-35](directions/lp-kernel.md#lp-35--prefer-sparse-entering-columns-in-the-ratio-test--killed) | Prefer sparse entering columns in the ratio test | Killed | Astra 6.3 worker thread (M28) |
| [LP-36](directions/lp-kernel.md#lp-36--skip-dual-recomputation-when-nothing-changed--killed) | Skip dual recomputation when nothing changed | Killed | Fable 5.2 (second wave) |
| [LP-37](directions/lp-kernel.md#lp-37--keep-the-factor-when-a-node-basis-is-recovered--killed) | Keep the factor when a node basis is recovered | Killed | Astra 6.3 worker thread (M11) |
| [LP-38](directions/lp-kernel.md#lp-38--start-the-sibling-node-from-the-outgoing-basis--killed) | Start the sibling node from the outgoing basis | Killed | Astra 6.3 worker thread (M27) |
| [LP-39](directions/lp-kernel.md#lp-39--reuse-the-lp-result-when-recursion-only-tightens-bounds--killed) | Reuse the LP result when recursion only tightens bounds | Killed | not recorded |
| [LP-40](directions/lp-kernel.md#lp-40--skip-node-lps-that-need-no-pivots--killed) | Skip node LPs that need no pivots | Killed | Opus 5.6 (oracle) |
| [LP-41](directions/lp-kernel.md#lp-41--map-a-refused-saved-basis-by-row-identity--killed) | Map a refused saved basis by row identity | Killed | Fable 5.2 (combinations and repairs oracle) |
| [LP-42](directions/lp-kernel.md#lp-42--drop-fixed-columns-from-pricing-with-two-path-neutral-companions--killed) | Drop fixed columns from pricing, with two path-neutral companions | Killed | Fable 5.2 (third wave) |
| [LP-43](directions/lp-kernel.md#lp-43--scan-columns-in-the-dual-proof--killed) | Scan columns in the dual proof | Killed | Opus 5.5 (LP relaxation worker) |
| [LP-44](directions/lp-kernel.md#lp-44--second-kkt-pass-visits-only-infeasible-variables--killed) | Second KKT pass visits only infeasible variables | Killed | Opus 5.5 (Track 4 worker) |
| [LP-45](directions/lp-kernel.md#lp-45--parallel-dual-simplex-panels-for-the-root-lp--killed) | Parallel dual simplex panels for the root LP | Killed | Astra 6.3 (big swings oracle) |
| [LP-46](directions/lp-kernel.md#lp-46--jump-an-lp-to-a-basis-seen-before-and-repair-it--killed) | Jump an LP to a basis seen before and repair it | Killed | Astra 6.3 (big novel MIP ideas) |
| [LP-47](directions/lp-kernel.md#lp-47--dense-lp-engine-for-models-with-few-rows--killed) | Dense LP engine for models with few rows | Killed | Fable 5.2 (literature gap pick 1) |
| [LP-48](directions/lp-kernel.md#lp-48--decompose-energy-root-lps-into-blocks-with-a-master--killed) | Decompose energy root LPs into blocks with a master | Killed | Astra 6.3 (oracle idea list) |
| [LP-49](directions/lp-kernel.md#lp-49--first-order-lp-methods-on-stuck-roots--killed) | First-order LP methods on stuck roots | Killed | the HiGHS Research Space |
| [LP-50](directions/lp-kernel.md#lp-50--ipx-instead-of-hipo-as-the-default-root-hand-off--killed) | IPX instead of HiPO as the default root hand-off | Killed | the P17 verdict suggested the probe; model not recorded |
| [LP-51](directions/lp-kernel.md#lp-51--pick-the-root-lp-solver-per-model--killed) | Pick the root LP solver per model | Killed | not recorded |
| [LP-52](directions/lp-kernel.md#lp-52--race-simplex-ipx-and-hipo-on-the-root-lp--killed) | Race simplex, IPX and HiPO on the root LP | Killed | Astra 6.3 for the HiPO race; proposer of P17 not recorded |
| [LP-53](directions/lp-kernel.md#lp-53--force-hipos-augmented-system-on-trex-roots--killed) | Force HiPO's augmented system on trex roots | Killed | Opus 5.5 (HiPO worker) |
| [LP-54](directions/lp-kernel.md#lp-54--stop-hipo-early-when-it-is-heading-for-ipx--killed) | Stop HiPO early when it is heading for IPX | Killed | Opus 5.5 (HiPO worker) |
| [LP-55](directions/lp-kernel.md#lp-55--shorten-the-roots-wait-on-the-analytic-centre--killed) | Shorten the root's wait on the analytic centre | Killed | the Profiler thread's P21 item; model not recorded |
| [LP-56](directions/lp-kernel.md#lp-56--hand-hipos-point-to-crossover-sooner--killed) | Hand HiPO's point to crossover sooner | Killed | Fable 5.2 (third wave) |
| [LP-57](directions/lp-kernel.md#lp-57--cache-the-symbolic-reach-in-ipx-crossover-solves--killed) | Cache the symbolic reach in IPX crossover solves | Killed | Astra 6.3 (four routes to 2x) |
| [LP-58](directions/lp-kernel.md#lp-58--safe-dual-bounds-when-an-lp-is-infeasible-after-unscaling--killed) | Safe dual bounds when an LP is infeasible after unscaling | Killed | Neon (gap hunt against COPT and Gurobi) |
| [LP-59](directions/lp-kernel.md#lp-59--cheap-random-estimate-of-fresh-steepest-edge-weights--killed) | Cheap random estimate of fresh steepest-edge weights | Killed | Fable 5.2 (tree and LP oracle) |
| [LP-60](directions/lp-kernel.md#lp-60--choose-steepest-edge-or-devex-per-model-for-node-lps--parked) | Choose steepest edge or Devex per model for node LPs | Parked | Fable 5.2 (tree and LP oracle) |
| [LP-61](directions/lp-kernel.md#lp-61--hyper-sparse-solves-for-the-basis-inverse-rows-that-cuts-use--killed) | Hyper-sparse solves for the basis-inverse rows that cuts use | Killed | Fable 5.2 (tree and LP oracle) |
| [LP-62](directions/lp-kernel.md#lp-62--hipo-stops-without-an-answer-on-a-five-column-lp--unexplored) | HiPO stops without an answer on a five-column LP | Unexplored | the Track 5 thread (Opus 5.6), from a gate failure |
| [LP-63](directions/lp-kernel.md#lp-63--refactorise-more-or-less-often--killed) | Refactorise more or less often | Killed | the LP kernel thread (Opus 5.6) |
| [LP-64](directions/lp-kernel.md#lp-64--a-dual-simplex-kernel-written-for-node-lps--active) | A dual simplex kernel written for node LPs | Active | Opus 5.6 (COPT-gap oracle) |
| [LP-65](directions/lp-kernel.md#lp-65--simplex-ends-unknown-when-cleaning-up-after-unscaling--landed) | Simplex ends Unknown when cleaning up after unscaling | Landed | Opus 5.6 (presolve correctness thread), from false "Infeasible" answers on generated MIPs |
| [LP-66](directions/lp-kernel.md#lp-66--refuse-an-lp-infeasibility-proof-that-data-errors-could-undo--landed) | Refuse an LP infeasibility proof that data errors could undo | Landed | the coordinator, from a wrong optimum on neos-3761878-oglio with a feasible start, traced by this thread |
| [LP-67](directions/lp-kernel.md#lp-67--keep-the-basis-when-hipo-stalls-next-to-an-optimum--landed) | Keep the basis when HiPO stalls next to an optimum | Landed | Opus 5.6 (HiPO thread) |
| [LP-68](directions/lp-kernel.md#lp-68--correct-hipos-directions-then-a-second-order-corrector--landed) | Correct HiPO's directions, then a second-order corrector | Landed | Opus 5.6 (HiPO thread) |
| [LP-69](directions/lp-kernel.md#lp-69--plain-triangular-solves-visit-only-pivots-with-work--landed) | Plain triangular solves visit only pivots with work | Landed | Opus 5.6 (root LP thread) |
| [LP-70](directions/lp-kernel.md#lp-70--triangular-crash-basis-for-the-cold-dual-simplex--killed) | Triangular crash basis for the cold dual simplex | Killed | Opus 5.6 (root LP thread) |
| [LP-71](directions/lp-kernel.md#lp-71--move-to-a-less-fractional-optimal-vertex-of-the-root-lp--killed) | Move to a less fractional optimal vertex of the root LP | Killed | Opus 5.6 (essay-leads worker), from popso's "flat root LPs", SCIP's solution polishing and cuOpt's `degenerate_pivots.cpp` |
| [LP-72](directions/lp-kernel.md#lp-72--skip-a-row-of-the-inverse-if-what-ruled-its-dual-out-last-time-still-does--killed) | Skip a row of the inverse if what ruled its dual out last time still does | Killed | Opus 5.6 (kernel thread, planning subagent) |
| [LP-73](directions/lp-kernel.md#lp-73--skip-zero-values-when-a-node-lps-point-is-checked-and-priced--killed) | Skip zero values when a node LP's point is checked and priced | Killed | Opus 5.6 (small-win batch), from a hunt through the code around the node LPs |
| [LP-74](directions/lp-kernel.md#lp-74--carry-the-work-around-a-nodes-lp-over-from-the-last-node--killed) | Carry the work around a node's LP over from the last node | Killed | the coordinator (Opus 5.6), after a profile of the wall outside the node LP by T-01a2a480-4221 |
| [LP-75](directions/lp-kernel.md#lp-75--take-the-error-of-a-product-from-a-fused-multiply-add--landed) | Take the error of a product from a fused multiply-add | Landed | Opus 5.6 (thread on the time outside the node LP), which wrote the change |
| [LP-77](directions/lp-kernel.md#lp-77--break-ties-of-the-ratio-test-by-the-length-of-the-column--killed) | Break ties of the ratio test by the length of the column | Killed | Opus 5.6 (structural LP-engine thread) |
| [LP-78](directions/lp-kernel.md#lp-78--keep-the-kernels-scales-weights-and-factor-when-cut-rows-come-and-go--killed) | Keep the kernel's scales, weights and factor when cut rows come and go | Killed | Opus 5.6 (structural LP-engine thread, Brief A) |
| [LP-79](directions/lp-kernel.md#lp-79--leave-far-slack-rows-asleep-in-a-node-lp--killed) | Leave far slack rows asleep in a node LP | Killed | Opus 5.6 (structural LP-engine thread) |
| [LP-80](directions/lp-kernel.md#lp-80--choose-the-leaving-row-of-a-node-lp-by-its-real-gain--killed) | Choose the leaving row of a node LP by its real gain | Killed | Opus 5.6 (structural LP-engine thread) |
| [LP-81](directions/lp-kernel.md#lp-81--several-pivots-of-a-node-lp-share-one-pass-through-the-factor--killed) | Several pivots of a node LP share one pass through the factor | Killed | Opus 5.6 (structural LP-engine thread), after the suboptimization of parallel dual simplex codes |
| [LP-82](directions/lp-kernel.md#lp-82--a-second-core-works-inside-every-node-lp--killed) | A second core works inside every node LP | Killed | Opus 5.6 (structural LP-engine thread) |
| [LP-83](directions/lp-kernel.md#lp-83--scale-each-row-over-the-columns-that-can-move--killed) | Scale each row over the columns that can move | Killed | Opus 5.6 (structural LP-engine thread) |
| [LP-84](directions/lp-kernel.md#lp-84--let-columns-that-cant-enter-a-node-lp-sleep--killed) | Let columns that can't enter a node LP sleep | Killed | Opus 5.6 (structural LP-engine thread) |
| [LP-85](directions/lp-kernel.md#lp-85--stop-a-node-lp-before-its-optimum-and-let-the-next-lp-go-on-from-there--killed) | Stop a node LP before its optimum and let the next LP go on from there | Killed | Opus 5.6 (structural LP-engine thread) |
| [LP-86](directions/lp-kernel.md#lp-86--store-the-matrix-of-a-node-lp-in-half-the-space--killed) | Store the matrix of a node LP in half the space | Killed | Opus 5.6 (structural LP-engine thread), for the Space's request of 2026-12-24 |
| [LP-87](directions/lp-kernel.md#lp-87--follow-the-steepest-edge-weights-with-random-projections--killed) | Follow the steepest-edge weights with random projections | Killed | Opus 5.6 (structural LP-engine thread) |
| [LP-88](directions/lp-kernel.md#lp-88--put-the-solvers-memory-in-2-mb-pages--killed) | Put the solver's memory in 2 MB pages | Killed | Opus 5.6 (structural LP-engine thread) |
| [LP-89](directions/lp-kernel.md#lp-89--give-up-a-tableau-row-of-the-degenerate-duals-before-it-is-formed--active) | Give up a tableau row of the degenerate duals before it is formed | Active | Opus 5.6 (structural LP-engine thread) |
| [LP-91](directions/lp-kernel.md#lp-91--let-hipo-go-on-while-short-steps-still-improve-its-best-iterate--parked) | Let HiPO go on while short steps still improve its best iterate | Parked | Opus 5.6 (HiPO thread), from LP-68's slow LP |
| [LP-92](directions/lp-kernel.md#lp-92--relax-dual-proofs-for-every-small-term-they-drop--landed) | Relax dual proofs for every small term they drop | Landed | Opus 5.6 (audit of the node LP kernel's hand-over), from the first false step of a wrong optimum |
| [LP-93](directions/lp-kernel.md#lp-93--give-a-refused-node-lp-a-second-try-inside-the-kernel--active) | Give a refused node LP a second try inside the kernel | Active | Opus 5.6 (next-wave node LP kernel thread), for the Space's request of 2026-12-24 |
| [LP-94](directions/lp-kernel.md#lp-94--compute-fresh-steepest-edge-weights-eight-rows-at-a-time--parked) | Compute fresh steepest-edge weights eight rows at a time | Parked | Opus 5.6 (node LP ceiling, for the coordinator) |
| [LP-95](directions/lp-kernel.md#lp-95--fewer-steps-in-the-loops-after-each-node-lp--parked) | Fewer steps in the loops after each node LP | Parked | Opus 5.6 (thread on ideas outside the node LP kernel) |
| [LP-96](directions/lp-kernel.md#lp-96--remove-unused-work-from-the-analytic-centre--killed) | Remove unused work from the analytic centre | Killed | the coordinator (Opus 5.6), after HEUR-62's profile |
| [LP-98](directions/lp-kernel.md#lp-98--fewer-instructions-for-the-node-lp-kernels-solves-with-its-factor-on-the-same-path--active) | Fewer instructions for the node LP kernel's solves with its factor, on the same path | Active | Opus 5.6 (thread on root LP, factor and simplex speed), after a profile of the kernel |
| [LP-99](directions/lp-kernel.md#lp-99--fewer-instructions-for-the-node-lp-kernels-update-after-a-pivot-on-the-same-path--active) | Fewer instructions for the node LP kernel's update after a pivot, on the same path | Active | Opus 5.6 (next-wave node LP kernel thread), after a profile of whole solves |
| [LP-102](directions/lp-kernel.md#lp-102--scan-64-variables-at-once-in-seven-passes-of-the-highs-simplex-on-the-same-path--parked) | Scan 64 variables at once in seven passes of the HiGHS simplex, on the same path | Parked | Opus 5.6 (symmetry thread, on the coordinator's speed task), after a profile of the 19 long files |
| [LP-103](directions/lp-kernel.md#lp-103--an-lp-or-a-node-of-the-tree-closes-only-on-what-row-multipliers-prove--active) | An LP or a node of the tree closes only on what row multipliers prove | Active | Opus 5.6 (Path A thread), after the coordinator ruled that a repair must remove its cause: 30 of 56 judged bounds were above the exact optimum in the control run of an earlier repair |
| [LP-104](directions/lp-kernel.md#lp-104--count-the-rounding-of-a-row-at-the-sizes-its-columns-can-have-then-settle-stuck-nodes-by-the-models-own-lp--parked) | Count the rounding of a row at the sizes its columns can have, then settle stuck nodes by the model's own LP | Parked | Opus 5.6 (Path A thread), from two lost answers that T-01a2a0a0-4b2d found on n47 and bisected to `1b5a49a88` |
| [LP-97](directions/lp-kernel.md#lp-97--lp-proofs-count-the-error-of-storing-an-integer--active) | LP proofs count the error of storing an integer | Active | Opus 5.6 (T-01a2a1cf-d1ba) |
| [LP-101](directions/lp-kernel.md#lp-101--fewer-steps-in-propagation-and-dual-proofs-for-the-same-results--killed) | Fewer steps in propagation and dual proofs for the same results | Killed | the coordinator (Opus 5.6), from a profile in which propagation, cliques and conflicts took 7.2 points on one thread; built by Opus 5.6 (T-01a2a1cf-d1ba) |
| [LP-100](directions/lp-kernel.md#lp-100--let-highss-own-proof-decide-where-only-the-kernels-bound-falls-short--active) | Let HiGHS's own proof decide where only the kernel's bound falls short | Active | Opus 5.6 (next-wave node LP kernel thread), from four generated models that needed over 40,000 nodes with the kernel and that the drawn-model thread (T-01a2a0a0) found |
| [LP-105](directions/lp-kernel.md#lp-105--the-node-lp-kernel-updates-four-positions-at-a-time-after-a-pivot-on-the-same-path--active) | The node LP kernel updates four positions at a time after a pivot, on the same path | Active | Opus 5.6 (thread on C++ performance), after a profile of n47 |
| [LP-106](directions/lp-kernel.md#lp-106--an-optimal-lp-misses-a-row-by-far-more-than-highs-reports--unexplored) | An "Optimal" LP misses a row by far more than HiGHS reports | Unexplored | Opus 5.6 (T-01a2a1b4), from the review of the rebased LP-65, on a question of the coordinator |
| [LP-107](directions/lp-kernel.md#lp-107--cheaper-ratio-tests-refactorisations-and-scaling-in-the-node-lp-kernel-on-the-same-path--active) | Cheaper ratio tests, refactorisations and scaling in the node LP kernel, on the same path | Active | Opus 5.6 (next-wave node LP kernel thread), after a profile of the kernel by source line |

## Cuts

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [CUT-01](directions/cuts.md#cut-01--root-cut-round-stopping-rule--killed) | Root cut-round stopping rule | Killed | Opus 5.6, from a lead in the N4 screen |
| [CUT-02](directions/cuts.md#cut-02--looser-root-parallelism-limit-maxpar-085--killed) | Looser root parallelism limit, maxpar 0.85 | Killed | Neon (gap hunt against commercial solvers) |
| [CUT-03](directions/cuts.md#cut-03--hybrid-root-cut-score--killed) | Hybrid root cut score | Killed | Neon (gap hunt against commercial solvers) |
| [CUT-04](directions/cuts.md#cut-04--age-lp-cuts-by-how-much-they-bloat-the-lp--killed) | Age LP cuts by how much they bloat the LP | Killed | Neon (gap hunt against commercial solvers) |
| [CUT-05](directions/cuts.md#cut-05--gated-fixed-charge-network-cuts--landed) | Gated fixed-charge network cuts | Landed | Fable 5.2 (literature pick 1) |
| [CUT-06](directions/cuts.md#cut-06--tableau-node-budget-for-cut-aggregation--parked) | Tableau node budget for cut aggregation | Parked | Opus 5.5 (Track C) |
| [CUT-07](directions/cuts.md#cut-07--node-separation-on-or-off-from-paired-shadow-subtrees--killed) | Node separation on or off, from paired shadow subtrees | Killed | Fable 5.2 (combinations and repairs oracle) |
| [CUT-08](directions/cuts.md#cut-08--price-of-node-cuts-as-a-share-of-tree-cpu--parked) | Price of node cuts as a share of tree CPU | Parked | not recorded |
| [CUT-09](directions/cuts.md#cut-09--path-separator-off-at-nodes--killed) | Path separator off at nodes | Killed | Opus 5.5 (Track 3 worker) |
| [CUT-10](directions/cuts.md#cut-10--skip-mod-k-cuts-at-nodes--landed) | Skip mod-k cuts at nodes | Landed | Opus 5.5 (Track 3 worker) |
| [CUT-11](directions/cuts.md#cut-11--small-wins-cut-items--landed) | Small wins, cut items | Landed | Opus 5.5 (Cut kernels worker) |
| [CUT-12](directions/cuts.md#cut-12--sync-cuts-that-have-already-left-a-workers-lp--killed) | Sync cuts that have already left a worker's LP | Killed | Fable 5.2 (tree gap hunt) |
| [CUT-13](directions/cuts.md#cut-13--age-the-cut-pool-once-per-separation-round--killed) | Age the cut pool once per separation round | Killed | Fable 5.2 (tree gap hunt) |
| [CUT-14](directions/cuts.md#cut-14--switch-node-separation-off-per-model-from-an-online-signal--killed) | Switch node separation off per model from an online signal | Killed | Opus 5.5 (Track 3 worker) |
| [CUT-15](directions/cuts.md#cut-15--pooled-rule-that-switches-tableau-cuts-off-at-nodes--killed) | Pooled rule that switches tableau cuts off at nodes | Killed | Opus 5.5 (Track 3 worker) |
| [CUT-16](directions/cuts.md#cut-16--incremental-path-separation--killed) | Incremental path separation | Killed | Fable 5.2 (literature oracle, pick 3) |
| [CUT-17](directions/cuts.md#cut-17--local-cuts-from-node-bounds-and-disjunctive-cuts--killed) | Local cuts from node bounds, and disjunctive cuts | Killed | not recorded; Astra 6.3 proposed the earlier subtree form, M20 |
| [CUT-18](directions/cuts.md#cut-18--rank-1-cuts-from-several-bases--killed) | Rank-1 cuts from several bases | Killed | Fable 5.2 (literature oracle) |
| [CUT-19](directions/cuts.md#cut-19--multi-row-path-aggregation-as-in-scip--killed) | Multi-row path aggregation as in SCIP | Killed | not recorded |
| [CUT-20](directions/cuts.md#cut-20--single-row-cmir-cuts-by-scips-rule--killed) | Single-row cMIR cuts by SCIP's rule | Killed | not recorded (roadmap track 4) |
| [CUT-21](directions/cuts.md#cut-21--scip-cut-class-attribution--killed) | SCIP cut-class attribution | Killed | not recorded |
| [CUT-22](directions/cuts.md#cut-22--faster-separation-kernels-and-transform-bound-cache--killed) | Faster separation kernels and transform bound cache | Killed | not recorded |
| [CUT-23](directions/cuts.md#cut-23--store-pool-cuts-as-records--killed) | Store pool cuts as records | Killed | Opus 5.5 (Cut kernels worker) |
| [CUT-24](directions/cuts.md#cut-24--cut-pool-score-parallelism-03-and-pool-age--killed) | Cut pool score, parallelism 0.3 and pool age | Killed | Opus 5.5 (Tuning worker) |
| [CUT-25](directions/cuts.md#cut-25--leave-idle-cut-rows-out-of-node-lps--killed) | Leave idle cut rows out of node LPs | Killed | Fable 5.2 (combinations and repairs oracle) |
| [CUT-26](directions/cuts.md#cut-26--lazy-precedence-rows--killed) | Lazy precedence rows | Killed | Fable 5.2 (combinations and repairs oracle) |
| [CUT-27](directions/cuts.md#cut-27--rens-and-rins-copies-age-out-cuts-they-never-pinned--killed) | RENS and RINS copies age out cuts they never pinned | Killed | Track 1 worker, from reading the code (model not recorded) |
| [CUT-28](directions/cuts.md#cut-28--four-anchor-rlt-cuts-at-the-root--killed) | Four-anchor RLT cuts at the root | Killed | Astra 6.3 (big swings oracle) |
| [CUT-29](directions/cuts.md#cut-29--return-stranded-cuts-to-the-workers-own-pool--killed) | Return stranded cuts to the worker's own pool | Killed | Fable 5.2 (tree and 8-thread gap hunt) |
| [CUT-30](directions/cuts.md#cut-30--keep-the-tighter-of-two-duplicate-pool-cuts--killed) | Keep the tighter of two duplicate pool cuts | Killed | Neon |
| [CUT-31](directions/cuts.md#cut-31--stall-detector--fix-on-its-own--killed) | Stall detector `+=` fix on its own | Killed | Neon (part of brief N1) |
| [CUT-32](directions/cuts.md#cut-32--n4-separator-repairs-gmi-strong-cg-flow-cover-mod-k-cover-order--killed) | N4 separator repairs: GMI, Strong-CG, flow cover, mod-k, cover order | Killed | Neon |
| [CUT-33](directions/cuts.md#cut-33--swap-cuts-within-a-root-batch--killed) | Swap cuts within a root batch | Killed | Astra 6.3 (performance oracle) |
| [CUT-34](directions/cuts.md#cut-34--reuse-shared-row-prefixes-in-the-mod-k-separator--killed) | Reuse shared row prefixes in the mod-k separator | Killed | Opus 5.5 (experiment backlog) |
| [CUT-35](directions/cuts.md#cut-35--cut-rounds-inside-a-plunge--killed) | Cut rounds inside a plunge | Killed | Opus 5.6 (tree-size oracle) |
| [CUT-36](directions/cuts.md#cut-36--faster-path-separator-with-the-same-cuts--killed) | Faster path separator with the same cuts | Killed | Opus 5.6 (coordinator), from the cost measured for CUT-09 |
| [CUT-37](directions/cuts.md#cut-37--triangle-cuts-for-linearised-products-of-binaries--parked) | Triangle cuts for linearised products of binaries | Parked | Fable 5.2 (tree-size oracle) |
| [CUT-38](directions/cuts.md#cut-38--a-second-family-of-network-cuts--killed) | A second family of network cuts | Killed | Fable 5.2 (tree-size oracle) |
| [CUT-39](directions/cuts.md#cut-39--single-machine-cuts-with-nested-release-dates--killed) | Single-machine cuts with nested release dates | Killed | Opus 5.6 (tree-size oracle) |
| [CUT-40](directions/cuts.md#cut-40--zero-half-cuts-that-pay-for-slack-behind-a-root-gate--killed) | Zero-half cuts that pay for slack, behind a root gate | Killed | Fable 5.2 and Opus 5.6 (tree-size oracles) |
| [CUT-41](directions/cuts.md#cut-41--path-separator-through-integer-columns-of-periodic-rows--parked) | Path separator through integer columns of periodic rows | Parked | Opus 5.6 (toy gap study) |
| [CUT-42](directions/cuts.md#cut-42--keep-combining-rows-through-implied-integers--killed) | Keep combining rows through implied integers | Killed | Opus 5.6 (scan for CUT-41) |
| [CUT-43](directions/cuts.md#cut-43--star-cuts-over-rows-that-share-their-other-part--killed) | Star cuts over rows that share their other part | Killed | Opus 5.6 (structure census), after Atamtürk, Nemhauser and Savelsbergh 2000 and Günlük and Pochet 2001 |
| [CUT-44](directions/cuts.md#cut-44--cut-sets-on-shared-capacity-in-multi-commodity-networks--parked) | Cut-sets on shared capacity in multi-commodity networks | Parked | Opus 5.6 (census, MEAS-13) |
| [CUT-45](directions/cuts.md#cut-45--keep-integral-cuts-on-columns-without-a-bound--landed) | Keep integral cuts on columns without a bound | Landed | Opus 5.6 (trace of the stall on `1869ace2`) |
| [CUT-48](directions/cuts.md#cut-48--implied-bounds-summed-over-a-clique--killed) | Implied bounds summed over a clique | Killed | Opus 5.6 (separator audit) |
| [CUT-49](directions/cuts.md#cut-49--rounding-with-cliques-in-place-of-single-bounds--parked) | Rounding with cliques in place of single bounds | Parked | Opus 5.6 (separator audit) |
| [CUT-50](directions/cuts.md#cut-50--lift-cuts-with-the-clique-table--killed) | Lift cuts with the clique table | Killed | Opus 5.6 (separator audit) |
| [CUT-51](directions/cuts.md#cut-51--relax-a-cut-for-the-tiny-coefficients-that-are-dropped--landed) | Relax a cut for the tiny coefficients that are dropped | Landed | Opus 5.6 (the stack thread), from a wrong optimum that `edge` found on the frozen stack `d2e00b7b6` |
| [CUT-52](directions/cuts.md#cut-52--second-pass-for-gomory-rows-that-every-filter-rejects--killed) | Second pass for Gomory rows that every filter rejects | Killed | Opus 5.6 (root tuning), from a SCIP 10.1.0 root-bound census (reopens CUT-21, then CUT-32) |
| [CUT-53](directions/cuts.md#cut-53--cuts-from-rows-with-a-free-integer-column--parked) | Cuts from rows with a free integer column | Parked | Opus 5.6 (root tuning), tracing why neos-3594536-henty gets no cuts |
| [CUT-54](directions/cuts.md#cut-54--round-both-values-of-the-variable-bound-of-an-integer-column--landed) | Round both values of the variable bound of an integer column | Landed | the coordinator, from a reading of `strengthenVarBound`; repaired by this thread (Opus 5.6) |
| [CUT-55](directions/cuts.md#cut-55--read-the-bounds-of-integral-columns-after-the-clean-up-that-tightens-them--landed) | Read the bounds of integral columns after the clean-up that tightens them | Landed | upstream's fix; found missing in the fork by T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46 (#3985) |
| [CUT-56](directions/cuts.md#cut-56--stop-cut-rounds-at-a-node-that-gain-little--killed) | Stop cut rounds at a node that gain little | Killed | Opus 5.6 (small-win batch), from the options of TREE-12 |
| [CUT-57](directions/cuts.md#cut-57--place-the-cut-rounds-at-nodes-by-the-work-expected-below-them--killed) | Place the cut rounds at nodes by the work expected below them | Killed | Opus 5.6 (node selection thread) |
| [CUT-58](directions/cuts.md#cut-58--stop-cutting-at-nodes-once-ten-nodes-cut-rounds-didnt-move-the-bound--killed) | Stop cutting at nodes once ten nodes' cut rounds didn't move the bound | Killed | Opus 5.6 (node selection thread) |
| [CUT-59](directions/cuts.md#cut-59--cut-from-the-objective-with-the-cutoff-as-its-right-side--unexplored) | Cut from the objective with the cutoff as its right side | Unexplored | Opus 5.6 (SCIP comparison), from SCIP's `sepa_aggregation.c` |
| [CUT-60](directions/cuts.md#cut-60--choice-rows-times-a-state-for-linearised-products--parked) | Choice rows times a state, for linearised products | Parked | Opus 5.6 (dual-bound thread) |
| [CUT-61](directions/cuts.md#cut-61--rows-for-one-optimal-solution-on-fixed-charge-networks--parked) | Rows for one optimal solution on fixed-charge networks | Parked | Opus 5.6 (dual-bound thread) |
| [CUT-62](directions/cuts.md#cut-62--one-row-a-block-from-the-dantzig-wolfe-bound-for-identical-blocks--parked) | One row a block from the Dantzig-Wolfe bound, for identical blocks | Parked | Opus 5.6 (dual-bound thread). The idea is known: Chen, Günlük and Lodi (Operations Research 73(2), 2025) prove that one row a block brings the Dantzig-Wolfe bound back into the LP, Bergner et al. (Mathematical Programming 149, 2015) reformulate general models automatically, and GCG does the whole reformulation as a solver on top of SCIP. HiGHS has none of it. |
| [CUT-63](directions/cuts.md#cut-63--one-row-a-block-from-the-dantzig-wolfe-bound-for-blocks-of-any-kind--parked) | One row a block from the Dantzig-Wolfe bound, for blocks of any kind | Parked | Opus 5.6 (dual-bound thread). A known idea, with the literature of CUT-62. |
| [CUT-64](directions/cuts.md#cut-64--order-a-pools-propagated-cuts-by-birth-instead-of-age--killed) | Order a pool's propagated cuts by birth instead of age | Killed | Opus 5.6 (small-win batch), from a hunt through the cut pool |
| [CUT-65](directions/cuts.md#cut-65--skip-rows-of-the-path-separator-that-no-cut-can-come-from--landed) | Skip rows of the path separator that no cut can come from | Landed | Opus 5.6 (thread on the time outside the node LP), from the "Reopen if" of CUT-36 |
| [CUT-66](directions/cuts.md#cut-66--the-best-cuts-from-splits-on-one-binary-given-for-free-at-the-root--killed) | The best cuts from splits on one binary, given for free at the root | Killed | Opus 5.6 (dual-side root-gap thread) |
| [CUT-67](directions/cuts.md#cut-67--take-the-hash-of-a-coefficient-from-its-bits--landed) | Take the hash of a coefficient from its bits | Landed | Opus 5.6 (thread on the time outside the node LP), which wrote the change |
| [CUT-69](directions/cuts.md#cut-69--stop-the-root-cut-loop-earlier--active) | Stop the root cut loop earlier | Active | Opus 5.6 (root-to-proof thread) |
| [CUT-68](directions/cuts.md#cut-68--no-new-cut-rounds-at-a-node-that-a-rounds-end-cut-out-of-its-plunge--killed) | No new cut rounds at a node that a round's end cut out of its plunge | Killed | Opus 5.6 (8-thread coordinator thread), for the Space's request of 2026-12-24 |
| [CUT-70](directions/cuts.md#cut-70--substitute-a-variable-bound-whose-controlling-column-is-a-general-integer--killed) | Substitute a variable bound whose controlling column is a general integer | Killed | Opus 5.6 (thread on multi-column splits), from a reading of the separators |
| [CUT-71](directions/cuts.md#cut-71--bounds-from-overlapping-clusters-of-rows-solved-as-small-mips--parked) | Bounds from overlapping clusters of rows, solved as small MIPs | Parked | Opus 5.6 (hard-model thread) |
| [CUT-72](directions/cuts.md#cut-72--the-dantzig-wolfe-bound-beside-the-tree-proven-before-it-ends-a-solve--killed) | The Dantzig-Wolfe bound beside the tree, proven before it ends a solve | Killed | Opus 5.6 (hard-model thread), from CUT-62 and CUT-63 |
| [CUT-73](directions/cuts.md#cut-73--rows-for-chains-of-ordered-times-optional-boxes-and-shared-arcs--parked) | Rows for chains of ordered times, optional boxes and shared arcs | Parked | Opus 5.6 (hard-model thread), tested by a subagent of the thread |
| [CUT-74](directions/cuts.md#cut-74--cuts-from-the-leaves-of-a-partial-tree-then-a-new-tree--killed) | Cuts from the leaves of a partial tree, then a new tree | Killed | Opus 5.6 (hard-model thread), tested by a subagent of the thread |
| [CUT-75](directions/cuts.md#cut-75--rounding-residue-that-rejects-gomory-rows--killed) | Rounding residue that rejects Gomory rows | Killed | Opus 5.6 (hard-model thread), tested by a subagent of the thread |
| [CUT-76](directions/cuts.md#cut-76--cheaper-rows-for-the-path-separator-same-path--landed) | Cheaper rows for the path separator, same path | Landed | Opus 5.6 (thread on ideas outside the node LP kernel), from a profile of the 19 long files |
| [CUT-77](directions/cuts.md#cut-77--screen-a-base-row-and-its-negation-in-one-pass--killed) | Screen a base row and its negation in one pass | Killed | Opus 5.6 (thread on ideas outside the node LP kernel), which wrote it |
| [CUT-78](directions/cuts.md#cut-78--give-up-a-scale-of-the-cmir-search-once-it-cant-beat-the-best-one--killed) | Give up a scale of the cMIR search once it can't beat the best one | Killed | Opus 5.6 (thread on ideas outside the node LP kernel), which wrote it |
| [CUT-79](directions/cuts.md#cut-79--subtour-rows-over-sets-of-places-from-order-times-with-big-m--active) | Subtour rows over sets of places, from order times with big-M | Active | Opus 5.6 (hard-model thread), from kind 1 of CUT-73 |

## Presolve

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [PRE-01](directions/presolve.md#pre-01--skip-rescaling-a-row-that-rounding-leaves-unchanged--parked) | Skip rescaling a row that rounding leaves unchanged | Parked | Opus 5.5 (Presolve worker) |
| [PRE-02](directions/presolve.md#pre-02--work-budget-for-probing-in-presolve--parked) | Work budget for probing in presolve | Parked | Opus 5.5 (Presolve worker) |
| [PRE-03](directions/presolve.md#pre-03--lattice-reformulation-for-small-general-integer-models--parked) | Lattice reformulation for small general-integer models | Parked | Fable 5.2 (literature pick 4) |
| [PRE-04](directions/presolve.md#pre-04--check-the-time-limit-inside-clique-merging--parked) | Check the time limit inside clique merging | Parked | not recorded |
| [PRE-05](directions/presolve.md#pre-05--first-write-undo-log-for-probing-row-activities--parked) | First-write undo log for probing row activities | Parked | a profile-backed list, "Four routes to 2×" (model not recorded) |
| [PRE-06](directions/presolve.md#pre-06--row-scaling-for-the-dependent-equation-check--parked) | Row scaling for the dependent-equation check | Parked | a profile-backed list, "Four routes to 2×" (model not recorded) |
| [PRE-07](directions/presolve.md#pre-07--rebuild-the-clique-table-in-bulk--parked) | Rebuild the clique table in bulk | Parked | Opus 5.5 (Presolve worker) |
| [PRE-08](directions/presolve.md#pre-08--do-not-rescan-unchanged-singleton-columns--parked) | Do not rescan unchanged singleton columns | Parked | not recorded (transition-zero list) |
| [PRE-09](directions/presolve.md#pre-09--faster-clique-merging-and-subsumption--landed) | Faster clique merging and subsumption | Landed | Opus 5.5 (Presolve worker) |
| [PRE-10](directions/presolve.md#pre-10--small-wins-presolve-and-propagation-items--landed) | Small wins, presolve and propagation items | Landed | Opus 5.5 (Presolve and Propagation workers) |
| [PRE-11](directions/presolve.md#pre-11--mip-correctness-fixes--landed) | MIP correctness fixes | Landed | the harness found each wrong answer; Opus 5.5 fixed the two landed ones |
| [PRE-12](directions/presolve.md#pre-12--cheaper-clique-lookup--killed) | Cheaper clique lookup | Killed | not recorded |
| [PRE-13](directions/presolve.md#pre-13--presize-the-edge-table-in-the-clique-rebuild--killed) | Presize the edge table in the clique rebuild | Killed | Opus 5.5 (Presolve worker) |
| [PRE-14](directions/presolve.md#pre-14--keep-row-origins-through-clique-merging--killed) | Keep row origins through clique merging | Killed | Opus 5.5 (Presolve worker) |
| [PRE-15](directions/presolve.md#pre-15--faster-member-loop-in-clique-merging--killed) | Faster member loop in clique merging | Killed | Opus 5.5 (Presolve worker) |
| [PRE-16](directions/presolve.md#pre-16--stop-probing-by-its-yield--killed) | Stop probing by its yield | Killed | Fable 5.2 (roadmap oracle) |
| [PRE-17](directions/presolve.md#pre-17--presolve-again-at-subtree-entry--killed) | Presolve again at subtree entry | Killed | not recorded |
| [PRE-18](directions/presolve.md#pre-18--two-row-bound-strengthening-in-presolve--killed) | Two-row bound strengthening in presolve | Killed | not recorded |
| [PRE-19](directions/presolve.md#pre-19--copy-scips-presolve--killed) | Copy SCIP's presolve | Killed | not recorded |
| [PRE-20](directions/presolve.md#pre-20--split-the-model-into-connected-components--parked) | Split the model into connected components | Parked | Neon |
| [PRE-21](directions/presolve.md#pre-21--clique-aware-row-activities--killed) | Clique-aware row activities | Killed | Neon |
| [PRE-22](directions/presolve.md#pre-22--implied-integrality-from-network-structure--killed) | Implied integrality from network structure | Killed | Opus 5.6 (speedup oracle) |
| [PRE-23](directions/presolve.md#pre-23--pass-local-continuous-fixings-to-the-node-lp--killed) | Pass local continuous fixings to the node LP | Killed | Astra 6.3 (performance oracle) |
| [PRE-24](directions/presolve.md#pre-24--skip-blocks-of-row-entries-in-propagation--killed) | Skip blocks of row entries in propagation | Killed | Astra 6.3 (performance oracle) |
| [PRE-25](directions/presolve.md#pre-25--tighten-continuous-and-general-integer-bounds-with-lps-obbt--killed) | Tighten continuous and general-integer bounds with LPs (OBBT) | Killed | Fable 5.2 (tree and LP oracle) |
| [PRE-26](directions/presolve.md#pre-26--telescoped-knapsack-rows-for-cumulative-formulations--killed) | Telescoped knapsack rows for cumulative formulations | Killed | Fable 5.2 (tree-size oracle) |
| [PRE-27](directions/presolve.md#pre-27--tighten-variable-upper-bound-coefficients-with-the-lp--killed) | Tighten variable upper bound coefficients with the LP | Killed | Fable 5.2 (tree-size oracle) |
| [PRE-28](directions/presolve.md#pre-28--lifting-for-probing--killed) | Lifting for probing | Killed | Fable 5.2 (tree-size oracle) |
| [PRE-29](directions/presolve.md#pre-29--raise-knapsack-weights-to-what-the-capacity-can-really-use--parked) | Raise knapsack weights to what the capacity can really use | Parked | Opus 5.6 (toy gap study) |
| [PRE-30](directions/presolve.md#pre-30--one-work-budget-for-probing-that-grows-with-what-it-finds--killed) | One work budget for probing that grows with what it finds | Killed | Opus 5.6 (presolve thread) |
| [PRE-31](directions/presolve.md#pre-31--factor-repeated-row-parts-through-a-new-column--parked) | Factor repeated row parts through a new column | Parked | Opus 5.6 (presolve thread) |
| [PRE-32](directions/presolve.md#pre-32--replace-x-by-y-when-y--1-makes-the-only-blocking-row-redundant--active) | Replace x by y when y = 1 makes the only blocking row redundant | Active | Opus 5.6 (essay-leads worker), from popso v0.7.0 |
| [PRE-33](directions/presolve.md#pre-33--upstreams-knapsack-presolve--parked) | Upstream's knapsack presolve | Parked | Mark Turner (HiGHS #3807) and Franz Wesselmann (#3984), both merged upstream after 1.16.1; the coordinator (Opus 5.6) asked for the count |
| [PRE-35](directions/presolve.md#pre-35--merge-interchangeable-columns-at-the-end-of-presolve--landed) | Merge interchangeable columns at the end of presolve | Landed | Opus 5.6 (catalog synthesis), from Van der Hulst's reduction by colour refinement (paper) |
| [PRE-36](directions/presolve.md#pre-36--keep-the-larger-of-two-parallel-rows--parked) | Keep the larger of two parallel rows | Parked | Opus 5.6 (small-value and solve-error thread), from the trace of f2002042739 |
| [PRE-37](directions/presolve.md#pre-37--several-units-of-one-integer-column-against-one-unit-of-another--killed) | Several units of one integer column against one unit of another | Killed | Opus 5.6 (SCIP comparison), from Fischetti and Salvagnin 2008 (paper) |
| [PRE-38](directions/presolve.md#pre-38--enumerate-knapsack-solutions-once-in-a-presolve-not-after-every-small-reduction--parked) | Enumerate knapsack solutions once in a presolve, not after every small reduction | Parked | Opus 5.6 (catalog synthesis) |
| [PRE-39](directions/presolve.md#pre-39--a-horizon-and-integer-times-for-scheduling-models--parked) | A horizon and integer times for scheduling models | Parked | Opus 5.6 (dual-bound thread) |
| [PRE-40](directions/presolve.md#pre-40--upper-bounds-of-flows-from-the-absence-of-cycles--killed) | Upper bounds of flows from the absence of cycles | Killed | Opus 5.6 (dual-bound thread) |
| [PRE-41](directions/presolve.md#pre-41--pass-over-the-row-entries-that-fit-in-their-row--landed) | Pass over the row entries that fit in their row | Landed | Opus 5.6 (catalog synthesis) |
| [PRE-42](directions/presolve.md#pre-42--probe-both-sides-of-every-integer-column-with-an-lp-at-the-root--parked) | Probe both sides of every integer column with an LP at the root | Parked | Opus 5.6 (root-to-proof thread) |
| [PRE-43](directions/presolve.md#pre-43--read-less-for-each-row-of-a-changed-bound--landed) | Read less for each row of a changed bound | Landed | Opus 5.6 (thread on the time outside the node LP), from its profile of propagation |
| [PRE-44](directions/presolve.md#pre-44--keep-a-literals-clique-neighbours-between-queries--parked) | Keep a literal's clique neighbours between queries | Parked | Opus 5.6 (thread on the time outside the node LP), from its profile of clique merging |
| [PRE-45](directions/presolve.md#pre-45--clique-merging-forks-and-joins-all-threads-for-every-few-candidates--landed) | Clique merging forks and joins all threads for every few candidates | Landed | Opus 5.6 (8-thread coordinator thread), an observation from the count of PAR-75; Opus 5.6 (presolve thread) found the repair |
| [PRE-46](directions/presolve.md#pre-46--probe-a-few-nonbasic-columns-with-lps-at-tree-nodes-picked-by-reduced-cost--killed) | Probe a few nonbasic columns with LPs at tree nodes, picked by reduced cost | Killed | the coordinator (Opus 5.6) asked for a few probes a node picked by one signal; Opus 5.6 (thread on multi-column splits) chose the signal |
| [PRE-47](directions/presolve.md#pre-47--independent-parts-below-the-root-counted-with-scips-components-handler--killed) | Independent parts below the root, counted with SCIP's components handler | Killed | Fable 5.2 (5x gap thread), for the Space's request of 2026-12-24 |
| [PRE-48](directions/presolve.md#pre-48--row-propagation-in-presolve-that-uses-what-a-binary-implies-for-the-other-columns--parked) | Row propagation in presolve that uses what a binary implies for the other columns | Parked | Opus 5.6 (thread on ideas outside the node LP kernel), for the Space's request of 2026-12-24 |
| [PRE-49](directions/presolve.md#pre-49--clique-probing-set-each-member-of-a-clique-to-1-in-turn-and-keep-what-all-cases-imply--killed) | Clique probing: set each member of a clique to 1 in turn and keep what all cases imply | Killed | Opus 5.6 (thread on ideas outside the node LP kernel), for the Space's request of 2026-12-24 |
| [PRE-50](directions/presolve.md#pre-50--presolve-in-double-double-arithmetic--unexplored) | Presolve in double-double arithmetic | Unexplored | Opus 5.6 (thread on simplex outside the node LP kernel), from the audit of the repair set of 2026-12-25 |
| [PRE-51](directions/presolve.md#pre-51--fix-columns-by-the-reduced-costs-of-several-dual-solutions--killed) | Fix columns by the reduced costs of several dual solutions | Killed | Opus 5.6 (hard-model thread), tested by a subagent of the thread |
| [PRE-52](directions/presolve.md#pre-52--tighten-big-m-rows-by-lps-over-the-whole-model-with-the-cutoff--killed) | Tighten big-M rows by LPs over the whole model with the cutoff | Killed | Opus 5.6 (hard-model thread), tested by a subagent of the thread |
| [PRE-53](directions/presolve.md#pre-53--clique-merging-keep-the-record-of-absent-subsets-for-every-clique--parked) | Clique merging: keep the record of absent subsets for every clique | Parked | Opus 5.6 (thread on C++ performance) |
| [PRE-54](directions/presolve.md#pre-54--five-speedups-of-propagation-the-cut-pool-and-cliques-on-the-same-path--landed) | Five speedups of propagation, the cut pool and cliques on the same path | Landed | Opus 5.6 (thread on C++ performance), from profiles of 23 long development files |
| [PRE-55](directions/presolve.md#pre-55--presolve-and-the-symmetry-check-stop-at-the-time-limit--landed) | Presolve and the symmetry check stop at the time limit | Landed | the coordinator (Opus 5.6), after neos-4535459-waipa ran past its limit; built by Opus 5.6 (adaptive-search thread) |
| [PRE-56](directions/presolve.md#pre-56--undo-a-large-probe-by-copying-the-row-activities-back--active) | Undo a large probe by copying the row activities back | Active | Opus 5.6 (search control thread), from a profile of presolve on the long files that the coordinator asked for |
| [PRE-57](directions/presolve.md#pre-57--bounds-from-rows-give-a-continuous-column-the-rows-rounding-error--active) | Bounds from rows: give a continuous column the row's rounding error | Active | Opus 5.6 (T-01a2a1cf-d1ba), as the repair of false "Infeasible" answers |
| [PRE-58](directions/presolve.md#pre-58--carry-the-rounding-of-each-row-side-through-presolve--unexplored) | Carry the rounding of each row side through presolve | Unexplored | Opus 5.6 (oracle thread), from a wrong answer among the generated models of LP-64 |
| [PRE-59](directions/presolve.md#pre-59--give-implied-bounds-the-rounding-error-of-their-row-only-where-a-side-was-rounded--active) | Give implied bounds the rounding error of their row, only where a side was rounded | Active | Opus 5.6 (thread on simplex outside the node LP kernel), as the repair of three wrong answers |

## Conflict analysis

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [CON-01](directions/conflict-analysis.md#con-01--sync-the-conflict-weight-between-workers-at-8-threads--landed) | Sync the conflict weight between workers at 8 threads | Landed | Neon (algorithm briefs) |
| [CON-02](directions/conflict-analysis.md#con-02--cheap-recursive-minimization-of-learned-clauses--parked) | Cheap recursive minimization of learned clauses | Parked | Neon (gap hunt against COPT and Gurobi) |
| [CON-03](directions/conflict-analysis.md#con-03--size-the-conflict-pool-by-the-model--killed) | Size the conflict pool by the model | Killed | Neon (gap hunt against COPT and Gurobi) |
| [CON-04](directions/conflict-analysis.md#con-04--apply-the-workers-buffered-conflict-age-resets--landed) | Apply the workers' buffered conflict age resets | Landed | Opus 5.5 (conflict pool worker) as C1; Fable 5.2 proposed it again as T1 |
| [CON-05](directions/conflict-analysis.md#con-05--conflict-rows-with-general-integers--parked) | Conflict rows with general integers | Parked | Opus 5.5 (conflict pool worker) |
| [CON-06](directions/conflict-analysis.md#con-06--stop-aging-the-global-conflict-pool-more-than-once-per-sync--parked) | Stop aging the global conflict pool more than once per sync | Parked | Neon (algorithm briefs) |
| [CON-07](directions/conflict-analysis.md#con-07--pseudo-boolean-conflict-worker-for-binary-models--parked) | Pseudo-Boolean conflict worker for binary models | Parked | Fable 5.2 (literature pick 9) |
| [CON-08](directions/conflict-analysis.md#con-08--skip-buffered-reset-flags-when-the-pool-was-not-locked--landed) | Skip buffered-reset flags when the pool was not locked | Landed | Opus 5.5 (conflict pool worker) |
| [CON-09](directions/conflict-analysis.md#con-09--conflict-watches-in-per-column-arrays-with-prefetch--landed) | Conflict watches in per-column arrays, with prefetch | Landed | Opus 5.5 (propagation and conflicts climb) |
| [CON-10](directions/conflict-analysis.md#con-10--find-the-first-two-inactive-conflict-literals-in-order--landed) | Find the first two inactive conflict literals in order | Landed | Astra 6.3 (conflict propagation scans climb) |
| [CON-11](directions/conflict-analysis.md#con-11--smaller-conflict-pool-soft-limit-2500--killed) | Smaller conflict pool, soft limit 2500 | Killed | Opus 5.5 (conflict pool worker) |
| [CON-12](directions/conflict-analysis.md#con-12--sync-only-conflicts-that-fired-in-their-worker--killed) | Sync only conflicts that fired in their worker | Killed | Opus 5.5 (conflict pool worker) |
| [CON-13](directions/conflict-analysis.md#con-13--compact-conflict-watch-lists-sooner--killed) | Compact conflict watch lists sooner | Killed | Opus 5.5 (propagation worker) |
| [CON-14](directions/conflict-analysis.md#con-14--stop-worker-global-domains-watching-the-global-conflict-pool--killed) | Stop worker global domains watching the global conflict pool | Killed | Opus 5.5 (propagation worker) |
| [CON-15](directions/conflict-analysis.md#con-15--drop-conflict-watches-that-never-fire-locally--killed) | Drop conflict watches that never fire locally | Killed | Opus 5.5 (propagation worker) |
| [CON-16](directions/conflict-analysis.md#con-16--cut-based-conflict-resolution-through-a-model-row--killed) | Cut-based conflict resolution through a model row | Killed | Astra 6.3 (gap list 8) |
| [CON-17](directions/conflict-analysis.md#con-17--selective-rapid-learning--killed) | Selective rapid learning | Killed | Astra 6.3 (gap list 2) |
| [CON-18](directions/conflict-analysis.md#con-18--rescue-conflict-analyses-aborted-by-infinite-global-bounds--killed) | Rescue conflict analyses aborted by infinite global bounds | Killed | Neon (gap hunt against COPT and Gurobi) |
| [CON-19](directions/conflict-analysis.md#con-19--keep-expired-conflicts-for-later-reuse--killed) | Keep expired conflicts for later reuse | Killed | not recorded; it ran in an Astra 6.3 thread |
| [CON-20](directions/conflict-analysis.md#con-20--faster-allocation-of-conflicts-in-the-pool--killed) | Faster allocation of conflicts in the pool | Killed | not recorded |
| [CON-21](directions/conflict-analysis.md#con-21--separate-learned-conflicts-as-lp-cuts--killed) | Separate learned conflicts as LP cuts | Killed | Opus 5.6 (conflict, propagation and clique audit) |
| [CON-22](directions/conflict-analysis.md#con-22--keep-the-dual-proof-as-the-reason-for-reduced-cost-fixings--killed) | Keep the dual proof as the reason for reduced-cost fixings | Killed | Opus 5.6 (conflict, propagation and clique audit) |
| [CON-23](directions/conflict-analysis.md#con-23--keep-conflicts-through-a-restart--parked) | Keep conflicts through a restart | Parked | Opus 5.6 (conflict, propagation and clique audit) |
| [CON-24](directions/conflict-analysis.md#con-24--four-small-policies-for-conflicts-and-propagation--parked) | Four small policies for conflicts and propagation | Parked | Opus 5.6 (conflict, propagation and clique audit) |
| [CON-25](directions/conflict-analysis.md#con-25--count-the-workers-conflicts-of-a-round-as-equally-recent--killed) | Count the workers' conflicts of a round as equally recent | Killed | Opus 5.6 (small-win batch); T-01a2a1cf-d1ba found it in the code on its own |
| [CON-26](directions/conflict-analysis.md#con-26--limit-the-depth-of-the-recursion-through-implications--landed) | Limit the depth of the recursion through implications | Landed | upstream issues #3709 and #3838; the repair is upstream's `7955a25ea` by Mark Turner, taken over with a test by this thread (Opus 5.6) |
| [CON-27](directions/conflict-analysis.md#con-27--explain-a-bound-change-only-by-a-cut-on-its-side--landed) | Explain a bound change only by a cut on its side | Landed | two threads that found the fault apart and wrote the same condition: Opus 5.6 (tree-size diagnosis), from a review of its cut prototype, and the small-win thread |
| [CON-28](directions/conflict-analysis.md#con-28--learn-a-conflict-when-repropagation-prunes-a-node--active) | Learn a conflict when repropagation prunes a node | Active | Opus 5.6 (small-win batch) |
| [CON-29](directions/conflict-analysis.md#con-29--propagate-the-objective-again-when-the-cutoff-improves--killed) | Propagate the objective again when the cutoff improves | Killed | two hunters of Opus 5.6 (small-win batch), each on its own |
| [CON-30](directions/conflict-analysis.md#con-30--resolve-conflict-literals-that-can-never-fire--killed) | Resolve conflict literals that can never fire | Killed | Opus 5.6 (SCIP comparison), from SCIP's `isBoundchgUseless` |
| [CON-31](directions/conflict-analysis.md#con-31--a-clause-learning-search-without-lps-beside-the-root--killed) | A clause-learning search without LPs beside the root | Killed | Opus 5.6 (root-to-proof thread) |
| [CON-32](directions/conflict-analysis.md#con-32--let-each-worker-branch-by-its-own-conflict-scores--killed) | Let each worker branch by its own conflict scores | Killed | Opus 5.6 (8-thread coordinator thread), for the Space's request of 2026-12-24 |
| [CON-33](directions/conflict-analysis.md#con-33--full-conflict-learning-for-stalled-solves--killed) | Full conflict learning for stalled solves | Killed | Opus 5.6 (hard-model thread), tested by a subagent of the thread |

## Symmetry

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [SYM-01](directions/symmetry.md#sym-01--full-stabilizer-for-orbital-fixing--killed) | Full stabilizer for orbital fixing | Killed | Opus 5.6 (speedup oracle) |
| [SYM-02](directions/symmetry.md#sym-02--presolve-that-keeps-symmetry--landed) | Presolve that keeps symmetry | Landed | Opus 5.6 (speedup oracle) |
| [SYM-03](directions/symmetry.md#sym-03--work-limit-on-symmetry-detection--parked) | Work limit on symmetry detection | Parked | Opus 5.5 (Track 5 worker) |
| [SYM-04](directions/symmetry.md#sym-04--orbitopes-on-mixed-columns--active) | Orbitopes on mixed columns | Active | Opus 5.5 (presolve and root probe) built the first prototype |
| [SYM-05](directions/symmetry.md#sym-05--near-symmetry--killed) | Near-symmetry | Killed | not recorded (alternative to gap pick #4) |
| [SYM-06](directions/symmetry.md#sym-06--turn-off-dual-fix-probing-to-keep-symmetry--killed) | Turn off dual-fix probing to keep symmetry | Killed | Opus 5.6 (speedup oracle) |
| [SYM-07](directions/symmetry.md#sym-07--symmetry-handling-switched-off-as-a-measure-of-its-worth--killed) | Symmetry handling switched off, as a measure of its worth | Killed | Fable 5.2 (roadmap oracle) |
| [SYM-08](directions/symmetry.md#sym-08--static-symmetry-breaking-rows--killed) | Static symmetry-breaking rows | Killed | Fable 5.2 (tree-size oracle) |
| [SYM-09](directions/symmetry.md#sym-09--clique-merging-that-keeps-symmetry--killed) | Clique merging that keeps symmetry | Killed | Opus 5.6 (toy gap study) |
| [SYM-10](directions/symmetry.md#sym-10--order-rows-with-one-zero-the-same-way-in-both-orbitope-routines--landed) | Order rows with one zero the same way in both orbitope routines | Landed | Opus 5.6, while repairing SYM-04 |
| [SYM-11](directions/symmetry.md#sym-11--leave-unmoved-columns-out-of-the-last-symmetry-component--killed) | Leave unmoved columns out of the last symmetry component | Killed | Opus 5.6 (census of permitted files) |
| [SYM-12](directions/symmetry.md#sym-12--keep-the-symmetry-group-in-step-with-the-global-box--parked) | Keep the symmetry group in step with the global box | Parked | Opus 5.6 (symmetry study) |
| [SYM-13](directions/symmetry.md#sym-13--lexicographic-reduction-in-branching-order--parked) | Lexicographic reduction in branching order | Parked | Opus 5.6 (symmetry study), after van Doornmalen and Hojny's work in SCIP |
| [SYM-14](directions/symmetry.md#sym-14--one-strong-branching-test-for-each-orbit--killed) | One strong-branching test for each orbit | Killed | Opus 5.6 (symmetry study) |
| [SYM-15](directions/symmetry.md#sym-15--copies-of-learned-conflicts-under-symmetry--killed) | Copies of learned conflicts under symmetry | Killed | Opus 5.6 (symmetry study) |
| [SYM-16](directions/symmetry.md#sym-16--round-the-fractional-column-not-the-branching-column-of-the-orbitope--landed) | Round the fractional column, not the branching column of the orbitope | Landed | upstream's fix; found missing in the fork by T-01a2a1cf-e2cb-7680-9b44-b1148d0ded46 (#3873) |
| [SYM-17](directions/symmetry.md#sym-17--replace-symmetric-continuous-columns-by-one--unexplored) | Replace symmetric continuous columns by one | Unexplored | Opus 5.6 (SCIP comparison) |
| [SYM-18](directions/symmetry.md#sym-18--record-a-symmetry-as-soon-as-it-is-known--landed) | Record a symmetry as soon as it is known | Landed | Opus 5.6 (catalog synthesis) |
| [SYM-19](directions/symmetry.md#sym-19--refine-a-cell-by-its-touched-vertices-alone--landed) | Refine a cell by its touched vertices alone | Landed | Opus 5.6 (catalog synthesis) |

## Primal/LNS

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [HEUR-01](directions/primal-lns.md#heur-01--rins-fixes-columns-by-the-tree-nodes-lp--killed) | RINS fixes columns by the tree node's LP | Killed | Neon (Programme A gap hunt) |
| [HEUR-02](directions/primal-lns.md#heur-02--repaired-feasibility-jump-objective-aware-and-seeded-from-the-root-lp--parked) | Repaired Feasibility Jump, objective-aware and seeded from the root LP | Parked | Neon (Programme A gap hunt) |
| [HEUR-03](directions/primal-lns.md#heur-03--stop-heuristic-calls-that-do-not-pay--killed) | Stop heuristic calls that do not pay | Killed | not recorded (coordination assigned the count) |
| [HEUR-04](directions/primal-lns.md#heur-04--at-most-one-nested-rens-or-rins-inside-a-sub-mip--landed) | At most one nested RENS or RINS inside a sub-MIP | Landed | Opus 5.5 (Track 1 worker), from a trace of nexp-150-20-8-5 |
| [HEUR-05](directions/primal-lns.md#heur-05--smaller-node-and-leaf-limits-for-sub-mips-at-depth-1--killed) | Smaller node and leaf limits for sub-MIPs at depth 1 | Killed | Opus 5.5 (Track 1 worker) |
| [HEUR-06](directions/primal-lns.md#heur-06--track-1-primal-engine-lp-budgets-for-sub-mips-and-a-bandit-over-neighbourhoods--parked) | Track 1 primal engine: LP budgets for sub-MIPs and a bandit over neighbourhoods | Parked | Fable 5.2 (5x roadmap, track 1) |
| [HEUR-07](directions/primal-lns.md#heur-07--faster-feasibility-jump-inner-loop-same-path--landed) | Faster Feasibility Jump inner loop, same path | Landed | Opus 5.5 (Profiler worker) |
| [HEUR-08](directions/primal-lns.md#heur-08--use-restarted-roots-for-lns-jobs-and-helpers--parked) | Use restarted roots for LNS jobs and helpers | Parked | Fable 5.2 (combinations and repairs oracle) |
| [HEUR-09](directions/primal-lns.md#heur-09--do-not-lower-the-fixing-rate-after-a-sub-mip-that-only-the-cutoff-emptied--killed) | Do not lower the fixing rate after a sub-MIP that only the cutoff emptied | Killed | Neon (Programme A gap hunt) |
| [HEUR-10](directions/primal-lns.md#heur-10--feasibility-jump-and-the-feasibility-pump-stop-at-the-time-limit--landed) | Feasibility Jump and the feasibility pump stop at the time limit | Landed | Opus 5.5 (time-limit worker) |
| [HEUR-11](directions/primal-lns.md#heur-11--limit-how-many-workers-run-rins-at-once--killed) | Limit how many workers run RINS at once | Killed | Neon (algorithm briefs) |
| [HEUR-12](directions/primal-lns.md#heur-12--proximity-search-and-local-branching-at-the-root--killed) | Proximity search and local branching at the root | Killed | Fable 5.2 (combinations and repairs oracle) as brief 15; Neon again as N9 |
| [HEUR-13](directions/primal-lns.md#heur-13--no-analytic-centre-inside-sub-mips--killed) | No analytic centre inside sub-MIPs | Killed | Opus 5.5 (Track 1 worker) |
| [HEUR-14](directions/primal-lns.md#heur-14--lns-jobs-on-idle-cores-beside-the-tree-search--killed) | LNS jobs on idle cores beside the tree search | Killed | not recorded |
| [HEUR-15](directions/primal-lns.md#heur-15--chain-root-heuristics-past-the-effort-gate--killed) | Chain root heuristics past the effort gate | Killed | Fable 5.2 (combinations and repairs oracle) |
| [HEUR-16](directions/primal-lns.md#heur-16--raise-heuristic-effort-from-005-to-04--killed) | Raise heuristic effort from 0.05 to 0.4 | Killed | Fable 5.2 (combinations and repairs oracle) as the free-effort curve |
| [HEUR-17](directions/primal-lns.md#heur-17--turn-rins-rens-or-root-reduced-cost-off--killed) | Turn RINS, RENS or root reduced cost off | Killed | Opus 5.5 (Tuning worker) |
| [HEUR-18](directions/primal-lns.md#heur-18--agreement-neighbourhoods-dins-crossover-and-graph-balls--killed) | Agreement neighbourhoods: DINS, crossover and graph balls | Killed | Fable 5.2 (combinations and repairs oracle) |
| [HEUR-19](directions/primal-lns.md#heur-19--cap-sub-mip-nesting-and-cache-empty-regions--killed) | Cap sub-MIP nesting and cache empty regions | Killed | Fable 5.2 (combinations and repairs oracle) |
| [HEUR-20](directions/primal-lns.md#heur-20--reach-deep-neighbourhoods-directly-from-the-top-level--killed) | Reach deep neighbourhoods directly from the top level | Killed | Fable 5.2 (combinations and repairs oracle) |
| [HEUR-21](directions/primal-lns.md#heur-21--favour-reduced-cost-sub-mips-in-deep-chains--killed) | Favour reduced-cost sub-MIPs in deep chains | Killed | Fable 5.2 (combinations and repairs oracle) |
| [HEUR-22](directions/primal-lns.md#heur-22--stand-alone-guided-and-pseudocost-dives--killed) | Stand-alone guided and pseudocost dives | Killed | Fable 5.2 (5x roadmap, probe A2) |
| [HEUR-23](directions/primal-lns.md#heur-23--search-under-a-guessed-cutoff--killed) | Search under a guessed cutoff | Killed | Fable 5.2 (5x roadmap, probe A4) |
| [HEUR-24](directions/primal-lns.md#heur-24--a-task-that-hunts-incumbents-under-a-cutoff-level--killed) | A task that hunts incumbents under a cutoff level | Killed | Fable 5.2 (combinations and repairs oracle) |
| [HEUR-25](directions/primal-lns.md#heur-25--band-search-with-a-level-fixed-at-the-root--killed) | Band search with a level fixed at the root | Killed | Fable 5.2 (combinations and repairs oracle) |
| [HEUR-26](directions/primal-lns.md#heur-26--objective-pump-root-repair-sub-mip-and-pool-crossover--killed) | Objective pump, root repair sub-MIP and pool crossover | Killed | Neon (Dec 23 briefs) |
| [HEUR-27](directions/primal-lns.md#heur-27--turn-feasibility-jump-off-inside-sub-mips--killed) | Turn Feasibility Jump off inside sub-MIPs | Killed | Neon (Programme A gap hunt) |
| [HEUR-28](directions/primal-lns.md#heur-28--pure-integer-feasibility-jump-seeded-from-the-lp-under-a-cutoff--killed) | Pure-integer Feasibility Jump seeded from the LP under a cutoff | Killed | Neon (big-swing hunt) |
| [HEUR-29](directions/primal-lns.md#heur-29--near-feasible-rins-clique-construction-and-kernel-search--killed) | Near-feasible RINS, clique construction and kernel search | Killed | Astra 6.3 (big-swings gap list) |
| [HEUR-30](directions/primal-lns.md#heur-30--charge-sub-mips-by-success-rate--killed) | Charge sub-MIPs by success rate | Killed | Fable 5.2 (an oracle) suggested the charge; Opus 5.5 (Track 1 worker) built the arms |
| [HEUR-31](directions/primal-lns.md#heur-31--one-shared-work-budget-for-nested-sub-mips--killed) | One shared work budget for nested sub-MIPs | Killed | Sol 6.2 (an earlier thread that stalled) |
| [HEUR-32](directions/primal-lns.md#heur-32--join-pieces-of-failed-sub-mips-whose-violations-cancel--killed) | Join pieces of failed sub-MIPs whose violations cancel | Killed | Astra 6.3 (big-ideas list, number 5) |
| [HEUR-33](directions/primal-lns.md#heur-33--pause-neighbourhood-searches-that-agree--killed) | Pause neighbourhood searches that agree | Killed | GPT-6.3 Astra (tree-size oracle) |
| [HEUR-34](directions/primal-lns.md#heur-34--one-search-just-above-the-root-bound-on-an-idle-core--parked) | One search just above the root bound, on an idle core | Parked | Opus 5.6 (tree-size oracle) |
| [HEUR-35](directions/primal-lns.md#heur-35--exchange-a-few-integer-columns-on-each-new-incumbent--parked) | Exchange a few integer columns on each new incumbent | Parked | Opus 5.6 (early-incumbent oracle) |
| [HEUR-36](directions/primal-lns.md#heur-36--reroute-from-an-incumbent-by-one-lp--killed) | Reroute from an incumbent by one LP | Killed | Opus 5.6 (early-incumbent oracle) |
| [HEUR-37](directions/primal-lns.md#heur-37--many-small-neighbourhoods-in-the-idle-time-of-parallel-rounds--landed) | Many small neighbourhoods in the idle time of parallel rounds | Landed | Opus 5.6 (primal-heuristics thread); redesigned by Opus 5.6 (lanes and diving thread) |
| [HEUR-38](directions/primal-lns.md#heur-38--local-mip-beside-highs--killed) | Local-MIP beside HiGHS | Killed | Opus 5.6 (essay-leads worker), from popso, whose author reports 102 to 109 of 126 solved with it |
| [HEUR-39](directions/primal-lns.md#heur-39--propagate-rens-and-rins-boxes-without-touching-the-pools-ages--killed) | Propagate RENS and RINS boxes without touching the pools' ages | Killed | Opus 5.6 (primal-heuristics thread) as a question from HEUR-37; set up as a count by the coordinator (Opus 5.6) |
| [HEUR-40](directions/primal-lns.md#heur-40--keep-an-exact-solution-over-one-that-gains-only-the-cutoff-step--parked) | Keep an exact solution over one that gains only the cutoff step | Parked | Opus 5.6, from its trace of the count `missed` in the `light` gate; all figures here are its own |
| [HEUR-41](directions/primal-lns.md#heur-41--put-the-cost-signs-of-the-feasibility-pump-right--parked) | Put the cost signs of the feasibility pump right | Parked | Opus 5.6 (tree-size diagnosis) and, apart from it, the audit of the lanes thread |
| [HEUR-42](directions/primal-lns.md#heur-42--scips-rounding-heuristics-in-every-root-cut-round--killed) | SCIP's rounding heuristics in every root cut round | Killed | Opus 5.6 (SCIP comparison) and the tree-gap thread, which found iskar's optimum by SCIP's shifting |
| [HEUR-43](directions/primal-lns.md#heur-43--a-work-limit-for-line-search-rounding--landed) | A work limit for line-search rounding | Landed | the earlier primal work, which noticed that `linesearchRounding` has no work limit |
| [HEUR-44](directions/primal-lns.md#heur-44--what-an-earlier-solution-could-give-at-most--landed) | What an earlier solution could give at most | Landed | Opus 5.6 (portfolio and primal-first thread), for the Space's request of 2026-12-23 |
| [HEUR-45](directions/primal-lns.md#heur-45--conflict-dives-round-a-column-to-the-side-that-learned-conflicts-call-risky--parked) | Conflict dives: round a column to the side that learned conflicts call risky | Parked | Opus 5.6 (lanes and diving thread), from the conflict diving of Witzig and Gleixner in SCIP |
| [HEUR-46](directions/primal-lns.md#heur-46--dives-from-the-incumbent-steered-by-the-proofs-of-dead-leaves--parked) | Dives from the incumbent, steered by the proofs of dead leaves | Parked | Opus 5.6 (subagent of the lanes and diving thread) |
| [HEUR-47](directions/primal-lns.md#heur-47--dives-from-the-incumbent-by-propagation-alone--unexplored) | Dives from the incumbent by propagation alone | Unexplored | Opus 5.6 (subagent of the lanes and diving thread) |
| [HEUR-48](directions/primal-lns.md#heur-48--start-some-plunges-at-the-open-nodes-nearest-to-a-new-incumbent--unexplored) | Start some plunges at the open nodes nearest to a new incumbent | Unexplored | Opus 5.6 (subagent of the lanes and diving thread) |
| [HEUR-49](directions/primal-lns.md#heur-49--dive-rules-of-other-solvers-inside-the-lanes-boxes--killed) | Dive rules of other solvers inside the lanes' boxes | Killed | Opus 5.6 (lanes and diving thread), for the request of 2026-12-23 to hold HiGHS's dives against those of commercial solvers |
| [HEUR-50](directions/primal-lns.md#heur-50--lanes-before-the-first-solution-charge-for-broken-rows--parked) | Lanes before the first solution: charge for broken rows | Parked | Opus 5.6 (lanes and diving thread), for a question of the root-to-proof thread |
| [HEUR-51](directions/primal-lns.md#heur-51--lanes-that-take-fresh-lp-points-after-a-stall--killed) | Lanes that take fresh LP points after a stall | Killed | Opus 5.6 (thread on primal heuristics beyond HEUR-37) |
| [HEUR-52](directions/primal-lns.md#heur-52--lanes-that-move-sideways-and-other-kinds-of-boxes--killed) | Lanes that move sideways, and other kinds of boxes | Killed | Opus 5.6 (thread on primal heuristics beyond HEUR-37) |
| [HEUR-53](directions/primal-lns.md#heur-53--cheaper-boxes-for-the-lanes-idle-row-scans-and-singular-bases--killed) | Cheaper boxes for the lanes: idle row scans and singular bases | Killed | Opus 5.6 (thread on primal heuristics beyond HEUR-37) |
| [HEUR-55](directions/primal-lns.md#heur-55--let-a-sub-mip-start-its-own-sub-mips-after-an-improving-point-if-60-of-the-columns-are-fixed--killed) | Let a sub-MIP start its own sub-MIPs after an improving point if 60% of the columns are fixed | Killed | ERGO-Code/HiGHS #3970; brought here by Opus 5.6 (thread on ideas outside the node LP kernel) |
| [HEUR-56](directions/primal-lns.md#heur-56--feasibility-jump-on-the-original-model-while-presolve-runs--active) | Feasibility Jump on the original model while presolve runs | Active | Claude (thread "good plans quickly") |
| [HEUR-57](directions/primal-lns.md#heur-57--fix-and-propagate-dives-on-the-original-model-before-any-lp--active) | Fix-and-propagate dives on the original model, before any LP | Active | Claude (thread "good plans quickly") |
| [HEUR-58](directions/primal-lns.md#heur-58--give-the-early-searchs-solution-to-the-mip-search-before-the-root-node--killed) | Give the early search's solution to the MIP search before the root node | Killed | the coordinator (Opus 5.6), as a question to the new adaptive mechanisms thread |
| [HEUR-59](directions/primal-lns.md#heur-59--charge-the-lanes-more-for-boxes-on-large-models--killed) | Charge the lanes more for boxes on large models | Killed | Opus 5.6 (thread on ideas outside the node LP kernel), after a profile of 45 long models |
| [HEUR-60](directions/primal-lns.md#heur-60--feasibility-jump-updates-the-moves-of-a-rows-variables-in-one-loop--landed) | Feasibility Jump updates the moves of a row's variables in one loop | Landed | Opus 5.6 (thread on ideas outside the node LP kernel) |
| [HEUR-61](directions/primal-lns.md#heur-61--lane-boxes-a-row-in-one-cache-line-and-its-data-asked-for-ahead--active) | Lane boxes: a row in one cache line, and its data asked for ahead | Active | Opus 5.6 (thread on C++ performance) |
| [HEUR-62](directions/primal-lns.md#heur-62--cheaper-sub-mip-setup-on-the-same-path--killed) | Cheaper sub-MIP setup on the same path | Killed | the coordinator (Opus 5.6), after a profile in which sub-MIPs were the largest serial phase at 8 threads |
| [HEUR-63](directions/primal-lns.md#heur-63--lane-boxes-that-grow-while-they-find-nothing--active) | Lane boxes that grow while they find nothing | Active | the coordinator (Opus 5.6) and, independently, Opus 5.6 (thread on good solutions fast) |
| [HEUR-64](directions/primal-lns.md#heur-64--heuristics-in-the-tree-choose-their-neighbourhood-by-what-has-paid--parked) | Heuristics in the tree choose their neighbourhood by what has paid | Parked | the owner asked for adaptive heuristics; designed by Opus 5.6 (thread on good solutions fast) |
| [HEUR-65](directions/primal-lns.md#heur-65--lane-boxes-a-multiplication-rules-out-most-columns-of-a-row--active) | Lane boxes: a multiplication rules out most columns of a row | Active | Opus 5.6 (thread on C++ performance), after a profile of n47: lanes take 11.7% of wall on the 19 long files |
| [HEUR-66](directions/primal-lns.md#heur-66--heuristics-in-the-tree-have-their-own-share-of-its-work-from-its-start--parked) | Heuristics in the tree have their own share of its work, from its start | Parked | the HiGHS Research Space, on the lead that HEUR-64 left; designed by Opus 5.6 (thread on good solutions fast) |
| [HEUR-67](directions/primal-lns.md#heur-67--lane-boxes-a-row-rules-out-four-columns-at-a-time--active) | Lane boxes: a row rules out four columns at a time | Active | Opus 5.6 (thread on C++ performance), after a profile of the batch with HEUR-65: lanes take 10.3% of wall on the 19 long files, and `propagateRow` alone 17% on uccase8 |
| [HEUR-68](directions/primal-lns.md#heur-68--one-lp-near-the-incumbent-chooses-the-columns-that-a-sub-mip-leaves-free--parked) | One LP near the incumbent chooses the columns that a sub-MIP leaves free | Parked | Opus 5.6 (thread on good solutions fast), after LB-RELAX (Huang and others, 2023) |
| [HEUR-69](directions/primal-lns.md#heur-69--slope-scaling-before-the-repair-chains-on-fixed-charge-models--parked) | Slope scaling before the repair chains on fixed-charge models | Parked | Opus 5.6 (local search review), after Kim and Pardalos (1999) |

## Structural

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [STR-01](directions/structural.md#str-01--own-three-layers-inside-highs-no-rewrite--landed) | Own three layers inside HiGHS, no rewrite | Landed | Opus 5.6 (clean-sheet feasibility study); Mark approved it and asked for a heuristic layer too |
| [STR-02](directions/structural.md#str-02--search-coordinator-as-its-own-class-highstreesearch--landed) | Search coordinator as its own class, `HighsTreeSearch` | Landed | Opus 5.6 (clean-sheet feasibility study) |
| [STR-03](directions/structural.md#str-03--lp-session-layer-for-the-tree-search--killed) | LP session layer for the tree search | Killed | Opus 5.6 (clean-sheet feasibility study); the results analyst (Fable 5.2) had earlier proposed a hot node LP session |
| [STR-04](directions/structural.md#str-04--heuristic-and-lns-scheduler-as-a-layer--killed) | Heuristic and LNS scheduler as a layer | Killed | Mark, as an addition to the structural track; designed by Opus 5.6 |
| [STR-05](directions/structural.md#str-05--speed-target-from-algorithms-on-eight-cpus--active) | Speed target from algorithms on eight CPUs | Active | Mark |
| [STR-06](directions/structural.md#str-06--new-mip-engine-on-the-highs-lp-solvers--parked) | New MIP engine on the HiGHS LP solvers | Parked | the HiGHS Research Space, for Mark; model not recorded |
| [STR-07](directions/structural.md#str-07--whole-new-solver-lp-and-mip--parked) | Whole new solver, LP and MIP | Parked | Mark, as a question; laid out as Path C by the HiGHS Research Space |
| [STR-08](directions/structural.md#str-08--replaceable-lp-engine--unexplored) | Replaceable LP engine | Unexplored | Opus 5.6 (clean-sheet feasibility study) |
| [STR-09](directions/structural.md#str-09--deterministic-search-by-default--landed) | Deterministic search by default | Landed | Mark, who tied the choice to whether Gurobi is deterministic by default |
| [STR-10](directions/structural.md#str-10--read-indicators-sections-as-big-m-rows--parked) | Read INDICATORS sections as big-M rows | Parked | Opus 5.6 (reformulation thread) |
| [STR-11](directions/structural.md#str-11--measure-the-search-while-it-runs-and-let-a-policy-change-its-decisions--landed) | Measure the search while it runs and let a policy change its decisions | Landed | Mark, who asked for a layer that adaptive rules can be built on; designed by Opus 5.6 |
| [STR-12](directions/structural.md#str-12--end-a-root-that-no-longer-moves-either-bound--parked) | End a root that no longer moves either bound | Parked | Opus 5.6 (search control thread), from the logs of a census of slow files |
| [STR-13](directions/structural.md#str-13--end-a-sub-mip-that-no-longer-gets-nearer-to-a-solution--parked) | End a sub-MIP that no longer gets nearer to a solution | Parked | Opus 5.6 (search control thread), from STR-12's "Reopen if" |
| [STR-14](directions/structural.md#str-14--search-inside-a-sub-mip-around-the-main-mips-solution--active) | Search inside a sub-MIP around the main MIP's solution | Active | Opus 5.6 (search control thread), from the logs of STR-13 |
| [STR-15](directions/structural.md#str-15--let-a-sub-mip-that-is-finding-solutions-go-on--parked) | Let a sub-MIP that is finding solutions go on | Parked | Opus 5.6 (search control thread), from the logs of STR-13 and STR-14 |

## Measurement

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [MEAS-01](directions/measurement.md#meas-01--standing-of-the-fork-against-upstream-1161--active) | Standing of the fork against upstream 1.16.1 | Active | the owner's speed target; the current run is by Opus 5.6 |
| [MEAS-02](directions/measurement.md#meas-02--work-counts-miss-the-workers-that-lose-the-race--landed) | Work counts miss the workers that lose the race | Landed | not recorded |
| [MEAS-03](directions/measurement.md#meas-03--published-solver-logs-how-much-of-the-gap-the-root-closes--parked) | Published solver logs: how much of the gap the root closes | Parked | Fable 5.2 (5x roadmap, probe E1) |
| [MEAS-04](directions/measurement.md#meas-04--speedup-verdicts-sequential-fixed-rounds-and-seed-noise--landed) | Speedup verdicts: sequential, fixed rounds and seed noise | Landed | the Research Space chose the fixed-round mode; Opus 5.5 (harness worker) built it |
| [MEAS-05](directions/measurement.md#meas-05--landing-rule-with-a-placebo-for-changes-that-remove-cost-but-move-the-path--landed) | Landing rule with a placebo for changes that remove cost but move the path | Landed | the HiGHS Research Space |
| [MEAS-06](directions/measurement.md#meas-06--small-wins-pipeline-and-how-results-are-scored--landed) | Small-wins pipeline and how results are scored | Landed | Mark asked for it; the coordinator wrote the rules |
| [MEAS-07](directions/measurement.md#meas-07--test-files-without-benchmark-or-holdout-models--landed) | Test files without benchmark or holdout models | Landed | the HiGHS Research Space, enforcing the owner's rule |
| [MEAS-08](directions/measurement.md#meas-08--two-build-profiles-portable-for-work-best-for-headlines--landed) | Two build profiles: portable for work, best for headlines | Landed | Mark, through the HiGHS Research Space |
| [MEAS-09](directions/measurement.md#meas-09--tracking-panel-and-a-reading-for-unsolved-pairs--landed) | Tracking panel and a reading for unsolved pairs | Landed | the HiGHS Research Space; Opus 5.5 (harness worker) built it |
| [MEAS-10](directions/measurement.md#meas-10--harness-faults-that-made-results-wrong--landed) | Harness faults that made results wrong | Landed | Opus 5.5 (HiPO and harness workers) |
| [MEAS-11](directions/measurement.md#meas-11--final-timing-on-rented-dedicated-hardware--landed) | Final timing on rented dedicated hardware | Landed | not recorded |
| [MEAS-12](directions/measurement.md#meas-12--published-solver-logs-when-the-final-incumbent-is-found--killed) | Published solver logs: when the final incumbent is found | Killed | Fable 5.2 (5x roadmap, probe A1) |
| [MEAS-13](directions/measurement.md#meas-13--census-of-model-structures-in-the-permitted-miplib-files--landed) | Census of model structures in the permitted MIPLIB files | Landed | Opus 5.6 (coordinator), after the owner asked to collect gains on single structures |
| [MEAS-14](directions/measurement.md#meas-14--solvers-that-finish-less-and-what-a-gate-reaches--landed) | Solvers that finish less, and what a gate reaches | Landed | Opus 5.6 (harness audit), asked for by the owner |
| [MEAS-15](directions/measurement.md#meas-15--clang-with-pgo-as-the-best-build--killed) | clang++ with PGO as the best build | Killed | the owner, through the HiGHS Research Space, after a replay of recorded factor solves |
| [MEAS-16](directions/measurement.md#meas-16--a-start-gets-a-cutoff-one-step-too-high-when-the-objective-is-integral--landed) | A start gets a cutoff one step too high when the objective is integral | Landed | Opus 5.6 (tree-size diagnosis), from a review of its cut prototype and, apart from that, from the rows of a study |
| [MEAS-17](directions/measurement.md#meas-17--many-small-changes-in-one-factorial-experiment--landed) | Many small changes in one factorial experiment | Landed | Opus 5.6 (small-win batch) |
| [MEAS-18](directions/measurement.md#meas-18--ten-minute-screen-that-stops-dead-ideas--landed) | Ten-minute screen that stops dead ideas | Landed | the owner, through the HiGHS Research Space |
| [MEAS-19](directions/measurement.md#meas-19--where-8-threads-lose-their-time-on-the-2x-head--landed) | Where 8 threads lose their time on the 2x head | Landed | the HiGHS Research Space, in its request of 2026-12-24 |
| [MEAS-20](directions/measurement.md#meas-20--what-eight-real-threads-pay-in-cycles-for-the-work-of-eight-simulated-workers--killed) | What eight real threads pay in cycles for the work of eight simulated workers | Killed | Fable 5.2 (5x gap thread), for the Space's request of 2026-12-24 |
| [MEAS-21](directions/measurement.md#meas-21--does-a-tree-node-get-dearer-through-a-run-on-hard-files--killed) | Does a tree node get dearer through a run on hard files | Killed | Fable 5.2 (5x gap thread), for the Space's request of 2026-12-24 |
| [MEAS-23](directions/measurement.md#meas-23--the-mipfeas-score-from-our-own-logs--parked) | The MIPFEAS score from our own logs | Parked | Claude (thread "good plans quickly") |
| [MEAS-24](directions/measurement.md#meas-24--gates-for-numbers-far-apart-and-why-the-faults-of-december-got-through--landed) | Gates for numbers far apart, and why the faults of December got through | Landed | the owner, through the HiGHS Research Space; Opus 5.6 (harness gaps) built it on the generators and models of the fault hunts |

## Rust port

| ID | Direction | Status | Proposed by |
| --- | --- | --- | --- |
| [RUST-01](directions/rust-port.md#rust-01--rust-speed-milestones-1-to-5-simplex-loops-cut-loops-and-factor-solves--parked) | Rust speed milestones 1 to 5: simplex loops, cut loops and factor solves | Parked | Opus 5.5 (Rust lead) |
| [RUST-02](directions/rust-port.md#rust-02--keep-porting-the-c-gains-to-rust--parked) | Keep porting the C++ gains to Rust | Parked | the owner's direction; decided by the coordinator and the HiGHS Research Space |
| [RUST-03](directions/rust-port.md#rust-03--rust-port-in-safe-code-with-the-same-search-path-as-c--landed) | Rust port in safe code with the same search path as C++ | Landed | Astra 6.3 led the port first; Opus 5.5 took it over |
| [RUST-04](directions/rust-port.md#rust-04--opportunistic-parallel-search-in-rust--landed) | Opportunistic parallel search in Rust | Landed | Opus 5.5 (Rust lead), porting the C++ option |
| [RUST-05](directions/rust-port.md#rust-05--cheaper-rust-builds-and-inner-loops-same-path--landed) | Cheaper Rust builds and inner loops, same path | Landed | Opus 5.5 (Rust speed hillclimb worker) |
| [RUST-06](directions/rust-port.md#rust-06--interleaved-factor-rows-and-a-faster-floor-in-rust--killed) | Interleaved factor rows and a faster floor in Rust | Killed | Opus 5.5 (Rust speed hillclimb worker) |

<!-- index end -->
