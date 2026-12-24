#!/usr/bin/env python3
"""Fail when a static-analysis suppression has no reason, no expiry, or has expired.

Every accepted finding must say why it is safe and when it is reviewed again.
This checker covers every place a finding can be suppressed:

  deny.toml [advisories].ignore
      Each entry must be an inline table with cargo-deny's own `reason` and
      `expiry = "YYYY-MM-DD"` keys. A bare ID string is rejected.

  deny.toml licenses.exceptions, bans.skip, bans.skip-tree,
  sources.allow-git, and any sources.allow-registry other than crates.io
      cargo-deny has no expiry key for these, so each entry must sit on its
      own line with a trailing comment:
          { crate = "x", allow = ["Y"] },  # reason: why; expiry: 2027-03-31

  scripts/static_analysis/scout-baseline.json
      Each reviewed Scout finding must have non-empty `reason` and `expiry`.

  #[scout_allow(...)] in Rust sources
      The attribute must be directly preceded by a comment:
          // scout-suppress: reason: why; expiry: 2027-03-31

An expiry is valid through the date it names, may be at most MAX_DAYS ahead,
and fails the check from the following day. Prints a GitHub `::error`
annotation per problem and exits 1 if any exist.

Usage:
    python3 scripts/static_analysis/check_suppressions.py [--today YYYY-MM-DD]

Standard library only (Python 3.11+ for tomllib).
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import re
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
DENY_TOML = REPO_ROOT / "deny.toml"
SCOUT_BASELINE = REPO_ROOT / "scripts" / "static_analysis" / "scout-baseline.json"

MAX_DAYS = 180
CRATES_IO = "https://github.com/rust-lang/crates.io-index"
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
COMMENT_RE = re.compile(
    r"#\s*reason:\s*(?P<reason>.+?)\s*;\s*expiry:\s*(?P<expiry>\S+)\s*$"
)
SCOUT_COMMENT_RE = re.compile(
    r"//\s*scout-suppress:\s*reason:\s*(?P<reason>.+?)\s*;\s*expiry:\s*(?P<expiry>\S+)\s*$"
)
SCOUT_ALLOW_RE = re.compile(r"#\s*\[\s*(?:[\w:]+::)?scout_allow\s*\(")
SKIP_DIRS = {"target", "node_modules", ".git", "dist", "test_snapshots"}

# (section, key) arrays whose entries need a trailing reason/expiry comment.
COMMENTED_ARRAYS = [
    ("licenses", "exceptions"),
    ("bans", "skip"),
    ("bans", "skip-tree"),
    ("sources", "allow-git"),
    ("sources", "allow-registry"),
]


@dataclass(frozen=True)
class Problem:
    path: str
    line: int | None
    message: str

    def annotation(self) -> str:
        where = f"file={self.path}" + (f",line={self.line}" if self.line else "")
        return f"::error {where},title=Suppression policy::{self.message}"


def check_expiry(expiry: object, today: dt.date) -> str | None:
    """Returns a problem with the expiry value, or None when it is valid."""
    if not isinstance(expiry, str) or not expiry.strip():
        return "missing expiry (YYYY-MM-DD)"
    if not DATE_RE.match(expiry):
        return f"expiry '{expiry}' is not a YYYY-MM-DD date"
    try:
        date = dt.date.fromisoformat(expiry)
    except ValueError:
        return f"expiry '{expiry}' is not a valid date"
    if date < today:
        return f"expired on {expiry}; re-triage and fix, or renew with a new reason"
    if (date - today).days > MAX_DAYS:
        return f"expiry {expiry} is more than {MAX_DAYS} days ahead"
    return None


def check_reason(reason: object) -> str | None:
    if not isinstance(reason, str) or len(reason.strip()) < 10:
        return "missing reason (explain why the finding is accepted)"
    if reason.strip().upper().startswith("TODO"):
        return "reason is a TODO placeholder"
    return None


# ─── deny.toml ──────────────────────────────────────────────────────────────


def _strip_strings(line: str) -> str:
    """Blanks out quoted strings so brackets and '#' inside them are ignored."""
    return re.sub(r'"(?:\\.|[^"\\])*"|\'[^\']*\'', lambda m: "_" * len(m.group(0)), line)


def array_entry_lines(text: str, section: str, key: str) -> list[tuple[int, str]]:
    """Returns (line number, raw line) for each entry line of `key = [...]`.

    Entries must be written one per line. Lines holding only brackets or only
    a comment are skipped.
    """
    entries: list[tuple[int, str]] = []
    current_section = ""
    depth = 0
    in_array = False
    for lineno, raw in enumerate(text.splitlines(), 1):
        code = _strip_strings(raw).split("#", 1)[0]
        stripped = code.strip()
        if not in_array:
            header = re.match(r"^\s*\[([^\[\]]+)\]\s*$", code)
            if header:
                current_section = header.group(1).strip()
                continue
            start = re.match(rf"^\s*{re.escape(key)}\s*=\s*\[", code)
            if current_section == section and start:
                in_array = True
                depth = code.count("[") - code.count("]")
                rest = code[start.end():].strip().rstrip("]").strip().rstrip(",")
                if rest:
                    entries.append((lineno, raw))
                if depth <= 0:
                    in_array = False
            continue
        depth += code.count("[") - code.count("]")
        content = stripped
        if depth <= 0:
            content = content.rsplit("]", 1)[0].strip()
            in_array = False
        if content and content not in {",", "["}:
            entries.append((lineno, raw))
    return entries


def check_deny(text: str, path: str, today: dt.date) -> list[Problem]:
    problems: list[Problem] = []
    try:
        config = tomllib.loads(text)
    except tomllib.TOMLDecodeError as err:
        return [Problem(path, None, f"cannot parse: {err}")]

    ignores = config.get("advisories", {}).get("ignore", [])
    ignore_lines = array_entry_lines(text, "advisories", "ignore")
    if len(ignore_lines) != len(ignores):
        problems.append(
            Problem(path, None, "write one [advisories].ignore entry per line")
        )
    for index, entry in enumerate(ignores):
        line = ignore_lines[index][0] if index < len(ignore_lines) else None
        if not isinstance(entry, dict):
            problems.append(
                Problem(
                    path,
                    line,
                    f"advisory ignore '{entry}' must be a table with reason and expiry",
                )
            )
            continue
        label = entry.get("id") or entry.get("crate") or f"entry {index + 1}"
        for problem in (check_reason(entry.get("reason")), check_expiry(entry.get("expiry"), today)):
            if problem:
                problems.append(Problem(path, line, f"advisory ignore {label}: {problem}"))

    for section, key in COMMENTED_ARRAYS:
        values = config.get(section, {}).get(key, [])
        lines = array_entry_lines(text, section, key)
        if key == "allow-registry":
            pairs = [
                (line, raw)
                for (line, raw), value in zip(lines, values)
                if value != CRATES_IO
            ]
            expected = len([v for v in values if v != CRATES_IO])
        else:
            pairs = lines
            expected = len(values)
        if len(lines) != len(values) or len(pairs) != expected:
            problems.append(
                Problem(path, None, f"write one {section}.{key} entry per line")
            )
        for line, raw in pairs:
            match = COMMENT_RE.search(raw)
            if not match:
                problems.append(
                    Problem(
                        path,
                        line,
                        f"{section}.{key} entry needs a trailing "
                        "'# reason: ...; expiry: YYYY-MM-DD' comment",
                    )
                )
                continue
            for problem in (
                check_reason(match.group("reason")),
                check_expiry(match.group("expiry"), today),
            ):
                if problem:
                    problems.append(Problem(path, line, f"{section}.{key}: {problem}"))
    return problems


# ─── Scout baseline ─────────────────────────────────────────────────────────


def check_baseline(text: str, path: str, today: dt.date) -> list[Problem]:
    try:
        data = json.loads(text)
    except json.JSONDecodeError as err:
        return [Problem(path, err.lineno, f"invalid JSON: {err.msg}")]
    findings = data.get("findings") if isinstance(data, dict) else None
    if not isinstance(findings, list):
        return [Problem(path, None, "baseline must be an object with a 'findings' list")]
    problems: list[Problem] = []
    for index, entry in enumerate(findings):
        if not isinstance(entry, dict):
            problems.append(Problem(path, None, f"finding {index + 1} must be an object"))
            continue
        label = f"{entry.get('detector', '?')} in {entry.get('file', '?')}"
        for required in ("detector", "file", "fingerprint"):
            if not entry.get(required):
                problems.append(Problem(path, None, f"baseline {label}: missing {required}"))
        for problem in (check_reason(entry.get("reason")), check_expiry(entry.get("expiry"), today)):
            if problem:
                problems.append(Problem(path, None, f"baseline {label}: {problem}"))
    return problems


# ─── #[scout_allow] in sources ──────────────────────────────────────────────


def check_rust_source(text: str, path: str, today: dt.date) -> list[Problem]:
    problems: list[Problem] = []
    lines = text.splitlines()
    for index, raw in enumerate(lines):
        if not SCOUT_ALLOW_RE.search(raw) or raw.lstrip().startswith("//"):
            continue
        previous = index - 1
        while previous >= 0 and lines[previous].lstrip().startswith("#["):
            previous -= 1
        match = SCOUT_COMMENT_RE.search(lines[previous]) if previous >= 0 else None
        if not match:
            problems.append(
                Problem(
                    path,
                    index + 1,
                    "#[scout_allow] needs a preceding "
                    "'// scout-suppress: reason: ...; expiry: YYYY-MM-DD' comment",
                )
            )
            continue
        for problem in (
            check_reason(match.group("reason")),
            check_expiry(match.group("expiry"), today),
        ):
            if problem:
                problems.append(Problem(path, index + 1, f"scout_allow: {problem}"))
    return problems


def rust_sources(root: Path) -> list[Path]:
    found: list[Path] = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS and not d.startswith(".")]
        found += [Path(dirpath) / name for name in filenames if name.endswith(".rs")]
    return sorted(found)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--today", type=dt.date.fromisoformat, default=dt.date.today())
    parser.add_argument("--root", type=Path, default=REPO_ROOT)
    args = parser.parse_args(argv)

    root: Path = args.root
    deny = root / "deny.toml"
    baseline = root / SCOUT_BASELINE.relative_to(REPO_ROOT)
    problems: list[Problem] = []
    if deny.is_file():
        problems += check_deny(deny.read_text(encoding="utf-8"), "deny.toml", args.today)
    else:
        problems.append(Problem("deny.toml", None, "deny.toml is missing"))
    if baseline.is_file():
        problems += check_baseline(
            baseline.read_text(encoding="utf-8"),
            str(baseline.relative_to(root)),
            args.today,
        )
    for source in rust_sources(root):
        text = source.read_text(encoding="utf-8", errors="replace")
        if "scout_allow" in text:
            problems += check_rust_source(text, str(source.relative_to(root)), args.today)

    for problem in problems:
        print(problem.annotation())
    if problems:
        print(
            f"{len(problems)} suppression problem(s). "
            "See docs/static-analysis.md#suppressing-a-finding.",
            file=sys.stderr,
        )
        return 1
    print("Every suppression has a reason and an unexpired expiry date.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
