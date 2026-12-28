#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, Symbol};

/// Persistent role entries are kept alive for about 30 days at 5s ledgers and
/// extended whenever they are read or written.
pub const ROLE_TTL_THRESHOLD: u32 = 100_000;
pub const ROLE_TTL_EXTEND_TO: u32 = 518_400;

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    Admin,
    Operator,
    FeeCollector,
    Pauser,
    Upgrader,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Role(Address, Role),
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum AccessControlError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
}

#[contract]
pub struct AccessControlContract;

/// Role grants are per-account, so they live in persistent storage. Instance
/// storage only holds the bounded admin address.
///
/// Reads prefer the persistent entry and fall back to a legacy instance entry
/// written before this migration, so existing grants keep working.
fn role_granted(env: &Env, key: &DataKey) -> bool {
    if let Some(granted) = env.storage().persistent().get::<_, bool>(key) {
        env.storage()
            .persistent()
            .extend_ttl(key, ROLE_TTL_THRESHOLD, ROLE_TTL_EXTEND_TO);
        return granted;
    }
    env.storage().instance().get(key).unwrap_or(false)
}

fn set_role(env: &Env, key: &DataKey) {
    env.storage().persistent().set(key, &true);
    env.storage()
        .persistent()
        .extend_ttl(key, ROLE_TTL_THRESHOLD, ROLE_TTL_EXTEND_TO);
    // Drop any legacy instance copy so the entry is stored in one place.
    env.storage().instance().remove(key);
}

fn clear_role(env: &Env, key: &DataKey) {
    env.storage().persistent().remove(key);
    env.storage().instance().remove(key);
}

fn require_admin(env: &Env, caller: &Address) -> Result<(), AccessControlError> {
    caller.require_auth();
    if !role_granted(env, &DataKey::Role(caller.clone(), Role::Admin)) {
        return Err(AccessControlError::Unauthorized);
    }
    Ok(())
}

#[contractimpl]
impl AccessControlContract {
    /// Set `admin` to the multisig contract address to require its threshold for
    /// every subsequent role change.
    ///
    /// # Errors
    ///
    /// - `AccessControlError::AlreadyInitialized` if the contract has already been initialized.
    pub fn initialize(env: Env, admin: Address) -> Result<(), AccessControlError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(AccessControlError::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        set_role(&env, &DataKey::Role(admin.clone(), Role::Admin));
        env.events().publish(
            (Symbol::new(&env, "RoleGranted"), admin.clone()),
            Role::Admin,
        );
        Ok(())
    }

    /// Grants `role` to `account` if it is not already granted.
    ///
    /// # Authorization
    ///
    /// The `caller` address must authorize the call and have the `Role::Admin` role.
    ///
    /// # Errors
    ///
    /// - `AccessControlError::Unauthorized` if caller does not have the Admin role.
    ///
    /// # Events
    ///
    /// Emits `RoleGranted` with `account` as the event topic and `role` as the event data when the role is newly granted.
    pub fn grant_role(
        env: Env,
        caller: Address,
        account: Address,
        role: Role,
    ) -> Result<(), AccessControlError> {
        require_admin(&env, &caller)?;
        let key = DataKey::Role(account.clone(), role);
        if !role_granted(&env, &key) {
            set_role(&env, &key);
            env.events()
                .publish((Symbol::new(&env, "RoleGranted"), account), role);
        }
        Ok(())
    }

    /// Revokes `role` from `account` if it is currently granted.
    ///
    /// # Authorization
    ///
    /// The `caller` address must authorize the call and have the `Role::Admin` role.
    ///
    /// # Errors
    ///
    /// - `AccessControlError::Unauthorized` if caller does not have the Admin role.
    ///
    /// # Events
    ///
    /// Emits `RoleRevoked` with `account` as the event topic and `role` as the event data when the role is revoked.
    pub fn revoke_role(
        env: Env,
        caller: Address,
        account: Address,
        role: Role,
    ) -> Result<(), AccessControlError> {
        require_admin(&env, &caller)?;
        let key = DataKey::Role(account.clone(), role);
        if role_granted(&env, &key) {
            clear_role(&env, &key);
            env.events()
                .publish((Symbol::new(&env, "RoleRevoked"), account), role);
        }
        Ok(())
    }

    /// Returns whether `account` has `role`.
    pub fn has_role(env: Env, account: Address, role: Role) -> bool {
        role_granted(&env, &DataKey::Role(account, role))
    }

    /// Returns the configured admin address.
    ///
    /// # Errors
    ///
    /// - `AccessControlError::NotInitialized` if no admin address has been configured.
    pub fn get_admin(env: Env) -> Result<Address, AccessControlError> {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(AccessControlError::NotInitialized)
    }
}

#[cfg(test)]
mod test {
    use super::{AccessControlContract, AccessControlContractClient, AccessControlError, Role};
    use soroban_sdk::{testutils::Address as _, Address, Env};

    #[test]
    fn grants_and_revokes_each_role() {
        let env = Env::default();
        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        let contract_id = env.register(AccessControlContract, ());
        let client = AccessControlContractClient::new(&env, &contract_id);
        env.mock_all_auths();
        client.initialize(&admin);

        let roles = [
            Role::Admin,
            Role::Operator,
            Role::FeeCollector,
            Role::Pauser,
            Role::Upgrader,
        ];
        for role in roles {
            client.grant_role(&admin, &user, &role);
            assert!(client.has_role(&user, &role));
            client.revoke_role(&admin, &user, &role);
            assert!(!client.has_role(&user, &role));
        }
    }

    // Invariant: INV-AUTH-001 (only Admin can change roles).
    #[test]
    fn non_admin_cannot_change_roles() {
        let env = Env::default();
        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        let target = Address::generate(&env);
        let contract_id = env.register(AccessControlContract, ());
        let client = AccessControlContractClient::new(&env, &contract_id);
        env.mock_all_auths();
        client.initialize(&admin);
        assert_eq!(
            client.try_grant_role(&user, &target, &Role::Pauser),
            Err(Ok(AccessControlError::Unauthorized))
        );
    }

    #[test]
    fn many_grants_leave_admin_role_readable_from_persistent_storage() {
        let env = Env::default();
        let admin = Address::generate(&env);
        let contract_id = env.register(AccessControlContract, ());
        let client = AccessControlContractClient::new(&env, &contract_id);
        env.mock_all_auths();
        client.initialize(&admin);
        for _ in 0..50 {
            let user = Address::generate(&env);
            client.grant_role(&admin, &user, &Role::Operator);
            assert!(client.has_role(&user, &Role::Operator));
            env.as_contract(&contract_id, || {
                let key = super::DataKey::Role(user, Role::Operator);
                assert_eq!(env.storage().persistent().get::<_, bool>(&key), Some(true));
                assert!(!env.storage().instance().has(&key));
            });
        }
        assert!(client.has_role(&admin, &Role::Admin));
        assert_eq!(client.get_admin(), admin);
        // Roles must remain persistent, while only the bounded admin address
        // belongs in instance storage.
        env.as_contract(&contract_id, || {
            let key = super::DataKey::Role(admin.clone(), Role::Admin);
            assert_eq!(env.storage().persistent().get::<_, bool>(&key), Some(true));
            assert!(!env.storage().instance().has(&key));
        });
    }

    #[test]
    fn legacy_instance_grant_is_readable_and_revocable() {
        let env = Env::default();
        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        let contract_id = env.register(AccessControlContract, ());
        let client = AccessControlContractClient::new(&env, &contract_id);
        env.mock_all_auths();
        client.initialize(&admin);
        // Simulate a grant written before the migration.
        env.as_contract(&contract_id, || {
            env.storage()
                .instance()
                .set(&super::DataKey::Role(user.clone(), Role::Pauser), &true);
        });
        assert!(client.has_role(&user, &Role::Pauser));
        client.revoke_role(&admin, &user, &Role::Pauser);
        assert!(!client.has_role(&user, &Role::Pauser));
    }
}
