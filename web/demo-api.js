// 木桩测试 · 对外 API（供 AI / 自动化调用）
//
// 契约见 docs/api-contract.yaml
//
// 设计原则：
//   1. 所有函数都返回 Promise，便于异步 Agent 调用
//   2. 不依赖 UI 状态，直接操作模型层
//   3. 结果结构稳定，字段名固定，便于 LLM 解析
//   4. 自带校验，非法输入返回 {ok:false, error}
'use strict';

// 桥接：demo.js 里的状态与数据
// 注意：不能再用 const S / DATA，会与 demo.js 顶层声明冲突。
// 全部通过 window 访问。
const apiState = () => window.DEMO_STATE;
const apiData = () => window.DEMO_DATA;
const apiDummy = () => window.DEMO_DUMMY;

const APIVersion = '1.0.0';

// ---------- 工具 ----------
const ok = (data) => ({ ok: true, data });
const err = (msg) => ({ ok: false, error: String(msg) });

function clamp(v, lo, hi) {
  return Math.max(lo, Math.min(hi, v));
}

function num(v, def = 0) {
  const n = Number(v);
  return Number.isFinite(n) ? n : def;
}

// ---------- 状态读取 ----------
function getState() {
  const p = apiState().panel;
  const gearAcc = window.DI_GEAR ? window.DI_GEAR.aggregateCultivation() : null;
  return {
    version: APIVersion,
    panel: {
      dmg: p.dmg, a: p.a, m: p.m,
      cr: p.cr, cd: p.cd,
      armor: p.armor, rend: p.rend,
    },
    career: apiState().career,
    enabledSkills: Array.from(apiState().enabled),
    dummy: apiState().dummy,
    duration: apiState().duration,
    gear: window.DI_GEAR ? JSON.parse(JSON.stringify(window.DI_GEAR.C)) : null,
    gearSummary: gearAcc ? {
      hurtA: gearAcc.hurtA,
      critRate: gearAcc.critRate,
      critHurt: gearAcc.critHurt,
      armor: gearAcc.armor,
      haste: gearAcc.haste,
      cdr: gearAcc.cdr,
      detail: (gearAcc.detail || []).slice(0, 50),
    } : null,
    lastResult: apiState().lastResult,
  };
}

// ---------- 配置写入 ----------
function setPanel(patch) {
  if (!patch || typeof patch !== 'object') return err('patch 必须是对象');
  const p = apiState().panel;
  if (patch.dmg !== undefined) p.dmg = clamp(num(patch.dmg, p.dmg), 0, 1e9);
  if (patch.a !== undefined) p.a = clamp(num(patch.a, p.a), -1, 100);
  if (patch.m !== undefined) p.m = clamp(num(patch.m, p.m), -1, 100);
  if (patch.cr !== undefined) p.cr = clamp(num(patch.cr, p.cr), 0, 1);
  if (patch.cd !== undefined) p.cd = clamp(num(patch.cd, p.cd), 0, 10);
  if (patch.armor !== undefined) p.armor = clamp(num(patch.armor, p.armor), 0, 1e7);
  if (patch.rend !== undefined) p.rend = clamp(num(patch.rend, p.rend), 0, 1e7);
  syncPanelToUI();
  return ok(getState().panel);
}

function setCareer(career, skills) {
  const c = parseInt(career, 10);
  if (!apiData()[c]) return err(`职业 ${career} 不存在（可用 1..6）`);
  apiState().career = c;
  const list = apiData()[c].skills || [];
  if (Array.isArray(skills)) {
    const valid = new Set(list.map(s => s.id));
    apiState().enabled = new Set(skills.filter(x => valid.has(x)));
    if (apiState().enabled.size === 0) {
      apiState().enabled = new Set(list.map(s => s.id));
    }
  } else {
    apiState().enabled = new Set(list.map(s => s.id));
  }
  if (window.buildCareers) window.buildCareers();
  if (window.buildSkills) window.buildSkills();
  if (window.updateCounts) window.updateCounts();
  return ok({ career: apiState().career, enabledSkills: Array.from(apiState().enabled) });
}

function setDummy(d) {
  if (!apiDummy()[d]) return err(`木桩 ${d} 不存在（normal|boss）`);
  apiState().dummy = d;
  if (window.buildDummies) window.buildDummies();
  if (window.drawStage) window.drawStage();
  return ok({ dummy: d });
}

function setDuration(sec) {
  const n = parseInt(sec, 10);
  if (![30, 60, 90, 120].includes(n)) {
    return err('时长必须是 30/60/90/120');
  }
  apiState().duration = n;
  // 同步 UI 按钮
  document.querySelectorAll('.tbtn').forEach(b => {
    b.classList.toggle('on', +b.dataset.t === n);
  });
  return ok({ duration: n });
}

// ---------- 养成 ----------
function setGear(cfg) {
  if (!window.DI_GEAR) return err('养成模块未加载');
  if (!cfg || typeof cfg !== 'object') return err('cfg 必须是对象');
  const G = window.DI_GEAR.C;

  if (Array.isArray(cfg.legendGems)) {
    cfg.legendGems.forEach((g, i) => {
      if (i >= 8) return;
      G.legendGems[i] = {
        gemId: parseInt(g.gemId, 10) || 0,
        level: clamp(parseInt(g.level, 10) || 1, 1, 10),
        star: clamp(parseInt(g.star, 10) || 1, 1, 5),
      };
    });
  }
  if (Array.isArray(cfg.normalGems)) {
    cfg.normalGems.forEach((g, i) => {
      if (i >= G.normalGems.length) return;
      G.normalGems[i].level = clamp(parseInt(g.level, 10) || 1, 1, 10);
      if (g.color) G.normalGems[i].color = clamp(parseInt(g.color, 10) || 1, 1, 6);
    });
  }
  if (Array.isArray(cfg.runes)) {
    cfg.runes.forEach((r, i) => {
      if (i >= G.runes.length) return;
      G.runes[i].runeId = parseInt(r.runeId, 10) || 0;
      G.runes[i].level = clamp(parseInt(r.level, 10) || 1, 1, 10);
    });
  }
  if (Array.isArray(cfg.enchants)) {
    cfg.enchants.forEach((e, i) => {
      if (i >= G.enchants.length) return;
      G.enchants[i].attrName = String(e.attrName || '');
      G.enchants[i].value = clamp(parseInt(e.value, 10) || 1, 1, 10);
    });
  }
  if (Array.isArray(cfg.reforge)) {
    cfg.reforge.forEach((r, i) => {
      if (i >= G.reforge.length) return;
      G.reforge[i].attrName = String(r.attrName || '');
      G.reforge[i].value = clamp(parseInt(r.value, 10) || 1, 1, 10);
    });
  }
  if (window.refreshAllGear) window.refreshAllGear();
  else if (window.updateGearSummary) window.updateGearSummary();

  return ok(getState().gearSummary);
}

// 点路径修改：如 "gear.legendGems[0].level"
function patchByPath(path, value) {
  if (!path || typeof path !== 'string') return err('path 必须是字符串');
  const parts = [];
  path.split('.').forEach(seg => {
    const m = seg.match(/^(\w+)((\[\d+\])*)$/);
    if (!m) { parts.push(seg); return; }
    parts.push(m[1]);
    (m[2].match(/\d+/g) || []).forEach(i => parts.push(Number(i)));
  });

  // 根
  let root;
  const first = parts[0];
  if (first === 'gear') root = window.DI_GEAR.C;
  else if (first === 'panel') root = apiState().panel;
  else return err(`不支持的根：${first}（gear|panel）`);

  let cur = root;
  for (let i = 1; i < parts.length - 1; i++) {
    if (cur == null) return err(`路径中断于 ${parts[i]}`);
    cur = cur[parts[i]];
  }
  const last = parts[parts.length - 1];
  if (cur == null || !(last in cur) && !Array.isArray(cur)) {
    // 允许给数组元素赋值
  }
  cur[last] = value;

  if (first === 'gear' && window.refreshAllGear) window.refreshAllGear();
  else if (first === 'gear' && window.updateGearSummary) window.updateGearSummary();
  else syncPanelToUI();
  return ok({ path, value, panel: apiState().panel });
}

// ---------- 运行 ----------
function buildResult() {
  // 用当前配置跑 full duration（不受动画影响）
  const full = simulate(apiState().duration, { summonBoost: true });
  const perSkill = {};
  const skillShare = {};
  for (const [name, dmg] of Object.entries(full.per || {})) {
    perSkill[name] = dmg;
    skillShare[name] = full.total > 0 ? dmg / full.total : 0;
  }
  const ach = (typeof achievement === 'function') ? achievement(full.dps) : null;
  const gearAcc = window.DI_GEAR ? window.DI_GEAR.aggregateCultivation() : null;
  return {
    total: full.total,
    dps: full.dps,
    dpm: full.dpm,
    durationSec: full.durationSec,
    perSkill,
    skillShare,
    achievement: ach ? { name: ach.name, need: ach.need, points: ach.points } : null,
    gearSummary: gearAcc ? {
      hurtA: gearAcc.hurtA, critRate: gearAcc.critRate,
      critHurt: gearAcc.critHurt, armor: gearAcc.armor,
      haste: gearAcc.haste, cdr: gearAcc.cdr,
    } : null,
    timestamp: new Date().toISOString(),
  };
}

function run(opts) {
  const o = opts || {};
  if (o.duration) {
    const r = setDuration(o.duration);
    if (!r.ok) return Promise.resolve(r);
  }
  // fast 默认 true：直接算，不播动画
  const fast = o.fast !== false;
  try {
    const res = buildResult();
    addHistory(res);
    if (!fast) {
      // 走完整动画流程
      return new Promise(resolve => {
        startTest();
        const wait = () => {
          if (!apiState().running) { resolve(ok(res)); }
          else setTimeout(wait, 100);
        };
        wait();
      });
    }
    // 刷新 UI 显示
    if (typeof showResult === 'function') {
      showResult({ total: res.total, dps: res.dps, dpm: res.dpm,
                   durationSec: res.durationSec, per: res.perSkill });
    }
    return Promise.resolve(ok(res));
  } catch (e) {
    return Promise.resolve(err(e && e.message || e));
  }
}

// ---------- 对比 ----------
function compare(cfgA, cfgB, duration) {
  const snapshot = getState();
  try {
    if (cfgA) applyPatch(cfgA);
    const ra = buildResult();
    if (cfgB) applyPatch(cfgB);
    const rb = buildResult();

    const deltaDpm = rb.dpm - ra.dpm;
    const deltaPct = ra.dpm > 0 ? deltaDpm / ra.dpm : 0;
    const winner = Math.abs(deltaPct) < 0.001 ? 'tie'
                 : (deltaDpm > 0 ? 'b' : 'a');

    addHistory(ra); addHistory(rb);
    return Promise.resolve(ok({
      a: ra, b: rb, deltaDpm, deltaPct, winner,
    }));
  } catch (e) {
    return Promise.resolve(err(e && e.message || e));
  } finally {
    // 还原
    try { restoreState(snapshot); } catch (e) { /* ignore */ }
  }
}

// ---------- 扫描 ----------
function sweep(path, values, duration) {
  if (!Array.isArray(values) || values.length === 0) {
    return Promise.resolve(err('values 必须是非空数组'));
  }
  const snapshot = getState();
  const points = [];
  try {
    const orig = readPath(path);
    for (const v of values) {
      patchByPath(path, v);
      const r = buildResult();
      points.push({ value: v, dpm: r.dpm, dps: r.dps });
    }
    readPath(path); // 保持
    patchByPath(path, orig);
    // 找最优点
    let best = points[0];
    for (const p of points) if (p.dpm > best.dpm) best = p;

    // 检测：如果所有点完全相同，说明扫的参数没生效（常见原因：槽位为空）
    const allSame = points.every(p => Math.abs(p.dpm - points[0].dpm) < 1e-6);
    const warn = allSame
      ? '所有取值结果相同 —— 该参数可能未生效（例如宝石槽为空 gemId=0）。' +
        '请先设置一个有效的 gemId / runeId / attrName。'
      : null;

    return Promise.resolve(ok({ path, points, best, warning: warn }));
  } catch (e) {
    return Promise.resolve(err(e && e.message || e));
  } finally {
    try { restoreState(snapshot); } catch (e) { /* ignore */ }
  }
}

function readPath(path) {
  const parts = path.split('.');
  let cur = parts[0] === 'gear' ? window.DI_GEAR.C
          : parts[0] === 'panel' ? apiState().panel : null;
  if (!cur) return undefined;
  for (let i = 1; i < parts.length; i++) {
    if (cur == null) return undefined;
    const m = parts[i].match(/^(\w+)((?:\[\d+\])*)$/);
    if (!m) { cur = cur[parts[i]]; continue; }
    cur = cur[m[1]];
    (m[2].match(/\d+/g) || []).forEach(i2 => {
      if (cur != null) cur = cur[Number(i2)];
    });
  }
  return cur;
}

// ---------- 状态应用/还原 ----------
function applyPatch(patch) {
  if (!patch) return;
  if (patch.panel) setPanel(patch.panel);
  if (patch.career !== undefined) setCareer(patch.career, patch.enabledSkills);
  if (patch.dummy) setDummy(patch.dummy);
  if (patch.duration) setDuration(patch.duration);
  if (patch.gear) setGear(patch.gear);
}

function restoreState(snap) {
  if (!snap) return;
  apiState().panel = { ...snap.panel };
  apiState().career = snap.career;
  apiState().dummy = snap.dummy;
  apiState().duration = snap.duration;
  apiState().enabled = new Set(snap.enabledSkills);
  if (snap.gear && window.DI_GEAR) {
    window.DI_GEAR.C.legendGems = snap.gear.legendGems;
    window.DI_GEAR.C.normalGems = snap.gear.normalGems;
    window.DI_GEAR.C.runes = snap.gear.runes;
    window.DI_GEAR.C.enchants = snap.gear.enchants;
    window.DI_GEAR.C.reforge = snap.gear.reforge;
    if (window.refreshAllGear) window.refreshAllGear();
  }
  syncPanelToUI();
  if (window.buildCareers) window.buildCareers();
  if (window.buildSkills) window.buildSkills();
  if (window.buildDummies) window.buildDummies();
}

function syncPanelToUI() {
  const map = [
    ['p_dmg', 'dmg'], ['p_a', 'a'], ['p_m', 'm'],
    ['p_cr', 'cr'], ['p_cd', 'cd'], ['p_ar', 'armor'], ['p_ra', 'rend'],
  ];
  for (const [id, key] of map) {
    const el = document.getElementById(id);
    if (!el) continue;
    let v = apiState().panel[key];
    if (['a', 'm', 'cr', 'cd'].includes(key)) v = v * 100;
    el.value = v;
    el.dispatchEvent(new Event('input'));
  }
}

// ---------- 历史 ----------
const HISTORY = [];
const HISTORY_MAX = 200;

function addHistory(r) {
  HISTORY.push({
    ...r,
    config: {
      career: apiState().career, dummy: apiState().dummy, duration: apiState().duration,
      panel: { ...S.panel },
      gearHash: JSON.stringify(window.DI_GEAR ? window.DI_GEAR.C : {}).length,
    },
  });
  if (HISTORY.length > HISTORY_MAX) HISTORY.shift();
}

function getHistory(limit) {
  const n = clamp(parseInt(limit, 10) || 20, 1, HISTORY_MAX);
  return HISTORY.slice(-n);
}

// ---------- 持久化（跨 CLI 调用保留配置）----------
const LS_KEY = 'di_dummy_apistate_v1';

function saveToLocal() {
  try {
    const snap = getState();
    localStorage.setItem(LS_KEY, JSON.stringify(snap));
    return ok({ saved: true });
  } catch (e) {
    return err(e && e.message || e);
  }
}

function loadFromLocal() {
  try {
    const raw = localStorage.getItem(LS_KEY);
    if (!raw) return ok({ loaded: false, reason: '无已保存状态' });
    const snap = JSON.parse(raw);
    restoreState(snap);
    return ok({ loaded: true });
  } catch (e) {
    return err(e && e.message || e);
  }
}

// ---------- 导出 / 导入 ----------
function exportBundle() {
  return {
    version: APIVersion,
    exportedAt: new Date().toISOString(),
    state: getState(),
    history: getHistory(50),
  };
}

function importBundle(b) {
  if (!b || typeof b !== 'object') return err('bundle 无效');
  try {
    if (b.state) restoreState(b.state);
    if (Array.isArray(b.history)) {
      HISTORY.length = 0;
      b.history.slice(-HISTORY_MAX).forEach(h => HISTORY.push(h));
    }
    return ok({ imported: true });
  } catch (e) {
    return err(e && e.message || e);
  }
}

// ---------- AI 钩子 ----------
// 外部注册：window.DI_SUGGESTER = async (result) => ({suggestion, steps})
async function suggest(lastResult) {
  const fn = window.DI_SUGGESTER;
  if (typeof fn !== 'function') {
    return err('未注册 DI_SUGGESTER（外部大模型适配器）');
  }
  try {
    const r = await fn(lastResult || (HISTORY[HISTORY.length - 1] || null));
    return ok(r);
  } catch (e) {
    return err(e && e.message || e);
  }
}

// ---------- 注册 ----------
window.DI_API = {
  version: APIVersion,
  // 读
  getState,
  getHistory,
  exportBundle,
  // 写
  setPanel, setCareer, setDummy, setDuration, setGear, patchByPath,
  // 跑
  run, compare, sweep,
  // 导入导出
  importBundle,
  // 持久化
  saveToLocal, loadFromLocal,
  // AI
  suggest,
  // 常量
  DUMMY: () => DUMMY,
  CAREERS: () => DATA,
  CULT_DATA: () => window.DI_CULT,
};
