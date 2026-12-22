//! 玩家数据 —— 从 `player.json` 读入并结构化。
//!
//! # 为什么是文件而不是接口
//!
//! 《暗黑破坏神：不朽》的角色属性**不在任何公开 HTTP 接口上**。
//! 权威结论（`di-re/docs/qr-login-final-verdict.md`、`netEase-login.md`）：
//!
//! - 角色数据只走游戏自己的 KCP 网关（`mobile.server` 协议），payload 逐包加密；
//! - 网页/启动器侧只有「账号级」信息（昵称、头像、是否在线），没有角色面板；
//! - 所以「读玩家数据」的可靠通道是**本机抓取**（`di-re` 的运行时注入 + 网关 RPC），
//!   本项目负责展示，抓取由 `di-re/tools/export_player_for_codex.py` 负责。
//!
//! 这样职责清晰：客户端永远不需要内嵌逆向代码，也不需要任何账号密码。

use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct PlayerData {
    pub schema: i32,
    pub generated_at: String,
    pub sources: Vec<String>,
    pub account: Account,
    pub hero: Hero,
    pub live: Live,
    pub core_stats: Vec<NamedValue>,
    pub slots: Vec<SlotCount>,
    pub items: Vec<Item>,
    pub gems: Vec<Gem>,
    pub gem_total: i64,
    pub stat_total: i64,
    pub item_total: i64,
    pub snapshots: Vec<Snapshot>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct Account {
    pub name: Option<String>,
    pub account_id: Option<String>,
    pub role_id: Option<String>,
    pub server: Option<serde_json::Value>,
    pub vip_level: Option<serde_json::Value>,
    pub season: Option<serde_json::Value>,
    pub gamemode: Option<String>,
    pub bnet_id: Option<serde_json::Value>,
    pub avatar_id: Option<String>,
    pub app_channel: Option<String>,
    pub udid: Option<String>,
    pub paragon_lv: Option<serde_json::Value>,
    pub role_level: Option<serde_json::Value>,
    pub offense_rating: Option<serde_json::Value>,
    pub played_time: Option<serde_json::Value>,
    pub server_timestamp: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct Hero {
    pub name: String,
    pub hero_id: Option<String>,
    pub class_code: Option<serde_json::Value>,
    pub class_name: Option<String>,
    pub server: Option<serde_json::Value>,
    pub level: Option<serde_json::Value>,
    pub paragon_level: Option<serde_json::Value>,
    pub combat_rating: Option<serde_json::Value>,
    pub resonance: Option<serde_json::Value>,
    pub damage: Option<serde_json::Value>,
    pub life: Option<serde_json::Value>,
    pub armor: Option<serde_json::Value>,
    pub snapshot_at: Option<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Live {
    pub name: Option<String>,
    pub lv: Option<serde_json::Value>,
    pub career: Option<serde_json::Value>,
    #[serde(rename = "attStr")]
    pub att_str: Option<serde_json::Value>,
    pub damage: Option<serde_json::Value>,
    pub armor: Option<serde_json::Value>,
    pub hp: Option<serde_json::Value>,
    #[serde(rename = "maxHp")]
    pub max_hp: Option<serde_json::Value>,
    pub id: Option<String>,
    #[serde(rename = "field_count")]
    pub field_count: Option<i64>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct NamedValue {
    pub name: String,
    pub value: String,
    pub key: String,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct SlotCount {
    pub slot: String,
    pub n: i64,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct Item {
    pub slot: Option<String>,
    pub item_id: Option<serde_json::Value>,
    pub name: Option<String>,
    pub rarity: Option<serde_json::Value>,
    pub item_level: Option<serde_json::Value>,
    pub set_name: Option<String>,
    pub combat_rating: Option<serde_json::Value>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct Gem {
    pub gem_id: Option<serde_json::Value>,
    pub name: Option<String>,
    pub stars: Option<serde_json::Value>,
    pub rank: Option<serde_json::Value>,
    pub resonance: Option<serde_json::Value>,
    pub equipped: Option<serde_json::Value>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct Snapshot {
    pub taken_at: Option<String>,
    pub source: Option<String>,
    pub combat_rating: Option<serde_json::Value>,
    pub life: Option<serde_json::Value>,
    pub note: Option<String>,
}

/// `player.json` 的候选位置：先同级 `data/`，再开发期工作目录。
pub fn candidate_paths() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let mut p = exe;
        p.pop();
        v.push(p.join("data").join("player.json"));
        v.push(p.join("player.json"));
        // 开发期：dist 上层还有 data/
        v.push(p.join("..").join("data").join("player.json"));
    }
    v.push(PathBuf::from("data").join("player.json"));
    v
}

impl PlayerData {
    /// 读第一个存在的 `player.json`；都没有则返回 `None`。
    pub fn load() -> Option<(Self, PathBuf)> {
        for p in candidate_paths() {
            let Ok(raw) = std::fs::read_to_string(&p) else {
                continue;
            };
            match serde_json::from_str::<PlayerData>(&raw) {
                Ok(mut d) => {
                    d.normalize();
                    return Some((d, p));
                }
                Err(e) => {
                    eprintln!("[di-codex] player.json 解析失败 {}: {e}", p.display());
                }
            }
        }
        None
    }

    /// 客户端字段名（attStr / maxHp…）→ 结构体；并做展示兜底。
    fn normalize(&mut self) {
        if self.hero.name.is_empty()
            || self.hero.name.contains('\u{FFFD}')
        {
            if let Some(n) = &self.account.name {
                self.hero.name = n.clone();
            } else if let Some(n) = &self.live.name {
                self.hero.name = n.clone();
            }
        }
    }

    pub fn has_data(&self) -> bool {
        !self.hero.name.is_empty() || self.stat_total > 0
    }

    /// 账号显示名。
    pub fn account_label(&self) -> String {
        let a = if let Some(x) = &self.account.account_id {
            x.clone()
        } else {
            String::new()
        };
        if a.is_empty() {
            "未绑定".into()
        } else {
            a
        }
    }

    /// 职业显示名。
    pub fn class_label(&self) -> String {
        self.hero.class_name.clone().unwrap_or_default()
    }

    /// 展示用的基础数值行（名称, 值）。
    pub fn headline(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        if let Some(v) = num(&self.hero.level) {
            out.push(("等级", v));
        }
        if let Some(v) = num(&self.hero.paragon_level) {
            out.push(("巅峰", v));
        }
        if let Some(v) = num(&self.hero.combat_rating) {
            out.push(("战斗等级", v));
        }
        if let Some(v) = num(&self.hero.life) {
            out.push(("生命", v));
        }
        if let Some(v) = num(&self.hero.damage) {
            out.push(("伤害", v));
        }
        if let Some(v) = num(&self.hero.armor) {
            out.push(("护甲", v));
        }
        if out.is_empty() {
            if let Some(v) = num(&self.live.lv) {
                out.push(("等级", v));
            }
            if let Some(v) = num(&self.live.att_str) {
                out.push(("战力", v));
            }
        }
        out
    }
}

/// JSON number / string 统一成展示字符串。
pub fn num(v: &Option<serde_json::Value>) -> Option<String> {
    match v {
        Some(serde_json::Value::Number(n)) => {
            if let Some(f) = n.as_f64() {
                if (f - f.round()).abs() < 0.01 {
                    Some(format!("{:.0}", f))
                } else {
                    Some(format!("{:.1}", f))
                }
            } else {
                Some(n.to_string())
            }
        }
        Some(serde_json::Value::String(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}
