//! 数据库 + 演示数据。
//!
//! 结构按最终形态设计：条目、属性、套装效果、职业全部落表，
//! 现在灌的是演示数据，后续用客户端解包数据替换 seed 即可。

pub mod seed;

use rusqlite::{Connection, Result as SqlResult};

/// 一档套装效果。
#[derive(Clone, Debug, Default)]
pub struct SetBonus {
    pub pieces: i32,
    pub text: String,
    pub active: bool,
}

/// 一条属性数值。
#[derive(Clone, Debug, Default)]
pub struct Stat {
    pub name: String,
    pub value: String,
    pub primary: bool,
}

/// 图鉴条目。
#[derive(Clone)]
pub struct Entry {
    pub id: i64,
    pub category: String,
    pub name: String,
    pub subtitle: String,
    pub glyph: String,
    pub rarity: String,
    pub stars: i32,
    pub stats: Vec<Stat>,
    pub bonuses: Vec<SetBonus>,
    pub desc: String,
    pub source: String,
    pub tags: Vec<String>,
    pub set_name: String,
    pub set_pieces: i32,
    pub set_active: i32,
    /// 职业限定（barb/wiz/monk/dh/necro/crus/all）。
    pub class_code: String,
    /// 真实游戏图标（客户端资源提取），由 UI 层在加载后绑定。
    pub icon_tex: Option<eframe::egui::TextureHandle>,
    /// 图标文件名（磁盘上的 PNG），便于回溯。
    pub icon_file: String,
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            id: 0,
            category: String::new(),
            name: String::new(),
            subtitle: String::new(),
            glyph: String::new(),
            rarity: String::new(),
            stars: 0,
            stats: Vec::new(),
            bonuses: Vec::new(),
            desc: String::new(),
            source: String::new(),
            tags: Vec::new(),
            set_name: String::new(),
            set_pieces: 0,
            set_active: 0,
            class_code: String::new(),
            icon_tex: None,
            icon_file: String::new(),
        }
    }
}

impl Entry {
    /// 职业代码（供图标匹配）。
    pub fn class_code(&self) -> &str {
        if self.class_code.is_empty() {
            "all"
        } else {
            &self.class_code
        }
    }
}

/// 分类计数。
#[derive(Clone, Debug, Default)]
pub struct Category {
    pub code: String,
    pub name: String,
    pub glyph: String,
    pub count: i64,
}

pub struct Codex {
    pub conn: Connection,
    pub categories: Vec<Category>,
    pub total_entries: i64,
    pub total_stats: i64,
}

impl Codex {
    /// 打开（或首次创建并灌入演示数据）数据库。
    pub fn open() -> SqlResult<Self> {
        let conn = Connection::open(seed::db_path()).expect("打开数据库失败");
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        seed::migrate(&conn)?;
        seed::seed_if_empty(&conn)?;

        let categories = Self::load_categories(&conn)?;
        let total_entries: i64 = conn.query_row("SELECT COUNT(*) FROM entry", [], |r| r.get(0))?;
        let total_stats: i64 =
            conn.query_row("SELECT COUNT(*) FROM entry_stat", [], |r| r.get(0))?;

        Ok(Self {
            conn,
            categories,
            total_entries,
            total_stats,
        })
    }

    fn load_categories(conn: &Connection) -> SqlResult<Vec<Category>> {
        let mut stmt = conn.prepare(
            "SELECT c.code, c.name, c.glyph,
                    (SELECT COUNT(*) FROM entry e WHERE e.category = c.code)
             FROM category c ORDER BY c.sort_order",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Category {
                code: r.get(0)?,
                name: r.get(1)?,
                glyph: r.get(2)?,
                count: r.get(3)?,
            })
        })?;
        rows.collect()
    }

    /// 按分类取条目（列表页用；演示版一次取全，条目多时再改分页）。
    pub fn entries(&self, category: &str, search: &str, class: &str) -> SqlResult<Vec<Entry>> {
        let like = format!("%{}%", search.trim());
        let mut sql = String::from(
            "SELECT id, category, name, subtitle, glyph, rarity, stars, description,
                    source, tags, set_name, set_pieces, class_code, icon_file
             FROM entry WHERE category = ?1",
        );
        if !search.trim().is_empty() {
            sql.push_str(" AND (name LIKE ?2 OR subtitle LIKE ?2 OR tags LIKE ?2)");
        }
        if !class.is_empty() {
            sql.push_str(" AND (class_code = ?3 OR class_code = 'all' OR class_code IS NULL)");
        }
        sql.push_str(" ORDER BY stars DESC, id ASC");

        let mut stmt = self.conn.prepare(&sql)?;
        let mapper = |r: &rusqlite::Row| -> SqlResult<Entry> {
            let tags: String = r.get(9)?;
            Ok(Entry {
                id: r.get(0)?,
                category: r.get(1)?,
                name: r.get(2)?,
                subtitle: r.get(3)?,
                glyph: r.get(4)?,
                rarity: r.get(5)?,
                stars: r.get(6)?,
                desc: r.get(7)?,
                source: r.get(8)?,
                tags: tags
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect(),
                set_name: r.get(10)?,
                set_pieces: r.get(11)?,
                class_code: r.get::<_, Option<String>>(12)?.unwrap_or_default(),
                icon_file: r.get::<_, Option<String>>(13)?.unwrap_or_default(),
                ..Default::default()
            })
        };

        let mut out: Vec<Entry> = match (search.trim().is_empty(), class.is_empty()) {
            (true, true) => stmt
                .query_map([category], mapper)?
                .collect::<SqlResult<Vec<_>>>()?,
            (false, true) => stmt
                .query_map(rusqlite::params![category, like], mapper)?
                .collect::<SqlResult<Vec<_>>>()?,
            (true, false) => stmt
                .query_map(rusqlite::params![category, like, class], mapper)?
                .collect::<SqlResult<Vec<_>>>()?,
            (false, false) => stmt
                .query_map(rusqlite::params![category, like, class], mapper)?
                .collect::<SqlResult<Vec<_>>>()?,
        };

        for e in &mut out {
            e.stats = self.stats_of(e.id)?;
            e.bonuses = self.bonuses_of(&e.set_name)?;
            e.set_active = self.set_active_count(e.id)?;
        }
        Ok(out)
    }

    fn stats_of(&self, entry_id: i64) -> SqlResult<Vec<Stat>> {
        let mut stmt = self.conn.prepare(
            "SELECT name, value, is_primary FROM entry_stat
             WHERE entry_id = ?1 ORDER BY sort_order, id",
        )?;
        let rows = stmt.query_map([entry_id], |r| {
            Ok(Stat {
                name: r.get(0)?,
                value: r.get(1)?,
                primary: r.get::<_, i32>(2)? != 0,
            })
        })?;
        rows.collect()
    }

    fn bonuses_of(&self, set_name: &str) -> SqlResult<Vec<SetBonus>> {
        if set_name.is_empty() {
            return Ok(vec![]);
        }
        let mut stmt = self.conn.prepare(
            "SELECT pieces, text FROM set_bonus WHERE set_name = ?1 ORDER BY pieces",
        )?;
        let rows = stmt.query_map([set_name], |r| {
            Ok(SetBonus {
                pieces: r.get(0)?,
                text: r.get(1)?,
                active: false,
            })
        })?;
        rows.collect()
    }

    fn set_active_count(&self, _entry_id: i64) -> SqlResult<i32> {
        // 演示版：固定展示 3/6 已生效；接入配装页后由玩家已装备件数决定。
        Ok(3)
    }
}
