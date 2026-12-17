# -*- coding: utf-8 -*-
"""Report icon binding health for the di-codex database.

Every entry whose `icon_file` is empty, or whose file cannot be found in any of
the asset directories the UI searches, renders as a placeholder. That is silent
at runtime, so this script makes it explicit.
"""
import os
import sqlite3
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DB = os.path.join(ROOT, "dist", "data", "codex.db")
DIRS = ["assets", "assets/icons", "assets/legendgear", "assets/gems2",
        "assets/setgear", "assets/classface", "assets/runes"]


def search_dirs(extra):
    root = os.path.dirname(ROOT)
    out = [os.path.join(ROOT, d) for d in DIRS]
    out += [os.path.join(root, "dist", d) for d in DIRS]
    out += extra
    return [d for d in out if os.path.isdir(d)]


def main():
    c = sqlite3.connect(DB)
    dirs = search_dirs([])
    print("search dirs:")
    for d in dirs:
        print("   ", d, len(os.listdir(d)))
    names = set()
    for d in dirs:
        names.update(os.listdir(d))

    for cat in ("set", "legend", "gem", "rune", "class", "pet", "char"):
        total = c.execute("SELECT COUNT(*) FROM entry WHERE category=?", (cat,)).fetchone()[0]
        rows = c.execute("SELECT icon_file FROM entry WHERE category=?", (cat,)).fetchall()
        empty = sum(1 for (f,) in rows if not f)
        missing = sum(1 for (f,) in rows if f and f not in names)
        ok = total - empty - missing
        print("%-8s total=%-5d icon_ok=%-5d empty=%-5d not_on_disk=%d" %
              (cat, total, ok, empty, missing))
        if cat == "legend" and missing:
            ex = [f for (f,) in rows if f and f not in names][:5]
            print("         e.g.", ex)
    return 0


if __name__ == "__main__":
    sys.exit(main())
