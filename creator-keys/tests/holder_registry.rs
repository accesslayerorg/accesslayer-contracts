//! Integration coverage and cost benchmarks for the indexed per-creator holder
//! registry (#1479).

mod contract_test_env;

use contract_test_env::{
    register_creator_keys, register_test_creator, set_pricing_and_fees, test_env_with_auths,
};
use creator_keys::constants::storage;
use creator_keys::{
    ContractError, CREATOR_TTL_LEDGERS, MAX_HOLDER_REGISTRY_BATCH_SIZE, TTL_MIN_EXTENSION_LEDGERS,
};
use soroban_sdk::{
    testutils::{storage::Persistent as _, Address as _, Ledger as _},
    Address, Env, Vec,
};

const KEY_PRICE: i128 = 100;

fn buy_one(
    client: &creator_keys::CreatorKeysContractClient<'_>,
    creator: &Address,
    buyer: &Address,
) {
    let quote = client.get_buy_quote(creator);
    client.buy_key(creator, buyer, &quote.total_amount, &None);
}

fn registry_count_ttl(env: &Env, contract_id: &Address, creator: &Address) -> u32 {
    let key = storage::holder_registry_count(creator);
    env.as_contract(contract_id, || env.storage().persistent().get_ttl(&key))
}

fn registry_entry_ttl(env: &Env, contract_id: &Address, creator: &Address, index: u32) -> u32 {
    let key = storage::holder_registry_entry(creator, index);
    env.as_contract(contract_id, || env.storage().persistent().get_ttl(&key))
}

#[test]
fn records_buyers_once_and_keeps_zero_balance_holders() {
    let env = test_env_with_auths();
    let (client, contract_id) = register_creator_keys(&env);
    set_pricing_and_fees(&env, &client, KEY_PRICE, 9_000, 1_000);
    let creator = register_test_creator(&env, &client, "alice");
    let buyer = Address::generate(&env);

    assert!(client.get_holder_registry(&creator).is_empty());
    assert_eq!(client.get_holder_registry_count(&creator), 0);
    assert_eq!(client.get_holder_registry_at(&creator, &0), None);

    buy_one(&client, &creator, &buyer);
    buy_one(&client, &creator, &buyer);
    buy_one(&client, &creator, &buyer);

    let registry = client.get_holder_registry(&creator);
    assert_eq!(registry.len(), 1);
    assert_eq!(registry.get(0), Some(buyer.clone()));
    assert_eq!(client.get_holder_registry_count(&creator), 1);
    assert_eq!(
        client.get_holder_registry_at(&creator, &0),
        Some(buyer.clone())
    );

    // New holders must be written to indexed entries rather than the legacy vector.
    let has_legacy = env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .has(&storage::holder_registry(&creator))
    });
    assert!(!has_legacy);

    let recipient = Address::generate(&env);
    client.transfer_keys(&creator, &buyer, &recipient, &1);
    client.transfer_keys(&creator, &buyer, &recipient, &1);

    let batch_recipient = Address::generate(&env);
    let mut transfers = Vec::new(&env);
    transfers.push_back((batch_recipient.clone(), 1));
    client.batch_transfer_keys(&creator, &recipient, &transfers);

    let spender = Address::generate(&env);
    let delegated_recipient = Address::generate(&env);
    client.approve(&buyer, &spender, &creator, &1);
    client.transfer_from(&spender, &buyer, &delegated_recipient, &creator, &1);

    let registry = client.get_holder_registry(&creator);
    assert_eq!(registry.len(), 4);
    assert_eq!(registry.get(0), Some(buyer.clone()));
    assert_eq!(registry.get(1), Some(recipient.clone()));
    assert_eq!(registry.get(2), Some(batch_recipient.clone()));
    assert_eq!(registry.get(3), Some(delegated_recipient.clone()));
    assert_eq!(client.get_holder_registry_count(&creator), 4);
    assert_eq!(client.get_holder_registry_range(&creator, &0, &4), registry);
    assert_eq!(client.get_key_balance(&creator, &buyer), 0);
}

#[test]
fn registry_reads_and_writes_extend_ttl() {
    let env = test_env_with_auths();
    let (client, contract_id) = register_creator_keys(&env);
    env.deployer().extend_ttl(
        contract_id.clone(),
        CREATOR_TTL_LEDGERS,
        CREATOR_TTL_LEDGERS,
    );
    set_pricing_and_fees(&env, &client, KEY_PRICE, 9_000, 1_000);
    let creator = register_test_creator(&env, &client, "alice");
    let buyer = Address::generate(&env);
    buy_one(&client, &creator, &buyer);

    assert!(
        registry_count_ttl(&env, &contract_id, &creator) >= CREATOR_TTL_LEDGERS - 1,
        "the registry count write should extend the entry to the full TTL window"
    );
    assert!(
        registry_entry_ttl(&env, &contract_id, &creator, 0) >= CREATOR_TTL_LEDGERS - 1,
        "the indexed holder entry write should extend to the full TTL window"
    );

    let mut ledger = env.ledger().get();
    ledger.sequence_number += CREATOR_TTL_LEDGERS - 100;
    env.ledger().set(ledger);
    let before_count = registry_count_ttl(&env, &contract_id, &creator);
    let before_entry = registry_entry_ttl(&env, &contract_id, &creator, 0);
    assert!(before_count < TTL_MIN_EXTENSION_LEDGERS);
    assert!(before_entry < TTL_MIN_EXTENSION_LEDGERS);

    assert_eq!(client.get_holder_registry(&creator).get(0), Some(buyer));
    let after_count = registry_count_ttl(&env, &contract_id, &creator);
    let after_entry = registry_entry_ttl(&env, &contract_id, &creator, 0);
    assert!(
        after_count >= TTL_MIN_EXTENSION_LEDGERS,
        "reading the registry should refresh count TTL: before={before_count}, after={after_count}"
    );
    assert!(
        after_entry >= TTL_MIN_EXTENSION_LEDGERS,
        "reading the registry should refresh entry TTL: before={before_entry}, after={after_entry}"
    );

    // Bounded-batch TTL maintenance refreshes indexed entries cleanly.
    env.deployer().extend_ttl(
        contract_id.clone(),
        CREATOR_TTL_LEDGERS,
        CREATOR_TTL_LEDGERS,
    );
    let mut ledger = env.ledger().get();
    ledger.sequence_number += CREATOR_TTL_LEDGERS - 100;
    env.ledger().set(ledger);
    assert_eq!(client.bump_holder_registry_ttl(&creator, &0, &10), 1);
    assert!(registry_entry_ttl(&env, &contract_id, &creator, 0) >= TTL_MIN_EXTENSION_LEDGERS);
}

#[test]
fn index_and_range_views_preserve_order_and_enforce_batch_limits() {
    let env = test_env_with_auths();
    env.cost_estimate().budget().reset_unlimited();
    let (client, _) = register_creator_keys(&env);
    set_pricing_and_fees(&env, &client, KEY_PRICE, 9_000, 1_000);
    let creator = register_test_creator(&env, &client, "paged");

    let mut expected = Vec::new(&env);
    for _ in 0..12u32 {
        let holder = Address::generate(&env);
        buy_one(&client, &creator, &holder);
        expected.push_back(holder);
    }

    assert_eq!(client.get_holder_registry_count(&creator), 12);
    assert_eq!(client.get_holder_registry(&creator), expected);

    // Single-index reads match insertion order and return None past the end.
    for i in 0..12u32 {
        assert_eq!(client.get_holder_registry_at(&creator, &i), expected.get(i));
    }
    assert_eq!(client.get_holder_registry_at(&creator, &12), None);

    // Paginated range reads reconstruct the exact full registry in order.
    let mut reconstructed = Vec::new(&env);
    let mut offset = 0u32;
    while offset < 12 {
        let page = client.get_holder_registry_range(&creator, &offset, &5);
        for addr in page.iter() {
            reconstructed.push_back(addr);
        }
        offset += 5;
    }
    assert_eq!(reconstructed, expected);
    assert!(client
        .get_holder_registry_range(&creator, &20, &5)
        .is_empty());

    // Invalid batch limits fail closed.
    assert_eq!(
        client.try_get_holder_registry_range(&creator, &0, &0),
        Err(Ok(ContractError::BatchSizeExceeded))
    );
    assert_eq!(
        client.try_get_holder_registry_range(&creator, &0, &(MAX_HOLDER_REGISTRY_BATCH_SIZE + 1)),
        Err(Ok(ContractError::BatchSizeExceeded))
    );
    assert_eq!(
        client.try_bump_holder_registry_ttl(&creator, &0, &0),
        Err(Ok(ContractError::BatchSizeExceeded))
    );
}

#[test]
fn migrates_legacy_vector_registry_in_bounded_batches_without_losing_entries() {
    let env = test_env_with_auths();
    env.cost_estimate().budget().reset_unlimited();
    let (client, contract_id) = register_creator_keys(&env);
    let admin = set_pricing_and_fees(&env, &client, KEY_PRICE, 9_000, 1_000);
    let creator = register_test_creator(&env, &client, "legacy");

    // Seed a pre-upgrade legacy Vec<Address> registry with 135 entries.
    let mut legacy = Vec::new(&env);
    for _ in 0..135u32 {
        legacy.push_back(Address::generate(&env));
    }
    env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .set(&storage::holder_registry(&creator), &legacy);
    });

    // Non-admin cannot invoke migration.
    let stranger = Address::generate(&env);
    assert_eq!(
        client.try_migrate_holder_registry(&stranger, &creator, &50),
        Err(Ok(ContractError::Unauthorized))
    );
    assert_eq!(
        client.try_migrate_holder_registry(&admin, &creator, &0),
        Err(Ok(ContractError::BatchSizeExceeded))
    );
    assert_eq!(
        client.try_migrate_holder_registry(&admin, &creator, &(MAX_HOLDER_REGISTRY_BATCH_SIZE + 1)),
        Err(Ok(ContractError::BatchSizeExceeded))
    );

    // Pre-migration views already return the exact legacy sequence.
    assert_eq!(client.get_holder_registry_count(&creator), 135);
    assert_eq!(client.get_holder_registry(&creator), legacy);
    assert_eq!(client.get_holder_registry_at(&creator, &0), legacy.get(0));
    assert_eq!(
        client.get_holder_registry_at(&creator, &134),
        legacy.get(134)
    );

    // Batch 1: 0..50
    assert_eq!(client.migrate_holder_registry(&admin, &creator, &50), 50);
    // Mid-migration views remain seamless and order-preserving.
    assert_eq!(client.get_holder_registry_count(&creator), 135);
    assert_eq!(client.get_holder_registry(&creator), legacy);
    let cross_boundary = client.get_holder_registry_range(&creator, &45, &10);
    assert_eq!(cross_boundary.len(), 10);
    for i in 0..10u32 {
        assert_eq!(cross_boundary.get(i), legacy.get(45 + i));
    }

    // Batch 2: 50..100
    assert_eq!(client.migrate_holder_registry(&admin, &creator, &50), 50);
    assert_eq!(client.get_holder_registry(&creator), legacy);

    // Batch 3: 100..135 (finishes and removes legacy vector + cursor)
    assert_eq!(client.migrate_holder_registry(&admin, &creator, &50), 35);
    // Idempotent subsequent call returns 0.
    assert_eq!(client.migrate_holder_registry(&admin, &creator, &50), 0);

    let (has_legacy, has_cursor) = env.as_contract(&contract_id, || {
        (
            env.storage()
                .persistent()
                .has(&storage::holder_registry(&creator)),
            env.storage()
                .persistent()
                .has(&storage::holder_registry_migration_cursor(&creator)),
        )
    });
    assert!(!has_legacy);
    assert!(!has_cursor);

    // All 135 entries survive in identical order in indexed storage.
    assert_eq!(client.get_holder_registry_count(&creator), 135);
    assert_eq!(client.get_holder_registry(&creator), legacy);

    // Appending a new buyer after migration places them at index 135.
    let newcomer = Address::generate(&env);
    buy_one(&client, &creator, &newcomer);
    assert_eq!(client.get_holder_registry_count(&creator), 136);
    assert_eq!(
        client.get_holder_registry_at(&creator, &135),
        Some(newcomer)
    );
}

#[test]
fn buy_on_unmigrated_legacy_registry_migrates_without_losing_entries() {
    let env = test_env_with_auths();
    let (client, contract_id) = register_creator_keys(&env);
    set_pricing_and_fees(&env, &client, KEY_PRICE, 9_000, 1_000);
    let creator = register_test_creator(&env, &client, "auto_mig");

    let h0 = Address::generate(&env);
    let h1 = Address::generate(&env);
    let h2 = Address::generate(&env);
    let mut legacy = Vec::new(&env);
    legacy.push_back(h0.clone());
    legacy.push_back(h1.clone());
    legacy.push_back(h2.clone());

    env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .set(&storage::holder_registry(&creator), &legacy);
    });

    let h3 = Address::generate(&env);
    buy_one(&client, &creator, &h3);

    let has_legacy = env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .has(&storage::holder_registry(&creator))
    });
    assert!(!has_legacy);

    let registry = client.get_holder_registry(&creator);
    assert_eq!(registry.len(), 4);
    assert_eq!(registry.get(0), Some(h0));
    assert_eq!(registry.get(1), Some(h1));
    assert_eq!(registry.get(2), Some(h2));
    assert_eq!(registry.get(3), Some(h3));
}

#[test]
fn benchmark_indexed_holder_insert_is_o1_across_thousands_of_holders() {
    let env = test_env_with_auths();
    let (client, contract_id) = register_creator_keys(&env);
    set_pricing_and_fees(&env, &client, KEY_PRICE, 9_000, 1_000);
    let creator = register_test_creator(&env, &client, "bench_thousands");

    // Seed indexed holder entries directly in storage to measure buy_key
    // insertion cost at N = 10, 500, 1_000, and 2_000 holders.
    let seed_to = |target: u32| {
        env.cost_estimate().budget().reset_unlimited();
        env.as_contract(&contract_id, || {
            let count_key = storage::holder_registry_count(&creator);
            let mut count: u32 = env.storage().persistent().get(&count_key).unwrap_or(0);
            while count < target {
                let holder = Address::generate(&env);
                env.storage()
                    .persistent()
                    .set(&storage::holder_registry_entry(&creator, count), &holder);
                env.storage()
                    .persistent()
                    .set(&storage::holder_registry_seen(&creator, &holder), &count);
                count += 1;
            }
            env.storage().persistent().set(&count_key, &count);
        });
    };

    let measure_insert = || -> (u32, u32, u32, u32, u32, i64) {
        let buyer = Address::generate(&env);
        let quote = client.get_buy_quote(&creator);
        env.cost_estimate().budget().reset_unlimited();
        client.buy_key(&creator, &buyer, &quote.total_amount, &None);
        let res = env.cost_estimate().resources();
        (
            res.read_entries,
            res.write_entries,
            res.read_bytes,
            res.write_bytes,
            res.persistent_entry_rent_bumps,
            res.persistent_rent_ledger_bytes,
        )
    };

    // Perform one warm-up buy so first-buy creator initialization keys
    // (created_at_ledger, analytics, etc.) are already populated before
    // comparing steady-state holder insertions across N = 10..2,000.
    buy_one(&client, &creator, &Address::generate(&env));

    seed_to(10);
    let res_10 = measure_insert();

    seed_to(500);
    let res_500 = measure_insert();

    seed_to(1_000);
    let res_1000 = measure_insert();

    seed_to(2_000);
    let res_2000 = measure_insert();

    // Verify bounded range read works cleanly at the tail of a 2,001-holder registry.
    env.cost_estimate().budget().reset_unlimited();
    assert_eq!(client.get_holder_registry_count(&creator), 2_001);
    let tail_page = client.get_holder_registry_range(&creator, &1_951, &50);
    assert_eq!(tail_page.len(), 50);
    assert!(client.get_holder_registry_at(&creator, &2_000).is_some());

    // O(1) footprint & ledger I/O check: adding a new holder must read, write,
    // and rent-bump the exact same number of entries and bytes regardless of
    // whether the registry already holds 10, 500, 1,000, or 2,000 holders.
    assert_eq!(
        res_500, res_10,
        "insert storage resources grew at N=500: n10={res_10:?}, n500={res_500:?}"
    );
    assert_eq!(
        res_1000, res_10,
        "insert storage resources grew at N=1000: n10={res_10:?}, n1000={res_1000:?}"
    );
    assert_eq!(
        res_2000, res_10,
        "insert storage resources grew at N=2000: n10={res_10:?}, n2000={res_2000:?}"
    );
}
