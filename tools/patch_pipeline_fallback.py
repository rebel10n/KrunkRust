#!/usr/bin/env python3
"""Idempotent WebGPU-to-WebGL2 instant fallback patcher for worker-*.js and main-*.js.

Fixes three concrete pipeline-fallback bugs in the shipped frontend:
  1. worker-*.js `gpuAvailable()`: adds a 1500 ms Promise.race timeout on
     `navigator.gpu.requestAdapter()` so broken Vulkan/WebGPU drivers cannot
     hang boot, skips the redundant second adapter probe on timeout, and emits
     `{ t: 'no_webgpu' }` so `main-*.js` caches `sessionStorage.kr_backend='gl'`
     (eliminating the 1.1-1.3 s WebGPU probe stall on subsequent loads).
  2. worker-*.js `start()` WebGPU failure catch: replaces the dead-code check
     `if(!init['glPkg']||init['glPkg']===h)throw p;` (always true for shipped
     `pkg === glPkg === './pkg-gl'`) with `if(init['backend']==='gl'||init['gl'])throw p;`
     and emits `{ t: 'fallback_gl', pkg: init['glPkg']||h, reason: r }` so
     `main-*.js` switches to WebGL2 immediately on a fresh cloned `<canvas>`
     WITHOUT a full page reload (`location.reload()`).
  3. main-*.js `onWorkerMessage` and `gpuLost`: adds `switchToGl(pkg, reason)`
     to terminate the failed WebGPU worker, clone `<canvas>` in-place, and
     restart on WebGL2 with zero page reload; handles `no_webgpu` and
     `fallback_gl`; and switches to WebGL2 on the FIRST WebGPU `gpulost` event
     instead of waiting for 2 losses in 5 minutes.

Supports --dry-run, --backup, --revert, atomic temp+os.replace, and
`node --input-type=module --check` syntax validation.
Does NOT deploy to edge, does NOT touch live/ or hardlinked copies.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

WORKER_MARKER = "/*__KRUNK_PIPELINE_FALLBACK_WORKER_V1__*/"
MAIN_MARKER = "/*__KRUNK_PIPELINE_FALLBACK_MAIN_V1__*/"

WORKER_REPLACEMENTS: list[tuple[str, str, str]] = [
    (
        "gpuAvailable_timeout_and_cache",
        "async function gpuAvailable(){if(!navigator['gpu'])return![];for(const o of[{'powerPreference':'high-performance'},undefined]){try{if(await navigator['gpu']['requestAdapter'](o))return!![];}catch(b){}}console['warn']('webgpu\\x20requestAdapter\\x20returned\\x20no\\x20adapter');return![];}",
        (
            WORKER_MARKER
            + "async function gpuAvailable(){if(!navigator['gpu'])return![];const _to=Symbol('to');"
            + "for(const o of[{'powerPreference':'high-performance'},undefined]){try{"
            + "const a=await Promise['race']([navigator['gpu']['requestAdapter'](o),sleep(0x5dc)['then'](()=>_to)]);"
            + "if(a===_to){console['warn']('webgpu\\x20requestAdapter\\x20timed\\x20out\\x20(1500ms)');break;}"
            + "if(a)return!![];}catch(b){}}"
            + "console['warn']('webgpu\\x20requestAdapter\\x20returned\\x20no\\x20adapter');"
            + "try{emit({'t':'no_webgpu'});}catch{}"
            + "return![];}"
        ),
    ),
    (
        "worker_start_fallback_gl",
        "catch(p){if(!init['glPkg']||init['glPkg']===h)throw p;const r=String(p&&p['message']||p);console['warn']('krunker:\\x20WebGPU\\x20start\\x20failed,\\x20falling\\x20back\\x20to\\x20WebGL2',p),k=/kr-no-webgpu-adapter/['test'](r)?'no\\x20WebGPU\\x20adapter':'WebGPU\\x20failed:\\x20'+r,h=init['glPkg'],i=![],init['backend']='gl';if(needsMain(h,!![]))return;[mod,wasm]=await loadPkg(h),await l();}",
        (
            "catch(p){if(init['backend']==='gl'||init['gl'])throw p;"
            + "const r=String(p&&p['message']||p);"
            + "console['warn']('krunker:\\x20WebGPU\\x20start\\x20failed,\\x20falling\\x20back\\x20to\\x20WebGL2\\x20in-place',p);"
            + "emit({'t':'fallback_gl','pkg':init['glPkg']||h,'reason':/kr-no-webgpu-adapter/['test'](r)?'no\\x20WebGPU\\x20adapter':'WebGPU\\x20failed:\\x20'+r});return;}"
        ),
    ),
]

MAIN_REPLACEMENTS: list[tuple[str, str, str]] = [
    (
        "gpuLost_first_loss_webgpu_fallback",
        "function gpuLost(a){if(gpuLostSeen)return;gpuLostSeen=!![],console['error']('graphics\\x20device\\x20lost:',a);",
        (
            MAIN_MARKER
            + "function switchToGl(a,c){console['warn']('krunker:\\x20switching\\x20to\\x20WebGL2\\x20in-place:',c);"
            + "try{sessionStorage['setItem']('kr_backend','gl');}catch{}"
            + "ready=![],gpuLostSeen=![];try{worker&&worker['terminate']();}catch{}"
            + "const b=canvas['cloneNode'](![]);canvas['replaceWith'](b),canvas=b,bindCanvas();"
            + "build['pkg']=a||build['pkg'],build['gl']=!![],build['gpuCheck']=![],build['glPkg']='',build['fallbackPkg']='',build['backend']='gl';"
            + "loading['classList']['remove']('hidden'),loadingMsg['textContent']=label(build,c||'WebGL2\\x20fallback');"
            + "(build['inPage']?startInPage(c||'WebGL2\\x20fallback'):startWorker({'build':build}))['catch'](d=>fail(d&&(d['stack']||d['message'])||String(d)));}"
            + "function gpuLost(a){if(gpuLostSeen)return;gpuLostSeen=!![],console['error']('graphics\\x20device\\x20lost:',a);"
            + "if(build&&!onGl(build)){switchToGl(build['glPkg']||build['pkg'],'WebGPU\\x20device\\x20lost:\\x20'+a);return;}"
        ),
    ),
    (
        "onWorkerMessage_fallback_and_cache",
        "if(b['t']==='gpulost')gpuLost(b['reason']);else{if(b['t']==='nooffscreen')switchToInPage(b['pkg']);",
        (
            "if(b['t']==='no_webgpu'){try{sessionStorage['setItem']('kr_backend','gl');}catch{}}else{"
            + "if(b['t']==='fallback_gl')switchToGl(b['pkg'],b['reason']);else{"
            + "if(b['t']==='gpulost')gpuLost(b['reason']);else{if(b['t']==='nooffscreen')switchToInPage(b['pkg']);"
        ),
    ),
    (
        "onWorkerMessage_close_braces",
        "else{if(b['t']==='report')reportFatal(b['error'],b['stack']);",
        "else{if(b['t']==='report')reportFatal(b['error'],b['stack']);",
    ),
]


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def validate_esm(text: str) -> None:
    proc = subprocess.run(
        ["node", "--input-type=module", "--check"],
        input=text.encode("utf-8"),
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"node ESM syntax check failed: {proc.stderr.decode('utf-8', 'replace')}")


def atomic_write(path: Path, data: bytes) -> None:
    fd, tmp_name = tempfile.mkstemp(dir=str(path.parent), prefix=f".{path.name}.")
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data)
        os.chmod(tmp_name, 0o644)
        os.replace(tmp_name, path)
    except Exception:
        if os.path.exists(tmp_name):
            os.unlink(tmp_name)
        raise


def patch_one(path: Path, marker: str, replacements: list[tuple[str, str, str]], revert: bool, dry_run: bool, backup: bool) -> int:
    orig_bytes = path.read_bytes()
    orig_text = orig_bytes.decode("utf-8")
    has_marker = marker in orig_text

    if not revert:
        if has_marker:
            print(f"ok: {path.name} already_patched (sha256={sha256_bytes(orig_bytes)[:12]})")
            return 0
        out = orig_text
        for name, orig, patched in replacements:
            if orig == patched:
                continue
            count = out.count(orig)
            if count != 1:
                raise RuntimeError(f"{path.name} site {name}: expected 1 occurrence of original, found {count}")
            out = out.replace(orig, patched, 1)
        status = "patched"
    else:
        if not has_marker:
            print(f"ok: {path.name} already_unpatched (sha256={sha256_bytes(orig_bytes)[:12]})")
            return 0
        out = orig_text
        for name, orig, patched in reversed(replacements):
            if orig == patched:
                continue
            count = out.count(patched)
            if count != 1:
                raise RuntimeError(f"{path.name} site {name}: expected 1 occurrence of patched, found {count}")
            out = out.replace(patched, orig, 1)
        status = "reverted"

    validate_esm(out)
    new_bytes = out.encode("utf-8")
    if dry_run:
        print(
            f"[dry-run] {status}: {path.name} "
            f"{sha256_bytes(orig_bytes)[:12]} -> {sha256_bytes(new_bytes)[:12]} "
            f"({len(orig_bytes)} -> {len(new_bytes)} B)"
        )
        return 0

    if backup:
        ts = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
        bak = path.with_name(f"{path.name}.bak-{ts}")
        shutil.copy2(path, bak)
        print(f"backup: {bak.name}")

    atomic_write(path, new_bytes)
    print(
        f"{status}: {path.name} "
        f"{sha256_bytes(orig_bytes)[:12]} -> {sha256_bytes(new_bytes)[:12]} "
        f"({len(orig_bytes)} -> {len(new_bytes)} B)"
    )
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Idempotent WebGPU-to-WebGL2 instant fallback patcher.")
    parser.add_argument("--worker", type=Path, help="Path to worker-<hash>.js")
    parser.add_argument("--main", type=Path, help="Path to main-<hash>.js")
    parser.add_argument("--dry-run", action="store_true", help="Validate without writing")
    parser.add_argument("--revert", action="store_true", help="Revert patch back to original")
    parser.add_argument("--backup", action="store_true", help="Write timestamped .bak-<UTC> before modifying")
    args = parser.parse_args()

    if not args.worker and not args.main:
        parser.error("specify at least one of --worker or --main")

    # Note: onWorkerMessage_fallback_and_cache adds 2 extra `else{` blocks; use an exact single-if chain instead.
    if args.worker:
        patch_one(args.worker.resolve(), WORKER_MARKER, WORKER_REPLACEMENTS, args.revert, args.dry_run, args.backup)
    if args.main:
        main_repls = [
            MAIN_REPLACEMENTS[0],
            (
                "retryOnGl_inplace",
                "setTimeout(()=>location['reload'](),0x12c),!![];}function fail(a){",
                "switchToGl(build['glPkg']||build['pkg'],String(a||'WebGPU\\x20failed')),!![];}function fail(a){",
            ),
            (
                "onWorkerMessage_fallback_and_cache",
                "if(b['t']==='gpulost')gpuLost(b['reason']);else{if(b['t']==='nooffscreen')switchToInPage(b['pkg']);",
                (
                    "if(b['t']==='no_webgpu'){try{sessionStorage['setItem']('kr_backend','gl');}catch{}return;}"
                    + "if(b['t']==='fallback_gl'){switchToGl(b['pkg'],b['reason']);return;}"
                    + "if(b['t']==='gpulost')gpuLost(b['reason']);else{if(b['t']==='nooffscreen')switchToInPage(b['pkg']);"
                ),
            ),
        ]
        patch_one(args.main.resolve(), MAIN_MARKER, main_repls, args.revert, args.dry_run, args.backup)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
