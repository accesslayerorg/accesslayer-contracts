// AUTO-GENERATED FILE - DO NOT EDIT.
// Typed error-enum registry. Every `#[contracterror]` enum from every
// generated contract spec is re-exported under its contract name, so callers
// can map a raw `u32` error code to the variant name and message.
// Regenerate with: ./scripts/generate-bindings.sh

import { Errors as treasuryContract_Error } from "./contracts/treasury-contract.js";
import { TreasuryError as treasuryContract_TreasuryError } from "./contracts/treasury-contract.js";

export const contractErrorEnums = {
  "treasury-contract": {
    "Error": treasuryContract_Error,
    "TreasuryError": treasuryContract_TreasuryError,
  },
} as const;

export type ContractName = keyof typeof contractErrorEnums;

/**
 * Resolves a raw contract error code (the `u32` inside a failed `Result`) to
 * the typed enum variant exported by that contract's client.
 */
export function describeContractError(
  contract: ContractName,
  enumName: string,
  code: number,
): { name: string; message: string } | undefined {
  const enums = contractErrorEnums[contract] as Record<string, Record<number, { message: string }>>;
  const errorEnum = enums[enumName];
  if (errorEnum === undefined) return undefined;
  const variant = errorEnum[code];
  if (variant === undefined) return undefined;
  return { name: enumName, message: variant.message };
}
