use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token, vec, Address, Env,
};
use test_utils::ShortDeliveringToken;

#[test]
fn short_delivering_token_reverts_claim_and_leaves_state_unchanged() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.sequence_number = 1);

    let contract = env.register(KeyDividendContract, ());
    let client = KeyDividendContractClient::new(&env, &contract);
    let key_id = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    let (short_token, short_token_id) = ShortDeliveringToken::register(&env);
    let creator = Address::generate(&env);
    let holder = Address::generate(&env);
    token::StellarAssetClient::new(&env, &key_id).mint(&holder, &10);
    short_token.mint(&creator, &1_000);

    let expiry = env.ledger().sequence() + 100;
    let id = client.declare_dividend(
        &creator,
        &key_id,
        &short_token_id,
        &1_000,
        &vec![&env, holder.clone()],
        &expiry,
    );

    short_token.set_shortfall(&10);
    assert_eq!(
        client.try_claim_dividend(&holder, &key_id, &id),
        Err(Ok(KeyDividendError::UnsupportedToken))
    );

    assert_eq!(short_token.balance(&holder), 0);
    assert_eq!(short_token.balance(&contract), 1_000);
    assert_eq!(client.get_dividend(&key_id, &id).claimed, 0);
    assert_eq!(client.get_dividend_claimable(&key_id, &id, &holder), 1_000);
}

fn setup_dividend() -> (
    Env,
    KeyDividendContractClient<'static>,
    Address,
    Address,
    Address,
    Address,
) {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.sequence_number = 1);
    let contract = env.register(KeyDividendContract, ());
    let client = KeyDividendContractClient::new(&env, &contract);
    let key_id = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    let token_id = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    let creator = Address::generate(&env);
    let holder_a = Address::generate(&env);
    let holder_b = Address::generate(&env);
    token::StellarAssetClient::new(&env, &key_id).mint(&holder_a, &3);
    token::StellarAssetClient::new(&env, &key_id).mint(&holder_b, &2);
    token::StellarAssetClient::new(&env, &token_id).mint(&creator, &100);
    (env, client, key_id, token_id, creator, holder_a)
}

#[test]
fn declares_and_claims_pro_rata_with_rounding() {
    let (env, client, key_id, token_id, creator, holder_a) = setup_dividend();
    let holder_b = Address::generate(&env);
    token::StellarAssetClient::new(&env, &key_id).mint(&holder_b, &2);
    let id = client.declare_dividend(
        &creator,
        &key_id,
        &token_id,
        &100,
        &vec![&env, holder_a.clone(), holder_b.clone()],
        &101,
    );
    assert_eq!(client.get_dividend_claimable(&key_id, &id, &holder_a), 60);
    assert_eq!(client.get_dividend_claimable(&key_id, &id, &holder_b), 40);
    assert_eq!(client.claim_dividend(&holder_a, &key_id, &id), 60);
    assert_eq!(client.claim_dividend(&holder_b, &key_id, &id), 40);
    assert_eq!(client.get_dividend(&key_id, &id).claimed, 100);
}

#[test]
fn validates_amount_deadline_and_holder_errors_before_transfer() {
    let (env, client, key_id, token_id, creator, holder) = setup_dividend();
    assert_eq!(
        client.try_declare_dividend(
            &creator,
            &key_id,
            &token_id,
            &0,
            &vec![&env, holder.clone()],
            &10
        ),
        Err(Ok(KeyDividendError::ZeroDistributionAmount))
    );
    assert_eq!(
        client.try_declare_dividend(
            &creator,
            &key_id,
            &token_id,
            &1,
            &vec![&env, holder.clone()],
            &1
        ),
        Err(Ok(KeyDividendError::DeadlinePassed))
    );
    let empty = Address::generate(&env);
    assert_eq!(
        client.try_declare_dividend(&creator, &key_id, &token_id, &1, &vec![&env, empty], &10),
        Err(Ok(KeyDividendError::NoKeyHolders))
    );
    assert_eq!(
        token::TokenClient::new(&env, &token_id).balance(&creator),
        100
    );
}

#[test]
fn expired_dividend_reclaims_unclaimed_balance_once() {
    let (env, client, key_id, token_id, creator, holder) = setup_dividend();
    let id = client.declare_dividend(
        &creator,
        &key_id,
        &token_id,
        &100,
        &vec![&env, holder.clone()],
        &10,
    );
    env.ledger().with_mut(|l| l.sequence_number = 11);
    assert_eq!(client.reclaim_expired_dividend(&key_id, &id), 100);
    assert_eq!(
        token::TokenClient::new(&env, &token_id).balance(&creator),
        100
    );
    assert_eq!(
        client.try_reclaim_expired_dividend(&key_id, &id),
        Err(Ok(KeyDividendError::AlreadyClaimed))
    );
}
