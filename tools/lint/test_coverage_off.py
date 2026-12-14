"""Tests for tools/lint/coverage_off.py: which test-only Rust items it
finds unmarked, which it leaves alone, and what --fix adds.

tools/lint/lint.sh runs these before the check itself (`lint.sh cov`).
"""

import contextlib
import io
import os
import re
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coverage_off  # noqa: E402

ATTR = coverage_off.ATTR
# The workflow's pattern as of this check's introduction.
TEST_CODE = re.compile(r"(_tests|/src/test_support|desktop/src/call_slot_scopes)\.rs$")


def findings(text, path="src/api/thing.rs"):
    return [n for n, _ in coverage_off.check_text(path, text, TEST_CODE)]


class Predicates(unittest.TestCase):
    def test_test_only_cfgs(self):
        for p in [
            "test",
            "all(test, unix)",
            'all(feature = "audio", test)',
            'any(test, feature = "test-support")',
            "any(test)",
        ]:
            self.assertTrue(coverage_off.tests_only(p), p)

    def test_cfgs_that_build_app_code(self):
        for p in [
            'feature = "audio"',
            'any(test, all(feature = "audio", target_os = "linux"))',
            'any(test, feature = "audio")',
            "not(test)",
            'feature = "test-support"',
            "all(unix, not(test))",
        ]:
            self.assertFalse(coverage_off.tests_only(p), p)

    def test_arguments_keep_nested_lists_and_strings(self):
        self.assertEqual(
            coverage_off.top_level_args('test, all(a, b), feature = "x, y"'),
            ["test", "all(a, b)", 'feature = "x, y"'],
        )


class Check(unittest.TestCase):
    def test_an_unmarked_test_module_is_found(self):
        text = "fn app() {}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n}\n"
        self.assertEqual(findings(text), [3])
        _, message = coverage_off.check_text("src/x.rs", text, TEST_CODE)[0]
        self.assertIn(ATTR, message)

    def test_marked_items_pass_wherever_the_attribute_sits(self):
        after = f"#[cfg(test)]\n{ATTR}\nmod tests {{\n}}\n"
        before = f"{ATTR}\n#[cfg(test)]\nmod tests {{\n}}\n"
        with_docs = f"/// Helpers.\n#[cfg(test)]\n#[allow(dead_code)]\n{ATTR}\npub(crate) fn helper() {{}}\n"
        for text in (after, before, with_docs):
            self.assertEqual(findings(text), [], text)

    def test_functions_methods_and_impls_need_it(self):
        text = (
            "impl Thing {\n"
            "    #[cfg(test)]\n"
            "    pub(crate) async fn for_tests() {}\n"
            "}\n"
            '#[cfg(any(test, feature = "test-support"))]\n'
            "impl Other {}\n"
            "#[cfg(all(test, unix))]\n"
            "unsafe fn raw() {}\n"
        )
        self.assertEqual(findings(text), [2, 5, 7])

    def test_statements_and_other_items_are_left_alone(self):
        text = (
            "fn app() {\n"
            "    #[cfg(test)]\n"
            "    let x = 1;\n"
            "    #[cfg(test)]\n"
            "    if x == 1 {}\n"
            "}\n"
            "#[cfg(test)]\n"
            "static LOCK: () = ();\n"
            "#[cfg(test)]\n"
            "use std::fmt;\n"
            '#[cfg(any(test, all(feature = "audio", target_os = "linux")))]\n'
            "pub fn endpoints() {}\n"
        )
        self.assertEqual(findings(text), [])

    def test_test_modules_in_their_own_files_must_be_left_out_by_name(self):
        ok = '#[cfg(test)]\n#[path = "thing_tests.rs"]\nmod tests;\n'
        self.assertEqual(findings(ok), [])
        named = "#[cfg(test)]\nmod helpers;\n"
        # src/api/thing.rs's `mod helpers;` is src/api/thing/helpers.rs.
        self.assertEqual(findings(named), [1])
        _, message = coverage_off.check_text("src/api/thing.rs", named, TEST_CODE)[0]
        self.assertIn("src/api/thing/helpers.rs", message)
        # A crate root's module is beside it; the desktop's call-slot lint
        # is left out by name.
        lint = "#[cfg(test)]\nmod call_slot_scopes;\n"
        self.assertEqual(findings(lint, "desktop/src/main.rs"), [])
        server = '#[cfg(any(test, feature = "test-support"))]\n#[doc(hidden)]\npub mod test_support;\n'
        self.assertEqual(findings(server, "src/lib.rs"), [])


class Fix(unittest.TestCase):
    def test_fix_adds_the_line_after_the_cfg_at_its_indent(self):
        text = "impl A {\n    #[cfg(test)]\n    fn t() {}\n}\n#[cfg(test)]\nmod tests {\n}\n"
        fixed = coverage_off.fix_text(text)
        self.assertEqual(
            fixed,
            f"impl A {{\n    #[cfg(test)]\n    {ATTR}\n    fn t() {{}}\n}}\n#[cfg(test)]\n{ATTR}\nmod tests {{\n}}\n",
        )
        self.assertEqual(findings(fixed), [])
        # Already marked: unchanged.
        self.assertEqual(coverage_off.fix_text(fixed), fixed)


class Main(unittest.TestCase):
    def test_the_check_over_a_tree_fails_until_fixed(self):
        with tempfile.TemporaryDirectory() as root:
            os.makedirs(os.path.join(root, "src"))
            os.makedirs(os.path.join(root, ".github/workflows"))
            with open(os.path.join(root, ".github/workflows/coverage.yml"), "w") as f:
                f.write("env:\n  COVERAGE_TEST_CODE: '(_tests|/src/test_support)\\.rs$'\n")
            with open(os.path.join(root, "src/lib.rs"), "w") as f:
                f.write("#[cfg(test)]\nmod tests {\n}\n")
            # Files of tests aren't read.
            with open(os.path.join(root, "src/lib_tests.rs"), "w") as f:
                f.write("#[cfg(test)]\nmod inner {\n}\n")
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                self.assertEqual(coverage_off.main(["--root", root]), 1)
                self.assertEqual(coverage_off.main(["--root", root, "--fix"]), 0)
                self.assertEqual(coverage_off.main(["--root", root]), 0)
            self.assertIn("src/lib.rs:1: test-only `mod tests {`", out.getvalue())


if __name__ == "__main__":
    unittest.main()
