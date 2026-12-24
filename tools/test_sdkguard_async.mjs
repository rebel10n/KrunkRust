#!/usr/bin/env node
/**
 * Regression test for tools/patch_sdkguard_async.py.
 * Runs against a temp copy of index.html + sdkguard (never mutates dist/).
 *
 * Explicitly verifies that the main thread is NOT blocked during SDK fetches
 * (a setTimeout callback fires while the fetch is still pending), that scripts
 * execute strictly in call order even when fetches finish out of order, and
 * that AbortController timeouts and HTTP errors fail open.
 *
 * Usage:
 *   node tools/test_sdkguard_async.mjs [path/to/dist]
 */
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import vm from 'node:vm';

const srcDist = process.argv[2] || '/home/dev/src/krunker-frontend/dist';
const patcher = new URL('./patch_sdkguard_async.py', import.meta.url).pathname;
const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'kr-sdkguard-test-'));

try {
  fs.copyFileSync(path.join(srcDist, 'index.html'), path.join(tmpDir, 'index.html'));

  // 1. Patch and verify idempotency.
  execFileSync('python3', [patcher, '--dist', tmpDir], { stdio: 'pipe' });
  const onceHtml = fs.readFileSync(path.join(tmpDir, 'index.html'), 'utf8');
  execFileSync('python3', [patcher, '--dist', tmpDir], { stdio: 'pipe' });
  const twiceHtml = fs.readFileSync(path.join(tmpDir, 'index.html'), 'utf8');
  assert.equal(onceHtml, twiceHtml, 'patcher must be idempotent');
  execFileSync('python3', [patcher, '--check', tmpDir], { stdio: 'pipe' });

  const sdkMatch = onceHtml.match(/sdkguard-([0-9a-f]{12})\.js/);
  assert.ok(sdkMatch, 'patched index.html must reference hashed sdkguard');
  const sdkPath = path.join(tmpDir, sdkMatch[0]);
  const sdkSrc = fs.readFileSync(sdkPath, 'utf8');

  // 2. Assert no sync XHR survives and AbortController is present.
  assert.equal(sdkSrc.includes('XMLHttpRequest'), false, 'sdkguard must not use XMLHttpRequest');
  assert.ok(sdkSrc.includes('AbortController'), 'sdkguard must use AbortController');
  assert.ok(onceHtml.includes('/*__KRUNK_SDK_READY_GATE__*/'), 'index.html must include boot gate');
  assert.ok(onceHtml.includes('/*__KRUNK_MAIN_GATE__*/'), 'index.html must include main gate');
  assert.ok(onceHtml.includes('frvr-sdk.min-'), 'frvr-sdk ref must remain');
  assert.ok(onceHtml.includes('frvr-channel-web.min-'), 'frvr-channel-web ref must remain');

  function makeEnv(fetchImpl, timeoutMs) {
    const appended = [];
    const errors = [];
    let xhrConstructed = false;

    const document = {
      baseURI: 'https://rust.krunk.io/',
      head: {
        appendChild(el) {
          appended.push(el);
        },
      },
      createElement(tag) {
        return { tagName: tag.toUpperCase(), text: '', src: '', type: '' };
      },
    };

    const g = {
      document,
      location: { href: 'https://rust.krunk.io/', hostname: 'rust.krunk.io' },
      URL,
      Map,
      Date,
      Promise,
      AbortController,
      setTimeout,
      clearTimeout,
      fetch: fetchImpl,
      console: {
        error(...args) { errors.push(args.join(' ')); },
        warn() {},
        log() {},
      },
      XMLHttpRequest: function () {
        xhrConstructed = true;
        throw new Error('XMLHttpRequest must never be called');
      },
    };
    g.globalThis = g;
    if (timeoutMs !== undefined) g.__krSdkTimeoutMs = timeoutMs;

    const ctx = vm.createContext(g);
    vm.runInContext(sdkSrc, ctx);
    return { g, appended, errors, get xhrConstructed() { return xhrConstructed; } };
  }

  // 3. Main thread is NOT blocked during an in-flight SDK fetch (setTimeout fires while pending).
  {
    let releaseFetch;
    const fetchPromise = new Promise((resolve) => {
      releaseFetch = () => resolve({ ok: true, status: 200, text: async () => '/* sdk ok */' });
    });
    const env = makeEnv(() => fetchPromise, 5000);
    const p = env.g.__krSdkScript('./libs/frvr-sdk.min-af4d71532f5f.js');

    let timerFiredWhilePending = false;
    await new Promise((resolve) => {
      setTimeout(() => {
        timerFiredWhilePending = env.appended.length === 0;
        resolve();
      }, 20);
    });
    assert.equal(timerFiredWhilePending, true, 'setTimeout callback must fire while SDK fetch is still pending');
    assert.equal(env.xhrConstructed, false, 'XMLHttpRequest must never be constructed');

    releaseFetch();
    await p;
    assert.equal(env.appended.length, 1, 'script should be appended after fetch resolves');
    assert.ok(env.appended[0].text.includes('/* sdk ok */'), 'script text must match fetched body');
  }

  // 4. Out-of-order fetch completion still executes scripts strictly in call order.
  {
    const resolvers = {};
    const env = makeEnv((url) => new Promise((resolve) => {
      resolvers[url] = (body) => resolve({ ok: true, status: 200, text: async () => body });
    }), 5000);

    const p1 = env.g.__krSdkScript('./libs/frvr-sdk.min-af4d71532f5f.js');
    const p2 = env.g.__krSdkScript('./libs/frvr-channel-web.min-16a001ebdf89.js');

    // Resolve the second script FIRST.
    resolvers['https://rust.krunk.io/libs/frvr-channel-web.min-16a001ebdf89.js']('/* channel */');
    await new Promise((r) => setTimeout(r, 15));
    assert.equal(env.appended.length, 0, 'second script must wait for first script');

    // Resolve the first script SECOND.
    resolvers['https://rust.krunk.io/libs/frvr-sdk.min-af4d71532f5f.js']('/* sdk */');
    await Promise.all([p1, p2, env.g.__krSdkReady]);

    assert.equal(env.appended.length, 2, 'both scripts must be appended');
    assert.ok(env.appended[0].text.includes('/* sdk */'), 'first appended script must be frvr-sdk');
    assert.ok(env.appended[1].text.includes('/* channel */'), 'second appended script must be frvr-channel');
  }

  // 5. Hung fetch aborts via AbortController timeout and fails open without blocking.
  {
    let aborted = false;
    const env = makeEnv((_url, init) => new Promise((_resolve, reject) => {
      if (init && init.signal) {
        init.signal.addEventListener('abort', () => {
          aborted = true;
          const e = new Error('The operation was aborted.');
          e.name = 'AbortError';
          reject(e);
        });
      }
    }), 60);

    let tickCount = 0;
    const iv = setInterval(() => { tickCount++; }, 15);
    const p = env.g.__krSdkScript('./libs/frvr-sdk.min-af4d71532f5f.js');
    await p;
    clearInterval(iv);

    assert.equal(aborted, true, 'hung fetch must be aborted by AbortController');
    assert.ok(tickCount >= 2, `event loop must keep ticking while fetch hangs (ticks=${tickCount})`);
    assert.equal(env.appended.length, 0, 'timed-out script must not be appended');
    assert.equal(env.errors.length, 1, 'timeout must log console.error');
    assert.match(env.errors[0], /timeout after 60ms/);
    assert.equal(env.g.__krSdkGuard.errors.length, 1, 'timeout must be recorded in __krSdkGuard.errors');
  }

  // 6. HTTP 500 error fails open and does not prevent the next script from executing.
  {
    const env = makeEnv((url) => {
      if (url.includes('frvr-sdk')) {
        return Promise.resolve({ ok: false, status: 500, text: async () => 'err' });
      }
      return Promise.resolve({ ok: true, status: 200, text: async () => '/* channel ok */' });
    }, 5000);

    const p1 = env.g.__krSdkScript('./libs/frvr-sdk.min-af4d71532f5f.js');
    const p2 = env.g.__krSdkScript('./libs/frvr-channel-web.min-16a001ebdf89.js');
    await Promise.all([p1, p2, env.g.__krSdkReady]);

    assert.equal(env.errors.length, 1);
    assert.match(env.errors[0], /HTTP 500/);
    assert.equal(env.appended.length, 1, 'second script must still execute after first returns HTTP 500');
    assert.ok(env.appended[0].text.includes('/* channel ok */'));
  }

  console.log('ok: all 6 async sdkguard regression assertions passed');
} finally {
  fs.rmSync(tmpDir, { recursive: true, force: true });
}
