#![no_std]
#![cfg_attr(
    not(test),
    deny(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)
)]

use common::math::{checked_mul_div, MathError, RoundingDirection};
use common::time::{elapsed_since, is_expired, is_unlocked};
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, Symbol,
};

#[cfg(test)]
mod test;

/// Event name for vesting schedule creation.
pub const VEST_CREATED_EVENT_NAME: Symbol = symbol_short!("vest_new");

/// Event name for claiming vested tokens.
pub const VEST_CLAIMED_EVENT_NAME: Symbol = symbol_short!("vest_clm");

/// Number of ledgers a proposed admin has to accept (~7 days at 5s per ledger).
pub const ADMIN_TRANSFER_WINDOW_LEDGERS: u32 = 120_960;

/// Strkey of the all-zero ed25519 account, rejected as a new admin.
const ZERO_ACCOUNT: &str = "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF";
/// Strkey of the all-zero contract id, rejected as a new admin.
const ZERO_CONTRACT: &str = "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4";

/// Default persistent storage TTL thresholds (~30 days).
pub const VEST_TTL_THRESHOLD: u32 = 100_000;
pub const VEST_TTL_EXTEND_TO: u32 = 518_400;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    VestNotFound = 4,
    CliffNotReached = 5,
    NotPositiveAmount = 6,
    InvalidDuration = 7,
    InvalidCliff = 8,
    NoVestedTokens = 9,
    ArithmeticOverflow = 10,
    /// The proposed admin is the current admin or a zero-equivalent address.
    InvalidAdmin = 11,
    /// There is no pending admin transfer.
    NoPendingAdmin = 12,
    /// The pending admin transfer expired before it was accepted.
    AdminTransferExpired = 13,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct VestSchedule {
    pub vest_id: u64,
    pub wallet: Address,
    pub key_id: Address,
    pub amount: i128,
    pub claimed_amount: i128,
    pub start_timestamp: u64,
    pub cliff_seconds: u64,
    pub duration_seconds: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct VestedAmount {
    pub total: i128,
    pub claimed: i128,
    pub claimable: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct VestCreated {
    pub vest_id: u64,
    pub wallet: Address,
    pub key_id: Address,
    pub amount: i128,
    pub cliff_seconds: u64,
    pub duration_seconds: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct VestClaimed {
    pub vest_id: u64,
    pub wallet: Address,
    pub key_id: Address,
    pub amount: i128,
    pub remaining_locked: i128,
}

/// A proposed admin and the last ledger at which it may accept.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PendingAdmin {
    pub address: Address,
    pub expiry_ledger: u32,
}

pub use common::keys::vesting_contract::DataKey;

#[contract]
pub struct VestingContract;

fn calculate_unlocked_amount(
    env: &Env,
    schedule: &VestSchedule,
    current_timestamp: u64,
) -> Result<i128, ContractError> {
    let cliff_time = schedule
        .start_timestamp
        .checked_add(schedule.cliff_seconds)
        .ok_or(ContractError::ArithmeticOverflow)?;

    if !is_unlocked(current_timestamp, cliff_time) {
        return Ok(0);
    }

    let end_time = schedule
        .start_timestamp
        .checked_add(schedule.duration_seconds)
        .ok_or(ContractError::ArithmeticOverflow)?;

    if is_unlocked(current_timestamp, end_time) {
        return Ok(schedule.amount);
    }

    let elapsed = elapsed_since(current_timestamp, schedule.start_timestamp);
    let unlocked = checked_mul_div(
        env,
        schedule.amount,
        i128::from(elapsed),
        i128::from(schedule.duration_seconds),
        RoundingDirection::Down,
    )
    .map_err(|error| match error {
        MathError::DivisionByZero | MathError::Overflow => ContractError::ArithmeticOverflow,
    })?;

    Ok(unlocked)
}

#[contractimpl]
impl VestingContract {
    fn require_admin(env: &Env, admin: &Address) -> Result<(), ContractError> {
        let stored: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;
        if &stored != admin {
            return Err(ContractError::Unauthorized);
        }
        admin.require_auth();
        Ok(())
    }

    /// Initializes the vesting contract with an admin.
    ///
    /// # Errors
    ///
    /// - `ContractError::AlreadyInitialized`
    pub fn init(env: Env, admin: Address) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyInitialized);
        }

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::NextVestId, &1u64);
        env.storage()
            .instance()
            .extend_ttl(VEST_TTL_THRESHOLD, VEST_TTL_EXTEND_TO);

        Ok(())
    }

    /// Returns the contract admin address, if initialized.
    pub fn get_admin(env: Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::Admin)
    }

    /// Proposes `new_admin` as the next admin. The current admin keeps full
    /// rights until `new_admin` calls `accept_admin` before the expiry ledger.
    /// A new proposal replaces any earlier pending one.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidAdmin`
    /// - `ContractError::ArithmeticOverflow`
    /// - `ContractError::NotInitialized`
    /// - `ContractError::Unauthorized`
    pub fn propose_admin(
        env: Env,
        admin: Address,
        new_admin: Address,
    ) -> Result<(), ContractError> {
        Self::require_admin(&env, &admin)?;

        if new_admin == admin
            || new_admin == Address::from_str(&env, ZERO_ACCOUNT)
            || new_admin == Address::from_str(&env, ZERO_CONTRACT)
        {
            return Err(ContractError::InvalidAdmin);
        }

        let expiry_ledger = env
            .ledger()
            .sequence()
            .checked_add(ADMIN_TRANSFER_WINDOW_LEDGERS)
            .ok_or(ContractError::ArithmeticOverflow)?;
        env.storage().instance().set(
            &DataKey::PendingAdmin,
            &PendingAdmin {
                address: new_admin.clone(),
                expiry_ledger,
            },
        );
        env.storage()
            .instance()
            .extend_ttl(VEST_TTL_THRESHOLD, VEST_TTL_EXTEND_TO);

        env.events().publish(
            (Symbol::new(&env, "admin_proposed"), admin),
            (new_admin, expiry_ledger),
        );
        Ok(())
    }

    /// Finalizes the transfer. Only the pending admin can call this, and only
    /// up to and including the expiry ledger.
    ///
    /// # Authorization
    ///
    /// `new_admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NoPendingAdmin`
    /// - `ContractError::Unauthorized`
    /// - `ContractError::AdminTransferExpired`
    /// - `ContractError::NotInitialized`
    pub fn accept_admin(env: Env, new_admin: Address) -> Result<(), ContractError> {
        let pending: PendingAdmin = env
            .storage()
            .instance()
            .get(&DataKey::PendingAdmin)
            .ok_or(ContractError::NoPendingAdmin)?;
        if pending.address != new_admin {
            return Err(ContractError::Unauthorized);
        }
        new_admin.require_auth();
        if is_expired(env.ledger().sequence() as u64, pending.expiry_ledger as u64) {
            return Err(ContractError::AdminTransferExpired);
        }

        let old_admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;
        env.storage().instance().set(&DataKey::Admin, &new_admin);
        env.storage().instance().remove(&DataKey::PendingAdmin);
        env.storage()
            .instance()
            .extend_ttl(VEST_TTL_THRESHOLD, VEST_TTL_EXTEND_TO);

        env.events()
            .publish((Symbol::new(&env, "admin_accepted"), new_admin), old_admin);
        Ok(())
    }

    /// Clears the pending proposal. Admin-only.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call and must be the stored admin.
    ///
    /// # Errors
    ///
    /// - `ContractError::NoPendingAdmin`
    /// - `ContractError::NotInitialized`
    /// - `ContractError::Unauthorized`
    pub fn cancel_admin_transfer(env: Env, admin: Address) -> Result<(), ContractError> {
        Self::require_admin(&env, &admin)?;
        let pending: PendingAdmin = env
            .storage()
            .instance()
            .get(&DataKey::PendingAdmin)
            .ok_or(ContractError::NoPendingAdmin)?;
        env.storage().instance().remove(&DataKey::PendingAdmin);

        env.events().publish(
            (Symbol::new(&env, "admin_transfer_cancelled"), admin),
            pending.address,
        );
        Ok(())
    }

    /// Returns the pending admin and its expiry ledger, if a transfer is open.
    /// An expired proposal is still returned until it is replaced or cancelled.
    pub fn pending_admin(env: Env) -> Option<PendingAdmin> {
        env.storage().instance().get(&DataKey::PendingAdmin)
    }

    /// Creates a new vesting schedule for a creator key allocation. Admin-only.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotInitialized`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::InvalidDuration`
    /// - `ContractError::InvalidCliff`
    /// - `ContractError::ArithmeticOverflow`
    pub fn create_vest(
        env: Env,
        wallet: Address,
        key_id: Address,
        amount: i128,
        cliff_seconds: u64,
        duration_seconds: u64,
    ) -> Result<u64, ContractError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;
        admin.require_auth();

        if amount <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        if duration_seconds == 0 {
            return Err(ContractError::InvalidDuration);
        }
        if cliff_seconds > duration_seconds {
            return Err(ContractError::InvalidCliff);
        }

        let next_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextVestId)
            .unwrap_or(1);

        let new_next_id = next_id
            .checked_add(1)
            .ok_or(ContractError::ArithmeticOverflow)?;
        env.storage()
            .instance()
            .set(&DataKey::NextVestId, &new_next_id);
        env.storage()
            .instance()
            .extend_ttl(VEST_TTL_THRESHOLD, VEST_TTL_EXTEND_TO);

        let now = env.ledger().timestamp();
        let schedule = VestSchedule {
            vest_id: next_id,
            wallet: wallet.clone(),
            key_id: key_id.clone(),
            amount,
            claimed_amount: 0,
            start_timestamp: now,
            cliff_seconds,
            duration_seconds,
        };

        let key = DataKey::Vest(next_id);
        env.storage().persistent().set(&key, &schedule);
        env.storage()
            .persistent()
            .extend_ttl(&key, VEST_TTL_THRESHOLD, VEST_TTL_EXTEND_TO);

        env.events().publish(
            (VEST_CREATED_EVENT_NAME, wallet.clone()),
            VestCreated {
                vest_id: next_id,
                wallet,
                key_id,
                amount,
                cliff_seconds,
                duration_seconds,
            },
        );

        Ok(next_id)
    }

    /// Returns the full vesting schedule for a vest ID.
    ///
    /// # Errors
    ///
    /// - `ContractError::VestNotFound`
    pub fn get_vest(env: Env, vest_id: u64) -> Result<VestSchedule, ContractError> {
        let key = DataKey::Vest(vest_id);
        let schedule: VestSchedule = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::VestNotFound)?;

        env.storage()
            .persistent()
            .extend_ttl(&key, VEST_TTL_THRESHOLD, VEST_TTL_EXTEND_TO);

        Ok(schedule)
    }

    /// Returns total, claimed, and currently claimable amounts for a vest ID.
    ///
    /// # Errors
    ///
    /// - `ContractError::ArithmeticOverflow`
    /// - `ContractError::VestNotFound`
    pub fn get_vested_amount(env: Env, vest_id: u64) -> Result<VestedAmount, ContractError> {
        let schedule = Self::get_vest(env.clone(), vest_id)?;
        let now = env.ledger().timestamp();
        let unlocked = calculate_unlocked_amount(&env, &schedule, now)?;
        let claimable = unlocked
            .checked_sub(schedule.claimed_amount)
            .ok_or(ContractError::ArithmeticOverflow)?
            .max(0);

        Ok(VestedAmount {
            total: schedule.amount,
            claimed: schedule.claimed_amount,
            claimable,
        })
    }

    /// Claims unlocked vested tokens for a vest schedule. Callable by beneficiary.
    ///
    /// # Authorization
    ///
    /// The wallet of the vesting schedule must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::VestNotFound`
    /// - `ContractError::ArithmeticOverflow`
    /// - `ContractError::CliffNotReached`
    /// - `ContractError::NoVestedTokens`
    pub fn claim_vested(env: Env, vest_id: u64) -> Result<i128, ContractError> {
        let key = DataKey::Vest(vest_id);
        let mut schedule: VestSchedule = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::VestNotFound)?;

        schedule.wallet.require_auth();

        let now = env.ledger().timestamp();
        let cliff_time = schedule
            .start_timestamp
            .checked_add(schedule.cliff_seconds)
            .ok_or(ContractError::ArithmeticOverflow)?;

        if !is_unlocked(now, cliff_time) {
            return Err(ContractError::CliffNotReached);
        }

        let unlocked = calculate_unlocked_amount(&env, &schedule, now)?;
        let claimable = unlocked
            .checked_sub(schedule.claimed_amount)
            .ok_or(ContractError::ArithmeticOverflow)?
            .max(0);

        if claimable <= 0 {
            return Err(ContractError::NoVestedTokens);
        }

        schedule.claimed_amount = schedule
            .claimed_amount
            .checked_add(claimable)
            .ok_or(ContractError::ArithmeticOverflow)?;

        let remaining_locked = schedule
            .amount
            .checked_sub(schedule.claimed_amount)
            .ok_or(ContractError::ArithmeticOverflow)?;

        env.storage().persistent().set(&key, &schedule);
        env.storage()
            .persistent()
            .extend_ttl(&key, VEST_TTL_THRESHOLD, VEST_TTL_EXTEND_TO);

        env.events().publish(
            (VEST_CLAIMED_EVENT_NAME, schedule.wallet.clone()),
            VestClaimed {
                vest_id,
                wallet: schedule.wallet,
                key_id: schedule.key_id,
                amount: claimable,
                remaining_locked,
            },
        );

        Ok(claimable)
    }
}
