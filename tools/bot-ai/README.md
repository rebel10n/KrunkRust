# KrunkRust Bot AI training pipeline

This directory contains the PyTorch training script and Google Colab GPU notebook for the KrunkRust neural bot policy consumed by `engine/kr-server/src/bot_nn.rs`.

## Files

- `train_policy.py`: Self-contained PyTorch script supporting `--mode bc`, `--mode synthetic`, `--mode ppo` (4-tier curriculum + league self-play), and `--verify-krbot`.
- `krunker_bot_train.ipynb`: Google Colab GPU notebook (`nbformat: 4`) wired to `/content/drive/MyDrive/krunker-archive/bot-ai/`.
- `README.md`: Binary specs, v10 physics details, skill tiers, and run commands.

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

### Trajectory file (`.krdemo`, magic `KRDEMO1`)

| Offset (bytes) | Size (bytes) | Field | Shape / Value |
| --- | --- | --- | --- |
| 0 | 8 | magic | `b"KRDEMO1\0"` |
| 8 + 248*i | 192 | `obs` | `f32[48]` |
| 200 + 248*i | 56 | `act` | `f32[14]` |

Each frame occupies `62 * 4 = 248` bytes. File length satisfies `(bytes - 8) % 248 == 0`.

## v10 bhop physics simulator

`KrunkArenaVecEnv` in `train_policy.py` mirrors `engine/kr-server/src/sim.rs`:
- `GROUND_ACCEL = 420.0`, `AIR_ACCEL = 47.0`
- `GROUND_DECEL = 0.99`, `AIR_DECEL = 0.9996`, `SLIDE_DECEL = 0.999`, `VERTICAL_DECEL = 0.9993`
- `GRAVITY = 150.0`, `JUMP_VELOCITY = 72.0`, `JUMP_PUSH = 0.1`, `CROUCH_JUMP = 0.25`, `JUMP_AIM_SLOW = 0.85`
- `PLAYER_SLIDE_VEL_MLT = 1.2`, `SLIDE_TIME = 0.35`, `CROUCH_SPEED_MULT = 0.3`, `AIM_SLOW = 0.55`
- `did_jump` release re-arm on `!jump`
- Exact exponential decay integral (`fixMov`) for axis-separated horizontal displacement
- Airborne `airStrf` velocity rotation when turning with matching forward-strafe input

## Reward shaping and league self-play

PPO rewards combine:
- Sustained horizontal speed above `65.0 u/s`
- Crouch-land slidehop trigger and consecutive `bhop_chain` bonus
- Corner `airStrf` velocity preservation bonus
- Aim alignment, hits, kills, LOS firing discipline, damage taken, wall hits, and survival

With `--self-play`, `LeagueOpponentPool` stores past policy snapshots (up to `--league-size`, refreshed every `--snapshot-interval` updates) and drives the opponent body through the same v10 physics using mirrored observations (`get_enemy_obs()`).

## Skill tiers and exported checkpoints

When `--tier-dir <dir>` is passed with `--curriculum`, PPO saves 4 distinct `KRBOT1` checkpoints (`61,776` bytes each):

| Checkpoint | Progress | Profile |
| --- | --- | --- |
| `bot_novice.krbot` | 0-20% | No bhop/slidehop rewards, `action_noise=0.45`, scripted opponent |
| `bot_casual.krbot` | 20-45% | Early bhop timing, moderate combat, `action_noise=0.20`, light league mix |
| `bot_skilled.krbot` | 45-75% | Full bhop + combat rewards, `action_noise=0.08`, 45% league self-play |
| `bot_pro.krbot` | 75-100% | Full bhop + `airStrf` corner-curving, `action_noise=0.0`, 100% league self-play |

To train a single tier in isolation, pass `--skill-tier novice|casual|skilled|pro`.

## Local commands

Synthetic bootstrap:

```bash
python3 /home/dev/src/KrunkRust/tools/bot-ai/train_policy.py \
  --mode synthetic \
  --num-envs 256 --rollout-steps 128 --epochs 20 \
  --out /home/dev/src/KrunkRust/tools/bot-ai/bootstrap.krbot
```

Behavioral Cloning on `.krdemo` recordings:

```bash
python3 /home/dev/src/KrunkRust/tools/bot-ai/train_policy.py \
  --mode bc \
  --data /path/to/demos/ \
  --epochs 40 --batch-size 1024 --lr 3e-4 \
  --out /home/dev/src/KrunkRust/tools/bot-ai/bc_policy.krbot
```

4-tier curriculum PPO with league self-play:

```bash
python3 /home/dev/src/KrunkRust/tools/bot-ai/train_policy.py \
  --mode ppo \
  --init-weights /home/dev/src/KrunkRust/tools/bot-ai/bootstrap.krbot \
  --num-envs 512 --rollout-steps 128 --ppo-updates 120 \
  --self-play --curriculum --league-size 8 --snapshot-interval 10 \
  --tier-dir /home/dev/src/KrunkRust/tools/bot-ai/tiers \
  --out /home/dev/src/KrunkRust/tools/bot-ai/krunk_bot_v2.krbot
```

Verify magic, header, size (`61,776` bytes), finiteness, SHA-256, and ReLU CPU latency:

```bash
python3 /home/dev/src/KrunkRust/tools/bot-ai/train_policy.py \
  --verify-krbot /home/dev/src/KrunkRust/tools/bot-ai/krunk_bot_v2.krbot \
  --bench-iters 10000
```

## Google Colab GPU workflow

1. Upload `train_policy.py` and any `.krdemo` files to Google Drive under `MyDrive/krunker-archive/bot-ai/` (demos go in `demos/`).
2. Open `krunker_bot_train.ipynb` in Colab with a T4, L4, or A100 GPU runtime.
3. Run cells 1 through 6 in order. Tiered checkpoints are written to `MyDrive/krunker-archive/bot-ai/models/tiers/bot_<tier>.krbot` and the final model to `MyDrive/krunker-archive/bot-ai/models/krunk_bot_v2.krbot`.

## Loading tiered models in `kr-server`

Pass any exported `.krbot` checkpoint to `kr-server` via CLI flag or environment variable:

```bash
kr-server --bot-weights /etc/krunk/models/bot_pro.krbot
```

or:

```bash
KR_BOT_WEIGHTS=/etc/krunk/models/bot_casual.krbot kr-server
```
