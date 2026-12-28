#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env};

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    /// Contract has already been initialized.
    AlreadyInitialized = 1,
    /// Caller is not authorized to perform this action.
    Unauthorized = 2,
    /// Transaction nonce has already been used.
    NonceUsed = 3,
    /// Sponsored transaction has expired.
    Expired = 4,
    /// Fee amount is invalid or below the required minimum.
    InvalidFee = 5,
}
use common::keys::sponsored_transactions::Key;

#[contract]
pub struct SponsoredTransactions;
#[contractimpl]
impl SponsoredTransactions {
    /// Initializes the contract with `admin`.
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
        Ok(())
    }
    /// Records a relayed invocation after the user has authenticated its nonce and expiry.
    /// Execution of the target call remains atomic in the caller; this contract prevents replay.
    ///
    /// # Errors
    ///
    /// - `Error::Expired`
    /// - `Error::InvalidFee`
    /// - `Error::NonceUsed`
    pub fn authorize(
        e: Env,
        user: Address,
        relayer: Address,
        nonce: u64,
        expires_at: u64,
        max_fee: i128,
    ) -> Result<(), Error> {
        user.require_auth();
        if e.ledger().timestamp() > expires_at {
            return Err(Error::Expired);
        }
        if max_fee < 0 {
            return Err(Error::InvalidFee);
        }
        if e.storage()
            .persistent()
            .has(&Key::Nonce(user.clone(), nonce))
        {
            return Err(Error::NonceUsed);
        }
        e.storage()
            .persistent()
            .set(&Key::Nonce(user.clone(), nonce), &relayer);
        e.events().publish(
            (soroban_sdk::symbol_short!("sponsor"), user),
            (relayer, nonce, max_fee),
        );
        Ok(())
    }
    /// Returns `true` once `nonce` of `user` was used by a sponsored call.
    pub fn is_used(e: Env, user: Address, nonce: u64) -> bool {
        e.storage().persistent().has(&Key::Nonce(user, nonce))
    }
}
