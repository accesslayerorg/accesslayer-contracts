//! Integration tests for key transfer restrictions (#1511).
//!
//! Covers the allowlist gate, the post-buy transfer lock, disabling both
//! restrictions, configuration reads, batched transfers, and delegated
//! `transfer_from` transfers.

mod contract_test_env;

use contract_test_env::{
    register_creator_keys, register_test_creator, set_key_price_for_tests, set_test_timestamp,
    test_env_with_auths,
};
use creator_keys::{
    AllowanceError, ContractError, CreatorKeysContractClient, TransferRestrictions,
};
use soroban_sdk::{testutils::Address as _, Address, Env, Vec};

const KEY_PRICE: i128 = 100;
const T0: u64 = 1_700_000_000;

struct Fixture<'a> {
    client: CreatorKeysContractClient<'a>,
    creator: Address,
    holder: Address,
}

fn setup(env: &Env) -> Fixture<'_> {
    let (client, _) = register_creator_keys(env);
    set_key_price_for_tests(env, &client, KEY_PRICE);
    let creator = register_test_creator(env, &client, "alice");
    let holder = Address::generate(env);
    set_test_timestamp(env, T0);
    client.buy_key(&creator, &holder, &KEY_PRICE, &None);
    Fixture {
        client,
        creator,
        holder,
    }
}

#[test]
fn test_get_transfer_restrictions_returns_disabled_defaults() {
    let env = test_env_with_auths();
    let f = setup(&env);

    assert_eq!(
        f.client.get_transfer_restrictions(&f.creator),
        TransferRestrictions {
            allowlist_enabled: false,
            transfer_lock_seconds: 0,
            allowlist_size: 0,
        }
    );
}

#[test]
fn test_set_transfer_restrictions_stores_config_and_allowlist_size() {
    let env = test_env_with_auths();
    let f = setup(&env);
    let wallet_a = Address::generate(&env);
    let wallet_b = Address::generate(&env);

    f.client
        .set_transfer_restrictions(&f.creator, &true, &3_600);
    f.client
        .manage_transfer_allowlist(&f.creator, &wallet_a, &true);
    f.client
        .manage_transfer_allowlist(&f.creator, &wallet_b, &true);

    assert_eq!(
        f.client.get_transfer_restrictions(&f.creator),
        TransferRestrictions {
            allowlist_enabled: true,
            transfer_lock_seconds: 3_600,
            allowlist_size: 2,
        }
    );
}

#[test]
fn test_transfer_restrictions_reject_unregistered_key() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let unknown = Address::generate(&env);

    assert_eq!(
        client.try_set_transfer_restrictions(&unknown, &true, &0),
        Err(Ok(ContractError::NotRegistered))
    );
    assert_eq!(
        client.try_manage_transfer_allowlist(&unknown, &Address::generate(&env), &true),
        Err(Ok(ContractError::NotRegistered))
    );
}

#[test]
fn test_allowlist_blocks_non_allowlisted_recipient_without_state_change() {
    let env = test_env_with_auths();
    let f = setup(&env);
    let recipient = Address::generate(&env);

    f.client.set_transfer_restrictions(&f.creator, &true, &0);

    let result = f
        .client
        .try_transfer_keys(&f.creator, &f.holder, &recipient, &1);
    assert_eq!(result, Err(Ok(ContractError::TransferNotAllowed)));
    assert_eq!(f.client.get_key_balance(&f.creator, &f.holder), 1);
    assert_eq!(f.client.get_key_balance(&f.creator, &recipient), 0);
}

#[test]
fn test_allowlisted_recipient_can_receive_transfer() {
    let env = test_env_with_auths();
    let f = setup(&env);
    let recipient = Address::generate(&env);

    f.client.set_transfer_restrictions(&f.creator, &true, &0);
    f.client
        .manage_transfer_allowlist(&f.creator, &recipient, &true);

    f.client
        .transfer_keys(&f.creator, &f.holder, &recipient, &1);

    assert_eq!(f.client.get_key_balance(&f.creator, &f.holder), 0);
    assert_eq!(f.client.get_key_balance(&f.creator, &recipient), 1);
}

#[test]
fn test_removing_wallet_from_allowlist_restores_restriction() {
    let env = test_env_with_auths();
    let f = setup(&env);
    let recipient = Address::generate(&env);
    let other = Address::generate(&env);

    f.client.set_transfer_restrictions(&f.creator, &true, &0);
    f.client
        .manage_transfer_allowlist(&f.creator, &recipient, &true);
    f.client
        .transfer_keys(&f.creator, &f.holder, &recipient, &1);

    f.client
        .manage_transfer_allowlist(&f.creator, &recipient, &false);
    assert_eq!(
        f.client
            .get_transfer_restrictions(&f.creator)
            .allowlist_size,
        0
    );

    let result = f
        .client
        .try_transfer_keys(&f.creator, &recipient, &other, &1);
    assert_eq!(result, Err(Ok(ContractError::TransferNotAllowed)));
    assert_eq!(f.client.get_key_balance(&f.creator, &recipient), 1);
    assert_eq!(f.client.get_key_balance(&f.creator, &other), 0);
}

#[test]
fn test_manage_transfer_allowlist_is_idempotent_and_reports_size() {
    let env = test_env_with_auths();
    let f = setup(&env);
    let wallet = Address::generate(&env);
    let absent = Address::generate(&env);

    f.client
        .manage_transfer_allowlist(&f.creator, &wallet, &true);
    f.client
        .manage_transfer_allowlist(&f.creator, &wallet, &true);
    assert_eq!(
        f.client
            .get_transfer_restrictions(&f.creator)
            .allowlist_size,
        1
    );

    f.client
        .manage_transfer_allowlist(&f.creator, &absent, &false);
    assert_eq!(
        f.client
            .get_transfer_restrictions(&f.creator)
            .allowlist_size,
        1
    );

    f.client
        .manage_transfer_allowlist(&f.creator, &wallet, &false);
    assert_eq!(
        f.client
            .get_transfer_restrictions(&f.creator)
            .allowlist_size,
        0
    );
}

#[test]
fn test_manage_transfer_allowlist_rejects_zero_address() {
    let env = test_env_with_auths();
    let f = setup(&env);
    let zero = Address::from_string(&soroban_sdk::String::from_str(
        &env,
        "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
    ));

    assert_eq!(
        f.client
            .try_manage_transfer_allowlist(&f.creator, &zero, &true),
        Err(Ok(ContractError::ZeroAddress))
    );
}

#[test]
fn test_transfer_lock_blocks_until_lock_seconds_elapsed() {
    let env = test_env_with_auths();
    let f = setup(&env);
    let recipient = Address::generate(&env);

    f.client
        .set_transfer_restrictions(&f.creator, &false, &3_600);

    // One second before the lock expires, the transfer is rejected.
    set_test_timestamp(&env, T0 + 3_599);
    let result = f
        .client
        .try_transfer_keys(&f.creator, &f.holder, &recipient, &1);
    assert_eq!(result, Err(Ok(ContractError::TransferNotAllowed)));
    assert_eq!(f.client.get_key_balance(&f.creator, &f.holder), 1);
    assert_eq!(f.client.get_key_balance(&f.creator, &recipient), 0);

    // At the boundary the lock has elapsed and the transfer succeeds.
    set_test_timestamp(&env, T0 + 3_600);
    f.client
        .transfer_keys(&f.creator, &f.holder, &recipient, &1);
    assert_eq!(f.client.get_key_balance(&f.creator, &recipient), 1);
}

#[test]
fn test_transfer_lock_and_allowlist_both_apply() {
    let env = test_env_with_auths();
    let f = setup(&env);
    let recipient = Address::generate(&env);

    f.client
        .set_transfer_restrictions(&f.creator, &true, &3_600);

    // Allowlisted recipient is still blocked until the lock elapses.
    f.client
        .manage_transfer_allowlist(&f.creator, &recipient, &true);
    set_test_timestamp(&env, T0 + 10);
    assert_eq!(
        f.client
            .try_transfer_keys(&f.creator, &f.holder, &recipient, &1),
        Err(Ok(ContractError::TransferNotAllowed))
    );

    set_test_timestamp(&env, T0 + 3_600);
    f.client
        .transfer_keys(&f.creator, &f.holder, &recipient, &1);
    assert_eq!(f.client.get_key_balance(&f.creator, &recipient), 1);
}

#[test]
fn test_disabling_both_restrictions_allows_any_recipient_immediately() {
    let env = test_env_with_auths();
    let f = setup(&env);
    let recipient = Address::generate(&env);

    f.client
        .set_transfer_restrictions(&f.creator, &true, &10_000);
    assert_eq!(
        f.client
            .try_transfer_keys(&f.creator, &f.holder, &recipient, &1),
        Err(Ok(ContractError::TransferNotAllowed))
    );

    f.client.set_transfer_restrictions(&f.creator, &false, &0);
    assert_eq!(
        f.client.get_transfer_restrictions(&f.creator),
        TransferRestrictions {
            allowlist_enabled: false,
            transfer_lock_seconds: 0,
            allowlist_size: 0,
        }
    );

    // Still at T0: no lock and no allowlist, so the transfer succeeds.
    f.client
        .transfer_keys(&f.creator, &f.holder, &recipient, &1);
    assert_eq!(f.client.get_key_balance(&f.creator, &recipient), 1);
}

#[test]
fn test_batch_transfer_rejects_non_allowlisted_recipient_atomically() {
    let env = test_env_with_auths();
    let f = setup(&env);
    f.client.buy_key(&f.creator, &f.holder, &KEY_PRICE, &None);
    let allowed = Address::generate(&env);
    let blocked = Address::generate(&env);

    f.client.set_transfer_restrictions(&f.creator, &true, &0);
    f.client
        .manage_transfer_allowlist(&f.creator, &allowed, &true);

    let mut transfers = Vec::new(&env);
    transfers.push_back((allowed.clone(), 1));
    transfers.push_back((blocked.clone(), 1));

    let result = f
        .client
        .try_batch_transfer_keys(&f.creator, &f.holder, &transfers);
    assert_eq!(result, Err(Ok(ContractError::TransferNotAllowed)));
    assert_eq!(f.client.get_key_balance(&f.creator, &f.holder), 2);
    assert_eq!(f.client.get_key_balance(&f.creator, &allowed), 0);
    assert_eq!(f.client.get_key_balance(&f.creator, &blocked), 0);
}

#[test]
fn test_transfer_from_maps_transfer_restriction_to_allowance_error() {
    let env = test_env_with_auths();
    let f = setup(&env);
    let spender = Address::generate(&env);
    let recipient = Address::generate(&env);

    f.client.approve(&f.holder, &spender, &f.creator, &1);
    f.client.set_transfer_restrictions(&f.creator, &true, &0);

    let result = f
        .client
        .try_transfer_from(&spender, &f.holder, &recipient, &f.creator, &1);
    assert_eq!(result, Err(Ok(AllowanceError::TransferNotAllowed)));
    assert_eq!(f.client.get_key_balance(&f.creator, &f.holder), 1);
    assert_eq!(f.client.get_key_balance(&f.creator, &recipient), 0);

    f.client
        .manage_transfer_allowlist(&f.creator, &recipient, &true);
    f.client
        .transfer_from(&spender, &f.holder, &recipient, &f.creator, &1);
    assert_eq!(f.client.get_key_balance(&f.creator, &recipient), 1);
}
