"""Unit tests for audit_report.py and deny_annotate.py (stdlib unittest)."""

import datetime as dt
import io
import json
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import audit_report as ar  # noqa: E402
import deny_annotate as da  # noqa: E402

TODAY = dt.date(2026, 12, 22)

DENY = """
[advisories]
ignore = [
    { id = "RUSTSEC-2024-0436", reason = "paste is compile-time only.", expiry = "2027-03-31" },
    { id = "RUSTSEC-2020-0001", reason = "expired review entry here", expiry = "2026-01-01" },
    { crate = "spin@0.9.8", reason = "yanked but pinned upstream", expiry = "2027-03-31" },
]
"""

AUDIT = {
    "vulnerabilities": {
        "count": 2,
        "list": [
            {
                "advisory": {"id": "RUSTSEC-2026-0650", "title": "Stack overflow", "url": None},
                "package": {"name": "serde_json", "version": "1.0.149"},
            },
            {
                "advisory": {"id": "RUSTSEC-2020-0001", "title": "Old", "url": "https://x"},
                "package": {"name": "old", "version": "0.1.0"},
            },
        ],
    },
    "warnings": {
        "unmaintained": [
            {
                "kind": "unmaintained",
                "advisory": {"id": "RUSTSEC-2024-0436", "title": "paste unmaintained"},
                "package": {"name": "paste", "version": "1.0.15"},
            }
        ],
        "yanked": [
            {"kind": "yanked", "advisory": None, "package": {"name": "spin", "version": "0.9.8"}},
            {"kind": "yanked", "advisory": None, "package": {"name": "spin", "version": "0.9.7"}},
        ],
    },
}


class AuditReportTest(unittest.TestCase):
    def test_reviewed_keys_skip_expired(self):
        keys = ar.reviewed_keys(DENY, TODAY)
        self.assertEqual(keys, {"RUSTSEC-2024-0436", "yanked:spin@0.9.8"})

    def test_parse_audit_covers_vulnerabilities_and_warnings(self):
        keys = [a.key for a in ar.parse_audit(AUDIT)]
        self.assertEqual(
            keys,
            [
                "RUSTSEC-2020-0001",
                "RUSTSEC-2024-0436",
                "RUSTSEC-2026-0650",
                "yanked:spin@0.9.7",
                "yanked:spin@0.9.8",
            ],
        )

    def run_main(self, audit_text):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            (tmp / "audit.json").write_text(audit_text)
            (tmp / "deny.toml").write_text(DENY)
            output = tmp / "gh_output"
            out = io.StringIO()
            with mock.patch.dict(os.environ, {"GITHUB_OUTPUT": str(output)}), redirect_stdout(out):
                code = ar.main(
                    [
                        "--audit", str(tmp / "audit.json"),
                        "--deny", str(tmp / "deny.toml"),
                        "--issue-body", str(tmp / "body.md"),
                        "--new-json", str(tmp / "new.json"),
                        "--run-url", "https://github.com/o/r/actions/runs/1",
                        "--today", TODAY.isoformat(),
                    ]
                )
            result = {
                "code": code,
                "stdout": out.getvalue(),
                "output": output.read_text() if output.exists() else "",
                "body": (tmp / "body.md").read_text() if (tmp / "body.md").exists() else "",
                "new": json.loads((tmp / "new.json").read_text()) if (tmp / "new.json").exists() else None,
            }
            return result

    def test_new_advisories_are_reported(self):
        result = self.run_main(json.dumps(AUDIT))
        self.assertEqual(result["code"], 0)
        self.assertIn("new_count=3", result["output"])
        self.assertEqual(
            [a["key"] for a in result["new"]],
            ["RUSTSEC-2020-0001", "RUSTSEC-2026-0650", "yanked:spin@0.9.7"],
        )
        self.assertTrue(result["body"].startswith(ar.ISSUE_MARKER))
        self.assertIn("https://rustsec.org/advisories/RUSTSEC-2026-0650", result["body"])
        self.assertIn("actions/runs/1", result["body"])

    def test_fingerprint_is_stable(self):
        first = self.run_main(json.dumps(AUDIT))["output"]
        second = self.run_main(json.dumps(AUDIT))["output"]
        self.assertEqual(first, second)

    def test_all_reviewed_means_zero(self):
        audit = {"vulnerabilities": {"list": []}, "warnings": {"unmaintained": AUDIT["warnings"]["unmaintained"]}}
        self.assertIn("new_count=0", self.run_main(json.dumps(audit))["output"])

    def test_unreadable_report_fails(self):
        self.assertEqual(self.run_main("not json")["code"], 2)


class DenyAnnotateTest(unittest.TestCase):
    LINES = [
        "2026-12-22 [WARN] noise",
        json.dumps(
            {
                "type": "diagnostic",
                "fields": {
                    "severity": "error",
                    "code": "rejected",
                    "message": "failed to satisfy license requirements",
                    "labels": [{"line": 2, "span": "GPL-3.0", "message": "license"}],
                },
            }
        ),
        json.dumps(
            {
                "type": "diagnostic",
                "fields": {
                    "severity": "warning",
                    "code": "advisory-not-detected",
                    "message": "advisory was not encountered",
                    "labels": [{"line": 34, "span": "RUSTSEC-1", "message": "ignored"}],
                },
            }
        ),
        json.dumps({"type": "diagnostic", "fields": {"severity": "note", "code": "x"}}),
        json.dumps(
            {
                "type": "summary",
                "fields": {"licenses": {"errors": 1, "warnings": 0}, "advisories": {"errors": 0, "warnings": 1}},
            }
        ),
    ]

    def test_annotations(self):
        diagnostics, totals = da.parse(self.LINES)
        lines = [da.annotation(d) for d in diagnostics]
        self.assertTrue(lines[0].startswith("::error title=cargo-deny rejected::"))
        self.assertTrue(lines[1].startswith("::warning file=deny.toml,line=34,"))
        self.assertIsNone(lines[2])
        self.assertEqual(totals["licenses"]["errors"], 1)

    def test_summary(self):
        text = da.summary(*da.parse(self.LINES))
        self.assertIn("| licenses | 1 | 0 |", text)
        self.assertIn("`rejected`", text)


if __name__ == "__main__":
    unittest.main()
