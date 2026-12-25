// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: key-fee-discount-contract
// Interface SHA-256: ff649eec6498d590fb3c21f460429c483639a1919652d107b7d294b665ee10d0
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
   */
  buy: ({key_id, wallet, amount}: {key_id: string, wallet: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<FeeApplied>>>

  /**
   * Construct and simulate a sell transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records a sell for `(key_id, wallet)`, rolls the 24h volume bucket,
   * resolves the tier, applies its `fee_bps` to `amount`, and emits
   * `fee_tier_applied`. Returns the applied fee.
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
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a resolve_tier transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Resolves the active fee tier for `(key_id, wallet)` from the current
   * rolling 24h volume. Returns `volume_to_next_tier == None` when the
   * highest tier is already active.
   */
  resolve_tier: ({key_id, wallet}: {key_id: string, wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<TierResolution>>>

  /**
   * Construct and simulate a initialize_tiers transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configures the fee discount tiers for `key_id`. Admin-only; callable
   * once per key at creation. Validates threshold ordering and fee bounds.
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
      new ContractSpec([ "AAAAAAAAAK9SZWNvcmRzIGEgYnV5IGZvciBgKGtleV9pZCwgd2FsbGV0KWAsIHJvbGxzIHRoZSAyNGggdm9sdW1lIGJ1Y2tldCwKcmVzb2x2ZXMgdGhlIHRpZXIsIGFwcGxpZXMgaXRzIGBmZWVfYnBzYCB0byBgYW1vdW50YCwgYW5kIGVtaXRzCmBmZWVfdGllcl9hcHBsaWVkYC4gUmV0dXJucyB0aGUgYXBwbGllZCBmZWUuAAAAAANidXkAAAAAAwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAH0AAAAApGZWVBcHBsaWVkAAAAAAAD",
        "AAAAAAAAALBSZWNvcmRzIGEgc2VsbCBmb3IgYChrZXlfaWQsIHdhbGxldClgLCByb2xscyB0aGUgMjRoIHZvbHVtZSBidWNrZXQsCnJlc29sdmVzIHRoZSB0aWVyLCBhcHBsaWVzIGl0cyBgZmVlX2Jwc2AgdG8gYGFtb3VudGAsIGFuZCBlbWl0cwpgZmVlX3RpZXJfYXBwbGllZGAuIFJldHVybnMgdGhlIGFwcGxpZWQgZmVlLgAAAARzZWxsAAAAAwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAH0AAAAApGZWVBcHBsaWVkAAAAAAAD",
        "AAAAAQAAAJ1PbmUgY29uZmlndXJlZCBmZWUgdGllcjogYSB2b2x1bWUgdGhyZXNob2xkIGFuZCB0aGUgYGZlZV9icHNgIHRoYXQgYXBwbGllcwpvbmNlIHJvbGxpbmcgMjRoIHZvbHVtZSByZWFjaGVzIGl0LiBUaWVycyBtdXN0IGJlIHN0cmljdGx5IGFzY2VuZGluZyBieQp0aHJlc2hvbGQuAAAAAAAAAAAAAARUaWVyAAAAAgAAAAAAAAAHZmVlX2JwcwAAAAAEAAAAAAAAABB2b2x1bWVfdGhyZXNob2xkAAAACw==",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABQAAAERUaGUgY29udHJhY3QgYWRtaW4gb3IgdGhlIGtleSdzIHRpZXJzIGhhdmUgYWxyZWFkeSBiZWVuIGluaXRpYWxpemVkLgAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAlVGhlIGNhbGxlciBpcyBub3QgdGhlIGNvbnRyYWN0IGFkbWluLgAAAAAAAAxVbmF1dGhvcml6ZWQAAAACAAAAXlRoZSB0aWVyIGNvbmZpZ3VyYXRpb24gaXMgaW52YWxpZCAodGhyZXNob2xkcyBub3Qgc3RyaWN0bHkgYXNjZW5kaW5nIG9yCmZlZV9icHMgb3V0IG9mIHJhbmdlKS4AAAAAAAtJbnZhbGlkVGllcgAAAAADAAAAJFRoZSBrZXkgaGFzIG5vIHRpZXJzIGNvbmZpZ3VyZWQgeWV0LgAAAA5Ob3RJbml0aWFsaXplZAAAAAAABAAAAC1BbiBhbW91bnQgb3IgZmVlIGNvbXB1dGF0aW9uIG92ZXJmbG93ZWQgaTEyOC4AAAAAAAAIT3ZlcmZsb3cAAAAF",
        "AAAAAAAAADtDb25maWd1cmVkIHRpZXJzIGZvciBga2V5X2lkYCAoZW1wdHkgd2hlbiBub3QgaW5pdGlhbGl6ZWQpLgAAAAAJZ2V0X3RpZXJzAAAAAAAAAQAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+oAAAfQAAAABFRpZXI=",
        "AAAAAAAAAElDdXJyZW50IHJvbGxpbmcgMjRoIHZvbHVtZSBmb3IgYChrZXlfaWQsIHdhbGxldClgIHdpdGhvdXQgbXV0YXRpbmcgc3RhdGUuAAAAAAAACmdldF92b2x1bWUAAAAAAAIAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAQAAAAs=",
        "AAAAAAAAADVTZXRzIHRoZSBjb250cmFjdCBhZG1pbi4gQ2FsbGFibGUgb25jZSBhdCBkZXBsb3ltZW50LgAAAAAAAAppbml0aWFsaXplAAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAAAAAKdSZXNvbHZlcyB0aGUgYWN0aXZlIGZlZSB0aWVyIGZvciBgKGtleV9pZCwgd2FsbGV0KWAgZnJvbSB0aGUgY3VycmVudApyb2xsaW5nIDI0aCB2b2x1bWUuIFJldHVybnMgYHZvbHVtZV90b19uZXh0X3RpZXIgPT0gTm9uZWAgd2hlbiB0aGUKaGlnaGVzdCB0aWVyIGlzIGFscmVhZHkgYWN0aXZlLgAAAAAMcmVzb2x2ZV90aWVyAAAAAgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAABAAAD6QAAB9AAAAAOVGllclJlc29sdXRpb24AAAAAAAM=",
        "AAAAAQAAADtSZXN1bHQgb2YgYXBwbHlpbmcgdGhlIHJlc29sdmVkIHRpZXIgZmVlIHRvIGEgdHJhZGUgYW1vdW50LgAAAAAAAAAACkZlZUFwcGxpZWQAAAAAAAMAAAAAAAAACmZlZV9hbW91bnQAAAAAAAsAAAAAAAAAB2ZlZV9icHMAAAAABAAAAAAAAAAKdm9sdW1lXzI0aAAAAAAACw==",
        "AAAAAQAAADhSb2xsaW5nIDI0aCB2b2x1bWUgYnVja2V0IGZvciBhIGAoa2V5X2lkLCB3YWxsZXQpYCBwYWlyLgAAAAAAAAANUm9sbGluZ1ZvbHVtZQAAAAAAAAIAAAAAAAAACnZvbHVtZV8yNGgAAAAAAAsAAAAAAAAADHdpbmRvd19zdGFydAAAAAY=",
        "AAAAAAAAAItDb25maWd1cmVzIHRoZSBmZWUgZGlzY291bnQgdGllcnMgZm9yIGBrZXlfaWRgLiBBZG1pbi1vbmx5OyBjYWxsYWJsZQpvbmNlIHBlciBrZXkgYXQgY3JlYXRpb24uIFZhbGlkYXRlcyB0aHJlc2hvbGQgb3JkZXJpbmcgYW5kIGZlZSBib3VuZHMuAAAAABBpbml0aWFsaXplX3RpZXJzAAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABXRpZXJzAAAAAAAD6gAAB9AAAAAEVGllcgAAAAEAAAPpAAAD7QAAAAAAAAAD",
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