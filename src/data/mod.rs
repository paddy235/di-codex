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

/// 一个绿装套装的身份：套名 + 件数 + 每个部位各几件。
#[derive(Clone, Debug, Default)]
pub struct SetGroup {
    pub name: String,
    /// 该套装在库里的条目数（当前 8）。
    pub pieces: i64,
    /// 套装效果档数（当前 3 档：2/4/6）。
    pub tiers: i64,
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
        // 图鉴不是配装器：没有"玩家已穿几件"这个事实，所以不编造生效件数。
        // 真正的生效判定在配装页做（需要玩家背包/已装备数据）。
        Ok(0)
    }

    /// 全部绿装套装（按套名去重），供下拉框使用。
    pub fn set_groups(&self) -> SqlResult<Vec<SetGroup>> {
        let mut stmt = self.conn.prepare(
            "SELECT e.set_name,
                    COUNT(*) AS pieces,
                    (SELECT COUNT(*) FROM set_bonus b WHERE b.set_name = e.set_name) AS tiers
             FROM entry e
             WHERE e.category = 'set' AND e.set_name IS NOT NULL AND e.set_name <> ''
             GROUP BY e.set_name
             ORDER BY e.set_name",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(SetGroup {
                name: r.get(0)?,
                pieces: r.get(1)?,
                tiers: r.get(2)?,
            })
        })?;
        rows.collect()
    }

    /// 某个套装的全部部位（八件），按部位固定顺序排：项链/腰带/鞋/手套/戒指×2/手镯×2。
    ///
    /// 排序不靠字符串比较，而是按 `subtitle` 的部位名映射到固定序号，
    /// 同一部位内再按 `id` 排，保证左右成对的戒指/手镯顺序稳定。
    pub fn set_pieces(&self, set_name: &str) -> SqlResult<Vec<Entry>> {
        let mut out: Vec<Entry> = self.entries_with(
            "SELECT id, category, name, subtitle, glyph, rarity, stars, description,
                    source, tags, set_name, set_pieces, class_code, icon_file
             FROM entry WHERE category='set' AND set_name=?1",
            rusqlite::params![set_name],
        )?;
        out.sort_by_key(|e| (slot_rank(&e.subtitle), e.id));
        Ok(out)
    }

    /// 按「部位 + 套装名」组合查询；两个参数都可为空（空=不过滤）。
    pub fn entries_by_set_slot(&self, set_name: &str, slot: &str) -> SqlResult<Vec<Entry>> {
        let mut out: Vec<Entry> = self.entries_with(
            "SELECT id, category, name, subtitle, glyph, rarity, stars, description,
                    source, tags, set_name, set_pieces, class_code, icon_file
             FROM entry WHERE category='set' AND set_name=?1",
            rusqlite::params![set_name],
        )?;
        if !slot.is_empty() {
            out.retain(|e| slot_of(&e.subtitle) == slot);
        }
        out.sort_by_key(|e| (slot_rank(&e.subtitle), e.id));
        Ok(out)
    }

    /// 套装的 2/4/6 档效果（详情页与八件展示共用）。
    pub fn bonuses_of_set(&self, set_name: &str) -> SqlResult<Vec<SetBonus>> {
        self.bonuses_of(set_name)
    }

    /// 抽出公共的「执行 SQL + 补 stats/bonuses」逻辑。
    fn entries_with(&self, sql: &str, params: &[&dyn rusqlite::ToSql]) -> SqlResult<Vec<Entry>> {
        let mut stmt = self.conn.prepare(sql)?;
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
        let mut out: Vec<Entry> = stmt.query_map(params, mapper)?.collect::<SqlResult<Vec<_>>>()?;
        for e in &mut out {
            e.stats = self.stats_of(e.id)?;
            e.bonuses = self.bonuses_of(&e.set_name)?;
            e.set_active = self.set_active_count(e.id)?;
        }
        Ok(out)
    }
}

/// 部位在 UI 里的固定顺序：项链 → 腰带 → 鞋 → 手套 → 戒指 → 手镯。
pub const SLOT_ORDER: [&str; 6] = ["项链", "腰带", "鞋", "手套", "戒指", "手镯"];

/// 从 `subtitle`（形如 `苦行者的遗泽 · 项链`）里取部位名。
pub fn slot_of(subtitle: &str) -> &str {
    subtitle.rsplit(" · ").next().unwrap_or("")
}

fn slot_rank(subtitle: &str) -> usize {
    let s = slot_of(subtitle);
    SLOT_ORDER.iter().position(|x| *x == s).unwrap_or(99)
}

/// `slot_rank` 的公开版本，供 UI 层排序用。
pub fn slot_rank_pub(subtitle: &str) -> usize {
    slot_rank(subtitle)
}
