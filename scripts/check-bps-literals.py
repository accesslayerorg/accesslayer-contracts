#!/usr/bin/env python3
"""Fail when production contract code spells the basis-point denominator inline.

The denominator lives in `common::bps::BPS_DENOMINATOR` and nowhere else. Every
rate in this workspace is expressed in basis points, so an inline `10_000` in
contract code is either a duplicated denominator or a number that is not a rate
at all; the first must move to the shared constant, the second must say so.

Two escape hatches, both deliberate:

* `allow-bps-literal: <reason>` on the line, for a `10_000` that is genuinely
  not a basis-point denominator (a quantity cap, a tier threshold, ...).
* files excluded below, for code that cannot depend on `common` (the Kani proof
  harness compiles `creator-keys/src/math.rs` with no dependencies) and for
  fixture crates.

Test code is out of scope: tests and fixtures may restate the number.
"""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# `10_000` but not `10_000_000`: the lookarounds keep a longer literal that
# merely starts with these digits out of the check.
LITERAL = re.compile(r"(?<![\d_])10_000(?![\d_])")
MARKER = "allow-bps-literal:"

# Crates that are not production contract code, or that cannot depend on
# `common` at all.
EXCLUDED_CRATES = {
    "examples",
    "test-utils",  # test fixtures
    "kani",  # proof harness: compiles creator-keys' modules dependency-free
}

# Files that production code shares with the dependency-free proof harness.
EXCLUDED_FILES = {
    "creator-keys/src/math.rs",
}


def workspace_members() -> list[str]:
    data = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    return [m for m in data["workspace"]["members"] if not m.startswith("examples/")]


def production_lines(path: Path) -> list[tuple[int, str]]:
    """Lines above the first top-level `#[cfg(test)]`, minus comments."""
    lines = path.read_text(encoding="utf-8", errors="ignore").splitlines()
    cut = len(lines)
    for index, line in enumerate(lines):
        if line.startswith("#[cfg(test)]"):
            cut = index
            break
    kept = []
    for index, line in enumerate(lines[:cut], start=1):
        stripped = line.strip()
        if stripped.startswith("//"):
            continue
        kept.append((index, line))
    return kept


def main() -> int:
    offenders: list[str] = []
    for member in workspace_members():
        if member in EXCLUDED_CRATES or Path(member).name in EXCLUDED_CRATES:
            continue
        for path in sorted((ROOT / member / "src").rglob("*.rs")):
            rel = path.relative_to(ROOT).as_posix()
            if rel in EXCLUDED_FILES:
                continue
            stem = path.stem
            if stem == "test" or stem.startswith("test_") or stem.endswith("_test"):
                continue
            for number, line in production_lines(path):
                if not LITERAL.search(line):
                    continue
                if MARKER in line:
                    continue
                offenders.append(f"{rel}:{number}: {line.strip()}")

    if offenders:
        print(
            "Inline basis-point denominators found in production code. Use\n"
            "`common::bps::BPS_DENOMINATOR` (or a `common::bps` helper), or mark a\n"
            "number that is not a rate with `allow-bps-literal: <reason>`.\n",
            file=sys.stderr,
        )
        print("\n".join(offenders), file=sys.stderr)
        return 1

    print("No inline basis-point denominators in production contract code.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
