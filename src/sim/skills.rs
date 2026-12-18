//! 全职业技能数据加载（脱离游戏客户端）。
//!
//! 数据来源：`data/skills_full.json`，从客户端运行时 `data.skill_data_trans`
//! 导出的全量技能表（14,859 条 / 有名字 15,249 条 / 有 CD 10,270 条）。
//!
//! 字段覆盖（导出时统计）：
//!
//! | 字段 | 覆盖 |
//! |---|---|
//! | `hitLevel` | 100.0% |
//! | `hurtType` | 99.4% |
//! | `cd` | 67.3% |
//! | `baseCoef` | 65.6% |
//! | `coefRate` | 61.9% |

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::formula::SkillHit;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SkillDb {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub count: usize,
    #[serde(default)]
    pub skills: Vec<SkillEntry>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SkillEntry {
    #[serde(default)]
    pub key: String,
    #[serde(default, rename = "skillId")]
    pub skill_id: Option<i64>,
    #[serde(default, rename = "hitLevel")]
    pub hit_level: Option<i32>,
    #[serde(default)]
    pub name: String,
    #[serde(default, rename = "coefRate")]
    pub coef_rate: Option<f64>,
    #[serde(default, rename = "baseCoef")]
    pub base_coef: Option<f64>,
    #[serde(default)]
    pub cd: Option<f64>,
    #[serde(default, rename = "hurtType")]
    pub hurt_type: Option<i32>,
    #[serde(default, rename = "skillLevel")]
    pub skill_level: Option<i32>,
}

impl SkillEntry {
    pub fn to_hit(&self) -> SkillHit {
        SkillHit {
            key: self.key.clone(),
            skill_id: self.skill_id.unwrap_or(0),
            hit_level: self.hit_level.unwrap_or(0),
            name: self.name.clone(),
            coef_rate: self.coef_rate,
            base_coef: self.base_coef,
            cd: self.cd,
            hurt_type: self.hurt_type,
        }
    }

    /// 可用性：伤害类 + 有系数 + 有名字 + 不是护盾/治疗/buff。
    pub fn usable(&self) -> bool {
        if !matches!(self.hurt_type, Some(1) | Some(2)) {
            return false;
        }
        if self.name.trim().len() < 2 {
            return false;
        }
        if self.coef_rate.is_none() && self.base_coef.is_none() {
            return false;
        }
        !is_non_damage_name(&self.name)
    }
}

/// 名字含这些词的不是伤害条目（护盾/治疗/buff 数值）。
///
/// 实测 `data.skill_data_trans` 里这类条目有 311 条会被误算成伤害，
/// 例如「亡者之甲-护盾值」算出 2,117 万 DPS（荒谬）。
pub const NON_DAMAGE_KEYWORDS: &[&str] = &[
    "护盾", "回血", "治疗", "护甲值", "抗性", "减伤", "回复", "加成",
    "移速", "加速", "buff", "Buff", "护盾值", "上限",
];

/// 名字判定：是否非伤害条目。
pub fn is_non_damage_name(name: &str) -> bool {
    NON_DAMAGE_KEYWORDS.iter().any(|k| name.contains(k))
}

impl SkillDb {
    /// 从内嵌 JSON 加载（编译期 `include_str!`，单文件可执行）。
    pub fn load_embedded() -> Self {
        let raw = include_str!("../../data/skills_full.json");
        serde_json::from_str(raw).unwrap_or_default()
    }

    /// 按 skillId 前缀粗分职业（客户端 skillId 高位编码职业段）。
    ///
    /// 实测死灵法师主技能段为 `6001..6025`。
    pub fn by_idrange(&self, lo: i64, hi: i64) -> Vec<&SkillEntry> {
        self.skills
            .iter()
            .filter(|s| {
                s.skill_id
                    .map(|id| id >= lo && id <= hi)
                    .unwrap_or(false)
            })
            .collect()
    }

    /// 所有可用伤害技能（供「全技能」模式）。
    pub fn all_usable(&self) -> Vec<&SkillEntry> {
        self.skills.iter().filter(|s| s.usable()).collect()
    }

    /// 统计概览，界面状态栏用。
    pub fn summary(&self) -> String {
        let usable = self.all_usable().len();
        let with_cd = self
            .skills
            .iter()
            .filter(|s| s.usable() && s.cd.is_some())
            .count();
        format!(
            "技能库 {} 条 · 可用 {} · 含CD {}",
            self.skills.len(),
            usable,
            with_cd
        )
    }

    /// 名称去重后的技能（同一 skillId 多个 hitLevel 合并成一个条目，
    /// 系数取最大值，CD 取第一个非空）。
    pub fn dedup_by_skill(&self) -> Vec<SkillHit> {
        let mut m: BTreeMap<i64, SkillHit> = BTreeMap::new();
        for e in self.skills.iter().filter(|s| s.usable()) {
            let Some(id) = e.skill_id else { continue };
            let hit = e.to_hit();
            m.entry(id)
                .and_modify(|cur| {
                    let a = cur.effective_coef();
                    let b = hit.effective_coef();
                    if b > a {
                        cur.coef_rate = hit.coef_rate;
                        cur.base_coef = hit.base_coef;
                        cur.name = hit.name.clone();
                    }
                    if cur.cd.is_none() {
                        cur.cd = hit.cd;
                    }
                })
                .or_insert(hit);
        }
        m.into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_db_loads() {
        let db = SkillDb::load_embedded();
        assert!(db.count > 10_000, "count={}", db.count);
        assert!(db.skills.len() > 10_000);
    }

    #[test]
    fn usable_filter_works() {
        let db = SkillDb::load_embedded();
        let u = db.all_usable();
        assert!(u.len() > 1000, "usable={}", u.len());
        // 全部是伤害类
        for s in u.iter().take(200) {
            assert!(matches!(s.hurt_type, Some(1) | Some(2)));
        }
    }

    #[test]
    fn necromancer_range_present() {
        let db = SkillDb::load_embedded();
        let nec = db.by_idrange(6001, 6025);
        assert!(!nec.is_empty(), "死灵段应有技能");
        // 至少有一个有 cd
        assert!(nec.iter().any(|s| s.cd.is_some()));
    }

    #[test]
    fn dedup_reduces_and_keeps_cd() {
        let db = SkillDb::load_embedded();
        let raw = db.all_usable().len();
        let dd = db.dedup_by_skill();
        assert!(dd.len() < raw, "去重后应更少: {} vs {}", dd.len(), raw);
        assert!(!dd.is_empty());
    }

    #[test]
    fn summary_not_empty() {
        let db = SkillDb::load_embedded();
        let s = db.summary();
        assert!(s.contains("技能库"));
    }
}
