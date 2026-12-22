# Holder Insurance Consolidation

## Decision

`holder-insurance-pool` is the canonical holder insurance contract. `key-insurance` is deprecated.

## Rationale

| Dimension | `holder-insurance-pool` (Canonical) | `key-insurance` (Deprecated) |
| --- | --- | --- |
| **Funding & Solvency** | Pool-funded (`fund`), per-key cover cap (`max_cover_ratio_bps`), 20% minimum reserve (`RESERVE_BPS = 2_000`) on `withdraw_premium_surplus` | Accounting-only (no pool balance or reserve checks) |
| **Premium Rules** | Parameterized `premium_rate_bps` (`amount * premium_rate_bps / 10_000`) | Fixed `100` bps (1%) per 30-day period |
| **Trigger Rules** | Admin `declare_trigger(key_id, trigger_type, evidence_hash)` **plus** oracle `trigger_price_drop(key_id, purchase_price, threshold_bps)` | Oracle `set_key_price` + `trigger_payout` (`current_price < purchase_price * threshold_bps / 10_000`) |
| **Payout Rules** | `claim(holder, cover_id)` pays `cover.amount.min(pool)` and decrements `Pool` and `TotalCover` | Marks `paid_out = true` and returns `coverage_amount` |
| **Workspace & Bindings** | Integrated in `Cargo.toml`, `common/src/keys.rs`, and `@accesslayer/contracts-bindings` | Standalone crate not in workspace or bindings |

## Safeguards Ported from `key-insurance`

Every safeguard from `key-insurance` is preserved in `holder-insurance-pool` (or noted below):

1. **Oracle Price-Drop Trigger**: `set_key_price`, `get_key_price`, and `trigger_price_drop` are ported to `holder-insurance-pool`, validating `price > 0` and `0 < threshold_bps < 10_000` with strict `<` boundary semantics.
2. **Checked Arithmetic**: All premium, cap, reserve, and payout calculations use `checked_mul`, `checked_add`, and `checked_sub`.
3. **Double-Claim & Expiry Protection**: `claim` rejects `AlreadyClaimed` and `sequence >= expiry` (`Expired`).
4. **Read-Only Views**: `get_cover`, `get_pool_balance`, `get_total_cover`, and `get_key_price` expose full policy and pool state.
5. **Reserve Accounting Fix (RISK-006)**: `withdraw_premium_surplus` now checks `TotalCover` across all keys rather than `KeyTotal(admin)`.
6. **Documented Differences**:
   - Cover duration in `holder-insurance-pool` is expressed in ledger sequences rather than wall-clock seconds (`COVERAGE_PERIOD_SECS`), matching Soroban's deterministic ledger model.
   - `holder-insurance-pool` allows multiple covers per `(holder, key_id)` up to `max_cover_ratio_bps` rather than a single policy per pair, because each cover has a unique `cover_id` and is bounded by pool liquidity.

## Active Policies and Pool Funds

- **Existing `holder-insurance-pool` policies and funds**: Storage keys (`Admin`, `Pool`, `NextId`, `Cover`, `KeyTotal`, `Trigger`) are unchanged, so all active covers and pool balances remain directly claimable.
- **Legacy `key-insurance` policies**: Existing `key-insurance` deployments remain readable and claimable for unexpired policies during the sunset window; new policies must be issued exclusively through `holder-insurance-pool`.
