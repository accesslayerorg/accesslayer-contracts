use super::harness::{assert_core_invariants, new_creator_client, scenario_env, setup_creator};
use soroban_sdk::{testutils::Address as _, Address};

const SEED: u64 = 0x1320_0004;

#[test]
fn paused_trading_recovers_without_supply_or_fee_loss() {
    let (env, mut run) = scenario_env(SEED);
    let client = new_creator_client(&env);
    let (admin, creator) = setup_creator(&env, &client, "pause", 1_000);
    let buyer = Address::generate(&env);
    let holders = [buyer.clone()];
    let quote = client.get_buy_quote(&creator);

    run.step(
        &env,
        "activate emergency pause",
        || client.pause(&admin),
        || assert_core_invariants(&client, &creator, &holders),
    );
    run.step(
        &env,
        "reject trade while paused",
        || {
            let result = client.try_buy_key(&creator, &buyer, &quote.total_amount, &None);
            assert!(result.is_err(), "paused trading must be rejected");
        },
        || assert_core_invariants(&client, &creator, &holders),
    );
    run.step(
        &env,
        "recover trading",
        || client.unpause(&admin),
        || assert_core_invariants(&client, &creator, &holders),
    );
    run.step(
        &env,
        "resume trading after recovery",
        || client.buy_key(&creator, &buyer, &quote.total_amount, &None),
        || {
            assert_core_invariants(&client, &creator, &holders);
            assert_eq!(client.get_key_balance(&creator, &buyer), 1);
        },
    );
    run.report();
}
