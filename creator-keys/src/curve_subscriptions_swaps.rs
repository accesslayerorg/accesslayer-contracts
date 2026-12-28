#![cfg_attr(
    not(test),
    deny(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)
)]

use crate::growing_storage::GrowingStorage;
use crate::ContractError;
use common::math::{checked_mul_div, RoundingDirection};
use soroban_sdk::{contracttype, symbol_short, Address, Env, Symbol};

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CurveMigrationProposal {
    pub new_slope: i128,
    pub proposed_at_ledger: u32,
    pub timelock_ledgers: u32,
    pub is_executed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeySubscription {
    pub min_keys_required: u32,
    pub expires_at_ledger: u32,
    pub is_active: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PaymentAssetConfig {
    pub asset: Address,
    pub oracle_rate_xlm_scaled: i128, // 1 Asset = X XLM (scaled by 10^7)
    pub max_slippage_bps: u32,
    pub is_enabled: bool,
}

#[derive(Clone)]
#[contracttype]
pub enum EmdevelopaDataKey {
    CurveMigration(Address),
    Subscription(Address, Address), // (creator, subscriber)
    PaymentAsset(Address),
    PaymentAssetList,
}

pub const CURVE_MIGRATION_PROPOSED_EVENT: Symbol = symbol_short!("mig_prop");
pub const CURVE_MIGRATION_EXECUTED_EVENT: Symbol = symbol_short!("mig_exec");
pub const SUBSCRIPTION_GRANTED_EVENT: Symbol = symbol_short!("sub_grant");
pub const SUBSCRIPTION_RENEWED_EVENT: Symbol = symbol_short!("sub_renew");
pub const ATOMIC_SWAP_EXECUTED_EVENT: Symbol = symbol_short!("swap_exec");
pub const PAYMENT_ASSET_CONFIGURED_EVENT: Symbol = symbol_short!("asset_cfg");

/// #941: Propose bonding curve parameters upgrade with timelock.
pub fn propose_curve_migration(
    env: &Env,
    creator: &Address,
    new_slope: i128,
    timelock_ledgers: u32,
) -> Result<(), ContractError> {
    creator.require_auth();
    if new_slope <= 0 {
        return Err(ContractError::InvalidFeeConfig);
    }

    let proposal = CurveMigrationProposal {
        new_slope,
        proposed_at_ledger: env.ledger().sequence(),
        timelock_ledgers,
        is_executed: false,
    };
    let executes_at = proposal
        .proposed_at_ledger
        .checked_add(timelock_ledgers)
        .ok_or(ContractError::Overflow)?;

    env.growing().set(
        &EmdevelopaDataKey::CurveMigration(creator.clone()),
        &proposal,
    );

    env.events().publish(
        (CURVE_MIGRATION_PROPOSED_EVENT, creator.clone()),
        (new_slope, executes_at),
    );

    Ok(())
}

/// Execute approved curve migration after timelock expires with admin authorization.
pub fn execute_curve_migration(
    env: &Env,
    creator: &Address,
    admin: &Address,
) -> Result<i128, ContractError> {
    admin.require_auth();

    let migration_key = EmdevelopaDataKey::CurveMigration(creator.clone());
    let mut proposal: CurveMigrationProposal = env
        .growing()
        .get(&migration_key)
        .ok_or(ContractError::Unauthorized)?;

    if proposal.is_executed {
        return Err(ContractError::AlreadyRegistered);
    }

    let current_ledger = env.ledger().sequence();
    let executes_at = proposal
        .proposed_at_ledger
        .checked_add(proposal.timelock_ledgers)
        .ok_or(ContractError::Overflow)?;
    if current_ledger < executes_at {
        return Err(ContractError::AllocationLocked);
    }

    proposal.is_executed = true;
    env.growing().set(&migration_key, &proposal);

    env.events().publish(
        (CURVE_MIGRATION_EXECUTED_EVENT, creator.clone()),
        proposal.new_slope,
    );

    Ok(proposal.new_slope)
}

/// #942: Grant key subscription for gated access based on minimum key balance.
pub fn subscribe_key_access(
    env: &Env,
    creator: &Address,
    subscriber: &Address,
    duration_ledgers: u32,
    min_keys: u32,
    subscriber_balance: u32,
) -> Result<u32, ContractError> {
    subscriber.require_auth();
    if subscriber_balance < min_keys {
        return Err(ContractError::InsufficientBalance);
    }

    let sub_key = EmdevelopaDataKey::Subscription(creator.clone(), subscriber.clone());
    let expires_at = env
        .ledger()
        .sequence()
        .checked_add(duration_ledgers)
        .ok_or(ContractError::Overflow)?;

    let sub = KeySubscription {
        min_keys_required: min_keys,
        expires_at_ledger: expires_at,
        is_active: true,
    };

    env.growing().set(&sub_key, &sub);

    env.events().publish(
        (
            SUBSCRIPTION_GRANTED_EVENT,
            creator.clone(),
            subscriber.clone(),
        ),
        expires_at,
    );

    Ok(expires_at)
}

/// Check if user has active subscription and meets balance requirement.
pub fn is_subscribed(
    env: &Env,
    creator: &Address,
    subscriber: &Address,
    subscriber_balance: u32,
) -> bool {
    let sub_key = EmdevelopaDataKey::Subscription(creator.clone(), subscriber.clone());
    if let Some(sub) = env.growing().get::<_, KeySubscription>(&sub_key) {
        if sub.is_active
            && env.ledger().sequence() <= sub.expires_at_ledger
            && subscriber_balance >= sub.min_keys_required
        {
            return true;
        }
    }
    false
}

/// #945: Execute cross-key atomic swap between two parties.
// Eight parameters, over clippy's limit of seven. Allowed rather than
// refactored: this is a pre-existing signature for the atomic-swap feature
// (#945), unrelated to the subscription work that registered this module, and
// reshaping another feature's public signature is not this change's business.
#[allow(clippy::too_many_arguments)]
pub fn execute_atomic_swap(
    env: &Env,
    party_a: &Address,
    key_a: &Address,
    amount_a: u32,
    party_b: &Address,
    key_b: &Address,
    amount_b: u32,
    fee_bps: u32,
) -> Result<(u32, u32), ContractError> {
    party_a.require_auth();
    party_b.require_auth();

    if amount_a == 0 || amount_b == 0 {
        return Err(ContractError::ZeroTransferAmount);
    }
    if key_a == key_b {
        return Err(ContractError::SelfTransfer);
    }
    if fee_bps > common::bps::BPS_DENOMINATOR {
        return Err(ContractError::InvalidFeeConfig);
    }

    let fee_a = checked_mul_div(
        env,
        i128::from(amount_a),
        i128::from(fee_bps),
        common::bps::BPS_DENOMINATOR_I128,
        RoundingDirection::Down,
    )
    .map_err(|_| ContractError::Overflow)?;
    let fee_b = checked_mul_div(
        env,
        i128::from(amount_b),
        i128::from(fee_bps),
        common::bps::BPS_DENOMINATOR_I128,
        RoundingDirection::Down,
    )
    .map_err(|_| ContractError::Overflow)?;
    let fee_a = u32::try_from(fee_a).map_err(|_| ContractError::Overflow)?;
    let fee_b = u32::try_from(fee_b).map_err(|_| ContractError::Overflow)?;

    let net_a = amount_a.checked_sub(fee_a).ok_or(ContractError::Overflow)?;
    let net_b = amount_b.checked_sub(fee_b).ok_or(ContractError::Overflow)?;

    env.events().publish(
        (ATOMIC_SWAP_EXECUTED_EVENT, party_a.clone(), party_b.clone()),
        (key_a.clone(), key_b.clone(), net_a, net_b),
    );

    Ok((net_a, net_b))
}

/// #932: Configure whitelisted payment asset with oracle rate.
pub fn configure_payment_asset(
    env: &Env,
    admin: &Address,
    asset: &Address,
    oracle_rate_xlm_scaled: i128,
    max_slippage_bps: u32,
    is_enabled: bool,
) -> Result<(), ContractError> {
    admin.require_auth();
    if oracle_rate_xlm_scaled <= 0 {
        return Err(ContractError::InvalidFeeConfig);
    }

    let config = PaymentAssetConfig {
        asset: asset.clone(),
        oracle_rate_xlm_scaled,
        max_slippage_bps,
        is_enabled,
    };

    env.storage()
        .instance()
        .set(&EmdevelopaDataKey::PaymentAsset(asset.clone()), &config);

    env.events().publish(
        (PAYMENT_ASSET_CONFIGURED_EVENT, asset.clone()),
        (oracle_rate_xlm_scaled, is_enabled),
    );

    Ok(())
}

/// Convert asset amount to XLM equivalent using oracle rate.
pub fn convert_payment_asset_to_xlm(
    env: &Env,
    asset: &Address,
    asset_amount: i128,
) -> Result<i128, ContractError> {
    let config: PaymentAssetConfig = env
        .storage()
        .instance()
        .get(&EmdevelopaDataKey::PaymentAsset(asset.clone()))
        .ok_or(ContractError::Unauthorized)?;

    if !config.is_enabled {
        return Err(ContractError::Unauthorized);
    }

    let xlm_equivalent = checked_mul_div(
        env,
        asset_amount,
        config.oracle_rate_xlm_scaled,
        10_000_000,
        RoundingDirection::Down,
    )
    .map_err(|_| ContractError::Overflow)?;
    Ok(xlm_equivalent)
}
