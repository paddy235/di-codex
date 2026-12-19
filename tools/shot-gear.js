// 专门截图养成面板
'use strict';
const http = require('http');
const path = require('path');
const fs = require('fs');
const os = require('os');
const { spawn } = require('child_process');

const EDGE = 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe';
const WEB = path.join(__dirname, '..', 'web');
const tmp = path.join(os.tmpdir(), '_di_gear_shot');
fs.mkdirSync(tmp, { recursive: true });
for (const f of ['index.html', 'demo.js', 'demo-data.js', 'demo-cultivation.js',
                 'demo-gear.js', 'demo-gear-ui.js']) {
  fs.copyFileSync(path.join(WEB, f), path.join(tmp, f));
}

const PORT = 9344;
const proc = spawn(EDGE, [
  `--remote-debugging-port=${PORT}`, '--headless=new', '--disable-gpu',
  '--no-sandbox', '--window-size=1600,900',
  `--user-data-dir=${path.join(tmp, 'profile')}`, '--hide-scrollbars', 'about:blank',
], { stdio: 'ignore' });

const sleep = ms => new Promise(r => setTimeout(r, ms));
const getJSON = url => new Promise((res, rej) => {
  http.get(url, r => { let b = ''; r.on('data', d => b += d); r.on('end', () => { try { res(JSON.parse(b)); } catch (e) { rej(e); } }); }).on('error', rej);
});

async function waitPort() {
  for (let i = 0; i < 40; i++) {
    try { return await getJSON(`http://127.0.0.1:${PORT}/json/version`); } catch { await sleep(250); }
  }
  throw new Error('CDP 未就绪');
}

class CDP {
  constructor(ws) { this.ws = ws; this.id = 0; this.w = new Map(); this.ev = []; }
  static async connect(u) {
    return new Promise((resolve, reject) => {
      const ws = new WebSocket(u, { perMessageDeflate: false });
      ws.addEventListener('open', () => {
        const c = new CDP(ws);
        ws.addEventListener('message', e => {
          const m = JSON.parse(e.data);
          if (m.id && c.w.has(m.id)) { const x = c.w.get(m.id); c.w.delete(m.id); m.error ? x.rej(new Error(JSON.stringify(m.error))) : x.res(m.result); }
          else if (m.method) c.ev.push(m);
        });
        resolve(c);
      });
      ws.addEventListener('error', () => reject(new Error('ws fail')));
    });
  }
  send(m, p = {}) {
    const id = ++this.id;
    return new Promise((res, rej) => { this.w.set(id, { res, rej }); this.ws.send(JSON.stringify({ id, method: m, params: p })); });
  }
}

(async () => {
  try {
    await waitPort();
    const targets = await getJSON(`http://127.0.0.1:${PORT}/json/list`);
    const page = targets.find(t => t.type === 'page');
    const cdp = await CDP.connect(page.webSocketDebuggerUrl);
    await cdp.send('Page.enable');
    await cdp.send('Runtime.enable');

    const probe = async expr => {
      const r = await cdp.send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true });
      return r.result && r.result.value;
    };

    const url = 'file:///' + tmp.replace(/\\/g, '/') + '/index.html';
    await cdp.send('Page.navigate', { url });
    await sleep(2500);

    // 配置一套有内容的养成，便于截图
    await probe(`
      DI_GEAR.C.legendGems[0] = { gemId:101, level:10, star:5 };
      DI_GEAR.C.legendGems[1] = { gemId:102, level:9, star:4 };
      DI_GEAR.C.legendGems[2] = { gemId:104, level:7, star:3 };
      DI_GEAR.C.reforge[0] = { slot:'头盔', attrName:'造成伤害提高', value:8 };
      DI_GEAR.C.reforge[1] = { slot:'胸甲', attrName:'暴击率提高', value:6 };
      DI_GEAR.C.enchants[0] = { slot:'头盔', attrName:'+暴击伤害加成率', value:5 };
      refreshAllGear();
      // 切到传奇宝石页
      document.querySelectorAll('.gtab').forEach(x=>x.classList.remove('on'));
      document.querySelectorAll('.gpane').forEach(x=>x.classList.remove('on'));
      document.querySelector('.gtab[data-g="legend"]').classList.add('on');
      document.getElementById('pane-legend').classList.add('on');
      // 让右侧面板滚动到养成区
      const secs = document.querySelectorAll('#panel .sec');
      secs[secs.length-1].scrollIntoView({block:'start'});
      'ok'
    `);
    await sleep(600);

    const shot = await cdp.send('Page.captureScreenshot', { format: 'png' });
    const out = path.join(WEB, '_gear-shot.png');
    fs.writeFileSync(out, Buffer.from(shot.data, 'base64'));
    console.log('截图:', out, fs.statSync(out).size, 'B');

    // 打印当前汇总
    const sums = await probe(`
      JSON.stringify({
        a: document.getElementById('gs-a').textContent,
        cr: document.getElementById('gs-cr').textContent,
        cd: document.getElementById('gs-cd').textContent,
        ar: document.getElementById('gs-ar').textContent,
        ha: document.getElementById('gs-ha').textContent,
        total: document.getElementById('gs-total').textContent,
        cells: document.querySelectorAll('#legend-grid .gemcell.set').length,
      })
    `);
    console.log('汇总:', sums);

    proc.kill();
    process.exit(0);
  } catch (e) {
    console.error('失败:', e.message);
    try { proc.kill(); } catch {}
    process.exit(1);
  }
})();
