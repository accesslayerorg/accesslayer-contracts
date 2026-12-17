#!/usr/bin/env python3
"""Generate and validate the stable numeric contract error catalog.

The Rust #[contracterror] enums are the ABI source of truth. This script
creates a deterministic JSON catalog and matching Markdown reference. CI runs
--check so a renamed, omitted, reused, or renumbered error fails immediately.
Only the standard library is used.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / "docs" / "error-catalog.json"
MARKDOWN = ROOT / "docs" / "error-codes.md"
CRATES = ("creator-keys", "creator-keys-factory")


def split_words(name: str) -> str:
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", " ", name).lower()


def wording(name: str) -> tuple[str, str]:
    """Return stable caller-facing meaning and general recovery guidance."""
    words = split_words(name)
    if "unauthorized" in words or "not approved" in words:
        return (
            "The caller does not satisfy this entrypoint's authorization policy.",
            "Retry with the required authorized address and include its Soroban authorization.",
        )
    if "overflow" in words:
        return (
            "The requested arithmetic or accumulated value exceeds the supported range.",
            "Reduce the amount or operation size; do not retry the same values unchanged.",
        )
    if "insufficient" in words:
        return (
            f"The available {words.removeprefix('insufficient ').removeprefix('insufficient')} is below the required amount."
            if words.startswith("insufficient ")
            else f"The request has insufficient {words}.",
            "Provide the missing balance or reduce the requested amount, then refresh any quote.",
        )
    if "not registered" in words:
        return (
            "The referenced creator or record is not registered.",
            "Register the referenced creator or use an address with an existing registration.",
        )
    if "already registered" in words or "already initialised" in words:
        return (
            "This identity or contract has already been initialized and cannot be initialized again.",
            "Use the existing registration/instance instead of repeating initialization.",
        )
    if "zero" in words or "not positive" in words:
        return (
            "A value required to be positive or non-zero was zero or negative.",
            "Supply a positive, non-zero value within the entrypoint's documented bounds.",
        )
    if words.startswith("invalid ") or "invalid " in words:
        return (
            "An argument or configured value does not satisfy the contract's validation rules.",
            "Correct the invalid field using the entrypoint's documented range and format.",
        )
    if "paused" in words or "halted" in words:
        return (
            "The requested operation is unavailable while the contract or market is paused.",
            "Wait until an authorized operator resumes the relevant contract or market state.",
        )
    if "locked" in words or "timelock" in words or "period active" in words:
        return (
            "The requested operation is blocked by an active lock or time delay.",
            "Wait until the documented unlock ledger/time, then refresh the operation state.",
        )
    if "not found" in words or words.startswith("no "):
        return (
            f"The required contract state is absent ({words}).",
            "Create or locate the required state before retrying; do not retry unchanged.",
        )
    if "exceeded" in words or "too high" in words or "too long" in words:
        return (
            f"The request is above a supported contract limit ({words}).",
            "Reduce the value or batch size to the documented maximum and retry.",
        )
    if "too low" in words or "too short" in words:
        return (
            f"The request is below a supported contract minimum ({words}).",
            "Increase the value to the documented minimum and retry.",
        )
    if "already" in words or "duplicate" in words:
        return (
            f"The requested transition cannot be repeated ({words}).",
            "Read the current state and submit only a new, valid transition.",
        )
    return (
        f"The contract rejected the request because of the {words} condition.",
        "Check the named error and entrypoint preconditions, correct the request or state, then retry.",
    )


def scan_errors(root: Path = ROOT) -> list[dict[str, object]]:
    records: list[dict[str, object]] = []
    for crate in CRATES:
        source_root = root / crate / "src"
        for path in sorted(source_root.rglob("*.rs")):
            text = path.read_text(encoding="utf-8")
            cursor = 0
            while True:
                marker = text.find("#[contracterror", cursor)
                if marker < 0:
                    break
                enum_match = re.search(
                    r"pub\s+enum\s+(\w+)\s*\{([^}]*)\}", text[marker:]
                )
                if enum_match is None:
                    raise ValueError(f"contracterror without enum: {path}")
                enum_name, body = enum_match.groups()
                seen_codes: set[int] = set()
                seen_names: set[str] = set()
                variants = re.findall(r"^\s*(\w+)\s*=\s*(\d+)\s*,", body, re.M)
                if not variants:
                    raise ValueError(f"no explicit numeric variants in {path}::{enum_name}")
                for name, raw_code in variants:
                    code = int(raw_code)
                    if code in seen_codes:
                        raise ValueError(f"reused code {code} in {crate}::{enum_name}")
                    if name in seen_names:
                        raise ValueError(f"reused name {name} in {crate}::{enum_name}")
                    seen_codes.add(code)
                    seen_names.add(name)
                    meaning, recovery = wording(name)
                    records.append(
                        {
                            "crate": crate,
                            "enum": enum_name,
                            "code": code,
                            "name": name,
                            "meaning": meaning,
                            "recovery": recovery,
                            "source": path.relative_to(root).as_posix(),
                        }
                    )
                cursor = marker + enum_match.end()
    return sorted(records, key=lambda item: (item["crate"], item["enum"], item["code"]))


def catalog_payload(records: list[dict[str, object]]) -> str:
    return json.dumps(
        {"schema_version": 1, "errors": records}, indent=2, ensure_ascii=False
    ) + "\n"


def markdown(records: list[dict[str, object]]) -> str:
    lines = [
        "# Contract Error Codes",
        "",
        "<!-- Generated by `python3 tools/error_catalog.py --write`; do not edit by hand. -->",
        "",
        "This is the complete, machine-checked catalog of numeric `#[contracterror]` ABI values in the workspace. Codes are scoped by crate and enum; overlap between distinct enums is intentional. The Rust discriminants are authoritative, and existing codes must never be renumbered or reused. The checked machine-readable source is [error-catalog.json](error-catalog.json).",
        "",
        "## Caller-facing catalog",
        "",
        "| Crate | Error enum | Code | Name | Meaning | Recovery guidance |",
        "| --- | --- | ---: | --- | --- | --- |",
    ]
    for item in records:
        cells = [str(item[key]).replace("|", "\\|").replace("\n", " ") for key in (
            "crate", "enum", "code", "name", "meaning", "recovery"
        )]
        lines.append("| " + " | ".join(cells) + " |")
    lines.extend(
        [
            "",
            "## Non-numeric quote identifiers",
            "",
            "`creator-keys/src/quote_view_errors.rs` exposes string identifiers for read-only quote results. They are not `#[contracterror]` values and do not have Soroban numeric contract-error codes; clients should handle those strings separately from transaction reverts.",
            "",
            "## Conformance",
            "",
            "Run `python3 tools/error_catalog.py --check` to verify every numeric variant has exactly one catalog entry with the same crate, enum, code, and name. The check fails for omitted/extra variants, code reuse, and renumbering. Run `python3 tools/error_catalog.py --write` only when intentionally changing the ABI; review the catalog diff and preserve deployed codes.",
            "",
        ]
    )
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true", help="fail if generated files are stale")
    mode.add_argument("--write", action="store_true", help="write deterministic catalog and docs")
    args = parser.parse_args()

    records = scan_errors()
    generated = ((CATALOG, catalog_payload(records)), (MARKDOWN, markdown(records)))
    if args.write:
        for path, content in generated:
            path.write_text(content, encoding="utf-8")
        print(f"Updated {len(records)} numeric error entries.")
        return 0

    stale = [str(path.relative_to(ROOT)) for path, content in generated if not path.exists() or path.read_text(encoding="utf-8") != content]
    if stale:
        print("Error catalog is stale: " + ", ".join(stale), file=sys.stderr)
        print("Review ABI changes, then run: python3 tools/error_catalog.py --write", file=sys.stderr)
        return 1
    print(f"Validated {len(records)} numeric error entries across the workspace.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
