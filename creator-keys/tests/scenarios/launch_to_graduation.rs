use super::harness::{assert_core_invariants, new_creator_client, scenario_env, setup_creator};
use creator_keys::CreatorKeysContractClient;
use soroban_sdk::{testutils::Address as _, Address};

const SEED: u64 = 0x1320_0001;
const AUCTION_SUPPLY: u32 = 4;
const AUCTION_PRICE: i128 = 100;

fn check(client: &CreatorKeysContractClient<'_>, creator: &Address, holders: &[Address]) {
    assert_core_invariants(client, creator, holders);
}

#[test]
fn launch_auction_graduates_into_curve_trading() {
    let (env, mut run) = scenario_env(SEED);
    let client = new_creator_client(&env);
    let (_admin, creator) = setup_creator(&env, &client, "launch", 1_000);
    let mut buyers: Vec<Address> = (0..4).map(|_| Address::generate(&env)).collect();
    run.shuffle(&mut buyers);
    client.set_curve_slope(&_admin, &50);

    run.step(
        &env,
        "configure launch allocation",
        || client.configure_auction(&creator, &creator, &AUCTION_PRICE, &AUCTION_SUPPLY),
        || check(&client, &creator, &buyers),
    );

    for (index, buyer) in buyers.iter().enumerate() {
        let expected_supply = index as u32 + 1;
        run.step(
            &env,
            "buy launch allocation",
            || client.buy_key(&creator, buyer, &AUCTION_PRICE, &None),
            || {
                check(&client, &creator, &buyers);
                assert_eq!(client.get_total_key_supply(&creator), expected_supply);
            },
        );
    }

    run.step(
        &env,
        "verify launch allocation is sold",
        || {
            let auction = client.get_auction_config(&creator).unwrap();
            assert_eq!(auction.auction_sold, AUCTION_SUPPLY);
            assert_eq!(auction.auction_supply, AUCTION_SUPPLY);
        },
        || check(&client, &creator, &buyers),
    );
    let post_graduation_buyer = buyers[run.range(0, (buyers.len() - 1) as u64) as usize].clone();
    let quote = client.get_buy_quote(&creator);
    run.step(
        &env,
        "verify graduated curve quote",
        || {
            assert_eq!(
                quote.price,
                client.query_price(&creator, &u64::from(AUCTION_SUPPLY))
            );
            assert!(quote.price > AUCTION_PRICE);
        },
        || check(&client, &creator, &buyers),
    );
    run.step(
        &env,
        "first bonding-curve trade",
        || client.buy_key(&creator, &post_graduation_buyer, &quote.total_amount, &None),
        || check(&client, &creator, &buyers),
    );

    run.step(
        &env,
        "verify holder registry after graduation",
        || {
            assert_eq!(
                client.get_creator_holder_count(&creator),
                buyers.len() as u32,
                "graduation must preserve the holder registry"
            );
        },
        || check(&client, &creator, &buyers),
    );
    run.report();
}
