//! 主界面：顶栏 / 左分类导航 / 中卡片网格 / 右详情 / 底部状态栏。

mod dummy_ground;
mod calc;
mod fonts;
mod login;
mod player;
mod theme;
mod widgets;

use crate::data::{self, Category, Codex, Entry};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, RichText, ScrollArea, Stroke, Vec2,
};

/// 顶层页面。图鉴与木桩训练场并列。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Codex,
    DummyGround,
    /// 2026-12-19 新增：脱离客户端的木桩 DPS 计算器（公式逆向版）
    Calc,
    /// 2026-12-22 新增：登录 / 绑定玩家
    Login,
    /// 2026-12-22 新增：玩家面板（登录后可见）
    Player,
}

pub struct CodexApp {
    codex: Codex,
    categories: Vec<Category>,
    active_category: String,
    search: String,
    entries: Vec<Entry>,
    selected: usize,
    status: String,
    page: Page,
    ground: dummy_ground::DummyGround,
    calc: calc::CalcPage,
    login: login::LoginPage,
    player: player::PlayerPage,
}

impl CodexApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        fonts::install(&cc.egui_ctx);
        theme::install(&cc.egui_ctx);

        let codex = match Codex::open() {
            Ok(c) => c,
            Err(e) => panic!("数据库初始化失败: {e}"),
        };
        let mut categories = codex.categories.clone();
        if categories.is_empty() {
            categories.push(Category {
                code: "set".into(),
                name: "绿装套装".into(),
                glyph: "套".into(),
                count: 0,
            });
        }
        let active = categories[0].code.clone();
        let entries = codex.entries(&active, "", "").unwrap_or_default();
        let status = format!(
            "条目 {} · 属性 {}",
            codex.total_entries, codex.total_stats
        );

        // 启动页：默认图鉴；`--page login|player|calc|dummy|codex` 可指定（便于自检/截图）。
        let page = match std::env::args().find_map(|a| {
            a.strip_prefix("--page=").map(|s| s.to_string())
        }) {
            Some(v) => match v.as_str() {
                "login" => Page::Login,
                "player" => Page::Player,
                "calc" => Page::Calc,
                "dummy" => Page::DummyGround,
                _ => Page::Codex,
            },
            None => Page::Codex,
        };

        Self {
            codex,
            categories,
            active_category: active,
            search: String::new(),
            entries,
            selected: 0,
            status,
            page,
            ground: dummy_ground::DummyGround::default(),
            calc: calc::CalcPage::default(),
            login: login::LoginPage::default(),
            player: player::PlayerPage::default(),
        }
    }

    fn reload(&mut self) {
        match self.codex.entries(&self.active_category, &self.search, "") {
            Ok(v) => {
                self.entries = v;
                self.selected = 0;
            }
            Err(e) => self.status = format!("查询失败: {e}"),
        }
    }

    // ---------------- 顶栏 ----------------
    fn top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top")
            .exact_height(46.0)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x12, 0x0e, 0x09))
                    .inner_margin(egui::Margin::symmetric(14, 0))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // 品牌
                    ui.add_space(2.0);
                    ui.label(RichText::new("✦").size(15.0).color(theme::GOLD));
                    ui.label(
                        RichText::new("暗黑不朽图鉴")
                            .size(14.5)
                            .strong()
                            .color(theme::GOLD2),
                    );
                    ui.add_space(14.0);

                    // 搜索
                    let w = 360.0_f32.min(ui.available_width() * 0.4);
                    let resp = ui.add_sized(
                        [w, 26.0],
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text("搜索套装 / 传奇 / 宝石 / 宠物 / 符文…")
                            .text_color(theme::TEXT)
                            .margin(Vec2::new(6.0, 5.0)),
                    );
                    if resp.changed() {
                        self.reload();
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new("v0.1")
                                .size(10.0)
                                .color(theme::DIM2),
                        );
                        ui.add_space(8.0);

                        // 页面切换：木桩训练场 / 图鉴
                        for (label, page) in [
                            ("伤害计算器", Page::Calc),
                            ("木桩训练场", Page::DummyGround),
                            ("图鉴", Page::Codex),
                            ("玩家", Page::Player),
                            ("登录", Page::Login),
                        ] {
                            let on = self.page == page;
                            let w = label.chars().count() as f32 * 12.5 + 22.0;
                            let (rect, resp) = ui.allocate_exact_size(
                                Vec2::new(w, 26.0),
                                egui::Sense::click(),
                            );
                            if on {
                                ui.painter().rect_filled(
                                    rect,
                                    CornerRadius::same(4),
                                    Color32::from_rgb(0x1c, 0x16, 0x10),
                                );
                                ui.painter().rect_stroke(
                                    rect,
                                    CornerRadius::same(4),
                                    Stroke::new(1.0, theme::LINE2),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                label,
                                FontId::proportional(12.0),
                                if on { theme::GOLD2 } else { theme::DIM },
                            );
                            if resp.clicked() {
                                self.page = page;
                            }
                        }
                    });
                });
            });
    }

    // ---------------- 底部状态栏 ----------------
    fn status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .exact_height(24.0)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x08, 0x07, 0x06))
                    .inner_margin(egui::Margin::symmetric(13, 0))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(5.0, 5.0), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(rect.center(), 2.5, Color32::from_rgb(0x4a, 0x8f, 0x5c));
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!("数据库 {}", data::seed::db_path().display()))
                            .size(10.0)
                            .color(theme::DIM2),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new(&self.status).size(10.0).color(theme::DIM2));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("离线运行 · 无需运行库 · Rust/egui")
                                .size(10.0)
                                .color(theme::DIM2),
                        );
                    });
                });
            });
    }

    // ---------------- 左侧分类 ----------------
    fn nav(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("nav")
            .exact_width(210.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x0d, 0x0a, 0x07))
                    .inner_margin(egui::Margin::symmetric(0, 8))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(ctx, |ui| {
                ui.add_space(2.0);
                widgets::section_label(ui, "分类", 15.0);
                let cats = self.categories.clone();
                let mut clicked: Option<String> = None;
                for (i, c) in cats.iter().enumerate() {
                    let on = c.code == self.active_category;
                    if widgets::nav_item(ui, c, on, i) {
                        clicked = Some(c.code.clone());
                    }
                }
                ui.add_space(8.0);
                ui.painter().hline(
                    ui.max_rect().x_range().shrink(15.0),
                    ui.cursor().top(),
                    Stroke::new(1.0, theme::LINE),
                );
                ui.add_space(8.0);
                widgets::section_label(ui, "工具", 15.0);
                widgets::tool_item(ui, "⚙", "数据来源", 5);
                widgets::tool_item(ui, "↻", "更新日志", 3);

                if let Some(code) = clicked {
                    self.active_category = code;
                    self.search.clear();
                    self.reload();
                }
            });
    }

    // ---------------- 中间列表 ----------------
    fn main_area(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::BG))
            .show(ctx, |ui| {
                self.filter_bar(ui);
                let sel = self.selected;
                let mut new_sel = sel;
                let entries = self.entries.clone();

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(12.0);
                        let avail = ui.available_width() - 28.0;
                        let cols = ((avail + 10.0) / 208.0).floor().max(1.0) as usize;
                        let card_w = (avail - (cols as f32 - 1.0) * 10.0) / cols as f32;

                        for chunk in entries.chunks(cols) {
                            ui.horizontal(|ui| {
                                ui.add_space(14.0);
                                for (j, e) in chunk.iter().enumerate() {
                                    let idx = (chunk.as_ptr() as usize - entries.as_ptr() as usize)
                                        / std::mem::size_of::<Entry>()
                                        + j;
                                    if widgets::entry_card(ui, e, card_w, idx == sel) {
                                        new_sel = idx;
                                    }
                                }
                            });
                            ui.add_space(10.0);
                        }
                        ui.add_space(14.0);
                    });
                self.selected = new_sel;
            });
    }

    fn filter_bar(&mut self, ui: &mut egui::Ui) {
        egui::Frame::NONE
            .fill(Color32::from_rgb(0x10, 0x0d, 0x09))
            .inner_margin(egui::Margin::symmetric(14, 9))
            .stroke(Stroke::new(0.0, Color32::TRANSPARENT))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let cat_name = self
                        .categories
                        .iter()
                        .find(|c| c.code == self.active_category)
                        .map(|c| c.name.clone())
                        .unwrap_or_default();
                    widgets::chip(ui, &format!("全部{cat_name}"), true, true);
                    widgets::chip(ui, "野蛮人", false, true);
                    widgets::chip(ui, "头部", false, false);

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        widgets::plain_tag(ui, "每页 24 ▾");
                        widgets::plain_tag(ui, "排序：稀有度 ▾");
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!("共 {} 条", self.entries.len()))
                                .size(10.5)
                                .color(theme::DIM2),
                        );
                    });
                });
            });
        ui.painter().hline(
            ui.max_rect().x_range(),
            ui.cursor().top(),
            Stroke::new(1.0, theme::LINE),
        );
        ui.add_space(1.0);
    }

    // ---------------- 右侧详情 ----------------
    fn detail(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("detail")
            .exact_width(372.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x0d, 0x0a, 0x07))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(ctx, |ui| {
                let entry = self.entries.get(self.selected).cloned();
                let Some(e) = entry else {
                    ui.add_space(20.0);
                    ui.label(RichText::new("没有可显示的条目").color(theme::DIM));
                    return;
                };

                // 头部
                egui::Frame::NONE
                    .inner_margin(egui::Margin::symmetric(13, 11))
                    .stroke(Stroke::new(1.0, theme::LINE))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            widgets::portrait(ui, &e, 58.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&e.name)
                                        .size(14.5)
                                        .strong()
                                        .color(Color32::from_rgb(0xf2, 0xe6, 0xce)),
                                );
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(&e.subtitle)
                                        .size(10.5)
                                        .color(theme::DIM2),
                                );
                            });
                        });
                    });

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::NONE
                            .inner_margin(egui::Margin::symmetric(13, 11))
                            .show(ui, |ui| {
                                // 属性
                                widgets::sect_title(ui, "属性数值", Some("基础值 · 60 级"));
                                egui::Frame::NONE
                                    .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
                                    .corner_radius(CornerRadius::same(5))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        for s in &e.stats {
                                            widgets::stat_row(ui, s);
                                        }
                                    });
                                ui.add_space(11.0);

                                // 套装效果
                                if !e.bonuses.is_empty() {
                                    widgets::sect_title(
                                        ui,
                                        "套装效果",
                                        Some(&format!("已生效 {} / {} 件", e.set_active, e.set_pieces)),
                                    );
                                    for b in &e.bonuses {
                                        widgets::bonus_row(ui, b);
                                    }
                                    ui.add_space(11.0);
                                }

                                // 说明
                                widgets::sect_title(ui, "说明", None);
                                ui.label(
                                    RichText::new(&e.desc).size(11.0).color(theme::DIM),
                                );
                                ui.add_space(11.0);

                                // 获取
                                if !e.source.is_empty() {
                                    widgets::sect_title(ui, "获取途径", None);
                                    widgets::source_row(ui, &e.source);
                                    ui.add_space(11.0);
                                }

                                // 标签
                                if !e.tags.is_empty() {
                                    widgets::sect_title(ui, "标签", None);
                                    ui.horizontal_wrapped(|ui| {
                                        for t in &e.tags {
                                            widgets::tag(ui, t);
                                        }
                                    });
                                }
                                ui.add_space(16.0);
                            });
                    });
            });
    }
}

impl eframe::App for CodexApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.top_bar(ctx);
        self.status_bar(ctx);
        match self.page {
            Page::Codex => {
                self.nav(ctx);
                self.detail(ctx);
                self.main_area(ctx);
            }
            Page::DummyGround => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.fill(theme::BG).inner_margin(egui::Margin::same(12)))
                    .show(ctx, |ui| {
                        self.ground.ui(ui);
                    });
            }
            Page::Calc => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.fill(theme::BG).inner_margin(egui::Margin::same(12)))
                    .show(ctx, |ui| {
                        self.calc.ui(ui);
                    });
            }
            Page::Login => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.fill(theme::BG).inner_margin(egui::Margin::same(12)))
                    .show(ctx, |ui| {
                        self.login.ui(ui);
                        if let Some(s) = &self.login.session {
                            self.status = format!("已登录：{}", s.summary());
                        }
                    });
            }
            Page::Player => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.fill(theme::BG).inner_margin(egui::Margin::same(12)))
                    .show(ctx, |ui| {
                        // 未登录时不显示玩家数据，直接引导去登录页。
                        let bound = match (&self.login.session, &self.login.data) {
                            (Some(s), Some(d)) => s.matches(d),
                            _ => false,
                        };
                        if bound {
                            let s = self.login.session.clone().unwrap();
                            let d = self.login.data.clone().unwrap();
                            self.player.ui(ui, &d, &s);
                        } else {
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgb(0x1a, 0x16, 0x13))
                                .stroke(egui::Stroke::new(1.0, theme::LINE))
                                .corner_radius(egui::CornerRadius::same(7))
                                .inner_margin(egui::Margin::same(16))
                                .show(ui, |ui| {
                                    ui.add_space(10.0);
                                    ui.label(
                                        egui::RichText::new("还没有绑定玩家")
                                            .size(15.0)
                                            .strong()
                                            .color(theme::GOLD2),
                                    );
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new(
                                            "去「登录」页绑定本机抓取到的玩家数据。",
                                        )
                                        .size(11.0)
                                        .color(theme::DIM),
                                    );
                                    ui.add_space(10.0);
                                    if ui
                                        .add_sized(
                                            [140.0, 28.0],
                                            egui::Button::new(
                                                egui::RichText::new("前往登录")
                                                    .size(12.0)
                                                    .color(egui::Color32::from_rgb(
                                                        0x14, 0x0f, 0x08,
                                                    )),
                                            )
                                            .fill(theme::GOLD),
                                        )
                                        .clicked()
                                    {
                                        self.page = Page::Login;
                                    }
                                    ui.add_space(10.0);
                                });
                        }
                    });
            }
        }
    }
}
