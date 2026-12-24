//! 登录 / 账号绑定。
//!
//! # 三种登录方式（全部可用）
//!
//! | 方式 | 实现 | 说明 |
//! |---|---|---|
//! | **账号密码** | 打开系统 Edge 的官方登录页，用户自己输入 | 程序不接触密码明文 |
//! | **扫码** | 同一个登录页里的「扫码登录」标签 | 手机网易大神/游戏客户端扫码 |
//! | 本机数据绑定 | 直接读 `player.json` | 不需要任何账号 |
//!
//! # 为什么账号密码 / 扫码必须走浏览器
//!
//! 实测结论（`di-re/docs/login-and-player-data.md`）：URS 的登录**不是**一个普通 HTTP 接口。
//!
//! ```text
//! POST dl.reg.163.com/zj/yd/pwd/l   → {"ret":"401","dt":"02"}   任何参数都一样
//! POST dl.reg.163.com/zj/yd/ini     → {"ret":"401","dt":"02"}
//! GET  dl.reg.163.com/webzj/.../index → 200，但服务端不下发任何 cookie
//! ```
//!
//! 真正的链路是页面内的 iframe 桥：
//!
//! ```text
//! index 页 → postMessage → zc.reg.163.com/resources/mp-agent-finger.html
//!          → 桥内 XMLHttpRequest（同源 + 全部 cookie + browser fingerprint2）
//!          → 业务接口
//! ```
//!
//! 桥页还硬检查 `webzjcookiecheck=1`、生成 `utid`、上报指纹。
//! 在桌面端复刻这一整套 = 反爬绕过，既脆弱也不该做。
//!
//! **正确做法：让真实浏览器去登录，程序只回收会话。**
//! 见 `di-re/tools/login_proxy.py`（用 Playwright 驱动系统 Edge）。
//!
//! # 数据边界（重要）
//!
//! cookie / `NTES_SESS` / `safe_code` **绝不写入 di-codex 的数据目录**。
//! 它们只留在 `di-re/out/urs_session.json`（已 gitignore）。
//! di-codex 只读 `account.json`，里面是脱敏后的账号展示信息。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::data::player::PlayerData;

/// 登录方式。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginKind {
    /// 账号密码（走系统浏览器打开官方登录页）。
    Password,
    /// 扫码（同一个登录页的扫码标签）。
    QrCode,
    /// 本机抓取数据绑定（不需要账号）。
    #[default]
    LocalCapture,
}

impl LoginKind {
    pub fn label(self) -> &'static str {
        match self {
            LoginKind::Password => "账号密码",
            LoginKind::QrCode => "扫码登录",
            LoginKind::LocalCapture => "本机数据",
        }
    }

    /// 三种方式都可用。
    pub fn enabled(self) -> bool {
        true
    }

    pub fn hint(self) -> &'static str {
        match self {
            LoginKind::Password => "打开网易官方登录页，用账号密码登录（密码只输入在浏览器里）",
            LoginKind::QrCode => "生成官方二维码，用手机「暗黑不朽」或网易大神扫码确认",
            LoginKind::LocalCapture => "不需要账号：直接绑定本机抓取的 player.json",
        }
    }
}

/// 账号登录后的展示信息（来自 `account.json`，已脱敏）。
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct AccountInfo {
    pub schema: i32,
    pub logged_in: bool,
    pub generated_at: String,
    pub login_kind: String,
    pub account: AccountDetail,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct AccountDetail {
    pub display_name: Option<String>,
    pub urs: Option<String>,
    pub urs_md5: Option<String>,
    pub account_type: Option<String>,
    pub need_verified: Option<bool>,
    pub mobile_masked: Option<String>,
    pub login_bind_ds: Option<bool>,
    pub mobile_bind_status: Option<bool>,
    pub is_bind_weixin: Option<bool>,
    pub captured_at: Option<String>,
}

impl AccountInfo {
    pub fn load() -> Option<Self> {
        let p = account_path()?;
        let raw = std::fs::read_to_string(p).ok()?;
        serde_json::from_str(&raw).ok()
    }

    /// 写回 `data/account.json`（k193：之前只有 Python 脚本会写，改成系统浏览器后没人写了）。
    pub fn save(&self) -> Result<(), String> {
        let p = account_path().ok_or_else(|| "定位不到 data 目录".to_string())?;
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("建 data 目录失败: {e}"))?;
        }
        let raw = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&p, raw).map_err(|e| format!("写 account.json 失败: {e}"))
    }

    /// 扫码换到 ticket 后，就地构造一个账号记录（k193）。
    ///
    /// 扫码只拿到 ticket，不含昵称/手机等信息，所以这些字段留空，
    /// `display_name` 用 `扫码用户` 占位 —— 真正显示给用户的是后面绑定的角色名。
    pub fn from_qr_ticket(ticket: &str) -> Self {
        Self {
            schema: 1,
            logged_in: true,
            generated_at: String::new(),
            login_kind: "qr".into(),
            account: AccountDetail {
                display_name: Some("扫码用户".into()),
                urs: Some(format!("qr:{}", &ticket.chars().take(8).collect::<String>())),
                account_type: Some("扫码登录".into()),
                ..Default::default()
            },
        }
    }

    pub fn is_logged_in(&self) -> bool {
        self.logged_in && self.account.display_name.is_some()
    }

    pub fn name(&self) -> String {
        self.account
            .display_name
            .clone()
            .or_else(|| self.account.urs.clone())
            .unwrap_or_else(|| "未知账号".into())
    }

    /// 账号展示行：类型 / 绑定手机 / 大神关联
    pub fn details(&self) -> Vec<(&'static str, String)> {
        let mut v = Vec::new();
        if let Some(t) = &self.account.account_type {
            v.push(("账号类型", t.clone()));
        }
        match &self.account.mobile_masked {
            Some(m) if !m.is_empty() => v.push(("绑定手机", m.clone())),
            _ => v.push(("绑定手机", "未绑定".into())),
        }
        v.push((
            "大神关联",
            if self.account.login_bind_ds == Some(true) {
                "是".into()
            } else {
                "否".into()
            },
        ));
        if let Some(t) = &self.account.captured_at {
            v.push(("登录时间", t.clone()));
        }
        v
    }
}

/// `account.json` 位置：`<exe>/data/account.json`。
pub fn account_path() -> Option<PathBuf> {
    let mut p = std::env::current_exe().ok()?;
    p.pop();
    Some(p.join("data").join("account.json"))
}

/// 已建立的会话。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub kind: LoginKind,
    pub account_id: String,
    pub role_id: String,
    pub role_name: String,
    pub class_name: String,
    pub server: String,
    pub logged_in_at: String,
    /// 数据指纹，用于判断绑定是否已经过期（数据被换掉就要求重新绑定）。
    pub fingerprint: String,
}

impl Session {
    pub fn summary(&self) -> String {
        format!(
            "{} · {} · {}",
            if self.role_name.is_empty() {
                "未知角色"
            } else {
                &self.role_name
            },
            if self.class_name.is_empty() {
                "未知职业"
            } else {
                &self.class_name
            },
            self.kind.label()
        )
    }

    pub fn load() -> Option<Self> {
        let raw = std::fs::read_to_string(session_path()).ok()?;
        serde_json::from_str(&raw).ok()
    }

    pub fn save(&self) -> Result<(), String> {
        let raw = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(session_path(), raw).map_err(|e| format!("写 session.json 失败: {e}"))
    }

    pub fn clear() {
        let _ = std::fs::remove_file(session_path());
    }

    /// 会话是否还匹配当前数据（数据换了就要重新绑定）。
    pub fn matches(&self, p: &PlayerData) -> bool {
        self.fingerprint == fingerprint_of(p)
    }
}

/// 会话文件位置：`<exe>/data/session.json`。
pub fn session_path() -> PathBuf {
    let mut p = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    p.pop();
    p.push("data");
    std::fs::create_dir_all(&p).ok();
    p.push("session.json");
    p
}

/// 从玩家数据算出绑定指纹：角色 id + 账号 + 数据量，任何一项变了都要重新绑定。
pub fn fingerprint_of(p: &PlayerData) -> String {
    let role = p.account.role_id.clone().unwrap_or_default();
    let acct = p.account.account_id.clone().unwrap_or_default();
    let hero = p.hero.hero_id.clone().unwrap_or_default();
    format!(
        "{role}|{acct}|{hero}|{}|{}|{}",
        p.stat_total, p.item_total, p.gem_total
    )
}

/// 用当前 `player.json` 建立会话（账号登录成功后调用，或「本机数据」直接绑定）。
///
/// 成功条件（都是真校验）：
/// - 有 `player.json`；
/// - 能读到角色标识（`role_id` 或 `hero_id`）；
/// - 数据里至少有属性/物品/宝石之一。
pub fn try_bind(p: &PlayerData, kind: LoginKind) -> Result<Session, String> {
    if !p.has_data() {
        return Err("没有可用的玩家数据：先运行 di-re/tools/export_player_for_codex.py".into());
    }
    let role_id = p
        .account
        .role_id
        .clone()
        .or_else(|| p.hero.hero_id.clone())
        .unwrap_or_default();
    if role_id.is_empty() {
        return Err("数据里缺少角色 ID（role_id / hero_id），无法确认绑定对象".into());
    }
    if p.stat_total == 0 && p.item_total == 0 && p.gem_total == 0 {
        return Err("数据里没有任何属性/物品/宝石，绑定没有意义".into());
    }
    let server = match &p.account.server {
        Some(serde_json::Value::Number(n)) => n.to_string(),
        Some(serde_json::Value::String(s)) => s.clone(),
        _ => String::new(),
    };
    Ok(Session {
        kind,
        account_id: p.account.account_id.clone().unwrap_or_default(),
        role_id,
        role_name: p.hero.name.clone(),
        class_name: p.class_label(),
        server,
        logged_in_at: now_string(),
        fingerprint: fingerprint_of(p),
    })
}

/// 本地时间 `YYYY-MM-DD HH:MM:SS`（不引入 chrono）。
pub fn now_string() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let (y, mo, d, h, mi, s) = civil_from_unix(secs + 8 * 3600);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

/// Unix 秒 → civil date（Howard Hinnant 算法）。
fn civil_from_unix(secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let h = (rem / 3600) as u32;
    let mi = ((rem % 3600) / 60) as u32;
    let s = (rem % 60) as u32;

    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d, h, mi, s)
}
