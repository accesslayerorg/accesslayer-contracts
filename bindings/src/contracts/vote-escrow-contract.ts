// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: vote-escrow-contract
// Interface SHA-256: bc42f1c2d69169286b1bbebbf39a1115452f330f7dda2f2d106c6a1ff12ced78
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





export interface Lock {
  amount: i128;
  created_at: u64;
  holder: string;
  id: u64;
  key_id: string;
  unlock_ledger: u64;
}

export const Errors = {
  1: {message:"InvalidAmount"},
  2: {message:"InvalidUnlock"},
  3: {message:"LockNotFound"},
  4: {message:"LockActive"},
  5: {message:"CannotShorten"},
  6: {message:"Overflow"}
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
   * Construct and simulate a lock transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Locks `amount` of `key_id` for `holder` until `unlock_ledger` and returns the lock id. The
   * lock length must be within the minimum and maximum lock periods.
   *
   * # Authorization
   *
   * `holder` must authorize the call.
   *
   * # Errors
   *
   * - `Error::InvalidAmount`
   * - `Error::InvalidUnlock`
   * - `Error::Overflow`
   *
   * # Events
   *
   * Emits `locked`.
   */
  lock: ({holder, key_id, amount, unlock_ledger}: {holder: string, key_id: string, amount: i128, unlock_ledger: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a get_lock transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns lock `id`, if it exists.
   */
  get_lock: ({id}: {id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Option<Lock>>>

  /**
   * Construct and simulate a withdraw transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Withdraws lock `id` after its unlock ledger and returns the locked amount.
   *
   * # Authorization
   *
   * `holder` must authorize the call.
   *
   * # Errors
   *
   * - `Error::LockNotFound`
   * - `Error::LockActive`
   *
   * # Events
   *
   * Emits `withdraw`.
   */
  withdraw: ({holder, id}: {holder: string, id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a extend_lock transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Moves the unlock ledger of lock `id` later, within the maximum lock period.
   *
   * # Authorization
   *
   * `holder` must authorize the call.
   *
   * # Errors
   *
   * - `Error::LockNotFound`
   * - `Error::CannotShorten`
   *
   * # Events
   *
   * Emits `extended`.
   */
  extend_lock: ({holder, id, new_unlock_ledger}: {holder: string, id: u64, new_unlock_ledger: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a voting_power transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the voting power of lock `id` at `at_ledger`. Power decays linearly to 0 at the
   * unlock ledger.
   *
   * # Errors
   *
   * - `Error::LockNotFound`
   * - `Error::Overflow`
   */
  voting_power: ({id, at_ledger}: {id: u64, at_ledger: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a increase_lock transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Adds `amount` to lock `id`.
   *
   * # Authorization
   *
   * `holder` must authorize the call.
   *
   * # Errors
   *
   * - `Error::InvalidAmount`
   * - `Error::LockNotFound`
   * - `Error::Overflow`
   */
  increase_lock: ({holder, id, amount}: {holder: string, id: u64, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAATtMb2NrcyBgYW1vdW50YCBvZiBga2V5X2lkYCBmb3IgYGhvbGRlcmAgdW50aWwgYHVubG9ja19sZWRnZXJgIGFuZCByZXR1cm5zIHRoZSBsb2NrIGlkLiBUaGUKbG9jayBsZW5ndGggbXVzdCBiZSB3aXRoaW4gdGhlIG1pbmltdW0gYW5kIG1heGltdW0gbG9jayBwZXJpb2RzLgoKIyBBdXRob3JpemF0aW9uCgpgaG9sZGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBFcnJvcjo6SW52YWxpZEFtb3VudGAKLSBgRXJyb3I6OkludmFsaWRVbmxvY2tgCi0gYEVycm9yOjpPdmVyZmxvd2AKCiMgRXZlbnRzCgpFbWl0cyBgbG9ja2VkYC4AAAAABGxvY2sAAAAEAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAA11bmxvY2tfbGVkZ2VyAAAAAAAABgAAAAEAAAPpAAAABgAAAAM=",
        "AAAAAQAAAAAAAAAAAAAABExvY2sAAAAGAAAAAAAAAAZhbW91bnQAAAAAAAsAAAAAAAAACmNyZWF0ZWRfYXQAAAAAAAYAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAAAAAACaWQAAAAAAAYAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAANdW5sb2NrX2xlZGdlcgAAAAAAAAY=",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAABgAAAAAAAAANSW52YWxpZEFtb3VudAAAAAAAAAEAAAAAAAAADUludmFsaWRVbmxvY2sAAAAAAAACAAAAAAAAAAxMb2NrTm90Rm91bmQAAAADAAAAAAAAAApMb2NrQWN0aXZlAAAAAAAEAAAAAAAAAA1DYW5ub3RTaG9ydGVuAAAAAAAABQAAAAAAAAAIT3ZlcmZsb3cAAAAG",
        "AAAAAAAAACBSZXR1cm5zIGxvY2sgYGlkYCwgaWYgaXQgZXhpc3RzLgAAAAhnZXRfbG9jawAAAAEAAAAAAAAAAmlkAAAAAAAGAAAAAQAAA+gAAAfQAAAABExvY2s=",
        "AAAAAAAAANRXaXRoZHJhd3MgbG9jayBgaWRgIGFmdGVyIGl0cyB1bmxvY2sgbGVkZ2VyIGFuZCByZXR1cm5zIHRoZSBsb2NrZWQgYW1vdW50LgoKIyBBdXRob3JpemF0aW9uCgpgaG9sZGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBFcnJvcjo6TG9ja05vdEZvdW5kYAotIGBFcnJvcjo6TG9ja0FjdGl2ZWAKCiMgRXZlbnRzCgpFbWl0cyBgd2l0aGRyYXdgLgAAAAh3aXRoZHJhdwAAAAIAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAAAAAACaWQAAAAAAAYAAAABAAAD6QAAAAsAAAAD",
        "AAAAAAAAANhNb3ZlcyB0aGUgdW5sb2NrIGxlZGdlciBvZiBsb2NrIGBpZGAgbGF0ZXIsIHdpdGhpbiB0aGUgbWF4aW11bSBsb2NrIHBlcmlvZC4KCiMgQXV0aG9yaXphdGlvbgoKYGhvbGRlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6OkxvY2tOb3RGb3VuZGAKLSBgRXJyb3I6OkNhbm5vdFNob3J0ZW5gCgojIEV2ZW50cwoKRW1pdHMgYGV4dGVuZGVkYC4AAAALZXh0ZW5kX2xvY2sAAAAAAwAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAAAAAAJpZAAAAAAABgAAAAAAAAARbmV3X3VubG9ja19sZWRnZXIAAAAAAAAGAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAJ1SZXR1cm5zIHRoZSB2b3RpbmcgcG93ZXIgb2YgbG9jayBgaWRgIGF0IGBhdF9sZWRnZXJgLiBQb3dlciBkZWNheXMgbGluZWFybHkgdG8gMCBhdCB0aGUKdW5sb2NrIGxlZGdlci4KCiMgRXJyb3JzCgotIGBFcnJvcjo6TG9ja05vdEZvdW5kYAotIGBFcnJvcjo6T3ZlcmZsb3dgAAAAAAAADHZvdGluZ19wb3dlcgAAAAIAAAAAAAAAAmlkAAAAAAAGAAAAAAAAAAlhdF9sZWRnZXIAAAAAAAAGAAAAAQAAA+kAAAALAAAAAw==",
        "AAAAAAAAAJ9BZGRzIGBhbW91bnRgIHRvIGxvY2sgYGlkYC4KCiMgQXV0aG9yaXphdGlvbgoKYGhvbGRlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgRXJyb3I6OkludmFsaWRBbW91bnRgCi0gYEVycm9yOjpMb2NrTm90Rm91bmRgCi0gYEVycm9yOjpPdmVyZmxvd2AAAAAADWluY3JlYXNlX2xvY2sAAAAAAAADAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAAAmlkAAAAAAAGAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    lock: this.txFromJSON<Result<u64>>,
        get_lock: this.txFromJSON<Option<Lock>>,
        withdraw: this.txFromJSON<Result<i128>>,
        extend_lock: this.txFromJSON<Result<void>>,
        voting_power: this.txFromJSON<Result<i128>>,
        increase_lock: this.txFromJSON<Result<void>>
  }
}