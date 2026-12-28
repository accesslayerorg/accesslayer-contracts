"""Unit tests for scripts/static_analysis/check_pinned_actions.py (stdlib unittest)."""

import io
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import check_pinned_actions as cpa  # noqa: E402

SHA = "11d5960a326750d5838078e36cf38b85af677262"


class CheckRefTest(unittest.TestCase):
    def test_full_sha_is_pinned(self):
        self.assertIsNone(cpa.check_ref(f"actions/checkout@{SHA}"))

    def test_sub_path_action_with_sha_is_pinned(self):
        self.assertIsNone(cpa.check_ref(f"github/codeql-action/upload-sarif@{SHA}"))

    def test_tag_is_rejected(self):
        self.assertIn("tag or branch", cpa.check_ref("actions/checkout@v4"))

    def test_branch_is_rejected(self):
        self.assertIn("tag or branch", cpa.check_ref("dtolnay/rust-toolchain@master"))

    def test_short_sha_is_rejected(self):
        self.assertIsNotNone(cpa.check_ref("actions/checkout@11d5960"))

    def test_uppercase_sha_is_rejected(self):
        self.assertIsNotNone(cpa.check_ref(f"actions/checkout@{SHA.upper()}"))

    def test_missing_ref_is_rejected(self):
        self.assertIn("missing", cpa.check_ref("actions/checkout"))

    def test_local_action_is_allowed(self):
        self.assertIsNone(cpa.check_ref("./.github/actions/setup"))

    def test_docker_needs_digest(self):
        self.assertIsNotNone(cpa.check_ref("docker://alpine:3.20"))
        self.assertIsNone(cpa.check_ref("docker://alpine@sha256:" + "a" * 64))


class CheckTextTest(unittest.TestCase):
    def test_reports_line_numbers_for_each_unpinned_use(self):
        text = (
            "jobs:\n"
            "  a:\n"
            "    steps:\n"
            f"      - uses: actions/checkout@{SHA} # v4\n"
            "      - uses: actions/setup-node@v4\n"
            "      - name: Cache\n"
            "        uses: 'Swatinem/rust-cache@v2'\n"
        )
        violations = cpa.check_text(text, "wf.yml")
        self.assertEqual([v.line for v in violations], [5, 7])
        self.assertEqual(violations[1].ref, "Swatinem/rust-cache@v2")

    def test_comment_lines_are_ignored(self):
        self.assertEqual(cpa.check_text("# uses: actions/checkout@v4\n", "wf.yml"), [])

    def test_quoted_pinned_ref_passes(self):
        text = f'      - uses: "actions/checkout@{SHA}"  # v4\n'
        self.assertEqual(cpa.check_text(text, "wf.yml"), [])

    def test_annotation_format(self):
        violation = cpa.check_text("  - uses: a/b@main\n", "x.yml")[0]
        self.assertTrue(violation.annotation().startswith("::error file=x.yml,line=1,"))


class MainTest(unittest.TestCase):
    def run_main(self, content):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "wf.yml"
            path.write_text(content)
            out, err = io.StringIO(), io.StringIO()
            with redirect_stdout(out), redirect_stderr(err):
                code = cpa.main([str(path)])
            return code, out.getvalue()

    def test_exit_one_on_unpinned(self):
        code, out = self.run_main("steps:\n  - uses: actions/checkout@v4\n")
        self.assertEqual(code, 1)
        self.assertIn("::error", out)

    def test_exit_zero_when_pinned(self):
        code, _ = self.run_main(f"steps:\n  - uses: actions/checkout@{SHA} # v4\n")
        self.assertEqual(code, 0)

    def test_repository_workflows_are_pinned(self):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = cpa.main([])
        self.assertEqual(code, 0, out.getvalue())


if __name__ == "__main__":
    unittest.main()
