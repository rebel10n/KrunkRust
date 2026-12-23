# KrunkRust Bot AI training pipeline

This directory contains the PyTorch training script and Google Colab GPU notebook for the KrunkRust neural bot policy consumed by `engine/kr-server/src/bot_nn.rs`.

## Files

- `train_policy.py`: Self-contained PyTorch script supporting `--mode bc`, `--mode synthetic`, `--mode ppo`, and `--verify-krbot`.
- `krunker_bot_train.ipynb`: Google Colab GPU notebook (`nbformat: 4`) wired to `/content/drive/MyDrive/krunker-archive/bot-ai/`.
- `README.md`: Binary specifications, references, and run commands.

## Model architecture

The policy is a 3-layer MLP with ReLU hidden activations and linear output logits:

`OBS_DIM (48) -> Linear(128) -> ReLU -> Linear(64) -> ReLU -> Linear(14)`

At inference time in Rust, `tanh` is applied to continuous outputs and `sigmoid` to binary action logits. During PPO fine-tuning, a separate critic MLP (`48 -> 128 -> 64 -> 1`, ReLU) estimates state values and is discarded at export.

## Binary format specs

### Weight file (`.krbot`, magic `KRBOT1`)

All integers and floats are little-endian. Total size is **61,776 bytes** (`24 + 15,438 * 4`).

| Offset (bytes) | Size (bytes) | Field | Shape / Value |
| --- | --- | --- | --- |
| 0 | 8 | magic | `b"KRBOT1\0\0"` |
| 8 | 16 | header | 4 x `u32`: `[48, 128, 64, 14]` |
| 24 | 24,576 | `w1` | `f32[128, 48]` row-major |
| 24,600 | 512 | `b1` | `f32[128]` |
| 25,112 | 32,768 | `w2` | `f32[64, 128]` row-major |
| 57,880 | 256 | `b2` | `f32[64]` |
| 58,136 | 3,584 | `w3` | `f32[14, 64]` row-major |
| 61,720 | 56 | `b3` | `f32[14]` |

Note on total bytes: `w1..w3` plus `b1..b2` end at byte `61,720`; adding the 14-element `b3` bias vector (`56` bytes) brings the complete file to `61,776` bytes.

### Trajectory file (`.krdemo`, magic `KRDEMO1`)

| Offset (bytes) | Size (bytes) | Field | Shape / Value |
| --- | --- | --- | --- |
| 0 | 8 | magic | `b"KRDEMO1\0"` |
| 8 + 248*i | 192 | `obs` | `f32[48]` |
| 200 + 248*i | 56 | `act` | `f32[14]` |

Each frame occupies `62 * 4 = 248` bytes. File length satisfies `(bytes - 8) % 248 == 0`.

## Simulator observation and action layout

`KrunkArenaVecEnv` in `train_policy.py` uses Krunker v10 movement constants:
- `gravity = 150.0`
- `jump_vel = 72.0`
- `slidehop_boost = 1.2`
- `base_speed = 55.0`, `max_speed = 145.0`
- `tick_dt = 1 / 60`

Observation indices (`OBS_DIM = 48`):
- `0..3`: self velocity `(vx, vy, vz)` divided by `max_speed`
- `3..5`: self facing `(sin(yaw), cos(yaw))`
- `5`: self pitch normalized by `pi / 2`
- `6`: horizontal speed normalized by `max_speed`
- `7..9`: `on_ground`, `crouching` flags
- `9..12`: health fraction, ammo fraction, reload timer fraction
- `12..15`: nearest enemy relative position `(dx, dy, dz)`
- `15..19`: enemy distance, relative bearing `(sin, cos)`, pitch delta
- `19..24`: enemy LOS flag, enemy velocity, enemy alive flag
- `24..36`: 12 horizontal lidar wall-clearance rays
- `36..42`: strafe phase cues, last damage, air time, slide cooldown, empty-ammo flag
- `42..48`: reserved zeros

Action indices (`ACT_DIM = 14`):
- `0..6` (continuous, `tanh`): `move_fwd`, `move_strafe`, `yaw_delta`, `pitch_delta`, `aim_yaw_rate`, `aim_pitch_rate`
- `6..14` (binary, `sigmoid`): `jump`, `crouch/slide`, `shoot`, `ads`, `reload`, `swap`, `melee`, `sprint`

## References

1. Tim Pearce and Jun Zhu (2022), "Counter-Strike Deathmatch with Large-Scale Behavioural Cloning", IEEE Conference on Games (CoG), arXiv:2104.04258. Two-stage BC pre-training on public match recordings followed by clean expert fine-tuning.
2. Shengyi Huang et al. (2022), "CleanRL: High-quality Single-file Implementations of Deep Reinforcement Learning Algorithms", Journal of Machine Learning Research (JMLR) 23(274):1-18, arXiv:2111.08819. Single-file PPO + GAE structure, orthogonal initialization, clipped value loss, and advantage normalization.
3. Quake III Arena `PM_Accelerate` vector-projection air-strafing and Krunker.io slidehop steering mechanics (low-friction crouch slide chained with jump velocity and lateral air acceleration to preserve momentum across frames).

## Local devbox commands

Synthetic bootstrap (CPU or CUDA auto-detect):

```bash
python3 /home/dev/src/KrunkRust/tools/bot-ai/train_policy.py \
  --mode synthetic \
  --num-envs 256 --rollout-steps 128 --epochs 20 \
  --out /home/dev/src/KrunkRust/tools/bot-ai/bootstrap.krbot
```

Behavioral Cloning on real `.krdemo` player recordings:

```bash
python3 /home/dev/src/KrunkRust/tools/bot-ai/train_policy.py \
  --mode bc \
  --data /path/to/demos/ \
  --epochs 40 --batch-size 1024 --lr 3e-4 \
  --out /home/dev/src/KrunkRust/tools/bot-ai/bc_policy.krbot
```

PPO self-play fine-tuning from a `.krbot` checkpoint:

```bash
python3 /home/dev/src/KrunkRust/tools/bot-ai/train_policy.py \
  --mode ppo \
  --init-weights /home/dev/src/KrunkRust/tools/bot-ai/bootstrap.krbot \
  --num-envs 512 --rollout-steps 128 --ppo-updates 80 \
  --out /home/dev/src/KrunkRust/tools/bot-ai/krunk_bot_v1.krbot
```

Verify magic, header, exact size (`61,776` bytes), finite weights, SHA-256, and CPU latency:

```bash
python3 /home/dev/src/KrunkRust/tools/bot-ai/train_policy.py \
  --verify-krbot /home/dev/src/KrunkRust/tools/bot-ai/krunk_bot_v1.krbot \
  --bench-iters 10000
```

## Google Colab GPU workflow

1. Upload `train_policy.py` and any `.krdemo` files to Google Drive under `MyDrive/krunker-archive/bot-ai/` (demos go in `demos/`).
2. Open `krunker_bot_train.ipynb` in Colab with a T4, L4, or A100 GPU runtime.
3. Run cells 1 through 6 in order. The final verified checkpoint is written to `MyDrive/krunker-archive/bot-ai/models/krunk_bot_v1.krbot`.

## Running in `kr-server` on `edge`

Pass the exported `.krbot` file to `kr-server` via CLI flag or environment variable:

```bash
kr-server --bot-weights /etc/krunk/models/krunk_bot_v1.krbot
```

or:

```bash
KR_BOT_WEIGHTS=/etc/krunk/models/krunk_bot_v1.krbot kr-server
```
