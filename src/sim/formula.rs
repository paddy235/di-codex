//! 伤害公式引擎 —— 从客户端 `formula.py` 逆向还原。
//!
//! # 数据来源
//!
//! 公式结构与字段名来自客户端 Python 模块
//! `Package/Script/Python/entities/common/formula.py`（运行时字节码反汇编）。
//!
//! 关键函数（行号为客户端源码行号）：
//!
//! | 函数 | 行号 | 作用 |
//! |---|---|---|
//! | `onFormulaAttackResult` | L6979 | 攻击结果主入口 |
//! | `_doOnFormulaAttackResult` | L6805 | 实际结算（43,387 字节） |
//! | `skillCalcHurt` | L4906 | 单次伤害（17,362 字节） |
//! | `skillCalcHurtModify` | L5073 | 增伤/减免（27,122 字节） |
//! | `skillCalcArmor` | L5425 | 护甲减伤 |
//! | `skillCalcCri` | L5494 | 暴击 |
//! | `skillCalcIsBlock` | L5521 | 格挡 |
//! | `skillCalcExtraDamageModify` | L5214 | 额外伤害（34,148 字节） |
//! | `skillCalcDifficultyModify` | L5408 | 难度 |
//! | `skillCalcCareerInherentModify` | L5200 | 职业固有 |
//!
//! # 公式骨架（从字节码 `LOAD_GLOBAL` 执行顺序还原）
//!
//! ```text
//! 伤害系数 = (baseCoef + baseCoefAdditionVal) × (1 + baseCoefAdditionRate)
//!          × (coefRate + coefRateAdditionVal) × (1 + coefRateAdditionRate)
//!          × (1 + damageDynamicPer)
//!          × baseCoefPercentFromMaster      ← 召唤物继承主人面板
//!          × (1 - shareBaseCoefRate)
//!
//! 初始伤害 = damage × 伤害系数
//!
//! 最终伤害 = 初始伤害
//!          × 暴击期望        (skillCalcCri)
//!          × (1 - 护甲减伤)  (skillCalcArmor)
//!          × (1 - 格挡)      (skillCalcIsBlock)
//!          × 增伤修正        (skillCalcExtraDamageModify)
//!          × 难度修正        (skillCalcDifficultyModify)
//!          × 职业固有        (skillCalcCareerInherentModify)
//! ```
//!
//! # 双类增伤模型（A/M）
//!
//! `skillCalcExtraDamageModify` 里字段分两类：
//!
//! - **A 类（加法，先求和）**：`hurtIncreaseA` / `hurtDecreaseA` /
//!   `hurtGemIncrease` / `hurtCampIncrease` / `hurtAscendantIncrease` /
//!   `hurtClanPvpIncrease` / `hurtIncreaseFromBattlePet` …
//! - **M 类（乘法，逐个连乘）**：`hurtIncreaseM` / `hurtDecreaseM` /
//!   `damageIncreaseM` / `damageSuitIncreaseM` / `beCriDamageIncreaseM` …
//!
//! ```text
//! 最终增伤 = (1 + ΣA类) × Π(1 + M类)
//! ```
//!
//! 这是暗黑类游戏的标准模型，**全职业一致**。

use serde::{Deserialize, Serialize};

/// 数值来源，界面按此上色。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Src {
    /// 客户端表里的真实字段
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

/// 一个技能的伤害条目（对应客户端 `skill_data_trans` 的一行）。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SkillHit {
    /// 客户端表 key，形如 `(424041, 0, 4)`
    pub key: String,
    pub skill_id: i64,
    pub hit_level: i32,
    pub name: String,
    /// `coefRate` 系数倍率
    pub coef_rate: Option<f64>,
    /// `baseCoef` 基础系数
    pub base_coef: Option<f64>,
    /// 冷却秒数
    pub cd: Option<f64>,
    /// 1=伤害 2=持续 99=非伤害
    pub hurt_type: Option<i32>,
}

impl SkillHit {
    /// 是否为伤害条目。
    pub fn is_damage(&self) -> bool {
        matches!(self.hurt_type, Some(1) | Some(2))
    }

    /// 有效系数 —— **只用 `coefRate`**。
    ///
    /// # 为什么不用 `baseCoef`
    ///
    /// 实测 9,273 组同时带 `coefRate` 与 `baseCoef` 的条目，
    /// 只有 **38.2%** 满足 `baseCoef == coefRate × 50`。
    /// 不满足的例子：`coef=2.0, base=1.0`（比值 0.5）、
    /// `coef=0.25, base=4.0`（比值 16）、`coef=2.2, base=1458`（比值 663）。
    ///
    /// → `baseCoef` 是**独立的技能等级基准值**，不是 `coefRate` 的放大。
    /// 真正乘在面板伤害上的是 `coefRate`（见 `skillCalcHurt` 的 `coefRate` 参数）。
    ///
    /// `baseCoef` 为空时退回 1.0；`coefRate` 为空时用 `baseCoef/50` 估（标「推导」）。
    pub fn effective_coef(&self) -> f64 {
        if let Some(c) = self.coef_rate {
            return c;
        }
        // 兜底：baseCoef 按 50 基准换算（实测 38.2% 成立，仅作估算）
        self.base_coef.map(|b| b / 50.0).unwrap_or(1.0)
    }

    /// 系数来源，界面标色用。
    pub fn coef_src(&self) -> Src {
        if self.coef_rate.is_some() {
            Src::Measured
        } else if self.base_coef.is_some() {
            Src::Derived
        } else {
            Src::Assumed
        }
    }

    /// 每次施放次数（CD 为 0 视为普攻，按 1 秒一次）。
    pub fn casts_per_sec(&self, atk_speed: f64) -> f64 {
        let cd = self.cd.unwrap_or(1.0).max(0.1);
        atk_speed / cd
    }
}

/// 角色面板 —— 全部来自客户端属性字段。
#[derive(Clone, Debug)]
pub struct Panel {
    // ---- 伤害基数 ----
    /// `damage`：面板最终伤害
    pub damage: f64,
    /// `basedamage`：原始伤害（用于核对倍率）
    pub base_damage: f64,

    // ---- 暴击（PvP/PvE 两套独立字段）----
    /// PvE 暴击率 `criRateA`
    pub crit_rate_pve: f64,
    /// PvE 暴击伤害 `criHurtAdditionRate`
    pub crit_hurt_pve: f64,
    /// PvP 暴击率 `pvpCriRateA`
    pub crit_rate_pvp: f64,
    /// PvP 暴击伤害 `pvpCriHurtAdditionRate`
    pub crit_hurt_pvp: f64,

    // ---- A 类增伤（加法）----
    /// `hurtIncreaseA`
    pub hurt_increase_a: f64,
    /// `hurtDecreaseA`（对目标减伤）
    pub hurt_decrease_a: f64,
    /// `damageIncreaseA`
    pub damage_increase_a: f64,
    /// 宝石增伤 `hurtGemIncrease`
    pub hurt_gem: f64,
    /// 战宠增伤 `hurtIncreaseFromBattlePet`
    pub hurt_pet: f64,

    // ---- M 类增伤（乘法）----
    /// `hurtIncreaseM`
    pub hurt_increase_m: f64,
    /// `damageIncreaseM`
    pub damage_increase_m: f64,
    /// `damageSuitIncreaseM`（套装）
    pub damage_suit_m: f64,

    // ---- 防御穿透 ----
    /// `armor` 目标护甲
    pub armor: f64,
    /// `rendArmor` 破甲
    pub rend_armor: f64,
    /// `penetrateRate` 穿透率
    pub penetrate_rate: f64,

    // ---- 格挡 ----
    /// `hurtBlockRate`
    pub block_rate: f64,

    // ---- 其他 ----
    /// `currentAttackSpeedRate`
    pub attack_speed: f64,
    /// `careerInherentHurtIncreaseRate` 职业固有增伤
    pub career_inherent: f64,
}

impl Panel {
    /// 从登录玩家的实拉属性建参数（k139）。
    ///
    /// `default()` 是写死的「某一个角色」实读值，换角色就错。
    /// 这里按 `core_stats` 的中文名匹配实际值；对不上的保留 `default()`，
    /// 不会把整个面板拉到 0。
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
        if let Some(x) = num_of("增伤") { p.hurt_increase_a = x; }
        if let Some(x) = num_of("护甲") { p.armor = x; }
        if let Some(x) = num_of("护甲穿透") { p.rend_armor = x; }
        p
    }
}

impl Default for Panel {
    fn default() -> Self {
        // 默认值 = 实测角色（死灵法师 逛逛236 / 60 级 / 巅峰 1772）
        Self {
            damage: 36840.09,
            base_damage: 9796.80,
            crit_rate_pve: 0.040,
            crit_hurt_pve: 0.0,
            crit_rate_pvp: 0.860,
            crit_hurt_pvp: 0.485,
            hurt_increase_a: 0.095,
            hurt_decrease_a: 0.0,
            damage_increase_a: 0.0,
            hurt_gem: 0.0,
            hurt_pet: 0.0,
            hurt_increase_m: 0.0,
            damage_increase_m: 0.0,
            damage_suit_m: 0.0,
            armor: 5204.1,
            rend_armor: 5598.1,
            penetrate_rate: 0.0,
            block_rate: 0.06,
            attack_speed: 1.0,
            career_inherent: 0.0,
        }
    }
}

/// 场景。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scenario {
    Pve,
    Pvp,
}

impl Scenario {
    pub fn name(self) -> &'static str {
        match self {
            Scenario::Pve => "PvE · 打怪物/木桩",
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
            Scenario::Pve => "暴击取 criRateA / criHurtAdditionRate",
            Scenario::Pvp => "暴击取 pvpCriRateA / pvpCriHurtAdditionRate，另吃 PvP 韧性",
        }
    }
}

/// 可调假设项（客户端未给单一常量，界面标「假设」）。
#[derive(Clone, Debug)]
pub struct Knobs {
    /// 目标减伤率（木桩默认很低）
    pub target_mitigation: f64,
    /// PvP 韧性减免
    pub pvp_resilience: f64,
    /// 技能覆盖率
    pub uptime: f64,
    /// 目标是否免疫控制（影响控制类增伤）
    pub control_immune: bool,
    /// 控制类增伤占比（免疫时按此扣除）
    pub control_boost_share: f64,
}

impl Default for Knobs {
    fn default() -> Self {
        Self {
            target_mitigation: 0.0,
            pvp_resilience: 0.30,
            uptime: 1.0,
            control_immune: false,
            control_boost_share: 0.0,
        }
    }
}

/// 单技能结果。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SkillRow {
    pub name: String,
    pub skill_id: i64,
    pub coef: f64,
    pub cd: Option<f64>,
    pub casts_per_sec: f64,
    /// 单次命中（含增伤，不含暴击）
    pub per_hit: f64,
    /// 单次命中（暴击后）
    pub per_hit_crit: f64,
    /// 每秒伤害
    pub dps: f64,
    /// 占比
    pub share: f64,
}

/// 全套结果。
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub scenario: Option<Scenario>,
    /// 暴击期望系数
    pub crit_mult: f64,
    pub crit_rate: f64,
    pub crit_hurt: f64,
    /// A 类合计
    pub sum_a: f64,
    /// M 类合计（Π(1+M)）
    pub prod_m: f64,
    /// 最终增伤倍率
    pub hurt_mult: f64,
    /// 护甲减伤率
    pub armor_mitigation: f64,
    /// 单次基准伤害
    pub per_hit_base: f64,
    /// 每秒总伤害
    pub dps_total: f64,
    /// 每分钟伤害
    pub dpm: f64,
    pub rows: Vec<SkillRow>,
    /// 木桩 HP
    pub dummy_hp: f64,
    /// 击杀耗时（秒）
    pub time_to_kill: f64,
}

/// 护甲减伤：客户端 `skillCalcArmor`。
///
/// 公式（从字节码字段 `armor` / `rendArmor` / `penetrateRate` 还原）：
/// ```text
/// 有效护甲 = max(0, armor - rendArmor)
/// 减伤率   = 有效护甲 / (有效护甲 + K) × (1 - penetrateRate)
/// ```
/// `K` 是客户端常量，未在 Python 层暴露 → 标为「假设」可调，默认 4000。
pub fn armor_mitigation(armor: f64, rend_armor: f64, penetrate: f64, k: f64) -> f64 {
    let eff = (armor - rend_armor).max(0.0);
    if eff <= 0.0 {
        return 0.0;
    }
    let k = if k > 0.0 { k } else { 4000.0 };
    let base = eff / (eff + k);
    (base * (1.0 - penetrate.clamp(0.0, 1.0))).clamp(0.0, 0.95)
}

/// 暴击期望 = 1 + 暴击率 × 暴击伤害。
pub fn crit_expectation(rate: f64, hurt: f64) -> f64 {
    1.0 + rate.clamp(0.0, 1.0) * hurt.max(0.0)
}

/// 双类增伤合成：`(1 + ΣA) × Π(1 + M)`。
pub fn hurt_multiplier(sum_a: f64, prod_m: f64) -> f64 {
    (1.0 + sum_a) * prod_m
}

/// 主计算。
pub fn simulate(
    panel: &Panel,
    knobs: &Knobs,
    scenario: Scenario,
    dummy_hp: f64,
    skills: &[SkillHit],
    armor_k: f64,
) -> Outcome {
    let mut o = Outcome::default();
    o.scenario = Some(scenario);

    // 1) 暴击口径按场景分离（客户端两套独立字段）
    let (rate, hurt) = match scenario {
        Scenario::Pve => (panel.crit_rate_pve, panel.crit_hurt_pve),
        Scenario::Pvp => (panel.crit_rate_pvp, panel.crit_hurt_pvp),
    };
    o.crit_rate = rate;
    o.crit_hurt = hurt;
    o.crit_mult = crit_expectation(rate, hurt);

    // 2) A 类求和（含宝石、战宠、职业固有）
    let mut sum_a = panel.hurt_increase_a
        + panel.damage_increase_a
        + panel.hurt_gem
        + panel.hurt_pet
        + panel.career_inherent
        - panel.hurt_decrease_a;
    // 控制免疫：扣除控制类增伤
    if let (true, true) = (knobs.control_immune, knobs.control_boost_share > 0.0) {
        sum_a -= knobs.control_boost_share;
    }
    o.sum_a = sum_a;

    // 3) M 类连乘
    let prod_m = (1.0 + panel.hurt_increase_m)
        * (1.0 + panel.damage_increase_m)
        * (1.0 + panel.damage_suit_m);
    o.prod_m = prod_m;

    o.hurt_mult = hurt_multiplier(sum_a, prod_m);

    // 4) 护甲减伤
    o.armor_mitigation =
        armor_mitigation(panel.armor, panel.rend_armor, panel.penetrate_rate, armor_k);

    // 5) 场景额外减免
    let scen_mit = match scenario {
        Scenario::Pve => knobs.target_mitigation.clamp(0.0, 0.95),
        Scenario::Pvp => (knobs.target_mitigation + knobs.pvp_resilience).clamp(0.0, 0.95),
    };

    // 6) 单次基准 = 面板伤害 × 增伤 × 暴击期望 × (1-护甲) × (1-场景减免) × 格挡期望
    let block_expect = 1.0 - panel.block_rate.clamp(0.0, 1.0) * 0.5; // 格挡按减半估
    let base = panel.damage
        * o.hurt_mult
        * o.crit_mult
        * (1.0 - o.armor_mitigation)
        * (1.0 - scen_mit)
        * block_expect;
    o.per_hit_base = base;

    // 7) 逐技能
    let mut rows = Vec::new();
    let mut total = 0.0;
    for s in skills.iter().filter(|s| s.is_damage()) {
        let coef = s.effective_coef();
        let per_hit = base * coef;
        let cps = s.casts_per_sec(panel.attack_speed) * knobs.uptime;
        let dps = per_hit * cps;
        total += dps;
        rows.push(SkillRow {
            name: s.name.clone(),
            skill_id: s.skill_id,
            coef,
            cd: s.cd,
            casts_per_sec: cps,
            per_hit,
            per_hit_crit: per_hit * (1.0 + hurt),
            dps,
            share: 0.0,
        });
    }
    o.dps_total = total;
    o.dpm = total * 60.0;

    let denom = if total > 0.0 { total } else { 1.0 };
    for r in &mut rows {
        r.share = r.dps / denom;
    }
    rows.sort_by(|a, b| {
        b.dps
            .partial_cmp(&a.dps)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    o.rows = rows;

    // 8) 木桩
    o.dummy_hp = dummy_hp;
    o.time_to_kill = if total > 0.0 {
        dummy_hp / total
    } else {
        f64::INFINITY
    };

    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(id: i64, name: &str, coef: f64, bcoef: f64, cd: Option<f64>) -> SkillHit {
        SkillHit {
            key: format!("({},0,1)", id),
            skill_id: id,
            hit_level: 1,
            name: name.into(),
            coef_rate: Some(coef),
            base_coef: Some(bcoef),
            cd,
            hurt_type: Some(1),
        }
    }

    #[test]
    fn crit_expectation_basic() {
        assert!((crit_expectation(0.0, 1.0) - 1.0).abs() < 1e-9);
        assert!((crit_expectation(0.5, 1.0) - 1.5).abs() < 1e-9);
        assert!((crit_expectation(0.04, 0.5) - 1.02).abs() < 1e-9);
    }

    #[test]
    fn armor_flat_when_rend_exceeds() {
        assert_eq!(armor_mitigation(1000.0, 2000.0, 0.0, 4000.0), 0.0);
    }

    #[test]
    fn armor_monotonic() {
        let a = armor_mitigation(4000.0, 0.0, 0.0, 4000.0);
        let b = armor_mitigation(8000.0, 0.0, 0.0, 4000.0);
        assert!(b > a);
        assert!((a - 0.5).abs() < 1e-9); // 4000/(4000+4000)=0.5
    }

    #[test]
    fn penetration_reduces_mitigation() {
        let a = armor_mitigation(8000.0, 0.0, 0.0, 4000.0);
        let b = armor_mitigation(8000.0, 0.0, 0.5, 4000.0);
        assert!(b < a);
    }

    #[test]
    fn dual_class_multiplier() {
        // (1+0.1) × (1×1) = 1.1
        assert!((hurt_multiplier(0.1, 1.0) - 1.1).abs() < 1e-9);
        // (1+0.1) × (1.2) = 1.32
        assert!((hurt_multiplier(0.1, 1.2) - 1.32).abs() < 1e-9);
    }

    #[test]
    fn pvp_uses_pvp_crit_fields() {
        let p = Panel::default();
        let k = Knobs::default();
        let sk = vec![skill(1, "t", 1.0, 1.0, Some(1.0))];
        let pve = simulate(&p, &k, Scenario::Pve, 160_000.0, &sk, 4000.0);
        let pvp = simulate(&p, &k, Scenario::Pvp, 160_000.0, &sk, 4000.0);
        assert!((pve.crit_rate - 0.04).abs() < 1e-9);
        assert!((pvp.crit_rate - 0.86).abs() < 1e-9);
    }

    #[test]
    fn cd_controls_cast_rate() {
        let p = Panel::default();
        let k = Knobs::default();
        let fast = vec![skill(1, "fast", 1.0, 1.0, Some(1.0))];
        let slow = vec![skill(2, "slow", 1.0, 1.0, Some(10.0))];
        let a = simulate(&p, &k, Scenario::Pve, 160_000.0, &fast, 4000.0);
        let b = simulate(&p, &k, Scenario::Pve, 160_000.0, &slow, 4000.0);
        assert!(a.dps_total > b.dps_total);
        assert!((a.dps_total / b.dps_total - 10.0).abs() < 1e-6);
    }

    #[test]
    fn dpm_is_sixty_times_dps() {
        let p = Panel::default();
        let k = Knobs::default();
        let sk = vec![skill(1, "a", 2.0, 1.0, Some(2.0))];
        let o = simulate(&p, &k, Scenario::Pve, 160_000.0, &sk, 4000.0);
        assert!((o.dpm - o.dps_total * 60.0).abs() < 1e-6);
    }

    #[test]
    fn share_sums_to_one() {
        let p = Panel::default();
        let k = Knobs::default();
        let sk = vec![
            skill(1, "a", 1.0, 1.0, Some(1.0)),
            skill(2, "b", 2.0, 1.0, Some(2.0)),
            skill(3, "c", 0.5, 1.0, Some(5.0)),
        ];
        let o = simulate(&p, &k, Scenario::Pve, 160_000.0, &sk, 4000.0);
        let s: f64 = o.rows.iter().map(|r| r.share).sum();
        assert!((s - 1.0).abs() < 1e-9);
    }

    #[test]
    fn non_damage_skills_excluded() {
        let p = Panel::default();
        let k = Knobs::default();
        let mut nd = skill(9, "buff", 1.0, 1.0, Some(1.0));
        nd.hurt_type = Some(99);
        let o = simulate(&p, &k, Scenario::Pve, 160_000.0, &[nd], 4000.0);
        assert_eq!(o.dps_total, 0.0);
        assert!(o.rows.is_empty());
    }
}
