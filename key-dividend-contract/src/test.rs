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
