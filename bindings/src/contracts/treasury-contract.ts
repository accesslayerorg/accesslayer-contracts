// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: treasury-contract
// Interface SHA-256: 9067ff0e3c88dfd6307c9a1b9e92226a1e463af1f9d7bf7411e4b6442c267022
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




export type DataKey = {tag: "Admin", values: void} | {tag: "Balance", values: void} | {tag: "Epoch", values: void} | {tag: "EpochHistory", values: readonly [u32]} | {tag: "Collector", values: readonly [string]} | {tag: "Split", values: void} | {tag: "TreasuryDest", values: void} | {tag: "LpPool", values: void} | {tag: "StakingPool", values: void} | {tag: "DestBalance", values: readonly [string]} | {tag: "MigratedBalance", values: readonly [string]} | {tag: "Liability", values: readonly [LiabilityKey]} | {tag: "TotalLiabilities", values: void};


export interface LiabilityKey {
  kind: LiabilityKind;
  reference: string;
}

/**
 * Sources of funds that are already owed and therefore not spendable.
 */
export type LiabilityKind = {tag: "CreatorPayout", values: void} | {tag: "HolderDividend", values: void} | {tag: "Claimant", values: void} | {tag: "PendingRefund", values: void};

export const TreasuryError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"InvalidAmount"},
  5: {message:"InvalidSplit"},
  6: {message:"ArithmeticOverflow"},
  7: {message:"InsufficientBalance"},
  8: {message:"LengthMismatch"},
  /**
   * A distribution would spend funds already reserved as a liability.
   */
  9: {message:"InsufficientSpendableBalance"},
  /**
   * Reserving this liability would exceed the collected treasury balance.
   */
  10: {message:"ReserveExceedsBalance"},
  /**
   * Releasing more than was reserved for this liability key.
   */
  11: {message:"ReleaseExceedsReserved"}
}


/**
 * Conservative reconciliation view. All amounts are integer stroops.
 */
export interface TreasuryPosition {
  balance: i128;
  liabilities: i128;
  spendable: i128;
}


export interface EpochDistribution {
  amounts: Array<i128>;
  epoch: u32;
  recipients: Array<string>;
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
   * Withdraws the recorded balance to `destination` if it is one of the configured treasury, LP, or staking destinations. Returns zero when no positive balance is recorded; otherwise removes the recorded balance and calls the destination's `receive_fee` entrypoint.
   *
   * # Errors
   *
   * - `TreasuryError::Unauthorized` if `destination` is not one of the configured addresses.
   */
  withdraw: ({destination}: {destination: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_split transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the stored fee split, or the default 100% treasury split if no split is stored.
   */
  get_split: (options?: MethodOptions) => Promise<AssembledTransaction<FeeSplit>>

  /**
   * Construct and simulate a set_split transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Validates and stores a fee split whose components each fit the basis-point denominator and sum to it.
   *
   * # Authorization
   *
   * The `admin` address must authorize the call and match the stored administrator.
   *
   * # Errors
   *
   * - `TreasuryError::NotInitialized` if no administrator is stored.
   * - `TreasuryError::Unauthorized` if `admin` is not the stored administrator.
   * - `TreasuryError::InvalidSplit` if the split is invalid.
   */
  set_split: ({admin, split}: {admin: string, split: FeeSplit}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a distribute transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records a distribution of positive amounts to recipients, subtracts their sum from the treasury balance, stores recipient and amount vectors in the current epoch history, and advances the epoch. This records a distribution; it does not transfer funds to recipients.
   *
   * # Authorization
   *
   * The stored administrator address must authorize the invocation.
   *
   * # Errors
   *
   * - `TreasuryError::NotInitialized` if no administrator is stored.
   * - `TreasuryError::LengthMismatch` if the recipient and amount vectors have different lengths.
   * - `TreasuryError::InvalidAmount` if an amount is not positive.
   * - `TreasuryError::ArithmeticOverflow` if summing the amounts overflows.
   * - `TreasuryError::InsufficientBalance` if the total exceeds the stored balance.
   * - `TreasuryError::InsufficientSpendableBalance` if the total exceeds the spendable balance.
   *
   * # Events
   *
   * Emits `FeeDistributed` with the current epoch as a topic and the recorded `EpochDistribution` as data.
   */
  distribute: ({recipients, amounts}: {recipients: Array<string>, amounts: Array<i128>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the treasury with `admin` as administrator, zero balance, epoch and liabilities, and the default 100% treasury split.
   *
   * # Errors
   *
   * - `TreasuryError::AlreadyInitialized` if an administrator is already stored.
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a collect_fee transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Canonical fee collection entrypoint.
   *
   * Requires `caller` to be an authorized collector, splits `amount` according
   * to the configured `FeeSplit`, and credits either the configured destinations
   * (for push-payment `withdraw`) or the treasury's distributable `Balance`.
   *
   * # Errors
   *
   * - `TreasuryError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   * - `TreasuryError::InvalidAmount` if the amount is invalid for this operation.
   * - `TreasuryError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
   */
  collect_fee: ({caller, key_id, amount}: {caller: string, key_id: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a receive_fee transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Receives fees pushed from another contract (including legacy migration).
   *
   * # Errors
   *
   * - `TreasuryError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   * - `TreasuryError::InvalidAmount` if the amount is invalid for this operation.
   */
  receive_fee: ({amount}: {amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a is_collector transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns whether `collector` is authorized to collect fees; returns `false` when no authorization value is stored.
   */
  is_collector: ({collector}: {collector: string}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a get_liability transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the amount reserved for the liability identified by `kind` and `reference`, or zero if none is stored.
   */
  get_liability: ({kind, reference}: {kind: LiabilityKind, reference: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a set_collector transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets whether `collector` is authorized to collect fees.
   *
   * # Authorization
   *
   * The `admin` address must authorize the call and match the stored administrator.
   *
   * # Errors
   *
   * - `TreasuryError::NotInitialized` if no administrator is stored.
   * - `TreasuryError::Unauthorized` if `admin` is not the stored administrator.
   */
  set_collector: ({admin, collector, authorized}: {admin: string, collector: string, authorized: boolean}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a migrate_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Accounts for legacy balances migrated from a deprecated fee contract.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `TreasuryError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   * - `TreasuryError::InvalidAmount` if the amount is invalid for this operation.
   */
  migrate_balance: ({admin, source_contract, amount}: {admin: string, source_contract: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a release_liability transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Subtracts `amount` from the liability identified by `kind` and `reference` and from total liabilities; removes the keyed liability when its remainder reaches zero.
   *
   * # Authorization
   *
   * The `admin` address must authorize the call and match the stored administrator.
   *
   * # Errors
   *
   * - `TreasuryError::NotInitialized` if no administrator is stored.
   * - `TreasuryError::Unauthorized` if `admin` is not the stored administrator.
   * - `TreasuryError::InvalidAmount` if `amount` is not positive.
   * - `TreasuryError::ReleaseExceedsReserved` if `amount` exceeds the recorded liability.
   * - `TreasuryError::ArithmeticOverflow` if subtracting from total liabilities underflows.
   *
   * # Events
   *
   * Emits `LiabilityReleased` with `kind` and `reference` as topics and `amount` as data.
   */
  release_liability: ({admin, kind, reference, amount}: {admin: string, kind: LiabilityKind, reference: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a reserve_liability transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Adds `amount` to the liability identified by `kind` and `reference` and to total liabilities. The reservation succeeds only when resulting liabilities do not exceed the stored treasury balance.
   *
   * # Authorization
   *
   * The `admin` address must authorize the call and match the stored administrator.
   *
   * # Errors
   *
   * - `TreasuryError::NotInitialized` if no administrator is stored.
   * - `TreasuryError::Unauthorized` if `admin` is not the stored administrator.
   * - `TreasuryError::InvalidAmount` if `amount` is not positive.
   * - `TreasuryError::ArithmeticOverflow` if a checked addition overflows.
   * - `TreasuryError::ReserveExceedsBalance` if resulting total liabilities would exceed the stored balance.
   *
   * # Events
   *
   * Emits `LiabilityReserved` with `kind` and `reference` as topics and `amount` as data.
   */
  reserve_liability: ({admin, kind, reference, amount}: {admin: string, kind: LiabilityKind, reference: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_migrated_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the amount recorded as migrated from `source_contract`, or zero if no migrated balance is stored.
   */
  get_migrated_balance: ({source_contract}: {source_contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_treasury_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the stored treasury balance, or zero if no balance is stored.
   */
  get_treasury_balance: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_spendable_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the stored treasury balance less total liabilities, floored at zero.
   */
  get_spendable_balance: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_total_liabilities transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the stored total amount of reserved liabilities, or zero if no total is stored.
   */
  get_total_liabilities: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_treasury_position transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the stored treasury balance, total liabilities, and spendable amount (balance less liabilities, floored at zero).
   */
  get_treasury_position: (options?: MethodOptions) => Promise<AssembledTransaction<TreasuryPosition>>

  /**
   * Construct and simulate a configure_destinations transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Stores the treasury, LP pool, and staking pool destination addresses used for fee routing and withdrawals.
   *
   * # Authorization
   *
   * The `admin` address must authorize the call and match the stored administrator.
   *
   * # Errors
   *
   * - `TreasuryError::NotInitialized` if no administrator is stored.
   * - `TreasuryError::Unauthorized` if `admin` is not the stored administrator.
   */
  configure_destinations: ({admin, treasury, lp_pool, staking_pool}: {admin: string, treasury: string, lp_pool: string, staking_pool: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_destination_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the recorded amount for `destination`, or zero if no destination balance is stored.
   */
  get_destination_balance: ({destination}: {destination: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_distribution_history transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the recorded `EpochDistribution` for `epoch`, or `None` if no history is stored for that epoch.
   */
  get_distribution_history: ({epoch}: {epoch: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Option<EpochDistribution>>>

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
      new ContractSpec([ "AAAAAAAAAWlXaXRoZHJhd3MgdGhlIHJlY29yZGVkIGJhbGFuY2UgdG8gYGRlc3RpbmF0aW9uYCBpZiBpdCBpcyBvbmUgb2YgdGhlIGNvbmZpZ3VyZWQgdHJlYXN1cnksIExQLCBvciBzdGFraW5nIGRlc3RpbmF0aW9ucy4gUmV0dXJucyB6ZXJvIHdoZW4gbm8gcG9zaXRpdmUgYmFsYW5jZSBpcyByZWNvcmRlZDsgb3RoZXJ3aXNlIHJlbW92ZXMgdGhlIHJlY29yZGVkIGJhbGFuY2UgYW5kIGNhbGxzIHRoZSBkZXN0aW5hdGlvbidzIGByZWNlaXZlX2ZlZWAgZW50cnlwb2ludC4KCiMgRXJyb3JzCgotIGBUcmVhc3VyeUVycm9yOjpVbmF1dGhvcml6ZWRgIGlmIGBkZXN0aW5hdGlvbmAgaXMgbm90IG9uZSBvZiB0aGUgY29uZmlndXJlZCBhZGRyZXNzZXMuAAAAAAAACHdpdGhkcmF3AAAAAQAAAAAAAAALZGVzdGluYXRpb24AAAAAEwAAAAEAAAPpAAAACwAAB9AAAAANVHJlYXN1cnlFcnJvcgAAAA==",
        "AAAAAAAAAFdSZXR1cm5zIHRoZSBzdG9yZWQgZmVlIHNwbGl0LCBvciB0aGUgZGVmYXVsdCAxMDAlIHRyZWFzdXJ5IHNwbGl0IGlmIG5vIHNwbGl0IGlzIHN0b3JlZC4AAAAACWdldF9zcGxpdAAAAAAAAAAAAAABAAAH0AAAAAhGZWVTcGxpdA==",
        "AAAAAAAAAZhWYWxpZGF0ZXMgYW5kIHN0b3JlcyBhIGZlZSBzcGxpdCB3aG9zZSBjb21wb25lbnRzIGVhY2ggZml0IHRoZSBiYXNpcy1wb2ludCBkZW5vbWluYXRvciBhbmQgc3VtIHRvIGl0LgoKIyBBdXRob3JpemF0aW9uCgpUaGUgYGFkbWluYCBhZGRyZXNzIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsIGFuZCBtYXRjaCB0aGUgc3RvcmVkIGFkbWluaXN0cmF0b3IuCgojIEVycm9ycwoKLSBgVHJlYXN1cnlFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgIGlmIG5vIGFkbWluaXN0cmF0b3IgaXMgc3RvcmVkLgotIGBUcmVhc3VyeUVycm9yOjpVbmF1dGhvcml6ZWRgIGlmIGBhZG1pbmAgaXMgbm90IHRoZSBzdG9yZWQgYWRtaW5pc3RyYXRvci4KLSBgVHJlYXN1cnlFcnJvcjo6SW52YWxpZFNwbGl0YCBpZiB0aGUgc3BsaXQgaXMgaW52YWxpZC4AAAAJc2V0X3NwbGl0AAAAAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAVzcGxpdAAAAAAAB9AAAAAIRmVlU3BsaXQAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UcmVhc3VyeUVycm9yAAAA",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAADQAAAAAAAAAAAAAABUFkbWluAAAAAAAAAAAAAAAAAAAHQmFsYW5jZQAAAAAAAAAAAAAAAAVFcG9jaAAAAAAAAAEAAAAAAAAADEVwb2NoSGlzdG9yeQAAAAEAAAAEAAAAAQAAAAAAAAAJQ29sbGVjdG9yAAAAAAAAAQAAABMAAAAAAAAAAAAAAAVTcGxpdAAAAAAAAAAAAAAAAAAADFRyZWFzdXJ5RGVzdAAAAAAAAAAAAAAABkxwUG9vbAAAAAAAAAAAAAAAAAALU3Rha2luZ1Bvb2wAAAAAAQAAAAAAAAALRGVzdEJhbGFuY2UAAAAAAQAAABMAAAABAAAAAAAAAA9NaWdyYXRlZEJhbGFuY2UAAAAAAQAAABMAAAABAAAAAAAAAAlMaWFiaWxpdHkAAAAAAAABAAAH0AAAAAxMaWFiaWxpdHlLZXkAAAAAAAAAAAAAABBUb3RhbExpYWJpbGl0aWVz",
        "AAAAAAAAA6pSZWNvcmRzIGEgZGlzdHJpYnV0aW9uIG9mIHBvc2l0aXZlIGFtb3VudHMgdG8gcmVjaXBpZW50cywgc3VidHJhY3RzIHRoZWlyIHN1bSBmcm9tIHRoZSB0cmVhc3VyeSBiYWxhbmNlLCBzdG9yZXMgcmVjaXBpZW50IGFuZCBhbW91bnQgdmVjdG9ycyBpbiB0aGUgY3VycmVudCBlcG9jaCBoaXN0b3J5LCBhbmQgYWR2YW5jZXMgdGhlIGVwb2NoLiBUaGlzIHJlY29yZHMgYSBkaXN0cmlidXRpb247IGl0IGRvZXMgbm90IHRyYW5zZmVyIGZ1bmRzIHRvIHJlY2lwaWVudHMuCgojIEF1dGhvcml6YXRpb24KClRoZSBzdG9yZWQgYWRtaW5pc3RyYXRvciBhZGRyZXNzIG11c3QgYXV0aG9yaXplIHRoZSBpbnZvY2F0aW9uLgoKIyBFcnJvcnMKCi0gYFRyZWFzdXJ5RXJyb3I6Ok5vdEluaXRpYWxpemVkYCBpZiBubyBhZG1pbmlzdHJhdG9yIGlzIHN0b3JlZC4KLSBgVHJlYXN1cnlFcnJvcjo6TGVuZ3RoTWlzbWF0Y2hgIGlmIHRoZSByZWNpcGllbnQgYW5kIGFtb3VudCB2ZWN0b3JzIGhhdmUgZGlmZmVyZW50IGxlbmd0aHMuCi0gYFRyZWFzdXJ5RXJyb3I6OkludmFsaWRBbW91bnRgIGlmIGFuIGFtb3VudCBpcyBub3QgcG9zaXRpdmUuCi0gYFRyZWFzdXJ5RXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AgaWYgc3VtbWluZyB0aGUgYW1vdW50cyBvdmVyZmxvd3MuCi0gYFRyZWFzdXJ5RXJyb3I6Okluc3VmZmljaWVudEJhbGFuY2VgIGlmIHRoZSB0b3RhbCBleGNlZWRzIHRoZSBzdG9yZWQgYmFsYW5jZS4KLSBgVHJlYXN1cnlFcnJvcjo6SW5zdWZmaWNpZW50U3BlbmRhYmxlQmFsYW5jZWAgaWYgdGhlIHRvdGFsIGV4Y2VlZHMgdGhlIHNwZW5kYWJsZSBiYWxhbmNlLgoKIyBFdmVudHMKCkVtaXRzIGBGZWVEaXN0cmlidXRlZGAgd2l0aCB0aGUgY3VycmVudCBlcG9jaCBhcyBhIHRvcGljIGFuZCB0aGUgcmVjb3JkZWQgYEVwb2NoRGlzdHJpYnV0aW9uYCBhcyBkYXRhLgAAAAAACmRpc3RyaWJ1dGUAAAAAAAIAAAAAAAAACnJlY2lwaWVudHMAAAAAA+oAAAATAAAAAAAAAAdhbW91bnRzAAAAA+oAAAALAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANVHJlYXN1cnlFcnJvcgAAAA==",
        "AAAAAAAAANlJbml0aWFsaXplcyB0aGUgdHJlYXN1cnkgd2l0aCBgYWRtaW5gIGFzIGFkbWluaXN0cmF0b3IsIHplcm8gYmFsYW5jZSwgZXBvY2ggYW5kIGxpYWJpbGl0aWVzLCBhbmQgdGhlIGRlZmF1bHQgMTAwJSB0cmVhc3VyeSBzcGxpdC4KCiMgRXJyb3JzCgotIGBUcmVhc3VyeUVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgIGlmIGFuIGFkbWluaXN0cmF0b3IgaXMgYWxyZWFkeSBzdG9yZWQuAAAAAAAACmluaXRpYWxpemUAAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADVRyZWFzdXJ5RXJyb3IAAAA=",
        "AAAAAAAAAjJDYW5vbmljYWwgZmVlIGNvbGxlY3Rpb24gZW50cnlwb2ludC4KClJlcXVpcmVzIGBjYWxsZXJgIHRvIGJlIGFuIGF1dGhvcml6ZWQgY29sbGVjdG9yLCBzcGxpdHMgYGFtb3VudGAgYWNjb3JkaW5nCnRvIHRoZSBjb25maWd1cmVkIGBGZWVTcGxpdGAsIGFuZCBjcmVkaXRzIGVpdGhlciB0aGUgY29uZmlndXJlZCBkZXN0aW5hdGlvbnMKKGZvciBwdXNoLXBheW1lbnQgYHdpdGhkcmF3YCkgb3IgdGhlIHRyZWFzdXJ5J3MgZGlzdHJpYnV0YWJsZSBgQmFsYW5jZWAuCgojIEVycm9ycwoKLSBgVHJlYXN1cnlFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YCBpZiBhIGNoZWNrZWQgYXJpdGhtZXRpYyBvcGVyYXRpb24gb3ZlcmZsb3dzIG9yIHVuZGVyZmxvd3MuCi0gYFRyZWFzdXJ5RXJyb3I6OkludmFsaWRBbW91bnRgIGlmIHRoZSBhbW91bnQgaXMgaW52YWxpZCBmb3IgdGhpcyBvcGVyYXRpb24uCi0gYFRyZWFzdXJ5RXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIGNhbGxlciBvciBzdXBwbGllZCBhZGRyZXNzIGRvZXMgbm90IG1lZXQgdGhlIHJlcXVpcmVkIGF1dGhvcml6YXRpb24gY2hlY2suAAAAAAALY29sbGVjdF9mZWUAAAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADVRyZWFzdXJ5RXJyb3IAAAA=",
        "AAAAAAAAAQJSZWNlaXZlcyBmZWVzIHB1c2hlZCBmcm9tIGFub3RoZXIgY29udHJhY3QgKGluY2x1ZGluZyBsZWdhY3kgbWlncmF0aW9uKS4KCiMgRXJyb3JzCgotIGBUcmVhc3VyeUVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgIGlmIGEgY2hlY2tlZCBhcml0aG1ldGljIG9wZXJhdGlvbiBvdmVyZmxvd3Mgb3IgdW5kZXJmbG93cy4KLSBgVHJlYXN1cnlFcnJvcjo6SW52YWxpZEFtb3VudGAgaWYgdGhlIGFtb3VudCBpcyBpbnZhbGlkIGZvciB0aGlzIG9wZXJhdGlvbi4AAAAAAAtyZWNlaXZlX2ZlZQAAAAABAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UcmVhc3VyeUVycm9yAAAA",
        "AAAAAAAAAHFSZXR1cm5zIHdoZXRoZXIgYGNvbGxlY3RvcmAgaXMgYXV0aG9yaXplZCB0byBjb2xsZWN0IGZlZXM7IHJldHVybnMgYGZhbHNlYCB3aGVuIG5vIGF1dGhvcml6YXRpb24gdmFsdWUgaXMgc3RvcmVkLgAAAAAAAAxpc19jb2xsZWN0b3IAAAABAAAAAAAAAAljb2xsZWN0b3IAAAAAAAATAAAAAQAAAAE=",
        "AAAAAAAAAG5SZXR1cm5zIHRoZSBhbW91bnQgcmVzZXJ2ZWQgZm9yIHRoZSBsaWFiaWxpdHkgaWRlbnRpZmllZCBieSBga2luZGAgYW5kIGByZWZlcmVuY2VgLCBvciB6ZXJvIGlmIG5vbmUgaXMgc3RvcmVkLgAAAAAADWdldF9saWFiaWxpdHkAAAAAAAACAAAAAAAAAARraW5kAAAH0AAAAA1MaWFiaWxpdHlLaW5kAAAAAAAAAAAAAAlyZWZlcmVuY2UAAAAAAAAQAAAAAQAAAAs=",
        "AAAAAAAAATFTZXRzIHdoZXRoZXIgYGNvbGxlY3RvcmAgaXMgYXV0aG9yaXplZCB0byBjb2xsZWN0IGZlZXMuCgojIEF1dGhvcml6YXRpb24KClRoZSBgYWRtaW5gIGFkZHJlc3MgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG1hdGNoIHRoZSBzdG9yZWQgYWRtaW5pc3RyYXRvci4KCiMgRXJyb3JzCgotIGBUcmVhc3VyeUVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgbm8gYWRtaW5pc3RyYXRvciBpcyBzdG9yZWQuCi0gYFRyZWFzdXJ5RXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgYGFkbWluYCBpcyBub3QgdGhlIHN0b3JlZCBhZG1pbmlzdHJhdG9yLgAAAAAAAA1zZXRfY29sbGVjdG9yAAAAAAAAAwAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAljb2xsZWN0b3IAAAAAAAATAAAAAAAAAAphdXRob3JpemVkAAAAAAABAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANVHJlYXN1cnlFcnJvcgAAAA==",
        "AAAAAQAAAAAAAAAAAAAADExpYWJpbGl0eUtleQAAAAIAAAAAAAAABGtpbmQAAAfQAAAADUxpYWJpbGl0eUtpbmQAAAAAAAAAAAAACXJlZmVyZW5jZQAAAAAAABA=",
        "AAAAAAAAATJBY2NvdW50cyBmb3IgbGVnYWN5IGJhbGFuY2VzIG1pZ3JhdGVkIGZyb20gYSBkZXByZWNhdGVkIGZlZSBjb250cmFjdC4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBUcmVhc3VyeUVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgIGlmIGEgY2hlY2tlZCBhcml0aG1ldGljIG9wZXJhdGlvbiBvdmVyZmxvd3Mgb3IgdW5kZXJmbG93cy4KLSBgVHJlYXN1cnlFcnJvcjo6SW52YWxpZEFtb3VudGAgaWYgdGhlIGFtb3VudCBpcyBpbnZhbGlkIGZvciB0aGlzIG9wZXJhdGlvbi4AAAAAAA9taWdyYXRlX2JhbGFuY2UAAAAAAwAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAA9zb3VyY2VfY29udHJhY3QAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANVHJlYXN1cnlFcnJvcgAAAA==",
        "AAAAAgAAAENTb3VyY2VzIG9mIGZ1bmRzIHRoYXQgYXJlIGFscmVhZHkgb3dlZCBhbmQgdGhlcmVmb3JlIG5vdCBzcGVuZGFibGUuAAAAAAAAAAANTGlhYmlsaXR5S2luZAAAAAAAAAQAAAAAAAAAAAAAAA1DcmVhdG9yUGF5b3V0AAAAAAAAAAAAAAAAAAAOSG9sZGVyRGl2aWRlbmQAAAAAAAAAAAAAAAAACENsYWltYW50AAAAAAAAAAAAAAANUGVuZGluZ1JlZnVuZAAAAA==",
        "AAAABAAAAAAAAAAAAAAADVRyZWFzdXJ5RXJyb3IAAAAAAAALAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAAA1JbnZhbGlkQW1vdW50AAAAAAAABAAAAAAAAAAMSW52YWxpZFNwbGl0AAAABQAAAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAAGAAAAAAAAABNJbnN1ZmZpY2llbnRCYWxhbmNlAAAAAAcAAAAAAAAADkxlbmd0aE1pc21hdGNoAAAAAAAIAAAAQUEgZGlzdHJpYnV0aW9uIHdvdWxkIHNwZW5kIGZ1bmRzIGFscmVhZHkgcmVzZXJ2ZWQgYXMgYSBsaWFiaWxpdHkuAAAAAAAAHEluc3VmZmljaWVudFNwZW5kYWJsZUJhbGFuY2UAAAAJAAAARVJlc2VydmluZyB0aGlzIGxpYWJpbGl0eSB3b3VsZCBleGNlZWQgdGhlIGNvbGxlY3RlZCB0cmVhc3VyeSBiYWxhbmNlLgAAAAAAABVSZXNlcnZlRXhjZWVkc0JhbGFuY2UAAAAAAAAKAAAAOFJlbGVhc2luZyBtb3JlIHRoYW4gd2FzIHJlc2VydmVkIGZvciB0aGlzIGxpYWJpbGl0eSBrZXkuAAAAFlJlbGVhc2VFeGNlZWRzUmVzZXJ2ZWQAAAAAAAs=",
        "AAAAAAAAAupTdWJ0cmFjdHMgYGFtb3VudGAgZnJvbSB0aGUgbGlhYmlsaXR5IGlkZW50aWZpZWQgYnkgYGtpbmRgIGFuZCBgcmVmZXJlbmNlYCBhbmQgZnJvbSB0b3RhbCBsaWFiaWxpdGllczsgcmVtb3ZlcyB0aGUga2V5ZWQgbGlhYmlsaXR5IHdoZW4gaXRzIHJlbWFpbmRlciByZWFjaGVzIHplcm8uCgojIEF1dGhvcml6YXRpb24KClRoZSBgYWRtaW5gIGFkZHJlc3MgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG1hdGNoIHRoZSBzdG9yZWQgYWRtaW5pc3RyYXRvci4KCiMgRXJyb3JzCgotIGBUcmVhc3VyeUVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgbm8gYWRtaW5pc3RyYXRvciBpcyBzdG9yZWQuCi0gYFRyZWFzdXJ5RXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgYGFkbWluYCBpcyBub3QgdGhlIHN0b3JlZCBhZG1pbmlzdHJhdG9yLgotIGBUcmVhc3VyeUVycm9yOjpJbnZhbGlkQW1vdW50YCBpZiBgYW1vdW50YCBpcyBub3QgcG9zaXRpdmUuCi0gYFRyZWFzdXJ5RXJyb3I6OlJlbGVhc2VFeGNlZWRzUmVzZXJ2ZWRgIGlmIGBhbW91bnRgIGV4Y2VlZHMgdGhlIHJlY29yZGVkIGxpYWJpbGl0eS4KLSBgVHJlYXN1cnlFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YCBpZiBzdWJ0cmFjdGluZyBmcm9tIHRvdGFsIGxpYWJpbGl0aWVzIHVuZGVyZmxvd3MuCgojIEV2ZW50cwoKRW1pdHMgYExpYWJpbGl0eVJlbGVhc2VkYCB3aXRoIGBraW5kYCBhbmQgYHJlZmVyZW5jZWAgYXMgdG9waWNzIGFuZCBgYW1vdW50YCBhcyBkYXRhLgAAAAAAEXJlbGVhc2VfbGlhYmlsaXR5AAAAAAAABAAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAARraW5kAAAH0AAAAA1MaWFiaWxpdHlLaW5kAAAAAAAAAAAAAAlyZWZlcmVuY2UAAAAAAAAQAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UcmVhc3VyeUVycm9yAAAA",
        "AAAAAAAAAwpBZGRzIGBhbW91bnRgIHRvIHRoZSBsaWFiaWxpdHkgaWRlbnRpZmllZCBieSBga2luZGAgYW5kIGByZWZlcmVuY2VgIGFuZCB0byB0b3RhbCBsaWFiaWxpdGllcy4gVGhlIHJlc2VydmF0aW9uIHN1Y2NlZWRzIG9ubHkgd2hlbiByZXN1bHRpbmcgbGlhYmlsaXRpZXMgZG8gbm90IGV4Y2VlZCB0aGUgc3RvcmVkIHRyZWFzdXJ5IGJhbGFuY2UuCgojIEF1dGhvcml6YXRpb24KClRoZSBgYWRtaW5gIGFkZHJlc3MgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG1hdGNoIHRoZSBzdG9yZWQgYWRtaW5pc3RyYXRvci4KCiMgRXJyb3JzCgotIGBUcmVhc3VyeUVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgbm8gYWRtaW5pc3RyYXRvciBpcyBzdG9yZWQuCi0gYFRyZWFzdXJ5RXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgYGFkbWluYCBpcyBub3QgdGhlIHN0b3JlZCBhZG1pbmlzdHJhdG9yLgotIGBUcmVhc3VyeUVycm9yOjpJbnZhbGlkQW1vdW50YCBpZiBgYW1vdW50YCBpcyBub3QgcG9zaXRpdmUuCi0gYFRyZWFzdXJ5RXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AgaWYgYSBjaGVja2VkIGFkZGl0aW9uIG92ZXJmbG93cy4KLSBgVHJlYXN1cnlFcnJvcjo6UmVzZXJ2ZUV4Y2VlZHNCYWxhbmNlYCBpZiByZXN1bHRpbmcgdG90YWwgbGlhYmlsaXRpZXMgd291bGQgZXhjZWVkIHRoZSBzdG9yZWQgYmFsYW5jZS4KCiMgRXZlbnRzCgpFbWl0cyBgTGlhYmlsaXR5UmVzZXJ2ZWRgIHdpdGggYGtpbmRgIGFuZCBgcmVmZXJlbmNlYCBhcyB0b3BpY3MgYW5kIGBhbW91bnRgIGFzIGRhdGEuAAAAAAARcmVzZXJ2ZV9saWFiaWxpdHkAAAAAAAAEAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABGtpbmQAAAfQAAAADUxpYWJpbGl0eUtpbmQAAAAAAAAAAAAACXJlZmVyZW5jZQAAAAAAABAAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADVRyZWFzdXJ5RXJyb3IAAAA=",
        "AAAAAQAAAEJDb25zZXJ2YXRpdmUgcmVjb25jaWxpYXRpb24gdmlldy4gQWxsIGFtb3VudHMgYXJlIGludGVnZXIgc3Ryb29wcy4AAAAAAAAAAAAQVHJlYXN1cnlQb3NpdGlvbgAAAAMAAAAAAAAAB2JhbGFuY2UAAAAACwAAAAAAAAALbGlhYmlsaXRpZXMAAAAACwAAAAAAAAAJc3BlbmRhYmxlAAAAAAAACw==",
        "AAAAAQAAAAAAAAAAAAAAEUVwb2NoRGlzdHJpYnV0aW9uAAAAAAAAAwAAAAAAAAAHYW1vdW50cwAAAAPqAAAACwAAAAAAAAAFZXBvY2gAAAAAAAAEAAAAAAAAAApyZWNpcGllbnRzAAAAAAPqAAAAEw==",
        "AAAAAAAAAGlSZXR1cm5zIHRoZSBhbW91bnQgcmVjb3JkZWQgYXMgbWlncmF0ZWQgZnJvbSBgc291cmNlX2NvbnRyYWN0YCwgb3IgemVybyBpZiBubyBtaWdyYXRlZCBiYWxhbmNlIGlzIHN0b3JlZC4AAAAAAAAUZ2V0X21pZ3JhdGVkX2JhbGFuY2UAAAABAAAAAAAAAA9zb3VyY2VfY29udHJhY3QAAAAAEwAAAAEAAAAL",
        "AAAAAAAAAEVSZXR1cm5zIHRoZSBzdG9yZWQgdHJlYXN1cnkgYmFsYW5jZSwgb3IgemVybyBpZiBubyBiYWxhbmNlIGlzIHN0b3JlZC4AAAAAAAAUZ2V0X3RyZWFzdXJ5X2JhbGFuY2UAAAAAAAAAAQAAAAs=",
        "AAAAAAAAAExSZXR1cm5zIHRoZSBzdG9yZWQgdHJlYXN1cnkgYmFsYW5jZSBsZXNzIHRvdGFsIGxpYWJpbGl0aWVzLCBmbG9vcmVkIGF0IHplcm8uAAAAFWdldF9zcGVuZGFibGVfYmFsYW5jZQAAAAAAAAAAAAABAAAACw==",
        "AAAAAAAAAFdSZXR1cm5zIHRoZSBzdG9yZWQgdG90YWwgYW1vdW50IG9mIHJlc2VydmVkIGxpYWJpbGl0aWVzLCBvciB6ZXJvIGlmIG5vIHRvdGFsIGlzIHN0b3JlZC4AAAAAFWdldF90b3RhbF9saWFiaWxpdGllcwAAAAAAAAAAAAABAAAACw==",
        "AAAAAAAAAHlSZXR1cm5zIHRoZSBzdG9yZWQgdHJlYXN1cnkgYmFsYW5jZSwgdG90YWwgbGlhYmlsaXRpZXMsIGFuZCBzcGVuZGFibGUgYW1vdW50IChiYWxhbmNlIGxlc3MgbGlhYmlsaXRpZXMsIGZsb29yZWQgYXQgemVybykuAAAAAAAAFWdldF90cmVhc3VyeV9wb3NpdGlvbgAAAAAAAAAAAAABAAAH0AAAABBUcmVhc3VyeVBvc2l0aW9u",
        "AAAAAAAAAWRTdG9yZXMgdGhlIHRyZWFzdXJ5LCBMUCBwb29sLCBhbmQgc3Rha2luZyBwb29sIGRlc3RpbmF0aW9uIGFkZHJlc3NlcyB1c2VkIGZvciBmZWUgcm91dGluZyBhbmQgd2l0aGRyYXdhbHMuCgojIEF1dGhvcml6YXRpb24KClRoZSBgYWRtaW5gIGFkZHJlc3MgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG1hdGNoIHRoZSBzdG9yZWQgYWRtaW5pc3RyYXRvci4KCiMgRXJyb3JzCgotIGBUcmVhc3VyeUVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgbm8gYWRtaW5pc3RyYXRvciBpcyBzdG9yZWQuCi0gYFRyZWFzdXJ5RXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgYGFkbWluYCBpcyBub3QgdGhlIHN0b3JlZCBhZG1pbmlzdHJhdG9yLgAAABZjb25maWd1cmVfZGVzdGluYXRpb25zAAAAAAAEAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAACHRyZWFzdXJ5AAAAEwAAAAAAAAAHbHBfcG9vbAAAAAATAAAAAAAAAAxzdGFraW5nX3Bvb2wAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANVHJlYXN1cnlFcnJvcgAAAA==",
        "AAAAAAAAAFtSZXR1cm5zIHRoZSByZWNvcmRlZCBhbW91bnQgZm9yIGBkZXN0aW5hdGlvbmAsIG9yIHplcm8gaWYgbm8gZGVzdGluYXRpb24gYmFsYW5jZSBpcyBzdG9yZWQuAAAAABdnZXRfZGVzdGluYXRpb25fYmFsYW5jZQAAAAABAAAAAAAAAAtkZXN0aW5hdGlvbgAAAAATAAAAAQAAAAs=",
        "AAAAAAAAAGdSZXR1cm5zIHRoZSByZWNvcmRlZCBgRXBvY2hEaXN0cmlidXRpb25gIGZvciBgZXBvY2hgLCBvciBgTm9uZWAgaWYgbm8gaGlzdG9yeSBpcyBzdG9yZWQgZm9yIHRoYXQgZXBvY2guAAAAABhnZXRfZGlzdHJpYnV0aW9uX2hpc3RvcnkAAAABAAAAAAAAAAVlcG9jaAAAAAAAAAQAAAABAAAD6AAAB9AAAAARRXBvY2hEaXN0cmlidXRpb24AAAA=",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    withdraw: this.txFromJSON<Result<i128>>,
        get_split: this.txFromJSON<FeeSplit>,
        set_split: this.txFromJSON<Result<void>>,
        distribute: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>,
        collect_fee: this.txFromJSON<Result<void>>,
        receive_fee: this.txFromJSON<Result<void>>,
        is_collector: this.txFromJSON<boolean>,
        get_liability: this.txFromJSON<i128>,
        set_collector: this.txFromJSON<Result<void>>,
        migrate_balance: this.txFromJSON<Result<void>>,
        release_liability: this.txFromJSON<Result<void>>,
        reserve_liability: this.txFromJSON<Result<void>>,
        get_migrated_balance: this.txFromJSON<i128>,
        get_treasury_balance: this.txFromJSON<i128>,
        get_spendable_balance: this.txFromJSON<i128>,
        get_total_liabilities: this.txFromJSON<i128>,
        get_treasury_position: this.txFromJSON<TreasuryPosition>,
        configure_destinations: this.txFromJSON<Result<void>>,
        get_destination_balance: this.txFromJSON<i128>,
        get_distribution_history: this.txFromJSON<Option<EpochDistribution>>
  }
}