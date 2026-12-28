#!/usr/bin/env python3
"""Fail when unexpected files are committed at the repository root."""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ALLOWED_ROOT_FILES = {
    ".editorconfig",
    ".gitattributes",
    ".gitignore",
    "CHANGELOG.md",
    "CODE_OF_CONDUCT.md",
    "CONTRIBUTING.md",
    "Cargo.lock",
    "Cargo.toml",
    "Dockerfile",
    "ECONOMIC_CONSERVATION_MODEL.md",
    "LICENSE",
    "Makefile",
    "README.md",
    "SECURITY.md",
    "SUPPORT.md",
    "deny.toml",
    "rust-toolchain.toml",
}

unexpected = sorted(
    path.name
    for path in ROOT.iterdir()
    if path.is_file() and path.name not in ALLOWED_ROOT_FILES
)
if unexpected:
    raise SystemExit(
        "Unexpected root files (move docs to docs/ or remove): " + ", ".join(unexpected)
    )
print("Repository root contains only expected files.")
