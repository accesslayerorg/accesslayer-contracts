//! Deterministic tests for fee split logic and contract integration.
//!
//! The `fee_split_*`, `set_fee_split_*` and routing tests cover the per-key
//! treasury routing added in issue #1514.

mod contract_test_env;

use contract_test_env::{
    assert_event, register_creator_keys, register_test_creator, test_env_with_auths,
};
use creator_keys::fee_split::{split_fee, FeeSplitConfig};
use creator_keys::{events, ContractError, CreatorKeysContract, CreatorKeysContractClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    Address, Env,
};

#[test]
fn test_set_and_get_fee_config() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);

    let admin = soroban_sdk::Address::generate(&env);
    client.set_protocol_admin(&admin, &admin);
    client.set_fee_config(&admin, &9000u32, &1000u32);

    let config = client.get_fee_config();
    let config = config.unwrap();
    assert_eq!(config.creator_bps, 9000);
    assert_eq!(config.protocol_bps, 1000);
}

#[test]
fn test_compute_fees_for_payment() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);
    let admin = soroban_sdk::Address::generate(&env);
    client.set_protocol_admin(&admin, &admin);

    client.set_fee_config(&admin, &9000u32, &1000u32);

    let (creator, protocol) = client.compute_fees_for_payment(&1000i128);
    assert_eq!(creator, 900);
    assert_eq!(protocol, 100);
    assert_eq!(creator + protocol, 1000);
}

#[test]
fn test_set_fee_config_invalid_sum_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);
    let admin = soroban_sdk::Address::generate(&env);
    client.set_protocol_admin(&admin, &admin);

    let result = client.try_set_fee_config(&admin, &8000u32, &3000u32);
    assert_eq!(result, Err(Ok(ContractError::InvalidFeeConfig)));
}

#[test]
fn test_set_fee_config_max_protocol_bps_succeeds() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);
    let admin = soroban_sdk::Address::generate(&env);
    client.set_protocol_admin(&admin, &admin);

    client.set_fee_config(&admin, &5000u32, &5000u32);
    let config = client.get_fee_config().unwrap();
    assert_eq!(config.creator_bps, 5000);
    assert_eq!(config.protocol_bps, 5000);
}

#[test]
fn test_set_fee_config_max_creator_bps_succeeds() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);
    let admin = soroban_sdk::Address::generate(&env);
    client.set_protocol_admin(&admin, &admin);

    client.set_fee_config(&admin, &10000u32, &0u32);
    let config = client.get_fee_config().unwrap();
    assert_eq!(config.creator_bps, 10000);
    assert_eq!(config.protocol_bps, 0);
}

#[test]
fn test_set_fee_config_creator_bps_above_max_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);
    let admin = soroban_sdk::Address::generate(&env);
    client.set_protocol_admin(&admin, &admin);

    let result = client.try_set_fee_config(&admin, &10001u32, &0u32);
    assert_eq!(result, Err(Ok(ContractError::InvalidFeeConfig)));
}

#[test]
fn test_set_fee_config_protocol_bps_above_max_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);
    let admin = soroban_sdk::Address::generate(&env);
    client.set_protocol_admin(&admin, &admin);

    let result = client.try_set_fee_config(&admin, &0u32, &10001u32);
    assert_eq!(result, Err(Ok(ContractError::ProtocolFeeExceedsCap)));
}

#[test]
fn test_compute_fees_without_config_fails() {
    let env = Env::default();
    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);

    let result = client.try_compute_fees_for_payment(&1000i128);
    assert_eq!(result, Err(Ok(ContractError::FeeConfigNotSet)));
}

const KEY_PRICE: i128 = 10_000;

fn setup_admin_and_key(env: &Env) -> (CreatorKeysContractClient<'_>, Address, Address, Address) {
    let (client, contract_id) = register_creator_keys(env);
    let admin = Address::generate(env);
    client.set_protocol_admin(&admin, &admin);
    client.set_key_price(&admin, &KEY_PRICE);
    let key_id = register_test_creator(env, &client, "split_creator");
    (client, contract_id, admin, key_id)
}

fn setup_fee_routing(env: &Env) -> (CreatorKeysContractClient<'_>, Address, Address, Address) {
    let (client, contract_id, admin, key_id) = setup_admin_and_key(env);
    let treasury = Address::generate(env);
    client.set_treasury_address(&admin, &treasury);
    // 1% configured trade fee. The dynamic fee tier also applies on the first
    // trade, so assertions below derive the exact fee from the trade amount.
    client.set_protocol_fee(&admin, &Some(100u32), &treasury);
    client.set_launch_penalty(&key_id, &0u32);
    client.set_fee_split(&admin, &key_id, &3_333u32, &3_333u32, &3_334u32);
    (client, contract_id, key_id, treasury)
}

#[test]
fn set_fee_split_accepts_bps_summing_to_10000() {
    let env = test_env_with_auths();
    let (client, _contract_id, admin, key_id) = setup_admin_and_key(&env);

    client.set_fee_split(&admin, &key_id, &3_000u32, &5_000u32, &2_000u32);

    let view = client.get_fee_split(&key_id);
    assert!(view.is_configured);
    assert_eq!(view.treasury_bps, 3_000);
    assert_eq!(view.creator_bps, 5_000);
    assert_eq!(view.lp_pool_bps, 2_000);
}

#[test]
fn set_fee_split_rejects_sum_below_10000() {
    let env = test_env_with_auths();
    let (client, _contract_id, admin, key_id) = setup_admin_and_key(&env);

    let result = client.try_set_fee_split(&admin, &key_id, &3_000u32, &5_000u32, &1_999u32);
    assert_eq!(result, Err(Ok(ContractError::InvalidFeeConfig)));
}

#[test]
fn set_fee_split_rejects_sum_above_10000() {
    let env = test_env_with_auths();
    let (client, _contract_id, admin, key_id) = setup_admin_and_key(&env);

    let result = client.try_set_fee_split(&admin, &key_id, &3_000u32, &5_000u32, &2_001u32);
    assert_eq!(result, Err(Ok(ContractError::InvalidFeeConfig)));
}

#[test]
fn non_admin_cannot_set_fee_split() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, key_id) = setup_admin_and_key(&env);
    let outsider = Address::generate(&env);

    let result = client.try_set_fee_split(&outsider, &key_id, &3_000u32, &5_000u32, &2_000u32);
    assert_eq!(result, Err(Ok(ContractError::Unauthorized)));
}

#[test]
fn non_admin_cannot_update_treasury_address() {
    let env = test_env_with_auths();
    let (client, _contract_id, _admin, _key_id) = setup_admin_and_key(&env);
    let outsider = Address::generate(&env);
    let treasury = Address::generate(&env);

    let result = client.try_set_treasury_address(&outsider, &treasury);
    assert_eq!(result, Err(Ok(ContractError::Unauthorized)));
}

#[test]
fn updating_treasury_address_keeps_split_percentages() {
    let env = test_env_with_auths();
    let (client, _contract_id, admin, key_id) = setup_admin_and_key(&env);
    let first = Address::generate(&env);
    let second = Address::generate(&env);

    client.set_treasury_address(&admin, &first);
    client.set_fee_split(&admin, &key_id, &3_000u32, &5_000u32, &2_000u32);

    client.set_treasury_address(&admin, &second);

    let view = client.get_fee_split(&key_id);
    assert_eq!(view.treasury_bps, 3_000);
    assert_eq!(view.creator_bps, 5_000);
    assert_eq!(view.lp_pool_bps, 2_000);
    assert_eq!(view.treasury_address, Some(second));
}

#[test]
fn get_fee_split_reports_unconfigured_key() {
    let env = test_env_with_auths();
    let (client, _contract_id, admin, key_id) = setup_admin_and_key(&env);
    let treasury = Address::generate(&env);
    client.set_treasury_address(&admin, &treasury);

    let view = client.get_fee_split(&key_id);
    assert!(!view.is_configured);
    assert_eq!(view.treasury_bps, 0);
    assert_eq!(view.creator_bps, 0);
    assert_eq!(view.lp_pool_bps, 0);
    assert_eq!(view.treasury_address, Some(treasury));
}

#[test]
fn split_fee_assigns_rounding_dust_to_treasury() {
    let config = FeeSplitConfig {
        treasury_bps: 3_333,
        creator_bps: 3_333,
        lp_pool_bps: 3_334,
    };

    // 10 * 3333 / 10000 = 3 for treasury and creator; 10 * 3334 / 10000 = 3
    // for the LP pool. The remaining 1 unit goes to the treasury.
    assert_eq!(split_fee(10, &config), Ok((4, 3, 3)));
    // A 1-unit fee cannot be split; treasury receives everything.
    assert_eq!(split_fee(1, &config), Ok((1, 0, 0)));
    // 150 * 3334 / 10000 = 50; the remaining 2 units go to the treasury.
    assert_eq!(split_fee(150, &config), Ok((51, 49, 50)));
}

#[test]
fn buy_routes_fee_to_all_three_destinations_and_emits_event() {
    let env = test_env_with_auths();
    let (client, contract_id, key_id, _treasury) = setup_fee_routing(&env);
    let buyer = Address::generate(&env);

    client.buy_key(&key_id, &buyer, &KEY_PRICE, &None);

    // Capture the event before any view call: view calls flush the test-env
    // event buffer.
    assert_event(
        &env,
        &contract_id,
        events::FEE_SPLIT_DISTRIBUTED_EVENT_NAME,
        &events::FeeSplitDistributed {
            key_id: key_id.clone(),
            total_fee: 150,
            treasury_amount: 51,
            creator_amount: 49,
            lp_pool_amount: 50,
            ledger: env.ledger().sequence(),
        },
    );

    // First trade uses the 150 bps dynamic fee: 10_000 * 150 / 10_000 = 150.
    // 3333/3333/3334 split: 49 / 49 / 50, dust 2 -> treasury 51.
    assert_eq!(client.get_treasury_balance(), 51);
    assert_eq!(client.get_creator_fee_balance(&key_id), 49);
    assert_eq!(client.get_lp_pool_fee_balance(&key_id), 50);
}

#[test]
fn sell_routes_fee_to_all_three_destinations_and_emits_event() {
    let env = test_env_with_auths();
    let (client, contract_id, key_id, _treasury) = setup_fee_routing(&env);
    let buyer = Address::generate(&env);

    client.buy_key(&key_id, &buyer, &KEY_PRICE, &None);

    let treasury_before = client.get_treasury_balance();
    let creator_before = client.get_creator_fee_balance(&key_id);
    let lp_before = client.get_lp_pool_fee_balance(&key_id);

    // The anti-flash-loan guard rejects a sell in the buy's ledger.
    let mut ledger = env.ledger().get();
    ledger.sequence_number += 1;
    env.ledger().set(ledger);

    client.sell_key(&key_id, &buyer, &None);

    // Capture the event before any view call: view calls flush the test-env
    // event buffer.
    assert_event(
        &env,
        &contract_id,
        events::FEE_SPLIT_DISTRIBUTED_EVENT_NAME,
        &events::FeeSplitDistributed {
            key_id: key_id.clone(),
            total_fee: 75,
            treasury_amount: 26,
            creator_amount: 24,
            lp_pool_amount: 25,
            ledger: env.ledger().sequence(),
        },
    );

    // The buy moved the key into the 75 bps tier: 10_000 * 75 / 10_000 = 75.
    // 3333/3333/3334 split: 24 / 24 / 25, dust 2 -> treasury 26.
    assert_eq!(client.get_treasury_balance() - treasury_before, 26);
    assert_eq!(client.get_creator_fee_balance(&key_id) - creator_before, 24);
    assert_eq!(client.get_lp_pool_fee_balance(&key_id) - lp_before, 25);
}
