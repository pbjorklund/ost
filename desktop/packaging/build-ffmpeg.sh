#!/bin/sh
# Build the FFmpeg that OST's AppImage (and so the tarball and AUR ost-bin)
# bundles, from a pinned upstream release with only what OST uses
# (TASK-0655):
#
#   sh desktop/packaging/build-ffmpeg.sh <prefix> [work dir]
#
# It installs FFmpeg's shared libraries, headers and pkg-config files in
# <prefix> (its lib/, include/, lib/pkgconfig/) and writes
# <prefix>/share/doc/ffmpeg/BUILD-INFO (version, source URL and SHA-256,
# the configure line). build-appimage.sh deploys these libraries in place
# of the distribution's.
#
# Why: Ubuntu's FFmpeg builds in every demuxer, decoder, protocol and
# external library FFmpeg has, and gets few security fixes (most only in
# Ubuntu Pro). FFmpeg picks the demuxer and decoder from a file's content,
# so every one of them runs on video clips other people send
# (docs/security/vex/README.md). This build has the latest upstream point
# release's fixes and only these components:
#   - protocols: file, http(s) over the system's OpenSSL (Qt's TLS, too;
#     OpenSSL 3's Apache-2.0 licence makes this build GPL-3.0-or-later),
#     the crypto protocol for AES-128 HLS, and httpproxy (http_proxy);
#   - demuxers: MP4/MOV (clips, Teams' animated backgrounds, recap audio,
#     ULL), Matroska/WebM (Teams' animations, your own backdrop videos),
#     MP3 (Teams' sounds), AAC (clip music), Ogg, WAV, FLAC, HLS and MPEG-TS
#     (town hall streams), and the still-picture demuxers for backgrounds
#     (JPEG, PNG, BMP, WebP);
#   - decoders: H.264, HEVC, VP8, VP9, AV1 (dav1d, and hardware), AAC, MP3,
#     Opus, Vorbis, FLAC, PCM, and JPEG, PNG, BMP and WebP pictures;
#   - hardware decoding and encoding through VAAPI and NVIDIA's NVDEC/NVENC
#     (CUDA), the two Qt Multimedia uses on Linux;
#   - encoders: H.264 (x264, or VAAPI and NVENC for Qt Multimedia's
#     recorder) and AAC, into MP4 (desktop/src/clipedit.cpp,
#     desktop/src/clipframes.cpp);
#   - filters: the clip editor's graph (src/api/video_clips.rs edit_graph)
#     and what FFmpeg inserts into it to convert formats.
# A demuxer, decoder or protocol another one needs (HLS needs MPEG-TS and
# the AAC parser, VP9 its superframe splitter, ...) comes in with it
# (configure's dependency resolution). Nothing is auto-detected: every
# external library is named below (x264, dav1d, libva, libdrm, OpenSSL,
# zlib, NVIDIA's codec headers).
#
# The libraries keep the release's sonames (libavcodec.so.62 for 8.x), so
# ost-desktop and Qt Multimedia's FFmpeg plugin, built against the
# distribution's FFmpeg 8.0, use them unchanged (FFmpeg keeps its ABI
# within a major version). Bump FFMPEG_VERSION and its SHA-256 together
# with each point release (https://ffmpeg.org/download.html, the release's
# .asc is signed with FFmpeg's release key B4322F04D67658D8).
#
# Needs a C compiler, make, nasm, pkg-config and the development files of
# x264, dav1d, libva, libdrm, OpenSSL, zlib and nv-codec-headers
# (libffmpeg-nvenc-dev); the release workflow's ubuntu job installs them.
set -eu
FFMPEG_VERSION=8.1.4
FFMPEG_SHA256=8155bdaf6640bfcec206d543a152832d1737a225eb64edf7d9e4f912f0f04bac
FFMPEG_URL=https://ffmpeg.org/releases/ffmpeg-$FFMPEG_VERSION.tar.xz

case "${1:-}" in
  --version) echo "$FFMPEG_VERSION"; exit 0 ;;
  --url) echo "$FFMPEG_URL"; exit 0 ;;
  --sha256) echo "$FFMPEG_SHA256"; exit 0 ;;
  "") echo "usage: build-ffmpeg.sh <prefix> [work dir]" >&2; exit 64 ;;
esac
mkdir -p "$1"
P=$(cd "$1" && pwd)
SRC=$(cd "$(dirname "$0")/../.." && pwd)
W=${2:-$SRC/target/ffmpeg}
mkdir -p "$W"
W=$(cd "$W" && pwd)
JOBS=${JOBS:-$(nproc)}
export LC_ALL=C TZ=UTC
umask 022

T=$W/ffmpeg-$FFMPEG_VERSION.tar.xz
if [ ! -f "$T" ]; then
  curl -fsSL --retry 3 -o "$T.part" "$FFMPEG_URL"
  mv "$T.part" "$T"
fi
if ! printf '%s  %s\n' "$FFMPEG_SHA256" "$T" | sha256sum -c --quiet -; then
  echo "error: $T doesn't match its pinned SHA-256 ($FFMPEG_URL)" >&2
  rm -f "$T"
  exit 1
fi
S=$W/ffmpeg-$FFMPEG_VERSION
rm -rf "$S"
tar -xJf "$T" -C "$W"

# The components, one list each (see the top for what each is for).
# (udp: FFmpeg's OpenSSL TLS code calls its address helpers, for DTLS; OST
# opens no udp:// URL.)
PROTOCOLS="file http https tcp tls crypto httpproxy udp"
DEMUXERS="mov matroska mp3 aac ogg wav flac hls mpegts image2 image_jpeg_pipe image_png_pipe image_bmp_pipe image_webp_pipe"
DECODERS="h264 hevc vp8 vp9 av1 libdav1d aac aac_latm mp3float mp3 opus vorbis flac
  pcm_s16le pcm_s16be pcm_s24le pcm_s24be pcm_s32le pcm_f32le pcm_f64le pcm_u8 pcm_alaw pcm_mulaw
  mjpeg png bmp webp"
HWACCELS="h264_vaapi hevc_vaapi vp8_vaapi vp9_vaapi av1_vaapi h264_nvdec hevc_nvdec vp8_nvdec vp9_nvdec av1_nvdec"
ENCODERS="libx264 aac h264_vaapi h264_nvenc"
MUXERS="mp4"
PARSERS="h264 hevc vp8 vp9 av1 aac aac_latm mpegaudio opus vorbis flac mjpeg png bmp webp"
BSFS="aac_adtstoasc extract_extradata h264_mp4toannexb hevc_mp4toannexb vp9_superframe_split"
# (The buffer, buffersink, abuffer and abuffersink ends are always built.)
FILTERS="movie amovie trim atrim setpts asetpts scale pad setsar
  fps format aformat null anull concat volume amix aresample"
KINDS="protocol demuxer decoder hwaccel encoder muxer parser bsf filter"
# names <kind>: the list for that kind.
names() {
  case $1 in
    protocol) echo "$PROTOCOLS" ;; demuxer) echo "$DEMUXERS" ;; decoder) echo "$DECODERS" ;;
    hwaccel) echo "$HWACCELS" ;; encoder) echo "$ENCODERS" ;; muxer) echo "$MUXERS" ;;
    parser) echo "$PARSERS" ;; bsf) echo "$BSFS" ;; filter) echo "$FILTERS" ;;
  esac
}

# The distribution's hardening flags (stack protector, _FORTIFY_SOURCE,
# control-flow protection, full RELRO, ...), and no build path in the
# binaries (av_assert's __FILE__): the source folder is ffmpeg-<version>.
# Without LTO, as Debian builds FFmpeg (its x86 assembly's symbols don't
# survive link-time optimisation), and without dpkg's own path mapping
# (the one here names the source folder).
DEB_BUILD_MAINT_OPTIONS="hardening=+all optimize=-lto reproducible=-fixfilepath,-fixdebugpath"
export DEB_BUILD_MAINT_OPTIONS
# (Not the caller's own additions: reproducible.sh's DEB_*FLAGS_APPEND name
# OST's build folders, which would end up in the libraries' configuration
# string.)
bflags() { env -u DEB_CFLAGS_APPEND -u DEB_CPPFLAGS_APPEND -u DEB_LDFLAGS_APPEND -u DEB_CXXFLAGS_APPEND \
  -u CFLAGS -u CPPFLAGS -u LDFLAGS -u CXXFLAGS dpkg-buildflags --get "$1" 2>/dev/null; }
cflags="$(bflags CFLAGS || echo -O2) $(bflags CPPFLAGS || true) -ffile-prefix-map=$S=ffmpeg-$FFMPEG_VERSION"
ldflags=$(bflags LDFLAGS || true)

set -- --prefix="$P" --libdir="$P/lib" --shlibdir="$P/lib" --incdir="$P/include" \
  --enable-shared --disable-static --enable-pic \
  --disable-programs --disable-doc --disable-avdevice \
  --enable-gpl --enable-version3 --disable-autodetect --disable-everything \
  --enable-pthreads --enable-zlib --enable-openssl --enable-libx264 --enable-libdav1d \
  --enable-vaapi --enable-libdrm --enable-ffnvcodec --enable-cuda --enable-nvdec --enable-nvenc \
  --enable-swscale --enable-swresample --enable-avfilter --enable-avformat --enable-avcodec
for kind in $KINDS; do
  for n in $(names "$kind"); do set -- "$@" "--enable-$kind=$n"; done
done
(cd "$S" && ./configure "$@" --extra-cflags="$cflags" --extra-ldflags="$ldflags") > "$W/configure.log" 2>&1 || {
  tail -n 40 "$S/ffbuild/config.log" >&2
  echo "error: FFmpeg's configure failed (log: $W/configure.log)" >&2
  exit 1
}
# avcodec_configuration() returns the configure line, which names the
# build's folders: the same fixed names as -ffile-prefix-map above, so the
# libraries don't depend on where they were built.
sed -i "/^#define FFMPEG_CONFIGURATION /s|$S|ffmpeg-$FFMPEG_VERSION|g; /^#define FFMPEG_CONFIGURATION /s|$P|/usr|g" "$S/config.h"
# No absolute path but /usr may remain in it (a build folder would make
# the libraries differ from build to build).
if grep '^#define FFMPEG_CONFIGURATION ' "$S/config.h" | grep -o '[= ]/[^ "]*' | grep -qv '^[= ]/usr'; then
  echo "error: FFmpeg's configuration string names a build folder:" >&2
  grep '^#define FFMPEG_CONFIGURATION ' "$S/config.h" | grep -o '[= ]/[^ "]*' | grep -v '^[= ]/usr' >&2
  exit 1
fi
# configure ignores a component name it doesn't know (a renamed demuxer):
# check every one asked for is in the build.
missing=""
for kind in $KINDS; do
  for n in $(names "$kind"); do
    u=$(echo "${n}_$kind" | tr '[:lower:]' '[:upper:]')
    grep -q "^#define CONFIG_$u 1$" "$S/config_components.h" || missing="$missing ${n}_$kind"
  done
done
[ -z "$missing" ] || { echo "error: not in FFmpeg's build:$missing" >&2; exit 1; }

make -C "$S" -j "$JOBS" >"$W/make.log" 2>&1 || { tail -n 60 "$W/make.log" >&2; exit 1; }
rm -rf "${P:?}/lib" "${P:?}/include" "${P:?}/share"
make -C "$S" install >"$W/install.log" 2>&1 || { tail -n 30 "$W/install.log" >&2; exit 1; }
# Every library links: a program against all of them fails on a symbol one
# of them needs and no enabled component defines (a shared library is
# built with it undefined, and fails only when loaded, bound now).
printf 'int main(void) { return 0; }\n' > "$W/link-check.c"
# shellcheck disable=SC2046,SC2086  # the libraries and the flags are words
cc -o "$W/link-check" "$W/link-check.c" -L"$P/lib" -Wl,-rpath-link,"$P/lib" -Wl,--no-as-needed \
  $(for l in "$P"/lib/lib*.so; do n=${l##*/lib}; echo "-l${n%.so}"; done) $ldflags \
  || { echo "error: FFmpeg's libraries don't link (an undefined symbol above)" >&2; exit 1; }
rm -f "$W/link-check" "$W/link-check.c"

D=$P/share/doc/ffmpeg
mkdir -p "$D"
# FFmpeg's licence (GPL-3.0-or-later as configured: x264 is GPL, and
# OpenSSL 3's Apache-2.0 licence needs version 3) and the record of what
# was built.
cp "$S/COPYING.GPLv3" "$S/COPYING.LGPLv3" "$S/LICENSE.md" "$D/"
{
  echo "name: FFmpeg"
  echo "version: $FFMPEG_VERSION"
  echo "licence: GPL-3.0-or-later"
  echo "source: $FFMPEG_URL"
  echo "sha256: $FFMPEG_SHA256"
  echo "built-by: OST's release build (desktop/packaging/build-ffmpeg.sh)"
  # The libraries by soname, as they're bundled.
  printf 'files:'
  for f in "$P"/lib/lib*.so.*; do
    case "$f" in *.so.*.*) ;; *) printf ' %s' "$(basename "$f")" ;; esac
  done
  echo
  printf 'configure:'
  for a in "$@"; do printf ' %s' "$a"; done | sed "s|$P|<prefix>|g"
  echo
} > "$D/BUILD-INFO"
# Every source file compiled into the libraries (FFmpeg's own paths),
# with the files #included into them (the *_template.c files and FFmpeg's
# own headers): each object's file and what its dependency file (-MMD)
# lists. The VEX's
# evidence that code a vulnerability is in isn't in the build
# (tools/vex/ffmpeg-triage.mjs).
(cd "$S" && {
  find lib* -name '*.o' | sed 's/\.o$//' | while read -r o; do
    for e in c S asm cpp; do if [ -f "$o.$e" ]; then echo "$o.$e"; fi; done
  done
  find lib* -name '*.d' -exec cat {} + | tr -d '\134' | tr ' ' '\n' | sed "s|^$S/||; s|^\./||"
} | grep -E '^lib[a-z0-9]+/.*\.(c|S|asm|cpp|h)$' | LC_ALL=C sort -u) > "$D/SOURCES"
[ -s "$D/SOURCES" ] || { echo "error: no compiled sources found for $D/SOURCES" >&2; exit 1; }
echo "FFmpeg $FFMPEG_VERSION in $P: $(sed -n 's/^files: //p' "$D/BUILD-INFO")"
