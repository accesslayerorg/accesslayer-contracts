// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: holder-milestones
// Interface SHA-256: ac8c1107de7f0826932f1bd4576debbcbb0cdba9aa419c12cacc9434788fdd85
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




export type DataKey = {tag: "Admin", values: void} | {tag: "Schedule", values: readonly [string]} | {tag: "HoldingRecord", values: readonly [string, string]};


/**
 * A single milestone definition: required holding duration and reward amount.
 */
export interface Milestone {
  /**
 * Seconds of continuous holding required to unlock this milestone.
 */
duration_secs: u64;
  /**
 * Reward token amount distributed when this milestone is claimed.
 */
reward_amount: i128;
}

/**
 * Contract error variants.
 * 
 * **IMPORTANT**: append only — never insert or reorder. Discriminants are ABI.
 */
export const ContractError = {
  /**
   * Admin address has not been set.
   */
  1: {message:"AdminNotSet"},
  /**
   * Caller is not the admin.
   */
  2: {message:"Unauthorised"},
  /**
   * milestone_index is ≥ MILESTONE_COUNT.
   */
  3: {message:"InvalidMilestoneIndex"},
  /**
   * The milestone schedule for this key has not been configured.
   */
  4: {message:"ScheduleNotFound"},
  /**
   * The holder has no recorded entry timestamp for this key.
   */
  5: {message:"HoldingNotStarted"},
  /**
   * The holder has not yet held for the required duration.
   */
  6: {message:"DurationNotMet"},
  /**
   * This milestone has already been claimed by the wallet.
   */
  7: {message:"AlreadyClaimed"},
  /**
   * Arithmetic overflow.
   */
  8: {message:"Overflow"},
  /**
   * A milestone schedule with invalid durations was supplied (must be strictly ascending).
   */
  9: {message:"InvalidSchedule"}
}


/**
 * Per-wallet holding state for a specific key.
 */
export interface HoldingRecord {
  /**
 * Bitmask of claimed milestones. Bit `i` set ⟹ milestone `i` claimed.
 * Supports up to 32 milestones; MILESTONE_COUNT = 4 uses bits 0–3.
 */
claimed_mask: u32;
  /**
 * Ledger timestamp when this wallet first purchased (or re-entered after a full exit).
 */
entry_timestamp: u64;
}


/**
 * Per-milestone status returned by `get_milestone_status`.
 */
export interface MilestoneStatus {
  /**
 * True if the holding duration has been met and the milestone is claimable
 * (only meaningful when `claimed` is false).
 */
claimable: boolean;
  /**
 * True if the wallet has already claimed this milestone.
 */
claimed: boolean;
  duration_secs: u64;
  milestone_index: u32;
  reward_amount: i128;
}


/**
 * Full milestone schedule for one key (always exactly MILESTONE_COUNT entries).
 */
export interface MilestoneSchedule {
  milestones: Array<Milestone>;
}


/**
 * Full status view returned by `get_milestone_status`.
 */
export interface MilestoneStatusView {
  /**
 * Seconds the wallet has held continuously (0 if no holding record).
 */
held_secs: u64;
  key_id: string;
  milestones: Array<MilestoneStatus>;
  wallet: string;
}


/**
 * Stable payload for the `MilestoneRewardClaimed` event.
 * 
 * Topics: `(MILESTONE_REWARD_CLAIMED_NAME, wallet, key_id)`
 * Data:   `MilestoneRewardClaimedEvent`
 */
export interface MilestoneRewardClaimedEvent {
  /**
 * Reward amount distributed to the holder.
 */
amount: i128;
  key_id: string;
  /**
 * Zero-based index into the milestone schedule (0 = 30d, 1 = 90d, …).
 */
milestone_index: u32;
  wallet: string;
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
   * Construct and simulate a set_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Set the protocol admin. First call is open; subsequent calls require
   * the existing admin to authorise.
   */
  set_admin: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a record_exit transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Reset a wallet's holding record for a key (called on full exit).
   * 
   * Clears the entry timestamp so that re-entry starts a fresh holding clock.
   * Claimed milestone bits are preserved in the cleared record so callers can
   * audit historical claims, but `entry_timestamp` is set to 0 to signal
   * no active position.
   */
  record_exit: ({wallet, key_id}: {wallet: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a record_entry transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Record a wallet's entry into a key position.
   * 
   * Called by authorised trading contracts (e.g. creator-keys) when a holder
   * buys their first key. Has no effect if the wallet already has an active record.
   */
  record_entry: ({wallet, key_id}: {wallet: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a set_custom_schedule transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configure an arbitrary four-milestone schedule for `key_id`.
   * 
   * Durations must be strictly ascending; all reward amounts must be > 0.
   */
  set_custom_schedule: ({admin, key_id, milestones}: {admin: string, key_id: string, milestones: Array<Milestone>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_milestone_status transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the full milestone status for `(wallet, key_id)`.
   * 
   * `held_secs` is 0 when the wallet has no active position.
   * Each `MilestoneStatus` entry reflects the current claimed/claimable state.
   */
  get_milestone_status: ({wallet, key_id}: {wallet: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<MilestoneStatusView>>>

  /**
   * Construct and simulate a claim_milestone_reward transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Claim the reward for `milestone_index` on `key_id`.
   * 
   * Requirements:
   * - A schedule must be configured for `key_id`.
   * - The wallet must have an active holding record (entry_timestamp > 0).
   * - The wallet must have held for at least `milestone.duration_secs`.
   * - The milestone must not have been claimed already.
   * 
   * Emits [`events::MilestoneRewardClaimedEvent`].
   */
  claim_milestone_reward: ({wallet, key_id, milestone_index}: {wallet: string, key_id: string, milestone_index: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_milestone_schedule transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read the current milestone schedule for `key_id`.
   */
  get_milestone_schedule: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<MilestoneSchedule>>>

  /**
   * Construct and simulate a set_milestone_schedule transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configure the default 30/90/180/365-day schedule for `key_id`.
   * 
   * `rewards` must contain exactly four positive amounts in ascending-duration order.
   */
  set_milestone_schedule: ({admin, key_id, reward_30d, reward_90d, reward_180d, reward_365d}: {admin: string, key_id: string, reward_30d: i128, reward_90d: i128, reward_180d: i128, reward_365d: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAGVTZXQgdGhlIHByb3RvY29sIGFkbWluLiBGaXJzdCBjYWxsIGlzIG9wZW47IHN1YnNlcXVlbnQgY2FsbHMgcmVxdWlyZQp0aGUgZXhpc3RpbmcgYWRtaW4gdG8gYXV0aG9yaXNlLgAAAAAAAAlzZXRfYWRtaW4AAAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAA",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAAAwAAAAAAAAAPUHJvdG9jb2wgYWRtaW4uAAAAAAVBZG1pbgAAAAAAAAEAAAA6TWlsZXN0b25lIHNjaGVkdWxlIGZvciBhIGtleTogYERhdGFLZXk6OlNjaGVkdWxlKGtleV9pZClgLgAAAAAACFNjaGVkdWxlAAAAAQAAABMAAAABAAAARFBlci13YWxsZXQgaG9sZGluZyByZWNvcmQ6IGBEYXRhS2V5OjpIb2xkaW5nUmVjb3JkKHdhbGxldCwga2V5X2lkKWAuAAAADUhvbGRpbmdSZWNvcmQAAAAAAAACAAAAEwAAABM=",
        "AAAAAAAAAS5SZXNldCBhIHdhbGxldCdzIGhvbGRpbmcgcmVjb3JkIGZvciBhIGtleSAoY2FsbGVkIG9uIGZ1bGwgZXhpdCkuCgpDbGVhcnMgdGhlIGVudHJ5IHRpbWVzdGFtcCBzbyB0aGF0IHJlLWVudHJ5IHN0YXJ0cyBhIGZyZXNoIGhvbGRpbmcgY2xvY2suCkNsYWltZWQgbWlsZXN0b25lIGJpdHMgYXJlIHByZXNlcnZlZCBpbiB0aGUgY2xlYXJlZCByZWNvcmQgc28gY2FsbGVycyBjYW4KYXVkaXQgaGlzdG9yaWNhbCBjbGFpbXMsIGJ1dCBgZW50cnlfdGltZXN0YW1wYCBpcyBzZXQgdG8gMCB0byBzaWduYWwKbm8gYWN0aXZlIHBvc2l0aW9uLgAAAAAAC3JlY29yZF9leGl0AAAAAAIAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAA==",
        "AAAAAQAAAEtBIHNpbmdsZSBtaWxlc3RvbmUgZGVmaW5pdGlvbjogcmVxdWlyZWQgaG9sZGluZyBkdXJhdGlvbiBhbmQgcmV3YXJkIGFtb3VudC4AAAAAAAAAAAlNaWxlc3RvbmUAAAAAAAACAAAAQFNlY29uZHMgb2YgY29udGludW91cyBob2xkaW5nIHJlcXVpcmVkIHRvIHVubG9jayB0aGlzIG1pbGVzdG9uZS4AAAANZHVyYXRpb25fc2VjcwAAAAAAAAYAAAA/UmV3YXJkIHRva2VuIGFtb3VudCBkaXN0cmlidXRlZCB3aGVuIHRoaXMgbWlsZXN0b25lIGlzIGNsYWltZWQuAAAAAA1yZXdhcmRfYW1vdW50AAAAAAAACw==",
        "AAAAAAAAAMZSZWNvcmQgYSB3YWxsZXQncyBlbnRyeSBpbnRvIGEga2V5IHBvc2l0aW9uLgoKQ2FsbGVkIGJ5IGF1dGhvcmlzZWQgdHJhZGluZyBjb250cmFjdHMgKGUuZy4gY3JlYXRvci1rZXlzKSB3aGVuIGEgaG9sZGVyCmJ1eXMgdGhlaXIgZmlyc3Qga2V5LiBIYXMgbm8gZWZmZWN0IGlmIHRoZSB3YWxsZXQgYWxyZWFkeSBoYXMgYW4gYWN0aXZlIHJlY29yZC4AAAAAAAxyZWNvcmRfZW50cnkAAAACAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAA=",
        "AAAABAAAAGhDb250cmFjdCBlcnJvciB2YXJpYW50cy4KCioqSU1QT1JUQU5UKio6IGFwcGVuZCBvbmx5IOKAlCBuZXZlciBpbnNlcnQgb3IgcmVvcmRlci4gRGlzY3JpbWluYW50cyBhcmUgQUJJLgAAAAAAAAANQ29udHJhY3RFcnJvcgAAAAAAAAkAAAAfQWRtaW4gYWRkcmVzcyBoYXMgbm90IGJlZW4gc2V0LgAAAAALQWRtaW5Ob3RTZXQAAAAAAQAAABhDYWxsZXIgaXMgbm90IHRoZSBhZG1pbi4AAAAMVW5hdXRob3Jpc2VkAAAAAgAAACdtaWxlc3RvbmVfaW5kZXggaXMg4omlIE1JTEVTVE9ORV9DT1VOVC4AAAAAFUludmFsaWRNaWxlc3RvbmVJbmRleAAAAAAAAAMAAAA8VGhlIG1pbGVzdG9uZSBzY2hlZHVsZSBmb3IgdGhpcyBrZXkgaGFzIG5vdCBiZWVuIGNvbmZpZ3VyZWQuAAAAEFNjaGVkdWxlTm90Rm91bmQAAAAEAAAAOFRoZSBob2xkZXIgaGFzIG5vIHJlY29yZGVkIGVudHJ5IHRpbWVzdGFtcCBmb3IgdGhpcyBrZXkuAAAAEUhvbGRpbmdOb3RTdGFydGVkAAAAAAAABQAAADZUaGUgaG9sZGVyIGhhcyBub3QgeWV0IGhlbGQgZm9yIHRoZSByZXF1aXJlZCBkdXJhdGlvbi4AAAAAAA5EdXJhdGlvbk5vdE1ldAAAAAAABgAAADZUaGlzIG1pbGVzdG9uZSBoYXMgYWxyZWFkeSBiZWVuIGNsYWltZWQgYnkgdGhlIHdhbGxldC4AAAAAAA5BbHJlYWR5Q2xhaW1lZAAAAAAABwAAABRBcml0aG1ldGljIG92ZXJmbG93LgAAAAhPdmVyZmxvdwAAAAgAAABWQSBtaWxlc3RvbmUgc2NoZWR1bGUgd2l0aCBpbnZhbGlkIGR1cmF0aW9ucyB3YXMgc3VwcGxpZWQgKG11c3QgYmUgc3RyaWN0bHkgYXNjZW5kaW5nKS4AAAAAAA9JbnZhbGlkU2NoZWR1bGUAAAAACQ==",
        "AAAAAQAAACxQZXItd2FsbGV0IGhvbGRpbmcgc3RhdGUgZm9yIGEgc3BlY2lmaWMga2V5LgAAAAAAAAANSG9sZGluZ1JlY29yZAAAAAAAAAIAAACIQml0bWFzayBvZiBjbGFpbWVkIG1pbGVzdG9uZXMuIEJpdCBgaWAgc2V0IOKfuSBtaWxlc3RvbmUgYGlgIGNsYWltZWQuClN1cHBvcnRzIHVwIHRvIDMyIG1pbGVzdG9uZXM7IE1JTEVTVE9ORV9DT1VOVCA9IDQgdXNlcyBiaXRzIDDigJMzLgAAAAxjbGFpbWVkX21hc2sAAAAEAAAAVExlZGdlciB0aW1lc3RhbXAgd2hlbiB0aGlzIHdhbGxldCBmaXJzdCBwdXJjaGFzZWQgKG9yIHJlLWVudGVyZWQgYWZ0ZXIgYSBmdWxsIGV4aXQpLgAAAA9lbnRyeV90aW1lc3RhbXAAAAAABg==",
        "AAAAAQAAADhQZXItbWlsZXN0b25lIHN0YXR1cyByZXR1cm5lZCBieSBgZ2V0X21pbGVzdG9uZV9zdGF0dXNgLgAAAAAAAAAPTWlsZXN0b25lU3RhdHVzAAAAAAUAAABzVHJ1ZSBpZiB0aGUgaG9sZGluZyBkdXJhdGlvbiBoYXMgYmVlbiBtZXQgYW5kIHRoZSBtaWxlc3RvbmUgaXMgY2xhaW1hYmxlCihvbmx5IG1lYW5pbmdmdWwgd2hlbiBgY2xhaW1lZGAgaXMgZmFsc2UpLgAAAAAJY2xhaW1hYmxlAAAAAAAAAQAAADZUcnVlIGlmIHRoZSB3YWxsZXQgaGFzIGFscmVhZHkgY2xhaW1lZCB0aGlzIG1pbGVzdG9uZS4AAAAAAAdjbGFpbWVkAAAAAAEAAAAAAAAADWR1cmF0aW9uX3NlY3MAAAAAAAAGAAAAAAAAAA9taWxlc3RvbmVfaW5kZXgAAAAABAAAAAAAAAANcmV3YXJkX2Ftb3VudAAAAAAAAAs=",
        "AAAAAAAAAINDb25maWd1cmUgYW4gYXJiaXRyYXJ5IGZvdXItbWlsZXN0b25lIHNjaGVkdWxlIGZvciBga2V5X2lkYC4KCkR1cmF0aW9ucyBtdXN0IGJlIHN0cmljdGx5IGFzY2VuZGluZzsgYWxsIHJld2FyZCBhbW91bnRzIG11c3QgYmUgPiAwLgAAAAATc2V0X2N1c3RvbV9zY2hlZHVsZQAAAAADAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAKbWlsZXN0b25lcwAAAAAD6gAAB9AAAAAJTWlsZXN0b25lAAAAAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAQAAAE1GdWxsIG1pbGVzdG9uZSBzY2hlZHVsZSBmb3Igb25lIGtleSAoYWx3YXlzIGV4YWN0bHkgTUlMRVNUT05FX0NPVU5UIGVudHJpZXMpLgAAAAAAAAAAAAARTWlsZXN0b25lU2NoZWR1bGUAAAAAAAABAAAAAAAAAAptaWxlc3RvbmVzAAAAAAPqAAAH0AAAAAlNaWxlc3RvbmUAAAA=",
        "AAAAAAAAAL1SZXR1cm4gdGhlIGZ1bGwgbWlsZXN0b25lIHN0YXR1cyBmb3IgYCh3YWxsZXQsIGtleV9pZClgLgoKYGhlbGRfc2Vjc2AgaXMgMCB3aGVuIHRoZSB3YWxsZXQgaGFzIG5vIGFjdGl2ZSBwb3NpdGlvbi4KRWFjaCBgTWlsZXN0b25lU3RhdHVzYCBlbnRyeSByZWZsZWN0cyB0aGUgY3VycmVudCBjbGFpbWVkL2NsYWltYWJsZSBzdGF0ZS4AAAAAAAAUZ2V0X21pbGVzdG9uZV9zdGF0dXMAAAACAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAPpAAAH0AAAABNNaWxlc3RvbmVTdGF0dXNWaWV3AAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAQAAADRGdWxsIHN0YXR1cyB2aWV3IHJldHVybmVkIGJ5IGBnZXRfbWlsZXN0b25lX3N0YXR1c2AuAAAAAAAAABNNaWxlc3RvbmVTdGF0dXNWaWV3AAAAAAQAAABCU2Vjb25kcyB0aGUgd2FsbGV0IGhhcyBoZWxkIGNvbnRpbnVvdXNseSAoMCBpZiBubyBob2xkaW5nIHJlY29yZCkuAAAAAAAJaGVsZF9zZWNzAAAAAAAABgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAptaWxlc3RvbmVzAAAAAAPqAAAH0AAAAA9NaWxlc3RvbmVTdGF0dXMAAAAAAAAAAAZ3YWxsZXQAAAAAABM=",
        "AAAAAAAAAV9DbGFpbSB0aGUgcmV3YXJkIGZvciBgbWlsZXN0b25lX2luZGV4YCBvbiBga2V5X2lkYC4KClJlcXVpcmVtZW50czoKLSBBIHNjaGVkdWxlIG11c3QgYmUgY29uZmlndXJlZCBmb3IgYGtleV9pZGAuCi0gVGhlIHdhbGxldCBtdXN0IGhhdmUgYW4gYWN0aXZlIGhvbGRpbmcgcmVjb3JkIChlbnRyeV90aW1lc3RhbXAgPiAwKS4KLSBUaGUgd2FsbGV0IG11c3QgaGF2ZSBoZWxkIGZvciBhdCBsZWFzdCBgbWlsZXN0b25lLmR1cmF0aW9uX3NlY3NgLgotIFRoZSBtaWxlc3RvbmUgbXVzdCBub3QgaGF2ZSBiZWVuIGNsYWltZWQgYWxyZWFkeS4KCkVtaXRzIFtgZXZlbnRzOjpNaWxlc3RvbmVSZXdhcmRDbGFpbWVkRXZlbnRgXS4AAAAAFmNsYWltX21pbGVzdG9uZV9yZXdhcmQAAAAAAAMAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAA9taWxlc3RvbmVfaW5kZXgAAAAABAAAAAEAAAPpAAAACwAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAADFSZWFkIHRoZSBjdXJyZW50IG1pbGVzdG9uZSBzY2hlZHVsZSBmb3IgYGtleV9pZGAuAAAAAAAAFmdldF9taWxlc3RvbmVfc2NoZWR1bGUAAAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAPoAAAH0AAAABFNaWxlc3RvbmVTY2hlZHVsZQAAAA==",
        "AAAAAAAAAJFDb25maWd1cmUgdGhlIGRlZmF1bHQgMzAvOTAvMTgwLzM2NS1kYXkgc2NoZWR1bGUgZm9yIGBrZXlfaWRgLgoKYHJld2FyZHNgIG11c3QgY29udGFpbiBleGFjdGx5IGZvdXIgcG9zaXRpdmUgYW1vdW50cyBpbiBhc2NlbmRpbmctZHVyYXRpb24gb3JkZXIuAAAAAAAAFnNldF9taWxlc3RvbmVfc2NoZWR1bGUAAAAAAAYAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAApyZXdhcmRfMzBkAAAAAAALAAAAAAAAAApyZXdhcmRfOTBkAAAAAAALAAAAAAAAAAtyZXdhcmRfMTgwZAAAAAALAAAAAAAAAAtyZXdhcmRfMzY1ZAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAQAAAJdTdGFibGUgcGF5bG9hZCBmb3IgdGhlIGBNaWxlc3RvbmVSZXdhcmRDbGFpbWVkYCBldmVudC4KClRvcGljczogYChNSUxFU1RPTkVfUkVXQVJEX0NMQUlNRURfTkFNRSwgd2FsbGV0LCBrZXlfaWQpYApEYXRhOiAgIGBNaWxlc3RvbmVSZXdhcmRDbGFpbWVkRXZlbnRgAAAAAAAAAAAbTWlsZXN0b25lUmV3YXJkQ2xhaW1lZEV2ZW50AAAAAAQAAAAoUmV3YXJkIGFtb3VudCBkaXN0cmlidXRlZCB0byB0aGUgaG9sZGVyLgAAAAZhbW91bnQAAAAAAAsAAAAAAAAABmtleV9pZAAAAAAAEwAAAEVaZXJvLWJhc2VkIGluZGV4IGludG8gdGhlIG1pbGVzdG9uZSBzY2hlZHVsZSAoMCA9IDMwZCwgMSA9IDkwZCwg4oCmKS4AAAAAAAAPbWlsZXN0b25lX2luZGV4AAAAAAQAAAAAAAAABndhbGxldAAAAAAAEw==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    set_admin: this.txFromJSON<null>,
        record_exit: this.txFromJSON<null>,
        record_entry: this.txFromJSON<null>,
        set_custom_schedule: this.txFromJSON<Result<void>>,
        get_milestone_status: this.txFromJSON<Result<MilestoneStatusView>>,
        claim_milestone_reward: this.txFromJSON<Result<i128>>,
        get_milestone_schedule: this.txFromJSON<Option<MilestoneSchedule>>,
        set_milestone_schedule: this.txFromJSON<Result<void>>
  }
}