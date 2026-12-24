// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: personhood-hook
// Interface SHA-256: 9826f275ab62ec3f0a97b0bf7a412f442c8c07ebfe9777fc9c02c2de73a1b59a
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




export const PersonhoodError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"Unauthorized"},
  3: {message:"InvalidAttestation"},
  4: {message:"WalletAlreadyLinked"},
  5: {message:"MaxWalletsReached"},
  6: {message:"CooldownActive"},
  7: {message:"UnverifiedWallet"},
  8: {message:"CapExceeded"},
  9: {message:"AttestationExpired"},
  10: {message:"ArithmeticOverflow"}
}


export interface PersonAttestationData {
  person_id: Buffer;
  valid_until: u64;
  wallet: string;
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
   * Construct and simulate a person_of transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the person id linked to `wallet`, if any.
   */
  person_of: ({wallet}: {wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<Buffer>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the hook with `admin`, the maximum number of wallets one person can link, and
   * the cooldown before a wallet can be unlinked.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `PersonhoodError::AlreadyInitialized`
   */
  initialize: ({admin, max_wallets_per_person, unlink_cooldown}: {admin: string, max_wallets_per_person: u32, unlink_cooldown: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a link_person transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Links `wallet` to `person_id` using an attestation that is valid until `valid_until`.
   * `signature` is only checked to be non-empty; it is not yet verified against the provider.
   *
   * # Authorization
   *
   * `wallet` must authorize the call.
   *
   * # Errors
   *
   * - `PersonhoodError::AttestationExpired`
   * - `PersonhoodError::InvalidAttestation`
   * - `PersonhoodError::WalletAlreadyLinked`
   * - `PersonhoodError::MaxWalletsReached`
   * - `PersonhoodError::ArithmeticOverflow`
   *
   * # Events
   *
   * Emits `person_linked`.
   */
  link_person: ({wallet, person_id, valid_until, signature}: {wallet: string, person_id: Buffer, valid_until: u64, signature: Buffer}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a unlink_person transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Unlinks `wallet` from its person once the unlink cooldown has passed.
   *
   * # Authorization
   *
   * `wallet` must authorize the call.
   *
   * # Errors
   *
   * - `PersonhoodError::UnverifiedWallet`
   * - `PersonhoodError::ArithmeticOverflow`
   * - `PersonhoodError::CooldownActive`
   *
   * # Events
   *
   * Emits `person_unlinked`.
   */
  unlink_person: ({wallet}: {wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a record_purchase transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records a purchase of `amount` of `key_id` by `wallet` and enforces the per-person cap. Keys
   * that do not require personhood are not tracked.
   *
   * # Authorization
   *
   * `wallet` must authorize the call.
   *
   * # Errors
   *
   * - `PersonhoodError::ArithmeticOverflow`
   * - `PersonhoodError::CapExceeded`
   * - `PersonhoodError::UnverifiedWallet`
   */
  record_purchase: ({wallet, key_id, amount, per_person_cap}: {wallet: string, key_id: string, amount: i128, per_person_cap: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_unverified_cap transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets how much of `key_id` a wallet that is not linked to a person can buy. The contract does
   * not check that `creator` owns `key_id`.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   */
  set_unverified_cap: ({creator, key_id, cap}: {creator: string, key_id: string, cap: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_person_purchases transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns how much of `key_id` all wallets of `person_id` have bought.
   */
  get_person_purchases: ({person_id, key_id}: {person_id: Buffer, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a set_personhood_provider transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets the attestor whose signed attestations `link_person` accepts.
   *
   * # Authorization
   *
   * `admin` must authorize the call and must be the stored admin.
   *
   * # Errors
   *
   * - `PersonhoodError::Unauthorized`
   */
  set_personhood_provider: ({admin, attestor}: {admin: string, attestor: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a set_key_requires_personhood transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets whether buyers of `key_id` must be linked to a person. The contract does not check that
   * `creator` owns `key_id`.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   */
  set_key_requires_personhood: ({creator, key_id, required}: {creator: string, key_id: string, required: boolean}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAADFSZXR1cm5zIHRoZSBwZXJzb24gaWQgbGlua2VkIHRvIGB3YWxsZXRgLCBpZiBhbnkuAAAAAAAACXBlcnNvbl9vZgAAAAAAAAEAAAAAAAAABndhbGxldAAAAAAAEwAAAAEAAAPoAAAD7gAAACA=",
        "AAAAAAAAAO1Jbml0aWFsaXplcyB0aGUgaG9vayB3aXRoIGBhZG1pbmAsIHRoZSBtYXhpbXVtIG51bWJlciBvZiB3YWxsZXRzIG9uZSBwZXJzb24gY2FuIGxpbmssIGFuZAp0aGUgY29vbGRvd24gYmVmb3JlIGEgd2FsbGV0IGNhbiBiZSB1bmxpbmtlZC4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBQZXJzb25ob29kRXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGAAAAAAAAAKaW5pdGlhbGl6ZQAAAAAAAwAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAABZtYXhfd2FsbGV0c19wZXJfcGVyc29uAAAAAAAEAAAAAAAAAA91bmxpbmtfY29vbGRvd24AAAAABgAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAD1BlcnNvbmhvb2RFcnJvcgA=",
        "AAAAAAAAAdhMaW5rcyBgd2FsbGV0YCB0byBgcGVyc29uX2lkYCB1c2luZyBhbiBhdHRlc3RhdGlvbiB0aGF0IGlzIHZhbGlkIHVudGlsIGB2YWxpZF91bnRpbGAuCmBzaWduYXR1cmVgIGlzIG9ubHkgY2hlY2tlZCB0byBiZSBub24tZW1wdHk7IGl0IGlzIG5vdCB5ZXQgdmVyaWZpZWQgYWdhaW5zdCB0aGUgcHJvdmlkZXIuCgojIEF1dGhvcml6YXRpb24KCmB3YWxsZXRgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYFBlcnNvbmhvb2RFcnJvcjo6QXR0ZXN0YXRpb25FeHBpcmVkYAotIGBQZXJzb25ob29kRXJyb3I6OkludmFsaWRBdHRlc3RhdGlvbmAKLSBgUGVyc29uaG9vZEVycm9yOjpXYWxsZXRBbHJlYWR5TGlua2VkYAotIGBQZXJzb25ob29kRXJyb3I6Ok1heFdhbGxldHNSZWFjaGVkYAotIGBQZXJzb25ob29kRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKCiMgRXZlbnRzCgpFbWl0cyBgcGVyc29uX2xpbmtlZGAuAAAAC2xpbmtfcGVyc29uAAAAAAQAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAJcGVyc29uX2lkAAAAAAAD7gAAACAAAAAAAAAAC3ZhbGlkX3VudGlsAAAAAAYAAAAAAAAACXNpZ25hdHVyZQAAAAAAAA4AAAABAAAD6QAAA+0AAAAAAAAH0AAAAA9QZXJzb25ob29kRXJyb3IA",
        "AAAAAAAAARpVbmxpbmtzIGB3YWxsZXRgIGZyb20gaXRzIHBlcnNvbiBvbmNlIHRoZSB1bmxpbmsgY29vbGRvd24gaGFzIHBhc3NlZC4KCiMgQXV0aG9yaXphdGlvbgoKYHdhbGxldGAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgUGVyc29uaG9vZEVycm9yOjpVbnZlcmlmaWVkV2FsbGV0YAotIGBQZXJzb25ob29kRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgUGVyc29uaG9vZEVycm9yOjpDb29sZG93bkFjdGl2ZWAKCiMgRXZlbnRzCgpFbWl0cyBgcGVyc29uX3VubGlua2VkYC4AAAAAAA11bmxpbmtfcGVyc29uAAAAAAAAAQAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAPUGVyc29uaG9vZEVycm9yAA==",
        "AAAAAAAAATpSZWNvcmRzIGEgcHVyY2hhc2Ugb2YgYGFtb3VudGAgb2YgYGtleV9pZGAgYnkgYHdhbGxldGAgYW5kIGVuZm9yY2VzIHRoZSBwZXItcGVyc29uIGNhcC4gS2V5cwp0aGF0IGRvIG5vdCByZXF1aXJlIHBlcnNvbmhvb2QgYXJlIG5vdCB0cmFja2VkLgoKIyBBdXRob3JpemF0aW9uCgpgd2FsbGV0YCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBQZXJzb25ob29kRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AKLSBgUGVyc29uaG9vZEVycm9yOjpDYXBFeGNlZWRlZGAKLSBgUGVyc29uaG9vZEVycm9yOjpVbnZlcmlmaWVkV2FsbGV0YAAAAAAAD3JlY29yZF9wdXJjaGFzZQAAAAAEAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAA5wZXJfcGVyc29uX2NhcAAAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAD1BlcnNvbmhvb2RFcnJvcgA=",
        "AAAABAAAAAAAAAAAAAAAD1BlcnNvbmhvb2RFcnJvcgAAAAAKAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADFVuYXV0aG9yaXplZAAAAAIAAAAAAAAAEkludmFsaWRBdHRlc3RhdGlvbgAAAAAAAwAAAAAAAAATV2FsbGV0QWxyZWFkeUxpbmtlZAAAAAAEAAAAAAAAABFNYXhXYWxsZXRzUmVhY2hlZAAAAAAAAAUAAAAAAAAADkNvb2xkb3duQWN0aXZlAAAAAAAGAAAAAAAAABBVbnZlcmlmaWVkV2FsbGV0AAAABwAAAAAAAAALQ2FwRXhjZWVkZWQAAAAACAAAAAAAAAASQXR0ZXN0YXRpb25FeHBpcmVkAAAAAAAJAAAAAAAAABJBcml0aG1ldGljT3ZlcmZsb3cAAAAAAAo=",
        "AAAAAAAAALlTZXRzIGhvdyBtdWNoIG9mIGBrZXlfaWRgIGEgd2FsbGV0IHRoYXQgaXMgbm90IGxpbmtlZCB0byBhIHBlcnNvbiBjYW4gYnV5LiBUaGUgY29udHJhY3QgZG9lcwpub3QgY2hlY2sgdGhhdCBgY3JlYXRvcmAgb3ducyBga2V5X2lkYC4KCiMgQXV0aG9yaXphdGlvbgoKYGNyZWF0b3JgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgAAAAAAABJzZXRfdW52ZXJpZmllZF9jYXAAAAAAAAMAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAANjYXAAAAAACwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAD1BlcnNvbmhvb2RFcnJvcgA=",
        "AAAAAAAAAERSZXR1cm5zIGhvdyBtdWNoIG9mIGBrZXlfaWRgIGFsbCB3YWxsZXRzIG9mIGBwZXJzb25faWRgIGhhdmUgYm91Z2h0LgAAABRnZXRfcGVyc29uX3B1cmNoYXNlcwAAAAIAAAAAAAAACXBlcnNvbl9pZAAAAAAAA+4AAAAgAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAACw==",
        "AAAAAAAAAL9TZXRzIHRoZSBhdHRlc3RvciB3aG9zZSBzaWduZWQgYXR0ZXN0YXRpb25zIGBsaW5rX3BlcnNvbmAgYWNjZXB0cy4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbCBhbmQgbXVzdCBiZSB0aGUgc3RvcmVkIGFkbWluLgoKIyBFcnJvcnMKCi0gYFBlcnNvbmhvb2RFcnJvcjo6VW5hdXRob3JpemVkYAAAAAAXc2V0X3BlcnNvbmhvb2RfcHJvdmlkZXIAAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAhhdHRlc3RvcgAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA9QZXJzb25ob29kRXJyb3IA",
        "AAAAAQAAAAAAAAAAAAAAFVBlcnNvbkF0dGVzdGF0aW9uRGF0YQAAAAAAAAMAAAAAAAAACXBlcnNvbl9pZAAAAAAAA+4AAAAgAAAAAAAAAAt2YWxpZF91bnRpbAAAAAAGAAAAAAAAAAZ3YWxsZXQAAAAAABM=",
        "AAAAAAAAAKpTZXRzIHdoZXRoZXIgYnV5ZXJzIG9mIGBrZXlfaWRgIG11c3QgYmUgbGlua2VkIHRvIGEgcGVyc29uLiBUaGUgY29udHJhY3QgZG9lcyBub3QgY2hlY2sgdGhhdApgY3JlYXRvcmAgb3ducyBga2V5X2lkYC4KCiMgQXV0aG9yaXphdGlvbgoKYGNyZWF0b3JgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgAAAAAAG3NldF9rZXlfcmVxdWlyZXNfcGVyc29uaG9vZAAAAAADAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAIcmVxdWlyZWQAAAABAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAPUGVyc29uaG9vZEVycm9yAA==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    person_of: this.txFromJSON<Option<Buffer>>,
        initialize: this.txFromJSON<Result<void>>,
        link_person: this.txFromJSON<Result<void>>,
        unlink_person: this.txFromJSON<Result<void>>,
        record_purchase: this.txFromJSON<Result<void>>,
        set_unverified_cap: this.txFromJSON<Result<void>>,
        get_person_purchases: this.txFromJSON<i128>,
        set_personhood_provider: this.txFromJSON<Result<void>>,
        set_key_requires_personhood: this.txFromJSON<Result<void>>
  }
}