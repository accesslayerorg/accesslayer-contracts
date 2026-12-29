// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: keeper-registry
// Interface SHA-256: 31d72082c6d67514eef1b5718be3a52011fd72e8901c94ad06b10ff3a3e32aa9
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





export interface KeeperStats {
  active_bond: i128;
  deregister_at: Option<u32>;
  failed_submissions: u64;
  slashed_amount: i128;
  successful_actions: u64;
}


export interface KeeperRecord {
  bond: i128;
  /**
 * Ledger at which the keeper stops being active. `None` while active.
 */
deregister_at: Option<u32>;
  failed_submissions: u64;
  last_period: u64;
  period_successes: u64;
  registered_at: u32;
  slashed: i128;
  successful_actions: u64;
}


export interface KeeperActionEvent {
  failed_submissions: u64;
  period: u64;
  success: boolean;
  successful_actions: u64;
}


export interface KeeperOnlySetEvent {
  enabled: boolean;
  exclusive_until: u32;
}


export interface KeeperSlashedEvent {
  amount: i128;
  evidence_hash: Buffer;
  removed: boolean;
}


export interface RewardsFundedEvent {
  amount: i128;
  /**
 * Reward pool balance after funding.
 */
pool: i128;
}

export const KeeperRegistryError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"InvalidAmount"},
  5: {message:"BondTooLow"},
  6: {message:"AlreadyRegistered"},
  7: {message:"NotRegistered"},
  8: {message:"UnbondingInProgress"},
  9: {message:"UnbondingNotReady"},
  10: {message:"InsufficientBond"},
  11: {message:"NoRewardPool"},
  12: {message:"NoSuccessfulActions"},
  13: {message:"AlreadyRewarded"},
  14: {message:"ArithmeticOverflow"},
  15: {message:"InvalidConfiguration"},
  16: {message:"UnsupportedToken"}
}


export interface KeeperRewardedEvent {
  amount: i128;
  period: u64;
  successful_actions: u64;
}


export interface PeriodAdvancedEvent {
  period: u64;
}


export interface KeeperUnbondingEvent {
  /**
 * Remaining bond (bond minus slashed) held until finalization.
 */
amount: i128;
  /**
 * Ledger at which `finalize_deregistration` may release the bond.
 */
deregister_at: u32;
}


export interface KeeperRegisteredEvent {
  bond: i128;
  registered_at: u32;
}


export interface KeeperInitializedEvent {
  bond_token: string;
  exclusive_delay: u32;
  governor: string;
  keeper_only: boolean;
  min_bond: i128;
  treasury: string;
  unbonding_delay: u32;
}


export interface KeeperDeregisteredEvent {
  /**
 * Bond amount returned to the keeper.
 */
amount: i128;
}


/**
 * Canonical fee split configuration across protocol destinations (sum = 10,000 bps).
 */
export interface FeeSplit {
  lp_bps: u32;
  staking_bps: u32;
  treasury_bps: u32;
}


/**
 * Monitoring summary for an entry nearing TTL expiry.
 */
export interface ExpiryEntry {
  entry_id: u64;
  entry_type: string;
  estimated_expiry_ledger: u32;
  last_bumped_ledger: u32;
  owner: string;
}

export const Errors = {
  1: {message:"Reentrant"}
}

export interface Client {
  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configures the registry. `exclusive_delay` is counted from the
   * initialization ledger; after it, protected entrypoints accept anyone.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `KeeperRegistryError::AlreadyInitialized`
   * - `KeeperRegistryError::InvalidConfiguration`
   */
  initialize: ({admin, governor, bond_token, treasury, min_bond, unbonding_delay, exclusive_delay, keeper_only}: {admin: string, governor: string, bond_token: string, treasury: string, min_bond: i128, unbonding_delay: u32, exclusive_delay: u32, keeper_only: boolean}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a fund_rewards transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Adds protocol fees to the reward pool for the current period.
   *
   * # Authorization
   *
   * `funder` must authorize the call.
   *
   * # Errors
   *
   * - `KeeperRegistryError::InvalidAmount`
   * - `KeeperRegistryError::NotInitialized`
   * - `KeeperRegistryError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   * - `KeeperRegistryError::UnsupportedToken`
   */
  fund_rewards: ({funder, amount}: {funder: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a keeper_stats transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * View of a keeper's recorded performance. Unknown keepers return zeros.
   */
  keeper_stats: ({keeper}: {keeper: string}, options?: MethodOptions) => Promise<AssembledTransaction<KeeperStats>>

  /**
   * Construct and simulate a slash_keeper transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Slashes up to a keeper's remaining bond for provable misbehaviour.
   * Keepers whose remaining bond falls below the minimum are removed.
   *
   * # Authorization
   *
   * `governor` must authorize the call.
   *
   * # Errors
   *
   * - `KeeperRegistryError::Unauthorized`
   * - `KeeperRegistryError::InvalidAmount`
   * - `KeeperRegistryError::NotRegistered`
   * - `KeeperRegistryError::ArithmeticOverflow`
   * - `KeeperRegistryError::InsufficientBond`
   * - `KeeperRegistryError::NotInitialized`
   * - `KeeperRegistryError::UnsupportedToken`
   */
  slash_keeper: ({governor, keeper, amount, evidence_hash}: {governor: string, keeper: string, amount: i128, evidence_hash: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a record_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Representative keeper-only entrypoint. During the exclusive window only
   * active bonded keepers may call it; afterwards it is permissionless.
   *
   * # Errors
   *
   * - `KeeperRegistryError::ArithmeticOverflow`
   * - `KeeperRegistryError::NotInitialized`
   * - `KeeperRegistryError::NotRegistered`
   */
  record_action: ({caller, success}: {caller: string, success: boolean}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a advance_period transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Advances the reward period; successful-action counters reset on the
   * next action or distribution.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `KeeperRegistryError::Unauthorized`
   * - `KeeperRegistryError::ArithmeticOverflow`
   * - `KeeperRegistryError::NotInitialized`
   */
  advance_period: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a register_keeper transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Locks `bond` tokens and adds `keeper` to the active registry.
   *
   * # Authorization
   *
   * `keeper` must authorize the call.
   *
   * # Errors
   *
   * - `KeeperRegistryError::InvalidAmount`
   * - `KeeperRegistryError::BondTooLow`
   * - `KeeperRegistryError::AlreadyRegistered`
   * - `KeeperRegistryError::NotInitialized`
   * - `KeeperRegistryError::UnsupportedToken`
   */
  register_keeper: ({keeper, bond}: {keeper: string, bond: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_keeper_only transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Enables or disables the keeper-only exclusive window.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `KeeperRegistryError::Unauthorized`
   * - `KeeperRegistryError::NotInitialized`
   */
  set_keeper_only: ({admin, enabled, exclusive_delay}: {admin: string, enabled: boolean, exclusive_delay: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a deregister_keeper transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Starts the unbonding delay. The keeper remains active until
   * `finalize_deregistration` is called after the delay elapses.
   *
   * # Authorization
   *
   * `keeper` must authorize the call.
   *
   * # Errors
   *
   * - `KeeperRegistryError::NotRegistered`
   * - `KeeperRegistryError::UnbondingInProgress`
   * - `KeeperRegistryError::NotInitialized`
   */
  deregister_keeper: ({keeper}: {keeper: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a distribute_rewards transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Distributes the current reward pool pro-rata to successful actions.
   * Integer dust remains in the pool for the next period.
   *
   * # Errors
   *
   * - `KeeperRegistryError::NoRewardPool`
   * - `KeeperRegistryError::NoSuccessfulActions`
   * - `KeeperRegistryError::ArithmeticOverflow`
   * - `KeeperRegistryError::NotInitialized`
   * - `KeeperRegistryError::UnsupportedToken`
   */
  distribute_rewards: (options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a finalize_deregistration transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Releases the remaining bond once the unbonding delay has elapsed.
   *
   * # Authorization
   *
   * `keeper` must authorize the call.
   *
   * # Errors
   *
   * - `KeeperRegistryError::NotRegistered`
   * - `KeeperRegistryError::UnbondingInProgress`
   * - `KeeperRegistryError::UnbondingNotReady`
   * - `KeeperRegistryError::NotInitialized`
   * - `KeeperRegistryError::UnsupportedToken`
   */
  finalize_deregistration: ({keeper}: {keeper: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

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
      new ContractSpec([ "AAAAAAAAARxDb25maWd1cmVzIHRoZSByZWdpc3RyeS4gYGV4Y2x1c2l2ZV9kZWxheWAgaXMgY291bnRlZCBmcm9tIHRoZQppbml0aWFsaXphdGlvbiBsZWRnZXI7IGFmdGVyIGl0LCBwcm90ZWN0ZWQgZW50cnlwb2ludHMgYWNjZXB0IGFueW9uZS4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OkludmFsaWRDb25maWd1cmF0aW9uYAAAAAppbml0aWFsaXplAAAAAAAIAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAACGdvdmVybm9yAAAAEwAAAAAAAAAKYm9uZF90b2tlbgAAAAAAEwAAAAAAAAAIdHJlYXN1cnkAAAATAAAAAAAAAAhtaW5fYm9uZAAAAAsAAAAAAAAAD3VuYm9uZGluZ19kZWxheQAAAAAEAAAAAAAAAA9leGNsdXNpdmVfZGVsYXkAAAAABAAAAAAAAAALa2VlcGVyX29ubHkAAAAAAQAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAE0tlZXBlclJlZ2lzdHJ5RXJyb3IA",
        "AAAAAAAAAVxBZGRzIHByb3RvY29sIGZlZXMgdG8gdGhlIHJld2FyZCBwb29sIGZvciB0aGUgY3VycmVudCBwZXJpb2QuCgojIEF1dGhvcml6YXRpb24KCmBmdW5kZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OkludmFsaWRBbW91bnRgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6Ok5vdEluaXRpYWxpemVkYAotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgIGlmIGEgY2hlY2tlZCBhcml0aG1ldGljIG9wZXJhdGlvbiBvdmVyZmxvd3Mgb3IgdW5kZXJmbG93cy4KLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6VW5zdXBwb3J0ZWRUb2tlbmAAAAAMZnVuZF9yZXdhcmRzAAAAAgAAAAAAAAAGZnVuZGVyAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAABNLZWVwZXJSZWdpc3RyeUVycm9yAA==",
        "AAAAAAAAAEZWaWV3IG9mIGEga2VlcGVyJ3MgcmVjb3JkZWQgcGVyZm9ybWFuY2UuIFVua25vd24ga2VlcGVycyByZXR1cm4gemVyb3MuAAAAAAAMa2VlcGVyX3N0YXRzAAAAAQAAAAAAAAAGa2VlcGVyAAAAAAATAAAAAQAAB9AAAAALS2VlcGVyU3RhdHMA",
        "AAAAAAAAAeFTbGFzaGVzIHVwIHRvIGEga2VlcGVyJ3MgcmVtYWluaW5nIGJvbmQgZm9yIHByb3ZhYmxlIG1pc2JlaGF2aW91ci4KS2VlcGVycyB3aG9zZSByZW1haW5pbmcgYm9uZCBmYWxscyBiZWxvdyB0aGUgbWluaW11bSBhcmUgcmVtb3ZlZC4KCiMgQXV0aG9yaXphdGlvbgoKYGdvdmVybm9yYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OkludmFsaWRBbW91bnRgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6Ok5vdFJlZ2lzdGVyZWRgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6SW5zdWZmaWNpZW50Qm9uZGAKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OlVuc3VwcG9ydGVkVG9rZW5gAAAAAAAADHNsYXNoX2tlZXBlcgAAAAQAAAAAAAAACGdvdmVybm9yAAAAEwAAAAAAAAAGa2VlcGVyAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAADWV2aWRlbmNlX2hhc2gAAAAAAAPuAAAAIAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAE0tlZXBlclJlZ2lzdHJ5RXJyb3IA",
        "AAAAAAAAARFSZXByZXNlbnRhdGl2ZSBrZWVwZXItb25seSBlbnRyeXBvaW50LiBEdXJpbmcgdGhlIGV4Y2x1c2l2ZSB3aW5kb3cgb25seQphY3RpdmUgYm9uZGVkIGtlZXBlcnMgbWF5IGNhbGwgaXQ7IGFmdGVyd2FyZHMgaXQgaXMgcGVybWlzc2lvbmxlc3MuCgojIEVycm9ycwoKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpOb3RJbml0aWFsaXplZGAKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6Tm90UmVnaXN0ZXJlZGAAAAAAAAANcmVjb3JkX2FjdGlvbgAAAAAAAAIAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAHc3VjY2VzcwAAAAABAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAATS2VlcGVyUmVnaXN0cnlFcnJvcgA=",
        "AAAAAQAAAAAAAAAAAAAAC0tlZXBlclN0YXRzAAAAAAUAAAAAAAAAC2FjdGl2ZV9ib25kAAAAAAsAAAAAAAAADWRlcmVnaXN0ZXJfYXQAAAAAAAPoAAAABAAAAAAAAAASZmFpbGVkX3N1Ym1pc3Npb25zAAAAAAAGAAAAAAAAAA5zbGFzaGVkX2Ftb3VudAAAAAAACwAAAAAAAAASc3VjY2Vzc2Z1bF9hY3Rpb25zAAAAAAAG",
        "AAAAAAAAARhBZHZhbmNlcyB0aGUgcmV3YXJkIHBlcmlvZDsgc3VjY2Vzc2Z1bC1hY3Rpb24gY291bnRlcnMgcmVzZXQgb24gdGhlCm5leHQgYWN0aW9uIG9yIGRpc3RyaWJ1dGlvbi4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgAAAADmFkdmFuY2VfcGVyaW9kAAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAABAAAD6QAAAAYAAAfQAAAAE0tlZXBlclJlZ2lzdHJ5RXJyb3IA",
        "AAAAAQAAAAAAAAAAAAAADEtlZXBlclJlY29yZAAAAAgAAAAAAAAABGJvbmQAAAALAAAAQ0xlZGdlciBhdCB3aGljaCB0aGUga2VlcGVyIHN0b3BzIGJlaW5nIGFjdGl2ZS4gYE5vbmVgIHdoaWxlIGFjdGl2ZS4AAAAADWRlcmVnaXN0ZXJfYXQAAAAAAAPoAAAABAAAAAAAAAASZmFpbGVkX3N1Ym1pc3Npb25zAAAAAAAGAAAAAAAAAAtsYXN0X3BlcmlvZAAAAAAGAAAAAAAAABBwZXJpb2Rfc3VjY2Vzc2VzAAAABgAAAAAAAAANcmVnaXN0ZXJlZF9hdAAAAAAAAAQAAAAAAAAAB3NsYXNoZWQAAAAACwAAAAAAAAASc3VjY2Vzc2Z1bF9hY3Rpb25zAAAAAAAG",
        "AAAAAAAAAURMb2NrcyBgYm9uZGAgdG9rZW5zIGFuZCBhZGRzIGBrZWVwZXJgIHRvIHRoZSBhY3RpdmUgcmVnaXN0cnkuCgojIEF1dGhvcml6YXRpb24KCmBrZWVwZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OkludmFsaWRBbW91bnRgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OkJvbmRUb29Mb3dgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OkFscmVhZHlSZWdpc3RlcmVkYAotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpOb3RJbml0aWFsaXplZGAKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6VW5zdXBwb3J0ZWRUb2tlbmAAAAAPcmVnaXN0ZXJfa2VlcGVyAAAAAAIAAAAAAAAABmtlZXBlcgAAAAAAEwAAAAAAAAAEYm9uZAAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAABNLZWVwZXJSZWdpc3RyeUVycm9yAA==",
        "AAAAAAAAAMFFbmFibGVzIG9yIGRpc2FibGVzIHRoZSBrZWVwZXItb25seSBleGNsdXNpdmUgd2luZG93LgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OlVuYXV0aG9yaXplZGAKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgAAAAAAAAD3NldF9rZWVwZXJfb25seQAAAAADAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAAB2VuYWJsZWQAAAAAAQAAAAAAAAAPZXhjbHVzaXZlX2RlbGF5AAAAAAQAAAABAAAD6QAAA+0AAAAAAAAH0AAAABNLZWVwZXJSZWdpc3RyeUVycm9yAA==",
        "AAAAAAAAATNTdGFydHMgdGhlIHVuYm9uZGluZyBkZWxheS4gVGhlIGtlZXBlciByZW1haW5zIGFjdGl2ZSB1bnRpbApgZmluYWxpemVfZGVyZWdpc3RyYXRpb25gIGlzIGNhbGxlZCBhZnRlciB0aGUgZGVsYXkgZWxhcHNlcy4KCiMgQXV0aG9yaXphdGlvbgoKYGtlZXBlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6Tm90UmVnaXN0ZXJlZGAKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6VW5ib25kaW5nSW5Qcm9ncmVzc2AKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgAAAAABFkZXJlZ2lzdGVyX2tlZXBlcgAAAAAAAAEAAAAAAAAABmtlZXBlcgAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAE0tlZXBlclJlZ2lzdHJ5RXJyb3IA",
        "AAAAAAAAAVVEaXN0cmlidXRlcyB0aGUgY3VycmVudCByZXdhcmQgcG9vbCBwcm8tcmF0YSB0byBzdWNjZXNzZnVsIGFjdGlvbnMuCkludGVnZXIgZHVzdCByZW1haW5zIGluIHRoZSBwb29sIGZvciB0aGUgbmV4dCBwZXJpb2QuCgojIEVycm9ycwoKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6Tm9SZXdhcmRQb29sYAotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpOb1N1Y2Nlc3NmdWxBY3Rpb25zYAotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6Ok5vdEluaXRpYWxpemVkYAotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpVbnN1cHBvcnRlZFRva2VuYAAAAAAAABJkaXN0cmlidXRlX3Jld2FyZHMAAAAAAAAAAAABAAAD6QAAAAsAAAfQAAAAE0tlZXBlclJlZ2lzdHJ5RXJyb3IA",
        "AAAAAQAAAAAAAAAAAAAAEUtlZXBlckFjdGlvbkV2ZW50AAAAAAAABAAAAAAAAAASZmFpbGVkX3N1Ym1pc3Npb25zAAAAAAAGAAAAAAAAAAZwZXJpb2QAAAAAAAYAAAAAAAAAB3N1Y2Nlc3MAAAAAAQAAAAAAAAASc3VjY2Vzc2Z1bF9hY3Rpb25zAAAAAAAG",
        "AAAAAQAAAAAAAAAAAAAAEktlZXBlck9ubHlTZXRFdmVudAAAAAAAAgAAAAAAAAAHZW5hYmxlZAAAAAABAAAAAAAAAA9leGNsdXNpdmVfdW50aWwAAAAABA==",
        "AAAAAQAAAAAAAAAAAAAAEktlZXBlclNsYXNoZWRFdmVudAAAAAAAAwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAA1ldmlkZW5jZV9oYXNoAAAAAAAD7gAAACAAAAAAAAAAB3JlbW92ZWQAAAAAAQ==",
        "AAAAAQAAAAAAAAAAAAAAElJld2FyZHNGdW5kZWRFdmVudAAAAAAAAgAAAAAAAAAGYW1vdW50AAAAAAALAAAAIlJld2FyZCBwb29sIGJhbGFuY2UgYWZ0ZXIgZnVuZGluZy4AAAAAAARwb29sAAAACw==",
        "AAAABAAAAAAAAAAAAAAAE0tlZXBlclJlZ2lzdHJ5RXJyb3IAAAAAEAAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAA5Ob3RJbml0aWFsaXplZAAAAAAAAgAAAAAAAAAMVW5hdXRob3JpemVkAAAAAwAAAAAAAAANSW52YWxpZEFtb3VudAAAAAAAAAQAAAAAAAAACkJvbmRUb29Mb3cAAAAAAAUAAAAAAAAAEUFscmVhZHlSZWdpc3RlcmVkAAAAAAAABgAAAAAAAAANTm90UmVnaXN0ZXJlZAAAAAAAAAcAAAAAAAAAE1VuYm9uZGluZ0luUHJvZ3Jlc3MAAAAACAAAAAAAAAARVW5ib25kaW5nTm90UmVhZHkAAAAAAAAJAAAAAAAAABBJbnN1ZmZpY2llbnRCb25kAAAACgAAAAAAAAAMTm9SZXdhcmRQb29sAAAACwAAAAAAAAATTm9TdWNjZXNzZnVsQWN0aW9ucwAAAAAMAAAAAAAAAA9BbHJlYWR5UmV3YXJkZWQAAAAADQAAAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAAOAAAAAAAAABRJbnZhbGlkQ29uZmlndXJhdGlvbgAAAA8AAAAAAAAAEFVuc3VwcG9ydGVkVG9rZW4AAAAQ",
        "AAAAAQAAAAAAAAAAAAAAE0tlZXBlclJld2FyZGVkRXZlbnQAAAAAAwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAZwZXJpb2QAAAAAAAYAAAAAAAAAEnN1Y2Nlc3NmdWxfYWN0aW9ucwAAAAAABg==",
        "AAAAAQAAAAAAAAAAAAAAE1BlcmlvZEFkdmFuY2VkRXZlbnQAAAAAAQAAAAAAAAAGcGVyaW9kAAAAAAAG",
        "AAAAAQAAAAAAAAAAAAAAFEtlZXBlclVuYm9uZGluZ0V2ZW50AAAAAgAAADxSZW1haW5pbmcgYm9uZCAoYm9uZCBtaW51cyBzbGFzaGVkKSBoZWxkIHVudGlsIGZpbmFsaXphdGlvbi4AAAAGYW1vdW50AAAAAAALAAAAP0xlZGdlciBhdCB3aGljaCBgZmluYWxpemVfZGVyZWdpc3RyYXRpb25gIG1heSByZWxlYXNlIHRoZSBib25kLgAAAAANZGVyZWdpc3Rlcl9hdAAAAAAAAAQ=",
        "AAAAAAAAAVFSZWxlYXNlcyB0aGUgcmVtYWluaW5nIGJvbmQgb25jZSB0aGUgdW5ib25kaW5nIGRlbGF5IGhhcyBlbGFwc2VkLgoKIyBBdXRob3JpemF0aW9uCgpga2VlcGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpOb3RSZWdpc3RlcmVkYAotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpVbmJvbmRpbmdJblByb2dyZXNzYAotIGBLZWVwZXJSZWdpc3RyeUVycm9yOjpVbmJvbmRpbmdOb3RSZWFkeWAKLSBgS2VlcGVyUmVnaXN0cnlFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYEtlZXBlclJlZ2lzdHJ5RXJyb3I6OlVuc3VwcG9ydGVkVG9rZW5gAAAAAAAAF2ZpbmFsaXplX2RlcmVnaXN0cmF0aW9uAAAAAAEAAAAAAAAABmtlZXBlcgAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAATS2VlcGVyUmVnaXN0cnlFcnJvcgA=",
        "AAAAAQAAAAAAAAAAAAAAFUtlZXBlclJlZ2lzdGVyZWRFdmVudAAAAAAAAAIAAAAAAAAABGJvbmQAAAALAAAAAAAAAA1yZWdpc3RlcmVkX2F0AAAAAAAABA==",
        "AAAAAQAAAAAAAAAAAAAAFktlZXBlckluaXRpYWxpemVkRXZlbnQAAAAAAAcAAAAAAAAACmJvbmRfdG9rZW4AAAAAABMAAAAAAAAAD2V4Y2x1c2l2ZV9kZWxheQAAAAAEAAAAAAAAAAhnb3Zlcm5vcgAAABMAAAAAAAAAC2tlZXBlcl9vbmx5AAAAAAEAAAAAAAAACG1pbl9ib25kAAAACwAAAAAAAAAIdHJlYXN1cnkAAAATAAAAAAAAAA91bmJvbmRpbmdfZGVsYXkAAAAABA==",
        "AAAAAQAAAAAAAAAAAAAAF0tlZXBlckRlcmVnaXN0ZXJlZEV2ZW50AAAAAAEAAAAjQm9uZCBhbW91bnQgcmV0dXJuZWQgdG8gdGhlIGtlZXBlci4AAAAABmFtb3VudAAAAAAACw==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    initialize: this.txFromJSON<Result<void>>,
        fund_rewards: this.txFromJSON<Result<void>>,
        keeper_stats: this.txFromJSON<KeeperStats>,
        slash_keeper: this.txFromJSON<Result<void>>,
        record_action: this.txFromJSON<Result<void>>,
        advance_period: this.txFromJSON<Result<u64>>,
        register_keeper: this.txFromJSON<Result<void>>,
        set_keeper_only: this.txFromJSON<Result<void>>,
        deregister_keeper: this.txFromJSON<Result<void>>,
        distribute_rewards: this.txFromJSON<Result<i128>>,
        finalize_deregistration: this.txFromJSON<Result<i128>>
  }
}