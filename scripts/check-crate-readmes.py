#!/usr/bin/env python3
"""Fail when a workspace contract crate has no contributor README."""

from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]
workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
excluded = {"common", "test-utils"}
missing = []
for member in workspace["members"]:
    path = ROOT / member
    if (path.is_dir() and (path / "Cargo.toml").exists()
            and member not in excluded and not member.startswith("examples/")):
        if not (path / "README.md").exists():
            missing.append(member)
if missing:
    raise SystemExit("Missing crate READMEs:\n" + "\n".join(missing))
print("All contract workspace entries have READMEs.")
