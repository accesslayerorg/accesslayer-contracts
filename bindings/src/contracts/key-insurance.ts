// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: key-insurance
// Interface SHA-256: 25bb5c235582f455f3c1bf5467503cbf6c33a067e6fcdaa2a45a23b66abfad09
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




export type DataKey = {tag: "Admin", values: void} | {tag: "KeyPrice", values: readonly [string]} | {tag: "Policy", values: readonly [string, string]};

/**
 * Contract error variants.
 *
 * **IMPORTANT**: append only — never insert or reorder. Discriminants are ABI.
 */
export const ContractError = {
  /**
   * coverage_amount must be > 0.
   */
  1: {message:"InvalidCoverageAmount"},
  /**
   * threshold_bps must be > 0 and < BPS_MAX.
   */
  2: {message:"InvalidThresholdBps"},
  /**
   * An active policy already exists for this (wallet, key_id) pair.
   */
  3: {message:"PolicyAlreadyExists"},
  /**
   * No active policy found for this (wallet, key_id) pair.
   */
  4: {message:"PolicyNotFound"},
  /**
   * The policy has expired.
   */
  5: {message:"PolicyExpired"},
  /**
   * Current price is at or above the threshold; payout not triggered.
   */
  6: {message:"PriceAboveThreshold"},
  /**
   * Arithmetic overflow during premium or payout calculation.
   */
  7: {message:"Overflow"},
  /**
   * The oracle price must be > 0.
   */
  8: {message:"InvalidPrice"},
  /**
   * Admin address has not been set.
   */
  9: {message:"AdminNotSet"},
  /**
   * Caller is not the admin.
   */
  10: {message:"Unauthorised"},
  /**
   * Key price has not been set via set_key_price.
   */
  11: {message:"KeyPriceNotSet"}
}


/**
 * Read-only view returned by `get_insurance`.
 */
export interface InsuranceView {
  coverage_amount: i128;
  expiry: u64;
  key_id: string;
  paid_out: boolean;
  premium: i128;
  purchase_price: i128;
  threshold_bps: u32;
  wallet: string;
}


/**
 * A holder's insurance policy for a specific key.
 */
export interface InsurancePolicy {
  /**
 * Coverage amount the holder is protected for.
 */
coverage_amount: i128;
  /**
 * Ledger timestamp at policy expiry.
 */
expiry: u64;
  key_id: string;
  /**
 * Whether a payout has already been triggered (prevents double-claim).
 */
paid_out: boolean;
  /**
 * Premium paid by the holder.
 */
premium: i128;
  /**
 * Key price at the time of purchase; used to evaluate the threshold.
 */
purchase_price: i128;
  /**
 * Threshold expressed as basis points of purchase_price.
 * Payout triggers when current_price < purchase_price * threshold_bps / BPS_MAX.
 */
threshold_bps: u32;
  wallet: string;
}


/**
 * Stable payload for the `InsurancePurchased` event.
 *
 * Topics: `(INSURANCE_PURCHASED_NAME, wallet, key_id)`
 * Data:   `InsurancePurchasedEvent`
 */
export interface InsurancePurchasedEvent {
  /**
 * Coverage amount locked by the policy (in contract token units).
 */
coverage_amount: i128;
  /**
 * Ledger timestamp at which the policy expires.
 */
expiry: u64;
  key_id: string;
  /**
 * Premium paid by the holder.
 */
premium: i128;
  /**
 * Trigger threshold expressed in basis points of the purchase price.
 */
threshold_bps: u32;
  wallet: string;
}


/**
 * Stable payload for the `InsurancePayoutTriggered` event.
 *
 * Topics: `(INSURANCE_PAYOUT_NAME, wallet, key_id)`
 * Data:   `InsurancePayoutTriggeredEvent`
 */
export interface InsurancePayoutTriggeredEvent {
  key_id: string;
  /**
 * Actual amount paid out (≤ coverage_amount).
 */
payout_amount: i128;
  wallet: string;
}

export interface Client {
  /**
   * Construct and simulate a set_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Set the protocol admin. First call is open; subsequent calls require
   * the existing admin to authorise (mirrors creator-keys pattern).
   */
  set_admin: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a get_insurance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return policy details for `(wallet, key_id)`, or `None` if no policy exists.
   */
  get_insurance: ({wallet, key_id}: {wallet: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<InsuranceView>>>

  /**
   * Construct and simulate a get_key_price transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read the current price for a key.
   */
  get_key_price: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<i128>>>

  /**
   * Construct and simulate a set_key_price transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Update the on-chain price for a key. Called by admin or an authorised
   * price-feed contract to reflect current market price.
   *
   * # Errors
   *
   * - `ContractError::AdminNotSet` if the operation's required precondition is not satisfied.
   * - `ContractError::InvalidPrice` if the price is not positive.
   * - `ContractError::Unauthorised` if the caller or supplied address does not meet the required authorisation check.
   */
  set_key_price: ({admin, key_id, price}: {admin: string, key_id: string, price: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a trigger_payout transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Trigger a payout for `holder`'s policy on `key_id`.
   *
   * Succeeds when all of the following hold:
   * - An active, non-expired, not-yet-paid policy exists.
   * - The current key price is strictly below `purchase_price * threshold_bps / 10_000`.
   *
   * The payout is capped at `coverage_amount`. The policy is marked paid_out
   * so it cannot be claimed twice.
   *
   * Emits [`events::InsurancePayoutTriggeredEvent`].
   *
   * # Errors
   *
   * - `ContractError::KeyPriceNotSet` if no price is stored for the key.
   * - `ContractError::PolicyExpired` if the policy has expired.
   * - `ContractError::PolicyNotFound` if no unpaid policy is stored for the holder and key.
   * - `ContractError::PriceAboveThreshold` if the current price is not below the policy threshold.
   */
  trigger_payout: ({key_id, holder}: {key_id: string, holder: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a purchase_insurance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Purchase an insurance policy for `key_id`.
   *
   * - `coverage_amount`: the maximum payout the holder is covered for (> 0).
   * - `threshold_bps`: payout triggers when current price drops below
   * `purchase_price * threshold_bps / 10_000`. Must be in (0, 10_000).
   *
   * Premium = 1% of coverage_amount per 30-day period, deducted from the
   * holder's allowance. The policy expires after one 30-day period.
   *
   * Emits [`events::InsurancePurchasedEvent`].
   *
   * # Authorization
   *
   * `wallet` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::InvalidCoverageAmount` if the coverage amount is not positive.
   * - `ContractError::InvalidThresholdBps` if the threshold basis points are outside the supported range.
   * - `ContractError::KeyPriceNotSet` if no price is stored for the key.
   * - `ContractError::Overflow` if an arithmetic operation overflows or underflows.
   * - `ContractError::PolicyAlreadyExists` if an active policy already exists for this holder and key.
   */
  purchase_insurance: ({wallet, key_id, coverage_amount, threshold_bps}: {wallet: string, key_id: string, coverage_amount: i128, threshold_bps: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<InsuranceView>>>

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
      new ContractSpec([ "AAAAAAAAAIRTZXQgdGhlIHByb3RvY29sIGFkbWluLiBGaXJzdCBjYWxsIGlzIG9wZW47IHN1YnNlcXVlbnQgY2FsbHMgcmVxdWlyZQp0aGUgZXhpc3RpbmcgYWRtaW4gdG8gYXV0aG9yaXNlIChtaXJyb3JzIGNyZWF0b3Ita2V5cyBwYXR0ZXJuKS4AAAAJc2V0X2FkbWluAAAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAA==",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAAAwAAAAAAAAAPUHJvdG9jb2wgYWRtaW4uAAAAAAVBZG1pbgAAAAAAAAEAAAA1Q3VycmVudCBwcmljZSBmb3IgYSBrZXk6IGBEYXRhS2V5OjpLZXlQcmljZShrZXlfaWQpYC4AAAAAAAAIS2V5UHJpY2UAAAABAAAAEwAAAAEAAAAxQWN0aXZlIHBvbGljeTogYERhdGFLZXk6OlBvbGljeSh3YWxsZXQsIGtleV9pZClgLgAAAAAAAAZQb2xpY3kAAAAAAAIAAAATAAAAEw==",
        "AAAAAAAAAExSZXR1cm4gcG9saWN5IGRldGFpbHMgZm9yIGAod2FsbGV0LCBrZXlfaWQpYCwgb3IgYE5vbmVgIGlmIG5vIHBvbGljeSBleGlzdHMuAAAADWdldF9pbnN1cmFuY2UAAAAAAAACAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAPoAAAH0AAAAA1JbnN1cmFuY2VWaWV3AAAA",
        "AAAAAAAAACFSZWFkIHRoZSBjdXJyZW50IHByaWNlIGZvciBhIGtleS4AAAAAAAANZ2V0X2tleV9wcmljZQAAAAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAPoAAAACw==",
        "AAAAAAAAAY9VcGRhdGUgdGhlIG9uLWNoYWluIHByaWNlIGZvciBhIGtleS4gQ2FsbGVkIGJ5IGFkbWluIG9yIGFuIGF1dGhvcmlzZWQKcHJpY2UtZmVlZCBjb250cmFjdCB0byByZWZsZWN0IGN1cnJlbnQgbWFya2V0IHByaWNlLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkFkbWluTm90U2V0YCBpZiB0aGUgb3BlcmF0aW9uJ3MgcmVxdWlyZWQgcHJlY29uZGl0aW9uIGlzIG5vdCBzYXRpc2ZpZWQuCi0gYENvbnRyYWN0RXJyb3I6OkludmFsaWRQcmljZWAgaWYgdGhlIHByaWNlIGlzIG5vdCBwb3NpdGl2ZS4KLSBgQ29udHJhY3RFcnJvcjo6VW5hdXRob3Jpc2VkYCBpZiB0aGUgY2FsbGVyIG9yIHN1cHBsaWVkIGFkZHJlc3MgZG9lcyBub3QgbWVldCB0aGUgcmVxdWlyZWQgYXV0aG9yaXNhdGlvbiBjaGVjay4AAAAADXNldF9rZXlfcHJpY2UAAAAAAAADAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAFcHJpY2UAAAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAsZUcmlnZ2VyIGEgcGF5b3V0IGZvciBgaG9sZGVyYCdzIHBvbGljeSBvbiBga2V5X2lkYC4KClN1Y2NlZWRzIHdoZW4gYWxsIG9mIHRoZSBmb2xsb3dpbmcgaG9sZDoKLSBBbiBhY3RpdmUsIG5vbi1leHBpcmVkLCBub3QteWV0LXBhaWQgcG9saWN5IGV4aXN0cy4KLSBUaGUgY3VycmVudCBrZXkgcHJpY2UgaXMgc3RyaWN0bHkgYmVsb3cgYHB1cmNoYXNlX3ByaWNlICogdGhyZXNob2xkX2JwcyAvIDEwXzAwMGAuCgpUaGUgcGF5b3V0IGlzIGNhcHBlZCBhdCBgY292ZXJhZ2VfYW1vdW50YC4gVGhlIHBvbGljeSBpcyBtYXJrZWQgcGFpZF9vdXQKc28gaXQgY2Fubm90IGJlIGNsYWltZWQgdHdpY2UuCgpFbWl0cyBbYGV2ZW50czo6SW5zdXJhbmNlUGF5b3V0VHJpZ2dlcmVkRXZlbnRgXS4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpLZXlQcmljZU5vdFNldGAgaWYgbm8gcHJpY2UgaXMgc3RvcmVkIGZvciB0aGUga2V5LgotIGBDb250cmFjdEVycm9yOjpQb2xpY3lFeHBpcmVkYCBpZiB0aGUgcG9saWN5IGhhcyBleHBpcmVkLgotIGBDb250cmFjdEVycm9yOjpQb2xpY3lOb3RGb3VuZGAgaWYgbm8gdW5wYWlkIHBvbGljeSBpcyBzdG9yZWQgZm9yIHRoZSBob2xkZXIgYW5kIGtleS4KLSBgQ29udHJhY3RFcnJvcjo6UHJpY2VBYm92ZVRocmVzaG9sZGAgaWYgdGhlIGN1cnJlbnQgcHJpY2UgaXMgbm90IGJlbG93IHRoZSBwb2xpY3kgdGhyZXNob2xkLgAAAAAADnRyaWdnZXJfcGF5b3V0AAAAAAACAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAABAAAAGhDb250cmFjdCBlcnJvciB2YXJpYW50cy4KCioqSU1QT1JUQU5UKio6IGFwcGVuZCBvbmx5IOKAlCBuZXZlciBpbnNlcnQgb3IgcmVvcmRlci4gRGlzY3JpbWluYW50cyBhcmUgQUJJLgAAAAAAAAANQ29udHJhY3RFcnJvcgAAAAAAAAsAAAAcY292ZXJhZ2VfYW1vdW50IG11c3QgYmUgPiAwLgAAABVJbnZhbGlkQ292ZXJhZ2VBbW91bnQAAAAAAAABAAAAKHRocmVzaG9sZF9icHMgbXVzdCBiZSA+IDAgYW5kIDwgQlBTX01BWC4AAAATSW52YWxpZFRocmVzaG9sZEJwcwAAAAACAAAAP0FuIGFjdGl2ZSBwb2xpY3kgYWxyZWFkeSBleGlzdHMgZm9yIHRoaXMgKHdhbGxldCwga2V5X2lkKSBwYWlyLgAAAAATUG9saWN5QWxyZWFkeUV4aXN0cwAAAAADAAAANk5vIGFjdGl2ZSBwb2xpY3kgZm91bmQgZm9yIHRoaXMgKHdhbGxldCwga2V5X2lkKSBwYWlyLgAAAAAADlBvbGljeU5vdEZvdW5kAAAAAAAEAAAAF1RoZSBwb2xpY3kgaGFzIGV4cGlyZWQuAAAAAA1Qb2xpY3lFeHBpcmVkAAAAAAAABQAAAEFDdXJyZW50IHByaWNlIGlzIGF0IG9yIGFib3ZlIHRoZSB0aHJlc2hvbGQ7IHBheW91dCBub3QgdHJpZ2dlcmVkLgAAAAAAABNQcmljZUFib3ZlVGhyZXNob2xkAAAAAAYAAAA5QXJpdGhtZXRpYyBvdmVyZmxvdyBkdXJpbmcgcHJlbWl1bSBvciBwYXlvdXQgY2FsY3VsYXRpb24uAAAAAAAACE92ZXJmbG93AAAABwAAAB1UaGUgb3JhY2xlIHByaWNlIG11c3QgYmUgPiAwLgAAAAAAAAxJbnZhbGlkUHJpY2UAAAAIAAAAH0FkbWluIGFkZHJlc3MgaGFzIG5vdCBiZWVuIHNldC4AAAAAC0FkbWluTm90U2V0AAAAAAkAAAAYQ2FsbGVyIGlzIG5vdCB0aGUgYWRtaW4uAAAADFVuYXV0aG9yaXNlZAAAAAoAAAAtS2V5IHByaWNlIGhhcyBub3QgYmVlbiBzZXQgdmlhIHNldF9rZXlfcHJpY2UuAAAAAAAADktleVByaWNlTm90U2V0AAAAAAAL",
        "AAAAAQAAACtSZWFkLW9ubHkgdmlldyByZXR1cm5lZCBieSBgZ2V0X2luc3VyYW5jZWAuAAAAAAAAAAANSW5zdXJhbmNlVmlldwAAAAAAAAgAAAAAAAAAD2NvdmVyYWdlX2Ftb3VudAAAAAALAAAAAAAAAAZleHBpcnkAAAAAAAYAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAIcGFpZF9vdXQAAAABAAAAAAAAAAdwcmVtaXVtAAAAAAsAAAAAAAAADnB1cmNoYXNlX3ByaWNlAAAAAAALAAAAAAAAAA10aHJlc2hvbGRfYnBzAAAAAAAABAAAAAAAAAAGd2FsbGV0AAAAAAAT",
        "AAAAAQAAAC9BIGhvbGRlcidzIGluc3VyYW5jZSBwb2xpY3kgZm9yIGEgc3BlY2lmaWMga2V5LgAAAAAAAAAAD0luc3VyYW5jZVBvbGljeQAAAAAIAAAALENvdmVyYWdlIGFtb3VudCB0aGUgaG9sZGVyIGlzIHByb3RlY3RlZCBmb3IuAAAAD2NvdmVyYWdlX2Ftb3VudAAAAAALAAAAIkxlZGdlciB0aW1lc3RhbXAgYXQgcG9saWN5IGV4cGlyeS4AAAAAAAZleHBpcnkAAAAAAAYAAAAAAAAABmtleV9pZAAAAAAAEwAAAERXaGV0aGVyIGEgcGF5b3V0IGhhcyBhbHJlYWR5IGJlZW4gdHJpZ2dlcmVkIChwcmV2ZW50cyBkb3VibGUtY2xhaW0pLgAAAAhwYWlkX291dAAAAAEAAAAbUHJlbWl1bSBwYWlkIGJ5IHRoZSBob2xkZXIuAAAAAAdwcmVtaXVtAAAAAAsAAABCS2V5IHByaWNlIGF0IHRoZSB0aW1lIG9mIHB1cmNoYXNlOyB1c2VkIHRvIGV2YWx1YXRlIHRoZSB0aHJlc2hvbGQuAAAAAAAOcHVyY2hhc2VfcHJpY2UAAAAAAAsAAACFVGhyZXNob2xkIGV4cHJlc3NlZCBhcyBiYXNpcyBwb2ludHMgb2YgcHVyY2hhc2VfcHJpY2UuClBheW91dCB0cmlnZ2VycyB3aGVuIGN1cnJlbnRfcHJpY2UgPCBwdXJjaGFzZV9wcmljZSAqIHRocmVzaG9sZF9icHMgLyBCUFNfTUFYLgAAAAAAAA10aHJlc2hvbGRfYnBzAAAAAAAABAAAAAAAAAAGd2FsbGV0AAAAAAAT",
        "AAAAAAAAA5lQdXJjaGFzZSBhbiBpbnN1cmFuY2UgcG9saWN5IGZvciBga2V5X2lkYC4KCi0gYGNvdmVyYWdlX2Ftb3VudGA6IHRoZSBtYXhpbXVtIHBheW91dCB0aGUgaG9sZGVyIGlzIGNvdmVyZWQgZm9yICg+IDApLgotIGB0aHJlc2hvbGRfYnBzYDogcGF5b3V0IHRyaWdnZXJzIHdoZW4gY3VycmVudCBwcmljZSBkcm9wcyBiZWxvdwpgcHVyY2hhc2VfcHJpY2UgKiB0aHJlc2hvbGRfYnBzIC8gMTBfMDAwYC4gTXVzdCBiZSBpbiAoMCwgMTBfMDAwKS4KClByZW1pdW0gPSAxJSBvZiBjb3ZlcmFnZV9hbW91bnQgcGVyIDMwLWRheSBwZXJpb2QsIGRlZHVjdGVkIGZyb20gdGhlCmhvbGRlcidzIGFsbG93YW5jZS4gVGhlIHBvbGljeSBleHBpcmVzIGFmdGVyIG9uZSAzMC1kYXkgcGVyaW9kLgoKRW1pdHMgW2BldmVudHM6Okluc3VyYW5jZVB1cmNoYXNlZEV2ZW50YF0uCgojIEF1dGhvcml6YXRpb24KCmB3YWxsZXRgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkludmFsaWRDb3ZlcmFnZUFtb3VudGAgaWYgdGhlIGNvdmVyYWdlIGFtb3VudCBpcyBub3QgcG9zaXRpdmUuCi0gYENvbnRyYWN0RXJyb3I6OkludmFsaWRUaHJlc2hvbGRCcHNgIGlmIHRoZSB0aHJlc2hvbGQgYmFzaXMgcG9pbnRzIGFyZSBvdXRzaWRlIHRoZSBzdXBwb3J0ZWQgcmFuZ2UuCi0gYENvbnRyYWN0RXJyb3I6OktleVByaWNlTm90U2V0YCBpZiBubyBwcmljZSBpcyBzdG9yZWQgZm9yIHRoZSBrZXkuCi0gYENvbnRyYWN0RXJyb3I6Ok92ZXJmbG93YCBpZiBhbiBhcml0aG1ldGljIG9wZXJhdGlvbiBvdmVyZmxvd3Mgb3IgdW5kZXJmbG93cy4KLSBgQ29udHJhY3RFcnJvcjo6UG9saWN5QWxyZWFkeUV4aXN0c2AgaWYgYW4gYWN0aXZlIHBvbGljeSBhbHJlYWR5IGV4aXN0cyBmb3IgdGhpcyBob2xkZXIgYW5kIGtleS4AAAAAAAAScHVyY2hhc2VfaW5zdXJhbmNlAAAAAAAEAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAPY292ZXJhZ2VfYW1vdW50AAAAAAsAAAAAAAAADXRocmVzaG9sZF9icHMAAAAAAAAEAAAAAQAAA+kAAAfQAAAADUluc3VyYW5jZVZpZXcAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAQAAAIpTdGFibGUgcGF5bG9hZCBmb3IgdGhlIGBJbnN1cmFuY2VQdXJjaGFzZWRgIGV2ZW50LgoKVG9waWNzOiBgKElOU1VSQU5DRV9QVVJDSEFTRURfTkFNRSwgd2FsbGV0LCBrZXlfaWQpYApEYXRhOiAgIGBJbnN1cmFuY2VQdXJjaGFzZWRFdmVudGAAAAAAAAAAAAAXSW5zdXJhbmNlUHVyY2hhc2VkRXZlbnQAAAAABgAAAD9Db3ZlcmFnZSBhbW91bnQgbG9ja2VkIGJ5IHRoZSBwb2xpY3kgKGluIGNvbnRyYWN0IHRva2VuIHVuaXRzKS4AAAAAD2NvdmVyYWdlX2Ftb3VudAAAAAALAAAALUxlZGdlciB0aW1lc3RhbXAgYXQgd2hpY2ggdGhlIHBvbGljeSBleHBpcmVzLgAAAAAAAAZleHBpcnkAAAAAAAYAAAAAAAAABmtleV9pZAAAAAAAEwAAABtQcmVtaXVtIHBhaWQgYnkgdGhlIGhvbGRlci4AAAAAB3ByZW1pdW0AAAAACwAAAEJUcmlnZ2VyIHRocmVzaG9sZCBleHByZXNzZWQgaW4gYmFzaXMgcG9pbnRzIG9mIHRoZSBwdXJjaGFzZSBwcmljZS4AAAAAAA10aHJlc2hvbGRfYnBzAAAAAAAABAAAAAAAAAAGd2FsbGV0AAAAAAAT",
        "AAAAAQAAAJNTdGFibGUgcGF5bG9hZCBmb3IgdGhlIGBJbnN1cmFuY2VQYXlvdXRUcmlnZ2VyZWRgIGV2ZW50LgoKVG9waWNzOiBgKElOU1VSQU5DRV9QQVlPVVRfTkFNRSwgd2FsbGV0LCBrZXlfaWQpYApEYXRhOiAgIGBJbnN1cmFuY2VQYXlvdXRUcmlnZ2VyZWRFdmVudGAAAAAAAAAAAB1JbnN1cmFuY2VQYXlvdXRUcmlnZ2VyZWRFdmVudAAAAAAAAAMAAAAAAAAABmtleV9pZAAAAAAAEwAAAC1BY3R1YWwgYW1vdW50IHBhaWQgb3V0ICjiiaQgY292ZXJhZ2VfYW1vdW50KS4AAAAAAAANcGF5b3V0X2Ftb3VudAAAAAAAAAsAAAAAAAAABndhbGxldAAAAAAAEw==" ]),
      options
    )
  }
  public readonly fromJSON = {
    set_admin: this.txFromJSON<null>,
        get_insurance: this.txFromJSON<Option<InsuranceView>>,
        get_key_price: this.txFromJSON<Option<i128>>,
        set_key_price: this.txFromJSON<Result<void>>,
        trigger_payout: this.txFromJSON<Result<i128>>,
        purchase_insurance: this.txFromJSON<Result<InsuranceView>>
  }
}