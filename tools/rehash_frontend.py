#!/usr/bin/env python3
"""Content-hash publisher for the KrunkRust web frontend.

Strips ?v=perfN query-string hacks, rewrites mutable assets with 12-char
SHA-256 content hashes in dependency order, updates window.KR_FILES and
window.KR_BUILD_ID in index.html, regenerates .gz and .zst sidecars, and
deletes superseded hash copies only after references are updated.
"""

from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Dict, List, Optional, Tuple

PERF_QUERY_RE = re.compile(r"\?v=perf\d+")
KR_BUILD_ID_RE = re.compile(
    r'(window\.KR_BUILD_ID\s*=\s*")([0-9a-fA-F]+)(")'
)
KR_FILES_RE = re.compile(
    r"(window\.KR_FILES\s*=\s*)(\{[^}]*\})"
)

# Processed in strict dependency order so downstream hashes include updated
# upstream filenames. (logical_key, is_text)
MUTABLE_ASSETS: List[Tuple[str, bool]] = [
    ("frvr-config.js", True),
    ("glcache.js", True),
    ("netguard.js", True),
    ("pkg-gl/kr_app.js", True),
    ("pkg-gl/kr_app_bg.wasm", False),
    ("pkg-gl/kr_app_bg.deferred.wasm", False),
    ("worker.js", True),
    ("main.js", True),
]


def split_logical_key(logical_key: str) -> Tuple[str, str, str]:
    """Return (subdir, stem, ext) for a logical key like pkg-gl/kr_app_bg.deferred.wasm."""
    p = Path(logical_key)
    subdir = "" if str(p.parent) == "." else p.parent.as_posix()
    return subdir, p.stem, p.suffix


def sha256_prefix(data: bytes, length: int = 12) -> str:
    return hashlib.sha256(data).hexdigest()[:length]


def build_id_for_manifest(manifest: Dict[str, str]) -> str:
    canonical = json.dumps(
        manifest, sort_keys=True, separators=(",", ":")
    ).encode("utf-8")
    return sha256_prefix(canonical, 16)


def hashed_rel_path(logical_key: str, digest12: str) -> str:
    subdir, stem, ext = split_logical_key(logical_key)
    filename = f"{stem}-{digest12}{ext}"
    return f"{subdir}/{filename}" if subdir else filename


def atomic_write_bytes(path: Path, data: bytes) -> None:
    """Write via temp file in the same directory so readers never see partial files."""
    path.parent.mkdir(parents=True, exist_ok=True)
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


def write_compressed_sidecars(path: Path, data: bytes, zstd_bin: Optional[str]) -> None:
    gz_path = path.with_name(path.name + ".gz")
    gz_data = gzip.compress(data, compresslevel=9, mtime=0)
    atomic_write_bytes(gz_path, gz_data)

    if zstd_bin:
        zst_path = path.with_name(path.name + ".zst")
        fd, tmp_name = tempfile.mkstemp(
            dir=str(path.parent), prefix=f".{zst_path.name}."
        )
        os.close(fd)
        try:
            proc = subprocess.run(
                [zstd_bin, "-q", "-f", "-19", str(path), "-o", tmp_name],
                check=False,
                capture_output=True,
                text=True,
            )
            if proc.returncode != 0:
                raise RuntimeError(
                    f"zstd failed for {path}: {proc.stderr.strip()}"
                )
            os.chmod(tmp_name, 0o644)
            os.replace(tmp_name, zst_path)
        except Exception:
            if os.path.exists(tmp_name):
                os.unlink(tmp_name)
            raise


def find_active_asset_path(
    root: Path, logical_key: str, manifest: Dict[str, str]
) -> Optional[Path]:
    mapped = manifest.get(logical_key)
    if mapped:
        candidate = root / mapped
        if candidate.is_file():
            return candidate

    subdir, stem, ext = split_logical_key(logical_key)
    base_dir = root / subdir if subdir else root
    if not base_dir.is_dir():
        return None

    pattern = re.compile(rf"^{re.escape(stem)}-[0-9a-f]{{12}}{re.escape(ext)}$")
    matches = sorted(
        (p for p in base_dir.iterdir() if p.is_file() and pattern.match(p.name)),
        key=lambda p: p.stat().st_mtime,
        reverse=True,
    )
    if matches:
        return matches[0]

    unhashed = base_dir / f"{stem}{ext}"
    if unhashed.is_file():
        return unhashed
    return None


def replace_asset_refs(text: str, rename_map: Dict[str, str]) -> str:
    """Replace old relative paths and basenames with new hashed names."""
    out = text
    for old_rel, new_rel in rename_map.items():
        if old_rel == new_rel:
            continue
        out = out.replace(old_rel, new_rel)
        old_name = Path(old_rel).name
        new_name = Path(new_rel).name
        if old_name != new_name:
            out = out.replace(old_name, new_name)
    return out


def parse_index_manifest(index_text: str) -> Tuple[Optional[str], Dict[str, str]]:
    build_match = KR_BUILD_ID_RE.search(index_text)
    old_build_id = build_match.group(2) if build_match else None

    files_match = KR_FILES_RE.search(index_text)
    if not files_match:
        raise ValueError("index.html does not contain window.KR_FILES = {...}")
    manifest = json.loads(files_match.group(2))
    if not isinstance(manifest, dict):
        raise ValueError("window.KR_FILES is not a JSON object")
    return old_build_id, {str(k): str(v) for k, v in manifest.items()}


def find_superseded_files(
    root: Path, logical_key: str, active_rel: str
) -> List[Path]:
    subdir, stem, ext = split_logical_key(logical_key)
    base_dir = root / subdir if subdir else root
    if not base_dir.is_dir():
        return []

    active_name = Path(active_rel).name
    pattern = re.compile(
        rf"^{re.escape(stem)}-[0-9a-f]{{12}}{re.escape(ext)}(?:\.(?:gz|zst))?$"
    )
    stale: List[Path] = []
    for p in sorted(base_dir.iterdir()):
        if not p.is_file() or not pattern.match(p.name):
            continue
        if p.name in (active_name, f"{active_name}.gz", f"{active_name}.zst"):
            continue
        stale.append(p)
    return stale


def process_frontend(root: Path, dry_run: bool, compress: bool) -> int:
    index_path = root / "index.html"
    if not index_path.is_file():
        print(f"error: {index_path} not found", file=sys.stderr)
        return 1

    zstd_bin = shutil.which("zstd") if compress else None
    if compress and not zstd_bin:
        print("warn: zstd not found on PATH; skipping .zst sidecars")

    orig_index_bytes = index_path.read_bytes()
    orig_index_text = orig_index_bytes.decode("utf-8")
    old_build_id, manifest = parse_index_manifest(orig_index_text)
    new_manifest = dict(manifest)
    rename_map: Dict[str, str] = {}
    changes = 0

    for logical_key, is_text in MUTABLE_ASSETS:
        active_path = find_active_asset_path(root, logical_key, manifest)
        if active_path is None:
            print(f"skip: {logical_key} (not present)")
            continue

        old_rel = active_path.relative_to(root).as_posix()
        raw_bytes = active_path.read_bytes()

        if is_text:
            text = raw_bytes.decode("utf-8")
            updated_text = PERF_QUERY_RE.sub("", text)
            updated_text = replace_asset_refs(updated_text, rename_map)
            final_bytes = updated_text.encode("utf-8")
            stripped_perf = len(PERF_QUERY_RE.findall(text))
        else:
            final_bytes = raw_bytes
            stripped_perf = 0

        digest12 = sha256_prefix(final_bytes, 12)
        new_rel = hashed_rel_path(logical_key, digest12)
        new_path = root / new_rel

        new_manifest[logical_key] = new_rel
        rename_map[old_rel] = new_rel

        needs_write = (new_rel != old_rel) or (final_bytes != raw_bytes) or not new_path.is_file()
        needs_sidecars = False
        if compress and new_path.is_file():
            if not new_path.with_name(new_path.name + ".gz").is_file():
                needs_sidecars = True
            if zstd_bin and not new_path.with_name(new_path.name + ".zst").is_file():
                needs_sidecars = True

        if needs_write or stripped_perf > 0 or needs_sidecars:
            changes += 1
            note = []
            if old_rel != new_rel:
                note.append(f"{old_rel} -> {new_rel}")
            else:
                note.append(f"{new_rel} (unchanged hash)")
            if stripped_perf:
                note.append(f"stripped {stripped_perf} ?v=perfN")
            if needs_sidecars and not needs_write:
                note.append("rebuild sidecars")
            print(f"{'[dry-run] ' if dry_run else ''}update: {', '.join(note)}")
            if not dry_run:
                if needs_write or stripped_perf > 0:
                    atomic_write_bytes(new_path, final_bytes)
                if compress:
                    write_compressed_sidecars(new_path, final_bytes, zstd_bin)
        else:
            print(f"ok: {logical_key} -> {new_rel}")

    new_build_id = build_id_for_manifest(new_manifest)
    sorted_manifest = dict(sorted(new_manifest.items()))
    manifest_json = json.dumps(sorted_manifest, separators=(",", ":"))

    new_index_text = PERF_QUERY_RE.sub("", orig_index_text)
    perf_in_index = len(PERF_QUERY_RE.findall(orig_index_text))
    new_index_text = replace_asset_refs(new_index_text, rename_map)
    new_index_text = KR_FILES_RE.sub(
        lambda m: m.group(1) + manifest_json, new_index_text, count=1
    )
    if old_build_id is not None:
        new_index_text = KR_BUILD_ID_RE.sub(
            lambda m: m.group(1) + new_build_id + m.group(3),
            new_index_text,
            count=1,
        )

    new_index_bytes = new_index_text.encode("utf-8")
    index_changed = new_index_bytes != orig_index_bytes
    if index_changed:
        changes += 1
        print(
            f"{'[dry-run] ' if dry_run else ''}update: index.html "
            f"(build_id {old_build_id} -> {new_build_id}, "
            f"stripped {perf_in_index} ?v=perfN)"
        )
        if not dry_run:
            atomic_write_bytes(index_path, new_index_bytes)
            if compress:
                write_compressed_sidecars(index_path, new_index_bytes, zstd_bin)
    else:
        print(f"ok: index.html (build_id {new_build_id})")

    # Delete superseded hash copies only after index.html points to the new ones.
    for logical_key, _ in MUTABLE_ASSETS:
        active_rel = new_manifest.get(logical_key)
        if not active_rel:
            continue
        for stale in find_superseded_files(root, logical_key, active_rel):
            changes += 1
            rel = stale.relative_to(root).as_posix()
            print(f"{'[dry-run] ' if dry_run else ''}remove: {rel}")
            if not dry_run:
                stale.unlink()

    print(
        f"done: {'dry-run ' if dry_run else ''}{changes} change(s), "
        f"build_id={new_build_id}"
    )
    return 0


def parse_args(argv: Optional[List[str]] = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Content-hash mutable KrunkRust frontend assets and update index.html."
    )
    parser.add_argument(
        "frontend_dir",
        nargs="?",
        default="/var/www/krunker-frontend",
        help="Path to frontend root directory (default: /var/www/krunker-frontend)",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Print planned changes without modifying files",
    )
    parser.add_argument(
        "--no-compress",
        action="store_true",
        help="Skip generating .gz and .zst sidecar files",
    )
    return parser.parse_args(argv)


def main() -> int:
    args = parse_args()
    root = Path(args.frontend_dir).resolve()
    if not root.is_dir():
        print(f"error: directory does not exist: {root}", file=sys.stderr)
        return 1
    return process_frontend(root, dry_run=args.dry_run, compress=not args.no_compress)


if __name__ == "__main__":
    raise SystemExit(main())
