//! Shared setup helpers for `key-spotlight` integration tests.
#![allow(dead_code)]

use key_spotlight::{KeySpotlightContract, KeySpotlightContractClient, SECS_PER_DAY};
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    token::{StellarAssetClient, TokenClient},
    Address, Env,
};

/// Stable future offset used when constructing bid start times.
/// Far enough ahead that `start_time > now` always holds at test setup.
pub const FUTURE_OFFSET_SECS: u64 = SECS_PER_DAY * 7; // one week out

/// Default bid amount.
pub const DEFAULT_BID: i128 = 1_000;

/// Default spotlight duration.
pub const DEFAULT_DURATION_DAYS: u32 = 7;

/// Default [`Env`] with mocked authorisation.
pub fn test_env_with_auths() -> Env {
    let env = Env::default();
    env.mock_all_auths();
    env
}

/// Register [`KeySpotlightContract`] and return a client and contract id.
pub fn register_key_spotlight(env: &Env) -> (KeySpotlightContractClient<'_>, Address) {
    let id = env.register(KeySpotlightContract, ());
    let client = KeySpotlightContractClient::new(env, &id);
    (client, id)
}

/// Bootstrap: register + set admin + set treasury.
/// Returns (client, id, admin, treasury).
pub fn setup_full(env: &Env) -> (KeySpotlightContractClient<'_>, Address, Address, Address) {
    let (client, id) = register_key_spotlight(env);
    let admin = Address::generate(env);
    let treasury = Address::generate(env);
    client.set_admin(&admin);
    client.set_treasury(&admin, &treasury);
    (client, id, admin, treasury)
}

/// Return `now + FUTURE_OFFSET_SECS` as the start_time for a bid.
pub fn future_start(env: &Env) -> u64 {
    env.ledger().timestamp() + FUTURE_OFFSET_SECS
}

/// Place a bid with default parameters and return the key_id used.
pub fn place_default_bid(env: &Env, client: &KeySpotlightContractClient<'_>) -> (Address, u64) {
    let creator = Address::generate(env);
    let key_id = Address::generate(env);
    let start = future_start(env);
    client.place_spotlight_bid(
        &key_id,
        &creator,
        &start,
        &DEFAULT_DURATION_DAYS,
        &DEFAULT_BID,
    );
    let slot_id = key_spotlight::day_floor(start);
    (key_id, slot_id)
}

/// Advance the ledger timestamp by `seconds`.
pub fn advance_time(env: &Env, seconds: u64) {
    let mut ledger = env.ledger().get();
    ledger.timestamp = ledger.timestamp.saturating_add(seconds);
    env.ledger().set(ledger);
}

/// Default epoch length used by epoch tests.
pub const EPOCH_DURATION_LEDGERS: u32 = 100;

/// Bootstrap an env with admin, treasury, configured spotlight token and epoch duration.
/// Returns `(client, contract_id, admin, token)`.
pub fn setup_epoch_env(env: &Env) -> (KeySpotlightContractClient<'_>, Address, Address, Address) {
    let (client, id, admin, _treasury) = setup_full(env);
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(env))
        .address();
    client.set_spotlight_token(&admin, &token);
    client.set_epoch_duration(&admin, &EPOCH_DURATION_LEDGERS);
    (client, id, admin, token)
}

/// Mint spotlight escrow tokens to `to`.
pub fn mint_tokens(env: &Env, token: &Address, to: &Address, amount: i128) {
    StellarAssetClient::new(env, token).mint(to, &amount);
}

/// Return the token balance of `who`.
pub fn token_balance(env: &Env, token: &Address, who: &Address) -> i128 {
    TokenClient::new(env, token).balance(who)
}

/// Set the current ledger sequence number.
pub fn set_ledger_sequence(env: &Env, sequence_number: u32) {
    let mut ledger = env.ledger().get();
    ledger.sequence_number = sequence_number;
    env.ledger().set(ledger);
}

/// Advance the ledger sequence number by `ledgers`.
pub fn advance_ledgers(env: &Env, ledgers: u32) {
    let mut ledger = env.ledger().get();
    ledger.sequence_number = ledger.sequence_number.saturating_add(ledgers);
    env.ledger().set(ledger);
}
