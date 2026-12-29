// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: referral-contract
// Interface SHA-256: 4e78c56f644a6ae26cf9849a2eb1f5cf665b30383364febdc45b6764717719f2
// Regenerate with: ./scripts/generate-bindings.sh
import { Buffer } from "buffer";
import { Address } from "@stellar/stellar-sdk";
import {
  AssembledTransaction,
  Client as ContractClient,
  ClientOptions as ContractClientOptions,
  MethodOptions,
  Result,
  Spec as ContractSpec,
} from "@stellar/stellar-sdk/contract";
import type {
  u32,
  i32,
  u64,
  i64,
  u128,
  i128,
  u256,
  i256,
  Option,
  Timepoint,
  Duration,
} from "@stellar/stellar-sdk/contract";
export * from "@stellar/stellar-sdk";
export * as contract from "@stellar/stellar-sdk/contract";
export * as rpc from "@stellar/stellar-sdk/rpc";

if (typeof window !== "undefined") {
  //@ts-ignore Buffer exists
  window.Buffer = window.Buffer || Buffer;
}




export type DataKey = {tag: "FirstTradeStatus", values: readonly [string]} | {tag: "Referral", values: readonly [string]} | {tag: "RewardBalance", values: readonly [string]} | {tag: "Initialised", values: void} | {tag: "Admin", values: void} | {tag: "ReferrerVolume", values: readonly [string]} | {tag: "ReferrerTier", values: readonly [string]} | {tag: "ReferrerRewards", values: readonly [string]} | {tag: "TierConfig", values: readonly [ReferralTier]} | {tag: "PeriodPayout", values: readonly [string, u32]} | {tag: "PeriodCap", values: void} | {tag: "MaxReferralBps", values: void} | {tag: "PeriodLedgers", values: void} | {tag: "RewardEntry", values: readonly [string]} | {tag: "Treasury", values: void};


/**
 * Configuration for a referral tier.
 */
export interface TierConfig {
  reward_rate_bps: u32;
  threshold: i128;
}

/**
 * Referral tiers in ascending rank and reward rate.
 */
export enum ReferralTier {
  Bronze = 0,
  Silver = 1,
  Gold = 2,
}

export const ContractError = {
  1: {message:"AlreadyInitialised"},
  2: {message:"Unauthorized"},
  3: {message:"InvalidRate"},
  4: {message:"InvalidThreshold"},
  5: {message:"NotPositiveAmount"},
  6: {message:"ArithmeticOverflow"},
  7: {message:"NoRewardsPending"},
  8: {message:"SelfReferral"},
  9: {message:"ReferralAlreadyRegistered"},
  10: {message:"InvalidFeeAmount"},
  11: {message:"CyclicReferral"},
  12: {message:"InvalidReferralConfig"}
}


/**
 * Information about a referrer's current tier, cumulative volume, and next threshold.
 */
export interface ReferralTierInfo {
  next_threshold: Option<i128>;
  tier: ReferralTier;
  volume: i128;
}


/**
 * Event data payload emitted when a wallet's direct referrer is registered.
 */
export interface ReferralRegistered {
  referrer: string;
  wallet: string;
}


export interface ReferralRewardEntry {
  amount: i128;
  claim_by_ledger: u32;
}


/**
 * Event data payload emitted when a referrer's tier is upgraded.
 */
export interface ReferralTierUpgraded {
  new_tier: ReferralTier;
  old_tier: ReferralTier;
  referrer: string;
  reward_rate_bps: u32;
  volume: i128;
}


/**
 * Event data payload emitted when referral rewards are accrued.
 */
export interface ReferralRewardAccrued {
  amount: i128;
  referrer: string;
  reward_rate_bps: u32;
  tier: ReferralTier;
}


/**
 * Event data payload emitted when referred trade volume is recorded.
 */
export interface ReferralTradeRecorded {
  referrer: string;
  tier: ReferralTier;
  trade_volume: i128;
  /**
 * Cumulative volume after this trade.
 */
volume: i128;
}


/**
 * Event data payload emitted when referral rewards are claimed.
 */
export interface ReferralRewardsClaimed {
  amount: i128;
  referrer: string;
}


/**
 * Event data payload emitted when a tier configuration is set.
 */
export interface ReferralTierConfigured {
  reward_rate_bps: u32;
  threshold: i128;
  tier: ReferralTier;
}


/**
 * Event data payload emitted when cumulative referred volume is adjusted.
 */
export interface ReferralVolumeAdjusted {
  delta: i128;
  referrer: string;
  /**
 * Cumulative volume after the adjustment.
 */
volume: i128;
}


/**
 * Event data payload emitted when a referral reward is distributed to a chain level.
 */
export interface ReferralRewardDistributed {
  amount: i128;
  referrer: string;
  tier: u32;
}

export interface Client {
  /**
   * Construct and simulate a init transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the referral contract.
   *
   * # Errors
   *
   * - `ContractError::AlreadyInitialised`
   */
  init: (options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the contract admin, if configured.
   */
  get_admin: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a set_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets or updates the contract admin.
   */
  set_admin: ({new_admin}: {new_admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a on_swap_fee transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Accrue 40%, 20%, and 10% of the referral fee allocation to tiers 1-3.
   *
   * # Authorization
   *
   * `wallet` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::InvalidFeeAmount`
   * - `ContractError::ArithmeticOverflow`
   */
  on_swap_fee: ({wallet, fee_amount}: {wallet: string, fee_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a record_trade transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records trade volume for a referrer, upgrading the tier if a threshold is crossed.
   * Emits ReferralTierUpgraded when an upgrade occurs.
   *
   * # Errors
   *
   * - `ContractError::NotPositiveAmount`
   * - `ContractError::ArithmeticOverflow`
   */
  record_trade: ({referrer, trade_volume}: {referrer: string, trade_volume: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<ReferralTier>>>

  /**
   * Construct and simulate a accrue_reward transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Accrues referral reward from a fee amount based on the referrer's current tier rate.
   *
   * # Errors
   *
   * - `ContractError::NotPositiveAmount`
   * - `ContractError::ArithmeticOverflow`
   */
  accrue_reward: ({referrer, fee_amount}: {referrer: string, fee_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a adjust_volume transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Adjusts cumulative volume (e.g. For trade cancellation/refunds).
   * Guarantees ratchet-only behavior: Tiers NEVER downgrade regardless of volume drop.
   *
   * # Errors
   *
   * - `ContractError::ArithmeticOverflow`
   * - `ContractError::NotPositiveAmount`
   */
  adjust_volume: ({referrer, delta}: {referrer: string, delta: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<ReferralTierInfo>>>

  /**
   * Construct and simulate a sweep_expired transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Reserved for sweeping referral rewards whose claim window has passed. The storage layout
   * keeps no index of reward entries, so for now it only checks the admin and always returns 0.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::Unauthorized`
   */
  sweep_expired: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a claim_referral transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Claims the pending referral reward of `referrer` and returns the amount. Returns 0 when
   * nothing is claimable.
   *
   * # Authorization
   *
   * `referrer` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::NoRewardsPending`
   *
   * # Events
   *
   * Emits `ref_clm`.
   */
  claim_referral: ({referrer}: {referrer: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a referral_chain transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the chain of referrers above `user`, nearest first. Same result as
   * `get_referral_chain`.
   */
  referral_chain: ({user}: {user: string}, options?: MethodOptions) => Promise<AssembledTransaction<Array<string>>>

  /**
   * Construct and simulate a get_initialised transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns true if the contract has been initialised.
   */
  get_initialised: (options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a get_tier_config transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the configuration for a given tier.
   */
  get_tier_config: ({tier}: {tier: ReferralTier}, options?: MethodOptions) => Promise<AssembledTransaction<TierConfig>>

  /**
   * Construct and simulate a init_with_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the referral contract with a designated admin.
   */
  init_with_admin: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a pending_rewards transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the unclaimed referral reward of `referrer`, or 0 once its claim window has passed.
   */
  pending_rewards: ({referrer}: {referrer: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a set_tier_config transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configures the volume threshold and reward rate bps for a tier.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::Unauthorized`
   * - `ContractError::InvalidThreshold`
   * - `ContractError::InvalidRate`
   */
  set_tier_config: ({admin, tier, threshold, reward_rate_bps}: {admin: string, tier: ReferralTier, threshold: i128, reward_rate_bps: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a calculate_reward transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Calculates the potential reward for a given fee amount using the referrer's current tier rate.
   */
  calculate_reward: ({referrer, fee_amount}: {referrer: string, fee_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_referral_tier transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns a referrer's current tier, cumulative volume, and next tier threshold.
   * Tiers are ratchet-only and never downgrade.
   */
  get_referral_tier: ({referrer}: {referrer: string}, options?: MethodOptions) => Promise<AssembledTransaction<ReferralTierInfo>>

  /**
   * Construct and simulate a register_referral transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Register a wallet's immutable direct referrer.
   *
   * # Authorization
   *
   * `wallet` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::SelfReferral`
   * - `ContractError::CyclicReferral`
   * - `ContractError::ReferralAlreadyRegistered`
   */
  register_referral: ({wallet, referrer}: {wallet: string, referrer: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a register_referrer transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Alias for immutable referrer registration.
   *
   * # Authorization
   *
   * `user` must authorize the call.
   */
  register_referrer: ({user, referrer}: {user: string, referrer: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_referral_chain transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the direct referrer followed by up to two successive referrers.
   */
  get_referral_chain: ({wallet}: {wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<Array<string>>>

  /**
   * Construct and simulate a get_reward_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns a referrer's total accrued reward allocation.
   */
  get_reward_balance: ({referrer}: {referrer: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_tier_threshold transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the volume threshold for a given tier.
   */
  get_tier_threshold: ({tier}: {tier: ReferralTier}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a record_first_trade transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns true if it was indeed the first trade (and records it as true now).
   */
  record_first_trade: ({wallet}: {wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a distribute_referral transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Distribute a bounded multi-level referral pool for a trade.
   *
   * # Errors
   *
   * - `ContractError::InvalidFeeAmount`
   * - `ContractError::ArithmeticOverflow`
   */
  distribute_referral: ({wallet, trade_fee}: {wallet: string, trade_fee: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_referrer_volume transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the cumulative referred trade volume for a referrer.
   */
  get_referrer_volume: ({referrer}: {referrer: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a record_trade_volume transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Convenience alias for record_trade.
   */
  record_trade_volume: ({referrer, trade_volume}: {referrer: string, trade_volume: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<ReferralTier>>>

  /**
   * Construct and simulate a get_referral_earnings transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns accumulated referral rewards for a referrer.
   */
  get_referral_earnings: ({referrer}: {referrer: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a accrue_referral_reward transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records trade volume and accrues the referral fee in a single atomic call.
   */
  accrue_referral_reward: ({referrer, trade_volume, fee_amount}: {referrer: string, trade_volume: i128, fee_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a claim_referral_rewards transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Referrer claims all accumulated rewards, resetting the pending balance to 0.
   *
   * # Authorization
   *
   * `referrer` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::NoRewardsPending`
   */
  claim_referral_rewards: ({referrer}: {referrer: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_tier_reward_rate_bps transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the reward rate bps for a given tier.
   */
  get_tier_reward_rate_bps: ({tier}: {tier: ReferralTier}, options?: MethodOptions) => Promise<AssembledTransaction<u32>>

}
export class Client extends ContractClient {
  static async deploy<T = Client>(
    /** Options for initializing a Client as well as for calling a method, with extras specific to deploying. */
    options: MethodOptions &
      Omit<ContractClientOptions, "contractId"> & {
        /** The hash of the Wasm blob, which must already be installed on-chain. */
        wasmHash: Buffer | string;
        /** Salt used to generate the contract's ID. Passed through to {@link Operation.createCustomContract}. Default: random. */
        salt?: Buffer | Uint8Array;
        /** The format used to decode `wasmHash`, if it's provided as a string. */
        format?: "hex" | "base64";
      }
  ): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(null, options)
  }
  constructor(public readonly options: ContractClientOptions) {
    super(
      new ContractSpec([ "AAAAAAAAAFNJbml0aWFsaXplcyB0aGUgcmVmZXJyYWwgY29udHJhY3QuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6QWxyZWFkeUluaXRpYWxpc2VkYAAAAAAEaW5pdAAAAAAAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAACpSZXR1cm5zIHRoZSBjb250cmFjdCBhZG1pbiwgaWYgY29uZmlndXJlZC4AAAAAAAlnZXRfYWRtaW4AAAAAAAAAAAAAAQAAA+gAAAAT",
        "AAAAAAAAACNTZXRzIG9yIHVwZGF0ZXMgdGhlIGNvbnRyYWN0IGFkbWluLgAAAAAJc2V0X2FkbWluAAAAAAAAAQAAAAAAAAAJbmV3X2FkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAADwAAAAEAAAAAAAAAEEZpcnN0VHJhZGVTdGF0dXMAAAABAAAAEwAAAAEAAAAAAAAACFJlZmVycmFsAAAAAQAAABMAAAABAAAAAAAAAA1SZXdhcmRCYWxhbmNlAAAAAAAAAQAAABMAAAAAAAAAAAAAAAtJbml0aWFsaXNlZAAAAAAAAAAAAAAAAAVBZG1pbgAAAAAAAAEAAAAAAAAADlJlZmVycmVyVm9sdW1lAAAAAAABAAAAEwAAAAEAAAAAAAAADFJlZmVycmVyVGllcgAAAAEAAAATAAAAAQAAAAAAAAAPUmVmZXJyZXJSZXdhcmRzAAAAAAEAAAATAAAAAQAAAAAAAAAKVGllckNvbmZpZwAAAAAAAQAAB9AAAAAMUmVmZXJyYWxUaWVyAAAAAQAAAAAAAAAMUGVyaW9kUGF5b3V0AAAAAgAAABMAAAAEAAAAAAAAAAAAAAAJUGVyaW9kQ2FwAAAAAAAAAAAAAAAAAAAOTWF4UmVmZXJyYWxCcHMAAAAAAAAAAAAAAAAADVBlcmlvZExlZGdlcnMAAAAAAAABAAAAAAAAAAtSZXdhcmRFbnRyeQAAAAABAAAAEwAAAAAAAAAAAAAACFRyZWFzdXJ5",
        "AAAAAAAAAM5BY2NydWUgNDAlLCAyMCUsIGFuZCAxMCUgb2YgdGhlIHJlZmVycmFsIGZlZSBhbGxvY2F0aW9uIHRvIHRpZXJzIDEtMy4KCiMgQXV0aG9yaXphdGlvbgoKYHdhbGxldGAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6SW52YWxpZEZlZUFtb3VudGAKLSBgQ29udHJhY3RFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAAAAAAAC29uX3N3YXBfZmVlAAAAAAIAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAKZmVlX2Ftb3VudAAAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAANtSZWNvcmRzIHRyYWRlIHZvbHVtZSBmb3IgYSByZWZlcnJlciwgdXBncmFkaW5nIHRoZSB0aWVyIGlmIGEgdGhyZXNob2xkIGlzIGNyb3NzZWQuCkVtaXRzIFJlZmVycmFsVGllclVwZ3JhZGVkIHdoZW4gYW4gdXBncmFkZSBvY2N1cnMuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6Tm90UG9zaXRpdmVBbW91bnRgCi0gYENvbnRyYWN0RXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AAAAAADHJlY29yZF90cmFkZQAAAAIAAAAAAAAACHJlZmVycmVyAAAAEwAAAAAAAAAMdHJhZGVfdm9sdW1lAAAACwAAAAEAAAPpAAAH0AAAAAxSZWZlcnJhbFRpZXIAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAQAAACJDb25maWd1cmF0aW9uIGZvciBhIHJlZmVycmFsIHRpZXIuAAAAAAAAAAAAClRpZXJDb25maWcAAAAAAAIAAAAAAAAAD3Jld2FyZF9yYXRlX2JwcwAAAAAEAAAAAAAAAAl0aHJlc2hvbGQAAAAAAAAL",
        "AAAAAAAAAKpBY2NydWVzIHJlZmVycmFsIHJld2FyZCBmcm9tIGEgZmVlIGFtb3VudCBiYXNlZCBvbiB0aGUgcmVmZXJyZXIncyBjdXJyZW50IHRpZXIgcmF0ZS4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpOb3RQb3NpdGl2ZUFtb3VudGAKLSBgQ29udHJhY3RFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAAAAAAADWFjY3J1ZV9yZXdhcmQAAAAAAAACAAAAAAAAAAhyZWZlcnJlcgAAABMAAAAAAAAACmZlZV9hbW91bnQAAAAAAAsAAAABAAAD6QAAAAsAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAOlBZGp1c3RzIGN1bXVsYXRpdmUgdm9sdW1lIChlLmcuIEZvciB0cmFkZSBjYW5jZWxsYXRpb24vcmVmdW5kcykuCkd1YXJhbnRlZXMgcmF0Y2hldC1vbmx5IGJlaGF2aW9yOiBUaWVycyBORVZFUiBkb3duZ3JhZGUgcmVnYXJkbGVzcyBvZiB2b2x1bWUgZHJvcC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgCi0gYENvbnRyYWN0RXJyb3I6Ok5vdFBvc2l0aXZlQW1vdW50YAAAAAAAAA1hZGp1c3Rfdm9sdW1lAAAAAAAAAgAAAAAAAAAIcmVmZXJyZXIAAAATAAAAAAAAAAVkZWx0YQAAAAAAAAsAAAABAAAD6QAAB9AAAAAQUmVmZXJyYWxUaWVySW5mbwAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAARJSZXNlcnZlZCBmb3Igc3dlZXBpbmcgcmVmZXJyYWwgcmV3YXJkcyB3aG9zZSBjbGFpbSB3aW5kb3cgaGFzIHBhc3NlZC4gVGhlIHN0b3JhZ2UgbGF5b3V0CmtlZXBzIG5vIGluZGV4IG9mIHJld2FyZCBlbnRyaWVzLCBzbyBmb3Igbm93IGl0IG9ubHkgY2hlY2tzIHRoZSBhZG1pbiBhbmQgYWx3YXlzIHJldHVybnMgMC4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpVbmF1dGhvcml6ZWRgAAAAAAANc3dlZXBfZXhwaXJlZAAAAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAO5DbGFpbXMgdGhlIHBlbmRpbmcgcmVmZXJyYWwgcmV3YXJkIG9mIGByZWZlcnJlcmAgYW5kIHJldHVybnMgdGhlIGFtb3VudC4gUmV0dXJucyAwIHdoZW4Kbm90aGluZyBpcyBjbGFpbWFibGUuCgojIEF1dGhvcml6YXRpb24KCmByZWZlcnJlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6Tm9SZXdhcmRzUGVuZGluZ2AKCiMgRXZlbnRzCgpFbWl0cyBgcmVmX2NsbWAuAAAAAAAOY2xhaW1fcmVmZXJyYWwAAAAAAAEAAAAAAAAACHJlZmVycmVyAAAAEwAAAAEAAAPpAAAACwAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAGBSZXR1cm5zIHRoZSBjaGFpbiBvZiByZWZlcnJlcnMgYWJvdmUgYHVzZXJgLCBuZWFyZXN0IGZpcnN0LiBTYW1lIHJlc3VsdCBhcwpgZ2V0X3JlZmVycmFsX2NoYWluYC4AAAAOcmVmZXJyYWxfY2hhaW4AAAAAAAEAAAAAAAAABHVzZXIAAAATAAAAAQAAA+oAAAAT",
        "AAAAAwAAADFSZWZlcnJhbCB0aWVycyBpbiBhc2NlbmRpbmcgcmFuayBhbmQgcmV3YXJkIHJhdGUuAAAAAAAAAAAAAAxSZWZlcnJhbFRpZXIAAAADAAAAAAAAAAZCcm9uemUAAAAAAAAAAAAAAAAABlNpbHZlcgAAAAAAAQAAAAAAAAAER29sZAAAAAI=",
        "AAAAAAAAADJSZXR1cm5zIHRydWUgaWYgdGhlIGNvbnRyYWN0IGhhcyBiZWVuIGluaXRpYWxpc2VkLgAAAAAAD2dldF9pbml0aWFsaXNlZAAAAAAAAAAAAQAAAAE=",
        "AAAAAAAAACtSZXR1cm5zIHRoZSBjb25maWd1cmF0aW9uIGZvciBhIGdpdmVuIHRpZXIuAAAAAA9nZXRfdGllcl9jb25maWcAAAAAAQAAAAAAAAAEdGllcgAAB9AAAAAMUmVmZXJyYWxUaWVyAAAAAQAAB9AAAAAKVGllckNvbmZpZwAA",
        "AAAAAAAAADpJbml0aWFsaXplcyB0aGUgcmVmZXJyYWwgY29udHJhY3Qgd2l0aCBhIGRlc2lnbmF0ZWQgYWRtaW4uAAAAAAAPaW5pdF93aXRoX2FkbWluAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAFtSZXR1cm5zIHRoZSB1bmNsYWltZWQgcmVmZXJyYWwgcmV3YXJkIG9mIGByZWZlcnJlcmAsIG9yIDAgb25jZSBpdHMgY2xhaW0gd2luZG93IGhhcyBwYXNzZWQuAAAAAA9wZW5kaW5nX3Jld2FyZHMAAAAAAQAAAAAAAAAIcmVmZXJyZXIAAAATAAAAAQAAAAs=",
        "AAAAAAAAAOBDb25maWd1cmVzIHRoZSB2b2x1bWUgdGhyZXNob2xkIGFuZCByZXdhcmQgcmF0ZSBicHMgZm9yIGEgdGllci4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYENvbnRyYWN0RXJyb3I6OkludmFsaWRUaHJlc2hvbGRgCi0gYENvbnRyYWN0RXJyb3I6OkludmFsaWRSYXRlYAAAAA9zZXRfdGllcl9jb25maWcAAAAABAAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAR0aWVyAAAH0AAAAAxSZWZlcnJhbFRpZXIAAAAAAAAACXRocmVzaG9sZAAAAAAAAAsAAAAAAAAAD3Jld2FyZF9yYXRlX2JwcwAAAAAEAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAABAAAAAAAAAAAAAAADUNvbnRyYWN0RXJyb3IAAAAAAAAMAAAAAAAAABJBbHJlYWR5SW5pdGlhbGlzZWQAAAAAAAEAAAAAAAAADFVuYXV0aG9yaXplZAAAAAIAAAAAAAAAC0ludmFsaWRSYXRlAAAAAAMAAAAAAAAAEEludmFsaWRUaHJlc2hvbGQAAAAEAAAAAAAAABFOb3RQb3NpdGl2ZUFtb3VudAAAAAAAAAUAAAAAAAAAEkFyaXRobWV0aWNPdmVyZmxvdwAAAAAABgAAAAAAAAAQTm9SZXdhcmRzUGVuZGluZwAAAAcAAAAAAAAADFNlbGZSZWZlcnJhbAAAAAgAAAAAAAAAGVJlZmVycmFsQWxyZWFkeVJlZ2lzdGVyZWQAAAAAAAAJAAAAAAAAABBJbnZhbGlkRmVlQW1vdW50AAAACgAAAAAAAAAOQ3ljbGljUmVmZXJyYWwAAAAAAAsAAAAAAAAAFUludmFsaWRSZWZlcnJhbENvbmZpZwAAAAAAAAw=",
        "AAAAAAAAAF5DYWxjdWxhdGVzIHRoZSBwb3RlbnRpYWwgcmV3YXJkIGZvciBhIGdpdmVuIGZlZSBhbW91bnQgdXNpbmcgdGhlIHJlZmVycmVyJ3MgY3VycmVudCB0aWVyIHJhdGUuAAAAAAAQY2FsY3VsYXRlX3Jld2FyZAAAAAIAAAAAAAAACHJlZmVycmVyAAAAEwAAAAAAAAAKZmVlX2Ftb3VudAAAAAAACwAAAAEAAAAL",
        "AAAAAAAAAHpSZXR1cm5zIGEgcmVmZXJyZXIncyBjdXJyZW50IHRpZXIsIGN1bXVsYXRpdmUgdm9sdW1lLCBhbmQgbmV4dCB0aWVyIHRocmVzaG9sZC4KVGllcnMgYXJlIHJhdGNoZXQtb25seSBhbmQgbmV2ZXIgZG93bmdyYWRlLgAAAAAAEWdldF9yZWZlcnJhbF90aWVyAAAAAAAAAQAAAAAAAAAIcmVmZXJyZXIAAAATAAAAAQAAB9AAAAAQUmVmZXJyYWxUaWVySW5mbw==",
        "AAAAAAAAANxSZWdpc3RlciBhIHdhbGxldCdzIGltbXV0YWJsZSBkaXJlY3QgcmVmZXJyZXIuCgojIEF1dGhvcml6YXRpb24KCmB3YWxsZXRgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OlNlbGZSZWZlcnJhbGAKLSBgQ29udHJhY3RFcnJvcjo6Q3ljbGljUmVmZXJyYWxgCi0gYENvbnRyYWN0RXJyb3I6OlJlZmVycmFsQWxyZWFkeVJlZ2lzdGVyZWRgAAAAEXJlZ2lzdGVyX3JlZmVycmFsAAAAAAAAAgAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAAAAAAhyZWZlcnJlcgAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAAFxBbGlhcyBmb3IgaW1tdXRhYmxlIHJlZmVycmVyIHJlZ2lzdHJhdGlvbi4KCiMgQXV0aG9yaXphdGlvbgoKYHVzZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgAAABFyZWdpc3Rlcl9yZWZlcnJlcgAAAAAAAAIAAAAAAAAABHVzZXIAAAATAAAAAAAAAAhyZWZlcnJlcgAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAAEdSZXR1cm5zIHRoZSBkaXJlY3QgcmVmZXJyZXIgZm9sbG93ZWQgYnkgdXAgdG8gdHdvIHN1Y2Nlc3NpdmUgcmVmZXJyZXJzLgAAAAASZ2V0X3JlZmVycmFsX2NoYWluAAAAAAABAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAABAAAD6gAAABM=",
        "AAAAAAAAADVSZXR1cm5zIGEgcmVmZXJyZXIncyB0b3RhbCBhY2NydWVkIHJld2FyZCBhbGxvY2F0aW9uLgAAAAAAABJnZXRfcmV3YXJkX2JhbGFuY2UAAAAAAAEAAAAAAAAACHJlZmVycmVyAAAAEwAAAAEAAAAL",
        "AAAAAAAAAC5SZXR1cm5zIHRoZSB2b2x1bWUgdGhyZXNob2xkIGZvciBhIGdpdmVuIHRpZXIuAAAAAAASZ2V0X3RpZXJfdGhyZXNob2xkAAAAAAABAAAAAAAAAAR0aWVyAAAH0AAAAAxSZWZlcnJhbFRpZXIAAAABAAAACw==",
        "AAAAAAAAAEtSZXR1cm5zIHRydWUgaWYgaXQgd2FzIGluZGVlZCB0aGUgZmlyc3QgdHJhZGUgKGFuZCByZWNvcmRzIGl0IGFzIHRydWUgbm93KS4AAAAAEnJlY29yZF9maXJzdF90cmFkZQAAAAAAAQAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAQAAAAE=",
        "AAAAAQAAAFNJbmZvcm1hdGlvbiBhYm91dCBhIHJlZmVycmVyJ3MgY3VycmVudCB0aWVyLCBjdW11bGF0aXZlIHZvbHVtZSwgYW5kIG5leHQgdGhyZXNob2xkLgAAAAAAAAAAEFJlZmVycmFsVGllckluZm8AAAADAAAAAAAAAA5uZXh0X3RocmVzaG9sZAAAAAAD6AAAAAsAAAAAAAAABHRpZXIAAAfQAAAADFJlZmVycmFsVGllcgAAAAAAAAAGdm9sdW1lAAAAAAAL",
        "AAAAAAAAAJBEaXN0cmlidXRlIGEgYm91bmRlZCBtdWx0aS1sZXZlbCByZWZlcnJhbCBwb29sIGZvciBhIHRyYWRlLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkludmFsaWRGZWVBbW91bnRgCi0gYENvbnRyYWN0RXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AAAAATZGlzdHJpYnV0ZV9yZWZlcnJhbAAAAAACAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAACXRyYWRlX2ZlZQAAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAADxSZXR1cm5zIHRoZSBjdW11bGF0aXZlIHJlZmVycmVkIHRyYWRlIHZvbHVtZSBmb3IgYSByZWZlcnJlci4AAAATZ2V0X3JlZmVycmVyX3ZvbHVtZQAAAAABAAAAAAAAAAhyZWZlcnJlcgAAABMAAAABAAAACw==",
        "AAAAAAAAACNDb252ZW5pZW5jZSBhbGlhcyBmb3IgcmVjb3JkX3RyYWRlLgAAAAATcmVjb3JkX3RyYWRlX3ZvbHVtZQAAAAACAAAAAAAAAAhyZWZlcnJlcgAAABMAAAAAAAAADHRyYWRlX3ZvbHVtZQAAAAsAAAABAAAD6QAAB9AAAAAMUmVmZXJyYWxUaWVyAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAQAAAElFdmVudCBkYXRhIHBheWxvYWQgZW1pdHRlZCB3aGVuIGEgd2FsbGV0J3MgZGlyZWN0IHJlZmVycmVyIGlzIHJlZ2lzdGVyZWQuAAAAAAAAAAAAABJSZWZlcnJhbFJlZ2lzdGVyZWQAAAAAAAIAAAAAAAAACHJlZmVycmVyAAAAEwAAAAAAAAAGd2FsbGV0AAAAAAAT",
        "AAAAAAAAADRSZXR1cm5zIGFjY3VtdWxhdGVkIHJlZmVycmFsIHJld2FyZHMgZm9yIGEgcmVmZXJyZXIuAAAAFWdldF9yZWZlcnJhbF9lYXJuaW5ncwAAAAAAAAEAAAAAAAAACHJlZmVycmVyAAAAEwAAAAEAAAAL",
        "AAAAAQAAAAAAAAAAAAAAE1JlZmVycmFsUmV3YXJkRW50cnkAAAAAAgAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAA9jbGFpbV9ieV9sZWRnZXIAAAAABA==",
        "AAAAAAAAAEpSZWNvcmRzIHRyYWRlIHZvbHVtZSBhbmQgYWNjcnVlcyB0aGUgcmVmZXJyYWwgZmVlIGluIGEgc2luZ2xlIGF0b21pYyBjYWxsLgAAAAAAFmFjY3J1ZV9yZWZlcnJhbF9yZXdhcmQAAAAAAAMAAAAAAAAACHJlZmVycmVyAAAAEwAAAAAAAAAMdHJhZGVfdm9sdW1lAAAACwAAAAAAAAAKZmVlX2Ftb3VudAAAAAAACwAAAAEAAAPpAAAACwAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAALFSZWZlcnJlciBjbGFpbXMgYWxsIGFjY3VtdWxhdGVkIHJld2FyZHMsIHJlc2V0dGluZyB0aGUgcGVuZGluZyBiYWxhbmNlIHRvIDAuCgojIEF1dGhvcml6YXRpb24KCmByZWZlcnJlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6Tm9SZXdhcmRzUGVuZGluZ2AAAAAAAAAWY2xhaW1fcmVmZXJyYWxfcmV3YXJkcwAAAAAAAQAAAAAAAAAIcmVmZXJyZXIAAAATAAAAAQAAA+kAAAALAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAQAAAD5FdmVudCBkYXRhIHBheWxvYWQgZW1pdHRlZCB3aGVuIGEgcmVmZXJyZXIncyB0aWVyIGlzIHVwZ3JhZGVkLgAAAAAAAAAAABRSZWZlcnJhbFRpZXJVcGdyYWRlZAAAAAUAAAAAAAAACG5ld190aWVyAAAH0AAAAAxSZWZlcnJhbFRpZXIAAAAAAAAACG9sZF90aWVyAAAH0AAAAAxSZWZlcnJhbFRpZXIAAAAAAAAACHJlZmVycmVyAAAAEwAAAAAAAAAPcmV3YXJkX3JhdGVfYnBzAAAAAAQAAAAAAAAABnZvbHVtZQAAAAAACw==",
        "AAAAAQAAAD1FdmVudCBkYXRhIHBheWxvYWQgZW1pdHRlZCB3aGVuIHJlZmVycmFsIHJld2FyZHMgYXJlIGFjY3J1ZWQuAAAAAAAAAAAAABVSZWZlcnJhbFJld2FyZEFjY3J1ZWQAAAAAAAAEAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAACHJlZmVycmVyAAAAEwAAAAAAAAAPcmV3YXJkX3JhdGVfYnBzAAAAAAQAAAAAAAAABHRpZXIAAAfQAAAADFJlZmVycmFsVGllcg==",
        "AAAAAQAAAEJFdmVudCBkYXRhIHBheWxvYWQgZW1pdHRlZCB3aGVuIHJlZmVycmVkIHRyYWRlIHZvbHVtZSBpcyByZWNvcmRlZC4AAAAAAAAAAAAVUmVmZXJyYWxUcmFkZVJlY29yZGVkAAAAAAAABAAAAAAAAAAIcmVmZXJyZXIAAAATAAAAAAAAAAR0aWVyAAAH0AAAAAxSZWZlcnJhbFRpZXIAAAAAAAAADHRyYWRlX3ZvbHVtZQAAAAsAAAAjQ3VtdWxhdGl2ZSB2b2x1bWUgYWZ0ZXIgdGhpcyB0cmFkZS4AAAAABnZvbHVtZQAAAAAACw==",
        "AAAAAAAAAC1SZXR1cm5zIHRoZSByZXdhcmQgcmF0ZSBicHMgZm9yIGEgZ2l2ZW4gdGllci4AAAAAAAAYZ2V0X3RpZXJfcmV3YXJkX3JhdGVfYnBzAAAAAQAAAAAAAAAEdGllcgAAB9AAAAAMUmVmZXJyYWxUaWVyAAAAAQAAAAQ=",
        "AAAAAQAAAD1FdmVudCBkYXRhIHBheWxvYWQgZW1pdHRlZCB3aGVuIHJlZmVycmFsIHJld2FyZHMgYXJlIGNsYWltZWQuAAAAAAAAAAAAABZSZWZlcnJhbFJld2FyZHNDbGFpbWVkAAAAAAACAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAACHJlZmVycmVyAAAAEw==",
        "AAAAAQAAADxFdmVudCBkYXRhIHBheWxvYWQgZW1pdHRlZCB3aGVuIGEgdGllciBjb25maWd1cmF0aW9uIGlzIHNldC4AAAAAAAAAFlJlZmVycmFsVGllckNvbmZpZ3VyZWQAAAAAAAMAAAAAAAAAD3Jld2FyZF9yYXRlX2JwcwAAAAAEAAAAAAAAAAl0aHJlc2hvbGQAAAAAAAALAAAAAAAAAAR0aWVyAAAH0AAAAAxSZWZlcnJhbFRpZXI=",
        "AAAAAQAAAEdFdmVudCBkYXRhIHBheWxvYWQgZW1pdHRlZCB3aGVuIGN1bXVsYXRpdmUgcmVmZXJyZWQgdm9sdW1lIGlzIGFkanVzdGVkLgAAAAAAAAAAFlJlZmVycmFsVm9sdW1lQWRqdXN0ZWQAAAAAAAMAAAAAAAAABWRlbHRhAAAAAAAACwAAAAAAAAAIcmVmZXJyZXIAAAATAAAAJ0N1bXVsYXRpdmUgdm9sdW1lIGFmdGVyIHRoZSBhZGp1c3RtZW50LgAAAAAGdm9sdW1lAAAAAAAL",
        "AAAAAQAAAFJFdmVudCBkYXRhIHBheWxvYWQgZW1pdHRlZCB3aGVuIGEgcmVmZXJyYWwgcmV3YXJkIGlzIGRpc3RyaWJ1dGVkIHRvIGEgY2hhaW4gbGV2ZWwuAAAAAAAAAAAAGVJlZmVycmFsUmV3YXJkRGlzdHJpYnV0ZWQAAAAAAAADAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAACHJlZmVycmVyAAAAEwAAAAAAAAAEdGllcgAAAAQ=" ]),
      options
    )
  }
  public readonly fromJSON = {
    init: this.txFromJSON<Result<void>>,
        get_admin: this.txFromJSON<Option<string>>,
        set_admin: this.txFromJSON<Result<void>>,
        on_swap_fee: this.txFromJSON<Result<void>>,
        record_trade: this.txFromJSON<Result<ReferralTier>>,
        accrue_reward: this.txFromJSON<Result<i128>>,
        adjust_volume: this.txFromJSON<Result<ReferralTierInfo>>,
        sweep_expired: this.txFromJSON<Result<i128>>,
        claim_referral: this.txFromJSON<Result<i128>>,
        referral_chain: this.txFromJSON<Array<string>>,
        get_initialised: this.txFromJSON<boolean>,
        get_tier_config: this.txFromJSON<TierConfig>,
        init_with_admin: this.txFromJSON<Result<void>>,
        pending_rewards: this.txFromJSON<i128>,
        set_tier_config: this.txFromJSON<Result<void>>,
        calculate_reward: this.txFromJSON<i128>,
        get_referral_tier: this.txFromJSON<ReferralTierInfo>,
        register_referral: this.txFromJSON<Result<void>>,
        register_referrer: this.txFromJSON<Result<void>>,
        get_referral_chain: this.txFromJSON<Array<string>>,
        get_reward_balance: this.txFromJSON<i128>,
        get_tier_threshold: this.txFromJSON<i128>,
        record_first_trade: this.txFromJSON<boolean>,
        distribute_referral: this.txFromJSON<Result<void>>,
        get_referrer_volume: this.txFromJSON<i128>,
        record_trade_volume: this.txFromJSON<Result<ReferralTier>>,
        get_referral_earnings: this.txFromJSON<i128>,
        accrue_referral_reward: this.txFromJSON<Result<i128>>,
        claim_referral_rewards: this.txFromJSON<Result<i128>>,
        get_tier_reward_rate_bps: this.txFromJSON<u32>
  }
}