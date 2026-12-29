use creator_keys::{
    ContractError, CreatorKeysContract, CreatorKeysContractClient, RegisterCreatorParams,
};
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    Address, BytesN, Env, String,
};

struct Setup {
    env: Env,
    client: CreatorKeysContractClient<'static>,
    creator: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);
    env.ledger().set_sequence_number(100);
    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let creator = Address::generate(&env);

    client.set_key_price(&admin, &100i128);
    client.register_creator(
        &RegisterCreatorParams {
            creator: creator.clone(),
            handle: String::from_str(&env, "keypollcreator"),
        },
        &None,
        &None,
        &None,
        &None,
        &None,
        &None,
    );

    Setup {
        env,
        client,
        creator,
    }
}

fn question_hash(env: &Env) -> BytesN<32> {
    BytesN::from_array(env, &[7u8; 32])
}

fn create_poll(s: &Setup, option_count: u32, expires_ledger: u32) -> u32 {
    s.client.create_community_poll(
        &s.creator,
        &s.creator,
        &question_hash(&s.env),
        &option_count,
        &expires_ledger,
    )
}

#[test]
fn create_poll_rejects_non_creator() {
    let s = setup();
    let not_creator = Address::generate(&s.env);
    let err = s
        .client
        .try_create_community_poll(
            &not_creator,
            &s.creator,
            &question_hash(&s.env),
            &2u32,
            &200u32,
        )
        .unwrap_err()
        .unwrap();
    assert_eq!(err, ContractError::Unauthorized);
}

#[test]
fn create_poll_rejects_invalid_option_counts() {
    let s = setup();
    for count in [1u32, 5u32] {
        let err = s
            .client
            .try_create_community_poll(
                &s.creator,
                &s.creator,
                &question_hash(&s.env),
                &count,
                &200u32,
            )
            .unwrap_err()
            .unwrap();
        assert_eq!(err, ContractError::InvalidPollOption);
    }
}

#[test]
fn vote_weight_tracks_caller_balance_at_vote_ledger() {
    let s = setup();
    let alice = Address::generate(&s.env);
    let bob = Address::generate(&s.env);
    s.client.buy_key(&s.creator, &alice, &10_000i128, &None);
    s.client.buy_key(&s.creator, &alice, &10_000i128, &None);
    s.client.buy_key(&s.creator, &bob, &10_000i128, &None);
    assert_eq!(s.client.get_key_balance(&s.creator, &alice), 2);
    assert_eq!(s.client.get_key_balance(&s.creator, &bob), 1);

    let poll_id = create_poll(&s, 3, 200);
    s.client.vote(&alice, &poll_id, &0u32);
    let after_alice = s.client.get_tally(&poll_id);
    assert_eq!(after_alice.tally.get(0).unwrap(), (0u32, 2u64));
    assert_eq!(after_alice.tally.get(1).unwrap(), (1u32, 0u64));
    assert_eq!(after_alice.tally.get(2).unwrap(), (2u32, 0u64));
    assert_eq!(after_alice.total_voters, 1);

    s.client.vote(&bob, &poll_id, &1u32);
    let after_bob = s.client.get_tally(&poll_id);
    assert_eq!(after_bob.tally.get(0).unwrap(), (0u32, 2u64));
    assert_eq!(after_bob.tally.get(1).unwrap(), (1u32, 1u64));
    assert_eq!(after_bob.total_voters, 2);

    // Voting moves no value and never changes key balances or supply.
    assert_eq!(s.client.get_key_balance(&s.creator, &alice), 2);
    assert_eq!(s.client.get_key_balance(&s.creator, &bob), 1);
}

#[test]
fn duplicate_vote_replaces_choice_without_double_counting_weight() {
    let s = setup();
    let alice = Address::generate(&s.env);
    let bob = Address::generate(&s.env);
    s.client.buy_key(&s.creator, &alice, &10_000i128, &None);
    s.client.buy_key(&s.creator, &bob, &10_000i128, &None);

    let poll_id = create_poll(&s, 3, 200);
    s.client.vote(&alice, &poll_id, &0u32);
    s.client.vote(&bob, &poll_id, &1u32);

    // Alice's balance grows before she changes her mind; the replacement vote
    // uses the balance at the replacement ledger and removes the old weight.
    s.client.buy_key(&s.creator, &alice, &10_000i128, &None);
    s.client.vote(&alice, &poll_id, &2u32);

    let tally = s.client.get_tally(&poll_id);
    assert_eq!(tally.tally.get(0).unwrap(), (0u32, 0u64));
    assert_eq!(tally.tally.get(1).unwrap(), (1u32, 1u64));
    assert_eq!(tally.tally.get(2).unwrap(), (2u32, 2u64));
    assert_eq!(tally.total_voters, 2);
}

#[test]
fn vote_after_expiry_reverts_with_poll_closed() {
    let s = setup();
    let alice = Address::generate(&s.env);
    s.client.buy_key(&s.creator, &alice, &10_000i128, &None);
    let poll_id = create_poll(&s, 2, 150);

    s.env.ledger().set_sequence_number(150);
    let err = s
        .client
        .try_vote(&alice, &poll_id, &0u32)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, ContractError::PollClosed);
}

#[test]
fn non_holder_and_invalid_option_are_rejected() {
    let s = setup();
    let holder = Address::generate(&s.env);
    let outsider = Address::generate(&s.env);
    s.client.buy_key(&s.creator, &holder, &10_000i128, &None);
    let poll_id = create_poll(&s, 2, 200);

    let err = s
        .client
        .try_vote(&outsider, &poll_id, &0u32)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, ContractError::NotAHolder);

    let err = s
        .client
        .try_vote(&holder, &poll_id, &2u32)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, ContractError::InvalidPollOption);

    let err = s.client.try_get_tally(&999u32).unwrap_err().unwrap();
    assert_eq!(err, ContractError::PollNotFound);
}
