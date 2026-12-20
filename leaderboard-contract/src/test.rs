extern crate std;

use crate::{Error, LeaderboardContract, LeaderboardContractClient, MetricType};
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn authorized_updates_are_sorted_and_repeatable() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(LeaderboardContract, ());
    let client = LeaderboardContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let integration = Address::generate(&env);
    let key = Address::generate(&env);
    let first = Address::generate(&env);
    let second = Address::generate(&env);
    client.initialize(&admin);
    client.set_authorized(&admin, &integration, &true);
    client.update_leaderboard(&integration, &key, &first, &MetricType::Volume, &10);
    client.update_leaderboard(&integration, &key, &second, &MetricType::Volume, &20);
    assert_eq!(
        client
            .get_leaderboard(&key, &MetricType::Volume, &10)
            .get(0)
            .unwrap()
            .wallet,
        second
    );
    client.update_leaderboard(&integration, &key, &first, &MetricType::Volume, &30);
    assert_eq!(
        client
            .get_leaderboard(&key, &MetricType::Volume, &1)
            .get(0)
            .unwrap()
            .score,
        30
    );
}

#[test]
fn authorization_and_limits_are_enforced() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(LeaderboardContract, ());
    let client = LeaderboardContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let caller = Address::generate(&env);
    let key = Address::generate(&env);
    client.initialize(&admin);
    assert_eq!(
        client.try_update_leaderboard(&caller, &key, &caller, &MetricType::Pnl, &1),
        Err(Ok(Error::Unauthorized))
    );
    assert_eq!(
        client.try_get_leaderboard(&key, &MetricType::Pnl, &101),
        Err(Ok(Error::InvalidLimit))
    );
}
