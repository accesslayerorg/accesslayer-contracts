extern crate std;

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, BytesN, Env,
};

fn setup(env: &Env) -> (HolderInsurancePoolClient<'_>, Address, Address) {
    env.mock_all_auths();
    let contract_id = env.register(HolderInsurancePool, ());
    let client = HolderInsurancePoolClient::new(env, &contract_id);
    let admin = Address::generate(env);
    let key_id = Address::generate(env);
    client.initialize(&admin);
    (client, admin, key_id)
}

#[test]
fn cover_trigger_claim_and_double_claim_are_tracked() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(HolderInsurancePool, ());
    let client = HolderInsurancePoolClient::new(&env, &id);
    let admin = Address::generate(&env);
    let holder = Address::generate(&env);
    let key = Address::generate(&env);
    client.initialize(&admin);
    client.fund(&admin, &1_000);
    let cover = client.buy_cover(&holder, &key, &500, &100, &100, &10_000);
    let evidence = BytesN::from_array(&env, &[7; 32]);
    assert_eq!(client.try_claim(&holder, &cover), Err(Ok(Error::NoTrigger)));
    client.declare_trigger(&admin, &key, &1, &evidence);
    assert_eq!(client.claim(&holder, &cover), 500);
    assert_eq!(
        client.try_claim(&holder, &cover),
        Err(Ok(Error::AlreadyClaimed))
    );
}

#[test]
fn cover_cap_and_expiry_are_enforced() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(HolderInsurancePool, ());
    let client = HolderInsurancePoolClient::new(&env, &id);
    let admin = Address::generate(&env);
    let holder = Address::generate(&env);
    let key = Address::generate(&env);
    client.initialize(&admin);
    client.fund(&admin, &100);
    assert_eq!(
        client.try_buy_cover(&holder, &key, &101, &10, &100, &10_000),
        Err(Ok(Error::CapExceeded))
    );
    client.fund(&admin, &1_000);
    let cover = client.buy_cover(&holder, &key, &50, &1, &100, &10_000);
    env.ledger().set_sequence_number(2);
    assert_eq!(client.try_claim(&holder, &cover), Err(Ok(Error::Expired)));
}

#[test]
fn price_drop_trigger_safeguards_ported_from_key_insurance() {
    let env = Env::default();
    let (client, admin, key_id) = setup(&env);
    let holder = Address::generate(&env);

    client.fund(&admin, &10_000);
    let cover = client.buy_cover(&holder, &key_id, &1_000, &100, &100, &5_000);
    assert_eq!(
        client.try_trigger_price_drop(&key_id, &1_000, &5_000),
        Err(Ok(Error::KeyPriceNotSet))
    );
    client.set_key_price(&admin, &key_id, &500);
    assert_eq!(
        client.try_trigger_price_drop(&key_id, &1_000, &0),
        Err(Ok(Error::InvalidThresholdBps))
    );
    assert_eq!(
        client.try_trigger_price_drop(&key_id, &1_000, &10_000),
        Err(Ok(Error::InvalidThresholdBps))
    );
    assert_eq!(
        client.try_trigger_price_drop(&key_id, &1_000, &5_000),
        Err(Ok(Error::PriceAboveThreshold))
    );
    client.set_key_price(&admin, &key_id, &499);
    client.trigger_price_drop(&key_id, &1_000, &5_000);
    assert_eq!(client.claim(&holder, &cover), 1_000);
}

#[test]
fn withdraw_premium_surplus_enforces_reserve_ratio() {
    let env = Env::default();
    let (client, admin, key_id) = setup(&env);
    client.fund(&admin, &10_000);
    client.buy_cover(&admin, &key_id, &5_000, &100, &100, &10_000);
    assert_eq!(
        client.try_withdraw_premium_surplus(&admin, &9_001),
        Err(Ok(Error::ReserveViolation))
    );
    client.withdraw_premium_surplus(&admin, &9_000);
    assert_eq!(client.get_pool_balance(), 1_000);
}
