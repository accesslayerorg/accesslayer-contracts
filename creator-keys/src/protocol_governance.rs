//! Holder governance with a fixed electorate, snapshot weights and delayed execution.
use crate::{
    assert_is_admin, balance_checkpoints, constants, extend_key_ttl_to_full_window,
    read_registered_creator_profile, ContractError, CreatorKeysContract, CreatorKeysContractArgs,
    CreatorKeysContractClient,
};
use common::guard::ReentrancyGuard;
use soroban_sdk::{contractimpl, contracttype, symbol_short, Address, Env, String};

pub const VOTING_SECONDS: u64 = 72 * 60 * 60;
pub const EXECUTION_DELAY_SECONDS: u64 = 24 * 60 * 60;
pub const MAX_GOVERNANCE_HOLDERS: u32 = 1_000;

/// Fixed-point precision used by conviction voting.
pub const CONVICTION_SCALE: i128 = 1_000_000;
/// Per-ledger decay factor (99%).  Keeping this as an integer ratio makes the
/// recurrence deterministic on-chain and avoids floating point arithmetic.
pub const CONVICTION_DECAY: i128 = 990_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum ProtocolParameter {
    KeyPrice,
    CurveSlope,
    BondSlash,
}

#[derive(Clone)]
#[contracttype]
pub struct GovernanceConfig {
    pub key_id: Address,
    pub minimum_balance: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ProtocolProposal {
    pub id: u32,
    pub proposer: Address,
    pub key_id: Address,
    pub parameter: ProtocolParameter,
    pub new_value: i128,
    pub description: String,
    pub snapshot_supply: u32,
    pub voting_ends_at: u64,
    pub executable_at: u64,
    pub votes_for: u64,
    pub votes_against: u64,
    pub executed: bool,
}

/// A treasury funding request governed by continuous conviction.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FundingProposal {
    pub id: u32,
    pub proposer: Address,
    pub requested_amount: i128,
    pub description: String,
    pub created_at_ledger: u32,
    pub executed: bool,
}

#[derive(Clone)]
#[contracttype]
pub enum GovernanceKey {
    ProtocolGovConfig,
    ProtocolGovNextId,
    ProtocolGovProposal(u32),
    ProtocolGovWeight(u32, Address),
    ProtocolGovVoted(u32, Address),
    FundingProposal(u32),
    FundingStake(u32, Address),
    FundingStakeTotal(Address),
    FundingProposalStakeTotal(u32),
    FundingConviction(u32),
    FundingLastLedger(u32),
}

fn funding_proposal(env: &Env, id: u32) -> Result<FundingProposal, ContractError> {
    let key = GovernanceKey::FundingProposal(id);
    let proposal = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(ContractError::ProposalNotFound)?;
    extend_key_ttl_to_full_window(env, &key);
    Ok(proposal)
}

fn fixed_pow(mut base: i128, mut exponent: u32) -> i128 {
    let mut result = CONVICTION_SCALE;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = result * base / CONVICTION_SCALE;
        }
        exponent >>= 1;
        if exponent > 0 {
            base = base * base / CONVICTION_SCALE;
        }
    }
    result
}

/// Applies x' = x * decay + stake for every elapsed ledger, in closed form.
/// The closed form avoids an unbounded loop when a proposal is not touched for
/// a long time while retaining the same fixed-point recurrence.
fn conviction_at(env: &Env, proposal_id: u32, stake: i128) -> Result<i128, ContractError> {
    let current: i128 = env
        .storage()
        .persistent()
        .get(&GovernanceKey::FundingConviction(proposal_id))
        .unwrap_or(0);
    let last: u32 = env
        .storage()
        .persistent()
        .get(&GovernanceKey::FundingLastLedger(proposal_id))
        .unwrap_or(env.ledger().sequence());
    let elapsed = env.ledger().sequence().saturating_sub(last);
    if elapsed == 0 || stake == 0 {
        return Ok(current);
    }
    let decay_n = fixed_pow(CONVICTION_DECAY, elapsed);
    let retained = current
        .checked_mul(decay_n)
        .ok_or(ContractError::Overflow)?
        / CONVICTION_SCALE;
    let geometric = CONVICTION_SCALE
        .checked_sub(decay_n)
        .ok_or(ContractError::Overflow)?;
    let accumulated = stake
        .checked_mul(CONVICTION_SCALE)
        .ok_or(ContractError::Overflow)?
        .checked_mul(geometric)
        .ok_or(ContractError::Overflow)?
        / (CONVICTION_SCALE - CONVICTION_DECAY);
    retained
        .checked_add(accumulated)
        .ok_or(ContractError::Overflow)
}

fn refresh_conviction(env: &Env, proposal_id: u32, stake: i128) -> Result<i128, ContractError> {
    let conviction = conviction_at(env, proposal_id, stake)?;
    let key = GovernanceKey::FundingConviction(proposal_id);
    env.storage().persistent().set(&key, &conviction);
    env.storage().persistent().set(
        &GovernanceKey::FundingLastLedger(proposal_id),
        &env.ledger().sequence(),
    );
    extend_key_ttl_to_full_window(env, &key);
    extend_key_ttl_to_full_window(env, &GovernanceKey::FundingLastLedger(proposal_id));
    Ok(conviction)
}

fn read_proposal(env: &Env, id: u32) -> Result<ProtocolProposal, ContractError> {
    let key = GovernanceKey::ProtocolGovProposal(id);
    let proposal = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(ContractError::ProposalNotFound)?;
    extend_key_ttl_to_full_window(env, &key);
    Ok(proposal)
}

#[contractimpl]
impl CreatorKeysContract {
    /// Creates a treasury funding request whose support is accumulated over
    /// time instead of being decided by a one-shot vote.
    pub fn create_funding_proposal(
        env: Env,
        proposer: Address,
        requested_amount: i128,
        description: String,
    ) -> Result<u32, ContractError> {
        proposer.require_auth();
        if requested_amount <= 0 || description.is_empty() || description.len() > 1_024 {
            return Err(ContractError::NotPositiveAmount);
        }
        let config: GovernanceConfig = env
            .storage()
            .persistent()
            .get(&GovernanceKey::ProtocolGovConfig)
            .ok_or(ContractError::Unauthorized)?;
        let balance = Self::get_key_balance(env.clone(), config.key_id, proposer.clone());
        if balance < config.minimum_balance {
            return Err(ContractError::InsufficientBalance);
        }
        let id: u32 = env
            .storage()
            .persistent()
            .get(&GovernanceKey::ProtocolGovNextId)
            .unwrap_or(0);
        let next_id = id.checked_add(1).ok_or(ContractError::Overflow)?;
        let proposal = FundingProposal {
            id,
            proposer: proposer.clone(),
            requested_amount,
            description,
            created_at_ledger: env.ledger().sequence(),
            executed: false,
        };
        env.storage()
            .persistent()
            .set(&GovernanceKey::FundingProposal(id), &proposal);
        env.storage()
            .persistent()
            .set(&GovernanceKey::FundingConviction(id), &0i128);
        env.storage().persistent().set(
            &GovernanceKey::FundingLastLedger(id),
            &env.ledger().sequence(),
        );
        env.storage()
            .persistent()
            .set(&GovernanceKey::ProtocolGovNextId, &next_id);
        extend_key_ttl_to_full_window(&env, &GovernanceKey::FundingProposal(id));
        extend_key_ttl_to_full_window(&env, &GovernanceKey::FundingConviction(id));
        extend_key_ttl_to_full_window(&env, &GovernanceKey::FundingLastLedger(id));
        extend_key_ttl_to_full_window(&env, &GovernanceKey::ProtocolGovNextId);
        env.events()
            .publish((symbol_short!("fund_new"), id, proposer), proposal);
        Ok(id)
    }

    /// Adds holder stake to a funding request. A holder's aggregate stake is
    /// capped by their current key balance across all funding proposals.
    pub fn stake_on(
        env: Env,
        holder: Address,
        proposal_id: u32,
        amount: i128,
    ) -> Result<(), ContractError> {
        holder.require_auth();
        let proposal = funding_proposal(&env, proposal_id)?;
        if proposal.executed || amount <= 0 {
            return Err(ContractError::ActionNotPending);
        }
        let config: GovernanceConfig = env
            .storage()
            .persistent()
            .get(&GovernanceKey::ProtocolGovConfig)
            .ok_or(ContractError::Unauthorized)?;
        let balance = i128::from(Self::get_key_balance(
            env.clone(),
            config.key_id,
            holder.clone(),
        ));
        let total_key = GovernanceKey::FundingStakeTotal(holder.clone());
        let total: i128 = env.storage().persistent().get(&total_key).unwrap_or(0);
        if amount > balance.saturating_sub(total) {
            return Err(ContractError::InsufficientBalance);
        }
        let stake_key = GovernanceKey::FundingStake(proposal_id, holder.clone());
        let old: i128 = env.storage().persistent().get(&stake_key).unwrap_or(0);
        let new_stake = old.checked_add(amount).ok_or(ContractError::Overflow)?;
        let new_total = total.checked_add(amount).ok_or(ContractError::Overflow)?;
        let proposal_total_key = GovernanceKey::FundingProposalStakeTotal(proposal_id);
        let proposal_total: i128 = env
            .storage()
            .persistent()
            .get(&proposal_total_key)
            .unwrap_or(0);
        refresh_conviction(&env, proposal_id, proposal_total)?;
        env.storage().persistent().set(&stake_key, &new_stake);
        env.storage().persistent().set(&total_key, &new_total);
        env.storage().persistent().set(
            &proposal_total_key,
            &(proposal_total
                .checked_add(amount)
                .ok_or(ContractError::Overflow)?),
        );
        extend_key_ttl_to_full_window(&env, &stake_key);
        extend_key_ttl_to_full_window(&env, &total_key);
        env.events()
            .publish((symbol_short!("staked"), proposal_id, holder), amount);
        Ok(())
    }

    /// Removes a holder's stake and refreshes the proposal's decayed signal.
    pub fn withdraw_stake(
        env: Env,
        holder: Address,
        proposal_id: u32,
        amount: i128,
    ) -> Result<(), ContractError> {
        holder.require_auth();
        let proposal = funding_proposal(&env, proposal_id)?;
        if proposal.executed || amount <= 0 {
            return Err(ContractError::ActionNotPending);
        }
        let stake_key = GovernanceKey::FundingStake(proposal_id, holder.clone());
        let old: i128 = env.storage().persistent().get(&stake_key).unwrap_or(0);
        if amount > old {
            return Err(ContractError::InsufficientBalance);
        }
        let new_stake = old.checked_sub(amount).ok_or(ContractError::Overflow)?;
        let total_key = GovernanceKey::FundingStakeTotal(holder.clone());
        let total: i128 = env.storage().persistent().get(&total_key).unwrap_or(0);
        let proposal_total_key = GovernanceKey::FundingProposalStakeTotal(proposal_id);
        let proposal_total: i128 = env
            .storage()
            .persistent()
            .get(&proposal_total_key)
            .unwrap_or(0);
        refresh_conviction(&env, proposal_id, proposal_total)?;
        env.storage().persistent().set(&stake_key, &new_stake);
        env.storage()
            .persistent()
            .set(&total_key, &total.saturating_sub(amount));
        env.storage()
            .persistent()
            .set(&proposal_total_key, &proposal_total.saturating_sub(amount));
        extend_key_ttl_to_full_window(&env, &stake_key);
        extend_key_ttl_to_full_window(&env, &total_key);
        env.events()
            .publish((symbol_short!("unstaked"), proposal_id, holder), amount);
        Ok(())
    }

    /// Returns the current conviction signal, including decay since its last
    /// write, without mutating storage.
    pub fn conviction_of(env: Env, proposal_id: u32) -> Result<i128, ContractError> {
        let _ = funding_proposal(&env, proposal_id)?;
        let conviction: i128 = env
            .storage()
            .persistent()
            .get(&GovernanceKey::FundingConviction(proposal_id))
            .unwrap_or(0);
        let stake: i128 = env
            .storage()
            .persistent()
            .get(&GovernanceKey::FundingProposalStakeTotal(proposal_id))
            .unwrap_or(0);
        let last: u32 = env
            .storage()
            .persistent()
            .get(&GovernanceKey::FundingLastLedger(proposal_id))
            .unwrap_or(env.ledger().sequence());
        let elapsed = env.ledger().sequence().saturating_sub(last);
        if elapsed == 0 {
            return Ok(conviction);
        }
        let decay_n = fixed_pow(CONVICTION_DECAY, elapsed);
        let retained = conviction
            .checked_mul(decay_n)
            .ok_or(ContractError::Overflow)?
            / CONVICTION_SCALE;
        let accumulated = stake
            .checked_mul(CONVICTION_SCALE)
            .ok_or(ContractError::Overflow)?
            .checked_mul(CONVICTION_SCALE - decay_n)
            .ok_or(ContractError::Overflow)?
            / (CONVICTION_SCALE - CONVICTION_DECAY);
        retained
            .checked_add(accumulated)
            .ok_or(ContractError::Overflow)
    }

    /// Returns the threshold for a treasury request. It scales linearly with
    /// the requested share of the current treasury balance.
    pub fn threshold_for(env: Env, requested_amount: i128) -> Result<i128, ContractError> {
        if requested_amount <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let treasury = crate::read_treasury_balance(&env).max(1);
        requested_amount
            .checked_mul(CONVICTION_SCALE)
            .ok_or(ContractError::Overflow)
            .map(|v| v / treasury)
    }

    /// Executes a funding request once its decayed conviction crosses the
    /// treasury-share threshold. The treasury is debited atomically.
    pub fn execute(env: Env, proposal_id: u32) -> Result<(), ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        let mut proposal = funding_proposal(&env, proposal_id)?;
        if proposal.executed {
            return Err(ContractError::ActionNotPending);
        }
        let total_stake: i128 = env
            .storage()
            .persistent()
            .get(&GovernanceKey::FundingProposalStakeTotal(proposal_id))
            .unwrap_or(0);
        let conviction = refresh_conviction(&env, proposal_id, total_stake)?;
        if conviction < Self::threshold_for(env.clone(), proposal.requested_amount)? {
            return Err(ContractError::Unauthorized);
        }
        let treasury = crate::read_treasury_balance(&env);
        if proposal.requested_amount > treasury {
            return Err(ContractError::InsufficientTreasuryBalance);
        }
        let remaining = treasury
            .checked_sub(proposal.requested_amount)
            .ok_or(ContractError::Overflow)?;
        env.storage()
            .persistent()
            .set(&constants::storage::TREASURY_BALANCE, &remaining);
        extend_key_ttl_to_full_window(&env, &constants::storage::TREASURY_BALANCE);
        proposal.executed = true;
        env.storage()
            .persistent()
            .set(&GovernanceKey::FundingProposal(proposal_id), &proposal);
        env.events()
            .publish((symbol_short!("proposal_executed"), proposal_id), proposal);
        Ok(())
    }
    /// Admin selects the protocol's electorate once. Proposers cannot choose
    /// their own quorum, eligibility, voting window or executable parameter set.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::AlreadyInitialized`
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotRegistered`
    pub fn configure_protocol_governance(
        env: Env,
        admin: Address,
        key_id: Address,
        minimum_balance: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        read_registered_creator_profile(&env, &key_id)?;
        if minimum_balance == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        if env
            .storage()
            .persistent()
            .has(&GovernanceKey::ProtocolGovConfig)
        {
            return Err(ContractError::AlreadyInitialized);
        }
        env.storage().persistent().set(
            &GovernanceKey::ProtocolGovConfig,
            &GovernanceConfig {
                key_id,
                minimum_balance,
            },
        );
        extend_key_ttl_to_full_window(&env, &GovernanceKey::ProtocolGovConfig);
        Ok(())
    }

    /// Opens a protocol governance proposal to change `parameter` to `new_value` and returns its
    /// id.
    ///
    /// # Authorization
    ///
    /// `proposer` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::InsufficientSupply`
    /// - `ContractError::BondExecutionFailed`
    /// - `ContractError::SnapshotHolderLimitExceeded`
    /// - `ContractError::Overflow`
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `gov_new`.
    pub fn create_proposal(
        env: Env,
        proposer: Address,
        parameter: ProtocolParameter,
        new_value: i128,
        description: String,
    ) -> Result<u32, ContractError> {
        proposer.require_auth();
        let config: GovernanceConfig = env
            .storage()
            .persistent()
            .get(&GovernanceKey::ProtocolGovConfig)
            .ok_or(ContractError::Unauthorized)?;
        extend_key_ttl_to_full_window(&env, &GovernanceKey::ProtocolGovConfig);
        if Self::get_key_balance(env.clone(), config.key_id.clone(), proposer.clone())
            < config.minimum_balance
        {
            return Err(ContractError::InsufficientBalance);
        }
        if new_value < 0
            || (parameter == ProtocolParameter::KeyPrice && new_value == 0)
            || (parameter == ProtocolParameter::BondSlash && (new_value == 0 || new_value > 10_000))
            || description.is_empty()
            || description.len() > 1_024
        {
            return Err(ContractError::NotPositiveAmount);
        }
        let supply = read_registered_creator_profile(&env, &config.key_id)?.supply;
        if supply == 0 {
            return Err(ContractError::InsufficientSupply);
        }
        if parameter == ProtocolParameter::BondSlash
            && crate::performance_bonds::get_status(&env, &config.key_id)
                .map(|status| status.releasable <= 0)
                .unwrap_or(true)
        {
            return Err(ContractError::BondExecutionFailed);
        }
        let total_holders = crate::holder_registry_count_internal(&env, &config.key_id, true);
        if total_holders > MAX_GOVERNANCE_HOLDERS {
            return Err(ContractError::SnapshotHolderLimitExceeded);
        }
        let id: u32 = env
            .storage()
            .persistent()
            .get(&GovernanceKey::ProtocolGovNextId)
            .unwrap_or(0);
        let next_id = id.checked_add(1).ok_or(ContractError::Overflow)?;
        let voting_ends_at = env
            .ledger()
            .timestamp()
            .checked_add(VOTING_SECONDS)
            .ok_or(ContractError::Overflow)?;
        let executable_at = voting_ends_at
            .checked_add(EXECUTION_DELAY_SECONDS)
            .ok_or(ContractError::Overflow)?;
        // Snapshot weights from the historical checkpoint at this ledger so a
        // later trade cannot change the electorate after the proposal opens.
        let snapshot_ledger = env.ledger().sequence();
        let mut offset: u32 = 0;
        while offset < total_holders {
            let batch = crate::read_holder_registry_batch(
                &env,
                &config.key_id,
                offset,
                crate::HOLDER_REGISTRY_BATCH_SIZE,
                true,
            );
            if batch.is_empty() {
                break;
            }
            for holder in batch.iter() {
                let balance = balance_checkpoints::balance_at_or_live(
                    &env,
                    &config.key_id,
                    &holder,
                    snapshot_ledger,
                );
                let key = GovernanceKey::ProtocolGovWeight(id, holder);
                env.storage().persistent().set(&key, &balance);
                extend_key_ttl_to_full_window(&env, &key);
            }
            offset = offset.saturating_add(crate::HOLDER_REGISTRY_BATCH_SIZE);
        }
        let proposal = ProtocolProposal {
            id,
            proposer: proposer.clone(),
            key_id: config.key_id,
            parameter,
            new_value,
            description,
            snapshot_supply: supply,
            voting_ends_at,
            executable_at,
            votes_for: 0,
            votes_against: 0,
            executed: false,
        };
        let key = GovernanceKey::ProtocolGovProposal(id);
        env.storage().persistent().set(&key, &proposal);
        extend_key_ttl_to_full_window(&env, &key);
        env.storage()
            .persistent()
            .set(&GovernanceKey::ProtocolGovNextId, &next_id);
        extend_key_ttl_to_full_window(&env, &GovernanceKey::ProtocolGovNextId);
        env.events()
            .publish((symbol_short!("gov_new"), proposer), proposal);
        Ok(id)
    }

    /// Casts `voter`'s vote on protocol proposal `proposal_id` while its voting period is open.
    /// Each address can vote once.
    ///
    /// # Authorization
    ///
    /// `voter` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::DeadlinePassed`
    /// - `ContractError::AlreadyApproved`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProposalNotFound`
    ///
    /// # Events
    ///
    /// Emits `gov_vote`.
    pub fn cast_proposal_vote(
        env: Env,
        voter: Address,
        proposal_id: u32,
        support: bool,
    ) -> Result<(), ContractError> {
        voter.require_auth();
        let mut proposal = read_proposal(&env, proposal_id)?;
        if env.ledger().timestamp() >= proposal.voting_ends_at || proposal.executed {
            return Err(ContractError::DeadlinePassed);
        }
        let voted = GovernanceKey::ProtocolGovVoted(proposal_id, voter.clone());
        if env.storage().persistent().has(&voted) {
            return Err(ContractError::AlreadyApproved);
        }
        let weight_key = GovernanceKey::ProtocolGovWeight(proposal_id, voter.clone());
        let weight: u32 = env.storage().persistent().get(&weight_key).unwrap_or(0);
        if weight == 0 {
            return Err(ContractError::InsufficientBalance);
        }
        extend_key_ttl_to_full_window(&env, &weight_key);
        if support {
            proposal.votes_for = proposal
                .votes_for
                .checked_add(u64::from(weight))
                .ok_or(ContractError::Overflow)?;
        } else {
            proposal.votes_against = proposal
                .votes_against
                .checked_add(u64::from(weight))
                .ok_or(ContractError::Overflow)?;
        }
        env.storage().persistent().set(&voted, &true);
        extend_key_ttl_to_full_window(&env, &voted);
        env.storage()
            .persistent()
            .set(&GovernanceKey::ProtocolGovProposal(proposal_id), &proposal);
        env.events().publish(
            (symbol_short!("gov_vote"), proposal_id, voter),
            (support, weight),
        );
        Ok(())
    }

    /// Permissionless execution, after 72h voting and a further 24h delay.
    /// At least 10% of snapshot supply must vote, with a strict yes majority.
    ///
    /// # Errors
    ///
    /// - `ContractError::ActionNotPending`
    /// - `ContractError::TimelockNotElapsed`
    /// - `ContractError::Overflow`
    /// - `ContractError::Unauthorized`
    /// - `ContractError::BondExecutionFailed`
    /// - `ContractError::ProposalNotFound`
    pub fn execute_proposal(env: Env, proposal_id: u32) -> Result<(), ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        let mut proposal = read_proposal(&env, proposal_id)?;
        if proposal.executed {
            return Err(ContractError::ActionNotPending);
        }
        if env.ledger().timestamp() < proposal.executable_at {
            return Err(ContractError::TimelockNotElapsed);
        }
        let turnout = proposal
            .votes_for
            .checked_add(proposal.votes_against)
            .ok_or(ContractError::Overflow)?;
        if turnout * 10 < u64::from(proposal.snapshot_supply)
            || proposal.votes_for <= proposal.votes_against
        {
            return Err(ContractError::Unauthorized);
        }
        if proposal.parameter == ProtocolParameter::BondSlash {
            crate::performance_bonds::slash_after_governance(
                &env,
                &proposal.key_id,
                proposal.new_value as u32,
                &proposal.description,
            )
            .map_err(|_| ContractError::BondExecutionFailed)?;
        } else {
            let parameter_key = match proposal.parameter {
                ProtocolParameter::KeyPrice => constants::storage::KEY_PRICE,
                ProtocolParameter::CurveSlope => constants::storage::CURVE_SLOPE,
                ProtocolParameter::BondSlash => return Err(ContractError::BondExecutionFailed),
            };
            env.storage()
                .persistent()
                .set(&parameter_key, &proposal.new_value);
            extend_key_ttl_to_full_window(&env, &parameter_key);
        }
        proposal.executed = true;
        env.storage()
            .persistent()
            .set(&GovernanceKey::ProtocolGovProposal(proposal_id), &proposal);
        env.events()
            .publish((symbol_short!("gov_exec"), proposal_id), proposal);
        Ok(())
    }

    /// Returns protocol governance proposal `proposal_id`.
    ///
    /// # Errors
    ///
    /// - `ContractError::ProposalNotFound`
    pub fn get_protocol_proposal(
        env: Env,
        proposal_id: u32,
    ) -> Result<ProtocolProposal, ContractError> {
        read_proposal(&env, proposal_id)
    }
}
