// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: storage-cleanup
// Interface SHA-256: 75cc5a54253fa9700bbd2bbdd8966ffaaa6da666850b8058134aba07c5e97bcb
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




export type RecordKind = {tag: "Balance", values: void} | {tag: "Auction", values: void} | {tag: "Order", values: void} | {tag: "Reservation", values: void} | {tag: "Checkpoint", values: void};

export const CleanupError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"RecordActive"},
  4: {message:"RecordNotFound"},
  5: {message:"InsufficientFund"},
  6: {message:"ReferencedBySnapshot"},
  7: {message:"ReferencedByClaim"},
  8: {message:"ArithmeticOverflow"},
  9: {message:"InvalidAmount"}
}


export interface CleanableStatus {
  can_remove: boolean;
  reason: string;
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
   * Construct and simulate a cleanable transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Reports whether the record of `kind` identified by `holder` and `id` can be removed, and why
   * not. Balance rows need a key id, so use `cleanable_balance` for them.
   */
  cleanable: ({kind, holder, id}: {kind: RecordKind, holder: string, id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<CleanableStatus>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract with `admin`, the reward paid per removed entry, and the retention
   * window for checkpoints.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `CleanupError::AlreadyInitialized`
   */
  initialize: ({admin, reward_per_entry, retention_window}: {admin: string, reward_per_entry: i128, retention_window: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a fund_cleanup transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Adds `amount` to the recorded cleanup reward fund. This updates the contract's accounting
   * only; it does not transfer tokens.
   *
   * # Authorization
   *
   * `funder` must authorize the call.
   *
   * # Errors
   *
   * - `CleanupError::InvalidAmount` if the amount is not positive.
   * - `CleanupError::ArithmeticOverflow`
   */
  fund_cleanup: ({funder, amount}: {funder: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a cleanup_order transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Removes filled or cancelled order `order_id` and pays `caller` the cleanup reward.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `CleanupError::RecordNotFound`
   * - `CleanupError::RecordActive`
   * - `CleanupError::InsufficientFund`
   * - `CleanupError::ArithmeticOverflow`
   *
   * # Events
   *
   * Emits `cleaned` and `reward_paid`.
   */
  cleanup_order: ({caller, order_id}: {caller: string, order_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a cleanup_auction transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Removes finished auction `auction_id` when no snapshot references it, and pays `caller` the
   * cleanup reward.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `CleanupError::RecordNotFound`
   * - `CleanupError::RecordActive`
   * - `CleanupError::ReferencedBySnapshot`
   * - `CleanupError::InsufficientFund`
   * - `CleanupError::ArithmeticOverflow`
   *
   * # Events
   *
   * Emits `cleaned` and `reward_paid`.
   */
  cleanup_auction: ({caller, auction_id}: {caller: string, auction_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a cleanup_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Removes the zero balance row of `holder` for `key_id` and pays `caller` the cleanup reward.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `CleanupError::RecordActive`
   * - `CleanupError::ReferencedByClaim`
   * - `CleanupError::InsufficientFund`
   * - `CleanupError::ArithmeticOverflow`
   *
   * # Events
   *
   * Emits `cleaned` and `reward_paid`.
   */
  cleanup_balance: ({caller, holder, key_id}: {caller: string, holder: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a cleanable_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Check the balance row for a specific holder and key.
   *
   * # Errors
   *
   * - `CleanupError::RecordActive`
   * - `CleanupError::ReferencedByClaim`
   */
  cleanable_balance: ({holder, key_id}: {holder: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<CleanableStatus>>

  /**
   * Construct and simulate a cleanup_checkpoint transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Removes checkpoint `checkpoint_id` of `holder` once it is older than the retention window,
   * and pays `caller` the cleanup reward.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `CleanupError::RecordNotFound`
   * - `CleanupError::RecordActive`
   * - `CleanupError::InsufficientFund`
   * - `CleanupError::ArithmeticOverflow`
   *
   * # Events
   *
   * Emits `cleaned` and `reward_paid`.
   */
  cleanup_checkpoint: ({caller, holder, checkpoint_id}: {caller: string, holder: string, checkpoint_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a cleanup_reservation transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Removes the expired or fulfilled reservation of `buyer` for `key_id` and pays `caller` the
   * cleanup reward.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `CleanupError::RecordNotFound`
   * - `CleanupError::RecordActive`
   * - `CleanupError::InsufficientFund`
   * - `CleanupError::ArithmeticOverflow`
   *
   * # Events
   *
   * Emits `cleaned` and `reward_paid`.
   */
  cleanup_reservation: ({caller, key_id, buyer}: {caller: string, key_id: string, buyer: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAKJSZXBvcnRzIHdoZXRoZXIgdGhlIHJlY29yZCBvZiBga2luZGAgaWRlbnRpZmllZCBieSBgaG9sZGVyYCBhbmQgYGlkYCBjYW4gYmUgcmVtb3ZlZCwgYW5kIHdoeQpub3QuIEJhbGFuY2Ugcm93cyBuZWVkIGEga2V5IGlkLCBzbyB1c2UgYGNsZWFuYWJsZV9iYWxhbmNlYCBmb3IgdGhlbS4AAAAAAAljbGVhbmFibGUAAAAAAAADAAAAAAAAAARraW5kAAAH0AAAAApSZWNvcmRLaW5kAAAAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAAAAAACaWQAAAAAAAYAAAABAAAH0AAAAA9DbGVhbmFibGVTdGF0dXMA",
        "AAAAAAAAANZJbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBgYWRtaW5gLCB0aGUgcmV3YXJkIHBhaWQgcGVyIHJlbW92ZWQgZW50cnksIGFuZCB0aGUgcmV0ZW50aW9uCndpbmRvdyBmb3IgY2hlY2twb2ludHMuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgQ2xlYW51cEVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAwAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAABByZXdhcmRfcGVyX2VudHJ5AAAACwAAAAAAAAAQcmV0ZW50aW9uX3dpbmRvdwAAAAYAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAxDbGVhbnVwRXJyb3I=",
        "AAAAAAAAAR9BZGRzIGBhbW91bnRgIHRvIHRoZSByZWNvcmRlZCBjbGVhbnVwIHJld2FyZCBmdW5kLiBUaGlzIHVwZGF0ZXMgdGhlIGNvbnRyYWN0J3MgYWNjb3VudGluZwpvbmx5OyBpdCBkb2VzIG5vdCB0cmFuc2ZlciB0b2tlbnMuCgojIEF1dGhvcml6YXRpb24KCmBmdW5kZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYENsZWFudXBFcnJvcjo6SW52YWxpZEFtb3VudGAgaWYgdGhlIGFtb3VudCBpcyBub3QgcG9zaXRpdmUuCi0gYENsZWFudXBFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAAAAAAMZnVuZF9jbGVhbnVwAAAAAgAAAAAAAAAGZnVuZGVyAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAxDbGVhbnVwRXJyb3I=",
        "AAAAAgAAAAAAAAAAAAAAClJlY29yZEtpbmQAAAAAAAUAAAAAAAAAAAAAAAdCYWxhbmNlAAAAAAAAAAAAAAAAB0F1Y3Rpb24AAAAAAAAAAAAAAAAFT3JkZXIAAAAAAAAAAAAAAAAAAAtSZXNlcnZhdGlvbgAAAAAAAAAAAAAAAApDaGVja3BvaW50AAA=",
        "AAAAAAAAAUdSZW1vdmVzIGZpbGxlZCBvciBjYW5jZWxsZWQgb3JkZXIgYG9yZGVyX2lkYCBhbmQgcGF5cyBgY2FsbGVyYCB0aGUgY2xlYW51cCByZXdhcmQuCgojIEF1dGhvcml6YXRpb24KCmBjYWxsZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYENsZWFudXBFcnJvcjo6UmVjb3JkTm90Rm91bmRgCi0gYENsZWFudXBFcnJvcjo6UmVjb3JkQWN0aXZlYAotIGBDbGVhbnVwRXJyb3I6Okluc3VmZmljaWVudEZ1bmRgCi0gYENsZWFudXBFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAoKIyBFdmVudHMKCkVtaXRzIGBjbGVhbmVkYCBhbmQgYHJld2FyZF9wYWlkYC4AAAAADWNsZWFudXBfb3JkZXIAAAAAAAACAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAACG9yZGVyX2lkAAAABgAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADENsZWFudXBFcnJvcg==",
        "AAAABAAAAAAAAAAAAAAADENsZWFudXBFcnJvcgAAAAkAAAAAAAAAEkFscmVhZHlJbml0aWFsaXplZAAAAAAAAQAAAAAAAAAMVW5hdXRob3JpemVkAAAAAgAAAAAAAAAMUmVjb3JkQWN0aXZlAAAAAwAAAAAAAAAOUmVjb3JkTm90Rm91bmQAAAAAAAQAAAAAAAAAEEluc3VmZmljaWVudEZ1bmQAAAAFAAAAAAAAABRSZWZlcmVuY2VkQnlTbmFwc2hvdAAAAAYAAAAAAAAAEVJlZmVyZW5jZWRCeUNsYWltAAAAAAAABwAAAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAAIAAAAAAAAAA1JbnZhbGlkQW1vdW50AAAAAAAACQ==",
        "AAAAAAAAAYdSZW1vdmVzIGZpbmlzaGVkIGF1Y3Rpb24gYGF1Y3Rpb25faWRgIHdoZW4gbm8gc25hcHNob3QgcmVmZXJlbmNlcyBpdCwgYW5kIHBheXMgYGNhbGxlcmAgdGhlCmNsZWFudXAgcmV3YXJkLgoKIyBBdXRob3JpemF0aW9uCgpgY2FsbGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBDbGVhbnVwRXJyb3I6OlJlY29yZE5vdEZvdW5kYAotIGBDbGVhbnVwRXJyb3I6OlJlY29yZEFjdGl2ZWAKLSBgQ2xlYW51cEVycm9yOjpSZWZlcmVuY2VkQnlTbmFwc2hvdGAKLSBgQ2xlYW51cEVycm9yOjpJbnN1ZmZpY2llbnRGdW5kYAotIGBDbGVhbnVwRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKCiMgRXZlbnRzCgpFbWl0cyBgY2xlYW5lZGAgYW5kIGByZXdhcmRfcGFpZGAuAAAAAA9jbGVhbnVwX2F1Y3Rpb24AAAAAAgAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAphdWN0aW9uX2lkAAAAAAAGAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAMQ2xlYW51cEVycm9y",
        "AAAAAAAAAVNSZW1vdmVzIHRoZSB6ZXJvIGJhbGFuY2Ugcm93IG9mIGBob2xkZXJgIGZvciBga2V5X2lkYCBhbmQgcGF5cyBgY2FsbGVyYCB0aGUgY2xlYW51cCByZXdhcmQuCgojIEF1dGhvcml6YXRpb24KCmBjYWxsZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYENsZWFudXBFcnJvcjo6UmVjb3JkQWN0aXZlYAotIGBDbGVhbnVwRXJyb3I6OlJlZmVyZW5jZWRCeUNsYWltYAotIGBDbGVhbnVwRXJyb3I6Okluc3VmZmljaWVudEZ1bmRgCi0gYENsZWFudXBFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAoKIyBFdmVudHMKCkVtaXRzIGBjbGVhbmVkYCBhbmQgYHJld2FyZF9wYWlkYC4AAAAAD2NsZWFudXBfYmFsYW5jZQAAAAADAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAMQ2xlYW51cEVycm9y",
        "AAAAAAAAAIJDaGVjayB0aGUgYmFsYW5jZSByb3cgZm9yIGEgc3BlY2lmaWMgaG9sZGVyIGFuZCBrZXkuCgojIEVycm9ycwoKLSBgQ2xlYW51cEVycm9yOjpSZWNvcmRBY3RpdmVgCi0gYENsZWFudXBFcnJvcjo6UmVmZXJlbmNlZEJ5Q2xhaW1gAAAAAAARY2xlYW5hYmxlX2JhbGFuY2UAAAAAAAACAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAfQAAAAD0NsZWFuYWJsZVN0YXR1cwA=",
        "AAAAAQAAAAAAAAAAAAAAD0NsZWFuYWJsZVN0YXR1cwAAAAACAAAAAAAAAApjYW5fcmVtb3ZlAAAAAAABAAAAAAAAAAZyZWFzb24AAAAAABA=",
        "AAAAAAAAAXVSZW1vdmVzIGNoZWNrcG9pbnQgYGNoZWNrcG9pbnRfaWRgIG9mIGBob2xkZXJgIG9uY2UgaXQgaXMgb2xkZXIgdGhhbiB0aGUgcmV0ZW50aW9uIHdpbmRvdywKYW5kIHBheXMgYGNhbGxlcmAgdGhlIGNsZWFudXAgcmV3YXJkLgoKIyBBdXRob3JpemF0aW9uCgpgY2FsbGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBDbGVhbnVwRXJyb3I6OlJlY29yZE5vdEZvdW5kYAotIGBDbGVhbnVwRXJyb3I6OlJlY29yZEFjdGl2ZWAKLSBgQ2xlYW51cEVycm9yOjpJbnN1ZmZpY2llbnRGdW5kYAotIGBDbGVhbnVwRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKCiMgRXZlbnRzCgpFbWl0cyBgY2xlYW5lZGAgYW5kIGByZXdhcmRfcGFpZGAuAAAAAAAAEmNsZWFudXBfY2hlY2twb2ludAAAAAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAADWNoZWNrcG9pbnRfaWQAAAAAAAAGAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAMQ2xlYW51cEVycm9y",
        "AAAAAAAAAV9SZW1vdmVzIHRoZSBleHBpcmVkIG9yIGZ1bGZpbGxlZCByZXNlcnZhdGlvbiBvZiBgYnV5ZXJgIGZvciBga2V5X2lkYCBhbmQgcGF5cyBgY2FsbGVyYCB0aGUKY2xlYW51cCByZXdhcmQuCgojIEF1dGhvcml6YXRpb24KCmBjYWxsZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYENsZWFudXBFcnJvcjo6UmVjb3JkTm90Rm91bmRgCi0gYENsZWFudXBFcnJvcjo6UmVjb3JkQWN0aXZlYAotIGBDbGVhbnVwRXJyb3I6Okluc3VmZmljaWVudEZ1bmRgCi0gYENsZWFudXBFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAoKIyBFdmVudHMKCkVtaXRzIGBjbGVhbmVkYCBhbmQgYHJld2FyZF9wYWlkYC4AAAAAE2NsZWFudXBfcmVzZXJ2YXRpb24AAAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABWJ1eWVyAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADENsZWFudXBFcnJvcg==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    cleanable: this.txFromJSON<CleanableStatus>,
        initialize: this.txFromJSON<Result<void>>,
        fund_cleanup: this.txFromJSON<Result<void>>,
        cleanup_order: this.txFromJSON<Result<void>>,
        cleanup_auction: this.txFromJSON<Result<void>>,
        cleanup_balance: this.txFromJSON<Result<void>>,
        cleanable_balance: this.txFromJSON<CleanableStatus>,
        cleanup_checkpoint: this.txFromJSON<Result<void>>,
        cleanup_reservation: this.txFromJSON<Result<void>>
  }
}