"""Unit tests for scripts/static_analysis/check_suppressions.py (stdlib unittest)."""

import datetime as dt
import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import check_suppressions as cs  # noqa: E402

TODAY = dt.date(2026, 12, 22)
REASON = "Transitive via soroban-sdk; native test host only."


def deny(ignore_lines="", extra=""):
    return (
        "[advisories]\n"
        "ignore = [\n"
        f"{ignore_lines}"
        "]\n"
        "[licenses]\n"
        'allow = ["MIT"]\n'
        "exceptions = []\n"
        "[sources]\n"
        'allow-registry = ["https://github.com/rust-lang/crates.io-index"]\n'
        "allow-git = []\n"
        f"{extra}"
    )


def messages(problems):
    return [p.message for p in problems]


class ExpiryTest(unittest.TestCase):
    def test_valid_expiry(self):
        self.assertIsNone(cs.check_expiry("2027-03-31", TODAY))

    def test_expiry_today_is_still_valid(self):
        self.assertIsNone(cs.check_expiry("2026-12-22", TODAY))

    def test_expired(self):
        self.assertIn("expired", cs.check_expiry("2026-12-21", TODAY))

    def test_missing(self):
        self.assertIn("missing", cs.check_expiry(None, TODAY))
        self.assertIn("missing", cs.check_expiry("", TODAY))

    def test_bad_format(self):
        self.assertIn("YYYY-MM-DD", cs.check_expiry("31/03/2027", TODAY))
        self.assertIn("not a valid date", cs.check_expiry("2027-02-30", TODAY))

    def test_too_far_ahead(self):
        self.assertIn("days ahead", cs.check_expiry("2028-01-01", TODAY))


class ReasonTest(unittest.TestCase):
    def test_reason_required(self):
        self.assertIsNotNone(cs.check_reason(None))
        self.assertIsNotNone(cs.check_reason("  "))
        self.assertIsNotNone(cs.check_reason("ok"))

    def test_todo_rejected(self):
        self.assertIn("TODO", cs.check_reason("TODO: write the reason later"))

    def test_real_reason_accepted(self):
        self.assertIsNone(cs.check_reason(REASON))


class DenyAdvisoriesTest(unittest.TestCase):
    def test_complete_entry_passes(self):
        text = deny(f'    {{ id = "RUSTSEC-2024-0436", reason = "{REASON}", expiry = "2027-03-31" }},\n')
        self.assertEqual(cs.check_deny(text, "deny.toml", TODAY), [])

    def test_bare_id_string_fails(self):
        text = deny('    "RUSTSEC-2024-0436",\n')
        problems = cs.check_deny(text, "deny.toml", TODAY)
        self.assertEqual(len(problems), 1)
        self.assertIn("must be a table", problems[0].message)
        self.assertEqual(problems[0].line, 3)

    def test_missing_reason_fails(self):
        text = deny('    { id = "RUSTSEC-2024-0436", expiry = "2027-03-31" },\n')
        self.assertIn("missing reason", messages(cs.check_deny(text, "deny.toml", TODAY))[0])

    def test_missing_expiry_fails(self):
        text = deny(f'    {{ id = "RUSTSEC-2024-0436", reason = "{REASON}" }},\n')
        self.assertIn("missing expiry", messages(cs.check_deny(text, "deny.toml", TODAY))[0])

    def test_expired_entry_fails(self):
        text = deny(f'    {{ id = "RUSTSEC-2024-0436", reason = "{REASON}", expiry = "2026-01-01" }},\n')
        problems = cs.check_deny(text, "deny.toml", TODAY)
        self.assertIn("RUSTSEC-2024-0436", problems[0].message)
        self.assertIn("expired", problems[0].message)

    def test_yanked_crate_entry_is_checked(self):
        text = deny('    { crate = "spin@0.9.8", reason = "short" , expiry = "2027-01-01" },\n')
        self.assertIn("spin@0.9.8", messages(cs.check_deny(text, "deny.toml", TODAY))[0])

    def test_comments_and_brackets_in_strings_do_not_confuse_line_mapping(self):
        text = deny(
            "    # reviewed 2026-12-22\n"
            f'    {{ id = "A", reason = "{REASON} [see #1319]", expiry = "2027-03-31" }},\n'
            '    { id = "B", reason = "", expiry = "2027-03-31" },\n'
        )
        problems = cs.check_deny(text, "deny.toml", TODAY)
        self.assertEqual(len(problems), 1)
        self.assertEqual(problems[0].line, 5)

    def test_unparseable_toml(self):
        self.assertIn("cannot parse", cs.check_deny("[advisories\n", "deny.toml", TODAY)[0].message)


class DenyCommentedArraysTest(unittest.TestCase):
    def test_license_exception_needs_comment(self):
        text = deny().replace(
            "exceptions = []",
            'exceptions = [\n    { crate = "ring", allow = ["OpenSSL"] },\n]',
        )
        self.assertIn("trailing", messages(cs.check_deny(text, "deny.toml", TODAY))[0])

    def test_license_exception_with_comment_passes(self):
        text = deny().replace(
            "exceptions = []",
            'exceptions = [\n    { crate = "ring", allow = ["OpenSSL"] },'
            f"  # reason: {REASON}; expiry: 2027-03-31\n]",
        )
        self.assertEqual(cs.check_deny(text, "deny.toml", TODAY), [])

    def test_license_exception_with_expired_comment_fails(self):
        text = deny().replace(
            "exceptions = []",
            'exceptions = [\n    { crate = "ring", allow = ["OpenSSL"] },'
            f"  # reason: {REASON}; expiry: 2026-06-01\n]",
        )
        self.assertIn("expired", messages(cs.check_deny(text, "deny.toml", TODAY))[0])

    def test_extra_git_source_needs_comment(self):
        text = deny().replace(
            "allow-git = []", 'allow-git = [\n    "https://github.com/example/fork",\n]'
        )
        self.assertIn("sources.allow-git", messages(cs.check_deny(text, "deny.toml", TODAY))[0])

    def test_crates_io_registry_needs_no_comment(self):
        self.assertEqual(cs.check_deny(deny(), "deny.toml", TODAY), [])

    def test_extra_registry_needs_comment(self):
        text = deny().replace(
            'allow-registry = ["https://github.com/rust-lang/crates.io-index"]',
            'allow-registry = [\n    "https://github.com/rust-lang/crates.io-index",\n'
            '    "https://example.com/index",\n]',
        )
        problems = cs.check_deny(text, "deny.toml", TODAY)
        self.assertEqual(len(problems), 1)
        self.assertIn("allow-registry", problems[0].message)

    def test_skip_entries_must_be_one_per_line(self):
        text = deny(extra='[bans]\nskip = [{ crate = "a@1" }, { crate = "b@1" }]\n')
        self.assertTrue(any("one bans.skip entry per line" in m for m in messages(cs.check_deny(text, "deny.toml", TODAY))))


class BaselineTest(unittest.TestCase):
    def entry(self, **overrides):
        entry = {
            "detector": "unsafe-unwrap",
            "file": "creator-keys/src/lib.rs",
            "fingerprint": "0123456789abcdef",
            "reason": REASON,
            "expiry": "2027-03-31",
        }
        entry.update(overrides)
        return json.dumps({"version": 1, "findings": [entry]})

    def test_complete_entry_passes(self):
        self.assertEqual(cs.check_baseline(self.entry(), "b.json", TODAY), [])

    def test_empty_baseline_passes(self):
        self.assertEqual(cs.check_baseline('{"version": 1, "findings": []}', "b.json", TODAY), [])

    def test_missing_reason_and_expiry_fail(self):
        problems = messages(cs.check_baseline(self.entry(reason="", expiry=""), "b.json", TODAY))
        self.assertEqual(len(problems), 2)

    def test_expired_entry_fails(self):
        self.assertIn("expired", messages(cs.check_baseline(self.entry(expiry="2026-12-01"), "b.json", TODAY))[0])

    def test_missing_fingerprint_fails(self):
        self.assertIn("fingerprint", messages(cs.check_baseline(self.entry(fingerprint=""), "b.json", TODAY))[0])

    def test_invalid_json_fails(self):
        self.assertIn("invalid JSON", messages(cs.check_baseline("{", "b.json", TODAY))[0])


class RustSourceTest(unittest.TestCase):
    def test_scout_allow_needs_comment(self):
        src = "#[scout_allow(unsafe_unwrap)]\nfn f() {}\n"
        problems = cs.check_rust_source(src, "a.rs", TODAY)
        self.assertEqual(problems[0].line, 1)

    def test_scout_allow_with_comment_passes(self):
        src = (
            f"// scout-suppress: reason: {REASON}; expiry: 2027-03-31\n"
            "#[scout_allow(unsafe_unwrap)]\nfn f() {}\n"
        )
        self.assertEqual(cs.check_rust_source(src, "a.rs", TODAY), [])

    def test_comment_above_stacked_attributes_counts(self):
        src = (
            f"// scout-suppress: reason: {REASON}; expiry: 2027-03-31\n"
            "#[allow(dead_code)]\n#[scout_allow(unsafe_unwrap)]\nfn f() {}\n"
        )
        self.assertEqual(cs.check_rust_source(src, "a.rs", TODAY), [])

    def test_expired_scout_allow_fails(self):
        src = (
            f"// scout-suppress: reason: {REASON}; expiry: 2026-12-01\n"
            "#[scout_allow(unsafe_unwrap)]\n"
        )
        self.assertIn("expired", messages(cs.check_rust_source(src, "a.rs", TODAY))[0])


class MainTest(unittest.TestCase):
    def run_main(self, deny_text, baseline=None, rust=None):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "deny.toml").write_text(deny_text)
            if baseline is not None:
                path = root / "scripts" / "static_analysis" / "scout-baseline.json"
                path.parent.mkdir(parents=True)
                path.write_text(baseline)
            if rust is not None:
                (root / "src").mkdir()
                (root / "src" / "lib.rs").write_text(rust)
                (root / "target").mkdir()
                (root / "target" / "gen.rs").write_text("#[scout_allow(x)]\n")
            out, err = io.StringIO(), io.StringIO()
            with redirect_stdout(out), redirect_stderr(err):
                code = cs.main(["--root", tmp, "--today", TODAY.isoformat()])
            return code, out.getvalue()

    def test_clean_tree_passes(self):
        code, _ = self.run_main(deny(), '{"version": 1, "findings": []}', "fn f() {}\n")
        self.assertEqual(code, 0)

    def test_failures_are_annotated(self):
        code, out = self.run_main(deny('    "RUSTSEC-2024-0436",\n'))
        self.assertEqual(code, 1)
        self.assertIn("::error file=deny.toml,line=3", out)

    def test_target_directory_is_skipped_but_sources_checked(self):
        code, out = self.run_main(deny(), None, "#[scout_allow(unsafe_unwrap)]\n")
        self.assertEqual(code, 1)
        self.assertIn("src/lib.rs", out)
        self.assertNotIn("target/gen.rs", out)

    def test_missing_deny_toml_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = io.StringIO()
            with redirect_stdout(out), redirect_stderr(io.StringIO()):
                code = cs.main(["--root", tmp, "--today", TODAY.isoformat()])
        self.assertEqual(code, 1)

    def test_repository_suppressions_are_valid_today(self):
        out = io.StringIO()
        with redirect_stdout(out), redirect_stderr(io.StringIO()):
            code = cs.main(["--today", TODAY.isoformat()])
        self.assertEqual(code, 0, out.getvalue())


if __name__ == "__main__":
    unittest.main()
