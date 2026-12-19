// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: vesting-contract
// Interface SHA-256: a534d36028bf19edf242ebc57c1898cf2360afeb1c892280e19f4af8806a214d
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
 * Storage keys for the vesting contract.
 * 
 * Defined locally (rather than re-exported from `common::keys`) so the
 * generated TypeScript bindings include this type, which appears in the
 * public `bump` entrypoint signature. Variant names and order match
 * `common::keys::vesting_contract::DataKey`, so storage encoding is
 * unchanged.
 */
export type DataKey = {tag: "Admin", values: void} | {tag: "PendingAdmin", values: void} | {tag: "NextVestId", values: void} | {tag: "Vest", values: readonly [u64]} | {tag: "VestBumpedAt", values: readonly [u64]};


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
   */
  init: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_vest transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the full vesting schedule for a vest ID.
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
   */
  create_vest: ({wallet, key_id, amount, cliff_seconds, duration_seconds}: {wallet: string, key_id: string, amount: i128, cliff_seconds: u64, duration_seconds: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a accept_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Finalizes the transfer. Only the pending admin can call this, and only
   * up to and including the expiry ledger.
   */
  accept_admin: ({new_admin}: {new_admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a claim_vested transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Claims unlocked vested tokens for a vest schedule. Callable by beneficiary.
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
   */
  propose_admin: ({admin, new_admin}: {admin: string, new_admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_vested_amount transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns total, claimed, and currently claimable amounts for a vest ID.
   */
  get_vested_amount: ({vest_id}: {vest_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<VestedAmount>>>

  /**
   * Construct and simulate a cancel_admin_transfer transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Clears the pending proposal. Admin-only.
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
        "AAAAAAAAAC9Jbml0aWFsaXplcyB0aGUgdmVzdGluZyBjb250cmFjdCB3aXRoIGFuIGFkbWluLgAAAAAEaW5pdAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAADBSZXR1cm5zIHRoZSBmdWxsIHZlc3Rpbmcgc2NoZWR1bGUgZm9yIGEgdmVzdCBJRC4AAAAIZ2V0X3Zlc3QAAAABAAAAAAAAAAd2ZXN0X2lkAAAAAAYAAAABAAAD6QAAB9AAAAAMVmVzdFNjaGVkdWxlAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAADNSZXR1cm5zIHRoZSBjb250cmFjdCBhZG1pbiBhZGRyZXNzLCBpZiBpbml0aWFsaXplZC4AAAAACWdldF9hZG1pbgAAAAAAAAAAAAABAAAD6AAAABM=",
        "AAAAAgAAAUFTdG9yYWdlIGtleXMgZm9yIHRoZSB2ZXN0aW5nIGNvbnRyYWN0LgoKRGVmaW5lZCBsb2NhbGx5IChyYXRoZXIgdGhhbiByZS1leHBvcnRlZCBmcm9tIGBjb21tb246OmtleXNgKSBzbyB0aGUKZ2VuZXJhdGVkIFR5cGVTY3JpcHQgYmluZGluZ3MgaW5jbHVkZSB0aGlzIHR5cGUsIHdoaWNoIGFwcGVhcnMgaW4gdGhlCnB1YmxpYyBgYnVtcGAgZW50cnlwb2ludCBzaWduYXR1cmUuIFZhcmlhbnQgbmFtZXMgYW5kIG9yZGVyIG1hdGNoCmBjb21tb246OmtleXM6OnZlc3RpbmdfY29udHJhY3Q6OkRhdGFLZXlgLCBzbyBzdG9yYWdlIGVuY29kaW5nIGlzCnVuY2hhbmdlZC4AAAAAAAAAAAAAB0RhdGFLZXkAAAAABQAAAAAAAAAAAAAABUFkbWluAAAAAAAAAAAAAAAAAAAMUGVuZGluZ0FkbWluAAAAAAAAAAAAAAAKTmV4dFZlc3RJZAAAAAAAAQAAAAAAAAAEVmVzdAAAAAEAAAAGAAAAAQAAAAAAAAAMVmVzdEJ1bXBlZEF0AAAAAQAAAAY=",
        "AAAAAAAAAEhDcmVhdGVzIGEgbmV3IHZlc3Rpbmcgc2NoZWR1bGUgZm9yIGEgY3JlYXRvciBrZXkgYWxsb2NhdGlvbi4gQWRtaW4tb25seS4AAAALY3JlYXRlX3Zlc3QAAAAABQAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAANY2xpZmZfc2Vjb25kcwAAAAAAAAYAAAAAAAAAEGR1cmF0aW9uX3NlY29uZHMAAAAGAAAAAQAAA+kAAAAGAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAAG1GaW5hbGl6ZXMgdGhlIHRyYW5zZmVyLiBPbmx5IHRoZSBwZW5kaW5nIGFkbWluIGNhbiBjYWxsIHRoaXMsIGFuZCBvbmx5CnVwIHRvIGFuZCBpbmNsdWRpbmcgdGhlIGV4cGlyeSBsZWRnZXIuAAAAAAAADGFjY2VwdF9hZG1pbgAAAAEAAAAAAAAACW5ld19hZG1pbgAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAAEtDbGFpbXMgdW5sb2NrZWQgdmVzdGVkIHRva2VucyBmb3IgYSB2ZXN0IHNjaGVkdWxlLiBDYWxsYWJsZSBieSBiZW5lZmljaWFyeS4AAAAADGNsYWltX3Zlc3RlZAAAAAEAAAAAAAAAB3Zlc3RfaWQAAAAABgAAAAEAAAPpAAAACwAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAJBSZXR1cm5zIHRoZSBwZW5kaW5nIGFkbWluIGFuZCBpdHMgZXhwaXJ5IGxlZGdlciwgaWYgYSB0cmFuc2ZlciBpcyBvcGVuLgpBbiBleHBpcmVkIHByb3Bvc2FsIGlzIHN0aWxsIHJldHVybmVkIHVudGlsIGl0IGlzIHJlcGxhY2VkIG9yIGNhbmNlbGxlZC4AAAANcGVuZGluZ19hZG1pbgAAAAAAAAAAAAABAAAD6AAAB9AAAAAMUGVuZGluZ0FkbWlu",
        "AAAAAAAAAL1Qcm9wb3NlcyBgbmV3X2FkbWluYCBhcyB0aGUgbmV4dCBhZG1pbi4gVGhlIGN1cnJlbnQgYWRtaW4ga2VlcHMgZnVsbApyaWdodHMgdW50aWwgYG5ld19hZG1pbmAgY2FsbHMgYGFjY2VwdF9hZG1pbmAgYmVmb3JlIHRoZSBleHBpcnkgbGVkZ2VyLgpBIG5ldyBwcm9wb3NhbCByZXBsYWNlcyBhbnkgZWFybGllciBwZW5kaW5nIG9uZS4AAAAAAAANcHJvcG9zZV9hZG1pbgAAAAAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAJbmV3X2FkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAQAAAAAAAAAAAAAAC1Zlc3RDbGFpbWVkAAAAAAUAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAABByZW1haW5pbmdfbG9ja2VkAAAACwAAAAAAAAAHdmVzdF9pZAAAAAAGAAAAAAAAAAZ3YWxsZXQAAAAAABM=",
        "AAAAAQAAAAAAAAAAAAAAC1Zlc3RDcmVhdGVkAAAAAAYAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAANY2xpZmZfc2Vjb25kcwAAAAAAAAYAAAAAAAAAEGR1cmF0aW9uX3NlY29uZHMAAAAGAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAB3Zlc3RfaWQAAAAABgAAAAAAAAAGd2FsbGV0AAAAAAAT",
        "AAAAAQAAADxBIHByb3Bvc2VkIGFkbWluIGFuZCB0aGUgbGFzdCBsZWRnZXIgYXQgd2hpY2ggaXQgbWF5IGFjY2VwdC4AAAAAAAAADFBlbmRpbmdBZG1pbgAAAAIAAAAAAAAAB2FkZHJlc3MAAAAAEwAAAAAAAAANZXhwaXJ5X2xlZGdlcgAAAAAAAAQ=",
        "AAAAAQAAAAAAAAAAAAAADFZlc3RlZEFtb3VudAAAAAMAAAAAAAAACWNsYWltYWJsZQAAAAAAAAsAAAAAAAAAB2NsYWltZWQAAAAACwAAAAAAAAAFdG90YWwAAAAAAAAL",
        "AAAAAQAAAAAAAAAAAAAADFZlc3RTY2hlZHVsZQAAAAgAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAOY2xhaW1lZF9hbW91bnQAAAAAAAsAAAAAAAAADWNsaWZmX3NlY29uZHMAAAAAAAAGAAAAAAAAABBkdXJhdGlvbl9zZWNvbmRzAAAABgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAA9zdGFydF90aW1lc3RhbXAAAAAABgAAAAAAAAAHdmVzdF9pZAAAAAAGAAAAAAAAAAZ3YWxsZXQAAAAAABM=",
        "AAAABAAAAAAAAAAAAAAADUNvbnRyYWN0RXJyb3IAAAAAAAANAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAAAxWZXN0Tm90Rm91bmQAAAAEAAAAAAAAAA9DbGlmZk5vdFJlYWNoZWQAAAAABQAAAAAAAAARTm90UG9zaXRpdmVBbW91bnQAAAAAAAAGAAAAAAAAAA9JbnZhbGlkRHVyYXRpb24AAAAABwAAAAAAAAAMSW52YWxpZENsaWZmAAAACAAAAAAAAAAOTm9WZXN0ZWRUb2tlbnMAAAAAAAkAAAAAAAAAEkFyaXRobWV0aWNPdmVyZmxvdwAAAAAACgAAAEVUaGUgcHJvcG9zZWQgYWRtaW4gaXMgdGhlIGN1cnJlbnQgYWRtaW4gb3IgYSB6ZXJvLWVxdWl2YWxlbnQgYWRkcmVzcy4AAAAAAAAMSW52YWxpZEFkbWluAAAACwAAACNUaGVyZSBpcyBubyBwZW5kaW5nIGFkbWluIHRyYW5zZmVyLgAAAAAOTm9QZW5kaW5nQWRtaW4AAAAAAAwAAAA6VGhlIHBlbmRpbmcgYWRtaW4gdHJhbnNmZXIgZXhwaXJlZCBiZWZvcmUgaXQgd2FzIGFjY2VwdGVkLgAAAAAAFEFkbWluVHJhbnNmZXJFeHBpcmVkAAAADQ==",
        "AAAAAAAAAEZSZXR1cm5zIHRvdGFsLCBjbGFpbWVkLCBhbmQgY3VycmVudGx5IGNsYWltYWJsZSBhbW91bnRzIGZvciBhIHZlc3QgSUQuAAAAAAARZ2V0X3Zlc3RlZF9hbW91bnQAAAAAAAABAAAAAAAAAAd2ZXN0X2lkAAAAAAYAAAABAAAD6QAAB9AAAAAMVmVzdGVkQW1vdW50AAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAAChDbGVhcnMgdGhlIHBlbmRpbmcgcHJvcG9zYWwuIEFkbWluLW9ubHkuAAAAFWNhbmNlbF9hZG1pbl90cmFuc2ZlcgAAAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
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
        get_vested_amount: this.txFromJSON<Result<VestedAmount>>,
        cancel_admin_transfer: this.txFromJSON<Result<void>>,
        entries_nearing_expiry: this.txFromJSON<Array<ExpiryEntry>>
  }
}