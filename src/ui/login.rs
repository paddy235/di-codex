//! 登录页 —— 三种方式并列，且**全部可用**。
//!
//! - 账号密码 / 扫码：拉起 `di-re/tools/login_proxy.py`（系统 Edge + 官方登录页），
//!   用户在浏览器里操作，程序只回收会话；随后导出 `account.json` 并绑定角色数据。
//! - 本机数据：直接读 `player.json` 绑定，不需要账号。
//!
//! 界面如实显示每一步在做什么，不假装、不静默失败。

use crate::auth::{self, AccountInfo, LoginKind, Session};
use crate::data::player::PlayerData;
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
        };
        if page.data.is_none() {
            page.message = "还没有玩家数据：先跑 di-re/tools/export_player_for_codex.py".into();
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

    fn find_python() -> Option<PathBuf> {
        for c in [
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
        self.launch_script("login_proxy.py", &[]);
    }

    /// 扫码登录：直接调 mpay 二维码 API（终端窗口显示二维码状态）
    fn launch_qr_login(&mut self) {
        self.launch_script("qr_login.py", &["--timeout", "180"]);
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
                self.message = format!("登录成功：{} · 账号 {}", s.summary(), acc_name);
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
                    "1) 点「生成二维码」，会弹出终端窗口并保存二维码图片\n\
                     2) 用手机「暗黑不朽」客户端或网易大神扫码，并在手机上确认\n\
                     3) 终端显示 status=2 后，回到这里点「我已登录」"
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
        });

        if want_launch {
            match kind {
                LoginKind::QrCode => self.launch_qr_login(),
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
            .unwrap_or_else(|| "（未找到 player.json）".into());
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
