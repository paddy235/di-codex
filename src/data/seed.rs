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

/// 种子数据版本。改动 `data/seed.json` 的结构或内容后**必须**加一，
/// 否则用户机器上已存在的 `codex.db` 会继续用旧数据（`seed_if_empty` 只在空库时灌）。
///
/// v2 (2026-12-16)：绿装套装换成客户端真实 17 套 × 8 部位，条目补上 `set` 字段，
/// 因此 `set_bonus` / `entry.set_name` 全量重建。
const SEED_VERSION: &str = "2";

pub fn migrate(conn: &Connection) -> SqlResult<()> {
    conn.execute_batch(SCHEMA)
}

// ---------------- 种子 JSON 结构 ----------------

#[derive(serde::Deserialize)]
struct SeedFile {
    categories: Vec<SeCat>,
    classes: Vec<SeClass>,
    sets: Vec<SeSet>,
    entries: Vec<SeEntry>,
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
    /// 真实图标文件名（assets/icons 或 assets/legendarygems_named 下）。
    #[serde(default)]
    icon: String,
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
    let same_version = cur.as_deref() == Some(SEED_VERSION);
    if n > 0 && same_version {
        return Ok(());
    }
    if n > 0 && !same_version {
        // 种子数据升级：清空所有由 seed 生成的行后重灌。
        eprintln!(
            "[di-codex] 种子数据版本 {} -> {}，重建数据表",
            cur.as_deref().unwrap_or("(未知)"),
            SEED_VERSION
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
        tx.execute(
            "INSERT INTO entry(category,name,subtitle,glyph,rarity,stars,class_code,set_name,set_pieces,description,source,tags,icon_file)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            params![
                e.category, e.name, e.subtitle, e.glyph, e.rarity, e.stars,
                e.class, e.set, pieces, e.desc, e.source, tags, e.icon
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
        params![SEED_VERSION],
    )?;
    Ok(())
}

fn load_seed() -> Result<SeedFile, String> {
    let path = seed_json_path().ok_or_else(|| "未找到 data/seed.json".to_string())?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} 解析失败: {e}", path.display()))
}
