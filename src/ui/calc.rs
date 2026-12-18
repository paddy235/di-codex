//! 脱离游戏客户端的木桩 DPS 计算器 —— 基于客户端公式逆向。
//!
//! 与旧页面的区别：
//! - 技能来自**真实技能库**（`data/skills_full.json`，14,859 条）
//! - 公式来自 `formula.py` 逆向（双类增伤 A/M、护甲穿透、CD 驱动）
//! - 明确的「实测 / 推导 / 假设」三色标注
//! - 用死灵法师实测数据做闭环标定

use crate::sim::formula::{self, Knobs, Outcome, Panel, Scenario, SkillHit, SkillRow, Src};
use crate::sim::skills::SkillDb;
use crate::ui::{theme, widgets};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, RichText, ScrollArea, Stroke, Vec2,
};

pub struct CalcPage {
    pub panel: Panel,
    pub knobs: Knobs,
    pub scenario: Scenario,
    pub dummy_hp: f64,
    pub armor_k: f64,
    pub db: SkillDb,
    /// 当前选中职业的技能 id 区间
    pub id_lo: i64,
    pub id_hi: i64,
    /// 已启用的技能 id
    pub enabled: Vec<i64>,
    pub skills: Vec<SkillHit>,
    pub search: String,
    pub show_all: bool,
}

impl Default for CalcPage {
    fn default() -> Self {
        let db = SkillDb::load_embedded();
        // 默认选死灵法师段
        let (lo, hi) = (6001i64, 6025i64);
        let skills: Vec<SkillHit> = db
            .dedup_by_skill()
            .into_iter()
            .filter(|s| s.skill_id >= lo && s.skill_id <= hi)
            .collect();
        let enabled: Vec<i64> = skills.iter().map(|s| s.skill_id).collect();
        Self {
            panel: Panel::default(),
            knobs: Knobs::default(),
            scenario: Scenario::Pve,
            dummy_hp: 17_998_200.0,
            armor_k: 4000.0,
            db,
            id_lo: lo,
            id_hi: hi,
            enabled,
            skills,
            search: String::new(),
            show_all: false,
        }
    }
}

impl CalcPage {
    fn outcome(&self) -> Outcome {
        let picks: Vec<SkillHit> = self
            .skills
            .iter()
            .filter(|s| self.enabled.contains(&s.skill_id))
            .cloned()
            .collect();
        formula::simulate(
            &self.panel,
            &self.knobs,
            self.scenario,
            self.dummy_hp,
            &picks,
            self.armor_k,
        )
    }

    fn reload_skills(&mut self) {
        let mut v: Vec<SkillHit> = if self.show_all {
            self.db.dedup_by_skill()
        } else {
            self.db
                .dedup_by_skill()
                .into_iter()
                .filter(|s| s.skill_id >= self.id_lo && s.skill_id <= self.id_hi)
                .collect()
        };
        if !self.search.trim().is_empty() {
            let q = self.search.to_lowercase();
            v.retain(|s| s.name.to_lowercase().contains(&q));
        }
        self.skills = v;
        self.enabled = self.skills.iter().map(|s| s.skill_id).collect();
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let o = self.outcome();
        self.topbar(ui, &o);
        ui.add_space(8.0);
        ui.horizontal_top(|ui| {
            let left = (ui.available_width() * 0.42).clamp(330.0, 540.0);
            ui.allocate_ui_with_layout(
                Vec2::new(left, ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| {
                    ScrollArea::vertical()
                        .id_source("calc_left")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.result_panel(ui, &o);
                            ui.add_space(8.0);
                            self.scenario_panel(ui, &o);
                        });
                },
            );
            ui.add_space(10.0);
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| {
                    ScrollArea::vertical()
                        .id_source("calc_right")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.panel_card(ui);
                            ui.add_space(8.0);
                            self.knob_card(ui);
                            ui.add_space(8.0);
                            self.skill_card(ui, &o);
                        });
                },
            );
        });
    }

    // ---------------- 顶栏 ----------------
    fn topbar(&mut self, ui: &mut egui::Ui, o: &Outcome) {
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("木桩 DPS 计算器")
                        .size(14.0)
                        .strong()
                        .color(theme::GOLD2),
                );
                ui.add_space(7.0);
                ui.label(
                    RichText::new("脱离客户端 · 公式来自 formula.py 逆向")
                        .size(9.5)
                        .color(theme::DIM2),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("DPM {}", fmt_num(o.dpm)))
                            .size(12.0)
                            .strong()
                            .color(theme::GOLD),
                    );
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(format!("DPS {}", fmt_num(o.dps_total)))
                            .size(11.0)
                            .color(theme::TEXT),
                    );
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (s, label) in [
                    (Scenario::Pve, "PvE · 打木桩"),
                    (Scenario::Pvp, "PvP · 打玩家"),
                ] {
                    let on = self.scenario == s;
                    if ui
                        .add_sized(
                            [118.0, 23.0],
                            egui::Button::new(
                                RichText::new(label)
                                    .size(10.5)
                                    .color(if on { theme::GOLD2 } else { theme::DIM }),
                            )
                            .fill(if on {
                                Color32::from_rgb(0x2a, 0x20, 0x12)
                            } else {
                                Color32::from_rgb(0x18, 0x15, 0x12)
                            })
                            .stroke(Stroke::new(1.0, theme::LINE2)),
                        )
                        .clicked()
                    {
                        self.scenario = s;
                    }
                }
                ui.add_space(14.0);
                ui.label(
                    RichText::new(self.db.summary())
                        .size(9.5)
                        .color(theme::DIM2),
                );
            });
        });
    }

    // ---------------- 结果 ----------------
    fn result_panel(&mut self, ui: &mut egui::Ui, o: &Outcome) {
        card(ui, |ui| {
            widgets::sect_title(ui, "计算结果", Some(self.scenario.short()));
            ui.horizontal(|ui| {
                big_metric(ui, "DPM", &fmt_num(o.dpm), theme::GOLD);
                big_metric(ui, "DPS", &fmt_num(o.dps_total), theme::TEXT);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                metric(ui, "单次基准", &fmt_num(o.per_hit_base), theme::DIM);
                metric(ui, "暴击期望", &format!("{:.3}×", o.crit_mult), theme::CYAN);
                metric(ui, "增伤", &format!("{:.3}×", o.hurt_mult), theme::ORANGE);
            });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                metric(ui, "ΣA 类", &format!("{:+.1}%", o.sum_a * 100.0), theme::GREEN);
                metric(ui, "ΠM 类", &format!("{:.3}×", o.prod_m), theme::PURPLE);
                metric(
                    ui,
                    "护甲减伤",
                    &format!("{:.1}%", o.armor_mitigation * 100.0),
                    theme::RED,
                );
            });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                metric(
                    ui,
                    "木桩 HP",
                    &fmt_num(o.dummy_hp),
                    theme::DIM,
                );
                metric(
                    ui,
                    "击杀耗时",
                    &if o.time_to_kill.is_finite() {
                        fmt_time(o.time_to_kill)
                    } else {
                        "—".into()
                    },
                    theme::GOLD2,
                );
            });

            // 成就档位
            if self.scenario == Scenario::Pve {
                ui.add_space(6.0);
                if let Some((name, desc, _, pts)) = achievement(o.dps_total) {
                    ui.label(
                        RichText::new(format!("★ {name}  {desc}  +{pts} 分"))
                            .size(10.5)
                            .color(theme::GOLD),
                    );
                } else {
                    ui.label(
                        RichText::new("未达最低档（10 万）")
                            .size(10.0)
                            .color(theme::DIM2),
                    );
                }
            }

            if !o.rows.is_empty() {
                ui.add_space(8.0);
                widgets::sect_title(ui, "伤害构成", Some(&format!("{} 个技能", o.rows.len())));
                let colors = [
                    theme::RED,
                    theme::ORANGE,
                    theme::GOLD,
                    theme::CYAN,
                    theme::PURPLE,
                    theme::GREEN,
                ];
                for (i, r) in o.rows.iter().take(10).enumerate() {
                    row_bar(ui, r, colors[i % colors.len()]);
                }
            }
        });
    }

    // ---------------- 场景 ----------------
    fn scenario_panel(&mut self, ui: &mut egui::Ui, o: &Outcome) {
        card(ui, |ui| {
            widgets::sect_title(ui, "场景口径", Some(self.scenario.short()));
            ui.label(
                RichText::new(self.scenario.note())
                    .size(10.0)
                    .color(theme::DIM),
            );
            ui.add_space(5.0);
            egui::Grid::new("sc_grid")
                .num_columns(3)
                .spacing([12.0, 4.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("").size(9.0));
                    ui.label(RichText::new("当前值").size(9.0).color(theme::DIM2));
                    ui.label(RichText::new("来源").size(9.0).color(theme::DIM2));
                    ui.end_row();

                    ui.label(RichText::new("暴击率").size(10.0).color(theme::DIM));
                    ui.label(
                        RichText::new(format!("{:.1}%", o.crit_rate * 100.0))
                            .size(10.0)
                            .color(theme::TEXT),
                    );
                    ui.label(RichText::new("实测").size(9.0).color(theme::GREEN));
                    ui.end_row();

                    ui.label(RichText::new("暴击伤害").size(10.0).color(theme::DIM));
                    ui.label(
                        RichText::new(format!("{:.1}%", o.crit_hurt * 100.0))
                            .size(10.0)
                            .color(theme::TEXT),
                    );
                    ui.label(RichText::new("实测").size(9.0).color(theme::GREEN));
                    ui.end_row();

                    ui.label(RichText::new("护甲 K").size(10.0).color(theme::DIM));
                    ui.label(
                        RichText::new(format!("{:.0}", self.armor_k))
                            .size(10.0)
                            .color(theme::TEXT),
                    );
                    ui.label(RichText::new("假设").size(9.0).color(theme::ORANGE));
                    ui.end_row();
                });
            ui.add_space(4.0);
            ui.label(
                RichText::new("木桩实测标定：DPS 8,790,915 / DPM 527,454,885")
                    .size(9.5)
                    .color(theme::DIM2),
            );
        });
    }

    // ---------------- 面板 ----------------
    fn panel_card(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            widgets::sect_title(ui, "角色面板", Some("实测值"));
            egui::Grid::new("pn").num_columns(3).spacing([10.0, 4.0]).show(
                ui,
                |ui| {
                    ui.label(RichText::new("面板伤害").size(10.0).color(theme::DIM));
                    ui.add(
                        egui::DragValue::new(&mut self.panel.damage)
                            .speed(10.0)
                            .range(0.0..=100_000_000.0),
                    );
                    ui.label(RichText::new("damage").size(9.0).color(theme::GREEN));
                    ui.end_row();

                    ui.label(RichText::new("A 类增伤").size(10.0).color(theme::DIM));
                    pct(ui, &mut self.panel.hurt_increase_a);
                    ui.label(RichText::new("hurtIncreaseA").size(9.0).color(theme::GREEN));
                    ui.end_row();

                    ui.label(RichText::new("M 类增伤").size(10.0).color(theme::DIM));
                    pct(ui, &mut self.panel.hurt_increase_m);
                    ui.label(RichText::new("hurtIncreaseM").size(9.0).color(theme::GREEN));
                    ui.end_row();

                    ui.label(RichText::new("套装 M").size(10.0).color(theme::DIM));
                    pct(ui, &mut self.panel.damage_suit_m);
                    ui.label(RichText::new("damageSuitIncreaseM").size(9.0).color(theme::GREEN));
                    ui.end_row();

                    ui.label(RichText::new("目标护甲").size(10.0).color(theme::DIM));
                    ui.add(egui::DragValue::new(&mut self.panel.armor).speed(10.0));
                    ui.label(RichText::new("armor").size(9.0).color(theme::DIM2));
                    ui.end_row();

                    ui.label(RichText::new("破甲").size(10.0).color(theme::DIM));
                    ui.add(egui::DragValue::new(&mut self.panel.rend_armor).speed(10.0));
                    ui.label(RichText::new("rendArmor").size(9.0).color(theme::DIM2));
                    ui.end_row();

                    ui.label(RichText::new("攻速").size(10.0).color(theme::DIM));
                    ui.add(
                        egui::DragValue::new(&mut self.panel.attack_speed)
                            .speed(0.01)
                            .range(0.1..=5.0),
                    );
                    ui.label(RichText::new("currentAttackSpeedRate").size(9.0).color(theme::GREEN));
                    ui.end_row();
                },
            );
        });
    }

    // ---------------- 可调 ----------------
    fn knob_card(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            widgets::sect_title(ui, "可调参数", Some("假设 / 推导"));
            egui::Grid::new("kb").num_columns(4).spacing([8.0, 4.0]).show(
                ui,
                |ui| {
                    ui.label(RichText::new("护甲常数 K").size(10.0).color(theme::DIM));
                    ui.add(
                        egui::DragValue::new(&mut self.armor_k)
                            .speed(50.0)
                            .range(100.0..=100_000.0),
                    );
                    ui.label(RichText::new("假设").size(9.0).color(theme::ORANGE));
                    ui.label(RichText::new("skillCalcArmor").size(9.0).color(theme::DIM2));
                    ui.end_row();

                    ui.label(RichText::new("木桩 HP").size(10.0).color(theme::DIM));
                    ui.add(
                        egui::DragValue::new(&mut self.dummy_hp)
                            .speed(10_000.0)
                            .range(1.0..=1e12),
                    );
                    ui.label(RichText::new("实测").size(9.0).color(theme::GREEN));
                    ui.label(RichText::new("maxHp").size(9.0).color(theme::DIM2));
                    ui.end_row();

                    ui.label(RichText::new("技能覆盖率").size(10.0).color(theme::DIM));
                    pct(ui, &mut self.knobs.uptime);
                    ui.label(RichText::new("推导").size(9.0).color(theme::CYAN));
                    ui.label(RichText::new("uptime").size(9.0).color(theme::DIM2));
                    ui.end_row();

                    ui.label(RichText::new("PvP 韧性").size(10.0).color(theme::DIM));
                    pct(ui, &mut self.knobs.pvp_resilience);
                    ui.label(RichText::new("假设").size(9.0).color(theme::ORANGE));
                    ui.label(RichText::new("仅 PvP").size(9.0).color(theme::DIM2));
                    ui.end_row();
                },
            );
        });
    }

    // ---------------- 技能 ----------------
    fn skill_card(&mut self, ui: &mut egui::Ui, o: &Outcome) {
        card(ui, |ui| {
            widgets::sect_title(ui, "技能选择", Some(&format!("{} 个", self.skills.len())));
            ui.horizontal(|ui| {
                ui.label(RichText::new("搜索").size(9.5).color(theme::DIM));
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .desired_width(120.0)
                        .font(FontId::proportional(10.0)),
                );
                if r.lost_focus() {
                    self.reload_skills();
                }
                ui.checkbox(&mut self.show_all, "全职业");
                if ui.small_button("重载").clicked() {
                    self.reload_skills();
                }
                if ui.small_button("全选").clicked() {
                    self.enabled = self.skills.iter().map(|s| s.skill_id).collect();
                }
                if ui.small_button("清空").clicked() {
                    self.enabled.clear();
                }
            });
            ui.add_space(4.0);
            ScrollArea::vertical()
                .id_source("sk_list")
                .max_height(230.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Grid::new("sk_g")
                        .num_columns(6)
                        .spacing([6.0, 3.0])
                        .show(ui, |ui| {
                            for h in ["", "技能", "系数", "CD", "DPS", "占比"] {
                                ui.label(RichText::new(h).size(9.0).color(theme::DIM2));
                            }
                            ui.end_row();

                            for s in self.skills.iter() {
                                let mut on = self.enabled.contains(&s.skill_id);
                                if ui.checkbox(&mut on, "").changed() {
                                    if on {
                                        self.enabled.push(s.skill_id);
                                    } else {
                                        self.enabled.retain(|x| *x != s.skill_id);
                                    }
                                }
                                let row = o.rows.iter().find(|r| r.skill_id == s.skill_id);
                                let dim = if on { theme::TEXT } else { theme::DIM2 };
                                ui.label(
                                    RichText::new(&s.name)
                                        .size(10.0)
                                        .color(dim),
                                );
                                let src = s.coef_src();
                                ui.label(
                                    RichText::new(format!("{:.4}", s.effective_coef()))
                                        .size(9.5)
                                        .color(src_color(src)),
                                );
                                ui.label(
                                    RichText::new(
                                        s.cd.map(|c| format!("{c:.1}s"))
                                            .unwrap_or_else(|| "—".into()),
                                    )
                                    .size(9.5)
                                    .color(theme::DIM),
                                );
                                ui.label(
                                    RichText::new(
                                        row.map(|r| fmt_num(r.dps))
                                            .unwrap_or_else(|| "—".into()),
                                    )
                                    .size(9.5)
                                    .color(dim),
                                );
                                ui.label(
                                    RichText::new(
                                        row.map(|r| format!("{:.1}%", r.share * 100.0))
                                            .unwrap_or_else(|| "—".into()),
                                    )
                                    .size(9.5)
                                    .color(theme::DIM),
                                );
                                ui.end_row();
                            }
                        });
                });
        });
    }
}

// ---------------- 小部件 ----------------
fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(Color32::from_rgb(0x1a, 0x16, 0x13))
        .stroke(Stroke::new(1.0, theme::LINE))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| add(ui))
        .inner
}

fn src_color(s: Src) -> Color32 {
    match s {
        Src::Measured => theme::GREEN,
        Src::Derived => theme::CYAN,
        Src::Assumed => theme::ORANGE,
    }
}

fn pct(ui: &mut egui::Ui, v: &mut f64) {
    let mut p = *v * 100.0;
    if ui
        .add(
            egui::DragValue::new(&mut p)
                .speed(0.5)
                .range(-100.0..=1000.0)
                .suffix("%"),
        )
        .changed()
    {
        *v = p / 100.0;
    }
}

fn metric(ui: &mut egui::Ui, label: &str, val: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).size(8.5).color(theme::DIM2));
        ui.label(RichText::new(val).size(11.0).strong().color(color));
    });
    ui.add_space(8.0);
}

fn big_metric(ui: &mut egui::Ui, label: &str, val: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).size(9.5).color(theme::DIM2));
        ui.label(RichText::new(val).size(17.0).strong().color(color));
    });
    ui.add_space(18.0);
}

fn row_bar(ui: &mut egui::Ui, r: &SkillRow, color: Color32) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(150.0, 16.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.label(
                    RichText::new(&r.name)
                        .size(10.0)
                        .color(theme::TEXT),
                );
            },
        );
        let w = 110.0;
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(w, 7.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(2), theme::LINE);
        let fill = rect.width() * r.share as f32;
        ui.painter().rect_filled(
            egui::Rect::from_min_size(rect.min, Vec2::new(fill, rect.height())),
            CornerRadius::same(2),
            color,
        );
        ui.add_space(5.0);
        ui.label(
            RichText::new(format!("{:.1}%", r.share * 100.0))
                .size(9.5)
                .color(theme::DIM),
        );
        ui.label(
            RichText::new(fmt_num(r.dps))
                .size(9.5)
                .color(color),
        );
    });
}

fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let a = v.abs();
    if a >= 1e8 {
        format!("{:.2}亿", v / 1e8)
    } else if a >= 1e4 {
        format!("{:.1}万", v / 1e4)
    } else {
        format!("{:.0}", v)
    }
}

fn fmt_time(s: f64) -> String {
    if s < 60.0 {
        format!("{s:.1}s")
    } else if s < 3600.0 {
        format!("{:.1}分", s / 60.0)
    } else {
        format!("{:.1}时", s / 3600.0)
    }
}

fn achievement(dps: f64) -> Option<(&'static str, &'static str, i64, i32)> {
    const TIERS: [(&str, &str, i64, i32); 5] = [
        ("盖世无双", "木桩秒伤达到 500 万", 5_000_000, 50),
        ("武艺超群", "木桩秒伤达到 300 万", 3_000_000, 40),
        ("出类拔萃", "木桩秒伤达到 100 万", 1_000_000, 30),
        ("好身手", "木桩秒伤达到 50 万", 500_000, 20),
        ("有点疼", "木桩秒伤达到 10 万", 100_000, 10),
    ];
    TIERS
        .iter()
        .find(|(_, _, need, _)| dps >= *need as f64)
        .map(|t| (t.0, t.1, t.2, t.3))
}
