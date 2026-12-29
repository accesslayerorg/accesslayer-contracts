// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: badge-contract
// Interface SHA-256: 46b52c179d0a1f12d30e22cee296f2496b855ffd9ff04fb29157e43cc4425eb2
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




/**
 * Persistent and instance storage keys.
 */
export type DataKey = {tag: "Admin", values: void} | {tag: "PrimaryAuthorisedContract", values: void} | {tag: "Authorised", values: readonly [string]} | {tag: "AuthorisedList", values: void} | {tag: "Badge", values: readonly [string, BadgeType]} | {tag: "WalletBadges", values: readonly [string]} | {tag: "TotalBadgesMinted", values: void};

/**
 * Supported badge types for key platform milestone achievements.
 */
export enum BadgeType {
  FirstBuyer = 1,
  WhaleHolder = 2,
  GovernanceVoter = 3,
  LongTermHolder = 4,
  TopTrader = 5,
}

/**
 * Error codes returned by the badge contract.
 */
export const BadgeError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"BadgeAlreadyEarned"},
  5: {message:"ContractAlreadyAuthorized"},
  6: {message:"ContractNotAuthorized"},
  7: {message:"ArithmeticOverflow"},
  8: {message:"NoAuthorisedContract"}
}


/**
 * An earned badge record containing the badge type and mint timestamp.
 */
export interface BadgeRecord {
  badge_type: BadgeType;
  mint_timestamp: u64;
}


export interface BadgeMintedEvent {
  badge_type: BadgeType;
  wallet: string;
}


export interface AdminUpdatedEvent {
  ledger: u32;
  new_admin: string;
  old_admin: string;
}


export interface AuthorisedAddedEvent {
  contract: string;
  is_primary: boolean;
  ledger: u32;
}


export interface BadgeInitializedEvent {
  admin: string;
  ledger: u32;
}


export interface AuthorisedRemovedEvent {
  contract: string;
  ledger: u32;
  was_primary: boolean;
}


export interface PrimaryConfiguredEvent {
  contract: string;
  ledger: u32;
}

export interface Client {
  /**
   * Construct and simulate a init transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the badge contract with an administrator.
   *
   * # Errors
   *
   * - `BadgeError::AlreadyInitialized` if the contract has already been initialized.
   */
  init: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the contract admin address, if initialized.
   */
  get_admin: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a has_badge transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns whether `wallet` has earned the specified badge type.
   */
  has_badge: ({wallet, badge_type}: {wallet: string, badge_type: BadgeType}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a set_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Updates the admin address. Requires authorization from current admin.
   *
   * # Errors
   *
   * - `BadgeError::NotInitialized` if required contract configuration has not been initialized or stored.
   */
  set_admin: ({new_admin}: {new_admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_badges transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the list of all earned badge types and their mint timestamps for `wallet`.
   */
  get_badges: ({wallet}: {wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<Array<BadgeRecord>>>

  /**
   * Construct and simulate a mint_badge transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Mints an achievement badge to `wallet` for reaching a key milestone.
   *
   * Restricted to authorised contracts only. Enforces the requirement that
   * each badge type may only be earned once per wallet. Emits `BadgeMinted`.
   *
   * # Errors
   * - [`BadgeError::NoAuthorisedContract`] if no contract has been authorised.
   * - [`BadgeError::BadgeAlreadyEarned`] if `wallet` already has this badge type.
   * - `BadgeError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   */
  mint_badge: ({wallet, badge_type}: {wallet: string, badge_type: BadgeType}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a is_authorised transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns whether `contract` is an authorised contract.
   */
  is_authorised: ({contract}: {contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a mint_badge_by transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Mints a badge with an explicit authorised caller address.
   *
   * The `caller` must authorise the call (`caller.require_auth()`) and must
   * be registered in the set of authorised contracts.
   *
   * # Errors
   * - [`BadgeError::Unauthorized`] if `caller` is not an authorised contract.
   * - [`BadgeError::BadgeAlreadyEarned`] if `wallet` already has this badge type.
   * - `BadgeError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
   */
  mint_badge_by: ({caller, wallet, badge_type}: {caller: string, wallet: string, badge_type: BadgeType}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_total_badges transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the total count of badges minted across all wallets.
   */
  get_total_badges: (options?: MethodOptions) => Promise<AssembledTransaction<u64>>

  /**
   * Construct and simulate a get_badge_timestamp transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the mint timestamp for `wallet`'s badge of type `badge_type`, if earned.
   */
  get_badge_timestamp: ({wallet, badge_type}: {wallet: string, badge_type: BadgeType}, options?: MethodOptions) => Promise<AssembledTransaction<Option<u64>>>

  /**
   * Construct and simulate a get_wallet_badge_count transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the total number of badges earned by `wallet`.
   */
  get_wallet_badge_count: ({wallet}: {wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a add_authorised_contract transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Adds an authorised contract address capable of minting badges. Admin-only.
   *
   * # Errors
   *
   * - `BadgeError::ContractAlreadyAuthorized` if the contract is already authorized.
   * - `BadgeError::NotInitialized` if required contract configuration has not been initialized or stored.
   */
  add_authorised_contract: ({contract}: {contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_authorised_contract transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the primary authorised contract address, if configured.
   */
  get_authorised_contract: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a set_authorised_contract transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Sets or replaces the primary authorised contract. Admin-only.
   *
   * # Errors
   *
   * - `BadgeError::NotInitialized` if required contract configuration has not been initialized or stored.
   */
  set_authorised_contract: ({contract}: {contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_authorised_contracts transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns all authorised contract addresses.
   */
  get_authorised_contracts: (options?: MethodOptions) => Promise<AssembledTransaction<Array<string>>>

  /**
   * Construct and simulate a remove_authorised_contract transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Removes an authorised contract address. Admin-only.
   *
   * # Errors
   *
   * - `BadgeError::ContractNotAuthorized` if the contract is not currently authorized.
   * - `BadgeError::NotInitialized` if required contract configuration has not been initialized or stored.
   */
  remove_authorised_contract: ({contract}: {contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAJFJbml0aWFsaXplcyB0aGUgYmFkZ2UgY29udHJhY3Qgd2l0aCBhbiBhZG1pbmlzdHJhdG9yLgoKIyBFcnJvcnMKCi0gYEJhZGdlRXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGAgaWYgdGhlIGNvbnRyYWN0IGhhcyBhbHJlYWR5IGJlZW4gaW5pdGlhbGl6ZWQuAAAAAAAABGluaXQAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAApCYWRnZUVycm9yAAA=",
        "AAAAAAAAADNSZXR1cm5zIHRoZSBjb250cmFjdCBhZG1pbiBhZGRyZXNzLCBpZiBpbml0aWFsaXplZC4AAAAACWdldF9hZG1pbgAAAAAAAAAAAAABAAAD6AAAABM=",
        "AAAAAAAAAD1SZXR1cm5zIHdoZXRoZXIgYHdhbGxldGAgaGFzIGVhcm5lZCB0aGUgc3BlY2lmaWVkIGJhZGdlIHR5cGUuAAAAAAAACWhhc19iYWRnZQAAAAAAAAIAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAKYmFkZ2VfdHlwZQAAAAAH0AAAAAlCYWRnZVR5cGUAAAAAAAABAAAAAQ==",
        "AAAAAAAAALZVcGRhdGVzIHRoZSBhZG1pbiBhZGRyZXNzLiBSZXF1aXJlcyBhdXRob3JpemF0aW9uIGZyb20gY3VycmVudCBhZG1pbi4KCiMgRXJyb3JzCgotIGBCYWRnZUVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgcmVxdWlyZWQgY29udHJhY3QgY29uZmlndXJhdGlvbiBoYXMgbm90IGJlZW4gaW5pdGlhbGl6ZWQgb3Igc3RvcmVkLgAAAAAACXNldF9hZG1pbgAAAAAAAAEAAAAAAAAACW5ld19hZG1pbgAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAApCYWRnZUVycm9yAAA=",
        "AAAAAgAAACVQZXJzaXN0ZW50IGFuZCBpbnN0YW5jZSBzdG9yYWdlIGtleXMuAAAAAAAAAAAAAAdEYXRhS2V5AAAAAAcAAAAAAAAAAAAAAAVBZG1pbgAAAAAAAAAAAAAAAAAAGVByaW1hcnlBdXRob3Jpc2VkQ29udHJhY3QAAAAAAAABAAAAAAAAAApBdXRob3Jpc2VkAAAAAAABAAAAEwAAAAAAAAAAAAAADkF1dGhvcmlzZWRMaXN0AAAAAAABAAAAAAAAAAVCYWRnZQAAAAAAAAIAAAATAAAH0AAAAAlCYWRnZVR5cGUAAAAAAAABAAAAAAAAAAxXYWxsZXRCYWRnZXMAAAABAAAAEwAAAAAAAAAAAAAAEVRvdGFsQmFkZ2VzTWludGVkAAAA",
        "AAAAAAAAAFJSZXR1cm5zIHRoZSBsaXN0IG9mIGFsbCBlYXJuZWQgYmFkZ2UgdHlwZXMgYW5kIHRoZWlyIG1pbnQgdGltZXN0YW1wcyBmb3IgYHdhbGxldGAuAAAAAAAKZ2V0X2JhZGdlcwAAAAAAAQAAAAAAAAAGd2FsbGV0AAAAAAATAAAAAQAAA+oAAAfQAAAAC0JhZGdlUmVjb3JkAA==",
        "AAAAAAAAAdZNaW50cyBhbiBhY2hpZXZlbWVudCBiYWRnZSB0byBgd2FsbGV0YCBmb3IgcmVhY2hpbmcgYSBrZXkgbWlsZXN0b25lLgoKUmVzdHJpY3RlZCB0byBhdXRob3Jpc2VkIGNvbnRyYWN0cyBvbmx5LiBFbmZvcmNlcyB0aGUgcmVxdWlyZW1lbnQgdGhhdAplYWNoIGJhZGdlIHR5cGUgbWF5IG9ubHkgYmUgZWFybmVkIG9uY2UgcGVyIHdhbGxldC4gRW1pdHMgYEJhZGdlTWludGVkYC4KCiMgRXJyb3JzCi0gW2BCYWRnZUVycm9yOjpOb0F1dGhvcmlzZWRDb250cmFjdGBdIGlmIG5vIGNvbnRyYWN0IGhhcyBiZWVuIGF1dGhvcmlzZWQuCi0gW2BCYWRnZUVycm9yOjpCYWRnZUFscmVhZHlFYXJuZWRgXSBpZiBgd2FsbGV0YCBhbHJlYWR5IGhhcyB0aGlzIGJhZGdlIHR5cGUuCi0gYEJhZGdlRXJyb3I6OkFyaXRobWV0aWNPdmVyZmxvd2AgaWYgYSBjaGVja2VkIGFyaXRobWV0aWMgb3BlcmF0aW9uIG92ZXJmbG93cyBvciB1bmRlcmZsb3dzLgAAAAAACm1pbnRfYmFkZ2UAAAAAAAIAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAKYmFkZ2VfdHlwZQAAAAAH0AAAAAlCYWRnZVR5cGUAAAAAAAABAAAD6QAAA+0AAAAAAAAH0AAAAApCYWRnZUVycm9yAAA=",
        "AAAAAwAAAD5TdXBwb3J0ZWQgYmFkZ2UgdHlwZXMgZm9yIGtleSBwbGF0Zm9ybSBtaWxlc3RvbmUgYWNoaWV2ZW1lbnRzLgAAAAAAAAAAAAlCYWRnZVR5cGUAAAAAAAAFAAAAAAAAAApGaXJzdEJ1eWVyAAAAAAABAAAAAAAAAAtXaGFsZUhvbGRlcgAAAAACAAAAAAAAAA9Hb3Zlcm5hbmNlVm90ZXIAAAAAAwAAAAAAAAAOTG9uZ1Rlcm1Ib2xkZXIAAAAAAAQAAAAAAAAACVRvcFRyYWRlcgAAAAAAAAU=",
        "AAAABAAAACtFcnJvciBjb2RlcyByZXR1cm5lZCBieSB0aGUgYmFkZ2UgY29udHJhY3QuAAAAAAAAAAAKQmFkZ2VFcnJvcgAAAAAACAAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAA5Ob3RJbml0aWFsaXplZAAAAAAAAgAAAAAAAAAMVW5hdXRob3JpemVkAAAAAwAAAAAAAAASQmFkZ2VBbHJlYWR5RWFybmVkAAAAAAAEAAAAAAAAABlDb250cmFjdEFscmVhZHlBdXRob3JpemVkAAAAAAAABQAAAAAAAAAVQ29udHJhY3ROb3RBdXRob3JpemVkAAAAAAAABgAAAAAAAAASQXJpdGhtZXRpY092ZXJmbG93AAAAAAAHAAAAAAAAABROb0F1dGhvcmlzZWRDb250cmFjdAAAAAg=",
        "AAAAAAAAADVSZXR1cm5zIHdoZXRoZXIgYGNvbnRyYWN0YCBpcyBhbiBhdXRob3Jpc2VkIGNvbnRyYWN0LgAAAAAAAA1pc19hdXRob3Jpc2VkAAAAAAAAAQAAAAAAAAAIY29udHJhY3QAAAATAAAAAQAAAAE=",
        "AAAAAAAAAbRNaW50cyBhIGJhZGdlIHdpdGggYW4gZXhwbGljaXQgYXV0aG9yaXNlZCBjYWxsZXIgYWRkcmVzcy4KClRoZSBgY2FsbGVyYCBtdXN0IGF1dGhvcmlzZSB0aGUgY2FsbCAoYGNhbGxlci5yZXF1aXJlX2F1dGgoKWApIGFuZCBtdXN0CmJlIHJlZ2lzdGVyZWQgaW4gdGhlIHNldCBvZiBhdXRob3Jpc2VkIGNvbnRyYWN0cy4KCiMgRXJyb3JzCi0gW2BCYWRnZUVycm9yOjpVbmF1dGhvcml6ZWRgXSBpZiBgY2FsbGVyYCBpcyBub3QgYW4gYXV0aG9yaXNlZCBjb250cmFjdC4KLSBbYEJhZGdlRXJyb3I6OkJhZGdlQWxyZWFkeUVhcm5lZGBdIGlmIGB3YWxsZXRgIGFscmVhZHkgaGFzIHRoaXMgYmFkZ2UgdHlwZS4KLSBgQmFkZ2VFcnJvcjo6QXJpdGhtZXRpY092ZXJmbG93YCBpZiBhIGNoZWNrZWQgYXJpdGhtZXRpYyBvcGVyYXRpb24gb3ZlcmZsb3dzIG9yIHVuZGVyZmxvd3MuAAAADW1pbnRfYmFkZ2VfYnkAAAAAAAADAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAKYmFkZ2VfdHlwZQAAAAAH0AAAAAlCYWRnZVR5cGUAAAAAAAABAAAD6QAAA+0AAAAAAAAH0AAAAApCYWRnZUVycm9yAAA=",
        "AAAAAQAAAERBbiBlYXJuZWQgYmFkZ2UgcmVjb3JkIGNvbnRhaW5pbmcgdGhlIGJhZGdlIHR5cGUgYW5kIG1pbnQgdGltZXN0YW1wLgAAAAAAAAALQmFkZ2VSZWNvcmQAAAAAAgAAAAAAAAAKYmFkZ2VfdHlwZQAAAAAH0AAAAAlCYWRnZVR5cGUAAAAAAAAAAAAADm1pbnRfdGltZXN0YW1wAAAAAAAG",
        "AAAAAAAAADxSZXR1cm5zIHRoZSB0b3RhbCBjb3VudCBvZiBiYWRnZXMgbWludGVkIGFjcm9zcyBhbGwgd2FsbGV0cy4AAAAQZ2V0X3RvdGFsX2JhZGdlcwAAAAAAAAABAAAABg==",
        "AAAAAAAAAFBSZXR1cm5zIHRoZSBtaW50IHRpbWVzdGFtcCBmb3IgYHdhbGxldGAncyBiYWRnZSBvZiB0eXBlIGBiYWRnZV90eXBlYCwgaWYgZWFybmVkLgAAABNnZXRfYmFkZ2VfdGltZXN0YW1wAAAAAAIAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAKYmFkZ2VfdHlwZQAAAAAH0AAAAAlCYWRnZVR5cGUAAAAAAAABAAAD6AAAAAY=",
        "AAAAAAAAADZSZXR1cm5zIHRoZSB0b3RhbCBudW1iZXIgb2YgYmFkZ2VzIGVhcm5lZCBieSBgd2FsbGV0YC4AAAAAABZnZXRfd2FsbGV0X2JhZGdlX2NvdW50AAAAAAABAAAAAAAAAAZ3YWxsZXQAAAAAABMAAAABAAAABA==",
        "AAAAAAAAAQxBZGRzIGFuIGF1dGhvcmlzZWQgY29udHJhY3QgYWRkcmVzcyBjYXBhYmxlIG9mIG1pbnRpbmcgYmFkZ2VzLiBBZG1pbi1vbmx5LgoKIyBFcnJvcnMKCi0gYEJhZGdlRXJyb3I6OkNvbnRyYWN0QWxyZWFkeUF1dGhvcml6ZWRgIGlmIHRoZSBjb250cmFjdCBpcyBhbHJlYWR5IGF1dGhvcml6ZWQuCi0gYEJhZGdlRXJyb3I6Ok5vdEluaXRpYWxpemVkYCBpZiByZXF1aXJlZCBjb250cmFjdCBjb25maWd1cmF0aW9uIGhhcyBub3QgYmVlbiBpbml0aWFsaXplZCBvciBzdG9yZWQuAAAAF2FkZF9hdXRob3Jpc2VkX2NvbnRyYWN0AAAAAAEAAAAAAAAACGNvbnRyYWN0AAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAACkJhZGdlRXJyb3IAAA==",
        "AAAAAAAAAD9SZXR1cm5zIHRoZSBwcmltYXJ5IGF1dGhvcmlzZWQgY29udHJhY3QgYWRkcmVzcywgaWYgY29uZmlndXJlZC4AAAAAF2dldF9hdXRob3Jpc2VkX2NvbnRyYWN0AAAAAAAAAAABAAAD6AAAABM=",
        "AAAAAAAAAK5TZXRzIG9yIHJlcGxhY2VzIHRoZSBwcmltYXJ5IGF1dGhvcmlzZWQgY29udHJhY3QuIEFkbWluLW9ubHkuCgojIEVycm9ycwoKLSBgQmFkZ2VFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgIGlmIHJlcXVpcmVkIGNvbnRyYWN0IGNvbmZpZ3VyYXRpb24gaGFzIG5vdCBiZWVuIGluaXRpYWxpemVkIG9yIHN0b3JlZC4AAAAAABdzZXRfYXV0aG9yaXNlZF9jb250cmFjdAAAAAABAAAAAAAAAAhjb250cmFjdAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAApCYWRnZUVycm9yAAA=",
        "AAAAAAAAACpSZXR1cm5zIGFsbCBhdXRob3Jpc2VkIGNvbnRyYWN0IGFkZHJlc3Nlcy4AAAAAABhnZXRfYXV0aG9yaXNlZF9jb250cmFjdHMAAAAAAAAAAQAAA+oAAAAT",
        "AAAAAAAAAPdSZW1vdmVzIGFuIGF1dGhvcmlzZWQgY29udHJhY3QgYWRkcmVzcy4gQWRtaW4tb25seS4KCiMgRXJyb3JzCgotIGBCYWRnZUVycm9yOjpDb250cmFjdE5vdEF1dGhvcml6ZWRgIGlmIHRoZSBjb250cmFjdCBpcyBub3QgY3VycmVudGx5IGF1dGhvcml6ZWQuCi0gYEJhZGdlRXJyb3I6Ok5vdEluaXRpYWxpemVkYCBpZiByZXF1aXJlZCBjb250cmFjdCBjb25maWd1cmF0aW9uIGhhcyBub3QgYmVlbiBpbml0aWFsaXplZCBvciBzdG9yZWQuAAAAABpyZW1vdmVfYXV0aG9yaXNlZF9jb250cmFjdAAAAAAAAQAAAAAAAAAIY29udHJhY3QAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAAKQmFkZ2VFcnJvcgAA",
        "AAAAAQAAAAAAAAAAAAAAEEJhZGdlTWludGVkRXZlbnQAAAACAAAAAAAAAApiYWRnZV90eXBlAAAAAAfQAAAACUJhZGdlVHlwZQAAAAAAAAAAAAAGd2FsbGV0AAAAAAAT",
        "AAAAAQAAAAAAAAAAAAAAEUFkbWluVXBkYXRlZEV2ZW50AAAAAAAAAwAAAAAAAAAGbGVkZ2VyAAAAAAAEAAAAAAAAAAluZXdfYWRtaW4AAAAAAAATAAAAAAAAAAlvbGRfYWRtaW4AAAAAAAAT",
        "AAAAAQAAAAAAAAAAAAAAFEF1dGhvcmlzZWRBZGRlZEV2ZW50AAAAAwAAAAAAAAAIY29udHJhY3QAAAATAAAAAAAAAAppc19wcmltYXJ5AAAAAAABAAAAAAAAAAZsZWRnZXIAAAAAAAQ=",
        "AAAAAQAAAAAAAAAAAAAAFUJhZGdlSW5pdGlhbGl6ZWRFdmVudAAAAAAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAGbGVkZ2VyAAAAAAAE",
        "AAAAAQAAAAAAAAAAAAAAFkF1dGhvcmlzZWRSZW1vdmVkRXZlbnQAAAAAAAMAAAAAAAAACGNvbnRyYWN0AAAAEwAAAAAAAAAGbGVkZ2VyAAAAAAAEAAAAAAAAAAt3YXNfcHJpbWFyeQAAAAAB",
        "AAAAAQAAAAAAAAAAAAAAFlByaW1hcnlDb25maWd1cmVkRXZlbnQAAAAAAAIAAAAAAAAACGNvbnRyYWN0AAAAEwAAAAAAAAAGbGVkZ2VyAAAAAAAE" ]),
      options
    )
  }
  public readonly fromJSON = {
    init: this.txFromJSON<Result<void>>,
        get_admin: this.txFromJSON<Option<string>>,
        has_badge: this.txFromJSON<boolean>,
        set_admin: this.txFromJSON<Result<void>>,
        get_badges: this.txFromJSON<Array<BadgeRecord>>,
        mint_badge: this.txFromJSON<Result<void>>,
        is_authorised: this.txFromJSON<boolean>,
        mint_badge_by: this.txFromJSON<Result<void>>,
        get_total_badges: this.txFromJSON<u64>,
        get_badge_timestamp: this.txFromJSON<Option<u64>>,
        get_wallet_badge_count: this.txFromJSON<u32>,
        add_authorised_contract: this.txFromJSON<Result<void>>,
        get_authorised_contract: this.txFromJSON<Option<string>>,
        set_authorised_contract: this.txFromJSON<Result<void>>,
        get_authorised_contracts: this.txFromJSON<Array<string>>,
        remove_authorised_contract: this.txFromJSON<Result<void>>
  }
}