#![no_std]
use common::keys::holder_insurance_pool::Key;
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, BytesN, Env};

pub const BPS_MAX: u32 = 10_000;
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

#[cfg(test)]
mod test;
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
        e.storage().persistent().set(&Key::TotalCover, &0i128);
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
        Ok(())
    }

    /// Update the on-chain reference price for a key (ported from `key-insurance`).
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

    pub fn get_key_price(e: Env, key_id: Address) -> Option<i128> {
        e.storage().persistent().get(&Key::KeyPrice(key_id))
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
        e.storage().persistent().set(
            &Key::Cover(id),
            &Cover {
                id,
                holder: holder.clone(),
                key_id: key_id.clone(),
                amount,
                premium,
                expiry: e.ledger().sequence().saturating_add(duration),
                claimed: false,
            },
        );
        e.events().publish(
            (soroban_sdk::symbol_short!("buy_cov"), holder, key_id),
            (id, amount, premium),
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

    /// Triggers an insurance payout condition when the current oracle price
    /// drops strictly below `purchase_price * threshold_bps / 10_000`
    /// (ported from `key-insurance`).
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
        Ok(())
    }

    pub fn get_cover(e: Env, cover_id: u64) -> Option<Cover> {
        e.storage().persistent().get(&Key::Cover(cover_id))
    }

    pub fn get_pool_balance(e: Env) -> i128 {
        e.storage().persistent().get(&Key::Pool).unwrap_or(0)
    }

    pub fn get_total_cover(e: Env) -> i128 {
        e.storage().persistent().get(&Key::TotalCover).unwrap_or(0)
    }
}

#[cfg(test)]
mod test;
