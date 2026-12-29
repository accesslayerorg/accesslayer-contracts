//! #1390: a quote is executed only under the fee configuration it was priced with.

use super::{
    PriceQuote, QuoteError, SignedQuoteExecutionContract, SignedQuoteExecutionContractClient,
    SIDE_BUY,
};
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{Address, BytesN, Env};

struct Setup<'a> {
    env: Env,
    client: SignedQuoteExecutionContractClient<'a>,
    admin: Address,
    quoter: Address,
    key_id: Address,
}

fn setup() -> Setup<'static> {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.sequence_number = 100);
    let id = env.register(SignedQuoteExecutionContract, ());
    let client = SignedQuoteExecutionContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.initialize(
        &admin,
        &Address::generate(&env),
        &Address::generate(&env),
        &Address::generate(&env),
        &Address::generate(&env),
        &Address::generate(&env),
        &100u32,
        &50u32,
        &1_000u32,
        &10u32,
    );
    Setup {
        quoter: Address::generate(&env),
        key_id: Address::generate(&env),
        env,
        client,
        admin,
    }
}

fn quote(s: &Setup<'_>, fee_config_version: u32) -> PriceQuote {
    PriceQuote {
        quoter: s.quoter.clone(),
        key_id: s.key_id.clone(),
        side: SIDE_BUY,
        quantity: 1,
        price: 1_000,
        nonce: 1,
        expiry: 200,
        fee_config_version,
    }
}

#[test]
fn the_fee_version_starts_at_zero_and_increments_on_each_change() {
    let s = setup();
    assert_eq!(s.client.fee_config_version(), 0);
    assert_eq!(s.client.set_fees(&s.admin, &200u32, &75u32), 1);
    assert_eq!(s.client.fee_config_version(), 1);
    assert_eq!(s.client.set_fees(&s.admin, &300u32, &0u32), 2);
    assert_eq!(s.client.fee_config_version(), 2);
}

#[test]
fn a_quote_priced_before_a_fee_change_is_rejected_not_repriced() {
    let s = setup();
    let before = quote(&s, 0);
    s.client.set_fees(&s.admin, &200u32, &75u32);

    // The signature is never checked for a stale quote, so a dummy one is enough here.
    let dummy = BytesN::from_array(&s.env, &[0u8; 64]);
    let taker = Address::generate(&s.env);
    let result = s.client.try_execute_quote(&taker, &before, &dummy);

    assert_eq!(result.unwrap_err().unwrap(), QuoteError::StaleFeeConfig);
}

#[test]
fn the_payload_commits_to_the_fee_configuration_version() {
    let s = setup();
    let v0 = s.client.quote_payload(&quote(&s, 0));
    let v1 = s.client.quote_payload(&quote(&s, 1));
    assert_ne!(v0, v1);
}

#[test]
fn only_the_admin_can_change_fees() {
    let s = setup();
    let stranger = Address::generate(&s.env);
    assert!(s.client.try_set_fees(&stranger, &200u32, &75u32).is_err());
    assert_eq!(s.client.fee_config_version(), 0);
}

#[test]
fn fee_rates_above_100_percent_are_rejected() {
    let s = setup();
    assert!(s.client.try_set_fees(&s.admin, &10_001u32, &0u32).is_err());
    assert!(s.client.try_set_fees(&s.admin, &0u32, &10_001u32).is_err());
    assert_eq!(s.client.fee_config_version(), 0);
}
