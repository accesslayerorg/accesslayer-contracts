#!/usr/bin/env python3
"""Compare a Scout report with the reviewed baseline and fail on new high findings.

Scout (cargo-scout-audit) reports every finding on each run. Findings that
were already reviewed live in scripts/static_analysis/scout-baseline.json,
each with a reason and an expiry date. This gate:

  * matches each finding in the Scout JSON report (`--output-format json`)
    against the baseline by detector, file and code snippet, so a finding
    keeps matching when unrelated edits move it to another line;
  * fails (exit 1) when a finding of a failing severity (default: critical,
    Scout's highest, and high) is not in the baseline or its entry expired;
  * prints a GitHub `::error` annotation for each new failing finding and a
    `::warning` for each new lower-severity finding, so they show on the PR;
  * writes a SARIF 2.1.0 file for code scanning, a Markdown summary, and a
    candidate baseline holding every current finding for triage.

A missing or unreadable report fails the gate (exit 2), so a broken Scout run
never passes silently.

Usage:
    python3 scripts/static_analysis/scout_gate.py --report report.json \
        [--baseline scripts/static_analysis/scout-baseline.json] \
        [--sarif out.sarif] [--summary out.md] [--candidate out.json]

Standard library only.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import re
import sys
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_BASELINE = REPO_ROOT / "scripts" / "static_analysis" / "scout-baseline.json"
DEFAULT_FAIL_ON = ("critical", "high")
SARIF_LEVEL = {"critical": "error", "high": "error", "medium": "warning"}
SPAN_RE = re.compile(r":(?P<line>\d+):(?P<col>\d+)\s*-\s*(?P<end_line>\d+):(?P<end_col>\d+)")


@dataclass(frozen=True)
class Finding:
    detector: str
    severity: str
    file: str
    line: int
    column: int
    message: str
    snippet: str

    @property
    def fingerprint(self) -> str:
        return fingerprint(self.detector, self.file, self.snippet)


def fingerprint(detector: str, file: str, snippet: str) -> str:
    normalized = " ".join(snippet.split())
    digest = hashlib.sha256(f"{detector}|{file}|{normalized}".encode()).hexdigest()
    return digest[:16]


def parse_report(data: dict) -> list[Finding]:
    severities: dict[str, str] = {}
    for category in data.get("categories", []):
        for vuln in category.get("vulnerabilities", []):
            severities[vuln["id"]] = str(vuln.get("severity", "unknown")).lower()
    findings = []
    for item in data.get("findings", []):
        detector = item["vulnerability_id"]
        span = SPAN_RE.search(item.get("span", ""))
        findings.append(
            Finding(
                detector=detector,
                severity=severities.get(detector, "unknown"),
                file=item.get("file_path", ""),
                line=int(span.group("line")) if span else 1,
                column=int(span.group("col")) if span else 1,
                message=item.get("error_message", detector),
                snippet=item.get("code_snippet", ""),
            )
        )
    return findings


def active_baseline(baseline: dict, today: dt.date) -> Counter[tuple[str, str, str]]:
    """Counts unexpired baseline entries by (detector, file, fingerprint)."""
    allowed: Counter[tuple[str, str, str]] = Counter()
    for entry in baseline.get("findings", []):
        try:
            expiry = dt.date.fromisoformat(entry.get("expiry", ""))
        except ValueError:
            continue
        if expiry < today or not str(entry.get("reason", "")).strip():
            continue
        key = (entry.get("detector", ""), entry.get("file", ""), entry.get("fingerprint", ""))
        allowed[key] += int(entry.get("count", 1))
    return allowed


def split_new(
    findings: list[Finding], allowed: Counter[tuple[str, str, str]]
) -> tuple[list[Finding], list[Finding]]:
    remaining = Counter(allowed)
    new, known = [], []
    for finding in findings:
        key = (finding.detector, finding.file, finding.fingerprint)
        if remaining[key] > 0:
            remaining[key] -= 1
            known.append(finding)
        else:
            new.append(finding)
    return new, known


def escape(value: str) -> str:
    """Escapes a workflow-command message."""
    return value.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")


def escape_property(value: str) -> str:
    """Escapes a workflow-command property such as file= or title=."""
    return escape(value).replace(":", "%3A").replace(",", "%2C")


def annotations(new: list[Finding], fail_on: set[str]) -> list[str]:
    lines = []
    for f in new:
        level = "error" if f.severity in fail_on else "warning"
        title = escape_property(f"Scout {f.severity}: {f.detector}")
        lines.append(
            f"::{level} file={escape_property(f.file)},line={f.line},col={f.column},"
            f"title={title}::{escape(f.message)}"
        )
    return lines


def sarif(findings: list[Finding], new: list[Finding]) -> dict:
    new_ids = {id(f) for f in new}
    rules = sorted({(f.detector, f.severity) for f in findings})
    return {
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [
            {
                "tool": {
                    "driver": {
                        "name": "Scout",
                        "informationUri": "https://github.com/CoinFabrik/scout-audit",
                        "rules": [
                            {
                                "id": detector,
                                "properties": {"scout-severity": severity},
                                "defaultConfiguration": {
                                    "level": SARIF_LEVEL.get(severity, "note")
                                },
                            }
                            for detector, severity in rules
                        ],
                    }
                },
                "results": [
                    {
                        "ruleId": f.detector,
                        "level": SARIF_LEVEL.get(f.severity, "note"),
                        "message": {"text": f.message},
                        "baselineState": "new" if id(f) in new_ids else "unchanged",
                        "partialFingerprints": {"scoutFingerprint/v1": f.fingerprint},
                        "locations": [
                            {
                                "physicalLocation": {
                                    "artifactLocation": {"uri": f.file},
                                    "region": {"startLine": f.line, "startColumn": f.column},
                                }
                            }
                        ],
                    }
                    for f in findings
                ],
            }
        ],
    }


def summary(findings: list[Finding], new: list[Finding], fail_on: set[str]) -> str:
    by_severity = Counter(f.severity for f in findings)
    failing = [f for f in new if f.severity in fail_on]
    out = [
        "## Scout static analysis",
        "",
        f"- Findings: {len(findings)} "
        + (
            "(" + ", ".join(f"{k}: {v}" for k, v in sorted(by_severity.items())) + ")"
            if findings
            else ""
        ),
        f"- In reviewed baseline: {len(findings) - len(new)}",
        f"- New: {len(new)}, of which failing ({', '.join(sorted(fail_on))}): {len(failing)}",
        "",
    ]
    if new:
        out += ["| Severity | Detector | Location |", "| --- | --- | --- |"]
        out += [f"| {f.severity} | `{f.detector}` | `{f.file}:{f.line}` |" for f in new]
        out.append("")
    out.append("Triage and suppression: see docs/static-analysis.md.")
    return "\n".join(out) + "\n"


def candidate(findings: list[Finding]) -> dict:
    counts = Counter((f.detector, f.file, f.fingerprint, f.severity) for f in findings)
    return {
        "version": 1,
        "findings": [
            {
                "detector": detector,
                "severity": severity,
                "file": file,
                "fingerprint": fp,
                "count": count,
                "reason": "",
                "expiry": "",
            }
            for (detector, file, fp, severity), count in sorted(counts.items())
        ],
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--baseline", type=Path, default=DEFAULT_BASELINE)
    parser.add_argument("--sarif", type=Path)
    parser.add_argument("--summary", type=Path)
    parser.add_argument("--candidate", type=Path)
    parser.add_argument("--fail-on", default=",".join(DEFAULT_FAIL_ON))
    parser.add_argument("--today", type=dt.date.fromisoformat, default=dt.date.today())
    args = parser.parse_args(argv)

    try:
        report = json.loads(args.report.read_text(encoding="utf-8"))
        findings = parse_report(report)
    except (OSError, ValueError, KeyError, TypeError) as err:
        print(f"::error title=Scout report missing::cannot read {args.report}: {err}")
        return 2
    baseline = json.loads(args.baseline.read_text(encoding="utf-8")) if args.baseline.is_file() else {}
    fail_on = {s.strip().lower() for s in args.fail_on.split(",") if s.strip()}

    new, _known = split_new(findings, active_baseline(baseline, args.today))
    for line in annotations(new, fail_on):
        print(line)
    text = summary(findings, new, fail_on)
    print(text)
    if args.summary:
        args.summary.write_text(text, encoding="utf-8")
    if args.sarif:
        args.sarif.write_text(json.dumps(sarif(findings, new), indent=2) + "\n", encoding="utf-8")
    if args.candidate:
        args.candidate.write_text(json.dumps(candidate(findings), indent=2) + "\n", encoding="utf-8")

    failing = [f for f in new if f.severity in fail_on]
    if failing:
        print(
            f"{len(failing)} new {'/'.join(sorted(fail_on))} Scout finding(s). "
            "Fix them, or triage per docs/static-analysis.md.",
            file=sys.stderr,
        )
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
