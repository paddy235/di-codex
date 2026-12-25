//! 数据库 + 演示数据。
//!
//! 结构按最终形态设计：条目、属性、套装效果、职业全部落表，
//! 现在灌的是演示数据，后续用客户端解包数据替换 seed 即可。

pub mod seed;
// B 线（主干）独有：玩家面板数据（读 data/player.json）。
pub mod player;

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
    /// 传奇装备的部位代码（head/shoulder/chest/legs/mainhand/offhand）；
    /// 绿装套装的部位仍在 `subtitle` 里，此处为空。
    pub slot: String,
    /// 传奇装备可穿戴的职业代码列表（空 = 全职业）。
    pub classes: Vec<String>,
    /// 真实游戏图标（客户端资源提取），由 UI 层在加载后绑定。
    pub icon_tex: Option<eframe::egui::TextureHandle>,
    /// 图标文件名（磁盘上的 PNG），便于回溯。
    pub icon_file: String,
    /// 游戏内轶事文本（传奇宝石的 legendStr）。
    pub legend: String,
    /// 10 级时解锁的完整词条（传奇宝石 effectTextLv10）。
    pub effect10: String,
    /// 每级成长：词条标签（形如「护盾值提升到自身伤害的{值}%」）。
    pub level_label: String,
    /// 1~10 级的成长数值。
    pub level_values: Vec<f64>,
    /// 第二条成长数值（少数宝石有两条词条一起长）。
    pub level_values2: Vec<f64>,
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
            slot: String::new(),
            classes: Vec::new(),
            icon_tex: None,
            icon_file: String::new(),
            legend: String::new(),
            effect10: String::new(),
            level_label: String::new(),
            level_values: Vec::new(),
            level_values2: Vec::new(),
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

/// 不进图鉴分类列表的分类（k205：用户不要「人物角色」这一栏）。
///
/// 这些条目是 NPC / 剧情人物，不是图鉴要查的装备、宝石、符文数据。
/// 符文鉴定后的真实属性池（k245）。
///
/// 数据来源：`di-re/out/rune_identify_attrs.json`（再上游是客户端
/// `data.inventory_innate_data`，`innateTypes == [2]`）→ `data/rune_attrs.json`。
///
/// **为什么不是「业火/地裂/震颤…」**：那 6 个系列是**灾厄装备洗炼**的
/// 突破属性系列（靠洗炼石产出），属于洗炼石体系，与符文无关。
/// 证据与实测样本见 `rune_attrs.rs` 的模块文档。
pub mod rune_attrs;

/// 旧版符文词条池（k222）—— **已废弃**，仅供历史数据回溯。
///
/// 它装的是「灾厄洗炼」的 212 条词条，被误挂在符文详情页上（k245 已纠正）。
/// 保留模块是因为 `data/rune_affix_pools.json` 仍在发布包里，
/// 但界面不再引用它。
pub mod rune_pools;

/// 只在读取时过滤，`data/seed.json` 与库里的行都不删，随时可恢复。
pub const HIDDEN_CATEGORIES: &[&str] = &["char", "role"];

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

/// 传奇宝石升级：逐级一行的消耗。
#[derive(Clone, Debug, Default)]
pub struct UpgradeLevel {
    pub level: i32,
    /// 本级还要吃几颗同名本体。
    pub copies: i64,
    /// 本级还要投入多少宝石能量。
    pub energy: i64,
    /// 从 0 练到本级累计本体。
    pub cum_copies: i64,
    /// 从 0 练到本级累计能量。
    pub cum_energy: i64,
}

/// 一档宝石（最高一星 / 最高二星 / 最高五星）。
#[derive(Clone, Debug, Default)]
pub struct UpgradeTier {
    pub short: String,
    pub name: String,
    pub star_lo: i32,
    pub star_hi: i32,
    pub total_copies: i64,
    pub total_energy: i64,
    pub levels: Vec<UpgradeLevel>,
}

/// 一条客户端原文规则。
#[derive(Clone, Debug, Default)]
pub struct UpgradeRule {
    pub group: String,
    pub items: Vec<String>,
}

/// 「宝石升级」独立页的全部数据。
#[derive(Clone, Debug, Default)]
pub struct GemUpgrade {
    pub max_level: i32,
    /// (星级档位显示名, 该档每颗宝石折算的能量)
    pub energy_value: Vec<(String, i64)>,
    pub tiers: Vec<UpgradeTier>,
    pub rules: Vec<UpgradeRule>,
}

pub struct Codex {
    pub conn: Connection,
    pub categories: Vec<Category>,
    pub total_entries: i64,
    pub total_stats: i64,
}

/// 条目查询的固定列清单（顺序必须与 `map_entry` 里的下标一致）。
const ENTRY_COLS: &str = "SELECT id, category, name, subtitle, glyph, rarity, stars, description,
        source, tags, set_name, set_pieces, class_code, icon_file,
        legend, effect10, level_label, level_values, level_values2,
        slot, classes
 FROM entry";

/// 把一行 entry 映射成 `Entry`（图标纹理由 UI 层后绑）。
fn map_entry(r: &rusqlite::Row) -> SqlResult<Entry> {
    let tags: String = r.get(9)?;
    let split = |s: String| -> Vec<f64> {
        s.split('|')
            .filter(|x| !x.is_empty())
            .filter_map(|x| x.parse::<f64>().ok())
            .collect()
    };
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
        legend: r.get::<_, Option<String>>(14)?.unwrap_or_default(),
        effect10: r.get::<_, Option<String>>(15)?.unwrap_or_default(),
        level_label: r.get::<_, Option<String>>(16)?.unwrap_or_default(),
        level_values: split(r.get::<_, Option<String>>(17)?.unwrap_or_default()),
        level_values2: split(r.get::<_, Option<String>>(18)?.unwrap_or_default()),
        slot: r.get::<_, Option<String>>(19)?.unwrap_or_default(),
        classes: r
            .get::<_, Option<String>>(20)?
            .unwrap_or_default()
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect(),
        ..Default::default()
    })
}

impl Codex {
    /// 打开（或首次创建并灌入演示数据）数据库。
    pub fn open() -> SqlResult<Self> {
        let conn = Connection::open(seed::db_path()).expect("打开数据库失败");
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        seed::migrate(&conn)?;
        seed::seed_if_empty(&conn)?;

        let categories = Self::load_categories(&conn)?;
        // 总数与分类列表保持同一口径：隐藏分类的条目不计入状态栏。
        let hidden_sql = HIDDEN_CATEGORIES
            .iter()
            .map(|c| format!("'{c}'"))
            .collect::<Vec<_>>()
            .join(",");
        let total_entries: i64 = conn.query_row(
            &format!("SELECT COUNT(*) FROM entry WHERE category NOT IN ({hidden_sql})"),
            [],
            |r| r.get(0),
        )?;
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
        // 分类列表里不显示 HIDDEN_CATEGORIES（k205），理由见该常量注释。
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
        let mut got: Vec<Category> = rows.collect::<SqlResult<Vec<_>>>()?;
        got.retain(|c| !HIDDEN_CATEGORIES.contains(&c.code.as_str()));
        Ok(got)
    }

    /// 按分类取条目（列表页用；演示版一次取全，条目多时再改分页）。
    pub fn entries(&self, category: &str, search: &str, class: &str) -> SqlResult<Vec<Entry>> {
        let like = format!("%{}%", search.trim());
        let mut sql = format!("{ENTRY_COLS} WHERE category = ?1");
        if !search.trim().is_empty() {
            sql.push_str(" AND (name LIKE ?2 OR subtitle LIKE ?2 OR tags LIKE ?2)");
        }
        if !class.is_empty() {
            sql.push_str(" AND (class_code = ?3 OR class_code = 'all' OR class_code IS NULL)");
        }
        sql.push_str(" ORDER BY stars DESC, id ASC");

        let mut stmt = self.conn.prepare(&sql)?;
        let mapper = map_entry;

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
            &format!("{ENTRY_COLS} WHERE category='set' AND set_name=?1"),
            rusqlite::params![set_name],
        )?;
        out.sort_by_key(|e| (slot_rank(&e.subtitle), e.id));
        Ok(out)
    }

    /// 按「部位 + 套装名」组合查询；两个参数都可为空（空=不过滤）。
    pub fn entries_by_set_slot(&self, set_name: &str, slot: &str) -> SqlResult<Vec<Entry>> {
        let mut out: Vec<Entry> = self.entries_with(
            &format!("{ENTRY_COLS} WHERE category='set' AND set_name=?1"),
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

    /// 传奇装备按「职业 × 部位」组合查询。两个参数都可为空（空 = 不过滤）。
    ///
    /// 客户端把「限职业」写成一个逐职业的布尔列 + 一张逐职业的图标映射，
    /// 落库时已经归一化成 `entry.classes`（逗号分隔）与 `entry.slot`，
    /// 所以这里只需在内存里做一次集合过滤，不必写可变 SQL。
    pub fn legend_by_class_slot(
        &self,
        class: &str,
        slot: &str,
    ) -> SqlResult<Vec<Entry>> {
        let mut out: Vec<Entry> = self.entries_with(
            &format!("{ENTRY_COLS} WHERE category='legend'"),
            rusqlite::params![],
        )?;
        if !class.is_empty() {
            out.retain(|e| e.classes.is_empty() || e.classes.iter().any(|c| c == class));
        }
        if !slot.is_empty() {
            out.retain(|e| e.slot == slot);
        }
        // 部位顺序固定（头→肩→胸→裤→主手→副手），同部位内按职业再按 id。
        out.sort_by_key(|e| (legend_slot_rank(&e.slot), e.classes.first().cloned().unwrap_or_default(), e.id));
        Ok(out)
    }

    /// 传奇装备里出现过的部位代码（下拉框数据源），按固定顺序返回。
    pub fn legend_slots(&self) -> SqlResult<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT slot FROM entry
             WHERE category='legend' AND slot IS NOT NULL AND slot <> ''",
        )?;
        let mut got: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<SqlResult<Vec<_>>>()?;
        got.sort_by_key(|s| legend_slot_rank(s));
        Ok(got)
    }

    /// 传奇装备里出现过的职业代码（下拉框数据源），按固定职业顺序返回。
    pub fn legend_classes(&self) -> SqlResult<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT classes FROM entry
             WHERE category='legend' AND classes IS NOT NULL AND classes <> ''",
        )?;
        let mut set: std::collections::BTreeSet<String> = Default::default();
        for row in stmt.query_map([], |r| r.get::<_, String>(0))? {
            for c in row?.split(',') {
                if !c.is_empty() {
                    set.insert(c.to_string());
                }
            }
        }
        let mut got: Vec<String> = set.into_iter().collect();
        got.sort_by_key(|s| legend_class_rank(s));
        Ok(got)
    }

    /// 读取「宝石升级」总表（seed 时整段存进 `meta.gem_upgrade`）。
    pub fn gem_upgrade(&self) -> SqlResult<GemUpgrade> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM \"meta\" WHERE key='gem_upgrade'",
                [],
                |r| r.get(0),
            )
            .ok();
        let Some(raw) = raw else {
            return Ok(GemUpgrade::default());
        };
        let v: serde_json::Value = serde_json::from_str(&raw).unwrap_or_default();

        let mut out = GemUpgrade {
            max_level: v["max_level"].as_i64().unwrap_or(10) as i32,
            ..Default::default()
        };
        if let Some(arr) = v["energy_value"].as_array() {
            for e in arr {
                out.energy_value.push((
                    e["star"].as_str().unwrap_or("").to_string(),
                    e["energy"].as_i64().unwrap_or(0),
                ));
            }
        }
        if let Some(arr) = v["tiers"].as_array() {
            for t in arr {
                let mut tier = UpgradeTier {
                    short: t["short"].as_str().unwrap_or("").to_string(),
                    name: t["name"].as_str().unwrap_or("").to_string(),
                    star_lo: t["star_lo"].as_i64().unwrap_or(0) as i32,
                    star_hi: t["star_hi"].as_i64().unwrap_or(0) as i32,
                    total_copies: t["total_copies"].as_i64().unwrap_or(0),
                    total_energy: t["total_energy"].as_i64().unwrap_or(0),
                    levels: Vec::new(),
                };
                if let Some(ls) = t["levels"].as_array() {
                    for l in ls {
                        tier.levels.push(UpgradeLevel {
                            level: l["level"].as_i64().unwrap_or(0) as i32,
                            copies: l["copies"].as_i64().unwrap_or(0),
                            energy: l["energy"].as_i64().unwrap_or(0),
                            cum_copies: l["cum_copies"].as_i64().unwrap_or(0),
                            cum_energy: l["cum_energy"].as_i64().unwrap_or(0),
                        });
                    }
                }
                out.tiers.push(tier);
            }
        }
        if let Some(arr) = v["rules"].as_array() {
            for r in arr {
                let mut rule = UpgradeRule {
                    group: r["group"].as_str().unwrap_or("").to_string(),
                    items: Vec::new(),
                };
                if let Some(items) = r["items"].as_array() {
                    rule.items = items
                        .iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect();
                }
                out.rules.push(rule);
            }
        }
        Ok(out)
    }

    /// 抽出公共的「执行 SQL + 补 stats/bonuses」逻辑。
    fn entries_with(&self, sql: &str, params: &[&dyn rusqlite::ToSql]) -> SqlResult<Vec<Entry>> {
        let mut stmt = self.conn.prepare(sql)?;
        let mapper = map_entry;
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

/// 传奇装备的部位固定顺序（客户端只给这 6 个部位传奇词条）。
pub const LEGEND_SLOT_ORDER: [&str; 6] = ["head", "shoulder", "chest", "legs", "mainhand", "offhand"];

/// 传奇装备部位代码 -> 中文名。
pub fn legend_slot_zh(code: &str) -> &str {
    match code {
        "head" => "头盔",
        "shoulder" => "肩膀",
        "chest" => "胸甲",
        "legs" => "裤子",
        "mainhand" => "主手",
        "offhand" => "副手",
        other => other,
    }
}

pub fn legend_slot_rank(code: &str) -> usize {
    LEGEND_SLOT_ORDER
        .iter()
        .position(|x| *x == code)
        .unwrap_or(99)
}

/// 职业的固定展示顺序（与客户端 career 1..10 一致）。
pub const LEGEND_CLASS_ORDER: [&str; 10] = [
    "barbarian", "crusader", "monk", "demonhunter", "necromancer", "sorceress", "druid",
    "bloodknight", "tempest", "warlock",
];

/// 职业代码 -> 中文名。
pub fn legend_class_zh(code: &str) -> &str {
    match code {
        "barbarian" => "野蛮人",
        "crusader" => "圣教军",
        "monk" => "武僧",
        "demonhunter" => "猎魔人",
        "necromancer" => "死灵法师",
        "sorceress" => "法师",
        "druid" => "德鲁伊",
        "bloodknight" => "血骑士",
        "tempest" => "雾刃",
        "warlock" => "术士",
        other => other,
    }
}

pub fn legend_class_rank(code: &str) -> usize {
    LEGEND_CLASS_ORDER
        .iter()
        .position(|x| *x == code)
        .unwrap_or(99)
}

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

/// 角色资产（藏宝阁风格）数据模型 + 模拟数据。
pub mod assets;
pub mod cbg;
pub mod roles;
