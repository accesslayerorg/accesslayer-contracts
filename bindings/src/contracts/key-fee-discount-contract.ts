// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: key-fee-discount-contract
// Interface SHA-256: 0683ecdafe2adf01c97c04dd9463fa6eb672665e1d67e90471dfb1e1dffd8b43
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





/**
 * One configured fee tier: a volume threshold and the `fee_bps` that applies
 * once rolling 24h volume reaches it. Tiers must be strictly ascending by
 * threshold.
 */
export interface Tier {
  fee_bps: u32;
  volume_threshold: i128;
}

export const Errors = {
  /**
   * The contract admin or the key's tiers have already been initialized.
   */
  1: {message:"AlreadyInitialized"},
  /**
   * The caller is not the contract admin.
   */
  2: {message:"Unauthorized"},
  /**
   * The tier configuration is invalid (thresholds not strictly ascending or
   * fee_bps out of range).
   */
  3: {message:"InvalidTier"},
  /**
   * The key has no tiers configured yet.
   */
  4: {message:"NotInitialized"},
  /**
   * An amount or fee computation overflowed i128.
   */
  5: {message:"Overflow"}
}


/**
 * Result of applying the resolved tier fee to a trade amount.
 */
export interface FeeApplied {
  fee_amount: i128;
  fee_bps: u32;
  volume_24h: i128;
}


/**
 * Rolling 24h volume bucket for a `(key_id, wallet)` pair.
 */
export interface RollingVolume {
  volume_24h: i128;
  window_start: u64;
}


/**
 * Payload of the `fee_tier_applied` event.
 */
export interface FeeTierApplied {
  fee_bps: u32;
  key_id: string;
  volume_24h: i128;
  wallet: string;
}


/**
 * Result of resolving the active fee tier for a `(key_id, wallet)` pair.
 */
export interface TierResolution {
  fee_bps: u32;
  volume_to_next_tier: Option<i128>;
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
   * Construct and simulate a buy transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records a buy for `(key_id, wallet)`, rolls the 24h volume bucket,
   * resolves the tier, applies its `fee_bps` to `amount`, and emits
   * `fee_tier_applied`. Returns the applied fee.
   *
   * # Authorization
   *
   * `wallet` must authorize the call.
   *
   * # Errors
   *
   * - [`Error::InvalidTier`] if `amount` is negative.
   * - [`Error::NotInitialized`] if no tiers have been configured for `key_id`.
   * - [`Error::Overflow`] if volume or fee arithmetic overflows.
   */
  buy: ({key_id, wallet, amount}: {key_id: string, wallet: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<FeeApplied>>>

  /**
   * Construct and simulate a sell transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records a sell for `(key_id, wallet)`, rolls the 24h volume bucket,
   * resolves the tier, applies its `fee_bps` to `amount`, and emits
   * `fee_tier_applied`. Returns the applied fee.
   *
   * # Authorization
   *
   * `wallet` must authorize the call.
   *
   * # Errors
   *
   * - [`Error::InvalidTier`] if `amount` is negative.
   * - [`Error::NotInitialized`] if no tiers have been configured for `key_id`.
   * - [`Error::Overflow`] if volume or fee arithmetic overflows.
   */
  sell: ({key_id, wallet, amount}: {key_id: string, wallet: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<FeeApplied>>>

  /**
   * Construct and simulate a get_tiers transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configured tiers for `key_id` (empty when not initialized).
   */
  get_tiers: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Array<Tier>>>

  /**
   * Construct and simulate a get_volume transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Current rolling 24h volume for `(key_id, wallet)` without mutating state.
   */
  get_volume: ({key_id, wallet}: {key_id: string, wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets the contract admin. Callable once at deployment.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - [`Error::AlreadyInitialized`]
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a resolve_tier transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Resolves the active fee tier for `(key_id, wallet)` from the current
   * rolling 24h volume. Returns `volume_to_next_tier == None` when the
   * highest tier is already active.
   *
   * # Errors
   *
   * - [`Error::NotInitialized`] if no tiers have been configured for `key_id`.
   */
  resolve_tier: ({key_id, wallet}: {key_id: string, wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<TierResolution>>>

  /**
   * Construct and simulate a initialize_tiers transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configures the fee discount tiers for `key_id`. Admin-only; callable
   * once per key at creation. Validates threshold ordering and fee bounds.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - [`Error::NotInitialized`] if the contract admin has not been set.
   * - [`Error::Unauthorized`] if `caller` is not the contract admin.
   * - [`Error::AlreadyInitialized`] if tiers already exist for `key_id`.
   * - [`Error::InvalidTier`] if the tier thresholds or fee bounds are invalid.
   */
  initialize_tiers: ({caller, key_id, tiers}: {caller: string, key_id: string, tiers: Array<Tier>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAahSZWNvcmRzIGEgYnV5IGZvciBgKGtleV9pZCwgd2FsbGV0KWAsIHJvbGxzIHRoZSAyNGggdm9sdW1lIGJ1Y2tldCwKcmVzb2x2ZXMgdGhlIHRpZXIsIGFwcGxpZXMgaXRzIGBmZWVfYnBzYCB0byBgYW1vdW50YCwgYW5kIGVtaXRzCmBmZWVfdGllcl9hcHBsaWVkYC4gUmV0dXJucyB0aGUgYXBwbGllZCBmZWUuCgojIEF1dGhvcml6YXRpb24KCmB3YWxsZXRgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gW2BFcnJvcjo6SW52YWxpZFRpZXJgXSBpZiBgYW1vdW50YCBpcyBuZWdhdGl2ZS4KLSBbYEVycm9yOjpOb3RJbml0aWFsaXplZGBdIGlmIG5vIHRpZXJzIGhhdmUgYmVlbiBjb25maWd1cmVkIGZvciBga2V5X2lkYC4KLSBbYEVycm9yOjpPdmVyZmxvd2BdIGlmIHZvbHVtZSBvciBmZWUgYXJpdGhtZXRpYyBvdmVyZmxvd3MuAAAAA2J1eQAAAAADAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAfQAAAACkZlZUFwcGxpZWQAAAAAAAM=",
        "AAAAAAAAAalSZWNvcmRzIGEgc2VsbCBmb3IgYChrZXlfaWQsIHdhbGxldClgLCByb2xscyB0aGUgMjRoIHZvbHVtZSBidWNrZXQsCnJlc29sdmVzIHRoZSB0aWVyLCBhcHBsaWVzIGl0cyBgZmVlX2Jwc2AgdG8gYGFtb3VudGAsIGFuZCBlbWl0cwpgZmVlX3RpZXJfYXBwbGllZGAuIFJldHVybnMgdGhlIGFwcGxpZWQgZmVlLgoKIyBBdXRob3JpemF0aW9uCgpgd2FsbGV0YCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIFtgRXJyb3I6OkludmFsaWRUaWVyYF0gaWYgYGFtb3VudGAgaXMgbmVnYXRpdmUuCi0gW2BFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgXSBpZiBubyB0aWVycyBoYXZlIGJlZW4gY29uZmlndXJlZCBmb3IgYGtleV9pZGAuCi0gW2BFcnJvcjo6T3ZlcmZsb3dgXSBpZiB2b2x1bWUgb3IgZmVlIGFyaXRobWV0aWMgb3ZlcmZsb3dzLgAAAAAAAARzZWxsAAAAAwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAH0AAAAApGZWVBcHBsaWVkAAAAAAAD",
        "AAAAAQAAAJ1PbmUgY29uZmlndXJlZCBmZWUgdGllcjogYSB2b2x1bWUgdGhyZXNob2xkIGFuZCB0aGUgYGZlZV9icHNgIHRoYXQgYXBwbGllcwpvbmNlIHJvbGxpbmcgMjRoIHZvbHVtZSByZWFjaGVzIGl0LiBUaWVycyBtdXN0IGJlIHN0cmljdGx5IGFzY2VuZGluZyBieQp0aHJlc2hvbGQuAAAAAAAAAAAAAARUaWVyAAAAAgAAAAAAAAAHZmVlX2JwcwAAAAAEAAAAAAAAABB2b2x1bWVfdGhyZXNob2xkAAAACw==",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABQAAAERUaGUgY29udHJhY3QgYWRtaW4gb3IgdGhlIGtleSdzIHRpZXJzIGhhdmUgYWxyZWFkeSBiZWVuIGluaXRpYWxpemVkLgAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAlVGhlIGNhbGxlciBpcyBub3QgdGhlIGNvbnRyYWN0IGFkbWluLgAAAAAAAAxVbmF1dGhvcml6ZWQAAAACAAAAXlRoZSB0aWVyIGNvbmZpZ3VyYXRpb24gaXMgaW52YWxpZCAodGhyZXNob2xkcyBub3Qgc3RyaWN0bHkgYXNjZW5kaW5nIG9yCmZlZV9icHMgb3V0IG9mIHJhbmdlKS4AAAAAAAtJbnZhbGlkVGllcgAAAAADAAAAJFRoZSBrZXkgaGFzIG5vIHRpZXJzIGNvbmZpZ3VyZWQgeWV0LgAAAA5Ob3RJbml0aWFsaXplZAAAAAAABAAAAC1BbiBhbW91bnQgb3IgZmVlIGNvbXB1dGF0aW9uIG92ZXJmbG93ZWQgaTEyOC4AAAAAAAAIT3ZlcmZsb3cAAAAF",
        "AAAAAAAAADtDb25maWd1cmVkIHRpZXJzIGZvciBga2V5X2lkYCAoZW1wdHkgd2hlbiBub3QgaW5pdGlhbGl6ZWQpLgAAAAAJZ2V0X3RpZXJzAAAAAAAAAQAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+oAAAfQAAAABFRpZXI=",
        "AAAAAAAAAElDdXJyZW50IHJvbGxpbmcgMjRoIHZvbHVtZSBmb3IgYChrZXlfaWQsIHdhbGxldClgIHdpdGhvdXQgbXV0YXRpbmcgc3RhdGUuAAAAAAAACmdldF92b2x1bWUAAAAAAAIAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAQAAAAs=",
        "AAAAAAAAAJNTZXRzIHRoZSBjb250cmFjdCBhZG1pbi4gQ2FsbGFibGUgb25jZSBhdCBkZXBsb3ltZW50LgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gW2BFcnJvcjo6QWxyZWFkeUluaXRpYWxpemVkYF0AAAAACmluaXRpYWxpemUAAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAAD",
        "AAAAAAAAAP1SZXNvbHZlcyB0aGUgYWN0aXZlIGZlZSB0aWVyIGZvciBgKGtleV9pZCwgd2FsbGV0KWAgZnJvbSB0aGUgY3VycmVudApyb2xsaW5nIDI0aCB2b2x1bWUuIFJldHVybnMgYHZvbHVtZV90b19uZXh0X3RpZXIgPT0gTm9uZWAgd2hlbiB0aGUKaGlnaGVzdCB0aWVyIGlzIGFscmVhZHkgYWN0aXZlLgoKIyBFcnJvcnMKCi0gW2BFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgXSBpZiBubyB0aWVycyBoYXZlIGJlZW4gY29uZmlndXJlZCBmb3IgYGtleV9pZGAuAAAAAAAADHJlc29sdmVfdGllcgAAAAIAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAQAAA+kAAAfQAAAADlRpZXJSZXNvbHV0aW9uAAAAAAAD",
        "AAAAAQAAADtSZXN1bHQgb2YgYXBwbHlpbmcgdGhlIHJlc29sdmVkIHRpZXIgZmVlIHRvIGEgdHJhZGUgYW1vdW50LgAAAAAAAAAACkZlZUFwcGxpZWQAAAAAAAMAAAAAAAAACmZlZV9hbW91bnQAAAAAAAsAAAAAAAAAB2ZlZV9icHMAAAAABAAAAAAAAAAKdm9sdW1lXzI0aAAAAAAACw==",
        "AAAAAQAAADhSb2xsaW5nIDI0aCB2b2x1bWUgYnVja2V0IGZvciBhIGAoa2V5X2lkLCB3YWxsZXQpYCBwYWlyLgAAAAAAAAANUm9sbGluZ1ZvbHVtZQAAAAAAAAIAAAAAAAAACnZvbHVtZV8yNGgAAAAAAAsAAAAAAAAADHdpbmRvd19zdGFydAAAAAY=",
        "AAAAAAAAAd9Db25maWd1cmVzIHRoZSBmZWUgZGlzY291bnQgdGllcnMgZm9yIGBrZXlfaWRgLiBBZG1pbi1vbmx5OyBjYWxsYWJsZQpvbmNlIHBlciBrZXkgYXQgY3JlYXRpb24uIFZhbGlkYXRlcyB0aHJlc2hvbGQgb3JkZXJpbmcgYW5kIGZlZSBib3VuZHMuCgojIEF1dGhvcml6YXRpb24KCmBjYWxsZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gW2BFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgXSBpZiB0aGUgY29udHJhY3QgYWRtaW4gaGFzIG5vdCBiZWVuIHNldC4KLSBbYEVycm9yOjpVbmF1dGhvcml6ZWRgXSBpZiBgY2FsbGVyYCBpcyBub3QgdGhlIGNvbnRyYWN0IGFkbWluLgotIFtgRXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGBdIGlmIHRpZXJzIGFscmVhZHkgZXhpc3QgZm9yIGBrZXlfaWRgLgotIFtgRXJyb3I6OkludmFsaWRUaWVyYF0gaWYgdGhlIHRpZXIgdGhyZXNob2xkcyBvciBmZWUgYm91bmRzIGFyZSBpbnZhbGlkLgAAAAAQaW5pdGlhbGl6ZV90aWVycwAAAAMAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAV0aWVycwAAAAAAA+oAAAfQAAAABFRpZXIAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAQAAAChQYXlsb2FkIG9mIHRoZSBgZmVlX3RpZXJfYXBwbGllZGAgZXZlbnQuAAAAAAAAAA5GZWVUaWVyQXBwbGllZAAAAAAABAAAAAAAAAAHZmVlX2JwcwAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAACnZvbHVtZV8yNGgAAAAAAAsAAAAAAAAABndhbGxldAAAAAAAEw==",
        "AAAAAQAAAEZSZXN1bHQgb2YgcmVzb2x2aW5nIHRoZSBhY3RpdmUgZmVlIHRpZXIgZm9yIGEgYChrZXlfaWQsIHdhbGxldClgIHBhaXIuAAAAAAAAAAAADlRpZXJSZXNvbHV0aW9uAAAAAAACAAAAAAAAAAdmZWVfYnBzAAAAAAQAAAAAAAAAE3ZvbHVtZV90b19uZXh0X3RpZXIAAAAD6AAAAAs=",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    buy: this.txFromJSON<Result<FeeApplied>>,
        sell: this.txFromJSON<Result<FeeApplied>>,
        get_tiers: this.txFromJSON<Array<Tier>>,
        get_volume: this.txFromJSON<i128>,
        initialize: this.txFromJSON<Result<void>>,
        resolve_tier: this.txFromJSON<Result<TierResolution>>,
        initialize_tiers: this.txFromJSON<Result<void>>
  }
}