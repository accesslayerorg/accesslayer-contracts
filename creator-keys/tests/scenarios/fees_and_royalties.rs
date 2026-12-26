use super::harness::{assert_core_invariants, new_creator_client, scenario_env, setup_creator};
use soroban_sdk::{testutils::Address as _, Address};

const SEED: u64 = 0x1320_0002;

#[test]
fn trading_fees_and_secondary_royalties_reconcile() {
    let (env, mut run) = scenario_env(SEED);
    let client = new_creator_client(&env);
    let (_admin, creator) = setup_creator(&env, &client, "fees", 10_000);
    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);
    let holders = [seller.clone(), buyer.clone()];

    let quote = client.get_buy_quote(&creator);
    let protocol_before = client.get_treasury_balance();
    let creator_before = client.get_creator_fee_balance(&creator);
    run.step(
        &env,
        "buy with protocol and creator fees",
        || client.buy_key(&creator, &seller, &quote.total_amount, &None),
        || assert_core_invariants(&client, &creator, &holders),
    );
    run.step(
        &env,
        "reconcile primary trade fees",
        || {
            assert_eq!(
                client.get_treasury_balance() - protocol_before,
                quote.protocol_fee
            );
            assert_eq!(
                client.get_creator_fee_balance(&creator) - creator_before,
                quote.creator_fee
            );
        },
        || assert_core_invariants(&client, &creator, &holders),
    );

    let royalty_bps = 1_000;
    run.step(
        &env,
        "configure secondary royalty",
        || client.set_royalty_rate(&creator, &creator, &royalty_bps),
        || assert_core_invariants(&client, &creator, &holders),
    );

    let sale_price = run.range(20_000, 80_000) as i128;
    let sale = run.step(
        &env,
        "settle royalty-bearing resale",
        || client.secondary_market_buy(&creator, &buyer, &seller, &1, &sale_price),
        || assert_core_invariants(&client, &creator, &holders),
    );
    let expected_royalty = sale_price * i128::from(royalty_bps) / 10_000;
    run.step(
        &env,
        "reconcile resale royalty and proceeds",
        || {
            assert_eq!(sale.royalty_amount, expected_royalty);
            assert_eq!(sale.seller_proceeds + sale.royalty_amount, sale_price);
        },
        || assert_core_invariants(&client, &creator, &holders),
    );

    run.step(
        &env,
        "claim creator royalty",
        || {
            let amount = client.claim_royalties(&creator, &creator);
            assert_eq!(amount, expected_royalty);
            amount
        },
        || assert_core_invariants(&client, &creator, &holders),
    );
    run.step(
        &env,
        "claim seller proceeds",
        || {
            let amount = client.claim_secondary_proceeds(&creator, &seller);
            assert_eq!(amount, sale.seller_proceeds);
            amount
        },
        || assert_core_invariants(&client, &creator, &holders),
    );
    run.report();
}
