//! Centralized event names and stable payloads for the creator-keys factory.
//!
//! All event names are lowercase `Symbol`s following docs/contract-event-conventions.md.
//! Topic layout: `(event_name, primary_entity, secondary_entity?)`.
//! Payload field order is stable across contract versions; new fields may only be
//! appended. See the `*_DATA_FIELDS` constants for the documented field order.

use soroban_sdk::{contracttype, symbol_short, Address, Symbol};

/// Event emitted when the factory is initialised.
///
/// - topics: `(fct_init, admin)`
/// - data: `FactoryInitializedEvent`
pub const FACTORY_INIT_EVENT_NAME: Symbol = symbol_short!("fct_init");
pub const FACTORY_INIT_DATA_FIELDS: [&str; 2] = ["admin", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FactoryInitializedEvent {
    pub admin: Address,
    pub ledger: u32,
}

/// Event emitted when a creator's deployment allowance is toggled.
///
/// - topics: `(allow_set, creator, admin)`
/// - data: `CreatorAllowedEvent`
pub const CREATOR_ALLOWED_EVENT_NAME: Symbol = symbol_short!("allow_set");
pub const CREATOR_ALLOWED_DATA_FIELDS: [&str; 4] = ["creator", "allowed", "admin", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CreatorAllowedEvent {
    pub creator: Address,
    pub allowed: bool,
    pub admin: Address,
    pub ledger: u32,
}

/// Event emitted when a new key contract is deployed and registered.
///
/// - topics: `(key_depl, creator)`
/// - data: `KeyDeployedEvent`
pub const KEY_DEPLOYED_EVENT_NAME: Symbol = symbol_short!("key_depl");
pub const KEY_DEPLOYED_DATA_FIELDS: [&str; 2] = ["key", "creator"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeyDeployedEvent {
    pub key: Address,
    pub creator: Address,
}

/// Event emitted when a deployed key is removed from the factory registry.
///
/// - topics: `(key_rem, key)`
/// - data: `KeyRemovedEvent`
pub const KEY_REMOVED_EVENT_NAME: Symbol = symbol_short!("key_rem");
pub const KEY_REMOVED_DATA_FIELDS: [&str; 3] = ["key", "creator", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeyRemovedEvent {
    pub key: Address,
    pub creator: Address,
    pub ledger: u32,
}
