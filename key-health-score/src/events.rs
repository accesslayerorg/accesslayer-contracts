//! Centralized event names and stable payloads for the key health score contract.
//!
//! All event names are lowercase `Symbol`s following docs/contract-event-conventions.md.
//! Topic layout: `(event_name, primary_entity, secondary_entity?)`.
//! Payload field order is stable across contract versions; new fields may only be
//! appended. See the `*_DATA_FIELDS` constants for the documented field order.

use soroban_sdk::{contracttype, symbol_short, Address, Symbol};

use crate::{Feature, HealthWeights};

/// Event emitted when the health score contract is initialized.
///
/// - topics: `(hlth_init, admin)`
/// - data: `HealthInitializedEvent`
pub const HEALTH_INIT_EVENT_NAME: Symbol = symbol_short!("hlth_init");
pub const HEALTH_INIT_DATA_FIELDS: [&str; 2] = ["admin", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct HealthInitializedEvent {
    pub admin: Address,
    pub ledger: u32,
}

/// Event emitted when the health weights are updated.
///
/// - topics: `(wght_upd, admin)`
/// - data: `WeightsUpdatedEvent`
pub const WEIGHTS_UPDATED_EVENT_NAME: Symbol = symbol_short!("wght_upd");
pub const WEIGHTS_UPDATED_DATA_FIELDS: [&str; 6] = [
    "admin",
    "reserve_coverage",
    "concentration",
    "trade_activity",
    "age",
    "ledger",
];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct WeightsUpdatedEvent {
    pub admin: Address,
    pub reserve_coverage: u32,
    pub concentration: u32,
    pub trade_activity: u32,
    pub age: u32,
    pub ledger: u32,
}

/// Event emitted when the minimum health requirement for a feature is updated.
///
/// - topics: `(min_hlth, admin)`
/// - data: `MinHealthUpdatedEvent`
pub const MIN_HEALTH_UPDATED_EVENT_NAME: Symbol = symbol_short!("min_hlth");
pub const MIN_HEALTH_UPDATED_DATA_FIELDS: [&str; 4] = ["admin", "feature", "min_score", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct MinHealthUpdatedEvent {
    pub admin: Address,
    pub feature: u32,
    pub min_score: u32,
    pub ledger: u32,
}

/// Event emitted when a key's health input data is updated.
///
/// - topics: `(hlth_upd, key_id)`
/// - data: `HealthUpdatedEvent`
pub const HEALTH_UPDATED_EVENT_NAME: Symbol = symbol_short!("hlth_upd");
pub const HEALTH_UPDATED_DATA_FIELDS: [&str; 7] = [
    "key_id",
    "reserve",
    "top_holder_share_bps",
    "volume_7d",
    "created_at",
    "score",
    "ledger",
];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct HealthUpdatedEvent {
    pub key_id: Address,
    pub reserve: i128,
    pub top_holder_share_bps: u32,
    pub volume_7d: i128,
    pub created_at: u64,
    pub score: u32,
    pub ledger: u32,
}
