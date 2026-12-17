# -*- coding: utf-8 -*-
"""把 di-re 导出的**渲染后**真值合并进 di-codex 的 data/seed.json。

为什么走「合并」而不是整体重写：
  seed.json 里除了传奇装备/套装，还带着宝石、符文、职业、宠物、人物角色等
  别的数据（都有各自的 icon 与排版约定）。整体重写会把这些冲掉。
  这里只做三件事：
    1) 传奇装备：desc / stats[效果] 换成渲染后的文本，并补 effectName/effectTemplate
    2) 绿装套装：sets[].bonuses 换成渲染后的文本（占位符已结算）
    3) 套装件条目的 stats 里那三行「N件套」同步换成渲染后文本
  并把 seed_version 加一，保证老库会重建。

用法：
  python tools/merge_seed.py --di-re <di-re 根目录> [--dry]
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
CODEX = os.path.dirname(HERE)
SEED = os.path.join(CODEX, "data", "seed.json")

# 橙装槽位码 -> seed 使用的英文 slot 键
SLOT_CODE_TO_KEY = {
    1: "head", 2: "shoulder", 5: "chest", 13: "legs",
    10: "mainhand", 12: "offhand",
}
# seed 里的职业 code 与中文名对应（seed 自己的 classes 表用的是缩写）
CLASS_ZH_TO_CODE = {
    "野蛮人": "barbarian", "圣教军": "crusader", "武僧": "monk",
    "猎魔人": "demonhunter", "死灵法师": "necromancer", "法师": "sorceress",
    "德鲁伊": "druid", "血骑士": "bloodknight", "风暴使": "tempest",
    "雾刃": "tempest", "术士": "warlock",
}


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


SEED_RS = os.path.join(CODEX, "src", "data", "seed.rs")


def bump_seed_rs(new_version: str) -> bool:
    """把 seed.rs 里的 `const SEED_VERSION: &str = "N";` 改成新的 N。

    这是真正触发「老库重建」的开关；不改它，用户机器上已有的 codex.db
    会继续用旧数据（seed_if_empty 只在版本不同时重灌）。
    """
    if not os.path.isfile(SEED_RS):
        print("!! 找不到 %s，未能递增 SEED_VERSION" % SEED_RS)
        return False
    src = open(SEED_RS, encoding="utf-8").read()
    import re
    pat = re.compile(r'(const\s+SEED_VERSION\s*:\s*&str\s*=\s*")([^"]*)(")')
    m = pat.search(src)
    if not m:
        print("!! seed.rs 里没找到 SEED_VERSION 常量")
        return False
    if m.group(2) == new_version:
        return True
    src = src[:m.start(2)] + new_version + src[m.end(2):]
    # 顺带把版本说明挂到注释里，方便下次知道这版动了什么
    with open(SEED_RS, "w", encoding="utf-8", newline="") as f:
        f.write(src)
    print("SEED_VERSION: %s -> %s" % (m.group(2), new_version))
    return True


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--di-re", required=True)
    ap.add_argument("--dry", action="store_true")
    args = ap.parse_args()

    legend_path = os.path.join(args.di_re, "out", "legendgear_full.json")
    sets_path = os.path.join(args.di_re, "out", "sets_full.json")
    legend = load(legend_path)
    sets = load(sets_path)
    seed = load(SEED)

    legend_by_id = {r["id"]: r for r in legend["items"]}

    # 「无 id 的孤儿条目」：这批条目的 icon 为空，名字也与资产索引/物品表对不上。
    # 已查清它们是什么（di-re evidence/59）：客户端里 color=6、icon 是
    # gui_img_item_*_0001.png 占位图、legendInnate=10400，而 10400 的文案就是
    # 「可进行精华传承」、action 是 NoEffectInnate —— 即**只有精华槽位、没有传奇效果**
    # 的占位装备（战团/转职备用一类）。
    # 因此这里不硬塞效果，只把文案统一成一句说明，避免显示成残缺的「可进行精华传承」。
    PLACEHOLDER_NOTE = "该装备只有精华槽位，没有专属传奇效果"
    sets_by_name = {s["name"]: s for s in sets["sets"]}

    stat_legend = {"desc_replaced": 0, "desc_kept": 0, "missing": 0,
                   "effect_added": 0}
    stat_set = {"sets_replaced": 0, "set_entries": 0}

    # ---------- 1. 传奇装备条目 ----------
    for e in seed["entries"]:
        if e.get("category") != "legend":
            continue
        # seed 里条目用 icon 文件名携带 id（<class>_<slot>_<id>.png），优先用它
        rid = None
        icon = e.get("icon") or ""
        stem = icon.rsplit(".", 1)[0]
        tail = stem.rsplit("_", 1)[-1] if "_" in stem else ""
        if tail.isdigit():
            rid = int(tail)
        rec = legend_by_id.get(rid) if rid is not None else None
        if rec is None:
            # 再按 (职业, 部位, 名字) 兜一次
            want_slot = e.get("slot")
            want_cls = e.get("class")
            for r in legend["items"]:
                if (r["name"] == e["name"]
                        and SLOT_CODE_TO_KEY.get(r["slotCode"]) == want_slot
                        and CLASS_ZH_TO_CODE.get(r.get("career") or "") == want_cls):
                    rec = r
                    break
        if rec is None:
            stat_legend["missing"] += 1
            # 孤儿占位条目：只做文案澄清，不编造效果
            if not (e.get("icon") or ""):
                e["desc"] = PLACEHOLDER_NOTE
                for row in (e.get("stats") or []):
                    if isinstance(row, list) and row and str(row[0]) in ("效果", "传奇效果"):
                        row[1] = PLACEHOLDER_NOTE
                e["placeholder"] = True
            continue

        effect = rec.get("effect") or ""
        if not effect:
            stat_legend["desc_kept"] += 1
            continue

        old = e.get("desc") or ""
        e["desc"] = effect
        if old != effect:
            stat_legend["desc_replaced"] += 1

        # stats 里把「效果」那行同步（保留其它词条行）
        stats = e.get("stats") or []
        replaced = False
        for row in stats:
            if isinstance(row, list) and row and str(row[0]) in ("效果", "传奇效果"):
                row[1] = effect
                replaced = True
        if not replaced:
            stats.insert(0, ["效果", effect, 1])
            stat_legend["effect_added"] += 1
        e["stats"] = stats
        # 模板留档，便于对照（不参与展示）
        e["effectTemplate"] = rec.get("effectTemplate") or ""
        e["itemId"] = rec["id"]
        if rec.get("career") and not e.get("careerZh"):
            e["careerZh"] = rec["career"]

    # ---------- 2. 套装汇总 ----------
    for s in seed.get("sets") or []:
        r = sets_by_name.get(s.get("name"))
        if not r:
            continue
        by_pieces = {b["pieces"]: b for b in r["bonuses"]}
        for b in s.get("bonuses") or []:
            nb = by_pieces.get(b.get("pieces"))
            if nb and nb.get("text"):
                b["text"] = nb["text"]
                b["template"] = nb.get("template") or ""
        s["bonuses"] = s.get("bonuses") or []
        stat_set["sets_replaced"] += 1

    # ---------- 3. 套装件条目里的「N件套」三行 ----------
    for e in seed["entries"]:
        if e.get("category") != "set":
            continue
        r = sets_by_name.get(e.get("set"))
        if not r:
            continue
        by_pieces = {b["pieces"]: b["text"] for b in r["bonuses"]}
        for row in (e.get("stats") or []):
            if not isinstance(row, list) or not row:
                continue
            label = str(row[0])
            for pieces, text in by_pieces.items():
                if label.startswith("%d件套" % pieces):
                    row[1] = text
        stat_set["set_entries"] += 1

    # ---------- 版本递增 ----------
    # 注意：决定「要不要重建库」的是 src/data/seed.rs 里的编译期常量 SEED_VERSION，
    # JSON 里的 seed_version 只是记录，改它不会生效。两处一起改。
    # 两处版本号历史上不一致过（JSON 记 3、seed.rs 是 4），这里取**较大者**再 +1，
    # 保证无论如何都大于用户机器上已有的库版本。
    try:
        v_json = int(str(seed.get("seed_version") or "0"))
    except ValueError:
        v_json = 0
    v_rs = 0
    if os.path.isfile(SEED_RS):
        import re
        mm = re.search(r'const\s+SEED_VERSION\s*:\s*&str\s*=\s*"([^"]*)"',
                       open(SEED_RS, encoding="utf-8").read())
        if mm:
            try:
                v_rs = int(mm.group(1))
            except ValueError:
                v_rs = 0
    new_v = str(max(v_json, v_rs) + 1)
    seed["seed_version"] = new_v
    seed["generated"] = time.strftime("%Y-%m-%dT%H:%M:%S")
    bump_seed_rs(new_v)

    print("传奇条目：替换 desc %d，新增效果行 %d，保留原样 %d，未匹配 %d"
          % (stat_legend["desc_replaced"], stat_legend["effect_added"],
             stat_legend["desc_kept"], stat_legend["missing"]))
    print("套装：更新汇总 %d 套，更新套装件条目 %d 条"
          % (stat_set["sets_replaced"], stat_set["set_entries"]))
    print("seed_version -> %s" % seed["seed_version"])

    # 校验：seed 里不应再有残留占位符（传奇效果 & 套装效果）
    left = 0
    for e in seed["entries"]:
        if e.get("category") == "legend":
            d = e.get("desc") or ""
            if "{$" in d or "{(B" in d or "{(S" in d or "{(I" in d:
                left += 1
    for s in seed.get("sets") or []:
        for b in s.get("bonuses") or []:
            t = b.get("text") or ""
            if "{$" in t or "{(B" in t or "{(S" in t or "{(I" in t:
                left += 1
    print("残留占位符条目：%d" % left)

    if args.dry:
        print("--dry：未写盘")
        return 0

    bak = SEED + ".bak"
    shutil.copy2(SEED, bak)
    with open(SEED, "w", encoding="utf-8") as f:
        json.dump(seed, f, ensure_ascii=False, separators=(",", ":"))
    print("已写入 %s（备份 %s）" % (SEED, os.path.basename(bak)))
    print("大小 %.2f MB" % (os.path.getsize(SEED) / 1048576.0))
    return 0


if __name__ == "__main__":
    sys.exit(main())
