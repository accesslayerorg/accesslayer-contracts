#!/usr/bin/env node

import { readdir, readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(scriptDir, "..");
const invariantsPath = path.join(repoRoot, "docs", "invariants.md");

const SKIPPED_DIRS = new Set([".git", "target", "node_modules", ".soroban"]);
const ID_PATTERN = /INV-[A-Z]+-\d{3}/g;

function normalize(value) {
  return value.toLowerCase().replace(/[-_]/g, "");
}

async function collectRustFiles(dir) {
  const entries = await readdir(dir, { withFileTypes: true });
  const files = [];

  for (const entry of entries) {
    const fullPath = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (SKIPPED_DIRS.has(entry.name)) {
        continue;
      }
      files.push(...(await collectRustFiles(fullPath)));
    } else if (entry.isFile() && entry.name.endsWith(".rs")) {
      files.push(fullPath);
    }
  }

  return files;
}

function isTestFile(contents) {
  return contents.includes("#[test]") || contents.includes("#[cfg(test)]");
}

async function main() {
  let doc;
  try {
    doc = await readFile(invariantsPath, "utf8");
  } catch (error) {
    console.error(`Unable to read ${path.relative(repoRoot, invariantsPath)}: ${error.message}`);
    process.exit(1);
  }

  const invariantIds = Array.from(new Set(doc.match(ID_PATTERN) ?? [])).sort();
  if (invariantIds.length === 0) {
    console.error("No invariant IDs found in docs/invariants.md.");
    process.exit(1);
  }

  const rustFiles = await collectRustFiles(repoRoot);
  const testCorpus = [];

  for (const file of rustFiles) {
    const contents = await readFile(file, "utf8");
    if (isTestFile(contents)) {
      testCorpus.push(normalize(contents));
    }
  }

  const missing = invariantIds.filter((id) => {
    const needle = normalize(id);
    return !testCorpus.some((contents) => contents.includes(needle));
  });

  if (missing.length > 0) {
    console.error("Invariant coverage check failed. The following invariants have no referencing test:");
    for (const id of missing) {
      console.error(`  - ${id}`);
    }
    console.error("");
    console.error("Add the invariant ID to a test description in the test suite, for example:");
    console.error("  // Invariant: INV-XXX-000 (short statement)");
    console.error("or include it in the test name using hyphens or underscores.");
    process.exit(1);
  }

  console.log(`Invariant coverage check passed: ${invariantIds.length} invariant IDs are referenced by tests.`);
}

main().catch((error) => {
  console.error(`Invariant coverage check crashed: ${error.message}`);
  process.exit(1);
});
