#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, String};
#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    NameTooLong = 3,
    MissingKey = 4,
}
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SocialMetadata {
    pub display_name: String,
    pub bio: String,
    pub avatar_cid: String,
    pub twitter: String,
    pub website: String,
    pub discord: String,
}
use common::keys::social_metadata_contract::Key;
#[contract]
pub struct SocialMetadataContract;
#[contractimpl]
impl SocialMetadataContract {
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
    /// Registers `creator` as the owner of `key`, so they can set its social metadata.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::Unauthorized`
    pub fn register_key(
        e: Env,
        admin: Address,
        key: Address,
        creator: Address,
    ) -> Result<(), Error> {
        let a: Address = e
            .storage()
            .instance()
            .get(&Key::Admin)
            .ok_or(Error::Unauthorized)?;
        if a != admin {
            return Err(Error::Unauthorized);
        }
        admin.require_auth();
        e.storage().persistent().set(&Key::Creator(key), &creator);
        Ok(())
    }
    /// Sets the social metadata of `key`. Only the creator registered for `key` can set it.
    ///
    /// # Authorization
    ///
    /// The creator registered for `key` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `Error::MissingKey`
    /// - `Error::NameTooLong`
    ///
    /// # Events
    ///
    /// Emits `metadata`.
    pub fn set_social_metadata(e: Env, key: Address, data: SocialMetadata) -> Result<(), Error> {
        let c: Address = e
            .storage()
            .persistent()
            .get(&Key::Creator(key.clone()))
            .ok_or(Error::MissingKey)?;
        c.require_auth();
        if data.display_name.len() > 50 {
            return Err(Error::NameTooLong);
        }
        e.storage()
            .persistent()
            .set(&Key::Metadata(key.clone()), &data);
        e.events()
            .publish((soroban_sdk::symbol_short!("metadata"), key), data);
        Ok(())
    }
    /// Returns the social metadata of `key`.
    ///
    /// # Errors
    ///
    /// - `Error::MissingKey`
    pub fn get_social_metadata(e: Env, key: Address) -> Result<SocialMetadata, Error> {
        e.storage()
            .persistent()
            .get(&Key::Metadata(key))
            .ok_or(Error::MissingKey)
    }
}
