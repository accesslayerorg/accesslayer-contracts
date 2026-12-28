// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: rating-contract
// Interface SHA-256: 69d1bf63391c12833e04883a1e3c71d311b9db6d1caeb0801e4d11ce89316d95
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
   * Returns the stored score for `holder` on `key_id`, or `None` if no rating is stored.
   */
  get_rating: ({key_id, holder}: {key_id: string, holder: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<u32>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract by storing the admin and Creator Keys contract addresses.
   *
   * # Authorization
   *
   * The `admin` address must authorize the invocation.
   *
   * # Errors
   *
   * - `RatingError::AlreadyInitialized` if the admin has already been stored.
   */
  initialize: ({admin, creator_keys_contract}: {admin: string, creator_keys_contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a submit_rating transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records `holder`'s score for `key_id` and updates the creator aggregate total, count, and score distribution.
   *
   * # Authorization
   *
   * The `holder` address must authorize the invocation.
   *
   * # Errors
   *
   * - `RatingError::InvalidScore` if `score` is outside 1 through 5.
   * - `RatingError::Unauthorized` if the Creator Keys contract address is not configured.
   * - `RatingError::NotAHolder` if the Creator Keys contract reports no balance for `holder` on `key_id`.
   * - `RatingError::AlreadyRated` if `holder` already has a rating for this key.
   * - `RatingError::ArithmeticOverflow` if checked aggregate arithmetic overflows or underflows.
   *
   * # Events
   *
   * Emits `RatingSubmitted` with `key_id` and `holder` in the topics and `score` as the data.
   */
  submit_rating: ({key_id, holder, score}: {key_id: string, holder: string, score: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a update_rating transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Replaces `holder`'s existing score for `key_id` and updates the creator aggregate total and score distribution without changing the rating count.
   *
   * # Authorization
   *
   * The `holder` address must authorize the invocation.
   *
   * # Errors
   *
   * - `RatingError::InvalidScore` if `score` is outside 1 through 5.
   * - `RatingError::Unauthorized` if the Creator Keys contract address is not configured.
   * - `RatingError::NotAHolder` if the Creator Keys contract reports no balance for `holder` on `key_id`.
   * - `RatingError::NotRated` if `holder` has no existing rating for this key.
   * - `RatingError::ArithmeticOverflow` if checked aggregate arithmetic overflows or underflows.
   *
   * # Events
   *
   * Emits `RatingUpdated` with `key_id` and `holder` in the topics and `score` as the data.
   */
  update_rating: ({key_id, holder, score}: {key_id: string, holder: string, score: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_aggregate_rating transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the aggregate rating for `key_id`: integer average scaled by 100 (or 0 with no ratings), count, per-score counts for scores 1 through 5, and a `valid` flag that is true when at least five ratings exist.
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
      new ContractSpec([ "AAAAAAAAAFRSZXR1cm5zIHRoZSBzdG9yZWQgc2NvcmUgZm9yIGBob2xkZXJgIG9uIGBrZXlfaWRgLCBvciBgTm9uZWAgaWYgbm8gcmF0aW5nIGlzIHN0b3JlZC4AAAAKZ2V0X3JhdGluZwAAAAAAAgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZob2xkZXIAAAAAABMAAAABAAAD6AAAAAQ=",
        "AAAAAAAAAOxJbml0aWFsaXplcyB0aGUgY29udHJhY3QgYnkgc3RvcmluZyB0aGUgYWRtaW4gYW5kIENyZWF0b3IgS2V5cyBjb250cmFjdCBhZGRyZXNzZXMuCgojIEF1dGhvcml6YXRpb24KClRoZSBgYWRtaW5gIGFkZHJlc3MgbXVzdCBhdXRob3JpemUgdGhlIGludm9jYXRpb24uCgojIEVycm9ycwoKLSBgUmF0aW5nRXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGAgaWYgdGhlIGFkbWluIGhhcyBhbHJlYWR5IGJlZW4gc3RvcmVkLgAAAAppbml0aWFsaXplAAAAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAAFWNyZWF0b3Jfa2V5c19jb250cmFjdAAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAtSYXRpbmdFcnJvcgA=",
        "AAAAAAAAAspSZWNvcmRzIGBob2xkZXJgJ3Mgc2NvcmUgZm9yIGBrZXlfaWRgIGFuZCB1cGRhdGVzIHRoZSBjcmVhdG9yIGFnZ3JlZ2F0ZSB0b3RhbCwgY291bnQsIGFuZCBzY29yZSBkaXN0cmlidXRpb24uCgojIEF1dGhvcml6YXRpb24KClRoZSBgaG9sZGVyYCBhZGRyZXNzIG11c3QgYXV0aG9yaXplIHRoZSBpbnZvY2F0aW9uLgoKIyBFcnJvcnMKCi0gYFJhdGluZ0Vycm9yOjpJbnZhbGlkU2NvcmVgIGlmIGBzY29yZWAgaXMgb3V0c2lkZSAxIHRocm91Z2ggNS4KLSBgUmF0aW5nRXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIENyZWF0b3IgS2V5cyBjb250cmFjdCBhZGRyZXNzIGlzIG5vdCBjb25maWd1cmVkLgotIGBSYXRpbmdFcnJvcjo6Tm90QUhvbGRlcmAgaWYgdGhlIENyZWF0b3IgS2V5cyBjb250cmFjdCByZXBvcnRzIG5vIGJhbGFuY2UgZm9yIGBob2xkZXJgIG9uIGBrZXlfaWRgLgotIGBSYXRpbmdFcnJvcjo6QWxyZWFkeVJhdGVkYCBpZiBgaG9sZGVyYCBhbHJlYWR5IGhhcyBhIHJhdGluZyBmb3IgdGhpcyBrZXkuCi0gYFJhdGluZ0Vycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgIGlmIGNoZWNrZWQgYWdncmVnYXRlIGFyaXRobWV0aWMgb3ZlcmZsb3dzIG9yIHVuZGVyZmxvd3MuCgojIEV2ZW50cwoKRW1pdHMgYFJhdGluZ1N1Ym1pdHRlZGAgd2l0aCBga2V5X2lkYCBhbmQgYGhvbGRlcmAgaW4gdGhlIHRvcGljcyBhbmQgYHNjb3JlYCBhcyB0aGUgZGF0YS4AAAAAAA1zdWJtaXRfcmF0aW5nAAAAAAAAAwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAABXNjb3JlAAAAAAAABAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAC1JhdGluZ0Vycm9yAA==",
        "AAAAAAAAAupSZXBsYWNlcyBgaG9sZGVyYCdzIGV4aXN0aW5nIHNjb3JlIGZvciBga2V5X2lkYCBhbmQgdXBkYXRlcyB0aGUgY3JlYXRvciBhZ2dyZWdhdGUgdG90YWwgYW5kIHNjb3JlIGRpc3RyaWJ1dGlvbiB3aXRob3V0IGNoYW5naW5nIHRoZSByYXRpbmcgY291bnQuCgojIEF1dGhvcml6YXRpb24KClRoZSBgaG9sZGVyYCBhZGRyZXNzIG11c3QgYXV0aG9yaXplIHRoZSBpbnZvY2F0aW9uLgoKIyBFcnJvcnMKCi0gYFJhdGluZ0Vycm9yOjpJbnZhbGlkU2NvcmVgIGlmIGBzY29yZWAgaXMgb3V0c2lkZSAxIHRocm91Z2ggNS4KLSBgUmF0aW5nRXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIENyZWF0b3IgS2V5cyBjb250cmFjdCBhZGRyZXNzIGlzIG5vdCBjb25maWd1cmVkLgotIGBSYXRpbmdFcnJvcjo6Tm90QUhvbGRlcmAgaWYgdGhlIENyZWF0b3IgS2V5cyBjb250cmFjdCByZXBvcnRzIG5vIGJhbGFuY2UgZm9yIGBob2xkZXJgIG9uIGBrZXlfaWRgLgotIGBSYXRpbmdFcnJvcjo6Tm90UmF0ZWRgIGlmIGBob2xkZXJgIGhhcyBubyBleGlzdGluZyByYXRpbmcgZm9yIHRoaXMga2V5LgotIGBSYXRpbmdFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YCBpZiBjaGVja2VkIGFnZ3JlZ2F0ZSBhcml0aG1ldGljIG92ZXJmbG93cyBvciB1bmRlcmZsb3dzLgoKIyBFdmVudHMKCkVtaXRzIGBSYXRpbmdVcGRhdGVkYCB3aXRoIGBrZXlfaWRgIGFuZCBgaG9sZGVyYCBpbiB0aGUgdG9waWNzIGFuZCBgc2NvcmVgIGFzIHRoZSBkYXRhLgAAAAAADXVwZGF0ZV9yYXRpbmcAAAAAAAADAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAAAAAAFc2NvcmUAAAAAAAAEAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAALUmF0aW5nRXJyb3IA",
        "AAAABAAAAAAAAAAAAAAAC1JhdGluZ0Vycm9yAAAAAAcAAAAAAAAAEkFscmVhZHlJbml0aWFsaXplZAAAAAAAAQAAAAAAAAAMVW5hdXRob3JpemVkAAAAAgAAAAAAAAAMSW52YWxpZFNjb3JlAAAAAwAAAAAAAAAKTm90QUhvbGRlcgAAAAAABAAAAAAAAAAMQWxyZWFkeVJhdGVkAAAABQAAAAAAAAAITm90UmF0ZWQAAAAGAAAAAAAAABJBcml0aG1ldGljT3ZlcmZsb3cAAAAAAAc=",
        "AAAAAQAAAAAAAAAAAAAAD0FnZ3JlZ2F0ZVJhdGluZwAAAAAEAAAAAAAAABRhdmVyYWdlX3Njb3JlX3NjYWxlZAAAAAQAAAA2TnVtYmVyIG9mIHJhdGluZ3MgYXQgc2NvcmVzIDEgdGhyb3VnaCA1LCByZXNwZWN0aXZlbHkuAAAAAAAMZGlzdHJpYnV0aW9uAAAD6gAAAAQAAAAAAAAADXRvdGFsX3JhdGluZ3MAAAAAAAAEAAAAAAAAAAV2YWxpZAAAAAAAAAE=",
        "AAAAAAAAANJSZXR1cm5zIHRoZSBhZ2dyZWdhdGUgcmF0aW5nIGZvciBga2V5X2lkYDogaW50ZWdlciBhdmVyYWdlIHNjYWxlZCBieSAxMDAgKG9yIDAgd2l0aCBubyByYXRpbmdzKSwgY291bnQsIHBlci1zY29yZSBjb3VudHMgZm9yIHNjb3JlcyAxIHRocm91Z2ggNSwgYW5kIGEgYHZhbGlkYCBmbGFnIHRoYXQgaXMgdHJ1ZSB3aGVuIGF0IGxlYXN0IGZpdmUgcmF0aW5ncyBleGlzdC4AAAAAABRnZXRfYWdncmVnYXRlX3JhdGluZwAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAfQAAAAD0FnZ3JlZ2F0ZVJhdGluZwA=" ]),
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