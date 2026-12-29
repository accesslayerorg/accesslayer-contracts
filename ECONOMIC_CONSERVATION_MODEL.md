# Economic Conservation Model

> Reference document for the accounting-invariant tests in
> `creator-keys/src/test_accounting_conservation.rs`.
> No production code is changed by this document.

---

## 1. Overview

The `creator-keys` contract routes every stroop of a trade payment through a
chain of fee accumulators before the net proceeds reach the seller (or the
buyer's new key balance is credited).  Value is never created or destroyed; it
is split and routed.  The tests in `test_accounting_conservation.rs` verify that
conservation holds after every representative operation and that failed
operations leave all accumulators unchanged.

The two independent fee systems that stack on each trade are:

| System | Storage key | Set by | Purpose |
|--------|-------------|--------|---------|
| **Protocol trade fee** | `PROTOCOL_FEE_BPS` + `TREASURY_ADDRESS` | `set_protocol_fee` | Flat deduction off the raw curve price; goes to `TreasuryBalance` and the staking rewards pool. |
| **Creator/protocol split** (`FeeConfig`) | `FeeConfig { creator_bps, protocol_bps }` | `set_fee_config` | Splits the net-of-trade-fee price between the creator fee accumulator and the protocol fee recipient. |

---

## 2. Conservation Equations

### 2.1 Buy (`buy_key`)

Let:

- `P`  = `compute_bonding_curve_price(supply_before)`  — the curve price at the
  current supply step.
- `T`  = `floor(P * trade_fee_bps / 10_000)` — protocol trade fee.
- `N`  = `P − T` — net amount fed into the `FeeConfig` split.
- `F_p` = `floor(N * protocol_bps / 10_000)` — protocol-fee share.
- `F_c` = `N − F_p` — creator-fee share (remainder, so `F_c + F_p = N` exactly when
  `creator_bps + protocol_bps = 10_000`).

After a successful buy the following must hold exactly (no rounding dust when
`creator_bps + protocol_bps = 10_000`):

```
P == T + N
N == F_c + F_p
P == T + F_c + F_p
buyer_payment >= P          (enforced by the contract; no change required)
supply_after  == supply_before + 1
holder_balance_after == holder_balance_before + 1
```

Accumulator deltas (all additive; no value leaves):

```
TreasuryBalance            += T + F_p          (or T + F_p/2 with referrer)
ProtocolFeeRecipientBalance+= T + F_p          (mirrors TreasuryBalance)
CreatorFeeBalance[creator] += F_c
StakingRewardsPool[creator]+= floor(T * 10%) + floor(F_p * 10%)
ReferralEarnings[referrer] += F_p / 2          (only when referrer present; floor)
```

### 2.2 Sell (`sell_key`)

Let `S = supply_before`, `P_sell = compute_bonding_curve_price(S − 1)`.

```
proceeds  = P_sell − T_sell − F_c_sell − F_p_sell
T_sell    = floor(P_sell * trade_fee_bps / 10_000)
N_sell    = P_sell − T_sell
F_p_sell  = floor(N_sell * protocol_bps / 10_000)
F_c_sell  = N_sell − F_p_sell

P_sell == T_sell + F_c_sell + F_p_sell + proceeds   (exactly, no dust when bps sum to 10_000)
supply_after  == supply_before − 1
holder_balance_after == holder_balance_before − 1
```

### 2.3 `distribute_dividend`

Let `A` = gross amount, `S` = current supply, `F_p_d` = protocol fee.

```
net_amount     = A − F_p_d                    (compute_fee_split remainder)
per_key_net    = floor(net_amount / S)         -- integer floor
accumulator'   = accumulator + per_key_net

dust_lost_per_call = net_amount mod S          -- intentionally lost in v1

INVARIANT: sum_over_all_holders(claimable_dividend) <= net_amount
           (equality only when supply evenly divides net_amount)
```

**Intentional deviation**: floor-division dust from `distribute_dividend` is
lost permanently.  This is documented as v1 behaviour.  Tests assert the exact
claimable amounts match floor-division expectations and that the total claimed
never exceeds the distributed net.

### 2.4 `claim_dividend`

```
claimed    = pending + balance * (accumulator − checkpoint)
pending'   = 0
checkpoint'= accumulator

No value is created.  Claiming resets the pending bucket to zero and aligns
the checkpoint so future distributions start from the current accumulator.
```

### 2.5 `distribute_protocol_revenue`

Let `TB` = `TreasuryBalance`, `W_i` = `staked_i * current_price`,
`TW` = `sum(W_i)`.

```
payout_i   = floor(TB * W_i / TW)
TB'        = TB − sum(payout_i)       -- dust stays in treasury

INVARIANT: TB' >= 0
           sum(payout_i) <= TB
           HolderDividendPending[i]' = HolderDividendPending[i] + payout_i
```

**Intentional deviation**: floor-division dust from `distribute_protocol_revenue`
remains in the treasury.  Tests assert `TB' == TB − sum(payouts)`.

### 2.6 Staking pool

```
Per buy/sell:
  StakingRewardsPool += floor(trade_fee * 10%) + floor(protocol_fee * 10%)

early_unstake:
  reward_share = floor(amount * pool / total_staked)
  penalty      = floor(reward_share * 20%)
  pool'        = pool − reward_share + penalty
  total_staked'= total_staked − amount

claim_stake_reward (matured):
  reward       = floor(amount * pool / total_staked)
  pool'        = pool − reward
  total_staked'= total_staked − amount

INVARIANT: pool' >= 0 after any operation
```

---

## 3. Rounding Policy

All arithmetic uses **integer floor division** (Rust's default truncating `/`).
No ceiling, no banker's rounding.  Dust from floor division is handled per
operation as follows:

| Operation | Where dust goes |
|-----------|-----------------|
| `buy` / `sell` FeeConfig split | Creator fee (remainder after floor) |
| `distribute_dividend` per-key net | Lost permanently (v1) |
| `distribute_protocol_revenue` per-holder | Remains in `TreasuryBalance` |
| `early_unstake` penalty | Retained in staking pool |
| `claim_stake_reward` reward | Remains in staking pool |

---

## 4. Failed-Operation Atomicity

A failed operation (wrong slippage, insufficient balance, flash-loan guard,
paused contract) must leave **all** of the following unchanged:

- `TreasuryBalance`
- `ProtocolFeeRecipientBalance` (tracked via `get_protocol_recipient_balance`)
- `CreatorFeeBalance[creator]`
- `StakingRewardsPool[creator]`
- `get_total_key_supply`
- `get_key_balance(creator, holder)`

Tests assert each accumulator before and after every expected-failure call.

---

## 5. Intentional Per-Contract Invariant Differences

| Invariant | `creator-keys` behaviour |
|-----------|--------------------------|
| Dividend dust | Lost on each `distribute_dividend` call (floor of `net / supply`). |
| Treasury dust | Retained in `TreasuryBalance` after `distribute_protocol_revenue`. |
| Staking penalty | Retained in pool for remaining stakers (not burned). |
| Creator-fee remainder | Assigned to creator (not lost) when `creator_bps + protocol_bps == 10_000`. |
