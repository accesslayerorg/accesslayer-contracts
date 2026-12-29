// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: presale-reservations
// Interface SHA-256: a3d3196f90fc37e6446daf86683f4a573be0050ca1450260e144472009ae10d5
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





export interface SaleConfig {
  available_keys: i128;
  cancellation_fee_bps: u32;
  creator: string;
  deposit_per_key: i128;
  end_ledger: u32;
  key_id: string;
  launch_configured: boolean;
  launch_price: i128;
  max_per_wallet: u32;
  max_reservations: u32;
  /**
 * Total payment-token units currently owed to buyers as refundable deposits.
 * This sum must always remain intact in the contract's payment-token balance.
 * `withdraw_proceeds` is guarded so it cannot touch these funds.
 */
outstanding_deposits: i128;
  proceeds: i128;
  protocol_fee_bps: u32;
  public_open_ledger: u32;
  royalty_bps: u32;
  total_reserved: u32;
}


export interface Reservation {
  deposit: i128;
  quantity: u32;
}


export interface KeysFundedEvent {
  amount: i128;
  /**
 * Escrowed key balance after funding.
 */
available_keys: i128;
}


export interface InitializedEvent {
  key_token: string;
  payment_token: string;
  royalty_recipient: string;
  treasury: string;
}

export const ReservationError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"AlreadyOpen"},
  5: {message:"SaleNotFound"},
  6: {message:"InvalidConfiguration"},
  7: {message:"InvalidAmount"},
  8: {message:"ReservationClosed"},
  9: {message:"ReservationExists"},
  10: {message:"NoReservation"},
  11: {message:"CapacityExceeded"},
  12: {message:"WalletCapExceeded"},
  13: {message:"LaunchNotConfigured"},
  14: {message:"ConversionNotOpen"},
  15: {message:"ConversionWindowClosed"},
  16: {message:"InsufficientKeys"},
  17: {message:"ArithmeticOverflow"},
  18: {message:"UnsupportedToken"}
}


export interface ReservationEvent {
  amount: i128;
  quantity: u32;
}


export interface LaunchConfiguredEvent {
  cancellation_fee_bps: u32;
  launch_price: i128;
  max_per_wallet: u32;
  protocol_fee_bps: u32;
  public_open_ledger: u32;
  royalty_bps: u32;
}


export interface ProceedsWithdrawnEvent {
  amount: i128;
}


export interface ReservationsOpenedEvent {
  deposit_per_key: i128;
  end_ledger: u32;
  max_reservations: u32;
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
   * Construct and simulate a convert transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Converts a reservation during the priority window, crediting the
   * deposit against the launch cost and fees.
   *
   * # Authorization
   *
   * `buyer` must authorize the call.
   *
   * # Errors
   *
   * - `ReservationError::SaleNotFound`
   * - `ReservationError::LaunchNotConfigured`
   * - `ReservationError::ConversionNotOpen`
   * - `ReservationError::ConversionWindowClosed`
   * - `ReservationError::NoReservation`
   * - `ReservationError::InsufficientKeys`
   * - `ReservationError::ArithmeticOverflow`
   * - `ReservationError::NotInitialized`
   * - `ReservationError::UnsupportedToken`
   */
  convert: ({buyer, key_id}: {buyer: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a reserve transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Locks `quantity * deposit_per_key` for `buyer`.
   *
   * # Authorization
   *
   * `buyer` must authorize the call.
   *
   * # Errors
   *
   * - `ReservationError::InvalidAmount`
   * - `ReservationError::SaleNotFound`
   * - `ReservationError::ReservationClosed`
   * - `ReservationError::ReservationExists`
   * - `ReservationError::WalletCapExceeded`
   * - `ReservationError::ArithmeticOverflow`
   * - `ReservationError::CapacityExceeded`
   * - `ReservationError::NotInitialized`
   * - `ReservationError::UnsupportedToken`
   */
  reserve: ({buyer, key_id, quantity}: {buyer: string, key_id: string, quantity: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_sale transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the presale configuration of `key_id`, if any.
   */
  get_sale: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<SaleConfig>>>

  /**
   * Construct and simulate a fund_keys transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Escrows keys that will be delivered on conversion or public purchase.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `ReservationError::SaleNotFound`
   * - `ReservationError::Unauthorized`
   * - `ReservationError::InvalidAmount`
   * - `ReservationError::ArithmeticOverflow`
   * - `ReservationError::NotInitialized`
   * - `ReservationError::UnsupportedToken`
   */
  fund_keys: ({creator, key_id, amount}: {creator: string, key_id: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract with its admin, the payment and key tokens, and the treasury and
   * royalty recipients.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `ReservationError::AlreadyInitialized`
   */
  initialize: ({admin, payment_token, key_token, treasury, royalty_recipient}: {admin: string, payment_token: string, key_token: string, treasury: string, royalty_recipient: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a public_buy transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Public purchases only become available after the priority window.
   *
   * # Authorization
   *
   * `buyer` must authorize the call.
   *
   * # Errors
   *
   * - `ReservationError::InvalidAmount`
   * - `ReservationError::SaleNotFound`
   * - `ReservationError::ConversionNotOpen`
   * - `ReservationError::InsufficientKeys`
   * - `ReservationError::ArithmeticOverflow`
   * - `ReservationError::NotInitialized`
   * - `ReservationError::UnsupportedToken`
   */
  public_buy: ({buyer, key_id, quantity}: {buyer: string, key_id: string, quantity: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_reservation transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the reservation of `buyer` for `key_id`, if any.
   */
  get_reservation: ({buyer, key_id}: {buyer: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<Reservation>>>

  /**
   * Construct and simulate a configure_launch transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets launch pricing, the priority window and fee configuration.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `ReservationError::SaleNotFound`
   * - `ReservationError::Unauthorized`
   * - `ReservationError::InvalidConfiguration`
   * - `ReservationError::NotInitialized`
   */
  configure_launch: ({creator, key_id, launch_price, max_per_wallet, public_open_ledger, cancellation_fee_bps, protocol_fee_bps, royalty_bps}: {creator: string, key_id: string, launch_price: i128, max_per_wallet: u32, public_open_ledger: u32, cancellation_fee_bps: u32, protocol_fee_bps: u32, royalty_bps: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a open_reservations transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Opens the reservation book for `key_id`. The launch parameters are
   * configured separately with [`Self::configure_launch`].
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `ReservationError::InvalidConfiguration`
   * - `ReservationError::AlreadyOpen`
   * - `ReservationError::NotInitialized`
   */
  open_reservations: ({creator, key_id, max_reservations, deposit_per_key, end_ledger}: {creator: string, key_id: string, max_reservations: u32, deposit_per_key: i128, end_ledger: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a withdraw_proceeds transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Creator withdraws sale proceeds held after fees are paid out.
   *
   * # Deposit-solvency guard (INV-DEP-001, INV-DEP-002)
   *
   * `sale.proceeds` only accumulates from completed conversions and public
   * purchases — it never includes buyer deposits.  Even so, this function
   * performs an explicit balance-vs-liability check: if the contract's live
   * payment-token balance minus `outstanding_deposits` is less than
   * `sale.proceeds`, the proceeds value is capped to that safe headroom.
   * This guards against any accounting edge-case where the two counters
   * could diverge (e.g. failed token callbacks, non-standard tokens).
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `ReservationError::SaleNotFound`
   * - `ReservationError::Unauthorized`
   * - `ReservationError::NotInitialized`
   * - `ReservationError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   * - `ReservationError::UnsupportedToken`
   */
  withdraw_proceeds: ({creator, key_id}: {creator: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a cancel_reservation transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Refunds the deposit minus the configured fee before the deadline.
   *
   * # Authorization
   *
   * `buyer` must authorize the call.
   *
   * # Errors
   *
   * - `ReservationError::SaleNotFound`
   * - `ReservationError::ReservationClosed`
   * - `ReservationError::NoReservation`
   * - `ReservationError::ArithmeticOverflow`
   * - `ReservationError::NotInitialized`
   * - `ReservationError::UnsupportedToken`
   */
  cancel_reservation: ({buyer, key_id}: {buyer: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a refund_unconverted transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Refunds unconverted deposits after the priority window closes.
   *
   * # Authorization
   *
   * `buyer` must authorize the call.
   *
   * # Errors
   *
   * - `ReservationError::SaleNotFound`
   * - `ReservationError::ConversionWindowClosed`
   * - `ReservationError::NoReservation`
   * - `ReservationError::NotInitialized`
   * - `ReservationError::UnsupportedToken`
   */
  refund_unconverted: ({buyer, key_id}: {buyer: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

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
      new ContractSpec([ "AAAAAAAAAgpDb252ZXJ0cyBhIHJlc2VydmF0aW9uIGR1cmluZyB0aGUgcHJpb3JpdHkgd2luZG93LCBjcmVkaXRpbmcgdGhlCmRlcG9zaXQgYWdhaW5zdCB0aGUgbGF1bmNoIGNvc3QgYW5kIGZlZXMuCgojIEF1dGhvcml6YXRpb24KCmBidXllcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgUmVzZXJ2YXRpb25FcnJvcjo6U2FsZU5vdEZvdW5kYAotIGBSZXNlcnZhdGlvbkVycm9yOjpMYXVuY2hOb3RDb25maWd1cmVkYAotIGBSZXNlcnZhdGlvbkVycm9yOjpDb252ZXJzaW9uTm90T3BlbmAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6Q29udmVyc2lvbldpbmRvd0Nsb3NlZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6Tm9SZXNlcnZhdGlvbmAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6SW5zdWZmaWNpZW50S2V5c2AKLSBgUmVzZXJ2YXRpb25FcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAotIGBSZXNlcnZhdGlvbkVycm9yOjpOb3RJbml0aWFsaXplZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6VW5zdXBwb3J0ZWRUb2tlbmAAAAAAAAdjb252ZXJ0AAAAAAIAAAAAAAAABWJ1eWVyAAAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+kAAAALAAAH0AAAABBSZXNlcnZhdGlvbkVycm9y",
        "AAAAAAAAAchMb2NrcyBgcXVhbnRpdHkgKiBkZXBvc2l0X3Blcl9rZXlgIGZvciBgYnV5ZXJgLgoKIyBBdXRob3JpemF0aW9uCgpgYnV5ZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFJlc2VydmF0aW9uRXJyb3I6OkludmFsaWRBbW91bnRgCi0gYFJlc2VydmF0aW9uRXJyb3I6OlNhbGVOb3RGb3VuZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6UmVzZXJ2YXRpb25DbG9zZWRgCi0gYFJlc2VydmF0aW9uRXJyb3I6OlJlc2VydmF0aW9uRXhpc3RzYAotIGBSZXNlcnZhdGlvbkVycm9yOjpXYWxsZXRDYXBFeGNlZWRlZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAotIGBSZXNlcnZhdGlvbkVycm9yOjpDYXBhY2l0eUV4Y2VlZGVkYAotIGBSZXNlcnZhdGlvbkVycm9yOjpOb3RJbml0aWFsaXplZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6VW5zdXBwb3J0ZWRUb2tlbmAAAAAHcmVzZXJ2ZQAAAAADAAAAAAAAAAVidXllcgAAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAIcXVhbnRpdHkAAAAEAAAAAQAAA+kAAAALAAAH0AAAABBSZXNlcnZhdGlvbkVycm9y",
        "AAAAAAAAADZSZXR1cm5zIHRoZSBwcmVzYWxlIGNvbmZpZ3VyYXRpb24gb2YgYGtleV9pZGAsIGlmIGFueS4AAAAAAAhnZXRfc2FsZQAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAPoAAAH0AAAAApTYWxlQ29uZmlnAAA=",
        "AAAAAAAAAWRFc2Nyb3dzIGtleXMgdGhhdCB3aWxsIGJlIGRlbGl2ZXJlZCBvbiBjb252ZXJzaW9uIG9yIHB1YmxpYyBwdXJjaGFzZS4KCiMgQXV0aG9yaXphdGlvbgoKYGNyZWF0b3JgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFJlc2VydmF0aW9uRXJyb3I6OlNhbGVOb3RGb3VuZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6VW5hdXRob3JpemVkYAotIGBSZXNlcnZhdGlvbkVycm9yOjpJbnZhbGlkQW1vdW50YAotIGBSZXNlcnZhdGlvbkVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgCi0gYFJlc2VydmF0aW9uRXJyb3I6Ok5vdEluaXRpYWxpemVkYAotIGBSZXNlcnZhdGlvbkVycm9yOjpVbnN1cHBvcnRlZFRva2VuYAAAAAlmdW5kX2tleXMAAAAAAAADAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAQUmVzZXJ2YXRpb25FcnJvcg==",
        "AAAAAAAAANRJbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBpdHMgYWRtaW4sIHRoZSBwYXltZW50IGFuZCBrZXkgdG9rZW5zLCBhbmQgdGhlIHRyZWFzdXJ5IGFuZApyb3lhbHR5IHJlY2lwaWVudHMuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgUmVzZXJ2YXRpb25FcnJvcjo6QWxyZWFkeUluaXRpYWxpemVkYAAAAAppbml0aWFsaXplAAAAAAAFAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAADXBheW1lbnRfdG9rZW4AAAAAAAATAAAAAAAAAAlrZXlfdG9rZW4AAAAAAAATAAAAAAAAAAh0cmVhc3VyeQAAABMAAAAAAAAAEXJveWFsdHlfcmVjaXBpZW50AAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAEFJlc2VydmF0aW9uRXJyb3I=",
        "AAAAAAAAAYpQdWJsaWMgcHVyY2hhc2VzIG9ubHkgYmVjb21lIGF2YWlsYWJsZSBhZnRlciB0aGUgcHJpb3JpdHkgd2luZG93LgoKIyBBdXRob3JpemF0aW9uCgpgYnV5ZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFJlc2VydmF0aW9uRXJyb3I6OkludmFsaWRBbW91bnRgCi0gYFJlc2VydmF0aW9uRXJyb3I6OlNhbGVOb3RGb3VuZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6Q29udmVyc2lvbk5vdE9wZW5gCi0gYFJlc2VydmF0aW9uRXJyb3I6Okluc3VmZmljaWVudEtleXNgCi0gYFJlc2VydmF0aW9uRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgUmVzZXJ2YXRpb25FcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYFJlc2VydmF0aW9uRXJyb3I6OlVuc3VwcG9ydGVkVG9rZW5gAAAAAAAKcHVibGljX2J1eQAAAAAAAwAAAAAAAAAFYnV5ZXIAAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAACHF1YW50aXR5AAAABAAAAAEAAAPpAAAACwAAB9AAAAAQUmVzZXJ2YXRpb25FcnJvcg==",
        "AAAAAQAAAAAAAAAAAAAAClNhbGVDb25maWcAAAAAABAAAAAAAAAADmF2YWlsYWJsZV9rZXlzAAAAAAALAAAAAAAAABRjYW5jZWxsYXRpb25fZmVlX2JwcwAAAAQAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAAAAAAPZGVwb3NpdF9wZXJfa2V5AAAAAAsAAAAAAAAACmVuZF9sZWRnZXIAAAAAAAQAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAARbGF1bmNoX2NvbmZpZ3VyZWQAAAAAAAABAAAAAAAAAAxsYXVuY2hfcHJpY2UAAAALAAAAAAAAAA5tYXhfcGVyX3dhbGxldAAAAAAABAAAAAAAAAAQbWF4X3Jlc2VydmF0aW9ucwAAAAQAAADVVG90YWwgcGF5bWVudC10b2tlbiB1bml0cyBjdXJyZW50bHkgb3dlZCB0byBidXllcnMgYXMgcmVmdW5kYWJsZSBkZXBvc2l0cy4KVGhpcyBzdW0gbXVzdCBhbHdheXMgcmVtYWluIGludGFjdCBpbiB0aGUgY29udHJhY3QncyBwYXltZW50LXRva2VuIGJhbGFuY2UuCmB3aXRoZHJhd19wcm9jZWVkc2AgaXMgZ3VhcmRlZCBzbyBpdCBjYW5ub3QgdG91Y2ggdGhlc2UgZnVuZHMuAAAAAAAAFG91dHN0YW5kaW5nX2RlcG9zaXRzAAAACwAAAAAAAAAIcHJvY2VlZHMAAAALAAAAAAAAABBwcm90b2NvbF9mZWVfYnBzAAAABAAAAAAAAAAScHVibGljX29wZW5fbGVkZ2VyAAAAAAAEAAAAAAAAAAtyb3lhbHR5X2JwcwAAAAAEAAAAAAAAAA50b3RhbF9yZXNlcnZlZAAAAAAABA==",
        "AAAAAQAAAAAAAAAAAAAAC1Jlc2VydmF0aW9uAAAAAAIAAAAAAAAAB2RlcG9zaXQAAAAACwAAAAAAAAAIcXVhbnRpdHkAAAAE",
        "AAAAAAAAADhSZXR1cm5zIHRoZSByZXNlcnZhdGlvbiBvZiBgYnV5ZXJgIGZvciBga2V5X2lkYCwgaWYgYW55LgAAAA9nZXRfcmVzZXJ2YXRpb24AAAAAAgAAAAAAAAAFYnV5ZXIAAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAD6AAAB9AAAAALUmVzZXJ2YXRpb24A",
        "AAAAAAAAARVTZXRzIGxhdW5jaCBwcmljaW5nLCB0aGUgcHJpb3JpdHkgd2luZG93IGFuZCBmZWUgY29uZmlndXJhdGlvbi4KCiMgQXV0aG9yaXphdGlvbgoKYGNyZWF0b3JgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFJlc2VydmF0aW9uRXJyb3I6OlNhbGVOb3RGb3VuZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6VW5hdXRob3JpemVkYAotIGBSZXNlcnZhdGlvbkVycm9yOjpJbnZhbGlkQ29uZmlndXJhdGlvbmAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6Tm90SW5pdGlhbGl6ZWRgAAAAAAAAEGNvbmZpZ3VyZV9sYXVuY2gAAAAIAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAMbGF1bmNoX3ByaWNlAAAACwAAAAAAAAAObWF4X3Blcl93YWxsZXQAAAAAAAQAAAAAAAAAEnB1YmxpY19vcGVuX2xlZGdlcgAAAAAABAAAAAAAAAAUY2FuY2VsbGF0aW9uX2ZlZV9icHMAAAAEAAAAAAAAABBwcm90b2NvbF9mZWVfYnBzAAAABAAAAAAAAAALcm95YWx0eV9icHMAAAAABAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAEFJlc2VydmF0aW9uRXJyb3I=",
        "AAAAAAAAAStPcGVucyB0aGUgcmVzZXJ2YXRpb24gYm9vayBmb3IgYGtleV9pZGAuIFRoZSBsYXVuY2ggcGFyYW1ldGVycyBhcmUKY29uZmlndXJlZCBzZXBhcmF0ZWx5IHdpdGggW2BTZWxmOjpjb25maWd1cmVfbGF1bmNoYF0uCgojIEF1dGhvcml6YXRpb24KCmBjcmVhdG9yYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBSZXNlcnZhdGlvbkVycm9yOjpJbnZhbGlkQ29uZmlndXJhdGlvbmAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6QWxyZWFkeU9wZW5gCi0gYFJlc2VydmF0aW9uRXJyb3I6Ok5vdEluaXRpYWxpemVkYAAAAAARb3Blbl9yZXNlcnZhdGlvbnMAAAAAAAAFAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAQbWF4X3Jlc2VydmF0aW9ucwAAAAQAAAAAAAAAD2RlcG9zaXRfcGVyX2tleQAAAAALAAAAAAAAAAplbmRfbGVkZ2VyAAAAAAAEAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAQUmVzZXJ2YXRpb25FcnJvcg==",
        "AAAAAAAAA4pDcmVhdG9yIHdpdGhkcmF3cyBzYWxlIHByb2NlZWRzIGhlbGQgYWZ0ZXIgZmVlcyBhcmUgcGFpZCBvdXQuCgojIERlcG9zaXQtc29sdmVuY3kgZ3VhcmQgKElOVi1ERVAtMDAxLCBJTlYtREVQLTAwMikKCmBzYWxlLnByb2NlZWRzYCBvbmx5IGFjY3VtdWxhdGVzIGZyb20gY29tcGxldGVkIGNvbnZlcnNpb25zIGFuZCBwdWJsaWMKcHVyY2hhc2VzIOKAlCBpdCBuZXZlciBpbmNsdWRlcyBidXllciBkZXBvc2l0cy4gIEV2ZW4gc28sIHRoaXMgZnVuY3Rpb24KcGVyZm9ybXMgYW4gZXhwbGljaXQgYmFsYW5jZS12cy1saWFiaWxpdHkgY2hlY2s6IGlmIHRoZSBjb250cmFjdCdzIGxpdmUKcGF5bWVudC10b2tlbiBiYWxhbmNlIG1pbnVzIGBvdXRzdGFuZGluZ19kZXBvc2l0c2AgaXMgbGVzcyB0aGFuCmBzYWxlLnByb2NlZWRzYCwgdGhlIHByb2NlZWRzIHZhbHVlIGlzIGNhcHBlZCB0byB0aGF0IHNhZmUgaGVhZHJvb20uClRoaXMgZ3VhcmRzIGFnYWluc3QgYW55IGFjY291bnRpbmcgZWRnZS1jYXNlIHdoZXJlIHRoZSB0d28gY291bnRlcnMKY291bGQgZGl2ZXJnZSAoZS5nLiBmYWlsZWQgdG9rZW4gY2FsbGJhY2tzLCBub24tc3RhbmRhcmQgdG9rZW5zKS4KIyBBdXRob3JpemF0aW9uCgpgY3JlYXRvcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgUmVzZXJ2YXRpb25FcnJvcjo6U2FsZU5vdEZvdW5kYAotIGBSZXNlcnZhdGlvbkVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYFJlc2VydmF0aW9uRXJyb3I6Ok5vdEluaXRpYWxpemVkYAotIGBSZXNlcnZhdGlvbkVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgIGlmIGEgY2hlY2tlZCBhcml0aG1ldGljIG9wZXJhdGlvbiBvdmVyZmxvd3Mgb3IgdW5kZXJmbG93cy4KLSBgUmVzZXJ2YXRpb25FcnJvcjo6VW5zdXBwb3J0ZWRUb2tlbmAAAAAAABF3aXRoZHJhd19wcm9jZWVkcwAAAAAAAAIAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+kAAAALAAAH0AAAABBSZXNlcnZhdGlvbkVycm9y",
        "AAAAAQAAAAAAAAAAAAAAD0tleXNGdW5kZWRFdmVudAAAAAACAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAjRXNjcm93ZWQga2V5IGJhbGFuY2UgYWZ0ZXIgZnVuZGluZy4AAAAADmF2YWlsYWJsZV9rZXlzAAAAAAAL",
        "AAAAAAAAAWNSZWZ1bmRzIHRoZSBkZXBvc2l0IG1pbnVzIHRoZSBjb25maWd1cmVkIGZlZSBiZWZvcmUgdGhlIGRlYWRsaW5lLgoKIyBBdXRob3JpemF0aW9uCgpgYnV5ZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFJlc2VydmF0aW9uRXJyb3I6OlNhbGVOb3RGb3VuZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6UmVzZXJ2YXRpb25DbG9zZWRgCi0gYFJlc2VydmF0aW9uRXJyb3I6Ok5vUmVzZXJ2YXRpb25gCi0gYFJlc2VydmF0aW9uRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgUmVzZXJ2YXRpb25FcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYFJlc2VydmF0aW9uRXJyb3I6OlVuc3VwcG9ydGVkVG9rZW5gAAAAABJjYW5jZWxfcmVzZXJ2YXRpb24AAAAAAAIAAAAAAAAABWJ1eWVyAAAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+kAAAALAAAH0AAAABBSZXNlcnZhdGlvbkVycm9y",
        "AAAAAAAAATxSZWZ1bmRzIHVuY29udmVydGVkIGRlcG9zaXRzIGFmdGVyIHRoZSBwcmlvcml0eSB3aW5kb3cgY2xvc2VzLgoKIyBBdXRob3JpemF0aW9uCgpgYnV5ZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFJlc2VydmF0aW9uRXJyb3I6OlNhbGVOb3RGb3VuZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6Q29udmVyc2lvbldpbmRvd0Nsb3NlZGAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6Tm9SZXNlcnZhdGlvbmAKLSBgUmVzZXJ2YXRpb25FcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYFJlc2VydmF0aW9uRXJyb3I6OlVuc3VwcG9ydGVkVG9rZW5gAAAAEnJlZnVuZF91bmNvbnZlcnRlZAAAAAAAAgAAAAAAAAAFYnV5ZXIAAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAD6QAAAAsAAAfQAAAAEFJlc2VydmF0aW9uRXJyb3I=",
        "AAAAAQAAAAAAAAAAAAAAEEluaXRpYWxpemVkRXZlbnQAAAAEAAAAAAAAAAlrZXlfdG9rZW4AAAAAAAATAAAAAAAAAA1wYXltZW50X3Rva2VuAAAAAAAAEwAAAAAAAAARcm95YWx0eV9yZWNpcGllbnQAAAAAAAATAAAAAAAAAAh0cmVhc3VyeQAAABM=",
        "AAAABAAAAAAAAAAAAAAAEFJlc2VydmF0aW9uRXJyb3IAAAASAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAAAtBbHJlYWR5T3BlbgAAAAAEAAAAAAAAAAxTYWxlTm90Rm91bmQAAAAFAAAAAAAAABRJbnZhbGlkQ29uZmlndXJhdGlvbgAAAAYAAAAAAAAADUludmFsaWRBbW91bnQAAAAAAAAHAAAAAAAAABFSZXNlcnZhdGlvbkNsb3NlZAAAAAAAAAgAAAAAAAAAEVJlc2VydmF0aW9uRXhpc3RzAAAAAAAACQAAAAAAAAANTm9SZXNlcnZhdGlvbgAAAAAAAAoAAAAAAAAAEENhcGFjaXR5RXhjZWVkZWQAAAALAAAAAAAAABFXYWxsZXRDYXBFeGNlZWRlZAAAAAAAAAwAAAAAAAAAE0xhdW5jaE5vdENvbmZpZ3VyZWQAAAAADQAAAAAAAAARQ29udmVyc2lvbk5vdE9wZW4AAAAAAAAOAAAAAAAAABZDb252ZXJzaW9uV2luZG93Q2xvc2VkAAAAAAAPAAAAAAAAABBJbnN1ZmZpY2llbnRLZXlzAAAAEAAAAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAARAAAAAAAAABBVbnN1cHBvcnRlZFRva2VuAAAAEg==",
        "AAAAAQAAAAAAAAAAAAAAEFJlc2VydmF0aW9uRXZlbnQAAAACAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAACHF1YW50aXR5AAAABA==",
        "AAAAAQAAAAAAAAAAAAAAFUxhdW5jaENvbmZpZ3VyZWRFdmVudAAAAAAAAAYAAAAAAAAAFGNhbmNlbGxhdGlvbl9mZWVfYnBzAAAABAAAAAAAAAAMbGF1bmNoX3ByaWNlAAAACwAAAAAAAAAObWF4X3Blcl93YWxsZXQAAAAAAAQAAAAAAAAAEHByb3RvY29sX2ZlZV9icHMAAAAEAAAAAAAAABJwdWJsaWNfb3Blbl9sZWRnZXIAAAAAAAQAAAAAAAAAC3JveWFsdHlfYnBzAAAAAAQ=",
        "AAAAAQAAAAAAAAAAAAAAFlByb2NlZWRzV2l0aGRyYXduRXZlbnQAAAAAAAEAAAAAAAAABmFtb3VudAAAAAAACw==",
        "AAAAAQAAAAAAAAAAAAAAF1Jlc2VydmF0aW9uc09wZW5lZEV2ZW50AAAAAAMAAAAAAAAAD2RlcG9zaXRfcGVyX2tleQAAAAALAAAAAAAAAAplbmRfbGVkZ2VyAAAAAAAEAAAAAAAAABBtYXhfcmVzZXJ2YXRpb25zAAAABA==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    convert: this.txFromJSON<Result<i128>>,
        reserve: this.txFromJSON<Result<i128>>,
        get_sale: this.txFromJSON<Option<SaleConfig>>,
        fund_keys: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>,
        public_buy: this.txFromJSON<Result<i128>>,
        get_reservation: this.txFromJSON<Option<Reservation>>,
        configure_launch: this.txFromJSON<Result<void>>,
        open_reservations: this.txFromJSON<Result<void>>,
        withdraw_proceeds: this.txFromJSON<Result<i128>>,
        cancel_reservation: this.txFromJSON<Result<i128>>,
        refund_unconverted: this.txFromJSON<Result<i128>>
  }
}