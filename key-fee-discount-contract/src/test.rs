extern crate std;

use crate::{
    Error, FeeApplied, FeeTierApplied, KeyFeeDiscountContract, KeyFeeDiscountContractClient, Tier,
    TierResolution,
};
use soroban_sdk::{
    testutils::{Address as _, Events, Ledger},
    Address, Env, Symbol, TryFromVal, Vec,
};

fn tiers(env: &Env) -> Vec<Tier> {
    soroban_sdk::vec![
        &env,
        Tier {
            volume_threshold: 100,
            fee_bps: 100,
        },
        Tier {
            volume_threshold: 200,
            fee_bps: 250,
        },
        Tier {
            volume_threshold: 400,
            fee_bps: 0,
        },
    ]
}

fn setup(env: &Env) -> (KeyFeeDiscountContractClient<'static>, Address, Address) {
    env.mock_all_auths();
    let id = env.register(KeyFeeDiscountContract, ());
    let client = KeyFeeDiscountContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let key_id = Address::generate(&env);
    client.initialize(&admin);
    client.initialize_tiers(&admin, &key_id, &tiers(env));
    (client, admin, key_id)
}

fn fee_tier_applied_events(env: &Env) -> Vec<FeeTierApplied> {
    let topic = Symbol::new(&env, "fee_tier_applied");
    let mut out = Vec::new(env);
    for (_, topics, data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            if Symbol::try_from_val(env, &first) == Ok(topic.clone()) {
                if let Ok(event) = FeeTierApplied::try_from_val(env, &data) {
                    out.push_back(event);
                }
            }
        }
    }
    out
}

#[test]
fn tier_resolution_respects_threshold_boundaries() {
    let env = Env::default();
    let (client, _, key_id) = setup(&env);
    let wallet = Address::generate(&env);

    client.buy(&key_id, &wallet, &99);
    let r: TierResolution = client.resolve_tier(&key_id, &wallet);
    assert_eq!(r.fee_bps, 0);
    assert_eq!(r.volume_to_next_tier, Some(1i128));

    client.buy(&key_id, &wallet, &1);
    let r: TierResolution = client.resolve_tier(&key_id, &wallet);
    assert_eq!(r.fee_bps, 100);
    assert_eq!(r.volume_to_next_tier, Some(100i128));

    client.sell(&key_id, &wallet, &100);
    let r: TierResolution = client.resolve_tier(&key_id, &wallet);
    assert_eq!(r.fee_bps, 250);
    assert_eq!(r.volume_to_next_tier, Some(200i128));

    client.sell(&key_id, &wallet, &200);
    let r: TierResolution = client.resolve_tier(&key_id, &wallet);
    assert_eq!(r.fee_bps, 0);
    assert_eq!(r.volume_to_next_tier, Option::<i128>::None);
}

#[test]
fn volume_to_next_tier_is_none_at_top_tier() {
    let env = Env::default();
    let (client, _, key_id) = setup(&env);
    let wallet = Address::generate(&env);

    client.buy(&key_id, &wallet, &400);
    let r: TierResolution = client.resolve_tier(&key_id, &wallet);
    assert_eq!(r.fee_bps, 0);
    assert_eq!(r.volume_to_next_tier, Option::<i128>::None);
}

#[test]
fn rolling_window_excludes_aged_trades_and_downgrades_tier() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(KeyFeeDiscountContract, ());
    let client = KeyFeeDiscountContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let key_id = Address::generate(&env);
    let wallet = Address::generate(&env);
    client.initialize(&admin);
    client.initialize_tiers(&admin, &key_id, &tiers(&env));

    let now = env.ledger().timestamp();
    env.ledger().set_timestamp(now);

    client.buy(&key_id, &wallet, &150);
    let r: TierResolution = client.resolve_tier(&key_id, &wallet);
    assert_eq!(r.fee_bps, 100);

    // Still inside the 24h window: the earlier trade still counts.
    env.ledger().set_timestamp(now + 23 * 60 * 60);
    client.buy(&key_id, &wallet, &1);
    let r: TierResolution = client.resolve_tier(&key_id, &wallet);
    assert_eq!(r.fee_bps, 100);
    assert_eq!(client.get_volume(&key_id, &wallet), 151);

    // Past 24h: the bucket decays and the tier downgrades.
    env.ledger().set_timestamp(now + 24 * 60 * 60 + 1);
    client.buy(&key_id, &wallet, &1);
    let r: TierResolution = client.resolve_tier(&key_id, &wallet);
    assert_eq!(r.fee_bps, 0);
    assert_eq!(client.get_volume(&key_id, &wallet), 1);
}

#[test]
fn fee_tier_applied_emitted_on_buy_and_sell() {
    let env = Env::default();
    let (client, _, key_id) = setup(&env);
    let wallet = Address::generate(&env);

    client.buy(&key_id, &wallet, &200);
    let buy_events = fee_tier_applied_events(&env);
    assert_eq!(buy_events.len(), 1);
    let e0 = buy_events.get(0).unwrap();
    assert_eq!(e0.key_id, key_id);
    assert_eq!(e0.wallet, wallet);
    assert_eq!(e0.fee_bps, 250);
    assert_eq!(e0.volume_24h, 200);

    client.sell(&key_id, &wallet, &50);
    let sell_events = fee_tier_applied_events(&env);
    assert_eq!(sell_events.len(), 1);
    let e1 = sell_events.get(0).unwrap();
    assert_eq!(e1.key_id, key_id);
    assert_eq!(e1.wallet, wallet);
    assert_eq!(e1.fee_bps, 250);
    assert_eq!(e1.volume_24h, 250);

    // key_id and wallet are indexed as event topics.
    let (_, topics, _) = env.events().all().get(0).unwrap();
    assert_eq!(
        Address::try_from_val(&env, &topics.get(1).unwrap()),
        Ok(key_id.clone())
    );
    assert_eq!(
        Address::try_from_val(&env, &topics.get(2).unwrap()),
        Ok(wallet.clone())
    );
}

#[test]
fn trade_fee_applies_resolved_tier_bps() {
    let env = Env::default();
    let (client, _, key_id) = setup(&env);
    let wallet = Address::generate(&env);

    let applied: FeeApplied = client.buy(&key_id, &wallet, &100);
    assert_eq!(applied.fee_bps, 100);
    assert_eq!(applied.fee_amount, 1);
    assert_eq!(applied.volume_24h, 100);

    let applied: FeeApplied = client.sell(&key_id, &wallet, &150);
    assert_eq!(applied.fee_bps, 250);
    assert_eq!(applied.fee_amount, 3);
    assert_eq!(applied.volume_24h, 250);
}

#[test]
fn initialize_tiers_validation_and_auth() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(KeyFeeDiscountContract, ());
    let client = KeyFeeDiscountContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let other = Address::generate(&env);
    let key_id = Address::generate(&env);
    client.initialize(&admin);

    assert_eq!(
        client.try_initialize_tiers(&other, &key_id, &tiers(&env)),
        Err(Ok(Error::Unauthorized))
    );

    assert_eq!(
        client.try_initialize_tiers(&admin, &key_id, &Vec::<Tier>::new(&env)),
        Err(Ok(Error::InvalidTier))
    );

    assert_eq!(
        client.try_initialize_tiers(
            &admin,
            &key_id,
            &soroban_sdk::vec![
                &env,
                Tier {
                    volume_threshold: 200,
                    fee_bps: 100,
                },
                Tier {
                    volume_threshold: 100,
                    fee_bps: 50,
                },
            ]
        ),
        Err(Ok(Error::InvalidTier))
    );

    assert_eq!(
        client.try_initialize_tiers(
            &admin,
            &key_id,
            &soroban_sdk::vec![
                &env,
                Tier {
                    volume_threshold: 100,
                    fee_bps: 10_001,
                },
            ]
        ),
        Err(Ok(Error::InvalidTier))
    );

    client.initialize_tiers(&admin, &key_id, &tiers(&env));

    assert_eq!(
        client.try_initialize_tiers(&admin, &key_id, &tiers(&env)),
        Err(Ok(Error::AlreadyInitialized))
    );
}

#[test]
fn trades_require_initialized_key_and_non_negative_amount() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(KeyFeeDiscountContract, ());
    let client = KeyFeeDiscountContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let key_id = Address::generate(&env);
    let wallet = Address::generate(&env);
    client.initialize(&admin);

    assert_eq!(
        client.try_buy(&key_id, &wallet, &100),
        Err(Ok(Error::NotInitialized))
    );
    assert_eq!(
        client.try_sell(&key_id, &wallet, &100),
        Err(Ok(Error::NotInitialized))
    );

    client.initialize_tiers(&admin, &key_id, &tiers(&env));

    assert_eq!(
        client.try_buy(&key_id, &wallet, &-1),
        Err(Ok(Error::InvalidTier))
    );
    assert_eq!(
        client.try_sell(&key_id, &wallet, &-1),
        Err(Ok(Error::InvalidTier))
    );
}

#[test]
fn resolve_tier_fee_applied_and_volume_per_wallet() {
    let env = Env::default();
    let (client, _, key_id) = setup(&env);
    let wallet_a = Address::generate(&env);
    let wallet_b = Address::generate(&env);

    client.buy(&key_id, &wallet_a, &300);
    let r: TierResolution = client.resolve_tier(&key_id, &wallet_a);
    assert_eq!(r.fee_bps, 250);
    assert_eq!(client.get_volume(&key_id, &wallet_a), 300);

    let r: TierResolution = client.resolve_tier(&key_id, &wallet_b);
    assert_eq!(r.fee_bps, 0);
    assert_eq!(client.get_volume(&key_id, &wallet_b), 0);

    let applied: FeeApplied = client.buy(&key_id, &wallet_b, &500);
    assert_eq!(applied.fee_bps, 0);
    assert_eq!(client.get_volume(&key_id, &wallet_b), 500);
}
