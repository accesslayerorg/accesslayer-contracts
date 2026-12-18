// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: fee-discount-contract
// Interface SHA-256: d0bc72ddb091608309c900364228319522171d740e0b55490579110a31ce2d10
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





export interface Tier {
  discount_bps: u32;
  threshold: i128;
}

export const Errors = {
  1: {message:"AlreadyInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"InvalidTier"},
  4: {message:"Overflow"}
}


export interface Discount {
  discount_bps: u32;
  tier: u32;
}

export const Errors_2 = {
  1: {message:"Reentrant"}
}

export interface Client {
  /**
   * Construct and simulate a set_tiers transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Replaces the volume discount tiers. `caller` must be the stored admin.
   * 
   * # Authorization
   * 
   * `caller` must authorize the call.
   * 
   * # Errors
   * 
   * - `Error::Unauthorized`
   * - `Error::InvalidTier`
   */
  set_tiers: ({caller, tiers}: {caller: string, tiers: Array<Tier>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract with `admin` and an empty list of discount tiers.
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
   * Construct and simulate a get_discount transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the fee discount tier of `wallet` from its recorded volume. A wallet with no
   * recorded volume gets tier 0 and no discount.
   */
  get_discount: ({wallet}: {wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<Discount>>

  /**
   * Construct and simulate a record_volume transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Adds `amount` to `wallet`'s trading volume in the current window and returns its discount
   * tier. The volume resets when a new window starts.
   * 
   * # Authorization
   * 
   * `wallet` must authorize the call.
   * 
   * # Errors
   * 
   * - `Error::InvalidTier`
   * - `Error::Overflow`
   * 
   * # Events
   * 
   * Emits `tier`.
   */
  record_volume: ({wallet, amount}: {wallet: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Discount>>>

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
      new ContractSpec([ "AAAAAQAAAAAAAAAAAAAABFRpZXIAAAACAAAAAAAAAAxkaXNjb3VudF9icHMAAAAEAAAAAAAAAAl0aHJlc2hvbGQAAAAAAAAL",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABAAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAACAAAAAAAAAAtJbnZhbGlkVGllcgAAAAADAAAAAAAAAAhPdmVyZmxvdwAAAAQ=",
        "AAAAAAAAALRSZXBsYWNlcyB0aGUgdm9sdW1lIGRpc2NvdW50IHRpZXJzLiBgY2FsbGVyYCBtdXN0IGJlIHRoZSBzdG9yZWQgYWRtaW4uCgojIEF1dGhvcml6YXRpb24KCmBjYWxsZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYEVycm9yOjpJbnZhbGlkVGllcmAAAAAJc2V0X3RpZXJzAAAAAAAAAgAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAV0aWVycwAAAAAAA+oAAAfQAAAABFRpZXIAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAAAAAKZJbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBgYWRtaW5gIGFuZCBhbiBlbXB0eSBsaXN0IG9mIGRpc2NvdW50IHRpZXJzLgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAQAAAAAAAAAAAAAACERpc2NvdW50AAAAAgAAAAAAAAAMZGlzY291bnRfYnBzAAAABAAAAAAAAAAEdGllcgAAAAQ=",
        "AAAAAAAAAIFSZXR1cm5zIHRoZSBmZWUgZGlzY291bnQgdGllciBvZiBgd2FsbGV0YCBmcm9tIGl0cyByZWNvcmRlZCB2b2x1bWUuIEEgd2FsbGV0IHdpdGggbm8KcmVjb3JkZWQgdm9sdW1lIGdldHMgdGllciAwIGFuZCBubyBkaXNjb3VudC4AAAAAAAAMZ2V0X2Rpc2NvdW50AAAAAQAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAQAAB9AAAAAIRGlzY291bnQ=",
        "AAAAAAAAAQ5BZGRzIGBhbW91bnRgIHRvIGB3YWxsZXRgJ3MgdHJhZGluZyB2b2x1bWUgaW4gdGhlIGN1cnJlbnQgd2luZG93IGFuZCByZXR1cm5zIGl0cyBkaXNjb3VudAp0aWVyLiBUaGUgdm9sdW1lIHJlc2V0cyB3aGVuIGEgbmV3IHdpbmRvdyBzdGFydHMuCgojIEF1dGhvcml6YXRpb24KCmB3YWxsZXRgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpJbnZhbGlkVGllcmAKLSBgRXJyb3I6Ok92ZXJmbG93YAoKIyBFdmVudHMKCkVtaXRzIGB0aWVyYC4AAAAAAA1yZWNvcmRfdm9sdW1lAAAAAAAAAgAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAB9AAAAAIRGlzY291bnQAAAAD",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    set_tiers: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>,
        get_discount: this.txFromJSON<Discount>,
        record_volume: this.txFromJSON<Result<Discount>>
  }
}