//! 藏宝阁（CBG）风格的图鉴排版。
//!
//! 对齐 `di.cbg.163.com` 的商品详情页：
//!   * 分档小标题：左侧一根红色竖条 + 11px 加粗浅色字（「五星」「一星」…）
//!   * 图标格子：**带外框的竖长条**（80×160 的 `gui_img_beibao_pijikuangN.png`）
//!     或正方格，图标缩在框内中间，名字单独一行 10px 灰字
//!   * 格子密、留白少：单格宽度封顶 124，列数随宽度自适应
//!
//! 外框图按档位配色（金/紫/蓝/灰），与我的资产页同一套资源，
//! 因此图鉴与资产页的观感一致。

use crate::data::Entry;
use crate::ui::icons::IconCache;
use crate::ui::theme;
use eframe::egui::{self, Color32, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};

/// 藏宝阁的强调红（小标题竖条 / 选中页签）。
pub const RED: Color32 = Color32::from_rgb(0xc0, 0x44, 0x42);

/// 分档小标题：`▎五星` + 可选右侧说明。
pub fn section_title(ui: &mut Ui, title: &str, right: Option<&str>) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(3.0, 13.0), Sense::hover());
        ui.painter()
            .rect_filled(r, egui::CornerRadius::same(1), RED);
        ui.add_space(4.0);
        ui.label(
            RichText::new(title)
                .size(11.5)
                .strong()
                .color(Color32::from_rgb(0xe6, 0xdb, 0xc4)),
        );
        if let Some(t) = right {
            ui.add_space(6.0);
            ui.label(RichText::new(t).size(9.5).color(theme::DIM2));
        }
    });
    ui.add_space(5.0);
}

/// 无格子时的「无」占位（藏宝阁在每个空档位下就写一个「无」）。
pub fn empty_row(ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        ui.label(RichText::new("无").size(10.5).color(theme::DIM2));
    });
    ui.add_space(4.0);
}

/// 档位 → 外框图（同一套藏宝阁框，按档位换色）。
pub fn frame_of_rank(rank: i32) -> &'static str {
    match rank {
        5 => "others/gui_img_beibao_pijikuang5.png",  // 金
        4 => "others/gui_img_beibao_pijikuang27.png", // 紫
        3 => "others/gui_img_beibao_pijikuang4.png",  // 蓝
        _ => "others/gui_img_beibao_pijikuang3.png",  // 中性灰
    }
}

/// 稀有度 → 外框图（装备/套装用，与资产页保持一致）。
pub fn frame_of_rarity(rarity: &str) -> &'static str {
    match rarity {
        "legend" => "others/gui_img_beibao_pijikuang6.png", // 橙
        "set" => "others/gui_img_beibao_pijikuang7.png",    // 绿
        "gem" => "others/gui_img_beibao_pijikuang5.png",
        "rune" => "others/gui_img_beibao_pijikuang4.png",
        "pet" => "others/gui_img_beibao_pijikuang27.png",
        _ => "others/gui_img_beibao_pijikuang3.png",
    }
}

/// 画一张外框图；资源缺失时退回描边矩形，保证 Grid 不塌。
fn draw_frame(ui: &Ui, icons: &mut IconCache, rect: Rect, key: &str) {
    let ctx = ui.ctx().clone();
    let tex = if key.is_empty() {
        None
    } else {
        icons.get(&ctx, key).cloned()
    };
    match tex {
        Some(t) => {
            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(t.id(), rect, uv, Color32::WHITE);
        }
        None => {
            ui.painter().rect_filled(
                rect,
                egui::CornerRadius::same(3),
                Color32::from_rgb(0x1a, 0x12, 0x0e),
            );
            ui.painter().rect_stroke(rect,
                egui::CornerRadius::same(3),
                Stroke::new(1.0, Color32::from_rgb(0x4a, 0x36, 0x22)), egui::StrokeKind::Inside,);
        }
    }
}

/// 格子高度：竖长条 1:2，正方格 1:1；名字另占 15px。
pub fn cell_h(w: f32, tall: bool) -> f32 {
    if tall {
        w * 2.0 + 15.0
    } else {
        w + 15.0
    }
}

/// 一个藏宝阁格子：外框图 + 图标 + 星级 + 名字。
///
/// 返回是否被点击（调用方据此切换右侧详情）。
pub fn cell(
    ui: &mut Ui,
    e: &Entry,
    icons: &mut IconCache,
    w: f32,
    tall: bool,
    selected: bool,
) -> bool {
    let box_h = if tall { w * 2.0 } else { w };
    // 名字单独占一行（16px），必须一起分配高度，否则名字会画到下一行格子上。
    let (outer, resp) = ui.allocate_exact_size(Vec2::new(w, box_h + 16.0), Sense::click());
    let rect = Rect::from_min_size(outer.min, Vec2::new(w, box_h));

    // 外框图（选中时叠一层金色描边，与资产页的 hover 一致）
    let frame = if tall {
        frame_of_rarity(&e.rarity)
    } else {
        frame_of_rank(rank_of(e))
    };
    draw_frame(ui, icons, rect, frame);
    if selected || resp.hovered() {
        ui.painter().rect_stroke(rect,
            egui::CornerRadius::same(3),
            Stroke::new(1.0, theme::GOLD), egui::StrokeKind::Inside,);
    }

    // 图标：藏宝阁的图只占框中间一块，四周留出框的纹理。
    // 竖长条框的上半部分才是"格子"，下半是留白，所以图标要上移。
    let area = if tall {
        Rect::from_center_size(
            egui::pos2(rect.center().x, rect.top() + rect.height() * 0.42),
            Vec2::new(rect.width() * 0.82, rect.width() * 0.82),
        )
    } else {
        Rect::from_center_size(rect.center(), Vec2::splat(rect.width() * 0.74))
    };
    let ctx = ui.ctx().clone();
    if !e.icon_file.is_empty() {
        if let Some(t) = icons.get(&ctx, &e.icon_file).cloned() {
            let size = t.size_vec2();
            let scale = (area.width() / size.x).min(area.height() / size.y);
            let dst = Rect::from_center_size(area.center(), Vec2::new(size.x * scale, size.y * scale));
            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(t.id(), dst, uv, Color32::WHITE);
        }
    } else {
        ui.painter().text(
            area.center(),
            egui::Align2::CENTER_CENTER,
            &e.glyph,
            FontId::proportional(box_h * 0.30),
            Color32::from_rgba_unmultiplied(255, 255, 255, 90),
        );
    }

        // 星级：藏宝阁把星标在框内左上角，一串小金星。
        // 外框是透明 PNG，直接画在图上会被图标盖住，所以压在最上层重绘。
        if e.stars > 0 {
            let stars = "★".repeat(e.stars.min(5) as usize);
            ui.painter().text(
                egui::pos2(rect.left() + 5.0, rect.top() + 8.0),
                egui::Align2::LEFT_CENTER,
                stars,
                FontId::proportional(6.8),
                Color32::from_rgb(0xff, 0xd8, 0x86),
            );
        }

    // 名字：单行、居中、超宽截断
    let max_chars = ((w - 4.0) / 9.5).floor().max(3.0) as usize;
    let mut shown: String = e.name.chars().take(max_chars).collect();
    if e.name.chars().count() > max_chars {
        shown.push('…');
    }
    ui.painter().text(
        egui::pos2(rect.center().x, rect.bottom() + 8.0),
        egui::Align2::CENTER_CENTER,
        shown,
        FontId::proportional(9.5),
        if selected {
            theme::GOLD2
        } else {
            Color32::from_rgb(0xb0, 0xa4, 0x8c)
        },
    );

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    // 悬停预览：藏宝阁在商品页里也是鼠标移上去浮一层简短说明。
    let clicked = resp.clicked();
    resp.on_hover_ui(|ui| hover_card(ui, e));
    clicked
}

/// 悬停弹层：名字 + 副标题 + 前几条词条（完整版在右侧详情面板）。
fn hover_card(ui: &mut Ui, e: &Entry) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x13, 0x10, 0x0a))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x4a, 0x3a, 0x22)))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_max_width(300.0);
            ui.label(
                RichText::new(&e.name)
                    .size(12.0)
                    .strong()
                    .color(theme::GOLD2),
            );
            if !e.subtitle.is_empty() {
                ui.label(RichText::new(&e.subtitle).size(9.5).color(theme::DIM2));
            }
            let lines: Vec<String> = e
                .stats
                .iter()
                .take(5)
                .map(|s| format!("{}  {}", s.name, s.value))
                .collect();
            if !lines.is_empty() {
                ui.add_space(4.0);
                for l in lines {
                    ui.label(
                        RichText::new(l).size(10.0).color(Color32::from_rgb(0x9d, 0x91, 0x7a)),
                    );
                }
            } else if !e.desc.is_empty() {
                ui.add_space(4.0);
                let mut t: String = e.desc.chars().take(80).collect();
                if e.desc.chars().count() > 80 {
                    t.push('…');
                }
                ui.label(
                    RichText::new(t).size(10.0).color(Color32::from_rgb(0xa4, 0xd3, 0xb2)),
                );
            }
            if !e.bonuses.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{} 件套 · {} 档效果", e.set_pieces, e.bonuses.len()))
                        .size(9.5)
                        .color(Color32::from_rgb(0x8f, 0xdc, 0xa4)),
                );
            }
        });
}

/// 档位排名（5 金 / 4 紫 / 3 蓝 / 其余中性），决定外框图配色。
pub fn rank_of(e: &Entry) -> i32 {
    match e.category.as_str() {
        "gem" => e.stars.clamp(1, 5),
        "rune" => {
            if e.subtitle.contains("金色") {
                5
            } else if e.subtitle.contains("蓝色") {
                3
            } else {
                2
            }
        }
        _ => match e.rarity.as_str() {
            "legend" => 5,
            "set" => 4,
            "gem" => 5,
            "pet" => 4,
            _ => 2,
        },
    }
}

/// 一档格子网格：按可用宽度自动算列数，单格宽度封顶 `max_w`。
///
/// `items` 是 `(全局下标, 条目)`，全局下标用于把点击映射回列表位置。
pub fn grid(
    ui: &mut Ui,
    items: &[(usize, Entry)],
    icons: &mut IconCache,
    selected: usize,
    tall: bool,
    max_w: f32,
) -> Option<usize> {
    let mut clicked = None;
    let gap = 8.0;
    // 减去右侧滚动条 + 尾部 gap，避免最后一列被裁掉
    let avail = (ui.available_width() - 14.0).max(120.0);
    let cols = (((avail + gap) / (max_w + gap)).floor() as usize).max(1);
    let w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).min(max_w);
    for row in items.chunks(cols) {
        ui.horizontal(|ui| {
            for (idx, e) in row {
                if cell(ui, e, icons, w, tall, *idx == selected) {
                    clicked = Some(*idx);
                }
                ui.add_space(gap);
            }
        });
        ui.add_space(6.0);
    }
    clicked
}
