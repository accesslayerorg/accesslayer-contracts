# Bounded oracle failover (#1394)

`creator-keys`' `OracleGuardContract` now keeps a per-asset committed source
instead of re-deciding on every read. This prevents rapid oscillation when the
primary feed alternates between stale and fresh.

## Rule

- **Units**: ages, cooldowns, and hysteresis are **ledgers** (not seconds).
  Prices are `i128` in the feed's own units; deviation is basis points.
  `env.ledger().sequence()` is the only clock — no wall-clock time is used.
- **Healthy states**: a feed is fresh when `age <= max_age_ledgers`, where
  `age = sequence - price.ledger` (saturating).
- **Committed source**: stored per asset with the ledger of its last switch.
  The first read commits `Primary` with `switched_at_ledger = 0`.
- **Primary -> Fallback**: allowed only when the primary is older than
  `max_age_ledgers + hysteresis_ledgers`, the fallback is fresh, and
  `sequence - switched_at_ledger >= switch_cooldown_ledgers`.
- **Fallback -> Primary**: allowed only when the primary is at most
  `max_age_ledgers - hysteresis_ledgers` old (saturating), the fallback exists,
  and the cooldown has elapsed. Deviation is still checked whenever both feeds
  are fresh.
- **Inside the window**: no switch is committed. If the committed source is
  still fresh, its price is returned unchanged; if it is stale, the call fails
  with `OracleTransitionBlocked` rather than serving stale data or switching.
- **Both feeds stale**: `StalePrice`. **Both fresh but divergent by more than
  `max_deviation_bps`**: `PriceDeviation`.

Events: `oracle_fallback_used` on a switch to fallback, `oracle_primary_resumed`
on a switch back to primary. Both carry `(price, primary_age, used_age)`.

## Defaults and configuration

`FailoverPolicy` defaults to `switch_cooldown_ledgers = 5` and
`hysteresis_ledgers = 2`. The admin can update it with `set_failover_policy`;
`get_failover_policy` and `get_source_state` are read-only. `oracle_status`
reports the source that `get_price` would use under the committed state, but
never writes state. `get_price` is a real contract invocation: its state change
persists only when the invocation is actually submitted (simulations do not
commit it).

## Storage compatibility

`OracleConfig` is unchanged. The policy is stored under a new
`OracleKey::FailoverPolicy` instance key and per-asset state under
`OracleKey::SourceState(asset)` persistent keys, so already-deployed config
values still deserialize. Missing keys fall back to the defaults above.

## Tests

`creator-keys/src/test_issue_1394.rs` covers stale-to-fresh transitions,
conflicting sources, hysteresis boundaries, cooldown re-entry, blocked
switches with a stale committed source, and admin-only configuration using
ledger advancement only.
