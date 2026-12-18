extern crate std;

use crate::{BatchTradeContract, BatchTradeContractClient, Direction, Error, KeyMarket, SwapItem};
use soroban_sdk::{testutils::Address as _, Address, Env};

fn item(env: &Env, key_id: Address, amount: i128, max_slippage_bps: u32) -> SwapItem {
    SwapItem {
        key_id,
        amount,
        direction: Direction::Buy,
        max_slippage_bps,
use crate::{BatchTradeContract, BatchTradeContractClient, Direction, Error, KeyMarket, SwapItem};
use soroban_sdk::{
    testutils::{Address as _, Events},
    Address, Env, Vec,
};

fn item(_env: &Env, key_id: &Address, amount: i128, slippage: u32) -> SwapItem {
    SwapItem {
        key_id: key_id.clone(),
        amount,
        direction: Direction::Buy,
        max_slippage_bps: slippage,
    }
}

#[test]
fn quotes_match_batch_execution_and_market_overrides() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(BatchTradeContract, ());
    let client = BatchTradeContractClient::new(&env, &id);
    let caller = Address::generate(&env);
    let key = Address::generate(&env);
    client.set_market(
        &key,
        &KeyMarket {
            buy_price: 2_000_000,
            sell_price: 1_000_000,
            liquidity: 1_000_000,
            fee_bps: 100,
        },
    );
    let items = soroban_sdk::vec![&env, item(&env, key.clone(), 100_000, 1_000)];
    let quote = client.get_batch_quote(&items).get(0).unwrap();
    assert_eq!(quote.output, 199_000);
    assert_eq!(client.batch_swap(&caller, &items).get(0).unwrap(), quote);
}

#[test]
fn invalid_amounts_and_slippage_are_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(BatchTradeContract, ());
    let client = BatchTradeContractClient::new(&env, &id);
    let key = Address::generate(&env);
    client.set_market(
        &key,
        &KeyMarket {
            buy_price: 1_000_000,
            sell_price: 1_000_000,
            liquidity: 1_000,
            fee_bps: 0,
        },
    );
    let zero = soroban_sdk::vec![&env, item(&env, key.clone(), 0, 10_000)];
    assert_eq!(
        client.try_get_batch_quote(&zero),
        Err(Ok(Error::InvalidAmount))
    );
    let too_slippy = soroban_sdk::vec![&env, item(&env, key, 100_000, 0)];
    assert_eq!(
        client.try_batch_swap(&Address::generate(&env), &too_slippy),
        Err(Ok(Error::SlippageExceeded))
    );
fn batch_swap_quotes_duplicate_legs_without_partial_execution() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(BatchTradeContract, ());
    let client = BatchTradeContractClient::new(&env, &contract_id);
    let key_id = Address::generate(&env);
    let caller = Address::generate(&env);
    client.set_market(
        &key_id,
        &KeyMarket {
            buy_price: 2_000_000,
            sell_price: 1_000_000,
            liquidity: 100_000,
            fee_bps: 100,
        },
    );

    let legs = Vec::from_array(
        &env,
        [
            item(&env, &key_id, 1_000, 100),
            item(&env, &key_id, 1_000, 100),
        ],
    );
    let results = client.batch_swap(&caller, &legs);
    assert_eq!(results.len(), 2);
    assert_eq!(results.get(0).unwrap().output, 1_990);
    assert_eq!(results.get(0).unwrap(), results.get(1).unwrap());
    assert_eq!(env.events().all().len(), 1);
}

#[test]
fn failed_later_quote_leaves_no_batch_event_or_contract_state() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(BatchTradeContract, ());
    let client = BatchTradeContractClient::new(&env, &contract_id);
    let first = Address::generate(&env);
    let second = Address::generate(&env);
    let caller = Address::generate(&env);
    for key in [&first, &second] {
        client.set_market(
            key,
            &KeyMarket {
                buy_price: 1_000_000,
                sell_price: 1_000_000,
                liquidity: 100_000,
                fee_bps: 0,
            },
        );
    }
    let existing_events = env.events().all().len();
    let legs = Vec::from_array(
        &env,
        [item(&env, &first, 1, 10_000), item(&env, &second, 100, 0)],
    );

    assert_eq!(
        client.try_batch_swap(&caller, &legs),
        Err(Ok(Error::SlippageExceeded))
    );
    assert_eq!(env.events().all().len(), existing_events);
    assert_eq!(client.get_batch_quote(&legs).len(), 2);
}

#[test]
fn batch_quote_enforces_maximum_leg_count_and_checked_impact_math() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(BatchTradeContract, ());
    let client = BatchTradeContractClient::new(&env, &contract_id);
    let key_id = Address::generate(&env);
    let mut legs = Vec::new(&env);
    for _ in 0..16 {
        legs.push_back(item(&env, &key_id, 1, 10_000));
    }
    assert_eq!(
        client.try_get_batch_quote(&legs),
        Err(Ok(Error::TooManyItems))
    );

    client.set_market(
        &key_id,
        &KeyMarket {
            buy_price: 1_000_000,
            sell_price: 1_000_000,
            liquidity: 1,
            fee_bps: 0,
        },
    );
    let huge = Vec::from_array(&env, [item(&env, &key_id, i128::MAX, 10_000)]);
    assert_eq!(client.try_get_batch_quote(&huge), Err(Ok(Error::Overflow)));
}

#[test]
fn batch_swap_requires_caller_authorization() {
    let env = Env::default();
    let contract_id = env.register(BatchTradeContract, ());
    let client = BatchTradeContractClient::new(&env, &contract_id);
    let caller = Address::generate(&env);

    assert!(client.try_batch_swap(&caller, &Vec::new(&env)).is_err());
    assert!(env.events().all().is_empty());
}

#[test]
fn maximum_supported_batch_size_is_quoteable() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(BatchTradeContract, ());
    let client = BatchTradeContractClient::new(&env, &contract_id);
    let key_id = Address::generate(&env);
    let caller = Address::generate(&env);
    let mut legs = Vec::new(&env);
    for _ in 0..15 {
        legs.push_back(item(&env, &key_id, 1, 10_000));
    }

    assert_eq!(client.batch_swap(&caller, &legs).len(), 15);
    assert_eq!(env.events().all().len(), 1);
}
