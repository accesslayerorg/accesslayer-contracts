use super::*;
use common::FeeCollectorClient;
use soroban_sdk::{
    contract, contractimpl,
    testutils::{Address as _, Events as _},
    vec, Address, Env, IntoVal, TryFromVal,
};

#[contract]
struct MockReceiver;

#[contractimpl]
impl MockReceiver {
    pub fn receive_fee(env: Env, amount: i128) {
        let key = Symbol::new(&env, "received");
        let prev: i128 = env.storage().instance().get(&key).unwrap_or(0);
        env.storage().instance().set(&key, &(prev + amount));
    }

    pub fn total_received(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "received"))
            .unwrap_or(0)
    }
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

#[test]
fn test_double_initialize_and_pre_init_guards() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let addr = Address::generate(&env);

    // Pre-init reads return safe defaults.
    assert!(!client.is_collector(&addr));
    assert_eq!(client.get_treasury_balance(), 0);
    assert_eq!(client.get_migrated_balance(&addr), 0);
    assert_eq!(client.get_destination_balance(&addr), 0);
    assert_eq!(client.get_distribution_history(&0), None);
    assert_eq!(
        client.get_split(),
        FeeSplit {
            treasury_bps: BPS_DENOMINATOR,
            lp_bps: 0,
            staking_bps: 0,
        }
    );

    // Pre-init admin-gated / initialized-gated calls fail with NotInitialized.
    assert_eq!(
        client.try_set_collector(&admin, &addr, &true),
        Err(Ok(TreasuryError::NotInitialized))
    );
    assert_eq!(
        client.try_configure_destinations(&admin, &addr, &addr, &addr),
        Err(Ok(TreasuryError::NotInitialized))
    );
    assert_eq!(
        client.try_set_split(
            &admin,
            &FeeSplit {
                treasury_bps: 10_000,
                lp_bps: 0,
                staking_bps: 0,
            }
        ),
        Err(Ok(TreasuryError::NotInitialized))
    );
    assert_eq!(
        client.try_migrate_balance(&admin, &addr, &100),
        Err(Ok(TreasuryError::NotInitialized))
    );
    assert_eq!(
        client.try_distribute(&vec![&env, addr.clone()], &vec![&env, 10]),
        Err(Ok(TreasuryError::NotInitialized))
    );

    client.initialize(&admin);
    assert_eq!(
        client.try_initialize(&admin),
        Err(Ok(TreasuryError::AlreadyInitialized))
    );
}

#[test]
fn test_admin_auth_required_for_admin_entrypoints() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let outsider = Address::generate(&env);
    let dest = Address::generate(&env);
    client.initialize(&admin);

    // Wrong caller rejected with Unauthorized.
    assert_eq!(
        client.try_set_collector(&outsider, &dest, &true),
        Err(Ok(TreasuryError::Unauthorized))
    );
    assert_eq!(
        client.try_configure_destinations(&outsider, &dest, &dest, &dest),
        Err(Ok(TreasuryError::Unauthorized))
    );
    assert_eq!(
        client.try_set_split(
            &outsider,
            &FeeSplit {
                treasury_bps: 10_000,
                lp_bps: 0,
                staking_bps: 0,
            }
        ),
        Err(Ok(TreasuryError::Unauthorized))
    );
    assert_eq!(
        client.try_migrate_balance(&outsider, &dest, &50),
        Err(Ok(TreasuryError::Unauthorized))
    );

    // Missing signer rejected even when passing admin address.
    env.set_auths(&[]);
    assert!(client.try_set_collector(&admin, &dest, &true).is_err());
    assert!(client
        .try_configure_destinations(&admin, &dest, &dest, &dest)
        .is_err());
    assert!(client
        .try_set_split(
            &admin,
            &FeeSplit {
                treasury_bps: 10_000,
                lp_bps: 0,
                staking_bps: 0,
            }
        )
        .is_err());
    assert!(client.try_migrate_balance(&admin, &dest, &50).is_err());
}

#[test]
fn test_set_collector_and_split_validation() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let collector = Address::generate(&env);
    let key_id = Address::generate(&env);

    client.initialize(&admin);
    client.set_collector(&admin, &collector, &true);
    assert!(client.is_collector(&collector));

    client.set_collector(&admin, &collector, &false);
    assert!(!client.is_collector(&collector));
    assert_eq!(
        client.try_collect_fee(&collector, &key_id, &100),
        Err(Ok(TreasuryError::Unauthorized))
    );

    for bad in [
        FeeSplit {
            treasury_bps: 9_999,
            lp_bps: 0,
            staking_bps: 0,
        },
        FeeSplit {
            treasury_bps: 5_000,
            lp_bps: 5_000,
            staking_bps: 1,
        },
        FeeSplit {
            treasury_bps: 10_001,
            lp_bps: 0,
            staking_bps: 0,
        },
    ] {
        assert_eq!(
            client.try_set_split(&admin, &bad),
            Err(Ok(TreasuryError::InvalidSplit))
        );
    }

    let valid = FeeSplit {
        treasury_bps: 0,
        lp_bps: 10_000,
        staking_bps: 0,
    };
    client.set_split(&admin, &valid);
    assert_eq!(client.get_split(), valid);
}

#[test]
fn test_collect_receive_and_migrate_validate_amounts_and_emit_events() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let collector = Address::generate(&env);
    let key_id = Address::generate(&env);
    let legacy = Address::generate(&env);

    client.initialize(&admin);
    client.set_collector(&admin, &collector, &true);

    assert_eq!(
        client.try_collect_fee(&collector, &key_id, &0),
        Err(Ok(TreasuryError::InvalidAmount))
    );
    assert_eq!(
        client.try_collect_fee(&collector, &key_id, &-5),
        Err(Ok(TreasuryError::InvalidAmount))
    );
    assert_eq!(
        client.try_receive_fee(&0),
        Err(Ok(TreasuryError::InvalidAmount))
    );
    assert_eq!(
        client.try_receive_fee(&-1),
        Err(Ok(TreasuryError::InvalidAmount))
    );
    assert_eq!(
        client.try_migrate_balance(&admin, &legacy, &0),
        Err(Ok(TreasuryError::InvalidAmount))
    );
    assert_eq!(
        client.try_migrate_balance(&admin, &legacy, &-10),
        Err(Ok(TreasuryError::InvalidAmount))
    );

    client.receive_fee(&400);
    client.migrate_balance(&admin, &legacy, &600);
    client.migrate_balance(&admin, &legacy, &200);
    assert_eq!(client.get_migrated_balance(&legacy), 800);
    assert_eq!(client.get_treasury_balance(), 1_200);

    let mut saw_received = false;
    let mut migrated_events = 0u32;
    for (_, topics, data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            let sym: Symbol = first.into_val(&env);
            if sym == Symbol::new(&env, "FeeReceived") {
                assert_eq!(i128::try_from_val(&env, &data).unwrap(), 400);
                saw_received = true;
            } else if sym == Symbol::new(&env, "BalanceMigrated") {
                migrated_events += 1;
            }
        }
    }
    assert!(saw_received);
    assert_eq!(migrated_events, 2);
}

#[test]
fn test_withdraw_and_distribute_edge_cases_and_epochs() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let collector = Address::generate(&env);
    let treasury_dest = env.register(MockReceiver, ());
    let lp = env.register(MockReceiver, ());
    let staking = env.register(MockReceiver, ());
    let outsider = Address::generate(&env);
    let key_id = Address::generate(&env);

    client.initialize(&admin);
    client.set_collector(&admin, &collector, &true);
    client.configure_destinations(&admin, &treasury_dest, &lp, &staking);
    client.set_split(
        &admin,
        &FeeSplit {
            treasury_bps: 5_000,
            lp_bps: 2_500,
            staking_bps: 2_500,
        },
    );

    // Unconfigured destination rejected.
    assert_eq!(
        client.try_withdraw(&outsider),
        Err(Ok(TreasuryError::Unauthorized))
    );
    // Zero-balance withdraw returns 0.
    assert_eq!(client.withdraw(&lp), 0);

    client.collect_fee(&collector, &key_id, &1_000);
    assert_eq!(client.withdraw(&treasury_dest), 500);
    assert_eq!(client.withdraw(&lp), 250);
    assert_eq!(client.withdraw(&staking), 250);
    assert_eq!(
        MockReceiverClient::new(&env, &treasury_dest).total_received(),
        500
    );
    assert_eq!(MockReceiverClient::new(&env, &lp).total_received(), 250);
    assert_eq!(
        MockReceiverClient::new(&env, &staking).total_received(),
        250
    );

    // Receive funds for distribution validation.
    client.receive_fee(&300);
    let r1 = Address::generate(&env);
    let r2 = Address::generate(&env);

    assert_eq!(
        client.try_distribute(&vec![&env, r1.clone()], &vec![&env, 100, 200]),
        Err(Ok(TreasuryError::LengthMismatch))
    );
    assert_eq!(
        client.try_distribute(&vec![&env, r1.clone()], &vec![&env, 0]),
        Err(Ok(TreasuryError::InvalidAmount))
    );
    assert_eq!(
        client.try_distribute(&vec![&env, r1.clone()], &vec![&env, -5]),
        Err(Ok(TreasuryError::InvalidAmount))
    );
    assert_eq!(
        client.try_distribute(
            &vec![&env, r1.clone(), r2.clone()],
            &vec![&env, i128::MAX, 1]
        ),
        Err(Ok(TreasuryError::ArithmeticOverflow))
    );

    // Epoch 0 and Epoch 1 distributions.
    client.distribute(&vec![&env, r1.clone()], &vec![&env, 120]);
    client.distribute(&vec![&env, r2.clone()], &vec![&env, 180]);
    assert_eq!(client.get_treasury_balance(), 0);
    assert_eq!(client.get_distribution_history(&0).unwrap().epoch, 0);
    assert_eq!(client.get_distribution_history(&1).unwrap().epoch, 1);
    assert_eq!(client.get_distribution_history(&2), None);
}
