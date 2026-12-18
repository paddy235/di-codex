# -*- coding: utf-8 -*-
"""Verify the di-codex database after a seed rebuild.

Checks that the post-patch seed actually landed: per-category counts, the new
`slot` / `classes` columns, the class x slot matrix, gem star tiers and the
18th green set. Prints a compact report and exits non-zero on a failed
invariant, so it can be used as a smoke test after every rebuild.
"""
import os
import sqlite3
import sys

DB = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                  "..", "dist", "data", "codex.db")

FAIL = []


def check(label, ok, detail=""):
    print("%-46s %s %s" % (label, "OK  " if ok else "FAIL", detail))
    if not ok:
        FAIL.append(label)


def main():
    c = sqlite3.connect(DB)
    q = lambda s, p=(): c.execute(s, p).fetchall()

    cats = dict(q("SELECT category, COUNT(*) FROM entry GROUP BY category"))
    print("categories:", cats)
    check("传奇装备 >= 1900", cats.get("legend", 0) >= 1900, cats.get("legend"))
    check("传奇宝石 == 99", cats.get("gem", 0) == 99, cats.get("gem"))
    check("绿装套装 == 144 (18x8)", cats.get("set", 0) == 144, cats.get("set"))

    # 现在 seed_version 存的是磁盘上 seed.json 的 SHA-256 前 12 位（内容指纹），
    # 不再是编译期常量；只要求它是一个非空指纹即可。
    ver = q("SELECT value FROM meta WHERE key='seed_version'")
    v = ver[0][0] if ver else ""
    check("seed_version 为内容指纹", len(v) == 12 and v.isalnum(), v)

    cols = [r[1] for r in q("PRAGMA table_info(entry)")]
    check("新增列 slot/classes", "slot" in cols and "classes" in cols)

    slots = dict(q("SELECT slot, COUNT(*) FROM entry WHERE category='legend' "
                   "GROUP BY slot"))
    print("legend by slot:", slots)
    check("传奇部位仅 6 个",
          set(slots) == {"head", "shoulder", "chest", "legs", "mainhand", "offhand"},
          sorted(slots))
    check("传奇部位合计 = 传奇总数", sum(slots.values()) == cats.get("legend", -1))

    classes = q("SELECT classes FROM entry WHERE category='legend'")
    seen = set()
    for (cls,) in classes:
        for x in (cls or "").split(","):
            if x:
                seen.add(x)
    check("传奇职业覆盖 10 个", len(seen) == 10, sorted(seen))

    matrix = q("SELECT slot, classes, COUNT(*) FROM entry WHERE category='legend' "
               "GROUP BY slot, classes")
    combos = {(s, cl) for s, cl, _ in matrix if cl}
    check("职业×部位组合 >= 55", len(combos) >= 55, len(combos))

    stars = dict(q("SELECT stars, COUNT(*) FROM entry WHERE category='gem' GROUP BY stars"))
    print("gems by star:", stars)
    check("五星宝石 >= 30", stars.get(5, 0) >= 30, stars.get(5))
    check("一/二星宝石存在", stars.get(1, 0) > 0 and stars.get(2, 0) > 0)

    with_effect = q("SELECT COUNT(*) FROM entry WHERE category='legend' "
                    "AND description <> ''")[0][0]
    check("传奇效果文本覆盖 > 90%",
          with_effect > cats.get("legend", 1) * 0.9,
          "%d/%d" % (with_effect, cats.get("legend", 0)))

    gem_desc = q("SELECT COUNT(*) FROM entry WHERE category='gem' AND description <> ''")[0][0]
    check("宝石效果文本 == 99", gem_desc == 99, gem_desc)

    sets = q("SELECT DISTINCT set_name FROM entry WHERE category='set' ORDER BY set_name")
    names = [s[0] for s in sets]
    check("套装 18 套", len(names) == 18, len(names))
    check("新套装「虚荣之获」在库", "虚荣之获" in names)

    sb = q("SELECT COUNT(*) FROM set_bonus")
    check("套装效果档 >= 54", sb[0][0] >= 54, sb[0][0])

    stats = q("SELECT COUNT(*) FROM entry_stat")[0][0]
    check("属性行 > 3000", stats > 3000, stats)

    legends = q("SELECT id, name, class_code, slot, classes FROM entry "
                "WHERE category='legend' LIMIT 3")
    print("\nsample legend rows:")
    for r in legends:
        print("   ", r)

    print("\n%s" % ("全部通过" if not FAIL else "失败: %s" % FAIL))
    return 0 if not FAIL else 1


if __name__ == "__main__":
    sys.exit(main())
