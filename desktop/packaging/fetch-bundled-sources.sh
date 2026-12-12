#!/bin/sh
# Fetch the complete corresponding source of every library the AppImage
# bundles (and so the release tarball and AUR ost-bin) and pack it for the
# release:
#
#   sh desktop/packaging/fetch-bundled-sources.sh <BUNDLED-LIBRARIES.md> <version> <out dir>
#
# For each source package and source version BUNDLED-LIBRARIES.md lists
# (bundled-libraries.sh), Ubuntu's source package at exactly that version:
# its .dsc and every file the .dsc names (the original tarballs and their
# signatures, Debian's changes). It always comes through apt (apt-get
# source --download-only), so the Ubuntu archive's signed indexes vouch for
# every file: from apt's own deb-src entries or, for a version the archive
# no longer carries, from the archive as it was when that version was
# published, at snapshot.ubuntu.com (Launchpad's publishing history only
# says when; Q25, TASK-0572: its files were once taken unchecked); then
# every file is checked against the SHA-256 its .dsc lists. Writes
# <out dir>/ost-<version>-bundled-libraries-source.tar with a README.md
# (what is in it, where each package came from, how to unpack one) and a
# copy of BUNDLED-LIBRARIES.md; over GitHub's 2 GiB limit for a release
# file, it is written in pieces instead, ...tar.part00, .part01, ...
# (cat them together). Fails, writing nothing, if any source package can't
# be fetched or checked: the release must not go out without it.
#
# It also holds the source of the libraries from an upstream release
# (BUNDLED-LIBRARIES.md's "From upstream releases", such as FFmpeg): the
# source release, checked against its listed SHA-256, and the script that
# built (or fetched) it, in upstream/<name>-<version>/.
#
# And the source of the AppImage runtime (the start of the
# AppImage file, build-appimage.sh's RUNTIME_URL), which statically links
# libfuse (LGPL-2.1) and squashfuse: AppImage's type2-runtime at the commit
# its release was built from, and the libfuse and squashfuse releases that
# build compiles in, in appimage-type2-runtime_<release>/, each checked
# against its pinned SHA-256.
#
# Needs curl, jq, tar, split and sha256sum, apt-get and Ubuntu's archive
# keyring (ubuntu-keyring), with deb-src entries for the first way (without
# them, everything comes from the snapshots).
set -eu
LIST=$(readlink -f "$1")
SRC_DIR=$(cd "$(dirname "$0")/../.." && pwd)
V=$2
mkdir -p "$3"
OUT=$(cd "$3" && pwd)
N="ost-$V-bundled-libraries-source"
LP=https://api.launchpad.net/1.0/ubuntu/+archive/primary
# GitHub refuses release files of 2 GiB or more; pieces of 2000 MiB.
LIMIT=2147483648
PIECE=2000m
S="$OUT/$N"
rm -rf "$S" "$OUT/$N.tar" "$OUT/$N.tar.part"*
mkdir -p "$S"
trap 'rm -rf "$S"' EXIT

# The source package and version of every row (| Package | Version |
# Source package | Source version | Files |), once each.
pairs=$(awk -F' [|] ' 'NF >= 5 && $1 ~ /^[|] [a-z0-9]/ && $1 != "| Package" { print $3, $4 }' "$LIST" | sort -u)
[ -n "$pairs" ] || { echo "error: $1 lists no packages" >&2; exit 1; }

# check <dir> <dsc>: every file the .dsc names is in <dir> with its SHA-256.
check() {
  awk '/^Checksums-Sha256:/ { on = 1; next } on && /^ / { print $1 "  " $3; next } on { exit }' "$1/$2" > "$1/.sums"
  [ -s "$1/.sums" ] || { echo "error: $2 lists no files" >&2; return 1; }
  (cd "$1" && sha256sum -c --quiet .sums) || { echo "error: $2's files don't match its SHA-256 sums" >&2; return 1; }
  rm -f "$1/.sums"
}

# The Ubuntu release these packages are from (the container's own).
SERIES=$(sed -n 's/^VERSION_CODENAME=//p' /etc/os-release | tr -d '"' | head -n 1)
KEYRING=/usr/share/keyrings/ubuntu-archive-keyring.gpg
SNAP=https://snapshot.ubuntu.com/ubuntu
# How long after a version was published to look for it: the archive's
# publisher runs every hour or so, and snapshot.ubuntu.com serves the
# archive as it was at a moment (the last snapshot before it).
SNAP_AFTER="2 6 24 72"

# snapshot <src> <version> <dir>: the source package through apt from the
# Ubuntu archive as it was a few hours after Launchpad says the version was
# published in this series' release, -updates or -security pocket (the
# suites searched; each such publication is tried, earliest first, so a
# version first published elsewhere or held in -proposed is looked for once
# it reached them). Launchpad only gives the time: the files and their sums
# come from the snapshot's Sources index, which apt checks against the
# archive's signed InRelease (Ubuntu's archive keyring), and apt checks each
# file against it.
snapshot() {
  s_src=$1 s_ver=$2 s_dir=$3
  [ -n "$SERIES" ] || { echo "error: no Ubuntu series in /etc/os-release" >&2; return 1; }
  [ -s "$KEYRING" ] || { echo "error: no Ubuntu archive keyring ($KEYRING)" >&2; return 1; }
  q="$LP?ws.op=getPublishedSources&exact_match=true&source_name=$(jq -rn --arg s "$s_src" '$s|@uri')&version=$(jq -rn --arg s "$s_ver" '$s|@uri')"
  whens=$(curl -fsSL --retry 3 "$q" | jq -r --arg s "/$SERIES" \
    '[.entries[] | select((.distro_series_link // "" | endswith($s)) and (.pocket == "Release" or .pocket == "Updates" or .pocket == "Security"))
      | .date_published // empty] | unique | .[]')
  [ -n "$whens" ] || { echo "error: Launchpad has no $s_src $s_ver published in $SERIES, $SERIES-updates or $SERIES-security" >&2; return 1; }
  tries=""
  for when in $whens; do
    t0=$(date -u -d "$when" +%s) || { echo "error: Launchpad's publication time for $s_src $s_ver isn't a time: $when" >&2; return 1; }
    for h in $SNAP_AFTER; do tries="$tries $((t0 + h * 3600))"; done
  done
  for t in $tries; do
    ts=$(date -u -d "@$t" +%Y%m%dT%H%M%SZ)
    a=$(mktemp -d)
    mkdir -p "$a/sources" "$a/lists/partial" "$a/cache/archives/partial"
    printf 'Types: deb-src\nURIs: %s/%s\nSuites: %s %s-updates %s-security\nComponents: main restricted universe multiverse\nSigned-By: %s\n' \
      "$SNAP" "$ts" "$SERIES" "$SERIES" "$SERIES" "$KEYRING" > "$a/sources/snapshot.sources"
    set -- -o Dir::Etc::SourceList=/dev/null -o Dir::Etc::SourceParts="$a/sources" \
      -o Dir::State::Lists="$a/lists" -o Dir::Cache="$a/cache" -o Acquire::Retries=3
    if apt-get "$@" update -q > "$a/update.log" 2>&1 &&
       (cd "$s_dir" && apt-get "$@" source --download-only -q "$s_src=$s_ver" > "$a/source.log" 2>&1); then
      echo "$s_src $s_ver: from the archive as of $ts"
      rm -rf "$a"
      return 0
    fi
    echo "$s_src $s_ver: not in the archive as of $ts ($(tail -n 1 "$a/source.log" "$a/update.log" 2>/dev/null | grep -v '^==>' | grep . | tail -n 1))"
    rm -rf "$a"
    find "$s_dir" -mindepth 1 -delete
  done
  echo "error: no snapshot of the Ubuntu archive has $s_src $s_ver" >&2
  return 1
}

total=0
via_snap=0
failed=""
printf '%s\n' "$pairs" > "$S/.pairs"
while read -r src ver; do
  total=$((total + 1))
  # File names carry the version without its epoch.
  fv=${ver#*:}
  d="$S/${src}_$fv"
  dsc="${src}_$fv.dsc"
  mkdir -p "$d"
  via=apt
  if ! (cd "$d" && apt-get source --download-only -q "$src=$ver" > .apt.log 2>&1) || [ ! -f "$d/$dsc" ]; then
    via=snapshot
    echo "$src $ver: not from apt ($(tail -n 1 "$d/.apt.log" 2>/dev/null)); trying the archive's snapshots"
    find "$d" -mindepth 1 -delete
    if ! snapshot "$src" "$ver" "$d"; then failed="$failed $src=$ver"; continue; fi
    via_snap=$((via_snap + 1))
  fi
  rm -f "$d/.apt.log"
  if [ ! -f "$d/$dsc" ] || ! check "$d" "$dsc"; then
    echo "error: no complete, checked source for $src $ver" >&2
    failed="$failed $src=$ver"
    continue
  fi
  echo "$src $ver $via $(du -sh "$d" | cut -f1)"
  echo "$src|$ver|$via|$(cd "$d" && find . -type f | sed 's|^[.]/||' | sort | tr '\n' ' ')" >> "$S/.fetched"
done < "$S/.pairs"
rm -f "$S/.pairs"

# The AppImage runtime's source. Bump these with build-appimage.sh's
# RUNTIME_URL: the commit is the release tag's, and libfuse's and
# squashfuse's versions and SHA-256 are the ones the runtime's
# scripts/common/install-dependencies.sh pins at that commit.
RT=20251108
RT_COMMIT=dd6cebedcbddde9c82f89b011e8e1d40b6e43868
if ! grep -q "type2-runtime/releases/download/$RT/" "$(dirname "$0")/build-appimage.sh"; then
  echo "error: build-appimage.sh's AppImage runtime isn't $RT: update its source here" >&2
  exit 1
fi
rd="$S/appimage-type2-runtime_$RT"
mkdir -p "$rd"
while read -r sum name url; do
  if curl -fsSL --retry 3 -o "$rd/$name" "$url" && printf '%s  %s\n' "$sum" "$rd/$name" | sha256sum -c --quiet -; then
    echo "AppImage runtime $RT: $name"
  else
    echo "error: no checked $name for the AppImage runtime ($url)" >&2
    failed="$failed $name"
  fi
done <<EOF
f5fec23be76e50e2445ed2d018bac49b367490fc483c62c4637e99ec705d27ba type2-runtime-$RT_COMMIT.tar.gz https://github.com/AppImage/type2-runtime/archive/$RT_COMMIT.tar.gz
70589cfd5e1cff7ccd6ac91c86c01be340b227285c5e200baa284e401eea2ca0 fuse-3.15.0.tar.xz https://github.com/libfuse/libfuse/releases/download/fuse-3.15.0/fuse-3.15.0.tar.xz
db0238c5981dabbd80ee09ae15387f390091668ca060a7bc38047912491443d3 squashfuse-0.5.2.tar.gz https://github.com/vasi/squashfuse/archive/0.5.2.tar.gz
EOF

# Libraries from an upstream release (BUNDLED-LIBRARIES.md's "From
# upstream releases": FFmpeg, built by build-ffmpeg.sh): the source
# release, checked against the SHA-256 listed there, and the script its
# "Built by" names (which built it, or fetched the project's binaries), in
# upstream/<name>-<version>/. The script must pin that same SHA-256: this
# checkout is the release's.
awk -F' [|] ' '/^## / { on = ($0 ~ /^## From upstream releases/) } on && NF >= 7 && $1 ~ /^[|] [A-Z]/ && $1 != "| Component" { sub(/^[|] /, "", $1); print $1 "|" $2 "|" $4 "|" $5 "|" $6 }' "$LIST" > "$S/.uprows"
while IFS='|' read -r name ver url sum by; do
  lc=$(echo "$name" | tr '[:upper:]' '[:lower:]')
  ud="$S/upstream/$lc-$ver"
  script=$(echo "$by" | grep -o 'desktop/packaging/[a-z0-9-]*\.sh' | head -n 1)
  mkdir -p "$ud"
  if [ -z "$script" ] || ! grep -qF "$sum" "$SRC_DIR/$script"; then
    echo "error: $name $ver: \"$by\" names no script here that pins $sum (this checkout isn't the release's)" >&2
    echo "$name" >> "$S/.upfailed"
  elif curl -fsSL --retry 3 -o "$ud/${url##*/}" "$url" && printf '%s  %s\n' "$sum" "$ud/${url##*/}" | sha256sum -c --quiet -; then
    cp "$SRC_DIR/$script" "$ud/"
    echo "$name $ver: ${url##*/}, ${script##*/}"
    echo "$name|$ver|$url|${url##*/} ${script##*/}" >> "$S/.upstream"
  else
    echo "error: no checked $name $ver source ($url)" >&2
    echo "$name" >> "$S/.upfailed"
  fi
done < "$S/.uprows"
rm -f "$S/.uprows"
if [ -f "$S/.upfailed" ]; then failed="$failed $(tr '\n' ' ' < "$S/.upfailed")"; rm -f "$S/.upfailed"; fi

if [ -n "$failed" ]; then
  echo "::error::no source for:$failed (the release must not go out without it)" >&2
  exit 1
fi

cp "$LIST" "$S/BUNDLED-LIBRARIES.md"
{
  echo "# Source of the libraries bundled in OST $V"
  echo
  echo "The complete corresponding source of every library that OST $V's"
  echo "AppImage bundles (and so its release tarball and the AUR ost-bin"
  echo "package): each Ubuntu 26.04 source package at the exact version"
  echo "BUNDLED-LIBRARIES.md (beside this file, as in the AppImage) lists, as"
  echo "the Ubuntu archive publishes it: the .dsc, the original upstream"
  echo "tarballs (with their upstream signatures, where Ubuntu has them) and"
  echo "Debian's and Ubuntu's changes (.debian.tar.* or .diff.gz). Every file"
  echo "was checked against the SHA-256 its .dsc lists."
  echo
  echo "To unpack one as it was built (Debian's dpkg-dev):"
  echo
  echo "    dpkg-source -x <package>_<version>/<package>_<version>.dsc"
  echo
  echo "From: apt = the Ubuntu archive's deb-src indexes (apt-get source);"
  echo "snapshot = the same, from the archive as it was when the version was"
  echo "published (snapshot.ubuntu.com), for versions it has since replaced."
  echo "Either way apt checked the files against the archive's signed indexes."
  echo
  echo "| Source package | Version | From | Files |"
  echo "|---|---|---|---|"
  sort "$S/.fetched" | while IFS='|' read -r src ver via files; do
    echo "| $src | $ver | $via | $(echo "$files" | sed 's/ $//; s/ /, /g') |"
  done
  if [ -s "$S/.upstream" ]; then
    echo
    echo "## From upstream releases"
    echo
    echo "upstream/<name>-<version>/ holds the source of each library the"
    echo "AppImage bundles from an upstream release rather than from Ubuntu:"
    echo "the source release as its project publishes it (checked against the"
    echo "SHA-256 BUNDLED-LIBRARIES.md lists) and the script that built it here"
    echo "(its configure line is also in the AppImage's"
    echo "usr/share/doc/<name>/BUILD-INFO), or that fetched the project's own"
    echo "binaries. Run a build script with an install folder to build the same"
    echo "libraries:"
    echo
    echo "    sh build-ffmpeg.sh <install folder>"
    echo
    echo "| Component | Version | Source | Files |"
    echo "|---|---|---|---|"
    sort "$S/.upstream" | while IFS='|' read -r name ver url files; do
      echo "| $name | $ver | $url | $(echo "$files" | sed 's/ /, /g') |"
    done
  fi
  echo
  echo "## The AppImage runtime"
  echo
  echo "appimage-type2-runtime_$RT/ holds the source of the program at the"
  echo "start of the AppImage file, AppImage's type2-runtime release $RT,"
  echo "which statically links libfuse (LGPL-2.1) and squashfuse (BSD-2-Clause):"
  echo
  echo "- type2-runtime-$RT_COMMIT.tar.gz: the runtime at the commit its"
  echo "  release tag names (https://github.com/AppImage/type2-runtime), with its"
  echo "  build scripts (scripts/) and its patch to libfuse (patches/libfuse);"
  echo "- fuse-3.15.0.tar.xz: libfuse 3.15.0 as released"
  echo "  (https://github.com/libfuse/libfuse), which those scripts patch and"
  echo "  build as a static library;"
  echo "- squashfuse-0.5.2.tar.gz: squashfuse 0.5.2"
  echo "  (https://github.com/vasi/squashfuse)."
  echo
  echo "The runtime's scripts/docker/ builds it, as its release was built, in"
  echo "Alpine Linux 3.21 with Alpine's static musl, zlib, zstd and mimalloc"
  echo "(MIT, zlib and BSD licences). Every file was checked against a pinned"
  echo "SHA-256 (libfuse's and squashfuse's are the ones the runtime's own"
  echo "scripts check)."
} > "$S/README.md"
rm -f "$S/.fetched" "$S/.upstream"

# One reproducible tar: the files are already compressed.
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@${SOURCE_DATE_EPOCH:-0}" \
  -cf "$OUT/$N.tar" -C "$OUT" "$N"
rm -rf "$S"
size=$(stat -c %s "$OUT/$N.tar")
if [ "$size" -ge "$LIMIT" ]; then
  split -b "$PIECE" -d -a 2 "$OUT/$N.tar" "$OUT/$N.tar.part"
  rm "$OUT/$N.tar"
fi
echo "$total source packages ($via_snap from the archive's snapshots), $size bytes:"
ls -l "$OUT/$N.tar"*
