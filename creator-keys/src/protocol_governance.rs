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
pub const EXECUTION_DELAY_LEDGER_COUNT: u32 = 17_280;
pub const MAX_GOVERNANCE_HOLDERS: u32 = 1_000;
/// 72 hours at the repository's five-second-per-ledger planning interval.
pub const VOTING_LEDGER_COUNT: u32 = 51_840;
pub const MAX_RAGEQUIT_BPS: u32 = 10_000;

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

#[derive(Clone)]
#[contracttype]
pub struct RagequitConfig {
    pub ragequit_window_ledgers: u32,
    pub max_ragequit_bps: u32,
}

#[derive(Clone)]
#[contracttype]
struct ProposalRagequitTerms {
    starts_at_ledger: u32,
    ends_at_ledger: u32,
    max_ragequit_bps: u32,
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

#[derive(Clone)]
#[contracttype]
pub enum GovernanceKey {
    ProtocolGovConfig,
    ProtocolGovNextId,
    ProtocolGovProposal(u32),
    ProtocolGovWeight(u32, Address),
    ProtocolGovVoted(u32, Address),
    ProtocolGovVoteSupport(u32, Address),
    ProtocolGovRagequitConfig,
    ProtocolGovRagequitTerms(u32),
    ProtocolGovRagequitExited(u32),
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

fn read_ragequit_terms(env: &Env, id: u32) -> Option<ProposalRagequitTerms> {
    let key = GovernanceKey::ProtocolGovRagequitTerms(id);
    let terms = env.storage().persistent().get(&key)?;
    extend_key_ttl_to_full_window(env, &key);
    Some(terms)
}

fn proposal_passed(proposal: &ProtocolProposal) -> Result<bool, ContractError> {
    let turnout = proposal
        .votes_for
        .checked_add(proposal.votes_against)
        .ok_or(ContractError::Overflow)?;
    let required_turnout = u64::from(proposal.snapshot_supply)
        .checked_add(9)
        .ok_or(ContractError::Overflow)?
        / 10;
    Ok(turnout >= required_turnout && proposal.votes_for > proposal.votes_against)
}

fn ragequit_open_for(env: &Env, proposal: &ProtocolProposal) -> Result<bool, ContractError> {
    if proposal.executed || env.ledger().timestamp() < proposal.voting_ends_at {
        return Ok(false);
    }
    if !proposal_passed(proposal)? {
        return Ok(false);
    }
    let Some(terms) = read_ragequit_terms(env, proposal.id) else {
        return Ok(false);
    };
    let ledger = env.ledger().sequence();
    Ok(terms.max_ragequit_bps > 0
        && terms.starts_at_ledger <= ledger
        && ledger < terms.ends_at_ledger)
}

fn pro_rata_payout(reserve: i128, amount: u32, supply: u32) -> Result<i128, ContractError> {
    if supply == 0 || amount > supply || reserve < 0 {
        return Err(ContractError::InsufficientEscrow);
    }
    if amount == supply {
        return Ok(reserve);
    }
    let denominator = i128::from(supply);
    let quantity = i128::from(amount);
    let whole = reserve
        .checked_div(denominator)
        .and_then(|value| value.checked_mul(quantity))
        .ok_or(ContractError::Overflow)?;
    let remainder = reserve
        .checked_rem(denominator)
        .and_then(|value| value.checked_mul(quantity))
        .and_then(|value| value.checked_div(denominator))
        .ok_or(ContractError::Overflow)?;
    whole.checked_add(remainder).ok_or(ContractError::Overflow)
}

#[contractimpl]
impl CreatorKeysContract {
    /// Admin selects the protocol's electorate once. Proposers cannot choose
    /// their own quorum, eligibility, voting window or executable parameter set.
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

    /// Sets the ledger window and per-proposal exit cap used by new proposals.
    /// Existing proposals keep the settings captured when they were created.
    pub fn configure_protocol_ragequit(
        env: Env,
        admin: Address,
        ragequit_window_ledgers: u32,
        max_ragequit_bps: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if !env
            .storage()
            .persistent()
            .has(&GovernanceKey::ProtocolGovConfig)
        {
            return Err(ContractError::Unauthorized);
        }
        if ragequit_window_ledgers == 0 || max_ragequit_bps == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let max_window_ledgers = crate::CREATOR_TTL_LEDGERS
            .checked_sub(VOTING_LEDGER_COUNT)
            .and_then(|value| value.checked_sub(EXECUTION_DELAY_LEDGER_COUNT))
            .ok_or(ContractError::Overflow)?;
        if max_ragequit_bps > MAX_RAGEQUIT_BPS || ragequit_window_ledgers > max_window_ledgers {
            return Err(ContractError::LimitTooHigh);
        }
        let key = GovernanceKey::ProtocolGovRagequitConfig;
        env.storage().persistent().set(
            &key,
            &RagequitConfig {
                ragequit_window_ledgers,
                max_ragequit_bps,
            },
        );
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Returns the current rage-quit settings, or zero values when disabled.
    pub fn get_protocol_ragequit_config(env: Env) -> RagequitConfig {
        let key = GovernanceKey::ProtocolGovRagequitConfig;
        let config = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or(RagequitConfig {
                ragequit_window_ledgers: 0,
                max_ragequit_bps: 0,
            });
        if env.storage().persistent().has(&key) {
            extend_key_ttl_to_full_window(&env, &key);
        }
        config
    }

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
        let ragequit_config: RagequitConfig = env
            .storage()
            .persistent()
            .get(&GovernanceKey::ProtocolGovRagequitConfig)
            .unwrap_or(RagequitConfig {
                ragequit_window_ledgers: 0,
                max_ragequit_bps: 0,
            });
        let ragequit_config_key = GovernanceKey::ProtocolGovRagequitConfig;
        if env.storage().persistent().has(&ragequit_config_key) {
            extend_key_ttl_to_full_window(&env, &ragequit_config_key);
        }
        let starts_at_ledger = env
            .ledger()
            .sequence()
            .checked_add(VOTING_LEDGER_COUNT)
            .ok_or(ContractError::Overflow)?;
        let ends_at_ledger = starts_at_ledger
            .checked_add(ragequit_config.ragequit_window_ledgers)
            .ok_or(ContractError::Overflow)?;
        let instance_ttl = VOTING_LEDGER_COUNT
            .checked_add(ragequit_config.ragequit_window_ledgers)
            .and_then(|value| value.checked_add(EXECUTION_DELAY_LEDGER_COUNT))
            .ok_or(ContractError::Overflow)?;
        env.storage()
            .instance()
            .extend_ttl(instance_ttl, instance_ttl);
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
        let ragequit_terms_key = GovernanceKey::ProtocolGovRagequitTerms(id);
        env.storage().persistent().set(
            &ragequit_terms_key,
            &ProposalRagequitTerms {
                starts_at_ledger,
                ends_at_ledger,
                max_ragequit_bps: ragequit_config.max_ragequit_bps,
            },
        );
        extend_key_ttl_to_full_window(&env, &ragequit_terms_key);
        env.storage()
            .persistent()
            .set(&GovernanceKey::ProtocolGovNextId, &next_id);
        extend_key_ttl_to_full_window(&env, &GovernanceKey::ProtocolGovNextId);
        env.events()
            .publish((symbol_short!("gov_new"), proposer), proposal);
        Ok(id)
    }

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
        let vote_support = GovernanceKey::ProtocolGovVoteSupport(proposal_id, voter.clone());
        env.storage().persistent().set(&vote_support, &support);
        extend_key_ttl_to_full_window(&env, &vote_support);
        env.storage()
            .persistent()
            .set(&GovernanceKey::ProtocolGovProposal(proposal_id), &proposal);
        env.events().publish(
            (symbol_short!("gov_vote"), proposal_id, voter),
            (support, weight),
        );
        Ok(())
    }

    /// Burns eligible snapshot keys for their pro-rata share of the key reserve.
    /// Payouts use the existing claimable holder balance and bypass trade fees.
    pub fn ragequit(
        env: Env,
        holder: Address,
        proposal_id: u32,
        amount: u32,
    ) -> Result<i128, ContractError> {
        holder.require_auth();
        if amount == 0 {
            return Err(ContractError::ZeroTransferAmount);
        }
        let proposal = read_proposal(&env, proposal_id)?;
        if proposal.executed {
            return Err(ContractError::ActionNotPending);
        }
        if env.ledger().timestamp() < proposal.voting_ends_at {
            return Err(ContractError::TimelockNotElapsed);
        }
        if !proposal_passed(&proposal)? {
            return Err(ContractError::Unauthorized);
        }
        let terms = read_ragequit_terms(&env, proposal_id).ok_or(ContractError::DeadlinePassed)?;
        let ledger = env.ledger().sequence();
        if ledger < terms.starts_at_ledger {
            return Err(ContractError::TimelockNotElapsed);
        }
        if ledger >= terms.ends_at_ledger {
            return Err(ContractError::DeadlinePassed);
        }

        let snapshot_key = GovernanceKey::ProtocolGovWeight(proposal_id, holder.clone());
        let snapshot_balance: u32 = env.storage().persistent().get(&snapshot_key).unwrap_or(0);
        if snapshot_balance == 0 || amount > snapshot_balance {
            return Err(ContractError::InsufficientBalance);
        }
        extend_key_ttl_to_full_window(&env, &snapshot_key);

        let voted_key = GovernanceKey::ProtocolGovVoted(proposal_id, holder.clone());
        if env.storage().persistent().has(&voted_key) {
            let support_key = GovernanceKey::ProtocolGovVoteSupport(proposal_id, holder.clone());
            let support: bool = env
                .storage()
                .persistent()
                .get(&support_key)
                .ok_or(ContractError::Unauthorized)?;
            if support {
                return Err(ContractError::Unauthorized);
            }
            extend_key_ttl_to_full_window(&env, &support_key);
        }

        let exited_key = GovernanceKey::ProtocolGovRagequitExited(proposal_id);
        let exited: u32 = env.storage().persistent().get(&exited_key).unwrap_or(0);
        let cap = u64::from(proposal.snapshot_supply)
            .checked_mul(u64::from(terms.max_ragequit_bps))
            .ok_or(ContractError::Overflow)?
            / u64::from(MAX_RAGEQUIT_BPS);
        let next_exited = u64::from(exited)
            .checked_add(u64::from(amount))
            .ok_or(ContractError::Overflow)?;
        if next_exited > cap {
            return Err(ContractError::SupplyCapExceeded);
        }

        let mut profile = read_registered_creator_profile(&env, &proposal.key_id)?;
        let holder_key = constants::storage::holder_balance_key(&proposal.key_id, &holder);
        let holder_balance: u32 = env.storage().persistent().get(&holder_key).unwrap_or(0);
        if holder_balance < amount {
            return Err(ContractError::InsufficientBalance);
        }
        if profile.supply < amount {
            return Err(ContractError::InsufficientSupply);
        }

        let reserve_key = crate::DataKey::EscapeReserve(proposal.key_id.clone());
        let mut reserve: i128 = env.storage().persistent().get(&reserve_key).unwrap_or(0);
        if reserve == 0 {
            reserve = env
                .storage()
                .persistent()
                .get(&crate::RetirementKey::Pool(proposal.key_id.clone()))
                .unwrap_or(0);
        }
        if reserve <= 0 {
            return Err(ContractError::InsufficientEscrow);
        }
        let payout = pro_rata_payout(reserve, amount, profile.supply)?;
        let remaining_reserve = reserve
            .checked_sub(payout)
            .ok_or(ContractError::InsufficientEscrow)?;
        let remaining_balance = holder_balance
            .checked_sub(amount)
            .ok_or(ContractError::InsufficientBalance)?;
        let remaining_supply = profile
            .supply
            .checked_sub(amount)
            .ok_or(ContractError::InsufficientSupply)?;

        crate::helpers::settle_holder_dividends(&env, &proposal.key_id, &holder, holder_balance)?;
        crate::balance_checkpoints::write_holder_balance(
            &env,
            &proposal.key_id,
            &holder,
            remaining_balance,
        );
        if remaining_balance == 0 {
            profile.holder_count = profile.holder_count.saturating_sub(1);
            crate::vote_delegation::prune_if_zero_balance(&env, &proposal.key_id, &holder);
        }
        let creator_key = constants::storage::creator(&proposal.key_id);
        profile.supply = remaining_supply;
        env.storage().persistent().set(&creator_key, &profile);
        extend_key_ttl_to_full_window(&env, &creator_key);
        crate::balance_checkpoints::record_supply_checkpoint(
            &env,
            &proposal.key_id,
            remaining_supply,
        );

        if remaining_reserve == 0 {
            env.storage().persistent().remove(&reserve_key);
            env.storage()
                .persistent()
                .remove(&crate::RetirementKey::Pool(proposal.key_id.clone()));
        } else {
            env.storage()
                .persistent()
                .set(&reserve_key, &remaining_reserve);
            extend_key_ttl_to_full_window(&env, &reserve_key);
            env.storage().persistent().set(
                &crate::RetirementKey::Pool(proposal.key_id.clone()),
                &remaining_reserve,
            );
            extend_key_ttl_to_full_window(
                &env,
                &crate::RetirementKey::Pool(proposal.key_id.clone()),
            );
        }
        crate::helpers::credit_holder_pending_dividend(&env, &proposal.key_id, &holder, payout)?;
        let total_exited = u32::try_from(next_exited).map_err(|_| ContractError::Overflow)?;
        env.storage().persistent().set(&exited_key, &total_exited);
        extend_key_ttl_to_full_window(&env, &exited_key);
        env.events().publish(
            crate::events::ragequit_topics(proposal_id, &holder),
            crate::events::RagequitEvent {
                holder,
                proposal_id,
                key_id: proposal.key_id,
                amount,
                payout,
                total_exited,
                remaining_supply,
            },
        );
        Ok(payout)
    }

    /// Returns whether a passed proposal is in its configured rage-quit window.
    pub fn ragequit_open(env: Env, proposal_id: u32) -> Result<bool, ContractError> {
        let proposal = read_proposal(&env, proposal_id)?;
        ragequit_open_for(&env, &proposal)
    }

    /// Returns the total number of keys exited for a proposal so far.
    pub fn get_ragequit_exited(env: Env, proposal_id: u32) -> Result<u32, ContractError> {
        read_proposal(&env, proposal_id)?;
        let key = GovernanceKey::ProtocolGovRagequitExited(proposal_id);
        let exited = env.storage().persistent().get(&key).unwrap_or(0);
        if env.storage().persistent().has(&key) {
            extend_key_ttl_to_full_window(&env, &key);
        }
        Ok(exited)
    }

    /// Permissionless execution, after 72h voting and a further 24h delay.
    /// At least 10% of snapshot supply must vote, with a strict yes majority.
    pub fn execute_proposal(env: Env, proposal_id: u32) -> Result<(), ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        let mut proposal = read_proposal(&env, proposal_id)?;
        if proposal.executed {
            return Err(ContractError::ActionNotPending);
        }
        if env.ledger().timestamp() < proposal.executable_at {
            return Err(ContractError::TimelockNotElapsed);
        }
        if !proposal_passed(&proposal)? {
            return Err(ContractError::Unauthorized);
        }
        if read_ragequit_terms(&env, proposal_id)
            .map(|terms| {
                terms.max_ragequit_bps > 0 && env.ledger().sequence() < terms.ends_at_ledger
            })
            .unwrap_or(false)
        {
            return Err(ContractError::TimelockNotElapsed);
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

    pub fn get_protocol_proposal(
        env: Env,
        proposal_id: u32,
    ) -> Result<ProtocolProposal, ContractError> {
        read_proposal(&env, proposal_id)
    }
}

#[cfg(test)]
mod tests {
    use super::pro_rata_payout;
    use crate::ContractError;

    #[test]
    fn pro_rata_payout_rounds_down_and_handles_large_reserves() {
        assert_eq!(pro_rata_payout(1_001, 20, 100), Ok(200));
        assert_eq!(
            pro_rata_payout(i128::MAX, u32::MAX, u32::MAX),
            Ok(i128::MAX)
        );

        let near_full_payout = pro_rata_payout(i128::MAX, u32::MAX - 1, u32::MAX).unwrap();
        assert!(near_full_payout > 0);
        assert!(near_full_payout < i128::MAX);
    }

    #[test]
    fn pro_rata_payout_rejects_invalid_supply_and_reserve() {
        assert_eq!(
            pro_rata_payout(1, 1, 0),
            Err(ContractError::InsufficientEscrow)
        );
        assert_eq!(
            pro_rata_payout(1, 2, 1),
            Err(ContractError::InsufficientEscrow)
        );
        assert_eq!(
            pro_rata_payout(-1, 1, 1),
            Err(ContractError::InsufficientEscrow)
        );
    }
}
