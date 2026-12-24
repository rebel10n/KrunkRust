#!/usr/bin/env python3
"""Idempotent async sdkguard patcher for Krunk frontend dist directories.

Replaces the blocking synchronous XHR in sdkguard-*.js (__krSdkScript) with an
async fetch() guarded by an AbortController timeout, while preserving strict
SDK execution ordering before boot-*.js and main-*.js:
  1. Never calls XMLHttpRequest.open(..., false) on the main thread.
  2. Starts each __krSdkScript() fetch immediately with an AbortController
     timeout (window.__krSdkTimeoutMs, default 10000ms).
  3. Chains script tag execution strictly in call order (frvr-sdk before
     frvr-channel-web) via window.__krSdkReady.
  4. Keeps fail-open behavior on HTTP errors, network errors, and timeouts
     (logs console.error, pushes to window.__krSdkGuard.errors, resolves).
  5. Gates boot-*.js on window.__krSdkReady (exposing window.__krBootReady)
     and gates main-*.js on window.__krBootReady.

Usage:
  python3 tools/patch_sdkguard_async.py --dist path/to/dist [--dry-run]
  python3 tools/patch_sdkguard_async.py --check path/to/dist
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
import tempfile
from pathlib import Path

BOOT_GATE_MARKER = "/*__KRUNK_SDK_READY_GATE__*/"
MAIN_GATE_MARKER = "/*__KRUNK_MAIN_GATE__*/"

ASYNC_SDKGUARD_JS = (
    ";((()=>{"
    "const a=globalThis;"
    "if(a['__krSdkGuard']||!a['fetch'])return;"
    "const b=/(^|\\.)(frvr\\.com|xsolla\\.com)$/,"
    "c=/(^|\\.)crucible\\.frvr\\.com$/,"
    "d=0xfa,e=0x7530,h=new Map(),s=[];"
    "let i=null,p=Promise['resolve']();"
    "const j=n=>{try{return new URL(String(n),a['location']?a['location']['href']:'http://127.0.0.1/')['hostname']['toLowerCase']();}catch(o){return'';}},"
    "k=(n,init)=>a['fetch'](n,init),"
    "l=function(n,init){"
    "const o=j(typeof n==='string'||n instanceof URL?n:n&&n['url']);"
    "if(!b['test'](o))return k(n,init);"
    "if(c['test'](o))i=o;"
    "let u=h['get'](o);"
    "if(!u)h['set'](o,u={'fails':0x0,'until':0x0});"
    "const q=()=>k(n,init)['then'](t=>{return u['fails']=0x0,u['until']=0x0,t;},t=>{u['fails']++,u['until']=Date['now']()+Math['min'](e,d*0x2**(u['fails']-0x1));throw t;}),"
    "r=u['until']-Date['now']();"
    "return r>0x0?new Promise(t=>setTimeout(t,r))['then'](q):q();"
    "},"
    "m=()=>{const n=a['KR_BUILD']&&a['KR_BUILD']['env']||'local',o=!!a['location']&&/(^|\\.)beta\\.krunker\\.io$/['test'](a['location']['hostname']);return n==='prod'&&!o?'crucible.frvr.com':'staging.crucible.frvr.com';};"
    "a['__krSdkGuard']={'state':h,'errors':s,'crucibleHost':()=>i||m(),'reachable'(n,o=0x1388){const u=typeof AbortController==='function'?new AbortController():null,q=u&&setTimeout(()=>u['abort'](),o);return l('https://'+n+'/',{'mode':'no-cors','cache':'no-store','credentials':'omit','signal':u?u['signal']:undefined})['then'](()=>!![],()=>![])['finally'](()=>q&&clearTimeout(q));}},"
    "a['__krSdkFetch']=l,"
    "a['__krSdkReady']=p,"
    "a['__krSdkScript']=n=>{"
    "const o=new URL(n,a['document']['baseURI'])['href'],"
    "t=typeof a['__krSdkTimeoutMs']==='number'&&a['__krSdkTimeoutMs']>0x0?a['__krSdkTimeoutMs']:0x2710,"
    "ac=typeof AbortController==='function'?new AbortController():null;"
    "let to=![];"
    "const tm=ac?setTimeout(()=>{to=!![];ac['abort']();},t):null,"
    "req=a['fetch'](o,ac?{'signal':ac['signal']}:undefined)['then']("
    "r=>{if(!r['ok']){const msg='HTTP '+r['status'];console['error']('sdkguard: '+o+': '+msg);s['push']({'url':o,'error':msg});return null;}return r['text']();},"
    "err=>{const msg=to?'timeout after '+t+'ms':String(err&&err['message']||err);console['error']('sdkguard: '+o+': '+msg);s['push']({'url':o,'error':msg});return null;}"
    ")['finally'](()=>{if(tm)clearTimeout(tm);});"
    "p=p['then'](()=>req)['then']("
    "txt=>{if(txt==null)return;const q=a['document']['createElement']('script');q['text']='{const fetch=globalThis.__krSdkFetch;\\n'+txt+'\\n}\\n//# sourceURL='+o;a['document']['head']['appendChild'](q);},"
    "err=>{const msg=String(err&&err['message']||err);console['error']('sdkguard: '+o+': '+msg);s['push']({'url':o,'error':msg});}"
    ");"
    "a['__krSdkReady']=p;"
    "return p;"
    "};"
    "})());\n"
)

BOOT_TAG_RE = re.compile(r'<script\s+src="(\./boot-[0-9a-f]{12}\.js)"></script>', re.IGNORECASE)
MAIN_TAG_RE = re.compile(r'<script\s+type="module"\s+src="(\./main-[0-9a-f]{12}\.js)"></script>', re.IGNORECASE)
SDKGUARD_REF_RE = re.compile(r"sdkguard-[0-9a-f]{12}\.js")
KR_FILES_RE = re.compile(r"(window\.KR_FILES\s*=\s*)(\{[^}]*\})")
KR_BUILD_ID_RE = re.compile(r'(window\.KR_BUILD_ID\s*=\s*")([0-9a-fA-F]+)(")')
OLD_COMMENT_SYNC = "// run through sdkguard.js __krSdkScript, a synchronous XHR: a script preload would be a second download"
NEW_COMMENT_ASYNC = "// run through sdkguard.js __krSdkScript, an async fetch: a script preload would be a second download"


def sha12(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()[:12]


def atomic_write(path: Path, data: bytes, mode: int = 0o644) -> None:
    fd, tmp_name = tempfile.mkstemp(dir=str(path.parent), prefix=f".{path.name}.")
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data)
        os.chmod(tmp_name, mode)
        os.replace(tmp_name, path)
    except Exception:
        if os.path.exists(tmp_name):
            os.unlink(tmp_name)
        raise


def patch_index_html(html: str, new_sdkguard_name: str) -> tuple[str, list[str]]:
    changes: list[str] = []
    if OLD_COMMENT_SYNC in html:
        html = html.replace(OLD_COMMENT_SYNC, NEW_COMMENT_ASYNC, 1)
        changes.append("updated sdkguard preload comment")

    # Replace sdkguard filename in KR_FILES and <script src=...>.
    new_html, n_refs = SDKGUARD_REF_RE.subn(new_sdkguard_name, html)
    if new_html != html:
        html = new_html
        changes.append(f"updated {n_refs} sdkguard ref(s) to {new_sdkguard_name}")
        # Bump window.KR_BUILD_ID whenever KR_FILES changes so the build id tracks the bundle set.
        mf = KR_FILES_RE.search(html)
        if mf:
            try:
                files_obj = json.loads(mf.group(2))
                new_bid = hashlib.sha256(
                    json.dumps(files_obj, sort_keys=True, separators=(",", ":")).encode("utf-8")
                ).hexdigest()[:16]
                mb = KR_BUILD_ID_RE.search(html)
                if mb and mb.group(2) != new_bid:
                    old_bid = mb.group(2)
                    html = html[: mb.start(2)] + new_bid + html[mb.end(2) :]
                    changes.append(f"bumped KR_BUILD_ID {old_bid} -> {new_bid}")
            except json.JSONDecodeError:
                pass

    # Gate boot-*.js on window.__krSdkReady.
    if BOOT_GATE_MARKER not in html:
        m_boot = BOOT_TAG_RE.search(html)
        if not m_boot:
            raise RuntimeError("Could not find <script src=\"./boot-<hash>.js\"></script> in index.html")
        boot_src = m_boot.group(1)
        boot_gate = (
            "<script>"
            + BOOT_GATE_MARKER
            + "(function(){"
            "var run=function(){return new Promise(function(res){"
            "var s=document.createElement('script');"
            f"s.src='{boot_src}';"
            "s.onload=res;s.onerror=res;"
            "document.head.appendChild(s);"
            "});};"
            "var p=window.__krSdkReady;"
            "window.__krBootReady=(p&&typeof p.then==='function')?p.then(run,run):run();"
            "})();</script>"
        )
        html = html[: m_boot.start()] + boot_gate + html[m_boot.end() :]
        changes.append(f"gated {boot_src} on window.__krSdkReady")

    # Gate main-*.js on window.__krBootReady.
    if MAIN_GATE_MARKER not in html:
        m_main = MAIN_TAG_RE.search(html)
        if not m_main:
            raise RuntimeError("Could not find <script type=\"module\" src=\"./main-<hash>.js\"></script> in index.html")
        main_src = m_main.group(1)
        main_gate = (
            "<script>"
            + MAIN_GATE_MARKER
            + "(function(){"
            "var load=function(){"
            "var s=document.createElement('script');"
            "s.type='module';"
            f"s.src='{main_src}';"
            "window.__krMainAppendedAt=(window.performance&&performance.now)?performance.now():Date.now();"
            "try{window.dispatchEvent(new Event('kr-main-appended'));}catch(e){}"
            "document.body.appendChild(s);"
            "};"
            "var p=window.__krBootReady||window.__krSdkReady;"
            "if(p&&typeof p.then==='function')p.then(load,load);else load();"
            "})();</script>"
        )
        html = html[: m_main.start()] + main_gate + html[m_main.end() :]
        changes.append(f"gated {main_src} on window.__krBootReady")

    return html, changes


def check_dist(dist: Path) -> int:
    index_path = dist / "index.html"
    if not index_path.is_file():
        print(f"missing: {index_path}", file=sys.stderr)
        return 1
    html = index_path.read_text("utf-8")
    m = SDKGUARD_REF_RE.search(html)
    if not m:
        print(f"missing: sdkguard ref in {index_path}", file=sys.stderr)
        return 1
    sdkguard_name = m.group(0)
    sdkguard_path = dist / sdkguard_name
    if not sdkguard_path.is_file():
        print(f"missing: {sdkguard_path}", file=sys.stderr)
        return 1
    sdk_js = sdkguard_path.read_text("utf-8")
    errs: list[str] = []
    if "XMLHttpRequest" in sdk_js:
        errs.append(f"{sdkguard_name} still uses XMLHttpRequest")
    if "AbortController" not in sdk_js:
        errs.append(f"{sdkguard_name} missing AbortController timeout")
    if "__krSdkReady" not in sdk_js:
        errs.append(f"{sdkguard_name} missing __krSdkReady promise")
    if BOOT_GATE_MARKER not in html:
        errs.append("index.html missing boot SDK-ready gate")
    if MAIN_GATE_MARKER not in html:
        errs.append("index.html missing main SDK-ready gate")
    if errs:
        for e in errs:
            print(f"fail: {e}", file=sys.stderr)
        return 1
    print(f"ok: {dist} uses async {sdkguard_name} with boot/main gates")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Patch sdkguard-*.js and index.html to remove sync XHR")
    parser.add_argument("--dist", type=Path, help="Dist directory containing index.html and sdkguard-*.js")
    parser.add_argument("--check", type=Path, help="Verify dist directory has async sdkguard and gates")
    parser.add_argument("--dry-run", action="store_true", help="Report changes without writing")
    args = parser.parse_args()

    if args.check:
        return check_dist(args.check)

    if not args.dist:
        parser.error("--dist or --check is required")

    dist = args.dist
    index_path = dist / "index.html"
    orig_html = index_path.read_text("utf-8")

    sdk_bytes = ASYNC_SDKGUARD_JS.encode("utf-8")
    new_hash = sha12(sdk_bytes)
    new_sdkguard_name = f"sdkguard-{new_hash}.js"
    new_sdkguard_path = dist / new_sdkguard_name

    new_html, changes = patch_index_html(orig_html, new_sdkguard_name)
    sdk_needed = (not new_sdkguard_path.is_file()) or (new_sdkguard_path.read_bytes() != sdk_bytes)

    if args.dry_run:
        print(f"[dry-run] new sdkguard: {new_sdkguard_name} ({len(sdk_bytes)} bytes, write={sdk_needed})")
        print(f"[dry-run] index.html: {len(orig_html)} -> {len(new_html)} bytes")
        for c in changes:
            print(f"  - {c}")
        return 0

    if sdk_needed:
        atomic_write(new_sdkguard_path, sdk_bytes, 0o644)
        print(f"wrote: {new_sdkguard_path} ({len(sdk_bytes)} bytes, sha256 prefix {new_hash})")
    else:
        print(f"unchanged: {new_sdkguard_path}")

    if new_html != orig_html:
        atomic_write(index_path, new_html.encode("utf-8"), 0o644)
        print(f"updated: {index_path} ({len(orig_html)} -> {len(new_html)} bytes)")
        for c in changes:
            print(f"  - {c}")
    else:
        print(f"unchanged: {index_path}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
