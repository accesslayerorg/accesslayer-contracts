// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: holder-rewards
// Interface SHA-256: 0bee318c721f1dad9ba408657c13e22796188e9ec8e9da7a89f507b6efe97a37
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
 * Stored record of a key-holder balance snapshot.
 */
export interface KeyHolderSnapshot {
  /**
 * Number of non-zero balance leaves in the tree.
 */
holder_count: u32;
  key_id: string;
  /**
 * Ledger sequence whose checkpointed balances are committed.
 */
ledger_seq: u32;
  /**
 * Double-SHA-256 Merkle root over sorted non-zero `(wallet, balance)` leaves.
 */
merkle_root: Buffer;
  snapshot_id: u64;
  /**
 * Sum of non-zero balances committed into the tree at `ledger_seq`.
 */
total_supply: u32;
}


/**
 * Public metadata returned by `get_snapshot` for verifying holder balances.
 */
export interface KeySnapshotMetadata {
  /**
 * Number of holders with a non-zero balance at the snapshot ledger.
 */
holder_count: u32;
  /**
 * Merkle root against which `verify_balance` checks inclusion proofs.
 */
merkle_root: Buffer;
  /**
 * Sum of non-zero holder balances at the snapshot ledger.
 */
total_supply_at_snapshot: u32;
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

export type DataKey = {tag: "Admin", values: void} | {tag: "CreatorKeys", values: void} | {tag: "NextAirdropId", values: void} | {tag: "Airdrop", values: readonly [u64]} | {tag: "SnapshotBalance", values: readonly [u64, string]} | {tag: "Claimed", values: readonly [u64, string]} | {tag: "TokenAllowlist", values: readonly [string]} | {tag: "NextKeySnapshotId", values: void} | {tag: "KeyHolderSnapshot", values: readonly [u64]};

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
  11: {message:"UnsupportedToken"},
  /**
   * No key-holder balance snapshot exists with the given id.
   */
  12: {message:"SnapshotNotFound"},
  /**
   * The requested snapshot ledger is after the current ledger sequence.
   */
  13: {message:"FutureLedger"},
  /**
   * The key has more non-zero holders than `MAX_SNAPSHOT_HOLDERS`.
   */
  14: {message:"SnapshotHolderLimitExceeded"}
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
 * Stable payload for the `ksnap_tk` event.
 *
 * Topics: `(KEY_SNAPSHOT_CREATED_EVENT_NAME, key_id)`
 * Data:   `KeySnapshotCreatedEvent`
 */
export interface KeySnapshotCreatedEvent {
  /**
 * Number of wallets with a non-zero balance at `ledger_seq`.
 */
holder_count: u32;
  key_id: string;
  /**
 * Ledger sequence number whose checkpointed balances were committed.
 */
ledger_seq: u32;
  /**
 * Merkle root over sorted, non-zero `(wallet, balance)` leaf pairs.
 */
merkle_root: Buffer;
  snapshot_id: u64;
  /**
 * Sum of the non-zero balances committed into the tree.
 */
total_supply: u32;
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
   * Construct and simulate a get_snapshot transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns verification metadata for key-holder snapshot `snapshot_id`:
   * `merkle_root`, `holder_count`, and `total_supply_at_snapshot`.
   *
   * # Errors
   *
   * - `ContractError::SnapshotNotFound` if no snapshot exists with `snapshot_id`.
   */
  get_snapshot: ({snapshot_id}: {snapshot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<KeySnapshotMetadata>>>

  /**
   * Construct and simulate a take_snapshot transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Takes a balance snapshot of `key_id` at `ledger_seq` and commits a Merkle
   * root over sorted non-zero `(wallet, balance)` leaf pairs.
   *
   * Balances are read from creator-keys ledger-indexed checkpoints
   * (`balance_at`) at `ledger_seq`, never from live balances, so balances
   * that changed between `ledger_seq` and now are still committed at their
   * value in force at `ledger_seq` (provided checkpoints were retained).
   * Wallets with zero balance at `ledger_seq` are excluded from the tree and
   * from `holder_count`. An empty snapshot (`holder_count == 0`,
   * `total_supply == 0`) stores the deterministic empty-tree root and never
   * verifies any proof. At most [`MAX_SNAPSHOT_HOLDERS`] non-zero holders
   * are supported per snapshot.
   *
   * Returns the new monotonic `snapshot_id` (starting at `1`).
   *
   * # Authorization
   *
   * - `caller` must be the key creator (`key_id`) or the protocol admin, and
   * must authorize this call (an authorized caller is required).
   *
   * # Errors
   *
   * - `ContractError::NotInitialized` if `init` has not been called.
   * - `ContractError::Unauthor
   */
  take_snapshot: ({key_id, caller, ledger_seq}: {key_id: string, caller: string, ledger_seq: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u64>>>

  /**
   * Construct and simulate a verify_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Verifies that `(wallet, balance)` is one of the committed non-zero leaf
   * pairs in key-holder snapshot `snapshot_id` using a sibling-hash `proof`.
   *
   * `proof` contains sibling hashes from the leaf's level up to (but not
   * including) the root. Each sibling is hashed with the running node via
   * commutative double-SHA-256 pair hashing (smaller 32-byte hash first).
   *
   * Returns `true` for a valid proof and `false` for an invalid proof, a zero
   * `balance` (zero-balance wallets are never leaves), an unknown
   * `snapshot_id`, or an empty snapshot (`holder_count == 0`).
   */
  verify_balance: ({snapshot_id, wallet, balance, proof}: {snapshot_id: u64, wallet: string, balance: u32, proof: Array<Buffer>}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a get_key_snapshot transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the full stored snapshot record for `snapshot_id` (including
   * `key_id` and `ledger_seq`).
   *
   * # Errors
   *
   * - `ContractError::SnapshotNotFound` if no snapshot exists with `snapshot_id`.
   */
  get_key_snapshot: ({snapshot_id}: {snapshot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<KeyHolderSnapshot>>>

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
      new ContractSpec([ "AAAAAAAAANxSZXR1cm5zIHZlcmlmaWNhdGlvbiBtZXRhZGF0YSBmb3Iga2V5LWhvbGRlciBzbmFwc2hvdCBgc25hcHNob3RfaWRgOgpgbWVya2xlX3Jvb3RgLCBgaG9sZGVyX2NvdW50YCwgYW5kIGB0b3RhbF9zdXBwbHlfYXRfc25hcHNob3RgLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OlNuYXBzaG90Tm90Rm91bmRgIGlmIG5vIHNuYXBzaG90IGV4aXN0cyB3aXRoIGBzbmFwc2hvdF9pZGAuAAAADGdldF9zbmFwc2hvdAAAAAEAAAAAAAAAC3NuYXBzaG90X2lkAAAAAAYAAAABAAAD6QAAB9AAAAATS2V5U25hcHNob3RNZXRhZGF0YQAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAABABUYWtlcyBhIGJhbGFuY2Ugc25hcHNob3Qgb2YgYGtleV9pZGAgYXQgYGxlZGdlcl9zZXFgIGFuZCBjb21taXRzIGEgTWVya2xlCnJvb3Qgb3ZlciBzb3J0ZWQgbm9uLXplcm8gYCh3YWxsZXQsIGJhbGFuY2UpYCBsZWFmIHBhaXJzLgoKQmFsYW5jZXMgYXJlIHJlYWQgZnJvbSBjcmVhdG9yLWtleXMgbGVkZ2VyLWluZGV4ZWQgY2hlY2twb2ludHMKKGBiYWxhbmNlX2F0YCkgYXQgYGxlZGdlcl9zZXFgLCBuZXZlciBmcm9tIGxpdmUgYmFsYW5jZXMsIHNvIGJhbGFuY2VzCnRoYXQgY2hhbmdlZCBiZXR3ZWVuIGBsZWRnZXJfc2VxYCBhbmQgbm93IGFyZSBzdGlsbCBjb21taXR0ZWQgYXQgdGhlaXIKdmFsdWUgaW4gZm9yY2UgYXQgYGxlZGdlcl9zZXFgIChwcm92aWRlZCBjaGVja3BvaW50cyB3ZXJlIHJldGFpbmVkKS4KV2FsbGV0cyB3aXRoIHplcm8gYmFsYW5jZSBhdCBgbGVkZ2VyX3NlcWAgYXJlIGV4Y2x1ZGVkIGZyb20gdGhlIHRyZWUgYW5kCmZyb20gYGhvbGRlcl9jb3VudGAuIEFuIGVtcHR5IHNuYXBzaG90IChgaG9sZGVyX2NvdW50ID09IDBgLApgdG90YWxfc3VwcGx5ID09IDBgKSBzdG9yZXMgdGhlIGRldGVybWluaXN0aWMgZW1wdHktdHJlZSByb290IGFuZCBuZXZlcgp2ZXJpZmllcyBhbnkgcHJvb2YuIEF0IG1vc3QgW2BNQVhfU05BUFNIT1RfSE9MREVSU2BdIG5vbi16ZXJvIGhvbGRlcnMKYXJlIHN1cHBvcnRlZCBwZXIgc25hcHNob3QuCgpSZXR1cm5zIHRoZSBuZXcgbW9ub3RvbmljIGBzbmFwc2hvdF9pZGAgKHN0YXJ0aW5nIGF0IGAxYCkuCgojIEF1dGhvcml6YXRpb24KCi0gYGNhbGxlcmAgbXVzdCBiZSB0aGUga2V5IGNyZWF0b3IgKGBrZXlfaWRgKSBvciB0aGUgcHJvdG9jb2wgYWRtaW4sIGFuZAptdXN0IGF1dGhvcml6ZSB0aGlzIGNhbGwgKGFuIGF1dGhvcml6ZWQgY2FsbGVyIGlzIHJlcXVpcmVkKS4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgYGluaXRgIGhhcyBub3QgYmVlbiBjYWxsZWQuCi0gYENvbnRyYWN0RXJyb3I6OlVuYXV0aG9yAAAADXRha2Vfc25hcHNob3QAAAAAAAADAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAKbGVkZ2VyX3NlcQAAAAAABAAAAAEAAAPpAAAABgAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAiZWZXJpZmllcyB0aGF0IGAod2FsbGV0LCBiYWxhbmNlKWAgaXMgb25lIG9mIHRoZSBjb21taXR0ZWQgbm9uLXplcm8gbGVhZgpwYWlycyBpbiBrZXktaG9sZGVyIHNuYXBzaG90IGBzbmFwc2hvdF9pZGAgdXNpbmcgYSBzaWJsaW5nLWhhc2ggYHByb29mYC4KCmBwcm9vZmAgY29udGFpbnMgc2libGluZyBoYXNoZXMgZnJvbSB0aGUgbGVhZidzIGxldmVsIHVwIHRvIChidXQgbm90CmluY2x1ZGluZykgdGhlIHJvb3QuIEVhY2ggc2libGluZyBpcyBoYXNoZWQgd2l0aCB0aGUgcnVubmluZyBub2RlIHZpYQpjb21tdXRhdGl2ZSBkb3VibGUtU0hBLTI1NiBwYWlyIGhhc2hpbmcgKHNtYWxsZXIgMzItYnl0ZSBoYXNoIGZpcnN0KS4KClJldHVybnMgYHRydWVgIGZvciBhIHZhbGlkIHByb29mIGFuZCBgZmFsc2VgIGZvciBhbiBpbnZhbGlkIHByb29mLCBhIHplcm8KYGJhbGFuY2VgICh6ZXJvLWJhbGFuY2Ugd2FsbGV0cyBhcmUgbmV2ZXIgbGVhdmVzKSwgYW4gdW5rbm93bgpgc25hcHNob3RfaWRgLCBvciBhbiBlbXB0eSBzbmFwc2hvdCAoYGhvbGRlcl9jb3VudCA9PSAwYCkuAAAAAAAOdmVyaWZ5X2JhbGFuY2UAAAAAAAQAAAAAAAAAC3NuYXBzaG90X2lkAAAAAAYAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAAHYmFsYW5jZQAAAAAEAAAAAAAAAAVwcm9vZgAAAAAAA+oAAAPuAAAAIAAAAAEAAAAB",
        "AAAAAAAAALlSZXR1cm5zIHRoZSBmdWxsIHN0b3JlZCBzbmFwc2hvdCByZWNvcmQgZm9yIGBzbmFwc2hvdF9pZGAgKGluY2x1ZGluZwpga2V5X2lkYCBhbmQgYGxlZGdlcl9zZXFgKS4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpTbmFwc2hvdE5vdEZvdW5kYCBpZiBubyBzbmFwc2hvdCBleGlzdHMgd2l0aCBgc25hcHNob3RfaWRgLgAAAAAAABBnZXRfa2V5X3NuYXBzaG90AAAAAQAAAAAAAAALc25hcHNob3RfaWQAAAAABgAAAAEAAAPpAAAH0AAAABFLZXlIb2xkZXJTbmFwc2hvdAAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAQAAAC9TdG9yZWQgcmVjb3JkIG9mIGEga2V5LWhvbGRlciBiYWxhbmNlIHNuYXBzaG90LgAAAAAAAAAAEUtleUhvbGRlclNuYXBzaG90AAAAAAAABgAAAC5OdW1iZXIgb2Ygbm9uLXplcm8gYmFsYW5jZSBsZWF2ZXMgaW4gdGhlIHRyZWUuAAAAAAAMaG9sZGVyX2NvdW50AAAABAAAAAAAAAAGa2V5X2lkAAAAAAATAAAAOkxlZGdlciBzZXF1ZW5jZSB3aG9zZSBjaGVja3BvaW50ZWQgYmFsYW5jZXMgYXJlIGNvbW1pdHRlZC4AAAAAAApsZWRnZXJfc2VxAAAAAAAEAAAAS0RvdWJsZS1TSEEtMjU2IE1lcmtsZSByb290IG92ZXIgc29ydGVkIG5vbi16ZXJvIGAod2FsbGV0LCBiYWxhbmNlKWAgbGVhdmVzLgAAAAALbWVya2xlX3Jvb3QAAAAD7gAAACAAAAAAAAAAC3NuYXBzaG90X2lkAAAAAAYAAABBU3VtIG9mIG5vbi16ZXJvIGJhbGFuY2VzIGNvbW1pdHRlZCBpbnRvIHRoZSB0cmVlIGF0IGBsZWRnZXJfc2VxYC4AAAAAAAAMdG90YWxfc3VwcGx5AAAABA==",
        "AAAAAQAAAElQdWJsaWMgbWV0YWRhdGEgcmV0dXJuZWQgYnkgYGdldF9zbmFwc2hvdGAgZm9yIHZlcmlmeWluZyBob2xkZXIgYmFsYW5jZXMuAAAAAAAAAAAAABNLZXlTbmFwc2hvdE1ldGFkYXRhAAAAAAMAAABBTnVtYmVyIG9mIGhvbGRlcnMgd2l0aCBhIG5vbi16ZXJvIGJhbGFuY2UgYXQgdGhlIHNuYXBzaG90IGxlZGdlci4AAAAAAAAMaG9sZGVyX2NvdW50AAAABAAAAENNZXJrbGUgcm9vdCBhZ2FpbnN0IHdoaWNoIGB2ZXJpZnlfYmFsYW5jZWAgY2hlY2tzIGluY2x1c2lvbiBwcm9vZnMuAAAAAAttZXJrbGVfcm9vdAAAAAPuAAAAIAAAADdTdW0gb2Ygbm9uLXplcm8gaG9sZGVyIGJhbGFuY2VzIGF0IHRoZSBzbmFwc2hvdCBsZWRnZXIuAAAAABh0b3RhbF9zdXBwbHlfYXRfc25hcHNob3QAAAAE",
        "AAAAAAAAAM1Jbml0aWFsaXplcyB0aGUgY29udHJhY3Qgd2l0aCBhbiBhZG1pbiBhbmQgdGhlIGNyZWF0b3Ita2V5cyBjb250cmFjdAphZGRyZXNzIHVzZWQgdG8gc25hcHNob3QgaG9sZGVyIGJhbGFuY2VzLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGAgaWYgdGhlIGNvbnRyYWN0IGhhcyBhbHJlYWR5IGJlZW4gaW5pdGlhbGl6ZWQuAAAAAAAABGluaXQAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAAFWNyZWF0b3Jfa2V5c19jb250cmFjdAAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAADNSZXR1cm5zIHRoZSBwcm90b2NvbCBhZG1pbiBhZGRyZXNzLCBpZiBpbml0aWFsaXplZC4AAAAACWdldF9hZG1pbgAAAAAAAAAAAAABAAAD6AAAABM=",
        "AAAAAAAAAL1VcGRhdGVzIHRoZSBhZG1pbiBhZGRyZXNzLiBSZXF1aXJlcyBhdXRob3JpemF0aW9uIGZyb20gdGhlIGN1cnJlbnQgYWRtaW4uCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgIGlmIHJlcXVpcmVkIGNvbnRyYWN0IGNvbmZpZ3VyYXRpb24gaGFzIG5vdCBiZWVuIGluaXRpYWxpemVkIG9yIHN0b3JlZC4AAAAAAAAJc2V0X2FkbWluAAAAAAAAAQAAAAAAAAAJbmV3X2FkbWluAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAQAAAElGdWxsIHJlY29yZCBvZiBhIGNyZWF0ZWQgYWlyZHJvcCwgaW5jbHVkaW5nIGl0cyBob2xkZXIgc25hcHNob3QgbWV0YWRhdGEuAAAAAAAAAAAAAAdBaXJkcm9wAAAAAAgAAAAAAAAACmFpcmRyb3BfaWQAAAAAAAYAAAAyV2FsbGV0IChjcmVhdG9yIG9yIGFkbWluKSB0aGF0IGZ1bmRlZCB0aGUgYWlyZHJvcC4AAAAAAAZmdW5kZXIAAAAAABMAAAAAAAAABmtleV9pZAAAAAAAEwAAADVTRVAtNDEgdG9rZW4gY29udHJhY3QgYWRkcmVzcyBwYXlpbmcgb3V0IHRoZSByZXdhcmRzLgAAAAAAAAxyZXdhcmRfdG9rZW4AAAATAAAAQUxlZGdlciBzZXF1ZW5jZSBudW1iZXIgYXQgd2hpY2ggaG9sZGVyIGJhbGFuY2VzIHdlcmUgc25hcHNob3R0ZWQuAAAAAAAAD3NuYXBzaG90X2xlZGdlcgAAAAAEAAAARVRvdGFsIHJld2FyZCB0b2tlbnMgZnVuZGVkLCBkaXN0cmlidXRlZCBwcm8tcmF0YSBhY3Jvc3MgdGhlIHNuYXBzaG90LgAAAAAAAAx0b3RhbF9hbW91bnQAAAALAAAAKlJld2FyZHMgY2xhaW1lZCBzbyBmYXIgYWNyb3NzIGFsbCBob2xkZXJzLgAAAAAADXRvdGFsX2NsYWltZWQAAAAAAAALAAAARFN1bSBvZiBzbmFwc2hvdCBrZXkgYmFsYW5jZXMgYWNyb3NzIGhvbGRlcnMgd2l0aCBhIG5vbi16ZXJvIGJhbGFuY2UuAAAAFXRvdGFsX3NuYXBzaG90X3N1cHBseQAAAAAAAAQ=",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAACQAAAAAAAAAPUHJvdG9jb2wgYWRtaW4uAAAAAAVBZG1pbgAAAAAAAAAAAABCQWRkcmVzcyBvZiB0aGUgY3JlYXRvci1rZXlzIGNvbnRyYWN0IHVzZWQgdG8gcmVhZCBob2xkZXIgYmFsYW5jZXMuAAAAAAALQ3JlYXRvcktleXMAAAAAAAAAAB1Nb25vdG9uaWMgYWlyZHJvcCBpZCBjb3VudGVyLgAAAAAAAA1OZXh0QWlyZHJvcElkAAAAAAAAAQAAAC9BaXJkcm9wIHJlY29yZDogYERhdGFLZXk6OkFpcmRyb3AoYWlyZHJvcF9pZClgLgAAAAAHQWlyZHJvcAAAAAABAAAABgAAAAEAAABFU25hcHNob3Qga2V5IGJhbGFuY2U6IGBEYXRhS2V5OjpTbmFwc2hvdEJhbGFuY2UoYWlyZHJvcF9pZCwgd2FsbGV0KWAuAAAAAAAAD1NuYXBzaG90QmFsYW5jZQAAAAACAAAABgAAABMAAAABAAAAUFdoZXRoZXIgYSB3YWxsZXQgaGFzIGNsYWltZWQgYW4gYWlyZHJvcDogYERhdGFLZXk6OkNsYWltZWQoYWlyZHJvcF9pZCwgd2FsbGV0KWAuAAAAB0NsYWltZWQAAAAAAgAAAAYAAAATAAAAAQAAAEZBZG1pbi12ZXR0ZWQgcmV3YXJkIHRva2VuIGFsbG93bGlzdDogYERhdGFLZXk6OlRva2VuQWxsb3dsaXN0KHRva2VuKWAuAAAAAAAOVG9rZW5BbGxvd2xpc3QAAAAAAAEAAAATAAAAAAAAAD9Nb25vdG9uaWMga2V5LWhvbGRlciBzbmFwc2hvdCBpZCBjb3VudGVyIChpbiBpbnN0YW5jZSBzdG9yYWdlKS4AAAAAEU5leHRLZXlTbmFwc2hvdElkAAAAAAAAAQAAAE5LZXktaG9sZGVyIGJhbGFuY2Ugc25hcHNob3QgcmVjb3JkOiBgRGF0YUtleTo6S2V5SG9sZGVyU25hcHNob3Qoc25hcHNob3RfaWQpYC4AAAAAABFLZXlIb2xkZXJTbmFwc2hvdAAAAAAAAAEAAAAG",
        "AAAAAAAAAJRSZXR1cm5zIHRoZSBmdWxsIGFpcmRyb3AgcmVjb3JkLCBpbmNsdWRpbmcgc25hcHNob3QgbWV0YWRhdGEuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6QWlyZHJvcE5vdEZvdW5kYCBpZiB0aGUgcmVxdWVzdGVkIGFpcmRyb3AgZG9lcyBub3QgZXhpc3QuAAAAC2dldF9haXJkcm9wAAAAAAEAAAAAAAAACmFpcmRyb3BfaWQAAAAAAAYAAAABAAAD6QAAB9AAAAAHQWlyZHJvcAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAhVDbGFpbXMgdGhlIGNhbGxlcidzIHByby1yYXRhIHNoYXJlIG9mIGFuIGFpcmRyb3AgYW5kIHRyYW5zZmVycyB0aGUKcmV3YXJkIHRva2Vucy4gRWFjaCB3YWxsZXQgbWF5IGNsYWltIGFuIGFpcmRyb3AgYXQgbW9zdCBvbmNlLgoKCiMgQXV0aG9yaXphdGlvbgoKYGNhbGxlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCiMgRXJyb3JzCgotIFtgQ29udHJhY3RFcnJvcjo6QWlyZHJvcE5vdEZvdW5kYF0gaWYgdGhlIGFpcmRyb3AgZG9lcyBub3QgZXhpc3QuCi0gW2BDb250cmFjdEVycm9yOjpBbHJlYWR5Q2xhaW1lZGBdIG9uIGEgc2Vjb25kIGNsYWltIGJ5IHRoZSBzYW1lIHdhbGxldC4KLSBbYENvbnRyYWN0RXJyb3I6Ok5vQWxsb2NhdGlvbmBdIGlmIHRoZSB3YWxsZXQgaGVsZCBubyBrZXlzIGF0IHRoZQpzbmFwc2hvdCBibG9jay4KLSBgQ29udHJhY3RFcnJvcjo6T3ZlcmZsb3dgIGlmIGFuIGFyaXRobWV0aWMgb3BlcmF0aW9uIG92ZXJmbG93cyBvciB1bmRlcmZsb3dzLgotIGBDb250cmFjdEVycm9yOjpVbnN1cHBvcnRlZFRva2VuYAAAAAAAAA1jbGFpbV9haXJkcm9wAAAAAAAAAgAAAAAAAAAKYWlyZHJvcF9pZAAAAAAABgAAAAAAAAAGY2FsbGVyAAAAAAATAAAAAQAAA+kAAAALAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAABABDcmVhdGVzIGFuIGFpcmRyb3AgZm9yIGBrZXlfaWRgIGZ1bmRlZCBieSBgY2FsbGVyYCwgc25hcHNob3R0aW5nIGV2ZXJ5CmN1cnJlbnQgaG9sZGVyJ3Mga2V5IGJhbGFuY2UgYXQgdGhlIGNyZWF0aW9uIGxlZGdlci4KCmBjYWxsZXJgIG11c3QgYmUgdGhlIGtleSdzIGNyZWF0b3IgKGBrZXlfaWRgIGl0c2VsZiwgbWF0Y2hpbmcgdGhlCmNyZWF0b3Ita2V5cyBjb252ZW50aW9uKSBvciB0aGUgcHJvdG9jb2wgYWRtaW4uIGB0b3RhbF9hbW91bnRgIG9mCmByZXdhcmRfdG9rZW5gIGlzIHRyYW5zZmVycmVkIGZyb20gYGNhbGxlcmAgaW50byB0aGlzIGNvbnRyYWN0IGFuZCBwYWlkCm91dCB0byBob2xkZXJzIHByby1yYXRhIHRvIHRoZWlyIHNuYXBzaG90IGJhbGFuY2VzIHdoZW4gdGhleSBjbGFpbS4KClJldHVybnMgdGhlIHVuaXF1ZSBgYWlyZHJvcF9pZGAuCgoKIyBBdXRob3JpemF0aW9uCgpgY2FsbGVyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KIyBFcnJvcnMKCi0gW2BDb250cmFjdEVycm9yOjpOb3RJbml0aWFsaXplZGBdIGlmIGBpbml0YCBoYXMgbm90IGJlZW4gY2FsbGVkLgotIFtgQ29udHJhY3RFcnJvcjo6VW5hdXRob3JpemVkYF0gaWYgYGNhbGxlcmAgaXMgbmVpdGhlciB0aGUgY3JlYXRvcgpub3IgdGhlIGFkbWluLgotIFtgQ29udHJhY3RFcnJvcjo6Tm90UG9zaXRpdmVBbW91bnRgXSBpZiBgdG90YWxfYW1vdW50IDw9IDBgLgotIFtgQ29udHJhY3RFcnJvcjo6SG9sZGVyTGltaXRFeGNlZWRlZGBdIGlmIHRoZSBrZXkgaGFzIG1vcmUgdGhhbgpbYE1BWF9BSVJEUk9QX0hPTERFUlNgXSBub24temVybyBob2xkZXIgYmFsYW5jZXMuCi0gW2BDb250cmFjdEVycm9yOjpOb0hvbGRlcnNgXSBpZiBubyBob2xkZXIgaGFzIGEgbm9uLXplcm8gYmFsYW5jZS4KLSBgQ29udHJhY3RFcnJvcjo6T3ZlcmZsb3dgIGlmIGFuIGFyaXRobWV0aWMgb3BlcmF0aW9uIG92ZXJmbG93cyBvciB1bmRlcmZsb3dzLgotIGBDb250cmFjdEVycm9yOjpVbnN1cHBvcnRlZFRva2VuYCBpZiB0aGUgdG9rZW4gaXMgAAAADmNyZWF0ZV9haXJkcm9wAAAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAMcmV3YXJkX3Rva2VuAAAAEwAAAAAAAAAMdG90YWxfYW1vdW50AAAACwAAAAEAAAPpAAAABgAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAATBBZGRzIGEgcmV3YXJkIHRva2VuIHRvIHRoZSBhZG1pbiBhbGxvd2xpc3Qgc28gaXQgY2FuIGJlIHVzZWQgZm9yIGFpcmRyb3BzLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6Ok5vdEluaXRpYWxpemVkYCBpZiByZXF1aXJlZCBjb250cmFjdCBjb25maWd1cmF0aW9uIGhhcyBub3QgYmVlbiBpbml0aWFsaXplZCBvciBzdG9yZWQuCi0gYENvbnRyYWN0RXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgdGhlIGNhbGxlciBvciBzdXBwbGllZCBhZGRyZXNzIGRvZXMgbm90IG1lZXQgdGhlIHJlcXVpcmVkIGF1dGhvcml6YXRpb24gY2hlY2suAAAAD2FsbG93bGlzdF90b2tlbgAAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABXRva2VuAAAAAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAABAAAAGhDb250cmFjdCBlcnJvciB2YXJpYW50cy4KCioqSU1QT1JUQU5UKio6IGFwcGVuZCBvbmx5IOKAlCBuZXZlciBpbnNlcnQgb3IgcmVvcmRlci4gRGlzY3JpbWluYW50cyBhcmUgQUJJLgAAAAAAAAANQ29udHJhY3RFcnJvcgAAAAAAAA4AAAAmQ29udHJhY3QgaGFzIGFscmVhZHkgYmVlbiBpbml0aWFsaXplZC4AAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAiQ29udHJhY3QgaGFzIG5vdCBiZWVuIGluaXRpYWxpemVkLgAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAMENhbGxlciBpcyBuZWl0aGVyIHRoZSBrZXkgY3JlYXRvciBub3IgdGhlIGFkbWluLgAAAAxVbmF1dGhvcml6ZWQAAAADAAAAKGB0b3RhbF9hbW91bnRgIGlzIG5vdCBncmVhdGVyIHRoYW4gemVyby4AAAARTm90UG9zaXRpdmVBbW91bnQAAAAAAAAEAAAAJE5vIGFpcmRyb3AgZXhpc3RzIHdpdGggdGhlIGdpdmVuIGlkLgAAAA9BaXJkcm9wTm90Rm91bmQAAAAABQAAACxUaGUgd2FsbGV0IGhhcyBhbHJlYWR5IGNsYWltZWQgdGhpcyBhaXJkcm9wLgAAAA5BbHJlYWR5Q2xhaW1lZAAAAAAABgAAAERUaGUgd2FsbGV0IGhlbGQgbm8ga2V5cyBhdCB0aGUgc25hcHNob3QgYmxvY2sgYW5kIGNhbiBjbGFpbSBub3RoaW5nLgAAAAxOb0FsbG9jYXRpb24AAAAHAAAAP1RoZSBrZXkgaGFzIG1vcmUgbm9uLXplcm8gaG9sZGVycyB0aGFuIFtgTUFYX0FJUkRST1BfSE9MREVSU2BdLgAAAAATSG9sZGVyTGltaXRFeGNlZWRlZAAAAAAIAAAAFEFyaXRobWV0aWMgb3ZlcmZsb3cuAAAACE92ZXJmbG93AAAACQAAAEVUaGUga2V5IGhhZCBubyBob2xkZXJzIHdpdGggYSBub24temVybyBiYWxhbmNlIGF0IHRoZSBzbmFwc2hvdCBibG9jay4AAAAAAAAJTm9Ib2xkZXJzAAAAAAAACgAAAElUb2tlbiB0cmFuc2ZlciByZWNlaXZlZCBhbiB1bmV4cGVjdGVkIGFtb3VudCBvciB0b2tlbiBpcyBub3QgYWxsb3dsaXN0ZWQuAAAAAAAAEFVuc3VwcG9ydGVkVG9rZW4AAAALAAAAOE5vIGtleS1ob2xkZXIgYmFsYW5jZSBzbmFwc2hvdCBleGlzdHMgd2l0aCB0aGUgZ2l2ZW4gaWQuAAAAEFNuYXBzaG90Tm90Rm91bmQAAAAMAAAAQ1RoZSByZXF1ZXN0ZWQgc25hcHNob3QgbGVkZ2VyIGlzIGFmdGVyIHRoZSBjdXJyZW50IGxlZGdlciBzZXF1ZW5jZS4AAAAADEZ1dHVyZUxlZGdlcgAAAA0AAAA+VGhlIGtleSBoYXMgbW9yZSBub24temVybyBob2xkZXJzIHRoYW4gYE1BWF9TTkFQU0hPVF9IT0xERVJTYC4AAAAAABtTbmFwc2hvdEhvbGRlckxpbWl0RXhjZWVkZWQAAAAADg==",
        "AAAAAQAAAD5DbGFpbWFibGUgYW5kIGNsYWltZWQgYW1vdW50cyBmb3IgYSB3YWxsZXQgb24gYSBnaXZlbiBhaXJkcm9wLgAAAAAAAAAAABFBaXJkcm9wQWxsb2NhdGlvbgAAAAAAAAIAAAAwVW5jbGFpbWVkIHByby1yYXRhIHNoYXJlICgwIG9uY2UgZnVsbHkgY2xhaW1lZCkuAAAACWNsYWltYWJsZQAAAAAAAAsAAAA6QW1vdW50IHRoZSB3YWxsZXQgaGFzIGFscmVhZHkgY2xhaW1lZCAoMCBiZWZvcmUgY2xhaW1pbmcpLgAAAAAAB2NsYWltZWQAAAAACw==",
        "AAAAAAAAADRSZXR1cm5zIGB0cnVlYCBpZiBgdG9rZW5gIGlzIG9uIHRoZSBhZG1pbiBhbGxvd2xpc3QuAAAAFGlzX3Rva2VuX2FsbG93bGlzdGVkAAAAAQAAAAAAAAAFdG9rZW4AAAAAAAATAAAAAQAAAAE=",
        "AAAAAAAAASRSZXR1cm5zIHRoZSBjbGFpbWFibGUgYW5kIGNsYWltZWQgYW1vdW50cyBmb3IgYHdhbGxldGAgb24gYGFpcmRyb3BfaWRgLgoKQWxsb2NhdGlvbnMgYXJlIGRlcml2ZWQgZnJvbSB0aGUgc25hcHNob3QgYmFsYW5jZXMgZnJvemVuIGF0IGFpcmRyb3AKY3JlYXRpb24sIHNvIHRoZSByZXN1bHQgaXMgaW5kZXBlbmRlbnQgb2YgY3VycmVudCBrZXkgYmFsYW5jZXMuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6QWlyZHJvcE5vdEZvdW5kYCBpZiB0aGUgcmVxdWVzdGVkIGFpcmRyb3AgZG9lcyBub3QgZXhpc3QuAAAAFmdldF9haXJkcm9wX2FsbG9jYXRpb24AAAAAAAIAAAAAAAAACmFpcmRyb3BfaWQAAAAAAAYAAAAAAAAABndhbGxldAAAAAAAEwAAAAEAAAPpAAAH0AAAABFBaXJkcm9wQWxsb2NhdGlvbgAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAARZSZW1vdmVzIGEgcmV3YXJkIHRva2VuIGZyb20gdGhlIGFkbWluIGFsbG93bGlzdC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgcmVxdWlyZWQgY29udHJhY3QgY29uZmlndXJhdGlvbiBoYXMgbm90IGJlZW4gaW5pdGlhbGl6ZWQgb3Igc3RvcmVkLgotIGBDb250cmFjdEVycm9yOjpVbmF1dGhvcml6ZWRgIGlmIHRoZSBjYWxsZXIgb3Igc3VwcGxpZWQgYWRkcmVzcyBkb2VzIG5vdCBtZWV0IHRoZSByZXF1aXJlZCBhdXRob3JpemF0aW9uIGNoZWNrLgAAAAAAGHJlbW92ZV9hbGxvd2xpc3RlZF90b2tlbgAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAFdG9rZW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAQAAAIJTdGFibGUgcGF5bG9hZCBmb3IgdGhlIGBBaXJkcm9wQ2xhaW1lZGAgZXZlbnQuCgpUb3BpY3M6IGAoU3ltYm9sKCJBaXJkcm9wQ2xhaW1lZCIpLCBrZXlfaWQsIHdhbGxldClgCkRhdGE6ICAgYEFpcmRyb3BDbGFpbWVkRXZlbnRgAAAAAAAAAAAAE0FpcmRyb3BDbGFpbWVkRXZlbnQAAAAABAAAAAAAAAAKYWlyZHJvcF9pZAAAAAAABgAAADFSZXdhcmQgYW1vdW50IHRyYW5zZmVycmVkIHRvIHRoZSBjbGFpbWluZyBob2xkZXIuAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZ3YWxsZXQAAAAAABM=",
        "AAAAAQAAAHpTdGFibGUgcGF5bG9hZCBmb3IgdGhlIGBBaXJkcm9wQ3JlYXRlZGAgZXZlbnQuCgpUb3BpY3M6IGAoU3ltYm9sKCJBaXJkcm9wQ3JlYXRlZCIpLCBrZXlfaWQpYApEYXRhOiAgIGBBaXJkcm9wQ3JlYXRlZEV2ZW50YAAAAAAAAAAAABNBaXJkcm9wQ3JlYXRlZEV2ZW50AAAAAAcAAAAAAAAACmFpcmRyb3BfaWQAAAAAAAYAAAAAAAAABmZ1bmRlcgAAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAxyZXdhcmRfdG9rZW4AAAATAAAAQUxlZGdlciBzZXF1ZW5jZSBudW1iZXIgYXQgd2hpY2ggaG9sZGVyIGJhbGFuY2VzIHdlcmUgc25hcHNob3R0ZWQuAAAAAAAAD3NuYXBzaG90X2xlZGdlcgAAAAAEAAAAAAAAAAx0b3RhbF9hbW91bnQAAAALAAAAX1N1bSBvZiBzbmFwc2hvdCBrZXkgYmFsYW5jZXMgYWNyb3NzIGFsbCBob2xkZXJzIHdpdGggYSBub24temVybwpiYWxhbmNlIGF0IHRoZSBjcmVhdGlvbiBsZWRnZXIuAAAAABV0b3RhbF9zbmFwc2hvdF9zdXBwbHkAAAAAAAAE",
        "AAAAAQAAAH9TdGFibGUgcGF5bG9hZCBmb3IgdGhlIGBrc25hcF90a2AgZXZlbnQuCgpUb3BpY3M6IGAoS0VZX1NOQVBTSE9UX0NSRUFURURfRVZFTlRfTkFNRSwga2V5X2lkKWAKRGF0YTogICBgS2V5U25hcHNob3RDcmVhdGVkRXZlbnRgAAAAAAAAAAAXS2V5U25hcHNob3RDcmVhdGVkRXZlbnQAAAAABgAAADpOdW1iZXIgb2Ygd2FsbGV0cyB3aXRoIGEgbm9uLXplcm8gYmFsYW5jZSBhdCBgbGVkZ2VyX3NlcWAuAAAAAAAMaG9sZGVyX2NvdW50AAAABAAAAAAAAAAGa2V5X2lkAAAAAAATAAAAQkxlZGdlciBzZXF1ZW5jZSBudW1iZXIgd2hvc2UgY2hlY2twb2ludGVkIGJhbGFuY2VzIHdlcmUgY29tbWl0dGVkLgAAAAAACmxlZGdlcl9zZXEAAAAAAAQAAABBTWVya2xlIHJvb3Qgb3ZlciBzb3J0ZWQsIG5vbi16ZXJvIGAod2FsbGV0LCBiYWxhbmNlKWAgbGVhZiBwYWlycy4AAAAAAAALbWVya2xlX3Jvb3QAAAAD7gAAACAAAAAAAAAAC3NuYXBzaG90X2lkAAAAAAYAAAA1U3VtIG9mIHRoZSBub24temVybyBiYWxhbmNlcyBjb21taXR0ZWQgaW50byB0aGUgdHJlZS4AAAAAAAAMdG90YWxfc3VwcGx5AAAABA==",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    get_snapshot: this.txFromJSON<Result<KeySnapshotMetadata>>,
        take_snapshot: this.txFromJSON<Result<u64>>,
        verify_balance: this.txFromJSON<boolean>,
        get_key_snapshot: this.txFromJSON<Result<KeyHolderSnapshot>>,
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