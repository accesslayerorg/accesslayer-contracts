#!/usr/bin/env python3
"""Ensure every crate directory is tested or explicitly excluded."""

from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]
manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
members = set(manifest["workspace"]["members"])
excluded = set(manifest["workspace"].get("exclude", []))
crates = {
    str(path.parent.relative_to(ROOT)).replace("\\", "/")
    for path in ROOT.glob("*/Cargo.toml")
    if path.parent.name not in {"target", "examples"}
}
untracked = sorted(crates - members - excluded)
if untracked:
    raise SystemExit("Crates missing from workspace members/exclude:\n" + "\n".join(untracked))
print("All contract crates are workspace members or explicitly excluded.")
