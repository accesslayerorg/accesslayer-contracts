#!/usr/bin/env node
// Ratchets basis point literals (#1480).
//
// Contract code must express basis point shares through `common::bps`
// (`BPS_DENOMINATOR`, `MAX_BPS`, `bps_of`, `bps_of_ceil`, `is_valid_bps`) so a
// denominator can never drift or be missed. This check fails when a source file
// grows a new `10_000` literal beyond the reviewed baseline, and asks for the
// baseline to be refreshed when a file gets cleaner.
//
// Usage:
//   node scripts/check-bps-literals.mjs           # verify
//   node scripts/check-bps-literals.mjs --update  # refresh the baseline
//
// Test files are excluded: assertions and fixtures use `10_000` as ordinary
// data, and forcing them through the helpers would hurt readability without
// protecting any production path.

import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";

const ROOT = process.cwd();
const BASELINE_PATH = "scripts/bps-literal-baseline.json";
const SKIP_DIRS = new Set([".git", "target", "node_modules", "bindings"]);
const BPS_LITERAL = /(?<![\w.])10_000(?![\w.])/g;

// The shared definition lives in `common`; it is the one place allowed to spell
// the denominator out.
const DEFINITION_FILES = new Set(["common/src/bps.rs"]);

function isTestFile(rel) {
  return (
    rel.includes("/tests/") ||
    /(^|\/)(test|tests|mock|mocks)[^/]*\.rs$/.test(rel) ||
    /_test\.rs$/.test(rel) ||
    /(^|\/)test_[^/]*\.rs$/.test(rel)
  );
}

function walk(dir, files = []) {
  for (const entry of readdirSync(dir)) {
    if (SKIP_DIRS.has(entry)) continue;
    const full = join(dir, entry);
    const stat = statSync(full);
    if (stat.isDirectory()) {
      walk(full, files);
    } else if (entry.endsWith(".rs")) {
      files.push(full);
    }
  }
  return files;
}

function countLiterals(counts) {
  const result = {};
  for (const file of walk(ROOT)) {
    const rel = relative(ROOT, file).split(sep).join("/");
    if (DEFINITION_FILES.has(rel) || isTestFile(rel)) continue;

    const matches = readFileSync(file, "utf8").match(BPS_LITERAL);
    if (matches?.length) result[rel] = matches.length;
  }
  return result;
}

const counts = countLiterals();
const update = process.argv.includes("--update");

if (update) {
  writeFileSync(
    BASELINE_PATH,
    `${JSON.stringify({ total: Object.values(counts).reduce((a, b) => a + b, 0), files: counts }, null, 2)}\n`,
  );
  const total = Object.values(counts).reduce((a, b) => a + b, 0);
  console.log(`Updated ${BASELINE_PATH} with ${total} literal(s) across ${Object.keys(counts).length} file(s).`);
  process.exit(0);
}

const baseline = JSON.parse(readFileSync(BASELINE_PATH, "utf8")).files ?? {};
const added = [];
const improved = [];

for (const [rel, count] of Object.entries(counts)) {
  const allowed = baseline[rel] ?? 0;
  if (count > allowed) added.push(`${rel}: ${count} literal(s), baseline allows ${allowed}`);
}

for (const rel of Object.keys(baseline)) {
  if ((counts[rel] ?? 0) < baseline[rel]) {
    improved.push(`${rel}: ${counts[rel] ?? 0} literal(s), baseline records ${baseline[rel]}`);
  }
}

if (added.length) {
  console.error("New raw basis point literals found. Use `common::bps` helpers instead:\n");
  for (const line of added) console.error(`  - ${line}`);
  console.error("\nAllowed helpers: common::bps::{BPS_DENOMINATOR, MAX_BPS, bps_of, bps_of_ceil, is_valid_bps}.");
  process.exit(1);
}

if (improved.length) {
  console.error("These files now have fewer raw literals than the baseline. Run `node scripts/check-bps-literals.mjs --update` to lock in the gain:\n");
  for (const line of improved) console.error(`  - ${line}`);
  process.exit(1);
}

console.log(`Basis point literal baseline holds (${Object.keys(counts).length} file(s) tracked).`);
