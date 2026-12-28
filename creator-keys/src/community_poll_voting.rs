//! Live-weight community polls with replaceable votes.
//!
//! A creator opens a poll for its key holders. Each holder votes with a weight
//! equal to their liquid key balance at the ledger the vote is cast in. A
//! holder may change their choice while the poll is open: the previous weight
//! is removed from the old option and the current balance is applied to the
//! new one, so weight is never double-counted and `total_voters` only counts
//! distinct wallets.
//!
//! Unlike [`crate::community_polls`], weights are not snapshotted at creation
//! time and repeat votes replace the earlier choice instead of reverting. Poll
//! ids are global across keys so a single `poll_id` identifies a poll on its
//! own.

use crate::{
    constants, extend_key_ttl_to_full_window, read_registered_creator_profile, ContractError,
    CreatorKeysContract, CreatorKeysContractArgs, CreatorKeysContractClient,
};
use soroban_sdk::{contractimpl, contracttype, symbol_short, Address, BytesN, Env, Symbol, Vec};

/// Minimum number of options a community poll may offer.
pub const MIN_KEY_POLL_OPTIONS: u32 = 2;
/// Maximum number of options a community poll may offer.
pub const MAX_KEY_POLL_OPTIONS: u32 = 4;

/// Event name emitted when a community poll is created.
pub const COMMUNITY_POLL_CREATED_EVENT_NAME: Symbol = symbol_short!("cpoll_new");
/// Event name emitted when a holder casts or replaces a community poll vote.
pub const COMMUNITY_POLL_VOTE_EVENT_NAME: Symbol = symbol_short!("cp_vote");

/// Storage keys for live-weight community polls.
#[derive(Clone)]
#[contracttype]
pub enum CommunityPollKey {
    /// Global monotonic next poll id.
    NextId,
    /// `poll_id` -> [`CommunityPoll`].
    Poll(u32),
    /// `(poll_id, voter)` -> [`CommunityPollVote`] for choice replacement.
    Vote(u32, Address),
}

/// A live-weight community poll attached to a key.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CommunityPoll {
    pub id: u32,
    pub creator: Address,
    pub key_id: Address,
    pub question_hash: BytesN<32>,
    pub option_count: u32,
    pub expires_ledger: u32,
    /// Per-option cumulative vote weight, indexed `0..option_count`.
    pub tally: Vec<u64>,
    pub total_voters: u32,
    /// Total key supply captured when the proposal was created.
    pub total_supply_at_snapshot: u64,
    /// Quorum threshold captured when the proposal was created.
    pub quorum_bps_at_snapshot: u32,
}

/// A wallet's stored vote, retained so a later vote can replace its weight.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CommunityPollVote {
    pub option_index: u32,
    pub weight: u64,
}

/// Queryable tally view returned by [`get_tally`].
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CommunityPollTally {
    /// `(option_index, total_weight)` pairs for every option, including zeroes.
    pub tally: Vec<(u32, u64)>,
    pub total_voters: u32,
    /// Whether participation has reached the configured key quorum.
    pub quorum_met: bool,
    /// Participation as a percentage of the required quorum, capped at 10000
    /// (100%).
    pub quorum_progress_pct: u32,
}

/// Event payload emitted when a community poll is created.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CommunityPollCreatedEvent {
    pub poll_id: u32,
    pub creator: Address,
    pub key_id: Address,
    pub question_hash: BytesN<32>,
    pub option_count: u32,
    pub expires_ledger: u32,
}

/// Event payload emitted when a community poll vote is cast or replaced.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CommunityPollVoteCastEvent {
    pub poll_id: u32,
    pub voter: Address,
    pub option_index: u32,
    pub weight: u64,
    pub replaced: bool,
}

fn read_poll(env: &Env, poll_id: u32) -> Result<CommunityPoll, ContractError> {
    let key = CommunityPollKey::Poll(poll_id);
    let poll = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(ContractError::PollNotFound)?;
    extend_key_ttl_to_full_window(env, &key);
    Ok(poll)
}

fn write_poll(env: &Env, poll_id: u32, poll: &CommunityPoll) {
    let key = CommunityPollKey::Poll(poll_id);
    env.storage().persistent().set(&key, poll);
    extend_key_ttl_to_full_window(env, &key);
}

/// Creates a live-weight community poll for `key_id`.
///
/// Only `creator` may create the poll and it must be the registered creator of
/// `key_id`, otherwise [`ContractError::Unauthorized`] is returned.
pub fn create_poll(
    env: &Env,
    creator: &Address,
    key_id: &Address,
    question_hash: &BytesN<32>,
    option_count: u32,
    expires_ledger: u32,
) -> Result<u32, ContractError> {
    creator.require_auth();
    let profile = read_registered_creator_profile(env, key_id)?;
    if profile.creator != *creator {
        return Err(ContractError::Unauthorized);
    }
    if !(MIN_KEY_POLL_OPTIONS..=MAX_KEY_POLL_OPTIONS).contains(&option_count) {
        return Err(ContractError::InvalidPollOption);
    }

    let next_key = CommunityPollKey::NextId;
    let id: u32 = env.storage().persistent().get(&next_key).unwrap_or(1);
    let next_id = id.checked_add(1).ok_or(ContractError::Overflow)?;

    let mut tally: Vec<u64> = Vec::new(env);
    let mut index = 0u32;
    while index < option_count {
        tally.push_back(0);
        index += 1;
    }

    let poll = CommunityPoll {
        id,
        creator: creator.clone(),
        key_id: key_id.clone(),
        question_hash: question_hash.clone(),
        option_count,
        expires_ledger,
        tally,
        total_voters: 0,
        total_supply_at_snapshot: u64::from(profile.supply),
        quorum_bps_at_snapshot: env
            .storage()
            .persistent()
            .get(&constants::storage::quorum_bps(key_id))
            .unwrap_or(1_000),
    };
    write_poll(env, id, &poll);

    env.storage().persistent().set(&next_key, &next_id);
    extend_key_ttl_to_full_window(env, &next_key);

    env.events().publish(
        (
            COMMUNITY_POLL_CREATED_EVENT_NAME,
            key_id.clone(),
            creator.clone(),
        ),
        CommunityPollCreatedEvent {
            poll_id: id,
            creator: creator.clone(),
            key_id: key_id.clone(),
            question_hash: question_hash.clone(),
            option_count,
            expires_ledger,
        },
    );
    Ok(id)
}

/// Casts or replaces `voter`'s vote on `poll_id` using their current balance.
pub fn vote(
    env: &Env,
    voter: &Address,
    poll_id: u32,
    option_index: u32,
) -> Result<(), ContractError> {
    voter.require_auth();
    let mut poll = read_poll(env, poll_id)?;

    if env.ledger().sequence() >= poll.expires_ledger {
        return Err(ContractError::PollClosed);
    }
    if option_index >= poll.option_count {
        return Err(ContractError::InvalidPollOption);
    }

    let balance_key = constants::storage::holder_balance_key(&poll.key_id, voter);
    let balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
    if balance == 0 {
        return Err(ContractError::NotAHolder);
    }
    let weight = u64::from(balance);

    let vote_key = CommunityPollKey::Vote(poll_id, voter.clone());
    let previous: Option<CommunityPollVote> = env.storage().persistent().get(&vote_key);
    let replaced = previous.is_some();
    if let Some(previous_vote) = previous {
        let previous_total = poll
            .tally
            .get(previous_vote.option_index)
            .ok_or(ContractError::InvalidPollOption)?;
        let updated_previous_total = previous_total
            .checked_sub(previous_vote.weight)
            .ok_or(ContractError::Overflow)?;
        poll.tally
            .set(previous_vote.option_index, updated_previous_total);
    } else {
        poll.total_voters = poll
            .total_voters
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;
    }

    let selected_total = poll
        .tally
        .get(option_index)
        .ok_or(ContractError::InvalidPollOption)?;
    let updated_selected_total = selected_total
        .checked_add(weight)
        .ok_or(ContractError::Overflow)?;
    poll.tally.set(option_index, updated_selected_total);
    write_poll(env, poll_id, &poll);

    env.storage().persistent().set(
        &vote_key,
        &CommunityPollVote {
            option_index,
            weight,
        },
    );
    extend_key_ttl_to_full_window(env, &vote_key);

    env.events().publish(
        (COMMUNITY_POLL_VOTE_EVENT_NAME, poll_id, voter.clone()),
        CommunityPollVoteCastEvent {
            poll_id,
            voter: voter.clone(),
            option_index,
            weight,
            replaced,
        },
    );
    Ok(())
}

/// Returns the current per-option tally and distinct voter count for `poll_id`.
pub fn get_tally(env: &Env, poll_id: u32) -> Result<CommunityPollTally, ContractError> {
    let poll = read_poll(env, poll_id)?;
    let mut entries: Vec<(u32, u64)> = Vec::new(env);
    let mut total_voted_weight = 0u64;
    let mut index = 0u32;
    while index < poll.option_count {
        let total_weight = poll
            .tally
            .get(index)
            .ok_or(ContractError::InvalidPollOption)?;
        total_voted_weight = total_voted_weight
            .checked_add(total_weight)
            .ok_or(ContractError::Overflow)?;
        entries.push_back((index, total_weight));
        index += 1;
    }
    let required =
        u128::from(poll.total_supply_at_snapshot) * u128::from(poll.quorum_bps_at_snapshot);
    let participation = u128::from(total_voted_weight) * 10_000;
    let quorum_met = participation >= required;
    let quorum_progress_pct = if required == 0 {
        10_000
    } else {
        ((participation * 10_000) / required).min(10_000) as u32
    };
    Ok(CommunityPollTally {
        tally: entries,
        total_voters: poll.total_voters,
        quorum_met,
        quorum_progress_pct,
    })
}

/// Returns the stored community poll metadata and raw per-option tally.
pub fn get_poll(env: &Env, poll_id: u32) -> Result<CommunityPoll, ContractError> {
    read_poll(env, poll_id)
}

#[contractimpl]
impl CreatorKeysContract {
    /// Configures the minimum participation required for key-governance polls.
    /// Only the protocol admin may change it; values are basis points of the
    /// supply snapshot captured when each poll is created.
    pub fn set_quorum_threshold(
        env: Env,
        admin: Address,
        key_id: Address,
        quorum_bps: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        crate::assert_is_admin(&env, &admin)?;
        if quorum_bps == 0 || quorum_bps > 10_000 {
            return Err(ContractError::InvalidFeeConfig);
        }
        let key = constants::storage::quorum_bps(&key_id);
        env.storage().persistent().set(&key, &quorum_bps);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Creates a live-weight community poll for the creator's key holders.
    ///
    /// # Authorization
    /// Requires authorization from `creator`, who must be the registered
    /// creator for `key_id`.
    ///
    /// # Errors
    /// Returns [`ContractError::NotRegistered`] if `key_id` has no registered
    /// creator, [`ContractError::Unauthorized`] if `creator` is not that
    /// registered creator, [`ContractError::InvalidPollOption`] if
    /// `option_count` is outside the supported range, or
    /// [`ContractError::Overflow`] if the next poll ID cannot be incremented.
    pub fn create_community_poll(
        env: Env,
        creator: Address,
        key_id: Address,
        question_hash: BytesN<32>,
        option_count: u32,
        expires_ledger: u32,
    ) -> Result<u32, ContractError> {
        create_poll(
            &env,
            &creator,
            &key_id,
            &question_hash,
            option_count,
            expires_ledger,
        )
    }

    /// Casts or replaces the caller's weighted vote on a community poll.
    ///
    /// # Authorization
    /// Requires authorization from `voter`.
    ///
    /// # Errors
    /// Returns [`ContractError::PollNotFound`] if `poll_id` does not exist,
    /// [`ContractError::PollClosed`] if the poll has expired,
    /// [`ContractError::InvalidPollOption`] if `option_index` is out of range,
    /// [`ContractError::NotAHolder`] if `voter` has no balance for the key, or
    /// [`ContractError::Overflow`] if a voter count or tally cannot be updated.
    pub fn vote(
        env: Env,
        voter: Address,
        poll_id: u32,
        option_index: u32,
    ) -> Result<(), ContractError> {
        self::vote(&env, &voter, poll_id, option_index)
    }

    /// Returns the current per-option tally and distinct voter count.
    pub fn get_tally(env: Env, poll_id: u32) -> Result<CommunityPollTally, ContractError> {
        self::get_tally(&env, poll_id)
    }

    /// Returns a community poll's stored metadata and current tally.
    pub fn get_community_poll(env: Env, poll_id: u32) -> Result<CommunityPoll, ContractError> {
        self::get_poll(&env, poll_id)
    }
}
