// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: reserve-contract
// Interface SHA-256: 631b0d7188eb7abbd5e56b1f982714565c7a5cc6aa8a8175b7d90e75fcc97737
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




export type DataKey = {tag: "Admin", values: void} | {tag: "Reserve", values: readonly [string]} | {tag: "Liabilities", values: void} | {tag: "TotalReserve", values: void};

export const ReserveError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"NotPositiveAmount"},
  4: {message:"ArithmeticOverflow"},
  5: {message:"InsufficientReserve"},
  6: {message:"ExceedsDeploymentCap"}
}


export interface LiabilitiesSetEvent {
  admin: string;
  amount: i128;
  ledger: u32;
}


export interface ReserveAccruedEvent {
  accrued: i128;
  key_id: string;
  new_balance: i128;
}


export interface ReserveDeployedEvent {
  amount: i128;
  key_id: string;
  new_balance: i128;
}


export interface ReserveInitializedEvent {
  admin: string;
  ledger: u32;
}

export interface Client {
  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a is_solvent transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  is_solvent: ({liabilities}: {liabilities: i128}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a accrue_reserve transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Accrues 5% of the swap fee amount into the reserve for `key_id`.
   */
  accrue_reserve: ({key_id, fee_amount}: {key_id: string, fee_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a deploy_reserve transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Deploys reserve to the bonding curve, up to 50% of its current reserve.
   */
  deploy_reserve: ({key_id, amount}: {key_id: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a total_reserves transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  total_reserves: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_reserve_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_reserve_balance: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a set_outstanding_liabilities transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  set_outstanding_liabilities: ({amount}: {amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABAAAAAAAAAAAAAAABUFkbWluAAAAAAAAAQAAAAAAAAAHUmVzZXJ2ZQAAAAABAAAAEwAAAAAAAAAAAAAAC0xpYWJpbGl0aWVzAAAAAAAAAAAAAAAADFRvdGFsUmVzZXJ2ZQ==",
        "AAAAAAAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAMUmVzZXJ2ZUVycm9y",
        "AAAAAAAAAAAAAAAKaXNfc29sdmVudAAAAAAAAQAAAAAAAAALbGlhYmlsaXRpZXMAAAAACwAAAAEAAAAB",
        "AAAAAAAAAEBBY2NydWVzIDUlIG9mIHRoZSBzd2FwIGZlZSBhbW91bnQgaW50byB0aGUgcmVzZXJ2ZSBmb3IgYGtleV9pZGAuAAAADmFjY3J1ZV9yZXNlcnZlAAAAAAACAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAACmZlZV9hbW91bnQAAAAAAAsAAAABAAAD6QAAAAsAAAfQAAAADFJlc2VydmVFcnJvcg==",
        "AAAAAAAAAEdEZXBsb3lzIHJlc2VydmUgdG8gdGhlIGJvbmRpbmcgY3VydmUsIHVwIHRvIDUwJSBvZiBpdHMgY3VycmVudCByZXNlcnZlLgAAAAAOZGVwbG95X3Jlc2VydmUAAAAAAAIAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAMUmVzZXJ2ZUVycm9y",
        "AAAAAAAAAAAAAAAOdG90YWxfcmVzZXJ2ZXMAAAAAAAAAAAABAAAACw==",
        "AAAABAAAAAAAAAAAAAAADFJlc2VydmVFcnJvcgAAAAYAAAAAAAAAEkFscmVhZHlJbml0aWFsaXplZAAAAAAAAQAAAAAAAAAOTm90SW5pdGlhbGl6ZWQAAAAAAAIAAAAAAAAAEU5vdFBvc2l0aXZlQW1vdW50AAAAAAAAAwAAAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAAEAAAAAAAAABNJbnN1ZmZpY2llbnRSZXNlcnZlAAAAAAUAAAAAAAAAFEV4Y2VlZHNEZXBsb3ltZW50Q2FwAAAABg==",
        "AAAAAAAAAAAAAAATZ2V0X3Jlc2VydmVfYmFsYW5jZQAAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAACw==",
        "AAAAAAAAAAAAAAAbc2V0X291dHN0YW5kaW5nX2xpYWJpbGl0aWVzAAAAAAEAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADFJlc2VydmVFcnJvcg==",
        "AAAAAQAAAAAAAAAAAAAAE0xpYWJpbGl0aWVzU2V0RXZlbnQAAAAAAwAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAABmxlZGdlcgAAAAAABA==",
        "AAAAAQAAAAAAAAAAAAAAE1Jlc2VydmVBY2NydWVkRXZlbnQAAAAAAwAAAAAAAAAHYWNjcnVlZAAAAAALAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAC25ld19iYWxhbmNlAAAAAAs=",
        "AAAAAQAAAAAAAAAAAAAAFFJlc2VydmVEZXBsb3llZEV2ZW50AAAAAwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAC25ld19iYWxhbmNlAAAAAAs=",
        "AAAAAQAAAAAAAAAAAAAAF1Jlc2VydmVJbml0aWFsaXplZEV2ZW50AAAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGbGVkZ2VyAAAAAAAE" ]),
      options
    )
  }
  public readonly fromJSON = {
    initialize: this.txFromJSON<Result<void>>,
        is_solvent: this.txFromJSON<boolean>,
        accrue_reserve: this.txFromJSON<Result<i128>>,
        deploy_reserve: this.txFromJSON<Result<void>>,
        total_reserves: this.txFromJSON<i128>,
        get_reserve_balance: this.txFromJSON<i128>,
        set_outstanding_liabilities: this.txFromJSON<Result<void>>
  }
}