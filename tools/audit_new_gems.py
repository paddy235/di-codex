# -*- coding: utf-8 -*-
"""Contact-sheet the 16 newly added gem icons so bad crops are visible at once.

Usage:
    python tools/audit_new_gems.py            # write docs/_audit-gem-new.png
"""
import io
import json
import os

from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GEMS = os.path.join(ROOT, "assets", "gems2")
OUT = os.path.join(ROOT, "docs", "_audit-gem-new.png")

NEW = [107, 126, 127, 143, 150, 152, 160, 161, 162, 177, 193, 197, 205, 209, 213, 214]
CELL = 132
COLS = 4


def main():
    seed = json.load(io.open(os.path.join(ROOT, "data", "seed.json"), encoding="utf-8"))
    by_gid = {e["gemId"]: e for e in seed["entries"] if e["category"] == "gem"}

    rows = (len(NEW) + COLS - 1) // COLS
    sheet = Image.new("RGB", (CELL * COLS, CELL * rows), (16, 13, 10))
    d = ImageDraw.Draw(sheet)
    for i, gid in enumerate(NEW):
        e = by_gid.get(gid) or {}
        p = os.path.join(GEMS, e.get("icon") or "")
        cx, cy = (i % COLS) * CELL, (i // COLS) * CELL
        if e.get("icon") and os.path.exists(p):
            im = Image.open(p).convert("RGBA")
            w, h = im.size
            # 原样贴（不缩放），超出的裁掉 —— 目的是看真实内容而不是看构图
            canvas = Image.new("RGBA", (CELL - 8, CELL - 24), (30, 26, 20, 255))
            canvas.alpha_composite(im.resize((min(w, CELL - 8), min(h, CELL - 24))) if
                                  (w, h) != (CELL - 8, CELL - 24) else im,
                                  (0, 0))
            sheet.paste(canvas.convert("RGB"), (cx + 4, cy + 4))
        d.text((cx + 6, cy + CELL - 16), "%d %s %dx%d" % (
            gid, (e.get("name") or "?")[:5],
            *((Image.open(p).size) if os.path.exists(p) else (0, 0))), fill=(220, 200, 160))
    sheet.save(OUT)
    print("saved", OUT, sheet.size)
    for gid in NEW:
        e = by_gid.get(gid) or {}
        p = os.path.join(GEMS, e.get("icon") or "")
        sz = Image.open(p).size if os.path.exists(p) else None
        print("  %-4d %-8s %-28s %s" % (gid, e.get("name"), e.get("icon"), sz))


if __name__ == "__main__":
    main()
