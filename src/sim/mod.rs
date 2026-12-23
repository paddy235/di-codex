//! 木桩训练场 —— 伤害模拟引擎（PvP / PvE 双场景）。
//!
//! **2026-12-19 新增**：`formula` 子模块 —— 从客户端 `formula.py` 逆向还原的
//! 完整伤害公式引擎（双类增伤 A/M、护甲穿透、暴击双套字段、CD 驱动攻速）。
//! 老的 `simulate` 保留做对比，新界面请用 `formula::simulate`。
//!
//! # 数据来源（不臆造）
//!
//! 所有「实测」输入都来自 `hero.db` 的 `hero_stat` 表快照：
//!
//! | 字段 | 值（死灵法师 逛逛236 / 60 级 / 巅峰 2872）| 用途 |
//! |---|---|---|
//! | `damage` | 36810.088 | 面板伤害，公式起点 |
//! | `criRateA` | 4.0% | **PvE** 暴击率 |
//! | `pvpCriRateA` | 30.0% | **PvP** 暴击率 |
//! | `pvpCriHurtAdditionRate` | 48.5% | **PvP** 暴击伤害加成 |
//! | `hurtIncreaseA` | 9.5% | 增伤 |
//! | `armor` / `rendArmor` | 5204.1 / 5598.1 | 护甲穿透 |
//!
//! 客户端里 **PvP 与 PvE 的暴击口径是分开的两套字段**，这就是本模拟器
//! 区分两种场景的依据 —— 不是自己编的开关。
//!
//! # 公式（每一项都标了来源）
//!
//! ```text
//! 单次命中 = damage × 技能系数 × (1 + 增伤) × 暴击期望 × (1 − 目标减伤)
//! 暴击期望 = 1 + 暴击率 × 暴击伤害            ← PvP/PvE 用各自的暴击率
//! PvP 额外：×(1 − PvP 减伤)                  ← 对方玩家的韧性减免
//! 秒伤     = 普攻 DPS + Σ 技能 DPS
//! ```
//!
//! `[假设]` 的项：基础暴伤、PvP 韧性减免、技能覆盖率 —— 游戏未在
//! 客户端表里给出单一常量，界面全部可调，并明确标出。

pub mod formula;
pub mod skills;
pub mod calibration;

/// 数值来源，界面按此上色。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Src {
    /// 客户端 / 数据库里的真实字段
    Measured,
    /// 由实测字段组合推导
    Derived,
    /// 游戏未公开，工具给的可调默认值
    Assumed,
}

impl Src {
    pub fn tag(self) -> &'static str {
        match self {
            Src::Measured => "实测",
            Src::Derived => "推导",
            Src::Assumed => "假设",
        }
    }
}

/// 模拟场景。对应客户端里两套独立的暴击字段。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scenario {
    /// PvE：打怪物（含木桩）。暴击率用 `criRateA`。
    Pve,
    /// PvP：打玩家。暴击率用 `pvpCriRateA`，另吃 PvP 韧性减免。
    Pvp,
}

impl Scenario {
    pub fn name(self) -> &'static str {
        match self {
            Scenario::Pve => "PvE · 打怪物",
            Scenario::Pvp => "PvP · 打玩家",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Scenario::Pve => "PvE",
            Scenario::Pvp => "PvP",
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Scenario::Pve => {
                "暴击率取 criRateA（4.0%）· 目标按怪物护甲口径 · 木桩即此场景"
            }
            Scenario::Pvp => {
                "暴击率取 pvpCriRateA（30.0%）· 额外吃 PvP 韧性减免 · 木桩副本不适用"
            }
        }
    }
}

/// 木桩实体。protoid 来自客户端 `monster_data`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dummy {
    /// 训练场木桩 10041
    Normal,
    /// 训练场首领木桩 10093
    Boss,
}

impl Dummy {
    pub fn protoid(self) -> i32 {
        match self {
            Dummy::Normal => 10041,
            Dummy::Boss => 10093,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Dummy::Normal => "训练场木桩",
            Dummy::Boss => "训练场首领木桩",
        }
    }

    /// 客户端 `baseScale`：普通 1.0 / 首领 1.3。
    pub fn scale(self) -> f64 {
        match self {
            Dummy::Normal => 1.0,
            Dummy::Boss => 1.3,
        }
    }

    /// 首领桩 `type=4`，`immuneControll=true` → 控制类增伤词条不生效。
    pub fn control_immune(self) -> bool {
        matches!(self, Dummy::Boss)
    }

    /// 客户端 `monsterTypeHp[0] = 159999`。
    pub fn base_hp(self) -> f64 {
        159_999.0
    }

    pub fn note(self) -> &'static str {
        match self {
            Dummy::Normal => "type=1 · 仅免疫位移/浮空 · 控制类增伤正常生效",
            Dummy::Boss => "type=4 · 免疫全部硬控 · 控制类增伤不生效，输出会偏低",
        }
    }
}

/// 一个技能。
#[derive(Clone, Debug)]
pub struct Skill {
    pub name: String,
    /// 伤害系数（客户端 `skill_data_trans.coefRate`）
    pub coef: f64,
    pub cooldown: f64,
    pub cast_per_sec: f64,
    pub enabled: bool,
    pub src: Src,
}

impl Skill {
    pub fn new(name: &str, coef: f64, cooldown: f64, src: Src) -> Self {
        let cd = cooldown.max(0.1);
        Self {
            name: name.to_string(),
            coef,
            cooldown: cd,
            cast_per_sec: 1.0 / cd,
            enabled: true,
            src,
        }
    }
}

/// 面板输入（默认值 = 该角色在客户端的实读值）。
#[derive(Clone, Debug)]
pub struct Panel {
    // ---- [实测] ----
    pub damage: f64,
    pub crit_rate_pve: f64,
    pub crit_rate_pvp: f64,
    pub crit_hurt_pvp: f64,
    pub hurt_increase: f64,
    pub armor: f64,
    pub rend_armor: f64,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            damage: 36810.088,
            crit_rate_pve: 0.040,
            crit_rate_pvp: 0.300,
            crit_hurt_pvp: 0.485,
            hurt_increase: 0.095,
            armor: 5204.1,
            rend_armor: 5598.1,
        }
    }
}

impl Panel {
    /// 从登录玩家的实拉属性建参数（k139）。
    ///
    /// 与 `formula::Panel::from_player` 同理：只覆盖能对上名字的字段，
    /// 对不上的保留 `default()`，不会抡到 0。
    pub fn from_player(d: &crate::data::player::PlayerData) -> Self {
        let mut p = Self::default();
        let num_of = |name: &str| -> Option<f64> {
            let v = d.core_stats.iter().find(|s| s.name == name)?;
            let t = v.value.trim();
            let is_pct = t.ends_with('%');
            t.trim_end_matches('%').parse::<f64>().ok().map(|x| if is_pct { x / 100.0 } else { x })
        };
        if let Some(x) = num_of("魔法攻击强度").or_else(|| num_of("物理攻击强度")) {
            p.damage = x;
        }
        if let Some(x) = num_of("暴击率") { p.crit_rate_pve = x; }
        if let Some(x) = num_of("PvP 暴击率") { p.crit_rate_pvp = x; }
        if let Some(x) = num_of("PvP 暴击伤害加成") { p.crit_hurt_pvp = x; }
        if let Some(x) = num_of("增伤") { p.hurt_increase = x; }
        if let Some(x) = num_of("护甲") { p.armor = x; }
        if let Some(x) = num_of("护甲穿透") { p.rend_armor = x; }
        p
    }
}

/// 可调假设项。
#[derive(Clone, Debug)]
pub struct Knobs {
    /// 基础暴击伤害（[假设]，默认 50%）
    pub crit_damage_base: f64,
    /// 攻击速度倍率（[假设]，默认 1.0）
    pub attack_speed: f64,
    /// 普攻系数（[假设]，默认 1.0）
    pub basic_coef: f64,
    /// 普攻每秒次数（[假设]，默认 1.0）
    pub basic_per_sec: f64,
    /// 技能覆盖率（[推导]，默认 1.0）
    pub skill_uptime: f64,
    /// PvP 韧性减免（[假设]，默认 30%）
    pub pvp_resilience: f64,
}

impl Default for Knobs {
    fn default() -> Self {
        Self {
            crit_damage_base: 0.50,
            attack_speed: 1.0,
            basic_coef: 1.0,
            basic_per_sec: 1.0,
            skill_uptime: 1.0,
            pvp_resilience: 0.30,
        }
    }
}

/// 单技能结果。
#[derive(Clone, Debug)]
pub struct SkillRow {
    pub name: String,
    pub per_hit: f64,
    pub per_hit_crit: f64,
    pub dps: f64,
    pub share: f64,
}

/// 全套结果。
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub scenario: Option<Scenario>,
    pub crit_rate: f64,
    pub crit_damage: f64,
    pub crit_mult: f64,
    pub pvp_mitigation: f64,
    pub per_hit: f64,
    pub per_hit_crit: f64,
    pub dps_basic: f64,
    pub dps_skills: f64,
    pub dps_total: f64,
    pub rows: Vec<SkillRow>,
    pub dummy_hp: f64,
    pub time_to_kill: f64,
}

/// 暴击期望系数 = 1 + 暴击率 × 暴击伤害。
pub fn crit_expectation(rate: f64, dmg: f64) -> f64 {
    1.0 + rate.clamp(0.0, 1.0) * dmg.max(0.0)
}

/// 主计算。
pub fn simulate(
    panel: &Panel,
    knobs: &Knobs,
    scenario: Scenario,
    dummy: Dummy,
    skills: &[Skill],
) -> Outcome {
    let mut o = Outcome::default();
    o.scenario = Some(scenario);

    // 1. 暴击口径按场景分离（这是 PvP/PvE 的核心差异）
    let (rate, cdmg) = match scenario {
        Scenario::Pve => (panel.crit_rate_pve, knobs.crit_damage_base),
        Scenario::Pvp => (
            panel.crit_rate_pvp,
            knob_or(knobs.crit_damage_base, 0.0) + panel.crit_hurt_pvp,
        ),
    };
    o.crit_rate = rate;
    o.crit_damage = cdmg;
    o.crit_mult = crit_expectation(rate, cdmg);

    // 2. PvP 额外韧性减免（[假设] 可调）
    o.pvp_mitigation = match scenario {
        Scenario::Pve => 0.0,
        Scenario::Pvp => knobs.pvp_resilience.clamp(0.0, 0.95),
    };

    // 3. 单次命中
    let base = panel.damage * (1.0 + panel.hurt_increase) * o.crit_mult
        * (1.0 - o.pvp_mitigation);
    o.per_hit = base;
    o.per_hit_crit = base * (1.0 + cdmg);

    // 4. 普攻
    o.dps_basic = base * knobs.basic_coef * knobs.basic_per_sec * knobs.attack_speed;

    // 5. 技能
    let mut total = 0.0;
    let mut rows = Vec::new();
    for s in skills.iter().filter(|s| s.enabled) {
        let per_hit = base * s.coef;
        let dps = per_hit * s.cast_per_sec * knobs.attack_speed * knobs.skill_uptime;
        total += dps;
        rows.push(SkillRow {
            name: s.name.clone(),
            per_hit,
            per_hit_crit: per_hit * (1.0 + cdmg),
            dps,
            share: 0.0,
        });
    }
    o.dps_skills = total;
    o.dps_total = o.dps_basic + o.dps_skills;
    let denom = if o.dps_total > 0.0 { o.dps_total } else { 1.0 };
    for r in &mut rows {
        r.share = r.dps / denom;
    }
    rows.sort_by(|a, b| b.dps.partial_cmp(&a.dps).unwrap_or(std::cmp::Ordering::Equal));
    o.rows = rows;

    // 6. 木桩承受
    o.dummy_hp = dummy.base_hp() * dummy.scale();
    o.time_to_kill = if o.dps_total > 0.0 {
        o.dummy_hp / o.dps_total
    } else {
        f64::INFINITY
    };
    o
}

#[inline]
fn knob_or(v: f64, fallback: f64) -> f64 {
    if v.is_finite() && v > 0.0 { v } else { fallback }
}

/// 客户端秒伤成就档位（`achievement_data`，`conditionType = 45`）。
/// 只在 PvE 下有意义（成就按木桩统计）。
pub fn achievement(dps: f64) -> Option<(&'static str, &'static str, i64, i32)> {
    const TIERS: [(&str, &str, i64, i32); 5] = [
        ("盖世无双", "木桩秒伤达到 500 万", 5_000_000, 50),
        ("武艺超群", "木桩秒伤达到 300 万", 3_000_000, 40),
        ("出类拔萃", "木桩秒伤达到 100 万", 1_000_000, 30),
        ("好身手", "木桩秒伤达到 50 万", 500_000, 20),
        ("有点疼", "木桩秒伤达到 10 万", 100_000, 10),
    ];
    TIERS
        .iter()
        .find(|(_, _, need, _)| dps >= *need as f64)
        .map(|t| (t.0, t.1, t.2, t.3))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skills() -> Vec<Skill> {
        vec![
            Skill::new("普攻", 1.0, 1.0, Src::Measured),
            Skill::new("骨矛", 1.8, 1.0, Src::Assumed),
        ]
    }

    #[test]
    fn pvp_uses_pvp_crit_rate() {
        let p = Panel::default();
        let k = Knobs::default();
        let pve = simulate(&p, &k, Scenario::Pve, Dummy::Normal, &skills());
        let pvp = simulate(&p, &k, Scenario::Pvp, Dummy::Boss, &skills());
        assert!((pve.crit_rate - 0.04).abs() < 1e-9);
        assert!((pvp.crit_rate - 0.30).abs() < 1e-9);
    }

    #[test]
    fn pvp_applies_resilience() {
        let p = Panel::default();
        let k = Knobs::default();
        let pve = simulate(&p, &k, Scenario::Pve, Dummy::Normal, &skills());
        let pvp = simulate(&p, &k, Scenario::Pvp, Dummy::Normal, &skills());
        assert!((pve.pvp_mitigation - 0.0).abs() < 1e-9);
        assert!((pvp.pvp_mitigation - 0.30).abs() < 1e-9);
    }

    #[test]
    fn crit_expectation_math() {
        assert!((crit_expectation(0.04, 0.5) - 1.02).abs() < 1e-9);
        assert!((crit_expectation(0.30, 0.985) - 1.2955).abs() < 1e-9);
    }

    #[test]
    fn boss_hp_scales() {
        let p = Panel::default();
        let k = Knobs::default();
        let n = simulate(&p, &k, Scenario::Pve, Dummy::Normal, &skills());
        let b = simulate(&p, &k, Scenario::Pve, Dummy::Boss, &skills());
        assert!((b.dummy_hp - n.dummy_hp * 1.3).abs() < 1e-6);
    }

    #[test]
    fn tiers() {
        assert!(achievement(99_999.0).is_none());
        assert_eq!(achievement(100_000.0).unwrap().0, "有点疼");
        assert_eq!(achievement(5_000_000.0).unwrap().0, "盖世无双");
    }
}
