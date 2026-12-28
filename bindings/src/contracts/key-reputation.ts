// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: key-reputation
// Interface SHA-256: d09c0e3ccd895703976b9fc6d77ca2de254ed6b7558f596ddeb8a3954182e634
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




export type DataKey = {tag: "Admin", values: void} | {tag: "AuthorisedCaller", values: readonly [string]} | {tag: "Weights", values: void} | {tag: "Metrics", values: readonly [string]};


/**
 * Snapshot of all four metric values for a single key.
 *
 * Each field is in the 0–1000 normalised range.
 */
export interface KeyMetrics {
  holder_count: u32;
  price_stability_bps: u32;
  rating_avg: u32;
  trade_volume: u32;
}


/**
 * Composite score plus the per-metric breakdown returned by `get_key_score`.
 */
export interface KeyScoreView {
  /**
 * Weighted composite in the 0–1000 range.
 */
composite_score: u32;
  key_id: string;
  /**
 * Individual metric snapshots (each 0–1000).
 */
metrics: KeyMetrics;
}

/**
 * Contract error variants.
 *
 * # Stability and Ordering
 *
 * **IMPORTANT**: New error variants MUST be appended at the end and NEVER inserted
 * mid-enum. The numeric discriminants are part of the ABI.
 */
export const ContractError = {
  /**
   * Caller is not in the authorised-callers set.
   */
  1: {message:"Unauthorised"},
  /**
   * A metric value was outside the accepted 0–1000 range.
   */
  2: {message:"MetricOutOfRange"},
  /**
   * The requested metric type discriminant is unknown.
   */
  3: {message:"UnknownMetric"},
  /**
   * A weight update would push the total weight beyond 10_000 bps.
   */
  4: {message:"WeightOverflow"},
  /**
   * Admin address has not been set.
   */
  5: {message:"AdminNotSet"},
  /**
   * Arithmetic overflow during score computation.
   */
  6: {message:"Overflow"}
}


/**
 * Per-metric weights. All values are in basis points and must sum to [`WEIGHT_TOTAL`].
 *
 * Default (50/15/20/15 split):
 * - trade_volume_weight:       5000 (50%)
 * - holder_count_weight:       1500 (15%)
 * - price_stability_weight:    2000 (20%)
 * - rating_avg_weight:         1500 (15%)
 */
export interface MetricWeights {
  holder_count_weight: u32;
  price_stability_weight: u32;
  rating_avg_weight: u32;
  trade_volume_weight: u32;
}


/**
 * Emitted payload for a score update.
 *
 * Event shape:
 * - topics: `(KEY_SCORE_UPDATED_NAME, key_id, metric_u32)`
 * - data: `KeyScoreUpdatedEvent`
 */
export interface KeyScoreUpdatedEvent {
  /**
 * New composite score in the 0–1000 range.
 */
composite_score: u32;
  /**
 * The key whose score changed.
 */
key_id: string;
  /**
 * Numeric discriminant of the metric that triggered the update.
 */
metric: u32;
}

export interface Client {
  /**
   * Construct and simulate a set_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Set the protocol admin address.
   *
   * The first caller can set admin freely; subsequent calls require the existing
   * admin to authorise. This mirrors the pattern in `creator-keys`.
   */
  set_admin: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a get_key_score transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the composite score and per-metric breakdown for `key_id`.
   *
   * Returns zeros for an unknown key (sparse storage, never panics).
   */
  get_key_score: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<KeyScoreView>>

  /**
   * Construct and simulate a update_key_score transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Update a single metric for `key_id` and recompute the composite score.
   *
   * Only addresses registered via `add_authorised_caller` may call this.
   * `metric_type` must be one of the `METRIC_*` constants (0–3).
   * `value` must be in the 0–1000 range.
   *
   * Emits [`events::KeyScoreUpdatedEvent`] with the new composite score.
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::MetricOutOfRange` if the metric value exceeds the supported range.
   * - `ContractError::Overflow` if an arithmetic operation overflows or underflows.
   * - `ContractError::Unauthorised` if the caller or supplied address does not meet the required authorisation check.
   * - `ContractError::UnknownMetric` if the metric type is not recognized.
   */
  update_key_score: ({caller, key_id, metric_type, value}: {caller: string, key_id: string, metric_type: u32, value: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

  /**
   * Construct and simulate a get_metric_weights transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read the current metric weights.
   */
  get_metric_weights: (options?: MethodOptions) => Promise<AssembledTransaction<MetricWeights>>

  /**
   * Construct and simulate a set_metric_weights transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Update the metric weights used for composite score computation.
   *
   * All four weights must sum to exactly [`WEIGHT_TOTAL`] (10_000).
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::AdminNotSet` if the operation's required precondition is not satisfied.
   * - `ContractError::Unauthorised` if the caller or supplied address does not meet the required authorisation check.
   * - `ContractError::WeightOverflow` if the metric weights do not sum to the required total.
   */
  set_metric_weights: ({admin, trade_volume_weight, holder_count_weight, price_stability_weight, rating_avg_weight}: {admin: string, trade_volume_weight: u32, holder_count_weight: u32, price_stability_weight: u32, rating_avg_weight: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a is_authorised_caller transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns `true` when `caller` is in the authorised-callers set.
   */
  is_authorised_caller: ({caller}: {caller: string}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a add_authorised_caller transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Grant a contract address permission to call `update_key_score`.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::AdminNotSet` if the operation's required precondition is not satisfied.
   * - `ContractError::Unauthorised` if the caller or supplied address does not meet the required authorisation check.
   */
  add_authorised_caller: ({admin, caller}: {admin: string, caller: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a remove_authorised_caller transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Revoke an address's permission to call `update_key_score`.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::AdminNotSet` if the operation's required precondition is not satisfied.
   * - `ContractError::Unauthorised` if the caller or supplied address does not meet the required authorisation check.
   */
  remove_authorised_caller: ({admin, caller}: {admin: string, caller: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAK1TZXQgdGhlIHByb3RvY29sIGFkbWluIGFkZHJlc3MuCgpUaGUgZmlyc3QgY2FsbGVyIGNhbiBzZXQgYWRtaW4gZnJlZWx5OyBzdWJzZXF1ZW50IGNhbGxzIHJlcXVpcmUgdGhlIGV4aXN0aW5nCmFkbWluIHRvIGF1dGhvcmlzZS4gVGhpcyBtaXJyb3JzIHRoZSBwYXR0ZXJuIGluIGBjcmVhdG9yLWtleXNgLgAAAAAAAAlzZXRfYWRtaW4AAAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAA",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABAAAAAAAAABJQWRtaW4gYWRkcmVzcyAoY2FuIHVwZGF0ZSB3ZWlnaHRzIGFuZCBtYW5hZ2UgdGhlIGF1dGhvcmlzZWQtY2FsbGVycyBzZXQpLgAAAAAAAAVBZG1pbgAAAAAAAAEAAABEQXV0aG9yaXNlZCBjYWxsZXIgZmxhZzogYERhdGFLZXk6OkF1dGhvcmlzZWRDYWxsZXIoY2FsbGVyX2FkZHJlc3MpYC4AAAAQQXV0aG9yaXNlZENhbGxlcgAAAAEAAAATAAAAAAAAAEZQZXItbWV0cmljIHdlaWdodHMgdHVwbGUgc3RvcmVkIGFzIGEgc2luZ2xlIHZhbHVlOiBgRGF0YUtleTo6V2VpZ2h0c2AuAAAAAAAHV2VpZ2h0cwAAAAABAAAAMlBlci1rZXkgbWV0cmljIHZhbHVlczogYERhdGFLZXk6Ok1ldHJpY3Moa2V5X2lkKWAuAAAAAAAHTWV0cmljcwAAAAABAAAAEw==",
        "AAAAAQAAAGVTbmFwc2hvdCBvZiBhbGwgZm91ciBtZXRyaWMgdmFsdWVzIGZvciBhIHNpbmdsZSBrZXkuCgpFYWNoIGZpZWxkIGlzIGluIHRoZSAw4oCTMTAwMCBub3JtYWxpc2VkIHJhbmdlLgAAAAAAAAAAAAAKS2V5TWV0cmljcwAAAAAABAAAAAAAAAAMaG9sZGVyX2NvdW50AAAABAAAAAAAAAATcHJpY2Vfc3RhYmlsaXR5X2JwcwAAAAAEAAAAAAAAAApyYXRpbmdfYXZnAAAAAAAEAAAAAAAAAAx0cmFkZV92b2x1bWUAAAAE",
        "AAAAAAAAAINSZXR1cm4gdGhlIGNvbXBvc2l0ZSBzY29yZSBhbmQgcGVyLW1ldHJpYyBicmVha2Rvd24gZm9yIGBrZXlfaWRgLgoKUmV0dXJucyB6ZXJvcyBmb3IgYW4gdW5rbm93biBrZXkgKHNwYXJzZSBzdG9yYWdlLCBuZXZlciBwYW5pY3MpLgAAAAANZ2V0X2tleV9zY29yZQAAAAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAfQAAAADEtleVNjb3JlVmlldw==",
        "AAAAAQAAAEpDb21wb3NpdGUgc2NvcmUgcGx1cyB0aGUgcGVyLW1ldHJpYyBicmVha2Rvd24gcmV0dXJuZWQgYnkgYGdldF9rZXlfc2NvcmVgLgAAAAAAAAAAAAxLZXlTY29yZVZpZXcAAAADAAAAKVdlaWdodGVkIGNvbXBvc2l0ZSBpbiB0aGUgMOKAkzEwMDAgcmFuZ2UuAAAAAAAAD2NvbXBvc2l0ZV9zY29yZQAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAsSW5kaXZpZHVhbCBtZXRyaWMgc25hcHNob3RzIChlYWNoIDDigJMxMDAwKS4AAAAHbWV0cmljcwAAAAfQAAAACktleU1ldHJpY3MAAA==",
        "AAAABAAAAL1Db250cmFjdCBlcnJvciB2YXJpYW50cy4KCiMgU3RhYmlsaXR5IGFuZCBPcmRlcmluZwoKKipJTVBPUlRBTlQqKjogTmV3IGVycm9yIHZhcmlhbnRzIE1VU1QgYmUgYXBwZW5kZWQgYXQgdGhlIGVuZCBhbmQgTkVWRVIgaW5zZXJ0ZWQKbWlkLWVudW0uIFRoZSBudW1lcmljIGRpc2NyaW1pbmFudHMgYXJlIHBhcnQgb2YgdGhlIEFCSS4AAAAAAAAAAAAADUNvbnRyYWN0RXJyb3IAAAAAAAAGAAAALENhbGxlciBpcyBub3QgaW4gdGhlIGF1dGhvcmlzZWQtY2FsbGVycyBzZXQuAAAADFVuYXV0aG9yaXNlZAAAAAEAAAA3QSBtZXRyaWMgdmFsdWUgd2FzIG91dHNpZGUgdGhlIGFjY2VwdGVkIDDigJMxMDAwIHJhbmdlLgAAAAAQTWV0cmljT3V0T2ZSYW5nZQAAAAIAAAAyVGhlIHJlcXVlc3RlZCBtZXRyaWMgdHlwZSBkaXNjcmltaW5hbnQgaXMgdW5rbm93bi4AAAAAAA1Vbmtub3duTWV0cmljAAAAAAAAAwAAAD5BIHdlaWdodCB1cGRhdGUgd291bGQgcHVzaCB0aGUgdG90YWwgd2VpZ2h0IGJleW9uZCAxMF8wMDAgYnBzLgAAAAAADldlaWdodE92ZXJmbG93AAAAAAAEAAAAH0FkbWluIGFkZHJlc3MgaGFzIG5vdCBiZWVuIHNldC4AAAAAC0FkbWluTm90U2V0AAAAAAUAAAAtQXJpdGhtZXRpYyBvdmVyZmxvdyBkdXJpbmcgc2NvcmUgY29tcHV0YXRpb24uAAAAAAAACE92ZXJmbG93AAAABg==",
        "AAAAAQAAARJQZXItbWV0cmljIHdlaWdodHMuIEFsbCB2YWx1ZXMgYXJlIGluIGJhc2lzIHBvaW50cyBhbmQgbXVzdCBzdW0gdG8gW2BXRUlHSFRfVE9UQUxgXS4KCkRlZmF1bHQgKDUwLzE1LzIwLzE1IHNwbGl0KToKLSB0cmFkZV92b2x1bWVfd2VpZ2h0OiAgICAgICA1MDAwICg1MCUpCi0gaG9sZGVyX2NvdW50X3dlaWdodDogICAgICAgMTUwMCAoMTUlKQotIHByaWNlX3N0YWJpbGl0eV93ZWlnaHQ6ICAgIDIwMDAgKDIwJSkKLSByYXRpbmdfYXZnX3dlaWdodDogICAgICAgICAxNTAwICgxNSUpAAAAAAAAAAAADU1ldHJpY1dlaWdodHMAAAAAAAAEAAAAAAAAABNob2xkZXJfY291bnRfd2VpZ2h0AAAAAAQAAAAAAAAAFnByaWNlX3N0YWJpbGl0eV93ZWlnaHQAAAAAAAQAAAAAAAAAEXJhdGluZ19hdmdfd2VpZ2h0AAAAAAAABAAAAAAAAAATdHJhZGVfdm9sdW1lX3dlaWdodAAAAAAE",
        "AAAAAAAAAtVVcGRhdGUgYSBzaW5nbGUgbWV0cmljIGZvciBga2V5X2lkYCBhbmQgcmVjb21wdXRlIHRoZSBjb21wb3NpdGUgc2NvcmUuCgpPbmx5IGFkZHJlc3NlcyByZWdpc3RlcmVkIHZpYSBgYWRkX2F1dGhvcmlzZWRfY2FsbGVyYCBtYXkgY2FsbCB0aGlzLgpgbWV0cmljX3R5cGVgIG11c3QgYmUgb25lIG9mIHRoZSBgTUVUUklDXypgIGNvbnN0YW50cyAoMOKAkzMpLgpgdmFsdWVgIG11c3QgYmUgaW4gdGhlIDDigJMxMDAwIHJhbmdlLgoKRW1pdHMgW2BldmVudHM6OktleVNjb3JlVXBkYXRlZEV2ZW50YF0gd2l0aCB0aGUgbmV3IGNvbXBvc2l0ZSBzY29yZS4KCiMgQXV0aG9yaXphdGlvbgoKYGNhbGxlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6TWV0cmljT3V0T2ZSYW5nZWAgaWYgdGhlIG1ldHJpYyB2YWx1ZSBleGNlZWRzIHRoZSBzdXBwb3J0ZWQgcmFuZ2UuCi0gYENvbnRyYWN0RXJyb3I6Ok92ZXJmbG93YCBpZiBhbiBhcml0aG1ldGljIG9wZXJhdGlvbiBvdmVyZmxvd3Mgb3IgdW5kZXJmbG93cy4KLSBgQ29udHJhY3RFcnJvcjo6VW5hdXRob3Jpc2VkYCBpZiB0aGUgY2FsbGVyIG9yIHN1cHBsaWVkIGFkZHJlc3MgZG9lcyBub3QgbWVldCB0aGUgcmVxdWlyZWQgYXV0aG9yaXNhdGlvbiBjaGVjay4KLSBgQ29udHJhY3RFcnJvcjo6VW5rbm93bk1ldHJpY2AgaWYgdGhlIG1ldHJpYyB0eXBlIGlzIG5vdCByZWNvZ25pemVkLgAAAAAAABB1cGRhdGVfa2V5X3Njb3JlAAAABAAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAC21ldHJpY190eXBlAAAAAAQAAAAAAAAABXZhbHVlAAAAAAAABAAAAAEAAAPpAAAABAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAACBSZWFkIHRoZSBjdXJyZW50IG1ldHJpYyB3ZWlnaHRzLgAAABJnZXRfbWV0cmljX3dlaWdodHMAAAAAAAAAAAABAAAH0AAAAA1NZXRyaWNXZWlnaHRzAAAA",
        "AAAAAAAAAeRVcGRhdGUgdGhlIG1ldHJpYyB3ZWlnaHRzIHVzZWQgZm9yIGNvbXBvc2l0ZSBzY29yZSBjb21wdXRhdGlvbi4KCkFsbCBmb3VyIHdlaWdodHMgbXVzdCBzdW0gdG8gZXhhY3RseSBbYFdFSUdIVF9UT1RBTGBdICgxMF8wMDApLgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkFkbWluTm90U2V0YCBpZiB0aGUgb3BlcmF0aW9uJ3MgcmVxdWlyZWQgcHJlY29uZGl0aW9uIGlzIG5vdCBzYXRpc2ZpZWQuCi0gYENvbnRyYWN0RXJyb3I6OlVuYXV0aG9yaXNlZGAgaWYgdGhlIGNhbGxlciBvciBzdXBwbGllZCBhZGRyZXNzIGRvZXMgbm90IG1lZXQgdGhlIHJlcXVpcmVkIGF1dGhvcmlzYXRpb24gY2hlY2suCi0gYENvbnRyYWN0RXJyb3I6OldlaWdodE92ZXJmbG93YCBpZiB0aGUgbWV0cmljIHdlaWdodHMgZG8gbm90IHN1bSB0byB0aGUgcmVxdWlyZWQgdG90YWwuAAAAEnNldF9tZXRyaWNfd2VpZ2h0cwAAAAAABQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAABN0cmFkZV92b2x1bWVfd2VpZ2h0AAAAAAQAAAAAAAAAE2hvbGRlcl9jb3VudF93ZWlnaHQAAAAABAAAAAAAAAAWcHJpY2Vfc3RhYmlsaXR5X3dlaWdodAAAAAAABAAAAAAAAAARcmF0aW5nX2F2Z193ZWlnaHQAAAAAAAAEAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAD5SZXR1cm5zIGB0cnVlYCB3aGVuIGBjYWxsZXJgIGlzIGluIHRoZSBhdXRob3Jpc2VkLWNhbGxlcnMgc2V0LgAAAAAAFGlzX2F1dGhvcmlzZWRfY2FsbGVyAAAAAQAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAQAAAAE=",
        "AAAAAAAAAUlHcmFudCBhIGNvbnRyYWN0IGFkZHJlc3MgcGVybWlzc2lvbiB0byBjYWxsIGB1cGRhdGVfa2V5X3Njb3JlYC4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpBZG1pbk5vdFNldGAgaWYgdGhlIG9wZXJhdGlvbidzIHJlcXVpcmVkIHByZWNvbmRpdGlvbiBpcyBub3Qgc2F0aXNmaWVkLgotIGBDb250cmFjdEVycm9yOjpVbmF1dGhvcmlzZWRgIGlmIHRoZSBjYWxsZXIgb3Igc3VwcGxpZWQgYWRkcmVzcyBkb2VzIG5vdCBtZWV0IHRoZSByZXF1aXJlZCBhdXRob3Jpc2F0aW9uIGNoZWNrLgAAAAAAABVhZGRfYXV0aG9yaXNlZF9jYWxsZXIAAAAAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAURSZXZva2UgYW4gYWRkcmVzcydzIHBlcm1pc3Npb24gdG8gY2FsbCBgdXBkYXRlX2tleV9zY29yZWAuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6QWRtaW5Ob3RTZXRgIGlmIHRoZSBvcGVyYXRpb24ncyByZXF1aXJlZCBwcmVjb25kaXRpb24gaXMgbm90IHNhdGlzZmllZC4KLSBgQ29udHJhY3RFcnJvcjo6VW5hdXRob3Jpc2VkYCBpZiB0aGUgY2FsbGVyIG9yIHN1cHBsaWVkIGFkZHJlc3MgZG9lcyBub3QgbWVldCB0aGUgcmVxdWlyZWQgYXV0aG9yaXNhdGlvbiBjaGVjay4AAAAYcmVtb3ZlX2F1dGhvcmlzZWRfY2FsbGVyAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAZjYWxsZXIAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAQAAAIlFbWl0dGVkIHBheWxvYWQgZm9yIGEgc2NvcmUgdXBkYXRlLgoKRXZlbnQgc2hhcGU6Ci0gdG9waWNzOiBgKEtFWV9TQ09SRV9VUERBVEVEX05BTUUsIGtleV9pZCwgbWV0cmljX3UzMilgCi0gZGF0YTogYEtleVNjb3JlVXBkYXRlZEV2ZW50YAAAAAAAAAAAAAAUS2V5U2NvcmVVcGRhdGVkRXZlbnQAAAADAAAAKk5ldyBjb21wb3NpdGUgc2NvcmUgaW4gdGhlIDDigJMxMDAwIHJhbmdlLgAAAAAAD2NvbXBvc2l0ZV9zY29yZQAAAAAEAAAAHFRoZSBrZXkgd2hvc2Ugc2NvcmUgY2hhbmdlZC4AAAAGa2V5X2lkAAAAAAATAAAAPU51bWVyaWMgZGlzY3JpbWluYW50IG9mIHRoZSBtZXRyaWMgdGhhdCB0cmlnZ2VyZWQgdGhlIHVwZGF0ZS4AAAAAAAAGbWV0cmljAAAAAAAE" ]),
      options
    )
  }
  public readonly fromJSON = {
    set_admin: this.txFromJSON<null>,
        get_key_score: this.txFromJSON<KeyScoreView>,
        update_key_score: this.txFromJSON<Result<u32>>,
        get_metric_weights: this.txFromJSON<MetricWeights>,
        set_metric_weights: this.txFromJSON<Result<void>>,
        is_authorised_caller: this.txFromJSON<boolean>,
        add_authorised_caller: this.txFromJSON<Result<void>>,
        remove_authorised_caller: this.txFromJSON<Result<void>>
  }
}