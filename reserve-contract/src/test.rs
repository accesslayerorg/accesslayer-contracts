use super::*;
use soroban_sdk::{
    testutils::{Address as _, Events},
    Address, Env, Symbol, TryIntoVal,
};

fn setup() -> (Env, ReserveContractClient<'static>, Address, Address) {
    let env = Env::default();
    let contract_id = env.register(ReserveContract, ());
    let client = ReserveContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let key_id = Address::generate(&env);
    client.initialize(&admin);
    (env, client, admin, key_id)
}

#[test]
fn accrues_five_percent_of_fee_for_each_key() {
    let (env, client, _, key_id) = setup();

    assert_eq!(client.accrue_reserve(&key_id, &1_000), 50);
    assert_eq!(client.accrue_reserve(&key_id, &999), 49);
    assert_eq!(client.get_reserve_balance(&key_id), 99);

    let other_key = Address::generate(&env);
    client.accrue_reserve(&other_key, &500);
    assert_eq!(client.get_reserve_balance(&other_key), 25);
    assert_eq!(client.get_reserve_balance(&key_id), 99);
}

#[test]
fn emits_reserve_accrual_and_deployment_events() {
    let (env, client, _, key_id) = setup();
    client.accrue_reserve(&key_id, &2_000);
    env.mock_all_auths();
    client.deploy_reserve(&key_id, &50);

    let events = env.events().all();
    assert_eq!(events.len(), 2);
    let accrued_event = events.get(0).unwrap();
    let deployed_event = events.get(1).unwrap();
    let accrued_name: Symbol = accrued_event.1.get(0).unwrap().try_into_val(&env).unwrap();
    let accrued_key: Address = accrued_event.1.get(1).unwrap().try_into_val(&env).unwrap();
    let accrued_amount: i128 = accrued_event.2.try_into_val(&env).unwrap();
    let deployed_name: Symbol = deployed_event.1.get(0).unwrap().try_into_val(&env).unwrap();
    let deployed_key: Address = deployed_event.1.get(1).unwrap().try_into_val(&env).unwrap();
    let deployed_amount: i128 = deployed_event.2.try_into_val(&env).unwrap();
    assert_eq!(accrued_name, Symbol::new(&env, "ReserveAccrued"));
    assert_eq!(accrued_key, key_id);
    assert_eq!(accrued_amount, 100);
    assert_eq!(deployed_name, Symbol::new(&env, "ReserveDeployed"));
    assert_eq!(deployed_key, key_id);
    assert_eq!(deployed_amount, 50);
    assert_eq!(client.get_reserve_balance(&key_id), 50);
}

// Invariant: INV-RES-002 (deployment capped at 50% of reserve).
#[test]
fn deployment_is_limited_to_half_of_the_current_reserve() {
    let (env, client, _, key_id) = setup();
    client.accrue_reserve(&key_id, &2_000);
    env.mock_all_auths();

    assert_eq!(
        client.try_deploy_reserve(&key_id, &51),
        Err(Ok(ReserveError::ExceedsDeploymentCap))
    );
    assert_eq!(client.get_reserve_balance(&key_id), 100);
}

// Invariant: INV-AUTH-003 (deployment requires the stored admin).
#[test]
fn deployment_requires_admin_authorization() {
    let (_, client, _, key_id) = setup();
    client.accrue_reserve(&key_id, &2_000);

    assert!(client.try_deploy_reserve(&key_id, &50).is_err());
    assert_eq!(client.get_reserve_balance(&key_id), 100);
}

#[test]
fn rejects_invalid_amounts() {
    let (_, client, _, key_id) = setup();

    assert_eq!(
        client.try_accrue_reserve(&key_id, &0),
        Err(Ok(ReserveError::NotPositiveAmount))
    );
}

// Invariant: INV-RES-001 (total reserves equal the sum of per-key reserves).
#[test]
fn invariant_res_001_total_reserves_match_sum_of_key_reserves() {
    let (env, client, _, key_one) = setup();
    let key_two = Address::generate(&env);

    client.accrue_reserve(&key_one, &1_000);
    client.accrue_reserve(&key_two, &2_000);
    client.accrue_reserve(&key_one, &400);

    assert_eq!(client.get_reserve_balance(&key_one), 70);
    assert_eq!(client.get_reserve_balance(&key_two), 100);
    assert_eq!(client.total_reserves(), 170);

    env.mock_all_auths();
    client.deploy_reserve(&key_one, &35);

    assert_eq!(client.get_reserve_balance(&key_one), 35);
    assert_eq!(client.get_reserve_balance(&key_two), 100);
    assert_eq!(client.total_reserves(), 135);
}

// Invariant: INV-RES-003 (solvency is total reserves versus liabilities).
#[test]
fn invariant_res_003_solvency_matches_reserves_and_liabilities() {
    let (env, client, _, key_id) = setup();
    client.accrue_reserve(&key_id, &2_000);

    assert_eq!(client.total_reserves(), 100);
    assert!(client.is_solvent(&0));
    assert!(client.is_solvent(&100));
    assert!(!client.is_solvent(&101));
    assert!(!client.is_solvent(&-1));

    env.mock_all_auths();
    client.set_outstanding_liabilities(&100);
    assert!(client.is_solvent(&100));
}
