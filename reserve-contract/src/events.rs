//! Centralized event names and stable payloads for the reserve contract.
//!
//! All event names are lowercase `Symbol`s following docs/contract-event-conventions.md.
//! Topic layout: `(event_name, primary_entity, secondary_entity?)`.
//! Payload field order is stable across contract versions; new fields may only be
//! appended. See the `*_DATA_FIELDS` constants for the documented field order.

use soroban_sdk::{contracttype, symbol_short, Address, Symbol};

/// Event emitted when the reserve contract is initialized.
///
/// - topics: `(res_init, admin)`
/// - data: `ReserveInitializedEvent`
pub const RESERVE_INIT_EVENT_NAME: Symbol = symbol_short!("res_init");
pub const RESERVE_INIT_DATA_FIELDS: [&str; 2] = ["admin", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReserveInitializedEvent {
    pub admin: Address,
    pub ledger: u32,
}

/// Event emitted when a swap fee is accrued into a key's reserve.
///
/// - topics: `(res_accr, key_id)`
/// - data: `ReserveAccruedEvent`
pub const RESERVE_ACCRUED_EVENT_NAME: Symbol = symbol_short!("res_accr");
pub const RESERVE_ACCRUED_DATA_FIELDS: [&str; 3] = ["key_id", "accrued", "new_balance"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReserveAccruedEvent {
    pub key_id: Address,
    pub accrued: i128,
    pub new_balance: i128,
}

/// Event emitted when reserve is deployed to the bonding curve.
///
/// - topics: `(res_depl, key_id)`
/// - data: `ReserveDeployedEvent`
pub const RESERVE_DEPLOYED_EVENT_NAME: Symbol = symbol_short!("res_depl");
pub const RESERVE_DEPLOYED_DATA_FIELDS: [&str; 3] = ["key_id", "amount", "new_balance"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReserveDeployedEvent {
    pub key_id: Address,
    pub amount: i128,
    pub new_balance: i128,
}

/// Event emitted when outstanding liabilities are set.
///
/// - topics: `(liab_set, admin)`
/// - data: `LiabilitiesSetEvent`
pub const LIABILITIES_SET_EVENT_NAME: Symbol = symbol_short!("liab_set");
pub const LIABILITIES_SET_DATA_FIELDS: [&str; 3] = ["admin", "amount", "ledger"];

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct LiabilitiesSetEvent {
    pub admin: Address,
    pub amount: i128,
    pub ledger: u32,
}
