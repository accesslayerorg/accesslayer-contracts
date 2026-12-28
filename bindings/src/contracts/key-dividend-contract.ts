// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: key-dividend-contract
// Interface SHA-256: 5aea3577605772c0a1c953fd6b7815facc8b1e39ea1e871f6fa0717ce065a9ff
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





export interface KeyDividend {
  claimed: i128;
  creator: string;
  expiry_ledger: u32;
  reclaimed: boolean;
  snapshot_ledger: u32;
  token: string;
  total_amount: i128;
  total_supply: i128;
}

export const KeyDividendError = {
  19: {message:"NoDividendClaimable"},
  20: {message:"ZeroDistributionAmount"},
  21: {message:"NoKeyHolders"},
  23: {message:"AlreadyClaimed"},
  3: {message:"Overflow"},
  41: {message:"DeadlinePassed"},
  45: {message:"ProposalNotFound"},
  71: {message:"SnapshotNotFound"},
  74: {message:"TimelockNotElapsed"},
  200: {message:"UnsupportedToken"}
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

export const Errors = {
  1: {message:"Reentrant"}
}

export interface Client {
  /**
   * Construct and simulate a get_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns dividend `dividend_id` of `key_id`.
   *
   * # Errors
   *
   * - `KeyDividendError::SnapshotNotFound`
   */
  get_dividend: ({key_id, dividend_id}: {key_id: string, dividend_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<KeyDividend>>>

  /**
   * Construct and simulate a claim_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Transfers `wallet`'s share of dividend `dividend_id` on `key_id` to it and returns the
   * amount. Each wallet can claim a dividend once, until its expiry ledger.
   *
   * # Authorization
   *
   * `wallet` must authorize the call.
   *
   * # Errors
   *
   * - `KeyDividendError::AlreadyClaimed`
   * - `KeyDividendError::DeadlinePassed`
   * - `KeyDividendError::NoDividendClaimable`
   * - `KeyDividendError::Overflow`
   * - `KeyDividendError::SnapshotNotFound`
   * - `KeyDividendError::UnsupportedToken`
   */
  claim_dividend: ({wallet, key_id, dividend_id}: {wallet: string, key_id: string, dividend_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a declare_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Snapshots holder balances and escrows a fixed pool for pro-rata claims.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `KeyDividendError::ZeroDistributionAmount`
   * - `KeyDividendError::DeadlinePassed`
   * - `KeyDividendError::Overflow`
   * - `KeyDividendError::NoKeyHolders`
   * - `KeyDividendError::UnsupportedToken`
   */
  declare_dividend: ({creator, key_id, token, total_amount, holders, expiry_ledger}: {creator: string, key_id: string, token: string, total_amount: i128, holders: Array<string>, expiry_ledger: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

  /**
   * Construct and simulate a get_dividend_claimable transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the unclaimed pro-rata share, or zero when no claim is available.
   *
   * # Errors
   *
   * - `KeyDividendError::Overflow`
   */
  get_dividend_claimable: ({key_id, dividend_id, wallet}: {key_id: string, dividend_id: u32, wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a reclaim_expired_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns unclaimed pool funds to the creator after expiry.
   *
   * # Errors
   *
   * - `KeyDividendError::TimelockNotElapsed`
   * - `KeyDividendError::AlreadyClaimed`
   * - `KeyDividendError::Overflow`
   * - `KeyDividendError::SnapshotNotFound`
   * - `KeyDividendError::UnsupportedToken`
   */
  reclaim_expired_dividend: ({key_id, dividend_id}: {key_id: string, dividend_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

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
      new ContractSpec([ "AAAAAAAAAF1SZXR1cm5zIGRpdmlkZW5kIGBkaXZpZGVuZF9pZGAgb2YgYGtleV9pZGAuCgojIEVycm9ycwoKLSBgS2V5RGl2aWRlbmRFcnJvcjo6U25hcHNob3ROb3RGb3VuZGAAAAAAAAAMZ2V0X2RpdmlkZW5kAAAAAgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAtkaXZpZGVuZF9pZAAAAAAEAAAAAQAAA+kAAAfQAAAAC0tleURpdmlkZW5kAAAAB9AAAAAQS2V5RGl2aWRlbmRFcnJvcg==",
        "AAAAAQAAAAAAAAAAAAAAC0tleURpdmlkZW5kAAAAAAgAAAAAAAAAB2NsYWltZWQAAAAACwAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAA1leHBpcnlfbGVkZ2VyAAAAAAAABAAAAAAAAAAJcmVjbGFpbWVkAAAAAAAAAQAAAAAAAAAPc25hcHNob3RfbGVkZ2VyAAAAAAQAAAAAAAAABXRva2VuAAAAAAAAEwAAAAAAAAAMdG90YWxfYW1vdW50AAAACwAAAAAAAAAMdG90YWxfc3VwcGx5AAAACw==",
        "AAAAAAAAAb5UcmFuc2ZlcnMgYHdhbGxldGAncyBzaGFyZSBvZiBkaXZpZGVuZCBgZGl2aWRlbmRfaWRgIG9uIGBrZXlfaWRgIHRvIGl0IGFuZCByZXR1cm5zIHRoZQphbW91bnQuIEVhY2ggd2FsbGV0IGNhbiBjbGFpbSBhIGRpdmlkZW5kIG9uY2UsIHVudGlsIGl0cyBleHBpcnkgbGVkZ2VyLgoKIyBBdXRob3JpemF0aW9uCgpgd2FsbGV0YCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBLZXlEaXZpZGVuZEVycm9yOjpBbHJlYWR5Q2xhaW1lZGAKLSBgS2V5RGl2aWRlbmRFcnJvcjo6RGVhZGxpbmVQYXNzZWRgCi0gYEtleURpdmlkZW5kRXJyb3I6Ok5vRGl2aWRlbmRDbGFpbWFibGVgCi0gYEtleURpdmlkZW5kRXJyb3I6Ok92ZXJmbG93YAotIGBLZXlEaXZpZGVuZEVycm9yOjpTbmFwc2hvdE5vdEZvdW5kYAotIGBLZXlEaXZpZGVuZEVycm9yOjpVbnN1cHBvcnRlZFRva2VuYAAAAAAADmNsYWltX2RpdmlkZW5kAAAAAAADAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAALZGl2aWRlbmRfaWQAAAAABAAAAAEAAAPpAAAACwAAB9AAAAAQS2V5RGl2aWRlbmRFcnJvcg==",
        "AAAAAAAAAUJTbmFwc2hvdHMgaG9sZGVyIGJhbGFuY2VzIGFuZCBlc2Nyb3dzIGEgZml4ZWQgcG9vbCBmb3IgcHJvLXJhdGEgY2xhaW1zLgoKIyBBdXRob3JpemF0aW9uCgpgY3JlYXRvcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgS2V5RGl2aWRlbmRFcnJvcjo6WmVyb0Rpc3RyaWJ1dGlvbkFtb3VudGAKLSBgS2V5RGl2aWRlbmRFcnJvcjo6RGVhZGxpbmVQYXNzZWRgCi0gYEtleURpdmlkZW5kRXJyb3I6Ok92ZXJmbG93YAotIGBLZXlEaXZpZGVuZEVycm9yOjpOb0tleUhvbGRlcnNgCi0gYEtleURpdmlkZW5kRXJyb3I6OlVuc3VwcG9ydGVkVG9rZW5gAAAAAAAQZGVjbGFyZV9kaXZpZGVuZAAAAAYAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAV0b2tlbgAAAAAAABMAAAAAAAAADHRvdGFsX2Ftb3VudAAAAAsAAAAAAAAAB2hvbGRlcnMAAAAD6gAAABMAAAAAAAAADWV4cGlyeV9sZWRnZXIAAAAAAAAEAAAAAQAAA+kAAAAEAAAH0AAAABBLZXlEaXZpZGVuZEVycm9y",
        "AAAABAAAAAAAAAAAAAAAEEtleURpdmlkZW5kRXJyb3IAAAAKAAAAAAAAABNOb0RpdmlkZW5kQ2xhaW1hYmxlAAAAABMAAAAAAAAAFlplcm9EaXN0cmlidXRpb25BbW91bnQAAAAAABQAAAAAAAAADE5vS2V5SG9sZGVycwAAABUAAAAAAAAADkFscmVhZHlDbGFpbWVkAAAAAAAXAAAAAAAAAAhPdmVyZmxvdwAAAAMAAAAAAAAADkRlYWRsaW5lUGFzc2VkAAAAAAApAAAAAAAAABBQcm9wb3NhbE5vdEZvdW5kAAAALQAAAAAAAAAQU25hcHNob3ROb3RGb3VuZAAAAEcAAAAAAAAAElRpbWVsb2NrTm90RWxhcHNlZAAAAAAASgAAAAAAAAAQVW5zdXBwb3J0ZWRUb2tlbgAAAMg=",
        "AAAAAAAAAHNSZXR1cm5zIHRoZSB1bmNsYWltZWQgcHJvLXJhdGEgc2hhcmUsIG9yIHplcm8gd2hlbiBubyBjbGFpbSBpcyBhdmFpbGFibGUuCgojIEVycm9ycwoKLSBgS2V5RGl2aWRlbmRFcnJvcjo6T3ZlcmZsb3dgAAAAABZnZXRfZGl2aWRlbmRfY2xhaW1hYmxlAAAAAAADAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAC2RpdmlkZW5kX2lkAAAAAAQAAAAAAAAABndhbGxldAAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAAQS2V5RGl2aWRlbmRFcnJvcg==",
        "AAAAAAAAAP9SZXR1cm5zIHVuY2xhaW1lZCBwb29sIGZ1bmRzIHRvIHRoZSBjcmVhdG9yIGFmdGVyIGV4cGlyeS4KCiMgRXJyb3JzCgotIGBLZXlEaXZpZGVuZEVycm9yOjpUaW1lbG9ja05vdEVsYXBzZWRgCi0gYEtleURpdmlkZW5kRXJyb3I6OkFscmVhZHlDbGFpbWVkYAotIGBLZXlEaXZpZGVuZEVycm9yOjpPdmVyZmxvd2AKLSBgS2V5RGl2aWRlbmRFcnJvcjo6U25hcHNob3ROb3RGb3VuZGAKLSBgS2V5RGl2aWRlbmRFcnJvcjo6VW5zdXBwb3J0ZWRUb2tlbmAAAAAAGHJlY2xhaW1fZXhwaXJlZF9kaXZpZGVuZAAAAAIAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAALZGl2aWRlbmRfaWQAAAAABAAAAAEAAAPpAAAACwAAB9AAAAAQS2V5RGl2aWRlbmRFcnJvcg==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    get_dividend: this.txFromJSON<Result<KeyDividend>>,
        claim_dividend: this.txFromJSON<Result<i128>>,
        declare_dividend: this.txFromJSON<Result<u32>>,
        get_dividend_claimable: this.txFromJSON<Result<i128>>,
        reclaim_expired_dividend: this.txFromJSON<Result<i128>>
  }
}