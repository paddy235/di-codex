// 用 Puppeteer/CDP 驱动 Edge 验证 demo 完整流程
// 不依赖 npm 包：直接连 Edge 的 CDP 端口
'use strict';

const http = require('http');
const path = require('path');
const fs = require('fs');

const EDGE = 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe';
const DEMO = path.join(__dirname, '..', 'web', 'index.html');
const OUT = path.join(__dirname, '..', 'web', '_verify.png');

// 把含中文的路径复制到临时目录
const os = require('os');
const tmp = path.join(os.tmpdir(), '_di_verify');
fs.mkdirSync(tmp, { recursive: true });
for (const f of ['index.html', 'demo.js', 'demo-data.js', 'demo-cultivation.js', 'demo-gear.js', 'demo-gear-ui.js']) {
  fs.copyFileSync(path.join(__dirname, '..', 'web', f), path.join(tmp, f));
}

const { spawn } = require('child_process');
const PORT = 9333;
const proc = spawn(EDGE, [
  `--remote-debugging-port=${PORT}`,
  '--headless=new',
  '--disable-gpu',
  '--no-sandbox',
  '--window-size=1600,900',
  `--user-data-dir=${path.join(tmp, 'profile')}`,
  '--hide-scrollbars',
  'about:blank',
], { stdio: 'ignore' });

function sleep(ms) { return new Promise(r => setTimeout(r, ms)); }

function getJSON(url) {
  return new Promise((resolve, reject) => {
    http.get(url, res => {
      let b = '';
      res.on('data', d => b += d);
      res.on('end', () => { try { resolve(JSON.parse(b)); } catch (e) { reject(e); } });
    }).on('error', reject);
  });
}

async function waitPort() {
  for (let i = 0; i < 40; i++) {
    try { return await getJSON(`http://127.0.0.1:${PORT}/json/version`); }
    catch { await sleep(250); }
  }
  throw new Error('CDP 未就绪');
}

// 极简 CDP 客户端
class CDP {
  constructor(ws) { this.ws = ws; this.id = 0; this.waiters = new Map(); this.events = []; }
  static async connect(wsUrl) {
    return new Promise((resolve, reject) => {
      const ws = new WebSocket(wsUrl, { perMessageDeflate: false });
      ws.addEventListener('open', () => {
        const c = new CDP(ws);
        ws.addEventListener('message', ev => {
          const m = JSON.parse(ev.data);
          if (m.id && c.waiters.has(m.id)) {
            const w = c.waiters.get(m.id); c.waiters.delete(m.id);
            m.error ? w.rej(new Error(JSON.stringify(m.error))) : w.res(m.result);
          } else if (m.method) { c.events.push(m); }
        });
        resolve(c);
      });
      ws.addEventListener('error', e => reject(new Error('ws error')));
    });
  }
  send(method, params = {}) {
    const id = ++this.id;
    return new Promise((res, rej) => {
      this.waiters.set(id, { res, rej });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
}

(async () => {
  try {
    const ver = await waitPort();
    console.log('CDP:', ver.Browser);

    const targets = await getJSON(`http://127.0.0.1:${PORT}/json/list`);
    let page = targets.find(t => t.type === 'page');
    if (!page) throw new Error('无 page target');

    const cdp = await CDP.connect(page.webSocketDebuggerUrl);
    await cdp.send('Page.enable');
    await cdp.send('Runtime.enable');
    await cdp.send('Log.enable');

    // 收集 console 错误
    const errors = [];
    const origOnEvent = cdp.events;
    const pollErrors = setInterval(() => {
      while (cdp.events.length) {
        const e = cdp.events.shift();
        if (e.method === 'Log.entryAdded' && e.params.entry.level === 'error') {
          errors.push(e.params.entry.text);
        }
        if (e.method === 'Runtime.exceptionThrown') {
          errors.push(JSON.stringify(e.params.exceptionDetails.text));
        }
      }
    }, 100);

    const url = 'file:///' + (tmp.replace(/\\/g, '/')) + '/index.html';
    console.log('打开:', url);
    await cdp.send('Page.navigate', { url });
    await sleep(2500);

    // 检查关键元素
    const probe = async (expr) => {
      const r = await cdp.send('Runtime.evaluate', {
        expression: expr, returnByValue: true, awaitPromise: true,
      });
      return r.result && r.result.value;
    };

    const checks = [];
    checks.push(['职业按钮数', await probe(`document.querySelectorAll('.cbtn').length`), 6]);
    checks.push(['木桩按钮数', await probe(`document.querySelectorAll('.dbtn').length`), 2]);
    checks.push(['时间按钮数', await probe(`document.querySelectorAll('.tbtn').length`), 4]);
    checks.push(['技能条目数', await probe(`document.querySelectorAll('.sk').length`), null]);
    checks.push(['canvas 存在', await probe(`!!document.getElementById('stage')`), true]);
    checks.push(['DI_DATA 已加载', await probe(`!!window.DI_DATA && Object.keys(window.DI_DATA).length`), 6]);

    // 养成系统
    checks.push(['养成数据 DI_CULT', await probe(`!!window.DI_CULT && window.DI_CULT.gems.length`), 105]);
    checks.push(['养成模型 DI_GEAR', await probe(`!!window.DI_GEAR`), true]);
    checks.push(['养成标签数', await probe(`document.querySelectorAll('.gtab').length`), 5]);
    checks.push(['传奇宝石槽', await probe(`document.querySelectorAll('#legend-grid .gemcell').length`), 8]);
    checks.push(['普通宝石行', await probe(`document.querySelectorAll('#normal-list .arow').length`), 6]);
    checks.push(['符文槽', await probe(`document.querySelectorAll('#rune-list .arow').length`), 4]);
    checks.push(['附魔行', await probe(`document.querySelectorAll('#ench-list .arow').length`), 6]);
    checks.push(['洗练行', await probe(`document.querySelectorAll('#reforge-list .arow').length`), 6]);

    console.log('\n=== 初始状态 ===');
    for (const [n, v, exp] of checks) {
      const ok = exp === null ? v > 0 : v === exp;
      console.log(`  ${ok ? 'OK ' : 'FAIL'} ${n}: ${v}${exp !== null ? ' (期望 ' + exp + ')' : ''}`);
    }

    // 模拟：开始测试（把 30 秒缩短为 2 秒，通过直接改 duration 加速验证）
    console.log('\n=== 启动测试（缩短为 2 秒验证流程）===');
    await probe(`S.duration = 2; startTest(); 'started'`);
    await sleep(400);
    const running = await probe(`S.running`);
    console.log('  运行中:', running);

    await sleep(2600);
    const finished = await probe(`S.running`);
    const hasResult = await probe(`document.getElementById('result-overlay').classList.contains('show')`);
    const dpsText = await probe(`document.getElementById('r_dps').textContent`);
    const dpmText = await probe(`document.getElementById('r_dpm').textContent`);
    const totalText = await probe(`document.getElementById('r_total').textContent`);
    const distRows = await probe(`document.querySelectorAll('#r_dist .drow').length`);
    const achv = await probe(`document.getElementById('achv').textContent`);

    console.log('  已结束:', !finished);
    console.log('  结果面板显示:', hasResult);
    console.log('  总伤害:', totalText);
    console.log('  DPS:', dpsText);
    console.log('  DPM:', dpmText);
    console.log('  伤害构成行数:', distRows);
    console.log('  成就:', (achv || '').slice(0, 40));

    // 对比模式：再测一次（改参数）
    console.log('\n=== 对比模式（提高面板伤害后重测）===');
    await probe(`
      document.getElementById('p_dmg').value = 100000;
      document.getElementById('p_dmg').dispatchEvent(new Event('input'));
      S.duration = 2; startTest(); 'ok'
    `);
    await sleep(2800);
    const cmpShow = await probe(`document.getElementById('cmp').classList.contains('show')`);
    const cmpDelta = await probe(`document.getElementById('cmp_delta').textContent`);
    const dpm2 = await probe(`document.getElementById('r_dpm').textContent`);
    console.log('  对比区显示:', cmpShow);
    console.log('  新 DPM:', dpm2);
    console.log('  对比文案:', cmpDelta);

    // 换职业 + 换木桩
    console.log('\n=== 切换职业/木桩 ===');
    await probe(`document.querySelectorAll('.cbtn')[0].click(); 'ok'`);
    await sleep(300);
    const careerSkills = await probe(`document.querySelectorAll('.sk').length`);
    const careerName = await probe(`document.querySelectorAll('.cbtn')[0].className`);
    console.log('  切到第一个职业后技能数:', careerSkills, '按钮状态:', careerName);

    await probe(`document.querySelectorAll('.dbtn')[1].click(); 'ok'`);
    await sleep(300);
    const bossOn = await probe(`document.querySelectorAll('.dbtn')[1].className`);
    console.log('  首领木桩选中:', bossOn);

    // 截图
    await probe(`document.querySelectorAll('.dbtn')[0].click(); 'ok'`);
    await sleep(200);

    // ===== 养成系统验证 =====
    console.log('\n=== 养成系统 ===');
    // 记录无养成时的 DPM
    await probe(`document.getElementById('p_dmg').value = 36840;
      document.getElementById('p_dmg').dispatchEvent(new Event('input')); 'ok'`);
    const baseDpm = await probe(`simulate(30, {summonBoost:true}).dpm`);
    console.log('  空养成 DPM:', Math.round(baseDpm));

    // 装一颗传奇宝石
    await probe(`
      DI_GEAR.C.legendGems[0] = { gemId: 101, level: 10, star: 5 };
      DI_GEAR.C.legendGems[1] = { gemId: 102, level: 10, star: 5 };
      updateGearSummary(); 'ok'
    `);
    const gemDpm = await probe(`simulate(30, {summonBoost:true}).dpm`);
    console.log('  装 2 颗 10级5星宝石 DPM:', Math.round(gemDpm),
                `(+${((gemDpm/baseDpm-1)*100).toFixed(1)}%)`);

    // 加洗练词条
    await probe(`
      DI_GEAR.C.reforge[0] = { slot:'头盔', attrName:'造成伤害提高', value:10 };
      DI_GEAR.C.reforge[1] = { slot:'胸甲', attrName:'暴击率提高', value:10 };
      DI_GEAR.C.reforge[2] = { slot:'主手', attrName:'暴击伤害加成率', value:10 };
      updateGearSummary(); 'ok'
    `);
    const reforgeDpm = await probe(`simulate(30, {summonBoost:true}).dpm`);
    console.log('  加 3 条洗练 DPM:', Math.round(reforgeDpm),
                `(+${((reforgeDpm/baseDpm-1)*100).toFixed(1)}%)`);

    // 汇总面板显示
    const gsA = await probe(`document.getElementById('gs-a').textContent`);
    const gsCr = await probe(`document.getElementById('gs-cr').textContent`);
    const gsCd = await probe(`document.getElementById('gs-cd').textContent`);
    console.log('  汇总面板 A类/暴击率/暴伤:', gsA, '/', gsCr, '/', gsCd);

    // 普通宝石等级影响
    await probe(`
      DI_GEAR.C.normalGems.forEach(g => g.level = 10);
      updateGearSummary(); 'ok'
    `);
    const ngDpm = await probe(`simulate(30, {summonBoost:true}).dpm`);
    console.log('  普通宝石全 10 级 DPM:', Math.round(ngDpm),
                `(+${((ngDpm/baseDpm-1)*100).toFixed(1)}%)`);

    // 符文
    await probe(`
      DI_GEAR.C.runes[0] = { runeId: 1, level: 10 };
      DI_GEAR.C.runes[1] = { runeId: 2, level: 10 };
      updateGearSummary(); 'ok'
    `);
    const runeDpm = await probe(`simulate(30, {summonBoost:true}).dpm`);
    console.log('  加 2 个 10 级符文 DPM:', Math.round(runeDpm),
                `(+${((runeDpm/baseDpm-1)*100).toFixed(1)}%)`);

    // 附魔
    await probe(`
      DI_GEAR.C.enchants[0] = { slot:'头盔', attrName:'造成伤害提高', value:10 };
      updateGearSummary(); 'ok'
    `);
    const enchDpm = await probe(`simulate(30, {summonBoost:true}).dpm`);
    console.log('  加 1 条附魔 DPM:', Math.round(enchDpm),
                `(+${((enchDpm/baseDpm-1)*100).toFixed(1)}%)`);

    // 恢复默认用于截图
    await probe(`DI_GEAR.defaultCultivation(); updateGearSummary(); 'ok'`);

    // 重新跑一次完整测试用于截图
    await probe(`
      document.getElementById('p_dmg').value = 36840;
      document.getElementById('p_dmg').dispatchEvent(new Event('input'));
      S.duration = 3; startTest(); 'ok'
    `);
    await sleep(3400);

    const shot = await cdp.send('Page.captureScreenshot', { format: 'png' });
    fs.writeFileSync(OUT, Buffer.from(shot.data, 'base64'));
    console.log('\n截图:', OUT, fs.statSync(OUT).size, 'B');

    clearInterval(pollErrors);
    if (errors.length) {
      console.log('\n=== JS 错误 ===');
      errors.slice(0, 10).forEach(e => console.log('  ', e.slice(0, 160)));
    } else {
      console.log('\n无 JS 错误');
    }

    proc.kill();
    process.exit(0);
  } catch (e) {
    console.error('失败:', e.message);
    try { proc.kill(); } catch {}
    process.exit(1);
  }
})();
