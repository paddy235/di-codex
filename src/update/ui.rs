//! 「检查更新」窗口。
//!
//! 版式跟登录窗一致（深棕底 + 金线），信息密度按组件拆开：
//! 每一块（程序 / 数据 / 图标资源）一行，左侧勾选框决定这次升不升。

use super::{needs_update, short_ver, Phase, Updater};
use crate::ui::theme;
use eframe::egui::{self, Align, Color32, FontId, RichText, Rounding, Sense, Stroke, Vec2};

fn label_zh(key: &str) -> &'static str {
    match key {
        "exe" => "程序本体",
        "data" => "数据（seed）",
        "assets" => "图标资源",
        _ => "其他",
    }
}

fn label_detail(key: &str) -> &'static str {
    match key {
        "exe" => "di-codex.exe",
        "data" => "data/seed.json",
        "assets" => "assets/",
        _ => "",
    }
}

pub fn window(up: &mut Updater, ctx: &egui::Context) {
    if !up.open {
        return;
    }
    let mut open = up.open;
    egui::Window::new("检查更新")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(460.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(
            egui::Frame::none()
                .fill(Color32::from_rgb(0x14, 0x11, 0x0c))
                .stroke(Stroke::new(1.0, theme::LINE2))
                .inner_margin(egui::Margin::symmetric(18.0, 16.0)),
        )
        .show(ctx, |ui| {
            ui.visuals_mut().extreme_bg_color = Color32::from_rgb(0x0d, 0x0b, 0x08);
            ui.visuals_mut().widgets.inactive.bg_fill = Color32::from_rgb(0x0d, 0x0b, 0x08);

            // ---- 标题行 ----
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("当前版本 v{}", env!("CARGO_PKG_VERSION")))
                        .size(13.0)
                        .strong()
                        .color(theme::GOLD2),
                );
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let (color, text) = match up.phase {
                        Phase::Idle => (theme::DIM2, "未检查"),
                        Phase::Checking => (theme::CYAN, "检查中"),
                        Phase::UpToDate => (theme::GREEN, "已是最新"),
                        Phase::Available => (theme::ORANGE, "有新版本"),
                        Phase::Working => (theme::GOLD, "更新中"),
                        Phase::Restarting => (theme::GOLD, "重启中"),
                        Phase::Failed => (theme::RED, "失败"),
                    };
                    ui.label(RichText::new(text).size(11.0).color(color));
                });
            });
            ui.add_space(8.0);

            // ---- 更新地址（可改，改完即存）----
            ui.label(RichText::new("更新清单地址").size(10.5).color(theme::DIM));
            let mut url = up.url().to_string();
            let resp = ui.add_sized(
                [ui.available_width(), 26.0],
                egui::TextEdit::singleline(&mut url)
                    .hint_text("https://example.com/di-codex/update.json")
                    .text_color(theme::TEXT)
                    .margin(Vec2::new(8.0, 4.0)),
            );
            if resp.lost_focus() && url != up.url() {
                up.set_url(url.clone());
            }
            ui.label(
                RichText::new("也可以改 exe 同目录的 update-config.json，或用环境变量 DI_CODEX_UPDATE_URL")
                    .size(9.5)
                    .color(theme::DIM2),
            );
            ui.add_space(10.0);

            // ---- 组件行 ----
            let manifest = up.manifest.clone();
            for key in ["exe", "data", "assets"] {
                let local = up.local.get(key).cloned().unwrap_or_default();
                let remote = manifest
                    .as_ref()
                    .and_then(|m| m.components.get(key))
                    .map(|c| c.version.clone())
                    .unwrap_or_default();
                let has_remote = manifest
                    .as_ref()
                    .map(|m| m.components.contains_key(key))
                    .unwrap_or(false);
                let new = manifest
                    .as_ref()
                    .map(|m| needs_update(key, m, &up.local))
                    .unwrap_or(false);
                let checked = up.pick.get(key).copied().unwrap_or(true);

                let (rect, row) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
                if row.hovered() && new && !up.busy() {
                    ui.painter().rect_filled(
                        rect,
                        Rounding::same(3.0),
                        Color32::from_rgb(0x1a, 0x15, 0x0f),
                    );
                }
                // 勾选框（自绘：字体里没有 ☑ 字形）
                let box_rect = egui::Rect::from_center_size(
                    egui::pos2(rect.left() + 11.0, rect.center().y),
                    Vec2::new(13.0, 13.0),
                );
                let bd = if new { theme::GOLD } else { theme::LINE2 };
                ui.painter().rect_filled(
                    box_rect,
                    Rounding::same(2.0),
                    Color32::from_rgb(0x22, 0x1c, 0x13),
                );
                ui.painter()
                    .rect_stroke(box_rect, Rounding::same(2.0), Stroke::new(1.0, bd));
                if checked {
                    ui.painter().line_segment(
                        [
                            egui::pos2(box_rect.left() + 2.5, box_rect.center().y),
                            egui::pos2(box_rect.center().x - 0.5, box_rect.bottom() - 3.0),
                        ],
                        Stroke::new(1.7, theme::GOLD),
                    );
                    ui.painter().line_segment(
                        [
                            egui::pos2(box_rect.center().x - 0.5, box_rect.bottom() - 3.0),
                            egui::pos2(box_rect.right() - 2.5, box_rect.top() + 3.0),
                        ],
                        Stroke::new(1.7, theme::GOLD),
                    );
                }
                // 名称 + 路径
                ui.painter().text(
                    egui::pos2(rect.left() + 26.0, rect.center().y - 6.0),
                    egui::Align2::LEFT_CENTER,
                    label_zh(key),
                    FontId::proportional(12.0),
                    if new { theme::TEXT } else { theme::DIM },
                );
                ui.painter().text(
                    egui::pos2(rect.left() + 26.0, rect.center().y + 7.0),
                    egui::Align2::LEFT_CENTER,
                    label_detail(key),
                    FontId::proportional(9.5),
                    theme::DIM2,
                );
                // 版本信息：本机 → 远端
                let from = short_ver(local.clone());
                let to = short_ver(remote.clone());
                let right = if !has_remote {
                    "清单未提供".to_string()
                } else if new {
                    format!("{from} → {to}")
                } else {
                    from
                };
                ui.painter().text(
                    egui::pos2(rect.right() - 8.0, rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    right,
                    FontId::proportional(10.5),
                    if new { theme::ORANGE } else { theme::DIM2 },
                );
                if row.clicked() && new && !up.busy() {
                    up.pick.insert(key.to_string(), !checked);
                }
            }

            ui.add_space(4.0);
            ui.label(RichText::new(&up.status).size(11.0).color(theme::VALUE));
            if up.phase == Phase::Working {
                ui.add(egui::ProgressBar::new(up.progress).desired_height(4.0));
            }
            ui.add_space(6.0);

            // ---- 按钮行 ----
            ui.horizontal(|ui| {
                let busy = up.busy();
                if button(ui, "检查更新", !busy).clicked() {
                    up.start_check(false);
                }
                let can_apply = !up.selected().is_empty() && !busy;
                if button(ui, "下载并升级", can_apply).clicked() {
                    up.start_apply();
                }
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    if button(ui, "关闭", true).clicked() {
                        up.open = false;
                    }
                });
            });

            if !up.log.is_empty() {
                ui.add_space(8.0);
                egui::ScrollArea::vertical()
                    .max_height(120.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for line in up.log.iter().rev() {
                            ui.label(RichText::new(line).size(10.0).color(theme::DIM2));
                        }
                    });
            }
            if !up.config.hint.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(&up.config.hint)
                        .size(9.5)
                        .color(theme::DIM2),
                );
            }
        });
    up.open = open;
}

/// 一个按主题配色的小按钮（egui 默认按钮在自定义深色背景上偏亮）。
fn button(ui: &mut egui::Ui, text: &str, enabled: bool) -> egui::Response {
    let w = (text.chars().count() as f32 * 12.0 + 24.0).max(78.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
    let hover = resp.hovered() && enabled;
    let (bg, bd, fg) = if !enabled {
        (
            Color32::from_rgb(0x14, 0x11, 0x0c),
            theme::LINE,
            theme::DIM2,
        )
    } else if hover {
        (
            Color32::from_rgb(0x33, 0x28, 0x1a),
            theme::GOLD,
            theme::GOLD2,
        )
    } else {
        (
            Color32::from_rgb(0x24, 0x1c, 0x12),
            theme::LINE2,
            theme::GOLD2,
        )
    };
    ui.painter().rect_filled(rect, Rounding::same(3.0), bg);
    ui.painter()
        .rect_stroke(rect, Rounding::same(3.0), Stroke::new(1.0, bd));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(11.5),
        fg,
    );
    if hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
