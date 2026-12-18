use super::*;
use common::FeeCollectorClient;
use soroban_sdk::{contract, contractimpl, testutils::Address as _, vec, Address, Env};

#[contract]
struct MockReceiver;

#[contractimpl]
impl MockReceiver {
    pub fn receive_fee(_env: Env, _amount: i128) {}
}

#[test]
fn test_treasury_collection_through_distribution() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let collector = Address::generate(&env);
    let key_id = Address::generate(&env);

    client.initialize(&admin);
    client.set_collector(&admin, &collector, &true);

    // Collect via canonical FeeCollectorClient interface
    let fee_client = FeeCollectorClient::new(&env, &contract_id);
    fee_client.collect_fee(&collector, &key_id, &1000);
    assert_eq!(client.get_treasury_balance(), 1000);

    fee_client.collect_fee(&collector, &key_id, &500);
    assert_eq!(client.get_treasury_balance(), 1500);

    // Distribute
    let recipient1 = Address::generate(&env);
    let recipient2 = Address::generate(&env);
    let recipients = vec![&env, recipient1, recipient2];
    let amounts = vec![&env, 700, 300];

    client.distribute(&recipients, &amounts);

    assert_eq!(client.get_treasury_balance(), 500);

    let history = client.get_distribution_history(&0).unwrap();
    assert_eq!(history.epoch, 0);
    assert_eq!(history.recipients, recipients);
    assert_eq!(history.amounts, amounts);
}

#[test]
fn test_treasury_split_and_withdraw_with_self_treasury() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let collector = Address::generate(&env);
    let lp = env.register(MockReceiver, ());
    let staking = env.register(MockReceiver, ());
    let key_id = Address::generate(&env);

    client.initialize(&admin);
    client.set_collector(&admin, &collector, &true);
    client.configure_destinations(&admin, &contract_id, &lp, &staking);
    client.set_split(
        &admin,
        &FeeSplit {
            treasury_bps: 5_000,
            lp_bps: 2_500,
            staking_bps: 2_500,
        },
    );

    client.collect_fee(&collector, &key_id, &101);
    // Treasury share goes directly into distributable treasury balance
    assert_eq!(client.get_treasury_balance(), 50);
    assert_eq!(client.get_destination_balance(&lp), 25);
    assert_eq!(client.get_destination_balance(&staking), 26);

    assert_eq!(client.withdraw(&lp), 25);
    assert_eq!(client.get_destination_balance(&lp), 0);

    let recipient = Address::generate(&env);
    client.distribute(&vec![&env, recipient], &vec![&env, 50]);
    assert_eq!(client.get_treasury_balance(), 0);
    assert!(client.get_distribution_history(&0).is_some());
}

#[test]
fn test_untrusted_collector_is_rejected() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let outsider = Address::generate(&env);
    let key_id = Address::generate(&env);

    client.initialize(&admin);
    assert_eq!(
        client.try_collect_fee(&outsider, &key_id, &100),
        Err(Ok(TreasuryError::Unauthorized))
    );
}

#[test]
fn test_balance_migration_accounting() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let legacy_protocol_fee = Address::generate(&env);

    client.initialize(&admin);
    client.migrate_balance(&admin, &legacy_protocol_fee, &2_500);

    assert_eq!(client.get_treasury_balance(), 2_500);
    assert_eq!(client.get_migrated_balance(&legacy_protocol_fee), 2_500);
}

// Invariant: INV-FEE-005 (distribution cannot exceed the balance).
#[test]
fn test_distribute_insufficient_balance() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let collector = Address::generate(&env);
    client.initialize(&admin);
    client.set_collector(&admin, &collector, &true);

    let key_id = Address::generate(&env);
    client.collect_fee(&collector, &key_id, &100);

    let recipient = Address::generate(&env);
    let recipients = vec![&env, recipient];
    let amounts = vec![&env, 200];

    assert_eq!(
        client.try_distribute(&recipients, &amounts),
        Err(Ok(TreasuryError::InsufficientBalance))
    );
}

// Invariant: INV-AUTH-002 (distribution requires the stored admin).
#[test]
fn invariant_auth_002_distribution_requires_admin_authorization() {
    let env = Env::default();
    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let collector = Address::generate(&env);
    client.initialize(&admin);

    // Authorize collector with admin auth, then test distribute without auth.
    env.mock_all_auths();
    client.set_collector(&admin, &collector, &true);
    let key_id = Address::generate(&env);
    client.collect_fee(&collector, &key_id, &100);

    env.set_auths(&[]);
    let recipient = Address::generate(&env);
    let recipients = vec![&env, recipient];
    let amounts = vec![&env, 100];

    assert!(client.try_distribute(&recipients, &amounts).is_err());
    assert_eq!(client.get_treasury_balance(), 100);
}
