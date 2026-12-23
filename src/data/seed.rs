//! 建表 + 演示数据。
//!
//! 数据源是 `data/seed.json`（与 exe 同级查找），这样后续替换成客户端解包
//! 或官方数据时只需换 JSON/改导入器，不用动代码。

use rusqlite::{params, Connection, Result as SqlResult};
use std::path::PathBuf;

/// 数据库放在可执行文件同级 `data/codex.db`，保证绿色版"复制即用"。
pub fn db_path() -> PathBuf {
    data_dir().join("codex.db")
}

/// 数据目录：优先用 exe 同级的 `data/`。
pub fn data_dir() -> PathBuf {
    let mut p = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    p.pop();
    p.push("data");
    std::fs::create_dir_all(&p).ok();
    p
}

/// 种子 JSON 的位置：exe 同级 data/seed.json，其次开发期源码目录。
fn seed_json_path() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    candidates.push(data_dir().join("seed.json"));
    // 开发期：cargo run 时 cwd 是项目根
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("data").join("seed.json"));
    }
    // 编译期源码目录兜底
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data").join("seed.json"));

    candidates.into_iter().find(|p| p.is_file())
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS category (
  code       TEXT PRIMARY KEY,
  name       TEXT NOT NULL,
  glyph      TEXT,
  sort_order INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS meta (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS entry (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  category    TEXT NOT NULL,
  name        TEXT NOT NULL,
  subtitle    TEXT,
  glyph       TEXT,
  rarity      TEXT,
  stars       INTEGER NOT NULL DEFAULT 0,
  class_code  TEXT DEFAULT 'all',
  set_name    TEXT DEFAULT '',
  set_pieces  INTEGER NOT NULL DEFAULT 0,
  description TEXT,
  source      TEXT,
  tags        TEXT DEFAULT '',
  icon_file   TEXT DEFAULT ''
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
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  set_name    TEXT NOT NULL,
  pieces      INTEGER NOT NULL,
  text        TEXT NOT NULL,
  sort_order  INTEGER NOT NULL DEFAULT 0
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

/// 后加的列：老数据库用 `ALTER TABLE ADD COLUMN` 补，补齐失败（已存在）忽略。
const ADDED_COLUMNS: &[(&str, &str)] = &[
    ("legend", "TEXT DEFAULT ''"),
    ("effect10", "TEXT DEFAULT ''"),
    ("level_label", "TEXT DEFAULT ''"),
    ("level_values", "TEXT DEFAULT ''"),
    ("level_values2", "TEXT DEFAULT ''"),
    // 传奇装备按「职业 × 部位」筛选需要这两列；绿装套装用它自己的 subtitle。
    ("slot", "TEXT DEFAULT ''"),
    ("classes", "TEXT DEFAULT ''"),
];

/// 种子数据版本。改动 `data/seed.json` 的结构或内容后**必须**加一，
/// 否则用户机器上已存在的 `codex.db` 会继续用旧数据（`seed_if_empty` 只在空库时灌）。
///
/// v2 (2026-12-16)：绿装套装换成客户端真实 17 套 × 8 部位，条目补上 `set` 字段，
/// 因此 `set_bonus` / `entry.set_name` 全量重建。
///
/// v3 (2026-12-17)：传奇宝石改版 —— 去掉每颗都重复的「满级需本体/能量/档位」三行，
/// 新增 legend / effect10 / level_* 字段，并把三档升级表落到 `meta.gem_upgrade`。
///
/// v4 (2026-12-17，本次)：接入当天版本（Patch/Bindata）的客户端真值 ——
/// 传奇装备 1928 件（按职业×部位，带传奇效果原文）、传奇宝石 99 颗（含新增 16 颗）、
/// 绿装套装 18 套（新增「虚荣之获」）。新增 `slot` / `classes` 两列。
///
/// v5 (2026-12-17)：图标文件名改为以导出器写的 `index.json` 为准
/// （此前种子自己拼 `<职业>_<部位>_<id>.png`，与真实落盘名对不上，
/// 导致传奇页大量卡片退化成占位图）。
const SEED_VERSION: &str = "5";

/// 当前**磁盘上** `data/seed.json` 的版本指纹（SHA-256 前 12 位）。
///
/// 为什么不用 JSON 里的 `seed_version` 字段：
///
/// * 那个字段是给“结构变更”用的标记，由数据生成器维护，实测出现过
///   内容改了但版本号没动的情况，靠它判断会漏更新；
/// * 自更新允许只换 `data/`（exe 不动），这时编译期常量还是老值，
///   只有磁盘上的内容变了 —— 内容指纹天然覆盖这种情况。
///
/// 指纹变了就说明数据变了，`seed_if_empty` 会重建表。
pub fn seed_version() -> String {
    if let Some(p) = seed_json_path() {
        if let Ok(hex) = crate::update::file_sha256(&p) {
            return hex.chars().take(12).collect();
        }
    }
    SEED_VERSION.to_string()
}

pub fn migrate(conn: &Connection) -> SqlResult<()> {
    conn.execute_batch(SCHEMA)?;
    for (name, decl) in ADDED_COLUMNS {
        // 已存在的列会报 "duplicate column name"，忽略即可。
        let _ = conn.execute(
            &format!("ALTER TABLE entry ADD COLUMN {name} {decl}"),
            [],
        );
    }
    Ok(())
}

// ---------------- 种子 JSON 结构 ----------------

#[derive(serde::Deserialize)]
struct SeedFile {
    categories: Vec<SeCat>,
    classes: Vec<SeClass>,
    sets: Vec<SeSet>,
    entries: Vec<SeEntry>,
    /// 传奇宝石升级总表（三档逐级消耗 + 能量换算 + 客户端原文规则）。
    #[serde(default)]
    gem_upgrade: Option<serde_json::Value>,
}

#[derive(serde::Deserialize)]
struct SeCat {
    code: String,
    name: String,
    glyph: String,
}

#[derive(serde::Deserialize)]
struct SeClass {
    code: String,
    name: String,
    role: String,
}

#[derive(serde::Deserialize)]
struct SeSet {
    name: String,
    class: String,
    pieces: i64,
    bonuses: Vec<SeBonus>,
}

#[derive(serde::Deserialize)]
struct SeBonus {
    pieces: i64,
    text: String,
}

#[derive(serde::Deserialize)]
struct SeEntry {
    category: String,
    name: String,
    #[serde(default)]
    subtitle: String,
    #[serde(default)]
    glyph: String,
    #[serde(default)]
    rarity: String,
    #[serde(default)]
    stars: i64,
    #[serde(default = "default_all")]
    class: String,
    #[serde(default)]
    set: String,
    #[serde(default)]
    desc: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    stats: Vec<SeStat>,
    /// 真实图标文件名（assets/legendgear、assets/gems2 等目录下）。
    #[serde(default)]
    icon: String,
    /// 传奇装备的部位代码（head/shoulder/chest/legs/mainhand/offhand）。
    #[serde(default)]
    slot: String,
    /// 传奇装备可穿戴的职业代码（逗号分隔落库，空表示全职业）。
    #[serde(default)]
    classes: Vec<String>,
    /// 游戏内轶事文本（传奇宝石）。
    #[serde(default)]
    legend: String,
    /// 10 级时解锁的完整词条描述（传奇宝石）。seed 里叫 effectLv10。
    #[serde(default, rename = "effectLv10")]
    effect10: String,
    /// 每级成长（传奇宝石）：词条名 + 10 个等级的值。
    #[serde(default)]
    levels: Option<SeLevels>,
}

/// 传奇宝石的逐级成长。
#[derive(serde::Deserialize)]
struct SeLevels {
    #[serde(default)]
    label: String,
    #[serde(default)]
    values: Vec<f64>,
    #[serde(default)]
    values2: Vec<f64>,
}

/// 把浮点数组存成 `a|b|c` 文本，读时再切回 f64，避免引 serde 到 rusqlite 层。
fn join_f64(v: &[f64]) -> String {
    v.iter()
        .map(|x| format!("{x}"))
        .collect::<Vec<_>>()
        .join("|")
}

fn default_all() -> String {
    "all".to_string()
}

/// 属性在 JSON 里是 [名称, 值, 是否主属性] 三元组。
#[derive(serde::Deserialize)]
#[serde(from = "(String, String, i64)")]
struct SeStat {
    name: String,
    value: String,
    primary: i64,
}

impl From<(String, String, i64)> for SeStat {
    fn from(t: (String, String, i64)) -> Self {
        Self {
            name: t.0,
            value: t.1,
            primary: t.2,
        }
    }
}

// ---------------- 灌数据 ----------------

pub fn seed_if_empty(conn: &Connection) -> SqlResult<()> {
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM entry", [], |r| r.get(0))?;
    let cur: Option<String> = conn
        .query_row("SELECT value FROM \"meta\" WHERE key='seed_version'", [], |r| r.get(0))
        .ok();
    // 以磁盘上 seed.json 的版本为准：只换 data/ 的自更新不会改编译期常量。
    let want_version = seed_version();
    let same_version = cur.as_deref() == Some(want_version.as_str());
    if n > 0 && same_version {
        return Ok(());
    }
    if n > 0 && !same_version {
        // 种子数据升级：清空所有由 seed 生成的行后重灌。
        eprintln!(
            "[di-codex] 种子数据版本 {} -> {}，重建数据表",
            cur.as_deref().unwrap_or("(未知)"),
            want_version
        );
        conn.execute_batch(
            "DELETE FROM entry_stat; DELETE FROM entry; \
             DELETE FROM set_bonus; DELETE FROM category; DELETE FROM class;",
        )?;
    }

    let seed = match load_seed() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("[di-codex] 读取 seed.json 失败: {e}");
            return Ok(()); // 没有种子也不阻塞启动，界面显示空列表
        }
    };

    let tx = conn.unchecked_transaction()?;

    for (i, c) in seed.categories.iter().enumerate() {
        tx.execute(
            "INSERT OR REPLACE INTO category(code,name,glyph,sort_order) VALUES(?1,?2,?3,?4)",
            params![c.code, c.name, c.glyph, i as i64],
        )?;
    }

    for c in &seed.classes {
        tx.execute(
            "INSERT OR REPLACE INTO class(code,name,role,summary) VALUES(?1,?2,?3,'')",
            params![c.code, c.name, c.role],
        )?;
    }

    for s in &seed.sets {
        for (i, b) in s.bonuses.iter().enumerate() {
            tx.execute(
                "INSERT INTO set_bonus(set_name,pieces,text,sort_order) VALUES(?1,?2,?3,?4)",
                params![s.name, b.pieces, b.text, i as i64],
            )?;
        }
    }

    for e in &seed.entries {
        let pieces = seed
            .sets
            .iter()
            .find(|s| s.name == e.set)
            .map(|s| s.pieces)
            .unwrap_or(0);
        let tags = e.tags.join(",");
        let (lv_label, lv_vals, lv_vals2) = match &e.levels {
            Some(l) => (
                l.label.clone(),
                join_f64(&l.values),
                join_f64(&l.values2),
            ),
            None => (String::new(), String::new(), String::new()),
        };
        tx.execute(
            "INSERT INTO entry(category,name,subtitle,glyph,rarity,stars,class_code,set_name,set_pieces,description,source,tags,icon_file,
                               legend,effect10,level_label,level_values,level_values2,
                               slot,classes)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20)",
            params![
                e.category, e.name, e.subtitle, e.glyph, e.rarity, e.stars,
                e.class, e.set, pieces, e.desc, e.source, tags, e.icon,
                e.legend, e.effect10, lv_label, lv_vals, lv_vals2,
                e.slot, e.classes.join(",")
            ],
        )?;
        let eid = tx.last_insert_rowid();
        for (i, st) in e.stats.iter().enumerate() {
            tx.execute(
                "INSERT INTO entry_stat(entry_id,name,value,is_primary,sort_order) VALUES(?1,?2,?3,?4,?5)",
                params![eid, st.name, st.value, st.primary, i as i64],
            )?;
        }
    }

    let _ = &seed.sets; // class 字段暂未落库，保留结构给配装页用
    tx.commit()?;

    // 版本标记必须在同一批数据写完之后单独写，避免半途失败留下"已升级"的假象。
    conn.execute(
        "INSERT OR REPLACE INTO \"meta\"(key,value) VALUES('seed_version', ?1)",
        params![want_version],
    )?;

    // 宝石升级总表整段存成 JSON（结构简单、只读，没必要拆多张表）。
    if let Some(g) = &seed.gem_upgrade {
        conn.execute(
            "INSERT OR REPLACE INTO \"meta\"(key,value) VALUES('gem_upgrade', ?1)",
            params![serde_json::to_string(g).unwrap_or_default()],
        )?;
    }
    Ok(())
}

fn load_seed() -> Result<SeedFile, String> {
    let path = seed_json_path().ok_or_else(|| "未找到 data/seed.json".to_string())?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} 解析失败: {e}", path.display()))
}
