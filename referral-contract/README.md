# Referral Contract — Events

Topics start with a `symbol_short!` name (constants exported from the crate);
data is a `#[contracttype]` struct unless noted. Events are published only on
the success path, after storage writes; failed calls emit nothing.

| Topic | Data | Emitted by |
|---|---|---|
| `("init",)` | `()` | `init` (also via `init_with_admin`) |
| `("init_adm", admin)` | `()` | `init_with_admin` |
| `("admin", new_admin)` | `previous_admin: Option<Address>` | `set_admin` |
| `("ref_reg", wallet, referrer)` | `ReferralRegistered { wallet, referrer }` | `register_referral` (and `register_referrer` wrapper, once) |
| `("first_tr", wallet)` | `()` | `record_first_trade` (only when it returns `true`) |
| `("tier_cfg", admin)` | `ReferralTierConfigured { tier, threshold, reward_rate_bps }` | `set_tier_config` |
| `("trade", referrer)` | `ReferralTradeRecorded { referrer, trade_volume, volume, tier }` | `record_trade` / `record_trade_volume` |
| `("vol_adj", referrer)` | `ReferralVolumeAdjusted { referrer, delta, volume }` | `adjust_volume` |
| `("tier_upg", referrer)` | `ReferralTierUpgraded { referrer, old_tier, new_tier, volume, reward_rate_bps }` | tier upgrade inside `record_trade` / `adjust_volume` |
| `("ref_rwd", referrer)` | `ReferralRewardAccrued { referrer, amount, tier, reward_rate_bps }` | `accrue_reward`, `distribute_referral` (per level) |
| `("ref_dist", referrer, level)` | `ReferralRewardDistributed { tier, referrer, amount }` | `on_swap_fee` (per level) |
| `("ref_clm", referrer)` | `ReferralRewardsClaimed { referrer, amount }` | `claim_referral_rewards`, `claim_referral` |
| `("sweep", admin)` | `swept: i128` (currently always `0`; sweep-all is unimplemented) | `sweep_expired` |

`accrue_referral_reward` delegates to `record_trade` + `accrue_reward`, so it
emits the `trade` (and possibly `tier_upg`) and `ref_rwd` events from those.
