extern crate std;

use crate::{Error, SealedLaunchAuction, SealedLaunchAuctionClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Bytes, Env,
};

fn commitment(env: &Env, salt: &Bytes, price: i128, quantity: u32) -> Bytes {
    let mut payload = Bytes::new(env);
    payload.append(salt);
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
