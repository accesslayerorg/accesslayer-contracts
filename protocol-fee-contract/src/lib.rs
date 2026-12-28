#![no_std]

use common::{bps, FeeReceiverClient, FeeSplit};
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, Symbol,
};

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    SwapContract,
    Treasury,
    LpPool,
    StakingPool,
    Split,
    Balance(Address),
    TreasuryContract,
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum FeeError {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    InvalidSplit = 3,
    InvalidAmount = 4,
    ArithmeticOverflow = 5,
    Deprecated = 6,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProtocolFeeInitializedEvent {
    pub admin: Address,
    pub swap_contract: Address,
    pub treasury: Address,
    pub lp_pool: Address,
    pub staking_pool: Address,
    pub default_split: FeeSplit,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeeSplitUpdatedEvent {
    pub caller: Address,
    pub old_split: FeeSplit,
    pub new_split: FeeSplit,
}

#[contract]
pub struct ProtocolFeeContract;

fn validate_split(split: &FeeSplit) -> bool {
    bps::is_valid_bps(split.treasury_bps)
        && bps::is_valid_bps(split.lp_bps)
        && bps::is_valid_bps(split.staking_bps)
        && split
            .treasury_bps
            .checked_add(split.lp_bps)
            .and_then(|value| value.checked_add(split.staking_bps))
            == Some(bps::MAX_BPS)
}

/// Basis point share of `amount`, rejecting products that cannot be represented
/// in `i128`.
///
/// The bound check keeps the previous `amount.checked_mul(bps)` overflow
/// behaviour, so an amount that used to be rejected is still rejected; the
/// arithmetic itself now comes from the shared `common::bps` helpers, which also
/// floor the share.
fn share_of(env: &Env, amount: i128, bps_points: u32) -> Result<i128, FeeError> {
    if bps_points != 0 && amount > i128::MAX / i128::from(bps_points) {
        return Err(FeeError::ArithmeticOverflow);
    }

    bps::bps_of(env, amount, bps_points).map_err(|_| FeeError::ArithmeticOverflow)
}

fn require_admin(env: &Env, caller: &Address) -> Result<(), FeeError> {
    caller.require_auth();
    if env.storage().instance().get::<_, Address>(&DataKey::Admin) != Some(caller.clone()) {
        return Err(FeeError::Unauthorized);
    }
    Ok(())
}

#[contractimpl]
impl ProtocolFeeContract {
    /// Initializes the contract once, storing the admin, swap contract, fee destinations, and default split (5,000/2,500/2,500 basis points).
    ///
    /// # Authorization
    ///
    /// The `admin` address must authorize the invocation.
    ///
    /// # Errors
    ///
    /// - `FeeError::AlreadyInitialized` if an admin is already stored.
    ///
    /// # Events
    ///
    /// Emits the initialization event with topic `init` and a `ProtocolFeeInitializedEvent` payload.
    pub fn initialize(
        env: Env,
        admin: Address,
        swap_contract: Address,
        treasury: Address,
        lp_pool: Address,
        staking_pool: Address,
    ) -> Result<(), FeeError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(FeeError::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::SwapContract, &swap_contract);
        env.storage().instance().set(&DataKey::Treasury, &treasury);
        env.storage().instance().set(&DataKey::LpPool, &lp_pool);
        env.storage()
            .instance()
            .set(&DataKey::StakingPool, &staking_pool);
        let default_split = FeeSplit {
            treasury_bps: 5_000,
            lp_bps: 2_500,
            staking_bps: 2_500,
        };
        env.storage()
            .instance()
            .set(&DataKey::Split, &default_split);
        common::events::publish_init(
            &env,
            &admin,
            ProtocolFeeInitializedEvent {
                admin: admin.clone(),
                swap_contract,
                treasury,
                lp_pool,
                staking_pool,
                default_split,
            },
        );
        Ok(())
    }

    /// Validates and stores a new fee split whose components sum to 10,000 basis points and are each at most 10,000.
    ///
    /// # Authorization
    ///
    /// The `caller` must authorize the invocation and be the configured admin.
    ///
    /// # Errors
    ///
    /// - `FeeError::Unauthorized` if `caller` is not the configured admin.
    /// - `FeeError::InvalidSplit` if the split is invalid.
    ///
    /// # Events
    ///
    /// Emits the `split_upd` configuration-change event with the old and new split.
    pub fn set_split(env: Env, caller: Address, split: FeeSplit) -> Result<(), FeeError> {
        require_admin(&env, &caller)?;
        if !validate_split(&split) {
            return Err(FeeError::InvalidSplit);
        }
        let old_split: FeeSplit =
            env.storage()
                .instance()
                .get(&DataKey::Split)
                .unwrap_or(FeeSplit {
                    treasury_bps: 5_000,
                    lp_bps: 2_500,
                    staking_bps: 2_500,
                });
        env.storage().instance().set(&DataKey::Split, &split);
        common::events::publish_config_change(
            &env,
            symbol_short!("split_upd"),
            caller.clone(),
            FeeSplitUpdatedEvent {
                caller,
                old_split,
                new_split: split,
            },
        );
        Ok(())
    }

    #[deprecated(note = "Consolidated into TreasuryContract::collect_fee")]
    /// Legacy entrypoint that allocates a positive fee among the configured treasury, LP, and staking destinations and records the resulting balances. The staking share receives the remainder after the treasury and LP shares. It is deprecated after a treasury contract is configured.
    ///
    /// # Authorization
    ///
    /// Unless disabled by migration, the `caller` must authorize the invocation and equal the configured swap contract.
    ///
    /// # Errors
    ///
    /// - `FeeError::Deprecated` if a treasury contract has been configured.
    /// - `FeeError::Unauthorized` if the configured swap contract or a fee destination is missing, or `caller` is not the swap contract.
    /// - `FeeError::InvalidAmount` if `amount` is not positive.
    /// - `FeeError::InvalidSplit` if no fee split is stored.
    /// - `FeeError::ArithmeticOverflow` if share calculation or balance accumulation overflows.
    ///
    /// # Events
    ///
    /// Emits `FeeCollected` with `key_id` in the topics and the amount and allocated shares as data.
    pub fn collect_fee(
        env: Env,
        caller: Address,
        key_id: Address,
        amount: i128,
    ) -> Result<(), FeeError> {
        if env.storage().instance().has(&DataKey::TreasuryContract) {
            return Err(FeeError::Deprecated);
        }
        caller.require_auth();
        let swap_contract: Address = env
            .storage()
            .instance()
            .get(&DataKey::SwapContract)
            .ok_or(FeeError::Unauthorized)?;
        if caller != swap_contract {
            return Err(FeeError::Unauthorized);
        }
        if amount <= 0 {
            return Err(FeeError::InvalidAmount);
        }
        let split: FeeSplit = env
            .storage()
            .instance()
            .get(&DataKey::Split)
            .ok_or(FeeError::InvalidSplit)?;
        // Fee legs floor their share, exactly as the previous inline maths did.
        let treasury_amount = share_of(&env, amount, split.treasury_bps)?;
        let lp_amount = share_of(&env, amount, split.lp_bps)?;
        let staking_amount = amount
            .checked_sub(treasury_amount)
            .and_then(|value| value.checked_sub(lp_amount))
            .ok_or(FeeError::ArithmeticOverflow)?;
        let destinations: [(DataKey, i128); 3] = [
            (DataKey::Treasury, treasury_amount),
            (DataKey::LpPool, lp_amount),
            (DataKey::StakingPool, staking_amount),
        ];
        for (destination_key, value) in destinations {
            let destination: Address = env
                .storage()
                .instance()
                .get(&destination_key)
                .ok_or(FeeError::Unauthorized)?;
            let current: i128 = env
                .storage()
                .persistent()
                .get(&DataKey::Balance(destination.clone()))
                .unwrap_or(0);
            let updated = current
                .checked_add(value)
                .ok_or(FeeError::ArithmeticOverflow)?;
            env.storage()
                .persistent()
                .set(&DataKey::Balance(destination), &updated);
        }
        env.events().publish(
            (Symbol::new(&env, "FeeCollected"), key_id),
            (amount, treasury_amount, lp_amount, staking_amount),
        );
        Ok(())
    }

    /// Returns the stored balance for `destination`, or `0` if no balance is stored.
    pub fn get_balance(env: Env, destination: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(destination))
            .unwrap_or(0)
    }

    /// Returns the recorded balance for a configured treasury, LP, or staking destination. A positive balance is removed from storage and sent to the destination through `receive_fee`; a zero or negative balance is returned without removal or a receiver call.
    ///
    /// # Errors
    ///
    /// - `FeeError::Unauthorized` if `destination` is not a configured fee destination.
    ///
    /// # Events
    ///
    /// Emits the `withdrawn` event only when a positive balance is sent successfully.
    pub fn withdraw(env: Env, destination: Address) -> Result<i128, FeeError> {
        let configured = [
            env.storage()
                .instance()
                .get::<_, Address>(&DataKey::Treasury),
            env.storage().instance().get::<_, Address>(&DataKey::LpPool),
            env.storage()
                .instance()
                .get::<_, Address>(&DataKey::StakingPool),
        ];
        if !configured
            .iter()
            .any(|value| value.as_ref() == Some(&destination))
        {
            return Err(FeeError::Unauthorized);
        }
        let key = DataKey::Balance(destination.clone());
        let amount: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if amount > 0 {
            env.storage().persistent().remove(&key);
            FeeReceiverClient::new(&env, &destination).receive_fee(&amount);
            common::events::publish_event(
                &env,
                symbol_short!("withdrawn"),
                destination.clone(),
                amount,
            );
        }
        Ok(amount)
    }

    /// Migrates all remaining destination balances to the canonical `TreasuryContract`
    /// and disables future `collect_fee` calls on this legacy contract.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `FeeError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
    pub fn migrate_to_treasury(
        env: Env,
        caller: Address,
        treasury_contract: Address,
    ) -> Result<i128, FeeError> {
        require_admin(&env, &caller)?;
        let keys = [DataKey::Treasury, DataKey::LpPool, DataKey::StakingPool];
        let mut total: i128 = 0;
        for key in keys {
            if let Some(dest) = env.storage().instance().get::<_, Address>(&key) {
                let bal_key = DataKey::Balance(dest);
                let bal: i128 = env.storage().persistent().get(&bal_key).unwrap_or(0);
                if bal > 0 {
                    total = total.checked_add(bal).ok_or(FeeError::ArithmeticOverflow)?;
                    env.storage().persistent().remove(&bal_key);
                }
            }
        }
        env.storage()
            .instance()
            .set(&DataKey::TreasuryContract, &treasury_contract);
        if total > 0 {
            FeeReceiverClient::new(&env, &treasury_contract).receive_fee(&total);
        }
        env.events().publish(
            (Symbol::new(&env, "MigratedToTreasury"), treasury_contract),
            total,
        );
        Ok(total)
    }
}

#[cfg(test)]
mod test {
    use super::{FeeError, FeeSplit, ProtocolFeeContract, ProtocolFeeContractClient};
    use soroban_sdk::{contract, contractimpl, testutils::Address as _, Address, Env};

    #[contract]
    struct MockReceiver;

    #[contractimpl]
    impl MockReceiver {
        pub fn receive_fee(_env: Env, _amount: i128) {}
    }

    // Invariant: INV-FEE-002 (collected amount is fully conserved).
    #[test]
    fn collects_default_split_and_withdraws_to_destinations() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let swapper = Address::generate(&env);
        let treasury = env.register(MockReceiver, ());
        let lp = env.register(MockReceiver, ());
        let staking = env.register(MockReceiver, ());
        let contract_id = env.register(ProtocolFeeContract, ());
        let client = ProtocolFeeContractClient::new(&env, &contract_id);
        client.initialize(&admin, &swapper, &treasury, &lp, &staking);

        let key_id = Address::generate(&env);
        #[allow(deprecated)]
        client.collect_fee(&swapper, &key_id, &101);
        assert_eq!(client.get_balance(&treasury), 50);
        assert_eq!(client.get_balance(&lp), 25);
        assert_eq!(client.get_balance(&staking), 26);
        assert_eq!(client.withdraw(&treasury), 50);
        assert_eq!(client.get_balance(&treasury), 0);
    }

    // Invariant: INV-FEE-001 (split components sum to 10,000 bps).
    #[test]
    fn rejects_invalid_split_and_untrusted_collector() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let swapper = Address::generate(&env);
        let treasury = env.register(MockReceiver, ());
        let lp = env.register(MockReceiver, ());
        let staking = env.register(MockReceiver, ());
        let contract_id = env.register(ProtocolFeeContract, ());
        let client = ProtocolFeeContractClient::new(&env, &contract_id);
        client.initialize(&admin, &swapper, &treasury, &lp, &staking);
        let invalid_split = FeeSplit {
            treasury_bps: 5_000,
            lp_bps: 3_000,
            staking_bps: 3_000,
        };
        assert_eq!(
            client.try_set_split(&admin, &invalid_split),
            Err(Ok(FeeError::InvalidSplit))
        );
        let other = Address::generate(&env);
        let key_id = Address::generate(&env);
        #[allow(deprecated)]
        let res = client.try_collect_fee(&other, &key_id, &100);
        assert_eq!(res, Err(Ok(FeeError::Unauthorized)));
    }

    // Invariant: INV-FEE-003 (withdrawals are destination-bound).
    #[test]
    fn invariant_fee_003_withdraw_rejects_unconfigured_destination() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let swapper = Address::generate(&env);
        let treasury = env.register(MockReceiver, ());
        let lp = env.register(MockReceiver, ());
        let staking = env.register(MockReceiver, ());
        let contract_id = env.register(ProtocolFeeContract, ());
        let client = ProtocolFeeContractClient::new(&env, &contract_id);
        client.initialize(&admin, &swapper, &treasury, &lp, &staking);

        let key_id = Address::generate(&env);
        #[allow(deprecated)]
        client.collect_fee(&swapper, &key_id, &100);

        let outsider = Address::generate(&env);
        assert_eq!(
            client.try_withdraw(&outsider),
            Err(Ok(FeeError::Unauthorized))
        );
        assert_eq!(client.get_balance(&treasury), 50);
        assert_eq!(client.get_balance(&lp), 25);
        assert_eq!(client.get_balance(&staking), 25);

        assert_eq!(client.withdraw(&treasury), 50);
        assert_eq!(client.get_balance(&treasury), 0);
    }

    #[test]
    fn migrates_balances_to_treasury_and_deprecates_collect_fee() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let swapper = Address::generate(&env);
        let treasury_dest = env.register(MockReceiver, ());
        let lp = env.register(MockReceiver, ());
        let staking = env.register(MockReceiver, ());
        let canonical_treasury = env.register(MockReceiver, ());

        let contract_id = env.register(ProtocolFeeContract, ());
        let client = ProtocolFeeContractClient::new(&env, &contract_id);
        client.initialize(&admin, &swapper, &treasury_dest, &lp, &staking);

        let key_id = Address::generate(&env);
        #[allow(deprecated)]
        client.collect_fee(&swapper, &key_id, &1_000);

        let migrated = client.migrate_to_treasury(&admin, &canonical_treasury);
        assert_eq!(migrated, 1_000);
        assert_eq!(client.get_balance(&treasury_dest), 0);
        assert_eq!(client.get_balance(&lp), 0);
        assert_eq!(client.get_balance(&staking), 0);

        #[allow(deprecated)]
        let post_migration = client.try_collect_fee(&swapper, &key_id, &100);
        assert_eq!(post_migration, Err(Ok(FeeError::Deprecated)));
    }

    #[test]
    fn emits_events_on_init_split_update_and_withdraw_and_none_on_failure() {
        use super::{FeeSplitUpdatedEvent, ProtocolFeeInitializedEvent};
        use soroban_sdk::{symbol_short, testutils::Events, Symbol, TryFromVal};

        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let swapper = Address::generate(&env);
        let rogue = Address::generate(&env);
        let treasury = env.register(MockReceiver, ());
        let lp = env.register(MockReceiver, ());
        let staking = env.register(MockReceiver, ());

        let contract_id = env.register(ProtocolFeeContract, ());
        let client = ProtocolFeeContractClient::new(&env, &contract_id);
        client.initialize(&admin, &swapper, &treasury, &lp, &staking);

        let init_events = env.events().all();
        assert_eq!(init_events.len(), 1);
        let (_, ti, di) = init_events.get(0).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &ti.get(0).unwrap()),
            Ok(symbol_short!("init"))
        );
        let init_payload = ProtocolFeeInitializedEvent::try_from_val(&env, &di).unwrap();
        assert_eq!(init_payload.admin, admin);
        assert_eq!(init_payload.default_split.treasury_bps, 5_000);

        // Failed re-initialize emits no event.
        assert_eq!(
            client.try_initialize(&admin, &swapper, &treasury, &lp, &staking),
            Err(Ok(FeeError::AlreadyInitialized))
        );
        assert_eq!(env.events().all().len(), 0);

        // Valid set_split emits old & new split.
        let new_split = FeeSplit {
            treasury_bps: 6_000,
            lp_bps: 2_000,
            staking_bps: 2_000,
        };
        client.set_split(&admin, &new_split);
        let split_events = env.events().all();
        assert_eq!(split_events.len(), 1);
        let (_, ts, ds) = split_events.get(0).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &ts.get(0).unwrap()),
            Ok(symbol_short!("split_upd"))
        );
        let split_payload = FeeSplitUpdatedEvent::try_from_val(&env, &ds).unwrap();
        assert_eq!(split_payload.old_split, init_payload.default_split);
        assert_eq!(split_payload.new_split, new_split);

        // Invalid split emits no event.
        let bad_split = FeeSplit {
            treasury_bps: 9_000,
            lp_bps: 2_000,
            staking_bps: 0,
        };
        assert_eq!(
            client.try_set_split(&admin, &bad_split),
            Err(Ok(FeeError::InvalidSplit))
        );
        assert_eq!(env.events().all().len(), 0);

        // Collect fee then withdraw emits FeeCollected & withdrawn.
        let key_id = Address::generate(&env);
        #[allow(deprecated)]
        client.collect_fee(&swapper, &key_id, &100);
        let collect_events = env.events().all();
        assert_eq!(collect_events.len(), 1);

        assert_eq!(client.withdraw(&treasury), 60);
        let withdraw_events = env.events().all();
        assert_eq!(withdraw_events.len(), 1);
        let (_, tw, dw) = withdraw_events.get(0).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &tw.get(0).unwrap()),
            Ok(symbol_short!("withdrawn"))
        );
        assert_eq!(i128::try_from_val(&env, &dw), Ok(60));

        // Unauthorized withdraw emits no event.
        assert_eq!(client.try_withdraw(&rogue), Err(Ok(FeeError::Unauthorized)));
        assert_eq!(env.events().all().len(), 0);
    }
}

/// Equivalence checks for the shared `common::bps` conversion (#1480): the fee
/// legs must keep matching the inline `amount * bps / MAX_BPS` formula they
/// replaced, including its overflow rejection.
#[cfg(test)]
mod bps_equivalence_tests {
    use super::*;

    const SHARES: [u32; 7] = [0, 1, 250, 333, 2_500, 5_000, bps::MAX_BPS];

    #[test]
    fn fee_legs_match_the_legacy_formula() {
        let env = Env::default();
        for amount in [0i128, 1, 999, 12_345, 987_654_321, i128::MAX / 20_000] {
            for bps_points in SHARES {
                let expected = amount * i128::from(bps_points) / i128::from(bps::MAX_BPS);
                assert_eq!(share_of(&env, amount, bps_points), Ok(expected));
            }
        }
    }

    #[test]
    fn shares_whose_product_overflowed_i128_still_error() {
        let env = Env::default();
        assert_eq!(
            share_of(&env, i128::MAX, bps::MAX_BPS),
            Err(FeeError::ArithmeticOverflow)
        );
        assert_eq!(
            share_of(&env, i128::MAX, 1),
            Ok(i128::MAX / i128::from(bps::MAX_BPS))
        );
    }
}
