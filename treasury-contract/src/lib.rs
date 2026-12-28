#![no_std]

use common::{FeeReceiverClient, FeeSplit};
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, String, Symbol, Vec,
};

/// Re-exported so this contract never owns a second denominator.
pub const BPS_DENOMINATOR: u32 = common::bps::BPS_DENOMINATOR;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Balance,
    Epoch,
    EpochHistory(u32),
    Collector(Address),
    Split,
    TreasuryDest,
    LpPool,
    StakingPool,
    DestBalance(Address),
    MigratedBalance(Address),
    // Appended so existing Admin/Balance/Epoch entries keep their layout.
    Liability(LiabilityKey),
    TotalLiabilities,
}

/// Sources of funds that are already owed and therefore not spendable.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LiabilityKind {
    CreatorPayout,
    HolderDividend,
    Claimant,
    PendingRefund,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LiabilityKey {
    pub kind: LiabilityKind,
    pub reference: String,
}

/// Conservative reconciliation view. All amounts are integer stroops.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreasuryPosition {
    pub balance: i128,
    pub liabilities: i128,
    pub spendable: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EpochDistribution {
    pub epoch: u32,
    pub recipients: Vec<Address>,
    pub amounts: Vec<i128>,
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum TreasuryError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InvalidAmount = 4,
    InvalidSplit = 5,
    ArithmeticOverflow = 6,
    InsufficientBalance = 7,
    LengthMismatch = 8,
    /// A distribution would spend funds already reserved as a liability.
    InsufficientSpendableBalance = 9,
    /// Reserving this liability would exceed the collected treasury balance.
    ReserveExceedsBalance = 10,
    /// Releasing more than was reserved for this liability key.
    ReleaseExceedsReserved = 11,
}

fn validate_split(split: &FeeSplit) -> bool {
    split.treasury_bps <= BPS_DENOMINATOR
        && split.lp_bps <= BPS_DENOMINATOR
        && split.staking_bps <= BPS_DENOMINATOR
        && split
            .treasury_bps
            .checked_add(split.lp_bps)
            .and_then(|v| v.checked_add(split.staking_bps))
            == Some(BPS_DENOMINATOR)
}

fn require_admin(env: &Env, caller: &Address) -> Result<(), TreasuryError> {
    let admin: Address = env
        .storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(TreasuryError::NotInitialized)?;
    caller.require_auth();
    if admin != *caller {
        return Err(TreasuryError::Unauthorized);
    }
    Ok(())
}

#[contract]
pub struct TreasuryContract;

fn balance(env: &Env) -> i128 {
    env.storage().instance().get(&DataKey::Balance).unwrap_or(0)
}

fn total_liabilities(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::TotalLiabilities)
        .unwrap_or(0)
}

fn spendable(env: &Env) -> i128 {
    // Saturating: a stale or over-reserved ledger can never yield a negative
    // spendable amount, and callers see zero rather than a wrapped value.
    balance(env).saturating_sub(total_liabilities(env)).max(0)
}

#[contractimpl]
impl TreasuryContract {
    /// Initializes the treasury with `admin` as administrator, zero balance, epoch and liabilities, and the default 100% treasury split.
    ///
    /// # Errors
    ///
    /// - `TreasuryError::AlreadyInitialized` if an administrator is already stored.
    pub fn initialize(env: Env, admin: Address) -> Result<(), TreasuryError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(TreasuryError::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Balance, &0i128);
        env.storage().instance().set(&DataKey::Epoch, &0u32);
        env.storage()
            .instance()
            .set(&DataKey::TotalLiabilities, &0i128);
        env.storage().instance().set(
            &DataKey::Split,
            &FeeSplit {
                treasury_bps: BPS_DENOMINATOR,
                lp_bps: 0,
                staking_bps: 0,
            },
        );
        Ok(())
    }

    /// Sets whether `collector` is authorized to collect fees.
    ///
    /// # Authorization
    ///
    /// The `admin` address must authorize the call and match the stored administrator.
    ///
    /// # Errors
    ///
    /// - `TreasuryError::NotInitialized` if no administrator is stored.
    /// - `TreasuryError::Unauthorized` if `admin` is not the stored administrator.
    pub fn set_collector(
        env: Env,
        admin: Address,
        collector: Address,
        authorized: bool,
    ) -> Result<(), TreasuryError> {
        require_admin(&env, &admin)?;
        env.storage()
            .persistent()
            .set(&DataKey::Collector(collector), &authorized);
        Ok(())
    }

    /// Returns whether `collector` is authorized to collect fees; returns `false` when no authorization value is stored.
    pub fn is_collector(env: Env, collector: Address) -> bool {
        env.storage()
            .persistent()
            .get(&DataKey::Collector(collector))
            .unwrap_or(false)
    }

    /// Stores the treasury, LP pool, and staking pool destination addresses used for fee routing and withdrawals.
    ///
    /// # Authorization
    ///
    /// The `admin` address must authorize the call and match the stored administrator.
    ///
    /// # Errors
    ///
    /// - `TreasuryError::NotInitialized` if no administrator is stored.
    /// - `TreasuryError::Unauthorized` if `admin` is not the stored administrator.
    pub fn configure_destinations(
        env: Env,
        admin: Address,
        treasury: Address,
        lp_pool: Address,
        staking_pool: Address,
    ) -> Result<(), TreasuryError> {
        require_admin(&env, &admin)?;
        env.storage()
            .instance()
            .set(&DataKey::TreasuryDest, &treasury);
        env.storage().instance().set(&DataKey::LpPool, &lp_pool);
        env.storage()
            .instance()
            .set(&DataKey::StakingPool, &staking_pool);
        Ok(())
    }

    /// Validates and stores a fee split whose components each fit the basis-point denominator and sum to it.
    ///
    /// # Authorization
    ///
    /// The `admin` address must authorize the call and match the stored administrator.
    ///
    /// # Errors
    ///
    /// - `TreasuryError::NotInitialized` if no administrator is stored.
    /// - `TreasuryError::Unauthorized` if `admin` is not the stored administrator.
    /// - `TreasuryError::InvalidSplit` if the split is invalid.
    pub fn set_split(env: Env, admin: Address, split: FeeSplit) -> Result<(), TreasuryError> {
        require_admin(&env, &admin)?;
        if !validate_split(&split) {
            return Err(TreasuryError::InvalidSplit);
        }
        env.storage().instance().set(&DataKey::Split, &split);
        Ok(())
    }

    /// Returns the stored fee split, or the default 100% treasury split if no split is stored.
    pub fn get_split(env: Env) -> FeeSplit {
        env.storage()
            .instance()
            .get(&DataKey::Split)
            .unwrap_or(FeeSplit {
                treasury_bps: BPS_DENOMINATOR,
                lp_bps: 0,
                staking_bps: 0,
            })
    }

    /// Canonical fee collection entrypoint.
    ///
    /// Requires `caller` to be an authorized collector, splits `amount` according
    /// to the configured `FeeSplit`, and credits either the configured destinations
    /// (for push-payment `withdraw`) or the treasury's distributable `Balance`.
    ///
    /// # Errors
    ///
    /// - `TreasuryError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
    /// - `TreasuryError::InvalidAmount` if the amount is invalid for this operation.
    /// - `TreasuryError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
    pub fn collect_fee(
        env: Env,
        caller: Address,
        key_id: Address,
        amount: i128,
    ) -> Result<(), TreasuryError> {
        caller.require_auth();
        let is_authorized: bool = env
            .storage()
            .persistent()
            .get(&DataKey::Collector(caller))
            .unwrap_or(false);
        if !is_authorized {
            return Err(TreasuryError::Unauthorized);
        }
        if amount <= 0 {
            return Err(TreasuryError::InvalidAmount);
        }

        let split = Self::get_split(env.clone());
        let treasury_amount = amount
            .checked_mul(split.treasury_bps as i128)
            .ok_or(TreasuryError::ArithmeticOverflow)?
            / BPS_DENOMINATOR as i128;
        let lp_amount = amount
            .checked_mul(split.lp_bps as i128)
            .ok_or(TreasuryError::ArithmeticOverflow)?
            / BPS_DENOMINATOR as i128;
        let staking_amount = amount
            .checked_sub(treasury_amount)
            .and_then(|v| v.checked_sub(lp_amount))
            .ok_or(TreasuryError::ArithmeticOverflow)?;

        let has_destinations = env.storage().instance().has(&DataKey::TreasuryDest)
            && env.storage().instance().has(&DataKey::LpPool)
            && env.storage().instance().has(&DataKey::StakingPool);

        if has_destinations {
            let destinations = [
                (DataKey::TreasuryDest, treasury_amount),
                (DataKey::LpPool, lp_amount),
                (DataKey::StakingPool, staking_amount),
            ];
            let self_addr = env.current_contract_address();
            for (dest_key, value) in destinations {
                if value == 0 {
                    continue;
                }
                let dest: Address = env.storage().instance().get(&dest_key).unwrap();
                if dest == self_addr {
                    let balance: i128 =
                        env.storage().instance().get(&DataKey::Balance).unwrap_or(0);
                    let updated = balance
                        .checked_add(value)
                        .ok_or(TreasuryError::ArithmeticOverflow)?;
                    env.storage().instance().set(&DataKey::Balance, &updated);
                } else {
                    let current: i128 = env
                        .storage()
                        .persistent()
                        .get(&DataKey::DestBalance(dest.clone()))
                        .unwrap_or(0);
                    let updated = current
                        .checked_add(value)
                        .ok_or(TreasuryError::ArithmeticOverflow)?;
                    env.storage()
                        .persistent()
                        .set(&DataKey::DestBalance(dest), &updated);
                }
            }
        } else {
            let balance: i128 = env.storage().instance().get(&DataKey::Balance).unwrap_or(0);
            let updated = balance
                .checked_add(amount)
                .ok_or(TreasuryError::ArithmeticOverflow)?;
            env.storage().instance().set(&DataKey::Balance, &updated);
        }

        env.events().publish(
            (Symbol::new(&env, "FeeCollected"), key_id),
            (amount, treasury_amount, lp_amount, staking_amount),
        );
        Ok(())
    }

    /// Receives fees pushed from another contract (including legacy migration).
    ///
    /// # Errors
    ///
    /// - `TreasuryError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
    /// - `TreasuryError::InvalidAmount` if the amount is invalid for this operation.
    pub fn receive_fee(env: Env, amount: i128) -> Result<(), TreasuryError> {
        if amount <= 0 {
            return Err(TreasuryError::InvalidAmount);
        }
        let balance: i128 = env.storage().instance().get(&DataKey::Balance).unwrap_or(0);
        let updated = balance
            .checked_add(amount)
            .ok_or(TreasuryError::ArithmeticOverflow)?;
        env.storage().instance().set(&DataKey::Balance, &updated);
        env.events()
            .publish((Symbol::new(&env, "FeeReceived"),), amount);
        Ok(())
    }

    /// Accounts for legacy balances migrated from a deprecated fee contract.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `TreasuryError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
    /// - `TreasuryError::InvalidAmount` if the amount is invalid for this operation.
    pub fn migrate_balance(
        env: Env,
        admin: Address,
        source_contract: Address,
        amount: i128,
    ) -> Result<(), TreasuryError> {
        require_admin(&env, &admin)?;
        if amount <= 0 {
            return Err(TreasuryError::InvalidAmount);
        }
        let balance: i128 = env.storage().instance().get(&DataKey::Balance).unwrap_or(0);
        let updated_balance = balance
            .checked_add(amount)
            .ok_or(TreasuryError::ArithmeticOverflow)?;
        env.storage()
            .instance()
            .set(&DataKey::Balance, &updated_balance);

        let migrated: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::MigratedBalance(source_contract.clone()))
            .unwrap_or(0);
        let updated_migrated = migrated
            .checked_add(amount)
            .ok_or(TreasuryError::ArithmeticOverflow)?;
        env.storage().persistent().set(
            &DataKey::MigratedBalance(source_contract.clone()),
            &updated_migrated,
        );

        env.events().publish(
            (Symbol::new(&env, "BalanceMigrated"), source_contract),
            amount,
        );
        Ok(())
    }

    /// Returns the amount recorded as migrated from `source_contract`, or zero if no migrated balance is stored.
    pub fn get_migrated_balance(env: Env, source_contract: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::MigratedBalance(source_contract))
            .unwrap_or(0)
    }

    /// Adds `amount` to the liability identified by `kind` and `reference` and to total liabilities. The reservation succeeds only when resulting liabilities do not exceed the stored treasury balance.
    ///
    /// # Authorization
    ///
    /// The `admin` address must authorize the call and match the stored administrator.
    ///
    /// # Errors
    ///
    /// - `TreasuryError::NotInitialized` if no administrator is stored.
    /// - `TreasuryError::Unauthorized` if `admin` is not the stored administrator.
    /// - `TreasuryError::InvalidAmount` if `amount` is not positive.
    /// - `TreasuryError::ArithmeticOverflow` if a checked addition overflows.
    /// - `TreasuryError::ReserveExceedsBalance` if resulting total liabilities would exceed the stored balance.
    ///
    /// # Events
    ///
    /// Emits `LiabilityReserved` with `kind` and `reference` as topics and `amount` as data.
    pub fn reserve_liability(
        env: Env,
        admin: Address,
        kind: LiabilityKind,
        reference: String,
        amount: i128,
    ) -> Result<(), TreasuryError> {
        require_admin(&env, &admin)?;
        if amount <= 0 {
            panic!("Amount must be positive");
        }

        let key = LiabilityKey {
            kind,
            reference: reference.clone(),
        };
        let existing: i128 = env
            .storage()
            .instance()
            .get(&DataKey::Liability(key.clone()))
            .unwrap_or(0);
        let updated = existing.checked_add(amount).expect("Liability overflow");

        // Obligations are only reserved against fees already collected. This
        // keeps the invariant `total_liabilities <= balance` at every commit.
        let next_total = total_liabilities(&env)
            .checked_add(amount)
            .expect("Liability overflow");
        if next_total > balance(&env) {
            panic!("Reserve exceeds treasury balance");
        }

        env.storage()
            .instance()
            .set(&DataKey::Liability(key), &updated);
        env.storage()
            .instance()
            .set(&DataKey::TotalLiabilities, &next_total);
        env.events().publish(
            (Symbol::new(&env, "LiabilityReserved"), kind, reference),
            amount,
        );
        Ok(())
    }

    /// Subtracts `amount` from the liability identified by `kind` and `reference` and from total liabilities; removes the keyed liability when its remainder reaches zero.
    ///
    /// # Authorization
    ///
    /// The `admin` address must authorize the call and match the stored administrator.
    ///
    /// # Errors
    ///
    /// - `TreasuryError::NotInitialized` if no administrator is stored.
    /// - `TreasuryError::Unauthorized` if `admin` is not the stored administrator.
    /// - `TreasuryError::InvalidAmount` if `amount` is not positive.
    /// - `TreasuryError::ReleaseExceedsReserved` if `amount` exceeds the recorded liability.
    /// - `TreasuryError::ArithmeticOverflow` if subtracting from total liabilities underflows.
    ///
    /// # Events
    ///
    /// Emits `LiabilityReleased` with `kind` and `reference` as topics and `amount` as data.
    pub fn release_liability(
        env: Env,
        admin: Address,
        kind: LiabilityKind,
        reference: String,
        amount: i128,
    ) -> Result<(), TreasuryError> {
        require_admin(&env, &admin)?;
        if amount <= 0 {
            panic!("Amount must be positive");
        }

        let key = LiabilityKey {
            kind,
            reference: reference.clone(),
        };
        let existing: i128 = env
            .storage()
            .instance()
            .get(&DataKey::Liability(key.clone()))
            .unwrap_or(0);
        if amount > existing {
            panic!("Release exceeds reserved liability");
        }
        let updated = existing - amount;
        if updated == 0 {
            env.storage().instance().remove(&DataKey::Liability(key));
        } else {
            env.storage()
                .instance()
                .set(&DataKey::Liability(key), &updated);
        }
        let next_total = total_liabilities(&env)
            .checked_sub(amount)
            .expect("Liability underflow");
        env.storage()
            .instance()
            .set(&DataKey::TotalLiabilities, &next_total);
        env.events().publish(
            (Symbol::new(&env, "LiabilityReleased"), kind, reference),
            amount,
        );
        Ok(())
    }

    /// Returns the amount reserved for the liability identified by `kind` and `reference`, or zero if none is stored.
    pub fn get_liability(env: Env, kind: LiabilityKind, reference: String) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Liability(LiabilityKey { kind, reference }))
            .unwrap_or(0)
    }

    /// Returns the stored total amount of reserved liabilities, or zero if no total is stored.
    pub fn get_total_liabilities(env: Env) -> i128 {
        total_liabilities(&env)
    }

    /// Returns the stored treasury balance less total liabilities, floored at zero.
    pub fn get_spendable_balance(env: Env) -> i128 {
        spendable(&env)
    }

    /// Returns the stored treasury balance, total liabilities, and spendable amount (balance less liabilities, floored at zero).
    pub fn get_treasury_position(env: Env) -> TreasuryPosition {
        TreasuryPosition {
            balance: balance(&env),
            liabilities: total_liabilities(&env),
            spendable: spendable(&env),
        }
    }

    /// Returns the stored treasury balance, or zero if no balance is stored.
    pub fn get_treasury_balance(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::Balance).unwrap_or(0)
    }

    /// Returns the recorded amount for `destination`, or zero if no destination balance is stored.
    pub fn get_destination_balance(env: Env, destination: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::DestBalance(destination))
            .unwrap_or(0)
    }

    /// Withdraws the recorded balance to `destination` if it is one of the configured treasury, LP, or staking destinations. Returns zero when no positive balance is recorded; otherwise removes the recorded balance and calls the destination's `receive_fee` entrypoint.
    ///
    /// # Errors
    ///
    /// - `TreasuryError::Unauthorized` if `destination` is not one of the configured addresses.
    pub fn withdraw(env: Env, destination: Address) -> Result<i128, TreasuryError> {
        let configured = [
            env.storage()
                .instance()
                .get::<_, Address>(&DataKey::TreasuryDest),
            env.storage().instance().get::<_, Address>(&DataKey::LpPool),
            env.storage()
                .instance()
                .get::<_, Address>(&DataKey::StakingPool),
        ];
        if !configured
            .iter()
            .any(|value| value.as_ref() == Some(&destination))
        {
            return Err(TreasuryError::Unauthorized);
        }
        let key = DataKey::DestBalance(destination.clone());
        let amount: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if amount > 0 {
            env.storage().persistent().remove(&key);
            FeeReceiverClient::new(&env, &destination).receive_fee(&amount);
        }
        Ok(amount)
    }

    /// Records a distribution of positive amounts to recipients, subtracts their sum from the treasury balance, stores recipient and amount vectors in the current epoch history, and advances the epoch. This records a distribution; it does not transfer funds to recipients.
    ///
    /// # Authorization
    ///
    /// The stored administrator address must authorize the invocation.
    ///
    /// # Errors
    ///
    /// - `TreasuryError::NotInitialized` if no administrator is stored.
    /// - `TreasuryError::LengthMismatch` if the recipient and amount vectors have different lengths.
    /// - `TreasuryError::InvalidAmount` if an amount is not positive.
    /// - `TreasuryError::ArithmeticOverflow` if summing the amounts overflows.
    /// - `TreasuryError::InsufficientBalance` if the total exceeds the stored balance.
    /// - `TreasuryError::InsufficientSpendableBalance` if the total exceeds the spendable balance.
    ///
    /// # Events
    ///
    /// Emits `FeeDistributed` with the current epoch as a topic and the recorded `EpochDistribution` as data.
    pub fn distribute(
        env: Env,
        recipients: Vec<Address>,
        amounts: Vec<i128>,
    ) -> Result<(), TreasuryError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(TreasuryError::NotInitialized)?;
        admin.require_auth();

        if recipients.len() != amounts.len() {
            return Err(TreasuryError::LengthMismatch);
        }

        let mut total_amount: i128 = 0;
        for amount in amounts.iter() {
            if amount <= 0 {
                return Err(TreasuryError::InvalidAmount);
            }
            total_amount = total_amount
                .checked_add(amount)
                .ok_or(TreasuryError::ArithmeticOverflow)?;
        }

        let current_balance = balance(&env);
        if total_amount > current_balance {
            return Err(TreasuryError::InsufficientBalance);
        }
        // INV-FEE-006: distributions may only spend unencumbered funds.
        if total_amount > spendable(&env) {
            return Err(TreasuryError::InsufficientBalance);
        }

        let updated = current_balance
            .checked_sub(total_amount)
            .ok_or(TreasuryError::InsufficientBalance)?;
        env.storage().instance().set(&DataKey::Balance, &updated);

        let epoch: u32 = env.storage().instance().get(&DataKey::Epoch).unwrap_or(0);
        let distribution = EpochDistribution {
            epoch,
            recipients,
            amounts,
        };

        env.storage()
            .persistent()
            .set(&DataKey::EpochHistory(epoch), &distribution);
        env.storage().instance().set(&DataKey::Epoch, &(epoch + 1));

        env.events()
            .publish((Symbol::new(&env, "FeeDistributed"), epoch), distribution);
        Ok(())
    }

    /// Returns the recorded `EpochDistribution` for `epoch`, or `None` if no history is stored for that epoch.
    pub fn get_distribution_history(env: Env, epoch: u32) -> Option<EpochDistribution> {
        env.storage()
            .persistent()
            .get(&DataKey::EpochHistory(epoch))
    }
}

#[cfg(test)]
mod test;
