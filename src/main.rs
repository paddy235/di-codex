//! 暗黑不朽图鉴 —— Rust + egui 原生 GUI，单文件可执行、离线运行、无需任何运行库。
//!
//! 支持 `--selftest` 无窗口自检：在没有桌面/GPU 的环境下验证计算逻辑。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod data;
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
