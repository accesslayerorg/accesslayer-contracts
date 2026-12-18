// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: creator-penalty
// Interface SHA-256: b5791d6eb24fb15efcbba2ab460d70437258368255cf03a78a37f65c83479113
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
   * Penalty amount must be greater than zero.
   */
  3: {message:"InvalidAmount"},
  /**
   * Creator or slash record not found.
   */
  4: {message:"NotFound"},
  /**
   * Creator has already been slashed for this violation.
   */
  5: {message:"AlreadySlashed"}
}


export interface Violation {
  amount: i128;
  creator: string;
  reason: string;
  resolved: boolean;
}

export interface Client {
  /**
   * Construct and simulate a slash transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records a slash of `amount` against `creator` with a `reason`, adding to any open violation.
   * Only the stored admin can slash.
   * 
   * # Authorization
   * 
   * The stored admin must authorize the call.
   * 
   * # Errors
   * 
   * - `Error::Unauthorized`
   * - `Error::InvalidAmount`
   * - `Error::AlreadySlashed`
   * 
   * # Events
   * 
   * Emits `slash`.
   */
  slash: ({creator, amount, reason}: {creator: string, amount: i128, reason: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a resolve transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Marks the open violation of `creator` as resolved. Only the stored admin can resolve.
   * 
   * # Authorization
   * 
   * The stored admin must authorize the call.
   * 
   * # Errors
   * 
   * - `Error::Unauthorized`
   * - `Error::NotFound`
   */
  resolve: ({creator}: {creator: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract and stores `admin`, who can slash and resolve creator violations.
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
   * Construct and simulate a get_violation transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the violation record of `creator`.
   * 
   * # Errors
   * 
   * - `Error::NotFound`
   */
  get_violation: ({creator}: {creator: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Violation>>>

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
      new ContractSpec([ "AAAAAAAAASlSZWNvcmRzIGEgc2xhc2ggb2YgYGFtb3VudGAgYWdhaW5zdCBgY3JlYXRvcmAgd2l0aCBhIGByZWFzb25gLCBhZGRpbmcgdG8gYW55IG9wZW4gdmlvbGF0aW9uLgpPbmx5IHRoZSBzdG9yZWQgYWRtaW4gY2FuIHNsYXNoLgoKIyBBdXRob3JpemF0aW9uCgpUaGUgc3RvcmVkIGFkbWluIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYEVycm9yOjpJbnZhbGlkQW1vdW50YAotIGBFcnJvcjo6QWxyZWFkeVNsYXNoZWRgCgojIEV2ZW50cwoKRW1pdHMgYHNsYXNoYC4AAAAAAAAFc2xhc2gAAAAAAAADAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAGcmVhc29uAAAAAAAQAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAMhNYXJrcyB0aGUgb3BlbiB2aW9sYXRpb24gb2YgYGNyZWF0b3JgIGFzIHJlc29sdmVkLiBPbmx5IHRoZSBzdG9yZWQgYWRtaW4gY2FuIHJlc29sdmUuCgojIEF1dGhvcml6YXRpb24KClRoZSBzdG9yZWQgYWRtaW4gbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6OlVuYXV0aG9yaXplZGAKLSBgRXJyb3I6Ok5vdEZvdW5kYAAAAAdyZXNvbHZlAAAAAAEAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAAD",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABQAAACZDb250cmFjdCBoYXMgYWxyZWFkeSBiZWVuIGluaXRpYWxpemVkLgAAAAAAEkFscmVhZHlJbml0aWFsaXplZAAAAAAAAQAAADBDYWxsZXIgaXMgbm90IGF1dGhvcml6ZWQgdG8gcGVyZm9ybSB0aGlzIGFjdGlvbi4AAAAMVW5hdXRob3JpemVkAAAAAgAAAClQZW5hbHR5IGFtb3VudCBtdXN0IGJlIGdyZWF0ZXIgdGhhbiB6ZXJvLgAAAAAAAA1JbnZhbGlkQW1vdW50AAAAAAAAAwAAACJDcmVhdG9yIG9yIHNsYXNoIHJlY29yZCBub3QgZm91bmQuAAAAAAAITm90Rm91bmQAAAAEAAAANENyZWF0b3IgaGFzIGFscmVhZHkgYmVlbiBzbGFzaGVkIGZvciB0aGlzIHZpb2xhdGlvbi4AAAAOQWxyZWFkeVNsYXNoZWQAAAAAAAU=",
        "AAAAAAAAALZJbml0aWFsaXplcyB0aGUgY29udHJhY3QgYW5kIHN0b3JlcyBgYWRtaW5gLCB3aG8gY2FuIHNsYXNoIGFuZCByZXNvbHZlIGNyZWF0b3IgdmlvbGF0aW9ucy4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBFcnJvcjo6QWxyZWFkeUluaXRpYWxpemVkYAAAAAAACmluaXRpYWxpemUAAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAAD",
        "AAAAAQAAAAAAAAAAAAAACVZpb2xhdGlvbgAAAAAAAAQAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAAZyZWFzb24AAAAAABAAAAAAAAAACHJlc29sdmVkAAAAAQ==",
        "AAAAAAAAAElSZXR1cm5zIHRoZSB2aW9sYXRpb24gcmVjb3JkIG9mIGBjcmVhdG9yYC4KCiMgRXJyb3JzCgotIGBFcnJvcjo6Tm90Rm91bmRgAAAAAAAADWdldF92aW9sYXRpb24AAAAAAAABAAAAAAAAAAdjcmVhdG9yAAAAABMAAAABAAAD6QAAB9AAAAAJVmlvbGF0aW9uAAAAAAAAAw==" ]),
      options
    )
  }
  public readonly fromJSON = {
    slash: this.txFromJSON<Result<void>>,
        resolve: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>,
        get_violation: this.txFromJSON<Result<Violation>>
  }
}