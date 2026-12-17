extern crate std;

use crate::{Error, HolderInsurancePool, HolderInsurancePoolClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, BytesN, Env,
};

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
