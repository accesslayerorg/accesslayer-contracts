#![cfg_attr(
    not(test),
    deny(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)
)]

//! P2P atomic swaps (#1072), snapshot dividends (#1186), streaming payouts
//! (#1250) and a staleness-guarded oracle reader (#1251).
//!
//! Each feature is a standalone contract. Keys and payout assets are token
//! contracts, so every transfer goes through the standard token interface.

use soroban_sdk::{contract, contractclient, contractimpl, contracttype, Address, Env, Symbol};

use crate::ContractError;
use common::math::{checked_add, checked_mul_div, RoundingDirection};

fn emit<T, D>(env: &Env, name: &str, topic: T, data: D)
where
    T: soroban_sdk::IntoVal<Env, soroban_sdk::Val>,
    D: soroban_sdk::IntoVal<Env, soroban_sdk::Val>,
{
    env.events().publish((Symbol::new(env, name), topic), data);
}

// ═══════════════════════════════════════════════════════════════════════════════
// 1. ATOMIC P2P KEY SWAP (#1072)
// ═══════════════════════════════════════════════════════════════════════════════

/// Proposals can be accepted for one hour after they are made.
pub const SWAP_EXPIRY_SECS: u64 = 3_600;

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SwapProposal {
    pub proposer: Address,
    pub counterparty: Address,
    pub offered_key: Address,
    pub offered_amount: i128,
    pub requested_key: Address,
    pub requested_amount: i128,
    pub expires_at: u64,
}

#[derive(Clone)]
#[contracttype]
pub enum SwapKey {
    NextId,
    Proposal(u32),
}

pub mod swap_contract {
    use super::*;

    #[contract]
    pub struct KeySwapContract;

    #[contractimpl]
    impl KeySwapContract {
        /// Lock `offered_amount` of `offered_key` in escrow and propose a swap
        /// that only `counterparty` can accept.
        pub fn propose_swap(
            env: Env,
            proposer: Address,
            offered_key: Address,
            offered_amount: i128,
            requested_key: Address,
            requested_amount: i128,
            counterparty: Address,
        ) -> Result<u32, ContractError> {
            proposer.require_auth();
            if offered_amount <= 0 || requested_amount <= 0 {
                return Err(ContractError::NotPositiveAmount);
            }
            if proposer == counterparty {
                return Err(ContractError::SelfTransfer);
            }

            common::transfer_exact(
                &env,
                &offered_key,
                &proposer,
                &env.current_contract_address(),
                offered_amount,
            )
            .map_err(|_| ContractError::UnsupportedToken)?;

            let id: u32 = env
                .storage()
                .instance()
                .get(&SwapKey::NextId)
                .unwrap_or(0u32)
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
            env.storage().instance().set(&SwapKey::NextId, &id);
            let proposal = SwapProposal {
                proposer: proposer.clone(),
                counterparty: counterparty.clone(),
                offered_key: offered_key.clone(),
                offered_amount,
                requested_key: requested_key.clone(),
                requested_amount,
                expires_at: env
                    .ledger()
                    .timestamp()
                    .checked_add(SWAP_EXPIRY_SECS)
                    .ok_or(ContractError::Overflow)?,
            };
            env.storage()
                .persistent()
                .set(&SwapKey::Proposal(id), &proposal);

            emit(
                &env,
                "SwapProposed",
                id,
                (
                    proposer,
                    counterparty,
                    offered_key,
                    offered_amount,
                    requested_key,
                    requested_amount,
                ),
            );
            Ok(id)
        }

        /// Counterparty-only. Moves both legs in one call: requested amount to
        /// the proposer, escrowed offered amount to the counterparty.
        pub fn accept_swap(
            env: Env,
            caller: Address,
            proposal_id: u32,
        ) -> Result<(), ContractError> {
            caller.require_auth();
            let p = Self::get_swap(env.clone(), proposal_id)?;
            if caller != p.counterparty {
                return Err(ContractError::Unauthorized);
            }
            if env.ledger().timestamp() >= p.expires_at {
                return Err(ContractError::DeadlinePassed);
            }

            env.storage()
                .persistent()
                .remove(&SwapKey::Proposal(proposal_id));
            common::transfer_exact(
                &env,
                &p.requested_key,
                &p.counterparty,
                &p.proposer,
                p.requested_amount,
            )
            .map_err(|_| ContractError::UnsupportedToken)?;
            common::transfer_exact(
                &env,
                &p.offered_key,
                &env.current_contract_address(),
                &p.counterparty,
                p.offered_amount,
            )
            .map_err(|_| ContractError::UnsupportedToken)?;

            emit(
                &env,
                "SwapExecuted",
                proposal_id,
                (
                    p.proposer,
                    p.counterparty,
                    p.offered_amount,
                    p.requested_amount,
                ),
            );
            Ok(())
        }

        /// Proposer-only before expiry. Once the proposal has expired anyone may
        /// call it, and the escrow always returns to the proposer.
        pub fn cancel_swap(
            env: Env,
            caller: Address,
            proposal_id: u32,
        ) -> Result<(), ContractError> {
            caller.require_auth();
            let p = Self::get_swap(env.clone(), proposal_id)?;
            if caller != p.proposer && env.ledger().timestamp() < p.expires_at {
                return Err(ContractError::Unauthorized);
            }

            env.storage()
                .persistent()
                .remove(&SwapKey::Proposal(proposal_id));
            common::transfer_exact(
                &env,
                &p.offered_key,
                &env.current_contract_address(),
                &p.proposer,
                p.offered_amount,
            )
            .map_err(|_| ContractError::UnsupportedToken)?;

            emit(
                &env,
                "SwapCancelled",
                proposal_id,
                (p.proposer, p.offered_amount),
            );
            Ok(())
        }

        pub fn get_swap(env: Env, proposal_id: u32) -> Result<SwapProposal, ContractError> {
            env.storage()
                .persistent()
                .get(&SwapKey::Proposal(proposal_id))
                .ok_or(ContractError::ProposalNotFound)
        }
    }
}

pub use swap_contract::{KeySwapContract, KeySwapContractClient};

// ═══════════════════════════════════════════════════════════════════════════════
// 2. STREAMING CREATOR PAYOUTS (#1250)
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PayoutStream {
    pub creator: Address,
    pub key_id: Address,
    pub rate_per_ledger: i128,
    pub cap: i128,
    pub funded: i128,
    pub withdrawn: i128,
    /// Accrual checkpointed at `last_ledger` (or at pause time).
    pub accrued: i128,
    pub last_ledger: u32,
    pub paused: bool,
}

#[derive(Clone)]
#[contracttype]
pub enum StreamKey {
    Admin,
    Token,
    NextId,
    Stream(u32),
}

pub mod stream_contract {
    use super::*;

    #[contract]
    pub struct PayoutStreamContract;

    fn accrued_now(env: &Env, s: &PayoutStream) -> Result<i128, ContractError> {
        if s.paused {
            return Ok(s.accrued);
        }
        let elapsed = i128::from(env.ledger().sequence().saturating_sub(s.last_ledger));
        let newly_accrued = s
            .rate_per_ledger
            .checked_mul(elapsed)
            .ok_or(ContractError::Overflow)?;
        checked_add(s.accrued, newly_accrued).map_err(|_| ContractError::Overflow)
    }

    fn require_admin(env: &Env, admin: &Address) -> Result<(), ContractError> {
        admin.require_auth();
        let stored: Address = env
            .storage()
            .instance()
            .get(&StreamKey::Admin)
            .ok_or(ContractError::Unauthorized)?;
        if &stored != admin {
            return Err(ContractError::Unauthorized);
        }
        Ok(())
    }

    #[contractimpl]
    impl PayoutStreamContract {
        /// One-time setup: `admin` may pause/resume, `token` is the payout asset.
        pub fn init_stream(env: Env, admin: Address, token: Address) -> Result<(), ContractError> {
            if env.storage().instance().has(&StreamKey::Admin) {
                return Err(ContractError::AlreadyInitialized);
            }
            admin.require_auth();
            env.storage().instance().set(&StreamKey::Admin, &admin);
            env.storage().instance().set(&StreamKey::Token, &token);
            Ok(())
        }

        pub fn create_stream(
            env: Env,
            creator: Address,
            key_id: Address,
            rate_per_ledger: i128,
            cap: i128,
        ) -> Result<u32, ContractError> {
            creator.require_auth();
            if rate_per_ledger <= 0 || cap <= 0 {
                return Err(ContractError::NotPositiveAmount);
            }
            let id: u32 = env
                .storage()
                .instance()
                .get(&StreamKey::NextId)
                .unwrap_or(0u32)
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
            env.storage().instance().set(&StreamKey::NextId, &id);
            env.storage().persistent().set(
                &StreamKey::Stream(id),
                &PayoutStream {
                    creator: creator.clone(),
                    key_id: key_id.clone(),
                    rate_per_ledger,
                    cap,
                    funded: 0,
                    withdrawn: 0,
                    accrued: 0,
                    last_ledger: env.ledger().sequence(),
                    paused: false,
                },
            );
            emit(
                &env,
                "stream_created",
                id,
                (creator, key_id, rate_per_ledger, cap),
            );
            Ok(id)
        }

        /// Credit the stream; raises `cap` if funding exceeds it. Elapsed
        /// accrual is untouched.
        pub fn fund_stream(
            env: Env,
            payer: Address,
            stream_id: u32,
            amount: i128,
        ) -> Result<(), ContractError> {
            payer.require_auth();
            if amount <= 0 {
                return Err(ContractError::NotPositiveAmount);
            }
            let mut s = Self::stream_info(env.clone(), stream_id)?;
            let token: Address = env.storage().instance().get(&StreamKey::Token).unwrap();
            common::transfer_exact(
                &env,
                &token,
                &payer,
                &env.current_contract_address(),
                amount,
            )
            .map_err(|_| ContractError::UnsupportedToken)?;
            s.funded = checked_add(s.funded, amount).map_err(|_| ContractError::Overflow)?;
            s.cap = s.cap.max(s.funded);
            env.storage()
                .persistent()
                .set(&StreamKey::Stream(stream_id), &s);
            emit(&env, "stream_funded", stream_id, (payer, amount));
            Ok(())
        }

        /// `min(accrued, cap, funded) - withdrawn`.
        pub fn claimable(env: Env, stream_id: u32) -> Result<i128, ContractError> {
            let s = Self::stream_info(env.clone(), stream_id)?;
            let vested = accrued_now(&env, &s)?.min(s.cap).min(s.funded);
            Ok(vested
                .checked_sub(s.withdrawn)
                .ok_or(ContractError::Overflow)?
                .max(0))
        }

        pub fn withdraw(
            env: Env,
            creator: Address,
            stream_id: u32,
            amount: i128,
        ) -> Result<(), ContractError> {
            creator.require_auth();
            let mut s = Self::stream_info(env.clone(), stream_id)?;
            if creator != s.creator {
                return Err(ContractError::Unauthorized);
            }
            if amount <= 0 {
                return Err(ContractError::NotPositiveAmount);
            }
            if amount > Self::claimable(env.clone(), stream_id)? {
                return Err(ContractError::InsufficientBalance);
            }
            s.withdrawn = checked_add(s.withdrawn, amount).map_err(|_| ContractError::Overflow)?;
            env.storage()
                .persistent()
                .set(&StreamKey::Stream(stream_id), &s);
            let token: Address = env.storage().instance().get(&StreamKey::Token).unwrap();
            common::transfer_exact(
                &env,
                &token,
                &env.current_contract_address(),
                &creator,
                amount,
            )
            .map_err(|_| ContractError::UnsupportedToken)?;
            emit(&env, "stream_withdrawn", stream_id, (creator, amount));
            Ok(())
        }

        /// Freeze accrual; the balance accrued so far is preserved.
        pub fn pause_stream(env: Env, admin: Address, stream_id: u32) -> Result<(), ContractError> {
            require_admin(&env, &admin)?;
            let mut s = Self::stream_info(env.clone(), stream_id)?;
            if !s.paused {
                s.accrued = accrued_now(&env, &s)?;
                s.paused = true;
                env.storage()
                    .persistent()
                    .set(&StreamKey::Stream(stream_id), &s);
            }
            Ok(())
        }

        /// Restart accrual from the current ledger.
        pub fn resume_stream(
            env: Env,
            admin: Address,
            stream_id: u32,
        ) -> Result<(), ContractError> {
            require_admin(&env, &admin)?;
            let mut s = Self::stream_info(env.clone(), stream_id)?;
            if s.paused {
                s.last_ledger = env.ledger().sequence();
                s.paused = false;
                env.storage()
                    .persistent()
                    .set(&StreamKey::Stream(stream_id), &s);
            }
            Ok(())
        }

        pub fn stream_info(env: Env, stream_id: u32) -> Result<PayoutStream, ContractError> {
            env.storage()
                .persistent()
                .get(&StreamKey::Stream(stream_id))
                .ok_or(ContractError::NotRegistered)
        }
    }
}

pub use stream_contract::{PayoutStreamContract, PayoutStreamContractClient};

// ═══════════════════════════════════════════════════════════════════════════════
// 3. ORACLE STALENESS GUARD WITH FALLBACK AND DEVIATION CHECK (#1251)
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceData {
    pub price: i128,
    /// Ledger sequence at which `price` was last updated.
    pub ledger: u32,
}

/// Interface every price feed must expose.
#[contractclient(name = "PriceFeedClient")]
pub trait PriceFeed {
    fn price(env: Env, asset: Address) -> PriceData;
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct OracleConfig {
    pub primary: Address,
    pub fallback: Option<Address>,
    pub max_age_ledgers: u32,
    pub max_deviation_bps: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum PriceSource {
    Primary,
    Fallback,
    Unavailable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct OracleStatus {
    pub primary_age: u32,
    pub fallback_age: Option<u32>,
    pub source: PriceSource,
}

/// Bounds applied to every source switch (#1394).
///
/// `switch_cooldown_ledgers` is the minimum number of ledgers between two
/// switches. `hysteresis_ledgers` widens the band around `max_age_ledgers`:
/// leaving the primary requires the primary to be *older* than the band, and
/// returning to it requires the primary to be *younger* than the band.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FailoverPolicy {
    pub switch_cooldown_ledgers: u32,
    pub hysteresis_ledgers: u32,
}

impl Default for FailoverPolicy {
    fn default() -> Self {
        Self {
            switch_cooldown_ledgers: 5,
            hysteresis_ledgers: 2,
        }
    }
}

/// Committed source for one asset and the ledger of its last switch.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct OracleSourceState {
    pub source: PriceSource,
    pub switched_at_ledger: u32,
}

impl Default for OracleSourceState {
    fn default() -> Self {
        Self {
            source: PriceSource::Primary,
            switched_at_ledger: 0,
        }
    }
}

#[derive(Clone)]
#[contracttype]
pub enum OracleKey {
    Admin,
    Config,
    // New keys are appended so existing Admin/Config storage is unaffected.
    FailoverPolicy,
    SourceState(Address),
}

fn failover_policy(env: &Env) -> FailoverPolicy {
    env.storage()
        .instance()
        .get(&OracleKey::FailoverPolicy)
        .unwrap_or_default()
}

fn source_state(env: &Env, asset: &Address) -> OracleSourceState {
    env.storage()
        .persistent()
        .get(&OracleKey::SourceState(asset.clone()))
        .unwrap_or_default()
}

/// Pure source selection used by both `get_price` and `oracle_status`. The
/// committed source is kept while it is healthy; switches require both the
/// hysteresis band and the cooldown to be satisfied. No wall-clock is used.
fn select_source(
    cfg: &OracleConfig,
    policy: &FailoverPolicy,
    state: &OracleSourceState,
    primary_age: u32,
    fallback_fresh: bool,
    cooldown_elapsed: bool,
) -> PriceSource {
    let primary_fresh = primary_age <= cfg.max_age_ledgers;
    if !primary_fresh && !fallback_fresh {
        return PriceSource::Unavailable;
    }
    // With no usable fallback there is nothing to switch to.
    if primary_fresh && !fallback_fresh {
        return PriceSource::Primary;
    }

    match state.source {
        PriceSource::Fallback => {
            if primary_age
                <= cfg
                    .max_age_ledgers
                    .saturating_sub(policy.hysteresis_ledgers)
                && cooldown_elapsed
            {
                PriceSource::Primary
            } else {
                PriceSource::Fallback
            }
        }
        _ => {
            if primary_fresh {
                PriceSource::Primary
            } else if primary_age
                > cfg
                    .max_age_ledgers
                    .saturating_add(policy.hysteresis_ledgers)
                && cooldown_elapsed
            {
                PriceSource::Fallback
            } else {
                PriceSource::Primary
            }
        }
    }
}

pub mod oracle_guard_contract {
    use super::*;

    #[contract]
    pub struct OracleGuardContract;

    /// (price, age in ledgers)
    fn read(env: &Env, feed: &Address, asset: &Address) -> (i128, u32) {
        let d = PriceFeedClient::new(env, feed).price(asset);
        (d.price, env.ledger().sequence().saturating_sub(d.ledger))
    }

    fn config(env: &Env) -> Result<OracleConfig, ContractError> {
        env.storage()
            .instance()
            .get(&OracleKey::Config)
            .ok_or(ContractError::OraclePriceNotSet)
    }

    #[contractimpl]
    impl OracleGuardContract {
        pub fn init_oracle(env: Env, admin: Address) -> Result<(), ContractError> {
            if env.storage().instance().has(&OracleKey::Admin) {
                return Err(ContractError::AlreadyInitialized);
            }
            admin.require_auth();
            env.storage().instance().set(&OracleKey::Admin, &admin);
            Ok(())
        }

        pub fn set_oracle_config(
            env: Env,
            admin: Address,
            primary: Address,
            fallback: Option<Address>,
            max_age_ledgers: u32,
            max_deviation_bps: u32,
        ) -> Result<(), ContractError> {
            admin.require_auth();
            let stored: Option<Address> = env.storage().instance().get(&OracleKey::Admin);
            if stored != Some(admin) {
                return Err(ContractError::Unauthorized);
            }
            env.storage().instance().set(
                &OracleKey::Config,
                &OracleConfig {
                    primary,
                    fallback,
                    max_age_ledgers,
                    max_deviation_bps,
                },
            );
            Ok(())
        }

        /// Sets the cooldown/hysteresis bounds for future source switches.
        /// Existing committed sources are left untouched.
        pub fn set_failover_policy(
            env: Env,
            admin: Address,
            policy: FailoverPolicy,
        ) -> Result<(), ContractError> {
            admin.require_auth();
            let stored: Option<Address> = env.storage().instance().get(&OracleKey::Admin);
            if stored != Some(admin) {
                return Err(ContractError::Unauthorized);
            }
            env.storage()
                .instance()
                .set(&OracleKey::FailoverPolicy, &policy);
            Ok(())
        }

        /// Fresh primary wins after a deviation check; a primary outside the
        /// hysteresis band falls back to a fresh secondary; both stale reverts
        /// with `StalePrice`. A switch inside the cooldown/hysteresis window is
        /// rejected with `OracleTransitionBlocked` instead of oscillating or
        /// silently serving stale data.
        pub fn get_price(env: Env, asset: Address) -> Result<i128, ContractError> {
            let cfg = config(&env)?;
            let policy = failover_policy(&env);
            let mut state = source_state(&env, &asset);
            let seq = env.ledger().sequence();

            let (p, p_age) = read(&env, &cfg.primary, &asset);
            let fb = cfg.fallback.as_ref().map(|f| read(&env, f, &asset));
            let fallback_fresh = fb
                .as_ref()
                .is_some_and(|(_, age)| *age <= cfg.max_age_ledgers);
            let cooldown_elapsed =
                seq.saturating_sub(state.switched_at_ledger) >= policy.switch_cooldown_ledgers;

            let source = select_source(
                &cfg,
                &policy,
                &state,
                p_age,
                fallback_fresh,
                cooldown_elapsed,
            );
            if source == PriceSource::Unavailable {
                return Err(ContractError::StalePrice);
            }
            if source != state.source && !cooldown_elapsed {
                return Err(ContractError::OracleTransitionBlocked);
            }

            let (price, used_age) = if source == PriceSource::Primary {
                (p, p_age)
            } else {
                // `select_source` only chooses Fallback when a fresh fallback exists.
                let (f, f_age) = fb.ok_or(ContractError::StalePrice)?;
                (f, f_age)
            };
            // Never serve a stale committed source just because a switch was
            // blocked: surface the blocked transition as an explicit error.
            if used_age > cfg.max_age_ledgers {
                return Err(ContractError::OracleTransitionBlocked);
            }

            if source == PriceSource::Primary && fallback_fresh {
                let f = fb.ok_or(ContractError::StalePrice)?.0;
                let deviation_exceeded = if f == 0 {
                    p != 0
                } else {
                    let difference = p
                        .checked_sub(f)
                        .and_then(i128::checked_abs)
                        .ok_or(ContractError::Overflow)?;
                    let fallback_magnitude = f.checked_abs().ok_or(ContractError::Overflow)?;
                    let deviation_bps = checked_mul_div(
                        &env,
                        difference,
                        10_000,
                        fallback_magnitude,
                        RoundingDirection::Down,
                    )
                    .map_err(|_| ContractError::Overflow)?;
                    deviation_bps > i128::from(cfg.max_deviation_bps)
                };
                if deviation_exceeded {
                    return Err(ContractError::PriceDeviation);
                }
            }

            if source != state.source {
                state.source = source;
                state.switched_at_ledger = seq;
                env.storage()
                    .persistent()
                    .set(&OracleKey::SourceState(asset.clone()), &state);
                let event = if source == PriceSource::Fallback {
                    "oracle_fallback_used"
                } else {
                    "oracle_primary_resumed"
                };
                emit(&env, event, asset, (price, p_age, used_age));
            }
            Ok(price)
        }

        /// Feed ages and the source `get_price` would use under the committed
        /// failover state. Read-only: it never advances the source state.
        pub fn oracle_status(env: Env, asset: Address) -> Result<OracleStatus, ContractError> {
            let cfg = config(&env)?;
            let policy = failover_policy(&env);
            let state = source_state(&env, &asset);
            let (_, primary_age) = read(&env, &cfg.primary, &asset);
            let fallback_age = cfg.fallback.as_ref().map(|f| read(&env, f, &asset).1);
            let fallback_fresh = fallback_age.is_some_and(|a| a <= cfg.max_age_ledgers);
            let cooldown_elapsed = env
                .ledger()
                .sequence()
                .saturating_sub(state.switched_at_ledger)
                >= policy.switch_cooldown_ledgers;
            let source = select_source(
                &cfg,
                &policy,
                &state,
                primary_age,
                fallback_fresh,
                cooldown_elapsed,
            );
            Ok(OracleStatus {
                primary_age,
                fallback_age,
                source,
            })
        }

        pub fn get_failover_policy(env: Env) -> FailoverPolicy {
            failover_policy(&env)
        }

        /// Committed source and last switch ledger (read-only).
        pub fn get_source_state(env: Env, asset: Address) -> OracleSourceState {
            source_state(&env, &asset)
        }

        pub fn get_oracle_config(env: Env) -> Result<OracleConfig, ContractError> {
            config(&env)
        }
    }
}

pub use oracle_guard_contract::{OracleGuardContract, OracleGuardContractClient};
