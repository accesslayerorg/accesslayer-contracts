extern crate std;

use crate::{Error, HolderInsurancePool, HolderInsurancePoolClient};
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
fn test_fund_buy_cover_and_claim() {
    let env = Env::default();
    let (client, admin, key_id) = setup(&env);
    let lp = Address::generate(&env);
    let holder = Address::generate(&env);

    client.fund(&lp, &10_000);
    assert_eq!(client.get_pool_balance(), 10_000);

    let cover_id = client.buy_cover(&holder, &key_id, &2_000, &100, &100, &5_000);
    assert_eq!(cover_id, 1);
    assert_eq!(client.get_total_cover(), 2_000);

    let cover = client.get_cover(&cover_id).unwrap();
    assert_eq!(cover.amount, 2_000);
    assert_eq!(cover.premium, 20);
    assert!(!cover.claimed);

    let evidence = BytesN::from_array(&env, &[1u8; 32]);
    client.declare_trigger(&admin, &key_id, &1, &evidence);

    let payout = client.claim(&holder, &cover_id);
    assert_eq!(payout, 2_000);
    assert_eq!(client.get_pool_balance(), 8_000);
    assert_eq!(client.get_total_cover(), 0);

    // Double claim rejected
    assert_eq!(
        client.try_claim(&holder, &cover_id),
        Err(Ok(Error::AlreadyClaimed))
    );
}

#[test]
fn test_cap_exceeded_and_expired_cover() {
    let env = Env::default();
    let (client, admin, key_id) = setup(&env);
    let lp = Address::generate(&env);
    let holder = Address::generate(&env);

    client.fund(&lp, &1_000);
    // Max cover ratio = 50% (5_000 bps) -> max 500
    assert_eq!(
        client.try_buy_cover(&holder, &key_id, &600, &10, &100, &5_000),
        Err(Ok(Error::CapExceeded))
    );

    let cover_id = client.buy_cover(&holder, &key_id, &400, &10, &100, &5_000);
    let evidence = BytesN::from_array(&env, &[2u8; 32]);
    client.declare_trigger(&admin, &key_id, &1, &evidence);

    env.ledger().with_mut(|l| l.sequence_number += 10);
    assert_eq!(
        client.try_claim(&holder, &cover_id),
        Err(Ok(Error::Expired))
    );
}

#[test]
fn test_price_drop_trigger_safeguards_ported_from_key_insurance() {
    let env = Env::default();
    let (client, admin, key_id) = setup(&env);
    let lp = Address::generate(&env);
    let holder = Address::generate(&env);

    client.fund(&lp, &10_000);
    let cover_id = client.buy_cover(&holder, &key_id, &1_000, &100, &100, &5_000);

    // Missing price fails
    assert_eq!(
        client.try_trigger_price_drop(&key_id, &1_000, &5_000),
        Err(Ok(Error::KeyPriceNotSet))
    );

    // Invalid threshold_bps fails
    client.set_key_price(&admin, &key_id, &500);
    assert_eq!(client.get_key_price(&key_id), Some(500));
    assert_eq!(
        client.try_trigger_price_drop(&key_id, &1_000, &0),
        Err(Ok(Error::InvalidThresholdBps))
    );
    assert_eq!(
        client.try_trigger_price_drop(&key_id, &1_000, &10_000),
        Err(Ok(Error::InvalidThresholdBps))
    );

    // Exact threshold boundary (500 == 1_000 * 5_000 / 10_000) does NOT trigger
    assert_eq!(
        client.try_trigger_price_drop(&key_id, &1_000, &5_000),
        Err(Ok(Error::PriceAboveThreshold))
    );

    // Strictly below threshold triggers and allows claim
    client.set_key_price(&admin, &key_id, &499);
    client.trigger_price_drop(&key_id, &1_000, &5_000);
    assert_eq!(client.claim(&holder, &cover_id), 1_000);
}

#[test]
fn test_withdraw_premium_surplus_enforces_reserve_ratio() {
    let env = Env::default();
    let (client, admin, key_id) = setup(&env);
    let lp = Address::generate(&env);
    let holder = Address::generate(&env);

    client.fund(&lp, &10_000);
    client.buy_cover(&holder, &key_id, &5_000, &100, &100, &10_000);
    // Min reserve = 20% of 5_000 = 1_000. Max withdrawable = 9_000.
    assert_eq!(
        client.try_withdraw_premium_surplus(&admin, &9_001),
        Err(Ok(Error::ReserveViolation))
    );
    client.withdraw_premium_surplus(&admin, &9_000);
    assert_eq!(client.get_pool_balance(), 1_000);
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
fn buy_cover_validates_each_parameter_and_allows_exact_cap_and_max_bps() {
    let env = Env::default();
    let (client, admin, key_id) = setup(&env);
    let holder = Address::generate(&env);

    client.fund(&admin, &10_000);

    // Each invalid parameter must fail independently with InvalidAmount.
    assert_eq!(
        client.try_buy_cover(&holder, &key_id, &0, &10, &100, &5_000),
        Err(Ok(Error::InvalidAmount))
    );
    assert_eq!(
        client.try_buy_cover(&holder, &key_id, &100, &0, &100, &5_000),
        Err(Ok(Error::InvalidAmount))
    );
    assert_eq!(
        client.try_buy_cover(&holder, &key_id, &100, &10, &10_001, &5_000),
        Err(Ok(Error::InvalidAmount))
    );
    assert_eq!(
        client.try_buy_cover(&holder, &key_id, &100, &10, &100, &10_001),
        Err(Ok(Error::InvalidAmount))
    );

    // Exact upper bound premium_rate_bps == 10_000 and exact cover cap (50% of 10_000 = 5_000)
    // must both succeed.
    let id1 = client.buy_cover(&holder, &key_id, &3_000, &10, &10_000, &5_000);
    assert_eq!(client.get_cover(&id1).unwrap().premium, 3_000);

    let id2 = client.buy_cover(&holder, &key_id, &2_000, &10, &500, &5_000);
    assert_eq!(client.get_cover(&id2).unwrap().premium, 100);
    assert_eq!(client.get_total_cover(), 5_000);

    // 1 unit over the exact cap must be rejected with CapExceeded.
    assert_eq!(
        client.try_buy_cover(&holder, &key_id, &1, &10, &500, &5_000),
        Err(Ok(Error::CapExceeded))
    );
}

#[test]
fn withdraw_premium_surplus_rejects_negative_and_accepts_zero() {
    let env = Env::default();
    let (client, admin, _key_id) = setup(&env);

    client.fund(&admin, &1_000);

    assert_eq!(
        client.try_withdraw_premium_surplus(&admin, &-1),
        Err(Ok(Error::ReserveViolation))
    );

    client.withdraw_premium_surplus(&admin, &0);
    assert_eq!(client.get_pool_balance(), 1_000);
}
