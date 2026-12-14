#!/usr/bin/env bash
# teams_web.sh: Teams web (Chrome on linuxlt) side of the perf benchmark (docs/perf/benchmarks.md).
# Runs on the laptop; drives linuxlt over ssh and Chrome over a CDP tunnel (teams_cdp.mjs).
#
#   teams_web.sh setup                 start our own Chrome (profile ~/perf-teamsweb/profile) and
#                                      sign it in as ost-test1 (ost-signin's CDP sign-in)
#   teams_web.sh startup cold|warm N   N startup runs (cold: Chrome quit, page cache dropped, new
#                                      Chrome process; warm: relaunch within 10 s of quitting)
#   teams_web.sh metrics N [list]      N runs of the interactive metrics (teams_cdp.mjs run)
#   teams_web.sh idle                  10 min idle, then PSS (MB) + CPU % over 60 s of the Chrome tree
#   teams_web.sh ram20                 open 20 chats 1.5 s apart, then PSS of the tree
#   teams_web.sh callcpu N             N echo-bot test calls; CPU % of the tree from 3 s after
#                                      connect, over 20 s (the echo bot hangs up after ~25 s)
#   teams_web.sh stop                  quit our Chrome (CDP Browser.close, then TERM by pid) and the tunnel
#
# Env: PORT (CDP port on linuxlt, default 9538, also used locally for the tunnel), OUT (results jsonl),
# LOCK (flock file shared with the OST runs), FORCE=1 to run despite load >= 1.5.
# Every batch takes $LOCK, checks linuxlt's 1-min load average (< 1.5) and records it as "load".
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
PORT=${PORT:-9538}
H=linuxlt
OUT=${OUT:-/tmp/claude-1000/-home-randy/1aef880d-8949-41e5-b7ba-2bfdba08c825/scratchpad/perfbench/teams-results.jsonl}
LOCK=${LOCK:-/tmp/claude-1000/-home-randy/1aef880d-8949-41e5-b7ba-2bfdba08c825/scratchpad/perfbench/linuxlt-measure.lock}
# shellcheck disable=SC2016  # expanded on linuxlt, not here
RDIR='$HOME/perf-teamsweb'
ENVS='XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-0 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus'
CDP() { node "$HERE/teams_cdp.mjs" "$@"; }
rsh() { timeout "${T:-60}" ssh -o BatchMode=yes "$H" "$@"; }

load_note() {
  local la; la=$(rsh "cut -d' ' -f1 /proc/loadavg")
  if [ "${FORCE:-0}" != 1 ] && awk -v l="$la" 'BEGIN{exit !(l>=1.5)}'; then echo "linuxlt load $la >= 1.5, refusing (FORCE=1 overrides)" >&2; return 1; fi
  echo "linuxlt load1=$la${FORCE:+ forced}"
}
tunnel_up() {
  if ss -ltn "sport = :$PORT" | grep -q LISTEN; then return 0; fi
  ssh -f -N -o ExitOnForwardFailure=yes -L "$PORT:127.0.0.1:$PORT" "$H"
}
# Chrome's pid, only while it runs (a stale chrome.pid prints nothing).
chrome_pid() { rsh "p=\$(cat $RDIR/chrome.pid 2>/dev/null) && kill -0 \"\$p\" 2>/dev/null && echo \"\$p\"" || true; }
# launch Chrome; prints the launch wall clock (epoch ms on linuxlt, taken right before exec;
# %s%N less six digits, as uutils' date gets %3N wrong: see ci_guard.sh)
chrome_launch() {
  rsh "mkdir -p $RDIR; cd $RDIR; t0=\$(date +%s%N); t0=\${t0%??????}; $ENVS setsid nohup google-chrome --user-data-dir=$RDIR/profile \
    --remote-debugging-port=$PORT --ozone-platform=wayland --no-first-run --no-default-browser-check \
    --use-fake-device-for-media-stream --use-fake-ui-for-media-stream --window-size=1600,1000 \
    https://teams.cloud.microsoft/ >> chrome.log 2>&1 < /dev/null & echo \$! > chrome.pid; echo \$t0"
}
chrome_quit() {
  local pid; pid=$(chrome_pid)
  [ -z "$pid" ] && return 0
  CDP close --port "$PORT" || true
  for _ in $(seq 50); do rsh "kill -0 $pid 2>/dev/null" || return 0; sleep 0.2; done
  rsh "kill -TERM $pid"; sleep 2
}
# Chrome's process tree on linuxlt: PSS (MB, from /proc/<pid>/smaps_rollup) and CPU ticks
# shellcheck disable=SC2016  # a function run on linuxlt
REMOTE_TREE='tree() { echo $1; for c in $(cat /proc/$1/task/*/children 2>/dev/null); do tree $c; done; }'
pss_mb() { rsh "$REMOTE_TREE; s=0; for p in \$(tree \$(cat $RDIR/chrome.pid)); do v=\$(awk '/^Pss:/{print \$2}' /proc/\$p/smaps_rollup 2>/dev/null); s=\$((s+\${v:-0})); done; echo \$((s/1024))"; }
# CPU % of the tree over $1 seconds (100% = one core)
cpu_pct() { T=$(( $1 + 30 )) rsh "$REMOTE_TREE; ticks() { for p in \$(tree \$(cat $RDIR/chrome.pid)); do v=\$(awk '{print \$14+\$15}' /proc/\$p/stat 2>/dev/null) && echo \"\$p \$v\"; done; }; a=\$(ticks); s0=\$(date +%s%N); sleep $1; b=\$(ticks); s1=\$(date +%s%N); printf '%s\\n--\\n%s\\n' \"\$a\" \"\$b\" | awk -v d=\$(( (s1-s0)/1000000 )) -v hz=\$(getconf CLK_TCK) '/^--/{s=1; next} NF==2 && !s {a[\$1]=\$2} NF==2 && s {u += \$2 - ((\$1 in a) ? a[\$1] : 0)} END{if (u<0) u=0; printf \"%.2f\", 100*u/hz/(d/1000)}'"; }
# The record's UTC time to the millisecond: %N in full, less its last six digits
# (uutils' date drops %N's leading zeros for %3N: see ci_guard.sh).
utc_ms() { local t; t=$(date -u +%Y-%m-%dT%H:%M:%S.%N); echo "${t%??????}Z"; }
emit() { # metric value-key value run load [note]
  printf '{"client":"teams-web","host":"linuxlt","metric":"%s","run":%s,"%s":%s,"load":"%s","ts":"%s"%s}\n' \
    "$1" "$4" "$2" "$3" "$5" "$(utc_ms)" "${6:+,\"note\":\"$6\"}" | tee -a "$OUT"
}

cmd=${1:-}; shift || true
case "$cmd" in
  setup)
    [ -n "$(chrome_pid)" ] || chrome_launch >/dev/null
    tunnel_up; sleep 8
    "$HOME/coding/ost/.local/signin/ost-signin" ost ost-test1 --host "$H" --port "$PORT" || true ;;
  startup)
    kind=$1; n=${2:-5}
    exec 9>"$LOCK"; flock 9
    tunnel_up
    for i in $(seq "$n"); do
      L=$(load_note)
      if [ "$kind" = cold ]; then
        chrome_quit; sleep 5
        rsh "sync; echo 3 | sudo -n tee /proc/sys/vm/drop_caches >/dev/null"; L="$L, page cache dropped"
      else
        chrome_quit   # warm: relaunch right away (well within 10 s)
      fi
      t0=$(chrome_launch)
      CDP startup --port "$PORT" --t0 "$t0" --kind "$kind" --run "$i" --client teams-web --host linuxlt --out "$OUT" --load "$L" --timeout 120000
      sleep 20  # let it settle before quitting
    done ;;
  metrics)
    n=${1:-5}; list=${2:-}
    exec 9>"$LOCK"; flock 9
    L=$(load_note); tunnel_up
    CDP run --port "$PORT" --client teams-web --host linuxlt --out "$OUT" --runs "$n" --load "$L" --load-cmd "$0" ${list:+--metrics "$list"} ;;
  loadnote)  # one measurement's load note (teams_cdp.mjs --load-cmd)
    echo "linuxlt load1=$(rsh "cut -d' ' -f1 /proc/loadavg")" ;;
  idle)
    tunnel_up; CDP neutral --port "$PORT"
    echo "idle 10 min (lock not held)"; sleep 600
    exec 9>"$LOCK"; flock 9
    L=$(load_note)
    for i in 1 2 3 4 5; do   # five consecutive 60 s windows after the 10 min
      ram=$(pss_mb); cpu=$(cpu_pct 60)
      emit idle_ram_mb mb "$ram" "$i" "$L" "PSS of the Chrome tree, $((10 + i - 1)) min idle"
      emit idle_cpu_pct pct "$cpu" "$i" "$L" "60 s window starting $((10 + i - 1)) min idle"
    done ;;
  ram20)
    exec 9>"$LOCK"; flock 9
    L=$(load_note); tunnel_up
    for i in $(seq "${1:-1}"); do  # repeated passes in the same Chrome session
      # (Fewer than 20 chats shown: no sample for this pass.)
      if ! CDP open20 --port "$PORT"; then continue; fi
      sleep 3
      emit ram_20chats_mb mb "$(pss_mb)" "$i" "$L" "PSS after pass $i of opening 20 chats (same session)"
    done ;;
  callcpu)
    n=${1:-5}
    exec 9>"$LOCK"; flock 9
    tunnel_up
    for i in $(seq "$n"); do
      L=$(load_note)
      # (A call that never connects is no sample: skip the run.)
      if ! CDP testcall --port "$PORT"; then CDP hangup --port "$PORT" || true; sleep 30; continue; fi
      sleep 3
      emit call_cpu_pct pct "$(cpu_pct 20)" "$i" "$L" "echo-bot test call, fake camera off-by-default, 20 s from 3 s after connect"
      CDP hangup --port "$PORT"; sleep 30
    done ;;
  stop)
    chrome_quit
    for p in $(ss -ltnpH "sport = :$PORT" | grep -o 'pid=[0-9]*' | cut -d= -f2 | sort -u); do
      [ "$(ps -o comm= -p "$p")" = ssh ] && kill "$p"
    done ;;
  *) sed -n '2,20p' "$0"; exit 2 ;;
esac
