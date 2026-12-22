//! Claim-based fallback for failing payouts (#1404).
//!
//! A payout to a secondary recipient can fail for reasons the recipient controls: a
//! missing trustline, or a deauthorised account. Instead of reverting the whole operation,
//! [`pay_or_defer`] records the unpaid amount under the recipient, and the recipient claims
//! it later with [`claim_deferred`]. The claim is authorised by the recipient.
//!
//! Deferred amounts are liabilities of the contract. They are stored per (recipient, token),
//! so a treasury withdrawal must subtract them before it moves funds.

use soroban_sdk::{symbol_short, token, Address, Env};

use crate::extend_key_ttl_to_full_window;
use crate::ContractError;

fn deferred_key(recipient: &Address, token: &Address) -> (soroban_sdk::Symbol, Address, Address) {
    (symbol_short!("defer"), recipient.clone(), token.clone())
}

/// The amount deferred for `recipient` in `token`, or 0.
pub fn get_deferred_payout(env: &Env, recipient: &Address, token: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&deferred_key(recipient, token))
        .unwrap_or(0)
}

/// Pays `amount` from the contract to `recipient`. When the transfer fails, the amount is
/// recorded as deferred instead and the call still succeeds. Returns `true` when paid now.
pub fn pay_or_defer(
    env: &Env,
    token: &Address,
    recipient: &Address,
    amount: i128,
) -> Result<bool, ContractError> {
    if amount <= 0 {
        return Ok(true);
    }
    let client = token::Client::new(env, token);
    let contract = env.current_contract_address();
    match client.try_transfer(&contract, recipient, &amount) {
        Ok(Ok(())) => Ok(true),
        _ => {
            let key = deferred_key(recipient, token);
            let owed = get_deferred_payout(env, recipient, token)
                .checked_add(amount)
                .ok_or(ContractError::Overflow)?;
            env.storage().persistent().set(&key, &owed);
            extend_key_ttl_to_full_window(env, &key);
            env.events().publish(
                (symbol_short!("pay_def"), recipient.clone(), token.clone()),
                amount,
            );
            Ok(false)
        }
    }
}

/// Pays the caller's deferred amount in `token` and clears it. The transfer must succeed:
/// if it fails, the call reverts and the amount stays deferred.
pub fn claim_deferred(
    env: &Env,
    recipient: Address,
    token: Address,
) -> Result<i128, ContractError> {
    recipient.require_auth();
    let owed = get_deferred_payout(env, &recipient, &token);
    if owed <= 0 {
        return Err(ContractError::NotPositiveAmount);
    }
    common::transfer_exact(
        env,
        &token,
        &env.current_contract_address(),
        &recipient,
        owed,
    )
    .map_err(|_| ContractError::UnsupportedToken)?;
    env.storage()
        .persistent()
        .remove(&deferred_key(&recipient, &token));
    env.events().publish(
        (symbol_short!("pay_clm"), recipient.clone(), token.clone()),
        owed,
    );
    Ok(owed)
}
