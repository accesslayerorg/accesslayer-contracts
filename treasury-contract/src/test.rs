use super::*;
use soroban_sdk::{testutils::Address as _, vec, Address, Env, String};

#[test]
fn test_treasury() {
    let env = Env::default();
    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin);

    let key_id = String::from_str(&env, "key123");

    // Collect fee
    client.collect_fee(&key_id, &1000);
    assert_eq!(client.get_treasury_balance(), 1000);

    client.collect_fee(&key_id, &500);
    assert_eq!(client.get_treasury_balance(), 1500);

    // Distribute
    let recipient1 = Address::generate(&env);
    let recipient2 = Address::generate(&env);
    let recipients = vec![&env, recipient1.clone(), recipient2.clone()];
    let amounts = vec![&env, 700, 300];

    // Mock admin auth
    env.mock_all_auths();

    client.distribute(&recipients, &amounts);

    assert_eq!(client.get_treasury_balance(), 500);

    let history = client.get_distribution_history(&0).unwrap();
    assert_eq!(history.epoch, 0);
    assert_eq!(history.recipients, recipients);
    assert_eq!(history.amounts, amounts);
}

// Invariant: INV-FEE-005 (distribution cannot exceed the balance).
#[test]
#[should_panic(expected = "Insufficient balance")]
fn test_distribute_insufficient_balance() {
    let env = Env::default();
    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin);

    let key_id = String::from_str(&env, "key123");
    client.collect_fee(&key_id, &100);

    let recipient = Address::generate(&env);
    let recipients = vec![&env, recipient];
    let amounts = vec![&env, 200];

    env.mock_all_auths();

    client.distribute(&recipients, &amounts);
}

// Invariant: INV-AUTH-002 (distribution requires the stored admin).
#[test]
fn invariant_auth_002_distribution_requires_admin_authorization() {
    let env = Env::default();
    let contract_id = env.register(TreasuryContract, ());
    let client = TreasuryContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin);

    let key_id = String::from_str(&env, "key123");
    client.collect_fee(&key_id, &100);

    let recipient = Address::generate(&env);
    let recipients = vec![&env, recipient];
    let amounts = vec![&env, 100];

    assert!(client.try_distribute(&recipients, &amounts).is_err());
    assert_eq!(client.get_treasury_balance(), 100);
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

// Invariant: INV-FEE-006 (distributions are bounded by spendable funds, not
// the raw balance, so reserved obligations are never spent).
#[test]
fn invariant_fee_006_liabilities_reduce_spendable_and_bound_distribution() {
    let (env, client, admin, reference) = fixture();
    env.mock_all_auths();
    client.collect_fee(&String::from_str(&env, "key"), &1_000);
    client.reserve_liability(
        &admin,
        &LiabilityKind::CreatorPayout,
        &reference,
        &300,
    );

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
    client.collect_fee(&String::from_str(&env, "key"), &500);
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
    client.collect_fee(&String::from_str(&env, "key"), &400);
    client.reserve_liability(&admin, &LiabilityKind::PendingRefund, &reference, &250);

    // The payout transfer fails; no release call is made.
    let (recipients, amounts) = payout(&env, 250);
    assert!(client.try_distribute(&recipients, &amounts).is_err());
    assert_eq!(client.get_liability(&LiabilityKind::PendingRefund, &reference), 250);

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
    client.collect_fee(&String::from_str(&env, "key"), &100);
    client.reserve_liability(&admin, &LiabilityKind::Claimant, &reference, &101);
}

#[test]
#[should_panic(expected = "Release exceeds reserved liability")]
fn release_cannot_exceed_reserved_liability() {
    let (env, client, admin, reference) = fixture();
    env.mock_all_auths();
    client.collect_fee(&String::from_str(&env, "key"), &100);
    client.reserve_liability(&admin, &LiabilityKind::CreatorPayout, &reference, &40);
    client.release_liability(&admin, &LiabilityKind::CreatorPayout, &reference, &41);
}

#[test]
fn liability_writes_require_admin() {
    let (env, client, admin, reference) = fixture();
    let mallory = Address::generate(&env);
    client.collect_fee(&String::from_str(&env, "key"), &100);

    assert!(client
        .try_reserve_liability(&mallory, &LiabilityKind::CreatorPayout, &reference, &50)
        .is_err());
    env.mock_all_auths();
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
    client.collect_fee(&String::from_str(&env, "key"), &50);
    client.reserve_liability(&admin, &LiabilityKind::HolderDividend, &reference, &50);
    assert_eq!(client.get_spendable_balance(), 0);

    client.collect_fee(&String::from_str(&env, "key"), &200);
    assert_eq!(client.get_treasury_position().spendable, 200);

    client.release_liability(&admin, &LiabilityKind::HolderDividend, &reference, &20);
    assert_eq!(client.get_liability(&LiabilityKind::HolderDividend, &reference), 30);
    assert_eq!(client.get_treasury_position().spendable, 220);

    client.collect_fee(&String::from_str(&env, "key"), &10);
    let position = client.get_treasury_position();
    assert_eq!((position.balance, position.liabilities, position.spendable), (260, 30, 230));
}
