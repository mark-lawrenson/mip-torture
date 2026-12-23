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
use std::collections::{BTreeSet, HashMap};

/// Changes an instance; the point, if there is one, is feasible before and after. With
/// `whole`, columns of one class (`Classes`) are priced alike.
pub type Change = fn(&mut Instance, Option<&[Q]>, &Draw, bool);

/// The changes a battery may switch on. Each is applied to every corpus case, to a
/// drawn share of its columns or rows. For `fix` and `drop-rows` the share is none
/// half the time; `reprice` always changes costs, so a battery that lists it never
/// gives a solver a file as it is.
pub const NEIGHBOURS: [(&str, Change); 3] = [("reprice", reprice), ("fix", fix), ("drop-rows", drop_rows)];

/// The fewest columns with a cost that `reprice` needs to make another instance of a
/// file, and the fewest classes of them it chooses from: see `priced`. With one such column
/// it only scales the objective, and with a few a draw often touches none: the neighbour
/// would be the file itself, which a solver could know by heart. At twenty, three draws in
/// a thousand at the least share touch none.
pub const REPRICED: usize = 20;

/// Whether `reprice` makes another instance of this one: see `REPRICED`.
pub fn repriced(instance: &Instance) -> bool {
    instance.cols.iter().filter(|col| !col.cost.is_zero()).count() >= REPRICED
}

/// A neighbour of `case` under the drawn changes, with what its point still proves.
pub fn neighbour(case: &Case, changes: &[Change], draw: &Draw, whole: bool) -> Result<Case, String> {
    let mut instance = case.instance.clone();
    for change in changes {
        change(&mut instance, case.certificates.point.as_deref(), draw, whole);
    }
    if instance == case.instance {
        return Ok(case.clone());
    }
    // Only the point is known to survive every change, so only the point is kept.
    let certificates = Certificates { point: case.certificates.point.clone(), ..Certificates::default() };
    Case::certify(&case.family, instance, certificates)
}

/// The neighbour of a file that has this number: other costs, and the same ones on every machine,
/// whatever else its corpus holds. An experiment that solves an instance many times names it so,
/// as `<file>~<number>`.
pub fn numbered(case: &Case, number: u64) -> Result<Case, String> {
    if !repriced(&case.instance) {
        return Err(format!("{} has no neighbours: fewer than {REPRICED} of its columns have a cost", case.family));
    }
    let mut instance = case.instance.clone();
    let whole = instance.cols.iter().any(|col| col.integer);
    reprice_by(&mut instance, SHARES[number as usize % SHARES.len()], spread(number, 0), whole);
    let certificates = Certificates { point: case.certificates.point.clone(), ..Certificates::default() };
    Case::certify(&format!("{}~{number}", case.family), instance, certificates)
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
fn fix(instance: &mut Instance, point: Option<&[Q]>, draw: &Draw, _whole: bool) {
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

/// The class of each column and row, named by its first member. Columns of one class have
/// the same bounds, type and cost, and the same coefficients in rows of the same classes,
/// and likewise for rows: colour refinement, run until it is stable. Interchangeable columns
/// are always in one class. The converse need not hold, and nothing here relies on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classes {
    pub cols: Vec<usize>,
    pub rows: Vec<usize>,
}

impl Classes {
    pub fn of(instance: &Instance) -> Classes {
        Classes::apart(instance, &BTreeSet::new())
    }

    /// The classes when each of the columns `alone` is held to be like no other. What then
    /// stays interchangeable is what was so without moving any of them.
    fn apart(instance: &Instance, alone: &BTreeSet<usize>) -> Classes {
        let mut numbers: HashMap<&Q, u64> = HashMap::new();
        let mut number = |value| {
            let next = numbers.len() as u64;
            *numbers.entry(value).or_insert(next)
        };
        let entries: Vec<Vec<(usize, u64)>> =
            instance.rows.iter().map(|row| row.coefs.iter().map(|(col, coef)| (*col, number(coef))).collect()).collect();
        let mut cols = firsts(instance.cols.iter().enumerate().map(|(index, col)| {
            (alone.contains(&index).then_some(index), col.lower.finite(), col.upper.finite(), col.integer, &col.cost)
        }));
        let mut rows = firsts(instance.rows.iter().map(|row| (row.lower.finite(), row.upper.finite())));
        let mut count = 0;
        loop {
            // What a class sees is a sum of hashes. Two sums that meet by chance leave a class
            // too large, which splits no interchangeable columns.
            let mut seen = vec![0u64; cols.len()];
            let sums: Vec<u64> = entries
                .iter()
                .map(|row| row.iter().fold(0u64, |sum, (col, coef)| sum.wrapping_add(spread(spread(*coef, 1), cols[*col]))))
                .collect();
            rows = firsts(rows.iter().zip(sums));
            for (row, class) in entries.iter().zip(&rows) {
                for (col, coef) in row {
                    seen[*col] = seen[*col].wrapping_add(spread(spread(*coef, 2), *class));
                }
            }
            cols = firsts(cols.iter().zip(seen));
            let found = [&cols, &rows].map(|names| names.iter().enumerate().filter(|(index, first)| index == *first).count());
            if found.iter().sum::<usize>() == count {
                return Classes { cols, rows };
            }
            count = found.iter().sum();
        }
    }
}

/// For each item, the index of the first one equal to it.
fn firsts<T: Eq + std::hash::Hash>(items: impl Iterator<Item = T>) -> Vec<usize> {
    let mut first = HashMap::new();
    items.enumerate().map(|(index, item)| *first.entry(item).or_insert(index)).collect()
}

/// The classes that `reprice` chooses from. A file with fewer than `REPRICED` classes that have a
/// cost is close to one that repricing only scales, so drawn columns are set apart until it
/// has that many. The interchangeable columns that survive are those the drawn ones leave.
fn priced(instance: &Instance, seed: u64) -> Classes {
    let mut alone = BTreeSet::new();
    loop {
        let classes = Classes::apart(instance, &alone);
        let mut sizes: HashMap<usize, usize> = HashMap::new();
        for (class, col) in classes.cols.iter().zip(&instance.cols) {
            if !col.cost.is_zero() {
                *sizes.entry(*class).or_default() += 1;
            }
        }
        let shared: Vec<usize> =
            (0..classes.cols.len()).filter(|index| sizes.get(&classes.cols[*index]).is_some_and(|size| *size > 1)).collect();
        if sizes.len() >= REPRICED || shared.is_empty() {
            return classes;
        }
        alone.insert(shared[spread(!seed, alone.len()) as usize % shared.len()]);
    }
}

/// Multiplies the costs of a drawn share of the columns by a drawn factor each, or with
/// `whole` of the classes of columns, so that what is interchangeable in a file stays so: see
/// `priced`. The feasible set is untouched; which of its points is best is not, and the value
/// of every point that uses a chosen column is another.
fn reprice(instance: &mut Instance, _point: Option<&[Q]>, draw: &Draw, whole: bool) {
    reprice_by(instance, draw.pick(&SHARES), seed(draw), whole);
}

/// How many of every hundred columns get another cost.
const SHARES: [u64; 3] = [25, 50, 100];

fn reprice_by(instance: &mut Instance, percent: u64, seed: u64, whole: bool) {
    if !whole {
        return reprice_share(instance, percent, seed);
    }
    let classes = priced(instance, seed).cols;
    // A draw that chooses no class with a cost would leave the file as it is, so it prices all.
    let touched = classes.iter().zip(&instance.cols).any(|(class, col)| chosen(seed, *class, percent) && !col.cost.is_zero());
    reprice_named(instance, &classes, if touched { percent } else { 100 }, seed);
}

fn reprice_share(instance: &mut Instance, percent: u64, seed: u64) {
    let each: Vec<usize> = (0..instance.cols.len()).collect();
    reprice_named(instance, &each, percent, seed);
}

/// Columns of one name are chosen together and get one factor.
fn reprice_named(instance: &mut Instance, names: &[usize], percent: u64, seed: u64) {
    for (name, col) in names.iter().zip(&mut instance.cols) {
        if chosen(seed, *name, percent) {
            let (above, below) = FACTORS[(spread(seed, *name) / 100) as usize % FACTORS.len()];
            col.cost = &col.cost * ratio(above, below);
        }
    }
}

/// Leaves out a drawn share of the rows: a relaxation, in which every feasible point
/// stays feasible. Half the time the share is none.
fn drop_rows(instance: &mut Instance, _point: Option<&[Q]>, draw: &Draw, _whole: bool) {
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
pub mod tests {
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
        change(&mut instance, Some(&point), &draw, draw.flag());
        instance.validate().unwrap();
        assert_eq!(audit(&instance, &point).tier, Tier::Exact);
        assert_eq!(mps::parse(&mps::write(&instance).unwrap()).unwrap(), instance);
    }

    #[hegel::test(test_cases = 300)]
    fn a_neighbour_keeps_the_proof_of_its_point_and_is_never_the_case_itself_when_costs_can_change(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        let case = any_case(&draw);
        let changes: Vec<Change> = NEIGHBOURS.iter().map(|(_, change)| *change).collect();
        let near = neighbour(&case, &changes, &draw, true).unwrap();
        assert_eq!(near.family, case.family);
        if let Some(point) = &case.certificates.point {
            assert_eq!(near.certificates.point.as_ref(), Some(point));
            let value = Ext::Finite(near.instance.min_form(&audit(&near.instance, point).objective));
            assert!(near.facts.upper <= value);
        }
        // A case with a cost is never given as it is, whatever is drawn.
        let costs = |instance: &Instance| instance.cols.iter().map(|col| col.cost.clone()).collect::<Vec<Q>>();
        let free = costs(&case.instance).iter().all(Zero::is_zero);
        assert_eq!(costs(&near.instance) == costs(&case.instance), free);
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

    /// Two copies of an instance side by side: exchanging them changes nothing.
    pub fn twice(one: &Instance) -> Instance {
        let (mut two, count) = (one.clone(), one.cols.len());
        for col in &one.cols {
            two.cols.push(mt_kernel::model::Col { name: format!("{}_b", col.name), ..col.clone() });
        }
        for row in &one.rows {
            let coefs = row.coefs.iter().map(|(col, coef)| (col + count, coef.clone())).collect();
            two.rows.push(mt_kernel::model::Row { name: format!("{}_b", row.name), coefs, ..row.clone() });
        }
        two
    }

    /// Whether the two halves of an instance made by `twice` can still be exchanged.
    pub fn exchangeable(two: &Instance) -> bool {
        let ((a, b), (above, below)) = (two.cols.split_at(two.cols.len() / 2), two.rows.split_at(two.rows.len() / 2));
        let cols =
            a.iter().zip(b).all(|(a, b)| (&a.lower, &a.upper, a.integer, &a.cost) == (&b.lower, &b.upper, b.integer, &b.cost));
        let moved =
            |row: &mt_kernel::model::Row| row.coefs.iter().map(|(col, coef)| (col + a.len(), coef.clone())).collect::<Vec<_>>();
        cols && above.iter().zip(below).all(|(a, b)| (&a.lower, &a.upper) == (&b.lower, &b.upper) && moved(a) == b.coefs)
    }

    #[hegel::test(test_cases = 300)]
    fn interchangeable_columns_are_in_one_class_and_classes_see_every_difference(tc: TestCase) {
        let draw = Draw::sized(&tc, 3);
        let mut two = twice(&any_case(&draw).instance);
        let classes = Classes::of(&two);
        let half = two.cols.len() / 2;
        assert!((0..half).all(|col| classes.cols[col] == classes.cols[col + half]));
        assert!((0..two.rows.len() / 2).all(|row| classes.rows[row] == classes.rows[row + two.rows.len() / 2]));
        // One cost that no other column has sets its column apart, and with it every row it is in.
        let at = draw.int(0, half as i64 - 1) as usize;
        two.cols[at].cost = ratio(1_000_003, 1);
        let classes = Classes::of(&two);
        assert_eq!(classes.cols.iter().filter(|class| **class == classes.cols[at]).count(), 1);
        for (index, row) in two.rows.iter().enumerate() {
            if row.coefs.iter().any(|(col, _)| *col == at) {
                let alike = (0..two.rows.len()).filter(|other| classes.rows[*other] == classes.rows[index]);
                assert!(alike.into_iter().all(|other| two.rows[other].coefs.iter().any(|(col, _)| *col == at)));
            }
        }
    }

    #[test]
    fn repricing_keeps_copies_interchangeable_and_prices_unlike_columns_as_it_did() {
        // Thirty costs, each twice: thirty classes, so none is split.
        let two = twice(&costed(30));
        for seed in 0..200 {
            let mut near = two.clone();
            let seed = spread(seed, 0);
            reprice_named(&mut near, &priced(&two, seed).cols, 50, seed);
            assert!(near != two && exchangeable(&near), "seed {seed}");
        }
        // Where no two columns are alike, each is a class of its own name, and the draws are what they were.
        assert_eq!(Classes::of(&dozen().0).cols, (0..12).collect::<Vec<_>>());
    }

    #[test]
    fn a_numbered_neighbour_is_always_the_same_one_and_is_another_file() {
        let mut file = twice(&costed(30));
        file.cols.iter_mut().for_each(|col| col.integer = true);
        let case = Case::certify("corpus:two", file, Certificates::default()).unwrap();
        let made: Vec<Case> = (1..=6).map(|number| numbered(&case, number).unwrap()).collect();
        for (index, near) in made.iter().enumerate() {
            assert_eq!(near.family, format!("corpus:two~{}", index + 1));
            assert_eq!(near.instance, numbered(&case, index as u64 + 1).unwrap().instance);
            // Another file each time, of the same rows, and with the symmetry of the first.
            assert!(near.instance != case.instance && near.instance.rows == case.instance.rows && exchangeable(&near.instance));
            assert!(made[..index].iter().all(|other| other.instance != near.instance));
        }
        let few = Case::certify("corpus:few", costed(19), Certificates::default()).unwrap();
        assert!(numbered(&few, 1).unwrap_err().contains("corpus:few has no neighbours"));
    }

    #[test]
    fn a_file_of_few_classes_gets_twenty_prices_and_keeps_the_rest_of_its_symmetry() {
        // Forty columns with one cost and one row: a single class, which repricing would only scale.
        let mut alike = costed(40);
        alike.cols.iter_mut().filter(|col| !col.cost.is_zero()).for_each(|col| col.cost = ratio(1, 1));
        assert_eq!(Classes::of(&alike).cols[..40], [0; 40]);
        for seed in 0..200 {
            let classes = priced(&alike, spread(seed, 0));
            let names: BTreeSet<usize> = classes.cols[..40].iter().copied().collect();
            assert_eq!(names.len(), REPRICED);
            // Nineteen are set apart and twenty-one are left alike.
            let largest = names.iter().map(|name| classes.cols.iter().filter(|class| *class == name).count()).max();
            assert_eq!(largest, Some(21));
        }
        // Other seeds set other columns apart.
        assert_ne!(priced(&alike, 1).cols, priced(&alike, 2).cols);
        // A file with fewer columns than that to price has each priced alone; `repriced` refuses it.
        let few = priced(&twice(&costed(3)), 5).cols;
        assert!([0, 1, 2, 8, 9, 10].iter().all(|col| few.iter().filter(|class| *class == col).count() == 1));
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
