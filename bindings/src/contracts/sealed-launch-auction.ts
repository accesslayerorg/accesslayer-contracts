// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: sealed-launch-auction
// Interface SHA-256: 2b5bde8963dabeb324ee2630cbae0cb2016fb30da1f116cbb1d98a8c241afcaf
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





export interface Bid {
  bidder: string;
  commitment: Buffer;
  deposit: i128;
  price: i128;
  quantity: u32;
  revealed: boolean;
}

export const Errors = {
  1: {message:"Unauthorized"},
  2: {message:"NotFound"},
  3: {message:"Phase"},
  4: {message:"InvalidCommitment"},
  5: {message:"AlreadySettled"},
  6: {message:"InvalidBid"},
  7: {message:"BidNotFound"},
  8: {message:"ArithmeticOverflow"}
}


export interface Auction {
  bid_end: u32;
  clearing_price: i128;
  creator: string;
  filled: u32;
  key_id: string;
  min_price: i128;
  reveal_end: u32;
  settled: boolean;
  supply: u32;
}


export interface BidRevealedEvent {
  auction_id: u32;
  bidder: string;
  price: i128;
  quantity: u32;
}


export interface BidCommittedEvent {
  auction_id: u32;
  bidder: string;
  commitment: Buffer;
  deposit: i128;
}


export interface AuctionCreatedEvent {
  auction_id: u32;
  bid_end: u32;
  creator: string;
  key_id: string;
  min_price: i128;
  reveal_end: u32;
  supply: u32;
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

export const Errors_2 = {
  1: {message:"Reentrant"}
}

export interface Client {
  /**
   * Construct and simulate a bid transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Places a sealed bid on `auction_id` with a commitment and a deposit during the bid phase.
   *
   * # Authorization
   *
   * `bidder` must authorize the call.
   *
   * # Errors
   *
   * - `Error::NotFound`
   * - `Error::Phase`
   */
  bid: ({bidder, auction_id, commitment, deposit}: {bidder: string, auction_id: u32, commitment: Buffer, deposit: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a reveal transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Reveals `bidder`'s sealed bid on `auction_id` during the reveal phase. The commitment must
   * equal `salt` followed by the big-endian `price` and `quantity`.
   *
   * # Authorization
   *
   * `bidder` must authorize the call.
   *
   * # Errors
   *
   * - `Error::NotFound`
   * - `Error::Phase`
   * - `Error::InvalidCommitment`
   * - `Error::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   * - `Error::BidNotFound` if no unrevealed bid for this bidder is stored in the auction.
   * - `Error::InvalidBid` if the revealed price or quantity is invalid, or the deposit is insufficient.
   */
  reveal: ({bidder, auction_id, price, quantity, salt}: {bidder: string, auction_id: u32, price: i128, quantity: u32, salt: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a settle transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Settles `auction_id` after the reveal phase and returns the clearing price. Anyone can
   * settle.
   *
   * # Errors
   *
   * - `Error::NotFound`
   * - `Error::AlreadySettled`
   * - `Error::Phase`
   *
   * - `Error::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   * # Events
   *
   * Emits `settled`.
   */
  settle: ({auction_id}: {auction_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_auction transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the auction identified by `auction_id`, if it exists.
   */
  get_auction: ({auction_id}: {auction_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Option<Auction>>>

  /**
   * Construct and simulate a get_allocation transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the quantity allocated to `bidder` after settlement.
   */
  get_allocation: ({auction_id, bidder}: {auction_id: u32, bidder: string}, options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a create_sealed_auction transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Creates a sealed-bid auction of `supply` keys of `key_id` with a minimum price, and returns
   * its id. Bids are accepted for `bid_ledgers` ledgers, then revealed for `reveal_ledgers`
   * ledgers.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `Error::Phase`
   * - `Error::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   */
  create_sealed_auction: ({creator, key_id, supply, min_price, bid_ledgers, reveal_ledgers}: {creator: string, key_id: string, supply: u32, min_price: i128, bid_ledgers: u32, reveal_ledgers: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

  /**
   * Construct and simulate a get_auction_rule_version transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the active sealed-auction rule version.
   */
  get_auction_rule_version: (options?: MethodOptions) => Promise<AssembledTransaction<u32>>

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
      new ContractSpec([ "AAAAAAAAAL1QbGFjZXMgYSBzZWFsZWQgYmlkIG9uIGBhdWN0aW9uX2lkYCB3aXRoIGEgY29tbWl0bWVudCBhbmQgYSBkZXBvc2l0IGR1cmluZyB0aGUgYmlkIHBoYXNlLgoKIyBBdXRob3JpemF0aW9uCgpgYmlkZGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBFcnJvcjo6Tm90Rm91bmRgCi0gYEVycm9yOjpQaGFzZWAAAAAAAAADYmlkAAAAAAQAAAAAAAAABmJpZGRlcgAAAAAAEwAAAAAAAAAKYXVjdGlvbl9pZAAAAAAABAAAAAAAAAAKY29tbWl0bWVudAAAAAAADgAAAAAAAAAHZGVwb3NpdAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAQAAAAAAAAAAAAAAA0JpZAAAAAAGAAAAAAAAAAZiaWRkZXIAAAAAABMAAAAAAAAACmNvbW1pdG1lbnQAAAAAAA4AAAAAAAAAB2RlcG9zaXQAAAAACwAAAAAAAAAFcHJpY2UAAAAAAAALAAAAAAAAAAhxdWFudGl0eQAAAAQAAAAAAAAACHJldmVhbGVkAAAAAQ==",
        "AAAAAAAAAi5SZXZlYWxzIGBiaWRkZXJgJ3Mgc2VhbGVkIGJpZCBvbiBgYXVjdGlvbl9pZGAgZHVyaW5nIHRoZSByZXZlYWwgcGhhc2UuIFRoZSBjb21taXRtZW50IG11c3QKZXF1YWwgYHNhbHRgIGZvbGxvd2VkIGJ5IHRoZSBiaWctZW5kaWFuIGBwcmljZWAgYW5kIGBxdWFudGl0eWAuCgojIEF1dGhvcml6YXRpb24KCmBiaWRkZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpOb3RGb3VuZGAKLSBgRXJyb3I6OlBoYXNlYAotIGBFcnJvcjo6SW52YWxpZENvbW1pdG1lbnRgCi0gYEVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgIGlmIGEgY2hlY2tlZCBhcml0aG1ldGljIG9wZXJhdGlvbiBvdmVyZmxvd3Mgb3IgdW5kZXJmbG93cy4KLSBgRXJyb3I6OkJpZE5vdEZvdW5kYCBpZiBubyB1bnJldmVhbGVkIGJpZCBmb3IgdGhpcyBiaWRkZXIgaXMgc3RvcmVkIGluIHRoZSBhdWN0aW9uLgotIGBFcnJvcjo6SW52YWxpZEJpZGAgaWYgdGhlIHJldmVhbGVkIHByaWNlIG9yIHF1YW50aXR5IGlzIGludmFsaWQsIG9yIHRoZSBkZXBvc2l0IGlzIGluc3VmZmljaWVudC4AAAAAAAZyZXZlYWwAAAAAAAUAAAAAAAAABmJpZGRlcgAAAAAAEwAAAAAAAAAKYXVjdGlvbl9pZAAAAAAABAAAAAAAAAAFcHJpY2UAAAAAAAALAAAAAAAAAAhxdWFudGl0eQAAAAQAAAAAAAAABHNhbHQAAAAOAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAR1TZXR0bGVzIGBhdWN0aW9uX2lkYCBhZnRlciB0aGUgcmV2ZWFsIHBoYXNlIGFuZCByZXR1cm5zIHRoZSBjbGVhcmluZyBwcmljZS4gQW55b25lIGNhbgpzZXR0bGUuCgojIEVycm9ycwoKLSBgRXJyb3I6Ok5vdEZvdW5kYAotIGBFcnJvcjo6QWxyZWFkeVNldHRsZWRgCi0gYEVycm9yOjpQaGFzZWAKCi0gYEVycm9yOjpBcml0aG1ldGljT3ZlcmZsb3dgIGlmIGEgY2hlY2tlZCBhcml0aG1ldGljIG9wZXJhdGlvbiBvdmVyZmxvd3Mgb3IgdW5kZXJmbG93cy4KIyBFdmVudHMKCkVtaXRzIGBzZXR0bGVkYC4AAAAAAAAGc2V0dGxlAAAAAAABAAAAAAAAAAphdWN0aW9uX2lkAAAAAAAEAAAAAQAAA+kAAAALAAAAAw==",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAACAAAAAAAAAAMVW5hdXRob3JpemVkAAAAAQAAAAAAAAAITm90Rm91bmQAAAACAAAAAAAAAAVQaGFzZQAAAAAAAAMAAAAAAAAAEUludmFsaWRDb21taXRtZW50AAAAAAAABAAAAAAAAAAOQWxyZWFkeVNldHRsZWQAAAAAAAUAAAAAAAAACkludmFsaWRCaWQAAAAAAAYAAAAAAAAAC0JpZE5vdEZvdW5kAAAAAAcAAAAAAAAAEkFyaXRobWV0aWNPdmVyZmxvdwAAAAAACA==",
        "AAAAAQAAAAAAAAAAAAAAB0F1Y3Rpb24AAAAACQAAAAAAAAAHYmlkX2VuZAAAAAAEAAAAAAAAAA5jbGVhcmluZ19wcmljZQAAAAAACwAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAAZmaWxsZWQAAAAAAAQAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAJbWluX3ByaWNlAAAAAAAACwAAAAAAAAAKcmV2ZWFsX2VuZAAAAAAABAAAAAAAAAAHc2V0dGxlZAAAAAABAAAAAAAAAAZzdXBwbHkAAAAAAAQ=",
        "AAAAAAAAAD1SZXR1cm5zIHRoZSBhdWN0aW9uIGlkZW50aWZpZWQgYnkgYGF1Y3Rpb25faWRgLCBpZiBpdCBleGlzdHMuAAAAAAAAC2dldF9hdWN0aW9uAAAAAAEAAAAAAAAACmF1Y3Rpb25faWQAAAAAAAQAAAABAAAD6AAAB9AAAAAHQXVjdGlvbgA=",
        "AAAAAAAAADxSZXR1cm5zIHRoZSBxdWFudGl0eSBhbGxvY2F0ZWQgdG8gYGJpZGRlcmAgYWZ0ZXIgc2V0dGxlbWVudC4AAAAOZ2V0X2FsbG9jYXRpb24AAAAAAAIAAAAAAAAACmF1Y3Rpb25faWQAAAAAAAQAAAAAAAAABmJpZGRlcgAAAAAAEwAAAAEAAAAE",
        "AAAAAQAAAAAAAAAAAAAAEEJpZFJldmVhbGVkRXZlbnQAAAAEAAAAAAAAAAphdWN0aW9uX2lkAAAAAAAEAAAAAAAAAAZiaWRkZXIAAAAAABMAAAAAAAAABXByaWNlAAAAAAAACwAAAAAAAAAIcXVhbnRpdHkAAAAE",
        "AAAAAQAAAAAAAAAAAAAAEUJpZENvbW1pdHRlZEV2ZW50AAAAAAAABAAAAAAAAAAKYXVjdGlvbl9pZAAAAAAABAAAAAAAAAAGYmlkZGVyAAAAAAATAAAAAAAAAApjb21taXRtZW50AAAAAAAOAAAAAAAAAAdkZXBvc2l0AAAAAAs=",
        "AAAAAAAAAWZDcmVhdGVzIGEgc2VhbGVkLWJpZCBhdWN0aW9uIG9mIGBzdXBwbHlgIGtleXMgb2YgYGtleV9pZGAgd2l0aCBhIG1pbmltdW0gcHJpY2UsIGFuZCByZXR1cm5zCml0cyBpZC4gQmlkcyBhcmUgYWNjZXB0ZWQgZm9yIGBiaWRfbGVkZ2Vyc2AgbGVkZ2VycywgdGhlbiByZXZlYWxlZCBmb3IgYHJldmVhbF9sZWRnZXJzYApsZWRnZXJzLgoKIyBBdXRob3JpemF0aW9uCgpgY3JlYXRvcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6OlBoYXNlYAotIGBFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YCBpZiBhIGNoZWNrZWQgYXJpdGhtZXRpYyBvcGVyYXRpb24gb3ZlcmZsb3dzIG9yIHVuZGVyZmxvd3MuAAAAAAAVY3JlYXRlX3NlYWxlZF9hdWN0aW9uAAAAAAAABgAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABnN1cHBseQAAAAAABAAAAAAAAAAJbWluX3ByaWNlAAAAAAAACwAAAAAAAAALYmlkX2xlZGdlcnMAAAAABAAAAAAAAAAOcmV2ZWFsX2xlZGdlcnMAAAAAAAQAAAABAAAD6QAAAAQAAAAD",
        "AAAAAQAAAAAAAAAAAAAAE0F1Y3Rpb25DcmVhdGVkRXZlbnQAAAAABwAAAAAAAAAKYXVjdGlvbl9pZAAAAAAABAAAAAAAAAAHYmlkX2VuZAAAAAAEAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAJbWluX3ByaWNlAAAAAAAACwAAAAAAAAAKcmV2ZWFsX2VuZAAAAAAABAAAAAAAAAAGc3VwcGx5AAAAAAAE",
        "AAAAAAAAAC9SZXR1cm5zIHRoZSBhY3RpdmUgc2VhbGVkLWF1Y3Rpb24gcnVsZSB2ZXJzaW9uLgAAAAAYZ2V0X2F1Y3Rpb25fcnVsZV92ZXJzaW9uAAAAAAAAAAEAAAAE",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    bid: this.txFromJSON<Result<void>>,
        reveal: this.txFromJSON<Result<void>>,
        settle: this.txFromJSON<Result<i128>>,
        get_auction: this.txFromJSON<Option<Auction>>,
        get_allocation: this.txFromJSON<u32>,
        create_sealed_auction: this.txFromJSON<Result<u32>>,
        get_auction_rule_version: this.txFromJSON<u32>
  }
}