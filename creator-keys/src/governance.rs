//! governance items moved out of lib.rs (#1413). Move-only; names and signatures are unchanged.

#![allow(unused_imports, dead_code)]

use crate::*;
use common::guard::ReentrancyGuard;
use crate::growing_storage::GrowingStorage;
use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    contract, contractclient, contracterror, contractimpl, contracttype,
    xdr::ToXdr,
    Address, Bytes, BytesN, Env, IntoVal, Map, String, Symbol, TryFromVal, Val, Vec,
};
pub use common::{KeyReceiver, KeyReceiverClient, KEY_RECEIVED_ACK};
pub use events::{SlippageExceeded, SlippageExceededEvent};
pub use multi_asset_payment::{
    AssetRateView, BoughtWithEvent, PaymentAssetAddedEvent, PaymentAssetConfig, PaymentAssetInfo,
    PaymentAssetRemovedEvent,
};
pub use protocol_constants::*;
pub use subscription_tiers::{SubscriptionTier, SubscriptionTierError, TierSubscription};
#[cfg(not(target_family = "wasm"))]
pub use proxy::{BondingCurveProxy, BondingCurveProxyClient};
pub use vote_delegation::VoteDelegationKey;

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CurveUpdateProposal {
    pub proposal_id: u32,
    pub key_id: Address,
    pub creator: Address,
    pub new_slope: i128,
    pub new_intercept: i128,
    pub old_slope: i128,
    pub old_intercept: i128,
    pub eta: u64,
    pub cancelled: bool,
    pub executed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SplitProposal {
    pub proposal_id: u32,
    pub key_id: Address,
    pub ratio: u32,
    pub proposed_at: u64,
    pub execution_after: u64,
    pub executed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct MergeProposal {
    pub proposal_id: u32,
    pub key_a: Address,
    pub key_b: Address,
    pub ratio_a_bps: u32,
    pub ratio_b_bps: u32,
    pub votes_for: u64,
    pub votes_against: u64,
    pub total_voted_weight: u64,
    pub total_supply: u64,
    pub executed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct MergeVote {
    pub support: bool,
    pub weight: u64,
}

/// Supported timelock change types.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum TimelockChangeType {
    Fee = 0,
    CurveExponent = 1,
    Treasury = 2,
    /// Swap the contract's logic to a new WASM build.
    ///
    /// The 32-byte WASM hash travels in [`TimelockAction::payload`]. Requires
    /// 2-of-N multi-sig approval on top of the timelock delay before it applies.
    ///
    /// This is the only change type whose payload is acted on; see
    /// [`execute_action`](crate::CreatorKeysContract::execute_action).
    Upgrade = 3,
}

/// A timelocked config change proposal.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct TimelockProposal {
    pub change_type: TimelockChangeType,
    pub payload: soroban_sdk::Bytes,
    pub proposer: Address,
    pub proposed_at: u32,
    pub execution_not_before: u32,
    pub executed: bool,
    pub cancelled: bool,
}

/// A timelocked admin action awaiting its execution timestamp.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct TimelockAction {
    pub change_type: TimelockChangeType,
    pub payload: soroban_sdk::Bytes,
    pub proposer: Address,
    pub proposed_at: u64,
    /// Earliest ledger timestamp (seconds) at which the action may execute.
    pub execution_not_before: u64,
    pub executed: bool,
    pub cancelled: bool,
}

/// Multisig admin configuration for pause proposals.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct MultisigAdmins {
    pub admins: Vec<Address>,
}

/// A pause proposal initiated by one admin, awaiting a second approval.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PauseProposal {
    pub proposer: Address,
    pub approved: bool,
}

/// Live pause state for a key's trading.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PauseState {
    pub trading_paused: bool,
    pub pause_expires_at: u32,
}

/// Record of a notice-period deprecation proposal.
///
/// Written by `propose_deprecation` and stored under
/// `DeprecationKey::Proposal(creator)`. Holders may exit at the market rate
/// until `unwind_at_timestamp`; after that point `execute_deprecation` unwinds
/// every remaining position at the last traded price.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DeprecationProposal {
    /// Key (creator address) being retired.
    pub key_id: Address,
    /// Human-readable reason supplied by the admin.
    pub reason: String,
    /// Ledger sequence at which the proposal was recorded.
    pub proposed_at_ledger: u32,
    /// Unix timestamp at (or after) which `execute_deprecation` is allowed.
    pub unwind_at_timestamp: u64,
    /// Notice period length in days, echoing the admin's input.
    pub notice_period_days: u32,
    /// `true` once `execute_deprecation` has unwound the key.
    pub executed: bool,
}

/// Record of an admin-funded retirement proposal (Issue #1111).
///
/// Written by `propose_retirement` and stored under
/// `RetirementKey::Proposal(creator)`. Holders may sell at the market rate
/// during the 7-day notice window; after that point `execute_retirement`
/// buys back every remaining position at `buyback_price`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RetirementProposal {
    /// Key (creator address) being retired.
    pub key_id: Address,
    /// Fixed XLM buyback price per key guaranteed to all holders.
    pub buyback_price: i128,
    /// Human-readable reason supplied by the admin.
    pub reason: String,
    /// Ledger sequence at which the proposal was recorded.
    pub proposed_at_ledger: u32,
    /// Unix timestamp after which `execute_retirement` is allowed.
    pub window_ends_at: u64,
    /// `true` once `execute_retirement` has completed the buyback.
    pub executed: bool,
}

/// Which side of the global-pause multisig a vote belongs to.
#[derive(Clone, Copy, PartialEq)]
pub enum GlobalVoteKind {
    Pause,
    Resume,
}

