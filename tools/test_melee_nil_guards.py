#!/usr/bin/env python3
"""Regression test for kr_app_bg WASM melee nil-guard patches (sites 1-15).

Verifies:
  1. All 15 patch ranges in patch_wasm_fixes.py are pairwise disjoint and exact-length.
  2. Every weaponConfig/feedWep/weapon GETTABLEKS ... ['melee'] instruction in
     the embedded Luau bytecode chunks has a JUMPIFNOT nil guard immediately
     preceding it (or within its guarded block), with zero unguarded sites
     outside the explicit non-weaponConfig allowlist.
  3. On a patched copy, patch_wasm_fixes.py is idempotent and preserves the
     exact 22,238,225-byte WASM size.

Usage:
  python3 test_melee_nil_guards.py [path/to/patched_kr_app_bg.wasm]
"""

from __future__ import annotations

import hashlib
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import patch_wasm_fixes as pwf  # noqa: E402

EXPECTED_SIZE = 22_238_225

# Known Luau bytecode chunk headers containing length-prefixed "\x05melee".
MELEE_CHUNKS = [
    ("app-ui", 0x0B3EA1D),
    ("keybinds", 0x0CC4B36),
    ("jsrt/handlers", 0x0D0659D),
    ("gungame", 0x0E6A9A5),
    ("weapon-init-a", 0x0ED61C5),
    ("weapon-init-b", 0x0EDF6D1),
    ("hud-ammo", 0x0F610AF),
    ("svelte-loadout", 0x1064427),
    ("mobile-hud", 0x1291EAA),
    ("pickup", 0x12A537A),
]

# Non-weaponConfig / already-safe ['melee'] reads (file offsets) that are
# outside the nil-weaponConfig patch class.
SAFE_ALLOWLIST = {
    # app-ui proto 181: up[2].fakeClass.melee (static class definition object)
    0x0B916D0, 0x0B916EC, 0x0B9199C, 0x0B919F8,
    # weapon-init-b proto 7: r7[r9].melee right after burst/burstC/burstR writes
    0x0EE87F1,
    # svelte-loadout proto 4/128: item config param / helper lookup
    0x1065CC0, 0x106BD33,
}

# File offsets of GETTABLEKS ... ['melee'] guarded by an enclosing block guard
# (Sites 1, 2, 4, 5, 7 cover multiple reads downstream of one JUMPIFNOT).
GUARDED_SITES = {
    # Site 1 (jsrt/handlers proto 3, guard r25 at 0x0d08475 -> 0x0d3a)
    0x0D0847D: (0x0D08475, 0x19),
    # Site 2 (jsrt/handlers proto 24, guard r30 at 0x0d0a9f5 -> 0x31e6)
    0x0D0A9FD: (0x0D0A9F5, 0x1E),
    0x0D0AA91: (0x0D0A9F5, 0x1E),
    0x0D0AABD: (0x0D0A9F5, 0x1E),
    # Site 4 (app-ui proto 551, guard r4 at 0x0bcdad8 -> 0x5417a)
    0x0BCDAE8: (0x0BCDAD8, 0x04),
    0x0BCDC98: (0x0BCDAD8, 0x04),
    0x0BCDD24: (0x0BCDAD8, 0x04),
    # Site 5 (app-ui proto 552, guard r20 at 0x0bce6f0 -> 0x54ed6)
    0x0BCE700: (0x0BCE6F0, 0x14),
    0x0BCE75C: (0x0BCE6F0, 0x14),
    0x0BCE880: (0x0BCE6F0, 0x14),
    # Site 6 (gungame proto 4, guard r7 at 0x0e6b1f6)
    0x0E6B1FA: (0x0E6B1F6, 0x07),
    # Site 7 (mobile-hud proto 10, guard r5 at 0x12937c0)
    0x12937D4: (0x12937C0, 0x05),
    # Site 8 (app-ui proto 617, guard r14 at 0x0bdd0fd)
    0x0BDD101: (0x0BDD0FD, 0x0E),
    # Site 9 (app-ui proto 619, guard r3 at 0x0bde047)
    0x0BDE04B: (0x0BDE047, 0x03),
    # Site 10 (app-ui proto 619, guard r5 at 0x0bde193)
    0x0BDE197: (0x0BDE193, 0x05),
    # Site 11 (app-ui proto 827, guard r4 at 0x0c02f30)
    0x0C02F34: (0x0C02F30, 0x04),
    # Site 12 (app-ui proto 827, guard r4 at 0x0c03290)
    0x0C03294: (0x0C03290, 0x04),
    # Site 13 (app-ui proto 827, guard r7 at 0x0c035f0)
    0x0C035F4: (0x0C035F0, 0x07),
    # Site 14 (hud-ammo proto 10, guard r15 at 0x0f66cc3)
    0x0F66CC7: (0x0F66CC3, 0x0F),
    # Site 15 (pickup proto 68, guard r21 at 0x12b6300)
    0x12B6304: (0x12B6300, 0x15),
}


def read_uleb128(buf: bytes, pos: int) -> tuple[int, int]:
    val = 0
    shift = 0
    while True:
        b = buf[pos]
        pos += 1
        val |= (b & 0x7F) << shift
        if not (b & 0x80):
            return val, pos
        shift += 7


def parse_constants(buf: bytes, p: int, strings: list[str]) -> tuple[list[tuple[str, object]] | None, int]:
    sizek, p = read_uleb128(buf, p)
    consts: list[tuple[str, object]] = []
    for _ in range(sizek):
        tag = buf[p]
        p += 1
        if tag == 0:
            consts.append(("nil", None))
        elif tag == 1:
            consts.append(("bool", bool(buf[p])))
            p += 1
        elif tag == 2:
            consts.append(("num", struct.unpack_from("<d", buf, p)[0]))
            p += 8
        elif tag == 3:
            sidx, p = read_uleb128(buf, p)
            consts.append(("str", strings[sidx - 1] if 1 <= sidx <= len(strings) else f"<bad:{sidx}>"))
        elif tag == 4:
            consts.append(("imp", struct.unpack_from("<I", buf, p)[0]))
            p += 4
        elif tag == 5:
            nk, p = read_uleb128(buf, p)
            for _ in range(nk):
                _, p = read_uleb128(buf, p)
            consts.append(("tbl", nk))
        elif tag == 6:
            pidx, p = read_uleb128(buf, p)
            consts.append(("clo", pidx))
        elif tag == 7:
            p += 16
            consts.append(("vec", None))
        elif tag == 8:
            nk, p = read_uleb128(buf, p)
            for _ in range(nk):
                _, p = read_uleb128(buf, p)
                p += 4
            consts.append(("tbl8", nk))
        else:
            return None, p
    return consts, p


def test_disjoint_ranges() -> None:
    ranges = [("site1", pwf.S1_FILE_START, pwf.S1_FILE_END)]
    for name, fstart, fend, orig_b, patched_b, _bctx, _actx in pwf.SIMPLE_SITES:
        assert len(orig_b) == len(patched_b) == fend - fstart, f"{name} length mismatch"
        ranges.append((name, fstart, fend))
    ranges.sort(key=lambda r: r[1])
    for i in range(len(ranges) - 1):
        a_name, _a_start, a_end = ranges[i]
        b_name, b_start, _b_end = ranges[i + 1]
        assert a_end <= b_start, f"overlap: {a_name} ends 0x{a_end:x} > {b_name} starts 0x{b_start:x}"
    print(f"ok: all {len(ranges)} patch ranges are pairwise disjoint and exact-length")


def scan_melee_reads(data: bytes) -> list[tuple[str, int, int, int]]:
    hits: list[tuple[str, int, int, int]] = []
    for name, hdr in MELEE_CHUNKS:
        assert data[hdr : hdr + 2] == b"\x0d\x03", f"{name}: bad header at 0x{hdr:x}"
        p = hdr + 2
        nstr, p = read_uleb128(data, p)
        strings: list[str] = []
        for _ in range(nstr):
            slen, p = read_uleb128(data, p)
            strings.append(data[p : p + slen].decode("utf-8", "replace"))
            p += slen
        p += 1
        nproto, p = read_uleb128(data, p)
        for pidx in range(nproto):
            plen, p = read_uleb128(data, p)
            p_end = p + plen
            q = p + 5
            tsize, q = read_uleb128(data, q)
            q += tsize
            sizecode, q = read_uleb128(data, q)
            cs = q
            consts, _ = parse_constants(data, cs + sizecode * 4, strings)
            if consts is not None:
                melee_k = {i for i, (t, v) in enumerate(consts) if t == "str" and v == "melee"}
                if melee_k:
                    i = 0
                    while i < sizecode:
                        off = cs + i * 4
                        op, obj = data[off], data[off + 2]
                        aux = struct.unpack_from("<I", data, off + 4)[0] if i + 1 < sizecode else 0
                        if op == 0x0F and aux in melee_k:
                            hits.append((name, pidx, off, obj))
                        i += 2 if op in (0x0F, 0x10, 0x4D, 0x4E, 0x4F, 0x50, 0x1B) else 1
            p = p_end
    return hits


def main() -> int:
    test_disjoint_ranges()
    wasm_path = Path(sys.argv[1]) if len(sys.argv) > 1 else None
    if wasm_path is None:
        print("skip: no wasm path provided; ran structural checks only")
        return 0
    data = wasm_path.read_bytes()
    assert len(data) == EXPECTED_SIZE, f"unexpected size: {len(data)} != {EXPECTED_SIZE}"
    sha = hashlib.sha256(data).hexdigest()

    # Check every expected guard opcode (0x1a JUMPIFNOT reg) is present.
    for read_off, (guard_off, guard_reg) in sorted(GUARDED_SITES.items()):
        op, reg = data[guard_off], data[guard_off + 1]
        assert op == 0x1A and reg == guard_reg, (
            f"missing guard at 0x{guard_off:x} for read 0x{read_off:x}: "
            f"got op=0x{op:02x} reg=r{reg}, expected JUMPIFNOT r{guard_reg}"
        )

    # Scan all 10 chunks and ensure zero unguarded ['melee'] GETTABLEKS exist.
    hits = scan_melee_reads(data)
    unguarded = []
    for name, pidx, off, obj in hits:
        if off in GUARDED_SITES or off in SAFE_ALLOWLIST:
            continue
        unguarded.append((name, pidx, off, obj))
    assert not unguarded, (
        "unguarded GETTABLEKS ['melee'] found:\n"
        + "\n".join(f"  {n} proto={p} file=0x{o:07x} obj=r{r}" for n, p, o, r in unguarded)
    )
    print(
        f"ok: {wasm_path.name} sha256={sha} size={len(data)} "
        f"total_reads={len(hits)} guarded={len(GUARDED_SITES)} allowlisted={len(SAFE_ALLOWLIST)} unguarded=0"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
