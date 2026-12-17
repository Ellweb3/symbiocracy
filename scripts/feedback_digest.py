#!/usr/bin/env python3
"""Digest of critique and ideas sent from the site and The Valley (see FEEDBACK.md).

Usage:
    VALLEY_EXPORT_TOKEN=... python3 scripts/feedback_digest.py            # fetch everything
    VALLEY_EXPORT_TOKEN=... python3 scripts/feedback_digest.py --day 2026-12-17
    python3 scripts/feedback_digest.py --file feedback.jsonl              # or a saved export
    python3 scripts/feedback_digest.py --save data/feedback-YYYY-MM-DD.jsonl

Prints Markdown grouped by where the message was sent from (game chapter or site section) and kind.
Contacts are printed only with --contacts, so the digest can be shared without them.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
import urllib.request
from collections import defaultdict

SITE = "https://simbiokratiya.netlify.app"
CHAPTERS = {1: "Quotas", 2: "Seaside lottery", 3: "Sortition Chamber", 4: "Mandate", 5: "Hidden loyalty", 6: "Residence"}
KINDS = ["loophole", "critique", "idea", "unclear"]


def fetch(day: str | None) -> str:
    token = os.environ.get("VALLEY_EXPORT_TOKEN")
    if not token:
        sys.exit("set VALLEY_EXPORT_TOKEN or pass --file")
    url = f"{SITE}/api/export?store=feedback" + (f"&day={day}" if day else "")
    req = urllib.request.Request(url, headers={"Authorization": f"Bearer {token}"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read().decode("utf-8")


def where(m: dict) -> str:
    ch = m.get("chapter")
    if ch:
        return f"Game · chapter {ch} {CHAPTERS.get(ch, '')}".strip()
    return f"Site · section {m['section']}" if m.get("section") else "Site · general"


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--file")
    ap.add_argument("--day")
    ap.add_argument("--save")
    ap.add_argument("--contacts", action="store_true")
    a = ap.parse_args()
    raw = open(a.file, encoding="utf-8").read() if a.file else fetch(a.day)
    if a.save:
        os.makedirs(os.path.dirname(a.save) or ".", exist_ok=True)
        open(a.save, "w", encoding="utf-8").write(raw)
    items = [m for m in (json.loads(line) for line in raw.splitlines() if line.strip()) if m.get("text")]
    print(f"# Feedback digest — {len(items)} messages\n")
    by_kind = defaultdict(int)
    for m in items:
        by_kind[m.get("kind")] += 1
    print(" · ".join(f"{k}: {by_kind[k]}" for k in KINDS), "\n")
    groups: dict[str, list[dict]] = defaultdict(list)
    for m in items:
        groups[where(m)].append(m)
    for g in sorted(groups):
        print(f"## {g} ({len(groups[g])})\n")
        for m in sorted(groups[g], key=lambda m: (KINDS.index(m.get("kind", "idea")) if m.get("kind") in KINDS else 9, m.get("at", ""))):
            step = f", step {m['step']}" if m.get("step") else ""
            pub = "" if m.get("public") else " · not for quoting"
            contact = f" · contact: {m['contact']}" if a.contacts and m.get("contact") else ""
            text = m.get("text", "").replace("\n", "\n  > ")
            print(f"- **{m.get('kind')}** · {m.get('at', '')[:10]} · {m.get('lang')}{step}{pub}{contact}\n  > {text}\n")


if __name__ == "__main__":
    main()
