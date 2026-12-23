# `kr-server` 1:1 IDA & Wire Protocol Ledger

Reconciled against round-3 independent audit + ground-truth sources:
- `/home/dev/src/krunker-rs/_meta/ida-playable/MANIFEST.tsv`
- `/home/dev/src/KrunkNative/shared/include/krunker_build.h`
- `/home/dev/src/KrunkNative/client/src/net/krunker_link.c`
- `/home/dev/src/krunker-beta/leak/pack/files/data/weapons.json`

## 1. Per-Routine 1:1 IDA Ledger (`crates/kr-server/src/`)

| File | Routine | IDA Addr | Original Binary Name | Status | Evidence |
|---|---|---|---|---|---|
| `protocol.rs` | `percent_decode`, `hex_val` | `0xb08ed0` | `sub_b08ed0` | `PORTED_1TO1` | `_meta/ida-playable/0xb08ed0_kr_net_config_sub_b08ed0.c` |
| `sim.rs` | `player_collides_world` | `0xff8e80` | `sub_ff8e80` | `PORTED_1TO1` | `_meta/ida-playable/0xff8e80_kr_sim_procinputs_collision_sub_ff8e80.c` |
| `sim.rs` | `spatial_hash_cell_bounds` | `0xfd60f0` | `sub_fd60f0` | `PORTED_PARTIAL` | `_meta/ida-playable/0xfd60f0_kr_sim_game_world_sub_fd60f0.c` |
| `sim.rs` | `jump_heading` | `0xff6c60` | `sub_ff6c60` | `PORTED_PARTIAL` | `_meta/ida-playable/0xff6c60_kr_sim_procinputs_jump_sub_ff6c60.c` |
| `sim.rs` | `slide_step` | `0xff7ef0` | `sub_ff7ef0` | `PORTED_PARTIAL` | `_meta/ida-playable/0xff7ef0_kr_sim_procinputs_slide_sub_ff7ef0.c` |
| `sim.rs` | `srm_walljump_reflect` | `0x1010e10` | `sub_1010e10` | `PORTED_PARTIAL` | `_meta/ida-playable/0x1010e10_kr_sim_game_srm_sub_1010e10.c` |
| `sim.rs` | `weapon_fire_direction` | `0x1002680` | `sub_1002680` | `PORTED_PARTIAL` | `_meta/ida-playable/0x1002680_kr_sim_game_actions_sub_1002680.c` |
| `sim.rs` | `ray_aabb_hitscan`, `resolve_hitscan`, `resolve_hitscan_at` | `0x100aa70` | `sub_100aa70` | `PORTED_PARTIAL` | `_meta/ida-playable/0x100aa70_kr_sim_game_actions_sub_100aa70.c`; uses `adjusted_height` (`player.c:3126`) |
| `sim.rs` | `record_state` | `NONE` (`player.c:3146`) | `player_store_state` | `PORTED_PARTIAL` | `KrunkNative/shared/src/player.c:3146-3159` (500 ms `GAME_STATE_HISTORY`, stores `height` + `adjusted_height`) |
| `sim.rs` | `rewind_pose` | `NONE` (`player.c:3192`) | `players_fetch_state` | `PORTED_PARTIAL` | Wire format verified 1:1 against shipped client (`krunker_link.c:3470-3596`): 8-element Format A `"q"` with `{"0": <ms>, "0p": <prg>}` `syncTimes` (`0.0..1.0` scale) and `{"0-4": ..., "0-5": ...}` `changes` accepted and honoured, proven live with control case (no `syncTimes` -> MISS at 19.50 units separation) vs lag-comp case (with `syncTimes` -> HIT at `serv_tim` position). Interpolation remains a documented reimplementation assumption (linear interpolation between bracketing samples at `servTim - prg * span`; shipped `player.c:3202-3209` is step-lookup) |
| `sim.rs` | `set_player_loadout` | `0x1036050` | `sub_1036050` | `PORTED_PARTIAL` | `_meta/ida-playable/0x1036050_kr_sim_game_player_sub_1036050.c` |
| `sim.rs` | `reset_player_ammo` | `0x10416b0` | `sub_10416b0` | `PORTED_PARTIAL` | `_meta/ida-playable/0x10416b0_kr_sim_game_player_reset_ammo_sub_10416b0.c` |
| `sim.rs` | `objective_pickup_ammo` | `0x1036830` | `sub_1036830` | `PORTED_PARTIAL` | `crates/kr-sim/src/game/objectives.rs:476` |
| `sim.rs` | `proc_inputs_step` | `0xfe3030` | `sub_fe3030` | `PORTED_PARTIAL` | `_meta/ida-playable/0xfe3030_kr_sim_game_procinputs_sub_fe3030.c` |
| `sim.rs` | `tick_objectives` | `0x10566d0` | `sub_10566d0` | `PORTED_PARTIAL` | `_meta/ida-playable/0x10566d0_kr_sim_game_objectives_sub_10566d0.c` |
| `protocol.rs` | `S2C_OPCODE_TABLE`, `parse_client_packet*`, `unpack_q_window_stateful`, `AdaptiveAhNumVerifier` | `0x863ca0` / `0xb77720` / `0xb79180` | `sub_863ca0` / `sub_b77720` / `sub_b79180` | `PORTED_PARTIAL` | `_meta/ida-playable/0x863ca0_*.c` + `krunker_link.c:3445-3596`; note: Format B (`parse_flat_angle`), including its fractional-`F64` `abs() > 10.0` heuristic, is our own non-shipped compatibility fallback (shipped v10 client always sends Format A delta-compressed windows with unconditional `/ 1000.0` mrad conversion) |
| `replication.rs` | 23 S2C wire encoders | `0x863ca0` (client decode) | server-only encoders | `PORTED_PARTIAL` | 35/35 `wire_diff_harness` + `krunker_link.c` `on_*` |
| `room.rs`, `scoring.rs`, `listener.rs`, `main.rs`, `lib.rs`, `bin/edge_harness.rs` | server orchestration, HTTP/WS/FRVR REST, match clock, CLI, harness | `NONE` | server-only | `UNMAPPED` | Pure server-side code absent from client ELF |

Honest counts: **2 `PORTED_1TO1`** (`0xb08ed0` `percent_decode`, `0xff8e80` `player_collides_world`), **15 `PORTED_PARTIAL`** (7 sub-expression extracts + 8 wire/sim/lag-comp partial ports), **6 file-groups `UNMAPPED`** (pure server-side orchestration).

## 2. Implemented S2C Wire Encoders (23/23 byte-exact)

- `0x00` `"io-init"` `[socket_id: str]` -> `encode_io_init`
- `0x07` `"0"` `[flat_53_stride: array]` -> `encode_add_players`
- `0x09` `"k"` `[flat_13_stride: array, sendRate: uint, servTim: uint]` -> `encode_update_players`
- `0x0D` `"init"` `[22 args: arg[4]=[] teamScores, arg[6]={} config, arg[12]={snf,tf,sf}]` -> `encode_init_load`
- `0x0F` `"load"` `[]` -> `encode_init_load_signal`
- `0x11` `"ready"` `[1]` (`92 a5 72 65 61 64 79 01 00 00`) -> `encode_ready`
- `0x12` `"start"` `[mmss: str, state: uint, spectate: bool]` -> `encode_start_game`
- `0x19` `"t"` `[mmss: str, state: uint, raw_ms: uint]` -> `encode_update_timer`
- `0x1A` `"error"` `[msg: str, code: str]` -> `encode_error`
- `0x1B` `"dc"` `[reason: str]` -> `encode_disconnect`
- `0x1E` `"l"` `[state_27: array]` (all 5 live call sites in `room.rs` use `encode_sync_player_v27`) -> `encode_sync_player_v27`
- `0x1F` `"f"` `[code: uint]` (`6`=silent resync, `1`=malformed, `2`=tamper) -> `encode_sync_failed`
- `0x2A` `"ch"` `[team: uint(0), sender: str, msg: str, kind: uint(0), color: nil]` -> `encode_chat`
- `0x2E` `"h"` `[hp: int, sid: uint|nil, srcX: f64, srcZ: f64, noHit: bool, resetMax: bool]` -> `encode_change_health`
- `0x31` `"6"` `[medals: [], killSound: 0, totalKills: uint, inc: 1]` (sent BEFORE `"3"`) -> `encode_get_kill`
- `0x39` `"4"` `[target_sid: uint, dmg: int, crit: bool, kill: bool, isAi: bool, silent: bool]` -> `encode_do_damage`
- `0x3A` `"5"` `[delta: int, relay: bool, absolute: bool(false), classIdx: int]` -> `encode_get_score`
- `0x44` `"2"` `[sid: uint]` -> `encode_remove_player`
- `0x45` `"3"` `[victim: uint, deaths: uint, killer: uint, stats: nil, info: map, hide: bool]` -> `encode_kill_player`
- `0x54` `"pi"` `[]` -> `encode_socket_ping`
- `0x56` `"frs"` `[]` -> `encode_enter_ack`
- `0x78` `"end"` `[type: 0, didWin: 1|-1, endData{ed, mts:["0-0"], vo:[0], modeIndex:0}, winTeam: 0, endIndex: 0, reward: 0, bpData: nil, items: []]` -> `encode_end_game_full`
- `0x97` `"sb"` `[html: str, ms: uint, sigh: bool]` -> `encode_speech_bubble`
