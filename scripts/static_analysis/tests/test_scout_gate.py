"""Unit tests for scripts/static_analysis/scout_gate.py (stdlib unittest)."""

import datetime as dt
import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import scout_gate as sg  # noqa: E402

TODAY = dt.date(2026, 12, 22)


def finding(detector, file="creator-keys/src/lib.rs", line=10, snippet="x.unwrap()"):
    return {
        "id": 0,
        "occurrence_index": 1,
        "category_id": "validations",
        "vulnerability_id": detector,
        "error_message": f"{detector} message",
        "span": f"lib.rs:{line}:5 - {line}:20",
        "code_snippet": snippet,
        "package": file.split("/")[0],
        "file_path": file,
    }


def report(*findings):
    return {
        "name": "scout",
        "categories": [
            {
                "id": "validations",
                "name": "Validations",
                "vulnerabilities": [
                    {"id": "unprotected-update-current-contract-wasm", "severity": "Critical"},
                    {"id": "unsafe-unwrap", "severity": "Medium"},
                    {"id": "soroban-version", "severity": "Enhancement"},
                ],
            }
        ],
        "findings": list(findings),
    }


def baseline_entry(detector, file="creator-keys/src/lib.rs", snippet="x.unwrap()", **extra):
    entry = {
        "detector": detector,
        "file": file,
        "fingerprint": sg.fingerprint(detector, file, snippet),
        "reason": "Reviewed: admin-gated upgrade path, see docs.",
        "expiry": "2027-03-31",
    }
    entry.update(extra)
    return entry


class ParseTest(unittest.TestCase):
    def test_severity_and_location(self):
        [f] = sg.parse_report(report(finding("unsafe-unwrap", line=42)))
        self.assertEqual((f.severity, f.line, f.column), ("medium", 42, 5))

    def test_unknown_detector_severity(self):
        [f] = sg.parse_report(report(finding("new-detector")))
        self.assertEqual(f.severity, "unknown")

    def test_fingerprint_ignores_whitespace_and_line(self):
        a = sg.parse_report(report(finding("unsafe-unwrap", line=1, snippet="x .unwrap()")))[0]
        b = sg.parse_report(report(finding("unsafe-unwrap", line=99, snippet="x   .unwrap()")))[0]
        self.assertEqual(a.fingerprint, b.fingerprint)

    def test_fingerprint_depends_on_file(self):
        self.assertNotEqual(
            sg.fingerprint("d", "a.rs", "s"), sg.fingerprint("d", "b.rs", "s")
        )


class SplitTest(unittest.TestCase):
    def split(self, findings, entries):
        parsed = sg.parse_report(report(*findings))
        allowed = sg.active_baseline({"findings": entries}, TODAY)
        return sg.split_new(parsed, allowed)

    def test_baselined_finding_is_known(self):
        new, known = self.split(
            [finding("unprotected-update-current-contract-wasm")],
            [baseline_entry("unprotected-update-current-contract-wasm")],
        )
        self.assertEqual((len(new), len(known)), (0, 1))

    def test_count_limits_matches(self):
        f = finding("unsafe-unwrap")
        new, known = self.split([f, f], [baseline_entry("unsafe-unwrap")])
        self.assertEqual((len(new), len(known)), (1, 1))
        new, known = self.split([f, f], [baseline_entry("unsafe-unwrap", count=2)])
        self.assertEqual(len(new), 0)

    def test_expired_entry_does_not_match(self):
        new, _ = self.split(
            [finding("unsafe-unwrap")], [baseline_entry("unsafe-unwrap", expiry="2026-12-01")]
        )
        self.assertEqual(len(new), 1)

    def test_entry_without_reason_does_not_match(self):
        new, _ = self.split([finding("unsafe-unwrap")], [baseline_entry("unsafe-unwrap", reason="")])
        self.assertEqual(len(new), 1)


class MainTest(unittest.TestCase):
    def run_gate(self, report_data, entries=(), raw_report=None):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            rep = tmp / "report.json"
            rep.write_text(raw_report if raw_report is not None else json.dumps(report_data))
            base = tmp / "baseline.json"
            base.write_text(json.dumps({"version": 1, "findings": list(entries)}))
            out = io.StringIO()
            with redirect_stdout(out), redirect_stderr(io.StringIO()):
                code = sg.main(
                    [
                        "--report", str(rep),
                        "--baseline", str(base),
                        "--sarif", str(tmp / "out.sarif"),
                        "--summary", str(tmp / "summary.md"),
                        "--candidate", str(tmp / "candidate.json"),
                        "--today", TODAY.isoformat(),
                    ]
                )
            files = {
                name: (tmp / name).read_text() if (tmp / name).exists() else None
                for name in ("out.sarif", "summary.md", "candidate.json")
            }
            return code, out.getvalue(), files

    def test_new_critical_finding_fails_with_error_annotation(self):
        code, out, _ = self.run_gate(report(finding("unprotected-update-current-contract-wasm")))
        self.assertEqual(code, 1)
        self.assertIn("::error file=creator-keys/src/lib.rs,line=10,col=5,", out)
        self.assertIn("title=Scout critical%3A unprotected-update-current-contract-wasm", out)

    def test_baselined_critical_finding_passes(self):
        code, out, _ = self.run_gate(
            report(finding("unprotected-update-current-contract-wasm")),
            [baseline_entry("unprotected-update-current-contract-wasm")],
        )
        self.assertEqual(code, 0)
        self.assertNotIn("::error", out)

    def test_new_medium_finding_warns_but_passes(self):
        code, out, _ = self.run_gate(report(finding("unsafe-unwrap")))
        self.assertEqual(code, 0)
        self.assertIn("::warning file=creator-keys/src/lib.rs", out)

    def test_no_findings_passes(self):
        code, _, files = self.run_gate(report())
        self.assertEqual(code, 0)
        self.assertEqual(json.loads(files["out.sarif"])["runs"][0]["results"], [])

    def test_missing_report_fails_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = io.StringIO()
            with redirect_stdout(out):
                code = sg.main(["--report", str(Path(tmp) / "missing.json")])
        self.assertEqual(code, 2)
        self.assertIn("::error", out.getvalue())

    def test_malformed_report_fails_closed(self):
        code, _, _ = self.run_gate(None, raw_report="not json")
        self.assertEqual(code, 2)

    def test_outputs(self):
        code, _, files = self.run_gate(
            report(
                finding("unprotected-update-current-contract-wasm"),
                finding("unsafe-unwrap", snippet="y.unwrap()"),
            ),
            [baseline_entry("unprotected-update-current-contract-wasm")],
        )
        self.assertEqual(code, 0)
        sarif = json.loads(files["out.sarif"])
        self.assertEqual(sarif["version"], "2.1.0")
        results = sarif["runs"][0]["results"]
        self.assertEqual(
            sorted((r["level"], r["baselineState"]) for r in results),
            [("error", "unchanged"), ("warning", "new")],
        )
        self.assertIn("New: 1", files["summary.md"])
        candidate = json.loads(files["candidate.json"])
        self.assertEqual(len(candidate["findings"]), 2)
        self.assertTrue(all(e["reason"] == "" for e in candidate["findings"]))

    def test_repository_baseline_is_readable(self):
        data = json.loads(sg.DEFAULT_BASELINE.read_text())
        self.assertIsInstance(data["findings"], list)


if __name__ == "__main__":
    unittest.main()
