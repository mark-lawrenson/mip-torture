//! An exact rational LP solver, a small branch and bound on top of it, and the
//! polishing of points that are feasible only within tolerance.
//!
//! Nothing here is trusted. It only looks for certificates: an exactly feasible
//! point, a branching tree with row multipliers, a ray. Each one counts only after
//! the kernel has checked it, so a mistake here loses a proof and never makes one.

use mt_kernel::cert::Tree;
use mt_kernel::model::Instance;
use mt_kernel::num::{Ext, Q};
use num_traits::{One, Signed, Zero};

pub type Bounds = Vec<(Ext, Ext)>;

pub enum Lp {
    /// A best point and the row multipliers that prove it best.
    Optimal { x: Vec<Q>, y: Vec<Q> },
    /// Row multipliers that should prove that no point exists.
    Infeasible { y: Vec<Q> },
    /// A feasible point and a direction that improves the objective for ever.
    Unbounded { x: Vec<Q>, ray: Vec<Q> },
    /// Out of pivots.
    GaveUp,
}

enum Step {
    Optimal,
    Unbounded(usize),
    GaveUp,
}

/// A dense simplex tableau over non-negative variables, one artificial variable per
/// equation, with both objective rows carried through every pivot.
struct Tableau {
    /// The equations, then the objective row, then the phase-one objective row.
    rows: Vec<Vec<Q>>,
    basis: Vec<usize>,
    /// How many columns are not artificial.
    vars: usize,
}

impl Tableau {
    fn pivot(&mut self, row: usize, col: usize) {
        let scale = self.rows[row][col].clone();
        let mut pivot_row = std::mem::take(&mut self.rows[row]);
        for value in pivot_row.iter_mut().filter(|value| !value.is_zero()) {
            *value = &*value / &scale;
        }
        for other in self.rows.iter_mut().filter(|other| !other.is_empty()) {
            let factor = other[col].clone();
            if factor.is_zero() {
                continue;
            }
            for (value, pivot) in other.iter_mut().zip(&pivot_row) {
                if !pivot.is_zero() {
                    *value -= &factor * pivot;
                }
            }
        }
        self.rows[row] = pivot_row;
        self.basis[row] = col;
    }

    /// Minimises the objective in row `objective` by Bland's rule, which cannot cycle.
    fn run(&mut self, objective: usize, budget: &mut u64) -> Step {
        let equations = self.basis.len();
        loop {
            let Some(col) = (0..self.vars).find(|col| self.rows[objective][*col].is_negative()) else {
                return Step::Optimal;
            };
            let mut leaving: Option<(usize, Q)> = None;
            for row in 0..equations {
                let entry = &self.rows[row][col];
                if !entry.is_positive() {
                    continue;
                }
                let ratio = self.rows[row].last().map_or_else(Q::zero, |side| side / entry);
                let better = leaving
                    .as_ref()
                    .is_none_or(|(best, least)| ratio < *least || (ratio == *least && self.basis[row] < self.basis[*best]));
                if better {
                    leaving = Some((row, ratio));
                }
            }
            let Some((row, _)) = leaving else {
                return Step::Unbounded(col);
            };
            if *budget == 0 {
                return Step::GaveUp;
            }
            *budget -= 1;
            self.pivot(row, col);
        }
    }
}

/// Minimises the min-form objective of `instance` over its rows and `bounds`,
/// ignoring integrality. `budget` is the number of pivots left.
pub fn lp(instance: &Instance, bounds: &[(Ext, Ext)], budget: &mut u64) -> Lp {
    let rows = instance.rows.len();
    // Column j is shifts[j] plus or minus the non-negative variables in parts[j].
    let mut vars = 0;
    let mut shifts: Vec<Q> = Vec::new();
    let mut parts: Vec<Vec<(usize, bool)>> = Vec::new();
    // Variables with an upper limit, which becomes an equation with a slack of its own.
    let mut limited: Vec<(usize, Q)> = Vec::new();
    for (lower, upper) in bounds {
        let (shift, part) = match (lower.finite(), upper.finite()) {
            (Some(lower), Some(upper)) if lower > upper => return Lp::Infeasible { y: vec![Q::zero(); rows] },
            (Some(lower), Some(upper)) if lower == upper => (lower.clone(), vec![]),
            (Some(lower), Some(upper)) => {
                limited.push((vars, upper - lower));
                (lower.clone(), vec![(vars, false)])
            }
            (Some(lower), None) => (lower.clone(), vec![(vars, false)]),
            (None, Some(upper)) => (upper.clone(), vec![(vars, true)]),
            (None, None) => (Q::zero(), vec![(vars, false), (vars + 1, true)]),
        };
        vars += part.len();
        shifts.push(shift);
        parts.push(part);
    }
    let mut equations: Vec<(Vec<(usize, Q)>, Q)> = Vec::new();
    for row in &instance.rows {
        let mut coefs = Vec::new();
        let mut moved = Q::zero();
        for (col, coef) in &row.coefs {
            moved += coef * &shifts[*col];
            for (var, negated) in &parts[*col] {
                coefs.push((*var, if *negated { -coef } else { coef.clone() }));
            }
        }
        let side = match (row.lower.finite(), row.upper.finite()) {
            (Some(lower), Some(upper)) if lower == upper => lower.clone(),
            (Some(lower), upper) => {
                coefs.push((vars, -Q::one()));
                if let Some(upper) = upper {
                    limited.push((vars, upper - lower));
                }
                vars += 1;
                lower.clone()
            }
            (None, Some(upper)) => {
                coefs.push((vars, Q::one()));
                vars += 1;
                upper.clone()
            }
            (None, None) => return Lp::GaveUp,
        };
        equations.push((coefs, side - moved));
    }
    for (var, width) in limited {
        equations.push((vec![(var, Q::one()), (vars, Q::one())], width));
        vars += 1;
    }

    let count = equations.len();
    let width = vars + count + 1;
    let mut table: Vec<Vec<Q>> = Vec::with_capacity(count + 2);
    // An equation with a negative side is negated, and so are its multipliers afterwards.
    let mut negated = Vec::with_capacity(count);
    for (index, (coefs, side)) in equations.iter().enumerate() {
        let flip = side.is_negative();
        let mut row = vec![Q::zero(); width];
        for (var, coef) in coefs {
            row[*var] = if flip { -coef } else { coef.clone() };
        }
        row[vars + index] = Q::one();
        row[width - 1] = side.abs();
        negated.push(flip);
        table.push(row);
    }
    let mut cost_row = vec![Q::zero(); width];
    for (col, part) in instance.cols.iter().zip(&parts) {
        let cost = instance.min_form(&col.cost);
        for (var, negated) in part {
            cost_row[*var] = if *negated { -&cost } else { cost.clone() };
        }
    }
    let mut phase_one = vec![Q::zero(); width];
    for col in (0..vars).chain([width - 1]) {
        phase_one[col] = -table.iter().fold(Q::zero(), |sum, row| sum + &row[col]);
    }
    table.push(cost_row);
    table.push(phase_one);
    let mut tableau = Tableau { rows: table, basis: (vars..vars + count).collect(), vars };
    let multipliers = |tableau: &Tableau, objective: usize, artificial_cost: Q| -> Vec<Q> {
        // The reduced cost of the artificial of equation i is its cost minus the multiplier of equation i.
        let of = |index: usize| &artificial_cost - &tableau.rows[objective][vars + index];
        (0..rows).map(|index| if negated[index] { -of(index) } else { of(index) }).collect()
    };

    if !matches!(tableau.run(count + 1, budget), Step::Optimal) {
        return Lp::GaveUp;
    }
    if !tableau.rows[count + 1][width - 1].is_zero() {
        return Lp::Infeasible { y: multipliers(&tableau, count + 1, Q::one()) };
    }
    // An artificial variable left in the basis at zero is swapped out, unless its equation is redundant.
    for row in 0..count {
        if tableau.basis[row] >= vars {
            if let Some(col) = (0..vars).find(|col| !tableau.rows[row][*col].is_zero()) {
                tableau.pivot(row, col);
            }
        }
    }
    let step = tableau.run(count, budget);
    let column = |values: &[Q]| -> Vec<Q> {
        let value = |(shift, part): (&Q, &Vec<(usize, bool)>)| {
            part.iter()
                .fold(shift.clone(), |sum, (var, negated)| if *negated { sum - &values[*var] } else { sum + &values[*var] })
        };
        shifts.iter().zip(&parts).map(value).collect()
    };
    let mut values = vec![Q::zero(); vars];
    for row in 0..count {
        if tableau.basis[row] < vars {
            values[tableau.basis[row]] = tableau.rows[row][width - 1].clone();
        }
    }
    let x = column(&values);
    match step {
        Step::GaveUp => Lp::GaveUp,
        Step::Optimal => Lp::Optimal { x, y: multipliers(&tableau, count, Q::zero()) },
        Step::Unbounded(col) => {
            let mut steps = vec![Q::zero(); vars];
            steps[col] = Q::one();
            for row in 0..count {
                if tableau.basis[row] < vars {
                    steps[tableau.basis[row]] = -&tableau.rows[row][col];
                }
            }
            // A direction has no shift: take the difference from the origin of the shifted space.
            let origin = column(&vec![Q::zero(); vars]);
            let ray = column(&steps).into_iter().zip(origin).map(|(moved, origin)| moved - origin).collect();
            Lp::Unbounded { x, ray }
        }
    }
}

/// What a search found. Every field is a candidate certificate for the kernel.
#[derive(Default)]
pub struct Found {
    pub point: Option<Vec<Q>>,
    pub tree: Option<Tree>,
    pub ray: Option<Vec<Q>>,
    /// Whether the search ran to its end, so that the tree should prove the point optimal
    /// (or, without a point, the instance infeasible).
    pub complete: bool,
}

struct Search<'a> {
    instance: &'a Instance,
    pivots: u64,
    nodes: u64,
    best: Option<(Vec<Q>, Q)>,
    ray: Option<Vec<Q>>,
    complete: bool,
}

impl Search<'_> {
    /// The tree for one part. A part that is not explored keeps the bound that the
    /// multipliers of its parent give it, which is weaker but still a bound.
    fn node(&mut self, bounds: &mut Bounds, inherited: &[Q]) -> Tree {
        if self.nodes == 0 {
            self.complete = false;
            return Tree::Bound(inherited.to_vec());
        }
        self.nodes -= 1;
        match lp(self.instance, bounds, &mut self.pivots) {
            Lp::GaveUp => {
                self.complete = false;
                Tree::Bound(inherited.to_vec())
            }
            Lp::Unbounded { ray, .. } => {
                self.complete = false;
                self.ray = Some(ray);
                Tree::Bound(inherited.to_vec())
            }
            Lp::Infeasible { y } => Tree::Empty(y),
            Lp::Optimal { x, y } => {
                let value = self.instance.min_form(&self.instance.objective(&x));
                if self.best.as_ref().is_some_and(|(_, best)| value >= *best) {
                    return Tree::Bound(y);
                }
                let fractional = self.instance.cols.iter().zip(&x).position(|(col, value)| col.integer && !value.is_integer());
                let Some(col) = fractional else {
                    self.best = Some((x, value));
                    return Tree::Bound(y);
                };
                let at = x[col].floor();
                let saved = bounds[col].clone();
                bounds[col].1 = Ext::Finite(at.clone());
                let down = self.node(bounds, &y);
                bounds[col] = (Ext::Finite(&at + Q::one()), saved.1.clone());
                let up = self.node(bounds, &y);
                bounds[col] = saved;
                Tree::Branch { col, at, down: Box::new(down), up: Box::new(up) }
            }
        }
    }
}

fn search(instance: &Instance, nodes: u64) -> (Search<'_>, Tree) {
    // Integer columns only ever take the integers inside their bounds.
    let round =
        |bound: &Ext, up: bool| bound.finite().map_or(bound.clone(), |b| Ext::Finite(if up { b.ceil() } else { b.floor() }));
    let mut bounds: Bounds = instance
        .cols
        .iter()
        .map(|col| {
            if col.integer {
                (round(&col.lower, true), round(&col.upper, false))
            } else {
                (col.lower.clone(), col.upper.clone())
            }
        })
        .collect();
    let mut search = Search { instance, pivots: 200 * nodes, nodes, best: None, ray: None, complete: true };
    let tree = search.node(&mut bounds, &vec![Q::zero(); instance.rows.len()]);
    (search, tree)
}

fn refutes(tree: &Tree) -> bool {
    match tree {
        Tree::Bound(_) => false,
        Tree::Empty(_) => true,
        Tree::Branch { down, up, .. } => refutes(down) && refutes(up),
    }
}

/// Whether `instance` is small enough for a dense rational tableau.
pub fn tractable(instance: &Instance) -> bool {
    instance.cols.len() <= 60 && instance.rows.len() <= 60
}

/// Looks for the optimum of `instance` and its proof, exploring at most `nodes` parts.
pub fn solve(instance: &Instance, nodes: u64) -> Found {
    let (found, tree) = search(instance, nodes);
    let Some(ray) = found.ray else {
        return Found { point: found.best.map(|(point, _)| point), tree: Some(tree), ray: None, complete: found.complete };
    };
    // The relaxation is unbounded. With rational data the instance is then unbounded
    // as soon as it has one feasible point, so look for any: the objective is dropped.
    let mut flat = instance.clone();
    for col in &mut flat.cols {
        col.cost = Q::zero();
    }
    let (feasible, tree) = search(&flat, nodes);
    match feasible.best {
        Some((point, _)) => Found { point: Some(point), tree: None, ray: Some(ray), complete: true },
        // A refutation does not depend on the objective, so it holds for the instance too.
        None if feasible.complete && refutes(&tree) => Found { point: None, tree: Some(tree), ray: None, complete: true },
        None => Found::default(),
    }
}

/// The best exactly feasible point with the integer values that `x` rounds to: what a
/// point that is feasible only within tolerance was trying to be, if such a point exists.
pub fn polish(instance: &Instance, x: &[Q]) -> Lp {
    let fixed = |(col, value): (&mt_kernel::model::Col, &Q)| match col.integer {
        true => (Ext::Finite(value.round()), Ext::Finite(value.round())),
        false => (col.lower.clone(), col.upper.clone()),
    };
    let bounds: Bounds = instance.cols.iter().zip(x).map(fixed).collect();
    lp(instance, &bounds, &mut 2000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::{Draw, FAMILIES};
    use hegel::TestCase;
    use mt_kernel::audit::{audit, Tier};
    use mt_kernel::cert::{proves_unbounded, tree_bound};
    use mt_kernel::mps;
    use mt_kernel::num::{q, ratio};

    /// min x + y  s.t.  x + y >= 1.5,  x integer in [0, 3],  y in [0, 1]: 1.5 at (1, 0.5).
    /// The relaxation is 1.5 at (0.5, 1) or (1.5, 0) too, so the search has to branch or be lucky.
    const GOLD: &str =
        "NAME gold\nROWS\n N obj\n G r\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 1\n x r 1\n MARKER 'MARKER' 'INTEND'\n \
                        y obj 1\n y r 1\nRHS\n RHS r 1.5\nBOUNDS\n LO BND x 0\n UP BND x 3\n LO BND y 0\n UP BND y 1\nENDATA\n";

    #[test]
    fn the_search_proves_a_hand_solved_instance() {
        let instance = mps::parse(GOLD).unwrap();
        let found = solve(&instance, 50);
        assert!(found.complete);
        let point = found.point.unwrap();
        assert_eq!(audit(&instance, &point).tier, Tier::Exact);
        assert_eq!(instance.objective(&point), ratio(3, 2));
        assert_eq!(tree_bound(&instance, &found.tree.unwrap()), Ext::Finite(ratio(3, 2)));
    }

    #[test]
    fn polishing_recovers_the_exact_point_or_admits_there_is_none() {
        let instance = mps::parse(GOLD).unwrap();
        // Near (1, 0.5) but short of the row by 4e-7 and off the integer by 1e-7.
        let Lp::Optimal { x, .. } = polish(&instance, &[ratio(10_000_001, 10_000_000), ratio(4_999_995, 10_000_000)]) else {
            panic!("expected a point");
        };
        assert_eq!(x, vec![q(1), ratio(1, 2)]);
        // With x rounded to 0 the row needs y >= 1.5 > 1.
        assert!(matches!(polish(&instance, &[ratio(1, 10_000_000), q(1)]), Lp::Infeasible { .. }));
    }

    /// Whatever a search returns must check out in the kernel and agree with what the
    /// case's own certificates prove, which were built without any search.
    #[hegel::test(test_cases = 300)]
    fn the_search_agrees_with_what_each_family_proves_by_construction(tc: TestCase) {
        let draw = Draw::sized(&tc, 1);
        let (name, family) = draw.pick(&FAMILIES);
        let case = family(&draw).unwrap_or_else(|error| panic!("{name}: {error}"));
        let instance = &case.instance;
        let found = solve(instance, 300);
        let mut facts = case.facts.clone();
        if let Some(point) = &found.point {
            let audit = audit(instance, point);
            assert_eq!(audit.tier, Tier::Exact, "{name}");
            facts.learn_upper(Ext::Finite(instance.min_form(&audit.objective)));
        }
        if let Some(ray) = &found.ray {
            assert!(found.point.is_some() && proves_unbounded(instance, ray), "{name}");
            facts.learn_upper(Ext::NegInf);
        }
        if let Some(tree) = &found.tree {
            facts.learn_lower(tree_bound(instance, tree));
        }
        assert!(facts.defects().is_empty(), "{name}: {:?}", facts.defects());
        if found.complete {
            assert_eq!(facts.lower, facts.upper, "{name}: a finished search must settle the case");
        }
        // A settled case stays where its own certificates put it.
        if case.facts.lower == case.facts.upper {
            assert_eq!((&facts.lower, &facts.upper), (&case.facts.lower, &case.facts.upper), "{name}");
        }
    }
}
