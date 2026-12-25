//! 暗黑不朽图鉴 —— Rust + egui 原生 GUI，单文件可执行、离线运行、无需任何运行库。
//!
//! 支持无窗口自检：
//!   * `--selftest`        伤害计算器（sim 模块）自检；
//!   * `--selftest-login`  登录 / 绑定链路自检。
//!
//! 渲染栈说明：用 wgpu 的 DX12 后端。没有独显或显卡驱动异常时，
//! Windows 自带的 WARP 软件光栅化（d3d10warp.dll）可以顶上。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod data;
mod auth;
mod sim;
mod update;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    // --selftest：不开窗口，直接跑伤害计算并打印结果。
    // 用于无桌面/GPU 环境（例如 CI 或远程会话）验证公式与技能库。
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--selftest" || a == "-t") {
        return selftest();
    }
    // --selftest-login：无窗口验证登录/绑定链路（读 player.json → 校验 → 存/读/删 session）。
    if args.iter().any(|a| a == "--selftest-login") {
        return selftest_login();
    }
    // --selftest-roles：无窗口验证角色列表链路（读 roles.json → 分组 → 渲染数据构造）。
    if args.iter().any(|a| a == "--selftest-roles") {
        return selftest_roles();
    }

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
    for a in args.iter().skip(1) {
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
            let mut app = match update_url.clone() {
                Some(url) => ui::CodexApp::new_with_update_url(cc, Some(url)),
                None => ui::CodexApp::new(cc),
            };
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

    cfg.wgpu_setup = eframe::egui_wgpu::WgpuSetup::CreateNew(
        eframe::egui_wgpu::WgpuSetupCreateNew {
            device_descriptor: Arc::new(|adapter| {
                // 软件适配器（WARP）能力有限，跟着它的默认限制走最稳。
                let limits = adapter.limits();
                wgpu::DeviceDescriptor {
                    label: Some("di-codex device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: limits,
                    memory_hints: wgpu::MemoryHints::Performance,
                    trace: wgpu::Trace::Off,
                }
            }),
            ..Default::default()
        },
    );

    cfg
}

/// 无窗口自检：角色列表（k193 / R4 阶段 1）。
///
/// 验证整条链路里**不依赖游戏**的那部分：
/// 读 `data/roles.json` → 反序列化 → 按区服分组 → 构造渲染用数据。
/// 真正的注入抓取需要游戏在运行，不在自检范围内。
fn selftest_roles() -> eframe::Result<()> {
    use data::roles;

    println!("=== di-codex 角色列表自检 ===");
    let p = roles::roles_path();
    println!("  快照路径 : {}", p.display());

    if !roles::has_snapshot() {
        println!("  状态     : 没有快照文件（点「刷新角色列表」可生成）");
        println!("自检完成（空态也算通过：UI 有对应的空态分支）");
        return Ok(());
    }

    let snap = match roles::load() {
        Some(s) => s,
        None => {
            println!("  !! 文件存在但解析失败");
            return Ok(());
        }
    };

    println!("  快照时间 : {}", snap.captured_at);
    println!("  角色总数 : {}", snap.roles.len());
    println!(
        "  区服标记 : {} 个区",
        snap.avatar_num.len()
    );
    for (sid, n) in {
        let mut v: Vec<_> = snap.avatar_num.iter().collect();
        v.sort_by_key(|(k, _)| k.parse::<i64>().unwrap_or(0));
        v
    } {
        println!("    logicSid {:<8} → {} 个角色", sid, n);
    }

    println!("\n  按区服分组（UI 用）：");
    for (sid, sname, list) in snap.grouped() {
        println!(
            "    {}（{}）· {} 个",
            sname,
            sid,
            list.len()
        );
        for r in list {
            println!(
                "      {:<12} {} Lv{}  觉醒{}  id={}",
                r.name,
                r.career_name(),
                r.lv,
                r.god_lv,
                r.avatar_id
            );
        }
    }

    println!("\n自检完成。");
    Ok(())
}

/// 无窗口自检：登录/绑定链路。
fn selftest_login() -> eframe::Result<()> {
    use data::player::PlayerData;

    println!("=== di-codex 登录模块自检 ===");
    for k in [auth::LoginKind::LocalCapture, auth::LoginKind::QrCode, auth::LoginKind::Password] {
        println!(
            "  方式 {:<8} enabled={:<5} {}",
            k.label(),
            k.enabled(),
            k.hint()
        );
    }

    // 账号身份（如果已通过 login_proxy 登录）
    match auth::AccountInfo::load() {
        Some(a) if a.is_logged_in() => {
            println!("\n✓ 检测到已登录账号: {}", a.name());
            for (k, v) in a.details() {
                println!("    {:<8} {}", k, v);
            }
        }
        Some(_) => println!("\n账号文件存在，但显示未登录"),
        None => println!("\n没有 account.json（账号密码/扫码登录后可生成）"),
    }

    let Some((p, path)) = PlayerData::load() else {
        println!("✗ 没找到 player.json");
        println!("  （先跑 di-re/tools/export_player_for_codex.py）");
        return Ok(());
    };
    println!("数据文件 : {}", path.display());
    println!(
        "角色     : {} / {} / CR {}",
        p.hero.name,
        p.class_label(),
        data::player::num(&p.hero.combat_rating).unwrap_or_else(|| "-".into())
    );
    println!(
        "规模     : 属性 {} · 物品 {} · 宝石 {}",
        p.stat_total, p.item_total, p.gem_total
    );
    println!("来源     : {}", p.sources.join(" + "));

    match auth::try_bind(&p, auth::LoginKind::LocalCapture) {
        Ok(s) => {
            println!("✓ 绑定校验通过: {}", s.summary());
            println!("  指纹 {}", s.fingerprint);
            if let Err(e) = s.save() {
                println!("✗ 保存失败: {e}");
                return Ok(());
            }
            let back = auth::Session::load();
            match back {
                Some(b) if b.fingerprint == s.fingerprint => {
                    println!("✓ session 往返一致: {}", auth::session_path().display());
                    println!("  matches(data) = {}", b.matches(&p));
                }
                Some(b) => println!("✗ session 指纹不一致: {}", b.fingerprint),
                None => println!("✗ session 读不回来"),
            }
            auth::Session::clear();
            println!(
                "✓ 解绑完成: {}",
                if auth::session_path().exists() {
                    "文件仍在（异常）"
                } else {
                    "文件已删除"
                }
            );
        }
        Err(e) => println!("✗ 绑定失败: {e}"),
    }

    println!("\n自检完成。");
    Ok(())
}

/// 无窗口自检：加载技能库 → 用实测面板跑一遍 → 打印结果。
fn selftest() -> eframe::Result<()> {
    use sim::calibration::Calibration;
    use sim::formula::{self, Knobs, Panel, Scenario};
    use sim::skills::SkillDb;

    println!("=== di-codex 伤害计算器自检 ===");

    let db = SkillDb::load_embedded();
    println!("技能库: {}", db.summary());

    let all = db.dedup_by_skill();
    println!("去重后: {} 个技能", all.len());

    let nec: Vec<_> = all
        .iter()
        .filter(|s| s.skill_id >= 6001 && s.skill_id <= 6025)
        .cloned()
        .collect();
    println!("死灵段(6001-6025): {} 个", nec.len());

    let panel = Panel::default();
    let knobs = Knobs::default();
    let cal = Calibration::load_embedded();
    println!("标定: {}", cal.summary());

    for scen in [Scenario::Pve, Scenario::Pvp] {
        let o = formula::simulate(&panel, &knobs, scen, 17_998_200.0, &nec, 4000.0);
        println!(
            "\n[{}] DPS {:.0}  DPM {:.0}  暴击期望 {:.3}x  增伤 {:.3}x  护甲减伤 {:.1}%",
            scen.short(),
            o.dps_total,
            o.dpm,
            o.crit_mult,
            o.hurt_mult,
            o.armor_mitigation * 100.0
        );
        println!("  击杀木桩 {:.1}s   技能数 {}", o.time_to_kill, o.rows.len());
        for r in o.rows.iter().take(8) {
            println!(
                "    {:<24} coef={:<9.4} cd={:<7} {:>12.0}  {:>5.1}%",
                r.name,
                r.coef,
                r.cd.map(|c| format!("{c:.1}")).unwrap_or_else(|| "-".into()),
                r.dps,
                r.share * 100.0
            );
        }

        // 标定后结果
        let mut cal_total = 0.0;
        let mut rows: Vec<(i64, String, f64)> = Vec::new();
        for r in &o.rows {
            let k = cal.k_of(r.skill_id);
            let d = r.dps * k;
            cal_total += d;
            rows.push((r.skill_id, r.name.clone(), d));
        }
        rows.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
        println!(
            "\n  ★ 标定后: DPS {:.0}  DPM {:.0}  (实测 8,790,915)",
            cal_total,
            cal_total * 60.0
        );
        for (id, name, d) in rows.iter().take(5) {
            let share = if cal_total > 0.0 { d / cal_total * 100.0 } else { 0.0 };
            let tag = if cal.is_summon(*id) { "召唤" } else { "本体" };
            println!("    [{tag}] {name:<22} {d:>12.0}  {share:>5.1}%");
        }
    }

    println!("\n自检完成。");
    Ok(())
}
