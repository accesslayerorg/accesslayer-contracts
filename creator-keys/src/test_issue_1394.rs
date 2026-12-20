//! Deterministic tests for #1394: source switches are bounded by a cooldown
//! and a hysteresis band, and blocked switches surface as errors.

use crate::p2p_swap_dividend_stream_oracle::*;
use crate::ContractError;
use soroban_sdk::{
    contract, contractimpl,
    testutils::{Address as _, Events, Ledger},
    Address, Env, Symbol, TryFromVal, Val,
};

#[contract]
struct MockFeed;

#[contractimpl]
impl MockFeed {
    pub fn set(env: Env, asset: Address, price: i128, ledger: u32) {
        env.storage()
            .instance()
            .set(&asset, &PriceData { price, ledger });
    }

    pub fn price(env: Env, asset: Address) -> PriceData {
        env.storage().instance().get(&asset).unwrap()
    }
}

struct Fixture<'a> {
    env: &'a Env,
    guard: OracleGuardContractClient<'a>,
    primary: MockFeedClient<'a>,
    fallback: MockFeedClient<'a>,
    asset: Address,
}

fn fixture(env: &Env, cooldown: u32, hysteresis: u32) -> Fixture<'_> {
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.sequence_number = 1_000);
    let guard = OracleGuardContractClient::new(env, &env.register(OracleGuardContract, ()));
    let primary = MockFeedClient::new(env, &env.register(MockFeed, ()));
    let fallback = MockFeedClient::new(env, &env.register(MockFeed, ()));
    let admin = Address::generate(env);
    guard.init_oracle(&admin);
    guard.set_oracle_config(
        &admin,
        &primary.address,
        &Some(fallback.address.clone()),
        &10,
        &500,
    );
    guard.set_failover_policy(
        &admin,
        &FailoverPolicy {
            switch_cooldown_ledgers: cooldown,
            hysteresis_ledgers: hysteresis,
        },
    );
    Fixture {
        env,
        guard,
        primary,
        fallback,
        asset: Address::generate(env),
    }
}

fn has_event(env: &Env, name: &str) -> bool {
    let sym = Symbol::new(env, name);
    env.events().all().iter().any(|(_, topics, _)| {
        topics
            .get(0)
            .and_then(|t| Symbol::try_from_val(env, &t).ok())
            .is_some_and(|s| s == sym)
    })
}

#[test]
fn oracle_failover_policy_defaults_are_bounded() {
    let env = Env::default();
    env.mock_all_auths();
    let guard = OracleGuardContractClient::new(&env, &env.register(OracleGuardContract, ()));
    let policy = guard.get_failover_policy();
    assert!(policy.switch_cooldown_ledgers > 0);
    assert!(policy.hysteresis_ledgers > 0);
    assert_eq!(
        OracleSourceState::default(),
        guard.get_source_state(&Address::generate(&env))
    );
}

#[test]
fn oracle_cooldown_prevents_immediate_return_to_primary() {
    let env = Env::default();
    let f = fixture(&env, 5, 2);
    f.primary.set(&f.asset, &1_000, &980); // age 20, far outside the band
    f.fallback.set(&f.asset, &1_040, &1_000); // 4% deviation, within tolerance

    assert_eq!(f.guard.get_price(&f.asset), 1_040);
    assert_eq!(
        f.guard.get_source_state(&f.asset).source,
        PriceSource::Fallback
    );
    assert!(has_event(f.env, "oracle_fallback_used"));

    // Primary recovers while the cooldown is still running: keep the fallback.
    f.primary.set(&f.asset, &1_000, &1_000);
    assert_eq!(f.guard.get_price(&f.asset), 1_040);
    assert_eq!(
        f.guard.get_source_state(&f.asset).source,
        PriceSource::Fallback
    );

    f.env.ledger().with_mut(|l| l.sequence_number += 4);
    assert_eq!(f.guard.get_price(&f.asset), 1_040);
    assert_eq!(
        f.guard.get_source_state(&f.asset).source,
        PriceSource::Fallback
    );

    // Cooldown elapsed (5 ledgers) and primary age 4 is inside the recovery band.
    f.env.ledger().with_mut(|l| l.sequence_number += 1);
    assert_eq!(f.guard.get_price(&f.asset), 1_000);
    assert_eq!(
        f.guard.get_source_state(&f.asset).source,
        PriceSource::Primary
    );
    assert!(has_event(f.env, "oracle_primary_resumed"));
    assert_eq!(f.guard.oracle_status(&f.asset).source, PriceSource::Primary);
}

#[test]
fn oracle_hysteresis_blocks_fallback_inside_the_band() {
    let env = Env::default();
    let f = fixture(&env, 0, 2);
    f.primary.set(&f.asset, &1_000, &990); // age 10 (max age)
    f.fallback.set(&f.asset, &2_000, &1_000);

    f.env.ledger().with_mut(|l| l.sequence_number += 2);
    // age 12 is stale but still inside max_age + hysteresis: no transition.
    assert_eq!(
        f.guard.try_get_price(&f.asset),
        Err(Ok(ContractError::OracleTransitionBlocked))
    );
    assert_eq!(f.guard.oracle_status(&f.asset).source, PriceSource::Primary);
    assert_eq!(
        f.guard.get_source_state(&f.asset).source,
        PriceSource::Primary
    );

    f.env.ledger().with_mut(|l| l.sequence_number += 1);
    // age 13 is outside the band: one switch, then stable fallback.
    assert_eq!(f.guard.get_price(&f.asset), 2_000);
    assert_eq!(
        f.guard.get_source_state(&f.asset).source,
        PriceSource::Fallback
    );
    f.env.ledger().with_mut(|l| l.sequence_number += 1);
    assert_eq!(f.guard.get_price(&f.asset), 2_000);
    assert_eq!(
        f.guard.get_source_state(&f.asset).source,
        PriceSource::Fallback
    );
}

#[test]
fn oracle_blocked_switch_never_serves_a_stale_committed_source() {
    let env = Env::default();
    let f = fixture(&env, 5, 2);
    f.primary.set(&f.asset, &1_000, &980);
    f.fallback.set(&f.asset, &2_000, &1_000);
    assert_eq!(f.guard.get_price(&f.asset), 2_000);

    // Fallback is now stale, primary is fresh but inside the recovery band.
    f.env.ledger().with_mut(|l| l.sequence_number += 1);
    f.fallback.set(&f.asset, &2_000, &990); // age 11
    f.primary.set(&f.asset, &1_000, &999); // age 2 (outside recovery band: > 8)
    assert_eq!(
        f.guard.try_get_price(&f.asset),
        Err(Ok(ContractError::OracleTransitionBlocked))
    );
    assert_eq!(
        f.guard.get_source_state(&f.asset).source,
        PriceSource::Fallback
    );
}

#[test]
fn oracle_policy_is_admin_only() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.sequence_number = 1_000);
    let guard = OracleGuardContractClient::new(&env, &env.register(OracleGuardContract, ()));
    let admin = Address::generate(&env);
    let mallory = Address::generate(&env);
    guard.init_oracle(&admin);
    let policy = FailoverPolicy {
        switch_cooldown_ledgers: 50,
        hysteresis_ledgers: 10,
    };
    assert_eq!(
        guard.try_set_failover_policy(&mallory, &policy),
        Err(Ok(ContractError::Unauthorized))
    );
    guard.set_failover_policy(&admin, &policy);
    assert_eq!(guard.get_failover_policy(), policy);
}
