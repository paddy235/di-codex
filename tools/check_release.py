# -*- coding: utf-8 -*-
"""Smoke-test a packaged di-codex release (extracted zip dir).

Run after the exe has been launched once:
    python tools/check_release.py %TEMP%/dicx-test
"""
import os
import sqlite3
import sys

d = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.environ["TEMP"], "dicx-test")
db = os.path.join(d, "data", "codex.db")
ok = True


def chk(label, cond, detail=""):
    global ok
    print("%-40s %s %s" % (label, "OK  " if cond else "FAIL", detail))
    if not cond:
        ok = False


c = sqlite3.connect(db)
q = lambda s: c.execute(s).fetchall()

cats = dict(q("SELECT category, COUNT(*) FROM entry GROUP BY category"))
print("categories:", cats)
chk("legend 1928", cats.get("legend") == 1928, cats.get("legend"))
chk("gem 99", cats.get("gem") == 99, cats.get("gem"))
chk("set 144", cats.get("set") == 144, cats.get("set"))
# seed_version 现在是 seed.json 的内容指纹（SHA-256 前 12 位）
_v = q("SELECT value FROM meta WHERE key='seed_version'")[0][0]
chk("seed_version 为内容指纹", len(_v) == 12 and _v.isalnum(), _v)

slots = dict(q("SELECT slot, COUNT(*) FROM entry WHERE category='legend' GROUP BY slot"))
chk("6 legendary slots", len(slots) == 6, sorted(slots))
chk("slot total matches", sum(slots.values()) == 1928, sum(slots.values()))

# every referenced icon must exist in the extracted assets dir
names = set()
for sub in ("icons", "gems2", "legendgear", "setgear", "classface", "runes"):
    p = os.path.join(d, "assets", sub)
    if os.path.isdir(p):
        names.update(os.listdir(p))
for cat in ("gem", "rune", "class"):
    rows = q("SELECT icon_file FROM entry WHERE category='%s'" % cat)
    miss = sum(1 for (f,) in rows if f and f not in names)
    chk("%s icons on disk" % cat, miss == 0, "missing=%d" % miss)
leg = q("SELECT icon_file FROM entry WHERE category='legend'")
broke = sum(1 for (f,) in leg if f and f not in names)
chk("legend icon_file resolvable", broke == 0, "broken=%d" % broke)
cov = sum(1 for (f,) in leg if f) / len(leg)
chk("legend icon coverage > 95%", cov > 0.95, "%.1f%%" % (cov * 100))

print("\n%s" % ("PACKAGE OK" if ok else "PACKAGE FAILED"))
sys.exit(0 if ok else 1)
