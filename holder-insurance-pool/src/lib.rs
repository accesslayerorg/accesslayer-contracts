#![no_std]
use common::keys::holder_insurance_pool::Key;
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, BytesN, Env};

pub const BPS_MAX: u32 = common::bps::BPS_DENOMINATOR;
const RESERVE_BPS: u32 = 2_000;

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
    InvalidPrice = 8,
    KeyPriceNotSet = 9,
    InvalidThresholdBps = 10,
    PriceAboveThreshold = 11,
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

/// Returns `true` when `current_price` is strictly below `purchase_price * threshold_bps / BPS_MAX`.
pub fn price_below_threshold(
    purchase_price: i128,
    threshold_bps: u32,
    current_price: i128,
) -> Option<bool> {
    let threshold_price = purchase_price.checked_mul(threshold_bps as i128)? / BPS_MAX as i128;
    Some(current_price < threshold_price)
}

#[contract]
pub struct HolderInsurancePool;

#[contractimpl]
impl HolderInsurancePool {
    /// Initializes the pool with `admin`, an empty pool balance and cover ids starting at 1.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::Unauthorized`
    pub fn initialize(e: Env, admin: Address) -> Result<(), Error> {
        if e.storage().instance().has(&Key::Admin) {
            return Err(Error::Unauthorized);
        }
        admin.require_auth();
        e.storage().instance().set(&Key::Admin, &admin);
        e.storage().persistent().set(&Key::Pool, &0i128);
        e.storage().persistent().set(&Key::NextId, &0u64);
        e.storage().persistent().set(&Key::TotalCover, &0i128);
        e.events()
            .publish((soroban_sdk::symbol_short!("init"), admin), ());
        Ok(())
    }
    /// Adds `amount` to the recorded pool balance. This updates the contract's accounting only; it
    /// does not transfer tokens.
    ///
    /// # Authorization
    ///
    /// `from` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::InvalidAmount`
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

    /// Sets the on-chain reference price for a key.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::Unauthorized`
    /// - `Error::InvalidPrice`
    pub fn set_key_price(
        e: Env,
        admin: Address,
        key_id: Address,
        price: i128,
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
        if price <= 0 {
            return Err(Error::InvalidPrice);
        }
        e.storage().persistent().set(&Key::KeyPrice(key_id), &price);
        Ok(())
    }

    /// Returns the stored reference price for `key_id`, if one is set.
    pub fn get_key_price(e: Env, key_id: Address) -> Option<i128> {
        e.storage().persistent().get(&Key::KeyPrice(key_id))
    }

    /// Opens a cover of `amount` on `key_id` for `holder` that expires `duration` ledgers from now,
    /// and returns its id. The total cover on a key cannot exceed `max_cover_ratio_bps` of the
    /// pool.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::InvalidAmount`
    /// - `Error::CapExceeded`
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
        if amount <= 0
            || duration == 0
            || premium_rate_bps > BPS_MAX
            || max_cover_ratio_bps > BPS_MAX
        {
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
        let max_cover = pool
            .checked_mul(max_cover_ratio_bps as i128)
            .ok_or(Error::InvalidAmount)?
            / BPS_MAX as i128;
        let new_key_total = total.checked_add(amount).ok_or(Error::InvalidAmount)?;
        if new_key_total > max_cover {
            return Err(Error::CapExceeded);
        }
        let premium = amount
            .checked_mul(premium_rate_bps as i128)
            .ok_or(Error::InvalidAmount)?
            / BPS_MAX as i128;
        let id = e
            .storage()
            .persistent()
            .get::<Key, u64>(&Key::NextId)
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(Error::InvalidAmount)?;
        let total_cover = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::TotalCover)
            .unwrap_or(0)
            .checked_add(amount)
            .ok_or(Error::InvalidAmount)?;

        e.storage().persistent().set(&Key::NextId, &id);
        e.storage()
            .persistent()
            .set(&Key::KeyTotal(key_id.clone()), &new_key_total);
        e.storage().persistent().set(&Key::TotalCover, &total_cover);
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
            (
                soroban_sdk::symbol_short!("buy_cov"),
                holder.clone(),
                key_id.clone(),
            ),
            (id, amount, premium),
        );
        e.events().publish(
            (soroban_sdk::symbol_short!("cover"), holder, key_id),
            (id, amount, premium, expiry),
        );
        Ok(id)
    }
    /// Records a payout trigger for `key_id` with its type and evidence hash, so holders with an
    /// active cover on that key can claim.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::Unauthorized`
    ///
    /// # Events
    ///
    /// Emits `trigger`.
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

    /// Triggers a price-drop cover condition when the stored price is below the computed threshold.
    /// This entrypoint is permissionless.
    ///
    /// # Errors
    ///
    /// - `Error::InvalidPrice`
    /// - `Error::InvalidThresholdBps`
    /// - `Error::KeyPriceNotSet`
    /// - `Error::PriceAboveThreshold`
    ///
    /// # Events
    ///
    /// Emits `trigger` with the key and threshold.
    pub fn trigger_price_drop(
        e: Env,
        key_id: Address,
        purchase_price: i128,
        threshold_bps: u32,
    ) -> Result<(), Error> {
        if purchase_price <= 0 {
            return Err(Error::InvalidPrice);
        }
        if threshold_bps == 0 || threshold_bps >= BPS_MAX {
            return Err(Error::InvalidThresholdBps);
        }
        let current_price = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::KeyPrice(key_id.clone()))
            .ok_or(Error::KeyPriceNotSet)?;
        let triggered = price_below_threshold(purchase_price, threshold_bps, current_price)
            .ok_or(Error::InvalidPrice)?;
        if !triggered {
            return Err(Error::PriceAboveThreshold);
        }
        let zero_hash = BytesN::from_array(&e, &[0u8; 32]);
        e.storage()
            .persistent()
            .set(&Key::Trigger(key_id.clone()), &(threshold_bps, zero_hash));
        e.events().publish(
            (soroban_sdk::symbol_short!("trigger"), key_id),
            threshold_bps,
        );
        Ok(())
    }

    /// Pays out cover `cover_id` to `holder` after a trigger was declared on its key, and returns
    /// the payout. The payout is capped at the pool balance.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::NoTrigger`
    /// - `Error::Unauthorized`
    /// - `Error::AlreadyClaimed`
    /// - `Error::Expired`
    ///
    /// - `Error::InvalidAmount` if the amount is invalid for this operation.
    /// # Events
    ///
    /// Emits `claim`.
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
        let remaining = pool.checked_sub(payout).ok_or(Error::InvalidAmount)?;
        e.storage().persistent().set(&Key::Pool, &remaining);

        let total_cover = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::TotalCover)
            .unwrap_or(0);
        let new_total_cover = total_cover.saturating_sub(c.amount);
        e.storage()
            .persistent()
            .set(&Key::TotalCover, &new_total_cover);

        c.claimed = true;
        e.storage().persistent().set(&Key::Cover(cover_id), &c);
        e.events()
            .publish((soroban_sdk::symbol_short!("claim"), holder), payout);
        Ok(payout)
    }
    /// Withdraws `amount` from the recorded pool balance as long as the reserve stays covered.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::Unauthorized`
    /// - `Error::ReserveViolation`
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
        if amount < 0 {
            return Err(Error::ReserveViolation);
        }
        let pool = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::Pool)
            .unwrap_or(0);
        let total_cover = e
            .storage()
            .persistent()
            .get::<Key, i128>(&Key::TotalCover)
            .unwrap_or(0);
        let min_reserve = total_cover
            .checked_mul(RESERVE_BPS as i128)
            .ok_or(Error::ReserveViolation)?
            / BPS_MAX as i128;
        let remaining = pool.checked_sub(amount).ok_or(Error::ReserveViolation)?;
        if remaining < min_reserve {
            return Err(Error::ReserveViolation);
        }
        e.storage().persistent().set(&Key::Pool, &remaining);
        e.events().publish(
            (soroban_sdk::symbol_short!("surplus"), admin),
            (amount, remaining),
        );
        Ok(())
    }

    /// Returns the stored cover for `cover_id`, or `None` if no cover is stored for that id.
    pub fn get_cover(e: Env, cover_id: u64) -> Option<Cover> {
        e.storage().persistent().get(&Key::Cover(cover_id))
    }

    /// Returns the recorded pool balance, or `0` if no pool balance is stored.
    pub fn get_pool_balance(e: Env) -> i128 {
        e.storage().persistent().get(&Key::Pool).unwrap_or(0)
    }

    /// Returns the recorded total cover, or `0` if no total cover value is stored.
    pub fn get_total_cover(e: Env) -> i128 {
        e.storage().persistent().get(&Key::TotalCover).unwrap_or(0)
    }
}

#[cfg(test)]
mod test;

#[cfg(test)]
mod event_tests {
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
