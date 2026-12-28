#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, Symbol, Vec,
};

#[cfg(test)]
mod test;

pub use common::keys::twap_oracle_contract::DataKey;

/// Supported TWAP calculation windows in seconds.
pub const WINDOW_1H: u64 = 3_600;
pub const WINDOW_4H: u64 = 14_400;
pub const WINDOW_24H: u64 = 86_400;

/// Default minimum observation window in seconds (1 hour).
/// Requests for a window shorter than this are rejected with `UnsupportedWindow`.
pub const DEFAULT_MIN_WINDOW_SECONDS: u64 = WINDOW_1H;

/// Default minimum observation count guard before TWAP calculation is considered valid.
pub const DEFAULT_MIN_OBSERVATIONS: u32 = 2;

/// Default maximum retention window (24 hours) for pruning historical observations.
pub const DEFAULT_MAX_WINDOW_SECONDS: u64 = 86_400;

/// Default persistent storage TTL thresholds (~30 days).
pub const ORACLE_TTL_THRESHOLD: u32 = 100_000;
pub const ORACLE_TTL_EXTEND_TO: u32 = 518_400;

/// Errors returned by the TWAP oracle contract.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum TwapOracleError {
    /// Returned when minimum observation count threshold is not met or window is invalid.
    #[allow(non_camel_case_types)]
    TWAPInvalid = 1,
    /// Swap price must be strictly positive.
    NotPositiveAmount = 2,
    /// Requested window is outside the supported range or zero.
    UnsupportedWindow = 3,
    /// Caller is not authorized to perform this operation.
    Unauthorized = 4,
    /// Numerical calculation resulted in an arithmetic overflow.
    ArithmeticOverflow = 5,
    /// Smart contract is already initialized with an admin.
    AlreadyInitialized = 6,
}

impl TwapOracleError {
    #[allow(non_upper_case_globals)]
    pub const TwapInvalid: Self = Self::TWAPInvalid;
}

pub type ContractError = TwapOracleError;

/// A single price-time observation recorded during bonding curve swap execution.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TwapObservation {
    /// Ledger timestamp when the observation was recorded.
    pub timestamp: u64,
    /// Spot price observed at this timestamp.
    pub price: i128,
    /// Cumulative product of price * elapsed_time up to this observation.
    pub cumulative_price_time: i128,
}

/// Configuration parameters for TWAP calculation and storage retention.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TwapConfig {
    /// Minimum observation count required before TWAP is considered valid.
    pub min_observations: u32,
    /// Maximum time window in seconds beyond which old observations are pruned.
    pub max_window_seconds: u64,
    /// Minimum window in seconds accepted by `get_twap`.
    /// Requests below this are rejected with `UnsupportedWindow`.
    pub min_window_seconds: u64,
}

/// Event payload emitted on each swap recording an updated cumulative price-time value.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TwapUpdatedEvent {
    pub key_id: Address,
    pub price: i128,
    pub cumulative_price_time: i128,
    pub timestamp: u64,
}

/// Event payload emitted when the TWAP oracle protocol admin changes.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TwapAdminUpdatedEvent {
    pub caller: Address,
    pub old_admin: Option<Address>,
    pub new_admin: Address,
}

/// Event payload emitted when a creator key's TWAP config changes.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TwapConfigUpdatedEvent {
    pub admin: Address,
    pub key_id: Address,
    pub old_config: TwapConfig,
    pub new_config: TwapConfig,
}
fn extend_ttl(env: &Env, key: &DataKey) {
    env.storage()
        .persistent()
        .extend_ttl(key, ORACLE_TTL_THRESHOLD, ORACLE_TTL_EXTEND_TO);
}

#[contract]
pub struct TwapOracleContract;

#[contractimpl]
impl TwapOracleContract {
    /// Initializes the TWAP oracle contract with a protocol admin address.
    ///
    /// # Errors
    ///
    /// - `TwapOracleError::AlreadyInitialized` if the contract has already been initialized.
    pub fn initialize(env: Env, admin: Address) -> Result<(), TwapOracleError> {
        let admin_key = DataKey::Admin;
        if env.storage().persistent().has(&admin_key) {
            return Err(TwapOracleError::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().persistent().set(&admin_key, &admin);
        extend_ttl(&env, &admin_key);
        common::events::publish_init(&env, &admin, ());
        Ok(())
    }

    /// Returns the protocol admin address if set.
    pub fn get_admin(env: Env) -> Option<Address> {
        env.storage().persistent().get(&DataKey::Admin)
    }

    /// Updates the protocol admin address. Requires authorization from the current admin.
    ///
    /// # Authorization
    ///
    /// `current_admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `TwapOracleError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
    pub fn set_admin(
        env: Env,
        current_admin: Address,
        new_admin: Address,
    ) -> Result<(), TwapOracleError> {
        current_admin.require_auth();
        let admin_key = DataKey::Admin;
        let stored_admin: Option<Address> = env.storage().persistent().get(&admin_key);
        if let Some(ref admin) = stored_admin {
            if admin != &current_admin {
                return Err(TwapOracleError::Unauthorized);
            }
        }
        env.storage().persistent().set(&admin_key, &new_admin);
        extend_ttl(&env, &admin_key);
        common::events::publish_config_change(
            &env,
            symbol_short!("admin_upd"),
            current_admin.clone(),
            TwapAdminUpdatedEvent {
                caller: current_admin,
                old_admin: stored_admin,
                new_admin,
            },
        );
        Ok(())
    }

    /// Configures the minimum observation count guard and window bounds for a creator key.
    ///
    /// # Parameters
    /// - `min_observations`: must be ≥ 1.
    /// - `min_window_seconds`: must be > 0 and ≤ `max_window_seconds`.
    /// - `max_window_seconds`: must be > 0.
    ///
    /// Requires authorization from the protocol admin.
    ///
    /// # Errors
    ///
    /// - `TwapOracleError::TWAPInvalid` if the operation's required precondition is not satisfied.
    /// - `TwapOracleError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
    pub fn set_config(
        env: Env,
        admin: Address,
        key_id: Address,
        min_observations: u32,
        max_window_seconds: u64,
    ) -> Result<(), TwapOracleError> {
        admin.require_auth();
        let stored_admin: Option<Address> = env.storage().persistent().get(&DataKey::Admin);
        if let Some(expected_admin) = stored_admin {
            if admin != expected_admin {
                return Err(TwapOracleError::Unauthorized);
            }
        }

        if min_observations < 1 || max_window_seconds == 0 {
            return Err(TwapOracleError::TWAPInvalid);
        }

        // Use the default minimum window; callers wanting a custom minimum
        // should use set_config_full.
        let min_window_seconds = DEFAULT_MIN_WINDOW_SECONDS.min(max_window_seconds);

        let old_config = Self::get_config(env.clone(), key_id.clone());
        let config = TwapConfig {
            min_observations,
            max_window_seconds,
            min_window_seconds,
        };
        let config_key = DataKey::Config(key_id.clone());
        env.storage().persistent().set(&config_key, &config);
        extend_ttl(&env, &config_key);
        common::events::publish_config_change(
            &env,
            symbol_short!("cfg_upd"),
            key_id.clone(),
            TwapConfigUpdatedEvent {
                admin,
                key_id,
                old_config,
                new_config: config,
            },
        );
        Ok(())
    }

    /// Full configuration update that also sets the minimum acceptable window.
    ///
    /// - `min_observations` ≥ 1.
    /// - `0 < min_window_seconds ≤ max_window_seconds`.
    ///
    /// Requests to `get_twap` with `window_seconds < min_window_seconds` are
    /// rejected with `UnsupportedWindow` (INV-TWP-001).
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `TwapOracleError::TWAPInvalid` if the operation's required precondition is not satisfied.
    /// - `TwapOracleError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
    pub fn set_config_full(
        env: Env,
        admin: Address,
        key_id: Address,
        min_observations: u32,
        min_window_seconds: u64,
        max_window_seconds: u64,
    ) -> Result<(), TwapOracleError> {
        admin.require_auth();
        let stored_admin: Option<Address> = env.storage().persistent().get(&DataKey::Admin);
        if let Some(expected_admin) = stored_admin {
            if admin != expected_admin {
                return Err(TwapOracleError::Unauthorized);
            }
        }

        if min_observations < 1
            || min_window_seconds == 0
            || max_window_seconds == 0
            || min_window_seconds > max_window_seconds
        {
            return Err(TwapOracleError::TWAPInvalid);
        }

        let old_config = Self::get_config(env.clone(), key_id.clone());
        let config = TwapConfig {
            min_observations,
            max_window_seconds,
            min_window_seconds,
        };
        let config_key = DataKey::Config(key_id.clone());
        env.storage().persistent().set(&config_key, &config);
        extend_ttl(&env, &config_key);
        common::events::publish_config_change(
            &env,
            symbol_short!("cfg_upd"),
            key_id.clone(),
            TwapConfigUpdatedEvent {
                admin,
                key_id,
                old_config,
                new_config: config,
            },
        );
        Ok(())
    }

    /// Returns the active TWAP configuration for a creator key (or default if not customized).
    pub fn get_config(env: Env, key_id: Address) -> TwapConfig {
        env.storage()
            .persistent()
            .get(&DataKey::Config(key_id))
            .unwrap_or(TwapConfig {
                min_observations: DEFAULT_MIN_OBSERVATIONS,
                max_window_seconds: DEFAULT_MAX_WINDOW_SECONDS,
                min_window_seconds: DEFAULT_MIN_WINDOW_SECONDS,
            })
    }

    /// Records price and accumulates `price * elapsed_time` on each bonding curve swap execution.
    ///
    /// - Accumulates cumulative price-time using time elapsed since the previous swap.
    /// - Protects against same-block wash trades by updating spot price without spurious time inflation.
    /// - Prunes observations strictly older than the maximum window boundary (e.g. 24h) to control ledger growth.
    /// - Emits `TWAPUpdated` event carrying updated cumulative values.
    ///
    /// # Errors
    ///
    /// - `TwapOracleError::NotPositiveAmount` if the amount does not satisfy the operation's positivity requirement.
    pub fn record_swap(env: Env, key_id: Address, price: i128) -> Result<i128, TwapOracleError> {
        if price <= 0 {
            return Err(TwapOracleError::NotPositiveAmount);
        }

        let obs_key = DataKey::Observations(key_id.clone());
        let mut observations: Vec<TwapObservation> = env
            .storage()
            .persistent()
            .get(&obs_key)
            .unwrap_or(Vec::new(&env));

        let now = env.ledger().timestamp();
        let config = Self::get_config(env.clone(), key_id.clone());

        let cumulative_price_time: i128;

        if observations.is_empty() {
            cumulative_price_time = 0;
            let first_obs = TwapObservation {
                timestamp: now,
                price,
                cumulative_price_time: 0,
            };
            observations.push_back(first_obs);
        } else {
            let last_idx = observations.len() - 1;
            let last_obs = observations.get(last_idx).unwrap();

            if now == last_obs.timestamp {
                // Same-block swap update (wash trade protection):
                // Update price without time advancement or cumulative inflation.
                cumulative_price_time = last_obs.cumulative_price_time;
                let updated_obs = TwapObservation {
                    timestamp: now,
                    price,
                    cumulative_price_time,
                };
                observations.set(last_idx, updated_obs);
            } else {
                let time_delta = (now.saturating_sub(last_obs.timestamp)) as i128;
                let price_time = last_obs.price.saturating_mul(time_delta);
                cumulative_price_time = last_obs.cumulative_price_time.saturating_add(price_time);

                let new_obs = TwapObservation {
                    timestamp: now,
                    price,
                    cumulative_price_time,
                };
                observations.push_back(new_obs);

                // Storage pruning: prune observations beyond the maximum window boundary
                let cutoff = now.saturating_sub(config.max_window_seconds);
                let mut first_at_or_after = None;
                for (idx, obs) in observations.iter().enumerate() {
                    if obs.timestamp >= cutoff {
                        first_at_or_after = Some(idx);
                        break;
                    }
                }

                let keep_from_idx = match first_at_or_after {
                    Some(idx) => idx.saturating_sub(1),
                    None => (observations.len().saturating_sub(2)) as usize,
                };

                if keep_from_idx > 0 {
                    let mut pruned = Vec::new(&env);
                    for (idx, obs) in observations.iter().enumerate() {
                        if idx >= keep_from_idx {
                            pruned.push_back(obs);
                        }
                    }
                    observations = pruned;
                }
            }
        }

        env.storage().persistent().set(&obs_key, &observations);
        extend_ttl(&env, &obs_key);

        env.events().publish(
            (Symbol::new(&env, "TWAPUpdated"), key_id.clone()),
            TwapUpdatedEvent {
                key_id,
                price,
                cumulative_price_time,
                timestamp: now,
            },
        );

        Ok(cumulative_price_time)
    }

    /// Compatibility alias for `record_swap`.
    pub fn record_trade(env: Env, key_id: Address, price: i128) -> Result<i128, TwapOracleError> {
        Self::record_swap(env, key_id, price)
    }

    /// Compatibility alias for `record_swap`.
    pub fn update(env: Env, key_id: Address, price: i128) -> Result<i128, TwapOracleError> {
        Self::record_swap(env, key_id, price)
    }

    /// Returns TWAP for the requested window in seconds (e.g. 1h = 3600, 4h = 14400, 24h = 86400).
    ///
    /// # Validation (INV-TWP-001)
    /// - `window_seconds == 0` → `TWAPInvalid` (unchanged behaviour).
    /// - `window_seconds < config.min_window_seconds` → `UnsupportedWindow`.
    /// - `window_seconds > config.max_window_seconds` → `UnsupportedWindow`.
    ///
    /// # Coverage check (INV-TWP-002)
    /// The oldest retained observation must pre-date `now − window_seconds`.
    /// If the available history does not span the full window, `TWAPInvalid`
    /// is returned so callers receive an explicit error instead of a silently
    /// under-sampled estimate.
    ///
    /// # Minimum observation count
    /// At least `config.min_observations` distinct observations must exist
    /// before the TWAP is considered valid.
    ///
    /// # Errors
    ///
    /// - `TwapOracleError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
    pub fn get_twap(
        env: Env,
        key_id: Address,
        window_seconds: u64,
    ) -> Result<i128, TwapOracleError> {
        if window_seconds == 0 {
            return Err(TwapOracleError::TWAPInvalid);
        }

        let config = Self::get_config(env.clone(), key_id.clone());

        // INV-TWP-001: reject windows outside [min, max].
        if window_seconds < config.min_window_seconds || window_seconds > config.max_window_seconds
        {
            return Err(TwapOracleError::UnsupportedWindow);
        }

        let obs_key = DataKey::Observations(key_id.clone());
        let observations: Vec<TwapObservation> = env
            .storage()
            .persistent()
            .get(&obs_key)
            .ok_or(TwapOracleError::TWAPInvalid)?;

        // Minimum observation count guard before TWAP is considered valid
        if observations.len() < config.min_observations {
            return Err(TwapOracleError::TWAPInvalid);
        }

        let now = env.ledger().timestamp();
        let latest_obs = observations.get(observations.len() - 1).unwrap();
        if now < latest_obs.timestamp {
            return Err(TwapOracleError::TWAPInvalid);
        }

        let target_time = now.saturating_sub(window_seconds);

        // INV-TWP-002: history must cover the full requested window.
        let first_obs = observations.get(0).unwrap();
        if first_obs.timestamp > target_time {
            return Err(TwapOracleError::TWAPInvalid);
        }

        // Compute cumulative price-time at `now` by projecting the last
        // recorded observation forward.  Use checked arithmetic throughout
        // to avoid silent overflow (INV-TWP-003 coverage).
        let latest_delta = (now.saturating_sub(latest_obs.timestamp)) as i128;
        let latest_price_time = latest_obs
            .price
            .checked_mul(latest_delta)
            .ok_or(TwapOracleError::ArithmeticOverflow)?;
        let latest_cumulative = latest_obs
            .cumulative_price_time
            .checked_add(latest_price_time)
            .ok_or(TwapOracleError::ArithmeticOverflow)?;

        // Compute cumulative price-time at `target_time` by finding the
        // bracketing observations and interpolating.
        let target_cumulative = {
            // Walk backwards to find the last observation at or before target_time.
            let mut found: Option<TwapObservation> = None;
            // We iterate via indices to satisfy the borrow checker with Soroban Vec.
            for i in (0..observations.len()).rev() {
                let obs = observations.get(i).unwrap();
                if obs.timestamp <= target_time {
                    found = Some(observations.get(i).unwrap());
                    break;
                }
            }
            match found {
                Some(obs) => {
                    let delta = (target_time.saturating_sub(obs.timestamp)) as i128;
                    let price_time = obs
                        .price
                        .checked_mul(delta)
                        .ok_or(TwapOracleError::ArithmeticOverflow)?;
                    obs.cumulative_price_time
                        .checked_add(price_time)
                        .ok_or(TwapOracleError::ArithmeticOverflow)?
                }
                None => {
                    // target_time predates every stored observation; already
                    // rejected by the INV-TWP-002 coverage check above, so this
                    // branch is unreachable, but return an error defensively.
                    return Err(TwapOracleError::TWAPInvalid);
                }
            }
        };

        let total_time = window_seconds as i128;
        if total_time <= 0 {
            return Ok(latest_obs.price);
        }

        let numerator = latest_cumulative
            .checked_sub(target_cumulative)
            .ok_or(TwapOracleError::ArithmeticOverflow)?;
        let twap = numerator
            .checked_div(total_time)
            .ok_or(TwapOracleError::ArithmeticOverflow)?;

        Ok(twap)
    }

    /// Returns the 1-hour TWAP (3,600 seconds).
    pub fn get_twap_1h(env: Env, key_id: Address) -> Result<i128, TwapOracleError> {
        Self::get_twap(env, key_id, WINDOW_1H)
    }

    /// Returns the 4-hour TWAP (14,400 seconds).
    pub fn get_twap_4h(env: Env, key_id: Address) -> Result<i128, TwapOracleError> {
        Self::get_twap(env, key_id, WINDOW_4H)
    }

    /// Returns the 24-hour TWAP (86,400 seconds).
    pub fn get_twap_24h(env: Env, key_id: Address) -> Result<i128, TwapOracleError> {
        Self::get_twap(env, key_id, WINDOW_24H)
    }

    /// Returns all stored observations for a creator key.
    pub fn get_observations(env: Env, key_id: Address) -> Vec<TwapObservation> {
        let obs_key = DataKey::Observations(key_id);
        env.storage()
            .persistent()
            .get(&obs_key)
            .unwrap_or(Vec::new(&env))
    }

    /// Returns the number of stored observations for a creator key.
    pub fn get_observation_count(env: Env, key_id: Address) -> u32 {
        let obs_key = DataKey::Observations(key_id);
        env.storage()
            .persistent()
            .get::<DataKey, Vec<TwapObservation>>(&obs_key)
            .map(|obs| obs.len())
            .unwrap_or(0)
    }

    /// Returns the latest recorded spot price for a creator key.
    ///
    /// # Errors
    ///
    /// - `TwapOracleError::TWAPInvalid` if the operation's required precondition is not satisfied.
    pub fn get_latest_price(env: Env, key_id: Address) -> Result<i128, TwapOracleError> {
        let obs_key = DataKey::Observations(key_id);
        let observations: Vec<TwapObservation> = env
            .storage()
            .persistent()
            .get(&obs_key)
            .ok_or(TwapOracleError::TWAPInvalid)?;
        if observations.is_empty() {
            return Err(TwapOracleError::TWAPInvalid);
        }
        let last_obs = observations.get(observations.len() - 1).unwrap();
        Ok(last_obs.price)
    }

    /// Returns the current cumulative price-time for a creator key at the current ledger timestamp.
    ///
    /// # Errors
    ///
    /// - `TwapOracleError::TWAPInvalid` if the operation's required precondition is not satisfied.
    pub fn get_cumulative_price_time(env: Env, key_id: Address) -> Result<i128, TwapOracleError> {
        let obs_key = DataKey::Observations(key_id);
        let observations: Vec<TwapObservation> = env
            .storage()
            .persistent()
            .get(&obs_key)
            .ok_or(TwapOracleError::TWAPInvalid)?;
        if observations.is_empty() {
            return Err(TwapOracleError::TWAPInvalid);
        }
        let now = env.ledger().timestamp();
        let last_obs = observations.get(observations.len() - 1).unwrap();
        let delta = (now.saturating_sub(last_obs.timestamp)) as i128;
        let cumulative = last_obs
            .cumulative_price_time
            .saturating_add(last_obs.price.saturating_mul(delta));
        Ok(cumulative)
    }
}
