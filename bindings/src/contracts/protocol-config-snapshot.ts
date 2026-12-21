// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: protocol-config-snapshot
// Interface SHA-256: 7434875895b1afe82678a17806de0837c27883812403a9272b54f41aa0f8d943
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




export type DataKey = {tag: "Admin", values: void} | {tag: "Sources", values: void} | {tag: "NextSnapshotId", values: void} | {tag: "LastSnapshotLedger", values: void} | {tag: "Snapshot", values: readonly [u64]} | {tag: "LatestSnapshotId", values: void};


export interface TradeLimit {
  max_buy: u32;
  max_sell: u32;
}


export interface FeeSnapshot {
  protocol_fee_bps: Option<u32>;
  protocol_fee_recipient: Option<string>;
  treasury_balance: Option<i128>;
  treasury_split: OptionalFeeSplit;
}


export interface RoleSnapshot {
  access_control_admin: Option<string>;
}


export interface SourceConfig {
  access_control: Option<string>;
  circuit_breaker: Option<string>;
  creator_keys: Option<string>;
  min_creator_keys_version: u32;
  safe_mode: Option<string>;
  treasury: Option<string>;
}


export interface SourceRecord {
  contract_address: Option<string>;
  contract_version: Option<u32>;
  min_expected_version: u32;
  source_id: string;
  status: SourceStatus;
}

export enum SourceStatus {
  Ok = 0,
  NotConfigured = 1,
  CallFailed = 2,
  IncompatibleVersion = 3,
  MissingData = 4,
}


export interface LimitSnapshot {
  max_supply: Option<u32>;
  target_key: Option<string>;
  trade_limits: OptionalTradeLimit;
}


export interface PauseSnapshot {
  circuit_breaker_suspended: Option<boolean>;
  creator_keys_paused: Option<boolean>;
  safe_mode_state: OptionalSafeModeState;
}

export enum SafeModeState {
  Normal = 0,
  SafeMode = 1,
  Paused = 2,
}

export const SnapshotError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"StaleLedger"},
  5: {message:"InvalidSourceConfig"}
}

/**
 * Optional wrapper for [`FeeSplit`] fields inside Soroban structs.
 */
export type OptionalFeeSplit = {tag: "None", values: void} | {tag: "Some", values: readonly [FeeSplit]};

/**
 * Optional wrapper for [`TradeLimit`] fields inside Soroban structs.
 */
export type OptionalTradeLimit = {tag: "None", values: void} | {tag: "Some", values: readonly [TradeLimit]};

/**
 * Optional wrapper for [`SafeModeState`] fields inside Soroban structs.
 */
export type OptionalSafeModeState = {tag: "None", values: void} | {tag: "Some", values: readonly [SafeModeState]};


export interface ProtocolConfigSnapshot {
  access_control_source: SourceRecord;
  circuit_breaker_source: SourceRecord;
  /**
 * `true` only when every configured source succeeded with no missing or incompatible data.
 */
complete: boolean;
  creator_keys_source: SourceRecord;
  effective_ledger: u32;
  effective_timestamp: u64;
  fees: FeeSnapshot;
  limits: LimitSnapshot;
  pause: PauseSnapshot;
  roles: RoleSnapshot;
  safe_mode_source: SourceRecord;
  schema_version: u32;
  snapshot_id: u64;
  treasury_source: SourceRecord;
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
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract with an administrator and at least one configured source, and initializes snapshot ID and ledger bookkeeping.
   *
   * # Authorization
   *
   * The `admin` address must authorize the invocation.
   *
   * # Errors
   *
   * - `SnapshotError::AlreadyInitialized` if an administrator is already stored.
   * - `SnapshotError::InvalidSourceConfig` if all source addresses are unset.
   */
  initialize: ({admin, sources}: {admin: string, sources: SourceConfig}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_sources transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the currently stored source configuration.
   *
   * # Errors
   *
   * - `SnapshotError::NotInitialized` if no source configuration is stored.
   */
  get_sources: (options?: MethodOptions) => Promise<AssembledTransaction<Result<SourceConfig>>>

  /**
   * Construct and simulate a get_snapshot transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the persisted snapshot for `snapshot_id`, or `None` if no snapshot is stored under that ID.
   */
  get_snapshot: ({snapshot_id}: {snapshot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Option<ProtocolConfigSnapshot>>>

  /**
   * Construct and simulate a schema_version transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the current `ProtocolConfigSnapshot` schema version.
   */
  schema_version: (options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a update_sources transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Replaces the stored source configuration. The new configuration must include at least one configured source.
   *
   * # Authorization
   *
   * The `caller` must authorize the invocation and must equal the stored administrator.
   *
   * # Errors
   *
   * - `SnapshotError::NotInitialized` if no administrator is stored.
   * - `SnapshotError::Unauthorized` if the caller is not the administrator.
   * - `SnapshotError::InvalidSourceConfig` if all source addresses are unset.
   *
   * # Events
   *
   * Emits `SourcesUpdated` with `caller` as an event topic and unit `()` as the data.
   */
  update_sources: ({caller, sources}: {caller: string, sources: SourceConfig}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a capture_snapshot transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Captures and persists an immutable configuration snapshot for incident triage.
   *
   * Enforces `current_ledger >= min_ledger` and non-regressing ledger order
   * (`current_ledger >= last_snapshot_ledger`).
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   *
   * # Errors
   *
   * - `SnapshotError::NotInitialized` if required contract configuration has not been initialized or stored.
   * - `SnapshotError::StaleLedger` if the current ledger is below the requested minimum or regresses from the last snapshot ledger.
   */
  capture_snapshot: ({caller, target_key, min_ledger}: {caller: string, target_key: Option<string>, min_ledger: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<ProtocolConfigSnapshot>>>

  /**
   * Construct and simulate a read_live_snapshot transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Computes a live read-only configuration snapshot at the current ledger without mutating storage.
   *
   * # Errors
   *
   * - `SnapshotError::NotInitialized` if required contract configuration has not been initialized or stored.
   */
  read_live_snapshot: ({target_key}: {target_key: Option<string>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<ProtocolConfigSnapshot>>>

  /**
   * Construct and simulate a get_latest_snapshot transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the persisted snapshot identified by the stored latest snapshot ID, or `None` if no latest ID or corresponding snapshot is stored.
   */
  get_latest_snapshot: (options?: MethodOptions) => Promise<AssembledTransaction<Option<ProtocolConfigSnapshot>>>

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
      new ContractSpec([ "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABgAAAAAAAAAAAAAABUFkbWluAAAAAAAAAAAAAAAAAAAHU291cmNlcwAAAAAAAAAAAAAAAA5OZXh0U25hcHNob3RJZAAAAAAAAAAAAAAAAAASTGFzdFNuYXBzaG90TGVkZ2VyAAAAAAABAAAAAAAAAAhTbmFwc2hvdAAAAAEAAAAGAAAAAAAAAAAAAAAQTGF0ZXN0U25hcHNob3RJZA==",
        "AAAAAAAAAW1Jbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBhbiBhZG1pbmlzdHJhdG9yIGFuZCBhdCBsZWFzdCBvbmUgY29uZmlndXJlZCBzb3VyY2UsIGFuZCBpbml0aWFsaXplcyBzbmFwc2hvdCBJRCBhbmQgbGVkZ2VyIGJvb2trZWVwaW5nLgoKIyBBdXRob3JpemF0aW9uCgpUaGUgYGFkbWluYCBhZGRyZXNzIG11c3QgYXV0aG9yaXplIHRoZSBpbnZvY2F0aW9uLgoKIyBFcnJvcnMKCi0gYFNuYXBzaG90RXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGAgaWYgYW4gYWRtaW5pc3RyYXRvciBpcyBhbHJlYWR5IHN0b3JlZC4KLSBgU25hcHNob3RFcnJvcjo6SW52YWxpZFNvdXJjZUNvbmZpZ2AgaWYgYWxsIHNvdXJjZSBhZGRyZXNzZXMgYXJlIHVuc2V0LgAAAAAAAAppbml0aWFsaXplAAAAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAAB3NvdXJjZXMAAAAH0AAAAAxTb3VyY2VDb25maWcAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1TbmFwc2hvdEVycm9yAAAA",
        "AAAAAAAAAIVSZXR1cm5zIHRoZSBjdXJyZW50bHkgc3RvcmVkIHNvdXJjZSBjb25maWd1cmF0aW9uLgoKIyBFcnJvcnMKCi0gYFNuYXBzaG90RXJyb3I6Ok5vdEluaXRpYWxpemVkYCBpZiBubyBzb3VyY2UgY29uZmlndXJhdGlvbiBpcyBzdG9yZWQuAAAAAAAAC2dldF9zb3VyY2VzAAAAAAAAAAABAAAD6QAAB9AAAAAMU291cmNlQ29uZmlnAAAH0AAAAA1TbmFwc2hvdEVycm9yAAAA",
        "AAAAAAAAAGNSZXR1cm5zIHRoZSBwZXJzaXN0ZWQgc25hcHNob3QgZm9yIGBzbmFwc2hvdF9pZGAsIG9yIGBOb25lYCBpZiBubyBzbmFwc2hvdCBpcyBzdG9yZWQgdW5kZXIgdGhhdCBJRC4AAAAADGdldF9zbmFwc2hvdAAAAAEAAAAAAAAAC3NuYXBzaG90X2lkAAAAAAYAAAABAAAD6AAAB9AAAAAWUHJvdG9jb2xDb25maWdTbmFwc2hvdAAA",
        "AAAAAQAAAAAAAAAAAAAAClRyYWRlTGltaXQAAAAAAAIAAAAAAAAAB21heF9idXkAAAAABAAAAAAAAAAIbWF4X3NlbGwAAAAE",
        "AAAAAQAAAAAAAAAAAAAAC0ZlZVNuYXBzaG90AAAAAAQAAAAAAAAAEHByb3RvY29sX2ZlZV9icHMAAAPoAAAABAAAAAAAAAAWcHJvdG9jb2xfZmVlX3JlY2lwaWVudAAAAAAD6AAAABMAAAAAAAAAEHRyZWFzdXJ5X2JhbGFuY2UAAAPoAAAACwAAAAAAAAAOdHJlYXN1cnlfc3BsaXQAAAAAB9AAAAAQT3B0aW9uYWxGZWVTcGxpdA==",
        "AAAAAAAAADxSZXR1cm5zIHRoZSBjdXJyZW50IGBQcm90b2NvbENvbmZpZ1NuYXBzaG90YCBzY2hlbWEgdmVyc2lvbi4AAAAOc2NoZW1hX3ZlcnNpb24AAAAAAAAAAAABAAAABA==",
        "AAAAAAAAAg1SZXBsYWNlcyB0aGUgc3RvcmVkIHNvdXJjZSBjb25maWd1cmF0aW9uLiBUaGUgbmV3IGNvbmZpZ3VyYXRpb24gbXVzdCBpbmNsdWRlIGF0IGxlYXN0IG9uZSBjb25maWd1cmVkIHNvdXJjZS4KCiMgQXV0aG9yaXphdGlvbgoKVGhlIGBjYWxsZXJgIG11c3QgYXV0aG9yaXplIHRoZSBpbnZvY2F0aW9uIGFuZCBtdXN0IGVxdWFsIHRoZSBzdG9yZWQgYWRtaW5pc3RyYXRvci4KCiMgRXJyb3JzCgotIGBTbmFwc2hvdEVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgbm8gYWRtaW5pc3RyYXRvciBpcyBzdG9yZWQuCi0gYFNuYXBzaG90RXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIGNhbGxlciBpcyBub3QgdGhlIGFkbWluaXN0cmF0b3IuCi0gYFNuYXBzaG90RXJyb3I6OkludmFsaWRTb3VyY2VDb25maWdgIGlmIGFsbCBzb3VyY2UgYWRkcmVzc2VzIGFyZSB1bnNldC4KCiMgRXZlbnRzCgpFbWl0cyBgU291cmNlc1VwZGF0ZWRgIHdpdGggYGNhbGxlcmAgYXMgYW4gZXZlbnQgdG9waWMgYW5kIHVuaXQgYCgpYCBhcyB0aGUgZGF0YS4AAAAAAAAOdXBkYXRlX3NvdXJjZXMAAAAAAAIAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAHc291cmNlcwAAAAfQAAAADFNvdXJjZUNvbmZpZwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADVNuYXBzaG90RXJyb3IAAAA=",
        "AAAAAQAAAAAAAAAAAAAADFJvbGVTbmFwc2hvdAAAAAEAAAAAAAAAFGFjY2Vzc19jb250cm9sX2FkbWluAAAD6AAAABM=",
        "AAAAAQAAAAAAAAAAAAAADFNvdXJjZUNvbmZpZwAAAAYAAAAAAAAADmFjY2Vzc19jb250cm9sAAAAAAPoAAAAEwAAAAAAAAAPY2lyY3VpdF9icmVha2VyAAAAA+gAAAATAAAAAAAAAAxjcmVhdG9yX2tleXMAAAPoAAAAEwAAAAAAAAAYbWluX2NyZWF0b3Jfa2V5c192ZXJzaW9uAAAABAAAAAAAAAAJc2FmZV9tb2RlAAAAAAAD6AAAABMAAAAAAAAACHRyZWFzdXJ5AAAD6AAAABM=",
        "AAAAAQAAAAAAAAAAAAAADFNvdXJjZVJlY29yZAAAAAUAAAAAAAAAEGNvbnRyYWN0X2FkZHJlc3MAAAPoAAAAEwAAAAAAAAAQY29udHJhY3RfdmVyc2lvbgAAA+gAAAAEAAAAAAAAABRtaW5fZXhwZWN0ZWRfdmVyc2lvbgAAAAQAAAAAAAAACXNvdXJjZV9pZAAAAAAAABEAAAAAAAAABnN0YXR1cwAAAAAH0AAAAAxTb3VyY2VTdGF0dXM=",
        "AAAAAwAAAAAAAAAAAAAADFNvdXJjZVN0YXR1cwAAAAUAAABIU291cmNlIHdhcyBxdWVyaWVkIHN1Y2Nlc3NmdWxseSBhbmQgbWV0IHRoZSBtaW5pbXVtIHZlcnNpb24gcmVxdWlyZW1lbnQuAAAAAk9rAAAAAAAAAAAAM05vIGNvbnRyYWN0IGFkZHJlc3Mgd2FzIGNvbmZpZ3VyZWQgZm9yIHRoaXMgc291cmNlLgAAAAANTm90Q29uZmlndXJlZAAAAAAAAAEAAAAxVGhlIG5lc3RlZCBjcm9zcy1jb250cmFjdCBjYWxsIGZhaWxlZCBvciB0cmFwcGVkLgAAAAAAAApDYWxsRmFpbGVkAAAAAAACAAAATlRoZSBzb3VyY2UgcmVwb3J0ZWQgYSB2ZXJzaW9uIGJlbG93IGBtaW5fZXhwZWN0ZWRfdmVyc2lvbmAgb3IgZmFpbGVkIGRlY29kaW5nLgAAAAAAE0luY29tcGF0aWJsZVZlcnNpb24AAAAAAwAAAENUaGUgc291cmNlIHJlc3BvbmRlZCwgYnV0IGV4cGVjdGVkIGNvbmZpZ3VyYXRpb24gZmllbGRzIHdlcmUgdW5zZXQuAAAAAAtNaXNzaW5nRGF0YQAAAAAE",
        "AAAAAQAAAAAAAAAAAAAADUxpbWl0U25hcHNob3QAAAAAAAADAAAAAAAAAAptYXhfc3VwcGx5AAAAAAPoAAAABAAAAAAAAAAKdGFyZ2V0X2tleQAAAAAD6AAAABMAAAAAAAAADHRyYWRlX2xpbWl0cwAAB9AAAAAST3B0aW9uYWxUcmFkZUxpbWl0AAA=",
        "AAAAAQAAAAAAAAAAAAAADVBhdXNlU25hcHNob3QAAAAAAAADAAAAAAAAABljaXJjdWl0X2JyZWFrZXJfc3VzcGVuZGVkAAAAAAAD6AAAAAEAAAAAAAAAE2NyZWF0b3Jfa2V5c19wYXVzZWQAAAAD6AAAAAEAAAAAAAAAD3NhZmVfbW9kZV9zdGF0ZQAAAAfQAAAAFU9wdGlvbmFsU2FmZU1vZGVTdGF0ZQAAAA==",
        "AAAAAwAAAAAAAAAAAAAADVNhZmVNb2RlU3RhdGUAAAAAAAADAAAAAAAAAAZOb3JtYWwAAAAAAAAAAAAAAAAACFNhZmVNb2RlAAAAAQAAAAAAAAAGUGF1c2VkAAAAAAAC",
        "AAAABAAAAAAAAAAAAAAADVNuYXBzaG90RXJyb3IAAAAAAAAFAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAAAtTdGFsZUxlZGdlcgAAAAAEAAAAAAAAABNJbnZhbGlkU291cmNlQ29uZmlnAAAAAAU=",
        "AAAAAAAAAetDYXB0dXJlcyBhbmQgcGVyc2lzdHMgYW4gaW1tdXRhYmxlIGNvbmZpZ3VyYXRpb24gc25hcHNob3QgZm9yIGluY2lkZW50IHRyaWFnZS4KCkVuZm9yY2VzIGBjdXJyZW50X2xlZGdlciA+PSBtaW5fbGVkZ2VyYCBhbmQgbm9uLXJlZ3Jlc3NpbmcgbGVkZ2VyIG9yZGVyCihgY3VycmVudF9sZWRnZXIgPj0gbGFzdF9zbmFwc2hvdF9sZWRnZXJgKS4KCiMgQXV0aG9yaXphdGlvbgoKYGNhbGxlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgU25hcHNob3RFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgIGlmIHJlcXVpcmVkIGNvbnRyYWN0IGNvbmZpZ3VyYXRpb24gaGFzIG5vdCBiZWVuIGluaXRpYWxpemVkIG9yIHN0b3JlZC4KLSBgU25hcHNob3RFcnJvcjo6U3RhbGVMZWRnZXJgIGlmIHRoZSBjdXJyZW50IGxlZGdlciBpcyBiZWxvdyB0aGUgcmVxdWVzdGVkIG1pbmltdW0gb3IgcmVncmVzc2VzIGZyb20gdGhlIGxhc3Qgc25hcHNob3QgbGVkZ2VyLgAAAAAQY2FwdHVyZV9zbmFwc2hvdAAAAAMAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAKdGFyZ2V0X2tleQAAAAAD6AAAABMAAAAAAAAACm1pbl9sZWRnZXIAAAAAAAQAAAABAAAD6QAAB9AAAAAWUHJvdG9jb2xDb25maWdTbmFwc2hvdAAAAAAH0AAAAA1TbmFwc2hvdEVycm9yAAAA",
        "AAAAAAAAANRDb21wdXRlcyBhIGxpdmUgcmVhZC1vbmx5IGNvbmZpZ3VyYXRpb24gc25hcHNob3QgYXQgdGhlIGN1cnJlbnQgbGVkZ2VyIHdpdGhvdXQgbXV0YXRpbmcgc3RvcmFnZS4KCiMgRXJyb3JzCgotIGBTbmFwc2hvdEVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgcmVxdWlyZWQgY29udHJhY3QgY29uZmlndXJhdGlvbiBoYXMgbm90IGJlZW4gaW5pdGlhbGl6ZWQgb3Igc3RvcmVkLgAAABJyZWFkX2xpdmVfc25hcHNob3QAAAAAAAEAAAAAAAAACnRhcmdldF9rZXkAAAAAA+gAAAATAAAAAQAAA+kAAAfQAAAAFlByb3RvY29sQ29uZmlnU25hcHNob3QAAAAAB9AAAAANU25hcHNob3RFcnJvcgAAAA==",
        "AAAAAgAAAEBPcHRpb25hbCB3cmFwcGVyIGZvciBbYEZlZVNwbGl0YF0gZmllbGRzIGluc2lkZSBTb3JvYmFuIHN0cnVjdHMuAAAAAAAAABBPcHRpb25hbEZlZVNwbGl0AAAAAgAAAAAAAAAAAAAABE5vbmUAAAABAAAAAAAAAARTb21lAAAAAQAAB9AAAAAIRmVlU3BsaXQ=",
        "AAAAAAAAAIpSZXR1cm5zIHRoZSBwZXJzaXN0ZWQgc25hcHNob3QgaWRlbnRpZmllZCBieSB0aGUgc3RvcmVkIGxhdGVzdCBzbmFwc2hvdCBJRCwgb3IgYE5vbmVgIGlmIG5vIGxhdGVzdCBJRCBvciBjb3JyZXNwb25kaW5nIHNuYXBzaG90IGlzIHN0b3JlZC4AAAAAABNnZXRfbGF0ZXN0X3NuYXBzaG90AAAAAAAAAAABAAAD6AAAB9AAAAAWUHJvdG9jb2xDb25maWdTbmFwc2hvdAAA",
        "AAAAAgAAAEJPcHRpb25hbCB3cmFwcGVyIGZvciBbYFRyYWRlTGltaXRgXSBmaWVsZHMgaW5zaWRlIFNvcm9iYW4gc3RydWN0cy4AAAAAAAAAAAAST3B0aW9uYWxUcmFkZUxpbWl0AAAAAAACAAAAAAAAAAAAAAAETm9uZQAAAAEAAAAAAAAABFNvbWUAAAABAAAH0AAAAApUcmFkZUxpbWl0AAA=",
        "AAAAAgAAAEVPcHRpb25hbCB3cmFwcGVyIGZvciBbYFNhZmVNb2RlU3RhdGVgXSBmaWVsZHMgaW5zaWRlIFNvcm9iYW4gc3RydWN0cy4AAAAAAAAAAAAAFU9wdGlvbmFsU2FmZU1vZGVTdGF0ZQAAAAAAAAIAAAAAAAAAAAAAAAROb25lAAAAAQAAAAAAAAAEU29tZQAAAAEAAAfQAAAADVNhZmVNb2RlU3RhdGUAAAA=",
        "AAAAAQAAAAAAAAAAAAAAFlByb3RvY29sQ29uZmlnU25hcHNob3QAAAAAAA4AAAAAAAAAFWFjY2Vzc19jb250cm9sX3NvdXJjZQAAAAAAB9AAAAAMU291cmNlUmVjb3JkAAAAAAAAABZjaXJjdWl0X2JyZWFrZXJfc291cmNlAAAAAAfQAAAADFNvdXJjZVJlY29yZAAAAFhgdHJ1ZWAgb25seSB3aGVuIGV2ZXJ5IGNvbmZpZ3VyZWQgc291cmNlIHN1Y2NlZWRlZCB3aXRoIG5vIG1pc3Npbmcgb3IgaW5jb21wYXRpYmxlIGRhdGEuAAAACGNvbXBsZXRlAAAAAQAAAAAAAAATY3JlYXRvcl9rZXlzX3NvdXJjZQAAAAfQAAAADFNvdXJjZVJlY29yZAAAAAAAAAAQZWZmZWN0aXZlX2xlZGdlcgAAAAQAAAAAAAAAE2VmZmVjdGl2ZV90aW1lc3RhbXAAAAAABgAAAAAAAAAEZmVlcwAAB9AAAAALRmVlU25hcHNob3QAAAAAAAAAAAZsaW1pdHMAAAAAB9AAAAANTGltaXRTbmFwc2hvdAAAAAAAAAAAAAAFcGF1c2UAAAAAAAfQAAAADVBhdXNlU25hcHNob3QAAAAAAAAAAAAABXJvbGVzAAAAAAAH0AAAAAxSb2xlU25hcHNob3QAAAAAAAAAEHNhZmVfbW9kZV9zb3VyY2UAAAfQAAAADFNvdXJjZVJlY29yZAAAAAAAAAAOc2NoZW1hX3ZlcnNpb24AAAAAAAQAAAAAAAAAC3NuYXBzaG90X2lkAAAAAAYAAAAAAAAAD3RyZWFzdXJ5X3NvdXJjZQAAAAfQAAAADFNvdXJjZVJlY29yZA==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    initialize: this.txFromJSON<Result<void>>,
        get_sources: this.txFromJSON<Result<SourceConfig>>,
        get_snapshot: this.txFromJSON<Option<ProtocolConfigSnapshot>>,
        schema_version: this.txFromJSON<u32>,
        update_sources: this.txFromJSON<Result<void>>,
        capture_snapshot: this.txFromJSON<Result<ProtocolConfigSnapshot>>,
        read_live_snapshot: this.txFromJSON<Result<ProtocolConfigSnapshot>>,
        get_latest_snapshot: this.txFromJSON<Option<ProtocolConfigSnapshot>>
  }
}