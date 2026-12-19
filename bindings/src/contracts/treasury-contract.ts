// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: treasury-contract
// Interface SHA-256: 75b749fd1df9f2731ce5d057ef3f73f32a9f99dd4ee0c7e05614fc783df88d24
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




export type DataKey = {tag: "Admin", values: void} | {tag: "Balance", values: void} | {tag: "Epoch", values: void} | {tag: "EpochHistory", values: readonly [u32]} | {tag: "Collector", values: readonly [string]} | {tag: "TreasuryDest", values: void} | {tag: "LpPool", values: void} | {tag: "StakingPool", values: void} | {tag: "Split", values: void} | {tag: "DestBalance", values: readonly [string]} | {tag: "MigratedBalance", values: readonly [string]};

export const TreasuryError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"InvalidAmount"},
  5: {message:"InvalidSplit"},
  6: {message:"ArithmeticOverflow"},
  7: {message:"InsufficientBalance"},
  8: {message:"LengthMismatch"}
}


export interface EpochDistribution {
  amounts: Array<i128>;
  epoch: u32;
  recipients: Array<string>;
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
   * Construct and simulate a withdraw transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  withdraw: ({destination}: {destination: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_split transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_split: (options?: MethodOptions) => Promise<AssembledTransaction<FeeSplit>>

  /**
   * Construct and simulate a set_split transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  set_split: ({admin, split}: {admin: string, split: FeeSplit}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a distribute transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  distribute: ({recipients, amounts}: {recipients: Array<string>, amounts: Array<i128>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a collect_fee transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Canonical fee collection entrypoint.
   * 
   * Requires `caller` to be an authorized collector, splits `amount` according
   * to the configured `FeeSplit`, and credits either the configured destinations
   * (for push-payment `withdraw`) or the treasury's distributable `Balance`.
   */
  collect_fee: ({caller, key_id, amount}: {caller: string, key_id: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a receive_fee transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Receives fees pushed from another contract (including legacy migration).
   */
  receive_fee: ({amount}: {amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a is_collector transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  is_collector: ({collector}: {collector: string}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a set_collector transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  set_collector: ({admin, collector, authorized}: {admin: string, collector: string, authorized: boolean}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a migrate_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Accounts for legacy balances migrated from a deprecated fee contract.
   */
  migrate_balance: ({admin, source_contract, amount}: {admin: string, source_contract: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_migrated_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_migrated_balance: ({source_contract}: {source_contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_treasury_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_treasury_balance: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a configure_destinations transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  configure_destinations: ({admin, treasury, lp_pool, staking_pool}: {admin: string, treasury: string, lp_pool: string, staking_pool: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_destination_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_destination_balance: ({destination}: {destination: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_distribution_history transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_distribution_history: ({epoch}: {epoch: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Option<EpochDistribution>>>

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
      new ContractSpec([ "AAAAAAAAAAAAAAAId2l0aGRyYXcAAAABAAAAAAAAAAtkZXN0aW5hdGlvbgAAAAATAAAAAQAAA+kAAAALAAAH0AAAAA1UcmVhc3VyeUVycm9yAAAA",
        "AAAAAAAAAAAAAAAJZ2V0X3NwbGl0AAAAAAAAAAAAAAEAAAfQAAAACEZlZVNwbGl0",
        "AAAAAAAAAAAAAAAJc2V0X3NwbGl0AAAAAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAVzcGxpdAAAAAAAB9AAAAAIRmVlU3BsaXQAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UcmVhc3VyeUVycm9yAAAA",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAACwAAAAAAAAAAAAAABUFkbWluAAAAAAAAAAAAAAAAAAAHQmFsYW5jZQAAAAAAAAAAAAAAAAVFcG9jaAAAAAAAAAEAAAAAAAAADEVwb2NoSGlzdG9yeQAAAAEAAAAEAAAAAQAAAAAAAAAJQ29sbGVjdG9yAAAAAAAAAQAAABMAAAAAAAAAAAAAAAxUcmVhc3VyeURlc3QAAAAAAAAAAAAAAAZMcFBvb2wAAAAAAAAAAAAAAAAAC1N0YWtpbmdQb29sAAAAAAAAAAAAAAAABVNwbGl0AAAAAAAAAQAAAAAAAAALRGVzdEJhbGFuY2UAAAAAAQAAABMAAAABAAAAAAAAAA9NaWdyYXRlZEJhbGFuY2UAAAAAAQAAABM=",
        "AAAAAAAAAAAAAAAKZGlzdHJpYnV0ZQAAAAAAAgAAAAAAAAAKcmVjaXBpZW50cwAAAAAD6gAAABMAAAAAAAAAB2Ftb3VudHMAAAAD6gAAAAsAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1UcmVhc3VyeUVycm9yAAAA",
        "AAAAAAAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANVHJlYXN1cnlFcnJvcgAAAA==",
        "AAAAAAAAAQZDYW5vbmljYWwgZmVlIGNvbGxlY3Rpb24gZW50cnlwb2ludC4KClJlcXVpcmVzIGBjYWxsZXJgIHRvIGJlIGFuIGF1dGhvcml6ZWQgY29sbGVjdG9yLCBzcGxpdHMgYGFtb3VudGAgYWNjb3JkaW5nCnRvIHRoZSBjb25maWd1cmVkIGBGZWVTcGxpdGAsIGFuZCBjcmVkaXRzIGVpdGhlciB0aGUgY29uZmlndXJlZCBkZXN0aW5hdGlvbnMKKGZvciBwdXNoLXBheW1lbnQgYHdpdGhkcmF3YCkgb3IgdGhlIHRyZWFzdXJ5J3MgZGlzdHJpYnV0YWJsZSBgQmFsYW5jZWAuAAAAAAALY29sbGVjdF9mZWUAAAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADVRyZWFzdXJ5RXJyb3IAAAA=",
        "AAAAAAAAAEhSZWNlaXZlcyBmZWVzIHB1c2hlZCBmcm9tIGFub3RoZXIgY29udHJhY3QgKGluY2x1ZGluZyBsZWdhY3kgbWlncmF0aW9uKS4AAAALcmVjZWl2ZV9mZWUAAAAAAQAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANVHJlYXN1cnlFcnJvcgAAAA==",
        "AAAAAAAAAAAAAAAMaXNfY29sbGVjdG9yAAAAAQAAAAAAAAAJY29sbGVjdG9yAAAAAAAAEwAAAAEAAAAB",
        "AAAAAAAAAAAAAAANc2V0X2NvbGxlY3RvcgAAAAAAAAMAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAJY29sbGVjdG9yAAAAAAAAEwAAAAAAAAAKYXV0aG9yaXplZAAAAAAAAQAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADVRyZWFzdXJ5RXJyb3IAAAA=",
        "AAAAAAAAAEVBY2NvdW50cyBmb3IgbGVnYWN5IGJhbGFuY2VzIG1pZ3JhdGVkIGZyb20gYSBkZXByZWNhdGVkIGZlZSBjb250cmFjdC4AAAAAAAAPbWlncmF0ZV9iYWxhbmNlAAAAAAMAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAPc291cmNlX2NvbnRyYWN0AAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADVRyZWFzdXJ5RXJyb3IAAAA=",
        "AAAABAAAAAAAAAAAAAAADVRyZWFzdXJ5RXJyb3IAAAAAAAAIAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAAA1JbnZhbGlkQW1vdW50AAAAAAAABAAAAAAAAAAMSW52YWxpZFNwbGl0AAAABQAAAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAAGAAAAAAAAABNJbnN1ZmZpY2llbnRCYWxhbmNlAAAAAAcAAAAAAAAADkxlbmd0aE1pc21hdGNoAAAAAAAI",
        "AAAAAQAAAAAAAAAAAAAAEUVwb2NoRGlzdHJpYnV0aW9uAAAAAAAAAwAAAAAAAAAHYW1vdW50cwAAAAPqAAAACwAAAAAAAAAFZXBvY2gAAAAAAAAEAAAAAAAAAApyZWNpcGllbnRzAAAAAAPqAAAAEw==",
        "AAAAAAAAAAAAAAAUZ2V0X21pZ3JhdGVkX2JhbGFuY2UAAAABAAAAAAAAAA9zb3VyY2VfY29udHJhY3QAAAAAEwAAAAEAAAAL",
        "AAAAAAAAAAAAAAAUZ2V0X3RyZWFzdXJ5X2JhbGFuY2UAAAAAAAAAAQAAAAs=",
        "AAAAAAAAAAAAAAAWY29uZmlndXJlX2Rlc3RpbmF0aW9ucwAAAAAABAAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAh0cmVhc3VyeQAAABMAAAAAAAAAB2xwX3Bvb2wAAAAAEwAAAAAAAAAMc3Rha2luZ19wb29sAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADVRyZWFzdXJ5RXJyb3IAAAA=",
        "AAAAAAAAAAAAAAAXZ2V0X2Rlc3RpbmF0aW9uX2JhbGFuY2UAAAAAAQAAAAAAAAALZGVzdGluYXRpb24AAAAAEwAAAAEAAAAL",
        "AAAAAAAAAAAAAAAYZ2V0X2Rpc3RyaWJ1dGlvbl9oaXN0b3J5AAAAAQAAAAAAAAAFZXBvY2gAAAAAAAAEAAAAAQAAA+gAAAfQAAAAEUVwb2NoRGlzdHJpYnV0aW9uAAAA",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    withdraw: this.txFromJSON<Result<i128>>,
        get_split: this.txFromJSON<FeeSplit>,
        set_split: this.txFromJSON<Result<void>>,
        distribute: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>,
        collect_fee: this.txFromJSON<Result<void>>,
        receive_fee: this.txFromJSON<Result<void>>,
        is_collector: this.txFromJSON<boolean>,
        set_collector: this.txFromJSON<Result<void>>,
        migrate_balance: this.txFromJSON<Result<void>>,
        get_migrated_balance: this.txFromJSON<i128>,
        get_treasury_balance: this.txFromJSON<i128>,
        configure_destinations: this.txFromJSON<Result<void>>,
        get_destination_balance: this.txFromJSON<i128>,
        get_distribution_history: this.txFromJSON<Option<EpochDistribution>>
  }
}