//! Tests for ledger-based spotlight epoch settlement (`settle_epoch`).

mod contract_test_env;

use contract_test_env::{
    advance_ledgers, mint_tokens, set_ledger_sequence, setup_epoch_env, setup_full,
    test_env_with_auths, token_balance, EPOCH_DURATION_LEDGERS,
};
use key_spotlight::{ContractError, DEFAULT_EPOCH_DURATION_LEDGERS};
use soroban_sdk::{contract, contractimpl, contracttype, testutils::Address as _, Address, Env};

// ── Failing token used for atomic rollback tests ──────────────────────────────

#[contracttype]
#[derive(Clone)]
enum FailingTokenKey {
    Balance(Address),
    FailAddress,
    FailEnabled,
}

/// Minimal SEP-41-shaped token that can be configured to panic on transfers to
/// one recipient so settlement rollback can be exercised.
#[contract]
pub struct FailingToken;

#[contractimpl]
impl FailingToken {
    pub fn mint(env: Env, to: Address, amount: i128) {
        let key = FailingTokenKey::Balance(to);
        let current: i128 = env.storage().instance().get(&key).unwrap_or(0);
        env.storage().instance().set(&key, &(current + amount));
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        let enabled: bool = env
            .storage()
            .instance()
            .get(&FailingTokenKey::FailEnabled)
            .unwrap_or(false);
        if enabled {
            if let Some(fail_to) = env
                .storage()
                .instance()
                .get::<_, Address>(&FailingTokenKey::FailAddress)
            {
                if fail_to == to {
                    panic!("forced transfer failure");
                }
            }
        }
        let from_key = FailingTokenKey::Balance(from);
        let to_key = FailingTokenKey::Balance(to);
        let from_balance: i128 = env.storage().instance().get(&from_key).unwrap_or(0);
        if from_balance < amount {
            panic!("insufficient balance");
        }
        env.storage()
            .instance()
            .set(&from_key, &(from_balance - amount));
        let to_balance: i128 = env.storage().instance().get(&to_key).unwrap_or(0);
        env.storage()
            .instance()
            .set(&to_key, &(to_balance + amount));
    }

    pub fn balance(env: Env, who: Address) -> i128 {
        env.storage()
            .instance()
            .get(&FailingTokenKey::Balance(who))
            .unwrap_or(0)
    }

    pub fn set_fail_to(env: Env, to: Address) {
        env.storage()
            .instance()
            .set(&FailingTokenKey::FailAddress, &to);
        env.storage()
            .instance()
            .set(&FailingTokenKey::FailEnabled, &true);
    }

    pub fn clear_failures(env: Env) {
        env.storage()
            .instance()
            .set(&FailingTokenKey::FailEnabled, &false);
    }
}

fn start_key_epoch(
    client: &key_spotlight::KeySpotlightContractClient,
    env: &Env,
) -> (Address, u32) {
    let key_id = Address::generate(env);
    let epoch = client.start_epoch(&key_id);
    (key_id, epoch.epoch_end_ledger)
}

// ── Happy path / winner selection ─────────────────────────────────────────────

#[test]
fn test_settle_epoch_selects_highest_bid_and_credits_earnings() {
    let env = test_env_with_auths();
    let (client, contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, epoch_end) = start_key_epoch(&client, &env);

    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let carol = Address::generate(&env);
    mint_tokens(&env, &token, &alice, 1_000);
    mint_tokens(&env, &token, &bob, 2_000);
    mint_tokens(&env, &token, &carol, 3_000);

    client.place_epoch_bid(&key_id, &alice, &100);
    client.place_epoch_bid(&key_id, &bob, &500);
    client.place_epoch_bid(&key_id, &carol, &300);

    assert_eq!(token_balance(&env, &token, &contract_id), 900);
    set_ledger_sequence(&env, epoch_end);
    let assignment = client.settle_epoch(&key_id);

    // Highest bid (500) wins.
    assert_eq!(assignment.winner_wallet, bob);
    assert_eq!(assignment.key_id, key_id);
    assert_eq!(assignment.epoch_id, 1);
    assert_eq!(
        assignment.next_epoch_expiry_ledger,
        epoch_end + EPOCH_DURATION_LEDGERS
    );

    // Creator earnings equal the exact winning bid.
    assert_eq!(client.get_creator_earnings(&key_id), 500);
    assert_eq!(token_balance(&env, &token, &key_id), 500);

    // Losing bidders are refunded their exact bids.
    assert_eq!(token_balance(&env, &token, &alice), 1_000);
    assert_eq!(token_balance(&env, &token, &carol), 3_000);

    // Winning bidder is not refunded; only the winning bid was spent.
    assert_eq!(token_balance(&env, &token, &bob), 1_500);

    // Escrow is fully drained.
    assert_eq!(token_balance(&env, &token, &contract_id), 0);
}

#[test]
fn test_highest_bid_wins_regardless_of_placement_order() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, epoch_end) = start_key_epoch(&client, &env);

    let high = Address::generate(&env);
    let low = Address::generate(&env);
    let mid = Address::generate(&env);
    for bidder in [&high, &low, &mid] {
        mint_tokens(&env, &token, bidder, 1_000);
    }

    client.place_epoch_bid(&key_id, &high, &900);
    client.place_epoch_bid(&key_id, &low, &100);
    client.place_epoch_bid(&key_id, &mid, &500);

    set_ledger_sequence(&env, epoch_end);
    let assignment = client.settle_epoch(&key_id);
    assert_eq!(assignment.winner_wallet, high);
    assert_eq!(client.get_creator_earnings(&key_id), 900);
    assert_eq!(token_balance(&env, &token, &low), 1_000);
    assert_eq!(token_balance(&env, &token, &mid), 1_000);
    assert_eq!(token_balance(&env, &token, &high), 100);
}

#[test]
fn test_equal_bids_are_broken_by_earliest_ledger_sequence() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, token) = setup_epoch_env(&env);
    let key_id = Address::generate(&env);
    set_ledger_sequence(&env, 500);
    let epoch = client.start_epoch(&key_id);

    let early = Address::generate(&env);
    let late = Address::generate(&env);
    mint_tokens(&env, &token, &early, 1_000);
    mint_tokens(&env, &token, &late, 1_000);

    set_ledger_sequence(&env, 501);
    client.place_epoch_bid(&key_id, &early, &500);
    set_ledger_sequence(&env, 502);
    client.place_epoch_bid(&key_id, &late, &500);

    set_ledger_sequence(&env, epoch.epoch_end_ledger);
    let assignment = client.settle_epoch(&key_id);

    assert_eq!(assignment.winner_wallet, early);
    assert_eq!(client.get_creator_earnings(&key_id), 500);
    // The later equal bid is a losing bid and is refunded.
    assert_eq!(token_balance(&env, &token, &early), 500);
    assert_eq!(token_balance(&env, &token, &late), 1_000);
}

#[test]
fn test_spotlight_assignment_views_are_written() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, epoch_end) = start_key_epoch(&client, &env);

    let bidder = Address::generate(&env);
    mint_tokens(&env, &token, &bidder, 1_000);
    client.place_epoch_bid(&key_id, &bidder, &250);

    set_ledger_sequence(&env, epoch_end);
    let assignment = client.settle_epoch(&key_id);

    assert_eq!(
        client.get_spotlight_assignment(&key_id).unwrap(),
        assignment
    );
    assert_eq!(
        client.get_epoch_assignment(&key_id, &1).unwrap(),
        assignment
    );
    assert_eq!(assignment.winner_wallet, bidder);
    assert_eq!(assignment.epoch_id, 1);
    assert_eq!(
        assignment.next_epoch_expiry_ledger,
        epoch_end + EPOCH_DURATION_LEDGERS
    );
}

#[test]
fn test_next_epoch_expiry_uses_configured_epoch_duration() {
    let env = test_env_with_auths();
    let (client, _contract_id, admin, token) = setup_epoch_env(&env);
    client.set_epoch_duration(&admin, &37);
    assert_eq!(client.get_epoch_duration(), 37);

    let key_id = Address::generate(&env);
    let epoch = client.start_epoch(&key_id);
    assert_eq!(epoch.epoch_end_ledger, epoch.start_ledger + 37);

    let bidder = Address::generate(&env);
    mint_tokens(&env, &token, &bidder, 100);
    client.place_epoch_bid(&key_id, &bidder, &100);

    set_ledger_sequence(&env, epoch.epoch_end_ledger);
    let assignment = client.settle_epoch(&key_id);
    assert_eq!(
        assignment.next_epoch_expiry_ledger,
        epoch.epoch_end_ledger + 37
    );
}

#[test]
fn test_default_epoch_duration_is_used_when_not_configured() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, _token) = setup_full(&env);
    assert_eq!(client.get_epoch_duration(), DEFAULT_EPOCH_DURATION_LEDGERS);
}

// ── Timing and authorization ──────────────────────────────────────────────────

#[test]
fn test_settle_before_epoch_end_reverts() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, epoch_end) = start_key_epoch(&client, &env);

    let bidder = Address::generate(&env);
    mint_tokens(&env, &token, &bidder, 100);
    client.place_epoch_bid(&key_id, &bidder, &100);

    set_ledger_sequence(&env, epoch_end - 1);
    let result = client.try_settle_epoch(&key_id);
    assert_eq!(result, Err(Ok(ContractError::EpochNotEnded)));

    // Nothing was settled or credited.
    assert_eq!(client.get_creator_earnings(&key_id), 0);
    assert!(client.get_spotlight_assignment(&key_id).is_none());
    assert!(!client.get_current_epoch(&key_id).unwrap().settled);
}

#[test]
fn test_settle_at_exact_epoch_end_succeeds() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, epoch_end) = start_key_epoch(&client, &env);

    let bidder = Address::generate(&env);
    mint_tokens(&env, &token, &bidder, 100);
    client.place_epoch_bid(&key_id, &bidder, &100);

    set_ledger_sequence(&env, epoch_end);
    let assignment = client.settle_epoch(&key_id);
    assert_eq!(assignment.winner_wallet, bidder);
}

#[test]
fn test_unauthorized_caller_cannot_settle_epoch() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, epoch_end) = start_key_epoch(&client, &env);

    let bidder = Address::generate(&env);
    mint_tokens(&env, &token, &bidder, 100);
    client.place_epoch_bid(&key_id, &bidder, &100);
    set_ledger_sequence(&env, epoch_end);

    // No auth entries: the stored admin did not authorize the call.
    env.mock_auths(&[]);
    let result = client.try_settle_epoch(&key_id);
    assert!(result.is_err(), "settlement without admin auth must fail");

    // State is unchanged after the failed authorization.
    assert_eq!(client.get_creator_earnings(&key_id), 0);
    assert!(client.get_spotlight_assignment(&key_id).is_none());
    assert!(!client.get_current_epoch(&key_id).unwrap().settled);
}

#[test]
fn test_bid_after_epoch_end_is_rejected() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, epoch_end) = start_key_epoch(&client, &env);

    let bidder = Address::generate(&env);
    mint_tokens(&env, &token, &bidder, 100);
    set_ledger_sequence(&env, epoch_end);
    let result = client.try_place_epoch_bid(&key_id, &bidder, &100);
    assert_eq!(result, Err(Ok(ContractError::EpochEnded)));
}

// ── Empty, invalid, cancelled, duplicate ──────────────────────────────────────

#[test]
fn test_settle_empty_epoch_returns_no_active_spotlight() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, _token) = setup_epoch_env(&env);
    let (key_id, epoch_end) = start_key_epoch(&client, &env);

    set_ledger_sequence(&env, epoch_end);
    let result = client.try_settle_epoch(&key_id);
    assert_eq!(result, Err(Ok(ContractError::NoActiveSpotlight)));

    assert_eq!(client.get_creator_earnings(&key_id), 0);
    assert!(client.get_spotlight_assignment(&key_id).is_none());
    assert!(!client.get_current_epoch(&key_id).unwrap().settled);
}

#[test]
fn test_zero_bid_is_rejected_as_invalid() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, _epoch_end) = start_key_epoch(&client, &env);

    let bidder = Address::generate(&env);
    mint_tokens(&env, &token, &bidder, 100);
    let result = client.try_place_epoch_bid(&key_id, &bidder, &0);
    assert_eq!(result, Err(Ok(ContractError::BidTooLow)));
}

#[test]
fn test_cancelled_bid_cannot_win_and_is_not_refunded_twice() {
    let env = test_env_with_auths();
    let (client, contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, epoch_end) = start_key_epoch(&client, &env);

    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let carol = Address::generate(&env);
    mint_tokens(&env, &token, &alice, 1_000);
    mint_tokens(&env, &token, &bob, 1_000);
    mint_tokens(&env, &token, &carol, 1_000);

    let _alice_bid = client.place_epoch_bid(&key_id, &alice, &100);
    client.place_epoch_bid(&key_id, &bob, &200);
    let carol_bid = client.place_epoch_bid(&key_id, &carol, &300);

    // Carol's highest bid is cancelled before the epoch ends.
    client.cancel_epoch_bid(&key_id, &1, &carol_bid.bid_id);
    assert_eq!(token_balance(&env, &token, &carol), 1_000);
    assert_eq!(token_balance(&env, &token, &contract_id), 300);

    set_ledger_sequence(&env, epoch_end);
    let assignment = client.settle_epoch(&key_id);

    // Bob wins because Carol's ineligible bid is excluded.
    assert_eq!(assignment.winner_wallet, bob);
    assert_eq!(client.get_creator_earnings(&key_id), 200);

    // Losing valid Alice is refunded once; cancelled Carol is not refunded again.
    assert_eq!(token_balance(&env, &token, &alice), 1_000);
    assert_eq!(token_balance(&env, &token, &carol), 1_000);
    assert_eq!(token_balance(&env, &token, &contract_id), 0);

    let bids = client.get_epoch_bids(&key_id, &1);
    assert!(bids.get(2).unwrap().cancelled);
    assert!(bids.get(2).unwrap().refunded);
}

#[test]
fn test_cancelling_bid_twice_reverts() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, _epoch_end) = start_key_epoch(&client, &env);

    let bidder = Address::generate(&env);
    mint_tokens(&env, &token, &bidder, 100);
    let bid = client.place_epoch_bid(&key_id, &bidder, &100);

    client.cancel_epoch_bid(&key_id, &1, &bid.bid_id);
    let result = client.try_cancel_epoch_bid(&key_id, &1, &bid.bid_id);
    assert_eq!(result, Err(Ok(ContractError::BidAlreadyClosed)));
    assert_eq!(token_balance(&env, &token, &bidder), 100);
}

#[test]
fn test_settle_epoch_cannot_credit_or_refund_twice() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, token) = setup_epoch_env(&env);
    let (key_id, epoch_end) = start_key_epoch(&client, &env);

    let winner = Address::generate(&env);
    let loser = Address::generate(&env);
    mint_tokens(&env, &token, &winner, 1_000);
    mint_tokens(&env, &token, &loser, 1_000);

    client.place_epoch_bid(&key_id, &winner, &400);
    client.place_epoch_bid(&key_id, &loser, &200);

    set_ledger_sequence(&env, epoch_end);
    client.settle_epoch(&key_id);

    let earnings_after_first = client.get_creator_earnings(&key_id);
    let winner_balance = token_balance(&env, &token, &winner);
    let loser_balance = token_balance(&env, &token, &loser);
    let creator_balance = token_balance(&env, &token, &key_id);

    let result = client.try_settle_epoch(&key_id);
    assert_eq!(result, Err(Ok(ContractError::EpochAlreadySettled)));

    assert_eq!(client.get_creator_earnings(&key_id), earnings_after_first);
    assert_eq!(token_balance(&env, &token, &winner), winner_balance);
    assert_eq!(token_balance(&env, &token, &loser), loser_balance);
    assert_eq!(token_balance(&env, &token, &key_id), creator_balance);
}

// ── Atomicity ─────────────────────────────────────────────────────────────────

#[test]
fn test_failed_refund_rolls_back_entire_settlement() {
    let env = test_env_with_auths();
    let (client, contract_id, admin, _treasury) = contract_test_env::setup_full(&env);

    let token_id = env.register(FailingToken, ());
    let token = FailingTokenClient::new(&env, &token_id);
    client.set_spotlight_token(&admin, &token_id);
    client.set_epoch_duration(&admin, &EPOCH_DURATION_LEDGERS);

    let key_id = Address::generate(&env);
    let epoch = client.start_epoch(&key_id);

    let winner = Address::generate(&env);
    let failing_loser = Address::generate(&env);
    let other_loser = Address::generate(&env);
    token.mint(&winner, &1_000);
    token.mint(&failing_loser, &1_000);
    token.mint(&other_loser, &1_000);

    client.place_epoch_bid(&key_id, &winner, &500);
    client.place_epoch_bid(&key_id, &failing_loser, &300);
    client.place_epoch_bid(&key_id, &other_loser, &100);

    // Force the refund transfer to failing_loser to panic.
    token.set_fail_to(&failing_loser);
    set_ledger_sequence(&env, epoch.epoch_end_ledger);

    let result = client.try_settle_epoch(&key_id);
    assert!(result.is_err(), "settlement must fail when a refund fails");

    // Everything rolled back: epoch, earnings, assignment, bid flags, balances.
    let epoch_after = client.get_current_epoch(&key_id).unwrap();
    assert!(!epoch_after.settled);
    assert_eq!(client.get_creator_earnings(&key_id), 0);
    assert!(client.get_spotlight_assignment(&key_id).is_none());
    assert!(client.get_epoch_assignment(&key_id, &1).is_none());
    for bid in client.get_epoch_bids(&key_id, &1).iter() {
        assert!(!bid.refunded);
        assert!(!bid.cancelled);
    }
    assert_eq!(token.balance(&winner), 500);
    assert_eq!(token.balance(&failing_loser), 700);
    assert_eq!(token.balance(&other_loser), 900);
    assert_eq!(token.balance(&key_id), 0);
    assert_eq!(token.balance(&contract_id), 900);

    // Once the token failure is removed, a retry settles normally and pays once.
    token.clear_failures();
    let assignment = client.settle_epoch(&key_id);
    assert_eq!(assignment.winner_wallet, winner);
    assert_eq!(client.get_creator_earnings(&key_id), 500);
    assert_eq!(token.balance(&winner), 500);
    assert_eq!(token.balance(&failing_loser), 1_000);
    assert_eq!(token.balance(&other_loser), 1_000);
    assert_eq!(token.balance(&key_id), 500);
    assert_eq!(token.balance(&contract_id), 0);
}

// ── Isolation between keys and epochs ─────────────────────────────────────────

#[test]
fn test_multiple_keys_and_epochs_do_not_interfere() {
    let env = test_env_with_auths();
    let (client, contract_id, _admin, token) = setup_epoch_env(&env);

    let key_a = Address::generate(&env);
    let key_b = Address::generate(&env);
    let epoch_a1 = client.start_epoch(&key_a);
    let epoch_b1 = client.start_epoch(&key_b);
    assert_eq!(epoch_a1.epoch_id, 1);
    assert_eq!(epoch_b1.epoch_id, 1);

    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let carol = Address::generate(&env);
    mint_tokens(&env, &token, &alice, 2_000);
    mint_tokens(&env, &token, &bob, 2_000);
    mint_tokens(&env, &token, &carol, 2_000);

    client.place_epoch_bid(&key_a, &alice, &100);
    client.place_epoch_bid(&key_a, &bob, &200);
    client.place_epoch_bid(&key_b, &carol, &900);

    set_ledger_sequence(&env, epoch_a1.epoch_end_ledger);
    let assignment_a1 = client.settle_epoch(&key_a);

    // Only key A settled; key B is still open and untouched.
    assert_eq!(assignment_a1.winner_wallet, bob);
    assert_eq!(client.get_creator_earnings(&key_a), 200);
    assert_eq!(client.get_creator_earnings(&key_b), 0);
    assert!(client.get_spotlight_assignment(&key_b).is_none());
    assert!(!client.get_current_epoch(&key_b).unwrap().settled);
    assert_eq!(token_balance(&env, &token, &contract_id), 900); // key B escrow only

    // Settling key B uses its own winner and escrow.
    let assignment_b1 = client.settle_epoch(&key_b);
    assert_eq!(assignment_b1.winner_wallet, carol);
    assert_eq!(client.get_creator_earnings(&key_b), 900);
    assert_eq!(token_balance(&env, &token, &contract_id), 0);
    assert_eq!(token_balance(&env, &token, &carol), 1_100);

    // Open a second epoch for key A. Its end ledger continues from epoch 1.
    let epoch_a2 = client.start_epoch(&key_a);
    assert_eq!(epoch_a2.epoch_id, 2);
    assert_eq!(epoch_a2.start_ledger, epoch_a1.epoch_end_ledger);
    assert_eq!(
        epoch_a2.epoch_end_ledger,
        epoch_a1.epoch_end_ledger + EPOCH_DURATION_LEDGERS
    );

    client.place_epoch_bid(&key_a, &alice, &700);
    advance_ledgers(&env, EPOCH_DURATION_LEDGERS);
    let assignment_a2 = client.settle_epoch(&key_a);

    assert_eq!(assignment_a2.epoch_id, 2);
    assert_eq!(assignment_a2.winner_wallet, alice);
    // Earnings accumulate across epochs, and prior epoch assignment is preserved.
    assert_eq!(client.get_creator_earnings(&key_a), 900);
    assert_eq!(
        client.get_epoch_assignment(&key_a, &1).unwrap(),
        assignment_a1
    );
    assert_eq!(
        client.get_spotlight_assignment(&key_a).unwrap(),
        assignment_a2
    );
    assert_eq!(
        client.get_spotlight_assignment(&key_b).unwrap(),
        assignment_b1
    );
}

#[test]
fn test_start_epoch_while_active_reverts() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, _token) = setup_epoch_env(&env);
    let key_id = Address::generate(&env);
    client.start_epoch(&key_id);
    let result = client.try_start_epoch(&key_id);
    assert_eq!(result, Err(Ok(ContractError::EpochAlreadyActive)));
}
