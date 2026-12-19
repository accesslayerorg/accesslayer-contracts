// AUTO-GENERATED FILE - DO NOT EDIT.
// Typed event decoders derived from the contracts' event definitions
// (the `Event shape` doc blocks on each payload type in the Rust sources)
// and the payload types in the contract spec.
// Regenerate with: ./scripts/generate-bindings.sh

import type { RawContractEvent } from "./decode.js";
import { decodeEvent } from "./decode.js";
import type * as TreasuryContract from "./contracts/treasury-contract.js";

/** Payload types for every documented `treasury-contract` event. */
export interface TreasuryContractEventPayloads {
  "BalanceMigrated": unknown;
  "FeeCollected": readonly unknown[];
  "FeeDistributed": TreasuryContract.EpochDistribution;
  "FeeReceived": unknown;
  "LiabilityReleased": unknown;
  "LiabilityReserved": unknown;
}

export type TreasuryContractEventName = keyof TreasuryContractEventPayloads;

export interface TreasuryContractDecodedEvent<N extends TreasuryContractEventName = TreasuryContractEventName> {
  name: N;
  contract: "treasury-contract";
  topics: readonly unknown[];
  data: TreasuryContractEventPayloads[N];
}

const treasuryContractEventNames: ReadonlySet<string> = new Set(["BalanceMigrated", "FeeCollected", "FeeDistributed", "FeeReceived", "LiabilityReleased", "LiabilityReserved"]);

/** Decodes a `treasury-contract` contract event, or returns `null` for events it does not know. */
export function decodeTreasuryContractEvent(
  event: RawContractEvent,
): TreasuryContractDecodedEvent | null {
  const decoded = decodeEvent(event);
  if (decoded === null || !treasuryContractEventNames.has(decoded.name)) return null;
  return decoded as unknown as TreasuryContractDecodedEvent;
}
