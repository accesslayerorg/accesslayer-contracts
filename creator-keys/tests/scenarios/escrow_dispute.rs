use super::harness::{scenario_env, ScenarioRun};
use creator_keys::{
    p2p_swap_dividend_stream_oracle::{KeySwapContract, KeySwapContractClient},
    ContractError,
};
use soroban_sdk::{testutils::Address as _, Address, Env};
use test_utils::{MockTokenContract, MockTokenContractClient};

const SEED: u64 = 0x1320_0005;

fn assert_token_solvency(
    offered: &MockTokenContractClient<'_>,
    requested: &MockTokenContractClient<'_>,
    proposer: &Address,
    counterparty: &Address,
    swap_id: &Address,
    offered_total: i128,
    requested_total: i128,
) {
    assert_eq!(
        offered.balance(proposer) + offered.balance(swap_id),
        offered_total,
        "offered-token escrow must remain fully backed"
    );
    assert_eq!(
        requested.balance(counterparty) + requested.balance(swap_id),
        requested_total,
        "requested-token escrow must remain fully backed"
    );
}

#[test]
fn disputed_swap_cannot_be_stolen_and_proposer_can_recover_escrow() {
    let (env, mut run) = scenario_env(SEED);
    run_escrow_scenario(&env, &mut run);
    run.report();
}

fn run_escrow_scenario(env: &Env, run: &mut ScenarioRun) {
    let swap_id = env.register(KeySwapContract, ());
    let swap = KeySwapContractClient::new(env, &swap_id);
    let offered_id = env.register(MockTokenContract, ());
    let requested_id = env.register(MockTokenContract, ());
    let offered = MockTokenContractClient::new(env, &offered_id);
    let requested = MockTokenContractClient::new(env, &requested_id);
    let proposer = Address::generate(env);
    let counterparty = Address::generate(env);
    let escrow_amount = run.range(20, 80) as i128;
    let requested_amount = 35i128;
    let offered_total = escrow_amount * 2;
    let requested_total = requested_amount * 2;

    offered.mint(&proposer, &offered_total);
    requested.mint(&counterparty, &requested_total);

    let proposal_id = run.step(
        env,
        "open swap escrow",
        || {
            swap.propose_swap(
                &proposer,
                &offered_id,
                &escrow_amount,
                &requested_id,
                &requested_amount,
                &counterparty,
            )
        },
        || {
            assert_token_solvency(
                &offered,
                &requested,
                &proposer,
                &counterparty,
                &swap_id,
                offered_total,
                requested_total,
            );
            assert_eq!(offered.balance(&swap_id), escrow_amount);
        },
    );

    run.step(
        env,
        "reject counterparty attempt to cancel escrow",
        || {
            let result = swap.try_cancel_swap(&counterparty, &proposal_id);
            assert_eq!(result, Err(Ok(ContractError::Unauthorized)));
        },
        || {
            assert_token_solvency(
                &offered,
                &requested,
                &proposer,
                &counterparty,
                &swap_id,
                offered_total,
                requested_total,
            );
            assert_eq!(offered.balance(&swap_id), escrow_amount);
        },
    );
    run.step(
        env,
        "return escrow to proposer",
        || swap.cancel_swap(&proposer, &proposal_id),
        || {
            assert_token_solvency(
                &offered,
                &requested,
                &proposer,
                &counterparty,
                &swap_id,
                offered_total,
                requested_total,
            );
            assert_eq!(offered.balance(&swap_id), 0);
            assert_eq!(offered.balance(&proposer), offered_total);
        },
    );
}
