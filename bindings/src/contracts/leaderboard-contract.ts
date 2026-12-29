// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: leaderboard-contract
// Interface SHA-256: 841743b8bbce9aaa45d7036ffecfb92d21137fe3031c71c39f805cb9a8fd5d4c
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
  3: {message:"InvalidLimit"},
  4: {message:"InvalidScore"}
}

export enum MetricType {
  Volume = 0,
  Pnl = 1,
  HoldingDays = 2,
}


export interface LeaderboardEntry {
  score: i128;
  wallet: string;
}

export interface Client {
  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract by storing the admin address.
   *
   * # Authorization
   *
   * The `admin` address must authorize the call.
   *
   * # Errors
   *
   * - `Error::AlreadyInitialized` if an admin is already stored.
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_authorized transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets whether `contract` is authorized to update leaderboard scores.
   *
   * # Authorization
   *
   * The `admin` address must authorize the call and must match the stored admin.
   *
   * # Errors
   *
   * - `Error::Unauthorized` if no admin is stored or `admin` does not match the stored admin.
   */
  set_authorized: ({admin, contract, authorized}: {admin: string, contract: string, authorized: boolean}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_leaderboard transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns up to `limit` entries from the stored leaderboard for `key_id` and `metric_type`, preserving their stored order. Returns an empty vector if no leaderboard is stored.
   *
   * # Errors
   *
   * - `Error::InvalidLimit` if `limit` is greater than 100.
   */
  get_leaderboard: ({key_id, metric_type, limit}: {key_id: string, metric_type: MetricType, limit: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Array<LeaderboardEntry>>>>

  /**
   * Construct and simulate a update_leaderboard transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets a wallet's absolute score. Only configured integration contracts may call this.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `Error::InvalidScore` if the score is outside the supported range.
   * - `Error::Unauthorized` if the caller or supplied address does not meet the required authorization check.
   */
  update_leaderboard: ({caller, key_id, wallet, metric_type, value}: {caller: string, key_id: string, wallet: string, metric_type: MetricType, value: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABAAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAACAAAAAAAAAAxJbnZhbGlkTGltaXQAAAADAAAAAAAAAAxJbnZhbGlkU2NvcmUAAAAE",
        "AAAAAAAAAL1Jbml0aWFsaXplcyB0aGUgY29udHJhY3QgYnkgc3RvcmluZyB0aGUgYWRtaW4gYWRkcmVzcy4KCiMgQXV0aG9yaXphdGlvbgoKVGhlIGBhZG1pbmAgYWRkcmVzcyBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBFcnJvcjo6QWxyZWFkeUluaXRpYWxpemVkYCBpZiBhbiBhZG1pbiBpcyBhbHJlYWR5IHN0b3JlZC4AAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAwAAAAAAAAAAAAAACk1ldHJpY1R5cGUAAAAAAAMAAAAAAAAABlZvbHVtZQAAAAAAAAAAAAAAAAADUG5sAAAAAAEAAAAAAAAAC0hvbGRpbmdEYXlzAAAAAAI=",
        "AAAAAAAAAQdTZXRzIHdoZXRoZXIgYGNvbnRyYWN0YCBpcyBhdXRob3JpemVkIHRvIHVwZGF0ZSBsZWFkZXJib2FyZCBzY29yZXMuCgojIEF1dGhvcml6YXRpb24KClRoZSBgYWRtaW5gIGFkZHJlc3MgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG11c3QgbWF0Y2ggdGhlIHN0b3JlZCBhZG1pbi4KCiMgRXJyb3JzCgotIGBFcnJvcjo6VW5hdXRob3JpemVkYCBpZiBubyBhZG1pbiBpcyBzdG9yZWQgb3IgYGFkbWluYCBkb2VzIG5vdCBtYXRjaCB0aGUgc3RvcmVkIGFkbWluLgAAAAAOc2V0X2F1dGhvcml6ZWQAAAAAAAMAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAIY29udHJhY3QAAAATAAAAAAAAAAphdXRob3JpemVkAAAAAAABAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAPBSZXR1cm5zIHVwIHRvIGBsaW1pdGAgZW50cmllcyBmcm9tIHRoZSBzdG9yZWQgbGVhZGVyYm9hcmQgZm9yIGBrZXlfaWRgIGFuZCBgbWV0cmljX3R5cGVgLCBwcmVzZXJ2aW5nIHRoZWlyIHN0b3JlZCBvcmRlci4gUmV0dXJucyBhbiBlbXB0eSB2ZWN0b3IgaWYgbm8gbGVhZGVyYm9hcmQgaXMgc3RvcmVkLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpJbnZhbGlkTGltaXRgIGlmIGBsaW1pdGAgaXMgZ3JlYXRlciB0aGFuIDEwMC4AAAAPZ2V0X2xlYWRlcmJvYXJkAAAAAAMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAALbWV0cmljX3R5cGUAAAAH0AAAAApNZXRyaWNUeXBlAAAAAAAAAAAABWxpbWl0AAAAAAAABAAAAAEAAAPpAAAD6gAAB9AAAAAQTGVhZGVyYm9hcmRFbnRyeQAAAAM=",
        "AAAAAAAAAUJTZXRzIGEgd2FsbGV0J3MgYWJzb2x1dGUgc2NvcmUuIE9ubHkgY29uZmlndXJlZCBpbnRlZ3JhdGlvbiBjb250cmFjdHMgbWF5IGNhbGwgdGhpcy4KCiMgQXV0aG9yaXphdGlvbgoKYGNhbGxlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6OkludmFsaWRTY29yZWAgaWYgdGhlIHNjb3JlIGlzIG91dHNpZGUgdGhlIHN1cHBvcnRlZCByYW5nZS4KLSBgRXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIGNhbGxlciBvciBzdXBwbGllZCBhZGRyZXNzIGRvZXMgbm90IG1lZXQgdGhlIHJlcXVpcmVkIGF1dGhvcml6YXRpb24gY2hlY2suAAAAAAASdXBkYXRlX2xlYWRlcmJvYXJkAAAAAAAFAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAAAAAAttZXRyaWNfdHlwZQAAAAfQAAAACk1ldHJpY1R5cGUAAAAAAAAAAAAFdmFsdWUAAAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAQAAAAAAAAAAAAAAEExlYWRlcmJvYXJkRW50cnkAAAACAAAAAAAAAAVzY29yZQAAAAAAAAsAAAAAAAAABndhbGxldAAAAAAAEw==" ]),
      options
    )
  }
  public readonly fromJSON = {
    initialize: this.txFromJSON<Result<void>>,
        set_authorized: this.txFromJSON<Result<void>>,
        get_leaderboard: this.txFromJSON<Result<Array<LeaderboardEntry>>>,
        update_leaderboard: this.txFromJSON<Result<void>>
  }
}