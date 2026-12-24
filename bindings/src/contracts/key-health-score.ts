// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: key-health-score
// Interface SHA-256: c92d47a0d554a29859d1f60ab61380b27baea6175603666552eefc3c595b284a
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




export type Feature = {tag: "Borrowing", values: void} | {tag: "InsuranceCover", values: void};


export interface HealthWeights {
  age: u32;
  concentration: u32;
  reserve_coverage: u32;
  trade_activity: u32;
}


export interface HealthBreakdown {
  activity_score: u32;
  activity_value: i128;
  age_score: u32;
  age_value: u64;
  concentration_score: u32;
  concentration_value: u32;
  reserve_score: u32;
  reserve_value: i128;
  total_score: u32;
}

export const HealthScoreError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"InvalidWeights"},
  4: {message:"InsufficientHealth"},
  5: {message:"ArithmeticOverflow"}
}


export interface HealthUpdatedEvent {
  created_at: u64;
  key_id: string;
  ledger: u32;
  reserve: i128;
  score: u32;
  top_holder_share_bps: u32;
  volume_7d: i128;
}


export interface WeightsUpdatedEvent {
  admin: string;
  age: u32;
  concentration: u32;
  ledger: u32;
  reserve_coverage: u32;
  trade_activity: u32;
}


export interface MinHealthUpdatedEvent {
  admin: string;
  feature: u32;
  ledger: u32;
  min_score: u32;
}


export interface HealthInitializedEvent {
  admin: string;
  ledger: u32;
}

export interface Client {
  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract with `admin` and the default health weights.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `HealthScoreError::AlreadyInitialized`
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a health_score transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the health score of `key_id`, from 0 to 100, computed from its recorded data and the
   * current weights.
   */
  health_score: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a min_health_for transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the minimum health score required for `feature`, or 50 when none was set.
   */
  min_health_for: ({feature}: {feature: Feature}, options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a update_key_data transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records the reserve, top holder share, 7-day volume and creation time of `key_id` that its
   * health score is computed from.
   *
   * # Authorization
   *
   * `admin` must authorize the call and must be the stored admin.
   *
   * # Errors
   *
   * - `HealthScoreError::Unauthorized`
   *
   * # Events
   *
   * Emits `health_updated`.
   */
  update_key_data: ({admin, key_id, reserve, top_holder_share_bps, volume_7d, created_at}: {admin: string, key_id: string, reserve: i128, top_holder_share_bps: u32, volume_7d: i128, created_at: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a health_breakdown transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the health score of `key_id` together with each weighted component.
   */
  health_breakdown: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<HealthBreakdown>>

  /**
   * Construct and simulate a set_health_weights transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Replaces the weights used to compute health scores. The four weights must add up to 100.
   *
   * # Authorization
   *
   * `admin` must authorize the call and must be the stored admin.
   *
   * # Errors
   *
   * - `HealthScoreError::ArithmeticOverflow`
   * - `HealthScoreError::InvalidWeights`
   * - `HealthScoreError::Unauthorized`
   */
  set_health_weights: ({admin, weights}: {admin: string, weights: HealthWeights}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_min_health_for transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets the minimum health score, from 0 to 100, a key needs to use `feature`.
   *
   * # Authorization
   *
   * `admin` must authorize the call and must be the stored admin.
   *
   * # Errors
   *
   * - `HealthScoreError::InvalidWeights`
   * - `HealthScoreError::Unauthorized`
   */
  set_min_health_for: ({admin, feature, min_score}: {admin: string, feature: Feature, min_score: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a assert_health_for_feature transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Succeeds when the health score of `key_id` meets the minimum set for `feature`.
   *
   * # Errors
   *
   * - `HealthScoreError::InsufficientHealth`
   */
  assert_health_for_feature: ({key_id, feature}: {key_id: string, feature: Feature}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAgAAAAAAAAAAAAAAB0ZlYXR1cmUAAAAAAgAAAAAAAAAAAAAACUJvcnJvd2luZwAAAAAAAAAAAAAAAAAADkluc3VyYW5jZUNvdmVyAAA=",
        "AAAAAAAAAKxJbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBgYWRtaW5gIGFuZCB0aGUgZGVmYXVsdCBoZWFsdGggd2VpZ2h0cy4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBIZWFsdGhTY29yZUVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgAAAACmluaXRpYWxpemUAAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAEEhlYWx0aFNjb3JlRXJyb3I=",
        "AAAAAAAAAG1SZXR1cm5zIHRoZSBoZWFsdGggc2NvcmUgb2YgYGtleV9pZGAsIGZyb20gMCB0byAxMDAsIGNvbXB1dGVkIGZyb20gaXRzIHJlY29yZGVkIGRhdGEgYW5kIHRoZQpjdXJyZW50IHdlaWdodHMuAAAAAAAADGhlYWx0aF9zY29yZQAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAAE",
        "AAAAAAAAAFFSZXR1cm5zIHRoZSBtaW5pbXVtIGhlYWx0aCBzY29yZSByZXF1aXJlZCBmb3IgYGZlYXR1cmVgLCBvciA1MCB3aGVuIG5vbmUgd2FzIHNldC4AAAAAAAAObWluX2hlYWx0aF9mb3IAAAAAAAEAAAAAAAAAB2ZlYXR1cmUAAAAH0AAAAAdGZWF0dXJlAAAAAAEAAAAE",
        "AAAAAAAAARpSZWNvcmRzIHRoZSByZXNlcnZlLCB0b3AgaG9sZGVyIHNoYXJlLCA3LWRheSB2b2x1bWUgYW5kIGNyZWF0aW9uIHRpbWUgb2YgYGtleV9pZGAgdGhhdCBpdHMKaGVhbHRoIHNjb3JlIGlzIGNvbXB1dGVkIGZyb20uCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG11c3QgYmUgdGhlIHN0b3JlZCBhZG1pbi4KCiMgRXJyb3JzCgotIGBIZWFsdGhTY29yZUVycm9yOjpVbmF1dGhvcml6ZWRgCgojIEV2ZW50cwoKRW1pdHMgYGhlYWx0aF91cGRhdGVkYC4AAAAAAA91cGRhdGVfa2V5X2RhdGEAAAAABgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAB3Jlc2VydmUAAAAACwAAAAAAAAAUdG9wX2hvbGRlcl9zaGFyZV9icHMAAAAEAAAAAAAAAAl2b2x1bWVfN2QAAAAAAAALAAAAAAAAAApjcmVhdGVkX2F0AAAAAAAGAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAQSGVhbHRoU2NvcmVFcnJvcg==",
        "AAAAAQAAAAAAAAAAAAAADUhlYWx0aFdlaWdodHMAAAAAAAAEAAAAAAAAAANhZ2UAAAAABAAAAAAAAAANY29uY2VudHJhdGlvbgAAAAAAAAQAAAAAAAAAEHJlc2VydmVfY292ZXJhZ2UAAAAEAAAAAAAAAA50cmFkZV9hY3Rpdml0eQAAAAAABA==",
        "AAAAAAAAAEtSZXR1cm5zIHRoZSBoZWFsdGggc2NvcmUgb2YgYGtleV9pZGAgdG9nZXRoZXIgd2l0aCBlYWNoIHdlaWdodGVkIGNvbXBvbmVudC4AAAAAEGhlYWx0aF9icmVha2Rvd24AAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAH0AAAAA9IZWFsdGhCcmVha2Rvd24A",
        "AAAAAQAAAAAAAAAAAAAAD0hlYWx0aEJyZWFrZG93bgAAAAAJAAAAAAAAAA5hY3Rpdml0eV9zY29yZQAAAAAABAAAAAAAAAAOYWN0aXZpdHlfdmFsdWUAAAAAAAsAAAAAAAAACWFnZV9zY29yZQAAAAAAAAQAAAAAAAAACWFnZV92YWx1ZQAAAAAAAAYAAAAAAAAAE2NvbmNlbnRyYXRpb25fc2NvcmUAAAAABAAAAAAAAAATY29uY2VudHJhdGlvbl92YWx1ZQAAAAAEAAAAAAAAAA1yZXNlcnZlX3Njb3JlAAAAAAAABAAAAAAAAAANcmVzZXJ2ZV92YWx1ZQAAAAAAAAsAAAAAAAAAC3RvdGFsX3Njb3JlAAAAAAQ=",
        "AAAAAAAAASRSZXBsYWNlcyB0aGUgd2VpZ2h0cyB1c2VkIHRvIGNvbXB1dGUgaGVhbHRoIHNjb3Jlcy4gVGhlIGZvdXIgd2VpZ2h0cyBtdXN0IGFkZCB1cCB0byAxMDAuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG11c3QgYmUgdGhlIHN0b3JlZCBhZG1pbi4KCiMgRXJyb3JzCgotIGBIZWFsdGhTY29yZUVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgCi0gYEhlYWx0aFNjb3JlRXJyb3I6OkludmFsaWRXZWlnaHRzYAotIGBIZWFsdGhTY29yZUVycm9yOjpVbmF1dGhvcml6ZWRgAAAAEnNldF9oZWFsdGhfd2VpZ2h0cwAAAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAd3ZWlnaHRzAAAAB9AAAAANSGVhbHRoV2VpZ2h0cwAAAAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAEEhlYWx0aFNjb3JlRXJyb3I=",
        "AAAAAAAAAO5TZXRzIHRoZSBtaW5pbXVtIGhlYWx0aCBzY29yZSwgZnJvbSAwIHRvIDEwMCwgYSBrZXkgbmVlZHMgdG8gdXNlIGBmZWF0dXJlYC4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbCBhbmQgbXVzdCBiZSB0aGUgc3RvcmVkIGFkbWluLgoKIyBFcnJvcnMKCi0gYEhlYWx0aFNjb3JlRXJyb3I6OkludmFsaWRXZWlnaHRzYAotIGBIZWFsdGhTY29yZUVycm9yOjpVbmF1dGhvcml6ZWRgAAAAAAASc2V0X21pbl9oZWFsdGhfZm9yAAAAAAADAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAAB2ZlYXR1cmUAAAAH0AAAAAdGZWF0dXJlAAAAAAAAAAAJbWluX3Njb3JlAAAAAAAABAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAEEhlYWx0aFNjb3JlRXJyb3I=",
        "AAAABAAAAAAAAAAAAAAAEEhlYWx0aFNjb3JlRXJyb3IAAAAFAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADFVuYXV0aG9yaXplZAAAAAIAAAAAAAAADkludmFsaWRXZWlnaHRzAAAAAAADAAAAAAAAABJJbnN1ZmZpY2llbnRIZWFsdGgAAAAAAAQAAAAAAAAAEkFyaXRobWV0aWNPdmVyZmxvdwAAAAAABQ==",
        "AAAAAAAAAINTdWNjZWVkcyB3aGVuIHRoZSBoZWFsdGggc2NvcmUgb2YgYGtleV9pZGAgbWVldHMgdGhlIG1pbmltdW0gc2V0IGZvciBgZmVhdHVyZWAuCgojIEVycm9ycwoKLSBgSGVhbHRoU2NvcmVFcnJvcjo6SW5zdWZmaWNpZW50SGVhbHRoYAAAAAAZYXNzZXJ0X2hlYWx0aF9mb3JfZmVhdHVyZQAAAAAAAAIAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAHZmVhdHVyZQAAAAfQAAAAB0ZlYXR1cmUAAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAQSGVhbHRoU2NvcmVFcnJvcg==",
        "AAAAAQAAAAAAAAAAAAAAEkhlYWx0aFVwZGF0ZWRFdmVudAAAAAAABwAAAAAAAAAKY3JlYXRlZF9hdAAAAAAABgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZsZWRnZXIAAAAAAAQAAAAAAAAAB3Jlc2VydmUAAAAACwAAAAAAAAAFc2NvcmUAAAAAAAAEAAAAAAAAABR0b3BfaG9sZGVyX3NoYXJlX2JwcwAAAAQAAAAAAAAACXZvbHVtZV83ZAAAAAAAAAs=",
        "AAAAAQAAAAAAAAAAAAAAE1dlaWdodHNVcGRhdGVkRXZlbnQAAAAABgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAANhZ2UAAAAABAAAAAAAAAANY29uY2VudHJhdGlvbgAAAAAAAAQAAAAAAAAABmxlZGdlcgAAAAAABAAAAAAAAAAQcmVzZXJ2ZV9jb3ZlcmFnZQAAAAQAAAAAAAAADnRyYWRlX2FjdGl2aXR5AAAAAAAE",
        "AAAAAQAAAAAAAAAAAAAAFU1pbkhlYWx0aFVwZGF0ZWRFdmVudAAAAAAAAAQAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAHZmVhdHVyZQAAAAAEAAAAAAAAAAZsZWRnZXIAAAAAAAQAAAAAAAAACW1pbl9zY29yZQAAAAAAAAQ=",
        "AAAAAQAAAAAAAAAAAAAAFkhlYWx0aEluaXRpYWxpemVkRXZlbnQAAAAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGbGVkZ2VyAAAAAAAE" ]),
      options
    )
  }
  public readonly fromJSON = {
    initialize: this.txFromJSON<Result<void>>,
        health_score: this.txFromJSON<u32>,
        min_health_for: this.txFromJSON<u32>,
        update_key_data: this.txFromJSON<Result<void>>,
        health_breakdown: this.txFromJSON<HealthBreakdown>,
        set_health_weights: this.txFromJSON<Result<void>>,
        set_min_health_for: this.txFromJSON<Result<void>>,
        assert_health_for_feature: this.txFromJSON<Result<void>>
  }
}