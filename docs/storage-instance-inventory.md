# Instance storage inventory

Tracks every `storage().instance().set(...)` call in non-test code and how
each key is classified. Instance storage is loaded on every invocation and
shares one size-limited ledger entry, so only bounded values belong there.

Classification:

- **Bounded config**: a fixed number of values, set by admin or at init
  (admin address, mode flags, weights, split configs, counters).
- **Growing data**: one entry per user, per record, per proposal, per epoch
  or per swap. Must move to `persistent()` (or `temporary()` for short-lived
  data) with TTL extension.
- **Needs review**: the key's type was not read in this pass.

## Growing data (to move to persistent)

| Contract | File:line | Key | Why it grows |
| --- | --- | --- | --- |
| access-control | `src/lib.rs:76` | role grant per account | one entry per granted account |
| creator-keys | `src/acl_dividend_twap_gov.rs:65,91` | per-entry ACL record | one per address entry |
| creator-keys | `src/acl_dividend_twap_gov.rs:266` | `holder_key` balance | one per holder |
| creator-keys | `src/acl_dividend_twap_gov.rs:276,280,302,319,329` | epoch, distribution snapshot, history | one per epoch / distribution |
| creator-keys | `src/acl_dividend_twap_gov.rs:421` | `claimed_key` | one per claimant |
| creator-keys | `src/acl_dividend_twap_gov.rs:609` | TWAP observations | one per observation window |
| creator-keys | `src/acl_dividend_twap_gov.rs:851,907,908,952,962` | proposal id counter, proposal record, voter flag | one per proposal / voter |
| creator-keys | `src/acl_limits_merge_sunset.rs:247,248,338,526,541,568,591,626` | proposal and status records | one per proposal |
| creator-keys | `src/basket_tokens.rs:115,159` | `units_key` holdings | one per holder per basket |
| creator-keys | `src/curve_subscriptions_swaps.rs:117,154` | migration proposal, subscription | one per subscriber / proposal |
| creator-keys | `src/p2p_swap_dividend_stream_oracle.rs:96,309` | swap / stream ids (counter) | counter bounded; swap records grow |
| creator-keys | `src/price_impact_dividends_royalty.rs:131,235,311` | pool records per creator | one per creator |
| creator-keys | `src/ratings_royalties_dividends.rs:112,113,146,224` | summary, per-rater score, pool | one per rater / creator |
| creator-keys | `src/vested_airdrop.rs:134,230` | per-claimant airdrop progress | one per claimant |
| creator-keys | `src/lib.rs:14745` | `discount_wallet_key` trader | one per wallet |
| creator-keys-factory | `src/lib.rs:142,226,277` | registry of deployed keys | one per deployed key |
| fee-discount-contract | `src/lib.rs:66` | tiers | bounded (kept as config) |
| keeper-registry | `src/lib.rs:185,251,315` | keeper list | one per keeper (review bound) |
| referral-contract | `src/lib.rs:328` | `period_key` payable | one per referrer per period |
| vesting-contract | `src/lib.rs:206` | vest schedule | one per vest |
| treasury-diversification | `src/lib.rs:151,165,175` | targets, routes, caps | bounded per asset (review) |

## Bounded config (stays in instance)

| Contract | File:line | Key |
| --- | --- | --- |
| access-control, badge, circuit-breaker, creator-penalty, fee-discount, holder-insurance-pool, holder-rewards, key-discovery-registry, key-health-score, leaderboard, multisig-admin, personhood-hook, protocol-fee, rating, referral (admin/init), reserve, safe-mode, seasonal-rewards, social-metadata, sponsored-transactions, storage-cleanup (admin), timelock, treasury, vesting (admin) | various | `Admin`, `Initialised`, `Mode`, `Split`, `Treasury`, `LpPool`, `Weights`, `Signers`, `MinDelay`, `Governor`, `Keeper`, `SwapsPaused`, `Liabilities` |
| creator-keys | `src/lib.rs:21638` | `OracleSet` config |
| creator-keys | `src/p2p_swap_dividend_stream_oracle.rs:286,287,524` | stream admin / token / oracle admin |
| treasury-contract | `src/lib.rs:43,79` | `Balance` (single counter) |
| storage-cleanup | `src/lib.rs:79` | `CleanupFund` (single counter) |
| reserve-contract | `src/lib.rs:59,91` | `TotalReserve` (single counter) |
| timelock | `src/lib.rs:63,76` | `NextActionId` counter, `MinDelay` |

## Needs review

- `badge-contract`, `bounty-board` (`NextBountyId` counter is bounded; bounty records are not in instance and need checking)
- `examples/consumer-contract` (sample code; confirm key types)
- `creator-keys/src/acl_dividend_twap_gov.rs` `GovDataKey` / `AclDataKey` (confirm which keys are per-address)

## Status

Migrated to persistent via `creator-keys/src/growing_storage.rs` (`env.growing()`):

- `access-control` role grants (own helper, see `access-control/src/lib.rs`)
- `creator-keys`: ACL and address list, dividend epochs/snapshots/claims/history, TWAP observations, governance proposals and votes (`acl_dividend_twap_gov.rs`); all per-key and per-proposal records in `acl_limits_merge_sunset.rs`; basket units and basket records (`basket_tokens.rs`); joint key records and proposals (`joint_keys.rs`); p2p swap and stream records and counters (`p2p_swap_dividend_stream_oracle.rs`); price-impact and ratings pool, claim and per-creator records; curve migration and subscription records; vested airdrop entries and counters; per-wallet discount and key-receiver records in `lib.rs`.

Kept in instance (bounded configuration or singletons): admin addresses, `TwapConfig`, `MinHoldingThreshold`, `VolumeFeeConfig`, `PaymentAsset` config, `OracleSet`, p2p `StreamKey::Token` and `OracleKey::Config`, the active discount wallet singleton and the key-receiver callback flag, and all of `proxy.rs`.

Read compatibility: `env.growing()` reads persistent first and falls back to a legacy instance entry, and writes remove that legacy copy.

Not yet done: tests for the helper and migrated modules (including a many-users size test), and any compile or test run. Nothing has been built.
