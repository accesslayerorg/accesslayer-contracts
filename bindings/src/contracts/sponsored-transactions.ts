// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: sponsored-transactions
// Interface SHA-256: 3c2558bd3711e9b069f67740c9ff066a8df30e80c08ef96b441adc6de9a2b8df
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
  /**
   * Contract has already been initialized.
   */
  1: {message:"AlreadyInitialized"},
  /**
   * Caller is not authorized to perform this action.
   */
  2: {message:"Unauthorized"},
  /**
   * Transaction nonce has already been used.
   */
  3: {message:"NonceUsed"},
  /**
   * Sponsored transaction has expired.
   */
  4: {message:"Expired"},
  /**
   * Fee amount is invalid or below the required minimum.
   */
  5: {message:"InvalidFee"}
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
   * Construct and simulate a is_used transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns `true` once `nonce` of `user` was used by a sponsored call.
   */
  is_used: ({user, nonce}: {user: string, nonce: u64}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a authorize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records a relayed invocation after the user has authenticated its nonce and expiry.
   * Execution of the target call remains atomic in the caller; this contract prevents replay.
   *
   * # Errors
   *
   * - `Error::Expired`
   * - `Error::InvalidFee`
   * - `Error::NonceUsed`
   */
  authorize: ({user, relayer, nonce, expires_at, max_fee}: {user: string, relayer: string, nonce: u64, expires_at: u64, max_fee: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAENSZXR1cm5zIGB0cnVlYCBvbmNlIGBub25jZWAgb2YgYHVzZXJgIHdhcyB1c2VkIGJ5IGEgc3BvbnNvcmVkIGNhbGwuAAAAAAdpc191c2VkAAAAAAIAAAAAAAAABHVzZXIAAAATAAAAAAAAAAVub25jZQAAAAAAAAYAAAABAAAAAQ==",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABQAAACZDb250cmFjdCBoYXMgYWxyZWFkeSBiZWVuIGluaXRpYWxpemVkLgAAAAAAEkFscmVhZHlJbml0aWFsaXplZAAAAAAAAQAAADBDYWxsZXIgaXMgbm90IGF1dGhvcml6ZWQgdG8gcGVyZm9ybSB0aGlzIGFjdGlvbi4AAAAMVW5hdXRob3JpemVkAAAAAgAAAChUcmFuc2FjdGlvbiBub25jZSBoYXMgYWxyZWFkeSBiZWVuIHVzZWQuAAAACU5vbmNlVXNlZAAAAAAAAAMAAAAiU3BvbnNvcmVkIHRyYW5zYWN0aW9uIGhhcyBleHBpcmVkLgAAAAAAB0V4cGlyZWQAAAAABAAAADRGZWUgYW1vdW50IGlzIGludmFsaWQgb3IgYmVsb3cgdGhlIHJlcXVpcmVkIG1pbmltdW0uAAAACkludmFsaWRGZWUAAAAAAAU=",
        "AAAAAAAAAPZSZWNvcmRzIGEgcmVsYXllZCBpbnZvY2F0aW9uIGFmdGVyIHRoZSB1c2VyIGhhcyBhdXRoZW50aWNhdGVkIGl0cyBub25jZSBhbmQgZXhwaXJ5LgpFeGVjdXRpb24gb2YgdGhlIHRhcmdldCBjYWxsIHJlbWFpbnMgYXRvbWljIGluIHRoZSBjYWxsZXI7IHRoaXMgY29udHJhY3QgcHJldmVudHMgcmVwbGF5LgoKIyBFcnJvcnMKCi0gYEVycm9yOjpFeHBpcmVkYAotIGBFcnJvcjo6SW52YWxpZEZlZWAKLSBgRXJyb3I6Ok5vbmNlVXNlZGAAAAAAAAlhdXRob3JpemUAAAAAAAAFAAAAAAAAAAR1c2VyAAAAEwAAAAAAAAAHcmVsYXllcgAAAAATAAAAAAAAAAVub25jZQAAAAAAAAYAAAAAAAAACmV4cGlyZXNfYXQAAAAAAAYAAAAAAAAAB21heF9mZWUAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAAD",
        "AAAAAAAAAIJJbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBgYWRtaW5gLgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    is_used: this.txFromJSON<boolean>,
        authorize: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>
  }
}