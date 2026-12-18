#!/usr/bin/env node
// Fails when a direct token `.transfer(` call appears outside `common`.
//
// Every token movement in contract code must go through
// `common::transfer_exact` so short-delivering or fee-on-transfer tokens are
// rejected instead of silently underpaying. The allowlist below contains only
// reviewed test and mock-token code.

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, sep } from "node:path";

const ROOT = process.cwd();
const SKIP_DIRS = new Set([".git", "target", "node_modules", "bindings"]);

// Files that may contain direct `.transfer(` calls. Each entry needs a reason.
const ALLOWLIST = new Map([
  ["test-utils/src/lib.rs", "MockToken contract implementation used only by tests."],
  [
    "creator-keys/tests/auth_trees.rs",
    "Integration test setup and mock token implementation.",
  ],
  [
    "creator-keys/src/test_issues_1072_1186_1250_1251.rs",
    "Unit test setup for the key dividend snapshot.",
  ],
]);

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

const violations = [];

for (const file of walk(ROOT)) {
  const rel = relative(ROOT, file).split(sep).join("/");
  if (rel.startsWith("common/src/")) continue;

  const lines = readFileSync(file, "utf8").split(/\r?\n/);
  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    const trimmed = line.trimStart();
    if (trimmed.startsWith("//")) continue;
    if (!/\.transfer\(/.test(line)) continue;
    if (ALLOWLIST.has(rel)) continue;
    violations.push(`${rel}:${i + 1}: ${line.trim()}`);
  }
}

if (violations.length > 0) {
  console.error(
    "Direct token .transfer( calls found outside common. Use common::transfer_exact instead:",
  );
  for (const violation of violations) {
    console.error(`  ${violation}`);
  }
  process.exit(1);
}

console.log("No unreviewed direct token .transfer( calls outside common.");
