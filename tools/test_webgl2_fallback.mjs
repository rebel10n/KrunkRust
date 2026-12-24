#!/usr/bin/env node
// Repeatable WebGL2-only + WebGPU-failure-fallback regression check using real Brave + Xvfb.
// Zero npm dependencies (Node 24 built-in fetch + WebSocket).
// Usage:
//   node tools/test_webgl2_fallback.mjs [url] [--require-enter-game] [--simulate-webgpu-fail]

import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const URL_TARGET = process.argv[2] && !process.argv[2].startsWith('--')
  ? process.argv[2]
  : 'https://rust.krunk.io/';
const REQUIRE_ENTER_GAME = process.argv.includes('--require-enter-game');
const SIMULATE_WEBGPU_FAIL = process.argv.includes('--simulate-webgpu-fail');
const CDP_PORT = Number(process.env.TEST_CDP_PORT || 9233);
const DISPLAY_NUM = process.env.TEST_DISPLAY || ':314';

const profileDir = fs.mkdtempSync(path.join(os.tmpdir(), 'krunk-gl2-test-'));
const xvfb = spawn('/usr/bin/Xvfb', [DISPLAY_NUM, '-screen', '0', '1280x720x24', '-ac', '-nolisten', 'tcp'], {
  stdio: 'ignore',
});

await new Promise(r => setTimeout(r, 600));

const braveArgs = [
  '--disable-features=Vulkan,VulkanFromANGLE,WebGPU,VaapiVideoDecoder',
  '--use-gl=angle',
  '--use-angle=swiftshader',
  '--enable-unsafe-swiftshader',
  '--ignore-gpu-blocklist',
  '--no-sandbox',
  '--disable-dev-shm-usage',
  '--no-first-run',
  '--no-default-browser-check',
  '--disable-background-networking',
  '--disable-sync',
  '--mute-audio',
  '--window-size=1280,720',
  `--remote-debugging-port=${CDP_PORT}`,
  '--remote-allow-origins=*',
  `--user-data-dir=${profileDir}`,
  'about:blank',
];

const brave = spawn('/opt/brave.com/brave/brave', braveArgs, {
  env: { ...process.env, DISPLAY: DISPLAY_NUM, LIBGL_ALWAYS_SOFTWARE: '1', GALLIUM_DRIVER: 'llvmpipe' },
  stdio: 'ignore',
});

let cleaned = false;
function cleanup() {
  if (cleaned) return;
  cleaned = true;
  try { brave.kill('SIGTERM'); } catch {}
  try { xvfb.kill('SIGTERM'); } catch {}
  setTimeout(() => {
    try { brave.kill('SIGKILL'); } catch {}
    try { xvfb.kill('SIGKILL'); } catch {}
    try { fs.rmSync(profileDir, { recursive: true, force: true }); } catch {}
  }, 400);
}
process.on('exit', cleanup);

async function waitForCdp(port, timeoutMs = 15000) {
  const start = Date.now();
  while (Date.now() - start < timeoutMs) {
    try {
      const res = await fetch(`http://127.0.0.1:${port}/json/list`);
      if (res.ok) {
        const list = await res.json();
        const page = list.find(t => t.type === 'page' && t.webSocketDebuggerUrl);
        if (page) return page;
      }
    } catch {}
    await new Promise(r => setTimeout(r, 200));
  }
  throw new Error(`CDP did not start on port ${port}`);
}

class Cdp {
  constructor(wsUrl) {
    this.ws = new WebSocket(wsUrl);
    this.id = 1;
    this.pending = new Map();
    this.listeners = [];
    this.readyP = new Promise((res, rej) => {
      this.ws.addEventListener('open', res);
      this.ws.addEventListener('error', rej);
    });
    this.ws.addEventListener('message', ev => {
      const m = JSON.parse(ev.data);
      if (m.id && this.pending.has(m.id)) {
        const { res, rej } = this.pending.get(m.id);
        this.pending.delete(m.id);
        if (m.error) rej(new Error(m.error.message));
        else res(m.result);
      } else if (m.method) {
        for (const fn of this.listeners) fn(m);
      }
    });
  }
  send(method, params = {}, sessionId = undefined) {
    const id = this.id++;
    const payload = sessionId ? { id, method, params, sessionId } : { id, method, params };
    return new Promise((res, rej) => {
      this.pending.set(id, { res, rej });
      this.ws.send(JSON.stringify(payload));
    });
  }
  onEvent(fn) { this.listeners.push(fn); }
  close() { try { this.ws.close(); } catch {} }
}

(async () => {
  const page = await waitForCdp(CDP_PORT);
  const cdp = new Cdp(page.webSocketDebuggerUrl);
  await cdp.readyP;

  let sawGpuGl = false;
  let sawWorkerReadyGl = false;
  let sawEnterGame = false;
  let sawMapGen = false;
  let sawFallbackInPlace = false;
  let navCount = 0;
  const http404s = [];
  const moduleErrors = [];

  cdp.onEvent(async (msg) => {
    if (msg.method === 'Target.attachedToTarget') {
      const { sessionId, targetInfo } = msg.params;
      if (targetInfo.type === 'worker') {
        try {
          await cdp.send('Runtime.enable', {}, sessionId);
          await cdp.send('Log.enable', {}, sessionId);
          if (SIMULATE_WEBGPU_FAIL) {
            await cdp.send('Runtime.evaluate', {
              expression: `if (navigator.gpu) {
                navigator.gpu.requestAdapter = async () => ({
                  info: {},
                  features: new Set(),
                  limits: {},
                  requestDevice: async () => { throw new Error('simulated WebGPU requestDevice failure'); }
                });
              }`
            }, sessionId);
          }
          await cdp.send('Runtime.runIfWaitingForDebugger', {}, sessionId);
        } catch {}
      }
    } else if (msg.method === 'Page.frameNavigated' && !msg.params.frame.parentId) {
      if (msg.params.frame.url !== 'about:blank') navCount++;
    } else if (msg.method === 'Network.responseReceived') {
      const r = msg.params.response;
      if (r.status === 404 && /krunk|127\.0\.0\.1/.test(r.url)) {
        http404s.push(r.url);
      }
    } else if (msg.method === 'Runtime.consoleAPICalled') {
      const text = (msg.params.args || []).map(a => a.value !== undefined ? String(a.value) : (a.description || '')).join(' ');
      if (/^gpu:\s*Gl\b/.test(text)) sawGpuGl = true;
      if (/krunker worker ready Gl\b/.test(text)) sawWorkerReadyGl = true;
      if (/kr-boot enter_game\b/.test(text)) sawEnterGame = true;
      if (/generated:\s*\d+\s*objects,\s*\d+\s*render items/.test(text)) sawMapGen = true;
      if (/switching to WebGL2 in-place|falling back to WebGL2 in-place/.test(text)) sawFallbackInPlace = true;
      if (/Failed to fetch dynamically imported module/i.test(text)) moduleErrors.push(text);
    }
  });

  await cdp.send('Page.enable');
  await cdp.send('Network.enable');
  await cdp.send('Runtime.enable');
  await cdp.send('Log.enable');
  await cdp.send('Target.setAutoAttach', {
    autoAttach: true,
    waitForDebuggerOnStart: SIMULATE_WEBGPU_FAIL,
    flatten: true,
  });

  await cdp.send('Page.navigate', { url: URL_TARGET });

  const deadline = Date.now() + (REQUIRE_ENTER_GAME ? 30000 : 18000);
  while (Date.now() < deadline) {
    if (sawGpuGl && sawWorkerReadyGl && (!REQUIRE_ENTER_GAME || (sawEnterGame && sawMapGen))) {
      break;
    }
    await new Promise(r => setTimeout(r, 250));
  }

  // Verify canvas dimensions and screenshot non-empty
  const canvasInfo = (await cdp.send('Runtime.evaluate', {
    returnByValue: true,
    expression: `(() => {
      const c = document.getElementById('game-canvas');
      return {
        exists: !!c,
        w: c ? c.width : 0,
        h: c ? c.height : 0,
        krBackend: sessionStorage.getItem('kr_backend'),
      };
    })()`
  })).result.value;

  const shot = await cdp.send('Page.captureScreenshot', { format: 'png' });
  const shotBytes = Buffer.from(shot.data, 'base64').length;

  const checks = {
    url: URL_TARGET,
    sawGpuGl,
    sawWorkerReadyGl,
    sawMapGen,
    sawEnterGame,
    sawFallbackInPlace,
    navCount,
    http404s,
    moduleErrors,
    canvasInfo,
    screenshotPngBytes: shotBytes,
  };

  console.log(JSON.stringify(checks, null, 2));

  const failures = [];
  if (!sawGpuGl) failures.push('missing gpu: Gl log');
  if (!sawWorkerReadyGl) failures.push('missing krunker worker ready Gl log');
  if (http404s.length > 0) failures.push(`HTTP 404s: ${http404s.join(', ')}`);
  if (moduleErrors.length > 0) failures.push(`module errors: ${moduleErrors.join('; ')}`);
  if (!canvasInfo.exists || canvasInfo.w <= 0 || canvasInfo.h <= 0) failures.push(`invalid canvas: ${JSON.stringify(canvasInfo)}`);
  if (shotBytes < 4000) failures.push(`blank screenshot (${shotBytes} B)`);
  if (REQUIRE_ENTER_GAME && !sawEnterGame) failures.push('did not reach kr-boot enter_game');
  if (REQUIRE_ENTER_GAME && !sawMapGen) failures.push('did not observe map generation');
  if (SIMULATE_WEBGPU_FAIL && navCount > 1) failures.push(`fallback triggered full page reload (navCount=${navCount})`);

  cdp.close();
  cleanup();
  if (failures.length > 0) {
    console.error('FAIL:', failures.join(' | '));
    process.exit(1);
  }
  console.log('PASS: WebGL2 pipeline regression check succeeded');
  process.exit(0);
})().catch(err => {
  console.error('ERROR:', err);
  cleanup();
  process.exit(1);
});
