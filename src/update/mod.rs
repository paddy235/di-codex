//! 自我更新：检查清单 → 下载 → 校验 → 替换 → 重启。
//!
//! 设计要点（配合 README 的「更新」一节）：
//!
//! * **更新源可配置**：exe 同级的 `update-config.json` 里写 `manifest_url`，
//!   也可以用环境变量 `DI_CODEX_UPDATE_URL` 或启动参数 `--update-url=` 临时覆盖。
//! * **三块分开升级**：`exe` / `data` / `assets` 各自有版本号、各自的 zip 包，
//!   清单里出现哪块就单独升级哪块，互不牵连。
//! * **必须校验**：每个包都带 `sha256`，下载后先校验再解，防止半包/坏包。
//! * **不动用户数据**：`data/codex.db` 不在任何升级包里；数据库只按
//!   `data/seed.version` 的变化重建（见 `data::seed`）。
//! * **升级完自动重启**：exe 在运行时锁着自己，所以先把新 exe 落成
//!   `di-codex.new.exe`，再起一个隐藏的 PowerShell 等本进程退出后替换并拉起。

mod net;
mod sha256;
mod ui;
mod zip;

pub use ui::window;

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::{SystemTime, UNIX_EPOCH};

/// 程序所在目录（绿色版：exe 同级放 assets / data）。
pub fn app_dir() -> PathBuf {
    let mut p = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    p.pop();
    p
}

fn state_path() -> PathBuf {
    app_dir().join("data").join("update-state.json")
}

/// 更新日志：追加写到 `data/update.log`。
/// GUI 版没有控制台，出问题时这份日志是唯一线索。
fn log_line(msg: &str) {
    use std::io::Write;
    let p = app_dir().join("data").join("update.log");
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let stamp = {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("{secs}")
    };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
        let _ = writeln!(f, "[{stamp}] {msg}");
    }
}

fn config_path() -> PathBuf {
    app_dir().join("update-config.json")
}

// ---------------- 清单 ----------------

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Manifest {
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub released: String,
    #[serde(default)]
    pub notes: String,
    /// 各组件包的相对地址基准（缺省则相对清单自身所在目录）。
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub components: BTreeMap<String, Component>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Component {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
    /// `zip`（默认）或 `file`。
    #[serde(default)]
    pub kind: String,
    /// 版本比较方式：`semver`（默认，按数值逐段比）或 `hash`
    /// （内容指纹，只判断“是否相同”，不判断大小）。
    #[serde(default)]
    pub scheme: String,
    #[serde(default)]
    pub notes: String,
}

// ---------------- 本地状态 ----------------

#[derive(Debug, Clone, Default, Deserialize, serde::Serialize)]
struct State {
    #[serde(default)]
    installed: BTreeMap<String, String>,
}

fn load_state() -> State {
    std::fs::read_to_string(state_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_state(st: &State) -> Result<(), String> {
    let p = state_path();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("创建 data 目录失败: {e}"))?;
    }
    let text = serde_json::to_string_pretty(st).map_err(|e| e.to_string())?;
    std::fs::write(&p, text).map_err(|e| format!("写 {} 失败: {e}", p.display()))
}

/// 图标资源目录里记版本的标记文件（`tools/make_update.py` 写入）。
fn assets_version_file() -> PathBuf {
    app_dir().join("assets").join("VERSION")
}

/// 数据版本 = `data/seed.json` 内容摘要前 12 位。
///
/// 不用 seed.json 里的 `seed_version` 字段：那个字段由数据生成器维护，
/// 出现过“内容变了但版本号没动”的情况，内容指纹没有这个问题。
fn data_version() -> String {
    let p = app_dir().join("data").join("seed.json");
    if let Ok(hex) = sha256::hex_file(&p) {
        return short_hash(&hex);
    }
    crate::data::seed::seed_version()
}

pub fn short_hash(hex: &str) -> String {
    hex.chars().take(12).collect()
}

/// 给 `data::seed` 用的文件摘要（同 sha256 模块，避免重复实现）。
pub fn file_sha256(p: &Path) -> std::io::Result<String> {
    sha256::hex_file(p)
}

/// 界面里展示用的短版本：长摘要只露前 12 位，普通版本号原样。
pub fn short_ver(v: String) -> String {
    if v.len() > 16 && v.chars().all(|ch| ch.is_ascii_hexdigit()) {
        short_hash(&v)
    } else if v.is_empty() {
        "未记录".into()
    } else {
        v
    }
}

/// 读 `assets/VERSION`；没有就退回更新状态里的记录。
fn assets_version() -> String {
    if let Ok(s) = std::fs::read_to_string(assets_version_file()) {
        let v = s.trim().to_string();
        if !v.is_empty() {
            return v;
        }
    }
    load_state()
        .installed
        .get("assets")
        .cloned()
        .unwrap_or_default()
}

/// 本机三块的版本：exe 用编译期版本，data 用磁盘种子版本，
/// assets 用 `assets/VERSION`（更新后由包内文件带回来）。
pub fn local_versions() -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    m.insert("exe".to_string(), env!("CARGO_PKG_VERSION").to_string());
    m.insert("data".to_string(), data_version());
    m.insert("assets".to_string(), assets_version());
    m
}

// ---------------- 配置 ----------------

#[derive(Debug, Clone, serde::Serialize, Deserialize)]
pub struct Config {
    /// 更新清单地址；留空表示未配置。
    #[serde(default)]
    pub manifest_url: String,
    /// 启动时静默检查一次。
    #[serde(default = "default_true")]
    pub check_on_start: bool,
    /// 检查到新版本时直接下载安装（默认关，先让用户确认）。
    #[serde(default)]
    pub auto_apply: bool,
    /// 额外提示（例如内网地址说明），仅展示。
    #[serde(default)]
    pub hint: String,
}

fn default_true() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            manifest_url: String::new(),
            check_on_start: true,
            auto_apply: false,
            hint: String::new(),
        }
    }
}

impl Config {
    /// 启动参数 > 环境变量 > 配置文件。
    fn load(override_url: Option<&str>) -> Self {
        let mut cfg: Config = std::fs::read_to_string(config_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if let Ok(v) = std::env::var("DI_CODEX_UPDATE_URL") {
            if !v.trim().is_empty() {
                cfg.manifest_url = v.trim().to_string();
            }
        }
        if let Some(u) = override_url {
            if !u.trim().is_empty() {
                cfg.manifest_url = u.trim().to_string();
            }
        }
        cfg
    }
}

/// 首次运行把配置文件写出来，方便用户直接改地址（不写也能跑）。
pub fn ensure_config(override_url: Option<&str>) {
    let p = config_path();
    if p.exists() {
        return;
    }
    let cfg = Config {
        manifest_url: override_url.unwrap_or("").to_string(),
        ..Default::default()
    };
    if let Ok(text) = serde_json::to_string_pretty(&cfg) {
        let _ = std::fs::write(&p, text);
    }
}

// ---------------- 版本比较 ----------------

/// 逐段比较版本号（数字段按数值比，其余按字典序），返回 Ordering。
fn cmp_version(a: &str, b: &str) -> std::cmp::Ordering {
    fn parts(s: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = String::new();
        let mut digit = None;
        for ch in s.chars() {
            let is_d = ch.is_ascii_digit();
            if let Some(prev) = digit {
                if prev != is_d && !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            if ch.is_alphanumeric() {
                cur.push(ch);
                digit = Some(is_d);
            } else {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                digit = None;
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        out
    }
    let pa = parts(a);
    let pb = parts(b);
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).map(String::as_str).unwrap_or("");
        let y = pb.get(i).map(String::as_str).unwrap_or("");
        let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(nx), Ok(ny)) => nx.cmp(&ny),
            _ => x.cmp(y),
        };
        if ord != std::cmp::Ordering::Equal {
            return ord;
        }
    }
    std::cmp::Ordering::Equal
}

/// 该组件本机是否比清单旧（本机版本未知时视为旧）。
pub fn needs_update(comp: &str, manifest: &Manifest, local: &BTreeMap<String, String>) -> bool {
    let Some(c) = manifest.components.get(comp) else {
        return false;
    };
    if c.version.is_empty() || c.url.is_empty() {
        return false;
    }
    let cur = local.get(comp).cloned().unwrap_or_default();
    if cur.is_empty() {
        return true;
    }
    // 内容指纹模式：版本串就是摘要，只能判断“同不同”，不能比大小。
    // 清单显式标了 scheme=hash 就走内容比对；没标但版本串看着像摘要
    // （纯十六进制、12~64 位、不含点）也按内容比对，兼容手写清单。
    let looks_like_hash = c.version.len() >= 12
        && c.version.len() <= 64
        && c.version.chars().all(|ch| ch.is_ascii_hexdigit())
        && !c.version.contains('.');
    if c.scheme.eq_ignore_ascii_case("hash") || looks_like_hash {
        return !cur.eq_ignore_ascii_case(&c.version);
    }
    cmp_version(&cur, &c.version) == std::cmp::Ordering::Less
}

// ---------------- 后台任务 ----------------

enum Msg {
    Checked(Result<(Manifest, String), String>),
    Progress(String, f32),
    Applied(Result<String, String>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Idle,
    Checking,
    UpToDate,
    Available,
    Working,
    Restarting,
    Failed,
}

pub struct Updater {
    pub open: bool,
    pub phase: Phase,
    pub status: String,
    pub log: Vec<String>,
    pub progress: f32,
    pub manifest: Option<Manifest>,
    pub manifest_src: String,
    pub config: Config,
    /// 三块是否勾选（exe / data / assets）。
    pub pick: BTreeMap<String, bool>,
    pub local: BTreeMap<String, String>,
    /// 检查过但用户没点安装时，顶部给个小红点。
    pub has_update: bool,
    /// 自检用：发现新版本后不询问，直接装（`--update-apply=1`）。
    pub auto_apply_once: bool,
    rx: Option<Receiver<Msg>>,
    checking_on_start: bool,
    /// 进入「正在重启」后到这个时刻就退出进程，把位置让给替换脚本。
    restart_at: Option<std::time::Instant>,
}

impl Updater {
    pub fn new(override_url: Option<&str>) -> Self {
        ensure_config(override_url);
        let config = Config::load(override_url);
        let local = local_versions();
        let mut pick = BTreeMap::new();
        for k in ["exe", "data", "assets"] {
            pick.insert(k.to_string(), true);
        }
        Self {
            open: false,
            phase: Phase::Idle,
            status: if config.manifest_url.is_empty() {
                "未配置更新地址（写入 update-config.json 的 manifest_url）".into()
            } else {
                "尚未检查".into()
            },
            log: Vec::new(),
            progress: 0.0,
            manifest: None,
            manifest_src: String::new(),
            config,
            pick,
            local,
            has_update: false,
            auto_apply_once: false,
            rx: None,
            checking_on_start: false,
            restart_at: None,
        }
    }

    pub fn url(&self) -> &str {
        &self.config.manifest_url
    }

    pub fn set_url(&mut self, url: String) {
        self.config.manifest_url = url;
        // 改地址就落盘，下次启动继续用。
        if let Ok(text) = serde_json::to_string_pretty(&self.config) {
            let _ = std::fs::write(config_path(), text);
        }
    }

    /// 有新版本可装的组件列表（按清单顺序）。
    pub fn outdated(&self) -> Vec<String> {
        let Some(m) = &self.manifest else {
            return vec![];
        };
        ["exe", "data", "assets"]
            .into_iter()
            .filter(|k| needs_update(k, m, &self.local))
            .map(|s| s.to_string())
            .collect()
    }

    pub fn selected(&self) -> Vec<String> {
        self.outdated()
            .into_iter()
            .filter(|k| *self.pick.get(k).unwrap_or(&true))
            .collect()
    }

    pub fn busy(&self) -> bool {
        matches!(self.phase, Phase::Checking | Phase::Working | Phase::Restarting)
    }

    /// 启动时静默自检（只探一次，不下载）。
    pub fn maybe_check_on_start(&mut self) {
        if self.checking_on_start || !self.config.check_on_start || self.config.manifest_url.is_empty()
        {
            return;
        }
        self.checking_on_start = true;
        self.start_check(true);
    }

    pub fn start_check(&mut self, silent: bool) {
        if self.busy() {
            return;
        }
        let url = self.config.manifest_url.clone();
        if url.is_empty() {
            self.phase = Phase::Failed;
            self.status = "未配置更新地址".into();
            self.open = true;
            return;
        }
        self.phase = Phase::Checking;
        self.progress = 0.0;
        self.manifest = None;
        self.has_update = false;
        if !silent {
            self.open = true;
            self.status = "正在检查更新…".into();
            self.log.clear();
            self.log.push(format!("清单地址 {url}"));
        }
        let (tx, rx) = channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            let out = check_manifest(&url).map(|(m, base)| (m, base));
            let _ = tx.send(Msg::Checked(out));
        });
    }

    pub fn start_apply(&mut self) {
        if self.busy() {
            return;
        }
        let Some(manifest) = self.manifest.clone() else {
            return;
        };
        let comps = self.selected();
        if comps.is_empty() {
            return;
        }
        self.phase = Phase::Working;
        self.progress = 0.0;
        self.status = "准备下载…".into();
        self.log.push(format!("开始更新：{}", comps.join(" / ")));
        self.open = true;

        let (tx, rx) = channel();
        self.rx = Some(rx);
        let base = self.manifest_src.clone();
        let root = app_dir();
        std::thread::spawn(move || {
            log_line(&format!("开始更新：{}", comps.join(",")));
            log_line(&format!("清单基准：{base}"));
            let res = apply_components(&root, &base, &manifest, &comps, &tx);
            match &res {
                Ok(n) => log_line(&format!("更新成功：{n}")),
                Err(e) => log_line(&format!("更新失败：{e}")),
            }
            let _ = tx.send(Msg::Applied(res));
        });
    }

    /// 每帧调用：收后台消息，必要时触发重启。
    pub fn poll(&mut self, ctx: &egui::Context) {
        let msgs: Vec<Msg> = match &self.rx {
            Some(rx) => {
                let mut v = Vec::new();
                while let Ok(m) = rx.try_recv() {
                    v.push(m);
                }
                v
            }
            None => Vec::new(),
        };
        for m in msgs {
            match m {
                Msg::Checked(Ok((m, base))) => {
                    self.manifest = Some(m.clone());
                    self.manifest_src = base;
                    self.local = local_versions();
                    let out = self.outdated();
                    self.has_update = !out.is_empty();
                    if out.is_empty() {
                        self.phase = Phase::UpToDate;
                        self.status = format!("已是最新版本 v{}", env!("CARGO_PKG_VERSION"));
                    } else {
                        self.phase = Phase::Available;
                        self.status = format!("发现新版本：{}", out.join(" / "));
                        self.open = true;
                    }
                    for k in &out {
                        let cur = short_ver(self.local.get(k).cloned().unwrap_or_default());
                        let new = short_ver(
                            m.components
                                .get(k)
                                .map(|c| c.version.clone())
                                .unwrap_or_default(),
                        );
                        self.log.push(format!("{k}: {cur} → {new}"));
                    }
                    if self.auto_apply_once && !out.is_empty() {
                        self.auto_apply_once = false;
                        self.start_apply();
                    }
                }
                Msg::Checked(Err(e)) => {
                    // 静默自检失败不打扰用户，只记在日志里。
                    self.phase = Phase::Failed;
                    self.status = format!("检查更新失败：{e}");
                    self.log.push(self.status.clone());
                    if !self.config.manifest_url.is_empty() && self.open {
                        self.open = true;
                    }
                }
                Msg::Progress(what, p) => {
                    self.status = what;
                    self.progress = p.clamp(0.0, 1.0);
                }
                Msg::Applied(Ok(note)) => {
                    self.phase = Phase::Restarting;
                    self.status = format!("{note}，正在重启…");
                    self.log.push(self.status.clone());
                    self.restart_at =
                        Some(std::time::Instant::now() + std::time::Duration::from_millis(700));
                    ctx.request_repaint();
                }
                Msg::Applied(Err(e)) => {
                    self.phase = Phase::Failed;
                    self.status = format!("更新失败：{e}");
                    self.log.push(self.status.clone());
                }
            }
        }
        if self.phase == Phase::Restarting {
            self.open = true;
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
            if let Some(at) = self.restart_at {
                if std::time::Instant::now() >= at {
                    log_line("退出本进程，等待替换脚本接管");
                    std::process::exit(0);
                }
            }
        }
        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
        // 有任务在跑时窗口要开着，避免用户点掉后看不到进度。
        if matches!(self.phase, Phase::Working) {
            self.open = true;
        }
        if self.rx.is_some() && !self.busy() {
            // 任务已结束，释放接收端。
            let done = matches!(self.phase, Phase::UpToDate | Phase::Available | Phase::Failed);
            if done {
                self.rx = None;
            }
        }
    }
}

use eframe::egui;

// ---------------- 检查 ----------------

fn resolve(base: &str, url: &str) -> String {
    if url.starts_with("http://") || url.starts_with("https://") {
        return url.to_string();
    }
    let base = base.trim_end_matches('/');
    format!("{base}/{}", url.trim_start_matches('/'))
}

/// 清单所在目录（用于把相对组件地址补成绝对地址）。
fn dir_of(url: &str) -> String {
    match url.rfind('/') {
        Some(i) if i > "https://".len() => url[..i].to_string(),
        _ => url.to_string(),
    }
}

fn check_manifest(url: &str) -> Result<(Manifest, String), String> {
    let resp = net::get(url, 2 * 1024 * 1024)?;
    if resp.status != 200 {
        return Err(format!("HTTP {}", resp.status));
    }
    let text = String::from_utf8_lossy(&resp.body).to_string();
    let mut m: Manifest =
        serde_json::from_str(&text).map_err(|e| format!("清单 JSON 解析失败：{e}"))?;
    if !m.app.is_empty() && m.app != "di-codex" {
        return Err(format!("清单不是给 di-codex 的（app={}）", m.app));
    }
    let base = if m.base_url.is_empty() {
        dir_of(url)
    } else {
        resolve(&dir_of(url), &m.base_url)
    };
    // 把组件地址补成绝对，后续逻辑不再关心清单放哪。
    for c in m.components.values_mut() {
        c.url = resolve(&base, &c.url);
    }
    Ok((m, base))
}

// ---------------- 应用 ----------------

fn now_tag() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

fn apply_components(
    root: &Path,
    base: &str,
    manifest: &Manifest,
    comps: &[String],
    tx: &std::sync::mpsc::Sender<Msg>,
) -> Result<String, String> {
    let stage_root = root.join("_update_stage");
    let _ = std::fs::remove_dir_all(&stage_root);
    std::fs::create_dir_all(&stage_root).map_err(|e| format!("创建临时目录失败: {e}"))?;

    // 下载 + 校验 + 解包到各自 staging 目录。
    for (i, name) in comps.iter().enumerate() {
        let c = manifest
            .components
            .get(name)
            .ok_or_else(|| format!("清单里没有 {name} 组件"))?;
        let pct = i as f32 / comps.len() as f32;
        let _ = tx.send(Msg::Progress(
            format!("下载 {name}（{} KB）…", c.size / 1024),
            pct,
        ));
        let url = resolve(base, &c.url);
        let resp = net::get(&url, 512 * 1024 * 1024)?;
        if resp.status != 200 {
            return Err(format!("{name}: 下载失败 HTTP {}", resp.status));
        }
        if c.size > 0 && resp.body.len() as u64 != c.size {
            return Err(format!(
                "{name}: 大小不符，期望 {} 字节，实得 {}",
                c.size,
                resp.body.len()
            ));
        }
        let _ = tx.send(Msg::Progress(format!("校验 {name} …"), pct + 0.1 / comps.len() as f32));
        let got = sha256::hex_digest(&resp.body);
        if !c.sha256.is_empty() && !got.eq_ignore_ascii_case(c.sha256.trim()) {
            return Err(format!(
                "{name}: SHA-256 校验失败\n  期望 {}\n  实得 {}",
                c.sha256, got
            ));
        }
        let zip_path = stage_root.join(format!("{name}.zip"));
        std::fs::write(&zip_path, &resp.body)
            .map_err(|e| format!("写 {} 失败: {e}", zip_path.display()))?;

        let _ = tx.send(Msg::Progress(format!("解包 {name} …"), pct + 0.2 / comps.len() as f32));
        let dir = stage_root.join(name);
        extract_zip(&resp.body, &dir)?;
    }

    // 备份 + 落盘。
    let backup = root.join("_update_backup").join(now_tag());
    let mut applied: Vec<String> = Vec::new();
    let mut new_exe: Option<PathBuf> = None;

    for name in comps {
        match name.as_str() {
            "exe" => {
                let dir = stage_root.join("exe");
                let src = find_exe_payload(&dir)
                    .ok_or_else(|| "exe 包里找不到 di-codex.exe".to_string())?;
                let dst = root.join("di-codex.new.exe");
                std::fs::copy(&src, &dst).map_err(|e| format!("写入新 exe 失败: {e}"))?;
                new_exe = Some(dst);
                applied.push("exe".into());
            }
            "data" => {
                let dir = stage_root.join("data");
                merge_tree(&dir, root, &backup)?;
                applied.push("data".into());
            }
            "assets" => {
                let dir = stage_root.join("assets");
                merge_tree(&dir, root, &backup)?;
                applied.push("assets".into());
            }
            other => return Err(format!("未知组件 {other}")),
        }
    }

    // 记下已装版本，供下次比较；exe 版本以编译期为准，这里只记 data/assets。
    // data 若来自旧清单（没有 scheme=hash），磁盘摘要会与清单版本对不上，
    // 会一直提示“可更新”——所以按**实际落盘内容**重新算一遍。
    let mut st = load_state();
    for name in &applied {
        if name == "exe" {
            continue;
        }
        let v = match name.as_str() {
            "data" => data_version(),
            _ => manifest
                .components
                .get(name)
                .map(|c| c.version.clone())
                .unwrap_or_default(),
        };
        st.installed.insert(name.clone(), v);
    }
    save_state(&st)?;

    let _ = std::fs::remove_dir_all(&stage_root);
    let note = format!("已更新 {}", applied.join(" / "));

    // exe 有更新时传 Some（脚本要替换），只换数据/资源时传 None（脚本只负责拉起）。
    if std::env::var("DI_CODEX_UPDATE_NO_RESTART").is_ok() {
        log_line("DI_CODEX_UPDATE_NO_RESTART=1，跳过重启（自检/调试用）");
    } else {
        schedule_restart(root, new_exe.as_deref(), &note)?;
    }
    Ok(note)
}

/// 解 zip 到目录，拒绝绝对路径与 `..`（防目录穿越）。
fn extract_zip(data: &[u8], dir: &Path) -> Result<(), String> {
    let zip = zip::ZipArchive::new(data)?;
    for e in &zip.entries {
        let name = e.name.replace('\\', "/");
        if name.starts_with('/') || name.contains(':') || name.split('/').any(|s| s == "..") {
            return Err(format!("压缩包里有非法路径：{}", e.name));
        }
        let out = dir.join(&name);
        if e.name.ends_with('/') {
            std::fs::create_dir_all(&out).ok();
            continue;
        }
        if let Some(p) = out.parent() {
            std::fs::create_dir_all(p).map_err(|err| format!("建目录失败: {err}"))?;
        }
        let bytes = zip.read(e)?;
        std::fs::write(&out, bytes).map_err(|err| format!("写 {} 失败: {err}", out.display()))?;
    }
    Ok(())
}

fn find_exe_payload(dir: &Path) -> Option<PathBuf> {
    let direct = dir.join("di-codex.exe");
    if direct.is_file() {
        return Some(direct);
    }
    fn walk(d: &Path, depth: usize) -> Option<PathBuf> {
        if depth > 4 {
            return None;
        }
        for e in std::fs::read_dir(d).ok()?.flatten() {
            let p = e.path();
            if p.is_dir() {
                if let Some(f) = walk(&p, depth + 1) {
                    return Some(f);
                }
            } else if p
                .file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.eq_ignore_ascii_case("di-codex.exe"))
                .unwrap_or(false)
            {
                return Some(p);
            }
        }
        None
    }
    walk(dir, 0)
}

/// 把 `src` 下的文件按相对路径合并进 `dst`，覆盖前先备份到 `backup`。
fn merge_tree(src: &Path, dst: &Path, backup: &Path) -> Result<(), String> {
    fn walk(src: &Path, dst: &Path, backup: &Path, rel: &Path) -> Result<(), String> {
        for e in std::fs::read_dir(src).map_err(|err| format!("读 {} 失败: {err}", src.display()))? {
            let e = e.map_err(|err| err.to_string())?;
            let p = e.path();
            let name = e.file_name();
            let child_rel = rel.join(&name);
            if p.is_dir() {
                walk(&p, dst, backup, &child_rel)?;
                continue;
            }
            let target = dst.join(&child_rel);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent).map_err(|err| format!("建目录失败: {err}"))?;
            }
            if target.exists() {
                let bak = backup.join(&child_rel);
                if let Some(parent) = bak.parent() {
                    std::fs::create_dir_all(parent).ok();
                }
                let _ = std::fs::copy(&target, &bak);
            }
            // 同名文件正在被占用时 copy 会失败：给出可读原因而不是裸 io 错误。
            std::fs::copy(&p, &target)
                .map_err(|err| format!("替换 {} 失败: {err}", target.display()))?;
        }
        Ok(())
    }
    walk(src, dst, backup, Path::new(""))
}

// ---------------- 重启 ----------------

/// 写一个隐藏的 PowerShell 脚本：等本进程退出 → 替换 exe → 拉起新进程。
///
/// 为什么不用 .cmd：cmd 对含中文/空格的路径和 UTF-8 很脆弱，
/// PowerShell 的 `Move-Item -LiteralPath` 稳得多，而且能拿 `$PID` 精确轮询。
fn schedule_restart(root: &Path, new_exe: Option<&Path>, note: &str) -> Result<(), String> {
    let ps = root.join("_update_apply.ps1");
    let exe = root.join("di-codex.exe");
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // 重启后不要重复带上“打开更新窗”的开关，避免每次升级完又弹一次。
    args.retain(|a| a != "--update");
    args.push("--updated=1".to_string());

    let ps_quote = |s: &str| format!("'{}'", s.replace('\'', "''"));
    let arg_list = args
        .iter()
        .map(|a| ps_quote(a))
        .collect::<Vec<_>>()
        .join(",");

    // 只有真的要换 exe 才做 Move-Item；否则等老进程退出直接拉起。
    let replace_block = match new_exe {
        Some(new) => format!(
            r#"$ok = $false
for ($i = 0; $i -lt 60; $i++) {{
    try {{
        Move-Item -LiteralPath {new} -Destination {exe} -Force -ErrorAction Stop
        $ok = $true
        break
    }} catch {{ Start-Sleep -Milliseconds 500 }}
}}
if (-not $ok) {{
    Add-Type -AssemblyName PresentationFramework
    [System.Windows.MessageBox]::Show('新版本已下载，但替换 di-codex.exe 失败（可能被杀毒/权限拦截）。请手动用同目录下的 di-codex.new.exe 覆盖。', '暗黑不朽图鉴 更新')
    exit 1
}}"#,
            new = ps_quote(&new.to_string_lossy()),
            exe = ps_quote(&exe.to_string_lossy()),
        ),
        None => "$ok = $true".to_string(),
    };

    let script = format!(
        r#"$ErrorActionPreference = 'SilentlyContinue'
$waitId = {pid}
while (Get-Process -Id $waitId -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 250 }}
{replace_block}
if ($ok) {{
    Start-Process -FilePath {exe} -ArgumentList @({args}) -WorkingDirectory {wd}
}}
Remove-Item -LiteralPath $MyInvocation.MyCommand.Path -Force
"#,
        pid = std::process::id(),
        replace_block = replace_block,
        exe = ps_quote(&exe.to_string_lossy()),
        args = arg_list,
        wd = ps_quote(&root.to_string_lossy()),
    );

    // 带 BOM 写 UTF-8，中文路径/提示才能被 PowerShell 正确读入。
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(script.as_bytes());
    std::fs::write(&ps, bytes).map_err(|e| format!("写重启脚本失败: {e}"))?;

    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-WindowStyle",
        "Hidden",
        "-File",
    ])
    .arg(&ps);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn()
        .map_err(|e| format!("启动重启脚本失败: {e}（{note}）"))?;

    log_line(&format!("重启脚本已启动：{}", ps.display()));
    if let Some(new) = new_exe {
        log_line(&format!("新 exe：{}", new.display()));
    }
    // 这里**不**直接退出：先把「正在重启」显示给用户，由 `poll` 在
    // 几百毫秒后调 `std::process::exit`，脚本那边的等待循环自然接上。
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_order() {
        use std::cmp::Ordering::*;
        assert_eq!(cmp_version("0.8.0", "0.9.0"), Less);
        assert_eq!(cmp_version("0.9.0", "0.9.0"), Equal);
        assert_eq!(cmp_version("0.10.0", "0.9.9"), Greater);
        assert_eq!(cmp_version("5", "6"), Less);
        assert_eq!(cmp_version("2026-12-18.2", "2026-12-18.10"), Less);
        assert_eq!(cmp_version("", "1"), Less);
    }

    #[test]
    fn url_join() {
        assert_eq!(
            resolve("https://a.test/d", "v/x.zip"),
            "https://a.test/d/v/x.zip"
        );
        assert_eq!(
            resolve("https://a.test/d/", "https://b.test/y.zip"),
            "https://b.test/y.zip"
        );
        assert_eq!(dir_of("https://a.test/d/update.json"), "https://a.test/d");
    }
}
