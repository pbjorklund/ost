#!/bin/sh
# Build OST's AppImage from a release build (cargo build --release -p
# ost-desktop; cargo build --release --bin teams-cli --features audio).
#
#   sh desktop/packaging/build-appimage.sh <version> [work dir]
#
# The AppImage runs on systems with the build machine's glibc or newer, so
# build it on the oldest system it should support (OST's releases: Ubuntu
# 26.04). It bundles Qt (QML modules, platform and Wayland plugins,
# multimedia, QtWebEngine), FFmpeg (built here from a pinned upstream
# release with only what OST uses: build-ffmpeg.sh) and
# webrtc-audio-processing; the system
# provides glibc, the C++ runtime, the GPU stack, PipeWire/ALSA/PulseAudio
# clients, D-Bus, systemd, the Wayland client libraries and OpenSSL.
#
# Needs qmake6 (QMAKE=…), curl, git, cmake, a C++ compiler, pkg-config,
# patchelf, nlohmann-json, CImg, libpng and libjpeg headers, LayerShellQt
# (liblayershellqtinterface6) and FFmpeg's build dependencies (nasm and the
# x264, dav1d, libva, libdrm, OpenSSL, zlib and nv-codec-headers development
# files) installed (build-deb.sh --deps-only plus the release workflow's
# list).
#
# The build tools, all pinned (bump them together, after checking the new
# versions' release notes):
#   - linuxdeploy and appimagetool: release files at exact versions, and the
#     AppImage runtime appimagetool embeds (it would otherwise download the
#     latest one), each checked against its SHA-256 before it runs;
#   - linuxdeploy-plugin-qt: built here from an exact commit (its only
#     versioned release predates the Wayland, networkinformation and Qt 6
#     AppRun changes OST's AppImage needs), with its submodules at the commits
#     that commit records, its build dependencies from the distribution, and
#     the library exclude list it compiles in from a pinned commit, checked
#     against its SHA-256.
# They are kept in <work dir>/tools; every run checks them again.
set -eu
V=$1
SRC=$(cd "$(dirname "$0")/../.." && pwd)
# SOURCE_DATE_EPOCH for mksquashfs (every file and the image's own time),
# a fixed locale and umask (docs/security/reproducible-builds.md).
. "$SRC/desktop/packaging/reproducible.sh"
reproducible_env "$SRC"
W=${2:-$SRC/target/appimage}
T=$W/tools
QMAKE=${QMAKE:-$(command -v qmake6 || echo /usr/lib/qt6/bin/qmake6)}
export QMAKE
LIB=$("$QMAKE" -query QT_INSTALL_LIBS)
QTP=$("$QMAKE" -query QT_INSTALL_PLUGINS)
OUT="$W/OST-$V-x86_64.AppImage"

LINUXDEPLOY_URL=https://github.com/linuxdeploy/linuxdeploy/releases/download/1-alpha-20251107-1/linuxdeploy-x86_64.AppImage
LINUXDEPLOY_SHA256=c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d
APPIMAGETOOL_URL=https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
APPIMAGETOOL_SHA256=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
RUNTIME_URL=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
RUNTIME_SHA256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
PLUGIN_QT_REPO=https://github.com/linuxdeploy/linuxdeploy-plugin-qt
PLUGIN_QT_COMMIT=9b9fca179e7312ae4a433ad6c3183d73c116180b
EXCLUDELIST_URL=https://raw.githubusercontent.com/AppImageCommunity/pkg2appimage/15a64c20dc23a0154622ba25829364323903b6b5/excludelist
EXCLUDELIST_SHA256=50db0f894f34b169c47a5cbc0c17dbab61e9edebca5bc8269a1e6ac1bf4bdad9

# fetch <url> <sha256> <file>: download once, check the hash on every run.
fetch() {
  if [ ! -f "$3" ]; then
    curl -fsSL --retry 3 -o "$3.part" "$1"
    mv "$3.part" "$3"
  fi
  if ! printf '%s  %s\n' "$2" "$3" | sha256sum -c --quiet -; then
    echo "error: $3 doesn't match its pinned SHA-256 ($1)" >&2
    rm -f "$3"
    exit 1
  fi
}

mkdir -p "$T"
fetch "$LINUXDEPLOY_URL" "$LINUXDEPLOY_SHA256" "$T/linuxdeploy-x86_64.AppImage"
fetch "$APPIMAGETOOL_URL" "$APPIMAGETOOL_SHA256" "$T/appimagetool-x86_64.AppImage"
fetch "$RUNTIME_URL" "$RUNTIME_SHA256" "$T/runtime-x86_64"
chmod +x "$T/linuxdeploy-x86_64.AppImage" "$T/appimagetool-x86_64.AppImage"

if [ "$(cat "$T/linuxdeploy-plugin-qt.commit" 2>/dev/null)" != "$PLUGIN_QT_COMMIT" ] || [ ! -x "$T/linuxdeploy-plugin-qt" ]; then
  P=$T/linuxdeploy-plugin-qt-src
  rm -rf "$P" "$T/linuxdeploy-plugin-qt" "$T/linuxdeploy-plugin-qt.commit"
  git init -q "$P"
  git -C "$P" fetch -q --depth 1 "$PLUGIN_QT_REPO" "$PLUGIN_QT_COMMIT"
  git -C "$P" checkout -q --detach FETCH_HEAD
  [ "$(git -C "$P" rev-parse HEAD)" = "$PLUGIN_QT_COMMIT" ] || { echo "error: linuxdeploy-plugin-qt isn't at $PLUGIN_QT_COMMIT" >&2; exit 1; }
  git -C "$P" submodule -q update --init --recursive
  # linuxdeploy's build downloads its library exclude list from a moving
  # branch: it reads the pinned, checked copy instead.
  fetch "$EXCLUDELIST_URL" "$EXCLUDELIST_SHA256" "$T/excludelist"
  G=$P/lib/linuxdeploy/src/core/generate-excludelist.sh
  sed -i "s|wget --quiet \"\$url\" -O -|cat '$T/excludelist'|" "$G"
  grep -q "cat '$T/excludelist'" "$G" || { echo "error: $G changed; update build-appimage.sh" >&2; exit 1; }
  # Its dependencies come from the system; nothing is fetched at build time.
  cmake -S "$P" -B "$P/build" -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=OFF -DFETCHCONTENT_FULLY_DISCONNECTED=ON >/dev/null
  cmake --build "$P/build" --target linuxdeploy-plugin-qt -j "$(nproc)" >/dev/null
  install -m755 "$P/build/bin/linuxdeploy-plugin-qt" "$T/linuxdeploy-plugin-qt"
  echo "$PLUGIN_QT_COMMIT" > "$T/linuxdeploy-plugin-qt.commit"
  rm -rf "$P"
fi
export PATH="$T:$PATH"

# FFmpeg: the pinned upstream release, minimal (build-ffmpeg.sh). Its
# libraries have the distribution's sonames, so ost-desktop and Qt
# Multimedia's FFmpeg plugin (both built against the distribution's FFmpeg)
# load them; linuxdeploy finds them first (it resolves libraries with ldd,
# which follows LD_LIBRARY_PATH) and so never deploys the distribution's
# FFmpeg or the libraries only it needs (libass, librist, libsrt, libbluray,
# GnuTLS, ...). FFMPEG_PREFIX names an FFmpeg build-ffmpeg.sh already made.
FF=${FFMPEG_PREFIX:-$W/ffmpeg}
if [ -z "${FFMPEG_PREFIX:-}" ]; then
  sh "$SRC/desktop/packaging/build-ffmpeg.sh" "$FF" "$T/ffmpeg-build"
fi
FF_INFO=$FF/share/doc/ffmpeg/BUILD-INFO
FF_FILES=$(sed -n 's/^files: //p' "$FF_INFO")
[ -n "$FF_FILES" ] || { echo "error: $FF_INFO lists no libraries" >&2; exit 1; }

rm -rf "$W/AppDir" "$OUT"
cd "$W"
export APPIMAGE_EXTRACT_AND_RUN=1
# linuxdeploy strips what it deploys with the strip in its own AppImage,
# which is too old to read the packed relative relocations (.relr.dyn,
# DT_RELR) ost-desktop and teams-cli are linked with (desktop/build.rs,
# TASK-0492): "unknown type [0x13] section .relr.dyn", and the build stops.
# It strips nothing here; the system's strip does the same job below,
# unless the caller set NO_STRIP=1 to keep debugging information
# (docs/desktop.md, "Debugging information").
keep_debug=${NO_STRIP:-}
export NO_STRIP=1
export QML_SOURCES_PATHS="$SRC/desktop/qml"
# Offscreen too: OST without a display (ost-desktop --check-web below, a
# test machine's headless runs); Qt picks it only when QT_QPA_PLATFORM asks.
export EXTRA_PLATFORM_PLUGINS="libqwayland.so;libqxcb.so;libqoffscreen.so"
# webenginecore by name: the Qt plugin deploys Qt WebEngine's helper process
# (QtWebEngineProcess), its resources and its locales only for it, and
# ost-desktop doesn't link Qt WebEngine, which it loads when a web page is
# first shown (TASK-0492). Without it the AppImage started and aborted at its
# first web page (TASK-0794). The checks below fail the build without them.
export EXTRA_QT_MODULES="waylandclient;svg;multimedia;webenginecore;webenginequick;webchannel;pdf;pdfquick;network;dbus;positioning"
export EXTRA_QT_PLUGINS="wayland-shell-integration;wayland-decoration-client;xcbglintegrations;multimedia;tls;imageformats;iconengines;platforminputcontexts;networkinformation"

# Left to the system: the C++ runtime (a newer distribution's Mesa needs its
# own), PipeWire, ALSA and PulseAudio clients (their plugins and sockets are
# the system's), D-Bus, systemd, the Wayland client libraries (they pair
# with the system's EGL), OpenSSL (its certificate paths are the system's)
# and the GPU stack.
EXCLUDES="libstdc++.so* libgcc_s.so* libpipewire-0.3.so* libasound.so* libpulse*.so* libdbus-1.so* libsystemd.so* libwayland-*.so* libssl.so* libcrypto.so* libGL*.so* libEGL*.so* libgbm.so* libdrm.so* libvulkan.so*"
set --
for e in $EXCLUDES; do set -- "$@" --exclude-library "$e"; done
# Every FFmpeg library is deployed by name, not only those something links:
# ost-desktop may open them itself when first used (TASK-0492), and Qt
# Multimedia's plugin doesn't need libavfilter.
for l in $FF_FILES; do set -- "$@" -l "$FF/lib/$l"; done

LD_LIBRARY_PATH="$FF/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
linuxdeploy-x86_64.AppImage --appdir AppDir "$@" \
  -e "$SRC/target/release/ost-desktop" \
  -e "$SRC/target/release/teams-cli" \
  -d "$SRC/desktop/packaging/io.github.RandyNorthrup.ost.desktop" \
  -i "$SRC/desktop/packaging/io.github.RandyNorthrup.ost.png" \
  -l "$LIB/libLayerShellQtInterface.so.6" \
  --plugin qt
# Every library ffmpeg_lazy opens must be in the bundle: without one of
# them it opens none, and video backgrounds and the clip editor stop
# working in the AppImage only. ost-desktop links none of them, so the
# symbol check below doesn't see them: these are the sonames it was built
# against (desktop/src/ffmpeg_lazy.cpp), named in the binary.
ff_lazy=0
for so in $(strings "$SRC/target/release/ost-desktop" | grep -xE 'lib(avutil|avcodec|avformat|avfilter|swscale)\.so\.[0-9]+' | LC_ALL=C sort -u); do
  ff_lazy=$((ff_lazy + 1))
  [ -f "AppDir/usr/lib/$so" ] || { echo "error: $so (ffmpeg_lazy opens it) isn't in the AppImage's libraries" >&2; exit 1; }
done
[ "$ff_lazy" = 5 ] || { echo "error: ost-desktop names $ff_lazy FFmpeg sonames for ffmpeg_lazy, not 5" >&2; exit 1; }

# EGL on Wayland, which the Qt plugin doesn't pick, and LayerShellQt's
# shell (Teams-style banners on Wayland).
mkdir -p AppDir/usr/plugins/wayland-graphics-integration-client AppDir/usr/plugins/wayland-shell-integration
cp "$QTP/wayland-graphics-integration-client/libqt-plugin-wayland-egl.so" AppDir/usr/plugins/wayland-graphics-integration-client/
cp "$QTP/wayland-shell-integration/liblayer-shell.so" AppDir/usr/plugins/wayland-shell-integration/
# Their own dependencies come from the bundle too (linuxdeploy sets their
# RUNPATH).
LD_LIBRARY_PATH="$FF/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
linuxdeploy-x86_64.AppImage --appdir AppDir "$@" \
  --deploy-deps-only AppDir/usr/plugins/wayland-graphics-integration-client \
  --deploy-deps-only AppDir/usr/plugins/wayland-shell-integration

# Qt Design Studio's metadata for the Controls styles isn't used at run time.
rm -rf AppDir/usr/qml/QtQuick/Controls/designer

# What the Qt plugin deploys but OST never loads (TASK-0550):
#   - QtTest and Qt Quick Test: only the test harness's QML imports them, and
#     release builds don't compile that QML in (desktop/build.rs);
#   - the Material, Universal and Imagine Controls styles: OST's QML uses
#     Basic, and QtQuick.Controls falls back to Fusion on Linux (the other
#     styles are optional imports, picked only by QT_QUICK_CONTROLS_STYLE);
#   - QML modules nothing imports: Particles, LocalStorage (and Qt SQL),
#     XmlListModel, VectorImage, Shapes' Design Studio helpers;
#   - the NMEA position plugin (serial GPS receivers; Qt Serial Port);
#   - Chromium's DevTools front end: release builds turn the remote
#     debugging port off (desktop/src/main.rs), and nothing opens DevTools.
# A check below fails the build if anything left still links to them.
UNUSED_QML="QtTest QtQuick/Particles QtQuick/LocalStorage QtQml/XmlListModel QtQuick/VectorImage QtQuick/Shapes/DesignHelpers QtQuick/Controls/Material QtQuick/Controls/Universal QtQuick/Controls/Imagine"
UNUSED_LIBS="libQt6Test libQt6QuickTest libQt6QuickParticles libQt6QmlLocalStorage libQt6Sql libQt6QmlXmlListModel libQt6QuickVectorImage libQt6QuickVectorImageGenerator libQt6QuickVectorImageHelpers libQt6QuickShapesDesignHelpers libQt6QuickControls2Material libQt6QuickControls2MaterialStyleImpl libQt6QuickControls2Universal libQt6QuickControls2UniversalStyleImpl libQt6QuickControls2Imagine libQt6QuickControls2ImagineStyleImpl libQt6SerialPort"
for m in $UNUSED_QML; do rm -rf "AppDir/usr/qml/$m"; done
for l in $UNUSED_LIBS; do rm -f AppDir/usr/lib/"$l".so*; done
rm -f AppDir/usr/plugins/position/libqtposition_nmea.so AppDir/usr/resources/qtwebengine_devtools_resources.pak

# Qt WebEngine's helper process, every resource this Qt's WebEngine installs
# (the .pak files, V8's snapshot, ICU's data where it bundles its own; not
# the DevTools front end, removed above) and its locales (TASK-0794).
[ -x AppDir/usr/libexec/QtWebEngineProcess ] || { echo "error: the AppImage lacks Qt WebEngine's helper process (usr/libexec/QtWebEngineProcess)" >&2; exit 1; }
QT_DATA=$("$QMAKE" -query QT_INSTALL_DATA)
QT_TRANSLATIONS=$("$QMAKE" -query QT_INSTALL_TRANSLATIONS)
[ -f "$QT_DATA/resources/qtwebengine_resources.pak" ] || { echo "error: no Qt WebEngine resources in $QT_DATA/resources to compare with" >&2; exit 1; }
for f in "$QT_DATA"/resources/*; do
  n=${f##*/}
  # (Debian's resources/qtwebengine_locales is a link to the locales,
  # checked below.)
  [ -d "$f" ] && continue
  [ "$n" = qtwebengine_devtools_resources.pak ] && continue
  [ -f "AppDir/usr/resources/$n" ] || { echo "error: the AppImage lacks Qt WebEngine's $n (usr/resources)" >&2; exit 1; }
done
[ -f "$QT_TRANSLATIONS/qtwebengine_locales/en-US.pak" ] || { echo "error: no Qt WebEngine locales in $QT_TRANSLATIONS/qtwebengine_locales to compare with" >&2; exit 1; }
for f in "$QT_TRANSLATIONS"/qtwebengine_locales/*.pak; do
  [ -f "AppDir/usr/translations/qtwebengine_locales/${f##*/}" ] || { echo "error: the AppImage lacks Qt WebEngine's locale ${f##*/} (usr/translations/qtwebengine_locales)" >&2; exit 1; }
done
missing=$(find AppDir -type f \( -name '*.so*' -o -path '*/usr/bin/*' \) -exec sh -c '
  for f; do
    readelf -d "$f" 2>/dev/null | sed -n "s/.*(NEEDED).*\[\(.*\)\]/\1/p" | while read -r n; do
      for l in $0; do case "$n" in "$l".so*) echo "$f needs $n" ;; esac; done
    done
  done' "$UNUSED_LIBS" {} +)
if [ -n "$missing" ]; then
  echo "error: a removed library is still needed:" >&2
  echo "$missing" >&2
  exit 1
fi

# Every FFmpeg library in the bundle is this build's (the same GNU build ID:
# linuxdeploy only changed its RUNPATH), none is the distribution's, and
# every FFmpeg symbol anything in the bundle imports is one these
# libraries define (a component left out can't take an exported function
# with it unnoticed).
build_id() { readelf -n "$1" 2>/dev/null | sed -n 's/.*Build ID: //p'; }
for l in $FF_FILES; do
  [ -f "AppDir/usr/lib/$l" ] || { echo "error: AppDir/usr/lib/$l is missing (nothing deployed this FFmpeg's $l)" >&2; exit 1; }
  [ "$(build_id "AppDir/usr/lib/$l")" = "$(build_id "$FF/lib/$l")" ] \
    || { echo "error: AppDir/usr/lib/$l isn't build-ffmpeg.sh's (the distribution's was deployed)" >&2; exit 1; }
done
for f in AppDir/usr/lib/libav*.so* AppDir/usr/lib/libsw*.so* AppDir/usr/lib/libpostproc*.so*; do
  [ -e "$f" ] || continue
  case " $FF_FILES " in *" $(basename "$f") "*) ;; *) echo "error: $f isn't part of build-ffmpeg.sh's FFmpeg" >&2; exit 1 ;; esac
done
for l in $FF_FILES; do nm -D --defined-only "AppDir/usr/lib/$l"; done | awk '{print $NF}' | sed 's/@@*/@/' | sort -u > "$W/ffmpeg-defined"
find AppDir -type f \( -name '*.so*' -o -path 'AppDir/usr/bin/*' -o -path 'AppDir/usr/libexec/*' \) -exec sh -c '
  for f; do nm -D --undefined-only "$f" 2>/dev/null | awk -v f="$f" "{print \$NF, f}"; done' sh {} + \
  | grep -E '@(LIBAV|LIBSW)' | sort -u > "$W/ffmpeg-imported"
unresolved=$(awk 'NR == FNR { have[$1] = 1; next } !($1 in have)' "$W/ffmpeg-defined" "$W/ffmpeg-imported")
if [ -n "$unresolved" ]; then
  echo "error: FFmpeg symbols the bundle imports that build-ffmpeg.sh's FFmpeg lacks:" >&2
  echo "$unresolved" >&2
  exit 1
fi
rm -f "$W/ffmpeg-defined" "$W/ffmpeg-imported"
# The distribution's FFmpeg still gets traced where a plugin's deployment
# resolves its libraries without LD_LIBRARY_PATH: the file of the same name
# already in the bundle (this build's) stays, but that FFmpeg's own
# dependencies (libbluray, libgme, librist, libsrt, librsvg, GnuTLS, ...)
# are deployed beside it. Those this FFmpeg doesn't need go again once
# nothing in the bundle needs them.
closure() { for f; do ldd "$f" 2>/dev/null | awk '$2 == "=>" && $3 ~ /^\// { print $1 }'; done | LC_ALL=C sort -u; }
sys_ff=""
for l in $FF_FILES; do
  p=$(ldconfig -p | awk -v n="$l" '$1 == n { print $NF; exit }')
  [ -n "$p" ] && sys_ff="$sys_ff $p"
done
if [ -n "$sys_ff" ]; then
  # shellcheck disable=SC2086  # paths without spaces
  closure $sys_ff > "$W/sys-ff-deps"
  ff_paths=""
  for l in $FF_FILES; do ff_paths="$ff_paths $FF/lib/$l"; done
  # shellcheck disable=SC2086
  (LD_LIBRARY_PATH="$FF/lib" && export LD_LIBRARY_PATH && closure $ff_paths) > "$W/ff-deps"
  only=$(LC_ALL=C comm -23 "$W/sys-ff-deps" "$W/ff-deps")
  while :; do
    find AppDir -type f \( -name '*.so*' -o -path 'AppDir/usr/bin/*' -o -path 'AppDir/usr/libexec/*' \) -exec readelf -d {} + 2>/dev/null \
      | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p' | LC_ALL=C sort -u > "$W/needed"
    gone=0
    for l in $only; do
      case " $FF_FILES " in *" $l "*) continue ;; esac
      if [ -e "AppDir/usr/lib/$l" ] && ! grep -qxF "$l" "$W/needed"; then
        echo "not needed (the distribution's FFmpeg's dependency): $l"
        rm -f "AppDir/usr/lib/$l"
        gone=1
      fi
    done
    [ "$gone" = 1 ] || break
  done
  rm -f "$W/sys-ff-deps" "$W/ff-deps" "$W/needed"
fi

# Whatever a plugin's own deployment brought in from the excluded set goes.
# shellcheck disable=SC2086  # each entry is a glob (libGL*.so*), expanded on purpose
for e in $EXCLUDES; do rm -f AppDir/usr/lib/$e; done

if [ "$keep_debug" != 1 ]; then
  # Strip every ELF file in the bundle with the system's strip (binutils from
  # the build's distribution, which knows .relr.dyn), as linuxdeploy did with
  # its own (see NO_STRIP above): the libraries, Qt's plugins and QML modules,
  # QtWebEngineProcess and OST's two binaries. strip without options removes
  # the symbol tables and debugging sections, as linuxdeploy's call did.
  find AppDir -type f \( -name '*.so' -o -name '*.so.*' -o -path 'AppDir/usr/bin/*' -o -path 'AppDir/usr/libexec/*' \) |
    LC_ALL=C sort | while read -r f; do
      if [ "$(head -c 4 "$f" | od -An -tx1 | tr -d ' \n')" = 7f454c46 ]; then
        strip "$f"
      fi
    done
  # Nothing in the bundle may keep a symbol table or debugging sections (the
  # AppImage's size is on the scoreboard).
  unstripped=$(find AppDir -type f \( -name '*.so' -o -name '*.so.*' -o -path 'AppDir/usr/bin/*' -o -path 'AppDir/usr/libexec/*' \) -exec sh -c '
    for f; do
      if readelf -SW "$f" 2>/dev/null | grep -Eq "[[:space:]]\.(symtab|debug_[a-z_]+)[[:space:]]"; then echo "$f"; fi
    done' sh {} +)
  if [ -n "$unstripped" ]; then
    echo "error: not stripped:" >&2
    echo "$unstripped" >&2
    exit 1
  fi
fi

install -Dm644 "$SRC/desktop/packaging/io.github.RandyNorthrup.ost.metainfo.xml" \
  AppDir/usr/share/metainfo/io.github.RandyNorthrup.ost.metainfo.xml

# Licences. OST's own and its third-party notices in usr/share/doc/ost; for
# every bundled library (Qt is LGPL-3.0, ...): its Ubuntu
# package's copyright file in usr/share/doc/<package>/copyright, the
# licence texts those files refer to in usr/share/common-licenses, and
# BUNDLED-LIBRARIES.md, which names each library's package, version and
# source package (bundled-libraries.sh; the release attaches that source as
# ost-<version>-bundled-libraries-source.tar, fetch-bundled-sources.sh).
# FFmpeg (GPL-3.0-or-later as built) isn't an Ubuntu package: its licence
# and BUILD-INFO are in usr/share/doc/ffmpeg, and its source release and
# build script are in the same source archive.
D=AppDir/usr/share/doc/ost
install -Dm644 "$SRC/LICENSE" "$D/LICENSE"
install -Dm644 "$SRC/desktop/THIRD-PARTY-NOTICES.md" "$D/THIRD-PARTY-NOTICES.md"
install -Dm644 "$SRC/THIRD-PARTY-NOTICES-teams-cli.md" "$D/THIRD-PARTY-NOTICES-teams-cli.md"
# FFmpeg's licence and BUILD-INFO (what was built, from what source), which
# bundled-libraries.sh lists it by.
mkdir -p AppDir/usr/share/doc/ffmpeg
cp "$FF"/share/doc/ffmpeg/* AppDir/usr/share/doc/ffmpeg/
sh "$SRC/desktop/packaging/bundled-libraries.sh" --copyright AppDir "$V" "$D/BUNDLED-LIBRARIES.md"

# AppRun: OST, or teams-cli ("<AppImage> teams-cli …", or the AppImage
# linked as teams-cli).
rm -f AppDir/AppRun
cat > AppDir/AppRun <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
if [ "${1:-}" = "teams-cli" ]; then shift; exec "$HERE/usr/bin/teams-cli" "$@"; fi
case "$(basename "${ARGV0:-ost-desktop}")" in teams-cli*) exec "$HERE/usr/bin/teams-cli" "$@" ;; esac
exec "$HERE/usr/bin/ost-desktop" "$@"
EOF
chmod 755 AppDir/AppRun

# The same modes and times whatever the build machine's umask was and
# whenever the files were copied (or packaged by the distribution);
# mksquashfs sorts the entries and dates the image by SOURCE_DATE_EPOCH.
chmod -R u+rwX,go+rX,go-w AppDir
find AppDir -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
# The strongest compression the runtime reads: it supports only zlib and
# zstd (not xz), so zstd at its top level with squashfs's largest blocks
# (1 MiB; appimagetool's defaults are level 15 and 128 KiB). About 8% smaller
# than the defaults, and it reads back as fast (TASK-0550).
ARCH=x86_64 VERSION="$V" appimagetool-x86_64.AppImage --no-appstream --runtime-file "$T/runtime-x86_64" \
  --comp zstd --mksquashfs-opt -b --mksquashfs-opt 1M \
  --mksquashfs-opt -Xcompression-level --mksquashfs-opt 22 \
  AppDir "$OUT"
ls -la "$OUT"

# The AppImage itself shows a page in Qt WebEngine and runs script in it
# (ost-desktop --check-web, TASK-0794), offscreen, in a home of its own. This
# checks the bundle, not the machine's sandbox: Chromium's needs user
# namespaces, which a container's root or a host that restricts them doesn't
# give, so it runs without it here.
ck=$(mktemp -d)
mkdir -m 700 "$ck/run"
if env HOME="$ck" XDG_RUNTIME_DIR="$ck/run" XDG_CONFIG_HOME="$ck/config" XDG_STATE_HOME="$ck/state" \
  XDG_CACHE_HOME="$ck/cache" XDG_DATA_HOME="$ck/data" BROWSER=/bin/true \
  QT_QPA_PLATFORM=offscreen QTWEBENGINE_DISABLE_SANDBOX=1 \
  timeout -k 5 120 "$OUT" --check-web >"$ck/log" 2>&1; then
  grep 'check-web:' "$ck/log"
  rm -rf "$ck"
else
  status=$?
  cat "$ck/log" >&2
  rm -rf "$ck"
  echo "error: the AppImage can't show a page in Qt WebEngine (ost-desktop --check-web: exit $status)" >&2
  exit 1
fi
