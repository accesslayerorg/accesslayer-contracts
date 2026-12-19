extern crate std;

use crate::{Error, SealedLaunchAuction, SealedLaunchAuctionClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Bytes, Env,
};

fn commitment(env: &Env, salt: &Bytes, price: i128, quantity: u32) -> Bytes {
    let mut payload = Bytes::new(env);
    payload.append(&Bytes::from_slice(env, &price.to_be_bytes()));
    payload.append(&Bytes::from_slice(env, &quantity.to_be_bytes()));
    payload
}

#[test]
fn auction_can_be_created_bid_revealed_and_settled() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SealedLaunchAuction, ());
    let client = SealedLaunchAuctionClient::new(&env, &id);
    let creator = Address::generate(&env);
    let bidder = Address::generate(&env);
    let key = Address::generate(&env);
    let salt = Bytes::from_slice(&env, b"salt");
    let bid = commitment(&env, &salt, 100, 2);

    let auction_id = client.create_sealed_auction(&creator, &key, &2, &10, &1, &2);
    client.bid(&bidder, &auction_id, &bid, &200);
    env.ledger().set_sequence_number(1);
    client.reveal(&bidder, &auction_id, &100, &2, &salt);
    env.ledger().set_sequence_number(3);
    assert_eq!(client.settle(&auction_id), 100);
    fn settlement_orders_revealed_bids_by_price_and_is_repeat_safe() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(SealedLaunchAuction, ());
        let client = SealedLaunchAuctionClient::new(&env, &contract_id);
        let creator = Address::generate(&env);
        let key_id = Address::generate(&env);
        let low_bidder = Address::generate(&env);
        let high_bidder = Address::generate(&env);
        let auction_id = client.create_sealed_auction(&creator, &key_id, &1, &10, &10, &10);

        client.bid(
            &low_bidder,
            &auction_id,
            &commitment(&env, b"low", 10, 1),
            &10,
        );
        client.bid(
            &high_bidder,
            &auction_id,
            &commitment(&env, b"high", 20, 1),
            &20,
        );
        env.ledger().set_sequence_number(10);
        client.reveal(
            &low_bidder,
            &auction_id,
            &10,
            &1,
            &Bytes::from_slice(&env, b"low"),
        );
        client.reveal(
            &high_bidder,
            &auction_id,
            &20,
            &1,
            &Bytes::from_slice(&env, b"high"),
        );

        env.ledger().set_sequence_number(20);
        assert_eq!(client.settle(&auction_id), 20);
        let auction = client.get_auction(&auction_id).unwrap();
        assert_eq!(auction.filled, 1);
        assert!(auction.settled);
        assert_eq!(
            client.try_settle(&auction_id),
            Err(Ok(Error::AlreadySettled))
        );
    }

    #[test]
    fn invalid_phase_and_commitment_are_rejected() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register(SealedLaunchAuction, ());
        let client = SealedLaunchAuctionClient::new(&env, &id);
        let creator = Address::generate(&env);
        let bidder = Address::generate(&env);
        let key = Address::generate(&env);
        let salt = Bytes::from_slice(&env, b"salt");
        let bid = commitment(&env, &salt, 100, 1);
        let auction_id = client.create_sealed_auction(&creator, &key, &1, &10, &1, &1);

        assert_eq!(
            client.try_bid(&bidder, &auction_id, &bid, &0),
            Err(Ok(Error::Phase))
        );
        client.bid(&bidder, &auction_id, &bid, &100);
        env.ledger().set_sequence_number(1);
        let wrong_salt = Bytes::from_slice(&env, b"wrong");
        assert_eq!(
            client.try_reveal(&bidder, &auction_id, &100, &1, &wrong_salt),
            Err(Ok(Error::InvalidCommitment))
        );
    }
    fn reveal_requires_valid_quantity_and_fully_funded_deposit() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(SealedLaunchAuction, ());
        let client = SealedLaunchAuctionClient::new(&env, &contract_id);
        let creator = Address::generate(&env);
        let key_id = Address::generate(&env);
        let bidder = Address::generate(&env);
        let salt = Bytes::from_slice(&env, b"secret");
        let auction_id = client.create_sealed_auction(&creator, &key_id, &2, &10, &10, &10);
        client.bid(
            &bidder,
            &auction_id,
            &commitment(&env, b"secret", 10, 2),
            &19,
        );
        env.ledger().set_sequence_number(10);

        assert_eq!(
            client.try_reveal(&bidder, &auction_id, &10, &2, &salt),
            Err(Ok(Error::InvalidBid))
        );
        assert_eq!(
            client.try_reveal(&bidder, &auction_id, &10, &0, &salt),
            Err(Ok(Error::InvalidBid))
        );
        assert_eq!(
            client.try_reveal(&Address::generate(&env), &auction_id, &10, &1, &salt),
            Err(Ok(Error::BidNotFound))
        );
    }

    #[test]
    fn bid_and_reveal_phase_boundaries_are_explicit() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(SealedLaunchAuction, ());
        let client = SealedLaunchAuctionClient::new(&env, &contract_id);
        let creator = Address::generate(&env);
        let key_id = Address::generate(&env);
        let bidder = Address::generate(&env);
        let auction_id = client.create_sealed_auction(&creator, &key_id, &1, &10, &10, &10);
        env.ledger().set_sequence_number(10);

        assert_eq!(
            client.try_bid(&bidder, &auction_id, &commitment(&env, b"x", 10, 1), &10),
            Err(Ok(Error::Phase))
        );
    }

    #[test]
    fn equal_price_bids_submitted_in_one_ledger_use_submission_order() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(SealedLaunchAuction, ());
        let client = SealedLaunchAuctionClient::new(&env, &contract_id);
        let creator = Address::generate(&env);
        let key_id = Address::generate(&env);
        let first = Address::generate(&env);
        let second = Address::generate(&env);
        let auction_id = client.create_sealed_auction(&creator, &key_id, &1, &10, &10, &10);

        client.bid(&first, &auction_id, &commitment(&env, b"first", 20, 1), &20);
        client.bid(
            &second,
            &auction_id,
            &commitment(&env, b"second", 20, 1),
            &20,
        );
        env.ledger().set_sequence_number(10);
        client.reveal(
            &first,
            &auction_id,
            &20,
            &1,
            &Bytes::from_slice(&env, b"first"),
        );
        client.reveal(
            &second,
            &auction_id,
            &20,
            &1,
            &Bytes::from_slice(&env, b"second"),
        );

        env.ledger().set_sequence_number(20);
        assert_eq!(client.settle(&auction_id), 20);
        assert_eq!(client.get_allocation(&auction_id, &first), 1);
        assert_eq!(client.get_allocation(&auction_id, &second), 0);
    }

    #[test]
    fn partial_winning_bid_sets_marginal_clearing_price_and_quantity() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(SealedLaunchAuction, ());
        let client = SealedLaunchAuctionClient::new(&env, &contract_id);
        let creator = Address::generate(&env);
        let key_id = Address::generate(&env);
        let high = Address::generate(&env);
        let marginal = Address::generate(&env);
        let auction_id = client.create_sealed_auction(&creator, &key_id, &2, &10, &10, &10);

        client.bid(&high, &auction_id, &commitment(&env, b"high", 30, 1), &30);
        client.bid(
            &marginal,
            &auction_id,
            &commitment(&env, b"marginal", 20, 2),
            &40,
        );
        env.ledger().set_sequence_number(10);
        client.reveal(
            &high,
            &auction_id,
            &30,
            &1,
            &Bytes::from_slice(&env, b"high"),
        );
        client.reveal(
            &marginal,
            &auction_id,
            &20,
            &2,
            &Bytes::from_slice(&env, b"marginal"),
        );

        env.ledger().set_sequence_number(20);
        assert_eq!(client.settle(&auction_id), 20);
        assert_eq!(client.get_allocation(&auction_id, &high), 1);
        assert_eq!(client.get_allocation(&auction_id, &marginal), 1);
    }
}
