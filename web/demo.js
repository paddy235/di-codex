// 木桩训练场 · 离线伤害模拟
// 公式依据：客户端 formula.py 逆向（双类增伤 A/M、护甲穿透、暴击）
'use strict';

const DATA = window.DI_DATA;

// ---------- 状态 ----------
const S = {
  career: 6,
  dummy: 'normal',
  duration: 30,
  running: false,
  elapsed: 0,
  damageAcc: 0,        // 本次累计伤害
  skillAcc: {},        // 按技能累计
  lastResult: null,    // 上一次结果（用于对比）
  panel: {
    dmg: 36840, a: 0.095, m: 0,
    cr: 0.04, cd: 0.50,
    armor: 5204, rend: 5598,
  },
  enabled: new Set(),
};

const DUMMY = {
  normal: { name: '训练场木桩', hp: 17998200, scale: 1.0, immune: false,
            desc: 'type=1 · 仅免疫位移/浮空\n控制类增伤正常生效' },
  boss:   { name: '训练场首领木桩', hp: 17998200, scale: 1.3, immune: true,
            desc: 'type=4 · 免疫全部硬控\n控制类增伤不生效' },
};

// ---------- 公式 ----------
function armorMitigation(armor, rend) {
  const eff = Math.max(0, armor - rend);
  if (eff <= 0) return 0;
  const K = 4000;
  return Math.min(0.95, eff / (eff + K));
}

function calcSkillDPS(skill, p, opts) {
  const base = p.dmg * (1 + p.a) * (1 + p.m);
  const critExp = 1 + p.cr * p.cd;
  const armorM = armorMitigation(p.armor, p.rend);
  const perHit = base * skill.coef * critExp * (1 - armorM);

  // CD 决定每秒次数；无 CD 视为普攻，按攻速 1 次/秒
  const cd = (skill.cd && skill.cd > 0) ? skill.cd : 1.0;
  let cps = 1.0 / cd;

  // 召唤物修正：骷髅法师/石魔这类召唤物不走 CD 模型
  // 用实测标定系数把它拉回合理量级
  if (opts && opts.summonBoost && isSummon(skill)) {
    cps *= SUMMON_BOOST[skill.id] || 1;
  }
  return perHit * cps;
}

// 召唤物实测标定（来自死灵法师实测数据反推）
const SUMMON_BOOST = { 6002: 1200, 6003: 12, 6001: 8 };
function isSummon(s) {
  return [6001, 6002, 6003, 6017].includes(s.id) ||
         /骷髅|石魔|召唤/.test(s.name);
}

function simulate(durationSec, opts) {
  // 把养成加成（宝石/符文/附魔/洗练）套到面板
  let p = S.panel;
  let gearAcc = null;
  if (window.DI_GEAR) {
    try {
      const applied = window.DI_GEAR.applyCultivation(p);
      p = applied.panel;
      gearAcc = applied.acc;
    } catch (e) { /* 养成模块未就绪时忽略 */ }
  }
  const d = DUMMY[S.dummy];
  const skills = currentSkills().filter(s => S.enabled.has(s.id));
  let total = 0;
  const per = {};
  for (const s of skills) {
    let dps = calcSkillDPS(s, p, opts);
    // 急速 / 冷却缩减 → 提高单位时间施放次数
    if (gearAcc) {
      const freqBonus = 1 + (gearAcc.haste || 0) + (gearAcc.cdr || 0) * 0.6;
      dps *= freqBonus;
    }
    // 首领木桩免疫控制：控制类增伤扣除（用名字粗判）
    let mult = 1;
    if (d.immune && /晕眩|控制|冰冻|定身/.test(s.name)) mult = 0.7;
    const t = dps * mult * durationSec;
    per[s.name] = (per[s.name] || 0) + t;
    total += t;
  }
  return { total, dps: total / durationSec, dpm: (total / durationSec) * 60, per, durationSec, gearAcc };
}

// ---------- 数据 ----------
function currentSkills() {
  return (DATA[S.career] && DATA[S.career].skills) || [];
}

// ---------- 渲染：职业/木桩/技能 ----------
function buildCareers() {
  const el = document.getElementById('careers');
  el.innerHTML = '';
  for (const k of Object.keys(DATA)) {
    const c = DATA[k];
    const div = document.createElement('div');
    div.className = 'cbtn' + (+k === S.career ? ' on' : '');
    div.innerHTML = `<div class="g" style="color:${c.color}">${c.glyph}</div>
                     <div class="n">${c.name}</div>`;
    div.onclick = () => {
      if (S.running) return;
      S.career = +k;
      S.enabled = new Set(currentSkills().map(s => s.id));
      buildCareers(); buildSkills(); updateCounts();
    };
    el.appendChild(div);
  }
}

function buildDummies() {
  const el = document.getElementById('dummies');
  el.innerHTML = '';
  for (const key of ['normal', 'boss']) {
    const d = DUMMY[key];
    const div = document.createElement('div');
    div.className = 'dbtn' + (key === S.dummy ? ' on' : '');
    const hp = d.hp * d.scale;
    div.innerHTML = `<div class="t">${d.name}</div>
      <div class="d">HP ${(hp / 1e4).toFixed(0)}万<br>${d.desc.split('\n')[1] || ''}</div>`;
    div.onclick = () => {
      if (S.running) return;
      S.dummy = key;
      buildDummies(); drawStage();
    };
    el.appendChild(div);
  }
}

function buildSkills() {
  const el = document.getElementById('skills');
  el.innerHTML = '';
  const list = currentSkills();
  for (const s of list) {
    const div = document.createElement('div');
    div.className = 'sk' + (S.enabled.has(s.id) ? ' on' : '');
    div.innerHTML = `<div class="chk"></div>
      <div class="nm">${s.name}</div>
      <div class="cf">${s.coef.toFixed(3)}</div>
      <div class="cd">${s.cd ? s.cd + 's' : '—'}</div>`;
    div.onclick = () => {
      if (S.running) return;
      if (S.enabled.has(s.id)) S.enabled.delete(s.id);
      else S.enabled.add(s.id);
      buildSkills(); updateCounts();
    };
    el.appendChild(div);
  }
}

function updateCounts() {
  document.getElementById('skcount').textContent = currentSkills().length + ' 技能';
  document.getElementById('selcount').textContent = S.enabled.size + ' 已选';
}

// ---------- Canvas 训练场 ----------
const cv = document.getElementById('stage');
const ctx = cv.getContext('2d');
let W = 0, H = 0;

function resize() {
  const r = cv.parentElement.getBoundingClientRect();
  W = cv.width = r.width * devicePixelRatio;
  H = cv.height = r.height * devicePixelRatio;
  cv.style.width = r.width + 'px';
  cv.style.height = r.height + 'px';
  ctx.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0);
  W /= devicePixelRatio; H /= devicePixelRatio;
  drawStage();
}

function drawStage() {
  ctx.clearRect(0, 0, W, H);

  // 地面椭圆光晕
  const cx = W / 2, cy = H * 0.60;
  const g = ctx.createRadialGradient(cx, cy, 10, cx, cy, W * 0.42);
  g.addColorStop(0, 'rgba(120,90,45,0.28)');
  g.addColorStop(0.5, 'rgba(70,50,25,0.12)');
  g.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = g;
  ctx.beginPath();
  ctx.ellipse(cx, cy, W * 0.42, H * 0.20, 0, 0, Math.PI * 2);
  ctx.fill();

  // 地面环
  ctx.strokeStyle = 'rgba(150,110,55,0.20)';
  ctx.lineWidth = 1.5;
  for (const r of [0.30, 0.22, 0.14]) {
    ctx.beginPath();
    ctx.ellipse(cx, cy, W * r, H * r * 0.46, 0, 0, Math.PI * 2);
    ctx.stroke();
  }

  // 木桩
  const isBoss = S.dummy === 'boss';
  drawDummy(cx, cy - H * 0.04, isBoss);

  // 受击粒子
  drawHits();

  // 测试中：伤害数字飘字
  drawFloats();
}

function drawDummy(x, y, boss) {
  // 随舞台尺寸自适应放大，保证视觉饱满
  const fit = Math.min(W / 640, H / 520);
  const scale = (boss ? 1.30 : 1.0) * Math.max(1.0, fit);
  const w = 54 * scale, h = 108 * scale;

  // 阴影
  ctx.fillStyle = 'rgba(0,0,0,0.45)';
  ctx.beginPath();
  ctx.ellipse(x, y + h * 0.62, w * 0.62, h * 0.10, 0, 0, Math.PI * 2);
  ctx.fill();

  // 木桩主体（渐变木纹）
  const g = ctx.createLinearGradient(x - w / 2, 0, x + w / 2, 0);
  g.addColorStop(0, '#3a2814');
  g.addColorStop(0.35, '#6b4a24');
  g.addColorStop(0.6, '#7d5a2c');
  g.addColorStop(1, '#2e2010');
  ctx.fillStyle = g;
  roundRect(x - w / 2, y - h * 0.58, w, h * 1.12, 6 * scale);
  ctx.fill();

  // 木纹
  ctx.strokeStyle = 'rgba(0,0,0,0.25)';
  ctx.lineWidth = 1;
  for (let i = 0; i < 5; i++) {
    const lx = x - w / 2 + (w / 6) * (i + 1);
    ctx.beginPath();
    ctx.moveTo(lx, y - h * 0.55);
    ctx.lineTo(lx + (i % 2 ? 2 : -2), y + h * 0.52);
    ctx.stroke();
  }

  // 顶部横梁
  ctx.fillStyle = '#8a6532';
  roundRect(x - w * 0.82, y - h * 0.62, w * 1.64, 9 * scale, 3);
  ctx.fill();

  // 缠绕的绳圈
  ctx.strokeStyle = '#5a4020';
  ctx.lineWidth = 3 * scale;
  for (const oy of [-0.30, 0.0, 0.30]) {
    ctx.beginPath();
    ctx.ellipse(x, y + h * oy, w * 0.56, 5 * scale, 0, 0, Math.PI * 2);
    ctx.stroke();
  }

  // 首领标记
  if (boss) {
    ctx.fillStyle = '#c8963e';
    ctx.font = `600 ${11 * scale}px "Microsoft YaHei"`;
    ctx.textAlign = 'center';
    ctx.fillText('★ 首领', x, y - h * 0.78);
  }

  // HP 条
  const d = DUMMY[S.dummy];
  const maxHp = d.hp * d.scale;
  const hpLeft = S.running
    ? Math.max(0, maxHp - S.damageAcc)
    : (S.lastResult ? Math.max(0, maxHp - S.lastResult.total) : maxHp);
  const ratio = hpLeft / maxHp;

  const bw = w * 1.9, bh = 7;
  const bx = x - bw / 2, by = y - h * 0.92;
  ctx.fillStyle = 'rgba(0,0,0,0.6)';
  roundRect(bx - 1, by - 1, bw + 2, bh + 2, 3); ctx.fill();
  ctx.fillStyle = '#1a0e08';
  roundRect(bx, by, bw, bh, 2); ctx.fill();
  const hg = ctx.createLinearGradient(bx, 0, bx + bw, 0);
  hg.addColorStop(0, '#8a2020');
  hg.addColorStop(1, '#c04030');
  ctx.fillStyle = hg;
  roundRect(bx, by, bw * ratio, bh, 2); ctx.fill();

  // HP 数值
  ctx.fillStyle = '#a89880';
  ctx.font = '9px "Microsoft YaHei"';
  ctx.textAlign = 'center';
  ctx.fillText(fmtNum(hpLeft) + ' / ' + fmtNum(maxHp), x, by - 5);
}

// 受击粒子
const hits = [];
const floats = [];

function spawnHit() {
  if (!S.running) return;
  const cx = W / 2, cy = H * 0.56;
  const boss = S.dummy === 'boss';
  const h = (boss ? 138 : 108), w = (boss ? 69 : 54);
  for (let i = 0; i < 2; i++) {
    hits.push({
      x: cx + (Math.random() - 0.5) * w * 1.2,
      y: cy + (Math.random() - 0.5) * h * 0.9,
      vx: (Math.random() - 0.5) * 1.4,
      vy: -0.6 - Math.random() * 1.2,
      life: 1, r: 1.5 + Math.random() * 2,
    });
  }
  // 飘字
  if (Math.random() < 0.35) {
    const skills = currentSkills().filter(s => S.enabled.has(s.id));
    if (skills.length) {
      const sk = skills[(Math.random() * skills.length) | 0];
      const p = S.panel;
      const base = p.dmg * (1 + p.a) * (1 + p.m);
      const crit = Math.random() < p.cr;
      let dmg = base * sk.coef * (crit ? (1 + p.cd) : 1)
                * (1 - armorMitigation(p.armor, p.rend));
      floats.push({
        x: cx + (Math.random() - 0.5) * w * 1.6,
        y: cy - h * 0.1 + Math.random() * 20,
        v: dmg, crit, life: 1,
      });
    }
  }
}

function drawHits() {
  for (let i = hits.length - 1; i >= 0; i--) {
    const p = hits[i];
    p.x += p.vx; p.y += p.vy; p.vy += 0.045;
    p.life -= 0.028;
    if (p.life <= 0) { hits.splice(i, 1); continue; }
    ctx.globalAlpha = p.life * 0.9;
    ctx.fillStyle = p.life > 0.6 ? '#ffe08a' : '#e08030';
    ctx.beginPath();
    ctx.arc(p.x, p.y, p.r * p.life, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
}

function drawFloats() {
  for (let i = floats.length - 1; i >= 0; i--) {
    const f = floats[i];
    f.y -= 0.9; f.life -= 0.016;
    if (f.life <= 0) { floats.splice(i, 1); continue; }
    ctx.globalAlpha = Math.min(1, f.life * 2);
    ctx.font = f.crit ? '600 14px "Microsoft YaHei"' : '11px "Microsoft YaHei"';
    ctx.fillStyle = f.crit ? '#ffd050' : '#e8c0a0';
    ctx.textAlign = 'center';
    ctx.fillText((f.crit ? '✦ ' : '') + fmtNum(f.v), f.x, f.y);
  }
  ctx.globalAlpha = 1;
}

function roundRect(x, y, w, h, r) {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
}

// ---------- 主循环 ----------
let lastTs = 0;
function loop(ts) {
  const dt = Math.min(0.1, (ts - lastTs) / 1000 || 0);
  lastTs = ts;

  if (S.running) {
    S.elapsed += dt;
    const perSec = (calcSkillDPS({ coef: 1, cd: 1, id: 0, name: '' }, S.panel) || 1);
    // 用 simulate 的比例累加，保证总伤害与最终结果一致
    const full = simulate(S.duration, { summonBoost: true });
    const rate = full.total / S.duration;
    S.damageAcc = Math.min(full.total, rate * S.elapsed);

    // 按技能累加
    for (const [n, t] of Object.entries(full.per)) {
      S.skillAcc[n] = t * Math.min(1, S.elapsed / S.duration);
    }

    if (Math.random() < 0.6) spawnHit();

    if (S.elapsed >= S.duration) {
      finishTest(full);
    }
    updateCountdown();
  }

  drawStage();
  requestAnimationFrame(loop);
}

function updateCountdown() {
  const left = Math.max(0, S.duration - S.elapsed);
  document.getElementById('countdown').textContent =
    S.running ? `${left.toFixed(1)}s / ${S.duration}s` : '';
}

// ---------- 测试流程 ----------
function startTest() {
  if (S.running) return;
  if (S.enabled.size === 0) {
    alert('请至少选择一个技能');
    return;
  }
  S.running = true;
  S.elapsed = 0;
  S.damageAcc = 0;
  S.skillAcc = {};
  hits.length = 0; floats.length = 0;
  document.getElementById('startbtn').textContent = '测 试 中...';
  document.getElementById('startbtn').disabled = true;
  document.getElementById('running-hint').classList.add('on');
  document.getElementById('result-overlay').classList.remove('show');
  document.querySelectorAll('.tbtn').forEach(b => b.disabled = true);
}

function finishTest(full) {
  S.running = false;
  S.elapsed = S.duration;
  S.damageAcc = full.total;
  S.skillAcc = full.per;

  document.getElementById('startbtn').textContent = '再 测 一 次';
  document.getElementById('startbtn').disabled = false;
  document.getElementById('running-hint').classList.remove('on');
  document.querySelectorAll('.tbtn').forEach(b => b.disabled = false);
  document.getElementById('countdown').textContent = '';
  showResult(full);
}

function showResult(r) {
  // 对比：保存上一次
  const prev = S.lastResult;
  S.lastResult = { total: r.total, dps: r.dps, dpm: r.dpm, duration: r.durationSec };

  document.getElementById('result-overlay').classList.add('show');
  document.getElementById('resdur').textContent = r.durationSec + ' 秒';
  document.getElementById('r_total').textContent = fmtNum(r.total);
  document.getElementById('r_dps').textContent = fmtNum(r.dps);
  document.getElementById('r_dpm').textContent = fmtNum(r.dpm);

  // 伤害构成
  const el = document.getElementById('r_dist');
  const entries = Object.entries(r.per)
    .sort((a, b) => b[1] - a[1]).slice(0, 7);
  const colors = ['#c0392b', '#e67e22', '#c8963e', '#2980b9', '#8e44ad', '#27ae60', '#7f8c8d'];
  el.innerHTML = '<div style="font-size:9.5px;color:#6a5a44;margin:10px 0 6px;">伤害构成</div>' +
    entries.map(([n, v], i) => {
      const pct = r.total > 0 ? (v / r.total * 100) : 0;
      return `<div class="drow">
        <div class="n">${n}</div>
        <div class="bar"><i style="width:${pct}%;background:${colors[i % 7]}"></i></div>
        <div class="p">${pct.toFixed(1)}%</div>
      </div>`;
    }).join('');

  // 成就
  const a = achievement(r.dps);
  const ae = document.getElementById('achv');
  if (a) {
    ae.innerHTML = `★ ${a.name}<div class="desc">${a.desc} · +${a.points} 分</div>`;
    ae.style.display = 'block';
  } else {
    ae.innerHTML = `距最低档还差 ${fmtNum(100000 - r.dps)}<div class="desc">最低档：有点疼（10 万 DPS）</div>`;
    ae.style.display = 'block';
  }

  // 对比模式
  if (prev) {
    document.getElementById('cmp').classList.add('show');
    document.getElementById('cmp_old').textContent = fmtNum(prev.dpm) + ' DPM';
    document.getElementById('cmp_new').textContent = fmtNum(r.dpm) + ' DPM';
    const delta = r.dpm - prev.dpm;
    const pct = prev.dpm > 0 ? (delta / prev.dpm * 100) : 0;
    const de = document.getElementById('cmp_delta');
    if (Math.abs(pct) < 0.05) {
      de.innerHTML = `<span style="color:#8a7659">配置相同，伤害无变化</span>`;
    } else {
      const cls = delta > 0 ? 'up' : 'down';
      const arrow = delta > 0 ? '▲' : '▼';
      de.innerHTML = `<span class="${cls}">${arrow} ${Math.abs(pct).toFixed(1)}%　${fmtNum(Math.abs(delta))} DPM</span>`;
    }
  }
}

function achievement(dps) {
  const T = [
    { name: '盖世无双', need: 5000000, desc: '木桩秒伤达到 500 万', points: 50 },
    { name: '武艺超群', need: 3000000, desc: '木桩秒伤达到 300 万', points: 40 },
    { name: '出类拔萃', need: 1000000, desc: '木桩秒伤达到 100 万', points: 30 },
    { name: '好身手', need: 500000, desc: '木桩秒伤达到 50 万', points: 20 },
    { name: '有点疼', need: 100000, desc: '木桩秒伤达到 10 万', points: 10 },
  ];
  return T.find(t => dps >= t.need) || null;
}

// ---------- 工具 ----------
function fmtNum(v) {
  if (!isFinite(v)) return '—';
  const a = Math.abs(v);
  if (a >= 1e8) return (v / 1e8).toFixed(2) + '亿';
  if (a >= 1e4) return (v / 1e4).toFixed(1) + '万';
  return Math.round(v).toLocaleString();
}

// ---------- 绑定 ----------
function bindSliders() {
  const map = [
    ['p_dmg', 'dmg', 'v_dmg', v => Math.round(v).toLocaleString()],
    ['p_a', 'a', 'v_a', v => (v / 100).toFixed(1) + '%'],
    ['p_m', 'm', 'v_m', v => v + '%'],
    ['p_cr', 'cr', 'v_cr', v => v.toFixed(1) + '%'],
    ['p_cd', 'cd', 'v_cd', v => v + '%'],
    ['p_ar', 'armor', 'v_ar', v => Math.round(v).toLocaleString()],
    ['p_ra', 'rend', 'v_ra', v => Math.round(v).toLocaleString()],
  ];
  for (const [id, key, vid, fmt] of map) {
    const el = document.getElementById(id);
    const vEl = document.getElementById(vid);
    const apply = () => {
      const raw = +el.value;
      if (key === 'a' || key === 'm' || key === 'cr' || key === 'cd') {
        S.panel[key] = raw / 100;
      } else {
        S.panel[key] = raw;
      }
      vEl.textContent = fmt(raw);
    };
    el.addEventListener('input', apply);
    apply();
  }
  // 初始值修正为百分比
  document.getElementById('v_a').textContent = (S.panel.a * 100).toFixed(1) + '%';
  document.getElementById('v_m').textContent = (S.panel.m * 100).toFixed(0) + '%';
  document.getElementById('v_cr').textContent = (S.panel.cr * 100).toFixed(1) + '%';
  document.getElementById('v_cd').textContent = (S.panel.cd * 100).toFixed(0) + '%';
}

function bindTimer() {
  document.querySelectorAll('.tbtn').forEach(btn => {
    btn.onclick = () => {
      if (S.running) return;
      document.querySelectorAll('.tbtn').forEach(b => b.classList.remove('on'));
      btn.classList.add('on');
      S.duration = +btn.dataset.t;
    };
  });
}

function bindStart() {
  document.getElementById('startbtn').onclick = startTest;
  document.getElementById('rc-close').onclick = () => {
    document.getElementById('result-overlay').classList.remove('show');
  };
  document.getElementById('result-overlay').onclick = (e) => {
    // 点遮罩关闭
    if (e.target.id === 'result-overlay') {
      e.currentTarget.classList.remove('show');
    }
  };
}

// ---------- 启动 ----------
function init() {
  S.enabled = new Set(currentSkills().map(s => s.id));
  buildCareers(); buildDummies(); buildSkills(); updateCounts();
  bindSliders(); bindTimer(); bindStart();
  // 初始化养成面板（传奇宝石/普通宝石/符文/附魔/洗练）
  if (window.initGear) window.initGear();
  // 养成变化时清掉上次对比基准，避免误判
  window.__onGearChanged = () => {
    if (!S.running) {
      document.getElementById('result-overlay').classList.remove('show');
    }
  };
  resize();
  window.addEventListener('resize', resize);

  // 木桩提示
  const tip = document.getElementById('dummytip');
  tip.style.top = 'calc(60% + 130px)';
  const upd = () => {
    tip.textContent = DUMMY[S.dummy].desc.replace('\n', ' · ');
  };
  upd();
  const obs = new MutationObserver(upd);
  obs.observe(document.getElementById('dummies'), { childList: true, subtree: true });

  requestAnimationFrame(loop);
}

window.addEventListener('DOMContentLoaded', init);

// ---------- 对外暴露（供 demo-api.js / 自动化调用）----------
window.buildCareers = buildCareers;
window.buildDummies = buildDummies;
window.buildSkills = buildSkills;
window.updateCounts = updateCounts;
window.drawStage = drawStage;
window.simulate = simulate;
window.startTest = startTest;
window.showResult = showResult;
window.achievement = achievement;
window.currentSkills = currentSkills;
window.DEMO_STATE = S;
window.DEMO_DATA = DATA;
window.DEMO_DUMMY = DUMMY;
window.fmtNum = fmtNum;
