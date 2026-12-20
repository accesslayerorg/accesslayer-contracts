use super::*;
use ed25519_dalek::{Signer, SigningKey};
use soroban_sdk::{
    contract, contractimpl,
    testutils::{Address as _, Events, Ledger},
    token, Address, Env, IntoVal, Symbol,
};
use test_utils::ShortDeliveringToken;

#[contract]
struct MockCurve;

#[contractimpl]
impl MockCurve {
    pub fn curve_price(_env: Env, _key_id: Address) -> i128 {
        100
    }
}

struct Setup<'a> {
    env: Env,
    client: SignedQuoteExecutionContractClient<'a>,
    admin: Address,
    quoter: Address,
    taker: Address,
    key_id: Address,
    key_token: Address,
    payment_token: Address,
    treasury: Address,
    royalty_recipient: Address,
    signer: SigningKey,
}

fn setup(max_notional: i128) -> Setup<'static> {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.sequence_number = 10);

    let contract = env.register(SignedQuoteExecutionContract, ());
    let client = SignedQuoteExecutionContractClient::new(&env, &contract);
    let admin = Address::generate(&env);
    let quoter = Address::generate(&env);
    let taker = Address::generate(&env);
    let key_id = Address::generate(&env);
    let treasury = Address::generate(&env);
    let royalty_recipient = Address::generate(&env);
    let key_token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    let payment_token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    let curve = env.register(MockCurve, ());

    client.initialize(
        &admin,
        &payment_token,
        &key_token,
        &treasury,
        &royalty_recipient,
        &curve,
        &100,
        &200,
        &1_000,
        &100,
    );
    let signer = SigningKey::from_bytes(&[7; 32]);
    let public_key = BytesN::from_array(&env, &signer.verifying_key().to_bytes());
    client.approve_quoter_with_key(&admin, &quoter, &public_key, &max_notional);

    token::StellarAssetClient::new(&env, &key_token).mint(&quoter, &1_000);
    token::StellarAssetClient::new(&env, &key_token).mint(&taker, &100);
    token::StellarAssetClient::new(&env, &payment_token).mint(&quoter, &100_000);
    token::StellarAssetClient::new(&env, &payment_token).mint(&taker, &10_000);
    client.deposit_quote_inventory(&quoter, &key_id, &1_000, &100_000);

    Setup {
        env,
        client,
        admin,
        quoter,
        taker,
        key_id,
        key_token,
        payment_token,
        treasury,
        royalty_recipient,
        signer,
    }
}

fn quote(s: &Setup<'_>, nonce: u64, price: i128, quantity: i128, expiry: u32) -> PriceQuote {
    PriceQuote {
        quoter: s.quoter.clone(),
        key_id: s.key_id.clone(),
        side: SIDE_BUY,
        quantity,
        price,
        nonce,
        expiry,
        fee_config_version: 0,
    }
}

fn sign(s: &Setup<'_>, quote: &PriceQuote) -> BytesN<64> {
    let payload = s.client.quote_payload(quote);
    let message: std::vec::Vec<u8> = payload.iter().collect();
    BytesN::from_array(&s.env, &s.signer.sign(&message).to_bytes())
}

#[test]
fn valid_quote_settles_once_with_fees_and_royalty() {
    let s = setup(50_000);
    let q = quote(&s, 1, 100, 10, 20);
    let signature = sign(&s, &q);
    let event = s.client.execute_quote(&s.taker, &q, &signature);

    assert_eq!(event.notional, 1_000);
    assert_eq!(event.protocol_fee, 10);
    assert_eq!(event.royalty_fee, 20);

    let executed: Symbol = Symbol::new(&s.env, QUOTE_EXECUTED_EVENT);
    let mut found = false;
    for (_, topics, _) in s.env.events().all().iter() {
        let name: Symbol = topics.get(0).unwrap().into_val(&s.env);
        if name == executed {
            found = true;
        }
    }
    assert!(found);

    assert!(s.client.is_nonce_used(&s.quoter, &1));
    assert!(s
        .client
        .try_execute_quote(&s.taker, &q, &signature)
        .is_err());

    let keys = token::TokenClient::new(&s.env, &s.key_token);
    let payment = token::TokenClient::new(&s.env, &s.payment_token);
    assert_eq!(keys.balance(&s.taker), 110);
    assert_eq!(payment.balance(&s.treasury), 10);
    assert_eq!(payment.balance(&s.royalty_recipient), 20);
    assert_eq!(payment.balance(&s.quoter), 1_000);
}

#[test]
fn expired_replayed_and_tampered_quotes_are_rejected() {
    let s = setup(50_000);
    let q = quote(&s, 1, 100, 10, 20);
    let signature = sign(&s, &q);

    s.env.ledger().with_mut(|l| l.sequence_number = 21);
    assert!(s
        .client
        .try_execute_quote(&s.taker, &q, &signature)
        .is_err());

    s.env.ledger().with_mut(|l| l.sequence_number = 20);
    s.client.execute_quote(&s.taker, &q, &signature);
    assert!(s
        .client
        .try_execute_quote(&s.taker, &q, &signature)
        .is_err());

    let mut tampered = quote(&s, 2, 100, 10, 20);
    tampered.price = 101;
    let signature = sign(&s, &quote(&s, 2, 100, 10, 20));
    assert!(s
        .client
        .try_execute_quote(&s.taker, &tampered, &signature)
        .is_err());
}

#[test]
fn notional_limit_and_curve_deviation_are_enforced() {
    let s = setup(1_500);
    let q = quote(&s, 1, 100, 20, 20);
    let signature = sign(&s, &q);
    assert!(s
        .client
        .try_execute_quote(&s.taker, &q, &signature)
        .is_err());

    let s = setup(50_000);
    let q = quote(&s, 1, 200, 10, 20);
    let signature = sign(&s, &q);
    assert!(s
        .client
        .try_execute_quote(&s.taker, &q, &signature)
        .is_err());
}

#[test]
fn revoking_a_quoter_blocks_new_quotes() {
    let s = setup(50_000);
    s.client.revoke_quoter(&s.admin, &s.quoter);
    let q = quote(&s, 1, 100, 10, 20);
    let signature = sign(&s, &q);
    assert!(s
        .client
        .try_execute_quote(&s.taker, &q, &signature)
        .is_err());
}

#[test]
fn short_delivering_token_reverts_inventory_deposit_and_leaves_state_unchanged() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.sequence_number = 10);

    let contract = env.register(SignedQuoteExecutionContract, ());
    let client = SignedQuoteExecutionContractClient::new(&env, &contract);
    let admin = Address::generate(&env);
    let quoter = Address::generate(&env);
    let key_id = Address::generate(&env);
    let treasury = Address::generate(&env);
    let royalty_recipient = Address::generate(&env);
    let key_token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    let (short_token, short_token_id) = ShortDeliveringToken::register(&env);
    short_token.set_shortfall(&10);
    let curve = env.register(MockCurve, ());

    client.initialize(
        &admin,
        &short_token_id,
        &key_token,
        &treasury,
        &royalty_recipient,
        &curve,
        &100,
        &200,
        &1_000,
        &100,
    );
    let signer = SigningKey::from_bytes(&[7; 32]);
    let public_key = BytesN::from_array(&env, &signer.verifying_key().to_bytes());
    client.approve_quoter_with_key(&admin, &quoter, &public_key, &50_000);
    short_token.mint(&quoter, &1_000);

    assert_eq!(
        client.try_deposit_quote_inventory(&quoter, &key_id, &0, &500),
        Err(Ok(QuoteError::UnsupportedToken))
    );
    assert_eq!(short_token.balance(&quoter), 1_000);
    assert_eq!(short_token.balance(&contract), 0);
    let inventory = client.quote_inventory(&quoter, &key_id);
    assert_eq!(inventory.keys, 0);
    assert_eq!(inventory.payment, 0);
}

#[test]
fn all_state_changing_entrypoints_emit_events_and_failures_emit_none() {
    use soroban_sdk::{symbol_short, TryFromVal};

    let s = setup(50_000);

    // Trigger deposit & withdraw events, plus key/approval updates.
    let key_v2 = BytesN::from_array(&s.env, &[9u8; 32]);
    s.client.set_quoter_public_key(&s.admin, &s.quoter, &key_v2);
    let key_events = s.env.events().all();
    assert_eq!(key_events.len(), 1);
    let (_, tk, dk) = key_events.get(0).unwrap();
    assert_eq!(
        Symbol::try_from_val(&s.env, &tk.get(0).unwrap()),
        Ok(symbol_short!("qkey_upd"))
    );
    let kp1 = QuoterKeyUpdatedEvent::try_from_val(&s.env, &dk).unwrap();
    assert_eq!(kp1.old_public_key, None);
    assert_eq!(kp1.new_public_key, key_v2);

    // Second key update captures prior key.
    let key_v3 = BytesN::from_array(&s.env, &[10u8; 32]);
    s.client.set_quoter_public_key(&s.admin, &s.quoter, &key_v3);
    let (_, _, dk2) = s.env.events().all().get(0).unwrap();
    let kp2 = QuoterKeyUpdatedEvent::try_from_val(&s.env, &dk2).unwrap();
    assert_eq!(kp2.old_public_key, Some(key_v2));
    assert_eq!(kp2.new_public_key, key_v3);

    // approve_quoter emits old & new approval state.
    s.client.approve_quoter(&s.admin, &s.quoter, &75_000);
    let appr_events = s.env.events().all();
    assert_eq!(appr_events.len(), 1);
    let (_, ta, da) = appr_events.get(0).unwrap();
    assert_eq!(
        Symbol::try_from_val(&s.env, &ta.get(0).unwrap()),
        Ok(symbol_short!("q_appr"))
    );
    let ap = QuoterApprovedEvent::try_from_val(&s.env, &da).unwrap();
    assert!(ap.old_approved);
    assert_eq!(ap.old_max_notional, 50_000);
    assert!(ap.new_approved);
    assert_eq!(ap.new_max_notional, 75_000);
    assert_eq!(ap.new_public_key, key_v3);

    // Failed approve_quoter emits no event.
    assert_eq!(
        s.client.try_approve_quoter(&s.admin, &s.quoter, &0),
        Err(Ok(QuoteError::InvalidAmount))
    );
    assert_eq!(s.env.events().all().len(), 0);

    // Deposit emits inv_dep and failed deposit emits none.
    token::StellarAssetClient::new(&s.env, &s.key_token).mint(&s.quoter, &50);
    s.client
        .deposit_quote_inventory(&s.quoter, &s.key_id, &50, &0);
    let dep_events = s.env.events().all();
    let (_, td, dd) = dep_events.get(dep_events.len() - 1).unwrap();
    assert_eq!(
        Symbol::try_from_val(&s.env, &td.get(0).unwrap()),
        Ok(symbol_short!("inv_dep"))
    );
    let dp = QuoteInventoryUpdatedEvent::try_from_val(&s.env, &dd).unwrap();
    assert_eq!(dp.keys_delta, 50);
    assert_eq!(dp.new_keys, 1_050);

    assert_eq!(
        s.client
            .try_deposit_quote_inventory(&s.quoter, &s.key_id, &0, &0),
        Err(Ok(QuoteError::InvalidAmount))
    );
    assert_eq!(s.env.events().all().len(), 0);

    // Withdraw emits inv_wdr and failed withdraw emits none.
    s.client
        .withdraw_quote_inventory(&s.quoter, &s.key_id, &50, &0);
    let wdr_events = s.env.events().all();
    let (_, tw, dw) = wdr_events.get(wdr_events.len() - 1).unwrap();
    assert_eq!(
        Symbol::try_from_val(&s.env, &tw.get(0).unwrap()),
        Ok(symbol_short!("inv_wdr"))
    );
    let wp = QuoteInventoryUpdatedEvent::try_from_val(&s.env, &dw).unwrap();
    assert_eq!(wp.keys_delta, 50);
    assert_eq!(wp.new_keys, 1_000);

    assert_eq!(
        s.client
            .try_withdraw_quote_inventory(&s.quoter, &s.key_id, &10_000, &0),
        Err(Ok(QuoteError::InsufficientInventory))
    );
    assert_eq!(s.env.events().all().len(), 0);

    // Revoke emits q_rev with old & new approved state.
    s.client.revoke_quoter(&s.admin, &s.quoter);
    let rev_events = s.env.events().all();
    assert_eq!(rev_events.len(), 1);
    let (_, tr, dr) = rev_events.get(0).unwrap();
    assert_eq!(
        Symbol::try_from_val(&s.env, &tr.get(0).unwrap()),
        Ok(symbol_short!("q_rev"))
    );
    let rp = QuoterRevokedEvent::try_from_val(&s.env, &dr).unwrap();
    assert!(rp.old_approved);
    assert!(!rp.new_approved);
}
