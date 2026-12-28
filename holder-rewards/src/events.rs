//! Event definitions for the holder-rewards contract.
//!
//! ### Event Schema Stability
//!
//! Downstream indexers rely on stable field ordering in event payloads.
//! - Do not reorder existing fields.
//! - Add new fields only at the end.
//! - Never remove fields; keep deprecated ones with a default value.

use soroban_sdk::{contracttype, symbol_short, Address, BytesN, Env, Symbol};

/// Emitted when an airdrop is created and its holder snapshot is taken.
pub const AIRDROP_CREATED_EVENT_NAME: &str = "AirdropCreated";

/// Emitted when a holder claims their pro-rata share of an airdrop.
pub const AIRDROP_CLAIMED_EVENT_NAME: &str = "AirdropClaimed";

/// Stable payload for the `AirdropCreated` event.
///
/// Topics: `(Symbol("AirdropCreated"), key_id)`
/// Data:   `AirdropCreatedEvent`
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AirdropCreatedEvent {
    pub airdrop_id: u64,
    pub key_id: Address,
    pub funder: Address,
    pub reward_token: Address,
    pub total_amount: i128,
    /// Sum of snapshot key balances across all holders with a non-zero
    /// balance at the creation ledger.
    pub total_snapshot_supply: u32,
    /// Ledger sequence number at which holder balances were snapshotted.
    pub snapshot_ledger: u32,
}

/// Stable payload for the `AirdropClaimed` event.
///
/// Topics: `(Symbol("AirdropClaimed"), key_id, wallet)`
/// Data:   `AirdropClaimedEvent`
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AirdropClaimedEvent {
    pub airdrop_id: u64,
    pub key_id: Address,
    pub wallet: Address,
    /// Reward amount transferred to the claiming holder.
    pub amount: i128,
}

/// Build topics for `AirdropCreated`.
pub fn airdrop_created_topics(env: &Env, key_id: &Address) -> (Symbol, Address) {
    (Symbol::new(env, AIRDROP_CREATED_EVENT_NAME), key_id.clone())
}

/// Build topics for `AirdropClaimed`.
pub fn airdrop_claimed_topics(
    env: &Env,
    key_id: &Address,
    wallet: &Address,
) -> (Symbol, Address, Address) {
    (
        Symbol::new(env, AIRDROP_CLAIMED_EVENT_NAME),
        key_id.clone(),
        wallet.clone(),
    )
}

/// Event name emitted when a key-holder balance snapshot is taken (`ksnap_tk`).
///
/// Defined as a lowercase `Symbol` constant via `symbol_short!` per
/// `docs/contract-event-conventions.md` (existing `Airdrop*` events predate it).
pub const KEY_SNAPSHOT_CREATED_EVENT_NAME: Symbol = symbol_short!("ksnap_tk");

/// Canonical field order of `KeySnapshotCreatedEvent`.
pub const KEY_SNAPSHOT_CREATED_DATA_FIELDS: [&str; 6] = [
    "snapshot_id",
    "key_id",
    "ledger_seq",
    "merkle_root",
    "holder_count",
    "total_supply",
];

/// Stable payload for the `ksnap_tk` event.
///
/// Topics: `(KEY_SNAPSHOT_CREATED_EVENT_NAME, key_id)`
/// Data:   `KeySnapshotCreatedEvent`
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeySnapshotCreatedEvent {
    pub snapshot_id: u64,
    pub key_id: Address,
    /// Ledger sequence number whose checkpointed balances were committed.
    pub ledger_seq: u32,
    /// Merkle root over sorted, non-zero `(wallet, balance)` leaf pairs.
    pub merkle_root: BytesN<32>,
    /// Number of wallets with a non-zero balance at `ledger_seq`.
    pub holder_count: u32,
    /// Sum of the non-zero balances committed into the tree.
    pub total_supply: u32,
}

/// Build topics for `KeySnapshotCreated` (`ksnap_tk`).
pub fn key_snapshot_created_topics(key_id: &Address) -> (Symbol, Address) {
    (KEY_SNAPSHOT_CREATED_EVENT_NAME, key_id.clone())
}
