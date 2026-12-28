// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: access-control
// Interface SHA-256: 68942ae99c2d4c1005d070bd41b268896afff11ecd78224229fe6bb72d10b505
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




export type Role = {tag: "Admin", values: void} | {tag: "Operator", values: void} | {tag: "FeeCollector", values: void} | {tag: "Pauser", values: void} | {tag: "Upgrader", values: void};

export const AccessControlError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"}
}

export interface Client {
  /**
   * Construct and simulate a has_role transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns whether `account` has `role`.
   */
  has_role: ({account, role}: {account: string, role: Role}, options?: MethodOptions) => Promise<AssembledTransaction<boolean>>

  /**
   * Construct and simulate a get_admin transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the configured admin address.
   *
   * # Errors
   *
   * - `AccessControlError::NotInitialized` if no admin address has been configured.
   */
  get_admin: (options?: MethodOptions) => Promise<AssembledTransaction<Result<string>>>

  /**
   * Construct and simulate a grant_role transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Grants `role` to `account` if it is not already granted.
   *
   * # Authorization
   *
   * The `caller` address must authorize the call and have the `Role::Admin` role.
   *
   * # Errors
   *
   * - `AccessControlError::Unauthorized` if caller does not have the Admin role.
   *
   * # Events
   *
   * Emits `RoleGranted` with `account` as the event topic and `role` as the event data when the role is newly granted.
   */
  grant_role: ({caller, account, role}: {caller: string, account: string, role: Role}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Set `admin` to the multisig contract address to require its threshold for
   * every subsequent role change.
   *
   * # Errors
   *
   * - `AccessControlError::AlreadyInitialized` if the contract has already been initialized.
   */
  initialize: ({admin}: {admin: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a revoke_role transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Revokes `role` from `account` if it is currently granted.
   *
   * # Authorization
   *
   * The `caller` address must authorize the call and have the `Role::Admin` role.
   *
   * # Errors
   *
   * - `AccessControlError::Unauthorized` if caller does not have the Admin role.
   *
   * # Events
   *
   * Emits `RoleRevoked` with `account` as the event topic and `role` as the event data when the role is revoked.
   */
  revoke_role: ({caller, account, role}: {caller: string, account: string, role: Role}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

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
      new ContractSpec([ "AAAAAgAAAAAAAAAAAAAABFJvbGUAAAAFAAAAAAAAAAAAAAAFQWRtaW4AAAAAAAAAAAAAAAAAAAhPcGVyYXRvcgAAAAAAAAAAAAAADEZlZUNvbGxlY3RvcgAAAAAAAAAAAAAABlBhdXNlcgAAAAAAAAAAAAAAAAAIVXBncmFkZXI=",
        "AAAAAAAAACVSZXR1cm5zIHdoZXRoZXIgYGFjY291bnRgIGhhcyBgcm9sZWAuAAAAAAAACGhhc19yb2xlAAAAAgAAAAAAAAAHYWNjb3VudAAAAAATAAAAAAAAAARyb2xlAAAH0AAAAARSb2xlAAAAAQAAAAE=",
        "AAAAAAAAAIBSZXR1cm5zIHRoZSBjb25maWd1cmVkIGFkbWluIGFkZHJlc3MuCgojIEVycm9ycwoKLSBgQWNjZXNzQ29udHJvbEVycm9yOjpOb3RJbml0aWFsaXplZGAgaWYgbm8gYWRtaW4gYWRkcmVzcyBoYXMgYmVlbiBjb25maWd1cmVkLgAAAAlnZXRfYWRtaW4AAAAAAAAAAAAAAQAAA+kAAAATAAAH0AAAABJBY2Nlc3NDb250cm9sRXJyb3IAAA==",
        "AAAAAAAAAW5HcmFudHMgYHJvbGVgIHRvIGBhY2NvdW50YCBpZiBpdCBpcyBub3QgYWxyZWFkeSBncmFudGVkLgoKIyBBdXRob3JpemF0aW9uCgpUaGUgYGNhbGxlcmAgYWRkcmVzcyBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbCBhbmQgaGF2ZSB0aGUgYFJvbGU6OkFkbWluYCByb2xlLgoKIyBFcnJvcnMKCi0gYEFjY2Vzc0NvbnRyb2xFcnJvcjo6VW5hdXRob3JpemVkYCBpZiBjYWxsZXIgZG9lcyBub3QgaGF2ZSB0aGUgQWRtaW4gcm9sZS4KCiMgRXZlbnRzCgpFbWl0cyBgUm9sZUdyYW50ZWRgIHdpdGggYGFjY291bnRgIGFzIHRoZSBldmVudCB0b3BpYyBhbmQgYHJvbGVgIGFzIHRoZSBldmVudCBkYXRhIHdoZW4gdGhlIHJvbGUgaXMgbmV3bHkgZ3JhbnRlZC4AAAAAAApncmFudF9yb2xlAAAAAAADAAAAAAAAAAZjYWxsZXIAAAAAABMAAAAAAAAAB2FjY291bnQAAAAAEwAAAAAAAAAEcm9sZQAAB9AAAAAEUm9sZQAAAAEAAAPpAAAD7QAAAAAAAAfQAAAAEkFjY2Vzc0NvbnRyb2xFcnJvcgAA",
        "AAAAAAAAAMtTZXQgYGFkbWluYCB0byB0aGUgbXVsdGlzaWcgY29udHJhY3QgYWRkcmVzcyB0byByZXF1aXJlIGl0cyB0aHJlc2hvbGQgZm9yCmV2ZXJ5IHN1YnNlcXVlbnQgcm9sZSBjaGFuZ2UuCgojIEVycm9ycwoKLSBgQWNjZXNzQ29udHJvbEVycm9yOjpBbHJlYWR5SW5pdGlhbGl6ZWRgIGlmIHRoZSBjb250cmFjdCBoYXMgYWxyZWFkeSBiZWVuIGluaXRpYWxpemVkLgAAAAAKaW5pdGlhbGl6ZQAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAASQWNjZXNzQ29udHJvbEVycm9yAAA=",
        "AAAAAAAAAWlSZXZva2VzIGByb2xlYCBmcm9tIGBhY2NvdW50YCBpZiBpdCBpcyBjdXJyZW50bHkgZ3JhbnRlZC4KCiMgQXV0aG9yaXphdGlvbgoKVGhlIGBjYWxsZXJgIGFkZHJlc3MgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwgYW5kIGhhdmUgdGhlIGBSb2xlOjpBZG1pbmAgcm9sZS4KCiMgRXJyb3JzCgotIGBBY2Nlc3NDb250cm9sRXJyb3I6OlVuYXV0aG9yaXplZGAgaWYgY2FsbGVyIGRvZXMgbm90IGhhdmUgdGhlIEFkbWluIHJvbGUuCgojIEV2ZW50cwoKRW1pdHMgYFJvbGVSZXZva2VkYCB3aXRoIGBhY2NvdW50YCBhcyB0aGUgZXZlbnQgdG9waWMgYW5kIGByb2xlYCBhcyB0aGUgZXZlbnQgZGF0YSB3aGVuIHRoZSByb2xlIGlzIHJldm9rZWQuAAAAAAAAC3Jldm9rZV9yb2xlAAAAAAMAAAAAAAAABmNhbGxlcgAAAAAAEwAAAAAAAAAHYWNjb3VudAAAAAATAAAAAAAAAARyb2xlAAAH0AAAAARSb2xlAAAAAQAAA+kAAAPtAAAAAAAAB9AAAAASQWNjZXNzQ29udHJvbEVycm9yAAA=",
        "AAAABAAAAAAAAAAAAAAAEkFjY2Vzc0NvbnRyb2xFcnJvcgAAAAAAAwAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAA5Ob3RJbml0aWFsaXplZAAAAAAAAgAAAAAAAAAMVW5hdXRob3JpemVkAAAAAw==" ]),
      options
    )
  }
  public readonly fromJSON = {
    has_role: this.txFromJSON<boolean>,
        get_admin: this.txFromJSON<Result<string>>,
        grant_role: this.txFromJSON<Result<void>>,
        initialize: this.txFromJSON<Result<void>>,
        revoke_role: this.txFromJSON<Result<void>>
  }
}