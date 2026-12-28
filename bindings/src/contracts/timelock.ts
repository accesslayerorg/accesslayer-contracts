// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: timelock
// Interface SHA-256: 93459d6c6a56fe8cb136504c18db5c1cec45e309c99d9e37ee1f466a9dc17bce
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




export type DataKey = {tag: "Admin", values: void} | {tag: "MinDelay", values: void} | {tag: "NextActionId", values: void} | {tag: "ActiveIds", values: void} | {tag: "Action", values: readonly [u64]};


export interface QueuedAction {
  action_type: string;
  eta: u64;
  id: u64;
  params: Buffer;
  queued_at: u64;
}

export const TimelockError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"MinDelayNotMet"},
  5: {message:"TimeRemaining"},
  6: {message:"ActionNotFound"},
  7: {message:"InvalidDelay"}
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
   * Construct and simulate a admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the timelock admin.
   *
   * # Errors
   *
   * - `TimelockError::NotInitialized`
   */
  admin: (options?: MethodOptions) => Promise<AssembledTransaction<Result<string>>>

  /**
   * Construct and simulate a min_delay transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the minimum delay in seconds, or `DEFAULT_MIN_DELAY` before initialization.
   */
  min_delay: (options?: MethodOptions) => Promise<AssembledTransaction<u64>>

  /**
   * Construct and simulate a get_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns queued action `action_id`.
   *
   * # Errors
   *
   * - `TimelockError::ActionNotFound`
   */
  get_action: ({action_id}: {action_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<QueuedAction>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the timelock with `admin` and the minimum delay, in seconds, between queuing
   * and executing an action. A `min_delay` of 0 uses `DEFAULT_MIN_DELAY` (48 hours).
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `TimelockError::AlreadyInitialized`
   */
  initialize: ({admin, min_delay}: {admin: string, min_delay: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a queue_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Queues an action of `action_type` with `params` to run at `eta`, and returns its id.
   * `eta` must be at least the minimum delay from now.
   *
   * # Authorization
   *
   * The stored admin must authorize the call.
   *
   * # Errors
   *
   * - `TimelockError::NotInitialized`
   * - `TimelockError::MinDelayNotMet`
   *
   * # Events
   *
   * Emits `ActionQueued`.
   */
  queue_action: ({action_type, params, eta}: {action_type: string, params: Buffer, eta: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a cancel_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Cancels queued action `action_id` and removes it from the queue.
   *
   * # Authorization
   *
   * The stored admin must authorize the call.
   *
   * # Errors
   *
   * - `TimelockError::NotInitialized`
   * - `TimelockError::ActionNotFound`
   *
   * # Events
   *
   * Emits `ActionCancelled`.
   */
  cancel_action: ({action_id}: {action_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_min_delay transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Changes the minimum delay, in seconds, for actions queued from now on.
   *
   * # Authorization
   *
   * The stored admin must authorize the call.
   *
   * # Errors
   *
   * - `TimelockError::NotInitialized`
   * - `TimelockError::InvalidDelay` if `new_delay` is 0.
   */
  set_min_delay: ({new_delay}: {new_delay: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a execute_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Marks action `action_id` as executed once its `eta` has passed and removes it from the
   * queue. The timelock records the execution; it does not call another contract.
   *
   * # Authorization
   *
   * The stored admin must authorize the call.
   *
   * # Errors
   *
   * - `TimelockError::NotInitialized`
   * - `TimelockError::ActionNotFound`
   * - `TimelockError::TimeRemaining`
   *
   * # Events
   *
   * Emits `ActionExecuted`.
   */
  execute_action: ({action_id}: {action_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a time_remaining transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the seconds left before action `action_id` can be executed, or 0 once it can.
   *
   * # Errors
   *
   * - `TimelockError::ActionNotFound`
   */
  time_remaining: ({action_id}: {action_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a get_queued_actions transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns every action that is queued and not yet executed or cancelled.
   */
  get_queued_actions: (options?: MethodOptions) => Promise<AssembledTransaction<Array<QueuedAction>>>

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
      new ContractSpec([ "AAAAAAAAAEhSZXR1cm5zIHRoZSB0aW1lbG9jayBhZG1pbi4KCiMgRXJyb3JzCgotIGBUaW1lbG9ja0Vycm9yOjpOb3RJbml0aWFsaXplZGAAAAAFYWRtaW4AAAAAAAAAAAAAAQAAA+kAAAATAAAH0AAAAA1UaW1lbG9ja0Vycm9yAAAA",
        "AAAAAAAAAFNSZXR1cm5zIHRoZSBtaW5pbXVtIGRlbGF5IGluIHNlY29uZHMsIG9yIGBERUZBVUxUX01JTl9ERUxBWWAgYmVmb3JlIGluaXRpYWxpemF0aW9uLgAAAAAJbWluX2RlbGF5AAAAAAAAAAAAAAEAAAAG",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABQAAAAAAAAAAAAAABUFkbWluAAAAAAAAAAAAAAAAAAAITWluRGVsYXkAAAAAAAAAAAAAAAxOZXh0QWN0aW9uSWQAAAAAAAAAAAAAAAlBY3RpdmVJZHMAAAAAAAABAAAAAAAAAAZBY3Rpb24AAAAAAAEAAAAG",
        "AAAAAAAAAE9SZXR1cm5zIHF1ZXVlZCBhY3Rpb24gYGFjdGlvbl9pZGAuCgojIEVycm9ycwoKLSBgVGltZWxvY2tFcnJvcjo6QWN0aW9uTm90Rm91bmRgAAAAAApnZXRfYWN0aW9uAAAAAAABAAAAAAAAAAlhY3Rpb25faWQAAAAAAAAGAAAAAQAAA+kAAAfQAAAADFF1ZXVlZEFjdGlvbgAAB9AAAAANVGltZWxvY2tFcnJvcgAAAA==",
        "AAAAAAAAAQ1Jbml0aWFsaXplcyB0aGUgdGltZWxvY2sgd2l0aCBgYWRtaW5gIGFuZCB0aGUgbWluaW11bSBkZWxheSwgaW4gc2Vjb25kcywgYmV0d2VlbiBxdWV1aW5nCmFuZCBleGVjdXRpbmcgYW4gYWN0aW9uLiBBIGBtaW5fZGVsYXlgIG9mIDAgdXNlcyBgREVGQVVMVF9NSU5fREVMQVlgICg0OCBob3VycykuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgVGltZWxvY2tFcnJvcjo6QWxyZWFkeUluaXRpYWxpemVkYAAAAAAAAAppbml0aWFsaXplAAAAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAACW1pbl9kZWxheQAAAAAAAAYAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UaW1lbG9ja0Vycm9yAAAA",
        "AAAAAAAAATNRdWV1ZXMgYW4gYWN0aW9uIG9mIGBhY3Rpb25fdHlwZWAgd2l0aCBgcGFyYW1zYCB0byBydW4gYXQgYGV0YWAsIGFuZCByZXR1cm5zIGl0cyBpZC4KYGV0YWAgbXVzdCBiZSBhdCBsZWFzdCB0aGUgbWluaW11bSBkZWxheSBmcm9tIG5vdy4KCiMgQXV0aG9yaXphdGlvbgoKVGhlIHN0b3JlZCBhZG1pbiBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBUaW1lbG9ja0Vycm9yOjpOb3RJbml0aWFsaXplZGAKLSBgVGltZWxvY2tFcnJvcjo6TWluRGVsYXlOb3RNZXRgCgojIEV2ZW50cwoKRW1pdHMgYEFjdGlvblF1ZXVlZGAuAAAAAAxxdWV1ZV9hY3Rpb24AAAADAAAAAAAAAAthY3Rpb25fdHlwZQAAAAARAAAAAAAAAAZwYXJhbXMAAAAAAA4AAAAAAAAAA2V0YQAAAAAGAAAAAQAAA+kAAAAGAAAH0AAAAA1UaW1lbG9ja0Vycm9yAAAA",
        "AAAAAAAAAO9DYW5jZWxzIHF1ZXVlZCBhY3Rpb24gYGFjdGlvbl9pZGAgYW5kIHJlbW92ZXMgaXQgZnJvbSB0aGUgcXVldWUuCgojIEF1dGhvcml6YXRpb24KClRoZSBzdG9yZWQgYWRtaW4gbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgVGltZWxvY2tFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYFRpbWVsb2NrRXJyb3I6OkFjdGlvbk5vdEZvdW5kYAoKIyBFdmVudHMKCkVtaXRzIGBBY3Rpb25DYW5jZWxsZWRgLgAAAAANY2FuY2VsX2FjdGlvbgAAAAAAAAEAAAAAAAAACWFjdGlvbl9pZAAAAAAAAAYAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UaW1lbG9ja0Vycm9yAAAA",
        "AAAAAAAAAORDaGFuZ2VzIHRoZSBtaW5pbXVtIGRlbGF5LCBpbiBzZWNvbmRzLCBmb3IgYWN0aW9ucyBxdWV1ZWQgZnJvbSBub3cgb24uCgojIEF1dGhvcml6YXRpb24KClRoZSBzdG9yZWQgYWRtaW4gbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgVGltZWxvY2tFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYFRpbWVsb2NrRXJyb3I6OkludmFsaWREZWxheWAgaWYgYG5ld19kZWxheWAgaXMgMC4AAAANc2V0X21pbl9kZWxheQAAAAAAAAEAAAAAAAAACW5ld19kZWxheQAAAAAAAAYAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UaW1lbG9ja0Vycm9yAAAA",
        "AAAAAAAAAXNNYXJrcyBhY3Rpb24gYGFjdGlvbl9pZGAgYXMgZXhlY3V0ZWQgb25jZSBpdHMgYGV0YWAgaGFzIHBhc3NlZCBhbmQgcmVtb3ZlcyBpdCBmcm9tIHRoZQpxdWV1ZS4gVGhlIHRpbWVsb2NrIHJlY29yZHMgdGhlIGV4ZWN1dGlvbjsgaXQgZG9lcyBub3QgY2FsbCBhbm90aGVyIGNvbnRyYWN0LgoKIyBBdXRob3JpemF0aW9uCgpUaGUgc3RvcmVkIGFkbWluIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFRpbWVsb2NrRXJyb3I6Ok5vdEluaXRpYWxpemVkYAotIGBUaW1lbG9ja0Vycm9yOjpBY3Rpb25Ob3RGb3VuZGAKLSBgVGltZWxvY2tFcnJvcjo6VGltZVJlbWFpbmluZ2AKCiMgRXZlbnRzCgpFbWl0cyBgQWN0aW9uRXhlY3V0ZWRgLgAAAAAOZXhlY3V0ZV9hY3Rpb24AAAAAAAEAAAAAAAAACWFjdGlvbl9pZAAAAAAAAAYAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UaW1lbG9ja0Vycm9yAAAA",
        "AAAAAAAAAIJSZXR1cm5zIHRoZSBzZWNvbmRzIGxlZnQgYmVmb3JlIGFjdGlvbiBgYWN0aW9uX2lkYCBjYW4gYmUgZXhlY3V0ZWQsIG9yIDAgb25jZSBpdCBjYW4uCgojIEVycm9ycwoKLSBgVGltZWxvY2tFcnJvcjo6QWN0aW9uTm90Rm91bmRgAAAAAAAOdGltZV9yZW1haW5pbmcAAAAAAAEAAAAAAAAACWFjdGlvbl9pZAAAAAAAAAYAAAABAAAD6QAAAAYAAAfQAAAADVRpbWVsb2NrRXJyb3IAAAA=",
        "AAAAAQAAAAAAAAAAAAAADFF1ZXVlZEFjdGlvbgAAAAUAAAAAAAAAC2FjdGlvbl90eXBlAAAAABEAAAAAAAAAA2V0YQAAAAAGAAAAAAAAAAJpZAAAAAAABgAAAAAAAAAGcGFyYW1zAAAAAAAOAAAAAAAAAAlxdWV1ZWRfYXQAAAAAAAAG",
        "AAAABAAAAAAAAAAAAAAADVRpbWVsb2NrRXJyb3IAAAAAAAAHAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAAA5NaW5EZWxheU5vdE1ldAAAAAAABAAAAAAAAAANVGltZVJlbWFpbmluZwAAAAAAAAUAAAAAAAAADkFjdGlvbk5vdEZvdW5kAAAAAAAGAAAAAAAAAAxJbnZhbGlkRGVsYXkAAAAH",
        "AAAAAAAAAEZSZXR1cm5zIGV2ZXJ5IGFjdGlvbiB0aGF0IGlzIHF1ZXVlZCBhbmQgbm90IHlldCBleGVjdXRlZCBvciBjYW5jZWxsZWQuAAAAAAASZ2V0X3F1ZXVlZF9hY3Rpb25zAAAAAAAAAAAAAQAAA+oAAAfQAAAADFF1ZXVlZEFjdGlvbg==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    admin: this.txFromJSON<Result<string>>,
        min_delay: this.txFromJSON<u64>,
        get_action: this.txFromJSON<Result<QueuedAction>>,
        initialize: this.txFromJSON<Result<void>>,
        queue_action: this.txFromJSON<Result<u64>>,
        cancel_action: this.txFromJSON<Result<void>>,
        set_min_delay: this.txFromJSON<Result<void>>,
        execute_action: this.txFromJSON<Result<void>>,
        time_remaining: this.txFromJSON<Result<u64>>,
        get_queued_actions: this.txFromJSON<Array<QueuedAction>>
  }
}