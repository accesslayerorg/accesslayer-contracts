// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: key-spotlight
// Interface SHA-256: 2ac65cc9cfc0b9282e74a7f5addee53dfa42a156aa5d84bd07750152a7f8a39a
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




export type DataKey = {tag: "Admin", values: void} | {tag: "Treasury", values: void} | {tag: "SlotLeader", values: readonly [u64]} | {tag: "SlotBids", values: readonly [u64]} | {tag: "SlotFinalised", values: readonly [u64]} | {tag: "SpotlightToken", values: void} | {tag: "EpochDurationLedgers", values: void} | {tag: "CurrentEpochId", values: readonly [string]} | {tag: "Epoch", values: readonly [string, u64]} | {tag: "EpochBids", values: readonly [string, u64]} | {tag: "CreatorEarnings", values: readonly [string]} | {tag: "SpotlightAssignment", values: readonly [string]} | {tag: "EpochAssignment", values: readonly [string, u64]};


/**
 * A single escrowed bid in a key spotlight epoch.
 */
export interface EpochBid {
  bid_amount: i128;
  bid_id: u64;
  /**
 * Ledger sequence at which the bid was recorded (tie-break key).
 */
bid_ledger: u32;
  bidder: string;
  /**
 * Cancelled bids have already been refunded and cannot win.
 */
cancelled: boolean;
  epoch_id: u64;
  key_id: string;
  /**
 * Refunded bids have already been paid back and cannot win or be refunded again.
 */
refunded: boolean;
}


/**
 * The current leading bid for a slot.
 *
 * Duplicates fields from `SpotlightBid` for efficient reads of the winner without
 * scanning the full bids list.
 */
export interface SlotLeader {
  bid_amount: i128;
  bidder: string;
  duration_days: u32;
  key_id: string;
  slot_id: u64;
}


/**
 * A single bid placed on a spotlight slot.
 */
export interface SpotlightBid {
  bid_amount: i128;
  bidder: string;
  duration_days: u32;
  key_id: string;
}

/**
 * Contract error variants.
 *
 * **IMPORTANT**: append only — never insert or reorder. Discriminants are ABI.
 */
export const ContractError = {
  /**
   * Admin address has not been set.
   */
  1: {message:"AdminNotSet"},
  /**
   * Caller is not the admin.
   */
  2: {message:"Unauthorised"},
  /**
   * bid_amount is below the minimum or not greater than the current leader.
   */
  3: {message:"BidTooLow"},
  /**
   * duration_days is zero or exceeds MAX_DURATION_DAYS.
   */
  4: {message:"InvalidDuration"},
  /**
   * start_time is in the past.
   */
  5: {message:"StartTimeInPast"},
  /**
   * Treasury address has not been set.
   */
  6: {message:"TreasuryNotSet"},
  /**
   * Arithmetic overflow.
   */
  7: {message:"Overflow"},
  /**
   * The slot has already started; no more bids accepted.
   */
  8: {message:"SlotAlreadyStarted"},
  /**
   * No spotlight is currently active.
   */
  9: {message:"NoActiveSpotlight"},
  /**
   * The spotlight escrow token has not been configured.
   */
  10: {message:"TokenNotSet"},
  /**
   * Epoch duration must be greater than zero.
   */
  11: {message:"InvalidEpochDuration"},
  /**
   * No epoch exists for this key.
   */
  12: {message:"EpochNotFound"},
  /**
   * The epoch has not reached its end ledger yet.
   */
  13: {message:"EpochNotEnded"},
  /**
   * The epoch has already been settled.
   */
  14: {message:"EpochAlreadySettled"},
  /**
   * The previous epoch is still unsettled; settle it before starting another.
   */
  15: {message:"EpochAlreadyActive"},
  /**
   * No bid with the given id exists in the epoch.
   */
  16: {message:"BidNotFound"},
  /**
   * The bid has already been cancelled or refunded.
   */
  17: {message:"BidAlreadyClosed"},
  /**
   * The epoch is closed for new bids or cancellations.
   */
  18: {message:"EpochEnded"},
  /**
   * The token transfer delivered a different amount than expected.
   */
  19: {message:"UnsupportedToken"}
}


/**
 * A ledger-based spotlight epoch for a single creator key.
 */
export interface SpotlightEpoch {
  bid_count: u32;
  /**
 * Length of this epoch in ledgers; used to compute the next epoch expiry.
 */
duration_ledgers: u32;
  /**
 * Settlement is allowed once `env.ledger().sequence() >= epoch_end_ledger`.
 */
epoch_end_ledger: u32;
  epoch_id: u64;
  key_id: string;
  settled: boolean;
  start_ledger: u32;
}


/**
 * View returned by `get_active_spotlight`.
 */
export interface ActiveSpotlightView {
  bid_amount: i128;
  duration_days: u32;
  key_id: string;
  /**
 * Seconds remaining in the active spotlight window (0 if just ended).
 */
remaining_secs: u64;
  slot_id: u64;
}


/**
 * Spotlight assignment written when an epoch settles.
 */
export interface SpotlightAssignment {
  epoch_id: u64;
  key_id: string;
  next_epoch_expiry_ledger: u32;
  winner_wallet: string;
}


/**
 * Payload for `EpochSettled`.
 *
 * Topics: `(EPOCH_SETTLED_NAME, key_id, epoch_id)`
 */
export interface EpochSettledEvent {
  epoch_id: u64;
  key_id: string;
  next_epoch_expiry_ledger: u32;
  refunded_amount: i128;
  refunded_count: u32;
  winner_wallet: string;
  winning_bid: i128;
}


/**
 * Payload for `EpochStarted`.
 *
 * Topics: `(EPOCH_STARTED_NAME, key_id, epoch_id)`
 */
export interface EpochStartedEvent {
  epoch_end_ledger: u32;
  epoch_id: u64;
  key_id: string;
  start_ledger: u32;
}


/**
 * Payload for `EpochBidPlaced`.
 *
 * Topics: `(EPOCH_BID_PLACED_NAME, key_id, epoch_id)`
 */
export interface EpochBidPlacedEvent {
  bid_amount: i128;
  bid_id: u64;
  bid_ledger: u32;
  bidder: string;
  epoch_id: u64;
  key_id: string;
}


/**
 * Stable payload for `SpotlightAwarded`.
 *
 * Topics: `(SPOTLIGHT_AWARDED_NAME, key_id, slot_id)`
 * Data:   `SpotlightAwardedEvent`
 */
export interface SpotlightAwardedEvent {
  duration_days: u32;
  key_id: string;
  slot_id: u64;
  winning_amount: i128;
}


/**
 * Payload for `EpochBidCancelled`.
 *
 * Topics: `(EPOCH_BID_CANCELLED_NAME, key_id, epoch_id)`
 */
export interface EpochBidCancelledEvent {
  bid_id: u64;
  bidder: string;
  epoch_id: u64;
  key_id: string;
  refunded_amount: i128;
}


/**
 * Payload for `SpotlightAssigned`.
 *
 * Topics: `(SPOTLIGHT_ASSIGNED_NAME, key_id, epoch_id)`
 */
export interface SpotlightAssignedEvent {
  epoch_id: u64;
  key_id: string;
  next_epoch_expiry_ledger: u32;
  winner_wallet: string;
}


/**
 * Stable payload for `SpotlightBidPlaced`.
 *
 * Topics: `(SPOTLIGHT_BID_PLACED_NAME, key_id, slot_id)`
 * Data:   `SpotlightBidPlacedEvent`
 */
export interface SpotlightBidPlacedEvent {
  bid_amount: i128;
  /**
 * Address of the bidder (creator authorising the call).
 */
bidder: string;
  key_id: string;
  /**
 * Numeric slot identifier (unix timestamp of slot start, rounded to day boundary).
 */
slot_id: u64;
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
   * Construct and simulate a get_epoch transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return a specific spotlight epoch for `key_id`, if it exists.
   */
  get_epoch: ({key_id, epoch_id}: {key_id: string, epoch_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Option<SpotlightEpoch>>>

  /**
   * Construct and simulate a set_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Set the protocol admin. First call is open; subsequent calls require
   * the existing admin to authorise.
   */
  set_admin: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a start_epoch transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Open the next spotlight epoch for `key_id`.
   *
   * Epoch ids are sequential per key. The previous epoch must be settled
   * before a new one is opened. The first epoch starts at the current ledger;
   * later epochs start where the previous epoch ended so that the next-epoch
   * expiry recorded at settlement always matches the next epoch's end ledger.
   *
   * Requires authorization from `key_id` (the creator key address, matching
   * the creator-keys convention).
   *
   * # Errors
   *
   * - `ContractError::EpochNotFound` if the previous epoch record is missing.
   * - `ContractError::EpochAlreadyActive` if the previous epoch is not settled.
   * - `ContractError::Overflow` if the epoch id or end ledger overflows.
   */
  start_epoch: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<SpotlightEpoch>>>

  /**
   * Construct and simulate a get_treasury transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the configured treasury address, or `None` if no treasury address is stored.
   */
  get_treasury: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a settle_epoch transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Settle the latest spotlight epoch for `key_id` once its end ledger is reached.
   *
   * Admin-only. Selects the highest valid bid, breaking equal-amount ties by
   * the earliest recorded bid ledger. The winning bid is credited to the
   * creator's earnings ledger and transferred to the creator key address; all
   * valid losing bids are refunded to their bidders. The spotlight assignment
   * is written with `winner_wallet`, `epoch_id`, and the next epoch expiry.
   *
   * All state writes and token transfers happen in one invocation, so any
   * failed transfer reverts the whole settlement. Returns the assignment.
   *
   * # Errors
   *
   * - `ContractError::AdminNotSet` if the contract admin is not set.
   * - `ContractError::EpochNotFound` if no current epoch exists for the key.
   * - `ContractError::EpochAlreadySettled` if the epoch is already settled.
   * - `ContractError::EpochNotEnded` if the end ledger is not reached yet.
   * - `ContractError::TokenNotSet` if the escrow token is not configured.
   * - `ContractError::NoActiveSpotlight` if there is no eligible bid.
   * - `ContractEr
   */
  settle_epoch: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<SpotlightAssignment>>>

  /**
   * Construct and simulate a set_treasury transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Set the treasury address that receives winning bid proceeds.
   *
   * # Authorization
   *
   * `admin` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::AdminNotSet` if the operation's required precondition is not satisfied.
   * - `ContractError::Unauthorised` if the caller or supplied address does not meet the required authorisation check.
   */
  set_treasury: ({admin, treasury}: {admin: string, treasury: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a finalise_slot transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Finalise a slot once its start_time has been reached.
   *
   * Marks the slot as finalised and emits `SpotlightAwarded`. This is the
   * trigger point at which the winning bid proceeds should be routed to the
   * treasury and outbid amounts returned to losing bidders. Token movement
   * itself is handled by a wrapper or the caller; this method records the
   * outcome on-chain and emits the canonical event.
   *
   * Can be called by anyone once `slot_id <= now` (permissionless finalisation).
   *
   * # Errors
   *
   * - `ContractError::NoActiveSpotlight` if no active spotlight leader is stored for the slot.
   * - `ContractError::SlotAlreadyStarted` if the slot has not started yet or bidding is no longer allowed for it.
   */
  finalise_slot: ({slot_id}: {slot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<SlotLeader>>>

  /**
   * Construct and simulate a get_epoch_bids transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return all bids for a key epoch in submission order.
   */
  get_epoch_bids: ({key_id, epoch_id}: {key_id: string, epoch_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Array<EpochBid>>>

  /**
   * Construct and simulate a get_slot_leader transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the current leading bid for `slot_id`, if any.
   */
  get_slot_leader: ({slot_id}: {slot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Option<SlotLeader>>>

  /**
   * Construct and simulate a place_epoch_bid transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Place an escrowed bid on the current epoch for `key_id`.
   *
   * The bid amount is transferred from `bidder` into this contract. Bids are
   * accepted until `env.ledger().sequence() < epoch_end_ledger`. Equal bids
   * are allowed; settlement breaks ties by the earliest bid ledger.
   *
   * Requires authorization from `bidder`.
   *
   * # Errors
   *
   * - `ContractError::BidTooLow` if the bid is below the minimum amount.
   * - `ContractError::TokenNotSet` if the escrow token is not configured.
   * - `ContractError::EpochNotFound` if no current epoch exists for the key.
   * - `ContractError::EpochAlreadySettled` if the current epoch is settled.
   * - `ContractError::EpochEnded` if the epoch end ledger is reached.
   * - `ContractError::UnsupportedToken` if the escrow transfer fails.
   * - `ContractError::Overflow` if the bid id or bid count overflows.
   */
  place_epoch_bid: ({key_id, bidder, bid_amount}: {key_id: string, bidder: string, bid_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<EpochBid>>>

  /**
   * Construct and simulate a cancel_epoch_bid transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Cancel an open epoch bid before the epoch ends and refund its escrow.
   *
   * Requires authorization from the original bidder. A cancelled bid cannot
   * win and is never refunded a second time during settlement.
   *
   * # Errors
   *
   * - `ContractError::EpochNotFound` if the epoch does not exist.
   * - `ContractError::EpochAlreadySettled` if the epoch is already settled.
   * - `ContractError::EpochEnded` if the epoch end ledger is reached.
   * - `ContractError::BidNotFound` if the bid is not in the epoch.
   * - `ContractError::BidAlreadyClosed` if the bid is cancelled or refunded.
   * - `ContractError::TokenNotSet` if the escrow token is not configured.
   * - `ContractError::UnsupportedToken` if the refund transfer fails.
   */
  cancel_epoch_bid: ({key_id, epoch_id, bid_id}: {key_id: string, epoch_id: u64, bid_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_current_epoch transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the latest spotlight epoch opened for `key_id`, if any.
   */
  get_current_epoch: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<SpotlightEpoch>>>

  /**
   * Construct and simulate a is_slot_finalised transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return `true` if the slot has been finalised.
   */
  is_slot_finalised: ({slot_id}: {slot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a get_epoch_duration transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the configured epoch length in ledgers.
   */
  get_epoch_duration: (options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a get_spotlight_bids transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return all bids placed for `slot_id` in submission order.
   */
  get_spotlight_bids: ({slot_id}: {slot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Array<SpotlightBid>>>

  /**
   * Construct and simulate a set_epoch_duration transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configure the epoch length in ledgers.
   *
   * Requires authorization from `admin`.
   *
   * # Errors
   *
   * - `ContractError::AdminNotSet` if the contract admin is not set.
   * - `ContractError::Unauthorised` if `admin` is not the stored admin.
   * - `ContractError::InvalidEpochDuration` if `duration_ledgers` is zero.
   */
  set_epoch_duration: ({admin, duration_ledgers}: {admin: string, duration_ledgers: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_spotlight_token transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the configured epoch escrow token, if any.
   */
  get_spotlight_token: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a place_spotlight_bid transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Place or raise a bid for a spotlight slot.
   *
   * - `key_id`: the creator key being promoted.
   * - `start_time`: unix timestamp for the desired slot start; floored to a
   * day boundary internally so slot ids are always day-aligned.
   * - `duration_days`: how many days of spotlight coverage (1–MAX_DURATION_DAYS).
   * - `bid_amount`: must exceed the current slot leader's bid (or MIN_BID_AMOUNT
   * if no bids yet).
   *
   * When a new bid displaces the current leader the outbid amount is recorded
   * on the previous leader's bid entry so the caller can verify it via
   * `get_spotlight_bids`. Actual token transfers are handled off-chain or by a
   * wrapper contract that reads these records; the on-chain state tracks amounts
   * and winners only.
   *
   * Emits [`events::SpotlightBidPlacedEvent`].
   *
   * # Authorization
   *
   * `creator` must authorize the call.
   *
   * # Errors
   *
   * - `ContractError::BidTooLow` if the bid is below the minimum or does not exceed the current leader.
   * - `ContractError::InvalidDuration` if the requested duration is zero or exceeds the maximum.
   * - `ContractError:
   */
  place_spotlight_bid: ({key_id, creator, start_time, duration_days, bid_amount}: {key_id: string, creator: string, start_time: u64, duration_days: u32, bid_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<SlotLeader>>>

  /**
   * Construct and simulate a set_spotlight_token transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Configure the SEP-41 token used to escrow and settle epoch bids.
   *
   * Requires authorization from `admin`.
   *
   * # Errors
   *
   * - `ContractError::AdminNotSet` if the contract admin is not set.
   * - `ContractError::Unauthorised` if `admin` is not the stored admin.
   */
  set_spotlight_token: ({admin, token}: {admin: string, token: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_active_spotlight transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the currently active spotlight winner, if any.
   *
   * An active spotlight is a finalised slot whose coverage window
   * (`slot_id` .. `slot_id + duration_days * SECS_PER_DAY`) contains `now`.
   *
   * Callers are expected to track which slots have been finalised and pass the
   * relevant `slot_id`. This design avoids unbounded on-chain iteration.
   *
   * # Errors
   *
   * - `ContractError::NoActiveSpotlight` if no active spotlight leader is stored for the slot.
   * - `ContractError::Overflow` if an arithmetic operation overflows or underflows.
   */
  get_active_spotlight: ({slot_id}: {slot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<ActiveSpotlightView>>>

  /**
   * Construct and simulate a get_creator_earnings transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the cumulative spotlight earnings credited to `key_id`.
   */
  get_creator_earnings: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<i128>>

  /**
   * Construct and simulate a get_epoch_assignment transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the spotlight assignment produced by a specific epoch, if any.
   */
  get_epoch_assignment: ({key_id, epoch_id}: {key_id: string, epoch_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Option<SpotlightAssignment>>>

  /**
   * Construct and simulate a get_spotlight_assignment transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the latest spotlight assignment for `key_id`, if any.
   */
  get_spotlight_assignment: ({key_id}: {key_id: string}, options?: MethodOptions) => Promise<AssembledTransaction<Option<SpotlightAssignment>>>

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
      new ContractSpec([ "AAAAAAAAAD1SZXR1cm4gYSBzcGVjaWZpYyBzcG90bGlnaHQgZXBvY2ggZm9yIGBrZXlfaWRgLCBpZiBpdCBleGlzdHMuAAAAAAAACWdldF9lcG9jaAAAAAAAAAIAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAIZXBvY2hfaWQAAAAGAAAAAQAAA+gAAAfQAAAADlNwb3RsaWdodEVwb2NoAAA=",
        "AAAAAAAAAGVTZXQgdGhlIHByb3RvY29sIGFkbWluLiBGaXJzdCBjYWxsIGlzIG9wZW47IHN1YnNlcXVlbnQgY2FsbHMgcmVxdWlyZQp0aGUgZXhpc3RpbmcgYWRtaW4gdG8gYXV0aG9yaXNlLgAAAAAAAAlzZXRfYWRtaW4AAAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAA",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAADQAAAAAAAAAPUHJvdG9jb2wgYWRtaW4uAAAAAAVBZG1pbgAAAAAAAAAAAAAaUHJvdG9jb2wgdHJlYXN1cnkgYWRkcmVzcy4AAAAAAAhUcmVhc3VyeQAAAAEAAAA3TGVhZGluZyBiaWQgZm9yIGEgc2xvdDogYERhdGFLZXk6OlNsb3RMZWFkZXIoc2xvdF9pZClgLgAAAAAKU2xvdExlYWRlcgAAAAAAAQAAAAYAAAABAAAAMkFsbCBiaWRzIGZvciBhIHNsb3Q6IGBEYXRhS2V5OjpTbG90QmlkcyhzbG90X2lkKWAuAAAAAAAIU2xvdEJpZHMAAAABAAAABgAAAAEAAABFV2hldGhlciBhIHNsb3QgaGFzIGJlZW4gZmluYWxpc2VkOiBgRGF0YUtleTo6U2xvdEZpbmFsaXNlZChzbG90X2lkKWAuAAAAAAAADVNsb3RGaW5hbGlzZWQAAAAAAAABAAAABgAAAAAAAAAnU0VQLTQxIHRva2VuIHVzZWQgdG8gZXNjcm93IGVwb2NoIGJpZHMuAAAAAA5TcG90bGlnaHRUb2tlbgAAAAAAAAAAAC1Db25maWd1cmVkIHNwb3RsaWdodCBlcG9jaCBsZW5ndGggaW4gbGVkZ2Vycy4AAAAAAAAURXBvY2hEdXJhdGlvbkxlZGdlcnMAAAABAAAARExhdGVzdCBlcG9jaCBpZCBvcGVuZWQgZm9yIGEga2V5OiBgRGF0YUtleTo6Q3VycmVudEVwb2NoSWQoa2V5X2lkKWAuAAAADkN1cnJlbnRFcG9jaElkAAAAAAABAAAAEwAAAAEAAAAzRXBvY2ggbWV0YWRhdGE6IGBEYXRhS2V5OjpFcG9jaChrZXlfaWQsIGVwb2NoX2lkKWAuAAAAAAVFcG9jaAAAAAAAAAIAAAATAAAABgAAAAEAAABBQWxsIGJpZHMgZm9yIGEga2V5IGVwb2NoOiBgRGF0YUtleTo6RXBvY2hCaWRzKGtleV9pZCwgZXBvY2hfaWQpYC4AAAAAAAAJRXBvY2hCaWRzAAAAAAAAAgAAABMAAAAGAAAAAQAAAFxDdW11bGF0aXZlIHNwb3RsaWdodCBlYXJuaW5ncyBjcmVkaXRlZCB0byBhIGNyZWF0b3Iga2V5OiBgRGF0YUtleTo6Q3JlYXRvckVhcm5pbmdzKGtleV9pZClgLgAAAA9DcmVhdG9yRWFybmluZ3MAAAAAAQAAABMAAAABAAAATkxhdGVzdCBzcG90bGlnaHQgYXNzaWdubWVudCBmb3IgYSBrZXk6IGBEYXRhS2V5OjpTcG90bGlnaHRBc3NpZ25tZW50KGtleV9pZClgLgAAAAAAE1Nwb3RsaWdodEFzc2lnbm1lbnQAAAAAAQAAABMAAAABAAAAYFNwb3RsaWdodCBhc3NpZ25tZW50IHByb2R1Y2VkIGJ5IGEgc3BlY2lmaWMgZXBvY2g6IGBEYXRhS2V5OjpFcG9jaEFzc2lnbm1lbnQoa2V5X2lkLCBlcG9jaF9pZClgLgAAAA9FcG9jaEFzc2lnbm1lbnQAAAAAAgAAABMAAAAG",
        "AAAAAQAAAC9BIHNpbmdsZSBlc2Nyb3dlZCBiaWQgaW4gYSBrZXkgc3BvdGxpZ2h0IGVwb2NoLgAAAAAAAAAACEVwb2NoQmlkAAAACAAAAAAAAAAKYmlkX2Ftb3VudAAAAAAACwAAAAAAAAAGYmlkX2lkAAAAAAAGAAAAPkxlZGdlciBzZXF1ZW5jZSBhdCB3aGljaCB0aGUgYmlkIHdhcyByZWNvcmRlZCAodGllLWJyZWFrIGtleSkuAAAAAAAKYmlkX2xlZGdlcgAAAAAABAAAAAAAAAAGYmlkZGVyAAAAAAATAAAAOUNhbmNlbGxlZCBiaWRzIGhhdmUgYWxyZWFkeSBiZWVuIHJlZnVuZGVkIGFuZCBjYW5ub3Qgd2luLgAAAAAAAAljYW5jZWxsZWQAAAAAAAABAAAAAAAAAAhlcG9jaF9pZAAAAAYAAAAAAAAABmtleV9pZAAAAAAAEwAAAE5SZWZ1bmRlZCBiaWRzIGhhdmUgYWxyZWFkeSBiZWVuIHBhaWQgYmFjayBhbmQgY2Fubm90IHdpbiBvciBiZSByZWZ1bmRlZCBhZ2Fpbi4AAAAAAAhyZWZ1bmRlZAAAAAE=",
        "AAAAAAAAAptPcGVuIHRoZSBuZXh0IHNwb3RsaWdodCBlcG9jaCBmb3IgYGtleV9pZGAuCgpFcG9jaCBpZHMgYXJlIHNlcXVlbnRpYWwgcGVyIGtleS4gVGhlIHByZXZpb3VzIGVwb2NoIG11c3QgYmUgc2V0dGxlZApiZWZvcmUgYSBuZXcgb25lIGlzIG9wZW5lZC4gVGhlIGZpcnN0IGVwb2NoIHN0YXJ0cyBhdCB0aGUgY3VycmVudCBsZWRnZXI7CmxhdGVyIGVwb2NocyBzdGFydCB3aGVyZSB0aGUgcHJldmlvdXMgZXBvY2ggZW5kZWQgc28gdGhhdCB0aGUgbmV4dC1lcG9jaApleHBpcnkgcmVjb3JkZWQgYXQgc2V0dGxlbWVudCBhbHdheXMgbWF0Y2hlcyB0aGUgbmV4dCBlcG9jaCdzIGVuZCBsZWRnZXIuCgpSZXF1aXJlcyBhdXRob3JpemF0aW9uIGZyb20gYGtleV9pZGAgKHRoZSBjcmVhdG9yIGtleSBhZGRyZXNzLCBtYXRjaGluZwp0aGUgY3JlYXRvci1rZXlzIGNvbnZlbnRpb24pLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkVwb2NoTm90Rm91bmRgIGlmIHRoZSBwcmV2aW91cyBlcG9jaCByZWNvcmQgaXMgbWlzc2luZy4KLSBgQ29udHJhY3RFcnJvcjo6RXBvY2hBbHJlYWR5QWN0aXZlYCBpZiB0aGUgcHJldmlvdXMgZXBvY2ggaXMgbm90IHNldHRsZWQuCi0gYENvbnRyYWN0RXJyb3I6Ok92ZXJmbG93YCBpZiB0aGUgZXBvY2ggaWQgb3IgZW5kIGxlZGdlciBvdmVyZmxvd3MuAAAAAAtzdGFydF9lcG9jaAAAAAABAAAAAAAAAAZrZXlfaWQAAAAAABMAAAABAAAD6QAAB9AAAAAOU3BvdGxpZ2h0RXBvY2gAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAFRSZXR1cm5zIHRoZSBjb25maWd1cmVkIHRyZWFzdXJ5IGFkZHJlc3MsIG9yIGBOb25lYCBpZiBubyB0cmVhc3VyeSBhZGRyZXNzIGlzIHN0b3JlZC4AAAAMZ2V0X3RyZWFzdXJ5AAAAAAAAAAEAAAPoAAAAEw==",
        "AAAAAAAABABTZXR0bGUgdGhlIGxhdGVzdCBzcG90bGlnaHQgZXBvY2ggZm9yIGBrZXlfaWRgIG9uY2UgaXRzIGVuZCBsZWRnZXIgaXMgcmVhY2hlZC4KCkFkbWluLW9ubHkuIFNlbGVjdHMgdGhlIGhpZ2hlc3QgdmFsaWQgYmlkLCBicmVha2luZyBlcXVhbC1hbW91bnQgdGllcyBieQp0aGUgZWFybGllc3QgcmVjb3JkZWQgYmlkIGxlZGdlci4gVGhlIHdpbm5pbmcgYmlkIGlzIGNyZWRpdGVkIHRvIHRoZQpjcmVhdG9yJ3MgZWFybmluZ3MgbGVkZ2VyIGFuZCB0cmFuc2ZlcnJlZCB0byB0aGUgY3JlYXRvciBrZXkgYWRkcmVzczsgYWxsCnZhbGlkIGxvc2luZyBiaWRzIGFyZSByZWZ1bmRlZCB0byB0aGVpciBiaWRkZXJzLiBUaGUgc3BvdGxpZ2h0IGFzc2lnbm1lbnQKaXMgd3JpdHRlbiB3aXRoIGB3aW5uZXJfd2FsbGV0YCwgYGVwb2NoX2lkYCwgYW5kIHRoZSBuZXh0IGVwb2NoIGV4cGlyeS4KCkFsbCBzdGF0ZSB3cml0ZXMgYW5kIHRva2VuIHRyYW5zZmVycyBoYXBwZW4gaW4gb25lIGludm9jYXRpb24sIHNvIGFueQpmYWlsZWQgdHJhbnNmZXIgcmV2ZXJ0cyB0aGUgd2hvbGUgc2V0dGxlbWVudC4gUmV0dXJucyB0aGUgYXNzaWdubWVudC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpBZG1pbk5vdFNldGAgaWYgdGhlIGNvbnRyYWN0IGFkbWluIGlzIG5vdCBzZXQuCi0gYENvbnRyYWN0RXJyb3I6OkVwb2NoTm90Rm91bmRgIGlmIG5vIGN1cnJlbnQgZXBvY2ggZXhpc3RzIGZvciB0aGUga2V5LgotIGBDb250cmFjdEVycm9yOjpFcG9jaEFscmVhZHlTZXR0bGVkYCBpZiB0aGUgZXBvY2ggaXMgYWxyZWFkeSBzZXR0bGVkLgotIGBDb250cmFjdEVycm9yOjpFcG9jaE5vdEVuZGVkYCBpZiB0aGUgZW5kIGxlZGdlciBpcyBub3QgcmVhY2hlZCB5ZXQuCi0gYENvbnRyYWN0RXJyb3I6OlRva2VuTm90U2V0YCBpZiB0aGUgZXNjcm93IHRva2VuIGlzIG5vdCBjb25maWd1cmVkLgotIGBDb250cmFjdEVycm9yOjpOb0FjdGl2ZVNwb3RsaWdodGAgaWYgdGhlcmUgaXMgbm8gZWxpZ2libGUgYmlkLgotIGBDb250cmFjdEVyAAAADHNldHRsZV9lcG9jaAAAAAEAAAAAAAAABmtleV9pZAAAAAAAEwAAAAEAAAPpAAAH0AAAABNTcG90bGlnaHRBc3NpZ25tZW50AAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAUZTZXQgdGhlIHRyZWFzdXJ5IGFkZHJlc3MgdGhhdCByZWNlaXZlcyB3aW5uaW5nIGJpZCBwcm9jZWVkcy4KCiMgQXV0aG9yaXphdGlvbgoKYGFkbWluYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpBZG1pbk5vdFNldGAgaWYgdGhlIG9wZXJhdGlvbidzIHJlcXVpcmVkIHByZWNvbmRpdGlvbiBpcyBub3Qgc2F0aXNmaWVkLgotIGBDb250cmFjdEVycm9yOjpVbmF1dGhvcmlzZWRgIGlmIHRoZSBjYWxsZXIgb3Igc3VwcGxpZWQgYWRkcmVzcyBkb2VzIG5vdCBtZWV0IHRoZSByZXF1aXJlZCBhdXRob3Jpc2F0aW9uIGNoZWNrLgAAAAAADHNldF90cmVhc3VyeQAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAIdHJlYXN1cnkAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAQAAAJFUaGUgY3VycmVudCBsZWFkaW5nIGJpZCBmb3IgYSBzbG90LgoKRHVwbGljYXRlcyBmaWVsZHMgZnJvbSBgU3BvdGxpZ2h0QmlkYCBmb3IgZWZmaWNpZW50IHJlYWRzIG9mIHRoZSB3aW5uZXIgd2l0aG91dApzY2FubmluZyB0aGUgZnVsbCBiaWRzIGxpc3QuAAAAAAAAAAAAAApTbG90TGVhZGVyAAAAAAAFAAAAAAAAAApiaWRfYW1vdW50AAAAAAALAAAAAAAAAAZiaWRkZXIAAAAAABMAAAAAAAAADWR1cmF0aW9uX2RheXMAAAAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAB3Nsb3RfaWQAAAAABg==",
        "AAAAAAAAAqNGaW5hbGlzZSBhIHNsb3Qgb25jZSBpdHMgc3RhcnRfdGltZSBoYXMgYmVlbiByZWFjaGVkLgoKTWFya3MgdGhlIHNsb3QgYXMgZmluYWxpc2VkIGFuZCBlbWl0cyBgU3BvdGxpZ2h0QXdhcmRlZGAuIFRoaXMgaXMgdGhlCnRyaWdnZXIgcG9pbnQgYXQgd2hpY2ggdGhlIHdpbm5pbmcgYmlkIHByb2NlZWRzIHNob3VsZCBiZSByb3V0ZWQgdG8gdGhlCnRyZWFzdXJ5IGFuZCBvdXRiaWQgYW1vdW50cyByZXR1cm5lZCB0byBsb3NpbmcgYmlkZGVycy4gVG9rZW4gbW92ZW1lbnQKaXRzZWxmIGlzIGhhbmRsZWQgYnkgYSB3cmFwcGVyIG9yIHRoZSBjYWxsZXI7IHRoaXMgbWV0aG9kIHJlY29yZHMgdGhlCm91dGNvbWUgb24tY2hhaW4gYW5kIGVtaXRzIHRoZSBjYW5vbmljYWwgZXZlbnQuCgpDYW4gYmUgY2FsbGVkIGJ5IGFueW9uZSBvbmNlIGBzbG90X2lkIDw9IG5vd2AgKHBlcm1pc3Npb25sZXNzIGZpbmFsaXNhdGlvbikuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6Tm9BY3RpdmVTcG90bGlnaHRgIGlmIG5vIGFjdGl2ZSBzcG90bGlnaHQgbGVhZGVyIGlzIHN0b3JlZCBmb3IgdGhlIHNsb3QuCi0gYENvbnRyYWN0RXJyb3I6OlNsb3RBbHJlYWR5U3RhcnRlZGAgaWYgdGhlIHNsb3QgaGFzIG5vdCBzdGFydGVkIHlldCBvciBiaWRkaW5nIGlzIG5vIGxvbmdlciBhbGxvd2VkIGZvciBpdC4AAAAADWZpbmFsaXNlX3Nsb3QAAAAAAAABAAAAAAAAAAdzbG90X2lkAAAAAAYAAAABAAAD6QAAB9AAAAAKU2xvdExlYWRlcgAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAAAAADRSZXR1cm4gYWxsIGJpZHMgZm9yIGEga2V5IGVwb2NoIGluIHN1Ym1pc3Npb24gb3JkZXIuAAAADmdldF9lcG9jaF9iaWRzAAAAAAACAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAACGVwb2NoX2lkAAAABgAAAAEAAAPqAAAH0AAAAAhFcG9jaEJpZA==",
        "AAAAAQAAAChBIHNpbmdsZSBiaWQgcGxhY2VkIG9uIGEgc3BvdGxpZ2h0IHNsb3QuAAAAAAAAAAxTcG90bGlnaHRCaWQAAAAEAAAAAAAAAApiaWRfYW1vdW50AAAAAAALAAAAAAAAAAZiaWRkZXIAAAAAABMAAAAAAAAADWR1cmF0aW9uX2RheXMAAAAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABM=",
        "AAAAAAAAADVSZXR1cm4gdGhlIGN1cnJlbnQgbGVhZGluZyBiaWQgZm9yIGBzbG90X2lkYCwgaWYgYW55LgAAAAAAAA9nZXRfc2xvdF9sZWFkZXIAAAAAAQAAAAAAAAAHc2xvdF9pZAAAAAAGAAAAAQAAA+gAAAfQAAAAClNsb3RMZWFkZXIAAA==",
        "AAAAAAAAAx5QbGFjZSBhbiBlc2Nyb3dlZCBiaWQgb24gdGhlIGN1cnJlbnQgZXBvY2ggZm9yIGBrZXlfaWRgLgoKVGhlIGJpZCBhbW91bnQgaXMgdHJhbnNmZXJyZWQgZnJvbSBgYmlkZGVyYCBpbnRvIHRoaXMgY29udHJhY3QuIEJpZHMgYXJlCmFjY2VwdGVkIHVudGlsIGBlbnYubGVkZ2VyKCkuc2VxdWVuY2UoKSA8IGVwb2NoX2VuZF9sZWRnZXJgLiBFcXVhbCBiaWRzCmFyZSBhbGxvd2VkOyBzZXR0bGVtZW50IGJyZWFrcyB0aWVzIGJ5IHRoZSBlYXJsaWVzdCBiaWQgbGVkZ2VyLgoKUmVxdWlyZXMgYXV0aG9yaXphdGlvbiBmcm9tIGBiaWRkZXJgLgoKIyBFcnJvcnMKCi0gYENvbnRyYWN0RXJyb3I6OkJpZFRvb0xvd2AgaWYgdGhlIGJpZCBpcyBiZWxvdyB0aGUgbWluaW11bSBhbW91bnQuCi0gYENvbnRyYWN0RXJyb3I6OlRva2VuTm90U2V0YCBpZiB0aGUgZXNjcm93IHRva2VuIGlzIG5vdCBjb25maWd1cmVkLgotIGBDb250cmFjdEVycm9yOjpFcG9jaE5vdEZvdW5kYCBpZiBubyBjdXJyZW50IGVwb2NoIGV4aXN0cyBmb3IgdGhlIGtleS4KLSBgQ29udHJhY3RFcnJvcjo6RXBvY2hBbHJlYWR5U2V0dGxlZGAgaWYgdGhlIGN1cnJlbnQgZXBvY2ggaXMgc2V0dGxlZC4KLSBgQ29udHJhY3RFcnJvcjo6RXBvY2hFbmRlZGAgaWYgdGhlIGVwb2NoIGVuZCBsZWRnZXIgaXMgcmVhY2hlZC4KLSBgQ29udHJhY3RFcnJvcjo6VW5zdXBwb3J0ZWRUb2tlbmAgaWYgdGhlIGVzY3JvdyB0cmFuc2ZlciBmYWlscy4KLSBgQ29udHJhY3RFcnJvcjo6T3ZlcmZsb3dgIGlmIHRoZSBiaWQgaWQgb3IgYmlkIGNvdW50IG92ZXJmbG93cy4AAAAAAA9wbGFjZV9lcG9jaF9iaWQAAAAAAwAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAZiaWRkZXIAAAAAABMAAAAAAAAACmJpZF9hbW91bnQAAAAAAAsAAAABAAAD6QAAB9AAAAAIRXBvY2hCaWQAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAABAAAAGhDb250cmFjdCBlcnJvciB2YXJpYW50cy4KCioqSU1QT1JUQU5UKio6IGFwcGVuZCBvbmx5IOKAlCBuZXZlciBpbnNlcnQgb3IgcmVvcmRlci4gRGlzY3JpbWluYW50cyBhcmUgQUJJLgAAAAAAAAANQ29udHJhY3RFcnJvcgAAAAAAABMAAAAfQWRtaW4gYWRkcmVzcyBoYXMgbm90IGJlZW4gc2V0LgAAAAALQWRtaW5Ob3RTZXQAAAAAAQAAABhDYWxsZXIgaXMgbm90IHRoZSBhZG1pbi4AAAAMVW5hdXRob3Jpc2VkAAAAAgAAAEdiaWRfYW1vdW50IGlzIGJlbG93IHRoZSBtaW5pbXVtIG9yIG5vdCBncmVhdGVyIHRoYW4gdGhlIGN1cnJlbnQgbGVhZGVyLgAAAAAJQmlkVG9vTG93AAAAAAAAAwAAADNkdXJhdGlvbl9kYXlzIGlzIHplcm8gb3IgZXhjZWVkcyBNQVhfRFVSQVRJT05fREFZUy4AAAAAD0ludmFsaWREdXJhdGlvbgAAAAAEAAAAGnN0YXJ0X3RpbWUgaXMgaW4gdGhlIHBhc3QuAAAAAAAPU3RhcnRUaW1lSW5QYXN0AAAAAAUAAAAiVHJlYXN1cnkgYWRkcmVzcyBoYXMgbm90IGJlZW4gc2V0LgAAAAAADlRyZWFzdXJ5Tm90U2V0AAAAAAAGAAAAFEFyaXRobWV0aWMgb3ZlcmZsb3cuAAAACE92ZXJmbG93AAAABwAAADRUaGUgc2xvdCBoYXMgYWxyZWFkeSBzdGFydGVkOyBubyBtb3JlIGJpZHMgYWNjZXB0ZWQuAAAAElNsb3RBbHJlYWR5U3RhcnRlZAAAAAAACAAAACFObyBzcG90bGlnaHQgaXMgY3VycmVudGx5IGFjdGl2ZS4AAAAAAAARTm9BY3RpdmVTcG90bGlnaHQAAAAAAAAJAAAAM1RoZSBzcG90bGlnaHQgZXNjcm93IHRva2VuIGhhcyBub3QgYmVlbiBjb25maWd1cmVkLgAAAAALVG9rZW5Ob3RTZXQAAAAACgAAAClFcG9jaCBkdXJhdGlvbiBtdXN0IGJlIGdyZWF0ZXIgdGhhbiB6ZXJvLgAAAAAAABRJbnZhbGlkRXBvY2hEdXJhdGlvbgAAAAsAAAAdTm8gZXBvY2ggZXhpc3RzIGZvciB0aGlzIGtleS4AAAAAAAANRXBvY2hOb3RGb3VuZAAAAAAAAAwAAAAtVGhlIGVwb2NoIGhhcyBub3QgcmVhY2hlZCBpdHMgZW5kIGxlZGdlciB5ZXQuAAAAAAAADUVwb2NoTm90RW5kZWQAAAAAAAANAAAAI1RoZSBlcG9jaCBoYXMgYWxyZWFkeSBiZWVuIHNldHRsZWQuAAAAABNFcG9jaEFscmVhZHlTZXR0bGVkAAAAAA4AAABJVGhlIHByZXZpb3VzIGVwb2NoIGlzIHN0aWxsIHVuc2V0dGxlZDsgc2V0dGxlIGl0IGJlZm9yZSBzdGFydGluZyBhbm90aGVyLgAAAAAAABJFcG9jaEFscmVhZHlBY3RpdmUAAAAAAA8AAAAtTm8gYmlkIHdpdGggdGhlIGdpdmVuIGlkIGV4aXN0cyBpbiB0aGUgZXBvY2guAAAAAAAAC0JpZE5vdEZvdW5kAAAAABAAAAAvVGhlIGJpZCBoYXMgYWxyZWFkeSBiZWVuIGNhbmNlbGxlZCBvciByZWZ1bmRlZC4AAAAAEEJpZEFscmVhZHlDbG9zZWQAAAARAAAAMlRoZSBlcG9jaCBpcyBjbG9zZWQgZm9yIG5ldyBiaWRzIG9yIGNhbmNlbGxhdGlvbnMuAAAAAAAKRXBvY2hFbmRlZAAAAAAAEgAAAD5UaGUgdG9rZW4gdHJhbnNmZXIgZGVsaXZlcmVkIGEgZGlmZmVyZW50IGFtb3VudCB0aGFuIGV4cGVjdGVkLgAAAAAAEFVuc3VwcG9ydGVkVG9rZW4AAAAT",
        "AAAAAAAAAqxDYW5jZWwgYW4gb3BlbiBlcG9jaCBiaWQgYmVmb3JlIHRoZSBlcG9jaCBlbmRzIGFuZCByZWZ1bmQgaXRzIGVzY3Jvdy4KClJlcXVpcmVzIGF1dGhvcml6YXRpb24gZnJvbSB0aGUgb3JpZ2luYWwgYmlkZGVyLiBBIGNhbmNlbGxlZCBiaWQgY2Fubm90CndpbiBhbmQgaXMgbmV2ZXIgcmVmdW5kZWQgYSBzZWNvbmQgdGltZSBkdXJpbmcgc2V0dGxlbWVudC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpFcG9jaE5vdEZvdW5kYCBpZiB0aGUgZXBvY2ggZG9lcyBub3QgZXhpc3QuCi0gYENvbnRyYWN0RXJyb3I6OkVwb2NoQWxyZWFkeVNldHRsZWRgIGlmIHRoZSBlcG9jaCBpcyBhbHJlYWR5IHNldHRsZWQuCi0gYENvbnRyYWN0RXJyb3I6OkVwb2NoRW5kZWRgIGlmIHRoZSBlcG9jaCBlbmQgbGVkZ2VyIGlzIHJlYWNoZWQuCi0gYENvbnRyYWN0RXJyb3I6OkJpZE5vdEZvdW5kYCBpZiB0aGUgYmlkIGlzIG5vdCBpbiB0aGUgZXBvY2guCi0gYENvbnRyYWN0RXJyb3I6OkJpZEFscmVhZHlDbG9zZWRgIGlmIHRoZSBiaWQgaXMgY2FuY2VsbGVkIG9yIHJlZnVuZGVkLgotIGBDb250cmFjdEVycm9yOjpUb2tlbk5vdFNldGAgaWYgdGhlIGVzY3JvdyB0b2tlbiBpcyBub3QgY29uZmlndXJlZC4KLSBgQ29udHJhY3RFcnJvcjo6VW5zdXBwb3J0ZWRUb2tlbmAgaWYgdGhlIHJlZnVuZCB0cmFuc2ZlciBmYWlscy4AAAAQY2FuY2VsX2Vwb2NoX2JpZAAAAAMAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAIZXBvY2hfaWQAAAAGAAAAAAAAAAZiaWRfaWQAAAAAAAYAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAQAAADhBIGxlZGdlci1iYXNlZCBzcG90bGlnaHQgZXBvY2ggZm9yIGEgc2luZ2xlIGNyZWF0b3Iga2V5LgAAAAAAAAAOU3BvdGxpZ2h0RXBvY2gAAAAAAAcAAAAAAAAACWJpZF9jb3VudAAAAAAAAAQAAABHTGVuZ3RoIG9mIHRoaXMgZXBvY2ggaW4gbGVkZ2VyczsgdXNlZCB0byBjb21wdXRlIHRoZSBuZXh0IGVwb2NoIGV4cGlyeS4AAAAAEGR1cmF0aW9uX2xlZGdlcnMAAAAEAAAASVNldHRsZW1lbnQgaXMgYWxsb3dlZCBvbmNlIGBlbnYubGVkZ2VyKCkuc2VxdWVuY2UoKSA+PSBlcG9jaF9lbmRfbGVkZ2VyYC4AAAAAAAAQZXBvY2hfZW5kX2xlZGdlcgAAAAQAAAAAAAAACGVwb2NoX2lkAAAABgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAdzZXR0bGVkAAAAAAEAAAAAAAAADHN0YXJ0X2xlZGdlcgAAAAQ=",
        "AAAAAAAAAD5SZXR1cm4gdGhlIGxhdGVzdCBzcG90bGlnaHQgZXBvY2ggb3BlbmVkIGZvciBga2V5X2lkYCwgaWYgYW55LgAAAAAAEWdldF9jdXJyZW50X2Vwb2NoAAAAAAAAAQAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+gAAAfQAAAADlNwb3RsaWdodEVwb2NoAAA=",
        "AAAAAAAAAC1SZXR1cm4gYHRydWVgIGlmIHRoZSBzbG90IGhhcyBiZWVuIGZpbmFsaXNlZC4AAAAAAAARaXNfc2xvdF9maW5hbGlzZWQAAAAAAAABAAAAAAAAAAdzbG90X2lkAAAAAAYAAAABAAAAAQ==",
        "AAAAAAAAAC5SZXR1cm4gdGhlIGNvbmZpZ3VyZWQgZXBvY2ggbGVuZ3RoIGluIGxlZGdlcnMuAAAAAAASZ2V0X2Vwb2NoX2R1cmF0aW9uAAAAAAAAAAAAAQAAAAQ=",
        "AAAAAAAAADlSZXR1cm4gYWxsIGJpZHMgcGxhY2VkIGZvciBgc2xvdF9pZGAgaW4gc3VibWlzc2lvbiBvcmRlci4AAAAAAAASZ2V0X3Nwb3RsaWdodF9iaWRzAAAAAAABAAAAAAAAAAdzbG90X2lkAAAAAAYAAAABAAAD6gAAB9AAAAAMU3BvdGxpZ2h0Qmlk",
        "AAAAAAAAASNDb25maWd1cmUgdGhlIGVwb2NoIGxlbmd0aCBpbiBsZWRnZXJzLgoKUmVxdWlyZXMgYXV0aG9yaXphdGlvbiBmcm9tIGBhZG1pbmAuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6QWRtaW5Ob3RTZXRgIGlmIHRoZSBjb250cmFjdCBhZG1pbiBpcyBub3Qgc2V0LgotIGBDb250cmFjdEVycm9yOjpVbmF1dGhvcmlzZWRgIGlmIGBhZG1pbmAgaXMgbm90IHRoZSBzdG9yZWQgYWRtaW4uCi0gYENvbnRyYWN0RXJyb3I6OkludmFsaWRFcG9jaER1cmF0aW9uYCBpZiBgZHVyYXRpb25fbGVkZ2Vyc2AgaXMgemVyby4AAAAAEnNldF9lcG9jaF9kdXJhdGlvbgAAAAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAABBkdXJhdGlvbl9sZWRnZXJzAAAABAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAADFSZXR1cm4gdGhlIGNvbmZpZ3VyZWQgZXBvY2ggZXNjcm93IHRva2VuLCBpZiBhbnkuAAAAAAAAE2dldF9zcG90bGlnaHRfdG9rZW4AAAAAAAAAAAEAAAPoAAAAEw==",
        "AAAAAAAABABQbGFjZSBvciByYWlzZSBhIGJpZCBmb3IgYSBzcG90bGlnaHQgc2xvdC4KCi0gYGtleV9pZGA6IHRoZSBjcmVhdG9yIGtleSBiZWluZyBwcm9tb3RlZC4KLSBgc3RhcnRfdGltZWA6IHVuaXggdGltZXN0YW1wIGZvciB0aGUgZGVzaXJlZCBzbG90IHN0YXJ0OyBmbG9vcmVkIHRvIGEKZGF5IGJvdW5kYXJ5IGludGVybmFsbHkgc28gc2xvdCBpZHMgYXJlIGFsd2F5cyBkYXktYWxpZ25lZC4KLSBgZHVyYXRpb25fZGF5c2A6IGhvdyBtYW55IGRheXMgb2Ygc3BvdGxpZ2h0IGNvdmVyYWdlICgx4oCTTUFYX0RVUkFUSU9OX0RBWVMpLgotIGBiaWRfYW1vdW50YDogbXVzdCBleGNlZWQgdGhlIGN1cnJlbnQgc2xvdCBsZWFkZXIncyBiaWQgKG9yIE1JTl9CSURfQU1PVU5UCmlmIG5vIGJpZHMgeWV0KS4KCldoZW4gYSBuZXcgYmlkIGRpc3BsYWNlcyB0aGUgY3VycmVudCBsZWFkZXIgdGhlIG91dGJpZCBhbW91bnQgaXMgcmVjb3JkZWQKb24gdGhlIHByZXZpb3VzIGxlYWRlcidzIGJpZCBlbnRyeSBzbyB0aGUgY2FsbGVyIGNhbiB2ZXJpZnkgaXQgdmlhCmBnZXRfc3BvdGxpZ2h0X2JpZHNgLiBBY3R1YWwgdG9rZW4gdHJhbnNmZXJzIGFyZSBoYW5kbGVkIG9mZi1jaGFpbiBvciBieSBhCndyYXBwZXIgY29udHJhY3QgdGhhdCByZWFkcyB0aGVzZSByZWNvcmRzOyB0aGUgb24tY2hhaW4gc3RhdGUgdHJhY2tzIGFtb3VudHMKYW5kIHdpbm5lcnMgb25seS4KCkVtaXRzIFtgZXZlbnRzOjpTcG90bGlnaHRCaWRQbGFjZWRFdmVudGBdLgoKIyBBdXRob3JpemF0aW9uCgpgY3JlYXRvcmAgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgQ29udHJhY3RFcnJvcjo6QmlkVG9vTG93YCBpZiB0aGUgYmlkIGlzIGJlbG93IHRoZSBtaW5pbXVtIG9yIGRvZXMgbm90IGV4Y2VlZCB0aGUgY3VycmVudCBsZWFkZXIuCi0gYENvbnRyYWN0RXJyb3I6OkludmFsaWREdXJhdGlvbmAgaWYgdGhlIHJlcXVlc3RlZCBkdXJhdGlvbiBpcyB6ZXJvIG9yIGV4Y2VlZHMgdGhlIG1heGltdW0uCi0gYENvbnRyYWN0RXJyb3I6AAAAE3BsYWNlX3Nwb3RsaWdodF9iaWQAAAAABQAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAdjcmVhdG9yAAAAABMAAAAAAAAACnN0YXJ0X3RpbWUAAAAAAAYAAAAAAAAADWR1cmF0aW9uX2RheXMAAAAAAAAEAAAAAAAAAApiaWRfYW1vdW50AAAAAAALAAAAAQAAA+kAAAfQAAAAClNsb3RMZWFkZXIAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAPZDb25maWd1cmUgdGhlIFNFUC00MSB0b2tlbiB1c2VkIHRvIGVzY3JvdyBhbmQgc2V0dGxlIGVwb2NoIGJpZHMuCgpSZXF1aXJlcyBhdXRob3JpemF0aW9uIGZyb20gYGFkbWluYC4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpBZG1pbk5vdFNldGAgaWYgdGhlIGNvbnRyYWN0IGFkbWluIGlzIG5vdCBzZXQuCi0gYENvbnRyYWN0RXJyb3I6OlVuYXV0aG9yaXNlZGAgaWYgYGFkbWluYCBpcyBub3QgdGhlIHN0b3JlZCBhZG1pbi4AAAAAABNzZXRfc3BvdGxpZ2h0X3Rva2VuAAAAAAIAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAFdG9rZW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAAAAAgNSZXR1cm4gdGhlIGN1cnJlbnRseSBhY3RpdmUgc3BvdGxpZ2h0IHdpbm5lciwgaWYgYW55LgoKQW4gYWN0aXZlIHNwb3RsaWdodCBpcyBhIGZpbmFsaXNlZCBzbG90IHdob3NlIGNvdmVyYWdlIHdpbmRvdwooYHNsb3RfaWRgIC4uIGBzbG90X2lkICsgZHVyYXRpb25fZGF5cyAqIFNFQ1NfUEVSX0RBWWApIGNvbnRhaW5zIGBub3dgLgoKQ2FsbGVycyBhcmUgZXhwZWN0ZWQgdG8gdHJhY2sgd2hpY2ggc2xvdHMgaGF2ZSBiZWVuIGZpbmFsaXNlZCBhbmQgcGFzcyB0aGUKcmVsZXZhbnQgYHNsb3RfaWRgLiBUaGlzIGRlc2lnbiBhdm9pZHMgdW5ib3VuZGVkIG9uLWNoYWluIGl0ZXJhdGlvbi4KCiMgRXJyb3JzCgotIGBDb250cmFjdEVycm9yOjpOb0FjdGl2ZVNwb3RsaWdodGAgaWYgbm8gYWN0aXZlIHNwb3RsaWdodCBsZWFkZXIgaXMgc3RvcmVkIGZvciB0aGUgc2xvdC4KLSBgQ29udHJhY3RFcnJvcjo6T3ZlcmZsb3dgIGlmIGFuIGFyaXRobWV0aWMgb3BlcmF0aW9uIG92ZXJmbG93cyBvciB1bmRlcmZsb3dzLgAAAAAUZ2V0X2FjdGl2ZV9zcG90bGlnaHQAAAABAAAAAAAAAAdzbG90X2lkAAAAAAYAAAABAAAD6QAAB9AAAAATQWN0aXZlU3BvdGxpZ2h0VmlldwAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAD5SZXR1cm4gdGhlIGN1bXVsYXRpdmUgc3BvdGxpZ2h0IGVhcm5pbmdzIGNyZWRpdGVkIHRvIGBrZXlfaWRgLgAAAAAAFGdldF9jcmVhdG9yX2Vhcm5pbmdzAAAAAQAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAAAs=",
        "AAAAAAAAAEVSZXR1cm4gdGhlIHNwb3RsaWdodCBhc3NpZ25tZW50IHByb2R1Y2VkIGJ5IGEgc3BlY2lmaWMgZXBvY2gsIGlmIGFueS4AAAAAAAAUZ2V0X2Vwb2NoX2Fzc2lnbm1lbnQAAAACAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAACGVwb2NoX2lkAAAABgAAAAEAAAPoAAAH0AAAABNTcG90bGlnaHRBc3NpZ25tZW50AA==",
        "AAAAAQAAAChWaWV3IHJldHVybmVkIGJ5IGBnZXRfYWN0aXZlX3Nwb3RsaWdodGAuAAAAAAAAABNBY3RpdmVTcG90bGlnaHRWaWV3AAAAAAUAAAAAAAAACmJpZF9hbW91bnQAAAAAAAsAAAAAAAAADWR1cmF0aW9uX2RheXMAAAAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABMAAABDU2Vjb25kcyByZW1haW5pbmcgaW4gdGhlIGFjdGl2ZSBzcG90bGlnaHQgd2luZG93ICgwIGlmIGp1c3QgZW5kZWQpLgAAAAAOcmVtYWluaW5nX3NlY3MAAAAAAAYAAAAAAAAAB3Nsb3RfaWQAAAAABg==",
        "AAAAAQAAADNTcG90bGlnaHQgYXNzaWdubWVudCB3cml0dGVuIHdoZW4gYW4gZXBvY2ggc2V0dGxlcy4AAAAAAAAAABNTcG90bGlnaHRBc3NpZ25tZW50AAAAAAQAAAAAAAAACGVwb2NoX2lkAAAABgAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAABhuZXh0X2Vwb2NoX2V4cGlyeV9sZWRnZXIAAAAEAAAAAAAAAA13aW5uZXJfd2FsbGV0AAAAAAAAEw==",
        "AAAAAAAAADxSZXR1cm4gdGhlIGxhdGVzdCBzcG90bGlnaHQgYXNzaWdubWVudCBmb3IgYGtleV9pZGAsIGlmIGFueS4AAAAYZ2V0X3Nwb3RsaWdodF9hc3NpZ25tZW50AAAAAQAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAQAAA+gAAAfQAAAAE1Nwb3RsaWdodEFzc2lnbm1lbnQA",
        "AAAAAQAAAE1QYXlsb2FkIGZvciBgRXBvY2hTZXR0bGVkYC4KClRvcGljczogYChFUE9DSF9TRVRUTEVEX05BTUUsIGtleV9pZCwgZXBvY2hfaWQpYAAAAAAAAAAAAAARRXBvY2hTZXR0bGVkRXZlbnQAAAAAAAAHAAAAAAAAAAhlcG9jaF9pZAAAAAYAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAYbmV4dF9lcG9jaF9leHBpcnlfbGVkZ2VyAAAABAAAAAAAAAAPcmVmdW5kZWRfYW1vdW50AAAAAAsAAAAAAAAADnJlZnVuZGVkX2NvdW50AAAAAAAEAAAAAAAAAA13aW5uZXJfd2FsbGV0AAAAAAAAEwAAAAAAAAALd2lubmluZ19iaWQAAAAACw==",
        "AAAAAQAAAE1QYXlsb2FkIGZvciBgRXBvY2hTdGFydGVkYC4KClRvcGljczogYChFUE9DSF9TVEFSVEVEX05BTUUsIGtleV9pZCwgZXBvY2hfaWQpYAAAAAAAAAAAAAARRXBvY2hTdGFydGVkRXZlbnQAAAAAAAAEAAAAAAAAABBlcG9jaF9lbmRfbGVkZ2VyAAAABAAAAAAAAAAIZXBvY2hfaWQAAAAGAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAADHN0YXJ0X2xlZGdlcgAAAAQ=",
        "AAAAAQAAAFJQYXlsb2FkIGZvciBgRXBvY2hCaWRQbGFjZWRgLgoKVG9waWNzOiBgKEVQT0NIX0JJRF9QTEFDRURfTkFNRSwga2V5X2lkLCBlcG9jaF9pZClgAAAAAAAAAAAAE0Vwb2NoQmlkUGxhY2VkRXZlbnQAAAAABgAAAAAAAAAKYmlkX2Ftb3VudAAAAAAACwAAAAAAAAAGYmlkX2lkAAAAAAAGAAAAAAAAAApiaWRfbGVkZ2VyAAAAAAAEAAAAAAAAAAZiaWRkZXIAAAAAABMAAAAAAAAACGVwb2NoX2lkAAAABgAAAAAAAAAGa2V5X2lkAAAAAAAT",
        "AAAAAQAAAHtTdGFibGUgcGF5bG9hZCBmb3IgYFNwb3RsaWdodEF3YXJkZWRgLgoKVG9waWNzOiBgKFNQT1RMSUdIVF9BV0FSREVEX05BTUUsIGtleV9pZCwgc2xvdF9pZClgCkRhdGE6ICAgYFNwb3RsaWdodEF3YXJkZWRFdmVudGAAAAAAAAAAABVTcG90bGlnaHRBd2FyZGVkRXZlbnQAAAAAAAAEAAAAAAAAAA1kdXJhdGlvbl9kYXlzAAAAAAAABAAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAdzbG90X2lkAAAAAAYAAAAAAAAADndpbm5pbmdfYW1vdW50AAAAAAAL",
        "AAAAAQAAAFhQYXlsb2FkIGZvciBgRXBvY2hCaWRDYW5jZWxsZWRgLgoKVG9waWNzOiBgKEVQT0NIX0JJRF9DQU5DRUxMRURfTkFNRSwga2V5X2lkLCBlcG9jaF9pZClgAAAAAAAAABZFcG9jaEJpZENhbmNlbGxlZEV2ZW50AAAAAAAFAAAAAAAAAAZiaWRfaWQAAAAAAAYAAAAAAAAABmJpZGRlcgAAAAAAEwAAAAAAAAAIZXBvY2hfaWQAAAAGAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAD3JlZnVuZGVkX2Ftb3VudAAAAAAL",
        "AAAAAQAAAFdQYXlsb2FkIGZvciBgU3BvdGxpZ2h0QXNzaWduZWRgLgoKVG9waWNzOiBgKFNQT1RMSUdIVF9BU1NJR05FRF9OQU1FLCBrZXlfaWQsIGVwb2NoX2lkKWAAAAAAAAAAABZTcG90bGlnaHRBc3NpZ25lZEV2ZW50AAAAAAAEAAAAAAAAAAhlcG9jaF9pZAAAAAYAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAYbmV4dF9lcG9jaF9leHBpcnlfbGVkZ2VyAAAABAAAAAAAAAANd2lubmVyX3dhbGxldAAAAAAAABM=",
        "AAAAAQAAAIJTdGFibGUgcGF5bG9hZCBmb3IgYFNwb3RsaWdodEJpZFBsYWNlZGAuCgpUb3BpY3M6IGAoU1BPVExJR0hUX0JJRF9QTEFDRURfTkFNRSwga2V5X2lkLCBzbG90X2lkKWAKRGF0YTogICBgU3BvdGxpZ2h0QmlkUGxhY2VkRXZlbnRgAAAAAAAAAAAAF1Nwb3RsaWdodEJpZFBsYWNlZEV2ZW50AAAAAAQAAAAAAAAACmJpZF9hbW91bnQAAAAAAAsAAAA1QWRkcmVzcyBvZiB0aGUgYmlkZGVyIChjcmVhdG9yIGF1dGhvcmlzaW5nIHRoZSBjYWxsKS4AAAAAAAAGYmlkZGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAABQTnVtZXJpYyBzbG90IGlkZW50aWZpZXIgKHVuaXggdGltZXN0YW1wIG9mIHNsb3Qgc3RhcnQsIHJvdW5kZWQgdG8gZGF5IGJvdW5kYXJ5KS4AAAAHc2xvdF9pZAAAAAAG",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    get_epoch: this.txFromJSON<Option<SpotlightEpoch>>,
        set_admin: this.txFromJSON<null>,
        start_epoch: this.txFromJSON<Result<SpotlightEpoch>>,
        get_treasury: this.txFromJSON<Option<string>>,
        settle_epoch: this.txFromJSON<Result<SpotlightAssignment>>,
        set_treasury: this.txFromJSON<Result<void>>,
        finalise_slot: this.txFromJSON<Result<SlotLeader>>,
        get_epoch_bids: this.txFromJSON<Array<EpochBid>>,
        get_slot_leader: this.txFromJSON<Option<SlotLeader>>,
        place_epoch_bid: this.txFromJSON<Result<EpochBid>>,
        cancel_epoch_bid: this.txFromJSON<Result<void>>,
        get_current_epoch: this.txFromJSON<Option<SpotlightEpoch>>,
        is_slot_finalised: this.txFromJSON<boolean>,
        get_epoch_duration: this.txFromJSON<u32>,
        get_spotlight_bids: this.txFromJSON<Array<SpotlightBid>>,
        set_epoch_duration: this.txFromJSON<Result<void>>,
        get_spotlight_token: this.txFromJSON<Option<string>>,
        place_spotlight_bid: this.txFromJSON<Result<SlotLeader>>,
        set_spotlight_token: this.txFromJSON<Result<void>>,
        get_active_spotlight: this.txFromJSON<Result<ActiveSpotlightView>>,
        get_creator_earnings: this.txFromJSON<i128>,
        get_epoch_assignment: this.txFromJSON<Option<SpotlightAssignment>>,
        get_spotlight_assignment: this.txFromJSON<Option<SpotlightAssignment>>
  }
}