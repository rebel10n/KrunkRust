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
    - total size: 24 + (48*128 + 128 + 128*64 + 64 + 64*14 + 14) * 4 = 61,776 bytes

  .krdemo (KRDEMO1):
    - 8-byte magic:  b"KRDEMO1\\x00"
    - packed records of obs: float32[48] + act: float32[14] = 248 bytes/frame

References:
  - Pearce & Zhu (2022), "Counter-Strike Deathmatch with Large-Scale
    Behavioural Cloning", IEEE CoG / arXiv:2104.04258.
  - Huang et al. (2022), "CleanRL: High-quality Single-file Implementations
    of Deep Reinforcement Learning Algorithms", JMLR 23(274):1-18.
  - Krunker v10 movement physics (engine/kr-server/src/sim.rs): exact fixMov
    exponential decay integral, did_jump release re-arm, airStrf velocity
    rotation, and crouch-land slidehop boost (1.2x).
"""

from __future__ import annotations

import argparse
import glob
import hashlib
import math
import random
import struct
import sys
import time
from collections import deque
from pathlib import Path
from typing import Deque, Dict, List, Optional, Tuple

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
    OBS_DIM * HIDDEN1
    + HIDDEN1
    + HIDDEN1 * HIDDEN2
    + HIDDEN2
    + HIDDEN2 * ACT_DIM
    + ACT_DIM
)  # 15,438
KRBOT_FILE_BYTES = 24 + EXPECTED_KRBOT_FLOATS * 4  # 61,776
EXPECTED_KRBOT_BYTES = KRBOT_FILE_BYTES

# Exact Krunker v10 physics constants (mirrors engine/kr-server/src/sim.rs)
GROUND_ACCEL = 420.0
AIR_ACCEL = 47.0
GROUND_DECEL = 0.99
AIR_DECEL = 0.9996
SLIDE_DECEL = 0.999
VERTICAL_DECEL = 0.9993
GRAVITY = 150.0
JUMP_VELOCITY = 72.0
JUMP_PUSH = 0.1
CROUCH_JUMP = 0.25
JUMP_AIM_SLOW = 0.85
PLAYER_SLIDE_VEL_MLT = 1.2
SLIDE_TIME = 0.35
CROUCH_SPEED_MULT = 0.3
AIM_SLOW = 0.55
MIN_DECEL_VEL = 0.1

# Arena and normalization constants
SUSTAINED_SPEED_THRESH = 65.0
MAX_NORM_SPEED = 145.0
ARENA_HALF = 120.0
TICK_DT = 1.0 / 60.0
AIR_STRAFE_ROT_SCALE = 0.85

# Precomputed per-second log-decay coefficients for exact fixMov integral
LN_GROUND_DECEL_S = math.log(GROUND_DECEL) * 1000.0
LN_AIR_DECEL_S = math.log(AIR_DECEL) * 1000.0
LN_SLIDE_DECEL_S = math.log(SLIDE_DECEL) * 1000.0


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


class LeagueOpponentPool:
    """Snapshot pool of past policy checkpoints for multi-agent self-play."""

    def __init__(self, max_size: int, device: torch.device) -> None:
        self.max_size = max(1, max_size)
        self.device = device
        self.snapshots: Deque[Dict[str, torch.Tensor]] = deque(maxlen=self.max_size)
        self._runner = KrunkPolicyNet().to(device)
        self._runner.eval()
        for p in self._runner.parameters():
            p.requires_grad_(False)

    def __len__(self) -> int:
        return len(self.snapshots)

    def add_snapshot(self, policy: KrunkPolicyNet, tag: str = "") -> None:
        state = {k: v.detach().cpu().clone() for k, v in policy.state_dict().items()}
        self.snapshots.append(state)
        if tag:
            print(
                f"[league] added snapshot {tag} "
                f"(pool={len(self.snapshots)}/{self.max_size})"
            )

    def sample_opponent(self, latest_bias: float = 0.5) -> Optional[KrunkPolicyNet]:
        if not self.snapshots:
            return None
        if len(self.snapshots) == 1 or random.random() < latest_bias:
            chosen = self.snapshots[-1]
        else:
            chosen = random.choice(list(self.snapshots))
        self._runner.load_state_dict(
            {k: v.to(self.device) for k, v in chosen.items()}
        )
        return self._runner


SKILL_TIERS = ("novice", "casual", "skilled", "pro")


def tier_reward_weights(tier: str) -> Dict[str, float]:
    """Return fixed reward weights and noise/league config for a named skill tier."""
    if tier == "novice":
        return {
            "speed": 0.0,
            "slidehop": 0.0,
            "bhop_chain": 0.0,
            "air_strafe": 0.0,
            "aim": 0.03,
            "hit": 0.25,
            "kill": 1.00,
            "los_waste": 0.01,
            "damage_taken": 0.10,
            "survival": 0.01,
            "wall": 0.08,
            "use_league": 0.0,
            "action_noise": 0.45,
        }
    if tier == "casual":
        return {
            "speed": 0.05,
            "slidehop": 0.08,
            "bhop_chain": 0.01,
            "air_strafe": 0.0,
            "aim": 0.04,
            "hit": 0.40,
            "kill": 1.80,
            "los_waste": 0.04,
            "damage_taken": 0.18,
            "survival": 0.008,
            "wall": 0.06,
            "use_league": 0.15,
            "action_noise": 0.20,
        }
    if tier == "skilled":
        return {
            "speed": 0.10,
            "slidehop": 0.16,
            "bhop_chain": 0.035,
            "air_strafe": 0.04,
            "aim": 0.06,
            "hit": 0.55,
            "kill": 2.50,
            "los_waste": 0.08,
            "damage_taken": 0.22,
            "survival": 0.005,
            "wall": 0.05,
            "use_league": 0.45,
            "action_noise": 0.08,
        }
    if tier == "pro":
        return {
            "speed": 0.09,
            "slidehop": 0.16,
            "bhop_chain": 0.04,
            "air_strafe": 0.08,
            "aim": 0.06,
            "hit": 0.65,
            "kill": 3.00,
            "los_waste": 0.10,
            "damage_taken": 0.30,
            "survival": 0.008,
            "wall": 0.04,
            "use_league": 1.0,
            "action_noise": 0.0,
        }
    raise ValueError(f"Unknown skill tier: {tier!r} (expected one of {SKILL_TIERS})")


def curriculum_weights(
    progress: float, enabled: bool, skill_tier: str = ""
) -> Tuple[str, Dict[str, float]]:
    """Return curriculum stage name and reward weights for progress in [0, 1].

    4-tier curriculum (matches exported bot_<tier>.krbot checkpoints):
      1. novice  (0.00 - 0.20): no bhop/slidehop rewards, higher action noise.
      2. casual  (0.20 - 0.45): early bhop timing, moderate combat.
      3. skilled (0.45 - 0.75): full bhop + combat before peak self-play.
      4. pro     (0.75 - 1.00): full bhop + airStrf corner-curving + league self-play.
    """
    if skill_tier:
        return skill_tier, tier_reward_weights(skill_tier)
    if not enabled:
        return "pro", tier_reward_weights("pro")
    if progress < 0.20:
        return "novice", tier_reward_weights("novice")
    if progress < 0.45:
        return "casual", tier_reward_weights("casual")
    if progress < 0.75:
        return "skilled", tier_reward_weights("skilled")
    return "pro", tier_reward_weights("pro")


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
    if size != KRBOT_FILE_BYTES:
        raise RuntimeError(
            f"exported size mismatch: got {size}, expected {KRBOT_FILE_BYTES}"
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
    if len(data) != KRBOT_FILE_BYTES:
        raise ValueError(
            f"{path}: byte size {len(data)} != expected {KRBOT_FILE_BYTES}"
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
    print(f"  size:   {size} bytes (expected {KRBOT_FILE_BYTES})")
    print(f"  sha256: {digest}")
    for name, arr in tensors.items():
        print(
            f"  {name:>2}: shape={str(arr.shape):<10} "
            f"min={arr.min():+.5f} max={arr.max():+.5f} std={arr.std():.5f}"
        )

    # Pure NumPy CPU forward pass benchmark (ReLU matches engine/kr-server/src/bot_nn.rs).
    w1, b1 = tensors["w1"], tensors["b1"]
    w2, b2 = tensors["w2"], tensors["b2"]
    w3, b3 = tensors["w3"], tensors["b3"]
    rng = np.random.default_rng(0)
    obs = rng.standard_normal(OBS_DIM, dtype=np.float32)

    def forward_np(x: np.ndarray) -> np.ndarray:
        h1 = np.maximum(w1 @ x + b1, 0.0)
        h2 = np.maximum(w2 @ h1 + b2, 0.0)
        return w3 @ h2 + b3

    for _ in range(200):
        _ = forward_np(obs)

    times_us = np.empty(bench_iters, dtype=np.float64)
    for i in range(bench_iters):
        t0 = time.perf_counter_ns()
        _ = forward_np(obs)
        times_us[i] = (time.perf_counter_ns() - t0) * 1e-3

    print(
        f"  cpu bench ({bench_iters} iters, numpy f32, ReLU): "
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


def _fix_mov_axis(
    v0: torch.Tensor,
    decel: torch.Tensor,
    ln_decel_s: torch.Tensor,
    dt: float,
) -> Tuple[torch.Tensor, torch.Tensor]:
    """Exact exponential decay integral (fixMov) matching engine/kr-server/src/sim.rs."""
    dt_ms = dt * 1000.0
    decay = torch.pow(decel, dt_ms)
    v_new = v0 * decay
    disp = torch.where(
        ln_decel_s.abs() > 1e-12,
        (v_new - v0) / ln_decel_s,
        v0 * dt,
    )
    cropped = torch.where(v_new.abs() < MIN_DECEL_VEL, torch.zeros_like(v_new), v_new)
    return disp, cropped


class _BodyState:
    """Vectorized physical state for one cohort of players (agent or opponent)."""

    def __init__(self, n: int, device: torch.device) -> None:
        self.pos = torch.zeros(n, 3, device=device)
        self.vel = torch.zeros(n, 3, device=device)
        self.yaw = torch.zeros(n, device=device)
        self.pitch = torch.zeros(n, device=device)
        self.on_ground = torch.ones(n, dtype=torch.bool, device=device)
        self.was_on_ground = torch.ones(n, dtype=torch.bool, device=device)
        self.crouching = torch.zeros(n, dtype=torch.bool, device=device)
        self.can_slide = torch.ones(n, dtype=torch.bool, device=device)
        self.slide_timer = torch.zeros(n, device=device)
        self.did_jump = torch.zeros(n, dtype=torch.bool, device=device)
        self.air_time = torch.zeros(n, device=device)
        self.health = torch.full((n,), 100.0, device=device)
        self.ammo = torch.full((n,), 30.0, device=device)
        self.reload_timer = torch.zeros(n, device=device)
        self.shoot_cd = torch.zeros(n, device=device)
        self.last_damage = torch.zeros(n, device=device)
        self.bhop_chain = torch.zeros(n, device=device)
        self.ground_ticks = torch.zeros(n, dtype=torch.long, device=device)


class KrunkArenaVecEnv:
    """Batched PyTorch simulator mirroring Krunker v10 physics in kr-server/src/sim.rs.

    Includes:
      - Exact v10 accel/decel constants (GROUND_ACCEL=420, AIR_ACCEL=47,
        GROUND_DECEL=0.99, AIR_DECEL=0.9996, SLIDE_DECEL=0.999,
        VERTICAL_DECEL=0.9993, GRAVITY=150, JUMP_VELOCITY=72, JUMP_PUSH=0.1,
        CROUCH_JUMP=0.25, JUMP_AIM_SLOW=0.85, PLAYER_SLIDE_VEL_MLT=1.2,
        SLIDE_TIME=0.35, CROUCH_SPEED_MULT=0.3, AIM_SLOW=0.55)
      - did_jump release re-arm on !jump
      - exact exponential decay integral (fixMov)
      - v10 airStrf velocity rotation during airborne corner turns
      - multi-agent league opponent slot driven by snapshot checkpoints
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

        self.ray_angles = torch.linspace(
            0.0, 2.0 * math.pi * (11.0 / 12.0), 12, device=device
        )

        self.agent = _BodyState(num_envs, device)
        self.enemy = _BodyState(num_envs, device)
        self.enemy_phase = torch.zeros(num_envs, device=device)
        self.step_count = torch.zeros(num_envs, dtype=torch.long, device=device)

        self.reset_all()

    def _rand_uniform(self, shape: Tuple[int, ...], lo: float, hi: float) -> torch.Tensor:
        return lo + (hi - lo) * torch.rand(shape, device=self.device, generator=self.gen)

    def _reset_body(self, b: _BodyState, mask: torch.Tensor, spread: float) -> None:
        n = int(mask.sum().item())
        if n == 0:
            return
        b.pos[mask, 0] = self._rand_uniform((n,), -spread, spread)
        b.pos[mask, 1] = 0.0
        b.pos[mask, 2] = self._rand_uniform((n,), -spread, spread)
        b.vel[mask] = 0.0
        b.yaw[mask] = self._rand_uniform((n,), -math.pi, math.pi)
        b.pitch[mask] = 0.0
        b.on_ground[mask] = True
        b.was_on_ground[mask] = True
        b.crouching[mask] = False
        b.can_slide[mask] = True
        b.slide_timer[mask] = 0.0
        b.did_jump[mask] = False
        b.air_time[mask] = 0.0
        b.health[mask] = 100.0
        b.ammo[mask] = 30.0
        b.reload_timer[mask] = 0.0
        b.shoot_cd[mask] = 0.0
        b.last_damage[mask] = 0.0
        b.bhop_chain[mask] = 0.0
        b.ground_ticks[mask] = 0

    def reset_mask(self, mask: torch.Tensor) -> None:
        n = int(mask.sum().item())
        if n == 0:
            return
        self._reset_body(self.agent, mask, 65.0)
        self._reset_body(self.enemy, mask, 85.0)
        self.enemy_phase[mask] = self._rand_uniform((n,), 0.0, 2.0 * math.pi)
        self.step_count[mask] = 0

    def reset_all(self) -> torch.Tensor:
        self.reset_mask(torch.ones(self.num_envs, dtype=torch.bool, device=self.device))
        return self.get_obs()

    def _compute_lidar(self, b: _BodyState) -> torch.Tensor:
        ang = b.yaw.unsqueeze(1) + self.ray_angles.unsqueeze(0)
        dx = torch.sin(ang)
        dz = torch.cos(ang)
        px = b.pos[:, 0:1]
        pz = b.pos[:, 2:3]
        eps = 1e-5
        tx_pos = (ARENA_HALF - px) / torch.where(dx > eps, dx, torch.full_like(dx, eps))
        tx_neg = (-ARENA_HALF - px) / torch.where(dx < -eps, dx, torch.full_like(dx, -eps))
        tz_pos = (ARENA_HALF - pz) / torch.where(dz > eps, dz, torch.full_like(dz, eps))
        tz_neg = (-ARENA_HALF - pz) / torch.where(dz < -eps, dz, torch.full_like(dz, -eps))
        big = torch.full_like(dx, 2.0 * ARENA_HALF)
        tx = torch.where(dx > eps, tx_pos, torch.where(dx < -eps, tx_neg, big))
        tz = torch.where(dz > eps, tz_pos, torch.where(dz < -eps, tz_neg, big))
        dist = torch.clamp(torch.minimum(tx, tz), 0.0, 2.0 * ARENA_HALF)
        return dist / (2.0 * ARENA_HALF)

    def _build_obs(self, me: _BodyState, foe: _BodyState) -> torch.Tensor:
        obs = torch.zeros(self.num_envs, OBS_DIM, device=self.device)
        obs[:, 0:3] = torch.clamp(me.vel / MAX_NORM_SPEED, -2.0, 2.0)
        obs[:, 3] = torch.sin(me.yaw)
        obs[:, 4] = torch.cos(me.yaw)
        obs[:, 5] = torch.clamp(me.pitch / (0.5 * math.pi), -1.0, 1.0)
        horiz_speed = torch.hypot(me.vel[:, 0], me.vel[:, 2])
        obs[:, 6] = torch.clamp(horiz_speed / MAX_NORM_SPEED, 0.0, 2.0)
        obs[:, 7] = me.on_ground.float()
        obs[:, 8] = me.crouching.float()
        obs[:, 9] = me.health / 100.0
        obs[:, 10] = me.ammo / 30.0
        obs[:, 11] = torch.clamp(me.reload_timer / 1.5, 0.0, 1.0)

        rel = foe.pos - me.pos
        dist = torch.linalg.norm(rel, dim=1) + 1e-6
        obs[:, 12:15] = torch.clamp(rel / ARENA_HALF, -2.0, 2.0)
        obs[:, 15] = torch.clamp(dist / (2.0 * ARENA_HALF), 0.0, 2.0)

        target_yaw = torch.atan2(-rel[:, 0], -rel[:, 2])
        yaw_diff = torch.atan2(
            torch.sin(target_yaw - me.yaw), torch.cos(target_yaw - me.yaw)
        )
        obs[:, 16] = torch.sin(yaw_diff)
        obs[:, 17] = torch.cos(yaw_diff)
        horiz_dist = torch.hypot(rel[:, 0], rel[:, 2]) + 1e-6
        target_pitch = torch.atan2(rel[:, 1], horiz_dist)
        obs[:, 18] = torch.clamp((target_pitch - me.pitch) / (0.5 * math.pi), -1.0, 1.0)
        obs[:, 19] = (dist < 190.0).float()
        obs[:, 20:23] = torch.clamp(foe.vel / MAX_NORM_SPEED, -2.0, 2.0)
        obs[:, 23] = (foe.health > 0.0).float()
        obs[:, 24:36] = self._compute_lidar(me)

        obs[:, 36] = torch.sin(self.step_count.float() * 0.05)
        obs[:, 37] = torch.cos(self.step_count.float() * 0.05)
        obs[:, 38] = torch.clamp(me.last_damage / 50.0, 0.0, 1.0)
        obs[:, 39] = torch.clamp(me.air_time, 0.0, 2.0)
        obs[:, 40] = torch.clamp(me.slide_timer / SLIDE_TIME, 0.0, 1.0)
        obs[:, 41] = (me.ammo <= 0.0).float()
        obs[:, 42] = torch.clamp(me.bhop_chain / 10.0, 0.0, 1.0)
        obs[:, 43] = me.can_slide.float()
        return obs

    def get_obs(self) -> torch.Tensor:
        return self._build_obs(self.agent, self.enemy)

    def get_enemy_obs(self) -> torch.Tensor:
        return self._build_obs(self.enemy, self.agent)

    def _step_body(
        self, b: _BodyState, raw_actions: torch.Tensor, dt: float
    ) -> Dict[str, torch.Tensor]:
        fwd = torch.tanh(raw_actions[:, 0])
        strafe = torch.tanh(raw_actions[:, 1])
        yaw_delta = torch.tanh(raw_actions[:, 2]) * 0.18
        pitch_delta = torch.tanh(raw_actions[:, 3]) * 0.12
        jump = torch.sigmoid(raw_actions[:, 6]) > 0.5
        crouch = torch.sigmoid(raw_actions[:, 7]) > 0.5
        shoot = torch.sigmoid(raw_actions[:, 8]) > 0.5
        ads = torch.sigmoid(raw_actions[:, 9]) > 0.5
        reload_cmd = torch.sigmoid(raw_actions[:, 10]) > 0.5

        b.yaw = torch.atan2(
            torch.sin(b.yaw + yaw_delta), torch.cos(b.yaw + yaw_delta)
        )
        b.pitch = torch.clamp(b.pitch + pitch_delta, -1.2, 1.2)
        b.crouching = crouch

        # Release re-arm for did_jump when !jump.
        b.did_jump = b.did_jump & jump

        was_on_ground = b.on_ground.clone()
        prev_y = b.pos[:, 1].clone()
        prev_hs = torch.hypot(b.vel[:, 0], b.vel[:, 2])

        b.can_slide = torch.where(~b.crouching, torch.ones_like(b.can_slide), b.can_slide)
        keep_slide = b.on_ground & b.crouching
        b.slide_timer = torch.where(keep_slide, b.slide_timer, torch.zeros_like(b.slide_timer))

        # Heading matches engine/kr-server/src/sim.rs: forward is (-sin_y, -cos_y).
        sin_y = torch.sin(b.yaw)
        cos_y = torch.cos(b.yaw)
        move_x = -sin_y * fwd + cos_y * strafe
        move_z = -cos_y * fwd - sin_y * strafe
        move_len = torch.hypot(move_x, move_z)
        norm_div = torch.where(move_len > 1.0, move_len, torch.ones_like(move_len))
        move_x = move_x / norm_div
        move_z = move_z / norm_div

        accel = torch.where(
            b.on_ground,
            torch.full_like(prev_hs, GROUND_ACCEL),
            torch.full_like(prev_hs, AIR_ACCEL),
        )
        aim_mult = torch.where(
            b.on_ground,
            torch.full_like(prev_hs, AIM_SLOW),
            torch.full_like(prev_hs, JUMP_AIM_SLOW),
        )
        accel = torch.where(ads, accel * aim_mult, accel)
        accel = torch.where(b.crouching, accel * CROUCH_SPEED_MULT, accel)
        accel = accel * dt

        decel = torch.where(
            b.on_ground,
            torch.full_like(prev_hs, GROUND_DECEL),
            torch.full_like(prev_hs, AIR_DECEL),
        )
        ln_decel_s = torch.where(
            b.on_ground,
            torch.full_like(prev_hs, LN_GROUND_DECEL_S),
            torch.full_like(prev_hs, LN_AIR_DECEL_S),
        )

        # Slide timer steering and low-friction decel.
        active_slide = b.slide_timer > 0.0
        b.slide_timer = torch.clamp(b.slide_timer - dt, min=0.0)
        still_sliding = active_slide & (b.slide_timer > 0.0)
        accel = torch.where(still_sliding, accel * 0.25, accel)
        decel = torch.where(still_sliding, torch.full_like(decel, SLIDE_DECEL), decel)
        ln_decel_s = torch.where(
            still_sliding, torch.full_like(ln_decel_s, LN_SLIDE_DECEL_S), ln_decel_s
        )
        slide_spd = torch.hypot(b.vel[:, 0], b.vel[:, 2])
        b.vel[:, 0] = torch.where(still_sliding, -sin_y * slide_spd, b.vel[:, 0])
        b.vel[:, 2] = torch.where(still_sliding, -cos_y * slide_spd, b.vel[:, 2])

        # Real v10 airStrf velocity rotation when turning airborne with matching forward-strafe.
        airborne = ~b.on_ground
        turning_right = yaw_delta < -1e-4
        turning_left = yaw_delta > 1e-4
        matching_strafe = (fwd > 0.1) & (
            (turning_right & (strafe > 0.1)) | (turning_left & (strafe < -0.1))
        )
        do_air_strafe = airborne & matching_strafe & (slide_spd > 1.0)
        rot_angle = torch.where(
            do_air_strafe,
            yaw_delta * AIR_STRAFE_ROT_SCALE,
            torch.zeros_like(yaw_delta),
        )
        cos_r = torch.cos(rot_angle)
        sin_r = torch.sin(rot_angle)
        rot_vx = b.vel[:, 0] * cos_r - b.vel[:, 2] * sin_r
        rot_vz = b.vel[:, 0] * sin_r + b.vel[:, 2] * cos_r
        b.vel[:, 0] = torch.where(do_air_strafe, rot_vx, b.vel[:, 0])
        b.vel[:, 2] = torch.where(do_air_strafe, rot_vz, b.vel[:, 2])

        # Apply acceleration.
        b.vel[:, 0] += move_x * accel
        b.vel[:, 2] += move_z * accel

        # Clamp runaway speed softly so training remains numerically stable.
        hs_post_accel = torch.hypot(b.vel[:, 0], b.vel[:, 2])
        clamp_scale = torch.where(
            hs_post_accel > MAX_NORM_SPEED,
            MAX_NORM_SPEED / torch.clamp(hs_post_accel, min=1e-6),
            torch.ones_like(hs_post_accel),
        )
        b.vel[:, 0] *= clamp_scale
        b.vel[:, 2] *= clamp_scale

        # Exact exponential decay integral (fixMov) per axis.
        dx, next_vx = _fix_mov_axis(b.vel[:, 0], decel, ln_decel_s, dt)
        dz, next_vz = _fix_mov_axis(b.vel[:, 2], decel, ln_decel_s, dt)

        nx = b.pos[:, 0] + dx
        nz = b.pos[:, 2] + dz
        wall_limit = ARENA_HALF - 2.0
        hit_x = nx.abs() >= wall_limit
        hit_z = nz.abs() >= wall_limit
        b.pos[:, 0] = torch.clamp(nx, -wall_limit, wall_limit)
        b.pos[:, 2] = torch.clamp(nz, -wall_limit, wall_limit)
        b.vel[:, 0] = torch.where(hit_x, torch.zeros_like(next_vx), next_vx)
        b.vel[:, 2] = torch.where(hit_z, torch.zeros_like(next_vz), next_vz)
        hit_wall = hit_x | hit_z

        # Jump with did_jump re-arm, JUMP_PUSH, and CROUCH_JUMP.
        do_jump = b.on_ground & jump & (~b.did_jump)
        jump_vy = torch.where(
            b.crouching,
            torch.full_like(b.vel[:, 1], JUMP_VELOCITY * (1.0 - CROUCH_JUMP * 0.2)),
            torch.full_like(b.vel[:, 1], JUMP_VELOCITY),
        )
        b.vel[:, 1] = torch.where(do_jump, jump_vy, b.vel[:, 1])
        b.vel[:, 0] = torch.where(
            do_jump, b.vel[:, 0] + move_x * (JUMP_PUSH * 100.0), b.vel[:, 0]
        )
        b.vel[:, 2] = torch.where(
            do_jump, b.vel[:, 2] + move_z * (JUMP_PUSH * 100.0), b.vel[:, 2]
        )
        b.on_ground = torch.where(do_jump, torch.zeros_like(b.on_ground), b.on_ground)
        b.did_jump = b.did_jump | do_jump
        b.slide_timer = torch.where(do_jump, torch.zeros_like(b.slide_timer), b.slide_timer)

        # Vertical integration with GRAVITY and VERTICAL_DECEL.
        dt_ms = dt * 1000.0
        v_decay = VERTICAL_DECEL ** dt_ms
        b.vel[:, 1] = (b.vel[:, 1] - GRAVITY * dt) * v_decay
        b.pos[:, 1] += b.vel[:, 1] * dt
        landed = b.pos[:, 1] <= 0.0
        b.pos[:, 1] = torch.clamp(b.pos[:, 1], min=0.0)
        b.vel[:, 1] = torch.where(
            landed & (b.vel[:, 1] < 0.0), torch.zeros_like(b.vel[:, 1]), b.vel[:, 1]
        )
        b.on_ground = landed
        b.was_on_ground = was_on_ground

        # Crouch-land slidehop boost (player_reset_step in kr-server/src/sim.rs).
        just_landed = (~was_on_ground) & b.on_ground & (prev_y > b.pos[:, 1])
        slidehop_trigger = just_landed & b.crouching & b.can_slide
        b.can_slide = torch.where(slidehop_trigger, torch.zeros_like(b.can_slide), b.can_slide)
        b.slide_timer = torch.where(
            slidehop_trigger, torch.full_like(b.slide_timer, SLIDE_TIME), b.slide_timer
        )
        b.vel[:, 0] = torch.where(
            slidehop_trigger, b.vel[:, 0] * PLAYER_SLIDE_VEL_MLT, b.vel[:, 0]
        )
        b.vel[:, 2] = torch.where(
            slidehop_trigger, b.vel[:, 2] * PLAYER_SLIDE_VEL_MLT, b.vel[:, 2]
        )

        # Track consecutive bhop chain.
        b.bhop_chain = torch.where(
            slidehop_trigger, b.bhop_chain + 1.0, b.bhop_chain
        )
        b.ground_ticks = torch.where(
            b.on_ground & (~slidehop_trigger),
            b.ground_ticks + 1,
            torch.zeros_like(b.ground_ticks),
        )
        b.bhop_chain = torch.where(
            b.ground_ticks > 12, torch.zeros_like(b.bhop_chain), b.bhop_chain
        )
        b.air_time = torch.where(
            b.on_ground, torch.zeros_like(b.air_time), b.air_time + dt
        )

        # Reload and shoot cooldowns.
        b.shoot_cd = torch.clamp(b.shoot_cd - dt, min=0.0)
        start_reload = reload_cmd & (b.reload_timer <= 0.0) & (b.ammo < 30.0)
        b.reload_timer = torch.where(
            start_reload, torch.full_like(b.reload_timer, 1.2), b.reload_timer
        )
        was_reloading = b.reload_timer > 0.0
        b.reload_timer = torch.clamp(b.reload_timer - dt, min=0.0)
        finished_reload = was_reloading & (b.reload_timer <= 0.0)
        b.ammo = torch.where(finished_reload, torch.full_like(b.ammo, 30.0), b.ammo)

        can_fire = shoot & (b.shoot_cd <= 0.0) & (b.reload_timer <= 0.0) & (b.ammo > 0.0)
        b.ammo = torch.where(can_fire, b.ammo - 1.0, b.ammo)
        b.shoot_cd = torch.where(can_fire, torch.full_like(b.shoot_cd, 0.1), b.shoot_cd)

        new_hs = torch.hypot(b.vel[:, 0], b.vel[:, 2])
        air_strafe_gain = torch.where(
            do_air_strafe & (new_hs >= prev_hs * 0.995),
            torch.clamp(new_hs / MAX_NORM_SPEED, 0.0, 1.0),
            torch.zeros_like(new_hs),
        )

        return {
            "slidehop_trigger": slidehop_trigger,
            "air_strafe_gain": air_strafe_gain,
            "hit_wall": hit_wall,
            "can_fire": can_fire,
            "horiz_speed": new_hs,
        }

    def _scripted_enemy_actions(self) -> torch.Tensor:
        """Fallback bhopping strafe bot before the league pool warms up."""
        self.enemy_phase += TICK_DT * 1.4
        act = torch.zeros(self.num_envs, ACT_DIM, device=self.device)
        rel = self.agent.pos - self.enemy.pos
        target_yaw = torch.atan2(-rel[:, 0], -rel[:, 2])
        yaw_diff = torch.atan2(
            torch.sin(target_yaw - self.enemy.yaw),
            torch.cos(target_yaw - self.enemy.yaw),
        )
        act[:, 0] = 1.6
        act[:, 1] = torch.sin(self.enemy_phase) * 1.6
        act[:, 2] = torch.clamp(yaw_diff / 0.18, -0.95, 0.95).atanh()
        jump = self.enemy.on_ground & ((self.step_count % 5) == 0)
        crouch = (~self.enemy.on_ground) | jump
        act[:, 6] = torch.where(jump, 3.0, -3.0)
        act[:, 7] = torch.where(crouch, 3.0, -3.0)
        act[:, 8] = torch.where(yaw_diff.abs() < 0.22, 2.5, -3.0)
        return act

    def step(
        self,
        raw_actions: torch.Tensor,
        opponent_policy: Optional[KrunkPolicyNet] = None,
        weights: Optional[Dict[str, float]] = None,
    ) -> Tuple[torch.Tensor, torch.Tensor, torch.Tensor, Dict[str, float]]:
        if weights is None:
            _, weights = curriculum_weights(1.0, enabled=False)

        agent_info = self._step_body(self.agent, raw_actions, TICK_DT)

        if opponent_policy is not None:
            with torch.no_grad():
                enemy_obs = self.get_enemy_obs()
                enemy_act = opponent_policy(enemy_obs)
        else:
            enemy_act = self._scripted_enemy_actions()
        self._step_body(self.enemy, enemy_act, TICK_DT)

        # Agent combat resolution.
        rel = self.enemy.pos - self.agent.pos
        dist = torch.linalg.norm(rel, dim=1) + 1e-6
        target_yaw = torch.atan2(-rel[:, 0], -rel[:, 2])
        yaw_err = torch.atan2(
            torch.sin(target_yaw - self.agent.yaw),
            torch.cos(target_yaw - self.agent.yaw),
        ).abs()
        aim_align = torch.cos(yaw_err)
        has_los = dist < 190.0
        hit = agent_info["can_fire"] & (yaw_err < 0.14) & has_los
        los_waste = agent_info["can_fire"] & (~has_los | (yaw_err > 0.65))
        self.enemy.health = torch.where(hit, self.enemy.health - 34.0, self.enemy.health)
        killed = hit & (self.enemy.health <= 0.0)

        if killed.any():
            self._reset_body(self.enemy, killed, 85.0)

        # Enemy combat resolution (real duel when opponent_policy is active).
        if opponent_policy is not None:
            e_rel = self.agent.pos - self.enemy.pos
            e_dist = torch.linalg.norm(e_rel, dim=1) + 1e-6
            e_yaw = torch.atan2(-e_rel[:, 0], -e_rel[:, 2])
            e_err = torch.atan2(
                torch.sin(e_yaw - self.enemy.yaw),
                torch.cos(e_yaw - self.enemy.yaw),
            ).abs()
            e_fire = (torch.sigmoid(enemy_act[:, 8]) > 0.5) & (self.enemy.shoot_cd <= 0.09)
            took_dmg = e_fire & (e_err < 0.15) & (e_dist < 180.0)
        else:
            hs_norm = agent_info["horiz_speed"] / MAX_NORM_SPEED
            dmg_prob = torch.clamp(0.015 * (1.0 - 0.65 * hs_norm), 0.002, 0.02)
            took_dmg = (
                torch.rand(self.num_envs, device=self.device, generator=self.gen)
                < dmg_prob
            ) & (dist < 140.0)

        dmg = torch.where(
            took_dmg,
            torch.full_like(self.agent.health, 12.0),
            torch.zeros_like(self.agent.health),
        )
        self.agent.health -= dmg
        self.agent.last_damage = dmg

        # Bhop-chain, sustained speed (>65 u/s), airStrf preservation, and combat reward.
        hs = agent_info["horiz_speed"]
        sustained_speed = torch.clamp(
            (hs - SUSTAINED_SPEED_THRESH) / (MAX_NORM_SPEED - SUSTAINED_SPEED_THRESH),
            min=0.0,
            max=1.5,
        )
        bhop_chain_norm = torch.clamp(self.agent.bhop_chain / 10.0, 0.0, 1.0)

        reward = (
            weights["speed"] * sustained_speed
            + weights["slidehop"] * agent_info["slidehop_trigger"].float()
            + weights["bhop_chain"] * bhop_chain_norm
            + weights["air_strafe"] * agent_info["air_strafe_gain"]
            + weights["aim"] * aim_align
            + weights["hit"] * hit.float()
            + weights["kill"] * killed.float()
            - weights["los_waste"] * los_waste.float()
            - weights["damage_taken"] * took_dmg.float()
            - weights["wall"] * agent_info["hit_wall"].float()
            + weights["survival"]
        )

        self.step_count += 1
        died = self.agent.health <= 0.0
        reward = torch.where(died, reward - 2.0, reward)
        done = died | (self.step_count >= self.max_steps)

        metrics = {
            "mean_speed": float(hs.mean().item()),
            "pct_over_65": float((hs > SUSTAINED_SPEED_THRESH).float().mean().item() * 100.0),
            "mean_chain": float(self.agent.bhop_chain.mean().item()),
        }
        if done.any():
            self.reset_mask(done)

        return self.get_obs(), reward, done, metrics


def teacher_actions_from_obs(obs: torch.Tensor, step: int) -> torch.Tensor:
    """Rule-based teacher policy for synthetic bootstrap (slidehop + airStrf + aim)."""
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

    fwd = torch.where(
        dist_norm > 0.25,
        torch.full((n,), 0.85, device=dev),
        torch.full((n,), 0.45, device=dev),
    )
    strafe_sign = math.sin(step * 0.09)
    strafe = torch.full((n,), 0.78 * (1.0 if strafe_sign >= 0.0 else -1.0), device=dev)
    yaw_cmd = torch.clamp(yaw_err / 0.18, -1.0, 1.0)
    pitch_cmd = torch.clamp(pitch_err / 0.18, -1.0, 1.0)

    act[:, 0] = torch.atanh(torch.clamp(fwd, -0.95, 0.95))
    act[:, 1] = torch.atanh(torch.clamp(strafe, -0.95, 0.95))
    act[:, 2] = torch.atanh(torch.clamp(yaw_cmd, -0.95, 0.95))
    act[:, 3] = torch.atanh(torch.clamp(pitch_cmd, -0.95, 0.95))
    act[:, 4] = act[:, 2]
    act[:, 5] = act[:, 3]

    # Release jump on alternate ground ticks so did_jump re-arms cleanly.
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
            if (
                val_bin_raw.numel() > 0
                and (val_bin_raw.min() < 0.0 or val_bin_raw.max() > 1.0)
            )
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
            loss_cont = (
                F.mse_loss(torch.tanh(logits[:, :num_continuous]), act_cont_t[idx])
                if num_continuous > 0
                else torch.tensor(0.0, device=device)
            )
            loss_bin = (
                F.binary_cross_entropy_with_logits(
                    logits[:, num_continuous:], act_bin_t[idx]
                )
                if num_continuous < ACT_DIM
                else torch.tensor(0.0, device=device)
            )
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
                v_cont = (
                    F.mse_loss(torch.tanh(v_logits[:, :num_continuous]), val_cont)
                    if num_continuous > 0
                    else torch.tensor(0.0, device=device)
                )
                v_bin = (
                    F.binary_cross_entropy_with_logits(
                        v_logits[:, num_continuous:], val_bin
                    )
                    if num_continuous < ACT_DIM
                    else torch.tensor(0.0, device=device)
                )
                val_loss = float((v_cont + 0.5 * v_bin).item())

        if val_loss < best_val:
            best_val = val_loss
            best_state = {
                k: v.detach().cpu().clone() for k, v in policy.state_dict().items()
            }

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
        f"{args.num_envs * total_steps} frames on {device} (v10 physics)"
    )
    for step in range(total_steps):
        raw_act = teacher_actions_from_obs(obs, step)
        target = torch.empty_like(raw_act)
        target[:, : args.num_continuous] = torch.tanh(raw_act[:, : args.num_continuous])
        target[:, args.num_continuous :] = (
            torch.sigmoid(raw_act[:, args.num_continuous :]) > 0.5
        ).float()
        obs_list.append(obs.cpu())
        act_list.append(target.cpu())
        obs, _, _, _ = env.step(raw_act)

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
    """Vectorized PPO + GAE with curriculum scheduling and league self-play."""
    torch.manual_seed(args.seed)
    np.random.seed(args.seed)
    random.seed(args.seed)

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

    league = LeagueOpponentPool(max_size=args.league_size, device=device)
    if args.init_weights:
        league.add_snapshot(agent.actor_mean, tag="init")

    optimizer = torch.optim.Adam(agent.parameters(), lr=args.lr, eps=1e-5)

    obs_buf = torch.zeros((num_steps, num_envs, OBS_DIM), device=device)
    act_buf = torch.zeros((num_steps, num_envs, ACT_DIM), device=device)
    logp_buf = torch.zeros((num_steps, num_envs), device=device)
    rew_buf = torch.zeros((num_steps, num_envs), device=device)
    done_buf = torch.zeros((num_steps, num_envs), device=device)
    val_buf = torch.zeros((num_steps, num_envs), device=device)

    tier_dir = Path(args.tier_dir) if args.tier_dir else None
    exported_tiers: Dict[str, Dict[str, object]] = {}
    prev_stage: Optional[str] = None

    next_obs = env.reset_all()
    next_done = torch.zeros(num_envs, device=device)
    t_start = time.time()
    global_steps = 0

    for update in range(1, num_updates + 1):
        progress = (update - 1.0) / max(1, num_updates)
        frac = 1.0 - progress
        optimizer.param_groups[0]["lr"] = max(1e-6, frac * args.lr)

        stage_name, weights = curriculum_weights(
            progress, enabled=args.curriculum, skill_tier=args.skill_tier
        )
        if prev_stage is not None and stage_name != prev_stage and tier_dir is not None:
            tier_path = tier_dir / f"bot_{prev_stage}.krbot"
            meta_t = export_krbot(agent.actor_mean, tier_path)
            exported_tiers[prev_stage] = meta_t
            print(
                f"[tier] saved {prev_stage} checkpoint -> {meta_t['path']} "
                f"({meta_t['bytes']} bytes, sha256={meta_t['sha256'][:16]}...)"
            )
        prev_stage = stage_name

        use_league = (
            args.self_play
            and len(league) > 0
            and random.random() < weights["use_league"]
        )
        opponent_policy = league.sample_opponent(latest_bias=0.5) if use_league else None
        action_noise = float(weights.get("action_noise", 0.0))

        speed_acc = 0.0
        pct65_acc = 0.0
        chain_acc = 0.0

        for step in range(num_steps):
            global_steps += num_envs
            obs_buf[step] = next_obs
            done_buf[step] = next_done
            with torch.no_grad():
                action, logprob, _, value = agent.get_action_and_value(next_obs)
                val_buf[step] = value
            act_buf[step] = action
            logp_buf[step] = logprob
            env_action = (
                action + torch.randn_like(action) * action_noise
                if action_noise > 0.0
                else action
            )
            next_obs, reward, done, metrics = env.step(
                env_action, opponent_policy=opponent_policy, weights=weights
            )
            rew_buf[step] = reward
            next_done = done.float()
            speed_acc += metrics["mean_speed"]
            pct65_acc += metrics["pct_over_65"]
            chain_acc += metrics["mean_chain"]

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

        if args.self_play and (
            update % max(1, args.snapshot_interval) == 0 or update == num_updates
        ):
            league.add_snapshot(agent.actor_mean, tag=f"u{update}")

        if update == 1 or update == num_updates or update % max(1, num_updates // 10) == 0:
            elapsed = time.time() - t_start
            sps = global_steps / max(elapsed, 1e-6)
            mean_rew = float(rew_buf.mean().item())
            opp_tag = "league" if opponent_policy is not None else "scripted"
            print(
                f"[PPO:{stage_name}/{opp_tag}] upd {update:3d}/{num_updates} "
                f"steps={global_steps} sps={sps:,.0f} rew={mean_rew:+.4f} "
                f"spd={speed_acc/num_steps:.1f} (>65:{pct65_acc/num_steps:.1f}%) "
                f"chain={chain_acc/num_steps:.2f} "
                f"pg={pg_loss.item():+.4f} vf={v_loss.item():.4f} ent={ent_loss.item():.3f}"
            )

    if tier_dir is not None and prev_stage is not None:
        final_tier_path = tier_dir / f"bot_{prev_stage}.krbot"
        meta_t = export_krbot(agent.actor_mean, final_tier_path)
        exported_tiers[prev_stage] = meta_t
        print(
            f"[tier] saved {prev_stage} checkpoint -> {meta_t['path']} "
            f"({meta_t['bytes']} bytes, sha256={meta_t['sha256'][:16]}...)"
        )

    meta = export_krbot(agent.actor_mean, Path(args.out))
    print(
        f"[PPO] exported -> {meta['path']} "
        f"({meta['bytes']} bytes, sha256={meta['sha256'][:16]}...)"
    )
    if exported_tiers:
        print(f"[tier] exported {len(exported_tiers)} tier(s): {sorted(exported_tiers.keys())}")
    return meta


def parse_args(argv: Optional[List[str]] = None) -> argparse.Namespace:
    p = argparse.ArgumentParser(
        description="Train and verify KrunkRust .krbot policies (BC, synthetic, PPO league self-play)."
    )
    p.add_argument(
        "--mode",
        choices=("bc", "synthetic", "ppo"),
        default="synthetic",
        help="Training mode: bc (.krdemo), synthetic (teacher rules), or ppo (league self-play).",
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

    # Vectorized arena / PPO / league self-play hyperparameters.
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
    p.add_argument(
        "--self-play",
        action="store_true",
        default=True,
        help="Enable multi-agent league self-play opponent pool (default: on).",
    )
    p.add_argument(
        "--no-self-play",
        dest="self_play",
        action="store_false",
        help="Disable league self-play and use scripted opponents only.",
    )
    p.add_argument(
        "--curriculum",
        action="store_true",
        default=True,
        help="Enable movement -> combat -> self-play curriculum schedule (default: on).",
    )
    p.add_argument(
        "--no-curriculum",
        dest="curriculum",
        action="store_false",
        help="Use fixed full reward weights from update 1.",
    )
    p.add_argument(
        "--league-size",
        type=int,
        default=8,
        help="Max checkpoint snapshots kept in the league opponent pool.",
    )
    p.add_argument(
        "--snapshot-interval",
        type=int,
        default=10,
        help="PPO updates between adding a new snapshot to the league pool.",
    )
    p.add_argument(
        "--tier-dir",
        type=str,
        default="",
        help="Directory to save tiered KRBOT1 checkpoints (bot_novice.krbot, bot_casual.krbot, bot_skilled.krbot, bot_pro.krbot).",
    )
    p.add_argument(
        "--skill-tier",
        choices=("", "novice", "casual", "skilled", "pro"),
        default="",
        help="Train a single fixed skill tier instead of running the 4-tier curriculum.",
    )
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
