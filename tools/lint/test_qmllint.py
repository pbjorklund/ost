"""Tests for tools/lint/qmllint.py's check for files qmllint cuts short, and
for the com.ost.desktop type description it hands qmllint
(backend_qmltypes.py).

Runs the real qmllint (QMLLINT, as the wrapper finds it) on small QML files
in a scratch directory: tools/lint/lint.sh runs this before the lint itself,
in CI's container. Without qmllint the tests that need it are skipped,
except in CI, where they fail.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import backend_qmltypes  # noqa: E402
import qmllint  # noqa: E402

HAVE_QMLLINT = shutil.which(qmllint.QMLLINT) is not None
if not HAVE_QMLLINT and os.environ.get("CI") == "true":
    raise SystemExit(f"test_qmllint: no qmllint at {qmllint.QMLLINT}")

# A `const` in an arrow function nested in a QML function: what Qt 6.10
# and 6.11's qmllint stop at.
NESTED_CONST = "    function rows(list) { return list.map(p => { const name = p.name; return name }) }\n"
NESTED_VAR = NESTED_CONST.replace("const", "var")
UNQUALIFIED = "    function first() { return undefinedByAnyone }\n"


def qml(*members):
    return "import QtQuick\n\nItem {\n" + "".join(members) + "}\n"


class WithCanary(unittest.TestCase):
    def test_canary_goes_before_the_root_objects_closing_brace(self):
        text = qml(UNQUALIFIED) + "// trailing comment\n"
        out, line = qmllint.with_canary(text)
        lines = out.split("\n")
        self.assertEqual(lines[line - 1], qmllint.CANARY)
        self.assertEqual(lines[line], "}")
        # Every line before the closing brace keeps its number.
        before = text.split("\n")
        brace = before.index("}")
        self.assertEqual(lines[:brace], before[:brace])

    def test_braces_in_trailing_comments_dont_count(self):
        for tail in ("// example: { a: 1 }\n", "/* } */\n// }\n"):
            out, line = qmllint.with_canary(qml(UNQUALIFIED) + tail)
            lines = out.split("\n")
            self.assertEqual((lines[line - 1], lines[line]), (qmllint.CANARY, "}"), tail)
        out, line = qmllint.with_canary(qml(UNQUALIFIED)[:-1] + " // end {x}\n")
        self.assertEqual(out.split("\n")[line - 1], qmllint.CANARY)
        self.assertTrue(out.split("\n")[line].startswith("} // end"))

    def test_no_brace(self):
        self.assertEqual(qmllint.with_canary("import QtQuick\n"), (None, 0))


class CutShortProblems(unittest.TestCase):
    @staticmethod
    def result(rel, cut):
        return (rel, [], None, cut)

    def test_cut_short_file_fails_unless_allowed(self):
        results = [self.result("a.qml", True), self.result("b.qml", True), self.result("c.qml", False)]
        self.assertEqual(qmllint.cut_short_problems(results, {"b.qml": "why"}), (["a.qml"], []))

    def test_allowed_file_that_errored_is_not_called_analysed(self):
        results = [("a.qml", [], "qmllint crashed (signal 11)", False)]
        self.assertEqual(qmllint.cut_short_problems(results, {"a.qml": "why"}), ([], []))

    def test_allowed_file_analysed_to_the_end_must_come_off_the_list(self):
        results = [self.result("a.qml", False)]
        self.assertEqual(qmllint.cut_short_problems(results, {"a.qml": "why", "z.qml": "not linted"}), ([], ["a.qml"]))

    def test_allow_list_is_empty_or_explained(self):
        for rel, why in qmllint.CUT_SHORT_ALLOWED.items():
            self.assertTrue(rel.startswith("desktop/qml/") and why.strip(), rel)


BRIDGE = """
#[cxx_qt::bridge]
pub mod qobject {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// Signed in.
        #[qproperty(bool, signed_in)]
        #[qproperty(QString, call_e2ee)]
        type Probe = super::ProbeRust;
        #[base = QQuickItem]
        #[qobject]
        #[qml_element]
        type Painted = super::PaintedRust;
    }
    extern "RustQt" {
        /// Open a link.
        #[qinvokable]
        fn open_external(self: &Probe, url: &QString, raise: bool) -> bool;
        #[qinvokable]
        #[cxx_name = "loadOlderActivity"]
        fn load_older(
            self: Pin<&mut Probe>,
        );
        #[qsignal]
        fn banner_requested(self: Pin<&mut Probe>, json: QString);
        #[inherit]
        #[qsignal]
        #[cxx_name = "widthChanged"]
        fn width_changed(self: Pin<&mut Painted>);
        /// Not for QML.
        fn helper(self: &Probe);
    }
}
"""


class BackendTypes(unittest.TestCase):
    def test_bridge_objects_and_members(self):
        objs = {o["name"]: o for o in backend_qmltypes.objects(BRIDGE)}
        self.assertEqual(sorted(objs), ["Painted", "Probe"])
        probe = objs["Probe"]
        self.assertEqual(probe["properties"], [("signedIn", "bool"), ("callE2Ee", "QString")])
        self.assertEqual(
            probe["methods"],
            [("openExternal", "bool", [("url", "QString"), ("raise", "bool")]), ("loadOlderActivity", "", [])],
        )
        self.assertEqual(probe["signals"], [("bannerRequested", [("json", "QString")])])
        # An inherited signal is the base type's own.
        self.assertEqual(objs["Painted"]["base"], "QQuickItem")
        self.assertEqual(objs["Painted"]["signals"], [])

    def test_description_lists_every_member_once(self):
        text = backend_qmltypes.qmltypes(backend_qmltypes.objects(BRIDGE))
        members = backend_qmltypes.members_of_qmltypes(text)
        self.assertEqual(
            members["Probe"],
            {
                "signedIn",
                "signedInChanged",
                "setSignedIn",
                "callE2Ee",
                "callE2EeChanged",
                "setCallE2Ee",
                "openExternal",
                "loadOlderActivity",
                "bannerRequested",
            },
        )
        self.assertIn('exports: ["com.ost.desktop/Probe 1.0"]', text)

    def test_check_names_what_the_build_has_and_we_dont(self):
        with tempfile.TemporaryDirectory() as d:
            src = os.path.join(d, "src")
            os.makedirs(src)
            with open(os.path.join(src, "probe.rs"), "w", encoding="utf-8") as f:
                f.write(BRIDGE)
            built = os.path.join(d, "plugin.qmltypes")
            text = backend_qmltypes.qmltypes(backend_qmltypes.objects(BRIDGE))
            with open(built, "w", encoding="utf-8") as f:
                f.write(text)
            self.assertEqual(backend_qmltypes.check(built, src), "")
            with open(built, "w", encoding="utf-8") as f:
                f.write(text.replace('name: "openExternal"', 'name: "openExternally"'))
            diff = backend_qmltypes.check(built, src)
            self.assertIn("Probe: the build has openExternally", diff)
            self.assertIn("generated description has openExternal,", diff + ",")

    def test_the_tree_bridges_all_have_their_objects(self):
        names = {o["name"] for o in backend_qmltypes.all_objects()}
        self.assertTrue(
            {
                "Backend",
                "ChatBackend",
                "CallBackend",
                "SettingsBackend",
                "CalendarBackend",
                "FilesBackend",
                "AppHostBackend",
            }
            <= names,
            names,
        )

    @unittest.skipUnless(HAVE_QMLLINT, "no qmllint")
    def test_qmllint_checks_backend_members(self):
        with tempfile.TemporaryDirectory() as d:
            backend_qmltypes.write(os.path.join(d, "types"))
            path = os.path.join(d, "Probe.qml")
            with open(path, "w", encoding="utf-8") as f:
                f.write(
                    "import QtQuick\nimport com.ost.desktop\n\nItem {\n    Backend { id: be }\n"
                    "    property bool a: be.signedIn\n    property var b: be.noSuchMember\n}\n"
                )
            out = os.path.join(d, "out.json")
            subprocess.run(
                [qmllint.QMLLINT, "-I", os.path.join(d, "types"), "--json", out, path], capture_output=True, check=False
            )
            with open(out, encoding="utf-8") as f:
                warnings = [w for fo in json.load(f)["files"] for w in fo["warnings"]]
            self.assertEqual([(w["id"], w["line"]) for w in warnings], [("missing-property", 7)], warnings)


@unittest.skipUnless(HAVE_QMLLINT, f"no qmllint at {qmllint.QMLLINT}")
class RealQmllint(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.scratch = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.addCleanup(self.scratch.cleanup)

    def lint(self, name, text):
        path = os.path.join(self.dir.name, name)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        return qmllint.lint(path, self.scratch.name)

    def test_nested_const_is_cut_short(self):
        _, found, error, cut = self.lint("Aborts.qml", qml(UNQUALIFIED, NESTED_CONST))
        self.assertIsNone(error)
        self.assertTrue(cut)
        # What qmllint itself says about it: nothing (Qt 6.10, 6.11).
        self.assertEqual(found, [])

    def test_nested_for_of_const_is_cut_short(self):
        loop = "    function f(list) { return () => { for (const p of list) console.log(p) } }\n"
        self.assertTrue(self.lint("Loops.qml", qml(loop))[3])

    def test_cut_short_in_a_later_object_keeps_earlier_findings(self):
        text = qml(UNQUALIFIED, "    Item {\n", NESTED_CONST, "    }\n")
        _, found, error, cut = self.lint("Partial.qml", text)
        self.assertIsNone(error)
        self.assertTrue(cut)
        self.assertEqual([(cat, line) for cat, line, _ in found], [("unqualified", 4)])

    def test_whole_file_reports_its_findings_without_the_canary(self):
        _, found, error, cut = self.lint("Whole.qml", qml(UNQUALIFIED, NESTED_VAR))
        self.assertIsNone(error)
        self.assertFalse(cut)
        self.assertEqual([(cat, line) for cat, line, _ in found], [("unqualified", 4)])

    def test_canary_counts_in_a_file_that_turns_unqualified_off(self):
        text = "// qmllint disable unqualified\n" + qml(UNQUALIFIED)
        _, found, error, cut = self.lint("Quiet.qml", text)
        self.assertIsNone(error)
        self.assertFalse(cut)
        self.assertEqual(found, [])

    def test_sibling_types_resolve_and_the_source_is_untouched(self):
        sibling = os.path.join(self.dir.name, "Badge.qml")
        with open(sibling, "w", encoding="utf-8") as f:
            f.write(qml())
        text = qml("    Badge {}\n")
        _, found, error, cut = self.lint("UsesBadge.qml", text)
        self.assertIsNone(error)
        self.assertFalse(cut)
        self.assertEqual(found, [])
        with open(os.path.join(self.dir.name, "UsesBadge.qml"), encoding="utf-8") as f:
            self.assertEqual(f.read(), text)
        self.assertEqual(sorted(os.listdir(self.dir.name)), ["Badge.qml", "UsesBadge.qml"])


if __name__ == "__main__":
    unittest.main()
