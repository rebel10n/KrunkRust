#!/usr/bin/env python3
"""Stdlib-only IEEE-754 float32 parity checker for KRBOT2 (72 -> 128 -> 64 -> 14).

Reads a KRBOT2 JSON file and a vector JSON file passed on the command line:
  python3 python_krbot2_parity.py <weights_v2.json> <vector_v2.json>
Verifies forward-pass output matches `expected_output` within tol=5.6e-8.
"""

from __future__ import annotations

import json
import struct
import sys


def f32(x: float) -> float:
    return struct.unpack("f", struct.pack("f", float(x)))[0]


def clamp_finite(x: float, lo: float, hi: float) -> float:
    v = f32(x)
    if v != v or v == float("inf") or v == float("-inf"):
        return 0.0
    if v < lo:
        return lo
    if v > hi:
        return hi
    return v


def forward_krbot2(doc: dict, core: list[float], mode_ctx: list[float], mode_id: int) -> list[float]:
    num_modes = doc["num_modes"]
    mid = mode_id if 0 <= mode_id < num_modes else 0
    emb = [f32(v) for v in doc["mode_embed"][mid]]
    sanitized_mode = [clamp_finite(v, -10.0, 10.0) for v in mode_ctx]
    cur = [f32(v) for v in core] + sanitized_mode + emb

    for layer in doc["layers"]:
        in_d = layer["in_dim"]
        out_d = layer["out_dim"]
        act = layer["activation"]
        w = layer["weight"]
        b = layer["bias"]
        assert len(cur) == in_d
        nxt = []
        for o in range(out_d):
            row = w[o]
            acc = f32(b[o])
            for i in range(in_d):
                acc = f32(acc + f32(f32(row[i]) * cur[i]))
            if act == "relu":
                acc = acc if acc > 0.0 else 0.0
            nxt.append(f32(acc))
        cur = nxt
    return cur


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: python_krbot2_parity.py <weights_v2.json> <vector_v2.json>", file=sys.stderr)
        return 2
    doc = json.loads(open(sys.argv[1], "r", encoding="utf-8").read())
    vec = json.loads(open(sys.argv[2], "r", encoding="utf-8").read())
    got = forward_krbot2(doc, vec["core"], vec["mode_ctx"], int(vec["mode_id"]))
    exp = [f32(v) for v in vec["expected_output"]]
    max_err = max(abs(a - b) for a, b in zip(got, exp))
    tol = 5.6e-8
    if max_err > tol:
        print(f"FAIL: krbot2 python max_err={max_err:.8e} > tol={tol:.8e}", file=sys.stderr)
        return 1
    print(f"OK: krbot2_python_parity max_err={max_err:.8e} tol={tol:.8e}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
