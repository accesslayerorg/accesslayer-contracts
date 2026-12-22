#!/usr/bin/env python3
"""Verify every public CreatorKeysContract entrypoint is listed in tests/auth_matrix.rs."""

from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
SRC_DIR = ROOT / "creator-keys" / "src"
MATRIX_FILE = ROOT / "creator-keys" / "tests" / "auth_matrix.rs"


def extract_contract_pub_fns(src_dir: Path) -> set[str]:
    found: set[str] = set()
    for path in sorted(src_dir.glob("*.rs")):
        if path.name.startswith("test"):
            continue
        text = path.read_text(encoding="utf-8")
        for m in re.finditer(
            r"#\[contractimpl\]\s*(?:pub\s+)?impl\s+CreatorKeysContract\s*\{", text
        ):
            start = m.end()
            depth = 1
            i = start
            while i < len(text) and depth > 0:
                if text[i] == "{":
                    depth += 1
                elif text[i] == "}":
                    depth -= 1
                i += 1
            block = text[start : i - 1]
            for fn_match in re.finditer(r"pub\s+fn\s+([A-Za-z0-9_]+)\s*\(", block):
                found.add(fn_match.group(1))
    return found


def extract_matrix_entries(matrix_file: Path) -> set[str]:
    text = matrix_file.read_text(encoding="utf-8")
    names = set(re.findall(r'name:\s*"([A-Za-z0-9_]+)"', text))
    ro_match = re.search(
        r"const\s+READ_ONLY_ENTRYPOINTS\s*:\s*&\[&str\]\s*=\s*&\[(.*?)\];",
        text,
        re.DOTALL,
    )
    if ro_match:
        names.update(re.findall(r'"([A-Za-z0-9_]+)"', ro_match.group(1)))
    return names


def main() -> int:
    if not MATRIX_FILE.exists():
        print(f"Missing authorization matrix file: {MATRIX_FILE}", file=sys.stderr)
        return 1

    discovered = extract_contract_pub_fns(SRC_DIR)
    registered = extract_matrix_entries(MATRIX_FILE)

    missing = sorted(discovered - registered)
    stale = sorted(registered - discovered)

    if missing:
        print(
            "Authorization matrix coverage check failed. "
            "Public CreatorKeysContract entrypoints missing from creator-keys/tests/auth_matrix.rs:",
            file=sys.stderr,
        )
        for name in missing:
            print(f"  - {name}", file=sys.stderr)
        return 1

    if stale:
        print(
            "Authorization matrix contains stale entries not present in CreatorKeysContract:",
            file=sys.stderr,
        )
        for name in stale:
            print(f"  - {name}", file=sys.stderr)
        return 1

    matrix_text = MATRIX_FILE.read_text(encoding="utf-8")
    empty_reasons = re.findall(r'name:\s*"([A-Za-z0-9_]+)"[^}]*Role::Anyone\(\s*""\s*\)', matrix_text)
    if empty_reasons:
        print(
            "Permissionless Role::Anyone entries must provide a non-empty reason:",
            file=sys.stderr,
        )
        for name in empty_reasons:
            print(f"  - {name}", file=sys.stderr)
        return 1

    print(
        f"Authorization matrix coverage check passed: {len(discovered)} public entrypoints accounted for."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
