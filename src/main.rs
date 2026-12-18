//! 暗黑不朽图鉴 —— Rust + egui 原生 GUI。
//!
//! 设计目标：单个 exe 复制即用、离线运行、不依赖任何运行库。
//!
//! 渲染栈说明：用 wgpu 的 DX12 后端。没有独显或显卡驱动异常时，
//! Windows 自带的 WARP 软件光栅化（d3d10warp.dll）可以顶上，
//! 因此允许 `force_fallback_adapter`，让程序在纯软件环境里也能跑。

#![cfg_attr(all(not(debug_assertions), not(feature = "console")), windows_subsystem = "windows")]

mod data;
mod update;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    // 自检/截图用启动参数，免去模拟点击（普通用户不会传）：
    //   --set=<套装名> --slot=<部位>          绿装页
    //   --class=<职业中文名> --lslot=<部位中文名>  传奇页
    //   --cat=<分类代码>                       直接进某分类
    //   --gem=upgrade                          直接进「宝石升级」说明页
    let mut boot_set = None;
    let mut boot_slot = None;
    let mut boot_class = None;
    let mut boot_lslot = None;
    let mut boot_cat = None;
    let mut boot_gem_upgrade = false;
    //   --assets[=login]                       直接进「我的资产」页（login=顺带模拟登录）
    //   --update                               打开「检查更新」窗并立即检查
    //   --update-url=<url>                     临时覆盖更新清单地址
    //   --updated=1                            由更新程序重启拉起（用于提示“已更新”）
    let mut boot_assets: Option<String> = None;
    let mut boot_update = false;
    let mut boot_update_apply = false;
    let mut update_url: Option<String> = None;
    let mut boot_updated = false;
    for a in std::env::args().skip(1) {
        if let Some(v) = a.strip_prefix("--set=") {
            boot_set = Some(v.to_string());
        } else if let Some(v) = a.strip_prefix("--slot=") {
            boot_slot = Some(v.to_string());
        } else if let Some(v) = a.strip_prefix("--class=") {
            boot_class = Some(v.to_string());
        } else if let Some(v) = a.strip_prefix("--lslot=") {
            boot_lslot = Some(v.to_string());
        } else if let Some(v) = a.strip_prefix("--cat=") {
            boot_cat = Some(v.to_string());
        } else if a == "--gem=upgrade" {
            boot_gem_upgrade = true;
        } else if let Some(v) = a.strip_prefix("--assets=") {
            boot_assets = Some(v.to_string());
        } else if a == "--assets" {
            boot_assets = Some(String::new());
        } else if a == "--update" {
            boot_update = true;
        } else if a == "--update-apply=1" {
            boot_update_apply = true;
            boot_update = true;
        } else if let Some(v) = a.strip_prefix("--update-url=") {
            update_url = Some(v.to_string());
        } else if a == "--updated=1" {
            boot_updated = true;
        }
    }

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
        Box::new(move |cc| {
            let mut app = ui::CodexApp::new(cc, update_url.clone());
            app.apply_boot_filter(boot_set.clone(), boot_slot.clone());
            app.apply_boot_legend(boot_cat.clone(), boot_class.clone(), boot_lslot.clone());
            if boot_update {
                app.apply_boot_update();
            }
            if boot_update_apply {
                app.enable_update_auto_apply();
            }
            if boot_updated {
                app.notice_updated();
            }
            if boot_gem_upgrade {
                app.apply_boot_gem_upgrade();
            }
            if let Some(mode) = boot_assets.clone() {
                app.apply_boot_assets(&mode);
            }
            Ok(Box::new(app))
        }),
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
