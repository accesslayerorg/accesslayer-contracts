#!/usr/bin/env node

// Extends TTLs of critical Soroban storage entries (#1409).
// Reads an entries manifest, checks live-until ledgers through Stellar RPC,
// and batches footprint extensions/restores. Secrets are read from an env
// variable only and are never printed.

import { readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const DEFAULTS = {
  thresholdLedgers: 1_000,
  targetTtlLedgers: 10_000,
  batchSize: 10,
  baseFee: 100,
  rpcChunkSize: 50,
  timeoutSeconds: 60,
  sourceSecretEnv: "SOURCE_SECRET",
};

const USAGE = `Usage: node scripts/extend-storage-ttl.mjs [options]

Options:
  --rpc-url <url>             Stellar RPC endpoint (required)
  --network-passphrase <p>    Network passphrase (required)
  --entries <path>            JSON manifest of entries to maintain (required)
  --threshold-ledgers <n>     Extend when remaining TTL <= n (default ${DEFAULTS.thresholdLedgers})
  --target-ttl-ledgers <n>    Extend entries to current ledger + n (default ${DEFAULTS.targetTtlLedgers})
  --batch-size <n>            Entries per transaction, 1..50 (default ${DEFAULTS.batchSize})
  --base-fee <n>              Stroops per operation used for dry-run estimates (default ${DEFAULTS.baseFee})
  --source-secret-env <name>  Env var holding the funding secret (default ${DEFAULTS.sourceSecretEnv})
  --restore-archived          Restore archived entries before extending them
  --dry-run                   Report entries and estimated fees without submitting
  --help                      Show this help

Manifest format (array or { "entries": [...] }):
  [
    { "contract": "C...", "key": "<base64 XDR LedgerKey>", "type": "persistent", "label": "creator:alice" }
  ]

Types must be one of persistent, instance, code. The funding secret is read
from the named environment variable only; it is never accepted as an argument.
`;

export function parseArgs(argv) {
  const options = { ...DEFAULTS, dryRun: false, restoreArchived: false };
  const flags = {
    "--dry-run": "dryRun",
    "--restore-archived": "restoreArchived",
    "--help": "help",
  };
  const valueArgs = {
    "--rpc-url": "rpcUrl",
    "--network-passphrase": "networkPassphrase",
    "--entries": "entriesPath",
    "--threshold-ledgers": "thresholdLedgers",
    "--target-ttl-ledgers": "targetTtlLedgers",
    "--batch-size": "batchSize",
    "--base-fee": "baseFee",
    "--source-secret-env": "sourceSecretEnv",
  };
  const numbers = new Set([
    "thresholdLedgers",
    "targetTtlLedgers",
    "batchSize",
    "baseFee",
    "rpcChunkSize",
  ]);

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg in flags) {
      options[flags[arg]] = true;
    } else if (arg in valueArgs) {
      const value = argv[++i];
      if (value === undefined || value.startsWith("--")) {
        throw new Error(`${arg} requires a value`);
      }
      const name = valueArgs[arg];
      options[name] = numbers.has(name) ? toPositiveInteger(value, arg) : value;
    } else {
      throw new Error(`unknown argument: ${arg}`);
    }
  }

  if (options.help) return options;
  const requiredFlags = {
    rpcUrl: "--rpc-url",
    networkPassphrase: "--network-passphrase",
    entriesPath: "--entries",
  };
  for (const [name, flag] of Object.entries(requiredFlags)) {
    if (!options[name]) throw new Error(`missing required argument: ${flag}`);
  }
  if (options.batchSize > 50) throw new Error("--batch-size must be <= 50");
  return options;
}

function toPositiveInteger(value, arg) {
  const parsed = Number(value);
  if (!Number.isInteger(parsed) || parsed <= 0) {
    throw new Error(`${arg} must be a positive integer`);
  }
  return parsed;
}

export function parseEntriesManifest(value) {
  const raw = typeof value === "string" ? JSON.parse(value) : value;
  const list = Array.isArray(raw) ? raw : raw?.entries;
  if (!Array.isArray(list) || list.length === 0) {
    throw new Error("manifest must be a non-empty array or { entries: [...] }");
  }
  const VALID_TYPES = new Set(["persistent", "instance", "code"]);
  return list.map((entry, index) => {
    if (!entry || typeof entry.contract !== "string" || !entry.contract) {
      throw new Error(`entry ${index}: contract is required`);
    }
    if (typeof entry.key !== "string" || !entry.key) {
      throw new Error(`entry ${index}: key (base64 XDR LedgerKey) is required`);
    }
    if (!VALID_TYPES.has(entry.type)) {
      throw new Error(`entry ${index}: type must be persistent, instance, or code`);
    }
    return {
      contract: entry.contract,
      key: entry.key,
      type: entry.type,
      label: entry.label ?? `${entry.type}:${entry.contract.slice(0, 8)}:${entry.key.slice(0, 12)}`,
    };
  });
}

export function chunk(items, size) {
  if (!Number.isInteger(size) || size <= 0) throw new Error("invalid batch size");
  const batches = [];
  for (let i = 0; i < items.length; i += size) {
    batches.push(items.slice(i, i + size));
  }
  return batches;
}

export function needsExtension(liveUntilLedgerSeq, currentLedger, thresholdLedgers) {
  if (typeof liveUntilLedgerSeq !== "number") return false;
  return liveUntilLedgerSeq - currentLedger <= thresholdLedgers;
}

export function estimateFee(baseFee, operationCount) {
  return baseFee * (1 + operationCount);
}

async function loadSdk() {
  try {
    const stellar = await import("@stellar/stellar-sdk");
    const rpc = await import("@stellar/stellar-sdk/rpc");
    return { ...stellar, rpc, rpcServer: rpc.Server };
  } catch {
    throw new Error(
      'Missing dependency: install @stellar/stellar-sdk (for example: npm install @stellar/stellar-sdk) before running this script.',
    );
  }
}

function entryId(entry, xdr) {
  return xdr.LedgerKey.toXDR(xdr.LedgerKey.fromXDR(entry.key, "base64"), "base64");
}

function describe(entry, liveUntilLedgerSeq, currentLedger, threshold) {
  const remaining = typeof liveUntilLedgerSeq === "number" ? liveUntilLedgerSeq - currentLedger : null;
  return {
    ...entry,
    liveUntilLedgerSeq: liveUntilLedgerSeq ?? null,
    remainingLedgers: remaining,
    action:
      remaining === null
        ? "archived"
        : needsExtension(liveUntilLedgerSeq, currentLedger, threshold)
          ? "extend"
          : "skip",
  };
}

async function readLiveUntil(server, entries, xdr) {
  const keys = new Map();
  for (const entry of entries) {
    keys.set(entryId(entry, xdr), entry);
  }
  const keyValues = [...keys.keys()].map((key) => xdr.LedgerKey.fromXDR(key, "base64"));
  const byKey = new Map();
  for (const batch of chunk(keyValues, DEFAULTS.rpcChunkSize)) {
    const response = await server.getLedgerEntries(...batch);
    for (const item of response.entries ?? []) {
      const encoded = xdr.LedgerKey.toXDR(item.key, "base64");
      byKey.set(encoded, {
        liveUntilLedgerSeq: item.liveUntilLedgerSeq,
        archived: item.state === "archived" || typeof item.liveUntilLedgerSeq !== "number",
      });
    }
  }
  return entries.map((entry) => {
    const id = entryId(entry, xdr);
    const result = byKey.get(id);
    return {
      entry,
      liveUntilLedgerSeq: result?.liveUntilLedgerSeq,
      archived: result?.archived ?? true,
    };
  });
}

async function submitFootprintBatch(server, keys, operation, sdk, options, signer, sourceAccount) {
  const { TransactionBuilder, SorobanDataBuilder } = sdk;
  const builder = new TransactionBuilder(sourceAccount, {
    fee: String(estimateFee(options.baseFee, 1)),
    networkPassphrase: options.networkPassphrase,
  })
    .setSorobanData(new SorobanDataBuilder().setReadWrite(keys).build())
    .addOperation(operation)
    .setTimeout(options.timeoutSeconds);
  const tx = builder.build();
  const simulation = await server.simulateTransaction(tx);
  if (sdk.rpc.Api.isSimulationError(simulation)) {
    throw new Error(`simulation failed: ${simulation.error}`);
  }
  const prepared = sdk.rpc.assembleTransaction(tx, simulation).build();
  prepared.sign(signer);
  const sent = await server.sendTransaction(prepared);
  if (sent.status !== "PENDING") {
    throw new Error(`transaction rejected: ${sent.status}`);
  }
  const result = await waitForTransaction(server, sent.hash, options.timeoutSeconds);
  if (result.status !== "SUCCESS") {
    throw new Error(`transaction ${sent.hash} failed: ${result.status}`);
  }
  return { hash: sent.hash };
}

async function waitForTransaction(server, hash, timeoutSeconds) {
  const deadline = Date.now() + timeoutSeconds * 1_000;
  let last;
  while (Date.now() < deadline) {
    last = await server.getTransaction(hash);
    if (last.status === "SUCCESS" || last.status === "FAILED") return last;
    await new Promise((resolve) => setTimeout(resolve, 1_000));
  }
  throw new Error(`transaction ${hash} did not settle before the timeout`);
}

export async function main(argv = process.argv.slice(2)) {
  const options = parseArgs(argv);
  if (options.help) {
    process.stdout.write(USAGE);
    return 0;
  }

  let rawManifest;
  try {
    rawManifest = await readFile(path.resolve(options.entriesPath), "utf8");
  } catch (error) {
    console.error(`Unable to read ${options.entriesPath}: ${error.message}`);
    return 1;
  }

  let entries;
  try {
    entries = parseEntriesManifest(rawManifest);
  } catch (error) {
    console.error(`Invalid entries manifest: ${error.message}`);
    return 1;
  }

  const sdk = await loadSdk().catch((error) => {
    console.error(error.message);
    return null;
  });
  if (!sdk) return 1;

  const secret = process.env[options.sourceSecretEnv];
  if (!options.dryRun && !secret) {
    console.error(`Missing funding secret in environment variable ${options.sourceSecretEnv}`);
    return 1;
  }

  const { rpcServer, Keypair, xdr, Operation, Account } = sdk;
  const server = new rpcServer(options.rpcUrl, { allowHttp: options.rpcUrl.startsWith("http://") });

  const { sequence } = await server.getLatestLedger();
  const currentLedger = Number(sequence);
  const ledgerKeys = new Map();
  for (const entry of entries) {
    ledgerKeys.set(entryId(entry, xdr), xdr.LedgerKey.fromXDR(entryId(entry, xdr), "base64"));
  }

  let states;
  try {
    states = await readLiveUntil(server, entries, xdr);
  } catch (error) {
    console.error(`Unable to read live-until ledgers: ${error.message}`);
    return 1;
  }

  const reports = states.map((state) =>
    describe(state.entry, state.liveUntilLedgerSeq, currentLedger, options.thresholdLedgers),
  );

  for (const report of reports) {
    const remaining = report.remainingLedgers === null ? "archived" : `${report.remainingLedgers} ledgers`;
    const fee = report.action === "extend" || report.action === "archived"
      ? estimateFee(options.baseFee, 1)
      : 0;
    console.log(
      `${report.action.padEnd(7)} ${report.label} type=${report.type} liveUntil=${report.liveUntilLedgerSeq ?? "none"} remaining=${remaining} estFee=${fee}`,
    );
  }

  if (options.dryRun) {
    const total = reports.filter((r) => r.action !== "skip").length;
    const fee = reports.reduce(
      (sum, r) => sum + (r.action === "skip" ? 0 : estimateFee(options.baseFee, 1)),
      0,
    );
    console.log(`DRY RUN: ${total} entries would be touched; estimated total fee=${fee} stroops.`);
    return 0;
  }

  const signer = Keypair.fromSecret(secret);
  const account = await server.getAccount(signer.publicKey());
  const source = new Account(signer.publicKey(), account.sequenceNumber());
  const targetLedger = currentLedger + options.targetTtlLedgers;

  const archived = states.filter((state) => state.archived);
  if (archived.length > 0 && !options.restoreArchived) {
    console.error(`${archived.length} archived entries skipped; pass --restore-archived to restore them.`);
  }
  if (archived.length > 0 && options.restoreArchived) {
    for (const batch of chunk(archived, options.batchSize)) {
      const keys = batch.map((state) => ledgerKeys.get(entryId(state.entry, xdr)));
      try {
        const result = await submitFootprintBatch(
          server,
          keys,
          Operation.restoreFootprint({}),
          sdk,
          options,
          signer,
          source,
        );
        source.incrementSequenceNumber();
        console.log(`RESTORE ok batch=${batch.length} tx=${result.hash}`);
      } catch (error) {
        for (const state of batch) console.error(`RESTORE fail ${state.entry.label}: ${error.message}`);
      }
    }
  }

  const toExtend = states.filter(
    (state) => !state.archived && needsExtension(state.liveUntilLedgerSeq, currentLedger, options.thresholdLedgers),
  );
  for (const batch of chunk(toExtend, options.batchSize)) {
    const keys = batch.map((state) => ledgerKeys.get(entryId(state.entry, xdr)));
    try {
      const result = await submitFootprintBatch(
        server,
        keys,
        Operation.extendFootprintTtl({ extendTo: targetLedger }),
        sdk,
        options,
        signer,
        source,
      );
      source.incrementSequenceNumber();
      console.log(`EXTEND ok batch=${batch.length} target=${targetLedger} tx=${result.hash}`);
    } catch (error) {
      for (const state of batch) console.error(`EXTEND fail ${state.entry.label}: ${error.message}`);
    }
  }

  const touched = archived.length + toExtend.length;
  if (touched === 0) console.log("No entries needed extension; nothing submitted.");
  return 0;
}

const isMain =
  process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
  main().then(
    (code) => process.exit(code),
    (error) => {
      console.error(`extend-storage-ttl crashed: ${error.message}`);
      process.exit(1);
    },
  );
}
