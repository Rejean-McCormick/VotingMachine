//! Overflow-safe integer/rational helpers with banker’s rounding (half-to-even).
//!
//! - Pure integer math; no floats, no I/O.
//! - Deterministic across OS/arch.
//! - Rounding only where explicitly allowed (nearest-even).
//!
//! Public API (as specified):
//!   - `simplify`
//!   - `cmp_ratio`
//!   - `ge_percent`
//!   - `round_nearest_even_int`
//!
//! Extra small conveniences (aligned with `lib.rs` outline):
//!   - `Ratio` newtype + `new_ratio_checked`
//!   - `compare_ratio_half_even` (delegates to exact compare)

#![allow(clippy::many_single_char_names)]

use core::cmp::Ordering;

/* --------------------------------- Errors --------------------------------- */

/// Errors for numeric helpers (no I/O, deterministic).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericError {
    ZeroDenominator,
    Overflow,
}

/* --------------------------------- Ratio ---------------------------------- */

/// Exact rational with invariant `den > 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Ratio {
    pub num: i128,
    pub den: i128,
}

impl Ratio {
    /// Construct and normalize sign/reduce by gcd; ensures `den > 0` and gcd(|num|, den) == 1.
    pub fn new_ratio_checked(num: i128, den: i128) -> Result<Self, NumericError> {
        let (n, d) = simplify(num, den)?;
        Ok(Self { num: n, den: d })
    }
}

/* --------------------------------- GCD ------------------------------------ */

#[inline]
fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/* --------------------------- Core helper functions ------------------------- */

/// Normalize sign and reduce by gcd; ensures den > 0.
/// Returns (num, den) with gcd(|num|, den) == 1 and den > 0.
pub fn simplify(num: i128, den: i128) -> Result<(i128, i128), NumericError> {
    if den == 0 {
        return Err(NumericError::ZeroDenominator);
    }
    let divisor = gcd_u128(num.unsigned_abs(), den.unsigned_abs()) as i128;
    let n = num / divisor;
    let d = den / divisor;
    if d < 0 {
        return Ok((
            n.checked_neg().ok_or(NumericError::Overflow)?,
            d.checked_neg().ok_or(NumericError::Overflow)?,
        ));
    }
    Ok((n, d))
}

/// Overflow-safe compare of a/b vs c/d (total order).
/// Uses cross-cancel; if risk of overflow remains, falls back to Euclid/CF.
pub fn cmp_ratio(
    a_num: i128,
    a_den: i128,
    b_num: i128,
    b_den: i128,
) -> Result<Ordering, NumericError> {
    // Normalize
    if a_den == 0 || b_den == 0 {
        return Err(NumericError::ZeroDenominator);
    }

    // Fast sign checks
    let a_neg = a_num != 0 && (a_num < 0) != (a_den < 0);
    let b_neg = b_num != 0 && (b_num < 0) != (b_den < 0);
    if a_neg != b_neg {
        return Ok(if a_neg {
            Ordering::Less
        } else {
            Ordering::Greater
        });
    }
    let ord = cmp_ratio_nonneg(
        a_num.unsigned_abs(),
        a_den.unsigned_abs(),
        b_num.unsigned_abs(),
        b_den.unsigned_abs(),
    );
    Ok(if a_neg { ord.reverse() } else { ord })
}

/// Compare non-negative rationals (an/ad) vs (bn/bd) with overflow safety.
fn cmp_ratio_nonneg(an: u128, ad: u128, bn: u128, bd: u128) -> Ordering {
    // Quick equality path
    if an == bn && ad == bd {
        return Ordering::Equal;
    }

    // Cross-cancel to shrink operands
    let g1 = gcd_u128(an, bn);
    if g1 == 0 {
        return Ordering::Equal;
    }
    let (an, bn) = (an / g1, bn / g1);
    let g2 = gcd_u128(ad, bd);
    let (ad, bd) = (ad / g2, bd / g2);

    // Try cross-multiplication
    if let (Some(lhs), Some(rhs)) = (an.checked_mul(bd), bn.checked_mul(ad)) {
        return lhs.cmp(&rhs);
    }

    // Fallback: continued-fraction / Euclid-based compare
    cmp_by_cf_nonneg(an, ad, bn, bd)
}

/// Continued-fraction style comparison for non-negative rationals, no overflow.
fn cmp_by_cf_nonneg(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    debug_assert!(b > 0 && d > 0);
    loop {
        let qa = a / b;
        let ra = a % b;
        let qc = c / d;
        let rc = c % d;

        if qa != qc {
            return qa.cmp(&qc);
        }
        // Exactness checks
        if ra == 0 && rc == 0 {
            return Ordering::Equal;
        }
        if ra == 0 {
            // a/b == qa; c/d > qc since rc>0
            return Ordering::Less;
        }
        if rc == 0 {
            return Ordering::Greater;
        }
        // Inversion reverses the order, so swap the two operands.
        (a, b, c, d) = (d, rc, b, ra);
    }
}

/// Compare a/b against integer percent p (0..=100) without floats.
/// Returns true iff a/b >= p%.
pub fn ge_percent(a_num: i128, a_den: i128, p: u8) -> Result<bool, NumericError> {
    let ord = cmp_ratio(a_num, a_den, p as i128, 100)?;
    Ok(matches!(ord, Ordering::Greater | Ordering::Equal))
}

/// Banker's rounding of a/b to nearest integer (ties to even).
pub fn round_nearest_even_int(num: i128, den: i128) -> Result<i128, NumericError> {
    let quotient = num.checked_div(den).ok_or(if den == 0 {
        NumericError::ZeroDenominator
    } else {
        NumericError::Overflow
    })?;
    let rem = (num % den).unsigned_abs();
    let half = rem.cmp(&(den.unsigned_abs() - rem));
    if half == Ordering::Greater || (half == Ordering::Equal && quotient % 2 != 0) {
        Ok(quotient + if (num < 0) == (den < 0) { 1 } else { -1 })
    } else {
        Ok(quotient)
    }
}

pub fn new_ratio_checked(num: i128, den: i128) -> Result<Ratio, NumericError> {
    Ratio::new_ratio_checked(num, den)
}

pub fn compare_ratio_half_even(a: &Ratio, b: &Ratio) -> Ordering {
    cmp_ratio(a.num, a.den, b.num, b.den).expect("ratios have nonzero denominators")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ties_round_to_even_for_both_signs() {
        for (num, den, want) in [(5, 2, 2), (7, 2, 4), (-5, 2, -2), (7, -2, -4), (3, 4, 1)] {
            assert_eq!(round_nearest_even_int(num, den), Ok(want));
        }
        assert_eq!(
            round_nearest_even_int(i128::MIN, -1),
            Err(NumericError::Overflow)
        );
        assert_eq!(
            round_nearest_even_int(1, 0),
            Err(NumericError::ZeroDenominator)
        );
    }

    #[test]
    fn exact_comparison_handles_overflow_and_reciprocal_order() {
        let max = i128::MAX;
        assert_eq!(
            cmp_ratio(max, max - 1, max - 1, max - 2),
            Ok(Ordering::Less)
        );
        assert_eq!(cmp_ratio(i128::MIN, -1, max, 1), Ok(Ordering::Greater));
        assert_eq!(cmp_ratio(0, 2, 0, -1), Ok(Ordering::Equal));
    }
}
