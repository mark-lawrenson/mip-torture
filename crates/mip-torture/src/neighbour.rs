//! Neighbours: drawn changes that make another instance out of a corpus file.
//!
//! A corpus is public and finite, so a solver could be fitted to it, or know its
//! files by heart: a rewrite keeps the optimum, and an optimum can be remembered.
//! A neighbour does not keep it. What a solver is gated and timed on is then drawn
//! from the seed, out of more instances around each file than anyone can enumerate.
//!
//! Each change keeps the stored point of the file feasible, so the proof that
//! `mip-torture certify` found moves with the instance: the point still bounds the
//! optimum from above, at its value under the new costs.

use crate::case::{Case, Certificates};
use crate::family::Draw;
use mt_kernel::model::Instance;
use mt_kernel::num::{ratio, Ext, Q};
use num_traits::Zero;

/// Changes an instance; the point, if there is one, is feasible before and after.
pub type Change = fn(&mut Instance, Option<&[Q]>, &Draw);

/// The changes a battery may switch on. Each is applied to every corpus case, to a
/// drawn share of its columns or rows. For `fix` and `drop-rows` the share is none
/// half the time; `reprice` always changes costs, so a battery that lists it never
/// gives a solver a file as it is.
pub const NEIGHBOURS: [(&str, Change); 3] = [("reprice", reprice), ("fix", fix), ("drop-rows", drop_rows)];

/// The fewest columns with a cost that `reprice` needs to make another instance of a
/// file. With one such column it only scales the objective, and with a few a draw
/// often touches none: the neighbour would be the file itself, which a solver could
/// know by heart. At twenty, three draws in a thousand at the least share touch none.
pub const REPRICED: usize = 20;

/// Whether `reprice` makes another instance of this one: see `REPRICED`.
pub fn repriced(instance: &Instance) -> bool {
    instance.cols.iter().filter(|col| !col.cost.is_zero()).count() >= REPRICED
}

/// A neighbour of `case` under the drawn changes, with what its point still proves.
pub fn neighbour(case: &Case, changes: &[Change], draw: &Draw) -> Result<Case, String> {
    let mut instance = case.instance.clone();
    for change in changes {
        change(&mut instance, case.certificates.point.as_deref(), draw);
    }
    if instance == case.instance {
        return Ok(case.clone());
    }
    // Only the point is known to survive every change, so only the point is kept.
    let certificates = Certificates { point: case.certificates.point.clone(), ..Certificates::default() };
    Case::certify(&case.family, instance, certificates)
}

/// A number spread evenly over `u64` for each `index`: which columns or rows a change
/// touches follows from one drawn seed, not from a draw per column.
pub fn spread(seed: u64, index: usize) -> u64 {
    let mut state = seed ^ (index as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    state = (state ^ (state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    state = (state ^ (state >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    state ^ (state >> 31)
}

/// Whether `index` is among the `percent` of every hundred that `seed` chooses.
fn chosen(seed: u64, index: usize, percent: u64) -> bool {
    spread(seed, index) % 100 < percent
}

fn seed(draw: &Draw) -> u64 {
    draw.int(0, i64::MAX) as u64
}

/// Fixes a drawn share of the integer columns at their values in the point: the
/// neighbourhood of it that a diving heuristic would search. The point stays
/// feasible, and stays optimal if it was. Half the time the share is none.
fn fix(instance: &mut Instance, point: Option<&[Q]>, draw: &Draw) {
    let (percent, seed) = (draw.pick(&[0, 0, 0, 10, 25, 50]), seed(draw));
    if let Some(point) = point {
        fix_share(instance, point, percent, seed);
    }
}

fn fix_share(instance: &mut Instance, point: &[Q], percent: u64, seed: u64) {
    for (index, (col, value)) in instance.cols.iter_mut().zip(point).enumerate() {
        if col.integer && value.is_integer() && chosen(seed, index, percent) {
            (col.lower, col.upper) = (Ext::Finite(value.clone()), Ext::Finite(value.clone()));
        }
    }
}

/// What a cost may be multiplied by. Positive, so no column changes the side it pulls to.
const FACTORS: [(i64, i64); 5] = [(1, 2), (3, 4), (5, 4), (3, 2), (2, 1)];

/// Multiplies the costs of a drawn share of the columns by a drawn factor each. The
/// feasible set is untouched; which of its points is best is not, and the value of
/// every point that uses a chosen column is another.
fn reprice(instance: &mut Instance, _point: Option<&[Q]>, draw: &Draw) {
    reprice_share(instance, draw.pick(&[25, 50, 100]), seed(draw));
}

fn reprice_share(instance: &mut Instance, percent: u64, seed: u64) {
    for (index, col) in instance.cols.iter_mut().enumerate() {
        if chosen(seed, index, percent) {
            let (above, below) = FACTORS[(spread(seed, index) / 100) as usize % FACTORS.len()];
            col.cost = &col.cost * ratio(above, below);
        }
    }
}

/// Leaves out a drawn share of the rows: a relaxation, in which every feasible point
/// stays feasible. Half the time the share is none.
fn drop_rows(instance: &mut Instance, _point: Option<&[Q]>, draw: &Draw) {
    drop_share(instance, draw.pick(&[0, 0, 0, 2, 5, 10]), seed(draw));
}

fn drop_share(instance: &mut Instance, percent: u64, seed: u64) {
    let mut index = 0;
    instance.rows.retain(|_| {
        index += 1;
        !chosen(seed, index - 1, percent)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::FAMILIES;
    use hegel::TestCase;
    use mt_kernel::audit::{audit, Tier};
    use mt_kernel::cert::{enumerate, Enumerated};
    use mt_kernel::mps;

    fn any_case(draw: &Draw) -> Case {
        let (name, family) = draw.pick(&FAMILIES);
        family(draw).unwrap_or_else(|error| panic!("{name}: {error}"))
    }

    #[test]
    fn a_seed_chooses_about_the_share_it_is_asked_for() {
        for seed in [0, 1, 0xdead_beef] {
            let count = (0..10_000).filter(|index| chosen(seed, *index, 25)).count();
            assert!((2_200..=2_800).contains(&count), "seed {seed} chose {count} of 10000 at 25%");
        }
        assert!((0..1_000).all(|index| !chosen(7, index, 0) && chosen(7, index, 100)));
    }

    #[hegel::test(test_cases = 300)]
    fn every_change_keeps_the_point_feasible_and_the_instance_writable(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        let case = any_case(&draw);
        let Some(point) = case.certificates.point.clone() else {
            return;
        };
        let (_, change) = draw.pick(&NEIGHBOURS);
        let mut instance = case.instance.clone();
        change(&mut instance, Some(&point), &draw);
        instance.validate().unwrap();
        assert_eq!(audit(&instance, &point).tier, Tier::Exact);
        assert_eq!(mps::parse(&mps::write(&instance).unwrap()).unwrap(), instance);
    }

    #[hegel::test(test_cases = 300)]
    fn a_neighbour_keeps_the_proof_of_its_point_and_is_never_the_case_itself_when_costs_can_change(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        let case = any_case(&draw);
        let changes: Vec<Change> = NEIGHBOURS.iter().map(|(_, change)| *change).collect();
        let near = neighbour(&case, &changes, &draw).unwrap();
        assert_eq!(near.family, case.family);
        if let Some(point) = &case.certificates.point {
            assert_eq!(near.certificates.point.as_ref(), Some(point));
            let value = Ext::Finite(near.instance.min_form(&audit(&near.instance, point).objective));
            assert!(near.facts.upper <= value);
        }
        // Every column with a cost is repriced at the least share one time in four on average,
        // so only the certainty is asserted: no costs, no change of costs.
        let costs = |instance: &Instance| instance.cols.iter().map(|col| col.cost.clone()).collect::<Vec<Q>>();
        if costs(&case.instance).iter().all(|cost| cost == &Q::from_integer(0.into())) {
            assert_eq!(costs(&near.instance), costs(&case.instance));
        }
    }

    /// min sum (k + 1) x_k over `costed` columns between 0 and 1, and five more columns without a cost.
    fn costed(costed: usize) -> Instance {
        let cost = |index: usize| if index < costed { format!(" x{index} obj {}\n", index + 1) } else { String::new() };
        let cols: String = (0..costed + 5).map(|index| format!("{} x{index} r 1\n", cost(index))).collect();
        let bounds: String = (0..costed + 5).map(|index| format!(" UP BND x{index} 1\n")).collect();
        mps::parse(&format!("NAME costed\nROWS\n N obj\n G r\nCOLUMNS\n{cols}RHS\n RHS r 1\nBOUNDS\n{bounds}ENDATA\n")).unwrap()
    }

    #[test]
    fn a_file_with_too_few_costs_to_reprice_is_told_apart() {
        assert!(!repriced(&costed(0)) && !repriced(&costed(1)) && !repriced(&costed(19)));
        assert!(repriced(&costed(20)) && repriced(&costed(500)));
        // Why twenty: at the least share a draw leaves 0.75^20 of such files as they are, 3 in 1000.
        // With four columns that have a cost it is 0.75^4, 316 in 1000.
        let unchanged = |instance: &Instance| {
            let left = |seed: &u64| {
                let mut near = instance.clone();
                reprice_share(&mut near, 25, spread(*seed, 0));
                near == *instance
            };
            (0..1000).filter(left).count()
        };
        let (twenty, four) = (unchanged(&costed(20)), unchanged(&costed(4)));
        assert!(twenty <= 10, "{twenty} of 1000 draws left twenty costs as they were");
        assert!((250..=380).contains(&four), "{four} of 1000 draws left four costs as they were");
    }

    /// min sum (k + 1) x_k  s.t.  sum x_k >= 5,  twelve binaries: 15 at x_0..x_4 = 1.
    fn dozen() -> (Instance, Vec<Q>) {
        let cols: String = (0..12).map(|index| format!(" x{index} obj {}\n x{index} r 1\n", index + 1)).collect();
        let bounds: String = (0..12).map(|index| format!(" LO BND x{index} 0\n UP BND x{index} 1\n")).collect();
        let text = format!(
            "NAME dozen\nROWS\n N obj\n G r\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n{cols} MARKER 'MARKER' 'INTEND'\nRHS\n RHS r 5\nBOUNDS\n{bounds}ENDATA\n"
        );
        let point = (0..12).map(|index| ratio(i64::from(index < 5), 1)).collect();
        (mps::parse(&text).unwrap(), point)
    }

    #[test]
    fn repricing_gives_nearly_every_seed_another_instance_and_other_seeds_other_ones() {
        let (instance, _) = dozen();
        let repriced = |percent: u64, seed: u64| {
            let mut near = instance.clone();
            reprice_share(&mut near, percent, seed);
            near
        };
        // At the least share, a quarter, twelve columns are all left alone by 3% of the seeds (0.75^12).
        let untouched = (0..2_000).filter(|seed| repriced(25, *seed) == instance).count();
        assert!(untouched < 100, "{untouched} of 2000 seeds reprice nothing");
        assert!((0..2_000).all(|seed| repriced(100, seed) != instance));
        // The same seed gives the same instance, and what a thousand seeds give is nearly a thousand instances.
        assert_eq!(repriced(50, 7), repriced(50, 7));
        let mut seen: Vec<Vec<Q>> =
            (0..1_000).map(|seed| repriced(100, seed).cols.into_iter().map(|col| col.cost).collect()).collect();
        seen.sort();
        seen.dedup();
        assert!(seen.len() > 990, "1000 seeds gave {} instances", seen.len());
    }

    #[test]
    fn the_shares_are_what_they_say() {
        let (instance, point) = dozen();
        let (mut all, mut none, mut rows) = (instance.clone(), instance.clone(), instance.clone());
        fix_share(&mut all, &point, 100, 3);
        fix_share(&mut none, &point, 0, 3);
        assert!(all
            .cols
            .iter()
            .zip(&point)
            .all(|(col, value)| col.lower == Ext::Finite(value.clone()) && col.upper == col.lower));
        assert_eq!(none, instance);
        drop_share(&mut rows, 100, 3);
        assert!(rows.rows.is_empty() && rows.cols == instance.cols);
        drop_share(&mut none, 0, 3);
        assert_eq!(none, instance);
    }

    #[hegel::test(test_cases = 300)]
    fn fixing_at_an_optimal_point_keeps_the_optimum(tc: TestCase) {
        let draw = Draw::sized(&tc, 1);
        let case = any_case(&draw);
        let Some(Enumerated::Optimal { point, value }) = enumerate(&case.instance, 4096) else {
            return;
        };
        let mut instance = case.instance.clone();
        fix_share(&mut instance, &point, draw.pick(&[100, 50, 10]), seed(&draw));
        let Some(Enumerated::Optimal { value: after, .. }) = enumerate(&instance, 4096) else {
            panic!("an instance fixed at a feasible point has an optimum");
        };
        assert_eq!(after, value);
        // Nothing but bounds moved, and only onto the point.
        for ((before, after), value) in case.instance.cols.iter().zip(&instance.cols).zip(&point) {
            let fixed = after.lower == Ext::Finite(value.clone()) && after.upper == after.lower && after.integer;
            assert!(before == after || (fixed && before.cost == after.cost && before.name == after.name));
        }
        assert_eq!(instance.rows, case.instance.rows);
    }

    #[hegel::test(test_cases = 300)]
    fn repricing_touches_nothing_but_costs_and_never_their_sign(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        let case = any_case(&draw);
        let mut instance = case.instance.clone();
        reprice_share(&mut instance, draw.pick(&[100, 50, 25]), seed(&draw));
        let factors: Vec<Q> = [(1, 1), (1, 2), (3, 4), (5, 4), (3, 2), (2, 1)].iter().map(|(a, b)| ratio(*a, *b)).collect();
        for (before, after) in case.instance.cols.iter().zip(&mut instance.cols) {
            assert!(factors.iter().any(|factor| &before.cost * factor == after.cost));
            after.cost = before.cost.clone();
        }
        assert_eq!(instance, case.instance);
    }

    #[hegel::test(test_cases = 300)]
    fn dropping_rows_leaves_a_subsequence_of_them_and_the_columns_alone(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        let case = any_case(&draw);
        let mut instance = case.instance.clone();
        drop_share(&mut instance, draw.pick(&[100, 10, 2]), seed(&draw));
        let mut originals = case.instance.rows.iter();
        assert!(instance.rows.iter().all(|kept| originals.any(|row| row == kept)));
        assert_eq!(instance.cols, case.instance.cols);
    }
}
