//! 各组件绘制。全部即时模式自绘，不依赖任何图片资源。

use crate::data::{Category, Entry, SetBonus, Stat};
use crate::ui::theme;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, Rect, Response, RichText, Sense, Stroke, Ui, Vec2,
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

/// 顶栏页签按钮。返回是否被点击（调用方据此切换页面）。
pub fn tab_button(ui: &mut Ui, text: &str, on: bool) -> bool {
    let galley_w = text.chars().count() as f32 * 12.0 + 24.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(galley_w, 26.0), Sense::click());
    let bg = if on {
        Color32::from_rgb(0x1c, 0x16, 0x10)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(4), bg);
    if on {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(4),
            Stroke::new(1.0, theme::LINE2), egui::StrokeKind::Inside);
    }
    let color = if on { theme::GOLD2 } else { theme::DIM };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(12.0),
        color,
    );
    resp.clicked()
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
        CornerRadius::same(3),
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
        .rect_filled(crect, CornerRadius::same(7), Color32::from_rgb(0x14, 0x11, 0x09));
    ui.painter().text(
        crect.center(),
        egui::Align2::CENTER_CENTER,
        cnt,
        FontId::proportional(10.0),
        if on { theme::GOLD } else { theme::DIM2 },
    );

    resp.clicked()
}

/// 工具区一行。返回是否被点击（可点项才返回 true）。
pub fn tool_item_ex(ui: &mut Ui, glyph: &str, name: &str, right: &str, on: bool, clickable: bool) -> bool {
    tool_item_badge(ui, glyph, name, right, on, clickable, false)
}

/// 同 `tool_item_ex`，但图标右上角可以带一个**高亮小圆点**（有新版本时用）。
///
/// 圆点带一圈缓慢呼吸的光晕：静态截图里也明显，动起来又不刺眼。
pub fn tool_item_badge(
    ui: &mut Ui,
    glyph: &str,
    name: &str,
    right: &str,
    on: bool,
    clickable: bool,
    badge: bool,
) -> bool {
    let h = 26.0;
    let sense = if clickable { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), sense);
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
    } else if resp.hovered() && clickable {
        ui.painter().rect_filled(
            rect,
            CornerRadius::ZERO,
            Color32::from_rgb(0x16, 0x12, 0x0c),
        );
    }
    let g = Rect::from_center_size(
        egui::pos2(rect.left() + 23.0, rect.center().y),
        Vec2::new(15.0, 15.0),
    );
    ui.painter()
        .rect_filled(g, CornerRadius::same(3), Color32::from_rgb(0x3a, 0x2f, 0x22));
    ui.painter().text(
        g.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(9.0),
        theme::GOLD,
    );
    // 有新版：图标右上角一个亮点 + 呼吸光晕
    if badge {
        let t = ui.input(|i| i.time) as f32;
        let pulse = 0.5 + 0.5 * (t * 2.6).sin(); // 0..1
        let c = egui::pos2(g.right() - 1.5, g.top() + 1.5);
        let halo = Color32::from_rgba_unmultiplied(0xff, 0x6a, 0x3d, (90.0 * (1.0 - pulse)) as u8);
        ui.painter().circle_filled(c, 3.0 + 2.4 * (1.0 - pulse), halo);
        ui.painter().circle_filled(c, 2.6, Color32::from_rgb(0xff, 0x7a, 0x45));
        ui.painter()
            .circle_stroke(c, 2.6, Stroke::new(1.0, Color32::from_rgb(0xff, 0xd9, 0xb0)));
    }
    ui.painter().text(
        egui::pos2(rect.left() + 38.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        FontId::proportional(12.5),
        if badge {
            theme::GOLD2
        } else if on {
            theme::GOLD2
        } else {
            Color32::from_rgb(0xa3, 0x96, 0x7d)
        },
    );
    ui.painter().text(
        egui::pos2(rect.right() - 15.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        right,
        FontId::proportional(10.0),
        if badge {
            Color32::from_rgb(0xff, 0xa0, 0x6a)
        } else {
            theme::DIM2
        },
    );
    if clickable && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if badge {
        // 呼吸动画需要持续重绘，否则圆点会停在某一帧
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    }
    clickable && resp.clicked()
}

pub fn tool_item(ui: &mut Ui, glyph: &str, name: &str, count: i32) {
    tool_item_ex(ui, glyph, name, &count.to_string(), false, false);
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
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0, bd), egui::StrokeKind::Inside);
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
        CornerRadius::same(4),
        Color32::from_rgb(0x14, 0x10, 0x09),
    );
    ui.painter().rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, theme::LINE), egui::StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(11.0),
        Color32::from_rgb(0x93, 0x86, 0x6f),
    );
}

// ---------------- 图标 ----------------

/// 详情页头部的大图标：藏宝阁外框图 + 图标 + 星级。
///
/// 与「我的资产」页的详情头一致：先铺一层品质外框（透明 PNG），
/// 再把图标按比例放进框中间；没有外框资源时退回原来的渐变占位。
pub fn portrait(ui: &mut Ui, e: &Entry, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(size, size), Sense::hover());
    let p = ui.painter();
    let (hi, lo) = theme::icon_gradient(&e.rarity);
    let mut mesh = egui::epaint::Mesh::default();
    mesh.colored_vertex(rect.left_top(), hi);
    mesh.colored_vertex(rect.right_top(), hi);
    mesh.colored_vertex(rect.left_bottom(), lo);
    mesh.colored_vertex(rect.right_bottom(), lo);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    p.add(egui::epaint::Shape::mesh(mesh));

    if let Some(tex) = &e.icon_tex {
        let area = rect.shrink(size * 0.14);
        let s = tex.size_vec2();
        let scale = (area.width() / s.x).min(area.height() / s.y);
        let dst = Rect::from_center_size(area.center(), Vec2::new(s.x * scale, s.y * scale));
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        p.image(tex.id(), dst, uv, Color32::WHITE);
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
        let stars: String = "★".repeat(e.stars.min(5) as usize);
        p.text(
            egui::pos2(rect.center().x, rect.bottom() - 2.0),
            egui::Align2::CENTER_BOTTOM,
            stars,
            FontId::proportional(8.0),
            Color32::from_rgb(0xff, 0xd4, 0x79),
        );
    }
}

// ---------------- 卡片 ----------------

pub fn entry_card(ui: &mut Ui, e: &Entry, width: f32, selected: bool) -> bool {
    // 传奇宝石卡片形态不同：下方放「说明描述」，不放属性行
    if e.category == "gem" {
        return gem_card(ui, e, width, selected);
    }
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
    p.rect_stroke(rect, theme::card_radius(), Stroke::new(bw, bd), egui::StrokeKind::Inside);
    if selected {
        p.rect_stroke(
            rect.shrink(1.0),
            theme::card_radius(),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 164, 92, 60)), egui::StrokeKind::Inside);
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
    p.rect_filled(rrect, CornerRadius::same(3), bg2);
    p.rect_stroke(rrect, CornerRadius::same(3), Stroke::new(1.0, bd2), egui::StrokeKind::Inside);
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
    // 左右两列各占一半宽度，长文本必须裁剪 —— 否则名字和数值会叠在一起
    let half = (rect.width() - pad * 2.0) * 0.5 - 4.0;
    for s in e.stats.iter().take(3) {
        p.text(
            egui::pos2(rect.left() + pad, y),
            egui::Align2::LEFT_CENTER,
            clip(ui, &s.name, half, 10.5),
            FontId::proportional(10.5),
            Color32::from_rgb(0x85, 0x7a, 0x64),
        );
        let up = s.value.starts_with('+') && s.value.contains('%');
        p.text(
            egui::pos2(rect.right() - pad, y),
            egui::Align2::RIGHT_CENTER,
            clip(ui, &s.value, half, 10.5),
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

/// 传奇宝石卡片：图标 + 名字 + 档位 + **一段说明描述**。
///
/// 说明描述是这颗宝石自己的效果文案；升级材料不在这里出现（见「宝石升级」页）。
pub fn gem_card(ui: &mut Ui, e: &Entry, width: f32, selected: bool) -> bool {
    let desc_w = width - 9.0 * 2.0;
    let font = FontId::proportional(10.0);
    let text_color = Color32::from_rgb(0x8d, 0x80, 0x69);
    let galley = ui.fonts(|f| {
        f.layout(
            e.desc.clone(),
            font.clone(),
            text_color,
            desc_w,
        )
    });
    // 最多 4 行，超出打省略号（egui 没有原生省略，这里按行数裁）
    const MAX_LINES: usize = 4;
    let row_h = ui.fonts(|f| f.row_height(&font));
    let lines = galley.rows.len().min(MAX_LINES);
    let desc_h = (lines as f32) * row_h + 2.0;

    let h = 9.0 + 62.0 + 10.0 + desc_h + 9.0;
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
    p.rect_stroke(rect, theme::card_radius(), Stroke::new(bw, bd), egui::StrokeKind::Inside);
    if selected {
        p.rect_stroke(rect.shrink(1.0),
            theme::card_radius(),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 164, 92, 60)), egui::StrokeKind::Inside,);
    }

    // 图标
    let pad = 9.0;
    let icon_rect = Rect::from_min_size(
        egui::pos2(rect.left() + pad, rect.top() + pad),
        Vec2::new(46.0, 46.0),
    );
    draw_icon(p, icon_rect, e);

    // 名字 + 副标题 + 稀有度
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
    let (fg, bd2, bg2) = theme::rarity_badge(&e.rarity);
    let rl = rarity_text(&e.rarity);
    let rw = rl.chars().count() as f32 * 9.0 + 12.0;
    let rrect = Rect::from_min_size(
        egui::pos2(tx, rect.top() + pad + 38.0),
        Vec2::new(rw, 14.0),
    );
    p.rect_filled(rrect, CornerRadius::same(3), bg2);
    p.rect_stroke(rrect, CornerRadius::same(3), Stroke::new(1.0, bd2), egui::StrokeKind::Inside);
    p.text(
        rrect.center(),
        egui::Align2::CENTER_CENTER,
        rl,
        FontId::proportional(9.0),
        fg,
    );

    // 分隔线 + 说明描述
    let sep_y = rect.top() + pad + 62.0;
    p.hline(
        (rect.left() + pad)..=(rect.right() - pad),
        sep_y,
        Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)),
    );
    let desc_top = sep_y + 6.0;
    let desc_rect = Rect::from_min_max(
        egui::pos2(rect.left() + pad, desc_top),
        egui::pos2(rect.right() - pad, desc_top + desc_h),
    );
    // 超过 MAX_LINES 行就靠裁剪矩形截断（Galley 是 Arc，不能原地裁剪行）
    let painter = ui.painter().with_clip_rect(desc_rect);
    painter.galley(desc_rect.min, galley, text_color);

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
        CornerRadius::same(5),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)), egui::StrokeKind::Inside);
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
    // 藏宝阁的小标题：左侧一根红竖条 + 加粗浅色字，右侧可挂一句说明。
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(3.0, 12.0), Sense::hover());
        ui.painter()
            .rect_filled(r, CornerRadius::same(1), crate::ui::cbgstyle::RED);
        ui.add_space(3.0);
        ui.label(
            RichText::new(title)
                .size(11.0)
                .strong()
                .color(Color32::from_rgb(0xe4, 0xd9, 0xc2)),
        );
        if let Some(r) = right {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(r)
                        .size(9.5)
                        .color(Color32::from_rgb(0x5f, 0x56, 0x47)),
                );
            });
        }
    });
    ui.add_space(5.0);
}

/// 「这块没有数据」的统一提示框。
///
/// 图鉴里有些字段客户端本来就不提供（例：符文的固定词条），
/// 直接留白会被当成加载失败，所以用一句话说明原因 + 一句补充，
/// 视觉上做成低饱和度的虚线框，不抢正文注意力。
pub fn empty_hint(ui: &mut Ui, text: &str) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x10, 0x0d, 0x09))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x2a, 0x22, 0x18)))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(9, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("i")
                        .size(9.5)
                        .strong()
                        .color(Color32::from_rgb(0x7a, 0x6a, 0x4c)),
                );
                ui.add_space(5.0);
                ui.label(
                    RichText::new(text)
                        .size(10.0)
                        .color(Color32::from_rgb(0x8d, 0x82, 0x6d)),
                );
            });
        });
}

pub fn stat_row(ui: &mut Ui, s: &Stat) {
    // 值可能是整段客户端文本（套装 2/4/6 档效果就塞在 stats 里），
    // 所以按"键在左、值在右并可换行"排，不能单行硬排。
    let w = ui.available_width();
    let key_w = (w * 0.34).clamp(56.0, 120.0);
    let val_w = w - key_w - 26.0;
    let font = FontId::proportional(11.0);
    let galley = ui.fonts(|f| {
        f.layout(
            s.value.clone(),
            font.clone(),
            Color32::from_rgb(0xe2, 0xd0, 0xa0),
            val_w.max(40.0),
        )
    });
    let h = (galley.size().y + 9.0).max(22.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    if s.primary {
        ui.painter().rect_filled(
            rect,
            CornerRadius::ZERO,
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
        clip(ui, &s.name, key_w - 8.0, 11.0),
        font,
        Color32::from_rgb(0x98, 0x8b, 0x73),
    );
    ui.painter().galley(
        egui::pos2(rect.right() - 9.0 - val_w.max(40.0), rect.top() + 4.5),
        galley,
        Color32::from_rgb(0xe2, 0xd0, 0xa0),
    );
}

pub fn bonus_row(ui: &mut Ui, b: &SetBonus) {
    // 图鉴里没有"玩家已穿几件"的事实，所以默认全部按正常可读色展示；
    // `b.active` 留给配装页用（那里能拿到真实件数），本页不参与判定。
    let _ = b.active;
    let active = true;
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
    egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(9, 7))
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
        CornerRadius::same(3),
        Color32::from_rgb(0x12, 0x10, 0x0b),
    );
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(3),
        Stroke::new(1.0, Color32::from_rgb(0x28, 0x20, 0x16)), egui::StrokeKind::Inside);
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

// ---------------- 套装筛选（下拉 + 部位） ----------------

/// 一个「▾ 当前值」的下拉按钮。返回被点中的新值（None=没动）。
///
/// `all_label` 是"全部"那一项的显示文字；选中它等价于 `selected = None`。
pub fn set_dropdown(
    ui: &mut Ui,
    id: &str,
    label: &str,
    selected: Option<&str>,
    items: &[String],
    all_label: &str,
) -> Option<Option<String>> {
    set_dropdown_w(ui, id, label, selected, items, all_label, None)
}

/// 同 `set_dropdown`，但可以指定宽度（左栏这种窄容器用 `Some(可用宽度)`）。
pub fn set_dropdown_w(
    ui: &mut Ui,
    id: &str,
    label: &str,
    selected: Option<&str>,
    items: &[String],
    all_label: &str,
    fixed_w: Option<f32>,
) -> Option<Option<String>> {
    // 横向布局里 available_width 是"剩余空间"，拿它当宽度会把同行后面的控件全挤出去。
    // 所以这里按内容估宽，并夹在 [110, 220] 之间。
    let text = selected.unwrap_or(all_label).to_string();
    let w = match fixed_w {
        Some(f) => f.max(90.0),
        None => {
            let est = (label.chars().count() as f32 * 9.5)
                + (text.chars().count() as f32 * 11.5)
                + 34.0;
            est.clamp(110.0, 220.0)
        }
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::click());
    let hovered = resp.hovered();

    let bg = if hovered {
        Color32::from_rgb(0x1e, 0x18, 0x10)
    } else {
        Color32::from_rgb(0x14, 0x10, 0x09)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(4), bg);
    ui.painter()
        .rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, theme::LINE), egui::StrokeKind::Inside);

    // 左侧小标签（如「套装」），右侧 ▾
    let on = selected.is_some();
    let label_w = if label.is_empty() {
        0.0
    } else {
        ui.painter().text(
            egui::pos2(rect.left() + 8.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            FontId::proportional(9.5),
            Color32::from_rgb(0x5f, 0x56, 0x47),
        );
        label.chars().count() as f32 * 9.5 + 10.0
    };
    let max_text_w = (rect.width() - label_w - 26.0).max(20.0);
    let shown = clip_text(ui, &text, max_text_w, 11.0);
    ui.painter().text(
        egui::pos2(rect.left() + 8.0 + label_w, rect.center().y),
        egui::Align2::LEFT_CENTER,
        shown,
        FontId::proportional(11.0),
        if on { theme::GOLD2 } else { theme::DIM },
    );
    ui.painter().text(
        egui::pos2(rect.right() - 8.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        "▾",
        FontId::proportional(9.0),
        Color32::from_rgb(0x6b, 0x61, 0x50),
    );

    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    // 展开状态必须存在 egui 的 memory 里 —— 只在"按钮被点中的那一帧"渲染弹层的话，
    // 下一帧 clicked() 已为 false，弹层立刻消失，永远点不到里面的选项。
    let state_id = egui::Id::new(("setdd_open", id));
    let mut open: bool = ui.ctx().data(|d| d.get_temp(state_id).unwrap_or(false));
    if resp.clicked() {
        open = !open;
        ui.ctx().data_mut(|d| d.insert_temp(state_id, open));
    }
    if !open {
        return None;
    }

    let mut picked: Option<Option<String>> = None;
    let mut still_open = true;
    let area = egui::Area::new(egui::Id::new(("setdd_area", id)))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(rect.left(), rect.bottom() + 2.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style())
                .fill(Color32::from_rgb(0x16, 0x12, 0x0d))
                .stroke(Stroke::new(1.0, theme::LINE2))
                .show(ui, |ui| {
                    ui.set_min_width(rect.width());
                    ui.set_max_height(360.0);
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        if dd_item(ui, all_label, !on) {
                            picked = Some(None);
                        }
                        for it in items {
                            let cur = selected == Some(it.as_str());
                            if dd_item(ui, it, cur) {
                                picked = Some(Some(it.clone()));
                            }
                        }
                    });
                });
        });

    // 点弹层外面就收起。用"这一帧是否在弹层矩形内按下"判断，不看 hover，
    // 否则鼠标一移开就自己关掉。
    let inside = area
        .response
        .rect
        .expand(2.0)
        .contains(ui.ctx().pointer_interact_pos().unwrap_or(egui::pos2(-1.0, -1.0)))
        || rect.contains(ui.ctx().pointer_interact_pos().unwrap_or(egui::pos2(-1.0, -1.0)));
    if ui.ctx().input(|i| i.pointer.any_click()) && !inside {
        still_open = false;
    }
    if picked.is_some() {
        still_open = false;
    }
    ui.ctx().data_mut(|d| d.insert_temp(state_id, still_open));
    picked
}

fn dd_item(ui: &mut Ui, text: &str, on: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width().max(80.0), 21.0),
        Sense::click(),
    );
    if on {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(3),
            Color32::from_rgb(0x24, 0x1c, 0x11),
        );
    } else if resp.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(3),
            Color32::from_rgb(0x1d, 0x17, 0x0f),
        );
    }
    ui.painter().text(
        egui::pos2(rect.left() + 9.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        FontId::proportional(11.0),
        if on { theme::GOLD2 } else { theme::DIM },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// 把文字截断到 `max_w` 以内并补省略号。
fn clip_text(ui: &Ui, text: &str, max_w: f32, size: f32) -> String {
    let font = FontId::proportional(size);
    let full = ui.fonts(|f| f.layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE));
    if full.size().x <= max_w {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    for n in (1..chars.len()).rev() {
        let cand: String = chars[..n].iter().collect::<String>() + "…";
        let g = ui.fonts(|f| f.layout_no_wrap(cand.clone(), font.clone(), Color32::WHITE));
        if g.size().x <= max_w {
            return cand;
        }
    }
    "…".to_string()
}

// ---------------- 传奇宝石专用组件 ----------------

/// 把浮点值按「小数点后几位」格式化，去掉无意义的尾零。
pub fn fmt_val(v: f64, decimals: usize) -> String {
    if (v - v.round()).abs() < 1e-9 {
        return format!("{}", v.round() as i64);
    }
    let s = format!("{:.*}", decimals, v);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    s
}

/// 成长数值里小数位的合理位数：整数值 0 位，否则 2 位（1.10 这种两位小数是游戏原文格式）。
pub fn decimals_of(v: f64) -> usize {
    if (v - v.round()).abs() < 1e-9 {
        0
    } else {
        2
    }
}

/// 一条「名称 …… 值」的左右对齐行（详情页词条用）。
pub fn kv_row(ui: &mut Ui, k: &str, v: &str, v_color: Color32, primary: bool) {
    let h = 21.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    if primary {
        ui.painter()
            .rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(0x19, 0x13, 0x07));
    }
    ui.painter().hline(
        rect.x_range(),
        rect.bottom(),
        Stroke::new(1.0, Color32::from_rgb(0x1b, 0x16, 0x10)),
    );
    ui.painter().text(
        egui::pos2(rect.left() + 9.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        k,
        FontId::proportional(11.0),
        Color32::from_rgb(0x98, 0x8b, 0x73),
    );
    ui.painter().text(
        egui::pos2(rect.right() - 9.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        v,
        FontId::proportional(11.0),
        v_color,
    );
}

/// 「魔法属性等级」表格：等级 1~10，标出当前成长值，10 级行高亮。
pub fn gem_level_table(
    ui: &mut Ui,
    label: &str,
    values: &[f64],
    values2: &[f64],
    highlight_from: Option<i32>,
) {
    let n = values.len().max(values2.len());
    if n == 0 {
        return;
    }
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
        .corner_radius(CornerRadius::same(5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // 表头：词条名
            let h = 18.0;
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
            ui.painter().text(
                egui::pos2(rect.left() + 9.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                clip_text(ui, label, rect.width() - 18.0, 10.0),
                FontId::proportional(10.0),
                Color32::from_rgb(0x6b, 0x61, 0x50),
            );
            ui.painter().hline(
                rect.x_range(),
                rect.bottom(),
                Stroke::new(1.0, Color32::from_rgb(0x1b, 0x16, 0x10)),
            );

    for i in 0..n {
        let lv = (i + 1) as i32;
        let is_last = i + 1 == n;
        let v1 = values.get(i).copied().unwrap_or(f64::NAN);
                let v2 = values2.get(i).copied();
                let vtext = if v1.is_nan() {
                    "—".to_string()
                } else {
                    fmt_val(v1, decimals_of(v1))
                        + &v2.map(|x| format!(" / {}", fmt_val(x, decimals_of(x)))).unwrap_or_default()
                };
                let hi = highlight_from.map(|h| lv == h).unwrap_or(false);
                let h = 18.0;
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
                if is_last {
                    ui.painter().rect_filled(
                        rect,
                        CornerRadius::ZERO,
                        Color32::from_rgb(0x1d, 0x16, 0x0b),
                    );
                }
                ui.painter().text(
                    egui::pos2(rect.left() + 9.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    format!("{lv} 级"),
                    FontId::proportional(10.0),
                    if is_last {
                        theme::GOLD
                    } else {
                        Color32::from_rgb(0x7a, 0x70, 0x60)
                    },
                );
                ui.painter().text(
                    egui::pos2(rect.right() - 9.0, rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    vtext,
                    FontId::proportional(10.5),
                    if hi || is_last {
                        theme::GOLD2
                    } else {
                        theme::VALUE
                    },
                );
            }
        });
}

/// 独立页上的一张「逐级消耗」表：等级 / 本级本体 / 本级能量 / 累计。
pub fn upgrade_table(ui: &mut Ui, levels: &[crate::data::UpgradeLevel], accent: Color32) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
        .corner_radius(CornerRadius::same(5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let row_h = 19.0;
            // 表头
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
            let cols = ["等级", "本级本体", "本级能量", "累计本体", "累计能量"];
            let xs = col_xs(rect, &[0.14, 0.19, 0.19, 0.24, 0.24]);
            for (i, t) in cols.iter().enumerate() {
                let align = if i == 0 {
                    egui::Align2::LEFT_CENTER
                } else {
                    egui::Align2::RIGHT_CENTER
                };
                ui.painter().text(
                    egui::pos2(xs[i], rect.center().y),
                    align,
                    *t,
                    FontId::proportional(9.5),
                    Color32::from_rgb(0x5f, 0x56, 0x47),
                );
            }
            ui.painter().hline(
                rect.x_range(),
                rect.bottom(),
                Stroke::new(1.0, Color32::from_rgb(0x2b, 0x23, 0x18)),
            );

            for lv in levels {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::hover());
                if lv.level % 2 == 0 {
                    ui.painter().rect_filled(
                        rect,
                        CornerRadius::ZERO,
                        Color32::from_rgb(0x15, 0x11, 0x0b),
                    );
                }
                let xs = col_xs(rect, &[0.14, 0.19, 0.19, 0.24, 0.24]);
                ui.painter().text(
                    egui::pos2(xs[0], rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    format!("{} → {}", lv.level - 1, lv.level),
                    FontId::proportional(10.0),
                    if lv.level == 10 { accent } else { theme::DIM },
                );
                let vals = [
                    if lv.copies > 0 {
                        format!("{} 颗", lv.copies)
                    } else {
                        "—".into()
                    },
                    if lv.energy > 0 {
                        lv.energy.to_string()
                    } else {
                        "—".into()
                    },
                    lv.cum_copies.to_string(),
                    lv.cum_energy.to_string(),
                ];
                for (i, v) in vals.iter().enumerate() {
                    ui.painter().text(
                        egui::pos2(xs[i + 1], rect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        v,
                        FontId::proportional(10.5),
                        theme::VALUE,
                    );
                }
            }
        });
}

/// 均分列并返回每列的锚点 x（首列靠左边缘，其余靠各自右边缘）。
fn col_xs(rect: Rect, ws: &[f32]) -> Vec<f32> {
    let pad = 9.0;
    let total: f32 = ws.iter().sum();
    let inner = rect.width() - pad * 2.0;
    let mut x = rect.left() + pad;
    let mut out = vec![x];
    for w in ws {
        x += inner * (*w / total);
        out.push(x);
    }
    out
}

/// 套装八件的缩略网格：一行展示该套装的 8 个部位，带部位名。
///
/// 返回被点中的条目 id（点击任一件可跳转到它的详情）。
/// 「套装搭配」页的一个部位格子：图标 + 部位名 + 装备名。
///
/// 与八件预览的区别：这里格子更宽、显示装备全名，且不处理点击跳转
/// （搭配页没有"列表项"这个概念）。
pub fn loadout_piece(
    ui: &mut Ui,
    e: &Entry,
    tex: Option<&eframe::egui::TextureHandle>,
    width: f32,
) {
    let slot = crate::data::slot_of(&e.subtitle);
    let h = 58.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let p = ui.painter();

    // 图标底：套装绿渐变（与图鉴里的套装色一致）
    let icon_rect = Rect::from_min_size(rect.left_top(), Vec2::splat(h));
    let (hi, lo) = theme::icon_gradient("set");
    let mut mesh = egui::epaint::Mesh::default();
    mesh.colored_vertex(icon_rect.left_top(), hi);
    mesh.colored_vertex(icon_rect.right_top(), hi);
    mesh.colored_vertex(icon_rect.left_bottom(), lo);
    mesh.colored_vertex(icon_rect.right_bottom(), lo);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    p.add(egui::epaint::Shape::mesh(mesh));
    p.rect_stroke(icon_rect,
        CornerRadius::same(4),
        Stroke::new(1.0, Color32::from_rgb(0x2a, 0x40, 0x2e)), egui::StrokeKind::Inside,);
    match tex {
        Some(t) => {
            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            p.image(t.id(), icon_rect.shrink(2.0), uv, Color32::WHITE);
        }
        None => {
            p.text(
                icon_rect.center(),
                egui::Align2::CENTER_CENTER,
                slot,
                FontId::proportional(11.0),
                Color32::from_rgb(0x9a, 0xd6, 0xb0),
            );
        }
    }

    // 右侧文字：部位（小、暗）+ 装备名（正文色）
    let text_x = icon_rect.right() + 5.0;
    let avail = rect.right() - text_x;
    if avail > 24.0 {
        p.text(
            egui::pos2(text_x, rect.top() + 12.0),
            egui::Align2::LEFT_CENTER,
            slot,
            FontId::proportional(9.0),
            Color32::from_rgb(0x5b, 0x7a, 0x64),
        );
        // 装备名可能较长，按可用宽度截断（中文字宽≈字号）
        let max_chars = ((avail / 10.0).floor() as usize).max(2);
        let mut name: String = e.name.chars().take(max_chars).collect();
        if e.name.chars().count() > max_chars {
            name.push('…');
        }
        p.text(
            egui::pos2(text_x, rect.top() + 28.0),
            egui::Align2::LEFT_CENTER,
            name,
            FontId::proportional(10.0),
            Color32::from_rgb(0xc8, 0xbe, 0xa8),
        );
    }
}

/// 「套装搭配」页的一档效果：按"已凑件数"决定是否生效，并用不同配色区分。
pub fn loadout_bonus(ui: &mut Ui, b: &crate::data::SetBonus, worn: i32) {
    let active = worn >= b.pieces;
    let (text_color, fill, stroke, badge_bg, badge_fg) = if active {
        (
            Color32::from_rgb(0xc6, 0xe8, 0xd3),
            Color32::from_rgb(0x11, 0x1f, 0x16),
            Color32::from_rgb(0x2d, 0x55, 0x3a),
            Color32::from_rgb(0x1d, 0x3a, 0x26),
            Color32::from_rgb(0x8f, 0xdc, 0xa4),
        )
    } else {
        (
            Color32::from_rgb(0x6b, 0x63, 0x54),
            Color32::from_rgb(0x12, 0x10, 0x0b),
            Color32::from_rgb(0x24, 0x1d, 0x15),
            Color32::from_rgb(0x1b, 0x17, 0x11),
            Color32::from_rgb(0x5f, 0x56, 0x47),
        )
    };

    egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                // 件数徽标
                let label = format!("{}件套", b.pieces);
                let w = 46.0;
                let (r, _) = ui.allocate_exact_size(Vec2::new(w, 17.0), Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(3), badge_bg);
                ui.painter().text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    &label,
                    FontId::proportional(9.5),
                    badge_fg,
                );
                ui.add_space(8.0);
                if active {
                    ui.label(
                        RichText::new("已生效")
                            .size(9.5)
                            .color(Color32::from_rgb(0x8f, 0xdc, 0xa4)),
                    );
                } else {
                    ui.label(
                        RichText::new(format!("还差 {} 件", b.pieces - worn))
                            .size(9.5)
                            .color(Color32::from_rgb(0x5f, 0x56, 0x47)),
                    );
                }
            });
            ui.add_space(3.0);
            ui.label(RichText::new(&b.text).size(11.5).color(text_color));
        });
}

pub fn set_eight_pieces(
    ui: &mut Ui,
    entries: &[Entry],
    cell: &mut std::collections::HashMap<i64, Option<eframe::egui::TextureHandle>>,
) -> Option<i64> {
    let mut clicked = None;
    let mut by_slot: Vec<(&str, Vec<&Entry>)> = Vec::new();
    for s in crate::data::SLOT_ORDER {
        let v: Vec<&Entry> = entries
            .iter()
            .filter(|e| crate::data::slot_of(&e.subtitle) == s)
            .collect();
        if !v.is_empty() {
            by_slot.push((s, v));
        }
    }

    ui.horizontal_wrapped(|ui| {
        for (slot, list) in by_slot {
            for e in list {
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(54.0, 68.0), Sense::click());
                let p = ui.painter();
                let icon_rect = Rect::from_min_size(
                    egui::pos2(rect.left() + 3.0, rect.top()),
                    Vec2::new(48.0, 48.0),
                );
                let (hi, lo) = theme::icon_gradient("set");
                let mut mesh = egui::epaint::Mesh::default();
                mesh.colored_vertex(icon_rect.left_top(), hi);
                mesh.colored_vertex(icon_rect.right_top(), hi);
                mesh.colored_vertex(icon_rect.left_bottom(), lo);
                mesh.colored_vertex(icon_rect.right_bottom(), lo);
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(1, 3, 2);
                p.add(egui::epaint::Shape::mesh(mesh));
                if let Some(Some(tex)) = cell.get(&e.id) {
                    let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                    p.image(tex.id(), icon_rect.shrink(1.0), uv, Color32::WHITE);
                } else {
                    p.text(
                        icon_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        &e.glyph,
                        FontId::proportional(16.0),
                        Color32::from_rgba_unmultiplied(0, 0, 0, 158),
                    );
                }
                p.rect_stroke(icon_rect,
                    CornerRadius::same(4),
                    Stroke::new(
                        if resp.hovered() { 1.0 } else { 1.0 },
                        if resp.hovered() {
                            theme::GOLD
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 26)
                        },
                    ), egui::StrokeKind::Inside,);
                p.text(
                    egui::pos2(rect.center().x, icon_rect.bottom() + 9.0),
                    egui::Align2::CENTER_CENTER,
                    slot,
                    FontId::proportional(9.0),
                    Color32::from_rgb(0x6b, 0x61, 0x50),
                );
                if resp.clicked() {
                    clicked = Some(e.id);
                }
            }
        }
    });
    clicked
}
