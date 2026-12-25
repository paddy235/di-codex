use std::sync::OnceLock;

/// 符文鉴定属性池（k245）。
///
/// 数据来源：`di-re/out/rune_identify_attrs.json`
/// （再上游是客户端 `data.inventory_innate_data`，`innateTypes == [2]`）。
///
/// # 为什么不是「业火/地裂/震颤…」
///
/// 那 6 个系列是**灾厄装备洗炼**的突破属性系列（UI[52135] 原文：
/// 「使用洗炼石，从所有系列的突破属性中，等概率随机出现一条突破属性」），
/// 属于洗炼石体系，**与符文无关**。
///
/// 符文的真实属性来自另一条链路：玩家实测符文「瑞【32】」鉴定后显示 4 条
/// （`+10.0%本装备的基础属性` / `普攻6.0%…` / `普攻伤害提高4.5%` /
/// `对控制类状态下的敌人伤害提高5.0%`），4 条**全部命中**本池，
/// 已交叉验证本池即符文鉴定属性池。
///
/// 结构：固定 1 条「本装备的基础属性」+ 随机若干条（实测样本 3 条）；
/// 抽中哪几条由服务端随机，客户端只保存池子。
#[derive(Debug, Clone, Default)]
pub struct RuneAttrs {
    /// 固定词条模板（占位符 `{值}`）。
    pub fixed_template: String,
    /// 随机词条模板。
    pub random_pool: Vec<String>,
    /// 玩家实测样本（符文名 + 4 行属性原文）。
    pub sample_rune: String,
    pub sample_lines: Vec<String>,
}

fn load() -> Option<RuneAttrs> {
    let path = candidate_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let fixed_template = v
        .get("fixedTemplate")
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string();
    let random_pool = v
        .get("randomPool")
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let sample = v.get("observedSample");
    let sample_rune = sample
        .and_then(|s| s.get("rune"))
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string();
    let sample_lines = sample
        .and_then(|s| s.get("lines"))
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if random_pool.is_empty() {
        return None;
    }
    Some(RuneAttrs {
        fixed_template,
        random_pool,
        sample_rune,
        sample_lines,
    })
}

fn candidate_path() -> Option<std::path::PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        let mut p = exe;
        p.pop();
        v.push(p.join("data").join("rune_attrs.json"));
    }
    v.push(std::path::PathBuf::from("data").join("rune_attrs.json"));
    v.push(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("data")
            .join("rune_attrs.json"),
    );
    v.into_iter().find(|p| p.exists())
}

/// 符文鉴定属性（首次调用读 `data/rune_attrs.json`，之后走缓存）。
///
/// 读不到时返回空结构 —— 界面会退化成中性说明，不会崩。
pub fn get() -> &'static RuneAttrs {
    static CACHE: OnceLock<RuneAttrs> = OnceLock::new();
    CACHE.get_or_init(|| load().unwrap_or_default())
}

/// 数据是否可用（用于界面判断「显示真实池子」还是「显示中性说明」）。
pub fn available() -> bool {
    !get().random_pool.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_loads_from_repo_data() {
        // 用 CARGO_MANIFEST_DIR 兜底路径，保证 cargo test / cargo run 都能读到。
        let a = get();
        assert!(!a.random_pool.is_empty(), "rune_attrs.json 应该能读出来");
        assert!(
            a.fixed_template.contains("本装备的基础属性"),
            "固定词条应为本装备的基础属性，实际 {:?}",
            a.fixed_template
        );
        // 实测样本 4 条必须都能在池子里对上（k245 的核心证据）
        for line in &a.sample_lines {
            let hit = line.contains("本装备的基础属性")
                || a.random_pool.iter().any(|t| {
                    // 「普攻伤害提高4.5%」↔「普攻伤害提高{值}%」：去掉数字后比对前缀
                    let head: String = line
                        .chars()
                        .take_while(|c| !c.is_ascii_digit())
                        .collect();
                    !head.is_empty() && t.starts_with(head.trim_end_matches('+'))
                });
            assert!(hit, "实测行 {line:?} 在池子里找不到对应模板");
        }
    }

    #[test]
    fn pool_has_no_refine_series_words() {
        // 业火/地裂/震颤/戒律/屏障/破坏 属于洗炼石体系，绝不能出现在符文池里
        let a = get();
        for w in ["业火", "地裂", "震颤", "戒律", "屏障", "破坏"] {
            assert!(
                !a.random_pool.iter().any(|t| t.contains(w)),
                "符文池里不该出现洗炼体系系列名 {w}"
            );
        }
    }
}
