#!/usr/bin/env node

// Post-deployment smoke test for testnet releases (#1408).
// Reads the deployment artifact, funds temporary accounts with Friendbot,
// exercises the core creator flows, and reports PASS/FAIL per step with the
// transaction hash. Secrets come from env vars and are never printed.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const MAINNET_PATTERN = /main\s*net|pub(lic)?\s*net/i;

const USAGE = `Usage: node scripts/testnet-smoke.mjs --artifact <path> [options]

Options:
  --artifact <path>          Deployment artifact JSON (required)
  --rpc-url <url>            RPC endpoint (default: artifact.rpcUrl or testnet)
  --network-passphrase <p>   Network passphrase (default: artifact.networkPassphrase or Stellar testnet)
  --friendbot <url>          Friendbot endpoint (default: https://friendbot.stellar.org)
  --admin-secret-env <name>  Env var with the protocol admin secret (default: SMOKE_ADMIN_SECRET)
  --help                     Show this help

The script refuses to run against mainnet. Temporary accounts are funded via
Friendbot; no secret key is accepted on the command line or printed.
`;

export function parseArgs(argv) {
  const options = {
    rpcUrl: null,
    networkPassphrase: null,
    friendbot: "https://friendbot.stellar.org",
    adminSecretEnv: "SMOKE_ADMIN_SECRET",
    artifact: null,
    help: false,
  };
  const valueArgs = {
    "--artifact": "artifact",
    "--rpc-url": "rpcUrl",
    "--network-passphrase": "networkPassphrase",
    "--friendbot": "friendbot",
    "--admin-secret-env": "adminSecretEnv",
  };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--help") {
      options.help = true;
    } else if (arg in valueArgs) {
      const value = argv[++i];
      if (!value || value.startsWith("--")) throw new Error(`${arg} requires a value`);
      options[valueArgs[arg]] = value;
    } else {
      throw new Error(`unknown argument: ${arg}`);
    }
  }
  if (!options.help && !options.artifact) throw new Error("missing required argument: --artifact");
  return options;
}

export function isMainnet(...values) {
  return values.some(
    (value) =>
      typeof value === "string" &&
      (MAINNET_PATTERN.test(value) || value === "Public Global Stellar Network ; September 2015"),
  );
}

export function extractContractId(artifact) {
  const id = artifact?.contractIds?.creatorKeys ?? artifact?.contractId ?? artifact?.contracts?.creatorKeys;
  if (typeof id !== "string" || !id.startsWith("C")) {
    throw new Error("artifact must define a creator-keys contract id starting with 'C'");
  }
  return id;
}

async function loadSdk() {
  try {
    const stellar = await import("@stellar/stellar-sdk");
    const contract = await import("@stellar/stellar-sdk/contract");
    return { ...stellar, contract };
  } catch {
    throw new Error(
      'Missing dependency: install @stellar/stellar-sdk (for example: npm install @stellar/stellar-sdk) before running this script.',
    );
  }
}

function unwrap(result) {
  if (result && result.constructor?.name === "Err") {
    throw new Error(`contract returned error: ${JSON.stringify(result.error)}`);
  }
  if (result && result.constructor?.name === "Ok") return result.value;
  return result;
}

export function hasEventName(events, name) {
  return events.some((event) => {
    const topics = event.topics ?? [];
    return topics.some((topic) => topic === name || String(topic) === name);
  });
}

function decodeEvents(resultMetaXdr, xdr, scValToNative) {
  if (!resultMetaXdr) return [];
  try {
    const meta = xdr.TransactionMeta.fromXDR(resultMetaXdr, "base64");
    const name = meta.switch().name;
    const variant = name === "txMetaV4" ? meta.v4() : name === "txMetaV3" ? meta.v3() : null;
    const events = variant?.sorobanMeta?.()?.events?.() ?? [];
    return events
      .map((diagnostic) => {
        const event = typeof diagnostic.event === "function" ? diagnostic.event() : diagnostic.event;
        const body = event?.body?.()?.v0?.();
        if (!body) return null;
        return {
          topics: (body.topics() ?? []).map((topic) => scValToNative(topic)),
          value: scValToNative(body.data()),
        };
      })
      .filter(Boolean);
  } catch {
    return [];
  }
}

function short(address) {
  return `${address.slice(0, 6)}...${address.slice(-4)}`;
}

class SmokeRun {
  constructor() {
    this.failures = 0;
  }

  async step(name, fn) {
    try {
      const detail = await fn();
      const hash = detail?.hash ? ` tx=${detail.hash}` : "";
      const note = detail?.note ? ` (${detail.note})` : "";
      console.log(`PASS ${name}${hash}${note}`);
      return detail ?? {};
    } catch (error) {
      this.failures += 1;
      console.error(`FAIL ${name}: ${error.message}`);
      return null;
    }
  }
}

async function fundAccount(friendbot, keypair) {
  const url = `${friendbot}?addr=${encodeURIComponent(keypair.publicKey())}`;
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`Friendbot funding failed with HTTP ${response.status}`);
  }
  const body = await response.json().catch(() => ({}));
  return { hash: body.hash ?? body.tx_hash ?? null };
}

async function makeClient(sdk, options, contractId, keypair, passphrase) {
  const signer = sdk.contract.basicNodeSigner(keypair, passphrase);
  return sdk.contract.Client.from({
    contractId,
    rpcUrl: options.rpcUrl,
    networkPassphrase: passphrase,
    publicKey: keypair.publicKey(),
    signer,
    allowHttp: options.rpcUrl.startsWith("http://"),
  });
}

async function invoke(sdk, client, method, args) {
  const assembled = await client[method](args);
  const sent = await assembled.signAndSend();
  const hash = sent.sendTransactionResponse?.hash;
  const events = decodeEvents(
    sent.getTransactionResponse?.resultMetaXdr,
    sdk.xdr,
    sdk.scValToNative,
  );
  return { result: unwrap(sent.result), hash, events };
}

export async function main(argv = process.argv.slice(2)) {
  let options;
  try {
    options = parseArgs(argv);
  } catch (error) {
    console.error(error.message);
    return 2;
  }
  if (options.help) {
    process.stdout.write(USAGE);
    return 0;
  }

  let artifact;
  try {
    artifact = JSON.parse(await readFile(path.resolve(options.artifact), "utf8"));
  } catch (error) {
    console.error(`Unable to read artifact: ${error.message}`);
    return 1;
  }

  const passphrase = options.networkPassphrase ?? artifact.networkPassphrase ?? "Test Network ; September 2015";
  const rpcUrl = options.rpcUrl ?? artifact.rpcUrl ?? "https://soroban-testnet.stellar.org";
  const networkLabel = artifact.network ?? passphrase;

  if (isMainnet(passphrase, rpcUrl, networkLabel, artifact.network)) {
    console.error("REFUSED: this smoke test must never run against mainnet.");
    return 2;
  }

  const sdk = await loadSdk().catch((error) => {
    console.error(error.message);
    return null;
  });
  if (!sdk) return 1;
  const adminSecret = process.env[options.adminSecretEnv];
  if (!adminSecret) {
    console.error(`Missing ${options.adminSecretEnv}: the protocol admin secret is required for pause/unpause.`);
    return 1;
  }

  const { Keypair } = sdk;
  const admin = Keypair.fromSecret(adminSecret);
  const creator = Keypair.random();
  const buyer = Keypair.random();
  const recipient = Keypair.random();

  let contractId;
  try {
    contractId = extractContractId(artifact);
  } catch (error) {
    console.error(error.message);
    return 1;
  }

  const run = new SmokeRun();
  console.log(`Network: ${networkLabel} | contract: ${short(contractId)}`);

  await run.step("fund temporary test accounts", async () => {
    const funded = await Promise.all(
      [creator, buyer, recipient].map((kp) => fundAccount(options.friendbot, kp)),
    );
    const hash = funded.map((f) => f.hash).find(Boolean) ?? null;
    return { hash, note: "3 accounts funded via Friendbot" };
  });

  const creatorClient = await makeClient(sdk, options, contractId, creator, passphrase);
  const buyerClient = await makeClient(sdk, options, contractId, buyer, passphrase);
  const recipientClient = await makeClient(sdk, options, contractId, recipient, passphrase);
  const adminClient = await makeClient(sdk, options, contractId, admin, passphrase);

  const handle = `smoke${Date.now().toString().slice(-8)}`;

  await run.step("initialize", async () => {
    try {
      return await invoke(sdk, adminClient, "initialize", { admin: admin.publicKey(), fee_bps: 100 });
    } catch (error) {
      if (/already initialized|AlreadyInitialized/i.test(error.message)) {
        return { note: "already initialized" };
      }
      throw error;
    }
  });

  await run.step("register_creator", async () => {
    const result = await invoke(sdk, creatorClient, "register_creator", {
      params: { creator: creator.publicKey(), handle },
      locked_allocation: null,
      max_supply: null,
      max_keys_per_wallet: null,
      curve_preset: null,
      co_creator: null,
      whitelist: null,
    });
    const profile = unwrap(
      (await creatorClient.get_creator({ creator: creator.publicKey() })).result,
    );
    assert.equal(String(profile.handle), handle, "creator handle was not stored");
    assert.equal(Number(profile.supply ?? 0), 0, "new creator must start with zero supply");
    return result;
  });

  const feeRecipient = await run.step("get_creator_fee_recipient", async () => {
    const recipientAddress = unwrap(
      (await creatorClient.get_creator_fee_recipient({ creator: creator.publicKey() })).result,
    );
    assert.equal(String(recipientAddress), creator.publicKey(), "unexpected fee recipient");
    return { note: `fee recipient ${short(String(recipientAddress))}` };
  });
  if (!feeRecipient) return 1;

  let quotePayment = 20_000_000n;
  const quote = await run.step("get_buy_quote", async () => {
    const result = unwrap((await buyerClient.get_buy_quote({ creator: creator.publicKey() })).result);
    const price = BigInt(result?.price ?? 0);
    assert.ok(price > 0n, "quote price must be positive");
    const total = BigInt(result?.total_amount ?? 0);
    quotePayment = total > 0n ? total * 2n : price * 2n;
    return { note: `price=${price}` };
  });
  if (!quote) return 1;

  const payment = quotePayment;

  const bought = await run.step("buy", async () => {
    const result = await invoke(sdk, buyerClient, "buy", {
      key_id: creator.publicKey(),
      buyer: buyer.publicKey(),
      payment,
      max_price: null,
    });
    assert.ok(
      hasEventName(result.events, "buy"),
      "buy event missing from transaction metadata",
    );
    const balance = unwrap(
      (await buyerClient.get_balance({ creator: creator.publicKey(), wallet: buyer.publicKey() })).result,
    );
    assert.equal(Number(balance), 1, "buyer must hold one key after buy");
    return result;
  });
  if (!bought) return 1;

  const transferred = await run.step("transfer_keys", async () => {
    const result = await invoke(sdk, buyerClient, "transfer_keys", {
      creator: creator.publicKey(),
      from: buyer.publicKey(),
      to: recipient.publicKey(),
      amount: 1,
    });
    assert.ok(hasEventName(result.events, "transfer"), "transfer event missing");
    const buyerBalance = unwrap(
      (await buyerClient.get_balance({ creator: creator.publicKey(), wallet: buyer.publicKey() })).result,
    );
    const recipientBalance = unwrap(
      (await recipientClient.get_balance({ creator: creator.publicKey(), wallet: recipient.publicKey() })).result,
    );
    assert.equal(Number(buyerBalance), 0, "buyer balance must be zero after transfer");
    assert.equal(Number(recipientBalance), 1, "recipient balance must be one after transfer");
    return result;
  });
  if (!transferred) return 1;

  const sold = await run.step("sell", async () => {
    const result = await invoke(sdk, recipientClient, "sell", {
      key_id: creator.publicKey(),
      seller: recipient.publicKey(),
      min_proceeds: null,
    });
    assert.ok(hasEventName(result.events, "sell"), "sell event missing");
    const balance = unwrap(
      (await recipientClient.get_balance({ creator: creator.publicKey(), wallet: recipient.publicKey() })).result,
    );
    assert.equal(Number(balance), 0, "recipient balance must be zero after sell");
    return result;
  });
  if (!sold) return 1;

  const paused = await run.step("pause", async () => {
    const result = await invoke(sdk, adminClient, "pause", { admin: admin.publicKey() });
    assert.ok(hasEventName(result.events, "pause"), "pause event missing");
    const isPaused = unwrap((await adminClient.is_paused({})).result);
    assert.equal(Boolean(isPaused), true, "protocol must report paused");
    return result;
  });
  if (!paused) return 1;

  const unpaused = await run.step("unpause", async () => {
    const result = await invoke(sdk, adminClient, "unpause", { admin: admin.publicKey() });
    assert.ok(hasEventName(result.events, "unpause"), "unpause event missing");
    const isPaused = unwrap((await adminClient.is_paused({})).result);
    assert.equal(Boolean(isPaused), false, "protocol must report unpaused");
    return result;
  });
  if (!unpaused) return 1;

  if (run.failures > 0) {
    console.error(`${run.failures} smoke step(s) failed.`);
    return 1;
  }
  console.log("All smoke steps passed.");
  return 0;
}

const isMain =
  process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
  main().then(
    (code) => process.exit(code),
    (error) => {
      console.error(`smoke test crashed: ${error.message}`);
      process.exit(1);
    },
  );
}
