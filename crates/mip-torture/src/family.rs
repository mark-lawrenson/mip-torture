//! Families: generators of cases whose answers are known by construction.
//!
//! A family draws an instance from Hegel and returns it with certificates. Draws are
//! arranged so that smaller draws give simpler instances, which is what makes a
//! shrunk failure small: fewer columns and rows, finite bounds, zero coefficients.

use crate::case::{Case, Certificates, BLOCK_LIMIT};
use crate::neighbour::spread;
use hegel::generators as gs;
use hegel::TestCase;
use mt_kernel::cert::{enumerate, Enumerated};
use mt_kernel::model::{Col, Instance, Row, Sense};
use mt_kernel::num::{q, ratio, Ext, Q};
use num_traits::Zero;
use std::cell::Cell;

/// The choices of one test case.
pub struct Draw<'a> {
    tc: &'a TestCase,
    /// Multiplies the most columns, rows and blocks a family may draw.
    size: i64,
    /// The seed every draw is moved by and how many draws were, in a case that is timed.
    moved: Option<(u64, Cell<usize>)>,
}

impl<'a> Draw<'a> {
    pub fn sized(tc: &'a TestCase, size: i64) -> Draw<'a> {
        Draw { tc, size: size.max(1), moved: None }
    }

    /// Draws that follow `seed` whatever Hegel draws: each is moved around its range
    /// by a number from the seed. Hegel opens every run with its simplest case and may
    /// repeat a case, and neither depends on its seed. A case made of such draws could
    /// be known in advance, which is harmless in a test and a leak in a benchmark.
    /// Such a case does not shrink.
    pub fn seeded(tc: &'a TestCase, size: i64, seed: u64) -> Draw<'a> {
        Draw { moved: Some((seed, Cell::new(0))), ..Draw::sized(tc, size) }
    }

    pub fn int(&self, low: i64, high: i64) -> i64 {
        let drawn = self.tc.draw(gs::integers::<i64>().min_value(low).max_value(high));
        let Some((seed, draws)) = &self.moved else {
            return drawn;
        };
        draws.set(draws.get() + 1);
        around(drawn, low, high, spread(*seed, draws.get()))
    }

    /// How many of something an instance has: `high` is the most at size 1.
    pub fn count(&self, low: i64, high: i64) -> usize {
        self.int(low, high * self.size) as usize
    }

    pub fn flag(&self) -> bool {
        match self.moved {
            Some(_) => self.int(0, 1) == 1,
            None => self.tc.draw(gs::booleans()),
        }
    }

    pub fn pick<T: Clone>(&self, items: &[T]) -> T {
        items[self.int(0, items.len() as i64 - 1) as usize].clone()
    }
}

/// `drawn` moved `by` places up the range from `low` to `high`, past `high` back to
/// `low`. Two values stay two values, so no case Hegel can draw is lost.
fn around(drawn: i64, low: i64, high: i64, by: u64) -> i64 {
    let width = (i128::from(high) - i128::from(low) + 1) as u128;
    let place = ((i128::from(drawn) - i128::from(low)) as u128 + u128::from(by)) % width;
    (i128::from(low) + place as i128) as i64
}

pub type Family = fn(&Draw) -> Result<Case, String>;

pub const FAMILIES: [(&str, Family); 11] = [
    ("planted-witness", planted_witness),
    ("planted-optimum", planted_optimum::<false>),
    ("farkas-infeasible", farkas_infeasible::<false>),
    ("planted-ray", planted_ray::<false>),
    ("knapsack", knapsack),
    ("blocks", blocks),
    ("set-cover", set_cover),
    ("big-m", big_m),
    ("tolerance-trap", tolerance_trap),
    ("odd-cycles", odd_cycles),
    ("cycle-cutoff", cycle_cutoff),
];

pub const LP_FAMILIES: [(&str, Family); 4] = [
    ("lp-optimum", planted_optimum::<true>),
    ("lp-infeasible", farkas_infeasible::<true>),
    ("lp-ray", planted_ray::<true>),
    ("lp-flow", lp_flow),
];

/// Families that only a battery naming them draws, so that `light`, `wide` and the gates
/// draw as they did. Each aims at one mechanism of a MIP solver; the Jev-directed
/// experiment in `experiments/semantic-mip` names them.
pub const EXTRA_FAMILIES: [(&str, Family); 9] = [
    ("near-miss", near_miss),
    ("decimal-bounds", decimal_bounds),
    ("free-optimum", free_optimum),
    ("free-ray", free_ray),
    ("scaled-grid", scaled_grid),
    ("clique-packing", clique_packing),
    ("strengthen", strengthen),
    ("doubleton", doubleton),
    ("twin-columns", twin_columns),
];

fn fin(value: Q) -> Ext {
    Ext::Finite(value)
}

fn instance(sense: Sense, offset: Q, cols: Vec<Col>, rows: Vec<Row>) -> Instance {
    Instance { name: "case".into(), objective_name: "obj".into(), sense, offset, cols, rows }
}

fn row(index: usize, lower: Ext, upper: Ext, coefs: Vec<(usize, Q)>) -> Row {
    Row { name: format!("r{index}"), lower, upper, coefs }
}

fn activity(coefs: &[(usize, Q)], x: &[Q]) -> Q {
    coefs.iter().map(|(col, coef)| coef * &x[*col]).sum()
}

/// Columns of mixed type with a point inside their bounds.
struct Planted {
    cols: Vec<Col>,
    x: Vec<Q>,
    /// The bounds as the values can use them: an integer column's are rounded inward.
    limits: Vec<(Ext, Ext)>,
}

fn columns(draw: &Draw, count: usize, finite: bool, continuous: bool) -> Planted {
    columns_bounded(draw, count, finite, continuous, 3)
}

/// `columns` where a side of a non-binary column has a bound when `draw.int(0, 3)` is
/// below `bounded`: 3 in the families of the gates, fewer for mostly free columns.
fn columns_bounded(draw: &Draw, count: usize, finite: bool, continuous: bool, bounded: i64) -> Planted {
    let mut planted = Planted { cols: Vec::new(), x: Vec::new(), limits: Vec::new() };
    for index in 0..count {
        // 0 continuous, 1 integer, 2 binary.
        let kind = if continuous { 0 } else { draw.int(0, 2) };
        let (low, high, value) = if kind == 2 {
            (fin(q(0)), fin(q(1)), q(draw.int(0, 1)))
        } else {
            let has_low = finite || draw.int(0, 3) < bounded;
            let has_high = finite || draw.int(0, 3) < bounded;
            let (base, width) = (draw.int(-5, 5), draw.int(0, 10));
            // Continuous values move in eighths, which are exact in binary and in decimal.
            let step = if kind == 0 { 8 } else { 1 };
            let value = match (has_low, has_high) {
                (true, true) => q(base) + ratio(draw.int(0, width * step), step),
                (true, false) => q(base) + ratio(draw.int(0, 5 * step), step),
                (false, true) => q(base + width) - ratio(draw.int(0, 5 * step), step),
                (false, false) => ratio(draw.int(-5 * step, 5 * step), step),
            };
            let low = if has_low { fin(q(base)) } else { Ext::NegInf };
            let high = if has_high { fin(q(base + width)) } else { Ext::PosInf };
            (low, high, value)
        };
        // Integer columns sometimes state fractional bounds around the same integers.
        let pad = if kind == 1 { ratio(draw.int(0, 2), 4) } else { q(0) };
        let stated = |bound: &Ext, sign: i64| bound.finite().map_or(bound.clone(), |bound| fin(bound + &pad * q(sign)));
        planted.cols.push(Col {
            name: format!("x{index}"),
            lower: stated(&low, -1),
            upper: stated(&high, 1),
            integer: kind != 0,
            cost: q(0),
        });
        planted.limits.push((low, high));
        planted.x.push(value);
    }
    planted
}

/// A row over `count` columns: about half of them when they are few, about four when they are many.
fn coefficients(draw: &Draw, count: usize) -> Vec<(usize, Q)> {
    let rarity = (count as i64 / 4).max(2);
    let entry = |col| {
        let coef = if draw.int(1, rarity) == rarity { draw.int(-9, 9) } else { 0 };
        (coef != 0).then(|| (col, q(coef)))
    };
    (0..count).filter_map(entry).collect()
}

/// Sides that `activity` satisfies: at most, at least, equal, or ranged. A slack of zero is tight.
fn sides(draw: &Draw, activity: &Q) -> (Ext, Ext) {
    let slack = || ratio(draw.int(0, 6), 2);
    match draw.int(0, 3) {
        0 => (Ext::NegInf, fin(activity + slack())),
        1 => (fin(activity - slack()), Ext::PosInf),
        2 => (fin(activity.clone()), fin(activity.clone())),
        _ => (fin(activity - slack()), fin(activity + slack())),
    }
}

fn satisfied_rows(draw: &Draw, count: usize, x: &[Q]) -> Vec<Row> {
    let build = |index| {
        let coefs = coefficients(draw, x.len());
        let (lower, upper) = sides(draw, &activity(&coefs, x));
        row(index, lower, upper, coefs)
    };
    (0..count).map(build).collect()
}

/// A feasible point is known; the optimum is not, and may be unbounded.
fn planted_witness(draw: &Draw) -> Result<Case, String> {
    let mut planted = columns(draw, draw.count(1, 8), false, false);
    let rows = satisfied_rows(draw, draw.count(0, 6), &planted.x);
    for col in &mut planted.cols {
        col.cost = q(draw.int(-9, 9));
    }
    let sense = draw.pick(&[Sense::Min, Sense::Max]);
    let instance = instance(sense, q(draw.int(-5, 5)), planted.cols, rows);
    Case::certify("planted-witness", instance, Certificates { point: Some(planted.x), ..Certificates::default() })
}

/// The optimum is known at any size: the costs are built from row multipliers and
/// reduced costs that are complementary to the planted point, so weak duality proves
/// that no point is better.
fn planted_optimum<const LP: bool>(draw: &Draw) -> Result<Case, String> {
    optimum(draw, LP, 3, if LP { "lp-optimum" } else { "planted-optimum" })
}

fn optimum(draw: &Draw, lp: bool, bounded: i64, family: &str) -> Result<Case, String> {
    let mut planted = columns_bounded(draw, draw.count(1, 8), false, lp, bounded);
    let rows = satisfied_rows(draw, draw.count(0, 6), &planted.x);
    // A multiplier may be non-zero only on a tight side, with that side's sign.
    let signed = |at_low: bool, at_high: bool| match (at_low, at_high) {
        (true, true) => q(draw.int(-5, 5)),
        (true, false) => q(draw.int(0, 5)),
        (false, true) => q(-draw.int(0, 5)),
        (false, false) => q(0),
    };
    let mut dual = Vec::new();
    for row in &rows {
        let value = fin(activity(&row.coefs, &planted.x));
        dual.push(signed(row.lower == value, row.upper == value));
    }
    let sense = draw.pick(&[Sense::Min, Sense::Max]);
    for (index, col) in planted.cols.iter_mut().enumerate() {
        let value = fin(planted.x[index].clone());
        let (low, high) = &planted.limits[index];
        let mut cost = signed(*low == value, *high == value);
        for (row, weight) in rows.iter().zip(&dual) {
            if let Some((_, coef)) = row.coefs.iter().find(|(col, _)| *col == index) {
                cost += weight * coef;
            }
        }
        col.cost = if sense == Sense::Min { cost } else { -cost };
    }
    let instance = instance(sense, q(draw.int(-5, 5)), planted.cols, rows);
    let case =
        Case::certify(family, instance, Certificates { point: Some(planted.x), dual: Some(dual), ..Certificates::default() })?;
    if case.facts.lower != case.facts.upper {
        return Err("a planted optimum is not proven optimal".into());
    }
    Ok(case)
}

/// Infeasible by construction: a combination of rows demands more than the bounds allow.
fn farkas_infeasible<const LP: bool>(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(1, 6);
    let mut planted = columns(draw, count, true, LP);
    let proof_rows = draw.int(1, 3) as usize;
    let mut rows = Vec::new();
    let mut farkas = Vec::new();
    let mut combined = vec![Q::zero(); count];
    let mut demanded = Q::zero();
    for index in 0..proof_rows {
        let coefs = coefficients(draw, count);
        let weight = q(draw.pick(&[1, -1, 2, -2, 4, -4]));
        for (col, coef) in &coefs {
            combined[*col] += &weight * coef;
        }
        let side = if index + 1 < proof_rows {
            activity(&coefs, &planted.x)
        } else {
            // The most the combination can reach inside the bounds, and then some.
            let reach = |(coef, (low, high)): (&Q, &(Ext, Ext))| match (low.finite(), high.finite()) {
                (Some(low), Some(high)) => Ok((coef * low).max(coef * high)),
                _ => Err("an infeasible case needs finite bounds".to_string()),
            };
            let most: Q = combined.iter().zip(&planted.limits).map(reach).sum::<Result<Q, String>>()?;
            let excess = draw.pick(&[q(1), ratio(1, 8), q(5), ratio(1, 1024), q(100)]);
            (most + excess - &demanded) / &weight
        };
        demanded += &weight * &side;
        let width = q(draw.int(0, 6));
        // A positive multiplier uses the lower side; the other side is absent, equal or wider.
        let other = draw.int(0, 2);
        let (lower, upper) = match (weight > q(0), other) {
            (true, 0) => (fin(side), Ext::PosInf),
            (false, 0) => (Ext::NegInf, fin(side)),
            (true, _) => (fin(side.clone()), fin(side + width)),
            (false, _) => (fin(&side - width), fin(side)),
        };
        rows.push(row(index, lower, upper, coefs));
        farkas.push(weight);
    }
    for extra in satisfied_rows(draw, draw.count(0, 3), &planted.x) {
        rows.push(row(rows.len(), extra.lower, extra.upper, extra.coefs));
        farkas.push(q(0));
    }
    for col in &mut planted.cols {
        col.cost = q(draw.int(-9, 9));
    }
    let instance = instance(draw.pick(&[Sense::Min, Sense::Max]), q(0), planted.cols, rows);
    Case::certify(
        if LP { "lp-infeasible" } else { "farkas-infeasible" },
        instance,
        Certificates { farkas: Some(farkas), ..Certificates::default() },
    )
}

/// Unbounded by construction: a feasible point and a direction that every row and
/// bound allows and that improves the objective for ever.
fn planted_ray<const LP: bool>(draw: &Draw) -> Result<Case, String> {
    ray(draw, LP, 3, if LP { "lp-ray" } else { "planted-ray" })
}

fn ray(draw: &Draw, lp: bool, bounded: i64, family: &str) -> Result<Case, String> {
    let count = draw.count(1, 6);
    let mut planted = columns_bounded(draw, count, false, lp, bounded);
    // The ray moves each column only toward a side it has no bound on.
    let mut ray: Vec<Q> = Vec::new();
    for col in &planted.cols {
        let (down, up) = (col.lower == Ext::NegInf, col.upper == Ext::PosInf);
        ray.push(q(draw.int(if down { -2 } else { 0 }, if up { 2 } else { 0 })));
    }
    if ray.iter().all(Zero::is_zero) {
        planted.cols[0].upper = Ext::PosInf;
        ray[0] = q(1);
    }
    let mut rows = Vec::new();
    for index in 0..draw.count(0, 5) {
        let coefs = coefficients(draw, count);
        let (value, drift) = (activity(&coefs, &planted.x), activity(&coefs, &ray));
        let (lower, upper) = sides(draw, &value);
        // A row the ray moves along keeps only the side it moves away from.
        let (lower, upper) = match (drift > q(0), drift < q(0)) {
            (true, _) => (if lower == Ext::NegInf { fin(value) } else { lower }, Ext::PosInf),
            (_, true) => (Ext::NegInf, if upper == Ext::PosInf { fin(value) } else { upper }),
            _ => (lower, upper),
        };
        rows.push(row(index, lower, upper, coefs));
    }
    let sense = draw.pick(&[Sense::Min, Sense::Max]);
    let mut costs: Vec<Q> = (0..count).map(|_| q(draw.int(-9, 9))).collect();
    // The direction must be downhill in min-form: steepen one cost until it is.
    let slope = |costs: &[Q]| costs.iter().zip(&ray).map(|(cost, step)| cost * step).sum::<Q>();
    let first = ray.iter().position(|step| !step.is_zero()).ok_or("a ray needs a direction")?;
    let uphill = if sense == Sense::Min { slope(&costs) } else { -slope(&costs) };
    if uphill >= q(0) {
        let push = (uphill.ceil() + q(1)) * if (ray[first] > q(0)) == (sense == Sense::Min) { q(-1) } else { q(1) };
        costs[first] += push;
    }
    for (col, cost) in planted.cols.iter_mut().zip(costs) {
        col.cost = cost;
    }
    let instance = instance(sense, q(draw.int(-5, 5)), planted.cols, rows);
    let certificates = Certificates { point: Some(planted.x), ray: Some(ray), ..Certificates::default() };
    Case::certify(family, instance, certificates)
}

/// A capacitated flow on a ring with random shortcuts. Node potentials price the
/// interior arcs. Only empty or saturated arcs can have a nonzero reduced cost.
fn lp_flow(draw: &Draw) -> Result<Case, String> {
    let n = draw.count(4, 8);
    let dual: Vec<_> = (0..n).map(|_| q(draw.int(-50, 50))).collect();
    let mut rows: Vec<_> = (0..n).map(|i| row(i, fin(q(0)), fin(q(0)), vec![])).collect();
    let mut cols = Vec::new();
    let mut point = Vec::new();
    for i in 0..n {
        for arc in 0..=draw.int(1, 4) {
            let step = if arc == 0 { 1 } else { draw.int(2, n as i64 - 1) as usize };
            let j = (i + step) % n;
            let capacity = draw.int(2, 100);
            let reduced = if arc == 0 { 0 } else { draw.int(-8, 8) };
            let flow = match reduced.cmp(&0) {
                std::cmp::Ordering::Less => q(capacity),
                std::cmp::Ordering::Equal => ratio(draw.int(1, 2 * capacity - 1), 2),
                std::cmp::Ordering::Greater => q(0),
            };
            let k = cols.len();
            rows[i].coefs.push((k, q(1)));
            rows[j].coefs.push((k, q(-1)));
            cols.push(Col {
                name: format!("x{k}"),
                lower: fin(q(0)),
                upper: fin(q(capacity)),
                integer: false,
                cost: &dual[i] - &dual[j] + q(reduced),
            });
            point.push(flow);
        }
    }
    for row in &mut rows {
        row.lower = fin(activity(&row.coefs, &point));
        row.upper = row.lower.clone();
    }
    let case = Case::certify(
        "lp-flow",
        instance(Sense::Min, q(0), cols, rows),
        Certificates { point: Some(point), dual: Some(dual), ..Certificates::default() },
    )?;
    if case.facts.lower != case.facts.upper {
        return Err("the flow is not proven optimal".into());
    }
    Ok(case)
}

/// A multi-dimensional knapsack; small ones are solved by enumeration. When profits
/// follow the weights of the first row, bounding prunes little and the tree is deep.
fn knapsack(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(1, 10);
    let correlated = draw.flag();
    let first: Vec<i64> = (0..count).map(|_| draw.int(1, 20)).collect();
    let mut cols = Vec::new();
    for (index, weight) in first.iter().enumerate() {
        let most = draw.pick(&[1, 1, 1, 2, 3]);
        let profit = if correlated { weight + draw.int(0, 3) } else { draw.int(1, 30) };
        cols.push(Col { name: format!("x{index}"), lower: fin(q(0)), upper: fin(q(most)), integer: true, cost: q(profit) });
    }
    let mut rows = Vec::new();
    for index in 0..draw.int(1, 2) as usize {
        let weights: Vec<i64> = if index == 0 { first.clone() } else { (0..count).map(|_| draw.int(1, 20)).collect() };
        let total: Q =
            weights.iter().zip(&cols).map(|(weight, col)| q(*weight) * col.upper.finite().cloned().unwrap_or_default()).sum();
        let capacity = draw.int(0, total.to_integer().try_into().unwrap_or(0));
        let coefs = weights.iter().enumerate().map(|(col, weight)| (col, q(*weight))).collect();
        rows.push(row(index, Ext::NegInf, fin(q(capacity)), coefs));
    }
    let nothing = vec![Q::zero(); count];
    let instance = instance(Sense::Max, q(0), cols, rows);
    Case::certify("knapsack", instance, Certificates { point: Some(nothing), ..Certificates::default() })
}

/// Set covering: choose the cheapest columns so that every row is covered. Choosing
/// every column is feasible; the optimum is known only for the small ones, by
/// enumeration, and is otherwise left to the search and to the runs to agree on.
fn set_cover(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(1, 10);
    let cols: Vec<Col> = (0..count)
        .map(|index| Col {
            name: format!("x{index}"),
            lower: fin(q(0)),
            upper: fin(q(1)),
            integer: true,
            cost: q(draw.int(1, 9)),
        })
        .collect();
    let mut rows = Vec::new();
    for index in 0..draw.count(1, 8) {
        // Every row needs a column; the rest join with the usual rarity.
        let sure = draw.int(0, count as i64 - 1) as usize;
        let rarity = (count as i64 / 4).max(2);
        let coefs = (0..count).filter(|col| *col == sure || draw.int(1, rarity) == rarity).map(|col| (col, q(1))).collect();
        rows.push(row(index, fin(q(1)), Ext::PosInf, coefs));
    }
    let everything = vec![q(1); count];
    let instance = instance(Sense::Min, q(0), cols, rows);
    Case::certify("set-cover", instance, Certificates { point: Some(everything), ..Certificates::default() })
}

/// Small integer programs side by side, tied together by rows that their best points
/// satisfy. A block is a knapsack to fill or a demand to cover, and is solved by
/// enumeration. Without the linking rows the optimum is the sum of the blocks'
/// optima, and the linking rows do not cut that point off, so the optimum is proven
/// however many blocks there are. Unlike a planted optimum it is not the optimum of
/// the linear relaxation: a solver has to branch or cut to prove it.
fn blocks(draw: &Draw) -> Result<Case, String> {
    let (mut cols, mut rows, mut best): (Vec<Col>, Vec<Row>, Vec<Q>) = Default::default();
    for _ in 0..draw.count(1, 3) {
        let first = cols.len();
        let covering = draw.flag();
        let width = draw.int(1, 6) as usize;
        let mut part = Vec::new();
        for index in 0..width {
            let most = draw.pick(&[1, 1, 1, 2, 3]);
            // The objective is maximised: filling earns, covering costs.
            let cost = q(draw.int(1, 30) * if covering { -1 } else { 1 });
            part.push(Col { name: format!("x{}", first + index), lower: fin(q(0)), upper: fin(q(most)), integer: true, cost });
        }
        let mut part_rows = Vec::new();
        for _ in 0..draw.int(1, 2) {
            let weights: Vec<i64> = (0..width).map(|_| draw.int(1, 20)).collect();
            let total: Q =
                weights.iter().zip(&part).map(|(weight, col)| q(*weight) * col.upper.finite().cloned().unwrap_or_default()).sum();
            let side = fin(q(draw.int(0, total.to_integer().try_into().unwrap_or(0))));
            let (lower, upper) = if covering { (side, Ext::PosInf) } else { (Ext::NegInf, side) };
            let coefs = weights.iter().enumerate().map(|(col, weight)| (col, q(*weight))).collect();
            part_rows.push(row(rows.len() + part_rows.len(), lower, upper, coefs));
        }
        let alone = instance(Sense::Max, q(0), part.clone(), part_rows.clone());
        let Some(Enumerated::Optimal { point, .. }) = enumerate(&alone, BLOCK_LIMIT) else {
            return Err("a block has no optimum that enumeration finds".into());
        };
        best.extend(point);
        cols.extend(part);
        for mut row in part_rows {
            for (col, _) in &mut row.coefs {
                *col += first;
            }
            rows.push(row);
        }
    }
    let mut relaxed = vec![false; rows.len()];
    for _ in 0..draw.count(1, 3) {
        let coefs = coefficients(draw, cols.len());
        let (lower, upper) = sides(draw, &activity(&coefs, &best));
        rows.push(row(rows.len(), lower, upper, coefs));
        relaxed.push(true);
    }
    let instance = instance(Sense::Max, q(draw.int(-5, 5)), cols, rows);
    let certificates = Certificates { point: Some(best), relaxed: Some(relaxed), ..Certificates::default() };
    let case = Case::certify("blocks", instance, certificates)?;
    if case.facts.lower != case.facts.upper {
        return Err("the blocks do not prove their optimum".into());
    }
    Ok(case)
}

/// Maximum independent set. Each pentagon admits two vertices, but its LP
/// admits half of all five. Cross edges keep one choice of two per pentagon
/// feasible, so dropping them proves the integer optimum without closing the LP gap.
fn odd_cycles(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(2, 2);
    pentagons(draw, count)
}

fn pentagons(draw: &Draw, count: usize) -> Result<Case, String> {
    let cols = (0..5 * count)
        .map(|i| Col { name: format!("x{i}"), lower: fin(q(0)), upper: fin(q(1)), integer: true, cost: q(1) })
        .collect();
    let mut point = vec![q(0); 5 * count];
    let mut rows = Vec::new();
    let mut edge = |i: usize, j: usize| {
        rows.push(row(rows.len(), Ext::NegInf, fin(q(1)), vec![(i.min(j), q(1)), (i.max(j), q(1))]));
    };
    for start in (0..5 * count).step_by(5) {
        point[start] = q(1);
        point[start + 2] = q(1);
        for i in 0..5 {
            edge(start + i, start + (i + 1) % 5);
        }
    }
    let mut relaxed = vec![false; 5 * count];
    for block in 1..count {
        for i in [1, 3, 4] {
            edge(5 * block + i, draw.int(0, 5 * block as i64 - 1) as usize);
            relaxed.push(true);
        }
    }
    let certificates = Certificates { point: Some(point), relaxed: Some(relaxed), ..Certificates::default() };
    let case = Case::certify("odd-cycles", instance(Sense::Max, q(0), cols, rows), certificates)?;
    if case.facts.lower != case.facts.upper {
        return Err("the odd cycles do not prove their optimum".into());
    }
    Ok(case)
}

/// Flip's objective cutoff, with a kernel-proven optimum. Two pentagons keep
/// enumeration under the limit: the LP admits five vertices, integers only four.
fn cycle_cutoff(draw: &Draw) -> Result<Case, String> {
    let mut model = pentagons(draw, 2)?.instance;
    let sum = (0..model.cols.len()).map(|i| (i, q(1))).collect();
    model.rows.push(row(model.rows.len(), fin(q(5)), Ext::PosInf, sum));
    for col in &mut model.cols {
        col.cost = q(draw.int(-9, 9));
    }
    let case = Case::certify("cycle-cutoff", model, Certificates::default())?;
    if case.facts.lower != Ext::PosInf {
        return Err("the cycle cutoff is not proven infeasible".into());
    }
    Ok(case)
}

/// Fixed-charge supply with big-M links: `x <= M * open`, with M up to 1e8.
fn big_m(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(1, 4);
    let big = q(draw.pick(&[1_000_000, 10_000_000, 100_000_000]));
    let capacities: Vec<i64> = (0..count).map(|_| draw.int(1, 50)).collect();
    let mut demand = draw.int(1, capacities.iter().sum());
    let (mut cols, mut rows, mut x) = (Vec::new(), Vec::new(), Vec::new());
    let mut supply = Vec::new();
    for (index, capacity) in capacities.iter().enumerate() {
        let (flow, open) = (2 * index, 2 * index + 1);
        cols.push(Col {
            name: format!("x{flow}"),
            lower: fin(q(0)),
            upper: fin(q(*capacity)),
            integer: false,
            cost: q(draw.int(0, 9)),
        });
        cols.push(Col { name: format!("x{open}"), lower: fin(q(0)), upper: fin(q(1)), integer: true, cost: q(draw.int(1, 50)) });
        rows.push(row(index, Ext::NegInf, fin(q(0)), vec![(flow, q(1)), (open, -&big)]));
        supply.push((flow, q(1)));
        // The witness opens everything and fills the demand in order.
        let used = demand.min(*capacity);
        demand -= used;
        x.extend([q(used), q(1)]);
    }
    let needed: Q = supply.iter().map(|(flow, _)| x[*flow].clone()).sum();
    rows.push(row(count, fin(needed), Ext::PosInf, supply));
    let instance = instance(Sense::Min, q(0), cols, rows);
    Case::certify("big-m", instance, Certificates { point: Some(x), ..Certificates::default() })
}

/// Tiny integer programs with a tempting point just outside tolerance: one row asks
/// for a little more than an integer point delivers. The excess is far above the
/// kernel's tolerances and below 1e-3, so a solver with loosened tolerances takes the
/// bait. Solved by enumeration.
fn tolerance_trap(draw: &Draw) -> Result<Case, String> {
    let count = draw.int(1, 3) as usize;
    let mut cols = Vec::new();
    let mut tempting = Vec::new();
    for index in 0..count {
        let most = draw.int(1, 3);
        cols.push(Col {
            name: format!("x{index}"),
            lower: fin(q(0)),
            upper: fin(q(most)),
            integer: true,
            cost: q(draw.int(1, 9)),
        });
        tempting.push(q(draw.int(0, most)));
    }
    let mut rows = Vec::new();
    for index in 0..draw.int(1, 2) as usize {
        let coefs: Vec<(usize, Q)> = (0..count).map(|col| (col, q(draw.int(1, 3)))).collect();
        let excess = draw.pick(&[ratio(1, 10_000), ratio(1, 5_000), ratio(1, 2_000)]);
        rows.push(row(index, fin(activity(&coefs, &tempting) + excess), Ext::PosInf, coefs));
    }
    let instance = instance(Sense::Min, q(0), cols, rows);
    Case::certify("tolerance-trap", instance, Certificates::default())
}

/// Integer programs with a point that misses a row by 1e-5 to 9e-5, between HiGHS's
/// tolerance and a loosened one. Decimal coefficients keep the activity off any grid, so
/// no rounding of the side removes the miss, and sides stay below 9, so the kernel
/// convicts the point. Solved by enumeration.
fn near_miss(draw: &Draw) -> Result<Case, String> {
    let count = draw.int(1, 3) as usize;
    let (mut cols, mut tempting) = (Vec::new(), Vec::new());
    for index in 0..count {
        let most = draw.int(1, 3);
        cols.push(Col {
            name: format!("x{index}"),
            lower: fin(q(0)),
            upper: fin(q(most)),
            integer: true,
            cost: q(draw.int(1, 9)),
        });
        tempting.push(q(draw.int(0, most)));
    }
    let mut rows = Vec::new();
    for index in 0..draw.int(1, 2) as usize {
        let coefs: Vec<(usize, Q)> = (0..count).map(|col| (col, ratio(draw.int(11, 99), 100))).collect();
        let excess = ratio(draw.pick(&[1, 3, 6, 9]), 100_000);
        rows.push(row(index, fin(activity(&coefs, &tempting) + excess), Ext::PosInf, coefs));
    }
    Case::certify("near-miss", instance(Sense::Min, q(0), cols, rows), Certificates::default())
}

/// Integer columns whose implied bounds are integers in exact arithmetic and not in
/// doubles: in `0.1 x + ... <= 0.3` the bound on x is 3, and 0.3 / 0.1 is
/// 2.9999999999999996. Rounding such a bound without a tolerance cuts off the optimum.
/// Mirrored columns, at or below zero, turn the bounds into lower bounds. Solved by
/// enumeration.
fn decimal_bounds(draw: &Draw) -> Result<Case, String> {
    let count = draw.int(1, 4) as usize;
    let sign = if draw.flag() { -1 } else { 1 };
    let reach: Vec<i64> = (0..count).map(|_| draw.int(1, 4)).collect();
    let mut cols = Vec::new();
    for (index, reach) in reach.iter().enumerate() {
        let most = reach + draw.int(1, 3);
        let (lower, upper) = if sign < 0 { (fin(q(-most)), fin(q(0))) } else { (fin(q(0)), fin(q(most))) };
        cols.push(Col { name: format!("x{index}"), lower, upper, integer: true, cost: q(sign * draw.int(1, 9)) });
    }
    // Each column gets a row that bounds it at its reach; the other columns of the row
    // add activity of the same sign, so the least activity of the rest is zero.
    let mut rows = Vec::new();
    for (index, reach) in reach.iter().enumerate() {
        let coef = ratio(draw.pick(&[1, 2, 3, 6, 7, 11]), draw.pick(&[10, 100]));
        let side = &coef * q(*reach);
        let mut coefs = vec![(index, &coef * q(sign))];
        for other in (0..count).filter(|other| *other != index) {
            if draw.flag() {
                coefs.push((other, ratio(sign * draw.int(1, 9), 10)));
            }
        }
        coefs.sort_by_key(|(col, _)| *col);
        rows.push(row(index, Ext::NegInf, fin(side), coefs));
    }
    Case::certify("decimal-bounds", instance(Sense::Max, q(0), cols, rows), Certificates::default())
}

/// A planted optimum whose columns mostly lack one bound or both.
fn free_optimum(draw: &Draw) -> Result<Case, String> {
    optimum(draw, false, 1, "free-optimum")
}

/// A planted ray whose columns mostly lack one bound or both.
fn free_ray(draw: &Draw) -> Result<Case, String> {
    ray(draw, false, 1, "free-ray")
}

/// A knapsack, cover or blocks case with its objective times 1/8 to 3: the objective
/// takes values on a grid other than the integers, which a cutoff below an incumbent
/// must respect.
fn scaled_grid(draw: &Draw) -> Result<Case, String> {
    let base: Family = draw.pick(&[knapsack as Family, set_cover, blocks]);
    let case = base(draw)?;
    let scale = draw.pick(&[ratio(1, 8), ratio(1, 4), ratio(1, 2), ratio(3, 2), q(3)]);
    let mut instance = case.instance;
    for col in &mut instance.cols {
        col.cost *= &scale;
    }
    instance.offset *= &scale;
    let certificates =
        Certificates { point: case.certificates.point, relaxed: case.certificates.relaxed, ..Certificates::default() };
    Case::certify("scaled-grid", instance, certificates)
}

/// Weighted set packing on up to 12 binaries: cliques over a few literals, some of them
/// complemented (`x - y <= 0` is the clique of x and not y), and sometimes a partition
/// row that asks for exactly one. Solved by enumeration.
fn clique_packing(draw: &Draw) -> Result<Case, String> {
    let count = draw.int(3, 12) as usize;
    let cols = (0..count)
        .map(|i| Col { name: format!("x{i}"), lower: fin(q(0)), upper: fin(q(1)), integer: true, cost: q(draw.int(1, 20)) })
        .collect();
    let mut rows = Vec::new();
    for _ in 0..draw.int(1, 8) {
        let members: Vec<usize> = (0..count).filter(|_| draw.int(0, count as i64 / 3) == 0).collect();
        if members.len() < 2 {
            continue;
        }
        let partition = draw.int(0, 4) == 0;
        let mut complemented = 0;
        let mut coefs = Vec::new();
        for col in members {
            if !partition && draw.int(0, 3) == 0 {
                complemented += 1;
                coefs.push((col, q(-1)));
            } else {
                coefs.push((col, q(1)));
            }
        }
        let side = fin(q(1 - complemented));
        rows.push(row(rows.len(), if partition { side.clone() } else { Ext::NegInf }, side, coefs));
    }
    Case::certify("clique-packing", instance(Sense::Max, q(0), cols, rows), Certificates::default())
}

/// Rows with one big coefficient on a binary next to small decimal ones on integer
/// columns whose stated bounds are fractional: tightening the coefficient or the side
/// must use the rounded bounds. Solved by enumeration.
fn strengthen(draw: &Draw) -> Result<Case, String> {
    let (integers, binaries) = (draw.int(1, 4) as usize, draw.int(1, 2) as usize);
    let (mut cols, mut x) = (Vec::new(), Vec::new());
    for index in 0..integers + binaries {
        let (low, width) = if index < integers { (draw.int(-2, 1), draw.int(1, 3)) } else { (0, 1) };
        let pad = if index < integers { ratio(draw.int(0, 3), 4) } else { q(0) };
        cols.push(Col {
            name: format!("x{index}"),
            lower: fin(q(low) - &pad),
            upper: fin(q(low + width) + &pad),
            integer: true,
            cost: q(draw.int(-9, 9)),
        });
        x.push(q(draw.int(low, low + width)));
    }
    let mut rows = Vec::new();
    for index in 0..draw.int(1, 3) as usize {
        let mut coefs: Vec<(usize, Q)> = (0..integers).map(|col| (col, ratio(draw.int(-50, 50), 10))).collect();
        let big = draw.pick(&[20, 50, 100, 1000]) * if draw.flag() { 1 } else { -1 };
        coefs.push((integers + draw.int(0, binaries as i64 - 1) as usize, q(big)));
        coefs.retain(|(_, coef)| !coef.is_zero());
        let (lower, upper) = sides(draw, &activity(&coefs, &x));
        rows.push(row(index, lower, upper, coefs));
    }
    Case::certify(
        "strengthen",
        instance(Sense::Min, q(0), cols, rows),
        Certificates { point: Some(x), ..Certificates::default() },
    )
}

/// Equations in two integer columns, `a x + b y = c`, chained through shared columns,
/// with a planted integer solution: presolve substitutes them out, and a substitution
/// that divides must keep the integers. Solved by enumeration.
fn doubleton(draw: &Draw) -> Result<Case, String> {
    let count = draw.int(2, 5) as usize;
    let (mut cols, mut x) = (Vec::new(), Vec::new());
    for index in 0..count {
        let (low, width) = (draw.int(-3, 0), draw.int(1, 4));
        cols.push(Col {
            name: format!("x{index}"),
            lower: fin(q(low)),
            upper: fin(q(low + width)),
            integer: true,
            cost: q(draw.int(-9, 9)),
        });
        x.push(q(draw.int(low, low + width)));
    }
    let mut rows = Vec::new();
    for _ in 0..draw.int(1, count as i64 - 1) {
        let first = draw.int(0, count as i64 - 1) as usize;
        let second = (first + draw.int(1, count as i64 - 1) as usize) % count;
        let factor = [1, -1, 2, -2, 3, -3, 4];
        let mut coefs = vec![(first, q(draw.pick(&factor))), (second, q(draw.pick(&factor)))];
        coefs.sort_by_key(|(col, _)| *col);
        let side = fin(activity(&coefs, &x));
        rows.push(row(rows.len(), side.clone(), side, coefs));
    }
    for extra in satisfied_rows(draw, draw.int(0, 2) as usize, &x) {
        if !extra.coefs.is_empty() {
            rows.push(row(rows.len(), extra.lower, extra.upper, extra.coefs));
        }
    }
    let sense = draw.pick(&[Sense::Min, Sense::Max]);
    Case::certify("doubleton", instance(sense, q(0), cols, rows), Certificates { point: Some(x), ..Certificates::default() })
}

/// Columns in pairs with the same coefficients in every row, or one twice the other,
/// and different costs and bounds: dominated-column and dual-fixing reductions compare
/// them. Solved by enumeration.
fn twin_columns(draw: &Draw) -> Result<Case, String> {
    let pairs = draw.int(1, 3) as usize;
    let (mut cols, mut x, mut scales) = (Vec::new(), Vec::new(), Vec::new());
    for index in 0..2 * pairs {
        let (low, width) = (draw.int(-1, 1), draw.int(1, 3));
        cols.push(Col {
            name: format!("x{index}"),
            lower: fin(q(low)),
            upper: fin(q(low + width)),
            integer: true,
            cost: q(draw.int(-9, 9)),
        });
        x.push(q(draw.int(low, low + width)));
        scales.push(if index % 2 == 1 { draw.pick(&[1, 1, 2]) } else { 1 });
    }
    let mut rows = Vec::new();
    for _ in 0..draw.int(1, 3) {
        let mut coefs = Vec::new();
        for pair in 0..pairs {
            let coef = draw.int(-5, 5);
            if coef != 0 {
                coefs.push((2 * pair, q(coef)));
                coefs.push((2 * pair + 1, q(coef * scales[2 * pair + 1])));
            }
        }
        if coefs.is_empty() {
            continue;
        }
        let (lower, upper) = sides(draw, &activity(&coefs, &x));
        rows.push(row(rows.len(), lower, upper, coefs));
    }
    let sense = draw.pick(&[Sense::Min, Sense::Max]);
    Case::certify("twin-columns", instance(sense, q(0), cols, rows), Certificates { point: Some(x), ..Certificates::default() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transform::{scramble, Mapped, TRANSFORMS};
    use hegel::{Database, Hegel, Settings};
    use mt_kernel::audit::{audit, Tier};
    use mt_kernel::mps;

    fn any_case(draw: &Draw) -> Case {
        let (name, family) = draw.pick(&FAMILIES);
        family(draw).unwrap_or_else(|error| panic!("{name}: {error}"))
    }

    /// The draws of the first case of a Hegel run of `seed`, moved by `moved` or as they are.
    fn opening(seed: u64, moved: Option<u64>) -> Vec<i64> {
        let mut cases = Vec::new();
        // A run of one case alone does not open the way every longer run does.
        let settings = Settings::new().test_cases(2).seed(Some(seed)).database(Database::Disabled);
        let test = |tc: TestCase| {
            let draw = moved.map_or_else(|| Draw::sized(&tc, 2), |by| Draw::seeded(&tc, 2, by));
            let mut drawn: Vec<i64> = (0..6).map(|_| draw.int(-500_000, 500_000)).collect();
            drawn.extend([i64::from(draw.flag()), draw.count(1, 50) as i64, draw.pick(&[10, 20, 30, 40, 50, 60, 70])]);
            cases.push(drawn);
        };
        Hegel::new(test).settings(settings).run();
        cases.swap_remove(0)
    }

    #[test]
    fn a_seeded_case_follows_its_seed_where_hegel_gives_every_seed_the_same() {
        // What a benchmark must not time: the first case of a run, which no seed changes.
        assert_eq!(opening(1, None), opening(2, None));
        // Six draws from a million values: two seeds agreeing on one would already be news.
        let agreed = opening(1, Some(7)).iter().zip(opening(1, Some(8))).take(6).filter(|(one, other)| *one == other).count();
        assert_eq!(agreed, 0);
        assert_eq!(opening(1, Some(7)), opening(2, Some(7)));
    }

    #[hegel::test(test_cases = 300)]
    fn a_seeded_draw_stays_in_its_range(tc: TestCase) {
        let plain = Draw::sized(&tc, 1);
        let (low, by) = (plain.int(-1000, 1000), plain.int(0, i64::MAX) as u64);
        let high = low + plain.int(0, 40);
        let draw = Draw::seeded(&tc, 3, by);
        let (value, count) = (draw.int(low, high), draw.count(2, 5));
        assert!((low..=high).contains(&value) && (2..=15).contains(&count));
    }

    #[hegel::test(test_cases = 300)]
    fn moving_a_draw_is_walking_around_its_range(tc: TestCase) {
        let draw = Draw::sized(&tc, 1);
        let low = draw.int(-50, 50);
        let high = low + draw.int(0, 30);
        let (start, steps) = (draw.int(low, high), draw.int(0, 200) as u64);
        let mut walked = start;
        for _ in 0..steps {
            walked = if walked == high { low } else { walked + 1 };
        }
        assert_eq!(around(start, low, high, steps), walked);
    }

    #[test]
    fn moving_a_draw_does_not_overflow_on_the_widest_range() {
        // 2^64 - 1 places up a ring of 2^64 values is one place down.
        assert_eq!(around(5, i64::MIN, i64::MAX, u64::MAX), 4);
        assert_eq!(around(i64::MIN, i64::MIN, i64::MAX, u64::MAX), i64::MAX);
        assert_eq!(around(i64::MAX, i64::MIN, i64::MAX, 1), i64::MIN);
        assert_eq!(around(3, 3, 3, u64::MAX), 3);
    }

    #[hegel::test(test_cases = 300)]
    fn every_family_writes_mps_that_reads_back_as_the_same_instance(tc: TestCase) {
        let case = any_case(&Draw::sized(&tc, 3));
        let text = mps::write(&case.instance).unwrap();
        assert_eq!(mps::parse(&text).unwrap(), case.instance);
    }

    #[hegel::test(test_cases = 300)]
    fn every_family_proves_what_it_promises(tc: TestCase) {
        let case = any_case(&Draw::sized(&tc, 3));
        let (lower, upper) = (&case.facts.lower, &case.facts.upper);
        match case.family.as_str() {
            "planted-optimum" | "blocks" | "odd-cycles" => assert!(lower == upper && lower.finite().is_some()),
            "farkas-infeasible" | "cycle-cutoff" => assert_eq!(lower, &Ext::PosInf),
            "planted-ray" => assert_eq!(upper, &Ext::NegInf),
            "planted-witness" | "knapsack" | "big-m" | "set-cover" => assert!(upper.finite().is_some()),
            // A trap may be infeasible, but never unbounded, and it is always settled.
            "tolerance-trap" => assert!(lower == upper && *lower != Ext::NegInf),
            other => panic!("no promise is stated for {other}"),
        }
        assert!(lower <= upper);
    }

    #[hegel::test(test_cases = 300)]
    fn every_extra_family_proves_what_it_promises(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        let (name, family) = draw.pick(&EXTRA_FAMILIES);
        let case = family(&draw).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(case.family, name);
        assert_eq!(mps::parse(&mps::write(&case.instance).unwrap()).unwrap(), case.instance);
        let (lower, upper) = (&case.facts.lower, &case.facts.upper);
        match name {
            "free-ray" => assert_eq!(upper, &Ext::NegInf),
            "free-optimum" => assert!(lower == upper && lower.finite().is_some()),
            // Planted points: feasible and settled by enumeration.
            "decimal-bounds" | "strengthen" | "doubleton" | "twin-columns" => assert!(lower == upper && lower.finite().is_some()),
            // May be infeasible, never unbounded, always settled.
            "near-miss" | "clique-packing" => assert!(lower == upper && *lower != Ext::NegInf),
            // Large covers are not enumerated, as in set-cover.
            "scaled-grid" => assert!(upper.finite().is_some()),
            other => panic!("no promise is stated for {other}"),
        }
    }

    #[hegel::test(test_cases = 30)]
    fn cutoff_breaks_only_integer_feasibility(tc: TestCase) {
        let case = cycle_cutoff(&Draw::sized(&tc, 1)).unwrap();
        assert_eq!(case.facts.lower, Ext::PosInf);
        let mut lp = case.instance;
        for col in &mut lp.cols {
            col.integer = false;
        }
        assert_eq!(audit(&lp, &vec![ratio(1, 2); 10]).tier, Tier::Exact);
    }

    #[hegel::test(test_cases = 60)]
    fn lp_families_are_continuous_and_proven(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        for (name, family) in LP_FAMILIES {
            let case = family(&draw).unwrap();
            assert_eq!(case.family, name);
            assert!(case.instance.cols.iter().all(|c| !c.integer));
            assert_eq!(case.facts.lower, case.facts.upper);
            match name {
                "lp-ray" => assert_eq!(case.facts.upper, Ext::NegInf),
                "lp-infeasible" => assert_eq!(case.facts.lower, Ext::PosInf),
                _ => assert!(case.facts.upper.finite().is_some()),
            }
        }
    }

    #[hegel::test(test_cases = 30)]
    fn odd_cycles_leave_a_gap_even_with_the_cross_edges(tc: TestCase) {
        let case = odd_cycles(&Draw::sized(&tc, 5)).unwrap();
        let mut lp = case.instance;
        let n = lp.cols.len() as i64;
        assert_eq!(case.facts.lower, fin(q(-2 * (n / 5))));
        for col in &mut lp.cols {
            col.integer = false;
        }
        let half = audit(&lp, &vec![ratio(1, 2); n as usize]);
        assert_eq!(half.tier, Tier::Exact);
        assert_eq!(half.objective, ratio(n, 2));
    }

    #[hegel::test(test_cases = 300)]
    fn transforms_keep_every_proven_fact(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        let case = any_case(&draw);
        let proven = case.certificates.facts(&case.instance).unwrap();
        let mut mapped = Mapped::identity(case.instance.clone());
        for (_, transform) in TRANSFORMS {
            if draw.flag() {
                mapped = transform(mapped, &draw);
            }
        }
        mapped = scramble(mapped, &draw);
        mapped.instance.validate().unwrap();
        assert_eq!(mapped.push(&case.certificates).facts(&mapped.instance).unwrap(), proven);
    }

    /// A point that misses a row by a trap's margin is never accepted in silence: it is
    /// rejected unless the row's own terms are so large that 1e-6 of them covers the
    /// miss, and then it is still reported as a numerical finding.
    #[hegel::test(test_cases = 300)]
    fn a_point_that_misses_a_row_by_a_trap_margin_is_never_accepted_in_silence(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        let case = planted_witness(&draw).unwrap();
        let Some(point) = &case.certificates.point else {
            panic!("a planted witness has a point");
        };
        assert_eq!(audit(&case.instance, point).tier, Tier::Exact);
        let rows = &case.instance.rows;
        tc.assume(!rows.is_empty());
        let mut instance = case.instance.clone();
        let row = &mut instance.rows[draw.int(0, rows.len() as i64 - 1) as usize];
        let margin = draw.pick(&[ratio(1, 10_000), ratio(1, 5_000), ratio(1, 2_000)]);
        // Move the row's sides so that the point is outside by exactly the margin.
        let side = activity(&row.coefs, point) + &margin;
        let size = |value: &Q| if *value < q(0) { -value } else { value.clone() };
        let largest = row.coefs.iter().map(|(col, coef)| size(&(coef * &point[*col]))).fold(q(1).max(size(&side)), Q::max);
        (row.lower, row.upper) = (fin(side), Ext::PosInf);
        let audit = audit(&instance, point);
        assert_eq!(audit.violation, margin);
        let covered = margin <= ratio(1, 1_000_000) * largest;
        assert_eq!(audit.tier, if covered { Tier::Soft } else { Tier::Hard });
    }
}
