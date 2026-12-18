//! 暗黑风配色：黑金 + 分类强调色。所有色值集中在这里，方便整体换皮。

use eframe::egui::{Color32, CornerRadius, Stroke};

pub const BG: Color32 = Color32::from_rgb(0x0a, 0x09, 0x08);
pub const PANEL: Color32 = Color32::from_rgb(0x13, 0x10, 0x0c);
pub const CARD_A: Color32 = Color32::from_rgb(0x19, 0x14, 0x10);
pub const CARD_B: Color32 = Color32::from_rgb(0x0f, 0x0c, 0x09);
pub const LINE: Color32 = Color32::from_rgb(0x2b, 0x23, 0x18);
pub const LINE2: Color32 = Color32::from_rgb(0x3a, 0x2f, 0x22);
pub const GOLD: Color32 = Color32::from_rgb(0xc8, 0xa4, 0x5c);
pub const GOLD2: Color32 = Color32::from_rgb(0xec, 0xd6, 0xa4);
pub const TEXT: Color32 = Color32::from_rgb(0xe2, 0xd9, 0xc8);
pub const DIM: Color32 = Color32::from_rgb(0x8d, 0x80, 0x69);
pub const DIM2: Color32 = Color32::from_rgb(0x5f, 0x56, 0x47);
pub const VALUE: Color32 = Color32::from_rgb(0xc9, 0xb9, 0x8f);
pub const GREEN: Color32 = Color32::from_rgb(0x4a, 0xa4, 0x63);
pub const ORANGE: Color32 = Color32::from_rgb(0xc8, 0x74, 0x2a);
pub const RED: Color32 = Color32::from_rgb(0xb2, 0x3c, 0x3c);
pub const PURPLE: Color32 = Color32::from_rgb(0x7a, 0x5b, 0xc4);
pub const CYAN: Color32 = Color32::from_rgb(0x3d, 0x8f, 0xa8);

/// 稀有度 → 主色
pub fn rarity_color(rarity: &str) -> Color32 {
    match rarity {
        "set" => GREEN,
        "legend" => ORANGE,
        "gem" => RED,
        "pet" => PURPLE,
        "rune" => CYAN,
        _ => GOLD,
    }
}

/// 稀有度 → (浅色文字, 边框, 底色)，用于卡片角标
pub fn rarity_badge(rarity: &str) -> (Color32, Color32, Color32) {
    match rarity {
        "set" => (
            Color32::from_rgb(0x8f, 0xdc, 0xa4),
            Color32::from_rgb(0x2f, 0x7a, 0x45),
            Color32::from_rgb(0x12, 0x2a, 0x1a),
        ),
        "legend" => (
            Color32::from_rgb(0xf2, 0xbe, 0x86),
            Color32::from_rgb(0x8a, 0x4d, 0x1e),
            Color32::from_rgb(0x29, 0x1a, 0x0d),
        ),
        "gem" => (
            Color32::from_rgb(0xf0, 0x9a, 0x9a),
            Color32::from_rgb(0x7d, 0x28, 0x28),
            Color32::from_rgb(0x29, 0x0f, 0x0f),
        ),
        "pet" => (
            Color32::from_rgb(0xc3, 0xad, 0xea),
            Color32::from_rgb(0x5b, 0x3f, 0xa0),
            Color32::from_rgb(0x1b, 0x14, 0x33),
        ),
        "rune" => (
            Color32::from_rgb(0x9f, 0xdc, 0xec),
            Color32::from_rgb(0x2b, 0x6b, 0x82),
            Color32::from_rgb(0x0e, 0x27, 0x30),
        ),
        _ => (GOLD2, LINE2, Color32::from_rgb(0x1e, 0x18, 0x10)),
    }
}

/// 稀有度 → 图标渐变的亮/暗端
pub fn icon_gradient(rarity: &str) -> (Color32, Color32) {
    match rarity {
        "set" => (
            Color32::from_rgb(0x7f, 0xd9, 0x96),
            Color32::from_rgb(0x17, 0x3f, 0x24),
        ),
        "legend" => (
            Color32::from_rgb(0xf2, 0xa9, 0x5e),
            Color32::from_rgb(0x55, 0x2c, 0x0f),
        ),
        "gem" => (
            Color32::from_rgb(0xea, 0x70, 0x70),
            Color32::from_rgb(0x42, 0x12, 0x12),
        ),
        "pet" => (
            Color32::from_rgb(0xb1, 0x93, 0xec),
            Color32::from_rgb(0x29, 0x1b, 0x52),
        ),
        "rune" => (
            Color32::from_rgb(0x74, 0xc7, 0xe0),
            Color32::from_rgb(0x0f, 0x30, 0x38),
        ),
        _ => (
            Color32::from_rgb(0xe0, 0xc4, 0x8a),
            Color32::from_rgb(0x3a, 0x2f, 0x22),
        ),
    }
}

pub fn panel_frame() -> eframe::egui::Frame {
    eframe::egui::Frame::NONE.fill(PANEL)
}

pub fn hairline() -> Stroke {
    Stroke::new(1.0, LINE)
}

pub fn card_radius() -> CornerRadius {
    CornerRadius::same(6)
}

/// 全局样式
pub fn install(ctx: &eframe::egui::Context) {
    use eframe::egui::{FontFamily, FontId, TextStyle};

    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = Color32::from_rgb(0x0b, 0x09, 0x07);
    style.visuals.widgets.noninteractive.bg_stroke = hairline();
    style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(0x14, 0x10, 0x09);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x1e, 0x18, 0x10);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(0x24, 0x1d, 0x12);
    style.visuals.selection.bg_fill = Color32::from_rgb(0x3a, 0x2f, 0x22);
    style.visuals.selection.stroke = Stroke::new(1.0, GOLD);
    style.visuals.override_text_color = Some(TEXT);

    style.text_styles = [
        (TextStyle::Small, FontId::new(10.5, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(12.5, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(12.5, FontFamily::Proportional)),
        (TextStyle::Heading, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(11.5, FontFamily::Monospace)),
    ]
    .into();

    style.spacing.item_spacing = eframe::egui::vec2(6.0, 5.0);
    ctx.set_style(style);
}
