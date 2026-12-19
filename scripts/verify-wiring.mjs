#!/usr/bin/env node
/**
 * Checks that a deployed creator-keys contract is wired as its manifest says (#1407).
 *
 *   node scripts/verify-wiring.mjs --contract-id <C...> --network <testnet|mainnet> \
 *       [--manifest creator-keys/wiring.manifest.json]
 *
 * Each manifest entry names a read-only getter. The script reads it with
 * `stellar contract invoke --send=no` (no signing key needed), compares it with the
 * address in the environment variable named by `expected_env`, and prints every mismatch
 * with contract, key, expected and actual values. It exits 1 on any mismatch and on any
 * unset address the manifest marks as required.
 *
 * Run it before and after an upgrade. It needs the `stellar` CLI on PATH (or STELLAR_BIN).
 */

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

/**
 * Compares one manifest entry with its actual value.
 * @returns {null | { contract: string, key: string, expected: string | null, actual: string | null, reason: string }}
 */
export function checkEntry({ contract, entry, expected, actual }) {
  const key = entry.getter;
  if (actual === null || actual === undefined || actual === '') {
    if (entry.required) return { contract, key, expected: expected ?? null, actual: null, reason: 'unset' };
    return null;
  }
  if (expected === undefined || expected === null || expected === '') {
    return { contract, key, expected: null, actual, reason: 'no expected value in the environment' };
  }
  if (expected !== actual) {
    return { contract, key, expected, actual, reason: 'mismatch' };
  }
  return null;
}

/** Reads one getter. Returns the address string, or null when the contract reports None. */
export function readGetter({ contractId, network, getter, run = execFileSync }) {
  const bin = process.env.STELLAR_BIN ?? 'stellar';
  const out = run(
    bin,
    ['contract', 'invoke', '--id', contractId, '--network', network, '--send=no', '--', getter],
    { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] },
  );
  const text = String(out).trim().replace(/^"|"$/g, '');
  return text === 'null' || text === '' ? null : text;
}

function main(argv) {
  const arg = (name, fallback) => {
    const i = argv.indexOf(name);
    return i >= 0 ? argv[i + 1] : fallback;
  };
  const contractId = arg('--contract-id');
  const network = arg('--network');
  const manifestPath = resolve(arg('--manifest', 'creator-keys/wiring.manifest.json'));
  if (!contractId || !network) {
    console.error('usage: verify-wiring.mjs --contract-id <C...> --network <name> [--manifest <path>]');
    return 2;
  }

  const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
  const failures = [];
  for (const entry of manifest.entries) {
    let actual;
    try {
      actual = readGetter({ contractId, network, getter: entry.getter });
    } catch (error) {
      failures.push({
        contract: manifest.contract,
        key: entry.getter,
        expected: process.env[entry.expected_env] ?? null,
        actual: null,
        reason: `read failed: ${String(error.message ?? error).split('\n')[0]}`,
      });
      continue;
    }
    const failure = checkEntry({
      contract: manifest.contract,
      entry,
      expected: process.env[entry.expected_env],
      actual,
    });
    if (failure) failures.push(failure);
  }

  if (failures.length === 0) {
    console.log(`OK: ${manifest.entries.length} wiring entries match for ${contractId} on ${network}.`);
    return 0;
  }
  for (const f of failures) {
    console.error(
      `FAIL ${f.contract} ${f.key}: ${f.reason} (expected ${f.expected ?? '<unset>'}, actual ${f.actual ?? '<unset>'})`,
    );
  }
  return 1;
}

if (process.argv[1] && process.argv[1].endsWith('verify-wiring.mjs')) {
  process.exitCode = main(process.argv.slice(2));
}
