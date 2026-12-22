#!/usr/bin/env python3
"""Ensure every crate directory is tested or explicitly excluded."""

from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]
manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
raw_members = manifest["workspace"]["members"]
duplicates = sorted({m for m in raw_members if raw_members.count(m) > 1})
if duplicates:
    raise SystemExit("Duplicate workspace members:\n" + "\n".join(duplicates))
if raw_members != sorted(raw_members):
    raise SystemExit("Workspace members in Cargo.toml must be sorted alphabetically.")
raw_excluded = manifest["workspace"].get("exclude", [])
dup_excluded = sorted({e for e in raw_excluded if raw_excluded.count(e) > 1})
if dup_excluded:
    raise SystemExit("Duplicate workspace excludes:\n" + "\n".join(dup_excluded))
members = set(raw_members)
excluded = set(raw_excluded)
for member in raw_members:
    member_manifest = ROOT / member / "Cargo.toml"
    if member_manifest.exists():
        # tomllib rejects duplicate TOML keys within any table in member manifests.
        tomllib.loads(member_manifest.read_text(encoding="utf-8"))
crates = {
    str(path.parent.relative_to(ROOT)).replace("\\", "/")
    for path in ROOT.glob("*/Cargo.toml")
    if path.parent.name not in {"target", "examples"}
}
untracked = sorted(crates - members - excluded)
if untracked:
    raise SystemExit("Crates missing from workspace members/exclude:\n" + "\n".join(untracked))
print("All contract crates are workspace members or explicitly excluded.")
