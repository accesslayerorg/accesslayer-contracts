// AUTO-GENERATED FILE - DO NOT EDIT.
// Source contract: multisig-admin
// Interface SHA-256: 2b2328739cecd7e76b8158ef6951ea84eaa98cff7e8c866c48dd1a7513438c21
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





export interface Proposal {
  action: ProposalAction;
  approvals: u32;
  executed: boolean;
  id: u32;
  proposer: string;
  rejected: boolean;
  /**
 * Approval membership and threshold are snapshotted at proposal time.
 */
signers: Array<string>;
  threshold: u32;
}

export type ActionKind = {tag: "Freeze", values: void} | {tag: "Unfreeze", values: void} | {tag: "AclChange", values: void} | {tag: "CurveMigration", values: void};

export const MultisigError = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"Unauthorized"},
  4: {message:"InvalidSignerSet"},
  5: {message:"ProposalNotFound"},
  6: {message:"AlreadyVoted"},
  7: {message:"ProposalRejected"},
  8: {message:"ThresholdNotReached"},
  9: {message:"AlreadyExecuted"},
  10: {message:"InvalidAction"},
  11: {message:"TimelockActive"},
  12: {message:"NoPendingUpdate"}
}

export type ProposalAction = {tag: "ContractCall", values: readonly [ContractCallAction]} | {tag: "UpdateSigners", values: readonly [UpdateSignersAction]};


/**
 * A call proposal targets a contract method which must authorize this multisig
 * contract as its privileged actor. Signer updates use the same approval flow.
 */
export interface ContractCallAction {
  args: Array<any>;
  function: string;
  kind: ActionKind;
  target: string;
}


export interface UpdateSignersAction {
  signers: Array<string>;
  threshold: u32;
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
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * One-time initialization of the signer set and approval threshold.
   *
   * # Authorization
   *
   * `initializer` must authorize the call.
   *
   * # Errors
   *
   * - `MultisigError::AlreadyInitialized`
   * - `MultisigError::InvalidSignerSet`
   * - `MultisigError::Unauthorized`
   */
  initialize: ({initializer, signers, threshold}: {initializer: string, signers: Array<string>, threshold: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_signers transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the current signer set.
   *
   * # Errors
   *
   * - `MultisigError::NotInitialized`
   */
  get_signers: (options?: MethodOptions) => Promise<AssembledTransaction<Result<Array<string>>>>

  /**
   * Construct and simulate a sign_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Records one approval per authorized signer.
   *
   * # Errors
   *
   * - `MultisigError::ProposalRejected`
   * - `MultisigError::AlreadyExecuted`
   * - `MultisigError::AlreadyVoted`
   * - `MultisigError::InvalidAction`
   * - `MultisigError::ProposalNotFound`
   * - `MultisigError::Unauthorized`
   */
  sign_action: ({signer, proposal_id}: {signer: string, proposal_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_proposal transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns proposal `proposal_id`.
   *
   * # Errors
   *
   * - `MultisigError::ProposalNotFound`
   */
  get_proposal: ({proposal_id}: {proposal_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<Proposal>>>

  /**
   * Construct and simulate a get_threshold transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the number of approvals a proposal needs.
   *
   * # Errors
   *
   * - `MultisigError::NotInitialized`
   */
  get_threshold: (options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

  /**
   * Construct and simulate a execute_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Executes an approved proposal. Call proposals invoke the target as this
   * contract, allowing targets to require authorization from the multisig.
   * Execution is permissionless; `executor` is authenticated for auditability.
   *
   * # Errors
   *
   * - `MultisigError::ProposalRejected`
   * - `MultisigError::AlreadyExecuted`
   * - `MultisigError::ThresholdNotReached`
   * - `MultisigError::ProposalNotFound`
   * - `MultisigError::InvalidSignerSet`
   */
  execute_action: ({executor, proposal_id}: {executor: string, proposal_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a propose_action transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Any configured signer may propose a privileged call or a signer-set update.
   *
   * # Authorization
   *
   * `proposer` must authorize the call.
   *
   * # Errors
   *
   * - `MultisigError::InvalidAction`
   * - `MultisigError::NotInitialized`
   * - `MultisigError::Unauthorized`
   * - `MultisigError::InvalidSignerSet`
   */
  propose_action: ({proposer, action}: {proposer: string, action: ProposalAction}, options?: MethodOptions) => Promise<AssembledTransaction<Result<u32>>>

  /**
   * Construct and simulate a reject_proposal transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * A single authorized rejection is a permanent veto for the proposal.
   *
   * # Authorization
   *
   * `signer` must authorize the call.
   *
   * # Errors
   *
   * - `MultisigError::AlreadyExecuted`
   * - `MultisigError::ProposalRejected`
   * - `MultisigError::AlreadyVoted`
   * - `MultisigError::ProposalNotFound`
   * - `MultisigError::Unauthorized`
   */
  reject_proposal: ({signer, proposal_id}: {signer: string, proposal_id: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a cancel_threshold_update transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Cancels the pending threshold change. Only the signer who proposed it can cancel it.
   *
   * # Authorization
   *
   * `who` must authorize the call.
   *
   * # Errors
   *
   * - `MultisigError::Unauthorized`
   * - `MultisigError::NoPendingUpdate`
   */
  cancel_threshold_update: ({who}: {who: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a execute_threshold_update transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Applies the pending threshold change once its timelock has passed.
   *
   * # Authorization
   *
   * `who` must authorize the call.
   *
   * # Errors
   *
   * - `MultisigError::TimelockActive`
   * - `MultisigError::Unauthorized`
   * - `MultisigError::NotInitialized`
   * - `MultisigError::NoPendingUpdate`
   *
   * # Events
   *
   * Emits `ThresholdUpdateExecuted`.
   */
  execute_threshold_update: ({who}: {who: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a propose_threshold_update transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Proposes changing the approval threshold to `new`. The change can be executed once the
   * timelock has passed. Any pending threshold change is replaced.
   *
   * # Authorization
   *
   * `who` must authorize the call.
   *
   * # Errors
   *
   * - `MultisigError::NotInitialized`
   * - `MultisigError::Unauthorized`
   * - `MultisigError::InvalidSignerSet`
   *
   * # Events
   *
   * Emits `ThresholdUpdateProposed`.
   */
  propose_threshold_update: (args: {who: string, new: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_pending_threshold_update transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Returns the pending threshold change as `(new_threshold, eta)`.
   */
  get_pending_threshold_update: (options?: MethodOptions) => Promise<AssembledTransaction<Result<readonly [u32, u64]>>>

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
      new ContractSpec([ "AAAAAAAAAO9PbmUtdGltZSBpbml0aWFsaXphdGlvbiBvZiB0aGUgc2lnbmVyIHNldCBhbmQgYXBwcm92YWwgdGhyZXNob2xkLgoKIyBBdXRob3JpemF0aW9uCgpgaW5pdGlhbGl6ZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYE11bHRpc2lnRXJyb3I6OkFscmVhZHlJbml0aWFsaXplZGAKLSBgTXVsdGlzaWdFcnJvcjo6SW52YWxpZFNpZ25lclNldGAKLSBgTXVsdGlzaWdFcnJvcjo6VW5hdXRob3JpemVkYAAAAAAKaW5pdGlhbGl6ZQAAAAAAAwAAAAAAAAALaW5pdGlhbGl6ZXIAAAAAEwAAAAAAAAAHc2lnbmVycwAAAAPqAAAAEwAAAAAAAAAJdGhyZXNob2xkAAAAAAAABAAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADU11bHRpc2lnRXJyb3IAAAA=",
        "AAAAAQAAAAAAAAAAAAAACFByb3Bvc2FsAAAACAAAAAAAAAAGYWN0aW9uAAAAAAfQAAAADlByb3Bvc2FsQWN0aW9uAAAAAAAAAAAACWFwcHJvdmFscwAAAAAAAAQAAAAAAAAACGV4ZWN1dGVkAAAAAQAAAAAAAAACaWQAAAAAAAQAAAAAAAAACHByb3Bvc2VyAAAAEwAAAAAAAAAIcmVqZWN0ZWQAAAABAAAAQ0FwcHJvdmFsIG1lbWJlcnNoaXAgYW5kIHRocmVzaG9sZCBhcmUgc25hcHNob3R0ZWQgYXQgcHJvcG9zYWwgdGltZS4AAAAAB3NpZ25lcnMAAAAD6gAAABMAAAAAAAAACXRocmVzaG9sZAAAAAAAAAQ=",
        "AAAAAAAAAExSZXR1cm5zIHRoZSBjdXJyZW50IHNpZ25lciBzZXQuCgojIEVycm9ycwoKLSBgTXVsdGlzaWdFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgAAAAC2dldF9zaWduZXJzAAAAAAAAAAABAAAD6QAAA+oAAAATAAAH0AAAAA1NdWx0aXNpZ0Vycm9yAAAA",
        "AAAAAAAAAQJSZWNvcmRzIG9uZSBhcHByb3ZhbCBwZXIgYXV0aG9yaXplZCBzaWduZXIuCgojIEVycm9ycwoKLSBgTXVsdGlzaWdFcnJvcjo6UHJvcG9zYWxSZWplY3RlZGAKLSBgTXVsdGlzaWdFcnJvcjo6QWxyZWFkeUV4ZWN1dGVkYAotIGBNdWx0aXNpZ0Vycm9yOjpBbHJlYWR5Vm90ZWRgCi0gYE11bHRpc2lnRXJyb3I6OkludmFsaWRBY3Rpb25gCi0gYE11bHRpc2lnRXJyb3I6OlByb3Bvc2FsTm90Rm91bmRgCi0gYE11bHRpc2lnRXJyb3I6OlVuYXV0aG9yaXplZGAAAAAAAAtzaWduX2FjdGlvbgAAAAACAAAAAAAAAAZzaWduZXIAAAAAABMAAAAAAAAAC3Byb3Bvc2FsX2lkAAAAAAQAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1NdWx0aXNpZ0Vycm9yAAAA",
        "AAAAAAAAAE5SZXR1cm5zIHByb3Bvc2FsIGBwcm9wb3NhbF9pZGAuCgojIEVycm9ycwoKLSBgTXVsdGlzaWdFcnJvcjo6UHJvcG9zYWxOb3RGb3VuZGAAAAAAAAxnZXRfcHJvcG9zYWwAAAABAAAAAAAAAAtwcm9wb3NhbF9pZAAAAAAEAAAAAQAAA+kAAAfQAAAACFByb3Bvc2FsAAAH0AAAAA1NdWx0aXNpZ0Vycm9yAAAA",
        "AAAAAgAAAAAAAAAAAAAACkFjdGlvbktpbmQAAAAAAAQAAAAAAAAAAAAAAAZGcmVlemUAAAAAAAAAAAAAAAAACFVuZnJlZXplAAAAAAAAAAAAAAAJQWNsQ2hhbmdlAAAAAAAAAAAAAAAAAAAOQ3VydmVNaWdyYXRpb24AAA==",
        "AAAAAAAAAF5SZXR1cm5zIHRoZSBudW1iZXIgb2YgYXBwcm92YWxzIGEgcHJvcG9zYWwgbmVlZHMuCgojIEVycm9ycwoKLSBgTXVsdGlzaWdFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgAAAAAAANZ2V0X3RocmVzaG9sZAAAAAAAAAAAAAABAAAD6QAAAAQAAAfQAAAADU11bHRpc2lnRXJyb3IAAAA=",
        "AAAAAAAAAZpFeGVjdXRlcyBhbiBhcHByb3ZlZCBwcm9wb3NhbC4gQ2FsbCBwcm9wb3NhbHMgaW52b2tlIHRoZSB0YXJnZXQgYXMgdGhpcwpjb250cmFjdCwgYWxsb3dpbmcgdGFyZ2V0cyB0byByZXF1aXJlIGF1dGhvcml6YXRpb24gZnJvbSB0aGUgbXVsdGlzaWcuCkV4ZWN1dGlvbiBpcyBwZXJtaXNzaW9ubGVzczsgYGV4ZWN1dG9yYCBpcyBhdXRoZW50aWNhdGVkIGZvciBhdWRpdGFiaWxpdHkuCgojIEVycm9ycwoKLSBgTXVsdGlzaWdFcnJvcjo6UHJvcG9zYWxSZWplY3RlZGAKLSBgTXVsdGlzaWdFcnJvcjo6QWxyZWFkeUV4ZWN1dGVkYAotIGBNdWx0aXNpZ0Vycm9yOjpUaHJlc2hvbGROb3RSZWFjaGVkYAotIGBNdWx0aXNpZ0Vycm9yOjpQcm9wb3NhbE5vdEZvdW5kYAotIGBNdWx0aXNpZ0Vycm9yOjpJbnZhbGlkU2lnbmVyU2V0YAAAAAAADmV4ZWN1dGVfYWN0aW9uAAAAAAACAAAAAAAAAAhleGVjdXRvcgAAABMAAAAAAAAAC3Byb3Bvc2FsX2lkAAAAAAQAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1NdWx0aXNpZ0Vycm9yAAAA",
        "AAAAAAAAARNBbnkgY29uZmlndXJlZCBzaWduZXIgbWF5IHByb3Bvc2UgYSBwcml2aWxlZ2VkIGNhbGwgb3IgYSBzaWduZXItc2V0IHVwZGF0ZS4KCiMgQXV0aG9yaXphdGlvbgoKYHByb3Bvc2VyYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBNdWx0aXNpZ0Vycm9yOjpJbnZhbGlkQWN0aW9uYAotIGBNdWx0aXNpZ0Vycm9yOjpOb3RJbml0aWFsaXplZGAKLSBgTXVsdGlzaWdFcnJvcjo6VW5hdXRob3JpemVkYAotIGBNdWx0aXNpZ0Vycm9yOjpJbnZhbGlkU2lnbmVyU2V0YAAAAAAOcHJvcG9zZV9hY3Rpb24AAAAAAAIAAAAAAAAACHByb3Bvc2VyAAAAEwAAAAAAAAAGYWN0aW9uAAAAAAfQAAAADlByb3Bvc2FsQWN0aW9uAAAAAAABAAAD6QAAAAQAAAfQAAAADU11bHRpc2lnRXJyb3IAAAA=",
        "AAAAAAAAAS1BIHNpbmdsZSBhdXRob3JpemVkIHJlamVjdGlvbiBpcyBhIHBlcm1hbmVudCB2ZXRvIGZvciB0aGUgcHJvcG9zYWwuCgojIEF1dGhvcml6YXRpb24KCmBzaWduZXJgIG11c3QgYXV0aG9yaXplIHRoZSBjYWxsLgoKIyBFcnJvcnMKCi0gYE11bHRpc2lnRXJyb3I6OkFscmVhZHlFeGVjdXRlZGAKLSBgTXVsdGlzaWdFcnJvcjo6UHJvcG9zYWxSZWplY3RlZGAKLSBgTXVsdGlzaWdFcnJvcjo6QWxyZWFkeVZvdGVkYAotIGBNdWx0aXNpZ0Vycm9yOjpQcm9wb3NhbE5vdEZvdW5kYAotIGBNdWx0aXNpZ0Vycm9yOjpVbmF1dGhvcml6ZWRgAAAAAAAAD3JlamVjdF9wcm9wb3NhbAAAAAACAAAAAAAAAAZzaWduZXIAAAAAABMAAAAAAAAAC3Byb3Bvc2FsX2lkAAAAAAQAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1NdWx0aXNpZ0Vycm9yAAAA",
        "AAAABAAAAAAAAAAAAAAADU11bHRpc2lnRXJyb3IAAAAAAAAMAAAAAAAAABJBbHJlYWR5SW5pdGlhbGl6ZWQAAAAAAAEAAAAAAAAADk5vdEluaXRpYWxpemVkAAAAAAACAAAAAAAAAAxVbmF1dGhvcml6ZWQAAAADAAAAAAAAABBJbnZhbGlkU2lnbmVyU2V0AAAABAAAAAAAAAAQUHJvcG9zYWxOb3RGb3VuZAAAAAUAAAAAAAAADEFscmVhZHlWb3RlZAAAAAYAAAAAAAAAEFByb3Bvc2FsUmVqZWN0ZWQAAAAHAAAAAAAAABNUaHJlc2hvbGROb3RSZWFjaGVkAAAAAAgAAAAAAAAAD0FscmVhZHlFeGVjdXRlZAAAAAAJAAAAAAAAAA1JbnZhbGlkQWN0aW9uAAAAAAAACgAAAAAAAAAOVGltZWxvY2tBY3RpdmUAAAAAAAsAAAAAAAAAD05vUGVuZGluZ1VwZGF0ZQAAAAAM",
        "AAAAAgAAAAAAAAAAAAAADlByb3Bvc2FsQWN0aW9uAAAAAAACAAAAAQAAAAAAAAAMQ29udHJhY3RDYWxsAAAAAQAAB9AAAAASQ29udHJhY3RDYWxsQWN0aW9uAAAAAAABAAAAAAAAAA1VcGRhdGVTaWduZXJzAAAAAAAAAQAAB9AAAAATVXBkYXRlU2lnbmVyc0FjdGlvbgA=",
        "AAAAAQAAAJlBIGNhbGwgcHJvcG9zYWwgdGFyZ2V0cyBhIGNvbnRyYWN0IG1ldGhvZCB3aGljaCBtdXN0IGF1dGhvcml6ZSB0aGlzIG11bHRpc2lnCmNvbnRyYWN0IGFzIGl0cyBwcml2aWxlZ2VkIGFjdG9yLiBTaWduZXIgdXBkYXRlcyB1c2UgdGhlIHNhbWUgYXBwcm92YWwgZmxvdy4AAAAAAAAAAAAAEkNvbnRyYWN0Q2FsbEFjdGlvbgAAAAAABAAAAAAAAAAEYXJncwAAA+oAAAAAAAAAAAAAAAhmdW5jdGlvbgAAABEAAAAAAAAABGtpbmQAAAfQAAAACkFjdGlvbktpbmQAAAAAAAAAAAAGdGFyZ2V0AAAAAAAT",
        "AAAAAQAAAAAAAAAAAAAAE1VwZGF0ZVNpZ25lcnNBY3Rpb24AAAAAAgAAAAAAAAAHc2lnbmVycwAAAAPqAAAAEwAAAAAAAAAJdGhyZXNob2xkAAAAAAAABA==",
        "AAAAAAAAANNDYW5jZWxzIHRoZSBwZW5kaW5nIHRocmVzaG9sZCBjaGFuZ2UuIE9ubHkgdGhlIHNpZ25lciB3aG8gcHJvcG9zZWQgaXQgY2FuIGNhbmNlbCBpdC4KCiMgQXV0aG9yaXphdGlvbgoKYHdob2AgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgTXVsdGlzaWdFcnJvcjo6VW5hdXRob3JpemVkYAotIGBNdWx0aXNpZ0Vycm9yOjpOb1BlbmRpbmdVcGRhdGVgAAAAABdjYW5jZWxfdGhyZXNob2xkX3VwZGF0ZQAAAAABAAAAAAAAAAN3aG8AAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADU11bHRpc2lnRXJyb3IAAAA=",
        "AAAAAAAAATFBcHBsaWVzIHRoZSBwZW5kaW5nIHRocmVzaG9sZCBjaGFuZ2Ugb25jZSBpdHMgdGltZWxvY2sgaGFzIHBhc3NlZC4KCiMgQXV0aG9yaXphdGlvbgoKYHdob2AgbXVzdCBhdXRob3JpemUgdGhlIGNhbGwuCgojIEVycm9ycwoKLSBgTXVsdGlzaWdFcnJvcjo6VGltZWxvY2tBY3RpdmVgCi0gYE11bHRpc2lnRXJyb3I6OlVuYXV0aG9yaXplZGAKLSBgTXVsdGlzaWdFcnJvcjo6Tm90SW5pdGlhbGl6ZWRgCi0gYE11bHRpc2lnRXJyb3I6Ok5vUGVuZGluZ1VwZGF0ZWAKCiMgRXZlbnRzCgpFbWl0cyBgVGhyZXNob2xkVXBkYXRlRXhlY3V0ZWRgLgAAAAAAABhleGVjdXRlX3RocmVzaG9sZF91cGRhdGUAAAABAAAAAAAAAAN3aG8AAAAAEwAAAAEAAAPpAAAD7QAAAAAAAAfQAAAADU11bHRpc2lnRXJyb3IAAAA=",
        "AAAAAAAAAWNQcm9wb3NlcyBjaGFuZ2luZyB0aGUgYXBwcm92YWwgdGhyZXNob2xkIHRvIGBuZXdgLiBUaGUgY2hhbmdlIGNhbiBiZSBleGVjdXRlZCBvbmNlIHRoZQp0aW1lbG9jayBoYXMgcGFzc2VkLiBBbnkgcGVuZGluZyB0aHJlc2hvbGQgY2hhbmdlIGlzIHJlcGxhY2VkLgoKIyBBdXRob3JpemF0aW9uCgpgd2hvYCBtdXN0IGF1dGhvcml6ZSB0aGUgY2FsbC4KCiMgRXJyb3JzCgotIGBNdWx0aXNpZ0Vycm9yOjpOb3RJbml0aWFsaXplZGAKLSBgTXVsdGlzaWdFcnJvcjo6VW5hdXRob3JpemVkYAotIGBNdWx0aXNpZ0Vycm9yOjpJbnZhbGlkU2lnbmVyU2V0YAoKIyBFdmVudHMKCkVtaXRzIGBUaHJlc2hvbGRVcGRhdGVQcm9wb3NlZGAuAAAAABhwcm9wb3NlX3RocmVzaG9sZF91cGRhdGUAAAACAAAAAAAAAAN3aG8AAAAAEwAAAAAAAAADbmV3AAAAAAQAAAABAAAD6QAAA+0AAAAAAAAH0AAAAA1NdWx0aXNpZ0Vycm9yAAAA",
        "AAAAAAAAAD9SZXR1cm5zIHRoZSBwZW5kaW5nIHRocmVzaG9sZCBjaGFuZ2UgYXMgYChuZXdfdGhyZXNob2xkLCBldGEpYC4AAAAAHGdldF9wZW5kaW5nX3RocmVzaG9sZF91cGRhdGUAAAAAAAAAAQAAA+kAAAPtAAAAAgAAAAQAAAAGAAAH0AAAAA1NdWx0aXNpZ0Vycm9yAAAA",
        "AAAAAQAAAFJDYW5vbmljYWwgZmVlIHNwbGl0IGNvbmZpZ3VyYXRpb24gYWNyb3NzIHByb3RvY29sIGRlc3RpbmF0aW9ucyAoc3VtID0gMTAsMDAwIGJwcykuAAAAAAAAAAAACEZlZVNwbGl0AAAAAwAAAAAAAAAGbHBfYnBzAAAAAAAEAAAAAAAAAAtzdGFraW5nX2JwcwAAAAAEAAAAAAAAAAx0cmVhc3VyeV9icHMAAAAE",
        "AAAAAQAAADNNb25pdG9yaW5nIHN1bW1hcnkgZm9yIGFuIGVudHJ5IG5lYXJpbmcgVFRMIGV4cGlyeS4AAAAAAAAAAAtFeHBpcnlFbnRyeQAAAAAFAAAAAAAAAAhlbnRyeV9pZAAAAAYAAAAAAAAACmVudHJ5X3R5cGUAAAAAABEAAAAAAAAAF2VzdGltYXRlZF9leHBpcnlfbGVkZ2VyAAAAAAQAAAAAAAAAEmxhc3RfYnVtcGVkX2xlZGdlcgAAAAAABAAAAAAAAAAFb3duZXIAAAAAAAAT",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAAAQAAAAAAAAAJUmVlbnRyYW50AAAAAAAAAQ==" ]),
      options
    )
  }
  public readonly fromJSON = {
    initialize: this.txFromJSON<Result<void>>,
        get_signers: this.txFromJSON<Result<Array<string>>>,
        sign_action: this.txFromJSON<Result<void>>,
        get_proposal: this.txFromJSON<Result<Proposal>>,
        get_threshold: this.txFromJSON<Result<u32>>,
        execute_action: this.txFromJSON<Result<void>>,
        propose_action: this.txFromJSON<Result<u32>>,
        reject_proposal: this.txFromJSON<Result<void>>,
        cancel_threshold_update: this.txFromJSON<Result<void>>,
        execute_threshold_update: this.txFromJSON<Result<void>>,
        propose_threshold_update: this.txFromJSON<Result<void>>,
        get_pending_threshold_update: this.txFromJSON<Result<readonly [u32, u64]>>
  }
}