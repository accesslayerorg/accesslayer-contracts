#!/usr/bin/env python3
"""Summarize cargo-llvm-cov JSON export per workspace crate.

This script has no third-party dependencies so it can run in a fork pull
request with only a read token. It is used by .github/workflows/coverage.yml
to publish a per-crate table to $GITHUB_STEP_SUMMARY and to enforce the
committed line-coverage baseline.

Usage:
    python3 tools/coverage_summary.py coverage.json \
        --baseline .github/coverage-baseline.toml --format markdown --check

    python3 tools/coverage_summary.py coverage.json \
        --baseline .github/coverage-baseline.toml --update-baseline
"""

from __future__ import annotations

import argparse
import json
import math
import re
import sys
from pathlib import Path

# Kept in sync with COVERAGE_IGNORE in .github/workflows/coverage.yml.
DEFAULT_IGNORE = (
    r"(^|/)(tests?|testutils|fixtures|generated)/"
    r"|(^|/)test_[^/]*\.rs$"
    r"|(^|/)[a-z_]+_generated\.rs$"
)
CRATE_MARKERS = ("creator-keys-factory/", "creator-keys/")

BASELINE_HEADER = """\
# Line-coverage baseline for the workspace.
#
# These values are the floored percentages observed in the reference
# `cargo llvm-cov --workspace --all-targets` run. CI fails when a crate's
# measured line coverage falls below its threshold. Refresh the baseline
# deliberately (never silently) with:
#
#   python3 tools/coverage_summary.py coverage.json \\
#     --baseline .github/coverage-baseline.toml --update-baseline
#
# The regenerated file is committed in the same pull request that changes the
# tested surface, so reviewers see the baseline move.

[thresholds]
"""


def iter_records(payload: dict):
    """Yield (filename, line_summary) pairs from an llvm-cov JSON export."""
    data = payload.get("data", [])
    if not isinstance(data, list):
        data = [data]
    for section in data:
        for entry in section.get("files", []):
            summary = entry.get("summary") or {}
            lines = summary.get("lines") or {}
            yield entry.get("filename", ""), lines


def crate_and_path(filename: str, ignore: re.Pattern) -> tuple[str, str] | None:
    """Map an llvm-cov filename to (crate, repo-relative path), or None."""
    normalized = filename.replace("\\", "/")
    for marker in CRATE_MARKERS:
        idx = normalized.find(marker)
        if idx == -1:
            continue
        relative = normalized[idx:]
        if ignore.search(relative):
            return None
        return relative.split("/", 1)[0], relative
    return None


def collect(coverage_path: Path, ignore_pattern: str) -> dict[str, dict]:
    payload = json.loads(coverage_path.read_text(encoding="utf-8"))
    ignore = re.compile(ignore_pattern)
    crates: dict[str, dict] = {}
    for filename, lines in iter_records(payload):
        mapped = crate_and_path(filename, ignore)
        if mapped is None:
            continue
        crate, _ = mapped
        count = int(lines.get("count", 0))
        covered = int(lines.get("covered", 0))
        record = crates.setdefault(crate, {"count": 0, "covered": 0, "files": 0})
        record["count"] += count
        record["covered"] += covered
        record["files"] += 1
    for record in crates.values():
        record["percent"] = (
            100.0 * record["covered"] / record["count"] if record["count"] else 0.0
        )
    return crates


def load_baseline(path: Path) -> dict[str, float]:
    """Read the small, deliberately simple baseline TOML without dependencies.

    The baseline file only uses sections, ``key = number`` pairs and comments,
    so a tiny parser keeps this script usable on Python 3.10 as well as the
    3.12 available on GitHub runners (which ships ``tomllib``).
    """
    if not path.exists():
        return {}
    thresholds: dict[str, float] = {}
    section: str | None = None
    for raw_line in path.read_text(encoding="utf-8").splitlines():
        line = raw_line.split("#", 1)[0].strip()
        if not line:
            continue
        if line.startswith("[") and line.endswith("]"):
            section = line[1:-1].strip()
            continue
        if section == "thresholds" and "=" in line:
            key, value = line.split("=", 1)
            thresholds[key.strip().strip("\"'")] = float(value.strip())
    return thresholds


def render(crates: dict[str, dict], baseline: dict[str, float], check: bool):
    names = sorted(set(crates) | set(baseline))
    lines = [
        "## Per-crate line coverage",
        "",
        "| Crate | Lines covered | Lines measured | Coverage | Baseline | Status |",
        "| --- | ---: | ---: | ---: | ---: | --- |",
    ]
    failures: list[str] = []
    for name in names:
        record = crates.get(name)
        threshold = baseline.get(name)
        if record is None or record["count"] == 0:
            pct_text = "n/a"
            status = "not measured"
            if threshold is not None and threshold > 0:
                status = "FAIL (no data)"
                failures.append(f"{name}: no coverage data collected")
            count_text, covered_text = "0", "0"
        else:
            pct = record["percent"]
            pct_text = f"{pct:.2f}%"
            count_text, covered_text = str(record["count"]), str(record["covered"])
            if threshold is None:
                status = "no baseline"
            elif pct + 1e-9 >= threshold:
                status = "PASS"
            else:
                status = f"FAIL (< {threshold:.2f}%)"
                failures.append(f"{name}: {pct:.2f}% < {threshold:.2f}%")
        baseline_text = f"{threshold:.2f}%" if threshold is not None else "-"
        lines.append(
            f"| `{name}` | {covered_text} | {count_text} | {pct_text} | "
            f"{baseline_text} | {status} |"
        )

    lines.append("")
    if baseline:
        lines.append(
            "Recorded baseline: "
            + ", ".join(f"`{k}` {v:.2f}%" for k, v in sorted(baseline.items()))
            + "."
        )
    else:
        lines.append("Recorded baseline: none (thresholds not enforced).")
    lines.append(
        "Measured surface excludes test harnesses, fixtures and generated sources."
    )
    if check:
        if failures:
            lines.append("")
            lines.append("### Baseline violations")
            lines.append("")
            lines.extend(f"- {failure}" for failure in failures)
    return "\n".join(lines) + "\n", failures


def update_baseline(path: Path, crates: dict[str, dict]) -> None:
    names = sorted(crates)
    content = BASELINE_HEADER
    for name in names:
        # Floor to one decimal place: never raise the bar by rounding up.
        floor_value = math.floor(crates[name]["percent"] * 10) / 10
        content += f'{name} = {floor_value:.1f}\n'
    content += '\n[notes]\npolicy = "floor at the recorded baseline; raise deliberately with a reviewed PR"\n'
    content += 'measurement = "cargo llvm-cov --workspace --all-targets (test utilities and generated code excluded)"\n'
    path.write_text(content, encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("coverage_json", type=Path, help="cargo llvm-cov --json output")
    parser.add_argument("--baseline", type=Path, help="baseline TOML file")
    parser.add_argument("--format", choices=("markdown", "text"), default="markdown")
    parser.add_argument(
        "--check", action="store_true", help="exit non-zero on a baseline drop"
    )
    parser.add_argument(
        "--update-baseline", action="store_true", help="rewrite the baseline from the report"
    )
    parser.add_argument("--ignore-filename-regex", default=DEFAULT_IGNORE)
    args = parser.parse_args()

    crates = collect(args.coverage_json, args.ignore_filename_regex)
    baseline_path = args.baseline or Path(".github/coverage-baseline.toml")
    baseline = load_baseline(baseline_path)

    if args.update_baseline:
        update_baseline(baseline_path, crates)
        baseline = load_baseline(baseline_path)

    report, failures = render(crates, baseline, args.check)
    sys.stdout.write(report)
    return 1 if args.check and failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
