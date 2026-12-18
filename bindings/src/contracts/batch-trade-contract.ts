// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: batch-trade-contract
// Interface SHA-256: ebc791477df96e750f67d1ae24e366146e2ac8e7f463a35b93db98e346531849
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
  4: {message:"Overflow"}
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

export interface Client {
  /**
   * Construct and simulate a batch_swap transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Quotes every swap in `items` and records the batch for `caller`. The whole batch fails if
   * any item's price impact is above its `max_slippage_bps`.
   * 
   * # Authorization
   * 
   * `caller` must authorize the call.
   * 
   * # Errors
   * 
   * - `Error::SlippageExceeded`
   * - `Error::TooManyItems`
   * - `Error::InvalidAmount`
   * - `Error::Overflow`
   * 
   * # Events
   * 
   * Emits `batch`.
   */
  batch_swap: ({caller, items}: {caller: string, items: Array<SwapItem>}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Array<SwapResult>>>>

  /**
   * Construct and simulate a set_market transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Stores the buy and sell price used to quote trades of `key`. The contract does not check
   * authorization, so any caller can overwrite a market price.
   */
  set_market: ({key, market}: {key: string, market: KeyMarket}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a get_batch_quote transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Quotes every swap in `items` without moving funds. A key with no stored market uses a buy
   * and sell price of `1_000_000`.
   * 
   * # Errors
   * 
   * - `Error::TooManyItems`
   * - `Error::InvalidAmount`
   * - `Error::Overflow`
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
      new ContractSpec([ "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABAAAAAAAAAAMVG9vTWFueUl0ZW1zAAAAAQAAAAAAAAANSW52YWxpZEFtb3VudAAAAAAAAAIAAAAAAAAAEFNsaXBwYWdlRXhjZWVkZWQAAAADAAAAAAAAAAhPdmVyZmxvdwAAAAQ=",
        "AAAAAAAAAUxRdW90ZXMgZXZlcnkgc3dhcCBpbiBgaXRlbXNgIGFuZCByZWNvcmRzIHRoZSBiYXRjaCBmb3IgYGNhbGxlcmAuIFRoZSB3aG9sZSBiYXRjaCBmYWlscyBpZgphbnkgaXRlbSdzIHByaWNlIGltcGFjdCBpcyBhYm92ZSBpdHMgYG1heF9zbGlwcGFnZV9icHNgLgoKIyBBdXRob3JpemF0aW9uCgpgY2FsbGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBFcnJvcjo6U2xpcHBhZ2VFeGNlZWRlZGAKLSBgRXJyb3I6OlRvb01hbnlJdGVtc2AKLSBgRXJyb3I6OkludmFsaWRBbW91bnRgCi0gYEVycm9yOjpPdmVyZmxvd2AKCiMgRXZlbnRzCgpFbWl0cyBgYmF0Y2hgLgAAAApiYXRjaF9zd2FwAAAAAAACAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAABWl0ZW1zAAAAAAAD6gAAB9AAAAAIU3dhcEl0ZW0AAAABAAAD6QAAA+oAAAfQAAAAClN3YXBSZXN1bHQAAAAAAAM=",
        "AAAAAAAAAJNTdG9yZXMgdGhlIGJ1eSBhbmQgc2VsbCBwcmljZSB1c2VkIHRvIHF1b3RlIHRyYWRlcyBvZiBga2V5YC4gVGhlIGNvbnRyYWN0IGRvZXMgbm90IGNoZWNrCmF1dGhvcml6YXRpb24sIHNvIGFueSBjYWxsZXIgY2FuIG92ZXJ3cml0ZSBhIG1hcmtldCBwcmljZS4AAAAACnNldF9tYXJrZXQAAAAAAAIAAAAAAAAAA2tleQAAAAATAAAAAAAAAAZtYXJrZXQAAAAAB9AAAAAJS2V5TWFya2V0AAAAAAAAAA==",
        "AAAAAQAAAAAAAAAAAAAACFN3YXBJdGVtAAAABAAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAlkaXJlY3Rpb24AAAAAAAfQAAAACURpcmVjdGlvbgAAAAAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAABBtYXhfc2xpcHBhZ2VfYnBzAAAABA==",
        "AAAAAwAAAAAAAAAAAAAACURpcmVjdGlvbgAAAAAAAAIAAAAAAAAAA0J1eQAAAAAAAAAAAAAAAARTZWxsAAAAAQ==",
        "AAAAAQAAAAAAAAAAAAAACUtleU1hcmtldAAAAAAAAAQAAAAAAAAACWJ1eV9wcmljZQAAAAAAAAsAAAAAAAAAB2ZlZV9icHMAAAAABAAAAAAAAAAJbGlxdWlkaXR5AAAAAAAACwAAAAAAAAAKc2VsbF9wcmljZQAAAAAACw==",
        "AAAAAQAAAAAAAAAAAAAAClN3YXBSZXN1bHQAAAAAAAUAAAAAAAAAA2ZlZQAAAAALAAAAAAAAAAVpbnB1dAAAAAAAAAsAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGb3V0cHV0AAAAAAALAAAAAAAAABBwcmljZV9pbXBhY3RfYnBzAAAABA==",
        "AAAAAAAAAMhRdW90ZXMgZXZlcnkgc3dhcCBpbiBgaXRlbXNgIHdpdGhvdXQgbW92aW5nIGZ1bmRzLiBBIGtleSB3aXRoIG5vIHN0b3JlZCBtYXJrZXQgdXNlcyBhIGJ1eQphbmQgc2VsbCBwcmljZSBvZiBgMV8wMDBfMDAwYC4KCiMgRXJyb3JzCgotIGBFcnJvcjo6VG9vTWFueUl0ZW1zYAotIGBFcnJvcjo6SW52YWxpZEFtb3VudGAKLSBgRXJyb3I6Ok92ZXJmbG93YAAAAA9nZXRfYmF0Y2hfcXVvdGUAAAAAAQAAAAAAAAAFaXRlbXMAAAAAAAPqAAAH0AAAAAhTd2FwSXRlbQAAAAEAAAPpAAAD6gAAB9AAAAAKU3dhcFJlc3VsdAAAAAAAAw==" ]),
      options
    )
  }
  public readonly fromJSON = {
    batch_swap: this.txFromJSON<Result<Array<SwapResult>>>,
        set_market: this.txFromJSON<null>,
        get_batch_quote: this.txFromJSON<Result<Array<SwapResult>>>
  }
}