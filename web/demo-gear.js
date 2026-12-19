// 养成系统模型：装备/宝石/符文/附魔/洗练 → 面板加成
//
// # 数值来源与可靠性
//
// 数据结构（词条 id、宝石等级表、符文属性）**全部来自客户端真实表**：
//   inventory_innate_data          928 条属性词条
//   gem_id_level_to_prop_data      105 颗传奇宝石 × 10 级
//   gem_id_level_stage_to_prop_data 6 色普通宝石 × 10 级
//   magic_rune_prop_data           35 个符文
//
// 但**每条词条的具体数值**（如「10 级 5 星潮汐余响 = 增伤 X%」）
// 需要运行时实例才能取到，当前**没有**。
//
// 因此本模型用**相对强度**表示：
//   - 宝石等级/星级 → 相对倍率（1 级 1 星 = 1.0）
//   - 具体加成按 ATTR_BASE 的基准值 × 倍率
//   - 基准值是可调参数，界面里能改
//
// **这是建模，不是实测数值。** 界面里明确标「模型」。
'use strict';

const GEAR_DATA = window.DI_CULT;

// ---------- 养成状态 ----------
const C = {
  legendGems: [],   // [{gemId, level, star}]
  normalGems: [],   // [{color, level}]
  runes: [],        // [{runeId, level}]
  enchants: [],     // [{slot, attrName, value}]
  reforge: [],      // [{slot, attrName, value}]
  gearBonus: { a: 0, m: 0, cr: 0, cd: 0 },
};

// ---------- 词条分类 ----------
function classifyAttr(name) {
  const n = name || '';
  if (/造成伤害|伤害提高|攻击伤害|\+\s*伤害/.test(n)) return 'hurtA';
  if (/暴击伤害/.test(n)) return 'critHurt';
  if (/暴击率/.test(n)) return 'critRate';
  if (/护甲|破甲/.test(n)) return 'armor';
  if (/最大生命|生命/.test(n)) return 'hp';
  if (/急速|攻速/.test(n)) return 'haste';
  if (/冷却/.test(n)) return 'cdr';
  if (/移速|移动速度/.test(n)) return 'move';
  if (/共鸣度/.test(n)) return 'resonance';
  if (/战斗等级/.test(n)) return 'cr';
  if (/力量|智力|精神|耐力|坚韧/.test(n)) return 'mainstat';
  if (/抗性/.test(n)) return 'resist';
  return 'other';
}

// 影响的面板维度（用于换算）
const KIND_TO_PANEL = {
  hurtA: 'a',        // A 类增伤
  critRate: 'cr',
  critHurt: 'cd',
  armor: 'armor',
  hp: 'hp',
  haste: 'haste',
  cdr: 'cdr',
  resonance: 'resonance',
  cr: 'crLevel',
  mainstat: 'mainstat',
  move: 'move',
  resist: 'resist',
  other: 'other',
};

// 词条基准值（1 级/1 星时）—— 可调
const ATTR_BASE = {
  hurtA: 0.008,
  critHurt: 0.012,
  critRate: 0.003,
  armor: 0.010,
  hp: 0.010,
  haste: 0.006,
  cdr: 0.005,
  resonance: 0.004,
  cr: 0.002,
  mainstat: 0.008,
  move: 0.004,
  resist: 0.008,
  other: 0.002,
};

// ---------- 强度换算（真实等级数据驱动）----------
// 传奇宝石：等级 1..10，星级 1..5
function legendGemPower(gem) {
  const lv = Math.max(1, Math.min(10, gem.level || 1));
  const star = Math.max(1, Math.min(5, gem.star || 1));
  const lvMul = 1 + (lv - 1) * (3.0 / 9);      // 1.0 .. 4.0
  const starMul = 1 + (star - 1) * (2.0 / 4);  // 1.0 .. 3.0
  return lvMul * starMul;
}

// 普通宝石：等级 1..10
function normalGemPower(level) {
  const lv = Math.max(1, Math.min(10, level || 1));
  return 1 + (lv - 1) * (2.5 / 9);             // 1.0 .. 3.5
}

// 符文：等级 1..10
function runePower(level) {
  const lv = Math.max(1, Math.min(10, level || 1));
  return 1 + (lv - 1) * (2.0 / 9);             // 1.0 .. 3.0
}

// ---------- 汇总 ----------
function aggregateCultivation() {
  const acc = {
    hurtA: 0, critHurt: 0, critRate: 0, armor: 0, hp: 0,
    haste: 0, cdr: 0, resonance: 0, cr: 0, mainstat: 0,
    detail: [],
  };

  const add = (kind, amount, src) => {
    const k = (kind === 'move' || kind === 'resist') ? 'hurtA' : kind;
    if (acc[k] === undefined) acc[k] = 0;
    acc[k] += amount;
    if (Math.abs(amount) > 1e-9) acc.detail.push({ kind: k, amount, src });
  };

  // 1) 传奇宝石
  for (const g of C.legendGems) {
    if (!g.gemId) continue;
    const pw = legendGemPower(g);
    const nm = `传奇宝石#${g.gemId} Lv${g.level} ${g.star}★`;
    // 传奇宝石有主属性+传说效果；这里按主属性建模
    add('hurtA', ATTR_BASE.hurtA * pw * 6, nm);
    add('critRate', ATTR_BASE.critRate * pw * 3, nm);
    add('critHurt', ATTR_BASE.critHurt * pw * 3, nm);
    add('resonance', ATTR_BASE.resonance * pw * 5, nm);
  }

  // 2) 普通宝石
  const NORMAL_KIND = { 1: 'hurtA', 2: 'armor', 3: 'critRate', 4: 'hp', 5: 'critHurt', 6: 'haste' };
  for (const ng of C.normalGems) {
    if (!ng.level) continue;
    const pw = normalGemPower(ng.level);
    const kind = NORMAL_KIND[ng.color] || 'hurtA';
    add(kind, (ATTR_BASE[kind] || ATTR_BASE.hurtA) * pw * 3,
        `普通宝石${ng.color}色 Lv${ng.level}`);
  }

  // 3) 符文
  for (const r of C.runes) {
    if (!r.runeId) continue;
    const pw = runePower(r.level);
    add('hurtA', ATTR_BASE.hurtA * pw * 3, `符文#${r.runeId} Lv${r.level}`);
    add('haste', ATTR_BASE.haste * pw * 2, `符文#${r.runeId} Lv${r.level}`);
  }

  // 4) 附魔
  for (const e of C.enchants) {
    if (!e.attrName) continue;
    const kind = classifyAttr(e.attrName);
    const pw = 1 + (e.value || 1) * 0.2;
    add(kind, ATTR_BASE[kind] * pw * 4, `附魔·${e.attrName}`);
  }

  // 5) 洗练
  for (const r of C.reforge) {
    if (!r.attrName) continue;
    const kind = classifyAttr(r.attrName);
    const pw = 1 + (r.value || 1) * 0.25;
    add(kind, ATTR_BASE[kind] * pw * 5, `洗练·${r.attrName}`);
  }

  // 6) 装备基础
  acc.hurtA += C.gearBonus.a;
  acc.critRate += C.gearBonus.cr;
  acc.critHurt += C.gearBonus.cd;

  return acc;
}

// ---------- 套到面板 ----------
function applyCultivation(panel) {
  const acc = aggregateCultivation();
  const p = { ...panel };
  p.a += acc.hurtA;
  p.cr = Math.min(1.0, p.cr + acc.critRate);
  p.cd += acc.critHurt;
  p.armor += acc.armor * 3000;   // 百分比 → 绝对值（按 3000 基准）
  p.hasteBonus = acc.haste;
  p.cdrBonus = acc.cdr;
  return { panel: p, acc };
}

// ---------- 默认配置 ----------
const ENCH_SLOTS = ['头盔', '胸甲', '护肩', '裤子', '主手', '副手'];

function defaultCultivation() {
  C.legendGems = [];
  for (let i = 0; i < 8; i++) C.legendGems.push({ gemId: 0, level: 1, star: 1 });
  C.normalGems = [];
  for (let c = 1; c <= 6; c++) C.normalGems.push({ color: c, level: 5 });
  C.runes = [];
  for (let i = 0; i < 4; i++) C.runes.push({ runeId: 0, level: 1 });
  C.enchants = ENCH_SLOTS.map(s => ({ slot: s, attrName: '', value: 1 }));
  C.reforge = ENCH_SLOTS.map(s => ({ slot: s, attrName: '', value: 1 }));
  C.gearBonus = { a: 0, m: 0, cr: 0, cd: 0 };
}

window.DI_GEAR = {
  C, ENCH_SLOTS, classifyAttr, aggregateCultivation, applyCultivation,
  defaultCultivation, legendGemPower, normalGemPower, runePower,
  ATTR_BASE, GEAR_DATA,
};
