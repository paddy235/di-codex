//! 「检查更新」窗口。
//!
//! 版式跟登录窗一致（深棕底 + 金线），信息密度按组件拆开：
//! 每一块（程序 / 数据 / 图标资源）一行，左侧勾选框决定这次升不升。

use super::{needs_update, short_ver, Phase, Updater};
use crate::ui::theme;
use eframe::egui::{self, Align, Color32, FontId, RichText, CornerRadius, Sense, Stroke, Vec2};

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
    // `open` 被 `.open(&mut open)` 独占借用，闭包内无法再写它。
    // 用这个标记把「用户点了关闭」这一事实带出闭包，末尾统一处理。
    let mut closed_by_button = false;
    egui::Window::new("检查更新")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(460.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(
            egui::Frame::NONE
                .fill(Color32::from_rgb(0x14, 0x11, 0x0c))
                .stroke(Stroke::new(1.0, theme::LINE2))
                .inner_margin(egui::Margin::symmetric(18, 16)),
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

            // ---- 更新源：默认自动选镜像，也可以手填固定地址 ----
            ui.label(RichText::new("更新源").size(10.5).color(theme::DIM));
            let mut url = up.config.manifest_url.clone();
            let resp = ui.add_sized(
                [ui.available_width(), 26.0],
                egui::TextEdit::singleline(&mut url)
                    .hint_text("留空 = 自动在多个镜像里选可用的一个")
                    .text_color(theme::TEXT)
                    .margin(Vec2::new(8.0, 4.0)),
            );
            if resp.lost_focus() && url != up.config.manifest_url {
                up.set_url(url.clone());
            }
            // 当前实际用的地址 + 镜像探测结果
            ui.label(
                RichText::new(format!("当前：{}", up.url_label()))
                    .size(9.5)
                    .color(theme::GOLD),
            );
            if !up.probes.is_empty() {
                egui::CollapsingHeader::new(
                    RichText::new(format!("镜像探测（{}）", up.probes.len()))
                        .size(10.0)
                        .color(theme::DIM2),
                )
                .id_salt("probes")
                .show(ui, |ui| {
                    for (u, ok, why) in up.probes.iter() {
                        let color = if *ok { theme::GREEN } else { theme::RED };
                        ui.label(
                            RichText::new(format!("{} {}", if *ok { "✓" } else { "✗" }, short_url(u)))
                                .size(9.5)
                                .color(color),
                        );
                        if !ok {
                            ui.label(
                                RichText::new(format!("    {why}"))
                                    .size(9.0)
                                    .color(theme::DIM2),
                            );
                        }
                    }
                });
            }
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
                // 资源改成按块升级：这一行只作为“入口”，勾选状态看下面的块
                let size = manifest
                    .as_ref()
                    .and_then(|m| m.components.get(key))
                    .map(|c| c.size)
                    .unwrap_or(0);
                // 资源改成按块升级后，清单里可能**没有** `assets` 整包，
                // 只有 asset_groups；这时这一行仍要给出分块摘要，不能显示“清单未提供”。
                let right = if key == "assets" && !up.asset_groups.is_empty() {
                    let n = up.asset_groups.iter().filter(|g| g.new).count();
                    if n == 0 {
                        format!("{} 块 · 已是最新", up.asset_groups.len())
                    } else {
                        format!("{n} 块可更新 · {}", human_size(up.picked_asset_bytes()))
                    }
                } else if !has_remote {
                    "清单未提供".to_string()
                } else if new {
                    format!("{} → {}  {}", short_ver(local), short_ver(remote), human_size(size))
                } else {
                    short_ver(local)
                };
                let checked = up.pick.get(key).copied().unwrap_or(true);
                let detail = if key == "assets" && !up.asset_groups.is_empty() {
                    "assets/ · 按目录分块"
                } else {
                    label_detail(key)
                };
                let new = if key == "assets" && !up.asset_groups.is_empty() {
                    up.asset_groups.iter().any(|g| g.new)
                } else {
                    new
                };
                if component_row(ui, label_zh(key), detail, &right, new, checked, !up.busy())
                    && new
                {
                    up.pick.insert(key.to_string(), !checked);
                }
            }

            // ---- 资源块（可逐块勾选，只下变了的那些）----
            if !up.asset_groups.is_empty() {
                ui.add_space(2.0);
                let groups = up.asset_groups.clone();
                let changed = groups.iter().filter(|g| g.new).count();
                egui::CollapsingHeader::new(
                    RichText::new(format!(
                        "图标资源分块（{} / {} 块需更新 · 选中 {}）",
                        changed,
                        groups.len(),
                        human_size(up.picked_asset_bytes())
                    ))
                    .size(10.5)
                    .color(if changed > 0 { theme::GOLD } else { theme::DIM2 }),
                )
                .id_salt("asset_groups")
                .default_open(changed > 0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("asset_groups_scroll")
                        .max_height(168.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for g in groups.iter().filter(|g| g.new) {
                                let right = format!(
                                    "{} → {}  {}",
                                    g.local,
                                    g.remote,
                                    human_size(g.size)
                                );
                                if component_row_ex(
                                    ui,
                                    &g.name,
                                    "",
                                    &right,
                                    true,
                                    g.picked,
                                    !up.busy(),
                                    26.0,
                                ) {
                                    if let Some(slot) =
                                        up.asset_groups.iter_mut().find(|x| x.name == g.name)
                                    {
                                        slot.picked = !slot.picked;
                                    }
                                }
                            }
                        });
                });
            }

            ui.add_space(4.0);
            ui.label(RichText::new(&up.status).size(11.0).color(theme::VALUE));
            if up.phase == Phase::Working {
                ui.add(egui::ProgressBar::new(up.progress).desired_height(4.0));
                if up.total_bytes > 0 {
                    ui.label(
                        RichText::new(format!(
                            "{} / {}",
                            human_size(up.done_bytes),
                            human_size(up.total_bytes)
                        ))
                        .size(9.5)
                        .color(theme::DIM2),
                    );
                }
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
                        // 不能直接改 `open` —— 它已被 `.open(&mut open)` 借走，闭包内再改是 E0499。
                        // 这里只做标记，闭包结束后统一处理（见函数末尾 `closed_by_button`）。
                        closed_by_button = true;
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
    // 两个来源合并：egui 标题栏 ✕ 会写 `open`，我们的「关闭」按钮只置了标记。
    // 之前只写 `up.open = open`，按钮那条路径被完全冲掉 —— 这就是「关闭按钮无效」的根因。
    up.open = open && !closed_by_button;
}

/// 一个按主题配色的小按钮（egui 默认按钮在自定义深色背景上偏亮）。
fn human_size(n: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{n} B")
    } else {
        format!("{v:.1} {}", UNITS[i])
    }
}

/// 镜像地址太长，只留「主机 + 末段」，方便一眼分辨。
fn short_url(u: &str) -> String {
    let host = u
        .split("://")
        .nth(1)
        .and_then(|s| s.split('/').next())
        .unwrap_or(u);
    format!("{host}  …{}", &u[u.len().saturating_sub(24)..])
}

/// 组件行（默认高度 40）：左侧勾选框 + 标题/副标题 + 右侧版本信息。
fn component_row(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    right: &str,
    new: bool,
    checked: bool,
    clickable: bool,
) -> bool {
    component_row_ex(ui, title, subtitle, right, new, checked, clickable, 40.0)
}

fn component_row_ex(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    right: &str,
    new: bool,
    checked: bool,
    clickable: bool,
    height: f32,
) -> bool {
    let sense = if clickable && new {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, row) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), sense);
    if row.hovered() && new && clickable {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(3),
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
        CornerRadius::same(2),
        Color32::from_rgb(0x22, 0x1c, 0x13),
    );
    ui.painter()
        .rect_stroke(box_rect, CornerRadius::same(2), Stroke::new(1.0, bd), egui::StrokeKind::Inside);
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
    if subtitle.is_empty() {
        ui.painter().text(
            egui::pos2(rect.left() + 26.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            title,
            FontId::proportional(11.5),
            if new { theme::TEXT } else { theme::DIM },
        );
    } else {
        ui.painter().text(
            egui::pos2(rect.left() + 26.0, rect.center().y - 6.0),
            egui::Align2::LEFT_CENTER,
            title,
            FontId::proportional(12.0),
            if new { theme::TEXT } else { theme::DIM },
        );
        ui.painter().text(
            egui::pos2(rect.left() + 26.0, rect.center().y + 7.0),
            egui::Align2::LEFT_CENTER,
            subtitle,
            FontId::proportional(9.5),
            theme::DIM2,
        );
    }
    ui.painter().text(
        egui::pos2(rect.right() - 8.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        right,
        FontId::proportional(10.5),
        if new { theme::ORANGE } else { theme::DIM2 },
    );
    row.clicked()
}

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
    ui.painter().rect_filled(rect, CornerRadius::same(3), bg);
    ui.painter()
        .rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, bd), egui::StrokeKind::Inside);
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
