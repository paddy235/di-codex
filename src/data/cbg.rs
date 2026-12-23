//! 从藏宝阁 CDN 拉「角色资产」真实数据。
//!
//! 两条链路（都不需要账号登录态）：
//!
//! 1. `equip_desc` —— 公开 CDN 上的静态 JSON，**整页资产的块结构都在这**
//!    ```text
//!    https://cbg-other-desc.res.netease.com/di/static/equipdesc/<ordersn>.json
//!    ```
//!    外层 `{"version","equip_desc"}`，`equip_desc` 是一个**被序列化过的 JSON 字符串**，
//!    再解一层得到 `{display_content:[{tab_name, contents:[block…]}]}`。
//!
//! 2. `get_equip_detail` —— 商品详情（角色名/职业/等级/头像/亮点），需要登录 cookie，
//!    所以只在内存里用调用方给的 Cookie 发一次；失败就退化成"只有资产、没有头部"。
//!
//! 网络请求**不走任何 TLS 库**：直接用系统自带的 `curl.exe`（Win10 1803+ 一定有），
//! 这样 exe 体积不变、也不用引入 rustls/openssl。

use super::assets::*;
use std::io::Write;
use std::process::{Command, Stdio};

/// 藏宝阁资源 CDN 前缀（页面里 `icon` 字段的 `/xxx/yyy.png` 前面拼这个）。
pub const RES_BASE: &str = "https://cbg-di.res.netease.com/game_res/";

/// 拉到的原始资产（还没跟本地图标对齐）。
pub struct Fetched {
    pub brief: RoleBrief,
    pub highlights: Vec<String>,
    pub tabs: Vec<AssetTab>,
    pub version: String,
}

/// 一次抓取的进度/错误。
pub type FetchResult = Result<Fetched, String>;

// ---------------------------------------------------------------------------
// curl
// ---------------------------------------------------------------------------

fn curl(args: &[&str]) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-s",
        "-L",
        "--max-time",
        "20",
        // 关掉进度条，避免污染 stdout
        "--no-progress-meter",
    ]);
    cmd.args(args);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let out = cmd.output().map_err(|e| format!("调用 curl 失败: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!(
            "curl 退出码 {:?}: {}",
            out.status.code(),
            if err.is_empty() { "无错误输出" } else { &err }
        ));
    }
    Ok(out.stdout)
}

fn curl_json(url: &str, cookie: Option<&str>) -> Result<serde_json::Value, String> {
    let mut args: Vec<String> = vec![
        "-H".into(),
        "accept: application/json, text/javascript, */*; q=0.01".into(),
        "-H".into(),
        "referer: https://di.cbg.163.com/".into(),
    ];
    if let Some(c) = cookie {
        args.push("-H".into());
        args.push(format!("cookie: {c}"));
    }
    args.push(url.into());
    let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let body = curl(&refs)?;
    let text = String::from_utf8_lossy(&body).to_string();
    serde_json::from_str(&text).map_err(|e| {
        format!(
            "JSON 解析失败: {e}（前 160 字节：{}）",
            text.chars().take(160).collect::<String>()
        )
    })
}

// ---------------------------------------------------------------------------
// HTML（pop-page / basic_card 的富文本）→ 可混色的 Detail
// ---------------------------------------------------------------------------

/// 藏宝阁的详情 HTML 只有这几种标签：`span`(带 color) / `br` / 纯文本。
/// 这里做一个极小的词法分析：按 `<` 切开，识别 `br` 与 `color:#xxxxxx`。
fn parse_html(html: &str) -> Vec<Seg> {
    let mut segs: Vec<Seg> = Vec::new();
    let mut color: Option<u32> = None;
    // 栈：进入 `<span style="color:...">` 时压一份当前色，`</span>` 时弹回。
    let mut stack: Vec<Option<u32>> = Vec::new();
    let mut cur = String::new();

    let flush = |cur: &mut String, segs: &mut Vec<Seg>, color: Option<u32>| {
        if cur.is_empty() {
            return;
        }
        let t = cur.replace("&nbsp;", " ").replace("&amp;", "&");
        segs.push(Seg::new(t, color));
        cur.clear();
    };

    let bytes = html.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            if let Some(end) = html[i..].find('>') {
                let tag = &html[i + 1..i + end];
                let low = tag.to_ascii_lowercase();
                if low.starts_with("br") {
                    flush(&mut cur, &mut segs, color);
                    // 换行显式记一个 \n
                    if let Some(last) = segs.last_mut() {
                        last.text.push('\n');
                    } else {
                        segs.push(Seg::new("\n", color));
                    }
                } else if low.starts_with("/span") {
                    flush(&mut cur, &mut segs, color);
                    color = stack.pop().flatten();
                } else if low.starts_with("span") {
                    flush(&mut cur, &mut segs, color);
                    stack.push(color);
                    if let Some(c) = extract_color(tag) {
                        color = Some(c);
                    }
                }
                i += end + 1;
                continue;
            }
        }
        // 普通字符（按 UTF-8 边界取一个 char）
        let ch_len = utf8_len(bytes[i]);
        let ch = &html[i..(i + ch_len).min(html.len())];
        cur.push_str(ch);
        i += ch_len;
    }
    flush(&mut cur, &mut segs, color);
    segs
}

fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else {
        4
    }
}

/// 从 `style="color:#fe9a39ff"` / `style="color:red"` 里取 `0xRRGGBB`。
fn extract_color(tag: &str) -> Option<u32> {
    let idx = tag.to_ascii_lowercase().find("color:")?;
    let rest = &tag[idx + 6..];
    let rest = rest.trim_start();
    if let Some(h) = rest.strip_prefix('#') {
        let hex: String = h.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        if hex.len() >= 6 {
            return u32::from_str_radix(&hex[..6], 16).ok();
        }
        if hex.len() == 3 {
            let mut s = String::new();
            for c in hex.chars() {
                s.push(c);
                s.push(c);
            }
            return u32::from_str_radix(&s, 16).ok();
        }
        return None;
    }
    // 具名色（藏宝阁只偶尔用）
    match rest
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_lowercase()
        .as_str()
    {
        "white" => Some(0xffffff),
        "red" => Some(0xff4d4d),
        "orange" => Some(0xfe9a39),
        "gold" => Some(0xc8a426),
        "green" => Some(0x47b31a),
        "gray" | "grey" => Some(0x988f8d),
        _ => None,
    }
}

/// 把一段 HTML 拆成若干「小节」：遇到以灰色（#988F8D）开头的段落，
/// 就把后面的内容归到"小节名"下面，方便详情页排版成「基础属性 / 魔法属性 / …」。
fn split_sections(segs: Vec<Seg>) -> Vec<Detail> {
    // 先按「整段文字里的换行」切成行，再按行首颜色判断是不是小节名
    let mut lines: Vec<Vec<Seg>> = Vec::new();
    let mut cur: Vec<Seg> = Vec::new();
    for s in segs {
        let mut buf = String::new();
        for ch in s.text.chars() {
            if ch == '\n' {
                if !buf.is_empty() {
                    cur.push(Seg::new(std::mem::take(&mut buf), s.rgb));
                }
                lines.push(std::mem::take(&mut cur));
            } else {
                buf.push(ch);
            }
        }
        if !buf.is_empty() {
            cur.push(Seg::new(buf, s.rgb));
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }

    let mut out: Vec<Detail> = Vec::new();
    for line in lines {
        let text: String = line.iter().map(|s| s.text.as_str()).collect();
        if text.trim().is_empty() {
            continue;
        }
        let first_rgb = line.iter().find(|s| !s.text.trim().is_empty()).and_then(|s| s.rgb);
        // 小节名判定：整行都很短、且首段是灰色系（藏宝阁给词条名用 #988F8D）
        let is_heading = text.chars().count() <= 10
            && first_rgb.map(|c| is_gray(c)).unwrap_or(false)
            && !text.contains('+')
            && !text.contains('%');
        if is_heading {
            out.push(Detail {
                label: text.trim().to_string(),
                segs: Vec::new(),
                color: 10, // 10 = 小节标题（UI 里画成一条分隔 + 灰标题）
            });
        } else if let Some(last) = out.last_mut() {
            if last.segs.is_empty() {
                last.segs = line;
                continue;
            }
            last.segs.push(Seg::new("\n", None));
            last.segs.extend(line);
        } else {
            out.push(Detail {
                label: String::new(),
                segs: line,
                color: 1,
            });
        }
    }
    out
}

fn is_gray(c: u32) -> bool {
    let r = (c >> 16) & 0xff;
    let g = (c >> 8) & 0xff;
    let b = c & 0xff;
    // #988F8D 这类：三通道接近、且不太亮
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    max - min < 26 && (30..=180).contains(&max)
}

// ---------------------------------------------------------------------------
// 解析 display_content
// ---------------------------------------------------------------------------

fn s(v: &serde_json::Value, k: &str) -> String {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

/// 资源路径 → 本地 `assets/cbg` 的键（`/prop/x.png` → `prop/x.png`）。
fn res_key(p: &str) -> String {
    p.trim_start_matches('/').replace("//", "/")
}

fn frame_of_rarity(src: &str) -> String {
    res_key(src)
}

fn parse_cell(v: &serde_json::Value) -> Cell {
    let label = s(v, "label");
    // 藏宝阁的 `sub_icons` 里**第一个是装备本体图**，后面才是宝石/符文角标。
    // （外框是 `src`，本体图在 sub_icons[0]，位置 `cc` 居中。）
    let mut icon = String::new();
    let mut subs = Vec::new();
    if let Some(arr) = v.get("sub_icons").and_then(|x| x.as_array()) {
        for (i, si) in arr.iter().enumerate() {
            let key = res_key(&s(si, "src"));
            if i == 0 {
                icon = key;
                continue;
            }
            let pos = match s(si, "pos").as_str() {
                "bl" => 2, // 左下
                "br" => 1, // 右下
                "tl" => 3, // 左上
                _ => 0,    // 底部居中
            };
            let w = si
                .get("style")
                .and_then(|x| x.get("width"))
                .and_then(|x| x.as_str())
                .filter(|w| !w.contains('%'))
                .and_then(|x| x.trim_end_matches("rem").parse::<f32>().ok())
                .unwrap_or(2.0);
            subs.push(SubIcon {
                icon: key,
                pos,
                rel: (w / 18.0).clamp(0.12, 0.24),
            });
        }
    }

    // pop-page 才是详情（basic_card 的 contents 是简要说明）
    let mut detail: Vec<Detail> = Vec::new();
    let mut sockets: Vec<Socket> = Vec::new();
    let pop = v.get("pop-page").or_else(|| v.get("pop_page"));
    if let Some(pop) = pop {
        if let Some(arr) = pop.get("contents").and_then(|x| x.as_array()) {
            for blk in arr {
                match blk.get("type").and_then(|x| x.as_str()) {
                    Some("text") => {
                        if let Some(html) = blk.get("html").and_then(|x| x.as_str()) {
                            detail.extend(split_sections(parse_html(html)));
                        } else if let Some(t) = blk.get("content").and_then(|x| x.as_str()) {
                            detail.push(Detail::new("", t, 1));
                        }
                    }
                    Some("basic_card") => {
                        // 精华这类：图 + 名称行 + 效果
                        if let Some(arr) = blk.get("contents").and_then(|x| x.as_array()) {
                            for t in arr {
                                let txt = t
                                    .get("content")
                                    .and_then(|x| x.as_str())
                                    .or_else(|| t.get("html").and_then(|x| x.as_str()))
                                    .unwrap_or("");
                                if txt.is_empty() {
                                    continue;
                                }
                                detail.extend(split_sections(parse_html(txt)));
                            }
                        }
                        if let Some(arr) = blk.get("sub_icons").and_then(|x| x.as_array()) {
                            for si in arr {
                                sockets.push(Socket {
                                    kind: "精华".into(),
                                    icon: res_key(&s(si, "src")),
                                    gem: String::new(),
                                });
                            }
                        }
                    }
                    Some("image") => {
                        let p = res_key(&s(blk, "content"));
                        if !p.is_empty() {
                            detail.push(Detail::segs_of("图片", &[(&format!("[{}]", p), None)]));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    // 详情里明确写了「镶孔类型：传奇 / 普通」的，补一个空槽示意
    let joined = detail
        .iter()
        .flat_map(|d| d.segs.iter().map(|s| s.text.clone()))
        .collect::<Vec<_>>()
        .join("");
    for kind in ["传奇", "普通"] {
        if joined.contains(&format!("镶孔类型：{kind}")) && !sockets.iter().any(|s| s.kind == kind)
        {
            sockets.push(Socket {
                kind: kind.into(),
                icon: String::new(),
                gem: String::new(),
            });
        }
    }

    // 标题：详情第一节通常是「名字 · 等级【星级】」，取它的第一段
    let title = detail
        .first()
        .and_then(|d| d.segs.first())
        .map(|s| s.text.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| label.clone());

    Cell {
        frame: frame_of_rarity(&s(v, "src")),
        label: label.clone(),
        icon,
        subs,
        detail,
        title,
        subtitle: String::new(),
        sockets,
    }
}

fn parse_icon_list(v: &serde_json::Value) -> Block {
    let cols = v.get("cols").and_then(|x| x.as_u64()).unwrap_or(4) as usize;
    let ratio = v.get("ratio").and_then(|x| x.as_i64()).unwrap_or(2);
    let items = v
        .get("contents")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().map(parse_cell).collect::<Vec<_>>())
        .unwrap_or_default();
    Block::Icons {
        items,
        cols,
        tall: ratio >= 2,
    }
}

fn parse_kv(v: &serde_json::Value) -> Block {
    let items = v
        .get("contents")
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .map(|kv| Kv {
                    label: s(kv, "label"),
                    value: s(kv, "value"),
                    icon: res_key(&s(kv, "icon")),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    // 藏宝阁的 kv-list 是「一行两列」，这里统一按两列铺
    Block::Kv { items, cols: 2 }
}

fn parse_blocks(contents: &[serde_json::Value]) -> Vec<Block> {
    let mut out = Vec::new();
    for b in contents {
        match b.get("type").and_then(|x| x.as_str()) {
            Some("title") => out.push(Block::Title(s(b, "content"))),
            Some("text") => {
                let txt = b
                    .get("content")
                    .and_then(|x| x.as_str())
                    .or_else(|| b.get("html").and_then(|x| x.as_str()))
                    .unwrap_or("");
                if !txt.is_empty() {
                    out.push(Block::Note(txt.replace("<br/>", " ")));
                }
            }
            Some("kv-list") => out.push(parse_kv(b)),
            Some("icon-list") => out.push(parse_icon_list(b)),
            Some("tabs") => {
                let subs = b
                    .get("contents")
                    .and_then(|x| x.as_array())
                    .map(|a| {
                        a.iter()
                            .map(|t| AssetTab {
                                name: s(t, "tab_name"),
                                blocks: parse_blocks(
                                    t.get("contents")
                                        .and_then(|x| x.as_array())
                                        .map(|v| v.as_slice())
                                        .unwrap_or(&[]),
                                ),
                            })
                            .collect::<Vec<_>>()
                })
                .unwrap_or_default();
                out.push(Block::Tabs(subs));
            }
            // 整块的大图（时装预览）先跳过，避免详情页里出现一串路径
            Some("image") => {}
            _ => {}
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 对外入口
// ---------------------------------------------------------------------------

/// 拉一个商品的资产。`cookie` 可为空（那就只有资产、没有头部摘要）。
pub fn fetch(server_id: &str, ordersn: &str, cookie: Option<&str>) -> FetchResult {
    if server_id.trim().is_empty() || ordersn.trim().is_empty() {
        return Err("请先填写区服 ID 与商品号（ordersn）".into());
    }
    let url = format!(
        "https://cbg-other-desc.res.netease.com/di/static/equipdesc/{}.json",
        ordersn.trim()
    );
    let root = curl_json(&url, None)?;
    let version = root
        .get("version")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let inner_text = root
        .get("equip_desc")
        .and_then(|x| x.as_str())
        .ok_or_else(|| "CDN 返回里没有 equip_desc 字段".to_string())?;
    let inner: serde_json::Value =
        serde_json::from_str(inner_text).map_err(|e| format!("equip_desc 二次解析失败: {e}"))?;

    let mut tabs: Vec<AssetTab> = Vec::new();
    if let Some(arr) = inner.get("display_content").and_then(|x| x.as_array()) {
        for t in arr {
            let name = s(t, "tab_name");
            let blocks = parse_blocks(
                t.get("contents")
                    .and_then(|x| x.as_array())
                    .map(|v| v.as_slice())
                    .unwrap_or(&[]),
            );
            if blocks.is_empty() {
                continue;
            }
            tabs.push(AssetTab { name, blocks });
        }
    }
    if tabs.is_empty() {
        return Err("equip_desc 里没有任何可展示的页签".into());
    }

    // ---- 头部摘要：优先从「角色总览」的 kv-list 里抠，不依赖商品接口 ----
    let mut brief = RoleBrief::default();
    if let Some(first) = tabs.first() {
        for b in &first.blocks {
            if let Block::Kv { items, .. } = b {
                for kv in items {
                    match kv.label.as_str() {
                        "职业" => brief.class_zh = kv.value.clone(),
                        l if l.starts_with("等级") => {
                            let v = kv.value.clone();
                            // 60(1791)
                            let (lv, pg) = v.split_once('(').unwrap_or((v.as_str(), "0"));
                            brief.level = lv.trim().parse().unwrap_or(0);
                            brief.paragon = pg
                                .trim_end_matches(')')
                                .trim()
                                .parse()
                                .unwrap_or(0);
                        }
                        "战斗等级" => brief.combat = kv.value.parse().unwrap_or(0),
                        "共鸣度" => brief.resonance = kv.value.parse().unwrap_or(0),
                        _ => {}
                    }
                }
            }
        }
    }
    brief.class_code = class_code_of_zh(&brief.class_zh);
    brief.name = String::new();

    // ---- 再尝试用商品接口补名字/头像/亮点（需要登录态，失败就算了）----
    let mut highlights = Vec::new();
    if let Some(c) = cookie {
        let body = format!(
            "serverid={server_id}&ordersn={ordersn}&h5_device=other&app_client=other&exclude_equip_desc=1"
        );
        let args = [
            "-X",
            "POST",
            "-H",
            "content-type: application/x-www-form-urlencoded; charset=UTF-8",
            "-H",
            "x-requested-with: XMLHttpRequest",
            "-H",
            &format!("cookie: {c}"),
            "--data",
            &body,
            "https://di.cbg.163.com/cgi/api/get_equip_detail?client_type=h5",
        ];
        if let Ok(raw) = curl(&args) {
            let text = String::from_utf8_lossy(&raw).to_string();
            if let Ok(d) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(e) = d.get("equip") {
                    brief.id = s(e, "game_ordersn");
                    brief.name = s(e, "format_equip_name");
                    if brief.name.is_empty() {
                        brief.name = s(e, "equip_name");
                    }
                    let head = s(e, "icon");
                    if !head.is_empty() {
                        brief.head_icon = format!("head/{}", head.rsplit('/').next().unwrap_or(""));
                    }
                    if let Some(arr) = e.get("highlights").and_then(|x| x.as_array()) {
                        highlights = arr
                            .iter()
                            .filter_map(|x| x.as_str().map(|s| s.to_string()))
                            .collect();
                    }
                    let fmt = s(e, "format_equip_name");
                    if !fmt.is_empty() {
                        brief.class_zh = fmt;
                        brief.class_code = class_code_of_zh(&brief.class_zh);
                    }
                    let sub = s(e, "subtitle");
                    if !sub.is_empty() && brief.level == 0 {
                        let (lv, pg) = sub.split_once('(').unwrap_or((sub.as_str(), "0"));
                        brief.level = lv.trim().parse().unwrap_or(0);
                        brief.paragon =
                            pg.trim_end_matches(')').trim().parse().unwrap_or(0);
                    }
                    if let Some(oi) = e.get("other_info") {
                        if let Some(a) = oi.get("basic_attrs").and_then(|x| x.as_array()) {
                            for v in a {
                                if let Some(t) = v.as_str() {
                                    if let Some(n) = t.strip_prefix("共鸣度:") {
                                        brief.resonance = n.parse().unwrap_or(brief.resonance);
                                    } else if let Some(n) = t.strip_prefix("战斗等级:") {
                                        brief.combat = n.parse().unwrap_or(brief.combat);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(Fetched {
        brief,
        highlights,
        tabs,
        version,
    })
}

/// 中文职业名 → 客户端代码（用于挑本地图标）。
pub fn class_code_of_zh(zh: &str) -> String {
    match zh {
        "野蛮人" => "barbarian",
        "魔法师" => "sorceress",
        "武僧" => "monk",
        "猎魔人" => "demonhunter",
        "死灵法师" => "necromancer",
        "圣教军" => "crusader",
        "狂骑士" => "bloodknight",
        "风暴使" => "tempest",
        "德鲁伊" => "druid",
        "术士" => "warlock",
        _ => "",
    }
    .to_string()
}

/// 用 `assets/cbg` 里已有的图，给真实数据的格子补一个"体面"的兜底图标：
/// CDN 上的图我们没下载时，仍能显示一个同部位的本地图，而不是空框。
pub fn localize_fallback(cell: &mut Cell, names: &Names) {
    // CDN 路径和本地 `assets/cbg` 目录结构一一对应（`prop/x.png`），
    // 已经有同名文件就直接用；没有才退回同部位的本地图。
    let has_local = |p: &str| -> bool {
        if p.is_empty() {
            return false;
        }
        names.cbg.iter().any(|k| k == p)
    };
    if !has_local(&cell.icon) {
        cell.icon.clear();
    }
    for s in cell.subs.iter_mut() {
        if !has_local(&s.icon) {
            s.icon.clear();
        }
    }
    for s in cell.sockets.iter_mut() {
        if !has_local(&s.icon) {
            s.icon.clear();
        }
    }
    if !has_local(&cell.frame) {
        cell.frame.clear();
    }

    if cell.icon.is_empty() {
        // 从标题里猜部位
        let t = format!("{}{}", cell.title, cell.label);
        let slot = if t.contains("头盔") {
            "head"
        } else if t.contains("肩") {
            "shoulder"
        } else if t.contains("胸甲") || t.contains("衣服") {
            "chest"
        } else if t.contains("腿") {
            "legs"
        } else if t.contains("主手") || t.contains("武器") {
            "mainhand"
        } else if t.contains("副手") {
            "offhand"
        } else {
            ""
        };
        if !slot.is_empty() {
            let mut got: Vec<&String> = names.gear.iter().filter(|n| n.contains(slot)).collect();
            got.sort();
            if let Some(f) = got.first() {
                cell.icon = (*f).clone();
            }
        }
    }
}

/// 把抓回来的资产整体落成本地可渲染形态（补兜底图标 + 详情兜底）。
pub fn localize(mut f: Fetched, names: &Names) -> RoleAssets {
    fn walk(blocks: &mut [Block], names: &Names) {
        for b in blocks {
            match b {
                Block::Icons { items, .. } => {
                    for c in items.iter_mut() {
                        localize_fallback(c, names);
                    }
                }
                Block::Tabs(tabs) => {
                    for t in tabs {
                        walk(&mut t.blocks, names);
                    }
                }
                _ => {}
            }
        }
    }
    for t in &mut f.tabs {
        walk(&mut t.blocks, names);
    }

    RoleAssets {
        brief: f.brief,
        highlights: f.highlights,
        tabs: f.tabs,
        footnote: format!(
            "数据来源：藏宝阁商品资产 CDN（版本 {}）。只读快照，非实时。",
            if f.version.is_empty() {
                "未知"
            } else {
                &f.version
            }
        ),
        source: "cbg".into(),
    }
}
