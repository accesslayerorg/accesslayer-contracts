//! Per-key fee split routing (issue #1514).
//!
//! Every trade fee can be routed to three destinations:
//! - the protocol treasury,
//! - the key creator's earnings balance,
//! - the key's LP reward pool.
//!
//! The split is configured per key with basis points that must sum to
//! [`crate::fee::BPS_MAX`]. Integer-division dust is added to the treasury so
//! the three credited amounts always sum to the total fee exactly.

use soroban_sdk::{contracttype, Address, Env};

use crate::events;
use crate::{assert_is_admin, constants, extend_key_ttl_to_full_window, fee, ContractError};

/// Storage keys for per-key fee split state.
#[derive(Clone)]
#[contracttype]
pub enum FeeSplitKey {
    /// key_id -> [`FeeSplitConfig`].
    Config(Address),
    /// key_id -> accumulated LP reward pool balance (`i128`).
    LpPool(Address),
}

/// Allocation of a trade fee across the three destinations.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FeeSplitConfig {
    pub treasury_bps: u32,
    pub creator_bps: u32,
    pub lp_pool_bps: u32,
}

/// Read-only view returned by `get_fee_split`.
///
/// `treasury_address` is `None` until an admin configures it. `is_configured`
/// is `false` when the key has no stored split, in which case all basis points
/// are `0`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FeeSplitView {
    pub treasury_bps: u32,
    pub creator_bps: u32,
    pub lp_pool_bps: u32,
    pub treasury_address: Option<Address>,
    pub is_configured: bool,
}

/// Rejects a split whose basis points do not sum to exactly 10 000.
pub fn validate_bps(
    treasury_bps: u32,
    creator_bps: u32,
    lp_pool_bps: u32,
) -> Result<(), ContractError> {
    let sum = treasury_bps
        .checked_add(creator_bps)
        .and_then(|partial| partial.checked_add(lp_pool_bps))
        .ok_or(ContractError::Overflow)?;
    if sum != fee::BPS_MAX {
        return Err(ContractError::InvalidFeeConfig);
    }
    Ok(())
}

/// Stores the per-key split. Admin only.
pub fn set_config(
    env: &Env,
    admin: &Address,
    key_id: &Address,
    treasury_bps: u32,
    creator_bps: u32,
    lp_pool_bps: u32,
) -> Result<(), ContractError> {
    admin.require_auth();
    assert_is_admin(env, admin)?;
    validate_bps(treasury_bps, creator_bps, lp_pool_bps)?;

    let key = FeeSplitKey::Config(key_id.clone());
    env.storage().persistent().set(
        &key,
        &FeeSplitConfig {
            treasury_bps,
            creator_bps,
            lp_pool_bps,
        },
    );
    extend_key_ttl_to_full_window(env, &key);
    Ok(())
}

/// Returns the stored split for `key_id`, or `None` when none is configured.
pub fn read_config(env: &Env, key_id: &Address) -> Option<FeeSplitConfig> {
    env.storage()
        .persistent()
        .get(&FeeSplitKey::Config(key_id.clone()))
}

/// Read-only view of the split allocation and the protocol treasury address.
pub fn get_view(env: &Env, key_id: &Address) -> FeeSplitView {
    let treasury_address: Option<Address> = env
        .storage()
        .persistent()
        .get(&constants::storage::TREASURY_ADDRESS);
    match read_config(env, key_id) {
        Some(config) => FeeSplitView {
            treasury_bps: config.treasury_bps,
            creator_bps: config.creator_bps,
            lp_pool_bps: config.lp_pool_bps,
            treasury_address,
            is_configured: true,
        },
        None => FeeSplitView {
            treasury_bps: 0,
            creator_bps: 0,
            lp_pool_bps: 0,
            treasury_address,
            is_configured: false,
        },
    }
}

/// Splits `total` into `(treasury, creator, lp_pool)`.
///
/// Each share is rounded down. Any remainder is added to the treasury so
/// `treasury + creator + lp_pool == total` exactly.
pub fn split_fee(
    total: i128,
    config: &FeeSplitConfig,
) -> Result<(i128, i128, i128), ContractError> {
    if total <= 0 {
        return Ok((0, 0, 0));
    }
    let treasury =
        fee::apply_percentage_fee(total, config.treasury_bps).ok_or(ContractError::Overflow)?;
    let creator =
        fee::apply_percentage_fee(total, config.creator_bps).ok_or(ContractError::Overflow)?;
    let lp_pool =
        fee::apply_percentage_fee(total, config.lp_pool_bps).ok_or(ContractError::Overflow)?;

    let distributed = treasury
        .checked_add(creator)
        .and_then(|partial| partial.checked_add(lp_pool))
        .ok_or(ContractError::Overflow)?;
    let remainder = total
        .checked_sub(distributed)
        .ok_or(ContractError::Overflow)?;
    let treasury = treasury
        .checked_add(remainder)
        .ok_or(ContractError::Overflow)?;

    Ok((treasury, creator, lp_pool))
}

/// Credits `amount` to the key's accumulated LP reward pool.
pub fn credit_lp_pool(env: &Env, key_id: &Address, amount: i128) -> Result<(), ContractError> {
    if amount <= 0 {
        return Ok(());
    }
    let key = FeeSplitKey::LpPool(key_id.clone());
    let current: i128 = env.storage().persistent().get(&key).unwrap_or(0);
    let updated = current.checked_add(amount).ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&key, &updated);
    extend_key_ttl_to_full_window(env, &key);
    Ok(())
}

/// Returns the accumulated LP reward pool balance for `key_id`.
pub fn get_lp_pool_balance(env: &Env, key_id: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&FeeSplitKey::LpPool(key_id.clone()))
        .unwrap_or(0)
}

/// Routes `total_fee` to the treasury, creator and LP pool in one call and
/// emits [`events::FeeSplitDistributed`].
///
/// Does nothing when `key_id` has no configured split or when `total_fee` is
/// non-positive, so keys without a split keep the legacy routing.
pub fn distribute(env: &Env, key_id: &Address, total_fee: i128) -> Result<(), ContractError> {
    if total_fee <= 0 {
        return Ok(());
    }
    let Some(config) = read_config(env, key_id) else {
        return Ok(());
    };
    let (treasury_amount, creator_amount, lp_pool_amount) = split_fee(total_fee, &config)?;

    crate::credit_treasury_balance(env, treasury_amount)?;
    crate::credit_creator_fee(env, key_id, creator_amount)?;
    credit_lp_pool(env, key_id, lp_pool_amount)?;

    env.events().publish(
        (events::FEE_SPLIT_DISTRIBUTED_EVENT_NAME, key_id.clone()),
        events::FeeSplitDistributed {
            key_id: key_id.clone(),
            total_fee,
            treasury_amount,
            creator_amount,
            lp_pool_amount,
            ledger: env.ledger().sequence(),
        },
    );
    Ok(())
}
