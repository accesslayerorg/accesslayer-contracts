use super::*;
use common::FeeCollectorClient;
use soroban_sdk::{
    contract, contractimpl,
    testutils::{Address as _, Events as _},
    vec, Address, Env, IntoVal, String, TryFromVal, Vec,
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

    // The SDK clears the event buffer at each contract call, so inspect the
    // events right after each call.
    client.receive_fee(&400);
    let mut saw_received = false;
    for (_, topics, data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            let sym: Symbol = first.into_val(&env);
            if sym == Symbol::new(&env, "FeeReceived") {
                assert_eq!(i128::try_from_val(&env, &data).unwrap(), 400);
                saw_received = true;
            }
        }
    }
    assert!(saw_received);

    for _ in 0..2 {
        client.migrate_balance(&admin, &legacy, &300);
        let mut migrated_events = 0u32;
        for (_, topics, _data) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                let sym: Symbol = first.into_val(&env);
                if sym == Symbol::new(&env, "BalanceMigrated") {
                    migrated_events += 1;
                }
            }
        }
        assert_eq!(migrated_events, 1);
    }
    assert_eq!(client.get_migrated_balance(&legacy), 600);
    assert_eq!(client.get_treasury_balance(), 1_000);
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

fn fixture<'a>() -> (Env, TreasuryContractClient<'a>, Address, String) {
    let env = Env::default();
    let id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    let reference = String::from_str(&env, "claim-1");
    (env, client, admin, reference)
}

fn payout(env: &Env, amount: i128) -> (Vec<Address>, Vec<i128>) {
    let recipient = Address::generate(env);
    (vec![env, recipient], vec![env, amount])
}

fn collect(env: &Env, client: &TreasuryContractClient, admin: &Address, amount: i128) {
    let collector = Address::generate(env);
    let key_id = Address::generate(env);
    client.set_collector(admin, &collector, &true);
    client.collect_fee(&collector, &key_id, &amount);
}

// Invariant: INV-FEE-006 (distributions are bounded by spendable funds, not
// the raw balance, so reserved obligations are never spent).
#[test]
fn invariant_fee_006_liabilities_reduce_spendable_and_bound_distribution() {
    let (env, client, admin, reference) = fixture();
    env.mock_all_auths();
    collect(&env, &client, &admin, 1_000);
    client.reserve_liability(&admin, &LiabilityKind::CreatorPayout, &reference, &300);

    let position = client.get_treasury_position();
    assert_eq!(
        (position.balance, position.liabilities, position.spendable),
        (1_000, 300, 700)
    );
    assert_eq!(client.get_spendable_balance(), 700);
    assert_eq!(
        client.get_liability(&LiabilityKind::CreatorPayout, &reference),
        300
    );
    assert_eq!(client.get_total_liabilities(), 300);

    let (recipients, amounts) = payout(&env, 300);
    client.distribute(&recipients, &amounts);
    assert_eq!(client.get_treasury_balance(), 700);
    assert_eq!(client.get_spendable_balance(), 400);

    let (_, too_large) = payout(&env, 401);
    assert!(client.try_distribute(&recipients, &too_large).is_err());
    assert_eq!(client.get_treasury_balance(), 700);
}

#[test]
fn distribute_exactly_spendable_balance_is_allowed() {
    let (env, client, admin, reference) = fixture();
    env.mock_all_auths();
    collect(&env, &client, &admin, 500);
    client.reserve_liability(&admin, &LiabilityKind::HolderDividend, &reference, &200);

    let (recipients, amounts) = payout(&env, 300);
    client.distribute(&recipients, &amounts);
    assert_eq!(client.get_treasury_balance(), 200);
    assert_eq!(client.get_spendable_balance(), 0);
    assert_eq!(client.get_total_liabilities(), 200);
}

// A failed external transfer must not release the reservation: retrying a
// distribution is rejected until settlement is confirmed explicitly.
#[test]
fn failed_transfer_keeps_liability_reserved_until_release() {
    let (env, client, admin, reference) = fixture();
    env.mock_all_auths();
    collect(&env, &client, &admin, 400);
    client.reserve_liability(&admin, &LiabilityKind::PendingRefund, &reference, &250);

    // The payout transfer fails; no release call is made.
    let (recipients, amounts) = payout(&env, 250);
    assert!(client.try_distribute(&recipients, &amounts).is_err());
    assert_eq!(
        client.get_liability(&LiabilityKind::PendingRefund, &reference),
        250
    );

    // Retry after an explicit release (confirmed settlement).
    client.release_liability(&admin, &LiabilityKind::PendingRefund, &reference, &250);
    client.distribute(&recipients, &amounts);
    assert_eq!(client.get_treasury_balance(), 150);
    assert_eq!(client.get_total_liabilities(), 0);
    assert_eq!(client.get_spendable_balance(), 150);
}

#[test]
#[should_panic(expected = "Reserve exceeds treasury balance")]
fn reserve_cannot_exceed_collected_balance() {
    let (env, client, admin, reference) = fixture();
    env.mock_all_auths();
    collect(&env, &client, &admin, 100);
    client.reserve_liability(&admin, &LiabilityKind::Claimant, &reference, &101);
}

#[test]
#[should_panic(expected = "Release exceeds reserved liability")]
fn release_cannot_exceed_reserved_liability() {
    let (env, client, admin, reference) = fixture();
    env.mock_all_auths();
    collect(&env, &client, &admin, 100);
    client.reserve_liability(&admin, &LiabilityKind::CreatorPayout, &reference, &40);
    client.release_liability(&admin, &LiabilityKind::CreatorPayout, &reference, &41);
}

#[test]
fn liability_writes_require_admin() {
    let (env, client, admin, reference) = fixture();
    let mallory = Address::generate(&env);
    env.mock_all_auths();
    collect(&env, &client, &admin, 100);

    assert!(client
        .try_reserve_liability(&mallory, &LiabilityKind::CreatorPayout, &reference, &50)
        .is_err());
    assert!(client
        .try_reserve_liability(&mallory, &LiabilityKind::CreatorPayout, &reference, &50)
        .is_err());
    assert_eq!(client.get_total_liabilities(), 0);
    assert_eq!(client.get_spendable_balance(), 100);

    client.reserve_liability(&admin, &LiabilityKind::CreatorPayout, &reference, &50);
    assert!(client
        .try_release_liability(&mallory, &LiabilityKind::CreatorPayout, &reference, &50)
        .is_err());
    assert_eq!(client.get_total_liabilities(), 50);
}

// Reordered operations: collecting more fees grows spendable without changing
// the liability; partial releases are reflected in the reconciliation view.
#[test]
fn reordered_collection_and_release_keep_view_conservative() {
    let (env, client, admin, reference) = fixture();
    env.mock_all_auths();
    collect(&env, &client, &admin, 50);
    client.reserve_liability(&admin, &LiabilityKind::HolderDividend, &reference, &50);
    assert_eq!(client.get_spendable_balance(), 0);

    collect(&env, &client, &admin, 200);
    assert_eq!(client.get_treasury_position().spendable, 200);

    client.release_liability(&admin, &LiabilityKind::HolderDividend, &reference, &20);
    assert_eq!(
        client.get_liability(&LiabilityKind::HolderDividend, &reference),
        30
    );
    assert_eq!(client.get_treasury_position().spendable, 220);

    collect(&env, &client, &admin, 10);
    let position = client.get_treasury_position();
    assert_eq!(
        (position.balance, position.liabilities, position.spendable),
        (260, 30, 230)
    );
}
