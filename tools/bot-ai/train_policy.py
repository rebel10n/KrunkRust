#!/usr/bin/env python3
"""GPU training pipeline for KrunkRust neural bot policies (.krbot / .krdemo).

Binary contract with engine/kr-server/src/bot_nn.rs:
  Model:  OBS_DIM(48) -> Linear(128) -> ReLU -> Linear(64) -> ReLU -> Linear(14)
          Final layer outputs raw linear logits (Rust applies tanh/sigmoid).

  .krbot (KRBOT1):
    - 8-byte magic:  b"KRBOT1\\x00\\x00"
    - 16-byte hdr:   4 x little-endian u32 [obs_dim, h1, h2, act_dim]
    - contiguous little-endian f32 tensors in order:
        w1 [128, 48] row-major, b1 [128],
        w2 [64, 128] row-major, b2 [64],
        w3 [14,  64] row-major, b3 [14]
    - total size: 24 + (128*48 + 128 + 64*128 + 64 + 14*64 + 14) * 4 = 61,776 bytes

  .krdemo (KRDEMO1):
    - 8-byte magic:  b"KRDEMO1\\x00"
    - packed records of obs: float32[48] + act: float32[14] = 248 bytes/frame

References:
  - Pearce & Zhu (2022), "Counter-Strike Deathmatch with Large-Scale
    Behavioural Cloning", IEEE CoG / arXiv:2104.04258.
  - Huang et al. (2022), "CleanRL: High-quality Single-file Implementations
    of Deep Reinforcement Learning Algorithms", JMLR 23(274):1-18.
  - Quake III Arena PM_Accelerate air-strafing projection & Krunker v10
    slidehop momentum preservation (gravity=150.0, jump_vel=72.0, boost=1.2x).
"""

from __future__ import annotations

import argparse
import glob
import hashlib
import math
import os
import struct
import sys
import time
from pathlib import Path
from typing import Dict, List, Optional, Tuple

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

OBS_DIM = 48
HIDDEN1 = 128
HIDDEN2 = 64
ACT_DIM = 14
DEFAULT_NUM_CONTINUOUS = 6

KRBOT_MAGIC = b"KRBOT1\x00\x00"
KRDEMO_MAGIC = b"KRDEMO1\x00"
KRDEMO_FRAME_FLOATS = OBS_DIM + ACT_DIM  # 62
KRDEMO_FRAME_BYTES = KRDEMO_FRAME_FLOATS * 4  # 248

EXPECTED_KRBOT_FLOATS = (
    HIDDEN1 * OBS_DIM
    + HIDDEN1
    + HIDDEN2 * HIDDEN1
    + HIDDEN2
    + ACT_DIM * HIDDEN2
    + ACT_DIM
)  # 15,438
EXPECTED_KRBOT_BYTES = 24 + EXPECTED_KRBOT_FLOATS * 4  # 61,776

# Krunker v10 physics constants
KRUNKER_GRAVITY = 150.0
KRUNKER_JUMP_VEL = 72.0
KRUNKER_SLIDEHOP_BOOST = 1.2
KRUNKER_BASE_SPEED = 55.0
KRUNKER_MAX_SPEED = 145.0
KRUNKER_GROUND_ACCEL = 10.0
KRUNKER_AIR_ACCEL = 3.2
KRUNKER_GROUND_FRICTION = 7.5
KRUNKER_SLIDE_FRICTION = 1.1
KRUNKER_ARENA_HALF = 120.0
KRUNKER_TICK_DT = 1.0 / 60.0


def select_device(requested: str) -> torch.device:
    if requested == "auto":
        return torch.device("cuda" if torch.cuda.is_available() else "cpu")
    return torch.device(requested)


class KrunkPolicyNet(nn.Module):
    """48 -> 128 -> 64 -> 14 MLP with ReLU hidden layers and linear output."""

    def __init__(
        self,
        obs_dim: int = OBS_DIM,
        h1: int = HIDDEN1,
        h2: int = HIDDEN2,
        act_dim: int = ACT_DIM,
    ) -> None:
        super().__init__()
        self.obs_dim = obs_dim
        self.h1 = h1
        self.h2 = h2
        self.act_dim = act_dim
        self.fc1 = nn.Linear(obs_dim, h1)
        self.fc2 = nn.Linear(h1, h2)
        self.fc3 = nn.Linear(h2, act_dim)
        self._init_weights()

    def _init_weights(self) -> None:
        for layer, gain in (
            (self.fc1, math.sqrt(2.0)),
            (self.fc2, math.sqrt(2.0)),
            (self.fc3, 0.01),
        ):
            nn.init.orthogonal_(layer.weight, gain=gain)
            nn.init.zeros_(layer.bias)

    def forward(self, obs: torch.Tensor) -> torch.Tensor:
        x = F.relu(self.fc1(obs))
        x = F.relu(self.fc2(x))
        return self.fc3(x)


class ActorCritic(nn.Module):
    """CleanRL-style Actor-Critic sharing the exportable KrunkPolicyNet."""

    def __init__(self) -> None:
        super().__init__()
        self.actor_mean = KrunkPolicyNet(OBS_DIM, HIDDEN1, HIDDEN2, ACT_DIM)
        self.actor_logstd = nn.Parameter(torch.full((1, ACT_DIM), -0.5))
        self.critic = nn.Sequential(
            nn.Linear(OBS_DIM, HIDDEN1),
            nn.ReLU(),
            nn.Linear(HIDDEN1, HIDDEN2),
            nn.ReLU(),
            nn.Linear(HIDDEN2, 1),
        )
        for m in self.critic:
            if isinstance(m, nn.Linear):
                nn.init.orthogonal_(m.weight, gain=math.sqrt(2.0))
                nn.init.zeros_(m.bias)
        nn.init.orthogonal_(self.critic[-1].weight, gain=1.0)

    def get_value(self, obs: torch.Tensor) -> torch.Tensor:
        return self.critic(obs).squeeze(-1)

    def get_action_and_value(
        self, obs: torch.Tensor, action: Optional[torch.Tensor] = None
    ) -> Tuple[torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor]:
        mean = self.actor_mean(obs)
        logstd = torch.clamp(self.actor_logstd, -3.0, 1.0).expand_as(mean)
        std = torch.exp(logstd)
        dist = torch.distributions.Normal(mean, std)
        if action is None:
            action = dist.sample()
        log_prob = dist.log_prob(action).sum(dim=-1)
        entropy = dist.entropy().sum(dim=-1)
        value = self.critic(obs).squeeze(-1)
        return action, log_prob, entropy, value


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def export_krbot(policy: KrunkPolicyNet, out_path: Path) -> Dict[str, object]:
    """Serialize policy weights to exact KRBOT1 little-endian binary format."""
    out_path.parent.mkdir(parents=True, exist_ok=True)
    w1 = policy.fc1.weight.detach().to("cpu", dtype=torch.float32).contiguous().numpy()
    b1 = policy.fc1.bias.detach().to("cpu", dtype=torch.float32).contiguous().numpy()
    w2 = policy.fc2.weight.detach().to("cpu", dtype=torch.float32).contiguous().numpy()
    b2 = policy.fc2.bias.detach().to("cpu", dtype=torch.float32).contiguous().numpy()
    w3 = policy.fc3.weight.detach().to("cpu", dtype=torch.float32).contiguous().numpy()
    b3 = policy.fc3.bias.detach().to("cpu", dtype=torch.float32).contiguous().numpy()

    expected_shapes = [
        (w1, (HIDDEN1, OBS_DIM), "w1"),
        (b1, (HIDDEN1,), "b1"),
        (w2, (HIDDEN2, HIDDEN1), "w2"),
        (b2, (HIDDEN2,), "b2"),
        (w3, (ACT_DIM, HIDDEN2), "w3"),
        (b3, (ACT_DIM,), "b3"),
    ]
    for arr, shape, name in expected_shapes:
        if arr.shape != shape:
            raise ValueError(f"{name} shape mismatch: got {arr.shape}, expected {shape}")
        if not np.all(np.isfinite(arr)):
            raise ValueError(f"{name} contains non-finite values")

    header = KRBOT_MAGIC + struct.pack("<4I", OBS_DIM, HIDDEN1, HIDDEN2, ACT_DIM)
    with out_path.open("wb") as f:
        f.write(header)
        for arr, _, _ in expected_shapes:
            f.write(arr.astype("<f4", copy=False).tobytes(order="C"))

    size = out_path.stat().st_size
    if size != EXPECTED_KRBOT_BYTES:
        raise RuntimeError(
            f"exported size mismatch: got {size}, expected {EXPECTED_KRBOT_BYTES}"
        )
    digest = sha256_file(out_path)
    return {"path": str(out_path), "bytes": size, "sha256": digest}


def load_krbot(path: Path) -> Tuple[Dict[str, np.ndarray], Tuple[int, int, int, int]]:
    """Read and validate a KRBOT1 binary weight file."""
    data = path.read_bytes()
    if len(data) < 24:
        raise ValueError(f"{path}: file too small ({len(data)} bytes)")
    magic = data[:8]
    if magic != KRBOT_MAGIC:
        raise ValueError(f"{path}: bad magic {magic!r}, expected {KRBOT_MAGIC!r}")
    obs_dim, h1, h2, act_dim = struct.unpack("<4I", data[8:24])
    if (obs_dim, h1, h2, act_dim) != (OBS_DIM, HIDDEN1, HIDDEN2, ACT_DIM):
        raise ValueError(
            f"{path}: header dims {(obs_dim, h1, h2, act_dim)} do not match "
            f"{(OBS_DIM, HIDDEN1, HIDDEN2, ACT_DIM)}"
        )
    if len(data) != EXPECTED_KRBOT_BYTES:
        raise ValueError(
            f"{path}: byte size {len(data)} != expected {EXPECTED_KRBOT_BYTES}"
        )
    raw = np.frombuffer(data, dtype="<f4", offset=24)
    offset = 0
    tensors: Dict[str, np.ndarray] = {}
    for name, shape in (
        ("w1", (h1, obs_dim)),
        ("b1", (h1,)),
        ("w2", (h2, h1)),
        ("b2", (h2,)),
        ("w3", (act_dim, h2)),
        ("b3", (act_dim,)),
    ):
        count = math.prod(shape)
        arr = raw[offset : offset + count].reshape(shape).copy()
        offset += count
        if not np.all(np.isfinite(arr)):
            raise ValueError(f"{path}: non-finite values detected in {name}")
        tensors[name] = arr
    return tensors, (obs_dim, h1, h2, act_dim)


def load_krbot_into_policy(path: Path, policy: KrunkPolicyNet) -> None:
    tensors, _ = load_krbot(path)
    with torch.no_grad():
        policy.fc1.weight.copy_(torch.from_numpy(tensors["w1"]))
        policy.fc1.bias.copy_(torch.from_numpy(tensors["b1"]))
        policy.fc2.weight.copy_(torch.from_numpy(tensors["w2"]))
        policy.fc2.bias.copy_(torch.from_numpy(tensors["b2"]))
        policy.fc3.weight.copy_(torch.from_numpy(tensors["w3"]))
        policy.fc3.bias.copy_(torch.from_numpy(tensors["b3"]))


def verify_krbot_file(path: Path, bench_iters: int = 10000) -> None:
    tensors, dims = load_krbot(path)
    size = path.stat().st_size
    digest = sha256_file(path)
    print(f"KRBOT1 OK: {path}")
    print(f"  dims:   {dims[0]} -> {dims[1]} -> {dims[2]} -> {dims[3]}")
    print(f"  size:   {size} bytes (expected {EXPECTED_KRBOT_BYTES})")
    print(f"  sha256: {digest}")
    for name, arr in tensors.items():
        print(
            f"  {name:>2}: shape={str(arr.shape):<10} "
            f"min={arr.min():+.5f} max={arr.max():+.5f} std={arr.std():.5f}"
        )

    # Pure NumPy CPU forward pass benchmark (single-bot inference latency).
    w1, b1 = tensors["w1"], tensors["b1"]
    w2, b2 = tensors["w2"], tensors["b2"]
    w3, b3 = tensors["w3"], tensors["b3"]
    rng = np.random.default_rng(0)
    obs = rng.standard_normal(OBS_DIM, dtype=np.float32)

    def forward_np(x: np.ndarray) -> np.ndarray:
        h1 = w1 @ x + b1
        h1 = h1 * (1.0 / (1.0 + np.exp(-np.clip(h1, -60.0, 60.0))))
        h2 = w2 @ h1 + b2
        h2 = h2 * (1.0 / (1.0 + np.exp(-np.clip(h2, -60.0, 60.0))))
        return w3 @ h2 + b3

    for _ in range(200):
        _ = forward_np(obs)

    times_us = np.empty(bench_iters, dtype=np.float64)
    for i in range(bench_iters):
        t0 = time.perf_counter_ns()
        _ = forward_np(obs)
        times_us[i] = (time.perf_counter_ns() - t0) * 1e-3

    print(
        f"  cpu bench ({bench_iters} iters, numpy f32): "
        f"mean={times_us.mean():.2f}us p50={np.percentile(times_us, 50):.2f}us "
        f"p95={np.percentile(times_us, 95):.2f}us p99={np.percentile(times_us, 99):.2f}us"
    )


def load_krdemo_files(pattern_or_dir: str) -> Tuple[np.ndarray, np.ndarray]:
    """Load packed .krdemo files from a directory or glob pattern."""
    p = Path(pattern_or_dir)
    if p.is_dir():
        files = sorted(p.glob("*.krdemo"))
    else:
        files = [Path(x) for x in sorted(glob.glob(pattern_or_dir))]
    if not files:
        raise FileNotFoundError(f"No .krdemo files matched: {pattern_or_dir}")

    obs_chunks: List[np.ndarray] = []
    act_chunks: List[np.ndarray] = []
    for fp in files:
        raw = fp.read_bytes()
        if len(raw) < 8 or raw[:8] != KRDEMO_MAGIC:
            raise ValueError(f"{fp}: invalid KRDEMO1 magic")
        payload_bytes = len(raw) - 8
        if payload_bytes % KRDEMO_FRAME_BYTES != 0:
            raise ValueError(
                f"{fp}: payload {payload_bytes} not divisible by {KRDEMO_FRAME_BYTES}"
            )
        num_frames = payload_bytes // KRDEMO_FRAME_BYTES
        if num_frames == 0:
            continue
        arr = np.frombuffer(raw, dtype="<f4", offset=8).reshape(
            num_frames, KRDEMO_FRAME_FLOATS
        )
        valid = np.all(np.isfinite(arr), axis=1)
        arr = arr[valid]
        obs_chunks.append(arr[:, :OBS_DIM].copy())
        act_chunks.append(arr[:, OBS_DIM:].copy())

    if not obs_chunks:
        raise ValueError(f"No valid frames found in: {pattern_or_dir}")
    obs = np.concatenate(obs_chunks, axis=0)
    act = np.concatenate(act_chunks, axis=0)
    return obs, act


def save_krdemo(path: Path, obs: np.ndarray, act: np.ndarray) -> int:
    path.parent.mkdir(parents=True, exist_ok=True)
    if obs.shape[0] != act.shape[0] or obs.shape[1] != OBS_DIM or act.shape[1] != ACT_DIM:
        raise ValueError(f"Bad shapes for krdemo: obs={obs.shape}, act={act.shape}")
    packed = np.concatenate(
        [obs.astype("<f4", copy=False), act.astype("<f4", copy=False)], axis=1
    )
    with path.open("wb") as f:
        f.write(KRDEMO_MAGIC)
        f.write(packed.tobytes(order="C"))
    return int(obs.shape[0])


class KrunkArenaVecEnv:
    """Fast batched PyTorch arena simulator with Krunker v10 movement physics.

    Observation layout (48 floats):
      [0..3]   self velocity (vx, vy, vz) / MAX_SPEED
      [3..5]   self facing (sin(yaw), cos(yaw))
      [5]      self pitch / (pi/2)
      [6]      horizontal speed / MAX_SPEED
      [7]      on_ground (0/1)
      [8]      is_crouching / sliding (0/1)
      [9]      health / 100
      [10]     ammo_frac
      [11]     reload_frac
      [12..15] enemy relative pos (dx, dy, dz) / ARENA_HALF
      [15]     enemy distance / (2 * ARENA_HALF)
      [16..18] enemy relative bearing (sin, cos)
      [18]     enemy pitch delta / (pi/2)
      [19]     enemy LOS flag (0/1)
      [20..23] enemy velocity / MAX_SPEED
      [23]     enemy alive flag (0/1)
      [24..36] 12 arena clearance / lidar rays (normalized 0..1)
      [36..42] objective/strafe phase, last_damage, air_time, slide_cd, dt cues
      [42..48] reserved zeros

    Action layout (14 raw logits):
      continuous (tanh): [0] fwd, [1] strafe, [2] yaw_d, [3] pitch_d,
                         [4] aim_yaw_rate, [5] aim_pitch_rate
      binary (sigmoid):  [6] jump, [7] crouch/slide, [8] shoot, [9] ads,
                         [10] reload, [11] swap, [12] melee, [13] sprint
    """

    def __init__(
        self,
        num_envs: int,
        device: torch.device,
        max_steps: int = 900,
        seed: int = 42,
    ) -> None:
        self.num_envs = num_envs
        self.device = device
        self.max_steps = max_steps
        self.gen = torch.Generator(device=device)
        self.gen.manual_seed(seed)

        # Lidar ray angles (12 rays spaced evenly around 360 deg).
        self.ray_angles = torch.linspace(
            0.0, 2.0 * math.pi * (11.0 / 12.0), 12, device=device
        )

        # Allocate state tensors.
        self.pos = torch.zeros(num_envs, 3, device=device)
        self.vel = torch.zeros(num_envs, 3, device=device)
        self.yaw = torch.zeros(num_envs, device=device)
        self.pitch = torch.zeros(num_envs, device=device)
        self.on_ground = torch.ones(num_envs, dtype=torch.bool, device=device)
        self.was_on_ground = torch.ones(num_envs, dtype=torch.bool, device=device)
        self.crouching = torch.zeros(num_envs, dtype=torch.bool, device=device)
        self.health = torch.full((num_envs,), 100.0, device=device)
        self.ammo = torch.full((num_envs,), 30.0, device=device)
        self.reload_timer = torch.zeros(num_envs, device=device)
        self.shoot_cd = torch.zeros(num_envs, device=device)
        self.air_time = torch.zeros(num_envs, device=device)
        self.slide_cd = torch.zeros(num_envs, device=device)
        self.last_damage = torch.zeros(num_envs, device=device)
        self.step_count = torch.zeros(num_envs, dtype=torch.long, device=device)

        self.enemy_pos = torch.zeros(num_envs, 3, device=device)
        self.enemy_vel = torch.zeros(num_envs, 3, device=device)
        self.enemy_hp = torch.full((num_envs,), 100.0, device=device)
        self.enemy_phase = torch.zeros(num_envs, device=device)

        self.reset_all()

    def _rand_uniform(self, shape: Tuple[int, ...], lo: float, hi: float) -> torch.Tensor:
        return lo + (hi - lo) * torch.rand(shape, device=self.device, generator=self.gen)

    def reset_mask(self, mask: torch.Tensor) -> None:
        n = int(mask.sum().item())
        if n == 0:
            return
        self.pos[mask, 0] = self._rand_uniform((n,), -65.0, 65.0)
        self.pos[mask, 1] = 0.0
        self.pos[mask, 2] = self._rand_uniform((n,), -65.0, 65.0)
        self.vel[mask] = 0.0
        self.yaw[mask] = self._rand_uniform((n,), -math.pi, math.pi)
        self.pitch[mask] = 0.0
        self.on_ground[mask] = True
        self.was_on_ground[mask] = True
        self.crouching[mask] = False
        self.health[mask] = 100.0
        self.ammo[mask] = 30.0
        self.reload_timer[mask] = 0.0
        self.shoot_cd[mask] = 0.0
        self.air_time[mask] = 0.0
        self.slide_cd[mask] = 0.0
        self.last_damage[mask] = 0.0
        self.step_count[mask] = 0

        self.enemy_pos[mask, 0] = self._rand_uniform((n,), -85.0, 85.0)
        self.enemy_pos[mask, 1] = 0.0
        self.enemy_pos[mask, 2] = self._rand_uniform((n,), -85.0, 85.0)
        self.enemy_vel[mask] = 0.0
        self.enemy_hp[mask] = 100.0
        self.enemy_phase[mask] = self._rand_uniform((n,), 0.0, 2.0 * math.pi)

    def reset_all(self) -> torch.Tensor:
        self.reset_mask(torch.ones(self.num_envs, dtype=torch.bool, device=self.device))
        return self.get_obs()

    def _compute_lidar(self) -> torch.Tensor:
        # Analytic distance to axis-aligned arena walls [-H, H]^2 for 12 rays.
        ang = self.yaw.unsqueeze(1) + self.ray_angles.unsqueeze(0)
        dx = torch.sin(ang)
        dz = torch.cos(ang)
        px = self.pos[:, 0:1]
        pz = self.pos[:, 2:3]
        eps = 1e-5
        tx_pos = (KRUNKER_ARENA_HALF - px) / torch.where(
            dx > eps, dx, torch.full_like(dx, eps)
        )
        tx_neg = (-KRUNKER_ARENA_HALF - px) / torch.where(
            dx < -eps, dx, torch.full_like(dx, -eps)
        )
        tz_pos = (KRUNKER_ARENA_HALF - pz) / torch.where(
            dz > eps, dz, torch.full_like(dz, eps)
        )
        tz_neg = (-KRUNKER_ARENA_HALF - pz) / torch.where(
            dz < -eps, dz, torch.full_like(dz, -eps)
        )
        big = torch.full_like(dx, 2.0 * KRUNKER_ARENA_HALF)
        tx = torch.where(dx > eps, tx_pos, torch.where(dx < -eps, tx_neg, big))
        tz = torch.where(dz > eps, tz_pos, torch.where(dz < -eps, tz_neg, big))
        dist = torch.clamp(torch.minimum(tx, tz), 0.0, 2.0 * KRUNKER_ARENA_HALF)
        return dist / (2.0 * KRUNKER_ARENA_HALF)

    def get_obs(self) -> torch.Tensor:
        obs = torch.zeros(self.num_envs, OBS_DIM, device=self.device)
        obs[:, 0:3] = torch.clamp(self.vel / KRUNKER_MAX_SPEED, -2.0, 2.0)
        obs[:, 3] = torch.sin(self.yaw)
        obs[:, 4] = torch.cos(self.yaw)
        obs[:, 5] = torch.clamp(self.pitch / (0.5 * math.pi), -1.0, 1.0)
        horiz_speed = torch.hypot(self.vel[:, 0], self.vel[:, 2])
        obs[:, 6] = torch.clamp(horiz_speed / KRUNKER_MAX_SPEED, 0.0, 2.0)
        obs[:, 7] = self.on_ground.float()
        obs[:, 8] = self.crouching.float()
        obs[:, 9] = self.health / 100.0
        obs[:, 10] = self.ammo / 30.0
        obs[:, 11] = torch.clamp(self.reload_timer / 1.5, 0.0, 1.0)

        rel = self.enemy_pos - self.pos
        dist = torch.linalg.norm(rel, dim=1) + 1e-6
        obs[:, 12:15] = torch.clamp(rel / KRUNKER_ARENA_HALF, -2.0, 2.0)
        obs[:, 15] = torch.clamp(dist / (2.0 * KRUNKER_ARENA_HALF), 0.0, 2.0)

        target_yaw = torch.atan2(rel[:, 0], rel[:, 2])
        yaw_diff = torch.atan2(
            torch.sin(target_yaw - self.yaw), torch.cos(target_yaw - self.yaw)
        )
        obs[:, 16] = torch.sin(yaw_diff)
        obs[:, 17] = torch.cos(yaw_diff)
        horiz_dist = torch.hypot(rel[:, 0], rel[:, 2]) + 1e-6
        target_pitch = torch.atan2(rel[:, 1], horiz_dist)
        obs[:, 18] = torch.clamp((target_pitch - self.pitch) / (0.5 * math.pi), -1.0, 1.0)
        obs[:, 19] = (dist < 190.0).float()
        obs[:, 20:23] = torch.clamp(self.enemy_vel / KRUNKER_MAX_SPEED, -2.0, 2.0)
        obs[:, 23] = (self.enemy_hp > 0.0).float()
        obs[:, 24:36] = self._compute_lidar()

        obs[:, 36] = torch.sin(self.step_count.float() * 0.05)
        obs[:, 37] = torch.cos(self.step_count.float() * 0.05)
        obs[:, 38] = torch.clamp(self.last_damage / 50.0, 0.0, 1.0)
        obs[:, 39] = torch.clamp(self.air_time, 0.0, 2.0)
        obs[:, 40] = torch.clamp(self.slide_cd, 0.0, 1.0)
        obs[:, 41] = (self.ammo <= 0.0).float()
        return obs

    def step(
        self, raw_actions: torch.Tensor
    ) -> Tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
        dt = KRUNKER_TICK_DT
        move_fwd = torch.tanh(raw_actions[:, 0])
        move_strafe = torch.tanh(raw_actions[:, 1])
        yaw_delta = torch.tanh(raw_actions[:, 2]) * 0.18
        pitch_delta = torch.tanh(raw_actions[:, 3]) * 0.12
        jump = torch.sigmoid(raw_actions[:, 6]) > 0.5
        crouch = torch.sigmoid(raw_actions[:, 7]) > 0.5
        shoot = torch.sigmoid(raw_actions[:, 8]) > 0.5
        reload_cmd = torch.sigmoid(raw_actions[:, 10]) > 0.5

        self.yaw = torch.atan2(
            torch.sin(self.yaw + yaw_delta), torch.cos(self.yaw + yaw_delta)
        )
        self.pitch = torch.clamp(self.pitch + pitch_delta, -1.2, 1.2)
        self.crouching = crouch

        # Wish direction in XZ plane.
        sin_y = torch.sin(self.yaw)
        cos_y = torch.cos(self.yaw)
        wish_x = move_fwd * sin_y + move_strafe * cos_y
        wish_z = move_fwd * cos_y - move_strafe * sin_y
        wish_mag = torch.hypot(wish_x, wish_z)
        inv_mag = torch.where(wish_mag > 1e-5, 1.0 / wish_mag, torch.zeros_like(wish_mag))
        wish_x = wish_x * inv_mag
        wish_z = wish_z * inv_mag
        wish_speed = torch.clamp(wish_mag, 0.0, 1.0) * KRUNKER_BASE_SPEED

        # Ground friction vs low-friction slide.
        horiz_speed = torch.hypot(self.vel[:, 0], self.vel[:, 2])
        fric = torch.where(crouch, KRUNKER_SLIDE_FRICTION, KRUNKER_GROUND_FRICTION)
        drop = torch.where(self.on_ground, horiz_speed * fric * dt, torch.zeros_like(horiz_speed))
        new_speed = torch.clamp(horiz_speed - drop, min=0.0)
        scale = torch.where(
            horiz_speed > 1e-4, new_speed / horiz_speed, torch.zeros_like(horiz_speed)
        )
        self.vel[:, 0] *= scale
        self.vel[:, 2] *= scale

        # PM_Accelerate-style projection acceleration (works on ground and air).
        current_proj = self.vel[:, 0] * wish_x + self.vel[:, 2] * wish_z
        add_speed = torch.clamp(wish_speed - current_proj, min=0.0)
        accel_coeff = torch.where(self.on_ground, KRUNKER_GROUND_ACCEL, KRUNKER_AIR_ACCEL)
        accel_speed = torch.minimum(accel_coeff * wish_speed * dt, add_speed)
        self.vel[:, 0] += accel_speed * wish_x
        self.vel[:, 2] += accel_speed * wish_z

        # Slidehop boost when landing or jumping while crouching.
        just_landed = self.on_ground & (~self.was_on_ground)
        slidehop_trigger = (just_landed & crouch) | (self.on_ground & jump & crouch & (self.slide_cd <= 0.0))
        self.vel[:, 0] = torch.where(
            slidehop_trigger, self.vel[:, 0] * KRUNKER_SLIDEHOP_BOOST, self.vel[:, 0]
        )
        self.vel[:, 2] = torch.where(
            slidehop_trigger, self.vel[:, 2] * KRUNKER_SLIDEHOP_BOOST, self.vel[:, 2]
        )
        self.slide_cd = torch.where(
            slidehop_trigger, torch.full_like(self.slide_cd, 0.25), torch.clamp(self.slide_cd - dt, min=0.0)
        )

        # Clamp horizontal speed to KRUNKER_MAX_SPEED.
        hs = torch.hypot(self.vel[:, 0], self.vel[:, 2])
        clamp_scale = torch.where(hs > KRUNKER_MAX_SPEED, KRUNKER_MAX_SPEED / hs, torch.ones_like(hs))
        self.vel[:, 0] *= clamp_scale
        self.vel[:, 2] *= clamp_scale

        # Jump + gravity.
        do_jump = self.on_ground & jump
        self.vel[:, 1] = torch.where(do_jump, torch.full_like(self.vel[:, 1], KRUNKER_JUMP_VEL), self.vel[:, 1])
        self.on_ground = torch.where(do_jump, torch.zeros_like(self.on_ground), self.on_ground)
        self.vel[:, 1] -= KRUNKER_GRAVITY * dt

        self.was_on_ground = self.on_ground.clone()
        self.pos += self.vel * dt
        landed = self.pos[:, 1] <= 0.0
        self.pos[:, 1] = torch.clamp(self.pos[:, 1], min=0.0)
        self.vel[:, 1] = torch.where(landed & (self.vel[:, 1] < 0.0), torch.zeros_like(self.vel[:, 1]), self.vel[:, 1])
        self.on_ground = landed
        self.air_time = torch.where(self.on_ground, torch.zeros_like(self.air_time), self.air_time + dt)

        # Arena wall collision.
        hit_wall = (self.pos[:, 0].abs() >= KRUNKER_ARENA_HALF - 2.0) | (
            self.pos[:, 2].abs() >= KRUNKER_ARENA_HALF - 2.0
        )
        self.pos[:, 0] = torch.clamp(self.pos[:, 0], -KRUNKER_ARENA_HALF + 2.0, KRUNKER_ARENA_HALF - 2.0)
        self.pos[:, 2] = torch.clamp(self.pos[:, 2], -KRUNKER_ARENA_HALF + 2.0, KRUNKER_ARENA_HALF - 2.0)

        # Update strafing enemy target.
        self.enemy_phase += dt * 1.4
        self.enemy_vel[:, 0] = torch.sin(self.enemy_phase) * 38.0
        self.enemy_vel[:, 2] = torch.cos(self.enemy_phase * 0.7) * 38.0
        self.enemy_pos += self.enemy_vel * dt
        self.enemy_pos[:, 0] = torch.clamp(self.enemy_pos[:, 0], -95.0, 95.0)
        self.enemy_pos[:, 2] = torch.clamp(self.enemy_pos[:, 2], -95.0, 95.0)

        # Reload and firing.
        self.shoot_cd = torch.clamp(self.shoot_cd - dt, min=0.0)
        start_reload = reload_cmd & (self.reload_timer <= 0.0) & (self.ammo < 30.0)
        self.reload_timer = torch.where(start_reload, torch.full_like(self.reload_timer, 1.2), self.reload_timer)
        was_reloading = self.reload_timer > 0.0
        self.reload_timer = torch.clamp(self.reload_timer - dt, min=0.0)
        finished_reload = was_reloading & (self.reload_timer <= 0.0)
        self.ammo = torch.where(finished_reload, torch.full_like(self.ammo, 30.0), self.ammo)

        rel = self.enemy_pos - self.pos
        dist = torch.linalg.norm(rel, dim=1) + 1e-6
        target_yaw = torch.atan2(rel[:, 0], rel[:, 2])
        yaw_err = torch.atan2(
            torch.sin(target_yaw - self.yaw), torch.cos(target_yaw - self.yaw)
        ).abs()
        aim_align = torch.cos(yaw_err)

        can_fire = shoot & (self.shoot_cd <= 0.0) & (self.reload_timer <= 0.0) & (self.ammo > 0.0)
        self.ammo = torch.where(can_fire, self.ammo - 1.0, self.ammo)
        self.shoot_cd = torch.where(can_fire, torch.full_like(self.shoot_cd, 0.1), self.shoot_cd)
        hit = can_fire & (yaw_err < 0.14) & (dist < 180.0)
        self.enemy_hp = torch.where(hit, self.enemy_hp - 34.0, self.enemy_hp)
        killed = hit & (self.enemy_hp <= 0.0)

        # Respawn enemy on kill.
        if killed.any():
            nk = int(killed.sum().item())
            self.enemy_pos[killed, 0] = self._rand_uniform((nk,), -85.0, 85.0)
            self.enemy_pos[killed, 2] = self._rand_uniform((nk,), -85.0, 85.0)
            self.enemy_hp[killed] = 100.0

        # Enemy shoots back if bot stands slow and close.
        speed_norm = torch.hypot(self.vel[:, 0], self.vel[:, 2]) / KRUNKER_MAX_SPEED
        dmg_prob = torch.clamp(0.015 * (1.0 - 0.65 * speed_norm), 0.002, 0.02)
        took_dmg = (torch.rand(self.num_envs, device=self.device, generator=self.gen) < dmg_prob) & (dist < 140.0)
        dmg = torch.where(took_dmg, torch.full_like(self.health, 12.0), torch.zeros_like(self.health))
        self.health -= dmg
        self.last_damage = dmg

        # Reward shaping: momentum/slidehop, aim tracking, hit/kill, survival.
        reward = (
            0.04 * speed_norm
            + 0.08 * slidehop_trigger.float()
            + 0.05 * aim_align
            + 0.50 * hit.float()
            + 2.50 * killed.float()
            - 0.25 * took_dmg.float()
            - 0.05 * hit_wall.float()
        )

        self.step_count += 1
        died = self.health <= 0.0
        reward = torch.where(died, reward - 2.0, reward)
        done = died | (self.step_count >= self.max_steps)
        if done.any():
            self.reset_mask(done)

        return self.get_obs(), reward, done


def teacher_actions_from_obs(obs: torch.Tensor, step: int) -> torch.Tensor:
    """Rule-based teacher policy for synthetic bootstrap (slidehop + LOS aim + strafe)."""
    n = obs.shape[0]
    dev = obs.device
    act = torch.zeros(n, ACT_DIM, device=dev)

    sin_err = obs[:, 16]
    cos_err = obs[:, 17]
    yaw_err = torch.atan2(sin_err, cos_err)
    pitch_err = obs[:, 18]
    dist_norm = obs[:, 15]
    on_ground = obs[:, 7] > 0.5
    ammo_frac = obs[:, 10]
    enemy_vis = obs[:, 19] > 0.5

    # Continuous controls (pre-tanh target logits in [-2, 2]).
    fwd = torch.where(dist_norm > 0.25, torch.full((n,), 0.85, device=dev), torch.full((n,), 0.35, device=dev))
    strafe_sign = math.sin(step * 0.09)
    strafe = torch.full((n,), 0.75 * (1.0 if strafe_sign >= 0.0 else -1.0), device=dev)
    yaw_cmd = torch.clamp(yaw_err / 0.18, -1.0, 1.0)
    pitch_cmd = torch.clamp(pitch_err / 0.18, -1.0, 1.0)

    act[:, 0] = torch.atanh(torch.clamp(fwd, -0.95, 0.95))
    act[:, 1] = torch.atanh(torch.clamp(strafe, -0.95, 0.95))
    act[:, 2] = torch.atanh(torch.clamp(yaw_cmd, -0.95, 0.95))
    act[:, 3] = torch.atanh(torch.clamp(pitch_cmd, -0.95, 0.95))
    act[:, 4] = act[:, 2]
    act[:, 5] = act[:, 3]

    # Binary controls (logits: +3.0 = press, -3.0 = release).
    jump = on_ground & ((step % 4) == 0)
    crouch = (~on_ground) | (on_ground & ((step % 4) == 0))
    shoot = enemy_vis & (yaw_err.abs() < 0.16) & (ammo_frac > 0.0)
    reload_btn = ammo_frac < 0.15

    act[:, 6] = torch.where(jump, 3.0, -3.0)
    act[:, 7] = torch.where(crouch, 3.0, -3.0)
    act[:, 8] = torch.where(shoot, 3.0, -3.0)
    act[:, 9] = torch.where(dist_norm > 0.45, 2.0, -2.0)
    act[:, 10] = torch.where(reload_btn, 3.0, -3.0)
    act[:, 11] = -3.0
    act[:, 12] = -3.0
    act[:, 13] = 2.0
    return act


def train_bc(
    obs_np: np.ndarray,
    act_np: np.ndarray,
    device: torch.device,
    epochs: int,
    batch_size: int,
    lr: float,
    num_continuous: int,
    out_path: Path,
    init_weights: Optional[Path] = None,
) -> Dict[str, object]:
    """Train KrunkPolicyNet with mixed MSE (continuous) + BCEWithLogits (binary)."""
    n = obs_np.shape[0]
    rng = np.random.default_rng(42)
    perm = rng.permutation(n)
    val_n = max(1, int(0.1 * n)) if n >= 20 else 0
    val_idx = perm[:val_n]
    trn_idx = perm[val_n:] if val_n > 0 else perm

    obs_t = torch.from_numpy(obs_np[trn_idx]).to(device, dtype=torch.float32)
    act_t = torch.from_numpy(act_np[trn_idx]).to(device, dtype=torch.float32)

    # Convert binary targets in [-1, 1] or {0, 1} cleanly to [0, 1].
    bin_raw = act_t[:, num_continuous:]
    if bin_raw.numel() > 0:
        if bin_raw.min() < 0.0 or bin_raw.max() > 1.0:
            act_bin_t = torch.sigmoid(bin_raw)
        else:
            act_bin_t = torch.clamp(bin_raw, 0.0, 1.0)
    else:
        act_bin_t = bin_raw
    act_cont_t = torch.clamp(act_t[:, :num_continuous], -1.0, 1.0)

    if val_n > 0:
        val_obs = torch.from_numpy(obs_np[val_idx]).to(device, dtype=torch.float32)
        val_act = torch.from_numpy(act_np[val_idx]).to(device, dtype=torch.float32)
        val_cont = torch.clamp(val_act[:, :num_continuous], -1.0, 1.0)
        val_bin_raw = val_act[:, num_continuous:]
        val_bin = (
            torch.sigmoid(val_bin_raw)
            if (val_bin_raw.numel() > 0 and (val_bin_raw.min() < 0.0 or val_bin_raw.max() > 1.0))
            else torch.clamp(val_bin_raw, 0.0, 1.0)
        )

    policy = KrunkPolicyNet().to(device)
    if init_weights is not None:
        load_krbot_into_policy(init_weights, policy)
        print(f"Loaded initial weights from {init_weights}")

    opt = torch.optim.AdamW(policy.parameters(), lr=lr, weight_decay=1e-4)
    sched = torch.optim.lr_scheduler.CosineAnnealingLR(opt, T_max=max(1, epochs))

    best_val = float("inf")
    best_state = None
    trn_n = obs_t.shape[0]
    t_start = time.time()

    for epoch in range(1, epochs + 1):
        policy.train()
        order = torch.randperm(trn_n, device=device)
        total_loss = 0.0
        steps = 0
        for start in range(0, trn_n, batch_size):
            idx = order[start : start + batch_size]
            logits = policy(obs_t[idx])
            loss_cont = F.mse_loss(
                torch.tanh(logits[:, :num_continuous]), act_cont_t[idx]
            ) if num_continuous > 0 else torch.tensor(0.0, device=device)
            loss_bin = F.binary_cross_entropy_with_logits(
                logits[:, num_continuous:], act_bin_t[idx]
            ) if num_continuous < ACT_DIM else torch.tensor(0.0, device=device)
            loss = loss_cont + 0.5 * loss_bin
            opt.zero_grad(set_to_none=True)
            loss.backward()
            torch.nn.utils.clip_grad_norm_(policy.parameters(), 1.0)
            opt.step()
            total_loss += float(loss.item())
            steps += 1
        sched.step()
        avg_loss = total_loss / max(1, steps)

        val_loss = avg_loss
        if val_n > 0:
            policy.eval()
            with torch.no_grad():
                v_logits = policy(val_obs)
                v_cont = F.mse_loss(
                    torch.tanh(v_logits[:, :num_continuous]), val_cont
                ) if num_continuous > 0 else torch.tensor(0.0, device=device)
                v_bin = F.binary_cross_entropy_with_logits(
                    v_logits[:, num_continuous:], val_bin
                ) if num_continuous < ACT_DIM else torch.tensor(0.0, device=device)
                val_loss = float((v_cont + 0.5 * v_bin).item())

        if val_loss < best_val:
            best_val = val_loss
            best_state = {k: v.detach().cpu().clone() for k, v in policy.state_dict().items()}

        if epoch == 1 or epoch == epochs or epoch % max(1, epochs // 10) == 0:
            print(
                f"[BC] epoch {epoch:3d}/{epochs} "
                f"train={avg_loss:.5f} val={val_loss:.5f} lr={sched.get_last_lr()[0]:.2e}"
            )

    if best_state is not None:
        policy.load_state_dict(best_state)
    elapsed = time.time() - t_start
    meta = export_krbot(policy, out_path)
    print(
        f"[BC] done in {elapsed:.2f}s (frames={n}, best_val={best_val:.5f}) -> "
        f"{meta['path']} ({meta['bytes']} bytes, sha256={meta['sha256'][:16]}...)"
    )
    return meta


def run_synthetic_mode(args: argparse.Namespace, device: torch.device) -> Dict[str, object]:
    env = KrunkArenaVecEnv(num_envs=args.num_envs, device=device, seed=args.seed)
    obs_list: List[torch.Tensor] = []
    act_list: List[torch.Tensor] = []

    obs = env.reset_all()
    total_steps = args.rollout_steps
    print(
        f"[synthetic] collecting {args.num_envs} x {total_steps} = "
        f"{args.num_envs * total_steps} frames on {device}"
    )
    for step in range(total_steps):
        raw_act = teacher_actions_from_obs(obs, step)
        # Convert raw teacher logits into normalized continuous + [0, 1] binary targets.
        target = torch.empty_like(raw_act)
        target[:, : args.num_continuous] = torch.tanh(raw_act[:, : args.num_continuous])
        target[:, args.num_continuous :] = (
            torch.sigmoid(raw_act[:, args.num_continuous :]) > 0.5
        ).float()
        obs_list.append(obs.cpu())
        act_list.append(target.cpu())
        obs, _, _ = env.step(raw_act)

    obs_np = torch.cat(obs_list, dim=0).numpy()
    act_np = torch.cat(act_list, dim=0).numpy()

    if args.save_demo:
        saved = save_krdemo(Path(args.save_demo), obs_np, act_np)
        print(f"[synthetic] saved {saved} frames to {args.save_demo}")

    return train_bc(
        obs_np=obs_np,
        act_np=act_np,
        device=device,
        epochs=args.epochs,
        batch_size=args.batch_size,
        lr=args.lr,
        num_continuous=args.num_continuous,
        out_path=Path(args.out),
        init_weights=Path(args.init_weights) if args.init_weights else None,
    )


def run_ppo_mode(args: argparse.Namespace, device: torch.device) -> Dict[str, object]:
    """CleanRL-style vectorized PPO + GAE self-play fine-tuning."""
    torch.manual_seed(args.seed)
    np.random.seed(args.seed)

    num_envs = args.num_envs
    num_steps = args.rollout_steps
    batch_size = num_envs * num_steps
    minibatch_size = max(64, batch_size // 4)
    num_updates = args.ppo_updates

    env = KrunkArenaVecEnv(num_envs=num_envs, device=device, seed=args.seed)
    agent = ActorCritic().to(device)
    if args.init_weights:
        load_krbot_into_policy(Path(args.init_weights), agent.actor_mean)
        print(f"[PPO] warm-started actor from {args.init_weights}")

    optimizer = torch.optim.Adam(agent.parameters(), lr=args.lr, eps=1e-5)

    obs_buf = torch.zeros((num_steps, num_envs, OBS_DIM), device=device)
    act_buf = torch.zeros((num_steps, num_envs, ACT_DIM), device=device)
    logp_buf = torch.zeros((num_steps, num_envs), device=device)
    rew_buf = torch.zeros((num_steps, num_envs), device=device)
    done_buf = torch.zeros((num_steps, num_envs), device=device)
    val_buf = torch.zeros((num_steps, num_envs), device=device)

    next_obs = env.reset_all()
    next_done = torch.zeros(num_envs, device=device)
    t_start = time.time()
    global_steps = 0

    for update in range(1, num_updates + 1):
        frac = 1.0 - (update - 1.0) / max(1, num_updates)
        optimizer.param_groups[0]["lr"] = frac * args.lr

        for step in range(num_steps):
            global_steps += num_envs
            obs_buf[step] = next_obs
            done_buf[step] = next_done
            with torch.no_grad():
                action, logprob, _, value = agent.get_action_and_value(next_obs)
                val_buf[step] = value
            act_buf[step] = action
            logp_buf[step] = logprob
            next_obs, reward, done = env.step(action)
            rew_buf[step] = reward
            next_done = done.float()

        # GAE advantage computation.
        with torch.no_grad():
            next_value = agent.get_value(next_obs)
            advantages = torch.zeros_like(rew_buf)
            lastgaelam = 0.0
            for t in reversed(range(num_steps)):
                if t == num_steps - 1:
                    nextnonterminal = 1.0 - next_done
                    nextvalues = next_value
                else:
                    nextnonterminal = 1.0 - done_buf[t + 1]
                    nextvalues = val_buf[t + 1]
                delta = rew_buf[t] + args.gamma * nextvalues * nextnonterminal - val_buf[t]
                lastgaelam = (
                    delta + args.gamma * args.gae_lambda * nextnonterminal * lastgaelam
                )
                advantages[t] = lastgaelam
            returns = advantages + val_buf

        b_obs = obs_buf.reshape((-1, OBS_DIM))
        b_act = act_buf.reshape((-1, ACT_DIM))
        b_logp = logp_buf.reshape(-1)
        b_adv = advantages.reshape(-1)
        b_ret = returns.reshape(-1)
        b_val = val_buf.reshape(-1)

        b_inds = np.arange(batch_size)
        for _ in range(args.ppo_epochs):
            np.random.shuffle(b_inds)
            for start in range(0, batch_size, minibatch_size):
                mb_inds = b_inds[start : start + minibatch_size]
                _, newlogprob, entropy, newvalue = agent.get_action_and_value(
                    b_obs[mb_inds], b_act[mb_inds]
                )
                logratio = newlogprob - b_logp[mb_inds]
                ratio = logratio.exp()

                mb_adv = b_adv[mb_inds]
                mb_adv = (mb_adv - mb_adv.mean()) / (mb_adv.std() + 1e-8)

                pg_loss1 = -mb_adv * ratio
                pg_loss2 = -mb_adv * torch.clamp(
                    ratio, 1.0 - args.clip_coef, 1.0 + args.clip_coef
                )
                pg_loss = torch.max(pg_loss1, pg_loss2).mean()

                v_loss_unclipped = (newvalue - b_ret[mb_inds]) ** 2
                v_clipped = b_val[mb_inds] + torch.clamp(
                    newvalue - b_val[mb_inds], -args.clip_coef, args.clip_coef
                )
                v_loss_clipped = (v_clipped - b_ret[mb_inds]) ** 2
                v_loss = 0.5 * torch.max(v_loss_unclipped, v_loss_clipped).mean()

                ent_loss = entropy.mean()
                loss = pg_loss - args.ent_coef * ent_loss + args.vf_coef * v_loss

                optimizer.zero_grad(set_to_none=True)
                loss.backward()
                nn.utils.clip_grad_norm_(agent.parameters(), args.max_grad_norm)
                optimizer.step()

        if update == 1 or update == num_updates or update % max(1, num_updates // 10) == 0:
            elapsed = time.time() - t_start
            sps = global_steps / max(elapsed, 1e-6)
            mean_rew = float(rew_buf.mean().item())
            print(
                f"[PPO] upd {update:3d}/{num_updates} steps={global_steps} "
                f"sps={sps:,.0f} mean_rew={mean_rew:+.4f} "
                f"pg={pg_loss.item():+.4f} vf={v_loss.item():.4f} ent={ent_loss.item():.3f}"
            )

    meta = export_krbot(agent.actor_mean, Path(args.out))
    print(
        f"[PPO] exported -> {meta['path']} "
        f"({meta['bytes']} bytes, sha256={meta['sha256'][:16]}...)"
    )
    return meta


def parse_args(argv: Optional[List[str]] = None) -> argparse.Namespace:
    p = argparse.ArgumentParser(
        description="Train and verify KrunkRust .krbot policies (BC, synthetic, PPO)."
    )
    p.add_argument(
        "--mode",
        choices=("bc", "synthetic", "ppo"),
        default="synthetic",
        help="Training mode: bc (.krdemo), synthetic (teacher rules), or ppo (self-play).",
    )
    p.add_argument(
        "--data",
        type=str,
        default="",
        help="Directory or glob pattern of .krdemo files (required for --mode bc).",
    )
    p.add_argument(
        "--out",
        type=str,
        default="policy.krbot",
        help="Output .krbot binary weight path.",
    )
    p.add_argument(
        "--init-weights",
        type=str,
        default="",
        help="Optional existing .krbot file for warm-start.",
    )
    p.add_argument(
        "--save-demo",
        type=str,
        default="",
        help="Optional .krdemo path to save synthetic teacher rollouts.",
    )
    p.add_argument(
        "--verify-krbot",
        type=str,
        default="",
        help="Validate magic, header, byte size, finiteness, and benchmark latency.",
    )
    p.add_argument("--bench-iters", type=int, default=10000)
    p.add_argument("--device", type=str, default="auto")
    p.add_argument("--seed", type=int, default=42)
    p.add_argument("--num-continuous", type=int, default=DEFAULT_NUM_CONTINUOUS)

    # BC / synthetic hyperparameters.
    p.add_argument("--epochs", type=int, default=20)
    p.add_argument("--batch-size", type=int, default=512)
    p.add_argument("--lr", type=float, default=3e-4)

    # Vectorized arena / PPO hyperparameters.
    p.add_argument("--num-envs", type=int, default=256)
    p.add_argument("--rollout-steps", type=int, default=128)
    p.add_argument("--ppo-updates", type=int, default=40)
    p.add_argument("--ppo-epochs", type=int, default=4)
    p.add_argument("--gamma", type=float, default=0.99)
    p.add_argument("--gae-lambda", type=float, default=0.95)
    p.add_argument("--clip-coef", type=float, default=0.2)
    p.add_argument("--ent-coef", type=float, default=0.01)
    p.add_argument("--vf-coef", type=float, default=0.5)
    p.add_argument("--max-grad-norm", type=float, default=0.5)
    return p.parse_args(argv)


def main(argv: Optional[List[str]] = None) -> int:
    args = parse_args(argv)
    if args.verify_krbot:
        verify_krbot_file(Path(args.verify_krbot), bench_iters=args.bench_iters)
        return 0

    device = select_device(args.device)
    print(f"Using device: {device} (torch {torch.__version__})")

    if args.mode == "bc":
        if not args.data:
            print("ERROR: --data <dir_or_glob> is required for --mode bc", file=sys.stderr)
            return 2
        obs_np, act_np = load_krdemo_files(args.data)
        print(f"[BC] loaded {obs_np.shape[0]} frames from {args.data}")
        train_bc(
            obs_np=obs_np,
            act_np=act_np,
            device=device,
            epochs=args.epochs,
            batch_size=args.batch_size,
            lr=args.lr,
            num_continuous=args.num_continuous,
            out_path=Path(args.out),
            init_weights=Path(args.init_weights) if args.init_weights else None,
        )
    elif args.mode == "synthetic":
        run_synthetic_mode(args, device)
    elif args.mode == "ppo":
        run_ppo_mode(args, device)
    else:
        raise ValueError(f"Unsupported mode: {args.mode}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
