//! 主界面：顶栏 / 左分类导航 / 中卡片网格 / 右详情 / 底部状态栏。

mod assets;
mod cbgstyle;
mod calc;
mod dummy_ground;
mod fonts;
mod icons;
mod login;
mod player;
mod qr_login;
pub mod theme;
mod widgets;

use crate::data::{self, Category, Codex, Entry};
use eframe::egui::{
    self, Align, Color32, FontId, Layout, RichText, CornerRadius, ScrollArea, Sense, Stroke, Vec2,
};
use std::collections::HashMap;

pub struct CodexApp {
    codex: Codex,
    categories: Vec<Category>,
    active_category: String,
    search: String,
    /// 宝石页的「最高星级」筛选：None=全部，Some(5/2/1)=只看该档。
    star_filter: Option<i32>,
    /// 绿装页：按套装名筛选（None=全部套装）。
    set_filter: Option<String>,
    /// 绿装页：按部位筛选（None=全部部位）。
    slot_filter: Option<String>,
    /// 传奇页：按职业筛选（None=全部职业）。传奇装备数量上千，默认不铺全量。
    legend_class: Option<String>,
    /// 传奇页：按部位筛选（None=全部部位）。
    legend_slot: Option<String>,
    /// 传奇页下拉的职业代码（barbarian…warlock）。
    legend_classes: Vec<String>,
    /// 传奇页下拉的部位代码（head…offhand）。
    legend_slots: Vec<String>,
    /// 全部套装名（下拉框数据源）。
    set_names: Vec<String>,
    /// 当前选中套装的八件（用于中栏顶部的一行预览）。
    set_pieces: Vec<Entry>,
    /// 八件预览用的图标纹理缓存（按 entry id）。
    piece_tex: HashMap<i64, Option<egui::TextureHandle>>,
    /// 请求在下一帧重载列表（筛选变化时置位）。
    pending_reload: bool,
    entries: Vec<Entry>,
    selected: usize,
    status: String,
    icons: icons::IconCache,
    /// 当前是否处于独立的「宝石升级」说明页（而不是条目图鉴）。
    show_gem_upgrade: bool,
    /// 「宝石升级」页的三档数据（启动时从 meta 读一次）。
    gem_upgrade: data::GemUpgrade,
    /// 升级页当前选中的档位下标。
    upgrade_tier: usize,
    /// 顶栏页签：0=图鉴（默认）1=套装搭配 2=收藏 3=属性对比。
    page: Page,
    /// 「套装搭配」页：选中的套装名。
    loadout_set: Option<String>,
    /// 「套装搭配」页：模拟已凑齐的件数（用于高亮哪几档生效）。
    loadout_worn: i32,
    /// 「我的资产」页状态（登录 / 区服 / 角色 / 页签）。
    assets: assets::AssetsView,
    /// 自我更新（检查 / 下载 / 替换 / 重启）。
    updater: crate::update::Updater,
    /// B 线（主干）独有页面：木桩训练场 / 伤害计算器 / 登录 / 玩家面板。
    ground: dummy_ground::DummyGround,
    calc: calc::CalcPage,
    /// 伤害计算器 Panel 当前来源指纹；相同则不重算
    calc_panel_fp: Option<String>,
    /// 木桩训练场 Panel 的来源指纹
    ground_panel_fp: Option<String>,
    login: login::LoginPage,
    player: player::PlayerPage,
}

/// 顶栏页签。图鉴是主功能，其余是并列的独立页面。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// 条目图鉴（原主界面）
    Codex,
    /// 套装搭配：按套装看 8 部位件与 2/4/6 档效果
    Loadout,
    /// 我的资产：藏宝阁风格的角色资产页
    Assets,
    /// 木桩训练场（B 线：sim 模块的训练场模拟）
    DummyGround,
    /// 伤害计算器（B 线：公式逆向版）
    Calc,
    /// 登录 / 绑定玩家（B 线）
    Login,
    /// 玩家面板（B 线，登录后可见）
    Player,
}

/// 启动页：默认图鉴；`--page login|player|calc|dummy|codex|assets|loadout` 可指定
/// （便于自检/截图）。
fn boot_page() -> Page {
    match std::env::args()
        .find_map(|a| a.strip_prefix("--page=").map(|s| s.to_string()))
        .as_deref()
    {
        Some("login") => Page::Login,
        Some("player") => Page::Player,
        Some("calc") => Page::Calc,
        Some("dummy") => Page::DummyGround,
        Some("assets") => Page::Assets,
        Some("loadout") => Page::Loadout,
        _ => Page::Codex,
    }
}

impl CodexApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::new_with_update_url(cc, None)
    }

    pub fn new_with_update_url(
        cc: &eframe::CreationContext<'_>,
        update_url: Option<String>,
    ) -> Self {
        fonts::install(&cc.egui_ctx);
        theme::install(&cc.egui_ctx);

        let codex = match Codex::open() {
            Ok(c) => c,
            Err(e) => panic!("数据库初始化失败: {e}"),
        };
        let mut categories = codex.categories.clone();
        if categories.is_empty() {
            categories.push(Category {
                code: "set".into(),
                name: "绿装套装".into(),
                glyph: "套".into(),
                count: 0,
            });
        }
        let active_category = categories[0].code.clone();
        let set_names: Vec<String> = codex
            .set_groups()
            .map(|g| g.into_iter().map(|s| s.name).collect())
            .unwrap_or_default();
        let legend_classes = codex.legend_classes().unwrap_or_default();
        let legend_slots = codex.legend_slots().unwrap_or_default();
        let gem_upgrade = codex.gem_upgrade().unwrap_or_default();
        let mut entries = codex.entries(&active_category, "", "").unwrap_or_default();
        let mut icons = icons::IconCache::new();
        bind_icons(&mut entries, &mut icons, &cc.egui_ctx);
        let status = format!(
            "条目 {} · 属性 {} · 图标 {}",
            codex.total_entries, codex.total_stats, icons.names.len()
        );

        Self {
            codex,
            categories,
            active_category,
            search: String::new(),
            star_filter: None,
            set_filter: None,
            slot_filter: None,
            set_names,
            legend_classes,
            legend_slots,
            legend_class: None,
            legend_slot: None,
            set_pieces: Vec::new(),
            piece_tex: HashMap::new(),
            pending_reload: false,
            entries,
            selected: 0,
            status,
            icons,
            show_gem_upgrade: false,
            gem_upgrade,
            upgrade_tier: 0,
            page: boot_page(),
            loadout_set: None,
            loadout_worn: 6,
            assets: assets::AssetsView {
                names: assets::AssetsView::scan_assets(),
                ..Default::default()
            },
            updater: crate::update::Updater::new(update_url.as_deref()),
            ground: dummy_ground::DummyGround::default(),
            calc: calc::CalcPage::default(),
            calc_panel_fp: None,
            ground_panel_fp: None,
            login: login::LoginPage::default(),
            player: player::PlayerPage::default(),
        }
    }

    fn reload(&mut self, ctx: &egui::Context) {
        // 绿装页走「套装 + 部位」、传奇页走「职业 + 部位」，其它分类用通用查询。
        let res = if self.active_category == "set" {
            self.query_sets()
        } else if self.active_category == "legend" {
            self.query_legend()
        } else {
            self.codex.entries(&self.active_category, &self.search, "")
        };
        match res {
            Ok(v) => {
                let mut v = v;
                if let Some(t) = self.star_filter {
                    v.retain(|e| e.stars == t);
                }
                if !self.search.trim().is_empty() {
                    let q = self.search.trim().to_string();
                    v.retain(|e| e.name.contains(&q) || e.subtitle.contains(&q));
                }
                bind_icons(&mut v, &mut self.icons, ctx);
                self.entries = v;
                self.selected = 0;
                self.refresh_pieces(ctx);
            }
            Err(e) => self.status = format!("查询失败: {e}"),
        }
    }

    /// 启动参数注入筛选（自检/截图用，见 main.rs 的 `--set=` / `--slot=`）。
    pub fn apply_boot_filter(&mut self, set: Option<String>, slot: Option<String>) {
        if set.is_none() && slot.is_none() {
            return;
        }
        self.active_category = "set".to_string();
        self.set_filter = set;
        self.slot_filter = slot;
        self.pending_reload = true;
    }

    /// 启动参数注入：直接进「宝石升级」说明页（`--gem=upgrade`，自检/截图用）。
    pub fn apply_boot_gem_upgrade(&mut self) {
        self.show_gem_upgrade = true;
    }

    /// 启动参数注入：直接打开「检查更新」窗并立即检查（`--update`）。
    pub fn apply_boot_update(&mut self) {
        self.updater.open = true;
        self.updater.has_update = false;
        self.updater.start_check(false);
    }

    /// 启动参数 `--update-apply=1`：发现新版直接下载安装（自检/无人值守用）。
    ///
    /// 注意这一项要**独立**生效（不依赖 `--update`）：只写 `--update-apply=1`
    /// 也应该触发检查并自动更新，否则静默自检发现版本后还得等用户点。
    pub fn enable_update_auto_apply(&mut self) {
        self.updater.auto_apply_once = true;
        // 检查是静默做的，但升级过程要能看到进度，所以窗口打开
        self.updater.open = true;
        // 若启动自检还没开始，立刻补一次（auto_apply_once 会在结果回来时触发安装）；
        // 已经在查则什么都不做，等这次结果即可。
        if !self.updater.busy() {
            self.updater.start_check(false);
        }
    }

    /// 由更新程序重启拉起时（`--updated=1`）：状态栏给一句“已更新到 vX”。
    pub fn notice_updated(&mut self) {
        let vers = crate::update::local_versions();
        let n = crate::update::read_asset_versions().len();
        self.status = format!(
            "已更新到 v{} · 数据 {} · 图标资源 {} 块",
            env!("CARGO_PKG_VERSION"),
            crate::update::short_ver(vers.get("data").cloned().unwrap_or_default()),
            n
        );
    }

    /// 启动参数注入：直接进「我的资产」页（`--assets` / `--assets=login`）。
    ///
    /// `login` 会顺手调用一次模拟登录，方便截图与自检时跳过手点。
    /// `tab=<下标>` / `role=<下标>` / `server=<下标>` 用于定位某个页签。
    pub fn apply_boot_assets(&mut self, mode: &str) {
        self.page = Page::Assets;
        let mut parts = mode.split(',').map(|s| s.trim().to_string());
        let first = parts.next().unwrap_or_default();
        if first == "login" {
            self.assets.email = "zpqs@163.com".into();
            self.assets.do_login();
        }
        // 原先还有 "dialog" 分支（弹「登录藏宝阁」窗口）—— k139 合并登录入口后已移除。
        for p in parts {
            if let Some(v) = p.strip_prefix("tab=") {
                if let Ok(i) = v.parse::<usize>() {
                    self.assets.tab_idx = i;
                }
            } else if let Some(v) = p.strip_prefix("role=") {
                if let Ok(i) = v.parse::<usize>() {
                    self.assets.role_idx = i;
                    self.assets.rebuild = true;
                }
            } else if let Some(v) = p.strip_prefix("server=") {
                if let Ok(i) = v.parse::<usize>() {
                    self.assets.server_idx = i;
                    self.assets.role_idx = 0;
                    self.assets.rebuild = true;
                }
            } else if let Some(v) = p.strip_prefix("cell=") {
                // 打开某个格子的详情（自检详情面板用）：cell=<块序号>.<格子序号>
                // 页签由 `tab=` 指定，避免两个参数互相覆盖。
                let mut it = v.split('.');
                let block: usize = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                let cell: usize = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                self.assets.boot_open_cell = Some((block, cell));
            } else if let Some(v) = p.strip_prefix("cbg=") {
                // 自检真实数据：cbg=<区服ID>:<商品号>
                if let Some((sid, sn)) = v.split_once(':') {
                    self.assets.cbg_serverid = sid.to_string();
                    self.assets.cbg_ordersn = sn.to_string();
                    self.assets.boot_fetch_cbg = true;
                }
            }
        }
    }

    /// 启动参数注入：直接进某分类 / 进传奇页并预选「职业 + 部位」。
    /// 参数用中文名传（`--class=野蛮人 --lslot=头盔`），这里翻译回客户端代码。
    pub fn apply_boot_legend(
        &mut self,
        cat: Option<String>,
        class_zh: Option<String>,
        slot_zh: Option<String>,
    ) {
        if cat.is_none() && class_zh.is_none() && slot_zh.is_none() {
            return;
        }
        if let Some(c) = cat {
            self.active_category = c;
        }
        if class_zh.is_some() || slot_zh.is_some() {
            self.active_category = "legend".to_string();
        }
        if let Some(zh) = class_zh {
            let code = data::LEGEND_CLASS_ORDER
                .iter()
                .find(|c| data::legend_class_zh(c) == zh)
                .map(|c| c.to_string());
            if code.is_some() {
                self.legend_class = code;
            }
        }
        if let Some(zh) = slot_zh {
            let code = data::LEGEND_SLOT_ORDER
                .iter()
                .find(|s| data::legend_slot_zh(s) == zh)
                .map(|s| s.to_string());
            if code.is_some() {
                self.legend_slot = code;
            }
        }
        self.pending_reload = true;
    }

    /// 绿装页查询：套装名 / 部位任一为空则不过滤。
    fn query_sets(&self) -> rusqlite::Result<Vec<Entry>> {
        let set = self.set_filter.clone().unwrap_or_default();
        let slot = self.slot_filter.clone().unwrap_or_default();
        if set.is_empty() && slot.is_empty() {
            // 全部：按套装名分组展示，先给一个稳定的全集
            let mut all = self.codex.entries("set", "", "")?;
            all.sort_by_key(|e| (e.set_name.clone(), data::slot_rank_pub(&e.subtitle), e.id));
            return Ok(all);
        }
        if set.is_empty() {
            let mut all = self.codex.entries("set", "", "")?;
            all.retain(|e| data::slot_of(&e.subtitle) == slot);
            all.sort_by_key(|e| (e.set_name.clone(), data::slot_rank_pub(&e.subtitle), e.id));
            return Ok(all);
        }
        let mut v = self.codex.entries_by_set_slot(&set, &slot)?;
        v.sort_by_key(|e| (data::slot_rank_pub(&e.subtitle), e.id));
        Ok(v)
    }

    /// 传奇页查询：**必须**先选职业或部位，否则不铺全量。
    ///
    /// 客户端这一版有 1928 件传奇装备，一次全渲染既卡又没用；
    /// 未选任何条件时返回空列表，由页面提示「先选职业 + 部位」。
    fn query_legend(&self) -> rusqlite::Result<Vec<Entry>> {
        let class = self.legend_class.clone().unwrap_or_default();
        let slot = self.legend_slot.clone().unwrap_or_default();
        if class.is_empty() && slot.is_empty() {
            // 无筛选时不留任何条目：中栏显示引导文案，右侧详情也跟着清空
            // （否则会残留上一格选中的装备详情，看起来像"筛选没生效"）。
            return Ok(Vec::new());
        }
        self.codex.legend_by_class_slot(&class, &slot)
    }

    fn refresh_pieces(&mut self, ctx: &egui::Context) {
        let set = self.set_filter.clone().unwrap_or_default();
        if set.is_empty() {
            self.set_pieces.clear();
            return;
        }
        if let Ok(v) = self.codex.set_pieces(&set) {
            for e in &v {
                if !self.piece_tex.contains_key(&e.id) {
                    let tex = if e.icon_file.is_empty() {
                        None
                    } else {
                        self.icons.get(ctx, &e.icon_file).cloned()
                    };
                    self.piece_tex.insert(e.id, tex);
                }
            }
            self.set_pieces = v;
        }
    }

    // ---------------- 顶栏 ----------------
    fn top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top")
            .exact_height(46.0)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x12, 0x0e, 0x09))
                    .inner_margin(egui::Margin::symmetric(14, 0))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // 品牌
                    ui.add_space(2.0);
                    ui.label(RichText::new("✦").size(15.0).color(theme::GOLD));
                    ui.label(
                        RichText::new("暗黑不朽图鉴")
                            .size(14.5)
                            .strong()
                            .color(theme::GOLD2),
                    );
                    ui.add_space(14.0);

                    // 搜索
                    let w = 360.0_f32.min(ui.available_width() * 0.4);
                    let resp = ui.add_sized(
                        [w, 26.0],
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text("搜索套装 / 传奇 / 宝石 / 宠物 / 符文…")
                            .text_color(theme::TEXT)
                            .margin(Vec2::new(6.0, 5.0)),
                    );
                    if resp.changed() {
                        self.reload(ui.ctx());
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                                .size(10.0)
                                .color(theme::DIM2),
                        );
                        ui.add_space(8.0);
                        // 登录按钮：右侧最外层。未登录是红底「登录」，登录后显示账号。
                        // 登录态以真实会话为准（k178 第 2 点）
                        let (label, logged) = if let Some(s) = &self.login.session {
                            let who = if s.role_name.is_empty() {
                                s.account_id.clone()
                            } else {
                                s.role_name.clone()
                            };
                            (format!("◉ {who}"), true)
                        } else {
                            ("登录".to_string(), false)
                        };
                        let gal = ui.fonts(|f| {
                            f.layout_no_wrap(
                                label.clone(),
                                FontId::proportional(11.0),
                                theme::TEXT,
                            )
                        });
                        let lw = (gal.size().x + 20.0).max(58.0);
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(lw, 24.0), Sense::click());
                        let bg = if logged {
                            if resp.hovered() {
                                Color32::from_rgb(0x24, 0x1c, 0x12)
                            } else {
                                Color32::from_rgb(0x18, 0x14, 0x0d)
                            }
                        } else if resp.hovered() {
                            Color32::from_rgb(0xd0, 0x50, 0x4e)
                        } else {
                            Color32::from_rgb(0xc0, 0x44, 0x42)
                        };
                        ui.painter().rect_filled(rect, CornerRadius::same(4), bg);
                        ui.painter().rect_stroke(rect,
                            CornerRadius::same(4),
                            Stroke::new(
                                1.0,
                                if logged {
                                    theme::LINE
                                } else {
                                    Color32::from_rgb(0xe0, 0x7a, 0x6a)
                                },
                            ), egui::StrokeKind::Inside,);
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            &label,
                            FontId::proportional(11.0),
                            if logged { theme::GOLD2 } else { Color32::WHITE },
                        );
                        if resp.clicked() {
                            // 未登录 → 登录页；已登录 → 我的资产。
                            if self.login.session.is_some() {
                                self.page = Page::Assets;
                            } else {
                                self.page = Page::Login;
                                self.status = "请先登录，登录后才能查看「我的资产」".into();
                            }
                        }
                        ui.add_space(8.0);
                        // 右到左布局，所以这里按**倒序**排列显示顺序。
                        // 权限：**「图鉴」是唯一公开页**；其余全部需要登录（k139）。
                        // 未登录时其它页签**不渲染**（而不是渲染成灰色按钮），避免误导。
                        let logged = self.login.session.is_some();
                        let tabs: [(&str, Option<Page>); 7] = [
                            ("属性对比", None),
                            ("套装搭配", Some(Page::Loadout)),
                            ("我的资产", Some(Page::Assets)),
                            ("图鉴", Some(Page::Codex)),
                            ("玩家", Some(Page::Player)),
                            ("伤害计算器", Some(Page::Calc)),
                            ("木桩训练场", Some(Page::DummyGround)),
                        ];
                        for (label, target) in tabs {
                            // 门禁：未登录时只放行「图鉴」。
                            // 登录页的入口只有顶栏右侧那个红色「登录」按钮
                            // （k178 第 2 点：此前有两个重复入口）。
                            let allowed = logged || matches!(target, Some(Page::Codex));
                            if !allowed {
                                continue;
                            }
                            let on = matches!(target, Some(p) if p == self.page);
                            let clicked = widgets::tab_button(ui, label, on);
                            match target {
                                Some(p) if clicked && self.page != p => {
                                    self.page = p;
                                    self.show_gem_upgrade = false;
                                }
                                Some(_) => {}
                                None => {
                                    // 规划中的页签：点了只更新状态栏提示
                                    if clicked {
                                        self.status = format!("「{}」尚未实现", label);
                                    }
                                }
                            }
                        }
                    });
                });
            });
    }

    // ---------------- 底部状态栏 ----------------
    /// æå½åç»å½è§è²ççå®å±æ§åæ­¥å°ä¼¤å®³è®¡ç®å¨ç Panelï¼k139ï¼ã
    ///
    /// ç¨æçº¹åç¼å­ï¼æçº¹ä¸åå°±ä¸éç®ï¼
    /// é¿åæ¯å¸§é½æç¨æ·æè°çåæ°é¡¶æã
    /// å步木桩训练场ç Panelï¼k139ï¼ã
    fn sync_ground_panel(&mut self) {
        let Some(d) = &self.login.data else { return };
        let fp = crate::auth::fingerprint_of(d);
        if self.ground_panel_fp.as_deref() == Some(fp.as_str()) {
            return;
        }
        self.ground.panel = crate::sim::Panel::from_player(d);
        self.ground_panel_fp = Some(fp);
    }

    fn sync_calc_panel(&mut self) {
        let Some(d) = &self.login.data else { return };
        let fp = crate::auth::fingerprint_of(d);
        if self.calc_panel_fp.as_deref() == Some(fp.as_str()) {
            return;
        }
        self.calc.panel = crate::sim::formula::Panel::from_player(d);
        self.calc_panel_fp = Some(fp);
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .exact_height(24.0)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x08, 0x07, 0x06))
                    .inner_margin(egui::Margin::symmetric(13, 0))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(5.0, 5.0), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(rect.center(), 2.5, Color32::from_rgb(0x4a, 0x8f, 0x5c));
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!("数据库 {}", data::seed::db_path().display()))
                            .size(10.0)
                            .color(theme::DIM2),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new(&self.status).size(10.0).color(theme::DIM2));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("离线运行 · 无需运行库 · Rust/egui")
                                .size(10.0)
                                .color(theme::DIM2),
                        );
                    });
                });
            });
    }

    // ---------------- 左侧分类 ----------------
    fn nav(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("nav")
            .exact_width(210.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x0d, 0x0a, 0x07))
                    .inner_margin(egui::Margin::symmetric(0, 8))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(ctx, |ui| {
                ui.add_space(2.0);
                widgets::section_label(ui, "分类", 15.0);
                let cats = self.categories.clone();
                let mut clicked: Option<String> = None;
                for (i, c) in cats.iter().enumerate() {
                    let on = c.code == self.active_category;
                    if widgets::nav_item(ui, c, on, i) {
                        clicked = Some(c.code.clone());
                    }
                }

                // 绿装分类下展开「按套装选择」下拉：选中即只显示该套装的八件。
                if self.active_category == "set" && !self.set_names.is_empty() {
                    ui.add_space(6.0);
                    widgets::section_label(ui, "套装 / 部位", 15.0);
                    egui::Frame::NONE
                        .inner_margin(egui::Margin::symmetric(15, 0))
                        .show(ui, |ui| {
                            let w = ui.available_width().max(96.0);
                            ui.set_width(w);
                            let sel = self.set_filter.clone();
                            let picked = widgets::set_dropdown_w(
                                ui, "nav_set", "", sel.as_deref(), &self.set_names, "全部套装",
                                Some(w),
                            );
                            if let Some(p) = picked {
                                self.set_filter = p;
                                self.pending_reload = true;
                            }
                            ui.add_space(4.0);
                            let slots: Vec<String> =
                                data::SLOT_ORDER.iter().map(|s| s.to_string()).collect();
                            let ssel = self.slot_filter.clone();
                            let sp = widgets::set_dropdown_w(
                                ui, "nav_slot", "", ssel.as_deref(), &slots, "全部部位", Some(w),
                            );
                            if let Some(p) = sp {
                                self.slot_filter = p;
                                self.pending_reload = true;
                            }
                        });
                }

                // 传奇分类下展开「职业 / 部位」两个下拉：默认不铺全量，
                // 先选职业再选部位，条目从 1928 收窄到几十件。
                if self.active_category == "legend" && !self.legend_classes.is_empty() {
                    ui.add_space(6.0);
                    widgets::section_label(ui, "职业 / 部位", 15.0);
                    egui::Frame::NONE
                        .inner_margin(egui::Margin::symmetric(15, 0))
                        .show(ui, |ui| {
                            let w = ui.available_width().max(96.0);
                            ui.set_width(w);
                            let names: Vec<String> = self
                                .legend_classes
                                .iter()
                                .map(|c| data::legend_class_zh(c).to_string())
                                .collect();
                            let cur = self
                                .legend_class
                                .as_deref()
                                .map(|c| data::legend_class_zh(c).to_string());
                            if let Some(p) = widgets::set_dropdown_w(
                                ui, "nav_lc", "", cur.as_deref(), &names, "选择职业", Some(w),
                            ) {
                                self.legend_class = self
                                    .legend_classes
                                    .iter()
                                    .find(|c| data::legend_class_zh(c) == p.as_deref().unwrap_or(""))
                                    .cloned();
                                self.pending_reload = true;
                            }
                            ui.add_space(4.0);
                            let slots: Vec<String> = self
                                .legend_slots
                                .iter()
                                .map(|s| data::legend_slot_zh(s).to_string())
                                .collect();
                            let scur = self
                                .legend_slot
                                .as_deref()
                                .map(|s| data::legend_slot_zh(s).to_string());
                            if let Some(p) = widgets::set_dropdown_w(
                                ui, "nav_ls", "", scur.as_deref(), &slots, "选择部位", Some(w),
                            ) {
                                self.legend_slot = self
                                    .legend_slots
                                    .iter()
                                    .find(|s| data::legend_slot_zh(s) == p.as_deref().unwrap_or(""))
                                    .cloned();
                                self.pending_reload = true;
                            }
                        });
                }

                ui.add_space(8.0);
                ui.painter().hline(
                    ui.max_rect().x_range().shrink(15.0),
                    ui.cursor().top(),
                    Stroke::new(1.0, theme::LINE),
                );
                ui.add_space(8.0);
                widgets::section_label(ui, "工具", 15.0);
                if widgets::tool_item_ex(
                    ui,
                    "◆",
                    "宝石升级",
                    "10 级",
                    self.show_gem_upgrade,
                    true,
                ) {
                    self.show_gem_upgrade = true;
                }
                widgets::tool_item(ui, "⚙", "数据来源", 5);
                widgets::tool_item(ui, "↻", "更新日志", 3);
                // B 线（主干）的四个独立页面：从左侧导航也能到达。
                if widgets::tool_item_ex(
                    ui,
                    "◈",
                    "木桩训练场",
                    "",
                    self.page == Page::DummyGround,
                    true,
                ) {
                    self.page = Page::DummyGround;
                }
                if widgets::tool_item_ex(
                    ui,
                    "∑",
                    "伤害计算器",
                    "",
                    self.page == Page::Calc,
                    true,
                ) {
                    self.page = Page::Calc;
                }
                if widgets::tool_item_ex(
                    ui,
                    "⚿",
                    "登录",
                    "",
                    self.page == Page::Login,
                    true,
                ) {
                    self.page = Page::Login;
                }
                if widgets::tool_item_ex(
                    ui,
                    "☺",
                    "玩家面板",
                    "",
                    self.page == Page::Player,
                    true,
                ) {
                    self.page = Page::Player;
                }
                // 检查更新：后台自检发现新版时，图标右上角加一个呼吸亮点，
                // 右侧文字直接写「有新版本」/「检查中」。
                let up_right = if self.updater.busy() {
                    "检查中".to_string()
                } else if self.updater.has_update {
                    "有新版本".to_string()
                } else if self.updater.phase == crate::update::Phase::UpToDate {
                    "已是最新".to_string()
                } else {
                    concat!("v", env!("CARGO_PKG_VERSION")).to_string()
                };
                let up_badge = self.updater.has_update && !self.updater.busy();
                if widgets::tool_item_badge(
                    ui,
                    "⟳",
                    "检查更新",
                    &up_right,
                    self.updater.open,
                    true,
                    up_badge,
                ) {
                    self.updater.open = true;
                    if self.updater.manifest.is_none() && !self.updater.busy() {
                        self.updater.start_check(false);
                    }
                }

                if let Some(code) = clicked {
                    self.active_category = code;
                    self.show_gem_upgrade = false;
                    self.search.clear();
                    self.star_filter = None;
                    self.set_filter = None;
                    self.slot_filter = None;
                    // 传奇页保留上一次的职业/部位选择（切回时继续看同一格），
                    // 但第一次进入时两者都为空 —— 由空状态提示先选。
                    self.reload(ui.ctx());
                }
            });
    }

    // ---------------- 中间列表 ----------------
    fn main_area(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::BG))
            .show(ctx, |ui| {
                self.filter_bar(ui);
                // 选中某个套装时，顶部先给一行「八件全套」总览，方便一眼看缺哪件。
                if self.active_category == "set" && !self.set_pieces.is_empty() {
                    self.eight_pieces_bar(ui);
                }
                let entries = self.entries.clone();
                let sel = self.selected;
                let mut clicked: Option<usize> = None;

                // 传奇页未选条件时给一句明确的引导，而不是把 1900+ 件铺出来。
                let legend_empty = self.active_category == "legend"
                    && self.legend_class.is_none()
                    && self.legend_slot.is_none();
                if legend_empty {
                    ui.add_space(40.0);
                    ui.horizontal(|ui| {
                        ui.add_space(28.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("传奇装备按「职业 × 部位」查看")
                                    .size(17.0)
                                    .strong()
                                    .color(theme::GOLD2),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(
                                    "本版共收录 1928 件传奇装备（10 职业 × 6 部位）。\
                                     为避免一次刷出上千张卡片，请先在左侧或上方选择职业 / 部位。",
                                )
                                .size(12.0)
                                .color(theme::DIM),
                            );
                            ui.add_space(14.0);
                            ui.label(
                                RichText::new("部位：头盔 · 肩膀 · 胸甲 · 裤子 · 主手 · 副手")
                                    .size(11.5)
                                    .color(theme::DIM2),
                            );
                        });
                    });
                    return;
                }

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(10.0);
                        let cat = self.active_category.clone();
                        clicked = self.cbg_grid(ui, &cat, &entries, sel);
                        ui.add_space(14.0);
                    });

                if let Some(i) = clicked {
                    self.selected = i;
                }
            });
    }

    /// 把当前分类的条目按藏宝阁的分档排版铺开。
    ///
    /// 分组规则对齐藏宝阁商品详情页：
    ///   * 宝石 → 五星 / 四星 / 三星 / 二星（最高5星）/ 一星
    ///   * 符文 → 金色 / 蓝色 / 白色
    ///   * 套装 → 按套装名（一套一档）
    ///   * 职业 → 按职业名
    ///   * 其它 → 按稀有度（传奇 / 套装 / …）
    ///
    /// 每组一个小标题 + 一排藏宝阁格子；空组不显示（与藏宝阁"无"的处理不同，
    /// 图鉴里没必要留空档）。
    fn cbg_grid(
        &mut self,
        ui: &mut egui::Ui,
        cat: &str,
        entries: &[Entry],
        sel: usize,
    ) -> Option<usize> {
        if entries.is_empty() {
            ui.add_space(30.0);
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                ui.label(RichText::new("没有匹配的条目").size(12.0).color(theme::DIM));
            });
            return None;
        }

        // 分组顺序 + 组名
        let group_key = |e: &Entry| -> (i32, String) {
            match cat {
                "gem" => {
                    let s = e.stars.clamp(1, 5);
                    (6 - s, format!("{s}星"))
                }
                "rune" => {
                    let (rank, name) = if e.subtitle.contains("金色") {
                        (0, "金色符文")
                    } else if e.subtitle.contains("蓝色") {
                        (1, "蓝色符文")
                    } else {
                        (2, "白色符文")
                    };
                    (rank, name.to_string())
                }
                "set" => {
                    if e.set_name.is_empty() {
                        (99, "套装".to_string())
                    } else {
                        (0, e.set_name.clone())
                    }
                }
                "class" => {
                    let n = e.subtitle.split(" · ").next().unwrap_or("职业");
                    (0, n.to_string())
                }
                "legend" => {
                    let n = crate::data::legend_slot_zh(&e.slot).to_string();
                    (crate::data::legend_slot_rank(&e.slot) as i32, n)
                }
                "pet" => (0, "使魔".to_string()),
                "char" => (0, "人物".to_string()),
                _ => (0, cat.to_string()),
            }
        };

        // 保持 entries 原顺序（稀有度/星级已排过），只做稳定分组
        let mut order: Vec<(i32, String)> = Vec::new();
        for e in entries {
            let k = group_key(e);
            if !order.iter().any(|(_, n)| n == &k.1) {
                order.push(k);
            }
        }
        order.sort_by(|a, b| a.0.cmp(&b.0));

        let mut clicked = None;
        // 竖长条框只给装备用（藏宝阁的装备格子就是 1:2）；
        // 宝石/符文/宠物/职业在藏宝阁里都是正方格，图标更清楚。
        let tall = matches!(cat, "set" | "legend");
        let max_w = if tall { 96.0 } else { 92.0 };

        // 宠物在种子数据里没有图标名，按 `assets/cbg/pet/` 的顺序分配真实宠物图，
        // 避免四条宠物共用同一张占位图（分配是稳定的：同一条目永远同一张）。
        let pet_icons: Vec<String> = if cat == "pet" {
            self.icons
                .cbg_names
                .iter()
                .filter(|n| n.starts_with("pet/"))
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        let entries: Vec<Entry> = if pet_icons.is_empty() {
            entries.to_vec()
        } else {
            entries
                .iter()
                .enumerate()
                .map(|(i, e)| {
                    let mut e = e.clone();
                    e.icon_file = pet_icons[i % pet_icons.len()].clone();
                    e
                })
                .collect()
        };
        let entries = &entries[..];

        ui.horizontal(|ui| {
            ui.add_space(14.0);
            ui.vertical(|ui| {
                ui.set_max_width(ui.available_width() - 8.0);
                for (_, name) in &order {
                    let items: Vec<(usize, Entry)> = entries
                        .iter()
                        .enumerate()
                        .filter(|(_, e)| &group_key(e).1 == name)
                        .map(|(i, e)| (i, e.clone()))
                        .collect();
                    if items.is_empty() {
                        continue;
                    }
                    cbgstyle::section_title(ui, name, Some(&format!("{} 件", items.len())));
                    if let Some(i) =
                        cbgstyle::grid(ui, &items, &mut self.icons, sel, tall, max_w)
                    {
                        clicked = Some(i);
                    }
                    ui.add_space(4.0);
                }
            });
        });
        clicked
    }

    /// 中栏顶部的八件总览：图标 + 部位名，点击跳到该件的卡片。
    fn eight_pieces_bar(&mut self, ui: &mut egui::Ui) {
        let set = self.set_filter.clone().unwrap_or_default();
        let pieces = self.set_pieces.clone();
        let tiers = self
            .codex
            .bonuses_of_set(&set)
            .map(|v| v.len())
            .unwrap_or(0);
        let mut jump: Option<i64> = None;

        egui::Frame::NONE
            .fill(Color32::from_rgb(0x0d, 0x11, 0x0b))
            .inner_margin(egui::Margin::symmetric(14, 8))
            .stroke(Stroke::new(1.0, Color32::from_rgb(0x1e, 0x2a, 0x1c)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{set} · {} 件套 · {tiers} 档效果", pieces.len()))
                            .size(11.0)
                            .strong()
                            .color(Color32::from_rgb(0x8f, 0xdc, 0xa4)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("全职业通用 · 项链/腰带/鞋/手套/戒指×2/手镯×2")
                                .size(9.5)
                                .color(theme::DIM2),
                        );
                    });
                });
                ui.add_space(5.0);
                if let Some(id) = widgets::set_eight_pieces(ui, &pieces, &mut self.piece_tex) {
                    jump = Some(id);
                }
            });
        ui.painter().hline(
            ui.max_rect().x_range(),
            ui.cursor().top(),
            Stroke::new(1.0, theme::LINE),
        );

        if let Some(id) = jump {
            if let Some(idx) = self.entries.iter().position(|e| e.id == id) {
                self.selected = idx;
            }
        }
    }

    // ---------------- 「套装搭配」页 ----------------
    //
    // 目的：不做成"配装器"（那是另一件事，需要背包/已装备数据），而是把
    // **套装 × 部位 × 档位** 摊开：左边选一套，右边看 8 个部位各自是哪件，
    // 以及 2/4/6 三档效果在"已凑 N 件"时的生效情况。
    // 所有效果文案都是客户端渲染后的真值（占位符已结算）。
    fn loadout_page(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::BG))
            .show(ctx, |ui| {
                let groups = self.codex.set_groups().unwrap_or_default();
                if groups.is_empty() {
                    ui.label(RichText::new("尚无套装数据").color(theme::DIM));
                    return;
                }
                // 默认选第一个，保证页面一打开就有内容，而不是空白等用户点
                let cur = self
                    .loadout_set
                    .clone()
                    .filter(|n| groups.iter().any(|g| &g.name == n))
                    .unwrap_or_else(|| groups[0].name.clone());
                if self.loadout_set.as_deref() != Some(cur.as_str()) {
                    self.loadout_set = Some(cur.clone());
                }

                // ---- 顶部：套装选择 + 件数滑杆 ----
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x0d, 0x11, 0x0b))
                    .inner_margin(egui::Margin::symmetric(14, 9))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x1e, 0x2a, 0x1c)))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("套装搭配")
                                    .size(13.0)
                                    .strong()
                                    .color(theme::GOLD2),
                            );
                            ui.add_space(10.0);
                            // 复用现有的下拉组件：传 id + 全部套装名
                            let names: Vec<String> =
                                groups.iter().map(|g| g.name.clone()).collect();
                            if let Some(picked) = widgets::set_dropdown_w(
                                ui,
                                "loadout_set",
                                "",
                                Some(cur.as_str()),
                                &names,
                                "全部套装",
                                Some(220.0),
                            ) {
                                if let Some(n) = picked {
                                    self.loadout_set = Some(n);
                                }
                            }
                            ui.add_space(14.0);
                            ui.label(
                                RichText::new("已凑件数")
                                    .size(10.5)
                                    .color(theme::DIM),
                            );
                            ui.add_space(4.0);
                            ui.add(
                                egui::Slider::new(&mut self.loadout_worn, 0..=8)
                                    .show_value(true)
                                    .text("件"),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new("拖动件数可预览哪几档生效")
                                        .size(9.5)
                                        .color(theme::DIM2),
                                );
                            });
                        });
                    });

                let pieces = self.codex.set_pieces(&cur).unwrap_or_default();
                let bonuses = self.codex.bonuses_of_set(&cur).unwrap_or_default();
                // 图标按需加载到缓存（复用八件预览那套缓存）
                for e in &pieces {
                    if !self.piece_tex.contains_key(&e.id) {
                        let tex = if e.icon_file.is_empty() {
                            None
                        } else {
                            self.icons.get(ctx, &e.icon_file).cloned()
                        };
                        self.piece_tex.insert(e.id, tex);
                    }
                }

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.add_space(14.0);
                            ui.vertical(|ui| {
                                ui.set_max_width(ui.available_width() - 28.0);

                                // ---- 8 个部位 ----
                                widgets::sect_title(
                                    ui,
                                    "八件部位",
                                    Some(&format!("{} / 8", pieces.len())),
                                );
                                ui.add_space(6.0);
                                let avail = ui.available_width();
                                let cell_w = ((avail - 7.0 * 8.0) / 8.0).clamp(74.0, 128.0);
                                ui.horizontal(|ui| {
                                    for e in &pieces {
                                        let tex = self.piece_tex.get(&e.id).cloned().flatten();
                                        widgets::loadout_piece(ui, e, tex.as_ref(), cell_w);
                                    }
                                });
                                ui.add_space(14.0);

                                // ---- 2/4/6 档效果 + 生效预览 ----
                                widgets::sect_title(
                                    ui,
                                    "套装效果",
                                    Some(&format!(
                                        "已凑 {} 件 · {} 档",
                                        self.loadout_worn,
                                        bonuses.len()
                                    )),
                                );
                                ui.add_space(6.0);
                                for b in &bonuses {
                                    widgets::loadout_bonus(ui, b, self.loadout_worn);
                                    ui.add_space(6.0);
                                }
                                ui.add_space(16.0);
                            });
                        });
                    });
            });
    }

    fn filter_bar(&mut self, ui: &mut egui::Ui) {
        // 先算好要显示的筛选标签（避免闭包里再借用 self）。
        let cat_name = self
            .categories
            .iter()
            .find(|c| c.code == self.active_category)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        let is_set = self.active_category == "set";
        let is_legend = self.active_category == "legend";
        // 宝石页按「最高星级」分档过滤；其它分类暂时只有「全部」。
        let tiers: Vec<(i32, String)> = if self.active_category == "gem" {
            vec![
                (5, "最高五星".to_string()),
                (2, "最高二星".to_string()),
                (1, "最高一星".to_string()),
            ]
        } else {
            Vec::new()
        };
        let active_tier = self.star_filter;

        let mut new_filter: Option<Option<i32>> = None;
        let mut new_legend_class: Option<Option<String>> = None;
        let mut new_legend_slot: Option<Option<String>> = None;
        let mut clear_all = false;
        egui::Frame::NONE
            .fill(Color32::from_rgb(0x10, 0x0d, 0x09))
            .inner_margin(egui::Margin::symmetric(14, 9))
            .stroke(Stroke::new(0.0, Color32::TRANSPARENT))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if is_legend {
                        // 传奇装备：先选职业，再选部位 —— 不铺全量。
                        let names: Vec<String> = self
                            .legend_classes
                            .iter()
                            .map(|c| data::legend_class_zh(c).to_string())
                            .collect();
                        let cur = self
                            .legend_class
                            .as_deref()
                            .map(|c| data::legend_class_zh(c).to_string());
                        let picked = widgets::set_dropdown(
                            ui,
                            "bar_lc",
                            "职业",
                            cur.as_deref(),
                            &names,
                            "选择职业",
                        );
                        if let Some(p) = picked {
                            new_legend_class = Some(
                                self.legend_classes
                                    .iter()
                                    .find(|c| data::legend_class_zh(c) == p.as_deref().unwrap_or(""))
                                    .cloned(),
                            );
                        }
                        ui.add_space(6.0);

                        let slots: Vec<String> = self
                            .legend_slots
                            .iter()
                            .map(|s| data::legend_slot_zh(s).to_string())
                            .collect();
                        let scur = self
                            .legend_slot
                            .as_deref()
                            .map(|s| data::legend_slot_zh(s).to_string());
                        let sp = widgets::set_dropdown(
                            ui,
                            "bar_ls",
                            "部位",
                            scur.as_deref(),
                            &slots,
                            "选择部位",
                        );
                        if let Some(p) = sp {
                            new_legend_slot = Some(
                                self.legend_slots
                                    .iter()
                                    .find(|s| data::legend_slot_zh(s) == p.as_deref().unwrap_or(""))
                                    .cloned(),
                            );
                        }

                        if (self.legend_class.is_some() || self.legend_slot.is_some())
                            && widgets::chip(ui, "清除筛选", false, true)
                        {
                            clear_all = true;
                        }
                    } else if is_set {
                        // 绿装：套装名下拉 + 部位下拉（组合筛选）
                        let sel = self.set_filter.clone();
                        let picked = widgets::set_dropdown(
                            ui,
                            "bar_set",
                            "套装",
                            sel.as_deref(),
                            &self.set_names,
                            "全部套装",
                        );
                        if let Some(p) = picked {
                            self.set_filter = p;
                            self.pending_reload = true;
                        }
                        ui.add_space(6.0);

                        let slots: Vec<String> =
                            data::SLOT_ORDER.iter().map(|s| s.to_string()).collect();
                        let ssel = self.slot_filter.clone();
                        let slot_picked = widgets::set_dropdown(
                            ui,
                            "bar_slot",
                            "部位",
                            ssel.as_deref(),
                            &slots,
                            "全部部位",
                        );
                        if let Some(p) = slot_picked {
                            self.slot_filter = p;
                            self.pending_reload = true;
                        }

                        if (self.set_filter.is_some() || self.slot_filter.is_some())
                            && widgets::chip(ui, "清除筛选", false, true)
                        {
                            clear_all = true;
                        }
                    } else {
                        if widgets::chip(
                            ui,
                            &format!("全部{cat_name}"),
                            active_tier.is_none(),
                            true,
                        ) {
                            new_filter = Some(None);
                        }
                        for (t, label) in &tiers {
                            if widgets::chip(ui, label, active_tier == Some(*t), false) {
                                new_filter = Some(Some(*t));
                            }
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        widgets::plain_tag(ui, "每页 24 ▾");
                        widgets::plain_tag(ui, "排序：稀有度 ▾");
                        ui.add_space(4.0);
                        let count_txt = if is_legend
                            && self.legend_class.is_none()
                            && self.legend_slot.is_none()
                        {
                            "先选职业 / 部位".to_string()
                        } else {
                            format!("共 {} 条", self.entries.len())
                        };
                        ui.label(
                            RichText::new(count_txt).size(10.5).color(theme::DIM2),
                        );
                    });
                });
            });
        ui.painter().hline(
            ui.max_rect().x_range(),
            ui.cursor().top(),
            Stroke::new(1.0, theme::LINE),
        );
        ui.add_space(1.0);

        if let Some(f) = new_filter {
            if f != self.star_filter {
                self.star_filter = f;
                self.selected = 0;
                // 延迟到下一帧重载，避免在绘制中改列表
                self.pending_reload = true;
            }
        }
        if let Some(f) = new_legend_class {
            if f.as_deref() != self.legend_class.as_deref() {
                self.legend_class = f;
                self.selected = 0;
                self.pending_reload = true;
            }
        }
        if let Some(f) = new_legend_slot {
            if f.as_deref() != self.legend_slot.as_deref() {
                self.legend_slot = f;
                self.selected = 0;
                self.pending_reload = true;
            }
        }
        if clear_all {
            self.set_filter = None;
            self.slot_filter = None;
            self.legend_class = None;
            self.legend_slot = None;
            self.selected = 0;
            self.pending_reload = true;
        }
    }

    // ---------------- 右侧详情 ----------------
    fn detail(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("detail")
            .exact_width(372.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x0d, 0x0a, 0x07))
                    .stroke(Stroke::new(1.0, theme::LINE)),
            )
            .show(ctx, |ui| {
                let entry = self.entries.get(self.selected).cloned();
                let Some(e) = entry else {
                    ui.add_space(20.0);
                    ui.label(RichText::new("没有可显示的条目").color(theme::DIM));
                    return;
                };

                // 头部：藏宝阁的详情头是「大图标 + 名字（等级/品质色）」+ 副标题
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x0f, 0x0c, 0x08))
                    .inner_margin(egui::Margin::symmetric(13, 11))
                    .stroke(Stroke::new(1.0, theme::LINE))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            widgets::portrait(ui, &e, 62.0);
                            ui.add_space(10.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&e.name)
                                        .size(15.0)
                                        .strong()
                                        .color(title_color(&e)),
                                );
                                ui.add_space(3.0);
                                if e.stars > 0 {
                                    ui.label(
                                        RichText::new(format!("★ ×{}", e.stars))
                                            .size(9.5)
                                            .color(Color32::from_rgb(0xff, 0xd4, 0x79)),
                                    );
                                }
                                ui.label(
                                    RichText::new(&e.subtitle)
                                        .size(10.0)
                                        .color(theme::DIM2),
                                );
                            });
                        });
                    });

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::NONE
                            .inner_margin(egui::Margin::symmetric(13, 11))
                            .show(ui, |ui| {
                                // 属性
                                if e.category == "gem" {
                                    gem_detail(ui, &e);
                                } else if e.category == "rune" {
                                    rune_detail(ui, &e);
                                } else {
                                    widgets::sect_title(ui, "属性数值", Some("基础值 · 60 级"));
                                    egui::Frame::NONE
                                        .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
                                        .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
                                        .corner_radius(CornerRadius::same(5))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            for s in &e.stats {
                                                widgets::stat_row(ui, s);
                                            }
                                        });
                                    ui.add_space(11.0);
                                }

                                // 套装效果
                                if !e.bonuses.is_empty() {
                                    widgets::sect_title(
                                        ui,
                                        "套装效果",
                                        Some(&format!(
                                            "{} 件套 · {} 档",
                                            e.set_pieces,
                                            e.bonuses.len()
                                        )),
                                    );
                                    for b in &e.bonuses {
                                        widgets::bonus_row(ui, b);
                                    }
                                    ui.add_space(11.0);
                                }

                                // 说明
                                // 绿装条目的 desc 就是 2/4/6 档效果的拼接，与上面重复，
                                // 只在没有套装效果时（其它分类）才显示。
                                // 宝石的 desc 已在上面「词条」区展示，这里显示轶事文本。
                                if e.category == "gem" {
                                    if !e.legend.is_empty() {
                                        widgets::sect_title(ui, "说明", None);
                                        ui.label(
                                            RichText::new(&e.legend)
                                                .size(10.5)
                                                .italics()
                                                .color(theme::DIM2),
                                        );
                                        ui.add_space(11.0);
                                    }
                                } else if e.bonuses.is_empty() && !e.desc.is_empty() {
                                    widgets::sect_title(ui, "说明", None);
                                    ui.label(
                                        RichText::new(&e.desc).size(11.0).color(theme::DIM),
                                    );
                                    ui.add_space(11.0);
                                }

                                // 获取
                                if !e.source.is_empty() {
                                    widgets::sect_title(ui, "获取途径", None);
                                    widgets::source_row(ui, &e.source);
                                    ui.add_space(11.0);
                                }

                                // 标签
                                if !e.tags.is_empty() {
                                    widgets::sect_title(ui, "标签", None);
                                    ui.horizontal_wrapped(|ui| {
                                        for t in &e.tags {
                                            widgets::tag(ui, t);
                                        }
                                    });
                                }
                                ui.add_space(16.0);
                            });
                    });
            });
    }
}

impl eframe::App for CodexApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.pending_reload {
            self.pending_reload = false;
            self.reload(ctx);
        }
        // 启动后静默探一次更新（只读清单，不下载），有新版本才弹窗。
        self.updater.maybe_check_on_start();
        self.updater.poll(ctx);
        self.top_bar(ctx);
        self.status_bar(ctx);
        // k139：删掉「登录藏宝阁」弹窗 —— 全应用只有 Page::Login 一个登录入口。
        crate::update::window(&mut self.updater, ctx);
        // 兜底门禁（k139）：「图鉴」是唯一公开页。
        // 左侧导航已按登录态过滤，这里再挡一次 —— 覆盖 `--page=assets` 这类启动参数
        // 或登录会话中途失效的情况，避免把受限页直接渲染出来。
        if self.login.session.is_none()
            && !matches!(self.page, Page::Codex | Page::Login)
        {
            self.page = Page::Login;
        }
        match self.page {
            Page::Loadout => {
                // 搭配页不需要左侧分类导航和右侧详情，全宽铺开更好读
                self.loadout_page(ctx);
            }
            Page::Assets => {
                assets::show(&mut self.assets, ctx, self.login.session.as_ref());
            }
            Page::DummyGround => {
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::NONE
                            .fill(theme::BG)
                            .inner_margin(egui::Margin::same(12)),
                    )
                    .show(ctx, |ui| {
                        // k139ï¼æ¨æ¡©è®­ç»åºä¹ç¨è¯¥è§è²ççå®å±æ§
                        self.sync_ground_panel();
                        self.ground.ui(ui);
                    });
            }
            Page::Calc => {
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::NONE
                            .fill(theme::BG)
                            .inner_margin(egui::Margin::same(12)),
                    )
                    .show(ctx, |ui| {
                        // k139ï¼ç»å½åç¨è¯¥è§è²ççå®å±æ§å¡« Panelï¼
                        // 换角色或重新登录后会自动跟着变。
                        self.sync_calc_panel();
                        self.calc.ui(ui);
                    });
            }
            Page::Login => {
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::NONE
                            .fill(theme::BG)
                            .inner_margin(egui::Margin::same(12)),
                    )
                    .show(ctx, |ui| {
                        self.login.ui(ui);
                        if let Some(s) = &self.login.session {
                            self.status = format!("已登录：{}", s.summary());
                        }
                    });
            }
            Page::Player => {
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::NONE
                            .fill(theme::BG)
                            .inner_margin(egui::Margin::same(12)),
                    )
                    .show(ctx, |ui| {
                        // 未登录时不显示玩家数据，直接引导去登录页。
                        let bound = match (&self.login.session, &self.login.data) {
                            (Some(s), Some(d)) => s.matches(d),
                            _ => false,
                        };
                        if bound {
                            let s = self.login.session.clone().unwrap();
                            let d = self.login.data.clone().unwrap();
                            self.player.ui(ui, &d, &s);
                        } else {
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgb(0x1a, 0x16, 0x13))
                                .stroke(egui::Stroke::new(1.0, theme::LINE))
                                .corner_radius(egui::CornerRadius::same(7))
                                .inner_margin(egui::Margin::same(16))
                                .show(ui, |ui| {
                                    ui.add_space(10.0);
                                    ui.label(
                                        egui::RichText::new("还没有绑定玩家")
                                            .size(15.0)
                                            .strong()
                                            .color(theme::GOLD2),
                                    );
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new(
                                            "去「登录」页绑定本机抓取到的玩家数据。",
                                        )
                                        .size(11.0)
                                        .color(theme::DIM),
                                    );
                                    ui.add_space(10.0);
                                    if ui
                                        .add_sized(
                                            [140.0, 28.0],
                                            egui::Button::new(
                                                egui::RichText::new("前往登录")
                                                    .size(12.0)
                                                    .color(egui::Color32::from_rgb(
                                                        0x14, 0x0f, 0x08,
                                                    )),
                                            )
                                            .fill(theme::GOLD),
                                        )
                                        .clicked()
                                    {
                                        self.page = Page::Login;
                                    }
                                    ui.add_space(10.0);
                                });
                        }
                    });
            }
            Page::Codex => {
                self.nav(ctx);
                if self.show_gem_upgrade {
                    self.gem_upgrade_page(ctx);
                } else {
                    self.detail(ctx);
                    self.main_area(ctx);
                }
            }
        }
    }
}

/// 符文右侧详情（k245）。
///
/// # 这里放的是**符文自己的**属性
///
/// 旧版（k222 起）把「业火 / 地裂 / 震颤 / 戒律 / 屏障 / 破坏」6 系列
/// 和「灾厄洗炼 / 鉴定词条池」14 条挂在符文下 —— 用户连续指出三次：
/// 那些是**洗炼石**体系的内容（UI[52135]「使用洗炼石…出现一条突破属性」），
/// 与符文无关。已全部移除。
///
/// 符文真实属性来自客户端 `data.inventory_innate_data` 里
/// `innateTypes == [2]` 的那一池（`data/rune_attrs.json`）：
/// 固定 1 条「本装备的基础属性」+ 随机 3 条。
/// 玩家实测符文「瑞【32】」的 4 条属性 4/4 命中该池，已在自检里固化为断言。
fn rune_detail(ui: &mut egui::Ui, e: &Entry) {
    let attrs = crate::data::rune_attrs::get();

    // ① 固定词条：每条符文鉴定后**必有**这一条。
    widgets::sect_title(ui, "符文属性", Some("鉴定产出"));
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(9, 7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if attrs.fixed_template.is_empty() {
                ui.label(
                    RichText::new("未读到符文属性数据（data/rune_attrs.json）")
                        .size(10.0)
                        .color(theme::DIM2),
                );
            } else {
                widgets::kv_row(
                    ui,
                    &format!("固定 · {}", e.name),
                    &attrs.fixed_template,
                    theme::GOLD2,
                    true,
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new("每条符文鉴定后都会带这一条，数值按装备基础属性换算。")
                        .size(9.5)
                        .color(theme::DIM2),
                );
            }
        });
    ui.add_space(11.0);

    // ② 随机词条池：符文鉴定真正抽的那一池。
    if !attrs.random_pool.is_empty() {
        widgets::sect_title(
            ui,
            "鉴定随机词条池",
            Some(&format!("共 {} 条", attrs.random_pool.len())),
        );
        egui::Frame::NONE
            .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
            .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
            .corner_radius(CornerRadius::same(5))
            .inner_margin(egui::Margin::symmetric(9, 7))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(
                        "鉴定后除固定词条外，再从下面这一池里随机抽 3 条（实测样本为 3 条）。\n\
                         {值} 是数值占位，实际数值由服务端按品质/等级算。",
                    )
                    .size(9.5)
                    .color(theme::DIM2),
                );
                ui.add_space(4.0);
                egui::ScrollArea::vertical()
                    .max_height(260.0)
                    .id_salt("rune_attr_pool_scroll")
                    .show(ui, |ui| {
                        for t in &attrs.random_pool {
                            ui.label(
                                RichText::new(format!("· {t}")).size(9.8).color(theme::TEXT),
                            );
                        }
                    });
            });
        ui.add_space(8.0);
    } else {
        widgets::sect_title(ui, "魔法属性", Some("鉴定随机产出"));
        widgets::empty_hint(
            ui,
            &format!(
                "该符文没有固定属性：拿到后需「鉴定」，\n\
                 随机获得 1 条「本装备的基础属性」+ 若干条随机词条。",
            ),
        );
        ui.add_space(11.0);
    }

    // ③ 实测样本：用玩家自己的截图数据自证，避免再被当成「编的」。
    if !attrs.sample_lines.is_empty() {
        widgets::sect_title(ui, "实测样本", Some(&attrs.sample_rune));
        egui::Frame::NONE
            .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
            .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
            .corner_radius(CornerRadius::same(5))
            .inner_margin(egui::Margin::symmetric(9, 7))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for line in &attrs.sample_lines {
                    ui.label(RichText::new(format!("· {line}")).size(10.0).color(theme::TEXT));
                }
                ui.add_space(3.0);
                ui.label(
                    RichText::new(
                        "以上是玩家游戏内实测到的 4 条，全部落在此池内 ——\n\
                         这也是判定「这才是符文属性」的依据。",
                    )
                    .size(9.5)
                    .color(theme::DIM2),
                );
            });
        ui.add_space(11.0);
    }

    // ④ 机制说明：为什么客户端给不出「某符文 = 某几条固定属性」。
    widgets::sect_title(ui, "获取方式", None);
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(9, 7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(
                    "镶嵌：只有传奇装备可以镶嵌，可自由更换拆卸。\n\
                     鉴定：符文鉴定后获得魔法属性；符文中的突破属性会随机\n\
                     覆盖装备上已有的突破属性。\n\
                     抽中哪几条由服务端随机决定，客户端只保存词条池，\n\
                     不保存「符文 N → 固定属性」的对应关系。",
                )
                .size(9.8)
                .color(theme::DIM),
            );
        });
    ui.add_space(11.0);

    // ⑤ 已解出的属性数值（将来若补充数据，这里自动显示）。
    if !e.stats.is_empty() {
        widgets::sect_title(ui, "属性数值", None);
        egui::Frame::NONE
            .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
            .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
            .corner_radius(CornerRadius::same(5))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for s in &e.stats {
                    widgets::stat_row(ui, s);
                }
            });
        ui.add_space(11.0);
    }
}

/// 传奇宝石右侧详情：词条文本 + 魔法属性等级表 + 档位信息。
///
/// 升级材料不在这里 —— 它每颗宝石都一样，统一在「宝石升级」页。
fn gem_detail(ui: &mut egui::Ui, e: &Entry) {
    // 词条（当前等级 = 1 级）
    widgets::sect_title(ui, "传奇词条", Some("1 级"));
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(9, 7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(&e.desc)
                    .size(11.0)
                    .color(Color32::from_rgb(0xa4, 0xd3, 0xb2)),
            );
        });
    ui.add_space(11.0);

    // 档位 / 等级上限 / 镶嵌限制
    widgets::sect_title(ui, "宝石属性", None);
    egui::Frame::NONE
        .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)))
        .corner_radius(CornerRadius::same(5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::kv_row(ui, "宝石档位", &e.subtitle.replace("传奇宝石 · ", ""), theme::GOLD2, true);
            widgets::kv_row(ui, "初始星级", &format!("{} 星", e.stars), theme::VALUE, false);
            widgets::kv_row(ui, "等级上限", "10 级", theme::VALUE, false);
            widgets::kv_row(ui, "宝石类型", "传奇宝石", theme::VALUE, false);
        });
    ui.add_space(11.0);

    // 魔法属性等级：1~10 级逐级数值，10 级高亮
    if !e.level_values.is_empty() {
        widgets::sect_title(
            ui,
            "魔法属性等级",
            Some(&format!("最高 {} 级", e.level_values.len())),
        );
        widgets::gem_level_table(
            ui,
            &e.level_label,
            &e.level_values,
            &e.level_values2,
            Some(10),
        );
        ui.add_space(11.0);
    }

    // 10 级额外效果
    if !e.effect10.is_empty() && e.effect10 != e.desc {
        widgets::sect_title(ui, "满级(10级)效果", None);
        egui::Frame::NONE
            .fill(Color32::from_rgb(0x14, 0x10, 0x1a))
            .stroke(Stroke::new(1.0, Color32::from_rgb(0x3a, 0x2c, 0x52)))
            .corner_radius(CornerRadius::same(5))
            .inner_margin(egui::Margin::symmetric(9, 7))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(&e.effect10)
                        .size(10.5)
                        .color(Color32::from_rgb(0xc3, 0xad, 0xea)),
                );
            });
        ui.add_space(11.0);
    }

    // 指向独立升级页的提示
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("升级材料与规则见左侧「宝石升级」页")
                .size(9.5)
                .color(theme::DIM2),
        );
    });
    ui.add_space(11.0);
}

/// 独立的「宝石升级」说明页：占满中栏 + 右栏，取代图鉴列表与条目详情。
///
/// 这样升级材料只在这里出现一次，83 颗宝石的卡片/详情都不再重复。
impl CodexApp {
    fn gem_upgrade_page(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::BG))
            .show(ctx, |ui| {
                let up = self.gem_upgrade.clone();

                // ---- 页头 ----
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0x10, 0x0d, 0x09))
                    .inner_margin(egui::Margin::symmetric(18, 12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("◆")
                                    .size(15.0)
                                    .color(theme::GOLD),
                            );
                            ui.label(
                                RichText::new("传奇宝石 · 升级说明")
                                    .size(15.0)
                                    .strong()
                                    .color(theme::GOLD2),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!(
                                    "满级 {} 级 · 三档成长上限",
                                    up.max_level
                                ))
                                .size(10.5)
                                .color(theme::DIM2),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if widgets::chip(ui, "返回图鉴", false, false) {
                                    self.show_gem_upgrade = false;
                                }
                            });
                        });
                    });
                ui.painter().hline(
                    ui.max_rect().x_range(),
                    ui.cursor().top(),
                    Stroke::new(1.0, theme::LINE),
                );

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::NONE
                            .inner_margin(egui::Margin::symmetric(18, 14))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());

                                // ---- 三档消耗总览 ----
                                widgets::sect_title(
                                    ui,
                                    "三档满级消耗",
                                    Some("从 0 级练到 10 级"),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    for (i, t) in up.tiers.iter().enumerate() {
                                        self.tier_card(ui, t, i);
                                        ui.add_space(10.0);
                                    }
                                });
                                ui.add_space(14.0);

                                // ---- 能量换算 ----
                                widgets::sect_title(ui, "宝石能量换算", None);
                                egui::Frame::NONE
                                    .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
                                    .stroke(Stroke::new(
                                        1.0,
                                        Color32::from_rgb(0x22, 0x1b, 0x13),
                                    ))
                                    .corner_radius(CornerRadius::same(5))
                                    .inner_margin(egui::Margin::symmetric(11, 9))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal_wrapped(|ui| {
                                            for (star, energy) in &up.energy_value {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{star} 宝石 = {energy} 能量"
                                                    ))
                                                    .size(11.0)
                                                    .color(theme::VALUE),
                                                );
                                                ui.add_space(16.0);
                                            }
                                        });
                                        ui.add_space(3.0);
                                        ui.label(
                                            RichText::new(
                                                "消耗同名传奇宝石时，它自带的这份能量会一并计入；消耗任意其它传奇宝石只有能量。",
                                            )
                                            .size(10.0)
                                            .color(theme::DIM2),
                                        );
                                    });
                                ui.add_space(14.0);

                                // ---- 逐级消耗 ----
                                widgets::sect_title(ui, "逐级升级消耗", None);
                                ui.horizontal_wrapped(|ui| {
                                    for (i, t) in up.tiers.iter().enumerate() {
                                        let on = self.upgrade_tier == i;
                                        let label = format!("{}（{}★）", t.short, t.star_hi);
                                        if widgets::chip(ui, &label, on, false) {
                                            self.upgrade_tier = i;
                                        }
                                    }
                                });
                                ui.add_space(7.0);

                                if let Some(t) = up.tiers.get(self.upgrade_tier) {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · 适用最高星级 {} 的传奇宝石 · 满级共需本体 {} 颗 / 能量 {}",
                                                t.name, t.star_hi, t.total_copies, t.total_energy
                                            ))
                                            .size(10.5)
                                            .color(theme::DIM),
                                        );
                                    });
                                    ui.add_space(5.0);
                                    widgets::upgrade_table(ui, &t.levels, theme::GOLD2);
                                }
                                ui.add_space(14.0);

                                // ---- 规则原文 ----
                                widgets::sect_title(ui, "升级规则", Some("客户端原文"));
                                egui::Frame::NONE
                                    .fill(Color32::from_rgb(0x11, 0x0e, 0x09))
                                    .stroke(Stroke::new(
                                        1.0,
                                        Color32::from_rgb(0x22, 0x1b, 0x13),
                                    ))
                                    .corner_radius(CornerRadius::same(5))
                                    .inner_margin(egui::Margin::symmetric(11, 9))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        for r in &up.rules {
                                            ui.label(
                                                RichText::new(&r.group)
                                                    .size(10.5)
                                                    .strong()
                                                    .color(theme::GOLD),
                                            );
                                            ui.add_space(2.0);
                                            for it in &r.items {
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new("·")
                                                            .size(10.5)
                                                            .color(theme::DIM2),
                                                    );
                                                    ui.label(
                                                        RichText::new(it)
                                                            .size(10.5)
                                                            .color(theme::DIM),
                                                    );
                                                });
                                            }
                                            ui.add_space(7.0);
                                        }
                                    });
                                ui.add_space(18.0);
                            });
                    });
            });
    }

    /// 三档总览里的一张卡；点中即切换当前档位。
    fn tier_card(&mut self, ui: &mut egui::Ui, t: &data::UpgradeTier, idx: usize) {
        let on = self.upgrade_tier == idx;
        let w = 232.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 96.0), Sense::click());
        let p = ui.painter();
        let fill = if on {
            Color32::from_rgb(0x1e, 0x17, 0x0e)
        } else {
            Color32::from_rgb(0x13, 0x0f, 0x0a)
        };
        p.rect_filled(rect, CornerRadius::same(6), fill);
        p.rect_stroke(rect,
            CornerRadius::same(6),
            Stroke::new(
                1.0,
                if on {
                    theme::GOLD
                } else {
                    Color32::from_rgb(0x28, 0x20, 0x16)
                },
            ), egui::StrokeKind::Inside,);
        p.text(
            egui::pos2(rect.left() + 11.0, rect.top() + 15.0),
            egui::Align2::LEFT_CENTER,
            format!("{} ★", t.short),
            FontId::proportional(12.5),
            if on { theme::GOLD2 } else { theme::TEXT },
        );
        p.text(
            egui::pos2(rect.right() - 11.0, rect.top() + 15.0),
            egui::Align2::RIGHT_CENTER,
            format!("最高 {} 星", t.star_hi),
            FontId::proportional(9.5),
            theme::DIM2,
        );
        p.hline(
            (rect.left() + 11.0)..=(rect.right() - 11.0),
            rect.top() + 27.0,
            Stroke::new(1.0, Color32::from_rgb(0x22, 0x1b, 0x13)),
        );
        let rows = [
            ("满级需本体", format!("{} 颗", t.total_copies)),
            ("满级需能量", t.total_energy.to_string()),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            let y = rect.top() + 43.0 + i as f32 * 19.0;
            p.text(
                egui::pos2(rect.left() + 11.0, y),
                egui::Align2::LEFT_CENTER,
                *k,
                FontId::proportional(10.5),
                Color32::from_rgb(0x85, 0x7a, 0x64),
            );
            p.text(
                egui::pos2(rect.right() - 11.0, y),
                egui::Align2::RIGHT_CENTER,
                v,
                FontId::proportional(11.0),
                theme::GOLD2,
            );
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            self.upgrade_tier = idx;
        }
    }
}

/// 详情页标题配色：藏宝阁按品质上色（橙装橙、套装绿、宝石按星级）。
fn title_color(e: &Entry) -> Color32 {
    match e.category.as_str() {
        "legend" => Color32::from_rgb(0xfe, 0x9a, 0x39),
        "set" => Color32::from_rgb(0x8f, 0xdc, 0xa4),
        "gem" => match e.stars {
            5 => Color32::from_rgb(0xff, 0xc8, 0x66),
            4 => Color32::from_rgb(0xc3, 0xad, 0xea),
            3 => Color32::from_rgb(0x8f, 0xc8, 0xff),
            _ => Color32::from_rgb(0xf0, 0x9a, 0x9a),
        },
        "rune" => {
            if e.subtitle.contains("金色") {
                Color32::from_rgb(0xf2, 0xc0, 0x7a)
            } else if e.subtitle.contains("蓝色") {
                Color32::from_rgb(0x9f, 0xdc, 0xec)
            } else {
                Color32::from_rgb(0xd8, 0xd2, 0xc4)
            }
        }
        "pet" => Color32::from_rgb(0xc3, 0xad, 0xea),
        _ => Color32::from_rgb(0xf2, 0xe6, 0xce),
    }
}

/// 给条目绑定真实图标纹理（职业 + 部位匹配；无匹配则用同职业/任意一张）。
fn bind_icons(entries: &mut [Entry], cache: &mut icons::IconCache, ctx: &egui::Context) {
    if cache.is_empty() {
        return;
    }
    // 1) 数据库里已指定图标的（宝石、精确匹配过的装备）直接加载，不参与猜测。
    let mut need_guess = Vec::new();
    for (i, e) in entries.iter_mut().enumerate() {
        if e.icon_file.is_empty() {
            need_guess.push(i);
            continue;
        }
        let f = e.icon_file.clone();
        e.icon_tex = cache.get(ctx, &f).cloned();
    }

    // 2) 其余条目按职业 + 部位关键词挑选；只在装备/外观素材池里挑，
    //    挑不到就留空，由 draw_icon 画稀有度渐变 + 字形占位。
    let pick_src: Vec<(usize, Option<String>)> = need_guess
        .into_iter()
        .map(|i| {
            let e = &entries[i];
            let hint = e.subtitle.split(" · ").nth(1).unwrap_or("").to_string();
            let cls = e.class_code().to_string();
            let f = icons::pick_icon(&cache.guess_names, &cls, &hint).map(|s| s.to_string());
            (i, f)
        })
        .collect();

    for (i, f) in pick_src {
        if let Some(file) = f {
            entries[i].icon_tex = cache.get(ctx, &file).cloned();
            entries[i].icon_file = file;
        }
    }
}

/// 旧的全猜测逻辑，保留备查（当前未调用）。
#[allow(dead_code)]
fn bind_icons_legacy(entries: &mut [Entry], cache: &mut icons::IconCache, ctx: &egui::Context) {
    if cache.is_empty() {
        return;
    }
    // 预先算出每条的候选文件名，避免反复借用 names 与 cache 冲突。
    let picks: Vec<(usize, Option<String>)> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let hint = e
                .subtitle
                .split(" · ")
                .nth(1)
                .unwrap_or("")
                .to_string();
            let cls = e.class_code();
            let f = icons::pick_icon(&cache.guess_names, cls, &hint).map(|s| s.to_string());
            (i, f)
        })
        .collect();

    for (i, f) in picks {
        if let Some(file) = f {
            let tex = cache.get(ctx, &file).cloned();
            entries[i].icon_file = file;
            entries[i].icon_tex = tex;
        }
    }
}
