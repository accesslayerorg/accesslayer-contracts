#![no_std]

use soroban_sdk::{
    contractclient, contracttype, symbol_short, token::TokenClient, Address, Bytes, Env, Symbol,
};

pub mod bps;
pub mod events;
pub mod guard;
pub mod keys;
pub mod limits;
pub mod math;
pub mod time;
pub mod ttl;

/// Error returned when a token transfer delivers a different amount than expected.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsupportedTokenError;

/// Transfers `expected_amount` of `token` from `from` to `to`, measuring the
/// recipient's balance before and after the transfer.
///
/// Returns `Ok(actual_received)` when `actual_received == expected_amount`, or
/// `Err(UnsupportedTokenError)` when the received amount differs (e.g.
/// fee-on-transfer, no-op transfer, or mid-transfer rebase).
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
pub const KEY_RECEIVED_ACK: Symbol = symbol_short!("key_ack");

/// Callback interface for contracts that accept transferred creator keys.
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
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NonPositiveAmountError;

/// Returns `Ok(amount)` when `amount > 0`, otherwise `Err(NonPositiveAmountError)`.
///
/// Zero is rejected: every fund-moving entrypoint in the workspace treats a
/// zero amount as a caller error rather than a no-op.
pub fn require_positive_amount(amount: i128) -> Result<i128, NonPositiveAmountError> {
    if amount > 0 {
        Ok(amount)
    } else {
        Err(NonPositiveAmountError)
    }
}

/// Checks every element of a batch. The first invalid element rejects the
/// whole batch, so callers must check before writing any state.
pub fn require_all_positive(amounts: &[i128]) -> Result<(), NonPositiveAmountError> {
    for amount in amounts {
        require_positive_amount(*amount)?;
    }
    Ok(())
}

/// Canonical fee split configuration across protocol destinations (sum = 10,000 bps).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeeSplit {
    pub treasury_bps: u32,
    pub lp_bps: u32,
    pub staking_bps: u32,
}

/// Canonical fee collection interface for protocol fee routing.
#[contractclient(name = "FeeCollectorClient")]
pub trait FeeCollector {
    fn collect_fee(env: Env, caller: Address, key_id: Address, amount: i128);
}

/// Push-payment callback interface for fee destinations withdrawing from the treasury.
#[contractclient(name = "FeeReceiverClient")]
pub trait FeeReceiver {
    fn receive_fee(env: Env, amount: i128);
}
