# Dividend contract comparison

The workspace contains two dividend implementations with different ownership
and accounting models. They are not interchangeable.

| Contract | Source of funds | Snapshot rule | Claim accounting | Intended use |
|---|---|---|---|---|
| `dividend-contract` | Creator's internal dividend balance | Creator-key holder snapshot | Internal ledger balances | Creator revenue distribution |
| `key-dividend-contract` | SEP-41 token deposit by the declaring creator | Caller-supplied holder balances | Escrowed token transfers | Standalone token dividend |

`dividend-contract` is the canonical implementation for creator revenue because
it is integrated with the creator-keys dividend balance and fee accounting.
`key-dividend-contract` remains supported for token-funded distributions and is
not removed: deployed instances may still contain claimable balances.

Both implementations retain their existing storage layouts and error codes.
New safeguards and tests should be added to both crates when behavior is shared;
changes to one model must not silently alter the other.

## Migration and unclaimed funds

There is no automatic migration. Existing `dividend-contract` snapshots and
`key-dividend-contract` deposits remain in their original contracts until their
normal claim or expiry/reclaim paths complete. Integrators should select the
implementation matching their funding model and keep the corresponding client
bindings.
