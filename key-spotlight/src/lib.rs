#![no_std]

use common::guard::ReentrancyGuard;
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, Vec};

pub mod events;

// ── Constants ─────────────────────────────────────────────────────────────────

/// One day in seconds.
pub const SECS_PER_DAY: u64 = 86_400;

/// Maximum spotlight duration a single bid may cover.
pub const MAX_DURATION_DAYS: u32 = 30;

/// Minimum bid amount (prevents zero/dust bids).
pub const MIN_BID_AMOUNT: i128 = 1;

/// Default length of a spotlight epoch in ledgers (~7 days at 5s per ledger).
/// Can be overridden by the admin through [`KeySpotlightContract::set_epoch_duration`].
pub const DEFAULT_EPOCH_DURATION_LEDGERS: u32 = 120_960;

// ── Errors ────────────────────────────────────────────────────────────────────

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
/// Contract error variants.
///
/// **IMPORTANT**: append only — never insert or reorder. Discriminants are ABI.
pub enum ContractError {
    /// Admin address has not been set.
    AdminNotSet = 1,
    /// Caller is not the admin.
    Unauthorised = 2,
    /// bid_amount is below the minimum or not greater than the current leader.
    BidTooLow = 3,
    /// duration_days is zero or exceeds MAX_DURATION_DAYS.
    InvalidDuration = 4,
    /// start_time is in the past.
    StartTimeInPast = 5,
    /// Treasury address has not been set.
    TreasuryNotSet = 6,
    /// Arithmetic overflow.
    Overflow = 7,
    /// The slot has already started; no more bids accepted.
    SlotAlreadyStarted = 8,
    /// No spotlight is currently active.
    NoActiveSpotlight = 9,
    /// The spotlight escrow token has not been configured.
    TokenNotSet = 10,
    /// Epoch duration must be greater than zero.
    InvalidEpochDuration = 11,
    /// No epoch exists for this key.
    EpochNotFound = 12,
    /// The epoch has not reached its end ledger yet.
    EpochNotEnded = 13,
    /// The epoch has already been settled.
    EpochAlreadySettled = 14,
    /// The previous epoch is still unsettled; settle it before starting another.
    EpochAlreadyActive = 15,
    /// No bid with the given id exists in the epoch.
    BidNotFound = 16,
    /// The bid has already been cancelled or refunded.
    BidAlreadyClosed = 17,
    /// The epoch is closed for new bids or cancellations.
    EpochEnded = 18,
    /// The token transfer delivered a different amount than expected.
    UnsupportedToken = 19,
}

// ── Storage keys ──────────────────────────────────────────────────────────────

#[derive(Clone, Eq, PartialEq)]
#[contracttype]
pub enum DataKey {
    /// Protocol admin.
    Admin,
    /// Protocol treasury address.
    Treasury,
    /// Leading bid for a slot: `DataKey::SlotLeader(slot_id)`.
    SlotLeader(u64),
    /// All bids for a slot: `DataKey::SlotBids(slot_id)`.
    SlotBids(u64),
    /// Whether a slot has been finalised: `DataKey::SlotFinalised(slot_id)`.
    SlotFinalised(u64),
    /// SEP-41 token used to escrow epoch bids.
    SpotlightToken,
    /// Configured spotlight epoch length in ledgers.
    EpochDurationLedgers,
    /// Latest epoch id opened for a key: `DataKey::CurrentEpochId(key_id)`.
    CurrentEpochId(Address),
    /// Epoch metadata: `DataKey::Epoch(key_id, epoch_id)`.
    Epoch(Address, u64),
    /// All bids for a key epoch: `DataKey::EpochBids(key_id, epoch_id)`.
    EpochBids(Address, u64),
    /// Cumulative spotlight earnings credited to a creator key: `DataKey::CreatorEarnings(key_id)`.
    CreatorEarnings(Address),
    /// Latest spotlight assignment for a key: `DataKey::SpotlightAssignment(key_id)`.
    SpotlightAssignment(Address),
    /// Spotlight assignment produced by a specific epoch: `DataKey::EpochAssignment(key_id, epoch_id)`.
    EpochAssignment(Address, u64),
}

// ── Data types ────────────────────────────────────────────────────────────────

/// A single bid placed on a spotlight slot.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SpotlightBid {
    pub bidder: Address,
    pub key_id: Address,
    pub bid_amount: i128,
    pub duration_days: u32,
}

/// The current leading bid for a slot.
///
/// Duplicates fields from `SpotlightBid` for efficient reads of the winner without
/// scanning the full bids list.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SlotLeader {
    pub slot_id: u64,
    pub bidder: Address,
    pub key_id: Address,
    pub bid_amount: i128,
    pub duration_days: u32,
}

/// View returned by `get_active_spotlight`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ActiveSpotlightView {
    pub key_id: Address,
    pub slot_id: u64,
    pub bid_amount: i128,
    pub duration_days: u32,
    /// Seconds remaining in the active spotlight window (0 if just ended).
    pub remaining_secs: u64,
}

/// A ledger-based spotlight epoch for a single creator key.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SpotlightEpoch {
    pub key_id: Address,
    pub epoch_id: u64,
    pub start_ledger: u32,
    /// Settlement is allowed once `env.ledger().sequence() >= epoch_end_ledger`.
    pub epoch_end_ledger: u32,
    /// Length of this epoch in ledgers; used to compute the next epoch expiry.
    pub duration_ledgers: u32,
    pub settled: bool,
    pub bid_count: u32,
}

/// A single escrowed bid in a key spotlight epoch.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EpochBid {
    pub bid_id: u64,
    pub key_id: Address,
    pub epoch_id: u64,
    pub bidder: Address,
    pub bid_amount: i128,
    /// Ledger sequence at which the bid was recorded (tie-break key).
    pub bid_ledger: u32,
    /// Cancelled bids have already been refunded and cannot win.
    pub cancelled: bool,
    /// Refunded bids have already been paid back and cannot win or be refunded again.
    pub refunded: bool,
}

/// Spotlight assignment written when an epoch settles.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SpotlightAssignment {
    pub key_id: Address,
    pub winner_wallet: Address,
    pub epoch_id: u64,
    pub next_epoch_expiry_ledger: u32,
}

// ── Internal helpers ──────────────────────────────────────────────────────────

fn read_admin(env: &Env) -> Option<Address> {
    env.storage().persistent().get(&DataKey::Admin)
}

fn read_treasury(env: &Env) -> Option<Address> {
    env.storage().persistent().get(&DataKey::Treasury)
}

fn read_slot_leader(env: &Env, slot_id: u64) -> Option<SlotLeader> {
    env.storage()
        .persistent()
        .get(&DataKey::SlotLeader(slot_id))
}

fn read_slot_bids(env: &Env, slot_id: u64) -> Vec<SpotlightBid> {
    env.storage()
        .persistent()
        .get(&DataKey::SlotBids(slot_id))
        .unwrap_or_else(|| Vec::new(env))
}

fn write_slot_bids(env: &Env, slot_id: u64, bids: &Vec<SpotlightBid>) {
    env.storage()
        .persistent()
        .set(&DataKey::SlotBids(slot_id), bids);
}

fn read_spotlight_token(env: &Env) -> Option<Address> {
    env.storage().persistent().get(&DataKey::SpotlightToken)
}

fn read_epoch_duration(env: &Env) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::EpochDurationLedgers)
        .unwrap_or(DEFAULT_EPOCH_DURATION_LEDGERS)
}

fn read_current_epoch_id(env: &Env, key_id: &Address) -> Option<u64> {
    env.storage()
        .persistent()
        .get(&DataKey::CurrentEpochId(key_id.clone()))
}

fn read_epoch(env: &Env, key_id: &Address, epoch_id: u64) -> Option<SpotlightEpoch> {
    env.storage()
        .persistent()
        .get(&DataKey::Epoch(key_id.clone(), epoch_id))
}

fn write_epoch(env: &Env, epoch: &SpotlightEpoch) {
    env.storage()
        .persistent()
        .set(&DataKey::Epoch(epoch.key_id.clone(), epoch.epoch_id), epoch);
}

fn read_epoch_bids(env: &Env, key_id: &Address, epoch_id: u64) -> Vec<EpochBid> {
    env.storage()
        .persistent()
        .get(&DataKey::EpochBids(key_id.clone(), epoch_id))
        .unwrap_or_else(|| Vec::new(env))
}

fn write_epoch_bids(env: &Env, key_id: &Address, epoch_id: u64, bids: &Vec<EpochBid>) {
    env.storage()
        .persistent()
        .set(&DataKey::EpochBids(key_id.clone(), epoch_id), bids);
}

fn read_creator_earnings(env: &Env, key_id: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::CreatorEarnings(key_id.clone()))
        .unwrap_or(0)
}

fn write_creator_earnings(env: &Env, key_id: &Address, amount: i128) {
    env.storage()
        .persistent()
        .set(&DataKey::CreatorEarnings(key_id.clone()), &amount);
}

/// A bid is eligible to win or be refunded only when it belongs to the epoch,
/// was never cancelled/refunded, and carries a positive amount.
fn is_eligible_bid(bid: &EpochBid, key_id: &Address, epoch_id: u64) -> bool {
    !bid.cancelled
        && !bid.refunded
        && bid.bid_amount >= MIN_BID_AMOUNT
        && bid.key_id == key_id.clone()
        && bid.epoch_id == epoch_id
}

/// Normalise a unix timestamp to the start of its UTC day (floor to day boundary).
///
/// `slot_id` is the canonical identifier for a spotlight time slot.
pub fn day_floor(ts: u64) -> u64 {
    (ts / SECS_PER_DAY) * SECS_PER_DAY
}

// ── Contract ──────────────────────────────────────────────────────────────────

#[contract]
pub struct KeySpotlightContract;

#[contractimpl]
impl KeySpotlightContract {
    // ── Admin bootstrap ───────────────────────────────────────────────────────

    /// Set the protocol admin. First call is open; subsequent calls require
    /// the existing admin to authorise.
    pub fn set_admin(env: Env, admin: Address) {
        if let Some(existing) = read_admin(&env) {
            existing.require_auth();
        }
        env.storage().persistent().set(&DataKey::Admin, &admin);
    }

    /// Set the treasury address that receives winning bid proceeds.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::AdminNotSet` if the operation's required precondition is not satisfied.
    /// - `ContractError::Unauthorised` if the caller or supplied address does not meet the required authorisation check.
    pub fn set_treasury(env: Env, admin: Address, treasury: Address) -> Result<(), ContractError> {
        admin.require_auth();
        let stored = read_admin(&env).ok_or(ContractError::AdminNotSet)?;
        if admin != stored {
            return Err(ContractError::Unauthorised);
        }
        env.storage()
            .persistent()
            .set(&DataKey::Treasury, &treasury);
        Ok(())
    }

    /// Returns the configured treasury address, or `None` if no treasury address is stored.
    pub fn get_treasury(env: Env) -> Option<Address> {
        read_treasury(&env)
    }

    // ── Bidding ───────────────────────────────────────────────────────────────

    /// Place or raise a bid for a spotlight slot.
    ///
    /// - `key_id`: the creator key being promoted.
    /// - `start_time`: unix timestamp for the desired slot start; floored to a
    ///   day boundary internally so slot ids are always day-aligned.
    /// - `duration_days`: how many days of spotlight coverage (1–MAX_DURATION_DAYS).
    /// - `bid_amount`: must exceed the current slot leader's bid (or MIN_BID_AMOUNT
    ///   if no bids yet).
    ///
    /// When a new bid displaces the current leader the outbid amount is recorded
    /// on the previous leader's bid entry so the caller can verify it via
    /// `get_spotlight_bids`. Actual token transfers are handled off-chain or by a
    /// wrapper contract that reads these records; the on-chain state tracks amounts
    /// and winners only.
    ///
    /// Emits [`events::SpotlightBidPlacedEvent`].
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::BidTooLow` if the bid is below the minimum or does not exceed the current leader.
    /// - `ContractError::InvalidDuration` if the requested duration is zero or exceeds the maximum.
    /// - `ContractError::SlotAlreadyStarted` if the slot has not started yet or bidding is no longer allowed for it.
    /// - `ContractError::StartTimeInPast` if the requested start time is earlier than the current ledger timestamp.
    pub fn place_spotlight_bid(
        env: Env,
        key_id: Address,
        creator: Address,
        start_time: u64,
        duration_days: u32,
        bid_amount: i128,
    ) -> Result<SlotLeader, ContractError> {
        creator.require_auth();

        let now = env.ledger().timestamp();
        if start_time < now {
            return Err(ContractError::StartTimeInPast);
        }
        if duration_days == 0 || duration_days > MAX_DURATION_DAYS {
            return Err(ContractError::InvalidDuration);
        }
        if bid_amount < MIN_BID_AMOUNT {
            return Err(ContractError::BidTooLow);
        }

        let slot_id = day_floor(start_time);

        // Reject bids on slots that have already started.
        if slot_id <= now {
            return Err(ContractError::SlotAlreadyStarted);
        }

        // Must strictly exceed the current leader.
        if let Some(ref leader) = read_slot_leader(&env, slot_id) {
            if bid_amount <= leader.bid_amount {
                return Err(ContractError::BidTooLow);
            }
        }

        // Append this bid to the slot's history.
        let mut bids = read_slot_bids(&env, slot_id);
        bids.push_back(SpotlightBid {
            bidder: creator.clone(),
            key_id: key_id.clone(),
            bid_amount,
            duration_days,
        });
        write_slot_bids(&env, slot_id, &bids);

        // Update leader record.
        let leader = SlotLeader {
            slot_id,
            bidder: creator.clone(),
            key_id: key_id.clone(),
            bid_amount,
            duration_days,
        };
        env.storage()
            .persistent()
            .set(&DataKey::SlotLeader(slot_id), &leader);

        env.events().publish(
            events::spotlight_bid_placed_topics(&key_id, slot_id),
            events::SpotlightBidPlacedEvent {
                key_id: key_id.clone(),
                slot_id,
                bid_amount,
                bidder: creator,
            },
        );

        Ok(leader)
    }

    // ── Slot finalisation ─────────────────────────────────────────────────────

    /// Finalise a slot once its start_time has been reached.
    ///
    /// Marks the slot as finalised and emits `SpotlightAwarded`. This is the
    /// trigger point at which the winning bid proceeds should be routed to the
    /// treasury and outbid amounts returned to losing bidders. Token movement
    /// itself is handled by a wrapper or the caller; this method records the
    /// outcome on-chain and emits the canonical event.
    ///
    /// Can be called by anyone once `slot_id <= now` (permissionless finalisation).
    ///
    /// # Errors
    ///
    /// - `ContractError::NoActiveSpotlight` if no active spotlight leader is stored for the slot.
    /// - `ContractError::SlotAlreadyStarted` if the slot has not started yet or bidding is no longer allowed for it.
    pub fn finalise_slot(env: Env, slot_id: u64) -> Result<SlotLeader, ContractError> {
        let now = env.ledger().timestamp();
        if slot_id > now {
            return Err(ContractError::SlotAlreadyStarted); // slot hasn't started yet
        }

        // Idempotency: if already finalised, just return the leader.
        let already: bool = env
            .storage()
            .persistent()
            .get(&DataKey::SlotFinalised(slot_id))
            .unwrap_or(false);

        let leader = read_slot_leader(&env, slot_id).ok_or(ContractError::NoActiveSpotlight)?;

        if !already {
            env.storage()
                .persistent()
                .set(&DataKey::SlotFinalised(slot_id), &true);

            env.events().publish(
                events::spotlight_awarded_topics(&leader.key_id, slot_id),
                events::SpotlightAwardedEvent {
                    key_id: leader.key_id.clone(),
                    slot_id,
                    winning_amount: leader.bid_amount,
                    duration_days: leader.duration_days,
                },
            );
        }

        Ok(leader)
    }

    // ── Epoch configuration ───────────────────────────────────────────────────

    /// Configure the SEP-41 token used to escrow and settle epoch bids.
    ///
    /// Requires authorization from `admin`.
    ///
    /// # Errors
    ///
    /// - `ContractError::AdminNotSet` if the contract admin is not set.
    /// - `ContractError::Unauthorised` if `admin` is not the stored admin.
    pub fn set_spotlight_token(
        env: Env,
        admin: Address,
        token: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        let stored = read_admin(&env).ok_or(ContractError::AdminNotSet)?;
        if admin != stored {
            return Err(ContractError::Unauthorised);
        }
        env.storage()
            .persistent()
            .set(&DataKey::SpotlightToken, &token);
        Ok(())
    }

    /// Return the configured epoch escrow token, if any.
    pub fn get_spotlight_token(env: Env) -> Option<Address> {
        read_spotlight_token(&env)
    }

    /// Configure the epoch length in ledgers.
    ///
    /// Requires authorization from `admin`.
    ///
    /// # Errors
    ///
    /// - `ContractError::AdminNotSet` if the contract admin is not set.
    /// - `ContractError::Unauthorised` if `admin` is not the stored admin.
    /// - `ContractError::InvalidEpochDuration` if `duration_ledgers` is zero.
    pub fn set_epoch_duration(
        env: Env,
        admin: Address,
        duration_ledgers: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        let stored = read_admin(&env).ok_or(ContractError::AdminNotSet)?;
        if admin != stored {
            return Err(ContractError::Unauthorised);
        }
        if duration_ledgers == 0 {
            return Err(ContractError::InvalidEpochDuration);
        }
        env.storage()
            .persistent()
            .set(&DataKey::EpochDurationLedgers, &duration_ledgers);
        Ok(())
    }

    /// Return the configured epoch length in ledgers.
    pub fn get_epoch_duration(env: Env) -> u32 {
        read_epoch_duration(&env)
    }

    // ── Epoch lifecycle ───────────────────────────────────────────────────────

    /// Open the next spotlight epoch for `key_id`.
    ///
    /// Epoch ids are sequential per key. The previous epoch must be settled
    /// before a new one is opened. The first epoch starts at the current ledger;
    /// later epochs start where the previous epoch ended so that the next-epoch
    /// expiry recorded at settlement always matches the next epoch's end ledger.
    ///
    /// Requires authorization from `key_id` (the creator key address, matching
    /// the creator-keys convention).
    ///
    /// # Errors
    ///
    /// - `ContractError::EpochNotFound` if the previous epoch record is missing.
    /// - `ContractError::EpochAlreadyActive` if the previous epoch is not settled.
    /// - `ContractError::Overflow` if the epoch id or end ledger overflows.
    pub fn start_epoch(env: Env, key_id: Address) -> Result<SpotlightEpoch, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        key_id.require_auth();

        let previous_id = read_current_epoch_id(&env, &key_id).unwrap_or(0);
        let (epoch_id, start_ledger) = if previous_id == 0 {
            (1u64, env.ledger().sequence())
        } else {
            let previous =
                read_epoch(&env, &key_id, previous_id).ok_or(ContractError::EpochNotFound)?;
            if !previous.settled {
                return Err(ContractError::EpochAlreadyActive);
            }
            (
                previous_id.checked_add(1).ok_or(ContractError::Overflow)?,
                previous.epoch_end_ledger,
            )
        };

        let duration_ledgers = read_epoch_duration(&env);
        let epoch_end_ledger = start_ledger
            .checked_add(duration_ledgers)
            .ok_or(ContractError::Overflow)?;

        let epoch = SpotlightEpoch {
            key_id: key_id.clone(),
            epoch_id,
            start_ledger,
            epoch_end_ledger,
            duration_ledgers,
            settled: false,
            bid_count: 0,
        };
        write_epoch(&env, &epoch);
        env.storage()
            .persistent()
            .set(&DataKey::CurrentEpochId(key_id.clone()), &epoch_id);

        env.events().publish(
            events::epoch_started_topics(&key_id, epoch_id),
            events::EpochStartedEvent {
                key_id: key_id.clone(),
                epoch_id,
                start_ledger,
                epoch_end_ledger,
            },
        );

        Ok(epoch)
    }

    /// Place an escrowed bid on the current epoch for `key_id`.
    ///
    /// The bid amount is transferred from `bidder` into this contract. Bids are
    /// accepted until `env.ledger().sequence() < epoch_end_ledger`. Equal bids
    /// are allowed; settlement breaks ties by the earliest bid ledger.
    ///
    /// Requires authorization from `bidder`.
    ///
    /// # Errors
    ///
    /// - `ContractError::BidTooLow` if the bid is below the minimum amount.
    /// - `ContractError::TokenNotSet` if the escrow token is not configured.
    /// - `ContractError::EpochNotFound` if no current epoch exists for the key.
    /// - `ContractError::EpochAlreadySettled` if the current epoch is settled.
    /// - `ContractError::EpochEnded` if the epoch end ledger is reached.
    /// - `ContractError::UnsupportedToken` if the escrow transfer fails.
    /// - `ContractError::Overflow` if the bid id or bid count overflows.
    pub fn place_epoch_bid(
        env: Env,
        key_id: Address,
        bidder: Address,
        bid_amount: i128,
    ) -> Result<EpochBid, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        bidder.require_auth();

        if bid_amount < MIN_BID_AMOUNT {
            return Err(ContractError::BidTooLow);
        }

        let token = read_spotlight_token(&env).ok_or(ContractError::TokenNotSet)?;
        let epoch_id = read_current_epoch_id(&env, &key_id).ok_or(ContractError::EpochNotFound)?;
        let mut epoch = read_epoch(&env, &key_id, epoch_id).ok_or(ContractError::EpochNotFound)?;
        if epoch.settled {
            return Err(ContractError::EpochAlreadySettled);
        }
        let current_ledger = env.ledger().sequence();
        if current_ledger >= epoch.epoch_end_ledger {
            return Err(ContractError::EpochEnded);
        }

        // Escrow the bid atomically with the bid record.
        common::transfer_exact(
            &env,
            &token,
            &bidder,
            &env.current_contract_address(),
            bid_amount,
        )
        .map_err(|_| ContractError::UnsupportedToken)?;

        let mut bids = read_epoch_bids(&env, &key_id, epoch_id);
        let bid_id = (bids.len() as u64)
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;
        let bid = EpochBid {
            bid_id,
            key_id: key_id.clone(),
            epoch_id,
            bidder: bidder.clone(),
            bid_amount,
            bid_ledger: current_ledger,
            cancelled: false,
            refunded: false,
        };
        bids.push_back(bid.clone());
        write_epoch_bids(&env, &key_id, epoch_id, &bids);

        epoch.bid_count = epoch
            .bid_count
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;
        write_epoch(&env, &epoch);

        env.events().publish(
            events::epoch_bid_placed_topics(&key_id, epoch_id),
            events::EpochBidPlacedEvent {
                key_id: key_id.clone(),
                epoch_id,
                bid_id,
                bidder,
                bid_amount,
                bid_ledger: current_ledger,
            },
        );

        Ok(bid)
    }

    /// Cancel an open epoch bid before the epoch ends and refund its escrow.
    ///
    /// Requires authorization from the original bidder. A cancelled bid cannot
    /// win and is never refunded a second time during settlement.
    ///
    /// # Errors
    ///
    /// - `ContractError::EpochNotFound` if the epoch does not exist.
    /// - `ContractError::EpochAlreadySettled` if the epoch is already settled.
    /// - `ContractError::EpochEnded` if the epoch end ledger is reached.
    /// - `ContractError::BidNotFound` if the bid is not in the epoch.
    /// - `ContractError::BidAlreadyClosed` if the bid is cancelled or refunded.
    /// - `ContractError::TokenNotSet` if the escrow token is not configured.
    /// - `ContractError::UnsupportedToken` if the refund transfer fails.
    pub fn cancel_epoch_bid(
        env: Env,
        key_id: Address,
        epoch_id: u64,
        bid_id: u64,
    ) -> Result<(), ContractError> {
        let _guard = ReentrancyGuard::enter(&env);

        let epoch = read_epoch(&env, &key_id, epoch_id).ok_or(ContractError::EpochNotFound)?;
        if epoch.settled {
            return Err(ContractError::EpochAlreadySettled);
        }
        if env.ledger().sequence() >= epoch.epoch_end_ledger {
            return Err(ContractError::EpochEnded);
        }

        let mut bids = read_epoch_bids(&env, &key_id, epoch_id);
        let mut found: Option<u32> = None;
        for i in 0..bids.len() {
            let bid = bids.get(i).unwrap();
            if bid.bid_id == bid_id {
                found = Some(i);
                break;
            }
        }
        let index = found.ok_or(ContractError::BidNotFound)?;
        let mut bid = bids.get(index).unwrap();
        if bid.key_id != key_id || bid.epoch_id != epoch_id {
            return Err(ContractError::BidNotFound);
        }
        bid.bidder.require_auth();
        if bid.cancelled || bid.refunded {
            return Err(ContractError::BidAlreadyClosed);
        }

        let token = read_spotlight_token(&env).ok_or(ContractError::TokenNotSet)?;
        let refund_amount = bid.bid_amount;
        let bidder = bid.bidder.clone();

        bid.cancelled = true;
        bid.refunded = true;
        bids.set(index, bid);
        write_epoch_bids(&env, &key_id, epoch_id, &bids);

        common::transfer_exact(
            &env,
            &token,
            &env.current_contract_address(),
            &bidder,
            refund_amount,
        )
        .map_err(|_| ContractError::UnsupportedToken)?;

        env.events().publish(
            events::epoch_bid_cancelled_topics(&key_id, epoch_id),
            events::EpochBidCancelledEvent {
                key_id: key_id.clone(),
                epoch_id,
                bid_id,
                bidder,
                refunded_amount: refund_amount,
            },
        );

        Ok(())
    }

    /// Settle the latest spotlight epoch for `key_id` once its end ledger is reached.
    ///
    /// Admin-only. Selects the highest valid bid, breaking equal-amount ties by
    /// the earliest recorded bid ledger. The winning bid is credited to the
    /// creator's earnings ledger and transferred to the creator key address; all
    /// valid losing bids are refunded to their bidders. The spotlight assignment
    /// is written with `winner_wallet`, `epoch_id`, and the next epoch expiry.
    ///
    /// All state writes and token transfers happen in one invocation, so any
    /// failed transfer reverts the whole settlement. Returns the assignment.
    ///
    /// # Errors
    ///
    /// - `ContractError::AdminNotSet` if the contract admin is not set.
    /// - `ContractError::EpochNotFound` if no current epoch exists for the key.
    /// - `ContractError::EpochAlreadySettled` if the epoch is already settled.
    /// - `ContractError::EpochNotEnded` if the end ledger is not reached yet.
    /// - `ContractError::TokenNotSet` if the escrow token is not configured.
    /// - `ContractError::NoActiveSpotlight` if there is no eligible bid.
    /// - `ContractError::Overflow` if earnings or expiry arithmetic overflows.
    /// - `ContractError::UnsupportedToken` if a settlement transfer fails.
    pub fn settle_epoch(env: Env, key_id: Address) -> Result<SpotlightAssignment, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);

        let admin = read_admin(&env).ok_or(ContractError::AdminNotSet)?;
        admin.require_auth();

        let epoch_id = read_current_epoch_id(&env, &key_id).ok_or(ContractError::EpochNotFound)?;
        let mut epoch = read_epoch(&env, &key_id, epoch_id).ok_or(ContractError::EpochNotFound)?;
        if epoch.settled {
            return Err(ContractError::EpochAlreadySettled);
        }
        if env.ledger().sequence() < epoch.epoch_end_ledger {
            return Err(ContractError::EpochNotEnded);
        }

        let token = read_spotlight_token(&env).ok_or(ContractError::TokenNotSet)?;
        let mut bids = read_epoch_bids(&env, &key_id, epoch_id);

        // Highest valid amount wins. Equal amounts go to the earliest bid ledger;
        // if both amount and ledger are equal, the first recorded bid is kept.
        let mut winner_idx: Option<u32> = None;
        for i in 0..bids.len() {
            let bid = bids.get(i).unwrap();
            if !is_eligible_bid(&bid, &key_id, epoch_id) {
                continue;
            }
            match winner_idx {
                None => winner_idx = Some(i),
                Some(best_idx) => {
                    let best = bids.get(best_idx).unwrap();
                    let is_better = bid.bid_amount > best.bid_amount
                        || (bid.bid_amount == best.bid_amount && bid.bid_ledger < best.bid_ledger);
                    if is_better {
                        winner_idx = Some(i);
                    }
                }
            }
        }

        // No eligible bid: follow the existing unclaimed-spotlight rule.
        let winner_idx = winner_idx.ok_or(ContractError::NoActiveSpotlight)?;
        let winner = bids.get(winner_idx).unwrap();

        let next_epoch_expiry_ledger = epoch
            .epoch_end_ledger
            .checked_add(epoch.duration_ledgers)
            .ok_or(ContractError::Overflow)?;

        // Effects first: mark settled, credit earnings, mark losing bids refunded,
        // and write the assignment before any external token transfer.
        epoch.settled = true;
        write_epoch(&env, &epoch);

        let earnings = read_creator_earnings(&env, &key_id)
            .checked_add(winner.bid_amount)
            .ok_or(ContractError::Overflow)?;
        write_creator_earnings(&env, &key_id, earnings);

        let mut loser_indices: Vec<u32> = Vec::new(&env);
        let mut refunded_amount: i128 = 0;
        for i in 0..bids.len() {
            if i == winner_idx {
                continue;
            }
            let bid = bids.get(i).unwrap();
            if !is_eligible_bid(&bid, &key_id, epoch_id) {
                continue;
            }
            let mut refunded_bid = bid;
            refunded_bid.refunded = true;
            bids.set(i, refunded_bid);
            loser_indices.push_back(i);
            refunded_amount = refunded_amount
                .checked_add(bids.get(i).unwrap().bid_amount)
                .ok_or(ContractError::Overflow)?;
        }
        write_epoch_bids(&env, &key_id, epoch_id, &bids);

        let assignment = SpotlightAssignment {
            key_id: key_id.clone(),
            winner_wallet: winner.bidder.clone(),
            epoch_id,
            next_epoch_expiry_ledger,
        };
        env.storage()
            .persistent()
            .set(&DataKey::SpotlightAssignment(key_id.clone()), &assignment);
        env.storage().persistent().set(
            &DataKey::EpochAssignment(key_id.clone(), epoch_id),
            &assignment,
        );

        // Winner bid goes to the creator's earnings ledger wallet (key_id is the
        // creator address, matching the creator-keys convention).
        let contract = env.current_contract_address();
        common::transfer_exact(&env, &token, &contract, &key_id, winner.bid_amount)
            .map_err(|_| ContractError::UnsupportedToken)?;

        // Refund every valid losing bidder exactly once.
        for index in loser_indices.iter() {
            let bid = bids.get(index).unwrap();
            common::transfer_exact(&env, &token, &contract, &bid.bidder, bid.bid_amount)
                .map_err(|_| ContractError::UnsupportedToken)?;
        }

        env.events().publish(
            events::epoch_settled_topics(&key_id, epoch_id),
            events::EpochSettledEvent {
                key_id: key_id.clone(),
                epoch_id,
                winner_wallet: winner.bidder.clone(),
                winning_bid: winner.bid_amount,
                next_epoch_expiry_ledger,
                refunded_count: loser_indices.len(),
                refunded_amount,
            },
        );
        env.events().publish(
            events::spotlight_assigned_topics(&key_id, epoch_id),
            events::SpotlightAssignedEvent {
                key_id: key_id.clone(),
                winner_wallet: winner.bidder,
                epoch_id,
                next_epoch_expiry_ledger,
            },
        );

        Ok(assignment)
    }

    // ── Epoch views ───────────────────────────────────────────────────────────

    /// Return the latest spotlight epoch opened for `key_id`, if any.
    pub fn get_current_epoch(env: Env, key_id: Address) -> Option<SpotlightEpoch> {
        let epoch_id = read_current_epoch_id(&env, &key_id)?;
        read_epoch(&env, &key_id, epoch_id)
    }

    /// Return a specific spotlight epoch for `key_id`, if it exists.
    pub fn get_epoch(env: Env, key_id: Address, epoch_id: u64) -> Option<SpotlightEpoch> {
        read_epoch(&env, &key_id, epoch_id)
    }

    /// Return all bids for a key epoch in submission order.
    pub fn get_epoch_bids(env: Env, key_id: Address, epoch_id: u64) -> Vec<EpochBid> {
        read_epoch_bids(&env, &key_id, epoch_id)
    }

    /// Return the latest spotlight assignment for `key_id`, if any.
    pub fn get_spotlight_assignment(env: Env, key_id: Address) -> Option<SpotlightAssignment> {
        env.storage()
            .persistent()
            .get(&DataKey::SpotlightAssignment(key_id))
    }

    /// Return the spotlight assignment produced by a specific epoch, if any.
    pub fn get_epoch_assignment(
        env: Env,
        key_id: Address,
        epoch_id: u64,
    ) -> Option<SpotlightAssignment> {
        env.storage()
            .persistent()
            .get(&DataKey::EpochAssignment(key_id, epoch_id))
    }

    /// Return the cumulative spotlight earnings credited to `key_id`.
    pub fn get_creator_earnings(env: Env, key_id: Address) -> i128 {
        read_creator_earnings(&env, &key_id)
    }

    // ── Views ─────────────────────────────────────────────────────────────────

    /// Return the currently active spotlight winner, if any.
    ///
    /// An active spotlight is a finalised slot whose coverage window
    /// (`slot_id` .. `slot_id + duration_days * SECS_PER_DAY`) contains `now`.
    ///
    /// Callers are expected to track which slots have been finalised and pass the
    /// relevant `slot_id`. This design avoids unbounded on-chain iteration.
    ///
    /// # Errors
    ///
    /// - `ContractError::NoActiveSpotlight` if no active spotlight leader is stored for the slot.
    /// - `ContractError::Overflow` if an arithmetic operation overflows or underflows.
    pub fn get_active_spotlight(
        env: Env,
        slot_id: u64,
    ) -> Result<ActiveSpotlightView, ContractError> {
        let now = env.ledger().timestamp();

        let finalised: bool = env
            .storage()
            .persistent()
            .get(&DataKey::SlotFinalised(slot_id))
            .unwrap_or(false);

        if !finalised {
            return Err(ContractError::NoActiveSpotlight);
        }

        let leader = read_slot_leader(&env, slot_id).ok_or(ContractError::NoActiveSpotlight)?;

        let end_time = slot_id
            .checked_add(leader.duration_days as u64 * SECS_PER_DAY)
            .ok_or(ContractError::Overflow)?;

        if now >= end_time {
            return Err(ContractError::NoActiveSpotlight);
        }

        let remaining_secs = end_time.saturating_sub(now);

        Ok(ActiveSpotlightView {
            key_id: leader.key_id,
            slot_id,
            bid_amount: leader.bid_amount,
            duration_days: leader.duration_days,
            remaining_secs,
        })
    }

    /// Return all bids placed for `slot_id` in submission order.
    pub fn get_spotlight_bids(env: Env, slot_id: u64) -> Vec<SpotlightBid> {
        read_slot_bids(&env, slot_id)
    }

    /// Return the current leading bid for `slot_id`, if any.
    pub fn get_slot_leader(env: Env, slot_id: u64) -> Option<SlotLeader> {
        read_slot_leader(&env, slot_id)
    }

    /// Return `true` if the slot has been finalised.
    pub fn is_slot_finalised(env: Env, slot_id: u64) -> bool {
        env.storage()
            .persistent()
            .get::<DataKey, bool>(&DataKey::SlotFinalised(slot_id))
            .unwrap_or(false)
    }
}
