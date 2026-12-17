# -*- coding: utf-8 -*-
"""校验 codex.db 内容（避免在 PowerShell 里写 SQL 时的引号/通配符坑）。"""
import os
import re
import sqlite3
import sys

db = sys.argv[1] if len(sys.argv) > 1 else r"D:\work\rust\di-codex-verify\data\codex.db"
c = sqlite3.connect(db)


def one(sql, params=()):
    row = c.execute(sql, params).fetchone()
    return row[0] if row else None


print("db:", db)
print("seed_version:", one('select value from meta where key=?', ('seed_version',)))
print("entries:", one('select count(*) from entry'))
print("stats:", one('select count(*) from entry_stat'))
print("set_bonus rows:", one('select count(*) from set_bonus'))
for cat in ("set", "legend", "gem", "rune", "pet", "class", "char"):
    print("  %-7s %d" % (cat, one('select count(*) from entry where category=?', (cat,))))

# 占位符残留检查：'{$1}' '{(B' '{(S' '{(I' 这几种
PH = re.compile(r"\{\$|\{\([BSI]\d")
bad_legend = []
for eid, name, desc in c.execute(
        "select id, name, description from entry where category='legend'"):
    if desc and PH.search(desc):
        bad_legend.append((eid, name, desc[:60]))
bad_bonus = []
for sname, pieces, text in c.execute("select set_name, pieces, text from set_bonus"):
    if text and PH.search(text):
        bad_bonus.append((sname, pieces, text[:60]))

print("\n传奇效果仍含占位符:", len(bad_legend))
for x in bad_legend[:5]:
    print("   ", x)
print("套装效果仍含占位符:", len(bad_bonus))
for x in bad_bonus[:5]:
    print("   ", x)

# 抽三件真实橙装看文案
print("\n抽样（橙装）：")
for r in c.execute("select name, subtitle, description from entry where category='legend' "
                   "and description <> '' limit 5"):
    print("  %-14s %-12s %s" % (r[0], r[1], (r[2] or "")[:64]))

print("\n套装 2/4/6（苦行者的遗泽）：")
for r in c.execute("select pieces, text from set_bonus where set_name='苦行者的遗泽' "
                   "order by pieces"):
    print("  %d件 %s" % (r[0], r[1]))

print("\n套装 2/4/6（狡猾的江湖游商，三档共用 innateId）：")
for r in c.execute("select pieces, text from set_bonus where set_name='狡猾的江湖游商' "
                   "order by pieces"):
    print("  %d件 %s" % (r[0], r[1]))
