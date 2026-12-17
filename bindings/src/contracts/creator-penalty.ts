// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: creator-penalty
// Interface SHA-256: 81ab89d5db65075b4a1ace6286c1dd842646c47af3381a0426ae2aee535ff5f4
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
   */
  slash: ({creator, amount, reason}: {creator: string, amount: i128, reason: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a resolve transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  resolve: ({creator}: {creator: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_violation transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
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
      new ContractSpec([ "AAAAAAAAAAAAAAAFc2xhc2gAAAAAAAADAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAGcmVhc29uAAAAAAAQAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAAAAAAAHcmVzb2x2ZQAAAAABAAAAAAAAAAdjcmVhdG9yAAAAABMAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABQAAACZDb250cmFjdCBoYXMgYWxyZWFkeSBiZWVuIGluaXRpYWxpemVkLgAAAAAAEkFscmVhZHlJbml0aWFsaXplZAAAAAAAAQAAADBDYWxsZXIgaXMgbm90IGF1dGhvcml6ZWQgdG8gcGVyZm9ybSB0aGlzIGFjdGlvbi4AAAAMVW5hdXRob3JpemVkAAAAAgAAAClQZW5hbHR5IGFtb3VudCBtdXN0IGJlIGdyZWF0ZXIgdGhhbiB6ZXJvLgAAAAAAAA1JbnZhbGlkQW1vdW50AAAAAAAAAwAAACJDcmVhdG9yIG9yIHNsYXNoIHJlY29yZCBub3QgZm91bmQuAAAAAAAITm90Rm91bmQAAAAEAAAANENyZWF0b3IgaGFzIGFscmVhZHkgYmVlbiBzbGFzaGVkIGZvciB0aGlzIHZpb2xhdGlvbi4AAAAOQWxyZWFkeVNsYXNoZWQAAAAAAAU=",
        "AAAAAAAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAQAAAAAAAAAAAAAACVZpb2xhdGlvbgAAAAAAAAQAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAAZyZWFzb24AAAAAABAAAAAAAAAACHJlc29sdmVkAAAAAQ==",
        "AAAAAAAAAAAAAAANZ2V0X3Zpb2xhdGlvbgAAAAAAAAEAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAEAAAPpAAAH0AAAAAlWaW9sYXRpb24AAAAAAAAD" ]),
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