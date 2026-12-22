# Threat Model and Trust Assumptions

Status: pre-audit baseline maintained by the core contracts team.
Last reviewed: 2026-11-30.

This document describes who can do what in the AccessLayer contracts, which
assets are at risk, how the main attack paths are mitigated, and which risks are
knowingly accepted. It is the counterpart to `docs/invariants.md`; every
invariant in that document must have at least one referencing test and the CI
job `node scripts/check-invariants.mjs` enforces that link.

## 1. Scope

In scope:

- All Rust/Soroban contracts in this workspace, with emphasis on the contracts
  that custody value, account for balances, or gate privileged operations:
  `creator-keys`, `reserve-contract`, `protocol-fee-contract`,
  `treasury-contract`, `launch-auction`, `sealed-launch-auction`,
  `vesting-contract`, `key-staking-contract`, `holder-insurance-pool`,
  `access-control`, `multisig-admin`, `timelock`, `personhood-hook`,
  `keeper-registry`, `sponsored-transactions`, `nonce-registry`, and
  `session-nonce`.
- Privileged entry points, their authentication checks, and the storage they
  mutate.
- The CI workflow in `.github/workflows/ci.yml` and the invariant coverage
  script in `scripts/check-invariants.mjs`.

Out of scope:

- The Stellar network itself, Soroban host implementation, and Stellar Asset
  Contract semantics.
- Off-chain indexers, settlement services, and any wallet or front end.
- Economic modelling of the bonding curve beyond the arithmetic and supply
  invariants documented in `docs/invariants.md`.

## 2. System model and the accounting boundary

Most contracts in this repository are **accounting contracts**. They track
balances, fees, escrows, and reward pools in Soroban storage but do not invoke a
token client to move assets. The exceptions are `keeper-registry`, which uses a
Stellar token client for keeper bonds and rewards, and any future settlement
adapter. This boundary is the single most important assumption in this threat
model: a compromised or buggy accounting path can corrupt protocol state, but it
cannot directly move user tokens unless a token transfer exists in that path.

Callers of these contracts are expected to settle real asset movements in the
same transaction through a trusted settlement layer. The state remains the
authoritative record for the protocol; reconciliation with the settlement layer
is an operational responsibility.

The trust boundary for authorization is Soroban `require_auth`. For an address
to exercise a privileged path, that address must have signed the invocation or
must be a contract whose invocation is authorized by the caller. Test-only
`mock_all_auths` is never used in production code.

## 3. Actors and trust assumptions

### 3.1 Protocol admin

The protocol admin is the root privileged actor for several contracts. It is
configured at initialization and can be rotated on contracts that expose an
admin-transfer flow.

Exact privileges:

- `creator-keys`: `initialize`, `set_protocol_admin`, `set_protocol_fee`,
  `set_protocol_fee_recipient`, `pause`, `unpause`, global pause and resume,
  blacklist management, supply milestone configuration, protocol-governance
  electorate selection and rage-quit window/cap configuration, treasury
  withdrawal, and scheduling timelocked actions including upgrades. Upgrade
  execution also requires at least two distinct global-pause admins to approve and the
  configured timelock delay to elapse (default `DEFAULT_TIMELOCK_DELAY_SECS` =
  172,800 seconds, two days).
- `reserve-contract`: `deploy_reserve` and `set_outstanding_liabilities`.
- `treasury-contract`: `distribute`.
- `vesting-contract`: `create_vest`, `propose_admin`, `cancel_admin_transfer`;
  a proposed admin must call `accept_admin` within
  `ADMIN_TRANSFER_WINDOW_LEDGERS` (120,960 ledgers, about seven days).
- `protocol-fee-contract`: `set_split`.
- `holder-insurance-pool`: `declare_trigger` and `withdraw_premium_surplus`.
- `access-control`: `grant_role` and `revoke_role` for every role.
- `personhood-hook`: `set_personhood_provider`.
- `keeper-registry`: `advance_period`, `set_keeper_only`, and the governor-only
  `slash_keeper`.

Trust assumption: the admin key is held by a multisig or timelocked governance
process, remains online for operational actions, and does not sign arbitrary
calldata. The contracts enforce that the caller is the stored admin, but they do
not enforce that the stored admin is a multisig.

Key management assumption: the admin address is generated and backed up with the
same controls as treasury keys. Rotation must complete the contract's own
two-step or timelocked flow; there is no emergency admin reset.

### 3.2 Governance multisig

`multisig-admin` stores a signer set and an approval threshold. Any signer can
propose a `ContractCall` action (`Freeze`, `Unfreeze`, `AclChange`,
`CurveMigration`) or an `UpdateSigners` action. Proposals snapshot the signer set
and threshold at proposal time, which prevents a signer-set change from
retroactively altering an in-flight proposal. A proposal executes only after the
threshold of distinct signers has approved, and the constant `TIMELOCK_SECS`
(86,400 seconds) applies to execution.

Trust assumption: at least `threshold` signers are independent and honest, and
the threshold is greater than one for production deployments. Signer keys are
stored in hardware wallets or equivalent. The signer set contains no duplicate
addresses; `validate_signers` rejects duplicates, an empty set, and a threshold
of zero or greater than the signer count.

### 3.3 Timelock

`timelock` records queued actions with an ETA. Only the configured admin can
queue, execute, or cancel an action. `queue_action` rejects an ETA earlier than
`now + min_delay`; the default minimum delay is 48 hours
(`DEFAULT_MIN_DELAY`). Execution and cancellation remove the action from active
storage and emit events.

Trust assumption: observers monitor `ActionQueued` events and can react before
the ETA. Residual risk: the timelock contract records intent and enforces delay,
but it does not itself perform arbitrary cross-contract execution. The effect of
an action is applied by the corresponding contract entry point, so monitoring
must cover both the queue event and the eventual privileged call.

### 3.4 Access-control roles

`access-control` defines `Admin`, `Operator`, `FeeCollector`, `Pauser`, and
`Upgrader`. Only an account that already holds `Admin` can grant or revoke a
role. The initializer becomes the first admin. `has_role` is a read-only view.

Trust assumption: consuming contracts call `has_role` before sensitive work.
This crate is an authorization registry, not an enforcement layer; a contract
that ignores the registry grants no protection.

### 3.5 Oracles

`creator-keys` contains oracle and TWAP modules, including an oracle address,
oracle price, and staleness window. Price-dependent paths use the configured
oracle value and should reject stale observations. `keeper-registry` and
`personhood-hook` rely on externally supplied actions and attestations.

Trust assumption: the oracle is honest, available, and publishes within the
staleness window. Residual risk: a manipulated or stale oracle can affect
valuation-dependent flows until governance updates the oracle or pauses trading.

### 3.6 Attestors

`personhood-hook` stores a personhood provider set by the admin. Wallets link to
a person identifier through `link_person`, which checks a wallet signature, an
attestation expiry, a per-person wallet cap, and an unlink cooldown. Balance
attestation paths in `creator-keys` likewise rely on signed off-chain data.

Trust assumption: the attestor issues correct attestations and protects its
signing key. Current limitation: `link_person` only checks that the supplied
attestation signature is non-empty; it does not verify a cryptographic signature
against the configured provider. This is an explicitly accepted risk below.

### 3.7 Keepers

`keeper-registry` manages bonded keepers. A keeper authenticates registration,
deregistration, and bond operations. During the exclusive window only active
bonded keepers can record actions; afterwards recording is permissionless. The
governor can slash a keeper for provable misbehaviour, bounded by the keeper's
remaining bond. Rewards are distributed proportionally to successful actions.

Trust assumption: keepers are financially bonded and the governor's evidence is
correct. Residual risk: slashing is discretionary and relies on off-chain
evidence; a compromised governor can slash honest keepers up to their bond.

### 3.8 Unprivileged users and relayers

Buyers, sellers, holders, stakers, bidders, and beneficiaries authenticate their
own actions with `require_auth`. Relayers can submit sponsored transactions, but
`sponsored-transactions` consumes a per-user nonce and enforces expiry, and
`nonce-registry` / `session-nonce` prevent replay of a consumed nonce.

Trust assumption: users protect their signing keys. A relayer cannot change the
authorized action or reuse a nonce because authorization is bound to the user
and the nonce is consumed once.

### 3.9 External token contracts

Where a token client is used (`keeper-registry`), the token contract is trusted
to implement standard Stellar Asset Contract semantics. A malicious or
non-standard token can change transfer behavior, charge unexpected fees, or
re-enter the calling contract. Integrations should only use vetted assets.

## 4. Assets at risk

- Creator key supply and per-holder key balances in `creator-keys`, including
  frozen, staked, and locked positions.
- Fee accounting balances: protocol fee recipient balance, creator fee balance,
  co-creator fee balance, treasury balance, staking reward pool, and buyback
  pool.
- Treasury accounting balance and epoch distribution history.
- Reserve balances per key, total reserves, and outstanding liabilities.
- Launch auction escrow balances, allocations, clearing prices, and raised
  totals.
- Vesting schedules, claimed amounts, and remaining locked amounts.
- Staking principal, accrued and projected rewards, epoch funding, and unbonding
  requests.
- Holder insurance pool balance, cover records, premiums, and trigger records.
- Keeper bonds, slashed amounts, reward pools, and period accounting.
- Nonce and replay-protection state.
- Governance state: admin identity, signer set, threshold, pending proposals,
  timelocks, access-control roles, and upgrade target hashes.
- Availability of the protocol: paused state, TTL of persistent entries, and
  ability to resume trading.

## 5. Attack scenarios, mitigations, and residual risk

### 5.1 Unauthorized privileged call

Scenario: an attacker calls `pause`, `set_split`, `deploy_reserve`,
`distribute`, `create_vest`, or `grant_role` without holding the required key.

Mitigation: each entry point calls `require_auth` on the caller and compares the
caller to the stored admin or governance address. Tests such as
`deployment_requires_admin_authorization`, `non_admin_cannot_change_roles`, and
`fund_epoch_requires_the_treasury_contract_auth` assert rejection.

Residual risk: compromise of the admin key or a misconfigured admin address
defeats the check. This is why production admins must be multisigs or timelocks.

### 5.2 Fee parameter abuse

Scenario: an admin or compromised key sets a fee split that drains value.

Mitigation: `protocol-fee-contract` requires the three split components to sum
to exactly 10,000 bps and each to be at most 10,000. `creator-keys` validates
that creator and protocol bps sum to a non-zero value no greater than 10,000.
Collection is restricted to the configured swap contract.

Residual risk: `PROTOCOL_BPS_MAX` is 10,000, so the protocol share can be set up
to 100 percent. The initialization path derives the creator share as
`10,000 - fee_bps`, so a careless initialization can also assign the full fee to
the protocol. Governance review and change monitoring are the only controls.

### 5.3 Fee collection or withdrawal redirection

Scenario: an attacker calls `collect_fee` or `withdraw` to redirect accumulated
fees.

Mitigation: `collect_fee` requires the caller to equal the configured swap
contract. `withdraw` only transfers the recorded balance of the configured
treasury, LP, or staking destination, and removes the balance before calling
`receive_fee`, which prevents double withdrawal. `treasury-contract` distribution
requires the stored admin and rejects a total greater than the current balance.

Residual risk: `withdraw` is permissionless to the configured destinations. That
is intentional push-payment; the destination must implement `receive_fee`
correctly. A destination contract that reverts blocks withdrawal but cannot
redirect funds.

### 5.4 Auction escrow and settlement manipulation

Scenario: a bidder or settler manipulates allocation, escrow release, or the
clearing price.

Mitigation: bids require bidder auth and must meet the minimum; settlement is
only possible after the end time and only once. Bids are sorted descending and
the lowest winning bid sets the uniform clearing price. At most `supply` keys
are allocated, and every escrow entry is reduced to zero on settlement.

Residual risk: launch auction settlement is permissionless and computes the
outcome from stored bids. This is deterministic, but the transaction submitter
controls timing. Bidders should assume settlement can occur at any ledger after
the end time. Escrow accounting is internal; real refunds must be settled by the
integration layer.

### 5.5 Replay and relayer abuse

Scenario: an attacker replays a signed authorization or a sponsored transaction.

Mitigation: `nonce-registry` consumes a nonce exactly once and rejects reuse;
`sponsored-transactions` records a per-user nonce and expiry; `session-nonce`
provides session-scoped replay protection. Nonces are tracked per wallet.

Residual risk: nonce domains are per contract. An integrator that reuses the
same signed payload across deployments or chains must add its own domain
separation.

### 5.6 Personhood bypass

Scenario: an attacker links many wallets to one person or links without a valid
attestation.

Mitigation: a per-person wallet cap, an unlink cooldown, and an attestation
expiry check. The admin configures the cap and provider.

Residual risk: signature verification is currently a non-empty check, not a
cryptographic verification against the provider. Anyone who can call
`link_person` with a non-empty signature and a fresh expiry can create a link.
This is an accepted pre-audit limitation.

### 5.7 Oracle manipulation or staleness

Scenario: an attacker manipulates the oracle used by valuation, dividend, or
TWAP paths, or waits until the oracle is stale.

Mitigation: an oracle staleness window and a configurable oracle address; TWAP
paths smooth spot movement. Governance can rotate the oracle and pause trading.

Residual risk: low-liquidity assets can still be manipulated within the
staleness window. TWAP windows increase cost but do not eliminate manipulation.

### 5.8 Upgrade takeover

Scenario: an attacker attempts to replace contract logic with malicious code.

Mitigation: upgrades are scheduled as timelocked actions. Execution requires the
timelock delay (default two days) and at least two distinct global-pause admin
approvals (`GLOBAL_PAUSE_THRESHOLD = 2`). A frozen protocol rejects upgrades.

Residual risk: an attacker who compromises the admin plus the approval threshold
can upgrade after the delay. Monitoring of `ActionProposed` and upgrade-target
views is the last line of defense.

### 5.9 Integer overflow and truncation

Scenario: crafted amounts overflow balances, supply, or fee math.

Mitigation: fee math uses checked helpers; supply changes are bounded and
checked; settlement allocation is bounded by supply; staking weights and epoch
pools use checked arithmetic. The release profile enables overflow checks.

Residual risk: a few accounting paths use direct `+=` or `-=` on `i128`
(for example the treasury balance and reserve total). These panic on overflow in
the current profile rather than wrapping, which preserves safety but can halt a
path. Realistic values are far below the i128 boundary.

### 5.10 Storage expiry and archival

Scenario: persistent entries expire because their TTL was not extended, making
balances or schedules unreadable.

Mitigation: persistent entries are extended on write and on relevant reads;
contracts use explicit threshold and extend-to constants.

Residual risk: an archived entry can make a read fail until it is restored. TTL
monitoring and restoration tooling are operational requirements.

### 5.11 State divergence from the settlement layer

Scenario: the accounting state says one thing while the real token balances say
another.

Mitigation: settlement is expected to be atomic with the state change, and the
contracts emit events for every material state transition.

Residual risk: because most contracts do not move tokens, a settlement adapter
bug or a partial failure can leave state and assets inconsistent. Reconciliation
must be part of operations, and the adapter is in the audit scope.

### 5.12 Initializer front-running

Scenario: an attacker calls `initialize` on a freshly deployed contract before
the project does, supplying an attacker-controlled admin.

Affected entry points: `treasury-contract::initialize`,
`reserve-contract::initialize`, `vesting-contract::init`, and
`key-staking-contract::initialize` do not require authorization from the
supplied admin. They only reject a second initialization.

Mitigation: deploy and initialize atomically in one transaction through a
deployment script or factory, then verify the stored admin on the deployed
address before any user interacts with it.

Residual risk: a front-runner who reaches an uninitialized deployment first
becomes the admin. Adding `require_auth` on the supplied admin would not fix
this, because an attacker can authorize their own address; deployment ordering
and atomic initialization are the real controls.

### 5.13 Governance rage-quit eligibility and reserve accounting

Scenario: an ineligible voter attempts to exit, eligible holders exceed the
proposal's exit cap, or a payout calculation corrupts key supply or reserve
accounting.

Mitigation: vote support and snapshot weights are scoped to each proposal;
holders who voted for cannot exit, and each exit is bounded by the holder's
snapshot balance, current balance, and the proposal's cumulative cap. Payouts
use checked pro-rata arithmetic, update balance and supply checkpoints, and
credit the existing claimable payout balance while reducing the same reserve.
The proposal cannot execute until its captured rage-quit window closes.

Residual risk: the protocol admin chooses the window and cap for new proposals,
so production deployments rely on admin-key controls and monitoring. The
contract records claimable payout accounting but does not transfer tokens; a
settlement layer remains responsible for matching that accounting to assets.

## 6. Known limitations and accepted risks

Every entry below is owned and has an explicit rationale. These are accepted for
the current pre-audit baseline; they must be revisited before a production
launch or a material trust-boundary change.

| ID | Limitation | Owner | Rationale | Compensating control |
| --- | --- | --- | --- | --- |
| RISK-001 | Most contracts are accounting-only and do not transfer tokens. | Core Contracts Team | Token custody and settlement are handled by an external integration layer that is outside this repository. | Atomic settlement requirement, event-based reconciliation, and adapter audit. |
| RISK-002 | `personhood-hook` accepts any non-empty attestation signature instead of verifying it against the provider. | Identity Team | The production attestor interface and signature scheme are still being finalized; the hook is admin-gated and not yet the sole gate for value-bearing actions. | Admin-configured wallet cap and unlink cooldown, monitoring of link events, and a planned cryptographic verification upgrade. |
| RISK-003 | `creator-keys` allows a protocol fee up to 10,000 bps (100 percent). | Protocol Admin / Governance | The constant supports initialization flexibility and the creator share is derived from the configured protocol fee. | Governance review of initialization and fee changes, timelocked admin rotation, and event monitoring. |
| RISK-004 | `treasury-contract::collect_fee` is unauthenticated and only updates accounting state. | Core Contracts Team | The fee router is the intended caller and the function cannot move tokens. | Router allow-listing at the settlement layer and reconciliation against emitted `FeeCollected` events. |
| RISK-005 | `protocol-fee-contract::withdraw` can be called by any address, but only for configured destinations. | Core Contracts Team | This is a push-payment design: the destination receives its own recorded balance, so a caller cannot redirect it. | Destination allow-list is set at initialization and the balance is removed before the call. |
| RISK-006 | `holder-insurance-pool::withdraw_premium_surplus` computes the reserve floor from `KeyTotal(admin)` rather than the affected key. | Insurance Team | The entry point is admin-only and the pool is accounting-only; the bug can under-reserve rather than steal funds. | Admin action monitoring, independent reserve reconciliation, and a tracked fix before enabling production cover. |
| RISK-007 | `reserve-contract::accrue_reserve` is unauthenticated. | Core Contracts Team | Only a fee integrator is expected to call it, and accrual is additive and bounded by the supplied fee amount. | Integration allow-listing and monitoring of `ReserveAccrued` events. |
| RISK-008 | Several contracts trust a single admin address and do not enforce that it is a multisig. | Governance Council | On-chain multisig enforcement would couple every contract to one governance implementation and complicate upgrades. | Deploy scripts and runbooks require multisig or timelock addresses; admin rotation is timelocked where supported. |
| RISK-009 | Some accounting paths use unchecked `i128` addition or subtraction. | Core Contracts Team | Values are many orders of magnitude below the i128 boundary, and overflow panics instead of wrapping. | Overflow checks enabled in the release profile and invariant tests around supply and fee conservation. |
| RISK-010 | `key-staking-contract` early-exit leaves the stake weight in past epoch records. | Staking Team | Epoch pools are already funded and rewards are computed from stored weights; a correction would require a migration. | Documented accounting limitation, tests for pro-rata reward bounds, and a planned weight-adjustment revision. |
| RISK-011 | `timelock` records and delays actions but does not execute arbitrary cross-contract calls itself. | Core Contracts Team | The contract is an auditable intent log and delay gate; execution remains with the target contract's admin entry point. | Paired monitoring of `ActionQueued` and the target contract's privileged events. |
| RISK-012 | Persistent entries can be archived if TTL extension is missed. | Operations | Soroban archival is a protocol-level property; permanent storage is not available for all keys. | TTL monitoring, restoration runbooks, and extension on every write. |
| RISK-013 | Oracle values are only as good as the configured provider and staleness window. | Risk / Oracle Owner | Decentralized oracle infrastructure is outside this repository. | Oracle rotation, staleness checks, TWAP smoothing, and emergency pause. |
| RISK-014 | `treasury-contract`, `reserve-contract`, `vesting-contract`, and `key-staking-contract` allow an unauthenticated first caller to initialize the contract admin. | Core Contracts Team | The trusted deployment script owns initialization, and an admin auth check would not stop a front-runner who authorizes their own address. | Atomic deploy-and-initialize transactions, post-deploy admin verification, and monitoring of initialization events. |

## 7. Change control

Any change to a privileged entry point, an actor's trust assumption, or a
protocol invariant requires:

1. An update to this document or `docs/invariants.md`.
2. A test reference for any new or changed invariant ID.
3. A passing run of `node scripts/check-invariants.mjs`, which CI executes on
   every pull request.
4. Completion of the security checklist in
   `.github/PULL_REQUEST_TEMPLATE.md`.
