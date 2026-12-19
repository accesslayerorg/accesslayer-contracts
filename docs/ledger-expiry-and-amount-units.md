# Ledger Expiry and Amount-Unit Invariants

This note records the behavior implemented in the current `creator-keys` workspace and the compatibility rules required before adding other commitment or multi-asset contracts. The workspace currently contains only the `creator-keys` contract; it does not contain signed-quote execution, presale reservations, nonce/session registries, auctions, payment-token adapters, OTC escrow, or dispute-resolution contracts. The rules below are not claims that those absent workflows are implemented.

## Ledger-based expiration

An expiry sequence `E` is an exclusive boundary: state is live only while `current_ledger < E`; it is expired at `current_ledger == E` and remains expired at later sequences. Expiration is computed from an absolute sequence, not by counting successful calls or decrementing a counter. A sequence gap therefore cannot extend a commitment or require one cleanup call per missed ledger.

### Existing behavior

- Creator whitelist windows use `registered_at + window_ledgers`. Registration rejects an addition that overflows `u32`. A zero-length window is inactive at registration. At the exact expiry ledger, the whitelist no longer restricts purchases.
- Governance polls use `current_ledger >= expires_at` for both vote rejection and the read-only `expired` flag. Poll creation rejects an expiry addition that overflows.
- Reads are observational: they do not delete, settle, or otherwise mutate expired state. In particular, an expired whitelist record is not an active restriction, but its storage record remains until persistent-storage TTL eviction. The contract is responsible for setting/extending storage TTL on its write paths; there is no permissionless application-level cleanup entrypoint in this workspace.

### Rules for future pending commitments

1. Persist one absolute expiry ledger and compare it with `>=`; do not store a mutable “ledgers remaining” counter as authority.
2. Use checked addition when creating the expiry. Reject an unrepresentable boundary instead of saturating it.
3. Keep expiration separate from cleanup. The contract that owns the record owns its TTL policy; any explicit cleanup method must be idempotent and must not erase accounting evidence needed to prove that a commitment was consumed.
4. If expiry causes a refund/release, model that as a terminal state transition performed once by the owning contract. A sequence gap must not make any prior authorization or callback repeatable.
5. Keep reads non-mutating and report the same expired result across repeated reads.

## Amount precision boundary

The current `creator-keys` arithmetic uses signed `i128` amounts in the contract's seven-decimal Stellar unit (one unit is `10^-7` XLM, i.e. one stroop). `KEY_DECIMALS` is `7`; quote, fee, treasury, and dividend arithmetic operate on these integer values. This workspace has no asset-addressed transfer or conversion path, so it does not currently normalize amounts from payment tokens or inspect asset metadata.

Any future multi-asset boundary must preserve the seven-decimal integer unit internally and must reject an asset/payment configuration whose precision cannot be represented exactly at that boundary. It must not silently round. Conversions must use checked integer arithmetic and be specified for zero, one smallest unit, maximum supported amount, and incompatible precision metadata before becoming callable. Token transfer and fee/treasury/reward paths must all use the same validated conversion result rather than re-normalizing independently.

## Terminal obligation invariant for future escrow flows

A workflow that holds funds, keys, or reservations must have one explicit pending state and mutually exclusive terminal outcomes. A terminal transition consumes the shared obligation once; repeating any terminal action fails without a second transfer, refund, release, or supply change. Authorization is checked before mutation, and a rejected external callback must roll back both the terminal state and associated accounting. These rules should be applied and tested in each owning escrow/reservation/auction/dispute contract; none of those state machines exists in this workspace today.

## Compatibility

These policies do not change existing storage keys, creator profile fields, quote units, or legacy events. New optional creator metadata uses a separate versioned key; see [creator-metadata-versioning.md](./creator-metadata-versioning.md). Any future commitment or asset schema requires its own versioned storage/API design and documented error/event behavior before deployment.
