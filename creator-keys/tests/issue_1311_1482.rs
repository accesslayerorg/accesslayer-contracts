use creator_keys::{
    constants, read_holder_registry_bounded, ContractError, CreatorKeysContract, MAX_MERGE_HOLDERS,
    MAX_SNAPSHOT_PRUNE_BATCH,
};
use soroban_sdk::testutils::Address as _;
use soroban_sdk::{Address, Env};

#[test]
fn reserved_error_codes_are_not_reused() {
    assert_eq!(ContractError::LockupActive as u32, 117);
    assert_eq!(ContractError::InvalidHolderCap as u32, 53);
    assert_eq!(ContractError::KeyNotDeprecated as u32, 82);
    assert_eq!(ContractError::AlreadyMigrated as u32, 194);
    assert_eq!(ContractError::TransferNotAllowed as u32, 205);
    assert_eq!(ContractError::TooManyItems as u32, 206);
    assert_eq!(MAX_MERGE_HOLDERS, 1_000);
    assert_eq!(MAX_SNAPSHOT_PRUNE_BATCH, 100);
}

#[test]
fn holder_registry_bound_rejects_oversized_merge() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(CreatorKeysContract, ());
    let creator = Address::generate(&env);

    env.as_contract(&contract_id, || {
        let count_key = constants::storage::holder_registry_count(&creator);
        env.storage()
            .persistent()
            .set(&count_key, &MAX_MERGE_HOLDERS);
        assert_eq!(
            read_holder_registry_bounded(&env, &creator, MAX_MERGE_HOLDERS)
                .unwrap()
                .len(),
            0
        );

        env.storage()
            .persistent()
            .set(&count_key, &(MAX_MERGE_HOLDERS + 1));
        assert_eq!(
            read_holder_registry_bounded(&env, &creator, MAX_MERGE_HOLDERS),
            Err(ContractError::TooManyItems)
        );
    });
}
