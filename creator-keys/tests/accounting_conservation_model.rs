//! Reference-model tests for dividend fee, per-key allocation, dust, and claims.
//!
//! This contract records liabilities but does not settle an external token. The
//! model therefore reconciles contract accounting values, not token balances.

mod contract_test_env;

use contract_test_env::{
    register_creator_keys, register_test_creator, set_pricing_and_fees, test_env_with_auths,
};
use creator_keys::ContractError;
use soroban_sdk::{testutils::Address as _, Address};

const BPS: i128 = 10_000;

#[derive(Default)]
struct DividendModel {
    protocol_fee: i128,
    allocated: i128,
    dust: i128,
}

impl DividendModel {
    fn deposit(&mut self, amount: i128, supply: u32, protocol_bps: u32) -> i128 {
        let protocol_fee = amount * i128::from(protocol_bps) / BPS;
        let net = amount - protocol_fee;
        let per_key = net / i128::from(supply);
        self.protocol_fee += protocol_fee;
        self.allocated += per_key * i128::from(supply);
        self.dust += net - per_key * i128::from(supply);
        per_key
    }
}

#[test]
fn dividend_deposits_and_claims_conserve_recorded_liabilities() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    set_pricing_and_fees(&env, &client, 100, 9000, 1000);
    let creator = register_test_creator(&env, &client, "alice");
    let holder_a = Address::generate(&env);
    let holder_b = Address::generate(&env);

    // Supply is three keys: two held by A and one by B.
    client.buy_key(&creator, &holder_a, &100, &None);
    client.buy_key(&creator, &holder_a, &100, &None);
    client.buy_key(&creator, &holder_b, &100, &None);
    let distributor = Address::generate(&env);
    let protocol_before = client.get_protocol_recipient_balance();
    let mut model = DividendModel::default();

    // 10% protocol fee floors to 1; net 10 divided by supply 3 allocates 9
    // and leaves one unclaimable unit of distribution dust.
    let first_per_key = model.deposit(11, 3, 1000);
    client.distribute_dividend(&creator, &distributor, &11);
    assert_eq!(first_per_key, 3);
    assert_eq!(
        client.get_protocol_recipient_balance() - protocol_before,
        model.protocol_fee
    );
    assert_eq!(client.get_claimable_dividend(&creator, &holder_a), 6);
    assert_eq!(client.get_claimable_dividend(&creator, &holder_b), 3);

    // A one-unit deposit is the minimum positive input. With three keys it is
    // fully lost to per-key floor rounding, as specified for v1.
    let min_per_key = model.deposit(1, 3, 1000);
    client.distribute_dividend(&creator, &distributor, &1);
    assert_eq!(min_per_key, 0);
    assert_eq!(client.get_claimable_dividend(&creator, &holder_a), 6);
    assert_eq!(client.get_claimable_dividend(&creator, &holder_b), 3);

    // Large but valid amount exercises checked accumulation without changing
    // the floor policy. Each holder can claim its full accumulated liability.
    let large_amount = 1_000_000_000_003i128;
    let large_per_key = model.deposit(large_amount, 3, 1000);
    client.distribute_dividend(&creator, &distributor, &large_amount);
    assert!(large_per_key > 0);

    let claim_a = client.claim_dividend(&creator, &holder_a);
    let claim_b = client.claim_dividend(&creator, &holder_b);
    assert_eq!(claim_a, 2 * (3 + large_per_key));
    assert_eq!(claim_b, 3 + large_per_key);
    assert_eq!(client.get_claimable_dividend(&creator, &holder_a), 0);
    assert_eq!(client.get_claimable_dividend(&creator, &holder_b), 0);

    // Model conservation: deposits equal protocol fee + paid holder liability
    // + intentional dust. No claim may be paid a second time.
    let total_deposits = 11 + 1 + large_amount;
    assert_eq!(
        total_deposits,
        model.protocol_fee + claim_a + claim_b + model.dust
    );
    assert_eq!(
        client.try_claim_dividend(&creator, &holder_a),
        Err(Ok(ContractError::NoDividendClaimable))
    );
    assert_eq!(
        client.get_protocol_recipient_balance() - protocol_before,
        model.protocol_fee
    );
}

#[test]
fn rejected_zero_distribution_and_empty_claim_leave_accounting_unchanged() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    set_pricing_and_fees(&env, &client, 100, 9000, 1000);
    let creator = register_test_creator(&env, &client, "bob");
    let holder = Address::generate(&env);
    let distributor = Address::generate(&env);
    client.buy_key(&creator, &holder, &100, &None);

    let protocol_before = client.get_protocol_recipient_balance();
    let claimable_before = client.get_claimable_dividend(&creator, &holder);
    assert_eq!(claimable_before, 0);

    assert_eq!(
        client.try_distribute_dividend(&creator, &distributor, &0),
        Err(Ok(ContractError::ZeroDistributionAmount))
    );
    assert_eq!(
        client.try_claim_dividend(&creator, &holder),
        Err(Ok(ContractError::NoDividendClaimable))
    );
    assert_eq!(client.get_protocol_recipient_balance(), protocol_before);
    assert_eq!(
        client.get_claimable_dividend(&creator, &holder),
        claimable_before
    );
}
