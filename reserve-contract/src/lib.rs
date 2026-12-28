#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ReserveError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    NotPositiveAmount = 3,
    ArithmeticOverflow = 4,
    InsufficientReserve = 5,
    ExceedsDeploymentCap = 6,
}

pub mod events;
pub use events::*;

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    Reserve(Address),
    Liabilities,
    TotalReserve,
}

#[contract]
pub struct ReserveContract;

#[contractimpl]
impl ReserveContract {
    /// Initializes the contract by storing `admin` as the administrator.
    ///
    /// # Errors
    ///
    /// - `ReserveError::AlreadyInitialized` if an administrator is already stored.
    pub fn initialize(env: Env, admin: Address) -> Result<(), ReserveError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ReserveError::AlreadyInitialized);
        }

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.events().publish(
            (RESERVE_INIT_EVENT_NAME, admin.clone()),
            ReserveInitializedEvent {
                admin,
                ledger: env.ledger().sequence(),
            },
        );
        Ok(())
    }

    /// Accrues 5% of the swap fee amount into the reserve for `key_id`.
    ///
    /// # Errors
    ///
    /// - `ReserveError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
    /// - `ReserveError::NotPositiveAmount` if the amount does not satisfy the operation's positivity requirement.
    pub fn accrue_reserve(
        env: Env,
        key_id: Address,
        fee_amount: i128,
    ) -> Result<i128, ReserveError> {
        if fee_amount <= 0 {
            return Err(ReserveError::NotPositiveAmount);
        }

        let accrued = fee_amount / 20;
        let balance = read_reserve_balance(&env, &key_id)
            .checked_add(accrued)
            .ok_or(ReserveError::ArithmeticOverflow)?;

        env.storage()
            .persistent()
            .set(&DataKey::Reserve(key_id.clone()), &balance);
        let total: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalReserve)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::TotalReserve, &(total + accrued));
        env.events().publish(
            (RESERVE_ACCRUED_EVENT_NAME, key_id.clone()),
            ReserveAccruedEvent {
                key_id,
                accrued,
                new_balance: balance,
            },
        );

        Ok(accrued)
    }

    /// Deploys reserve to the bonding curve, up to 50% of its current reserve.
    ///
    /// # Authorization
    ///
    /// The stored administrator address must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReserveError::ExceedsDeploymentCap` if the operation's required precondition is not satisfied.
    /// - `ReserveError::InsufficientReserve` if the operation's required precondition is not satisfied.
    /// - `ReserveError::NotInitialized` if required contract configuration has not been initialized or stored.
    /// - `ReserveError::NotPositiveAmount` if the amount does not satisfy the operation's positivity requirement.
    pub fn deploy_reserve(env: Env, key_id: Address, amount: i128) -> Result<(), ReserveError> {
        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ReserveError::NotInitialized)?;
        stored_admin.require_auth();

        if amount <= 0 {
            return Err(ReserveError::NotPositiveAmount);
        }

        let balance = read_reserve_balance(&env, &key_id);
        if amount > balance {
            return Err(ReserveError::InsufficientReserve);
        }
        if amount > balance / 2 {
            return Err(ReserveError::ExceedsDeploymentCap);
        }

        env.storage()
            .persistent()
            .set(&DataKey::Reserve(key_id.clone()), &(balance - amount));
        let total: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalReserve)
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::TotalReserve, &(total - amount));
        env.events().publish(
            (RESERVE_DEPLOYED_EVENT_NAME, key_id.clone()),
            ReserveDeployedEvent {
                key_id,
                amount,
                new_balance: balance - amount,
            },
        );

        Ok(())
    }

    /// Returns the stored reserve balance for `key_id`, or `0` if no balance is stored.
    pub fn get_reserve_balance(env: Env, key_id: Address) -> i128 {
        read_reserve_balance(&env, &key_id)
    }

    /// Stores the outstanding liabilities amount. Negative amounts are rejected; zero is accepted.
    ///
    /// # Authorization
    ///
    /// The stored administrator address must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ReserveError::NotInitialized` if no administrator is stored.
    /// - `ReserveError::NotPositiveAmount` if `amount` is negative.
    pub fn set_outstanding_liabilities(env: Env, amount: i128) -> Result<(), ReserveError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ReserveError::NotInitialized)?;
        admin.require_auth();
        if amount < 0 {
            return Err(ReserveError::NotPositiveAmount);
        }
        env.storage().instance().set(&DataKey::Liabilities, &amount);
        env.events().publish(
            (LIABILITIES_SET_EVENT_NAME, admin.clone()),
            LiabilitiesSetEvent {
                admin,
                amount,
                ledger: env.ledger().sequence(),
            },
        );
        Ok(())
    }

    /// Returns the stored aggregate reserve total, or `0` if no total is stored.
    pub fn total_reserves(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::TotalReserve)
            .unwrap_or(0)
    }

    /// Returns `false` for negative liabilities; otherwise returns whether the stored aggregate reserves are greater than or equal to `liabilities`.
    pub fn is_solvent(env: Env, liabilities: i128) -> bool {
        if liabilities < 0 {
            return false;
        }
        let reserves: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalReserve)
            .unwrap_or(0);
        reserves >= liabilities
    }
}

fn read_reserve_balance(env: &Env, key_id: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::Reserve(key_id.clone()))
        .unwrap_or(0)
}

#[cfg(test)]
mod test;
