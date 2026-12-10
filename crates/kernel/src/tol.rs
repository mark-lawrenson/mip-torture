//! The tolerances every verdict uses. They are constants of the kernel: no solver,
//! option or battery can change them, and every verdict is judged by the same ones.

use crate::num::{ratio, Q};
use num_traits::{One, Signed};

/// The largest row or bound violation of an accepted point: 1e-6.
pub fn feasibility() -> Q {
    ratio(1, 1_000_000)
}

/// The largest distance of an integer variable from an integer: 1e-5.
pub fn integrality() -> Q {
    ratio(1, 100_000)
}

/// What double-precision arithmetic can add to a violation: 1e-13 of the largest
/// magnitude involved, which is about a thousand rounding errors. A solver that
/// enforces a tolerance in floating point returns points that are a little beyond it
/// in exact arithmetic, such as `0.999999`, whose nearest double misses 1 by 1e-6
/// and 2.9e-17.
pub fn rounding(magnitude: &Q) -> Q {
    ratio(1, 10_000_000_000_000) * Q::one().max(magnitude.clone())
}

/// How far two objective values or bounds may differ before they contradict each
/// other: `max(1e-6, 1e-5 * max(|a|, |b|))`, and room for rounding. A solver that
/// stops when its bound is 1e-6 from its point, in doubles, states a bound that is
/// 1e-6 and 1e-15 from it in exact arithmetic; upstream HiGHS does exactly that.
pub fn objective(a: &Q, b: &Q) -> Q {
    let magnitude = a.abs().max(b.abs());
    ratio(1, 1_000_000).max(ratio(1, 100_000) * &magnitude) + rounding(&magnitude)
}

/// How far a reported objective may be from the exact objective of the reported
/// point, where `scale` is the sum of the absolute terms: `1e-9 * max(1, scale)`.
pub fn arithmetic(scale: &Q) -> Q {
    ratio(1, 1_000_000_000) * Q::one().max(scale.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::q;

    #[test]
    fn objectives_contradict_beyond_the_tolerance_and_its_room_for_rounding() {
        // Small values: 1e-6, and 1e-13 for rounding.
        assert_eq!(objective(&ratio(1, 16), &ratio(-1, 32)), ratio(1, 1_000_000) + ratio(1, 10_000_000_000_000));
        // Large ones: 1e-5 of the larger magnitude, which is 0.03 here, and 1e-13 of it, which is 3e-10.
        assert_eq!(objective(&q(2000), &q(-3000)), ratio(3, 100) + ratio(3, 10_000_000_000));
        assert_eq!(objective(&q(-3000), &q(2000)), objective(&q(2000), &q(-3000)));
    }
}
