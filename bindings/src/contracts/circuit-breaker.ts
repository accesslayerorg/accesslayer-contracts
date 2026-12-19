// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: circuit-breaker
// Interface SHA-256: 8b76ed7ad0e001bc99181109d62f976bad49dbc7abe83960ef6d299fc27f5ec2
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





export interface Thresholds {
  max_hourly_volume: i128;
  max_single_swap_impact_bps: u32;
  max_swaps_per_block: u32;
}

export type ThresholdType = {tag: "HourlyVolume", values: void} | {tag: "PriceImpact", values: void} | {tag: "SwapsPerBlock", values: void};

export const CircuitBreakerError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"InvalidThreshold"},
  4: {message:"CircuitBreakerActive"},
  5: {message:"ArithmeticOverflow"}
}

export interface Client {
  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  initialize: ({admin, swap_contract, thresholds}: {admin: string, swap_contract: string, thresholds: Thresholds}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a record_swap transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns false if this swap tripped the breaker. The caller must then
   * abort its own swap; returning an error here would roll back the trip.
   */
  record_swap: ({caller, key_id, amount, price_impact_bps}: {caller: string, key_id: string, amount: i128, price_impact_bps: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<boolean>>>

  /**
   * Construct and simulate a is_suspended transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  is_suspended: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a resume_trading transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  resume_trading: ({caller, key_id}: {caller: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a configure_thresholds transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  configure_thresholds: ({caller, thresholds}: {caller: string, thresholds: Thresholds}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a assert_trading_enabled transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  assert_trading_enabled: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAwAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAA1zd2FwX2NvbnRyYWN0AAAAAAAAEwAAAAAAAAAKdGhyZXNob2xkcwAAAAAH0AAAAApUaHJlc2hvbGRzAAAAAAABAAAD6QAAA+0AAAAAAAAH0AAAABNDaXJjdWl0QnJlYWtlckVycm9yAA==",
        "AAAAAAAAAIpSZXR1cm5zIGZhbHNlIGlmIHRoaXMgc3dhcCB0cmlwcGVkIHRoZSBicmVha2VyLiBUaGUgY2FsbGVyIG11c3QgdGhlbgphYm9ydCBpdHMgb3duIHN3YXA7IHJldHVybmluZyBhbiBlcnJvciBoZXJlIHdvdWxkIHJvbGwgYmFjayB0aGUgdHJpcC4AAAAAAAtyZWNvcmRfc3dhcAAAAAAEAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAABBwcmljZV9pbXBhY3RfYnBzAAAABAAAAAEAAAPpAAAAAQAAB9AAAAATQ2lyY3VpdEJyZWFrZXJFcnJvcgA=",
        "AAAAAAAAAAAAAAAMaXNfc3VzcGVuZGVkAAAAAQAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAAAE=",
        "AAAAAQAAAAAAAAAAAAAAClRocmVzaG9sZHMAAAAAAAMAAAAAAAAAEW1heF9ob3VybHlfdm9sdW1lAAAAAAAACwAAAAAAAAAabWF4X3NpbmdsZV9zd2FwX2ltcGFjdF9icHMAAAAAAAQAAAAAAAAAE21heF9zd2Fwc19wZXJfYmxvY2sAAAAABA==",
        "AAAAAAAAAAAAAAAOcmVzdW1lX3RyYWRpbmcAAAAAAAIAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAATQ2lyY3VpdEJyZWFrZXJFcnJvcgA=",
        "AAAAAgAAAAAAAAAAAAAADVRocmVzaG9sZFR5cGUAAAAAAAADAAAAAAAAAAAAAAAMSG91cmx5Vm9sdW1lAAAAAAAAAAAAAAALUHJpY2VJbXBhY3QAAAAAAAAAAAAAAAANU3dhcHNQZXJCbG9jawAAAA==",
        "AAAAAAAAAAAAAAAUY29uZmlndXJlX3RocmVzaG9sZHMAAAACAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAACnRocmVzaG9sZHMAAAAAB9AAAAAKVGhyZXNob2xkcwAAAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAATQ2lyY3VpdEJyZWFrZXJFcnJvcgA=",
        "AAAABAAAAAAAAAAAAAAAE0NpcmN1aXRCcmVha2VyRXJyb3IAAAAABQAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAACAAAAAAAAABBJbnZhbGlkVGhyZXNob2xkAAAAAwAAAAAAAAAUQ2lyY3VpdEJyZWFrZXJBY3RpdmUAAAAEAAAAAAAAABJBcml0aG1ldGljT3ZlcmZsb3cAAAAAAAU=",
        "AAAAAAAAAAAAAAAWYXNzZXJ0X3RyYWRpbmdfZW5hYmxlZAAAAAAAAQAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAATQ2lyY3VpdEJyZWFrZXJFcnJvcgA=" ]),
      options
    )
  }
  public readonly fromJSON = {
    initialize: this.txFromJSON<Result<void>>,
        record_swap: this.txFromJSON<Result<boolean>>,
        is_suspended: this.txFromJSON<boolean>,
        resume_trading: this.txFromJSON<Result<void>>,
        configure_thresholds: this.txFromJSON<Result<void>>,
        assert_trading_enabled: this.txFromJSON<Result<void>>
  }
}