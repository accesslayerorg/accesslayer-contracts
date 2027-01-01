#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, Symbol, Vec};

use common::keys::key_fee_discount_contract::Key;

/// Rolling volume window length, in seconds (24 hours).
const WINDOW: u64 = 24 * 60 * 60;

/// Basis-point denominator: 10_000 bps = 100%.
const BPS_DENOMINATOR: u32 = common::bps::BPS_DENOMINATOR;

/// Event symbol emitted on every trade that resolves and applies a fee tier.
pub const FEE_TIER_APPLIED_EVENT: &str = "fee_tier_applied";

#[cfg(test)]
mod test;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    /// The contract admin or the key's tiers have already been initialized.
    AlreadyInitialized = 1,
    /// The caller is not the contract admin.
    Unauthorized = 2,
    /// The tier configuration is invalid (thresholds not strictly ascending or
    /// fee_bps out of range).
    InvalidTier = 3,
    /// The key has no tiers configured yet.
    NotInitialized = 4,
    /// An amount or fee computation overflowed i128.
    Overflow = 5,
}

/// One configured fee tier: a volume threshold and the `fee_bps` that applies
/// once rolling 24h volume reaches it. Tiers must be strictly ascending by
/// threshold.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tier {
    pub volume_threshold: i128,
    pub fee_bps: u32,
}

/// Rolling 24h volume bucket for a `(key_id, wallet)` pair.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RollingVolume {
    pub volume_24h: i128,
    pub window_start: u64,
}

/// Result of resolving the active fee tier for a `(key_id, wallet)` pair.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TierResolution {
    pub fee_bps: u32,
    pub volume_to_next_tier: Option<i128>,
}

/// Result of applying the resolved tier fee to a trade amount.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeeApplied {
    pub fee_bps: u32,
    pub fee_amount: i128,
    pub volume_24h: i128,
}

/// Payload of the `fee_tier_applied` event.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeeTierApplied {
    pub key_id: Address,
    pub wallet: Address,
    pub fee_bps: u32,
    pub volume_24h: i128,
}

#[contract]
pub struct KeyFeeDiscountContract;

#[contractimpl]
impl KeyFeeDiscountContract {
    /// Sets the contract admin. Callable once at deployment.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - [`Error::AlreadyInitialized`]
    pub fn initialize(e: Env, admin: Address) -> Result<(), Error> {
        if e.storage().instance().has(&Key::Admin) {
            return Err(Error::AlreadyInitialized);
        }
        admin.require_auth();
        e.storage().instance().set(&Key::Admin, &admin);
        Ok(())
    }

    /// Configures the fee discount tiers for `key_id`. Admin-only; callable
    /// once per key at creation. Validates threshold ordering and fee bounds.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - [`Error::NotInitialized`] if the contract admin has not been set.
    /// - [`Error::Unauthorized`] if `caller` is not the contract admin.
    /// - [`Error::AlreadyInitialized`] if tiers already exist for `key_id`.
    /// - [`Error::InvalidTier`] if the tier thresholds or fee bounds are invalid.
    pub fn initialize_tiers(
        e: Env,
        caller: Address,
        key_id: Address,
        tiers: Vec<Tier>,
    ) -> Result<(), Error> {
        let admin: Address = e
            .storage()
            .instance()
            .get(&Key::Admin)
            .ok_or(Error::NotInitialized)?;
        if caller != admin {
            return Err(Error::Unauthorized);
        }
        caller.require_auth();
        if e.storage().persistent().has(&Key::Tiers(key_id.clone())) {
            return Err(Error::AlreadyInitialized);
        }
        validate_tiers(&tiers)?;
        e.storage().persistent().set(&Key::Tiers(key_id), &tiers);
        Ok(())
    }

    /// Resolves the active fee tier for `(key_id, wallet)` from the current
    /// rolling 24h volume. Returns `volume_to_next_tier == None` when the
    /// highest tier is already active.
    ///
    /// # Errors
    ///
    /// - [`Error::NotInitialized`] if no tiers have been configured for `key_id`.
    pub fn resolve_tier(e: Env, key_id: Address, wallet: Address) -> Result<TierResolution, Error> {
        let tiers = e
            .storage()
            .persistent()
            .get::<Key, Vec<Tier>>(&Key::Tiers(key_id.clone()))
            .ok_or(Error::NotInitialized)?;
        let volume = current_volume(&e, &key_id, &wallet);
        Ok(resolve_tier_from_volume(&tiers, volume))
    }

    /// Records a buy for `(key_id, wallet)`, rolls the 24h volume bucket,
    /// resolves the tier, applies its `fee_bps` to `amount`, and emits
    /// `fee_tier_applied`. Returns the applied fee.
    ///
    /// # Authorization
    ///
    /// `wallet` must authorize the call.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidTier`] if `amount` is negative.
    /// - [`Error::NotInitialized`] if no tiers have been configured for `key_id`.
    /// - [`Error::Overflow`] if volume or fee arithmetic overflows.
    pub fn buy(
        e: Env,
        key_id: Address,
        wallet: Address,
        amount: i128,
    ) -> Result<FeeApplied, Error> {
        wallet.require_auth();
        apply_trade(e, key_id, wallet, amount)
    }

    /// Records a sell for `(key_id, wallet)`, rolls the 24h volume bucket,
    /// resolves the tier, applies its `fee_bps` to `amount`, and emits
    /// `fee_tier_applied`. Returns the applied fee.
    ///
    /// # Authorization
    ///
    /// `wallet` must authorize the call.
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidTier`] if `amount` is negative.
    /// - [`Error::NotInitialized`] if no tiers have been configured for `key_id`.
    /// - [`Error::Overflow`] if volume or fee arithmetic overflows.
    pub fn sell(
        e: Env,
        key_id: Address,
        wallet: Address,
        amount: i128,
    ) -> Result<FeeApplied, Error> {
        wallet.require_auth();
        apply_trade(e, key_id, wallet, amount)
    }

    /// Current rolling 24h volume for `(key_id, wallet)` without mutating state.
    pub fn get_volume(e: Env, key_id: Address, wallet: Address) -> i128 {
        current_volume(&e, &key_id, &wallet)
    }

    /// Configured tiers for `key_id` (empty when not initialized).
    pub fn get_tiers(e: Env, key_id: Address) -> Vec<Tier> {
        e.storage()
            .persistent()
            .get::<Key, Vec<Tier>>(&Key::Tiers(key_id))
            .unwrap_or_else(|| Vec::new(&e))
    }
}

/// Validates a tier configuration: non-empty, thresholds strictly ascending
/// (first threshold above zero), and every fee within [0, 10_000] bps.
fn validate_tiers(tiers: &Vec<Tier>) -> Result<(), Error> {
    if tiers.is_empty() {
        return Err(Error::InvalidTier);
    }
    let mut last = 0i128;
    for t in tiers.iter() {
        if t.volume_threshold <= last || t.fee_bps > BPS_DENOMINATOR {
            return Err(Error::InvalidTier);
        }
        last = t.volume_threshold;
    }
    Ok(())
}

/// Returns the rolling 24h volume for `(key_id, wallet)` without mutating
/// state. A bucket older than the window contributes zero volume (decay).
fn current_volume(e: &Env, key_id: &Address, wallet: &Address) -> i128 {
    let now = e.ledger().timestamp();
    let stored: Option<RollingVolume> = e
        .storage()
        .persistent()
        .get(&Key::Volume(key_id.clone(), wallet.clone()));
    let Some(v) = stored else {
        return 0;
    };
    if now.saturating_sub(v.window_start) >= WINDOW {
        return 0;
    }
    v.volume_24h
}

/// Adds `amount` to the rolling 24h bucket for `(key_id, wallet)`, resetting
/// the bucket when the window has elapsed so trades older than 24h drop out,
/// and persists the result.
fn record_volume(e: &Env, key_id: Address, wallet: Address, amount: i128) -> Result<i128, Error> {
    let now = e.ledger().timestamp();
    let mut v: RollingVolume = e
        .storage()
        .persistent()
        .get(&Key::Volume(key_id.clone(), wallet.clone()))
        .unwrap_or(RollingVolume {
            volume_24h: 0,
            window_start: now,
        });
    if now.saturating_sub(v.window_start) >= WINDOW {
        v = RollingVolume {
            volume_24h: 0,
            window_start: now,
        };
    }
    v.volume_24h = v.volume_24h.checked_add(amount).ok_or(Error::Overflow)?;
    e.storage()
        .persistent()
        .set(&Key::Volume(key_id, wallet), &v);
    Ok(v.volume_24h)
}

/// Resolves the active tier and distance to the next tier from a volume.
fn resolve_tier_from_volume(tiers: &Vec<Tier>, volume: i128) -> TierResolution {
    let mut fee_bps = 0u32;
    for t in tiers.iter() {
        if volume >= t.volume_threshold {
            fee_bps = t.fee_bps;
        }
    }
    let volume_to_next_tier = tiers
        .iter()
        .find(|t| t.volume_threshold > volume)
        .map(|t| t.volume_threshold - volume);
    TierResolution {
        fee_bps,
        volume_to_next_tier,
    }
}

/// Records the trade volume, resolves the tier, applies its fee, and emits
/// `fee_tier_applied` with the wallet, applied fee_bps and volume_24h.
fn apply_trade(
    e: Env,
    key_id: Address,
    wallet: Address,
    amount: i128,
) -> Result<FeeApplied, Error> {
    if amount < 0 {
        return Err(Error::InvalidTier);
    }
    let tiers = e
        .storage()
        .persistent()
        .get::<Key, Vec<Tier>>(&Key::Tiers(key_id.clone()))
        .ok_or(Error::NotInitialized)?;
    let volume = record_volume(&e, key_id.clone(), wallet.clone(), amount)?;
    let resolution = resolve_tier_from_volume(&tiers, volume);
    let fee_amount = amount
        .checked_mul(resolution.fee_bps as i128)
        .and_then(|gross| gross.checked_div(BPS_DENOMINATOR as i128))
        .ok_or(Error::Overflow)?;
    emit_fee_tier_applied(&e, key_id, wallet, resolution.fee_bps, volume);
    Ok(FeeApplied {
        fee_bps: resolution.fee_bps,
        fee_amount,
        volume_24h: volume,
    })
}

fn emit_fee_tier_applied(
    e: &Env,
    key_id: Address,
    wallet: Address,
    fee_bps: u32,
    volume_24h: i128,
) {
    e.events().publish(
        (
            Symbol::new(e, FEE_TIER_APPLIED_EVENT),
            key_id.clone(),
            wallet.clone(),
        ),
        FeeTierApplied {
            key_id,
            wallet,
            fee_bps,
            volume_24h,
        },
    );
}
