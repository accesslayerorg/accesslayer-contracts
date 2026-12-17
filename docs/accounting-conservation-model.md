# Trading and distribution accounting model (v1)

## Scope and settlement boundary

The contracts in this workspace keep accounting values in Soroban storage; current buy/sell, treasury, dividend, staking, vault, and reward-claim entrypoints do not call an external token contract. A quote/payment argument is therefore an accounting input, not an observed token debit, and a returned claim is not an observed token credit. Tests must not describe either as an on-chain token transfer. External-token settlement and its failed-transfer rollback behavior are not implemented here.

## Equations under test

For a buy quote, the current quote decomposition is:

$$
Q_{buy} = P + F_{creator} + F_{protocol}
$$

where $P$ is the quoted curve price and each fee is computed by its owning path. Fee-split helpers use integer floor division for the protocol share and assign the split remainder to the creator side:

$$
F_{protocol} = \left\lfloor \frac{x b_{protocol}}{10{,}000} \right\rfloor,
\qquad
F_{creator} = x - F_{protocol}.
$$

Do not conflate this fee split with the separate protocol trade-fee, co-creator, referral, royalty, and launch-penalty routes; each is accounted for by its own path and event. The buyer's `Q_buy` is not a token balance delta in this workspace.

For a dividend deposit $D$, total supply $S > 0$, and configured shares $b_c$ and $b_p$:

$$
F_p = \left\lfloor \frac{D b_p}{10{,}000} \right\rfloor,
\quad C = \begin{cases} D-F_p & b_c+b_p=10{,}000 \\ \left\lfloor D b_c/10{,}000 \right\rfloor & b_c+b_p<10{,}000, \end{cases}
\quad U = D-F_p-C,
\quad a = \left\lfloor \frac{C}{S} \right\rfloor,
\quad R = C-aS.
$$

`F_p` is credited to the protocol-fee-recipient accounting balance. The per-key accumulator grows by $a$. The maximum aggregate holder entitlement from this distribution is $aS=C-R$; the remainder $R$ is integer dust and is intentionally not claimable in v1. When configured shares sum to less than 10,000 bps, $U$ is also unallocated by this path. Thus $D=F_p+aS+R+U$. Across holders $i$, accumulated claimable liability cannot exceed the sum of per-distribution `a * S` allocations. A successful claim clears that holder's recorded pending amount and returns it exactly once; a repeated claim returns `NoDividendClaimable`.

For every successful state transition, tests reconcile the reference model against recorded balances/liabilities. For rejected input or authorization, all relevant recorded state remains unchanged. Staking/vault/reward subsystems have their own share/accumulator invariants; they are not token-backed transfers in the current code and must not be added to the dividend equation.

## Rounding and boundaries

- Fee and per-key allocations use integer floor division; there is no rounding-up step.
- When configured shares sum to 10,000 bps, the creator-side fee share receives the split remainder; below that sum, creator and protocol shares are floored independently and the residual is unallocated.
- Dividend per-key division can leave dust `R`, which is intentionally lost/unclaimable in v1.
- Zero and negative dividend deposits are rejected; an empty-supply distribution is rejected.
- A claim is all currently claimable value for one holder/creator pair; there is no partial-claim amount parameter.
- A failed external token transfer is not a reachable path until a token contract is integrated. When it is, the transfer and liability decrement must be atomic, with a rollback test.

## Fixture/test expectations

The accounting model test uses the same floor equations as an independent reference, then compares them to fee-recipient balances, claimable balances, claim return values, and post-claim liabilities through representative contract calls. It includes odd/dust amounts, zero rejection, large safe amounts, claim-once/repeated-claim behavior, and unchanged state after domain-error failures. Existing trade fee tests remain responsible for their specific fee routes and event records.
