use common::FeeSplit;
use protocol_config_snapshot::{
    OptionalSafeModeState, OptionalTradeLimit, ProtocolConfigSnapshotContract,
    ProtocolConfigSnapshotContractClient, SafeModeState, SnapshotError, SourceConfig, SourceStatus,
    TradeLimit, SNAPSHOT_SCHEMA_VERSION,
};
use soroban_sdk::{
    contract, contractimpl,
    testutils::{Address as _, Events as _, Ledger as _},
    Address, Env, IntoVal, Symbol,
};

#[contract]
struct MockCreatorKeys;

#[contractimpl]
impl MockCreatorKeys {
    pub fn set_config(
        env: Env,
        version: u32,
        paused: bool,
        fee_bps: u32,
        recipient: Option<Address>,
        max_supply: Option<u32>,
        trade_limit: Option<TradeLimit>,
    ) {
        env.storage().instance().set(&0u32, &version);
        env.storage().instance().set(&1u32, &paused);
        env.storage().instance().set(&2u32, &fee_bps);
        env.storage().instance().set(&3u32, &recipient);
        env.storage().instance().set(&4u32, &max_supply);
        env.storage().instance().set(&5u32, &trade_limit);
    }

    pub fn get_version(env: Env) -> u32 {
        env.storage().instance().get(&0u32).unwrap_or(1)
    }

    pub fn is_paused(env: Env) -> bool {
        env.storage().instance().get(&1u32).unwrap_or(false)
    }

    pub fn get_protocol_fee_bps(env: Env) -> u32 {
        env.storage().instance().get(&2u32).unwrap_or(200)
    }

    pub fn get_protocol_fee_recipient(env: Env) -> Option<Address> {
        env.storage().instance().get(&3u32).unwrap_or(None)
    }

    pub fn get_max_supply(env: Env, _creator: Address) -> Option<u32> {
        env.storage().instance().get(&4u32).unwrap_or(None)
    }

    pub fn get_trade_limits(env: Env, _key_id: Address) -> Option<TradeLimit> {
        env.storage().instance().get(&5u32).unwrap_or(None)
    }
}

#[contract]
struct MockSafeMode;

#[contractimpl]
impl MockSafeMode {
    pub fn set_mode_val(env: Env, mode: SafeModeState) {
        env.storage().instance().set(&0u32, &mode);
    }

    pub fn mode(env: Env) -> SafeModeState {
        env.storage()
            .instance()
            .get(&0u32)
            .unwrap_or(SafeModeState::Normal)
    }
}

#[contract]
struct MockAccessControl;

#[contractimpl]
impl MockAccessControl {
    pub fn set_admin(env: Env, admin: Address) {
        env.storage().instance().set(&0u32, &admin);
    }

    pub fn get_admin(env: Env) -> Address {
        env.storage().instance().get(&0u32).unwrap()
    }
}

#[contract]
struct MockTreasury;

#[contractimpl]
impl MockTreasury {
    pub fn set_state(env: Env, split: FeeSplit, balance: i128) {
        env.storage().instance().set(&0u32, &split);
        env.storage().instance().set(&1u32, &balance);
    }

    pub fn get_split(env: Env) -> FeeSplit {
        env.storage().instance().get(&0u32).unwrap()
    }

    pub fn get_treasury_balance(env: Env) -> i128 {
        env.storage().instance().get(&1u32).unwrap_or(0)
    }
}

#[contract]
struct MockCircuitBreaker;

#[contractimpl]
impl MockCircuitBreaker {
    pub fn set_suspended(env: Env, suspended: bool) {
        env.storage().instance().set(&0u32, &suspended);
    }

    pub fn is_suspended(env: Env, _key_id: Address) -> bool {
        env.storage().instance().get(&0u32).unwrap_or(false)
    }
}

mod failing {
    use super::*;

    #[contract]
    pub struct FailingContract;

    #[contractimpl]
    impl FailingContract {
        pub fn mode(_env: Env) -> SafeModeState {
            panic!("simulated nested failure")
        }
    }
}

fn deploy_all_sources(env: &Env, admin: &Address, fee_recipient: &Address) -> SourceConfig {
    let ck_id = env.register(MockCreatorKeys, ());
    MockCreatorKeysClient::new(env, &ck_id).set_config(
        &2,
        &true,
        &250,
        &Some(fee_recipient.clone()),
        &Some(10_000),
        &Some(TradeLimit {
            max_buy: 50,
            max_sell: 25,
        }),
    );

    let sm_id = env.register(MockSafeMode, ());
    MockSafeModeClient::new(env, &sm_id).set_mode_val(&SafeModeState::SafeMode);

    let ac_id = env.register(MockAccessControl, ());
    MockAccessControlClient::new(env, &ac_id).set_admin(admin);

    let tr_id = env.register(MockTreasury, ());
    MockTreasuryClient::new(env, &tr_id).set_state(
        &FeeSplit {
            treasury_bps: 5_000,
            lp_bps: 3_000,
            staking_bps: 2_000,
        },
        &42_000,
    );

    let cb_id = env.register(MockCircuitBreaker, ());
    MockCircuitBreakerClient::new(env, &cb_id).set_suspended(&true);

    SourceConfig {
        creator_keys: Some(ck_id),
        min_creator_keys_version: 2,
        safe_mode: Some(sm_id),
        access_control: Some(ac_id),
        treasury: Some(tr_id),
        circuit_breaker: Some(cb_id),
    }
}

#[test]
fn valid_transitions_capture_live_and_persisted_snapshots() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| {
        l.sequence_number = 100;
        l.timestamp = 1_700_000_100;
    });

    let admin = Address::generate(&env);
    let fee_recipient = Address::generate(&env);
    let target_key = Address::generate(&env);
    let sources = deploy_all_sources(&env, &admin, &fee_recipient);

    let snap_id = env.register(ProtocolConfigSnapshotContract, ());
    let client = ProtocolConfigSnapshotContractClient::new(&env, &snap_id);

    assert_eq!(client.schema_version(), SNAPSHOT_SCHEMA_VERSION);
    client.initialize(&admin, &sources);
    assert_eq!(client.get_sources(), sources);

    let live = client.read_live_snapshot(&Some(target_key.clone()));
    assert_eq!(live.schema_version, SNAPSHOT_SCHEMA_VERSION);
    assert_eq!(live.snapshot_id, 0);
    assert_eq!(live.effective_ledger, 100);
    assert!(live.complete);
    assert_eq!(live.pause.creator_keys_paused, Some(true));
    assert_eq!(
        live.pause.safe_mode_state,
        OptionalSafeModeState::Some(SafeModeState::SafeMode)
    );
    assert_eq!(live.pause.circuit_breaker_suspended, Some(true));
    assert_eq!(live.fees.protocol_fee_bps, Some(250));
    assert_eq!(live.fees.protocol_fee_recipient, Some(fee_recipient));
    assert_eq!(live.fees.treasury_balance, Some(42_000));
    assert_eq!(live.roles.access_control_admin, Some(admin.clone()));
    assert_eq!(live.limits.max_supply, Some(10_000));
    assert_eq!(
        live.limits.trade_limits,
        OptionalTradeLimit::Some(TradeLimit {
            max_buy: 50,
            max_sell: 25
        })
    );

    let captured = client.capture_snapshot(&admin, &Some(target_key), &100);
    assert_eq!(captured.snapshot_id, 1);
    assert_eq!(captured.effective_ledger, 100);

    // Check events before any further contract calls clear the buffer.
    let mut saw_captured = false;
    for (_, topics, _) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            let sym: Symbol = first.into_val(&env);
            if sym == Symbol::new(&env, "SnapshotCaptured") {
                saw_captured = true;
            }
        }
    }
    assert!(saw_captured);

    assert_eq!(client.get_snapshot(&1), Some(captured.clone()));
    assert_eq!(client.get_latest_snapshot(), Some(captured));
}

#[test]
fn unauthorized_callers_and_pre_init_guards_are_enforced() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let outsider = Address::generate(&env);
    let fee_recipient = Address::generate(&env);
    let sources = deploy_all_sources(&env, &admin, &fee_recipient);

    let snap_id = env.register(ProtocolConfigSnapshotContract, ());
    let client = ProtocolConfigSnapshotContractClient::new(&env, &snap_id);

    // Pre-init calls fail cleanly.
    env.mock_all_auths();
    assert_eq!(
        client.try_get_sources(),
        Err(Ok(SnapshotError::NotInitialized))
    );
    assert_eq!(
        client.try_read_live_snapshot(&None),
        Err(Ok(SnapshotError::NotInitialized))
    );
    assert_eq!(
        client.try_capture_snapshot(&admin, &None, &0),
        Err(Ok(SnapshotError::NotInitialized))
    );

    // Initialize requires auth and cannot be called twice.
    env.set_auths(&[]);
    assert!(client.try_initialize(&admin, &sources).is_err());

    env.mock_all_auths();
    client.initialize(&admin, &sources);
    assert_eq!(
        client.try_initialize(&admin, &sources),
        Err(Ok(SnapshotError::AlreadyInitialized))
    );

    // Non-admin rejected with Unauthorized.
    assert_eq!(
        client.try_update_sources(&outsider, &sources),
        Err(Ok(SnapshotError::Unauthorized))
    );
    assert_eq!(
        client.try_capture_snapshot(&outsider, &None, &0),
        Err(Ok(SnapshotError::Unauthorized))
    );

    // Missing signer rejected even for admin.
    env.set_auths(&[]);
    assert!(client.try_update_sources(&admin, &sources).is_err());
    assert!(client.try_capture_snapshot(&admin, &None, &0).is_err());
}

#[test]
fn stale_and_boundary_ledgers_behave_as_specified() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let fee_recipient = Address::generate(&env);
    let sources = deploy_all_sources(&env, &admin, &fee_recipient);

    let snap_id = env.register(ProtocolConfigSnapshotContract, ());
    let client = ProtocolConfigSnapshotContractClient::new(&env, &snap_id);
    client.initialize(&admin, &sources);

    // Boundary ledger 0 with min_ledger == 0 succeeds.
    env.ledger().with_mut(|l| l.sequence_number = 0);
    let s1 = client.capture_snapshot(&admin, &None, &0);
    assert_eq!(s1.effective_ledger, 0);

    // Stale min_ledger (> current ledger) is rejected.
    env.ledger().with_mut(|l| l.sequence_number = 50);
    assert_eq!(
        client.try_capture_snapshot(&admin, &None, &51),
        Err(Ok(SnapshotError::StaleLedger))
    );

    // Boundary ledger == min_ledger succeeds.
    let s2 = client.capture_snapshot(&admin, &None, &50);
    assert_eq!(s2.effective_ledger, 50);

    // Ledger regression below last_snapshot_ledger (50) is rejected as stale.
    env.ledger().with_mut(|l| l.sequence_number = 49);
    assert_eq!(
        client.try_capture_snapshot(&admin, &None, &0),
        Err(Ok(SnapshotError::StaleLedger))
    );
}

#[test]
fn failed_nested_calls_incompatible_versions_and_missing_data_are_reported_explicitly() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let target_key = Address::generate(&env);

    // CreatorKeys with version 1 (< min 2) and missing recipient.
    let ck_id = env.register(MockCreatorKeys, ());
    MockCreatorKeysClient::new(&env, &ck_id).set_config(&1, &false, &100, &None, &None, &None);

    // SafeMode that panics on nested call.
    let failing_sm = env.register(failing::FailingContract, ());

    let sources = SourceConfig {
        creator_keys: Some(ck_id),
        min_creator_keys_version: 2,
        safe_mode: Some(failing_sm),
        access_control: None,
        treasury: None,
        circuit_breaker: None,
    };

    let snap_id = env.register(ProtocolConfigSnapshotContract, ());
    let client = ProtocolConfigSnapshotContractClient::new(&env, &snap_id);
    client.initialize(&admin, &sources);

    let snap = client.capture_snapshot(&admin, &Some(target_key), &0);
    assert!(!snap.complete);
    assert_eq!(
        snap.creator_keys_source.status,
        SourceStatus::IncompatibleVersion
    );
    assert_eq!(snap.creator_keys_source.contract_version, Some(1));
    assert_eq!(snap.safe_mode_source.status, SourceStatus::CallFailed);
    assert_eq!(
        snap.access_control_source.status,
        SourceStatus::NotConfigured
    );
    assert_eq!(snap.treasury_source.status, SourceStatus::NotConfigured);
    assert_eq!(
        snap.circuit_breaker_source.status,
        SourceStatus::NotConfigured
    );
    // Missing/failed fields are None rather than silently defaulted.
    assert_eq!(snap.pause.safe_mode_state, OptionalSafeModeState::None);
    assert_eq!(snap.fees.protocol_fee_bps, None);
    assert_eq!(snap.roles.access_control_admin, None);

    // Now test MissingData when CreatorKeys version is valid (>= 2) but recipient is None.
    let ck_id_v2 = env.register(MockCreatorKeys, ());
    MockCreatorKeysClient::new(&env, &ck_id_v2).set_config(&2, &false, &100, &None, &None, &None);
    let updated_sources = SourceConfig {
        creator_keys: Some(ck_id_v2),
        min_creator_keys_version: 2,
        safe_mode: None,
        access_control: None,
        treasury: None,
        circuit_breaker: None,
    };
    client.update_sources(&admin, &updated_sources);

    let snap2 = client.read_live_snapshot(&None);
    assert!(!snap2.complete);
    assert_eq!(snap2.creator_keys_source.status, SourceStatus::MissingData);
    assert_eq!(snap2.fees.protocol_fee_bps, Some(100));
    assert_eq!(snap2.fees.protocol_fee_recipient, None);
}
