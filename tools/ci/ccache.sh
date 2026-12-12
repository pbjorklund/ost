#!/bin/sh
# The compiler cache for the C++ that CI's build scripts compile (TASK-0668):
# above all desktop/build.rs's, which compiles qmlcachegen's C++ for every
# QML file, the same bytes from one run to the next for every QML file a
# change leaves alone (docs/desktop-backend.md). Rust is cached by
# Swatinem/rust-cache; this is only the C++.
#
# ccache hands back an object only when the compiler, its flags and the
# preprocessed source are the same as when it was made (and replays the
# compiler's warnings), so a build from the cache is the build without it.
# The cache is saved from main only (ci.yml); pull requests restore it.
#
#   sh tools/ci/ccache.sh key <name>   the cache key and prefix (step outputs)
#   sh tools/ci/ccache.sh setup        after restoring the cache, before cargo
#   sh tools/ci/ccache.sh finish       after the build: statistics, and with
#                                      OST_SAVE_COMPILER_CACHE=true, drop what
#                                      this run didn't use before it's saved
#
# The settings live in /etc/ccache.conf, not in CCACHE_* variables:
# rust-cache's key hashes every variable whose name starts with CC, and
# debhelper (the Ubuntu 26.10 package's build) gives the build a HOME of its
# own. Only c++ goes through ccache, what cc-rs runs for C++; cc stays
# itself, as rustc links with it.
set -eu
dir=/ccache
start=/tmp/ost-ccache-start
case "${1:-}" in
key)
  name=${2:?usage: ccache.sh key <name>}
  # One key per four hours: main saves at most six times a day per job (a
  # run whose restore matched the key exactly saves nothing), and a pull
  # request restores the newest, at most a few hours behind main.
  {
    echo "key=ccache-v1-$name-$(($(date -u +%s) / 14400))"
    echo "prefix=ccache-v1-$name-"
  } >> "$GITHUB_OUTPUT"
  ;;
setup)
  command -v ccache > /dev/null || { echo "ccache is not installed" >&2; exit 1; }
  mkdir -p "$dir" /opt/ost-ccache
  printf 'cache_dir = %s\nmax_size = 3G\n' "$dir" > /etc/ccache.conf
  ln -sf "$(command -v ccache)" /opt/ost-ccache/c++
  echo /opt/ost-ccache >> "$GITHUB_PATH"
  date +%s > "$start"
  ccache --zero-stats > /dev/null
  echo "ccache $(ccache --version | head -n 1 | awk '{print $3}'), restored: $(du -sh "$dir" | cut -f1)"
  ;;
finish)
  [ -f "$start" ] || { echo "the compiler cache wasn't set up"; exit 0; }
  ccache --show-stats
  hits=$(ccache --print-stats | awk '$1 == "direct_cache_hit" || $1 == "preprocessed_cache_hit" { n += $2 } END { print n + 0 }')
  misses=$(ccache --print-stats | awk '$1 == "cache_miss" { print $2 }')
  line="C++ compiler cache: $hits hits, ${misses:-0} misses"
  if [ "${OST_SAVE_COMPILER_CACHE:-}" = true ]; then
    # Only what this run used or added is saved: one build's objects.
    ccache --evict-older-than "$(($(date +%s) - $(cat "$start") + 60))s" > /dev/null
    line="$line; saved: $(du -sh "$dir" | cut -f1)"
  fi
  echo "$line"
  echo "$line" >> "${GITHUB_STEP_SUMMARY:-/dev/null}"
  ;;
*)
  echo "usage: ccache.sh key <name> | setup | finish" >&2
  exit 2
  ;;
esac
