// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: lp-reward-contract
// Interface SHA-256: daa2c97b5c155664f4f9b0f1b1a92ba1ba79714babe60ca6f550673a9f22a70a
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





export interface LpPool {
  acc_reward_per_share: i128;
  key_id: string;
  total_liquidity: i128;
  total_rewards_claimed: i128;
  total_rewards_collected: i128;
}


export interface LPAdded {
  amount: i128;
  key_id: string;
  lp_id: u64;
  provider: string;
  share: i128;
}


export interface LPRemoved {
  key_id: string;
  lp_id: u64;
  principal: i128;
  provider: string;
  rewards: i128;
  total_returned: i128;
}


export interface LpPosition {
  contribution: i128;
  key_id: string;
  lp_id: u64;
  pending_rewards: i128;
  provider: string;
  share: i128;
}

export const LpRewardError = {
  1: {message:"NotPositiveAmount"},
  2: {message:"PositionNotFound"},
  3: {message:"Unauthorized"},
  4: {message:"NoRewardsPending"},
  5: {message:"ZeroLiquidityPool"},
  6: {message:"PositionAlreadyClosed"},
  7: {message:"ArithmeticOverflow"}
}


export interface LPRewardClaimed {
  amount: i128;
  key_id: string;
  lp_id: u64;
  provider: string;
}


export interface StoredLpPosition {
  accumulated_rewards: i128;
  contribution: i128;
  is_closed: boolean;
  key_id: string;
  lp_id: u64;
  provider: string;
  reward_debt: i128;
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
   * Construct and simulate a get_lp_count transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Total LP positions ever created.
   */
  get_lp_count: (options?: MethodOptions) => Promise<AssembledTransaction<u64>>

  /**
   * Construct and simulate a add_liquidity transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Locks tokens as liquidity and records LP share.
   * Returns the unique `lp_id` identifying the position.
   *
   * # Authorization
   *
   * `provider` must authorize the call.
   *
   * # Errors
   *
   * - `LpRewardError::NotPositiveAmount`
   * - `LpRewardError::ArithmeticOverflow`
   */
  add_liquidity: ({key_id, provider, amount}: {key_id: string, provider: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a get_lp_position transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns contribution, share, and pending rewards at any point.
   */
  get_lp_position: ({lp_id}: {lp_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<LpPosition>>>

  /**
   * Construct and simulate a claim_lp_rewards transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Claims rewards without removing liquidity.
   *
   * # Authorization
   *
   * The provider of position `lp_id` must authorize the call.
   *
   * # Errors
   *
   * - `LpRewardError::PositionAlreadyClosed`
   * - `LpRewardError::ArithmeticOverflow`
   * - `LpRewardError::PositionNotFound`
   */
  claim_lp_rewards: ({lp_id}: {lp_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_pool_rewards transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view of total collected trading rewards for a key pair.
   */
  get_pool_rewards: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a remove_liquidity transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns tokens plus accrued fee rewards, closing the position.
   *
   * # Authorization
   *
   * The provider of position `lp_id` must authorize the call.
   *
   * # Errors
   *
   * - `LpRewardError::PositionAlreadyClosed`
   * - `LpRewardError::ArithmeticOverflow`
   * - `LpRewardError::PositionNotFound`
   */
  remove_liquidity: ({lp_id}: {lp_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a add_liquidity_for transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Convenience alias with (provider, key_id, amount) parameter order.
   *
   * # Authorization
   *
   * `provider` must authorize the call.
   */
  add_liquidity_for: ({provider, key_id, amount}: {provider: string, key_id: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a accrue_trading_fee transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Accrues fee rewards to key pair pool proportional to trading volume.
   *
   * # Errors
   *
   * - `LpRewardError::NotPositiveAmount`
   * - `LpRewardError::ZeroLiquidityPool`
   * - `LpRewardError::ArithmeticOverflow`
   */
  accrue_trading_fee: ({key_id, fee_amount}: {key_id: string, fee_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_total_liquidity transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view of total pool liquidity for a key pair.
   */
  get_total_liquidity: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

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
      new ContractSpec([ "AAAAAQAAAAAAAAAAAAAABkxwUG9vbAAAAAAABQAAAAAAAAAUYWNjX3Jld2FyZF9wZXJfc2hhcmUAAAALAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAD3RvdGFsX2xpcXVpZGl0eQAAAAALAAAAAAAAABV0b3RhbF9yZXdhcmRzX2NsYWltZWQAAAAAAAALAAAAAAAAABd0b3RhbF9yZXdhcmRzX2NvbGxlY3RlZAAAAAAL",
        "AAAAAQAAAAAAAAAAAAAAB0xQQWRkZWQAAAAABQAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABWxwX2lkAAAAAAAABgAAAAAAAAAIcHJvdmlkZXIAAAATAAAAAAAAAAVzaGFyZQAAAAAAAAs=",
        "AAAAAQAAAAAAAAAAAAAACUxQUmVtb3ZlZAAAAAAAAAYAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAFbHBfaWQAAAAAAAAGAAAAAAAAAAlwcmluY2lwYWwAAAAAAAALAAAAAAAAAAhwcm92aWRlcgAAABMAAAAAAAAAB3Jld2FyZHMAAAAACwAAAAAAAAAOdG90YWxfcmV0dXJuZWQAAAAAAAs=",
        "AAAAAAAAACBUb3RhbCBMUCBwb3NpdGlvbnMgZXZlciBjcmVhdGVkLgAAAAxnZXRfbHBfY291bnQAAAAAAAAAAQAAAAY=",
        "AAAAAQAAAAAAAAAAAAAACkxwUG9zaXRpb24AAAAAAAYAAAAAAAAADGNvbnRyaWJ1dGlvbgAAAAsAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAFbHBfaWQAAAAAAAAGAAAAAAAAAA9wZW5kaW5nX3Jld2FyZHMAAAAACwAAAAAAAAAIcHJvdmlkZXIAAAATAAAAAAAAAAVzaGFyZQAAAAAAAAs=",
        "AAAAAAAAAPBMb2NrcyB0b2tlbnMgYXMgbGlxdWlkaXR5IGFuZCByZWNvcmRzIExQIHNoYXJlLgpSZXR1cm5zIHRoZSB1bmlxdWUgYGxwX2lkYCBpZGVudGlmeWluZyB0aGUgcG9zaXRpb24uCgojIEF1dGhvcml6YXRpb24KCmBwcm92aWRlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgTHBSZXdhcmRFcnJvcjo6Tm90UG9zaXRpdmVBbW91bnRgCi0gYExwUmV3YXJkRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AAAAANYWRkX2xpcXVpZGl0eQAAAAAAAAMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAIcHJvdmlkZXIAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAAAYAAAfQAAAADUxwUmV3YXJkRXJyb3IAAAA=",
        "AAAAAAAAAD5SZXR1cm5zIGNvbnRyaWJ1dGlvbiwgc2hhcmUsIGFuZCBwZW5kaW5nIHJld2FyZHMgYXQgYW55IHBvaW50LgAAAAAAD2dldF9scF9wb3NpdGlvbgAAAAABAAAAAAAAAAVscF9pZAAAAAAAAAYAAAABAAAD6QAAB9AAAAAKTHBQb3NpdGlvbgAAAAAH0AAAAA1McFJld2FyZEVycm9yAAAA",
        "AAAABAAAAAAAAAAAAAAADUxwUmV3YXJkRXJyb3IAAAAAAAAHAAAAAAAAABFOb3RQb3NpdGl2ZUFtb3VudAAAAAAAAAEAAAAAAAAAEFBvc2l0aW9uTm90Rm91bmQAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAABBOb1Jld2FyZHNQZW5kaW5nAAAABAAAAAAAAAARWmVyb0xpcXVpZGl0eVBvb2wAAAAAAAAFAAAAAAAAABVQb3NpdGlvbkFscmVhZHlDbG9zZWQAAAAAAAAGAAAAAAAAABJBcml0aG1ldGljT3ZlcmZsb3cAAAAAAAc=",
        "AAAAAAAAAPRDbGFpbXMgcmV3YXJkcyB3aXRob3V0IHJlbW92aW5nIGxpcXVpZGl0eS4KCiMgQXV0aG9yaXphdGlvbgoKVGhlIHByb3ZpZGVyIG9mIHBvc2l0aW9uIGBscF9pZGAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgTHBSZXdhcmRFcnJvcjo6UG9zaXRpb25BbHJlYWR5Q2xvc2VkYAotIGBMcFJld2FyZEVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgCi0gYExwUmV3YXJkRXJyb3I6OlBvc2l0aW9uTm90Rm91bmRgAAAAEGNsYWltX2xwX3Jld2FyZHMAAAABAAAAAAAAAAVscF9pZAAAAAAAAAYAAAABAAAD6QAAAAsAAAfQAAAADUxwUmV3YXJkRXJyb3IAAAA=",
        "AAAAAAAAAEFSZWFkLW9ubHkgdmlldyBvZiB0b3RhbCBjb2xsZWN0ZWQgdHJhZGluZyByZXdhcmRzIGZvciBhIGtleSBwYWlyLgAAAAAAABBnZXRfcG9vbF9yZXdhcmRzAAAAAQAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAAAs=",
        "AAAAAAAAAQhSZXR1cm5zIHRva2VucyBwbHVzIGFjY3J1ZWQgZmVlIHJld2FyZHMsIGNsb3NpbmcgdGhlIHBvc2l0aW9uLgoKIyBBdXRob3JpemF0aW9uCgpUaGUgcHJvdmlkZXIgb2YgcG9zaXRpb24gYGxwX2lkYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBMcFJld2FyZEVycm9yOjpQb3NpdGlvbkFscmVhZHlDbG9zZWRgCi0gYExwUmV3YXJkRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgTHBSZXdhcmRFcnJvcjo6UG9zaXRpb25Ob3RGb3VuZGAAAAAQcmVtb3ZlX2xpcXVpZGl0eQAAAAEAAAAAAAAABWxwX2lkAAAAAAAABgAAAAEAAAPpAAAACwAAB9AAAAANTHBSZXdhcmRFcnJvcgAAAA==",
        "AAAAAAAAAHhDb252ZW5pZW5jZSBhbGlhcyB3aXRoIChwcm92aWRlciwga2V5X2lkLCBhbW91bnQpIHBhcmFtZXRlciBvcmRlci4KCiMgQXV0aG9yaXphdGlvbgoKYHByb3ZpZGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4AAAARYWRkX2xpcXVpZGl0eV9mb3IAAAAAAAADAAAAAAAAAAhwcm92aWRlcgAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAAGAAAH0AAAAA1McFJld2FyZEVycm9yAAAA",
        "AAAAAQAAAAAAAAAAAAAAD0xQUmV3YXJkQ2xhaW1lZAAAAAAEAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAFbHBfaWQAAAAAAAAGAAAAAAAAAAhwcm92aWRlcgAAABM=",
        "AAAAAAAAAL9BY2NydWVzIGZlZSByZXdhcmRzIHRvIGtleSBwYWlyIHBvb2wgcHJvcG9ydGlvbmFsIHRvIHRyYWRpbmcgdm9sdW1lLgoKIyBFcnJvcnMKCi0gYExwUmV3YXJkRXJyb3I6Ok5vdFBvc2l0aXZlQW1vdW50YAotIGBMcFJld2FyZEVycm9yOjpaZXJvTGlxdWlkaXR5UG9vbGAKLSBgTHBSZXdhcmRFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YAAAAAASYWNjcnVlX3RyYWRpbmdfZmVlAAAAAAACAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAACmZlZV9hbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1McFJld2FyZEVycm9yAAAA",
        "AAAAAQAAAAAAAAAAAAAAEFN0b3JlZExwUG9zaXRpb24AAAAHAAAAAAAAABNhY2N1bXVsYXRlZF9yZXdhcmRzAAAAAAsAAAAAAAAADGNvbnRyaWJ1dGlvbgAAAAsAAAAAAAAACWlzX2Nsb3NlZAAAAAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAFbHBfaWQAAAAAAAAGAAAAAAAAAAhwcm92aWRlcgAAABMAAAAAAAAAC3Jld2FyZF9kZWJ0AAAAAAs=",
        "AAAAAAAAADZSZWFkLW9ubHkgdmlldyBvZiB0b3RhbCBwb29sIGxpcXVpZGl0eSBmb3IgYSBrZXkgcGFpci4AAAAAABNnZXRfdG90YWxfbGlxdWlkaXR5AAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAAL",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    get_lp_count: this.txFromJSON<u64>,
        add_liquidity: this.txFromJSON<Result<u64>>,
        get_lp_position: this.txFromJSON<Result<LpPosition>>,
        claim_lp_rewards: this.txFromJSON<Result<i128>>,
        get_pool_rewards: this.txFromJSON<i128>,
        remove_liquidity: this.txFromJSON<Result<i128>>,
        add_liquidity_for: this.txFromJSON<Result<u64>>,
        accrue_trading_fee: this.txFromJSON<Result<void>>,
        get_total_liquidity: this.txFromJSON<i128>
  }
}