use std::sync::OnceLock;

/// 常见突破属性池（客户端里条数最多的一批，覆盖玩家日常能见到的绝大多数词条）。
///
/// 首次调用读 `data/rune_affix_pools.json`，之后走缓存。
pub fn common_pool() -> &'static [String] {
    static CACHE: OnceLock<Vec<String>> = OnceLock::new();
    CACHE.get_or_init(|| load().unwrap_or_default())
}

fn load() -> Option<Vec<String>> {
    let path = candidate_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
    // 取「池 2」——它是 14 条的大池，界面上先给这批最直观
    let ids = v
        .get("pools")?
        .get("2")?
        .get("ids")?
        .as_array()?;
    let texts = v.get("texts")?;
    let mut out = Vec::new();
    for id in ids {
        let k = id.as_str().map(|s| s.to_string()).or_else(|| id.as_i64().map(|n| n.to_string()))?;
        if let Some(t) = texts.get(&k).and_then(|x| x.as_str()) {
            if !t.is_empty() {
                out.push(t.to_string());
            }
        }
    }
    Some(out)
}

fn candidate_path() -> Option<std::path::PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let mut p = exe;
        p.pop();
        v.push(p.join("data").join("rune_affix_pools.json"));
    }
    v.push(std::path::PathBuf::from("data").join("rune_affix_pools.json"));
    v.into_iter().find(|p| p.exists())
}
