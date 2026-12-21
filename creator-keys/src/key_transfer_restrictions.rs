//! #1511 — Key transfer restrictions with an allowlist and a time-based lock.
//!
//! Creators can restrict transfers of their key to approved wallets and can
//! enforce a cooldown between a holder's most recent buy and their next
//! transfer:
//!
//! * [`CreatorKeysContract::set_transfer_restrictions`] configures the
//!   allowlist flag and the transfer lock duration in seconds.
//! * [`CreatorKeysContract::manage_transfer_allowlist`] adds or removes a
//!   wallet from the key's transfer allowlist.
//! * [`CreatorKeysContract::get_transfer_restrictions`] returns the current
//!   configuration and the allowlist size.
//!
//! When `allowlist_enabled` is `true`, every transfer recipient must be on the
//! allowlist. When `transfer_lock_seconds` is greater than zero, a holder
//! cannot transfer keys until that many seconds have elapsed since their most
//! recent buy. Both rules reject with [`ContractError::TransferNotAllowed`]
//! without changing any balance.
//!
//! The rules are enforced on `transfer_keys`, `batch_transfer_keys`,
//! `transfer_and_call` (through `transfer_keys`), and `transfer_from`.

use crate::{
    constants, events, extend_key_ttl_to_full_window, read_registered_creator_profile,
    validate_non_zero_address, ContractError, CreatorKeysContract, CreatorKeysContractArgs,
    CreatorKeysContractClient,
};
use soroban_sdk::{contractimpl, contracttype, Address, Env, Vec};

/// Stored transfer-restriction configuration for a key.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TransferRestrictionsConfig {
    /// Whether transfer recipients must be on the key's allowlist.
    pub allowlist_enabled: bool,
    /// Required seconds between a holder's most recent buy and a transfer.
    pub transfer_lock_seconds: u64,
}

/// Read-only transfer-restriction view returned by `get_transfer_restrictions`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TransferRestrictions {
    /// Whether transfer recipients must be on the key's allowlist.
    pub allowlist_enabled: bool,
    /// Required seconds between a holder's most recent buy and a transfer.
    pub transfer_lock_seconds: u64,
    /// Number of wallets currently on the key's transfer allowlist.
    pub allowlist_size: u32,
}

/// Storage keys for key transfer restrictions (#1511).
///
/// Kept out of [`crate::DataKey`] so the main key enum does not grow, following
/// the same convention as the other feature modules (`KeyFreezeDataKey`,
/// `OwnershipDataKey`, `PriceAlertDataKey`). All entries are persistent and
/// extended to the full TTL window on write.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum TransferRestrictionDataKey {
    /// `key_id` -> stored [`TransferRestrictionsConfig`]. Absent means defaults.
    Config(Address),
    /// `key_id` -> wallets allowed to receive the key's transfers.
    Allowlist(Address),
}

/// Read-only: the stored configuration for `key_id`, defaulting to disabled.
pub fn read_transfer_restrictions_config(
    env: &Env,
    key_id: &Address,
) -> TransferRestrictionsConfig {
    env.storage()
        .persistent()
        .get(&TransferRestrictionDataKey::Config(key_id.clone()))
        .unwrap_or(TransferRestrictionsConfig {
            allowlist_enabled: false,
            transfer_lock_seconds: 0,
        })
}

/// Read-only: the wallets on `key_id`'s transfer allowlist.
pub fn read_transfer_allowlist(env: &Env, key_id: &Address) -> Vec<Address> {
    env.storage()
        .persistent()
        .get(&TransferRestrictionDataKey::Allowlist(key_id.clone()))
        .unwrap_or(Vec::new(env))
}

/// Read-only: whether `wallet` is on `key_id`'s transfer allowlist.
pub fn is_transfer_allowlisted(env: &Env, key_id: &Address, wallet: &Address) -> bool {
    read_transfer_allowlist(env, key_id).contains(wallet)
}

/// Rejects a transfer that violates `key_id`'s active transfer restrictions.
///
/// Called before any balance mutation on every transfer path so a rejected
/// transfer leaves balances and allowances untouched.
pub fn assert_transfer_allowed(
    env: &Env,
    key_id: &Address,
    from: &Address,
    to: &Address,
) -> Result<(), ContractError> {
    let config = read_transfer_restrictions_config(env, key_id);
    if !config.allowlist_enabled && config.transfer_lock_seconds == 0 {
        return Ok(());
    }

    if config.allowlist_enabled && !is_transfer_allowlisted(env, key_id, to) {
        return Err(ContractError::TransferNotAllowed);
    }

    if config.transfer_lock_seconds > 0 {
        let last_buy_key = constants::storage::last_buy_timestamp(key_id, from);
        if let Some(last_buy) = env
            .storage()
            .persistent()
            .get::<crate::DataKey, u64>(&last_buy_key)
        {
            let now = env.ledger().timestamp();
            if now < last_buy.saturating_add(config.transfer_lock_seconds) {
                return Err(ContractError::TransferNotAllowed);
            }
        }
    }

    Ok(())
}

/// Sets the transfer restrictions for `key_id`.
///
/// # Access
///
/// Only the creator (`key_id`) authorizes the call.
///
/// # Validation
///
/// - `key_id` must be a registered key, otherwise [`ContractError::NotRegistered`].
pub fn apply_transfer_restrictions(
    env: &Env,
    key_id: &Address,
    allowlist_enabled: bool,
    transfer_lock_seconds: u64,
) -> Result<(), ContractError> {
    key_id.require_auth();
    read_registered_creator_profile(env, key_id)?;

    let config = TransferRestrictionsConfig {
        allowlist_enabled,
        transfer_lock_seconds,
    };
    let config_key = TransferRestrictionDataKey::Config(key_id.clone());
    env.storage().persistent().set(&config_key, &config);
    extend_key_ttl_to_full_window(env, &config_key);

    env.events().publish(
        events::transfer_restrictions_updated_topics(key_id),
        events::TransferRestrictionsUpdatedEvent {
            key_id: key_id.clone(),
            allowlist_enabled,
            transfer_lock_seconds,
            ledger: env.ledger().sequence(),
        },
    );

    Ok(())
}

/// Adds or removes `wallet` from `key_id`'s transfer allowlist.
///
/// # Access
///
/// Only the creator (`key_id`) authorizes the call.
///
/// # Validation
///
/// - `key_id` must be a registered key, otherwise [`ContractError::NotRegistered`].
/// - `wallet` must not be the zero address, otherwise [`ContractError::ZeroAddress`].
pub fn apply_transfer_allowlist_update(
    env: &Env,
    key_id: &Address,
    wallet: &Address,
    add: bool,
) -> Result<(), ContractError> {
    key_id.require_auth();
    read_registered_creator_profile(env, key_id)?;
    validate_non_zero_address(env, wallet)?;

    let allowlist_key = TransferRestrictionDataKey::Allowlist(key_id.clone());
    let mut allowlist = read_transfer_allowlist(env, key_id);

    let present = allowlist.contains(wallet);
    if add {
        if !present {
            allowlist.push_back(wallet.clone());
        }
    } else if present {
        let mut filtered = Vec::new(env);
        for entry in allowlist.iter() {
            if entry != *wallet {
                filtered.push_back(entry);
            }
        }
        allowlist = filtered;
    }

    let allowlist_size = allowlist.len();
    if allowlist_size == 0 {
        env.storage().persistent().remove(&allowlist_key);
    } else {
        env.storage().persistent().set(&allowlist_key, &allowlist);
        extend_key_ttl_to_full_window(env, &allowlist_key);
    }

    env.events().publish(
        events::transfer_allowlist_updated_topics(key_id, wallet),
        events::TransferAllowlistUpdatedEvent {
            key_id: key_id.clone(),
            wallet: wallet.clone(),
            allowed: add,
            allowlist_size,
            ledger: env.ledger().sequence(),
        },
    );

    Ok(())
}

#[contractimpl]
impl CreatorKeysContract {
    /// Configures transfer restrictions for `key_id`.
    ///
    /// `allowlist_enabled` requires every transfer recipient to be on the
    /// key's allowlist. `transfer_lock_seconds` blocks transfers until that
    /// many seconds have elapsed since the sender's most recent buy. Setting
    /// both to `false` and `0` disables all transfer restrictions.
    ///
    /// # Access
    ///
    /// `key_id` (the registered creator) authorizes the call.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotRegistered`] if `key_id` is not a registered key.
    pub fn set_transfer_restrictions(
        env: Env,
        key_id: Address,
        allowlist_enabled: bool,
        transfer_lock_seconds: u64,
    ) -> Result<(), ContractError> {
        apply_transfer_restrictions(&env, &key_id, allowlist_enabled, transfer_lock_seconds)
    }

    /// Adds (`add == true`) or removes (`add == false`) `wallet` from `key_id`'s
    /// transfer allowlist.
    ///
    /// Adding a wallet that is already allowlisted or removing one that is not
    /// is a no-op that keeps the allowlist size unchanged.
    ///
    /// # Access
    ///
    /// `key_id` (the registered creator) authorizes the call.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotRegistered`] if `key_id` is not a registered key.
    /// - [`ContractError::ZeroAddress`] if `wallet` is the zero address.
    pub fn manage_transfer_allowlist(
        env: Env,
        key_id: Address,
        wallet: Address,
        add: bool,
    ) -> Result<(), ContractError> {
        apply_transfer_allowlist_update(&env, &key_id, &wallet, add)
    }

    /// Read-only view: the current transfer restrictions for `key_id` and the
    /// number of wallets on its transfer allowlist.
    ///
    /// Returns disabled defaults (`false`, `0`, `0`) when no restrictions have
    /// been configured.
    pub fn get_transfer_restrictions(env: Env, key_id: Address) -> TransferRestrictions {
        let config = read_transfer_restrictions_config(&env, &key_id);
        let allowlist_size = read_transfer_allowlist(&env, &key_id).len();
        TransferRestrictions {
            allowlist_enabled: config.allowlist_enabled,
            transfer_lock_seconds: config.transfer_lock_seconds,
            allowlist_size,
        }
    }
}
