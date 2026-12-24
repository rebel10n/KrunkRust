#!/usr/bin/env python3
"""Idempotent Chromium WebGL2 fast-path patcher for glcache-<hash>.js.

Targets hot per-draw allocations and redundant state work observed in live
Brave 158 SwiftShader WebGL2 worker CPU profiles:
  1. Hoists the 4-element texture target array `[0xde1, 0x8c1a, 0x806f, v]`
     out of `af()` and replaces `for..of` iterator allocation with a plain
     indexed loop (`af` was top-12 self time in the worker profile).
  2. Mutates existing 3-element `[buf, offset, size]` entries in-place inside
     `bindBufferRange` instead of allocating a fresh 3-element array on every
     UBO bind (`bindBufferRange` was #5 self time at 4.80 ms / 8.6 s).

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

MARKER = "/*__KRUNK_GLCACHE_FASTPATH_V1__*/"

REPLACEMENTS: list[tuple[str, str, str]] = [
    (
        "hoist_af_targets",
        "af=(aI,aJ)=>{for(const aK of[0xde1,0x8c1a,0x806f,v]){const aL=aI['texApp']['get'](z(aJ,aK));if(aL&&a9['has'](aL))return!![];}return![];};",
        (
            MARKER
            + "__krAfT=[0xde1,0x8c1a,0x806f,v],"
            + "af=(aI,aJ)=>{const m=aI['texApp'];for(let i=0x0;i<0x4;i++){const aL=m['get'](z(aJ,__krAfT[i]));if(aL&&a9['has'](aL))return!![];}return![];};"
        ),
    ),
    (
        "bindBufferRange_inplace",
        "f['bindBufferRange']['call'](this,aK,aL,aM,aN,aO),aP['rng']['set'](aQ,[aM,aN,aO]);",
        "f['bindBufferRange']['call'](this,aK,aL,aM,aN,aO);if(aR){aR[0x0]=aM,aR[0x1]=aN,aR[0x2]=aO;}else aP['rng']['set'](aQ,[aM,aN,aO]);",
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


def patch_text(text: str, revert: bool) -> tuple[str, str]:
    has_marker = MARKER in text
    if not revert:
        if has_marker:
            return text, "already_patched"
        out = text
        for name, orig, patched in REPLACEMENTS:
            count = out.count(orig)
            if count != 1:
                raise RuntimeError(f"site {name}: expected 1 occurrence of original, found {count}")
            out = out.replace(orig, patched, 1)
        return out, "patched"
    else:
        if not has_marker:
            return text, "already_unpatched"
        out = text
        for name, orig, patched in reversed(REPLACEMENTS):
            count = out.count(patched)
            if count != 1:
                raise RuntimeError(f"site {name}: expected 1 occurrence of patched, found {count}")
            out = out.replace(patched, orig, 1)
        return out, "reverted"


def main() -> int:
    parser = argparse.ArgumentParser(description="Idempotent glcache Chromium fast-path patcher.")
    parser.add_argument("target", type=Path, help="Path to glcache-<hash>.js")
    parser.add_argument("--dry-run", action="store_true", help="Validate without writing")
    parser.add_argument("--revert", action="store_true", help="Revert patch back to original")
    parser.add_argument("--backup", action="store_true", help="Write timestamped .bak-<UTC> before modifying")
    args = parser.parse_args()

    target: Path = args.target.resolve()
    if not target.is_file():
        print(f"error: target not found: {target}", file=sys.stderr)
        return 1

    orig_bytes = target.read_bytes()
    orig_text = orig_bytes.decode("utf-8")
    new_text, status = patch_text(orig_text, revert=args.revert)
    if status in ("already_patched", "already_unpatched"):
        print(f"ok: {target.name} {status} (sha256={sha256_bytes(orig_bytes)[:12]})")
        return 0

    validate_esm(new_text)
    new_bytes = new_text.encode("utf-8")

    if args.dry_run:
        print(
            f"[dry-run] {status}: {target.name} "
            f"{sha256_bytes(orig_bytes)[:12]} -> {sha256_bytes(new_bytes)[:12]} "
            f"({len(orig_bytes)} -> {len(new_bytes)} B)"
        )
        return 0

    if args.backup:
        ts = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
        bak = target.with_name(f"{target.name}.bak-{ts}")
        shutil.copy2(target, bak)
        print(f"backup: {bak.name}")

    atomic_write(target, new_bytes)
    print(
        f"{status}: {target.name} "
        f"{sha256_bytes(orig_bytes)[:12]} -> {sha256_bytes(new_bytes)[:12]} "
        f"({len(orig_bytes)} -> {len(new_bytes)} B)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
