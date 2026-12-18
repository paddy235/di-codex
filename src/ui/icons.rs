//! 真实游戏图标加载。
//!
//! 图标从客户端资源里提取（BC7 解码 + 图集切图），落在 exe 同级 `assets/icons/`。
//! 文件名保留游戏内的语义名（如 `gui_img_crusader_tui_s05_002.png`），
//! 启动时按需加载成 egui 纹理并缓存。

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::path::PathBuf;

/// 图标根目录（其下按类别分 `icons/`、`gems2/` 等子目录）。
/// 查找顺序：exe 同级 assets → 当前工作目录 assets → 源码目录 assets。
fn assets_root() -> Option<PathBuf> {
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
    let c = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if c.is_dir() {
        return Some(c);
    }
    None
}

/// 所有参与查找的图标子目录（按优先级）。
pub fn icon_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(root) = assets_root() {
        for sub in ["icons", "gems2", "classface", "runes", "setgear", "legendgear", "legendarygems_named"] {
            let d = root.join(sub);
            if d.is_dir() {
                out.push(d);
            }
        }
    }
    out
}

/// 藏宝阁风格资源：`assets/cbg/<子目录>/<文件名>`。
///
/// 这些图的**目录名有语义**（外框在 `others/`、货币在 `prop/`、宠物在 `pet/`），
/// 而且不同子目录可能出现同名文件，所以索引键保留「子目录/文件名」。
pub fn cbg_dirs() -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    if let Some(root) = assets_root() {
        let cbg = root.join("cbg");
        if cbg.is_dir() {
            if let Ok(rd) = std::fs::read_dir(&cbg) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        if let Some(n) = p.file_name().and_then(|s| s.to_str()) {
                            let key = n.to_string();
                            out.push((p.clone(), key));
                        }
                    }
                }
            }
        }
    }
    out
}

/// 已加载的图标纹理缓存（按文件名）。
#[derive(Default)]
pub struct IconCache {
    map: HashMap<String, Option<TextureHandle>>,
    dirs: Vec<PathBuf>,
    /// 全部可用文件名，供随机分配 / 匹配用。
    pub names: Vec<String>,
    /// 文件名 → 所在目录，避免每次探测。
    locate: HashMap<String, PathBuf>,
    /// 藏宝阁资源：键是「子目录/文件名」，与 `names` 分开，避免污染图鉴的图标猜测。
    pub cbg_names: Vec<String>,
    cbg_locate: HashMap<String, PathBuf>,
}

impl IconCache {
    pub fn new() -> Self {
        let dirs = icon_dirs();
        let mut names = Vec::new();
        let mut locate = HashMap::new();
        for d in &dirs {
            if let Ok(rd) = std::fs::read_dir(d) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.extension().and_then(|s| s.to_str()) == Some("png") {
                        if let Some(n) = p.file_name().and_then(|s| s.to_str()) {
                            names.push(n.to_string());
                            locate.insert(n.to_string(), d.clone());
                        }
                    }
                }
            }
        }
        names.sort();
        names.dedup();

        // 藏宝阁资源（含子目录语义），键为 "子目录/文件名"
        let mut cbg_names = Vec::new();
        let mut cbg_locate = HashMap::new();
        for (dir, sub) in cbg_dirs() {
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.extension().and_then(|s| s.to_str()) != Some("png") {
                        continue;
                    }
                    let Some(n) = p.file_name().and_then(|s| s.to_str()) else {
                        continue;
                    };
                    let key = if sub.is_empty() {
                        n.to_string()
                    } else {
                        format!("{sub}/{n}")
                    };
                    cbg_names.push(key.clone());
                    cbg_locate.insert(key, dir.clone());
                }
            }
        }
        cbg_names.sort();

        Self {
            map: HashMap::new(),
            dirs,
            names,
            locate,
            cbg_names,
            cbg_locate,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// 藏宝阁资源是否可用（决定资产页是否画真图）。
    pub fn has_cbg(&self) -> bool {
        !self.cbg_names.is_empty()
    }

    /// 取纹理；首次访问时从磁盘解码。
    pub fn get(&mut self, ctx: &egui::Context, file: &str) -> Option<&TextureHandle> {
        if !self.map.contains_key(file) {
            let loaded = self.load(ctx, file);
            self.map.insert(file.to_string(), loaded);
        }
        self.map.get(file).and_then(|v| v.as_ref())
    }

    fn load(&self, ctx: &egui::Context, file: &str) -> Option<TextureHandle> {
        // 藏宝阁资源用「子目录/文件名」做键，先查它（带 `/` 的键只可能来自这里）
        let path = if let Some(d) = self.cbg_locate.get(file) {
            d.join(file.split('/').last().unwrap_or(file))
        } else if let Some(d) = self.locate.get(file) {
            d.join(file)
        } else {
            // 回退：逐个目录探测
            self.dirs.iter().map(|d| d.join(file)).find(|p| p.is_file())?
        };
        let img = image::open(&path).ok()?.to_rgba8();
        let (w, h) = img.dimensions();
        let pixels = img.into_raw();
        let ci = ColorImage {
            size: [w as usize, h as usize],
            pixels: pixels
                .chunks_exact(4)
                .map(|c| egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]))
                .collect(),
            ..Default::default()
        };
        Some(ctx.load_texture(file, ci, TextureOptions::LINEAR))
    }
}

/// 按关键词给条目挑一个合适的图标（职业 + 部位）。
/// 找不到精确匹配时退化为同职业，再退化为任意一张。
pub fn pick_icon<'a>(names: &'a [String], class_code: &str, hint: &str) -> Option<&'a str> {
    let cls = match class_code {
        "barb" => "barbarian",
        "wiz" => "sorceress",
        "monk" => "monk",
        "dh" => "demonhunter",
        "necro" => "necromancer",
        "crus" => "crusader",
        _ => "",
    };
    let slot = match hint {
        "头盔" | "头部" => "tou",
        "胸甲" | "胸部" => "jianjia",
        "腿甲" | "腿部" => "tui",
        "手套" | "手部" => "shoutao",
        "战靴" | "脚部" => "xie",
        "肩甲" | "肩部" => "",
        "戒指" => "",
        "项链" => "",
        "主手" => "danshoujian",
        "副手" => "dun",
        _ => "",
    };

    let has = |n: &str, kw: &str| n.to_lowercase().contains(kw);

    // 1) 职业 + 部位
    if !cls.is_empty() && !slot.is_empty() {
        if let Some(n) = names
            .iter()
            .find(|n| has(n, cls) && has(n, slot))
            .map(|s| s.as_str())
        {
            return Some(n);
        }
    }
    // 2) 职业
    if !cls.is_empty() {
        if let Some(n) = names.iter().find(|n| has(n, cls)).map(|s| s.as_str()) {
            return Some(n);
        }
    }
    // 3) 任意
    names.first().map(|s| s.as_str())
}
