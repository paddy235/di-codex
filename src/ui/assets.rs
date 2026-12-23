//! 「我的资产」页：照藏宝阁「商品详情 → 角色资产」的排版复刻。
//!
//! 布局（上→下）：
//!   1. 头部卡：职业头像 + 角色名 + 区服 + 等级/战斗等级/共鸣度 + 亮点标签
//!   2. 页签行：角色总览 / 人物资产 / 装备 / 使魔 / 宝石 / 符文 / 时装 / 精华 / 物品
//!   3. 内容区：按 `data::assets::Block` 逐块渲染（标题 / 键值网格 / 图标网格 / 嵌套页签）
//!
//! 未登录时整页显示登录引导；登录后显示「选择区服 → 选择角色 → 读资产」的过程。

use crate::data::assets::{self, Block, Cell, Detail, Names, RoleAssets};
use crate::ui::{icons, theme};
use eframe::egui::{
    self, Align, Color32, FontId, Layout, Rect, RichText, CornerRadius, ScrollArea, Sense, Stroke, Vec2,
};
use std::collections::HashMap;

/// 页签里的一颗小图标（宝石 / 符文）。
const SUB_COLORS: [Color32; 3] = [
    Color32::from_rgb(0xd9, 0x6b, 0x8a), // 红（宝石）
    Color32::from_rgb(0x5a, 0x8f, 0xd9), // 蓝
    Color32::from_rgb(0xd9, 0xa6, 0x3c), // 金
];

pub struct AssetsView {
    /// 资源名清单（启动时扫一次 assets/）。
    pub names: Names,
    /// 登录态。
    pub logged_in: bool,
    /// 输入框里的邮箱 / 密码（只是占位，真正登录由另一个逆向任务接管）。
    pub email: String,
    pub password: String,
    /// 账号（登录成功后填充）。
    pub account: Option<assets::GameAccount>,
    /// 当前选中的区服 / 角色。
    pub server_idx: usize,
    pub role_idx: usize,
    /// 当前角色的资产（进入页面时按需生成）。
    pub assets: Option<RoleAssets>,
    /// 顶部一级页签下标（角色总览/人物资产/装备…）。
    pub tab_idx: usize,
    /// 嵌套页签（装备的背包/仓库、宝石的传奇/普通）当前下标，按路径区分。
    pub sub_tab: HashMap<String, usize>,
    /// 图标纹理缓存。
    pub tex: HashMap<String, Option<egui::TextureHandle>>,
    /// 登录弹窗是否打开。
    pub login_open: bool,
    /// 状态提示（顶栏右侧 / 底部）。
    pub status: String,
    /// 是否要重建资产（切角色时置位）。
    pub rebuild: bool,
    /// 当前打开的详情面板（格子的副本 + 所在页签名）。None = 不显示。
    pub open_cell: Option<(String, Cell)>,
    /// 从藏宝阁 CDN 拉真实资产的入口：商品号（serverid + ordersn）
    pub cbg_ordersn: String,
    pub cbg_serverid: String,
    /// 拉取状态（进行中 / 失败原因）。
    pub cbg_status: String,
    /// 启动参数：等资产生成后自动打开某个格子（`--assets=...,cell=tab.block.cell`）。
    pub boot_open_cell: Option<(usize, usize)>,
    /// 启动参数：登录后立刻拉一次真实资产（`--assets=login,cbg=233:ordersn`）。
    pub boot_fetch_cbg: bool,
}

impl Default for AssetsView {
    fn default() -> Self {
        Self {
            names: Names::default(),
            logged_in: false,
            email: String::new(),
            password: String::new(),
            account: None,
            server_idx: 0,
            role_idx: 0,
            assets: None,
            tab_idx: 0,
            sub_tab: HashMap::new(),
            tex: HashMap::new(),
            login_open: false,
            status: "未登录 · 展示的是模拟数据预览".into(),
            rebuild: false,
            open_cell: None,
            // 内置一个样本（区服 203 的法师号），开箱就能点「藏宝阁」试真实数据。
            cbg_ordersn: "20261217153944-10003-900-YOLNBGD".into(),
            cbg_serverid: "203".into(),
            cbg_status: String::new(),
            boot_open_cell: None,
            boot_fetch_cbg: false,
        }
    }
}

impl AssetsView {
    /// 扫描 assets 目录，得到各类图标的可用清单。
    pub fn scan_assets() -> Names {
        let mut n = Names::default();
        let base = assets_root();
        let list = |dir: &std::path::Path| -> Vec<String> {
            let mut v = Vec::new();
            if let Ok(rd) = std::fs::read_dir(dir) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.extension().and_then(|s| s.to_str()) == Some("png") {
                        if let Some(s) = p.file_name().and_then(|x| x.to_str()) {
                            v.push(s.to_string());
                        }
                    }
                }
            }
            v.sort();
            v
        };
        if let Some(b) = &base {
            n.gear = list(&b.join("legendgear"));
            n.sets = list(&b.join("setgear"));
            n.gems = list(&b.join("gems2"));
            n.runes = list(&b.join("runes"));
            n.faces = list(&b.join("classface"));
            // cbg 资源：键带上子目录
            let cbg = b.join("cbg");
            if let Ok(rd) = std::fs::read_dir(&cbg) {
                for e in rd.flatten() {
                    let p = e.path();
                    if !p.is_dir() {
                        continue;
                    }
                    let Some(sub) = p.file_name().and_then(|s| s.to_str()) else {
                        continue;
                    };
                    for f in list(&p) {
                        n.cbg.push(format!("{sub}/{f}"));
                    }
                }
            }
            n.cbg.sort();
        }
        n
    }

    /// 登录（模拟：不校验，直接按账号生成区服/角色列表）。
    pub fn do_login(&mut self) {
        let email = if self.email.trim().is_empty() {
            "zpqs@163.com".to_string()
        } else {
            self.email.trim().to_string()
        };
        let acc = assets::mock_account(&email, &self.names);
        self.account = Some(acc);
        self.logged_in = true;
        self.server_idx = 0;
        self.role_idx = 0;
        self.tab_idx = 0;
        self.rebuild = true;
        self.login_open = false;
        self.status = format!("已登录 {email} · 数据为模拟，接入服务器后替换");
    }

    pub fn logout(&mut self) {
        self.logged_in = false;
        self.account = None;
        self.assets = None;
        self.status = "未登录 · 展示的是模拟数据预览".into();
    }

    /// 当前选中的角色摘要。
    fn current_role(&self) -> Option<assets::RoleBrief> {
        let acc = self.account.as_ref()?;
        let s = acc.servers.get(self.server_idx)?;
        s.roles.get(self.role_idx).cloned()
    }

    /// 从藏宝阁 CDN 拉真实资产并替换当前展示（同步调用，curl 带 20 秒超时）。
    fn fetch_from_cbg(&mut self) {
        let sid = self.cbg_serverid.trim().to_string();
        let sn = self.cbg_ordersn.trim().to_string();
        self.cbg_status = "正在从藏宝阁 CDN 读取…".into();
        match crate::data::cbg::fetch(&sid, &sn, None) {
            Ok(f) => {
                let ver = f.version.clone();
                let n_tabs = f.tabs.len();
                let ra = crate::data::cbg::localize(f, &self.names);
                let who = if ra.brief.name.is_empty() {
                    format!("{} · 等级 {}({})", ra.brief.class_zh, ra.brief.level, ra.brief.paragon)
                } else {
                    ra.brief.name.clone()
                };
                self.assets = Some(ra);
                self.rebuild = false;
                // 保留当前页签（真数据的页签顺序和模拟数据一致：总览在最前），
                // 只做越界收敛，这样 `--assets=...,tab=2` 这类自检参数不会被吞掉。
                let n = self.assets.as_ref().map(|a| a.tabs.len()).unwrap_or(0);
                if n > 0 && self.tab_idx >= n {
                    self.tab_idx = 0;
                }
                self.sub_tab.clear();
                self.cbg_status = format!(
                    "已读取 {} 个页签（CDN 版本 {}）",
                    n_tabs,
                    &ver[..ver.len().min(8)]
                );
                self.status = format!("真实数据：{who}");
            }
            Err(e) => {
                self.cbg_status = format!("读取失败：{e}");
                self.status = "读取真实资产失败，仍展示模拟数据".into();
            }
        }
    }

    fn ensure_assets(&mut self) {
        if !self.logged_in {
            return;
        }
        // 自检/首次进入：按启动参数先拉一次真实资产
        if self.boot_fetch_cbg {
            self.boot_fetch_cbg = false;
            self.fetch_from_cbg();
        }
        if self.assets.is_none() || self.rebuild {
            self.rebuild = false;
            if let Some(brief) = self.current_role() {
                self.assets = Some(assets::mock_assets(&brief, &self.names));
            }
        }
        // 自检：资产生成后按启动参数打开某个格子的详情
        if let Some((block, cell)) = self.boot_open_cell.take() {
            if let Some(tab) = self.assets.as_ref().and_then(|a| a.tabs.get(self.tab_idx)) {
                if let Some(c) = nth_icon_cell(&tab.blocks, block, cell) {
                    self.open_cell = Some((tab.name.clone(), c));
                }
            }
        }
    }

    /// 取纹理（第一次访问时从磁盘解码）。
    fn tex(&mut self, ctx: &egui::Context, file: &str) -> Option<egui::TextureHandle> {
        if file.is_empty() {
            return None;
        }
        if !self.tex.contains_key(file) {
            let mut cache = icons::IconCache::new();
            let loaded = cache.get(ctx, file).cloned();
            self.tex.insert(file.to_string(), loaded);
        }
        self.tex.get(file).and_then(|v| v.clone())
    }
}

/// 取第 `block_idx` 个「图标网格」块里的第 `cell_idx` 个格子（跨嵌套页签递归）。
fn nth_icon_cell(blocks: &[Block], block_idx: usize, cell_idx: usize) -> Option<Cell> {
    let mut seen = 0usize;
    for b in blocks {
        match b {
            Block::Icons { items, .. } => {
                if seen == block_idx {
                    return items.get(cell_idx).cloned();
                }
                seen += 1;
            }
            Block::Tabs(tabs) => {
                // 嵌套页签里先按当前（第 0 个）子页签找，找不到再往下翻
                for t in tabs {
                    let mut s2 = seen;
                    if let Some(c) = nth_icon_cell_count(&t.blocks, block_idx, cell_idx, &mut s2)
                    {
                        return Some(c);
                    }
                    seen = s2;
                }
            }
            _ => {}
        }
    }
    None
}

fn nth_icon_cell_count(
    blocks: &[Block],
    block_idx: usize,
    cell_idx: usize,
    seen: &mut usize,
) -> Option<Cell> {
    for b in blocks {
        match b {
            Block::Icons { items, .. } => {
                if *seen == block_idx {
                    return items.get(cell_idx).cloned();
                }
                *seen += 1;
            }
            Block::Tabs(tabs) => {
                for t in tabs {
                    if let Some(c) = nth_icon_cell_count(&t.blocks, block_idx, cell_idx, seen) {
                        return Some(c);
                    }
                }
            }
            _ => {}
        }
    }
    None
}

fn assets_root() -> Option<std::path::PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        let mut p = exe;
        p.pop();
        let a = p.join("assets");
        if a.is_dir() {
            return Some(a);
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let b = cwd.join("assets");
        if b.is_dir() {
            return Some(b);
        }
    }
    let c = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if c.is_dir() {
        return Some(c);
    }
    None
}

// ---------------------------------------------------------------------------
// 渲染入口
// ---------------------------------------------------------------------------

pub fn show(view: &mut AssetsView, ctx: &egui::Context) {
    view.ensure_assets();

    if !view.logged_in {
        logged_out_page(view, ctx);
        return;
    }

    // 头部卡 + 页签：都放在顶部固定区，内容区自己滚动
    header_card(view, ctx);
    tab_row(view, ctx);
    // 详情面板必须在 content 之前声明 SidePanel，否则会被 CentralPanel 抢走空间
    detail_panel(view, ctx);
    content(view, ctx);
}

// ---------------------------------------------------------------------------
// 未登录：引导页
// ---------------------------------------------------------------------------

fn logged_out_page(view: &mut AssetsView, ctx: &egui::Context) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(theme::BG))
        .show(ctx, |ui| {
            ui.add_space(60.0);
            ui.vertical_centered(|ui| {
                // 不用字体里的符号（微软雅黑没有 ◈ 这类字形，会显示成方块），
                // 直接用 painter 画一个菱形徽记。
                let (r, _) = ui.allocate_exact_size(Vec2::new(50.0, 50.0), Sense::hover());
                let c = r.center();
                let d = 20.0;
                let pts = vec![
                    egui::pos2(c.x, c.y - d),
                    egui::pos2(c.x + d * 0.72, c.y),
                    egui::pos2(c.x, c.y + d),
                    egui::pos2(c.x - d * 0.72, c.y),
                ];
                ui.painter().add(egui::Shape::convex_polygon(
                    pts.clone(),
                    Color32::from_rgb(0x3a, 0x2b, 0x14),
                    Stroke::new(1.5, theme::GOLD),
                ));
                let inner: Vec<egui::Pos2> = pts
                    .iter()
                    .map(|p| egui::pos2(c.x + (p.x - c.x) * 0.55, c.y + (p.y - c.y) * 0.55))
                    .collect();
                ui.painter().add(egui::Shape::convex_polygon(
                    inner,
                    Color32::from_rgb(0x8a, 0x6a, 0x2e),
                    Stroke::NONE,
                ));
                ui.add_space(10.0);
                ui.label(
                    RichText::new("查看我的角色资产")
                        .size(21.0)
                        .strong()
                        .color(theme::GOLD2),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "登录后选择游戏区服与角色，即可像藏宝阁商品详情那样\n\
                         一页看完人物属性、资产、装备、宝石、符文、时装与使魔。",
                    )
                    .size(12.0)
                    .color(theme::DIM),
                );
                ui.add_space(26.0);
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(220.0, 40.0), Sense::click());
                let hot = resp.hovered();
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(6),
                    if hot {
                        Color32::from_rgb(0x5a, 0x1c, 0x1c)
                    } else {
                        Color32::from_rgb(0x4a, 0x16, 0x16)
                    },
                );
                ui.painter().rect_stroke(rect,
                    CornerRadius::same(6),
                    Stroke::new(1.0, Color32::from_rgb(0xc8, 0x5a, 0x4a)), egui::StrokeKind::Inside,);
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "登录藏宝阁账号",
                    FontId::proportional(13.5),
                    Color32::from_rgb(0xf3, 0xd8, 0xc8),
                );
                if resp.clicked() {
                    view.login_open = true;
                }
                ui.add_space(14.0);
                ui.label(
                    RichText::new(
                        "（当前为模拟数据：登录不会联网，也不校验密码；\n\
                         真实数据由逆向任务接入后替换 mock_assets）",
                    )
                    .size(10.5)
                    .color(theme::DIM2),
                );

                // 未登录也给一个「先看样式」的入口，方便验收排版
                ui.add_space(18.0);
                if ui
                    .add(
                        egui::Button::new(RichText::new("直接用模拟数据预览").size(11.5))
                            .fill(Color32::from_rgb(0x1c, 0x16, 0x10))
                            .stroke(Stroke::new(1.0, theme::LINE2)),
                    )
                    .clicked()
                {
                    view.email = "zpqs@163.com".into();
                    view.do_login();
                }
            });
        });
}

// ---------------------------------------------------------------------------
// 登录弹窗
// ---------------------------------------------------------------------------

pub fn login_window(view: &mut AssetsView, ctx: &egui::Context) {
    if !view.login_open {
        return;
    }
    let mut open = view.login_open;
    egui::Window::new("登录藏宝阁")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(380.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(
            egui::Frame::NONE
                .fill(Color32::from_rgb(0x14, 0x11, 0x0c))
                .stroke(Stroke::new(1.0, theme::LINE2))
                .inner_margin(egui::Margin::symmetric(18, 16)),
        )
        .show(ctx, |ui| {
            ui.label(
                RichText::new("网易邮箱账号登录")
                    .size(13.0)
                    .strong()
                    .color(theme::GOLD2),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("当前仅做界面占位，不发起任何网络请求。")
                    .size(10.0)
                    .color(theme::DIM2),
            );
            ui.add_space(10.0);

            // 输入框底色跟主题走（默认的 extreme_bg_color 在窗口里会变回浅色）
            ui.visuals_mut().extreme_bg_color = Color32::from_rgb(0x0d, 0x0b, 0x08);
            ui.visuals_mut().widgets.inactive.bg_fill = Color32::from_rgb(0x0d, 0x0b, 0x08);

            ui.label(RichText::new("邮箱").size(10.5).color(theme::DIM));
            ui.add_sized(
                [ui.available_width(), 28.0],
                egui::TextEdit::singleline(&mut view.email)
                    .hint_text("xxx@163.com")
                    .text_color(theme::TEXT)
                    .margin(Vec2::new(8.0, 5.0)),
            );
            ui.add_space(8.0);
            ui.label(RichText::new("密码").size(10.5).color(theme::DIM));
            ui.add_sized(
                [ui.available_width(), 28.0],
                egui::TextEdit::singleline(&mut view.password)
                    .password(true)
                    .hint_text("登录密码")
                    .text_color(theme::TEXT)
                    .margin(Vec2::new(8.0, 5.0)),
            );
            ui.add_space(6.0);
            // 勾选框自绘（字体里没有 ☑ 这类字形，会变成方块）
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::new(12.0, 12.0), Sense::hover());
                ui.painter().rect_filled(
                    r,
                    CornerRadius::same(2),
                    Color32::from_rgb(0x2a, 0x22, 0x16),
                );
                ui.painter().rect_stroke(r,
                    CornerRadius::same(2),
                    Stroke::new(1.0, theme::LINE2), egui::StrokeKind::Inside,);
                ui.painter().line_segment(
                    [
                        egui::pos2(r.left() + 2.5, r.center().y),
                        egui::pos2(r.center().x - 0.5, r.bottom() - 3.0),
                    ],
                    Stroke::new(1.6, theme::GOLD),
                );
                ui.painter().line_segment(
                    [
                        egui::pos2(r.center().x - 0.5, r.bottom() - 3.0),
                        egui::pos2(r.right() - 2.5, r.top() + 3.0),
                    ],
                    Stroke::new(1.6, theme::GOLD),
                );
                ui.add_space(2.0);
                ui.label(RichText::new("10 天内免登录").size(10.0).color(theme::DIM2));
            });
            ui.add_space(12.0);

            let (rect, resp) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 36.0),
                Sense::click(),
            );
            let hot = resp.hovered();
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(18),
                if hot {
                    Color32::from_rgb(0xd0, 0x50, 0x4e)
                } else {
                    Color32::from_rgb(0xc0, 0x44, 0x42)
                },
            );
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "登 录",
                FontId::proportional(14.0),
                Color32::WHITE,
            );
            if resp.clicked() {
                view.do_login();
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new("提示：真正的登录流程等另一个逆向任务完成后接进来，这里只保留按钮与表单。")
                    .size(9.5)
                    .color(theme::DIM2),
            );
        });
    view.login_open = open;
}

// ---------------------------------------------------------------------------
// 头部卡
// ---------------------------------------------------------------------------

fn header_card(view: &mut AssetsView, ctx: &egui::Context) {
    let Some(acc) = view.account.clone() else {
        return;
    };
    let server = acc.servers.get(view.server_idx).cloned().unwrap_or_default();
    let role = server.roles.get(view.role_idx).cloned().unwrap_or_default();
    let head = view.tex(ctx, &role.head_icon);

    egui::TopBottomPanel::top("assets_header")
        .frame(
            egui::Frame::NONE
                .fill(Color32::from_rgb(0x0e, 0x0b, 0x08))
                .inner_margin(egui::Margin::symmetric(16, 10))
                .stroke(Stroke::new(1.0, theme::LINE)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                // 头像（职业脸），带金色描边
                let sz = 62.0;
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(sz, sz), Sense::hover());
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x1a, 0x14, 0x0d),
                );
                if let Some(t) = &head {
                    let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                    ui.painter()
                        .image(t.id(), rect.shrink(1.0), uv, Color32::WHITE);
                } else {
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        &role.class_zh,
                        FontId::proportional(13.0),
                        theme::GOLD,
                    );
                }
                ui.painter().rect_stroke(rect,
                    CornerRadius::same(4),
                    Stroke::new(1.0, Color32::from_rgb(0x6a, 0x56, 0x33)), egui::StrokeKind::Inside,);

                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        // 职业小徽标
                        let (br, _) =
                            ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
                        ui.painter().rect_filled(
                            br,
                            CornerRadius::same(3),
                            Color32::from_rgb(0x2b, 0x3f, 0x6a),
                        );
                        ui.painter().text(
                            br.center(),
                            egui::Align2::CENTER_CENTER,
                            "职",
                            FontId::proportional(10.0),
                            Color32::from_rgb(0xcf, 0xe0, 0xff),
                        );
                        ui.label(
                            RichText::new(&role.name)
                                .size(16.0)
                                .strong()
                                .color(Color32::from_rgb(0xf2, 0xe6, 0xce)),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!("{}({})", role.level, role.paragon))
                                .size(11.5)
                                .color(theme::DIM),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(format!(
                                "共鸣度:{}   战斗等级:{}",
                                role.resonance, role.combat
                            ))
                            .size(11.5)
                            .color(theme::GOLD),
                        );
                    });
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        let tag = |ui: &mut egui::Ui, s: &str| {
                            let gal = ui.fonts(|f| {
                                f.layout_no_wrap(
                                    s.to_string(),
                                    FontId::proportional(9.5),
                                    Color32::from_rgb(0x9a, 0x7a, 0x4a),
                                )
                            });
                            let w = gal.size().x + 10.0;
                            let (r, _) =
                                ui.allocate_exact_size(Vec2::new(w, 15.0), Sense::hover());
                            ui.painter().rect_filled(
                                r,
                                CornerRadius::same(2),
                                Color32::from_rgb(0x1d, 0x16, 0x0d),
                            );
                            ui.painter().rect_stroke(r,
                                CornerRadius::same(2),
                                Stroke::new(1.0, Color32::from_rgb(0x46, 0x36, 0x1e)), egui::StrokeKind::Inside,);
                            ui.painter().galley(
                                egui::pos2(r.left() + 5.0, r.center().y - gal.size().y * 0.5),
                                gal,
                                Color32::from_rgb(0x9a, 0x7a, 0x4a),
                            );
                        };
                        if let Some(a) = &view.assets {
                            for h in &a.highlights {
                                tag(ui, h);
                                ui.add_space(4.0);
                            }
                        }
                    });
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!(
                            "区服：{} · {}      账号：{}",
                            server.name, server.area, acc.email
                        ))
                        .size(10.0)
                        .color(theme::DIM2),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    // 退出
                    if ui
                        .add(
                            egui::Button::new(RichText::new("退出登录").size(10.5))
                                .fill(Color32::from_rgb(0x18, 0x13, 0x0d))
                                .stroke(Stroke::new(1.0, theme::LINE)),
                        )
                        .clicked()
                    {
                        view.logout();
                    }
                    ui.add_space(8.0);

                    // 两个来源：本地模拟数据（切角色/区服时重建）与藏宝阁真实资产
                    if ui
                        .add(
                            egui::Button::new(RichText::new("读取资产").size(10.5))
                                .fill(Color32::from_rgb(0x22, 0x1a, 0x10))
                                .stroke(Stroke::new(1.0, theme::GOLD)),
                        )
                        .clicked()
                    {
                        view.rebuild = true;
                        view.status = format!("已从「{}」重建角色资产（模拟数据）", role.name);
                    }
                    ui.add_space(6.0);
                    if ui
                        .add(
                            egui::Button::new(RichText::new("藏宝阁").size(10.5))
                                .fill(Color32::from_rgb(0x2a, 0x14, 0x12))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(0xc0, 0x44, 0x42))),
                        )
                        .clicked()
                    {
                        view.fetch_from_cbg();
                    }
                    ui.add_space(8.0);

                    // 角色选择
                    let role_names: Vec<String> = server
                        .roles
                        .iter()
                        .map(|r| format!("{}·{}", r.class_zh, r.name))
                        .collect();
                    let cur_role = server
                        .roles
                        .get(view.role_idx)
                        .map(|r| format!("{}·{}", r.class_zh, r.name));
                    if let Some(p) = crate::ui::widgets::set_dropdown_w(
                        ui,
                        "asset_role",
                        "角色",
                        cur_role.as_deref(),
                        &role_names,
                        "选择角色",
                        Some(190.0),
                    ) {
                        if let Some(n) = p {
                            if let Some(i) = role_names.iter().position(|x| *x == n) {
                                view.role_idx = i;
                                view.rebuild = true;
                                view.tab_idx = 0;
                                view.sub_tab.clear();
                            }
                        }
                    }
                    ui.add_space(8.0);

                    // 区服选择
                    let srv_names: Vec<String> = acc
                        .servers
                        .iter()
                        .map(|s| format!("{}({})", s.name, s.area))
                        .collect();
                    let cur_srv = acc
                        .servers
                        .get(view.server_idx)
                        .map(|s| format!("{}({})", s.name, s.area));
                    if let Some(p) = crate::ui::widgets::set_dropdown_w(
                        ui,
                        "asset_server",
                        "区服",
                        cur_srv.as_deref(),
                        &srv_names,
                        "选择区服",
                        Some(190.0),
                    ) {
                        if let Some(n) = p {
                            if let Some(i) = srv_names.iter().position(|x| *x == n) {
                                view.server_idx = i;
                                view.role_idx = 0;
                                view.rebuild = true;
                                view.tab_idx = 0;
                                view.sub_tab.clear();
                            }
                        }
                    }
                });
            });
        });

    // 第三行：藏宝阁数据源（区服 ID + 商品号）+ 读取状态
    egui::TopBottomPanel::top("assets_cbg_src")
        .frame(
            egui::Frame::NONE
                .fill(theme::BG)
                .inner_margin(egui::Margin::symmetric(14, 6)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("藏宝阁").size(10.0).color(theme::DIM2));
                ui.add_space(4.0);
                ui.label(RichText::new("区服").size(10.0).color(theme::DIM2));
                ui.add(
                    egui::TextEdit::singleline(&mut view.cbg_serverid)
                        .desired_width(54.0)
                        .font(egui::FontId::proportional(11.0)),
                );
                ui.add_space(6.0);
                ui.label(RichText::new("商品号").size(10.0).color(theme::DIM2));
                ui.add(
                    egui::TextEdit::singleline(&mut view.cbg_ordersn)
                        .desired_width(300.0)
                        .font(egui::FontId::proportional(11.0)),
                );
                ui.add_space(6.0);
                if ui
                    .add(
                        egui::Button::new(RichText::new("拉取").size(10.5))
                            .fill(Color32::from_rgb(0x2a, 0x14, 0x12))
                            .stroke(Stroke::new(1.0, Color32::from_rgb(0xc0, 0x44, 0x42))),
                    )
                    .clicked()
                {
                    view.fetch_from_cbg();
                }
                ui.add_space(10.0);
                if !view.cbg_status.is_empty() {
                    ui.label(
                        RichText::new(&view.cbg_status)
                            .size(10.0)
                            .color(if view.cbg_status.contains("失败") {
                                Color32::from_rgb(0xe0, 0x7a, 0x7a)
                            } else {
                                theme::DIM
                            }),
                    );
                }
            });
        });
}

// ---------------------------------------------------------------------------
// 一级页签
// ---------------------------------------------------------------------------

fn tab_row(view: &mut AssetsView, ctx: &egui::Context) {
    let Some(a) = &view.assets else {
        return;
    };
    let tabs: Vec<String> = a.tabs.iter().map(|t| t.name.clone()).collect();
    let cur = view.tab_idx;

    egui::TopBottomPanel::top("assets_tabs")
        .frame(
            egui::Frame::NONE
                .fill(Color32::from_rgb(0x0b, 0x09, 0x07))
                .inner_margin(egui::Margin::symmetric(14, 0))
                .stroke(Stroke::new(1.0, theme::LINE)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(2.0);
                for (i, name) in tabs.iter().enumerate() {
                    let on = i == cur;
                    let gal = ui.fonts(|f| {
                        f.layout_no_wrap(
                            name.clone(),
                            FontId::proportional(12.0),
                            theme::TEXT,
                        )
                    });
                    let w = gal.size().x + 26.0;
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(w, 38.0), Sense::click());
                    if on {
                        ui.painter().rect_filled(
                            Rect::from_min_max(
                                egui::pos2(rect.left(), rect.top() + 6.0),
                                egui::pos2(rect.right(), rect.bottom() - 6.0),
                            ),
                            CornerRadius::same(3),
                            Color32::from_rgb(0xc0, 0x44, 0x42),
                        );
                    } else if resp.hovered() {
                        ui.painter().rect_filled(
                            Rect::from_min_max(
                                egui::pos2(rect.left(), rect.top() + 6.0),
                                egui::pos2(rect.right(), rect.bottom() - 6.0),
                            ),
                            CornerRadius::same(3),
                            Color32::from_rgb(0x1a, 0x14, 0x0e),
                        );
                    }
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        name,
                        FontId::proportional(12.0),
                        if on {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(0xa8, 0x9c, 0x86)
                        },
                    );
                    if resp.clicked() {
                        view.tab_idx = i;
                        view.sub_tab.clear();
                    }
                }
            });
        });
}

// ---------------------------------------------------------------------------
// 内容区
// ---------------------------------------------------------------------------

fn content(view: &mut AssetsView, ctx: &egui::Context) {
    let Some(assets) = view.assets.clone() else {
        return;
    };
    let tab = assets.tabs.get(view.tab_idx).cloned().unwrap_or_default();

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(theme::BG))
        .show(ctx, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(12.0);
                    // 藏宝阁是「窄列」排版：内容列居中、宽度封顶，格子才不会稀稀拉拉。
                    let col_w = ui.available_width().min(880.0);
                    let pad = ((ui.available_width() - col_w) * 0.5).max(16.0);
                    ui.horizontal(|ui| {
                        ui.add_space(pad);
                        ui.vertical(|ui| {
                            ui.set_max_width(col_w);
                            ui.set_min_width(col_w);
                            let path = format!("tab{}", view.tab_idx);
                            render_blocks(view, ui, &tab.blocks, &path);
                            ui.add_space(12.0);
                            ui.label(
                                RichText::new(&assets.footnote)
                                    .size(9.5)
                                    .color(theme::DIM2),
                            );
                            ui.add_space(16.0);
                        });
                    });
                });
        });
}

fn render_blocks(view: &mut AssetsView, ui: &mut egui::Ui, blocks: &[Block], path: &str) {
    for (i, b) in blocks.iter().enumerate() {
        match b {
            Block::Title(t) => block_title(ui, t),
            Block::Note(t) => {
                ui.label(RichText::new(t).size(10.0).color(theme::DIM2));
                ui.add_space(6.0);
            }
            Block::Empty => {
                ui.label(RichText::new("无").size(11.0).color(theme::DIM2));
                ui.add_space(8.0);
            }
            Block::Kv { items, cols } => kv_grid(view, ui, items, *cols),
            Block::Icons { items, cols, tall } => {
                icon_grid(view, ui, items, *cols, *tall)
            }
            Block::Tabs(tabs) => {
                let key = format!("{path}#{i}");
                let cur = *view.sub_tab.get(&key).unwrap_or(&0);
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    for (ti, t) in tabs.iter().enumerate() {
                        let on = ti == cur;
                        let gal = ui.fonts(|f| {
                            f.layout_no_wrap(
                                t.name.clone(),
                                FontId::proportional(11.5),
                                theme::TEXT,
                            )
                        });
                        let w = gal.size().x + 30.0;
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
                        ui.painter().rect_filled(
                            rect,
                            CornerRadius::same(3),
                            if on {
                                Color32::from_rgb(0x1f, 0x18, 0x11)
                            } else {
                                Color32::from_rgb(0x11, 0x0e, 0x09)
                            },
                        );
                        ui.painter().rect_stroke(rect,
                            CornerRadius::same(3),
                            Stroke::new(
                                1.0,
                                if on {
                                    Color32::from_rgb(0x8a, 0x3f, 0x33)
                                } else {
                                    theme::LINE
                                },
                            ), egui::StrokeKind::Inside,);
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            &t.name,
                            FontId::proportional(11.5),
                            if on { theme::GOLD2 } else { theme::DIM },
                        );
                        if resp.clicked() {
                            view.sub_tab.insert(key.clone(), ti);
                        }
                    }
                });
                ui.add_space(8.0);
                if let Some(t) = tabs.get(cur) {
                    let sub_path = format!("{key}.{}", cur);
                    render_blocks(view, ui, &t.blocks, &sub_path);
                }
            }
        }
    }
}

fn block_title(ui: &mut egui::Ui, t: &str) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(3.0, 13.0), Sense::hover());
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(1),
            Color32::from_rgb(0xc0, 0x44, 0x42),
        );
        ui.add_space(3.0);
        ui.label(
            RichText::new(t)
                .size(12.0)
                .strong()
                .color(Color32::from_rgb(0xe4, 0xd9, 0xc2)),
        );
    });
    ui.add_space(5.0);
}

fn kv_grid(view: &mut AssetsView, ui: &mut egui::Ui, items: &[assets::Kv], cols: usize) {
    let cols = cols.max(1);
    let w = ui.available_width();
    let gap = 10.0;
    let cell_w = (w - gap * (cols as f32 - 1.0)) / cols as f32;
    let row_h = 20.0;
    let rows = (items.len() + cols - 1) / cols;
    for r in 0..rows {
        ui.horizontal(|ui| {
            for c in 0..cols {
                let idx = r * cols + c;
                let Some(kv) = items.get(idx) else { continue };
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(cell_w, row_h), Sense::hover());
                // 左侧图标（可选）
                let mut label_x = rect.left();
                if !kv.icon.is_empty() {
                    let ir = Rect::from_center_size(
                        egui::pos2(rect.left() + 8.0, rect.center().y),
                        Vec2::splat(14.0),
                    );
                    if let Some(t) = view.tex(ui.ctx(), &kv.icon) {
                        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                        ui.painter().image(t.id(), ir, uv, Color32::WHITE);
                    } else {
                        ui.painter().circle_filled(
                            ir.center(),
                            4.0,
                            Color32::from_rgb(0xc8, 0xa4, 0x5c),
                        );
                    }
                    label_x += 20.0;
                }
                let name_gal = ui.fonts(|f| {
                    f.layout_no_wrap(
                        kv.label.clone(),
                        FontId::proportional(11.0),
                        Color32::from_rgb(0x8e, 0x83, 0x6f),
                    )
                });
                let label_w = name_gal.size().x;
                ui.painter().text(
                    egui::pos2(label_x, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    &kv.label,
                    FontId::proportional(11.0),
                    Color32::from_rgb(0x8e, 0x83, 0x6f),
                );
                // 值紧跟标签（藏宝阁就是「标签: 值」的紧凑排法），不再右对齐到格子边缘
                ui.painter().text(
                    egui::pos2(label_x + label_w + 8.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    &kv.value,
                    FontId::proportional(11.0),
                    Color32::from_rgb(0xd6, 0xc9, 0xae),
                );
                if c + 1 < cols {
                    ui.add_space(gap);
                }
            }
        });
        ui.add_space(2.0);
    }
    ui.add_space(6.0);
}

fn icon_grid(
    view: &mut AssetsView,
    ui: &mut egui::Ui,
    items: &[Cell],
    cols: usize,
    tall: bool,
) {
    let cols = cols.max(1);
    let w = ui.available_width();
    let gap = 10.0;
    // 藏宝阁的格子是「小而密」的：宽度封顶 124，外框是 1:2 的竖长条。
    let cell_w = ((w - gap * (cols as f32 - 1.0)) / cols as f32).min(124.0);
    let cell_h = if tall { cell_w * 2.0 } else { cell_w };
    let rows = (items.len() + cols - 1) / cols;
    for r in 0..rows {
        ui.horizontal(|ui| {
            for c in 0..cols {
                let idx = r * cols + c;
                let Some(cell) = items.get(idx) else { continue };
                cell_widget(view, ui, cell, cell_w, cell_h);
                if c + 1 < cols {
                    ui.add_space(gap);
                }
            }
        });
        ui.add_space(gap);
    }
}

fn cell_widget(
    view: &mut AssetsView,
    ui: &mut egui::Ui,
    cell: &Cell,
    w: f32,
    h: f32,
) {
    // 名字单独占一行（16px），格子本体用 w × (h - 16)
    let box_h = (h - 16.0).max(40.0);
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(w, box_h),
        Sense::click(),
    );

    // 外框
    let frame_tex = view.tex(ui.ctx(), &cell.frame);
    if let Some(t) = frame_tex {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter().image(t.id(), rect, uv, Color32::WHITE);
    } else {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(3),
            Color32::from_rgb(0x1a, 0x12, 0x0e),
        );
        ui.painter().rect_stroke(rect,
            CornerRadius::same(3),
            Stroke::new(1.0, Color32::from_rgb(0x4a, 0x36, 0x22)), egui::StrokeKind::Inside,);
    }

    // 主体图标（内缩，保持比例）。CBG 的图在框里只占中间一块，四周留出框的纹理。
    if let (Some(t), false) = (view.tex(ui.ctx(), &cell.icon), cell.icon.is_empty()) {
        let area = Rect::from_min_max(
            egui::pos2(rect.left() + rect.width() * 0.16, rect.top() + rect.height() * 0.10),
            egui::pos2(rect.right() - rect.width() * 0.16, rect.bottom() - rect.height() * 0.16),
        );
        let size = t.size_vec2();
        let scale = (area.width() / size.x).min(area.height() / size.y);
        let draw = Vec2::new(size.x * scale, size.y * scale);
        let dst = Rect::from_center_size(
            egui::pos2(area.center().x, area.center().y - 2.0),
            draw,
        );
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter().image(t.id(), dst, uv, Color32::WHITE);
    }

    // 小图标（宝石 / 符文）
    for (si, sub) in cell.subs.iter().enumerate() {
        let sz = (rect.width() * sub.rel).clamp(7.0, 16.0);
        let center = match sub.pos {
            1 => egui::pos2(rect.right() - sz * 0.9, rect.bottom() - sz * 0.9),
            2 => egui::pos2(rect.left() + sz * 0.9, rect.bottom() - sz * 0.9),
            _ => egui::pos2(rect.center().x, rect.bottom() - sz * 0.9),
        };
        let dst = Rect::from_center_size(center, Vec2::splat(sz));
        if let Some(t) = view.tex(ui.ctx(), &sub.icon) {
            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(t.id(), dst, uv, Color32::WHITE);
        } else {
            ui.painter()
                .circle_filled(center, sz * 0.30, SUB_COLORS[si % SUB_COLORS.len()]);
        }
    }

    // 鼠标悬停高亮
    if resp.hovered() {
        ui.painter().rect_stroke(rect,
            CornerRadius::same(3),
            Stroke::new(1.0, theme::GOLD), egui::StrokeKind::Inside,);
    }

    // 名字（单行裁剪，超过就加省略号；CBG 也是这么处理的）
    let name_y = rect.bottom() + 1.0;
    let max_chars = ((w / 9.5).floor() as usize).max(4);
    let mut shown: String = cell.label.chars().take(max_chars).collect();
    if cell.label.chars().count() > max_chars {
        shown.push('…');
    }
    let gal = ui.fonts(|f| {
        f.layout_no_wrap(
            shown,
            FontId::proportional(9.5),
            Color32::from_rgb(0xb0, 0xa4, 0x8c),
        )
    });
    ui.painter().galley(
        egui::pos2(rect.left(), name_y),
        gal,
        Color32::from_rgb(0xb0, 0xa4, 0x8c),
    );

    // 点击 → 打开右侧独立详情面板（悬停仍给一个快速预览）
    if resp.clicked() {
        let tab_name = view
            .assets
            .as_ref()
            .and_then(|a| a.tabs.get(view.tab_idx))
            .map(|t| t.name.clone())
            .unwrap_or_default();
        view.open_cell = Some((tab_name, cell.clone()));
    }
    if !cell.detail.is_empty() {
        resp.on_hover_ui(|ui| detail_popup(ui, cell));
    }
}

fn detail_popup(ui: &mut egui::Ui, cell: &Cell) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x13, 0x10, 0x0a))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x4a, 0x3a, 0x22)))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_max_width(320.0);
            ui.set_max_height(420.0);
            // 悬停只给「前几行」预览：藏宝阁的装备详情有 20 多行，
            // 全塞进 hover 弹层会盖住整个网格。完整版在点开的右侧面板里。
            let n = cell.detail.len().min(5);
            for d in cell.detail.iter().take(n) {
                detail_line(ui, d);
            }
            if cell.detail.len() > n {
                ui.add_space(3.0);
                ui.label(
                    RichText::new(format!("… 还有 {} 条，点击查看完整详情", cell.detail.len() - n))
                        .size(9.5)
                        .color(theme::DIM2),
                );
            }
        });
}

// ---------------------------------------------------------------------------
// 独立详情面板（右侧滑出）
// ---------------------------------------------------------------------------

/// 右侧详情：大图标 + 名字/副标题 + 镶孔 + 完整词条分段。
///
/// 尺寸策略：宽度按窗口宽度的 34% 夹在 [330, 460]；高度占满内容区，
/// 面板内部自己滚动，不影响左侧网格的滚动位置。
pub fn detail_panel(view: &mut AssetsView, ctx: &egui::Context) {
    let Some((tab_name, cell)) = view.open_cell.clone() else {
        return;
    };
    let mut close = false;

    egui::SidePanel::right("asset_detail")
        .exact_width((ctx.screen_rect().width() * 0.34).clamp(330.0, 460.0))
        .resizable(false)
        .frame(
            egui::Frame::NONE
                .fill(Color32::from_rgb(0x0c, 0x0a, 0x07))
                .inner_margin(egui::Margin::symmetric(0, 0))
                .stroke(Stroke::new(1.0, theme::LINE)),
        )
        .show(ctx, |ui| {
            // 顶部：页签名 + 关闭
            egui::Frame::NONE
                .fill(Color32::from_rgb(0x12, 0x0f, 0x0a))
                .inner_margin(egui::Margin::symmetric(12, 8))
                .stroke(Stroke::new(1.0, theme::LINE))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&tab_name)
                                .size(10.5)
                                .color(theme::DIM2),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (r, resp) = ui.allocate_exact_size(
                                Vec2::new(20.0, 20.0),
                                Sense::click(),
                            );
                            let hot = resp.hovered();
                            ui.painter().rect_filled(
                                r,
                                CornerRadius::same(3),
                                if hot {
                                    Color32::from_rgb(0x2a, 0x1e, 0x14)
                                } else {
                                    Color32::TRANSPARENT
                                },
                            );
                            let c = r.center();
                            let col = if hot { theme::GOLD2 } else { theme::DIM };
                            ui.painter().line_segment(
                                [
                                    egui::pos2(c.x - 4.5, c.y - 4.5),
                                    egui::pos2(c.x + 4.5, c.y + 4.5),
                                ],
                                Stroke::new(1.4, col),
                            );
                            ui.painter().line_segment(
                                [
                                    egui::pos2(c.x + 4.5, c.y - 4.5),
                                    egui::pos2(c.x - 4.5, c.y + 4.5),
                                ],
                                Stroke::new(1.4, col),
                            );
                            if resp.clicked() {
                                close = true;
                            }
                        });
                    });
                });

            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        // 大图标（带品质外框）
                        let sz = 92.0;
                        let (r, _) =
                            ui.allocate_exact_size(Vec2::new(sz, sz), Sense::hover());
                        if let Some(t) = view.tex(ui.ctx(), &cell.frame) {
                            let uv =
                                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                            ui.painter().image(t.id(), r, uv, Color32::WHITE);
                        } else {
                            ui.painter().rect_filled(
                                r,
                                CornerRadius::same(4),
                                Color32::from_rgb(0x1a, 0x12, 0x0e),
                            );
                        }
                        if let Some(t) = view.tex(ui.ctx(), &cell.icon) {
                            let area = r.shrink(r.width() * 0.17);
                            let size = t.size_vec2();
                            let scale =
                                (area.width() / size.x).min(area.height() / size.y);
                            let dst = Rect::from_center_size(
                                area.center(),
                                Vec2::new(size.x * scale, size.y * scale),
                            );
                            let uv =
                                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                            ui.painter().image(t.id(), dst, uv, Color32::WHITE);
                        }
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            let title = if cell.title.is_empty() {
                                cell.label.clone()
                            } else {
                                cell.title.clone()
                            };
                            // 标题可能很长（「暴食者的哈欠 +30」），按可用宽度截断
                            let max_chars = ((ui.available_width() - 16.0) / 15.0)
                                .floor()
                                .max(6.0) as usize;
                            let mut shown: String = title.chars().take(max_chars).collect();
                            if title.chars().count() > max_chars {
                                shown.push('…');
                            }
                            ui.label(
                                RichText::new(shown)
                                    .size(15.0)
                                    .strong()
                                    .color(Color32::from_rgb(0xfe, 0x9a, 0x39)),
                            );
                            if !cell.subtitle.is_empty() {
                                ui.label(
                                    RichText::new(&cell.subtitle)
                                        .size(10.0)
                                        .color(theme::DIM),
                                );
                            }
                        });
                    });
                    ui.add_space(10.0);

                    // 镶孔
                    if !cell.sockets.is_empty() {
                        ui.horizontal(|ui| {
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("镶孔")
                                        .size(9.5)
                                        .color(theme::DIM2),
                                );
                                ui.add_space(5.0);
                                for s in &cell.sockets {
                                    ui.horizontal(|ui| {
                                        // 孔的菱形底座
                                        let (r, _) = ui.allocate_exact_size(
                                            Vec2::new(34.0, 34.0),
                                            Sense::hover(),
                                        );
                                        let c = r.center();
                                        let d = 14.0;
                                        let pts = vec![
                                            egui::pos2(c.x, c.y - d),
                                            egui::pos2(c.x + d, c.y),
                                            egui::pos2(c.x, c.y + d),
                                            egui::pos2(c.x - d, c.y),
                                        ];
                                        let filled = !s.icon.is_empty();
                                        ui.painter().add(egui::Shape::convex_polygon(
                                            pts,
                                            if filled {
                                                Color32::from_rgb(0x2a, 0x1e, 0x10)
                                            } else {
                                                Color32::from_rgb(0x16, 0x12, 0x0c)
                                            },
                                            Stroke::new(
                                                1.0,
                                                if filled {
                                                    theme::GOLD
                                                } else {
                                                    Color32::from_rgb(0x3a, 0x32, 0x22)
                                                },
                                            ),
                                        ));
                                        if filled {
                                            if let Some(t) = view.tex(ui.ctx(), &s.icon) {
                                                let dst = Rect::from_center_size(
                                                    c,
                                                    Vec2::splat(d * 1.5),
                                                );
                                                let uv = Rect::from_min_max(
                                                    egui::pos2(0.0, 0.0),
                                                    egui::pos2(1.0, 1.0),
                                                );
                                                ui.painter()
                                                    .image(t.id(), dst, uv, Color32::WHITE);
                                            }
                                        }
                                        ui.add_space(6.0);
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(&s.kind)
                                                    .size(9.0)
                                                    .color(theme::DIM2),
                                            );
                                            ui.label(
                                                RichText::new(if s.gem.is_empty() {
                                                    "空"
                                                } else {
                                                    s.gem.as_str()
                                                })
                                                .size(10.5)
                                                .color(if s.gem.is_empty() {
                                                    theme::DIM2
                                                } else {
                                                    Color32::from_rgb(0xc6, 0x9b, 0x6a)
                                                }),
                                            );
                                        });
                                    });
                                    ui.add_space(3.0);
                                }
                            });
                        });
                        ui.add_space(8.0);
                    }

                    // 词条
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.set_max_width(ui.available_width() - 8.0);
                            for d in &cell.detail {
                                detail_line(ui, d);
                                ui.add_space(2.0);
                            }
                        });
                    });
                    ui.add_space(16.0);
                });
        });

    // Esc 关闭
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }
    if close {
        view.open_cell = None;
    }
}

fn detail_line(ui: &mut egui::Ui, d: &Detail) {
    let (vc, bold) = match d.color {
        2 => (Color32::from_rgb(0xf2, 0x9a, 0x39), true),
        3 => (Color32::from_rgb(0x8f, 0xdc, 0xa4), false),
        4 => (Color32::from_rgb(0x8b, 0x8c, 0xf2), false),
        5 => (Color32::from_rgb(0xf0, 0x7a, 0x7a), false),
        1 => (Color32::from_rgb(0xe2, 0xd8, 0xc2), false),
        _ => (Color32::from_rgb(0xa7, 0x9b, 0x86), false),
    };
    // 一段一段地排：标签灰、内容按 seg 自己的颜色（没有就跟随本行默认色）。
    // 藏宝阁的详情是**行内混色**的，所以不能拼成一整句单色文本。
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if !d.label.is_empty() {
            ui.label(
                RichText::new(format!("{}  ", d.label))
                    .size(10.0)
                    .color(Color32::from_rgb(0x8e, 0x83, 0x6f)),
            );
        }
        for s in &d.segs {
            let c = s
                .rgb
                .map(|r| {
                    Color32::from_rgb(
                        ((r >> 16) & 0xff) as u8,
                        ((r >> 8) & 0xff) as u8,
                        (r & 0xff) as u8,
                    )
                })
                .unwrap_or(vc);
            let mut t = RichText::new(&s.text).size(10.5).color(c);
            if bold && s.text.chars().count() < 40 {
                t = t.strong();
            }
            ui.label(t);
        }
    });
}
