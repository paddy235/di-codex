//! 主界面：顶栏 / 左分类导航 / 中卡片网格 / 右详情 / 底部状态栏。

mod fonts;
mod icons;
mod theme;
mod widgets;

use crate::data::{self, Category, Codex, Entry};
use eframe::egui::{
    self, Align, Color32, Rounding, FontId, Layout, RichText, ScrollArea, Stroke, Vec2,
};
use std::collections::HashMap;

pub struct CodexApp {
    codex: Codex,
    categories: Vec<Category>,
    active_category: String,
    search: String,
    /// 宝石页的「最高星级」筛选：None=全部，Some(5/2/1)=只看该档。
    star_filter: Option<i32>,
    /// 绿装页：按套装名筛选（None=全部套装）。
    set_filter: Option<String>,
    /// 绿装页：按部位筛选（None=全部部位）。
    slot_filter: Option<String>,
    /// 全部套装名（下拉框数据源）。
    set_names: Vec<String>,
    /// 当前选中套装的八件（用于中栏顶部的一行预览）。
    set_pieces: Vec<Entry>,
    /// 八件预览用的图标纹理缓存（按 entry id）。
    piece_tex: HashMap<i64, Option<egui::TextureHandle>>,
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
        let set_names: Vec<String> = codex
            .set_groups()
            .map(|g| g.into_iter().map(|s| s.name).collect())
            .unwrap_or_default();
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
            set_filter: None,
            slot_filter: None,
            set_names,
            set_pieces: Vec::new(),
            piece_tex: HashMap::new(),
            pending_reload: false,
            entries,
            selected: 0,
            status,
            icons,
        }
    }

    fn reload(&mut self, ctx: &egui::Context) {
        // 绿装页走「套装 + 部位」组合查询，其它分类仍用通用查询。
        let res = if self.active_category == "set" {
            self.query_sets()
        } else {
            self.codex.entries(&self.active_category, &self.search, "")
        };
        match res {
            Ok(v) => {
                let mut v = v;
                if let Some(t) = self.star_filter {
                    v.retain(|e| e.stars == t);
                }
                if !self.search.trim().is_empty() {
                    let q = self.search.trim().to_string();
                    v.retain(|e| e.name.contains(&q) || e.subtitle.contains(&q));
                }
                bind_icons(&mut v, &mut self.icons, ctx);
                self.entries = v;
                self.selected = 0;
                self.refresh_pieces(ctx);
            }
            Err(e) => self.status = format!("查询失败: {e}"),
        }
    }

    /// 启动参数注入筛选（自检/截图用，见 main.rs 的 `--set=` / `--slot=`）。
    pub fn apply_boot_filter(&mut self, set: Option<String>, slot: Option<String>) {
        if set.is_none() && slot.is_none() {
            return;
        }
        self.active_category = "set".to_string();
        self.set_filter = set;
        self.slot_filter = slot;
        self.pending_reload = true;
    }

    /// 绿装页查询：套装名 / 部位任一为空则不过滤。
    fn query_sets(&self) -> rusqlite::Result<Vec<Entry>> {
        let set = self.set_filter.clone().unwrap_or_default();
        let slot = self.slot_filter.clone().unwrap_or_default();
        if set.is_empty() && slot.is_empty() {
            // 全部：按套装名分组展示，先给一个稳定的全集
            let mut all = self.codex.entries("set", "", "")?;
            all.sort_by_key(|e| (e.set_name.clone(), data::slot_rank_pub(&e.subtitle), e.id));
            return Ok(all);
        }
        if set.is_empty() {
            let mut all = self.codex.entries("set", "", "")?;
            all.retain(|e| data::slot_of(&e.subtitle) == slot);
            all.sort_by_key(|e| (e.set_name.clone(), data::slot_rank_pub(&e.subtitle), e.id));
            return Ok(all);
        }
        let mut v = self.codex.entries_by_set_slot(&set, &slot)?;
        v.sort_by_key(|e| (data::slot_rank_pub(&e.subtitle), e.id));
        Ok(v)
    }

    /// 只在选中了具体套装时，准备中栏顶部那行八件预览。
    fn refresh_pieces(&mut self, ctx: &egui::Context) {
        let set = self.set_filter.clone().unwrap_or_default();
        if set.is_empty() {
            self.set_pieces.clear();
            return;
        }
        if let Ok(v) = self.codex.set_pieces(&set) {
            for e in &v {
                if !self.piece_tex.contains_key(&e.id) {
                    let tex = if e.icon_file.is_empty() {
                        None
                    } else {
                        self.icons.get(ctx, &e.icon_file).cloned()
                    };
                    self.piece_tex.insert(e.id, tex);
                }
            }
            self.set_pieces = v;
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

                // 绿装分类下展开「按套装选择」下拉：选中即只显示该套装的八件。
                if self.active_category == "set" && !self.set_names.is_empty() {
                    ui.add_space(6.0);
                    widgets::section_label(ui, "套装 / 部位", 15.0);
                    egui::Frame::none()
                        .inner_margin(egui::Margin::symmetric(15.0, 0.0))
                        .show(ui, |ui| {
                            let w = ui.available_width().max(96.0);
                            ui.set_width(w);
                            let sel = self.set_filter.clone();
                            let picked = widgets::set_dropdown_w(
                                ui, "nav_set", "", sel.as_deref(), &self.set_names, "全部套装",
                                Some(w),
                            );
                            if let Some(p) = picked {
                                self.set_filter = p;
                                self.pending_reload = true;
                            }
                            ui.add_space(4.0);
                            let slots: Vec<String> =
                                data::SLOT_ORDER.iter().map(|s| s.to_string()).collect();
                            let ssel = self.slot_filter.clone();
                            let sp = widgets::set_dropdown_w(
                                ui, "nav_slot", "", ssel.as_deref(), &slots, "全部部位", Some(w),
                            );
                            if let Some(p) = sp {
                                self.slot_filter = p;
                                self.pending_reload = true;
                            }
                        });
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
                    self.set_filter = None;
                    self.slot_filter = None;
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
                // 选中某个套装时，顶部先给一行「八件全套」总览，方便一眼看缺哪件。
                if self.active_category == "set" && !self.set_pieces.is_empty() {
                    self.eight_pieces_bar(ui);
                }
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

    /// 中栏顶部的八件总览：图标 + 部位名，点击跳到该件的卡片。
    fn eight_pieces_bar(&mut self, ui: &mut egui::Ui) {
        let set = self.set_filter.clone().unwrap_or_default();
        let pieces = self.set_pieces.clone();
        let tiers = self
            .codex
            .bonuses_of_set(&set)
            .map(|v| v.len())
            .unwrap_or(0);
        let mut jump: Option<i64> = None;

        egui::Frame::none()
            .fill(Color32::from_rgb(0x0d, 0x11, 0x0b))
            .inner_margin(egui::Margin::symmetric(14.0, 8.0))
            .stroke(Stroke::new(1.0, Color32::from_rgb(0x1e, 0x2a, 0x1c)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{set} · {} 件套 · {tiers} 档效果", pieces.len()))
                            .size(11.0)
                            .strong()
                            .color(Color32::from_rgb(0x8f, 0xdc, 0xa4)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("全职业通用 · 项链/腰带/鞋/手套/戒指×2/手镯×2")
                                .size(9.5)
                                .color(theme::DIM2),
                        );
                    });
                });
                ui.add_space(5.0);
                if let Some(id) = widgets::set_eight_pieces(ui, &pieces, &mut self.piece_tex) {
                    jump = Some(id);
                }
            });
        ui.painter().hline(
            ui.max_rect().x_range(),
            ui.cursor().top(),
            Stroke::new(1.0, theme::LINE),
        );

        if let Some(id) = jump {
            if let Some(idx) = self.entries.iter().position(|e| e.id == id) {
                self.selected = idx;
            }
        }
    }

    fn filter_bar(&mut self, ui: &mut egui::Ui) {
        // 先算好要显示的筛选标签（避免闭包里再借用 self）。
        let cat_name = self
            .categories
            .iter()
            .find(|c| c.code == self.active_category)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        let is_set = self.active_category == "set";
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
        let mut new_slot: Option<Option<String>> = None;
        let mut clear_all = false;
        egui::Frame::none()
            .fill(Color32::from_rgb(0x10, 0x0d, 0x09))
            .inner_margin(egui::Margin::symmetric(14.0, 9.0))
            .stroke(Stroke::new(0.0, Color32::TRANSPARENT))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if is_set {
                        // 绿装：套装名下拉 + 部位下拉（组合筛选）
                        let sel = self.set_filter.clone();
                        let picked = widgets::set_dropdown(
                            ui,
                            "bar_set",
                            "套装",
                            sel.as_deref(),
                            &self.set_names,
                            "全部套装",
                        );
                        if let Some(p) = picked {
                            self.set_filter = p;
                            self.pending_reload = true;
                        }
                        ui.add_space(6.0);

                        let slots: Vec<String> =
                            data::SLOT_ORDER.iter().map(|s| s.to_string()).collect();
                        let ssel = self.slot_filter.clone();
                        let slot_picked = widgets::set_dropdown(
                            ui,
                            "bar_slot",
                            "部位",
                            ssel.as_deref(),
                            &slots,
                            "全部部位",
                        );
                        if let Some(p) = slot_picked {
                            self.slot_filter = p;
                            self.pending_reload = true;
                        }

                        if (self.set_filter.is_some() || self.slot_filter.is_some())
                            && widgets::chip(ui, "清除筛选", false, true)
                        {
                            clear_all = true;
                        }
                    } else {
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
        if let Some(f) = new_slot {
            if f != self.slot_filter {
                self.slot_filter = f;
                self.selected = 0;
                self.pending_reload = true;
            }
        }
        if clear_all {
            self.set_filter = None;
            self.slot_filter = None;
            self.selected = 0;
            self.pending_reload = true;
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
                                        Some(&format!(
                                            "{} 件套 · {} 档",
                                            e.set_pieces,
                                            e.bonuses.len()
                                        )),
                                    );
                                    for b in &e.bonuses {
                                        widgets::bonus_row(ui, b);
                                    }
                                    ui.add_space(11.0);
                                }

                                // 说明
                                // 绿装条目的 desc 就是 2/4/6 档效果的拼接，与上面重复，
                                // 只在没有套装效果时（其它分类）才显示。
                                if e.bonuses.is_empty() && !e.desc.is_empty() {
                                    widgets::sect_title(ui, "说明", None);
                                    ui.label(
                                        RichText::new(&e.desc).size(11.0).color(theme::DIM),
                                    );
                                    ui.add_space(11.0);
                                }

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
