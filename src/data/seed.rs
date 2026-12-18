//! 建表 + 演示数据（后续替换为客户端解包/官方数据抓取）。

use rusqlite::{params, Connection, Result as SqlResult};
use std::path::PathBuf;

/// 数据库放在可执行文件同级 `data/codex.db`，保证绿色版"复制即用"。
pub fn db_path() -> PathBuf {
    let mut p = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    p.pop();
    p.push("data");
    std::fs::create_dir_all(&p).ok();
    p.push("codex.db");
    p
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS category (
  code       TEXT PRIMARY KEY,
  name       TEXT NOT NULL,
  glyph      TEXT,
  sort_order INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS entry (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  category   TEXT NOT NULL,
  name       TEXT NOT NULL,
  subtitle   TEXT,
  glyph      TEXT,
  rarity     TEXT,
  stars      INTEGER NOT NULL DEFAULT 0,
  class_code TEXT DEFAULT 'all',
  set_name   TEXT DEFAULT '',
  set_pieces INTEGER NOT NULL DEFAULT 0,
  description TEXT,
  source     TEXT,
  tags       TEXT DEFAULT ''
);
CREATE TABLE IF NOT EXISTS entry_stat (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  entry_id   INTEGER NOT NULL,
  name       TEXT NOT NULL,
  value      TEXT NOT NULL,
  is_primary INTEGER NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS set_bonus (
  id       INTEGER PRIMARY KEY AUTOINCREMENT,
  set_name TEXT NOT NULL,
  pieces   INTEGER NOT NULL,
  text     TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS class (
  code    TEXT PRIMARY KEY,
  name    TEXT NOT NULL,
  role    TEXT,
  summary TEXT
);
CREATE INDEX IF NOT EXISTS idx_entry_cat  ON entry(category);
CREATE INDEX IF NOT EXISTS idx_stat_entry ON entry_stat(entry_id);
"#;

pub fn migrate(conn: &Connection) -> SqlResult<()> {
    conn.execute_batch(SCHEMA)
}

pub fn seed_if_empty(conn: &Connection) -> SqlResult<()> {
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM entry", [], |r| r.get(0))?;
    if n > 0 {
        return Ok(());
    }
    let tx = conn.unchecked_transaction()?;

    // ---- 分类 ----
    let cats: &[(&str, &str, &str)] = &[
        ("set", "绿装套装", "套"),
        ("legend", "传奇装备", "橙"),
        ("gem", "传奇宝石", "宝"),
        ("pet", "宠物", "宠"),
        ("rune", "符文", "符"),
        ("class", "职业", "职"),
        ("char", "人物角色", "角"),
    ];
    for (i, (code, name, glyph)) in cats.iter().enumerate() {
        tx.execute(
            "INSERT INTO category(code,name,glyph,sort_order) VALUES(?1,?2,?3,?4)",
            params![code, name, glyph, i as i64],
        )?;
    }

    // ---- 职业 ----
    let classes: &[(&str, &str, &str)] = &[
        ("barb", "野蛮人", "近战"),
        ("wiz", "法师", "远程"),
        ("monk", "武僧", "近战"),
        ("dh", "猎魔人", "远程"),
        ("necro", "死灵法师", "法术"),
        ("crus", "圣教军", "近战"),
        ("wd", "巫医", "法术"),
        ("rogue", "侠盗", "近战"),
    ];
    for (code, name, role) in classes {
        tx.execute(
            "INSERT INTO class(code,name,role,summary) VALUES(?1,?2,?3,'')",
            params![code, name, role],
        )?;
    }

    // ---- 演示条目 ----
    // (category, name, subtitle, glyph, rarity, stars, class, set_name, pieces, desc, source, tags)
    let entries: &[(&str, &str, &str, &str, &str, i64, &str, &str, i64, &str, &str, &str)] = &[
        (
            "set",
            "不灭意志 · 头盔",
            "野蛮人 · 头部 · 6 件套",
            "盔",
            "set",
            4,
            "barb",
            "不灭意志",
            6,
            "头部护甲，主属性为力量与体能，附带爆击伤害词条。第 2 件效果可叠加护盾，与野蛮人狂怒流派联动。",
            "远古秘境 · 每日首杀 · 大秘境宝箱",
            "护盾,力量,PvE,狂怒流派,6 件套",
        ),
        (
            "legend",
            "破晓之刃",
            "野蛮人 · 主手 · 传奇",
            "刃",
            "legend",
            5,
            "barb",
            "",
            0,
            "传奇主手武器，攻击附带额外技能倍率，配合狂怒流派可快速叠层。",
            "传奇装备掉落 · 卡达拉",
            "主手,技能伤害,爆发",
        ),
        (
            "gem",
            "受难者的血誓",
            "五星 · 攻击类宝石",
            "5",
            "gem",
            5,
            "all",
            "",
            0,
            "提升全部伤害，并额外提高爆击率，攻防一体的通用传奇宝石。",
            "传奇宝石合成 · 秘境奖励",
            "伤害提升,爆击,通用",
        ),
        (
            "pet",
            "幽影狼",
            "宠物 · 主动召唤",
            "狼",
            "pet",
            3,
            "all",
            "",
            0,
            "召唤幽影狼协同作战，提供近战伤害与一定的暴击加成。",
            "宠物蛋孵化 · 活动奖励",
            "召唤,近战,暴击",
        ),
        (
            "rune",
            "焚火符文",
            "符文 · 攻击槽位",
            "符",
            "rune",
            4,
            "all",
            "",
            0,
            "为装备附加火焰伤害，命中后可持续叠加灼烧效果。",
            "符文熔炼 · 秘境掉落",
            "火焰伤害,叠加,灼烧",
        ),
        (
            "set",
            "不灭意志 · 胸甲",
            "野蛮人 · 胸部 · 6 件套",
            "甲",
            "set",
            4,
            "barb",
            "不灭意志",
            6,
            "胸部护甲，提供高额护甲与生命百分比，是套装的核心承伤件。",
            "远古秘境 · 大秘境宝箱",
            "护甲,生命值,承伤",
        ),
        (
            "legend",
            "猎手的誓约",
            "全职业 · 戒指 · 传奇",
            "戒",
            "legend",
            5,
            "all",
            "",
            0,
            "通用传奇戒指，提供敏捷、攻速与移动速度，适配多数输出流派。",
            "传奇装备掉落 · 卡达拉",
            "戒指,攻速,移速",
        ),
        (
            "set",
            "不灭意志 · 腿甲",
            "野蛮人 · 腿部 · 6 件套",
            "腿",
            "set",
            4,
            "barb",
            "不灭意志",
            6,
            "腿部护甲，提供力量体能与减伤，配合头部形成套装主体。",
            "远古秘境 · 每日首杀",
            "减伤,体能,6 件套",
        ),
        (
            "class",
            "野蛮人",
            "近战 · 力量职业",
            "蛮",
            "class",
            5,
            "barb",
            "",
            0,
            "以力量为主属性的近战职业，资源体系为狂怒，高爆发高承伤。",
            "基础职业",
            "近战,力量,狂怒",
        ),
        (
            "char",
            "卡珊德拉",
            "NPC · 秘境商人",
            "珊",
            "char",
            3,
            "all",
            "",
            0,
            "秘境中的商人角色，可兑换远古秘境奖励。",
            "城镇 NPC",
            "NPC,商人",
        ),
    ];

    for (cat, name, sub, glyph, rarity, stars, class, set_name, pieces, desc, src, tags) in entries {
        tx.execute(
            "INSERT INTO entry(category,name,subtitle,glyph,rarity,stars,class_code,set_name,set_pieces,description,source,tags)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![cat, name, sub, glyph, rarity, stars, class, set_name, pieces, desc, src, tags],
        )?;
        let eid = tx.last_insert_rowid();

        // 属性
        let attrs: Vec<(&str, &str, i64)> = match *cat {
            "set" if name.contains("头盔") => {
                vec![("力量", "128 ±12", 1), ("体能", "96 ±9", 1), ("爆击伤害", "+12.5%", 0), ("护甲", "460", 0), ("插槽", "1 红槽", 0)]
            }
            "set" if name.contains("胸甲") => {
                vec![("力量", "118", 1), ("护甲", "540", 0), ("生命值", "+8%", 0)]
            }
            "set" if name.contains("腿甲") => {
                vec![("力量", "112", 1), ("体能", "104", 1), ("减伤", "+6%", 0)]
            }
            "legend" if name.contains("破晓") => {
                vec![("攻击", "412", 1), ("力量", "156", 1), ("技能伤害", "+18%", 0)]
            }
            "legend" => vec![("敏捷", "142", 1), ("攻速", "+9%", 0), ("移动速度", "+4%", 0)],
            "gem" => vec![("伤害提升", "+24%", 1), ("爆击率", "+8%", 0), ("等级", "10 / 10", 0)],
            "pet" => vec![("近战伤害", "320", 1), ("冷却", "24s", 0), ("暴击加成", "+6%", 0)],
            "rune" => vec![("火焰伤害", "+15%", 1), ("持续时间", "6s", 0), ("叠加上限", "5", 0)],
            "class" => vec![("主属性", "力量", 1), ("资源", "狂怒", 0)],
            _ => vec![("等级", "60", 0)],
        };
        for (i, (k, v, prim)) in attrs.iter().enumerate() {
            tx.execute(
                "INSERT INTO entry_stat(entry_id,name,value,is_primary,sort_order) VALUES(?1,?2,?3,?4,?5)",
                params![eid, k, v, prim, i as i64],
            )?;
        }
    }

    // ---- 套装效果 ----
    let bonuses: &[(&str, i64, &str)] = &[
        ("不灭意志", 2, "受到伤害时有 15% 概率获得不灭护盾。"),
        ("不灭意志", 4, "不灭护盾存在期间，你的伤害提高 20%。"),
        ("不灭意志", 6, "护盾破碎时对周围敌人造成 350% 武器伤害。"),
    ];
    for (name, pieces, text) in bonuses {
        tx.execute(
            "INSERT INTO set_bonus(set_name,pieces,text) VALUES(?1,?2,?3)",
            params![name, pieces, text],
        )?;
    }

    tx.commit()?;
    Ok(())
}
