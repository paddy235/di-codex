# -*- coding: utf-8 -*-
"""Diagnose one slice of the legendary gear table (class x slot).

Prints the DB rows next to the asset files so a mismatch between `icon_file`
and the extracted PNG names is obvious.
"""
import os
import sqlite3
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DB = os.path.join(ROOT, "dist", "data", "codex.db")
ICONS = os.path.join(ROOT, "assets", "legendgear")


def main():
    cls = sys.argv[1] if len(sys.argv) > 1 else "barbarian"
    slot = sys.argv[2] if len(sys.argv) > 2 else "head"
    c = sqlite3.connect(DB)
    rows = c.execute(
        "SELECT id,name,icon_file FROM entry "
        "WHERE category='legend' AND slot=? AND classes LIKE ? LIMIT 12",
        (slot, "%" + cls + "%"),
    ).fetchall()
    print("rows:", len(rows))
    files = set(os.listdir(ICONS))
    for i, n, f in rows:
        print("  id=%-9s %-10s %-40s %s" % (i, n, f or "(empty)",
                                            "on_disk" if f in files else "MISSING"))
    want = "%s_%s_" % (cls, slot)
    print("\nasset files starting with %r:" % want)
    cand = sorted(x for x in files if x.startswith(want))[:8]
    for x in cand:
        print("   ", x)
    return 0


if __name__ == "__main__":
    sys.exit(main())
