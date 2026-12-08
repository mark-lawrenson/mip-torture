//! Exact rational numbers and their two text forms: decimal literals and doubles.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

/// An exact rational. Every number in an instance and every verdict comparison uses this type.
pub type Q = BigRational;

pub fn q(n: i64) -> Q {
    Q::from_integer(BigInt::from(n))
}

pub fn ratio(n: i64, d: i64) -> Q {
    Q::new(BigInt::from(n), BigInt::from(d))
}

/// The exact value of a finite double.
pub fn from_f64(x: f64) -> Option<Q> {
    Q::from_float(x)
}

/// An approximation for reports only; never used in a comparison.
pub fn approx(x: &Q) -> f64 {
    x.to_f64().unwrap_or(f64::NAN)
}

/// The exact value of a decimal literal such as `-12.5`, `3`, `.25` or `1.5e-3`.
pub fn parse_decimal(text: &str) -> Option<Q> {
    let (mantissa, exponent) = match text.find(['e', 'E', 'd', 'D']) {
        Some(at) => (&text[..at], text[at + 1..].parse::<i32>().ok()?),
        None => (text, 0),
    };
    let (negative, digits) = match mantissa.as_bytes().first()? {
        b'-' => (true, &mantissa[1..]),
        b'+' => (false, &mantissa[1..]),
        _ => (false, mantissa),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    if !whole.bytes().chain(fraction.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let numerator: BigInt = format!("{whole}{fraction}").parse().ok()?;
    let scale = exponent.checked_sub(i32::try_from(fraction.len()).ok()?)?;
    if scale.unsigned_abs() > 4000 {
        return None;
    }
    let power = BigInt::from(10).pow(scale.unsigned_abs());
    let value = if scale >= 0 { Q::from_integer(numerator * power) } else { Q::new(numerator, power) };
    Some(if negative { -value } else { value })
}

/// The exact value of `n/d`, or of a decimal literal.
pub fn parse_rational(text: &str) -> Option<Q> {
    let Some((numerator, denominator)) = text.split_once('/') else {
        return parse_decimal(text);
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let unsigned = numerator.strip_prefix(['-', '+']).unwrap_or(numerator);
    if !digits(unsigned) || !digits(denominator) || numerator.len() + denominator.len() > 100_000 {
        return None;
    }
    let denominator: BigInt = denominator.parse().ok()?;
    let numerator: BigInt = numerator.strip_prefix('+').unwrap_or(numerator).parse().ok()?;
    (!denominator.is_zero()).then(|| Q::new(numerator, denominator))
}

/// The exact decimal literal of a rational, without an exponent. `None` when the
/// expansion does not terminate, so such a number cannot be written to an MPS file.
pub fn to_decimal(x: &Q) -> Option<String> {
    let (two, five, ten) = (BigInt::from(2), BigInt::from(5), BigInt::from(10));
    let mut rest = x.denom().clone();
    let (mut twos, mut fives) = (0u32, 0u32);
    while (&rest % &two).is_zero() {
        rest /= &two;
        twos += 1;
    }
    while (&rest % &five).is_zero() {
        rest /= &five;
        fives += 1;
    }
    if !rest.is_one() {
        return None;
    }
    let places = twos.max(fives) as usize;
    let scaled = (x.numer().abs() * ten.pow(places as u32)) / x.denom();
    let mut digits = scaled.to_string();
    if digits.len() <= places {
        digits = format!("{}{digits}", "0".repeat(places + 1 - digits.len()));
    }
    let (whole, fraction) = digits.split_at(digits.len() - places);
    let sign = if x.is_negative() { "-" } else { "" };
    Some(if fraction.is_empty() { format!("{sign}{whole}") } else { format!("{sign}{whole}.{fraction}") })
}

/// A value on the extended real line: a bound may be infinite.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ext {
    NegInf,
    Finite(Q),
    PosInf,
}

impl Ext {
    pub fn from_f64(x: f64) -> Option<Ext> {
        if x == f64::INFINITY {
            Some(Ext::PosInf)
        } else if x == f64::NEG_INFINITY {
            Some(Ext::NegInf)
        } else {
            from_f64(x).map(Ext::Finite)
        }
    }

    pub fn finite(&self) -> Option<&Q> {
        match self {
            Ext::Finite(value) => Some(value),
            _ => None,
        }
    }

    /// `scale * self + shift`, for a non-zero scale.
    pub fn affine(&self, scale: &Q, shift: &Q) -> Ext {
        match self {
            Ext::Finite(value) => Ext::Finite(scale * value + shift),
            Ext::PosInf if scale.is_positive() => Ext::PosInf,
            Ext::NegInf if scale.is_positive() => Ext::NegInf,
            Ext::PosInf => Ext::NegInf,
            Ext::NegInf => Ext::PosInf,
        }
    }
}

impl std::fmt::Display for Ext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Ext::NegInf => write!(f, "-inf"),
            Ext::PosInf => write!(f, "+inf"),
            Ext::Finite(value) => write!(f, "{}", approx(value)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_literals_are_exact() {
        assert_eq!(parse_decimal("-12.5"), Some(ratio(-25, 2)));
        assert_eq!(parse_decimal(".25"), Some(ratio(1, 4)));
        assert_eq!(parse_decimal("3."), Some(q(3)));
        assert_eq!(parse_decimal("1.5e-3"), Some(ratio(3, 2000)));
        assert_eq!(parse_decimal("+2E2"), Some(q(200)));
        // 0.1 is one tenth, not the nearest double.
        assert_eq!(parse_decimal("0.1"), Some(ratio(1, 10)));
        assert_ne!(parse_decimal("0.1"), from_f64(0.1));
        for bad in ["", "-", ".", "1e", "1.2.3", "0x10", "inf", "1 "] {
            assert_eq!(parse_decimal(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn rationals_parse_exactly_or_not_at_all() {
        assert_eq!(parse_rational("85/4"), Some(ratio(85, 4)));
        assert_eq!(parse_rational("-25/2"), Some(ratio(-25, 2)));
        assert_eq!(parse_rational("+6/4"), Some(ratio(3, 2)));
        assert_eq!(parse_rational("10"), Some(q(10)));
        assert_eq!(parse_rational("-0.5"), Some(ratio(-1, 2)));
        for bad in ["1/0", "1/-2", "/2", "1/", "1/2/3", "1.5/2", "a/b", ""] {
            assert_eq!(parse_rational(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn decimal_text_is_exact_or_refused() {
        assert_eq!(to_decimal(&ratio(-25, 2)).as_deref(), Some("-12.5"));
        assert_eq!(to_decimal(&ratio(3, 2000)).as_deref(), Some("0.0015"));
        assert_eq!(to_decimal(&q(0)).as_deref(), Some("0"));
        assert_eq!(to_decimal(&q(-70)).as_deref(), Some("-70"));
        assert_eq!(to_decimal(&ratio(1, 1024)).as_deref(), Some("0.0009765625"));
        assert_eq!(to_decimal(&ratio(1, 3)), None);
    }

    #[test]
    fn extended_values_order_and_map() {
        assert!(Ext::NegInf < Ext::Finite(q(-5)) && Ext::Finite(q(-5)) < Ext::PosInf);
        assert_eq!(Ext::PosInf.affine(&q(-2), &q(1)), Ext::NegInf);
        assert_eq!(Ext::Finite(q(3)).affine(&q(-2), &q(1)), Ext::Finite(q(-5)));
        assert_eq!(Ext::from_f64(f64::NAN), None);
    }

    #[test]
    fn the_limits_on_what_is_parsed_are_where_they_are_said_to_be() {
        assert!(parse_decimal("1e4000").is_some() && parse_decimal("1e-4000").is_some());
        assert!(parse_decimal("1e4001").is_none() && parse_decimal("1e-4001").is_none());
        // A fraction of 100,000 characters besides the stroke is read; one more is not.
        let digits = |count: usize| format!("1{}", "0".repeat(count - 1));
        assert!(parse_rational(&format!("1/{}", digits(99_999))).is_some());
        assert!(parse_rational(&format!("1/{}", digits(100_000))).is_none());
        assert!(parse_rational(&format!("{}/1", digits(100_000))).is_none());
        assert!(parse_rational(&format!("{}/{}", digits(50_000), digits(50_000))).is_some());
    }

    #[test]
    fn fifths_and_mixed_denominators_are_written_exactly() {
        assert_eq!(to_decimal(&ratio(1, 5)).as_deref(), Some("0.2"));
        assert_eq!(to_decimal(&ratio(1, 25)).as_deref(), Some("0.04"));
        assert_eq!(to_decimal(&ratio(1, 125)).as_deref(), Some("0.008"));
        assert_eq!(to_decimal(&ratio(3, 40)).as_deref(), Some("0.075"));
        assert_eq!(to_decimal(&ratio(-7, 2)).as_deref(), Some("-3.5"));
        assert_eq!(to_decimal(&ratio(1, 15)), None);
    }

    #[test]
    fn infinities_keep_their_side_or_change_it_with_the_sign_of_the_scale() {
        assert_eq!(Ext::PosInf.affine(&q(2), &q(1)), Ext::PosInf);
        assert_eq!(Ext::NegInf.affine(&q(2), &q(1)), Ext::NegInf);
        assert_eq!(Ext::NegInf.affine(&q(-2), &q(1)), Ext::PosInf);
        assert_eq!(Ext::PosInf.affine(&ratio(-1, 8), &q(0)), Ext::NegInf);
    }

    #[test]
    fn reports_show_values_as_they_are() {
        assert_eq!(approx(&ratio(1, 4)), 0.25);
        assert_eq!(approx(&ratio(-3, 2)), -1.5);
        assert_eq!(format!("{} {} {}", Ext::NegInf, Ext::Finite(ratio(1, 2)), Ext::PosInf), "-inf 0.5 +inf");
    }
}
