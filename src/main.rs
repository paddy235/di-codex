//! 暗黑不朽图鉴 —— Rust + egui 原生 GUI，单文件可执行、离线运行、无需任何运行库。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod data;
mod sim;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1100.0, 700.0])
            .with_title("暗黑不朽图鉴"),
        ..Default::default()
    };

    eframe::run_native(
        "di-codex",
        options,
        Box::new(|cc| Ok(Box::new(ui::CodexApp::new(cc)))),
    )
}
