mod contract_test_env;

use contract_test_env::{
    register_creator_keys, register_test_creator, set_pricing_and_fees, test_env_with_auths,
};
use creator_keys::{
    constants,
    protocol_governance::{
        FundingProposal, GovernanceKey, ProtocolParameter, ProtocolProposal, CONVICTION_SCALE,
        EXECUTION_DELAY_SECONDS, VOTING_SECONDS,
    },
    ContractError, CreatorProfile, LeaderboardConfig, LeaderboardKey,
};
use soroban_sdk::{
    testutils::{Address as _, Events, Ledger},
    xdr::ToXdr,
    Address, Env, IntoVal, String, Symbol, Vec,
};

#[test]
fn storage_keys_do_not_alias_existing_governance_or_leaderboard_keys() {
    let env = Env::default();
    assert_ne!(
        GovernanceKey::ProtocolGovConfig.to_xdr(&env),
        LeaderboardKey::Config.to_xdr(&env)
    );
    assert_ne!(
        GovernanceKey::ProtocolGovProposal(0).to_xdr(&env),
        creator_keys::acl_dividend_twap_gov::GovDataKey::Proposal(0).to_xdr(&env)
    );
}

#[test]
fn threshold_snapshot_quorum_timelock_and_execution() {
    let env = test_env_with_auths();
    let (client, contract) = register_creator_keys(&env);
    let admin = set_pricing_and_fees(&env, &client, 1_000, 9_000, 1_000);
    let creator = register_test_creator(&env, &client, "electorate");
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let whale = Address::generate(&env);
    env.as_contract(&contract, || {
        env.storage().persistent().set(
            &LeaderboardKey::Config,
            &LeaderboardConfig {
                top_n: 5,
                retention_ledgers: 100,
            },
        );
        let key = constants::storage::creator(&creator);
        let mut profile: CreatorProfile = env.storage().persistent().get(&key).unwrap();
        profile.supply = 100;
        env.storage().persistent().set(&key, &profile);
        env.storage().persistent().set(
            &constants::storage::holder_registry(&creator),
            &Vec::from_array(&env, [alice.clone(), bob.clone(), whale.clone()]),
        );
        for (holder, balance) in [(&alice, 4u32), (&bob, 6), (&whale, 90)] {
            env.storage().persistent().set(
                &constants::storage::holder_balance_key(&creator, holder),
                &balance,
            );
        }
    });
    client.configure_protocol_governance(&admin, &creator, &5);
    assert_eq!(
        client.try_create_proposal(
            &alice,
            &ProtocolParameter::KeyPrice,
            &2_000,
            &String::from_str(&env, "raise price")
        ),
        Err(Ok(ContractError::InsufficientBalance))
    );
    let id = client.create_proposal(
        &bob,
        &ProtocolParameter::KeyPrice,
        &2_000,
        &String::from_str(&env, "raise price"),
    );
    let (_, topics, data) = env.events().all().last().unwrap();
    let name: Symbol = topics.get(0).unwrap().into_val(env);
    assert_eq!(name, Symbol::new(&env, "gov_new"));
    let created: ProtocolProposal = data.into_val(&env);
    assert_eq!(created.id, id);
    assert_eq!(created.snapshot_supply, 100);
    // A later transfer cannot multiply voting power: the snapshot remains 4/6/90.
    env.as_contract(&contract, || {
        env.storage().persistent().set(
            &constants::storage::holder_balance_key(&creator, &alice),
            &94u32,
        );
    });
    client.cast_proposal_vote(&alice, &id, &true);
    let (_, topics, data) = env.events().all().last().unwrap();
    let name: Symbol = topics.get(0).unwrap().into_val(&env);
    assert_eq!(name, Symbol::new(&env, "gov_vote"));
    let voted: (bool, u32) = data.into_val(&env);
    assert_eq!(voted, (true, 4));
    assert_eq!(client.get_protocol_proposal(&id).votes_for, 4);
    assert_eq!(
        client.try_cast_proposal_vote(&alice, &id, &true),
        Err(Ok(ContractError::AlreadyApproved))
    );
    // Below 10% turnout must fail even after both waiting periods.
    env.ledger()
        .with_mut(|ledger| ledger.timestamp = VOTING_SECONDS + EXECUTION_DELAY_SECONDS);
    assert_eq!(
        client.try_execute_proposal(&id),
        Err(Ok(ContractError::Unauthorized))
    );

    // A new proposal meets the exact quorum with snapshot weights 4 + 6.
    env.as_contract(&contract, || {
        env.storage().persistent().set(
            &constants::storage::holder_balance_key(&creator, &alice),
            &4u32,
        );
    });
    let id = client.create_proposal(
        &bob,
        &ProtocolParameter::KeyPrice,
        &2_000,
        &String::from_str(&env, "raise price"),
    );
    client.cast_proposal_vote(&alice, &id, &true);
    client.cast_proposal_vote(&bob, &id, &true);
    let proposal = client.get_protocol_proposal(&id);
    assert_eq!(proposal.votes_for, 10);
    env.ledger()
        .with_mut(|ledger| ledger.timestamp = proposal.executable_at - 1);
    assert_eq!(
        client.try_execute_proposal(&id),
        Err(Ok(ContractError::TimelockNotElapsed))
    );
    assert_eq!(
        client.try_cast_proposal_vote(&whale, &id, &false),
        Err(Ok(ContractError::DeadlinePassed))
    );
    env.ledger()
        .with_mut(|ledger| ledger.timestamp = proposal.executable_at);
    client.execute_proposal(&id);
    let (_, topics, data) = env.events().all().last().unwrap();
    let name: Symbol = topics.get(0).unwrap().into_val(&env);
    assert_eq!(name, Symbol::new(&env, "gov_exec"));
    let executed: ProtocolProposal = data.into_val(&env);
    assert!(executed.executed);
    assert_eq!(executed.id, id);
    assert!(client.get_protocol_proposal(&id).executed);
    assert_eq!(
        client.try_execute_proposal(&id),
        Err(Ok(ContractError::ActionNotPending))
    );
    env.as_contract(&contract, || {
        assert_eq!(
            env.storage()
                .persistent()
                .get::<_, i128>(&constants::storage::KEY_PRICE),
            Some(2_000)
        );
        let leaderboard: LeaderboardConfig = env
            .storage()
            .persistent()
            .get(&LeaderboardKey::Config)
            .unwrap();
        assert_eq!(leaderboard.top_n, 5);
        assert_eq!(leaderboard.retention_ledgers, 100);
    });
}

fn setup_funding_governance() -> (
    &'static Env,
    creator_keys::CreatorKeysContractClient<'static>,
    Address,
    Address,
    Address,
) {
    let env = test_env_with_auths();
    let (client, contract) = register_creator_keys(&env);
    let admin = set_pricing_and_fees(&env, &client, 1_000, 9_000, 1_000);
    let creator = register_test_creator(&env, &client, "funding");
    let holder = Address::generate(&env);
    env.as_contract(&contract, || {
        let key = constants::storage::creator(&creator);
        let mut profile: CreatorProfile = env.storage().persistent().get(&key).unwrap();
        profile.supply = 10;
        env.storage().persistent().set(&key, &profile);
        env.storage().persistent().set(
            &constants::storage::holder_registry(&creator),
            &Vec::from_array(&env, [holder.clone()]),
        );
        env.storage().persistent().set(
            &constants::storage::holder_balance_key(&creator, &holder),
            &10u32,
        );
        env.storage()
            .persistent()
            .set(&constants::storage::TREASURY_BALANCE, &100i128);
    });
    client.configure_protocol_governance(&admin, &creator, &1);
    // The client borrows `env`; leak only this test environment so the helper
    // can return the client without changing the production API.
    let env = Box::leak(Box::new(env));
    let client = creator_keys::CreatorKeysContractClient::new(env, &contract);
    (env, client, contract, creator, holder)
}

#[test]
fn conviction_grows_and_decays_after_withdrawal() {
    let (env, client, _contract, _creator, holder) = setup_funding_governance();
    let proposal_id = client.create_funding_proposal(
        &holder,
        &1,
        &String::from_str(&env, "community grant"),
    );
    client.stake_on(&holder, &proposal_id, &5);
    assert_eq!(client.conviction_of(&proposal_id), 0);

    env.ledger().with_mut(|ledger| ledger.sequence_number += 1);
    let after_one = client.conviction_of(&proposal_id);
    assert_eq!(after_one, 5 * CONVICTION_SCALE);

    env.ledger().with_mut(|ledger| ledger.sequence_number += 1);
    let after_two = client.conviction_of(&proposal_id);
    assert!(after_two > after_one);

    client.withdraw_stake(&holder, &proposal_id, &5);
    env.ledger().with_mut(|ledger| ledger.sequence_number += 1);
    assert!(client.conviction_of(&proposal_id) < after_two);
}

#[test]
fn funding_stake_is_capped_across_proposals_and_threshold_scales() {
    let (env, client, _contract, _creator, holder) = setup_funding_governance();
    let first = client.create_funding_proposal(
        &holder,
        &1,
        &String::from_str(&env, "first"),
    );
    let second = client.create_funding_proposal(
        &holder,
        &1,
        &String::from_str(&env, "second"),
    );
    client.stake_on(&holder, &first, &10);
    assert_eq!(
        client.try_stake_on(&holder, &second, &1),
        Err(Ok(ContractError::InsufficientBalance))
    );
    assert_eq!(client.threshold_for(&1), CONVICTION_SCALE / 100);
    assert_eq!(client.threshold_for(&10), CONVICTION_SCALE / 10);
}

#[test]
fn funding_executes_after_threshold_and_cannot_execute_twice() {
    let (env, client, _contract, _creator, holder) = setup_funding_governance();
    let proposal_id = client.create_funding_proposal(
        &holder,
        &1,
        &String::from_str(&env, "threshold grant"),
    );
    client.stake_on(&holder, &proposal_id, &10);
    env.ledger().with_mut(|ledger| ledger.sequence_number += 1);
    assert!(client.conviction_of(&proposal_id) >= client.threshold_for(&1));
    client.execute(&proposal_id);
    assert_eq!(client.get_treasury_balance(), 99);
    assert_eq!(
        client.try_execute(&proposal_id),
        Err(Ok(ContractError::ActionNotPending))
    );
    let (_, topics, data) = env.events().all().last().unwrap();
    let name: Symbol = topics.get(0).unwrap().into_val(&env);
    assert_eq!(name, Symbol::new(&env, "proposal_executed"));
    let executed: FundingProposal = data.into_val(env);
    assert!(executed.executed);
}
