# Fee Split Assumptions

This document describes the assumptions, behavior, and integration points for creator and protocol fee split logic in Access Layer contracts.

For cross-path conservation equations and the distinction between recorded
accounting and token settlement, see
[accounting-conservation-model.md](./accounting-conservation-model.md).

## Fee Representation

- **Basis points (bps)**: Fee shares are expressed in basis points, where 10,000 = 100%.
- **Validation**: The current `set_fee_config` path accepts a non-zero sum up to 10,000 bps; it does not require the two shares to total exactly 10,000.
- **Protocol cap**: The current implementation permits `protocol_bps` up to 10,000 (100%). `ContractError::ProtocolFeeExceedsCap` is returned above that value. This reflects the shipped implementation; the older 5,000-bps comment is stale and must not be used by clients.
- **Example**: 9,000 creator_bps + 1,000 protocol_bps = 90% creator, 10% protocol.

## Rounding and Remainder Handling

- **Protocol amount**: Computed as `floor(total * protocol_bps / 10000)`.
- **Creator amount**: When the configured shares sum to 10,000, it is `total - protocol_amount`, so the integer-division remainder goes to the creator. When the sum is below 10,000, it is independently floored as `floor(total * creator_bps / 10000)`.
- **Unallocated remainder**: For a configured sum below 10,000, `total - creator_amount - protocol_amount` is not credited by this helper. Conservation tests must include this unallocated amount rather than assume it is a recipient credit.
- **Zero and negative**: For `total <= 0`, returns `(0, 0)`.

### Examples

| total | creator_bps | protocol_bps | creator | protocol |
|-------|-------------|--------------|---------|----------|
| 1000  | 9000        | 1000         | 900     | 100      |
| 1000  | 10000       | 0            | 1000    | 0        |
| 1000  | 0           | 10000        | 0       | 1000     |
| 999   | 9000        | 1000         | 900     | 99       |
| 0     | 9000        | 1000         | 0       | 0        |
| 1     | 9000        | 1000         | 1       | 0        |

## Overflow and Precision Limits

- **Amount type**: `i128` (Soroban token amounts).
- **Overflow**: `total * protocol_bps` must fit in `i128`. For typical 7-decimal tokens, this is safe for amounts up to approximately 10^20 smallest units.
- **Dust**: Amounts of 1 or 2 units may round protocol share to 0; creator receives the full amount.

## Storage and Configuration

- **DataKey**: `FeeConfig` stores a global `FeeConfig` struct with `creator_bps` and `protocol_bps`.
- **Initialization**: Fee config must be set explicitly via `set_fee_config` before `compute_fees_for_payment` can be used.
- **Admin**: `set_fee_config` requires authorization of the `admin` address. Admin key management is out of scope for this module.

## Contract Interface

| Function | Purpose |
|----------|---------|
| `set_fee_config(env, admin, creator_bps, protocol_bps)` | Set fee split; requires admin auth. |
| `get_fee_config(env)` | Read current fee config. |
| `compute_fees_for_payment(env, total)` | Compute `(creator_amount, protocol_amount)` from stored config. |

## Integration boundary

The contract currently records fee/accounting amounts and does not transfer tokens to external addresses. Quotes/payment arguments are not observable token balance deltas. A future token-settlement integration must be specified and tested separately.

The fee split logic can be used by payment handlers as follows:

1. Receive total payment amount (e.g., from bonding-curve buy).
2. Call `compute_fees_for_payment(env, total)` to get `(creator_amount, protocol_amount)`.
3. Record `creator_amount` and `protocol_amount` according to the particular caller's storage and liability policy.
4. If token transfers are later introduced, execute transfers and liability updates atomically and add a failed-transfer rollback test.

## Client and Server Implications

### Events

When buy/sell flows emit events, include `(creator_amount, protocol_amount)` in the payload so indexers and UIs can display the fee breakdown without recomputing. The payment handler (future work) should emit these values.

### Quote Flow

Clients can call `get_fee_config` and `compute_fees_for_payment` (or a view that wraps them) to show users a fee preview before they sign a transaction.

### Indexing

Server/indexer can rely on fee breakdown in events for analytics and display. No additional off-chain computation is required for fee display.
