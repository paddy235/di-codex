//! 中文字体加载。
//!
//! 不内嵌字体（体积与授权都不可取）：运行时按顺序找 Windows 自带的中文字体。
//! Windows 7 以上一定存在 msyh.ttc / simsun.ttc，所以仍然满足"复制即用"。

use eframe::egui::{FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

const CANDIDATES: &[&str] = &[
    r"C:\Windows\Fonts\msyh.ttc",
    r"C:\Windows\Fonts\msyh.ttf",
    r"C:\Windows\Fonts\msyhl.ttc",
    r"C:\Windows\Fonts\simhei.ttf",
    r"C:\Windows\Fonts\simsun.ttc",
    r"C:\Windows\Fonts\Deng.ttf",
];

pub fn install(ctx: &eframe::egui::Context) {
    let mut fonts = FontDefinitions::default();

    let loaded = CANDIDATES
        .iter()
        .find_map(|p| std::fs::read(p).ok().map(|b| (*p, b)));

    if let Some((path, bytes)) = loaded {
        // .ttc 是字体集合，egui 的 ab_glyph 会取第 0 号字面，微软雅黑正常。
        fonts
            .font_data
            .insert("cjk".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "cjk".to_owned());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push("cjk".to_owned());
        eprintln!("[di-codex] 中文字体: {path}");
    } else {
        eprintln!("[di-codex] 警告: 未找到中文字体，中文将显示为方块");
    }

    ctx.set_fonts(fonts);
}
