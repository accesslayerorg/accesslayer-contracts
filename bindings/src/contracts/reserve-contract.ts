// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: reserve-contract
// Interface SHA-256: 05afa313fa95be61ac36d4ae77ad41e8348c43ab0b75734029d7b58659721dfa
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




export type DataKey = {tag: "Admin", values: void} | {tag: "Reserve", values: readonly [string]} | {tag: "Liabilities", values: void} | {tag: "TotalReserve", values: void};

export const ReserveError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"NotPositiveAmount"},
  4: {message:"ArithmeticOverflow"},
  5: {message:"InsufficientReserve"},
  6: {message:"ExceedsDeploymentCap"}
}


export interface LiabilitiesSetEvent {
  admin: string;
  amount: i128;
  ledger: u32;
}


export interface ReserveAccruedEvent {
  accrued: i128;
  key_id: string;
  new_balance: i128;
}


export interface ReserveDeployedEvent {
  amount: i128;
  key_id: string;
  new_balance: i128;
}


export interface ReserveInitializedEvent {
  admin: string;
  ledger: u32;
}

export interface Client {
  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract by storing `admin` as the administrator.
   *
   * # Errors
   *
   * - `ReserveError::AlreadyInitialized` if an administrator is already stored.
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a is_solvent transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns `false` for negative liabilities; otherwise returns whether the stored aggregate reserves are greater than or equal to `liabilities`.
   */
  is_solvent: ({liabilities}: {liabilities: i128}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a accrue_reserve transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Accrues 5% of the swap fee amount into the reserve for `key_id`.
   *
   * # Errors
   *
   * - `ReserveError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   * - `ReserveError::NotPositiveAmount` if the amount does not satisfy the operation's positivity requirement.
   */
  accrue_reserve: ({key_id, fee_amount}: {key_id: string, fee_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a deploy_reserve transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Deploys reserve to the bonding curve, up to 50% of its current reserve.
   *
   * # Authorization
   *
   * The stored administrator address must authorize the call.
   *
   * # Errors
   *
   * - `ReserveError::ExceedsDeploymentCap` if the operation's required precondition is not satisfied.
   * - `ReserveError::InsufficientReserve` if the operation's required precondition is not satisfied.
   * - `ReserveError::NotInitialized` if required contract configuration has not been initialized or stored.
   * - `ReserveError::NotPositiveAmount` if the amount does not satisfy the operation's positivity requirement.
   */
  deploy_reserve: ({key_id, amount}: {key_id: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a total_reserves transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the stored aggregate reserve total, or `0` if no total is stored.
   */
  total_reserves: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_reserve_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the stored reserve balance for `key_id`, or `0` if no balance is stored.
   */
  get_reserve_balance: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a set_outstanding_liabilities transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Stores the outstanding liabilities amount. Negative amounts are rejected; zero is accepted.
   *
   * # Authorization
   *
   * The stored administrator address must authorize the call.
   *
   * # Errors
   *
   * - `ReserveError::NotInitialized` if no administrator is stored.
   * - `ReserveError::NotPositiveAmount` if `amount` is negative.
   */
  set_outstanding_liabilities: ({amount}: {amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABAAAAAAAAAAAAAAABUFkbWluAAAAAAAAAQAAAAAAAAAHUmVzZXJ2ZQAAAAABAAAAEwAAAAAAAAAAAAAAC0xpYWJpbGl0aWVzAAAAAAAAAAAAAAAADFRvdGFsUmVzZXJ2ZQ==",
        "AAAAAAAAAJhJbml0aWFsaXplcyB0aGUgY29udHJhY3QgYnkgc3RvcmluZyBgYWRtaW5gIGFzIHRoZSBhZG1pbmlzdHJhdG9yLgoKIyBFcnJvcnMKCi0gYFJlc2VydmVFcnJvcjo6QWxyZWFkeUluaXRpYWxpemVkYCBpZiBhbiBhZG1pbmlzdHJhdG9yIGlzIGFscmVhZHkgc3RvcmVkLgAAAAppbml0aWFsaXplAAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAxSZXNlcnZlRXJyb3I=",
        "AAAAAAAAAI1SZXR1cm5zIGBmYWxzZWAgZm9yIG5lZ2F0aXZlIGxpYWJpbGl0aWVzOyBvdGhlcndpc2UgcmV0dXJucyB3aGV0aGVyIHRoZSBzdG9yZWQgYWdncmVnYXRlIHJlc2VydmVzIGFyZSBncmVhdGVyIHRoYW4gb3IgZXF1YWwgdG8gYGxpYWJpbGl0aWVzYC4AAAAAAAAKaXNfc29sdmVudAAAAAAAAQAAAAAAAAALbGlhYmlsaXRpZXMAAAAACwAAAAEAAAAB",
        "AAAAAAAAARZBY2NydWVzIDUlIG9mIHRoZSBzd2FwIGZlZSBhbW91bnQgaW50byB0aGUgcmVzZXJ2ZSBmb3IgYGtleV9pZGAuCgojIEVycm9ycwoKLSBgUmVzZXJ2ZUVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgIGlmIGEgY2hlY2tlZCBhcml0aG1ldGljIG9wZXJhdGlvbiBvdmVyZmxvd3Mgb3IgdW5kZXJmbG93cy4KLSBgUmVzZXJ2ZUVycm9yOjpOb3RQb3NpdGl2ZUFtb3VudGAgaWYgdGhlIGFtb3VudCBkb2VzIG5vdCBzYXRpc2Z5IHRoZSBvcGVyYXRpb24ncyBwb3NpdGl2aXR5IHJlcXVpcmVtZW50LgAAAAAADmFjY3J1ZV9yZXNlcnZlAAAAAAACAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAACmZlZV9hbW91bnQAAAAAAAsAAAABAAAD6QAAAAsAAAfQAAAADFJlc2VydmVFcnJvcg==",
        "AAAAAAAAAjREZXBsb3lzIHJlc2VydmUgdG8gdGhlIGJvbmRpbmcgY3VydmUsIHVwIHRvIDUwJSBvZiBpdHMgY3VycmVudCByZXNlcnZlLgoKIyBBdXRob3JpemF0aW9uCgpUaGUgc3RvcmVkIGFkbWluaXN0cmF0b3IgYWRkcmVzcyBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBSZXNlcnZlRXJyb3I6OkV4Y2VlZHNEZXBsb3ltZW50Q2FwYCBpZiB0aGUgb3BlcmF0aW9uJ3MgcmVxdWlyZWQgcHJlY29uZGl0aW9uIGlzIG5vdCBzYXRpc2ZpZWQuCi0gYFJlc2VydmVFcnJvcjo6SW5zdWZmaWNpZW50UmVzZXJ2ZWAgaWYgdGhlIG9wZXJhdGlvbidzIHJlcXVpcmVkIHByZWNvbmRpdGlvbiBpcyBub3Qgc2F0aXNmaWVkLgotIGBSZXNlcnZlRXJyb3I6Ok5vdEluaXRpYWxpemVkYCBpZiByZXF1aXJlZCBjb250cmFjdCBjb25maWd1cmF0aW9uIGhhcyBub3QgYmVlbiBpbml0aWFsaXplZCBvciBzdG9yZWQuCi0gYFJlc2VydmVFcnJvcjo6Tm90UG9zaXRpdmVBbW91bnRgIGlmIHRoZSBhbW91bnQgZG9lcyBub3Qgc2F0aXNmeSB0aGUgb3BlcmF0aW9uJ3MgcG9zaXRpdml0eSByZXF1aXJlbWVudC4AAAAOZGVwbG95X3Jlc2VydmUAAAAAAAIAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAMUmVzZXJ2ZUVycm9y",
        "AAAAAAAAAElSZXR1cm5zIHRoZSBzdG9yZWQgYWdncmVnYXRlIHJlc2VydmUgdG90YWwsIG9yIGAwYCBpZiBubyB0b3RhbCBpcyBzdG9yZWQuAAAAAAAADnRvdGFsX3Jlc2VydmVzAAAAAAAAAAAAAQAAAAs=",
        "AAAABAAAAAAAAAAAAAAADFJlc2VydmVFcnJvcgAAAAYAAAAAAAAAEkFscmVhZHlJbml0aWFsaXplZAAAAAAAAQAAAAAAAAAOTm90SW5pdGlhbGl6ZWQAAAAAAAIAAAAAAAAAEU5vdFBvc2l0aXZlQW1vdW50AAAAAAAAAwAAAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAAEAAAAAAAAABNJbnN1ZmZpY2llbnRSZXNlcnZlAAAAAAUAAAAAAAAAFEV4Y2VlZHNEZXBsb3ltZW50Q2FwAAAABg==",
        "AAAAAAAAAFBSZXR1cm5zIHRoZSBzdG9yZWQgcmVzZXJ2ZSBiYWxhbmNlIGZvciBga2V5X2lkYCwgb3IgYDBgIGlmIG5vIGJhbGFuY2UgaXMgc3RvcmVkLgAAABNnZXRfcmVzZXJ2ZV9iYWxhbmNlAAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAAL",
        "AAAAAAAAAS9TdG9yZXMgdGhlIG91dHN0YW5kaW5nIGxpYWJpbGl0aWVzIGFtb3VudC4gTmVnYXRpdmUgYW1vdW50cyBhcmUgcmVqZWN0ZWQ7IHplcm8gaXMgYWNjZXB0ZWQuCgojIEF1dGhvcml6YXRpb24KClRoZSBzdG9yZWQgYWRtaW5pc3RyYXRvciBhZGRyZXNzIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFJlc2VydmVFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgIGlmIG5vIGFkbWluaXN0cmF0b3IgaXMgc3RvcmVkLgotIGBSZXNlcnZlRXJyb3I6Ok5vdFBvc2l0aXZlQW1vdW50YCBpZiBgYW1vdW50YCBpcyBuZWdhdGl2ZS4AAAAAG3NldF9vdXRzdGFuZGluZ19saWFiaWxpdGllcwAAAAABAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAxSZXNlcnZlRXJyb3I=",
        "AAAAAQAAAAAAAAAAAAAAE0xpYWJpbGl0aWVzU2V0RXZlbnQAAAAAAwAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAABmxlZGdlcgAAAAAABA==",
        "AAAAAQAAAAAAAAAAAAAAE1Jlc2VydmVBY2NydWVkRXZlbnQAAAAAAwAAAAAAAAAHYWNjcnVlZAAAAAALAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAC25ld19iYWxhbmNlAAAAAAs=",
        "AAAAAQAAAAAAAAAAAAAAFFJlc2VydmVEZXBsb3llZEV2ZW50AAAAAwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAC25ld19iYWxhbmNlAAAAAAs=",
        "AAAAAQAAAAAAAAAAAAAAF1Jlc2VydmVJbml0aWFsaXplZEV2ZW50AAAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGbGVkZ2VyAAAAAAAE" ]),
      options
    )
  }
  public readonly fromJSON = {
    initialize: this.txFromJSON<Result<void>>,
        is_solvent: this.txFromJSON<boolean>,
        accrue_reserve: this.txFromJSON<Result<i128>>,
        deploy_reserve: this.txFromJSON<Result<void>>,
        total_reserves: this.txFromJSON<i128>,
        get_reserve_balance: this.txFromJSON<i128>,
        set_outstanding_liabilities: this.txFromJSON<Result<void>>
  }
}