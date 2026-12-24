#!/usr/bin/env python3
"""Turn cargo-deny JSON diagnostics into GitHub annotations and a summary.

The static-analysis workflow runs `cargo deny --format json check`, which
writes one JSON object per line to stderr, and passes that file here.
Each error diagnostic becomes a `::error` annotation and each warning a
`::warning`; a Markdown summary with the per-check counts is written to
--summary. The exit code is not changed here: the workflow keeps
cargo-deny's own exit status.

Usage:
    python3 scripts/static_analysis/deny_annotate.py --report cargo-deny.jsonl \
        [--summary cargo-deny.md]

Standard library only.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

# Diagnostics whose line numbers point into deny.toml rather than a manifest.
CONFIG_CODES = {
    "advisory-not-detected",
    "patched",
    "unmatched-skip",
    "unmatched-skip-root",
    "unused-allowed-license",
    "unmatched-license-exception",
    "unmatched-source",
    "expired",
}


def escape(value: str) -> str:
    return value.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")


def escape_property(value: str) -> str:
    return escape(value).replace(":", "%3A").replace(",", "%2C")


def parse(lines: list[str]) -> tuple[list[dict], dict]:
    diagnostics, totals = [], {}
    for raw in lines:
        raw = raw.strip()
        if not raw.startswith("{"):
            continue
        try:
            item = json.loads(raw)
        except json.JSONDecodeError:
            continue
        if item.get("type") == "diagnostic":
            diagnostics.append(item.get("fields", {}))
        elif item.get("type") == "summary":
            totals = item.get("fields", {})
    return diagnostics, totals


def annotation(diag: dict) -> str | None:
    severity = diag.get("severity")
    if severity not in {"error", "warning"}:
        return None
    code = diag.get("code", "")
    message = diag.get("message", "")
    labels = diag.get("labels") or []
    detail = "; ".join(
        f"{label.get('message')}: {label.get('span')}" for label in labels[:2] if label.get("span")
    )
    notes = " ".join(diag.get("notes") or [])
    text = " - ".join(part for part in (message, detail, notes) if part)
    where = ""
    if code in CONFIG_CODES and labels and labels[0].get("line"):
        where = f"file=deny.toml,line={labels[0]['line']},"
    return f"::{severity} {where}title={escape_property('cargo-deny ' + code)}::{escape(text)}"


def summary(diagnostics: list[dict], totals: dict) -> str:
    out = ["## cargo-deny", "", "| Check | Errors | Warnings |", "| --- | --- | --- |"]
    for check in ("advisories", "bans", "licenses", "sources"):
        counts = totals.get(check, {})
        out.append(f"| {check} | {counts.get('errors', 0)} | {counts.get('warnings', 0)} |")
    errors = [d for d in diagnostics if d.get("severity") == "error"]
    if errors:
        out += ["", "### Errors", ""]
        out += [f"- `{d.get('code')}`: {d.get('message')}" for d in errors]
    out += ["", "Policy: deny.toml. Triage: docs/static-analysis.md."]
    return "\n".join(out) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--summary", type=Path)
    args = parser.parse_args(argv)

    diagnostics, totals = parse(args.report.read_text(encoding="utf-8").splitlines())
    for diag in diagnostics:
        line = annotation(diag)
        if line:
            print(line)
    text = summary(diagnostics, totals)
    print(text)
    if args.summary:
        args.summary.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
