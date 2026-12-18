// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: sponsored-transactions
// Interface SHA-256: d6e9d33e43bd433268665f499432c5c6006951670bc63c8063ef004d29e41555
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