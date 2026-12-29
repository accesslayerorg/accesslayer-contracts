#!/usr/bin/env python3
"""Verify the repository test snapshot policy.

1. No disposable `test_snapshots/` files may be tracked in git.
2. Every file listed in `golden_snapshots/MANIFEST.sha256` must exist and match
   its recorded SHA-256 digest.
3. No unlisted `.json` files may exist under `golden_snapshots/`.
"""

from __future__ import annotations

import hashlib
import pathlib
import subprocess
import sys


ROOT = pathlib.Path(__file__).resolve().parent.parent
GOLDEN_DIR = ROOT / "golden_snapshots"
MANIFEST = GOLDEN_DIR / "MANIFEST.sha256"


def check_no_tracked_disposable_snapshots() -> list[str]:
    result = subprocess.run(
        ["git", "ls-files", "*test_snapshots*"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    tracked = [line.strip() for line in result.stdout.splitlines() if line.strip()]
    return tracked


def sha256_file(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def main() -> int:
    errors: list[str] = []

    tracked = check_no_tracked_disposable_snapshots()
    if tracked:
        errors.append(
            f"Found {len(tracked)} tracked file(s) under test_snapshots/ "
            f"(first: {tracked[0]}). Disposable test_snapshots must not be committed."
        )

    if not MANIFEST.exists():
        errors.append(f"Missing golden snapshot manifest: {MANIFEST}")
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1

    manifest_entries: dict[str, str] = {}
    for lineno, raw in enumerate(MANIFEST.read_text().splitlines(), start=1):
        line = raw.strip()
        if not line:
            continue
        parts = line.split(None, 1)
        if len(parts) != 2:
            errors.append(f"Malformed line {lineno} in {MANIFEST}: {raw!r}")
            continue
        digest, rel_path = parts
        manifest_entries[rel_path] = digest

    for rel_path, expected_digest in sorted(manifest_entries.items()):
        target = GOLDEN_DIR / rel_path
        if not target.is_file():
            errors.append(f"Missing golden snapshot listed in manifest: {rel_path}")
            continue
        actual_digest = sha256_file(target)
        if actual_digest != expected_digest:
            errors.append(
                f"Golden snapshot {rel_path} changed unexpectedly "
                f"(expected {expected_digest}, got {actual_digest}). "
                "If intentional, update golden_snapshots/MANIFEST.sha256 and document why."
            )

    actual_json_files = {
        p.relative_to(GOLDEN_DIR).as_posix()
        for p in GOLDEN_DIR.rglob("*.json")
    }
    unlisted = sorted(actual_json_files - set(manifest_entries.keys()))
    for rel_path in unlisted:
        errors.append(
            f"Unlisted golden snapshot {rel_path} in golden_snapshots/ "
            "(add it to golden_snapshots/MANIFEST.sha256 and docs/test-snapshot-policy.md)."
        )

    if errors:
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1

    print(f"Snapshot policy OK ({len(manifest_entries)} golden snapshot(s) verified).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
