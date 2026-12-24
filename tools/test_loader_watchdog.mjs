#!/usr/bin/env node
/**
 * Regression test for tools/patch_loader_watchdog.py.
 * Runs against a temp copy of index.html (never mutates dist/ in place).
 *
 * Usage:
 *   node tools/test_loader_watchdog.mjs [path/to/index.html]
 */
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import vm from 'node:vm';

const srcIndex = process.argv[2] || '/home/dev/src/krunker-frontend/dist/index.html';
const patcher = new URL('./patch_loader_watchdog.py', import.meta.url).pathname;
const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'kr-watchdog-test-'));
const tmpIndex = path.join(tmpDir, 'index.html');

try {
  fs.copyFileSync(srcIndex, tmpIndex);
  const origHtml = fs.readFileSync(tmpIndex, 'utf8');

  // 1. Insert watchdog and verify idempotency.
  execFileSync('python3', [patcher, '--index', tmpIndex], { stdio: 'pipe' });
  const once = fs.readFileSync(tmpIndex, 'utf8');
  assert.ok(once.includes('/*__KRUNK_LOADER_WATCHDOG_V1__*/'), 'marker missing after patch');
  assert.ok(once.length > origHtml.length, 'patched HTML should grow');

  execFileSync('python3', [patcher, '--index', tmpIndex], { stdio: 'pipe' });
  const twice = fs.readFileSync(tmpIndex, 'utf8');
  assert.equal(once, twice, 'patcher must be idempotent');

  execFileSync('python3', [patcher, '--check', tmpIndex], { stdio: 'pipe' });

  // Extract watchdog script body.
  const m = once.match(/<script>(\/\*__KRUNK_LOADER_WATCHDOG_V1__\*\/[\s\S]*?)<\/script>/);
  assert.ok(m, 'could not extract watchdog script');
  const scriptSrc = m[1];

  function makeEnv(initialStorage = {}) {
    const store = new Map(Object.entries(initialStorage));
    const timers = [];
    const intervals = [];
    let nextId = 1;
    let reloaded = 0;
    const listeners = [];
    const children = [];

    const loadingMsg = { textContent: 'Loading Assets' };
    const loadingErr = { textContent: '' };
    const cog = { style: { display: '' } };
    const dl = { tagName: 'A', className: 'dl' };
    const classSet = new Set();

    const loading = {
      classList: {
        add(c) { classSet.add(c); },
        remove(c) { classSet.delete(c); },
        contains(c) { return classSet.has(c); },
      },
      querySelector(sel) {
        if (sel === '.msg') return loadingMsg;
        if (sel === '.err') return loadingErr;
        if (sel === '.cog') return cog;
        if (sel === '.dl') return dl;
        if (sel === '.kr-retry') return children.find((c) => c.className && c.className.includes('kr-retry')) || null;
        return null;
      },
      insertBefore(el) {
        children.push(el);
      },
    };

    const document = {
      getElementById(id) { return id === 'loading' ? loading : null; },
      createElement(tag) {
        return { tagName: tag.toUpperCase(), style: {}, className: '', type: '', textContent: '', onclick: null };
      },
    };

    const window = {
      __krCaps: { tooOld: '' },
      krunkerShell: null,
      addEventListener(type, fn, capture) {
        listeners.push({ type, fn, capture: !!capture });
      },
    };

    const ctx = vm.createContext({
      window,
      document,
      location: { reload() { reloaded++; } },
      sessionStorage: {
        getItem(k) { return store.has(k) ? store.get(k) : null; },
        setItem(k, v) { store.set(k, String(v)); },
        removeItem(k) { store.delete(k); },
      },
      console: { warn() {}, error() {} },
      Date,
      JSON,
      setTimeout(fn, ms) {
        const id = nextId++;
        timers.push({ id, fn, ms, cleared: false });
        return id;
      },
      clearTimeout(id) {
        const t = timers.find((x) => x.id === id);
        if (t) t.cleared = true;
      },
      setInterval(fn, ms) {
        const id = nextId++;
        intervals.push({ id, fn, ms, cleared: false });
        return id;
      },
      clearInterval(id) {
        const t = intervals.find((x) => x.id === id);
        if (t) t.cleared = true;
      },
    });

    vm.runInContext(scriptSrc, ctx);

    return {
      window,
      loading,
      loadingMsg,
      loadingErr,
      cog,
      children,
      store,
      timers,
      intervals,
      get reloaded() { return reloaded; },
      fireScriptError(src) {
        for (const l of listeners) {
          if (l.type === 'error' && l.capture) {
            l.fn({ target: { tagName: 'SCRIPT', src, getAttribute() { return src; } } });
          }
        }
      },
      runTimersAt(ms) {
        for (const t of timers) {
          if (!t.cleared && t.ms === ms) t.fn();
        }
      },
      runTimersUpTo(maxMs) {
        for (const t of timers) {
          if (!t.cleared && t.ms <= maxMs) t.fn();
        }
      },
    };
  }

  // 2. Capture-phase script error triggers auto-retry when budget remains.
  {
    const env = makeEnv();
    env.fireScriptError('https://rust.krunk.io/main-e740f960c052.js');
    assert.match(env.loadingMsg.textContent, /Retrying asset load \(1\/2\)/);
    assert.match(env.loadingErr.textContent, /main-e740f960c052\.js/);
    assert.equal(env.window.__krLoaderWatchdog.isShown(), false);
    env.runTimersUpTo(1000);
    assert.equal(env.reloaded, 1, 'should reload after backoff');
  }

  // 3. Exhausted retry budget renders error + failed URL + clickable Retry button.
  {
    const env = makeEnv({ kr_loader_retry_v1: JSON.stringify({ n: 2, t: Date.now() }) });
    env.fireScriptError('https://rust.krunk.io/main-e740f960c052.js');
    assert.equal(env.window.__krLoaderWatchdog.isShown(), true);
    assert.equal(env.loadingMsg.textContent, 'Failed to load game assets');
    assert.match(env.loadingErr.textContent, /main-e740f960c052\.js/);
    assert.equal(env.cog.style.display, 'none');
    const btn = env.children.find((c) => c.className && c.className.includes('kr-retry'));
    assert.ok(btn, 'Retry button must be rendered');
    btn.onclick();
    assert.equal(env.store.has('kr_loader_retry_v1'), false, 'Retry must reset retry counter');
    assert.equal(env.reloaded, 1, 'Retry must reload page');
  }

  // 4. Timeout watchdog fires if main never executes (e.g. hung module fetch).
  {
    const env = makeEnv({ kr_loader_retry_v1: JSON.stringify({ n: 2, t: Date.now() }) });
    env.runTimersAt(15000);
    assert.equal(env.window.__krLoaderWatchdog.isShown(), true);
    assert.equal(env.loadingMsg.textContent, 'Failed to load game assets');
    assert.match(env.loadingErr.textContent, /Timed out waiting for main bundle/);
    assert.match(env.loadingErr.textContent, /Loading Assets/);
  }

  // 5. Healthy boot cancels watchdog and clears retry counter.
  {
    const env = makeEnv({ kr_loader_retry_v1: JSON.stringify({ n: 1, t: Date.now() }) });
    env.loading.classList.add('hidden');
    env.window.krunkerShell = { ready: true };
    for (const iv of env.intervals) iv.fn();
    assert.equal(env.window.__krLoaderWatchdog.isDone(), true);
    assert.equal(env.store.has('kr_loader_retry_v1'), false);
    assert.equal(env.window.__krLoaderWatchdog.isShown(), false);
  }

  // 6. Verify sdkguard ordering invariant still holds in patched HTML.
  const sdkPos = once.indexOf('sdkguard-');
  const firstCallPos = once.indexOf('__krSdkScript(');
  assert.ok(sdkPos !== -1 && firstCallPos !== -1 && sdkPos < firstCallPos, 'sdkguard must precede __krSdkScript');

  console.log('ok: all 6 loader watchdog regression assertions passed');
} finally {
  fs.rmSync(tmpDir, { recursive: true, force: true });
}
