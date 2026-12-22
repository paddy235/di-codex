//! 暗黑不朽图鉴 —— Rust + egui 原生 GUI，单文件可执行、离线运行、无需任何运行库。
//!
//! 支持 `--selftest` 无窗口自检：在没有桌面/GPU 的环境下验证计算逻辑。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod data;
mod auth;
mod sim;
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
