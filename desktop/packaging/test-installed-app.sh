#!/bin/sh
# Check that the installed ost-desktop and teams-cli run (as root, in the
# container of the distribution they were built for, once its package
# manager has installed them: test-deb-install.sh, test-rpm-install.sh):
#
#   sh desktop/packaging/test-installed-app.sh
#
# - `ost-desktop --version` and `teams-cli --version` name Cargo.toml's
#   version;
# - ldd finds every shared library of the two apps and of QtWebEngine's
#   helper process;
# - the desktop app starts headless (offscreen QPA) and is still running
#   after $OST_START_SECONDS seconds (default 30), and its output names no
#   missing library, Qt plugin or QML module;
# - it shows a local page in Qt WebEngine and runs script in it
#   (ost-desktop --check-web).
set -eu
SRC=$(cd "$(dirname "$0")/../.." && pwd)
WAIT=${OST_START_SECONDS:-30}
# shellcheck source=/dev/null  # the build container's, read at run time
. /etc/os-release

v=$(sed -n 's/^version = "\(.*\)"/\1/p' "$SRC/Cargo.toml" | head -n 1)
for app in ost-desktop teams-cli; do
  out=$("$app" --version)
  echo "$app --version: $out"
  [ "$out" = "$app $v" ] || { echo "::error::$app --version printed '$out', expected '$app $v'"; exit 1; }
done

# QtWebEngine's helper: Debian's, Fedora's and openSUSE's places.
helper=
for p in /usr/lib/qt6/libexec /usr/lib64/qt6/libexec /usr/libexec/qt6 /usr/lib/x86_64-linux-gnu/qt6/libexec; do
  [ -x "$p/QtWebEngineProcess" ] && { helper=$p/QtWebEngineProcess; break; }
done
[ -n "$helper" ] || { echo "::error::QtWebEngineProcess isn't installed"; exit 1; }
missing=0
for f in "$(command -v ost-desktop)" "$(command -v teams-cli)" "$helper"; do
  if ldd "$f" | grep 'not found'; then echo "::error::$f lacks a shared library"; missing=1; fi
done
[ "$missing" = 0 ]

# A fresh home, so the run is a first start (Microsoft's sign-in page in
# QtWebEngine), with nothing from an earlier run. Root in a container:
# Chromium's sandbox needs user namespaces it doesn't get there.
T=$(mktemp -d)
mkdir -m 700 "$T/run"
log="$T/stderr.log"
set +e
env HOME="$T" XDG_RUNTIME_DIR="$T/run" XDG_CONFIG_HOME="$T/config" XDG_STATE_HOME="$T/state" \
  XDG_CACHE_HOME="$T/cache" XDG_DATA_HOME="$T/data" BROWSER=/bin/true \
  QT_QPA_PLATFORM=offscreen QTWEBENGINE_DISABLE_SANDBOX=1 \
  timeout -k 5 "$WAIT" ost-desktop >"$log" 2>&1
status=$?
set -e
echo "== ost-desktop, offscreen, ${WAIT} s: exit $status; its output:"
cat "$log"
echo "== its log:"
tail -n 40 "$T/state/ost/ost-desktop.log" 2>/dev/null || true
# 124: still running when timeout stopped it, as a started app is.
[ "$status" = 124 ] || { echo "::error::ost-desktop exited ($status) before ${WAIT} s"; exit 1; }
if grep -E -i 'error while loading shared libraries|cannot open shared object|Cannot load library|Could not (load|find) the Qt platform plugin|module "[^"]*" is not installed|plugin cannot be loaded|failed to load component' "$log"; then
  echo "::error::ost-desktop is missing a library, plugin or QML module"
  exit 1
fi

# A local page in Qt WebEngine, with script run in it (ost-desktop
# --check-web, TASK-0794): the helper process, its resources and locales are
# installed and work, whatever the start above showed.
set +e
env HOME="$T" XDG_RUNTIME_DIR="$T/run" XDG_CONFIG_HOME="$T/config" XDG_STATE_HOME="$T/state" \
  XDG_CACHE_HOME="$T/cache" XDG_DATA_HOME="$T/data" BROWSER=/bin/true \
  QT_QPA_PLATFORM=offscreen QTWEBENGINE_DISABLE_SANDBOX=1 \
  timeout -k 5 120 ost-desktop --check-web >"$T/check-web.log" 2>&1
status=$?
set -e
echo "== ost-desktop --check-web: exit $status"
grep 'check-web:' "$T/check-web.log" || cat "$T/check-web.log"
[ "$status" = 0 ] || { echo "::error::ost-desktop can't show a page in Qt WebEngine (--check-web: exit $status)"; exit 1; }
echo "== ost-desktop and teams-cli install and run on $PRETTY_NAME"
