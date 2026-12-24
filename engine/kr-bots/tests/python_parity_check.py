#!/usr/bin/env python3
"""Cross-language forward-pass parity generator and verifier for engine/kr-bots.

Uses only the Python standard library (zero numpy/torch dependencies).
Generates or verifies clearly labelled TEST-ONLY fixture files under tests/fixtures/.
These weights are NOT trained and must never be used as a live bot policy.
"""

from __future__ import annotations

import json
import math
import pathlib
import struct
import sys
from typing import List


def f32(x: float) -> float:
    return struct.unpack("f", struct.pack("f", x))[0]

FEATURE_NAMES: List[str] = [
    "self_pos_x",
    "self_pos_y",
    "self_pos_z",
    "self_vel_x",
    "self_vel_y",
    "self_vel_z",
    "self_speed",
    "on_ground",
    "crouching",
    "slide_timer",
    "can_slide",
    "ammo_ratio",
    "hp_ratio",
    "reload_active",
    "yaw_sin",
    "yaw_cos",
    "pitch",
    "has_enemy",
    "enemy_rel_pos_x",
    "enemy_rel_pos_y",
    "enemy_rel_pos_z",
    "enemy_rel_vel_x",
    "enemy_rel_vel_y",
    "enemy_rel_vel_z",
    "enemy_dist",
    "enemy_los",
    "enemy_yaw_err",
    "enemy_pitch_err",
    "enemy_hp_ratio",
    "ray_0_fwd",
    "ray_1_fwd_right",
    "ray_2_right",
    "ray_3_back_right",
    "ray_4_back",
    "ray_5_back_left",
    "ray_6_left",
    "ray_7_fwd_left",
    "weapon_class",
    "weapon_range",
    "bhop_chain",
    "arc_clearance",
    "threat_yaw_err",
    "goal_dist",
    "goal_yaw_err_with_turn",
    "stuck_ratio",
    "behavior_code",
    "air_time",
    "strafe_phase_sin",
]

OBS_DIM = 48
ACT_DIM = 14


def apply_activation(name: str, x: float) -> float:
    if name == "relu":
        return x if x > 0.0 else 0.0
    if name == "tanh":
        return math.tanh(x)
    if name in ("identity", "linear", "none"):
        return x
    raise ValueError(f"unsupported activation: {name}")


def mlp_forward(weights_doc: dict, obs: List[float]) -> List[float]:
    if len(obs) != OBS_DIM:
        raise ValueError(f"expected obs len {OBS_DIM}, got {len(obs)}")
    cur = [f32(v) for v in obs]
    for layer in weights_doc["layers"]:
        in_dim = layer["in_dim"]
        out_dim = layer["out_dim"]
        act = layer["activation"]
        w = layer["weight"]
        b = layer["bias"]
        if len(cur) != in_dim:
            raise ValueError(f"layer in_dim mismatch: {len(cur)} != {in_dim}")
        nxt: List[float] = []
        for o in range(out_dim):
            row = w[o]
            acc = f32(b[o])
            for i in range(in_dim):
                acc = f32(acc + f32(f32(row[i]) * cur[i]))
            nxt.append(f32(apply_activation(act, acc)))
        cur = nxt
    if len(cur) != ACT_DIM:
        raise ValueError(f"expected act len {ACT_DIM}, got {len(cur)}")
    return cur


def make_fixture_weights() -> dict:
    # Deterministic integer-ratio weights (48 -> 16 -> 8 -> 14) so rounding is clean.
    def build_layer(in_dim: int, out_dim: int, act: str, seed_offset: int) -> dict:
        w = []
        b = []
        for o in range(out_dim):
            row = []
            for i in range(in_dim):
                val = ((o * 17 + i * 31 + seed_offset) % 19 - 9) * 0.05
                row.append(round(val, 6))
            w.append(row)
            b.append(round(((o * 13 + seed_offset) % 11 - 5) * 0.04, 6))
        return {
            "in_dim": in_dim,
            "out_dim": out_dim,
            "activation": act,
            "weight": w,
            "bias": b,
        }

    return {
        "schema": "krunkbots-mlp-v1",
        "fixture_only_not_trained": True,
        "obs_dim": OBS_DIM,
        "act_dim": ACT_DIM,
        "features": FEATURE_NAMES,
        "layers": [
            build_layer(OBS_DIM, 16, "relu", 3),
            build_layer(16, 8, "relu", 7),
            build_layer(8, ACT_DIM, "identity", 11),
        ],
    }


def make_fixture_obs() -> List[float]:
    return [round(((i * 23) % 17 - 8) * 0.125, 6) for i in range(OBS_DIM)]


def main() -> int:
    root = pathlib.Path(__file__).resolve().parent / "fixtures"
    weights_path = root / "parity_weights.json"
    vector_path = root / "parity_vector.json"

    if "--generate" in sys.argv:
        root.mkdir(parents=True, exist_ok=True)
        weights_doc = make_fixture_weights()
        obs = make_fixture_obs()
        expected = mlp_forward(weights_doc, obs)
        weights_path.write_text(json.dumps(weights_doc, indent=2) + "\n", encoding="utf-8")
        vector_path.write_text(
            json.dumps(
                {
                    "fixture_only_not_trained": True,
                    "obs": obs,
                    "expected_output": [float(v) for v in expected],
                },
                indent=2,
            )
            + "\n",
            encoding="utf-8",
        )
        print(f"generated {weights_path} and {vector_path}")
        return 0

    weights_doc = json.loads(weights_path.read_text(encoding="utf-8"))
    vec_doc = json.loads(vector_path.read_text(encoding="utf-8"))
    obs = vec_doc["obs"]
    expected = vec_doc["expected_output"]
    got = mlp_forward(weights_doc, obs)
    max_err = max(abs(a - b) for a, b in zip(got, expected))
    tol = 5.6e-8
    if max_err > tol:
        print(f"FAIL: max_err={max_err:.8e} > tol={tol:.8e}", file=sys.stderr)
        return 1
    print(f"OK: python_parity max_err={max_err:.8e} tol={tol:.8e}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
