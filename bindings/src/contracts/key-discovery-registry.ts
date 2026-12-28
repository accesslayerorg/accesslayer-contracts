// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: key-discovery-registry
// Interface SHA-256: 2d58a564956f348cab585cde176557850f6e52a422d40d1935bb4041b36ab3af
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




export type DataKey = {tag: "Admin", values: void} | {tag: "Initialised", values: void} | {tag: "Registrar", values: readonly [string]} | {tag: "Recorder", values: readonly [string]} | {tag: "KeyInfo", values: readonly [string]} | {tag: "KeyIndex", values: void} | {tag: "Volume", values: readonly [string]};


/**
 * Registration metadata for a discovered key.
 */
export interface KeyInfo {
  creator: string;
  deploy_timestamp: u64;
  key_id: string;
}


/**
 * A single volume observation recorded by the bonding curve.
 */
export interface VolumeEntry {
  amount: i128;
  timestamp: u64;
}


/**
 * One row returned by `get_trending`.
 */
export interface TrendingEntry {
  deploy_timestamp: u64;
  key_id: string;
  volume_24h: i128;
}

export const DiscoveryError = {
  1: {message:"AlreadyInitialised"},
  2: {message:"NotInitialised"},
  3: {message:"Unauthorized"},
  4: {message:"AlreadyRegistered"},
  5: {message:"KeyNotRegistered"},
  6: {message:"NotPositiveAmount"},
  7: {message:"ArithmeticOverflow"}
}

export interface Client {
  /**
   * Construct and simulate a prune transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Removes volume records older than 48 hours for `key_id`. Callable by
   * anyone; it is a pure housekeeping operation.
   */
  prune: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a initialise transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * One-time setup: records the admin allowed to manage authorisations.
   *
   * # Errors
   *
   * - `DiscoveryError::AlreadyInitialised` if the contract has already been initialised.
   */
  initialise: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_key_info transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: registration metadata for a key, if registered.
   */
  get_key_info: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<KeyInfo>>>

  /**
   * Construct and simulate a get_new_keys transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: up to `limit` keys deployed at or after `since_timestamp`,
   * newest first.
   */
  get_new_keys: ({since_timestamp, limit}: {since_timestamp: u64, limit: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Array<string>>>

  /**
   * Construct and simulate a get_trending transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: the top `limit` keys by 24h volume, descending. Keys with
   * zero 24h volume are omitted. Ties are broken by earlier deployment.
   */
  get_trending: ({limit}: {limit: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Array<TrendingEntry>>>

  /**
   * Construct and simulate a register_key transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Registers a newly deployed key. Called by the factory (or a relayer)
   * when a `KeyDeployed` event fires.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `DiscoveryError::AlreadyRegistered` if the operation's required precondition is not satisfied.
   * - `DiscoveryError::NotInitialised` if the contract has not been initialised.
   * - `DiscoveryError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
   */
  register_key: ({caller, key_id, creator}: {caller: string, key_id: string, creator: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_recorder transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Admin allows `recorder` to report trade volume.
   */
  set_recorder: ({recorder, allowed}: {recorder: string, allowed: boolean}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a record_volume transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records trade volume for `key_id`. Called by the bonding curve on each
   * trade. Prunes records older than 48 hours, then appends the new one.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `DiscoveryError::KeyNotRegistered` if the operation's required precondition is not satisfied.
   * - `DiscoveryError::NotInitialised` if the contract has not been initialised.
   * - `DiscoveryError::NotPositiveAmount` if the amount does not satisfy the operation's positivity requirement.
   * - `DiscoveryError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
   */
  record_volume: ({caller, key_id, amount}: {caller: string, key_id: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_registrar transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Admin allows `registrar` to register newly deployed keys.
   */
  set_registrar: ({registrar, allowed}: {registrar: string, allowed: boolean}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_volume_24h transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: 24h rolling volume for a single key.
   */
  get_volume_24h: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_volume_entries transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: all retained volume records for a key (newest last).
   */
  get_volume_entries: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Array<VolumeEntry>>>

  /**
   * Construct and simulate a get_registered_count transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: number of registered keys.
   */
  get_registered_count: (options?: MethodOptions) => Promise<AssembledTransaction<u32>>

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
      new ContractSpec([ "AAAAAAAAAHFSZW1vdmVzIHZvbHVtZSByZWNvcmRzIG9sZGVyIHRoYW4gNDggaG91cnMgZm9yIGBrZXlfaWRgLiBDYWxsYWJsZSBieQphbnlvbmU7IGl0IGlzIGEgcHVyZSBob3VzZWtlZXBpbmcgb3BlcmF0aW9uLgAAAAAAAAVwcnVuZQAAAAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAAB",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABwAAAAAAAAAAAAAABUFkbWluAAAAAAAAAAAAAAAAAAALSW5pdGlhbGlzZWQAAAAAAQAAAAAAAAAJUmVnaXN0cmFyAAAAAAAAAQAAABMAAAABAAAAAAAAAAhSZWNvcmRlcgAAAAEAAAATAAAAAQAAAAAAAAAHS2V5SW5mbwAAAAABAAAAEwAAAAAAAAAAAAAACEtleUluZGV4AAAAAQAAAAAAAAAGVm9sdW1lAAAAAAABAAAAEw==",
        "AAAAAQAAACtSZWdpc3RyYXRpb24gbWV0YWRhdGEgZm9yIGEgZGlzY292ZXJlZCBrZXkuAAAAAAAAAAAHS2V5SW5mbwAAAAADAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAAEGRlcGxveV90aW1lc3RhbXAAAAAGAAAAAAAAAAZrZXlfaWQAAAAAABM=",
        "AAAAAAAAAKNPbmUtdGltZSBzZXR1cDogcmVjb3JkcyB0aGUgYWRtaW4gYWxsb3dlZCB0byBtYW5hZ2UgYXV0aG9yaXNhdGlvbnMuCgojIEVycm9ycwoKLSBgRGlzY292ZXJ5RXJyb3I6OkFscmVhZHlJbml0aWFsaXNlZGAgaWYgdGhlIGNvbnRyYWN0IGhhcyBhbHJlYWR5IGJlZW4gaW5pdGlhbGlzZWQuAAAAAAppbml0aWFsaXNlAAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA5EaXNjb3ZlcnlFcnJvcgAA",
        "AAAAAAAAAD9SZWFkLW9ubHkgdmlldzogcmVnaXN0cmF0aW9uIG1ldGFkYXRhIGZvciBhIGtleSwgaWYgcmVnaXN0ZXJlZC4AAAAADGdldF9rZXlfaW5mbwAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAPoAAAH0AAAAAdLZXlJbmZvAA==",
        "AAAAAAAAAFhSZWFkLW9ubHkgdmlldzogdXAgdG8gYGxpbWl0YCBrZXlzIGRlcGxveWVkIGF0IG9yIGFmdGVyIGBzaW5jZV90aW1lc3RhbXBgLApuZXdlc3QgZmlyc3QuAAAADGdldF9uZXdfa2V5cwAAAAIAAAAAAAAAD3NpbmNlX3RpbWVzdGFtcAAAAAAGAAAAAAAAAAVsaW1pdAAAAAAAAAQAAAABAAAD6gAAABM=",
        "AAAAAAAAAI1SZWFkLW9ubHkgdmlldzogdGhlIHRvcCBgbGltaXRgIGtleXMgYnkgMjRoIHZvbHVtZSwgZGVzY2VuZGluZy4gS2V5cyB3aXRoCnplcm8gMjRoIHZvbHVtZSBhcmUgb21pdHRlZC4gVGllcyBhcmUgYnJva2VuIGJ5IGVhcmxpZXIgZGVwbG95bWVudC4AAAAAAAAMZ2V0X3RyZW5kaW5nAAAAAQAAAAAAAAAFbGltaXQAAAAAAAAEAAAAAQAAA+oAAAfQAAAADVRyZW5kaW5nRW50cnkAAAA=",
        "AAAAAAAAAcZSZWdpc3RlcnMgYSBuZXdseSBkZXBsb3llZCBrZXkuIENhbGxlZCBieSB0aGUgZmFjdG9yeSAob3IgYSByZWxheWVyKQp3aGVuIGEgYEtleURlcGxveWVkYCBldmVudCBmaXJlcy4KCiMgQXV0aG9yaXphdGlvbgoKYGNhbGxlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRGlzY292ZXJ5RXJyb3I6OkFscmVhZHlSZWdpc3RlcmVkYCBpZiB0aGUgb3BlcmF0aW9uJ3MgcmVxdWlyZWQgcHJlY29uZGl0aW9uIGlzIG5vdCBzYXRpc2ZpZWQuCi0gYERpc2NvdmVyeUVycm9yOjpOb3RJbml0aWFsaXNlZGAgaWYgdGhlIGNvbnRyYWN0IGhhcyBub3QgYmVlbiBpbml0aWFsaXNlZC4KLSBgRGlzY292ZXJ5RXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIGNhbGxlciBvciBzdXBwbGllZCBhZGRyZXNzIGRvZXMgbm90IG1lZXQgdGhlIHJlcXVpcmVkIGF1dGhvcml6YXRpb24gY2hlY2suAAAAAAAMcmVnaXN0ZXJfa2V5AAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADkRpc2NvdmVyeUVycm9yAAA=",
        "AAAAAAAAAC9BZG1pbiBhbGxvd3MgYHJlY29yZGVyYCB0byByZXBvcnQgdHJhZGUgdm9sdW1lLgAAAAAMc2V0X3JlY29yZGVyAAAAAgAAAAAAAAAIcmVjb3JkZXIAAAATAAAAAAAAAAdhbGxvd2VkAAAAAAEAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA5EaXNjb3ZlcnlFcnJvcgAA",
        "AAAAAAAAAldSZWNvcmRzIHRyYWRlIHZvbHVtZSBmb3IgYGtleV9pZGAuIENhbGxlZCBieSB0aGUgYm9uZGluZyBjdXJ2ZSBvbiBlYWNoCnRyYWRlLiBQcnVuZXMgcmVjb3JkcyBvbGRlciB0aGFuIDQ4IGhvdXJzLCB0aGVuIGFwcGVuZHMgdGhlIG5ldyBvbmUuCgojIEF1dGhvcml6YXRpb24KCmBjYWxsZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYERpc2NvdmVyeUVycm9yOjpLZXlOb3RSZWdpc3RlcmVkYCBpZiB0aGUgb3BlcmF0aW9uJ3MgcmVxdWlyZWQgcHJlY29uZGl0aW9uIGlzIG5vdCBzYXRpc2ZpZWQuCi0gYERpc2NvdmVyeUVycm9yOjpOb3RJbml0aWFsaXNlZGAgaWYgdGhlIGNvbnRyYWN0IGhhcyBub3QgYmVlbiBpbml0aWFsaXNlZC4KLSBgRGlzY292ZXJ5RXJyb3I6Ok5vdFBvc2l0aXZlQW1vdW50YCBpZiB0aGUgYW1vdW50IGRvZXMgbm90IHNhdGlzZnkgdGhlIG9wZXJhdGlvbidzIHBvc2l0aXZpdHkgcmVxdWlyZW1lbnQuCi0gYERpc2NvdmVyeUVycm9yOjpVbmF1dGhvcml6ZWRgIGlmIHRoZSBjYWxsZXIgb3Igc3VwcGxpZWQgYWRkcmVzcyBkb2VzIG5vdCBtZWV0IHRoZSByZXF1aXJlZCBhdXRob3JpemF0aW9uIGNoZWNrLgAAAAANcmVjb3JkX3ZvbHVtZQAAAAAAAAMAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA5EaXNjb3ZlcnlFcnJvcgAA",
        "AAAAAAAAADlBZG1pbiBhbGxvd3MgYHJlZ2lzdHJhcmAgdG8gcmVnaXN0ZXIgbmV3bHkgZGVwbG95ZWQga2V5cy4AAAAAAAANc2V0X3JlZ2lzdHJhcgAAAAAAAAIAAAAAAAAACXJlZ2lzdHJhcgAAAAAAABMAAAAAAAAAB2FsbG93ZWQAAAAAAQAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADkRpc2NvdmVyeUVycm9yAAA=",
        "AAAAAQAAADpBIHNpbmdsZSB2b2x1bWUgb2JzZXJ2YXRpb24gcmVjb3JkZWQgYnkgdGhlIGJvbmRpbmcgY3VydmUuAAAAAAAAAAAAC1ZvbHVtZUVudHJ5AAAAAAIAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAJdGltZXN0YW1wAAAAAAAABg==",
        "AAAAAAAAADRSZWFkLW9ubHkgdmlldzogMjRoIHJvbGxpbmcgdm9sdW1lIGZvciBhIHNpbmdsZSBrZXkuAAAADmdldF92b2x1bWVfMjRoAAAAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAACw==",
        "AAAAAQAAACNPbmUgcm93IHJldHVybmVkIGJ5IGBnZXRfdHJlbmRpbmdgLgAAAAAAAAAADVRyZW5kaW5nRW50cnkAAAAAAAADAAAAAAAAABBkZXBsb3lfdGltZXN0YW1wAAAABgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAp2b2x1bWVfMjRoAAAAAAAL",
        "AAAABAAAAAAAAAAAAAAADkRpc2NvdmVyeUVycm9yAAAAAAAHAAAAAAAAABJBbHJlYWR5SW5pdGlhbGlzZWQAAAAAAAEAAAAAAAAADk5vdEluaXRpYWxpc2VkAAAAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAABFBbHJlYWR5UmVnaXN0ZXJlZAAAAAAAAAQAAAAAAAAAEEtleU5vdFJlZ2lzdGVyZWQAAAAFAAAAAAAAABFOb3RQb3NpdGl2ZUFtb3VudAAAAAAAAAYAAAAAAAAAEkFyaXRobWV0aWNPdmVyZmxvdwAAAAAABw==",
        "AAAAAAAAAERSZWFkLW9ubHkgdmlldzogYWxsIHJldGFpbmVkIHZvbHVtZSByZWNvcmRzIGZvciBhIGtleSAobmV3ZXN0IGxhc3QpLgAAABJnZXRfdm9sdW1lX2VudHJpZXMAAAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAPqAAAH0AAAAAtWb2x1bWVFbnRyeQA=",
        "AAAAAAAAACpSZWFkLW9ubHkgdmlldzogbnVtYmVyIG9mIHJlZ2lzdGVyZWQga2V5cy4AAAAAABRnZXRfcmVnaXN0ZXJlZF9jb3VudAAAAAAAAAABAAAABA==" ]),
      options
    )
  }
  public readonly fromJSON = {
    prune: this.txFromJSON<boolean>,
        initialise: this.txFromJSON<Result<void>>,
        get_key_info: this.txFromJSON<Option<KeyInfo>>,
        get_new_keys: this.txFromJSON<Array<string>>,
        get_trending: this.txFromJSON<Array<TrendingEntry>>,
        register_key: this.txFromJSON<Result<void>>,
        set_recorder: this.txFromJSON<Result<void>>,
        record_volume: this.txFromJSON<Result<void>>,
        set_registrar: this.txFromJSON<Result<void>>,
        get_volume_24h: this.txFromJSON<i128>,
        get_volume_entries: this.txFromJSON<Array<VolumeEntry>>,
        get_registered_count: this.txFromJSON<u32>
  }
}