#!/bin/sh
# The QML unit tests: every tst_*.qml in the repository (desktop/tests and
# anywhere else; target/, vendor/, .git and node_modules aside), each run
# on its own by Qt's qmltestrunner, offscreen with Qt Quick's software
# renderer (CI runners have no display or GPU) and without the QML disk
# cache (each run compiles the QML it is given). CI runs it in the Lint job
# (.github/workflows/ci.yml); CONTRIBUTING.md and docs/testing/qml-tests.md
# say how to write and run them.
#
# Usage: tools/ci/qml-tests.sh [tst_file.qml...]   (default: every one found)
#
# Fails when a test fails or skips, when a file doesn't load, when a file
# runs no test function, and when there are no tests at all: the step can't
# pass by testing nothing. QMLTESTRUNNER overrides the runner (default
# /usr/lib/qt6/bin/qmltestrunner, where Debian, Ubuntu and Arch install it,
# else the one in qtpaths6's Qt binaries folder).
set -eu
cd "$(dirname "$0")/../.."
runner=${QMLTESTRUNNER:-/usr/lib/qt6/bin/qmltestrunner}
if [ -z "${QMLTESTRUNNER:-}" ] && [ ! -x "$runner" ] && command -v qtpaths6 > /dev/null; then
  runner=$(qtpaths6 --query QT_INSTALL_BINS)/qmltestrunner
fi
[ -x "$runner" ] || { echo "::error::qmltestrunner not found at $runner (Ubuntu: qt6-declarative-dev-tools and qml6-module-qttest)"; exit 1; }

list=$(mktemp)
out=$(mktemp)
trap 'rm -f "$list" "$out"' EXIT
if [ $# -gt 0 ]; then
  printf '%s\n' "$@" > "$list"
else
  find . \( -path ./target -o -path ./vendor -o -path ./.git -o -name node_modules \) -prune \
    -o -type f -name 'tst_*.qml' -print | sed 's#^\./##' | LC_ALL=C sort > "$list"
fi
total=$(grep -c . "$list" || true)
if [ "$total" = 0 ]; then
  echo "::error::no QML tests (tst_*.qml) found: the QML test step would test nothing"
  exit 1
fi

export QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QML_DISABLE_DISK_CACHE=1
failed=0
while IFS= read -r f; do
  echo "== $f"
  set +e
  timeout 120 "$runner" -input "$f" -o -,txt > "$out" 2>&1
  status=$?
  set -e
  cat "$out"
  # Test functions that ran (initTestCase and cleanupTestCase always "pass").
  ran=$(grep -E '^(PASS|FAIL!|XFAIL|XPASS|SKIP|BPASS|BFAIL|BXPASS|BXFAIL) +: ' "$out" \
          | grep -cvE '::(initTestCase|cleanupTestCase)\(\)' || true)
  if [ "$status" != 0 ]; then
    echo "::error file=$f::QML tests failed (qmltestrunner exit $status)"
    failed=$((failed + 1))
  elif [ "$ran" = 0 ]; then
    echo "::error file=$f::ran no test function: a TestCase needs test_ functions, and a when: that comes true"
    failed=$((failed + 1))
  elif grep -qE '^SKIP +: ' "$out"; then
    echo "::error file=$f::a QML test skipped: in CI that is a test that never runs"
    failed=$((failed + 1))
  fi
done < "$list"

if [ "$failed" != 0 ]; then
  echo "::error::$failed of $total QML test files failed"
  exit 1
fi
echo "all $total QML test files passed"
