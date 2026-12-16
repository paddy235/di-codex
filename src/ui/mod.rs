//! 主界面：顶栏 / 左分类导航 / 中卡片网格 / 右详情 / 底部状态栏。

mod fonts;
mod icons;
mod theme;
mod widgets;

use crate::data::{self, Category, Codex, Entry};
use eframe::egui::{
    self, Align, Color32, Rounding, FontId, Layout, RichText, ScrollArea, Stroke, Vec2,
};

pub struct CodexApp {
    codex: Codex,
    categories: Vec<Category>,
    active_category: String,
    search: String,
    /// 宝石页的「最高星级」筛选：None=全部，Some(5/2/1)=只看该档。
    star_filter: Option<i32>,
    /// 请求在下一帧重载列表（筛选变化时置位）。
    pending_reload: bool,
    entries: Vec<Entry>,
    selected: usize,
    status: String,
    icons: icons::IconCache,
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
        let active_category = categories[0].code.clone();
        let mut entries = codex.entries(&active_category, "", "").unwrap_or_default();
        let mut icons = icons::IconCache::new();
        bind_icons(&mut entries, &mut icons, &cc.egui_ctx);
        let status = format!(
            "条目 {} · 属性 {} · 图标 {}",
            codex.total_entries, codex.total_stats, icons.names.len()
        );

        Self {
            codex,
            categories,
            active_category,
            search: String::new(),
            star_filter: None,
            pending_reload: false,
            entries,
            selected: 0,
            status,
            icons,
        }
    }

    fn reload(&mut self, ctx: &egui::Context) {
        match self.codex.entries(&self.active_category, &self.search, "") {
            Ok(v) => {
                let mut v = v;
                if let Some(t) = self.star_filter {
                    v.retain(|e| e.stars == t);
                }
                bind_icons(&mut v, &mut self.icons, ctx);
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
                egui::Frame::none()
                    .fill(Color32::from_rgb(0x12, 0x0e, 0x09))
                    .inner_margin(egui::Margin::symmetric(14.0, 0.0))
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
                        self.reload(ui.ctx());
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new("v0.1")
                                .size(10.0)
                                .color(theme::DIM2),
                        );
                        ui.add_space(8.0);
                        for (i, t) in ["收藏", "属性对比", "套装搭配", "图鉴"].iter().enumerate() {
                            let on = i == 3;
                            widgets::tab_button(ui, t, on);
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
                egui::Frame::none()
                    .fill(Color32::from_rgb(0x08, 0x07, 0x06))
                    .inner_margin(egui::Margin::symmetric(13.0, 0.0))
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
                egui::Frame::none()
                    .fill(Color32::from_rgb(0x0d, 0x0a, 0x07))
                    .inner_margin(egui::Margin::symmetric(0.0, 8.0))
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
                    self.star_filter = None;
                    self.reload(ui.ctx());
                }
            });
    }

    // ---------------- 中间列表 ----------------
    fn main_area(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG))
            .show(ctx, |ui| {
                self.filter_bar(ui);
                let entries = self.entries.clone();
                let sel = self.selected;
                let mut clicked: Option<usize> = None;

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(12.0);

                        // 卡片宽度固定在一个舒适区间；列数随窗口自适应，
                        // 剩余宽度留白而不是把卡片拉宽。
                        const CARD_W: f32 = 196.0;
                        const GAP: f32 = 10.0;
                        const PAD: f32 = 14.0;
                        let avail = (ui.available_width() - PAD * 2.0).max(CARD_W);
                        let cols = (((avail + GAP) / (CARD_W + GAP)).floor() as usize).max(1);

                        for (row, chunk) in entries.chunks(cols).enumerate() {
                            ui.horizontal(|ui| {
                                ui.add_space(PAD);
                                for (j, e) in chunk.iter().enumerate() {
                                    let idx = row * cols + j;
                                    if widgets::entry_card(ui, e, CARD_W, idx == sel) {
                                        clicked = Some(idx);
                                    }
                                }
                            });
                            ui.add_space(GAP);
                        }
                        ui.add_space(PAD);
                    });

                if let Some(i) = clicked {
                    self.selected = i;
                }
            });
    }

    fn filter_bar(&mut self, ui: &mut egui::Ui) {
        // 先算好要显示的筛选标签（避免闭包里再借用 self）。
        let cat_name = self
            .categories
            .iter()
            .find(|c| c.code == self.active_category)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        // 宝石页按「最高星级」分档过滤；其它分类暂时只有「全部」。
        let tiers: Vec<(i32, String)> = if self.active_category == "gem" {
            vec![
                (5, "最高五星".to_string()),
                (2, "最高二星".to_string()),
                (1, "最高一星".to_string()),
            ]
        } else {
            Vec::new()
        };
        let active_tier = self.star_filter;

        let mut new_filter: Option<Option<i32>> = None;
        egui::Frame::none()
            .fill(Color32::from_rgb(0x10, 0x0d, 0x09))
            .inner_margin(egui::Margin::symmetric(14.0, 9.0))
            .stroke(Stroke::new(0.0, Color32::TRANSPARENT))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if widgets::chip(
                        ui,
                        &format!("全部{cat_name}"),
                        active_tier.is_none(),
                        true,
                    ) {
                        new_filter = Some(None);
                    }
                    for (t, label) in &tiers {
                        if widgets::chip(ui, label, active_tier == Some(*t), false) {
                            new_filter = Some(Some(*t));
                        }
                    }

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

        if let Some(f) = new_filter {
            if f != self.star_filter {
                self.star_filter = f;
                self.selected = 0;
                // 延迟到下一帧重载，避免在绘制中改列表
                self.pending_reload = true;
            }
        }
    }

    // ---------------- 右侧详情 ----------------
    fn detail(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("detail")
            .exact_width(372.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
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
                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(13.0, 11.0))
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
                        egui::Frame::none()
                            .inner_margin(egui::Margin::symmetric(13.0, 11.0))
                            .show(ui, |ui| {
                                // 属性
                                widgets::sect_title(ui, "属性数值", Some("基础值 · 60 级"));
                                egui::Frame::none()
                                    .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
                                    .rounding(Rounding::same(5.0))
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
        if self.pending_reload {
            self.pending_reload = false;
            self.reload(ctx);
        }
        self.top_bar(ctx);
        self.status_bar(ctx);
        self.nav(ctx);
        self.detail(ctx);
        self.main_area(ctx);
    }
}

/// 给条目绑定真实图标纹理（职业 + 部位匹配；无匹配则用同职业/任意一张）。
fn bind_icons(entries: &mut [Entry], cache: &mut icons::IconCache, ctx: &egui::Context) {
    if cache.is_empty() {
        return;
    }
    // 1) 数据库里已指定图标的（宝石、精确匹配过的装备）直接加载，不参与猜测。
    let mut need_guess = Vec::new();
    for (i, e) in entries.iter_mut().enumerate() {
        if e.icon_file.is_empty() {
            need_guess.push(i);
            continue;
        }
        let f = e.icon_file.clone();
        e.icon_tex = cache.get(ctx, &f).cloned();
    }

    // 2) 其余条目按职业 + 部位关键词挑选。
    let pick_src: Vec<(usize, Option<String>)> = need_guess
        .into_iter()
        .map(|i| {
            let e = &entries[i];
            let hint = e.subtitle.split(" · ").nth(1).unwrap_or("").to_string();
            let cls = e.class_code().to_string();
            let f = icons::pick_icon(&cache.names, &cls, &hint).map(|s| s.to_string());
            (i, f)
        })
        .collect();

    for (i, f) in pick_src {
        if let Some(file) = f {
            entries[i].icon_tex = cache.get(ctx, &file).cloned();
            entries[i].icon_file = file;
        }
    }
}

/// 旧的全猜测逻辑，保留备查（当前未调用）。
#[allow(dead_code)]
fn bind_icons_legacy(entries: &mut [Entry], cache: &mut icons::IconCache, ctx: &egui::Context) {
    if cache.is_empty() {
        return;
    }
    // 预先算出每条的候选文件名，避免反复借用 names 与 cache 冲突。
    let picks: Vec<(usize, Option<String>)> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let hint = e
                .subtitle
                .split(" · ")
                .nth(1)
                .unwrap_or("")
                .to_string();
            let cls = e.class_code();
            let f = icons::pick_icon(&cache.names, cls, &hint).map(|s| s.to_string());
            (i, f)
        })
        .collect();

    for (i, f) in picks {
        if let Some(file) = f {
            let tex = cache.get(ctx, &file).cloned();
            entries[i].icon_file = file;
            entries[i].icon_tex = tex;
        }
    }
}

