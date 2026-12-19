#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, Vec};
const MAX_ITEMS: u32 = 15;
#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    TooManyItems = 1,
    InvalidAmount = 2,
    SlippageExceeded = 3,
    Overflow = 4,
    InvalidMarket = 5,
}
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    Buy = 0,
    Sell = 1,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SwapItem {
    pub key_id: Address,
    pub amount: i128,
    pub direction: Direction,
    pub max_slippage_bps: u32,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SwapResult {
    pub key_id: Address,
    pub input: i128,
    pub output: i128,
    pub fee: i128,
    pub price_impact_bps: u32,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeyMarket {
    pub buy_price: i128,
    pub sell_price: i128,
    pub liquidity: i128,
    pub fee_bps: u32,
}
use common::keys::batch_trade_contract::Key;
#[contract]
pub struct BatchTradeContract;

#[cfg(test)]
mod test;
fn quote(m: &KeyMarket, i: &SwapItem) -> Result<SwapResult, Error> {
    if i.amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    let p = match i.direction {
        Direction::Buy => m.buy_price,
        Direction::Sell => m.sell_price,
    };
    if p <= 0 {
        return Err(Error::InvalidAmount);
    }
    if m.fee_bps > 10_000 {
        return Err(Error::InvalidMarket);
    }
    let fee = i
        .amount
        .checked_mul(m.fee_bps as i128)
        .ok_or(Error::Overflow)?
        / 10_000;
    let out = i.amount.checked_mul(p).ok_or(Error::Overflow)? / 1_000_000;
    let impact = if m.liquidity <= 0 {
        10_000
    } else {
        i.amount
            .checked_mul(10_000)
            .ok_or(Error::Overflow)?
            .checked_div(m.liquidity)
            .ok_or(Error::InvalidMarket)?
            .min(10_000) as u32
    };
    Ok(SwapResult {
        key_id: i.key_id.clone(),
        input: i.amount,
        output: out.saturating_sub(fee),
        fee,
        price_impact_bps: impact,
    })
}
#[contractimpl]
impl BatchTradeContract {
    pub fn set_market(e: Env, key: Address, market: KeyMarket) {
        e.storage().persistent().set(&Key::Market(key), &market)
    }
    pub fn get_batch_quote(e: Env, items: Vec<SwapItem>) -> Result<Vec<SwapResult>, Error> {
        if items.len() > MAX_ITEMS {
            return Err(Error::TooManyItems);
        }
        let mut out = Vec::new(&e);
        for i in items.iter() {
            let m = e
                .storage()
                .persistent()
                .get(&Key::Market(i.key_id.clone()))
                .unwrap_or(KeyMarket {
                    buy_price: 1_000_000,
                    sell_price: 1_000_000,
                    liquidity: i128::MAX,
                    fee_bps: 0,
                });
            out.push_back(quote(&m, &i)?);
        }
        Ok(out)
    }
    pub fn batch_swap(
        e: Env,
        caller: Address,
        items: Vec<SwapItem>,
    ) -> Result<Vec<SwapResult>, Error> {
        caller.require_auth();
        let results = Self::get_batch_quote(e.clone(), items.clone())?;
        for (i, r) in items.iter().zip(results.iter()) {
            // INV-SLP-002: equality is accepted; only strictly-above rejects.
            if r.price_impact_bps > i.max_slippage_bps {
                return Err(Error::SlippageExceeded);
            }
        }
        e.events().publish(
            (soroban_sdk::symbol_short!("batch"), caller),
            results.clone(),
        );
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn default_market() -> KeyMarket {
        KeyMarket {
            buy_price: 1_000_000,
            sell_price: 1_000_000,
            liquidity: 100_000,
            fee_bps: 100,
        }
    }

    // INV-SLP-001: get_batch_quote and batch_swap produce identical impact values.
    #[test]
    fn quote_and_swap_agree_on_impact() {
        let e = Env::default();
        e.mock_all_auths();
        let contract = e.register(BatchTradeContract, ());
        let client = BatchTradeContractClient::new(&e, &contract);
        let m = default_market();
        let key = Address::generate(&e);
        client.set_market(&key, &m);

        let item = SwapItem {
            key_id: key.clone(),
            amount: 10_000,
            direction: Direction::Buy,
            max_slippage_bps: 10_000,
        };
        let mut items = soroban_sdk::Vec::new(&e);
        items.push_back(item.clone());

        let quote_results = client.get_batch_quote(&items);
        let caller = Address::generate(&e);
        let swap_results = client.batch_swap(&caller, &items);

        let qr = quote_results.get(0).unwrap();
        let sr = swap_results.get(0).unwrap();
        assert_eq!(qr.price_impact_bps, sr.price_impact_bps);
        // 10_000 * 10_000 / 100_000 = 1_000 bps
        assert_eq!(qr.price_impact_bps, 1_000);
    }

    // INV-SLP-002: boundary inclusive — impact == max_slippage_bps is accepted.
    #[test]
    fn slippage_boundary_inclusive_acceptance() {
        let e = Env::default();
        e.mock_all_auths();
        let contract = e.register(BatchTradeContract, ());
        let client = BatchTradeContractClient::new(&e, &contract);
        let m = default_market(); // liquidity = 100_000
        let key = Address::generate(&e);
        client.set_market(&key, &m);
        let caller = Address::generate(&e);

        // amount=10_000, liquidity=100_000 → impact = 1_000 bps
        let at_boundary = SwapItem {
            key_id: key.clone(),
            amount: 10_000,
            direction: Direction::Buy,
            max_slippage_bps: 1_000,
        };
        let mut items = soroban_sdk::Vec::new(&e);
        items.push_back(at_boundary);
        // Exactly at boundary: must succeed.
        assert!(client.try_batch_swap(&caller, &items).is_ok());

        // One bps tighter: must fail.
        let over_boundary = SwapItem {
            key_id: key.clone(),
            amount: 10_000,
            direction: Direction::Buy,
            max_slippage_bps: 999,
        };
        let mut items2 = soroban_sdk::Vec::new(&e);
        items2.push_back(over_boundary);
        assert_eq!(
            client.try_batch_swap(&caller, &items2),
            Err(Ok(Error::SlippageExceeded))
        );
    }

    // Large amount triggers Overflow (checked multiply guard).
    #[test]
    fn overflow_guard_on_large_amount() {
        let e = Env::default();
        e.mock_all_auths();
        let contract = e.register(BatchTradeContract, ());
        let client = BatchTradeContractClient::new(&e, &contract);
        let m = KeyMarket {
            buy_price: 1_000_000,
            sell_price: 1_000_000,
            liquidity: 1,
            fee_bps: 0,
        };
        let key = Address::generate(&e);
        client.set_market(&key, &m);
        let item = SwapItem {
            key_id: key.clone(),
            amount: i128::MAX,
            direction: Direction::Buy,
            max_slippage_bps: 10_000,
        };
        let mut items = soroban_sdk::Vec::new(&e);
        items.push_back(item);
        // Should return Overflow, not panic.
        assert_eq!(client.try_get_batch_quote(&items), Err(Ok(Error::Overflow)));
    }
}
