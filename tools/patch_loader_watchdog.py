#!/usr/bin/env python3
"""Idempotent loader watchdog patcher for Krunk frontend index.html.

Injects /*__KRUNK_LOADER_WATCHDOG_V1__*/ right after the browser capability
gate script (before orient-*.js / main-*.js module tags).

Prevents silent infinite hangs on "Loading Assets" when any critical script or
module fails to fetch (for example net::ERR_CONNECTION_CLOSED, 5xx, aborted
request, or stalled module evaluation):
  1. Capture-phase window 'error' listener catches non-bubbling
     HTMLScriptElement load failures (window.onerror never fires for them).
  2. Automatic bounded retry (max 2 reloads within a 60s sessionStorage window)
     with short backoff recovers transient connection drops transparently.
  3. Watchdog timer (15s for main module bootstrap, 35s for worker ready)
     stops the spinner, shows the exact failed URL(s) or timeout stage, and
     renders a clickable Retry button instead of hanging forever.
  4. Healthy boot (#loading.hidden or krunkerShell.ready) cancels the watchdog
     and clears the retry counter.

Usage:
  python3 tools/patch_loader_watchdog.py --index path/to/index.html [--dry-run]
  python3 tools/patch_loader_watchdog.py --check path/to/index.html
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

MARKER = "/*__KRUNK_LOADER_WATCHDOG_V1__*/"

WATCHDOG_SNIPPET = (
    "<script>"
    + MARKER
    + "(function(){"
    "try{"
    "var c=window.__krCaps;if(c&&c.tooOld)return;"
    "var RETRY_KEY='kr_loader_retry_v1';"
    "var MAX_RETRIES=2;"
    "var WINDOW_MS=60000;"
    "var MAIN_TIMEOUT_MS=15000;"
    "var READY_TIMEOUT_MS=35000;"
    "var CRIT_RE=/(main|worker|glcache|netguard|netpolicy|sdkguard|boot|config|frvr-config|channel|orient)-[0-9a-f]{12}\\.js/i;"
    "var failed=[];"
    "var done=false;"
    "var shown=false;"
    "var retryTimer=null;"
    "var mainTimer=null;"
    "var readyTimer=null;"
    "var sdkFallbackTimer=null;"
    "var mainArmed=false;"
    "function readState(){"
    "try{var raw=sessionStorage.getItem(RETRY_KEY);if(!raw)return {n:0,t:Date.now()};"
    "var s=JSON.parse(raw);if(!s||typeof s.n!=='number'||Date.now()-s.t>WINDOW_MS)return {n:0,t:Date.now()};"
    "return s;}catch(e){return {n:0,t:Date.now()};}"
    "}"
    "function writeState(s){try{sessionStorage.setItem(RETRY_KEY,JSON.stringify(s));}catch(e){}}"
    "function clearState(){try{sessionStorage.removeItem(RETRY_KEY);}catch(e){}}"
    "function isBooted(){"
    "var l=document.getElementById('loading');"
    "if(l&&l.classList.contains('hidden'))return true;"
    "if(window.krunkerShell&&window.krunkerShell.ready)return true;"
    "return false;"
    "}"
    "function stopTimers(){"
    "if(retryTimer){clearTimeout(retryTimer);retryTimer=null;}"
    "if(mainTimer){clearTimeout(mainTimer);mainTimer=null;}"
    "if(readyTimer){clearTimeout(readyTimer);readyTimer=null;}"
    "if(sdkFallbackTimer){clearTimeout(sdkFallbackTimer);sdkFallbackTimer=null;}"
    "}"
    "function markDone(){if(done)return;done=true;stopTimers();clearState();}"
    "function renderError(msg,detail){"
    "if(done||shown)return;shown=true;stopTimers();"
    "var l=document.getElementById('loading');if(!l)return;"
    "l.classList.remove('hidden');"
    "var cog=l.querySelector('.cog');if(cog)cog.style.display='none';"
    "var m=l.querySelector('.msg');if(m)m.textContent=msg;"
    "var e=l.querySelector('.err');if(e)e.textContent=detail;"
    "if(!l.querySelector('.kr-retry')){"
    "var b=document.createElement('button');b.type='button';b.className='up kr-retry';"
    "b.textContent='Retry';"
    "b.style.cssText='border:0;cursor:pointer;font:600 15px system-ui,sans-serif';"
    "b.onclick=function(){clearState();location.reload();};"
    "l.insertBefore(b,l.querySelector('.dl')||null);"
    "}"
    "}"
    "function scheduleRetryOrFail(reason,detail){"
    "if(done||isBooted()){markDone();return;}"
    "if(shown)return;"
    "if(retryTimer){var l0=document.getElementById('loading');var e0=l0&&l0.querySelector('.err');if(e0)e0.textContent=detail;return;}"
    "var s=readState();"
    "if(s.n<MAX_RETRIES){"
    "s.n+=1;s.t=Date.now();writeState(s);"
    "var l=document.getElementById('loading');"
    "var m=l&&l.querySelector('.msg');if(m)m.textContent='Retrying asset load ('+s.n+'/'+MAX_RETRIES+')...';"
    "var e=l&&l.querySelector('.err');if(e)e.textContent=detail;"
    "try{console.warn('kr-loader retry '+s.n+'/'+MAX_RETRIES+': '+reason+' '+detail);}catch(x){}"
    "retryTimer=setTimeout(function(){location.reload();},400*s.n);"
    "return;"
    "}"
    "try{console.error('kr-loader failed: '+reason+' '+detail);}catch(x){}"
    "renderError('Failed to load game assets',detail);"
    "}"
    "window.addEventListener('error',function(ev){"
    "try{"
    "if(done||isBooted()){markDone();return;}"
    "var t=ev&&ev.target;"
    "if(!t||t.tagName!=='SCRIPT')return;"
    "var src=t.src||t.getAttribute('src')||'';"
    "if(!src||!CRIT_RE.test(src))return;"
    "if(failed.indexOf(src)===-1)failed.push(src);"
    "scheduleRetryOrFail('script_error','Failed to load script: '+failed.join(', '));"
    "}catch(x){}"
    "},true);"
    "function fireMainTimeout(){"
    "if(done||isBooted()){markDone();return;}"
    "if(window.krunkerShell)return;"
    "var l=document.getElementById('loading');"
    "var cur=l&&l.querySelector('.msg')?l.querySelector('.msg').textContent:'';"
    "var info=failed.length?'Failed to load script: '+failed.join(', '):'Timed out waiting for main bundle after '+(MAIN_TIMEOUT_MS/1000)+'s (stage: \"'+cur+'\")';"
    "scheduleRetryOrFail('main_timeout',info);"
    "}"
    "function armMainTimer(){"
    "if(done||isBooted()||mainArmed)return;"
    "mainArmed=true;"
    "if(sdkFallbackTimer){clearTimeout(sdkFallbackTimer);sdkFallbackTimer=null;}"
    "if(mainTimer){clearTimeout(mainTimer);mainTimer=null;}"
    "mainTimer=setTimeout(fireMainTimeout,MAIN_TIMEOUT_MS);"
    "}"
    "window.addEventListener('kr-main-appended',function(){armMainTimer();});"
    "if(window.__krMainAppendedAt||!window.__krSdkReady){"
    "armMainTimer();"
    "}else{"
    "var sdkWaitMs=(typeof window.__krSdkTimeoutMs==='number'&&window.__krSdkTimeoutMs>0?window.__krSdkTimeoutMs:10000)+MAIN_TIMEOUT_MS;"
    "sdkFallbackTimer=setTimeout(fireMainTimeout,sdkWaitMs);"
    "}"
    "readyTimer=setTimeout(function(){"
    "if(done||isBooted()){markDone();return;}"
    "var l=document.getElementById('loading');"
    "var cur=l&&l.querySelector('.msg')?l.querySelector('.msg').textContent:'';"
    "if(/^Failed to start|^WebGL 2 could not/i.test(cur))return;"
    "var info=failed.length?'Failed to load script: '+failed.join(', '):'Timed out waiting for game ready after '+(READY_TIMEOUT_MS/1000)+'s (stage: \"'+cur+'\")';"
    "scheduleRetryOrFail('ready_timeout',info);"
    "},READY_TIMEOUT_MS);"
    "var poll=setInterval(function(){"
    "if(isBooted()){clearInterval(poll);markDone();}"
    "else if(shown){clearInterval(poll);}"
    "},250);"
    "window.__krLoaderWatchdog={failed:failed,isDone:function(){return done;},isShown:function(){return shown;},isMainArmed:function(){return mainArmed;},cancel:markDone};"
    "}catch(e){}"
    "})();</script>"
)

ANCHOR_RE = re.compile(r'(<script\s+type="module"\s+src="\./orient-)', re.IGNORECASE)
EXISTING_RE = re.compile(
    r"<script>" + re.escape(MARKER) + r".*?</script>\s*",
    re.DOTALL,
)


def patch_html(html: str) -> tuple[str, str]:
    if MARKER in html:
        updated = EXISTING_RE.sub(WATCHDOG_SNIPPET + "\n    ", html, count=1)
        if updated == html:
            return html, "unchanged"
        return updated, "updated"
    m = ANCHOR_RE.search(html)
    if not m:
        raise RuntimeError('Could not find <script type="module" src="./orient- anchor in index.html')
    idx = m.start()
    return html[:idx] + WATCHDOG_SNIPPET + "\n    " + html[idx:], "inserted"


def main() -> int:
    parser = argparse.ArgumentParser(description="Inject idempotent loader watchdog into index.html")
    parser.add_argument("--index", type=Path, help="Path to index.html to patch")
    parser.add_argument("--check", type=Path, help="Verify index.html already contains the watchdog marker")
    parser.add_argument("--dry-run", action="store_true", help="Do not write changes")
    args = parser.parse_args()

    if args.check:
        text = args.check.read_text("utf-8")
        if MARKER in text:
            print(f"ok: {args.check} contains {MARKER}")
            return 0
        print(f"missing: {args.check} does not contain {MARKER}", file=sys.stderr)
        return 1

    if not args.index:
        parser.error("--index or --check is required")

    raw = args.index.read_text("utf-8")
    patched, status = patch_html(raw)
    if args.dry_run:
        print(f"[dry-run] {status}: {args.index} ({len(raw)} -> {len(patched)} bytes)")
        return 0
    if status != "unchanged":
        args.index.write_text(patched, "utf-8")
    print(f"{status}: {args.index} ({len(raw)} -> {len(patched)} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
