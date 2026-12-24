// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: vesting-contract
// Interface SHA-256: ea8ec0cc6f460160fc65625537ef5111e16e6b7d53abc7dfd5a5ea1e112fbb93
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





export interface VestClaimed {
  amount: i128;
  key_id: string;
  remaining_locked: i128;
  vest_id: u64;
  wallet: string;
}


export interface VestCreated {
  amount: i128;
  cliff_seconds: u64;
  duration_seconds: u64;
  key_id: string;
  vest_id: u64;
  wallet: string;
}


/**
 * A proposed admin and the last ledger at which it may accept.
 */
export interface PendingAdmin {
  address: string;
  expiry_ledger: u32;
}


export interface VestedAmount {
  claimable: i128;
  claimed: i128;
  total: i128;
}


export interface VestSchedule {
  amount: i128;
  claimed_amount: i128;
  cliff_seconds: u64;
  duration_seconds: u64;
  key_id: string;
  start_timestamp: u64;
  vest_id: u64;
  wallet: string;
}

export const ContractError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"VestNotFound"},
  5: {message:"CliffNotReached"},
  6: {message:"NotPositiveAmount"},
  7: {message:"InvalidDuration"},
  8: {message:"InvalidCliff"},
  9: {message:"NoVestedTokens"},
  10: {message:"ArithmeticOverflow"},
  /**
   * The proposed admin is the current admin or a zero-equivalent address.
   */
  11: {message:"InvalidAdmin"},
  /**
   * There is no pending admin transfer.
   */
  12: {message:"NoPendingAdmin"},
  /**
   * The pending admin transfer expired before it was accepted.
   */
  13: {message:"AdminTransferExpired"}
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

export type DataKey =
  | {tag: "Admin"; values: void}
  | {tag: "PendingAdmin"; values: void}
  | {tag: "NextVestId"; values: void}
  | {tag: "Vest"; values: readonly [u64]}
  | {tag: "VestBumpedAt"; values: readonly [u64]};

export interface Client {
  /**
   * Construct and simulate a bump transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Permissionless TTL maintenance entrypoint: extends valid persistent keys
   * within [`VESTING_POLICY.max_bump`] and returns the count of extended keys.
   */
  bump: ({keys}: {keys: Array<DataKey>}, options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a init transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the vesting contract with an admin.
   *
   * # Errors
   *
   * - `ContractError::AlreadyInitialized`
   */
  init: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_vest transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the full vesting schedule for a vest ID.
   *
   * # Errors
   *
   * - `ContractError::VestNotFound`
   */
  get_vest: ({vest_id}: {vest_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<VestSchedule>>>

  /**
   * Construct and simulate a get_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the contract admin address, if initialized.
   */
  get_admin: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a create_vest transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Creates a new vesting schedule for a creator key allocation. Admin-only.
   *
   * # Errors
   *
   * - `ContractError::NotInitialized`
   * - `ContractError::NotPositiveAmount`
   * - `ContractError::InvalidDuration`
   * - `ContractError::InvalidCliff`
   * - `ContractError::ArithmeticOverflow`
   */
  create_vest: ({wallet, key_id, amount, cliff_seconds, duration_seconds}: {wallet: string, key_id: string, amount: i128, cliff_seconds: u64, duration_seconds: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a accept_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Finalizes the transfer. Only the pending admin can call this, and only
   * up to and including the expiry ledger.
   *
   * # Authorization
   *
   * `new_admin` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::NoPendingAdmin`
   * - `ContractError::Unauthorized`
   * - `ContractError::AdminTransferExpired`
   * - `ContractError::NotInitialized`
   */
  accept_admin: ({new_admin}: {new_admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a claim_vested transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Claims unlocked vested tokens for a vest schedule. Callable by beneficiary.
   *
   * # Authorization
   *
   * The wallet of the vesting schedule must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::VestNotFound`
   * - `ContractError::ArithmeticOverflow`
   * - `ContractError::CliffNotReached`
   * - `ContractError::NoVestedTokens`
   */
  claim_vested: ({vest_id}: {vest_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a pending_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the pending admin and its expiry ledger, if a transfer is open.
   * An expired proposal is still returned until it is replaced or cancelled.
   */
  pending_admin: (options?: MethodOptions) => Promise<AssembledTransaction<Option<PendingAdmin>>>

  /**
   * Construct and simulate a propose_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Proposes `new_admin` as the next admin. The current admin keeps full
   * rights until `new_admin` calls `accept_admin` before the expiry ledger.
   * A new proposal replaces any earlier pending one.
   *
   * # Errors
   *
   * - `ContractError::InvalidAdmin`
   * - `ContractError::ArithmeticOverflow`
   * - `ContractError::NotInitialized`
   * - `ContractError::Unauthorized`
   */
  propose_admin: ({admin, new_admin}: {admin: string, new_admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_admin_version transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Number of completed admin rotations. Starts at 0 and increases by one on
   * every successful `accept_admin` (#1385).
   */
  get_admin_version: (options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a get_vested_amount transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns total, claimed, and currently claimable amounts for a vest ID.
   *
   * # Errors
   *
   * - `ContractError::ArithmeticOverflow`
   * - `ContractError::VestNotFound`
   */
  get_vested_amount: ({vest_id}: {vest_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<VestedAmount>>>

  /**
   * Construct and simulate a cancel_admin_transfer transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Clears the pending proposal. Admin-only.
   *
   * # Authorization
   *
   * `admin` must authorize the call and must be the stored admin.
   *
   * # Errors
   *
   * - `ContractError::NoPendingAdmin`
   * - `ContractError::NotInitialized`
   * - `ContractError::Unauthorized`
   */
  cancel_admin_transfer: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a entries_nearing_expiry transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Monitoring view returning vesting entries for `address` whose estimated
   * expiry ledger is within `threshold` ledgers of the current ledger.
   */
  entries_nearing_expiry: ({address, threshold}: {address: string, threshold: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Array<ExpiryEntry>>>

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
      new ContractSpec([ "AAAAAAAAAJNQZXJtaXNzaW9ubGVzcyBUVEwgbWFpbnRlbmFuY2UgZW50cnlwb2ludDogZXh0ZW5kcyB2YWxpZCBwZXJzaXN0ZW50IGtleXMKd2l0aGluIFtgVkVTVElOR19QT0xJQ1kubWF4X2J1bXBgXSBhbmQgcmV0dXJucyB0aGUgY291bnQgb2YgZXh0ZW5kZWQga2V5cy4AAAAABGJ1bXAAAAABAAAAAAAAAARrZXlzAAAD6gAAB9AAAAAHRGF0YUtleQAAAAABAAAABA==",
        "AAAAAAAAAGBJbml0aWFsaXplcyB0aGUgdmVzdGluZyBjb250cmFjdCB3aXRoIGFuIGFkbWluLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGAAAAAEaW5pdAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAFtSZXR1cm5zIHRoZSBmdWxsIHZlc3Rpbmcgc2NoZWR1bGUgZm9yIGEgdmVzdCBJRC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpWZXN0Tm90Rm91bmRgAAAAAAhnZXRfdmVzdAAAAAEAAAAAAAAAB3Zlc3RfaWQAAAAABgAAAAEAAAPpAAAH0AAAAAxWZXN0U2NoZWR1bGUAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAADNSZXR1cm5zIHRoZSBjb250cmFjdCBhZG1pbiBhZGRyZXNzLCBpZiBpbml0aWFsaXplZC4AAAAACWdldF9hZG1pbgAAAAAAAAAAAAABAAAD6AAAABM=",
        "AAAAAAAAAQNDcmVhdGVzIGEgbmV3IHZlc3Rpbmcgc2NoZWR1bGUgZm9yIGEgY3JlYXRvciBrZXkgYWxsb2NhdGlvbi4gQWRtaW4tb25seS4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpOb3RJbml0aWFsaXplZGAKLSBgQ29udHJhY3RFcnJvcjo6Tm90UG9zaXRpdmVBbW91bnRgCi0gYENvbnRyYWN0RXJyb3I6OkludmFsaWREdXJhdGlvbmAKLSBgQ29udHJhY3RFcnJvcjo6SW52YWxpZENsaWZmYAotIGBDb250cmFjdEVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgAAAAAAtjcmVhdGVfdmVzdAAAAAAFAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAA1jbGlmZl9zZWNvbmRzAAAAAAAABgAAAAAAAAAQZHVyYXRpb25fc2Vjb25kcwAAAAYAAAABAAAD6QAAAAYAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAATtGaW5hbGl6ZXMgdGhlIHRyYW5zZmVyLiBPbmx5IHRoZSBwZW5kaW5nIGFkbWluIGNhbiBjYWxsIHRoaXMsIGFuZCBvbmx5CnVwIHRvIGFuZCBpbmNsdWRpbmcgdGhlIGV4cGlyeSBsZWRnZXIuCgojIEF1dGhvcml6YXRpb24KCmBuZXdfYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6Ok5vUGVuZGluZ0FkbWluYAotIGBDb250cmFjdEVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYENvbnRyYWN0RXJyb3I6OkFkbWluVHJhbnNmZXJFeHBpcmVkYAotIGBDb250cmFjdEVycm9yOjpOb3RJbml0aWFsaXplZGAAAAAADGFjY2VwdF9hZG1pbgAAAAEAAAAAAAAACW5ld19hZG1pbgAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAAS9DbGFpbXMgdW5sb2NrZWQgdmVzdGVkIHRva2VucyBmb3IgYSB2ZXN0IHNjaGVkdWxlLiBDYWxsYWJsZSBieSBiZW5lZmljaWFyeS4KCiMgQXV0aG9yaXphdGlvbgoKVGhlIHdhbGxldCBvZiB0aGUgdmVzdGluZyBzY2hlZHVsZSBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpWZXN0Tm90Rm91bmRgCi0gYENvbnRyYWN0RXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgQ29udHJhY3RFcnJvcjo6Q2xpZmZOb3RSZWFjaGVkYAotIGBDb250cmFjdEVycm9yOjpOb1Zlc3RlZFRva2Vuc2AAAAAADGNsYWltX3Zlc3RlZAAAAAEAAAAAAAAAB3Zlc3RfaWQAAAAABgAAAAEAAAPpAAAACwAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAJBSZXR1cm5zIHRoZSBwZW5kaW5nIGFkbWluIGFuZCBpdHMgZXhwaXJ5IGxlZGdlciwgaWYgYSB0cmFuc2ZlciBpcyBvcGVuLgpBbiBleHBpcmVkIHByb3Bvc2FsIGlzIHN0aWxsIHJldHVybmVkIHVudGlsIGl0IGlzIHJlcGxhY2VkIG9yIGNhbmNlbGxlZC4AAAANcGVuZGluZ19hZG1pbgAAAAAAAAAAAAABAAAD6AAAB9AAAAAMUGVuZGluZ0FkbWlu",
        "AAAAAAAAAVBQcm9wb3NlcyBgbmV3X2FkbWluYCBhcyB0aGUgbmV4dCBhZG1pbi4gVGhlIGN1cnJlbnQgYWRtaW4ga2VlcHMgZnVsbApyaWdodHMgdW50aWwgYG5ld19hZG1pbmAgY2FsbHMgYGFjY2VwdF9hZG1pbmAgYmVmb3JlIHRoZSBleHBpcnkgbGVkZ2VyLgpBIG5ldyBwcm9wb3NhbCByZXBsYWNlcyBhbnkgZWFybGllciBwZW5kaW5nIG9uZS4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpJbnZhbGlkQWRtaW5gCi0gYENvbnRyYWN0RXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgQ29udHJhY3RFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYENvbnRyYWN0RXJyb3I6OlVuYXV0aG9yaXplZGAAAAANcHJvcG9zZV9hZG1pbgAAAAAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAJbmV3X2FkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAQAAAAAAAAAAAAAAC1Zlc3RDbGFpbWVkAAAAAAUAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAABByZW1haW5pbmdfbG9ja2VkAAAACwAAAAAAAAAHdmVzdF9pZAAAAAAGAAAAAAAAAAZ3YWxsZXQAAAAAABM=",
        "AAAAAQAAAAAAAAAAAAAAC1Zlc3RDcmVhdGVkAAAAAAYAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAANY2xpZmZfc2Vjb25kcwAAAAAAAAYAAAAAAAAAEGR1cmF0aW9uX3NlY29uZHMAAAAGAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAB3Zlc3RfaWQAAAAABgAAAAAAAAAGd2FsbGV0AAAAAAAT",
        "AAAAAQAAADxBIHByb3Bvc2VkIGFkbWluIGFuZCB0aGUgbGFzdCBsZWRnZXIgYXQgd2hpY2ggaXQgbWF5IGFjY2VwdC4AAAAAAAAADFBlbmRpbmdBZG1pbgAAAAIAAAAAAAAAB2FkZHJlc3MAAAAAEwAAAAAAAAANZXhwaXJ5X2xlZGdlcgAAAAAAAAQ=",
        "AAAAAQAAAAAAAAAAAAAADFZlc3RlZEFtb3VudAAAAAMAAAAAAAAACWNsYWltYWJsZQAAAAAAAAsAAAAAAAAAB2NsYWltZWQAAAAACwAAAAAAAAAFdG90YWwAAAAAAAAL",
        "AAAAAQAAAAAAAAAAAAAADFZlc3RTY2hlZHVsZQAAAAgAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAOY2xhaW1lZF9hbW91bnQAAAAAAAsAAAAAAAAADWNsaWZmX3NlY29uZHMAAAAAAAAGAAAAAAAAABBkdXJhdGlvbl9zZWNvbmRzAAAABgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAA9zdGFydF90aW1lc3RhbXAAAAAABgAAAAAAAAAHdmVzdF9pZAAAAAAGAAAAAAAAAAZ3YWxsZXQAAAAAABM=",
        "AAAABAAAAAAAAAAAAAAADUNvbnRyYWN0RXJyb3IAAAAAAAANAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAAAxWZXN0Tm90Rm91bmQAAAAEAAAAAAAAAA9DbGlmZk5vdFJlYWNoZWQAAAAABQAAAAAAAAARTm90UG9zaXRpdmVBbW91bnQAAAAAAAAGAAAAAAAAAA9JbnZhbGlkRHVyYXRpb24AAAAABwAAAAAAAAAMSW52YWxpZENsaWZmAAAACAAAAAAAAAAOTm9WZXN0ZWRUb2tlbnMAAAAAAAkAAAAAAAAAEkFyaXRobWV0aWNPdmVyZmxvdwAAAAAACgAAAEVUaGUgcHJvcG9zZWQgYWRtaW4gaXMgdGhlIGN1cnJlbnQgYWRtaW4gb3IgYSB6ZXJvLWVxdWl2YWxlbnQgYWRkcmVzcy4AAAAAAAAMSW52YWxpZEFkbWluAAAACwAAACNUaGVyZSBpcyBubyBwZW5kaW5nIGFkbWluIHRyYW5zZmVyLgAAAAAOTm9QZW5kaW5nQWRtaW4AAAAAAAwAAAA6VGhlIHBlbmRpbmcgYWRtaW4gdHJhbnNmZXIgZXhwaXJlZCBiZWZvcmUgaXQgd2FzIGFjY2VwdGVkLgAAAAAAFEFkbWluVHJhbnNmZXJFeHBpcmVkAAAADQ==",
        "AAAAAAAAAHFOdW1iZXIgb2YgY29tcGxldGVkIGFkbWluIHJvdGF0aW9ucy4gU3RhcnRzIGF0IDAgYW5kIGluY3JlYXNlcyBieSBvbmUgb24KZXZlcnkgc3VjY2Vzc2Z1bCBgYWNjZXB0X2FkbWluYCAoIzEzODUpLgAAAAAAABFnZXRfYWRtaW5fdmVyc2lvbgAAAAAAAAAAAAABAAAABA==",
        "AAAAAAAAAJdSZXR1cm5zIHRvdGFsLCBjbGFpbWVkLCBhbmQgY3VycmVudGx5IGNsYWltYWJsZSBhbW91bnRzIGZvciBhIHZlc3QgSUQuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAotIGBDb250cmFjdEVycm9yOjpWZXN0Tm90Rm91bmRgAAAAABFnZXRfdmVzdGVkX2Ftb3VudAAAAAAAAAEAAAAAAAAAB3Zlc3RfaWQAAAAABgAAAAEAAAPpAAAH0AAAAAxWZXN0ZWRBbW91bnQAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAOdDbGVhcnMgdGhlIHBlbmRpbmcgcHJvcG9zYWwuIEFkbWluLW9ubHkuCgojIEF1dGhvcml6YXRpb24KCmBhZG1pbmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIG11c3QgYmUgdGhlIHN0b3JlZCBhZG1pbi4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpOb1BlbmRpbmdBZG1pbmAKLSBgQ29udHJhY3RFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYENvbnRyYWN0RXJyb3I6OlVuYXV0aG9yaXplZGAAAAAAFWNhbmNlbF9hZG1pbl90cmFuc2ZlcgAAAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAIpNb25pdG9yaW5nIHZpZXcgcmV0dXJuaW5nIHZlc3RpbmcgZW50cmllcyBmb3IgYGFkZHJlc3NgIHdob3NlIGVzdGltYXRlZApleHBpcnkgbGVkZ2VyIGlzIHdpdGhpbiBgdGhyZXNob2xkYCBsZWRnZXJzIG9mIHRoZSBjdXJyZW50IGxlZGdlci4AAAAAABZlbnRyaWVzX25lYXJpbmdfZXhwaXJ5AAAAAAACAAAAAAAAAAdhZGRyZXNzAAAAABMAAAAAAAAACXRocmVzaG9sZAAAAAAAAAQAAAABAAAD6gAAB9AAAAALRXhwaXJ5RW50cnkA",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    bump: this.txFromJSON<u32>,
        init: this.txFromJSON<Result<void>>,
        get_vest: this.txFromJSON<Result<VestSchedule>>,
        get_admin: this.txFromJSON<Option<string>>,
        create_vest: this.txFromJSON<Result<u64>>,
        accept_admin: this.txFromJSON<Result<void>>,
        claim_vested: this.txFromJSON<Result<i128>>,
        pending_admin: this.txFromJSON<Option<PendingAdmin>>,
        propose_admin: this.txFromJSON<Result<void>>,
        get_admin_version: this.txFromJSON<u32>,
        get_vested_amount: this.txFromJSON<Result<VestedAmount>>,
        cancel_admin_transfer: this.txFromJSON<Result<void>>,
        entries_nearing_expiry: this.txFromJSON<Array<ExpiryEntry>>
  }
}