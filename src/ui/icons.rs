//! 真实游戏图标加载。
//!
//! 图标从客户端资源里提取（BC7 解码 + 图集切图），落在 exe 同级 `assets/icons/`。
//! 文件名保留游戏内的语义名（如 `gui_img_crusader_tui_s05_002.png`），
//! 启动时按需加载成 egui 纹理并缓存。

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::path::PathBuf;

/// 图标目录：exe 同级 assets/icons，其次源码目录。
pub fn icons_dir() -> Option<PathBuf> {
    let mut exe = std::env::current_exe().ok()?;
    exe.pop();
    let a = exe.join("assets").join("icons");
    if a.is_dir() {
        return Some(a);
    }
    if let Ok(cwd) = std::env::current_dir() {
        let b = cwd.join("assets").join("icons");
        if b.is_dir() {
            return Some(b);
        }
    }
    let c = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("icons");
    if c.is_dir() {
        return Some(c);
    }
    None
}

/// 已加载的图标纹理缓存（按文件名）。
#[derive(Default)]
pub struct IconCache {
    map: HashMap<String, Option<TextureHandle>>,
    dir: Option<PathBuf>,
    /// 全部可用文件名，供随机分配 / 匹配用。
    pub names: Vec<String>,
}

impl IconCache {
    pub fn new() -> Self {
        let dir = icons_dir();
        let mut names = Vec::new();
        if let Some(d) = &dir {
            if let Ok(rd) = std::fs::read_dir(d) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.extension().and_then(|s| s.to_str()) == Some("png") {
                        if let Some(n) = p.file_name().and_then(|s| s.to_str()) {
                            names.push(n.to_string());
                        }
                    }
                }
            }
        }
        names.sort();
        Self {
            map: HashMap::new(),
            dir,
            names,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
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
        let dir = self.dir.as_ref()?;
        let path = dir.join(file);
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
