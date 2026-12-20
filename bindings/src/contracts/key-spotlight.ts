// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: key-spotlight
// Interface SHA-256: 1d27b8d33aa4c261d29c00e97fafb94534d92e29b96fb774f8c3c3b9a099a960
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




export type DataKey = {tag: "Admin", values: void} | {tag: "Treasury", values: void} | {tag: "SlotLeader", values: readonly [u64]} | {tag: "SlotBids", values: readonly [u64]} | {tag: "SlotFinalised", values: readonly [u64]};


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
  9: {message:"NoActiveSpotlight"}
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

export interface Client {
  /**
   * Construct and simulate a set_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Set the protocol admin. First call is open; subsequent calls require
   * the existing admin to authorise.
   */
  set_admin: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<null>>

  /**
   * Construct and simulate a get_treasury transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   */
  get_treasury: (options?: MethodOptions) => Promise<AssembledTransaction<Option<string>>>

  /**
   * Construct and simulate a set_treasury transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Set the treasury address that receives winning bid proceeds.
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
   */
  finalise_slot: ({slot_id}: {slot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<SlotLeader>>>

  /**
   * Construct and simulate a get_slot_leader transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the current leading bid for `slot_id`, if any.
   */
  get_slot_leader: ({slot_id}: {slot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Option<SlotLeader>>>

  /**
   * Construct and simulate a is_slot_finalised transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return `true` if the slot has been finalised.
   */
  is_slot_finalised: ({slot_id}: {slot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a get_spotlight_bids transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return all bids placed for `slot_id` in submission order.
   */
  get_spotlight_bids: ({slot_id}: {slot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Array<SpotlightBid>>>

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
   */
  place_spotlight_bid: ({key_id, creator, start_time, duration_days, bid_amount}: {key_id: string, creator: string, start_time: u64, duration_days: u32, bid_amount: i128}, options?: MethodOptions) => Promise<AssembledTransaction<Result<SlotLeader>>>

  /**
   * Construct and simulate a get_active_spotlight transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Return the currently active spotlight winner, if any.
   * 
   * An active spotlight is a finalised slot whose coverage window
   * (`slot_id` .. `slot_id + duration_days * SECS_PER_DAY`) contains `now`.
   * 
   * Callers are expected to track which slots have been finalised and pass the
   * relevant `slot_id`. This design avoids unbounded on-chain iteration.
   */
  get_active_spotlight: ({slot_id}: {slot_id: u64}, options?: MethodOptions) => Promise<AssembledTransaction<Result<ActiveSpotlightView>>>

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
      new ContractSpec([ "AAAAAAAAAGVTZXQgdGhlIHByb3RvY29sIGFkbWluLiBGaXJzdCBjYWxsIGlzIG9wZW47IHN1YnNlcXVlbnQgY2FsbHMgcmVxdWlyZQp0aGUgZXhpc3RpbmcgYWRtaW4gdG8gYXV0aG9yaXNlLgAAAAAAAAlzZXRfYWRtaW4AAAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAA",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABQAAAAAAAAAPUHJvdG9jb2wgYWRtaW4uAAAAAAVBZG1pbgAAAAAAAAAAAAAaUHJvdG9jb2wgdHJlYXN1cnkgYWRkcmVzcy4AAAAAAAhUcmVhc3VyeQAAAAEAAAA3TGVhZGluZyBiaWQgZm9yIGEgc2xvdDogYERhdGFLZXk6OlNsb3RMZWFkZXIoc2xvdF9pZClgLgAAAAAKU2xvdExlYWRlcgAAAAAAAQAAAAYAAAABAAAAMkFsbCBiaWRzIGZvciBhIHNsb3Q6IGBEYXRhS2V5OjpTbG90QmlkcyhzbG90X2lkKWAuAAAAAAAIU2xvdEJpZHMAAAABAAAABgAAAAEAAABFV2hldGhlciBhIHNsb3QgaGFzIGJlZW4gZmluYWxpc2VkOiBgRGF0YUtleTo6U2xvdEZpbmFsaXNlZChzbG90X2lkKWAuAAAAAAAADVNsb3RGaW5hbGlzZWQAAAAAAAABAAAABg==",
        "AAAAAAAAAAAAAAAMZ2V0X3RyZWFzdXJ5AAAAAAAAAAEAAAPoAAAAEw==",
        "AAAAAAAAADxTZXQgdGhlIHRyZWFzdXJ5IGFkZHJlc3MgdGhhdCByZWNlaXZlcyB3aW5uaW5nIGJpZCBwcm9jZWVkcy4AAAAMc2V0X3RyZWFzdXJ5AAAAAgAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAAAAAAh0cmVhc3VyeQAAABMAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1Db250cmFjdEVycm9yAAAA",
        "AAAAAQAAAJFUaGUgY3VycmVudCBsZWFkaW5nIGJpZCBmb3IgYSBzbG90LgoKRHVwbGljYXRlcyBmaWVsZHMgZnJvbSBgU3BvdGxpZ2h0QmlkYCBmb3IgZWZmaWNpZW50IHJlYWRzIG9mIHRoZSB3aW5uZXIgd2l0aG91dApzY2FubmluZyB0aGUgZnVsbCBiaWRzIGxpc3QuAAAAAAAAAAAAAApTbG90TGVhZGVyAAAAAAAFAAAAAAAAAApiaWRfYW1vdW50AAAAAAALAAAAAAAAAAZiaWRkZXIAAAAAABMAAAAAAAAADWR1cmF0aW9uX2RheXMAAAAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABMAAAAAAAAAB3Nsb3RfaWQAAAAABg==",
        "AAAAAAAAAc9GaW5hbGlzZSBhIHNsb3Qgb25jZSBpdHMgc3RhcnRfdGltZSBoYXMgYmVlbiByZWFjaGVkLgoKTWFya3MgdGhlIHNsb3QgYXMgZmluYWxpc2VkIGFuZCBlbWl0cyBgU3BvdGxpZ2h0QXdhcmRlZGAuIFRoaXMgaXMgdGhlCnRyaWdnZXIgcG9pbnQgYXQgd2hpY2ggdGhlIHdpbm5pbmcgYmlkIHByb2NlZWRzIHNob3VsZCBiZSByb3V0ZWQgdG8gdGhlCnRyZWFzdXJ5IGFuZCBvdXRiaWQgYW1vdW50cyByZXR1cm5lZCB0byBsb3NpbmcgYmlkZGVycy4gVG9rZW4gbW92ZW1lbnQKaXRzZWxmIGlzIGhhbmRsZWQgYnkgYSB3cmFwcGVyIG9yIHRoZSBjYWxsZXI7IHRoaXMgbWV0aG9kIHJlY29yZHMgdGhlCm91dGNvbWUgb24tY2hhaW4gYW5kIGVtaXRzIHRoZSBjYW5vbmljYWwgZXZlbnQuCgpDYW4gYmUgY2FsbGVkIGJ5IGFueW9uZSBvbmNlIGBzbG90X2lkIDw9IG5vd2AgKHBlcm1pc3Npb25sZXNzIGZpbmFsaXNhdGlvbikuAAAAAA1maW5hbGlzZV9zbG90AAAAAAAAAQAAAAAAAAAHc2xvdF9pZAAAAAAGAAAAAQAAA+kAAAfQAAAAClNsb3RMZWFkZXIAAAAAB9AAAAANQ29udHJhY3RFcnJvcgAAAA==",
        "AAAAAQAAAChBIHNpbmdsZSBiaWQgcGxhY2VkIG9uIGEgc3BvdGxpZ2h0IHNsb3QuAAAAAAAAAAxTcG90bGlnaHRCaWQAAAAEAAAAAAAAAApiaWRfYW1vdW50AAAAAAALAAAAAAAAAAZiaWRkZXIAAAAAABMAAAAAAAAADWR1cmF0aW9uX2RheXMAAAAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABM=",
        "AAAAAAAAADVSZXR1cm4gdGhlIGN1cnJlbnQgbGVhZGluZyBiaWQgZm9yIGBzbG90X2lkYCwgaWYgYW55LgAAAAAAAA9nZXRfc2xvdF9sZWFkZXIAAAAAAQAAAAAAAAAHc2xvdF9pZAAAAAAGAAAAAQAAA+gAAAfQAAAAClNsb3RMZWFkZXIAAA==",
        "AAAABAAAAGhDb250cmFjdCBlcnJvciB2YXJpYW50cy4KCioqSU1QT1JUQU5UKio6IGFwcGVuZCBvbmx5IOKAlCBuZXZlciBpbnNlcnQgb3IgcmVvcmRlci4gRGlzY3JpbWluYW50cyBhcmUgQUJJLgAAAAAAAAANQ29udHJhY3RFcnJvcgAAAAAAAAkAAAAfQWRtaW4gYWRkcmVzcyBoYXMgbm90IGJlZW4gc2V0LgAAAAALQWRtaW5Ob3RTZXQAAAAAAQAAABhDYWxsZXIgaXMgbm90IHRoZSBhZG1pbi4AAAAMVW5hdXRob3Jpc2VkAAAAAgAAAEdiaWRfYW1vdW50IGlzIGJlbG93IHRoZSBtaW5pbXVtIG9yIG5vdCBncmVhdGVyIHRoYW4gdGhlIGN1cnJlbnQgbGVhZGVyLgAAAAAJQmlkVG9vTG93AAAAAAAAAwAAADNkdXJhdGlvbl9kYXlzIGlzIHplcm8gb3IgZXhjZWVkcyBNQVhfRFVSQVRJT05fREFZUy4AAAAAD0ludmFsaWREdXJhdGlvbgAAAAAEAAAAGnN0YXJ0X3RpbWUgaXMgaW4gdGhlIHBhc3QuAAAAAAAPU3RhcnRUaW1lSW5QYXN0AAAAAAUAAAAiVHJlYXN1cnkgYWRkcmVzcyBoYXMgbm90IGJlZW4gc2V0LgAAAAAADlRyZWFzdXJ5Tm90U2V0AAAAAAAGAAAAFEFyaXRobWV0aWMgb3ZlcmZsb3cuAAAACE92ZXJmbG93AAAABwAAADRUaGUgc2xvdCBoYXMgYWxyZWFkeSBzdGFydGVkOyBubyBtb3JlIGJpZHMgYWNjZXB0ZWQuAAAAElNsb3RBbHJlYWR5U3RhcnRlZAAAAAAACAAAACFObyBzcG90bGlnaHQgaXMgY3VycmVudGx5IGFjdGl2ZS4AAAAAAAARTm9BY3RpdmVTcG90bGlnaHQAAAAAAAAJ",
        "AAAAAAAAAC1SZXR1cm4gYHRydWVgIGlmIHRoZSBzbG90IGhhcyBiZWVuIGZpbmFsaXNlZC4AAAAAAAARaXNfc2xvdF9maW5hbGlzZWQAAAAAAAABAAAAAAAAAAdzbG90X2lkAAAAAAYAAAABAAAAAQ==",
        "AAAAAAAAADlSZXR1cm4gYWxsIGJpZHMgcGxhY2VkIGZvciBgc2xvdF9pZGAgaW4gc3VibWlzc2lvbiBvcmRlci4AAAAAAAASZ2V0X3Nwb3RsaWdodF9iaWRzAAAAAAABAAAAAAAAAAdzbG90X2lkAAAAAAYAAAABAAAD6gAAB9AAAAAMU3BvdGxpZ2h0Qmlk",
        "AAAAAAAAAu1QbGFjZSBvciByYWlzZSBhIGJpZCBmb3IgYSBzcG90bGlnaHQgc2xvdC4KCi0gYGtleV9pZGA6IHRoZSBjcmVhdG9yIGtleSBiZWluZyBwcm9tb3RlZC4KLSBgc3RhcnRfdGltZWA6IHVuaXggdGltZXN0YW1wIGZvciB0aGUgZGVzaXJlZCBzbG90IHN0YXJ0OyBmbG9vcmVkIHRvIGEKZGF5IGJvdW5kYXJ5IGludGVybmFsbHkgc28gc2xvdCBpZHMgYXJlIGFsd2F5cyBkYXktYWxpZ25lZC4KLSBgZHVyYXRpb25fZGF5c2A6IGhvdyBtYW55IGRheXMgb2Ygc3BvdGxpZ2h0IGNvdmVyYWdlICgx4oCTTUFYX0RVUkFUSU9OX0RBWVMpLgotIGBiaWRfYW1vdW50YDogbXVzdCBleGNlZWQgdGhlIGN1cnJlbnQgc2xvdCBsZWFkZXIncyBiaWQgKG9yIE1JTl9CSURfQU1PVU5UCmlmIG5vIGJpZHMgeWV0KS4KCldoZW4gYSBuZXcgYmlkIGRpc3BsYWNlcyB0aGUgY3VycmVudCBsZWFkZXIgdGhlIG91dGJpZCBhbW91bnQgaXMgcmVjb3JkZWQKb24gdGhlIHByZXZpb3VzIGxlYWRlcidzIGJpZCBlbnRyeSBzbyB0aGUgY2FsbGVyIGNhbiB2ZXJpZnkgaXQgdmlhCmBnZXRfc3BvdGxpZ2h0X2JpZHNgLiBBY3R1YWwgdG9rZW4gdHJhbnNmZXJzIGFyZSBoYW5kbGVkIG9mZi1jaGFpbiBvciBieSBhCndyYXBwZXIgY29udHJhY3QgdGhhdCByZWFkcyB0aGVzZSByZWNvcmRzOyB0aGUgb24tY2hhaW4gc3RhdGUgdHJhY2tzIGFtb3VudHMKYW5kIHdpbm5lcnMgb25seS4KCkVtaXRzIFtgZXZlbnRzOjpTcG90bGlnaHRCaWRQbGFjZWRFdmVudGBdLgAAAAAAABNwbGFjZV9zcG90bGlnaHRfYmlkAAAAAAUAAAAAAAAABmtleV9pZAAAAAAAEwAAAAAAAAAHY3JlYXRvcgAAAAATAAAAAAAAAApzdGFydF90aW1lAAAAAAAGAAAAAAAAAA1kdXJhdGlvbl9kYXlzAAAAAAAABAAAAAAAAAAKYmlkX2Ftb3VudAAAAAAACwAAAAEAAAPpAAAH0AAAAApTbG90TGVhZGVyAAAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAAAAAU1SZXR1cm4gdGhlIGN1cnJlbnRseSBhY3RpdmUgc3BvdGxpZ2h0IHdpbm5lciwgaWYgYW55LgoKQW4gYWN0aXZlIHNwb3RsaWdodCBpcyBhIGZpbmFsaXNlZCBzbG90IHdob3NlIGNvdmVyYWdlIHdpbmRvdwooYHNsb3RfaWRgIC4uIGBzbG90X2lkICsgZHVyYXRpb25fZGF5cyAqIFNFQ1NfUEVSX0RBWWApIGNvbnRhaW5zIGBub3dgLgoKQ2FsbGVycyBhcmUgZXhwZWN0ZWQgdG8gdHJhY2sgd2hpY2ggc2xvdHMgaGF2ZSBiZWVuIGZpbmFsaXNlZCBhbmQgcGFzcyB0aGUKcmVsZXZhbnQgYHNsb3RfaWRgLiBUaGlzIGRlc2lnbiBhdm9pZHMgdW5ib3VuZGVkIG9uLWNoYWluIGl0ZXJhdGlvbi4AAAAAAAAUZ2V0X2FjdGl2ZV9zcG90bGlnaHQAAAABAAAAAAAAAAdzbG90X2lkAAAAAAYAAAABAAAD6QAAB9AAAAATQWN0aXZlU3BvdGxpZ2h0VmlldwAAAAfQAAAADUNvbnRyYWN0RXJyb3IAAAA=",
        "AAAAAQAAAChWaWV3IHJldHVybmVkIGJ5IGBnZXRfYWN0aXZlX3Nwb3RsaWdodGAuAAAAAAAAABNBY3RpdmVTcG90bGlnaHRWaWV3AAAAAAUAAAAAAAAACmJpZF9hbW91bnQAAAAAAAsAAAAAAAAADWR1cmF0aW9uX2RheXMAAAAAAAAEAAAAAAAAAAZrZXlfaWQAAAAAABMAAABDU2Vjb25kcyByZW1haW5pbmcgaW4gdGhlIGFjdGl2ZSBzcG90bGlnaHQgd2luZG93ICgwIGlmIGp1c3QgZW5kZWQpLgAAAAAOcmVtYWluaW5nX3NlY3MAAAAAAAYAAAAAAAAAB3Nsb3RfaWQAAAAABg==",
        "AAAAAQAAAHtTdGFibGUgcGF5bG9hZCBmb3IgYFNwb3RsaWdodEF3YXJkZWRgLgoKVG9waWNzOiBgKFNQT1RMSUdIVF9BV0FSREVEX05BTUUsIGtleV9pZCwgc2xvdF9pZClgCkRhdGE6ICAgYFNwb3RsaWdodEF3YXJkZWRFdmVudGAAAAAAAAAAABVTcG90bGlnaHRBd2FyZGVkRXZlbnQAAAAAAAAEAAAAAAAAAA1kdXJhdGlvbl9kYXlzAAAAAAAABAAAAAAAAAAGa2V5X2lkAAAAAAATAAAAAAAAAAdzbG90X2lkAAAAAAYAAAAAAAAADndpbm5pbmdfYW1vdW50AAAAAAAL",
        "AAAAAQAAAIJTdGFibGUgcGF5bG9hZCBmb3IgYFNwb3RsaWdodEJpZFBsYWNlZGAuCgpUb3BpY3M6IGAoU1BPVExJR0hUX0JJRF9QTEFDRURfTkFNRSwga2V5X2lkLCBzbG90X2lkKWAKRGF0YTogICBgU3BvdGxpZ2h0QmlkUGxhY2VkRXZlbnRgAAAAAAAAAAAAF1Nwb3RsaWdodEJpZFBsYWNlZEV2ZW50AAAAAAQAAAAAAAAACmJpZF9hbW91bnQAAAAAAAsAAAA1QWRkcmVzcyBvZiB0aGUgYmlkZGVyIChjcmVhdG9yIGF1dGhvcmlzaW5nIHRoZSBjYWxsKS4AAAAAAAAGYmlkZGVyAAAAAAATAAAAAAAAAAZrZXlfaWQAAAAAABMAAABQTnVtZXJpYyBzbG90IGlkZW50aWZpZXIgKHVuaXggdGltZXN0YW1wIG9mIHNsb3Qgc3RhcnQsIHJvdW5kZWQgdG8gZGF5IGJvdW5kYXJ5KS4AAAAHc2xvdF9pZAAAAAAG" ]),
      options
    )
  }
  public readonly fromJSON = {
    set_admin: this.txFromJSON<null>,
        get_treasury: this.txFromJSON<Option<string>>,
        set_treasury: this.txFromJSON<Result<void>>,
        finalise_slot: this.txFromJSON<Result<SlotLeader>>,
        get_slot_leader: this.txFromJSON<Option<SlotLeader>>,
        is_slot_finalised: this.txFromJSON<boolean>,
        get_spotlight_bids: this.txFromJSON<Array<SpotlightBid>>,
        place_spotlight_bid: this.txFromJSON<Result<SlotLeader>>,
        get_active_spotlight: this.txFromJSON<Result<ActiveSpotlightView>>
  }
}