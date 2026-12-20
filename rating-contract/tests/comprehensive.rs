use rating_contract::{RatingContract, RatingContractClient, RatingError};
use soroban_sdk::{
    contract, contractimpl,
    testutils::{Address as _, Events as _},
    Address, Env, IntoVal, Symbol, TryFromVal, Vec,
};

#[contract]
struct MockCreatorKeys;

#[contractimpl]
impl MockCreatorKeys {
    pub fn set_balance(env: Env, creator: Address, wallet: Address, balance: u32) {
        env.storage().instance().set(&(creator, wallet), &balance);
    }

    pub fn get_balance(env: Env, creator: Address, wallet: Address) -> u32 {
        env.storage()
            .instance()
            .get(&(creator, wallet))
            .unwrap_or(0)
    }
}

fn setup() -> (
    Env,
    RatingContractClient<'static>,
    MockCreatorKeysClient<'static>,
    Address,
) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let keys_id = env.register(MockCreatorKeys, ());
    let keys_client = MockCreatorKeysClient::new(&env, &keys_id);
    let rating_id = env.register(RatingContract, ());
    let client = RatingContractClient::new(&env, &rating_id);
    client.initialize(&admin, &keys_id);
    (env, client, keys_client, admin)
}

#[test]
fn initialize_rejects_double_init_and_requires_admin_auth() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let keys_id = env.register(MockCreatorKeys, ());
    let rating_id = env.register(RatingContract, ());
    let client = RatingContractClient::new(&env, &rating_id);

    assert!(client.try_initialize(&admin, &keys_id).is_err());

    env.mock_all_auths();
    client.initialize(&admin, &keys_id);

    assert_eq!(
        client.try_initialize(&admin, &keys_id),
        Err(Ok(RatingError::AlreadyInitialized))
    );
}

#[test]
fn calls_before_initialization_fail_and_reads_return_defaults() {
    let env = Env::default();
    env.mock_all_auths();
    let creator = Address::generate(&env);
    let holder = Address::generate(&env);
    let rating_id = env.register(RatingContract, ());
    let client = RatingContractClient::new(&env, &rating_id);

    assert_eq!(
        client.try_submit_rating(&creator, &holder, &5),
        Err(Ok(RatingError::Unauthorized))
    );
    assert_eq!(
        client.try_update_rating(&creator, &holder, &4),
        Err(Ok(RatingError::Unauthorized))
    );
    assert_eq!(client.get_rating(&creator, &holder), None);
    let agg = client.get_aggregate_rating(&creator);
    assert_eq!(agg.average_score_scaled, 0);
    assert_eq!(agg.total_ratings, 0);
    assert_eq!(agg.distribution, Vec::from_array(&env, [0, 0, 0, 0, 0]));
    assert!(!agg.valid);
}

#[test]
fn non_holder_and_missing_auth_are_rejected() {
    let (env, client, keys_client, _admin) = setup();
    let creator = Address::generate(&env);
    let non_holder = Address::generate(&env);
    let holder = Address::generate(&env);

    // Non-holder (balance 0) rejected.
    assert_eq!(
        client.try_submit_rating(&creator, &non_holder, &4),
        Err(Ok(RatingError::NotAHolder))
    );

    // Give holder balance, then clear mocked auths to verify signer requirement.
    keys_client.set_balance(&creator, &holder, &1);
    env.set_auths(&[]);
    assert!(client.try_submit_rating(&creator, &holder, &4).is_err());

    env.mock_all_auths();
    client.submit_rating(&creator, &holder, &4);

    // Missing auth on update_rating is also rejected.
    env.set_auths(&[]);
    assert!(client.try_update_rating(&creator, &holder, &5).is_err());
}

#[test]
fn invalid_scores_and_update_without_prior_rating_are_rejected() {
    let (env, client, keys_client, _admin) = setup();
    let creator = Address::generate(&env);
    let holder = Address::generate(&env);
    keys_client.set_balance(&creator, &holder, &2);

    // Boundary invalid scores: 0 and 6.
    assert_eq!(
        client.try_submit_rating(&creator, &holder, &0),
        Err(Ok(RatingError::InvalidScore))
    );
    assert_eq!(
        client.try_submit_rating(&creator, &holder, &6),
        Err(Ok(RatingError::InvalidScore))
    );

    // Updating before submitting fails with NotRated.
    assert_eq!(
        client.try_update_rating(&creator, &holder, &3),
        Err(Ok(RatingError::NotRated))
    );

    client.submit_rating(&creator, &holder, &3);
    assert_eq!(
        client.try_update_rating(&creator, &holder, &0),
        Err(Ok(RatingError::InvalidScore))
    );
    assert_eq!(
        client.try_update_rating(&creator, &holder, &6),
        Err(Ok(RatingError::InvalidScore))
    );
    assert_eq!(client.get_rating(&creator, &holder), Some(3));
}

#[test]
fn boundary_scores_emit_events_and_update_distribution_and_validity() {
    let (env, client, keys_client, _admin) = setup();
    let creator = Address::generate(&env);

    let mut holders = Vec::new(&env);
    for _ in 0..5 {
        let h = Address::generate(&env);
        keys_client.set_balance(&creator, &h, &1);
        holders.push_back(h);
    }

    // Submit 4 ratings (scores 1, 2, 3, 4) -> still invalid (< 5).
    for i in 0..4 {
        let h = holders.get(i).unwrap();
        client.submit_rating(&creator, &h, &(i + 1));
    }
    let agg_four = client.get_aggregate_rating(&creator);
    assert_eq!(agg_four.total_ratings, 4);
    assert_eq!(agg_four.average_score_scaled, 250);
    assert!(!agg_four.valid);

    // 5th rating with max boundary score 5 makes aggregate valid.
    let h5 = holders.get(4).unwrap();
    client.submit_rating(&creator, &h5, &5);

    // The SDK clears the event buffer at each call: check the last submit now.
    let mut submitted_count = 0u32;
    for (_, topics, _data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            let sym: Symbol = first.into_val(&env);
            if sym == Symbol::new(&env, "RatingSubmitted") {
                submitted_count += 1;
            }
        }
    }
    assert_eq!(submitted_count, 1);

    let agg_five = client.get_aggregate_rating(&creator);
    assert_eq!(agg_five.total_ratings, 5);
    assert_eq!(agg_five.average_score_scaled, 300);
    assert_eq!(
        agg_five.distribution,
        Vec::from_array(&env, [1, 1, 1, 1, 1])
    );
    assert!(agg_five.valid);

    // Update holder 0 from score 1 to score 5.
    let h0 = holders.get(0).unwrap();
    client.update_rating(&creator, &h0, &5);

    // Verify the RatingUpdated event before any further contract calls.
    let mut updated_count = 0u32;
    for (_, topics, data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            let sym: Symbol = first.into_val(&env);
            if sym == Symbol::new(&env, "RatingUpdated") {
                let score = u32::try_from_val(&env, &data).unwrap();
                assert_eq!(score, 5);
                updated_count += 1;
            }
        }
    }
    assert_eq!(updated_count, 1);

    assert_eq!(client.get_rating(&creator, &h0), Some(5));
    let agg_updated = client.get_aggregate_rating(&creator);
    assert_eq!(agg_updated.total_ratings, 5);
    assert_eq!(agg_updated.average_score_scaled, 380);
    assert_eq!(
        agg_updated.distribution,
        Vec::from_array(&env, [0, 1, 1, 1, 2])
    );
}

#[test]
fn ratings_are_isolated_per_key_id() {
    let (env, client, keys_client, _admin) = setup();
    let creator_a = Address::generate(&env);
    let creator_b = Address::generate(&env);
    let holder = Address::generate(&env);

    keys_client.set_balance(&creator_a, &holder, &1);
    keys_client.set_balance(&creator_b, &holder, &1);

    client.submit_rating(&creator_a, &holder, &5);
    assert_eq!(client.get_rating(&creator_a, &holder), Some(5));
    assert_eq!(client.get_rating(&creator_b, &holder), None);
    assert_eq!(client.get_aggregate_rating(&creator_b).total_ratings, 0);
}
