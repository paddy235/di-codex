// 角色列表（k193 / R4 阶段 1）
//
// 数据来源：注入运行中的客户端读 `GUI.SelectRole.ServerList`，
// 由 di-re 的 `tools/di_roles.py` 完成，本模块只负责「调脚本 + 读 JSON + 展示」。
//
// 设计要点（2026-12-25 定）：
//   * 工具**平时完全离线**，只有用户主动点「刷新角色列表」时才需要游戏在运行
//   * 抓到的数据落盘 `data/roles.json`，之后所有页面读这个文件
//   * 不做「每次启动都探测游戏」——那会违背用户「脱离客户端」的要求

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

/// 一个角色（对应客户端 `ServerList.avatars[avatarId]`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Role {
    #[serde(rename = "avatarId")]
    pub avatar_id: String,
    pub name: String,
    pub career: i64,
    pub lv: i64,
    #[serde(rename = "godLv")]
    pub god_lv: i64,
    #[serde(rename = "logicSid")]
    pub logic_sid: i64,
    #[serde(rename = "hostnum")]
    pub hostnum: i64,
    #[serde(rename = "oriLogicSid")]
    pub ori_logic_sid: i64,
    pub uid: i64,
    pub gender: i64,
    #[serde(rename = "isOnline")]
    pub is_online: bool,
}

impl Role {
    /// 职业编号 → 中文名。映射依据 `player.json` 的 `class_code` 交叉验证。
    pub fn career_name(&self) -> &'static str {
        match self.career {
            0 => "野蛮人",
            1 => "猎魔人",
            2 => "法师",
            3 => "武僧",
            4 => "圣教军",
            5 => "死灵法师",
            6 => "死灵法师",
            7 => "死灵法师",
            _ => "未知",
        }
    }
}

/// 区服（对应客户端 `ServerData`）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerInfo {
    #[serde(rename = "ServerID")]
    pub server_id: i64,
    #[serde(rename = "ServerName")]
    pub server_name: String,
    #[serde(rename = "RegionName")]
    pub region_name: String,
    #[serde(rename = "GroupID")]
    pub group_id: i64,
    pub continent: String,
    pub status: i64,
}

/// `data/roles.json` 的结构。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RolesSnapshot {
    #[serde(rename = "captured_at")]
    pub captured_at: String,
    pub source: String,
    #[serde(rename = "in_select_screen")]
    pub in_select_screen: bool,
    pub region: Option<String>,
    /// `logicSid → 该区角色数`。这就是「每个区已有角色」标记的数据源。
    #[serde(rename = "avatarNumDict")]
    pub avatar_num: std::collections::HashMap<String, i64>,
    pub roles: Vec<Role>,
    pub servers: Vec<ServerInfo>,
}

impl RolesSnapshot {
    pub fn is_empty(&self) -> bool {
        self.roles.is_empty()
    }

    /// 某区有几个角色（没有则为 0）。
    pub fn count_in_server(&self, logic_sid: i64) -> i64 {
        self.avatar_num
            .get(&logic_sid.to_string())
            .copied()
            .unwrap_or(0)
    }

    /// 按 logicSid 分组，返回 (logicSid, 角色列表)，组内按觉醒等级降序。
    pub fn grouped(&self) -> Vec<(i64, String, Vec<&Role>)> {
        let mut map: std::collections::BTreeMap<i64, Vec<&Role>> = Default::default();
        for r in &self.roles {
            map.entry(r.logic_sid).or_default().push(r);
        }
        map.into_iter()
            .map(|(sid, mut v)| {
                v.sort_by(|a, b| b.god_lv.cmp(&a.god_lv));
                let name = self
                    .servers
                    .iter()
                    .find(|s| s.server_id == sid)
                    .map(|s| s.server_name.clone())
                    .unwrap_or_else(|| format!("区服 {}", sid));
                (sid, name, v)
            })
            .collect()
    }
}

/// `data/roles.json` 的默认路径。
pub fn roles_path() -> PathBuf {
    PathBuf::from("data").join("roles.json")
}

/// 读已有快照（离线，不碰游戏）。
pub fn load() -> Option<RolesSnapshot> {
    let p = roles_path();
    let bytes = std::fs::read(&p).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// 定位 di-re 目录（复用 login.rs 的查找策略，但检测脚本换成 di_roles.py）。
fn find_di_re() -> Option<PathBuf> {
    if let Ok(v) = std::env::var("DI_RE_DIR") {
        let p = PathBuf::from(v);
        if p.join("tools").join("di_roles.py").exists() {
            return Some(p);
        }
    }
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let mut p = exe;
        p.pop();
        roots.push(p.clone());
        roots.push(p.join("..").to_path_buf());
        roots.push(p.join("..").join("..").to_path_buf());
    }
    roots.push(PathBuf::from("."));
    roots.push(PathBuf::from(".."));
    for r in roots {
        for cand in [r.join("di-re"), r.join("../di-re"), r.join("../../di-re")] {
            if cand.join("tools").join("di_roles.py").exists() {
                return Some(cand);
            }
        }
    }
    None
}

fn find_python() -> PathBuf {
    for c in [
        r"D:\work\tools\Python\Python310\python.exe",
        r"C:\Python310\python.exe",
    ] {
        let p = PathBuf::from(c);
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("python")
}

/// 刷新结果。
pub enum RefreshResult {
    Ok(RolesSnapshot),
    /// 可以给用户看的原因（不是程序错误）
    Unavailable(String),
}

/// 调 `di_roles.py scan` 抓一次全量，**同步**执行并解析结果。
///
/// 注意：这一步需要游戏在运行且停在选人界面。只在用户主动点「刷新」时调用。
pub fn refresh() -> RefreshResult {
    let Some(dire) = find_di_re() else {
        return RefreshResult::Unavailable(
            "找不到 di-re 目录：设环境变量 DI_RE_DIR 指向它".into(),
        );
    };
    let script = dire.join("tools").join("di_roles.py");
    if !script.exists() {
        return RefreshResult::Unavailable(format!("找不到 {}", script.display()));
    }
    let py = find_python();
    let out_json = std::env::temp_dir().join("di_codex_roles_scan.json");

    let mut cmd = Command::new(&py);
    cmd.arg(&script)
        .arg("scan")
        .arg("--out")
        .arg(&out_json)
        .current_dir(&dire);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let output = match cmd.output() {
        Ok(o) => o,
        Err(e) => return RefreshResult::Unavailable(format!("调用 python 失败：{}", e)),
    };

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    if !out_json.exists() {
        let tail = format!("{}{}", stdout, stderr);
        let hint = if tail.contains("注入失败") || tail.contains("产物不存在") {
            "游戏没在运行，或没停在选人界面。\n请启动游戏到选人界面后重试。\n\
             若游戏是从启动器（需 UAC）启动的，工具也要以管理员身份运行。"
                .to_string()
        } else {
            format!("脚本没有产出结果。\n{}", tail.chars().take(600).collect::<String>())
        };
        return RefreshResult::Unavailable(hint);
    }

    let bytes = match std::fs::read(&out_json) {
        Ok(b) => b,
        Err(e) => return RefreshResult::Unavailable(format!("读结果失败：{}", e)),
    };
    let mut snap: RolesSnapshot = match serde_json::from_slice(&bytes) {
        Ok(s) => s,
        Err(e) => {
            return RefreshResult::Unavailable(format!("解析结果失败：{}", e));
        }
    };
    let _ = std::fs::remove_file(&out_json);

    if snap.source.is_empty() {
        snap.source = "GUI.SelectRole.ServerList（注入读取）".into();
    }

    // 落盘（供下次离线读取）
    if !snap.is_empty() {
        if let Some(dir) = roles_path().parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(s) = serde_json::to_vec_pretty(&snap) {
            let _ = std::fs::write(roles_path(), s);
        }
    }

    RefreshResult::Ok(snap)
}

/// 把 `logicSid` 映射到区服名（从 servers 里查，查不到就给编号）。
pub fn server_name(snapshot: &RolesSnapshot, logic_sid: i64) -> String {
    snapshot
        .servers
        .iter()
        .find(|s| s.server_id == logic_sid)
        .map(|s| s.server_name.clone())
        .unwrap_or_else(|| format!("区服 {}", logic_sid))
}

/// 区服数据文件是否存在且可读（给 UI 判断是否显示「无数据」）。
pub fn has_snapshot() -> bool {
    Path::new(&roles_path()).exists()
}
