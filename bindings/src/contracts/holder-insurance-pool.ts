// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: holder-insurance-pool
// Interface SHA-256: 623c6ce3b6c7084051811c4515737b91d1157f6468dd22feef405669a7b569c6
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
   */
  fund: ({from, amount}: {from: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a claim transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  claim: ({holder, cover_id}: {holder: string, cover_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a buy_cover transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  buy_cover: ({holder, key_id, amount, duration, premium_rate_bps, max_cover_ratio_bps}: {holder: string, key_id: string, amount: i128, duration: u32, premium_rate_bps: u32, max_cover_ratio_bps: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a get_cover transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_cover: ({cover_id}: {cover_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Option<Cover>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_key_price transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_key_price: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<i128>>>

  /**
   * Construct and simulate a set_key_price transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Update the on-chain reference price for a key (ported from `key-insurance`).
   */
  set_key_price: ({admin, key_id, price}: {admin: string, key_id: string, price: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a declare_trigger transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  declare_trigger: ({admin, key_id, trigger_type, evidence_hash}: {admin: string, key_id: string, trigger_type: u32, evidence_hash: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_total_cover transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_total_cover: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_pool_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_pool_balance: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a trigger_price_drop transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Triggers an insurance payout condition when the current oracle price
   * drops strictly below `purchase_price * threshold_bps / 10_000`
   * (ported from `key-insurance`).
   */
  trigger_price_drop: ({key_id, purchase_price, threshold_bps}: {key_id: string, purchase_price: i128, threshold_bps: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a withdraw_premium_surplus transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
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
      new ContractSpec([ "AAAAAAAAAAAAAAAEZnVuZAAAAAIAAAAAAAAABGZyb20AAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAAAAAAAAAAAFY2xhaW0AAAAAAAACAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAACGNvdmVyX2lkAAAABgAAAAEAAAPpAAAACwAAAAM=",
        "AAAAAQAAAAAAAAAAAAAABUNvdmVyAAAAAAAABwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAdjbGFpbWVkAAAAAAEAAAAAAAAABmV4cGlyeQAAAAAABAAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAAAAAAJpZAAAAAAABgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAdwcmVtaXVtAAAAAAs=",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAACwAAAAAAAAAMVW5hdXRob3JpemVkAAAAAQAAAAAAAAANSW52YWxpZEFtb3VudAAAAAAAAAIAAAAAAAAAC0NhcEV4Y2VlZGVkAAAAAAMAAAAAAAAACU5vVHJpZ2dlcgAAAAAAAAQAAAAAAAAAB0V4cGlyZWQAAAAABQAAAAAAAAAOQWxyZWFkeUNsYWltZWQAAAAAAAYAAAAAAAAAEFJlc2VydmVWaW9sYXRpb24AAAAHAAAAAAAAAAxJbnZhbGlkUHJpY2UAAAAIAAAAAAAAAA5LZXlQcmljZU5vdFNldAAAAAAACQAAAAAAAAATSW52YWxpZFRocmVzaG9sZEJwcwAAAAAKAAAAAAAAABNQcmljZUFib3ZlVGhyZXNob2xkAAAAAAs=",
        "AAAAAAAAAAAAAAAJYnV5X2NvdmVyAAAAAAAABgAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAIZHVyYXRpb24AAAAEAAAAAAAAABBwcmVtaXVtX3JhdGVfYnBzAAAABAAAAAAAAAATbWF4X2NvdmVyX3JhdGlvX2JwcwAAAAAEAAAAAQAAA+kAAAAGAAAAAw==",
        "AAAAAAAAAAAAAAAJZ2V0X2NvdmVyAAAAAAAAAQAAAAAAAAAIY292ZXJfaWQAAAAGAAAAAQAAA+gAAAfQAAAABUNvdmVyAAAA",
        "AAAAAAAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAAAAAAANZ2V0X2tleV9wcmljZQAAAAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAPoAAAACw==",
        "AAAAAAAAAExVcGRhdGUgdGhlIG9uLWNoYWluIHJlZmVyZW5jZSBwcmljZSBmb3IgYSBrZXkgKHBvcnRlZCBmcm9tIGBrZXktaW5zdXJhbmNlYCkuAAAADXNldF9rZXlfcHJpY2UAAAAAAAADAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAFcHJpY2UAAAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAAAAAAAPZGVjbGFyZV90cmlnZ2VyAAAAAAQAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAx0cmlnZ2VyX3R5cGUAAAAEAAAAAAAAAA1ldmlkZW5jZV9oYXNoAAAAAAAD7gAAACAAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAAAAAAAAAAAPZ2V0X3RvdGFsX2NvdmVyAAAAAAAAAAABAAAACw==",
        "AAAAAAAAAAAAAAAQZ2V0X3Bvb2xfYmFsYW5jZQAAAAAAAAABAAAACw==",
        "AAAAAAAAAKJUcmlnZ2VycyBhbiBpbnN1cmFuY2UgcGF5b3V0IGNvbmRpdGlvbiB3aGVuIHRoZSBjdXJyZW50IG9yYWNsZSBwcmljZQpkcm9wcyBzdHJpY3RseSBiZWxvdyBgcHVyY2hhc2VfcHJpY2UgKiB0aHJlc2hvbGRfYnBzIC8gMTBfMDAwYAoocG9ydGVkIGZyb20gYGtleS1pbnN1cmFuY2VgKS4AAAAAABJ0cmlnZ2VyX3ByaWNlX2Ryb3AAAAAAAAMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAOcHVyY2hhc2VfcHJpY2UAAAAAAAsAAAAAAAAADXRocmVzaG9sZF9icHMAAAAAAAAEAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAAAAAAAYd2l0aGRyYXdfcHJlbWl1bV9zdXJwbHVzAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAAAw==",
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