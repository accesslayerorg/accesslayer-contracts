#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, BytesN, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    Unauthorized = 1,
    InvalidAmount = 2,
    CapExceeded = 3,
    NoTrigger = 4,
    Expired = 5,
    AlreadyClaimed = 6,
    ReserveViolation = 7,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cover {
    pub id: u64,
    pub holder: Address,
    pub key_id: Address,
    pub amount: i128,
    pub premium: i128,
    pub expiry: u32,
    pub claimed: bool,
}
use common::keys::holder_insurance_pool::Key;
const RESERVE_BPS: u32 = 2_000;
#[contract]
pub struct HolderInsurancePool;
#[contractimpl]
impl HolderInsurancePool {
    pub fn initialize(e: Env, admin: Address) -> Result<(), Error> {
        if e.storage().instance().has(&Key::Admin) {
            return Err(Error::Unauthorized);
        }
        admin.require_auth();
        e.storage().instance().set(&Key::Admin, &admin);
        e.storage().persistent().set(&Key::Pool, &0i128);
        e.storage().persistent().set(&Key::NextId, &0u64);
        e.events()
            .publish((soroban_sdk::symbol_short!("init"), admin), ());
        Ok(())
    }
    pub fn fund(e: Env, from: Address, amount: i128) -> Result<(), Error> {
        from.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let p = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::Pool)
            .unwrap_or(0)
            .checked_add(amount)
            .ok_or(Error::InvalidAmount)?;
        e.storage().persistent().set(&Key::Pool, &p);
        e.events()
            .publish((soroban_sdk::symbol_short!("fund"), from), (amount, p));
        Ok(())
    }
    pub fn buy_cover(
        e: Env,
        holder: Address,
        key_id: Address,
        amount: i128,
        duration: u32,
        premium_rate_bps: u32,
        max_cover_ratio_bps: u32,
    ) -> Result<u64, Error> {
        holder.require_auth();
        if amount <= 0 || duration == 0 {
            return Err(Error::InvalidAmount);
        }
        let pool = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::Pool)
            .unwrap_or(0);
        let total = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::KeyTotal(key_id.clone()))
            .unwrap_or(0);
        if total.checked_add(amount).ok_or(Error::InvalidAmount)?
            > pool.saturating_mul(max_cover_ratio_bps as i128) / 10_000
        {
            return Err(Error::CapExceeded);
        }
        let premium = amount
            .checked_mul(premium_rate_bps as i128)
            .ok_or(Error::InvalidAmount)?
            / 10_000;
        let id = e
            .storage()
            .persistent()
            .get::<Key, u64>(&Key::NextId)
            .unwrap_or(0)
            + 1;
        e.storage().persistent().set(&Key::NextId, &id);
        e.storage()
            .persistent()
            .set(&Key::KeyTotal(key_id.clone()), &(total + amount));
        let expiry = e.ledger().sequence().saturating_add(duration);
        e.storage().persistent().set(
            &Key::Cover(id),
            &Cover {
                id,
                holder: holder.clone(),
                key_id: key_id.clone(),
                amount,
                premium,
                expiry,
                claimed: false,
            },
        );
        e.events().publish(
            (soroban_sdk::symbol_short!("cover"), holder, key_id),
            (id, amount, premium, expiry),
        );
        Ok(id)
    }
    pub fn declare_trigger(
        e: Env,
        admin: Address,
        key_id: Address,
        trigger_type: u32,
        evidence_hash: BytesN<32>,
    ) -> Result<(), Error> {
        let owner: Address = e
            .storage()
            .instance()
            .get(&Key::Admin)
            .ok_or(Error::Unauthorized)?;
        if owner != admin {
            return Err(Error::Unauthorized);
        }
        admin.require_auth();
        e.storage().persistent().set(
            &Key::Trigger(key_id.clone()),
            &(trigger_type, evidence_hash),
        );
        e.events().publish(
            (soroban_sdk::symbol_short!("trigger"), key_id),
            trigger_type,
        );
        Ok(())
    }
    pub fn claim(e: Env, holder: Address, cover_id: u64) -> Result<i128, Error> {
        holder.require_auth();
        let mut c: Cover = e
            .storage()
            .persistent()
            .get(&Key::Cover(cover_id))
            .ok_or(Error::NoTrigger)?;
        if c.holder != holder {
            return Err(Error::Unauthorized);
        }
        if c.claimed {
            return Err(Error::AlreadyClaimed);
        }
        if e.ledger().sequence() >= c.expiry {
            return Err(Error::Expired);
        }
        if !e
            .storage()
            .persistent()
            .has(&Key::Trigger(c.key_id.clone()))
        {
            return Err(Error::NoTrigger);
        }
        let pool = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::Pool)
            .unwrap_or(0);
        let payout = c.amount.min(pool);
        let remaining = pool - payout;
        e.storage().persistent().set(&Key::Pool, &remaining);
        c.claimed = true;
        e.storage().persistent().set(&Key::Cover(cover_id), &c);
        e.events()
            .publish((soroban_sdk::symbol_short!("claim"), holder), payout);
        Ok(payout)
    }
    pub fn withdraw_premium_surplus(e: Env, admin: Address, amount: i128) -> Result<(), Error> {
        let owner: Address = e
            .storage()
            .instance()
            .get(&Key::Admin)
            .ok_or(Error::Unauthorized)?;
        if owner != admin {
            return Err(Error::Unauthorized);
        }
        admin.require_auth();
        let pool = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::Pool)
            .unwrap_or(0);
        let total = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::KeyTotal(admin.clone()))
            .unwrap_or(0);
        if amount < 0 || pool - amount < total.saturating_mul(RESERVE_BPS as i128) / 10_000 {
            return Err(Error::ReserveViolation);
        }
        e.storage().persistent().set(&Key::Pool, &(pool - amount));
        e.events().publish(
            (soroban_sdk::symbol_short!("surplus"), admin),
            (amount, pool - amount),
        );
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{
        symbol_short,
        testutils::{Address as _, Events},
        Symbol, TryFromVal,
    };

    fn setup() -> (Env, HolderInsurancePoolClient<'static>, Address) {
        let e = Env::default();
        e.mock_all_auths();
        let contract_id = e.register(HolderInsurancePool, ());
        let client = HolderInsurancePoolClient::new(&e, &contract_id);
        let admin = Address::generate(&e);
        (e, client, admin)
    }

    fn topic_count(e: &Env, name: Symbol) -> u32 {
        let mut count = 0;
        for (_, topics, _) in e.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(e, &first) == Ok(name.clone()) {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn test_initialize_and_fund_emit_events() {
        let (e, client, admin) = setup();
        client.initialize(&admin);
        assert_eq!(topic_count(&e, symbol_short!("init")), 1);

        let funder = Address::generate(&e);
        client.fund(&funder, &1_000);
        assert_eq!(topic_count(&e, symbol_short!("fund")), 1);
        let (_, _, data) = e.events().all().get(e.events().all().len() - 1).unwrap();
        // (amount, new pool balance)
        assert_eq!(
            <(i128, i128)>::try_from_val(&e, &data).unwrap(),
            (1_000, 1_000)
        );
    }

    #[test]
    fn test_buy_cover_and_withdraw_surplus_emit_events() {
        let (e, client, admin) = setup();
        client.initialize(&admin);
        client.fund(&admin, &10_000);

        let holder = Address::generate(&e);
        let key_id = Address::generate(&e);
        // amount 1_000, premium 5% = 50, cover cap 100% of pool
        let id = client.buy_cover(&holder, &key_id, &1_000, &100, &500, &10_000);
        assert_eq!(topic_count(&e, symbol_short!("cover")), 1);
        let (_, _, data) = e.events().all().get(e.events().all().len() - 1).unwrap();
        // (cover id, amount, premium, expiry ledger)
        let (event_id, amount, premium, _expiry) =
            <(u64, i128, i128, u32)>::try_from_val(&e, &data).unwrap();
        assert_eq!((event_id, amount, premium), (id, 1_000, 50));

        client.withdraw_premium_surplus(&admin, &500);
        assert_eq!(topic_count(&e, symbol_short!("surplus")), 1);
        let (_, _, data) = e.events().all().get(e.events().all().len() - 1).unwrap();
        // (amount withdrawn, remaining pool balance)
        assert_eq!(
            <(i128, i128)>::try_from_val(&e, &data).unwrap(),
            (500, 9_500)
        );
    }

    #[test]
    fn test_failed_call_emits_no_event() {
        let (e, client, admin) = setup();
        client.initialize(&admin);
        let result = client.try_fund(&admin, &0);
        assert_eq!(result, Err(Ok(Error::InvalidAmount)));
        assert_eq!(topic_count(&e, symbol_short!("fund")), 0);
    }
}
