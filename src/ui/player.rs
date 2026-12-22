//! 玩家面板 —— 登录后展示角色 / 属性 / 物品 / 宝石 / 成长快照。
//!
//! 全部数据来自 `player.json`（由 `di-re/tools/export_player_for_codex.py` 从
//! `hero.db` + `role_snapshot.json` 导出），界面上不做二次加工。

use crate::auth::Session;
use crate::data::player::{num, Gem, Item, NamedValue, PlayerData, SlotCount};
use crate::ui::{theme, widgets};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, RichText, ScrollArea, Stroke, Vec2,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Stats,
    Items,
    Gems,
    History,
}

pub struct PlayerPage {
    pub tab: Tab,
    pub search: String,
    pub message: String,
}

impl Default for PlayerPage {
    fn default() -> Self {
        // `--tab=stats|items|gems|history` 可直接打开某个标签（调试/截图用）。
        let tab = match std::env::args()
            .find_map(|a| a.strip_prefix("--tab=").map(|s| s.to_string()))
            .as_deref()
        {
            Some("stats") => Tab::Stats,
            Some("items") => Tab::Items,
            Some("gems") => Tab::Gems,
            Some("history") => Tab::History,
            _ => Tab::Overview,
        };
        Self {
            tab,
            search: String::new(),
            message: String::new(),
        }
    }
}

impl PlayerPage {
    pub fn ui(&mut self, ui: &mut egui::Ui, data: &PlayerData, session: &Session) {
        self.header(ui, data, session);
        ui.add_space(8.0);
        self.tabs(ui);
        ui.add_space(8.0);
        match self.tab {
            Tab::Overview => self.overview(ui, data),
            Tab::Stats => self.stats(ui, data),
            Tab::Items => self.items(ui, data),
            Tab::Gems => self.gems(ui, data),
            Tab::History => self.history(ui, data),
        }
    }

    fn header(&mut self, ui: &mut egui::Ui, data: &PlayerData, session: &Session) {
        egui::Frame::NONE
            .fill(Color32::from_rgb(0x16, 0x12, 0x0e))
            .stroke(Stroke::new(1.0, theme::LINE))
            .corner_radius(CornerRadius::same(7))
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(if data.hero.name.is_empty() {
                            session.role_name.as_str()
                        } else {
                            data.hero.name.as_str()
                        })
                        .size(17.0)
                        .strong()
                        .color(theme::GOLD2),
                    );
                    ui.add_space(8.0);
                    let cls = data.class_label();
                    if !cls.is_empty() {
                        widgets::tag(ui, &cls);
                    }
                    if !session.server.is_empty() {
                        widgets::tag(ui, &format!("服务器 {}", session.server));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("快照 {}", if data.generated_at.is_empty() {
                                "-"
                            } else {
                                &data.generated_at
                            }))
                            .size(10.0)
                            .color(theme::DIM2),
                        );
                    });
                });
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!(
                        "账号 {} · 角色 {}",
                        if session.account_id.is_empty() {
                            "-"
                        } else {
                            &session.account_id
                        },
                        if session.role_id.is_empty() {
                            "-"
                        } else {
                            &session.role_id
                        },
                    ))
                    .size(10.0)
                    .color(theme::DIM2),
                );
                ui.add_space(8.0);
                // 关键数值：横向一排 chip，不再用右对齐竖排（窄窗口会挤成竖条）。
                ui.horizontal_wrapped(|ui| {
                    for (k, v) in data.headline() {
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(0x1f, 0x18, 0x11))
                            .stroke(Stroke::new(1.0, theme::LINE))
                            .corner_radius(CornerRadius::same(4))
                            .inner_margin(egui::Margin::symmetric(9, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(k).size(9.5).color(theme::DIM2));
                                    ui.add_space(5.0);
                                    ui.label(
                                        RichText::new(v)
                                            .size(13.0)
                                            .strong()
                                            .color(theme::GOLD),
                                    );
                                });
                            });
                        ui.add_space(6.0);
                    }
                });
            });
    }

    fn tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (tab, label) in [
                (Tab::Overview, "总览"),
                (Tab::Stats, "战斗属性"),
                (Tab::Items, "物品 / 装备"),
                (Tab::Gems, "传奇宝石"),
                (Tab::History, "成长快照"),
            ] {
                let on = self.tab == tab;
                let w = label.chars().count() as f32 * 12.5 + 22.0;
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(w, 26.0), egui::Sense::click());
                if on {
                    ui.painter().rect_filled(
                        rect,
                        CornerRadius::same(4),
                        Color32::from_rgb(0x24, 0x1c, 0x11),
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
                    self.tab = tab;
                }
                ui.add_space(4.0);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_sized(
                    [150.0, 22.0],
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text("筛选名称")
                        .text_color(theme::TEXT)
                        .margin(Vec2::new(4.0, 3.0)),
                );
            });
        });
    }

    // ---------------- 总览 ----------------
    fn overview(&mut self, ui: &mut egui::Ui, data: &PlayerData) {
        ScrollArea::vertical()
            .id_source("player_overview")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (left, right) = split(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(left, ui.available_height()),
                        Layout::top_down(Align::Min),
                        |ui| {
                            self.core_panel(ui, &data.core_stats);
                            ui.add_space(8.0);
                            self.account_panel(ui, data);
                        },
                    );
                    ui.add_space(8.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(right, ui.available_height()),
                        Layout::top_down(Align::Min),
                        |ui| {
                            self.slot_panel(ui, &data.slots);
                            ui.add_space(8.0);
                            self.gem_summary(ui, data);
                        },
                    );
                });
                ui.add_space(16.0);
            });
    }

    fn core_panel(&self, ui: &mut egui::Ui, stats: &[NamedValue]) {
        card(ui, |ui| {
            widgets::sect_title(ui, "核心战斗属性", Some(&format!("{} 项", stats.len())));
            if stats.is_empty() {
                ui.label(RichText::new("数据里没有 stat_* 属性").size(10.5).color(theme::DIM2));
                return;
            }
            egui::Grid::new("core_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    for s in stats {
                        ui.label(RichText::new(&s.name).size(11.0).color(theme::DIM));
                        ui.label(
                            RichText::new(&s.value)
                                .size(11.5)
                                .strong()
                                .color(theme::VALUE),
                        );
                        ui.end_row();
                    }
                });
        });
    }

    fn account_panel(&self, ui: &mut egui::Ui, data: &PlayerData) {
        card(ui, |ui| {
            widgets::sect_title(ui, "账号 / 赛季", None);
            let mut rows: Vec<(&str, String)> = Vec::new();
            if let Some(v) = num(&data.account.vip_level) {
                rows.push(("VIP", v));
            }
            if let Some(v) = num(&data.account.season) {
                rows.push(("赛季", v));
            }
            if let Some(v) = num(&data.account.paragon_lv) {
                rows.push(("巅峰", v));
            }
            if let Some(v) = &data.account.gamemode {
                if !v.is_empty() {
                    rows.push(("模式", v.clone()));
                }
            }
            if let Some(v) = num(&data.account.played_time) {
                if let Ok(secs) = v.parse::<i64>() {
                    rows.push(("游戏时长", format!("{:.0} 小时", secs as f64 / 3600.0)));
                }
            }
            if let Some(v) = &data.account.app_channel {
                if !v.is_empty() {
                    rows.push(("渠道", v.clone()));
                }
            }
            if rows.is_empty() {
                ui.label(
                    RichText::new("role_snapshot.json 里没有账号级字段")
                        .size(10.5)
                        .color(theme::DIM2),
                );
                return;
            }
            egui::Grid::new("acct_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    for (k, v) in rows {
                        ui.label(RichText::new(k).size(11.0).color(theme::DIM));
                        ui.label(RichText::new(v).size(11.5).color(theme::VALUE));
                        ui.end_row();
                    }
                });
        });
    }

    fn slot_panel(&self, ui: &mut egui::Ui, slots: &[SlotCount]) {
        card(ui, |ui| {
            widgets::sect_title(ui, "物品分布", Some(&format!("{} 类", slots.len())));
            if slots.is_empty() {
                ui.label(RichText::new("无物品数据").size(10.5).color(theme::DIM2));
                return;
            }
            let max = slots.iter().map(|s| s.n).max().unwrap_or(1).max(1);
            for s in slots {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(56.0, 16.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.label(RichText::new(&s.slot).size(10.5).color(theme::TEXT));
                        },
                    );
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(150.0, 8.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(2), theme::LINE);
                    let w = rect.width() * (s.n as f32 / max as f32);
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(rect.min, Vec2::new(w, rect.height())),
                        CornerRadius::same(2),
                        theme::GOLD,
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(s.n.to_string())
                            .size(10.5)
                            .color(theme::DIM),
                    );
                });
            }
        });
    }

    fn gem_summary(&self, ui: &mut egui::Ui, data: &PlayerData) {
        card(ui, |ui| {
            widgets::sect_title(ui, "传奇宝石", Some(&format!("共 {}", data.gem_total)));
            let top: Vec<&Gem> = data.gems.iter().take(6).collect();
            if top.is_empty() {
                ui.label(RichText::new("无宝石数据").size(10.5).color(theme::DIM2));
                return;
            }
            for g in top {
                ui.horizontal(|ui| {
                    let stars = num(&g.stars).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
                    let star_txt = if stars > 0 {
                        "★".repeat(stars.min(10) as usize)
                    } else {
                        "—".into()
                    };
                    ui.label(
                        RichText::new(star_txt)
                            .size(9.5)
                            .color(Color32::from_rgb(0xff, 0xd4, 0x79)),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(g.name.clone().unwrap_or_else(|| "?".into()))
                            .size(10.5)
                            .color(theme::TEXT),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(r) = num(&g.rank) {
                            ui.label(RichText::new(format!("R{r}")).size(9.5).color(theme::DIM2));
                        }
                    });
                });
            }
        });
    }

    // ---------------- 属性 ----------------
    fn stats(&mut self, ui: &mut egui::Ui, data: &PlayerData) {
        card(ui, |ui| {
            widgets::sect_title(
                ui,
                "属性明细",
                Some(&format!("{} 条 · 来自 hero_stat", data.stat_total)),
            );
            let q = self.search.trim().to_lowercase();
            let rows: Vec<&NamedValue> = data
                .core_stats
                .iter()
                .filter(|s| q.is_empty() || s.name.to_lowercase().contains(&q))
                .collect();
            ScrollArea::vertical()
                .id_source("stats_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // 不用 egui::Grid —— 它会把窄列压成 0 宽，导致整列“消失”。
                    // 这里用固定宽度的三列手工排版，宽度可控且不会被压缩。
                    table_header(ui, &[("属性", 190.0), ("数值", 110.0), ("客户端字段", 240.0)]);
                    for (i, s) in rows.iter().enumerate() {
                        table_row(
                            ui,
                            i,
                            &[
                                (s.name.as_str(), 190.0, theme::TEXT),
                                (s.value.as_str(), 110.0, theme::VALUE),
                                (s.key.as_str(), 240.0, theme::DIM2),
                            ],
                        );
                    }
                });
        });
    }

    // ---------------- 物品 ----------------
    fn items(&mut self, ui: &mut egui::Ui, data: &PlayerData) {
        card(ui, |ui| {
            widgets::sect_title(
                ui,
                "物品 / 装备",
                Some(&format!("共 {} 件 · 展示前 {}",
                    data.item_total,
                    data.items.len())),
            );
            let q = self.search.trim().to_lowercase();
            let rows: Vec<&Item> = data
                .items
                .iter()
                .filter(|i| {
                    q.is_empty()
                        || i.name
                            .as_deref()
                            .map(|n| n.to_lowercase().contains(&q))
                            .unwrap_or(false)
                })
                .collect();
            let empty = rows.is_empty();
            ScrollArea::vertical()
                .id_source("items_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    table_header(
                        ui,
                        &[("槽位", 70.0), ("名称", 260.0), ("套装", 170.0), ("战力", 80.0)],
                    );
                    for (i, it) in rows.iter().enumerate() {
                        let slot = it.slot.clone().unwrap_or_default();
                        let name = it.name.clone().unwrap_or_default();
                        let set = it
                            .set_name
                            .clone()
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| "—".into());
                        let cr = num(&it.combat_rating).unwrap_or_else(|| "—".into());
                        table_row(
                            ui,
                            i,
                            &[
                                (&slot, 70.0, theme::DIM),
                                (&name, 260.0, theme::TEXT),
                                (&set, 170.0, theme::CYAN),
                                (&cr, 80.0, theme::VALUE),
                            ],
                        );
                    }
                    if empty {
                        ui.label(
                            RichText::new("没有匹配的物品").size(10.5).color(theme::DIM2),
                        );
                    }
                });
        });
    }

    // ---------------- 宝石 ----------------
    fn gems(&mut self, ui: &mut egui::Ui, data: &PlayerData) {
        card(ui, |ui| {
            widgets::sect_title(
                ui,
                "传奇宝石",
                Some(&format!("共 {} 颗 · 展示前 {}",
                    data.gem_total,
                    data.gems.len())),
            );
            let q = self.search.trim().to_lowercase();
            let rows: Vec<&Gem> = data
                .gems
                .iter()
                .filter(|g| {
                    q.is_empty()
                        || g.name
                            .as_deref()
                            .map(|n| n.to_lowercase().contains(&q))
                            .unwrap_or(false)
                })
                .collect();
            ScrollArea::vertical()
                .id_source("gems_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    table_header(
                        ui,
                        &[
                            ("星级", 100.0),
                            ("名称", 200.0),
                            ("等级", 80.0),
                            ("共鸣", 90.0),
                            ("已装备", 80.0),
                        ],
                    );
                    for (i, g) in rows.iter().enumerate() {
                        let stars = num(&g.stars)
                            .and_then(|s| s.parse::<i64>().ok())
                            .unwrap_or(0);
                        let star_txt = if stars > 0 {
                            "★".repeat(stars.min(10) as usize)
                        } else {
                            "—".to_string()
                        };
                        let name = g.name.clone().unwrap_or_default();
                        let rank = num(&g.rank).unwrap_or_else(|| "—".into());
                        let reso = num(&g.resonance).unwrap_or_else(|| "—".into());
                        let eq = num(&g.equipped).unwrap_or_default();
                        let equipped = if eq == "1" || eq == "true" { "是" } else { "否" };
                        table_row(
                            ui,
                            i,
                            &[
                                (&star_txt, 100.0, Color32::from_rgb(0xff, 0xd4, 0x79)),
                                (&name, 200.0, theme::TEXT),
                                (&rank, 80.0, theme::VALUE),
                                (&reso, 90.0, theme::VALUE),
                                (equipped, 80.0, theme::DIM),
                            ],
                        );
                    }
                });
        });
    }

    // ---------------- 历史 ----------------
    fn history(&mut self, ui: &mut egui::Ui, data: &PlayerData) {
        card(ui, |ui| {
            widgets::sect_title(
                ui,
                "成长快照",
                Some(&format!("{} 条", data.snapshots.len())),
            );
            if data.snapshots.is_empty() {
                ui.label(
                    RichText::new("hero.db 的 snapshot 表为空")
                        .size(10.5)
                        .color(theme::DIM2),
                );
                return;
            }
            ScrollArea::vertical()
                .id_source("history_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    table_header(
                        ui,
                        &[("时间", 160.0), ("战力", 90.0), ("生命", 100.0), ("来源", 150.0)],
                    );
                    for (i, s) in data.snapshots.iter().enumerate() {
                        let t = s.taken_at.clone().unwrap_or_default();
                        let cr = num(&s.combat_rating).unwrap_or_else(|| "—".into());
                        let life = num(&s.life).unwrap_or_else(|| "—".into());
                        let src = s.source.clone().unwrap_or_default();
                        table_row(
                            ui,
                            i,
                            &[
                                (&t, 160.0, theme::DIM),
                                (&cr, 90.0, theme::GOLD),
                                (&life, 100.0, theme::VALUE),
                                (&src, 150.0, theme::DIM2),
                            ],
                        );
                    }
                });
        });
    }
}

fn split(total: f32) -> (f32, f32) {
    let left = (total * 0.52).clamp(280.0, total - 240.0);
    (left, (total - left - 8.0).max(200.0))
}

/// 表头：固定宽度列，横向排列。
fn table_header(ui: &mut egui::Ui, cols: &[(&str, f32)]) {
    let h = 20.0;
    let total: f32 = cols.iter().map(|c| c.1).sum::<f32>() + 12.0 * cols.len() as f32;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, h), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(3), Color32::from_rgb(0x12, 0x0f, 0x0b));
    let mut x = rect.left() + 6.0;
    for (name, w) in cols {
        ui.painter().text(
            egui::pos2(x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            *name,
            FontId::proportional(9.5),
            theme::DIM2,
        );
        x += *w + 12.0;
    }
}

/// 数据行：斑马纹 + 固定宽度列。
fn table_row(ui: &mut egui::Ui, idx: usize, cols: &[(&str, f32, Color32)]) {
    let h = 19.0;
    let total: f32 = cols.iter().map(|c| c.1).sum::<f32>() + 12.0 * cols.len() as f32;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, h), egui::Sense::hover());
    if idx % 2 == 1 {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(2),
            Color32::from_rgb(0x15, 0x12, 0x0e),
        );
    }
    let mut x = rect.left() + 6.0;
    let painter = ui.painter();
    for (text, w, color) in cols {
        // 裁剪过长的字段名，避免压到下一列
        let max_chars = (*w / 6.2).max(4.0) as usize;
        let shown: String = if text.chars().count() > max_chars {
            text.chars().take(max_chars.saturating_sub(1)).collect::<String>() + "…"
        } else {
            (*text).to_string()
        };
        painter.text(
            egui::pos2(x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            shown,
            FontId::proportional(10.5),
            *color,
        );
        x += *w + 12.0;
    }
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
