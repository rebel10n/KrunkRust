#!/usr/bin/env node
// Pure Node regression test for tools/patch_pointer_lock_shim.py (ACTIVE / V3 state machine).
// Extracts the ACTIVE_REPLACEMENTS snippets directly from patch_pointer_lock_shim.py via python3
// and drives them inside a deterministic mock DOM/event harness. Zero npm dependencies.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PATCHER = path.join(__dirname, "patch_pointer_lock_shim.py");

// Load ACTIVE_REPLACEMENTS (V3) straight from patch_pointer_lock_shim.py so the test
// always exercises the real shim code, never a hand-copied duplicate.
const pyOut = execFileSync(
  "python3",
  [
    "-c",
    `import importlib.util, json, sys
spec = importlib.util.spec_from_file_location("plshim", sys.argv[1])
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
print(json.dumps({name: repl for name, _orig, repl in mod.ACTIVE_REPLACEMENTS}))
`,
    PATCHER,
  ],
  { encoding: "utf8" }
);
const V2 = JSON.parse(pyOut);

function makeHarness({ rejectWith = null, autoLockOnReq = true, deferPromise = false } = {}) {
  let nowMs = 1_000_000;
  const origDateNow = Date.now;
  const origPerfNow = performance.now.bind(performance);

  const listeners = { doc: new Map(), win: new Map() };
  const addListener = (bucket, ev, fn) => {
    if (!bucket.has(ev)) bucket.set(ev, []);
    bucket.get(ev).push(fn);
  };
  const emit = (bucket, ev, arg = {}) => {
    for (const fn of bucket.get(ev) || []) fn(arg);
  };

  let lockReqs = 0;
  let exitCalls = 0;
  const reqLog = [];
  const deferreds = [];

  const canvas = {
    tagName: "CANVAS",
    style: { cursor: "default" },
    focus() {},
    requestPointerLock(opts) {
      lockReqs += 1;
      reqLog.push({ t: nowMs, opts: opts || null });
      if (rejectWith) {
        const err = Object.assign(new Error(rejectWith), { name: rejectWith });
        return Promise.reject(err);
      }
      if (deferPromise) {
        return new Promise((resolve, reject) => {
          deferreds.push({
            resolve: () => {
              if (autoLockOnReq) {
                document.pointerLockElement = canvas;
                emit(listeners.doc, "pointerlockchange", {});
              }
              resolve();
            },
            reject,
          });
        });
      }
      if (autoLockOnReq) {
        document.pointerLockElement = canvas;
        emit(listeners.doc, "pointerlockchange", {});
      }
      return Promise.resolve();
    },
  };

  const document = {
    pointerLockElement: null,
    hidden: false,
    hasFocus: () => true,
    exitPointerLock() {
      exitCalls += 1;
      if (document.pointerLockElement) {
        document.pointerLockElement = null;
        emit(listeners.doc, "pointerlockchange", {});
      }
    },
    addEventListener: (ev, fn) => addListener(listeners.doc, ev, fn),
  };

  const window = {
    addEventListener: (ev, fn) => addListener(listeners.win, ev, fn),
  };

  const batch = { pushed: [], push: (...args) => batch.pushed.push(args) };
  const audio = { unlock() {}, reset() {} };
  const IN = {
    VISIBILITY: 1,
    FOCUS: 2,
    POINTER_LOCK: 3,
    POINTER_LOCK_ERROR: 4,
  };
  const OUT = {
    POINTER_LOCK: 10,
    CURSOR: 11,
    TEXT_INPUT: 12,
    NAVIGATE: 13,
  };

  const g = { __krLockEvents: [] };

  // Build executable function body from the real V2 replacement strings.
  const body = `
    "use strict";
    let textInputActive = false;
    let ${V2.state_vars};
    ${V2.tryPointerLock}
    function userGesture() { audio['unlock'](); if (wantLock) tryPointerLock(); }
    function onKey(a, b) {
      const c = a.which || a.keyCode || 0;
      ${V2.onKey_gesture}
    }
    function onMouseButton(b) {
      mouseHeld = b;
      ${V2.onMouseButton_down}
      ${V2.onMouseButton_up}
    }
    function dispatchOut(op, d) {
      switch (op) {
        ${V2.out_pointer_lock}
        ${V2.out_cursor}
        ${V2.out_text_input}
          textInputActive = o;
          break;
        }
        ${V2.out_navigate}
          break;
        }
      }
    }
    ${V2.visibility_blur_plc}
    document.addEventListener('pointerlockchange', b);
    return {
      onKey,
      onMouseButton,
      dispatchOut,
      plc: () => emitDoc('pointerlockchange', {}),
      state: () => ({
        locked: document.pointerLockElement === canvas,
        want: wantLock,
        gameDropped: __krGameDropped,
        delib: __krDeliberateUnlock,
        hadLock: __krHadLock,
        events: globalThis.__krLockEvents.slice(),
      }),
    };
  `;

  const factory = new Function(
    "document",
    "window",
    "canvas",
    "batch",
    "audio",
    "IN",
    "OUT",
    "globalThis",
    "Date",
    "performance",
    "emitDoc",
    "textRegions",
    "c",
    "d",
    body
  );

  const fakeDate = { now: () => nowMs };
  const fakePerf = { now: () => nowMs - 1_000_000 };
  const api = factory(
    document,
    window,
    canvas,
    batch,
    audio,
    IN,
    OUT,
    g,
    fakeDate,
    fakePerf,
    (ev, arg) => emit(listeners.doc, ev, arg),
    [],
    0,
    0
  );

  const reader = (vals) => {
    let i = 0;
    return {
      flag: () => Boolean(vals[i++]),
      str: () => String(vals[i++] ?? ""),
      num: () => Number(vals[i++] ?? 0),
    };
  };

  return {
    api,
    document,
    canvas,
    OUT,
    advance(ms) { nowMs += ms; },
    get reqs() { return lockReqs; },
    get exits() { return exitCalls; },
    get reqLog() { return reqLog; },
    get deferreds() { return deferreds; },
    outLock(flag) { api.dispatchOut(OUT.POINTER_LOCK, reader([flag, false])); },
    outCursor(name) { api.dispatchOut(OUT.CURSOR, reader([name])); },
    outTextInput(open) { api.dispatchOut(OUT.TEXT_INPUT, reader([open])); },
    outNavigate(url) { api.dispatchOut(OUT.NAVIGATE, reader([url])); },
    escBrowserUnlock() {
      // Chromium releases pointer lock on Escape without firing keydown Escape.
      document.pointerLockElement = null;
      api.plc();
    },
    escKeydown() {
      api.onKey({ code: "Escape", keyCode: 27 }, true);
    },
    keyA() {
      api.onKey({ code: "KeyA", keyCode: 65 }, true);
    },
    clickCanvas() {
      api.onMouseButton(true);
      api.onMouseButton(false);
    },
    blur() { emit(listeners.win, "blur", {}); },
    hide() {
      document.hidden = true;
      emit(listeners.doc, "visibilitychange", {});
    },
    cleanup() {
      Date.now = origDateNow;
      void origPerfNow;
    },
  };
}

async function runTest(name, fn) {
  await fn();
  console.log(`PASS: ${name}`);
}

await runTest("initial entry acquires pointer lock", () => {
  const h = makeHarness();
  h.outLock(true);
  assert.equal(h.reqs, 1);
  assert.equal(h.api.state().locked, true);
  assert.deepEqual(
    h.api.state().events.map((e) => e.ev),
    ["out_lock_true", "req_try", "plc_locked"]
  );
});

await runTest("Escape negative control (Chromium, no keydown): 20s + 'a' + click does not re-lock", () => {
  const h = makeHarness();
  h.outLock(true);
  assert.equal(h.reqs, 1);
  h.escBrowserUnlock();
  assert.equal(h.api.state().locked, false);
  assert.equal(h.api.state().delib, true);
  assert.equal(h.api.state().gameDropped, false);
  assert.equal(h.api.state().events.at(-1).ev, "plc_unlocked_delib");

  h.advance(20_000);
  h.keyA();
  assert.equal(h.reqs, 1, "keydown 'a' must not re-lock after Escape");
  assert.equal(h.api.state().locked, false);

  h.clickCanvas();
  assert.equal(h.reqs, 1, "shim must not re-lock on click after Escape without OUT POINTER_LOCK(true)");
  assert.equal(h.api.state().locked, false);
});

await runTest("Escape negative control (game echoes OUT POINTER_LOCK(false) after Escape)", () => {
  const h = makeHarness();
  h.outLock(true);
  h.escBrowserUnlock();
  h.advance(20);
  h.outLock(false);
  assert.equal(h.api.state().gameDropped, false);
  h.clickCanvas();
  assert.equal(h.reqs, 1);
  assert.equal(h.api.state().locked, false);
});

await runTest("Escape negative control (Firefox, keydown Escape before pointerlockchange)", () => {
  const h = makeHarness();
  h.outLock(true);
  h.escKeydown();
  h.escBrowserUnlock();
  h.advance(20_000);
  h.keyA();
  h.clickCanvas();
  assert.equal(h.reqs, 1);
  assert.equal(h.api.state().locked, false);
  assert.equal(h.api.state().delib, true);
});

await runTest("game-driven drop while locked re-locks on canvas click", () => {
  const h = makeHarness();
  h.outLock(true);
  assert.equal(h.reqs, 1);
  h.outLock(false);
  assert.equal(h.api.state().locked, false);
  assert.equal(h.api.state().gameDropped, true);
  assert.ok(h.api.state().events.some((e) => e.ev === "game_drop_armed"));
  assert.ok(h.api.state().events.some((e) => e.ev === "plc_unlocked_by_game"));

  h.advance(2_000);
  h.clickCanvas();
  assert.equal(h.api.state().locked, true);
  assert.ok(h.reqs >= 2);
  assert.ok(h.api.state().events.some((e) => e.ev === "click_relock"));
});

await runTest("after Escape + round rollover (CLICK TO PLAY), OUT POINTER_LOCK(true) re-locks cleanly", () => {
  const h = makeHarness();
  h.outLock(true);
  h.escBrowserUnlock();
  h.advance(20_000);
  h.keyA();
  assert.equal(h.reqs, 1);
  // Next round CLICK TO PLAY click triggers game OUT['POINTER_LOCK'](true).
  h.outLock(true);
  assert.equal(h.reqs, 2);
  assert.equal(h.api.state().locked, true);
  assert.equal(h.api.state().delib, false);
});

await runTest("NotAllowedError logs req_blocked and does not issue redundant fallback call", async () => {
  const h = makeHarness({ rejectWith: "NotAllowedError" });
  h.outLock(true);
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(h.reqs, 1);
  const blocked = h.api.state().events.find((e) => e.ev === "req_blocked");
  assert.ok(blocked, "expected req_blocked event");
  assert.equal(blocked.x, "NotAllowedError");
});

await runTest("text input, blur, hidden, and navigate clear gameDropped and set deliberate unlock", () => {
  for (const [label, trigger] of [
    ["text_input", (h) => h.outTextInput(true)],
    ["blur", (h) => h.blur()],
    ["hidden", (h) => h.hide()],
    ["navigate", (h) => h.outNavigate("/")],
  ]) {
    const h = makeHarness();
    h.outLock(true);
    h.outLock(false);
    assert.equal(h.api.state().gameDropped, true, `${label}: setup gameDropped`);
    trigger(h);
    assert.equal(h.api.state().gameDropped, false, `${label}: clears gameDropped`);
    assert.equal(h.api.state().delib, true, `${label}: sets delib`);
    assert.equal(h.api.state().want, false, `${label}: clears want`);
    h.clickCanvas();
    assert.equal(h.reqs, 1, `${label}: click does not re-lock`);
  }
});

await runTest("single-flight guard collapses mousedown+mouseup into exactly one requestPointerLock call", async () => {
  const h = makeHarness({ deferPromise: true });
  // Enter match and resolve initial lock.
  h.outLock(true);
  assert.equal(h.reqs, 1);
  h.deferreds.shift().resolve();
  await Promise.resolve();
  assert.equal(h.api.state().locked, true);

  // Game drops pointer lock while locked.
  h.outLock(false);
  assert.equal(h.api.state().gameDropped, true);

  // Single click: mousedown triggers click_relock -> req_try, then mouseup fires 4 ms later
  // while the first requestPointerLock promise is still pending.
  h.api.onMouseButton(true);
  h.advance(4);
  h.api.onMouseButton(false);
  assert.equal(h.reqs, 2, "click after game drop must issue exactly 1 new requestPointerLock call");
  const relockTries = h.api.state().events.filter((e) => e.ev === "req_try");
  assert.equal(relockTries.length, 2, "expected 1 initial req_try + 1 relock req_try");

  // Resolve the in-flight request; lock must land cleanly.
  h.deferreds.shift().resolve();
  await Promise.resolve();
  assert.equal(h.api.state().locked, true);

  // Verify the single-flight guard cleared after settling so a subsequent cycle works.
  h.outLock(false);
  h.clickCanvas();
  assert.equal(h.reqs, 3, "next game drop + click must issue 1 new request");
  h.deferreds.shift().resolve();
  await Promise.resolve();
  assert.equal(h.api.state().locked, true);
});

await runTest("round-end screen after Escape does not arm relock; CLICK TO PLAY rollover re-locks cleanly", () => {
  const h = makeHarness();
  h.outLock(true);
  assert.equal(h.reqs, 1);
  assert.equal(h.api.state().locked, true);

  // Player presses Escape (Chromium releases without keydown Escape).
  h.escBrowserUnlock();
  assert.equal(h.api.state().locked, false);
  assert.equal(h.api.state().delib, true);
  assert.equal(h.api.state().gameDropped, false);

  // 20s later during the round-end screen (DEFEAT / Next Round in ...), game suppresses
  // OUT['POINTER_LOCK'](true) and clicking center must not arm relock or issue a request.
  h.advance(20_000);
  h.keyA();
  assert.equal(h.reqs, 1);
  h.outLock(false);
  assert.equal(h.api.state().gameDropped, false, "end screen while already unlocked must not arm relock");
  h.clickCanvas();
  assert.equal(h.reqs, 1, "click on end screen must not re-lock");
  assert.equal(h.api.state().locked, false);

  // Once the round rolls over to CLICK TO PLAY, clicking emits OUT['POINTER_LOCK'](true).
  h.outLock(true);
  assert.equal(h.reqs, 2, "CLICK TO PLAY click must acquire pointer lock");
  assert.equal(h.api.state().locked, true);
  assert.equal(h.api.state().delib, false);
});

console.log("ALL_POINTER_LOCK_SHIM_TESTS_PASSED");
