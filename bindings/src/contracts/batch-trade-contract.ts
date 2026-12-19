// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: batch-trade-contract
// Interface SHA-256: 67ef8d82ad2c54d435589a2c88cddd3f9c207a6a60e605631c34ad863ac7782f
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




export const Errors = {
  1: {message:"TooManyItems"},
  2: {message:"InvalidAmount"},
  3: {message:"SlippageExceeded"},
  4: {message:"Overflow"},
  5: {message:"InvalidMarket"}
}


export interface SwapItem {
  amount: i128;
  direction: Direction;
  key_id: string;
  max_slippage_bps: u32;
}

export enum Direction {
  Buy = 0,
  Sell = 1,
}


export interface KeyMarket {
  buy_price: i128;
  fee_bps: u32;
  liquidity: i128;
  sell_price: i128;
}


export interface SwapResult {
  fee: i128;
  input: i128;
  key_id: string;
  output: i128;
  price_impact_bps: u32;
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
   * Construct and simulate a batch_swap transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  batch_swap: ({caller, items}: {caller: string, items: Array<SwapItem>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Array<SwapResult>>>>

  /**
   * Construct and simulate a set_market transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  set_market: ({key, market}: {key: string, market: KeyMarket}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a get_batch_quote transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_batch_quote: ({items}: {items: Array<SwapItem>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Array<SwapResult>>>>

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
      new ContractSpec([ "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABQAAAAAAAAAMVG9vTWFueUl0ZW1zAAAAAQAAAAAAAAANSW52YWxpZEFtb3VudAAAAAAAAAIAAAAAAAAAEFNsaXBwYWdlRXhjZWVkZWQAAAADAAAAAAAAAAhPdmVyZmxvdwAAAAQAAAAAAAAADUludmFsaWRNYXJrZXQAAAAAAAAF",
        "AAAAAAAAAAAAAAAKYmF0Y2hfc3dhcAAAAAAAAgAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAAAAAAVpdGVtcwAAAAAAA+oAAAfQAAAACFN3YXBJdGVtAAAAAQAAA+kAAAPqAAAH0AAAAApTd2FwUmVzdWx0AAAAAAAD",
        "AAAAAAAAAAAAAAAKc2V0X21hcmtldAAAAAAAAgAAAAAAAAADa2V5AAAAABMAAAAAAAAABm1hcmtldAAAAAAH0AAAAAlLZXlNYXJrZXQAAAAAAAAA",
        "AAAAAQAAAAAAAAAAAAAACFN3YXBJdGVtAAAABAAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAlkaXJlY3Rpb24AAAAAAAfQAAAACURpcmVjdGlvbgAAAAAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAABBtYXhfc2xpcHBhZ2VfYnBzAAAABA==",
        "AAAAAwAAAAAAAAAAAAAACURpcmVjdGlvbgAAAAAAAAIAAAAAAAAAA0J1eQAAAAAAAAAAAAAAAARTZWxsAAAAAQ==",
        "AAAAAQAAAAAAAAAAAAAACUtleU1hcmtldAAAAAAAAAQAAAAAAAAACWJ1eV9wcmljZQAAAAAAAAsAAAAAAAAAB2ZlZV9icHMAAAAABAAAAAAAAAAJbGlxdWlkaXR5AAAAAAAACwAAAAAAAAAKc2VsbF9wcmljZQAAAAAACw==",
        "AAAAAQAAAAAAAAAAAAAAClN3YXBSZXN1bHQAAAAAAAUAAAAAAAAAA2ZlZQAAAAALAAAAAAAAAAVpbnB1dAAAAAAAAAsAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGb3V0cHV0AAAAAAALAAAAAAAAABBwcmljZV9pbXBhY3RfYnBzAAAABA==",
        "AAAAAAAAAAAAAAAPZ2V0X2JhdGNoX3F1b3RlAAAAAAEAAAAAAAAABWl0ZW1zAAAAAAAD6gAAB9AAAAAIU3dhcEl0ZW0AAAABAAAD6QAAA+oAAAfQAAAAClN3YXBSZXN1bHQAAAAAAAM=",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    batch_swap: this.txFromJSON<Result<Array<SwapResult>>>,
        set_market: this.txFromJSON<null>,
        get_batch_quote: this.txFromJSON<Result<Array<SwapResult>>>
  }
}