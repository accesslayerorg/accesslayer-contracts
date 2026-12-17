extern crate std;

use crate::{BatchTradeContract, BatchTradeContractClient, Direction, Error, KeyMarket, SwapItem};
use soroban_sdk::{testutils::Address as _, Address, Env};

fn item(env: &Env, key_id: Address, amount: i128, max_slippage_bps: u32) -> SwapItem {
    SwapItem {
        key_id,
        amount,
        direction: Direction::Buy,
        max_slippage_bps,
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
}
