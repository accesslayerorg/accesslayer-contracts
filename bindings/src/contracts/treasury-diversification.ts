// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: treasury-diversification
// Interface SHA-256: e52f7c7d4819851bfa766d1e7a4b068e43afbfc0f7135db3baf6e827875e31be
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





export interface Target {
  asset: string;
  target_bps: u32;
}


export interface SwapCaps {
  per_period_bps: u32;
  per_swap_bps: u32;
  period_duration: u64;
}


export interface SwapRoute {
  from: string;
  path: Array<string>;
  to: string;
}


export interface AssetBalance {
  asset: string;
  balance: i128;
  drift_bps: i32;
  target_bps: u32;
}


export interface CapsUpdatedEvent {
  governor: string;
  new_caps: SwapCaps;
  old_caps: Array<SwapCaps>;
}


export interface RoutesUpdatedEvent {
  governor: string;
  new_routes: Array<SwapRoute>;
  old_routes: Array<SwapRoute>;
}


export interface TargetsAppliedEvent {
  new_targets: Array<Target>;
  old_targets: Array<Target>;
}

export const DiversificationError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"InvalidRoute"},
  4: {message:"InvalidSlippage"},
  5: {message:"CapExceeded"},
  6: {message:"SwapsPaused"},
  7: {message:"InvalidTargets"},
  8: {message:"TimelockActive"},
  9: {message:"ArithmeticOverflow"}
}


export interface TargetsProposedEvent {
  execute_after: u64;
  governor: string;
  new_targets: Array<Target>;
  old_pending_targets: Option<Array<Target>>;
  old_targets: Array<Target>;
}


export interface DiversificationInitializedEvent {
  governor: string;
  keeper: string;
  timelock_delay: u64;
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
   * Construct and simulate a set_caps transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Replaces the per-swap and per-period swap caps.
   *
   * # Authorization
   *
   * `governor` must authorize the call and must be the stored governor.
   *
   * # Errors
   *
   * - `DiversificationError::Unauthorized`
   */
  set_caps: ({governor, caps}: {governor: string, caps: SwapCaps}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract with the governor, the keeper allowed to execute swaps, and the
   * timelock delay for new targets.
   *
   * # Authorization
   *
   * `governor` must authorize the call.
   *
   * # Errors
   *
   * - `DiversificationError::AlreadyInitialized`
   */
  initialize: ({governor, keeper, timelock_delay}: {governor: string, keeper: string, timelock_delay: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_routes transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Replaces the swap routes the keeper may use.
   *
   * # Authorization
   *
   * `governor` must authorize the call and must be the stored governor.
   *
   * # Errors
   *
   * - `DiversificationError::Unauthorized`
   */
  set_routes: ({governor, routes}: {governor: string, routes: Array<SwapRoute>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a pause_swaps transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Pauses `execute_swap`.
   *
   * # Authorization
   *
   * `governor` must authorize the call and must be the stored governor.
   *
   * # Errors
   *
   * - `DiversificationError::Unauthorized`
   *
   * # Events
   *
   * Emits `swaps_paused`.
   */
  pause_swaps: ({governor}: {governor: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_targets transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Proposes new allocation targets, which must add up to 10000 bps. They take effect through
   * `apply_pending_targets` once the timelock delay has passed.
   *
   * # Authorization
   *
   * `governor` must authorize the call and must be the stored governor.
   *
   * # Errors
   *
   * - `DiversificationError::ArithmeticOverflow`
   * - `DiversificationError::InvalidTargets`
   * - `DiversificationError::Unauthorized`
   *
   * # Events
   *
   * Emits `targets_set`.
   */
  set_targets: ({governor, targets}: {governor: string, targets: Array<Target>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a execute_swap transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Swaps `amount_in` of `from_asset` into `to_asset` along a configured route, within the
   * per-swap and per-period caps, and returns the amount received.
   *
   * # Authorization
   *
   * `keeper` must authorize the call and must be the stored keeper.
   *
   * # Errors
   *
   * - `DiversificationError::SwapsPaused`
   * - `DiversificationError::InvalidRoute`
   * - `DiversificationError::CapExceeded`
   * - `DiversificationError::ArithmeticOverflow`
   * - `DiversificationError::InvalidSlippage`
   * - `DiversificationError::Unauthorized`
   *
   * # Events
   *
   * Emits `swap_executed`.
   */
  execute_swap: ({keeper, from_asset, to_asset, amount_in, min_out}: {keeper: string, from_asset: string, to_asset: string, amount_in: i128, min_out: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a unpause_swaps transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Resumes `execute_swap` after a pause.
   *
   * # Authorization
   *
   * `governor` must authorize the call and must be the stored governor.
   *
   * # Errors
   *
   * - `DiversificationError::Unauthorized`
   */
  unpause_swaps: ({governor}: {governor: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a treasury_report transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the balance, target and drift in bps of every target asset.
   */
  treasury_report: (options?: MethodOptions) => Promise<AssembledTransaction<Array<AssetBalance>>>

  /**
   * Construct and simulate a apply_pending_targets transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Applies the pending allocation targets once the timelock delay has passed. Anyone can call
   * it.
   *
   * # Errors
   *
   * - `DiversificationError::TimelockActive`
   * - `DiversificationError::InvalidTargets`
   */
  apply_pending_targets: (options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAALdSZXBsYWNlcyB0aGUgcGVyLXN3YXAgYW5kIHBlci1wZXJpb2Qgc3dhcCBjYXBzLgoKIyBBdXRob3JpemF0aW9uCgpgZ292ZXJub3JgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsIGFuZCBtdXN0IGJlIHRoZSBzdG9yZWQgZ292ZXJub3IuCgojIEVycm9ycwoKLSBgRGl2ZXJzaWZpY2F0aW9uRXJyb3I6OlVuYXV0aG9yaXplZGAAAAAACHNldF9jYXBzAAAAAgAAAAAAAAAIZ292ZXJub3IAAAATAAAAAAAAAARjYXBzAAAH0AAAAAhTd2FwQ2FwcwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAFERpdmVyc2lmaWNhdGlvbkVycm9y",
        "AAAAAQAAAAAAAAAAAAAABlRhcmdldAAAAAAAAgAAAAAAAAAFYXNzZXQAAAAAAAATAAAAAAAAAAp0YXJnZXRfYnBzAAAAAAAE",
        "AAAAAAAAAOZJbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCB0aGUgZ292ZXJub3IsIHRoZSBrZWVwZXIgYWxsb3dlZCB0byBleGVjdXRlIHN3YXBzLCBhbmQgdGhlCnRpbWVsb2NrIGRlbGF5IGZvciBuZXcgdGFyZ2V0cy4KCiMgQXV0aG9yaXphdGlvbgoKYGdvdmVybm9yYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBEaXZlcnNpZmljYXRpb25FcnJvcjo6QWxyZWFkeUluaXRpYWxpemVkYAAAAAAACmluaXRpYWxpemUAAAAAAAMAAAAAAAAACGdvdmVybm9yAAAAEwAAAAAAAAAGa2VlcGVyAAAAAAATAAAAAAAAAA50aW1lbG9ja19kZWxheQAAAAAABgAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAFERpdmVyc2lmaWNhdGlvbkVycm9y",
        "AAAAAAAAALRSZXBsYWNlcyB0aGUgc3dhcCByb3V0ZXMgdGhlIGtlZXBlciBtYXkgdXNlLgoKIyBBdXRob3JpemF0aW9uCgpgZ292ZXJub3JgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsIGFuZCBtdXN0IGJlIHRoZSBzdG9yZWQgZ292ZXJub3IuCgojIEVycm9ycwoKLSBgRGl2ZXJzaWZpY2F0aW9uRXJyb3I6OlVuYXV0aG9yaXplZGAAAAAKc2V0X3JvdXRlcwAAAAAAAgAAAAAAAAAIZ292ZXJub3IAAAATAAAAAAAAAAZyb3V0ZXMAAAAAA+oAAAfQAAAACVN3YXBSb3V0ZQAAAAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAFERpdmVyc2lmaWNhdGlvbkVycm9y",
        "AAAAAQAAAAAAAAAAAAAACFN3YXBDYXBzAAAAAwAAAAAAAAAOcGVyX3BlcmlvZF9icHMAAAAAAAQAAAAAAAAADHBlcl9zd2FwX2JwcwAAAAQAAAAAAAAAD3BlcmlvZF9kdXJhdGlvbgAAAAAG",
        "AAAAAAAAAL9QYXVzZXMgYGV4ZWN1dGVfc3dhcGAuCgojIEF1dGhvcml6YXRpb24KCmBnb3Zlcm5vcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG11c3QgYmUgdGhlIHN0b3JlZCBnb3Zlcm5vci4KCiMgRXJyb3JzCgotIGBEaXZlcnNpZmljYXRpb25FcnJvcjo6VW5hdXRob3JpemVkYAoKIyBFdmVudHMKCkVtaXRzIGBzd2Fwc19wYXVzZWRgLgAAAAALcGF1c2Vfc3dhcHMAAAAAAQAAAAAAAAAIZ292ZXJub3IAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAURGl2ZXJzaWZpY2F0aW9uRXJyb3I=",
        "AAAAAAAAAZNQcm9wb3NlcyBuZXcgYWxsb2NhdGlvbiB0YXJnZXRzLCB3aGljaCBtdXN0IGFkZCB1cCB0byAxMDAwMCBicHMuIFRoZXkgdGFrZSBlZmZlY3QgdGhyb3VnaApgYXBwbHlfcGVuZGluZ190YXJnZXRzYCBvbmNlIHRoZSB0aW1lbG9jayBkZWxheSBoYXMgcGFzc2VkLgoKIyBBdXRob3JpemF0aW9uCgpgZ292ZXJub3JgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsIGFuZCBtdXN0IGJlIHRoZSBzdG9yZWQgZ292ZXJub3IuCgojIEVycm9ycwoKLSBgRGl2ZXJzaWZpY2F0aW9uRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgRGl2ZXJzaWZpY2F0aW9uRXJyb3I6OkludmFsaWRUYXJnZXRzYAotIGBEaXZlcnNpZmljYXRpb25FcnJvcjo6VW5hdXRob3JpemVkYAoKIyBFdmVudHMKCkVtaXRzIGB0YXJnZXRzX3NldGAuAAAAAAtzZXRfdGFyZ2V0cwAAAAACAAAAAAAAAAhnb3Zlcm5vcgAAABMAAAAAAAAAB3RhcmdldHMAAAAD6gAAB9AAAAAGVGFyZ2V0AAAAAAABAAAD6QAAA+0AAAAAAAAH0AAAABREaXZlcnNpZmljYXRpb25FcnJvcg==",
        "AAAAAQAAAAAAAAAAAAAACVN3YXBSb3V0ZQAAAAAAAAMAAAAAAAAABGZyb20AAAATAAAAAAAAAARwYXRoAAAD6gAAABMAAAAAAAAAAnRvAAAAAAAT",
        "AAAAAAAAAgVTd2FwcyBgYW1vdW50X2luYCBvZiBgZnJvbV9hc3NldGAgaW50byBgdG9fYXNzZXRgIGFsb25nIGEgY29uZmlndXJlZCByb3V0ZSwgd2l0aGluIHRoZQpwZXItc3dhcCBhbmQgcGVyLXBlcmlvZCBjYXBzLCBhbmQgcmV0dXJucyB0aGUgYW1vdW50IHJlY2VpdmVkLgoKIyBBdXRob3JpemF0aW9uCgpga2VlcGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbCBhbmQgbXVzdCBiZSB0aGUgc3RvcmVkIGtlZXBlci4KCiMgRXJyb3JzCgotIGBEaXZlcnNpZmljYXRpb25FcnJvcjo6U3dhcHNQYXVzZWRgCi0gYERpdmVyc2lmaWNhdGlvbkVycm9yOjpJbnZhbGlkUm91dGVgCi0gYERpdmVyc2lmaWNhdGlvbkVycm9yOjpDYXBFeGNlZWRlZGAKLSBgRGl2ZXJzaWZpY2F0aW9uRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgRGl2ZXJzaWZpY2F0aW9uRXJyb3I6OkludmFsaWRTbGlwcGFnZWAKLSBgRGl2ZXJzaWZpY2F0aW9uRXJyb3I6OlVuYXV0aG9yaXplZGAKCiMgRXZlbnRzCgpFbWl0cyBgc3dhcF9leGVjdXRlZGAuAAAAAAAADGV4ZWN1dGVfc3dhcAAAAAUAAAAAAAAABmtlZXBlcgAAAAAAEwAAAAAAAAAKZnJvbV9hc3NldAAAAAAAEwAAAAAAAAAIdG9fYXNzZXQAAAATAAAAAAAAAAlhbW91bnRfaW4AAAAAAAALAAAAAAAAAAdtaW5fb3V0AAAAAAsAAAABAAAD6QAAAAsAAAfQAAAAFERpdmVyc2lmaWNhdGlvbkVycm9y",
        "AAAAAAAAAK1SZXN1bWVzIGBleGVjdXRlX3N3YXBgIGFmdGVyIGEgcGF1c2UuCgojIEF1dGhvcml6YXRpb24KCmBnb3Zlcm5vcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG11c3QgYmUgdGhlIHN0b3JlZCBnb3Zlcm5vci4KCiMgRXJyb3JzCgotIGBEaXZlcnNpZmljYXRpb25FcnJvcjo6VW5hdXRob3JpemVkYAAAAAAAAA11bnBhdXNlX3N3YXBzAAAAAAAAAQAAAAAAAAAIZ292ZXJub3IAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAURGl2ZXJzaWZpY2F0aW9uRXJyb3I=",
        "AAAAAQAAAAAAAAAAAAAADEFzc2V0QmFsYW5jZQAAAAQAAAAAAAAABWFzc2V0AAAAAAAAEwAAAAAAAAAHYmFsYW5jZQAAAAALAAAAAAAAAAlkcmlmdF9icHMAAAAAAAAFAAAAAAAAAAp0YXJnZXRfYnBzAAAAAAAE",
        "AAAAAAAAAENSZXR1cm5zIHRoZSBiYWxhbmNlLCB0YXJnZXQgYW5kIGRyaWZ0IGluIGJwcyBvZiBldmVyeSB0YXJnZXQgYXNzZXQuAAAAAA90cmVhc3VyeV9yZXBvcnQAAAAAAAAAAAEAAAPqAAAH0AAAAAxBc3NldEJhbGFuY2U=",
        "AAAAAQAAAAAAAAAAAAAAEENhcHNVcGRhdGVkRXZlbnQAAAADAAAAAAAAAAhnb3Zlcm5vcgAAABMAAAAAAAAACG5ld19jYXBzAAAH0AAAAAhTd2FwQ2FwcwAAAAAAAAAIb2xkX2NhcHMAAAPqAAAH0AAAAAhTd2FwQ2Fwcw==",
        "AAAAAQAAAAAAAAAAAAAAElJvdXRlc1VwZGF0ZWRFdmVudAAAAAAAAwAAAAAAAAAIZ292ZXJub3IAAAATAAAAAAAAAApuZXdfcm91dGVzAAAAAAPqAAAH0AAAAAlTd2FwUm91dGUAAAAAAAAAAAAACm9sZF9yb3V0ZXMAAAAAA+oAAAfQAAAACVN3YXBSb3V0ZQAAAA==",
        "AAAAAAAAALtBcHBsaWVzIHRoZSBwZW5kaW5nIGFsbG9jYXRpb24gdGFyZ2V0cyBvbmNlIHRoZSB0aW1lbG9jayBkZWxheSBoYXMgcGFzc2VkLiBBbnlvbmUgY2FuIGNhbGwKaXQuCgojIEVycm9ycwoKLSBgRGl2ZXJzaWZpY2F0aW9uRXJyb3I6OlRpbWVsb2NrQWN0aXZlYAotIGBEaXZlcnNpZmljYXRpb25FcnJvcjo6SW52YWxpZFRhcmdldHNgAAAAABVhcHBseV9wZW5kaW5nX3RhcmdldHMAAAAAAAAAAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAURGl2ZXJzaWZpY2F0aW9uRXJyb3I=",
        "AAAAAQAAAAAAAAAAAAAAE1RhcmdldHNBcHBsaWVkRXZlbnQAAAAAAgAAAAAAAAALbmV3X3RhcmdldHMAAAAD6gAAB9AAAAAGVGFyZ2V0AAAAAAAAAAAAC29sZF90YXJnZXRzAAAAA+oAAAfQAAAABlRhcmdldAAA",
        "AAAABAAAAAAAAAAAAAAAFERpdmVyc2lmaWNhdGlvbkVycm9yAAAACQAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAACAAAAAAAAAAxJbnZhbGlkUm91dGUAAAADAAAAAAAAAA9JbnZhbGlkU2xpcHBhZ2UAAAAABAAAAAAAAAALQ2FwRXhjZWVkZWQAAAAABQAAAAAAAAALU3dhcHNQYXVzZWQAAAAABgAAAAAAAAAOSW52YWxpZFRhcmdldHMAAAAAAAcAAAAAAAAADlRpbWVsb2NrQWN0aXZlAAAAAAAIAAAAAAAAABJBcml0aG1ldGljT3ZlcmZsb3cAAAAAAAk=",
        "AAAAAQAAAAAAAAAAAAAAFFRhcmdldHNQcm9wb3NlZEV2ZW50AAAABQAAAAAAAAANZXhlY3V0ZV9hZnRlcgAAAAAAAAYAAAAAAAAACGdvdmVybm9yAAAAEwAAAAAAAAALbmV3X3RhcmdldHMAAAAD6gAAB9AAAAAGVGFyZ2V0AAAAAAAAAAAAE29sZF9wZW5kaW5nX3RhcmdldHMAAAAD6AAAA+oAAAfQAAAABlRhcmdldAAAAAAAAAAAAAtvbGRfdGFyZ2V0cwAAAAPqAAAH0AAAAAZUYXJnZXQAAA==",
        "AAAAAQAAAAAAAAAAAAAAH0RpdmVyc2lmaWNhdGlvbkluaXRpYWxpemVkRXZlbnQAAAAAAwAAAAAAAAAIZ292ZXJub3IAAAATAAAAAAAAAAZrZWVwZXIAAAAAABMAAAAAAAAADnRpbWVsb2NrX2RlbGF5AAAAAAAG",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    set_caps: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>,
        set_routes: this.txFromJSON<Result<void>>,
        pause_swaps: this.txFromJSON<Result<void>>,
        set_targets: this.txFromJSON<Result<void>>,
        execute_swap: this.txFromJSON<Result<i128>>,
        unpause_swaps: this.txFromJSON<Result<void>>,
        treasury_report: this.txFromJSON<Array<AssetBalance>>,
        apply_pending_targets: this.txFromJSON<Result<void>>
  }
}