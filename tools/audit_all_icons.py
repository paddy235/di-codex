# -*- coding: utf-8 -*-
"""Full icon audit: render every icon-bound entry as a contact sheet per category.

A wrong icon fails silently — the app just shows *something*. This renders the
real files next to their entry names so mismatches (blank panels, fragments,
whole un-cropped sheets) are visible by eye.

Usage:
    python tools/audit_all_icons.py              # gems + sets + legend sample
    python tools/audit_all_icons.py gems
    python tools/audit_all_icons.py sets
    python tools/audit_all_icons.py legend 240   # 240 random legendary rows
"""
import io
import json
import os
import random
import sys

from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DOCS = os.path.join(ROOT, "docs")
DIRS = {
    "legend": os.path.join(ROOT, "assets", "legendgear"),
    "gem": os.path.join(ROOT, "assets", "gems2"),
    "set": os.path.join(ROOT, "assets", "setgear"),
    "rune": os.path.join(ROOT, "assets", "runes"),
    "class": os.path.join(ROOT, "assets", "classface"),
}

CELL = 84
COLS = 12


def load_seed():
    return json.load(io.open(os.path.join(ROOT, "data", "seed.json"), encoding="utf-8"))


def sheet_for(rows, d, out, title):
    if not rows:
        print("no rows for", title)
        return
    n = len(rows)
    lines = (n + COLS - 1) // COLS
    img = Image.new("RGB", (CELL * COLS, CELL * lines + 18), (16, 13, 10))
    dr = ImageDraw.Draw(img)
    dr.text((4, 3), "%s (%d)" % (title, n), fill=(230, 210, 170))
    missing = []
    for i, (name, f) in enumerate(rows):
        cx, cy = (i % COLS) * CELL, 18 + (i // COLS) * CELL
        box = Image.new("RGB", (CELL - 6, CELL - 6), (32, 27, 21))
        p = os.path.join(d, f or "")
        if f and os.path.exists(p):
            im = Image.open(p).convert("RGBA")
            im.thumbnail((CELL - 10, CELL - 10))
            box.paste(im, ((CELL - 6 - im.width) // 2, (CELL - 6 - im.height) // 2), im)
        else:
            missing.append(name)
            dr.text((cx + 4, cy + 26), "MISS", fill=(200, 80, 80))
        img.paste(box, (cx + 3, cy + 3))
    img.save(out)
    print("saved %s  (%d rows, %d missing)" % (out, n, len(missing)))


def main():
    what = sys.argv[1] if len(sys.argv) > 1 else "all"
    limit = int(sys.argv[2]) if len(sys.argv) > 2 else 0
    seed = load_seed()
    by = {}
    for e in seed["entries"]:
        by.setdefault(e["category"], []).append(e)

    if what in ("gems", "all"):
        rows = [(e["name"], e.get("icon")) for e in by.get("gem", [])]
        sheet_for(rows, DIRS["gem"], os.path.join(DOCS, "_audit-all-gems.png"), "宝石")
    if what in ("sets", "all"):
        rows = [(e["name"], e.get("icon")) for e in by.get("set", [])]
        sheet_for(rows, DIRS["set"], os.path.join(DOCS, "_audit-all-sets.png"), "套装")
    if what in ("legend", "all"):
        allrows = [(e["name"], e.get("icon")) for e in by.get("legend", [])]
        if limit and limit < len(allrows):
            random.seed(7)
            rows = random.sample(allrows, limit)
        else:
            rows = allrows
        sheet_for(rows, DIRS["legend"], os.path.join(DOCS, "_audit-all-legend.png"),
                  "传奇装备")
    if what in ("runes", "all"):
        rows = [(e["name"], e.get("icon")) for e in by.get("rune", [])]
        sheet_for(rows, DIRS["rune"], os.path.join(DOCS, "_audit-all-runes.png"), "符文")
    return 0


if __name__ == "__main__":
    sys.exit(main())
