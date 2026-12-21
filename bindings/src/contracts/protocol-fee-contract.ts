// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: protocol-fee-contract
// Interface SHA-256: d1bba7be8e58f4987718d15e01085404c436ae3839131673baa74ec7eb2c61d5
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




export const FeeError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"InvalidSplit"},
  4: {message:"InvalidAmount"},
  5: {message:"ArithmeticOverflow"},
  6: {message:"Deprecated"}
}


export interface FeeSplitUpdatedEvent {
  caller: string;
  new_split: FeeSplit;
  old_split: FeeSplit;
}


export interface ProtocolFeeInitializedEvent {
  admin: string;
  default_split: FeeSplit;
  lp_pool: string;
  staking_pool: string;
  swap_contract: string;
  treasury: string;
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
   * Construct and simulate a set_split transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  set_split: ({caller, split}: {caller: string, split: FeeSplit}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  initialize: ({admin, swap_contract, treasury, lp_pool, staking_pool}: {admin: string, swap_contract: string, treasury: string, lp_pool: string, staking_pool: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a collect_fee transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  collect_fee: ({caller, key_id, amount}: {caller: string, key_id: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_balance: ({destination}: {destination: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a migrate_to_treasury transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Migrates all remaining destination balances to the canonical `TreasuryContract`
   * and disables future `collect_fee` calls on this legacy contract.
   */
  migrate_to_treasury: ({caller, treasury_contract}: {caller: string, treasury_contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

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
      new ContractSpec([ "AAAAAAAAAAAAAAAId2l0aGRyYXcAAAABAAAAAAAAAAtkZXN0aW5hdGlvbgAAAAATAAAAAQAAA+kAAAALAAAH0AAAAAhGZWVFcnJvcg==",
        "AAAAAAAAAAAAAAAJc2V0X3NwbGl0AAAAAAAAAgAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAVzcGxpdAAAAAAAB9AAAAAIRmVlU3BsaXQAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAhGZWVFcnJvcg==",
        "AAAAAAAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAABQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAA1zd2FwX2NvbnRyYWN0AAAAAAAAEwAAAAAAAAAIdHJlYXN1cnkAAAATAAAAAAAAAAdscF9wb29sAAAAABMAAAAAAAAADHN0YWtpbmdfcG9vbAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAAhGZWVFcnJvcg==",
        "AAAABAAAAAAAAAAAAAAACEZlZUVycm9yAAAABgAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAACAAAAAAAAAAxJbnZhbGlkU3BsaXQAAAADAAAAAAAAAA1JbnZhbGlkQW1vdW50AAAAAAAABAAAAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAAFAAAAAAAAAApEZXByZWNhdGVkAAAAAAAG",
        "AAAAAAAAAAAAAAALY29sbGVjdF9mZWUAAAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAACEZlZUVycm9y",
        "AAAAAAAAAAAAAAALZ2V0X2JhbGFuY2UAAAAAAQAAAAAAAAALZGVzdGluYXRpb24AAAAAEwAAAAEAAAAL",
        "AAAAAAAAAJBNaWdyYXRlcyBhbGwgcmVtYWluaW5nIGRlc3RpbmF0aW9uIGJhbGFuY2VzIHRvIHRoZSBjYW5vbmljYWwgYFRyZWFzdXJ5Q29udHJhY3RgCmFuZCBkaXNhYmxlcyBmdXR1cmUgYGNvbGxlY3RfZmVlYCBjYWxscyBvbiB0aGlzIGxlZ2FjeSBjb250cmFjdC4AAAATbWlncmF0ZV90b190cmVhc3VyeQAAAAACAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAAEXRyZWFzdXJ5X2NvbnRyYWN0AAAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAAIRmVlRXJyb3I=",
        "AAAAAQAAAAAAAAAAAAAAFEZlZVNwbGl0VXBkYXRlZEV2ZW50AAAAAwAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAluZXdfc3BsaXQAAAAAAAfQAAAACEZlZVNwbGl0AAAAAAAAAAlvbGRfc3BsaXQAAAAAAAfQAAAACEZlZVNwbGl0",
        "AAAAAQAAAAAAAAAAAAAAG1Byb3RvY29sRmVlSW5pdGlhbGl6ZWRFdmVudAAAAAAGAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAADWRlZmF1bHRfc3BsaXQAAAAAAAfQAAAACEZlZVNwbGl0AAAAAAAAAAdscF9wb29sAAAAABMAAAAAAAAADHN0YWtpbmdfcG9vbAAAABMAAAAAAAAADXN3YXBfY29udHJhY3QAAAAAAAATAAAAAAAAAAh0cmVhc3VyeQAAABM=",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    withdraw: this.txFromJSON<Result<i128>>,
        set_split: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>,
        collect_fee: this.txFromJSON<Result<void>>,
        get_balance: this.txFromJSON<i128>,
        migrate_to_treasury: this.txFromJSON<Result<i128>>
  }
}