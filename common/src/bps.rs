//! Basis points: the shared denominator and the helpers that apply a rate.
//!
//! A basis point is one hundredth of a percent, so [`BPS_DENOMINATOR`] basis
//! points is exactly 100%. Every contract in the workspace expresses rates in
//! basis points, and every one of them divides by the same denominator; it is
//! defined here and nowhere else, so no crate spells the number inline.
//!
//! Amount arithmetic goes through the helpers below. Each helper names the
//! rounding direction it applies, so a reviewer never has to infer from the
//! expression whether a remainder was dropped or carried, and each returns
//! `None` on overflow instead of panicking.

/// The basis-point denominator: `BPS_DENOMINATOR` bps == 100%.
pub const BPS_DENOMINATOR: u32 = 10_000; // allow-bps-literal: the one definition

/// [`BPS_DENOMINATOR`] as a `u64`, for arithmetic that has already been widened.
pub const BPS_DENOMINATOR_U64: u64 = BPS_DENOMINATOR as u64;

/// [`BPS_DENOMINATOR`] as a `u128`, for share and participation ratios.
pub const BPS_DENOMINATOR_U128: u128 = BPS_DENOMINATOR as u128;

/// [`BPS_DENOMINATOR`] as an `i128`, the amount type used across the workspace.
pub const BPS_DENOMINATOR_I128: i128 = BPS_DENOMINATOR as i128;

/// Returns `true` when `bps` is a valid rate, i.e. at most 100%.
pub const fn is_valid_bps(bps: u32) -> bool {
    bps <= BPS_DENOMINATOR
}

/// `amount * bps / BPS_DENOMINATOR`, rounded down (the remainder is dropped).
pub const fn checked_mul_bps_floor_u32(amount: u32, bps: u32) -> Option<u32> {
    match amount.checked_mul(bps) {
        Some(scaled) => Some(scaled / BPS_DENOMINATOR),
        None => None,
    }
}

/// `amount * bps / BPS_DENOMINATOR`, rounded up (any remainder costs one unit).
pub const fn checked_mul_bps_ceil_u32(amount: u32, bps: u32) -> Option<u32> {
    match amount.checked_mul(bps) {
        Some(scaled) => {
            let quotient = scaled / BPS_DENOMINATOR;
            let remainder = scaled % BPS_DENOMINATOR;
            if remainder == 0 {
                Some(quotient)
            } else {
                Some(quotient + 1)
            }
        }
        None => None,
    }
}

/// `amount * bps / BPS_DENOMINATOR`, rounded down (the remainder is dropped).
pub const fn checked_mul_bps_floor_u64(amount: u64, bps: u64) -> Option<u64> {
    match amount.checked_mul(bps) {
        Some(scaled) => Some(scaled / BPS_DENOMINATOR_U64),
        None => None,
    }
}

/// `amount * bps / BPS_DENOMINATOR`, rounded up (any remainder costs one unit).
pub const fn checked_mul_bps_ceil_u64(amount: u64, bps: u64) -> Option<u64> {
    match amount.checked_mul(bps) {
        Some(scaled) => {
            let quotient = scaled / BPS_DENOMINATOR_U64;
            let remainder = scaled % BPS_DENOMINATOR_U64;
            if remainder == 0 {
                Some(quotient)
            } else {
                Some(quotient + 1)
            }
        }
        None => None,
    }
}

/// `amount * bps / BPS_DENOMINATOR`, rounded down (the remainder is dropped).
pub const fn checked_mul_bps_floor_u128(amount: u128, bps: u128) -> Option<u128> {
    match amount.checked_mul(bps) {
        Some(scaled) => Some(scaled / BPS_DENOMINATOR_U128),
        None => None,
    }
}

/// `amount * bps / BPS_DENOMINATOR`, rounded up (any remainder costs one unit).
pub const fn checked_mul_bps_ceil_u128(amount: u128, bps: u128) -> Option<u128> {
    match amount.checked_mul(bps) {
        Some(scaled) => {
            let quotient = scaled / BPS_DENOMINATOR_U128;
            let remainder = scaled % BPS_DENOMINATOR_U128;
            if remainder == 0 {
                Some(quotient)
            } else {
                Some(quotient + 1)
            }
        }
        None => None,
    }
}

/// `amount * bps / BPS_DENOMINATOR`, rounded down (truncated toward zero, so a
/// remainder never reaches the caller and a negative remainder moves toward
/// zero rather than away from it).
pub const fn checked_mul_bps_floor_i128(amount: i128, bps: i128) -> Option<i128> {
    match amount.checked_mul(bps) {
        Some(scaled) => Some(scaled / BPS_DENOMINATOR_I128),
        None => None,
    }
}

/// `amount * bps / BPS_DENOMINATOR`, rounded up (a positive remainder adds one
/// unit; a negative remainder is already the upper of the two integers).
pub const fn checked_mul_bps_ceil_i128(amount: i128, bps: i128) -> Option<i128> {
    match amount.checked_mul(bps) {
        Some(scaled) => {
            let quotient = scaled / BPS_DENOMINATOR_I128;
            let remainder = scaled % BPS_DENOMINATOR_I128;
            if remainder > 0 {
                Some(quotient + 1)
            } else {
                Some(quotient)
            }
        }
        None => None,
    }
}

/// `part * BPS_DENOMINATOR / total`, rounded down: the share of `total` held by
/// `part`, expressed in basis points. Returns `None` on overflow or when `total`
/// is zero.
pub const fn checked_ratio_to_bps_floor_u128(part: u128, total: u128) -> Option<u128> {
    if total == 0 {
        return None;
    }
    match part.checked_mul(BPS_DENOMINATOR_U128) {
        Some(scaled) => Some(scaled / total),
        None => None,
    }
}

/// `part * BPS_DENOMINATOR / total`, rounded down, for signed amounts. Returns
/// `None` on overflow or when `total` is zero.
pub const fn checked_ratio_to_bps_floor_i128(part: i128, total: i128) -> Option<i128> {
    if total == 0 {
        return None;
    }
    match part.checked_mul(BPS_DENOMINATOR_I128) {
        Some(scaled) => Some(scaled / total),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denominator_is_one_hundred_percent() {
        assert_eq!(BPS_DENOMINATOR, 10_000);
        assert!(is_valid_bps(BPS_DENOMINATOR));
        assert!(!is_valid_bps(BPS_DENOMINATOR + 1));
    }

    #[test]
    fn floor_matches_the_inline_formula() {
        for amount in [0i128, 1, 7, 1_234, 999_999, i128::from(u32::MAX)] {
            for bps in [0i128, 1, 25, 2_500, 9_999, 10_000] {
                assert_eq!(
                    checked_mul_bps_floor_i128(amount, bps),
                    amount.checked_mul(bps).map(|scaled| scaled / 10_000)
                );
            }
        }
    }

    #[test]
    fn floor_i128_truncates_toward_zero() {
        assert_eq!(checked_mul_bps_floor_i128(-1, 5_000), Some(0));
        assert_eq!(checked_mul_bps_floor_i128(-3, 5_000), Some(-1));
        assert_eq!(checked_mul_bps_floor_i128(3, 5_000), Some(1));
    }

    #[test]
    fn ceil_i128_covers_the_remainder() {
        assert_eq!(checked_mul_bps_ceil_i128(3, 5_000), Some(2));
        assert_eq!(checked_mul_bps_ceil_i128(-3, 5_000), Some(-1));
        assert_eq!(checked_mul_bps_ceil_i128(2, 5_000), Some(1));
    }

    #[test]
    fn unsigned_helpers_agree_with_the_inline_formula() {
        assert_eq!(
            checked_mul_bps_floor_u32(1_999, 33),
            Some((1_999u32 * 33) / BPS_DENOMINATOR)
        );
        assert_eq!(
            checked_mul_bps_floor_u64(1_999, 33),
            Some((1_999u64 * 33) / BPS_DENOMINATOR_U64)
        );
        assert_eq!(
            checked_mul_bps_floor_u128(1_999, 33),
            Some((1_999u128 * 33) / BPS_DENOMINATOR_U128)
        );
        assert_eq!(
            checked_mul_bps_ceil_u32(1_999, 33),
            checked_mul_bps_ceil_u64(1_999, 33).map(|v| v as u32)
        );
    }

    #[test]
    fn ceil_rounds_up_only_when_a_remainder_exists() {
        assert_eq!(
            checked_mul_bps_ceil_u32(400, 25),
            checked_mul_bps_floor_u32(400, 25)
        );
        assert_eq!(checked_mul_bps_ceil_u32(1, 1), Some(1));
    }

    #[test]
    fn overflow_is_reported_not_wrapped() {
        assert_eq!(checked_mul_bps_floor_u32(u32::MAX, 2), None);
        assert_eq!(checked_mul_bps_floor_i128(i128::MAX, 2), None);
        assert_eq!(checked_mul_bps_ceil_u64(u64::MAX, 2), None);
    }

    #[test]
    fn ratio_helpers_return_basis_points() {
        assert_eq!(checked_ratio_to_bps_floor_u128(1, 4), Some(2_500));
        assert_eq!(checked_ratio_to_bps_floor_u128(1, 3), Some(3_333));
        assert_eq!(checked_ratio_to_bps_floor_u128(1, 0), None);
        assert_eq!(checked_ratio_to_bps_floor_i128(1, 4), Some(2_500));
        assert_eq!(checked_ratio_to_bps_floor_i128(0, 4), Some(0));
    }
}
