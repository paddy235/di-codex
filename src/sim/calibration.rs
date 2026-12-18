//! 实测标定 —— 让计算器结果对齐游戏内实测值。
//!
//! # 为什么需要标定
//!
//! 从 `formula.py` 逆向出的公式骨架是**正确的**（护甲/暴击/A-M 增伤链路
//! 都有字节码依据），但有两个因素让绝对值偏离：
//!
//! 1. **召唤物**（骷髅法师 6002 / 石魔 6003 / 号令骷髅 6001）
//!    不走 CD 模型 —— 召唤后自主攻击，实测与按 CD 计算相差 **6,348 倍**。
//! 2. **hit 段数** —— 一次施放可能多段命中，表里 `hitLevel` 是标识不是次数。
//!
//! # 标定值来源
//!
//! 死灵法师「逛逛236」2026-12-18 实测：
//! 总伤害 29,049,519,303 / 3,304.49 秒 = **8,790,915 DPS**
//!
//! 对每个技能：
//!
//! ```text
//! 标定系数 k = 实测该技能 DPS / 公式算出该技能 DPS
//! ```
//!
//! # 诚实标注
//!
//! `k` 是**标定值，不是公式推导值**。
//! - 本体技能（亡者之墙 k=0.73）说明公式已接近真实值（误差 27%）
//! - 召唤物（骷髅法师 k=6348）说明模型完全不对，只能靠标定兜底
//!
//! 换职业/换装备后 `k` 需要重新标定。

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Calibration {
    #[serde(default)]
    pub calibration: CalInner,
    #[serde(default)]
    pub kind_hint: KindHint,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CalInner {
    #[serde(default)]
    pub necromancer: NecCal,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct NecCal {
    #[serde(default)]
    pub duration_sec: f64,
    #[serde(default)]
    pub total_dps: f64,
    #[serde(default)]
    pub skills: BTreeMap<String, SkillCal>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SkillCal {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub calc_dps: f64,
    #[serde(default)]
    pub real_dps: f64,
    /// 标定系数 k = real / calc
    #[serde(default)]
    pub k: f64,
    #[serde(default)]
    pub kind: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct KindHint {
    #[serde(default)]
    pub summon: Vec<i64>,
}

impl Calibration {
    pub fn load_embedded() -> Self {
        let raw = include_str!("../../data/calibration.json");
        serde_json::from_str(raw).unwrap_or_default()
    }

    /// 取某技能的标定系数；没有则返回 1.0（不修正）。
    pub fn k_of(&self, skill_id: i64) -> f64 {
        self.calibration
            .necromancer
            .skills
            .get(&skill_id.to_string())
            .map(|s| s.k)
            .filter(|k| k.is_finite() && *k > 0.0)
            .unwrap_or(1.0)
    }

    /// 是否为召唤物（召唤物必须标定，不能只用公式）。
    pub fn is_summon(&self, skill_id: i64) -> bool {
        self.kind_hint.summon.contains(&skill_id)
    }

    /// 概要文本。
    pub fn summary(&self) -> String {
        let n = self.calibration.necromancer.skills.len();
        let dps = self.calibration.necromancer.total_dps;
        format!("标定 {n} 项 · 实测 DPS {dps:.0}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_and_has_skills() {
        let c = Calibration::load_embedded();
        assert!(!c.calibration.necromancer.skills.is_empty());
    }

    #[test]
    fn k_known_values() {
        let c = Calibration::load_embedded();
        // 亡者之墙：本体技能，k≈0.73 → 公式已接近真实
        let k = c.k_of(6012);
        assert!(k > 0.5 && k < 1.2, "k_6012={k}");
        // 骷髅法师：召唤物，k 巨大
        let k2 = c.k_of(6002);
        assert!(k2 > 100.0, "k_6002={k2}");
    }

    #[test]
    fn unknown_skill_returns_one() {
        let c = Calibration::load_embedded();
        assert_eq!(c.k_of(999_999), 1.0);
    }

    #[test]
    fn summon_detected() {
        let c = Calibration::load_embedded();
        assert!(c.is_summon(6002));
        assert!(c.is_summon(6003));
        assert!(!c.is_summon(6012));
    }
}
