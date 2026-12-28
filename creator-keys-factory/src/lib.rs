#![no_std]
//! Minimal factory that deploys `creator-keys` contract instances and keeps a
//! registry of the deployed addresses.

use creator_keys::{CreatorKeysContractClient, CurvePreset, RegisterCreatorParams};
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, BytesN, Env, Vec};

pub mod events;

pub use events::*;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum FactoryError {
    AlreadyInitialised = 1,
    NotInitialised = 2,
    Unauthorized = 3,
    InvalidConfig = 4,
    InitialisationFailed = 5,
}

/// Configuration applied atomically to a newly deployed creator key.
///
/// The factory keeps deployment and creator registration in one transaction so
/// callers never receive an uninitialised key address. `creator` must authorize
/// the call; an admin may still use the legacy `deploy_key` entrypoint for
/// deployments that are initialized by a separate transaction.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeyDeploymentConfig {
    pub creator: Address,
    pub handle: soroban_sdk::String,
    pub max_supply: Option<u32>,
    pub max_keys_per_wallet: Option<u32>,
    /// Curve preset: 0 = flat, 1 = linear, 2 = quadratic.
    pub curve_preset: u32,
}

#[derive(Clone)]
#[contracttype]
enum DataKey {
    Admin,
    WasmHash,
    Registry,
    RegistryCount,
    CreatorKeys(Address),
    Allowed(Address),
}

#[contract]
pub struct CreatorKeysFactory;

fn read_admin(env: &Env) -> Result<Address, FactoryError> {
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(FactoryError::NotInitialised)
}

fn read_registry_count(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::RegistryCount)
        .unwrap_or(0)
}

fn write_registry_count(env: &Env, count: u32) {
    env.storage()
        .instance()
        .set(&DataKey::RegistryCount, &count);
}

#[contractimpl]
impl CreatorKeysFactory {
    /// One-time setup: the admin and the uploaded `creator-keys` wasm hash to deploy.
    ///
    /// # Errors
    ///
    /// - `FactoryError::AlreadyInitialised`
    pub fn initialise(env: Env, admin: Address, wasm_hash: BytesN<32>) -> Result<(), FactoryError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(FactoryError::AlreadyInitialised);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::WasmHash, &wasm_hash);

        env.events().publish(
            (FACTORY_INIT_EVENT_NAME, admin.clone()),
            FactoryInitializedEvent {
                admin,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Admin allows or disallows a creator wallet to call `deploy_key`.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `FactoryError::Unauthorized`
    /// - `FactoryError::NotInitialised`
    pub fn set_creator_allowed(
        env: Env,
        admin: Address,
        creator: Address,
        allowed: bool,
    ) -> Result<(), FactoryError> {
        admin.require_auth();
        if admin != read_admin(&env)? {
            return Err(FactoryError::Unauthorized);
        }
        env.storage()
            .instance()
            .set(&DataKey::Allowed(creator.clone()), &allowed);

        env.events().publish(
            (CREATOR_ALLOWED_EVENT_NAME, creator.clone(), admin.clone()),
            CreatorAllowedEvent {
                creator,
                allowed,
                admin,
                ledger: env.ledger().sequence(),
            },
        );
        Ok(())
    }

    /// Deploys a new key contract for `creator` and records its address.
    /// Only the admin or a whitelisted creator may call it.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `FactoryError::Unauthorized`
    /// - `FactoryError::NotInitialised`
    pub fn deploy_key(
        env: Env,
        caller: Address,
        creator: Address,
        salt: BytesN<32>,
    ) -> Result<Address, FactoryError> {
        caller.require_auth();
        let is_allowed: bool = env
            .storage()
            .instance()
            .get(&DataKey::Allowed(caller.clone()))
            .unwrap_or(false);
        if caller != read_admin(&env)? && !is_allowed {
            return Err(FactoryError::Unauthorized);
        }
        let wasm_hash: BytesN<32> = env
            .storage()
            .instance()
            .get(&DataKey::WasmHash)
            .ok_or(FactoryError::NotInitialised)?;

        let key = env
            .deployer()
            .with_current_contract(salt)
            .deploy_v2(wasm_hash, ());

        let mut registry = Self::get_registry(env.clone());
        registry.push_back(key.clone());
        env.storage().instance().set(&DataKey::Registry, &registry);

        let mut creator_keys = Self::get_keys_by_creator(env.clone(), creator.clone());
        creator_keys.push_back(key.clone());
        env.storage()
            .instance()
            .set(&DataKey::CreatorKeys(creator.clone()), &creator_keys);

        let registry_count = registry.len();
        write_registry_count(&env, registry_count);

        env.events().publish(
            (KEY_DEPLOYED_EVENT_NAME, creator.clone()),
            KeyDeployedEvent {
                key: key.clone(),
                creator,
            },
        );
        Ok(key)
    }

    /// Deploy and initialize a creator key in one transaction.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `FactoryError::Unauthorized`
    /// - `FactoryError::InvalidConfig`
    /// - `FactoryError::NotInitialised`
    /// - `FactoryError::InitialisationFailed`
    pub fn deploy_key_with_config(
        env: Env,
        caller: Address,
        salt: BytesN<32>,
        config: KeyDeploymentConfig,
    ) -> Result<Address, FactoryError> {
        caller.require_auth();
        if caller != config.creator {
            return Err(FactoryError::Unauthorized);
        }
        if config.handle.is_empty() || config.handle.len() > 64 {
            return Err(FactoryError::InvalidConfig);
        }
        if config.max_supply == Some(0) || config.max_keys_per_wallet == Some(0) {
            return Err(FactoryError::InvalidConfig);
        }
        if config.curve_preset > 2 {
            return Err(FactoryError::InvalidConfig);
        }

        let allowed = env
            .storage()
            .instance()
            .get(&DataKey::Allowed(caller.clone()))
            .unwrap_or(false);
        if caller != read_admin(&env)? && !allowed {
            return Err(FactoryError::Unauthorized);
        }
        let wasm_hash: BytesN<32> = env
            .storage()
            .instance()
            .get(&DataKey::WasmHash)
            .ok_or(FactoryError::NotInitialised)?;
        let key = env
            .deployer()
            .with_current_contract(salt)
            .deploy_v2(wasm_hash, ());

        let key_client = CreatorKeysContractClient::new(&env, &key);
        let curve_preset = match config.curve_preset {
            0 => CurvePreset::Flat,
            1 => CurvePreset::Linear,
            _ => CurvePreset::Quadratic,
        };
        key_client
            .try_register_creator(
                &RegisterCreatorParams {
                    creator: config.creator.clone(),
                    handle: config.handle,
                },
                &None,
                &config.max_supply,
                &config.max_keys_per_wallet,
                &Some(curve_preset),
                &None,
                &None,
            )
            .map_err(|_| FactoryError::InitialisationFailed)?
            .map_err(|_| FactoryError::InitialisationFailed)?;

        let mut registry = Self::get_registry(env.clone());
        registry.push_back(key.clone());
        env.storage().instance().set(&DataKey::Registry, &registry);
        let mut creator_keys = Self::get_keys_by_creator(env.clone(), config.creator.clone());
        creator_keys.push_back(key.clone());
        env.storage()
            .instance()
            .set(&DataKey::CreatorKeys(config.creator.clone()), &creator_keys);
        write_registry_count(&env, registry.len());
        env.events().publish(
            (KEY_DEPLOYED_EVENT_NAME, config.creator.clone()),
            KeyDeployedEvent {
                key: key.clone(),
                creator: config.creator,
            },
        );
        Ok(key)
    }

    /// Removes a key from the factory registry when the deployed contract is deprecated.
    /// Only the creator of that key or the admin may do so.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `FactoryError::Unauthorized`
    /// - `FactoryError::NotInitialised`
    pub fn remove_key(
        env: Env,
        caller: Address,
        creator: Address,
        key: Address,
    ) -> Result<(), FactoryError> {
        caller.require_auth();
        let admin = read_admin(&env)?;
        if caller != admin && caller != creator {
            return Err(FactoryError::Unauthorized);
        }

        let registry = Self::get_registry(env.clone());
        let creator_keys = Self::get_keys_by_creator(env.clone(), creator.clone());

        let mut filtered_registry = Vec::new(&env);
        for current in registry.iter() {
            if current != key {
                filtered_registry.push_back(current);
            }
        }

        let mut filtered_creator_keys = Vec::new(&env);
        for current in creator_keys.iter() {
            if current != key {
                filtered_creator_keys.push_back(current);
            }
        }

        env.storage()
            .instance()
            .set(&DataKey::Registry, &filtered_registry);
        env.storage().instance().set(
            &DataKey::CreatorKeys(creator.clone()),
            &filtered_creator_keys,
        );
        write_registry_count(&env, filtered_registry.len());

        env.events().publish(
            (KEY_REMOVED_EVENT_NAME, key.clone()),
            KeyRemovedEvent {
                key,
                creator,
                ledger: env.ledger().sequence(),
            },
        );
        Ok(())
    }

    /// Read-only view: every key contract address deployed by this factory.
    pub fn get_registry(env: Env) -> Vec<Address> {
        env.storage()
            .instance()
            .get(&DataKey::Registry)
            .unwrap_or_else(|| Vec::new(&env))
    }

    /// Read-only view: all deployed keys for a particular creator wallet.
    pub fn get_keys_by_creator(env: Env, creator: Address) -> Vec<Address> {
        env.storage()
            .instance()
            .get(&DataKey::CreatorKeys(creator))
            .unwrap_or_else(|| Vec::new(&env))
    }

    /// Read-only view: a paginated slice of the registry ordered by deployment time.
    pub fn get_all_keys(env: Env, offset: u32, limit: u32) -> Vec<Address> {
        let registry = Self::get_registry(env.clone());
        let total = registry.len();
        if offset >= total || limit == 0 {
            return Vec::new(&env);
        }

        let start = offset;
        let end = if start.saturating_add(limit) > total {
            total
        } else {
            start.saturating_add(limit)
        };

        let mut page = Vec::new(&env);
        for index in start..end {
            page.push_back(registry.get_unchecked(index));
        }
        page
    }

    /// Read-only view: total number of active deployed key addresses in the registry.
    pub fn get_registry_count(env: Env) -> u32 {
        read_registry_count(&env)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Events},
        Symbol, TryFromVal,
    };

    const TEST_WASM: &[u8] = include_bytes!("../test_wasm/contract.wasm");

    fn setup(env: &Env) -> (CreatorKeysFactoryClient<'_>, Address) {
        env.mock_all_auths();

        let wasm_hash = env.deployer().upload_contract_wasm(TEST_WASM);

        let client = CreatorKeysFactoryClient::new(env, &env.register(CreatorKeysFactory, ()));
        let admin = Address::generate(env);
        client.initialise(&admin, &wasm_hash);
        (client, admin)
    }

    #[test]
    fn unauthorised_deploy_is_rejected() {
        let env = Env::default();
        let (client, _admin) = setup(&env);
        let stranger = Address::generate(&env);
        let salt = BytesN::from_array(&env, &[1; 32]);
        assert_eq!(
            client.try_deploy_key(&stranger, &stranger, &salt),
            Err(Ok(FactoryError::Unauthorized))
        );
        assert_eq!(client.get_registry().len(), 0);
    }

    #[test]
    fn only_admin_manages_allowed_creators_and_init_is_once() {
        let env = Env::default();
        let (client, admin) = setup(&env);
        let stranger = Address::generate(&env);
        assert_eq!(
            client.try_set_creator_allowed(&stranger, &stranger, &true),
            Err(Ok(FactoryError::Unauthorized))
        );
        client.set_creator_allowed(&admin, &stranger, &true);
        let wasm_hash = env.deployer().upload_contract_wasm(TEST_WASM);
        assert_eq!(
            client.try_initialise(&admin, &wasm_hash),
            Err(Ok(FactoryError::AlreadyInitialised))
        );
    }

    #[test]
    fn registry_tracks_creator_filtered_keys_and_count() {
        let env = Env::default();
        let (client, admin) = setup(&env);
        let creator_a = Address::generate(&env);
        let creator_b = Address::generate(&env);
        client.set_creator_allowed(&admin, &creator_a, &true);
        client.set_creator_allowed(&admin, &creator_b, &true);

        let key_a_1 =
            client.deploy_key(&creator_a, &creator_a, &BytesN::from_array(&env, &[1; 32]));
        let key_a_2 =
            client.deploy_key(&creator_a, &creator_a, &BytesN::from_array(&env, &[2; 32]));
        let key_b_1 =
            client.deploy_key(&creator_b, &creator_b, &BytesN::from_array(&env, &[3; 32]));

        let a_keys = client.get_keys_by_creator(&creator_a);
        let b_keys = client.get_keys_by_creator(&creator_b);
        assert_eq!(a_keys.len(), 2);
        assert_eq!(b_keys.len(), 1);
        assert_eq!(a_keys.get_unchecked(0), key_a_1);
        assert_eq!(a_keys.get_unchecked(1), key_a_2);
        assert_eq!(b_keys.get_unchecked(0), key_b_1);
        assert_eq!(client.get_registry_count(), 3);
    }

    #[test]
    fn registry_paginates_all_keys_by_offset() {
        let env = Env::default();
        let (client, admin) = setup(&env);
        let creator = Address::generate(&env);
        client.set_creator_allowed(&admin, &creator, &true);

        let _key_1 = client.deploy_key(&creator, &creator, &BytesN::from_array(&env, &[11; 32]));
        let key_2 = client.deploy_key(&creator, &creator, &BytesN::from_array(&env, &[12; 32]));
        let key_3 = client.deploy_key(&creator, &creator, &BytesN::from_array(&env, &[13; 32]));
        let _key_4 = client.deploy_key(&creator, &creator, &BytesN::from_array(&env, &[14; 32]));

        let page = client.get_all_keys(&1u32, &2u32);
        assert_eq!(page.len(), 2);
        assert_eq!(page.get_unchecked(0), key_2);
        assert_eq!(page.get_unchecked(1), key_3);
        assert_eq!(client.get_registry_count(), 4);
    }

    #[test]
    fn deprecated_key_is_removed_from_registry() {
        let env = Env::default();
        let (client, admin) = setup(&env);
        let creator = Address::generate(&env);
        client.set_creator_allowed(&admin, &creator, &true);

        let key_1 = client.deploy_key(&creator, &creator, &BytesN::from_array(&env, &[21; 32]));
        let key_2 = client.deploy_key(&creator, &creator, &BytesN::from_array(&env, &[22; 32]));

        client.remove_key(&creator, &creator, &key_1);

        let creator_keys = client.get_keys_by_creator(&creator);
        assert_eq!(creator_keys.len(), 1);
        assert_eq!(creator_keys.get_unchecked(0), key_2);
        assert_eq!(client.get_registry_count(), 1);
        assert_eq!(client.get_all_keys(&0u32, &10u32).len(), 1);
    }

    #[test]
    fn initialise_emits_factory_initialised_event() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(CreatorKeysFactory, ());
        let client = CreatorKeysFactoryClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let wasm_hash = env
            .deployer()
            .upload_contract_wasm(soroban_sdk::Bytes::from_slice(
                &env,
                include_bytes!("../test_wasm/contract.wasm"),
            ));

        client.initialise(&admin, &wasm_hash);
        assert_eq!(env.events().all().len(), 1);

        let mut found = false;
        for (_contract, topics, data) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(&env, &first) == Ok(FACTORY_INIT_EVENT_NAME) {
                    found = true;
                    let ev: FactoryInitializedEvent =
                        FactoryInitializedEvent::try_from_val(&env, &data).unwrap();
                    assert_eq!(ev.admin, admin);
                    assert_eq!(
                        Address::try_from_val(&env, &topics.get(1).unwrap()).unwrap(),
                        admin
                    );
                }
            }
        }
        assert!(found, "expected fct_init event");
    }

    #[test]
    fn set_creator_allowed_emits_event_and_none_on_failure() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(CreatorKeysFactory, ());
        let client = CreatorKeysFactoryClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let wasm_hash = env
            .deployer()
            .upload_contract_wasm(soroban_sdk::Bytes::from_slice(
                &env,
                include_bytes!("../test_wasm/contract.wasm"),
            ));
        client.initialise(&admin, &wasm_hash);

        let creator = Address::generate(&env);
        let stranger = Address::generate(&env);

        // Non-admin fails and emits nothing
        assert_eq!(
            client.try_set_creator_allowed(&stranger, &creator, &true),
            Err(Ok(FactoryError::Unauthorized))
        );
        assert_eq!(env.events().all().len(), 0);

        // Admin succeeds and emits exactly one allowed_set event
        client.set_creator_allowed(&admin, &creator, &true);
        assert_eq!(env.events().all().len(), 1);

        let mut found = false;
        for (_contract, topics, data) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(&env, &first) == Ok(CREATOR_ALLOWED_EVENT_NAME) {
                    found = true;
                    let ev: CreatorAllowedEvent =
                        CreatorAllowedEvent::try_from_val(&env, &data).unwrap();
                    assert_eq!(ev.creator, creator);
                    assert!(ev.allowed);
                    assert_eq!(ev.admin, admin);
                    assert_eq!(
                        Address::try_from_val(&env, &topics.get(1).unwrap()).unwrap(),
                        creator
                    );
                    assert_eq!(
                        Address::try_from_val(&env, &topics.get(2).unwrap()).unwrap(),
                        admin
                    );
                }
            }
        }
        assert!(found, "expected allowed_set event");

        // Disallow emits another event
        client.set_creator_allowed(&admin, &creator, &false);
        assert_eq!(env.events().all().len(), 1);
    }

    #[test]
    fn deploy_key_emits_key_deployed_event() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(CreatorKeysFactory, ());
        let client = CreatorKeysFactoryClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let creator = Address::generate(&env);
        let wasm_hash = env
            .deployer()
            .upload_contract_wasm(soroban_sdk::Bytes::from_slice(
                &env,
                include_bytes!("../test_wasm/contract.wasm"),
            ));
        client.initialise(&admin, &wasm_hash);
        client.set_creator_allowed(&admin, &creator, &true);

        let salt = BytesN::from_array(&env, &[1; 32]);
        let key = client.deploy_key(&creator, &creator, &salt);
        assert_eq!(env.events().all().len(), 1);

        let mut found = false;
        for (_contract, topics, data) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(&env, &first) == Ok(KEY_DEPLOYED_EVENT_NAME) {
                    found = true;
                    let ev: KeyDeployedEvent = KeyDeployedEvent::try_from_val(&env, &data).unwrap();
                    assert_eq!(ev.key, key);
                    assert_eq!(ev.creator, creator);
                    assert_eq!(
                        Address::try_from_val(&env, &topics.get(1).unwrap()).unwrap(),
                        creator
                    );
                }
            }
        }
        assert!(found, "expected key_depl event");
    }

    #[test]
    fn remove_key_emits_key_removed_event() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(CreatorKeysFactory, ());
        let client = CreatorKeysFactoryClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let creator = Address::generate(&env);
        let wasm_hash = env
            .deployer()
            .upload_contract_wasm(soroban_sdk::Bytes::from_slice(
                &env,
                include_bytes!("../test_wasm/contract.wasm"),
            ));
        client.initialise(&admin, &wasm_hash);
        client.set_creator_allowed(&admin, &creator, &true);

        let key_1 = client.deploy_key(&creator, &creator, &BytesN::from_array(&env, &[1; 32]));
        let _key_2 = client.deploy_key(&creator, &creator, &BytesN::from_array(&env, &[2; 32]));

        client.remove_key(&creator, &creator, &key_1);
        assert_eq!(env.events().all().len(), 1);

        let mut found = false;
        for (_contract, topics, data) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(&env, &first) == Ok(KEY_REMOVED_EVENT_NAME) {
                    found = true;
                    let ev: KeyRemovedEvent = KeyRemovedEvent::try_from_val(&env, &data).unwrap();
                    assert_eq!(ev.key, key_1);
                    assert_eq!(ev.creator, creator);
                    assert_eq!(
                        Address::try_from_val(&env, &topics.get(1).unwrap()).unwrap(),
                        key_1
                    );
                }
            }
        }
        assert!(found, "expected key_rem event");

        // Removing an unknown key is a no-op on storage but still authorised for creator;
        // it still writes the (unchanged) registry and emits exactly one event.
        let unknown = Address::generate(&env);
        client.remove_key(&creator, &creator, &unknown);
        assert_eq!(env.events().all().len(), 1);
    }
}
