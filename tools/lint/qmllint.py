#!/usr/bin/env python3
"""qmllint over desktop/qml, against a baseline (CONTRIBUTING.md "Code style").

Runs Qt's qmllint on every .qml file (one process per file, in parallel, so
a crash in one file is reported, not fatal) and counts its findings per file
and per category. CI fails when a file has more findings of a category than
tools/lint/qmllint-baseline.json allows, so new QML adds no new findings
while the existing ones are worked down; a file with fewer than its baseline
says so, and `--update` lowers the baseline to match.

The baseline holds the existing findings of categories that need a large
rewrite (mostly `unqualified`: a delegate or component reading an outer id or
property without `required property`), and the ones qmllint can't settle
without the build's own types (the `com.ost.desktop` module that Rust
registers: VideoFrame, RichText, backend's properties). Categories that are
bugs whatever the type information (duplicate ids, a property shadowing a
signal, `==` coercion, comma expressions, unused imports) were fixed when
the check was added and have no baseline.

Some categories the baseline may never allow (NEVER): a finding of one
fails with any qmllint version, and --update refuses to write it. One is
`property-override` (Qt 6.11's qmllint on): a QML property or function that
redeclares a property of its Qt base type (an Item's clip, state or
enabled, a Window's active, a MediaPlayer's playing), which hides the base
property from everything that reads it as the base type.

Different Qt versions' qmllint report different findings. The baseline is
made with the qmllint CI uses (Ubuntu 26.04's Qt); with another version the
comparison is only a warning unless --strict is given. With --strict (CI
passes it, tools/lint/lint.sh) a different version fails too, so an update
of CI's Qt can't quietly turn the check into a warning: the baseline is
then remade with --update in CI's container.

qmllint can stop analysing a file part-way and still report success: Qt
6.10 and 6.11's qmllint compile the file with QML's own code generator
first, and when that rejects the file (a `let` or `const` in a function
nested inside a QML function or binding, which the lint build
visits twice and so takes for a second declaration: "Identifier x has
already been declared"), the type analysis of that object and every object
after it is skipped, and the error itself is dropped: no finding, exit 0,
`"success": true`. Every file is therefore linted with a canary appended to
its root object (CANARY: one unqualified name, in an object of its own, so it
is analysed last); a file whose canary finding is missing was cut short, and
fails the check whatever its baseline. Rewrite the construct (a `var`, or the
function moved into a `.pragma library` .js/.mjs file); a file that can't be
fixed yet goes in CUT_SHORT_ALLOWED below with its reason, and that list only
shrinks. The canary file is linted in a scratch copy of its directory under
target/ (hard links to the other files), so the source tree is never written
to.

Usage: tools/lint/qmllint.py [--update] [--strict] [--jobs N] [files...]
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
from collections import Counter
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import backend_qmltypes  # noqa: E402  (the com.ost.desktop types, from the Rust)

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
QML = os.path.join(ROOT, "desktop", "qml")
BASELINE = os.path.join(ROOT, "tools", "lint", "qmllint-baseline.json")
QMLLINT = os.environ.get("QMLLINT", "/usr/lib/qt6/bin/qmllint")
# Categories no baseline may allow (see the module comment).
NEVER = frozenset({"property-override"})
# The canary appended to each file's root object (see the module comment):
# its function reads a name nothing defines, so a file analysed to the end
# has exactly one [unqualified] finding, on the canary's line.
CANARY = "property QtObject qmllintCanary: QtObject { function qmllintCanary() { return qmllintCanaryUndefinedName } }"
# Files qmllint may stop analysing part-way, each with why it isn't fixed
# yet. Only ever remove entries: a listed file that is analysed to the end
# fails the check until it is taken off.
CUT_SHORT_ALLOWED = {}


def qmllint_version():
    out = subprocess.run([QMLLINT, "--version"], capture_output=True, text=True, check=False)
    qtpaths = os.path.join(os.path.dirname(QMLLINT), "qtpaths6")
    if not os.path.exists(qtpaths):
        qtpaths = os.path.join(os.path.dirname(QMLLINT), "qtpaths")
    qt = subprocess.run([qtpaths, "--qt-version"], capture_output=True, text=True, check=False).stdout.strip()
    return f"{out.stdout.strip()} (Qt {qt or 'unknown'})"


def code_end(text):
    """Where the file's code ends: trailing // and /* */ comments left out.

    (A `//` inside a string on the last line of code cuts it short too; the
    canary then lands in the wrong place, and the file fails loudly.)
    """
    end = len(text)
    while True:
        body = text[:end].rstrip()
        if body.endswith("*/") and body.rfind("/*") >= 0:
            end = body.rfind("/*")
            continue
        comment = body.find("//", body.rfind("\n") + 1)
        if comment < 0:
            return len(body)
        end = comment


def with_canary(text):
    """(text with CANARY before the root object's closing brace, its line)."""
    end = text.rfind("}", 0, code_end(text))
    if end < 0:
        return None, 0
    # (Re-enabled first: a file may turn [unqualified] off for its whole
    # length, as HarnessTests.qml does.)
    canary = "\n// qmllint enable unqualified\n" + CANARY + "\n"
    return text[:end] + canary + text[end:], text.count("\n", 0, end) + 3


_mirrors = threading.local()


def place(source, dest):
    """`dest` as a hard link to `source`, or a copy where links can't be made."""
    try:
        os.link(source, dest)
    except OSError:
        shutil.copy2(source, dest)


def mirror_of(directory, scratch):
    """This thread's scratch copy of `directory`'s files (hard links: qmllint
    doesn't import a directory's types from symbolic links)."""
    mirrors = _mirrors.__dict__.setdefault("by_dir", {})
    if (scratch, directory) not in mirrors:
        mirror = tempfile.mkdtemp(dir=scratch)
        for name in os.listdir(directory):
            if os.path.isfile(os.path.join(directory, name)):
                place(os.path.join(directory, name), os.path.join(mirror, name))
        mirrors[scratch, directory] = mirror
    return mirrors[scratch, directory]


def types_dir(scratch):
    """The folder holding com.ost.desktop's type description, made from the
    Rust bridges (backend_qmltypes; TASK-0664), for qmllint's -I."""
    folder = os.path.join(scratch, "types")
    if not os.path.isdir(os.path.join(folder, "com")):
        backend_qmltypes.write(folder)
    return folder


def lint(path, scratch):
    """(file, [(category, line, message)], error or None, cut short) for one file.

    The file is linted with CANARY added, as itself in a scratch copy of its
    directory (so its imports resolve as in the tree); the canary's finding
    is left out of the list, and its absence is `cut short`.
    """
    rel = os.path.relpath(path, ROOT)
    with open(path, encoding="utf-8") as f:
        text, canary_line = with_canary(f.read())
    if text is None:
        return rel, [], "no closing brace to add the qmllint canary before", False
    mirror = mirror_of(os.path.dirname(os.path.abspath(path)), scratch)
    copy = os.path.join(mirror, os.path.basename(path))
    os.unlink(copy)
    try:
        with open(copy, "w", encoding="utf-8") as f:
            f.write(text)
        with tempfile.NamedTemporaryFile(suffix=".json", dir=scratch) as tmp:
            run = subprocess.run(
                [QMLLINT, "-I", types_dir(scratch), "--json", tmp.name, copy],
                capture_output=True,
                text=True,
                check=False,
                timeout=300,
            )
            if run.returncode < 0:
                return rel, [], f"qmllint crashed (signal {-run.returncode})", False
            try:
                with open(tmp.name, encoding="utf-8") as f:
                    data = json.load(f)
            except (OSError, ValueError):
                return rel, [], f"qmllint wrote no report (exit {run.returncode}): {run.stderr.strip()[:300]}", False
    finally:
        os.unlink(copy)
        place(path, copy)
    found, canary = [], []
    for entry in data.get("files", []):
        for w in entry.get("warnings", []):
            item = (w.get("id") or w.get("type", "unknown"), w.get("line", 0), w.get("message", ""))
            (canary if item[1] == canary_line else found).append(item)
    if any(cat != "unqualified" for cat, _, _ in canary) or len(canary) > 1:
        return rel, found, f"the qmllint canary itself drew findings: {canary}", False
    return rel, found, None, not canary


def cut_short_problems(results, allowed):
    """([files cut short and not allowed], [allowed files analysed to the end])."""
    cut = {rel for rel, _, error, short in results if short and not error}
    linted = {rel for rel, _, error, _ in results if not error}
    return sorted(cut - set(allowed)), sorted(rel for rel in allowed if rel in linted and rel not in cut)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--update", action="store_true", help="rewrite the baseline from this run")
    ap.add_argument(
        "--strict",
        action="store_true",
        help="fail on new findings even with another qmllint version, and on another version itself",
    )
    ap.add_argument("--jobs", type=int, default=os.cpu_count() or 2)
    ap.add_argument("files", nargs="*", help="only these .qml files (default: all of desktop/qml)")
    args = ap.parse_args()

    files = args.files or sorted(os.path.join(QML, f) for f in os.listdir(QML) if f.endswith(".qml"))
    version = qmllint_version()
    os.makedirs(os.path.join(ROOT, "target"), exist_ok=True)
    with (
        tempfile.TemporaryDirectory(prefix="qmllint-", dir=os.path.join(ROOT, "target")) as scratch,
        ThreadPoolExecutor(max_workers=args.jobs) as pool,
    ):
        types_dir(scratch)  # (made once, before the threads read it)
        results = list(pool.map(lambda path: lint(path, scratch), files))

    try:
        with open(BASELINE, encoding="utf-8") as f:
            baseline = json.load(f)
    except FileNotFoundError:
        baseline = {"qmllint": None, "files": {}}
    same_version = baseline.get("qmllint") == version
    strict = args.strict or same_version

    counts = {}
    errors = []
    for rel, found, error, _ in results:
        if error:
            errors.append(f"{rel}: {error}")
        c = Counter(cat for cat, _, _ in found)
        if c:
            counts[rel] = dict(sorted(c.items()))

    never = [(rel, line, cat, msg) for rel, found, _, _ in results for cat, line, msg in found if cat in NEVER]
    for rel, line, cat, msg in never:
        print(f"::error file={rel},line={line}::qmllint: [{cat}] {msg} (no baseline may allow this category)")

    cut, stale = cut_short_problems(results, CUT_SHORT_ALLOWED)
    for rel in cut:
        print(
            f"::error file={rel}::qmllint stopped analysing this file part-way and reported success, so its "
            "findings from there on are unchecked: usually a `let` or `const` in a function nested "
            "in a QML function or binding (use `var`, or move the function to a .pragma library .js/.mjs file; "
            "tools/lint/qmllint.py's module comment)"
        )
    for rel in stale:
        print(
            f"{'::error file=' + rel + '::' if strict else ''}qmllint: {rel} is analysed to the end now; "
            "take it off CUT_SHORT_ALLOWED in tools/lint/qmllint.py"
        )

    if args.update:
        if never or cut:
            print("qmllint: baseline not written: fix the findings above first", file=sys.stderr)
            return 1
        files_out = dict(baseline.get("files", {})) if args.files else {}
        for rel, _, _, _ in results:
            files_out.pop(rel, None)
        files_out.update(counts)
        with open(BASELINE, "w", encoding="utf-8") as f:
            json.dump({"qmllint": version, "files": dict(sorted(files_out.items()))}, f, indent=1)
            f.write("\n")
        print(f"qmllint: baseline written ({sum(sum(c.values()) for c in files_out.values())} findings, {version})")
        for e in errors:
            print(f"qmllint: {e}", file=sys.stderr)
        return 1 if errors else 0

    new, fewer = [], []
    by_file = {rel: found for rel, found, _, _ in results}
    for rel, c in sorted(counts.items()):
        allowed = baseline["files"].get(rel, {})
        for cat, n in c.items():
            if cat not in NEVER and n > allowed.get(cat, 0):
                new.append((rel, cat, n, allowed.get(cat, 0)))
    for rel, allowed in sorted(baseline["files"].items()):
        if rel not in by_file:
            continue
        for cat, n in allowed.items():
            if counts.get(rel, {}).get(cat, 0) < n:
                fewer.append((rel, cat, counts.get(rel, {}).get(cat, 0), n))

    for rel, cat, n, was in new:
        print(f"::error file={rel}::qmllint: {n} [{cat}] finding(s), the baseline allows {was}:")
        for c, line, msg in by_file[rel]:
            if c == cat:
                print(f"  {rel}:{line}: [{cat}] {msg}")
    for e in errors:
        print(f"::error::qmllint: {e}")
    if fewer:
        print(f"qmllint: {len(fewer)} file/category pair(s) now below the baseline; to lower it, run")
        print("  tools/lint/qmllint.py --update")
        for rel, cat, n, was in fewer[:20]:
            print(f"  {rel}: [{cat}] {n} (baseline {was})")
    total = sum(sum(c.values()) for c in counts.values())
    print(f"qmllint: {len(results)} files, {total} findings, {len(new)} above the baseline ({version})")
    if not same_version:
        if args.strict:
            print(
                f"::error::qmllint: the baseline was made with {baseline.get('qmllint')}; this is {version}. "
                "Remake it with this qmllint (tools/lint/qmllint.py --update, in CI's container) "
                "and check what changed."
            )
            return 1
        print(
            f"qmllint: the baseline was made with {baseline.get('qmllint')}; this is {version}, "
            "so new findings are only reported"
        )
    return 1 if (new and strict) or errors or never or cut or (stale and strict) else 0


if __name__ == "__main__":
    sys.exit(main())
