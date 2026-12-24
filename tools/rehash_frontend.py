#!/usr/bin/env python3
"""Rehash frontend assets safely without breaking cached or live references.

Default behavior keeps the old hashed filenames on disk as aliases because
assets are served with `Cache-Control: public, max-age=31536000, immutable`.
After rewriting references across all active text files, the script scans the
whole tree (including decompressed `.gz` and `.zst` sidecars and `pkg-gl/*.js`)
and exits non-zero if:
  1. Any explicitly forbidden or replaced hash/filename survives in an active file.
  2. Any retired hash (from `*.retired*` files or superseded versions of an active
     `window.KR_FILES` entry) survives in any active file or sidecar.
  3. Any hashed asset reference (`<stem>-<12hex>.<ext>`) in an active text file
     or sidecar points to a missing file on disk.
  4. Any `.gz` or `.zst` sidecar does not match its uncompressed parent bytes.

Supports `--remote <ssh-target>:<dir>` (for example `edge:/var/www/krunker-frontend`)
to execute verification or rehashing directly against the edge tree over SSH.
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

TEXT_EXTS = {
    ".html",
    ".htm",
    ".js",
    ".mjs",
    ".cjs",
    ".json",
    ".css",
    ".txt",
    ".xml",
    ".svg",
    ".map",
}

HASHED_NAME_RE = re.compile(r"^(?P<stem>.+)-(?P<hash>[0-9a-f]{12})(?P<ext>\.[^.]+)$")
HASHED_REF_RE = re.compile(
    rb"(?<![0-9a-zA-Z_-])(?P<ref>(?:[a-zA-Z0-9_.-]+/)*[a-zA-Z0-9_.-]+-[0-9a-f]{12}\.(?:js|mjs|cjs|wasm|json|bin|txt|css))(?![0-9a-zA-Z_.-])"
)
KR_FILES_RE = re.compile(r"(window\.KR_FILES\s*=\s*)(\{[^}]*\})")
KR_BUILD_ID_RE = re.compile(r'(window\.KR_BUILD_ID\s*=\s*")([0-9a-fA-F]+)(")')
SCRIPT_TAG_RE = re.compile(r"<script\b([^>]*)>(.*?)</script>", re.IGNORECASE | re.DOTALL)
SRC_ATTR_RE = re.compile(r"""(\bsrc\s*=\s*)(["'])(.*?)\2""", re.IGNORECASE)


def _normalize_src_hash(src: str) -> str:
    """Normalize a hashed asset filename inside a src attribute to <stem>-<HASH><ext>."""
    p = Path(src)
    m = HASHED_NAME_RE.match(p.name)
    if not m:
        return src
    norm_name = f"{m.group('stem')}-<HASH>{m.group('ext')}"
    if "/" not in src:
        return norm_name
    prefix = src.rsplit("/", 1)[0]
    return f"{prefix}/{norm_name}"


SDK_READY_GATE_RE = re.compile(
    r"^/\*__KRUNK_SDK_READY_GATE__\*/.*s\.src='(\./boot-[0-9a-f]{12}\.js)'",
    re.DOTALL,
)
MAIN_GATE_RE = re.compile(
    r"^/\*__KRUNK_MAIN_GATE__\*/.*s\.src='(\./main-[0-9a-f]{12}\.js)'",
    re.DOTALL,
)
W_VALIDATE_NEEDLE = "W.validate(new Uint8Array("


def _extract_w_validate_probe(html_text: str) -> str | None:
    """Return the script body of the inline W.validate(...) probe with hashed asset names normalized."""
    for m in SCRIPT_TAG_RE.finditer(html_text):
        body = m.group(2)
        if W_VALIDATE_NEEDLE in body:
            return re.sub(r"-[0-9a-f]{12}(\.(?:js|mjs|wasm|json|bin|css))", r"-<hash>\1", body)
    return None


def _script_signature(html_text: str) -> list[tuple[str, str]]:
    """Return ordered list of (normalized_attrs, marker) for every <script> tag.

    Recognizes the exact SDK_READY_GATE and MAIN_GATE inline gate shapes so
    transitioning from static boot-*.js / main-*.js tags (or rehashing them)
    passes while keeping strict tag count, attribute, and order checks.
    """
    sig: list[tuple[str, str]] = []
    for m in SCRIPT_TAG_RE.finditer(html_text):
        attrs = m.group(1)
        body = m.group(2)
        norm_attrs = SRC_ATTR_RE.sub(
            lambda sm: f"{sm.group(1)}{sm.group(2)}{_normalize_src_hash(sm.group(3))}{sm.group(2)}",
            attrs,
        )
        norm_attrs = re.sub(r"\s+", " ", norm_attrs).strip()
        marker = "kr_sdk_script" if "__krSdkScript" in body else ""
        if not norm_attrs:
            gm_boot = SDK_READY_GATE_RE.match(body)
            gm_main = MAIN_GATE_RE.match(body)
            if gm_boot:
                sig.append(("gate:sdk_ready", _normalize_src_hash(gm_boot.group(1))))
                continue
            if gm_main:
                sig.append(("gate:main", _normalize_src_hash(gm_main.group(1))))
                continue
        sig.append((norm_attrs, marker))
    return sig


def _is_known_gate_pair(old_s: tuple[str, str], new_s: tuple[str, str]) -> bool:
    """Allow static boot/main tag <-> exact corresponding async gate shape."""
    pairs = {
        ('src="./boot-<HASH>.js"', "gate:sdk_ready", "./boot-<HASH>.js"),
        ('type="module" src="./main-<HASH>.js"', "gate:main", "./main-<HASH>.js"),
    }
    for static_attr, gate_key, norm_target in pairs:
        if old_s == (static_attr, "") and new_s == (gate_key, norm_target):
            return True
        if old_s == (gate_key, norm_target) and new_s == (static_attr, ""):
            return True
    return False


def verify_index_script_invariants(orig_html: str, new_html: str) -> list[str]:
    """Fail if script tag count, order, attributes, W.validate probe, or SDK load ordering changed."""
    errs: list[str] = []
    orig_sig = _script_signature(orig_html)
    new_sig = _script_signature(new_html)
    if len(orig_sig) != len(new_sig):
        errs.append(f"script tag count changed: {len(orig_sig)} -> {len(new_sig)}")
    elif orig_sig != new_sig:
        for i, (old_s, new_s) in enumerate(zip(orig_sig, new_sig), 1):
            if old_s != new_s and not _is_known_gate_pair(old_s, new_s):
                errs.append(f"script tag #{i} changed: {old_s!r} -> {new_s!r}")

    orig_probe = _extract_w_validate_probe(orig_html)
    if orig_probe is not None:
        new_probe = _extract_w_validate_probe(new_html)
        if new_probe is None:
            errs.append("inline W.validate probe missing from index.html")
        elif new_probe != orig_probe:
            errs.append("inline W.validate probe bytes changed in index.html")

    errs.extend(verify_sdk_load_order(new_html))
    return errs


def verify_sdk_load_order(html_text: str) -> list[str]:
    """Ensure sdkguard loads before any inline __krSdkScript() invocation and FRVR SDK refs remain."""
    errs: list[str] = []
    sdkguard_pos = -1
    first_call_pos = -1
    for m in SCRIPT_TAG_RE.finditer(html_text):
        attrs = m.group(1)
        body = m.group(2)
        sm = SRC_ATTR_RE.search(attrs)
        if sm and "sdkguard-" in sm.group(3) and sdkguard_pos == -1:
            sdkguard_pos = m.start()
        if "__krSdkScript(" in body and first_call_pos == -1:
            first_call_pos = m.start()
    if first_call_pos != -1 and sdkguard_pos == -1:
        errs.append("index.html calls __krSdkScript() but has no <script src='...sdkguard-...'> tag")
    elif first_call_pos != -1 and sdkguard_pos > first_call_pos:
        errs.append("index.html loads sdkguard after the first __krSdkScript() call")
    if "frvr-sdk.min-" not in html_text:
        errs.append("index.html is missing frvr-sdk.min- reference")
    if "frvr-channel-web.min-" not in html_text:
        errs.append("index.html is missing frvr-channel-web.min- reference")
    return errs


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def is_ignored_file(rel: str, name: str) -> bool:
    if (
        name.endswith(".bak")
        or name.endswith(".prev")
        or name.endswith(".orig")
        or ".bak-" in name
        or ".prev-" in name
        or ".retired" in name
    ):
        return True
    if rel == "MANIFEST.tsv" or rel.startswith("MANIFEST.tsv."):
        return True
    if rel.startswith(("snapshot/", "builds/")):
        return True
    return False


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


def write_sidecars(path: Path, data: bytes, write_gz: bool = True, write_zst: bool = True) -> None:
    if write_gz:
        gz_bytes = gzip.compress(data, compresslevel=9, mtime=0)
        atomic_write(path.with_name(path.name + ".gz"), gz_bytes)
    if write_zst and shutil.which("zstd"):
        zst_tmp = path.with_name(path.name + ".zst.tmp")
        proc = subprocess.run(
            ["zstd", "-q", "-19", "-f", "-o", str(zst_tmp), str(path)],
            capture_output=True,
            text=True,
            check=False,
        )
        if proc.returncode != 0:
            if zst_tmp.exists():
                zst_tmp.unlink()
            raise RuntimeError(f"zstd failed for {path}: {proc.stderr.strip()}")
        os.chmod(zst_tmp, 0o644)
        os.replace(zst_tmp, path.with_name(path.name + ".zst"))


def read_payload(path: Path) -> bytes:
    name = path.name
    if name.endswith(".gz"):
        with gzip.open(path, "rb") as f:
            return f.read()
    if name.endswith(".zst"):
        proc = subprocess.run(["zstd", "-dc", str(path)], capture_output=True, check=False)
        if proc.returncode != 0:
            raise RuntimeError(f"zstd -dc failed for {path}: {proc.stderr.decode('latin1', 'replace')}")
        return proc.stdout
    return path.read_bytes()


def hashed_name_for(rel: str, data: bytes) -> str:
    p = Path(rel)
    digest12 = sha256_bytes(data)[:12]
    m = HASHED_NAME_RE.match(p.name)
    if m:
        new_name = f"{m.group('stem')}-{digest12}{m.group('ext')}"
    else:
        new_name = f"{p.stem}-{digest12}{p.suffix}"
    return str(p.parent / new_name) if str(p.parent) != "." else new_name


def parse_mapping(spec: str) -> tuple[str, str]:
    if "=" not in spec:
        raise argparse.ArgumentTypeError(f"Expected OLD=NEW, got {spec!r}")
    old, new = spec.split("=", 1)
    old = old.lstrip("./")
    new = new.lstrip("./")
    if not old or not new:
        raise argparse.ArgumentTypeError(f"Empty path in mapping {spec!r}")
    return old, new


def collect_active_text_files(root: Path) -> list[Path]:
    out: list[Path] = []
    for dp, _, fns in os.walk(root):
        for fn in sorted(fns):
            fp = Path(dp) / fn
            rel = fp.relative_to(root).as_posix()
            if is_ignored_file(rel, fn):
                continue
            if fn.endswith((".gz", ".zst")):
                continue
            if fp.suffix.lower() in TEXT_EXTS:
                out.append(fp)
    return out


def parse_kr_files(root: Path) -> dict[str, str]:
    index_fp = root / "index.html"
    if not index_fp.is_file():
        return {}
    text = index_fp.read_text("utf-8", errors="replace")
    m = KR_FILES_RE.search(text)
    if not m:
        return {}
    try:
        obj = json.loads(m.group(2))
        if isinstance(obj, dict):
            return {str(k): str(v) for k, v in obj.items()}
    except Exception:
        pass
    return {}


def update_build_id_in_index(root: Path, dry_run: bool) -> bool:
    index_fp = root / "index.html"
    if not index_fp.is_file():
        return False
    orig = index_fp.read_text("utf-8")
    m = KR_FILES_RE.search(orig)
    bm = KR_BUILD_ID_RE.search(orig)
    if not m or not bm:
        return False
    try:
        manifest = json.loads(m.group(2))
    except Exception:
        return False
    canonical = json.dumps(manifest, sort_keys=True, separators=(",", ":")).encode("utf-8")
    new_build_id = sha256_bytes(canonical)[:16]
    if new_build_id == bm.group(2):
        return False
    updated = KR_BUILD_ID_RE.sub(lambda mm: mm.group(1) + new_build_id + mm.group(3), orig, count=1)
    if not dry_run:
        data = updated.encode("utf-8")
        atomic_write(index_fp, data)
        if index_fp.with_name(index_fp.name + ".gz").exists() or index_fp.with_name(index_fp.name + ".zst").exists():
            write_sidecars(index_fp, data, write_gz=True, write_zst=index_fp.with_name(index_fp.name + ".zst").exists())
    return True


def discover_tree_state(root: Path) -> tuple[set[str], set[str], set[str]]:
    """Return (active_rels, active_basenames, retired_names)."""
    active_rels: set[str] = set()
    active_basenames: set[str] = set()
    retired_names: set[str] = set()

    for dp, _, fns in os.walk(root):
        for fn in sorted(fns):
            fp = Path(dp) / fn
            rel = fp.relative_to(root).as_posix()
            if rel.startswith(("snapshot/", "builds/")):
                continue
            if ".retired" in fn:
                base = fn.split(".retired", 1)[0]
                if base.endswith(".gz"):
                    base = base[:-3]
                elif base.endswith(".zst"):
                    base = base[:-4]
                if HASHED_NAME_RE.match(base):
                    retired_names.add(base)
                continue
            if is_ignored_file(rel, fn):
                continue
            if fn.endswith((".gz", ".zst")):
                continue
            active_rels.add(rel)
            active_basenames.add(fn)

    # A retired name that was restored as an active alias is no longer missing/retired.
    retired_names -= active_basenames
    return active_rels, active_basenames, retired_names


def verify_tree_integrity(
    root: Path,
    forbidden: set[str],
    alias_files: set[str],
    check_refs: bool = True,
    check_sidecars: bool = True,
) -> list[tuple[str, str, str]]:
    """Scan all active files (uncompressed, .gz, .zst) for:
      - explicit forbidden patterns
      - retired hashes (from *.retired* files not currently active)
      - superseded hashes (an active KR_FILES bundle referencing an older hash of another KR_FILES asset)
      - broken hashed references (pointing to nonexistent active files)
      - sidecar byte mismatches (.gz/.zst != uncompressed parent)

    Returns list of (rel_path, kind, detail).
    """
    active_rels, active_basenames, retired_names = discover_tree_state(root)
    kr_files = parse_kr_files(root)
    kr_active_rels = set(kr_files.values())
    kr_active_rels.add("index.html")
    # Map (subdir, stem, ext) -> active hashed filename from index.html KR_FILES
    kr_stem_to_active: dict[tuple[str, str, str], str] = {}
    for _, rel_val in kr_files.items():
        p = Path(rel_val)
        m = HASHED_NAME_RE.match(p.name)
        if m:
            subdir = "" if str(p.parent) == "." else p.parent.as_posix()
            kr_stem_to_active[(subdir, m.group("stem"), m.group("ext"))] = p.name

    all_forbidden = set(forbidden) | retired_names
    rx_forbidden = (
        re.compile(b"|".join(re.escape(s.encode("utf-8")) for s in sorted(all_forbidden)))
        if all_forbidden
        else None
    )

    errors: list[tuple[str, str, str]] = []

    for dp, _, fns in os.walk(root):
        for fn in sorted(fns):
            fp = Path(dp) / fn
            rel = fp.relative_to(root).as_posix()
            if is_ignored_file(rel, fn):
                continue

            is_sidecar = fn.endswith((".gz", ".zst"))
            base_rel = rel[:-3] if rel.endswith(".gz") else (rel[:-4] if rel.endswith(".zst") else rel)
            base_fp = root / base_rel

            if base_rel in alias_files:
                continue

            # Only scan text files (or sidecars of text files) for string/ref checks,
            # plus sidecar integrity for ALL files including .wasm.
            if is_sidecar and check_sidecars:
                if not base_fp.is_file():
                    errors.append((rel, "ORPHAN_SIDECAR", f"missing parent {base_rel}"))
                    continue
                try:
                    sidecar_data = read_payload(fp)
                    parent_data = base_fp.read_bytes()
                    if sidecar_data != parent_data:
                        errors.append((rel, "SIDECAR_MISMATCH", f"decompressed bytes differ from {base_rel}"))
                except Exception as exc:
                    errors.append((rel, "READ_ERROR", str(exc)))
                    continue
                data = sidecar_data
            else:
                if base_fp.suffix.lower() not in TEXT_EXTS:
                    continue
                try:
                    data = read_payload(fp)
                except Exception as exc:
                    errors.append((rel, "READ_ERROR", str(exc)))
                    continue

            if base_fp.suffix.lower() not in TEXT_EXTS:
                continue

            if rx_forbidden is not None:
                for m in rx_forbidden.finditer(data):
                    hit = m.group(0).decode("utf-8", "replace")
                    kind = "RETIRED_REF" if hit in retired_names else "FORBIDDEN_REF"
                    errors.append((rel, kind, f"byte {m.start()}: {hit}"))

            if check_refs:
                parent_dir = Path(base_rel).parent.as_posix()
                seen_missing: set[str] = set()
                seen_superseded: set[str] = set()
                is_live_entry = base_rel in kr_active_rels
                for m in HASHED_REF_RE.finditer(data):
                    ref = m.group("ref").decode("utf-8", "replace")
                    ref_p = Path(ref)
                    ref_m = HASHED_NAME_RE.match(ref_p.name)
                    if is_live_entry and ref_m and ref not in seen_superseded:
                        ref_subdir = "" if str(ref_p.parent) == "." else ref_p.parent.as_posix()
                        key = (ref_subdir, ref_m.group("stem"), ref_m.group("ext"))
                        expected = kr_stem_to_active.get(key)
                        if expected is None and ref_subdir == "":
                            # Also check if stem exists under any subdir? No, avoid false positives across subdirs.
                            pass
                        if expected and expected != ref_p.name:
                            seen_superseded.add(ref)
                            errors.append(
                                (rel, "SUPERSEDED_REF", f"byte {m.start()}: references {ref} but KR_FILES active is {expected}")
                            )
                    if ref in seen_missing:
                        continue
                    # Resolve either from root or relative to parent_dir.
                    candidates = [ref]
                    if parent_dir != ".":
                        candidates.append(f"{parent_dir}/{ref}")
                    if any(c in active_rels for c in candidates) or ref_p.name in active_basenames:
                        continue
                    seen_missing.add(ref)
                    errors.append((rel, "MISSING_REF", f"byte {m.start()}: {ref} does not exist"))

    index_fp = root / "index.html"
    if index_fp.is_file():
        for msg in verify_sdk_load_order(index_fp.read_text("utf-8", errors="replace")):
            errors.append(("index.html", "SDK_ORDER", msg))

    return errors


def apply_replacements(
    root: Path, replacements: dict[str, str], cascade_js: bool, dry_run: bool
) -> tuple[list[str], dict[str, str]]:
    """Rewrite references across all active text files (including pkg-gl/*.js)."""
    modified: list[str] = []
    cascaded: dict[str, str] = {}

    for fp in collect_active_text_files(root):
        rel = fp.relative_to(root).as_posix()
        if rel in replacements:
            continue
        raw = fp.read_bytes()
        updated = raw
        for old, new in replacements.items():
            old_b = old.encode("utf-8")
            new_b = new.encode("utf-8")
            if old_b in updated:
                updated = updated.replace(old_b, new_b)
            old_name_b = Path(old).name.encode("utf-8")
            new_name_b = Path(new).name.encode("utf-8")
            if old_name_b != old_b and old_name_b in updated:
                updated = updated.replace(old_name_b, new_name_b)
        if updated == raw:
            continue

        if rel == "index.html":
            inv_errs = verify_index_script_invariants(
                raw.decode("utf-8", errors="replace"),
                updated.decode("utf-8", errors="replace"),
            )
            if inv_errs:
                raise RuntimeError(
                    "index.html script-tag invariant failed before write: " + "; ".join(inv_errs)
                )

        if cascade_js and fp.suffix.lower() in {".js", ".mjs"} and HASHED_NAME_RE.match(fp.name):
            new_rel = hashed_name_for(rel, updated)
            if new_rel != rel:
                cascaded[rel] = new_rel
                if not dry_run:
                    new_fp = root / new_rel
                    atomic_write(new_fp, updated)
                    write_sidecars(new_fp, updated)
                modified.append(f"{rel} -> {new_rel}")
                continue

        if not dry_run:
            atomic_write(fp, updated)
            if fp.with_name(fp.name + ".gz").exists() or fp.with_name(fp.name + ".zst").exists():
                write_sidecars(fp, updated, write_gz=True, write_zst=fp.with_name(fp.name + ".zst").exists())
        modified.append(rel)

    return modified, cascaded


def run_remote(remote_spec: str, forward_args: list[str]) -> int:
    if ":" not in remote_spec:
        print(f"error: --remote expects HOST:PATH, got {remote_spec!r}", file=sys.stderr)
        return 1
    host, remote_dir = remote_spec.split(":", 1)
    script_bytes = Path(__file__).read_bytes()
    cmd = ["ssh", host, "python3", "-", remote_dir, *forward_args]
    proc = subprocess.run(cmd, input=script_bytes)
    return proc.returncode


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Safely rehash frontend assets and hard-fail if any stale or broken reference survives."
    )
    parser.add_argument("root", nargs="?", type=Path, help="Frontend root directory (omit if --remote is set)")
    parser.add_argument(
        "--remote",
        metavar="HOST:DIR",
        help="Run this script over SSH against HOST:DIR (e.g. edge:/var/www/krunker-frontend)",
    )
    parser.add_argument(
        "--replace",
        action="append",
        default=[],
        type=parse_mapping,
        metavar="OLD=NEW",
        help="Replace references to OLD with NEW (repeatable)",
    )
    parser.add_argument(
        "--rehash",
        action="append",
        default=[],
        metavar="RELPATH",
        help="Compute content hash for RELPATH, copy to hashed name, and rewrite references",
    )
    parser.add_argument(
        "--cascade",
        action="store_true",
        help="When a hashed .js/.mjs file is modified by a rewrite, copy it to its new hash and rewrite references to it",
    )
    parser.add_argument(
        "--verify-only",
        action="store_true",
        help="Only verify tree integrity (no retired refs, no missing hashed refs, valid .gz/.zst sidecars)",
    )
    parser.add_argument(
        "--forbid",
        action="append",
        default=[],
        help="Additional substring that must not appear in any active file (uncompressed, .gz, or .zst)",
    )
    parser.add_argument(
        "--allow-alias",
        action="append",
        default=[],
        help="Relative path of an old alias file to skip during verification (repeatable)",
    )
    parser.add_argument(
        "--no-check-refs",
        action="store_true",
        help="Skip referential integrity scan for missing hashed targets",
    )
    parser.add_argument(
        "--no-check-sidecars",
        action="store_true",
        help="Skip .gz/.zst byte-equality verification",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Report planned changes without modifying files",
    )
    args = parser.parse_args()

    if args.remote:
        fwd: list[str] = []
        for old, new in args.replace:
            fwd.extend(["--replace", f"{old}={new}"])
        for rel in args.rehash:
            fwd.extend(["--rehash", rel])
        if args.cascade:
            fwd.append("--cascade")
        if args.verify_only:
            fwd.append("--verify-only")
        for f in args.forbid:
            fwd.extend(["--forbid", f])
        for a in args.allow_alias:
            fwd.extend(["--allow-alias", a])
        if args.no_check_refs:
            fwd.append("--no-check-refs")
        if args.no_check_sidecars:
            fwd.append("--no-check-sidecars")
        if args.dry_run:
            fwd.append("--dry-run")
        return run_remote(args.remote, fwd)

    if args.root is None:
        parser.error("root directory is required unless --remote is specified")

    root: Path = args.root.resolve()
    if not root.is_dir():
        print(f"error: root directory not found: {root}", file=sys.stderr)
        return 1

    replacements: dict[str, str] = {}
    alias_files: set[str] = {a.lstrip("./") for a in args.allow_alias}

    for old, new in args.replace:
        replacements[old] = new
        alias_files.add(old)

    for rel_in in args.rehash:
        rel = rel_in.lstrip("./")
        src = root / rel
        if not src.is_file():
            print(f"error: file to rehash not found: {src}", file=sys.stderr)
            return 1
        data = src.read_bytes()
        new_rel = hashed_name_for(rel, data)
        if new_rel != rel:
            if not args.dry_run:
                dst = root / new_rel
                atomic_write(dst, data)
                write_sidecars(dst, data)
            replacements[rel] = new_rel
            alias_files.add(rel)
            print(f"rehash: {rel} -> {new_rel} sha256={sha256_bytes(data)}")
        else:
            print(f"ok: {rel} already matches content hash")

    forbidden: set[str] = set(args.forbid)
    for old in replacements:
        forbidden.add(old)
        forbidden.add(Path(old).name)

    if not args.verify_only and replacements:
        pending = dict(replacements)
        seen_repls: dict[str, str] = {}
        while pending:
            seen_repls.update(pending)
            modified, cascaded = apply_replacements(root, pending, cascade_js=args.cascade, dry_run=args.dry_run)
            for item in modified:
                print(f"{'[dry-run] ' if args.dry_run else ''}updated: {item}")
            pending = {}
            for old_c, new_c in cascaded.items():
                if old_c not in seen_repls:
                    pending[old_c] = new_c
                    alias_files.add(old_c)
                    forbidden.add(old_c)
                    forbidden.add(Path(old_c).name)
                    print(f"cascade: {old_c} -> {new_c}")
        if update_build_id_in_index(root, dry_run=args.dry_run):
            print(f"{'[dry-run] ' if args.dry_run else ''}updated: index.html KR_BUILD_ID")

    if args.dry_run and not args.verify_only:
        print("[dry-run] skipping post-rewrite verification")
        return 0

    errors = verify_tree_integrity(
        root,
        forbidden=forbidden,
        alias_files=alias_files,
        check_refs=not args.no_check_refs,
        check_sidecars=not args.no_check_sidecars,
    )
    if errors:
        print(f"error: {len(errors)} integrity violation(s) found:", file=sys.stderr)
        for rel, kind, detail in errors:
            print(f"  [{kind}] {rel}: {detail}", file=sys.stderr)
        return 2

    print(
        f"ok: verified 0 stale/missing references and valid .gz/.zst sidecars across active tree "
        f"(explicit forbid patterns: {len(forbidden)})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
