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
use mt_kernel::num::{approx, from_f64, q, ratio, Ext, Q};
use num_traits::{Signed, Zero};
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

pub const FAMILIES: [(&str, Family); 12] = [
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
    ("cumulative", cumulative),
];

pub const LP_FAMILIES: [(&str, Family); 4] = [
    ("lp-optimum", planted_optimum::<true>),
    ("lp-infeasible", farkas_infeasible::<true>),
    ("lp-ray", planted_ray::<true>),
    ("lp-flow", lp_flow),
];

/// Families that a battery gets only by naming them. `fine-scales` finds presolve faults
/// that upstream and the fork both have, so every gate would fail until they are fixed.
/// `repeated-blocks` keeps its symmetry only without the transforms that treat columns or
/// rows apart, which the gates need for every other family.
/// `one-machine` is hard at a dozen jobs: drawn with the rest, it left `gate` a sixth of its cases.
/// `tours` is for the subtour rows of the root, and as hard.
/// `variable-bounds` is for one presolve rule; drawn with the rest it would move every seed of every gate.
/// `multi-knapsack` branches, and is for the tree batteries: the others keep their mix.
/// `kinds-in-bins` has classes of like columns, which those transforms take apart too.
/// `wide-range`, `widest-range`, `near-multiple`, `tiny-term`, `probed-link`, `long-chain` and
/// `product-chain` are for `extremes`, and `stray-entries` is for `strays`: upstream fails on some of their cases too, and a battery with `regressions` holds a
/// fork to the rest.
pub const NAMED_FAMILIES: [(&str, Family); 17] = [
    ("fine-scales", fine_scales),
    ("tolerance-edge", tolerance_edge),
    ("close-costs", close_costs),
    ("repeated-blocks", repeated_blocks),
    ("one-machine", one_machine),
    ("tours", tours),
    ("variable-bounds", variable_bounds),
    ("multi-knapsack", multi_knapsack),
    ("kinds-in-bins", kinds_in_bins),
    ("wide-range", wide_range::<false>),
    ("widest-range", wide_range::<true>),
    ("near-multiple", near_multiple),
    ("tiny-term", tiny_term),
    ("probed-link", probed_link),
    ("long-chain", long_chain),
    ("product-chain", product_chain),
    ("stray-entries", stray_entries),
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
    let mut planted = Planted { cols: Vec::new(), x: Vec::new(), limits: Vec::new() };
    for index in 0..count {
        // 0 continuous, 1 integer, 2 binary.
        let kind = if continuous { 0 } else { draw.int(0, 2) };
        let (low, high, value) = if kind == 2 {
            (fin(q(0)), fin(q(1)), q(draw.int(0, 1)))
        } else {
            let has_low = finite || draw.int(0, 3) < 3;
            let has_high = finite || draw.int(0, 3) < 3;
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
    let planted = columns(draw, draw.count(1, 8), false, LP);
    let rows = satisfied_rows(draw, draw.count(0, 6), &planted.x);
    priced(draw, if LP { "lp-optimum" } else { "planted-optimum" }, planted, rows, || q(1))
}

/// Costs under which the planted point is optimal, and the proof. Each multiplier and
/// reduced cost is a small whole number of `unit()`.
fn priced(draw: &Draw, family: &str, planted: Planted, rows: Vec<Row>, unit: impl Fn() -> Q) -> Result<Case, String> {
    priced_by(draw, family, planted, rows, unit, |_| true)
}

/// The same with a multiplier only for the rows that `counts` takes.
fn priced_by(
    draw: &Draw,
    family: &str,
    mut planted: Planted,
    rows: Vec<Row>,
    unit: impl Fn() -> Q,
    counts: impl Fn(&Row) -> bool,
) -> Result<Case, String> {
    // A multiplier may be non-zero only on a tight side, with that side's sign.
    let signed = |at_low: bool, at_high: bool| match (at_low, at_high) {
        (true, true) => q(draw.int(-5, 5)) * unit(),
        (true, false) => q(draw.int(0, 5)) * unit(),
        (false, true) => q(-draw.int(0, 5)) * unit(),
        (false, false) => q(0),
    };
    let mut dual = Vec::new();
    for row in &rows {
        let value = fin(activity(&row.coefs, &planted.x));
        dual.push(if counts(row) { signed(row.lower == value, row.upper == value) } else { q(0) });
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

/// `digit * 2^-power`, or `digit * 2^power` from a negative power.
fn dyadic(digit: i64, power: i64) -> Q {
    let size = 1i64 << power.unsigned_abs();
    if power < 0 {
        q(digit * size)
    } else {
        ratio(digit, size)
    }
}

/// Whether a double holds every number of the instance exactly.
fn exact_in_doubles(instance: &Instance) -> bool {
    let exact = |value: &Q| from_f64(approx(value)).as_ref() == Some(value);
    let side = |bound: &Ext| bound.finite().is_none_or(exact);
    exact(&instance.offset)
        && instance.cols.iter().all(|col| exact(&col.cost) && side(&col.lower) && side(&col.upper))
        && instance.rows.iter().all(|row| side(&row.lower) && side(&row.upper) && row.coefs.iter().all(|(_, coef)| exact(coef)))
}

/// A planted optimum whose numbers are far apart, for what presolve calls equal to zero
/// or tight: columns with ranges from 2^-17 to 9 * 2^17 (8e-6 to 1.2e6), points 2^-30 to
/// 9 * 2^-20 (1e-9 to 9e-6) inside a bound or from the most a row can reach, coefficients
/// of 1 to 9 * 2^17 in one row, and multipliers from 2^-37 (7e-12) to 5. An error below a
/// tolerance in one place is then far above it in another.
///
/// A double holds every number, so a solver gets the instance that is proven. A decimal
/// such as 5000000.0005 is off by 1e-10 in a double, and a coefficient of 1e7 elsewhere
/// makes that an instance with no feasible point. A case with a number that no double
/// holds is drawn again.
fn fine_scales(draw: &Draw) -> Result<Case, String> {
    loop {
        let case = far_apart(draw)?;
        if exact_in_doubles(&case.instance) {
            return Ok(case);
        }
    }
}

fn far_apart(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(2, 8);
    let hair = || dyadic(draw.int(1, 9), draw.int(20, 30));
    let mut planted = Planted { cols: Vec::new(), x: Vec::new(), limits: Vec::new() };
    let mut wide = Vec::new();
    for index in 0..count {
        // 0 binary, 1 integer, 2 an ordinary range, 3 a wide one, 4 a narrow one.
        let kind = draw.int(0, 4);
        let high = match kind {
            0 => q(1),
            1 | 2 => q(draw.int(1, 5)),
            3 => dyadic(draw.int(1, 9), -draw.int(7, 17)),
            _ => dyadic(draw.int(1, 9), draw.int(7, 17)),
        };
        let integer = kind < 2;
        // 0 at the lower bound, 1 at the upper, 2 and 3 a hair inside them, 4 half way.
        let value = match draw.int(0, if integer { 1 } else { 4 }) {
            0 => q(0),
            1 => high.clone(),
            2 => hair().min(high.clone()),
            3 => (&high - hair()).max(q(0)),
            _ => &high / q(2),
        };
        let upper = if kind == 3 && draw.int(0, 3) == 3 { Ext::PosInf } else { fin(high) };
        planted.cols.push(Col { name: format!("x{index}"), lower: fin(q(0)), upper: upper.clone(), integer, cost: q(0) });
        planted.limits.push((fin(q(0)), upper));
        planted.x.push(value);
        wide.push(kind == 3);
    }
    let rarity = (count as i64 / 3).max(2);
    let mut rows = Vec::new();
    for index in 0..draw.count(1, 6) {
        // An outward row grows toward the bound each column is near, so that the point
        // is a hair from the most the row can reach. The rest take any sign.
        let outward = draw.flag();
        let mut coefs = Vec::new();
        for col in 0..count {
            if draw.int(1, rarity) < rarity {
                continue;
            }
            let power = if wide[col] { 0 } else { draw.pick(&[0, 0, 0, 3, 7, 10, 13, 17]) };
            let coef = dyadic(draw.int(1, 9), -power);
            let down = if outward {
                planted.limits[col].1.finite().is_none_or(|high| &planted.x[col] * q(2) < *high)
            } else {
                draw.flag()
            };
            coefs.push((col, if down { -coef } else { coef }));
        }
        let value = activity(&coefs, &planted.x);
        let slack = match draw.int(0, 3) {
            0 | 1 => q(0),
            2 => hair(),
            _ => ratio(draw.int(1, 6), 2),
        };
        let (lower, upper) = match draw.int(0, if outward { 1 } else { 3 }) {
            0 | 1 => (fin(value - slack), Ext::PosInf),
            2 => (Ext::NegInf, fin(value + slack)),
            _ => (fin(value.clone()), fin(value)),
        };
        rows.push(row(index, lower, upper, coefs));
    }
    // One scale for the prices of a case: a tiny cost shows only where no large one hides it.
    let finest = draw.int(0, 27);
    priced(draw, "fine-scales", planted, rows, || dyadic(1, finest + draw.int(0, 10)))
}

/// One block of columns, repeated under one or two rows that all copies share. Any order
/// of the copies is the same solution, which is what a solver's symmetry code works on:
/// one that drops a solution without keeping another order of it loses the optimum.
///
/// A copy is a knapsack of binaries, or of binaries and general integers that may be
/// overfilled a little at a price, which a continuous column pays. The shared rows see only
/// how much the copies use together, so a dynamic program over the copies finds the
/// optimum. Its point convicts a solver that calls anything worse optimal. That nothing is
/// better is not proven to the kernel.
///
/// The last item may have a row that lets at most one copy leave it out, and then a shared
/// row has room for it in all copies or in all but one. HiGHS 1.16.1 orders the copies by
/// that item one way while it is all that was branched on, and the other way after.
///
/// Weights up to 60 and profits near a multiple of them are there to outlast the cuts at
/// the root: a solver that finishes there never uses its symmetry.
fn repeated_blocks(draw: &Draw) -> Result<Case, String> {
    let copies = draw.int(3, 6);
    let general = draw.pick(&[0, 1, 2, 2]);
    let mixed = general > 0;
    let mut highs: Vec<i64> = (0..general).map(|_| draw.int(2, 3)).collect();
    highs.extend((0..draw.int(3, if mixed { 5 } else { 7 })).map(|_| 1));
    let last = highs.len() - 1;
    let in_most = !mixed || draw.flag();
    let weights: Vec<i64> = highs.iter().map(|_| draw.int(2, 60)).collect();
    let margin = draw.int(1, 3);
    let mut profits: Vec<i64> = weights.iter().map(|weight| (weight * margin + draw.int(-9, 9)).max(1)).collect();
    let total = |per_unit: &[i64], values: &[i64]| per_unit.iter().zip(values).map(|(one, value)| one * value).sum::<i64>();
    let mut full = total(&weights, &highs);
    if in_most {
        profits[last] = draw.int(10, 60) * margin;
        full -= weights[last];
    }
    let capacity = draw.int(full / 3 + 1, full * 2 / 3 + 1) + if in_most { weights[last] } else { 0 };
    let (most_over, price) = if mixed { (draw.int(1, 3), draw.int(1, 6)) } else { (0, 0) };
    let mut shared = Vec::new();
    for index in 0..draw.int(1, 2) {
        let mut uses: Vec<i64> = highs.iter().map(|_| draw.int(0, 6)).collect();
        let mut limit = 0;
        if in_most {
            uses[last] = if index == 0 { draw.int(10, 30) } else { 0 };
            limit = uses[last] * (copies - 1) + draw.int(0, uses[last]);
        }
        let rest = total(&uses, &highs) - if in_most { uses[last] } else { 0 };
        limit += rest * copies * draw.int(2, 7) / 10;
        shared.push(Shared { uses, each: 0, limit });
    }
    if in_most {
        // A copy uses one unit unless it has the item.
        let uses = (0..highs.len()).map(|item| if item == last { -1 } else { 0 }).collect();
        shared.push(Shared { uses, each: 1, limit: 1 });
    }

    let worth = |values: &[i64]| {
        let over = (total(&weights, values) - capacity).max(0);
        (over <= most_over).then(|| total(&profits, values) - price * over)
    };
    let best = best_copies(copies, &highs, &shared, worth).ok_or("no copies fit the shared rows")?;
    let (mut cols, mut rows, mut point) = (Vec::new(), Vec::new(), Vec::new());
    for (copy, values) in best.iter().enumerate() {
        let first = cols.len();
        for (high, profit) in highs.iter().zip(&profits) {
            let name = format!("x{}", cols.len());
            cols.push(Col { name, lower: fin(q(0)), upper: fin(q(*high)), integer: true, cost: q(*profit) });
        }
        point.extend(values.iter().map(|value| q(*value)));
        let mut coefs: Vec<(usize, Q)> = weights.iter().enumerate().map(|(item, weight)| (first + item, q(*weight))).collect();
        if mixed {
            let name = format!("x{}", cols.len());
            coefs.push((cols.len(), q(-1)));
            cols.push(Col { name, lower: fin(q(0)), upper: fin(q(most_over)), integer: false, cost: q(-price) });
            point.push(q((total(&weights, values) - capacity).max(0)));
        }
        rows.push(row(copy, Ext::NegInf, fin(q(capacity)), coefs));
    }
    let width = cols.len() / best.len();
    for Shared { uses, each, limit } in &shared {
        let coef = |col: usize| uses.get(col % width).filter(|usage| **usage != 0).map(|usage| (col, q(*usage)));
        rows.push(row(rows.len(), Ext::NegInf, fin(q(limit - each * copies)), (0..cols.len()).filter_map(coef).collect()));
    }
    let instance = instance(Sense::Max, q(0), cols, rows);
    Case::certify("repeated-blocks", instance, Certificates { point: Some(point), ..Certificates::default() })
}

/// A row over all copies: a copy uses `each` and `uses` per unit of its columns, never less
/// than nothing, and all copies together at most `limit`.
struct Shared {
    uses: Vec<i64>,
    each: i64,
    limit: i64,
}

impl Shared {
    fn used(&self, values: &[i64]) -> usize {
        let used = self.each + self.uses.iter().zip(values).map(|(one, value)| one * value).sum::<i64>();
        usize::try_from(used).expect("a copy uses less than nothing")
    }
}

/// The integer values of each copy in a best solution, if there is one. `worth` is what a
/// copy earns with these values, or nothing if it cannot take them.
fn best_copies(copies: i64, highs: &[i64], shared: &[Shared], worth: impl Fn(&[i64]) -> Option<i64>) -> Option<Vec<Vec<i64>>> {
    // A state is what every shared row has used so far, as one number in mixed radix.
    let mut strides = vec![1];
    for row in shared {
        strides.push(strides[strides.len() - 1] * (row.limit as usize + 1));
    }
    let states = strides[shared.len()];
    let mut choices = Vec::new();
    for code in 0..highs.iter().map(|high| high + 1).product::<i64>() {
        let mut rest = code;
        let mut values = Vec::new();
        for high in highs {
            values.push(rest % (high + 1));
            rest /= high + 1;
        }
        if let Some(earned) = worth(&values) {
            let used: Vec<usize> = shared.iter().map(|row| row.used(&values)).collect();
            let step: usize = used.iter().zip(&strides).map(|(used, stride)| used * stride).sum();
            choices.push((values, earned, used, step));
        }
    }
    let mut best = vec![None; states];
    best[0] = Some(0);
    let mut chosen = Vec::new();
    for _ in 0..copies {
        let mut next = vec![None; states];
        let mut choice_at = vec![0; states];
        for state in 0..states {
            let Some(so_far) = best[state] else {
                continue;
            };
            let left = |(row, stride): (&Shared, &usize)| row.limit as usize - state / stride % (row.limit as usize + 1);
            let left: Vec<usize> = shared.iter().zip(&strides).map(left).collect();
            for (index, (_, earned, used, step)) in choices.iter().enumerate() {
                if used.iter().zip(&left).all(|(used, left)| used <= left) && Some(so_far + earned) > next[state + step] {
                    next[state + step] = Some(so_far + earned);
                    choice_at[state + step] = index;
                }
            }
        }
        best = next;
        chosen.push(choice_at);
    }
    let mut state = (0..states).filter(|state| best[*state].is_some()).max_by_key(|state| best[*state])?;
    let mut values = Vec::new();
    for choice_at in chosen.iter().rev() {
        let (picked, _, _, step) = &choices[choice_at[state]];
        values.push(picked.clone());
        state -= step;
    }
    Some(values)
}

/// Items of a few kinds go into bins that cost something to open. The items of a kind are
/// alike, so in each bin only their number matters, and a presolve that merges like columns
/// into their sum has one integer column for each kind and bin. One that merges too much, or
/// does not split the sum back into whole items, gives a wrong answer.
///
/// Now and then two items may not share a bin, which sets them apart from their kinds, and
/// now and then two bins are alike: then columns of two bins look alike as well, and their
/// sum would forget which bin is full.
///
/// A dynamic program over the bins finds the optimum from the numbers of items that are left.
/// Its point convicts a solver that calls anything worse optimal. That nothing is better is
/// not proven to the kernel.
fn kinds_in_bins(draw: &Draw) -> Result<Case, String> {
    let (kinds, count) = (draw.int(1, 5), draw.int(3, 8) as usize);
    let mut sizes: Vec<i64> = (0..kinds).map(|_| draw.int(20, 60)).collect();
    let mut numbers: Vec<i64> = sizes.iter().map(|_| draw.count(2, 2) as i64).collect();
    let total: i64 = sizes.iter().zip(&numbers).map(|(size, number)| size * number).sum();
    let mut bins: Vec<Bin> = Vec::new();
    for index in 0..count {
        let bin = Bin {
            opening: draw.int(100, 400),
            capacity: total * draw.int(110, 170) / (100 * count as i64),
            costs: sizes.iter().map(|_| draw.int(5, 60)).collect(),
        };
        let like_last = index > 0 && draw.int(0, 7) == 7;
        bins.push(if like_last { bins[index - 1].clone() } else { bin });
    }
    // The two items that may not share a bin are kinds of their own from here on.
    let apart = draw.int(0, 3) == 3;
    for _ in 0..if apart { 2 } else { 0 } {
        let kind = draw.int(0, kinds - 1) as usize;
        numbers[kind] -= 1;
        numbers.push(1);
        sizes.push(sizes[kind]);
        for bin in &mut bins {
            bin.costs.push(bin.costs[kind]);
        }
    }
    let packed = loop {
        match best_packing(&sizes, &numbers, &bins, apart) {
            Some(packed) => break packed,
            None => bins.iter_mut().for_each(|bin| bin.capacity += 1 + bin.capacity / 20),
        }
    };

    let kind_of: Vec<usize> = numbers.iter().enumerate().flat_map(|(kind, number)| vec![kind; *number as usize]).collect();
    let (mut cols, mut rows, mut point) = (Vec::new(), Vec::new(), Vec::new());
    let mut binary = |cost: i64, value: bool| {
        cols.push(Col { name: format!("x{}", cols.len()), lower: fin(q(0)), upper: fin(q(1)), integer: true, cost: q(cost) });
        point.push(q(i64::from(value)));
        cols.len() - 1
    };
    let mut placed = vec![Vec::new(); kind_of.len()];
    for (bin, inside) in bins.iter().zip(&packed) {
        let mut coefs = vec![(binary(bin.opening, inside.iter().any(|number| *number > 0)), q(-bin.capacity))];
        let mut left = inside.clone();
        for (item, kind) in kind_of.iter().enumerate() {
            // The first items of a kind that no earlier bin took.
            let taken = left[*kind] > 0 && !placed[item].iter().any(|(_, value)| *value);
            left[*kind] -= i64::from(taken);
            let col = binary(bin.costs[*kind], taken);
            coefs.push((col, q(sizes[*kind])));
            placed[item].push((col, taken));
        }
        if apart {
            let pair = coefs[coefs.len() - 2..].iter().map(|(col, _)| (*col, q(1))).collect();
            rows.push(row(rows.len(), Ext::NegInf, fin(q(1)), pair));
        }
        rows.push(row(rows.len(), Ext::NegInf, fin(q(0)), coefs));
    }
    for places in &placed {
        rows.push(row(rows.len(), fin(q(1)), fin(q(1)), places.iter().map(|(col, _)| (*col, q(1))).collect()));
    }
    let instance = instance(Sense::Min, q(0), cols, rows);
    Case::certify("kinds-in-bins", instance, Certificates { point: Some(point), ..Certificates::default() })
}

#[derive(Clone)]
struct Bin {
    opening: i64,
    capacity: i64,
    /// What an item of each kind costs in this bin.
    costs: Vec<i64>,
}

/// How many items of each kind every bin takes in a cheapest packing, if there is one. With
/// `apart` no bin takes both of the last two kinds.
fn best_packing(sizes: &[i64], numbers: &[i64], bins: &[Bin], apart: bool) -> Option<Vec<Vec<i64>>> {
    // A state is how many items of each kind are placed, as one number in mixed radix.
    let mut strides = vec![1];
    for number in numbers {
        strides.push(strides[strides.len() - 1] * (*number as usize + 1));
    }
    let states = strides[numbers.len()];
    let digits = |state: usize| -> Vec<i64> {
        numbers.iter().zip(&strides).map(|(number, stride)| (state / stride) as i64 % (number + 1)).collect()
    };
    let total = |per_item: &[i64], inside: &[i64]| per_item.iter().zip(inside).map(|(one, number)| one * number).sum::<i64>();
    let all: Vec<Vec<i64>> = (0..states).map(digits).collect();
    let mut best = vec![None; states];
    best[0] = Some(0);
    let mut chosen = Vec::new();
    for bin in bins {
        let fits = |inside: &[i64]| total(sizes, inside) <= bin.capacity && !(apart && inside.ends_with(&[1, 1]));
        let choices: Vec<(usize, i64)> = (1..states)
            .filter(|choice| fits(&all[*choice]))
            .map(|choice| (choice, bin.opening + total(&bin.costs, &all[choice])))
            .collect();
        // A bin that stays shut changes nothing.
        let mut next = best.clone();
        let mut choice_at = vec![0; states];
        for state in 0..states {
            let Some(so_far) = best[state] else {
                continue;
            };
            for (choice, cost) in &choices {
                let after = state + choice;
                if after >= states {
                    break;
                }
                let room =
                    all[state].iter().zip(&all[*choice]).zip(numbers).all(|((placed, more), number)| placed + more <= *number);
                if room && next[after].is_none_or(|known| so_far + cost < known) {
                    next[after] = Some(so_far + cost);
                    choice_at[after] = *choice;
                }
            }
        }
        best = next;
        chosen.push(choice_at);
    }
    let mut state = states - 1;
    best[state]?;
    let mut packed = Vec::new();
    for choice_at in chosen.iter().rev() {
        packed.push(all[choice_at[state]].clone());
        state -= choice_at[state];
    }
    packed.reverse();
    Some(packed)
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
    let count = draw.count(1, 6);
    let mut planted = columns(draw, count, false, LP);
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
    Case::certify(if LP { "lp-ray" } else { "planted-ray" }, instance, certificates)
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

/// Binary columns under several knapsack rows that each hold about half of their weights.
/// A single row falls to cover cuts and presolve; several at once leave a gap that only
/// branching closes, with presolve or without. Every column is an integer, so the point
/// of any run is exact and proves a worse "optimal" of another run wrong.
fn multi_knapsack(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(1, 2);
    let cols = (0..count)
        .map(|index| Col {
            name: format!("x{index}"),
            lower: fin(q(0)),
            upper: fin(q(1)),
            integer: true,
            cost: q(draw.int(10, 60)),
        })
        .collect();
    let rows = (0..draw.int(1, 6) as usize)
        .map(|index| {
            let weights: Vec<i64> = (0..count).map(|_| draw.int(5, 60)).collect();
            let capacity = weights.iter().sum::<i64>() * draw.int(40, 60) / 100;
            row(index, Ext::NegInf, fin(q(capacity)), weights.into_iter().map(q).enumerate().collect())
        })
        .collect();
    let nothing = vec![Q::zero(); count];
    let instance = instance(Sense::Max, q(0), cols, rows);
    Case::certify("multi-knapsack", instance, Certificates { point: Some(nothing), ..Certificates::default() })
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

/// Scheduling over periods with cumulative columns: `x[i,t]` says how much of item `i` is
/// done by period `t`, and a period's capacity row is on the differences,
/// `sum a_i (x[i,t] - x[i,t-1]) <= u_t`. Only the sum of the rows up to a period is a
/// knapsack on that period. Each site has its own capacities and is solved by enumeration;
/// the capacities that all sites share are drawn so that the sites' best points meet them,
/// some with nothing to spare, so the optimum is proven however many sites there are.
fn cumulative(draw: &Draw) -> Result<Case, String> {
    // More than 20 sites, or large ones, would cost the gates their cases: a site has 64
    // points, or 256 or 512 at times, and seldom more than 64 where there are many sites.
    let sites = draw.int(1, draw.size.min(20)) as usize + draw.int(0, 1) as usize;
    let rare = if sites > 2 { 7 } else { 2 };
    let periods = if draw.int(0, rare) == rare { 3 } else { 2 };
    // One row a period, on the items given by their weight and their column of the first period.
    let capacity_rows = |first: usize, items: &[(Q, usize)], sides: &[Q]| -> Vec<Row> {
        let entries = |t: usize| {
            let done = items.iter().map(move |(weight, col)| (col + t, weight.clone()));
            let before = items.iter().filter(move |_| t > 0).map(move |(weight, col)| (col + t - 1, -weight));
            let mut coefs: Vec<(usize, Q)> = done.chain(before).collect();
            coefs.sort_by_key(|(col, _)| *col);
            coefs
        };
        sides.iter().enumerate().map(|(t, side)| row(first + t, Ext::NegInf, fin(side.clone()), entries(t))).collect()
    };
    let (mut cols, mut rows, mut best): (Vec<Col>, Vec<Row>, Vec<Q>) = Default::default();
    for _ in 0..sites {
        let first = cols.len();
        let count = if periods == 2 && draw.int(0, rare) == rare { 4 } else { 3 };
        // Tenths have no exact double, so neither have the sums of the capacities.
        let unit = draw.pick(&[q(1), ratio(1, 10)]);
        let weights: Vec<i64> = (0..count).map(|_| draw.int(1, 20)).collect();
        let items: Vec<(Q, usize)> = weights.iter().enumerate().map(|(i, weight)| (q(*weight) * &unit, i * periods)).collect();
        let mut part: Vec<Col> = Vec::new();
        for index in 0..count * periods {
            let cost = q(draw.int(-5, 20));
            part.push(Col { name: format!("x{}", first + index), lower: fin(q(0)), upper: fin(q(1)), integer: true, cost });
        }
        let total: i64 = weights.iter().sum();
        let sides: Vec<Q> = (0..periods).map(|_| q(draw.int(0, total)) * &unit).collect();
        let mut part_rows = capacity_rows(rows.len(), &items, &sides);
        // One entry that does not cancel, so that the sum of the rows is no knapsack.
        if draw.int(0, 3) == 3 {
            let t = draw.int(1, periods as i64 - 1) as usize;
            let undone = draw.int(0, count as i64 - 1) as usize * periods + t - 1;
            let more = q(draw.pick(&[-1, 1, 10])) * &unit;
            // A weight of 1 less 1 would leave a zero entry.
            part_rows[t]
                .coefs
                .iter_mut()
                .filter(|(col, coef)| *col == undone && *coef != -&more)
                .for_each(|(_, coef)| *coef += &more);
        }
        // Without these an item can be undone, which gives its weight back.
        if draw.flag() {
            for (_, col) in &items {
                for t in 1..periods {
                    let coefs = vec![(col + t - 1, q(1)), (col + t, q(-1))];
                    part_rows.push(row(rows.len() + part_rows.len(), Ext::NegInf, fin(q(0)), coefs));
                }
            }
        }
        // An item may need the one before it.
        for index in 1..count {
            if draw.int(0, 2) == 2 {
                for t in 0..periods {
                    let coefs = vec![((index - 1) * periods + t, q(-1)), (index * periods + t, q(1))];
                    part_rows.push(row(rows.len() + part_rows.len(), Ext::NegInf, fin(q(0)), coefs));
                }
            }
        }
        let alone = instance(Sense::Max, q(0), part.clone(), part_rows.clone());
        let Some(Enumerated::Optimal { point, .. }) = enumerate(&alone, BLOCK_LIMIT) else {
            return Err("a site has no optimum that enumeration finds".into());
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
    for _ in 0..draw.int(0, 2) {
        let items: Vec<(Q, usize)> = (0..cols.len()).step_by(periods).map(|col| (q(draw.int(1, 20)), col)).collect();
        let level = |t: usize| items.iter().map(|(weight, col)| weight * &best[col + t]).sum::<Q>();
        let sides: Vec<Q> =
            (0..periods).map(|t| level(t) - if t > 0 { level(t - 1) } else { q(0) } + q(draw.pick(&[0, 0, 1, 10]))).collect();
        rows.extend(capacity_rows(rows.len(), &items, &sides));
        relaxed.resize(rows.len(), true);
    }
    let certificates = Certificates { point: Some(best), relaxed: Some(relaxed), ..Certificates::default() };
    let case = Case::certify("cumulative", instance(Sense::Max, q(0), cols, rows), certificates)?;
    if case.facts.lower != case.facts.upper {
        return Err("the sites do not prove their optimum".into());
    }
    Ok(case)
}

/// Columns that a binary switches between two values, as in `x <= y`. The objective and the
/// demand row want such a column high, and only its link blocks it: with the binary one way
/// the link has room for all of the range, and the other way for none. So some best point has
/// `x = low + (high - low) y`, and presolve may put that in the place of `x`. A link closes
/// with the binary at zero, or at one as in `x + y <= 1`, and holds one column or several.
///
/// Half the links miss this by one unit, and a row on the columns of a block may block them
/// too. Substituting there is wrong.
///
/// A block is solved by enumeration. The rows between blocks hold binaries alone and the best
/// points meet them, so with integer columns the optimum is proven however many blocks there
/// are. In a third of the cases the columns whose best value is an end of their range whatever
/// the binaries are, or a whole number, are continuous. The point is then still optimal, and
/// that nothing is better is left to the search.
fn variable_bounds(draw: &Draw) -> Result<Case, String> {
    let continuous = draw.int(0, 2) == 2;
    let (mut cols, mut rows, mut best): (Vec<Col>, Vec<Row>, Vec<Q>) = Default::default();
    let mut binaries = Vec::new();
    for _ in 0..draw.count(1, 3) {
        let first = cols.len();
        let switches = draw.int(1, 3) as usize;
        let width = draw.int(1, 4) as usize;
        // Whether the links of a switch close with it at one. The switch then earns something.
        let inverted: Vec<bool> = (0..switches).map(|_| draw.int(0, 3) == 3).collect();
        let mut part: Vec<Col> = Vec::new();
        for (index, inverted) in inverted.iter().enumerate() {
            let cost = q(draw.int(0, 30) * if *inverted { 1 } else { -1 });
            part.push(Col { name: format!("x{}", first + index), lower: fin(q(0)), upper: fin(q(1)), integer: true, cost });
        }
        // Each column with its low end, its range and its switch.
        let ends: Vec<(i64, i64, usize)> = (0..width)
            .map(|_| (draw.pick(&[0, 0, 0, -1, 2]), draw.pick(&[1, 1, 1, 2, 3]), draw.int(0, switches as i64 - 1) as usize))
            .collect();
        for (index, (low, range, _)) in ends.iter().enumerate() {
            part.push(Col {
                name: format!("x{}", first + switches + index),
                lower: fin(q(*low)),
                upper: fin(q(low + range)),
                integer: true,
                cost: q(draw.int(0, 9)),
            });
        }
        let blocked = draw.int(0, 3) == 3;
        let mut part_rows: Vec<Row> = Vec::new();
        // A point that every row will allow: the switches open, and a column high if nothing but its link holds it.
        let mut open: Vec<i64> = inverted.iter().map(|inverted| i64::from(!inverted)).collect();
        open.extend(ends.iter().map(|(low, _, _)| *low));
        let mut whole = vec![true; switches + width];
        for (switch, inverted) in inverted.iter().enumerate() {
            let held: Vec<usize> = (0..width).filter(|index| ends[*index].2 == switch).collect();
            let together = draw.flag();
            let links: Vec<Vec<usize>> = if together { vec![held] } else { held.into_iter().map(|one| vec![one]).collect() };
            for link in links.into_iter().filter(|link| !link.is_empty()) {
                // 0 and 1 no miss, 2 too little room with the switch open, 3 a unit too much with it closed.
                let miss = draw.int(0, 3);
                let weights: Vec<i64> = link.iter().map(|_| if together { draw.pick(&[1, 1, 2, 3]) } else { 1 }).collect();
                let of = |end: &dyn Fn(&(i64, i64, usize)) -> i64| -> i64 {
                    link.iter().zip(&weights).map(|(index, weight)| weight * end(&ends[*index])).sum()
                };
                let closed = of(&|(low, _, _)| *low) + i64::from(miss == 3);
                let opened = of(&|(low, range, _)| low + range) + if miss == 2 { -1 } else { draw.pick(&[0, 0, 1, 5]) };
                let (side, step) = if *inverted { (opened, opened - closed) } else { (closed, closed - opened) };
                let mut coefs = vec![(switch, q(step))];
                coefs.extend(link.iter().zip(&weights).map(|(index, weight)| (switches + index, q(*weight))));
                coefs.retain(|(_, coef)| !coef.is_zero());
                part_rows.push(row(rows.len() + part_rows.len(), Ext::NegInf, fin(q(side)), coefs));
                for index in link {
                    if miss < 2 && !blocked {
                        open[switches + index] += ends[index].1;
                    }
                    whole[switches + index] = !continuous || blocked || (together && miss >= 2);
                }
            }
        }
        if blocked {
            let weights: Vec<i64> = ends.iter().map(|_| draw.int(1, 5)).collect();
            let least: i64 = weights.iter().zip(&ends).map(|(weight, (low, _, _))| weight * low).sum();
            let room: i64 = weights.iter().zip(&ends).map(|(weight, (_, range, _))| weight * range).sum();
            let coefs = weights.iter().enumerate().map(|(index, weight)| (switches + index, q(*weight))).collect();
            part_rows.push(row(rows.len() + part_rows.len(), Ext::NegInf, fin(q(least + draw.int(0, room))), coefs));
        }
        if draw.flag() {
            let mut coefs: Vec<(usize, i64)> = (0..switches).map(|index| (index, draw.int(-3, 3))).collect();
            coefs.extend((0..width).map(|index| (switches + index, draw.int(0, 3))));
            coefs.retain(|(_, coef)| *coef != 0);
            let reached: i64 = coefs.iter().map(|(col, coef)| coef * open[*col]).sum();
            let coefs = coefs.into_iter().map(|(col, coef)| (col, q(coef))).collect();
            part_rows.push(row(rows.len() + part_rows.len(), fin(q(reached - draw.int(0, 3))), Ext::PosInf, coefs));
        }
        let alone = instance(Sense::Max, q(0), part.clone(), part_rows.clone());
        let Some(Enumerated::Optimal { point, .. }) = enumerate(&alone, BLOCK_LIMIT) else {
            return Err("a block has no optimum that enumeration finds".into());
        };
        best.extend(point);
        part.iter_mut().zip(whole).for_each(|(col, whole)| col.integer = whole);
        cols.extend(part);
        binaries.extend(first..first + switches);
        for mut row in part_rows {
            for (col, _) in &mut row.coefs {
                *col += first;
            }
            rows.push(row);
        }
    }
    let mut relaxed = vec![false; rows.len()];
    for _ in 0..draw.count(0, 2) {
        let coefs: Vec<(usize, Q)> =
            coefficients(draw, binaries.len()).into_iter().map(|(index, coef)| (binaries[index], coef)).collect();
        let (lower, upper) = sides(draw, &activity(&coefs, &best));
        rows.push(row(rows.len(), lower, upper, coefs));
        relaxed.push(true);
    }
    let whole = cols.iter().all(|col| col.integer);
    let instance = instance(Sense::Max, q(draw.int(-5, 5)), cols, rows);
    let certificates = Certificates { point: Some(best), relaxed: whole.then_some(relaxed), ..Certificates::default() };
    let case = Case::certify("variable-bounds", instance, certificates)?;
    if whole && case.facts.lower != case.facts.upper {
        return Err("the blocks do not prove their optimum".into());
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

/// A job of `one_machine`. Its cost grows with its start: `weight` for each unit, and
/// `late` for each unit it ends after `due`.
struct Job {
    release: i64,
    length: i64,
    place: i64,
    weight: i64,
    late: i64,
    due: i64,
}

impl Job {
    /// The least time from this job's start to that of `next`: its length and the way there.
    fn until(&self, next: &Job) -> i64 {
        self.length + (self.place - next.place).abs()
    }

    fn cost(&self, start: i64) -> i64 {
        self.weight * start + self.late * (start + self.length - self.due).max(0)
    }
}

/// The start times of a schedule of least cost, with `span` for each unit of the last end.
/// It grows schedules job by job and keeps, for each set of jobs done and each last job,
/// those that no other beats in both start and cost. Later starts never cost less, and a
/// way through another job is never shorter, so nothing else needs to be known.
fn best_schedule(jobs: &[Job], span: i64) -> Vec<i64> {
    // A state is the start of its last job, the cost so far, and the job and state before it.
    type State = (i64, i64, usize, usize);
    let count = jobs.len();
    let mut states: Vec<Vec<State>> = vec![Vec::new(); count << count];
    for (index, job) in jobs.iter().enumerate() {
        states[(1 << index) * count + index].push((job.release, job.cost(job.release), index, 0));
    }
    for done in 1..1usize << count {
        for last in (0..count).filter(|last| done >> last & 1 == 1) {
            let mut kept = std::mem::take(&mut states[done * count + last]);
            kept.sort_unstable();
            let mut least = i64::MAX;
            kept.retain(|state| {
                state.1 < least && {
                    least = state.1;
                    true
                }
            });
            for next in (0..count).filter(|next| done >> next & 1 == 0) {
                for (place, state) in kept.iter().enumerate() {
                    let start = jobs[next].release.max(state.0 + jobs[last].until(&jobs[next]));
                    states[(done | 1 << next) * count + next].push((start, state.1 + jobs[next].cost(start), last, place));
                }
            }
            states[done * count + last] = kept;
        }
    }
    let mut done = (1 << count) - 1;
    let ends = (0..count).flat_map(|last| (0..states[done * count + last].len()).map(move |place| (last, place)));
    let total = |&(last, place): &(usize, usize)| {
        let state = &states[done * count + last][place];
        state.1 + span * (state.0 + jobs[last].length)
    };
    let (mut last, mut place) = ends.min_by_key(total).unwrap_or_default();
    let mut starts = vec![0; count];
    while done != 0 {
        let (start, _, before, at) = states[done * count + last][place];
        starts[last] = start;
        done &= !(1 << last);
        (last, place) = (before, at);
    }
    starts
}

/// Jobs with release dates that one machine runs one at a time, each pair ordered by a
/// binary and two big-M rows. The planted point is an optimal schedule, found by dynamic
/// programming. It proves an upper bound only, but that convicts every wrong answer: a
/// worse optimum and a bound above it contradict the point, and a better one has no point.
fn one_machine(draw: &Draw) -> Result<Case, String> {
    let count = (2 * draw.size + draw.int(1, draw.size + 1)).min(13) as usize;
    let grid = draw.pick(&[1, 1, 5]);
    let (setups, tardy, span) = (draw.flag(), draw.flag(), if draw.flag() { draw.int(1, 20) } else { 0 });
    let jobs: Vec<Job> = (0..count)
        .map(|_| {
            let release = draw.int(0, 4 * count as i64) / grid * grid;
            let length = draw.pick(&[1, 1, 1, 1, 1, 1, 1, 0]) * draw.int(1, 20);
            Job {
                release,
                length,
                place: if setups { draw.int(0, 5) } else { 0 },
                weight: draw.int(0, 9),
                late: if tardy { draw.int(1, 9) } else { 0 },
                due: release + length + draw.int(0, 5 * count as i64),
            }
        })
        .collect();
    let starts = best_schedule(&jobs, span);
    // Every schedule without idle time at its end fits in this.
    let horizon = jobs.iter().map(|job| job.release).max().unwrap_or(0) + jobs.iter().map(|job| job.length + 5).sum::<i64>();
    let loose = draw.pick(&[1, 1, 1, 10, 1000]);
    let (mut cols, mut rows, mut x) = (Vec::new(), Vec::new(), Vec::new());
    let column = |index: usize, lower: i64, upper: Ext, integer: bool, cost: i64| Col {
        name: format!("x{index}"),
        lower: fin(q(lower)),
        upper,
        integer,
        cost: q(cost),
    };
    let whole = draw.int(0, 3) == 3;
    for (job, start) in jobs.iter().zip(&starts) {
        cols.push(column(cols.len(), job.release, fin(q(horizon)), whole, job.weight));
        x.push(q(*start));
    }
    for i in 0..count {
        for j in i + 1..count {
            // 1 if i runs before j; `big` is enough to switch the other row off.
            let (order, big) = (cols.len(), horizon * loose + draw.int(0, 9));
            cols.push(column(order, 0, fin(q(1)), true, 0));
            x.push(q(i64::from(starts[i] + jobs[i].until(&jobs[j]) <= starts[j])));
            let (there, back) = (jobs[i].until(&jobs[j]), jobs[j].until(&jobs[i]));
            rows.push(row(rows.len(), fin(q(there - big)), Ext::PosInf, vec![(i, q(-1)), (j, q(1)), (order, q(-big))]));
            rows.push(row(rows.len(), fin(q(back)), Ext::PosInf, vec![(i, q(1)), (j, q(-1)), (order, q(big))]));
        }
    }
    for (index, (job, start)) in jobs.iter().zip(&starts).enumerate().filter(|_| tardy) {
        rows.push(row(rows.len(), fin(q(job.length - job.due)), Ext::PosInf, vec![(index, q(-1)), (cols.len(), q(1))]));
        cols.push(column(cols.len(), 0, Ext::PosInf, false, job.late));
        x.push(q((start + job.length - job.due).max(0)));
    }
    if span > 0 {
        for (index, job) in jobs.iter().enumerate() {
            rows.push(row(rows.len(), fin(q(job.length)), Ext::PosInf, vec![(index, q(-1)), (cols.len(), q(1))]));
        }
        cols.push(column(cols.len(), 0, Ext::PosInf, false, span));
        x.push(q(jobs.iter().zip(&starts).map(|(job, start)| start + job.length).max().unwrap_or(0)));
    }
    let instance = instance(Sense::Min, q(0), cols, rows);
    Case::certify("one-machine", instance, Certificates { point: Some(x), ..Certificates::default() })
}

/// The customers of `tours`, their distances and what a vehicle may do.
struct Fleet {
    vehicles: usize,
    /// Cost and time of the way from one place to the next. Place 0 is the depot.
    cost: Vec<Vec<i64>>,
    time: Vec<Vec<i64>>,
    /// The earliest and latest arrival at each customer; entry 0 is not used.
    window: Vec<(i64, i64)>,
}

impl Fleet {
    /// When a vehicle that reaches `from` at `arrival` can be at `next`, if in time.
    fn reach(&self, from: usize, arrival: i64, next: usize) -> Option<i64> {
        let (open, close) = self.window[next];
        Some(open.max(arrival + self.time[from][next])).filter(|arrival| *arrival <= close)
    }

    /// Routes of least cost that together visit each customer once, at most one a vehicle.
    fn best_routes(&self) -> Option<Vec<Vec<usize>>> {
        // For each set of customers and each last one: arrival, cost and route of the
        // partial routes that no other beats in both arrival and cost.
        type State = (i64, i64, Vec<usize>);
        let count = self.window.len() - 1;
        let sets = 1usize << count;
        let mut states: Vec<Vec<State>> = vec![Vec::new(); sets * count];
        for next in 1..=count {
            if let Some(arrival) = self.reach(0, 0, next) {
                states[(1 << (next - 1)) * count + next - 1].push((arrival, self.cost[0][next], vec![next]));
            }
        }
        let mut route: Vec<Option<(i64, Vec<usize>)>> = vec![None; sets];
        for set in 1..sets {
            for last in (1..=count).filter(|last| set >> (last - 1) & 1 == 1) {
                let mut kept = std::mem::take(&mut states[set * count + last - 1]);
                kept.sort_unstable();
                let mut least = i64::MAX;
                kept.retain(|state| {
                    let better = state.1 < least;
                    least = least.min(state.1);
                    better
                });
                for (arrival, cost, order) in kept {
                    let back = cost + self.cost[last][0];
                    if route[set].as_ref().is_none_or(|best| back < best.0) {
                        route[set] = Some((back, order.clone()));
                    }
                    for next in (1..=count).filter(|next| set >> (next - 1) & 1 == 0) {
                        if let Some(arrival) = self.reach(last, arrival, next) {
                            let order = order.iter().copied().chain([next]).collect();
                            let place = (set | 1 << (next - 1)) * count + next - 1;
                            states[place].push((arrival, cost + self.cost[last][next], order));
                        }
                    }
                }
            }
        }
        // The cheapest way to serve each set with one vehicle more, each time.
        let mut served: Vec<Option<(i64, Vec<usize>)>> = vec![None; sets];
        served[0] = Some((0, Vec::new()));
        for _ in 0..self.vehicles {
            let before = served.clone();
            for set in 1..sets {
                let mut part = set;
                while part != 0 {
                    if let (Some(rest), Some(route)) = (&before[set & !part], &route[part]) {
                        if served[set].as_ref().is_none_or(|best| rest.0 + route.0 < best.0) {
                            let parts = rest.1.iter().copied().chain([part]).collect();
                            served[set] = Some((rest.0 + route.0, parts));
                        }
                    }
                    part = (part - 1) & set;
                }
            }
        }
        let parts = &served[sets - 1].as_ref()?.1;
        parts.iter().map(|part| Some(route[*part].as_ref()?.1.clone())).collect()
    }
}

/// Vehicles that visit customers. The order is kept by times: a big-M row for each arc and
/// vehicle says when the next place is reached (Miller, Tucker and Zemlin). The planted point
/// is an optimal set of routes, found by dynamic programming. As in `one_machine` it proves an
/// upper bound only, and that convicts every wrong answer.
fn tours(draw: &Draw) -> Result<Case, String> {
    let count = (5 + draw.int(0, 2 * draw.size)).min(11) as usize;
    let vehicles = (1 + draw.int(0, draw.size)).min(4) as usize;
    // 0: only the order counts, 1: times without windows, 2: with windows.
    let form = draw.int(0, 2);
    let places: Vec<(i64, i64)> = (0..=count).map(|_| (draw.int(0, 30), draw.int(0, 30))).collect();
    let skew = draw.pick(&[0, 0, 4, 20]);
    let mut cost = vec![vec![0; count + 1]; count + 1];
    let mut time = cost.clone();
    let service: Vec<i64> = (0..=count).map(|_| draw.int(1, 9)).collect();
    for i in 0..=count {
        for j in (0..=count).filter(|j| *j != i) {
            let way = (places[i].0 - places[j].0).abs() + (places[i].1 - places[j].1).abs();
            cost[i][j] = way + if skew > 0 { draw.int(0, skew) } else { 0 };
            time[i][j] = if form == 0 { 1 } else { way + if i > 0 { service[i] } else { 1 } };
        }
    }
    // Routes drawn at random make sure that the windows and the horizon leave some.
    let mut fleet = Fleet { vehicles, cost, time, window: vec![(0, i64::MAX); count + 1] };
    let mut arrival = vec![0; count + 1];
    let mut last = vec![(0, 0); vehicles];
    let mut order: Vec<usize> = (1..=count).collect();
    for index in 0..count {
        order.swap(index, draw.int(index as i64, count as i64 - 1) as usize);
        let (customer, vehicle) = (order[index], draw.int(0, vehicles as i64 - 1) as usize);
        let (at, left) = last[vehicle];
        arrival[customer] = left + fleet.time[at][customer];
        last[vehicle] = (customer, arrival[customer]);
    }
    let horizon = arrival.iter().max().unwrap_or(&0) + draw.int(0, 3);
    for customer in 1..=count {
        fleet.window[customer] = if form == 2 {
            let room = |draw: &Draw| draw.int(0, horizon / 2 + 1);
            ((arrival[customer] - room(draw)).max(0), arrival[customer] + room(draw))
        } else {
            (0, horizon)
        };
    }
    let routes = fleet.best_routes().ok_or("the drawn routes don't fit their own windows")?;

    let (mut cols, mut rows, mut x) = (Vec::new(), Vec::new(), Vec::new());
    let whole = draw.int(0, 3) == 3;
    // For each vehicle a column for each way from i to j, then one for each arrival.
    let ways = (count + 1) * count;
    let arc = |vehicle: usize, i: usize, j: usize| vehicle * (ways + count) + i * count + j - usize::from(j > i);
    let at = |vehicle: usize, customer: usize| vehicle * (ways + count) + ways + customer - 1;
    for vehicle in 0..vehicles {
        let route = routes.get(vehicle).cloned().unwrap_or_default();
        let stops: Vec<usize> = [0].into_iter().chain(route.iter().copied()).chain([0]).collect();
        let used = |i: usize, j: usize| !route.is_empty() && stops.windows(2).any(|pair| pair == [i, j]);
        for (i, costs) in fleet.cost.iter().enumerate() {
            for j in (0..=count).filter(|j| *j != i) {
                cols.push(Col {
                    name: format!("x{}", cols.len()),
                    lower: fin(q(0)),
                    upper: fin(q(1)),
                    integer: true,
                    cost: q(costs[j]),
                });
                x.push(q(i64::from(used(i, j))));
            }
        }
        let mut reached: Vec<i64> = fleet.window.iter().map(|window| window.0).collect();
        let (mut from, mut now) = (0, 0);
        for stop in &route {
            now = fleet.reach(from, now, *stop).ok_or("a route is late")?;
            (reached[*stop], from) = (now, *stop);
        }
        for customer in 1..=count {
            let (open, close) = fleet.window[customer];
            cols.push(Col {
                name: format!("x{}", cols.len()),
                lower: fin(q(open)),
                upper: fin(q(close)),
                integer: whole,
                cost: q(0),
            });
            x.push(q(reached[customer]));
        }
    }
    let sum = |arcs: &mut dyn Iterator<Item = usize>| arcs.map(|col| (col, q(1))).collect::<Vec<_>>();
    let others = |j: usize| (0..=count).filter(move |i| *i != j);
    for j in 1..=count {
        let into = sum(&mut (0..vehicles).flat_map(|v| others(j).map(move |i| (v, i))).map(|(v, i)| arc(v, i, j)));
        rows.push(row(rows.len(), fin(q(1)), fin(q(1)), into));
    }
    // One vehicle: a choice of the next place. More: what comes in goes out.
    let choice = vehicles == 1 && draw.flag();
    for v in 0..vehicles {
        for i in 1..=count {
            let mut coefs = sum(&mut others(i).map(|j| arc(v, i, j)));
            let side = fin(q(i64::from(choice)));
            if !choice {
                coefs.extend(others(i).map(|j| (arc(v, j, i), q(-1))));
            }
            rows.push(row(rows.len(), side.clone(), side, coefs));
        }
        let least = if vehicles == 1 { fin(q(1)) } else { Ext::NegInf };
        rows.push(row(rows.len(), least.clone(), fin(q(1)), sum(&mut others(0).map(|j| arc(v, 0, j)))));
        rows.push(row(rows.len(), least, fin(q(1)), sum(&mut others(0).map(|j| arc(v, j, 0)))));
    }
    let (loose, turned) = (draw.pick(&[1, 1, 1, 10]), draw.flag());
    for v in 0..vehicles {
        for j in 1..=count {
            if fleet.window[j].0 < fleet.time[0][j] {
                let way = q(-fleet.time[0][j]);
                rows.push(row(rows.len(), fin(q(0)), Ext::PosInf, vec![(at(v, j), q(1)), (arc(v, 0, j), way)]));
            }
            for i in (1..=count).filter(|i| *i != j) {
                // Enough to switch the row off, whatever the windows allow.
                let way = fleet.time[i][j];
                let big = (fleet.window[i].1 + way - fleet.window[j].0) * loose;
                if big <= 0 {
                    continue;
                }
                let sign = if turned { -1 } else { 1 };
                let coefs = vec![(at(v, j), q(sign)), (at(v, i), q(-sign)), (arc(v, i, j), q(-sign * big))];
                let side = fin(q(sign * (way - big)));
                let (lower, upper) = if turned { (Ext::NegInf, side) } else { (side, Ext::PosInf) };
                rows.push(row(rows.len(), lower, upper, coefs));
            }
        }
    }
    for row in &mut rows {
        row.coefs.sort_unstable_by_key(|(col, _)| *col);
    }
    let instance = instance(Sense::Min, q(0), cols, rows);
    Case::certify("tours", instance, Certificates { point: Some(x), ..Certificates::default() })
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

/// One knapsack whose items are worth 100,000 for each unit of weight and up to a hundred more.
/// Many choices fill it, and among those only the small part of the costs is left to decide: the
/// gap that is open then is under 1e-5 of the objective, so the kernel would take any of them.
fn close_costs(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(10, 18);
    let weights: Vec<i64> = (0..count).map(|_| draw.int(30, 90)).collect();
    let mut cols = Vec::new();
    for (index, weight) in weights.iter().enumerate() {
        let cost = -(100_000 * weight + draw.int(0, 100));
        cols.push(Col { name: format!("x{index}"), lower: fin(q(0)), upper: fin(q(1)), integer: true, cost: q(cost) });
    }
    let fill = q(weights.iter().sum::<i64>() * draw.int(35, 45) / 100);
    let coefs = weights.iter().enumerate().map(|(index, weight)| (index, q(*weight))).collect();
    let instance = instance(Sense::Min, q(0), cols, vec![row(0, Ext::NegInf, fin(fill), coefs)]);
    Case::certify("close-costs", instance, Certificates { point: Some(vec![q(0); count]), ..Certificates::default() })
}

/// Integer programs whose tempting point is 8e-6 from feasible. In each pair of rows one asks
/// a continuous column for that much more than the other leaves it, unless the integer columns
/// move away from the point. Whoever shares the miss between the two rows still misses each by
/// 4e-6, and the kernel takes 1e-6: a solver that works to 1e-6 must see it, and one that works
/// to 1e-5, in presolve or in the LP of a node, takes the bait. Its point convicts it, so
/// nothing about the case needs to be proven and it can have any size.
fn tolerance_edge(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(2, 5);
    let mut cols = Vec::new();
    let mut tempting = Vec::new();
    let column = |name: String, most: i64, integer: bool, cost: i64| Col {
        name,
        lower: fin(q(0)),
        upper: fin(q(most)),
        integer,
        cost: q(cost),
    };
    for index in 0..count {
        let most = draw.int(1, 3);
        cols.push(column(format!("x{index}"), most, true, draw.int(1, 9)));
        tempting.push(q(draw.int(0, most)));
    }
    let mut rows = Vec::new();
    for pair in 0..draw.count(1, 3) {
        cols.push(column(format!("y{pair}"), 9, false, draw.int(0, 2)));
        let shared = q(draw.int(0, 9));
        let side = |high: i64, miss: Q| {
            let mut coefs: Vec<(usize, Q)> = (0..count).map(|col| (col, q(draw.int(0, high)))).collect();
            let at = activity(&coefs, &tempting) + &shared + miss;
            coefs.push((count + pair, q(1)));
            coefs.retain(|(_, coef)| !coef.is_zero());
            (at, coefs)
        };
        let ((asked, more), (left, less)) = (side(9, ratio(8, 1_000_000)), side(3, q(0)));
        rows.push(row(2 * pair, fin(asked), Ext::PosInf, more));
        rows.push(row(2 * pair + 1, Ext::NegInf, fin(left), less));
    }
    Case::certify("tolerance-edge", instance(Sense::Min, q(0), cols, rows), Certificates::default())
}

/// `digits * 10^power`.
fn decimal(digits: i64, power: i32) -> Q {
    q(digits) * q(10).pow(power)
}

/// `count` columns between 0 and at most 20, each with a value that is at a bound half the time.
fn small_columns(draw: &Draw, count: usize) -> Planted {
    let mut planted = Planted { cols: Vec::new(), x: Vec::new(), limits: Vec::new() };
    for _ in 0..count {
        // 0 and 1 binary, 2 integer, 3 continuous.
        let kind = draw.int(0, 3);
        let high = if kind < 2 { 1 } else { draw.int(1, 20) };
        let value = draw.pick(&[0, high, draw.int(0, high)]);
        planted.add(q(high), kind < 3, q(value));
    }
    planted
}

impl Planted {
    /// A column between 0 and `high`, at `value`.
    fn add(&mut self, high: Q, integer: bool, value: Q) {
        let (low, high) = (fin(q(0)), fin(high));
        let name = format!("x{}", self.cols.len());
        self.cols.push(Col { name, lower: low.clone(), upper: high.clone(), integer, cost: q(0) });
        self.limits.push((low, high));
        self.x.push(value);
    }
}

/// The widest range of `wide-range`, 1e17. Its coefficient is at most 9e4, so no term passes 1e22. From
/// about 1e23 the propagation of HiGHS loses a coefficient of 0.001 beside such a term and calls the
/// model infeasible: `bank/open/wrong-false-infeasible-f7f8531d`, which upstream has too. Take the cap
/// away in the commit that records the repair of that model in the fork, and move the model to
/// `bank/extremes`. Until then `widest-range`, which has no cap, is for `extremes-heavy` alone.
const WIDE_RANGE_CAP: i32 = 17;

/// A planted optimum with a column whose range is 1e6 to 9e19 beside columns of ordinary size,
/// most often in one equation. The sums that presolve keeps of the least and the most a row can
/// reach are then so large that what the other columns add is near their rounding error. A sum
/// that is scaled with its row instead of being added up again, or compared after it was
/// rounded, makes a model infeasible that is not.
///
/// The wide column has whole coefficients, and from 1e12 on it is at a small value, so that no
/// term is off by more than its last digit once the solver has read it.
fn wide_range<const UNCAPPED: bool>(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(2, 4);
    let mut planted = small_columns(draw, count);
    let power = if draw.int(0, 3) < 3 { draw.int(6, 11) } else { draw.int(12, 19) } as i32;
    let drawn = decimal(draw.int(1, 9), power);
    let high = if UNCAPPED { drawn } else { drawn.min(decimal(1, WIDE_RANGE_CAP)) };
    let value = match draw.int(0, 3) {
        0 | 1 => q(0),
        2 => q(draw.int(1, 9)),
        _ => q(draw.int(10, 999)),
    };
    planted.add(high, draw.flag(), value);
    let mut rows = Vec::new();
    for index in 0..draw.count(1, 2) {
        let mut coefs = coefficients(draw, count);
        // Some with four digits, which no scale turns into whole numbers of one size.
        for (_, coef) in &mut coefs {
            if draw.int(0, 2) == 2 {
                *coef = ratio(draw.int(-9999, 9999), 1000);
            }
        }
        coefs.retain(|(_, coef)| !coef.is_zero());
        coefs.push((count, decimal(draw.int(1, 9), draw.int(0, 4) as i32) * q(draw.pick(&[1, -1]))));
        let value = activity(&coefs, &planted.x);
        let (lower, upper) = if draw.int(0, 3) < 3 { (fin(value.clone()), fin(value)) } else { sides(draw, &value) };
        rows.push(row(index, lower, upper, coefs));
    }
    for mut ordinary in satisfied_rows(draw, draw.count(0, 2), &planted.x[..count]) {
        ordinary.name = format!("r{}", rows.len());
        rows.push(ordinary);
    }
    priced(draw, if UNCAPPED { "widest-range" } else { "wide-range" }, planted, rows, || q(1))
}

/// A planted optimum over integers, in whose equations one coefficient is a multiple of another
/// but for a residue of 1e-13 to 1e-4. Either the column with that coefficient is wide, and the
/// residue adds up over its range, or the coefficient is so large that it moves the wide column
/// from end to end, and the residue is what another column makes up for. A solver that divides
/// the row by one coefficient rounds the residue off or puts a rounding error in its place, and
/// must not take what is left as exact.
fn near_multiple(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(1, 3);
    let mut planted = small_columns(draw, count);
    let mut rows = Vec::new();
    for index in 0..draw.count(1, 2) {
        let (unit, range) = (draw.int(1, 5), draw.int(1, 99));
        let range = decimal(range, draw.int(3, 6) as i32);
        let wide = planted.cols.len();
        let mut coefs: Vec<(usize, Q)> =
            (0..count).filter(|_| draw.flag()).map(|col| (col, q(unit * draw.int(1, 4) * draw.pick(&[1, -1])))).collect();
        if draw.flag() {
            let value = draw.pick(&[q(0), range.clone(), (&range * ratio(draw.int(0, 9), 9)).floor()]);
            planted.add(range, true, value);
            let residue = decimal(draw.int(-999, 999), -draw.int(9, 13) as i32);
            coefs.push((wide, q(unit * draw.int(1, 3)) + residue));
        } else {
            let on = draw.int(0, 1);
            let residue = decimal(draw.int(1, 9), -draw.int(3, 6) as i32);
            planted.add(range.clone(), true, &range * q(on));
            planted.add(q(1), true, q(on));
            planted.add(q(1), true, q(on));
            let coefs_of_switch = [(wide, q(-unit)), (wide + 1, &range * q(unit) + &residue), (wide + 2, -residue)];
            coefs.extend(coefs_of_switch);
        }
        let value = fin(activity(&coefs, &planted.x));
        rows.push(row(index, value.clone(), value, coefs));
    }
    for mut ordinary in satisfied_rows(draw, draw.count(0, 2), &planted.x[..count]) {
        ordinary.name = format!("r{}", rows.len());
        rows.push(ordinary);
    }
    priced(draw, "near-multiple", planted, rows, || q(draw.int(0, 1)))
}

/// Two binaries that exclude each other only through a continuous column between them. One
/// needs the column high, by a row whose numbers are around 1e-6, and the other needs it low.
/// Once the other row is worked into the bounds of the column, the first can be missed by less
/// than the tolerance and presolve may drop it. A solver that found the exclusion by it has to
/// forget that too, or keep the row.
///
/// A third binary with a large coefficient keeps presolve from dropping the row at once. Two
/// more rows fix it at zero, which only probing sees.
///
/// The planted point is the best one, found by trying every value of the binaries. That nothing
/// is better is not proven to the kernel.
fn probed_link(draw: &Draw) -> Result<Case, String> {
    // Binaries first, then a continuous column for each link.
    let (count, links) = (draw.int(4, 8) as usize, draw.int(1, 2) as usize);
    let column = |name: String, high: i64, integer: bool, cost: i64| Col {
        name,
        lower: fin(q(0)),
        upper: fin(q(high)),
        integer,
        cost: q(cost),
    };
    let mut cols: Vec<Col> = (0..count).map(|index| column(format!("x{index}"), 1, true, draw.int(-9, 5))).collect();
    let mut rows: Vec<Row> = Vec::new();
    let mut at_most = |mut coefs: Vec<(usize, Q)>, side: Q| {
        coefs.retain(|(_, coef)| !coef.is_zero());
        coefs.sort_by_key(|(col, _)| *col);
        rows.push(row(rows.len(), Ext::NegInf, fin(side), coefs));
    };
    for link in 0..links {
        // Four different binaries: only the start of the shuffle is drawn.
        let mut order: Vec<usize> = (0..count).collect();
        for place in 0..4 {
            order.swap(place, draw.int(place as i64, count as i64 - 1) as usize);
        }
        let (needs_high, needs_low, keeper, partner) = (order[0], order[1], order[2], order[3]);
        // Most often both are worth having, and the second more than the first.
        if draw.int(0, 3) < 3 {
            cols[needs_high].cost = q(-draw.int(1, 4));
            cols[needs_low].cost = q(-draw.int(3, 9));
        }
        let (y, high) = (count + link, draw.pick(&[1, 2, 5, 10, 20]));
        cols.push(column(format!("y{link}"), high, false, 0));
        // The first binary needs `y` at `more` tenths of its range or higher, the second at
        // `less` tenths or lower. A tenth is 1e-7 to 2.5e-7 in the first row, which most often
        // has room for as little again.
        let (tenths, more) = (ratio(10, high), draw.int(1, 10));
        let less = draw.int(0, more - 1);
        let step = decimal(draw.int(100, 250), -9);
        let room = if draw.int(0, 3) > 0 { decimal(draw.int(1, 30), -8) } else { q(0) };
        let kept = if draw.int(0, 4) < 4 { ratio(draw.int(1, 100), 100) } else { q(0) };
        at_most(vec![(needs_high, &step * q(more)), (y, -(&step * &tenths)), (keeper, kept)], room);
        at_most(vec![(needs_low, q(10 - less)), (y, tenths)], q(10));
        at_most(vec![(keeper, q(1)), (partner, q(-1))], q(0));
        at_most(vec![(keeper, q(1)), (partner, q(1))], q(1));
    }
    for _ in 0..draw.int(1, 2) {
        let coefs: Vec<(usize, Q)> = (0..count).map(|col| (col, q(if draw.flag() { draw.int(-3, 9) } else { 0 }))).collect();
        let most: Q = coefs.iter().map(|(_, coef)| coef.clone().max(q(0))).sum();
        at_most(coefs, (most * ratio(draw.int(3, 9), 10)).floor());
    }
    let (_, best) = best_with_followers(&cols, &rows, count).ok_or("nothing at all is feasible")?;
    let instance = instance(Sense::Min, q(0), cols, rows);
    Case::certify("probed-link", instance, Certificates { point: Some(best), ..Certificates::default() })
}

/// The least cost of rows `<=` over binaries, the first `count` columns, and columns that cost
/// nothing, of which a row has one at most. A point that has it, too.
fn best_with_followers(cols: &[Col], rows: &[Row], count: usize) -> Option<(Q, Vec<Q>)> {
    let mut best: Option<(Q, Vec<Q>)> = None;
    'sets: for set in 0..1u32 << count {
        let mut point: Vec<Q> = (0..count).map(|item| q(i64::from(set >> item & 1))).collect();
        let cost: Q = cols.iter().zip(&point).map(|(col, value)| &col.cost * value).sum();
        if best.as_ref().is_some_and(|(least, _)| cost >= *least) {
            continue;
        }
        let mut ranges: Vec<(Q, Q)> =
            cols[count..].iter().filter_map(|c| Some((c.lower.finite()?.clone(), c.upper.finite()?.clone()))).collect();
        for row in rows {
            let used: Q = row.coefs.iter().filter(|(col, _)| *col < count).map(|(col, coef)| coef * &point[*col]).sum();
            let room = row.upper.finite()? - used;
            match row.coefs.iter().find(|(col, _)| *col >= count) {
                Some((col, coef)) => {
                    let (low, high) = &mut ranges[col - count];
                    let end = room / coef;
                    if *coef > q(0) {
                        *high = end.min(high.clone());
                    } else {
                        *low = end.max(low.clone());
                    }
                }
                None if room < q(0) => continue 'sets,
                None => {}
            }
        }
        if ranges.iter().all(|(low, high)| low <= high) {
            point.extend(ranges.into_iter().map(|(low, _)| low));
            best = Some((cost, point));
        }
    }
    best
}

/// A knapsack and a chain of free columns that cost nothing. The first follows a binary and
/// each other is 1e1 to 1e11 times the one before, up to 1e40 or almost to the largest double.
/// The chain decides nothing, so the best knapsack is the optimum, but an LP that
/// carries it multiplies numbers whose product no double holds. That nothing is better than
/// the planted point is not proven to the kernel.
fn long_chain(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(2, 7);
    let weights: Vec<i64> = (0..count).map(|_| draw.int(2, 9)).collect();
    let profits: Vec<i64> = (0..count).map(|_| draw.int(1, 9)).collect();
    let capacity = weights.iter().sum::<i64>() / 2;
    let total = |values: &[i64], set: u32| (0..count).filter(|item| set >> item & 1 == 1).map(|item| values[item]).sum::<i64>();
    let sets = (0..1u32 << count).filter(|set| total(&weights, *set) <= capacity);
    let best = sets.max_by_key(|set| total(&profits, *set)).unwrap_or_default();
    let mut cols = Vec::new();
    let mut point: Vec<Q> = (0..count).map(|item| q(i64::from(best >> item & 1))).collect();
    for (index, profit) in profits.iter().enumerate() {
        cols.push(Col { name: format!("y{index}"), lower: fin(q(0)), upper: fin(q(1)), integer: true, cost: q(-profit) });
    }
    let mut rows = vec![row(0, Ext::NegInf, fin(q(capacity) + ratio(1, 2)), weights.iter().map(|w| q(*w)).enumerate().collect())];
    // The largest value is under 1e308, which a double still holds.
    let mut room = draw.pick(&[draw.int(5, 40), draw.int(290, 307), draw.int(303, 307)]);
    let usual = draw.int(8, 11);
    let (mut last, mut step) = (draw.int(0, count as i64 - 1) as usize, q(1));
    while room >= 0 {
        let col = cols.len();
        cols.push(Col { name: format!("x{col}"), lower: Ext::NegInf, upper: Ext::PosInf, integer: false, cost: q(0) });
        rows.push(row(rows.len(), fin(q(0)), fin(q(0)), vec![(last, -&step), (col, q(1))]));
        point.push(&point[last] * &step);
        last = col;
        if room == 0 {
            break;
        }
        let power = if draw.int(0, 7) < 7 { usual } else { draw.int(1, 11) }.min(room);
        room -= power;
        // The last step has a second digit: 1.34e300 was the first value seen to go wrong.
        step = if room == 0 {
            decimal(draw.int(10, 17), power as i32 - 1)
        } else {
            decimal(draw.pick(&[1, 1, 1, -1]), power as i32)
        };
    }
    let instance = instance(Sense::Min, q(0), cols, rows);
    Case::certify("long-chain", instance, Certificates { point: Some(point), ..Certificates::default() })
}

/// A planted optimum whose rows have terms that a solver may take for nothing: coefficients of
/// 1e-13 to 1e-6 on a column with a range of 1 to 1e9, so that the most a term can add is
/// from far below the tolerance to far above it. Dropped from its row, a term has to be counted
/// as an error of what is left. Half the wide columns are switched on by a binary.
///
/// Half of them are aimed at the limits themselves: a coefficient on either side of 1e-12 or 1e-9,
/// under which HiGHS drops one, and a range that takes the term to 3e-7 to 3e-6.
///
/// One model in eight has no other term in any row. Where HiGHS drops them all, it is left with rows
/// that have no entries, and solves such a relaxation without simplex.
fn tiny_term(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(2, 5);
    let mut planted = small_columns(draw, count);
    // The coefficient a wide column was aimed with, if it was.
    let mut aimed: Vec<Option<Q>> = Vec::new();
    for _ in 0..draw.count(1, 2) {
        let (high, coef) = if draw.flag() {
            (decimal(draw.int(1, 9), draw.int(0, 9) as i32), None)
        } else {
            let (digits, limit) = (draw.int(2, 30), draw.pick(&[-13, -10]));
            let high = (decimal(draw.int(3, 30), -7) / decimal(digits, limit)).floor();
            (high, Some(decimal(digits, limit)))
        };
        let value = draw.pick(&[q(0), high.clone(), &high / q(2)]);
        planted.add(high, false, value);
        aimed.push(coef);
    }
    let wide = aimed.len();
    let bare = draw.int(0, 7) == 7;
    let mut rows = Vec::new();
    for index in 0..draw.count(1, 4) {
        let mut coefs = if bare { Vec::new() } else { coefficients(draw, count) };
        for (place, aimed) in aimed.iter().enumerate() {
            if bare || draw.flag() {
                let coef = aimed.clone().unwrap_or_else(|| decimal(draw.int(1, 999), -draw.int(6, 13) as i32));
                coefs.push((count + place, coef * q(draw.pick(&[1, -1]))));
            }
        }
        let (lower, upper) = sides(draw, &activity(&coefs, &planted.x));
        rows.push(row(index, lower, upper, coefs));
    }
    for col in count..count + wide {
        if !bare && draw.flag() {
            let on = planted.x[col] > q(0) || draw.flag();
            let high = planted.limits[col].1.finite().expect("a wide column is bounded").clone();
            let switch = planted.cols.len();
            planted.add(q(1), true, q(i64::from(on)));
            rows.push(row(rows.len(), Ext::NegInf, fin(q(0)), vec![(col, q(1)), (switch, -high)]));
        }
    }
    priced(draw, "tiny-term", planted, rows, || q(draw.int(0, 1)))
}

/// A planted optimum with entries of 1e-17 to 1e-11, which files get when a sum that should cancel is
/// written out as the double it left. They are in equations that add up to nothing, with sides that no
/// double holds, so presolve can reduce one to a stray entry beside the rounding error of its side. A solver that divides the one by the other moves the column, which has a cost, or calls the
/// model infeasible. HiGHS drops an entry of up to 1e-9 when it loads a model.
///
/// The columns with stray entries are free, unbounded on one side or bounded, continuous or integer.
/// Each side counts the stray terms at the planted point, so the point is exactly feasible, and the
/// digits this adds are far below what the double of the side holds. A solver has the tolerance to
/// let the column move. One that holds the row to more than its numbers are worth does not.
fn stray_entries(draw: &Draw) -> Result<Case, String> {
    let count = draw.count(2, 5);
    let mut planted = small_columns(draw, count);
    let strays = draw.count(1, 4);
    for index in 0..strays {
        let high = draw.int(1, 100);
        // Most have an end missing, where no bound says how much the entry can add.
        let (lower, upper, value) = match draw.int(0, 4) {
            0 => (fin(q(0)), fin(q(high)), draw.pick(&[0, high, high, draw.int(0, high)])),
            1 => (Ext::NegInf, Ext::PosInf, draw.int(-high, high)),
            2 => (fin(q(-high)), Ext::PosInf, draw.int(-high, high)),
            _ => (fin(q(0)), Ext::PosInf, draw.pick(&[0, high])),
        };
        planted.limits.push((lower.clone(), upper.clone()));
        planted.cols.push(Col { name: format!("z{index}"), lower, upper, integer: draw.int(0, 3) == 3, cost: q(0) });
        planted.x.push(q(value));
    }
    let sign = || q(draw.pick(&[1, -1]));
    let stray = || decimal(draw.int(1, 99), -draw.int(13, 17) as i32) * sign();
    let any = || count + draw.int(0, strays as i64 - 1) as usize;
    let mut rows =
        if draw.int(0, 3) > 0 { flow_balances(draw, &mut planted) } else { combined_equations(draw, &planted, count, any) };
    let balances = rows.len();
    // Ordinary rows, which give the columns with stray entries something to do.
    for _ in 0..draw.count(1, 4) {
        let mut coefs = coefficients(draw, planted.cols.len());
        if draw.flag() {
            scatter(&mut coefs, any(), q(draw.int(1, 9)) * sign());
        }
        let (lower, upper) = sides(draw, &activity(&coefs, &planted.x));
        rows.push(row(rows.len(), lower, upper, coefs));
    }
    // One of the equations has a stray entry, and so has a share of all rows, from none to most.
    let place = draw.int(0, balances as i64 - 1) as usize;
    let share = draw.pick(&[0, 1, 3, 8]);
    for (index, row) in rows.iter_mut().enumerate() {
        if index == place || draw.int(0, 9) < share {
            let (col, coef) = (any(), stray());
            let term = &coef * &planted.x[col];
            if scatter(&mut row.coefs, col, coef) {
                for side in [&mut row.lower, &mut row.upper] {
                    if let Ext::Finite(side) = side {
                        *side += &term;
                    }
                }
            }
        }
    }
    // A multiplier on a stray entry would put a cost of its size on a column that has no bound.
    priced_by(draw, "stray-entries", planted, rows, || q(1), |row| row.coefs.iter().all(|(_, coef)| coef.abs() > decimal(1, -10)))
}

/// Flows around a loop of three to seven nodes and along a few more arcs, in hundredths. The balances
/// of the nodes add up to 0 = 0, but the doubles of their sides only to about 1e-14. The arcs are so
/// wide that presolve can substitute them.
fn flow_balances(draw: &Draw, planted: &mut Planted) -> Vec<Row> {
    let nodes = draw.int(3, 7) as usize;
    let mut balance: Vec<Vec<(usize, Q)>> = vec![Vec::new(); nodes];
    for arc in 0..nodes + draw.int(0, 3) as usize {
        let from = if arc < nodes { arc } else { draw.int(0, nodes as i64 - 1) as usize };
        let to = if arc < nodes { (arc + 1) % nodes } else { (from + draw.int(1, nodes as i64 - 1) as usize) % nodes };
        let (lower, upper) = draw.pick(&[
            (Ext::NegInf, Ext::PosInf),
            (fin(q(-5000)), Ext::PosInf),
            (fin(q(0)), Ext::PosInf),
            (fin(q(0)), fin(q(5000))),
        ]);
        let col = planted.cols.len();
        planted.limits.push((lower.clone(), upper.clone()));
        planted.cols.push(Col { name: format!("y{arc}"), lower, upper, integer: false, cost: q(0) });
        planted.x.push(ratio(draw.int(0, 5000), 100));
        balance[from].push((col, q(1)));
        balance[to].push((col, q(-1)));
    }
    let equation = |(index, coefs): (usize, Vec<(usize, Q)>)| {
        let value = fin(activity(&coefs, &planted.x));
        row(index, value.clone(), value, coefs)
    };
    balance.into_iter().enumerate().map(equation).collect()
}

/// Equations over the first `count` columns, in hundredths, some with one of the others too, and then
/// one to three combinations of them.
fn combined_equations(draw: &Draw, planted: &Planted, count: usize, other: impl Fn() -> usize) -> Vec<Row> {
    let sign = || q(draw.pick(&[1, -1]));
    let mut rows: Vec<Row> = Vec::new();
    let equations = draw.count(1, 3);
    let mut add = |coefs: Vec<(usize, Q)>| {
        let value = fin(activity(&coefs, &planted.x));
        rows.push(row(rows.len(), value.clone(), value, coefs));
    };
    let mut drawn = Vec::new();
    for _ in 0..equations {
        let mut coefs: Vec<(usize, Q)> =
            (0..count).filter(|_| draw.int(0, 2) > 0).map(|col| (col, ratio(draw.int(1, 999), 100) * sign())).collect();
        if draw.int(0, 2) == 0 {
            scatter(&mut coefs, other(), q(draw.int(1, 9)) * sign());
        }
        add(coefs.clone());
        drawn.push(coefs);
    }
    for _ in 0..draw.count(1, 3) {
        let mut sum = vec![q(0); planted.cols.len()];
        for coefs in &drawn {
            let times = ratio(draw.pick(&[0, 10, 10, -10, 3, 7, 11, 30]), 10);
            coefs.iter().for_each(|(col, coef)| sum[*col] += &times * coef);
        }
        add(sum.into_iter().enumerate().filter(|(_, coef)| !coef.is_zero()).collect());
    }
    rows
}

/// Gives a row a coefficient in a column where it has none, and says whether it did.
fn scatter(coefs: &mut Vec<(usize, Q)>, col: usize, coef: Q) -> bool {
    let place = coefs.binary_search_by_key(&col, |(other, _)| *other);
    if let Err(place) = place {
        coefs.insert(place, (col, coef));
    }
    place.is_err()
}

/// A chain of three or four equations through which a continuous column is up to 1e11 times an integer
/// one, beside terms of 1e6 to 1e9 in one equation, and a row that is a multiple of that equation but for
/// a residue. Presolve works the chain into the equation, so the coefficient that arrives there is a
/// product of rounded numbers, and its error times the integer column is near the tolerance. A solver
/// that takes the product as exact loses the best point or calls the model infeasible.
///
/// The best point is found by trying every value of the integer columns but the last, which the
/// equation settles. That nothing is better is not proven to the kernel. A model whose best point misses
/// a row by more than half the tolerance once doubles hold its numbers is drawn again.
fn product_chain(draw: &Draw) -> Result<Case, String> {
    loop {
        let Some((instance, point)) = chained_products(draw) else {
            continue;
        };
        if miss_in_doubles(&instance, &point) <= decimal(5, -7) {
            return Case::certify("product-chain", instance, Certificates { point: Some(point), ..Certificates::default() });
        }
    }
}

fn chained_products(draw: &Draw) -> Option<(Instance, Vec<Q>)> {
    let (links, others) = (draw.int(3, 4) as usize, draw.int(2, 3) as usize);
    let most = draw.pick(&[1, 2, 5, 5]);
    let sign = || q(draw.pick(&[1, -1]));
    // Column 0 leads the chain of columns 1 to `links`. The binaries follow and then `rest`.
    let rest = links + others + 1;
    let terms: Vec<Q> =
        (0..others).map(|_| decimal(draw.int(100_000, 9_999_999), draw.int(0, 2) as i32) * q(draw.pick(&[1, 1, -1]))).collect();
    let largest = terms.iter().map(Q::abs).max().expect("there are two terms or more");
    let digits = || decimal(draw.int(3, 98), -draw.int(1, 3) as i32);
    let mut steps: Vec<(Q, Q)> = (0..links)
        .map(|_| (digits(), decimal(draw.pick(&[16, 25, 80, 125, 320, 640]), -draw.int(1, 2) as i32) * sign()))
        .collect();
    let whole = draw.flag();
    let last = if draw.flag() { digits() } else { q(draw.int(1, 49)) };
    // What one unit of column 0 adds to the equation is 0.01 to 10 times the largest other term.
    let product: Q = steps.iter().map(|(by, over)| by / over).product::<Q>() * &last;
    let share = &largest * decimal(draw.int(10, 99), draw.int(-3, -1) as i32);
    steps[0].0 *= (share / product.abs()).ceil();
    if steps[0].0 > decimal(1, 11) {
        return None;
    }
    let mut values = vec![q(1)];
    for (by, over) in &steps {
        values.push(&values[values.len() - 1] * by / over);
    }

    let range = &largest * q(draw.pick(&[1, 2, 4]));
    let start = q(draw.int(0, most));
    let on: Vec<Q> = (0..others).map(|_| q(draw.int(0, 1))).collect();
    let left = (&range * ratio(draw.int(0, 1000), 1000)).floor();
    let equation: Vec<(usize, Q)> =
        [(links, last)].into_iter().chain(terms.iter().cloned().enumerate().map(|(at, term)| (links + 1 + at, term))).collect();
    let by = q(draw.pick(&[3, 7, 12, -4, -6]));
    let mut copy: Vec<(usize, Q)> = equation.iter().map(|(col, coef)| (*col, coef * &by)).collect();
    copy[draw.int(1, others as i64) as usize].1 += decimal(draw.int(1, 2999), -3 * draw.int(1, 3) as i32) * sign();
    let at = |lead: &Q, on: &[Q], left: &Q| -> Vec<Q> {
        values.iter().map(|value| value * lead).chain(on.iter().cloned()).chain([left.clone()]).collect()
    };
    let planted = at(&start, &on, &left);
    let side = activity(&equation, &planted) - &left;
    let limit = activity(&copy, &planted) - &by * &left;

    let mut costs = vec![q(0); rest + 1];
    costs[0] = q(draw.int(-9, 9));
    costs[links + 1..rest].iter_mut().for_each(|cost| *cost = q(draw.int(-9, 9)));
    costs[rest] = q(draw.pick(&[1, 1, -1]));
    let tight = draw.int(0, 3) == 3;
    let mut best: Option<(Q, Vec<Q>)> = None;
    for lead in 0..=most {
        for set in 0..1u32 << others {
            let on: Vec<Q> = (0..others).map(|item| q(i64::from(set >> item & 1))).collect();
            let without = at(&q(lead), &on, &q(0));
            let left = activity(&equation, &without) - &side;
            let used = activity(&copy, &without) - &by * &left;
            if left < q(0) || left > range || (whole && !left.is_integer()) || used > limit || (tight && used != limit) {
                continue;
            }
            let point = at(&q(lead), &on, &left);
            let cost = point.iter().zip(&costs).map(|(x, cost)| x * cost).sum();
            if best.as_ref().is_none_or(|(least, _)| cost < *least) {
                best = Some((cost, point));
            }
        }
    }

    let mut bounds = vec![(q(0), q(most))];
    bounds.extend(values[1..].iter().map(|value| (value.abs() * q(2 * most)).ceil()).map(|high| (-&high, high)));
    bounds.extend((0..others).map(|_| (q(0), q(1))));
    bounds.push((q(0), range));
    let cols = bounds.into_iter().zip(costs).enumerate().map(|(index, ((lower, upper), cost))| Col {
        name: format!("x{index}"),
        lower: fin(lower),
        upper: fin(upper),
        integer: index == 0 || (index > links && index < rest) || (index == rest && whole),
        cost,
    });
    let mut rows: Vec<Row> = steps
        .into_iter()
        .enumerate()
        .map(|(index, (by, over))| row(index, fin(q(0)), fin(q(0)), vec![(index, -by), (index + 1, over)]))
        .collect();
    let with_rest = |mut coefs: Vec<(usize, Q)>, coef: Q| {
        coefs.push((rest, coef));
        coefs
    };
    rows.push(row(links, fin(side.clone()), fin(side), with_rest(equation, q(-1))));
    rows.push(row(links + 1, if tight { fin(limit.clone()) } else { Ext::NegInf }, fin(limit), with_rest(copy, -by)));
    Some((instance(Sense::Min, q(0), cols.collect(), rows), best.expect("the planted point is feasible").1))
}

/// The most by which `x` misses a row once doubles hold the numbers of the row and of `x`.
fn miss_in_doubles(instance: &Instance, x: &[Q]) -> Q {
    let read = |value: &Q| from_f64(approx(value)).expect("a number of a family is finite");
    let misses = instance.rows.iter().map(|row| {
        let value: Q = row.coefs.iter().map(|(col, coef)| read(coef) * read(&x[*col])).sum();
        let below = row.lower.finite().map_or(q(0), |lower| read(lower) - &value);
        let above = row.upper.finite().map_or(q(0), |upper| &value - read(upper));
        below.max(above).max(q(0))
    });
    misses.max().unwrap_or_else(|| q(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transform::{scramble, Mapped, TRANSFORMS};
    use hegel::{Database, Hegel, Settings};
    use mt_kernel::audit::{audit, Tier};
    use mt_kernel::mps;
    use mt_kernel::num::parse_decimal;

    fn any_case(draw: &Draw) -> Case {
        let (name, family) = draw.pick(&[&FAMILIES[..], &NAMED_FAMILIES[..]].concat());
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
    fn a_solver_reads_every_number_of_fine_scales_exactly(tc: TestCase) {
        let draw = Draw::seeded(&tc, 2, Draw::sized(&tc, 1).int(0, i64::MAX) as u64);
        let mut mapped = Mapped::identity(fine_scales(&draw).unwrap().instance);
        for (_, transform) in TRANSFORMS {
            mapped = transform(mapped, &draw);
        }
        let text = mps::write(&scramble(mapped, &draw).instance).unwrap();
        for number in text.split_whitespace().filter_map(|word| Some((word, parse_decimal(word)?))) {
            assert_eq!(from_f64(number.0.parse().unwrap()), Some(number.1), "{}", number.0);
        }
    }

    #[hegel::test(test_cases = 300)]
    fn every_family_proves_what_it_promises(tc: TestCase) {
        let case = any_case(&Draw::sized(&tc, 3));
        let (lower, upper) = (&case.facts.lower, &case.facts.upper);
        match case.family.as_str() {
            "planted-optimum" | "blocks" | "odd-cycles" | "cumulative" | "fine-scales" | "wide-range" | "widest-range"
            | "near-multiple" | "tiny-term" | "stray-entries" => {
                assert!(lower == upper && lower.finite().is_some())
            }
            "farkas-infeasible" | "cycle-cutoff" => assert_eq!(lower, &Ext::PosInf),
            "planted-ray" => assert_eq!(upper, &Ext::NegInf),
            "planted-witness" | "knapsack" | "multi-knapsack" | "big-m" | "set-cover" | "close-costs" | "repeated-blocks"
            | "one-machine" | "tours" | "kinds-in-bins" | "probed-link" | "long-chain" | "product-chain" => {
                assert!(upper.finite().is_some())
            }
            "variable-bounds" => {
                assert!(upper.finite().is_some() && (lower == upper || case.instance.cols.iter().any(|col| !col.integer)))
            }
            // A trap may be infeasible, but never unbounded, and it is always settled.
            "tolerance-trap" => assert!(lower == upper && *lower != Ext::NegInf),
            // No point is offered: the one a solver answers with is what convicts it.
            "tolerance-edge" => assert!(lower.finite().is_some() && *upper == Ext::PosInf),
            other => panic!("no promise is stated for {other}"),
        }
        assert!(lower <= upper);
    }

    /// The least cost of a route through `order`, back to the depot, if every window holds.
    fn route_cost(fleet: &Fleet, order: &[usize]) -> Option<i64> {
        let (mut at, mut arrival, mut cost) = (0, 0, 0);
        for next in order {
            arrival = fleet.reach(at, arrival, *next)?;
            cost += fleet.cost[at][*next];
            at = *next;
        }
        Some(cost + fleet.cost[at][0])
    }

    /// The least cost of routes for `left` vehicles through `rest`, trying every order.
    fn best_by_driving(fleet: &Fleet, left: usize, route: &mut Vec<usize>, rest: &[usize]) -> Option<i64> {
        let close = route_cost(fleet, route).filter(|_| !route.is_empty());
        if rest.is_empty() {
            return close;
        }
        let mut best = None::<i64>;
        for (index, next) in rest.iter().enumerate() {
            let others: Vec<usize> = rest[..index].iter().chain(&rest[index + 1..]).copied().collect();
            route.push(*next);
            let on = best_by_driving(fleet, left, route, &others);
            route.pop();
            let anew = match close {
                Some(cost) if left > 1 => best_by_driving(fleet, left - 1, &mut vec![*next], &others).map(|more| cost + more),
                _ => None,
            };
            best = [best, on, anew].into_iter().flatten().min();
        }
        best
    }

    #[hegel::test(test_cases = 200)]
    fn no_other_routes_are_cheaper(tc: TestCase) {
        let draw = Draw::sized(&tc, 1);
        let count = draw.int(1, 5) as usize;
        let matrix = |low| (0..=count).map(|_| (0..=count).map(|_| draw.int(low, 9)).collect()).collect::<Vec<Vec<i64>>>();
        let window = |_| (draw.int(0, 12), draw.int(6, 30));
        let fleet = Fleet {
            vehicles: draw.int(1, 3) as usize,
            cost: matrix(0),
            time: matrix(1),
            window: (0..=count).map(window).collect(),
        };
        let all: Vec<usize> = (1..=count).collect();
        let routes = fleet.best_routes();
        let cost = routes.as_ref().map(|routes| routes.iter().map(|route| route_cost(&fleet, route).unwrap()).sum::<i64>());
        assert_eq!(cost, best_by_driving(&fleet, fleet.vehicles, &mut Vec::new(), &all));
        if let Some(routes) = routes {
            assert!(routes.len() <= fleet.vehicles);
            let mut seen = routes.concat();
            seen.sort_unstable();
            assert_eq!(seen, all);
        }
    }

    /// The best total of `copies` copies, trying every value of every copy.
    fn best_by_trying(
        copies: i64,
        highs: &[i64],
        shared: &[Shared],
        left: &[i64],
        worth: &dyn Fn(&[i64]) -> Option<i64>,
    ) -> Option<i64> {
        if copies == 0 {
            return Some(0);
        }
        let mut best = None;
        let mut values = vec![0; highs.len()];
        loop {
            let after: Vec<i64> = shared.iter().zip(left).map(|(row, left)| left - row.used(&values) as i64).collect();
            if let (Some(earned), true) = (worth(&values), after.iter().all(|left| *left >= 0)) {
                best = best.max(best_by_trying(copies - 1, highs, shared, &after, worth).map(|rest| earned + rest));
            }
            let Some(next) = (0..highs.len()).find(|item| values[*item] < highs[*item]) else {
                return best;
            };
            values[..next].fill(0);
            values[next] += 1;
        }
    }

    #[hegel::test(test_cases = 100)]
    fn the_best_copies_are_as_good_as_trying_everything(tc: TestCase) {
        let draw = Draw::sized(&tc, 1);
        let copies = draw.int(1, 3);
        let highs = [draw.int(1, 3), draw.int(1, 2), 1];
        let profits: Vec<i64> = highs.iter().map(|_| draw.int(-3, 9)).collect();
        let most = draw.int(0, 6);
        let worth = |values: &[i64]| {
            let earned = profits.iter().zip(values).map(|(one, value)| one * value).sum();
            (values.iter().sum::<i64>() <= most).then_some(earned)
        };
        let mut shared = Vec::new();
        for _ in 0..draw.int(1, 2) {
            shared.push(Shared { uses: highs.iter().map(|_| draw.int(0, 4)).collect(), each: 0, limit: draw.int(0, 20) });
        }
        if draw.flag() {
            shared.push(Shared { uses: vec![0, 0, -1], each: 1, limit: draw.int(0, 2) });
        }
        let limits: Vec<i64> = shared.iter().map(|row| row.limit).collect();
        let found = best_copies(copies, &highs, &shared, worth);
        if let Some(found) = &found {
            assert_eq!(found.len() as i64, copies);
            for row in &shared {
                assert!(found.iter().map(|values| row.used(values) as i64).sum::<i64>() <= row.limit);
            }
        }
        let earned = found.map(|found| found.iter().map(|values| worth(values).expect("a copy that cannot be")).sum());
        assert_eq!(earned, best_by_trying(copies, &highs, &shared, &limits, &worth));
    }

    /// Against every bin for every item.
    #[hegel::test(test_cases = 100)]
    fn the_best_packing_is_as_cheap_as_trying_everything(tc: TestCase) {
        let draw = Draw::sized(&tc, 1);
        let kinds = draw.int(1, 3);
        let mut sizes: Vec<i64> = (0..kinds).map(|_| draw.int(1, 9)).collect();
        let mut numbers: Vec<i64> = sizes.iter().map(|_| draw.int(1, 2)).collect();
        let apart = draw.flag();
        if apart {
            sizes.extend([draw.int(1, 9), draw.int(1, 9)]);
            numbers.extend([1, 1]);
        }
        let costs = || sizes.iter().map(|_| draw.int(-3, 9)).collect();
        let bins: Vec<Bin> =
            (0..draw.int(1, 3)).map(|_| Bin { opening: draw.int(0, 9), capacity: draw.int(0, 25), costs: costs() }).collect();
        let price = |packed: &[Vec<i64>]| -> Option<i64> {
            let mut cost = 0;
            for (bin, inside) in bins.iter().zip(packed) {
                let used: i64 = sizes.iter().zip(inside).map(|(size, number)| size * number).sum();
                if used > bin.capacity || apart && inside[kinds as usize..] == [1, 1] {
                    return None;
                }
                cost += bin.costs.iter().zip(inside).map(|(cost, number)| cost * number).sum::<i64>();
                cost += if inside.iter().any(|number| *number > 0) { bin.opening } else { 0 };
            }
            Some(cost)
        };
        let items: Vec<usize> = numbers.iter().enumerate().flat_map(|(kind, number)| vec![kind; *number as usize]).collect();
        let mut least = None;
        for code in 0..bins.len().pow(items.len() as u32) {
            let mut packed = vec![vec![0; sizes.len()]; bins.len()];
            for (place, kind) in items.iter().enumerate() {
                packed[code / bins.len().pow(place as u32) % bins.len()][*kind] += 1;
            }
            least = [least, price(&packed)].into_iter().flatten().min();
        }
        let found = best_packing(&sizes, &numbers, &bins, apart);
        if let Some(found) = &found {
            for (kind, number) in numbers.iter().enumerate() {
                assert_eq!(found.iter().map(|inside| inside[kind]).sum::<i64>(), *number);
            }
        }
        assert_eq!(found.map(|found| price(&found).expect("a bin is too full")), least);
    }

    /// Against every order of the jobs, each started as early as that order allows.
    #[hegel::test(test_cases = 100)]
    fn the_planted_schedule_is_optimal(tc: TestCase) {
        fn least(jobs: &[Job], span: i64, order: &mut Vec<usize>, starts: &mut Vec<i64>) -> i64 {
            if order.len() == jobs.len() {
                let end = order.iter().zip(&*starts).map(|(job, start)| start + jobs[*job].length).max().unwrap();
                return order.iter().zip(&*starts).map(|(job, start)| jobs[*job].cost(*start)).sum::<i64>() + span * end;
            }
            let mut best = i64::MAX;
            for next in 0..jobs.len() {
                if order.contains(&next) {
                    continue;
                }
                let after = order.iter().zip(&*starts).map(|(job, start)| start + jobs[*job].until(&jobs[next]));
                let start = after.fold(jobs[next].release, i64::max);
                order.push(next);
                starts.push(start);
                best = best.min(least(jobs, span, order, starts));
                order.pop();
                starts.pop();
            }
            best
        }
        let draw = Draw::seeded(&tc, 1, Draw::sized(&tc, 1).int(0, i64::MAX) as u64);
        let jobs: Vec<Job> = (0..draw.int(1, 5))
            .map(|_| Job {
                release: draw.int(0, 12),
                length: draw.int(0, 6),
                place: draw.int(0, 5),
                weight: draw.int(0, 9),
                late: draw.int(0, 9),
                due: draw.int(0, 20),
            })
            .collect();
        let span = draw.int(0, 9);
        let starts = best_schedule(&jobs, span);
        let end = jobs.iter().zip(&starts).map(|(job, start)| start + job.length).max().unwrap();
        let cost = jobs.iter().zip(&starts).map(|(job, start)| job.cost(*start)).sum::<i64>() + span * end;
        assert_eq!(cost, least(&jobs, span, &mut Vec::new(), &mut Vec::new()));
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
