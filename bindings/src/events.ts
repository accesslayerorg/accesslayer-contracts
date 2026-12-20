// AUTO-GENERATED FILE - DO NOT EDIT.
// Typed event decoders derived from the contracts' event definitions
// (the `Event shape` doc blocks on each payload type in the Rust sources)
// and the payload types in the contract spec.
// Regenerate with: ./scripts/generate-bindings.sh

import type { RawContractEvent } from "./decode.js";
import { decodeEvent } from "./decode.js";
import type * as AccessControlContract from "./contracts/access-control.js";
import type * as BatchTradeContract from "./contracts/batch-trade-contract.js";
import type * as CircuitBreakerContract from "./contracts/circuit-breaker.js";
import type * as CreatorKeysContract from "./contracts/creator-keys.js";
import type * as CreatorKeysFactoryContract from "./contracts/creator-keys-factory.js";
import type * as CreatorPenaltyContract from "./contracts/creator-penalty.js";
import type * as FeeDiscountContract from "./contracts/fee-discount-contract.js";
import type * as HolderInsurancePoolContract from "./contracts/holder-insurance-pool.js";
import type * as KeyAnalyticsContract from "./contracts/key-analytics.js";
import type * as KeyDiscoveryRegistryContract from "./contracts/key-discovery-registry.js";
import type * as KeyLiquidityDepthContract from "./contracts/key-liquidity-depth.js";
import type * as KeyReputationContract from "./contracts/key-reputation.js";
import type * as KeyStakingContract from "./contracts/key-staking-contract.js";
import type * as LaunchAuctionContract from "./contracts/launch-auction.js";
import type * as LeaderboardContract from "./contracts/leaderboard-contract.js";
import type * as LpRewardContract from "./contracts/lp-reward-contract.js";
import type * as MultisigAdminContract from "./contracts/multisig-admin.js";
import type * as ProtocolConfigSnapshotContract from "./contracts/protocol-config-snapshot.js";
import type * as ProtocolFeeContract from "./contracts/protocol-fee-contract.js";
import type * as ReferralContract from "./contracts/referral-contract.js";
import type * as ReserveContract from "./contracts/reserve-contract.js";
import type * as SafeModeContract from "./contracts/safe-mode-contract.js";
import type * as SealedLaunchAuctionContract from "./contracts/sealed-launch-auction.js";
import type * as SignedQuoteExecutionContract from "./contracts/signed-quote-execution.js";
import type * as SocialMetadataContract from "./contracts/social-metadata-contract.js";
import type * as SponsoredTransactionsContract from "./contracts/sponsored-transactions.js";
import type * as SubscriptionContract from "./contracts/subscription-contract.js";
import type * as TimelockContract from "./contracts/timelock.js";
import type * as TreasuryContract from "./contracts/treasury-contract.js";
import type * as TwapOracleContract from "./contracts/twap-oracle-contract.js";
import type * as VestingContract from "./contracts/vesting-contract.js";
import type * as VoteEscrowContract from "./contracts/vote-escrow-contract.js";

/** Payload types for every documented `access-control` event. */
export interface AccessControlEventPayloads {
  "RoleGranted": unknown;
  "RoleRevoked": unknown;
}

export type AccessControlEventName = keyof AccessControlEventPayloads;

export interface AccessControlDecodedEvent<N extends AccessControlEventName = AccessControlEventName> {
  name: N;
  contract: "access-control";
  topics: readonly unknown[];
  data: AccessControlEventPayloads[N];
}

const accessControlEventNames: ReadonlySet<string> = new Set(["RoleGranted", "RoleRevoked"]);

/** Decodes a `access-control` contract event, or returns `null` for events it does not know. */
export function decodeAccessControlEvent(
  event: RawContractEvent,
): AccessControlDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !accessControlEventNames.has(decoded.name)) return null;
  return decoded as unknown as AccessControlDecodedEvent;
}

/** Payload types for every documented `batch-trade-contract` event. */
export interface BatchTradeContractEventPayloads {
  "batch": unknown;
}

export type BatchTradeContractEventName = keyof BatchTradeContractEventPayloads;

export interface BatchTradeContractDecodedEvent<N extends BatchTradeContractEventName = BatchTradeContractEventName> {
  name: N;
  contract: "batch-trade-contract";
  topics: readonly unknown[];
  data: BatchTradeContractEventPayloads[N];
}

const batchTradeContractEventNames: ReadonlySet<string> = new Set(["batch"]);

/** Decodes a `batch-trade-contract` contract event, or returns `null` for events it does not know. */
export function decodeBatchTradeContractEvent(
  event: RawContractEvent,
): BatchTradeContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !batchTradeContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as BatchTradeContractDecodedEvent;
}

/** Payload types for every documented `circuit-breaker` event. */
export interface CircuitBreakerEventPayloads {
  "CircuitBreakerTripped": unknown;
}

export type CircuitBreakerEventName = keyof CircuitBreakerEventPayloads;

export interface CircuitBreakerDecodedEvent<N extends CircuitBreakerEventName = CircuitBreakerEventName> {
  name: N;
  contract: "circuit-breaker";
  topics: readonly unknown[];
  data: CircuitBreakerEventPayloads[N];
}

const circuitBreakerEventNames: ReadonlySet<string> = new Set(["CircuitBreakerTripped"]);

/** Decodes a `circuit-breaker` contract event, or returns `null` for events it does not know. */
export function decodeCircuitBreakerEvent(
  event: RawContractEvent,
): CircuitBreakerDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !circuitBreakerEventNames.has(decoded.name)) return null;
  return decoded as unknown as CircuitBreakerDecodedEvent;
}

/** Payload types for every documented `creator-keys` event. */
export interface CreatorKeysEventPayloads {
  "acl_upd": readonly unknown[];
  "act_canc": CreatorKeysContract.ActionCancelledEvent;
  "act_exec": CreatorKeysContract.ActionExecutedEvent;
  "act_prop": CreatorKeysContract.ActionProposedEvent;
  "addr_chg": unknown;
  "airdrop": CreatorKeysContract.KeysAirdroppedEvent;
  "alert_cxl": CreatorKeysContract.PriceAlertCancelledEvent;
  "alert_reg": CreatorKeysContract.PriceAlertRegisteredEvent;
  "alert_trg": CreatorKeysContract.PriceAlertTriggeredEvent;
  "all_pause": CreatorKeysContract.TimedPlatformPause;
  "all_resum": CreatorKeysContract.TimedResumeEvent;
  "alloc_clm": CreatorKeysContract.AllocationClaimedEvent;
  "alloc_lck": CreatorKeysContract.AllocationLockedEvent;
  "alloc_set": readonly unknown[];
  "approval": CreatorKeysContract.ApprovalEvent;
  "asset_cfg": readonly unknown[];
  "atom_swap": CreatorKeysContract.AtomicSwapEvent;
  "attester_rotated": CreatorKeysContract.AttesterRotatedEvent;
  "attester_set": CreatorKeysContract.AttesterSetEvent;
  "auc_buy": CreatorKeysContract.AuctionPurchaseEvent;
  "auc_cfg": CreatorKeysContract.AuctionConfiguredEvent;
  "auc_cxl": CreatorKeysContract.AuctionCancelledEvent;
  "auct_cncl": readonly unknown[];
  "auct_ext": readonly unknown[];
  "auct_fail": readonly unknown[];
  "auct_sccs": readonly unknown[];
  "auct_strt": readonly unknown[];
  "badge_add": readonly unknown[];
  "badge_clr": readonly unknown[];
  "badge_rmv": readonly unknown[];
  "badge_set": readonly unknown[];
  "basket_created": readonly unknown[];
  "basket_minted": readonly unknown[];
  "basket_redeemed": readonly unknown[];
  "bat_buy": CreatorKeysContract.BatchBuyCompletedEvent;
  "bat_sell": CreatorKeysContract.BatchSellCompletedEvent;
  "bat_xfer": CreatorKeysContract.BatchTransferCompletedEvent;
  "BatchTradeExecuted": readonly unknown[];
  "bb_fee": CreatorKeysContract.BatchBuyFeeCollectedEvent;
  "bid_plcd": readonly unknown[];
  "bid_refnd": readonly unknown[];
  "bond_forf": CreatorKeysContract.BondForfeitedEvent;
  "BondSlashed": CreatorKeysContract.BondSlashedEvent;
  "bundle": CreatorKeysContract.BundleExecutedEvent;
  "buy_lim": unknown;
  "buyback": CreatorKeysContract.KeysBoughtBackEvent;
  "c_fee_upd": CreatorKeysContract.CreatorFeeRecipientUpdatedEvent;
  "cap_reach": CreatorKeysContract.SupplyCapReachedEvent;
  "cap_set": CreatorKeysContract.SupplyCapSetEvent;
  "cb_trig": CreatorKeysContract.CircuitBreakerTriggeredEvent;
  "cc_add": CreatorKeysContract.CoCreatorAddedEvent;
  "cc_rm": CreatorKeysContract.CoCreatorRemovedEvent;
  "cd_blk": CreatorKeysContract.CooldownBlockedEvent;
  "cd_set": CreatorKeysContract.CooldownSetEvent;
  "cd_viol": CreatorKeysContract.CooldownViolationEvent;
  "ceil_hit": CreatorKeysContract.CeilingHitEvent;
  "ceil_rai": CreatorKeysContract.CeilingRaisedEvent;
  "ceil_set": CreatorKeysContract.CeilingSetEvent;
  "cfg_upd": CreatorKeysContract.ConfigUpdatedEvent;
  "change_approved": readonly unknown[];
  "change_executed": readonly unknown[];
  "change_proposed": readonly unknown[];
  "co_set": CreatorKeysContract.CoCreatorSetEvent;
  "curve_mig": CreatorKeysContract.CurveMigratedEvent;
  "curve_rst": CreatorKeysContract.CurveResetEvent;
  "CurveUpdateExecuted": readonly unknown[];
  "CurveUpdateProposed": readonly unknown[];
  "dep_exec": CreatorKeysContract.DeprecationExecutedEvent;
  "dep_prop": CreatorKeysContract.DeprecationProposedEvent;
  "deprec": unknown;
  "div_claim": CreatorKeysContract.DividendClaimedEvent;
  "div_clm": readonly unknown[];
  "div_dep": readonly unknown[];
  "div_dist": CreatorKeysContract.DividendDistributedEvent;
  "div_reinv": CreatorKeysContract.DividendReinvestedEvent;
  "dlg_rev": CreatorKeysContract.DelegationRevokedEvent;
  "dlg_set": CreatorKeysContract.DelegationSetEvent;
  "erl_unst": CreatorKeysContract.EarlyUnstakePenaltyEvent;
  "esc_cfg": CreatorKeysContract.EscalationConfigUpdatedEvent;
  "evt_clo": CreatorKeysContract.EventClosedEvent;
  "evt_crt": CreatorKeysContract.EventCreatedEvent;
  "evt_rdm": CreatorKeysContract.RedeemedEvent;
  "fee_adj": CreatorKeysContract.FeeAdjustedEvent;
  "fee_coll": CreatorKeysContract.FeeCollectedEvent;
  "fee_tier": readonly unknown[];
  "fee_upd": CreatorKeysContract.FeeConfigUpdatedEvent;
  "fl_block": CreatorKeysContract.FlashLoanBlockedEvent;
  "gov_exec": CreatorKeysContract.ProtocolProposal;
  "gov_new": CreatorKeysContract.ProtocolProposal;
  "gov_snap": CreatorKeysContract.GovernanceSnapshotTakenEvent;
  "gov_sprn": CreatorKeysContract.GovernanceSnapshotPrunedEvent;
  "gov_vote": readonly unknown[];
  "hc_chg": CreatorKeysContract.HolderCountChangedEvent;
  "hcap_upd": CreatorKeysContract.HolderCapUpdatedEvent;
  "imp_cfg": unknown;
  "imp_ex": readonly unknown[];
  "init": CreatorKeysContract.ContractInitializedEvent;
  "joint_key_created": readonly unknown[];
  "key_dep": CreatorKeysContract.KeyDeprecatedEvent;
  "key_frz": CreatorKeysContract.KeyFrozenEvent;
  "key_init": CreatorKeysContract.KeyInitialisedEvent;
  "key_pau": CreatorKeysContract.KeyPauseOverrideEvent;
  "key_rdm": CreatorKeysContract.KeysRedeemedEvent;
  "key_tier": CreatorKeysContract.KeyFeeTierChangedEvent;
  "key_unfrz": CreatorKeysContract.KeyUnfrozenEvent;
  "KeysMerged": unknown;
  "lck_blk": CreatorKeysContract.LockupBlockedEvent;
  "lck_crt": CreatorKeysContract.LockupCreatedEvent;
  "lck_rel": CreatorKeysContract.LockupReleasedEvent;
  "ldbrd_cf": CreatorKeysContract.LeaderboardConfigUpdatedEvent;
  "ldbrd_pr": CreatorKeysContract.LeaderboardSnapshotPrunedEvent;
  "ldbrd_tk": CreatorKeysContract.LeaderboardSnapshotTakenEvent;
  "lnch_pnl": CreatorKeysContract.LaunchPenaltyAppliedEvent;
  "lnch_set": CreatorKeysContract.LaunchPenaltySetEvent;
  "logic_upg": CreatorKeysContract.LogicUpgradedEvent;
  "lp_alloc": CreatorKeysContract.LpAllocationSentEvent;
  "lp_claim": CreatorKeysContract.LPRewardClaimed;
  "lp_rate": CreatorKeysContract.RewardRateUpdated;
  "lp_rem": CreatorKeysContract.LPRemoved;
  "LPAdded": CreatorKeysContract.LPAdded;
  "m_buy_cmp": CreatorKeysContract.MultiBuyCompletedEvent;
  "mbq_upd": CreatorKeysContract.MaxBuyQuantityUpdatedEvent;
  "merge_ex": readonly unknown[];
  "merge_vt": readonly unknown[];
  "MergeExecuted": readonly unknown[];
  "MergeProposed": readonly unknown[];
  "MergeVoteCast": readonly unknown[];
  "meta_upd": CreatorKeysContract.MetadataUpdatedEvent;
  "mig_exec": unknown;
  "mig_prop": readonly unknown[];
  "MIN_HOLD": unknown;
  "ms_reach": CreatorKeysContract.MilestoneReachedEvent;
  "oracle_outlier": readonly unknown[];
  "orc_upd": CreatorKeysContract.OraclePriceUpdatedEvent;
  "own_acpt": CreatorKeysContract.TransferAcceptedEvent;
  "own_exec": CreatorKeysContract.TransferExecutedEvent;
  "own_prop": CreatorKeysContract.TransferProposedEvent;
  "p_fee_upd": CreatorKeysContract.ProtocolFeeRecipientUpdatedEvent;
  "pay_clm": unknown;
  "pay_def": unknown;
  "pf_trg": CreatorKeysContract.PriceFloorTriggeredEvent;
  "plat_pau": CreatorKeysContract.PlatformPausedEvent;
  "plat_res": CreatorKeysContract.PlatformResumedEvent;
  "plat_rq": CreatorKeysContract.PlatformResumeQueuedEvent;
  "poll_cls": CreatorKeysContract.PollClosedEvent;
  "poll_end": unknown;
  "poll_new": CreatorKeysContract.SnapshotPoll;
  "poll_vote": readonly unknown[];
  "pp_exec": CreatorKeysContract.TradingPausedEvent;
  "pp_prop": CreatorKeysContract.PauseProposedEvent;
  "pr_claim": readonly unknown[];
  "pr_fund": readonly unknown[];
  "prc_snap": CreatorKeysContract.PriceSnapshotEvent;
  "pri_qry": CreatorKeysContract.PriceQueriedEvent;
  "prop_exec": readonly unknown[];
  "prop_ext": CreatorKeysContract.ProposalExtendedEvent;
  "prop_new": readonly unknown[];
  "prop_vote": readonly unknown[];
  "prot_rev": CreatorKeysContract.ProtocolRevenueDistributedEvent;
  "qrm_upd": CreatorKeysContract.QuorumUpdatedEvent;
  "rated": readonly unknown[];
  "recovery_approved": CreatorKeysContract.RecoveryApprovedEvent;
  "recovery_cancelled": CreatorKeysContract.RecoveryCancelledEvent;
  "recovery_executed": CreatorKeysContract.RecoveryExecutedEvent;
  "recovery_initiated": CreatorKeysContract.RecoveryInitiatedEvent;
  "ref_paid": CreatorKeysContract.ReferralFeePaidEvent;
  "referral": CreatorKeysContract.ReferralFeeEarnedEvent;
  "register": CreatorKeysContract.CreatorRegisteredEvent;
  "rep_upd": CreatorKeysContract.ReputationUpdatedEvent;
  "Rescued": CreatorKeysContract.RescuedEvent;
  "RescueQueued": CreatorKeysContract.RescueQueuedEvent;
  "ret_exec": CreatorKeysContract.RetirementExecutedEvent;
  "ret_prop": CreatorKeysContract.RetirementProposedEvent;
  "rev_clm": CreatorKeysContract.RevenueShareClaimedEvent;
  "rev_dist": CreatorKeysContract.RevenueDistributedEvent;
  "RoleGranted": unknown;
  "RoleRevoked": unknown;
  "roy_upd": CreatorKeysContract.RoyaltyUpdatedEvent;
  "royalty": unknown;
  "RoyaltyPaid": unknown;
  "rwd_top": CreatorKeysContract.RewardPoolTopUpEvent;
  "sec_roy": unknown;
  "sell": CreatorKeysContract.KeysSoldEvent;
  "sf_add": CreatorKeysContract.SelfFreezeEvent;
  "SlippageExceeded": unknown;
  "slp_ok": CreatorKeysContract.SlippageCheckPassedEvent;
  "snap_prn": CreatorKeysContract.SnapshotPrunedEvent;
  "snap_take": CreatorKeysContract.SnapshotTakenEvent;
  "SplitExecuted": readonly unknown[];
  "SplitProposed": readonly unknown[];
  "sprd_upd": CreatorKeysContract.SpreadUpdatedEvent;
  "stake": CreatorKeysContract.StakeEvent;
  "stk_chl": CreatorKeysContract.EarlyUnstakeEvent;
  "stk_clm": CreatorKeysContract.StakeRewardClaimedEvent;
  "stk_ext": CreatorKeysContract.StakeExtendedEvent;
  "sub_grant": unknown;
  "sunset": unknown;
  "SupplyMilestoneUnlocked": CreatorKeysContract.SupplyMilestoneUnlockedEvent;
  "swap_exec": readonly unknown[];
  "swap_slp": CreatorKeysContract.SwapSlippageExceededEvent;
  "tax_col": CreatorKeysContract.SellTaxCollectedEvent;
  "tax_upd": CreatorKeysContract.SellTaxUpdatedEvent;
  "tier_new": readonly unknown[];
  "tl_canc": CreatorKeysContract.ConfigChangeCancelledEvent;
  "tl_exc": CreatorKeysContract.TradeLimitExceededEvent;
  "tl_exec": CreatorKeysContract.ConfigChangeExecutedEvent;
  "tl_prop": CreatorKeysContract.ConfigChangeProposedEvent;
  "tl_upd": CreatorKeysContract.TradeLimitUpdatedEvent;
  "treas_out": CreatorKeysContract.TreasuryWithdrawalEvent;
  "ttl_ext": CreatorKeysContract.TtlExtendedEvent;
  "twap_upd": readonly unknown[];
  "uniq_trd": CreatorKeysContract.UniqueTraderAddedEvent;
  "upg_appr": CreatorKeysContract.UpgradeApprovedEvent;
  "upg_exec": unknown;
  "vest_clm": CreatorKeysContract.KeysClaimedEvent;
  "vest_ext": readonly unknown[];
  "vest_new": CreatorKeysContract.VestingCreatedEvent;
  "vlt_dep": CreatorKeysContract.VaultDepositEvent;
  "vlt_wdr": CreatorKeysContract.VaultWithdrawEvent;
  "wl_add": CreatorKeysContract.AddressWhitelistedEvent;
  "wl_dis": CreatorKeysContract.WhitelistDisabledEvent;
  "wl_en": CreatorKeysContract.WhitelistEnabledEvent;
  "wl_rem": CreatorKeysContract.AddressRemovedEvent;
  "xfer": CreatorKeysContract.KeysTransferredEvent;
  "xfer_from": CreatorKeysContract.TransferFromEvent;
}

export type CreatorKeysEventName = keyof CreatorKeysEventPayloads;

export interface CreatorKeysDecodedEvent<N extends CreatorKeysEventName = CreatorKeysEventName> {
  name: N;
  contract: "creator-keys";
  topics: readonly unknown[];
  data: CreatorKeysEventPayloads[N];
}

const creatorKeysEventNames: ReadonlySet<string> = new Set(["acl_upd", "act_canc", "act_exec", "act_prop", "addr_chg", "airdrop", "alert_cxl", "alert_reg", "alert_trg", "all_pause", "all_resum", "alloc_clm", "alloc_lck", "alloc_set", "approval", "asset_cfg", "atom_swap", "attester_rotated", "attester_set", "auc_buy", "auc_cfg", "auc_cxl", "auct_cncl", "auct_ext", "auct_fail", "auct_sccs", "auct_strt", "badge_add", "badge_clr", "badge_rmv", "badge_set", "basket_created", "basket_minted", "basket_redeemed", "bat_buy", "bat_sell", "bat_xfer", "BatchTradeExecuted", "bb_fee", "bid_plcd", "bid_refnd", "bond_forf", "BondSlashed", "bundle", "buy_lim", "buyback", "c_fee_upd", "cap_reach", "cap_set", "cb_trig", "cc_add", "cc_rm", "cd_blk", "cd_set", "cd_viol", "ceil_hit", "ceil_rai", "ceil_set", "cfg_upd", "change_approved", "change_executed", "change_proposed", "co_set", "curve_mig", "curve_rst", "CurveUpdateExecuted", "CurveUpdateProposed", "dep_exec", "dep_prop", "deprec", "div_claim", "div_clm", "div_dep", "div_dist", "div_reinv", "dlg_rev", "dlg_set", "erl_unst", "esc_cfg", "evt_clo", "evt_crt", "evt_rdm", "fee_adj", "fee_coll", "fee_tier", "fee_upd", "fl_block", "gov_exec", "gov_new", "gov_snap", "gov_sprn", "gov_vote", "hc_chg", "hcap_upd", "imp_cfg", "imp_ex", "init", "joint_key_created", "key_dep", "key_frz", "key_init", "key_pau", "key_rdm", "key_tier", "key_unfrz", "KeysMerged", "lck_blk", "lck_crt", "lck_rel", "ldbrd_cf", "ldbrd_pr", "ldbrd_tk", "lnch_pnl", "lnch_set", "logic_upg", "lp_alloc", "lp_claim", "lp_rate", "lp_rem", "LPAdded", "m_buy_cmp", "mbq_upd", "merge_ex", "merge_vt", "MergeExecuted", "MergeProposed", "MergeVoteCast", "meta_upd", "mig_exec", "mig_prop", "MIN_HOLD", "ms_reach", "oracle_outlier", "orc_upd", "own_acpt", "own_exec", "own_prop", "p_fee_upd", "pay_clm", "pay_def", "pf_trg", "plat_pau", "plat_res", "plat_rq", "poll_cls", "poll_end", "poll_new", "poll_vote", "pp_exec", "pp_prop", "pr_claim", "pr_fund", "prc_snap", "pri_qry", "prop_exec", "prop_ext", "prop_new", "prop_vote", "prot_rev", "qrm_upd", "rated", "recovery_approved", "recovery_cancelled", "recovery_executed", "recovery_initiated", "ref_paid", "referral", "register", "rep_upd", "Rescued", "RescueQueued", "ret_exec", "ret_prop", "rev_clm", "rev_dist", "RoleGranted", "RoleRevoked", "roy_upd", "royalty", "RoyaltyPaid", "rwd_top", "sec_roy", "sell", "sf_add", "SlippageExceeded", "slp_ok", "snap_prn", "snap_take", "SplitExecuted", "SplitProposed", "sprd_upd", "stake", "stk_chl", "stk_clm", "stk_ext", "sub_grant", "sunset", "SupplyMilestoneUnlocked", "swap_exec", "swap_slp", "tax_col", "tax_upd", "tier_new", "tl_canc", "tl_exc", "tl_exec", "tl_prop", "tl_upd", "treas_out", "ttl_ext", "twap_upd", "uniq_trd", "upg_appr", "upg_exec", "vest_clm", "vest_ext", "vest_new", "vlt_dep", "vlt_wdr", "wl_add", "wl_dis", "wl_en", "wl_rem", "xfer", "xfer_from"]);

/** Decodes a `creator-keys` contract event, or returns `null` for events it does not know. */
export function decodeCreatorKeysEvent(
  event: RawContractEvent,
): CreatorKeysDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !creatorKeysEventNames.has(decoded.name)) return null;
  return decoded as unknown as CreatorKeysDecodedEvent;
}

/** Payload types for every documented `creator-keys-factory` event. */
export interface CreatorKeysFactoryEventPayloads {
  "key_depl": CreatorKeysFactoryContract.KeyDeployedEvent;
}

export type CreatorKeysFactoryEventName = keyof CreatorKeysFactoryEventPayloads;

export interface CreatorKeysFactoryDecodedEvent<N extends CreatorKeysFactoryEventName = CreatorKeysFactoryEventName> {
  name: N;
  contract: "creator-keys-factory";
  topics: readonly unknown[];
  data: CreatorKeysFactoryEventPayloads[N];
}

const creatorKeysFactoryEventNames: ReadonlySet<string> = new Set(["key_depl"]);

/** Decodes a `creator-keys-factory` contract event, or returns `null` for events it does not know. */
export function decodeCreatorKeysFactoryEvent(
  event: RawContractEvent,
): CreatorKeysFactoryDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !creatorKeysFactoryEventNames.has(decoded.name)) return null;
  return decoded as unknown as CreatorKeysFactoryDecodedEvent;
}

/** Payload types for every documented `creator-penalty` event. */
export interface CreatorPenaltyEventPayloads {
  "slash": readonly unknown[];
}

export type CreatorPenaltyEventName = keyof CreatorPenaltyEventPayloads;

export interface CreatorPenaltyDecodedEvent<N extends CreatorPenaltyEventName = CreatorPenaltyEventName> {
  name: N;
  contract: "creator-penalty";
  topics: readonly unknown[];
  data: CreatorPenaltyEventPayloads[N];
}

const creatorPenaltyEventNames: ReadonlySet<string> = new Set(["slash"]);

/** Decodes a `creator-penalty` contract event, or returns `null` for events it does not know. */
export function decodeCreatorPenaltyEvent(
  event: RawContractEvent,
): CreatorPenaltyDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !creatorPenaltyEventNames.has(decoded.name)) return null;
  return decoded as unknown as CreatorPenaltyDecodedEvent;
}

/** Payload types for every documented `fee-discount-contract` event. */
export interface FeeDiscountContractEventPayloads {
  "tier": FeeDiscountContract.Discount;
}

export type FeeDiscountContractEventName = keyof FeeDiscountContractEventPayloads;

export interface FeeDiscountContractDecodedEvent<N extends FeeDiscountContractEventName = FeeDiscountContractEventName> {
  name: N;
  contract: "fee-discount-contract";
  topics: readonly unknown[];
  data: FeeDiscountContractEventPayloads[N];
}

const feeDiscountContractEventNames: ReadonlySet<string> = new Set(["tier"]);

/** Decodes a `fee-discount-contract` contract event, or returns `null` for events it does not know. */
export function decodeFeeDiscountContractEvent(
  event: RawContractEvent,
): FeeDiscountContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !feeDiscountContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as FeeDiscountContractDecodedEvent;
}

/** Payload types for every documented `holder-insurance-pool` event. */
export interface HolderInsurancePoolEventPayloads {
  "buy_cov": readonly unknown[];
  "claim": unknown;
  "trigger": unknown;
}

export type HolderInsurancePoolEventName = keyof HolderInsurancePoolEventPayloads;

export interface HolderInsurancePoolDecodedEvent<N extends HolderInsurancePoolEventName = HolderInsurancePoolEventName> {
  name: N;
  contract: "holder-insurance-pool";
  topics: readonly unknown[];
  data: HolderInsurancePoolEventPayloads[N];
}

const holderInsurancePoolEventNames: ReadonlySet<string> = new Set(["buy_cov", "claim", "trigger"]);

/** Decodes a `holder-insurance-pool` contract event, or returns `null` for events it does not know. */
export function decodeHolderInsurancePoolEvent(
  event: RawContractEvent,
): HolderInsurancePoolDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !holderInsurancePoolEventNames.has(decoded.name)) return null;
  return decoded as unknown as HolderInsurancePoolDecodedEvent;
}

/** Payload types for every documented `key-analytics` event. */
export interface KeyAnalyticsEventPayloads {
  "snp_take": KeyAnalyticsContract.SnapshotTaken;
}

export type KeyAnalyticsEventName = keyof KeyAnalyticsEventPayloads;

export interface KeyAnalyticsDecodedEvent<N extends KeyAnalyticsEventName = KeyAnalyticsEventName> {
  name: N;
  contract: "key-analytics";
  topics: readonly unknown[];
  data: KeyAnalyticsEventPayloads[N];
}

const keyAnalyticsEventNames: ReadonlySet<string> = new Set(["snp_take"]);

/** Decodes a `key-analytics` contract event, or returns `null` for events it does not know. */
export function decodeKeyAnalyticsEvent(
  event: RawContractEvent,
): KeyAnalyticsDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !keyAnalyticsEventNames.has(decoded.name)) return null;
  return decoded as unknown as KeyAnalyticsDecodedEvent;
}

/** Payload types for every documented `key-discovery-registry` event. */
export interface KeyDiscoveryRegistryEventPayloads {
  "key_reg": KeyDiscoveryRegistryContract.KeyInfo;
  "vol_rec": KeyDiscoveryRegistryContract.VolumeEntry;
}

export type KeyDiscoveryRegistryEventName = keyof KeyDiscoveryRegistryEventPayloads;

export interface KeyDiscoveryRegistryDecodedEvent<N extends KeyDiscoveryRegistryEventName = KeyDiscoveryRegistryEventName> {
  name: N;
  contract: "key-discovery-registry";
  topics: readonly unknown[];
  data: KeyDiscoveryRegistryEventPayloads[N];
}

const keyDiscoveryRegistryEventNames: ReadonlySet<string> = new Set(["key_reg", "vol_rec"]);

/** Decodes a `key-discovery-registry` contract event, or returns `null` for events it does not know. */
export function decodeKeyDiscoveryRegistryEvent(
  event: RawContractEvent,
): KeyDiscoveryRegistryDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !keyDiscoveryRegistryEventNames.has(decoded.name)) return null;
  return decoded as unknown as KeyDiscoveryRegistryDecodedEvent;
}

/** Payload types for every documented `key-liquidity-depth` event. */
export interface KeyLiquidityDepthEventPayloads {
  "depth_upd": KeyLiquidityDepthContract.DepthUpdated;
}

export type KeyLiquidityDepthEventName = keyof KeyLiquidityDepthEventPayloads;

export interface KeyLiquidityDepthDecodedEvent<N extends KeyLiquidityDepthEventName = KeyLiquidityDepthEventName> {
  name: N;
  contract: "key-liquidity-depth";
  topics: readonly unknown[];
  data: KeyLiquidityDepthEventPayloads[N];
}

const keyLiquidityDepthEventNames: ReadonlySet<string> = new Set(["depth_upd"]);

/** Decodes a `key-liquidity-depth` contract event, or returns `null` for events it does not know. */
export function decodeKeyLiquidityDepthEvent(
  event: RawContractEvent,
): KeyLiquidityDepthDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !keyLiquidityDepthEventNames.has(decoded.name)) return null;
  return decoded as unknown as KeyLiquidityDepthDecodedEvent;
}

/** Payload types for every documented `key-reputation` event. */
export interface KeyReputationEventPayloads {
  "ks_update": KeyReputationContract.KeyScoreUpdatedEvent;
}

export type KeyReputationEventName = keyof KeyReputationEventPayloads;

export interface KeyReputationDecodedEvent<N extends KeyReputationEventName = KeyReputationEventName> {
  name: N;
  contract: "key-reputation";
  topics: readonly unknown[];
  data: KeyReputationEventPayloads[N];
}

const keyReputationEventNames: ReadonlySet<string> = new Set(["ks_update"]);

/** Decodes a `key-reputation` contract event, or returns `null` for events it does not know. */
export function decodeKeyReputationEvent(
  event: RawContractEvent,
): KeyReputationDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !keyReputationEventNames.has(decoded.name)) return null;
  return decoded as unknown as KeyReputationDecodedEvent;
}

/** Payload types for every documented `key-staking-contract` event. */
export interface KeyStakingContractEventPayloads {
  "ep_dist": KeyStakingContract.EpochRewardDistributed;
  "ep_fund": KeyStakingContract.EpochFunded;
  "staked": KeyStakingContract.Staked;
  "unstaked": KeyStakingContract.Unstaked;
}

export type KeyStakingContractEventName = keyof KeyStakingContractEventPayloads;

export interface KeyStakingContractDecodedEvent<N extends KeyStakingContractEventName = KeyStakingContractEventName> {
  name: N;
  contract: "key-staking-contract";
  topics: readonly unknown[];
  data: KeyStakingContractEventPayloads[N];
}

const keyStakingContractEventNames: ReadonlySet<string> = new Set(["ep_dist", "ep_fund", "staked", "unstaked"]);

/** Decodes a `key-staking-contract` contract event, or returns `null` for events it does not know. */
export function decodeKeyStakingContractEvent(
  event: RawContractEvent,
): KeyStakingContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !keyStakingContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as KeyStakingContractDecodedEvent;
}

/** Payload types for every documented `launch-auction` event. */
export interface LaunchAuctionEventPayloads {
  "auc_creat": LaunchAuctionContract.AuctionCreatedEvent;
  "auc_settl": LaunchAuctionContract.AuctionSettledEvent;
  "bid_place": LaunchAuctionContract.BidPlacedEvent;
}

export type LaunchAuctionEventName = keyof LaunchAuctionEventPayloads;

export interface LaunchAuctionDecodedEvent<N extends LaunchAuctionEventName = LaunchAuctionEventName> {
  name: N;
  contract: "launch-auction";
  topics: readonly unknown[];
  data: LaunchAuctionEventPayloads[N];
}

const launchAuctionEventNames: ReadonlySet<string> = new Set(["auc_creat", "auc_settl", "bid_place"]);

/** Decodes a `launch-auction` contract event, or returns `null` for events it does not know. */
export function decodeLaunchAuctionEvent(
  event: RawContractEvent,
): LaunchAuctionDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !launchAuctionEventNames.has(decoded.name)) return null;
  return decoded as unknown as LaunchAuctionDecodedEvent;
}

/** Payload types for every documented `leaderboard-contract` event. */
export interface LeaderboardContractEventPayloads {
  "lb_upd": unknown;
}

export type LeaderboardContractEventName = keyof LeaderboardContractEventPayloads;

export interface LeaderboardContractDecodedEvent<N extends LeaderboardContractEventName = LeaderboardContractEventName> {
  name: N;
  contract: "leaderboard-contract";
  topics: readonly unknown[];
  data: LeaderboardContractEventPayloads[N];
}

const leaderboardContractEventNames: ReadonlySet<string> = new Set(["lb_upd"]);

/** Decodes a `leaderboard-contract` contract event, or returns `null` for events it does not know. */
export function decodeLeaderboardContractEvent(
  event: RawContractEvent,
): LeaderboardContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !leaderboardContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as LeaderboardContractDecodedEvent;
}

/** Payload types for every documented `lp-reward-contract` event. */
export interface LpRewardContractEventPayloads {
  "lp_claim": LpRewardContract.LPRewardClaimed;
  "lp_rem": LpRewardContract.LPRemoved;
  "LPAdded": LpRewardContract.LPAdded;
}

export type LpRewardContractEventName = keyof LpRewardContractEventPayloads;

export interface LpRewardContractDecodedEvent<N extends LpRewardContractEventName = LpRewardContractEventName> {
  name: N;
  contract: "lp-reward-contract";
  topics: readonly unknown[];
  data: LpRewardContractEventPayloads[N];
}

const lpRewardContractEventNames: ReadonlySet<string> = new Set(["lp_claim", "lp_rem", "LPAdded"]);

/** Decodes a `lp-reward-contract` contract event, or returns `null` for events it does not know. */
export function decodeLpRewardContractEvent(
  event: RawContractEvent,
): LpRewardContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !lpRewardContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as LpRewardContractDecodedEvent;
}

/** Payload types for every documented `multisig-admin` event. */
export interface MultisigAdminEventPayloads {
  "initialized": readonly unknown[];
  "ThresholdUpdateExecuted": unknown;
  "ThresholdUpdateProposed": readonly unknown[];
}

export type MultisigAdminEventName = keyof MultisigAdminEventPayloads;

export interface MultisigAdminDecodedEvent<N extends MultisigAdminEventName = MultisigAdminEventName> {
  name: N;
  contract: "multisig-admin";
  topics: readonly unknown[];
  data: MultisigAdminEventPayloads[N];
}

const multisigAdminEventNames: ReadonlySet<string> = new Set(["initialized", "ThresholdUpdateExecuted", "ThresholdUpdateProposed"]);

/** Decodes a `multisig-admin` contract event, or returns `null` for events it does not know. */
export function decodeMultisigAdminEvent(
  event: RawContractEvent,
): MultisigAdminDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !multisigAdminEventNames.has(decoded.name)) return null;
  return decoded as unknown as MultisigAdminDecodedEvent;
}

/** Payload types for every documented `protocol-config-snapshot` event. */
export interface ProtocolConfigSnapshotEventPayloads {
  "SnapshotCaptured": unknown;
  "SourcesUpdated": readonly unknown[];
}

export type ProtocolConfigSnapshotEventName = keyof ProtocolConfigSnapshotEventPayloads;

export interface ProtocolConfigSnapshotDecodedEvent<N extends ProtocolConfigSnapshotEventName = ProtocolConfigSnapshotEventName> {
  name: N;
  contract: "protocol-config-snapshot";
  topics: readonly unknown[];
  data: ProtocolConfigSnapshotEventPayloads[N];
}

const protocolConfigSnapshotEventNames: ReadonlySet<string> = new Set(["SnapshotCaptured", "SourcesUpdated"]);

/** Decodes a `protocol-config-snapshot` contract event, or returns `null` for events it does not know. */
export function decodeProtocolConfigSnapshotEvent(
  event: RawContractEvent,
): ProtocolConfigSnapshotDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !protocolConfigSnapshotEventNames.has(decoded.name)) return null;
  return decoded as unknown as ProtocolConfigSnapshotDecodedEvent;
}

/** Payload types for every documented `protocol-fee-contract` event. */
export interface ProtocolFeeContractEventPayloads {
  "FeeCollected": readonly unknown[];
  "MigratedToTreasury": unknown;
}

export type ProtocolFeeContractEventName = keyof ProtocolFeeContractEventPayloads;

export interface ProtocolFeeContractDecodedEvent<N extends ProtocolFeeContractEventName = ProtocolFeeContractEventName> {
  name: N;
  contract: "protocol-fee-contract";
  topics: readonly unknown[];
  data: ProtocolFeeContractEventPayloads[N];
}

const protocolFeeContractEventNames: ReadonlySet<string> = new Set(["FeeCollected", "MigratedToTreasury"]);

/** Decodes a `protocol-fee-contract` contract event, or returns `null` for events it does not know. */
export function decodeProtocolFeeContractEvent(
  event: RawContractEvent,
): ProtocolFeeContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !protocolFeeContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as ProtocolFeeContractDecodedEvent;
}

/** Payload types for every documented `referral-contract` event. */
export interface ReferralContractEventPayloads {
  "init": readonly unknown[];
  "ref_clm": ReferralContract.ReferralRewardsClaimed;
  "ref_dist": ReferralContract.ReferralRewardDistributed;
  "ref_rwd": ReferralContract.ReferralRewardAccrued;
  "tier_upg": ReferralContract.ReferralTierUpgraded;
}

export type ReferralContractEventName = keyof ReferralContractEventPayloads;

export interface ReferralContractDecodedEvent<N extends ReferralContractEventName = ReferralContractEventName> {
  name: N;
  contract: "referral-contract";
  topics: readonly unknown[];
  data: ReferralContractEventPayloads[N];
}

const referralContractEventNames: ReadonlySet<string> = new Set(["init", "ref_clm", "ref_dist", "ref_rwd", "tier_upg"]);

/** Decodes a `referral-contract` contract event, or returns `null` for events it does not know. */
export function decodeReferralContractEvent(
  event: RawContractEvent,
): ReferralContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !referralContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as ReferralContractDecodedEvent;
}

/** Payload types for every documented `reserve-contract` event. */
export interface ReserveContractEventPayloads {
  "ReserveAccrued": unknown;
  "ReserveDeployed": unknown;
}

export type ReserveContractEventName = keyof ReserveContractEventPayloads;

export interface ReserveContractDecodedEvent<N extends ReserveContractEventName = ReserveContractEventName> {
  name: N;
  contract: "reserve-contract";
  topics: readonly unknown[];
  data: ReserveContractEventPayloads[N];
}

const reserveContractEventNames: ReadonlySet<string> = new Set(["ReserveAccrued", "ReserveDeployed"]);

/** Decodes a `reserve-contract` contract event, or returns `null` for events it does not know. */
export function decodeReserveContractEvent(
  event: RawContractEvent,
): ReserveContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !reserveContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as ReserveContractDecodedEvent;
}

/** Payload types for every documented `safe-mode-contract` event. */
export interface SafeModeContractEventPayloads {
  "mode": readonly unknown[];
}

export type SafeModeContractEventName = keyof SafeModeContractEventPayloads;

export interface SafeModeContractDecodedEvent<N extends SafeModeContractEventName = SafeModeContractEventName> {
  name: N;
  contract: "safe-mode-contract";
  topics: readonly unknown[];
  data: SafeModeContractEventPayloads[N];
}

const safeModeContractEventNames: ReadonlySet<string> = new Set(["mode"]);

/** Decodes a `safe-mode-contract` contract event, or returns `null` for events it does not know. */
export function decodeSafeModeContractEvent(
  event: RawContractEvent,
): SafeModeContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !safeModeContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as SafeModeContractDecodedEvent;
}

/** Payload types for every documented `sealed-launch-auction` event. */
export interface SealedLaunchAuctionEventPayloads {
  "settled": readonly unknown[];
}

export type SealedLaunchAuctionEventName = keyof SealedLaunchAuctionEventPayloads;

export interface SealedLaunchAuctionDecodedEvent<N extends SealedLaunchAuctionEventName = SealedLaunchAuctionEventName> {
  name: N;
  contract: "sealed-launch-auction";
  topics: readonly unknown[];
  data: SealedLaunchAuctionEventPayloads[N];
}

const sealedLaunchAuctionEventNames: ReadonlySet<string> = new Set(["settled"]);

/** Decodes a `sealed-launch-auction` contract event, or returns `null` for events it does not know. */
export function decodeSealedLaunchAuctionEvent(
  event: RawContractEvent,
): SealedLaunchAuctionDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !sealedLaunchAuctionEventNames.has(decoded.name)) return null;
  return decoded as unknown as SealedLaunchAuctionDecodedEvent;
}

/** Payload types for every documented `signed-quote-execution` event. */
export interface SignedQuoteExecutionEventPayloads {
  "fees_set": readonly unknown[];
}

export type SignedQuoteExecutionEventName = keyof SignedQuoteExecutionEventPayloads;

export interface SignedQuoteExecutionDecodedEvent<N extends SignedQuoteExecutionEventName = SignedQuoteExecutionEventName> {
  name: N;
  contract: "signed-quote-execution";
  topics: readonly unknown[];
  data: SignedQuoteExecutionEventPayloads[N];
}

const signedQuoteExecutionEventNames: ReadonlySet<string> = new Set(["fees_set"]);

/** Decodes a `signed-quote-execution` contract event, or returns `null` for events it does not know. */
export function decodeSignedQuoteExecutionEvent(
  event: RawContractEvent,
): SignedQuoteExecutionDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !signedQuoteExecutionEventNames.has(decoded.name)) return null;
  return decoded as unknown as SignedQuoteExecutionDecodedEvent;
}

/** Payload types for every documented `social-metadata-contract` event. */
export interface SocialMetadataContractEventPayloads {
  "metadata": unknown;
}

export type SocialMetadataContractEventName = keyof SocialMetadataContractEventPayloads;

export interface SocialMetadataContractDecodedEvent<N extends SocialMetadataContractEventName = SocialMetadataContractEventName> {
  name: N;
  contract: "social-metadata-contract";
  topics: readonly unknown[];
  data: SocialMetadataContractEventPayloads[N];
}

const socialMetadataContractEventNames: ReadonlySet<string> = new Set(["metadata"]);

/** Decodes a `social-metadata-contract` contract event, or returns `null` for events it does not know. */
export function decodeSocialMetadataContractEvent(
  event: RawContractEvent,
): SocialMetadataContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !socialMetadataContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as SocialMetadataContractDecodedEvent;
}

/** Payload types for every documented `sponsored-transactions` event. */
export interface SponsoredTransactionsEventPayloads {
  "sponsor": readonly unknown[];
}

export type SponsoredTransactionsEventName = keyof SponsoredTransactionsEventPayloads;

export interface SponsoredTransactionsDecodedEvent<N extends SponsoredTransactionsEventName = SponsoredTransactionsEventName> {
  name: N;
  contract: "sponsored-transactions";
  topics: readonly unknown[];
  data: SponsoredTransactionsEventPayloads[N];
}

const sponsoredTransactionsEventNames: ReadonlySet<string> = new Set(["sponsor"]);

/** Decodes a `sponsored-transactions` contract event, or returns `null` for events it does not know. */
export function decodeSponsoredTransactionsEvent(
  event: RawContractEvent,
): SponsoredTransactionsDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !sponsoredTransactionsEventNames.has(decoded.name)) return null;
  return decoded as unknown as SponsoredTransactionsDecodedEvent;
}

/** Payload types for every documented `subscription-contract` event. */
export interface SubscriptionContractEventPayloads {
  "sub_crt": SubscriptionContract.SubscriptionCreated;
  "sub_ren": SubscriptionContract.SubscriptionRenewed;
}

export type SubscriptionContractEventName = keyof SubscriptionContractEventPayloads;

export interface SubscriptionContractDecodedEvent<N extends SubscriptionContractEventName = SubscriptionContractEventName> {
  name: N;
  contract: "subscription-contract";
  topics: readonly unknown[];
  data: SubscriptionContractEventPayloads[N];
}

const subscriptionContractEventNames: ReadonlySet<string> = new Set(["sub_crt", "sub_ren"]);

/** Decodes a `subscription-contract` contract event, or returns `null` for events it does not know. */
export function decodeSubscriptionContractEvent(
  event: RawContractEvent,
): SubscriptionContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !subscriptionContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as SubscriptionContractDecodedEvent;
}

/** Payload types for every documented `timelock` event. */
export interface TimelockEventPayloads {
  "ActionCancelled": readonly unknown[];
  "ActionExecuted": readonly unknown[];
  "ActionQueued": readonly unknown[];
}

export type TimelockEventName = keyof TimelockEventPayloads;

export interface TimelockDecodedEvent<N extends TimelockEventName = TimelockEventName> {
  name: N;
  contract: "timelock";
  topics: readonly unknown[];
  data: TimelockEventPayloads[N];
}

const timelockEventNames: ReadonlySet<string> = new Set(["ActionCancelled", "ActionExecuted", "ActionQueued"]);

/** Decodes a `timelock` contract event, or returns `null` for events it does not know. */
export function decodeTimelockEvent(
  event: RawContractEvent,
): TimelockDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !timelockEventNames.has(decoded.name)) return null;
  return decoded as unknown as TimelockDecodedEvent;
}

/** Payload types for every documented `treasury-contract` event. */
export interface TreasuryContractEventPayloads {
  "BalanceMigrated": unknown;
  "FeeCollected": readonly unknown[];
  "FeeDistributed": TreasuryContract.EpochDistribution;
  "FeeReceived": unknown;
  "LiabilityReleased": unknown;
  "LiabilityReserved": unknown;
}

export type TreasuryContractEventName = keyof TreasuryContractEventPayloads;

export interface TreasuryContractDecodedEvent<N extends TreasuryContractEventName = TreasuryContractEventName> {
  name: N;
  contract: "treasury-contract";
  topics: readonly unknown[];
  data: TreasuryContractEventPayloads[N];
}

const treasuryContractEventNames: ReadonlySet<string> = new Set(["BalanceMigrated", "FeeCollected", "FeeDistributed", "FeeReceived", "LiabilityReleased", "LiabilityReserved"]);

/** Decodes a `treasury-contract` contract event, or returns `null` for events it does not know. */
export function decodeTreasuryContractEvent(
  event: RawContractEvent,
): TreasuryContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !treasuryContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as TreasuryContractDecodedEvent;
}

/** Payload types for every documented `twap-oracle-contract` event. */
export interface TwapOracleContractEventPayloads {
  "TWAPUpdated": TwapOracleContract.TwapUpdatedEvent;
}

export type TwapOracleContractEventName = keyof TwapOracleContractEventPayloads;

export interface TwapOracleContractDecodedEvent<N extends TwapOracleContractEventName = TwapOracleContractEventName> {
  name: N;
  contract: "twap-oracle-contract";
  topics: readonly unknown[];
  data: TwapOracleContractEventPayloads[N];
}

const twapOracleContractEventNames: ReadonlySet<string> = new Set(["TWAPUpdated"]);

/** Decodes a `twap-oracle-contract` contract event, or returns `null` for events it does not know. */
export function decodeTwapOracleContractEvent(
  event: RawContractEvent,
): TwapOracleContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !twapOracleContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as TwapOracleContractDecodedEvent;
}

/** Payload types for every documented `vesting-contract` event. */
export interface VestingContractEventPayloads {
  "admin_accepted": unknown;
  "admin_proposed": readonly unknown[];
  "admin_rotated": readonly unknown[];
  "admin_transfer_cancelled": unknown;
  "vest_clm": VestingContract.VestClaimed;
  "vest_new": VestingContract.VestCreated;
}

export type VestingContractEventName = keyof VestingContractEventPayloads;

export interface VestingContractDecodedEvent<N extends VestingContractEventName = VestingContractEventName> {
  name: N;
  contract: "vesting-contract";
  topics: readonly unknown[];
  data: VestingContractEventPayloads[N];
}

const vestingContractEventNames: ReadonlySet<string> = new Set(["admin_accepted", "admin_proposed", "admin_rotated", "admin_transfer_cancelled", "vest_clm", "vest_new"]);

/** Decodes a `vesting-contract` contract event, or returns `null` for events it does not know. */
export function decodeVestingContractEvent(
  event: RawContractEvent,
): VestingContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !vestingContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as VestingContractDecodedEvent;
}

/** Payload types for every documented `vote-escrow-contract` event. */
export interface VoteEscrowContractEventPayloads {
  "extended": unknown;
  "locked": VoteEscrowContract.Lock;
  "withdraw": unknown;
}

export type VoteEscrowContractEventName = keyof VoteEscrowContractEventPayloads;

export interface VoteEscrowContractDecodedEvent<N extends VoteEscrowContractEventName = VoteEscrowContractEventName> {
  name: N;
  contract: "vote-escrow-contract";
  topics: readonly unknown[];
  data: VoteEscrowContractEventPayloads[N];
}

const voteEscrowContractEventNames: ReadonlySet<string> = new Set(["extended", "locked", "withdraw"]);

/** Decodes a `vote-escrow-contract` contract event, or returns `null` for events it does not know. */
export function decodeVoteEscrowContractEvent(
  event: RawContractEvent,
): VoteEscrowContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !voteEscrowContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as VoteEscrowContractDecodedEvent;
}
