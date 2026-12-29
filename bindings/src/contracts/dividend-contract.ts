// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: dividend-contract
// Interface SHA-256: 33bb70cf39e5ee4e3c411b69b4ab22f203deb20275110f69272013433ba1ff3d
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
 * Storage keys for the dividend distribution contract (#1073).
 *
 * Kept out of `creator-keys::DataKey` because this is a standalone contract
 * with its own storage. All entries are persistent and extended to the full
 * protocol TTL window (`creator_keys::CREATOR_TTL_LEDGERS`) on write, so
 * snapshots stay claimable for the same horizon as creator state.
 */
export type DataKey = {tag: "Admin", values: void} | {tag: "CreatorKeysContract", values: void} | {tag: "NextSnapshotId", values: void} | {tag: "LatestSnapshot", values: readonly [string]} | {tag: "Snapshot", values: readonly [u32]} | {tag: "SnapshotHolders", values: readonly [u32]} | {tag: "HolderBalance", values: readonly [u32, string]} | {tag: "Claimed", values: readonly [u32, string]} | {tag: "PaidAmount", values: readonly [u32, string]} | {tag: "TotalFunded", values: void} | {tag: "TotalClaimed", values: void};

export const DividendError = {
  /**
   * `initialize` was never called, or the snapshot id does not exist.
   */
  1: {message:"NotInitialized"},
  /**
   * `initialize` was called a second time.
   */
  2: {message:"AlreadyInitialized"},
  /**
   * The caller is not the creator owning the key (or not the snapshot's creator).
   */
  3: {message:"Unauthorized"},
  /**
   * A supplied amount was zero or negative where a positive value is required.
   */
  4: {message:"NotPositiveAmount"},
  /**
   * No snapshot with that id exists.
   */
  5: {message:"SnapshotNotFound"},
  /**
   * The holder already claimed this snapshot; each snapshot is claimable once.
   */
  6: {message:"AlreadyClaimed"},
  /**
   * The caller has nothing to claim from the snapshot (zero balance, no
   * funding, or not part of the snapshot).
   */
  7: {message:"NothingToClaim"},
  /**
   * The key has no recorded holders, so a snapshot would be empty.
   */
  8: {message:"NoKeyHolders"},
  /**
   * The key's holder registry is larger than [`MAX_SNAPSHOT_HOLDERS`].
   */
  9: {message:"HolderLimitExceeded"},
  /**
   * Arithmetic overflow while accumulating balances or amounts.
   */
  10: {message:"Overflow"}
}


/**
 * Frozen record of one distribution round (#1073).
 */
export interface DividendSnapshot {
  /**
 * The creator that took the snapshot (and may fund it).
 */
creator: string;
  /**
 * Total amount funded into this snapshot's distribution pool so far.
 */
funded_amount: i128;
  /**
 * Number of holder entries recorded in the snapshot.
 */
holder_count: u32;
  /**
 * The creator key this snapshot belongs to.
 */
key_id: string;
  /**
 * Globally unique snapshot id; also the storage key for its details.
 */
snapshot_id: u32;
  /**
 * Ledger sequence number at which holder balances were recorded.
 */
snapshot_ledger: u32;
  /**
 * Total amount claimed by holders so far.
 */
total_claimed: i128;
  /**
 * Sum of the recorded holder balances (= circulating supply at snapshot time).
 */
total_supply: u32;
}


/**
 * Emitted with [`DIVIDEND_FUNDED_EVENT`] when a creator funds a snapshot.
 */
export interface DividendFundedEvent {
  /**
 * Amount added in this call.
 */
amount: i128;
  /**
 * The snapshot's cumulative funded amount after this call.
 */
funded_amount: i128;
  /**
 * The creator key the snapshot belongs to.
 */
key_id: string;
  /**
 * Snapshot that was funded.
 */
snapshot_id: u32;
}


/**
 * Emitted with [`DIVIDEND_CLAIMED_EVENT`] when a holder claims.
 */
export interface DividendClaimedEvent {
  /**
 * Amount settled to the holder.
 */
amount: i128;
  /**
 * Holder that claimed.
 */
holder: string;
  /**
 * Snapshot that was claimed.
 */
snapshot_id: u32;
}


/**
 * Payload emitted when `DividendDistributionContract::initialize` succeeds.
 */
export interface DividendInitializedEvent {
  admin: string;
  creator_keys_contract: string;
}


/**
 * Emitted with [`DIVIDEND_SNAPSHOT_CREATED_EVENT`] when a snapshot is taken.
 */
export interface DividendSnapshotCreatedEvent {
  /**
 * The creator that took the snapshot.
 */
creator: string;
  /**
 * Number of holders recorded.
 */
holder_count: u32;
  /**
 * The creator key whose holders were snapshotted.
 */
key_id: string;
  /**
 * Id of the newly created snapshot.
 */
snapshot_id: u32;
  /**
 * Ledger at which balances were recorded.
 */
snapshot_ledger: u32;
  /**
 * Sum of snapshotted holder balances.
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
   * Construct and simulate a get_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: the contract admin.
   */
  get_admin: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * One-time setup: records the admin and the deployed `creator-keys`
   * contract whose holder registry and balances are snapshotted.
   *
   * # Errors
   *
   * - `DividendError::AlreadyInitialized`
   */
  initialize: ({admin, creator_keys_contract}: {admin: string, creator_keys_contract: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a has_claimed transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: whether `holder` has already claimed snapshot `snapshot_id`.
   */
  has_claimed: ({snapshot_id, holder}: {snapshot_id: u32, holder: string}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a get_snapshot transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: the snapshot record for `snapshot_id`.
   */
  get_snapshot: ({snapshot_id}: {snapshot_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<DividendSnapshot>>>

  /**
   * Construct and simulate a fund_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Funds the most recent snapshot of `key_id` with `amount` (#1073).
   *
   * Creator-only. Funding accumulates across calls, so a creator can top up
   * a distribution round incrementally. Entitlements are fixed by the
   * snapshot balances, so funding later never dilutes or re-prorates
   * holders. Amounts are internal-ledger accounting, consistent with the
   * rest of the protocol's dividend flows.
   *
   * Returns the snapshot's new cumulative funded amount.
   *
   * # Errors
   * - [`DividendError::NotInitialized`] if `initialize` was never called.
   * - [`DividendError::SnapshotNotFound`] if the key has no snapshot yet.
   * - [`DividendError::Unauthorized`] if the caller is not the snapshot's creator.
   * - [`DividendError::NotPositiveAmount`] if `amount <= 0`.
   * - [`DividendError::Overflow`] on accumulation overflow.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   */
  fund_dividend: ({creator, key_id, amount}: {creator: string, key_id: string, amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a claim_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Claims `holder`'s pro-rata share of snapshot `snapshot_id` (#1073).
   *
   * The share is `funded_amount * snapshot_balance / total_supply` (floor
   * division), using the balances frozen when the snapshot was taken — so
   * key purchases made after the snapshot never increase the claim. Each
   * holder can claim a snapshot exactly once; a second call reverts with
   * [`DividendError::AlreadyClaimed`].
   *
   * Returns the claimed amount.
   *
   * # Errors
   * - [`DividendError::SnapshotNotFound`] if the snapshot does not exist.
   * - [`DividendError::AlreadyClaimed`] on a second claim of the same snapshot.
   * - [`DividendError::NothingToClaim`] if the holder's snapshot balance is
   * zero or the snapshot has not been funded.
   * - [`DividendError::Overflow`] on amount overflow.
   *
   * # Authorization
   *
   * `holder` must authorize the call.
   */
  claim_dividend: ({holder, snapshot_id}: {holder: string, snapshot_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_paid_amount transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: the amount already settled to `holder` for snapshot
   * `snapshot_id` (0 when unclaimed).
   */
  get_paid_amount: ({snapshot_id, holder}: {snapshot_id: u32, holder: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_total_funded transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: total amount funded across all snapshots.
   */
  get_total_funded: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a snapshot_holders transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records holder balances for `key_id` at the current ledger and returns
   * the new snapshot id (#1073).
   *
   * Creator-only: `creator` must be the registered creator of `key_id` in
   * the `creator-keys` contract. The holder registry and every holder's
   * balance are read from `creator-keys` at call time and frozen into the
   * snapshot, so key purchases made after this call cannot change any
   * holder's entitlement in this snapshot — the flash-purchase vector the
   * snapshot mechanism exists to close.
   *
   * # Errors
   * - [`DividendError::NotInitialized`] if `initialize` was never called.
   * - [`DividendError::Unauthorized`] if the caller is not the key's creator.
   * - [`DividendError::NoKeyHolders`] if the key has no recorded holders.
   * - [`DividendError::HolderLimitExceeded`] if the holder registry exceeds
   * [`MAX_SNAPSHOT_HOLDERS`].
   * - [`DividendError::Overflow`] on balance accumulation overflow.
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   */
  snapshot_holders: ({creator, key_id}: {creator: string, key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

  /**
   * Construct and simulate a get_total_claimed transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: total amount claimed across all snapshots.
   */
  get_total_claimed: (options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_snapshot_holders transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: the holders recorded in snapshot `snapshot_id`.
   *
   * # Errors
   *
   * - `DividendError::SnapshotNotFound`
   */
  get_snapshot_holders: ({snapshot_id}: {snapshot_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Array<string>>>>

  /**
   * Construct and simulate a get_latest_snapshot_id transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: id of the most recent snapshot for `key_id` (0 when the
   * key has never been snapshotted).
   */
  get_latest_snapshot_id: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a get_unclaimed_dividend transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: the amount `wallet` can still claim from snapshot
   * `snapshot_id` (#1073).
   *
   * Returns `0` when the snapshot does not exist, the wallet holds no keys
   * in the snapshot, the snapshot is unfunded, or the wallet has already
   * claimed.
   *
   * # Errors
   *
   * - `DividendError::Overflow`
   */
  get_unclaimed_dividend: ({wallet, snapshot_id}: {wallet: string, snapshot_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<i128>>>

  /**
   * Construct and simulate a get_creator_keys_contract transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: the `creator-keys` contract this contract snapshots.
   */
  get_creator_keys_contract: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a get_snapshot_holder_balance transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Read-only view: `holder`'s balance as recorded in snapshot `snapshot_id`
   * (0 when the holder is not part of the snapshot).
   */
  get_snapshot_holder_balance: ({snapshot_id, holder}: {snapshot_id: u32, holder: string}, options?: MethodOptions) => Promise<AssembledTransaction<u32>>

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
      new ContractSpec([ "AAAAAAAAACNSZWFkLW9ubHkgdmlldzogdGhlIGNvbnRyYWN0IGFkbWluLgAAAAAJZ2V0X2FkbWluAAAAAAAAAAAAAAEAAAPoAAAAEw==",
        "AAAAAgAAAVhTdG9yYWdlIGtleXMgZm9yIHRoZSBkaXZpZGVuZCBkaXN0cmlidXRpb24gY29udHJhY3QgKCMxMDczKS4KCktlcHQgb3V0IG9mIGBjcmVhdG9yLWtleXM6OkRhdGFLZXlgIGJlY2F1c2UgdGhpcyBpcyBhIHN0YW5kYWxvbmUgY29udHJhY3QKd2l0aCBpdHMgb3duIHN0b3JhZ2UuIEFsbCBlbnRyaWVzIGFyZSBwZXJzaXN0ZW50IGFuZCBleHRlbmRlZCB0byB0aGUgZnVsbApwcm90b2NvbCBUVEwgd2luZG93IChgY3JlYXRvcl9rZXlzOjpDUkVBVE9SX1RUTF9MRURHRVJTYCkgb24gd3JpdGUsIHNvCnNuYXBzaG90cyBzdGF5IGNsYWltYWJsZSBmb3IgdGhlIHNhbWUgaG9yaXpvbiBhcyBjcmVhdG9yIHN0YXRlLgAAAAAAAAAHRGF0YUtleQAAAAALAAAAAAAAACVDb250cmFjdCBhZG1pbiBzZXQgYXQgaW5pdGlhbGl6YXRpb24uAAAAAAAABUFkbWluAAAAAAAAAAAAAHRBZGRyZXNzIG9mIHRoZSBkZXBsb3llZCBgY3JlYXRvci1rZXlzYCBjb250cmFjdCBpbnN0YW5jZSB3aG9zZSBob2xkZXIKcmVnaXN0cnkgYW5kIGJhbGFuY2VzIHRoaXMgY29udHJhY3Qgc25hcHNob3RzLgAAABNDcmVhdG9yS2V5c0NvbnRyYWN0AAAAAAAAAAA1TmV4dCBzbmFwc2hvdCBpZCB0byBpc3N1ZSAtPiBgdTMyYDsgaWRzIHN0YXJ0IGF0IGAxYC4AAAAAAAAOTmV4dFNuYXBzaG90SWQAAAAAAAEAAABJYGtleV9pZGAgLT4gaWQgb2YgdGhlIG1vc3QgcmVjZW50IHNuYXBzaG90IGZvciB0aGF0IGtleSAoZnVuZGluZyB0YXJnZXQpLgAAAAAAAA5MYXRlc3RTbmFwc2hvdAAAAAAAAQAAABMAAAABAAAALWBzbmFwc2hvdF9pZGAgLT4gW2BEaXZpZGVuZFNuYXBzaG90YF0gcmVjb3JkLgAAAAAAAAhTbmFwc2hvdAAAAAEAAAAEAAAAAQAAADtgc25hcHNob3RfaWRgIC0+IGBWZWM8QWRkcmVzcz5gIG9mIHRoZSBzbmFwc2hvdHRlZCBob2xkZXJzLgAAAAAPU25hcHNob3RIb2xkZXJzAAAAAAEAAAAEAAAAAQAAAD1gKHNuYXBzaG90X2lkLCBob2xkZXIpYCAtPiBiYWxhbmNlIHJlY29yZGVkIGF0IHNuYXBzaG90IHRpbWUuAAAAAAAADUhvbGRlckJhbGFuY2UAAAAAAAACAAAABAAAABMAAAABAAAAOmAoc25hcHNob3RfaWQsIGhvbGRlcilgIC0+IHdoZXRoZXIgdGhlIGhvbGRlciBoYXMgY2xhaW1lZC4AAAAAAAdDbGFpbWVkAAAAAAIAAAAEAAAAEwAAAAEAAABBYChzbmFwc2hvdF9pZCwgaG9sZGVyKWAgLT4gYW1vdW50IHNldHRsZWQgdG8gdGhlIGhvbGRlciBvbiBjbGFpbS4AAAAAAAAKUGFpZEFtb3VudAAAAAAAAgAAAAQAAAATAAAAAAAAADxHbG9iYWwgc3VtIG9mIGZ1bmRlZCBhbW91bnRzIGFjcm9zcyBhbGwgc25hcHNob3RzIC0+IGBpMTI4YC4AAAALVG90YWxGdW5kZWQAAAAAAAAAAD1HbG9iYWwgc3VtIG9mIGNsYWltZWQgYW1vdW50cyBhY3Jvc3MgYWxsIHNuYXBzaG90cyAtPiBgaTEyOGAuAAAAAAAADFRvdGFsQ2xhaW1lZA==",
        "AAAAAAAAAK9PbmUtdGltZSBzZXR1cDogcmVjb3JkcyB0aGUgYWRtaW4gYW5kIHRoZSBkZXBsb3llZCBgY3JlYXRvci1rZXlzYApjb250cmFjdCB3aG9zZSBob2xkZXIgcmVnaXN0cnkgYW5kIGJhbGFuY2VzIGFyZSBzbmFwc2hvdHRlZC4KCiMgRXJyb3JzCgotIGBEaXZpZGVuZEVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgAAAAAAppbml0aWFsaXplAAAAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAAFWNyZWF0b3Jfa2V5c19jb250cmFjdAAAAAAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1EaXZpZGVuZEVycm9yAAAA",
        "AAAAAAAAAExSZWFkLW9ubHkgdmlldzogd2hldGhlciBgaG9sZGVyYCBoYXMgYWxyZWFkeSBjbGFpbWVkIHNuYXBzaG90IGBzbmFwc2hvdF9pZGAuAAAAC2hhc19jbGFpbWVkAAAAAAIAAAAAAAAAC3NuYXBzaG90X2lkAAAAAAQAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAEAAAAB",
        "AAAAAAAAADZSZWFkLW9ubHkgdmlldzogdGhlIHNuYXBzaG90IHJlY29yZCBmb3IgYHNuYXBzaG90X2lkYC4AAAAAAAxnZXRfc25hcHNob3QAAAABAAAAAAAAAAtzbmFwc2hvdF9pZAAAAAAEAAAAAQAAA+kAAAfQAAAAEERpdmlkZW5kU25hcHNob3QAAAfQAAAADURpdmlkZW5kRXJyb3IAAAA=",
        "AAAAAAAAAzpGdW5kcyB0aGUgbW9zdCByZWNlbnQgc25hcHNob3Qgb2YgYGtleV9pZGAgd2l0aCBgYW1vdW50YCAoIzEwNzMpLgoKQ3JlYXRvci1vbmx5LiBGdW5kaW5nIGFjY3VtdWxhdGVzIGFjcm9zcyBjYWxscywgc28gYSBjcmVhdG9yIGNhbiB0b3AgdXAKYSBkaXN0cmlidXRpb24gcm91bmQgaW5jcmVtZW50YWxseS4gRW50aXRsZW1lbnRzIGFyZSBmaXhlZCBieSB0aGUKc25hcHNob3QgYmFsYW5jZXMsIHNvIGZ1bmRpbmcgbGF0ZXIgbmV2ZXIgZGlsdXRlcyBvciByZS1wcm9yYXRlcwpob2xkZXJzLiBBbW91bnRzIGFyZSBpbnRlcm5hbC1sZWRnZXIgYWNjb3VudGluZywgY29uc2lzdGVudCB3aXRoIHRoZQpyZXN0IG9mIHRoZSBwcm90b2NvbCdzIGRpdmlkZW5kIGZsb3dzLgoKUmV0dXJucyB0aGUgc25hcHNob3QncyBuZXcgY3VtdWxhdGl2ZSBmdW5kZWQgYW1vdW50LgoKIyBFcnJvcnMKLSBbYERpdmlkZW5kRXJyb3I6Ok5vdEluaXRpYWxpemVkYF0gaWYgYGluaXRpYWxpemVgIHdhcyBuZXZlciBjYWxsZWQuCi0gW2BEaXZpZGVuZEVycm9yOjpTbmFwc2hvdE5vdEZvdW5kYF0gaWYgdGhlIGtleSBoYXMgbm8gc25hcHNob3QgeWV0LgotIFtgRGl2aWRlbmRFcnJvcjo6VW5hdXRob3JpemVkYF0gaWYgdGhlIGNhbGxlciBpcyBub3QgdGhlIHNuYXBzaG90J3MgY3JlYXRvci4KLSBbYERpdmlkZW5kRXJyb3I6Ok5vdFBvc2l0aXZlQW1vdW50YF0gaWYgYGFtb3VudCA8PSAwYC4KLSBbYERpdmlkZW5kRXJyb3I6Ok92ZXJmbG93YF0gb24gYWNjdW11bGF0aW9uIG92ZXJmbG93LgoKIyBBdXRob3JpemF0aW9uCgpgY3JlYXRvcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuAAAAAAANZnVuZF9kaXZpZGVuZAAAAAAAAAMAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAAAsAAAfQAAAADURpdmlkZW5kRXJyb3IAAAA=",
        "AAAAAAAAAxBDbGFpbXMgYGhvbGRlcmAncyBwcm8tcmF0YSBzaGFyZSBvZiBzbmFwc2hvdCBgc25hcHNob3RfaWRgICgjMTA3MykuCgpUaGUgc2hhcmUgaXMgYGZ1bmRlZF9hbW91bnQgKiBzbmFwc2hvdF9iYWxhbmNlIC8gdG90YWxfc3VwcGx5YCAoZmxvb3IKZGl2aXNpb24pLCB1c2luZyB0aGUgYmFsYW5jZXMgZnJvemVuIHdoZW4gdGhlIHNuYXBzaG90IHdhcyB0YWtlbiDigJQgc28Ka2V5IHB1cmNoYXNlcyBtYWRlIGFmdGVyIHRoZSBzbmFwc2hvdCBuZXZlciBpbmNyZWFzZSB0aGUgY2xhaW0uIEVhY2gKaG9sZGVyIGNhbiBjbGFpbSBhIHNuYXBzaG90IGV4YWN0bHkgb25jZTsgYSBzZWNvbmQgY2FsbCByZXZlcnRzIHdpdGgKW2BEaXZpZGVuZEVycm9yOjpBbHJlYWR5Q2xhaW1lZGBdLgoKUmV0dXJucyB0aGUgY2xhaW1lZCBhbW91bnQuCgojIEVycm9ycwotIFtgRGl2aWRlbmRFcnJvcjo6U25hcHNob3ROb3RGb3VuZGBdIGlmIHRoZSBzbmFwc2hvdCBkb2VzIG5vdCBleGlzdC4KLSBbYERpdmlkZW5kRXJyb3I6OkFscmVhZHlDbGFpbWVkYF0gb24gYSBzZWNvbmQgY2xhaW0gb2YgdGhlIHNhbWUgc25hcHNob3QuCi0gW2BEaXZpZGVuZEVycm9yOjpOb3RoaW5nVG9DbGFpbWBdIGlmIHRoZSBob2xkZXIncyBzbmFwc2hvdCBiYWxhbmNlIGlzCnplcm8gb3IgdGhlIHNuYXBzaG90IGhhcyBub3QgYmVlbiBmdW5kZWQuCi0gW2BEaXZpZGVuZEVycm9yOjpPdmVyZmxvd2BdIG9uIGFtb3VudCBvdmVyZmxvdy4KCiMgQXV0aG9yaXphdGlvbgoKYGhvbGRlcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuAAAADmNsYWltX2RpdmlkZW5kAAAAAAACAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAAC3NuYXBzaG90X2lkAAAAAAQAAAABAAAD6QAAAAsAAAfQAAAADURpdmlkZW5kRXJyb3IAAAA=",
        "AAAAAAAAAGVSZWFkLW9ubHkgdmlldzogdGhlIGFtb3VudCBhbHJlYWR5IHNldHRsZWQgdG8gYGhvbGRlcmAgZm9yIHNuYXBzaG90CmBzbmFwc2hvdF9pZGAgKDAgd2hlbiB1bmNsYWltZWQpLgAAAAAAAA9nZXRfcGFpZF9hbW91bnQAAAAAAgAAAAAAAAALc25hcHNob3RfaWQAAAAABAAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAQAAAAs=",
        "AAAABAAAAAAAAAAAAAAADURpdmlkZW5kRXJyb3IAAAAAAAAKAAAAQWBpbml0aWFsaXplYCB3YXMgbmV2ZXIgY2FsbGVkLCBvciB0aGUgc25hcHNob3QgaWQgZG9lcyBub3QgZXhpc3QuAAAAAAAADk5vdEluaXRpYWxpemVkAAAAAAABAAAAJmBpbml0aWFsaXplYCB3YXMgY2FsbGVkIGEgc2Vjb25kIHRpbWUuAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAACAAAATVRoZSBjYWxsZXIgaXMgbm90IHRoZSBjcmVhdG9yIG93bmluZyB0aGUga2V5IChvciBub3QgdGhlIHNuYXBzaG90J3MgY3JlYXRvcikuAAAAAAAADFVuYXV0aG9yaXplZAAAAAMAAABKQSBzdXBwbGllZCBhbW91bnQgd2FzIHplcm8gb3IgbmVnYXRpdmUgd2hlcmUgYSBwb3NpdGl2ZSB2YWx1ZSBpcyByZXF1aXJlZC4AAAAAABFOb3RQb3NpdGl2ZUFtb3VudAAAAAAAAAQAAAAgTm8gc25hcHNob3Qgd2l0aCB0aGF0IGlkIGV4aXN0cy4AAAAQU25hcHNob3ROb3RGb3VuZAAAAAUAAABKVGhlIGhvbGRlciBhbHJlYWR5IGNsYWltZWQgdGhpcyBzbmFwc2hvdDsgZWFjaCBzbmFwc2hvdCBpcyBjbGFpbWFibGUgb25jZS4AAAAAAA5BbHJlYWR5Q2xhaW1lZAAAAAAABgAAAGpUaGUgY2FsbGVyIGhhcyBub3RoaW5nIHRvIGNsYWltIGZyb20gdGhlIHNuYXBzaG90ICh6ZXJvIGJhbGFuY2UsIG5vCmZ1bmRpbmcsIG9yIG5vdCBwYXJ0IG9mIHRoZSBzbmFwc2hvdCkuAAAAAAAOTm90aGluZ1RvQ2xhaW0AAAAAAAcAAAA+VGhlIGtleSBoYXMgbm8gcmVjb3JkZWQgaG9sZGVycywgc28gYSBzbmFwc2hvdCB3b3VsZCBiZSBlbXB0eS4AAAAAAAxOb0tleUhvbGRlcnMAAAAIAAAAQlRoZSBrZXkncyBob2xkZXIgcmVnaXN0cnkgaXMgbGFyZ2VyIHRoYW4gW2BNQVhfU05BUFNIT1RfSE9MREVSU2BdLgAAAAAAE0hvbGRlckxpbWl0RXhjZWVkZWQAAAAACQAAADtBcml0aG1ldGljIG92ZXJmbG93IHdoaWxlIGFjY3VtdWxhdGluZyBiYWxhbmNlcyBvciBhbW91bnRzLgAAAAAIT3ZlcmZsb3cAAAAK",
        "AAAAAAAAADlSZWFkLW9ubHkgdmlldzogdG90YWwgYW1vdW50IGZ1bmRlZCBhY3Jvc3MgYWxsIHNuYXBzaG90cy4AAAAAAAAQZ2V0X3RvdGFsX2Z1bmRlZAAAAAAAAAABAAAACw==",
        "AAAAAAAAA5lSZWNvcmRzIGhvbGRlciBiYWxhbmNlcyBmb3IgYGtleV9pZGAgYXQgdGhlIGN1cnJlbnQgbGVkZ2VyIGFuZCByZXR1cm5zCnRoZSBuZXcgc25hcHNob3QgaWQgKCMxMDczKS4KCkNyZWF0b3Itb25seTogYGNyZWF0b3JgIG11c3QgYmUgdGhlIHJlZ2lzdGVyZWQgY3JlYXRvciBvZiBga2V5X2lkYCBpbgp0aGUgYGNyZWF0b3Ita2V5c2AgY29udHJhY3QuIFRoZSBob2xkZXIgcmVnaXN0cnkgYW5kIGV2ZXJ5IGhvbGRlcidzCmJhbGFuY2UgYXJlIHJlYWQgZnJvbSBgY3JlYXRvci1rZXlzYCBhdCBjYWxsIHRpbWUgYW5kIGZyb3plbiBpbnRvIHRoZQpzbmFwc2hvdCwgc28ga2V5IHB1cmNoYXNlcyBtYWRlIGFmdGVyIHRoaXMgY2FsbCBjYW5ub3QgY2hhbmdlIGFueQpob2xkZXIncyBlbnRpdGxlbWVudCBpbiB0aGlzIHNuYXBzaG90IOKAlCB0aGUgZmxhc2gtcHVyY2hhc2UgdmVjdG9yIHRoZQpzbmFwc2hvdCBtZWNoYW5pc20gZXhpc3RzIHRvIGNsb3NlLgoKIyBFcnJvcnMKLSBbYERpdmlkZW5kRXJyb3I6Ok5vdEluaXRpYWxpemVkYF0gaWYgYGluaXRpYWxpemVgIHdhcyBuZXZlciBjYWxsZWQuCi0gW2BEaXZpZGVuZEVycm9yOjpVbmF1dGhvcml6ZWRgXSBpZiB0aGUgY2FsbGVyIGlzIG5vdCB0aGUga2V5J3MgY3JlYXRvci4KLSBbYERpdmlkZW5kRXJyb3I6Ok5vS2V5SG9sZGVyc2BdIGlmIHRoZSBrZXkgaGFzIG5vIHJlY29yZGVkIGhvbGRlcnMuCi0gW2BEaXZpZGVuZEVycm9yOjpIb2xkZXJMaW1pdEV4Y2VlZGVkYF0gaWYgdGhlIGhvbGRlciByZWdpc3RyeSBleGNlZWRzCltgTUFYX1NOQVBTSE9UX0hPTERFUlNgXS4KLSBbYERpdmlkZW5kRXJyb3I6Ok92ZXJmbG93YF0gb24gYmFsYW5jZSBhY2N1bXVsYXRpb24gb3ZlcmZsb3cuCgojIEF1dGhvcml6YXRpb24KCmBjcmVhdG9yYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4AAAAAAAAQc25hcHNob3RfaG9sZGVycwAAAAIAAAAAAAAAB2NyZWF0b3IAAAAAEwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+kAAAAEAAAH0AAAAA1EaXZpZGVuZEVycm9yAAAA",
        "AAAAAAAAADpSZWFkLW9ubHkgdmlldzogdG90YWwgYW1vdW50IGNsYWltZWQgYWNyb3NzIGFsbCBzbmFwc2hvdHMuAAAAAAARZ2V0X3RvdGFsX2NsYWltZWQAAAAAAAAAAAAAAQAAAAs=",
        "AAAAAQAAADBGcm96ZW4gcmVjb3JkIG9mIG9uZSBkaXN0cmlidXRpb24gcm91bmQgKCMxMDczKS4AAAAAAAAAEERpdmlkZW5kU25hcHNob3QAAAAIAAAANVRoZSBjcmVhdG9yIHRoYXQgdG9vayB0aGUgc25hcHNob3QgKGFuZCBtYXkgZnVuZCBpdCkuAAAAAAAAB2NyZWF0b3IAAAAAEwAAAEJUb3RhbCBhbW91bnQgZnVuZGVkIGludG8gdGhpcyBzbmFwc2hvdCdzIGRpc3RyaWJ1dGlvbiBwb29sIHNvIGZhci4AAAAAAA1mdW5kZWRfYW1vdW50AAAAAAAACwAAADJOdW1iZXIgb2YgaG9sZGVyIGVudHJpZXMgcmVjb3JkZWQgaW4gdGhlIHNuYXBzaG90LgAAAAAADGhvbGRlcl9jb3VudAAAAAQAAAApVGhlIGNyZWF0b3Iga2V5IHRoaXMgc25hcHNob3QgYmVsb25ncyB0by4AAAAAAAAGa2V5X2lkAAAAAAATAAAAQkdsb2JhbGx5IHVuaXF1ZSBzbmFwc2hvdCBpZDsgYWxzbyB0aGUgc3RvcmFnZSBrZXkgZm9yIGl0cyBkZXRhaWxzLgAAAAAAC3NuYXBzaG90X2lkAAAAAAQAAAA+TGVkZ2VyIHNlcXVlbmNlIG51bWJlciBhdCB3aGljaCBob2xkZXIgYmFsYW5jZXMgd2VyZSByZWNvcmRlZC4AAAAAAA9zbmFwc2hvdF9sZWRnZXIAAAAABAAAACdUb3RhbCBhbW91bnQgY2xhaW1lZCBieSBob2xkZXJzIHNvIGZhci4AAAAADXRvdGFsX2NsYWltZWQAAAAAAAALAAAATFN1bSBvZiB0aGUgcmVjb3JkZWQgaG9sZGVyIGJhbGFuY2VzICg9IGNpcmN1bGF0aW5nIHN1cHBseSBhdCBzbmFwc2hvdCB0aW1lKS4AAAAMdG90YWxfc3VwcGx5AAAABA==",
        "AAAAAAAAAG5SZWFkLW9ubHkgdmlldzogdGhlIGhvbGRlcnMgcmVjb3JkZWQgaW4gc25hcHNob3QgYHNuYXBzaG90X2lkYC4KCiMgRXJyb3JzCgotIGBEaXZpZGVuZEVycm9yOjpTbmFwc2hvdE5vdEZvdW5kYAAAAAAAFGdldF9zbmFwc2hvdF9ob2xkZXJzAAAAAQAAAAAAAAALc25hcHNob3RfaWQAAAAABAAAAAEAAAPpAAAD6gAAABMAAAfQAAAADURpdmlkZW5kRXJyb3IAAAA=",
        "AAAAAQAAAEdFbWl0dGVkIHdpdGggW2BESVZJREVORF9GVU5ERURfRVZFTlRgXSB3aGVuIGEgY3JlYXRvciBmdW5kcyBhIHNuYXBzaG90LgAAAAAAAAAAE0RpdmlkZW5kRnVuZGVkRXZlbnQAAAAABAAAABpBbW91bnQgYWRkZWQgaW4gdGhpcyBjYWxsLgAAAAAABmFtb3VudAAAAAAACwAAADhUaGUgc25hcHNob3QncyBjdW11bGF0aXZlIGZ1bmRlZCBhbW91bnQgYWZ0ZXIgdGhpcyBjYWxsLgAAAA1mdW5kZWRfYW1vdW50AAAAAAAACwAAAChUaGUgY3JlYXRvciBrZXkgdGhlIHNuYXBzaG90IGJlbG9uZ3MgdG8uAAAABmtleV9pZAAAAAAAEwAAABlTbmFwc2hvdCB0aGF0IHdhcyBmdW5kZWQuAAAAAAAAC3NuYXBzaG90X2lkAAAAAAQ=",
        "AAAAAAAAAGhSZWFkLW9ubHkgdmlldzogaWQgb2YgdGhlIG1vc3QgcmVjZW50IHNuYXBzaG90IGZvciBga2V5X2lkYCAoMCB3aGVuIHRoZQprZXkgaGFzIG5ldmVyIGJlZW4gc25hcHNob3R0ZWQpLgAAABZnZXRfbGF0ZXN0X3NuYXBzaG90X2lkAAAAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAABA==",
        "AAAAAAAAARVSZWFkLW9ubHkgdmlldzogdGhlIGFtb3VudCBgd2FsbGV0YCBjYW4gc3RpbGwgY2xhaW0gZnJvbSBzbmFwc2hvdApgc25hcHNob3RfaWRgICgjMTA3MykuCgpSZXR1cm5zIGAwYCB3aGVuIHRoZSBzbmFwc2hvdCBkb2VzIG5vdCBleGlzdCwgdGhlIHdhbGxldCBob2xkcyBubyBrZXlzCmluIHRoZSBzbmFwc2hvdCwgdGhlIHNuYXBzaG90IGlzIHVuZnVuZGVkLCBvciB0aGUgd2FsbGV0IGhhcyBhbHJlYWR5CmNsYWltZWQuCgojIEVycm9ycwoKLSBgRGl2aWRlbmRFcnJvcjo6T3ZlcmZsb3dgAAAAAAAAFmdldF91bmNsYWltZWRfZGl2aWRlbmQAAAAAAAIAAAAAAAAABndhbGxldAAAAAAAEwAAAAAAAAALc25hcHNob3RfaWQAAAAABAAAAAEAAAPpAAAACwAAB9AAAAANRGl2aWRlbmRFcnJvcgAAAA==",
        "AAAAAQAAAD1FbWl0dGVkIHdpdGggW2BESVZJREVORF9DTEFJTUVEX0VWRU5UYF0gd2hlbiBhIGhvbGRlciBjbGFpbXMuAAAAAAAAAAAAABREaXZpZGVuZENsYWltZWRFdmVudAAAAAMAAAAdQW1vdW50IHNldHRsZWQgdG8gdGhlIGhvbGRlci4AAAAAAAAGYW1vdW50AAAAAAALAAAAFEhvbGRlciB0aGF0IGNsYWltZWQuAAAABmhvbGRlcgAAAAAAEwAAABpTbmFwc2hvdCB0aGF0IHdhcyBjbGFpbWVkLgAAAAAAC3NuYXBzaG90X2lkAAAAAAQ=",
        "AAAAAAAAAERSZWFkLW9ubHkgdmlldzogdGhlIGBjcmVhdG9yLWtleXNgIGNvbnRyYWN0IHRoaXMgY29udHJhY3Qgc25hcHNob3RzLgAAABlnZXRfY3JlYXRvcl9rZXlzX2NvbnRyYWN0AAAAAAAAAAAAAAEAAAPoAAAAEw==",
        "AAAAAQAAAElQYXlsb2FkIGVtaXR0ZWQgd2hlbiBgRGl2aWRlbmREaXN0cmlidXRpb25Db250cmFjdDo6aW5pdGlhbGl6ZWAgc3VjY2VlZHMuAAAAAAAAAAAAABhEaXZpZGVuZEluaXRpYWxpemVkRXZlbnQAAAACAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAAFWNyZWF0b3Jfa2V5c19jb250cmFjdAAAAAAAABM=",
        "AAAAAAAAAHlSZWFkLW9ubHkgdmlldzogYGhvbGRlcmAncyBiYWxhbmNlIGFzIHJlY29yZGVkIGluIHNuYXBzaG90IGBzbmFwc2hvdF9pZGAKKDAgd2hlbiB0aGUgaG9sZGVyIGlzIG5vdCBwYXJ0IG9mIHRoZSBzbmFwc2hvdCkuAAAAAAAAG2dldF9zbmFwc2hvdF9ob2xkZXJfYmFsYW5jZQAAAAACAAAAAAAAAAtzbmFwc2hvdF9pZAAAAAAEAAAAAAAAAAZob2xkZXIAAAAAABMAAAABAAAABA==",
        "AAAAAQAAAEpFbWl0dGVkIHdpdGggW2BESVZJREVORF9TTkFQU0hPVF9DUkVBVEVEX0VWRU5UYF0gd2hlbiBhIHNuYXBzaG90IGlzIHRha2VuLgAAAAAAAAAAABxEaXZpZGVuZFNuYXBzaG90Q3JlYXRlZEV2ZW50AAAABgAAACNUaGUgY3JlYXRvciB0aGF0IHRvb2sgdGhlIHNuYXBzaG90LgAAAAAHY3JlYXRvcgAAAAATAAAAG051bWJlciBvZiBob2xkZXJzIHJlY29yZGVkLgAAAAAMaG9sZGVyX2NvdW50AAAABAAAAC9UaGUgY3JlYXRvciBrZXkgd2hvc2UgaG9sZGVycyB3ZXJlIHNuYXBzaG90dGVkLgAAAAAGa2V5X2lkAAAAAAATAAAAIUlkIG9mIHRoZSBuZXdseSBjcmVhdGVkIHNuYXBzaG90LgAAAAAAAAtzbmFwc2hvdF9pZAAAAAAEAAAAJ0xlZGdlciBhdCB3aGljaCBiYWxhbmNlcyB3ZXJlIHJlY29yZGVkLgAAAAAPc25hcHNob3RfbGVkZ2VyAAAAAAQAAAAjU3VtIG9mIHNuYXBzaG90dGVkIGhvbGRlciBiYWxhbmNlcy4AAAAADHRvdGFsX3N1cHBseQAAAAQ=",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    get_admin: this.txFromJSON<Option<string>>,
        initialize: this.txFromJSON<Result<void>>,
        has_claimed: this.txFromJSON<boolean>,
        get_snapshot: this.txFromJSON<Result<DividendSnapshot>>,
        fund_dividend: this.txFromJSON<Result<i128>>,
        claim_dividend: this.txFromJSON<Result<i128>>,
        get_paid_amount: this.txFromJSON<i128>,
        get_total_funded: this.txFromJSON<i128>,
        snapshot_holders: this.txFromJSON<Result<u32>>,
        get_total_claimed: this.txFromJSON<i128>,
        get_snapshot_holders: this.txFromJSON<Result<Array<string>>>,
        get_latest_snapshot_id: this.txFromJSON<u32>,
        get_unclaimed_dividend: this.txFromJSON<Result<i128>>,
        get_creator_keys_contract: this.txFromJSON<Option<string>>,
        get_snapshot_holder_balance: this.txFromJSON<u32>
  }
}