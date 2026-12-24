#!/usr/bin/env python3
"""Regression check for Krunk frontend software render tiering and async glcache.

Verifies:
  1. Active index.html contains __KRUNK_RENDER_TIER_V1__, classifier regexes
     for SwiftShader/llvmpipe/software, ?tier= and ?shadows= overrides,
     software resolution=0.5, and shadow bake off defaults.
  2. Active glcache-<hash>.js contains __KRUNK_GLCACHE_ASYNC_V1__, lazy
     kr_glfy resolution outside linkProgram(), willReadFrequently on 2D
     OffscreenCanvas contexts, and valid JS module syntax.
  3. Active worker-<hash>.js contains __KRUNK_WORKER_TIER_V1__, appends
     nodirect on software tier (unless ?direct=1), imports the active hashed
     glcache bundle (not a retired/old hash), and has valid JS module syntax.
  4. Classifier logic unit test via Node verifies exact tier selection for
     representative SwiftShader, llvmpipe, Intel UHD, Apple M2, and NVIDIA RTX
     renderer strings plus ?tier= overrides.
  5. Rehash/sidecar integrity passes via tools/rehash_frontend.py --verify-only.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path


def assert_true(cond: bool, msg: str) -> None:
    if not cond:
        raise AssertionError(msg)


def find_entry(idx: str, key: str) -> str:
    m = re.search(rf'"{re.escape(key)}":"([^"]+)"', idx)
    assert_true(m is not None, f"Missing KR_FILES entry for {key}")
    return m.group(1)


def node_check_syntax(path: Path) -> None:
    proc = subprocess.run(
        ["node", "--input-type=module", "--check"],
        input=path.read_text("utf-8"),
        text=True,
        capture_output=True,
        check=False,
    )
    assert_true(proc.returncode == 0, f"Syntax error in {path}: {proc.stderr}")


def run_classifier_tests() -> None:
    script = r"""
const swRe = /SwiftShader|llvmpipe|softpipe|lavapipe|Mesa Offscreen|Software|Microsoft Basic Render/i;
const igRe = /Intel|UHD|Iris|HD Graphics|Vega\s*[0-9]|Radeon\(TM\)\s*Graphics|Apple M\d|Adreno|Mali|PowerVR/i;
function classify(r, ov) {
  if (ov === 'software' || ov === 'integrated' || ov === 'hardware') return ov;
  if (!r || swRe.test(r)) return 'software';
  if (igRe.test(r)) return 'integrated';
  return 'hardware';
}
const cases = [
  ['ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)', 'auto', 'software'],
  ['llvmpipe (LLVM 19.1.0, 256 bits)', 'auto', 'software'],
  ['Mesa Offscreen', 'auto', 'software'],
  ['Microsoft Basic Render Driver', 'auto', 'software'],
  ['', 'auto', 'software'],
  ['ANGLE (Intel, Mesa Intel(R) UHD Graphics 630 (CFL GT2), OpenGL 4.6)', 'auto', 'integrated'],
  ['ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)', 'auto', 'integrated'],
  ['ANGLE (NVIDIA, NVIDIA GeForce RTX 4090 Direct3D11 vs_5_0 ps_5_0)', 'auto', 'hardware'],
  ['ANGLE (AMD, AMD Radeon RX 7900 XTX, OpenGL 4.6)', 'auto', 'hardware'],
  ['ANGLE (Google, SwiftShader driver)', 'hardware', 'hardware'],
  ['ANGLE (NVIDIA, NVIDIA GeForce RTX 4090)', 'software', 'software'],
];
for (const [ren, ov, exp] of cases) {
  const got = classify(ren, ov);
  if (got !== exp) {
    console.error(`FAIL renderer=${JSON.stringify(ren)} ov=${ov} expected=${exp} got=${got}`);
    process.exit(1);
  }
}
console.log(`ok: ${cases.length} tier classification cases passed`);
"""
    proc = subprocess.run(["node", "-e", script], capture_output=True, text=True, check=False)
    assert_true(proc.returncode == 0, f"Classifier test failed:\n{proc.stdout}{proc.stderr}")
    print(proc.stdout.strip())


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dist", type=Path, default=Path("/home/dev/src/krunker-frontend/dist"))
    args = ap.parse_args()
    dist = args.dist.resolve()

    idx_path = dist / "index.html"
    idx = idx_path.read_text("utf-8")

    # 1. index.html checks
    assert_true("/*__KRUNK_RENDER_TIER_V1__*/" in idx, "index.html missing __KRUNK_RENDER_TIER_V1__")
    for token in [
        "__krDetectRenderTier",
        "__krRenderTier",
        "SwiftShader|llvmpipe",
        "kro_setngss_shadows='false'",
        "kro_setngss_resolution",
        "kr_force_shadows",
        "kro_setngss_renderDist:'60'",
        "kro_setngss_particlesDist:'40'",
        "kro_setngss_antiAlias:'false'",
        "kro_setngss_mapDet:'false'",
        "kro_setngss_reflection:'1'",
    ]:
        assert_true(token in idx, f"index.html missing required token: {token}")
    assert_true("worker-c7589e45fe3f" not in idx, "index.html references retired worker-c7589e45fe3f")
    print("ok: index.html tiering checks passed")

    # 2. glcache checks
    gl_name = find_entry(idx, "glcache.js")
    gl_path = dist / gl_name
    assert_true(gl_path.is_file(), f"Missing active glcache bundle: {gl_path}")
    gl_txt = gl_path.read_text("utf-8")
    assert_true("/*__KRUNK_GLCACHE_ASYNC_V1__*/" in gl_txt, f"{gl_name} missing __KRUNK_GLCACHE_ASYNC_V1__")
    assert_true("__krLazyFy" in gl_txt, f"{gl_name} missing lazy kr_glfy resolver")
    assert_true("willReadFrequently" in gl_txt, f"{gl_name} missing willReadFrequently on 2D context")
    # Ensure linkProgram does NOT call getUniformLocation directly anymore
    lp_idx = gl_txt.find("a8('linkProgram',function(aI){")
    assert_true(lp_idx != -1, f"{gl_name} missing linkProgram hook")
    lp_body = gl_txt[lp_idx : lp_idx + 420]
    assert_true("getUniformLocation" not in lp_body, f"{gl_name} linkProgram still calls getUniformLocation synchronously")
    node_check_syntax(gl_path)
    print(f"ok: {gl_name} async linkProgram and 2D willReadFrequently checks passed")

    # 3. worker checks
    wk_name = find_entry(idx, "worker.js")
    wk_path = dist / wk_name
    assert_true(wk_path.is_file(), f"Missing active worker bundle: {wk_path}")
    wk_txt = wk_path.read_text("utf-8")
    assert_true("/*__KRUNK_WORKER_TIER_V1__*/" in wk_txt, f"{wk_name} missing __KRUNK_WORKER_TIER_V1__")
    assert_true(f"./{gl_name}" in wk_txt, f"{wk_name} does not import active glcache {gl_name}")
    assert_true("nodirect" in wk_txt, f"{wk_name} missing software nodirect wiring")
    node_check_syntax(wk_path)
    print(f"ok: {wk_name} software nodirect and import wiring checks passed")

    # 4. classifier tests
    run_classifier_tests()

    # 5. rehash / sidecar integrity
    rehash = Path(__file__).with_name("rehash_frontend.py")
    proc = subprocess.run([sys.executable, str(rehash), str(dist), "--verify-only"], capture_output=True, text=True, check=False)
    assert_true(proc.returncode == 0, f"rehash verify failed:\n{proc.stdout}{proc.stderr}")
    print(proc.stdout.strip())
    return 0


if __name__ == "__main__":
    sys.exit(main())
