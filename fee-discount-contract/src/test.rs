extern crate std;

use crate::{
    Error, FeeDiscountContract, FeeDiscountContractClient, Tier, TiersUpdatedEvent,
    VolumeRecordedEvent,
};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Events, Ledger},
    Address, Env, Symbol, TryFromVal,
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

#[test]
fn emits_events_on_init_tiers_and_volume_and_none_on_failure() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(FeeDiscountContract, ());
    let client = FeeDiscountContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let wallet = Address::generate(&env);

    client.initialize(&admin);
    let init_events = env.events().all();
    assert_eq!(init_events.len(), 1);
    let (_, topics, _) = init_events.get(0).unwrap();
    assert_eq!(
        Symbol::try_from_val(&env, &topics.get(0).unwrap()),
        Ok(symbol_short!("init"))
    );

    // Failed re-init emits no event.
    assert_eq!(
        client.try_initialize(&admin),
        Err(Ok(Error::AlreadyInitialized))
    );
    assert_eq!(env.events().all().len(), 0);

    let tiers_v1 = soroban_sdk::vec![
        &env,
        Tier {
            threshold: 100,
            discount_bps: 100,
        }
    ];
    client.set_tiers(&admin, &tiers_v1);
    let tier_events = env.events().all();
    assert_eq!(tier_events.len(), 1);
    let (_, t1, d1) = tier_events.get(0).unwrap();
    assert_eq!(
        Symbol::try_from_val(&env, &t1.get(0).unwrap()),
        Ok(symbol_short!("tiers_upd"))
    );
    let payload1 = TiersUpdatedEvent::try_from_val(&env, &d1).unwrap();
    assert_eq!(payload1.old_tiers.len(), 0);
    assert_eq!(payload1.new_tiers, tiers_v1);

    let tiers_v2 = soroban_sdk::vec![
        &env,
        Tier {
            threshold: 100,
            discount_bps: 150,
        },
        Tier {
            threshold: 500,
            discount_bps: 300,
        }
    ];
    client.set_tiers(&admin, &tiers_v2);
    let (_, _, d2) = env.events().all().get(0).unwrap();
    let payload2 = TiersUpdatedEvent::try_from_val(&env, &d2).unwrap();
    assert_eq!(payload2.old_tiers, tiers_v1);
    assert_eq!(payload2.new_tiers, tiers_v2);

    // Failed set_tiers emits no event.
    let rogue = Address::generate(&env);
    assert_eq!(
        client.try_set_tiers(&rogue, &tiers_v1),
        Err(Ok(Error::Unauthorized))
    );
    assert_eq!(env.events().all().len(), 0);

    // Volume below first threshold still emits vol_rec event.
    client.record_volume(&wallet, &50);
    let vol_events = env.events().all();
    assert_eq!(vol_events.len(), 1);
    let (_, tv, dv) = vol_events.get(0).unwrap();
    assert_eq!(
        Symbol::try_from_val(&env, &tv.get(0).unwrap()),
        Ok(symbol_short!("vol_rec"))
    );
    let vol_payload = VolumeRecordedEvent::try_from_val(&env, &dv).unwrap();
    assert_eq!(vol_payload.old_amount, 0);
    assert_eq!(vol_payload.new_amount, 50);
    assert_eq!(vol_payload.old_tier, 0);
    assert_eq!(vol_payload.new_tier, 0);

    // Crossing threshold emits both tier transition and vol_rec.
    client.record_volume(&wallet, &60);
    let crossed_events = env.events().all();
    assert_eq!(crossed_events.len(), 2);

    // Failed volume update emits no event.
    assert_eq!(
        client.try_record_volume(&wallet, &-5),
        Err(Ok(Error::InvalidTier))
    );
    assert_eq!(env.events().all().len(), 0);
}

#[test]
fn window_boundary_uses_exact_thirty_day_seconds() {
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
                discount_bps: 100,
            },
            Tier {
                threshold: 200,
                discount_bps: 250,
            },
        ],
    );

    let start = 1_000u64;
    env.ledger().set_timestamp(start);
    let d1 = client.record_volume(&wallet, &100);
    assert_eq!(d1.tier, 1);
    assert_eq!(d1.discount_bps, 100);

    // 1 second before the 30-day window (2_592_000s) expires: volume must still accumulate.
    env.ledger().set_timestamp(start + 2_591_999);
    let d2 = client.record_volume(&wallet, &100);
    assert_eq!(d2.tier, 2);
    assert_eq!(d2.discount_bps, 250);

    // At the exact 30-day boundary (2_592_000s): volume window must reset.
    env.ledger().set_timestamp(start + 2_592_000);
    let d3 = client.record_volume(&wallet, &50);
    assert_eq!(d3.tier, 0);
    assert_eq!(d3.discount_bps, 0);
}

#[test]
fn boundary_discount_bps_and_zero_volume_are_accepted() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(FeeDiscountContract, ());
    let client = FeeDiscountContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let wallet = Address::generate(&env);

    client.initialize(&admin);
    // Exact upper bound 10_000 bps (100%) is valid.
    client.set_tiers(
        &admin,
        &soroban_sdk::vec![
            &env,
            Tier {
                threshold: 100,
                discount_bps: 10_000,
            },
        ],
    );

    // Zero volume is valid and leaves wallet at tier 0.
    let zero = client.record_volume(&wallet, &0);
    assert_eq!(zero.tier, 0);
    assert_eq!(zero.discount_bps, 0);

    let reached = client.record_volume(&wallet, &100);
    assert_eq!(reached.tier, 1);
    assert_eq!(reached.discount_bps, 10_000);
}

#[test]
fn get_discount_matches_tier_index_and_rechecks_thresholds() {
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
                discount_bps: 150,
            },
            Tier {
                threshold: 500,
                discount_bps: 400,
            },
        ],
    );

    // Wallet with no recorded volume has tier 0 and 0 bps discount.
    let empty = client.get_discount(&wallet);
    assert_eq!(empty.tier, 0);
    assert_eq!(empty.discount_bps, 0);

    // Tier 1 lookup verifies 1-based index (0 + 1 == 1) and threshold >= check.
    client.record_volume(&wallet, &100);
    let tier1 = client.get_discount(&wallet);
    assert_eq!(tier1.tier, 1);
    assert_eq!(tier1.discount_bps, 150);

    // Tier 2 lookup distinguishes (i + 1) from (i * 1) and (i - 1).
    client.record_volume(&wallet, &400);
    let tier2 = client.get_discount(&wallet);
    assert_eq!(tier2.tier, 2);
    assert_eq!(tier2.discount_bps, 400);

    // Raising thresholds above the wallet's stored volume zeros discount_bps while preserving stored tier.
    client.set_tiers(
        &admin,
        &soroban_sdk::vec![
            &env,
            Tier {
                threshold: 600,
                discount_bps: 150,
            },
            Tier {
                threshold: 1_000,
                discount_bps: 400,
            },
        ],
    );
    let stale = client.get_discount(&wallet);
    assert_eq!(stale.tier, 2);
    assert_eq!(stale.discount_bps, 0);
}
