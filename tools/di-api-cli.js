#!/usr/bin/env node
// 木桩测试 · 命令行接口（供大模型 Agent / 脚本调用）
//
// 用法：
//   node tools/di-api-cli.js state
//   node tools/di-api-cli.js run --duration 60
//   node tools/di-api-cli.js panel --dmg 50000 --a 0.2
//   node tools/di-api-cli.js career --id 6
//   node tools/di-api-cli.js gear --file gear.json
//   node tools/di-api-cli.js compare --a '{"panel":{"dmg":30000}}' --b '{"panel":{"dmg":50000}}'
//   node tools/di-api-cli.js sweep --path 'gear.legendGems[0].level' --values 1,3,5,7,10
//   node tools/di-api-cli.js export > bundle.json
//   node tools/di-api-cli.js import bundle.json
//
// 输出：单行 JSON（便于 LLM 解析）
//
// 实现：启动 Edge 无头 + CDP，注入 window.DI_API 调用

'use strict';

const http = require('http');
const path = require('path');
const fs = require('fs');
const os = require('os');
const { spawn } = require('child_process');

const EDGE = 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe';
const WEB = path.join(__dirname, '..', 'web');

// ---------- 参数解析 ----------
function parseArgs(argv) {
  const out = { _: [] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a.startsWith('--')) {
      const k = a.slice(2);
      const next = argv[i + 1];
      if (next === undefined || next.startsWith('--')) {
        out[k] = true;
      } else {
        out[k] = next;
        i++;
      }
    } else {
      out._.push(a);
    }
  }
  return out;
}

// ---------- CDP ----------
const sleep = ms => new Promise(r => setTimeout(r, ms));
const getJSON = url => new Promise((res, rej) => {
  http.get(url, r => {
    let b = '';
    r.on('data', d => b += d);
    r.on('end', () => { try { res(JSON.parse(b)); } catch (e) { rej(e); } });
  }).on('error', rej);
});

class CDP {
  constructor(ws) { this.ws = ws; this.id = 0; this.w = new Map(); }
  static connect(u) {
    return new Promise((resolve, reject) => {
      const ws = new WebSocket(u, { perMessageDeflate: false });
      ws.addEventListener('open', () => {
        const c = new CDP(ws);
        ws.addEventListener('message', e => {
          const m = JSON.parse(e.data);
          if (m.id && c.w.has(m.id)) {
            const x = c.w.get(m.id); c.w.delete(m.id);
            m.error ? x.rej(new Error(JSON.stringify(m.error))) : x.res(m.result);
          }
        });
        resolve(c);
      });
      ws.addEventListener('error', () => reject(new Error('CDP 连接失败')));
    });
  }
  send(m, p = {}) {
    const id = ++this.id;
    return new Promise((res, rej) => {
      this.w.set(id, { res, rej });
      this.ws.send(JSON.stringify({ id, method: m, params: p }));
    });
  }
}

// ---------- 主流程 ----------
async function withBrowser(fn, cmd) {
  const tmp = path.join(os.tmpdir(), '_di_api_' + process.pid);
  fs.mkdirSync(tmp, { recursive: true });
  for (const f of ['index.html', 'demo.js', 'demo-data.js',
                   'demo-cultivation.js', 'demo-gear.js',
                   'demo-gear-ui.js', 'demo-api.js']) {
    fs.copyFileSync(path.join(WEB, f), path.join(tmp, f));
  }

  const PORT = 9500 + (process.pid % 400);
  const proc = spawn(EDGE, [
    `--remote-debugging-port=${PORT}`,
    '--headless=new', '--disable-gpu', '--no-sandbox',
    '--window-size=1400,860',
    `--user-data-dir=${path.join(tmp, 'profile')}`,
    '--hide-scrollbars', 'about:blank',
  ], { stdio: 'ignore' });

  try {
    let ver = null;
    for (let i = 0; i < 60; i++) {
      try { ver = await getJSON(`http://127.0.0.1:${PORT}/json/version`); break; }
      catch { await sleep(200); }
    }
    if (!ver) throw new Error('CDP 未就绪');

    const targets = await getJSON(`http://127.0.0.1:${PORT}/json/list`);
    const page = targets.find(t => t.type === 'page');
    if (!page) throw new Error('无 page target');

    const cdp = await CDP.connect(page.webSocketDebuggerUrl);
    await cdp.send('Page.enable');
    await cdp.send('Runtime.enable');

    const url = 'file:///' + tmp.replace(/\\/g, '/') + '/index.html';
    await cdp.send('Page.navigate', { url });
    await sleep(1800);

    const probe = async (expr) => {
      const r = await cdp.send('Runtime.evaluate', {
        expression: `(async()=>{ return (${expr}); })()`,
        returnByValue: true, awaitPromise: true,
      });
      if (r.exceptionDetails) {
        throw new Error(r.exceptionDetails.text +
          ' ' + (r.exceptionDetails.exception && r.exceptionDetails.exception.description || ''));
      }
      return r.result && r.result.value;
    };

    // 等 DI_API 就绪
    for (let i = 0; i < 30; i++) {
      const ready = await probe('!!window.DI_API').catch(() => false);
      if (ready) break;
      await sleep(200);
    }

    // 跨命令持久化：用磁盘文件（localStorage 随临时 profile 一起销毁）
    const STATE_FILE = path.join(WEB, '.di-api-state.json');
    if (!process.env.DI_API_NO_RESTORE && fs.existsSync(STATE_FILE)) {
      try {
        const snap = JSON.parse(fs.readFileSync(STATE_FILE, 'utf8'));
        await probe(`window.DI_API.importBundle(${JSON.stringify(snap)})`);
      } catch (e) { /* 状态文件损坏则忽略 */ }
    }

    const out = await fn(cdp, probe);

    // 写操作或运行后自动保存
    const WRITE_CMDS = ['panel', 'career', 'dummy', 'duration', 'gear',
                        'patch', 'import', 'compare', 'sweep', 'run'];
    if (WRITE_CMDS.includes(cmd) && out && out.ok !== false) {
      try {
        const bundle = await probe('window.DI_API.exportBundle()');
        fs.writeFileSync(STATE_FILE, JSON.stringify(bundle, null, 1));
      } catch (e) { /* 保存失败不影响主流程 */ }
    }
    return out;
  } finally {
    try { proc.kill(); } catch { }
    try { fs.rmSync(tmp, { recursive: true, force: true }); } catch { }
  }
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const cmd = args._[0];
  if (!cmd) {
    console.error(fs.readFileSync(__filename, 'utf8').split('\n').slice(2, 18).join('\n'));
    process.exit(2);
  }

  try {
    const result = await withBrowser(async (cdp, probe) => {
      switch (cmd) {
        case 'state':
          return await probe('window.DI_API.getState()');

        case 'version':
          return await probe('window.DI_API.version');

        case 'panel': {
          const patch = {};
          for (const [k, v] of [['dmg', args.dmg], ['a', args.a], ['m', args.m],
                                ['cr', args.cr], ['cd', args.cd],
                                ['armor', args.armor], ['rend', args.rend]]) {
            if (v !== undefined) patch[k] = Number(v);
          }
          return await probe(`window.DI_API.setPanel(${JSON.stringify(patch)})`);
        }

        case 'career': {
          const id = Number(args.id || 6);
          const skills = args.skills ? args.skills.split(',').map(Number) : undefined;
          return await probe(`window.DI_API.setCareer(${id}, ${JSON.stringify(skills || null)})`);
        }

        case 'dummy':
          return await probe(`window.DI_API.setDummy(${JSON.stringify(args.name || 'normal')})`);

        case 'duration':
          return await probe(`window.DI_API.setDuration(${Number(args.seconds || 30)})`);

        case 'gear': {
          let cfg;
          if (args.file) cfg = JSON.parse(fs.readFileSync(args.file, 'utf8'));
          else if (args.json) cfg = JSON.parse(args.json);
          else return { ok: false, error: '需要 --file 或 --json' };
          return await probe(`window.DI_API.setGear(${JSON.stringify(cfg)})`);
        }

        case 'patch': {
          if (!args.path) return { ok: false, error: '需要 --path' };
          const val = args.value !== undefined ? JSON.parse(args.value) : null;
          return await probe(`window.DI_API.patchByPath(${JSON.stringify(args.path)}, ${JSON.stringify(val)})`);
        }

        case 'run': {
          const o = {};
          if (args.duration) o.duration = Number(args.duration);
          if (args.animated) o.fast = false;
          return await probe(`window.DI_API.run(${JSON.stringify(o)})`);
        }

        case 'compare': {
          const a = args.a ? JSON.parse(args.a) : null;
          const b = args.b ? JSON.parse(args.b) : null;
          if (!a || !b) return { ok: false, error: '需要 --ab 两套配置 JSON' };
          return await probe(`window.DI_API.compare(${JSON.stringify(a)}, ${JSON.stringify(b)})`);
        }

        case 'sweep': {
          if (!args.path || !args.values) {
            return { ok: false, error: '需要 --path 和 --values' };
          }
          const vals = args.values.split(',').map(s => {
            const n = Number(s);
            return Number.isFinite(n) ? n : s;
          });
          return await probe(
            `window.DI_API.sweep(${JSON.stringify(args.path)}, ${JSON.stringify(vals)})`);
        }

        case 'history':
          return await probe(`window.DI_API.getHistory(${Number(args.limit || 20)})`);

        case 'export':
          return await probe('window.DI_API.exportBundle()');

        case 'import': {
          const file = args._[1];
          if (!file) return { ok: false, error: '需要 bundle 文件路径' };
          const b = JSON.parse(fs.readFileSync(file, 'utf8'));
          return await probe(`window.DI_API.importBundle(${JSON.stringify(b)})`);
        }

        case 'help':
          return {
            ok: true,
            commands: ['state', 'version', 'panel', 'career', 'dummy', 'duration',
                       'gear', 'patch', 'run', 'compare', 'sweep', 'history',
                       'export', 'import'],
            examples: [
              'node tools/di-api-cli.js state',
              'node tools/di-api-cli.js run --duration 60',
              'node tools/di-api-cli.js panel --dmg 50000 --a 0.2',
              'node tools/di-api-cli.js sweep --path "gear.legendGems[0].level" --values 1,3,5,7,10',
            ],
          };

        default:
          return { ok: false, error: `未知命令: ${cmd}` };
      }
    }, cmd);

    console.log(JSON.stringify(result));
    process.exit(0);
  } catch (e) {
    console.log(JSON.stringify({ ok: false, error: e.message }));
    process.exit(1);
  }
}

main();
