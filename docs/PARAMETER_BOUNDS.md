# Parameter bounds

Hard limits on admin-configurable parameters in `creator-keys` (#1406). Values come from `creator-keys/src/lib.rs`, module `bounds`. The test `the_documented_values_match_the_code` in `creator-keys/src/test_parameter_bounds.rs` fails if this table and the code disagree.

These values are proposals for maintainer review. Changing one is a policy decision.

| Parameter | Constant | Value | Unit | Setter | Error when exceeded |
|---|---|---|---|---|---|
| Protocol fee | `PROTOCOL_FEE_BPS_MAX` | 1000 | basis points (10%) | `set_protocol_fee` | `ParameterOutOfBounds` |
| Creator + protocol fee | `COMBINED_FEE_BPS_MAX` | 2000 | basis points (20%) | `set_fee_config` (and the shared validator) | `ParameterOutOfBounds` |
| Referral fee | `REFERRAL_FEE_BPS_MAX` | 1000 | basis points (10%) | `set_referral_fee_bps` | `ParameterOutOfBounds` |
| Early-exit penalty | `EARLY_EXIT_PENALTY_BPS_MAX` | 5000 | basis points (50%) | `set_early_exit_penalty` (panics) | panic `PenaltyTooHigh` |
| Creator royalty | `CREATOR_ROYALTY_BPS_MAX` | 2500 | basis points (25%) | `set_creator_royalty` | `ParameterOutOfBounds` |
| Secondary-transfer royalty | `SECONDARY_TRANSFER_ROYALTY_BPS_MAX` | 3000 | basis points (30%) | `set_secondary_transfer_royalty` | `ParameterOutOfBounds` |
| Price-impact limit | `PRICE_IMPACT_LIMIT_BPS_MAX` | 5000 | basis points (50%) | `set_max_price_impact_limit` | `ParameterOutOfBounds` |
| Poll quorum | `QUORUM_BPS_MAX` | 5000 | basis points (50%) | `set_quorum_bps` | `PollError::QuorumTooHigh` |
| Oracle staleness threshold | `ORACLE_STALENESS_SECS_MAX` | 604800 | seconds (7 days) | `set_oracle_staleness_threshold` | `ParameterOutOfBounds` |
| LP allocation | `LP_ALLOCATION_BPS_MAX` | 5000 | basis points (50%) | `set_lp_allocation_bps` | `ParameterOutOfBounds` |
| Vault tolerance | `VAULT_TOLERANCE_BPS_MAX` | 5000 | basis points (50%) | `set_vault_tolerance_bps` | `ParameterOutOfBounds` |
| Lockup duration | `LOCKUP_DURATION_SECS_MAX` | 31536000 | seconds (365 days) | `set_lockup_duration` | `ParameterOutOfBounds` |

## Notes

- Before #1406, the protocol fee cap was 10 000 basis points (100%), although the doc comment said 50%. The cap is now 1000.
- A combined fee above 2000 basis points is refused. The shared validator used to accept up to 10 000.
- `set_lockup_duration` refuses zero with `NotPositiveAmount`, as before, and refuses anything above the maximum with `ParameterOutOfBounds`.

## Not yet bounded

Other setters in `creator-keys` and in the other contract crates still lack hard bounds, or use literal limits that are not in this table. This table lists only the parameters that are bounded so far.
