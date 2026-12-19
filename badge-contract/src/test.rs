use super::*;
use soroban_sdk::{
    testutils::{Address as _, Events, Ledger},
    Address, Env, Symbol, TryFromVal,
};

fn setup_test() -> (Env, BadgeContractClient<'static>, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(BadgeContract, ());
    let client = BadgeContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let auth_contract = Address::generate(&env);

    client.init(&admin);
    client.set_authorised_contract(&auth_contract);

    (env, client, admin, auth_contract)
}

/// Total number of events emitted so far.
fn event_count(env: &Env) -> u32 {
    env.events().all().len()
}

/// Asserts exactly one event matching `name` has been emitted and returns its
/// topics and data payload.
fn assert_single_event(env: &Env, name: Symbol) -> (Vec<soroban_sdk::Val>, soroban_sdk::Val) {
    let mut topics_out = soroban_sdk::Vec::new(env);
    let mut data_out = soroban_sdk::Val::from_u32(env, 0);
    let mut count = 0u32;
    for (_contract, topics, data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            if Symbol::try_from_val(env, &first) == Ok(name) {
                count += 1;
                topics_out = topics.clone();
                data_out = data.clone();
            }
        }
    }
    assert_eq!(count, 1, "expected exactly one event {name:?}");
    (topics_out, data_out)
}

/// Returns the topics of the most recent event matching `name`.
fn topics_of(env: &Env, name: Symbol) -> Vec<soroban_sdk::Val> {
    let mut topics_out = soroban_sdk::Vec::new(env);
    let mut found = false;
    for (_contract, topics, _data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            if Symbol::try_from_val(env, &first) == Ok(name) {
                found = true;
                topics_out = topics.clone();
            }
        }
    }
    assert!(found, "expected event {name:?} to be emitted");
    topics_out
}

/// Converts a topic value at `index` into an `Address`.
fn topic_address(env: &Env, topics: &Vec<soroban_sdk::Val>, index: usize) -> Address {
    Address::try_from_val(env, topics.get(index).unwrap()).unwrap()
}

/// Returns the data payload of the most recent event matching `name`.
fn event_data_of(env: &Env, name: Symbol) -> soroban_sdk::Val {
    let mut data_out = soroban_sdk::Val::from_u32(env, 0);
    let mut found = false;
    for (_contract, topics, data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            if Symbol::try_from_val(env, &first) == Ok(name) {
                found = true;
                data_out = data.clone();
            }
        }
    }
    assert!(found, "expected event {name:?} to be emitted");
    data_out
}

/// Asserts a failing call emitted no new events.
fn assert_no_new_event(env: &Env, before: u32, name: Symbol) {
    assert_eq!(
        event_count(env),
        before,
        "failed call must not emit {name:?}"
    );
}

#[test]
fn test_init_and_admin_management() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(BadgeContract, ());
    let client = BadgeContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    assert_eq!(client.get_admin(), None);

    client.init(&admin);
    assert_eq!(client.get_admin(), Some(admin.clone()));

    let (_topics, data) = assert_single_event(&env, BADGE_INIT_EVENT_NAME);
    let init_event = BadgeInitializedEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(init_event.admin, admin);

    // Double init fails and emits nothing
    let before = event_count(&env);
    assert_eq!(
        client.try_init(&admin),
        Err(Ok(BadgeError::AlreadyInitialized))
    );
    assert_no_new_event(&env, before, BADGE_INIT_EVENT_NAME);

    // Rotate admin
    let new_admin = Address::generate(&env);
    client.set_admin(&new_admin);
    assert_eq!(client.get_admin(), Some(new_admin.clone()));

    let data = event_data_of(&env, ADMIN_UPDATED_EVENT_NAME);
    let admin_event = AdminUpdatedEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(admin_event.old_admin, admin);
    assert_eq!(admin_event.new_admin, new_admin);

    let topics = topics_of(&env, ADMIN_UPDATED_EVENT_NAME);
    assert_eq!(topics.len(), 3);
    assert_eq!(topic_address(&env, &topics, 1), new_admin);
    assert_eq!(topic_address(&env, &topics, 2), admin);
}

#[test]
fn test_authorised_contract_management() {
    let (env, client, _admin, auth_contract_1) = setup_test();

    assert!(client.is_authorised(&auth_contract_1));
    assert_eq!(
        client.get_authorised_contract(),
        Some(auth_contract_1.clone())
    );

    let data = event_data_of(&env, PRIMARY_CONFIGURED_EVENT_NAME);
    let cfg_event = PrimaryConfiguredEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(cfg_event.contract, auth_contract_1);

    let auth_contract_2 = Address::generate(&env);
    assert!(!client.is_authorised(&auth_contract_2));

    // Add second authorised contract
    client.add_authorised_contract(&auth_contract_2);
    assert!(client.is_authorised(&auth_contract_2));

    let data = event_data_of(&env, AUTHORISED_ADDED_EVENT_NAME);
    let add_event = AuthorisedAddedEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(add_event.contract, auth_contract_2);
    assert!(!add_event.is_primary);

    let topics = topics_of(&env, AUTHORISED_ADDED_EVENT_NAME);
    assert_eq!(topic_address(&env, &topics, 1), auth_contract_2);

    let contracts = client.get_authorised_contracts();
    assert_eq!(contracts.len(), 2);

    // Adding existing authorised contract fails and emits nothing
    let before = event_count(&env);
    assert_eq!(
        client.try_add_authorised_contract(&auth_contract_2),
        Err(Ok(BadgeError::ContractAlreadyAuthorized))
    );
    assert_no_new_event(&env, before, AUTHORISED_ADDED_EVENT_NAME);

    // Remove contract
    client.remove_authorised_contract(&auth_contract_2);
    assert!(!client.is_authorised(&auth_contract_2));
    assert_eq!(client.get_authorised_contracts().len(), 1);

    let data = event_data_of(&env, AUTHORISED_REMOVED_EVENT_NAME);
    let rem_event = AuthorisedRemovedEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(rem_event.contract, auth_contract_2);
    assert!(!rem_event.was_primary);

    let topics = topics_of(&env, AUTHORISED_REMOVED_EVENT_NAME);
    assert_eq!(topic_address(&env, &topics, 1), auth_contract_2);

    // Removing un-authorised contract fails and emits nothing
    let before = event_count(&env);
    assert_eq!(
        client.try_remove_authorised_contract(&auth_contract_2),
        Err(Ok(BadgeError::ContractNotAuthorized))
    );
    assert_no_new_event(&env, before, AUTHORISED_REMOVED_EVENT_NAME);
}

#[test]
fn test_mint_badge_restricted_to_authorised_contracts() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(BadgeContract, ());
    let client = BadgeContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let auth_contract = Address::generate(&env);
    let stranger = Address::generate(&env);
    let recipient = Address::generate(&env);

    client.init(&admin);

    // Before any authorised contract is configured, mint_badge fails and emits nothing
    let before = event_count(&env);
    assert_eq!(
        client.try_mint_badge(&recipient, &BadgeType::FirstBuyer),
        Err(Ok(BadgeError::NoAuthorisedContract))
    );
    assert_no_new_event(&env, before, BADGE_MINTED_EVENT_NAME);

    // Unauthorized caller via mint_badge_by fails and emits nothing
    let before = event_count(&env);
    assert_eq!(
        client.try_mint_badge_by(&stranger, &recipient, &BadgeType::FirstBuyer),
        Err(Ok(BadgeError::Unauthorized))
    );
    assert_no_new_event(&env, before, BADGE_MINTED_EVENT_NAME);

    // Configure authorised contract
    client.set_authorised_contract(&auth_contract);

    // Authorised caller succeeds via mint_badge_by
    assert_eq!(
        client.try_mint_badge_by(&auth_contract, &recipient, &BadgeType::FirstBuyer),
        Ok(Ok(()))
    );
    assert!(client.has_badge(&recipient, &BadgeType::FirstBuyer));

    let data = event_data_of(&env, BADGE_MINTED_EVENT_NAME);
    let mint_event = BadgeMintedEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(mint_event.wallet, recipient);
    assert_eq!(mint_event.badge_type, BadgeType::FirstBuyer);

    let topics = topics_of(&env, BADGE_MINTED_EVENT_NAME);
    assert_eq!(topic_address(&env, &topics, 1), recipient);
}

#[test]
fn test_duplicate_badge_rejected_with_badge_already_earned() {
    let (env, client, _admin, _auth_contract) = setup_test();
    let recipient = Address::generate(&env);

    // First mint succeeds
    client.mint_badge(&recipient, &BadgeType::FirstBuyer);
    assert!(client.has_badge(&recipient, &BadgeType::FirstBuyer));

    let data = event_data_of(&env, BADGE_MINTED_EVENT_NAME);
    let mint_event = BadgeMintedEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(mint_event.wallet, recipient);
    assert_eq!(mint_event.badge_type, BadgeType::FirstBuyer);

    // Duplicate mint fails and does not emit an event
    let before = event_count(&env);
    assert_eq!(
        client.try_mint_badge(&recipient, &BadgeType::FirstBuyer),
        Err(Ok(BadgeError::BadgeAlreadyEarned))
    );
    assert_no_new_event(&env, before, BADGE_MINTED_EVENT_NAME);

    let auth_contract = client.get_authorised_contract().unwrap();
    let before = event_count(&env);
    assert_eq!(
        client.try_mint_badge_by(&auth_contract, &recipient, &BadgeType::FirstBuyer),
        Err(Ok(BadgeError::BadgeAlreadyEarned))
    );
    assert_no_new_event(&env, before, BADGE_MINTED_EVENT_NAME);
}

#[test]
fn test_all_five_badge_types_supported_without_error() {
    let (env, client, _admin, _auth_contract) = setup_test();
    let recipient = Address::generate(&env);

    let all_types = BadgeType::all();
    assert_eq!(all_types.len(), 5);

    // Mint each of the five badge types sequentially
    for badge_type in all_types.iter() {
        assert!(!client.has_badge(&recipient, badge_type));
        client.mint_badge(&recipient, badge_type);
        assert!(client.has_badge(&recipient, badge_type));

        let data = event_data_of(&env, BADGE_MINTED_EVENT_NAME);
        let mint_event = BadgeMintedEvent::try_from_val(&env, &data).unwrap();
        assert_eq!(mint_event.wallet, recipient);
        assert_eq!(mint_event.badge_type, *badge_type);
    }

    // Verify all 5 are recorded
    assert_eq!(client.get_wallet_badge_count(&recipient), 5);
    let badges = client.get_badges(&recipient);
    assert_eq!(badges.len(), 5);

    // Each badge type is duplicated and each must reject with BadgeAlreadyEarned
    for badge_type in all_types.iter() {
        let before = event_count(&env);
        assert_eq!(
            client.try_mint_badge(&recipient, badge_type),
            Err(Ok(BadgeError::BadgeAlreadyEarned))
        );
        assert_no_new_event(&env, before, BADGE_MINTED_EVENT_NAME);
    }
}

#[test]
fn test_badge_minted_event_emitted_correctly() {
    let (env, client, _admin, _auth_contract) = setup_test();
    let recipient = Address::generate(&env);

    client.mint_badge(&recipient, &BadgeType::TopTrader);

    let (_topics, data) = assert_single_event(&env, BADGE_MINTED_EVENT_NAME);
    let mint_event = BadgeMintedEvent::try_from_val(&env, &data).unwrap();
    assert_eq!(mint_event.wallet, recipient);
    assert_eq!(mint_event.badge_type, BadgeType::TopTrader);

    let topics = topics_of(&env, BADGE_MINTED_EVENT_NAME);
    assert_eq!(topics.len(), 2);
    assert_eq!(
        Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap(),
        BADGE_MINTED_EVENT_NAME
    );
    assert_eq!(topic_address(&env, &topics, 1), recipient);
}

#[test]
fn test_multiple_wallets_independent_badges() {
    let (env, client, _admin, _auth_contract) = setup_test();
    let wallet_a = Address::generate(&env);
    let wallet_b = Address::generate(&env);

    env.ledger().set_timestamp(100);
    client.mint_badge(&wallet_a, &BadgeType::FirstBuyer);

    env.ledger().set_timestamp(200);
    client.mint_badge(&wallet_b, &BadgeType::FirstBuyer);

    // Both wallets earned FirstBuyer independently
    assert!(client.has_badge(&wallet_a, &BadgeType::FirstBuyer));
    assert!(client.has_badge(&wallet_b, &BadgeType::FirstBuyer));

    assert_eq!(
        client.get_badge_timestamp(&wallet_a, &BadgeType::FirstBuyer),
        Some(100)
    );
    assert_eq!(
        client.get_badge_timestamp(&wallet_b, &BadgeType::FirstBuyer),
        Some(200)
    );

    // Total count is 2
    assert_eq!(client.get_total_badges(), 2);
}

#[test]
fn test_badge_type_constants_and_names() {
    assert_eq!(BadgeType::FIRST_BUYER, BadgeType::FirstBuyer);
    assert_eq!(BadgeType::WHALE_HOLDER, BadgeType::WhaleHolder);
    assert_eq!(BadgeType::GOVERNANCE_VOTER, BadgeType::GovernanceVoter);
    assert_eq!(BadgeType::LONG_TERM_HOLDER, BadgeType::LongTermHolder);
    assert_eq!(BadgeType::TOP_TRADER, BadgeType::TopTrader);

    assert_eq!(BadgeType::FirstBuyer.name(), "FIRST_BUYER");
    assert_eq!(BadgeType::WhaleHolder.name(), "WHALE_HOLDER");
    assert_eq!(BadgeType::GovernanceVoter.name(), "GOVERNANCE_VOTER");
    assert_eq!(BadgeType::LongTermHolder.name(), "LONG_TERM_HOLDER");
    assert_eq!(BadgeType::TopTrader.name(), "TOP_TRADER");
}
