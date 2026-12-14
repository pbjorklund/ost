#!/bin/sh
# OST's linters for everything but Rust (CONTRIBUTING.md "Code style"); CI
# runs each part in ci.yml's "Lint" job, and `just lint` runs them all with
# Clippy. Usage: tools/lint/lint.sh [qml|cpp|js|sh|py|cov|all]...
#
#   qml  qmllint over desktop/qml, against tools/lint/qmllint-baseline.json
#   cpp  clang-format (Qt style, .clang-format) and clang-tidy
#        (desktop/src/.clang-tidy) over desktop/src/*.cpp and *.h
#   js   ESLint (eslint.config.mjs) over the .js and .mjs files; needs
#        `npm ci --prefix tools/lint` once
#   sh   ShellCheck over every shell script
#   py   Ruff (ruff.toml) over every Python tool
#   cov  Rust test code is marked to stay out of the coverage figures
#        (tools/lint/coverage_off.py; --fix there adds what's missing)
#
# Every part fails on any finding. Tools are found on PATH, or set
# QMLLINT, CLANG_FORMAT, CLANG_TIDY, SHELLCHECK or RUFF.
# shellcheck disable=SC2329  # the lint_* functions are called as "lint_$part"
set -eu
cd "$(dirname "$0")/../.."
jobs=$(nproc 2>/dev/null || echo 2)

# Shell scripts: *.sh outside build output and dependencies.
shell_scripts() {
  find . \( -path ./target -o -path ./.git -o -name node_modules -o -path ./fuzz/target \) -prune \
    -o -type f -name '*.sh' -print | sort
}

lint_qml() {
  echo "== qmllint"
  # The wrapper's own tests first: its check for files qmllint cuts short
  # (tools/lint/test_qmllint.py), against this qmllint.
  python3 -m unittest tools/lint/test_qmllint.py || return 1
  # In CI (GitHub sets CI=true) a qmllint other than the baseline's fails
  # instead of warning; locally another Qt only warns.
  if [ "${CI:-}" = true ]; then
    python3 tools/lint/qmllint.py --strict --jobs "$jobs"
  else
    python3 tools/lint/qmllint.py --jobs "$jobs"
  fi
}

lint_cpp() {
  echo "== clang-format"
  "${CLANG_FORMAT:-clang-format}" --version
  # (`set -e` is off inside a function called as `lint_cpp || status=1`, so
  # each failure returns explicitly.)
  "${CLANG_FORMAT:-clang-format}" --dry-run --Werror desktop/src/*.cpp desktop/src/*.h || return 1
  echo "== clang-tidy"
  "${CLANG_TIDY:-clang-tidy}" --version | sed -n 2p
  # The same headers the build compiles against (build.rs: Qt's modules
  # and FFmpeg), as system headers so their own findings don't count.
  TIDY_FLAGS=$(pkg-config --cflags Qt6Core Qt6Gui Qt6Qml Qt6Quick Qt6QuickControls2 Qt6Multimedia \
    Qt6WebEngineQuick libavfilter libavformat libavcodec libavutil libswscale) || return 1
  TIDY_FLAGS=$(printf '%s\n' "$TIDY_FLAGS" | sed 's/-I/-isystem /g')
  export TIDY_FLAGS
  rm -f target/clang-tidy.*.log
  # shellcheck disable=SC2016  # expanded by the inner shell, once per file
  printf '%s\n' desktop/src/*.cpp | xargs -P "$jobs" -n 1 sh -c \
    '${CLANG_TIDY:-clang-tidy} --quiet "$0" -- -std=c++20 -fPIC -Idesktop/src $TIDY_FLAGS \
       > "target/clang-tidy.$(basename "$0").log" 2>&1 \
       || echo "error: clang-tidy failed on $0" >> "target/clang-tidy.$(basename "$0").log"'
  cat target/clang-tidy.*.log | grep -v 'warnings generated' > target/clang-tidy.log || true
  cat target/clang-tidy.log
  if grep -qE '(warning|error):' target/clang-tidy.log; then
    echo "::error::clang-tidy found problems (above)"
    return 1
  fi
}

lint_js() {
  echo "== ESLint"
  if [ ! -x tools/lint/node_modules/.bin/eslint ]; then
    echo "ESLint isn't installed: run npm ci --prefix tools/lint" >&2
    return 1
  fi
  tools/lint/node_modules/.bin/eslint --version
  tools/lint/node_modules/.bin/eslint --max-warnings 0 .
}

lint_sh() {
  echo "== ShellCheck"
  "${SHELLCHECK:-shellcheck}" --version | sed -n 2p
  shell_scripts | xargs "${SHELLCHECK:-shellcheck}"
}

lint_py() {
  echo "== Ruff"
  "${RUFF:-ruff}" --version
  "${RUFF:-ruff}" check . || return 1
  # OST Sans (tools/fonts/build_ost_sans.py): the shipped files are the
  # built ones, and their widths match Segoe UI's (TASK-0727).
  python3 -m unittest tools/fonts/test_ost_sans.py
}

lint_cov() {
  echo "== Test code left out of coverage"
  # The checker's own tests first (tools/lint/test_coverage_off.py).
  python3 -m unittest tools/lint/test_coverage_off.py || return 1
  python3 tools/lint/coverage_off.py
}

[ $# -gt 0 ] || set -- all
mkdir -p target
status=0
for part in "$@"; do
  case $part in
    all) for p in qml cpp js sh py cov; do "lint_$p" || status=1; done ;;
    qml|cpp|js|sh|py|cov) "lint_$part" || status=1 ;;
    *) echo "unknown part: $part (qml, cpp, js, sh, py, cov or all)" >&2; exit 2 ;;
  esac
done
exit $status
