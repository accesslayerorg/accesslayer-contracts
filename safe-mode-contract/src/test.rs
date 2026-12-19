extern crate std;

use crate::{Action, Error, Mode, SafeModeContract, SafeModeContractClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Env, String,
};

#[test]
fn transitions_and_mode_guards_work() {
fn transitions_enforce_mode_and_normal_timelock() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SafeModeContract, ());
    let client = SafeModeContractClient::new(&env, &id);
    let admin = Address::generate(&env);

    client.initialize(&admin);
    assert_eq!(client.mode(), Mode::Normal);
    client.initialize(&admin);
    client.set_mode(&admin, &Mode::SafeMode, &String::from_str(&env, "incident"));
    assert_eq!(
        client.try_require_mode(&Action::Risk),
        Err(Ok(Error::SafeMode))
    );
    assert!(client.require_mode(&Action::Exit).is_ok());
    assert_eq!(
        client.try_set_mode(&admin, &Mode::Normal, &String::from_str(&env, "clear")),
        Err(Ok(Error::Timelock))
    );
    env.ledger().set_sequence_number(101);
    client.activate_normal(&admin);
    assert_eq!(client.mode(), Mode::Normal);
}

#[test]
fn paused_mode_only_allows_admin_actions() {
fn paused_mode_allows_admin_only() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SafeModeContract, ());
    let client = SafeModeContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    client.set_mode(&admin, &Mode::Paused, &String::from_str(&env, "pause"));
    assert_eq!(
        client.try_require_mode(&Action::Risk),
        Err(Ok(Error::Paused))
    );
    assert!(client.require_mode(&Action::Admin).is_ok());
}
