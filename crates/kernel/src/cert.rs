//! Certificates: small objects whose exact check proves a bound on the optimum.
//!
//! Bounds are stated in min-form: the scale on which a smaller objective is better
//! (`Instance::min_form`). On it, an infeasible instance has optimum `+inf`.

use crate::model::{Col, Instance, Row};
use crate::num::{Ext, Q};
use num_traits::{Signed, ToPrimitive, Zero};

/// The bounds of a column, rounded inward if it is integer. `None` if no value is left.
fn tight_bounds(col: &Col) -> Option<(Ext, Ext)> {
    if !col.integer {
        return Some((col.lower.clone(), col.upper.clone()));
    }
    let lower = col.lower.finite().map_or(col.lower.clone(), |lower| Ext::Finite(lower.ceil()));
    let upper = col.upper.finite().map_or(col.upper.clone(), |upper| Ext::Finite(upper.floor()));
    (lower <= upper).then_some((lower, upper))
}

/// Weak duality. For every feasible `x`, with `r = cost - A'y`:
/// `cost·x = y·(Ax) + r·x >= sum(y_i * side_i) + min over the box of r·x`,
/// where `side_i` is the lower side of row `i` if `y_i > 0` and the upper side if `y_i < 0`.
fn weak_duality(instance: &Instance, cost: Vec<Q>, y: &[Q]) -> Ext {
    if y.len() != instance.rows.len() {
        return Ext::NegInf;
    }
    let mut total = Q::zero();
    let mut reduced = cost;
    for (row, weight) in instance.rows.iter().zip(y) {
        let side = match (weight.is_positive(), weight.is_negative()) {
            (true, _) => &row.lower,
            (_, true) => &row.upper,
            _ => continue,
        };
        let Ext::Finite(side) = side else {
            return Ext::NegInf;
        };
        total += weight * side;
        for (col, coef) in &row.coefs {
            reduced[*col] -= weight * coef;
        }
    }
    for (col, reduced) in instance.cols.iter().zip(&reduced) {
        let Some((lower, upper)) = tight_bounds(col) else {
            return Ext::PosInf;
        };
        let end = match (reduced.is_positive(), reduced.is_negative()) {
            (true, _) => lower,
            (_, true) => upper,
            _ => continue,
        };
        let Ext::Finite(end) = end else {
            return Ext::NegInf;
        };
        total += reduced * end;
    }
    Ext::Finite(total)
}

/// A proven lower bound on the min-form optimum from one multiplier per row.
/// All-zero multipliers give the bound implied by the column bounds alone.
pub fn dual_bound(instance: &Instance, y: &[Q]) -> Ext {
    let cost = instance.cols.iter().map(|col| instance.min_form(&col.cost)).collect();
    let offset = instance.min_form(&instance.offset);
    match weak_duality(instance, cost, y) {
        Ext::Finite(bound) => Ext::Finite(bound + offset),
        infinite => infinite,
    }
}

/// Whether the multipliers prove that no point satisfies the rows and bounds (Farkas).
pub fn proves_infeasible(instance: &Instance, y: &[Q]) -> bool {
    match weak_duality(instance, vec![Q::zero(); instance.cols.len()], y) {
        Ext::Finite(bound) => bound.is_positive(),
        Ext::PosInf => true,
        Ext::NegInf => false,
    }
}

/// A proof by cases that the optimum is at least some value: the integer points are
/// split by branching, and each part is bounded or shown empty by row multipliers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tree {
    /// Row multipliers that bound this part by weak duality.
    Bound(Vec<Q>),
    /// Row multipliers that prove this part empty.
    Empty(Vec<Q>),
    /// Every integer value of column `col` is at most `at` or at least `at + 1`.
    Branch { col: usize, at: Q, down: Box<Tree>, up: Box<Tree> },
}

/// The lower bound on the min-form optimum that `tree` proves: the least bound of
/// its parts. A tree that is not a proof gives `-inf`.
pub fn tree_bound(instance: &Instance, tree: &Tree) -> Ext {
    part_bound(&mut instance.clone(), tree)
}

fn part_bound(part: &mut Instance, tree: &Tree) -> Ext {
    match tree {
        Tree::Bound(y) => dual_bound(part, y),
        Tree::Empty(y) if proves_infeasible(part, y) => Ext::PosInf,
        Tree::Empty(_) => Ext::NegInf,
        Tree::Branch { col, at, down, up } => {
            // The split covers every value of the column only if both are integers.
            let Some(column) = part.cols.get(*col).filter(|column| column.integer && at.is_integer()) else {
                return Ext::NegInf;
            };
            let (lower, upper) = (column.lower.clone(), column.upper.clone());
            part.cols[*col].upper = upper.clone().min(Ext::Finite(at.clone()));
            let below = part_bound(part, down);
            part.cols[*col].upper = upper;
            part.cols[*col].lower = lower.clone().max(Ext::Finite(at + Q::from_integer(1.into())));
            let above = part_bound(part, up);
            part.cols[*col].lower = lower;
            below.min(above)
        }
    }
}

/// Whether `ray` is a direction along which the instance stays feasible and its
/// objective improves without end: every row and bound that has a finite side does
/// not move toward it, and the min-form cost of the direction is negative.
///
/// Together with one exactly feasible point this proves the instance unbounded.
/// The ray may be fractional on integer columns: some positive multiple of it is
/// integral there, and the point plus whole steps of that multiple stays feasible.
pub fn proves_unbounded(instance: &Instance, ray: &[Q]) -> bool {
    if ray.len() != instance.cols.len() {
        return false;
    }
    let stays = |step: &Q, lower: &Ext, upper: &Ext| {
        !(lower.finite().is_some() && step.is_negative()) && !(upper.finite().is_some() && step.is_positive())
    };
    let cost: Q = instance.cols.iter().zip(ray).map(|(col, step)| instance.min_form(&col.cost) * step).sum();
    cost.is_negative()
        && instance.cols.iter().zip(ray).all(|(col, step)| stays(step, &col.lower, &col.upper))
        && instance.rows.iter().all(|row| stays(&instance.activity(row, ray), &row.lower, &row.upper))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enumerated {
    Infeasible,
    /// A best point and its min-form objective.
    Optimal {
        point: Vec<Q>,
        value: Q,
    },
}

/// Solves a pure integer instance by trying every point of its box. `None` if a
/// column is continuous or unbounded, or the box has more than `limit` points.
pub fn enumerate(instance: &Instance, limit: u64) -> Option<Enumerated> {
    let mut ranges = Vec::with_capacity(instance.cols.len());
    let mut count = 1u64;
    let mut empty = false;
    for col in &instance.cols {
        if !col.integer {
            return None;
        }
        let Some((lower, upper)) = tight_bounds(col) else {
            empty = true;
            continue;
        };
        let (lower, upper) = (lower.finite()?.to_integer().to_i64()?, upper.finite()?.to_integer().to_i64()?);
        count = count.checked_mul(u64::try_from(upper.checked_sub(lower)?.checked_add(1)?).ok()?)?;
        if count > limit {
            return None;
        }
        ranges.push((lower, upper));
    }
    if empty {
        return Some(Enumerated::Infeasible);
    }
    let mut odometer: Vec<i64> = ranges.iter().map(|(lower, _)| *lower).collect();
    let mut best: Option<(Vec<Q>, Q)> = None;
    loop {
        let point: Vec<Q> = odometer.iter().map(|value| Q::from_integer((*value).into())).collect();
        let feasible = instance.rows.iter().all(|row| {
            let activity = Ext::Finite(instance.activity(row, &point));
            row.lower <= activity && activity <= row.upper
        });
        if feasible {
            let value = instance.min_form(&instance.objective(&point));
            if best.as_ref().is_none_or(|(_, incumbent)| value < *incumbent) {
                best = Some((point, value));
            }
        }
        let mut digit = 0;
        loop {
            if digit == odometer.len() {
                return Some(match best {
                    Some((point, value)) => Enumerated::Optimal { point, value },
                    None => Enumerated::Infeasible,
                });
            }
            if odometer[digit] < ranges[digit].1 {
                odometer[digit] += 1;
                break;
            }
            odometer[digit] = ranges[digit].0;
            digit += 1;
        }
    }
}

/// A lower bound on the min-form optimum from a relaxation that falls apart.
///
/// Leaving out the rows marked in `dropped` only adds points, so the optimum of what
/// is left is a lower bound. If the columns then split into groups that share no row,
/// and each group is a pure integer program that `enumerate` solves within `limit`
/// points, that optimum is the sum of the groups' optima. Anything else gives `-inf`.
pub fn separable_bound(instance: &Instance, dropped: &[bool], limit: u64) -> Ext {
    if dropped.len() != instance.rows.len() {
        return Ext::NegInf;
    }
    let kept: Vec<&Row> = instance.rows.iter().zip(dropped).filter(|(_, dropped)| !**dropped).map(|(row, _)| row).collect();
    // The group of a column is named by one of its columns: the end of its chain.
    let mut chain: Vec<usize> = (0..instance.cols.len()).collect();
    fn name(chain: &[usize], mut col: usize) -> usize {
        while chain[col] != col {
            col = chain[col];
        }
        col
    }
    for row in &kept {
        for pair in row.coefs.windows(2) {
            let (a, b) = (name(&chain, pair[0].0), name(&chain, pair[1].0));
            chain[a.max(b)] = a.min(b);
        }
    }
    let mut total = instance.min_form(&instance.offset);
    let mut empty = false;
    for group in 0..instance.cols.len() {
        if chain[group] != group {
            continue;
        }
        let members: Vec<usize> = (0..instance.cols.len()).filter(|col| name(&chain, *col) == group).collect();
        let place = |col: usize| members.binary_search(&col).ok();
        let mut part = Instance {
            name: String::new(),
            objective_name: String::new(),
            sense: instance.sense,
            offset: Q::zero(),
            cols: members.iter().map(|col| instance.cols[*col].clone()).collect(),
            rows: Vec::new(),
        };
        for row in &kept {
            if row.coefs.first().is_some_and(|(col, _)| name(&chain, *col) == group) {
                let Some(coefs) = row.coefs.iter().map(|(col, coef)| Some((place(*col)?, coef.clone()))).collect() else {
                    return Ext::NegInf;
                };
                part.rows.push(Row { coefs, ..(*row).clone() });
            }
        }
        match enumerate(&part, limit) {
            Some(Enumerated::Optimal { value, .. }) => total += value,
            Some(Enumerated::Infeasible) => empty = true,
            None => return Ext::NegInf,
        }
    }
    // A row without columns has activity zero, whatever the point.
    let zero = Ext::Finite(Q::zero());
    if empty || kept.iter().any(|row| row.coefs.is_empty() && !(row.lower <= zero && zero <= row.upper)) {
        return Ext::PosInf;
    }
    Ext::Finite(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mps;
    use crate::num::{q, ratio};

    /// max 5a + 4b + 3c  s.t.  2a + 3b + c <= 5,  4a + b + 2c <= 11,  3a + 4b + 2c <= 8,
    /// a, b, c integer in [0, 3]. The LP optimum (2, 0, 1) with value 13 is integral, and
    /// the LP dual solution (1, 0, 1) proves it: 5 + 8 = 13.
    const KNAPSACKS: &str = "NAME k\nOBJSENSE\n    MAX\nROWS\n N obj\n L r1\n L r2\n L r3\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n \
        a obj 5\n a r1 2\n a r2 4\n a r3 3\n b obj 4\n b r1 3\n b r2 1\n b r3 4\n c obj 3\n c r1 1\n c r2 2\n c r3 2\n \
        MARKER 'MARKER' 'INTEND'\nRHS\n RHS r1 5\n RHS r2 11\n RHS r3 8\nBOUNDS\n LO BND a 0\n UP BND a 3\n LO BND b 0\n \
        UP BND b 3\n LO BND c 0\n UP BND c 3\nENDATA\n";

    #[test]
    fn multipliers_prove_a_bound_only_when_they_are_valid() {
        let instance = mps::parse(KNAPSACKS).unwrap();
        // Min-form optimum is -13. Rows bounded above take multipliers <= 0.
        assert_eq!(dual_bound(&instance, &[q(-1), q(0), q(-1)]), Ext::Finite(q(-13)));
        // Zero multipliers leave the box: -(5 + 4 + 3) * 3.
        assert_eq!(dual_bound(&instance, &[q(0), q(0), q(0)]), Ext::Finite(q(-36)));
        // Weaker multipliers give a weaker, still valid, bound; never a better one than -13.
        assert_eq!(dual_bound(&instance, &[q(-2), q(0), q(-1)]), Ext::Finite(q(-18)));
        // A positive multiplier needs the lower side of a row that has none.
        assert_eq!(dual_bound(&instance, &[q(1), q(0), q(0)]), Ext::NegInf);
        assert_eq!(dual_bound(&instance, &[q(-1), q(0)]), Ext::NegInf);
    }

    #[test]
    fn enumeration_agrees_with_the_dual_proof() {
        let instance = mps::parse(KNAPSACKS).unwrap();
        let Some(Enumerated::Optimal { point, value }) = enumerate(&instance, 64) else {
            panic!("expected an optimum");
        };
        assert_eq!((point, value), (vec![q(2), q(0), q(1)], q(-13)));
        assert_eq!(enumerate(&instance, 63), None);
        let mut tighter = instance.clone();
        tighter.rows[0].lower = Ext::Finite(q(100));
        tighter.rows[0].upper = Ext::PosInf;
        assert_eq!(enumerate(&tighter, 64), Some(Enumerated::Infeasible));
        let mut mixed = instance;
        mixed.cols[1].integer = false;
        assert_eq!(enumerate(&mixed, 64), None);
    }

    #[test]
    fn farkas_multipliers_prove_infeasibility() {
        // x + y <= 1 and x + y >= 2 over x, y in [0, 5].
        let text = "NAME f\nROWS\n N obj\n L r1\n G r2\nCOLUMNS\n x r1 1\n x r2 1\n y r1 1\n y r2 1\nRHS\n RHS r1 1\n RHS r2 2\n\
                    BOUNDS\n LO BND x 0\n UP BND x 5\n LO BND y 0\n UP BND y 5\nENDATA\n";
        let mut instance = mps::parse(text).unwrap();
        assert!(proves_infeasible(&instance, &[q(-1), q(1)]));
        assert!(proves_infeasible(&instance, &[q(-3), q(3)]));
        assert!(!proves_infeasible(&instance, &[q(1), q(-1)]));
        assert!(!proves_infeasible(&instance, &[q(0), q(0)]));
        // The second row alone is infeasible only through the upper bounds: x + y <= 10 >= 2.
        assert!(!proves_infeasible(&instance, &[q(0), q(1)]));
        instance.rows[1].lower = Ext::Finite(q(11));
        assert!(proves_infeasible(&instance, &[q(0), q(1)]));
        // The objective is zero, so the same multipliers bound it below by 11 - (5 + 5) = 1 > 0.
        assert_eq!(dual_bound(&instance, &[q(0), q(1)]), Ext::Finite(q(1)));
    }

    #[test]
    fn a_tree_proves_the_least_bound_of_its_parts_or_nothing() {
        // max x  s.t.  2x <= 3,  x integer in [0, 5]. The LP says 1.5; the answer is 1, so -1 in min-form.
        let text = "NAME b\nOBJSENSE\n    MAX\nROWS\n N obj\n L r\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n x r 2\n \
                    MARKER 'MARKER' 'INTEND'\n y obj 0\nRHS\n RHS r 3\nBOUNDS\n LO BND x 0\n UP BND x 5\n LO BND y 0\n \
                    UP BND y 1\nENDATA\n";
        let instance = mps::parse(text).unwrap();
        let leaf = |y: i64| Box::new(Tree::Bound(vec![q(y)]));
        let empty = |y: i64| Box::new(Tree::Empty(vec![q(y)]));
        let split = |col: usize, at: Q, down, up| Tree::Branch { col, at, down, up };
        // Without branching, the best multiplier (-1/2) proves only the LP bound.
        assert_eq!(tree_bound(&instance, &Tree::Bound(vec![ratio(-1, 2)])), Ext::Finite(ratio(-3, 2)));
        // x <= 1: the box alone gives -1. x >= 2: -(2x <= 3) gives -3 + 2 * 2 = 1 > 0, so the part is empty.
        assert_eq!(tree_bound(&instance, &split(0, q(1), leaf(0), empty(-1))), Ext::Finite(q(-1)));
        // The same split with a bound instead of a refutation is valid but weak: min -x over [2, 5].
        assert_eq!(tree_bound(&instance, &split(0, q(1), leaf(0), leaf(0))), Ext::Finite(q(-5)));
        // A refutation that does not refute proves nothing: x >= 1 is not empty.
        assert_eq!(tree_bound(&instance, &split(0, q(0), leaf(0), empty(-1))), Ext::NegInf);
        // Neither does a split that loses integer points, or one on a continuous column.
        assert_eq!(tree_bound(&instance, &split(0, ratio(1, 2), leaf(0), empty(-1))), Ext::NegInf);
        assert_eq!(tree_bound(&instance, &split(1, q(0), leaf(0), leaf(0))), Ext::NegInf);
        assert_eq!(tree_bound(&instance, &split(7, q(1), leaf(0), empty(-1))), Ext::NegInf);
        // Splitting beyond the bounds leaves an empty part, which needs no multipliers.
        assert_eq!(tree_bound(&instance, &split(0, q(5), leaf(0), leaf(0))), Ext::Finite(q(-5)));
        assert_eq!(
            tree_bound(&instance, &split(0, q(1), leaf(0), Box::new(split(0, q(5), empty(-1), leaf(0))))),
            Ext::Finite(q(-1))
        );
    }

    #[test]
    fn a_ray_proves_unboundedness_only_when_nothing_stops_it() {
        // max x + y  s.t.  x - y <= 1,  x - y >= -3,  x >= 0 integer,  y >= 0.
        // Along (1, 1) both rows stand still and the objective grows by 2 per step.
        let text = "NAME u\nOBJSENSE\n    MAX\nROWS\n N obj\n L r\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n x r 1\n \
                    MARKER 'MARKER' 'INTEND'\n y obj 1\n y r -1\nRHS\n RHS r 1\nRANGES\n RNG r 4\nBOUNDS\n LO BND x 0\n \
                    PL BND x\n LO BND y 0\n PL BND y\nENDATA\n";
        let mut instance = mps::parse(text).unwrap();
        assert!(proves_unbounded(&instance, &[q(1), q(1)]));
        assert!(proves_unbounded(&instance, &[ratio(1, 2), ratio(1, 2)]));
        // (1, 0) leaves the row, (-1, -1) leaves the bounds and worsens the objective, (0, 0) gains nothing.
        assert!(!proves_unbounded(&instance, &[q(1), q(0)]));
        assert!(!proves_unbounded(&instance, &[q(-1), q(-1)]));
        assert!(!proves_unbounded(&instance, &[q(0), q(0)]));
        assert!(!proves_unbounded(&instance, &[q(1)]));
        // An upper bound on either column stops the ray.
        instance.cols[1].upper = Ext::Finite(q(1000));
        assert!(!proves_unbounded(&instance, &[q(1), q(1)]));
        instance.cols[1].upper = Ext::PosInf;
        // Minimising the same objective, the same direction is uphill.
        instance.sense = crate::model::Sense::Min;
        assert!(!proves_unbounded(&instance, &[q(1), q(1)]));
    }

    /// Two knapsacks that share nothing, and a third row that ties them together:
    /// max 3a + 2b  s.t.  2a + 2b <= 3   (a, b binary: best is a alone, 3)
    /// max 4c + 3d + f  s.t.  2c + 2d + f <= 3   (c, d, f binary: best is c and f, 5)
    /// link: a + c <= 1, which cuts off the two best parts together.
    const LINKED: &str = "NAME s\nOBJSENSE\n    MAX\nROWS\n N obj\n L r1\n L r2\n L link\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n \
        a obj 3\n a r1 2\n a link 1\n b obj 2\n b r1 2\n c obj 4\n c r2 2\n c link 1\n d obj 3\n d r2 2\n f obj 1\n f r2 1\n \
        MARKER 'MARKER' 'INTEND'\nRHS\n RHS obj -10\n RHS r1 3\n RHS r2 3\n RHS link 1\nBOUNDS\n BV BND a\n BV BND b\n BV BND c\n BV BND d\n \
        BV BND f\nENDATA\n";

    #[test]
    fn a_relaxation_that_falls_apart_bounds_the_optimum_by_the_sum_of_its_parts() {
        let mut instance = mps::parse(LINKED).unwrap();
        // Without the link: 3 + 5, plus the offset 10, negated for min-form.
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::Finite(q(-18)));
        // The true optimum is worse (b, c and f: 2 + 5 + 10 = 17), found by keeping every row.
        assert_eq!(separable_bound(&instance, &[false, false, false], 32), Ext::Finite(q(-17)));
        // Dropping more is still a relaxation, and a weaker bound: a and b both fit.
        assert_eq!(separable_bound(&instance, &[true, false, true], 8), Ext::Finite(q(-20)));
        assert_eq!(separable_bound(&instance, &[true, true, true], 2), Ext::Finite(q(-23)));
        // Too many points in one group, or flags for another instance, prove nothing.
        assert_eq!(separable_bound(&instance, &[false, false, true], 7), Ext::NegInf);
        assert_eq!(separable_bound(&instance, &[false, false, false], 31), Ext::NegInf);
        assert_eq!(separable_bound(&instance, &[false, false], 8), Ext::NegInf);
        // A continuous column cannot be enumerated.
        instance.cols[4].integer = false;
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::NegInf);
        instance.cols[4].integer = true;
        // One empty group empties the whole, also when it is a row without columns.
        instance.rows[0].lower = Ext::Finite(q(5));
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::PosInf);
        assert_eq!(separable_bound(&instance, &[true, false, true], 8), Ext::Finite(q(-20)));
        instance.rows[0].coefs.clear();
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::PosInf);
    }

    #[test]
    fn an_integer_column_without_an_integer_in_its_bounds_is_infeasible() {
        let text =
            "NAME i\nROWS\n N obj\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n MARKER 'MARKER' 'INTEND'\nRHS\nBOUNDS\n \
                    LO BND x 0.2\n UP BND x 0.8\nENDATA\n";
        let mut instance = mps::parse(text).unwrap();
        assert!(proves_infeasible(&instance, &[]));
        assert_eq!(enumerate(&instance, 10), Some(Enumerated::Infeasible));
        // Inward rounding also tightens the bound: min x over integers in [0.2, 1.8] is 1.
        instance.cols[0].upper = Ext::Finite(ratio(9, 5));
        assert!(!proves_infeasible(&instance, &[]));
        assert_eq!(dual_bound(&instance, &[]), Ext::Finite(q(1)));
    }

    #[test]
    fn a_dual_bound_includes_the_objective_constant() {
        // Maximising with a constant of 7: the optimum is 13 + 7, so -20 in min-form.
        let mut instance = mps::parse(KNAPSACKS).unwrap();
        instance.offset = q(7);
        assert_eq!(dual_bound(&instance, &[q(-1), q(0), q(-1)]), Ext::Finite(q(-20)));
        // Minimising: the constant is added as it stands.
        instance.sense = crate::model::Sense::Min;
        assert_eq!(dual_bound(&instance, &[q(0), q(0), q(0)]), Ext::Finite(q(7)));
    }

    #[test]
    fn of_equally_good_points_enumeration_returns_the_first() {
        // max x + y  s.t.  x + y <= 1, both binary: (1, 0) is reached before (0, 1).
        let text =
            "NAME t\nOBJSENSE\n    MAX\nROWS\n N obj\n L r\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n x r 1\n y obj 1\n \
                    y r 1\n MARKER 'MARKER' 'INTEND'\nRHS\n RHS r 1\nBOUNDS\n BV BND x\n BV BND y\nENDATA\n";
        let found = enumerate(&mps::parse(text).unwrap(), 4);
        assert_eq!(found, Some(Enumerated::Optimal { point: vec![q(1), q(0)], value: q(-1) }));
    }

    #[test]
    fn a_row_without_columns_is_judged_by_zero() {
        let mut instance = mps::parse(LINKED).unwrap();
        instance.rows[0].coefs.clear();
        // 0 <= 3 holds, and without the first knapsack a and b are both taken: 5 + 5 + 10.
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::Finite(q(-20)));
        instance.rows[0].upper = Ext::Finite(q(0));
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::Finite(q(-20)));
        instance.rows[0].upper = Ext::Finite(q(-1));
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::PosInf);
        (instance.rows[0].lower, instance.rows[0].upper) = (Ext::Finite(q(0)), Ext::PosInf);
        assert_eq!(separable_bound(&instance, &[false, false, true], 8), Ext::Finite(q(-20)));
    }
}
