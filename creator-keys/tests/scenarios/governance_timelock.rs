use super::harness::{assert_core_invariants, new_creator_client, scenario_env, setup_creator};
use creator_keys::{protocol_governance::ProtocolParameter, ContractError};
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    String,
};

const SEED: u64 = 0x1320_0003;

#[test]
fn governance_price_change_waits_for_timelock() {
    let (env, mut run) = scenario_env(SEED);
    let client = new_creator_client(&env);
    let (admin, creator) = setup_creator(&env, &client, "governance", 1_000);
    let voter = soroban_sdk::Address::generate(&env);
    let holders = [voter.clone()];
    let quote = client.get_buy_quote(&creator);
    run.step(
        &env,
        "acquire voting balance",
        || client.buy_key(&creator, &voter, &quote.total_amount, &None),
        || assert_core_invariants(&client, &creator, &holders),
    );

    run.step(
        &env,
        "configure voting threshold",
        || client.configure_protocol_governance(&admin, &creator, &1),
        || assert_core_invariants(&client, &creator, &holders),
    );
    let proposal_id = run.step(
        &env,
        "propose key-price change",
        || {
            client.create_proposal(
                &voter,
                &ProtocolParameter::KeyPrice,
                &2_000,
                &String::from_str(&env, "scenario price update"),
            )
        },
        || assert_core_invariants(&client, &creator, &holders),
    );
    run.step(
        &env,
        "approve price change",
        || client.cast_proposal_vote(&voter, &proposal_id, &true),
        || assert_core_invariants(&client, &creator, &holders),
    );

    let proposal = client.get_protocol_proposal(&proposal_id);
    run.step(
        &env,
        "advance to before timelock expiry",
        || {
            env.ledger()
                .set_timestamp(proposal.executable_at.saturating_sub(1))
        },
        || assert_core_invariants(&client, &creator, &holders),
    );
    run.step(
        &env,
        "reject execution before timelock",
        || {
            let result = client.try_execute_proposal(&proposal_id);
            assert_eq!(result, Err(Ok(ContractError::TimelockNotElapsed)));
        },
        || {
            assert_core_invariants(&client, &creator, &holders);
            assert_eq!(client.query_price(&creator, &0), 1_000);
        },
    );
    run.step(
        &env,
        "advance to timelock expiry",
        || env.ledger().set_timestamp(proposal.executable_at),
        || assert_core_invariants(&client, &creator, &holders),
    );
    run.step(
        &env,
        "execute governance change",
        || client.execute_proposal(&proposal_id),
        || {
            assert_core_invariants(&client, &creator, &holders);
            assert_eq!(client.query_price(&creator, &0), 2_000);
        },
    );
    run.report();
}
