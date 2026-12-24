//! 登录页 —— 三种方式并列，且**全部可用**。
//!
//! - 账号密码 / 扫码：拉起 `di-re/tools/login_proxy.py`（系统 Edge + 官方登录页），
//!   用户在浏览器里操作，程序只回收会话；随后导出 `account.json` 并绑定角色数据。
//! - 本机数据：直接读 `player.json` 绑定，不需要账号。
//!
//! 界面如实显示每一步在做什么，不假装、不静默失败。

use crate::auth::{self, AccountInfo, LoginKind, Session};
use crate::data::player::PlayerData;
use crate::ui::qr_login;
use crate::ui::{theme, widgets};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, RichText, ScrollArea, Stroke, Vec2,
};
use std::path::PathBuf;
use std::process::Command;

pub struct LoginPage {
    pub kind: LoginKind,
    pub data: Option<PlayerData>,
    pub data_path: Option<PathBuf>,
    pub session: Option<Session>,
    pub account: Option<AccountInfo>,
    pub message: String,
    pub message_bad: bool,
    /// 登录器是否正在运行（避免重复拉起）
    pub launching: bool,
    /// 扫码登录状态机（纯 Rust，不再拉 Python 脚本）
    pub qr: qr_login::QrLogin,
    /// 二维码纹理缓存（从 `qr.png` 解出来，按指针身份判断是否要重建）
    pub qr_tex: Option<egui::TextureHandle>,
    /// 本机找到的角色快照（k193 方案 A：多角色可选）
    pub snapshots: Vec<crate::data::player::SnapshotFile>,
    /// 当前选中的快照索引
    pub snap_pick: usize,
}

impl Default for LoginPage {
    fn default() -> Self {
        let (data, path) = match PlayerData::load() {
            Some((d, p)) => (Some(d), Some(p)),
            None => (None, None),
        };
        let session = Session::load();
        let account = AccountInfo::load();
        // `--logintab=password|qr|local` 可直接打开某个登录方式（调试/截图用）
        let kind = match std::env::args()
            .find_map(|a| a.strip_prefix("--logintab=").map(|s| s.to_string()))
            .as_deref()
        {
            Some("qr") => LoginKind::QrCode,
            Some("local") => LoginKind::LocalCapture,
            _ => LoginKind::Password,
        };
        let mut page = Self {
            kind,
            data,
            data_path: path,
            session,
            account,
            message: String::new(),
            message_bad: false,
            launching: false,
            qr: qr_login::QrLogin::default(),
            qr_tex: None,
            snapshots: Vec::new(),
            snap_pick: 0,
        };
        // k193：启动时先扫一遍本机快照，多角色时界面才有多选
        page.rescan_snapshots();
        if page.data.is_none() {
            // k178 第 4 点：不再指引用户跑 Python 脚本。
            // player.json 属于玩家本机数据，不随发布包下发；
            // 未找到时直接说明可用方式，而不是指向一个用户手上没有的脚本。
            page.message = "本机还没有角色数据。请先用「账号密码」或「扫码」登录，\n登录后本工具会自动读取你的角色资料。".into();
            page.message_bad = true;
        } else if page.account.as_ref().map(|a| a.is_logged_in()).unwrap_or(false) {
            let n = page.account.as_ref().unwrap().name();
            page.message = format!("检测到已登录账号：{n}");
            page.message_bad = false;
        }
        page
    }
}

impl LoginPage {
    pub fn is_logged_in(&self) -> bool {
        self.session.is_some()
    }

    pub fn reload(&mut self) {
        match PlayerData::load() {
            Some((d, p)) => {
                self.data = Some(d);
                self.data_path = Some(p);
                self.message = "已重新读取 player.json".into();
                self.message_bad = false;
            }
            None => {
                self.data = None;
                self.data_path = None;
                self.message = "仍然找不到 player.json".into();
                self.message_bad = true;
            }
        }
        self.account = AccountInfo::load();
    }

    /// 定位 di-re（用于调 login_proxy.py）。
    ///
    /// 查找顺序：环境变量 `DI_RE_DIR` → 可执行文件旁 `di-re/` → 上级兄弟目录。
    fn find_di_re() -> Option<PathBuf> {
        if let Ok(v) = std::env::var("DI_RE_DIR") {
            let p = PathBuf::from(v);
            if p.join("tools").join("login_proxy.py").exists() {
                return Some(p);
            }
        }
        let mut roots = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            let mut p = exe;
            p.pop(); // dist/
            roots.push(p.clone());
            roots.push(p.join("..").to_path_buf());
            roots.push(p.join("..").join("..").to_path_buf());
        }
        roots.push(PathBuf::from("."));
        roots.push(PathBuf::from(".."));
        for r in roots {
            for cand in [r.join("di-re"), r.join("../di-re"), r.join("../../di-re")] {
                if cand.join("tools").join("login_proxy.py").exists() {
                    return Some(cand);
                }
            }
        }
        None
    }

    fn find_python() -> Option<PathBuf> {        for c in [
            r"D:\work\tools\Python\Python310\python.exe",
            r"C:\Python310\python.exe",
        ] {
            let p = PathBuf::from(c);
            if p.exists() {
                return Some(p);
            }
        }
        // 退回 PATH 上的 python
        Some(PathBuf::from("python"))
    }

    /// 拉起指定脚本（login_proxy.py 或 qr_login.py）。
    fn launch_script(&mut self, script_name: &str, extra_args: &[&str]) {
        if self.launching {
            return;
        }
        let Some(dire) = Self::find_di_re() else {
            self.message = "找不到 di-re 目录：设环境变量 DI_RE_DIR 指向它".into();
            self.message_bad = true;
            return;
        };
        let script = dire.join("tools").join(script_name);
        if !script.exists() {
            self.message = format!("找不到 {}", script.display());
            self.message_bad = true;
            return;
        }
        let py = Self::find_python().unwrap_or_else(|| PathBuf::from("python"));

        let mut cmd = Command::new(&py);
        cmd.arg(&script);
        for a in extra_args {
            cmd.arg(a);
        }
        cmd.current_dir(&dire);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NEW_CONSOLE：让用户能看到登录器的提示（且不阻塞 GUI）
            cmd.creation_flags(0x0000_0010);
        }
        match cmd.spawn() {
            Ok(child) => {
                self.launching = true;
                self.message = format!(
                    "已启动 {script_name}（pid {}）。按窗口提示操作，完成后回到这里点「我已登录」。",
                    child.id()
                );
                self.message_bad = false;
            }
            Err(e) => {
                self.message = format!("启动登录器失败：{e}");
                self.message_bad = true;
            }
        }
    }

    /// 账号密码登录：打开官方登录页（浏览器）
    fn launch_password_login(&mut self) {
        // k178 第 1 点：之前这里拉起 di-re 的 login_proxy.py（Python + Playwright），
        // 但发布包里没有 di-re，程序又是 single-exe，所以必定报「找不到 di-re 目录」。
        //
        // di-re 已论证：URS 登录走的是 iframe 桥 + 浏览器指纹 + 人机校验，
        // HTTP 直连全部 401，必须用真实浏览器。那就直接调
        // 系统默认浏览器打开官方登录页 —— 不需要 Python，也不需要 di-re。
        const LOGIN_URL: &str = "https://di.cbg.163.com/cgi/mweb/show_login";
        match Command::new("cmd").args(["/C", "start", "", LOGIN_URL]).spawn() {
            Ok(_) => {
                self.launching = true;
                self.message =
                    "已在浏览器打开官方登录页：登录完成后回到这里点「我已登录」".into();
                self.message_bad = false;
            }
            Err(e) => {
                self.message = format!("打开浏览器失败：{e}");
                self.message_bad = true;
            }
        }
    }

    /// 扫码登录（纯 Rust）：调 mpay 二维码 API，图直接拿到本地显示。
    /// 不再拉起 `qr_login.py` —— k139 要求扫码不用 Python 实现。
    fn start_qr_native(&mut self) {
        // device_id 从 di-re 那套自动发现里取不到时传 None，服务端会返回 1311，
        // 界面上会原样提示（这正是"先跑一次启动器"的判据）。
        let dev = discover_mpay_device_id();
        self.qr.start(dev.as_deref());
        self.qr_tex = None; // 重新生成后纹理要重建
        self.launching = false;
        self.message = self.qr.hint();
        self.message_bad = matches!(self.qr.stage, qr_login::QrStage::Failed(_));
    }

    /// 每帧调一次：推进扫码状态机，并在拿到图后上传成 egui 纹理。
    fn tick_qr(&mut self, ctx: &egui::Context) {
        if !matches!(
            self.qr.stage,
            qr_login::QrStage::Waiting { .. } | qr_login::QrStage::Scanned { .. }
        ) {
            return;
        }
        let before = std::mem::discriminant(&self.qr.stage);
        if self.qr.poll() {
            let after = std::mem::discriminant(&self.qr.stage);
            self.message = self.qr.hint();
            self.message_bad = false;
            // k193：换到 ticket 的那一刻就把账号落盘，这样点「我已登录」不必干等外部脚本。
            // （之前 account.json 只有 di-re 的 Python 脚本会写，改成系统浏览器后没人写了）
            if before != after {
                if let Some(t) = self.qr.ticket.clone() {
                    let acc = auth::AccountInfo::from_qr_ticket(&t);
                    if let Err(e) = acc.save() {
                        self.message = format!("扫码成功，但写 account.json 失败：{e}");
                        self.message_bad = true;
                    } else {
                        self.account = Some(acc);
                    }
                }
            }
        }
        // 图第一次可用时上传纹理（服务端给的是 PNG，直接交给 image 解）
        if self.qr_tex.is_none() {
            if let Some(png) = &self.qr.png {
                if let Ok(img) = image::load_from_memory(png) {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    let ci = egui::ColorImage {
                        size: [w as usize, h as usize],
                        pixels: rgba
                            .pixels()
                            .map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
                            .collect(),
                        ..Default::default()
                    };
                    self.qr_tex =
                        Some(ctx.load_texture("login_qr", ci, egui::TextureOptions::NEAREST));
                }
            }
        }
    }

    /// 用户点「我已登录」：重读 account.json，再绑定角色数据。
    fn finish_login(&mut self) {
        self.launching = false;
        self.account = AccountInfo::load();
        let Some(acc) = self.account.clone() else {
            self.message = "还没读到 account.json：确认登录器已成功登录".into();
            self.message_bad = true;
            return;
        };
        if !acc.is_logged_in() {
            self.message = "account.json 显示未登录：登录器可能还没完成登录".into();
            self.message_bad = true;
            return;
        }
        let acc_name = acc.name();
        self.reload();
        let Some(p) = self.data.as_ref() else {
            self.message = format!(
                "账号已登录（{}），但缺少 player.json，无法绑定角色",
                acc_name
            );
            self.message_bad = false;
            return;
        };
        match auth::try_bind(p, self.kind) {
            Ok(s) => {
                if let Err(e) = s.save() {
                    self.message = e;
                    self.message_bad = true;
                    return;
                }
                // k193：登录成功要给出明确的下一步，而不是让用户停在原地。
                self.message = format!(
                    "登录成功：{} · 账号 {}\n                     已绑定当前角色，左侧菜单已解锁。点顶栏「◉ {}」可进「我的资产」查看详细数据。",
                    s.summary(),
                    acc_name,
                    if s.role_name.is_empty() { "角色" } else { &s.role_name }
                );
                self.message_bad = false;
                self.session = Some(s);
            }
            Err(e) => {
                self.message = format!("账号已登录（{}），但角色数据不可用：{e}", acc_name);
                self.message_bad = false;
            }
        }
    }

    fn bind_local(&mut self) {
        let Some(p) = &self.data else {
            self.message = "没有数据可绑定".into();
            self.message_bad = true;
            return;
        };
        match auth::try_bind(p, LoginKind::LocalCapture) {
            Ok(s) => {
                if let Err(e) = s.save() {
                    self.message = e;
                    self.message_bad = true;
                    return;
                }
                self.message = format!("已绑定：{}", s.summary());
                self.message_bad = false;
                self.session = Some(s);
            }
            Err(e) => {
                self.message = e;
                self.message_bad = true;
            }
        }
    }

    fn do_unbind(&mut self) {
        Session::clear();
        self.session = None;
        self.message = "已解除绑定（player.json 不受影响）".into();
        self.message_bad = false;
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // 扫码状态机每帧推进一次（内部自带限速，约 1.5s 轮询一次）。
        self.tick_qr(ui.ctx());
        ScrollArea::vertical()
            .id_source("login_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(16.0);
                let w = ui.available_width().min(920.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(w, ui.available_height()),
                    Layout::top_down(Align::Min),
                    |ui| {
                        self.header(ui);
                        ui.add_space(12.0);
                        self.kind_tabs(ui);
                        ui.add_space(10.0);
                        match self.kind {
                            LoginKind::LocalCapture => self.local_panel(ui),
                            LoginKind::Password => self.online_panel(ui, LoginKind::Password),
                            LoginKind::QrCode => self.online_panel(ui, LoginKind::QrCode),
                        }
                        ui.add_space(10.0);
                        self.account_card(ui);
        // k193：登录后显示「角色确认」卡 —— 让用户看清明细再进主界面。
        self.role_confirm_card(ui);
                        ui.add_space(10.0);
                        self.status_line(ui);
                        ui.add_space(20.0);
                    },
                );
            });
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("✦").size(18.0).color(theme::GOLD));
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("登录")
                        .size(17.0)
                        .strong()
                        .color(theme::GOLD2),
                );
                ui.label(
                    RichText::new("账号密码 / 扫码 / 本机数据 —— 三种方式都可用")
                        .size(10.5)
                        .color(theme::DIM2),
                );
            });
        });
    }

    fn kind_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for k in [
                LoginKind::Password,
                LoginKind::QrCode,
                LoginKind::LocalCapture,
            ] {
                let on = self.kind == k;
                let label = k.label();
                let w = label.chars().count() as f32 * 13.0 + 30.0;
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(w, 32.0), egui::Sense::click());
                let p = ui.painter();
                let bg = if on {
                    Color32::from_rgb(0x26, 0x1d, 0x11)
                } else {
                    Color32::from_rgb(0x16, 0x13, 0x0f)
                };
                p.rect_filled(rect, CornerRadius::same(5), bg);
                p.rect_stroke(
                    rect,
                    CornerRadius::same(5),
                    Stroke::new(1.0, if on { theme::GOLD } else { theme::LINE }),
                    egui::StrokeKind::Inside,
                );
                p.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    FontId::proportional(12.5),
                    if on { theme::GOLD2 } else { theme::DIM },
                );
                if resp.clicked() {
                    self.kind = k;
                }
                ui.add_space(6.0);
            }
        });
    }

    // ---------------- 账号密码 / 扫码 ----------------
    fn online_panel(&mut self, ui: &mut egui::Ui, kind: LoginKind) {
        let mut want_launch = false;
        let mut want_done = false;

        card(ui, |ui| {
            widgets::sect_title(ui, kind.label(), Some("走官方登录页"));
            ui.label(RichText::new(kind.hint()).size(11.0).color(theme::DIM));

            ui.add_space(8.0);
            let steps = match kind {
                LoginKind::QrCode => {
                    "1) 点「生成二维码」，二维码会直接显示在下方（纯本地生成，不弹终端）\n\
                     2) 用手机「暗黑不朽」客户端或网易大神扫码，并在手机上确认\n\
                     3) 状态变成「已确认」后，点「我已登录」"
                }
                _ => {
                    "登录在系统浏览器里完成，本工具不接触你的密码。\n\
                     登录窗口关掉后，回到这里点「我已登录」即可。"
                }
            };
            ui.label(RichText::new(steps).size(10.0).color(theme::DIM2));

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let launch_label = match kind {
                    LoginKind::QrCode => "生成二维码",
                    _ => "打开登录窗口",
                };
                if primary_button(ui, launch_label) {
                    want_launch = true;
                }
                ui.add_space(8.0);
                if secondary_button(ui, "我已登录") {
                    want_done = true;
                }
                ui.add_space(8.0);
                if secondary_button(ui, "重新读取账号") {
                    self.account = AccountInfo::load();
                }
            });

            if self.launching {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("●").size(10.0).color(theme::ORANGE));
                    ui.label(
                        RichText::new("等待登录完成…（在浏览器里操作）")
                            .size(10.5)
                            .color(theme::ORANGE),
                    );
                });
            }

            ui.add_space(10.0);
            let note = match kind {
                LoginKind::QrCode => {
                    "二维码来自 mpay 官方接口（create_login / image / query），\n\
                     有效期约 2 分钟；过期就再点一次「生成二维码」。"
                }
                _ => {
                    "⚠ 为什么必须用浏览器：网易 URS 登录靠页面内 iframe 桥 + 浏览器指纹\n\
                     + 人机校验（webzjcookiecheck / utid），不是一个能被脚本直接调用的接口。"
                }
            };
            ui.label(RichText::new(note).size(9.5).color(theme::DIM2));

            // ---- 二维码显示区（k139：图直接显示在界面里，不再弹终端） ----
            if matches!(kind, LoginKind::QrCode) {
                ui.add_space(12.0);
                if let Some(tex) = &self.qr_tex {
                    // 服务端给的是 390×390，这里按 260 显示（够扫，又不撑爆版面）
                    let side = 260.0;
                    ui.add(
                        egui::Image::new((tex.id(), egui::Vec2::splat(side)))
                            .texture_options(egui::TextureOptions::NEAREST),
                    );
                } else if self.qr.has_png() {
                    ui.label(
                        RichText::new("二维码已下载，正在解码显示…")
                            .size(10.0)
                            .color(theme::DIM2),
                    );
                } else if matches!(self.qr.stage, qr_login::QrStage::Idle) {
                    ui.label(
                        RichText::new("尚未生成二维码")
                            .size(10.5)
                            .color(theme::DIM2),
                    );
                }
                // 状态机自己的提示（等待 / 已扫 / 已确认 / 失败）
                let h = self.qr.hint();
                let bad = matches!(self.qr.stage, qr_login::QrStage::Failed(_));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(h)
                        .size(10.5)
                        .color(if bad { theme::RED } else { theme::ORANGE }),
                );
                if let Some(e) = &self.qr.last_error {
                    ui.label(RichText::new(e).size(9.5).color(theme::DIM2));
                }
                // 换票失败时把服务端原文（含 code）显示出来，便于排查
                if let Some(e) = &self.qr.last_ticket_error {
                    ui.label(
                        RichText::new(format!("换票返回：{e}"))
                            .size(9.0)
                            .color(theme::DIM2),
                    );
                }
            }
        });

        if want_launch {
            match kind {
                // k139：扫码改为纯 Rust 实现（WinHTTP 直连 mpay），不再拉 Python。
                LoginKind::QrCode => self.start_qr_native(),
                _ => self.launch_password_login(),
            }
        }
        if want_done {
            self.finish_login();
        }
    }

    // ---------------- 本机数据 ----------------
    fn local_panel(&mut self, ui: &mut egui::Ui) {
        let data = self.data.clone();
        let path = self
            .data_path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "（本机还没有角色数据）".into());
        let bound = match (&data, &self.session) {
            (Some(d), Some(s)) => s.matches(d),
            _ => false,
        };
        let session = self.session.clone();
        let account_name = self.account.as_ref().filter(|a| a.is_logged_in()).map(|a| a.name());

        let mut want_bind = false;
        let mut want_unbind = false;
        let mut want_reload = false;

        card(ui, |ui| {
            widgets::sect_title(ui, "本机数据", Some("无需账号"));
            ui.horizontal(|ui| {
                ui.label(RichText::new("数据文件").size(10.5).color(theme::DIM));
                ui.add_space(6.0);
                ui.label(RichText::new(&path).size(10.5).color(theme::VALUE));
            });
            ui.add_space(8.0);

            match data.as_ref() {
                Some(d) => {
                    character_card(ui, d);
                    ui.add_space(9.0);
                    ui.horizontal_wrapped(|ui| {
                        widgets::tag(ui, &format!("属性 {}", d.stat_total));
                        widgets::tag(ui, &format!("物品 {}", d.item_total));
                        widgets::tag(ui, &format!("传奇宝石 {}", d.gem_total));
                        if let Some(a) = &account_name {
                            widgets::tag(ui, &format!("账号 {}", a));
                        }
                    });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if bound {
                            if secondary_button(ui, "解除绑定") {
                                want_unbind = true;
                            }
                            ui.add_space(8.0);
                            if secondary_button(ui, "重新读取数据") {
                                want_reload = true;
                            }
                        } else {
                            if primary_button(ui, "绑定为本机账号") {
                                want_bind = true;
                            }
                            ui.add_space(8.0);
                            if secondary_button(ui, "重新读取数据") {
                                want_reload = true;
                            }
                        }
                    });
                    if let Some(s) = &session {
                        if !s.matches(d) {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(
                                    "⚠ 数据已变化（角色/账号/数量不一致），请重新绑定以刷新会话",
                                )
                                .size(10.5)
                                .color(theme::ORANGE),
                            );
                        }
                    }
                }
                None => {
                    ui.label(
                        RichText::new(
                            "找不到 player.json。运行一次：\n\
                             python di-re/tools/export_player_for_codex.py",
                        )
                        .size(11.0)
                        .color(theme::ORANGE),
                    );
                    ui.add_space(8.0);
                    if secondary_button(ui, "重新查找") {
                        want_reload = true;
                    }
                }
            }
        });

        if want_bind {
            self.bind_local();
        }
        if want_unbind {
            self.do_unbind();
        }
        if want_reload {
            self.reload();
        }
    }

    /// 账号身份卡（登录成功后显示）
    /// 角色确认卡（k193）：登录并绑定后，把角色明细摊开让用户确认。
    ///
    /// 现状说明：本工具的角色数据来自本机 `player.json` 快照，**没有服务器角色列表**，
    /// 所以这里不是「选角色」而是「确认当前角色 + 给出入口」。
    /// 重新扫描本机角色快照，并选中当前正在用的那份（k193）。
    fn rescan_snapshots(&mut self) {
        self.snapshots = crate::data::player::scan_snapshots();
        // 让选中项对齐到当前 data_path
        if let Some(cur) = &self.data_path {
            if let Some(i) = self.snapshots.iter().position(|s| &s.path == cur) {
                self.snap_pick = i;
                return;
            }
        }
        // 否则默认选第一份
        self.snap_pick = 0;
        if let Some(s) = self.snapshots.first() {
            if let Some((d, p)) = crate::data::player::PlayerData::load_from(&s.path) {
                self.data = Some(d);
                self.data_path = Some(p);
            }
        }
    }

    /// 切换到选中的快照。
    fn apply_snapshot(&mut self, idx: usize) {
        let Some(s) = self.snapshots.get(idx) else { return };
        let Some((d, p)) = crate::data::player::PlayerData::load_from(&s.path) else {
            self.message = format!("读不了快照：{}", s.file);
            self.message_bad = true;
            return;
        };
        self.data = Some(d);
        self.data_path = Some(p);
        self.snap_pick = idx;
        // 数据换了，旧 session 的指纹对不上，需要重新绑定
        if let Some(acc) = self.account.clone() {
            if acc.is_logged_in() {
                if let Some(d) = self.data.as_ref() {
                    if let Ok(s2) = auth::try_bind(d, self.kind) {
                        let _ = s2.save();
                        self.session = Some(s2);
                        self.message = format!("已切换到：{}", s.role_name);
                        self.message_bad = false;
                        return;
                    }
                }
            }
        }
        self.message = format!(
            "已切换数据源：{} —— 点「我已登录」完成绑定",
            s.role_name
        );
        self.message_bad = false;
    }

    fn role_confirm_card(&mut self, ui: &mut egui::Ui) {
        // 未登录也要能选快照 —— 否则用户没法先挑角色再登录。
        let has_snap = !self.snapshots.is_empty();
        let session_ok = self
            .session
            .as_ref()
            .zip(self.data.as_ref())
            .map(|(s, d)| s.matches(d))
            .unwrap_or(false);
        if !has_snap && !session_ok {
            return;
        }
        let s_opt = self.session.clone();
        let d_opt = self.data.clone();
        card(ui, |ui| {
            widgets::sect_title(ui, "角色确认", Some("数据来自本机快照"));
            ui.add_space(6.0);
            // ---- 多快照选择器（k193 方案 A）----
            // 本机所有 player*.json 都能选；切换即换数据源并重新绑定。
            let mut want_switch: Option<usize> = None;
            if self.snapshots.len() > 0 {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("本机角色").size(10.0).color(theme::DIM2));
                    for (i, sn) in self.snapshots.clone().iter().enumerate() {
                        let on = i == self.snap_pick;
                        let label = if sn.role_name.is_empty() {
                            sn.file.clone()
                        } else {
                            format!("{}（{}）", sn.role_name, sn.file)
                        };
                        if widgets::tab_button(ui, &label, on) && !on {
                            want_switch = Some(i);
                        }
                    }
                    if self.snapshots.len() <= 1 {
                        if ui.small_button("重新扫描").clicked() {
                            self.rescan_snapshots();
                        }
                    } else if ui.small_button("重新扫描").clicked() {
                        self.rescan_snapshots();
                    }
                });
                if let Some(i) = want_switch {
                    self.apply_snapshot(i);
                }
                ui.add_space(6.0);
            }

            // 角色主信息
            if let (Some(s), Some(d)) = (&s_opt, &d_opt) {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(if s.role_name.is_empty() { "未知角色" } else { &s.role_name })
                            .size(15.0)
                            .strong()
                            .color(theme::GOLD2),
                    );
                    ui.add_space(10.0);
                    if !s.class_name.is_empty() {
                        widgets::tag(ui, &s.class_name);
                    }
                    if !s.server.is_empty() {
                        widgets::tag(ui, &format!("区服 {}", s.server));
                    }
                });
                ui.add_space(4.0);
                let h = &d.hero;
                ui.horizontal_wrapped(|ui| {
                    if let Some(v) = crate::data::player::num(&h.level) {
                        widgets::tag(ui, &format!("等级 {}", v));
                    }
                    if let Some(v) = crate::data::player::num(&h.paragon_level) {
                        widgets::tag(ui, &format!("巅峰 {}", v));
                    }
                    if let Some(v) = crate::data::player::num(&h.combat_rating) {
                        widgets::tag(ui, &format!("战斗等级 {}", v));
                    }
                    if let Some(v) = crate::data::player::num(&h.resonance) {
                        widgets::tag(ui, &format!("共鸣 {}", v));
                    }
                    widgets::tag(ui, &format!("属性 {} 项", d.core_stats.len()));
                    widgets::tag(ui, &format!("物品 {} 件", d.items.len()));
                    widgets::tag(ui, &format!("宝石 {} 颗", d.gems.len()));
                });
            } else {
                ui.label(
                    RichText::new("选一个角色后登录，即可绑定该角色的数据。")
                        .size(11.0)
                        .color(theme::DIM),
                );
            }
            ui.add_space(10.0);
            ui.label(
                RichText::new(
                    "多角色说明：本工具列出 data/ 下所有 player*.json 快照。\n切角色需要重新抓取该角色的 player.json（游戏内换角色后再抓一次）。\n不直接读服务器角色列表的原因见 di-re 文档「角色列表与切换」一节。",
                )
                .size(10.0)
                .color(theme::DIM2),
            );
        });
    }

    fn account_card(&mut self, ui: &mut egui::Ui) {
        let Some(acc) = self.account.clone() else {
            return;
        };
        if !acc.is_logged_in() {
            return;
        }
        card(ui, |ui| {
            widgets::sect_title(ui, "账号", Some("已登录"));
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(acc.name())
                        .size(14.0)
                        .strong()
                        .color(theme::GOLD2),
                );
                ui.add_space(8.0);
                if let Some(m) = &acc.account.urs_md5 {
                    widgets::tag(ui, &format!("urs_md5 {}", &m[..m.len().min(10)]));
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for (k, v) in acc.details() {
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(0x1a, 0x15, 0x10))
                        .stroke(Stroke::new(1.0, theme::LINE))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(egui::Margin::symmetric(8, 3))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(k).size(9.5).color(theme::DIM2));
                                ui.add_space(4.0);
                                ui.label(RichText::new(v).size(10.5).color(theme::TEXT));
                            });
                        });
                    ui.add_space(5.0);
                }
            });
        });
    }

    fn status_line(&mut self, ui: &mut egui::Ui) {
        if self.message.is_empty() {
            return;
        }
        ui.horizontal(|ui| {
            let color = if self.message_bad {
                theme::RED
            } else {
                theme::GREEN
            };
            ui.label(RichText::new("●").size(10.0).color(color));
            ui.add_space(3.0);
            ui.label(RichText::new(&self.message).size(11.0).color(color));
        });
    }
}

/// 角色卡（头像 + 名字 + 职业 + 关键数值）
fn character_card(ui: &mut egui::Ui, d: &PlayerData) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x12, 0x0f, 0x0b))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x2a, 0x22, 0x18)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(11))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(52.0, 52.0), egui::Sense::hover());
                let mut mesh = egui::epaint::Mesh::default();
                let hi = Color32::from_rgb(0xb8, 0x93, 0x4c);
                let lo = Color32::from_rgb(0x33, 0x24, 0x12);
                mesh.colored_vertex(rect.left_top(), hi);
                mesh.colored_vertex(rect.right_top(), hi);
                mesh.colored_vertex(rect.left_bottom(), lo);
                mesh.colored_vertex(rect.right_bottom(), lo);
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(1, 3, 2);
                ui.painter().add(egui::epaint::Shape::mesh(mesh));
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "角",
                    FontId::proportional(20.0),
                    Color32::from_rgba_unmultiplied(0, 0, 0, 160),
                );
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(if d.hero.name.is_empty() {
                            "未知角色"
                        } else {
                            &d.hero.name
                        })
                        .size(15.0)
                        .strong()
                        .color(theme::GOLD2),
                    );
                    ui.horizontal(|ui| {
                        let cls = d.class_label();
                        if !cls.is_empty() {
                            widgets::tag(ui, &cls);
                        }
                        if let Some(a) = d.account.account_id.as_ref() {
                            let short: String = a
                                .split('@')
                                .next()
                                .unwrap_or(a)
                                .chars()
                                .take(16)
                                .collect();
                            widgets::tag(ui, &short);
                        }
                    });
                });
            });
            ui.add_space(9.0);
            let rows = d.headline();
            if !rows.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    for (k, v) in rows {
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(0x1f, 0x18, 0x11))
                            .stroke(Stroke::new(1.0, theme::LINE))
                            .corner_radius(CornerRadius::same(4))
                            .inner_margin(egui::Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(k).size(9.5).color(theme::DIM2));
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(v)
                                            .size(11.5)
                                            .strong()
                                            .color(theme::GOLD),
                                    );
                                });
                            });
                        ui.add_space(5.0);
                    }
                });
            }
        });
}

fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(Color32::from_rgb(0x1a, 0x16, 0x13))
        .stroke(Stroke::new(1.0, theme::LINE))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::same(12))
        .show(ui, add)
        .inner
}

fn primary_button(ui: &mut egui::Ui, text: &str) -> bool {
    let w = text.chars().count() as f32 * 12.0 + 30.0;
    ui.add_sized(
        [w, 28.0],
        egui::Button::new(
            RichText::new(text)
                .size(12.0)
                .color(Color32::from_rgb(0x14, 0x0f, 0x08)),
        )
        .fill(theme::GOLD)
        .stroke(Stroke::new(1.0, theme::GOLD2)),
    )
    .clicked()
}

fn secondary_button(ui: &mut egui::Ui, text: &str) -> bool {
    let w = text.chars().count() as f32 * 12.0 + 30.0;
    ui.add_sized(
        [w, 28.0],
        egui::Button::new(RichText::new(text).size(12.0).color(theme::TEXT))
            .fill(Color32::from_rgb(0x20, 0x1a, 0x13))
            .stroke(Stroke::new(1.0, theme::LINE2)),
    )
    .clicked()
}

// ---------------------------------------------------------------------------
// mpay device_id 自动发现（纯 Rust，读注册表）
// ---------------------------------------------------------------------------

/// 从注册表读 mpay device_id。
///
/// 已知结论（`di-re` 第 65 轮）：这个值由 mpay 服务端在**首次安装时下发**并落盘，
/// 不是本地算出来的。启动器把它写到
/// `HKCU\Software\FeverGamesFingerprint\unisdk\device`。
///
/// 读不到就返回 `None` —— 调用方传给 API 后服务端会回 1311/1003，
/// 界面提示「先跑一次启动器」，而不是瞎编一个值。
fn discover_mpay_device_id() -> Option<String> {
    // 用 reg.exe 读，避免为一次读取引入额外 Win32 绑定。
    let out = Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\FeverGamesFingerprint\unisdk",
            "/v",
            "device",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    // 输出形如：`    device    REG_SZ    @ByteArray(YW1hd3RzeWFheG9qZHVnZS1k)`
    // 注意：Qt 写进来的是 **base64 包装的 @ByteArray(...)**，不是明文。
    // 解出来才是 `amawtsyaaxojduge-d` 这种真值（2026-12-23 实测确认）。
    for line in text.lines() {
        let t = line.trim();
        if !t.starts_with("device") {
            continue;
        }
        let raw = t.split_whitespace().last()?;
        if raw == "device" || raw.is_empty() {
            continue;
        }
        return Some(decode_qt_bytearray(raw));
    }
    None
}

/// 解开 Qt 的 `@ByteArray(<base64>)` 包装；不是这种形态就原样返回。
fn decode_qt_bytearray(raw: &str) -> String {
    let inner = raw
        .strip_prefix("@ByteArray(")
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(raw);
    // 标准 base64 解码（不引依赖，手写 30 行不值得，这里用一个最小实现）
    if let Some(bytes) = base64_decode(inner) {
        if let Ok(s) = String::from_utf8(bytes) {
            return s;
        }
    }
    inner.to_string()
}

/// 极简 base64 解码（标准字母表，容忍 `=` 填充）。
fn base64_decode(s: &str) -> Option<Vec<u8>> {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::with_capacity(s.len() * 3 / 4 + 3);
    let mut buf: u32 = 0;
    let mut bits = 0u8;
    for c in s.bytes() {
        if c == b'=' || c.is_ascii_whitespace() {
            continue;
        }
        let v = TBL.iter().position(|&x| x == c)? as u32;
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1u32 << bits) - 1;
        }
    }
    Some(out)
}
