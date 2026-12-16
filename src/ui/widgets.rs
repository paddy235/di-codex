//! 各组件绘制。全部即时模式自绘，不依赖任何图片资源。

use crate::data::{Category, Entry, SetBonus, Stat};
use crate::ui::theme;
use eframe::egui::{
    self, Align, Color32, Rounding, FontId, Layout, Rect, Response, RichText, Sense, Stroke, Ui, Vec2,
};

// ---------------- 基础小组件 ----------------

pub fn section_label(ui: &mut Ui, text: &str, pad: f32) {
    ui.horizontal(|ui| {
        ui.add_space(pad);
        ui.label(
            RichText::new(text)
                .size(9.5)
                .color(Color32::from_rgb(0x4e, 0x46, 0x38)),
        );
    });
}

pub fn tab_button(ui: &mut Ui, text: &str, on: bool) {
    let galley_w = text.chars().count() as f32 * 12.0 + 24.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(galley_w, 26.0), Sense::click());
    let bg = if on {
        Color32::from_rgb(0x1c, 0x16, 0x10)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect, Rounding::same(4.0), bg);
    if on {
        ui.painter().rect_stroke(
            rect,
            Rounding::same(4.0),
            Stroke::new(1.0, theme::LINE2));
    }
    let color = if on { theme::GOLD2 } else { theme::DIM };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(12.0),
        color,
    );
}

pub fn nav_item(ui: &mut Ui, c: &Category, on: bool, _idx: usize) -> bool {
    let h = 27.0;
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());

    if on {
        let mut mesh = egui::epaint::Mesh::default();
        let bg = Color32::from_rgb(0x1f, 0x18, 0x10);
        mesh.colored_vertex(rect.left_top(), bg);
        mesh.colored_vertex(rect.left_bottom(), bg);
        mesh.colored_vertex(rect.right_top(), Color32::TRANSPARENT);
        mesh.colored_vertex(rect.right_bottom(), Color32::TRANSPARENT);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 3, 2);
        ui.painter().add(mesh);
        ui.painter().vline(
            rect.left(),
            rect.y_range(),
            Stroke::new(2.0, theme::GOLD),
        );
    }

    let color = if on { theme::GOLD2 } else { Color32::from_rgb(0xa3, 0x96, 0x7d) };
    // 色块
    let g = Rect::from_center_size(
        egui::pos2(rect.left() + 23.0, rect.center().y),
        Vec2::new(15.0, 15.0),
    );
    ui.painter().rect_filled(
        g,
        Rounding::same(3.0),
        theme::rarity_color(&c.code),
    );
    ui.painter().text(
        g.center(),
        egui::Align2::CENTER_CENTER,
        &c.glyph,
        FontId::proportional(8.5),
        Color32::from_rgb(0x0a, 0x09, 0x08),
    );
    // 名称
    ui.painter().text(
        egui::pos2(rect.left() + 38.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        &c.name,
        FontId::proportional(12.5),
        color,
    );
    // 计数
    let cnt = c.count.to_string();
    let cw = cnt.len() as f32 * 6.0 + 12.0;
    let crect = Rect::from_center_size(
        egui::pos2(rect.right() - 15.0 - cw / 2.0, rect.center().y),
        Vec2::new(cw, 15.0),
    );
    ui.painter()
        .rect_filled(crect, Rounding::same(7.0), Color32::from_rgb(0x14, 0x11, 0x09));
    ui.painter().text(
        crect.center(),
        egui::Align2::CENTER_CENTER,
        cnt,
        FontId::proportional(10.0),
        if on { theme::GOLD } else { theme::DIM2 },
    );

    resp.clicked()
}

pub fn tool_item(ui: &mut Ui, glyph: &str, name: &str, count: i32) {
    let h = 26.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    let g = Rect::from_center_size(
        egui::pos2(rect.left() + 23.0, rect.center().y),
        Vec2::new(15.0, 15.0),
    );
    ui.painter()
        .rect_filled(g, Rounding::same(3.0), Color32::from_rgb(0x3a, 0x2f, 0x22));
    ui.painter().text(
        g.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(9.0),
        theme::GOLD,
    );
    ui.painter().text(
        egui::pos2(rect.left() + 38.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        FontId::proportional(12.5),
        Color32::from_rgb(0xa3, 0x96, 0x7d),
    );
    ui.painter().text(
        egui::pos2(rect.right() - 15.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        count.to_string(),
        FontId::proportional(10.0),
        theme::DIM2,
    );
}

pub fn chip(ui: &mut Ui, text: &str, on: bool, closable: bool) -> bool {
    let label = if closable {
        format!("{text}  ✕")
    } else {
        text.to_string()
    };
    let w = label.chars().count() as f32 * 10.5 + 18.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::click());
    let (fg, bd, bg) = if on {
        (theme::GOLD2, Color32::from_rgb(0x4a, 0x3c, 0x28), Color32::from_rgb(0x1e, 0x18, 0x10))
    } else {
        (Color32::from_rgb(0x93, 0x86, 0x6f), theme::LINE, Color32::from_rgb(0x14, 0x10, 0x09))
    };
    ui.painter().rect_filled(rect, Rounding::same(10.0), bg);
    ui.painter().rect_stroke(rect, Rounding::same(10.0), Stroke::new(1.0, bd));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.0),
        fg,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

pub fn plain_tag(ui: &mut Ui, text: &str) {
    let w = text.chars().count() as f32 * 10.5 + 16.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::hover());
    ui.painter().rect_filled(
        rect,
        Rounding::same(4.0),
        Color32::from_rgb(0x14, 0x10, 0x09),
    );
    ui.painter().rect_stroke(rect, Rounding::same(4.0), Stroke::new(1.0, theme::LINE));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(11.0),
        Color32::from_rgb(0x93, 0x86, 0x6f),
    );
}

// ---------------- 图标 ----------------

/// 渐变方块图标 + 字形 + 星级。
pub fn portrait(ui: &mut Ui, e: &Entry, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(size, size), Sense::hover());
    let (hi, lo) = theme::icon_gradient(&e.rarity);
    let p = ui.painter();
    let r = Rounding::same(5.0);
    // 竖向渐变底
    let mut mesh = egui::epaint::Mesh::default();
    mesh.colored_vertex(rect.left_top(), hi);
    mesh.colored_vertex(rect.right_top(), hi);
    mesh.colored_vertex(rect.left_bottom(), lo);
    mesh.colored_vertex(rect.right_bottom(), lo);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    p.add(egui::epaint::Shape::mesh(mesh));

    // 有真实图标就贴图，否则退回字形占位。
    if let Some(tex) = &e.icon_tex {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        p.image(tex.id(), rect, uv, Color32::WHITE);
    } else {
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            &e.glyph,
            FontId::proportional(size * 0.38),
            Color32::from_rgba_unmultiplied(0, 0, 0, 158),
        );
    }

    if e.stars > 0 {
        let stars: String = "★".repeat(e.stars as usize);
        p.text(
            egui::pos2(rect.center().x, rect.bottom() + 3.0),
            egui::Align2::CENTER_CENTER,
            stars,
            FontId::proportional(7.5),
            Color32::from_rgb(0xff, 0xd4, 0x79),
        );
    }
    let _ = r;
}

// ---------------- 卡片 ----------------

pub fn entry_card(ui: &mut Ui, e: &Entry, width: f32, selected: bool) -> bool {
    // 高度随属性条数（最多 3 条）自适应，避免短卡片留大片空白
    let n = e.stats.len().min(3) as f32;
    let h = 104.0 + n * 15.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click());
    let p = ui.painter();

    let bg_a = if selected {
        Color32::from_rgb(0x20, 0x18, 0x0f)
    } else {
        theme::CARD_A
    };
    let bg_b = if selected {
        Color32::from_rgb(0x12, 0x0e, 0x0a)
    } else {
        theme::CARD_B
    };
    let mut mesh = egui::epaint::Mesh::default();
    mesh.colored_vertex(rect.left_top(), bg_a);
    mesh.colored_vertex(rect.right_top(), bg_a);
    mesh.colored_vertex(rect.left_bottom(), bg_b);
    mesh.colored_vertex(rect.right_bottom(), bg_b);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    p.add(egui::epaint::Shape::mesh(mesh));

    let (bd, bw) = if selected {
        (theme::GOLD, 1.0)
    } else {
        (Color32::from_rgb(0x28, 0x20, 0x16), 1.0)
    };
    p.rect_stroke(rect, theme::card_radius(), Stroke::new(bw, bd));
    if selected {
        p.rect_stroke(
            rect.shrink(1.0),
            theme::card_radius(),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 164, 92, 60)));
    }

    // 图标
    let pad = 9.0;
    let icon_rect = Rect::from_min_size(
        egui::pos2(rect.left() + pad, rect.top() + pad),
        Vec2::new(46.0, 46.0),
    );
    draw_icon(p, icon_rect, e);

    // 文本
    let tx = icon_rect.right() + 8.0;
    let max_tw = rect.right() - pad - tx;
    p.text(
        egui::pos2(tx, rect.top() + pad + 8.0),
        egui::Align2::LEFT_CENTER,
        clip(ui, &e.name, max_tw, 12.0),
        FontId::proportional(12.0),
        Color32::from_rgb(0xea, 0xde, 0xc8),
    );
    p.text(
        egui::pos2(tx, rect.top() + pad + 25.0),
        egui::Align2::LEFT_CENTER,
        clip(ui, &e.subtitle, max_tw, 10.0),
        FontId::proportional(10.0),
        Color32::from_rgb(0x6b, 0x61, 0x50),
    );
    // 稀有度角标
    let (fg, bd2, bg2) = theme::rarity_badge(&e.rarity);
    let rl = rarity_text(&e.rarity);
    let rw = rl.chars().count() as f32 * 9.0 + 12.0;
    let rrect = Rect::from_min_size(
        egui::pos2(tx, rect.top() + pad + 38.0),
        Vec2::new(rw, 14.0),
    );
    p.rect_filled(rrect, Rounding::same(3.0), bg2);
    p.rect_stroke(rrect, Rounding::same(3.0), Stroke::new(1.0, bd2));
    p.text(
        rrect.center(),
        egui::Align2::CENTER_CENTER,
        rl,
        FontId::proportional(9.0),
        fg,
    );

    // 分隔线 + 属性
    let sep_y = rect.top() + pad + 62.0;
    p.hline(
        (rect.left() + pad)..=(rect.right() - pad),
        sep_y,
        Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)),
    );

    let mut y = sep_y + 11.0;
    for s in e.stats.iter().take(3) {
        p.text(
            egui::pos2(rect.left() + pad, y),
            egui::Align2::LEFT_CENTER,
            &s.name,
            FontId::proportional(10.5),
            Color32::from_rgb(0x85, 0x7a, 0x64),
        );
        let up = s.value.starts_with('+') && s.value.contains('%');
        p.text(
            egui::pos2(rect.right() - pad, y),
            egui::Align2::RIGHT_CENTER,
            &s.value,
            FontId::proportional(10.5),
            if up {
                Color32::from_rgb(0x7f, 0xcb, 0x90)
            } else {
                theme::VALUE
            },
        );
        y += 15.0;
    }

    resp.clicked()
}

fn draw_icon(p: &egui::Painter, rect: Rect, e: &Entry) {
    let (hi, lo) = theme::icon_gradient(&e.rarity);
    let mut mesh = egui::epaint::Mesh::default();
    mesh.colored_vertex(rect.left_top(), hi);
    mesh.colored_vertex(rect.right_top(), hi);
    mesh.colored_vertex(rect.left_bottom(), lo);
    mesh.colored_vertex(rect.right_bottom(), lo);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    p.add(egui::epaint::Shape::mesh(mesh));

    // 真实游戏图标优先；没有时退回稀有度渐变 + 字形。
    if let Some(tex) = &e.icon_tex {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        p.image(tex.id(), rect.shrink(1.0), uv, Color32::WHITE);
    } else {
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            &e.glyph,
            FontId::proportional(18.0),
            Color32::from_rgba_unmultiplied(0, 0, 0, 158),
        );
    }
    p.rect_stroke(
        rect,
        Rounding::same(5.0),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)));
    if e.stars > 0 {
        p.text(
            egui::pos2(rect.center().x, rect.bottom() + 3.0),
            egui::Align2::CENTER_CENTER,
            "★".repeat(e.stars as usize),
            FontId::proportional(6.5),
            Color32::from_rgb(0xff, 0xd4, 0x79),
        );
    }
}

fn rarity_text(r: &str) -> &'static str {
    match r {
        "set" => "套装",
        "legend" => "传奇",
        "gem" => "传奇宝石",
        "pet" => "宠物",
        "rune" => "符文",
        "class" => "职业",
        "char" => "角色",
        _ => "物品",
    }
}

fn clip(ui: &Ui, text: &str, max_w: f32, size: f32) -> String {
    let font = FontId::proportional(size);
    let mut out = text.to_string();
    let full = ui.fonts(|f| f.layout_no_wrap(out.clone(), font.clone(), Color32::WHITE));
    if full.size().x <= max_w {
        return out;
    }
    let chars: Vec<char> = out.chars().collect();
    for n in (1..chars.len()).rev() {
        let cand: String = chars[..n].iter().collect::<String>() + "…";
        let g = ui.fonts(|f| f.layout_no_wrap(cand.clone(), font.clone(), Color32::WHITE));
        if g.size().x <= max_w {
            return cand;
        }
    }
    out.truncate(1);
    out
}

// ---------------- 详情区组件 ----------------

pub fn sect_title(ui: &mut Ui, title: &str, right: Option<&str>) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .size(9.5)
                .color(Color32::from_rgb(0x5f, 0x56, 0x47)),
        );
        if let Some(r) = right {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(r)
                        .size(10.0)
                        .color(Color32::from_rgb(0x46, 0x3f, 0x33)),
                );
            });
        }
    });
    ui.add_space(4.0);
}

pub fn stat_row(ui: &mut Ui, s: &Stat) {
    let h = 22.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    if s.primary {
        ui.painter().rect_filled(
            rect,
            Rounding::ZERO,
            Color32::from_rgb(0x19, 0x13, 0x07),
        );
    }
    ui.painter().hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0, Color32::from_rgb(0x1b, 0x16, 0x10)),
    );
    ui.painter().text(
        egui::pos2(rect.left() + 9.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        &s.name,
        FontId::proportional(11.0),
        Color32::from_rgb(0x98, 0x8b, 0x73),
    );
    ui.painter().text(
        egui::pos2(rect.right() - 9.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        &s.value,
        FontId::proportional(11.0),
        Color32::from_rgb(0xe2, 0xd0, 0xa0),
    );
}

pub fn bonus_row(ui: &mut Ui, b: &SetBonus) {
    let active = b.active;
    let text_color = if active {
        Color32::from_rgb(0xa4, 0xd3, 0xb2)
    } else {
        Color32::from_rgb(0x5f, 0x56, 0x47)
    };
    let fill = if active {
        Color32::from_rgb(0x0f, 0x1b, 0x13)
    } else {
        Color32::from_rgb(0x12, 0x10, 0x0b)
    };
    let stroke = if active {
        Color32::from_rgb(0x22, 0x40, 0x2c)
    } else {
        Color32::from_rgb(0x24, 0x1d, 0x15)
    };
    egui::Frame::none()
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke))
        .rounding(Rounding::same(5.0))
        .inner_margin(egui::Margin::symmetric(9.0, 7.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(format!("{} 件套", b.pieces))
                    .size(9.5)
                    .color(if active {
                        Color32::from_rgb(0x5b, 0x7a, 0x64)
                    } else {
                        Color32::from_rgb(0x4e, 0x46, 0x38)
                    }),
            );
            ui.add_space(1.0);
            ui.label(RichText::new(&b.text).size(11.0).color(text_color));
        });
    ui.add_space(5.0);
}

pub fn source_row(ui: &mut Ui, text: &str) {
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
    ui.painter().vline(
        rect.left() + 1.0,
        rect.y_range(),
        Stroke::new(2.0, theme::LINE),
    );
    ui.painter().text(
        egui::pos2(rect.left() + 9.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        FontId::proportional(10.5),
        Color32::from_rgb(0x7a, 0x70, 0x60),
    );
}

pub fn tag(ui: &mut Ui, text: &str) {
    let w = text.chars().count() as f32 * 9.5 + 14.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::hover());
    ui.painter().rect_filled(
        rect,
        Rounding::same(3.0),
        Color32::from_rgb(0x12, 0x10, 0x0b),
    );
    ui.painter().rect_stroke(
        rect,
        Rounding::same(3.0),
        Stroke::new(1.0, Color32::from_rgb(0x28, 0x20, 0x16)));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(9.5),
        theme::DIM,
    );
}

#[allow(dead_code)]
pub fn clickable(ui: &mut Ui, size: Vec2) -> Response {
    ui.allocate_exact_size(size, Sense::click()).1
}
