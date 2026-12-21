// 检查 demo-api.js 是否加载成功
'use strict';
const http = require('http');
const path = require('path');
const fs = require('fs');
const os = require('os');
const { spawn } = require('child_process');

const EDGE = 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe';
const WEB = path.join(__dirname, '..', 'web');
const tmp = path.join(os.tmpdir(), '_di_api_dbg');
fs.mkdirSync(tmp, { recursive: true });
for (const f of ['index.html', 'demo.js', 'demo-data.js', 'demo-cultivation.js',
                 'demo-gear.js', 'demo-gear-ui.js', 'demo-api.js']) {
  fs.copyFileSync(path.join(WEB, f), path.join(tmp, f));
}

const PORT = 9621;
const proc = spawn(EDGE, [
  `--remote-debugging-port=${PORT}`, '--headless=new', '--disable-gpu',
  '--no-sandbox', '--window-size=1400,860',
  `--user-data-dir=${path.join(tmp, 'p')}`, '--hide-scrollbars', 'about:blank',
], { stdio: 'ignore' });

const sleep = ms => new Promise(r => setTimeout(r, ms));
const getJSON = url => new Promise((res, rej) => {
  http.get(url, r => { let b = ''; r.on('data', d => b += d); r.on('end', () => { try { res(JSON.parse(b)); } catch (e) { rej(e); } }); }).on('error', rej);
});

class CDP {
  constructor(ws) { this.ws = ws; this.id = 0; this.w = new Map(); this.ev = []; }
  static connect(u) {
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
    let ver = null;
    for (let i = 0; i < 50; i++) { try { ver = await getJSON(`http://127.0.0.1:${PORT}/json/version`); break; } catch { await sleep(200); } }
    const targets = await getJSON(`http://127.0.0.1:${PORT}/json/list`);
    const page = targets.find(t => t.type === 'page');
    const cdp = await CDP.connect(page.webSocketDebuggerUrl);
    await cdp.send('Page.enable');
    await cdp.send('Runtime.enable');
    await cdp.send('Log.enable');

    const url = 'file:///' + tmp.replace(/\\/g, '/') + '/index.html';
    await cdp.send('Page.navigate', { url });
    await sleep(2500);

    const probe = async expr => {
      const r = await cdp.send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true });
      if (r.exceptionDetails) return 'EXC: ' + (r.exceptionDetails.exception && r.exceptionDetails.exception.description || r.exceptionDetails.text);
      return r.result && r.result.value;
    };

    console.log('=== 模块加载检查 ===');
    for (const g of ['DI_DATA', 'DI_CULT', 'DI_GEAR', 'DI_API', 'DEMO_STATE',
                     'initGear', 'refreshAllGear', 'buildCareers']) {
      console.log(`  window.${g}:`, await probe(`typeof window.${g}`));
    }

    console.log('\n=== 收集的错误 ===');
    while (cdp.ev.length) {
      const e = cdp.ev.shift();
      if (e.method === 'Log.entryAdded' && e.params.entry.level === 'error') {
        console.log('  [Log]', e.params.entry.text.slice(0, 200));
      }
      if (e.method === 'Runtime.exceptionThrown') {
        const d = e.params.exceptionDetails;
        console.log('  [Exc]', (d.exception && d.exception.description || d.text || '').slice(0, 300));
      }
    }

    console.log('\n=== 手动检查 DI_API 是否存在 ===');
    console.log('  DI_API keys:', await probe('window.DI_API ? Object.keys(window.DI_API).join(",") : "(undefined)"'));

    proc.kill();
    process.exit(0);
  } catch (e) {
    console.error('失败:', e.message);
    try { proc.kill(); } catch {}
    process.exit(1);
  }
})();
