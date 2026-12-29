use super::*;
use soroban_sdk::{
    testutils::{Address as _, Events},
    Address, Env, Symbol, TryFromVal,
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

fn event_count(env: &Env) -> u32 {
    env.events().all().len()
}

fn assert_single_event(env: &Env, name: Symbol) -> soroban_sdk::Val {
    let mut data_out: Option<soroban_sdk::Val> = None;
    let mut count = 0u32;
    for (_contract, topics, data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            if Symbol::try_from_val(env, &first) == Ok(name.clone()) {
                count += 1;
                data_out = Some(data);
            }
        }
    }
    assert_eq!(count, 1, "expected exactly one event {name:?}");
    data_out.unwrap()
}

fn topic_address(env: &Env, name: Symbol, index: usize) -> Address {
    let mut found = false;
    let mut addr = Address::generate(env);
    for (_contract, topics, _data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            if Symbol::try_from_val(env, &first) == Ok(name.clone()) {
                found = true;
                addr = Address::try_from_val(env, &topics.get(index as u32).unwrap()).unwrap();
            }
        }
    }
    assert!(found, "expected event {name:?} to be emitted");
    addr
}

#[test]
fn initialize_emits_reserve_initialised_event() {
    let env = Env::default();
    let contract_id = env.register(ReserveContract, ());
    let client = ReserveContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);

    client.initialize(&admin);
    assert_eq!(event_count(&env), 1);

    let data = assert_single_event(&env, RESERVE_INIT_EVENT_NAME);
    let ev = ReserveInitializedEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(ev.admin, admin);
    assert_eq!(topic_address(&env, RESERVE_INIT_EVENT_NAME, 1), admin);

    // Double init fails and emits nothing
    assert_eq!(
        client.try_initialize(&admin),
        Err(Ok(ReserveError::AlreadyInitialized))
    );
    assert_eq!(event_count(&env), 0);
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
fn accrue_reserve_emits_event_with_key_and_amount() {
    let (env, client, _, key_id) = setup();

    assert_eq!(client.accrue_reserve(&key_id, &2_000), 100);
    assert_eq!(event_count(&env), 1);

    let data = assert_single_event(&env, RESERVE_ACCRUED_EVENT_NAME);
    let ev = ReserveAccruedEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(ev.key_id, key_id);
    assert_eq!(ev.accrued, 100);
    assert_eq!(ev.new_balance, 100);

    assert_eq!(topic_address(&env, RESERVE_ACCRUED_EVENT_NAME, 1), key_id);
}

#[test]
fn deploy_reserve_emits_event_with_key_and_amount() {
    let (env, client, _admin, key_id) = setup();
    client.accrue_reserve(&key_id, &2_000);
    env.mock_all_auths();

    client.deploy_reserve(&key_id, &50);
    assert_eq!(event_count(&env), 1);

    let data = assert_single_event(&env, RESERVE_DEPLOYED_EVENT_NAME);
    let ev = ReserveDeployedEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(ev.key_id, key_id);
    assert_eq!(ev.amount, 50);
    assert_eq!(ev.new_balance, 50);

    assert_eq!(topic_address(&env, RESERVE_DEPLOYED_EVENT_NAME, 1), key_id);
    assert_eq!(client.get_reserve_balance(&key_id), 50);
}

#[test]
fn set_outstanding_liabilities_emits_event() {
    let (env, client, admin, _key_id) = setup();
    env.mock_all_auths();

    client.set_outstanding_liabilities(&100);
    assert_eq!(event_count(&env), 1);

    let data = assert_single_event(&env, LIABILITIES_SET_EVENT_NAME);
    let ev = LiabilitiesSetEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(ev.admin, admin);
    assert_eq!(ev.amount, 100);

    assert_eq!(topic_address(&env, LIABILITIES_SET_EVENT_NAME, 1), admin);
}

#[test]
fn failed_calls_emit_no_events() {
    let (env, client, _admin, key_id) = setup();

    // Non-positive accrual fails and emits nothing
    assert_eq!(
        client.try_accrue_reserve(&key_id, &0),
        Err(Ok(ReserveError::NotPositiveAmount))
    );
    assert_eq!(event_count(&env), 0);

    // Non-admin deployment fails and emits nothing
    assert!(client.try_deploy_reserve(&key_id, &50).is_err());
    assert_eq!(event_count(&env), 0);

    // Negative liabilities fails and emits nothing
    env.mock_all_auths();
    assert_eq!(
        client.try_set_outstanding_liabilities(&-5),
        Err(Ok(ReserveError::NotPositiveAmount))
    );
    assert_eq!(event_count(&env), 0);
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

#[test]
fn deploy_reserve_distinguishes_cap_exceeded_from_insufficient_reserve() {
    let (env, client, _, key_id) = setup();
    client.accrue_reserve(&key_id, &2_000);
    assert_eq!(client.get_reserve_balance(&key_id), 100);
    env.mock_all_auths();

    // Deploying exactly the full balance (100 == balance) is within balance,
    // so it must fail with ExceedsDeploymentCap rather than InsufficientReserve.
    assert_eq!(
        client.try_deploy_reserve(&key_id, &100),
        Err(Ok(ReserveError::ExceedsDeploymentCap))
    );

    // Deploying strictly more than the current reserve balance (101 > balance)
    // must fail with InsufficientReserve.
    assert_eq!(
        client.try_deploy_reserve(&key_id, &101),
        Err(Ok(ReserveError::InsufficientReserve))
    );
    assert_eq!(client.get_reserve_balance(&key_id), 100);
}

#[test]
fn set_outstanding_liabilities_accepts_zero() {
    let (env, client, admin, _key_id) = setup();
    env.mock_all_auths();

    client.set_outstanding_liabilities(&0);
    assert_eq!(event_count(&env), 1);

    let data = assert_single_event(&env, LIABILITIES_SET_EVENT_NAME);
    let ev = LiabilitiesSetEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(ev.admin, admin);
    assert_eq!(ev.amount, 0);
}
