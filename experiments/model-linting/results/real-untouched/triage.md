# Triage of gate flags on untouched real models

The gate flagged 17 of 109 untouched rules (probability below 0.5, `jev-preview`
answered by `jev-1.16.0`). Each flag was checked by hand against the source.

| Rule | p | Doc | Verdict | Why |
|---|---|---|---|---|
| pulp_wedding/objective | 0.05 | prose | **genuine** | Prose says "maximise the total happiness"; code is `LpMinimize` of `happiness()`, which measures spread (unhappiness). |
| pymip_bmcp/objective | 0.15 | prose | **genuine** | Prose says minimise "the total number of different channels used"; code minimises `z`, the highest channel used. |
| jump_unit_commitment/objective | 0.33 | prose | **genuine** | The only prose is the dispatch objective; code adds fixed costs `fixed_cost * u[i]`, documented only by `## !!! new`. |
| pymip_bmcp/same_node_distance | 0.42 | math | **genuine** | Docs allow c' up to `min(c+d_ii, u)` inclusive; code forbids only `c1 < c2 < c1+d[i][i]`, one channel less. |
| pymip_bmcp/bandwidth | 0.09 | math | convention | Docs write `z >= c*x`; code writes `(c+1)*x` because channels are numbered from 0 in code. Consistent once the index base is known. |
| jump_multi_commodity/mass_balance | 0.18 | prose | coverage gap | Prose says every node and product; code builds a row only for pairs in the joined table, so pairs without arcs get no row. Not visible in the code text Jev saw. |
| jump_rolling_horizon/storage_initial | 0.20 | prose | false alarm | Description is a fragment ("boundary condition that s_0 = S_0"); the code is the correct first-period balance. |
| jump_rolling_horizon/objective | 0.35 | prose | false alarm | "Minimize the total cost of thermal generation:"; `50 * sum(p)` is that cost. |
| jump_unit_commitment/max_output | 0.14 | prose | false alarm | Prose describes both bounds; this rule is the upper half, correct. |
| pulp_whiskas/protein | 0.31 | prose | false alarm | One sentence documents four rules; the protein rule is correct. |
| pulp_whiskas/fibre | 0.48 | prose | false alarm | Same shared sentence; correct. |
| pymip_bmcp/neighbour_distance | 0.44 | math | false alarm | Code checks `c1 <= c2` only, but the loop over both orders of (i, j) covers the other half; equivalent. |
| pymip_plant_location/convexification | 0.29 | comment | false alarm | One-word comment "convexification"; `xsum(w) == 1` is correct. |
| pymip_two_dim_pack/objective | 0.47 | prose | false alarm | "Minimum possible total height"; `sum h[i]*x[i][i]` sums the heights of opened levels, correct. |
| pyomo_pmedian/single_x | 0.41 | name | false alarm | Name only; Pyomo tuple `(expr, 1.0)` means equality, correct. |
| pyomo_pmedian/bound_y | 0.26 | name | false alarm | Name only; `(None, x - y, 0.0)` means `x <= y`, correct. |
| pyomo_pmedian/num_facilities | 0.31 | name | false alarm | Name only; `(sum y - P, 0.0)` means `sum y == P`, correct. |

Mismatches found by the transcribers that the gate did not flag:

| Rule | p | Note |
|---|---|---|
| jump_factory_schedule/demand | 0.61 | "Must produce enough units to satisfy demand", but the code allows unmet demand with a penalised slack. Borderline: the tutorial explains the slack elsewhere. |
| jump_multi_commodity/arc_capacity | 0.65 | Prose says "less than"; code uses `<=`. Minor. |
| jump_cannery/objective | 0.94 | Prose says shipping cost; code uses distance as the cost. Minor. |
| pymip_plant_location/objective | 0.79 | Comment "objective function" says nothing to contradict. |
