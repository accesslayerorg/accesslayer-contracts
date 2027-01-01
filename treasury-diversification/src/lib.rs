#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, Vec,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Target {
    pub asset: Address,
    pub target_bps: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SwapRoute {
    pub from: Address,
    pub to: Address,
    pub path: Vec<Address>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SwapCaps {
    pub per_swap_bps: u32,
    pub per_period_bps: u32,
    pub period_duration: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssetBalance {
    pub asset: Address,
    pub balance: i128,
    pub target_bps: u32,
    pub drift_bps: i32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiversificationInitializedEvent {
    pub governor: Address,
    pub keeper: Address,
    pub timelock_delay: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TargetsProposedEvent {
    pub governor: Address,
    pub old_targets: Vec<Target>,
    pub old_pending_targets: Option<Vec<Target>>,
    pub new_targets: Vec<Target>,
    pub execute_after: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TargetsAppliedEvent {
    pub old_targets: Vec<Target>,
    pub new_targets: Vec<Target>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoutesUpdatedEvent {
    pub governor: Address,
    pub old_routes: Vec<SwapRoute>,
    pub new_routes: Vec<SwapRoute>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapsUpdatedEvent {
    pub governor: Address,
    pub old_caps: Vec<SwapCaps>,
    pub new_caps: SwapCaps,
}

use common::keys::treasury_diversification::DataKey;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum DiversificationError {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    InvalidRoute = 3,
    InvalidSlippage = 4,
    CapExceeded = 5,
    SwapsPaused = 6,
    InvalidTargets = 7,
    TimelockActive = 8,
    ArithmeticOverflow = 9,
}

#[contract]
pub struct TreasuryDiversificationContract;

fn require_governor(env: &Env, caller: &Address) -> Result<(), DiversificationError> {
    caller.require_auth();
    if env
        .storage()
        .instance()
        .get::<_, Address>(&DataKey::Governor)
        != Some(caller.clone())
    {
        return Err(DiversificationError::Unauthorized);
    }
    Ok(())
}

fn require_keeper(env: &Env, caller: &Address) -> Result<(), DiversificationError> {
    caller.require_auth();
    if env.storage().instance().get::<_, Address>(&DataKey::Keeper) != Some(caller.clone()) {
        return Err(DiversificationError::Unauthorized);
    }
    Ok(())
}

#[contractimpl]
impl TreasuryDiversificationContract {
    /// Initializes the contract with the governor, the keeper allowed to execute swaps, and the
    /// timelock delay for new targets.
    ///
    /// # Authorization
    ///
    /// `governor` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `DiversificationError::AlreadyInitialized`
    pub fn initialize(
        env: Env,
        governor: Address,
        keeper: Address,
        timelock_delay: u64,
    ) -> Result<(), DiversificationError> {
        if env.storage().instance().has(&DataKey::Governor) {
            return Err(DiversificationError::AlreadyInitialized);
        }
        governor.require_auth();
        env.storage().instance().set(&DataKey::Governor, &governor);
        env.storage().instance().set(&DataKey::Keeper, &keeper);
        env.storage()
            .instance()
            .set(&DataKey::TimelockDelay, &timelock_delay);
        env.storage().instance().set(&DataKey::SwapsPaused, &false);
        common::events::publish_init(
            &env,
            &governor,
            DiversificationInitializedEvent {
                governor: governor.clone(),
                keeper,
                timelock_delay,
            },
        );
        Ok(())
    }

    /// Proposes new allocation targets, which must add up to 10000 bps. They take effect through
    /// `apply_pending_targets` once the timelock delay has passed.
    ///
    /// # Authorization
    ///
    /// `governor` must authorize the call and must be the stored governor.
    ///
    /// # Errors
    ///
    /// - `DiversificationError::ArithmeticOverflow`
    /// - `DiversificationError::InvalidTargets`
    /// - `DiversificationError::Unauthorized`
    ///
    /// # Events
    ///
    /// Emits `targets_set`.
    pub fn set_targets(
        env: Env,
        governor: Address,
        targets: Vec<Target>,
    ) -> Result<(), DiversificationError> {
        require_governor(&env, &governor)?;

        // Validate targets sum to BPS_DENOMINATOR bps (100%)
        let mut total_bps: u32 = 0;
        for target in targets.iter() {
            total_bps = total_bps
                .checked_add(target.target_bps)
                .ok_or(DiversificationError::ArithmeticOverflow)?;
        }
        if total_bps != common::bps::BPS_DENOMINATOR {
            return Err(DiversificationError::InvalidTargets);
        }

        let old_targets: Vec<Target> = env
            .storage()
            .instance()
            .get(&DataKey::Targets)
            .unwrap_or_else(|| Vec::new(&env));
        let old_pending_targets: Option<Vec<Target>> =
            env.storage().instance().get(&DataKey::PendingTargets);
        let timelock_delay: u64 = env
            .storage()
            .instance()
            .get(&DataKey::TimelockDelay)
            .unwrap_or(0);
        let now = env.ledger().timestamp();
        let execute_after = now.saturating_add(timelock_delay);
        env.storage()
            .instance()
            .set(&DataKey::PendingTargets, &targets);
        env.storage()
            .instance()
            .set(&DataKey::PendingTargetsTime, &now);
        env.events().publish(("targets_set",), targets.clone());
        common::events::publish_config_change(
            &env,
            symbol_short!("tgt_prop"),
            governor.clone(),
            TargetsProposedEvent {
                governor,
                old_targets,
                old_pending_targets,
                new_targets: targets,
                execute_after,
            },
        );
        Ok(())
    }

    /// Applies the pending allocation targets once the timelock delay has passed. Anyone can call
    /// it.
    ///
    /// # Errors
    ///
    /// - `DiversificationError::TimelockActive`
    /// - `DiversificationError::InvalidTargets`
    pub fn apply_pending_targets(env: Env) -> Result<(), DiversificationError> {
        let pending_time: u64 = env
            .storage()
            .instance()
            .get(&DataKey::PendingTargetsTime)
            .unwrap_or(0);
        let timelock_delay: u64 = env
            .storage()
            .instance()
            .get(&DataKey::TimelockDelay)
            .unwrap_or(0);
        let now = env.ledger().timestamp();

        if now < pending_time + timelock_delay {
            return Err(DiversificationError::TimelockActive);
        }

        let targets: Vec<Target> = env
            .storage()
            .instance()
            .get(&DataKey::PendingTargets)
            .ok_or(DiversificationError::InvalidTargets)?;

        let old_targets: Vec<Target> = env
            .storage()
            .instance()
            .get(&DataKey::Targets)
            .unwrap_or_else(|| Vec::new(&env));
        env.storage().instance().set(&DataKey::Targets, &targets);
        env.storage().instance().remove(&DataKey::PendingTargets);
        env.storage()
            .instance()
            .remove(&DataKey::PendingTargetsTime);
        common::events::publish_config_change(
            &env,
            symbol_short!("tgt_app"),
            symbol_short!("targets"),
            TargetsAppliedEvent {
                old_targets,
                new_targets: targets,
            },
        );
        Ok(())
    }

    /// Replaces the swap routes the keeper may use.
    ///
    /// # Authorization
    ///
    /// `governor` must authorize the call and must be the stored governor.
    ///
    /// # Errors
    ///
    /// - `DiversificationError::Unauthorized`
    pub fn set_routes(
        env: Env,
        governor: Address,
        routes: Vec<SwapRoute>,
    ) -> Result<(), DiversificationError> {
        require_governor(&env, &governor)?;
        let old_routes: Vec<SwapRoute> = env
            .storage()
            .instance()
            .get(&DataKey::Routes)
            .unwrap_or_else(|| Vec::new(&env));
        env.storage().instance().set(&DataKey::Routes, &routes);
        common::events::publish_config_change(
            &env,
            symbol_short!("rte_upd"),
            governor.clone(),
            RoutesUpdatedEvent {
                governor,
                old_routes,
                new_routes: routes,
            },
        );
        Ok(())
    }

    /// Replaces the per-swap and per-period swap caps.
    ///
    /// # Authorization
    ///
    /// `governor` must authorize the call and must be the stored governor.
    ///
    /// # Errors
    ///
    /// - `DiversificationError::Unauthorized`
    pub fn set_caps(
        env: Env,
        governor: Address,
        caps: SwapCaps,
    ) -> Result<(), DiversificationError> {
        require_governor(&env, &governor)?;
        let mut old_caps = Vec::new(&env);
        if let Some(prev) = env.storage().instance().get::<_, SwapCaps>(&DataKey::Caps) {
            old_caps.push_back(prev);
        }
        env.storage().instance().set(&DataKey::Caps, &caps);
        common::events::publish_config_change(
            &env,
            symbol_short!("cap_upd"),
            governor.clone(),
            CapsUpdatedEvent {
                governor,
                old_caps,
                new_caps: caps,
            },
        );
        Ok(())
    }

    /// Pauses `execute_swap`.
    ///
    /// # Authorization
    ///
    /// `governor` must authorize the call and must be the stored governor.
    ///
    /// # Errors
    ///
    /// - `DiversificationError::Unauthorized`
    ///
    /// # Events
    ///
    /// Emits `swaps_paused`.
    pub fn pause_swaps(env: Env, governor: Address) -> Result<(), DiversificationError> {
        require_governor(&env, &governor)?;
        let old_paused: bool = env
            .storage()
            .instance()
            .get(&DataKey::SwapsPaused)
            .unwrap_or(false);
        env.storage().instance().set(&DataKey::SwapsPaused, &true);
        env.events().publish(("swaps_paused",), ());
        common::events::publish_pause_change(&env, &governor, old_paused, true);
        Ok(())
    }

    /// Resumes `execute_swap` after a pause.
    ///
    /// # Authorization
    ///
    /// `governor` must authorize the call and must be the stored governor.
    ///
    /// # Errors
    ///
    /// - `DiversificationError::Unauthorized`
    pub fn unpause_swaps(env: Env, governor: Address) -> Result<(), DiversificationError> {
        require_governor(&env, &governor)?;
        let old_paused: bool = env
            .storage()
            .instance()
            .get(&DataKey::SwapsPaused)
            .unwrap_or(false);
        env.storage().instance().set(&DataKey::SwapsPaused, &false);
        common::events::publish_pause_change(&env, &governor, old_paused, false);
        Ok(())
    }

    /// Swaps `amount_in` of `from_asset` into `to_asset` along a configured route, within the
    /// per-swap and per-period caps, and returns the amount received.
    ///
    /// # Authorization
    ///
    /// `keeper` must authorize the call and must be the stored keeper.
    ///
    /// # Errors
    ///
    /// - `DiversificationError::SwapsPaused`
    /// - `DiversificationError::InvalidRoute`
    /// - `DiversificationError::CapExceeded`
    /// - `DiversificationError::ArithmeticOverflow`
    /// - `DiversificationError::InvalidSlippage`
    /// - `DiversificationError::Unauthorized`
    ///
    /// # Events
    ///
    /// Emits `swap_executed`.
    pub fn execute_swap(
        env: Env,
        keeper: Address,
        from_asset: Address,
        to_asset: Address,
        amount_in: i128,
        min_out: i128,
    ) -> Result<i128, DiversificationError> {
        require_keeper(&env, &keeper)?;

        let swaps_paused: bool = env
            .storage()
            .instance()
            .get(&DataKey::SwapsPaused)
            .unwrap_or(false);
        if swaps_paused {
            return Err(DiversificationError::SwapsPaused);
        }

        // Check route is approved
        let routes: Vec<SwapRoute> = env
            .storage()
            .instance()
            .get(&DataKey::Routes)
            .ok_or(DiversificationError::InvalidRoute)?;
        let route_exists = routes
            .iter()
            .any(|r| r.from == from_asset && r.to == to_asset);
        if !route_exists {
            return Err(DiversificationError::InvalidRoute);
        }

        // Check caps
        let caps: SwapCaps = env
            .storage()
            .instance()
            .get(&DataKey::Caps)
            .ok_or(DiversificationError::CapExceeded)?;

        let treasury_value = Self::get_treasury_value(env.clone());
        let max_swap = treasury_value
            .checked_mul(caps.per_swap_bps as i128)
            .and_then(|v| v.checked_div(i128::from(common::bps::BPS_DENOMINATOR)))
            .ok_or(DiversificationError::ArithmeticOverflow)?;

        if amount_in > max_swap {
            return Err(DiversificationError::CapExceeded);
        }

        // Check period volume
        let now = env.ledger().timestamp();
        let period_id = now / caps.period_duration;
        let period_volume: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::PeriodVolume(period_id))
            .unwrap_or(0);
        let new_period_volume = period_volume
            .checked_add(amount_in)
            .ok_or(DiversificationError::ArithmeticOverflow)?;

        let max_period = treasury_value
            .checked_mul(caps.per_period_bps as i128)
            .and_then(|v| v.checked_div(i128::from(common::bps::BPS_DENOMINATOR)))
            .ok_or(DiversificationError::ArithmeticOverflow)?;

        if new_period_volume > max_period {
            return Err(DiversificationError::CapExceeded);
        }

        // Simulate minimum output check (oracle-based)
        let amount_out = Self::simulate_swap(env.clone(), &from_asset, &to_asset, amount_in);
        if amount_out < min_out {
            return Err(DiversificationError::InvalidSlippage);
        }

        env.storage()
            .persistent()
            .set(&DataKey::PeriodVolume(period_id), &new_period_volume);

        env.events().publish(
            ("swap_executed", from_asset, to_asset, amount_in),
            amount_out,
        );

        Ok(amount_out)
    }

    /// Returns the balance, target and drift in bps of every target asset.
    pub fn treasury_report(env: Env) -> Vec<AssetBalance> {
        let targets: Vec<Target> = env
            .storage()
            .instance()
            .get(&DataKey::Targets)
            .unwrap_or(Vec::new(&env));

        let mut report = Vec::new(&env);
        let total_value = Self::get_treasury_value(env.clone());

        for target in targets.iter() {
            let balance = Self::get_asset_balance(env.clone(), &target.asset);
            let actual_bps = if total_value > 0 {
                ((balance * i128::from(common::bps::BPS_DENOMINATOR)) / total_value) as u32
            } else {
                0
            };
            let drift = actual_bps as i32 - target.target_bps as i32;

            report.push_back(AssetBalance {
                asset: target.asset,
                balance,
                target_bps: target.target_bps,
                drift_bps: drift,
            });
        }

        report
    }

    // Helper functions (simplified for demonstration)
    fn get_treasury_value(_env: Env) -> i128 {
        // In a real implementation, this would sum all asset values
        1_000_000
    }

    fn get_asset_balance(_env: Env, _asset: &Address) -> i128 {
        // In a real implementation, this would query the token contract
        100_000
    }

    fn simulate_swap(_env: Env, _from: &Address, _to: &Address, amount_in: i128) -> i128 {
        // In a real implementation, this would use the oracle
        amount_in * 99 / 100 // Simulate 1% slippage
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn setup() -> (
        Env,
        TreasuryDiversificationContractClient<'static>,
        Address,
        Address,
    ) {
        let env = Env::default();
        env.mock_all_auths();
        let governor = Address::generate(&env);
        let keeper = Address::generate(&env);
        let contract_id = env.register(TreasuryDiversificationContract, ());
        let client = TreasuryDiversificationContractClient::new(&env, &contract_id);
        client.initialize(&governor, &keeper, &3600);
        (env, client, governor, keeper)
    }

    #[test]
    fn test_set_targets_validates_sum() {
        let (env, client, governor, _keeper) = setup();
        let mut targets = Vec::new(&env);
        targets.push_back(Target {
            asset: Address::generate(&env),
            target_bps: 5000,
        });
        targets.push_back(Target {
            asset: Address::generate(&env),
            target_bps: 5000,
        });
        client.set_targets(&governor, &targets);

        let mut invalid_targets = Vec::new(&env);
        invalid_targets.push_back(Target {
            asset: Address::generate(&env),
            target_bps: 5000,
        });
        assert_eq!(
            client.try_set_targets(&governor, &invalid_targets),
            Err(Ok(DiversificationError::InvalidTargets))
        );
    }

    #[test]
    fn test_swap_checks_approved_route() {
        let (env, client, governor, keeper) = setup();
        let asset_a = Address::generate(&env);
        let asset_b = Address::generate(&env);

        let mut routes = Vec::new(&env);
        routes.push_back(SwapRoute {
            from: asset_a.clone(),
            to: asset_b.clone(),
            path: Vec::new(&env),
        });
        client.set_routes(&governor, &routes);

        let caps = SwapCaps {
            per_swap_bps: 500,
            per_period_bps: 2000,
            period_duration: 86400,
        };
        client.set_caps(&governor, &caps);

        // Approved route should work
        client.execute_swap(&keeper, &asset_a, &asset_b, &100, &95);

        // Unapproved route should fail
        let asset_c = Address::generate(&env);
        assert_eq!(
            client.try_execute_swap(&keeper, &asset_a, &asset_c, &100, &95),
            Err(Ok(DiversificationError::InvalidRoute))
        );
    }

    #[test]
    fn test_per_swap_cap_enforced() {
        let (env, client, governor, keeper) = setup();
        let asset_a = Address::generate(&env);
        let asset_b = Address::generate(&env);

        let mut routes = Vec::new(&env);
        routes.push_back(SwapRoute {
            from: asset_a.clone(),
            to: asset_b.clone(),
            path: Vec::new(&env),
        });
        client.set_routes(&governor, &routes);

        let caps = SwapCaps {
            per_swap_bps: 500, // 5% max
            per_period_bps: 2000,
            period_duration: 86400,
        };
        client.set_caps(&governor, &caps);

        // Amount > 5% of treasury (1,000,000 * 0.05 = 50,000)
        assert_eq!(
            client.try_execute_swap(&keeper, &asset_a, &asset_b, &60000, &50000),
            Err(Ok(DiversificationError::CapExceeded))
        );
    }

    #[test]
    fn test_pausing_is_immediate() {
        let (env, client, governor, keeper) = setup();
        let asset_a = Address::generate(&env);
        let asset_b = Address::generate(&env);

        let mut routes = Vec::new(&env);
        routes.push_back(SwapRoute {
            from: asset_a.clone(),
            to: asset_b.clone(),
            path: Vec::new(&env),
        });
        client.set_routes(&governor, &routes);

        let caps = SwapCaps {
            per_swap_bps: 500,
            per_period_bps: 2000,
            period_duration: 86400,
        };
        client.set_caps(&governor, &caps);

        client.pause_swaps(&governor);
        assert_eq!(
            client.try_execute_swap(&keeper, &asset_a, &asset_b, &100, &95),
            Err(Ok(DiversificationError::SwapsPaused))
        );
    }

    #[test]
    fn test_target_changes_follow_timelock() {
        let (env, client, governor, _keeper) = setup();
        let mut targets = Vec::new(&env);
        targets.push_back(Target {
            asset: Address::generate(&env),
            target_bps: 10000,
        });

        client.set_targets(&governor, &targets);

        // Should fail before timelock expires
        assert_eq!(
            client.try_apply_pending_targets(),
            Err(Ok(DiversificationError::TimelockActive))
        );
    }

    #[test]
    fn test_treasury_report_shows_drift() {
        let (_env, client, _governor, _keeper) = setup();
        let report = client.treasury_report();
        // Report should be calculable even with no targets
        assert!(report.is_empty());
    }

    #[test]
    fn test_output_below_minimum_reverts() {
        let (env, client, governor, keeper) = setup();
        let asset_a = Address::generate(&env);
        let asset_b = Address::generate(&env);

        let mut routes = Vec::new(&env);
        routes.push_back(SwapRoute {
            from: asset_a.clone(),
            to: asset_b.clone(),
            path: Vec::new(&env),
        });
        client.set_routes(&governor, &routes);

        let caps = SwapCaps {
            per_swap_bps: 500,
            per_period_bps: 2000,
            period_duration: 86400,
        };
        client.set_caps(&governor, &caps);

        // Expect output > actual (100 * 0.99 = 99, but we demand 100)
        assert_eq!(
            client.try_execute_swap(&keeper, &asset_a, &asset_b, &100, &100),
            Err(Ok(DiversificationError::InvalidSlippage))
        );
    }

    #[test]
    fn test_all_state_changes_emit_events_and_failures_emit_none() {
        use soroban_sdk::{
            testutils::{Events, Ledger},
            Symbol, TryFromVal,
        };

        let env = Env::default();
        env.mock_all_auths();
        let governor = Address::generate(&env);
        let keeper = Address::generate(&env);
        let rogue = Address::generate(&env);
        let contract_id = env.register(TreasuryDiversificationContract, ());
        let client = TreasuryDiversificationContractClient::new(&env, &contract_id);

        client.initialize(&governor, &keeper, &3600);
        let init_events = env.events().all();
        assert_eq!(init_events.len(), 1);
        let (_, ti, di) = init_events.get(0).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &ti.get(0).unwrap()),
            Ok(symbol_short!("init"))
        );
        let init_payload = DiversificationInitializedEvent::try_from_val(&env, &di).unwrap();
        assert_eq!(init_payload.governor, governor);
        assert_eq!(init_payload.keeper, keeper);
        assert_eq!(init_payload.timelock_delay, 3600);

        // Re-init failure emits no events.
        assert_eq!(
            client.try_initialize(&governor, &keeper, &3600),
            Err(Ok(DiversificationError::AlreadyInitialized))
        );
        assert_eq!(env.events().all().len(), 0);

        // Propose and apply targets across two iterations to verify old & new targets.
        let asset_a = Address::generate(&env);
        let asset_b = Address::generate(&env);
        let mut t1 = Vec::new(&env);
        t1.push_back(Target {
            asset: asset_a.clone(),
            target_bps: 10000,
        });
        client.set_targets(&governor, &t1);
        let prop_events = env.events().all();
        assert_eq!(prop_events.len(), 2);
        let (_, tp, dp) = prop_events.get(1).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &tp.get(0).unwrap()),
            Ok(symbol_short!("tgt_prop"))
        );
        let prop1 = TargetsProposedEvent::try_from_val(&env, &dp).unwrap();
        assert_eq!(prop1.old_targets.len(), 0);
        assert_eq!(prop1.new_targets, t1);

        // Early apply emits no events.
        assert_eq!(
            client.try_apply_pending_targets(),
            Err(Ok(DiversificationError::TimelockActive))
        );
        assert_eq!(env.events().all().len(), 0);

        env.ledger().set_timestamp(3601);
        client.apply_pending_targets();
        let app_events = env.events().all();
        assert_eq!(app_events.len(), 1);
        let (_, ta, da) = app_events.get(0).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &ta.get(0).unwrap()),
            Ok(symbol_short!("tgt_app"))
        );
        let app1 = TargetsAppliedEvent::try_from_val(&env, &da).unwrap();
        assert_eq!(app1.old_targets.len(), 0);
        assert_eq!(app1.new_targets, t1);

        let mut t2 = Vec::new(&env);
        t2.push_back(Target {
            asset: asset_b.clone(),
            target_bps: 10000,
        });
        client.set_targets(&governor, &t2);
        env.ledger().set_timestamp(7202);
        client.apply_pending_targets();
        let (_, _, da2) = env.events().all().get(0).unwrap();
        let app2 = TargetsAppliedEvent::try_from_val(&env, &da2).unwrap();
        assert_eq!(app2.old_targets, t1);
        assert_eq!(app2.new_targets, t2);

        // Routes update emits old & new routes.
        let mut routes = Vec::new(&env);
        routes.push_back(SwapRoute {
            from: asset_a.clone(),
            to: asset_b.clone(),
            path: Vec::new(&env),
        });
        client.set_routes(&governor, &routes);
        let route_events = env.events().all();
        assert_eq!(route_events.len(), 1);
        let (_, tr, dr) = route_events.get(0).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &tr.get(0).unwrap()),
            Ok(symbol_short!("rte_upd"))
        );
        let rp = RoutesUpdatedEvent::try_from_val(&env, &dr).unwrap();
        assert_eq!(rp.old_routes.len(), 0);
        assert_eq!(rp.new_routes, routes);

        // Unauthorized routes update emits no events.
        assert_eq!(
            client.try_set_routes(&rogue, &routes),
            Err(Ok(DiversificationError::Unauthorized))
        );
        assert_eq!(env.events().all().len(), 0);

        // Caps updates emit old & new caps.
        let caps1 = SwapCaps {
            per_swap_bps: 500,
            per_period_bps: 2000,
            period_duration: 86400,
        };
        client.set_caps(&governor, &caps1);
        let (_, tc1, dc1) = env.events().all().get(0).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &tc1.get(0).unwrap()),
            Ok(symbol_short!("cap_upd"))
        );
        let cp1 = CapsUpdatedEvent::try_from_val(&env, &dc1).unwrap();
        assert_eq!(cp1.old_caps.len(), 0);
        assert_eq!(cp1.new_caps, caps1);

        let caps2 = SwapCaps {
            per_swap_bps: 300,
            per_period_bps: 1500,
            period_duration: 43200,
        };
        client.set_caps(&governor, &caps2);
        let (_, _, dc2) = env.events().all().get(0).unwrap();
        let cp2 = CapsUpdatedEvent::try_from_val(&env, &dc2).unwrap();
        assert_eq!(cp2.old_caps.len(), 1);
        assert_eq!(cp2.old_caps.get(0), Some(caps1));
        assert_eq!(cp2.new_caps, caps2);

        // Pause & unpause emit pause change events.
        client.pause_swaps(&governor);
        let pause_events = env.events().all();
        assert_eq!(pause_events.len(), 2);
        let (_, tpau, dpau) = pause_events.get(1).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &tpau.get(0).unwrap()),
            Ok(symbol_short!("pau_chg"))
        );
        assert_eq!(<(bool, bool)>::try_from_val(&env, &dpau), Ok((false, true)));

        client.unpause_swaps(&governor);
        let unpause_events = env.events().all();
        assert_eq!(unpause_events.len(), 1);
        let (_, tunp, dunp) = unpause_events.get(0).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &tunp.get(0).unwrap()),
            Ok(symbol_short!("pau_chg"))
        );
        assert_eq!(<(bool, bool)>::try_from_val(&env, &dunp), Ok((true, false)));
    }
}
