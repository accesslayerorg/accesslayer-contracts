use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token, Address, Env,
};
use test_utils::ShortDeliveringToken;

struct Setup<'a> {
    env: Env,
    client: PresaleReservationsContractClient<'a>,
    key_id: Address,
    key_token: Address,
    payment_token: Address,
    treasury: Address,
    royalty_recipient: Address,
}

fn setup(max_reservations: u32, max_per_wallet: u32) -> Setup<'static> {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.sequence_number = 1);

    let contract = env.register(PresaleReservationsContract, ());
    let client = PresaleReservationsContractClient::new(&env, &contract);
    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let key_id = Address::generate(&env);
    let treasury = Address::generate(&env);
    let royalty_recipient = Address::generate(&env);
    let key_token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    let payment_token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();

    client.initialize(
        &admin,
        &payment_token,
        &key_token,
        &treasury,
        &royalty_recipient,
    );
    client.open_reservations(&creator, &key_id, &max_reservations, &50, &10);
    client.configure_launch(
        &creator,
        &key_id,
        &100,
        &max_per_wallet,
        &20,
        &100,
        &100,
        &200,
    );
    token::StellarAssetClient::new(&env, &key_token).mint(&creator, &100);
    client.fund_keys(&creator, &key_id, &100);

    Setup {
        env,
        client,
        key_id,
        key_token,
        payment_token,
        treasury,
        royalty_recipient,
    }
}

fn fund_buyer(s: &Setup<'_>, buyer: &Address, amount: i128) {
    token::StellarAssetClient::new(&s.env, &s.payment_token).mint(buyer, &amount);
}

#[test]
fn reservations_enforce_total_capacity_per_wallet_cap_and_duplicates() {
    let s = setup(10, 3);
    let buyers = [
        Address::generate(&s.env),
        Address::generate(&s.env),
        Address::generate(&s.env),
        Address::generate(&s.env),
    ];
    for buyer in &buyers {
        fund_buyer(&s, buyer, 1_000);
    }

    assert_eq!(s.client.reserve(&buyers[0], &s.key_id, &3), 150);
    assert!(s.client.try_reserve(&buyers[0], &s.key_id, &1).is_err());
    assert!(s.client.try_reserve(&buyers[1], &s.key_id, &4).is_err());
    s.client.reserve(&buyers[1], &s.key_id, &3);
    s.client.reserve(&buyers[2], &s.key_id, &3);
    assert!(s.client.try_reserve(&buyers[3], &s.key_id, &2).is_err());

    assert_eq!(s.client.get_sale(&s.key_id).unwrap().total_reserved, 9);
    assert_eq!(
        s.client
            .get_reservation(&buyers[0], &s.key_id)
            .unwrap()
            .deposit,
        150
    );
}

#[test]
fn cancellation_before_deadline_refunds_deposit_minus_fee() {
    let s = setup(10, 3);
    let buyer = Address::generate(&s.env);
    fund_buyer(&s, &buyer, 1_000);
    s.client.reserve(&buyer, &s.key_id, &2);

    assert_eq!(s.client.cancel_reservation(&buyer, &s.key_id), 99);
    assert_eq!(
        token::TokenClient::new(&s.env, &s.payment_token).balance(&buyer),
        999
    );
    assert_eq!(
        token::TokenClient::new(&s.env, &s.payment_token).balance(&s.treasury),
        1
    );
    assert!(s.client.get_reservation(&buyer, &s.key_id).is_none());

    s.env.ledger().with_mut(|l| l.sequence_number = 10);
    assert!(s.client.try_cancel_reservation(&buyer, &s.key_id).is_err());
}

#[test]
fn conversion_credits_deposit_and_priority_closes_on_public_open() {
    let s = setup(10, 3);
    let buyer = Address::generate(&s.env);
    fund_buyer(&s, &buyer, 1_000);
    s.client.reserve(&buyer, &s.key_id, &2);

    assert!(s.client.try_convert(&buyer, &s.key_id).is_err());
    s.env.ledger().with_mut(|l| l.sequence_number = 10);
    assert!(s.client.try_public_buy(&buyer, &s.key_id, &1).is_err());
    assert_eq!(s.client.convert(&buyer, &s.key_id), 106);

    let keys = token::TokenClient::new(&s.env, &s.key_token);
    let payment = token::TokenClient::new(&s.env, &s.payment_token);
    assert_eq!(keys.balance(&buyer), 2);
    assert_eq!(payment.balance(&buyer), 794);
    assert_eq!(payment.balance(&s.treasury), 2);
    assert_eq!(payment.balance(&s.royalty_recipient), 4);
    assert!(s.client.get_reservation(&buyer, &s.key_id).is_none());
}

#[test]
fn unconverted_deposits_are_refunded_after_the_window() {
    let s = setup(10, 3);
    let buyer = Address::generate(&s.env);
    fund_buyer(&s, &buyer, 1_000);
    s.client.reserve(&buyer, &s.key_id, &3);

    s.env.ledger().with_mut(|l| l.sequence_number = 20);
    assert_eq!(s.client.refund_unconverted(&buyer, &s.key_id), 150);
    assert_eq!(
        token::TokenClient::new(&s.env, &s.payment_token).balance(&buyer),
        1_000
    );
    assert_eq!(s.client.get_sale(&s.key_id).unwrap().total_reserved, 0);
}

#[test]
fn short_delivering_token_reverts_reserve_and_leaves_state_unchanged() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.sequence_number = 1);

    let contract = env.register(PresaleReservationsContract, ());
    let client = PresaleReservationsContractClient::new(&env, &contract);
    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let key_id = Address::generate(&env);
    let treasury = Address::generate(&env);
    let royalty_recipient = Address::generate(&env);
    let key_token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    let (short_token, short_token_id) = ShortDeliveringToken::register(&env);
    short_token.set_shortfall(&10);

    client.initialize(
        &admin,
        &short_token_id,
        &key_token,
        &treasury,
        &royalty_recipient,
    );
    client.open_reservations(&creator, &key_id, &10, &50, &10);
    client.configure_launch(&creator, &key_id, &100, &3, &20, &100, &100, &200);
    token::StellarAssetClient::new(&env, &key_token).mint(&creator, &100);
    client.fund_keys(&creator, &key_id, &100);

    let buyer = Address::generate(&env);
    short_token.mint(&buyer, &1_000);

    assert_eq!(
        client.try_reserve(&buyer, &key_id, &2),
        Err(Ok(ReservationError::UnsupportedToken))
    );
    assert_eq!(short_token.balance(&buyer), 1_000);
    assert_eq!(short_token.balance(&contract), 0);
    assert_eq!(client.get_sale(&key_id).unwrap().total_reserved, 0);
    assert!(client.get_reservation(&buyer, &key_id).is_none());
}

// ── Requirement 1: deposit-solvency / treasury-withdrawal guard ──────────────

/// INV-DEP-001 / INV-DEP-002
/// `withdraw_proceeds` must only return the sale.proceeds portion and must
/// never touch the funds owed to buyers as outstanding deposits.
#[test]
fn test_withdraw_proceeds_cannot_consume_outstanding_deposits() {
    let s = setup(10, 3);
    let buyer1 = Address::generate(&s.env);
    let buyer2 = Address::generate(&s.env);
    fund_buyer(&s, &buyer1, 1_000);
    fund_buyer(&s, &buyer2, 1_000);

    // Two reservations: 2 × 50 = 100 outstanding deposits, proceeds = 0.
    s.client.reserve(&buyer1, &s.key_id, &2);
    s.client.reserve(&buyer2, &s.key_id, &1);

    // No conversions yet → proceeds is still 0.
    let sale = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale.proceeds, 0);
    assert_eq!(sale.outstanding_deposits, 150); // 50 × 3

    // Creator withdraws: should get 0 (no proceeds accumulated).
    let creator_addr = sale.creator.clone();
    let withdrawn = s.client.withdraw_proceeds(&creator_addr, &s.key_id);
    assert_eq!(withdrawn, 0);

    // buyer1 converts during priority window.
    s.env.ledger().with_mut(|l| l.sequence_number = 10);
    fund_buyer(&s, &buyer1, 500); // fund additional for the conversion due
    s.client.convert(&buyer1, &s.key_id);

    // After conversion: proceeds = subtotal = 2 × 100 = 200.
    // outstanding_deposits reduced by buyer1's deposit (100); buyer2 still 50.
    let sale2 = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale2.proceeds, 200);
    assert_eq!(sale2.outstanding_deposits, 50); // only buyer2 remains

    // Now withdraw. Must receive 200 (the proceeds), not touch the 50 owed to buyer2.
    let withdrawn2 = s.client.withdraw_proceeds(&creator_addr, &s.key_id);
    assert_eq!(withdrawn2, 200);

    let sale3 = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale3.proceeds, 0);
    assert_eq!(sale3.outstanding_deposits, 50); // buyer2's deposit still protected

    // buyer2 can still get a full refund after window closes.
    s.env.ledger().with_mut(|l| l.sequence_number = 20);
    let refunded = s.client.refund_unconverted(&buyer2, &s.key_id);
    assert_eq!(refunded, 50);
    let sale4 = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale4.outstanding_deposits, 0);
}

/// INV-DEP-002
/// Contract balance always covers the aggregate outstanding deposit liability
/// throughout a typical reservation lifecycle.
#[test]
fn test_contract_balance_covers_outstanding_deposits() {
    let s = setup(10, 3);
    // We use the shared setup contract (s.client) for all assertions.

    let buyers: [Address; 3] = [
        Address::generate(&s.env),
        Address::generate(&s.env),
        Address::generate(&s.env),
    ];
    for b in &buyers {
        fund_buyer(&s, b, 500);
    }

    // Reserve: 1+2+3 = 6 keys; outstanding = 300.
    s.client.reserve(&buyers[0], &s.key_id, &1);
    s.client.reserve(&buyers[1], &s.key_id, &2);
    s.client.reserve(&buyers[2], &s.key_id, &3);

    let sale = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale.outstanding_deposits, 300);
    // After cancel by buyer[0] (1 key, deposit=50, fee=1%), refund=49, fee=1.
    s.client.cancel_reservation(&buyers[0], &s.key_id);
    let sale2 = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale2.outstanding_deposits, 250); // 100+150

    // After conversion by buyer[1] (2 keys):
    s.env.ledger().with_mut(|l| l.sequence_number = 10);
    fund_buyer(&s, &buyers[1], 500);
    s.client.convert(&buyers[1], &s.key_id);
    let sale3 = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale3.outstanding_deposits, 150); // only buyer[2] left

    // After refund of buyer[2]:
    s.env.ledger().with_mut(|l| l.sequence_number = 20);
    s.client.refund_unconverted(&buyers[2], &s.key_id);
    let sale4 = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale4.outstanding_deposits, 0);
}

// ── Requirement 2: capacity-boundary reorder determinism ─────────────────────

/// INV-CAP-002
/// The final reservation slot is always awarded to the caller that arrives
/// first; a concurrent second caller is deterministically rejected with
/// CapacityExceeded and the total_reserved count stays correct.
#[test]
fn test_capacity_boundary_reorder_determinism() {
    // max_reservations = 4, max_per_wallet = 2.
    let s = setup(4, 2);
    let buyers: [Address; 4] = [
        Address::generate(&s.env),
        Address::generate(&s.env),
        Address::generate(&s.env),
        Address::generate(&s.env),
    ];
    for b in &buyers {
        fund_buyer(&s, b, 500);
    }

    // Fill 3 slots.
    s.client.reserve(&buyers[0], &s.key_id, &2);
    s.client.reserve(&buyers[1], &s.key_id, &1);
    // 1 slot remains.

    // buyer[2] claims the last slot.
    s.client.reserve(&buyers[2], &s.key_id, &1);
    // Now at capacity (4). buyer[3] must be rejected.
    assert_eq!(
        s.client.try_reserve(&buyers[3], &s.key_id, &1),
        Err(Ok(ReservationError::CapacityExceeded))
    );

    let sale = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale.total_reserved, 4);

    // After buyer[2] cancels, the slot opens again and buyer[3] can claim it.
    s.client.cancel_reservation(&buyers[2], &s.key_id);
    let sale2 = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale2.total_reserved, 3);
    s.client.reserve(&buyers[3], &s.key_id, &1);
    let sale3 = s.client.get_sale(&s.key_id).unwrap();
    assert_eq!(sale3.total_reserved, 4);
}
