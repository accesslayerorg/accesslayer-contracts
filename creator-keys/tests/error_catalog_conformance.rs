//! ABI conformance checks for the numeric contract error catalog.

use creator_keys::{events::PollError, ContractError, CooldownError, FeatureError, StakingError};
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn representative_error_codes_match_the_published_catalog() {
    assert_eq!(ContractError::AlreadyRegistered as u32, 1);
    assert_eq!(ContractError::Unauthorized as u32, 18);
    assert_eq!(ContractError::DeadlinePassed as u32, 41);
    assert_eq!(ContractError::NotWhitelisted as u32, 49);
    assert_eq!(ContractError::InvalidVaultInput as u32, 78);
    assert_eq!(StakingError::PositionNotFound as u32, 4);
    assert_eq!(FeatureError::NoAuctionConfigured as u32, 7);
    assert_eq!(CooldownError::CooldownTooLong as u32, 2);
    assert_eq!(PollError::AlreadyClosed as u32, 33);
}

#[test]
fn fee_configuration_returns_domain_errors_for_auth_and_invalid_input() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(creator_keys::CreatorKeysContract, ());
    let client = creator_keys::CreatorKeysContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let stranger = Address::generate(&env);

    client.set_protocol_admin(&admin, &admin);
    assert_eq!(
        client.try_set_fee_config(&stranger, &9000, &1000),
        Err(Ok(ContractError::Unauthorized))
    );
    assert_eq!(
        client.try_set_fee_config(&admin, &0, &0),
        Err(Ok(ContractError::InvalidFeeConfig))
    );
}
