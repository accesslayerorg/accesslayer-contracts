// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: protocol-fee-contract
// Interface SHA-256: b78db42b50f4ad71c6be5d9e5aa7b1a96c798fc5401fcc2ed90d6f594a31cd18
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




export const FeeError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"InvalidSplit"},
  4: {message:"InvalidAmount"},
  5: {message:"ArithmeticOverflow"},
  6: {message:"Deprecated"}
}


export interface FeeSplitUpdatedEvent {
  caller: string;
  new_split: FeeSplit;
  old_split: FeeSplit;
}


export interface ProtocolFeeInitializedEvent {
  admin: string;
  default_split: FeeSplit;
  lp_pool: string;
  staking_pool: string;
  swap_contract: string;
  treasury: string;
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
   * Construct and simulate a withdraw transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the recorded balance for a configured treasury, LP, or staking destination. A positive balance is removed from storage and sent to the destination through `receive_fee`; a zero or negative balance is returned without removal or a receiver call.
   *
   * # Errors
   *
   * - `FeeError::Unauthorized` if `destination` is not a configured fee destination.
   *
   * # Events
   *
   * Emits the `withdrawn` event only when a positive balance is sent successfully.
   */
  withdraw: ({destination}: {destination: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a set_split transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Validates and stores a new fee split whose components sum to 10,000 basis points and are each at most 10,000.
   *
   * # Authorization
   *
   * The `caller` must authorize the invocation and be the configured admin.
   *
   * # Errors
   *
   * - `FeeError::Unauthorized` if `caller` is not the configured admin.
   * - `FeeError::InvalidSplit` if the split is invalid.
   *
   * # Events
   *
   * Emits the `split_upd` configuration-change event with the old and new split.
   */
  set_split: ({caller, split}: {caller: string, split: FeeSplit}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract once, storing the admin, swap contract, fee destinations, and default split (5,000/2,500/2,500 basis points).
   *
   * # Authorization
   *
   * The `admin` address must authorize the invocation.
   *
   * # Errors
   *
   * - `FeeError::AlreadyInitialized` if an admin is already stored.
   *
   * # Events
   *
   * Emits the initialization event with topic `init` and a `ProtocolFeeInitializedEvent` payload.
   */
  initialize: ({admin, swap_contract, treasury, lp_pool, staking_pool}: {admin: string, swap_contract: string, treasury: string, lp_pool: string, staking_pool: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a collect_fee transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Legacy entrypoint that allocates a positive fee among the configured treasury, LP, and staking destinations and records the resulting balances. The staking share receives the remainder after the treasury and LP shares. It is deprecated after a treasury contract is configured.
   *
   * # Authorization
   *
   * Unless disabled by migration, the `caller` must authorize the invocation and equal the configured swap contract.
   *
   * # Errors
   *
   * - `FeeError::Deprecated` if a treasury contract has been configured.
   * - `FeeError::Unauthorized` if the configured swap contract or a fee destination is missing, or `caller` is not the swap contract.
   * - `FeeError::InvalidAmount` if `amount` is not positive.
   * - `FeeError::InvalidSplit` if no fee split is stored.
   * - `FeeError::ArithmeticOverflow` if share calculation or balance accumulation overflows.
   *
   * # Events
   *
   * Emits `FeeCollected` with `key_id` in the topics and the amount and allocated shares as data.
   */
  collect_fee: ({caller, key_id, amount}: {caller: string, key_id: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the stored balance for `destination`, or `0` if no balance is stored.
   */
  get_balance: ({destination}: {destination: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a migrate_to_treasury transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Migrates all remaining destination balances to the canonical `TreasuryContract`
   * and disables future `collect_fee` calls on this legacy contract.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `FeeError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   */
  migrate_to_treasury: ({caller, treasury_contract}: {caller: string, treasury_contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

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
      new ContractSpec([ "AAAAAAAAAbJSZXR1cm5zIHRoZSByZWNvcmRlZCBiYWxhbmNlIGZvciBhIGNvbmZpZ3VyZWQgdHJlYXN1cnksIExQLCBvciBzdGFraW5nIGRlc3RpbmF0aW9uLiBBIHBvc2l0aXZlIGJhbGFuY2UgaXMgcmVtb3ZlZCBmcm9tIHN0b3JhZ2UgYW5kIHNlbnQgdG8gdGhlIGRlc3RpbmF0aW9uIHRocm91Z2ggYHJlY2VpdmVfZmVlYDsgYSB6ZXJvIG9yIG5lZ2F0aXZlIGJhbGFuY2UgaXMgcmV0dXJuZWQgd2l0aG91dCByZW1vdmFsIG9yIGEgcmVjZWl2ZXIgY2FsbC4KCiMgRXJyb3JzCgotIGBGZWVFcnJvcjo6VW5hdXRob3JpemVkYCBpZiBgZGVzdGluYXRpb25gIGlzIG5vdCBhIGNvbmZpZ3VyZWQgZmVlIGRlc3RpbmF0aW9uLgoKIyBFdmVudHMKCkVtaXRzIHRoZSBgd2l0aGRyYXduYCBldmVudCBvbmx5IHdoZW4gYSBwb3NpdGl2ZSBiYWxhbmNlIGlzIHNlbnQgc3VjY2Vzc2Z1bGx5LgAAAAAACHdpdGhkcmF3AAAAAQAAAAAAAAALZGVzdGluYXRpb24AAAAAEwAAAAEAAAPpAAAACwAAB9AAAAAIRmVlRXJyb3I=",
        "AAAAAAAAAaJWYWxpZGF0ZXMgYW5kIHN0b3JlcyBhIG5ldyBmZWUgc3BsaXQgd2hvc2UgY29tcG9uZW50cyBzdW0gdG8gMTAsMDAwIGJhc2lzIHBvaW50cyBhbmQgYXJlIGVhY2ggYXQgbW9zdCAxMCwwMDAuCgojIEF1dGhvcml6YXRpb24KClRoZSBgY2FsbGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgaW52b2NhdGlvbiBhbmQgYmUgdGhlIGNvbmZpZ3VyZWQgYWRtaW4uCgojIEVycm9ycwoKLSBgRmVlRXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgYGNhbGxlcmAgaXMgbm90IHRoZSBjb25maWd1cmVkIGFkbWluLgotIGBGZWVFcnJvcjo6SW52YWxpZFNwbGl0YCBpZiB0aGUgc3BsaXQgaXMgaW52YWxpZC4KCiMgRXZlbnRzCgpFbWl0cyB0aGUgYHNwbGl0X3VwZGAgY29uZmlndXJhdGlvbi1jaGFuZ2UgZXZlbnQgd2l0aCB0aGUgb2xkIGFuZCBuZXcgc3BsaXQuAAAAAAAJc2V0X3NwbGl0AAAAAAAAAgAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAVzcGxpdAAAAAAAB9AAAAAIRmVlU3BsaXQAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAhGZWVFcnJvcg==",
        "AAAAAAAAAX9Jbml0aWFsaXplcyB0aGUgY29udHJhY3Qgb25jZSwgc3RvcmluZyB0aGUgYWRtaW4sIHN3YXAgY29udHJhY3QsIGZlZSBkZXN0aW5hdGlvbnMsIGFuZCBkZWZhdWx0IHNwbGl0ICg1LDAwMC8yLDUwMC8yLDUwMCBiYXNpcyBwb2ludHMpLgoKIyBBdXRob3JpemF0aW9uCgpUaGUgYGFkbWluYCBhZGRyZXNzIG11c3QgYXV0aG9yaXplIHRoZSBpbnZvY2F0aW9uLgoKIyBFcnJvcnMKCi0gYEZlZUVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgIGlmIGFuIGFkbWluIGlzIGFscmVhZHkgc3RvcmVkLgoKIyBFdmVudHMKCkVtaXRzIHRoZSBpbml0aWFsaXphdGlvbiBldmVudCB3aXRoIHRvcGljIGBpbml0YCBhbmQgYSBgUHJvdG9jb2xGZWVJbml0aWFsaXplZEV2ZW50YCBwYXlsb2FkLgAAAAAKaW5pdGlhbGl6ZQAAAAAABQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAA1zd2FwX2NvbnRyYWN0AAAAAAAAEwAAAAAAAAAIdHJlYXN1cnkAAAATAAAAAAAAAAdscF9wb29sAAAAABMAAAAAAAAADHN0YWtpbmdfcG9vbAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAhGZWVFcnJvcg==",
        "AAAABAAAAAAAAAAAAAAACEZlZUVycm9yAAAABgAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAACAAAAAAAAAAxJbnZhbGlkU3BsaXQAAAADAAAAAAAAAA1JbnZhbGlkQW1vdW50AAAAAAAABAAAAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAAFAAAAAAAAAApEZXByZWNhdGVkAAAAAAAG",
        "AAAAAAAAA5pMZWdhY3kgZW50cnlwb2ludCB0aGF0IGFsbG9jYXRlcyBhIHBvc2l0aXZlIGZlZSBhbW9uZyB0aGUgY29uZmlndXJlZCB0cmVhc3VyeSwgTFAsIGFuZCBzdGFraW5nIGRlc3RpbmF0aW9ucyBhbmQgcmVjb3JkcyB0aGUgcmVzdWx0aW5nIGJhbGFuY2VzLiBUaGUgc3Rha2luZyBzaGFyZSByZWNlaXZlcyB0aGUgcmVtYWluZGVyIGFmdGVyIHRoZSB0cmVhc3VyeSBhbmQgTFAgc2hhcmVzLiBJdCBpcyBkZXByZWNhdGVkIGFmdGVyIGEgdHJlYXN1cnkgY29udHJhY3QgaXMgY29uZmlndXJlZC4KCiMgQXV0aG9yaXphdGlvbgoKVW5sZXNzIGRpc2FibGVkIGJ5IG1pZ3JhdGlvbiwgdGhlIGBjYWxsZXJgIG11c3QgYXV0aG9yaXplIHRoZSBpbnZvY2F0aW9uIGFuZCBlcXVhbCB0aGUgY29uZmlndXJlZCBzd2FwIGNvbnRyYWN0LgoKIyBFcnJvcnMKCi0gYEZlZUVycm9yOjpEZXByZWNhdGVkYCBpZiBhIHRyZWFzdXJ5IGNvbnRyYWN0IGhhcyBiZWVuIGNvbmZpZ3VyZWQuCi0gYEZlZUVycm9yOjpVbmF1dGhvcml6ZWRgIGlmIHRoZSBjb25maWd1cmVkIHN3YXAgY29udHJhY3Qgb3IgYSBmZWUgZGVzdGluYXRpb24gaXMgbWlzc2luZywgb3IgYGNhbGxlcmAgaXMgbm90IHRoZSBzd2FwIGNvbnRyYWN0LgotIGBGZWVFcnJvcjo6SW52YWxpZEFtb3VudGAgaWYgYGFtb3VudGAgaXMgbm90IHBvc2l0aXZlLgotIGBGZWVFcnJvcjo6SW52YWxpZFNwbGl0YCBpZiBubyBmZWUgc3BsaXQgaXMgc3RvcmVkLgotIGBGZWVFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YCBpZiBzaGFyZSBjYWxjdWxhdGlvbiBvciBiYWxhbmNlIGFjY3VtdWxhdGlvbiBvdmVyZmxvd3MuCgojIEV2ZW50cwoKRW1pdHMgYEZlZUNvbGxlY3RlZGAgd2l0aCBga2V5X2lkYCBpbiB0aGUgdG9waWNzIGFuZCB0aGUgYW1vdW50IGFuZCBhbGxvY2F0ZWQgc2hhcmVzIGFzIGRhdGEuAAAAAAALY29sbGVjdF9mZWUAAAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAACEZlZUVycm9y",
        "AAAAAAAAAE1SZXR1cm5zIHRoZSBzdG9yZWQgYmFsYW5jZSBmb3IgYGRlc3RpbmF0aW9uYCwgb3IgYDBgIGlmIG5vIGJhbGFuY2UgaXMgc3RvcmVkLgAAAAAAAAtnZXRfYmFsYW5jZQAAAAABAAAAAAAAAAtkZXN0aW5hdGlvbgAAAAATAAAAAQAAAAs=",
        "AAAAAAAAAStNaWdyYXRlcyBhbGwgcmVtYWluaW5nIGRlc3RpbmF0aW9uIGJhbGFuY2VzIHRvIHRoZSBjYW5vbmljYWwgYFRyZWFzdXJ5Q29udHJhY3RgCmFuZCBkaXNhYmxlcyBmdXR1cmUgYGNvbGxlY3RfZmVlYCBjYWxscyBvbiB0aGlzIGxlZ2FjeSBjb250cmFjdC4KCiMgQXV0aG9yaXphdGlvbgoKYGNhbGxlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRmVlRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AgaWYgYSBjaGVja2VkIGFyaXRobWV0aWMgb3BlcmF0aW9uIG92ZXJmbG93cyBvciB1bmRlcmZsb3dzLgAAAAATbWlncmF0ZV90b190cmVhc3VyeQAAAAACAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAAEXRyZWFzdXJ5X2NvbnRyYWN0AAAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAAIRmVlRXJyb3I=",
        "AAAAAQAAAAAAAAAAAAAAFEZlZVNwbGl0VXBkYXRlZEV2ZW50AAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAluZXdfc3BsaXQAAAAAAAfQAAAACEZlZVNwbGl0AAAAAAAAAAlvbGRfc3BsaXQAAAAAAAfQAAAACEZlZVNwbGl0",
        "AAAAAQAAAAAAAAAAAAAAG1Byb3RvY29sRmVlSW5pdGlhbGl6ZWRFdmVudAAAAAAGAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAADWRlZmF1bHRfc3BsaXQAAAAAAAfQAAAACEZlZVNwbGl0AAAAAAAAAAdscF9wb29sAAAAABMAAAAAAAAADHN0YWtpbmdfcG9vbAAAABMAAAAAAAAADXN3YXBfY29udHJhY3QAAAAAAAATAAAAAAAAAAh0cmVhc3VyeQAAABM=",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    withdraw: this.txFromJSON<Result<i128>>,
        set_split: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>,
        collect_fee: this.txFromJSON<Result<void>>,
        get_balance: this.txFromJSON<i128>,
        migrate_to_treasury: this.txFromJSON<Result<i128>>
  }
}