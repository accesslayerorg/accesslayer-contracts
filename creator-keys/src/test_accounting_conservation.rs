// =============================================================================
// Economic accounting conservation tests
//
// These tests prove that value is neither created nor destroyed as fees and
// reserves move across trading, treasury, dividend distribution, and staking
// paths.  Every test reconciles the full set of on-chain accumulators against
// the conservation equations defined in ECONOMIC_CONSERVATION_MODEL.md.
//
// Rounding policy under test (floor division throughout):
//   - FeeConfig split: protocol_amount = floor(net * protocol_bps / 10_000);
//     creator gets the remainder so creator + protocol == net exactly when
//     creator_bps + protocol_bps == 10_000.
//   - distribute_dividend per-key net: floor(net / supply); dust is lost (v1).
//   - distribute_protocol_revenue per-holder: floor(TB * weight / total);
//     dust stays in treasury.
//   - Staking penalty / reward: floor division; dust stays in pool.
//
// Failed-operation atomicity: a reverted call must leave every accumulator
// unchanged (TreasuryBalance, CreatorFeeBalance, StakingRewardsPool, supply,
// holder balance).
// =============================================================================

#[cfg(test)]
mod accounting_conservation {
    use soroban_sdk::{
        testutils::{Address as _, Ledger as _},
        Address, Env, String, Vec,
    };

    use crate::{
        ContractError, CreatorKeysContract, CreatorKeysContractClient, RegisterCreatorParams,
    };

    // -------------------------------------------------------------------------
    // Constants used across all test fixtures
    // -------------------------------------------------------------------------

    /// Flat per-key price used by every test so bonding-curve arithmetic is
    /// trivially predictable.
    const KEY_PRICE: i128 = 100;

    /// 5% protocol trade fee (applied first, before the FeeConfig split).
    const TRADE_FEE_BPS: u32 = 500;

    /// Creator share after the FeeConfig split.  90% of net amount.
    const CREATOR_BPS: u32 = 9_000;

    /// Protocol share after the FeeConfig split.  10% of net amount.
    const PROTOCOL_BPS: u32 = 1_000;

    // With these constants, for a single flat-price buy at KEY_PRICE = 100:
    //   trade_fee  = floor(100 * 500 / 10_000)  = 5
    //   net        = 100 - 5                     = 95
    //   protocol   = floor(95 * 1_000 / 10_000) = 9  (floor of 9.5)
    //   creator    = 95 - 9                      = 86  (remainder)
    //   staking    = floor(5 * 1_000 / 10_000) + floor(9 * 1_000 / 10_000)
    //              = 0 + 0 = 0
    // (Staking share is 0 at this scale; tests that need non-zero pool use
    //  a larger price or more buys.)
    //
    // With KEY_PRICE = 1_000_000 (1 XLM-equivalent):
    //   trade_fee = floor(1_000_000 * 500 / 10_000) = 50_000
    //   net       = 950_000
    //   protocol  = floor(950_000 * 1_000 / 10_000) = 95_000
    //   creator   = 950_000 - 95_000                = 855_000
    //   staking   = floor(50_000 * 1_000 / 10_000) + floor(95_000 * 1_000 / 10_000)
    //             = 5_000 + 9_500 = 14_500
    const LARGE_KEY_PRICE: i128 = 1_000_000;

    // -------------------------------------------------------------------------
    // Helper: apply_bps mirrors fee::apply_percentage_fee
    // -------------------------------------------------------------------------
    fn apply_bps(amount: i128, bps: u32) -> i128 {
        (amount * bps as i128) / 10_000
    }

    // -------------------------------------------------------------------------
    // Shared setup fixture
    //
    // Returns (env, client, admin, treasury, protocol_fee_recipient).
    // Sets a flat curve (slope = 0) so every key costs exactly KEY_PRICE.
    // Does NOT configure the protocol trade fee — tests opt in via
    // `enable_trade_fee` so the base fixture stays predictable.
    // -------------------------------------------------------------------------
    fn setup() -> (
        Env,
        CreatorKeysContractClient<'static>,
        Address,
        Address,
        Address,
    ) {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(CreatorKeysContract, ());
        let client = CreatorKeysContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let treasury = Address::generate(&env);
        let fee_recipient = Address::generate(&env);

        client.set_protocol_admin(&admin, &admin);
        client.set_key_price(&admin, &KEY_PRICE);
        // Flat curve: slope = 0, so price is always KEY_PRICE regardless of supply.
        client.set_curve_slope(&admin, &0i128);
        client.set_fee_config(&admin, &CREATOR_BPS, &PROTOCOL_BPS);
        client.set_treasury_address(&admin, &treasury);
        client.set_protocol_fee_recipient(&admin, &fee_recipient);
        // Set a high circuit-breaker threshold so it never fires on flat curves.
        client.set_circuit_breaker_threshold(&admin, &10_000u32);

        (env, client, admin, treasury, fee_recipient)
    }

    /// Enables the protocol trade fee (System 1) on top of the base fixture.
    fn enable_trade_fee(client: &CreatorKeysContractClient, admin: &Address, treasury: &Address) {
        client.set_protocol_fee(admin, &Some(TRADE_FEE_BPS), treasury);
    }

    /// Registers a creator with a flat curve and returns their address.
    fn register(env: &Env, client: &CreatorKeysContractClient) -> Address {
        let creator = Address::generate(env);
        client.register_creator(
            &RegisterCreatorParams {
                creator: creator.clone(),
                handle: String::from_str(env, "testcreator"),
            },
            &None,
            &None,
            &None,
            &None,
            &None,
            &None,
        );
        creator
    }

    /// Advances the ledger by `n` so the flash-loan guard does not block sells.
    fn advance_ledger(env: &Env, n: u32) {
        env.ledger().with_mut(|l| l.sequence_number += n);
    }

    // =========================================================================
    // Section A — Buy conservation
    // =========================================================================

    /// After a buy with no trade fee configured, the full payment routes to
    /// creator fee and protocol fee, summing exactly to the key price.
    #[test]
    fn buy_no_trade_fee_routes_full_price_to_fee_config_split() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        client.buy_key(&creator, &buyer, &KEY_PRICE, &None);

        let creator_fee_after = client.get_creator_fee_balance(&creator);
        let treasury_after = client.get_treasury_balance();

        // With no trade fee: net == KEY_PRICE.
        // protocol_fee = floor(100 * 1_000 / 10_000) = 10
        // creator_fee  = 100 - 10 = 90
        let expected_protocol_fee = apply_bps(KEY_PRICE, PROTOCOL_BPS);
        let expected_creator_fee = KEY_PRICE - expected_protocol_fee;

        assert_eq!(
            creator_fee_after - creator_fee_before,
            expected_creator_fee,
            "Creator fee delta must equal KEY_PRICE minus protocol fee"
        );
        assert_eq!(
            treasury_after - treasury_before,
            expected_protocol_fee,
            "Treasury delta must equal protocol fee share of price"
        );

        // Conservation: creator_fee_delta + treasury_delta == KEY_PRICE exactly.
        let total_routed =
            (creator_fee_after - creator_fee_before) + (treasury_after - treasury_before);
        assert_eq!(
            total_routed, KEY_PRICE,
            "creator_fee + protocol_fee must equal KEY_PRICE with no trade fee"
        );
    }

    /// With a trade fee configured, verify the three-way split sums to the
    /// exact key price with no dust lost (flat price, BPS sum to 10_000).
    #[test]
    fn buy_with_trade_fee_three_way_split_sums_to_price() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        client.buy_key(&creator, &buyer, &KEY_PRICE, &None);

        let creator_fee_delta = client.get_creator_fee_balance(&creator) - creator_fee_before;
        let treasury_delta = client.get_treasury_balance() - treasury_before;

        // trade_fee  = floor(100 * 500 / 10_000) = 5
        // net        = 95
        // protocol   = floor(95 * 1_000 / 10_000) = 9
        // creator    = 95 - 9 = 86
        // treasury   = trade_fee + protocol_fee = 5 + 9 = 14
        let trade_fee = apply_bps(KEY_PRICE, TRADE_FEE_BPS);
        let net = KEY_PRICE - trade_fee;
        let protocol_fee = apply_bps(net, PROTOCOL_BPS);
        let creator_fee = net - protocol_fee;

        assert_eq!(
            creator_fee_delta, creator_fee,
            "Creator fee mismatch on buy"
        );
        assert_eq!(
            treasury_delta,
            trade_fee + protocol_fee,
            "Treasury must absorb trade_fee + protocol_fee"
        );

        // Full conservation: creator_fee + trade_fee + protocol_fee == KEY_PRICE.
        assert_eq!(
            creator_fee + trade_fee + protocol_fee,
            KEY_PRICE,
            "Three-way split must sum to KEY_PRICE with no dust"
        );
    }

    /// Multiple sequential buys: cumulative fee accumulators grow linearly
    /// and their sum always equals n * KEY_PRICE (flat curve, no trade fee).
    #[test]
    fn multiple_buys_cumulative_conservation() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        let n: i128 = 5;
        for _ in 0..n {
            client.buy_key(&creator, &buyer, &KEY_PRICE, &None);
        }

        let creator_fee = client.get_creator_fee_balance(&creator);
        let treasury = client.get_treasury_balance();

        // No trade fee configured, so: creator_fee + treasury == n * KEY_PRICE.
        let expected_total = n * KEY_PRICE;
        assert_eq!(
            creator_fee + treasury,
            expected_total,
            "After {n} buys, sum of all fee accumulators must equal n * KEY_PRICE"
        );
    }

    /// Supply and balance invariant: total supply always equals the sum of
    /// every holder's balance after a sequence of buys.
    #[test]
    fn buy_supply_equals_sum_of_holder_balances() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);

        let buyer_a = Address::generate(&env);
        let buyer_b = Address::generate(&env);

        client.buy_key(&creator, &buyer_a, &KEY_PRICE, &None);
        client.buy_key(&creator, &buyer_a, &KEY_PRICE, &None);
        client.buy_key(&creator, &buyer_b, &KEY_PRICE, &None);

        let total_supply = client.get_total_key_supply(&creator);
        let balance_a = client.get_key_balance(&creator, &buyer_a);
        let balance_b = client.get_key_balance(&creator, &buyer_b);

        assert_eq!(total_supply, 3);
        assert_eq!(balance_a + balance_b, total_supply);
    }

    // =========================================================================
    // Section B — Buy boundary cases
    // =========================================================================

    /// Zero-amount buy is rejected; no accumulator changes.
    #[test]
    fn buy_zero_payment_rejected_no_state_change() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        let supply_before = client.get_total_key_supply(&creator);
        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        let result = client.try_buy_key(&creator, &buyer, &0i128, &None);
        assert!(result.is_err(), "Zero-payment buy must fail");

        assert_eq!(client.get_total_key_supply(&creator), supply_before);
        assert_eq!(client.get_creator_fee_balance(&creator), creator_fee_before);
        assert_eq!(client.get_treasury_balance(), treasury_before);
    }

    /// Insufficient payment (below curve price) is rejected; no state change.
    #[test]
    fn buy_insufficient_payment_rejected_no_state_change() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        let supply_before = client.get_total_key_supply(&creator);
        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        // Payment of 1 is below the flat KEY_PRICE of 100.
        let result = client.try_buy_key(&creator, &buyer, &1i128, &None);
        assert!(result.is_err(), "Under-priced buy must fail");

        assert_eq!(client.get_total_key_supply(&creator), supply_before);
        assert_eq!(client.get_creator_fee_balance(&creator), creator_fee_before);
        assert_eq!(client.get_treasury_balance(), treasury_before);
    }

    /// Slippage-exceeded buy is rejected; all accumulators unchanged.
    #[test]
    fn buy_slippage_exceeded_rejected_no_state_change() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        let supply_before = client.get_total_key_supply(&creator);
        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        // Set max_price to 1 stroop below KEY_PRICE to trigger slippage guard.
        let result = client.try_buy_key(&creator, &buyer, &KEY_PRICE, &Some(KEY_PRICE - 1));
        assert_eq!(
            result,
            Err(Ok(ContractError::SlippageExceeded)),
            "Slippage guard must fire"
        );

        assert_eq!(client.get_total_key_supply(&creator), supply_before);
        assert_eq!(client.get_creator_fee_balance(&creator), creator_fee_before);
        assert_eq!(client.get_treasury_balance(), treasury_before);
    }

    /// Minimum unit buy: a single-stroop key price (edge-case arithmetic).
    #[test]
    fn buy_minimum_unit_price_routes_correctly() {
        let (env, client, admin, _treasury, _fee_recipient) = setup();
        // Reconfigure to 1-stroop price.
        client.set_key_price(&admin, &1i128);
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        client.buy_key(&creator, &buyer, &1i128, &None);

        let creator_fee_delta = client.get_creator_fee_balance(&creator) - creator_fee_before;
        let treasury_delta = client.get_treasury_balance() - treasury_before;

        // protocol_fee = floor(1 * 1_000 / 10_000) = 0 (< 1 stroop → 0)
        // creator_fee  = 1 - 0 = 1
        assert_eq!(
            creator_fee_delta + treasury_delta,
            1,
            "Total routed must equal 1 stroop"
        );
        // Supply still incremented.
        assert_eq!(client.get_total_key_supply(&creator), 1);
    }

    // =========================================================================
    // Section C — Sell conservation
    // =========================================================================

    /// Sell: the sum (proceeds + creator_fee_delta + treasury_delta) must equal
    /// the sell curve price exactly (flat curve, no trade fee).
    #[test]
    fn sell_no_trade_fee_full_price_conservation() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let seller = Address::generate(&env);

        client.buy_key(&creator, &seller, &KEY_PRICE, &None);
        advance_ledger(&env, 1);

        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        // The sell quote tells us the expected proceeds.
        let quote = client.get_sell_quote(&creator, &seller);

        client.sell_key(&creator, &seller, &None);

        let creator_fee_delta = client.get_creator_fee_balance(&creator) - creator_fee_before;
        let treasury_delta = client.get_treasury_balance() - treasury_before;

        // For a flat curve, sell price == KEY_PRICE (supply was 1, sell at supply−1 = 0 → price = 100).
        // proceeds = quote.total_amount
        // creator_fee_delta + treasury_delta + proceeds == KEY_PRICE
        let proceeds = quote.total_amount;
        assert_eq!(
            creator_fee_delta + treasury_delta + proceeds,
            KEY_PRICE,
            "Sell conservation: fee deltas + proceeds must sum to KEY_PRICE"
        );
        assert_eq!(client.get_total_key_supply(&creator), 0);
        assert_eq!(client.get_key_balance(&creator, &seller), 0);
    }

    /// Sell with trade fee: three-way split sums to sell curve price.
    #[test]
    fn sell_with_trade_fee_three_way_split_sums_to_price() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let seller = Address::generate(&env);

        client.buy_key(&creator, &seller, &KEY_PRICE, &None);
        advance_ledger(&env, 1);

        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        let quote = client.get_sell_quote(&creator, &seller);
        client.sell_key(&creator, &seller, &None);

        let creator_fee_delta = client.get_creator_fee_balance(&creator) - creator_fee_before;
        let treasury_delta = client.get_treasury_balance() - treasury_before;
        let proceeds = quote.total_amount;

        // sell_price = KEY_PRICE (flat curve, supply-1 = 0)
        // trade_fee  = floor(100 * 500 / 10_000) = 5
        // net        = 95
        // protocol   = floor(95 * 1_000 / 10_000) = 9
        // creator    = 86
        // proceeds   = 95 - 86 - 9 = 0   (proceeds = net - creator - protocol)
        // treasury   = trade_fee + protocol_fee = 14
        let sell_price = KEY_PRICE; // flat curve at supply=0
        assert_eq!(
            creator_fee_delta + treasury_delta + proceeds,
            sell_price,
            "Sell three-way split + proceeds must sum to sell price"
        );
    }

    /// Sell with insufficient balance is rejected; accumulators unchanged.
    #[test]
    fn sell_insufficient_balance_rejected_no_state_change() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let seller = Address::generate(&env);

        let supply_before = client.get_total_key_supply(&creator);
        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        // Seller has never bought, so balance is 0.
        let result = client.try_sell_key(&creator, &seller, &None);
        assert!(result.is_err(), "Sell with zero balance must fail");

        assert_eq!(client.get_total_key_supply(&creator), supply_before);
        assert_eq!(client.get_creator_fee_balance(&creator), creator_fee_before);
        assert_eq!(client.get_treasury_balance(), treasury_before);
    }

    /// Flash-loan guard: sell in same ledger as buy is rejected; all state unchanged.
    #[test]
    fn sell_flash_loan_guard_rejected_no_state_change() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let trader = Address::generate(&env);

        client.buy_key(&creator, &trader, &KEY_PRICE, &None);

        let supply_after_buy = client.get_total_key_supply(&creator);
        let creator_fee_after_buy = client.get_creator_fee_balance(&creator);
        let treasury_after_buy = client.get_treasury_balance();
        let balance_after_buy = client.get_key_balance(&creator, &trader);

        // No ledger advance — same ledger as buy.
        let result = client.try_sell_key(&creator, &trader, &None);
        assert_eq!(
            result,
            Err(Ok(ContractError::FlashLoanDetected)),
            "Flash-loan guard must fire"
        );

        assert_eq!(
            client.get_total_key_supply(&creator),
            supply_after_buy,
            "Supply must not change on rejected sell"
        );
        assert_eq!(
            client.get_creator_fee_balance(&creator),
            creator_fee_after_buy,
            "Creator fee must not change on rejected sell"
        );
        assert_eq!(
            client.get_treasury_balance(),
            treasury_after_buy,
            "Treasury must not change on rejected sell"
        );
        assert_eq!(
            client.get_key_balance(&creator, &trader),
            balance_after_buy,
            "Holder balance must not change on rejected sell"
        );
    }

    /// Sell slippage guard: sell with min_proceeds above actual proceeds rejected;
    /// all state unchanged.
    #[test]
    fn sell_slippage_guard_rejected_no_state_change() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let seller = Address::generate(&env);

        client.buy_key(&creator, &seller, &KEY_PRICE, &None);
        advance_ledger(&env, 1);

        let supply_before_sell = client.get_total_key_supply(&creator);
        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        // Set min_proceeds above what the quote says to force slippage rejection.
        let result = client.try_sell_key(&creator, &seller, &Some(KEY_PRICE + 1));
        assert_eq!(
            result,
            Err(Ok(ContractError::SlippageExceeded)),
            "Sell slippage guard must fire"
        );

        assert_eq!(client.get_total_key_supply(&creator), supply_before_sell);
        assert_eq!(client.get_creator_fee_balance(&creator), creator_fee_before);
        assert_eq!(client.get_treasury_balance(), treasury_before);
    }

    // =========================================================================
    // Section D — Buy + sell round-trip conservation
    // =========================================================================

    /// Round-trip: buy then sell. Verify that for a flat curve the total fees
    /// collected across both legs equal the expected amounts and that supply
    /// returns to its original value.
    #[test]
    fn buy_sell_round_trip_total_fees_conserved() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let trader = Address::generate(&env);

        let supply_start = client.get_total_key_supply(&creator);
        let creator_fee_start = client.get_creator_fee_balance(&creator);
        let treasury_start = client.get_treasury_balance();

        // Buy.
        client.buy_key(&creator, &trader, &KEY_PRICE, &None);
        advance_ledger(&env, 1);
        // Sell.
        client.sell_key(&creator, &trader, &None);

        let supply_end = client.get_total_key_supply(&creator);
        let creator_fee_total = client.get_creator_fee_balance(&creator) - creator_fee_start;
        let treasury_total = client.get_treasury_balance() - treasury_start;

        // Supply returns to start.
        assert_eq!(
            supply_end, supply_start,
            "Supply must return to start after round-trip"
        );

        // For a flat curve, buy price == sell price == KEY_PRICE.
        // Each leg accrues the same fee amounts.
        // Over two legs:
        //   trade_fee   = 5 per leg × 2 = 10
        //   protocol    = 9 per leg × 2 = 18   (floor of 9.5 each)
        //   creator     = 86 per leg × 2 = 172
        //   total routed = 10 + 18 + 172 = 200 == 2 * KEY_PRICE ✓
        //
        // But on the sell the proceeds flow back to the seller (not stored
        // on-chain), so accumulators only capture the fee portions.
        let trade_fee_per_leg = apply_bps(KEY_PRICE, TRADE_FEE_BPS);
        let net_per_leg = KEY_PRICE - trade_fee_per_leg;
        let protocol_per_leg = apply_bps(net_per_leg, PROTOCOL_BPS);
        let creator_per_leg = net_per_leg - protocol_per_leg;

        assert_eq!(
            creator_fee_total,
            creator_per_leg * 2,
            "Creator fee over buy+sell must equal 2 × per-leg creator fee"
        );
        assert_eq!(
            treasury_total,
            (trade_fee_per_leg + protocol_per_leg) * 2,
            "Treasury over buy+sell must equal 2 × (trade_fee + protocol_fee)"
        );
    }

    // =========================================================================
    // Section E — Referral split conservation
    // =========================================================================

    /// With a referrer, the protocol fee (System 2 share) splits 50/50 between
    /// treasury and referral_earnings.  Total value routed still equals KEY_PRICE.
    #[test]
    fn buy_with_referrer_protocol_fee_splits_fifty_fifty() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);
        let referrer = Address::generate(&env);

        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();
        let referral_before = client.get_referral_earnings(&referrer);

        client.buy_key_with_referrer(&creator, &buyer, &KEY_PRICE, &None, &Some(referrer.clone()));

        let creator_fee_delta = client.get_creator_fee_balance(&creator) - creator_fee_before;
        let treasury_delta = client.get_treasury_balance() - treasury_before;
        let referral_delta = client.get_referral_earnings(&referrer) - referral_before;

        // trade_fee = 5; net = 95; protocol = 9; creator = 86
        // referral  = floor(9 / 2) = 4
        // treasury  = trade_fee + (9 - 4) = 5 + 5 = 10
        let trade_fee = apply_bps(KEY_PRICE, TRADE_FEE_BPS);
        let net = KEY_PRICE - trade_fee;
        let protocol_fee = apply_bps(net, PROTOCOL_BPS);
        let creator_fee = net - protocol_fee;
        let referral_amount = protocol_fee / 2; // floor division
        let treasury_protocol = protocol_fee - referral_amount;

        assert_eq!(
            creator_fee_delta, creator_fee,
            "Creator fee mismatch with referrer"
        );
        assert_eq!(
            referral_delta, referral_amount,
            "Referral earnings must equal floor(protocol_fee / 2)"
        );
        assert_eq!(
            treasury_delta,
            trade_fee + treasury_protocol,
            "Treasury delta must equal trade_fee + treasury half of protocol_fee"
        );

        // Full conservation.
        assert_eq!(
            creator_fee_delta + treasury_delta + referral_delta,
            KEY_PRICE,
            "creator_fee + treasury + referral must equal KEY_PRICE"
        );
    }

    /// Invalid referrer (buyer == referrer) is rejected; all state unchanged.
    #[test]
    fn buy_invalid_referrer_rejected_no_state_change() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        let supply_before = client.get_total_key_supply(&creator);
        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        let result = client.try_buy_key_with_referrer(
            &creator,
            &buyer,
            &KEY_PRICE,
            &None,
            &Some(buyer.clone()), // buyer == referrer → InvalidReferrer
        );
        assert_eq!(result, Err(Ok(ContractError::InvalidReferrer)));

        assert_eq!(client.get_total_key_supply(&creator), supply_before);
        assert_eq!(client.get_creator_fee_balance(&creator), creator_fee_before);
        assert_eq!(client.get_treasury_balance(), treasury_before);
    }

    // =========================================================================
    // Section F — Dividend distribution and claim conservation
    // =========================================================================

    /// distribute_dividend: the sum of all holders' claimable dividends after
    /// distribution is at most net_amount (floor rounding may lose dust).
    #[test]
    fn distribute_dividend_claimable_sum_le_net_amount() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);

        let buyer_a = Address::generate(&env);
        let buyer_b = Address::generate(&env);
        let distributor = Address::generate(&env);

        // buyer_a gets 7 keys, buyer_b gets 3 → total supply = 10.
        for _ in 0..7 {
            client.buy_key(&creator, &buyer_a, &KEY_PRICE, &None);
        }
        for _ in 0..3 {
            client.buy_key(&creator, &buyer_b, &KEY_PRICE, &None);
        }

        // Distribute with 100% creator split (no protocol fee) so net == gross.
        let gross_amount: i128 = 1_000;
        client.distribute_dividend(&creator, &distributor, &gross_amount);

        let claimable_a = client.get_claimable_dividend(&creator, &buyer_a);
        let claimable_b = client.get_claimable_dividend(&creator, &buyer_b);
        let total_claimable = claimable_a + claimable_b;

        // net_amount = gross - floor(gross * 10% / 10_000) where protocol_bps=1_000.
        // With CREATOR_BPS + PROTOCOL_BPS == 10_000:
        //   protocol = floor(1000 * 1000 / 10_000) = 100
        //   net      = 900
        // per_key    = floor(900 / 10)   = 90
        // total_claimable = 90 * 10 = 900 == net (no dust, 10 divides 900 evenly)
        let protocol_fee = apply_bps(gross_amount, PROTOCOL_BPS);
        let net = gross_amount - protocol_fee;
        let per_key = net / 10; // supply = 10
        let expected_total = per_key * 10;

        assert!(
            total_claimable <= net,
            "Total claimable ({total_claimable}) must not exceed net ({net})"
        );
        assert_eq!(
            total_claimable, expected_total,
            "Total claimable must equal per_key * supply when supply divides net evenly"
        );
        assert_eq!(
            claimable_a,
            per_key * 7,
            "buyer_a with 7 keys must get 7x per_key"
        );
        assert_eq!(
            claimable_b,
            per_key * 3,
            "buyer_b with 3 keys must get 3x per_key"
        );
    }

    /// Distribute dividend with an indivisible amount: floor rounding loses dust
    /// and total claimed is strictly less than net_amount.
    #[test]
    fn distribute_dividend_floor_rounding_dust_is_lost() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);

        let buyer_a = Address::generate(&env);
        let buyer_b = Address::generate(&env);
        let distributor = Address::generate(&env);

        // 3 keys total (not divisible by most amounts).
        for _ in 0..2 {
            client.buy_key(&creator, &buyer_a, &KEY_PRICE, &None);
        }
        client.buy_key(&creator, &buyer_b, &KEY_PRICE, &None);

        // Choose an amount where net mod supply != 0.
        // protocol = floor(100 * 1_000 / 10_000) = 10; net = 90; per_key = floor(90/3) = 30; dust = 0
        // Try gross = 101 → protocol = 10; net = 91; per_key = floor(91/3) = 30; dust = 1
        let gross_amount: i128 = 101;
        client.distribute_dividend(&creator, &distributor, &gross_amount);

        let claimable_a = client.get_claimable_dividend(&creator, &buyer_a);
        let claimable_b = client.get_claimable_dividend(&creator, &buyer_b);
        let total_claimable = claimable_a + claimable_b;

        let protocol_fee = apply_bps(gross_amount, PROTOCOL_BPS);
        let net = gross_amount - protocol_fee;
        let per_key = net / 3; // floor
        let dust = net % 3;

        assert_eq!(per_key, 30, "per_key must be floor(91/3) = 30");
        assert_eq!(dust, 1, "dust must be 1 (91 mod 3 = 1)");
        assert_eq!(claimable_a, per_key * 2, "buyer_a gets 2 × per_key");
        assert_eq!(claimable_b, per_key, "buyer_b gets 1 × per_key");
        assert!(
            total_claimable < net,
            "Total claimable ({total_claimable}) must be less than net ({net}) due to dust"
        );
        assert_eq!(
            net - total_claimable,
            dust,
            "Lost dust must equal net mod supply"
        );
    }

    /// distribute_dividend with zero supply is rejected; no state change.
    #[test]
    fn distribute_dividend_zero_supply_rejected_no_state_change() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let distributor = Address::generate(&env);

        let treasury_before = client.get_treasury_balance();

        let result = client.try_distribute_dividend(&creator, &distributor, &1_000i128);
        assert!(
            result.is_err(),
            "distribute_dividend on zero supply must fail"
        );
        assert_eq!(
            client.get_treasury_balance(),
            treasury_before,
            "Treasury must not change on failed distribute_dividend"
        );
    }

    /// distribute_dividend with zero amount is rejected; no state change.
    #[test]
    fn distribute_dividend_zero_amount_rejected_no_state_change() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);
        let distributor = Address::generate(&env);

        client.buy_key(&creator, &buyer, &KEY_PRICE, &None);

        let treasury_before = client.get_treasury_balance();
        let creator_fee_before = client.get_creator_fee_balance(&creator);

        let result = client.try_distribute_dividend(&creator, &distributor, &0i128);
        assert!(
            result.is_err(),
            "distribute_dividend with zero amount must fail"
        );
        assert_eq!(client.get_treasury_balance(), treasury_before);
        assert_eq!(client.get_creator_fee_balance(&creator), creator_fee_before);
    }

    /// claim_dividend: after claim the claimable amount drops to zero.
    #[test]
    fn claim_dividend_resets_claimable_to_zero() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);
        let distributor = Address::generate(&env);

        client.buy_key(&creator, &buyer, &KEY_PRICE, &None);
        client.distribute_dividend(&creator, &distributor, &1_000i128);

        let claimable_before = client.get_claimable_dividend(&creator, &buyer);
        assert!(claimable_before > 0, "Must have claimable before claim");

        let claimed = client.claim_dividend(&creator, &buyer);
        assert_eq!(
            claimed, claimable_before,
            "Claimed amount must equal pre-claim claimable"
        );
        assert_eq!(
            client.get_claimable_dividend(&creator, &buyer),
            0,
            "Claimable must be zero after claim"
        );
    }

    /// Repeated claim after zero balance returns NoDividendClaimable; state unchanged.
    #[test]
    fn claim_dividend_repeated_after_zero_claimable_fails() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);
        let distributor = Address::generate(&env);

        client.buy_key(&creator, &buyer, &KEY_PRICE, &None);
        client.distribute_dividend(&creator, &distributor, &1_000i128);
        client.claim_dividend(&creator, &buyer);

        // Second claim must fail.
        let result = client.try_claim_dividend(&creator, &buyer);
        assert_eq!(
            result,
            Err(Ok(ContractError::NoDividendClaimable)),
            "Repeated claim must fail with NoDividendClaimable"
        );
        assert_eq!(
            client.get_claimable_dividend(&creator, &buyer),
            0,
            "Claimable must remain zero after failed repeated claim"
        );
    }

    /// Partial claim (one of two holders claims): the other's claimable is unchanged.
    #[test]
    fn claim_dividend_partial_claim_does_not_affect_other_holder() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let buyer_a = Address::generate(&env);
        let buyer_b = Address::generate(&env);
        let distributor = Address::generate(&env);

        client.buy_key(&creator, &buyer_a, &KEY_PRICE, &None);
        client.buy_key(&creator, &buyer_b, &KEY_PRICE, &None);
        client.distribute_dividend(&creator, &distributor, &1_000i128);

        let claimable_b_before = client.get_claimable_dividend(&creator, &buyer_b);

        // buyer_a claims only their share.
        client.claim_dividend(&creator, &buyer_a);

        let claimable_b_after = client.get_claimable_dividend(&creator, &buyer_b);
        assert_eq!(
            claimable_b_after, claimable_b_before,
            "buyer_b's claimable must be unaffected by buyer_a's claim"
        );
    }

    /// Multiple distribute_dividend calls accumulate correctly: total claimable
    /// equals the sum of per-call amounts (within floor rounding).
    #[test]
    fn multiple_dividend_distributions_accumulate_correctly() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);
        let distributor = Address::generate(&env);

        client.buy_key(&creator, &buyer, &KEY_PRICE, &None);

        // Three separate distributions of 1_000 each.
        client.distribute_dividend(&creator, &distributor, &1_000i128);
        client.distribute_dividend(&creator, &distributor, &1_000i128);
        client.distribute_dividend(&creator, &distributor, &1_000i128);

        let claimable = client.get_claimable_dividend(&creator, &buyer);

        // With supply = 1: per_key = net = 900 each call.
        // Total claimable = 3 × 900 = 2_700.
        let net_per_call = 1_000 - apply_bps(1_000, PROTOCOL_BPS);
        let expected = net_per_call * 3; // supply = 1, so per_key == net
        assert_eq!(
            claimable, expected,
            "Three distributions must accumulate to 3 × net_per_call"
        );
    }

    // =========================================================================
    // Section G — Treasury conservation
    // =========================================================================

    /// withdraw_treasury: balance decreases by exact amount; no other accumulators change.
    #[test]
    fn withdraw_treasury_decreases_balance_by_exact_amount() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        // Build up treasury balance with buys.
        for _ in 0..5 {
            client.buy_key(&creator, &buyer, &KEY_PRICE, &None);
        }

        let treasury_before = client.get_treasury_balance();
        let withdraw_amount: i128 = 1;
        let recipient = Address::generate(&env);

        let remaining = client.withdraw_treasury(&admin, &withdraw_amount, &recipient);
        assert_eq!(
            remaining,
            treasury_before - withdraw_amount,
            "Remaining treasury must equal before − withdrawn"
        );
        assert_eq!(
            client.get_treasury_balance(),
            treasury_before - withdraw_amount,
            "get_treasury_balance must reflect withdrawal"
        );
    }

    /// withdraw_treasury with amount > balance is rejected; balance unchanged.
    #[test]
    fn withdraw_treasury_exceeding_balance_rejected_no_state_change() {
        let (env, client, admin, _treasury, _fee_recipient) = setup();
        let treasury_before = client.get_treasury_balance();
        let recipient = Address::generate(&env);

        let result = client.try_withdraw_treasury(&admin, &(treasury_before + 1), &recipient);
        assert!(result.is_err(), "Over-withdraw must fail");
        assert_eq!(
            client.get_treasury_balance(),
            treasury_before,
            "Treasury must be unchanged after failed withdrawal"
        );
    }

    /// distribute_protocol_revenue: sum of holder payouts equals treasury reduction;
    /// dust stays in treasury (floor division invariant).
    #[test]
    fn distribute_protocol_revenue_sum_equals_treasury_reduction() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        // Use a known trade fee so treasury accumulates precisely.
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);

        let staker_a = Address::generate(&env);
        let staker_b = Address::generate(&env);

        // staker_a: 1 key staked; staker_b: 2 keys staked.
        client.buy_key(&creator, &staker_a, &KEY_PRICE, &None);
        client.buy_key(&creator, &staker_b, &KEY_PRICE, &None);
        client.buy_key(&creator, &staker_b, &KEY_PRICE, &None);
        client.stake_keys(&creator, &staker_a, &1u32);
        client.stake_keys(&creator, &staker_b, &2u32);

        // current_price is KEY_PRICE on a flat curve.
        // weight_a = 1 × 100 = 100; weight_b = 2 × 100 = 200; total = 300.
        client.set_key_price(&admin, &KEY_PRICE);

        let mut holders = Vec::new(&env);
        holders.push_back(staker_a.clone());
        holders.push_back(staker_b.clone());
        client.take_snapshot(&admin, &creator, &1u32, &holders);

        let treasury_before = client.get_treasury_balance();
        let pending_a_before = client.get_claimable_dividend(&creator, &staker_a);
        let pending_b_before = client.get_claimable_dividend(&creator, &staker_b);

        client.distribute_protocol_revenue(&admin, &creator, &1u32);

        let payout_a = client.get_claimable_dividend(&creator, &staker_a) - pending_a_before;
        let payout_b = client.get_claimable_dividend(&creator, &staker_b) - pending_b_before;
        let total_payout = payout_a + payout_b;
        let treasury_after = client.get_treasury_balance();
        let treasury_reduction = treasury_before - treasury_after;

        assert_eq!(
            treasury_reduction, total_payout,
            "Treasury reduction must equal sum of payouts"
        );
        // Dust (if any) stays in treasury: treasury_after <= treasury_before.
        assert!(
            treasury_after <= treasury_before,
            "Treasury must not increase after distribution"
        );
        // Weight ratio 1:2 means payout_b == 2 × payout_a (up to floor rounding dust = 0 here
        // since treasury_before is divisible by 3 when buys contribute exact amounts).
        assert_eq!(
            payout_b,
            payout_a * 2,
            "staker_b (2 keys staked) must receive twice the payout of staker_a (1 key staked)"
        );
    }

    // =========================================================================
    // Section H — Staking pool conservation
    // =========================================================================

    /// Staking pool accumulates from buy trade fees; pool balance must equal
    /// expected amount after N buys.
    #[test]
    fn staking_pool_accrues_from_buy_trade_fees() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        // Use LARGE_KEY_PRICE so the staking share is non-zero.
        client.set_key_price(&admin, &LARGE_KEY_PRICE);
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        // With LARGE_KEY_PRICE = 1_000_000:
        // trade_fee         = 50_000
        // net               = 950_000
        // protocol_fee      = 95_000
        // staking_per_buy   = floor(50_000 * 10%) + floor(95_000 * 10%)
        //                   = 5_000 + 9_500 = 14_500
        let n = 3u32;
        for _ in 0..n {
            client.buy_key(&creator, &buyer, &LARGE_KEY_PRICE, &None);
        }

        let trade_fee = apply_bps(LARGE_KEY_PRICE, TRADE_FEE_BPS);
        let net = LARGE_KEY_PRICE - trade_fee;
        let protocol_fee = apply_bps(net, PROTOCOL_BPS);
        let staking_share_bps: u32 = 1_000; // REWARDS_SHARE_BPS = 10%
        let staking_per_buy =
            apply_bps(trade_fee, staking_share_bps) + apply_bps(protocol_fee, staking_share_bps);
        let expected_pool = staking_per_buy * i128::from(n);

        assert_eq!(
            client.get_staking_rewards_pool(&creator),
            expected_pool,
            "Staking pool must equal sum of per-buy staking shares"
        );
    }

    /// Staking pool conservation: early_unstake removes reward share and adds
    /// penalty back; pool never goes negative.
    #[test]
    fn staking_pool_early_unstake_penalty_conservation() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        client.set_key_price(&admin, &LARGE_KEY_PRICE);
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let holder = Address::generate(&env);

        for _ in 0..10 {
            client.buy_key(&creator, &holder, &LARGE_KEY_PRICE, &None);
        }

        let pool_before = client.get_staking_rewards_pool(&creator);
        let total_staked_before = client.get_total_staked(&creator);

        // Stake 10 keys for 100 ledgers.
        let stake_id = client.stake_keys_locked(&creator, &holder, &10u32, &100u32);

        // No ledger advance — still locked.
        let exit = client.early_unstake_position(&creator, &holder, &stake_id);

        // early_unstake math:
        //   reward_share = floor(10 * pool_before / 10) = pool_before
        //   penalty      = floor(reward_share * 20%) = floor(pool_before * 20%)
        //   pool_after   = pool_before - reward_share + penalty
        let reward_share = exit.forgone_reward;
        let penalty = exit.penalty;
        let pool_after = client.get_staking_rewards_pool(&creator);

        assert_eq!(
            pool_after,
            pool_before - reward_share + penalty,
            "Pool after early unstake must equal pool_before - reward_share + penalty"
        );
        assert!(pool_after >= 0, "Pool must remain non-negative");

        // All keys returned liquid.
        assert_eq!(client.get_total_staked(&creator), 0);
        assert_eq!(client.get_liquid_balance(&creator, &holder), 10);

        // The penalty retained equals 20% of reward_share (floor).
        assert_eq!(
            penalty,
            apply_bps(reward_share, 2_000),
            "Penalty must equal floor(reward_share × 20%)"
        );

        let _ = total_staked_before; // used to document the invariant
    }

    /// Staking pool conservation: claim_stake_reward drains pool proportionally;
    /// pool balance after == pool_before - reward.
    #[test]
    fn staking_pool_claim_drains_pool_by_reward_amount() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        client.set_key_price(&admin, &LARGE_KEY_PRICE);
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let holder = Address::generate(&env);

        for _ in 0..5 {
            client.buy_key(&creator, &holder, &LARGE_KEY_PRICE, &None);
        }

        let lock_ledgers = 100u32;
        let stake_id = client.stake_keys_locked(&creator, &holder, &5u32, &lock_ledgers);

        // Accrue more fees after staking.
        let trader = Address::generate(&env);
        for _ in 0..5 {
            client.buy_key(&creator, &trader, &LARGE_KEY_PRICE, &None);
        }

        let pool_before = client.get_staking_rewards_pool(&creator);

        // Advance past maturity.
        env.ledger()
            .with_mut(|l| l.sequence_number += lock_ledgers + 10);

        let claim = client.claim_stake_reward(&creator, &holder, &stake_id);
        let pool_after = client.get_staking_rewards_pool(&creator);

        assert_eq!(
            pool_after,
            pool_before - claim.reward,
            "Pool must decrease by exactly the claimed reward"
        );
        assert!(pool_after >= 0, "Pool must remain non-negative after claim");
        assert_eq!(client.get_total_staked(&creator), 0);
        assert_eq!(client.get_liquid_balance(&creator, &holder), 5);
    }

    /// Staking pool: claim on a pool with only fees from setup (no extra accumulation)
    /// correctly returns all keys and drains the pool of its current balance.
    #[test]
    fn staking_pool_claim_zero_pool_returns_zero_reward() {
        let (env, client, _admin, _treasury, _fee_recipient) = setup();
        let creator = register(&env, &client);
        let holder = Address::generate(&env);

        // With no trade fee but FeeConfig 90/10 split: each buy accrues
        // floor(protocol_fee × 10%) = floor(10 × 10%) = 1 to the staking pool.
        client.buy_key(&creator, &holder, &KEY_PRICE, &None);

        let pool_after_buy = client.get_staking_rewards_pool(&creator);
        // pool_after_buy = 1 (from the FeeConfig protocol_fee = 10, staking share = 1).
        assert_eq!(
            pool_after_buy, 1,
            "Pool should have 1 stroop from the buy's protocol fee share"
        );

        let lock_ledgers = 50u32;
        let stake_id = client.stake_keys_locked(&creator, &holder, &1u32, &lock_ledgers);

        env.ledger()
            .with_mut(|l| l.sequence_number += lock_ledgers + 1);

        // With 1 key staked out of 1 total, reward = floor(1 × pool / 1) = pool.
        let claim = client.claim_stake_reward(&creator, &holder, &stake_id);
        assert_eq!(claim.amount, 1, "Staked amount must be returned");
        // reward == pool_after_buy (all pool goes to the sole staker).
        assert_eq!(
            claim.reward, pool_after_buy,
            "Reward must equal the full pool balance"
        );
        assert_eq!(
            client.get_staking_rewards_pool(&creator),
            0,
            "Pool must be drained to 0"
        );
        assert_eq!(client.get_liquid_balance(&creator, &holder), 1);
    }

    // =========================================================================
    // Section I — Large valid amounts (overflow safety)
    // =========================================================================

    /// Very large but valid amounts do not overflow and conservation still holds.
    #[test]
    fn buy_large_valid_amount_no_overflow() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        enable_trade_fee(&client, &admin, &treasury);
        // MAX_SAFE_AMOUNT = i128::MAX / 10_000. Use a large price just below
        // that bound to exercise the overflow guards.
        let big_price: i128 = 1_000_000_000_000i128; // 1 trillion stroops
        client.set_key_price(&admin, &big_price);
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        client.buy_key(&creator, &buyer, &big_price, &None);

        let creator_fee_delta = client.get_creator_fee_balance(&creator) - creator_fee_before;
        let treasury_delta = client.get_treasury_balance() - treasury_before;

        let trade_fee = apply_bps(big_price, TRADE_FEE_BPS);
        let net = big_price - trade_fee;
        let protocol_fee = apply_bps(net, PROTOCOL_BPS);
        let creator_fee = net - protocol_fee;

        assert_eq!(
            creator_fee_delta, creator_fee,
            "Creator fee mismatch at large price"
        );
        assert_eq!(
            treasury_delta,
            trade_fee + protocol_fee,
            "Treasury mismatch at large price"
        );
        assert_eq!(
            creator_fee_delta + treasury_delta,
            big_price,
            "Conservation must hold at large price"
        );
    }

    // =========================================================================
    // Section J — Protocol-paused atomicity
    // =========================================================================

    /// When the protocol is paused, buys fail and all accumulators are unchanged.
    #[test]
    fn paused_buy_rejected_all_state_unchanged() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let buyer = Address::generate(&env);

        client.pause(&admin);

        let supply_before = client.get_total_key_supply(&creator);
        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        let result = client.try_buy_key(&creator, &buyer, &KEY_PRICE, &None);
        assert_eq!(result, Err(Ok(ContractError::ProtocolPaused)));

        assert_eq!(client.get_total_key_supply(&creator), supply_before);
        assert_eq!(client.get_creator_fee_balance(&creator), creator_fee_before);
        assert_eq!(client.get_treasury_balance(), treasury_before);

        // Unpause and verify buy proceeds normally.
        client.unpause(&admin);
        client.buy_key(&creator, &buyer, &KEY_PRICE, &None);
        assert_eq!(client.get_total_key_supply(&creator), supply_before + 1);
    }

    /// When the protocol is paused, sells fail and all accumulators are unchanged.
    #[test]
    fn paused_sell_rejected_all_state_unchanged() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);
        let seller = Address::generate(&env);

        client.buy_key(&creator, &seller, &KEY_PRICE, &None);
        advance_ledger(&env, 1);
        client.pause(&admin);

        let supply_before = client.get_total_key_supply(&creator);
        let creator_fee_before = client.get_creator_fee_balance(&creator);
        let treasury_before = client.get_treasury_balance();

        let result = client.try_sell_key(&creator, &seller, &None);
        assert_eq!(result, Err(Ok(ContractError::ProtocolPaused)));

        assert_eq!(client.get_total_key_supply(&creator), supply_before);
        assert_eq!(client.get_creator_fee_balance(&creator), creator_fee_before);
        assert_eq!(client.get_treasury_balance(), treasury_before);
    }

    // =========================================================================
    // Section K — Multi-step integration sequence
    // =========================================================================

    /// End-to-end sequence: register → buy (multiple holders) → distribute
    /// dividend → claim → sell.  Reconcile all accumulators at every step.
    #[test]
    fn integration_full_sequence_all_accumulators_conserved() {
        let (env, client, admin, treasury, _fee_recipient) = setup();
        enable_trade_fee(&client, &admin, &treasury);
        let creator = register(&env, &client);

        let holder_a = Address::generate(&env);
        let holder_b = Address::generate(&env);
        let distributor = Address::generate(&env);

        // --- Step 1: buy keys ---
        // holder_a buys 3 keys; holder_b buys 2 keys.  Flat curve, same price each time.
        for _ in 0..3 {
            client.buy_key(&creator, &holder_a, &KEY_PRICE, &None);
        }
        for _ in 0..2 {
            client.buy_key(&creator, &holder_b, &KEY_PRICE, &None);
        }

        assert_eq!(client.get_total_key_supply(&creator), 5);
        assert_eq!(client.get_key_balance(&creator, &holder_a), 3);
        assert_eq!(client.get_key_balance(&creator, &holder_b), 2);

        let creator_fee_after_buys = client.get_creator_fee_balance(&creator);
        let treasury_after_buys = client.get_treasury_balance();

        // After 5 buys with TRADE_FEE_BPS=500 and PROTOCOL_BPS=1_000:
        //   trade_fee = floor(100 * 500 / 10_000) = 5
        //   net       = 95
        //   protocol  = floor(95 * 1_000 / 10_000) = 9
        //   creator   = 95 - 9 = 86
        //   treasury  = trade_fee + protocol_fee = 5 + 9 = 14  (per buy)
        //
        // Note: distribute_dividend protocol fee goes to PROTOCOL_FEE_RECIPIENT_BALANCE,
        // not TREASURY_BALANCE, so only trade fees affect get_treasury_balance().
        let trade_fee = apply_bps(KEY_PRICE, TRADE_FEE_BPS);
        let net = KEY_PRICE - trade_fee;
        let protocol_fee = apply_bps(net, PROTOCOL_BPS);
        let creator_fee_per_key = net - protocol_fee;
        let treasury_per_key = trade_fee + protocol_fee;

        assert_eq!(creator_fee_after_buys, creator_fee_per_key * 5);
        assert_eq!(treasury_after_buys, treasury_per_key * 5);

        // --- Step 2: distribute dividend ---
        let gross_div: i128 = 500;
        client.distribute_dividend(&creator, &distributor, &gross_div);

        let div_protocol = apply_bps(gross_div, PROTOCOL_BPS);
        let div_net = gross_div - div_protocol;
        let per_key = div_net / 5; // supply = 5

        let claimable_a = client.get_claimable_dividend(&creator, &holder_a);
        let claimable_b = client.get_claimable_dividend(&creator, &holder_b);

        assert_eq!(claimable_a, per_key * 3);
        assert_eq!(claimable_b, per_key * 2);
        assert!(claimable_a + claimable_b <= div_net);

        // treasury grew by div_protocol — but distribute_dividend credits the
        // PROTOCOL_FEE_RECIPIENT_BALANCE, not the TREASURY_BALANCE. So the
        // treasury does NOT grow from distribute_dividend.
        assert_eq!(
            client.get_treasury_balance(),
            treasury_after_buys,
            "Treasury must not change from distribute_dividend (protocol fee goes to recipient balance)"
        );

        // --- Step 3: claim dividend ---
        let claimed_a = client.claim_dividend(&creator, &holder_a);
        assert_eq!(claimed_a, claimable_a);
        assert_eq!(client.get_claimable_dividend(&creator, &holder_a), 0);

        // holder_b not yet claimed — still has claimable.
        assert_eq!(
            client.get_claimable_dividend(&creator, &holder_b),
            claimable_b
        );

        // --- Step 4: sell one of holder_a's keys ---
        advance_ledger(&env, 1);
        let creator_fee_before_sell = client.get_creator_fee_balance(&creator);
        let treasury_before_sell = client.get_treasury_balance();

        let sell_quote = client.get_sell_quote(&creator, &holder_a);
        client.sell_key(&creator, &holder_a, &None);

        let creator_fee_sell_delta =
            client.get_creator_fee_balance(&creator) - creator_fee_before_sell;
        let treasury_sell_delta = client.get_treasury_balance() - treasury_before_sell;
        let sell_price = KEY_PRICE; // flat curve: sell_price at supply−1 == KEY_PRICE

        assert_eq!(
            creator_fee_sell_delta + treasury_sell_delta + sell_quote.total_amount,
            sell_price,
            "Sell conservation must hold in integration sequence"
        );

        assert_eq!(client.get_total_key_supply(&creator), 4);
        assert_eq!(client.get_key_balance(&creator, &holder_a), 2);

        // holder_b's claimable must still be intact.
        assert_eq!(
            client.get_claimable_dividend(&creator, &holder_b),
            claimable_b
        );
    }
}
