//! Basis point arithmetic shared across contracts.
//!
//! Every fee, royalty, discount and reward path in the workspace expresses
//! shares in basis points where 100% is 10,000. Historically each contract
//! spelled that denominator out inline as `10_000`, which made it easy to drift
//! or to miss one call site. These helpers keep a single denominator and make
//! the rounding direction of each conversion explicit at the call site.

use crate::math::{checked_mul_div, MathError, RoundingDirection};

/// Number of basis points in 100%.
pub const BPS_DENOMINATOR: u32 = 10_000;

/// Largest legal basis point value; equal to 100%.
pub const MAX_BPS: u32 = BPS_DENOMINATOR;

/// Failure modes for basis point math.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BpsError {
    /// The requested share exceeds 100% (`MAX_BPS`).
    OutOfRange,
    /// The multiplication overflowed `i128`.
    Math(MathError),
}

/// Returns `true` when `bps` is a legal share of 100% (`0..=MAX_BPS`).
pub fn is_valid_bps(bps: u32) -> bool {
    bps <= MAX_BPS
}

/// `amount * bps / BPS_DENOMINATOR` rounded **toward zero**.
///
/// This is the historical formula (`amount * 10_000 / 10_000` truncation), so
/// replacing an inline literal with this helper never changes a result.
pub fn bps_of(env: &soroban_sdk::Env, amount: i128, bps: u32) -> Result<i128, BpsError> {
    if !is_valid_bps(bps) {
        return Err(BpsError::OutOfRange);
    }

    // `checked_mul_div` rounds away from zero for `Down` on negative products,
    // so pick the direction that truncates toward zero for either sign.
    let rounding = if amount < 0 {
        RoundingDirection::Up
    } else {
        RoundingDirection::Down
    };

    checked_mul_div(
        env,
        amount,
        i128::from(bps),
        i128::from(BPS_DENOMINATOR),
        rounding,
    )
    .map_err(BpsError::Math)
}

/// `amount * bps / BPS_DENOMINATOR` rounded **away from zero**.
///
/// Use this where a share must never round below the exact value, such as a fee
/// that has to be covered in full.
pub fn bps_of_ceil(env: &soroban_sdk::Env, amount: i128, bps: u32) -> Result<i128, BpsError> {
    if !is_valid_bps(bps) {
        return Err(BpsError::OutOfRange);
    }

    let rounding = if amount < 0 {
        RoundingDirection::Down
    } else {
        RoundingDirection::Up
    };

    checked_mul_div(
        env,
        amount,
        i128::from(bps),
        i128::from(BPS_DENOMINATOR),
        rounding,
    )
    .map_err(BpsError::Math)
}

/// Amount to keep after removing a `bps` share, flooring the deduction.
///
/// `net_after_bps(env, amount, bps)` equals `amount - bps_of(env, amount, bps)`.
pub fn net_after_bps(env: &soroban_sdk::Env, amount: i128, bps: u32) -> Result<i128, BpsError> {
    let share = bps_of(env, amount, bps)?;
    amount
        .checked_sub(share)
        .ok_or(BpsError::Math(MathError::Overflow))
}

/// Complement of `bps` (`MAX_BPS - bps`), or `None` when `bps` is out of range.
pub fn complement_bps(bps: u32) -> Option<u32> {
    MAX_BPS.checked_sub(bps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::Env;

    /// The formula these helpers replace, kept verbatim for equivalence checks.
    fn legacy_share(amount: i128, bps: i128) -> i128 {
        amount * bps / 10_000
    }

    const AMOUNTS: [i128; 7] = [
        0,
        1,
        999,
        10_000,
        123_456_789,
        12_345_678_901_234_567,
        i128::MAX / 10_000,
    ];

    const SHARES: [u32; 9] = [0, 1, 25, 50, 250, 1_000, 2_500, 5_000, MAX_BPS];

    #[test]
    fn bps_of_matches_legacy_formula_for_every_vector() {
        let env = Env::default();
        for amount in AMOUNTS {
            for bps in SHARES {
                assert_eq!(
                    bps_of(&env, amount, bps),
                    Ok(legacy_share(amount, i128::from(bps))),
                    "amount={amount} bps={bps}"
                );
            }
        }
    }

    #[test]
    fn bps_of_ceil_never_rounds_below_the_exact_share() {
        let env = Env::default();
        for amount in AMOUNTS {
            for bps in SHARES {
                let exact = legacy_share(amount, i128::from(bps));
                let ceil = bps_of_ceil(&env, amount, bps).unwrap();
                assert!(ceil >= exact, "amount={amount} bps={bps}");
                assert!(ceil - exact <= 1, "amount={amount} bps={bps}");
            }
        }
    }

    #[test]
    fn bps_of_preserves_the_truncating_sign_behaviour() {
        let env = Env::default();
        assert_eq!(bps_of(&env, -20_001, 5_000), Ok(-10_000));
        assert_eq!(bps_of(&env, -1, 5_000), Ok(0));
        assert_eq!(bps_of_ceil(&env, -20_001, 5_000), Ok(-10_001));
    }

    #[test]
    fn bps_helpers_survive_multiplication_that_overflows_i128() {
        let env = Env::default();
        assert_eq!(bps_of(&env, i128::MAX, MAX_BPS), Ok(i128::MAX));
        assert_eq!(bps_of_ceil(&env, i128::MAX, 1), Ok(i128::MAX / 10_000 + 1));
    }

    #[test]
    fn net_after_bps_removes_the_floored_share() {
        let env = Env::default();
        assert_eq!(net_after_bps(&env, 10_000, 2_500), Ok(7_500));
        assert_eq!(net_after_bps(&env, 1, 2_500), Ok(1));
        assert_eq!(net_after_bps(&env, 999, MAX_BPS), Ok(0));
    }

    #[test]
    fn out_of_range_shares_are_rejected() {
        let env = Env::default();
        assert_eq!(bps_of(&env, 1_000, MAX_BPS + 1), Err(BpsError::OutOfRange));
        assert_eq!(bps_of_ceil(&env, 1_000, 30_000), Err(BpsError::OutOfRange));
        assert!(is_valid_bps(MAX_BPS));
        assert!(!is_valid_bps(MAX_BPS + 1));
    }

    #[test]
    fn complement_bps_reports_the_remaining_share() {
        assert_eq!(complement_bps(2_500), Some(7_500));
        assert_eq!(complement_bps(MAX_BPS), Some(0));
        assert_eq!(complement_bps(MAX_BPS + 1), None);
    }
}
