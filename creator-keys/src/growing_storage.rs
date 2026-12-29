//! Storage helpers for per-record data that grows with users, proposals, epochs
//! or observations.
//!
//! Instance storage shares one size-limited ledger entry and is loaded on every
//! call, so growing data must live in persistent storage. Values written before
//! this module existed may still sit in instance storage. Reads fall back to
//! that legacy copy, and writes remove it, so each value ends up in one place.
//!
//! Bounded configuration (admin addresses, TWAP config) stays in instance
//! storage and does not use this module.

use soroban_sdk::{Env, IntoVal, TryFromVal, Val};

/// Persistent entries are extended to ~30 days at 5s ledgers when touched.
pub const GROWING_TTL_THRESHOLD: u32 = 100_000;
pub const GROWING_TTL_EXTEND_TO: u32 = 518_400;

/// Access to growing per-record data. Obtain it with `env.growing()`.
pub struct Growing<'a> {
    env: &'a Env,
}

pub trait GrowingStorage {
    fn growing(&self) -> Growing<'_>;
}

impl GrowingStorage for Env {
    fn growing(&self) -> Growing<'_> {
        Growing { env: self }
    }
}

impl<'a> Growing<'a> {
    /// Reads from persistent storage, falling back to a legacy instance entry.
    pub fn get<K, V>(&self, key: &K) -> Option<V>
    where
        K: IntoVal<Env, Val>,
        V: TryFromVal<Env, Val>,
    {
        let persistent = self.env.storage().persistent();
        if persistent.has(key) {
            persistent.extend_ttl(key, GROWING_TTL_THRESHOLD, GROWING_TTL_EXTEND_TO);
            return persistent.get(key);
        }
        self.env.storage().instance().get(key)
    }

    /// Writes to persistent storage and removes any legacy instance copy.
    pub fn set<K, V>(&self, key: &K, value: &V)
    where
        K: IntoVal<Env, Val>,
        V: IntoVal<Env, Val>,
    {
        let persistent = self.env.storage().persistent();
        persistent.set(key, value);
        persistent.extend_ttl(key, GROWING_TTL_THRESHOLD, GROWING_TTL_EXTEND_TO);
        self.env.storage().instance().remove(key);
    }

    pub fn has<K>(&self, key: &K) -> bool
    where
        K: IntoVal<Env, Val>,
    {
        self.env.storage().persistent().has(key) || self.env.storage().instance().has(key)
    }

    pub fn remove<K>(&self, key: &K)
    where
        K: IntoVal<Env, Val>,
    {
        self.env.storage().persistent().remove(key);
        self.env.storage().instance().remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::GrowingStorage;
    use soroban_sdk::{contract, contractimpl, contracttype, Env};

    #[contract]
    pub struct GrowingTestContract;

    #[contractimpl]
    impl GrowingTestContract {
        pub fn noop() {}
    }

    #[contracttype]
    #[derive(Clone)]
    enum TKey {
        Record(u32),
    }

    fn setup() -> (Env, soroban_sdk::Address) {
        let env = Env::default();
        let id = env.register(GrowingTestContract, ());
        (env, id)
    }

    #[test]
    fn set_writes_persistent_and_not_instance() {
        let (env, id) = setup();
        env.as_contract(&id, || {
            env.growing().set(&TKey::Record(1), &42i128);
            assert_eq!(env.growing().get::<_, i128>(&TKey::Record(1)), Some(42));
            assert!(env.storage().persistent().has(&TKey::Record(1)));
            assert!(!env.storage().instance().has(&TKey::Record(1)));
        });
    }

    #[test]
    fn legacy_instance_value_is_readable() {
        let (env, id) = setup();
        env.as_contract(&id, || {
            env.storage().instance().set(&TKey::Record(7), &5u32);
            assert_eq!(env.growing().get::<_, u32>(&TKey::Record(7)), Some(5));
            assert!(env.growing().has(&TKey::Record(7)));
        });
    }

    #[test]
    fn set_moves_legacy_value_out_of_instance() {
        let (env, id) = setup();
        env.as_contract(&id, || {
            env.storage().instance().set(&TKey::Record(9), &5u32);
            env.growing().set(&TKey::Record(9), &6u32);
            assert!(!env.storage().instance().has(&TKey::Record(9)));
            assert_eq!(env.growing().get::<_, u32>(&TKey::Record(9)), Some(6));
        });
    }

    #[test]
    fn remove_clears_both_copies() {
        let (env, id) = setup();
        env.as_contract(&id, || {
            env.storage().instance().set(&TKey::Record(3), &1u32);
            env.growing().set(&TKey::Record(4), &2u32);
            env.growing().remove(&TKey::Record(3));
            env.growing().remove(&TKey::Record(4));
            assert!(!env.growing().has(&TKey::Record(3)));
            assert!(!env.growing().has(&TKey::Record(4)));
        });
    }

    #[test]
    fn missing_key_reads_none() {
        let (env, id) = setup();
        env.as_contract(&id, || {
            assert_eq!(env.growing().get::<_, u32>(&TKey::Record(99)), None);
            assert!(!env.growing().has(&TKey::Record(99)));
        });
    }

    // Many users must not grow instance storage: no per-user key lands there.
    #[test]
    fn many_records_leave_instance_storage_empty() {
        let (env, id) = setup();
        env.as_contract(&id, || {
            for i in 0..200u32 {
                env.growing().set(&TKey::Record(i), &(i as i128));
            }
            for i in 0..200u32 {
                assert!(!env.storage().instance().has(&TKey::Record(i)));
                assert_eq!(
                    env.growing().get::<_, i128>(&TKey::Record(i)),
                    Some(i as i128)
                );
            }
        });
    }
}
