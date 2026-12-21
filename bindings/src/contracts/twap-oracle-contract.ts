// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: twap-oracle-contract
// Interface SHA-256: baad1d747b1470a563608261499f566420e868c39f3f6c90623cf7add9257fdf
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
 * Configuration parameters for TWAP calculation and storage retention.
 */
export interface TwapConfig {
  /**
 * Maximum time window in seconds beyond which old observations are pruned.
 */
max_window_seconds: u64;
  /**
 * Minimum observation count required before TWAP is considered valid.
 */
min_observations: u32;
  /**
 * Minimum window in seconds accepted by `get_twap`.
 * Requests below this are rejected with `UnsupportedWindow`.
 */
min_window_seconds: u64;
}


/**
 * A single price-time observation recorded during bonding curve swap execution.
 */
export interface TwapObservation {
  /**
 * Cumulative product of price * elapsed_time up to this observation.
 */
cumulative_price_time: i128;
  /**
 * Spot price observed at this timestamp.
 */
price: i128;
  /**
 * Ledger timestamp when the observation was recorded.
 */
timestamp: u64;
}

/**
 * Errors returned by the TWAP oracle contract.
 */
export const TwapOracleError = {
  /**
   * Returned when minimum observation count threshold is not met or window is invalid.
   */
  1: {message:"TWAPInvalid"},
  /**
   * Swap price must be strictly positive.
   */
  2: {message:"NotPositiveAmount"},
  /**
   * Requested window is outside the supported range or zero.
   */
  3: {message:"UnsupportedWindow"},
  /**
   * Caller is not authorized to perform this operation.
   */
  4: {message:"Unauthorized"},
  /**
   * Numerical calculation resulted in an arithmetic overflow.
   */
  5: {message:"ArithmeticOverflow"},
  /**
   * Smart contract is already initialized with an admin.
   */
  6: {message:"AlreadyInitialized"}
}


/**
 * Event payload emitted on each swap recording an updated cumulative price-time value.
 */
export interface TwapUpdatedEvent {
  cumulative_price_time: i128;
  key_id: string;
  price: i128;
  timestamp: u64;
}


/**
 * Event payload emitted when the TWAP oracle protocol admin changes.
 */
export interface TwapAdminUpdatedEvent {
  caller: string;
  new_admin: string;
  old_admin: Option<string>;
}


/**
 * Event payload emitted when a creator key's TWAP config changes.
 */
export interface TwapConfigUpdatedEvent {
  admin: string;
  key_id: string;
  new_config: TwapConfig;
  old_config: TwapConfig;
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
   * Construct and simulate a update transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Compatibility alias for `record_swap`.
   */
  update: ({key_id, price}: {key_id: string, price: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_twap transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns TWAP for the requested window in seconds (e.g. 1h = 3600, 4h = 14400, 24h = 86400).
   *
   * # Validation (INV-TWP-001)
   * - `window_seconds == 0` → `TWAPInvalid` (unchanged behaviour).
   * - `window_seconds < config.min_window_seconds` → `UnsupportedWindow`.
   * - `window_seconds > config.max_window_seconds` → `UnsupportedWindow`.
   *
   * # Coverage check (INV-TWP-002)
   * The oldest retained observation must pre-date `now − window_seconds`.
   * If the available history does not span the full window, `TWAPInvalid`
   * is returned so callers receive an explicit error instead of a silently
   * under-sampled estimate.
   *
   * # Minimum observation count
   * At least `config.min_observations` distinct observations must exist
   * before the TWAP is considered valid.
   *
   * # Errors
   *
   * - `TwapOracleError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   */
  get_twap: ({key_id, window_seconds}: {key_id: string, window_seconds: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the protocol admin address if set.
   */
  get_admin: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a set_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Updates the protocol admin address. Requires authorization from the current admin.
   *
   * # Authorization
   *
   * `current_admin` must authorize the call.
   *
   * # Errors
   *
   * - `TwapOracleError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
   */
  set_admin: ({current_admin, new_admin}: {current_admin: string, new_admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_config transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the active TWAP configuration for a creator key (or default if not customized).
   */
  get_config: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<TwapConfig>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the TWAP oracle contract with a protocol admin address.
   *
   * # Errors
   *
   * - `TwapOracleError::AlreadyInitialized` if the contract has already been initialized.
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_config transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configures the minimum observation count guard and window bounds for a creator key.
   *
   * # Parameters
   * - `min_observations`: must be ≥ 1.
   * - `min_window_seconds`: must be > 0 and ≤ `max_window_seconds`.
   * - `max_window_seconds`: must be > 0.
   *
   * Requires authorization from the protocol admin.
   *
   * # Errors
   *
   * - `TwapOracleError::TWAPInvalid` if the operation's required precondition is not satisfied.
   * - `TwapOracleError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
   */
  set_config: ({admin, key_id, min_observations, max_window_seconds}: {admin: string, key_id: string, min_observations: u32, max_window_seconds: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_twap_1h transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the 1-hour TWAP (3,600 seconds).
   */
  get_twap_1h: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_twap_4h transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the 4-hour TWAP (14,400 seconds).
   */
  get_twap_4h: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a record_swap transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records price and accumulates `price * elapsed_time` on each bonding curve swap execution.
   *
   * - Accumulates cumulative price-time using time elapsed since the previous swap.
   * - Protects against same-block wash trades by updating spot price without spurious time inflation.
   * - Prunes observations strictly older than the maximum window boundary (e.g. 24h) to control ledger growth.
   * - Emits `TWAPUpdated` event carrying updated cumulative values.
   *
   * # Errors
   *
   * - `TwapOracleError::NotPositiveAmount` if the amount does not satisfy the operation's positivity requirement.
   */
  record_swap: ({key_id, price}: {key_id: string, price: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_twap_24h transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the 24-hour TWAP (86,400 seconds).
   */
  get_twap_24h: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a record_trade transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Compatibility alias for `record_swap`.
   */
  record_trade: ({key_id, price}: {key_id: string, price: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a set_config_full transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Full configuration update that also sets the minimum acceptable window.
   *
   * - `min_observations` ≥ 1.
   * - `0 < min_window_seconds ≤ max_window_seconds`.
   *
   * Requests to `get_twap` with `window_seconds < min_window_seconds` are
   * rejected with `UnsupportedWindow` (INV-TWP-001).
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `TwapOracleError::TWAPInvalid` if the operation's required precondition is not satisfied.
   * - `TwapOracleError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
   */
  set_config_full: ({admin, key_id, min_observations, min_window_seconds, max_window_seconds}: {admin: string, key_id: string, min_observations: u32, min_window_seconds: u64, max_window_seconds: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_latest_price transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the latest recorded spot price for a creator key.
   *
   * # Errors
   *
   * - `TwapOracleError::TWAPInvalid` if the operation's required precondition is not satisfied.
   */
  get_latest_price: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_observations transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns all stored observations for a creator key.
   */
  get_observations: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Array<TwapObservation>>>

  /**
   * Construct and simulate a get_observation_count transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the number of stored observations for a creator key.
   */
  get_observation_count: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a get_cumulative_price_time transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the current cumulative price-time for a creator key at the current ledger timestamp.
   *
   * # Errors
   *
   * - `TwapOracleError::TWAPInvalid` if the operation's required precondition is not satisfied.
   */
  get_cumulative_price_time: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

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
      new ContractSpec([ "AAAAAAAAACZDb21wYXRpYmlsaXR5IGFsaWFzIGZvciBgcmVjb3JkX3N3YXBgLgAAAAAABnVwZGF0ZQAAAAAAAgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAVwcmljZQAAAAAAAAsAAAABAAAD6QAAAAsAAAfQAAAAD1R3YXBPcmFjbGVFcnJvcgA=",
        "AAAAAAAAA0lSZXR1cm5zIFRXQVAgZm9yIHRoZSByZXF1ZXN0ZWQgd2luZG93IGluIHNlY29uZHMgKGUuZy4gMWggPSAzNjAwLCA0aCA9IDE0NDAwLCAyNGggPSA4NjQwMCkuCgojIFZhbGlkYXRpb24gKElOVi1UV1AtMDAxKQotIGB3aW5kb3dfc2Vjb25kcyA9PSAwYCDihpIgYFRXQVBJbnZhbGlkYCAodW5jaGFuZ2VkIGJlaGF2aW91cikuCi0gYHdpbmRvd19zZWNvbmRzIDwgY29uZmlnLm1pbl93aW5kb3dfc2Vjb25kc2Ag4oaSIGBVbnN1cHBvcnRlZFdpbmRvd2AuCi0gYHdpbmRvd19zZWNvbmRzID4gY29uZmlnLm1heF93aW5kb3dfc2Vjb25kc2Ag4oaSIGBVbnN1cHBvcnRlZFdpbmRvd2AuCgojIENvdmVyYWdlIGNoZWNrIChJTlYtVFdQLTAwMikKVGhlIG9sZGVzdCByZXRhaW5lZCBvYnNlcnZhdGlvbiBtdXN0IHByZS1kYXRlIGBub3cg4oiSIHdpbmRvd19zZWNvbmRzYC4KSWYgdGhlIGF2YWlsYWJsZSBoaXN0b3J5IGRvZXMgbm90IHNwYW4gdGhlIGZ1bGwgd2luZG93LCBgVFdBUEludmFsaWRgCmlzIHJldHVybmVkIHNvIGNhbGxlcnMgcmVjZWl2ZSBhbiBleHBsaWNpdCBlcnJvciBpbnN0ZWFkIG9mIGEgc2lsZW50bHkKdW5kZXItc2FtcGxlZCBlc3RpbWF0ZS4KCiMgTWluaW11bSBvYnNlcnZhdGlvbiBjb3VudApBdCBsZWFzdCBgY29uZmlnLm1pbl9vYnNlcnZhdGlvbnNgIGRpc3RpbmN0IG9ic2VydmF0aW9ucyBtdXN0IGV4aXN0CmJlZm9yZSB0aGUgVFdBUCBpcyBjb25zaWRlcmVkIHZhbGlkLgoKIyBFcnJvcnMKCi0gYFR3YXBPcmFjbGVFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YCBpZiBhIGNoZWNrZWQgYXJpdGhtZXRpYyBvcGVyYXRpb24gb3ZlcmZsb3dzIG9yIHVuZGVyZmxvd3MuAAAAAAAACGdldF90d2FwAAAAAgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAA53aW5kb3dfc2Vjb25kcwAAAAAABgAAAAEAAAPpAAAACwAAB9AAAAAPVHdhcE9yYWNsZUVycm9yAA==",
        "AAAAAAAAACpSZXR1cm5zIHRoZSBwcm90b2NvbCBhZG1pbiBhZGRyZXNzIGlmIHNldC4AAAAAAAlnZXRfYWRtaW4AAAAAAAAAAAAAAQAAA+gAAAAT",
        "AAAAAAAAAQxVcGRhdGVzIHRoZSBwcm90b2NvbCBhZG1pbiBhZGRyZXNzLiBSZXF1aXJlcyBhdXRob3JpemF0aW9uIGZyb20gdGhlIGN1cnJlbnQgYWRtaW4uCgojIEF1dGhvcml6YXRpb24KCmBjdXJyZW50X2FkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBUd2FwT3JhY2xlRXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIGNhbGxlciBvciBzdXBwbGllZCBhZGRyZXNzIGRvZXMgbm90IG1lZXQgdGhlIHJlcXVpcmVkIGF1dGhvcml6YXRpb24gY2hlY2suAAAACXNldF9hZG1pbgAAAAAAAAIAAAAAAAAADWN1cnJlbnRfYWRtaW4AAAAAAAATAAAAAAAAAAluZXdfYWRtaW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAPVHdhcE9yYWNsZUVycm9yAA==",
        "AAAAAAAAAFdSZXR1cm5zIHRoZSBhY3RpdmUgVFdBUCBjb25maWd1cmF0aW9uIGZvciBhIGNyZWF0b3Iga2V5IChvciBkZWZhdWx0IGlmIG5vdCBjdXN0b21pemVkKS4AAAAACmdldF9jb25maWcAAAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAfQAAAAClR3YXBDb25maWcAAA==",
        "AAAAAAAAAKRJbml0aWFsaXplcyB0aGUgVFdBUCBvcmFjbGUgY29udHJhY3Qgd2l0aCBhIHByb3RvY29sIGFkbWluIGFkZHJlc3MuCgojIEVycm9ycwoKLSBgVHdhcE9yYWNsZUVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgIGlmIHRoZSBjb250cmFjdCBoYXMgYWxyZWFkeSBiZWVuIGluaXRpYWxpemVkLgAAAAppbml0aWFsaXplAAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA9Ud2FwT3JhY2xlRXJyb3IA",
        "AAAAAAAAAflDb25maWd1cmVzIHRoZSBtaW5pbXVtIG9ic2VydmF0aW9uIGNvdW50IGd1YXJkIGFuZCB3aW5kb3cgYm91bmRzIGZvciBhIGNyZWF0b3Iga2V5LgoKIyBQYXJhbWV0ZXJzCi0gYG1pbl9vYnNlcnZhdGlvbnNgOiBtdXN0IGJlIOKJpSAxLgotIGBtaW5fd2luZG93X3NlY29uZHNgOiBtdXN0IGJlID4gMCBhbmQg4omkIGBtYXhfd2luZG93X3NlY29uZHNgLgotIGBtYXhfd2luZG93X3NlY29uZHNgOiBtdXN0IGJlID4gMC4KClJlcXVpcmVzIGF1dGhvcml6YXRpb24gZnJvbSB0aGUgcHJvdG9jb2wgYWRtaW4uCgojIEVycm9ycwoKLSBgVHdhcE9yYWNsZUVycm9yOjpUV0FQSW52YWxpZGAgaWYgdGhlIG9wZXJhdGlvbidzIHJlcXVpcmVkIHByZWNvbmRpdGlvbiBpcyBub3Qgc2F0aXNmaWVkLgotIGBUd2FwT3JhY2xlRXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIGNhbGxlciBvciBzdXBwbGllZCBhZGRyZXNzIGRvZXMgbm90IG1lZXQgdGhlIHJlcXVpcmVkIGF1dGhvcml6YXRpb24gY2hlY2suAAAAAAAACnNldF9jb25maWcAAAAAAAQAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAABBtaW5fb2JzZXJ2YXRpb25zAAAABAAAAAAAAAASbWF4X3dpbmRvd19zZWNvbmRzAAAAAAAGAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAPVHdhcE9yYWNsZUVycm9yAA==",
        "AAAAAAAAAChSZXR1cm5zIHRoZSAxLWhvdXIgVFdBUCAoMyw2MDAgc2Vjb25kcykuAAAAC2dldF90d2FwXzFoAAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAAPVHdhcE9yYWNsZUVycm9yAA==",
        "AAAAAAAAAClSZXR1cm5zIHRoZSA0LWhvdXIgVFdBUCAoMTQsNDAwIHNlY29uZHMpLgAAAAAAAAtnZXRfdHdhcF80aAAAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAD6QAAAAsAAAfQAAAAD1R3YXBPcmFjbGVFcnJvcgA=",
        "AAAAAAAAAjFSZWNvcmRzIHByaWNlIGFuZCBhY2N1bXVsYXRlcyBgcHJpY2UgKiBlbGFwc2VkX3RpbWVgIG9uIGVhY2ggYm9uZGluZyBjdXJ2ZSBzd2FwIGV4ZWN1dGlvbi4KCi0gQWNjdW11bGF0ZXMgY3VtdWxhdGl2ZSBwcmljZS10aW1lIHVzaW5nIHRpbWUgZWxhcHNlZCBzaW5jZSB0aGUgcHJldmlvdXMgc3dhcC4KLSBQcm90ZWN0cyBhZ2FpbnN0IHNhbWUtYmxvY2sgd2FzaCB0cmFkZXMgYnkgdXBkYXRpbmcgc3BvdCBwcmljZSB3aXRob3V0IHNwdXJpb3VzIHRpbWUgaW5mbGF0aW9uLgotIFBydW5lcyBvYnNlcnZhdGlvbnMgc3RyaWN0bHkgb2xkZXIgdGhhbiB0aGUgbWF4aW11bSB3aW5kb3cgYm91bmRhcnkgKGUuZy4gMjRoKSB0byBjb250cm9sIGxlZGdlciBncm93dGguCi0gRW1pdHMgYFRXQVBVcGRhdGVkYCBldmVudCBjYXJyeWluZyB1cGRhdGVkIGN1bXVsYXRpdmUgdmFsdWVzLgoKIyBFcnJvcnMKCi0gYFR3YXBPcmFjbGVFcnJvcjo6Tm90UG9zaXRpdmVBbW91bnRgIGlmIHRoZSBhbW91bnQgZG9lcyBub3Qgc2F0aXNmeSB0aGUgb3BlcmF0aW9uJ3MgcG9zaXRpdml0eSByZXF1aXJlbWVudC4AAAAAAAALcmVjb3JkX3N3YXAAAAAAAgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAVwcmljZQAAAAAAAAsAAAABAAAD6QAAAAsAAAfQAAAAD1R3YXBPcmFjbGVFcnJvcgA=",
        "AAAAAAAAACpSZXR1cm5zIHRoZSAyNC1ob3VyIFRXQVAgKDg2LDQwMCBzZWNvbmRzKS4AAAAAAAxnZXRfdHdhcF8yNGgAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAD6QAAAAsAAAfQAAAAD1R3YXBPcmFjbGVFcnJvcgA=",
        "AAAAAAAAACZDb21wYXRpYmlsaXR5IGFsaWFzIGZvciBgcmVjb3JkX3N3YXBgLgAAAAAADHJlY29yZF90cmFkZQAAAAIAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAFcHJpY2UAAAAAAAALAAAAAQAAA+kAAAALAAAH0AAAAA9Ud2FwT3JhY2xlRXJyb3IA",
        "AAAAAQAAAERDb25maWd1cmF0aW9uIHBhcmFtZXRlcnMgZm9yIFRXQVAgY2FsY3VsYXRpb24gYW5kIHN0b3JhZ2UgcmV0ZW50aW9uLgAAAAAAAAAKVHdhcENvbmZpZwAAAAAAAwAAAEhNYXhpbXVtIHRpbWUgd2luZG93IGluIHNlY29uZHMgYmV5b25kIHdoaWNoIG9sZCBvYnNlcnZhdGlvbnMgYXJlIHBydW5lZC4AAAASbWF4X3dpbmRvd19zZWNvbmRzAAAAAAAGAAAAQ01pbmltdW0gb2JzZXJ2YXRpb24gY291bnQgcmVxdWlyZWQgYmVmb3JlIFRXQVAgaXMgY29uc2lkZXJlZCB2YWxpZC4AAAAAEG1pbl9vYnNlcnZhdGlvbnMAAAAEAAAAbE1pbmltdW0gd2luZG93IGluIHNlY29uZHMgYWNjZXB0ZWQgYnkgYGdldF90d2FwYC4KUmVxdWVzdHMgYmVsb3cgdGhpcyBhcmUgcmVqZWN0ZWQgd2l0aCBgVW5zdXBwb3J0ZWRXaW5kb3dgLgAAABJtaW5fd2luZG93X3NlY29uZHMAAAAAAAY=",
        "AAAAAAAAAh1GdWxsIGNvbmZpZ3VyYXRpb24gdXBkYXRlIHRoYXQgYWxzbyBzZXRzIHRoZSBtaW5pbXVtIGFjY2VwdGFibGUgd2luZG93LgoKLSBgbWluX29ic2VydmF0aW9uc2Ag4omlIDEuCi0gYDAgPCBtaW5fd2luZG93X3NlY29uZHMg4omkIG1heF93aW5kb3dfc2Vjb25kc2AuCgpSZXF1ZXN0cyB0byBgZ2V0X3R3YXBgIHdpdGggYHdpbmRvd19zZWNvbmRzIDwgbWluX3dpbmRvd19zZWNvbmRzYCBhcmUKcmVqZWN0ZWQgd2l0aCBgVW5zdXBwb3J0ZWRXaW5kb3dgIChJTlYtVFdQLTAwMSkuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgVHdhcE9yYWNsZUVycm9yOjpUV0FQSW52YWxpZGAgaWYgdGhlIG9wZXJhdGlvbidzIHJlcXVpcmVkIHByZWNvbmRpdGlvbiBpcyBub3Qgc2F0aXNmaWVkLgotIGBUd2FwT3JhY2xlRXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIGNhbGxlciBvciBzdXBwbGllZCBhZGRyZXNzIGRvZXMgbm90IG1lZXQgdGhlIHJlcXVpcmVkIGF1dGhvcml6YXRpb24gY2hlY2suAAAAAAAAD3NldF9jb25maWdfZnVsbAAAAAAFAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAQbWluX29ic2VydmF0aW9ucwAAAAQAAAAAAAAAEm1pbl93aW5kb3dfc2Vjb25kcwAAAAAABgAAAAAAAAASbWF4X3dpbmRvd19zZWNvbmRzAAAAAAAGAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAPVHdhcE9yYWNsZUVycm9yAA==",
        "AAAAAAAAAKBSZXR1cm5zIHRoZSBsYXRlc3QgcmVjb3JkZWQgc3BvdCBwcmljZSBmb3IgYSBjcmVhdG9yIGtleS4KCiMgRXJyb3JzCgotIGBUd2FwT3JhY2xlRXJyb3I6OlRXQVBJbnZhbGlkYCBpZiB0aGUgb3BlcmF0aW9uJ3MgcmVxdWlyZWQgcHJlY29uZGl0aW9uIGlzIG5vdCBzYXRpc2ZpZWQuAAAAEGdldF9sYXRlc3RfcHJpY2UAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAD6QAAAAsAAAfQAAAAD1R3YXBPcmFjbGVFcnJvcgA=",
        "AAAAAAAAADJSZXR1cm5zIGFsbCBzdG9yZWQgb2JzZXJ2YXRpb25zIGZvciBhIGNyZWF0b3Iga2V5LgAAAAAAEGdldF9vYnNlcnZhdGlvbnMAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAD6gAAB9AAAAAPVHdhcE9ic2VydmF0aW9uAA==",
        "AAAAAQAAAE1BIHNpbmdsZSBwcmljZS10aW1lIG9ic2VydmF0aW9uIHJlY29yZGVkIGR1cmluZyBib25kaW5nIGN1cnZlIHN3YXAgZXhlY3V0aW9uLgAAAAAAAAAAAAAPVHdhcE9ic2VydmF0aW9uAAAAAAMAAABCQ3VtdWxhdGl2ZSBwcm9kdWN0IG9mIHByaWNlICogZWxhcHNlZF90aW1lIHVwIHRvIHRoaXMgb2JzZXJ2YXRpb24uAAAAAAAVY3VtdWxhdGl2ZV9wcmljZV90aW1lAAAAAAAACwAAACZTcG90IHByaWNlIG9ic2VydmVkIGF0IHRoaXMgdGltZXN0YW1wLgAAAAAABXByaWNlAAAAAAAACwAAADNMZWRnZXIgdGltZXN0YW1wIHdoZW4gdGhlIG9ic2VydmF0aW9uIHdhcyByZWNvcmRlZC4AAAAACXRpbWVzdGFtcAAAAAAAAAY=",
        "AAAABAAAACxFcnJvcnMgcmV0dXJuZWQgYnkgdGhlIFRXQVAgb3JhY2xlIGNvbnRyYWN0LgAAAAAAAAAPVHdhcE9yYWNsZUVycm9yAAAAAAYAAABSUmV0dXJuZWQgd2hlbiBtaW5pbXVtIG9ic2VydmF0aW9uIGNvdW50IHRocmVzaG9sZCBpcyBub3QgbWV0IG9yIHdpbmRvdyBpcyBpbnZhbGlkLgAAAAAAC1RXQVBJbnZhbGlkAAAAAAEAAAAlU3dhcCBwcmljZSBtdXN0IGJlIHN0cmljdGx5IHBvc2l0aXZlLgAAAAAAABFOb3RQb3NpdGl2ZUFtb3VudAAAAAAAAAIAAAA4UmVxdWVzdGVkIHdpbmRvdyBpcyBvdXRzaWRlIHRoZSBzdXBwb3J0ZWQgcmFuZ2Ugb3IgemVyby4AAAARVW5zdXBwb3J0ZWRXaW5kb3cAAAAAAAADAAAAM0NhbGxlciBpcyBub3QgYXV0aG9yaXplZCB0byBwZXJmb3JtIHRoaXMgb3BlcmF0aW9uLgAAAAAMVW5hdXRob3JpemVkAAAABAAAADlOdW1lcmljYWwgY2FsY3VsYXRpb24gcmVzdWx0ZWQgaW4gYW4gYXJpdGhtZXRpYyBvdmVyZmxvdy4AAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAAFAAAANFNtYXJ0IGNvbnRyYWN0IGlzIGFscmVhZHkgaW5pdGlhbGl6ZWQgd2l0aCBhbiBhZG1pbi4AAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAAG",
        "AAAAAQAAAFRFdmVudCBwYXlsb2FkIGVtaXR0ZWQgb24gZWFjaCBzd2FwIHJlY29yZGluZyBhbiB1cGRhdGVkIGN1bXVsYXRpdmUgcHJpY2UtdGltZSB2YWx1ZS4AAAAAAAAAEFR3YXBVcGRhdGVkRXZlbnQAAAAEAAAAAAAAABVjdW11bGF0aXZlX3ByaWNlX3RpbWUAAAAAAAALAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABXByaWNlAAAAAAAACwAAAAAAAAAJdGltZXN0YW1wAAAAAAAABg==",
        "AAAAAAAAADxSZXR1cm5zIHRoZSBudW1iZXIgb2Ygc3RvcmVkIG9ic2VydmF0aW9ucyBmb3IgYSBjcmVhdG9yIGtleS4AAAAVZ2V0X29ic2VydmF0aW9uX2NvdW50AAAAAAAAAQAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAAAQ=",
        "AAAAAQAAAEJFdmVudCBwYXlsb2FkIGVtaXR0ZWQgd2hlbiB0aGUgVFdBUCBvcmFjbGUgcHJvdG9jb2wgYWRtaW4gY2hhbmdlcy4AAAAAAAAAAAAVVHdhcEFkbWluVXBkYXRlZEV2ZW50AAAAAAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAluZXdfYWRtaW4AAAAAAAATAAAAAAAAAAlvbGRfYWRtaW4AAAAAAAPoAAAAEw==",
        "AAAAAQAAAD9FdmVudCBwYXlsb2FkIGVtaXR0ZWQgd2hlbiBhIGNyZWF0b3Iga2V5J3MgVFdBUCBjb25maWcgY2hhbmdlcy4AAAAAAAAAABZUd2FwQ29uZmlnVXBkYXRlZEV2ZW50AAAAAAAEAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAKbmV3X2NvbmZpZwAAAAAH0AAAAApUd2FwQ29uZmlnAAAAAAAAAAAACm9sZF9jb25maWcAAAAAB9AAAAAKVHdhcENvbmZpZwAA",
        "AAAAAAAAAMNSZXR1cm5zIHRoZSBjdXJyZW50IGN1bXVsYXRpdmUgcHJpY2UtdGltZSBmb3IgYSBjcmVhdG9yIGtleSBhdCB0aGUgY3VycmVudCBsZWRnZXIgdGltZXN0YW1wLgoKIyBFcnJvcnMKCi0gYFR3YXBPcmFjbGVFcnJvcjo6VFdBUEludmFsaWRgIGlmIHRoZSBvcGVyYXRpb24ncyByZXF1aXJlZCBwcmVjb25kaXRpb24gaXMgbm90IHNhdGlzZmllZC4AAAAAGWdldF9jdW11bGF0aXZlX3ByaWNlX3RpbWUAAAAAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAD6QAAAAsAAAfQAAAAD1R3YXBPcmFjbGVFcnJvcgA=",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    update: this.txFromJSON<Result<i128>>,
        get_twap: this.txFromJSON<Result<i128>>,
        get_admin: this.txFromJSON<Option<string>>,
        set_admin: this.txFromJSON<Result<void>>,
        get_config: this.txFromJSON<TwapConfig>,
        initialize: this.txFromJSON<Result<void>>,
        set_config: this.txFromJSON<Result<void>>,
        get_twap_1h: this.txFromJSON<Result<i128>>,
        get_twap_4h: this.txFromJSON<Result<i128>>,
        record_swap: this.txFromJSON<Result<i128>>,
        get_twap_24h: this.txFromJSON<Result<i128>>,
        record_trade: this.txFromJSON<Result<i128>>,
        set_config_full: this.txFromJSON<Result<void>>,
        get_latest_price: this.txFromJSON<Result<i128>>,
        get_observations: this.txFromJSON<Array<TwapObservation>>,
        get_observation_count: this.txFromJSON<u32>,
        get_cumulative_price_time: this.txFromJSON<Result<i128>>
  }
}