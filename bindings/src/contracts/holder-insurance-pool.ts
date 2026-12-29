// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: holder-insurance-pool
// Interface SHA-256: ac8dc554945681138706a3b7a155e9774489428f5795a898a762d2557e1aa99a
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





export interface Cover {
  amount: i128;
  claimed: boolean;
  expiry: u32;
  holder: string;
  id: u64;
  key_id: string;
  premium: i128;
}

export const Errors = {
  1: {message:"Unauthorized"},
  2: {message:"InvalidAmount"},
  3: {message:"CapExceeded"},
  4: {message:"NoTrigger"},
  5: {message:"Expired"},
  6: {message:"AlreadyClaimed"},
  7: {message:"ReserveViolation"},
  8: {message:"InvalidPrice"},
  9: {message:"KeyPriceNotSet"},
  10: {message:"InvalidThresholdBps"},
  11: {message:"PriceAboveThreshold"}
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
   * Construct and simulate a fund transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Adds `amount` to the recorded pool balance. This updates the contract's accounting only; it
   * does not transfer tokens.
   *
   * # Authorization
   *
   * `from` must authorize the call.
   *
   * # Errors
   *
   * - `Error::InvalidAmount`
   */
  fund: ({from, amount}: {from: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a claim transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Pays out cover `cover_id` to `holder` after a trigger was declared on its key, and returns
   * the payout. The payout is capped at the pool balance.
   *
   * # Authorization
   *
   * `holder` must authorize the call.
   *
   * # Errors
   *
   * - `Error::NoTrigger`
   * - `Error::Unauthorized`
   * - `Error::AlreadyClaimed`
   * - `Error::Expired`
   *
   * - `Error::InvalidAmount` if the amount is invalid for this operation.
   * # Events
   *
   * Emits `claim`.
   */
  claim: ({holder, cover_id}: {holder: string, cover_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a buy_cover transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Opens a cover of `amount` on `key_id` for `holder` that expires `duration` ledgers from now,
   * and returns its id. The total cover on a key cannot exceed `max_cover_ratio_bps` of the
   * pool.
   *
   * # Authorization
   *
   * `holder` must authorize the call.
   *
   * # Errors
   *
   * - `Error::InvalidAmount`
   * - `Error::CapExceeded`
   */
  buy_cover: ({holder, key_id, amount, duration, premium_rate_bps, max_cover_ratio_bps}: {holder: string, key_id: string, amount: i128, duration: u32, premium_rate_bps: u32, max_cover_ratio_bps: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a get_cover transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the stored cover for `cover_id`, or `None` if no cover is stored for that id.
   */
  get_cover: ({cover_id}: {cover_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Option<Cover>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the pool with `admin`, an empty pool balance and cover ids starting at 1.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `Error::Unauthorized`
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_key_price transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the stored reference price for `key_id`, if one is set.
   */
  get_key_price: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<i128>>>

  /**
   * Construct and simulate a set_key_price transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets the on-chain reference price for a key.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `Error::Unauthorized`
   * - `Error::InvalidPrice`
   */
  set_key_price: ({admin, key_id, price}: {admin: string, key_id: string, price: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a declare_trigger transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records a payout trigger for `key_id` with its type and evidence hash, so holders with an
   * active cover on that key can claim.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `Error::Unauthorized`
   *
   * # Events
   *
   * Emits `trigger`.
   */
  declare_trigger: ({admin, key_id, trigger_type, evidence_hash}: {admin: string, key_id: string, trigger_type: u32, evidence_hash: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_total_cover transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the recorded total cover, or `0` if no total cover value is stored.
   */
  get_total_cover: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_pool_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the recorded pool balance, or `0` if no pool balance is stored.
   */
  get_pool_balance: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a trigger_price_drop transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Triggers a price-drop cover condition when the stored price is below the computed threshold.
   * This entrypoint is permissionless.
   *
   * # Errors
   *
   * - `Error::InvalidPrice`
   * - `Error::InvalidThresholdBps`
   * - `Error::KeyPriceNotSet`
   * - `Error::PriceAboveThreshold`
   *
   * # Events
   *
   * Emits `trigger` with the key and threshold.
   */
  trigger_price_drop: ({key_id, purchase_price, threshold_bps}: {key_id: string, purchase_price: i128, threshold_bps: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a withdraw_premium_surplus transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Withdraws `amount` from the recorded pool balance as long as the reserve stays covered.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `Error::Unauthorized`
   * - `Error::ReserveViolation`
   */
  withdraw_premium_surplus: ({admin, amount}: {admin: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAMtBZGRzIGBhbW91bnRgIHRvIHRoZSByZWNvcmRlZCBwb29sIGJhbGFuY2UuIFRoaXMgdXBkYXRlcyB0aGUgY29udHJhY3QncyBhY2NvdW50aW5nIG9ubHk7IGl0CmRvZXMgbm90IHRyYW5zZmVyIHRva2Vucy4KCiMgQXV0aG9yaXphdGlvbgoKYGZyb21gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpJbnZhbGlkQW1vdW50YAAAAAAEZnVuZAAAAAIAAAAAAAAABGZyb20AAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAAAAAYlQYXlzIG91dCBjb3ZlciBgY292ZXJfaWRgIHRvIGBob2xkZXJgIGFmdGVyIGEgdHJpZ2dlciB3YXMgZGVjbGFyZWQgb24gaXRzIGtleSwgYW5kIHJldHVybnMKdGhlIHBheW91dC4gVGhlIHBheW91dCBpcyBjYXBwZWQgYXQgdGhlIHBvb2wgYmFsYW5jZS4KCiMgQXV0aG9yaXphdGlvbgoKYGhvbGRlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6Ok5vVHJpZ2dlcmAKLSBgRXJyb3I6OlVuYXV0aG9yaXplZGAKLSBgRXJyb3I6OkFscmVhZHlDbGFpbWVkYAotIGBFcnJvcjo6RXhwaXJlZGAKCi0gYEVycm9yOjpJbnZhbGlkQW1vdW50YCBpZiB0aGUgYW1vdW50IGlzIGludmFsaWQgZm9yIHRoaXMgb3BlcmF0aW9uLgojIEV2ZW50cwoKRW1pdHMgYGNsYWltYC4AAAAAAAAFY2xhaW0AAAAAAAACAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAACGNvdmVyX2lkAAAABgAAAAEAAAPpAAAACwAAAAM=",
        "AAAAAQAAAAAAAAAAAAAABUNvdmVyAAAAAAAABwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAdjbGFpbWVkAAAAAAEAAAAAAAAABmV4cGlyeQAAAAAABAAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAAAAAAJpZAAAAAAABgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAdwcmVtaXVtAAAAAAs=",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAACwAAAAAAAAAMVW5hdXRob3JpemVkAAAAAQAAAAAAAAANSW52YWxpZEFtb3VudAAAAAAAAAIAAAAAAAAAC0NhcEV4Y2VlZGVkAAAAAAMAAAAAAAAACU5vVHJpZ2dlcgAAAAAAAAQAAAAAAAAAB0V4cGlyZWQAAAAABQAAAAAAAAAOQWxyZWFkeUNsYWltZWQAAAAAAAYAAAAAAAAAEFJlc2VydmVWaW9sYXRpb24AAAAHAAAAAAAAAAxJbnZhbGlkUHJpY2UAAAAIAAAAAAAAAA5LZXlQcmljZU5vdFNldAAAAAAACQAAAAAAAAATSW52YWxpZFRocmVzaG9sZEJwcwAAAAAKAAAAAAAAABNQcmljZUFib3ZlVGhyZXNob2xkAAAAAAs=",
        "AAAAAAAAASlPcGVucyBhIGNvdmVyIG9mIGBhbW91bnRgIG9uIGBrZXlfaWRgIGZvciBgaG9sZGVyYCB0aGF0IGV4cGlyZXMgYGR1cmF0aW9uYCBsZWRnZXJzIGZyb20gbm93LAphbmQgcmV0dXJucyBpdHMgaWQuIFRoZSB0b3RhbCBjb3ZlciBvbiBhIGtleSBjYW5ub3QgZXhjZWVkIGBtYXhfY292ZXJfcmF0aW9fYnBzYCBvZiB0aGUKcG9vbC4KCiMgQXV0aG9yaXphdGlvbgoKYGhvbGRlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6OkludmFsaWRBbW91bnRgCi0gYEVycm9yOjpDYXBFeGNlZWRlZGAAAAAAAAAJYnV5X2NvdmVyAAAAAAAABgAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAIZHVyYXRpb24AAAAEAAAAAAAAABBwcmVtaXVtX3JhdGVfYnBzAAAABAAAAAAAAAATbWF4X2NvdmVyX3JhdGlvX2JwcwAAAAAEAAAAAQAAA+kAAAAGAAAAAw==",
        "AAAAAAAAAFVSZXR1cm5zIHRoZSBzdG9yZWQgY292ZXIgZm9yIGBjb3Zlcl9pZGAsIG9yIGBOb25lYCBpZiBubyBjb3ZlciBpcyBzdG9yZWQgZm9yIHRoYXQgaWQuAAAAAAAACWdldF9jb3ZlcgAAAAAAAAEAAAAAAAAACGNvdmVyX2lkAAAABgAAAAEAAAPoAAAH0AAAAAVDb3ZlcgAAAA==",
        "AAAAAAAAAKtJbml0aWFsaXplcyB0aGUgcG9vbCB3aXRoIGBhZG1pbmAsIGFuIGVtcHR5IHBvb2wgYmFsYW5jZSBhbmQgY292ZXIgaWRzIHN0YXJ0aW5nIGF0IDEuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6OlVuYXV0aG9yaXplZGAAAAAACmluaXRpYWxpemUAAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAAD",
        "AAAAAAAAAD9SZXR1cm5zIHRoZSBzdG9yZWQgcmVmZXJlbmNlIHByaWNlIGZvciBga2V5X2lkYCwgaWYgb25lIGlzIHNldC4AAAAADWdldF9rZXlfcHJpY2UAAAAAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAD6AAAAAs=",
        "AAAAAAAAAJpTZXRzIHRoZSBvbi1jaGFpbiByZWZlcmVuY2UgcHJpY2UgZm9yIGEga2V5LgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYEVycm9yOjpJbnZhbGlkUHJpY2VgAAAAAAANc2V0X2tleV9wcmljZQAAAAAAAAMAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAVwcmljZQAAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAAAAAO9SZWNvcmRzIGEgcGF5b3V0IHRyaWdnZXIgZm9yIGBrZXlfaWRgIHdpdGggaXRzIHR5cGUgYW5kIGV2aWRlbmNlIGhhc2gsIHNvIGhvbGRlcnMgd2l0aCBhbgphY3RpdmUgY292ZXIgb24gdGhhdCBrZXkgY2FuIGNsYWltLgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpVbmF1dGhvcml6ZWRgCgojIEV2ZW50cwoKRW1pdHMgYHRyaWdnZXJgLgAAAAAPZGVjbGFyZV90cmlnZ2VyAAAAAAQAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAx0cmlnZ2VyX3R5cGUAAAAEAAAAAAAAAA1ldmlkZW5jZV9oYXNoAAAAAAAD7gAAACAAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAAAAAEtSZXR1cm5zIHRoZSByZWNvcmRlZCB0b3RhbCBjb3Zlciwgb3IgYDBgIGlmIG5vIHRvdGFsIGNvdmVyIHZhbHVlIGlzIHN0b3JlZC4AAAAAD2dldF90b3RhbF9jb3ZlcgAAAAAAAAAAAQAAAAs=",
        "AAAAAAAAAEdSZXR1cm5zIHRoZSByZWNvcmRlZCBwb29sIGJhbGFuY2UsIG9yIGAwYCBpZiBubyBwb29sIGJhbGFuY2UgaXMgc3RvcmVkLgAAAAAQZ2V0X3Bvb2xfYmFsYW5jZQAAAAAAAAABAAAACw==",
        "AAAAAAAAATFUcmlnZ2VycyBhIHByaWNlLWRyb3AgY292ZXIgY29uZGl0aW9uIHdoZW4gdGhlIHN0b3JlZCBwcmljZSBpcyBiZWxvdyB0aGUgY29tcHV0ZWQgdGhyZXNob2xkLgpUaGlzIGVudHJ5cG9pbnQgaXMgcGVybWlzc2lvbmxlc3MuCgojIEVycm9ycwoKLSBgRXJyb3I6OkludmFsaWRQcmljZWAKLSBgRXJyb3I6OkludmFsaWRUaHJlc2hvbGRCcHNgCi0gYEVycm9yOjpLZXlQcmljZU5vdFNldGAKLSBgRXJyb3I6OlByaWNlQWJvdmVUaHJlc2hvbGRgCgojIEV2ZW50cwoKRW1pdHMgYHRyaWdnZXJgIHdpdGggdGhlIGtleSBhbmQgdGhyZXNob2xkLgAAAAAAABJ0cmlnZ2VyX3ByaWNlX2Ryb3AAAAAAAAMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAOcHVyY2hhc2VfcHJpY2UAAAAAAAsAAAAAAAAADXRocmVzaG9sZF9icHMAAAAAAAAEAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAMlXaXRoZHJhd3MgYGFtb3VudGAgZnJvbSB0aGUgcmVjb3JkZWQgcG9vbCBiYWxhbmNlIGFzIGxvbmcgYXMgdGhlIHJlc2VydmUgc3RheXMgY292ZXJlZC4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBFcnJvcjo6VW5hdXRob3JpemVkYAotIGBFcnJvcjo6UmVzZXJ2ZVZpb2xhdGlvbmAAAAAAAAAYd2l0aGRyYXdfcHJlbWl1bV9zdXJwbHVzAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    fund: this.txFromJSON<Result<void>>,
        claim: this.txFromJSON<Result<i128>>,
        buy_cover: this.txFromJSON<Result<u64>>,
        get_cover: this.txFromJSON<Option<Cover>>,
        initialize: this.txFromJSON<Result<void>>,
        get_key_price: this.txFromJSON<Option<i128>>,
        set_key_price: this.txFromJSON<Result<void>>,
        declare_trigger: this.txFromJSON<Result<void>>,
        get_total_cover: this.txFromJSON<i128>,
        get_pool_balance: this.txFromJSON<i128>,
        trigger_price_drop: this.txFromJSON<Result<void>>,
        withdraw_premium_surplus: this.txFromJSON<Result<void>>
  }
}