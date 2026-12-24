// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: signed-quote-execution
// Interface SHA-256: 38c9f0889fb77371595746d53272bece09545e38b29d17cc61f57679874f2aea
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





export interface PriceQuote {
  /**
 * Last ledger at which the quote may be executed, inclusive.
 */
expiry: u32;
  /**
 * Fee configuration version the quote was priced under (#1390). Execution
 * rejects the quote if the current version differs, so the net amounts
 * settled are always the ones that were validated.
 */
fee_config_version: u32;
  key_id: string;
  nonce: u64;
  /**
 * Quoted price per key, in payment-token units.
 */
price: i128;
  /**
 * Number of keys to settle.
 */
quantity: i128;
  quoter: string;
  /**
 * [`SIDE_BUY`] or [`SIDE_SELL`].
 */
side: u32;
}

export const QuoteError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"InvalidConfiguration"},
  5: {message:"InvalidAmount"},
  6: {message:"InvalidSide"},
  7: {message:"QuoterNotConfigured"},
  8: {message:"QuoterNotApproved"},
  9: {message:"Expired"},
  10: {message:"NonceUsed"},
  11: {message:"NotionalLimitExceeded"},
  12: {message:"PriceDeviationTooHigh"},
  13: {message:"InsufficientInventory"},
  14: {message:"QuoteMismatch"},
  15: {message:"ArithmeticOverflow"},
  /**
   * The fee configuration changed after this quote was signed (#1390).
   */
  16: {message:"StaleFeeConfig"},
  17: {message:"UnsupportedToken"}
}


export interface QuoterProfile {
  approved: boolean;
  max_notional: i128;
  public_key: Buffer;
  window_notional: i128;
  window_start: u32;
}


export interface QuoteInventory {
  keys: i128;
  payment: i128;
}


export interface QuoteExecutedEvent {
  notional: i128;
  price: i128;
  protocol_fee: i128;
  quantity: i128;
  royalty_fee: i128;
  side: u32;
}


export interface QuoterRevokedEvent {
  admin: string;
  max_notional: i128;
  new_approved: boolean;
  old_approved: boolean;
  quoter: string;
}


export interface QuoterApprovedEvent {
  admin: string;
  new_approved: boolean;
  new_max_notional: i128;
  new_public_key: Buffer;
  old_approved: boolean;
  old_max_notional: i128;
  old_public_key: Option<Buffer>;
  quoter: string;
}


export interface QuoterKeyUpdatedEvent {
  admin: string;
  new_public_key: Buffer;
  old_public_key: Option<Buffer>;
  quoter: string;
}


export interface QuoteInventoryUpdatedEvent {
  key_id: string;
  keys_delta: i128;
  new_keys: i128;
  new_payment: i128;
  payment_delta: i128;
  quoter: string;
}


export interface QuoteExecutionInitializedEvent {
  admin: string;
  curve_oracle: string;
  key_token: string;
  max_deviation_bps: u32;
  payment_token: string;
  protocol_fee_bps: u32;
  royalty_bps: u32;
  royalty_recipient: string;
  treasury: string;
  window_ledgers: u32;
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
   * Construct and simulate a set_fees transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Replaces the protocol and royalty fee rates and bumps the fee configuration
   * version (#1390). Quotes signed before the change are rejected at execution.
   * Returns the new version.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `QuoteError::ArithmeticOverflow`
   * - `QuoteError::InvalidConfiguration`
   */
  set_fees: ({admin, protocol_fee_bps, royalty_bps}: {admin: string, protocol_fee_bps: u32, royalty_bps: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract with its admin, tokens, fee recipients, curve oracle, fee and
   * royalty rates, and the quote deviation and validity limits.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `QuoteError::AlreadyInitialized`
   * - `QuoteError::InvalidConfiguration`
   */
  initialize: ({admin, payment_token, key_token, treasury, royalty_recipient, curve_oracle, protocol_fee_bps, royalty_bps, max_deviation_bps, window_ledgers}: {admin: string, payment_token: string, key_token: string, treasury: string, royalty_recipient: string, curve_oracle: string, protocol_fee_bps: u32, royalty_bps: u32, max_deviation_bps: u32, window_ledgers: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a execute_quote transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Settles a signed quote once. Both sides are covered by escrow, so the
   * taker can execute without the quoter sending a second transaction.
   *
   * # Authorization
   *
   * `taker` must authorize the call.
   *
   * # Errors
   *
   * - `QuoteError::InvalidAmount`
   * - `QuoteError::InvalidSide`
   * - `QuoteError::Expired`
   * - `QuoteError::QuoterNotConfigured`
   * - `QuoteError::QuoterNotApproved`
   * - `QuoteError::NonceUsed`
   * - `QuoteError::ArithmeticOverflow`
   * - `QuoteError::NotionalLimitExceeded`
   * - `QuoteError::InsufficientInventory`
   * - `QuoteError::NotInitialized`
   * - `QuoteError::PriceDeviationTooHigh`
   * - `QuoteError::StaleFeeConfig`
   * - `QuoteError::UnsupportedToken`
   */
  execute_quote: ({taker, quote, signature}: {taker: string, quote: PriceQuote, signature: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<QuoteExecutedEvent>>>

  /**
   * Construct and simulate a is_nonce_used transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns `true` once a quote from `quoter` with `nonce` was executed.
   */
  is_nonce_used: ({quoter, nonce}: {quoter: string, nonce: u64}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a quote_payload transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Canonical bytes signed by the quoter. Exposed so off-chain signers and
   * tests can reproduce the payload exactly.
   */
  quote_payload: ({quote}: {quote: PriceQuote}, options?: MethodOptions) => Promise<AssembledTransaction<Buffer>>

  /**
   * Construct and simulate a revoke_quoter transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Revokes `quoter` so its signed quotes are no longer accepted.
   *
   * # Authorization
   *
   * `admin` must authorize the call and must be the stored admin.
   *
   * # Errors
   *
   * - `QuoteError::QuoterNotConfigured`
   * - `QuoteError::Unauthorized`
   * - `QuoteError::NotInitialized`
   */
  revoke_quoter: ({admin, quoter}: {admin: string, quoter: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a approve_quoter transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Approves `quoter` with a per-window notional cap. The public key must
   * already be configured with [`Self::set_quoter_public_key`].
   *
   * # Authorization
   *
   * `admin` must authorize the call and must be the stored admin.
   *
   * # Errors
   *
   * - `QuoteError::InvalidAmount`
   * - `QuoteError::QuoterNotConfigured`
   * - `QuoteError::Unauthorized`
   * - `QuoteError::NotInitialized`
   */
  approve_quoter: ({admin, quoter, max_notional}: {admin: string, quoter: string, max_notional: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a quoter_profile transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the profile of `quoter`, if one is configured.
   */
  quoter_profile: ({quoter}: {quoter: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<QuoterProfile>>>

  /**
   * Construct and simulate a quote_inventory transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the keys and payment `quoter` holds for `key_id`, or zeros when none.
   */
  quote_inventory: ({quoter, key_id}: {quoter: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<QuoteInventory>>

  /**
   * Construct and simulate a fee_config_version transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * The current fee configuration version. Starts at 0 and increases on each
   * `set_fees` call. Quotes must carry this value to execute (#1390).
   */
  fee_config_version: (options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a set_quoter_public_key transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Registers the ed25519 key trusted to sign quotes for `quoter`.
   *
   * # Authorization
   *
   * `admin` must authorize the call and must be the stored admin.
   */
  set_quoter_public_key: ({admin, quoter, public_key}: {admin: string, quoter: string, public_key: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a approve_quoter_with_key transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configures the signing key and approval in one call.
   *
   * # Authorization
   *
   * `admin` must authorize the call and must be the stored admin.
   *
   * # Errors
   *
   * - `QuoteError::InvalidAmount`
   * - `QuoteError::Unauthorized`
   * - `QuoteError::NotInitialized`
   */
  approve_quoter_with_key: ({admin, quoter, public_key, max_notional}: {admin: string, quoter: string, public_key: Buffer, max_notional: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a deposit_quote_inventory transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Escrows keys and payment inventory so either side can execute without
   * requiring the quoter's interactive on-chain authorization.
   *
   * # Errors
   *
   * - `QuoteError::InvalidAmount`
   * - `QuoteError::ArithmeticOverflow`
   * - `QuoteError::NotInitialized`
   * - `QuoteError::UnsupportedToken`
   */
  deposit_quote_inventory: ({quoter, key_id, keys, payment}: {quoter: string, key_id: string, keys: i128, payment: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a withdraw_quote_inventory transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Withdraws `keys` and `payment` from the inventory `quoter` deposited for `key_id`.
   *
   * # Authorization
   *
   * `quoter` must authorize the call.
   *
   * # Errors
   *
   * - `QuoteError::InsufficientInventory`
   * - `QuoteError::NotInitialized`
   * - `QuoteError::UnsupportedToken`
   */
  withdraw_quote_inventory: ({quoter, key_id, keys, payment}: {quoter: string, key_id: string, keys: i128, payment: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAATZSZXBsYWNlcyB0aGUgcHJvdG9jb2wgYW5kIHJveWFsdHkgZmVlIHJhdGVzIGFuZCBidW1wcyB0aGUgZmVlIGNvbmZpZ3VyYXRpb24KdmVyc2lvbiAoIzEzOTApLiBRdW90ZXMgc2lnbmVkIGJlZm9yZSB0aGUgY2hhbmdlIGFyZSByZWplY3RlZCBhdCBleGVjdXRpb24uClJldHVybnMgdGhlIG5ldyB2ZXJzaW9uLgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFF1b3RlRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgUXVvdGVFcnJvcjo6SW52YWxpZENvbmZpZ3VyYXRpb25gAAAAAAAIc2V0X2ZlZXMAAAADAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAAEHByb3RvY29sX2ZlZV9icHMAAAAEAAAAAAAAAAtyb3lhbHR5X2JwcwAAAAAEAAAAAQAAA+kAAAAEAAAH0AAAAApRdW90ZUVycm9yAAA=",
        "AAAAAAAAARhJbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBpdHMgYWRtaW4sIHRva2VucywgZmVlIHJlY2lwaWVudHMsIGN1cnZlIG9yYWNsZSwgZmVlIGFuZApyb3lhbHR5IHJhdGVzLCBhbmQgdGhlIHF1b3RlIGRldmlhdGlvbiBhbmQgdmFsaWRpdHkgbGltaXRzLgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFF1b3RlRXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGAKLSBgUXVvdGVFcnJvcjo6SW52YWxpZENvbmZpZ3VyYXRpb25gAAAACmluaXRpYWxpemUAAAAAAAoAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAANcGF5bWVudF90b2tlbgAAAAAAABMAAAAAAAAACWtleV90b2tlbgAAAAAAABMAAAAAAAAACHRyZWFzdXJ5AAAAEwAAAAAAAAARcm95YWx0eV9yZWNpcGllbnQAAAAAAAATAAAAAAAAAAxjdXJ2ZV9vcmFjbGUAAAATAAAAAAAAABBwcm90b2NvbF9mZWVfYnBzAAAABAAAAAAAAAALcm95YWx0eV9icHMAAAAABAAAAAAAAAARbWF4X2RldmlhdGlvbl9icHMAAAAAAAAEAAAAAAAAAA53aW5kb3dfbGVkZ2VycwAAAAAABAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAClF1b3RlRXJyb3IAAA==",
        "AAAAAQAAAAAAAAAAAAAAClByaWNlUXVvdGUAAAAAAAgAAAA6TGFzdCBsZWRnZXIgYXQgd2hpY2ggdGhlIHF1b3RlIG1heSBiZSBleGVjdXRlZCwgaW5jbHVzaXZlLgAAAAAABmV4cGlyeQAAAAAABAAAAL1GZWUgY29uZmlndXJhdGlvbiB2ZXJzaW9uIHRoZSBxdW90ZSB3YXMgcHJpY2VkIHVuZGVyICgjMTM5MCkuIEV4ZWN1dGlvbgpyZWplY3RzIHRoZSBxdW90ZSBpZiB0aGUgY3VycmVudCB2ZXJzaW9uIGRpZmZlcnMsIHNvIHRoZSBuZXQgYW1vdW50cwpzZXR0bGVkIGFyZSBhbHdheXMgdGhlIG9uZXMgdGhhdCB3ZXJlIHZhbGlkYXRlZC4AAAAAAAASZmVlX2NvbmZpZ192ZXJzaW9uAAAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABW5vbmNlAAAAAAAABgAAAC1RdW90ZWQgcHJpY2UgcGVyIGtleSwgaW4gcGF5bWVudC10b2tlbiB1bml0cy4AAAAAAAAFcHJpY2UAAAAAAAALAAAAGU51bWJlciBvZiBrZXlzIHRvIHNldHRsZS4AAAAAAAAIcXVhbnRpdHkAAAALAAAAAAAAAAZxdW90ZXIAAAAAABMAAAAeW2BTSURFX0JVWWBdIG9yIFtgU0lERV9TRUxMYF0uAAAAAAAEc2lkZQAAAAQ=",
        "AAAABAAAAAAAAAAAAAAAClF1b3RlRXJyb3IAAAAAABEAAAAAAAAAEkFscmVhZHlJbml0aWFsaXplZAAAAAAAAQAAAAAAAAAOTm90SW5pdGlhbGl6ZWQAAAAAAAIAAAAAAAAADFVuYXV0aG9yaXplZAAAAAMAAAAAAAAAFEludmFsaWRDb25maWd1cmF0aW9uAAAABAAAAAAAAAANSW52YWxpZEFtb3VudAAAAAAAAAUAAAAAAAAAC0ludmFsaWRTaWRlAAAAAAYAAAAAAAAAE1F1b3Rlck5vdENvbmZpZ3VyZWQAAAAABwAAAAAAAAARUXVvdGVyTm90QXBwcm92ZWQAAAAAAAAIAAAAAAAAAAdFeHBpcmVkAAAAAAkAAAAAAAAACU5vbmNlVXNlZAAAAAAAAAoAAAAAAAAAFU5vdGlvbmFsTGltaXRFeGNlZWRlZAAAAAAAAAsAAAAAAAAAFVByaWNlRGV2aWF0aW9uVG9vSGlnaAAAAAAAAAwAAAAAAAAAFUluc3VmZmljaWVudEludmVudG9yeQAAAAAAAA0AAAAAAAAADVF1b3RlTWlzbWF0Y2gAAAAAAAAOAAAAAAAAABJBcml0aG1ldGljT3ZlcmZsb3cAAAAAAA8AAABCVGhlIGZlZSBjb25maWd1cmF0aW9uIGNoYW5nZWQgYWZ0ZXIgdGhpcyBxdW90ZSB3YXMgc2lnbmVkICgjMTM5MCkuAAAAAAAOU3RhbGVGZWVDb25maWcAAAAAABAAAAAAAAAAEFVuc3VwcG9ydGVkVG9rZW4AAAAR",
        "AAAAAAAAAmxTZXR0bGVzIGEgc2lnbmVkIHF1b3RlIG9uY2UuIEJvdGggc2lkZXMgYXJlIGNvdmVyZWQgYnkgZXNjcm93LCBzbyB0aGUKdGFrZXIgY2FuIGV4ZWN1dGUgd2l0aG91dCB0aGUgcXVvdGVyIHNlbmRpbmcgYSBzZWNvbmQgdHJhbnNhY3Rpb24uCgojIEF1dGhvcml6YXRpb24KCmB0YWtlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgUXVvdGVFcnJvcjo6SW52YWxpZEFtb3VudGAKLSBgUXVvdGVFcnJvcjo6SW52YWxpZFNpZGVgCi0gYFF1b3RlRXJyb3I6OkV4cGlyZWRgCi0gYFF1b3RlRXJyb3I6OlF1b3Rlck5vdENvbmZpZ3VyZWRgCi0gYFF1b3RlRXJyb3I6OlF1b3Rlck5vdEFwcHJvdmVkYAotIGBRdW90ZUVycm9yOjpOb25jZVVzZWRgCi0gYFF1b3RlRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgUXVvdGVFcnJvcjo6Tm90aW9uYWxMaW1pdEV4Y2VlZGVkYAotIGBRdW90ZUVycm9yOjpJbnN1ZmZpY2llbnRJbnZlbnRvcnlgCi0gYFF1b3RlRXJyb3I6Ok5vdEluaXRpYWxpemVkYAotIGBRdW90ZUVycm9yOjpQcmljZURldmlhdGlvblRvb0hpZ2hgCi0gYFF1b3RlRXJyb3I6OlN0YWxlRmVlQ29uZmlnYAotIGBRdW90ZUVycm9yOjpVbnN1cHBvcnRlZFRva2VuYAAAAA1leGVjdXRlX3F1b3RlAAAAAAAAAwAAAAAAAAAFdGFrZXIAAAAAAAATAAAAAAAAAAVxdW90ZQAAAAAAB9AAAAAKUHJpY2VRdW90ZQAAAAAAAAAAAAlzaWduYXR1cmUAAAAAAAPuAAAAQAAAAAEAAAPpAAAH0AAAABJRdW90ZUV4ZWN1dGVkRXZlbnQAAAAAB9AAAAAKUXVvdGVFcnJvcgAA",
        "AAAAAAAAAERSZXR1cm5zIGB0cnVlYCBvbmNlIGEgcXVvdGUgZnJvbSBgcXVvdGVyYCB3aXRoIGBub25jZWAgd2FzIGV4ZWN1dGVkLgAAAA1pc19ub25jZV91c2VkAAAAAAAAAgAAAAAAAAAGcXVvdGVyAAAAAAATAAAAAAAAAAVub25jZQAAAAAAAAYAAAABAAAAAQ==",
        "AAAAAAAAAG9DYW5vbmljYWwgYnl0ZXMgc2lnbmVkIGJ5IHRoZSBxdW90ZXIuIEV4cG9zZWQgc28gb2ZmLWNoYWluIHNpZ25lcnMgYW5kCnRlc3RzIGNhbiByZXByb2R1Y2UgdGhlIHBheWxvYWQgZXhhY3RseS4AAAAADXF1b3RlX3BheWxvYWQAAAAAAAABAAAAAAAAAAVxdW90ZQAAAAAAB9AAAAAKUHJpY2VRdW90ZQAAAAAAAQAAAA4=",
        "AAAAAAAAAPhSZXZva2VzIGBxdW90ZXJgIHNvIGl0cyBzaWduZWQgcXVvdGVzIGFyZSBubyBsb25nZXIgYWNjZXB0ZWQuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG11c3QgYmUgdGhlIHN0b3JlZCBhZG1pbi4KCiMgRXJyb3JzCgotIGBRdW90ZUVycm9yOjpRdW90ZXJOb3RDb25maWd1cmVkYAotIGBRdW90ZUVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYFF1b3RlRXJyb3I6Ok5vdEluaXRpYWxpemVkYAAAAA1yZXZva2VfcXVvdGVyAAAAAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAZxdW90ZXIAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAApRdW90ZUVycm9yAAA=",
        "AAAAAAAAAVpBcHByb3ZlcyBgcXVvdGVyYCB3aXRoIGEgcGVyLXdpbmRvdyBub3Rpb25hbCBjYXAuIFRoZSBwdWJsaWMga2V5IG11c3QKYWxyZWFkeSBiZSBjb25maWd1cmVkIHdpdGggW2BTZWxmOjpzZXRfcXVvdGVyX3B1YmxpY19rZXlgXS4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbCBhbmQgbXVzdCBiZSB0aGUgc3RvcmVkIGFkbWluLgoKIyBFcnJvcnMKCi0gYFF1b3RlRXJyb3I6OkludmFsaWRBbW91bnRgCi0gYFF1b3RlRXJyb3I6OlF1b3Rlck5vdENvbmZpZ3VyZWRgCi0gYFF1b3RlRXJyb3I6OlVuYXV0aG9yaXplZGAKLSBgUXVvdGVFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgAAAAAAAOYXBwcm92ZV9xdW90ZXIAAAAAAAMAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGcXVvdGVyAAAAAAATAAAAAAAAAAxtYXhfbm90aW9uYWwAAAALAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAKUXVvdGVFcnJvcgAA",
        "AAAAAAAAADZSZXR1cm5zIHRoZSBwcm9maWxlIG9mIGBxdW90ZXJgLCBpZiBvbmUgaXMgY29uZmlndXJlZC4AAAAAAA5xdW90ZXJfcHJvZmlsZQAAAAAAAQAAAAAAAAAGcXVvdGVyAAAAAAATAAAAAQAAA+gAAAfQAAAADVF1b3RlclByb2ZpbGUAAAA=",
        "AAAAAAAAAE1SZXR1cm5zIHRoZSBrZXlzIGFuZCBwYXltZW50IGBxdW90ZXJgIGhvbGRzIGZvciBga2V5X2lkYCwgb3IgemVyb3Mgd2hlbiBub25lLgAAAAAAAA9xdW90ZV9pbnZlbnRvcnkAAAAAAgAAAAAAAAAGcXVvdGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAH0AAAAA5RdW90ZUludmVudG9yeQAA",
        "AAAAAQAAAAAAAAAAAAAADVF1b3RlclByb2ZpbGUAAAAAAAAFAAAAAAAAAAhhcHByb3ZlZAAAAAEAAAAAAAAADG1heF9ub3Rpb25hbAAAAAsAAAAAAAAACnB1YmxpY19rZXkAAAAAA+4AAAAgAAAAAAAAAA93aW5kb3dfbm90aW9uYWwAAAAACwAAAAAAAAAMd2luZG93X3N0YXJ0AAAABA==",
        "AAAAAQAAAAAAAAAAAAAADlF1b3RlSW52ZW50b3J5AAAAAAACAAAAAAAAAARrZXlzAAAACwAAAAAAAAAHcGF5bWVudAAAAAAL",
        "AAAAAAAAAIpUaGUgY3VycmVudCBmZWUgY29uZmlndXJhdGlvbiB2ZXJzaW9uLiBTdGFydHMgYXQgMCBhbmQgaW5jcmVhc2VzIG9uIGVhY2gKYHNldF9mZWVzYCBjYWxsLiBRdW90ZXMgbXVzdCBjYXJyeSB0aGlzIHZhbHVlIHRvIGV4ZWN1dGUgKCMxMzkwKS4AAAAAABJmZWVfY29uZmlnX3ZlcnNpb24AAAAAAAAAAAABAAAABA==",
        "AAAAAQAAAAAAAAAAAAAAElF1b3RlRXhlY3V0ZWRFdmVudAAAAAAABgAAAAAAAAAIbm90aW9uYWwAAAALAAAAAAAAAAVwcmljZQAAAAAAAAsAAAAAAAAADHByb3RvY29sX2ZlZQAAAAsAAAAAAAAACHF1YW50aXR5AAAACwAAAAAAAAALcm95YWx0eV9mZWUAAAAACwAAAAAAAAAEc2lkZQAAAAQ=",
        "AAAAAQAAAAAAAAAAAAAAElF1b3RlclJldm9rZWRFdmVudAAAAAAABQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAxtYXhfbm90aW9uYWwAAAALAAAAAAAAAAxuZXdfYXBwcm92ZWQAAAABAAAAAAAAAAxvbGRfYXBwcm92ZWQAAAABAAAAAAAAAAZxdW90ZXIAAAAAABM=",
        "AAAAAAAAAI5SZWdpc3RlcnMgdGhlIGVkMjU1MTkga2V5IHRydXN0ZWQgdG8gc2lnbiBxdW90ZXMgZm9yIGBxdW90ZXJgLgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsIGFuZCBtdXN0IGJlIHRoZSBzdG9yZWQgYWRtaW4uAAAAAAAVc2V0X3F1b3Rlcl9wdWJsaWNfa2V5AAAAAAAAAwAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAZxdW90ZXIAAAAAABMAAAAAAAAACnB1YmxpY19rZXkAAAAAA+4AAAAgAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAKUXVvdGVFcnJvcgAA",
        "AAAAAQAAAAAAAAAAAAAAE1F1b3RlckFwcHJvdmVkRXZlbnQAAAAACAAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAxuZXdfYXBwcm92ZWQAAAABAAAAAAAAABBuZXdfbWF4X25vdGlvbmFsAAAACwAAAAAAAAAObmV3X3B1YmxpY19rZXkAAAAAA+4AAAAgAAAAAAAAAAxvbGRfYXBwcm92ZWQAAAABAAAAAAAAABBvbGRfbWF4X25vdGlvbmFsAAAACwAAAAAAAAAOb2xkX3B1YmxpY19rZXkAAAAAA+gAAAPuAAAAIAAAAAAAAAAGcXVvdGVyAAAAAAAT",
        "AAAAAAAAAOlDb25maWd1cmVzIHRoZSBzaWduaW5nIGtleSBhbmQgYXBwcm92YWwgaW4gb25lIGNhbGwuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG11c3QgYmUgdGhlIHN0b3JlZCBhZG1pbi4KCiMgRXJyb3JzCgotIGBRdW90ZUVycm9yOjpJbnZhbGlkQW1vdW50YAotIGBRdW90ZUVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYFF1b3RlRXJyb3I6Ok5vdEluaXRpYWxpemVkYAAAAAAAABdhcHByb3ZlX3F1b3Rlcl93aXRoX2tleQAAAAAEAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABnF1b3RlcgAAAAAAEwAAAAAAAAAKcHVibGljX2tleQAAAAAD7gAAACAAAAAAAAAADG1heF9ub3Rpb25hbAAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAAApRdW90ZUVycm9yAAA=",
        "AAAAAAAAAQxFc2Nyb3dzIGtleXMgYW5kIHBheW1lbnQgaW52ZW50b3J5IHNvIGVpdGhlciBzaWRlIGNhbiBleGVjdXRlIHdpdGhvdXQKcmVxdWlyaW5nIHRoZSBxdW90ZXIncyBpbnRlcmFjdGl2ZSBvbi1jaGFpbiBhdXRob3JpemF0aW9uLgoKIyBFcnJvcnMKCi0gYFF1b3RlRXJyb3I6OkludmFsaWRBbW91bnRgCi0gYFF1b3RlRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgUXVvdGVFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYFF1b3RlRXJyb3I6OlVuc3VwcG9ydGVkVG9rZW5gAAAAF2RlcG9zaXRfcXVvdGVfaW52ZW50b3J5AAAAAAQAAAAAAAAABnF1b3RlcgAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAARrZXlzAAAACwAAAAAAAAAHcGF5bWVudAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAKUXVvdGVFcnJvcgAA",
        "AAAAAQAAAAAAAAAAAAAAFVF1b3RlcktleVVwZGF0ZWRFdmVudAAAAAAAAAQAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAObmV3X3B1YmxpY19rZXkAAAAAA+4AAAAgAAAAAAAAAA5vbGRfcHVibGljX2tleQAAAAAD6AAAA+4AAAAgAAAAAAAAAAZxdW90ZXIAAAAAABM=",
        "AAAAAAAAAPdXaXRoZHJhd3MgYGtleXNgIGFuZCBgcGF5bWVudGAgZnJvbSB0aGUgaW52ZW50b3J5IGBxdW90ZXJgIGRlcG9zaXRlZCBmb3IgYGtleV9pZGAuCgojIEF1dGhvcml6YXRpb24KCmBxdW90ZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFF1b3RlRXJyb3I6Okluc3VmZmljaWVudEludmVudG9yeWAKLSBgUXVvdGVFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYFF1b3RlRXJyb3I6OlVuc3VwcG9ydGVkVG9rZW5gAAAAABh3aXRoZHJhd19xdW90ZV9pbnZlbnRvcnkAAAAEAAAAAAAAAAZxdW90ZXIAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAEa2V5cwAAAAsAAAAAAAAAB3BheW1lbnQAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAClF1b3RlRXJyb3IAAA==",
        "AAAAAQAAAAAAAAAAAAAAGlF1b3RlSW52ZW50b3J5VXBkYXRlZEV2ZW50AAAAAAAGAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAACmtleXNfZGVsdGEAAAAAAAsAAAAAAAAACG5ld19rZXlzAAAACwAAAAAAAAALbmV3X3BheW1lbnQAAAAACwAAAAAAAAANcGF5bWVudF9kZWx0YQAAAAAAAAsAAAAAAAAABnF1b3RlcgAAAAAAEw==",
        "AAAAAQAAAAAAAAAAAAAAHlF1b3RlRXhlY3V0aW9uSW5pdGlhbGl6ZWRFdmVudAAAAAAACgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAxjdXJ2ZV9vcmFjbGUAAAATAAAAAAAAAAlrZXlfdG9rZW4AAAAAAAATAAAAAAAAABFtYXhfZGV2aWF0aW9uX2JwcwAAAAAAAAQAAAAAAAAADXBheW1lbnRfdG9rZW4AAAAAAAATAAAAAAAAABBwcm90b2NvbF9mZWVfYnBzAAAABAAAAAAAAAALcm95YWx0eV9icHMAAAAABAAAAAAAAAARcm95YWx0eV9yZWNpcGllbnQAAAAAAAATAAAAAAAAAAh0cmVhc3VyeQAAABMAAAAAAAAADndpbmRvd19sZWRnZXJzAAAAAAAE",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    set_fees: this.txFromJSON<Result<u32>>,
        initialize: this.txFromJSON<Result<void>>,
        execute_quote: this.txFromJSON<Result<QuoteExecutedEvent>>,
        is_nonce_used: this.txFromJSON<boolean>,
        quote_payload: this.txFromJSON<Buffer>,
        revoke_quoter: this.txFromJSON<Result<void>>,
        approve_quoter: this.txFromJSON<Result<void>>,
        quoter_profile: this.txFromJSON<Option<QuoterProfile>>,
        quote_inventory: this.txFromJSON<QuoteInventory>,
        fee_config_version: this.txFromJSON<u32>,
        set_quoter_public_key: this.txFromJSON<Result<void>>,
        approve_quoter_with_key: this.txFromJSON<Result<void>>,
        deposit_quote_inventory: this.txFromJSON<Result<void>>,
        withdraw_quote_inventory: this.txFromJSON<Result<void>>
  }
}