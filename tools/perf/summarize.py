#!/usr/bin/env python3
"""Turn benchmark JSON lines into the scoreboard (docs/perf/benchmarks.md).

    tools/perf/summarize.py RESULTS.jsonl [MORE.jsonl …] [--hosts ost=linuxlt]

Each line is one run: {"client": "ost"|"teams-desktop"|"teams-web", "host",
"metric", "run", "ms"|"mb"|"pct", ...}. Prints a Markdown table with each
client's median and p90 (nearest rank), the winner (lower is better) and
OST's gap to the best Teams client. OST's open_chat_0/1 are the 1:1 and the
group chat (the order of --perf-chats).

Runs taken on a loaded machine (a numeric "load" over --max-load, or a load
note saying "forced", or Windows CPU over 15%) are used only where a client
has no clean run of that metric; such cells are marked †.
"""
import argparse
import json
import math
import re
import statistics
from collections import defaultdict

ORDER = [
    "startup_cold_chatlist", "startup_cold_interactive", "startup_warm_chatlist", "startup_warm_interactive",
    "chatlist_scroll_p50", "chatlist_scroll_p90", "chatlist_scroll_jank",
    "open_chat_1to1", "open_chat_group", "scrollback_200",
    "send_delivered", "receive_latency",
    "switch_teams", "open_channel", "open_thread", "search_people", "search_messages",
    "calendar_week", "join_meeting", "call_connect",
    "onedrive_root", "onedrive_folder300",
    "idle_ram_mb", "idle_cpu_pct", "ram_20chats_mb", "call_cpu_pct", "install_mb", "download_mb",
]
RENAME = {"open_chat_0": "open_chat_1to1", "open_chat_1": "open_chat_group"}
CLIENTS = ["ost", "teams-desktop", "teams-web"]


def p90(xs):
    s = sorted(xs)
    return s[max(0, math.ceil(0.9 * len(s)) - 1)]


def fmt(v, unit):
    if v is None:
        return "–"
    if unit == "ms":
        return f"{v / 1000:.2f} s" if v >= 1000 else f"{v:.0f} ms"
    if unit == "mb":
        return f"{v:.0f} MB"
    return f"{v:.1f}%"


def unit_of(metric):
    if metric.endswith("_mb"):
        return "mb"
    if metric.endswith("_pct") or metric.endswith("_jank"):
        return "pct"
    return "ms"


def is_loaded(load, max_load):
    if isinstance(load, (int, float)):
        return load > max_load
    if isinstance(load, str):
        if "forced" in load:
            return True
        cpu = re.search(r"cpu_pct=([0-9.]+)", load)
        la = re.search(r"load1?=([0-9.]+)", load)
        return (bool(cpu) and float(cpu.group(1)) > 15) or (bool(la) and float(la.group(1)) > max_load)
    return False


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="+")
    ap.add_argument("--max-load", type=float, default=1.5)
    ap.add_argument("--client-label", action="append", default=[],
                    help="client=label for the table header, e.g. ost=OST (linuxlt)")
    args = ap.parse_args()
    data = defaultdict(list)
    loaded = defaultdict(list)
    for path in args.files:
        with open(path) as f:
            for line in f:
                line = line.strip()
                if not line:
                    continue
                r = json.loads(line)
                # An idle run during which the account did something
                # (ost_bench's "valid": false) doesn't count.
                if r.get("valid") is False:
                    continue
                m = RENAME.get(r["metric"], r["metric"])
                v = r.get("ms", r.get("mb", r.get("pct")))
                if isinstance(v, (int, float)):
                    (loaded if is_loaded(r.get("load"), args.max_load) else data)[(r["client"], m)].append(float(v))
    marked = set()
    for k, xs in loaded.items():
        if k not in data:
            data[k] = xs
            marked.add(k)
    labels = {"ost": "OST", "teams-desktop": "Teams desktop", "teams-web": "Teams web"}
    for cl in args.client_label:
        k, v = cl.split("=", 1)
        labels[k] = v
    metrics = [m for m in ORDER if any((c, m) in data for c in CLIENTS)]
    metrics += sorted({m for (_, m) in data} - set(metrics))
    print("| Metric | " + " | ".join(labels[c] + " median (p90)" for c in CLIENTS) + " | Winner | OST gap |")
    print("|---|" + "---|" * (len(CLIENTS) + 2))
    for m in metrics:
        u = unit_of(m)
        meds = {}
        cells = []
        for c in CLIENTS:
            xs = data.get((c, m), [])
            if xs:
                meds[c] = statistics.median(xs)
                cells.append(f"{fmt(meds[c], u)} ({fmt(p90(xs), u)}) n={len(xs)}" + (" †" if (c, m) in marked else ""))
            else:
                cells.append("–")
        winner, gap = "–", "–"
        if len(meds) > 1:
            best = min(meds, key=meds.get)
            winner = labels[best]
            teams = [meds[c] for c in ("teams-desktop", "teams-web") if c in meds]
            if "ost" in meds and teams:
                t = min(teams)
                if t > 0:
                    d = meds["ost"] - t
                    pct = 100 * d / t
                    gap = f"{'+' if d > 0 else '−'}{fmt(abs(d), u)} ({'+' if d > 0 else '−'}{abs(pct):.0f}%)"
        print(f"| `{m}` | " + " | ".join(cells) + f" | {winner} | {gap} |")


if __name__ == "__main__":
    main()
