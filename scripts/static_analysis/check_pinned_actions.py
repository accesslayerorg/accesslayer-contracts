#!/usr/bin/env python3
"""Fail when a GitHub Actions `uses:` reference is not pinned to a commit SHA.

Every remote action must be referenced as `owner/repo[/path]@<40-hex SHA>`,
with the human-readable version in a trailing comment:

    uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4

Tags and branches (`@v4`, `@main`) can be moved to point at new code after
review, so they are rejected. Local actions (`./path`) are allowed, and
`docker://` images must be pinned by `@sha256:` digest.

Scans .github/workflows/*.yml|*.yaml and .github/actions/**/action.yml|yaml.
Prints a GitHub `::error` annotation per violation and exits 1 if any exist.

Usage:
    python3 scripts/static_analysis/check_pinned_actions.py [PATH ...]

Standard library only.
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]

USES_RE = re.compile(
    r"""^\s*(?:-\s+)?uses:\s*(?P<quote>["']?)(?P<ref>[^\s"'#]+)(?P=quote)\s*(?:\#.*)?$"""
)
SHA_RE = re.compile(r"^[0-9a-f]{40}$")
DIGEST_RE = re.compile(r"@sha256:[0-9a-f]{64}$")


@dataclass(frozen=True)
class Violation:
    path: str
    line: int
    ref: str
    problem: str

    def annotation(self) -> str:
        return (
            f"::error file={self.path},line={self.line},title=Unpinned action::"
            f"{self.ref}: {self.problem}"
        )


def check_ref(ref: str) -> str | None:
    """Returns a problem description, or None when the reference is pinned."""
    if ref.startswith("./"):
        return None
    if ref.startswith("docker://"):
        if DIGEST_RE.search(ref):
            return None
        return "docker image must be pinned by @sha256 digest"
    if "@" not in ref:
        return "missing @<commit-sha>"
    _, version = ref.rsplit("@", 1)
    if SHA_RE.match(version):
        return None
    return f"'{version}' is a tag or branch; pin to the full 40-character commit SHA"


def check_text(text: str, path: str) -> list[Violation]:
    violations: list[Violation] = []
    for lineno, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("#"):
            continue
        match = USES_RE.match(line)
        if not match:
            if re.match(r"^\s*(?:-\s+)?uses:", line):
                violations.append(
                    Violation(path, lineno, line.strip(), "unparseable uses: line")
                )
            continue
        problem = check_ref(match.group("ref"))
        if problem:
            violations.append(Violation(path, lineno, match.group("ref"), problem))
    return violations


def default_files(root: Path) -> list[Path]:
    files: list[Path] = []
    workflows = root / ".github" / "workflows"
    if workflows.is_dir():
        files += sorted(workflows.glob("*.yml")) + sorted(workflows.glob("*.yaml"))
    actions = root / ".github" / "actions"
    if actions.is_dir():
        files += sorted(actions.rglob("action.yml")) + sorted(actions.rglob("action.yaml"))
    return files


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("paths", nargs="*", type=Path, help="files to check")
    args = parser.parse_args(argv)

    files = args.paths or default_files(REPO_ROOT)
    violations: list[Violation] = []
    for file in files:
        try:
            shown = str(file.resolve().relative_to(REPO_ROOT))
        except ValueError:
            shown = str(file)
        violations += check_text(file.read_text(encoding="utf-8"), shown)

    for violation in violations:
        print(violation.annotation())
    if violations:
        print(
            f"{len(violations)} unpinned action reference(s). "
            "See docs/static-analysis.md#pinned-actions.",
            file=sys.stderr,
        )
        return 1
    print(f"All action references in {len(files)} file(s) are pinned to commit SHAs.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
