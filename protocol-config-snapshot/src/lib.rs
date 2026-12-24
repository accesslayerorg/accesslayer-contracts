#![no_std]

use common::FeeSplit;
use soroban_sdk::{
    contract, contractclient, contracterror, contractimpl, contracttype, Address, Env, Symbol,
};

/// Current schema version of `ProtocolConfigSnapshot` payloads and storage.
/// Increment whenever an incompatible structural or semantic change is made.
pub const SNAPSHOT_SCHEMA_VERSION: u32 = 1;

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SafeModeState {
    Normal = 0,
    SafeMode = 1,
    Paused = 2,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TradeLimit {
    pub max_buy: u32,
    pub max_sell: u32,
}

#[contractclient(name = "CreatorKeysReaderClient")]
pub trait CreatorKeysReader {
    fn get_version(env: Env) -> u32;
    fn is_paused(env: Env) -> bool;
    fn get_protocol_fee_bps(env: Env) -> u32;
    fn get_protocol_fee_recipient(env: Env) -> Option<Address>;
    fn get_max_supply(env: Env, creator: Address) -> Option<u32>;
    fn get_trade_limits(env: Env, key_id: Address) -> Option<TradeLimit>;
}

#[contractclient(name = "SafeModeReaderClient")]
pub trait SafeModeReader {
    fn mode(env: Env) -> SafeModeState;
}

#[contractclient(name = "AccessControlReaderClient")]
pub trait AccessControlReader {
    fn get_admin(env: Env) -> Address;
}

#[contractclient(name = "TreasuryReaderClient")]
pub trait TreasuryReader {
    fn get_split(env: Env) -> FeeSplit;
    fn get_treasury_balance(env: Env) -> i128;
}

#[contractclient(name = "CircuitBreakerReaderClient")]
pub trait CircuitBreakerReader {
    fn is_suspended(env: Env, key_id: Address) -> bool;
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum SourceStatus {
    /// Source was queried successfully and met the minimum version requirement.
    Ok = 0,
    /// No contract address was configured for this source.
    NotConfigured = 1,
    /// The nested cross-contract call failed or trapped.
    CallFailed = 2,
    /// The source reported a version below `min_expected_version` or failed decoding.
    IncompatibleVersion = 3,
    /// The source responded, but expected configuration fields were unset.
    MissingData = 4,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceConfig {
    pub creator_keys: Option<Address>,
    pub min_creator_keys_version: u32,
    pub safe_mode: Option<Address>,
    pub access_control: Option<Address>,
    pub treasury: Option<Address>,
    pub circuit_breaker: Option<Address>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceRecord {
    pub source_id: Symbol,
    pub contract_address: Option<Address>,
    pub contract_version: Option<u32>,
    pub min_expected_version: u32,
    pub status: SourceStatus,
}

/// Optional wrapper for [`SafeModeState`] fields inside Soroban structs.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OptionalSafeModeState {
    None,
    Some(SafeModeState),
}

/// Optional wrapper for [`FeeSplit`] fields inside Soroban structs.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OptionalFeeSplit {
    None,
    Some(FeeSplit),
}

/// Optional wrapper for [`TradeLimit`] fields inside Soroban structs.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OptionalTradeLimit {
    None,
    Some(TradeLimit),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PauseSnapshot {
    pub creator_keys_paused: Option<bool>,
    pub safe_mode_state: OptionalSafeModeState,
    pub circuit_breaker_suspended: Option<bool>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeeSnapshot {
    pub protocol_fee_bps: Option<u32>,
    pub protocol_fee_recipient: Option<Address>,
    pub treasury_split: OptionalFeeSplit,
    pub treasury_balance: Option<i128>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoleSnapshot {
    pub access_control_admin: Option<Address>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LimitSnapshot {
    pub target_key: Option<Address>,
    pub max_supply: Option<u32>,
    pub trade_limits: OptionalTradeLimit,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProtocolConfigSnapshot {
    pub schema_version: u32,
    pub snapshot_id: u64,
    pub effective_ledger: u32,
    pub effective_timestamp: u64,
    pub creator_keys_source: SourceRecord,
    pub safe_mode_source: SourceRecord,
    pub access_control_source: SourceRecord,
    pub treasury_source: SourceRecord,
    pub circuit_breaker_source: SourceRecord,
    pub pause: PauseSnapshot,
    pub fees: FeeSnapshot,
    pub roles: RoleSnapshot,
    pub limits: LimitSnapshot,
    /// `true` only when every configured source succeeded with no missing or incompatible data.
    pub complete: bool,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Sources,
    NextSnapshotId,
    LastSnapshotLedger,
    Snapshot(u64),
    LatestSnapshotId,
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum SnapshotError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    StaleLedger = 4,
    InvalidSourceConfig = 5,
}

fn require_admin(env: &Env, caller: &Address) -> Result<(), SnapshotError> {
    let admin: Address = env
        .storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(SnapshotError::NotInitialized)?;
    caller.require_auth();
    if admin != *caller {
        return Err(SnapshotError::Unauthorized);
    }
    Ok(())
}

fn validate_sources(sources: &SourceConfig) -> Result<(), SnapshotError> {
    if sources.creator_keys.is_none()
        && sources.safe_mode.is_none()
        && sources.access_control.is_none()
        && sources.treasury.is_none()
        && sources.circuit_breaker.is_none()
    {
        return Err(SnapshotError::InvalidSourceConfig);
    }
    Ok(())
}

fn build_snapshot(
    env: &Env,
    sources: &SourceConfig,
    snapshot_id: u64,
    target_key: Option<Address>,
) -> ProtocolConfigSnapshot {
    let effective_ledger = env.ledger().sequence();
    let effective_timestamp = env.ledger().timestamp();

    let mut complete = true;

    // 1. CreatorKeys source
    let mut creator_keys_paused: Option<bool> = None;
    let mut protocol_fee_bps: Option<u32> = None;
    let mut protocol_fee_recipient: Option<Address> = None;
    let mut max_supply: Option<u32> = None;
    let mut trade_limits: Option<TradeLimit> = None;

    let creator_keys_source = match &sources.creator_keys {
        None => SourceRecord {
            source_id: Symbol::new(env, "creator_keys"),
            contract_address: None,
            contract_version: None,
            min_expected_version: sources.min_creator_keys_version,
            status: SourceStatus::NotConfigured,
        },
        Some(addr) => {
            let client = CreatorKeysReaderClient::new(env, addr);
            let mut version: Option<u32> = None;
            let mut status = SourceStatus::Ok;

            match client.try_get_version() {
                Ok(Ok(v)) => {
                    version = Some(v);
                    if v < sources.min_creator_keys_version {
                        status = SourceStatus::IncompatibleVersion;
                    }
                }
                Ok(Err(_)) => {
                    status = SourceStatus::IncompatibleVersion;
                }
                Err(_) => {
                    status = SourceStatus::CallFailed;
                }
            }

            if status == SourceStatus::Ok {
                match client.try_is_paused() {
                    Ok(Ok(paused)) => creator_keys_paused = Some(paused),
                    Ok(Err(_)) => status = SourceStatus::IncompatibleVersion,
                    Err(_) => status = SourceStatus::CallFailed,
                }
            }

            if status == SourceStatus::Ok {
                match client.try_get_protocol_fee_bps() {
                    Ok(Ok(bps)) => protocol_fee_bps = Some(bps),
                    Ok(Err(_)) => status = SourceStatus::IncompatibleVersion,
                    Err(_) => status = SourceStatus::MissingData,
                }
            }

            if status == SourceStatus::Ok {
                match client.try_get_protocol_fee_recipient() {
                    Ok(Ok(Some(rec))) => protocol_fee_recipient = Some(rec),
                    Ok(Ok(None)) => status = SourceStatus::MissingData,
                    Ok(Err(_)) => status = SourceStatus::IncompatibleVersion,
                    Err(_) => status = SourceStatus::CallFailed,
                }
            }

            if status == SourceStatus::Ok {
                if let Some(ref key) = target_key {
                    match client.try_get_max_supply(key) {
                        Ok(Ok(ms)) => max_supply = ms,
                        Ok(Err(_)) => status = SourceStatus::IncompatibleVersion,
                        Err(_) => status = SourceStatus::CallFailed,
                    }
                    if status == SourceStatus::Ok {
                        match client.try_get_trade_limits(key) {
                            Ok(Ok(tl)) => trade_limits = tl,
                            Ok(Err(_)) => status = SourceStatus::IncompatibleVersion,
                            Err(_) => status = SourceStatus::CallFailed,
                        }
                    }
                }
            }

            if status != SourceStatus::Ok {
                complete = false;
            }

            SourceRecord {
                source_id: Symbol::new(env, "creator_keys"),
                contract_address: Some(addr.clone()),
                contract_version: version,
                min_expected_version: sources.min_creator_keys_version,
                status,
            }
        }
    };

    // 2. SafeMode source
    let mut safe_mode_state: Option<SafeModeState> = None;
    let safe_mode_source = match &sources.safe_mode {
        None => SourceRecord {
            source_id: Symbol::new(env, "safe_mode"),
            contract_address: None,
            contract_version: None,
            min_expected_version: 0,
            status: SourceStatus::NotConfigured,
        },
        Some(addr) => {
            let client = SafeModeReaderClient::new(env, addr);
            let status = match client.try_mode() {
                Ok(Ok(m)) => {
                    safe_mode_state = Some(m);
                    SourceStatus::Ok
                }
                Ok(Err(_)) => SourceStatus::IncompatibleVersion,
                Err(_) => SourceStatus::CallFailed,
            };
            if status != SourceStatus::Ok {
                complete = false;
            }
            SourceRecord {
                source_id: Symbol::new(env, "safe_mode"),
                contract_address: Some(addr.clone()),
                contract_version: None,
                min_expected_version: 0,
                status,
            }
        }
    };

    // 3. AccessControl source
    let mut access_control_admin: Option<Address> = None;
    let access_control_source = match &sources.access_control {
        None => SourceRecord {
            source_id: Symbol::new(env, "access_control"),
            contract_address: None,
            contract_version: None,
            min_expected_version: 0,
            status: SourceStatus::NotConfigured,
        },
        Some(addr) => {
            let client = AccessControlReaderClient::new(env, addr);
            let status = match client.try_get_admin() {
                Ok(Ok(adm)) => {
                    access_control_admin = Some(adm);
                    SourceStatus::Ok
                }
                Ok(Err(_)) => SourceStatus::IncompatibleVersion,
                Err(_) => SourceStatus::CallFailed,
            };
            if status != SourceStatus::Ok {
                complete = false;
            }
            SourceRecord {
                source_id: Symbol::new(env, "access_control"),
                contract_address: Some(addr.clone()),
                contract_version: None,
                min_expected_version: 0,
                status,
            }
        }
    };

    // 4. Treasury source
    let mut treasury_split: Option<FeeSplit> = None;
    let mut treasury_balance: Option<i128> = None;
    let treasury_source = match &sources.treasury {
        None => SourceRecord {
            source_id: Symbol::new(env, "treasury"),
            contract_address: None,
            contract_version: None,
            min_expected_version: 0,
            status: SourceStatus::NotConfigured,
        },
        Some(addr) => {
            let client = TreasuryReaderClient::new(env, addr);
            let mut status = match client.try_get_split() {
                Ok(Ok(split)) => {
                    treasury_split = Some(split);
                    SourceStatus::Ok
                }
                Ok(Err(_)) => SourceStatus::IncompatibleVersion,
                Err(_) => SourceStatus::CallFailed,
            };
            if status == SourceStatus::Ok {
                match client.try_get_treasury_balance() {
                    Ok(Ok(bal)) => treasury_balance = Some(bal),
                    Ok(Err(_)) => status = SourceStatus::IncompatibleVersion,
                    Err(_) => status = SourceStatus::CallFailed,
                }
            }
            if status != SourceStatus::Ok {
                complete = false;
            }
            SourceRecord {
                source_id: Symbol::new(env, "treasury"),
                contract_address: Some(addr.clone()),
                contract_version: None,
                min_expected_version: 0,
                status,
            }
        }
    };

    // 5. CircuitBreaker source
    let mut circuit_breaker_suspended: Option<bool> = None;
    let circuit_breaker_source = match &sources.circuit_breaker {
        None => SourceRecord {
            source_id: Symbol::new(env, "circuit_breaker"),
            contract_address: None,
            contract_version: None,
            min_expected_version: 0,
            status: SourceStatus::NotConfigured,
        },
        Some(addr) => {
            let status = if let Some(ref key) = target_key {
                let client = CircuitBreakerReaderClient::new(env, addr);
                match client.try_is_suspended(key) {
                    Ok(Ok(suspended)) => {
                        circuit_breaker_suspended = Some(suspended);
                        SourceStatus::Ok
                    }
                    Ok(Err(_)) => SourceStatus::IncompatibleVersion,
                    Err(_) => SourceStatus::CallFailed,
                }
            } else {
                SourceStatus::MissingData
            };
            if status != SourceStatus::Ok {
                complete = false;
            }
            SourceRecord {
                source_id: Symbol::new(env, "circuit_breaker"),
                contract_address: Some(addr.clone()),
                contract_version: None,
                min_expected_version: 0,
                status,
            }
        }
    };

    ProtocolConfigSnapshot {
        schema_version: SNAPSHOT_SCHEMA_VERSION,
        snapshot_id,
        effective_ledger,
        effective_timestamp,
        creator_keys_source,
        safe_mode_source,
        access_control_source,
        treasury_source,
        circuit_breaker_source,
        pause: PauseSnapshot {
            creator_keys_paused,
            safe_mode_state: match safe_mode_state {
                Some(state) => OptionalSafeModeState::Some(state),
                None => OptionalSafeModeState::None,
            },
            circuit_breaker_suspended,
        },
        fees: FeeSnapshot {
            protocol_fee_bps,
            protocol_fee_recipient,
            treasury_split: match treasury_split {
                Some(split) => OptionalFeeSplit::Some(split),
                None => OptionalFeeSplit::None,
            },
            treasury_balance,
        },
        roles: RoleSnapshot {
            access_control_admin,
        },
        limits: LimitSnapshot {
            target_key,
            max_supply,
            trade_limits: match trade_limits {
                Some(limit) => OptionalTradeLimit::Some(limit),
                None => OptionalTradeLimit::None,
            },
        },
        complete,
    }
}

#[contract]
pub struct ProtocolConfigSnapshotContract;

#[contractimpl]
impl ProtocolConfigSnapshotContract {
    /// Initializes the contract with an administrator and at least one configured source, and initializes snapshot ID and ledger bookkeeping.
    ///
    /// # Authorization
    ///
    /// The `admin` address must authorize the invocation.
    ///
    /// # Errors
    ///
    /// - `SnapshotError::AlreadyInitialized` if an administrator is already stored.
    /// - `SnapshotError::InvalidSourceConfig` if all source addresses are unset.
    pub fn initialize(
        env: Env,
        admin: Address,
        sources: SourceConfig,
    ) -> Result<(), SnapshotError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(SnapshotError::AlreadyInitialized);
        }
        admin.require_auth();
        validate_sources(&sources)?;

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Sources, &sources);
        env.storage()
            .instance()
            .set(&DataKey::NextSnapshotId, &1u64);
        env.storage()
            .instance()
            .set(&DataKey::LastSnapshotLedger, &0u32);
        Ok(())
    }

    /// Replaces the stored source configuration. The new configuration must include at least one configured source.
    ///
    /// # Authorization
    ///
    /// The `caller` must authorize the invocation and must equal the stored administrator.
    ///
    /// # Errors
    ///
    /// - `SnapshotError::NotInitialized` if no administrator is stored.
    /// - `SnapshotError::Unauthorized` if the caller is not the administrator.
    /// - `SnapshotError::InvalidSourceConfig` if all source addresses are unset.
    ///
    /// # Events
    ///
    /// Emits `SourcesUpdated` with `caller` as an event topic and unit `()` as the data.
    pub fn update_sources(
        env: Env,
        caller: Address,
        sources: SourceConfig,
    ) -> Result<(), SnapshotError> {
        require_admin(&env, &caller)?;
        validate_sources(&sources)?;
        env.storage().instance().set(&DataKey::Sources, &sources);
        env.events()
            .publish((Symbol::new(&env, "SourcesUpdated"), caller), ());
        Ok(())
    }

    /// Captures and persists an immutable configuration snapshot for incident triage.
    ///
    /// Enforces `current_ledger >= min_ledger` and non-regressing ledger order
    /// (`current_ledger >= last_snapshot_ledger`).
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `SnapshotError::NotInitialized` if required contract configuration has not been initialized or stored.
    /// - `SnapshotError::StaleLedger` if the current ledger is below the requested minimum or regresses from the last snapshot ledger.
    pub fn capture_snapshot(
        env: Env,
        caller: Address,
        target_key: Option<Address>,
        min_ledger: u32,
    ) -> Result<ProtocolConfigSnapshot, SnapshotError> {
        require_admin(&env, &caller)?;
        let current_ledger = env.ledger().sequence();
        let last_ledger: u32 = env
            .storage()
            .instance()
            .get(&DataKey::LastSnapshotLedger)
            .unwrap_or(0);
        if current_ledger < min_ledger || current_ledger < last_ledger {
            return Err(SnapshotError::StaleLedger);
        }

        let sources: SourceConfig = env
            .storage()
            .instance()
            .get(&DataKey::Sources)
            .ok_or(SnapshotError::NotInitialized)?;

        let snapshot_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextSnapshotId)
            .unwrap_or(1);

        let snapshot = build_snapshot(&env, &sources, snapshot_id, target_key);

        env.storage()
            .persistent()
            .set(&DataKey::Snapshot(snapshot_id), &snapshot);
        env.storage()
            .instance()
            .set(&DataKey::LatestSnapshotId, &snapshot_id);
        env.storage()
            .instance()
            .set(&DataKey::NextSnapshotId, &(snapshot_id + 1));
        env.storage()
            .instance()
            .set(&DataKey::LastSnapshotLedger, &current_ledger);

        env.events().publish(
            (
                Symbol::new(&env, "SnapshotCaptured"),
                snapshot_id,
                current_ledger,
            ),
            snapshot.complete,
        );

        Ok(snapshot)
    }

    /// Computes a live read-only configuration snapshot at the current ledger without mutating storage.
    ///
    /// # Errors
    ///
    /// - `SnapshotError::NotInitialized` if required contract configuration has not been initialized or stored.
    pub fn read_live_snapshot(
        env: Env,
        target_key: Option<Address>,
    ) -> Result<ProtocolConfigSnapshot, SnapshotError> {
        let sources: SourceConfig = env
            .storage()
            .instance()
            .get(&DataKey::Sources)
            .ok_or(SnapshotError::NotInitialized)?;
        Ok(build_snapshot(&env, &sources, 0, target_key))
    }

    /// Returns the persisted snapshot for `snapshot_id`, or `None` if no snapshot is stored under that ID.
    pub fn get_snapshot(env: Env, snapshot_id: u64) -> Option<ProtocolConfigSnapshot> {
        env.storage()
            .persistent()
            .get(&DataKey::Snapshot(snapshot_id))
    }

    /// Returns the persisted snapshot identified by the stored latest snapshot ID, or `None` if no latest ID or corresponding snapshot is stored.
    pub fn get_latest_snapshot(env: Env) -> Option<ProtocolConfigSnapshot> {
        let latest_id: u64 = env.storage().instance().get(&DataKey::LatestSnapshotId)?;
        env.storage()
            .persistent()
            .get(&DataKey::Snapshot(latest_id))
    }

    /// Returns the currently stored source configuration.
    ///
    /// # Errors
    ///
    /// - `SnapshotError::NotInitialized` if no source configuration is stored.
    pub fn get_sources(env: Env) -> Result<SourceConfig, SnapshotError> {
        env.storage()
            .instance()
            .get(&DataKey::Sources)
            .ok_or(SnapshotError::NotInitialized)
    }

    /// Returns the current `ProtocolConfigSnapshot` schema version.
    pub fn schema_version(_env: Env) -> u32 {
        SNAPSHOT_SCHEMA_VERSION
    }
}
