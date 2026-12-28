//! helpers items moved out of lib.rs (#1413). Move-only; names and signatures are unchanged.

#![allow(unused_imports, dead_code)]

use crate::growing_storage::GrowingStorage;
use crate::*;
use common::guard::ReentrancyGuard;
pub use common::{KeyReceiver, KeyReceiverClient, KEY_RECEIVED_ACK};
pub use events::{SlippageExceeded, SlippageExceededEvent};
pub use multi_asset_payment::{
    AssetRateView, BoughtWithEvent, PaymentAssetAddedEvent, PaymentAssetConfig, PaymentAssetInfo,
    PaymentAssetRemovedEvent,
};
pub use protocol_constants::*;
#[cfg(not(target_family = "wasm"))]
pub use proxy::{BondingCurveProxy, BondingCurveProxyClient};
use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    contract, contractclient, contracterror, contractimpl, contracttype,
    xdr::ToXdr,
    Address, Bytes, BytesN, Env, IntoVal, Map, String, Symbol, TryFromVal, Val, Vec,
};
pub use subscription_tiers::{SubscriptionTier, SubscriptionTierError, TierSubscription};
pub use vote_delegation::VoteDelegationKey;

pub fn record_breaker_swap(
    env: &Env,
    breaker: &Address,
    key_id: &Address,
    amount: i128,
    price_impact_bps: u32,
) {
    let caller = env.current_contract_address();
    let args: Vec<Val> = (caller.clone(), key_id.clone(), amount, price_impact_bps).into_val(env);
    let invocation = InvokerContractAuthEntry::Contract(SubContractInvocation {
        context: ContractContext {
            contract: breaker.clone(),
            fn_name: Symbol::new(env, "record_swap"),
            args,
        },
        sub_invocations: Vec::new(env),
    });
    env.authorize_as_current_contract(Vec::from_array(env, [invocation]));
    let _ = CircuitBreakerClient::new(env, breaker).record_swap(
        &caller,
        key_id,
        &amount,
        &price_impact_bps,
    );
}

/// Schema version compatibility guard.
///
/// Pure function â€” no Soroban `Env` required â€” so it is easily unit-testable
/// and reusable across any entrypoint that wants version gating.
///
/// # Rules
/// - `client_version == 0`            â†’ `SchemaVersionTooOld`
/// - `client_version < MIN_SCHEMA_VERSION` â†’ `SchemaVersionTooOld`
/// - `client_version > CURRENT_SCHEMA_VERSION` â†’ `SchemaVersionUnsupported`
/// - otherwise                        â†’ `Ok(())`
pub fn assert_schema_version(client_version: u32) -> Result<(), ContractError> {
    if client_version == 0 || client_version < MIN_SCHEMA_VERSION {
        return Err(ContractError::SchemaVersionTooOld);
    }
    if client_version > CURRENT_SCHEMA_VERSION {
        return Err(ContractError::SchemaVersionUnsupported);
    }
    Ok(())
}

pub fn key_receiver_callback_active(env: &Env) -> bool {
    env.storage()
        .instance()
        .get::<_, bool>(&DataKey::KeyReceiverCallbackActive)
        .unwrap_or(false)
}

pub fn is_contract_address(env: &Env, address: &Address) -> bool {
    // `to_xdr` encodes an `ScVal`: bytes 0..4 are the ScVal tag (SCV_ADDRESS),
    // bytes 4..8 are the `ScAddressType` discriminant (0 = account, 1 = contract).
    let xdr = address.clone().to_xdr(env);
    xdr.get(4) == Some(0) && xdr.get(5) == Some(0) && xdr.get(6) == Some(0) && xdr.get(7) == Some(1)
}

pub fn read_staking_multiplier_tiers(env: &Env) -> Vec<StakingMultiplierTier> {
    if let Some(tiers) = env
        .storage()
        .persistent()
        .get(&DataKey::StakingMultiplierTiers)
    {
        return tiers;
    }
    let mut tiers = Vec::new(env);
    tiers.push_back(StakingMultiplierTier {
        min_lock_ledgers: 1,
        multiplier_bps: 10_000,
    });
    tiers.push_back(StakingMultiplierTier {
        min_lock_ledgers: 100,
        multiplier_bps: 15_000,
    });
    tiers.push_back(StakingMultiplierTier {
        min_lock_ledgers: 200,
        multiplier_bps: 20_000,
    });
    tiers
}

pub fn staking_multiplier_bps(env: &Env, lock_ledgers: u32) -> u32 {
    let mut multiplier = staking::MULTIPLIER_BASE_BPS;
    for tier in read_staking_multiplier_tiers(env).iter() {
        if lock_ledgers < tier.min_lock_ledgers {
            break;
        }
        multiplier = tier.multiplier_bps;
    }
    multiplier
}

pub fn staking_position_weight(position: &StakePosition) -> i128 {
    i128::from(position.amount) * i128::from(position.multiplier_bps)
}

pub fn validate_whitelist_config(config: &WhitelistConfig) -> Result<(), ContractError> {
    if config.addresses.len() > MAX_WHITELIST_SIZE {
        return Err(ContractError::WhitelistTooLarge);
    }
    Ok(())
}

pub fn validate_creator_metadata(metadata: &CreatorMetadataV1) -> Result<(), ContractError> {
    if metadata.display_name.len() > MAX_CREATOR_DISPLAY_NAME_BYTES
        || metadata.bio.len() > MAX_CREATOR_BIO_BYTES
        || metadata.avatar_url.len() > MAX_CREATOR_LINK_BYTES
        || metadata.website_url.len() > MAX_CREATOR_LINK_BYTES
        || metadata.social_links.len() > MAX_CREATOR_SOCIAL_LINKS
    {
        return Err(ContractError::InvalidCreatorMetadata);
    }
    for link in metadata.social_links.iter() {
        if link.len() > MAX_CREATOR_LINK_BYTES {
            return Err(ContractError::InvalidCreatorMetadata);
        }
    }
    Ok(())
}

pub fn checked_whitelist_expiry(
    registered_at: u32,
    window_ledgers: u32,
) -> Result<u32, ContractError> {
    registered_at
        .checked_add(window_ledgers)
        .ok_or(ContractError::Overflow)
}

pub fn empty_creator_metadata(env: &Env) -> CreatorMetadataView {
    CreatorMetadataView {
        schema_version: 0,
        display_name: String::from_str(env, ""),
        bio: String::from_str(env, ""),
        avatar_url: String::from_str(env, ""),
        social_links: Vec::new(env),
        website_url: String::from_str(env, ""),
    }
}

pub fn read_whitelist_config(env: &Env, creator: &Address) -> Option<WhitelistConfig> {
    env.storage()
        .persistent()
        .get::<DataKey, WhitelistConfig>(&constants::storage::whitelist(creator))
}

pub fn whitelist_status(env: &Env, profile: &CreatorProfile) -> WhitelistStatus {
    let Some(config) = read_whitelist_config(env, &profile.creator) else {
        return WhitelistStatus {
            active: false,
            expires_at_ledger: 0,
            remaining_ledgers: 0,
        };
    };
    let expires_at_ledger = profile.registered_at.saturating_add(config.window_ledgers);
    let current_ledger = env.ledger().sequence();
    let remaining_ledgers = expires_at_ledger.saturating_sub(current_ledger);
    WhitelistStatus {
        active: remaining_ledgers > 0,
        expires_at_ledger,
        remaining_ledgers,
    }
}

pub fn is_whitelist_permanently_disabled(env: &Env, key_id: &Address) -> bool {
    env.storage()
        .persistent()
        .get(&constants::storage::whitelist_permanently_disabled(key_id))
        .unwrap_or(false)
}

pub fn is_wallet_whitelisted(env: &Env, key_id: &Address, wallet: &Address) -> bool {
    let entry_key = constants::storage::whitelist_entry(key_id, wallet);
    if let Some(is_approved) = env.storage().persistent().get::<DataKey, bool>(&entry_key) {
        return is_approved;
    }
    if let Some(config) = read_whitelist_config(env, key_id) {
        for address in config.addresses.iter() {
            if address == *wallet {
                return true;
            }
        }
    }
    false
}

pub fn assert_whitelist_allows_buy(
    env: &Env,
    profile: &CreatorProfile,
    buyer: &Address,
) -> Result<(), ContractError> {
    if is_whitelist_permanently_disabled(env, &profile.creator) {
        return Ok(());
    }

    let mode_key = constants::storage::whitelist_mode(&profile.creator);
    let is_mode_on: bool = env.storage().persistent().get(&mode_key).unwrap_or(false);
    if is_mode_on {
        if !is_wallet_whitelisted(env, &profile.creator, buyer) {
            return Err(ContractError::NotWhitelisted);
        }
        return Ok(());
    }

    let status = whitelist_status(env, profile);
    if !status.active {
        return Ok(());
    }
    let Some(config) = read_whitelist_config(env, &profile.creator) else {
        return Ok(());
    };
    for address in config.addresses.iter() {
        if address == *buyer {
            return Ok(());
        }
    }
    Err(ContractError::WhitelistOnly)
}

/// Reads a creator profile from storage, returning `None` for unregistered creators.
///
/// Use this helper wherever repeated creator read logic is needed to keep
/// missing-creator behavior consistent across the contract.
pub fn read_creator_profile(env: &Env, creator: &Address) -> Option<CreatorProfile> {
    let key = constants::storage::creator(creator);
    env.storage()
        .persistent()
        .get::<DataKey, CreatorProfile>(&key)
}

/// Reads a registered creator profile, returning an error when the creator is missing.
///
/// Use this helper for methods that require an existing creator and should return
/// a structured contract error instead of a default value.
pub fn read_registered_creator_profile(
    env: &Env,
    creator: &Address,
) -> Result<CreatorProfile, ContractError> {
    read_creator_profile(env, creator).ok_or(ContractError::NotRegistered)
}

/// Reads the per-key trade size limits stored for `key_id`.
///
/// Returns `None` when no limit has been configured, meaning swaps for that key
/// are not quantity-limited.
pub fn read_trade_limit(env: &Env, key_id: &Address) -> Option<TradeLimit> {
    env.storage()
        .persistent()
        .get::<DataKey, TradeLimit>(&constants::storage::trade_limit(key_id))
}

/// Reads the configured sell price floor for `key_id`, if any.
pub fn read_price_floor(env: &Env, key_id: &Address) -> Option<i128> {
    let key = constants::storage::price_floor(key_id);
    if !env.storage().persistent().has(&key) {
        return None;
    }
    bump_persistent_ttl(env, &key);
    env.storage().persistent().get::<DataKey, i128>(&key)
}

/// Rejects a sell when the current bonding-curve price is at or below the
/// configured floor. The numeric values travel in the accompanying event.
pub(crate) fn assert_price_floor_not_breached(
    env: &Env,
    key_id: &Address,
    attempted_price: i128,
) -> Result<(), ContractError> {
    if let Some(floor_price) = read_price_floor(env, key_id) {
        if floor_price > 0 && attempted_price <= floor_price {
            env.events().publish(
                events::price_floor_triggered_topics(key_id),
                events::PriceFloorTriggeredEvent {
                    key_id: key_id.clone(),
                    attempted_price,
                    floor_price,
                    ledger: env.ledger().sequence(),
                },
            );
            return Err(ContractError::PriceFloorBreached);
        }
    }
    Ok(())
}

/// Returns the creator's archive lifecycle state, defaulting to
/// [`CreatorLifecycle::Active`] when no manifest exists (#709).
pub fn read_creator_lifecycle(env: &Env, creator: &Address) -> CreatorLifecycle {
    env.storage()
        .persistent()
        .get::<DataKey, ArchiveManifest>(&constants::storage::archive_manifest(creator))
        .map(|manifest| manifest.state)
        .unwrap_or(CreatorLifecycle::Active)
}

/// Reads the key balance (supply) for a creator, returning `0` for unregistered creators.
///
/// Use this helper wherever repeated key balance read logic is needed to keep
/// missing-balance behavior consistent across the contract.
pub fn read_key_balance(env: &Env, creator: &Address) -> u32 {
    read_creator_supply(env, creator)
}

pub fn read_self_frozen_balance(env: &Env, key_id: &Address, wallet: &Address) -> u32 {
    env.storage()
        .persistent()
        .get(&constants::storage::self_frozen_balance(key_id, wallet))
        .unwrap_or(0)
}

pub fn available_holder_balance(env: &Env, key_id: &Address, wallet: &Address) -> u32 {
    let total = env
        .storage()
        .persistent()
        .get(&constants::storage::holder_balance_key(key_id, wallet))
        .unwrap_or(0u32);
    let staked = env
        .storage()
        .persistent()
        .get(&constants::storage::staked_balance(key_id, wallet))
        .unwrap_or(0u32);
    total
        .saturating_sub(staked)
        .saturating_sub(read_self_frozen_balance(env, key_id, wallet))
        .saturating_sub(vested_airdrop::locked_balance(env, key_id, wallet))
}

/// Reads a creator's current key supply from persistent storage.
///
/// Returns `0` if the creator has not been registered (no supply record exists).
/// Centralises the supply read so the storage key format is defined once.
pub fn read_creator_supply(env: &Env, creator_id: &Address) -> u32 {
    read_creator_profile(env, creator_id)
        .map(|p| p.supply)
        .unwrap_or(0)
}

/// Writes an updated key supply back to persistent storage for a creator.
///
/// Reads the existing creator profile from storage, updates the `supply` field,
/// and persists the result under the standard creator storage key. This
/// centralises the write path so that buy, sell, and buyback all share the
/// same key-construction logic instead of building it inline.
///
/// # Panics
///
/// Panics if the creator profile does not exist in storage. Callers must
/// verify creator registration (e.g. via [`read_registered_creator_profile`])
/// before invoking this helper.
pub fn write_creator_supply(env: &Env, creator_id: &Address, supply: u32) {
    let key = constants::storage::creator(creator_id);
    let mut profile: CreatorProfile = env
        .storage()
        .persistent()
        .get(&key)
        .expect("write_creator_supply: creator profile not found");
    profile.supply = supply;
    env.storage().persistent().set(&key, &profile);
    balance_checkpoints::record_supply_checkpoint(env, creator_id, supply);
}

/// Reads an empty string for use as a default in read-only view methods.
///
/// Use this helper wherever an empty string is needed to maintain consistency
/// and reduce duplication of string allocation logic.
pub fn read_none_string(env: &Env) -> String {
    String::from_str(env, "")
}

/// Reads the handle for a creator, returning an empty string for unregistered creators.
///
/// Use this helper wherever repeated handle read logic is needed to maintain
/// missing-handle behavior consistency across the contract.
pub fn read_creator_handle(env: &Env, creator: &Address) -> String {
    read_creator_profile(env, creator)
        .map(|p| p.handle)
        .unwrap_or_else(|| read_none_string(env))
}

/// Reads accrued creator fee balance for a creator, returning `0` when none is stored.
pub fn read_creator_fee_recipient_balance(env: &Env, creator: &Address) -> i128 {
    let key = constants::storage::creator_fee_balance(creator);
    env.storage().persistent().get(&key).unwrap_or(0)
}

/// Reads the fee recipient address for a creator from their profile.
///
/// Returns `None` when the creator has not been registered (no profile exists).
/// Returns `Some(recipient)` when the creator is registered, defaulting to the
/// creator's own address if the profile was created without an explicit recipient.
pub fn read_creator_fee_recipient(env: &Env, creator: &Address) -> Option<Address> {
    read_creator_profile(env, creator).map(|p| p.fee_recipient)
}

/// Updates the fee recipient address stored in a creator's profile.
///
/// # Panics
///
/// Panics if the creator profile does not exist in storage. Callers must
/// verify creator registration before invoking this helper.
pub fn write_creator_fee_recipient(env: &Env, creator: &Address, recipient: &Address) {
    let key = constants::storage::creator(creator);
    let mut profile: CreatorProfile = env
        .storage()
        .persistent()
        .get(&key)
        .expect("write_creator_fee_recipient: creator profile not found");
    profile.fee_recipient = recipient.clone();
    env.storage().persistent().set(&key, &profile);
}

/// Credits `amount` to the creator fee recipient balance for `creator`.
pub fn credit_creator_fee_recipient_balance(
    env: &Env,
    creator: &Address,
    amount: i128,
) -> Result<(), ContractError> {
    if amount <= 0 {
        return Ok(());
    }
    let key = constants::storage::creator_fee_balance(creator);
    let current = read_creator_fee_recipient_balance(env, creator);
    let updated = current.checked_add(amount).ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&key, &updated);
    extend_key_ttl_to_full_window(env, &key);
    Ok(())
}

/// Credits `amount` to the creator fee balance for `creator`.
pub fn credit_creator_fee_balance(
    env: &Env,
    creator: &Address,
    amount: i128,
) -> Result<(), ContractError> {
    credit_creator_fee_recipient_balance(env, creator, amount)
}

pub fn read_co_creator_config(env: &Env, creator: &Address) -> Option<CoCreatorConfig> {
    let key = constants::storage::co_creator(creator);
    env.storage()
        .persistent()
        .get::<DataKey, CoCreatorConfig>(&key)
}

pub fn validate_co_creator_config(
    env: &Env,
    config: &CoCreatorConfig,
) -> Result<(), ContractError> {
    validate_non_zero_address(env, &config.address)?;
    if !(1..fee::BPS_MAX).contains(&config.share_bps) {
        return Err(ContractError::InvalidCoCreatorShare);
    }
    Ok(())
}

/// Reads accrued fee balance for a creator's configured co-creator.
pub fn read_co_creator_fee_balance(env: &Env, creator: &Address, co_creator: &Address) -> i128 {
    let key = constants::storage::co_creator_fee_balance(creator, co_creator);
    env.storage().persistent().get(&key).unwrap_or(0)
}

/// Reads the aggregate number of keys a holder has staked for a creator.
///
/// Returns `0` when the holder has no staking positions. The value is a stored
/// aggregate rather than a sum over positions because Soroban persistent storage
/// cannot be range-iterated.
pub fn read_staked_keys(env: &Env, creator: &Address, holder: &Address) -> u32 {
    env.storage()
        .persistent()
        .get(&constants::storage::staked_keys(creator, holder))
        .unwrap_or(0)
}

/// Writes the aggregate staked-key count for a `(creator, holder)` pair.
pub fn write_staked_keys(env: &Env, creator: &Address, holder: &Address, amount: u32) {
    env.storage()
        .persistent()
        .set(&constants::storage::staked_keys(creator, holder), &amount);
}

/// Reads the total number of keys a holder is entitled to for a creator.
///
/// Entitlement is the liquid [`DataKey::KeyBalance`] plus the [`DataKey::StakedKeys`]
/// aggregate. Staked keys remain in `profile.supply` and therefore keep earning
/// creator dividends, so all dividend math must use this value rather than the
/// liquid balance alone.
pub fn read_entitled_keys(env: &Env, creator: &Address, holder: &Address) -> u32 {
    let liquid: u32 = env
        .storage()
        .persistent()
        .get(&constants::storage::holder_balance_key(creator, holder))
        .unwrap_or(0);
    liquid.saturating_add(read_staked_keys(env, creator, holder))
}

pub fn credit_co_creator_fee_balance(
    env: &Env,
    creator: &Address,
    co_creator: &Address,
    amount: i128,
) -> Result<(), ContractError> {
    if amount <= 0 {
        return Ok(());
    }
    let key = constants::storage::co_creator_fee_balance(creator, co_creator);
    let current = read_co_creator_fee_balance(env, creator, co_creator);
    let updated = current.checked_add(amount).ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&key, &updated);
    extend_key_ttl_to_full_window(env, &key);
    Ok(())
}

pub fn credit_creator_fee(env: &Env, creator: &Address, amount: i128) -> Result<(), ContractError> {
    if amount <= 0 {
        return Ok(());
    }

    let Some(config) = read_co_creator_config(env, creator) else {
        return credit_creator_fee_recipient_balance(env, creator, amount);
    };

    let co_creator = config.address;
    let (creator_recipient_amount, co_creator_amount) =
        fee::checked_split_bps_amount(amount, config.share_bps).ok_or(ContractError::Overflow)?;
    credit_creator_fee_recipient_balance(env, creator, creator_recipient_amount)?;
    credit_co_creator_fee_balance(env, creator, &co_creator, co_creator_amount)?;

    if co_creator_amount > 0 {
        env.events().publish(
            events::co_creator_fee_earned_topics(creator, &co_creator),
            events::CoCreatorFeeEarned {
                creator_id: creator.clone(),
                co_creator,
                amount: co_creator_amount,
                ledger: env.ledger().sequence(),
            },
        );
    }

    Ok(())
}

pub fn is_valid_handle_byte(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'
}

/// Reads creator key metadata from persistent storage.
///
/// Returns `None` when no metadata has been initialised for the creator.
pub fn read_creator_metadata(env: &Env, creator: &Address) -> Option<KeyMetadata> {
    use soroban_sdk::symbol_short;
    let key = (symbol_short!("md"), creator.clone());
    let metadata = env.storage().persistent().get(&key);
    if metadata.is_some() {
        extend_key_ttl_to_full_window(env, &key);
    }
    metadata
}

/// Validates the byte-length of a metadata string field.
///
/// Returns `error` when `value.len()` exceeds `max_len`.
pub fn assert_metadata_field_length(
    value: &String,
    max_len: u32,
    error: ContractError,
) -> Result<(), ContractError> {
    if value.len() > max_len {
        return Err(error);
    }
    Ok(())
}

/// Checks a key symbol's characters. The length is checked first, so the buffer below fits (#1405).
pub(crate) fn assert_symbol_format(symbol: &String) -> Result<(), ContractError> {
    let len = symbol.len() as usize;
    let mut bytes = [0u8; METADATA_SYMBOL_MAX_LEN as usize];
    symbol.copy_into_slice(&mut bytes[..len]);
    if bytes[..len]
        .iter()
        .any(|byte| !common::limits::is_valid_symbol_byte(*byte))
    {
        return Err(ContractError::InvalidSymbolCharacter);
    }
    Ok(())
}

/// Validates a complete [`KeyMetadata`] payload.
///
/// Rejects empty `name` and `symbol`, and enforces per-field byte-length limits.
pub fn validate_key_metadata(metadata: &KeyMetadata) -> Result<(), ContractError> {
    if metadata.name.is_empty() || metadata.symbol.is_empty() {
        return Err(ContractError::DisplayNameEmpty);
    }
    if metadata.symbol.len() <= METADATA_SYMBOL_MAX_LEN {
        assert_symbol_format(&metadata.symbol)?;
    }
    assert_metadata_field_length(
        &metadata.name,
        METADATA_NAME_MAX_LEN,
        ContractError::NameTooLong,
    )?;
    assert_metadata_field_length(
        &metadata.symbol,
        METADATA_SYMBOL_MAX_LEN,
        ContractError::NameTooLong,
    )?;
    assert_metadata_field_length(
        &metadata.description,
        METADATA_DESCRIPTION_MAX_LEN,
        ContractError::BioTooLong,
    )?;
    assert_metadata_field_length(
        &metadata.image_cid,
        METADATA_IMAGE_CID_MAX_LEN,
        ContractError::BioTooLong,
    )?;
    Ok(())
}

/// Writes creator key metadata to persistent storage.
pub fn write_creator_metadata(env: &Env, creator: &Address, metadata: &KeyMetadata) {
    use soroban_sdk::symbol_short;
    let key = (symbol_short!("md"), creator.clone());
    env.storage().persistent().set(&key, metadata);
    extend_key_ttl_to_full_window(env, &key);
}

/// Validates a creator's display handle.
///
/// A blank handle â€” empty, or nothing but ASCII whitespace â€” is reported as
/// [`ContractError::DisplayNameEmpty`] ahead of the length and character rules,
/// so a caller that simply omitted the field gets that back rather than the
/// generic "too short". The over-length check runs first because the handle
/// bytes are read into a fixed `HANDLE_LEN_MAX` buffer.
pub fn validate_creator_handle(handle: &String) -> Result<(), ContractError> {
    let len = handle.len();
    if len > HANDLE_LEN_MAX {
        return Err(ContractError::HandleTooLong);
    }

    let mut bytes = [0u8; HANDLE_LEN_MAX as usize];
    handle.copy_into_slice(&mut bytes[..len as usize]);
    let handle_bytes = &bytes[..len as usize];

    // An empty slice satisfies `all`, so this covers the empty-string case too.
    if handle_bytes.iter().all(|byte| byte.is_ascii_whitespace()) {
        return Err(ContractError::DisplayNameEmpty);
    }
    if len < HANDLE_LEN_MIN {
        return Err(ContractError::HandleTooShort);
    }
    if handle_bytes.iter().any(|byte| !is_valid_handle_byte(*byte)) {
        return Err(ContractError::InvalidHandleCharacter);
    }

    Ok(())
}

pub fn is_paused(env: &Env) -> bool {
    env.storage()
        .persistent()
        .get::<DataKey, bool>(&constants::storage::PAUSED)
        .unwrap_or(false)
}

pub fn set_protocol_paused(env: &Env, paused: bool) {
    env.storage()
        .persistent()
        .set(&constants::storage::PAUSED, &paused);
    if paused {
        if !env
            .storage()
            .persistent()
            .has(&constants::storage::PAUSED_SINCE)
        {
            env.storage()
                .persistent()
                .set(&constants::storage::PAUSED_SINCE, &env.ledger().sequence());
            extend_key_ttl_to_full_window(env, &constants::storage::PAUSED_SINCE);
        }
    } else {
        env.storage()
            .persistent()
            .remove(&constants::storage::PAUSED_SINCE);
    }
}

pub fn escape_enabled(env: &Env) -> bool {
    if !is_paused(env) {
        return false;
    }
    let Some(paused_since) = env
        .storage()
        .persistent()
        .get::<DataKey, u32>(&constants::storage::PAUSED_SINCE)
    else {
        return false;
    };
    env.ledger().sequence().saturating_sub(paused_since) >= ESCAPE_DELAY_LEDGERS
}

/// Emits one `MilestoneCrossed` event per configured supply milestone crossed
/// when a trade moves supply from `old_supply` to `new_supply` (#887).
pub fn emit_milestone_crossings(
    env: &Env,
    creator: &Address,
    old_supply: u32,
    new_supply: u32,
) -> Result<(), ContractError> {
    let milestones: Vec<u32> = env
        .storage()
        .persistent()
        .get(&constants::storage::SUPPLY_MILESTONES)
        .unwrap_or(Vec::new(env));
    let up = new_supply > old_supply;
    let count = milestones.len();
    for i in 0..count {
        // Emit in the order the supply travels: ascending on buys, descending on sells.
        let idx = if up { i } else { count - 1 - i };
        let milestone = milestones.get(idx).ok_or(ContractError::Overflow)?;
        let crossed = if up {
            old_supply < milestone && milestone <= new_supply
        } else {
            new_supply < milestone && milestone <= old_supply
        };
        if crossed {
            env.events().publish(
                events::milestone_crossed_topics(creator),
                events::MilestoneCrossedEvent {
                    key_id: creator.clone(),
                    tier: idx + 1,
                    direction: if up {
                        events::MILESTONE_DIRECTION_UP
                    } else {
                        events::MILESTONE_DIRECTION_DOWN
                    },
                    supply: new_supply,
                },
            );
            // Only upward crossings are a positive signal; a sell that drops
            // supply back below a tier must not earn reputation for it.
            if up {
                accrue_reputation_on_milestone(env, creator)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn assert_not_paused(env: &Env) -> Result<(), ContractError> {
    if is_paused(env) {
        return Err(ContractError::ProtocolPaused);
    }
    Ok(())
}

/// Rejects new buys while a notice-period deprecation is pending or executed.
///
/// Once an admin proposes to retire a key, no new positions may be opened so
/// the unwind cannot be gamed; holders can still sell at the market rate during
/// the notice period.
pub fn assert_key_not_deprecating(env: &Env, key_id: &Address) -> Result<(), ContractError> {
    let key = DeprecationKey::Proposal(key_id.clone());
    if env.storage().persistent().has(&key) {
        return Err(ContractError::KeyDeprecated);
    }
    Ok(())
}

/// Read-only: whether the protocol-wide emergency trading halt is active (#784).
pub fn is_global_trading_paused(env: &Env) -> bool {
    env.storage()
        .persistent()
        .get::<DataKey, bool>(&constants::storage::GLOBAL_TRADING_PAUSED)
        .unwrap_or(false)
}

/// Rejects buy/sell while the global emergency pause is active. Checked before
/// the per-key pause guard so a global halt always takes precedence.
pub fn assert_global_trading_not_halted(env: &Env) -> Result<(), ContractError> {
    if is_global_trading_paused(env) {
        return Err(ContractError::GlobalTradingHalted);
    }
    Ok(())
}

/// Read-only helper for the per-key pause state. A key is considered active only
/// while `trading_paused` is `true` and the current ledger is still before the
/// configured expiry.
pub fn read_pause_state(env: &Env, key_id: &Address) -> PauseState {
    env.storage()
        .persistent()
        .get(&constants::storage::pause_state(key_id))
        .unwrap_or(PauseState {
            trading_paused: false,
            pause_expires_at: 0,
        })
}

pub fn is_key_trading_paused(env: &Env, key_id: &Address) -> bool {
    let state = read_pause_state(env, key_id);
    state.trading_paused && env.ledger().sequence() < state.pause_expires_at
}

pub fn assert_key_trading_not_paused(env: &Env, key_id: &Address) -> Result<(), ContractError> {
    if is_key_trading_paused(env, key_id) {
        return Err(ContractError::GlobalTradingHalted);
    }
    Ok(())
}

/// Loads the configured global-pause admin set, or `Unauthorized` if unset.
pub fn read_global_pause_admins(env: &Env) -> Result<MultisigAdmins, ContractError> {
    env.storage()
        .persistent()
        .get(&constants::storage::GLOBAL_PAUSE_ADMINS)
        .ok_or(ContractError::Unauthorized)
}

/// Asserts `caller` is a member of the global-pause admin set.
pub fn assert_global_pause_admin(
    config: &MultisigAdmins,
    caller: &Address,
) -> Result<(), ContractError> {
    for admin in config.admins.iter() {
        if admin == *caller {
            return Ok(());
        }
    }
    Err(ContractError::Unauthorized)
}

/// Counts how many distinct configured admins currently have a `kind` vote recorded.
pub fn count_global_votes(env: &Env, config: &MultisigAdmins, kind: GlobalVoteKind) -> u32 {
    let mut count = 0u32;
    for admin in config.admins.iter() {
        let key = match kind {
            GlobalVoteKind::Pause => constants::storage::global_pause_vote(&admin),
            GlobalVoteKind::Resume => constants::storage::global_resume_vote(&admin),
        };
        if env
            .storage()
            .persistent()
            .get::<DataKey, bool>(&key)
            .unwrap_or(false)
        {
            count += 1;
        }
    }
    count
}

/// Clears every pending pause and resume vote for the configured admin set.
///
/// Called after each successful toggle so a subsequent action starts from a
/// clean slate and stale votes can never carry over.
pub fn clear_global_votes(env: &Env, config: &MultisigAdmins) {
    for admin in config.admins.iter() {
        env.storage()
            .persistent()
            .remove(&constants::storage::global_pause_vote(&admin));
        env.storage()
            .persistent()
            .remove(&constants::storage::global_resume_vote(&admin));
    }
}

/// Rejects a timelocked upgrade while the protocol is frozen.
///
/// Both freeze primitives are honoured: the single-admin `pause` and the 2-of-N
/// `global_pause`. The upgrade path is the most dangerous state transition the
/// contract has, so it must not be the one operation a freeze fails to cover.
pub fn assert_upgrade_not_frozen(env: &Env) -> Result<(), ContractError> {
    if is_paused(env) || is_global_trading_paused(env) {
        return Err(ContractError::ContractFrozen);
    }
    Ok(())
}

/// Decodes the 32-byte WASM hash carried in a `TimelockChangeType::Upgrade`
/// payload.
///
/// The length is checked before decoding so a malformed payload is rejected
/// outright rather than being truncated into a valid-looking hash. Both steps
/// return a typed error, so a hostile proposer can never abort the contract by
/// way of its payload.
pub fn decode_upgrade_payload(payload: &Bytes) -> Result<BytesN<32>, ContractError> {
    if payload.len() != 32 {
        return Err(ContractError::InvalidUpgradePayload);
    }
    BytesN::<32>::try_from(payload).map_err(|_| ContractError::InvalidUpgradePayload)
}

/// Counts distinct members of `config` who have approved the upgrade `action_id`.
pub fn count_upgrade_approvals(env: &Env, config: &MultisigAdmins, action_id: u32) -> u32 {
    let mut count = 0u32;
    for admin in config.admins.iter() {
        let key = constants::storage::upgrade_approval_vote(&admin, action_id);
        if env
            .storage()
            .persistent()
            .get::<DataKey, bool>(&key)
            .unwrap_or(false)
        {
            count += 1;
        }
    }
    count
}

/// Clears every approval recorded against `action_id` so a completed or cancelled
/// upgrade can never inherit stale votes.
pub fn clear_upgrade_approvals(env: &Env, config: &MultisigAdmins, action_id: u32) {
    for admin in config.admins.iter() {
        env.storage()
            .persistent()
            .remove(&constants::storage::upgrade_approval_vote(
                &admin, action_id,
            ));
    }
}

/// The logic (WASM) build currently in effect, once one has been recorded.
pub fn read_logic_address(env: &Env) -> Option<BytesN<32>> {
    env.storage()
        .persistent()
        .get(&constants::storage::LAST_APPLIED_WASM)
}

pub fn is_blacklisted(env: &Env, wallet: &Address) -> bool {
    env.storage()
        .persistent()
        .get::<DataKey, bool>(&constants::storage::blacklisted(wallet))
        .unwrap_or(false)
}

pub fn assert_not_blacklisted(env: &Env, wallet: &Address) -> Result<(), ContractError> {
    if is_blacklisted(env, wallet) {
        return Err(ContractError::WalletBlacklisted);
    }
    Ok(())
}

/// Returns `true` when the wallet has frozen its own position for this key.
pub fn is_position_frozen(env: &Env, key_id: &Address, wallet: &Address) -> bool {
    env.storage()
        .persistent()
        .get::<DataKey, bool>(&constants::storage::position_frozen(key_id, wallet))
        .unwrap_or(false)
}

pub fn assert_position_not_frozen(
    env: &Env,
    key_id: &Address,
    wallet: &Address,
) -> Result<(), ContractError> {
    if is_position_frozen(env, key_id, wallet) {
        return Err(ContractError::FrozenPosition);
    }
    Ok(())
}

/// Rejects buys while a creator's archived state is being restored (#709).
///
/// Reads stay available during the `Restoring` window; only writes are held off.
pub fn assert_creator_not_restoring(env: &Env, creator: &Address) -> Result<(), ContractError> {
    if read_creator_lifecycle(env, creator) == CreatorLifecycle::Restoring {
        return Err(ContractError::StateRestoring);
    }
    Ok(())
}

/// Reads the protocol-wide buy deadline ledger, if one has been configured.
pub fn read_global_deadline(env: &Env) -> Option<u32> {
    env.storage()
        .persistent()
        .get::<DataKey, u32>(&constants::storage::GLOBAL_DEADLINE_LEDGER)
}

/// Rejects the call once the configured global deadline ledger has been reached.
///
/// The deadline is exclusive: the last ledger on which a buy is accepted is
/// `deadline - 1`, so a buy submitted *at* the deadline is already too late.
/// With no deadline configured the check is a no-op.
pub fn assert_before_global_deadline(env: &Env) -> Result<(), ContractError> {
    if let Some(deadline) = read_global_deadline(env) {
        if env.ledger().sequence() >= deadline {
            return Err(ContractError::DeadlinePassed);
        }
    }
    Ok(())
}

/// Rejects a transfer that would leave the recipient above the creator's
/// per-wallet holding cap (the same cap `buy_key` enforces).
pub fn assert_within_holding_cap(
    env: &Env,
    creator: &Address,
    new_balance: u32,
) -> Result<(), ContractError> {
    if let Some(cap) = env
        .storage()
        .persistent()
        .get::<DataKey, u32>(&constants::storage::max_keys_per_wallet(creator))
    {
        if new_balance > cap {
            return Err(ContractError::WalletCapExceeded);
        }
    }
    Ok(())
}

/// Default referral reward rate applied when `set_referral_fee_bps` was never
/// called (50% of the trade fee).
pub const DEFAULT_REFERRAL_RATE_BPS: u32 = 5_000;
/// Referral count at which a referrer upgrades from tier 1 to tier 2.
pub const REFERRAL_TIER_2_MIN_COUNT: u32 = 10;
/// Referral count at which a referrer upgrades from tier 2 to tier 3.
pub const REFERRAL_TIER_3_MIN_COUNT: u32 = 50;
/// Tier 1 (0-9 referrals) multiplier: 1x.
pub const REFERRAL_TIER_1_MULTIPLIER_BPS: u32 = 10_000;
/// Tier 2 (10-49 referrals) multiplier: 1.5x.
pub const REFERRAL_TIER_2_MULTIPLIER_BPS: u32 = 15_000;
/// Tier 3 (50+ referrals) multiplier: 2x.
pub const REFERRAL_TIER_3_MULTIPLIER_BPS: u32 = 20_000;

/// Maps a referrer's referral count to its tier (1, 2 or 3).
pub fn referral_tier_for_count(count: u32) -> u32 {
    if count >= REFERRAL_TIER_3_MIN_COUNT {
        3
    } else if count >= REFERRAL_TIER_2_MIN_COUNT {
        2
    } else {
        1
    }
}

/// Maps a referral tier to its reward multiplier in basis points.
pub fn referral_tier_multiplier_bps(tier: u32) -> u32 {
    match tier {
        3 => REFERRAL_TIER_3_MULTIPLIER_BPS,
        2 => REFERRAL_TIER_2_MULTIPLIER_BPS,
        _ => REFERRAL_TIER_1_MULTIPLIER_BPS,
    }
}

/// Reads the number of wallets that registered `referrer` as their referrer.
pub fn read_referral_count(env: &Env, referrer: &Address) -> u32 {
    env.storage()
        .persistent()
        .get(&ReferralKey::Count(referrer.clone()))
        .unwrap_or(0)
}

/// Reads the registered referrer for `wallet`, if any.
pub fn read_registered_referrer(env: &Env, wallet: &Address) -> Option<Address> {
    env.storage()
        .persistent()
        .get(&constants::storage::referrer_of(wallet))
}

/// Computes the referral reward for `trade_fee` using the configured referral
/// rate and the referrer's tier multiplier.
pub fn compute_referral_reward(
    env: &Env,
    referrer: &Address,
    trade_fee: i128,
) -> Result<i128, ContractError> {
    if trade_fee <= 0 {
        return Ok(0);
    }
    let rate_bps: u32 = env
        .storage()
        .persistent()
        .get(&constants::storage::referral_fee_bps())
        .unwrap_or(DEFAULT_REFERRAL_RATE_BPS);
    let tier = referral_tier_for_count(read_referral_count(env, referrer));
    let multiplier_bps = referral_tier_multiplier_bps(tier);
    let base = trade_fee
        .checked_mul(i128::from(rate_bps))
        .ok_or(ContractError::Overflow)?
        / i128::from(fee::BPS_MAX);
    let reward = base
        .checked_mul(i128::from(multiplier_bps))
        .ok_or(ContractError::Overflow)?
        / i128::from(fee::BPS_MAX);
    // The reward is paid from the protocol fee share, so it can never exceed
    // the fee itself. A tier multiplier above 1x could otherwise exceed the
    // fee when a high referral rate is configured.
    Ok(reward.min(trade_fee))
}

/// Computes and credits a referral reward to `referrer`'s earnings ledger and
/// cumulative rewards total. Emits `ReferralFeePaidEvent` when the reward is
/// positive. Returns the credited amount.
pub fn credit_referral_reward(
    env: &Env,
    referrer: &Address,
    trade_fee: i128,
) -> Result<i128, ContractError> {
    let reward = compute_referral_reward(env, referrer, trade_fee)?;
    if reward <= 0 {
        return Ok(0);
    }

    let balance_key = constants::storage::referral_earnings(referrer);
    let current: i128 = env.storage().persistent().get(&balance_key).unwrap_or(0);
    let updated = current.checked_add(reward).ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&balance_key, &updated);
    extend_key_ttl_to_full_window(env, &balance_key);

    let total_key = ReferralKey::TotalRewards(referrer.clone());
    let total: i128 = env.storage().persistent().get(&total_key).unwrap_or(0);
    let new_total = total.checked_add(reward).ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&total_key, &new_total);
    extend_key_ttl_to_full_window(env, &total_key);

    env.events().publish(
        (events::referral_fee_paid_topics(),),
        events::ReferralFeePaidEvent {
            referrer: referrer.clone(),
            amount: reward,
        },
    );
    Ok(reward)
}

/// Resolves the referrer for a trade. An explicit referrer wins; otherwise the
/// wallet's registered referrer is used on every referred trade.
/// Returns the referrer and whether it came from the registration.
pub fn resolve_registered_referrer(
    env: &Env,
    wallet: &Address,
    explicit: Option<Address>,
) -> (Option<Address>, bool) {
    if explicit.is_some() {
        return (explicit, false);
    }
    let registered = read_registered_referrer(env, wallet);
    let is_registered = registered.is_some();
    (registered, is_registered)
}

pub fn assert_creator_or_admin(
    env: &Env,
    caller: &Address,
    creator: &Address,
) -> Result<(), ContractError> {
    read_registered_creator_profile(env, creator)?;
    if caller == creator {
        return Ok(());
    }
    assert_is_admin(env, caller)
}

pub(crate) fn assert_is_admin(env: &Env, caller: &Address) -> Result<(), ContractError> {
    let admin: Address = env
        .storage()
        .persistent()
        .get(&constants::storage::ADMIN_ADDRESS)
        .ok_or(ContractError::Unauthorized)?;
    if *caller != admin {
        return Err(ContractError::Unauthorized);
    }
    Ok(())
}

/// Asserts that `caller` is either the protocol admin or the registered
/// governance contract (issue #924).
///
/// Mirrors [`assert_creator_or_admin`]: the first check wins, and a caller that
/// satisfies neither is rejected with [`ContractError::Unauthorized`]. When no
/// governance address has been configured, the check is admin-only.
pub fn assert_is_admin_or_governance(env: &Env, caller: &Address) -> Result<(), ContractError> {
    if assert_is_admin(env, caller).is_ok() {
        return Ok(());
    }
    assert_is_governance(env, caller)
}

/// Reads the flat, stored fee configuration without any dynamic-tier adjustment.
///
/// Configuration views report what an admin set. Use
/// [`CreatorKeysContract::get_dynamic_fee_view`] or
/// [`CreatorKeysContract::get_current_fee`] for the fee a trade will actually pay.
pub fn read_effective_fee_config(env: &Env) -> Option<fee::FeeConfig> {
    effective_fee_config(env)
}

pub fn read_required_effective_fee_config(env: &Env) -> Result<fee::FeeConfig, ContractError> {
    read_effective_fee_config(env).ok_or(ContractError::FeeConfigNotSet)
}

/// Resolves the curve slope that applies to `creator`.
///
/// A reached supply milestone takes precedence over the creator's reset override;
/// otherwise the reset override takes precedence over the protocol-wide slope.
pub(crate) fn resolve_curve_slope(env: &Env, creator: &Address) -> i128 {
    supply_milestones::curve_slope_override(env, creator)
        .or_else(|| read_creator_slope(env, creator))
        .unwrap_or_else(|| read_curve_slope(env))
}

pub fn read_protocol_fee_config(env: &Env) -> Option<fee::FeeConfig> {
    env.storage()
        .persistent()
        .get(&constants::storage::FEE_CONFIG)
}

/// Reads the protocol fee basis points from storage, panicking if uninitialized.
///
/// # Panics
///
/// Panics with a descriptive message if called before contract initialization
/// (when no fee configuration has been stored).
pub fn read_protocol_fee_bps(env: &Env) -> u32 {
    read_protocol_fee_config(env)
        .expect("read_protocol_fee_bps: contract is uninitialized (protocol_fee_bps not set)")
        .protocol_bps
}

/// Validates that an address is not the Stellar zero address.
///
/// The zero address (`GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF`)
/// is the all-zero public key. Setting it as a fee recipient would silently
/// burn all protocol fees. This helper rejects it at the point of assignment.
/// Returns the canonical Stellar zero address, used as the placeholder
/// destination for funds the contract holds on behalf of an unassigned
/// recipient.
pub fn zero_address(env: &Env) -> Address {
    Address::from_string(&String::from_str(
        env,
        "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
    ))
}

pub fn validate_non_zero_address(env: &Env, addr: &Address) -> Result<(), ContractError> {
    if *addr == zero_address(env) {
        return Err(ContractError::ZeroAddress);
    }
    Ok(())
}

pub fn read_required_protocol_fee_config(env: &Env) -> Result<fee::FeeConfig, ContractError> {
    read_protocol_fee_config(env).ok_or(ContractError::FeeConfigNotSet)
}

pub fn read_protocol_fee_recipient_balance(env: &Env) -> i128 {
    env.storage()
        .persistent()
        .get(&constants::storage::PROTOCOL_FEE_RECIPIENT_BALANCE)
        .unwrap_or(0)
}

pub fn next_trade_id(env: &Env) -> Result<u64, ContractError> {
    let current = env
        .storage()
        .persistent()
        .get(&constants::storage::NEXT_TRADE_ID)
        .unwrap_or(0u64);
    let next = current.checked_add(1).ok_or(ContractError::Overflow)?;
    env.storage()
        .persistent()
        .set(&constants::storage::NEXT_TRADE_ID, &next);
    extend_key_ttl_to_full_window(env, &constants::storage::NEXT_TRADE_ID);
    Ok(next)
}

pub fn credit_protocol_fee_recipient_balance(env: &Env, amount: i128) -> Result<(), ContractError> {
    if amount <= 0 {
        return Ok(());
    }
    let updated = read_protocol_fee_recipient_balance(env)
        .checked_add(amount)
        .ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(
        &constants::storage::PROTOCOL_FEE_RECIPIENT_BALANCE,
        &updated,
    );
    extend_key_ttl_to_full_window(env, &constants::storage::PROTOCOL_FEE_RECIPIENT_BALANCE);
    Ok(())
}

/// Reads the accumulated treasury balance, returning `0` when none is stored.
pub fn read_treasury_balance(env: &Env) -> i128 {
    env.storage()
        .persistent()
        .get(&constants::storage::TREASURY_BALANCE)
        .unwrap_or(0)
}

/// Credits `amount` to the protocol treasury balance.
pub fn credit_treasury_balance(env: &Env, amount: i128) -> Result<(), ContractError> {
    if amount <= 0 {
        return Ok(());
    }
    let updated = read_treasury_balance(env)
        .checked_add(amount)
        .ok_or(ContractError::Overflow)?;
    env.storage()
        .persistent()
        .set(&constants::storage::TREASURY_BALANCE, &updated);
    extend_key_ttl_to_full_window(env, &constants::storage::TREASURY_BALANCE);
    Ok(())
}

/// Reads the protocol trade fee configuration set via `set_protocol_fee`.
///
/// Returns `None` until both the fee rate and the treasury address have been
/// configured, so the trade fee stays dormant on deployments that never opt in.
pub fn read_trade_fee_config(env: &Env) -> Option<(u32, Address)> {
    let fee_bps: u32 = env
        .storage()
        .persistent()
        .get(&constants::storage::PROTOCOL_FEE_BPS)?;
    let treasury: Address = env
        .storage()
        .persistent()
        .get(&constants::storage::TREASURY_ADDRESS)?;
    Some((fee_bps, treasury))
}

/// Pure computation of the protocol trade fee owed on `amount`.
///
/// Returns `0` when the trade fee is not configured, the rate is zero, or the
/// amount is non-positive. Mirrors the deduction performed by
/// [`collect_protocol_trade_fee`] so slippage and quote math stay consistent.
pub fn compute_trade_fee(env: &Env, key_id: &Address, amount: i128) -> Result<i128, ContractError> {
    let Some((configured_bps, _)) = read_trade_fee_config(env) else {
        return Ok(0);
    };
    if configured_bps == 0 {
        return Ok(0);
    }
    let discount_bps = env
        .storage()
        .instance()
        .get::<_, Address>(&FeatureKey::ActiveDiscountWallet)
        .map(|wallet| get_fee_discount_for_wallet(env, &wallet))
        .unwrap_or(0);
    let fee_bps = dynamic_fees::current_fee_bps(env, key_id)?;
    let discounted_bps = fee_bps
        .checked_mul(fee::BPS_MAX.saturating_sub(discount_bps))
        .ok_or(ContractError::Overflow)?
        / fee::BPS_MAX;
    fee::apply_percentage_fee(amount, discounted_bps).ok_or(ContractError::Overflow)
}

/// Deducts the protocol trade fee from `amount`, credits it to the protocol
/// treasury balance, routes a fixed share into the creator's staking rewards
/// pool and emits a [`events::FEE_COLLECTED_EVENT_NAME`] event.
///
/// Returns the net remainder that flows into the creator/seller payout math.
/// With a rate of 0 bps no treasury credit, pool credit or event is produced
/// and the full amount is returned unchanged.
pub fn collect_protocol_trade_fee(
    env: &Env,
    creator: &Address,
    amount: i128,
) -> Result<i128, ContractError> {
    let trade_fee = compute_trade_fee(env, creator, amount)?;
    let net_amount = if trade_fee > 0 {
        let (_, treasury) = read_trade_fee_config(env).ok_or(ContractError::FeeConfigNotSet)?;
        let trade_id = next_trade_id(env)?;
        // When the key has a per-key split, route the whole trade fee to the
        // three destinations atomically. Otherwise keep the legacy treasury +
        // staking-pool routing.
        if crate::fee_split::read_config(env, creator).is_some() {
            crate::fee_split::distribute(env, creator, trade_fee)?;
        } else {
            credit_treasury_balance(env, trade_fee)?;
            credit_staking_rewards_pool(env, creator, trade_fee)?;
        }
        env.events().publish(
            events::fee_collected_topics_with_trade_id(&treasury, trade_id),
            events::FeeCollectedEvent {
                treasury: treasury.clone(),
                trade_id,
                amount,
                fee: trade_fee,
                ledger: env.ledger().sequence(),
            },
        );
        fee::checked_sub_i128(amount, trade_fee).ok_or(ContractError::Overflow)?
    } else {
        amount
    };
    dynamic_fees::record_trade(env, creator, amount)?;
    Ok(net_amount)
}

/// Reads a creator's staking rewards pool state, tolerating the pre-upgrade
/// layout written by releases that predate the `total_weight` field.
///
/// `#[contracttype]` structs are stored as maps keyed by field name and decoded
/// into a fixed-length slice, so unpacking a shorter legacy map straight into
/// [`StakingRewardsState`] traps with `UnexpectedSize`. Reading the raw map and
/// pulling fields by name keeps upgrades from older releases working.
pub fn read_staking_rewards_state(env: &Env, pool_key: &DataKey) -> StakingRewardsState {
    let fallback = StakingRewardsState {
        pool: 0,
        total_staked: 0,
        total_weight: 0,
    };
    let Some(raw) = env.storage().persistent().get::<_, Val>(pool_key) else {
        return fallback;
    };
    let Ok(map) = Map::<Symbol, Val>::try_from_val(env, &raw) else {
        return fallback;
    };
    let pool = map
        .get(Symbol::new(env, "pool"))
        .and_then(|v| i128::try_from_val(env, &v).ok())
        .unwrap_or(0);
    let total_staked = map
        .get(Symbol::new(env, "total_staked"))
        .and_then(|v| u32::try_from_val(env, &v).ok())
        .unwrap_or(0);
    let total_weight = map
        .get(Symbol::new(env, "total_weight"))
        .and_then(|v| i128::try_from_val(env, &v).ok())
        .unwrap_or(0);
    StakingRewardsState {
        pool,
        total_staked,
        total_weight,
    }
}

/// Credits the configured share of a protocol trade fee into the creator's
/// staking rewards pool. No-op for zero share/dormant pools (the pool entry is
/// only created once a fee actually accrues).
pub fn credit_staking_rewards_pool(
    env: &Env,
    creator: &Address,
    trade_fee: i128,
) -> Result<(), ContractError> {
    let share = fee::apply_percentage_fee(trade_fee, crate::staking::REWARDS_SHARE_BPS)
        .ok_or(ContractError::Overflow)?;
    if share == 0 {
        return Ok(());
    }
    let pool_key = constants::storage::staking_rewards_pool(creator);
    let mut state = read_staking_rewards_state(env, &pool_key);
    state.pool = state
        .pool
        .checked_add(share)
        .ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&pool_key, &state);
    extend_key_ttl_to_full_window(env, &pool_key);
    Ok(())
}

/// Maps [`ContractError`] values raised by shared guards (`assert_not_paused`,
/// `read_registered_creator_profile`) into the [`StakingError`] surface used by
/// the staking lifecycle entrypoints.
pub fn map_staking_error(err: ContractError) -> StakingError {
    match err {
        ContractError::Overflow => StakingError::Overflow,
        ContractError::NotRegistered => StakingError::NotRegistered,
        ContractError::ProtocolPaused => StakingError::ProtocolPaused,
        ContractError::Unauthorized => StakingError::Overflow,
        _ => StakingError::Overflow,
    }
}

/// Decrements the holder's staked balance when a position is closed, removing
/// the storage entry once it hits zero (mirroring `unstake_keys`).
pub fn sub_staked_balance(env: &Env, creator: &Address, holder: &Address, amount: u32) {
    let staked_balance_key = constants::storage::staked_balance(creator, holder);
    let current_staked: u32 = env
        .storage()
        .persistent()
        .get(&staked_balance_key)
        .unwrap_or(0);
    if let Some(new_staked) = current_staked.checked_sub(amount) {
        if new_staked == 0 {
            env.storage().persistent().remove(&staked_balance_key);
        } else {
            env.storage()
                .persistent()
                .set(&staked_balance_key, &new_staked);
            extend_key_ttl_to_full_window(env, &staked_balance_key);
        }
    }
}

/// Reads the configured sell lockup duration in seconds.
///
/// Returns `None` until `set_lockup_duration` has been called, so sells are
/// never time-gated on deployments that do not opt in to the lockup.
pub fn read_lockup_duration_secs(env: &Env) -> Option<u64> {
    env.storage()
        .persistent()
        .get(&constants::storage::LOCKUP_DURATION_SECS)
}

pub fn read_investor_lockup(env: &Env, wallet: &Address, key_id: &Address) -> Option<u64> {
    env.storage()
        .persistent()
        .get(&constants::storage::investor_lockup(wallet, key_id))
}

pub fn investor_lockup_status(env: &Env, wallet: &Address, key_id: &Address) -> (bool, u64) {
    let Some(unlock_timestamp) = read_investor_lockup(env, wallet, key_id) else {
        return (false, 0);
    };
    let now = env.ledger().timestamp();
    if now >= unlock_timestamp {
        (false, 0)
    } else {
        (true, unlock_timestamp - now)
    }
}

pub fn enforce_investor_lockup(
    env: &Env,
    wallet: &Address,
    key_id: &Address,
) -> Result<(), ContractError> {
    let storage_key = constants::storage::investor_lockup(wallet, key_id);
    if let Some(unlock_timestamp) = read_investor_lockup(env, wallet, key_id) {
        let released_at = env.ledger().timestamp();
        if released_at < unlock_timestamp {
            return Err(ContractError::LockupActive);
        }
        env.storage().persistent().remove(&storage_key);
        env.events().publish(
            events::lockup_released_topics(wallet, key_id),
            events::LockupReleasedEvent {
                wallet: wallet.clone(),
                key_id: key_id.clone(),
                unlock_timestamp,
                released_at,
            },
        );
    }
    Ok(())
}

pub fn read_flash_loan_guard_ledgers(env: &Env) -> u32 {
    env.storage()
        .persistent()
        .get(&constants::storage::FLASH_LOAN_GUARD_LEDGERS)
        .unwrap_or(DEFAULT_FLASH_LOAN_GUARD_LEDGERS)
}

pub fn assert_flash_loan_guard(
    env: &Env,
    creator: &Address,
    wallet: &Address,
) -> Result<(), ContractError> {
    let Some(last_buy_ledger): Option<u32> = env
        .storage()
        .persistent()
        .get(&constants::storage::last_buy_ledger(creator, wallet))
    else {
        return Ok(());
    };

    let current_ledger = env.ledger().sequence();
    if current_ledger.saturating_sub(last_buy_ledger) >= read_flash_loan_guard_ledgers(env) {
        return Ok(());
    }

    env.events().publish(
        events::flash_loan_blocked_topics(wallet, creator),
        events::FlashLoanBlockedEvent {
            wallet: wallet.clone(),
            key_id: creator.clone(),
            ledger: current_ledger,
        },
    );
    Err(ContractError::FlashLoanDetected)
}

pub fn propagate_flash_loan_guard_ledger(
    env: &Env,
    creator: &Address,
    from: &Address,
    to: &Address,
) {
    let Some(from_ledger): Option<u32> = env
        .storage()
        .persistent()
        .get(&constants::storage::last_buy_ledger(creator, from))
    else {
        return;
    };

    let to_key = constants::storage::last_buy_ledger(creator, to);
    let to_ledger: Option<u32> = env.storage().persistent().get(&to_key);
    let inherited = to_ledger.map_or(from_ledger, |existing| existing.max(from_ledger));
    if to_ledger != Some(inherited) {
        env.storage().persistent().set(&to_key, &inherited);
        extend_key_ttl_to_full_window(env, &to_key);
    }
}

/// Reads the total keys currently staked across all holders for a creator.
pub fn read_total_staked(env: &Env, creator: &Address) -> u32 {
    env.storage()
        .persistent()
        .get(&constants::storage::total_staked(creator))
        .unwrap_or(0)
}

/// Returns the canonical default [`RetentionPolicy`].
pub fn default_retention_policy() -> RetentionPolicy {
    RetentionPolicy {
        retention_days: retention::DEFAULT_RETENTION_DAYS,
        partition_strategy: retention::DEFAULT_PARTITION_STRATEGY,
        compression_enabled: retention::DEFAULT_COMPRESSION_ENABLED,
        batch_size: retention::DEFAULT_BATCH_SIZE,
    }
}

/// Reads the current archive retention policy from storage, falling back to defaults.
pub fn read_retention_policy(env: &Env) -> RetentionPolicy {
    env.storage()
        .persistent()
        .get(&constants::storage::RETENTION_POLICY)
        .unwrap_or_else(default_retention_policy)
}

/// Returns the canonical default [`LeaderboardConfig`].
pub fn default_leaderboard_config() -> LeaderboardConfig {
    LeaderboardConfig {
        top_n: leaderboard::DEFAULT_TOP_N,
        retention_ledgers: leaderboard::DEFAULT_RETENTION_LEDGERS,
    }
}

/// Reads the leaderboard configuration from storage, falling back to defaults.
pub fn read_leaderboard_config(env: &Env) -> LeaderboardConfig {
    env.storage()
        .persistent()
        .get(&LeaderboardKey::Config)
        .unwrap_or_else(default_leaderboard_config)
}

/// Buy-side slippage guard: rejects only when the execution price is above the
/// caller's `max_price` ceiling.
pub fn check_buy_slippage(
    execution_price: i128,
    max_price: Option<i128>,
) -> Result<(), ContractError> {
    if let Some(max) = max_price {
        if execution_price > max {
            return Err(ContractError::SlippageExceeded);
        }
    }
    Ok(())
}

/// Sell-side slippage guard: rejects only when the execution proceeds are below
/// the caller's `min_proceeds` floor.
pub fn check_sell_slippage(
    execution_proceeds: i128,
    min_proceeds: Option<i128>,
) -> Result<(), ContractError> {
    if let Some(min) = min_proceeds {
        if execution_proceeds < min {
            return Err(ContractError::SlippageExceeded);
        }
    }
    Ok(())
}

/// Cooldown guard: rejects while fewer than `cooldown` ledgers have elapsed
/// since the wallet's previous buy. A `cooldown` of `0` never blocks.
pub fn check_trade_cooldown(
    current_ledger: u32,
    last_buy_ledger: u32,
    cooldown: u32,
) -> Result<(), ContractError> {
    if cooldown > 0 && current_ledger.saturating_sub(last_buy_ledger) < cooldown {
        return Err(ContractError::CooldownActive);
    }
    Ok(())
}

pub fn assert_buy_price_slippage(
    env: &Env,
    creator: &Address,
    price: i128,
    max_price: Option<i128>,
) -> Result<(), ContractError> {
    if let Some(max) = max_price {
        check_buy_slippage(price, max_price)?;
        env.events().publish(
            events::slippage_check_passed_topics(creator),
            events::SlippageCheckPassedEvent {
                creator_id: creator.clone(),
                actual_amount: price,
                bound: max,
                ledger: env.ledger().sequence(),
            },
        );
    }
    Ok(())
}

pub fn assert_buyback_total_cost_slippage(
    total_cost: i128,
    max_total_cost: Option<i128>,
) -> Result<(), ContractError> {
    check_buy_slippage(total_cost, max_total_cost)
}

pub fn compute_sell_proceeds(
    env: &Env,
    creator: &Address,
    price: i128,
) -> Result<i128, ContractError> {
    // The protocol trade fee is deducted before the creator/seller split, so
    // proceeds are computed on the net amount to mirror the sell execution path.
    let trade_fee = compute_trade_fee(env, creator, price)?;
    let net_price = fee::checked_sub_i128(price, trade_fee).ok_or(ContractError::Overflow)?;
    if read_effective_fee_config(env).is_none() {
        return Ok(net_price);
    }
    let (creator_fee, protocol_fee) =
        CreatorKeysContract::compute_fees_for_payment(env.clone(), net_price)?;
    let fees = fee::checked_fee_sum(creator_fee, protocol_fee).ok_or(ContractError::Overflow)?;
    fee::checked_sub_i128(net_price, fees).ok_or(ContractError::SellUnderflow)
}

pub fn assert_sell_proceeds_slippage(
    env: &Env,
    creator: &Address,
    price: i128,
    min_proceeds: Option<i128>,
) -> Result<(), ContractError> {
    if let Some(min) = min_proceeds {
        let proceeds = compute_sell_proceeds(env, creator, price)?;
        check_sell_slippage(proceeds, min_proceeds)?;
        env.events().publish(
            events::slippage_check_passed_topics(creator),
            events::SlippageCheckPassedEvent {
                creator_id: creator.clone(),
                actual_amount: proceeds,
                bound: min,
                ledger: env.ledger().sequence(),
            },
        );
    }
    Ok(())
}

/// Computes the bonding-curve spot price before and after a swap of `amount`
/// keys in `direction`, together with the impact between them in basis points.
///
/// The pre-swap price is the current spot price at the live supply. The
/// post-swap price is the spot price the curve would report once the whole
/// trade has moved supply: `supply + amount` for a buy, `supply - amount`
/// for a sell. Impact is the absolute relative move between the two prices,
/// scaled by 10 000 (see [`compute_slippage_bps`]).
///
/// Returns `(pre_price, post_price, impact_bps)`.
///
/// # Errors
///
/// - [`ContractError::KeyPriceNotSet`] if no base key price is configured.
/// - [`ContractError::NotRegistered`] if the creator is not registered.
/// - [`ContractError::InsufficientSupply`] for a sell larger than the live supply.
/// - [`ContractError::Overflow`] on arithmetic overflow or a zero pre-swap price.
pub fn compute_swap_price_impact(
    env: &Env,
    creator: &Address,
    amount: u32,
    direction: SwapDirection,
) -> Result<(i128, i128, u32), ContractError> {
    let base_price: i128 = env
        .storage()
        .persistent()
        .get(&constants::storage::KEY_PRICE)
        .ok_or(ContractError::KeyPriceNotSet)?;

    let profile = read_registered_creator_profile(env, creator)?;
    let supply = profile.supply;

    let post_supply = match direction {
        SwapDirection::Buy => supply.checked_add(amount).ok_or(ContractError::Overflow)?,
        SwapDirection::Sell => supply
            .checked_sub(amount)
            .ok_or(ContractError::InsufficientSupply)?,
    };

    let pre_price = compute_bonding_curve_price(env, creator, base_price, supply)?;
    let post_price = compute_bonding_curve_price(env, creator, base_price, post_supply)?;
    let impact_bps = compute_slippage_bps(pre_price, post_price)?;
    Ok((pre_price, post_price, impact_bps))
}

/// Sums the bonding-curve price of each key a `amount`-key buy would mint,
/// walking the curve from `start_supply` upwards. This is the exact budget
/// [`CreatorKeysContract::buy_keys`] needs to fill the whole order.
pub fn compute_swap_buy_cost(
    env: &Env,
    creator: &Address,
    base_price: i128,
    start_supply: u32,
    amount: u32,
) -> Result<i128, ContractError> {
    let mut total: i128 = 0;
    for i in 0..amount {
        let supply = start_supply.checked_add(i).ok_or(ContractError::Overflow)?;
        let price = compute_bonding_curve_price(env, creator, base_price, supply)?;
        total = total.checked_add(price).ok_or(ContractError::Overflow)?;
    }
    Ok(total)
}

pub fn assert_max_slippage_bps(
    env: &Env,
    creator: &Address,
    reference_price: i128,
    execution_price_after_fees: i128,
    max_slippage_bps: Option<u32>,
) -> Result<(), ContractError> {
    if let Some(max_bps) = max_slippage_bps {
        if max_bps > 0 && reference_price > 0 {
            let diff = if execution_price_after_fees > reference_price {
                execution_price_after_fees - reference_price
            } else {
                reference_price - execution_price_after_fees
            };
            let actual_bps = ((diff * 10_000) / reference_price) as u32;
            if actual_bps > max_bps {
                env.events().publish(
                    (soroban_sdk::symbol_short!("imp_ex"), creator.clone()),
                    (actual_bps, max_bps),
                );
                let payload = events::SlippageExceeded {
                    quoted_price: reference_price,
                    executed_price: execution_price_after_fees,
                    slippage_bps: actual_bps,
                };
                env.events()
                    .publish(events::slippage_exceeded_topics(creator), payload.clone());
                env.events().publish(
                    (
                        soroban_sdk::Symbol::new(env, "SlippageExceeded"),
                        creator.clone(),
                    ),
                    payload,
                );
                return Err(ContractError::SlippageExceeded);
            }
        }
    }
    Ok(())
}

pub fn accrue_sell_trade_fees(
    env: &Env,
    creator: &Address,
    seller: &Address,
    price: i128,
) -> Result<(), ContractError> {
    // Deduct the protocol trade fee first so the treasury is paid before the
    // creator/seller split is computed on the remainder.
    let net_price = collect_protocol_trade_fee(env, creator, price)?;

    if read_effective_fee_config(env).is_none() {
        return Ok(());
    }

    bump_persistent_ttl(env, &constants::storage::FEE_CONFIG);

    let (creator_fee, protocol_fee) =
        CreatorKeysContract::compute_fees_for_payment(env.clone(), net_price)?;
    credit_creator_fee(env, creator, creator_fee)?;
    credit_staking_rewards_pool(env, creator, protocol_fee)?;

    // Route the seller's referral share out of the protocol trade fee.
    let mut treasury_fee = protocol_fee;
    if let Some(referrer) = read_registered_referrer(env, seller) {
        let referral_amount = credit_referral_reward(env, &referrer, protocol_fee)?;
        treasury_fee = protocol_fee
            .checked_sub(referral_amount)
            .ok_or(ContractError::Overflow)?;
    }
    credit_treasury_balance(env, treasury_fee)?;

    if env
        .storage()
        .persistent()
        .get::<DataKey, Address>(&constants::storage::PROTOCOL_FEE_RECIPIENT)
        .is_some()
    {
        credit_protocol_fee_recipient_balance(env, treasury_fee)?;
    }

    if let Some(royalty) = read_royalty_config(env, creator) {
        let royalty_amount = fee::apply_percentage_fee(price, royalty.sell_fee_bps)
            .ok_or(ContractError::Overflow)?;
        if royalty_amount > 0 {
            credit_creator_fee_recipient_balance(env, creator, royalty_amount)?;
        }
    }

    Ok(())
}

/// Resolves and validates the shared inputs required by read-only quote methods.
///
/// Reads the key price and creator profile from storage, returning the
/// bonding-curve-adjusted price. Returns the appropriate [`ContractError`] on
/// failure. When the adjusted price is zero, returns `Ok(None)`.
pub fn resolve_quote_inputs(env: &Env, creator: &Address) -> Result<Option<i128>, ContractError> {
    let base_price: i128 = env
        .storage()
        .persistent()
        .get(&constants::storage::KEY_PRICE)
        .ok_or(ContractError::KeyPriceNotSet)?;

    let Some(normalized) = normalize_quote_amount(base_price)? else {
        return Ok(None);
    };

    let profile = read_registered_creator_profile(env, creator)?;
    let curve_price = compute_bonding_curve_price(env, creator, normalized, profile.supply)?;
    normalize_quote_amount(curve_price)
}

/// Resolves the price [`CreatorKeysContract::get_buy_quote`] should report for the next
/// buy, mirroring [`CreatorKeysContract::buy_key`]'s own price resolution: while the
/// creator's supply is below a configured auction's `auction_supply`, the fixed auction
/// price applies instead of the bonding curve.
///
/// Preserves [`resolve_quote_inputs`]'s error-priority ordering (missing base price is
/// reported before an unregistered creator) for every case that isn't auction-specific.
pub fn resolve_buy_quote_price(
    env: &Env,
    creator: &Address,
) -> Result<Option<i128>, ContractError> {
    let base_price: i128 = env
        .storage()
        .persistent()
        .get(&constants::storage::KEY_PRICE)
        .ok_or(ContractError::KeyPriceNotSet)?;

    let Some(normalized) = normalize_quote_amount(base_price)? else {
        return Ok(None);
    };

    let profile = read_registered_creator_profile(env, creator)?;

    let auction_config: Option<AuctionConfig> = env
        .storage()
        .persistent()
        .get(&constants::storage::auction_config(creator));
    if let Some(config) = auction_config {
        if profile.supply < config.auction_supply {
            return normalize_quote_amount(config.auction_price);
        }
    }

    let curve_price = compute_bonding_curve_price(env, creator, normalized, profile.supply)?;
    normalize_quote_amount(curve_price)
}

/// Normalizes quote amounts before fee math is applied.
///
/// Zero-value quote requests are treated as no-op quotes and return `None`.
/// Negative quote amounts are rejected consistently across buy and sell paths.
pub fn normalize_quote_amount(amount: i128) -> Result<Option<i128>, ContractError> {
    if amount < 0 {
        return Err(ContractError::NotPositiveAmount);
    }

    if amount == 0 {
        return Ok(None);
    }

    Ok(Some(amount))
}

pub fn validate_buyback_amount(amount: u32) -> Result<(), ContractError> {
    if amount == 0 {
        return Err(ContractError::NotPositiveAmount);
    }

    Ok(())
}

pub fn compute_buyback_base_price(unit_price: i128, amount: u32) -> Result<i128, ContractError> {
    unit_price
        .checked_mul(i128::from(amount))
        .ok_or(ContractError::Overflow)
}

pub fn read_curve_slope(env: &Env) -> i128 {
    env.storage()
        .persistent()
        .get(&constants::storage::CURVE_SLOPE)
        .unwrap_or(0)
}

pub fn read_royalty_config(env: &Env, creator: &Address) -> Option<RoyaltyConfig> {
    env.storage()
        .persistent()
        .get(&constants::storage::royalty_config(creator))
}

pub fn read_curve_exponent(env: &Env, creator: &Address) -> Option<u32> {
    env.storage()
        .persistent()
        .get(&constants::storage::curve_exponent(creator))
}

pub fn read_graduated_curve(env: &Env, creator: &Address) -> Option<Vec<(u32, u32)>> {
    env.storage()
        .persistent()
        .get(&constants::storage::graduated_curve(creator))
}

/// Validates and persists a graduated curve configuration.
///
/// Shared by [`CreatorKeysContract::set_graduated_curve`] and
/// [`CreatorKeysContract::configure_graduated_curve`]; performs no
/// authorization itself, so callers must have authenticated the key creator.
pub fn write_graduated_curve(
    env: &Env,
    creator: &Address,
    milestones: Vec<(u32, u32)>,
) -> Result<(), CurveConfigError> {
    read_registered_creator_profile(env, creator).map_err(|_| CurveConfigError::NotRegistered)?;

    if milestones.is_empty() || milestones.len() > 5 {
        return Err(CurveConfigError::InvalidMilestoneCount);
    }

    let mut prev_threshold = 0u32;
    for (threshold, exponent) in milestones.iter() {
        if threshold <= prev_threshold {
            return Err(CurveConfigError::ThresholdNotAscending);
        }
        if !(1..=5).contains(&exponent) {
            return Err(CurveConfigError::InvalidExponent);
        }
        prev_threshold = threshold;
    }

    let key = constants::storage::graduated_curve(creator);
    env.storage().persistent().set(&key, &milestones);
    extend_key_ttl_to_full_window(env, &key);

    env.events().publish(
        events::graduated_curve_configured_topics(creator),
        events::GraduatedCurveConfiguredEvent {
            creator: creator.clone(),
            milestones,
            ledger: env.ledger().sequence(),
        },
    );

    Ok(())
}

/// Returns the exponent that applies at `supply`.
///
/// Supply below the first milestone is priced with the base exponent (`1`);
/// each milestone switches to its own exponent once its threshold is reached.
pub fn graduated_exponent_for_supply(milestones: &Vec<(u32, u32)>, supply: u32) -> u32 {
    let mut exponent = 1u32;
    for (threshold, tier_exponent) in milestones.iter() {
        if supply >= threshold {
            exponent = tier_exponent;
        } else {
            break;
        }
    }
    exponent
}

/// Bonding-curve price at `supply` under a graduated milestone schedule.
///
/// Each milestone band is integrated separately: the band starting at the
/// previous threshold is priced with the exponent in force for that band, so
/// the steepness steps up at exactly the configured thresholds and the price
/// stays continuous across them.
pub fn compute_graduated_curve_price(
    milestones: &Vec<(u32, u32)>,
    base_price: i128,
    slope: i128,
    supply: u32,
) -> Result<i128, ContractError> {
    if milestones.is_empty() {
        return Ok(base_price);
    }

    let mut price = base_price;
    let mut band_start = 0u32;
    // Supply below the first milestone uses the base exponent.
    let mut exponent = 1u32;

    for (threshold, tier_exponent) in milestones.iter() {
        if supply <= threshold {
            let span = supply.saturating_sub(band_start) as i128;
            let component = slope
                .checked_mul(checked_pow_i128(span, exponent)?)
                .ok_or(ContractError::Overflow)?;
            return price.checked_add(component).ok_or(ContractError::Overflow);
        }

        let span = (threshold - band_start) as i128;
        let component = slope
            .checked_mul(checked_pow_i128(span, exponent)?)
            .ok_or(ContractError::Overflow)?;
        price = price
            .checked_add(component)
            .ok_or(ContractError::Overflow)?;
        band_start = threshold;
        exponent = tier_exponent;
    }

    let span = (supply - band_start) as i128;
    let component = slope
        .checked_mul(checked_pow_i128(span, exponent)?)
        .ok_or(ContractError::Overflow)?;
    price.checked_add(component).ok_or(ContractError::Overflow)
}

pub fn compute_bonding_curve_price(
    env: &Env,
    creator: &Address,
    base_price: i128,
    supply: u32,
) -> Result<i128, ContractError> {
    let params: Option<CurveParameters> = env
        .storage()
        .persistent()
        .get(&FeatureKey::CreatorCurveParameters(creator.clone()));
    let base_price = params.map(|p| p.intercept).unwrap_or(base_price);
    let divisor: u32 = env
        .storage()
        .persistent()
        .get(&FeatureKey::SplitPriceDivisor(creator.clone()))
        .unwrap_or(1);
    let curve_supply = supply / divisor;
    let raw_price = if let Some(milestones) = read_graduated_curve(env, creator) {
        let slope = params
            .map(|p| p.slope)
            .unwrap_or_else(|| read_curve_slope(env));
        compute_graduated_curve_price(&milestones, base_price, slope, curve_supply)?
    } else if let Some(exponent) = read_curve_exponent(env, creator) {
        let slope = params
            .map(|p| p.slope)
            .unwrap_or_else(|| read_curve_slope(env));
        let supply_exp = checked_pow_i128(curve_supply as i128, exponent)?;
        let supply_component = slope
            .checked_mul(supply_exp)
            .ok_or(ContractError::Overflow)?;
        base_price
            .checked_add(supply_component)
            .ok_or(ContractError::Overflow)?
    } else {
        let preset = env
            .storage()
            .persistent()
            .get(&constants::storage::curve_preset(creator))
            .unwrap_or(CurvePreset::Linear);
        let slope = params
            .map(|p| p.slope)
            .unwrap_or_else(|| resolve_curve_slope(env, creator));
        compute_price(base_price, slope, curve_supply, 1, preset)?
    };
    raw_price
        .checked_div(i128::from(divisor))
        .ok_or(ContractError::Overflow)
}

pub fn checked_pow_i128(base: i128, exp: u32) -> Result<i128, ContractError> {
    math::checked_pow_i128(base, exp).ok_or(ContractError::Overflow)
}

/// Prices `amount` keys bought back-to-back starting at `supply` under `preset`.
///
/// This is the single dispatch point for curve math: the buy and sell paths
/// both price through it, so neither direction can drift from the other. With
/// `amount == 1` it returns the spot price at `supply`; larger amounts sum the
/// per-key prices as supply walks upward.
pub fn compute_price(
    base_price: i128,
    slope: i128,
    supply: u32,
    amount: u32,
    preset: CurvePreset,
) -> Result<i128, ContractError> {
    let curve = match preset {
        CurvePreset::Linear => math::CurveKind::Linear,
        CurvePreset::Quadratic => math::CurveKind::Quadratic,
        CurvePreset::Flat => math::CurveKind::Flat,
    };
    math::compute_price(base_price, slope, supply, amount, curve).ok_or(ContractError::Overflow)
}

pub fn zero_quote_response() -> QuoteResponse {
    QuoteResponse {
        price: 0,
        creator_fee: 0,
        protocol_fee: 0,
        total_amount: 0,
    }
}

/// Formats a quote response with overflow-safe total amount calculation.
///
/// Returns `Err(ContractError::Overflow)` if any addition or subtraction would overflow.
pub fn checked_format_quote_response(
    price: i128,
    creator_fee: i128,
    protocol_fee: i128,
    is_buy: bool,
) -> QuoteViewResult {
    let fees = math::checked_fee_sum(creator_fee, protocol_fee).ok_or(ContractError::Overflow)?;

    let total_amount = if is_buy {
        math::checked_add_i128(price, fees).ok_or(ContractError::Overflow)?
    } else {
        math::checked_sub_i128(price, fees).ok_or(ContractError::SellUnderflow)?
    };

    Ok(QuoteResponse {
        price,
        creator_fee,
        protocol_fee,
        total_amount,
    })
}

pub fn read_dividend_accumulator(env: &Env, creator: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&constants::storage::dividend_accumulator(creator))
        .unwrap_or(0)
}

/// Settles pending dividends for a holder before their balance changes.
///
/// On a holder's first settlement the checkpoint is initialised to the current
/// accumulator so they earn nothing retroactively. Earned and pending amounts
/// use checked arithmetic to avoid overflow.
pub(crate) fn settle_holder_dividends(
    env: &Env,
    creator: &Address,
    holder: &Address,
    current_balance: u32,
) -> Result<(), ContractError> {
    let accumulator = read_dividend_accumulator(env, creator);
    let checkpoint_key = constants::storage::holder_dividend_checkpoint(creator, holder);
    // Default to current accumulator on first settlement so no retroactive earnings.
    let checkpoint: i128 = env
        .storage()
        .persistent()
        .get(&checkpoint_key)
        .unwrap_or(accumulator);

    let pending_key = constants::storage::holder_dividend_pending(creator, holder);
    let pending: i128 = env.storage().persistent().get(&pending_key).unwrap_or(0);

    let diff = accumulator
        .checked_sub(checkpoint)
        .ok_or(ContractError::Overflow)?;
    let earned = (current_balance as i128)
        .checked_mul(diff)
        .ok_or(ContractError::Overflow)?;
    let new_pending = pending.checked_add(earned).ok_or(ContractError::Overflow)?;

    env.storage().persistent().set(&pending_key, &new_pending);
    env.storage()
        .persistent()
        .set(&checkpoint_key, &accumulator);
    // Keep dividend settlement state live for the same horizon as the
    // creator profile between trades.
    extend_key_ttl_to_full_window(env, &pending_key);
    extend_key_ttl_to_full_window(env, &checkpoint_key);
    Ok(())
}

pub fn compute_claimable_dividend(env: &Env, creator: &Address, holder: &Address) -> i128 {
    let accumulator = read_dividend_accumulator(env, creator);
    let checkpoint_key = constants::storage::holder_dividend_checkpoint(creator, holder);
    let checkpoint: i128 = env
        .storage()
        .persistent()
        .get(&checkpoint_key)
        .unwrap_or(accumulator);
    let pending_key = constants::storage::holder_dividend_pending(creator, holder);
    let pending: i128 = env.storage().persistent().get(&pending_key).unwrap_or(0);

    let balance_key = constants::storage::holder_balance_key(creator, holder);
    let balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);

    let diff = accumulator.saturating_sub(checkpoint);
    let earned = (balance as i128).saturating_mul(diff);
    pending.saturating_add(earned)
}

/// Extends the TTL of a freshly written storage entry to the full
/// [`CREATOR_TTL_LEDGERS`] window.
///
/// Uses `CREATOR_TTL_LEDGERS` as both the threshold and the extension window.
/// New entries start with the network-default TTL, which is shorter than
/// `CREATOR_TTL_LEDGERS` on fresh networks; forcing the full window at write
/// time keeps the entry's real TTL aligned with the live-until the contract
/// tracks for the TTL-extension event.
pub fn extend_key_ttl_to_full_window<K: soroban_sdk::IntoVal<Env, soroban_sdk::Val>>(
    env: &Env,
    key: &K,
) {
    env.storage()
        .persistent()
        .extend_ttl(key, CREATOR_TTL_LEDGERS, CREATOR_TTL_LEDGERS);
}

/// Migrates up to `max_entries` entries from a legacy `DataKey::HolderRegistry`
/// vector into indexed per-holder entries (`HolderRegistryEntry`,
/// `HolderRegistrySeen`, `HolderRegistryCount`) while preserving exact
/// insertion order. Removes the legacy vector and cursor once complete.
pub fn migrate_legacy_holder_registry_batch(env: &Env, key_id: &Address, max_entries: u32) -> u32 {
    let legacy_key = constants::storage::holder_registry(key_id);
    let cursor_key = constants::storage::holder_registry_migration_cursor(key_id);
    if !env.storage().persistent().has(&legacy_key) {
        if env.storage().persistent().has(&cursor_key) {
            env.storage().persistent().remove(&cursor_key);
        }
        return 0;
    }

    let legacy: Vec<Address> = env
        .storage()
        .persistent()
        .get(&legacy_key)
        .unwrap_or_else(|| Vec::new(env));
    let legacy_len = legacy.len();
    let cursor: u32 = env.storage().persistent().get(&cursor_key).unwrap_or(0);
    let count_key = constants::storage::holder_registry_count(key_id);
    let mut count: u32 = env.storage().persistent().get(&count_key).unwrap_or(0);

    let end = cursor.saturating_add(max_entries).min(legacy_len);
    let mut processed: u32 = 0;

    for i in cursor..end {
        if let Some(holder) = legacy.get(i) {
            let seen_key = constants::storage::holder_registry_seen(key_id, &holder);
            if !env.storage().persistent().has(&seen_key) {
                let entry_key = constants::storage::holder_registry_entry(key_id, count);
                env.storage().persistent().set(&entry_key, &holder);
                extend_key_ttl_to_full_window(env, &entry_key);
                env.storage().persistent().set(&seen_key, &count);
                extend_key_ttl_to_full_window(env, &seen_key);
                count = count
                    .checked_add(1)
                    .expect("holder registry count overflow");
            }
            processed = processed.saturating_add(1);
        }
    }

    if count > 0 || env.storage().persistent().has(&count_key) {
        env.storage().persistent().set(&count_key, &count);
        extend_key_ttl_to_full_window(env, &count_key);
    }

    if end >= legacy_len {
        env.storage().persistent().remove(&legacy_key);
        if env.storage().persistent().has(&cursor_key) {
            env.storage().persistent().remove(&cursor_key);
        }
    } else {
        env.storage().persistent().set(&cursor_key, &end);
        extend_key_ttl_to_full_window(env, &cursor_key);
        extend_key_ttl_to_full_window(env, &legacy_key);
    }

    processed
}

/// Ensures any pre-upgrade legacy `DataKey::HolderRegistry` vector for `key_id`
/// has been migrated into indexed entries before appending a new holder.
pub fn ensure_legacy_holder_registry_migrated(env: &Env, key_id: &Address) {
    let legacy_key = constants::storage::holder_registry(key_id);
    while env.storage().persistent().has(&legacy_key) {
        let migrated =
            migrate_legacy_holder_registry_batch(env, key_id, MAX_HOLDER_REGISTRY_BATCH_SIZE);
        if migrated == 0 && env.storage().persistent().has(&legacy_key) {
            env.storage().persistent().remove(&legacy_key);
            break;
        }
    }
}

pub(crate) fn append_holder_to_registry(env: &Env, key_id: &Address, holder: &Address) {
    let count_key = constants::storage::holder_registry_count(key_id);
    let mut count_opt = env.storage().persistent().get::<DataKey, u32>(&count_key);

    if env
        .storage()
        .persistent()
        .has(&constants::storage::holder_registry(key_id))
    {
        ensure_legacy_holder_registry_migrated(env, key_id);
        count_opt = env.storage().persistent().get::<DataKey, u32>(&count_key);
    }

    let seen_key = constants::storage::holder_registry_seen(key_id, holder);
    let count = if let Some(existing_count) = count_opt {
        let existing_index = env.storage().persistent().get::<DataKey, u32>(&seen_key);
        if let Some(existing_index) = existing_index {
            extend_key_ttl_to_full_window(env, &seen_key);
            let entry_key = constants::storage::holder_registry_entry(key_id, existing_index);
            if env.storage().persistent().has(&entry_key) {
                extend_key_ttl_to_full_window(env, &entry_key);
            }
            extend_key_ttl_to_full_window(env, &count_key);
            return;
        }
        existing_count
    } else {
        0
    };
    let entry_key = constants::storage::holder_registry_entry(key_id, count);
    let next_count = count
        .checked_add(1)
        .expect("holder registry count overflow");

    env.storage().persistent().set(&entry_key, holder);
    extend_key_ttl_to_full_window(env, &entry_key);
    env.storage().persistent().set(&seen_key, &count);
    extend_key_ttl_to_full_window(env, &seen_key);
    env.storage().persistent().set(&count_key, &next_count);
    extend_key_ttl_to_full_window(env, &count_key);
}

/// Returns the total number of holders in `key_id`'s registry, transparently
/// accounting for any unmigrated legacy `HolderRegistry` tail.
pub(crate) fn holder_registry_count_internal(env: &Env, key_id: &Address, extend_ttl: bool) -> u32 {
    let count_key = constants::storage::holder_registry_count(key_id);
    let indexed_count: u32 = match env.storage().persistent().get::<DataKey, u32>(&count_key) {
        Some(count) => {
            if extend_ttl {
                extend_key_ttl_to_full_window(env, &count_key);
            }
            count
        }
        None => 0,
    };

    let legacy_key = constants::storage::holder_registry(key_id);
    if !env.storage().persistent().has(&legacy_key) {
        return indexed_count;
    }

    let legacy: Vec<Address> = env
        .storage()
        .persistent()
        .get(&legacy_key)
        .unwrap_or_else(|| Vec::new(env));
    if extend_ttl {
        extend_key_ttl_to_full_window(env, &legacy_key);
    }
    let cursor: u32 = env
        .storage()
        .persistent()
        .get(&constants::storage::holder_registry_migration_cursor(
            key_id,
        ))
        .unwrap_or(0);
    indexed_count.saturating_add(legacy.len().saturating_sub(cursor))
}

/// Reads the single holder at 0-based insertion index `index` in O(1) for
/// indexed registries, with transparent fallback to an unmigrated legacy tail.
pub(crate) fn holder_registry_at_internal(
    env: &Env,
    key_id: &Address,
    index: u32,
    extend_ttl: bool,
) -> Option<Address> {
    let count_key = constants::storage::holder_registry_count(key_id);
    let indexed_count: u32 = match env.storage().persistent().get::<DataKey, u32>(&count_key) {
        Some(count) => {
            if extend_ttl {
                extend_key_ttl_to_full_window(env, &count_key);
            }
            count
        }
        None => 0,
    };

    if index < indexed_count {
        let entry_key = constants::storage::holder_registry_entry(key_id, index);
        let holder: Option<Address> = env.storage().persistent().get(&entry_key);
        if let (true, Some(addr)) = (extend_ttl, holder.as_ref()) {
            extend_key_ttl_to_full_window(env, &entry_key);
            let seen_key = constants::storage::holder_registry_seen(key_id, addr);
            if env.storage().persistent().has(&seen_key) {
                extend_key_ttl_to_full_window(env, &seen_key);
            }
        }
        return holder;
    }

    let legacy_key = constants::storage::holder_registry(key_id);
    if !env.storage().persistent().has(&legacy_key) {
        return None;
    }

    let legacy: Vec<Address> = env
        .storage()
        .persistent()
        .get(&legacy_key)
        .unwrap_or_else(|| Vec::new(env));
    if extend_ttl {
        extend_key_ttl_to_full_window(env, &legacy_key);
    }
    let cursor: u32 = env
        .storage()
        .persistent()
        .get(&constants::storage::holder_registry_migration_cursor(
            key_id,
        ))
        .unwrap_or(0);
    let legacy_index = cursor.checked_add(index.saturating_sub(indexed_count))?;
    legacy.get(legacy_index)
}

/// Reads up to `limit` holders starting at 0-based `start` in exact insertion
/// order from indexed storage (falling back seamlessly to any unmigrated
/// legacy tail).
pub(crate) fn read_holder_registry_batch(
    env: &Env,
    key_id: &Address,
    start: u32,
    limit: u32,
    extend_ttl: bool,
) -> Vec<Address> {
    let mut page = Vec::new(env);
    if limit == 0 {
        return page;
    }

    let count_key = constants::storage::holder_registry_count(key_id);
    let indexed_count: u32 = match env.storage().persistent().get::<DataKey, u32>(&count_key) {
        Some(count) => {
            if extend_ttl {
                extend_key_ttl_to_full_window(env, &count_key);
            }
            count
        }
        None => 0,
    };

    let requested_end = start.saturating_add(limit);
    let indexed_end = requested_end.min(indexed_count);
    for i in start..indexed_end {
        let entry_key = constants::storage::holder_registry_entry(key_id, i);
        if let Some(holder) = env
            .storage()
            .persistent()
            .get::<DataKey, Address>(&entry_key)
        {
            if extend_ttl {
                extend_key_ttl_to_full_window(env, &entry_key);
                let seen_key = constants::storage::holder_registry_seen(key_id, &holder);
                if env.storage().persistent().has(&seen_key) {
                    extend_key_ttl_to_full_window(env, &seen_key);
                }
            }
            page.push_back(holder);
        }
    }

    if requested_end > indexed_count {
        let legacy_key = constants::storage::holder_registry(key_id);
        if env.storage().persistent().has(&legacy_key) {
            let legacy: Vec<Address> = env
                .storage()
                .persistent()
                .get(&legacy_key)
                .unwrap_or_else(|| Vec::new(env));
            if extend_ttl {
                extend_key_ttl_to_full_window(env, &legacy_key);
            }
            let cursor: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::holder_registry_migration_cursor(
                    key_id,
                ))
                .unwrap_or(0);
            let tail_start = start.saturating_sub(indexed_count);
            let remaining = limit.saturating_sub(page.len());
            let legacy_start = cursor.saturating_add(tail_start);
            let legacy_end = legacy_start.saturating_add(remaining).min(legacy.len());
            for i in legacy_start..legacy_end {
                if let Some(holder) = legacy.get(i) {
                    page.push_back(holder);
                }
            }
        }
    }

    page
}

/// Extends the TTL of a persistent storage entry to at least
/// [`TTL_MIN_EXTENSION_LEDGERS`] (~30 days) from the current ledger.
///
/// Called after reads and writes on persistent entries that are not already
/// covered by the full-window extension, so actively used state never sits
/// closer to expiry than the 30-day floor. Extending an entry that does not
/// exist is a runtime no-op.
pub fn bump_persistent_ttl(env: &Env, key: &DataKey) {
    env.storage().persistent().extend_ttl(
        key,
        TTL_MIN_EXTENSION_LEDGERS,
        TTL_MIN_EXTENSION_LEDGERS,
    );
}

/// Returns the trusted-forwarder nonce for `wallet`: the value its next
/// [`CreatorKeysContract::forward_buy`] must carry.
///
/// Nonces start at `0` and are stored sparsely, so a wallet with no forwarded
/// history has no entry and reads as `0`. When the entry exists its TTL is
/// extended to the full [`CREATOR_TTL_LEDGERS`] window on every read. When it
/// does not exist there is nothing to extend, and `extend_ttl` on a missing
/// key would trap, so the bump is skipped; this keeps the read panic-free for
/// every storage state.
pub fn read_forwarder_nonce(env: &Env, wallet: &Address) -> u64 {
    let key = constants::storage::forwarder_nonce(wallet);
    match env.storage().persistent().get::<DataKey, u64>(&key) {
        Some(nonce) => {
            extend_key_ttl_to_full_window(env, &key);
            nonce
        }
        None => 0,
    }
}

/// Advances `wallet`'s trusted-forwarder nonce by one and extends the entry's
/// TTL to the full [`CREATOR_TTL_LEDGERS`] window.
///
/// Returns [`ContractError::Overflow`] instead of wrapping if the nonce is
/// already `u64::MAX`. Runs inside the `forward_buy` invocation, so a later
/// failure in that call reverts the increment together with every other write.
pub fn increment_forwarder_nonce(env: &Env, wallet: &Address) -> Result<u64, ContractError> {
    let key = constants::storage::forwarder_nonce(wallet);
    let next = read_forwarder_nonce(env, wallet)
        .checked_add(1)
        .ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&key, &next);
    extend_key_ttl_to_full_window(env, &key);
    Ok(next)
}

/// Returns the XDR encoding of the Stellar account address (`G...`) controlled
/// by the ed25519 `public_key`:
/// `ScVal::Address(ScAddress::Account(PublicKey::Ed25519(public_key)))`.
///
/// Comparing this with `buyer.to_xdr()` proves the signing key belongs to the
/// buyer without a key registry: an account address *is* its ed25519 key.
pub fn account_address_xdr(env: &Env, public_key: &BytesN<32>) -> Bytes {
    // ScValType::Address, ScAddressType::Account, PublicKeyType::Ed25519
    let mut xdr = Bytes::from_array(env, &[0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 0]);
    xdr.append(&Bytes::from(public_key.clone()));
    xdr
}

/// Builds the exact bytes a buyer signs to authorise a
/// [`CreatorKeysContract::forward_buy`]; see that function for the layout.
pub fn forward_buy_message(
    env: &Env,
    creator: &Address,
    buyer: &Address,
    quantity: u32,
    nonce: u64,
) -> Bytes {
    (
        env.current_contract_address(),
        creator.clone(),
        buyer.clone(),
        quantity,
        nonce,
    )
        .to_xdr(env)
}

/// Extends TTL for all creator-related storage keys.
///
/// This function extends the TTL of the creator's primary storage entries
/// to prevent active creator state from expiring. Called after successful
/// buy, sell, and buyback operations. Emits a [`events::TTL_EXTENDED_EVENT_NAME`]
/// event only when the creator key's remaining TTL was below
/// [`TTL_EXTENSION_THRESHOLD`] before this call â€” a healthy TTL silently
/// skips the event.
pub(crate) fn extend_creator_ttl(env: &Env, creator: &Address) {
    let current_ledger = env.ledger().sequence();
    let extend_to = current_ledger + CREATOR_TTL_LEDGERS;
    let threshold = current_ledger;

    let creator_key = constants::storage::creator(creator);
    let live_until_key = constants::storage::creator_ttl_live_until(creator);

    // The Soroban SDK does not expose TTL reads to contract code, so the
    // contract tracks the live-until ledger it last set for the creator key
    // in persistent storage ([`DataKey::CreatorTtlLiveUntil`]). The remaining
    // TTL is derived from that value and used only to decide whether to emit
    // the TTL-extension event. The tracked value is always <= the entry's
    // real live-until (the network default can exceed `CREATOR_TTL_LEDGERS`),
    // so the event may fire slightly early on such networks â€” never too late.
    // The `extend_ttl` SDK calls below still run unconditionally â€” the
    // runtime no-ops when the entry already has a healthy expiration.
    let live_until: u32 = env
        .storage()
        .persistent()
        .get(&live_until_key)
        .unwrap_or(current_ledger);
    let remaining = live_until.saturating_sub(current_ledger);
    let needs_event = ttl::should_extend(remaining, TTL_EXTENSION_THRESHOLD);

    env.storage()
        .persistent()
        .extend_ttl(&creator_key, threshold, extend_to);

    let metadata_key = (soroban_sdk::symbol_short!("md"), creator.clone());
    if env.storage().persistent().has(&metadata_key) {
        env.storage()
            .persistent()
            .extend_ttl(&metadata_key, threshold, extend_to);
    }

    let fee_balance_key = constants::storage::creator_fee_balance(creator);
    if env.storage().persistent().has(&fee_balance_key) {
        env.storage()
            .persistent()
            .extend_ttl(&fee_balance_key, threshold, extend_to);
    }

    let dividend_key = constants::storage::dividend_accumulator(creator);
    if env.storage().persistent().has(&dividend_key) {
        env.storage()
            .persistent()
            .extend_ttl(&dividend_key, threshold, extend_to);
    }

    let locked_key = constants::storage::locked_allocation(creator);
    if env.storage().persistent().has(&locked_key) {
        env.storage()
            .persistent()
            .extend_ttl(&locked_key, threshold, extend_to);
    }

    let max_supply_key = constants::storage::max_supply(creator);
    if env.storage().persistent().has(&max_supply_key) {
        env.storage()
            .persistent()
            .extend_ttl(&max_supply_key, threshold, extend_to);
    }

    let curve_preset_key = constants::storage::curve_preset(creator);
    if env.storage().persistent().has(&curve_preset_key) {
        env.storage()
            .persistent()
            .extend_ttl(&curve_preset_key, threshold, extend_to);
    }

    let co_creator_key = constants::storage::co_creator(creator);
    if env.storage().persistent().has(&co_creator_key) {
        env.storage()
            .persistent()
            .extend_ttl(&co_creator_key, threshold, extend_to);

        if let Some(config) = read_co_creator_config(env, creator) {
            let co_creator_balance_key =
                constants::storage::co_creator_fee_balance(creator, &config.address);
            if env.storage().persistent().has(&co_creator_balance_key) {
                env.storage().persistent().extend_ttl(
                    &co_creator_balance_key,
                    threshold,
                    extend_to,
                );
            }
        }
    }

    let created_at_key = constants::storage::created_at_ledger(creator);
    if env.storage().persistent().has(&created_at_key) {
        env.storage()
            .persistent()
            .extend_ttl(&created_at_key, threshold, extend_to);
    }

    let launch_penalty_key = constants::storage::launch_penalty_bps(creator);
    if env.storage().persistent().has(&launch_penalty_key) {
        env.storage()
            .persistent()
            .extend_ttl(&launch_penalty_key, threshold, extend_to);
    }

    // Record the new live-until ledger so future trades can re-evaluate
    // whether the TTL-extension event should be emitted.
    env.storage().persistent().set(&live_until_key, &extend_to);
    extend_key_ttl_to_full_window(env, &live_until_key);

    // Only emit the TTL extension event when the remaining TTL was below the
    // extension threshold before this call. A healthy TTL silently skips the event.
    if needs_event {
        env.events().publish(
            events::ttl_extended_topics(creator),
            events::TtlExtendedEvent {
                creator_id: creator.clone(),
                extended_at_ledger: current_ledger,
                new_expiry_ledger: extend_to,
            },
        );
    }
}

/// Reads the current approved-caller allowlist from persistent storage.
///
/// Returns an empty vector when no allowlist has been configured (i.e. no
/// callers approved yet).
pub fn read_approved_callers(env: &Env) -> Vec<Address> {
    env.storage()
        .persistent()
        .get::<DataKey, Vec<Address>>(&constants::storage::APPROVED_CALLERS)
        .unwrap_or_else(|| Vec::new(env))
}

/// Returns `true` when `caller` is present in the approved-caller allowlist.
pub fn is_caller_approved(env: &Env, caller: &Address) -> bool {
    read_approved_callers(env).iter().any(|c| &c == caller)
}

/// Guard used by the price oracle entrypoints: rejects callers that are not
/// present in the admin-maintained allowlist.
///
/// # Errors
///
/// - [`ContractError::CallerNotApproved`] if `caller` is not approved.
pub fn assert_caller_approved(env: &Env, caller: &Address) -> Result<(), ContractError> {
    if is_caller_approved(env, caller) {
        Ok(())
    } else {
        Err(ContractError::CallerNotApproved)
    }
}

/// Reads the recorded price observation history for a creator.
///
/// Bumps the TTL of the ring-buffer entry on every read so actively polled
/// snapshot history never expires. `extend_ttl` traps on a missing key, so the
/// bump is skipped when no history has been recorded yet; the read stays
/// panic-free for every storage state.
pub fn read_price_history(env: &Env, creator: &Address) -> Vec<PriceObservation> {
    let history_key = constants::storage::price_history(creator);
    match env
        .storage()
        .persistent()
        .get::<DataKey, Vec<PriceObservation>>(&history_key)
    {
        Some(history) => {
            bump_persistent_ttl(env, &history_key);
            history
        }
        None => Vec::new(env),
    }
}

/// Records a price observation for `creator` at the current ledger.
///
/// A repeated observation at the same ledger replaces the prior entry (the
/// price cannot change within a ledger). Appends to the tail and prunes from
/// the front once [`MAX_PRICE_OBSERVATIONS`] is exceeded so the history stays
/// bounded. These observations drive [`CreatorKeysContract::get_twap_price`].
pub fn record_price_observation(env: &Env, creator: &Address, price: i128) {
    let current_ledger = env.ledger().sequence();
    let mut history = read_price_history(env, creator);

    if let Some(last) = history.last() {
        if last.ledger == current_ledger && last.price == price {
            return;
        }
    }

    history.push_back(PriceObservation {
        ledger: current_ledger,
        price,
    });

    while history.len() > MAX_PRICE_OBSERVATIONS {
        history.remove(0);
    }

    let history_key = constants::storage::price_history(creator);
    env.storage().persistent().set(&history_key, &history);
    extend_key_ttl_to_full_window(env, &history_key);
}

/// Drops price observations older than the configured retention age.
///
/// A retention of `0` (the default) disables age-based pruning; the
/// [`MAX_PRICE_OBSERVATIONS`] bound still applies.
pub fn prune_price_history(env: &Env, creator: &Address) {
    let retention: u32 = env
        .storage()
        .persistent()
        .get(&constants::storage::PRICE_RETENTION_LEDGERS)
        .unwrap_or(0);
    if retention == 0 {
        return;
    }
    let cutoff = env.ledger().sequence().saturating_sub(retention);
    let mut history = read_price_history(env, creator);
    let before = history.len();
    while history.first().is_some_and(|o| o.ledger < cutoff) {
        history.remove(0);
    }
    if history.len() != before {
        env.storage()
            .persistent()
            .set(&constants::storage::price_history(creator), &history);
    }
}

/// Records the post-trade price as a snapshot and prunes aged snapshots.
///
/// Called from the buy and sell paths in the same invocation as the trade, so
/// the snapshot is stored atomically with it.
pub fn record_trade_price_snapshot(env: &Env, creator: &Address) {
    let base_price: Option<i128> = env
        .storage()
        .persistent()
        .get(&constants::storage::KEY_PRICE);
    if let (Some(base_price), Ok(profile)) =
        (base_price, read_registered_creator_profile(env, creator))
    {
        if let Ok(price) = compute_bonding_curve_price(env, creator, base_price, profile.supply) {
            record_price_observation(env, creator, price);
            prune_price_history(env, creator);
            // Push a timestamp-based snapshot into the TWAP ring buffer and
            // emit the PriceSnapshot event. This single call site covers every
            // buy and sell path because all of them delegate to
            // record_trade_price_snapshot after completing their trade logic.
            accumulate_twap_snapshot(env, creator, price);
        }
    }
}

/// Returns the active ring-buffer capacity for the TWAP oracle.
///
/// Falls back to [`DEFAULT_TWAP_BUFFER_SIZE`] when the admin has not set an
/// explicit value. A capacity of `0` is treated the same as the default to
/// guard against misconfiguration.
pub fn twap_buffer_capacity(env: &Env) -> u32 {
    let cap: u32 = env
        .storage()
        .persistent()
        .get(&constants::storage::TWAP_BUFFER_SIZE)
        .unwrap_or(DEFAULT_TWAP_BUFFER_SIZE);
    if cap == 0 {
        DEFAULT_TWAP_BUFFER_SIZE
    } else {
        cap
    }
}

/// Reads the TWAP snapshot ring-buffer for `creator`.
///
/// Returns an empty `Vec` when no snapshots have been stored yet.
/// Bumps the persistent TTL on every read so actively polled history never
/// expires.
pub fn read_twap_buffer(env: &Env, creator: &Address) -> Vec<TwapPriceSnapshot> {
    let key = constants::storage::twap_snapshot_buffer(creator);
    match env
        .storage()
        .persistent()
        .get::<DataKey, Vec<TwapPriceSnapshot>>(&key)
    {
        Some(buf) => {
            bump_persistent_ttl(env, &key);
            buf
        }
        None => Vec::new(env),
    }
}

/// Pushes a new [`TwapPriceSnapshot`] into `creator`'s ring buffer, evicting
/// the oldest entry when the buffer is full, and persists the result.
///
/// The ring buffer is stored as a contiguous `Vec` whose logical head is always
/// index `0`. When the buffer is at capacity the front element (the oldest
/// snapshot) is removed before the new one is appended. This keeps the `Vec`
/// length bounded at `capacity` and the entries in ascending timestamp order,
/// which is the invariant [`compute_twap_seconds`] relies on.
pub fn write_twap_buffer(env: &Env, creator: &Address, snapshot: TwapPriceSnapshot) {
    let capacity = twap_buffer_capacity(env);
    let mut buf = read_twap_buffer(env, creator);

    // Evict oldest entry when the buffer is full.
    if buf.len() >= capacity {
        buf.remove(0);
    }
    buf.push_back(snapshot);

    let key = constants::storage::twap_snapshot_buffer(creator);
    env.storage().persistent().set(&key, &buf);
    extend_key_ttl_to_full_window(env, &key);
}

/// Records a price snapshot for `creator` on every buy or sell trade.
///
/// ### Algorithm
///
/// 1. Reads the last snapshot from the ring buffer (if any) to compute the
///    time delta since the previous trade.
/// 2. Accumulates `cumulative += last_price * delta_t` so the running sum is
///    always available without a full history scan.
/// 3. Pushes the new snapshot (timestamp, price, cumulative) into the ring
///    buffer, evicting the oldest entry when the buffer is full.
/// 4. Emits a [`events::PriceSnapshotEvent`] carrying the price and the new
///    cumulative value.
///
/// ### Same-timestamp guard
///
/// When two trades land in the same ledger (same `env.ledger().timestamp()`),
/// `delta_t` is zero, so `cumulative` does not advance. The prior entry is
/// replaced in-place rather than appending a duplicate, which keeps the buffer
/// capacity correctly bounded.
pub fn accumulate_twap_snapshot(env: &Env, creator: &Address, price: i128) {
    let now = env.ledger().timestamp();
    let buf = read_twap_buffer(env, creator);

    let cumulative: i128;
    let replace_last = !buf.is_empty() && buf.last().unwrap().timestamp == now;

    if buf.is_empty() {
        // First ever snapshot: cumulative starts at zero.
        cumulative = 0;
    } else {
        let last = buf.last().unwrap();
        if last.timestamp == now {
            // Same-ledger trade: reuse the prior cumulative so time is not
            // inflated by wash trades within the same block.
            cumulative = last.cumulative;
        } else {
            let delta_t = (now.saturating_sub(last.timestamp)) as i128;
            cumulative = last
                .cumulative
                .saturating_add(last.price.saturating_mul(delta_t));
        }
    }

    let snapshot = TwapPriceSnapshot {
        timestamp: now,
        price,
        cumulative,
    };

    if replace_last {
        // Replace the tail entry rather than pushing a duplicate timestamp.
        let capacity = twap_buffer_capacity(env);
        let mut buf = read_twap_buffer(env, creator);
        let last_idx = buf.len() - 1;
        buf.set(last_idx, snapshot.clone());
        // Enforce capacity: evict oldest when full (should not happen on a
        // replace, but guard defensively).
        while buf.len() > capacity {
            buf.remove(0);
        }
        let key = constants::storage::twap_snapshot_buffer(creator);
        env.storage().persistent().set(&key, &buf);
        extend_key_ttl_to_full_window(env, &key);
    } else {
        write_twap_buffer(env, creator, snapshot.clone());
    }

    env.events().publish(
        events::price_snapshot_topics(creator),
        events::PriceSnapshotEvent {
            creator_id: creator.clone(),
            price,
            cumulative,
            timestamp: now,
            ledger: env.ledger().sequence(),
        },
    );
}

/// Computes the time-weighted average price for `creator` over the last
/// `window_seconds` seconds using the snapshot ring buffer.
///
/// ### TWAP formula
///
/// ```text
/// TWAP = sum(price_i * delta_t_i) / total_window_time
/// ```
///
/// where `delta_t_i` is the number of seconds snapshot `i` was the active
/// price before it was superseded by snapshot `i+1`, and `total_window_time`
/// is the elapsed seconds within the requested window that are covered by
/// observations.
///
/// ### Window clamping
///
/// When `window_seconds` exceeds the age of the oldest stored snapshot, the
/// TWAP is computed over the full available history. When fewer than two
/// snapshots exist, the single stored price (or `0`) is returned directly.
///
/// ### Returns
///
/// `None` when no snapshots have been stored yet.
pub fn compute_twap_seconds(env: &Env, creator: &Address, window_seconds: u64) -> Option<i128> {
    let buf = read_twap_buffer(env, creator);
    if buf.is_empty() {
        return None;
    }

    let now = env.ledger().timestamp();
    let latest = buf.last().unwrap();

    // With only one snapshot there is no time delta â€” return that price directly.
    if buf.len() == 1 {
        return Some(latest.price);
    }

    // Clamp window to the full available history when the request exceeds it.
    let oldest = buf.get(0).unwrap();
    let effective_window = if window_seconds == 0 {
        return Some(latest.price);
    } else {
        window_seconds
    };

    let window_start = now.saturating_sub(effective_window);
    // Clamp: if the window start is before the oldest snapshot we have, use
    // the oldest snapshot as the effective start.
    let effective_start = if window_start < oldest.timestamp {
        oldest.timestamp
    } else {
        window_start
    };

    // Compute the cumulative price-time at `now` by extending the last snapshot
    // forward to the current time.
    let tail_delta = (now.saturating_sub(latest.timestamp)) as i128;
    let cumulative_now = latest
        .cumulative
        .saturating_add(latest.price.saturating_mul(tail_delta));

    // Find the cumulative price-time at `effective_start` by scanning the buffer
    // for the snapshot immediately at or before that timestamp.
    let first = buf.get(0).unwrap();

    let cumulative_at_start: i128 = if effective_start <= first.timestamp {
        // The window starts at or before the very first snapshot. Back-project
        // from the first snapshot using its own price.
        let back_delta = (first.timestamp.saturating_sub(effective_start)) as i128;
        first
            .cumulative
            .saturating_sub(first.price.saturating_mul(back_delta))
    } else {
        // Walk from the end: find the last snapshot whose timestamp <= effective_start.
        let mut found_cumulative = first.cumulative;
        let mut found_timestamp = first.timestamp;
        let mut found_price = first.price;

        for i in 0..buf.len() {
            let snap = buf.get(i).unwrap();
            if snap.timestamp <= effective_start {
                found_cumulative = snap.cumulative;
                found_timestamp = snap.timestamp;
                found_price = snap.price;
            } else {
                break;
            }
        }
        let fwd_delta = (effective_start.saturating_sub(found_timestamp)) as i128;
        found_cumulative.saturating_add(found_price.saturating_mul(fwd_delta))
    };

    let total_time = (now.saturating_sub(effective_start)) as i128;
    if total_time <= 0 {
        return Some(latest.price);
    }

    let twap = cumulative_now
        .saturating_sub(cumulative_at_start)
        .checked_div(total_time)
        .unwrap_or(latest.price);

    Some(twap)
}

/// Computes the time-weighted average price for `creator` over
/// `window_ledgers` ledgers ending at the current ledger.
///
/// Each observed price is weighted by the number of ledgers it was in effect
/// within the window. When no observation is available inside the window, the
/// current price is returned unchanged (a single-observation TWAP).
pub fn compute_twap_price(
    env: &Env,
    creator: &Address,
    current_price: i128,
    window_ledgers: u32,
) -> i128 {
    if window_ledgers == 0 {
        return current_price;
    }

    let current_ledger = env.ledger().sequence();
    let history = read_price_history(env, creator);
    if history.is_empty() {
        return current_price;
    }

    let window_start = current_ledger.saturating_sub(window_ledgers);

    // Only consider observations at or after the window start. The current
    // price is treated as an observation extending to the current ledger.
    let mut total_weighted: i128 = 0;
    let mut total_ledgers: u32 = 0;

    if history.len() >= 2 {
        let mut i = 1u32;
        while i < history.len() {
            let begin = history.get(i - 1).unwrap();
            let end = history.get(i).unwrap();
            let seg_start = if begin.ledger > window_start {
                begin.ledger
            } else {
                window_start
            };
            let seg_end = end.ledger;
            if seg_end > seg_start {
                let weight = seg_end.saturating_sub(seg_start);
                total_weighted =
                    total_weighted.saturating_add(begin.price.saturating_mul(i128::from(weight)));
                total_ledgers = total_ledgers.saturating_add(weight);
            }
            i += 1;
        }
    }

    // Tail segment: from the last recorded observation (or window start) to the
    // current ledger at the current price.
    let last = history.last().unwrap();
    let tail_start = if last.ledger > window_start {
        last.ledger
    } else {
        window_start
    };
    if current_ledger > tail_start {
        let weight = current_ledger.saturating_sub(tail_start);
        total_weighted =
            total_weighted.saturating_add(current_price.saturating_mul(i128::from(weight)));
        total_ledgers = total_ledgers.saturating_add(weight);
    }

    if total_ledgers == 0 {
        return current_price;
    }
    total_weighted / i128::from(total_ledgers)
}

/// Returns the current bonding-curve spot price for `creator`.
///
/// Falls back to the base key price when the creator is not registered, the key
/// price is unset, or the curve computation fails, so callers never panic.
pub fn current_spot_price(env: &Env, creator: &Address) -> i128 {
    let base_price: i128 = env
        .storage()
        .persistent()
        .get(&constants::storage::KEY_PRICE)
        .unwrap_or(0);
    match read_registered_creator_profile(env, creator) {
        Ok(profile) => compute_bonding_curve_price(env, creator, base_price, profile.supply)
            .unwrap_or(base_price),
        Err(_) => base_price,
    }
}

/// Reads every wallet that has ever held keys for `creator` in bounded batches.
///
/// Returns an empty vector when no registry entries exist, mirroring
/// [`CreatorKeysContract::get_holder_registry`] without bumping TTLs on the
/// internal unwind path. Returns [`ContractError::TooManyItems`] when the
/// registry has more than `max` entries, so callers never loop over an
/// unbounded collection. See `docs/loops.md`.
pub fn read_holder_registry_bounded(
    env: &Env,
    creator: &Address,
    max: u32,
) -> Result<Vec<Address>, ContractError> {
    let total = holder_registry_count_internal(env, creator, false);
    if total > max {
        return Err(ContractError::TooManyItems);
    }
    let mut out = Vec::new(env);
    let mut offset: u32 = 0;
    while offset < total {
        let batch =
            read_holder_registry_batch(env, creator, offset, HOLDER_REGISTRY_BATCH_SIZE, false);
        if batch.is_empty() {
            break;
        }
        // loop-bound: HOLDER_REGISTRY_BATCH_SIZE (and the `max` check above)
        for holder in batch.iter() {
            if out.len() >= max {
                return Err(ContractError::TooManyItems);
            }
            out.push_back(holder);
        }
        offset = offset.saturating_add(HOLDER_REGISTRY_BATCH_SIZE);
    }
    Ok(out)
}

/// Credits `amount` to a holder's internal payable (pending dividend) balance.
///
/// This contract has no SEP-41 transfer, so a payout is represented by adding
/// to the holder's `HolderDividendPending` ledger, the established payout sink
/// used by `claim_dividend_claimable`.
pub fn credit_holder_pending_dividend(
    env: &Env,
    creator: &Address,
    holder: &Address,
    amount: i128,
) -> Result<(), ContractError> {
    if amount <= 0 {
        return Ok(());
    }
    let pending_key = constants::storage::holder_dividend_pending(creator, holder);
    let prior: i128 = env.storage().persistent().get(&pending_key).unwrap_or(0);
    let updated = prior.checked_add(amount).ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&pending_key, &updated);
    extend_key_ttl_to_full_window(env, &pending_key);
    Ok(())
}

/// Returns the last traded price for `creator`, used to unwind positions during
/// a notice-period deprecation.
///
/// Prefers the most recent recorded price observation (the last price at which
/// the key actually traded). Falls back to the current bonding-curve spot price
/// when no trade has ever been recorded.
pub fn last_traded_price(env: &Env, creator: &Address) -> i128 {
    let history = read_price_history(env, creator);
    match history.last() {
        Some(observation) => observation.price,
        None => current_spot_price(env, creator),
    }
}

/// Computes the simple average of every price snapshot within the last
/// `window_ledgers` ledgers, or `None` when fewer than two snapshots fall inside
/// the window.
///
/// The ring buffer is read through [`read_price_history`], which bumps the
/// entry's TTL. Arithmetic is saturating so the function never panics,
/// regardless of snapshot count or price magnitude.
pub fn compute_simple_twap(env: &Env, creator: &Address, window_ledgers: u32) -> Option<i128> {
    let window_start = env.ledger().sequence().saturating_sub(window_ledgers);
    let history = read_price_history(env, creator);

    let mut sum: i128 = 0;
    let mut count: u32 = 0;
    for observation in history.iter() {
        if observation.ledger >= window_start {
            sum = sum.saturating_add(observation.price);
            count = count.saturating_add(1);
        }
    }

    if count < 2 {
        None
    } else {
        Some(sum / i128::from(count))
    }
}

/// Publishes the [`events::PRICE_QUERIED_EVENT_NAME`] event for an oracle read.
///
/// `caller` is the contract that invoked the oracle entrypoint, `creator` is
/// the key whose price was read, and `price` is the value returned to the
/// caller.
pub fn emit_price_queried(env: &Env, caller: &Address, creator: &Address, price: i128) {
    env.events().publish(
        events::price_queried_topics(caller),
        events::PriceQueriedEvent {
            caller: caller.clone(),
            creator: creator.clone(),
            price,
        },
    );
}

pub fn read_vault_shares(env: &Env, creator: &Address, holder: &Address) -> u32 {
    env.storage()
        .persistent()
        .get(&constants::storage::vault_shares(creator, holder))
        .unwrap_or(0)
}

pub fn read_vault_total_shares(env: &Env, creator: &Address) -> u32 {
    env.storage()
        .persistent()
        .get(&constants::storage::vault_total_shares(creator))
        .unwrap_or(0)
}

/// Moves the rewards a holder earned since their last checkpoint into the
/// pending balance. Must run before a holder's vault shares change.
pub fn settle_vault_rewards(
    env: &Env,
    creator: &Address,
    holder: &Address,
    shares: u32,
) -> Result<(), ContractError> {
    let acc: i128 = env
        .storage()
        .persistent()
        .get(&constants::storage::vault_reward_acc(creator))
        .unwrap_or(0);
    let checkpoint_key = constants::storage::vault_reward_checkpoint(creator, holder);
    let checkpoint: i128 = env.storage().persistent().get(&checkpoint_key).unwrap_or(0);
    let earned = i128::from(shares)
        .checked_mul(acc.checked_sub(checkpoint).ok_or(ContractError::Overflow)?)
        .ok_or(ContractError::Overflow)?
        / VAULT_REWARD_PRECISION;

    let pending_key = constants::storage::vault_reward_pending(creator, holder);
    let pending: i128 = env.storage().persistent().get(&pending_key).unwrap_or(0);
    let new_pending = pending.checked_add(earned).ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&pending_key, &new_pending);
    env.storage().persistent().set(&checkpoint_key, &acc);
    extend_key_ttl_to_full_window(env, &pending_key);
    extend_key_ttl_to_full_window(env, &checkpoint_key);
    Ok(())
}

/// Writes a holder's vault shares, the creator's total vault shares and the
/// holder's staked balance after a deposit or withdrawal.
pub fn write_vault_position(
    env: &Env,
    creator: &Address,
    holder: &Address,
    holder_shares: u32,
    total_shares: u32,
    staked_balance: u32,
) {
    let shares_key = constants::storage::vault_shares(creator, holder);
    let total_key = constants::storage::vault_total_shares(creator);
    let staked_key = constants::storage::staked_balance(creator, holder);
    env.storage().persistent().set(&shares_key, &holder_shares);
    env.storage().persistent().set(&total_key, &total_shares);
    env.storage().persistent().set(&staked_key, &staked_balance);
    extend_key_ttl_to_full_window(env, &shares_key);
    extend_key_ttl_to_full_window(env, &total_key);
    extend_key_ttl_to_full_window(env, &staked_key);
}

/// Reads the configured governance contract address, returning `None` when unset.
pub fn read_governance_address(env: &Env) -> Option<Address> {
    env.storage()
        .persistent()
        .get(&constants::storage::GOVERNANCE_ADDRESS)
}

/// Asserts that `caller` is the registered governance contract address.
pub fn assert_is_governance(env: &Env, caller: &Address) -> Result<(), ContractError> {
    let governance = read_governance_address(env).ok_or(ContractError::Unauthorized)?;
    if *caller != governance {
        return Err(ContractError::Unauthorized);
    }
    Ok(())
}

/// Emits a [`events::HolderCountChangedEvent`] whenever the holder count
/// crosses the zero boundary.
///
/// `old_count` and `new_count` must already reflect the change; this helper
/// is purely the emit call so the pattern is not duplicated across buy, sell,
/// buyback, burn, transfer, and vesting paths.
pub fn emit_holder_count_changed(env: &Env, creator: &Address, old_count: u32, new_count: u32) {
    if old_count == new_count {
        return;
    }
    env.events().publish(
        events::holder_count_changed_topics(creator),
        events::HolderCountChangedEvent {
            creator_id: creator.clone(),
            old_count,
            new_count,
            ledger: env.ledger().sequence(),
        },
    );
}

/// Reads the snapshot retention window in ledgers (`0` = no age-based pruning).
pub fn read_snapshot_retention_ledgers(env: &Env) -> u32 {
    env.storage()
        .persistent()
        .get(&constants::storage::SNAPSHOT_RETENTION_LEDGERS)
        .unwrap_or(0)
}

/// Prunes snapshots for `creator` that are older than the configured retention
/// window (based on `snapshot_ledger`). Works by walking forward from the
/// `OldestSnapshotId` until it finds a snapshot that is still within the
/// retention window (or exhausts known ids up to `current_snapshot_id`).
///
/// This is a best-effort prune: it stops on the first snapshot it cannot find
/// (already pruned or never stored) to avoid runaway loops.
pub fn prune_old_snapshots(env: &Env, creator: &Address, current_snapshot_id: u32) {
    let retention = read_snapshot_retention_ledgers(env);
    if retention == 0 {
        return;
    }
    let current_ledger = env.ledger().sequence();
    let cutoff = current_ledger.saturating_sub(retention);

    let oldest_key = constants::storage::oldest_snapshot_id(creator);
    let oldest_id: u32 = env.storage().persistent().get(&oldest_key).unwrap_or(0);

    let mut cursor = oldest_id;
    let mut processed = 0u32;
    // loop-bound: MAX_SNAPSHOT_PRUNE_BATCH
    while cursor < current_snapshot_id && processed < MAX_SNAPSHOT_PRUNE_BATCH {
        let meta_key = constants::storage::snapshot_meta(creator, cursor);
        let meta: Option<HolderSnapshotMeta> = env.storage().persistent().get(&meta_key);
        let Some(meta) = meta else {
            // Already pruned or never stored â€” advance.
            cursor += 1;
            processed = processed.saturating_add(1);
            continue;
        };
        if meta.snapshot_ledger >= cutoff {
            // Still within retention window â€” stop pruning.
            break;
        }

        // Prune: remove per-holder balance and staked-balance entries, then
        // remove the holders list and meta key.
        let holders_key = constants::storage::snapshot_holders(creator, cursor);
        let holders: Option<soroban_sdk::Vec<Address>> =
            env.storage().persistent().get(&holders_key);
        if let Some(holders) = holders {
            // loop-bound: MAX_SNAPSHOT_HOLDERS
            for holder in holders.iter() {
                env.storage()
                    .persistent()
                    .remove(&constants::storage::snapshot_balance(
                        creator, cursor, &holder,
                    ));
                env.storage()
                    .persistent()
                    .remove(&constants::storage::snapshot_staked_balance(
                        creator, cursor, &holder,
                    ));
            }
        }
        env.storage().persistent().remove(&holders_key);
        env.storage().persistent().remove(&meta_key);

        env.events().publish(
            events::snapshot_pruned_topics(creator),
            events::SnapshotPrunedEvent {
                creator_id: creator.clone(),
                snapshot_id: cursor,
                ledger: current_ledger,
            },
        );

        cursor += 1;
        processed = processed.saturating_add(1);
    }

    // Advance the oldest pointer to avoid re-scanning pruned ids.
    if cursor != oldest_id {
        env.storage().persistent().set(&oldest_key, &cursor);
        extend_key_ttl_to_full_window(env, &oldest_key);
    }
}

/// Reads the ascending list of recorded leaderboard snapshot ledgers for a
/// creator (issue #924).
pub fn read_leaderboard_snapshot_index(env: &Env, creator: &Address) -> Vec<u32> {
    env.storage()
        .persistent()
        .get(&LeaderboardKey::SnapshotIndex(creator.clone()))
        .unwrap_or_else(|| Vec::new(env))
}

/// Drops leaderboard snapshots that have aged out (issue #924).
///
/// Mirrors [`prune_old_snapshots`], but leaderboard snapshots are keyed by
/// ledger sequence rather than by an ordinal id, so the walk starts from
/// [`LeaderboardKey::SnapshotIndex`] instead of an `oldest_snapshot_id` counter.
/// A `retention_ledgers` of `0` disables age-based pruning; the
/// [`leaderboard::MAX_RETAINED_SNAPSHOTS`] bound still applies so persistent
/// storage cannot grow without limit.
pub fn prune_old_leaderboards(env: &Env, creator: &Address) {
    let mut index = read_leaderboard_snapshot_index(env, creator);
    if index.is_empty() {
        return;
    }

    let current_ledger = env.ledger().sequence();
    let retention = read_leaderboard_config(env).retention_ledgers;
    let cutoff = current_ledger.saturating_sub(retention);
    let total = index.len();

    // Decide how many leading entries to drop before mutating the index, so a
    // partially eligible front never causes a partial prune.
    let mut prune_count: u32 = 0;
    for position in 0..total {
        let Some(snapshot_ledger) = index.get(position) else {
            break;
        };
        let aged_out = retention != 0 && snapshot_ledger < cutoff;
        let beyond_cap = total - position > leaderboard::MAX_RETAINED_SNAPSHOTS;
        if !aged_out && !beyond_cap {
            break;
        }
        prune_count = position + 1;
    }
    if prune_count == 0 {
        return;
    }

    for _ in 0..prune_count {
        let Some(snapshot_ledger) = index.first() else {
            break;
        };
        env.storage()
            .persistent()
            .remove(&LeaderboardKey::Snapshot(creator.clone(), snapshot_ledger));

        env.events().publish(
            events::leaderboard_snapshot_pruned_topics(creator, snapshot_ledger),
            events::LeaderboardSnapshotPrunedEvent {
                creator_id: creator.clone(),
                snapshot_ledger,
                current_ledger,
            },
        );
        index.pop_front();
    }

    let index_key = LeaderboardKey::SnapshotIndex(creator.clone());
    env.storage().persistent().set(&index_key, &index);
    extend_key_ttl_to_full_window(env, &index_key);
}

/// Returns `true` when `candidate` sorts ahead of `current` on the leaderboard.
pub fn ranks_before(candidate: &LeaderboardEntry, current: &LeaderboardEntry) -> bool {
    if candidate.balance != current.balance {
        return candidate.balance > current.balance;
    }
    candidate.holder < current.holder
}

/// Inserts `entry` into `ranked` keeping it ordered by descending balance and,
/// for equal balances, ascending holder address.
///
/// `soroban_sdk::Vec` has no sort primitive, so ranking is an insertion sort.
/// With at most [`leaderboard::MAX_CANDIDATES`] entries this is at most a few
/// thousand comparisons, which stays well inside the instruction budget.
pub fn insert_ranked_entry(ranked: &mut Vec<LeaderboardEntry>, entry: LeaderboardEntry) {
    let mut position = ranked.len();
    let mut i = 0u32;
    while i < ranked.len() {
        let Some(current) = ranked.get(i) else {
            break;
        };
        if ranks_before(&entry, &current) {
            position = i;
            break;
        }
        i += 1;
    }
    ranked.insert(position, entry);
}

/// Applies the configured bid-ask spread to a buy price to produce the sell price.
///
/// `sell_price = buy_price - floor(buy_price * spread_bps / 10_000)`
/// When spread is zero the sell price equals the buy price.
/// Returns `None` on overflow (should never happen with sensible inputs).
pub fn apply_spread(env: &Env, creator: &Address, buy_price: i128) -> Result<i128, ContractError> {
    let spread_bps: u32 = env
        .storage()
        .persistent()
        .get(&constants::storage::spread_bps(creator))
        .unwrap_or(0);

    if spread_bps == 0 {
        return Ok(buy_price);
    }

    let spread_amount =
        fee::apply_percentage_fee(buy_price, spread_bps).ok_or(ContractError::Overflow)?;
    buy_price
        .checked_sub(spread_amount)
        .ok_or(ContractError::Overflow)
}

/// Increments the per-creator trade count and, on first trade from a wallet,
/// increments the unique trader count. Also accumulates volume.
pub fn accrue_trade_analytics(
    env: &Env,
    creator: &Address,
    trader: &Address,
    price: i128,
) -> Result<(), ContractError> {
    // Increment trade count
    let trade_key = constants::storage::trade_count(creator);
    let current_trades: u64 = env.storage().persistent().get(&trade_key).unwrap_or(0);
    let new_trades = current_trades
        .checked_add(1)
        .ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&trade_key, &new_trades);

    // Increment unique trader count on first trade from this wallet
    let has_traded_key = constants::storage::has_traded(creator, trader);
    let already_traded: bool = env
        .storage()
        .persistent()
        .get(&has_traded_key)
        .unwrap_or(false);
    if !already_traded {
        env.storage().persistent().set(&has_traded_key, &true);
        let ut_key = constants::storage::unique_trader_count(creator);
        let current_ut: u64 = env.storage().persistent().get(&ut_key).unwrap_or(0);
        let new_ut = current_ut.checked_add(1).ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&ut_key, &new_ut);

        // Emitted only inside this branch, so an indexer gets exactly one
        // event per wallet per creator rather than one per trade.
        env.events().publish(
            events::unique_trader_added_topics(creator, trader),
            events::UniqueTraderAddedEvent {
                key_id: creator.clone(),
                trader: trader.clone(),
                unique_trader_count: new_ut,
                ledger: env.ledger().sequence(),
            },
        );
    }

    // Accumulate volume
    if price > 0 {
        let vol_key = constants::storage::creator_volume(creator);
        let current_vol: i128 = env.storage().persistent().get(&vol_key).unwrap_or(0);
        let new_vol = current_vol
            .checked_add(price)
            .ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&vol_key, &new_vol);
    }

    // Trading activity is a positive reputation signal, awarded on the same
    // path for buys and sells so both flows feed the score identically.
    accrue_reputation_on_trade(env, creator)?;

    Ok(())
}

/// Applies a signed reputation delta to a creator's score and breakdown, then
/// emits [`events::ReputationUpdatedEvent`].
///
/// The score is floored at [`REPUTATION_MIN_SCORE`]: a decrement that would take
/// it below zero saturates at zero rather than wrapping into a negative or
/// panicking. `delta` is recorded verbatim in the event so consumers can see
/// the applied change, while `new_score` reflects the clamped result.
///
/// A `delta` of `0` is a no-op and emits nothing, which keeps callers free to
/// compute a conditional contribution without a separate guard.
pub fn apply_reputation_delta(
    env: &Env,
    creator: &Address,
    delta: i128,
    reason: ReputationReason,
) -> Result<(), ReputationError> {
    if delta == 0 {
        return Ok(());
    }

    let score_key = constants::storage::reputation_score(creator);
    let old_score: i128 = env.storage().persistent().get(&score_key).unwrap_or(0);

    // Floor the score at zero instead of letting decrements go negative.
    let new_score = if delta < 0 && old_score + delta < REPUTATION_MIN_SCORE {
        REPUTATION_MIN_SCORE
    } else {
        old_score
            .checked_add(delta)
            .ok_or(ReputationError::Overflow)?
    };

    let breakdown_key = constants::storage::reputation_breakdown(creator);
    let mut breakdown: ReputationBreakdown = env
        .storage()
        .persistent()
        .get(&breakdown_key)
        .unwrap_or_default();

    match reason {
        ReputationReason::KeyLaunch => {
            breakdown.key_launch_points = breakdown
                .key_launch_points
                .checked_add(delta)
                .ok_or(ReputationError::Overflow)?;
            breakdown.key_launches = breakdown
                .key_launches
                .checked_add(1)
                .ok_or(ReputationError::Overflow)?;
        }
        ReputationReason::Milestone => {
            breakdown.milestone_points = breakdown
                .milestone_points
                .checked_add(delta)
                .ok_or(ReputationError::Overflow)?;
            breakdown.milestones_reached = breakdown
                .milestones_reached
                .checked_add(1)
                .ok_or(ReputationError::Overflow)?;
        }
        ReputationReason::GovernanceParticipation => {
            breakdown.governance_points = breakdown
                .governance_points
                .checked_add(delta)
                .ok_or(ReputationError::Overflow)?;
            breakdown.governance_participations = breakdown
                .governance_participations
                .checked_add(1)
                .ok_or(ReputationError::Overflow)?;
        }
        ReputationReason::Trade => {
            breakdown.trade_points = breakdown
                .trade_points
                .checked_add(delta)
                .ok_or(ReputationError::Overflow)?;
            breakdown.trades = breakdown
                .trades
                .checked_add(1)
                .ok_or(ReputationError::Overflow)?;
        }
        ReputationReason::KeyDeprecation => {
            breakdown.deprecation_penalty = breakdown
                .deprecation_penalty
                .checked_add(delta)
                .ok_or(ReputationError::Overflow)?;
        }
        ReputationReason::GovernanceViolation => {
            breakdown.violation_penalty = breakdown
                .violation_penalty
                .checked_add(delta)
                .ok_or(ReputationError::Overflow)?;
            breakdown.governance_violations = breakdown
                .governance_violations
                .checked_add(1)
                .ok_or(ReputationError::Overflow)?;
        }
    }

    breakdown.update_count = breakdown
        .update_count
        .checked_add(1)
        .ok_or(ReputationError::Overflow)?;
    breakdown.last_updated_ledger = env.ledger().sequence();

    env.storage().persistent().set(&score_key, &new_score);
    extend_key_ttl_to_full_window(env, &score_key);
    env.storage().persistent().set(&breakdown_key, &breakdown);
    extend_key_ttl_to_full_window(env, &breakdown_key);

    env.events().publish(
        events::reputation_updated_topics(creator),
        events::ReputationUpdatedEvent {
            creator: creator.clone(),
            old_score,
            new_score,
            delta,
            reason,
            ledger: breakdown.last_updated_ledger,
        },
    );

    Ok(())
}

/// Reads a creator's stored reputation score, defaulting to zero.
pub fn read_reputation_score(env: &Env, creator: &Address) -> i128 {
    let key = constants::storage::reputation_score(creator);
    env.storage().persistent().get(&key).unwrap_or(0)
}

/// Reads a creator's stored reputation breakdown, defaulting to all zeros.
pub fn read_reputation_breakdown(env: &Env, creator: &Address) -> ReputationBreakdown {
    let key = constants::storage::reputation_breakdown(creator);
    env.storage().persistent().get(&key).unwrap_or_default()
}

/// Awards the positive reputation for a milestone crossed upward.
///
/// Called from the milestone emitter so a configured supply milestone feeds the
/// creator's standing exactly once per crossing.
pub fn accrue_reputation_on_milestone(env: &Env, creator: &Address) -> Result<(), ContractError> {
    apply_reputation_delta(
        env,
        creator,
        REPUTATION_MILESTONE_POINTS,
        ReputationReason::Milestone,
    )
    .map_err(|_| ContractError::Overflow)
}

/// Awards the positive reputation for a completed trade.
///
/// Called from the trade-analytics accumulator so buy and sell share one path.
pub fn accrue_reputation_on_trade(env: &Env, creator: &Address) -> Result<(), ContractError> {
    apply_reputation_delta(
        env,
        creator,
        REPUTATION_TRADE_POINTS,
        ReputationReason::Trade,
    )
    .map_err(|_| ContractError::Overflow)
}

/// Awards the positive reputation for a governance vote cast on a creator's key.
///
/// Called from `cast_vote` so only votes that actually settle are credited;
/// re-voting before expiry still counts as a fresh participation.
pub(crate) fn accrue_reputation_on_governance_participation(
    env: &Env,
    creator: &Address,
) -> Result<(), ContractError> {
    apply_reputation_delta(
        env,
        creator,
        REPUTATION_GOVERNANCE_PARTICIPATION_POINTS,
        ReputationReason::GovernanceParticipation,
    )
    .map_err(|_| ContractError::Overflow)
}

/// Converts a poll's total vote weight into basis points of circulating supply.
///
/// Returns `0` when the creator has no circulating supply, which keeps a
/// zero-supply poll from reporting full participation.
pub fn escalation_participation_bps(
    total_weight: u32,
    circulating_supply: u32,
) -> Result<u32, EscalationError> {
    if circulating_supply == 0 {
        return Ok(0);
    }
    let bps = (total_weight as u128)
        .checked_mul(10_000)
        .ok_or(EscalationError::Overflow)?
        / circulating_supply as u128;
    // Participation is clamped to 100% so a poll whose voters collectively hold
    // more than the tracked supply cannot outrank a full-quorum threshold.
    Ok(bps.min(10_000) as u32)
}

/// Decides whether a proposal qualifies for a quorum-escalation extension.
///
/// The proposal must have consumed fewer than `max_extensions` extensions, must
/// carry a non-zero quorum requirement, must not have reached that requirement
/// yet, and its participation must already have reached `threshold_bps` of it.
///
/// The two disqualifying quorum cases are deliberate:
///
/// - `quorum_bps == 0` means [`events::close_poll`] imposes no quorum check at
///   all, so there is no participation shortfall for escalation to rescue.
/// - `participation_bps >= quorum_bps` means the proposal can already close; an
///   extension would only consume one of the creator's budgeted extensions.
pub fn is_escalation_eligible(
    participation_bps: u32,
    quorum_bps: u32,
    threshold_bps: u32,
    max_extensions: u32,
    extensions_used: u32,
) -> bool {
    if max_extensions == 0 || extensions_used >= max_extensions {
        return false;
    }
    if quorum_bps == 0 {
        return false;
    }
    if participation_bps >= quorum_bps {
        return false;
    }
    // "Close to quorum": participation has reached `threshold_bps` of the
    // proposal's own requirement. `threshold_bps` is validated to be non-zero by
    // `set_escalation_config`, so a zero-participation poll never qualifies.
    let required_bps = (quorum_bps as u128).saturating_mul(threshold_bps as u128) / 10_000;
    (participation_bps as u128) >= required_bps
}

pub fn stake_key(
    env: Env,
    creator: Address,
    staker: Address,
    amount: u32,
    lock_ledgers: u32,
) -> Result<u32, ContractError> {
    staker.require_auth();
    assert_not_paused(&env)?;
    read_registered_creator_profile(&env, &creator)?;
    if amount == 0 {
        return Err(ContractError::NotPositiveAmount);
    }
    if lock_ledgers == 0 {
        return Err(ContractError::InvalidLockPeriod);
    }
    let bal_key = constants::storage::holder_balance_key(&creator, &staker);
    let liquid: u32 = env.storage().persistent().get(&bal_key).unwrap_or(0);
    if liquid < amount {
        return Err(ContractError::InsufficientBalance);
    }
    settle_holder_dividends(&env, &creator, &staker, liquid)?;
    let mut profile = read_registered_creator_profile(&env, &creator)?;
    let new_l = liquid
        .checked_sub(amount)
        .ok_or(ContractError::InsufficientBalance)?;
    if new_l == 0 {
        profile.holder_count = profile
            .holder_count
            .checked_sub(1)
            .ok_or(ContractError::SellUnderflow)?;
    }
    env.storage().persistent().set(&bal_key, &new_l);
    env.storage()
        .persistent()
        .set(&constants::storage::creator(&creator), &profile);
    let staked = read_staked_keys(&env, &creator, &staker);
    write_staked_keys(
        &env,
        &creator,
        &staker,
        staked.checked_add(amount).ok_or(ContractError::Overflow)?,
    );
    let cur = env.ledger().sequence();
    let unlock = cur
        .checked_add(lock_ledgers)
        .ok_or(ContractError::Overflow)?;
    let sid = assign_stake_id(&env, &creator, &staker)?;
    let pos = StakePosition {
        stake_id: sid,
        amount,
        unlock_ledger: unlock,
        lock_ledgers,
        multiplier_bps: staking::MULTIPLIER_BASE_BPS,
    };
    write_position(&env, &creator, &staker, &pos);
    let tid = assign_token_id(&env)?;
    let rec = StakeNftRecord {
        token_id: tid,
        creator: creator.clone(),
        stake_id: sid,
        owner: staker.clone(),
        amount,
        unlock_ledger: unlock,
    };
    env.storage()
        .persistent()
        .set(&constants::storage::stake_nft(tid), &rec);
    env.storage().persistent().set(
        &constants::storage::stake_nft_id(&creator, sid, &staker),
        &tid,
    );
    change_nft_holder_count(&env, &staker, 1)?;
    change_nft_total_supply(&env, 1)?;
    write_creator_supply(&env, &creator, profile.supply);
    extend_stake_ttl(&env, &creator, &staker, sid, tid);
    extend_creator_ttl(&env, &creator);
    env.events().publish(
        events::stake_nft_minted_topics(&creator, &staker),
        events::StakeNftMintedEvent {
            token_id: tid,
            creator,
            stake_id: sid,
            owner: staker,
            amount,
            unlock_ledger: unlock,
            ledger: cur,
        },
    );
    Ok(sid)
}

pub fn unstake_key(
    env: Env,
    creator: Address,
    holder: Address,
    stake_id: u32,
) -> Result<u32, ContractError> {
    holder.require_auth();
    assert_not_paused(&env)?;
    let pos = read_position(&env, &creator, &holder, stake_id)
        .ok_or(ContractError::StakePositionNotFound)?;
    if env.ledger().sequence() < pos.unlock_ledger {
        return Err(ContractError::StakeStillLocked);
    }
    let balance_key = constants::storage::holder_balance_key(&creator, &holder);
    let liquid: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
    settle_holder_dividends(&env, &creator, &holder, liquid)?;
    let sup = read_registered_creator_profile(&env, &creator)?.supply;
    burn_receipt(&env, &creator, &holder, &pos);
    Ok(sup)
}

pub fn name(_env: Env) -> String {
    String::from_str(&_env, STAKE_NFT_NAME)
}

pub fn symbol(_env: Env) -> String {
    String::from_str(&_env, STAKE_NFT_SYMBOL)
}

pub fn decimals(_env: Env) -> u32 {
    STAKE_NFT_DECIMALS
}

pub fn total_supply(env: Env) -> i128 {
    read_nft_total_supply(&env)
}

pub fn balance(env: Env, owner: Address) -> i128 {
    read_nft_balance(&env, &owner)
}

pub fn allowance(env: Env, owner: Address, spender: Address) -> i128 {
    read_allowance(&env, &owner, &spender)
}

pub fn approve(
    env: Env,
    owner: Address,
    spender: Address,
    amount: i128,
    exp: u32,
) -> Result<i128, ContractError> {
    owner.require_auth();
    if amount < 0 {
        return Err(ContractError::InvalidTokenAmount);
    }
    let eff = if exp <= env.ledger().sequence() {
        0
    } else {
        amount
    };
    write_allowance(
        &env,
        &owner,
        &spender,
        &TokenAllowance {
            amount: eff,
            expiration_ledger: exp,
        },
    );
    Ok(eff)
}

pub fn transfer(
    env: Env,
    from: Address,
    to: Address,
    token_id: u64,
    amount: i128,
    spender: Address,
) -> Result<Vec<Address>, ContractError> {
    assert_not_paused(&env)?;
    if amount != 1 {
        return Err(ContractError::InvalidTokenAmount);
    }
    let rec = read_nft(&env, token_id).ok_or(ContractError::StakeNftNotFound)?;
    if rec.owner != from {
        return Err(ContractError::StakeNftNotOwned);
    }
    if from == to {
        return Err(ContractError::SelfStakeNftTransfer);
    }
    let used = consume_allowance(&env, &from, &spender, amount)?;
    if !used && spender != from {
        return Err(ContractError::SpenderNotAuthorized);
    }
    if used {
        spender.require_auth();
    }
    let pos = read_position(&env, &rec.creator, &from, rec.stake_id)
        .ok_or(ContractError::StakePositionNotFound)?;
    let from_balance_key = constants::storage::holder_balance_key(&rec.creator, &from);
    let from_balance: u32 = env
        .storage()
        .persistent()
        .get(&from_balance_key)
        .unwrap_or(0);
    let to_balance_key = constants::storage::holder_balance_key(&rec.creator, &to);
    let to_balance: u32 = env.storage().persistent().get(&to_balance_key).unwrap_or(0);
    settle_holder_dividends(&env, &rec.creator, &from, from_balance)?;
    settle_holder_dividends(&env, &rec.creator, &to, to_balance)?;
    let fs = read_staked_keys(&env, &rec.creator, &from);
    write_staked_keys(
        &env,
        &rec.creator,
        &from,
        fs.checked_sub(pos.amount)
            .ok_or(ContractError::InsufficientBalance)?,
    );
    let ts = read_staked_keys(&env, &rec.creator, &to);
    write_staked_keys(
        &env,
        &rec.creator,
        &to,
        ts.checked_add(pos.amount).ok_or(ContractError::Overflow)?,
    );
    env.storage()
        .persistent()
        .remove(&constants::storage::stake_position(
            &rec.creator,
            &from,
            pos.stake_id,
        ));
    write_position(&env, &rec.creator, &to, &pos);
    env.storage()
        .persistent()
        .remove(&constants::storage::stake_nft_id(
            &rec.creator,
            pos.stake_id,
            &from,
        ));
    env.storage().persistent().set(
        &constants::storage::stake_nft_id(&rec.creator, pos.stake_id, &to),
        &token_id,
    );
    let creator_clone = rec.creator.clone();
    let upd = StakeNftRecord {
        token_id,
        creator: creator_clone.clone(),
        stake_id: rec.stake_id,
        owner: to.clone(),
        amount: rec.amount,
        unlock_ledger: rec.unlock_ledger,
    };
    env.storage()
        .persistent()
        .set(&constants::storage::stake_nft(token_id), &upd);
    change_nft_holder_count(&env, &from, -1)?;
    change_nft_holder_count(&env, &to, 1)?;
    extend_stake_ttl(&env, &creator_clone, &from, rec.stake_id, token_id);
    extend_stake_ttl(&env, &creator_clone, &to, rec.stake_id, token_id);
    extend_creator_ttl(&env, &rec.creator);
    env.events().publish(
        events::stake_nft_transferred_topics(&from, &to),
        events::StakeNftTransferredEvent {
            token_id,
            creator: rec.creator,
            stake_id: rec.stake_id,
            from,
            to,
            amount,
            ledger: env.ledger().sequence(),
        },
    );
    Ok(Vec::new(&env))
}

pub fn burn(
    env: Env,
    from: Address,
    token_id: u64,
    amount: i128,
    auth: Address,
) -> Result<i128, ContractError> {
    assert_not_paused(&env)?;
    if amount != 1 {
        return Err(ContractError::InvalidTokenAmount);
    }
    let rec = read_nft(&env, token_id).ok_or(ContractError::StakeNftNotFound)?;
    if rec.owner != from {
        return Err(ContractError::StakeNftNotOwned);
    }
    let used = consume_allowance(&env, &from, &auth, amount)?;
    if !used && auth != from {
        return Err(ContractError::SpenderNotAuthorized);
    }
    if used {
        auth.require_auth();
    }
    if env.ledger().sequence() < rec.unlock_ledger {
        return Err(ContractError::StakeStillLocked);
    }
    let from_balance_key = constants::storage::holder_balance_key(&rec.creator, &from);
    let from_balance: u32 = env
        .storage()
        .persistent()
        .get(&from_balance_key)
        .unwrap_or(0);
    settle_holder_dividends(&env, &rec.creator, &from, from_balance)?;
    burn_receipt(
        &env,
        &rec.creator,
        &from,
        &StakePosition {
            stake_id: rec.stake_id,
            amount: rec.amount,
            unlock_ledger: rec.unlock_ledger,
            lock_ledgers: 0,
            multiplier_bps: staking::MULTIPLIER_BASE_BPS,
        },
    );
    extend_creator_ttl(&env, &rec.creator);
    Ok(read_nft_total_supply(&env))
}

pub fn burn_from(
    env: Env,
    from: Address,
    token_id: u64,
    amount: i128,
    spender: Address,
) -> Result<i128, ContractError> {
    assert_not_paused(&env)?;
    spender.require_auth();
    if amount != 1 {
        return Err(ContractError::InvalidTokenAmount);
    }
    let rec = read_nft(&env, token_id).ok_or(ContractError::StakeNftNotFound)?;
    if rec.owner != from {
        return Err(ContractError::StakeNftNotOwned);
    }
    let bk = constants::storage::stake_nft_burned(&spender, token_id);
    if env.storage().persistent().has(&bk) {
        return Err(ContractError::StakeNftNotFound);
    }
    let cur = read_allowance(&env, &from, &spender);
    if cur < amount {
        return Err(ContractError::InsufficientAllowance);
    }
    let ex = env
        .storage()
        .persistent()
        .get::<DataKey, TokenAllowance>(&constants::storage::stake_nft_allowance(&from, &spender))
        .map(|s| s.expiration_ledger)
        .unwrap_or(0);
    write_allowance(
        &env,
        &from,
        &spender,
        &TokenAllowance {
            amount: cur - amount,
            expiration_ledger: ex,
        },
    );
    env.storage().persistent().set(
        &constants::storage::stake_nft_burned(&spender, token_id),
        &true,
    );
    if env.ledger().sequence() < rec.unlock_ledger {
        return Err(ContractError::StakeStillLocked);
    }
    let from_balance_key = constants::storage::holder_balance_key(&rec.creator, &from);
    let from_balance: u32 = env
        .storage()
        .persistent()
        .get(&from_balance_key)
        .unwrap_or(0);
    settle_holder_dividends(&env, &rec.creator, &from, from_balance)?;
    burn_receipt(
        &env,
        &rec.creator,
        &from,
        &StakePosition {
            stake_id: rec.stake_id,
            amount: rec.amount,
            unlock_ledger: rec.unlock_ledger,
            lock_ledgers: 0,
            multiplier_bps: staking::MULTIPLIER_BASE_BPS,
        },
    );
    extend_creator_ttl(&env, &rec.creator);
    Ok(read_nft_total_supply(&env))
}

pub fn set_target_weights(
    env: Env,
    admin: Address,
    creator: Address,
    weights: Vec<TargetWeight>,
) -> Result<(), ContractError> {
    admin.require_auth();
    assert_is_admin_or_governance(&env, &admin)?;
    validate_target_weights(&weights)?;
    let prev = read_target_weights(&env, &creator);
    env.storage().persistent().set(
        &constants::storage::vault_target_weights(&creator),
        &weights,
    );
    let mut a = Vec::new(&env);
    let mut m = false;
    for w in weights.iter() {
        let mut c = 0;
        for o in prev.iter() {
            if o.key == w.key {
                c = 0;
                m = true;
            }
        }
        a.push_back(VaultAllocation {
            key: w.key,
            units: c,
            value: 0,
        });
    }
    if !m {
        a = zero_allocations(&env, &weights);
    }
    write_allocations(&env, &creator, &a);
    Ok(())
}

pub fn set_vault_key_price(
    env: Env,
    admin: Address,
    creator: Address,
    key: Address,
    price: i128,
) -> Result<(), ContractError> {
    admin.require_auth();
    assert_is_admin_or_governance(&env, &admin)?;
    if price <= 0 {
        return Err(ContractError::InvalidTargetWeights);
    }
    env.storage()
        .persistent()
        .set(&constants::storage::vault_key_price(&creator, &key), &price);
    Ok(())
}

pub fn set_vault_tolerance_bps(
    env: Env,
    admin: Address,
    creator: Address,
    tol: u32,
) -> Result<(), ContractError> {
    admin.require_auth();
    assert_is_admin_or_governance(&env, &admin)?;
    if tol > bounds::VAULT_TOLERANCE_BPS_MAX {
        return Err(ContractError::ParameterOutOfBounds);
    }
    env.storage()
        .persistent()
        .set(&constants::storage::vault_tolerance_bps(&creator), &tol);
    Ok(())
}

pub fn seed_vault_allocations(
    env: Env,
    admin: Address,
    creator: Address,
    allocs: Vec<VaultAllocation>,
) -> Result<(), ContractError> {
    admin.require_auth();
    assert_is_admin_or_governance(&env, &admin)?;
    let w = read_target_weights(&env, &creator);
    if w.is_empty() || allocs.len() != w.len() {
        return Err(ContractError::VaultWeightsNotSet);
    }
    let mut n = Vec::new(&env);
    for (i, a) in allocs.iter().enumerate() {
        let wt = w.get(i as u32).ok_or(ContractError::InvalidTargetWeights)?;
        if a.key != wt.key {
            return Err(ContractError::InvalidTargetWeights);
        }
        if a.units < 0 {
            return Err(ContractError::InvalidTargetWeights);
        }
        let p =
            read_key_price(&env, &creator, &wt.key).ok_or(ContractError::InvalidTargetWeights)?;
        n.push_back(VaultAllocation {
            key: a.key,
            units: a.units,
            value: a.units.checked_mul(p).ok_or(ContractError::Overflow)?,
        });
    }
    write_allocations(&env, &creator, &n);
    Ok(())
}

pub fn rebalance(
    env: Env,
    admin: Address,
    creator: Address,
    max_slip: u32,
) -> Result<VaultRebalanceSummary, ContractError> {
    admin.require_auth();
    assert_is_admin_or_governance(&env, &admin)?;
    let w = read_target_weights(&env, &creator);
    if w.is_empty() {
        return Err(ContractError::VaultWeightsNotSet);
    }
    let p = resolve_prices(&env, &creator, &w)?;
    let u = resolve_units(&env, &w, &read_allocations(&env, &creator))?;
    let priced = value_allocations(&env, &w, &u, &p)?;
    let tot = total_value_of(&priced)?;
    let tgt = compute_target_values(&env, &w, tot)?;
    let mut tu = Vec::new(&env);
    for i in 0..w.len() {
        tu.push_back(
            tgt.get(i)
                .unwrap_or(0)
                .checked_div(p.get(i).unwrap_or(1))
                .ok_or(ContractError::Overflow)?,
        );
    }
    let (tr, su) = match_sellers_to_buyers(&env, &w, &u, &p, &tu, max_slip)?;
    let al = value_allocations(&env, &w, &su, &p)?;
    let tv = total_value_of(&al)?;
    write_allocations(&env, &creator, &al);
    env.events().publish(
        events::rebalance_executed_topics(&creator),
        events::RebalanceExecutedEvent {
            creator: creator.clone(),
            trades: tr.clone(),
            allocations: al.clone(),
            total_value: tv,
            max_slippage_bps: max_slip,
            ledger: env.ledger().sequence(),
        },
    );
    Ok(VaultRebalanceSummary {
        creator,
        trades: tr,
        allocations: al,
        total_value: tv,
        max_slippage_bps: max_slip,
    })
}

pub fn is_vault_within_tolerance(env: Env, creator: Address) -> bool {
    let t = i128::from(read_tolerance_bps(&env, &creator));
    let d = get_vault_drift(env.clone(), creator.clone());
    if d.is_empty() {
        return false;
    }
    for x in d.iter() {
        if x.drift_bps > t {
            return false;
        }
    }
    true
}

pub fn set_governance_address(env: Env, admin: Address, gov: Address) -> Result<(), ContractError> {
    admin.require_auth();
    assert_is_admin_or_governance(&env, &admin)?;
    validate_non_zero_address(&env, &gov)?;
    env.storage()
        .persistent()
        .set(&constants::storage::GOVERNANCE_ADDRESS, &gov);
    Ok(())
}

pub fn read_discount_tiers(env: &Env) -> Vec<FeeDiscountTier> {
    env.storage()
        .persistent()
        .get(&FeatureKey::DiscountTiers)
        .unwrap_or_else(|| {
            Vec::from_array(
                env,
                [
                    FeeDiscountTier {
                        volume_threshold: 0,
                        discount_bps: 0,
                    },
                    FeeDiscountTier {
                        volume_threshold: 10_000,
                        discount_bps: 1_000,
                    },
                    FeeDiscountTier {
                        volume_threshold: 100_000,
                        discount_bps: 2_500,
                    },
                ],
            )
        })
}

pub fn wallet_rolling_volume(env: &Env, wallet: &Address) -> i128 {
    let cutoff = env
        .ledger()
        .timestamp()
        .saturating_sub(WALLET_VOLUME_WINDOW_SECS);
    let buckets: Vec<WalletVolumeBucket> = env
        .storage()
        .persistent()
        .get(&FeatureKey::WalletVolume(wallet.clone()))
        .unwrap_or(Vec::new(env));
    buckets.iter().fold(0i128, |total, bucket| {
        if bucket
            .bucket_start
            .saturating_add(WALLET_VOLUME_BUCKET_SECS)
            > cutoff
        {
            total.saturating_add(bucket.volume)
        } else {
            total
        }
    })
}

pub fn record_wallet_volume(
    env: &Env,
    wallet: &Address,
    volume: i128,
) -> Result<(), ContractError> {
    if volume <= 0 {
        return Ok(());
    }
    let now = env.ledger().timestamp();
    let bucket_start = now - (now % WALLET_VOLUME_BUCKET_SECS);
    let cutoff = now.saturating_sub(WALLET_VOLUME_WINDOW_SECS);
    let key = FeatureKey::WalletVolume(wallet.clone());
    let old: Vec<WalletVolumeBucket> = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or(Vec::new(env));
    let mut buckets = Vec::new(env);
    let mut updated = false;
    for bucket in old.iter() {
        if bucket
            .bucket_start
            .saturating_add(WALLET_VOLUME_BUCKET_SECS)
            <= cutoff
        {
            continue;
        }
        if bucket.bucket_start == bucket_start {
            buckets.push_back(WalletVolumeBucket {
                bucket_start,
                volume: bucket
                    .volume
                    .checked_add(volume)
                    .ok_or(ContractError::Overflow)?,
            });
            updated = true;
        } else {
            buckets.push_back(bucket);
        }
    }
    if !updated {
        buckets.push_back(WalletVolumeBucket {
            bucket_start,
            volume,
        });
    }
    env.storage().persistent().set(&key, &buckets);
    extend_key_ttl_to_full_window(env, &key);
    Ok(())
}

pub fn set_fee_tiers(env: Env, admin: Address, tiers: Vec<FeeTier>) -> Result<(), ContractError> {
    admin.require_auth();
    assert_is_admin_or_governance(&env, &admin)?;
    if tiers.is_empty() {
        env.storage()
            .persistent()
            .remove(&constants::storage::FEE_TIERS);
        return Ok(());
    }
    validate_fee_tiers(&tiers)?;
    env.storage()
        .persistent()
        .set(&constants::storage::FEE_TIERS, &tiers);
    Ok(())
}

pub fn reset_curve(
    env: Env,
    admin: Address,
    creator: Address,
    reset: u32,
    curve: CurveConfig,
) -> Result<u32, ContractError> {
    admin.require_auth();
    creator.require_auth();
    assert_is_admin(&env, &admin)?;
    assert_not_paused(&env)?;
    if curve.slope < 0 {
        return Err(ContractError::NotPositiveAmount);
    }
    let p = read_registered_creator_profile(&env, &creator)?;
    if p.supply != 0 {
        return Err(ContractError::InsufficientSupply);
    }
    if reset > p.supply {
        return Err(ContractError::NotPositiveAmount);
    }
    let old = p.supply;
    env.storage()
        .persistent()
        .set(&constants::storage::curve_preset(&creator), &curve.preset);
    env.storage().persistent().set(
        &constants::storage::creator_curve_slope(&creator),
        &curve.slope,
    );
    write_creator_supply(&env, &creator, reset);
    let c = read_reset_count(&env, &creator)
        .checked_add(1)
        .ok_or(ContractError::Overflow)?;
    env.storage()
        .persistent()
        .set(&constants::storage::curve_reset_count(&creator), &c);
    extend_creator_ttl(&env, &creator);
    env.events().publish(
        events::curve_reset_topics(&creator),
        events::CurveResetEvent {
            creator,
            old_supply: old,
            new_supply: reset,
            preset: curve.preset,
            slope: curve.slope,
            reset_count: c,
            ledger: env.ledger().sequence(),
        },
    );
    Ok(reset)
}

pub fn read_position(
    env: &Env,
    creator: &Address,
    owner: &Address,
    stake_id: u32,
) -> Option<StakePosition> {
    env.storage()
        .persistent()
        .get(&constants::storage::stake_position(
            creator, owner, stake_id,
        ))
}

pub fn write_position(env: &Env, creator: &Address, owner: &Address, position: &StakePosition) {
    env.storage().persistent().set(
        &constants::storage::stake_position(creator, owner, position.stake_id),
        position,
    );
}

pub fn read_nft(env: &Env, token_id: u64) -> Option<StakeNftRecord> {
    env.storage()
        .persistent()
        .get(&constants::storage::stake_nft(token_id))
}

pub fn read_nft_id(env: &Env, creator: &Address, stake_id: u32, owner: &Address) -> Option<u64> {
    env.storage()
        .persistent()
        .get(&constants::storage::stake_nft_id(creator, stake_id, owner))
}

pub fn read_nft_balance(env: &Env, owner: &Address) -> i128 {
    let count: u32 = env
        .storage()
        .persistent()
        .get(&constants::storage::stake_nft_holder_count(owner))
        .unwrap_or(0);
    i128::from(count)
}

pub fn read_nft_total_supply(env: &Env) -> i128 {
    env.storage()
        .persistent()
        .get(&constants::storage::STAKE_NFT_TOTAL_SUPPLY)
        .unwrap_or(0)
}

pub fn read_allowance(env: &Env, owner: &Address, spender: &Address) -> i128 {
    let stored: Option<TokenAllowance> = env
        .storage()
        .persistent()
        .get(&constants::storage::stake_nft_allowance(owner, spender));
    match stored {
        Some(allowance) if allowance.expiration_ledger > env.ledger().sequence() => {
            allowance.amount
        }
        _ => 0,
    }
}

pub fn write_allowance(env: &Env, owner: &Address, spender: &Address, allowance: &TokenAllowance) {
    let key = constants::storage::stake_nft_allowance(owner, spender);
    if allowance.amount == 0 {
        env.storage().persistent().remove(&key);
    } else {
        env.storage().persistent().set(&key, allowance);
    }
}

pub fn consume_allowance(
    env: &Env,
    owner: &Address,
    spender: &Address,
    amount: i128,
) -> Result<bool, ContractError> {
    if spender == owner {
        return Ok(false);
    }
    let current = read_allowance(env, owner, spender);
    if current == 0 {
        return Ok(false);
    }
    if current < amount {
        return Err(ContractError::InsufficientAllowance);
    }
    let expiry = env
        .storage()
        .persistent()
        .get::<DataKey, TokenAllowance>(&constants::storage::stake_nft_allowance(owner, spender))
        .map(|s| s.expiration_ledger)
        .unwrap_or(0);
    write_allowance(
        env,
        owner,
        spender,
        &TokenAllowance {
            amount: current - amount,
            expiration_ledger: expiry,
        },
    );
    Ok(true)
}

pub fn change_nft_holder_count(
    env: &Env,
    owner: &Address,
    delta: i128,
) -> Result<(), ContractError> {
    let key = constants::storage::stake_nft_holder_count(owner);
    let current: u32 = env.storage().persistent().get(&key).unwrap_or(0);
    let updated = i128::from(current)
        .checked_add(delta)
        .ok_or(ContractError::Overflow)?;
    if updated < 0 {
        return Err(ContractError::InsufficientAllowance);
    }
    env.storage().persistent().set(
        &key,
        &u32::try_from(updated).map_err(|_| ContractError::Overflow)?,
    );
    Ok(())
}

pub fn change_nft_total_supply(env: &Env, delta: i128) -> Result<(), ContractError> {
    let current = read_nft_total_supply(env);
    let updated = current.checked_add(delta).ok_or(ContractError::Overflow)?;
    if updated < 0 {
        return Err(ContractError::InsufficientAllowance);
    }
    env.storage()
        .persistent()
        .set(&constants::storage::STAKE_NFT_TOTAL_SUPPLY, &updated);
    Ok(())
}

pub fn extend_stake_ttl(
    env: &Env,
    creator: &Address,
    owner: &Address,
    stake_id: u32,
    token_id: u64,
) {
    let current = env.ledger().sequence();
    let extend_to = current + STAKE_TTL_LEDGERS;
    let p = env.storage().persistent();
    for key in [
        constants::storage::staked_keys(creator, owner),
        constants::storage::stake_position(creator, owner, stake_id),
        constants::storage::stake_nft_id(creator, stake_id, owner),
        constants::storage::stake_nft(token_id),
    ] {
        if p.has(&key) {
            p.extend_ttl(&key, current, extend_to);
        }
    }
    // `next_stake_id` lives in `StakingKey` rather than `DataKey`, so it cannot
    // share the array above.
    let next_id_key = constants::storage::next_stake_id(creator, owner);
    if p.has(&next_id_key) {
        p.extend_ttl(&next_id_key, current, extend_to);
    }
}

pub fn assign_stake_id(
    env: &Env,
    creator: &Address,
    owner: &Address,
) -> Result<u32, ContractError> {
    let key = constants::storage::next_stake_id(creator, owner);
    let stake_id: u32 = env.storage().persistent().get(&key).unwrap_or(1);
    let next = stake_id.checked_add(1).ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&key, &next);
    Ok(stake_id)
}

pub fn assign_token_id(env: &Env) -> Result<u64, ContractError> {
    let key = constants::storage::NEXT_STAKE_NFT_ID;
    let token_id: u64 = env.storage().persistent().get(&key).unwrap_or(1);
    let next = token_id.checked_add(1).ok_or(ContractError::Overflow)?;
    env.storage().persistent().set(&key, &next);
    Ok(token_id)
}

pub fn release_position(
    env: &Env,
    creator: &Address,
    owner: &Address,
    position: &StakePosition,
) -> Result<(), ContractError> {
    let mut profile = read_registered_creator_profile(env, creator)?;
    let staked = read_staked_keys(env, creator, owner);
    let remaining = staked
        .checked_sub(position.amount)
        .ok_or(ContractError::InsufficientBalance)?;
    write_staked_keys(env, creator, owner, remaining);
    let bal_key = constants::storage::holder_balance_key(creator, owner);
    let liquid: u32 = env.storage().persistent().get(&bal_key).unwrap_or(0);
    let new_liquid = liquid
        .checked_add(position.amount)
        .ok_or(ContractError::Overflow)?;
    if liquid == 0 {
        profile.holder_count = profile
            .holder_count
            .checked_add(1)
            .ok_or(ContractError::SellUnderflow)?;
    }
    env.storage().persistent().set(&bal_key, &new_liquid);
    env.storage()
        .persistent()
        .set(&constants::storage::creator(creator), &profile);
    env.storage()
        .persistent()
        .remove(&constants::storage::stake_position(
            creator,
            owner,
            position.stake_id,
        ));
    Ok(())
}

pub fn burn_receipt(env: &Env, creator: &Address, owner: &Address, position: &StakePosition) {
    let Some(token_id) = read_nft_id(env, creator, position.stake_id, owner) else {
        return;
    };
    release_position(env, creator, owner, position).expect("release_position");
    env.storage()
        .persistent()
        .remove(&constants::storage::stake_nft_id(
            creator,
            position.stake_id,
            owner,
        ));
    env.storage()
        .persistent()
        .remove(&constants::storage::stake_nft(token_id));
    change_nft_holder_count(env, owner, -1).expect("holder count underflow");
    change_nft_total_supply(env, -1).expect("total supply underflow");
    extend_stake_ttl(env, creator, owner, position.stake_id, token_id);
}

pub fn read_target_weights(env: &Env, creator: &Address) -> Vec<TargetWeight> {
    env.storage()
        .persistent()
        .get(&constants::storage::vault_target_weights(creator))
        .unwrap_or(Vec::new(env))
}

pub fn read_allocations(env: &Env, creator: &Address) -> Vec<VaultAllocation> {
    env.storage()
        .persistent()
        .get(&constants::storage::vault_allocations(creator))
        .unwrap_or(Vec::new(env))
}

pub fn read_key_price(env: &Env, creator: &Address, key: &Address) -> Option<i128> {
    env.storage()
        .persistent()
        .get(&constants::storage::vault_key_price(creator, key))
}

pub fn read_tolerance_bps(env: &Env, creator: &Address) -> u32 {
    env.storage()
        .persistent()
        .get(&constants::storage::vault_tolerance_bps(creator))
        .unwrap_or(DEFAULT_VAULT_TOLERANCE_BPS)
}

pub fn write_allocations(env: &Env, creator: &Address, allocations: &Vec<VaultAllocation>) {
    env.storage()
        .persistent()
        .set(&constants::storage::vault_allocations(creator), allocations);
}

pub fn validate_target_weights(weights: &Vec<TargetWeight>) -> Result<(), ContractError> {
    if weights.is_empty() || weights.len() > MAX_VAULT_KEYS {
        return Err(ContractError::InvalidTargetWeights);
    }
    let mut total_bps: u32 = 0;
    for (i, w) in weights.iter().enumerate() {
        if w.weight_bps == 0 {
            return Err(ContractError::InvalidTargetWeights);
        }
        total_bps = total_bps
            .checked_add(w.weight_bps)
            .ok_or(ContractError::TargetWeightsNotNormalized)?;
        for o in weights.iter().take(i) {
            if o.key == w.key {
                return Err(ContractError::InvalidTargetWeights);
            }
        }
    }
    if total_bps != fee::BPS_MAX {
        return Err(ContractError::TargetWeightsNotNormalized);
    }
    Ok(())
}

pub fn resolve_prices(
    env: &Env,
    creator: &Address,
    weights: &Vec<TargetWeight>,
) -> Result<Vec<i128>, ContractError> {
    let mut prices = Vec::new(env);
    for w in weights.iter() {
        let p = read_key_price(env, creator, &w.key).ok_or(ContractError::InvalidTargetWeights)?;
        if p <= 0 {
            return Err(ContractError::InvalidTargetWeights);
        }
        prices.push_back(p);
    }
    Ok(prices)
}

pub fn zero_allocations(env: &Env, weights: &Vec<TargetWeight>) -> Vec<VaultAllocation> {
    let mut a = Vec::new(env);
    for w in weights.iter() {
        a.push_back(VaultAllocation {
            key: w.key,
            units: 0,
            value: 0,
        });
    }
    a
}

pub fn compute_target_values(
    env: &Env,
    weights: &Vec<TargetWeight>,
    total: i128,
) -> Result<Vec<i128>, ContractError> {
    let mut t = Vec::new(env);
    for w in weights.iter() {
        let val = total
            .checked_mul(i128::from(w.weight_bps))
            .ok_or(ContractError::Overflow)?;
        t.push_back(val / i128::from(fee::BPS_MAX));
    }
    Ok(t)
}

pub fn value_allocations(
    env: &Env,
    weights: &Vec<TargetWeight>,
    units: &Vec<i128>,
    prices: &Vec<i128>,
) -> Result<Vec<VaultAllocation>, ContractError> {
    let mut a = Vec::new(env);
    for i in 0..weights.len() {
        let k = weights.get(i).ok_or(ContractError::InvalidTargetWeights)?;
        let u = units.get(i).unwrap_or(0);
        let p = prices.get(i).unwrap_or(0);
        a.push_back(VaultAllocation {
            key: k.key,
            units: u,
            value: u.checked_mul(p).ok_or(ContractError::Overflow)?,
        });
    }
    Ok(a)
}

pub fn total_value_of(a: &Vec<VaultAllocation>) -> Result<i128, ContractError> {
    let mut tot: i128 = 0;
    for x in a.iter() {
        tot = tot.checked_add(x.value).ok_or(ContractError::Overflow)?;
    }
    Ok(tot)
}

pub fn compute_slippage_bps(ref_p: i128, exec_p: i128) -> Result<u32, ContractError> {
    let diff = ref_p.checked_sub(exec_p).ok_or(ContractError::Overflow)?;
    let mag = if diff < 0 { -diff } else { diff };
    let scaled = mag
        .checked_mul(i128::from(fee::BPS_MAX))
        .ok_or(ContractError::Overflow)?;
    let bps = scaled.checked_div(ref_p).ok_or(ContractError::Overflow)?;
    u32::try_from(bps).map_err(|_| ContractError::Overflow)
}

pub fn resolve_units(
    env: &Env,
    weights: &Vec<TargetWeight>,
    stored: &Vec<VaultAllocation>,
) -> Result<Vec<i128>, ContractError> {
    let mut u = Vec::new(env);
    for i in 0..weights.len() {
        let k = weights
            .get(i)
            .ok_or(ContractError::InvalidTargetWeights)?
            .key;
        let mut uk = 0;
        for a in stored.iter() {
            if a.key == k {
                uk = a.units;
            }
        }
        u.push_back(uk);
    }
    Ok(u)
}

pub fn find_nonzero(b: &Vec<i128>) -> i128 {
    for i in 0..b.len() {
        if b.get(i).unwrap_or(0) > 0 {
            return i128::from(i);
        }
    }
    NO_INDEX
}

pub fn min_of(l: i128, r: i128) -> i128 {
    if l < r {
        l
    } else {
        r
    }
}

pub fn match_sellers_to_buyers(
    env: &Env,
    weights: &Vec<TargetWeight>,
    units: &Vec<i128>,
    prices: &Vec<i128>,
    target_units: &Vec<i128>,
    max_slippage_bps: u32,
) -> Result<(Vec<events::RebalanceTrade>, Vec<i128>), ContractError> {
    let count = weights.len();
    let mut updated = units.clone();
    let mut trades = Vec::new(env);
    let mut sell = Vec::new(env);
    let mut buy = Vec::new(env);
    for i in 0..count {
        let cur = units.get(i).unwrap_or(0);
        let tgt = target_units.get(i).unwrap_or(0);
        let p = prices.get(i).unwrap_or(0);
        let d = tgt - cur;
        if d < 0 {
            sell.push_back(d.checked_mul(p).ok_or(ContractError::Overflow)?);
            buy.push_back(0);
        } else {
            sell.push_back(0);
            buy.push_back(d.checked_mul(p).ok_or(ContractError::Overflow)?);
        }
    }
    let max_p = count.saturating_mul(2).saturating_add(2);
    let mut pass = 0;
    while pass < max_p {
        let s = find_nonzero(&sell);
        if s == NO_INDEX {
            break;
        }
        let b = find_nonzero(&buy);
        if b == NO_INDEX {
            break;
        }
        let si = u32::try_from(s).map_err(|_| ContractError::Overflow)?;
        let bi = u32::try_from(b).map_err(|_| ContractError::Overflow)?;
        let sp = prices.get(si).unwrap_or(0);
        let bp = prices.get(bi).unwrap_or(0);
        let avail = min_of(sell.get(si).unwrap_or(0), buy.get(bi).unwrap_or(0));
        if avail <= 0 {
            break;
        }
        let slp = compute_slippage_bps(sp, bp)?;
        if slp > max_slippage_bps {
            return Err(ContractError::SlippageExceeded);
        }
        let uo = (avail / sp).min(-sell.get(si).unwrap_or(0) / sp);
        let ui = (avail / bp).min(buy.get(bi).unwrap_or(0) / bp);
        if uo <= 0 || ui <= 0 {
            sell.set(si, 0);
            buy.set(bi, 0);
            pass += 1;
            continue;
        }
        let vo = uo.checked_mul(sp).ok_or(ContractError::Overflow)?;
        let vi = ui.checked_mul(bp).ok_or(ContractError::Overflow)?;
        let mv = min_of(vo, vi);
        let nu = updated
            .get(si)
            .unwrap_or(0)
            .checked_add(uo)
            .ok_or(ContractError::Overflow)?;
        updated.set(si, nu);
        let nu = updated
            .get(bi)
            .unwrap_or(0)
            .checked_add(ui)
            .ok_or(ContractError::Overflow)?;
        updated.set(bi, nu);
        sell.set(si, sell.get(si).unwrap_or(0) - mv);
        buy.set(bi, buy.get(bi).unwrap_or(0) - mv);
        trades.push_back(events::RebalanceTrade {
            from_key: weights
                .get(si)
                .ok_or(ContractError::InvalidTargetWeights)?
                .key,
            to_key: weights
                .get(bi)
                .ok_or(ContractError::InvalidTargetWeights)?
                .key,
            amount: mv,
            reference_price: sp,
            execution_price: bp,
            slippage_bps: slp,
        });
        pass += 1;
    }
    Ok((trades, updated))
}

pub fn read_fee_tiers(env: &Env) -> Vec<FeeTier> {
    env.storage()
        .persistent()
        .get(&constants::storage::FEE_TIERS)
        .unwrap_or(Vec::new(env))
}

pub fn validate_discount_tiers(tiers: &Vec<FeeDiscountTier>) -> Result<(), ContractError> {
    if tiers.is_empty()
        || tiers.len() > MAX_DISCOUNT_TIERS
        || tiers.get(0).map(|tier| tier.volume_threshold) != Some(0)
    {
        return Err(ContractError::InvalidTargetWeights);
    }
    let mut previous_threshold = -1i128;
    let mut previous_discount = 0u32;
    for tier in tiers.iter() {
        if tier.volume_threshold <= previous_threshold
            || tier.discount_bps > fee::BPS_MAX
            || tier.discount_bps < previous_discount
        {
            return Err(ContractError::InvalidTargetWeights);
        }
        previous_threshold = tier.volume_threshold;
        previous_discount = tier.discount_bps;
    }
    Ok(())
}

pub fn read_volume_buckets(env: &Env) -> Vec<VolumeBucket> {
    env.storage()
        .persistent()
        .get(&constants::storage::FEE_VOLUME_BUCKETS)
        .unwrap_or(Vec::new(env))
}

pub fn bucket_start_for(seq: u32) -> u32 {
    seq - (seq % VOLUME_BUCKET_LEDGERS)
}

pub fn validate_fee_tiers(t: &Vec<FeeTier>) -> Result<(), ContractError> {
    if t.is_empty() {
        return Err(ContractError::InvalidTargetWeights);
    }
    if t.len() > MAX_FEE_TIERS {
        return Err(ContractError::DiscountTierLimitExceeded);
    }
    let mut prev: Option<i128> = None;
    for tier in t.iter() {
        if tier.protocol_bps > fee::BPS_MAX {
            return Err(ContractError::InvalidTargetWeights);
        }
        if let Some(p) = prev {
            if tier.volume_threshold <= p {
                return Err(ContractError::InvalidTargetWeights);
            }
        }
        prev = Some(tier.volume_threshold);
    }
    if t.get(0).map(|x| x.volume_threshold) != Some(0) {
        return Err(ContractError::InvalidTargetWeights);
    }
    Ok(())
}

pub fn rolling_volume(env: &Env) -> i128 {
    let cutoff = env
        .ledger()
        .sequence()
        .saturating_sub(ROLLING_WINDOW_LEDGERS);
    let mut tot: i128 = 0;
    for b in read_volume_buckets(env).iter() {
        if b.bucket_start >= cutoff {
            tot = tot.saturating_add(b.volume);
        }
    }
    tot
}

/// Evaluates the active fee tier index based on cumulative/rolling volume (#549).
///
/// Tiers are evaluated in ascending order of `volume_threshold`. The loop stops as soon
/// as a tier's threshold exceeds the volume, ensuring that the **last matching tier wins**.
///
/// ### Worked Example
/// If tiers are configured at 1,000, 5,000, and 10,000 XLM:
/// A volume of 7,000 XLM qualifies for tiers 0, 1, and 2 (thresholds 0, 1,000, 5,000).
/// The last matching tier is index 2 (5,000 XLM), so the creator receives the tier-2 rate.
///
/// Changes take effect on the next trade (non-retroactive), and earned tiers are retained.
pub fn active_tier_index(tiers: &Vec<FeeTier>, vol: i128) -> u32 {
    let mut idx: u32 = 0;
    for (pos, tier) in tiers.iter().enumerate() {
        if vol >= tier.volume_threshold {
            idx = pos as u32;
        } else {
            break;
        }
    }
    idx
}

pub fn current_protocol_bps(env: &Env) -> u32 {
    let tiers = read_fee_tiers(env);
    let flat = read_protocol_fee_config(env).map(|c| c.protocol_bps);
    if tiers.is_empty() {
        return flat.unwrap_or(0);
    }
    let idx = active_tier_index(&tiers, rolling_volume(env));
    tiers
        .get(idx)
        .map(|t| t.protocol_bps)
        .unwrap_or_else(|| flat.unwrap_or(0))
}

pub fn effective_fee_config(env: &Env) -> Option<fee::FeeConfig> {
    let stored = read_protocol_fee_config(env)?;
    if read_fee_tiers(env).is_empty() {
        return Some(stored);
    }
    Some(fee::FeeConfig {
        creator_bps: fee::BPS_MAX - current_protocol_bps(env),
        protocol_bps: current_protocol_bps(env),
    })
}

pub fn record_volume(env: &Env, vol: i128) -> Result<(), ContractError> {
    if vol <= 0 {
        return Ok(());
    }
    let seq = env.ledger().sequence();
    let bs = bucket_start_for(seq);
    let cutoff = seq.saturating_sub(ROLLING_WINDOW_LEDGERS);
    let buckets = read_volume_buckets(env);
    let mut upd = Vec::new(env);
    let mut found = false;
    for b in buckets.iter() {
        if b.bucket_start == bs {
            upd.push_back(VolumeBucket {
                bucket_start: bs,
                volume: b.volume.checked_add(vol).ok_or(ContractError::Overflow)?,
            });
            found = true;
        } else if b.bucket_start > cutoff {
            upd.push_back(b);
        }
    }
    if !found {
        upd.push_back(VolumeBucket {
            bucket_start: bs,
            volume: vol,
        });
    }
    env.storage()
        .persistent()
        .set(&constants::storage::FEE_VOLUME_BUCKETS, &upd);
    Ok(())
}

pub fn apply_trade_volume(env: &Env, vol: i128) -> Result<u32, ContractError> {
    let tiers = read_fee_tiers(env);
    if tiers.is_empty() {
        return Ok(read_protocol_fee_config(env)
            .map(|c| c.protocol_bps)
            .unwrap_or(0));
    }
    let prev_idx: u32 = env
        .storage()
        .persistent()
        .get(&constants::storage::ACTIVE_FEE_TIER_INDEX)
        .unwrap_or(events::NO_FEE_TIER_INDEX);
    let prev_bps = tiers.get(prev_idx).map(|t| t.protocol_bps).unwrap_or(0);
    record_volume(env, vol)?;
    let new_idx = active_tier_index(&tiers, rolling_volume(env));
    let new_bps = tiers.get(new_idx).map(|t| t.protocol_bps).unwrap_or(0);
    if new_idx != prev_idx {
        env.storage()
            .persistent()
            .set(&constants::storage::ACTIVE_FEE_TIER_INDEX, &new_idx);
        env.events().publish(
            (events::FEE_TIER_CHANGED_EVENT_NAME,),
            events::FeeTierChangedEvent {
                old_tier_index: prev_idx,
                new_tier_index: new_idx,
                old_protocol_bps: prev_bps,
                new_protocol_bps: new_bps,
                ledger: env.ledger().sequence(),
            },
        );
    }
    Ok(new_bps)
}

pub fn read_creator_slope(env: &Env, creator: &Address) -> Option<i128> {
    env.storage()
        .persistent()
        .get(&constants::storage::creator_curve_slope(creator))
}

pub fn read_reset_count(env: &Env, creator: &Address) -> u32 {
    env.storage()
        .persistent()
        .get(&constants::storage::curve_reset_count(creator))
        .unwrap_or(0)
}

pub fn create_bootstrap(
    env: Env,
    admin: Address,
    key_id: Address,
    start_price: i128,
    end_price: i128,
    duration_seconds: u64,
) -> Result<(), ContractError> {
    admin.require_auth();
    bootstrapping::set_bootstrap_config(&env, &key_id, start_price, end_price, duration_seconds);
    Ok(())
}
