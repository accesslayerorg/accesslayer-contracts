// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: safe-mode-contract
// Interface SHA-256: 9646cda4eecadabd85620fa1b694736b9031726b3fd5e7e36fa489465a83eb5a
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




export enum Mode {
  Normal = 0,
  SafeMode = 1,
  Paused = 2,
}

export const Errors = {
  1: {message:"NotInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"SafeMode"},
  4: {message:"Paused"},
  5: {message:"Timelock"}
}

export enum Action {
  Risk = 0,
  Exit = 1,
  Admin = 2,
}


export interface ModeChangedEvent {
  admin: string;
  new_mode: Mode;
  old_mode: Mode;
  reason: string;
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
   * Construct and simulate a mode transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the current mode.
   *
   * # Errors
   *
   * - `Error::NotInitialized`
   */
  mode: (options?: MethodOptions) => Promise<AssembledTransaction<Result<Mode>>>

  /**
   * Construct and simulate a set_mode transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Switches the contract to `mode` and records `reason`.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `Error::NotInitialized`
   * - `Error::Unauthorized`
   * - `Error::Timelock`
   *
   * # Events
   *
   * Emits `mode`.
   */
  set_mode: ({admin, mode, reason}: {admin: string, mode: Mode, reason: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract with `admin` and the `Normal` mode.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `Error::Unauthorized`
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a require_mode transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Succeeds when the current mode allows `action`. Other contracts call this before an action.
   *
   * # Errors
   *
   * - `Error::NotInitialized`
   * - `Error::SafeMode`
   * - `Error::Paused`
   */
  require_mode: ({action}: {action: Action}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a activate_normal transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the contract to `Normal` mode.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `Error::NotInitialized`
   * - `Error::Unauthorized`
   * - `Error::Timelock`
   */
  activate_normal: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAD5SZXR1cm5zIHRoZSBjdXJyZW50IG1vZGUuCgojIEVycm9ycwoKLSBgRXJyb3I6Ok5vdEluaXRpYWxpemVkYAAAAAAABG1vZGUAAAAAAAAAAQAAA+kAAAfQAAAABE1vZGUAAAAD",
        "AAAAAwAAAAAAAAAAAAAABE1vZGUAAAADAAAAAAAAAAZOb3JtYWwAAAAAAAAAAAAAAAAACFNhZmVNb2RlAAAAAQAAAAAAAAAGUGF1c2VkAAAAAAAC",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABQAAAAAAAAAOTm90SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADFVuYXV0aG9yaXplZAAAAAIAAAAAAAAACFNhZmVNb2RlAAAAAwAAAAAAAAAGUGF1c2VkAAAAAAAEAAAAAAAAAAhUaW1lbG9jawAAAAU=",
        "AAAAAAAAANJTd2l0Y2hlcyB0aGUgY29udHJhY3QgdG8gYG1vZGVgIGFuZCByZWNvcmRzIGByZWFzb25gLgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpOb3RJbml0aWFsaXplZGAKLSBgRXJyb3I6OlVuYXV0aG9yaXplZGAKLSBgRXJyb3I6OlRpbWVsb2NrYAoKIyBFdmVudHMKCkVtaXRzIGBtb2RlYC4AAAAAAAhzZXRfbW9kZQAAAAMAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAEbW9kZQAAB9AAAAAETW9kZQAAAAAAAAAGcmVhc29uAAAAAAAQAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAwAAAAAAAAAAAAAABkFjdGlvbgAAAAAAAwAAAAAAAAAEUmlzawAAAAAAAAAAAAAABEV4aXQAAAABAAAAAAAAAAVBZG1pbgAAAAAAAAI=",
        "AAAAAAAAAJJJbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBgYWRtaW5gIGFuZCB0aGUgYE5vcm1hbGAgbW9kZS4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBFcnJvcjo6VW5hdXRob3JpemVkYAAAAAAACmluaXRpYWxpemUAAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAAD",
        "AAAAAAAAAKZTdWNjZWVkcyB3aGVuIHRoZSBjdXJyZW50IG1vZGUgYWxsb3dzIGBhY3Rpb25gLiBPdGhlciBjb250cmFjdHMgY2FsbCB0aGlzIGJlZm9yZSBhbiBhY3Rpb24uCgojIEVycm9ycwoKLSBgRXJyb3I6Ok5vdEluaXRpYWxpemVkYAotIGBFcnJvcjo6U2FmZU1vZGVgCi0gYEVycm9yOjpQYXVzZWRgAAAAAAAMcmVxdWlyZV9tb2RlAAAAAQAAAAAAAAAGYWN0aW9uAAAAAAfQAAAABkFjdGlvbgAAAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAKpSZXR1cm5zIHRoZSBjb250cmFjdCB0byBgTm9ybWFsYCBtb2RlLgoKIyBBdXRob3JpemF0aW9uCgpgYWRtaW5gIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYEVycm9yOjpOb3RJbml0aWFsaXplZGAKLSBgRXJyb3I6OlVuYXV0aG9yaXplZGAKLSBgRXJyb3I6OlRpbWVsb2NrYAAAAAAAD2FjdGl2YXRlX25vcm1hbAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAQAAAAAAAAAAAAAAEE1vZGVDaGFuZ2VkRXZlbnQAAAAEAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAACG5ld19tb2RlAAAH0AAAAARNb2RlAAAAAAAAAAhvbGRfbW9kZQAAB9AAAAAETW9kZQAAAAAAAAAGcmVhc29uAAAAAAAQ",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    mode: this.txFromJSON<Result<Mode>>,
        set_mode: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>,
        require_mode: this.txFromJSON<Result<void>>,
        activate_normal: this.txFromJSON<Result<void>>
  }
}