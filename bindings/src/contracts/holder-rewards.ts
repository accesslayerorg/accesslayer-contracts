// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: holder-rewards
// Interface SHA-256: 741856e5dc021f8fc7dc99c3d1cb65ba3670a9fe0ac62605f9983d2a25b1ae5a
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
 * Full record of a created airdrop, including its holder snapshot metadata.
 */
export interface Airdrop {
  airdrop_id: u64;
  /**
 * Wallet (creator or admin) that funded the airdrop.
 */
funder: string;
  key_id: string;
  /**
 * SEP-41 token contract address paying out the rewards.
 */
reward_token: string;
  /**
 * Ledger sequence number at which holder balances were snapshotted.
 */
snapshot_ledger: u32;
  /**
 * Total reward tokens funded, distributed pro-rata across the snapshot.
 */
total_amount: i128;
  /**
 * Rewards claimed so far across all holders.
 */
total_claimed: i128;
  /**
 * Sum of snapshot key balances across holders with a non-zero balance.
 */
total_snapshot_supply: u32;
}

export type DataKey = {tag: "Admin", values: void} | {tag: "CreatorKeys", values: void} | {tag: "NextAirdropId", values: void} | {tag: "Airdrop", values: readonly [u64]} | {tag: "SnapshotBalance", values: readonly [u64, string]} | {tag: "Claimed", values: readonly [u64, string]} | {tag: "TokenAllowlist", values: readonly [string]};

/**
 * Contract error variants.
 *
 * **IMPORTANT**: append only — never insert or reorder. Discriminants are ABI.
 */
export const ContractError = {
  /**
   * Contract has already been initialized.
   */
  1: {message:"AlreadyInitialized"},
  /**
   * Contract has not been initialized.
   */
  2: {message:"NotInitialized"},
  /**
   * Caller is neither the key creator nor the admin.
   */
  3: {message:"Unauthorized"},
  /**
   * `total_amount` is not greater than zero.
   */
  4: {message:"NotPositiveAmount"},
  /**
   * No airdrop exists with the given id.
   */
  5: {message:"AirdropNotFound"},
  /**
   * The wallet has already claimed this airdrop.
   */
  6: {message:"AlreadyClaimed"},
  /**
   * The wallet held no keys at the snapshot block and can claim nothing.
   */
  7: {message:"NoAllocation"},
  /**
   * The key has more non-zero holders than [`MAX_AIRDROP_HOLDERS`].
   */
  8: {message:"HolderLimitExceeded"},
  /**
   * Arithmetic overflow.
   */
  9: {message:"Overflow"},
  /**
   * The key had no holders with a non-zero balance at the snapshot block.
   */
  10: {message:"NoHolders"},
  /**
   * Token transfer received an unexpected amount or token is not allowlisted.
   */
  11: {message:"UnsupportedToken"}
}


/**
 * Claimable and claimed amounts for a wallet on a given airdrop.
 */
export interface AirdropAllocation {
  /**
 * Unclaimed pro-rata share (0 once fully claimed).
 */
claimable: i128;
  /**
 * Amount the wallet has already claimed (0 before claiming).
 */
claimed: i128;
}


/**
 * Stable payload for the `AirdropClaimed` event.
 *
 * Topics: `(Symbol("AirdropClaimed"), key_id, wallet)`
 * Data:   `AirdropClaimedEvent`
 */
export interface AirdropClaimedEvent {
  airdrop_id: u64;
  /**
 * Reward amount transferred to the claiming holder.
 */
amount: i128;
  key_id: string;
  wallet: string;
}


/**
 * Stable payload for the `AirdropCreated` event.
 *
 * Topics: `(Symbol("AirdropCreated"), key_id)`
 * Data:   `AirdropCreatedEvent`
 */
export interface AirdropCreatedEvent {
  airdrop_id: u64;
  funder: string;
  key_id: string;
  reward_token: string;
  /**
 * Ledger sequence number at which holder balances were snapshotted.
 */
snapshot_ledger: u32;
  total_amount: i128;
  /**
 * Sum of snapshot key balances across all holders with a non-zero
 * balance at the creation ledger.
 */
total_snapshot_supply: u32;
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
   * Construct and simulate a init transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Initializes the contract with an admin and the creator-keys contract
   * address used to snapshot holder balances.
   *
   * # Errors
   *
   * - `ContractError::AlreadyInitialized` if the contract has already been initialized.
   */
  init: ({admin, creator_keys_contract}: {admin: string, creator_keys_contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the protocol admin address, if initialized.
   */
  get_admin: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a set_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Updates the admin address. Requires authorization from the current admin.
   *
   * # Errors
   *
   * - `ContractError::NotInitialized` if required contract configuration has not been initialized or stored.
   */
  set_admin: ({new_admin}: {new_admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_airdrop transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the full airdrop record, including snapshot metadata.
   *
   * # Errors
   *
   * - `ContractError::AirdropNotFound` if the requested airdrop does not exist.
   */
  get_airdrop: ({airdrop_id}: {airdrop_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Airdrop>>>

  /**
   * Construct and simulate a claim_airdrop transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Claims the caller's pro-rata share of an airdrop and transfers the
   * reward tokens. Each wallet may claim an airdrop at most once.
   *
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   * # Errors
   *
   * - [`ContractError::AirdropNotFound`] if the airdrop does not exist.
   * - [`ContractError::AlreadyClaimed`] on a second claim by the same wallet.
   * - [`ContractError::NoAllocation`] if the wallet held no keys at the
   * snapshot block.
   * - `ContractError::Overflow` if an arithmetic operation overflows or underflows.
   * - `ContractError::UnsupportedToken`
   */
  claim_airdrop: ({airdrop_id, caller}: {airdrop_id: u64, caller: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a create_airdrop transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Creates an airdrop for `key_id` funded by `caller`, snapshotting every
   * current holder's key balance at the creation ledger.
   *
   * `caller` must be the key's creator (`key_id` itself, matching the
   * creator-keys convention) or the protocol admin. `total_amount` of
   * `reward_token` is transferred from `caller` into this contract and paid
   * out to holders pro-rata to their snapshot balances when they claim.
   *
   * Returns the unique `airdrop_id`.
   *
   *
   * # Authorization
   *
   * `caller` must authorize the call.
   * # Errors
   *
   * - [`ContractError::NotInitialized`] if `init` has not been called.
   * - [`ContractError::Unauthorized`] if `caller` is neither the creator
   * nor the admin.
   * - [`ContractError::NotPositiveAmount`] if `total_amount <= 0`.
   * - [`ContractError::HolderLimitExceeded`] if the key has more than
   * [`MAX_AIRDROP_HOLDERS`] non-zero holder balances.
   * - [`ContractError::NoHolders`] if no holder has a non-zero balance.
   * - `ContractError::Overflow` if an arithmetic operation overflows or underflows.
   * - `ContractError::UnsupportedToken` if the token is
   */
  create_airdrop: ({key_id, caller, reward_token, total_amount}: {key_id: string, caller: string, reward_token: string, total_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a allowlist_token transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Adds a reward token to the admin allowlist so it can be used for airdrops.
   *
   * # Errors
   *
   * - `ContractError::NotInitialized` if required contract configuration has not been initialized or stored.
   * - `ContractError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
   */
  allowlist_token: ({admin, token}: {admin: string, token: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a is_token_allowlisted transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns `true` if `token` is on the admin allowlist.
   */
  is_token_allowlisted: ({token}: {token: string}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a get_airdrop_allocation transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the claimable and claimed amounts for `wallet` on `airdrop_id`.
   *
   * Allocations are derived from the snapshot balances frozen at airdrop
   * creation, so the result is independent of current key balances.
   *
   * # Errors
   *
   * - `ContractError::AirdropNotFound` if the requested airdrop does not exist.
   */
  get_airdrop_allocation: ({airdrop_id, wallet}: {airdrop_id: u64, wallet: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<AirdropAllocation>>>

  /**
   * Construct and simulate a remove_allowlisted_token transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Removes a reward token from the admin allowlist.
   *
   * # Errors
   *
   * - `ContractError::NotInitialized` if required contract configuration has not been initialized or stored.
   * - `ContractError::Unauthorized` if the caller or supplied address does not meet the required authorization check.
   */
  remove_allowlisted_token: ({admin, token}: {admin: string, token: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAAAAAM1Jbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBhbiBhZG1pbiBhbmQgdGhlIGNyZWF0b3Ita2V5cyBjb250cmFjdAphZGRyZXNzIHVzZWQgdG8gc25hcHNob3QgaG9sZGVyIGJhbGFuY2VzLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGAgaWYgdGhlIGNvbnRyYWN0IGhhcyBhbHJlYWR5IGJlZW4gaW5pdGlhbGl6ZWQuAAAAAAAABGluaXQAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAAFWNyZWF0b3Jfa2V5c19jb250cmFjdAAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAADNSZXR1cm5zIHRoZSBwcm90b2NvbCBhZG1pbiBhZGRyZXNzLCBpZiBpbml0aWFsaXplZC4AAAAACWdldF9hZG1pbgAAAAAAAAAAAAABAAAD6AAAABM=",
        "AAAAAAAAAL1VcGRhdGVzIHRoZSBhZG1pbiBhZGRyZXNzLiBSZXF1aXJlcyBhdXRob3JpemF0aW9uIGZyb20gdGhlIGN1cnJlbnQgYWRtaW4uCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgIGlmIHJlcXVpcmVkIGNvbnRyYWN0IGNvbmZpZ3VyYXRpb24gaGFzIG5vdCBiZWVuIGluaXRpYWxpemVkIG9yIHN0b3JlZC4AAAAAAAAJc2V0X2FkbWluAAAAAAAAAQAAAAAAAAAJbmV3X2FkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAQAAAElGdWxsIHJlY29yZCBvZiBhIGNyZWF0ZWQgYWlyZHJvcCwgaW5jbHVkaW5nIGl0cyBob2xkZXIgc25hcHNob3QgbWV0YWRhdGEuAAAAAAAAAAAAAAdBaXJkcm9wAAAAAAgAAAAAAAAACmFpcmRyb3BfaWQAAAAAAAYAAAAyV2FsbGV0IChjcmVhdG9yIG9yIGFkbWluKSB0aGF0IGZ1bmRlZCB0aGUgYWlyZHJvcC4AAAAAAAZmdW5kZXIAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAADVTRVAtNDEgdG9rZW4gY29udHJhY3QgYWRkcmVzcyBwYXlpbmcgb3V0IHRoZSByZXdhcmRzLgAAAAAAAAxyZXdhcmRfdG9rZW4AAAATAAAAQUxlZGdlciBzZXF1ZW5jZSBudW1iZXIgYXQgd2hpY2ggaG9sZGVyIGJhbGFuY2VzIHdlcmUgc25hcHNob3R0ZWQuAAAAAAAAD3NuYXBzaG90X2xlZGdlcgAAAAAEAAAARVRvdGFsIHJld2FyZCB0b2tlbnMgZnVuZGVkLCBkaXN0cmlidXRlZCBwcm8tcmF0YSBhY3Jvc3MgdGhlIHNuYXBzaG90LgAAAAAAAAx0b3RhbF9hbW91bnQAAAALAAAAKlJld2FyZHMgY2xhaW1lZCBzbyBmYXIgYWNyb3NzIGFsbCBob2xkZXJzLgAAAAAADXRvdGFsX2NsYWltZWQAAAAAAAALAAAARFN1bSBvZiBzbmFwc2hvdCBrZXkgYmFsYW5jZXMgYWNyb3NzIGhvbGRlcnMgd2l0aCBhIG5vbi16ZXJvIGJhbGFuY2UuAAAAFXRvdGFsX3NuYXBzaG90X3N1cHBseQAAAAAAAAQ=",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABwAAAAAAAAAPUHJvdG9jb2wgYWRtaW4uAAAAAAVBZG1pbgAAAAAAAAAAAABCQWRkcmVzcyBvZiB0aGUgY3JlYXRvci1rZXlzIGNvbnRyYWN0IHVzZWQgdG8gcmVhZCBob2xkZXIgYmFsYW5jZXMuAAAAAAALQ3JlYXRvcktleXMAAAAAAAAAAB1Nb25vdG9uaWMgYWlyZHJvcCBpZCBjb3VudGVyLgAAAAAAAA1OZXh0QWlyZHJvcElkAAAAAAAAAQAAAC9BaXJkcm9wIHJlY29yZDogYERhdGFLZXk6OkFpcmRyb3AoYWlyZHJvcF9pZClgLgAAAAAHQWlyZHJvcAAAAAABAAAABgAAAAEAAABFU25hcHNob3Qga2V5IGJhbGFuY2U6IGBEYXRhS2V5OjpTbmFwc2hvdEJhbGFuY2UoYWlyZHJvcF9pZCwgd2FsbGV0KWAuAAAAAAAAD1NuYXBzaG90QmFsYW5jZQAAAAACAAAABgAAABMAAAABAAAAUFdoZXRoZXIgYSB3YWxsZXQgaGFzIGNsYWltZWQgYW4gYWlyZHJvcDogYERhdGFLZXk6OkNsYWltZWQoYWlyZHJvcF9pZCwgd2FsbGV0KWAuAAAAB0NsYWltZWQAAAAAAgAAAAYAAAATAAAAAQAAAEZBZG1pbi12ZXR0ZWQgcmV3YXJkIHRva2VuIGFsbG93bGlzdDogYERhdGFLZXk6OlRva2VuQWxsb3dsaXN0KHRva2VuKWAuAAAAAAAOVG9rZW5BbGxvd2xpc3QAAAAAAAEAAAAT",
        "AAAAAAAAAJRSZXR1cm5zIHRoZSBmdWxsIGFpcmRyb3AgcmVjb3JkLCBpbmNsdWRpbmcgc25hcHNob3QgbWV0YWRhdGEuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6QWlyZHJvcE5vdEZvdW5kYCBpZiB0aGUgcmVxdWVzdGVkIGFpcmRyb3AgZG9lcyBub3QgZXhpc3QuAAAAC2dldF9haXJkcm9wAAAAAAEAAAAAAAAACmFpcmRyb3BfaWQAAAAAAAYAAAABAAAD6QAAB9AAAAAHQWlyZHJvcAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAhVDbGFpbXMgdGhlIGNhbGxlcidzIHByby1yYXRhIHNoYXJlIG9mIGFuIGFpcmRyb3AgYW5kIHRyYW5zZmVycyB0aGUKcmV3YXJkIHRva2Vucy4gRWFjaCB3YWxsZXQgbWF5IGNsYWltIGFuIGFpcmRyb3AgYXQgbW9zdCBvbmNlLgoKCiMgQXV0aG9yaXphdGlvbgoKYGNhbGxlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCiMgRXJyb3JzCgotIFtgQ29udHJhY3RFcnJvcjo6QWlyZHJvcE5vdEZvdW5kYF0gaWYgdGhlIGFpcmRyb3AgZG9lcyBub3QgZXhpc3QuCi0gW2BDb250cmFjdEVycm9yOjpBbHJlYWR5Q2xhaW1lZGBdIG9uIGEgc2Vjb25kIGNsYWltIGJ5IHRoZSBzYW1lIHdhbGxldC4KLSBbYENvbnRyYWN0RXJyb3I6Ok5vQWxsb2NhdGlvbmBdIGlmIHRoZSB3YWxsZXQgaGVsZCBubyBrZXlzIGF0IHRoZQpzbmFwc2hvdCBibG9jay4KLSBgQ29udHJhY3RFcnJvcjo6T3ZlcmZsb3dgIGlmIGFuIGFyaXRobWV0aWMgb3BlcmF0aW9uIG92ZXJmbG93cyBvciB1bmRlcmZsb3dzLgotIGBDb250cmFjdEVycm9yOjpVbnN1cHBvcnRlZFRva2VuYAAAAAAAAA1jbGFpbV9haXJkcm9wAAAAAAAAAgAAAAAAAAAKYWlyZHJvcF9pZAAAAAAABgAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAQAAA+kAAAALAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAABABDcmVhdGVzIGFuIGFpcmRyb3AgZm9yIGBrZXlfaWRgIGZ1bmRlZCBieSBgY2FsbGVyYCwgc25hcHNob3R0aW5nIGV2ZXJ5CmN1cnJlbnQgaG9sZGVyJ3Mga2V5IGJhbGFuY2UgYXQgdGhlIGNyZWF0aW9uIGxlZGdlci4KCmBjYWxsZXJgIG11c3QgYmUgdGhlIGtleSdzIGNyZWF0b3IgKGBrZXlfaWRgIGl0c2VsZiwgbWF0Y2hpbmcgdGhlCmNyZWF0b3Ita2V5cyBjb252ZW50aW9uKSBvciB0aGUgcHJvdG9jb2wgYWRtaW4uIGB0b3RhbF9hbW91bnRgIG9mCmByZXdhcmRfdG9rZW5gIGlzIHRyYW5zZmVycmVkIGZyb20gYGNhbGxlcmAgaW50byB0aGlzIGNvbnRyYWN0IGFuZCBwYWlkCm91dCB0byBob2xkZXJzIHByby1yYXRhIHRvIHRoZWlyIHNuYXBzaG90IGJhbGFuY2VzIHdoZW4gdGhleSBjbGFpbS4KClJldHVybnMgdGhlIHVuaXF1ZSBgYWlyZHJvcF9pZGAuCgoKIyBBdXRob3JpemF0aW9uCgpgY2FsbGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KIyBFcnJvcnMKCi0gW2BDb250cmFjdEVycm9yOjpOb3RJbml0aWFsaXplZGBdIGlmIGBpbml0YCBoYXMgbm90IGJlZW4gY2FsbGVkLgotIFtgQ29udHJhY3RFcnJvcjo6VW5hdXRob3JpemVkYF0gaWYgYGNhbGxlcmAgaXMgbmVpdGhlciB0aGUgY3JlYXRvcgpub3IgdGhlIGFkbWluLgotIFtgQ29udHJhY3RFcnJvcjo6Tm90UG9zaXRpdmVBbW91bnRgXSBpZiBgdG90YWxfYW1vdW50IDw9IDBgLgotIFtgQ29udHJhY3RFcnJvcjo6SG9sZGVyTGltaXRFeGNlZWRlZGBdIGlmIHRoZSBrZXkgaGFzIG1vcmUgdGhhbgpbYE1BWF9BSVJEUk9QX0hPTERFUlNgXSBub24temVybyBob2xkZXIgYmFsYW5jZXMuCi0gW2BDb250cmFjdEVycm9yOjpOb0hvbGRlcnNgXSBpZiBubyBob2xkZXIgaGFzIGEgbm9uLXplcm8gYmFsYW5jZS4KLSBgQ29udHJhY3RFcnJvcjo6T3ZlcmZsb3dgIGlmIGFuIGFyaXRobWV0aWMgb3BlcmF0aW9uIG92ZXJmbG93cyBvciB1bmRlcmZsb3dzLgotIGBDb250cmFjdEVycm9yOjpVbnN1cHBvcnRlZFRva2VuYCBpZiB0aGUgdG9rZW4gaXMgAAAADmNyZWF0ZV9haXJkcm9wAAAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAMcmV3YXJkX3Rva2VuAAAAEwAAAAAAAAAMdG90YWxfYW1vdW50AAAACwAAAAEAAAPpAAAABgAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAATBBZGRzIGEgcmV3YXJkIHRva2VuIHRvIHRoZSBhZG1pbiBhbGxvd2xpc3Qgc28gaXQgY2FuIGJlIHVzZWQgZm9yIGFpcmRyb3BzLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6Ok5vdEluaXRpYWxpemVkYCBpZiByZXF1aXJlZCBjb250cmFjdCBjb25maWd1cmF0aW9uIGhhcyBub3QgYmVlbiBpbml0aWFsaXplZCBvciBzdG9yZWQuCi0gYENvbnRyYWN0RXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIGNhbGxlciBvciBzdXBwbGllZCBhZGRyZXNzIGRvZXMgbm90IG1lZXQgdGhlIHJlcXVpcmVkIGF1dGhvcml6YXRpb24gY2hlY2suAAAAD2FsbG93bGlzdF90b2tlbgAAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABXRva2VuAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAABAAAAGhDb250cmFjdCBlcnJvciB2YXJpYW50cy4KCioqSU1QT1JUQU5UKio6IGFwcGVuZCBvbmx5IOKAlCBuZXZlciBpbnNlcnQgb3IgcmVvcmRlci4gRGlzY3JpbWluYW50cyBhcmUgQUJJLgAAAAAAAAANQ29udHJhY3RFcnJvcgAAAAAAAAsAAAAmQ29udHJhY3QgaGFzIGFscmVhZHkgYmVlbiBpbml0aWFsaXplZC4AAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAiQ29udHJhY3QgaGFzIG5vdCBiZWVuIGluaXRpYWxpemVkLgAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAMENhbGxlciBpcyBuZWl0aGVyIHRoZSBrZXkgY3JlYXRvciBub3IgdGhlIGFkbWluLgAAAAxVbmF1dGhvcml6ZWQAAAADAAAAKGB0b3RhbF9hbW91bnRgIGlzIG5vdCBncmVhdGVyIHRoYW4gemVyby4AAAARTm90UG9zaXRpdmVBbW91bnQAAAAAAAAEAAAAJE5vIGFpcmRyb3AgZXhpc3RzIHdpdGggdGhlIGdpdmVuIGlkLgAAAA9BaXJkcm9wTm90Rm91bmQAAAAABQAAACxUaGUgd2FsbGV0IGhhcyBhbHJlYWR5IGNsYWltZWQgdGhpcyBhaXJkcm9wLgAAAA5BbHJlYWR5Q2xhaW1lZAAAAAAABgAAAERUaGUgd2FsbGV0IGhlbGQgbm8ga2V5cyBhdCB0aGUgc25hcHNob3QgYmxvY2sgYW5kIGNhbiBjbGFpbSBub3RoaW5nLgAAAAxOb0FsbG9jYXRpb24AAAAHAAAAP1RoZSBrZXkgaGFzIG1vcmUgbm9uLXplcm8gaG9sZGVycyB0aGFuIFtgTUFYX0FJUkRST1BfSE9MREVSU2BdLgAAAAATSG9sZGVyTGltaXRFeGNlZWRlZAAAAAAIAAAAFEFyaXRobWV0aWMgb3ZlcmZsb3cuAAAACE92ZXJmbG93AAAACQAAAEVUaGUga2V5IGhhZCBubyBob2xkZXJzIHdpdGggYSBub24temVybyBiYWxhbmNlIGF0IHRoZSBzbmFwc2hvdCBibG9jay4AAAAAAAAJTm9Ib2xkZXJzAAAAAAAACgAAAElUb2tlbiB0cmFuc2ZlciByZWNlaXZlZCBhbiB1bmV4cGVjdGVkIGFtb3VudCBvciB0b2tlbiBpcyBub3QgYWxsb3dsaXN0ZWQuAAAAAAAAEFVuc3VwcG9ydGVkVG9rZW4AAAAL",
        "AAAAAQAAAD5DbGFpbWFibGUgYW5kIGNsYWltZWQgYW1vdW50cyBmb3IgYSB3YWxsZXQgb24gYSBnaXZlbiBhaXJkcm9wLgAAAAAAAAAAABFBaXJkcm9wQWxsb2NhdGlvbgAAAAAAAAIAAAAwVW5jbGFpbWVkIHByby1yYXRhIHNoYXJlICgwIG9uY2UgZnVsbHkgY2xhaW1lZCkuAAAACWNsYWltYWJsZQAAAAAAAAsAAAA6QW1vdW50IHRoZSB3YWxsZXQgaGFzIGFscmVhZHkgY2xhaW1lZCAoMCBiZWZvcmUgY2xhaW1pbmcpLgAAAAAAB2NsYWltZWQAAAAACw==",
        "AAAAAAAAADRSZXR1cm5zIGB0cnVlYCBpZiBgdG9rZW5gIGlzIG9uIHRoZSBhZG1pbiBhbGxvd2xpc3QuAAAAFGlzX3Rva2VuX2FsbG93bGlzdGVkAAAAAQAAAAAAAAAFdG9rZW4AAAAAAAATAAAAAQAAAAE=",
        "AAAAAAAAASRSZXR1cm5zIHRoZSBjbGFpbWFibGUgYW5kIGNsYWltZWQgYW1vdW50cyBmb3IgYHdhbGxldGAgb24gYGFpcmRyb3BfaWRgLgoKQWxsb2NhdGlvbnMgYXJlIGRlcml2ZWQgZnJvbSB0aGUgc25hcHNob3QgYmFsYW5jZXMgZnJvemVuIGF0IGFpcmRyb3AKY3JlYXRpb24sIHNvIHRoZSByZXN1bHQgaXMgaW5kZXBlbmRlbnQgb2YgY3VycmVudCBrZXkgYmFsYW5jZXMuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6QWlyZHJvcE5vdEZvdW5kYCBpZiB0aGUgcmVxdWVzdGVkIGFpcmRyb3AgZG9lcyBub3QgZXhpc3QuAAAAFmdldF9haXJkcm9wX2FsbG9jYXRpb24AAAAAAAIAAAAAAAAACmFpcmRyb3BfaWQAAAAAAAYAAAAAAAAABndhbGxldAAAAAAAEwAAAAEAAAPpAAAH0AAAABFBaXJkcm9wQWxsb2NhdGlvbgAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAARZSZW1vdmVzIGEgcmV3YXJkIHRva2VuIGZyb20gdGhlIGFkbWluIGFsbG93bGlzdC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgcmVxdWlyZWQgY29udHJhY3QgY29uZmlndXJhdGlvbiBoYXMgbm90IGJlZW4gaW5pdGlhbGl6ZWQgb3Igc3RvcmVkLgotIGBDb250cmFjdEVycm9yOjpVbmF1dGhvcml6ZWRgIGlmIHRoZSBjYWxsZXIgb3Igc3VwcGxpZWQgYWRkcmVzcyBkb2VzIG5vdCBtZWV0IHRoZSByZXF1aXJlZCBhdXRob3JpemF0aW9uIGNoZWNrLgAAAAAAGHJlbW92ZV9hbGxvd2xpc3RlZF90b2tlbgAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAFdG9rZW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAQAAAIJTdGFibGUgcGF5bG9hZCBmb3IgdGhlIGBBaXJkcm9wQ2xhaW1lZGAgZXZlbnQuCgpUb3BpY3M6IGAoU3ltYm9sKCJBaXJkcm9wQ2xhaW1lZCIpLCBrZXlfaWQsIHdhbGxldClgCkRhdGE6ICAgYEFpcmRyb3BDbGFpbWVkRXZlbnRgAAAAAAAAAAAAE0FpcmRyb3BDbGFpbWVkRXZlbnQAAAAABAAAAAAAAAAKYWlyZHJvcF9pZAAAAAAABgAAADFSZXdhcmQgYW1vdW50IHRyYW5zZmVycmVkIHRvIHRoZSBjbGFpbWluZyBob2xkZXIuAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZ3YWxsZXQAAAAAABM=",
        "AAAAAQAAAHpTdGFibGUgcGF5bG9hZCBmb3IgdGhlIGBBaXJkcm9wQ3JlYXRlZGAgZXZlbnQuCgpUb3BpY3M6IGAoU3ltYm9sKCJBaXJkcm9wQ3JlYXRlZCIpLCBrZXlfaWQpYApEYXRhOiAgIGBBaXJkcm9wQ3JlYXRlZEV2ZW50YAAAAAAAAAAAABNBaXJkcm9wQ3JlYXRlZEV2ZW50AAAAAAcAAAAAAAAACmFpcmRyb3BfaWQAAAAAAAYAAAAAAAAABmZ1bmRlcgAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAxyZXdhcmRfdG9rZW4AAAATAAAAQUxlZGdlciBzZXF1ZW5jZSBudW1iZXIgYXQgd2hpY2ggaG9sZGVyIGJhbGFuY2VzIHdlcmUgc25hcHNob3R0ZWQuAAAAAAAAD3NuYXBzaG90X2xlZGdlcgAAAAAEAAAAAAAAAAx0b3RhbF9hbW91bnQAAAALAAAAX1N1bSBvZiBzbmFwc2hvdCBrZXkgYmFsYW5jZXMgYWNyb3NzIGFsbCBob2xkZXJzIHdpdGggYSBub24temVybwpiYWxhbmNlIGF0IHRoZSBjcmVhdGlvbiBsZWRnZXIuAAAAABV0b3RhbF9zbmFwc2hvdF9zdXBwbHkAAAAAAAAE",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    init: this.txFromJSON<Result<void>>,
        get_admin: this.txFromJSON<Option<string>>,
        set_admin: this.txFromJSON<Result<void>>,
        get_airdrop: this.txFromJSON<Result<Airdrop>>,
        claim_airdrop: this.txFromJSON<Result<i128>>,
        create_airdrop: this.txFromJSON<Result<u64>>,
        allowlist_token: this.txFromJSON<Result<void>>,
        is_token_allowlisted: this.txFromJSON<boolean>,
        get_airdrop_allocation: this.txFromJSON<Result<AirdropAllocation>>,
        remove_allowlisted_token: this.txFromJSON<Result<void>>
  }
}