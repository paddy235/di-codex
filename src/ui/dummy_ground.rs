//! 木桩训练场页面 —— PvP / PvE 双场景伤害模拟。
//!
//! 布局：顶栏「场景切换 + 桩体切换」，左侧木桩可视化与结果，右侧参数与技能。
//! 全部自绘，不依赖图片资源。

use crate::sim::{self, Dummy, Knobs, Panel, Scenario, Skill, Src};
use crate::ui::{theme, widgets};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, Rect, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, Vec2,
};

pub struct DummyGround {
    pub panel: Panel,
    pub knobs: Knobs,
    pub scenario: Scenario,
    pub dummy: Dummy,
    pub skills: Vec<Skill>,
    pub running: bool,
}

impl Default for DummyGround {
    fn default() -> Self {
        Self {
            panel: Panel::default(),
            knobs: Knobs::default(),
            scenario: Scenario::Pve,
            dummy: Dummy::Normal,
            skills: vec![
                Skill::new("普攻·镰刀", 1.00, 1.0, Src::Measured),
                Skill::new("骨矛", 1.80, 1.0, Src::Assumed),
                Skill::new("尸爆", 2.40, 6.0, Src::Assumed),
                Skill::new("骨甲", 1.20, 12.0, Src::Assumed),
                Skill::new("亡者大军", 4.50, 30.0, Src::Assumed),
            ],
            running: false,
        }
    }
}

impl DummyGround {
    pub fn outcome(&self) -> sim::Outcome {
        sim::simulate(&self.panel, &self.knobs, self.scenario, self.dummy, &self.skills)
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let o = self.outcome();
        self.header(ui, &o);
        ui.add_space(9.0);
        ui.horizontal_top(|ui| {
            let left_w = (ui.available_width() * 0.44).clamp(340.0, 560.0);
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| {
                    self.stage(ui, &o);
                    ui.add_space(9.0);
                    self.results(ui, &o);
                },
            );
            ui.add_space(11.0);
            let w = ui.available_width();
            ui.allocate_ui_with_layout(
                Vec2::new(w, ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| {
                    ScrollArea::vertical()
                        .id_source("dg_right")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.scenario_panel(ui, &o);
                            ui.add_space(9.0);
                            self.panel_panel(ui);
                            ui.add_space(9.0);
                            self.knob_panel(ui);
                            ui.add_space(9.0);
                            self.skill_panel(ui, &o);
                            ui.add_space(9.0);
                            self.formula_panel(ui);
                        });
                },
            );
        });
    }

    // ---------------- 顶栏 ----------------
    fn header(&mut self, ui: &mut egui::Ui, o: &sim::Outcome) {
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("木桩训练场").size(14.0).strong().color(theme::GOLD2));
                ui.add_space(7.0);
                ui.label(
                    RichText::new("fuben 507 · space 25013 · bw_westmarch")
                        .size(9.5)
                        .color(theme::DIM2),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let label = if self.running { "■ 停止" } else { "▶ 开打" };
                    if ui
                        .add_sized(
                            [76.0, 23.0],
                            egui::Button::new(RichText::new(label).size(11.0).color(theme::GOLD2))
                                .fill(Color32::from_rgb(0x22, 0x1a, 0x10))
                                .stroke(Stroke::new(1.0, theme::LINE2)),
                        )
                        .clicked()
                    {
                        self.running = !self.running;
                    }
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!("HP {:.0}", o.dummy_hp)).size(10.0).color(theme::DIM2),
                    );
                });
            });

            ui.add_space(7.0);

            // 场景切换
            ui.horizontal(|ui| {
                ui.label(RichText::new("场景").size(10.0).color(theme::DIM2));
                ui.add_space(4.0);
                for sc in [Scenario::Pve, Scenario::Pvp] {
                    let on = self.scenario == sc;
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(124.0, 26.0), Sense::click());
                    let bg = if on {
                        Color32::from_rgb(0x2a, 0x20, 0x14)
                    } else {
                        Color32::from_rgb(0x15, 0x11, 0x0c)
                    };
                    ui.painter().rect_filled(rect, CornerRadius::same(5), bg);
                    ui.painter().rect_stroke(
                        rect,
                        CornerRadius::same(5),
                        Stroke::new(
                            if on { 1.4 } else { 1.0 },
                            if on {
                                if sc == Scenario::Pvp { theme::PURPLE } else { theme::GREEN }
                            } else {
                                theme::LINE
                            },
                        ),
                        StrokeKind::Inside,
                    );
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        sc.name(),
                        FontId::proportional(11.0),
                        if on { theme::GOLD2 } else { theme::TEXT },
                    );
                    if resp.clicked() {
                        self.scenario = sc;
                    }
                }

                ui.add_space(10.0);
                ui.label(RichText::new("桩体").size(10.0).color(theme::DIM2));
                ui.add_space(4.0);
                for d in [Dummy::Normal, Dummy::Boss] {
                    let on = self.dummy == d;
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(150.0, 26.0), Sense::click());
                    let bg = if on {
                        Color32::from_rgb(0x2a, 0x20, 0x14)
                    } else {
                        Color32::from_rgb(0x15, 0x11, 0x0c)
                    };
                    ui.painter().rect_filled(rect, CornerRadius::same(5), bg);
                    ui.painter().rect_stroke(
                        rect,
                        CornerRadius::same(5),
                        Stroke::new(if on { 1.4 } else { 1.0 }, if on { theme::GOLD } else { theme::LINE }),
                        StrokeKind::Inside,
                    );
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        d.name(),
                        FontId::proportional(10.5),
                        if on { theme::GOLD2 } else { theme::TEXT },
                    );
                    if resp.clicked() {
                        self.dummy = d;
                    }
                }
            });
        });
    }

    // ---------------- 木桩可视化 ----------------
    fn stage(&mut self, ui: &mut egui::Ui, o: &sim::Outcome) {
        card(ui, |ui| {
            let w = ui.available_width();
            let h = 236.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(0x17, 0x13, 0x0e));

            let c = rect.center();
            let s = self.dummy.scale() as f32;
            let bw = 70.0 * s;
            let bh = 146.0 * s;
            let body = Rect::from_center_size(c + Vec2::new(0.0, 12.0), Vec2::new(bw, bh));

            // 躯干
            p.rect_filled(body, CornerRadius::same(6), Color32::from_rgb(0x4a, 0x38, 0x27));
            // 横臂
            let arm_y = body.top() + bh * 0.26;
            p.rect_filled(
                Rect::from_center_size(egui::pos2(c.x, arm_y), Vec2::new(bw * 2.3, 12.0)),
                CornerRadius::same(3),
                Color32::from_rgb(0x3f, 0x2f, 0x21),
            );
            // 铁箍
            for dx in [-bw * 0.7, bw * 0.7] {
                p.rect_filled(
                    Rect::from_center_size(egui::pos2(c.x + dx, arm_y), Vec2::new(8.0, 16.0)),
                    CornerRadius::same(2),
                    Color32::from_rgb(0x2b, 0x2b, 0x2e),
                );
            }
            // 靶心
            let target_c = egui::pos2(c.x, body.top() + bh * 0.42);
            for (i, r) in [24.0_f32, 17.5, 11.0, 4.5].iter().enumerate() {
                p.circle_filled(
                    target_c,
                    *r,
                    if i % 2 == 0 {
                        Color32::from_rgb(0x8f, 0x2b, 0x28)
                    } else {
                        Color32::from_rgb(0xcb, 0xbf, 0xa2)
                    },
                );
            }
            // 底座
            p.rect_filled(
                Rect::from_center_size(
                    egui::pos2(c.x, body.bottom() + 7.0),
                    Vec2::new(bw * 1.5, 11.0),
                ),
                CornerRadius::same(2),
                Color32::from_rgb(0x3a, 0x2b, 0x1e),
            );

            // 血条
            let bar = Rect::from_min_size(
                egui::pos2(rect.left() + 12.0, rect.bottom() - 24.0),
                Vec2::new(rect.width() - 24.0, 7.0),
            );
            p.rect_filled(bar, CornerRadius::same(3), Color32::from_rgb(0x24, 0x0f, 0x0f));
            let frac = if o.dps_total > 0.0 {
                (1.0 - (o.dps_total / o.dummy_hp).min(1.0)) as f32
            } else {
                1.0
            };
            let mut fill = bar;
            fill.set_width(bar.width() * frac.max(0.0));
            p.rect_filled(fill, CornerRadius::same(3), Color32::from_rgb(0x9a, 0x2f, 0x2f));

            p.text(
                egui::pos2(rect.left() + 12.0, rect.bottom() - 38.0),
                egui::Align2::LEFT_BOTTOM,
                format!("击破 {:.1}s", o.time_to_kill),
                FontId::proportional(10.0),
                theme::DIM,
            );
            p.text(
                egui::pos2(rect.right() - 12.0, rect.bottom() - 38.0),
                egui::Align2::RIGHT_BOTTOM,
                format!("{} · {}", self.scenario.short(), if self.running { "统计中" } else { "待攻击" }),
                FontId::proportional(10.0),
                if self.running { theme::GREEN } else { theme::DIM2 },
            );
        });
    }

    // ---------------- 结果 ----------------
    fn results(&mut self, ui: &mut egui::Ui, o: &sim::Outcome) {
        card(ui, |ui| {
            ui.label(RichText::new("DAMAGE PER SECOND").size(9.0).color(theme::DIM2));
            ui.horizontal(|ui| {
                ui.label(RichText::new(fmt_num(o.dps_total)).size(25.0).strong().color(theme::GOLD2));
                ui.label(RichText::new("/s").size(11.0).color(theme::DIM));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(self.scenario.short())
                            .size(10.0)
                            .color(if self.scenario == Scenario::Pvp { theme::PURPLE } else { theme::GREEN }),
                    );
                });
            });

            if self.scenario == Scenario::Pve {
                if let Some((name, desc, _n, score)) = sim::achievement(o.dps_total) {
                    ui.label(
                        RichText::new(format!("{name} · {desc} · +{score}"))
                            .size(10.0)
                            .color(theme::GOLD),
                    );
                } else {
                    ui.label(RichText::new("未达最低档（10 万）").size(10.0).color(theme::DIM2));
                }
            } else {
                ui.label(
                    RichText::new("PvP 不计木桩成就").size(10.0).color(theme::DIM2),
                );
            }

            ui.add_space(7.0);
            ui.horizontal(|ui| {
                metric(ui, "单次命中", &fmt_num(o.per_hit), theme::TEXT);
                metric(ui, "暴击命中", &fmt_num(o.per_hit_crit), theme::ORANGE);
                metric(ui, "暴击期望", &format!("{:.3}×", o.crit_mult), theme::CYAN);
            });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                metric(ui, "暴击率", &format!("{:.1}%", o.crit_rate * 100.0), theme::GOLD);
                metric(ui, "暴击伤害", &format!("{:.1}%", o.crit_damage * 100.0), theme::ORANGE);
                metric(
                    ui,
                    "PvP 减免",
                    &format!("{:.0}%", o.pvp_mitigation * 100.0),
                    theme::PURPLE,
                );
            });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                metric(ui, "普攻 DPS", &fmt_num(o.dps_basic), theme::DIM);
                metric(ui, "技能 DPS", &fmt_num(o.dps_skills), theme::TEXT);
                metric(ui, "60 秒总伤", &fmt_num(o.dps_total * 60.0), theme::GOLD2);
            });

            if !o.rows.is_empty() {
                ui.add_space(8.0);
                widgets::sect_title(ui, "伤害构成", None);
                let colors = [theme::RED, theme::ORANGE, theme::GOLD, theme::CYAN, theme::PURPLE, theme::GREEN];
                for (i, r) in o.rows.iter().take(6).enumerate() {
                    share_row(ui, r, colors[i % colors.len()]);
                }
            }
        });
    }

    // ---------------- 场景说明 ----------------
    fn scenario_panel(&mut self, ui: &mut egui::Ui, o: &sim::Outcome) {
        card(ui, |ui| {
            widgets::sect_title(ui, "当前场景", Some(self.scenario.short()));
            ui.label(RichText::new(self.scenario.note()).size(10.0).color(theme::DIM));
            ui.add_space(5.0);

            // 两套暴击字段对照 —— 这是 PvP/PvE 的真实差异来源
            egui::Grid::new("crit_cmp").num_columns(3).spacing([12.0, 4.0]).show(ui, |ui| {
                ui.label(RichText::new("字段").size(9.0).color(theme::DIM2));
                ui.label(RichText::new("PvE").size(9.0).color(theme::GREEN));
                ui.label(RichText::new("PvP").size(9.0).color(theme::PURPLE));
                ui.end_row();

                ui.label(RichText::new("暴击率").size(10.0).color(theme::DIM));
                ui.label(RichText::new(format!("{:.1}%", self.panel.crit_rate_pve * 100.0)).size(10.0).color(theme::TEXT));
                ui.label(RichText::new(format!("{:.1}%", self.panel.crit_rate_pvp * 100.0)).size(10.0).color(theme::TEXT));
                ui.end_row();

                ui.label(RichText::new("暴击伤害").size(10.0).color(theme::DIM));
                ui.label(RichText::new(format!("{:.0}%", self.knobs.crit_damage_base * 100.0)).size(10.0).color(theme::TEXT));
                ui.label(RichText::new(format!("{:.0}%", (self.knobs.crit_damage_base + self.panel.crit_hurt_pvp) * 100.0)).size(10.0).color(theme::TEXT));
                ui.end_row();

                ui.label(RichText::new("目标减免").size(10.0).color(theme::DIM));
                ui.label(RichText::new("—").size(10.0).color(theme::DIM2));
                ui.label(RichText::new(format!("{:.0}%", self.knobs.pvp_resilience * 100.0)).size(10.0).color(theme::TEXT));
                ui.end_row();
            });

            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("生效暴击期望 {:.3}×", o.crit_mult))
                    .size(10.0)
                    .color(theme::GOLD2),
            );
        });
    }

    // ---------------- 面板实测值 ----------------
    fn panel_panel(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            widgets::sect_title(ui, "角色面板", Some("hero.db 实测"));
            readout(ui, "面板伤害", &format!("{:.2}", self.panel.damage), Src::Measured, "hero_stat.damage");
            readout(ui, "PvE 暴击率", &format!("{:.1}%", self.panel.crit_rate_pve * 100.0), Src::Measured, "hero_stat.criRateA");
            readout(ui, "PvP 暴击率", &format!("{:.1}%", self.panel.crit_rate_pvp * 100.0), Src::Measured, "hero_stat.pvpCriRateA");
            readout(ui, "PvP 暴伤加成", &format!("{:.1}%", self.panel.crit_hurt_pvp * 100.0), Src::Measured, "hero_stat.pvpCriHurtAdditionRate");
            readout(ui, "增伤", &format!("{:.1}%", self.panel.hurt_increase * 100.0), Src::Measured, "hero_stat.hurtIncreaseA");
            readout(ui, "护甲", &format!("{:.1}", self.panel.armor), Src::Measured, "hero_stat.armor");
            readout(ui, "护甲穿透", &format!("{:.1}", self.panel.rend_armor), Src::Measured, "hero_stat.rendArmor");
        });
    }

    // ---------------- 可调参数 ----------------
    fn knob_panel(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            widgets::sect_title(ui, "可调参数", Some("游戏未公开 → 可调"));
            knob(ui, "基础暴击伤害", &mut self.knobs.crit_damage_base, 0.0, 5.0, 0.05, Src::Assumed, "PvP 在此之上叠加 pvpCriHurtAdditionRate");
            knob(ui, "攻击速度", &mut self.knobs.attack_speed, 0.2, 3.0, 0.05, Src::Assumed, "面板攻速倍率");
            knob(ui, "普攻系数", &mut self.knobs.basic_coef, 0.1, 5.0, 0.05, Src::Assumed, "普攻伤害系数");
            knob(ui, "普攻频率", &mut self.knobs.basic_per_sec, 0.2, 5.0, 0.1, Src::Assumed, "每秒普攻次数");
            knob(ui, "技能覆盖率", &mut self.knobs.skill_uptime, 0.1, 1.0, 0.01, Src::Derived, "技能实际可施放时间占比");
            knob(ui, "PvP 韧性减免", &mut self.knobs.pvp_resilience, 0.0, 0.9, 0.01, Src::Assumed, "仅 PvP 生效：对方玩家的减伤");
        });
    }

    // ---------------- 技能表 ----------------
    fn skill_panel(&mut self, ui: &mut egui::Ui, o: &sim::Outcome) {
        card(ui, |ui| {
            widgets::sect_title(ui, "技能与系数", Some("可勾选 / 可改"));
            egui::Grid::new("sk").num_columns(5).spacing([8.0, 5.0]).show(ui, |ui| {
                for h in ["启用", "技能", "系数", "冷却", "来源"] {
                    ui.label(RichText::new(h).size(9.0).color(theme::DIM2));
                }
                ui.end_row();
                for s in self.skills.iter_mut() {
                    ui.checkbox(&mut s.enabled, "");
                    ui.label(RichText::new(&s.name).size(10.5).color(theme::TEXT));
                    ui.add_sized([52.0, 19.0], egui::DragValue::new(&mut s.coef).speed(0.05).range(0.0..=20.0).fixed_decimals(2));
                    let mut cd = s.cooldown;
                    if ui.add_sized([52.0, 19.0], egui::DragValue::new(&mut cd).speed(0.1).range(0.0..=120.0).fixed_decimals(1)).changed() {
                        s.cooldown = cd.max(0.1);
                        s.cast_per_sec = 1.0 / s.cooldown;
                    }
                    src_tag(ui, s.src);
                    ui.end_row();
                }
            });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if ui.add_sized([82.0, 21.0], egui::Button::new(RichText::new("+ 添加技能").size(10.0))
                    .fill(Color32::from_rgb(0x1a, 0x15, 0x0e))
                    .stroke(Stroke::new(1.0, theme::LINE))).clicked() {
                    let n = self.skills.len() + 1;
                    self.skills.push(Skill::new(&format!("技能 {n}"), 1.0, 4.0, Src::Assumed));
                }
                ui.add_space(6.0);
                ui.label(RichText::new(format!("技能 DPS {}", fmt_num(o.dps_skills))).size(9.5).color(theme::DIM2));
            });
        });
    }

    // ---------------- 公式 ----------------
    fn formula_panel(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            widgets::sect_title(ui, "计算口径", None);
            for (k, v) in [
                ("单次命中", "damage × 系数 × (1+增伤) × 暴击期望 × (1−PvP减免)"),
                ("暴击期望", "1 + 暴击率 × 暴击伤害"),
                ("PvE 暴击", "criRateA(4.0%) / 暴伤 = 基础暴伤"),
                ("PvP 暴击", "pvpCriRateA(30.0%) / 暴伤 = 基础 + 48.5%"),
                ("技能 DPS", "单次命中 × (1/冷却) × 攻速 × 覆盖率"),
                ("秒伤", "普攻 DPS + Σ技能 DPS"),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{k:<10}")).size(10.0).monospace().color(theme::GOLD));
                    ui.label(RichText::new(v).size(9.5).color(theme::DIM));
                });
            }
            ui.add_space(5.0);
            ui.label(
                RichText::new("近似公式：系数可调，标注「假设」的项待游戏精确值替换。")
                    .size(9.0)
                    .color(theme::DIM2),
            );
        });
    }
}

// ---------------- 小组件 ----------------

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x12, 0x0f, 0x0a))
        .stroke(Stroke::new(1.0, theme::LINE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

fn metric(ui: &mut egui::Ui, label: &str, value: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).size(9.0).color(theme::DIM2));
        ui.label(RichText::new(value).size(12.5).strong().color(color));
    });
    ui.add_space(12.0);
}

fn share_row(ui: &mut egui::Ui, r: &sim::SkillRow, color: Color32) {
    ui.horizontal(|ui| {
        let w = (ui.available_width() - 92.0).max(40.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 14.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(2), Color32::from_rgb(0x1a, 0x15, 0x0e));
        let mut f = rect;
        f.set_width(rect.width() * r.share as f32);
        ui.painter().rect_filled(f, CornerRadius::same(2), color);
        ui.painter().text(rect.left_center() + Vec2::new(5.0, 0.0), egui::Align2::LEFT_CENTER, &r.name, FontId::proportional(9.0), theme::TEXT);
        ui.label(RichText::new(format!("{:.1}%", r.share * 100.0)).size(9.5).color(theme::GOLD2));
    });
}

fn readout(ui: &mut egui::Ui, label: &str, value: &str, src: Src, note: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(10.0).color(theme::DIM));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            src_tag(ui, src);
            ui.add_space(5.0);
            ui.label(RichText::new(value).size(11.0).strong().color(theme::TEXT));
        });
    });
    ui.label(RichText::new(note).size(8.0).color(theme::DIM2));
}

fn knob(ui: &mut egui::Ui, label: &str, v: &mut f64, min: f64, max: f64, step: f64, src: Src, note: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(10.0).color(theme::DIM));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            src_tag(ui, src);
            ui.add_space(5.0);
            ui.label(RichText::new(format!("{v:.2}")).size(10.5).color(theme::GOLD2));
        });
    });
    ui.add(egui::Slider::new(v, min..=max).step_by(step).show_value(false));
    ui.label(RichText::new(note).size(8.0).color(theme::DIM2));
    ui.add_space(2.0);
}

fn src_tag(ui: &mut egui::Ui, src: Src) {
    let (fg, bg) = match src {
        Src::Measured => (Color32::from_rgb(0x8f, 0xdc, 0xa4), Color32::from_rgb(0x14, 0x2a, 0x1a)),
        Src::Derived => (Color32::from_rgb(0x9f, 0xdc, 0xec), Color32::from_rgb(0x0e, 0x27, 0x30)),
        Src::Assumed => (Color32::from_rgb(0xf2, 0xbe, 0x86), Color32::from_rgb(0x29, 0x1a, 0x0d)),
    };
    let g = ui.painter().layout_no_wrap(src.tag().to_string(), FontId::proportional(8.0), fg);
    let pad = Vec2::new(4.0, 1.5);
    let (rect, _) = ui.allocate_exact_size(g.size() + pad * 2.0, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(3), bg);
    ui.painter().galley(rect.min + pad, g, fg);
}

/// 数字缩写：1130070 → 113.0万
pub fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return "∞".into();
    }
    let a = v.abs();
    if a >= 100_000_000.0 {
        format!("{:.2}亿", v / 100_000_000.0)
    } else if a >= 10_000.0 {
        format!("{:.1}万", v / 10_000.0)
    } else {
        format!("{v:.0}")
    }
}
