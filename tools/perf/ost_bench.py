#!/usr/bin/env python3
"""Run OST's benchmark suite (docs/perf/benchmarks.md) and append JSON lines.

Runs a test-harness build of ost-desktop with --perf-test on this machine
(linuxlt, or WSL on a test PC) `--runs` times, each a separate launch, and
turns its PERF lines into results:

    {"client": "ost", "host": ..., "metric": ..., "run": i, "ms": ...,
     "mode": "cold"|"warm", "load": ..., "ts": ...}

RAM and CPU are sampled from /proc over the app's whole process tree
(ost-desktop and its QtWebEngineProcess helpers) at the suite's markers:
chats20_done (ram_20chats_mb), idle_sample/idle_end (idle_ram_mb,
idle_cpu_pct), call_cpu_start/call_cpu_end (call_cpu_pct).

Both idle results carry "activity", what the account did from idle_start
to idle_end (the app's idle_activity lines: a banner, a call, a call on another
device; and the backend's chat pushes, "chat_push new=N", whose log
line is added to whatever RUST_LOG the caller set), and "valid": false
when there was any.
The account lock keeps other runs from signing in as the test account,
not other accounts from messaging or calling it; only valid runs count
on the scoreboard (docs/perf/benchmarks.md).

    tools/perf/ost_bench.py BINARY OUT.jsonl [--runs 5] [--mode cold|warm]
        [--suite chats,channel,...] [--host linuxlt] [--force]
        [--timeout 900] [-- extra ost-desktop args]

cold drops the page cache first (needs passwordless sudo); warm launches
again right after the previous run quit (one unmeasured launch first).
The machine's 1-minute load average must be under --max-load (1.5) before
each run, unless --force; the load is recorded either way.
"""

import argparse
import datetime
import json
import os
import re
import shlex
import subprocess
import sys
import time

CLK = os.sysconf("SC_CLK_TCK")
PERF = re.compile(r"PERF (.*)$")
# The backend's line for each chat push (logged at info: RUST_LOG=info or
# ost_desktop::backend::backend_qobject=info); one with new=0 still reads
# the chat list back.
CHAT_PUSH = re.compile(r"chat push chats=\d+ (new=\d+)")
ANSI = re.compile(r"\x1b\[[0-9;]*m")


def loadavg():
    with open("/proc/loadavg") as f:
        return float(f.read().split()[0])


def tree(pid):
    """pid and all its descendants, from every process's parent pid (a
    helper started by a worker thread isn't in the main thread's
    /proc/<pid>/task/<pid>/children)."""
    kids = {}
    for d in os.listdir("/proc"):
        if not d.isdigit():
            continue
        try:
            with open(f"/proc/{d}/stat") as f:
                ppid = int(f.read().rsplit(")", 1)[1].split()[1])
        except (OSError, IndexError, ValueError):
            continue
        kids.setdefault(ppid, []).append(int(d))
    out, todo = [], [pid]
    while todo:
        p = todo.pop()
        out.append(p)
        todo += kids.get(p, [])
    return out


def mem_mb(pid):
    """The tree's memory, in MB (2^20 bytes), in the units Teams' side
    reports too:
    - rss: resident, shared pages included (Windows' working set);
    - private: Private_Clean + Private_Dirty, resident (the private
      working set);
    - committed: Windows' private bytes count committed private memory,
      touched or not. Here: the size of every mapping the kernel charges to
      the commit limit (VmFlags `ac`: private writable memory, touched or
      not), plus the touched pages (Anonymous + Swap) of private mappings
      it doesn't charge (MAP_NORESERVE), which are committed by use;
    - accountable: the first part alone (runs before 2026-12-06 recorded
      it as `committed`);
    - anon: Anonymous + Swap, the private memory actually touched;
    - pss."""
    keys = {"Rss": "rss", "Pss": "pss", "Private_Clean": "private", "Private_Dirty": "private",
            "Anonymous": "anon", "Swap": "anon"}
    tot = dict.fromkeys(("rss", "pss", "private", "committed", "accountable", "anon"), 0)
    for p in tree(pid):
        try:
            size = touched = 0
            with open(f"/proc/{p}/smaps") as f:
                for line in f:
                    k, _, rest = line.partition(":")
                    if k in keys:
                        n = int(rest.split()[0])
                        tot[keys[k]] += n
                        if keys[k] == "anon":
                            touched += n
                    elif k == "Size":
                        size, touched = int(rest.split()[0]), 0
                    elif k == "VmFlags":  # a mapping's last line
                        if "ac" in rest.split():
                            tot["committed"] += size
                            tot["accountable"] += size
                        else:
                            tot["committed"] += touched
        except (OSError, ValueError, IndexError):
            pass
    return {k: round(v / 1024, 1) for k, v in tot.items()}


def cpu_ticks(pid):
    """CPU ticks (utime + stime) of each process in the tree, by pid."""
    out = {}
    for p in tree(pid):
        try:
            with open(f"/proc/{p}/stat") as f:
                fields = f.read().rsplit(")", 1)[1].split()
            out[p] = int(fields[11]) + int(fields[12])
        except (OSError, IndexError):
            pass
    return out


def cpu_pct(start, pid):
    """CPU % since `start` = (time, cpu_ticks): a process seen at both ends
    counts its difference, one started in between its whole time, and one
    that exited is left out (its share inside the window is unknown)."""
    t, before = start
    now = cpu_ticks(pid)
    used = sum(v - before.get(p, 0) for p, v in now.items())
    return round(100 * max(used, 0) / CLK / (time.time() - t), 2)


def parse(line):
    """A PERF line's (metric, value, extra) results."""
    try:
        w = shlex.split(line, posix=True) if '"' in line else line.split()
    except ValueError:  # an unbalanced quote in a chat's name
        w = line.split()
    if not w:
        return []
    k = w[0]
    def num(s):
        return float(s) if re.fullmatch(r"-?\d+(\.\d+)?", s) else None

    if k == "chatlist" and len(w) > 1:
        return [("startup_chatlist", num(w[1]), {"chats": w[3] if len(w) > 3 else ""})]
    if k == "interactive":
        return [("startup_interactive", num(w[1]), {})]
    if k in ("qml_ready", "first_frame"):
        return [(k, num(w[1]), {})]
    if k == "chat" and len(w) >= 5 and w[3] == "open":
        return [(f"open_chat_{w[1]}", num(w[4]), {"name": w[2]})]
    if k == "channel" and len(w) >= 4 and w[2] == "open":
        return [("open_channel", num(w[3]), {"name": w[1]})]
    if (
        k.endswith(("_done", "_incomplete"))
        or k.startswith("send_cleanup")
        or k.startswith(("seed300", "unseed300", "unmeeting", "seedchats"))
        or k in ("receive_chat", "receive_ids")
    ):
        return []  # markers and setup steps, not measurements
    if len(w) >= 2 and num(w[1]) is not None:
        extra = dict(zip(w[2::2], w[3::2], strict=False))
        return [(k, num(w[1]), extra)]
    return []


def run_once(args, i, mode, extra):
    env = dict(os.environ)
    env.setdefault("BROWSER", "/bin/true")
    # The backend's chat push lines (info) mark idle runs with account
    # activity, so they're on whatever filter the caller set.
    log = env.get("RUST_LOG", "warn,ost_net=debug")
    if "backend_qobject=" not in log:
        log += ",ost_desktop::backend::backend_qobject=info"
    env["RUST_LOG"] = log
    load = loadavg()
    if load > args.max_load and not args.force and i >= 0:
        for _ in range(30):
            time.sleep(20)
            load = loadavg()
            if load <= args.max_load:
                break
        else:
            print(f"load {load} stays over {args.max_load}; skipping run {i}", file=sys.stderr)
            return []
        # A warm start is a relaunch within seconds of quitting: after the
        # wait, warm the caches again with an unmeasured launch first.
        if mode == "warm":
            run_once(args, -1, "warm", extra)
            load = loadavg()
    if mode == "cold":
        dropped = subprocess.run(["sudo", "-n", "sh", "-c", "sync; echo 3 > /proc/sys/vm/drop_caches"], check=False)
        if dropped.returncode != 0:
            sys.exit("cold run: dropping the page cache failed (needs passwordless sudo); no cold results recorded")
        time.sleep(2)
    log_path = f"{args.out}.run{i}.{mode}.log"
    t0 = time.time_ns() // 1_000_000  # exact integer ms (docs/perf/benchmarks.md, Launch time)
    cmd = [args.binary, "--perf-test", f"--perf-t0={t0}", f"--perf-suite={args.suite}"] + extra
    with open(log_path, "w") as log:
        proc = subprocess.Popen(cmd, stdout=log, stderr=subprocess.STDOUT, env=env)
    results, marks = [], {}
    activity = None  # what the account did since idle_start (None before it)
    pos = 0
    deadline = time.time() + args.timeout
    stamp = datetime.datetime.now(datetime.UTC).isoformat(timespec="seconds")

    def add(metric, value, unit="ms", **more):
        r = {
            "client": "ost",
            "host": args.host,
            "metric": metric,
            "run": i,
            unit: value,
            "mode": mode,
            "load": load,
            "ts": stamp,
        }
        r.update(more)
        results.append(r)

    def drain():
        """Read and parse what the app logged since the last call."""
        nonlocal pos
        with open(log_path, errors="replace") as f:
            f.seek(pos)
            chunk = f.read()
            pos = f.tell()
        handle(chunk)

    def handle(chunk):
        nonlocal activity
        for line in chunk.splitlines():
            push = CHAT_PUSH.search(ANSI.sub("", line)) if activity is not None else None
            if push:
                activity.append(f"chat_push {push.group(1)}")
            m = PERF.search(line)
            if not m:
                continue
            body = m.group(1)
            word = body.split()[0] if body.split() else ""
            if word == "idle_start":
                activity = []
            elif word == "idle_activity" and activity is not None:
                activity.append(" ".join(body.split()[1:]) or "?")
            elif word == "chats20_done":
                m = mem_mb(proc.pid)
                add("ram_20chats_mb", m["pss"], unit="mb", mem=m)
            elif word == "idle_sample":
                m = mem_mb(proc.pid)
                acts = list(activity or [])
                add("idle_ram_mb", m["pss"], unit="mb", mem=m, activity=acts, valid=not acts)
                marks["idle"] = (time.time(), cpu_ticks(proc.pid))
                marks["idle_ram"] = results[-1]
            elif word == "idle_end" and "idle" in marks:
                t, c = marks.pop("idle")
                acts = list(activity or [])
                add("idle_cpu_pct", cpu_pct((t, c), proc.pid), unit="pct", activity=acts, valid=not acts)
                # The RAM result answers for the whole idle run too: activity
                # up to idle_end (right after the sample included) voids it.
                ram = marks.pop("idle_ram", None)
                if ram is not None:
                    ram["activity"], ram["valid"] = list(acts), not acts
            elif word == "call_cpu_start":
                marks["call"] = (time.time(), cpu_ticks(proc.pid))
            elif word == "call_cpu_end" and "call" in marks:
                t, c = marks.pop("call")
                add("call_cpu_pct", cpu_pct((t, c), proc.pid), unit="pct")
            for metric, value, more in parse(body):
                if value is None:
                    continue
                if metric.startswith("startup_"):
                    metric = metric.replace("startup_", f"startup_{mode}_")
                add(metric, value, **{"detail": more} if more else {})

    while proc.poll() is None and time.time() < deadline:
        time.sleep(0.2)
        drain()
    # What the app wrote just before it quit (its last step's line).
    drain()
    if proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(20)
        except subprocess.TimeoutExpired:
            proc.kill()
    return results


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("binary")
    ap.add_argument("out")
    ap.add_argument("--runs", type=int, default=5)
    ap.add_argument("--mode", choices=["cold", "warm"], default="cold")
    ap.add_argument("--suite", default="chats,channel")
    ap.add_argument("--host", default=os.uname().nodename)
    ap.add_argument("--max-load", type=float, default=1.5)
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--timeout", type=int, default=900)
    args, extra = ap.parse_known_args()
    extra = [e for e in extra if e != "--"]
    if args.mode == "warm":
        run_once(args, -1, "warm", extra)  # the unmeasured launch that warms the caches
    with open(args.out, "a") as out:
        for i in range(args.runs):
            for r in run_once(args, i, args.mode, extra):
                out.write(json.dumps(r) + "\n")
                print(json.dumps(r))
            out.flush()
            time.sleep(3 if args.mode == "warm" else 10)


if __name__ == "__main__":
    main()
