# Holder Insurance Pool — Events

All events use `symbol_short!` topics. Events are published only on the
success path, after storage writes; failed calls emit nothing.

| Topic | Data | Emitted by |
|---|---|---|
| `("init", admin)` | `()` | `initialize` |
| `("fund", from)` | `(amount: i128, pool_balance: i128)` | `fund` |
| `("cover", holder, key_id)` | `(cover_id: u64, amount: i128, premium: i128, expiry: u32)` | `buy_cover` |
| `("trigger", key_id)` | `trigger_type: u32` | `declare_trigger` |
| `("claim", holder)` | `payout: i128` | `claim` |
| `("surplus", admin)` | `(amount: i128, pool_balance: i128)` | `withdraw_premium_surplus` |
