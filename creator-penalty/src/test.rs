extern crate std;

use crate::{CreatorPenaltyContract, CreatorPenaltyContractClient, Error};
use soroban_sdk::{testutils::Address as _, Address, Env, String};

#[test]
fn initialize_slash_resolve_and_read_violation() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(CreatorPenaltyContract, ());
    let client = CreatorPenaltyContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    client.initialize(&admin);
    client.slash(&creator, &50, &String::from_str(&env, "spam"));
    assert_eq!(client.get_violation(&creator).amount, 50);
    client.resolve(&creator);
    assert!(client.get_violation(&creator).resolved);
    assert_eq!(
        client.try_slash(&creator, &1, &String::from_str(&env, "again")),
        Err(Ok(Error::AlreadySlashed))
    );
    assert_eq!(
        client.try_resolve(&Address::generate(&env)),
        Err(Ok(Error::NotFound))
    );
}

#[test]
fn invalid_slashes_and_double_initialization_are_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(CreatorPenaltyContract, ());
    let client = CreatorPenaltyContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    assert_eq!(
        client.try_initialize(&admin),
        Err(Ok(Error::AlreadyInitialized))
    );
    assert_eq!(
        client.try_slash(&Address::generate(&env), &0, &String::from_str(&env, "bad")),
        Err(Ok(Error::InvalidAmount))
    );
}
