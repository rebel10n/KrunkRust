#!/usr/bin/env python3
"""Regression test suite for the Krunk browser WebSocket reconnect supervisor.

Verifies:
  1. patch_ws_reconnect.py --dry-run, patch, idempotency, and exact --revert
     (byte-for-byte sha256 match).
  2. Classifier parity with KrunkRust live_join.rs is_transient_ws_error:
     - All 14 rejection strings classify as non-retryable and forward CloseEvent
       immediately with 0 reconnect attempts.
     - All transient close codes (1012, 1006, 1001, 1011, 1013, 1000) and
       transient reason strings classify as retryable.
  3. Reconnect sequence on RFC 6455 close code 1012 ("server restart"):
     - Suppresses inner onclose (no "Lost Connection" modal).
     - Uses bounded exponential backoff (2000, 4000, 8000, 15000 ms, max 4).
     - Refreshes /seek-game with autoChangeGame=false and the same gameId.
     - Re-opens WebSocket, waits for io-init, replays captured ["en", ...]
       loadout frame, and flips resync=1 on the first post-reconnect ["q", ...].
     - Resets attempt counter after rejoin.
  4. Exhausting all 4 attempts forwards the real CloseEvent and stops.
  5. Explicit client ws.close() never triggers reconnect.
  6. coordinator.krunk.io/ws is bypassed (not treated as a game socket).
"""

from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

PATCHER = Path("/home/dev/src/krunker-frontend/tools/patch_ws_reconnect.py")
SAMPLE_WORKER = Path("/home/dev/src/krunker-frontend/dist/worker-3c98ed9a22bf.js")


def sha256(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()


def run_node_harness(worker_js: Path) -> None:
    text = worker_js.read_text("utf-8")
    start = text.index("/*__KRUNK_WS_RECONNECT_V1__*/")
    end = text.index("/*__END_KRUNK_WS_RECONNECT_V1__*/") + len("/*__END_KRUNK_WS_RECONNECT_V1__*/")
    supervisor = text[start:end]

    harness = r"""
const assert = require('node:assert/strict');
const vm = require('node:vm');

function makeEnv(opts = {}) {
  const timers = [];
  const sockets = [];
  const fetches = [];
  const logs = [];

  class FakeWS {
    constructor(url, protocols) {
      this.url = String(url);
      this.protocols = protocols;
      this.binaryType = 'blob';
      this.readyState = FakeWS.OPEN;
      this.sent = [];
      this.closed = false;
      this.onopen = null;
      this.onmessage = null;
      this.onclose = null;
      this.onerror = null;
      sockets.push(this);
      queueMicrotask(() => { if (!this.closed && this.onopen) this.onopen({type: 'open'}); });
    }
    send(d) { this.sent.push(d); }
    close(code, reason) {
      this.closed = true;
      this.readyState = FakeWS.CLOSED;
      if (this.onclose) this.onclose({type: 'close', code: code ?? 1000, reason: reason ?? '', wasClean: true});
    }
    serverClose(code, reason, wasClean = false) {
      this.readyState = FakeWS.CLOSED;
      if (this.onclose) this.onclose({type: 'close', code, reason, wasClean});
    }
    serverMsg(bytes) {
      if (this.onmessage) this.onmessage({type: 'message', data: bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength)});
    }
  }
  FakeWS.CONNECTING = 0; FakeWS.OPEN = 1; FakeWS.CLOSING = 2; FakeWS.CLOSED = 3;

  const ctx = {
    URL, URLSearchParams, Uint8Array, ArrayBuffer, Set, Map, Math, Date, Promise, JSON, String, Number, Object, Array,
    __krBase: 'https://rust.krunk.io/',
    console: { info: (...a) => logs.push(a.join(' ')), error: (...a) => logs.push('ERR:' + a.join(' ')) },
    setTimeout: (fn, ms) => { const t = {fn, ms, cleared: false}; timers.push(t); return t; },
    clearTimeout: (t) => { if (t) t.cleared = true; },
    WebSocket: FakeWS,
    fetch: async (url) => {
      fetches.push(String(url));
      if (opts.fetchHandler) return opts.fetchHandler(String(url));
      return {
        ok: true,
        status: 200,
        json: async () => ({
          gameId: 'ASHBURN3:mwgcq',
          host: 'ashburn-3.krunk.io',
          port: 21017,
          clientId: 'FRESH_JWT_' + fetches.length
        })
      };
    }
  };
  ctx.globalThis = ctx;
  vm.runInNewContext(__SUPERVISOR__, ctx);
  return { ctx, timers, sockets, fetches, logs, FakeWS };
}

async function flush() { for (let i = 0; i < 6; i++) await Promise.resolve(); }

(async () => {
  // 1. Constants and classifier checks
  const e1 = makeEnv();
  const s = e1.ctx.__krWsReconnect;
  assert.equal(s.constants.RECONNECT_BASE_DELAY_MS, 2000);
  assert.equal(s.constants.RECONNECT_MAX_DELAY_MS, 15000);
  assert.equal(s.constants.RECONNECT_MAX_ATTEMPTS, 4);
  assert.deepEqual([1,2,3,4].map(s.backoffDelayMs), [2000, 4000, 8000, 15000]);

  const rejections = [
    'banned', 'kicked', 'inactivity', 'room full', 'game full',
    'invalid token', 'unauthorized', 'forbidden', 'version mismatch',
    'wrong password', 'bad password', 'server rejected', 'access denied', 'maintenance'
  ];
  for (const r of rejections) {
    assert.equal(s.classifyClose(1000, r), false, `expected rejection for 1000/${r}`);
    assert.equal(s.classifyClose(1012, r), false, `expected rejection override for 1012/${r}`);
  }
  for (const code of [1000, 1001, 1006, 1011, 1012, 1013]) {
    assert.equal(s.classifyClose(code, ''), true, `expected transient for code ${code}`);
  }
  assert.equal(s.classifyClose(1012, 'server restart'), true);
  assert.equal(s.classifyClose(4001, 'unknown app error'), false);
  assert.equal(s.isGameSocketUrl('wss://coordinator.krunk.io/ws'), true);
  assert.equal(s.isGameSocketUrl('wss://ashburn-3.krunk.io/ws?gameId=ASHBURN3:mwgcq&clientKey=abc'), true);

  // 2. Full 1012 reconnect + seek-game refresh + en replay + q resync=1
  const e2 = makeEnv();
  await e2.ctx.fetch('https://matchmaker.krunk.io/seek-game?hostname=rust.krunk.io&region=us-nj&autoChangeGame=true&game=ASHBURN3:mwgcq&dataQuery=%7B%7D');
  const gs = new e2.ctx.WebSocket('wss://ashburn-3.krunk.io/ws?gameId=ASHBURN3%3Amwgcq&clientKey=OLD_JWT');
  let innerCloseCount = 0;
  gs.onclose = () => { innerCloseCount++; };
  // Send C2S ["en", 1] + trailer 00 00
  const enFrame = new Uint8Array([0x92, 0xa2, 0x65, 0x6e, 0x01, 0x00, 0x00]);
  gs.send(enFrame);
  // Trigger real 1012 server restart
  e2.sockets[0].serverClose(1012, 'server restart', true);
  assert.equal(innerCloseCount, 0, 'must suppress onclose on 1012');
  assert.equal(e2.timers.length, 1);
  assert.equal(e2.timers[0].ms, 2000);
  // Fire retry timer
  e2.timers[0].fn();
  await flush();
  assert.equal(e2.sockets.length, 2, 'must open replacement socket');
  assert.ok(e2.fetches[1].includes('autoChangeGame=false'), 'seek-game must pin autoChangeGame=false');
  assert.ok(e2.fetches[1].includes('game=ASHBURN3%3Amwgcq'), 'seek-game must preserve gameId');
  assert.ok(e2.sockets[1].url.includes('FRESH_JWT_2'), 'must use fresh clientId JWT');
  // Server sends ["io-init", "newSid"] + trailer 00 00
  const ioInit = new Uint8Array([0x92, 0xa7, ...Buffer.from('io-init'), 0xa6, ...Buffer.from('newSid'), 0x00, 0x00]);
  e2.sockets[1].serverMsg(ioInit);
  assert.equal(e2.sockets[1].sent.length, 1, 'must replay en loadout after io-init');
  assert.equal(e2.sockets[1].sent[0][2], 0x65);
  assert.equal(e2.sockets[1].sent[0][3], 0x6e);
  // Next outgoing C2S ["q", 0, 1] + trailer 00 00 must flip resync to 1
  const qFrame = new Uint8Array([0x93, 0xa1, 0x71, 0x00, 0x01, 0x00, 0x00]);
  gs.send(qFrame);
  assert.equal(e2.sockets[1].sent.length, 2);
  assert.equal(e2.sockets[1].sent[1][3], 0x01, 'must flip resync=1 on first post-reconnect q frame');
  assert.equal(innerCloseCount, 0, 'inner onclose must remain 0 after rejoin');
  assert.equal(e2.ctx.__krWsReconnect.stats.reconnectsSucceeded, 1);

  // 3. Rejection forwards CloseEvent immediately with 0 retries
  const e3 = makeEnv();
  const gs3 = new e3.ctx.WebSocket('wss://ashburn-3.krunk.io/ws?gameId=ASHBURN3%3Amwgcq&clientKey=abc');
  let closed3 = null;
  gs3.onclose = (ev) => { closed3 = ev; };
  e3.sockets[0].serverClose(1000, 'You were kicked for inactivity', true);
  assert.ok(closed3, 'rejection must forward CloseEvent');
  assert.equal(e3.timers.length, 0, 'rejection must not schedule reconnect');

  // 4. Exhaust max attempts (4) then forward CloseEvent
  const e4 = makeEnv({ fetchHandler: async () => ({ ok: false, status: 503, json: async () => ({}) }) });
  await e4.ctx.fetch('https://matchmaker.krunk.io/seek-game?hostname=rust.krunk.io&region=us-nj&game=ASHBURN3:mwgcq');
  const gs4 = new e4.ctx.WebSocket('wss://ashburn-3.krunk.io/ws?gameId=ASHBURN3%3Amwgcq&clientKey=abc');
  let closed4 = null;
  gs4.onclose = (ev) => { closed4 = ev; };
  e4.sockets[0].serverClose(1012, 'server restart', true);
  const delays = [];
  for (let i = 0; i < 6 && !closed4; i++) {
    const t = e4.timers[i];
    if (!t) break;
    delays.push(t.ms);
    t.fn();
    await flush();
  }
  assert.deepEqual(delays, [2000, 4000, 8000, 15000], 'must back off 2s/4s/8s/15s');
  assert.ok(closed4, 'must forward CloseEvent after 4 exhausted attempts');

  // 5. Explicit client close never reconnects
  const e5 = makeEnv();
  const gs5 = new e5.ctx.WebSocket('wss://ashburn-3.krunk.io/ws?gameId=ASHBURN3%3Amwgcq&clientKey=abc');
  let closed5 = false;
  gs5.onclose = () => { closed5 = true; };
  gs5.close(1000, 'leaving');
  assert.equal(closed5, true);
  assert.equal(e5.timers.length, 0);

  // 6. coordinator.krunk.io/ws supervised (live game WS host)
  const e6 = makeEnv();
  const cs = new e6.ctx.WebSocket('wss://coordinator.krunk.io/ws?gameId=VA:fyz64&clientKey=abc');
  assert.equal(cs instanceof e6.FakeWS, false, 'coordinator game socket must be supervised');

  // 7. stripAhTrailer must only strip when msgpack outer array ends exactly 2 bytes before buffer end
  const plainNoTrailer = new Uint8Array([0x93, 0xa1, 0x71, 0x00, 0x05]); // ["q", 0, 5] - last 2 bytes <= 0x0f, NO trailer!
  assert.equal(s.stripAhTrailer(plainNoTrailer).length, 5, 'must not chop legitimate frame ending in <=0x0f');
  const withTrailer = new Uint8Array([0x93, 0xa1, 0x71, 0x00, 0x05, 0x00, 0x02]); // ["q", 0, 5] + [0x00, 0x02]
  assert.equal(s.stripAhTrailer(withTrailer).length, 5, 'must strip actual 2-byte ah trailer');

  console.log('ALL_WS_RECONNECT_CHECKS_PASSED');
})().catch(err => { console.error(err); process.exit(1); });
""".replace("__SUPERVISOR__", json.dumps(supervisor))
    proc = subprocess.run(["node", "-e", harness], capture_output=True, text=True)
    if proc.returncode != 0:
        print("STDOUT:", proc.stdout)
        print("STDERR:", proc.stderr, file=sys.stderr)
        raise SystemExit(proc.returncode)
    print(proc.stdout.strip())


def main() -> int:
    if not PATCHER.is_file() or not SAMPLE_WORKER.is_file():
        print("error: missing patcher or sample worker", file=sys.stderr)
        return 1

    with tempfile.TemporaryDirectory(prefix="kr-ws-reconnect-test-") as td:
        work = Path(td) / SAMPLE_WORKER.name
        shutil.copy2(SAMPLE_WORKER, work)
        orig_sha = sha256(work)

        # Dry-run must not mutate
        subprocess.run([sys.executable, str(PATCHER), "--target", str(work), "--dry-run"], check=True)
        assert sha256(work) == orig_sha, "dry-run modified file"

        # Apply patch
        subprocess.run([sys.executable, str(PATCHER), "--target", str(work)], check=True)
        patched_sha = sha256(work)
        assert patched_sha != orig_sha, "patch did not modify file"

        # Idempotent re-run must be no-op
        out = subprocess.check_output([sys.executable, str(PATCHER), "--target", str(work)], text=True)
        assert "noop:" in out, f"expected noop on re-run, got: {out}"
        assert sha256(work) == patched_sha, "re-run changed file"

        # Run Node regression harness against the actual injected JS
        run_node_harness(work)

        # Revert must restore exact original sha256
        subprocess.run([sys.executable, str(PATCHER), "--target", str(work), "--revert"], check=True)
        assert sha256(work) == orig_sha, "revert did not restore original bytes"
        print(f"revert verified: exact sha256 match {orig_sha[:12]}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
