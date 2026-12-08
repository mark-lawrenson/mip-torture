//! The exact audit of a point against an instance.

use crate::model::Instance;
use crate::num::{from_f64, Ext, Q};
use crate::tol;
use num_traits::{One, Signed, Zero};

/// How well a point satisfies an instance, from best to worst.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    /// Feasible in exact arithmetic: the point proves a bound on the optimum.
    Exact,
    /// Every violation is within the absolute tolerances, give or take rounding.
    Clean,
    /// Within tolerance only relative to the size of the terms of the violated row.
    Soft,
    /// Not a solution.
    Hard,
}

#[derive(Clone, Debug)]
pub struct Audit {
    pub tier: Tier,
    /// The exact objective value of the point, in the instance's own sense.
    pub objective: Q,
    /// The largest violation of a row or bound.
    pub violation: Q,
    /// The largest violation divided by `max(1, |violated side|, largest |term|)` of its row.
    pub scaled_violation: Q,
    /// The largest distance of an integer variable from an integer.
    pub integrality: Q,
    /// The row or column with the largest scaled violation, if any is violated.
    pub worst: Option<String>,
}

/// The exact values of a reported point, or `None` if it has the wrong length or a
/// value that is not finite.
pub fn exact_point(instance: &Instance, x: &[f64]) -> Option<Vec<Q>> {
    if x.len() != instance.cols.len() {
        return None;
    }
    x.iter().map(|value| from_f64(*value)).collect()
}

/// Audits `x`, which must have one value per column.
pub fn audit(instance: &Instance, x: &[Q]) -> Audit {
    let mut out = Audit {
        tier: Tier::Hard,
        objective: instance.objective(x),
        violation: Q::zero(),
        scaled_violation: Q::zero(),
        integrality: Q::zero(),
        worst: None,
    };
    // Whether every violation is within the absolute tolerance, and within the scaled one.
    let (mut clean, mut soft) = (true, true);
    let mut see = |name: &str, value: &Q, lower: &Ext, upper: &Ext, magnitude: Q| {
        let (excess, side) = match (lower, upper) {
            (Ext::Finite(lower), _) if value < lower => (lower - value, lower.abs()),
            (_, Ext::Finite(upper)) if value > upper => (value - upper, upper.abs()),
            _ => return,
        };
        let scale = Q::one().max(side).max(magnitude);
        clean &= excess <= tol::feasibility() + tol::rounding(&scale);
        soft &= excess <= (tol::feasibility() + tol::rounding(&Q::one())) * &scale;
        let scaled = &excess / scale;
        if scaled > out.scaled_violation {
            out.scaled_violation = scaled;
            out.worst = Some(name.to_string());
        }
        out.violation = excess.max(out.violation.clone());
    };
    for (col, value) in instance.cols.iter().zip(x) {
        see(&col.name, value, &col.lower, &col.upper, value.abs());
    }
    for row in &instance.rows {
        let magnitude = row.coefs.iter().map(|(col, coef)| (coef * &x[*col]).abs()).max().unwrap_or_else(Q::zero);
        see(&row.name, &instance.activity(row, x), &row.lower, &row.upper, magnitude);
    }
    let mut integral = true;
    for (col, value) in instance.cols.iter().zip(x) {
        if col.integer {
            let distance = (value - value.round()).abs();
            integral &= distance <= tol::integrality() + tol::rounding(&value.abs());
            out.integrality = distance.max(out.integrality.clone());
        }
    }
    out.tier = if out.violation.is_zero() && out.integrality.is_zero() {
        Tier::Exact
    } else if integral && clean {
        Tier::Clean
    } else if integral && soft {
        Tier::Soft
    } else {
        Tier::Hard
    };
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mps;
    use crate::num::{q, ratio};

    /// min 3x - y + 7  s.t.  1 <= x + 2y <= 9,  1000x - 1000y <= 500,
    /// x integer in [2, 5],  y in [-3, 4].
    fn instance() -> Instance {
        mps::parse(
            "NAME a\nROWS\n N obj\n G r1\n L r2\nCOLUMNS\n MARKER 'MARKER' 'INTORG'\n x obj 3\n x r1 1\n x r2 1000\n \
             MARKER 'MARKER' 'INTEND'\n y obj -1\n y r1 2\n y r2 -1000\nRHS\n RHS obj -7\n RHS r1 1\n RHS r2 500\nRANGES\n \
             RNG r1 8\nBOUNDS\n LO BND x 2\n UP BND x 5\n LO BND y -3\n UP BND y 4\nENDATA\n",
        )
        .unwrap()
    }

    #[test]
    fn a_point_on_the_boundary_is_exactly_feasible() {
        // r1 = 3 + 5 = 8, r2 = 3000 - 2500 = 500, which is the side itself.
        let audit = audit(&instance(), &[q(3), ratio(5, 2)]);
        assert_eq!(audit.tier, Tier::Exact);
        assert_eq!(audit.objective, ratio(27, 2));
        assert_eq!((audit.violation, audit.scaled_violation, audit.integrality, audit.worst), (q(0), q(0), q(0), None));
        // x on its lower bound and r1 = 2 + 7 = 9 on its upper side.
        assert_eq!(super::audit(&instance(), &[q(2), ratio(7, 2)]).tier, Tier::Exact);
        // y on its upper bound is no violation; r1 = 2 + 8 = 10 is 1 above 9.
        let over = super::audit(&instance(), &[q(2), q(4)]);
        assert_eq!((over.violation, over.worst.as_deref()), (q(1), Some("r1")));
    }

    #[test]
    fn violations_are_measured_exactly_and_scaled_by_their_own_row() {
        // y is 0.5 above its bound of 4: scaled by |y| = 4.5. r1 = 3 + 9 = 12 is 3 above 9: scaled by 9.
        let above = audit(&instance(), &[q(3), ratio(9, 2)]);
        assert_eq!((above.violation, above.scaled_violation), (q(3), ratio(1, 3)));
        assert_eq!(above.worst.as_deref(), Some("r1"));
        // y is 0.25 below -3. r1 = 2 - 6.5 = -4.5 is 5.5 below 1: scaled by 6.5.
        // r2 = 2000 + 3250 = 5250 is 4750 above 500: scaled by its largest term, 3250.
        let below = audit(&instance(), &[q(2), ratio(-13, 4)]);
        assert_eq!((below.violation, below.scaled_violation), (q(4750), ratio(19, 13)));
        assert_eq!(below.worst.as_deref(), Some("r2"));
        // r2 = 3000 - 2499.5 is 0.5 above 500; its largest term is the product 1000 * 3.
        let product = audit(&instance(), &[q(3), ratio(4999, 2000)]);
        assert_eq!((product.violation, product.scaled_violation), (ratio(1, 2), ratio(1, 6000)));
        assert_eq!(product.tier, Tier::Hard);
        // The distance from an integer, whichever side it is on.
        assert_eq!(audit(&instance(), &[ratio(13, 4), q(3)]).integrality, ratio(1, 4));
        assert_eq!(audit(&instance(), &[ratio(15, 4), q(4)]).integrality, ratio(1, 4));
    }

    #[test]
    fn of_equal_violations_the_first_is_named() {
        let text = "NAME t\nROWS\n N obj\nCOLUMNS\n x obj 1\n y obj 1\nRHS\nBOUNDS\n LO BND x 0\n UP BND x 1\n LO BND y 0\n \
                    UP BND y 1\nENDATA\n";
        let audit = audit(&mps::parse(text).unwrap(), &[q(2), q(2)]);
        assert_eq!((audit.scaled_violation, audit.worst.as_deref()), (ratio(1, 2), Some("x")));
    }

    /// The tolerances have room for rounding and for nothing else: 1e-13 of the scale.
    #[test]
    fn a_tolerance_has_room_for_rounding_and_no_more() {
        let tiny = ratio(1, 1_000_000_000_000_000_000);
        let (millionth, rounding) = (ratio(1, 1_000_000), ratio(1, 10_000_000_000_000));
        // Only the bounds: x integer in [2, 5], y in [-3, 4].
        let mut bounds = instance();
        bounds.rows.clear();
        let tier = |x: Q, y: Q| audit(&bounds, &[x, y]).tier;
        // y above its bound of 4 by e: the scale is y itself, so the room is 1e-6 + 1e-13 * (4 + e).
        let edge = (&millionth + &rounding * q(4)) / (q(1) - &rounding);
        assert_eq!(tier(q(2), q(4) + &millionth), Tier::Clean);
        assert_eq!(tier(q(2), q(4) + &edge), Tier::Clean);
        assert_eq!(tier(q(2), q(4) + &edge + &tiny), Tier::Soft);
        // Relative to the scale the room is 1e-6 + 1e-13: e <= (1e-6 + 1e-13) * (4 + e).
        let relative = &millionth + &rounding;
        let edge = q(4) * &relative / (q(1) - &relative);
        assert_eq!(tier(q(2), q(4) + &edge), Tier::Soft);
        assert_eq!(tier(q(2), q(4) + &edge + &tiny), Tier::Hard);
        // Integrality at x = 3: the room is 1e-5 + 1e-13 * x, on either side.
        let hundred_thousandth = ratio(1, 100_000);
        let up = (&hundred_thousandth + &rounding * q(3)) / (q(1) - &rounding);
        assert_eq!(tier(q(3) + &up, q(3)), Tier::Clean);
        assert_eq!(tier(q(3) + &up + &tiny, q(3)), Tier::Hard);
        let down = (&hundred_thousandth + &rounding * q(3)) / (q(1) + &rounding);
        assert_eq!(tier(q(3) - &down, q(3)), Tier::Clean);
        assert_eq!(tier(q(3) - &down - &tiny, q(3)), Tier::Hard);
    }

    /// What a solver that works to 1e-6 in doubles returns: 0.999999 where 1 is asked for.
    #[test]
    fn the_nearest_double_to_a_point_on_the_tolerance_is_accepted() {
        let text =
            "NAME t\nROWS\n N obj\n G r\nCOLUMNS\n x obj 1\n x r 1\nRHS\n RHS r 1\nBOUNDS\n LO BND x 0\n UP BND x 2\nENDATA\n";
        let instance = mps::parse(text).unwrap();
        let at = |x: f64| audit(&instance, &exact_point(&instance, &[x]).unwrap());
        // The double is below 0.999999, so the row is short by a little more than 1e-6.
        assert!(at(0.999999).violation > ratio(1, 1_000_000));
        assert_eq!(at(0.999999).tier, Tier::Clean);
        // Ten parts in a million further is no rounding.
        assert_eq!(at(0.99999899999).tier, Tier::Hard);
    }
}
