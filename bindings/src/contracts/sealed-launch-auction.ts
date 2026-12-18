// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: sealed-launch-auction
// Interface SHA-256: ac1f482c69548907643ced5457d4b8b8d3266c5f76091a16825c7c3ffc718eea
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
  5: {message:"AlreadySettled"}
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
   * # Events
   * 
   * Emits `settled`.
   */
  settle: ({auction_id}: {auction_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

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
   */
  create_sealed_auction: ({creator, key_id, supply, min_price, bid_ledgers, reveal_ledgers}: {creator: string, key_id: string, supply: u32, min_price: i128, bid_ledgers: u32, reveal_ledgers: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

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
        "AAAAAAAAARtSZXZlYWxzIGBiaWRkZXJgJ3Mgc2VhbGVkIGJpZCBvbiBgYXVjdGlvbl9pZGAgZHVyaW5nIHRoZSByZXZlYWwgcGhhc2UuIFRoZSBjb21taXRtZW50IG11c3QKZXF1YWwgYHNhbHRgIGZvbGxvd2VkIGJ5IHRoZSBiaWctZW5kaWFuIGBwcmljZWAgYW5kIGBxdWFudGl0eWAuCgojIEF1dGhvcml6YXRpb24KCmBiaWRkZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpOb3RGb3VuZGAKLSBgRXJyb3I6OlBoYXNlYAotIGBFcnJvcjo6SW52YWxpZENvbW1pdG1lbnRgAAAAAAZyZXZlYWwAAAAAAAUAAAAAAAAABmJpZGRlcgAAAAAAEwAAAAAAAAAKYXVjdGlvbl9pZAAAAAAABAAAAAAAAAAFcHJpY2UAAAAAAAALAAAAAAAAAAhxdWFudGl0eQAAAAQAAAAAAAAABHNhbHQAAAAOAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAMRTZXR0bGVzIGBhdWN0aW9uX2lkYCBhZnRlciB0aGUgcmV2ZWFsIHBoYXNlIGFuZCByZXR1cm5zIHRoZSBjbGVhcmluZyBwcmljZS4gQW55b25lIGNhbgpzZXR0bGUuCgojIEVycm9ycwoKLSBgRXJyb3I6Ok5vdEZvdW5kYAotIGBFcnJvcjo6QWxyZWFkeVNldHRsZWRgCi0gYEVycm9yOjpQaGFzZWAKCiMgRXZlbnRzCgpFbWl0cyBgc2V0dGxlZGAuAAAABnNldHRsZQAAAAAAAQAAAAAAAAAKYXVjdGlvbl9pZAAAAAAABAAAAAEAAAPpAAAACwAAAAM=",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABQAAAAAAAAAMVW5hdXRob3JpemVkAAAAAQAAAAAAAAAITm90Rm91bmQAAAACAAAAAAAAAAVQaGFzZQAAAAAAAAMAAAAAAAAAEUludmFsaWRDb21taXRtZW50AAAAAAAABAAAAAAAAAAOQWxyZWFkeVNldHRsZWQAAAAAAAU=",
        "AAAAAQAAAAAAAAAAAAAAB0F1Y3Rpb24AAAAACQAAAAAAAAAHYmlkX2VuZAAAAAAEAAAAAAAAAA5jbGVhcmluZ19wcmljZQAAAAAACwAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAAZmaWxsZWQAAAAAAAQAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAJbWluX3ByaWNlAAAAAAAACwAAAAAAAAAKcmV2ZWFsX2VuZAAAAAAABAAAAAAAAAAHc2V0dGxlZAAAAAABAAAAAAAAAAZzdXBwbHkAAAAAAAQ=",
        "AAAAAAAAAQ1DcmVhdGVzIGEgc2VhbGVkLWJpZCBhdWN0aW9uIG9mIGBzdXBwbHlgIGtleXMgb2YgYGtleV9pZGAgd2l0aCBhIG1pbmltdW0gcHJpY2UsIGFuZCByZXR1cm5zCml0cyBpZC4gQmlkcyBhcmUgYWNjZXB0ZWQgZm9yIGBiaWRfbGVkZ2Vyc2AgbGVkZ2VycywgdGhlbiByZXZlYWxlZCBmb3IgYHJldmVhbF9sZWRnZXJzYApsZWRnZXJzLgoKIyBBdXRob3JpemF0aW9uCgpgY3JlYXRvcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6OlBoYXNlYAAAAAAAABVjcmVhdGVfc2VhbGVkX2F1Y3Rpb24AAAAAAAAGAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGc3VwcGx5AAAAAAAEAAAAAAAAAAltaW5fcHJpY2UAAAAAAAALAAAAAAAAAAtiaWRfbGVkZ2VycwAAAAAEAAAAAAAAAA5yZXZlYWxfbGVkZ2VycwAAAAAABAAAAAEAAAPpAAAABAAAAAM=",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    bid: this.txFromJSON<Result<void>>,
        reveal: this.txFromJSON<Result<void>>,
        settle: this.txFromJSON<Result<i128>>,
        create_sealed_auction: this.txFromJSON<Result<u32>>
  }
}