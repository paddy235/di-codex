//! 「角色资产」页的数据模型 + 模拟数据。
//!
//! 结构刻意照着藏宝阁「商品详情 → 角色总览 / 人物资产 / 装备 / 宝石 / 符文…」
//! 的展示方式来设计：一个角色 = 若干个页签（tab），每个页签由若干「块」组成
//! （标题 / 键值网格 / 图标网格 / 嵌套页签 / 说明文字）。
//!
//! 现在的数据全部是**模拟数据**（`mock_servers`），等逆向任务给出真实账号
//! 数据后，只要把 `mock_*` 换成从服务器读回来的同一套结构即可，UI 不用动。

/// 一条「名称 → 值」的键值对（金币、战斗等级…）。
#[derive(Clone, Debug, Default)]
pub struct Kv {
    pub label: String,
    pub value: String,
    /// 图标文件名（在 `assets/cbg` 里递归查找），空表示不放图标。
    pub icon: String,
}

/// 一段带颜色的文本。藏宝阁的详情是行内混色的（词条名灰、数值蓝、传奇效果橙…），
/// 所以不能用单色字符串，必须按段存。
#[derive(Clone, Debug, Default)]
pub struct Seg {
    pub text: String,
    /// `0xRRGGBB`，`None` 表示用默认正文色。
    pub rgb: Option<u32>,
}

impl Seg {
    pub fn new(text: impl Into<String>, rgb: Option<u32>) -> Self {
        Self {
            text: text.into(),
            rgb,
        }
    }
}

/// 一个镶孔（装备上的传奇/普通宝石槽）。
#[derive(Clone, Debug, Default)]
pub struct Socket {
    /// 槽类型：`传奇` / `普通` / `符文`。
    pub kind: String,
    /// 已镶嵌的宝石图标（空 = 空槽）。
    pub icon: String,
    /// 已镶嵌的宝石名（空 = 空槽）。
    pub gem: String,
}

/// 图标网格里的一个格子。
#[derive(Clone, Debug, Default)]
pub struct Cell {
    /// 外框图（`gui_img_beibao_pijikuangN.png`）。
    pub frame: String,
    /// 格子下方的名字。
    pub label: String,
    /// 主体图标。
    pub icon: String,
    /// 图标右下角/底部的小宝石、小符文。
    pub subs: Vec<SubIcon>,
    /// 悬停弹出的详情行。
    pub detail: Vec<Detail>,
    /// 详情页顶部的大标题（装备名 +30、宝石名·3级…），空则用 `label`。
    pub title: String,
    /// 详情页的副标题（「传奇宝石 · 5星」这种）。
    pub subtitle: String,
    /// 镶孔（装备页用；空 = 不显示镶孔区）。
    pub sockets: Vec<Socket>,
}

/// 格子上的小图标（装备上的宝石 / 符文）。
#[derive(Clone, Debug, Default)]
pub struct SubIcon {
    pub icon: String,
    /// 0=底部居中，1=右下角，2=左下角。
    pub pos: u8,
    /// 相对格子宽度的占比（0.14 ≈ 小图标）。
    pub rel: f32,
}

/// 详情里的一条（「基础属性：+1750 伤害」）。
///
/// `label` 是左侧的类别名（基础属性/魔法属性/传奇属性…），`segs` 是右侧可混色的内容。
#[derive(Clone, Debug, Default)]
pub struct Detail {
    pub label: String,
    pub segs: Vec<Seg>,
    /// 0 灰标签 1 白/米 2 橙 3 绿 4 蓝紫 5 红（用于标题行这种整行单色的场合）
    pub color: u8,
}

impl Detail {
    pub fn new(label: &str, text: &str, color: u8) -> Self {
        let rgb = match color {
            2 => Some(0xf2_9a_39),
            3 => Some(0x8f_dc_a4),
            4 => Some(0x8b_8c_f2),
            5 => Some(0xf0_7a_7a),
            6 => Some(0x47_b3_1a),
            7 => Some(0xb8_71_57),
            1 => Some(0xe2_d8_c2),
            _ => Some(0xa7_9b_86),
        };
        Self {
            label: label.into(),
            segs: vec![Seg::new(text, rgb)],
            color,
        }
    }

    /// 带混色片段的构造：`parts = [("词条名", None), ("+1750 伤害", Some(0x8b8cf2))]`。
    pub fn segs_of(label: &str, parts: &[(&str, Option<u32>)]) -> Self {
        Self {
            label: label.into(),
            segs: parts
                .iter()
                .map(|(t, c)| Seg::new(*t, *c))
                .collect(),
            color: 1,
        }
    }
}

/// 一个展示块。
#[derive(Clone, Debug)]
pub enum Block {
    /// 带红色竖条的小标题（「人物信息」「资产信息」…）。
    Title(String),
    /// 一段说明文字（灰字）。
    Note(String),
    /// 键值网格：`cols` 列铺开。
    Kv { items: Vec<Kv>, cols: usize },
    /// 图标网格：`cols` 列 × `tall`（框是 1:2 竖长条还是正方形）。
    Icons {
        items: Vec<Cell>,
        cols: usize,
        tall: bool,
    },
    /// 嵌套页签（装备页的「背包 / 仓库」、宝石页的「传奇 / 普通」）。
    Tabs(Vec<AssetTab>),
    /// 空状态文字（「无」）。
    Empty,
}

/// 一个页签。
#[derive(Clone, Debug, Default)]
pub struct AssetTab {
    pub name: String,
    pub blocks: Vec<Block>,
}

/// 角色摘要（左侧列表 / 头部卡用）。
#[derive(Clone, Debug, Default)]
pub struct RoleBrief {
    pub id: String,
    pub name: String,
    pub class_code: String,
    pub class_zh: String,
    pub level: i64,
    pub paragon: i64,
    pub combat: i64,
    pub resonance: i64,
    pub head_icon: String,
}

/// 一个服务器（藏宝阁叫「区服」，游戏里是「服务器」）。
#[derive(Clone, Debug, Default)]
pub struct GameServer {
    pub id: i64,
    pub name: String,
    pub area: String,
    pub roles: Vec<RoleBrief>,
}

/// 一个账号下的服务器列表。
#[derive(Clone, Debug, Default)]
pub struct GameAccount {
    pub email: String,
    pub servers: Vec<GameServer>,
}

/// 某个角色的完整资产（页签 + 头部信息）。
#[derive(Clone, Debug, Default)]
pub struct RoleAssets {
    pub brief: RoleBrief,
    /// 头部一行亮点标签：「满星宝石*1」「传奇时装*1」…
    pub highlights: Vec<String>,
    pub tabs: Vec<AssetTab>,
    /// 底部说明（数据快照时间）。
    pub footnote: String,
    /// 数据来源标记（模拟 / 服务器）。
    pub source: String,
}

// ---------------------------------------------------------------------------
// 图标挑选：全部从 assets 目录里已经落盘的图里挑，保证不会出现空框。
// ---------------------------------------------------------------------------

/// 可用的图标名清单（按资源类别分开，避免「按前缀猜」时互相污染）。
#[derive(Clone, Debug, Default)]
pub struct Names {
    /// `legendgear/` 下的 `职业_部位_编号.png`（含 `shared_` 共享件）。
    pub gear: Vec<String>,
    /// `setgear/` 下的 `套装名_部位.png`。
    pub sets: Vec<String>,
    /// `gems2/` 下的 `0001_名字.png`。
    pub gems: Vec<String>,
    /// `runes/` 下的 `01_名字.png`。
    pub runes: Vec<String>,
    /// `classface/` 下的 `职业_性别_编号.png`。
    pub faces: Vec<String>,
    /// `cbg/` 下的 `子目录/文件名`（外框、货币、宠物…）。
    pub cbg: Vec<String>,
}

impl Names {
    fn has_cbg(&self, f: &str) -> bool {
        self.cbg.iter().any(|n| n == f)
    }
}

#[allow(dead_code)]
fn has(names: &[String], f: &str) -> bool {
    names.iter().any(|n| n == f)
}

/// 在 `names` 里按前缀挑第 `idx` 个，取模循环，保证总有返回。
fn pick_prefix(names: &[String], prefix: &str, idx: usize) -> String {
    let mut got: Vec<&String> = names.iter().filter(|n| n.starts_with(prefix)).collect();
    got.sort();
    if got.is_empty() {
        return String::new();
    }
    got[idx % got.len()].clone()
}

/// 挑一个「职业+部位」的传奇/绿装图标；没有该职业就用 shared_ 兜底。
fn pick_gear(n: &Names, class_code: &str, slot: &str, idx: usize) -> String {
    let f = pick_prefix(&n.gear, &format!("{class_code}_{slot}_"), idx);
    if !f.is_empty() {
        return f;
    }
    let f = pick_prefix(&n.gear, &format!("shared_{slot}_"), idx);
    if !f.is_empty() {
        return f;
    }
    // 首饰/腰带这类部位 legendgear 里没有（只有 头/肩/胸/腿/主手/副手），
    // 改从套装图（`套装名_部位.png`）和藏宝阁库存图里挑。
    let zh = match slot {
        "neck" => Some("项链"),
        "waist" => Some("腰带"),
        "wrist" => Some("手镯"),
        "finger" => Some("戒指"),
        "feet" => Some("鞋"),
        "hand" => Some("手套"),
        _ => None,
    };
    if let Some(zh) = zh {
        let mut got: Vec<&String> = n.sets.iter().filter(|s| s.contains(zh)).collect();
        got.sort();
        if !got.is_empty() {
            return got[idx % got.len()].clone();
        }
        let key = match slot {
            "neck" => "xianglian",
            "waist" => "yaodai",
            "wrist" => "shouzhuo",
            "finger" => "jiezhi",
            _ => "",
        };
        if !key.is_empty() {
            let got: Vec<&String> = n.cbg.iter().filter(|s| s.contains(key)).collect();
            if let Some(f) = got.first() {
                return (*f).clone();
            }
        }
    }
    // 再退一步：任意职业的该部位
    let slot_tail = format!("_{slot}_");
    let mut got: Vec<&String> = n.gear.iter().filter(|s| s.contains(&slot_tail)).collect();
    got.sort();
    if got.is_empty() {
        // 最后：套装件（`套装名_部位.png`）
        let mut got: Vec<&String> = n.sets.iter().filter(|s| s.contains(slot)).collect();
        got.sort();
        return got
            .first()
            .map(|s| (*s).clone())
            .unwrap_or_default();
    }
    got[idx % got.len()].clone()
}

/// 挑一颗传奇宝石图标（`gems2/0001_xxx.png`）。
fn pick_gem(n: &Names, idx: usize) -> String {
    let mut got: Vec<&String> = n.gems.iter().collect();
    got.sort();
    if got.is_empty() {
        return String::new();
    }
    got[idx % got.len()].clone()
}

/// 挑一个符文图标（`01_奥德.png`）。
fn pick_rune(n: &Names, no: i64) -> String {
    let want = format!("{:02}_", no);
    let mut got: Vec<&String> = n.runes.iter().filter(|s| s.starts_with(&want)).collect();
    got.sort();
    got.first().map(|s| (*s).clone()).unwrap_or_default()
}

/// 从图标文件名反推显示名：`0003_凤凰灰烬.png` → `凤凰灰烬`。
fn icon_name(file: &str) -> String {
    let base = file.rsplit('/').next().unwrap_or(file);
    let base = base.trim_end_matches(".png");
    match base.split_once('_') {
        Some((head, tail)) if head.chars().all(|c| c.is_ascii_digit()) => tail.to_string(),
        _ => base.to_string(),
    }
}

/// 符文编号 → 中文名（客户端 1–35 的固定命名）。
pub fn rune_zh_of(no: i64) -> String {
    const RUNES: [&str; 35] = [
        "奥德", "努", "维", "聂", "派", "拉克斯", "欧德", "席", "伊姆", "波", "恩特", "卓", "沃克斯",
        "雷", "艾瑟", "艾提", "厄斯", "希尔", "提尔", "伐", "拉兹", "祖", "非", "欧斯", "勒夫", "丁",
        "松", "科特", "托", "埃斯特", "欧恩", "瑞", "道", "塔特", "拉姆",
    ];
    if no >= 1 && no <= 35 {
        RUNES[(no - 1) as usize].to_string()
    } else {
        format!("符文{no}")
    }
}

/// 稀有度 → 外框图（CBG 的框按颜色区分：橙/紫/金/蓝/绿/灰）。
fn frame_of(rarity: &str) -> &'static str {
    match rarity {
        "橙" | "legend" => "others/gui_img_beibao_pijikuang6.png",
        "紫" | "epic" => "others/gui_img_beibao_pijikuang27.png",
        "金" | "gold" | "gem" => "others/gui_img_beibao_pijikuang5.png",
        "蓝" | "rare" => "others/gui_img_beibao_pijikuang4.png",
        "绿" | "set" => "others/gui_img_beibao_pijikuang7.png",
        _ => "others/gui_img_beibao_pijikuang3.png",
    }
}

fn kv(label: &str, value: &str) -> Kv {
    Kv {
        label: label.into(),
        value: value.into(),
        icon: String::new(),
    }
}

fn kv_icon(label: &str, value: &str, icon: &str) -> Kv {
    Kv {
        label: label.into(),
        value: value.into(),
        icon: icon.into(),
    }
}

// ---------------------------------------------------------------------------
// 模拟数据
// ---------------------------------------------------------------------------

/// 三个模拟服务器（其中第一个是「你自己」所在的区服）。
// ---------------------------------------------------------------------------
// 真实账号（k249）
// ---------------------------------------------------------------------------

/// 用本机 `player.json` 生成账号 / 区服 / 角色列表。
///
/// 只有**一个**角色（本机抓到的那个），区服名用 `hero.server`；
/// 这样「我的资产」头部卡与左侧角色列表显示的就是玩家自己的号，
/// 而不是 `mock_account` 那三个样例角色。
pub fn account_from_player(
    email: &str,
    d: &crate::data::player::PlayerData,
    names: &Names,
) -> GameAccount {
    use crate::data::player::num;

    let class_zh = if d.hero.class_name.as_deref().unwrap_or("").is_empty() {
        d.class_label()
    } else {
        d.hero.class_name.clone().unwrap_or_default()
    };
    let class_code = crate::data::cbg::class_code_of_zh(&class_zh);
    let head = if class_code.is_empty() {
        String::new()
    } else {
        pick_prefix(&names.faces, &format!("{class_code}_m_00"), 1)
    };
    let role_id = d
        .account
        .role_id
        .clone()
        .or_else(|| d.hero.hero_id.clone())
        .unwrap_or_default();
    let name = if d.hero.name.is_empty() {
        "未知角色".to_string()
    } else {
        d.hero.name.clone()
    };
    let level = num(&d.hero.level).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    let paragon = num(&d.hero.paragon_level)
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0);
    let combat = num(&d.hero.combat_rating)
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0);
    // 共鸣度经常抓不到 —— 0 就显示 0，不编。
    let resonance = num(&d.hero.resonance)
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0);

    let brief = RoleBrief {
        id: role_id,
        name,
        class_code,
        class_zh,
        level,
        paragon,
        combat,
        resonance,
        head_icon: head,
    };

    // 区服：优先 account.server（数字），退 hero.server。
    let (sid, sname) = {
        let sv = match &d.account.server {
            Some(serde_json::Value::Number(n)) => n.to_string(),
            Some(serde_json::Value::String(s)) => s.clone(),
            _ => String::new(),
        };
        let hv = match &d.hero.server {
            Some(serde_json::Value::Number(n)) => n.to_string(),
            Some(serde_json::Value::String(s)) => s.clone(),
            _ => String::new(),
        };
        let shown = if !hv.is_empty() { hv } else { sv.clone() };
        let id = shown.parse::<i64>().unwrap_or(0);
        (id, shown)
    };

    GameAccount {
        email: email.to_string(),
        servers: vec![GameServer {
            id: sid,
            name: if sname.is_empty() {
                "本机数据".to_string()
            } else {
                sname
            },
            area: "本机抓取".to_string(),
            roles: vec![brief],
        }],
    }
}

pub fn mock_account(email: &str, names: &Names) -> GameAccount {
    let head = |class_code: &str, idx: usize| -> String {
        let f = pick_prefix(&names.faces, &format!("{class_code}_m_00"), idx + 1);
        if f.is_empty() {
            "gui_img_shizhuang02_f_new_crusader.png".to_string()
        } else {
            f
        }
    };

    let servers = vec![
        GameServer {
            id: 233,
            name: "术士".into(),
            area: "伊西莱克".into(),
            roles: vec![
                RoleBrief {
                    id: "7177890010005".into(),
                    name: "草莓的塔姆".into(),
                    class_code: "bloodknight".into(),
                    class_zh: "狂骑士".into(),
                    level: 60,
                    paragon: 1791,
                    combat: 64554,
                    resonance: 1682,
                    head_icon: head("bloodknight", 0),
                },
                RoleBrief {
                    id: "845134010006".into(),
                    name: "逛逛236".into(),
                    class_code: "necromancer".into(),
                    class_zh: "死灵法师".into(),
                    level: 60,
                    paragon: 2872,
                    combat: 65052,
                    resonance: 2140,
                    head_icon: head("necromancer", 0),
                },
            ],
        },
        GameServer {
            id: 1002,
            name: "维斯特玛".into(),
            area: "亚瑞特".into(),
            roles: vec![RoleBrief {
                id: "9002310010077".into(),
                name: "雪原之息".into(),
                class_code: "sorceress".into(),
                class_zh: "魔法师".into(),
                level: 60,
                paragon: 1204,
                combat: 41230,
                resonance: 960,
                head_icon: head("sorceress", 0),
            }],
        },
        GameServer {
            id: 1003,
            name: "卡尔蒂姆".into(),
            area: "鲁·高因".into(),
            roles: vec![RoleBrief {
                id: "9005520010033".into(),
                name: "无名行者".into(),
                class_code: "monk".into(),
                class_zh: "武僧".into(),
                level: 60,
                paragon: 803,
                combat: 33670,
                resonance: 620,
                head_icon: head("monk", 0),
            }],
        },
    ];

    GameAccount {
        email: email.to_string(),
        servers,
    }
}

/// 由角色摘要生成整套资产页签（模拟数据）。
pub fn mock_assets(brief: &RoleBrief, names: &Names) -> RoleAssets {
    let cls = brief.class_code.as_str();
    let lv_text = format!("{}({})", brief.level, brief.paragon);
    let combat = brief.combat.to_string();
    let reso = brief.resonance.to_string();

    // ---- 角色总览 ----
    let overview = AssetTab {
        name: "角色总览".into(),
        blocks: vec![
            Block::Title("人物信息".into()),
            Block::Kv {
                cols: 2,
                items: vec![
                    kv("职业", &brief.class_zh),
                    kv("等级(巅峰等级)", &lv_text),
                    kv("战斗等级", &combat),
                    kv("共鸣度", &reso),
                ],
            },
            Block::Title("资产信息".into()),
            Block::Kv {
                cols: 2,
                items: vec![
                    kv_icon("金币", "30965448", "prop/gui_img_huobi_jinbi.png"),
                    kv_icon("白金币", "6", "prop/gui_img_huobi_baijinbi.png"),
                    kv_icon("强化不朽钥石", "0", "prop/gui_img_huobi_mijing_key4.png"),
                    kv_icon("闪光强化不朽钥石", "0", "prop/gui_img_huobi_mijing_key2.png"),
                    kv_icon("不朽钥石", "2", "prop/gui_img_huobi_mijing_key1.png"),
                    kv_icon("空灵之羽", "0", "prop/gui_img_item_chibangxilian.png"),
                    kv_icon("宝石结晶", "68", "prop/gui_img_item_chuanqibaoshi_jiejing.png"),
                    kv_icon(
                        "宝石结晶(可交易宝石)",
                        "0",
                        "prop/gui_img_item_chuanqibaoshi_jiejing3.png",
                    ),
                ],
            },
            Block::Title("传奇宝石".into()),
            Block::Kv {
                cols: 2,
                items: vec![
                    kv("五星", "1"),
                    kv("四星", "0"),
                    kv("三星", "3"),
                    kv("二星（最大星级5星）", "2"),
                    kv("二星", "5"),
                    kv("一星", "8"),
                ],
            },
        ],
    };

    // ---- 人物 / 资产（更详细的一页）----
    let person = AssetTab {
        name: "人物/资产".into(),
        blocks: vec![
            Block::Title("人物信息".into()),
            Block::Kv {
                cols: 2,
                items: vec![
                    kv("职业", &brief.class_zh),
                    kv("等级(巅峰等级)", &lv_text),
                    kv("赫拉迪姆遗志", "87/540"),
                    kv("赫拉迪姆图鉴", "162/186"),
                    kv("战斗等级", &combat),
                    kv("共鸣度", &reso),
                    kv("伤害", "33452"),
                    kv("生命", "398322"),
                    kv("护甲", "3856"),
                    kv("破甲", "4482"),
                    kv("控制强度", "2557"),
                    kv("控制抗性", "2840"),
                    kv("所属公会", "凡域"),
                    kv("最高秘境", "930层"),
                    kv("统治周数", "0"),
                    kv("完美统治次数", "0"),
                    kv("月卡到期时间", "有效期截止至: 2026-12-30"),
                    kv("先祖之路等级", "10(截止: 2027.01.14 03:00)"),
                ],
            },
            Block::Title("资产信息".into()),
            Block::Kv {
                cols: 2,
                items: vec![
                    kv_icon("金币", "30965448", "prop/gui_img_huobi_jinbi.png"),
                    kv_icon("白金币", "6", "prop/gui_img_huobi_baijinbi.png"),
                    kv_icon("荣誉", "9928", "prop/gui_img_huobi_rongyu.png"),
                    kv_icon("神殿宝箱钥匙", "171", "prop/gui_img_huobi_wangzhezhixi.png"),
                    kv_icon("宝石碎片", "142", "prop/gui_icon_item_baoshisuipian.png"),
                    kv_icon("渐熄之烬", "320", "prop/gui_img_huobi_fadingember.png"),
                    kv_icon("万用材料", "0", "prop/gui_img_huobi_wanyongcailiao.png"),
                    kv_icon("奥术之尘", "283", "prop/gui_img_huobi_aoshuzhichen.png"),
                    kv_icon("亡者之息", "0", "prop/gui_img_item_sceneitem_9030.png"),
                    kv_icon("薄雾水晶", "170", "prop/gui_img_huobi_bowushuijing.png"),
                    kv_icon("噬月材料", "8987", "prop/gui_img_huobi_wanyongcailiaoq2.png"),
                    kv_icon("噬月之尘", "521", "prop/gui_img_huobi_bowushuijingq2.png"),
                    kv_icon("噬月之息", "3310", "prop/gui_img_huobi_aoshuzhichenq2.png"),
                    kv_icon("噬月水晶", "495", "prop/gui_img_huobi_wangzhezhixiq2.png"),
                    kv_icon("大地珍珠", "9", "prop/gui_img_gem_yellow_5.png"),
                    kv_icon("使魔经验丸", "4730", "prop/gui_icon_item_pet_jingyandan.png"),
                    kv_icon("使魔石", "0", "prop/gui_icon_item_pet_jiejing.png"),
                    kv_icon("空白契约", "0", "prop/gui_img_item_hufu_0005.png"),
                ],
            },
            Block::Note(
                "以下信息为角色寄售时的快照，可能已经变化，以游戏内实际为准。".into(),
            ),
        ],
    };

    // ---- 装备 ----
    // 藏宝阁「身上装备」是 6 部位 × 2 列（左右各一件：主/副手、两个戒指…），
    // 这里按同样顺序给 12 件：头/肩/胸/腿/主手/副手 + 项链/腰带/手镯×2/戒指×2。
    let slots: [(&str, &str, &str); 12] = [
        ("head", "头盔", "橙"),
        ("shoulder", "肩甲", "橙"),
        ("chest", "胸甲", "橙"),
        ("legs", "腿甲", "橙"),
        ("mainhand", "主手", "橙"),
        ("offhand", "副手", "橙"),
        ("neck", "项链", "紫"),
        ("waist", "腰带", "金"),
        ("finger", "戒指", "紫"),
        ("finger", "戒指", "金"),
        ("wrist", "手镯", "绿"),
        ("wrist", "手镯", "绿"),
    ];
    let mut worn: Vec<Cell> = Vec::new();
    let worn_names = [
        "暴食者的哈欠",
        "黄铜之味",
        "心魔与狩猎",
        "智者的鞭策",
        "棘杀囚笼",
        "虚心求知",
        "黑洞的致意",
        "哀泣指环",
        "狂行先锋",
        "故土幻象",
        "梦想家的冲动",
        "失败者的冲动",
    ];
    // 详情里各种颜色的语义（照藏宝阁的 HTML 取色）
    let c_key = Some(0x98_8f_8d); // 词条名（灰）
    let c_val = Some(0x8b_8c_f2); // 数值（蓝紫）
    let c_orange = Some(0xfe_9a_39); // 装备名（橙）
    let c_legend = Some(0xb8_71_57); // 传奇效果正文（褐）
    let c_num = Some(0x47_b3_1a); // 传奇效果里的数字（绿）
    let c_gold = Some(0xc8_a4_26); // 星级
    let c_rock = Some(0xa7_99_73); // 灰金（出处/等级）

    for (i, (slot, zh, rarity)) in slots.iter().enumerate() {
        let icon = pick_gear(names, cls, slot, i * 7 + 3);
        let item = worn_names[i];
        let gem_icon = pick_gem(names, i * 5 + 2);
        let rune_icon = pick_rune(names, (i as i64 % 20) + 1);
        let gem_name = icon_name(&gem_icon);
        let rune_no = (i as i64 % 20) + 1;
        let rune_name = rune_zh_of(rune_no);
        // 部位不同，基础属性也不同（武器给伤害、防具给护甲）
        let (base_label, base_val) = if *slot == "mainhand" || *slot == "offhand" {
            ("基础属性", "+1750 伤害")
        } else {
            ("基础属性", "+1180 护甲")
        };
        worn.push(Cell {
            frame: frame_of(rarity).into(),
            label: item.to_string(),
            icon,
            subs: vec![
                SubIcon {
                    icon: rune_icon.clone(),
                    pos: 2,
                    rel: 0.17,
                },
                SubIcon {
                    icon: gem_icon.clone(),
                    pos: 1,
                    rel: 0.19,
                },
            ],
            title: format!("{item} +30"),
            subtitle: format!("{zh} · 评分 {}", 38000 + i * 217),
            sockets: vec![
                Socket {
                    kind: "传奇".into(),
                    icon: gem_icon,
                    gem: format!("{gem_name}·3级"),
                },
                Socket {
                    kind: "符文".into(),
                    icon: rune_icon,
                    gem: format!("符文：{rune_name}【{rune_no}】"),
                },
            ],
            detail: vec![
                Detail::segs_of("", &[(&format!("{item} +30"), c_orange)]),
                Detail::segs_of("", &[(&format!("评分: {}", 38000 + i * 217), c_rock)]),
                Detail::segs_of(base_label, &[(base_val, c_val)]),
                Detail::segs_of("战斗等级", &[("+3376 战斗等级", c_val)]),
                Detail::segs_of(
                    "加成属性",
                    &[
                        ("+1088 坚韧  +1092 耐力  +1088 力量", c_val),
                    ],
                ),
                Detail::segs_of(
                    "魔法属性",
                    &[
                        ("技能伤害提高 4.0%\n+4.0% 暴击率\n+4.5% 暴击伤害加成率\n", c_val),
                        (&format!("[符文：{rune_name}【{rune_no}】]"), c_val),
                        ("+8.0% 本装备的基础属性\n", c_val),
                        (&format!("[符文：{rune_name}【{rune_no}】]"), c_val),
                        ("移动时受到的伤害降低 3.0%\n", c_val),
                    ],
                ),
                Detail::segs_of(
                    "宝石属性",
                    &[
                        (&format!("{gem_name}·3级"), c_orange),
                        ("【5星】\n", c_gold),
                        ("+300 共鸣度  +72 战斗等级\n", c_val),
                        ("为自己施加增益状态时会获得持续", c_legend),
                        ("6", c_num),
                        ("秒的巨人之力，使你的体型和技能范围变大，冷却时间为", c_legend),
                        ("20", c_num),
                        ("秒。期间你的技能伤害提高", c_legend),
                        ("21%", c_num),
                        ("。", c_legend),
                    ],
                ),
                Detail::segs_of(
                    "传奇属性",
                    &[
                        ("怒涛狂澜的范围提高", c_legend),
                        ("20%", c_num),
                        ("。", c_legend),
                    ],
                ),
                Detail::segs_of("强化属性", &[("+110 耐力  +110 力量", c_val)]),
                Detail::segs_of(
                    "突破属性",
                    &[
                        ("[决心] +2.0% 急速\n[戒律] 击败敌人后移速提高 2.5%\n[铜墙] +1.5% 格挡", c_val),
                    ],
                ),
                Detail::segs_of("等级限制", &[("60(1696)  职业要求：狂骑士", c_rock)]),
            ],
        });
    }
    let spare: Vec<Cell> = (0..4)
        .map(|i| Cell {
            frame: frame_of("橙").into(),
            label: ["恐怖栖巢", "亡友之志", "凄鸣振翅", "惊变深渊"][i].into(),
            icon: pick_gear(names, cls, "head", i * 3 + 11),
            subs: Vec::new(),
            title: ["恐怖栖巢", "亡友之志", "凄鸣振翅", "惊变深渊"][i].into(),
            subtitle: "橙装 · 未穿戴".into(),
            sockets: Vec::new(),
            detail: vec![
                Detail::segs_of("", &[(["恐怖栖巢", "亡友之志", "凄鸣振翅", "惊变深渊"][i], c_orange)]),
                Detail::segs_of("战斗等级", &[("+3100 战斗等级", c_val)]),
                Detail::segs_of("传奇属性", &[("（备用装备，未穿戴）", c_rock)]),
            ],
        })
        .collect();

    let equip = AssetTab {
        name: "装备".into(),
        blocks: vec![Block::Tabs(vec![
            AssetTab {
                name: "背包".into(),
                blocks: vec![
                    Block::Title("身上装备".into()),
                    Block::Icons {
                        items: worn,
                        cols: 4,
                        tall: true,
                    },
                    Block::Title("未穿戴橙装".into()),
                    Block::Icons {
                        items: spare,
                        cols: 4,
                        tall: true,
                    },
                    Block::Title("未穿戴绿装".into()),
                    Block::Empty,
                    Block::Title("5阶护身符".into()),
                    Block::Empty,
                    Block::Title("战利品".into()),
                    Block::Icons {
                        items: (0..4)
                            .map(|i| Cell {
                                frame: frame_of("金").into(),
                                label: ["歌利亚之足", "万噬之狱巨爪", "夜裔雷巫心脏", "歌利亚之颅"]
                                    [i]
                                    .into(),
                                icon: pick_gear(names, "shared", "mainhand", i * 13 + 5),
                                subs: Vec::new(),
                                title: ["歌利亚之足", "万噬之狱巨爪", "夜裔雷巫心脏", "歌利亚之颅"][i].into(),
                                subtitle: "战利品".into(),
                                sockets: Vec::new(),
                                detail: vec![Detail::new(
                                    "战利品",
                                    ["歌利亚之足", "万噬之狱巨爪", "夜裔雷巫心脏", "歌利亚之颅"][i],
                                    3,
                                )],
                            })
                            .collect(),
                        cols: 4,
                        tall: true,
                    },
                ],
            },
            AssetTab {
                name: "仓库".into(),
                blocks: vec![
                    Block::Title("仓库".into()),
                    Block::Icons {
                        items: (0..8)
                            .map(|i| Cell {
                                frame: frame_of(if i % 3 == 0 { "橙" } else { "绿" }).into(),
                                label: format!("仓库物品 {}", i + 1),
                                icon: pick_gear(names, cls, ["head", "chest", "legs", "mainhand"][i % 4], i * 9 + 2),
                                subs: Vec::new(),
                                title: format!("仓库物品 {}", i + 1),
                                subtitle: "仓库".into(),
                                sockets: Vec::new(),
                                detail: vec![Detail::new("仓库", "（模拟数据）", 0)],
                            })
                            .collect(),
                        cols: 4,
                        tall: true,
                    },
                ],
            },
        ])],
    };

    // ---- 宝石 ----
    let gem_rows = ["五星", "四星", "三星", "二星（最大星级5星）", "二星", "一星"];
    let mut gem_blocks: Vec<Block> = vec![Block::Note(
        "以下仅包含翅膀觉醒、背包及仓库中的宝石".into(),
    )];
    for (tier, name) in gem_rows.iter().enumerate() {
        let n = [1usize, 0, 3, 2, 5, 8][tier];
        gem_blocks.push(Block::Title((*name).into()));
        if n == 0 {
            gem_blocks.push(Block::Empty);
            continue;
        }
        gem_blocks.push(Block::Icons {
            items: (0..n)
                .map(|i| {
                    let icon = pick_gem(names, tier * 9 + i);
                    // 文件名形如 `0003_凤凰灰烬.png`，取走编号就是宝石名
                    let gem_name = icon
                        .split_once('_')
                        .map(|(_, n)| n.trim_end_matches(".png").to_string())
                        .unwrap_or_else(|| format!("传奇宝石{}", i + 1));
                    let stars = 5 - tier.min(4);
                    Cell {
                        frame: frame_of("橙").into(),
                        label: gem_name.clone(),
                        icon,
                        subs: Vec::new(),
                        title: format!("{gem_name}·1级【{stars}星】"),
                        subtitle: format!("传奇宝石 · {stars}星"),
                        sockets: Vec::new(),
                        detail: vec![
                            Detail::new(
                                "名称",
                                &format!("{gem_name}·1级【{stars}星】"),
                                2,
                            ),
                            Detail::new("共鸣度", "+30", 4),
                            Detail::new("战斗等级", "+12", 4),
                            Detail::new(
                                "传奇词条",
                                "受到攻击时生成持续 6 秒的护盾，冷却 20 秒。",
                                1,
                            ),
                            Detail::new("升级能量", "本体消耗宝石结晶：125", 0),
                        ],
                    }
                })
                .collect(),
            cols: 3,
            tall: false,
        });
    }
    let gem = AssetTab {
        name: "宝石".into(),
        blocks: vec![Block::Tabs(vec![
            AssetTab {
                name: "传奇宝石".into(),
                blocks: gem_blocks,
            },
            AssetTab {
                name: "普通宝石".into(),
                blocks: vec![
                    Block::Title("普通宝石".into()),
                    Block::Icons {
                        items: (0..6)
                            .map(|i| Cell {
                                frame: frame_of("金").into(),
                                label: ["红宝石", "蓝宝石", "黄宝石", "紫水晶", "绿宝石", "血石"]
                                    [i]
                                    .into(),
                                icon: pick_prefix(&names.cbg, "prop/gui_img_gem_", i),
                                subs: Vec::new(),
                                title: ["红宝石", "蓝宝石", "黄宝石", "紫水晶", "绿宝石", "血石"][i].into(),
                                subtitle: "普通宝石".into(),
                                sockets: Vec::new(),
                                detail: vec![Detail::new(
                                    "普通宝石",
                                    ["红宝石", "蓝宝石", "黄宝石", "紫水晶", "绿宝石", "血石"][i],
                                    3,
                                )],
                            })
                            .collect(),
                        cols: 3,
                        tall: true,
                    },
                ],
            },
        ])],
    };

    // ---- 符文 ----
    let rune_nos = [28i64, 25, 24, 21, 20, 19, 18, 17, 15, 14, 12, 11, 9, 8, 7, 6, 5, 4, 1];
    let rune_names = [
        "科特", "勒夫", "欧斯", "拉兹", "伐", "提尔", "希尔", "厄斯", "艾瑟", "雷", "卓", "恩特",
        "伊姆", "席", "欧德", "拉克斯", "派", "聂", "奥德",
    ];
    let rune = AssetTab {
        name: "符文".into(),
        blocks: vec![Block::Icons {
            items: rune_nos
                .iter()
                .enumerate()
                .map(|(i, no)| Cell {
                    frame: frame_of(if *no >= 17 { "橙" } else if *no >= 10 { "蓝" } else { "灰" }).into(),
                    label: format!("{}【{}】", rune_names[i], no),
                    icon: pick_rune(names, *no),
                    subs: Vec::new(),
                    title: format!("符文：{}【{}】", rune_names[i], no),
                    subtitle: "符文".into(),
                    sockets: Vec::new(),
                    detail: vec![
                        Detail::new("符文", &format!("{}【{}】", rune_names[i], no), 2),
                        Detail::new("镶嵌", "只有传奇装备可以镶嵌符文，可自由更换拆卸。", 1),
                        Detail::new("鉴定", "鉴定后随机获得突破属性，会覆盖装备已有突破属性。", 0),
                    ],
                })
                .collect(),
            cols: 6,
            tall: false,
        }],
    };

    // ---- 时装 ----
    // 时装图统一从藏宝阁 CDN 抓的 `cbg/shizhuang/` 取。
    // （早期的 `assets/icons/` 里也有几张 shizhuang 图，但都是解码失败的
    //  横向断层残片，该目录已在 2026-12-21 整体删除。）
    let fashion_icons: Vec<String> = names
        .cbg
        .iter()
        .filter(|n| n.starts_with("shizhuang/"))
        .cloned()
        .collect();
    let fashion_at = |idx: usize| -> String {
        if fashion_icons.is_empty() {
            String::new()
        } else {
            fashion_icons[idx % fashion_icons.len()].clone()
        }
    };
    let fashion = AssetTab {
        name: "时装".into(),
        blocks: vec![Block::Tabs(vec![AssetTab {
            name: "时装".into(),
            blocks: vec![
                Block::Title("已拥有时装".into()),
                Block::Icons {
                    items: (0..fashion_icons.len().max(1))
                        .map(|i| Cell {
                            frame: frame_of("紫").into(),
                            label: ["暗影披风", "血色黎明", "霜寒之息", "烈焰之心", "荒野旅人", "王庭盛宴"]
                                [i % 6]
                                .into(),
                            icon: fashion_at(i),
                            subs: Vec::new(),
                            title: ["暗影披风", "血色黎明", "霜寒之息", "烈焰之心", "荒野旅人", "王庭盛宴"][i % 6].into(),
                            subtitle: "时装".into(),
                            sockets: Vec::new(),
                            detail: vec![Detail::new(
                                "时装",
                                ["暗影披风", "血色黎明", "霜寒之息", "烈焰之心", "荒野旅人", "王庭盛宴"][i % 6],
                                3,
                            )],
                        })
                        .collect(),
                    cols: 3,
                    tall: true,
                },
            ],
        }])],
    };

    // ---- 精华 ----
    // 藏宝阁用的是 `essence/gui_img_<职业>_<部位>_t07_00X_jinghua.png`。
    let essence_icons: Vec<String> = names
        .cbg
        .iter()
        .filter(|n| n.starts_with("essence/"))
        .cloned()
        .collect();
    let essence_at = |idx: usize| -> String {
        if essence_icons.is_empty() {
            pick_gear(names, cls, "head", idx)
        } else {
            essence_icons[idx % essence_icons.len()].clone()
        }
    };
    let essence = AssetTab {
        name: "精华".into(),
        blocks: vec![Block::Tabs(vec![AssetTab {
            name: "精华".into(),
            blocks: vec![
                Block::Title("已收集精华".into()),
                Block::Icons {
                    items: (0..essence_icons.len().max(6).min(8))
                        .map(|i| {
                            let names6 = [
                                "撕裂之刃精华",
                                "霜寒之心精华",
                                "雷霆之怒精华",
                                "暗影之握精华",
                                "烈阳之息精华",
                                "腐化之触精华",
                                "猩红之潮精华",
                                "虚空回响精华",
                            ];
                            let n = names6[i % names6.len()];
                            Cell {
                                frame: frame_of("金").into(),
                                label: n.into(),
                                icon: essence_at(i),
                                subs: Vec::new(),
                                title: n.into(),
                                subtitle: "精华".into(),
                                sockets: Vec::new(),
                                detail: vec![
                                    Detail::new("精华", n, 2),
                                    Detail::new("来源", "精华秘境 / 世界事件（模拟数据）", 0),
                                ],
                            }
                        })
                        .collect(),
                    cols: 4,
                    tall: true,
                },
            ],
        }])],
    };

    // ---- 物品 ----
    let items = AssetTab {
        name: "物品".into(),
        blocks: vec![Block::Icons {
            items: (0..8)
                .map(|i| Cell {
                    frame: frame_of("蓝").into(),
                    label: ["强化石", "血岩碎片", "秘境钥石", "回城卷轴", "经验丹", "荣誉徽章", "宝箱", "契约"][i]
                        .into(),
                    icon: pick_prefix(&names.cbg, "prop/gui_", i * 3),
                    subs: Vec::new(),
                    title: ["强化石", "血岩碎片", "秘境钥石", "回城卷轴", "经验丹", "荣誉徽章", "宝箱", "契约"][i].into(),
                    subtitle: "物品".into(),
                    sockets: Vec::new(),
                    detail: vec![Detail::new(
                        "物品",
                        ["强化石", "血岩碎片", "秘境钥石", "回城卷轴", "经验丹", "荣誉徽章", "宝箱", "契约"][i],
                        1,
                    )],
                })
                .collect(),
            cols: 4,
            tall: true,
        }],
    };

    // ---- 使魔 ----
    let pet = AssetTab {
        name: "使魔".into(),
        blocks: vec![
            Block::Title("使魔".into()),
            Block::Icons {
                items: (0..2)
                    .map(|i| Cell {
                        frame: frame_of("绿").into(),
                        label: ["潮汐幻影", "幼年哥布林（外观）"][i].into(),
                        icon: pick_prefix(&names.cbg, "pet/gui_img_pet", i),
                        subs: Vec::new(),
                        title: ["潮汐幻影", "幼年哥布林（外观）"][i].into(),
                        subtitle: "使魔".into(),
                        sockets: Vec::new(),
                        detail: vec![
                            Detail::new("使魔", ["潮汐幻影", "幼年哥布林（外观）"][i], 2),
                            Detail::new("等级", "60", 4),
                            Detail::new("技能", "每隔 12 秒召唤水元素协助作战。", 1),
                        ],
                    })
                    .collect(),
                cols: 3,
                tall: true,
            },
        ],
    };

    RoleAssets {
        brief: brief.clone(),
        highlights: vec![
            "满星宝石*1".into(),
            "传奇时装*1".into(),
            "觉醒装备*2".into(),
            "时装套数*12".into(),
        ],
        tabs: vec![
            overview, person, equip, pet, gem, rune, fashion, essence, items,
        ],
        footnote: "模拟数据：结构与藏宝阁角色资产页一致，登录并接入服务器后替换为真实数据。"
            .into(),
        source: "mock".into(),
    }
}

// ---------------------------------------------------------------------------
// 真实玩家资产（k249）
// ---------------------------------------------------------------------------

/// 用**本机抓到的真实角色数据**（`data/player.json`）生成整套资产页。
///
/// 这是 k249 的修法：此前「我的资产」永远调 `mock_assets()`，
/// 展示的是写死的样例角色（草莓的塔姆 / 逛逛236 / 雪原之息）与假数值，
/// 用户看到的自然是「没更新为玩家的数据」。
///
/// 与 mock 的差别：
/// * 角色名 / 职业 / 等级 / 巅峰 / 战斗等级 / 区服 / role_id 全部来自 `hero`；
/// * 资产（金币等）没有的字段就**明说缺失**，不填假数字；
/// * 属性取 `core_stats` + `live_attrs`；
/// * 装备 / 宝石 / 材料计数取 `items` / `gems` / `slots` / `*_total`；
/// * 页签保持与 mock 相同的顺序，`tab_idx` 等自检参数不用改。
pub fn real_assets(
    brief: &RoleBrief,
    d: &crate::data::player::PlayerData,
    names: &Names,
) -> RoleAssets {
    use crate::data::player::num;

    let cls = brief.class_code.as_str();
    let lv_text = format!("{}({})", brief.level, brief.paragon);
    let combat = brief.combat.to_string();
    let dash = "—".to_string();

    // ---------- 角色总览 ----------
    let mut overview_blocks: Vec<Block> = vec![
        Block::Title("人物信息".into()),
        Block::Kv {
            cols: 2,
            items: vec![
                kv("角色名", &brief.name),
                kv("职业", &brief.class_zh),
                kv("等级(巅峰等级)", &lv_text),
                kv("战斗等级", &combat),
                kv("区服", &server_text(d)),
                kv("角色 ID", &brief.id),
            ],
        },
    ];

    // 真实属性：core_stats 有就列出来，没有就明说。
    overview_blocks.push(Block::Title("属性（本机抓取）".into()));
    if d.core_stats.is_empty() {
        overview_blocks.push(Block::Note(
            "player.json 里没有 core_stats —— 需要先跑 di-re 的属性抓取。".into(),
        ));
    } else {
        overview_blocks.push(Block::Kv {
            cols: 2,
            items: d
                .core_stats
                .iter()
                .map(|s| kv(&s.name, &s.value))
                .collect(),
        });
    }

    // 资产：只有明确抓到的才写数值，其余标「未抓取」。
    overview_blocks.push(Block::Title("资产信息".into()));
    let mut asset_rows = vec![
        kv("金币", &opt_num_json(&d.hero.gold)),
        kv("白金币", &opt_num_json(&d.hero.platinum)),
        kv("永恒石", &opt_num_json(&d.hero.eternal_orb)),
    ];
    asset_rows.push(kv_icon("装备件数", &d.item_total.to_string(), ""));
    asset_rows.push(kv_icon("宝石件数", &d.gem_total.to_string(), ""));
    asset_rows.push(kv_icon("属性条数", &d.stat_total.to_string(), ""));
    overview_blocks.push(Block::Kv {
        cols: 2,
        items: asset_rows,
    });
    overview_blocks.push(Block::Note(format!(
        "数据来源：{} · 快照时间 {}",
        if d.sources.is_empty() {
            "player.json".to_string()
        } else {
            d.sources.join(" + ")
        },
        if d.generated_at.is_empty() {
            "未知".to_string()
        } else {
            d.generated_at.clone()
        }
    )));

    let overview = AssetTab {
        name: "角色总览".into(),
        blocks: overview_blocks,
    };

    // ---------- 人物 / 资产（更细的一页）----------
    let mut person_items: Vec<Kv> = Vec::new();
    person_items.push(kv("职业", &brief.class_zh));
    person_items.push(kv("等级(巅峰等级)", &lv_text));
    person_items.push(kv("战斗等级", &combat));
    if let Some(v) = num(&d.hero.life) {
        person_items.push(kv("生命", &v));
    }
    if let Some(v) = num(&d.hero.damage) {
        person_items.push(kv("伤害", &v));
    }
    if let Some(v) = num(&d.hero.armor) {
        person_items.push(kv("护甲", &v));
    }
    for s in &d.core_stats {
        if !person_items.iter().any(|k| k.label == s.name) {
            person_items.push(kv(&s.name, &s.value));
        }
    }
    let person = AssetTab {
        name: "人物/资产".into(),
        blocks: vec![
            Block::Title("人物信息".into()),
            Block::Kv {
                cols: 2,
                items: person_items,
            },
            Block::Title("背包分类（真实计数）".into()),
            if d.slots.is_empty() {
                Block::Note("player.json 里没有 slots 计数。".into())
            } else {
                Block::Kv {
                    cols: 2,
                    items: d
                        .slots
                        .iter()
                        .map(|s| kv(&s.slot, &s.n.to_string()))
                        .collect(),
                }
            },
        ],
    };

    // ---------- 装备（真实 items）----------
    let n_worn = d.items.len().min(8);
    let worn: Vec<Cell> = d.items.iter().take(n_worn).map(|it| item_cell(it, names, cls)).collect();
    let rest: Vec<Cell> = d
        .items
        .iter()
        .skip(n_worn)
        .map(|it| item_cell(it, names, cls))
        .collect();
    let equip_blocks = if d.items.is_empty() {
        vec![
            Block::Title("身上装备".into()),
            Block::Note("player.json 里没有 items。".into()),
        ]
    } else {
        vec![
            Block::Title("身上装备".into()),
            Block::Icons {
                items: worn,
                cols: 4,
                tall: true,
            },
            Block::Title(format!("背包与仓库（共 {} 件）", d.items.len())),
            if rest.is_empty() {
                Block::Empty
            } else {
                Block::Icons {
                    items: rest,
                    cols: 6,
                    tall: true,
                }
            },
        ]
    };
    let equip = AssetTab {
        name: "装备".into(),
        blocks: vec![Block::Tabs(vec![AssetTab {
            name: "背包".into(),
            blocks: equip_blocks,
        }])],
    };

    // ---------- 宝石（真实 gems）----------
    // 按星级分桶，和游戏里一致。
    let mut gem_blocks: Vec<Block> =
        vec![Block::Note("按星级分组，数字为本机抓到的实际持有数。".into())];
    for stars in (1..=5).rev() {
        let got: Vec<&crate::data::player::Gem> = d
            .gems
            .iter()
            .filter(|g| num(&g.stars).and_then(|s| s.parse::<i64>().ok()) == Some(stars))
            .collect();
        gem_blocks.push(Block::Title(format!("{stars} 星")));
        if got.is_empty() {
            gem_blocks.push(Block::Empty);
            continue;
        }
        gem_blocks.push(Block::Icons {
            items: got.iter().map(|g| gem_cell(g, names)).collect(),
            cols: 3,
            tall: false,
        });
    }
    let gem = AssetTab {
        name: "宝石".into(),
        blocks: vec![Block::Tabs(vec![AssetTab {
            name: "传奇宝石".into(),
            blocks: gem_blocks,
        }])],
    };

    // ---------- 符文 ----------
    // player.json 目前不导出符文持有明细；这里给真实规则 + 明确说明，
    // 不编造「持有 19 个符文」这种数字。
    let rune = AssetTab {
        name: "符文".into(),
        blocks: vec![
            Block::Title("符文".into()),
            Block::Note(
                "player.json 目前不含符文持有明细（导出器未抓背包符文堆叠）。\n\
                 规则：只有传奇装备可以镶嵌符文；符文鉴定后随机获得属性，\n\
                 会覆盖装备原有的突破属性。"
                    .into(),
            ),
            Block::Title("全符文图鉴".into()),
            Block::Icons {
                items: (1..=35i64)
                    .map(|no| rune_cell(no, names))
                    .collect(),
                cols: 6,
                tall: false,
            },
        ],
    };

    // ---------- 使魔 / 时装 / 精华 ----------
    // player.json 没有这三块明细，统一给「未抓取」说明 + 空态，
    // 而不是像 mock 那样填「潮汐幻影 / 幼年哥布林」。
    let pet = AssetTab {
        name: "使魔".into(),
        blocks: vec![
            Block::Title("使魔".into()),
            Block::Note("player.json 不含使魔数据（导出器未抓）。".into()),
            Block::Empty,
        ],
    };
    let fashion = AssetTab {
        name: "时装".into(),
        blocks: vec![
            Block::Title("已拥有时装".into()),
            Block::Note("player.json 不含时装数据（导出器未抓）。".into()),
            Block::Empty,
        ],
    };
    let essence = AssetTab {
        name: "精华".into(),
        blocks: vec![
            Block::Title("已收集精华".into()),
            Block::Note("player.json 不含精华数据（导出器未抓）。".into()),
            Block::Empty,
        ],
    };

    // ---------- 物品 ----------
    let mut items_blocks: Vec<Block> = Vec::new();
    if d.items.is_empty() {
        items_blocks.push(Block::Note("player.json 里没有 items。".into()));
    } else {
        items_blocks.push(Block::Kv {
            cols: 2,
            items: vec![
                kv("物品总数", &d.item_total.to_string()),
                kv("属性总数", &d.stat_total.to_string()),
                kv("宝石总数", &d.gem_total.to_string()),
                kv("本次导出物品", &d.items.len().to_string()),
            ],
        });
        items_blocks.push(Block::Title("物品清单".into()));
        items_blocks.push(Block::Kv {
            cols: 2,
            items: d
                .items
                .iter()
                .map(|it| {
                    let lv = num(&it.item_level).unwrap_or_default();
                    kv(
                        &it.name.clone().unwrap_or_else(|| "未命名".into()),
                        &format!("Lv{}", if lv.is_empty() { "?".into() } else { lv }),
                    )
                })
                .collect(),
        });
    }
    let items = AssetTab {
        name: "物品".into(),
        blocks: items_blocks,
    };

    // ---------- 角色页（k193：多角色 / 多区服，读 data/roles.json）----------
    //
    // 与其它页签不同，这一页**不强依赖 player.json**：它读的是「角色快照」，
    // 由用户点「刷新角色列表」时临时注入游戏取得，之后完全离线可用。
    let roles_tab = {
        let mut rb: Vec<Block> = Vec::new();
        match crate::data::roles::load() {
            None => {
                rb.push(Block::Title("角色列表".into()));
                rb.push(Block::Note(
                    "还没有角色快照。点「刷新角色列表」会临时读一次运行中的游戏（要求停在选人界面），\
                     拿到后存进 data/roles.json，之后本页可完全离线使用。"
                        .into(),
                ));
                rb.push(Block::Empty);
            }
            Some(snap) if snap.is_empty() => {
                rb.push(Block::Title("角色列表".into()));
                rb.push(Block::Note("快照是空的，刷新时可能不在选人界面。".into()));
                rb.push(Block::Empty);
                let _ = rb;
            }
            Some(snap) => {
                rb.push(Block::Title(format!("角色（共 {} 个）", snap.roles.len())));
                for (sid, sname, list) in snap.grouped() {
                    let n = snap.count_in_server(sid);
                    let items: Vec<Cell> = list
                        .iter()
                        .map(|r| Cell {
                            frame: frame_of("橙").into(),
                            label: r.name.clone(),
                            icon: String::new(),
                            subs: Vec::new(),
                            title: r.name.clone(),
                            subtitle: format!("{} Lv{}", r.career_name(), r.lv),
                            sockets: Vec::new(),
                            detail: vec![
                                Detail::new("角色", &r.name, 4),
                                Detail::new("职业", r.career_name(), 2),
                                Detail::new("等级", &r.lv.to_string(), 4),
                                Detail::new("觉醒", &r.god_lv.to_string(), 3),
                                Detail::new("区服", &format!("{}（{}）", sname, sid), 1),
                                Detail::new("角色ID", &r.avatar_id, 0),
                            ],
                        })
                        .collect();
                    rb.push(Block::Title(format!("{} · {} 个角色", sname, n)));
                    rb.push(Block::Icons {
                        items,
                        cols: 4,
                        tall: true,
                    });
                }
                rb.push(Block::Note(format!(
                    "快照时间：{}",
                    if snap.captured_at.is_empty() {
                        "未知"
                    } else {
                        &snap.captured_at
                    }
                )));
            }
        }
        AssetTab {
            name: "角色".into(),
            blocks: rb,
        }
    };

    // ---------- 头部亮点（用真实数字拼，不写死）----------
    let mut highlights: Vec<String> = Vec::new();
    let five_star = d
        .gems
        .iter()
        .filter(|g| num(&g.stars).and_then(|s| s.parse::<i64>().ok()) == Some(5))
        .count();
    if five_star > 0 {
        highlights.push(format!("满星宝石*{five_star}"));
    }
    highlights.push(format!("装备*{}", d.item_total));
    highlights.push(format!("宝石*{}", d.gem_total));

    RoleAssets {
        brief: brief.clone(),
        highlights,
        tabs: vec![
            overview, roles_tab, person, equip, gem, rune, pet, fashion, essence, items,
        ],
        footnote: format!(
            "真实数据：{} · 快照 {} · 角色 {}。\n\
             缺失的字段（金币/白金币/使魔/时装/精华）是 player.json 本身没导出，\n\
             不是显示问题；补抓后这里会自动出现。",
            if d.sources.is_empty() {
                "player.json".to_string()
            } else {
                d.sources.join(" + ")
            },
            if d.generated_at.is_empty() {
                "未知".into()
            } else {
                d.generated_at.clone()
            },
            brief.name
        ),
        source: "player.json".into(),
    }
}

/// 区服展示：`account.server` 可能是数字也可能是字符串。
fn server_text(d: &crate::data::player::PlayerData) -> String {
    // `account.server` 是账号库的 hostnum（如 700101），`hero.server` 才是
    // 玩家看到的区服号（如 10003）。两处都显示会自相矛盾，统一优先 hero。
    let pick = |v: &Option<serde_json::Value>| -> String {
        match v {
            Some(serde_json::Value::Number(n)) => n.to_string(),
            Some(serde_json::Value::String(s)) => s.clone(),
            _ => String::new(),
        }
    };
    let h = pick(&d.hero.server);
    if !h.is_empty() {
        return h;
    }
    let a = pick(&d.account.server);
    if a.is_empty() { "—".to_string() } else { a }
}

/// `Option<Value>` → 展示串（没有就写「未抓取」）。
fn opt_num_json(v: &Option<serde_json::Value>) -> String {
    match v {
        Some(serde_json::Value::Number(n)) => n.to_string(),
        Some(serde_json::Value::String(s)) if !s.is_empty() => s.clone(),
        _ => "未抓取".to_string(),
    }
}

/// 一件真实装备 → 图标格子。
fn item_cell(it: &crate::data::player::Item, names: &Names, cls: &str) -> Cell {
    use crate::data::player::num;
    let name = it.name.clone().unwrap_or_else(|| "未命名装备".into());
    // 装备模板 id 在 legendgear 索引里不一定有，按部位兜底。
    let icon = pick_gear(names, cls, slot_code_of(&name), 7);
    let lv = num(&it.item_level).unwrap_or_default();
    let id_text = match &it.item_id {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    Cell {
        frame: frame_of("橙").into(),
        label: name.clone(),
        icon,
        subs: Vec::new(),
        title: name.clone(),
        subtitle: if lv.is_empty() {
            "装备".into()
        } else {
            format!("装备 · 物品等级 {lv}")
        },
        sockets: Vec::new(),
        detail: vec![
            Detail::new("名称", &name, 2),
            Detail::new(
                "物品等级",
                &if lv.is_empty() { "—".into() } else { lv },
                4,
            ),
            Detail::new(
                "模板 ID",
                &if id_text.is_empty() { "—".into() } else { id_text },
                0,
            ),
            Detail::new(
                "位置",
                it.slot.as_deref().unwrap_or("—"),
                0,
            ),
        ],
    }
}

/// 从中文装备名猜部位代码（`legendgear` 的文件名需要它）。
///
/// 只是为了挑一张「同部位」的本地图标；猜不出就用空串，`pick_gear` 会兜底。
fn slot_code_of(name: &str) -> &'static str {
    const MAP: &[(&str, &str)] = &[
        ("头盔", "head"),
        ("王冠", "head"),
        ("兜帽", "head"),
        ("肩甲", "shoulder"),
        ("护肩", "shoulder"),
        ("胸甲", "chest"),
        ("战甲", "chest"),
        ("长袍", "chest"),
        ("护腿", "legs"),
        ("长裤", "legs"),
        ("手套", "hands"),
        ("护手", "hands"),
        ("腰带", "waist"),
        ("长靴", "feet"),
        ("靴", "feet"),
        ("项链", "neck"),
        ("戒指", "finger"),
        ("护腕", "wrist"),
        ("手镯", "wrist"),
        ("法杖", "mainhand"),
        ("魔杖", "mainhand"),
        ("长剑", "mainhand"),
        ("短斧", "mainhand"),
        ("巨斧", "mainhand"),
        ("镰刀", "mainhand"),
        ("盾", "offhand"),
        ("法珠", "offhand"),
        ("法球", "offhand"),
    ];
    for (k, v) in MAP {
        if name.contains(k) {
            return v;
        }
    }
    ""
}

/// 一颗真实传奇宝石 → 图标格子。
fn gem_cell(g: &crate::data::player::Gem, names: &Names) -> Cell {
    use crate::data::player::num;
    let name = g.name.clone().unwrap_or_else(|| "未知宝石".into());
    let stars = num(&g.stars).unwrap_or_default();
    let rank = num(&g.rank).unwrap_or_default();
    // gems2 里的文件名是 `0104_凤凰灰烬.png`，按名字匹配最稳。
    let icon = names
        .gems
        .iter()
        .find(|f| f.contains(&name))
        .cloned()
        .unwrap_or_else(|| pick_gem(names, 0));
    Cell {
        frame: frame_of("金").into(),
        label: name.clone(),
        icon,
        subs: Vec::new(),
        title: if rank.is_empty() {
            name.clone()
        } else {
            format!("{name}·{rank}级")
        },
        subtitle: if stars.is_empty() {
            "传奇宝石".into()
        } else {
            format!("传奇宝石 · {stars}星")
        },
        sockets: Vec::new(),
        detail: vec![
            Detail::new("名称", &name, 2),
            Detail::new("星级", &if stars.is_empty() { "—".into() } else { stars }, 6),
            Detail::new("等级", &if rank.is_empty() { "—".into() } else { rank }, 4),
        ],
    }
}

/// 一个符文 → 图标格子（名字用客户端固定的 1–35 命名）。
fn rune_cell(no: i64, names: &Names) -> Cell {
    let name = rune_zh_of(no);
    Cell {
        frame: frame_of(if no >= 21 {
            "橙"
        } else if no >= 16 {
            "金"
        } else if no >= 11 {
            "蓝"
        } else {
            "灰"
        })
        .into(),
        label: format!("{name}【{no}】"),
        icon: pick_rune(names, no),
        subs: Vec::new(),
        title: format!("符文：{name}【{no}】"),
        subtitle: "符文".into(),
        sockets: Vec::new(),
        detail: vec![
            Detail::new("符文", &format!("{name}【{no}】"), 2),
            Detail::new("镶嵌", "只有传奇装备可以镶嵌符文，可自由更换拆卸。", 1),
            Detail::new("鉴定", "鉴定后随机获得符文属性，会覆盖装备已有突破属性。", 0),
        ],
    }
}
