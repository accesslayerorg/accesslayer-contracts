// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: bounty-board
// Interface SHA-256: 6b79a178ea5f2f4f95b2a392e35cb8cc8092325c51c0e8703e3b38d696b310f0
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





export interface Bounty {
  bounty_id: u64;
  creator: string;
  deadline_ledger: u32;
  key_id: string;
  max_winners: u32;
  paid: i128;
  reclaimed: boolean;
  reward: i128;
  reward_token: string;
  winners: u32;
}


/**
 * Contract-wide configuration. A zero `min_holder_balance` disables holder
 * gating; a positive value requires every worker to hold at least that many
 * `key_id` keys when submitting.
 */
export interface Config {
  creator_keys: string;
  min_holder_balance: u32;
  reward_token: string;
}


export interface Submission {
  active: boolean;
  awarded: boolean;
  proof_hash: Buffer;
  worker: string;
}

/**
 * Contract error variants. Append only — discriminants are ABI.
 */
export const ContractError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"InvalidReward"},
  5: {message:"InvalidMaxWinners"},
  6: {message:"InvalidDeadline"},
  7: {message:"BountyNotFound"},
  8: {message:"DeadlinePassed"},
  9: {message:"DeadlineNotReached"},
  10: {message:"NotAHolder"},
  11: {message:"AlreadyActiveSubmission"},
  12: {message:"SubmissionNotFound"},
  13: {message:"NoActiveSubmission"},
  14: {message:"MaxWinnersReached"},
  15: {message:"AlreadyReclaimed"},
  16: {message:"Overflow"},
  17: {message:"UnsupportedToken"}
}


export interface BountyPostedEvent {
  bounty_id: u64;
  creator: string;
  deadline_ledger: u32;
  key_id: string;
  max_winners: u32;
  reward: i128;
}


export interface BountyAwardedEvent {
  amount: i128;
  bounty_id: u64;
  winners: u32;
  worker: string;
}


export interface SubmissionMadeEvent {
  bounty_id: u64;
  proof_hash: Buffer;
  worker: string;
}


export interface BountyReclaimedEvent {
  amount: i128;
  bounty_id: u64;
  creator: string;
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
   * Construct and simulate a init transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets the reward token, creator-keys address and holder threshold.
   * Requires a positive `max_winners` and a future `deadline_ledger` at
   * posting time. A zero holder threshold disables gating.
   *
   * # Errors
   *
   * - `ContractError::AlreadyInitialized`
   */
  init: ({reward_token, creator_keys, min_holder_balance}: {reward_token: string, creator_keys: string, min_holder_balance: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a award transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Awards `reward / max_winners` to an active submission. Only the bounty
   * creator may award, and no more than `max_winners` workers can be paid.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::Unauthorized`
   * - `ContractError::AlreadyReclaimed`
   * - `ContractError::DeadlinePassed`
   * - `ContractError::MaxWinnersReached`
   * - `ContractError::NoActiveSubmission`
   * - `ContractError::Overflow`
   * - `ContractError::BountyNotFound`
   * - `ContractError::SubmissionNotFound`
   * - `ContractError::UnsupportedToken`
   */
  award: ({creator, bounty_id, worker}: {creator: string, bounty_id: u64, worker: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a submit transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Registers an active submission for `worker`. Each worker may hold only
   * one active submission per bounty, and re-submission after rejection is
   * allowed. Holder-gated bounties require the configured key balance.
   *
   * # Authorization
   *
   * `worker` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::DeadlinePassed`
   * - `ContractError::AlreadyActiveSubmission`
   * - `ContractError::NotAHolder`
   * - `ContractError::BountyNotFound`
   * - `ContractError::NotInitialized`
   */
  submit: ({worker, bounty_id, proof_hash}: {worker: string, bounty_id: u64, proof_hash: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_bounty transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the bounty stored under `bounty_id`.
   *
   * # Errors
   *
   * - `ContractError::BountyNotFound`
   */
  get_bounty: ({bounty_id}: {bounty_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Bounty>>>

  /**
   * Construct and simulate a post_bounty transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Creates a bounty and escrows the entire `reward` from `creator`.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::InvalidReward`
   * - `ContractError::InvalidMaxWinners`
   * - `ContractError::InvalidDeadline`
   * - `ContractError::Overflow`
   * - `ContractError::NotInitialized`
   * - `ContractError::UnsupportedToken`
   */
  post_bounty: ({creator, key_id, reward, deadline_ledger, max_winners}: {creator: string, key_id: string, reward: i128, deadline_ledger: u32, max_winners: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a get_submission transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the submission `worker` made to `bounty_id`.
   *
   * # Errors
   *
   * - `ContractError::SubmissionNotFound`
   */
  get_submission: ({bounty_id, worker}: {bounty_id: u64, worker: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Submission>>>

  /**
   * Construct and simulate a reclaim_unawarded transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the still-unpaid portion of the escrow to the creator once the
   * deadline has been reached. Already-awarded rewards are never reclaimed.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::Unauthorized`
   * - `ContractError::DeadlineNotReached`
   * - `ContractError::AlreadyReclaimed`
   * - `ContractError::BountyNotFound`
   * - `ContractError::Overflow`
   * - `ContractError::UnsupportedToken`
   */
  reclaim_unawarded: ({creator, bounty_id}: {creator: string, bounty_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a reject_submission transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Deactivates a submission without paying it, freeing the worker to
   * submit again. Only the bounty creator may reject.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::Unauthorized`
   * - `ContractError::NoActiveSubmission`
   * - `ContractError::BountyNotFound`
   * - `ContractError::SubmissionNotFound`
   */
  reject_submission: ({creator, bounty_id, worker}: {creator: string, bounty_id: u64, worker: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAO1TZXRzIHRoZSByZXdhcmQgdG9rZW4sIGNyZWF0b3Ita2V5cyBhZGRyZXNzIGFuZCBob2xkZXIgdGhyZXNob2xkLgpSZXF1aXJlcyBhIHBvc2l0aXZlIGBtYXhfd2lubmVyc2AgYW5kIGEgZnV0dXJlIGBkZWFkbGluZV9sZWRnZXJgIGF0CnBvc3RpbmcgdGltZS4gQSB6ZXJvIGhvbGRlciB0aHJlc2hvbGQgZGlzYWJsZXMgZ2F0aW5nLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGAAAAAAAAAEaW5pdAAAAAMAAAAAAAAADHJld2FyZF90b2tlbgAAABMAAAAAAAAADGNyZWF0b3Jfa2V5cwAAABMAAAAAAAAAEm1pbl9ob2xkZXJfYmFsYW5jZQAAAAAABAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAgZBd2FyZHMgYHJld2FyZCAvIG1heF93aW5uZXJzYCB0byBhbiBhY3RpdmUgc3VibWlzc2lvbi4gT25seSB0aGUgYm91bnR5CmNyZWF0b3IgbWF5IGF3YXJkLCBhbmQgbm8gbW9yZSB0aGFuIGBtYXhfd2lubmVyc2Agd29ya2VycyBjYW4gYmUgcGFpZC4KCiMgQXV0aG9yaXphdGlvbgoKYGNyZWF0b3JgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OlVuYXV0aG9yaXplZGAKLSBgQ29udHJhY3RFcnJvcjo6QWxyZWFkeVJlY2xhaW1lZGAKLSBgQ29udHJhY3RFcnJvcjo6RGVhZGxpbmVQYXNzZWRgCi0gYENvbnRyYWN0RXJyb3I6Ok1heFdpbm5lcnNSZWFjaGVkYAotIGBDb250cmFjdEVycm9yOjpOb0FjdGl2ZVN1Ym1pc3Npb25gCi0gYENvbnRyYWN0RXJyb3I6Ok92ZXJmbG93YAotIGBDb250cmFjdEVycm9yOjpCb3VudHlOb3RGb3VuZGAKLSBgQ29udHJhY3RFcnJvcjo6U3VibWlzc2lvbk5vdEZvdW5kYAotIGBDb250cmFjdEVycm9yOjpVbnN1cHBvcnRlZFRva2VuYAAAAAAABWF3YXJkAAAAAAAAAwAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAAlib3VudHlfaWQAAAAAAAAGAAAAAAAAAAZ3b3JrZXIAAAAAABMAAAABAAAD6QAAAAsAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAb5SZWdpc3RlcnMgYW4gYWN0aXZlIHN1Ym1pc3Npb24gZm9yIGB3b3JrZXJgLiBFYWNoIHdvcmtlciBtYXkgaG9sZCBvbmx5Cm9uZSBhY3RpdmUgc3VibWlzc2lvbiBwZXIgYm91bnR5LCBhbmQgcmUtc3VibWlzc2lvbiBhZnRlciByZWplY3Rpb24gaXMKYWxsb3dlZC4gSG9sZGVyLWdhdGVkIGJvdW50aWVzIHJlcXVpcmUgdGhlIGNvbmZpZ3VyZWQga2V5IGJhbGFuY2UuCgojIEF1dGhvcml6YXRpb24KCmB3b3JrZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkRlYWRsaW5lUGFzc2VkYAotIGBDb250cmFjdEVycm9yOjpBbHJlYWR5QWN0aXZlU3VibWlzc2lvbmAKLSBgQ29udHJhY3RFcnJvcjo6Tm90QUhvbGRlcmAKLSBgQ29udHJhY3RFcnJvcjo6Qm91bnR5Tm90Rm91bmRgCi0gYENvbnRyYWN0RXJyb3I6Ok5vdEluaXRpYWxpemVkYAAAAAAABnN1Ym1pdAAAAAAAAwAAAAAAAAAGd29ya2VyAAAAAAATAAAAAAAAAAlib3VudHlfaWQAAAAAAAAGAAAAAAAAAApwcm9vZl9oYXNoAAAAAAPuAAAAIAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAQAAAAAAAAAAAAAABkJvdW50eQAAAAAACgAAAAAAAAAJYm91bnR5X2lkAAAAAAAABgAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAA9kZWFkbGluZV9sZWRnZXIAAAAABAAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAttYXhfd2lubmVycwAAAAAEAAAAAAAAAARwYWlkAAAACwAAAAAAAAAJcmVjbGFpbWVkAAAAAAAAAQAAAAAAAAAGcmV3YXJkAAAAAAALAAAAAAAAAAxyZXdhcmRfdG9rZW4AAAATAAAAAAAAAAd3aW5uZXJzAAAAAAQ=",
        "AAAAAQAAALFDb250cmFjdC13aWRlIGNvbmZpZ3VyYXRpb24uIEEgemVybyBgbWluX2hvbGRlcl9iYWxhbmNlYCBkaXNhYmxlcyBob2xkZXIKZ2F0aW5nOyBhIHBvc2l0aXZlIHZhbHVlIHJlcXVpcmVzIGV2ZXJ5IHdvcmtlciB0byBob2xkIGF0IGxlYXN0IHRoYXQgbWFueQpga2V5X2lkYCBrZXlzIHdoZW4gc3VibWl0dGluZy4AAAAAAAAAAAAABkNvbmZpZwAAAAAAAwAAAAAAAAAMY3JlYXRvcl9rZXlzAAAAEwAAAAAAAAASbWluX2hvbGRlcl9iYWxhbmNlAAAAAAAEAAAAAAAAAAxyZXdhcmRfdG9rZW4AAAAT",
        "AAAAAAAAAFlSZXR1cm5zIHRoZSBib3VudHkgc3RvcmVkIHVuZGVyIGBib3VudHlfaWRgLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkJvdW50eU5vdEZvdW5kYAAAAAAAAApnZXRfYm91bnR5AAAAAAABAAAAAAAAAAlib3VudHlfaWQAAAAAAAAGAAAAAQAAA+kAAAfQAAAABkJvdW50eQAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAAUtDcmVhdGVzIGEgYm91bnR5IGFuZCBlc2Nyb3dzIHRoZSBlbnRpcmUgYHJld2FyZGAgZnJvbSBgY3JlYXRvcmAuCgojIEF1dGhvcml6YXRpb24KCmBjcmVhdG9yYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpJbnZhbGlkUmV3YXJkYAotIGBDb250cmFjdEVycm9yOjpJbnZhbGlkTWF4V2lubmVyc2AKLSBgQ29udHJhY3RFcnJvcjo6SW52YWxpZERlYWRsaW5lYAotIGBDb250cmFjdEVycm9yOjpPdmVyZmxvd2AKLSBgQ29udHJhY3RFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYENvbnRyYWN0RXJyb3I6OlVuc3VwcG9ydGVkVG9rZW5gAAAAAAtwb3N0X2JvdW50eQAAAAAFAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGcmV3YXJkAAAAAAALAAAAAAAAAA9kZWFkbGluZV9sZWRnZXIAAAAABAAAAAAAAAALbWF4X3dpbm5lcnMAAAAABAAAAAEAAAPpAAAABgAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAQAAAAAAAAAAAAAAClN1Ym1pc3Npb24AAAAAAAQAAAAAAAAABmFjdGl2ZQAAAAAAAQAAAAAAAAAHYXdhcmRlZAAAAAABAAAAAAAAAApwcm9vZl9oYXNoAAAAAAPuAAAAIAAAAAAAAAAGd29ya2VyAAAAAAAT",
        "AAAAAAAAAGVSZXR1cm5zIHRoZSBzdWJtaXNzaW9uIGB3b3JrZXJgIG1hZGUgdG8gYGJvdW50eV9pZGAuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6U3VibWlzc2lvbk5vdEZvdW5kYAAAAAAAAA5nZXRfc3VibWlzc2lvbgAAAAAAAgAAAAAAAAAJYm91bnR5X2lkAAAAAAAABgAAAAAAAAAGd29ya2VyAAAAAAATAAAAAQAAA+kAAAfQAAAAClN1Ym1pc3Npb24AAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAABAAAAD9Db250cmFjdCBlcnJvciB2YXJpYW50cy4gQXBwZW5kIG9ubHkg4oCUIGRpc2NyaW1pbmFudHMgYXJlIEFCSS4AAAAAAAAAAA1Db250cmFjdEVycm9yAAAAAAAAEQAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAA5Ob3RJbml0aWFsaXplZAAAAAAAAgAAAAAAAAAMVW5hdXRob3JpemVkAAAAAwAAAAAAAAANSW52YWxpZFJld2FyZAAAAAAAAAQAAAAAAAAAEUludmFsaWRNYXhXaW5uZXJzAAAAAAAABQAAAAAAAAAPSW52YWxpZERlYWRsaW5lAAAAAAYAAAAAAAAADkJvdW50eU5vdEZvdW5kAAAAAAAHAAAAAAAAAA5EZWFkbGluZVBhc3NlZAAAAAAACAAAAAAAAAASRGVhZGxpbmVOb3RSZWFjaGVkAAAAAAAJAAAAAAAAAApOb3RBSG9sZGVyAAAAAAAKAAAAAAAAABdBbHJlYWR5QWN0aXZlU3VibWlzc2lvbgAAAAALAAAAAAAAABJTdWJtaXNzaW9uTm90Rm91bmQAAAAAAAwAAAAAAAAAEk5vQWN0aXZlU3VibWlzc2lvbgAAAAAADQAAAAAAAAARTWF4V2lubmVyc1JlYWNoZWQAAAAAAAAOAAAAAAAAABBBbHJlYWR5UmVjbGFpbWVkAAAADwAAAAAAAAAIT3ZlcmZsb3cAAAAQAAAAAAAAABBVbnN1cHBvcnRlZFRva2VuAAAAEQ==",
        "AAAAAAAAAZpSZXR1cm5zIHRoZSBzdGlsbC11bnBhaWQgcG9ydGlvbiBvZiB0aGUgZXNjcm93IHRvIHRoZSBjcmVhdG9yIG9uY2UgdGhlCmRlYWRsaW5lIGhhcyBiZWVuIHJlYWNoZWQuIEFscmVhZHktYXdhcmRlZCByZXdhcmRzIGFyZSBuZXZlciByZWNsYWltZWQuCgojIEF1dGhvcml6YXRpb24KCmBjcmVhdG9yYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYENvbnRyYWN0RXJyb3I6OkRlYWRsaW5lTm90UmVhY2hlZGAKLSBgQ29udHJhY3RFcnJvcjo6QWxyZWFkeVJlY2xhaW1lZGAKLSBgQ29udHJhY3RFcnJvcjo6Qm91bnR5Tm90Rm91bmRgCi0gYENvbnRyYWN0RXJyb3I6Ok92ZXJmbG93YAotIGBDb250cmFjdEVycm9yOjpVbnN1cHBvcnRlZFRva2VuYAAAAAAAEXJlY2xhaW1fdW5hd2FyZGVkAAAAAAAAAgAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAAlib3VudHlfaWQAAAAAAAAGAAAAAQAAA+kAAAALAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAAUFEZWFjdGl2YXRlcyBhIHN1Ym1pc3Npb24gd2l0aG91dCBwYXlpbmcgaXQsIGZyZWVpbmcgdGhlIHdvcmtlciB0bwpzdWJtaXQgYWdhaW4uIE9ubHkgdGhlIGJvdW50eSBjcmVhdG9yIG1heSByZWplY3QuCgojIEF1dGhvcml6YXRpb24KCmBjcmVhdG9yYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpVbmF1dGhvcml6ZWRgCi0gYENvbnRyYWN0RXJyb3I6Ok5vQWN0aXZlU3VibWlzc2lvbmAKLSBgQ29udHJhY3RFcnJvcjo6Qm91bnR5Tm90Rm91bmRgCi0gYENvbnRyYWN0RXJyb3I6OlN1Ym1pc3Npb25Ob3RGb3VuZGAAAAAAAAARcmVqZWN0X3N1Ym1pc3Npb24AAAAAAAADAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAACWJvdW50eV9pZAAAAAAAAAYAAAAAAAAABndvcmtlcgAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAQAAAAAAAAAAAAAAEUJvdW50eVBvc3RlZEV2ZW50AAAAAAAABgAAAAAAAAAJYm91bnR5X2lkAAAAAAAABgAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAA9kZWFkbGluZV9sZWRnZXIAAAAABAAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAttYXhfd2lubmVycwAAAAAEAAAAAAAAAAZyZXdhcmQAAAAAAAs=",
        "AAAAAQAAAAAAAAAAAAAAEkJvdW50eUF3YXJkZWRFdmVudAAAAAAABAAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAlib3VudHlfaWQAAAAAAAAGAAAAAAAAAAd3aW5uZXJzAAAAAAQAAAAAAAAABndvcmtlcgAAAAAAEw==",
        "AAAAAQAAAAAAAAAAAAAAE1N1Ym1pc3Npb25NYWRlRXZlbnQAAAAAAwAAAAAAAAAJYm91bnR5X2lkAAAAAAAABgAAAAAAAAAKcHJvb2ZfaGFzaAAAAAAD7gAAACAAAAAAAAAABndvcmtlcgAAAAAAEw==",
        "AAAAAQAAAAAAAAAAAAAAFEJvdW50eVJlY2xhaW1lZEV2ZW50AAAAAwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAlib3VudHlfaWQAAAAAAAAGAAAAAAAAAAdjcmVhdG9yAAAAABM=",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    init: this.txFromJSON<Result<void>>,
        award: this.txFromJSON<Result<i128>>,
        submit: this.txFromJSON<Result<void>>,
        get_bounty: this.txFromJSON<Result<Bounty>>,
        post_bounty: this.txFromJSON<Result<u64>>,
        get_submission: this.txFromJSON<Result<Submission>>,
        reclaim_unawarded: this.txFromJSON<Result<i128>>,
        reject_submission: this.txFromJSON<Result<void>>
  }
}