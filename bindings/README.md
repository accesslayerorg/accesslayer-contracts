# @accesslayer/contracts-bindings

Generated TypeScript bindings for the AccessLayer Soroban contracts. Each
contract gets a typed client generated from its WASM interface, plus typed
error enums and typed event decoders. Every contract module is versioned
together as one package, and [manifest.json](./manifest.json) records the exact
interface hash each module was generated from.

> Do not edit `src/contracts/`, `src/errors.ts`, `src/events.ts`, `src/index.ts`
> or `manifest.json` by hand. They are produced by
> [`scripts/generate-bindings.sh`](../scripts/generate-bindings.sh) and CI fails
> when they drift from the contracts.

## Install

```bash
npm install @accesslayer/contracts-bindings
```

## Use a typed client

```ts
import { Networks } from "@stellar/stellar-sdk";
import { holderInsurancePool } from "@accesslayer/contracts-bindings";

const client = new holderInsurancePool.Client({
  contractId: process.env.POOL_CONTRACT_ID!,
  networkPassphrase: Networks.TESTNET,
  rpcUrl: "https://soroban-testnet.stellar.org",
});

const tx = await client.buy_cover({ ... });
await tx.signAndSend();
```

Each contract module is exported as a namespace from the package root, so
several contracts can be used side by side without name clashes
(`holderInsurancePool.Client`, `multisigAdmin.Client`, ...).

## Decode events

```ts
import { decodeHolderInsurancePoolEvent } from "@accesslayer/contracts-bindings";

for (const event of response.events) {
  const decoded = decodeHolderInsurancePoolEvent(event);
  if (decoded === null) continue;
  console.log(decoded.name, decoded.data); // typed payload
}
```

Decoders are generated from the contracts' event definitions (the documented
`Event shape` blocks and the `env.events().publish` call sites) and read payload
types from the contract spec. An event whose payload type cannot be resolved
statically is typed `unknown`; the name and topics are still decoded.

## Paginate contract query results

Offset/limit query methods can share the `paginateContractQuery` async iterator.
Pass a page fetcher that calls a typed client's query and returns its decoded
array result:

```ts
import { Networks } from "@stellar/stellar-sdk";
import { creatorKeysFactory, paginateContractQuery } from "@accesslayer/contracts-bindings";

const client = new creatorKeysFactory.Client({
  contractId: process.env.FACTORY_CONTRACT_ID!,
  networkPassphrase: Networks.TESTNET,
  rpcUrl: "https://soroban-testnet.stellar.org",
});

for await (const key of paginateContractQuery(
  async (offset, limit) => {
    const transaction = await client.get_all_keys({ offset, limit });
    return transaction.result;
  },
  { pageSize: 100, maxItems: 500 },
)) {
  console.log(key);
}
```

`pageSize` must be a positive `u32`; `startOffset` defaults to `0` and must fit
in a `u32`; `maxItems` is an optional non-negative safe integer. Iteration stops
on an empty or short page, or once `maxItems` have been yielded. Invalid
configuration, malformed/oversized pages, offset overflow, and fetcher errors
are reported to the caller. The fetcher should return the query's decoded array
(including any result unwrapping required by that contract); no extra request
is made when `maxItems` is `0`.

## Map error codes to enums

```ts
import { contractErrorEnums, describeContractError } from "@accesslayer/contracts-bindings";

// contractErrorEnums[contract][enumName][code] -> { message: "VariantName" }
const error = describeContractError("multisig-admin", "MultisigError", 3);
if (error) console.log(error.message);
```

## Pin a version

The package version describes a snapshot of **all** contract interfaces. To pin:

1. Pin the package version in `package.json` (`"@accesslayer/contracts-bindings": "0.1.0"`).
2. Check `manifest.json` for the `interfaceSha256` of the contracts you call and
   verify it matches the deployed contract's interface:
   `stellar contract info interface --wasm <deployed.wasm> --output json | sha256sum`.
   The interface hash is toolchain-independent; a WASM hash is not, so it is not
   what the bindings are pinned to.
3. Re-pin only after reviewing the generated diff for the contracts you use.

`manifest.json` also lists contracts that were skipped during generation (with a
reason), so a contract missing from the package is explicit rather than silent.

## Regenerate

```bash
./scripts/generate-bindings.sh            # build all WASM + regenerate
npm run build                             # type-check and emit dist/
```

See [docs/typescript-bindings.md](../docs/typescript-bindings.md) for the full
pipeline, CI checks and the release process.
