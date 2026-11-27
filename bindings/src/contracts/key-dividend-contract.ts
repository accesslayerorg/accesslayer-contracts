// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: key-dividend-contract
// Interface SHA-256: 128be671ef6e32095c8d11c17d1a757f87efbe2f25641664c333644174c1c92a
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





export interface KeyDividend {
  claimed: i128;
  creator: string;
  expiry_ledger: u32;
  reclaimed: boolean;
  snapshot_ledger: u32;
  token: string;
  total_amount: i128;
  total_supply: i128;
}

export type KeyDividendKey = {tag: "NextId", values: readonly [string]} | {tag: "Dividend", values: readonly [string, u32]} | {tag: "Balance", values: readonly [string, u32, string]} | {tag: "Claimed", values: readonly [string, u32, string]};

export const KeyDividendError = {
  19: {message:"NoDividendClaimable"},
  20: {message:"ZeroDistributionAmount"},
  21: {message:"NoKeyHolders"},
  23: {message:"AlreadyClaimed"},
  3: {message:"Overflow"},
  41: {message:"DeadlinePassed"},
  45: {message:"ProposalNotFound"},
  71: {message:"SnapshotNotFound"},
  74: {message:"TimelockNotElapsed"},
  200: {message:"UnsupportedToken"}
}

export const Errors = {
  1: {message:"Reentrant"}
}

export interface Client {
  /**
   * Construct and simulate a get_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_dividend: ({key_id, dividend_id}: {key_id: string, dividend_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<KeyDividend>>>

  /**
   * Construct and simulate a claim_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  claim_dividend: ({wallet, key_id, dividend_id}: {wallet: string, key_id: string, dividend_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a declare_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Snapshots holder balances and escrows a fixed pool for pro-rata claims.
   */
  declare_dividend: ({creator, key_id, token, total_amount, holders, expiry_ledger}: {creator: string, key_id: string, token: string, total_amount: i128, holders: Array<string>, expiry_ledger: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

  /**
   * Construct and simulate a get_dividend_claimable transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the unclaimed pro-rata share, or zero when no claim is available.
   */
  get_dividend_claimable: ({key_id, dividend_id, wallet}: {key_id: string, dividend_id: u32, wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a reclaim_expired_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns unclaimed pool funds to the creator after expiry.
   */
  reclaim_expired_dividend: ({key_id, dividend_id}: {key_id: string, dividend_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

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
      new ContractSpec([ "AAAAAAAAAAAAAAAMZ2V0X2RpdmlkZW5kAAAAAgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAtkaXZpZGVuZF9pZAAAAAAEAAAAAQAAA+kAAAfQAAAAC0tleURpdmlkZW5kAAAAB9AAAAAQS2V5RGl2aWRlbmRFcnJvcg==",
        "AAAAAQAAAAAAAAAAAAAAC0tleURpdmlkZW5kAAAAAAgAAAAAAAAAB2NsYWltZWQAAAAACwAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAA1leHBpcnlfbGVkZ2VyAAAAAAAABAAAAAAAAAAJcmVjbGFpbWVkAAAAAAAAAQAAAAAAAAAPc25hcHNob3RfbGVkZ2VyAAAAAAQAAAAAAAAABXRva2VuAAAAAAAAEwAAAAAAAAAMdG90YWxfYW1vdW50AAAACwAAAAAAAAAMdG90YWxfc3VwcGx5AAAACw==",
        "AAAAAAAAAAAAAAAOY2xhaW1fZGl2aWRlbmQAAAAAAAMAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAtkaXZpZGVuZF9pZAAAAAAEAAAAAQAAA+kAAAALAAAH0AAAABBLZXlEaXZpZGVuZEVycm9y",
        "AAAAAAAAAEdTbmFwc2hvdHMgaG9sZGVyIGJhbGFuY2VzIGFuZCBlc2Nyb3dzIGEgZml4ZWQgcG9vbCBmb3IgcHJvLXJhdGEgY2xhaW1zLgAAAAAQZGVjbGFyZV9kaXZpZGVuZAAAAAYAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAV0b2tlbgAAAAAAABMAAAAAAAAADHRvdGFsX2Ftb3VudAAAAAsAAAAAAAAAB2hvbGRlcnMAAAAD6gAAABMAAAAAAAAADWV4cGlyeV9sZWRnZXIAAAAAAAAEAAAAAQAAA+kAAAAEAAAH0AAAABBLZXlEaXZpZGVuZEVycm9y",
        "AAAAAgAAAAAAAAAAAAAADktleURpdmlkZW5kS2V5AAAAAAAEAAAAAQAAAAAAAAAGTmV4dElkAAAAAAABAAAAEwAAAAEAAAAAAAAACERpdmlkZW5kAAAAAgAAABMAAAAEAAAAAQAAAAAAAAAHQmFsYW5jZQAAAAADAAAAEwAAAAQAAAATAAAAAQAAAAAAAAAHQ2xhaW1lZAAAAAADAAAAEwAAAAQAAAAT",
        "AAAABAAAAAAAAAAAAAAAEEtleURpdmlkZW5kRXJyb3IAAAAKAAAAAAAAABNOb0RpdmlkZW5kQ2xhaW1hYmxlAAAAABMAAAAAAAAAFlplcm9EaXN0cmlidXRpb25BbW91bnQAAAAAABQAAAAAAAAADE5vS2V5SG9sZGVycwAAABUAAAAAAAAADkFscmVhZHlDbGFpbWVkAAAAAAAXAAAAAAAAAAhPdmVyZmxvdwAAAAMAAAAAAAAADkRlYWRsaW5lUGFzc2VkAAAAAAApAAAAAAAAABBQcm9wb3NhbE5vdEZvdW5kAAAALQAAAAAAAAAQU25hcHNob3ROb3RGb3VuZAAAAEcAAAAAAAAAElRpbWVsb2NrTm90RWxhcHNlZAAAAAAASgAAAAAAAAAQVW5zdXBwb3J0ZWRUb2tlbgAAAMg=",
        "AAAAAAAAAElSZXR1cm5zIHRoZSB1bmNsYWltZWQgcHJvLXJhdGEgc2hhcmUsIG9yIHplcm8gd2hlbiBubyBjbGFpbSBpcyBhdmFpbGFibGUuAAAAAAAAFmdldF9kaXZpZGVuZF9jbGFpbWFibGUAAAAAAAMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAALZGl2aWRlbmRfaWQAAAAABAAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAQAAA+kAAAALAAAH0AAAABBLZXlEaXZpZGVuZEVycm9y",
        "AAAAAAAAADlSZXR1cm5zIHVuY2xhaW1lZCBwb29sIGZ1bmRzIHRvIHRoZSBjcmVhdG9yIGFmdGVyIGV4cGlyeS4AAAAAAAAYcmVjbGFpbV9leHBpcmVkX2RpdmlkZW5kAAAAAgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAtkaXZpZGVuZF9pZAAAAAAEAAAAAQAAA+kAAAALAAAH0AAAABBLZXlEaXZpZGVuZEVycm9y",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    get_dividend: this.txFromJSON<Result<KeyDividend>>,
        claim_dividend: this.txFromJSON<Result<i128>>,
        declare_dividend: this.txFromJSON<Result<u32>>,
        get_dividend_claimable: this.txFromJSON<Result<i128>>,
        reclaim_expired_dividend: this.txFromJSON<Result<i128>>
  }
}