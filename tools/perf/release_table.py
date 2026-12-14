#!/usr/bin/env python3
"""The release scoreboard's table (docs/perf/benchmarks.md): per metric, OST
against Teams desktop, each cell with its median, p90 (nearest rank),
spread (min–max), n and the machine load of its runs.

    tools/perf/release_table.py OST.jsonl [MORE.jsonl …] TEAMS.jsonl [--commit sha]

Unlike summarize.py it never mixes loaded and clean runs silently: every run
counts, and each cell gives its load range (linuxlt's 1-minute load average,
testpc1's CPU %), so a reader sees how quiet each machine was. Only cold
runs count for the interaction metrics (warm launches repeat the chat
opens), as in the method. RAM cells give PSS for OST and the private working
set for Teams (the scoreboard's units); the RAM table below the main one
gives every unit both clients have (tools/perf/ost_bench.py's mem_mb says
how OST's committed, accountable and anonymous memory are counted).
"""
import argparse
import json
import math
import re
import statistics
from collections import defaultdict

from summarize import ORDER, RENAME, fmt, unit_of


def p90(xs):
    s = sorted(xs)
    return s[max(0, math.ceil(0.9 * len(s)) - 1)]


def load_of(r):
    load = r.get("load")
    if isinstance(load, (int, float)):
        return ("la", float(load))
    m = re.search(r"cpu_pct=([0-9.]+)", str(load or ""))
    return ("cpu", float(m.group(1))) if m else (None, None)


def cell(xs, u, loads):
    if not xs:
        return "–"
    kinds = {k for k, _ in loads if k}
    vals = [v for k, v in loads if k]
    load = ""
    if vals:
        lo, hi = min(vals), max(vals)
        rng = f"{lo:.2f}–{hi:.2f}" if "la" in kinds else f"{lo:.1f}–{hi:.1f}%"
        load = f"; load {rng}" if "la" in kinds else f"; CPU {rng}"
    spread = f"{fmt(min(xs), u)}–{fmt(max(xs), u)}"
    return f"{fmt(statistics.median(xs), u)} (p90 {fmt(p90(xs), u)}; {spread}) n={len(xs)}{load}"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="+")
    args = ap.parse_args()
    data, loads = defaultdict(list), defaultdict(list)
    mem = defaultdict(lambda: defaultdict(list))
    for path in args.files:
        with open(path) as f:
            for line in f:
                if not line.strip():
                    continue
                r = json.loads(line)
                # An idle run during which the account did something
                # (ost_bench's "valid": false) doesn't count.
                if r.get("valid") is False:
                    continue
                m = RENAME.get(r["metric"], r["metric"])
                warm_only = ("startup_warm", "qml_ready", "first_frame")
                if r.get("client") == "ost" and r.get("mode") == "warm" and not m.startswith(warm_only):
                    continue
                if m in ("qml_ready", "first_frame") and r.get("mode"):
                    m = f"{m} ({r['mode']})"
                if r.get("variant"):  # e.g. install_mb (.deb), install_mb (AppImage)
                    m = f"{m} ({r['variant']})"
                v = r.get("ms", r.get("mb", r.get("pct")))
                if not isinstance(v, (int, float)):
                    continue
                data[(r["client"], m)].append(float(v))
                loads[(r["client"], m)].append(load_of(r))
                if r.get("mem"):
                    for k, x in r["mem"].items():
                        mem[(r["client"], m)][k].append(x)
                # Teams' RAM rows: the value is the private working set; the
                # note has the private bytes and the whole working set.
                if r.get("client") == "teams-desktop" and m.endswith("_mb"):
                    note = r.get("note", "")
                    mem[(r["client"], m)]["private_ws"].append(float(v))
                    for k, pat in (("committed", r"private bytes ([0-9.]+) MB"), ("ws", r"working set ([0-9.]+) MB")):
                        mm = re.search(pat, note)
                        if mm:
                            mem[(r["client"], m)][k].append(float(mm.group(1)))
    # The scoreboard's order; an OST variant (`install_mb (.deb)`) takes its
    # metric's place, against Teams' one row of that metric.
    names = {m for (_, m) in data}
    metrics = []
    for m in ORDER:
        variants = sorted(x for x in names if x.startswith(m + " ("))
        metrics += variants if variants else ([m] if m in names else [])
    metrics += sorted(names - set(metrics) - set(ORDER))
    print("| Metric | OST | Teams desktop | Winner | OST against Teams |")
    print("|---|---|---|---|---|")
    for m in metrics:
        u = unit_of(m.split(" ")[0])
        # (A variant of OST's, e.g. its .deb or AppImage, against Teams' one row.)
        tm = m if ("teams-desktop", m) in data else m.split(" (")[0]
        o, t = data.get(("ost", m), []), data.get(("teams-desktop", tm), [])
        win, gap = "–", "–"
        if o and t:
            mo, mt = statistics.median(o), statistics.median(t)
            win = "OST" if mo < mt else ("Teams desktop" if mt < mo else "tie")
            d = mo - mt
            pct = f" ({'+' if d > 0 else '−'}{abs(100 * d / mt):.0f}%)" if mt else ""
            gap = f"{'+' if d > 0 else '−'}{fmt(abs(d), u)}{pct}"
        oc, tc = cell(o, u, loads[("ost", m)]), cell(t, u, loads[("teams-desktop", tm)])
        print(f"| `{m}` | {oc} | {tc} | {win} | {gap} |")
    print()
    print("| RAM metric, MB (2^20 bytes), median (min–max) | OST working set (RSS) | OST private resident (USS)"
          " | OST committed | OST accountable mappings | OST anonymous, touched (+ swap) | OST PSS"
          " | Teams working set | Teams private working set | Teams committed (private bytes) |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for m in metrics:
        if not m.endswith("_mb") or m.startswith(("install", "download")):
            continue
        o, t = mem.get(("ost", m), {}), mem.get(("teams-desktop", m), {})

        def c(d, k):
            xs = d.get(k, [])
            return f"{statistics.median(xs):.0f} ({min(xs):.0f}–{max(xs):.0f}) n={len(xs)}" if xs else "–"
        cols = [c(o, "rss"), c(o, "private"), c(o, "committed"), c(o, "accountable"), c(o, "anon"), c(o, "pss"),
                c(t, "ws"), c(t, "private_ws"), c(t, "committed")]
        print(f"| `{m}` | " + " | ".join(cols) + " |")


if __name__ == "__main__":
    main()
