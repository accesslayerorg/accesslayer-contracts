extern crate std;

use crate::{Error, FeeDiscountContract, FeeDiscountContractClient, Tier};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Env,
};

#[test]
fn tiers_apply_at_boundaries_and_reset_after_window() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(FeeDiscountContract, ());
    let client = FeeDiscountContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let wallet = Address::generate(&env);
    client.initialize(&admin);
    client.set_tiers(
        &admin,
        &soroban_sdk::vec![
            &env,
            Tier {
                threshold: 100,
                discount_bps: 100
            },
            Tier {
                threshold: 200,
                discount_bps: 250
            },
        ],
    );
    assert_eq!(client.record_volume(&wallet, &99).tier, 0);
    assert_eq!(client.record_volume(&wallet, &1).discount_bps, 100);
    assert_eq!(client.record_volume(&wallet, &100).tier, 2);
    env.ledger().set_timestamp(30 * 24 * 60 * 60 + 1);
    assert_eq!(client.record_volume(&wallet, &1).tier, 0);
}

#[test]
fn invalid_tiers_and_amounts_are_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(FeeDiscountContract, ());
    let client = FeeDiscountContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    assert_eq!(
        client.try_set_tiers(
            &admin,
            &soroban_sdk::vec![
                &env,
                Tier {
                    threshold: 1,
                    discount_bps: 10_001
                }
            ]
        ),
        Err(Ok(Error::InvalidTier))
    );
    assert_eq!(
        client.try_record_volume(&Address::generate(&env), &-1),
        Err(Ok(Error::InvalidTier))
    );
}
