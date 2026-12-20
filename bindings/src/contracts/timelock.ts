// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: timelock
// Interface SHA-256: 9970e7260214918550ab265812448e5ab1ecbaa696689a3168190ac2a1a22af9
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
   */
  admin: (options?: MethodOptions) => Promise<AssembledTransaction<Result<string>>>

  /**
   * Construct and simulate a min_delay transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  min_delay: (options?: MethodOptions) => Promise<AssembledTransaction<u64>>

  /**
   * Construct and simulate a get_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_action: ({action_id}: {action_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<QueuedAction>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  initialize: ({admin, min_delay}: {admin: string, min_delay: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a queue_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  queue_action: ({action_type, params, eta}: {action_type: string, params: Buffer, eta: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a cancel_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  cancel_action: ({action_id}: {action_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_min_delay transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  set_min_delay: ({new_delay}: {new_delay: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a execute_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  execute_action: ({action_id}: {action_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a time_remaining transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  time_remaining: ({action_id}: {action_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a get_queued_actions transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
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
      new ContractSpec([ "AAAAAAAAAAAAAAAFYWRtaW4AAAAAAAAAAAAAAQAAA+kAAAATAAAH0AAAAA1UaW1lbG9ja0Vycm9yAAAA",
        "AAAAAAAAAAAAAAAJbWluX2RlbGF5AAAAAAAAAAAAAAEAAAAG",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABQAAAAAAAAAAAAAABUFkbWluAAAAAAAAAAAAAAAAAAAITWluRGVsYXkAAAAAAAAAAAAAAAxOZXh0QWN0aW9uSWQAAAAAAAAAAAAAAAlBY3RpdmVJZHMAAAAAAAABAAAAAAAAAAZBY3Rpb24AAAAAAAEAAAAG",
        "AAAAAAAAAAAAAAAKZ2V0X2FjdGlvbgAAAAAAAQAAAAAAAAAJYWN0aW9uX2lkAAAAAAAABgAAAAEAAAPpAAAH0AAAAAxRdWV1ZWRBY3Rpb24AAAfQAAAADVRpbWVsb2NrRXJyb3IAAAA=",
        "AAAAAAAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAltaW5fZGVsYXkAAAAAAAAGAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANVGltZWxvY2tFcnJvcgAAAA==",
        "AAAAAAAAAAAAAAAMcXVldWVfYWN0aW9uAAAAAwAAAAAAAAALYWN0aW9uX3R5cGUAAAAAEQAAAAAAAAAGcGFyYW1zAAAAAAAOAAAAAAAAAANldGEAAAAABgAAAAEAAAPpAAAABgAAB9AAAAANVGltZWxvY2tFcnJvcgAAAA==",
        "AAAAAAAAAAAAAAANY2FuY2VsX2FjdGlvbgAAAAAAAAEAAAAAAAAACWFjdGlvbl9pZAAAAAAAAAYAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UaW1lbG9ja0Vycm9yAAAA",
        "AAAAAAAAAAAAAAANc2V0X21pbl9kZWxheQAAAAAAAAEAAAAAAAAACW5ld19kZWxheQAAAAAAAAYAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UaW1lbG9ja0Vycm9yAAAA",
        "AAAAAAAAAAAAAAAOZXhlY3V0ZV9hY3Rpb24AAAAAAAEAAAAAAAAACWFjdGlvbl9pZAAAAAAAAAYAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UaW1lbG9ja0Vycm9yAAAA",
        "AAAAAAAAAAAAAAAOdGltZV9yZW1haW5pbmcAAAAAAAEAAAAAAAAACWFjdGlvbl9pZAAAAAAAAAYAAAABAAAD6QAAAAYAAAfQAAAADVRpbWVsb2NrRXJyb3IAAAA=",
        "AAAAAQAAAAAAAAAAAAAADFF1ZXVlZEFjdGlvbgAAAAUAAAAAAAAAC2FjdGlvbl90eXBlAAAAABEAAAAAAAAAA2V0YQAAAAAGAAAAAAAAAAJpZAAAAAAABgAAAAAAAAAGcGFyYW1zAAAAAAAOAAAAAAAAAAlxdWV1ZWRfYXQAAAAAAAAG",
        "AAAABAAAAAAAAAAAAAAADVRpbWVsb2NrRXJyb3IAAAAAAAAHAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAAA5NaW5EZWxheU5vdE1ldAAAAAAABAAAAAAAAAANVGltZVJlbWFpbmluZwAAAAAAAAUAAAAAAAAADkFjdGlvbk5vdEZvdW5kAAAAAAAGAAAAAAAAAAxJbnZhbGlkRGVsYXkAAAAH",
        "AAAAAAAAAAAAAAASZ2V0X3F1ZXVlZF9hY3Rpb25zAAAAAAAAAAAAAQAAA+oAAAfQAAAADFF1ZXVlZEFjdGlvbg==",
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