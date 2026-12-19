import assert from "node:assert/strict";
import { test } from "node:test";
import {
  extractContractId,
  hasEventName,
  isMainnet,
  parseArgs,
} from "./testnet-smoke.mjs";

test("parses artifact argument and defaults", () => {
  const options = parseArgs(["--artifact", "deploy-testnet.json"]);
  assert.equal(options.artifact, "deploy-testnet.json");
  assert.equal(options.friendbot, "https://friendbot.stellar.org");
  assert.equal(options.adminSecretEnv, "SMOKE_ADMIN_SECRET");
  assert.equal(options.help, false);
});

test("rejects missing and unknown arguments", () => {
  assert.throws(() => parseArgs([]), /missing required argument/);
  assert.throws(() => parseArgs(["--artifact", "a.json", "--bogus"]), /unknown argument/);
  assert.throws(() => parseArgs(["--artifact"]), /requires a value/);
});

test("refuses mainnet by passphrase, URL, and artifact network", () => {
  const testnet = "Test Network ; September 2015";
  const mainnet = "Public Global Stellar Network ; September 2015";
  assert.equal(isMainnet(testnet, "https://soroban-testnet.stellar.org", "testnet"), false);
  assert.equal(isMainnet(mainnet), true);
  assert.equal(isMainnet(testnet, "https://mainnet.example/rpc"), true);
  assert.equal(isMainnet(testnet, "https://rpc.example", "mainnet"), true);
});

test("reads contract id from common artifact shapes", () => {
  assert.equal(extractContractId({ contractId: "CABC" }), "CABC");
  assert.equal(extractContractId({ contractIds: { creatorKeys: "CDEF" } }), "CDEF");
  assert.equal(extractContractId({ contracts: { creatorKeys: "CGHI" } }), "CGHI");
  assert.throws(() => extractContractId({}), /contract id/);
  assert.throws(() => extractContractId({ contractId: "GABC" }), /contract id/);
});

test("detects event names from decoded topics", () => {
  const events = [
    { topics: ["buy", "CABC", "GXYZ"], value: null },
    { topics: ["transfer", "CABC"], value: null },
  ];
  assert.equal(hasEventName(events, "buy"), true);
  assert.equal(hasEventName(events, "sell"), false);
});
