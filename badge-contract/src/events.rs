//! Centralized event names and stable payloads for the badge contract.
//!
//! All event names are lowercase `Symbol`s following docs/contract-event-conventions.md.
//! Topic layout: `(event_name, primary_entity, secondary_entity?)` where the
//! primary entity is at topic index 1 and an optional secondary entity at index 2.
//! Payload field order is stable across contract versions; new fields may only be
//! appended. See the `*_DATA_FIELDS` constants for the documented field order.

use soroban_sdk::{contracttype, symbol_short, Address, Symbol};

use crate::BadgeType;

/// Event emitted when the contract is initialized.
///
/// - topics: `(badge_init, admin)`
/// - data: `BadgeInitializedEvent`
pub const BADGE_INIT_EVENT_NAME: Symbol = symbol_short!("badge_init");
pub const BADGE_INIT_DATA_FIELDS: [&str; 2] = ["admin", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BadgeInitializedEvent {
    pub admin: Address,
    pub ledger: u32,
}

/// Event emitted when the admin address is updated.
///
/// - topics: `(admin_upd, new_admin, old_admin)`
/// - data: `AdminUpdatedEvent`
pub const ADMIN_UPDATED_EVENT_NAME: Symbol = symbol_short!("admin_upd");
pub const ADMIN_UPDATED_DATA_FIELDS: [&str; 3] = ["old_admin", "new_admin", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AdminUpdatedEvent {
    pub old_admin: Address,
    pub new_admin: Address,
    pub ledger: u32,
}

/// Event emitted when the primary authorised contract is configured.
///
/// - topics: `(prim_cfg, contract)`
/// - data: `PrimaryConfiguredEvent`
pub const PRIMARY_CONFIGURED_EVENT_NAME: Symbol = symbol_short!("prim_cfg");
pub const PRIMARY_CONFIGURED_DATA_FIELDS: [&str; 2] = ["contract", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PrimaryConfiguredEvent {
    pub contract: Address,
    pub ledger: u32,
}

/// Event emitted when an authorised contract is added.
///
/// - topics: `(auth_add, contract)`
/// - data: `AuthorisedAddedEvent`
pub const AUTHORISED_ADDED_EVENT_NAME: Symbol = symbol_short!("auth_add");
pub const AUTHORISED_ADDED_DATA_FIELDS: [&str; 3] = ["contract", "is_primary", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AuthorisedAddedEvent {
    pub contract: Address,
    pub is_primary: bool,
    pub ledger: u32,
}

/// Event emitted when an authorised contract is removed.
///
/// - topics: `(auth_rem, contract)`
/// - data: `AuthorisedRemovedEvent`
pub const AUTHORISED_REMOVED_EVENT_NAME: Symbol = symbol_short!("auth_rem");
pub const AUTHORISED_REMOVED_DATA_FIELDS: [&str; 3] = ["contract", "was_primary", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AuthorisedRemovedEvent {
    pub contract: Address,
    pub was_primary: bool,
    pub ledger: u32,
}

/// Event emitted when a badge is minted to a wallet.
///
/// - topics: `(badge_mint, wallet)`
/// - data: `BadgeMintedEvent`
pub const BADGE_MINTED_EVENT_NAME: Symbol = symbol_short!("badge_mint");
pub const BADGE_MINTED_DATA_FIELDS: [&str; 2] = ["wallet", "badge_type"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BadgeMintedEvent {
    pub wallet: Address,
    pub badge_type: BadgeType,
}
