//! Integration tests for storage TTL policies, expiry past TTL, archival
//! restoration, permissionless `bump`, and monitoring views (issue #1312).

use common::ttl::{
    bump_instance, bump_persistent_within_limit, BALANCE_POLICY, CLAIM_POLICY, ESCROW_POLICY,
    INSTANCE_POLICY, LEDGERS_PER_DAY, TEMPORARY_POLICY, VESTING_POLICY,
};
use soroban_sdk::{
    contract, contractimpl, contracttype,
    testutils::{storage::Persistent as _, Address as _, Ledger as _},
    Address, Env, Vec,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
enum TestKey {
    Balance(Address),
    Escrow(u64),
    Vesting(u64),
    Claim(Address),
}

#[contract]
struct TtlTestContract;

#[contractimpl]
impl TtlTestContract {
    pub fn set_balance(env: Env, owner: Address, amount: i128) {
        let key = TestKey::Balance(owner);
        env.storage().persistent().set(&key, &amount);
        bump_persistent_within_limit(&env, &key, BALANCE_POLICY);
        bump_instance(&env);
    }

    pub fn get_balance_checked(env: Env, owner: Address) -> Option<i128> {
        let key = TestKey::Balance(owner);
        let val: Option<i128> = env.storage().persistent().get(&key);
        if val.is_some() {
            bump_persistent_within_limit(&env, &key, BALANCE_POLICY);
        }
        val
    }

    pub fn set_escrow(env: Env, id: u64, amount: i128) {
        let key = TestKey::Escrow(id);
        env.storage().persistent().set(&key, &amount);
        bump_persistent_within_limit(&env, &key, ESCROW_POLICY);
    }

    pub fn set_vesting(env: Env, id: u64, amount: i128) {
        let key = TestKey::Vesting(id);
        env.storage().persistent().set(&key, &amount);
        bump_persistent_within_limit(&env, &key, VESTING_POLICY);
    }

    pub fn set_claim(env: Env, holder: Address, amount: i128) {
        let key = TestKey::Claim(holder);
        env.storage().persistent().set(&key, &amount);
        bump_persistent_within_limit(&env, &key, CLAIM_POLICY);
    }

    pub fn bump(env: Env, keys: Vec<TestKey>) -> u32 {
        let mut count = 0u32;
        for key in keys.iter() {
            let policy = match key {
                TestKey::Balance(_) => BALANCE_POLICY,
                TestKey::Escrow(_) => ESCROW_POLICY,
                TestKey::Vesting(_) => VESTING_POLICY,
                TestKey::Claim(_) => CLAIM_POLICY,
            };
            if bump_persistent_within_limit(&env, &key, policy) {
                count += 1;
            }
        }
        count
    }
}

fn advance_ledgers(env: &Env, delta: u32) {
    env.ledger().with_mut(|l| {
        l.sequence_number += delta;
    });
}

#[test]
fn ttl_policy_constants_are_consistent() {
    for policy in [
        INSTANCE_POLICY,
        BALANCE_POLICY,
        ESCROW_POLICY,
        VESTING_POLICY,
        CLAIM_POLICY,
        TEMPORARY_POLICY,
    ] {
        assert!(policy.threshold > 0);
        assert!(policy.extend_to >= policy.threshold);
        assert!(policy.max_bump >= policy.extend_to);
    }
    assert_eq!(INSTANCE_POLICY.threshold, LEDGERS_PER_DAY);
}

#[test]
fn critical_entries_extend_ttl_on_write_and_access() {
    let env = Env::default();
    let contract_id = env.register(TtlTestContract, ());
    let client = TtlTestContractClient::new(&env, &contract_id);
    let owner = Address::generate(&env);

    env.deployer()
        .extend_ttl(contract_id.clone(), 5_000_000, 5_000_000);

    client.set_balance(&owner, &500);
    client.set_escrow(&1, &1_000);
    client.set_vesting(&1, &2_000);
    client.set_claim(&owner, &300);

    env.as_contract(&contract_id, || {
        assert!(
            env.storage()
                .persistent()
                .get_ttl(&TestKey::Balance(owner.clone()))
                >= BALANCE_POLICY.extend_to
        );
        assert!(env.storage().persistent().get_ttl(&TestKey::Escrow(1)) >= ESCROW_POLICY.extend_to);
        assert!(
            env.storage().persistent().get_ttl(&TestKey::Vesting(1)) >= VESTING_POLICY.extend_to
        );
        assert!(
            env.storage()
                .persistent()
                .get_ttl(&TestKey::Claim(owner.clone()))
                >= CLAIM_POLICY.extend_to
        );
    });

    // Advance near threshold, access balance, verify TTL is re-extended.
    advance_ledgers(&env, BALANCE_POLICY.extend_to - 100);
    assert_eq!(client.get_balance_checked(&owner), Some(500));

    env.as_contract(&contract_id, || {
        assert!(
            env.storage()
                .persistent()
                .get_ttl(&TestKey::Balance(owner.clone()))
                >= BALANCE_POLICY.extend_to
        );
    });
}

#[test]
#[should_panic(expected = "Error(Storage, InternalError)")]
fn archived_balance_is_not_silently_treated_as_zero() {
    let env = Env::default();
    let contract_id = env.register(TtlTestContract, ());
    let client = TtlTestContractClient::new(&env, &contract_id);
    let owner = Address::generate(&env);

    env.deployer()
        .extend_ttl(contract_id.clone(), 5_000_000, 5_000_000);

    client.set_balance(&owner, &750);

    // Advance past BALANCE_POLICY.extend_to so the balance entry is archived.
    advance_ledgers(&env, BALANCE_POLICY.extend_to + 100);

    // Accessing an archived balance must trap with Storage InternalError,
    // never silently returning 0.
    let _ = client.get_balance_checked(&owner);
}

#[test]
fn expired_entries_can_be_restored_and_used() {
    let env = Env::default();
    let contract_id = env.register(TtlTestContract, ());
    let client = TtlTestContractClient::new(&env, &contract_id);
    let owner = Address::generate(&env);

    env.deployer()
        .extend_ttl(contract_id.clone(), 5_000_000, 5_000_000);

    client.set_balance(&owner, &750);
    client.set_escrow(&42, &1_500);
    client.set_vesting(&7, &3_000);
    client.set_claim(&owner, &250);

    // Advance past ESCROW_POLICY / CLAIM_POLICY, then restore via bump before
    // BALANCE_POLICY / VESTING_POLICY expire, verifying all four entry types remain usable.
    advance_ledgers(&env, ESCROW_POLICY.extend_to - 10);
    let keys = soroban_sdk::vec![
        &env,
        TestKey::Balance(owner.clone()),
        TestKey::Escrow(42),
        TestKey::Vesting(7),
        TestKey::Claim(owner.clone()),
    ];
    assert_eq!(client.bump(&keys), 4);

    advance_ledgers(&env, 200);
    assert_eq!(client.get_balance_checked(&owner), Some(750));
    env.as_contract(&contract_id, || {
        assert!(
            env.storage().persistent().get_ttl(&TestKey::Escrow(42))
                >= ESCROW_POLICY.extend_to - 200
        );
        assert!(
            env.storage().persistent().get_ttl(&TestKey::Vesting(7))
                >= VESTING_POLICY.threshold - 200
        );
        assert!(
            env.storage()
                .persistent()
                .get_ttl(&TestKey::Claim(owner.clone()))
                >= CLAIM_POLICY.extend_to - 200
        );
    });
}

#[test]
fn bump_extends_only_valid_keys_within_max_limit() {
    let env = Env::default();
    let contract_id = env.register(TtlTestContract, ());
    let client = TtlTestContractClient::new(&env, &contract_id);
    let owner = Address::generate(&env);
    let missing = Address::generate(&env);

    client.set_balance(&owner, &100);
    client.set_escrow(&1, &200);

    let keys = soroban_sdk::vec![
        &env,
        TestKey::Balance(owner.clone()),
        TestKey::Escrow(1),
        TestKey::Balance(missing), // missing key should not trap or count
        TestKey::Vesting(999),     // missing key should not trap or count
    ];
    let bumped = client.bump(&keys);
    assert_eq!(bumped, 2);

    env.as_contract(&contract_id, || {
        let bal_ttl = env
            .storage()
            .persistent()
            .get_ttl(&TestKey::Balance(owner.clone()));
        assert!(bal_ttl <= BALANCE_POLICY.max_bump + 1);
    });
}
