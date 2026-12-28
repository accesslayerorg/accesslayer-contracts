// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: social-metadata-contract
// Interface SHA-256: 065489dec03e083b31cabac22218cdc79765e07d80728e504fea59033cffbea7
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




export const Errors = {
  1: {message:"AlreadyInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"NameTooLong"},
  4: {message:"MissingKey"}
}


export interface SocialMetadata {
  avatar_cid: string;
  bio: string;
  discord: string;
  display_name: string;
  twitter: string;
  website: string;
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

export const Errors_2 = {
  1: {message:"Reentrant"}
}

export interface Client {
  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract with `admin`.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `Error::AlreadyInitialized`
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a register_key transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Registers `creator` as the owner of `key`, so they can set its social metadata.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `Error::Unauthorized`
   */
  register_key: ({admin, key, creator}: {admin: string, key: string, creator: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_social_metadata transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the social metadata of `key`.
   *
   * # Errors
   *
   * - `Error::MissingKey`
   */
  get_social_metadata: ({key}: {key: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<SocialMetadata>>>

  /**
   * Construct and simulate a set_social_metadata transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets the social metadata of `key`. Only the creator registered for `key` can set it.
   *
   * # Authorization
   *
   * The creator registered for `key` must authorize the call.
   *
   * # Errors
   *
   * - `Error::MissingKey`
   * - `Error::NameTooLong`
   *
   * # Events
   *
   * Emits `metadata`.
   */
  set_social_metadata: ({key, data}: {key: string, data: SocialMetadata}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABAAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAACAAAAAAAAAAtOYW1lVG9vTG9uZwAAAAADAAAAAAAAAApNaXNzaW5nS2V5AAAAAAAE",
        "AAAAAAAAAIJJbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBgYWRtaW5gLgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAKVSZWdpc3RlcnMgYGNyZWF0b3JgIGFzIHRoZSBvd25lciBvZiBga2V5YCwgc28gdGhleSBjYW4gc2V0IGl0cyBzb2NpYWwgbWV0YWRhdGEuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6OlVuYXV0aG9yaXplZGAAAAAAAAAMcmVnaXN0ZXJfa2V5AAAAAwAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAANrZXkAAAAAEwAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAQAAAAAAAAAAAAAADlNvY2lhbE1ldGFkYXRhAAAAAAAGAAAAAAAAAAphdmF0YXJfY2lkAAAAAAAQAAAAAAAAAANiaW8AAAAAEAAAAAAAAAAHZGlzY29yZAAAAAAQAAAAAAAAAAxkaXNwbGF5X25hbWUAAAAQAAAAAAAAAAd0d2l0dGVyAAAAABAAAAAAAAAAB3dlYnNpdGUAAAAAEA==",
        "AAAAAAAAAEZSZXR1cm5zIHRoZSBzb2NpYWwgbWV0YWRhdGEgb2YgYGtleWAuCgojIEVycm9ycwoKLSBgRXJyb3I6Ok1pc3NpbmdLZXlgAAAAAAATZ2V0X3NvY2lhbF9tZXRhZGF0YQAAAAABAAAAAAAAAANrZXkAAAAAEwAAAAEAAAPpAAAH0AAAAA5Tb2NpYWxNZXRhZGF0YQAAAAAAAw==",
        "AAAAAAAAAPVTZXRzIHRoZSBzb2NpYWwgbWV0YWRhdGEgb2YgYGtleWAuIE9ubHkgdGhlIGNyZWF0b3IgcmVnaXN0ZXJlZCBmb3IgYGtleWAgY2FuIHNldCBpdC4KCiMgQXV0aG9yaXphdGlvbgoKVGhlIGNyZWF0b3IgcmVnaXN0ZXJlZCBmb3IgYGtleWAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6Ok1pc3NpbmdLZXlgCi0gYEVycm9yOjpOYW1lVG9vTG9uZ2AKCiMgRXZlbnRzCgpFbWl0cyBgbWV0YWRhdGFgLgAAAAAAABNzZXRfc29jaWFsX21ldGFkYXRhAAAAAAIAAAAAAAAAA2tleQAAAAATAAAAAAAAAARkYXRhAAAH0AAAAA5Tb2NpYWxNZXRhZGF0YQAAAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    initialize: this.txFromJSON<Result<void>>,
        register_key: this.txFromJSON<Result<void>>,
        get_social_metadata: this.txFromJSON<Result<SocialMetadata>>,
        set_social_metadata: this.txFromJSON<Result<void>>
  }
}