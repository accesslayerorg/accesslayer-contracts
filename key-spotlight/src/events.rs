//! Event definitions for the key-spotlight contract.
//!
//! ### Event Schema Stability
//!
//! - Do not reorder existing fields.
//! - Add new fields only at the end.
//! - Never remove fields; keep deprecated ones with a default value.

use soroban_sdk::{contracttype, symbol_short, Address, Symbol};

/// Emitted when a creator places or raises a bid on a time slot.
pub const SPOTLIGHT_BID_PLACED_NAME: Symbol = symbol_short!("sp_bid");

/// Emitted when a slot's winning bid is finalised (slot start time reached).
pub const SPOTLIGHT_AWARDED_NAME: Symbol = symbol_short!("sp_award");

/// Emitted when a per-key spotlight epoch is opened.
pub const EPOCH_STARTED_NAME: Symbol = symbol_short!("sp_ep_st");

/// Emitted when a bid is placed on a per-key spotlight epoch.
pub const EPOCH_BID_PLACED_NAME: Symbol = symbol_short!("sp_ep_bid");

/// Emitted when a bidder cancels an open epoch bid and receives a refund.
pub const EPOCH_BID_CANCELLED_NAME: Symbol = symbol_short!("sp_bid_cn");

/// Emitted when a spotlight epoch is settled.
pub const EPOCH_SETTLED_NAME: Symbol = symbol_short!("sp_settle");

/// Emitted when the next-epoch spotlight assignment is written.
pub const SPOTLIGHT_ASSIGNED_NAME: Symbol = symbol_short!("sp_assign");

// ── SpotlightBidPlaced ────────────────────────────────────────────────────────

/// Stable payload for `SpotlightBidPlaced`.
///
/// Topics: `(SPOTLIGHT_BID_PLACED_NAME, key_id, slot_id)`
/// Data:   `SpotlightBidPlacedEvent`
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SpotlightBidPlacedEvent {
    pub key_id: Address,
    /// Numeric slot identifier (unix timestamp of slot start, rounded to day boundary).
    pub slot_id: u64,
    pub bid_amount: i128,
    /// Address of the bidder (creator authorising the call).
    pub bidder: Address,
}

pub fn spotlight_bid_placed_topics(key_id: &Address, slot_id: u64) -> (Symbol, Address, u64) {
    (SPOTLIGHT_BID_PLACED_NAME, key_id.clone(), slot_id)
}

// ── SpotlightAwarded ──────────────────────────────────────────────────────────

/// Stable payload for `SpotlightAwarded`.
///
/// Topics: `(SPOTLIGHT_AWARDED_NAME, key_id, slot_id)`
/// Data:   `SpotlightAwardedEvent`
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SpotlightAwardedEvent {
    pub key_id: Address,
    pub slot_id: u64,
    pub winning_amount: i128,
    pub duration_days: u32,
}

pub fn spotlight_awarded_topics(key_id: &Address, slot_id: u64) -> (Symbol, Address, u64) {
    (SPOTLIGHT_AWARDED_NAME, key_id.clone(), slot_id)
}

// ── Epoch events ──────────────────────────────────────────────────────────────

/// Payload for `EpochStarted`.
///
/// Topics: `(EPOCH_STARTED_NAME, key_id, epoch_id)`
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EpochStartedEvent {
    pub key_id: Address,
    pub epoch_id: u64,
    pub start_ledger: u32,
    pub epoch_end_ledger: u32,
}

pub fn epoch_started_topics(key_id: &Address, epoch_id: u64) -> (Symbol, Address, u64) {
    (EPOCH_STARTED_NAME, key_id.clone(), epoch_id)
}

/// Payload for `EpochBidPlaced`.
///
/// Topics: `(EPOCH_BID_PLACED_NAME, key_id, epoch_id)`
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EpochBidPlacedEvent {
    pub key_id: Address,
    pub epoch_id: u64,
    pub bid_id: u64,
    pub bidder: Address,
    pub bid_amount: i128,
    pub bid_ledger: u32,
}

pub fn epoch_bid_placed_topics(key_id: &Address, epoch_id: u64) -> (Symbol, Address, u64) {
    (EPOCH_BID_PLACED_NAME, key_id.clone(), epoch_id)
}

/// Payload for `EpochBidCancelled`.
///
/// Topics: `(EPOCH_BID_CANCELLED_NAME, key_id, epoch_id)`
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EpochBidCancelledEvent {
    pub key_id: Address,
    pub epoch_id: u64,
    pub bid_id: u64,
    pub bidder: Address,
    pub refunded_amount: i128,
}

pub fn epoch_bid_cancelled_topics(key_id: &Address, epoch_id: u64) -> (Symbol, Address, u64) {
    (EPOCH_BID_CANCELLED_NAME, key_id.clone(), epoch_id)
}

/// Payload for `EpochSettled`.
///
/// Topics: `(EPOCH_SETTLED_NAME, key_id, epoch_id)`
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EpochSettledEvent {
    pub key_id: Address,
    pub epoch_id: u64,
    pub winner_wallet: Address,
    pub winning_bid: i128,
    pub next_epoch_expiry_ledger: u32,
    pub refunded_count: u32,
    pub refunded_amount: i128,
}

pub fn epoch_settled_topics(key_id: &Address, epoch_id: u64) -> (Symbol, Address, u64) {
    (EPOCH_SETTLED_NAME, key_id.clone(), epoch_id)
}

/// Payload for `SpotlightAssigned`.
///
/// Topics: `(SPOTLIGHT_ASSIGNED_NAME, key_id, epoch_id)`
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SpotlightAssignedEvent {
    pub key_id: Address,
    pub winner_wallet: Address,
    pub epoch_id: u64,
    pub next_epoch_expiry_ledger: u32,
}

pub fn spotlight_assigned_topics(key_id: &Address, epoch_id: u64) -> (Symbol, Address, u64) {
    (SPOTLIGHT_ASSIGNED_NAME, key_id.clone(), epoch_id)
}
