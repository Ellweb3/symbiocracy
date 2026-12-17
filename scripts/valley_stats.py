#!/usr/bin/env python3
"""Summarise anonymous gameplay logs of The Valley (see docs/telemetry.md).

Usage:
    VALLEY_EXPORT_TOKEN=... python3 scripts/valley_stats.py            # fetch from the site
    python3 scripts/valley_stats.py --file events.jsonl                # or a saved export
    python3 scripts/valley_stats.py --save data/valley-YYYY-MM-DD.jsonl

Prints a Markdown report: reach per chapter, and the behaviours the model needs to calibrate.
"""

from __future__ import annotations

import argparse
import json
import os
import statistics as st
import sys
import urllib.request
from collections import Counter, defaultdict

SITE = "https://simbiokratiya.netlify.app"


def fetch(day: str | None) -> str:
    token = os.environ.get("VALLEY_EXPORT_TOKEN")
    if not token:
        sys.exit("set VALLEY_EXPORT_TOKEN or pass --file")
    url = f"{SITE}/api/export" + (f"?day={day}" if day else "")
    req = urllib.request.Request(url, headers={"Authorization": f"Bearer {token}"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read().decode("utf-8")


def pct(a: int, b: int) -> str:
    return f"{100 * a / b:.0f}%" if b else "—"


def med(xs: list[float]) -> str:
    return f"{st.median(xs):.2f}" if xs else "—"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--file")
    ap.add_argument("--day")
    ap.add_argument("--save")
    a = ap.parse_args()
    raw = open(a.file, encoding="utf-8").read() if a.file else fetch(a.day)
    if a.save:
        os.makedirs(os.path.dirname(a.save) or ".", exist_ok=True)
        open(a.save, "w", encoding="utf-8").write(raw)
    events = [json.loads(line) for line in raw.splitlines() if line.strip()]
    by_sid: dict[str, list[dict]] = defaultdict(list)
    for ev in events:
        by_sid[ev["sid"]].append(ev)
    for evs in by_sid.values():
        evs.sort(key=lambda e: e.get("t", 0))

    n = len(by_sid)
    print(f"# The Valley — gameplay summary\n\nSessions: **{n}**, events: **{len(events)}**\n")

    # Reach: furthest step per chapter
    print("## Reach\n\n| Chapter | Opened | Reached last step | Median steps seen |\n|---|---|---|---|")
    last = {1: 7, 2: 7, 3: 7, 4: 7, 5: 7, 6: 7}
    for ch in (1, 2, 3, 4, 5, 6):
        steps = [max((e["step"] for e in evs if e["e"] == "step" and e["ch"] == ch), default=0) for evs in by_sid.values()]
        opened = sum(1 for evs in by_sid.values() if any(e.get("ch") == ch and e["e"] != "session_start" for e in evs))
        done = sum(1 for s in steps if s >= last[ch])
        seen = [s for s in steps if s > 0]
        print(f"| {ch} | {opened} ({pct(opened, n)}) | {done} ({pct(done, opened)}) | {med(seen)} |")

    # Chapter 1 — quotas
    ch1 = [e for e in events if e.get("ch") == 1]
    spends = [e for e in ch1 if e["e"] == "spend"]
    transfer_sids = {e["sid"] for e in ch1 if e["e"] == "transfer_attempt"}
    ch1_sids = {e["sid"] for e in ch1 if e["e"] in ("advance", "spend")}
    print("\n## Chapter 1 — quotas that burn\n")
    print(f"- Tried to transfer a share: **{len(transfer_sids)}** of {len(ch1_sids)} active players ({pct(len(transfer_sids), len(ch1_sids))})")
    kinds = Counter(e["kind"] for e in spends if e.get("ok"))
    print(f"- Spending choices: {dict(kinds.most_common())}")
    print(f"- Failed spends (not enough quota): {sum(1 for e in spends if not e.get('ok'))}")
    print(f"- Median balance before spending (share of cap): {med([e['balance'] for e in spends if e.get('ok')])}")
    hoarders = 0
    for evs in by_sid.values():
        adv = [e for e in evs if e.get("ch") == 1 and e["e"] == "advance"]
        if len(adv) >= 14 and not any(e.get("ch") == 1 and e["e"] == "spend" for e in evs):
            hoarders += 1
    print(f"- Played 14+ months without spending (hoarding test): {hoarders}")

    # Chapter 2 — seaside lottery
    ch2 = [e for e in events if e.get("ch") == 2]
    print("\n## Chapter 2 — the seaside lottery\n")
    apply_m = [e["month"] for e in ch2 if e["e"] == "apply"]
    print(f"- Applied: {len(apply_m)} times, median month of applying: {med(apply_m)}")
    buys = {e["sid"] for e in ch2 if e["e"] == "buy_attempt"}
    act2 = {e["sid"] for e in ch2 if e["e"] in ("advance", "apply")}
    print(f"- Tried to buy a house: **{len(buys)}** of {len(act2)} ({pct(len(buys), len(act2))})")
    resets = [e for e in ch2 if e["e"] == "reset"]
    for w in (True, False):
        rec = [e["longest_ever"] for e in resets if e.get("weighted") == w and e.get("month", 0) >= 120]
        print(f"- Record wait at reset after 10+ years, {'weighted' if w else 'plain'} lottery: median {med(rec)} months (n={len(rec)})")
    wins = [e["wait"] for e in ch2 if e["e"] == "win"]
    print(f"- Player wins: {len(wins)}, median wait {med(wins)} months")

    # Chapter 3 — sortition
    ch3 = [e for e in events if e.get("ch") == 3]
    print("\n## Chapter 3 — the sortition chamber\n")
    shares = Counter(e["share"] for e in ch3 if e["e"] == "share")
    print(f"- Faction shares explored: {dict(sorted(shares.items()))}")
    bribes = {e["sid"] for e in ch3 if e["e"] == "bribe_attempt"}
    act3 = {e["sid"] for e in ch3 if e["e"] in ("draw", "draw_1000")}
    print(f"- Tried to bribe the chamber: **{len(bribes)}** of {len(act3)} ({pct(len(bribes), len(act3))})")
    print(f"- Switched to the two-thirds threshold: {len({e['sid'] for e in ch3 if e['e'] == 'threshold' and e.get('two_thirds')})} players")

    # Chapter 4 — mandate sunset
    ch4 = [e for e in events if e.get("ch") == 4]
    print("\n## Chapter 4 — the Navigator's mandate\n")
    ren = [e for e in ch4 if e["e"] == "renew" and e.get("ok")]
    print(f"- Renewals: {len(ren)}, terms granted: {dict(Counter(e['term'] for e in ren))}")
    with_flags = [e for e in ren if e.get("flags", 0) > 0]
    dec = [e for e in ch4 if e["e"] == "decline"]
    dec_flags = [e for e in dec if e.get("flags", 0) > 0]
    print(f"- Renewed despite warning signals: **{len(with_flags)}** of {len(ren)} ({pct(len(with_flags), len(ren))}) — rubber-stamping")
    print(f"- Declined: {len(dec)}, of them with warning signals: {len(dec_flags)}")
    drift_ren = [e for e in ren if e.get("drift")]
    print(f"- Renewed a Navigator that had (secretly) drifted: {len(drift_ren)} of {len(ren)}")
    lapses = [e for e in ch4 if e["e"] == "lapse"]
    print(f"- Lapses: {len(lapses)}, drift revealed: {sum(e.get('harm_months', 0) for e in lapses)} months in total")
    print(f"- Tried a 10-year mandate: {len({e['sid'] for e in ch4 if e['e'] == 'long_term_attempt'})} players")

    # Chapter 5 — hidden loyalty
    ch5 = [e for e in events if e.get("ch") == 5]
    print("\n## Chapter 5 — hidden loyalty\n")
    acc = [e for e in ch5 if e["e"] == "accuse"]
    right = [e for e in acc if e.get("right")]
    print(f"- Accusations: {len(acc)}, right: **{len(right)}** ({pct(len(right), len(acc))})")
    print(f"- Month of a right accusation (median): {med([e['month'] for e in right])}")
    print(f"- Accused the top-divergence Navigator: {pct(sum(1 for e in acc if e.get('rank') == 1), len(acc))}")
    print(f"- Accused without any audit: {pct(sum(1 for e in acc if e.get('audit') == -1), len(acc))}")
    print(f"- Switched to one hand: {len({e['sid'] for e in ch5 if e['e'] == 'hands' and not e.get('many')})} players")

    # Chapter 6 — the Residence
    ch6 = [e for e in events if e.get("ch") == 6]
    print("\n## Chapter 6 — the Residence\n")
    acts = Counter(e["kind"] for e in ch6 if e["e"] == "act" and e.get("ok"))
    print(f"- Evenings spent on: {dict(acts.most_common())}")
    print(f"- Sent through the airlock: {sum(1 for e in ch6 if e['e'] == 'airlock')}, diary entries: {sum(1 for e in ch6 if e['e'] == 'diary')}, guests invited: {sum(1 for e in ch6 if e['e'] == 'invite')}")
    print(f"- Forked: {len({e['sid'] for e in ch6 if e['e'] == 'fork' and e.get('copies', 1) > 1})} players; reached for levers: {len({e['sid'] for e in ch6 if e['e'] == 'lever_attempt'})}")
    print(f"- Reached trust rung 2: {len({e['sid'] for e in ch6 if e['e'] == 'advance' and e.get('rung') == 2})} players")

    print("\n## Loophole attempts (all chapters)\n")
    tries = Counter(e["e"] for e in events if e["e"] in ("transfer_attempt", "buy_attempt", "bribe_attempt", "long_term_attempt", "lever_attempt"))
    print(f"{dict(tries)} — each kind is a candidate failure scenario for `scenarios/`.")


if __name__ == "__main__":
    main()
