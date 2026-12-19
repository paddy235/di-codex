// 养成系统面板交互
'use strict';

const GEAR = window.DI_GEAR;
// 注意：demo-gear.js 里已有同名常量，这里换名避免重复声明
const GEAR_CULT_DATA = window.DI_CULT;

// 当前弹出的选择器状态
let picker = null;

function initGear() {
  GEAR.defaultCultivation();
  bindGearTabs();
  renderLegend();
  renderNormal();
  renderRune();
  renderEnch();
  renderReforge();
  updateGearSummary();
}

// ---------- 标签切换 ----------
function bindGearTabs() {
  document.querySelectorAll('.gtab').forEach(t => {
    t.onclick = () => {
      document.querySelectorAll('.gtab').forEach(x => x.classList.remove('on'));
      document.querySelectorAll('.gpane').forEach(x => x.classList.remove('on'));
      t.classList.add('on');
      const id = 'pane-' + t.dataset.g;
      const el = document.getElementById(id);
      if (el) el.classList.add('on');
    };
  });
}

// ---------- 传奇宝石 ----------
function renderLegend() {
  const el = document.getElementById('legend-grid');
  el.innerHTML = '';
  GEAR.C.legendGems.forEach((g, i) => {
    const div = document.createElement('div');
    div.className = 'gemcell' + (g.gemId ? ' set' : '');
    if (g.gemId) {
      div.innerHTML = `<div class="gi">◆</div>
        <div class="gl">#${g.gemId} Lv${g.level}</div>
        <div class="gs">${'★'.repeat(g.star)}</div>`;
    } else {
      div.innerHTML = `<div class="gi" style="-webkit-text-fill-color:#3a2e1c">＋</div>
        <div class="gl">空</div>`;
    }
    div.onclick = () => openLegendPicker(i);
    el.appendChild(div);
  });
}

function openLegendPicker(idx) {
  const gemIds = (GEAR_CULT_DATA.gems || []).map(g => g.id).filter(Boolean);
  const cur = GEAR.C.legendGems[idx];
  const overlay = document.createElement('div');
  overlay.style.cssText = `position:fixed;inset:0;background:rgba(0,0,0,.75);
    z-index:200;display:flex;align-items:center;justify-content:center;`;
  const card = document.createElement('div');
  card.style.cssText = `width:400px;max-height:70vh;overflow:auto;background:#1a140e;
    border:1px solid #6b5028;border-radius:6px;padding:14px;color:#c9b898;`;
  card.innerHTML = `<div style="font-size:12px;color:#e8c87a;letter-spacing:2px;
      margin-bottom:10px;">选择传奇宝石 · 槽 ${idx + 1}</div>
    <div style="font-size:9.5px;color:#7a6a52;margin-bottom:8px;">
      共 ${gemIds.length} 颗可选（数据来自客户端 gem_id_level_to_prop_data）</div>
    <div id="lg-pick" style="display:grid;grid-template-columns:repeat(6,1fr);gap:4px;"></div>
    <div style="margin-top:12px;display:flex;gap:8px;align-items:center;">
      <span style="font-size:10px;">等级</span>
      <input type="range" id="lg-lv" min="1" max="10" value="${cur.level}" style="flex:1;">
      <span id="lg-lv-v" style="font-size:10px;color:#c8963e;width:24px;">${cur.level}</span>
    </div>
    <div style="margin-top:8px;display:flex;gap:8px;align-items:center;">
      <span style="font-size:10px;">星级</span>
      <input type="range" id="lg-st" min="1" max="5" value="${cur.star}" style="flex:1;">
      <span id="lg-st-v" style="font-size:10px;color:#c8963e;width:24px;">${cur.star}</span>
    </div>
    <div style="margin-top:12px;display:flex;gap:8px;">
      <button id="lg-clear" style="flex:1;padding:6px;background:#2a1a0c;
        border:1px solid #4a3a24;color:#a89070;border-radius:3px;cursor:pointer;
        font-family:inherit;font-size:10px;">清空</button>
      <button id="lg-ok" style="flex:1;padding:6px;background:#4a2f14;
        border:1px solid #c8963e;color:#f0d090;border-radius:3px;cursor:pointer;
        font-family:inherit;font-size:10px;">确定</button>
    </div>`;

  let sel = cur.gemId || 0;
  let lv = cur.level || 1;
  let star = cur.star || 1;

  overlay.appendChild(card);
  document.body.appendChild(overlay);

  const grid = card.querySelector('#lg-pick');
  const drawGrid = () => {
    grid.innerHTML = '';
    gemIds.slice(0, 60).forEach(id => {
      const b = document.createElement('div');
      b.textContent = id;
      b.style.cssText = `padding:6px 2px;text-align:center;font-size:9px;cursor:pointer;
        border-radius:2px;border:1px solid ${sel === id ? '#c8963e' : '#2a2114'};
        background:${sel === id ? '#3a2610' : '#14100a'};
        color:${sel === id ? '#ffd76e' : '#8a7659'};`;
      b.onclick = () => { sel = id; drawGrid(); };
      grid.appendChild(b);
    });
  };
  drawGrid();

  card.querySelector('#lg-lv').oninput = e => {
    lv = +e.target.value;
    card.querySelector('#lg-lv-v').textContent = lv;
  };
  card.querySelector('#lg-st').oninput = e => {
    star = +e.target.value;
    card.querySelector('#lg-st-v').textContent = star;
  };
  card.querySelector('#lg-clear').onclick = () => {
    GEAR.C.legendGems[idx] = { gemId: 0, level: 1, star: 1 };
    document.body.removeChild(overlay);
    renderLegend(); updateGearSummary();
  };
  card.querySelector('#lg-ok').onclick = () => {
    GEAR.C.legendGems[idx] = { gemId: sel, level: lv, star };
    document.body.removeChild(overlay);
    renderLegend(); updateGearSummary();
  };
  overlay.onclick = e => {
    if (e.target === overlay) document.body.removeChild(overlay);
  };
}

// ---------- 普通宝石 ----------
function renderNormal() {
  const el = document.getElementById('normal-list');
  el.innerHTML = '';
  const COLORS = { 1: '红', 2: '蓝', 3: '黄', 4: '绿', 5: '紫', 6: '橙' };
  const KIND = { 1: '增伤', 2: '护甲', 3: '暴击率', 4: '生命', 5: '暴伤', 6: '急速' };
  GEAR.C.normalGems.forEach((ng, i) => {
    const row = document.createElement('div');
    row.className = 'arow';
    row.innerHTML = `<span class="slot">${COLORS[ng.color] || ng.color}色</span>
      <span style="flex:1;font-size:9px;color:#7a6a52;">${KIND[ng.color] || ''}</span>
      <input class="lv" type="number" min="1" max="10" value="${ng.level}">`;
    row.querySelector('.lv').onchange = e => {
      ng.level = Math.max(1, Math.min(10, +e.target.value || 1));
      e.target.value = ng.level;
      updateGearSummary();
    };
    el.appendChild(row);
  });
}

// ---------- 符文 ----------
function renderRune() {
  const el = document.getElementById('rune-list');
  el.innerHTML = '';
  const runeIds = (GEAR_CULT_DATA.runes || []).map(r => r.id);
  GEAR.C.runes.forEach((r, i) => {
    const row = document.createElement('div');
    row.className = 'arow';
    row.innerHTML = `<span class="slot">槽${i + 1}</span>
      <select>
        <option value="0">— 空 —</option>
        ${runeIds.map(id => `<option value="${id}"${r.runeId === id ? ' selected' : ''}>符文 #${id}</option>`).join('')}
      </select>
      <input class="lv" type="number" min="1" max="10" value="${r.level}">`;
    row.querySelector('select').onchange = e => {
      r.runeId = +e.target.value;
      updateGearSummary();
    };
    row.querySelector('.lv').onchange = e => {
      r.level = Math.max(1, Math.min(10, +e.target.value || 1));
      e.target.value = r.level;
      updateGearSummary();
    };
    el.appendChild(row);
  });
}

// ---------- 附魔 / 洗练 ----------
function attrOptions(selected) {
  const list = (GEAR_CULT_DATA.attrs || [])
    .filter(a => a.name && a.name.length >= 2)
    .slice(0, 60);
  return `<option value="">— 无 —</option>` +
    list.map(a => `<option value="${a.name}"${selected === a.name ? ' selected' : ''}>${a.name}</option>`).join('');
}

function renderEnch() {
  const el = document.getElementById('ench-list');
  el.innerHTML = '';
  GEAR.C.enchants.forEach((e, i) => {
    const row = document.createElement('div');
    row.className = 'arow';
    row.innerHTML = `<span class="slot">${e.slot}</span>
      <select>${attrOptions(e.attrName)}</select>
      <input class="lv" type="number" min="1" max="10" value="${e.value}" title="词条等级">`;
    row.querySelector('select').onchange = ev => {
      e.attrName = ev.target.value;
      updateGearSummary();
    };
    row.querySelector('.lv').onchange = ev => {
      e.value = Math.max(1, Math.min(10, +ev.target.value || 1));
      updateGearSummary();
    };
    el.appendChild(row);
  });
}

function renderReforge() {
  const el = document.getElementById('reforge-list');
  el.innerHTML = '';
  GEAR.C.reforge.forEach((r, i) => {
    const row = document.createElement('div');
    row.className = 'arow';
    row.innerHTML = `<span class="slot">${r.slot}</span>
      <select>${attrOptions(r.attrName)}</select>
      <input class="lv" type="number" min="1" max="10" value="${r.value}" title="洗练品质">`;
    row.querySelector('select').onchange = ev => {
      r.attrName = ev.target.value;
      updateGearSummary();
    };
    row.querySelector('.lv').onchange = ev => {
      r.value = Math.max(1, Math.min(10, +ev.target.value || 1));
      updateGearSummary();
    };
    el.appendChild(row);
  });
}

// ---------- 汇总 ----------
function updateGearSummary() {
  const acc = GEAR.aggregateCultivation();
  const pct = v => (v * 100).toFixed(1) + '%';
  document.getElementById('gs-a').textContent = pct(acc.hurtA);
  document.getElementById('gs-cr').textContent = pct(acc.critRate);
  document.getElementById('gs-cd').textContent = pct(acc.critHurt);
  document.getElementById('gs-ar').textContent = Math.round(acc.armor * 3000).toLocaleString();
  document.getElementById('gs-ha').textContent =
    pct(acc.haste) + ' / ' + pct(acc.cdr);
  document.getElementById('gs-total').textContent = pct(acc.hurtA);

  // 通知主逻辑重算
  if (window.__onGearChanged) window.__onGearChanged(acc);
}

/// 全量重绘：数据被外部改动后调用（例如脚本注入、导入配置）
function refreshAllGear() {
  renderLegend();
  renderNormal();
  renderRune();
  renderEnch();
  renderReforge();
  updateGearSummary();
}

window.initGear = initGear;
window.updateGearSummary = updateGearSummary;
window.refreshAllGear = refreshAllGear;
