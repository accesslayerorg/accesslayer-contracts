# Protocol Invariants

Status: pre-audit baseline maintained by the core contracts team.
Last reviewed: 2026-11-30.

This document defines the safety invariants that the contracts are expected to
hold at the end of every successful transaction. Each invariant has a stable ID,
a statement, and at least one test reference. The CI job
`node scripts/check-invariants.mjs` parses every ID from this file, scans the
test suite for a reference, and fails if any ID is untested.

## ID scheme

| Prefix     | Category                                        |
| ---------- | ----------------------------------------------- |
| `INV-SUP`  | Supply and key conservation                     |
| `INV-RES`  | Reserves, solvency, and reward pools            |
| `INV-ESC`  | Escrows, auctions, and vesting locks            |
| `INV-FEE`  | Fee configuration, collection, and distribution |
| `INV-AUTH` | Authorization and replay protection             |

IDs are never reused. If an invariant is retired, keep its row, mark it retired,
and remove it only after the replacement invariant has test coverage.

## Supply invariants

| ID          | Invariant                                                                                                                                               | Contract       | Test file                                                       | Test name                                                         |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------- | --------------------------------------------------------------- | ----------------------------------------------------------------- |
| INV-SUP-001 | For every creator, the stored total key supply equals the sum of the liquid key balances of all holders of that creator.                                | `creator-keys` | `creator-keys/tests/supply_invariants.rs`                       | `test_supply_three_buyers_sum_equals_total`                       |
| INV-SUP-002 | A peer-to-peer key transfer moves keys between holders without changing the creator's total supply or the bonding-curve quote at the same supply level. | `creator-keys` | `creator-keys/tests/peer_to_peer_transfer_supply_regression.rs` | `test_transfer_keys_keeps_supply_and_same_level_quotes_unchanged` |
| INV-SUP-003 | A buy that would push supply above the creator's configured maximum supply cap is rejected; a configured cap of zero means unlimited supply.            | `creator-keys` | `creator-keys/tests/supply_cap_enforcement.rs`                  | `test_buy_blocked_when_post_trade_supply_would_exceed_cap`        |
| INV-SUP-004 | Every successful sell decrements supply by exactly one key, and no sell can reduce supply below zero or underflow.                                      | `creator-keys` | `creator-keys/tests/sell_updates_total_supply.rs`               | `test_selling_past_zero_supply_is_rejected_and_never_underflows`  |
| INV-SUP-005 | A rage-quit reduces the holder's liquid balance and creator supply by exactly the burned amount.                                                        | `creator-keys` | `creator-keys/tests/protocol_governance.rs`                      | `ragequit_enforces_snapshot_eligibility_pro_rata_payout_cap_and_window` |

## Reserve invariants

| ID          | Invariant                                                                                                                                              | Contract               | Test file                          | Test name                                                     |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------- | ---------------------------------- | ------------------------------------------------------------- |
| INV-RES-001 | The stored `TotalReserve` equals the sum of all per-key reserve balances after any sequence of accruals and deployments.                               | `reserve-contract`     | `reserve-contract/src/test.rs`     | `invariant_res_001_total_reserves_match_sum_of_key_reserves`  |
| INV-RES-002 | `deploy_reserve` can move at most 50 percent of the key's current reserve and never more than the reserve balance.                                     | `reserve-contract`     | `reserve-contract/src/test.rs`     | `deployment_is_limited_to_half_of_the_current_reserve`        |
| INV-RES-003 | `is_solvent` is true exactly when the non-negative liabilities are less than or equal to total reserves; negative liabilities always report insolvent. | `reserve-contract`     | `reserve-contract/src/test.rs`     | `invariant_res_003_solvency_matches_reserves_and_liabilities` |
| INV-RES-004 | The sum of pro-rata reward shares for an epoch never exceeds the funded amount of that epoch's pool.                                                   | `key-staking-contract` | `key-staking-contract/src/test.rs` | `rewards_are_split_pro_rata_to_stake_weight_within_epoch`     |
| INV-RES-005 | Rage-quit payouts reduce the key reserve by the exact pro-rata amount and cumulative exits stay within the proposal's snapshot-supply cap.              | `creator-keys`         | `creator-keys/tests/protocol_governance.rs` | `ragequit_enforces_snapshot_eligibility_pro_rata_payout_cap_and_window` |

## Escrow invariants

| ID          | Invariant                                                                                                                                                                                                             | Contract           | Test file                      | Test name                                                                         |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------ | ------------------------------ | --------------------------------------------------------------------------------- |
| INV-ESC-001 | Before settlement, a bidder's stored escrow balance equals the cumulative amount of that bidder's bids in the auction.                                                                                                | `launch-auction`   | `launch-auction/src/test.rs`   | `invariant_esc_001_escrow_accumulates_across_multiple_bids`                       |
| INV-ESC-002 | Settlement allocates at most the auction's configured supply of keys, even when the number of qualifying bids is larger.                                                                                              | `launch-auction`   | `launch-auction/src/test.rs`   | `test_undersubscribed_auction_allocates_to_all_bidders`                           |
| INV-ESC-003 | Settlement releases every escrow entry: losing bids receive a full refund and winning bids release any excess over the clearing price, leaving zero locked escrow.                                                    | `launch-auction`   | `launch-auction/src/test.rs`   | `test_settle_auction_allocates_from_highest_bid_downward_and_refunds_losing_bids` |
| INV-ESC-004 | An auction cannot settle before its end time and cannot settle twice.                                                                                                                                                 | `launch-auction`   | `launch-auction/src/test.rs`   | `test_cannot_settle_before_close_or_double_settle`                                |
| INV-ESC-005 | A vesting schedule's cumulative claimed amount never exceeds its total amount; claimable equals unlocked minus claimed; at the end of the schedule the full amount is claimable and claimable is zero after claiming. | `vesting-contract` | `vesting-contract/src/test.rs` | `test_linear_release_and_partial_claims`                                          |
| INV-ESC-006 | Before the cliff timestamp, a vesting schedule has zero claimable amount and any claim attempt is rejected.                                                                                                           | `vesting-contract` | `vesting-contract/src/test.rs` | `test_claim_vested_blocked_before_cliff`                                          |

## Fee invariants

| ID | Invariant | Contract | Test file | Test name |
| --- | --- | --- | --- | --- |
| INV-FEE-001 | A fee split is accepted only when each component is at most 10,000 bps and the three components sum to exactly 10,000 bps. | `protocol-fee-contract` | `protocol-fee-contract/src/lib.rs` | `rejects_invalid_split_and_untrusted_collector` |
| INV-FEE-002 | For every collected fee amount, the sum of the treasury, LP, and staking credits equals the collected amount exactly; the staking credit absorbs integer-division remainder. | `protocol-fee-contract` | `protocol-fee-contract/src/lib.rs` | `collects_default_split_and_withdraws_to_destinations` |
| INV-FEE-003 | Only the configured swap contract can collect fees, and withdrawal is allowed only for the configured treasury, LP, or staking destination. | `protocol-fee-contract` | `protocol-fee-contract/src/lib.rs` | `invariant_fee_003_withdraw_rejects_unconfigured_destination` |
| INV-FEE-004 | When creator and protocol fee bps sum to 10,000, the creator fee plus protocol fee equals the fee base exactly, with integer-division remainder assigned to the creator. | `creator-keys` | `creator-keys/tests/fee_rounding_invariants.rs` | `fee_split_invariant_holds_across_typical_amounts` |
| INV-FEE-005 | A treasury distribution whose total exceeds the current treasury balance is rejected, so the recorded balance can never go negative. | `treasury-contract` | `treasury-contract/src/test.rs` | `test_distribute_insufficient_balance` |
| INV-FEE-006 | A distribution is bounded by `balance - total_liabilities`, so funds reserved for creators, holders, claimants, or refunds cannot be spent. | `treasury-contract` | `treasury-contract/src/test.rs` | `invariant_fee_006_liabilities_reduce_spendable_and_bound_distribution` |
| ID          | Invariant                                                                                                                                                                    | Contract                | Test file                                       | Test name                                                     |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------- | ----------------------------------------------- | ------------------------------------------------------------- |
| INV-FEE-001 | A fee split is accepted only when each component is at most 10,000 bps and the three components sum to exactly 10,000 bps.                                                   | `protocol-fee-contract` | `protocol-fee-contract/src/lib.rs`              | `rejects_invalid_split_and_untrusted_collector`               |
| INV-FEE-002 | For every collected fee amount, the sum of the treasury, LP, and staking credits equals the collected amount exactly; the staking credit absorbs integer-division remainder. | `protocol-fee-contract` | `protocol-fee-contract/src/lib.rs`              | `collects_default_split_and_withdraws_to_destinations`        |
| INV-FEE-003 | Only the configured swap contract can collect fees, and withdrawal is allowed only for the configured treasury, LP, or staking destination.                                  | `protocol-fee-contract` | `protocol-fee-contract/src/lib.rs`              | `invariant_fee_003_withdraw_rejects_unconfigured_destination` |
| INV-FEE-004 | When creator and protocol fee bps sum to 10,000, the creator fee plus protocol fee equals the fee base exactly, with integer-division remainder assigned to the creator.     | `creator-keys`          | `creator-keys/tests/fee_rounding_invariants.rs` | `fee_split_invariant_holds_across_typical_amounts`            |
| INV-FEE-005 | A treasury distribution whose total exceeds the current treasury balance is rejected, so the recorded balance can never go negative.                                         | `treasury-contract`     | `treasury-contract/src/test.rs`                 | `test_distribute_insufficient_balance`                        |

## Authorization invariants

| ID           | Invariant                                                                                                                                 | Contract               | Test file                          | Test name                                                       |
| ------------ | ----------------------------------------------------------------------------------------------------------------------------------------- | ---------------------- | ---------------------------------- | --------------------------------------------------------------- |
| INV-AUTH-001 | Only an account that holds the `Admin` role can grant or revoke any access-control role.                                                  | `access-control`       | `access-control/src/lib.rs`        | `non_admin_cannot_change_roles`                                 |
| INV-AUTH-002 | Treasury distribution requires the stored admin's authorization.                                                                          | `treasury-contract`    | `treasury-contract/src/test.rs`    | `invariant_auth_002_distribution_requires_admin_authorization`  |
| INV-AUTH-003 | Reserve deployment requires the stored admin's authorization.                                                                             | `reserve-contract`     | `reserve-contract/src/test.rs`     | `deployment_requires_admin_authorization`                       |
| INV-AUTH-004 | Creating a vesting schedule requires the admin, and claiming vested tokens requires the beneficiary's authorization.                      | `vesting-contract`     | `vesting-contract/src/test.rs`     | `invariant_auth_004_create_and_claim_require_authorized_caller` |
| INV-AUTH-005 | A nonce can be consumed at most once; a second consumption of the same nonce is rejected and leaves state unchanged.                      | `nonce-registry`       | `nonce-registry/src/test.rs`       | `consuming_a_nonce_twice_reverts_with_nonce_already_used`       |
| INV-AUTH-006 | Funding a staking epoch requires authorization from the configured treasury contract; unauthenticated and unrelated callers are rejected. | `key-staking-contract` | `key-staking-contract/src/test.rs` | `fund_epoch_requires_the_treasury_contract_auth`                |

## Deposit and withdrawal solvency invariants

| ID          | Invariant                                                                                                                                                                                                  | Contract               | Test file                          | Test name                                                    |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------- | ---------------------------------- | ------------------------------------------------------------ |
| INV-DEP-001 | `withdraw_proceeds` transfers at most `sale.proceeds` and never touches the aggregate outstanding-deposit liability; after withdrawal `sale.proceeds` is zero and all locked buyer deposits remain intact. | `presale-reservations` | `presale-reservations/src/test.rs` | `test_withdraw_proceeds_cannot_consume_outstanding_deposits` |
| INV-DEP-002 | For every `presale-reservations` sale, the contract's payment-token balance is always ≥ the sum of all active reservation deposits (the outstanding-deposit liability).                                    | `presale-reservations` | `presale-reservations/src/test.rs` | `test_contract_balance_covers_outstanding_deposits`          |
| INV-DEP-003 | Settlement of a launch auction leaves every escrow entry at zero; the winning count never exceeds the auction supply.                                                                                      | `launch-auction`       | `launch-auction/src/test.rs`       | `test_settle_escrow_zero_after_settlement`                   |

## Capacity-fairness invariants

| ID          | Invariant                                                                                                                                                                                                                                  | Contract               | Test file                          | Test name                                              |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------- | ---------------------------------- | ------------------------------------------------------ |
| INV-CAP-001 | When two or more bidders submit equal amounts that straddle the auction's supply boundary, the tie is broken deterministically by `Address` byte-order, so the settlement outcome is identical regardless of the order bids were inserted. | `launch-auction`       | `launch-auction/src/test.rs`       | `test_equal_bid_tie_break_is_deterministic_by_address` |
| INV-CAP-002 | A reservation request that would push `total_reserved` above `max_reservations` is always rejected with `CapacityExceeded`, even under concurrent reordering. The count never goes negative on cancellation.                               | `presale-reservations` | `presale-reservations/src/test.rs` | `test_capacity_boundary_reorder_determinism`           |

## TWAP-window invariants

| ID          | Invariant                                                                                                                                                                                        | Contract               | Test file                          | Test name                                              |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------- | ---------------------------------- | ------------------------------------------------------ |
| INV-TWP-001 | `get_twap` rejects any window outside the half-open range `[min_window_seconds, max_window_seconds]` with `UnsupportedWindow`.                                                                   | `twap-oracle-contract` | `twap-oracle-contract/src/test.rs` | `test_window_bounds_enforced`                          |
| INV-TWP-002 | `get_twap` rejects a request whose oldest retained observation does not fully cover the requested window, returning `TWAPInvalid`.                                                               | `twap-oracle-contract` | `twap-oracle-contract/src/test.rs` | `test_insufficient_history_coverage_rejected`          |
| INV-TWP-003 | A TWAP calculation over a window that contains a ledger gap produces the same result regardless of whether observations were recorded continuously or sparsely, as long as prices are identical. | `twap-oracle-contract` | `twap-oracle-contract/src/test.rs` | `test_sparse_observations_equal_dense_for_same_prices` |

## Slippage-consistency invariants

| ID          | Invariant                                                                                                                                                                                         | Contract               | Test file                         | Test name                                         |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------- | --------------------------------- | ------------------------------------------------- |
| INV-SLP-001 | `get_batch_quote` and `batch_swap` use identical arithmetic to compute `price_impact_bps`; the quote view and execution path always agree on the impact value.                                    | `batch-trade-contract` | `batch-trade-contract/src/lib.rs` | `quote_and_swap_agree_on_impact`                  |
| INV-SLP-002 | `batch_swap` accepts an item whose `price_impact_bps` equals `max_slippage_bps` (boundary is inclusive) and rejects one whose impact strictly exceeds it.                                         | `batch-trade-contract` | `batch-trade-contract/src/lib.rs` | `slippage_boundary_inclusive_acceptance`          |
| INV-SLP-003 | `get_multi_buy_budget` and the total cost enforced during `multi_buy` execution use identical per-leg arithmetic (`amount × max_price`); no leg can execute at a cost above its declared ceiling. | `creator-keys`         | `creator-keys/tests/multi_buy.rs` | `test_multi_buy_budget_matches_execution_ceiling` |

## Invariant-to-test enforcement

The script `scripts/check-invariants.mjs`:

1. Reads `docs/invariants.md` and extracts every distinct ID.
2. Scans every Rust source and test file that contains a test attribute.
3. Normalizes both sides so a reference may use hyphens or underscores, and
   checks for a match.
4. Exits non-zero and prints the unreferenced IDs when any invariant has no
   referencing test.

CI runs the script after the test job. A change that adds an invariant without a
referencing test therefore fails the build.

## Adding or changing an invariant

1. Add or update the row in this document with a new, never-reused ID.
2. Add the ID to a test file, either in a comment directly above the test that
   proves the invariant or in the test name.
3. Run `node scripts/check-invariants.mjs` locally.
4. Update `docs/threat-model.md` if the invariant reflects a new or changed trust
   assumption.
