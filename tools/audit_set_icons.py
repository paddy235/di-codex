# -*- coding: utf-8 -*-
"""Contact-sheet every set icon, grouped per set, to catch bad crops.

Usage:
    python tools/audit_set_icons.py vip        # 只看含该关键词的套装
    python tools/audit_set_icons.py            # 全部 18 套
"""
import io
import json
import os
import sys

from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SETG = os.path.join(ROOT, "assets", "setgear")
OUT = os.path.join(ROOT, "docs", "_audit-set-icons.png")
IDX = os.path.join(SETG, "index.json")

CELL = 96


def main():
    kw = sys.argv[1] if len(sys.argv) > 1 else ""
    idx = json.load(io.open(IDX, encoding="utf-8"))["sets"]
    sets = [s for s in idx if kw in s["name"]]
    if not sets:
        print("no set matched", kw)
        return 1

    width = CELL * 8 + 8
    height = (CELL + 18) * len(sets) + 8
    sheet = Image.new("RGB", (width, height), (16, 13, 10))
    d = ImageDraw.Draw(sheet)
    for r, s in enumerate(sets):
        y = 8 + r * (CELL + 18)
        d.text((6, y), "%s (%d/8)" % (s["name"], s.get("iconCount", 0)),
               fill=(230, 210, 170))
        for c, p in enumerate(s["pieces"]):
            x = c * CELL + 4
            yy = y + 16
            box = Image.new("RGB", (CELL - 8, CELL - 8), (34, 28, 22))
            f = p.get("file")
            if f and os.path.exists(os.path.join(SETG, f)):
                im = Image.open(os.path.join(SETG, f)).convert("RGBA")
                im.thumbnail((CELL - 10, CELL - 10))
                box.paste(im, ((CELL - 8 - im.width) // 2, (CELL - 8 - im.height) // 2),
                          im)
            else:
                d.text((x + 6, yy + 30), "NO\nICON", fill=(200, 80, 80))
            sheet.paste(box, (x, yy))
            d.text((x + 2, yy + CELL - 14), p["slot"], fill=(170, 150, 120))
    sheet.save(OUT)
    print("saved", OUT, sheet.size)
    for s in sets:
        miss = [p["slot"] for p in s["pieces"] if not p.get("file")]
        print("  %-14s ok=%d miss=%s" % (s["name"], s.get("iconCount", 0), miss))
    return 0


if __name__ == "__main__":
    sys.exit(main())
