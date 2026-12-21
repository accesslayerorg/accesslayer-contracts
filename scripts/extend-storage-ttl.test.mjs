import assert from "node:assert/strict";
import { test } from "node:test";
import {
  chunk,
  estimateFee,
  needsExtension,
  parseArgs,
  parseEntriesManifest,
} from "./extend-storage-ttl.mjs";

const REQUIRED = ["--rpc-url", "https://rpc.example", "--network-passphrase", "testnet", "--entries", "entries.json"];

test("parses required args and defaults", () => {
  const options = parseArgs(REQUIRED);
  assert.equal(options.rpcUrl, "https://rpc.example");
  assert.equal(options.entriesPath, "entries.json");
  assert.equal(options.dryRun, false);
  assert.equal(options.restoreArchived, false);
  assert.equal(options.thresholdLedgers, 1_000);
  assert.equal(options.batchSize, 10);
  assert.equal(options.sourceSecretEnv, "SOURCE_SECRET");
});

test("parses flags and numeric overrides", () => {
  const options = parseArgs([
    ...REQUIRED,
    "--dry-run",
    "--restore-archived",
    "--threshold-ledgers", "250",
    "--batch-size", "25",
    "--source-secret-env", "TTL_FUNDING_SECRET",
  ]);
  assert.equal(options.dryRun, true);
  assert.equal(options.restoreArchived, true);
  assert.equal(options.thresholdLedgers, 250);
  assert.equal(options.batchSize, 25);
  assert.equal(options.sourceSecretEnv, "TTL_FUNDING_SECRET");
});

test("rejects missing, unknown, and invalid arguments", () => {
  assert.throws(() => parseArgs([]), /missing required argument/);
  assert.throws(() => parseArgs([...REQUIRED, "--bogus"]), /unknown argument/);
  assert.throws(() => parseArgs([...REQUIRED, "--batch-size", "0"]), /positive integer/);
  assert.throws(() => parseArgs([...REQUIRED, "--batch-size", "51"]), /<= 50/);
  assert.throws(() => parseArgs([...REQUIRED, "--rpc-url"]), /requires a value/);
});

test("validates the entries manifest without decoding XDR", () => {
  const entries = parseEntriesManifest(
    JSON.stringify({
      entries: [
        { contract: "CABC", key: "AAAAAA==", type: "persistent", label: "alice balance" },
        { contract: "CDEF", key: "BBBBAA==", type: "code" },
      ],
    }),
  );
  assert.equal(entries.length, 2);
  assert.equal(entries[0].label, "alice balance");
  assert.ok(entries[1].label.startsWith("code:"));
  assert.throws(() => parseEntriesManifest("[]"), /non-empty array/);
  assert.throws(
    () => parseEntriesManifest([{ contract: "CABC", key: "AAAAAA==", type: "temporary" }]),
    /type must be/,
  );
  assert.throws(
    () => parseEntriesManifest([{ contract: "", key: "AAAA", type: "instance" }]),
    /contract is required/,
  );
});

test("chunks entries into bounded batches", () => {
  assert.deepEqual(chunk([1, 2, 3, 4, 5], 2), [[1, 2], [3, 4], [5]]);
  assert.deepEqual(chunk([], 2), []);
  assert.throws(() => chunk([1], 0), /invalid batch size/);
});

test("extension decision is inclusive at the threshold", () => {
  assert.equal(needsExtension(1_100, 1_000, 100), true);
  assert.equal(needsExtension(1_101, 1_000, 100), false);
  assert.equal(needsExtension(900, 1_000, 100), true);
  assert.equal(needsExtension(undefined, 1_000, 100), false);
});

test("fee estimate covers the base fee plus one operation per batch", () => {
  assert.equal(estimateFee(100, 1), 200);
  assert.equal(estimateFee(100, 0), 100);
});
