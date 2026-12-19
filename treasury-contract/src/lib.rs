#![no_std]

use common::{FeeReceiverClient, FeeSplit};
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, Symbol, Vec,
};

pub const BPS_DENOMINATOR: u32 = 10_000;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Balance,
    Epoch,
    EpochHistory(u32),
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
    Collector(Address),
    TreasuryDest,
    LpPool,
    StakingPool,
    Split,
    DestBalance(Address),
    MigratedBalance(Address),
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

fn require_admin(env: &Env, admin: &Address) {
    admin.require_auth();
    let stored: Address = env
        .storage()
        .instance()
        .get(&DataKey::Admin)
        .expect("Not initialized");
    if &stored != admin {
        panic!("Unauthorized");
    }
}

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
    pub fn initialize(env: Env, admin: Address) -> Result<(), TreasuryError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(TreasuryError::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Balance, &0i128);
        env.storage().instance().set(&DataKey::Epoch, &0u32);
        env.storage().instance().set(&DataKey::TotalLiabilities, &0i128);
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

    pub fn is_collector(env: Env, collector: Address) -> bool {
        env.storage()
            .persistent()
            .get(&DataKey::Collector(collector))
            .unwrap_or(false)
    }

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

    pub fn set_split(env: Env, admin: Address, split: FeeSplit) -> Result<(), TreasuryError> {
        require_admin(&env, &admin)?;
        if !validate_split(&split) {
            return Err(TreasuryError::InvalidSplit);
        }
        env.storage().instance().set(&DataKey::Split, &split);
        Ok(())
    }

    pub fn get_split(env: Env) -> FeeSplit {
        env.storage().instance().get(&DataKey::Split).unwrap_or(FeeSplit {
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

        let current = balance(&env);
        let updated = current.checked_add(amount).expect("Balance overflow");
        env.storage().instance().set(&DataKey::Balance, &updated);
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
                    let balance: i128 = env.storage().instance().get(&DataKey::Balance).unwrap_or(0);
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

        env.events()
            .publish((Symbol::new(&env, "BalanceMigrated"), source_contract), amount);
        Ok(())
    }

    pub fn get_migrated_balance(env: Env, source_contract: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::MigratedBalance(source_contract))
            .unwrap_or(0)
    }

    /// Reserves `amount` against collected fees for an already-incurred
    /// obligation. Reserved funds are excluded from `spendable` immediately.
    pub fn reserve_liability(
        env: Env,
        admin: Address,
        kind: LiabilityKind,
        reference: String,
        amount: i128,
    ) {
        require_admin(&env, &admin);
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
            (
                Symbol::new(&env, "LiabilityReserved"),
                kind,
                reference,
            ),
            amount,
        );
    }

    /// Releases a reservation only after the obligation has been settled from
    /// another account or cancelled. On a failed transfer the reservation must
    /// be left in place so the funds remain protected for a retry.
    pub fn release_liability(
        env: Env,
        admin: Address,
        kind: LiabilityKind,
        reference: String,
        amount: i128,
    ) {
        require_admin(&env, &admin);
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
            env.storage()
                .instance()
                .remove(&DataKey::Liability(key));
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
    }

    pub fn get_liability(env: Env, kind: LiabilityKind, reference: String) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Liability(LiabilityKey { kind, reference }))
            .unwrap_or(0)
    }

    pub fn get_total_liabilities(env: Env) -> i128 {
        total_liabilities(&env)
    }

    pub fn get_spendable_balance(env: Env) -> i128 {
        spendable(&env)
    }

    /// Single reconciliation view so quote, execution, and read APIs can all
    /// agree on the same amounts without recomputing them differently.
    pub fn get_treasury_position(env: Env) -> TreasuryPosition {
        TreasuryPosition {
            balance: balance(&env),
            liabilities: total_liabilities(&env),
            spendable: spendable(&env),
        }
    }

    pub fn get_treasury_balance(env: Env) -> i128 {
        balance(&env)
    }

    pub fn get_destination_balance(env: Env, destination: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::DestBalance(destination))
            .unwrap_or(0)
    }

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
                .expect("Distribution overflow");
        }

        let current_balance = balance(&env);
        if total_amount > current_balance {
            panic!("Insufficient balance");
                .ok_or(TreasuryError::ArithmeticOverflow)?;
        }

        let mut balance: i128 = env.storage().instance().get(&DataKey::Balance).unwrap_or(0);
        if total_amount > balance {
            return Err(TreasuryError::InsufficientBalance);
        }
        // INV-FEE-006: distributions may only spend unencumbered funds.
        if total_amount > spendable(&env) {
            panic!("Insufficient spendable balance");
        }

        let updated = current_balance
            .checked_sub(total_amount)
            .expect("Insufficient balance");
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

    pub fn get_distribution_history(env: Env, epoch: u32) -> Option<EpochDistribution> {
        env.storage()
            .persistent()
            .get(&DataKey::EpochHistory(epoch))
    }
}

#[cfg(test)]
mod test;
