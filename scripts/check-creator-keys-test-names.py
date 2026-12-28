#!/usr/bin/env python3
"""Reject creator-keys test files named after issue numbers."""

from pathlib import Path
import re


ROOT = Path(__file__).resolve().parents[1]
PATTERN = re.compile(r"(?:^|/)test_issues?_[0-9][^/]*\.rs$")

violations = sorted(
    path.relative_to(ROOT).as_posix()
    for path in (ROOT / "creator-keys").rglob("*.rs")
    if PATTERN.search(path.relative_to(ROOT).as_posix())
)

if violations:
    raise SystemExit(
        "Issue-numbered creator-keys test files are not allowed:\n"
        + "\n".join(f"- {path}" for path in violations)
    )

print("creator-keys test filenames follow the feature-based convention.")
