#!/usr/bin/env python3
"""Find RustSec advisories in a cargo-audit report that have not been reviewed.

The weekly cargo-audit workflow (.github/workflows/cargo-audit.yml) runs
`cargo audit --json` against Cargo.lock and passes the report here. An
advisory counts as reviewed when deny.toml [advisories].ignore lists it with
a reason and an unexpired expiry date; yanked crates are reviewed by a
`crate = "name@version"` entry. Everything else is new.

Outputs:
  --issue-body FILE   Markdown body for the tracking issue (always written).
  --new-json FILE     The new advisories as a JSON list.
  $GITHUB_OUTPUT      new_count=<n> and fingerprint=<hash of the new set>,
                      when the variable is set.

Exits 0 after writing the outputs; the workflow decides whether to fail.
Exits 2 when the report cannot be read, so a broken audit run is visible.

Standard library only (Python 3.11+ for tomllib).
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import sys
import tomllib
from dataclasses import asdict, dataclass
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
ISSUE_MARKER = "<!-- cargo-audit-tracker -->"


@dataclass(frozen=True)
class Advisory:
    key: str
    kind: str
    package: str
    version: str
    title: str
    url: str


def reviewed_keys(deny_text: str, today: dt.date) -> set[str]:
    config = tomllib.loads(deny_text)
    keys: set[str] = set()
    for entry in config.get("advisories", {}).get("ignore", []):
        if not isinstance(entry, dict) or not str(entry.get("reason", "")).strip():
            continue
        try:
            if dt.date.fromisoformat(entry.get("expiry", "")) < today:
                continue
        except ValueError:
            continue
        if entry.get("id"):
            keys.add(entry["id"])
        if entry.get("crate"):
            keys.add(f"yanked:{entry['crate']}")
    return keys


def parse_audit(report: dict) -> list[Advisory]:
    found: list[Advisory] = []

    def add(item: dict, kind: str) -> None:
        package = item.get("package") or {}
        advisory = item.get("advisory") or {}
        name, version = package.get("name", "?"), package.get("version", "?")
        if advisory.get("id"):
            key = advisory["id"]
        else:
            key = f"{kind}:{name}@{version}"
        found.append(
            Advisory(
                key=key,
                kind=kind,
                package=name,
                version=version,
                title=advisory.get("title") or kind,
                url=advisory.get("url") or (
                    f"https://rustsec.org/advisories/{key}" if advisory.get("id") else ""
                ),
            )
        )

    for item in (report.get("vulnerabilities") or {}).get("list", []):
        add(item, "vulnerability")
    for kind, items in (report.get("warnings") or {}).items():
        for item in items:
            add(item, item.get("kind") or kind)
    unique = {(a.key, a.package, a.version): a for a in found}
    return sorted(unique.values(), key=lambda a: (a.key, a.package, a.version))


def fingerprint(new: list[Advisory]) -> str:
    """A short hash of the new advisory set, so the issue only gets a comment when it changes."""
    return hashlib.sha256(
        "\n".join(f"{a.key}|{a.package}|{a.version}" for a in new).encode()
    ).hexdigest()[:16]


def issue_body(new: list[Advisory], run_url: str, today: dt.date) -> str:
    lines = [
        ISSUE_MARKER,
        f"<!-- cargo-audit-fingerprint: {fingerprint(new)} -->",
        f"The weekly `cargo audit` run on {today.isoformat()} found RustSec advisories "
        "that are not reviewed in `deny.toml`.",
        "",
        "| Advisory | Kind | Crate | Title |",
        "| --- | --- | --- | --- |",
    ]
    for a in new:
        ref = f"[{a.key}]({a.url})" if a.url else f"`{a.key}`"
        lines.append(f"| {ref} | {a.kind} | `{a.package} {a.version}` | {a.title} |")
    lines += [
        "",
        "Triage each one as described in `docs/static-analysis.md`: upgrade the "
        "dependency, or add a reviewed `[advisories].ignore` entry with a reason and "
        "an expiry date. This issue is updated by each weekly run; close it once the "
        "table is empty.",
    ]
    if run_url:
        lines += ["", f"Latest run and report artifact: {run_url}"]
    return "\n".join(lines) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--audit", type=Path, required=True)
    parser.add_argument("--deny", type=Path, default=REPO_ROOT / "deny.toml")
    parser.add_argument("--issue-body", type=Path, required=True)
    parser.add_argument("--new-json", type=Path)
    parser.add_argument("--run-url", default="")
    parser.add_argument("--today", type=dt.date.fromisoformat, default=dt.date.today())
    args = parser.parse_args(argv)

    try:
        advisories = parse_audit(json.loads(args.audit.read_text(encoding="utf-8")))
    except (OSError, ValueError, AttributeError) as err:
        print(f"::error title=cargo audit report missing::cannot read {args.audit}: {err}")
        return 2
    reviewed = reviewed_keys(args.deny.read_text(encoding="utf-8"), args.today)
    new = [a for a in advisories if a.key not in reviewed]

    args.issue_body.write_text(issue_body(new, args.run_url, args.today), encoding="utf-8")
    if args.new_json:
        args.new_json.write_text(
            json.dumps([asdict(a) for a in new], indent=2) + "\n", encoding="utf-8"
        )
    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as handle:
            handle.write(f"new_count={len(new)}\nfingerprint={fingerprint(new)}\n")

    print(f"{len(advisories)} advisories reported, {len(advisories) - len(new)} reviewed, {len(new)} new.")
    for a in new:
        print(f"::warning title=Unreviewed advisory {a.key}::{a.package} {a.version}: {a.title}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
