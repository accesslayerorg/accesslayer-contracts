// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: rating-contract
// Interface SHA-256: 1594df3de4bc2f3182858011e3366d0b1b8edec3d9977be033458632c2cbd678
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




export const RatingError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"InvalidScore"},
  4: {message:"NotAHolder"},
  5: {message:"AlreadyRated"},
  6: {message:"NotRated"},
  7: {message:"ArithmeticOverflow"}
}


export interface AggregateRating {
  average_score_scaled: u32;
  /**
 * Number of ratings at scores 1 through 5, respectively.
 */
distribution: Array<u32>;
  total_ratings: u32;
  valid: boolean;
}

export interface Client {
  /**
   * Construct and simulate a get_rating transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_rating: ({key_id, holder}: {key_id: string, holder: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<u32>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  initialize: ({admin, creator_keys_contract}: {admin: string, creator_keys_contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a submit_rating transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  submit_rating: ({key_id, holder, score}: {key_id: string, holder: string, score: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a update_rating transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  update_rating: ({key_id, holder, score}: {key_id: string, holder: string, score: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_aggregate_rating transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_aggregate_rating: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<AggregateRating>>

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
      new ContractSpec([ "AAAAAAAAAAAAAAAKZ2V0X3JhdGluZwAAAAAAAgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZob2xkZXIAAAAAABMAAAABAAAD6AAAAAQ=",
        "AAAAAAAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAABVjcmVhdG9yX2tleXNfY29udHJhY3QAAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAALUmF0aW5nRXJyb3IA",
        "AAAAAAAAAAAAAAANc3VibWl0X3JhdGluZwAAAAAAAAMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAAAAAAVzY29yZQAAAAAAAAQAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAtSYXRpbmdFcnJvcgA=",
        "AAAAAAAAAAAAAAANdXBkYXRlX3JhdGluZwAAAAAAAAMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAAAAAAVzY29yZQAAAAAAAAQAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAtSYXRpbmdFcnJvcgA=",
        "AAAABAAAAAAAAAAAAAAAC1JhdGluZ0Vycm9yAAAAAAcAAAAAAAAAEkFscmVhZHlJbml0aWFsaXplZAAAAAAAAQAAAAAAAAAMVW5hdXRob3JpemVkAAAAAgAAAAAAAAAMSW52YWxpZFNjb3JlAAAAAwAAAAAAAAAKTm90QUhvbGRlcgAAAAAABAAAAAAAAAAMQWxyZWFkeVJhdGVkAAAABQAAAAAAAAAITm90UmF0ZWQAAAAGAAAAAAAAABJBcml0aG1ldGljT3ZlcmZsb3cAAAAAAAc=",
        "AAAAAQAAAAAAAAAAAAAAD0FnZ3JlZ2F0ZVJhdGluZwAAAAAEAAAAAAAAABRhdmVyYWdlX3Njb3JlX3NjYWxlZAAAAAQAAAA2TnVtYmVyIG9mIHJhdGluZ3MgYXQgc2NvcmVzIDEgdGhyb3VnaCA1LCByZXNwZWN0aXZlbHkuAAAAAAAMZGlzdHJpYnV0aW9uAAAD6gAAAAQAAAAAAAAADXRvdGFsX3JhdGluZ3MAAAAAAAAEAAAAAAAAAAV2YWxpZAAAAAAAAAE=",
        "AAAAAAAAAAAAAAAUZ2V0X2FnZ3JlZ2F0ZV9yYXRpbmcAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAH0AAAAA9BZ2dyZWdhdGVSYXRpbmcA" ]),
      options
    )
  }
  public readonly fromJSON = {
    get_rating: this.txFromJSON<Option<u32>>,
        initialize: this.txFromJSON<Result<void>>,
        submit_rating: this.txFromJSON<Result<void>>,
        update_rating: this.txFromJSON<Result<void>>,
        get_aggregate_rating: this.txFromJSON<AggregateRating>
  }
}