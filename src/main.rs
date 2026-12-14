//! 暗黑不朽图鉴 —— Rust + egui 原生 GUI。
//!
//! 设计目标：单个 exe 复制即用、离线运行、不依赖任何运行库。
//!
//! 渲染栈说明：用 wgpu 的 DX12 后端。没有独显或显卡驱动异常时，
//! Windows 自带的 WARP 软件光栅化（d3d10warp.dll）可以顶上，
//! 因此允许 `force_fallback_adapter`，让程序在纯软件环境里也能跑。

#![cfg_attr(all(not(debug_assertions), not(feature = "console")), windows_subsystem = "windows")]

mod data;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1100.0, 700.0])
            .with_title("暗黑不朽图鉴"),
        wgpu_options: wgpu_setup(),
        ..Default::default()
    };

    eframe::run_native(
        "di-codex",
        options,
        Box::new(|cc| Ok(Box::new(ui::CodexApp::new(cc)))),
    )
}

/// wgpu 配置：优先硬件适配器，找不到就用 WARP 软件渲染。
fn wgpu_setup() -> eframe::egui_wgpu::WgpuConfiguration {
    use std::sync::Arc;

    let mut cfg = eframe::egui_wgpu::WgpuConfiguration::default();

    cfg.device_descriptor = Arc::new(|adapter| {
        // 软件适配器（WARP）能力有限，跟着它的默认限制走最稳。
        let limits = adapter.limits();
        wgpu::DeviceDescriptor {
            label: Some("di-codex device"),
            required_features: wgpu::Features::empty(),
            required_limits: limits,
            memory_hints: wgpu::MemoryHints::Performance,
        }
    });

    cfg
}
