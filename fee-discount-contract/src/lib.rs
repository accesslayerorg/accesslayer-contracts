#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, Vec,
};

const WINDOW: u64 = 30 * 24 * 60 * 60;
#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    InvalidTier = 3,
    Overflow = 4,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Discount {
    pub tier: u32,
    pub discount_bps: u32,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tier {
    pub threshold: i128,
    pub discount_bps: u32,
}
use common::bps;
use common::keys::fee_discount_contract::Key;
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
struct Volume {
    amount: i128,
    started_at: u64,
    tier: u32,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TiersUpdatedEvent {
    pub caller: Address,
    pub old_tiers: Vec<Tier>,
    pub new_tiers: Vec<Tier>,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VolumeRecordedEvent {
    pub wallet: Address,
    pub amount_added: i128,
    pub old_amount: i128,
    pub new_amount: i128,
    pub old_tier: u32,
    pub new_tier: u32,
    pub discount_bps: u32,
}
#[contract]
pub struct FeeDiscountContract;

#[cfg(test)]
mod test;
#[contractimpl]
impl FeeDiscountContract {
    /// Initializes the contract with `admin` and an empty list of discount tiers.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::AlreadyInitialized`
    pub fn initialize(e: Env, admin: Address) -> Result<(), Error> {
        if e.storage().instance().has(&Key::Admin) {
            return Err(Error::AlreadyInitialized);
        }
        admin.require_auth();
        e.storage().instance().set(&Key::Admin, &admin);
        e.storage()
            .instance()
            .set(&Key::Tiers, &Vec::<Tier>::new(&e));
        common::events::publish_init(&e, &admin, ());
        Ok(())
    }
    /// Replaces the volume discount tiers. `caller` must be the stored admin.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::Unauthorized`
    /// - `Error::InvalidTier`
    pub fn set_tiers(e: Env, caller: Address, tiers: Vec<Tier>) -> Result<(), Error> {
        let admin: Address = e
            .storage()
            .instance()
            .get(&Key::Admin)
            .ok_or(Error::Unauthorized)?;
        if caller != admin {
            return Err(Error::Unauthorized);
        }
        caller.require_auth();
        let mut last = 0i128;
        for t in tiers.iter() {
            if t.threshold <= last || !bps::is_valid_bps(t.discount_bps) {
                return Err(Error::InvalidTier);
            }
            last = t.threshold;
        }
        let old_tiers = e
            .storage()
            .instance()
            .get::<Key, Vec<Tier>>(&Key::Tiers)
            .unwrap_or_else(|| Vec::new(&e));
        e.storage().instance().set(&Key::Tiers, &tiers);
        common::events::publish_config_change(
            &e,
            symbol_short!("tiers_upd"),
            caller.clone(),
            TiersUpdatedEvent {
                caller,
                old_tiers,
                new_tiers: tiers,
            },
        );
        Ok(())
    }
    /// Adds `amount` to `wallet`'s trading volume in the current window and returns its discount
    /// tier. The volume resets when a new window starts.
    ///
    /// # Authorization
    ///
    /// `wallet` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::InvalidTier`
    /// - `Error::Overflow`
    ///
    /// # Events
    ///
    /// Emits `tier`.
    pub fn record_volume(e: Env, wallet: Address, amount: i128) -> Result<Discount, Error> {
        wallet.require_auth();
        if amount < 0 {
            return Err(Error::InvalidTier);
        }
        let now = e.ledger().timestamp();
        let old = e
            .storage()
            .persistent()
            .get::<Key, Volume>(&Key::Volume(wallet.clone()));
        let mut v = old.unwrap_or(Volume {
            amount: 0,
            started_at: now,
            tier: 0,
        });
        let old_amount = v.amount;
        let old_tier = v.tier;
        if now.saturating_sub(v.started_at) >= WINDOW {
            v = Volume {
                amount: 0,
                started_at: now,
                tier: 0,
            };
        }
        v.amount = v.amount.checked_add(amount).ok_or(Error::Overflow)?;
        let tiers = e
            .storage()
            .instance()
            .get::<Key, Vec<Tier>>(&Key::Tiers)
            .unwrap_or_else(|| Vec::new(&e));
        let mut tier = 0u32;
        let mut bps = 0u32;
        for (i, t) in tiers.iter().enumerate() {
            if v.amount >= t.threshold {
                tier = (i + 1) as u32;
                bps = t.discount_bps;
            }
        }
        if tier != v.tier {
            e.events().publish(
                (soroban_sdk::symbol_short!("tier"), wallet.clone()),
                Discount {
                    tier,
                    discount_bps: bps,
                },
            );
            v.tier = tier;
        }
        e.storage()
            .persistent()
            .set(&Key::Volume(wallet.clone()), &v);
        common::events::publish_event(
            &e,
            symbol_short!("vol_rec"),
            wallet.clone(),
            VolumeRecordedEvent {
                wallet,
                amount_added: amount,
                old_amount,
                new_amount: v.amount,
                old_tier,
                new_tier: tier,
                discount_bps: bps,
            },
        );
        Ok(Discount {
            tier,
            discount_bps: bps,
        })
    }
    /// Returns the fee discount tier of `wallet` from its recorded volume. A wallet with no
    /// recorded volume gets tier 0 and no discount.
    pub fn get_discount(e: Env, wallet: Address) -> Discount {
        let v = e
            .storage()
            .persistent()
            .get::<Key, Volume>(&Key::Volume(wallet))
            .unwrap_or(Volume {
                amount: 0,
                started_at: e.ledger().timestamp(),
                tier: 0,
            });
        let tiers = e
            .storage()
            .instance()
            .get::<Key, Vec<Tier>>(&Key::Tiers)
            .unwrap_or_else(|| Vec::new(&e));
        let mut bps = 0;
        for (i, t) in tiers.iter().enumerate() {
            if v.amount >= t.threshold && (i + 1) as u32 == v.tier {
                bps = t.discount_bps;
            }
        }
        Discount {
            tier: v.tier,
            discount_bps: bps,
        }
    }
}
