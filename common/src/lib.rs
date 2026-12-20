#![no_std]

#[cfg(feature = "soroban")]
use soroban_sdk::{
    contractclient, contracttype, symbol_short, token::TokenClient, Address, Bytes, Env, Symbol,
};

#[cfg(feature = "soroban")]
pub mod events;
#[cfg(feature = "soroban")]
pub mod guard;
#[cfg(feature = "soroban")]
pub mod keys;
#[cfg(feature = "soroban")]
pub mod limits;
#[cfg(feature = "soroban")]
pub mod math;
#[cfg(feature = "soroban")]
pub mod time;
#[cfg(feature = "soroban")]
pub mod ttl;

/// Error returned when a token transfer delivers a different amount than expected.
#[cfg(feature = "soroban")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsupportedTokenError;

/// Transfers `expected_amount` of `token` from `from` to `to`, measuring the
/// recipient's balance before and after the transfer.
///
/// Returns `Ok(actual_received)` when `actual_received == expected_amount`, or
/// `Err(UnsupportedTokenError)` when the received amount differs (e.g.
/// fee-on-transfer, no-op transfer, or mid-transfer rebase).
#[cfg(feature = "soroban")]
pub fn transfer_exact(
    env: &Env,
    token: &Address,
    from: &Address,
    to: &Address,
    expected_amount: i128,
) -> Result<i128, UnsupportedTokenError> {
    let client = TokenClient::new(env, token);
    let balance_before = client.balance(to);
    client.transfer(from, to, &expected_amount);
    let balance_after = client.balance(to);
    let received = balance_after
        .checked_sub(balance_before)
        .ok_or(UnsupportedTokenError)?;
    if received != expected_amount {
        return Err(UnsupportedTokenError);
    }
    Ok(received)
}

/// Acknowledgement required for a key transfer callback to succeed.
#[cfg(feature = "soroban")]
pub const KEY_RECEIVED_ACK: Symbol = symbol_short!("key_ack");

/// Callback interface for contracts that accept transferred creator keys.
#[cfg(feature = "soroban")]
#[contractclient(name = "KeyReceiverClient")]
pub trait KeyReceiver {
    fn on_key_received(
        env: Env,
        from: Address,
        key_id: Address,
        amount: u32,
        data: Bytes,
    ) -> Symbol;
}

/// Error returned when an amount is zero or negative.
#[cfg(feature = "soroban")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NonPositiveAmountError;

/// Returns `Ok(amount)` when `amount > 0`, otherwise `Err(NonPositiveAmountError)`.
///
/// Zero is rejected: every fund-moving entrypoint in the workspace treats a
/// zero amount as a caller error rather than a no-op.
#[cfg(feature = "soroban")]
pub fn require_positive_amount(amount: i128) -> Result<i128, NonPositiveAmountError> {
    if amount > 0 {
        Ok(amount)
    } else {
        Err(NonPositiveAmountError)
    }
}

/// Checks every element of a batch. The first invalid element rejects the
/// whole batch, so callers must check before writing any state.
#[cfg(feature = "soroban")]
pub fn require_all_positive(amounts: &[i128]) -> Result<(), NonPositiveAmountError> {
    for amount in amounts {
        require_positive_amount(*amount)?;
    }
    Ok(())
}

/// Canonical fee split configuration across protocol destinations (sum = 10,000 bps).
#[cfg(feature = "soroban")]
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeeSplit {
    pub treasury_bps: u32,
    pub lp_bps: u32,
    pub staking_bps: u32,
}

/// Canonical fee collection interface for protocol fee routing.
#[cfg(feature = "soroban")]
#[contractclient(name = "FeeCollectorClient")]
pub trait FeeCollector {
    fn collect_fee(env: Env, caller: Address, key_id: Address, amount: i128);
}

/// Push-payment callback interface for fee destinations withdrawing from the treasury.
#[cfg(feature = "soroban")]
#[contractclient(name = "FeeReceiverClient")]
pub trait FeeReceiver {
    fn receive_fee(env: Env, amount: i128);
}

// Shared basis-point constants and checked arithmetic helpers.
//
// All contracts in this workspace represent basis points relative to
// `BPS_DENOMINATOR` (`10_000` = 100%).
//
// Rounding direction is explicit in every helper name:
// - `*_floor_*`: truncates toward zero (equivalent to integer `/` for
//   non-negative inputs).
// - `*_ceil_*`: rounds up toward positive infinity whenever the exact quotient
//   has a non-zero remainder (for non-negative inputs).

/// Basis points representing 100% (`10_000` bps = 100%).
pub const BPS_DENOMINATOR: u32 = 10_000;

/// [`BPS_DENOMINATOR`] widened to `u64`.
pub const BPS_DENOMINATOR_U64: u64 = BPS_DENOMINATOR as u64;

/// [`BPS_DENOMINATOR`] widened to `u128`.
pub const BPS_DENOMINATOR_U128: u128 = BPS_DENOMINATOR as u128;

/// [`BPS_DENOMINATOR`] widened to `i128`.
pub const BPS_DENOMINATOR_I128: i128 = BPS_DENOMINATOR as i128;

/// Returns `true` if `bps` is within the valid inclusive range `0..=BPS_DENOMINATOR`.
#[inline]
pub const fn is_valid_bps(bps: u32) -> bool {
    bps <= BPS_DENOMINATOR
}

/// Computes `floor(amount * bps / BPS_DENOMINATOR)` with checked arithmetic.
///
/// Rounding direction: truncates toward zero (matches `amount * bps / 10_000`).
/// Returns `None` if `amount * bps` overflows `i128`.
#[inline]
pub fn checked_mul_bps_floor_i128(amount: i128, bps: u32) -> Option<i128> {
    amount
        .checked_mul(i128::from(bps))?
        .checked_div(BPS_DENOMINATOR_I128)
}

/// Computes `ceil(amount * bps / BPS_DENOMINATOR)` for non-negative `amount`
/// with checked arithmetic.
///
/// Rounding direction: rounds up toward positive infinity when there is a
/// positive remainder. For negative `amount`, returns `None` to avoid
/// ambiguous ceiling semantics. Returns `None` on overflow.
#[inline]
pub fn checked_mul_bps_ceil_i128(amount: i128, bps: u32) -> Option<i128> {
    if amount < 0 {
        return None;
    }
    let product = amount.checked_mul(i128::from(bps))?;
    let quotient = product.checked_div(BPS_DENOMINATOR_I128)?;
    let remainder = product.checked_rem(BPS_DENOMINATOR_I128)?;
    if remainder > 0 {
        quotient.checked_add(1)
    } else {
        Some(quotient)
    }
}

/// Computes `floor(amount * bps / BPS_DENOMINATOR)` for `u32` operands using a
/// checked `u64` intermediate.
///
/// Rounding direction: truncates toward zero (matches `((amount as u64 * bps as u64) / 10_000) as u32`).
/// Returns `None` if multiplication overflows `u64` or the quotient exceeds `u32::MAX`.
#[inline]
pub fn checked_mul_bps_floor_u32(amount: u32, bps: u32) -> Option<u32> {
    let quotient = u64::from(amount)
        .checked_mul(u64::from(bps))?
        .checked_div(BPS_DENOMINATOR_U64)?;
    u32::try_from(quotient).ok()
}

/// Computes `floor(amount * bps / BPS_DENOMINATOR)` for `u128` operands with
/// checked arithmetic.
///
/// Rounding direction: truncates toward zero (matches `(amount * bps) / 10_000`).
/// Returns `None` if `amount * bps` overflows `u128`.
#[inline]
pub fn checked_mul_bps_floor_u128(amount: u128, bps: u128) -> Option<u128> {
    amount.checked_mul(bps)?.checked_div(BPS_DENOMINATOR_U128)
}

/// Computes `floor(numerator * BPS_DENOMINATOR / denominator)` for `i128`
/// operands with checked arithmetic.
///
/// Rounding direction: truncates toward zero (matches `(numerator * 10_000) / denominator`).
/// Returns `None` if `denominator == 0` or if multiplication/division overflows `i128`.
#[inline]
pub fn checked_ratio_to_bps_floor_i128(numerator: i128, denominator: i128) -> Option<i128> {
    if denominator == 0 {
        return None;
    }
    numerator
        .checked_mul(BPS_DENOMINATOR_I128)?
        .checked_div(denominator)
}

/// Computes `floor(numerator * BPS_DENOMINATOR / denominator)` for `u128`
/// operands with checked arithmetic.
///
/// Rounding direction: truncates toward zero (matches `(numerator * 10_000) / denominator`).
/// Returns `None` if `denominator == 0` or if multiplication overflows `u128`.
#[inline]
pub fn checked_ratio_to_bps_floor_u128(numerator: u128, denominator: u128) -> Option<u128> {
    if denominator == 0 {
        return None;
    }
    numerator
        .checked_mul(BPS_DENOMINATOR_U128)?
        .checked_div(denominator)
}

/// Computes `floor(numerator * BPS_DENOMINATOR / denominator)` as a `u32` with
/// checked arithmetic.
///
/// Rounding direction: truncates toward zero (matches `((numerator * 10_000) / denominator) as u32`).
/// Returns `None` if `denominator == 0`, multiplication overflows `u128`, or the
/// result does not fit in `u32`.
#[inline]
pub fn checked_ratio_to_bps_floor_u32(numerator: u128, denominator: u128) -> Option<u32> {
    let bps = checked_ratio_to_bps_floor_u128(numerator, denominator)?;
    u32::try_from(bps).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_10_000() {
        assert_eq!(BPS_DENOMINATOR, 10_000);
        assert_eq!(BPS_DENOMINATOR_U64, 10_000);
        assert_eq!(BPS_DENOMINATOR_U128, 10_000);
        assert_eq!(BPS_DENOMINATOR_I128, 10_000);
    }

    #[test]
    fn is_valid_bps_bounds() {
        assert!(is_valid_bps(0));
        assert!(is_valid_bps(1));
        assert!(is_valid_bps(5_000));
        assert!(is_valid_bps(BPS_DENOMINATOR));
        assert!(!is_valid_bps(BPS_DENOMINATOR + 1));
        assert!(!is_valid_bps(u32::MAX));
    }

    #[test]
    fn mul_bps_floor_i128_matches_legacy_formula() {
        let amounts = [
            0_i128,
            1,
            2,
            3,
            10,
            99,
            100,
            101,
            777,
            999,
            1_000,
            1_001,
            1_234,
            10_000,
            1_234_567,
            i128::MAX / 10_000,
        ];
        let bps_values = [
            0_u32, 1, 50, 100, 250, 500, 1_000, 1_250, 2_500, 3_333, 5_000, 7_000, 9_999, 10_000,
        ];

        for amount in amounts {
            for bps in bps_values {
                let legacy = (amount * (bps as i128)) / 10_000;
                assert_eq!(
                    checked_mul_bps_floor_i128(amount, bps),
                    Some(legacy),
                    "mismatch for amount={amount}, bps={bps}"
                );
            }
        }
    }

    #[test]
    fn mul_bps_floor_i128_overflow_returns_none() {
        assert_eq!(checked_mul_bps_floor_i128(i128::MAX, 2), None);
        assert_eq!(checked_mul_bps_floor_i128(i128::MAX / 2 + 1, 2), None);
        assert_eq!(checked_mul_bps_floor_i128(i128::MIN, 2), None);
    }

    #[test]
    fn mul_bps_ceil_i128_rounds_up_on_remainder() {
        assert_eq!(checked_mul_bps_ceil_i128(0, 500), Some(0));
        assert_eq!(checked_mul_bps_ceil_i128(1, 1_000), Some(1)); // 0.1 -> 1
        assert_eq!(checked_mul_bps_ceil_i128(10, 1_000), Some(1)); // 1.0 -> 1
        assert_eq!(checked_mul_bps_ceil_i128(999, 1_000), Some(100)); // 99.9 -> 100
        assert_eq!(checked_mul_bps_ceil_i128(1_001, 1_000), Some(101)); // 100.1 -> 101
        assert_eq!(checked_mul_bps_ceil_i128(777, 500), Some(39)); // 38.85 -> 39
        assert_eq!(checked_mul_bps_ceil_i128(1_234, 2_500), Some(309)); // 308.5 -> 309
        assert_eq!(checked_mul_bps_ceil_i128(-1, 500), None);
        assert_eq!(checked_mul_bps_ceil_i128(i128::MAX, 2), None);
    }

    #[test]
    fn mul_bps_floor_u32_matches_legacy_formula() {
        let amounts = [
            0_u32,
            1,
            9,
            10,
            99,
            100,
            999,
            1_000,
            10_000,
            1_000_000,
            u32::MAX,
        ];
        let bps_values = [0_u32, 1, 50, 100, 500, 1_000, 2_500, 5_000, 9_999, 10_000];

        for amount in amounts {
            for bps in bps_values {
                let legacy = ((amount as u64) * (bps as u64) / 10_000) as u32;
                assert_eq!(
                    checked_mul_bps_floor_u32(amount, bps),
                    Some(legacy),
                    "mismatch for amount={amount}, bps={bps}"
                );
            }
        }
    }

    #[test]
    fn mul_bps_floor_u32_overflow_returns_none() {
        assert_eq!(checked_mul_bps_floor_u32(u32::MAX, 20_000), None);
    }

    #[test]
    fn mul_bps_floor_u128_matches_legacy_formula() {
        let cases = [
            (0_u128, 0_u128),
            (5_000, 5_000),
            (10_000, 10_000),
            (999, 3_333),
            (1, 9_999),
            (u32::MAX as u128, u32::MAX as u128),
        ];
        for (a, b) in cases {
            let legacy = (a * b) / 10_000;
            assert_eq!(checked_mul_bps_floor_u128(a, b), Some(legacy));
        }
        assert_eq!(checked_mul_bps_floor_u128(u128::MAX, 2), None);
    }

    #[test]
    fn ratio_to_bps_floor_i128_matches_legacy_formula() {
        let cases = [
            (0_i128, 100_i128),
            (50, 100),
            (100, 100),
            (1, 3),
            (2, 3),
            (3, 3),
            (75, 1_000),
            (1, 10_001),
            (999, 1_000),
        ];
        for (num, den) in cases {
            let legacy = (num * 10_000) / den;
            assert_eq!(checked_ratio_to_bps_floor_i128(num, den), Some(legacy));
        }
        assert_eq!(checked_ratio_to_bps_floor_i128(100, 0), None);
        assert_eq!(checked_ratio_to_bps_floor_i128(i128::MAX, 1), None);
    }

    #[test]
    fn ratio_to_bps_floor_u128_and_u32_match_legacy_formula() {
        let cases = [
            (0_u128, 1_u128),
            (1, 1),
            (1, 2),
            (1, 3),
            (2, 3),
            (50, 200),
            (1_234, 5_678),
            (10_000, 10_000),
        ];
        for (num, den) in cases {
            let legacy = (num * 10_000) / den;
            assert_eq!(checked_ratio_to_bps_floor_u128(num, den), Some(legacy));
            assert_eq!(
                checked_ratio_to_bps_floor_u32(num, den),
                Some(legacy as u32)
            );
        }
        assert_eq!(checked_ratio_to_bps_floor_u128(1, 0), None);
        assert_eq!(checked_ratio_to_bps_floor_u128(u128::MAX, 1), None);
        assert_eq!(
            checked_ratio_to_bps_floor_u32(u32::MAX as u128 + 1, 1),
            None
        );
    }
}
