#!/usr/bin/env python3
"""Fail when a loop traverses a storage collection without a documented bound."""

from __future__ import annotations

import argparse
import re
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LET_STORAGE = re.compile(
    r"let\s+(?:mut\s+)?([A-Za-z_]\w*)[^;]*?"
    r"env\.storage\(\)\.(?:persistent|instance|temporary)\(\)\.get",
    re.DOTALL,
)
LOOP = re.compile(r"\bfor\s+(?:\([^)]*\)|[A-Za-z_]\w*)\s+in\s+([A-Za-z_]\w*)\.iter")
BOUND_COMMENT = re.compile(r"//\s*loop-bound:\s*\S")


def find_violations(source: Path) -> list[tuple[int, str]]:
    text = source.read_text(encoding="utf-8")
    storage_vars = set(LET_STORAGE.findall(text))
    violations = []
    for match in LOOP.finditer(text):
        var = match.group(1)
        if var not in storage_vars:
            continue
        line = text.count("\n", 0, match.start()) + 1
        preceding = text[max(0, match.start() - 200) : match.start()]
        if not BOUND_COMMENT.search(preceding.rstrip().splitlines()[-1]):
            violations.append((line, var))
    return violations


def scan(root: Path) -> list[tuple[Path, int, str]]:
    violations = []
    for source in sorted(root.glob("*/src/**/*.rs")):
        for line, var in find_violations(source):
            violations.append((source, line, var))
    return violations


def self_test() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        source = Path(tmp) / "lib.rs"
        source.write_text(
            "let holders: Vec<Address> = env.storage().persistent().get(&key).unwrap();\n"
            "for holder in holders.iter() {}\n",
            encoding="utf-8",
        )
        if not find_violations(source):
            raise AssertionError("unbounded storage loop was not detected")

        source.write_text(
            "let holders: Vec<Address> = env.storage().persistent().get(&key).unwrap();\n"
            "// loop-bound: MAX_HOLDERS\n"
            "for holder in holders.iter() {}\n",
            encoding="utf-8",
        )
        if find_violations(source):
            raise AssertionError("documented storage loop was rejected")
    print("unbounded-loop lint self-test passed")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        return self_test()

    violations = scan(args.root)
    if violations:
        for source, line, var in violations:
            print(f"{source}:{line}: storage loop over `{var}` lacks `// loop-bound:`")
        return 1
    print("unbounded-loop lint passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
