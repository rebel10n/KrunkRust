# KrunkRust Engine Systems Reference

This document describes how the KrunkRust native client and in-house authoritative server work in `/home/dev/src/KrunkRust` (`origin/main` commit `3c7c304c1fa4539aacbdc4719587ccfeb104016d`).

## 1. Shape of the port and decompile-driven structure

KrunkRust has no access to the original proprietary Krunker native source code. Every client engine crate under `engine/` is reconstructed from shipped binaries (`linux-x64-krunker`, `macos-arm64-krunker`, `macos-x86_64-krunker`, `windows-x64-krunker.exe`, as recorded in `engine/kr-app/src/main.rs:3`) using Hex-Rays C decompilation (`meta/ida-playable/bodies.tar.gz`) and a pure-Rust fidelity gate (`tools/check_fidelity.rs`).

Because the port is decompile-driven:
- Lifted functions carry `// IDA 0xADDR` and `// C:` annotations (`AGENTS.md:76`) so `tools/verify_1to1.rs` can match each Rust body against its Hex-Rays C ground truth.
- Functions that have not been fully ported remain mechanical transpiles with placeholder callee closures (`_r ^= v`), discarded writes (`let _ = ((...));`), or `STUB_TODO` markers, and are tracked in `engine/FIDELITY.md` and `engine/UNVERIFIED.md`.
- Hand-written or behavioral crates (`kr-server`, `kr-live`, `kr-connect`, `kr-console`, `kr-patch`, `kr-snapshot`) sit alongside the 19 decompiled client crates in the same Cargo workspace (`Cargo.toml:3-31`) to support local play, wire compatibility testing, and asset packaging.

## 2. Crate map

Workspace defaults (`Cargo.toml:34-37`): `version = "0.1.0"`, `edition = "2021"`, `rust-version = "1.99.1"`. Total Rust source across `engine/`: `2,062,023` lines (`find engine -name '*.rs'`).

| Crate | Path | Lines | Ownership |
| --- | --- | ---: | --- |
| `kr-ui` | `engine/kr-ui` | 557,811 | Custom DOM, CSS, layout, text (`fontdue`), and `wgpu` UI renderer |
| `kr-app` | `engine/kr-app` | 317,450 | Native entry (`main.rs`), `winit` event loop, update/render/play orchestration |
| `kr-render` | `engine/kr-render` | 264,467 | `wgpu` 24 3D/2D renderer, scene graph, shaders, materials, shadows |
| `kr-screens` | `engine/kr-screens` | 150,269 | Menu, store, social, and progression UI screens |
| `kr-sim` | `engine/kr-sim` | 122,342 | Physics, movement, weapons, hitscan, world/terrain/triggers/jsv simulation |
| `kr-assets` | `engine/kr-assets` | 119,528 | Asset cache, OBJ/texture/map loaders, prefabs, zip unpacking |
| `kr-services` | `engine/kr-services` | 107,704 | In-game services, loadout, matchmaking, native auth |
| `kr-uijs` | `engine/kr-uijs` | 71,435 | JS-facing DOM/Canvas2D/game bridge for UI scripts |
| `kr-data` | `engine/kr-data` | 68,262 | Game data tables (classes, weapons, maps, modes, streaks, i18n) |
| `kr-platform` | `engine/kr-platform` | 67,782 | OS/platform abstractions (filesystem paths, timers, system queries) |
| `kr-script` | `engine/kr-script` | 56,424 | Client-side scripting runtime |
| `kr-input` | `engine/kr-input` | 35,516 | Keyboard/mouse input bindings and state |
| `kr-entity` | `engine/kr-entity` | 31,393 | Core entity, player, projectile, and world types |
| `kr-net` | `engine/kr-net` | 24,371 | Network client manager, auth, and connection state |
| `kr-airig` | `engine/kr-airig` | 20,172 | AI rigging and animation/avatar helpers |
| `kr-audio` | `engine/kr-audio` | 13,561 | Audio playback and MP3 decoding (`cpal`, `symphonia`) |
| `kr-protocol` | `engine/kr-protocol` | 11,010 | MessagePack packet codec and wire helpers |
| `kr-clipboard` | `engine/kr-clipboard` | 7,370 | Native clipboard integration |
| `kr-server` | `engine/kr-server` | 6,503 | In-house authoritative Krunker game and matchmaker server (`src/*.rs`) |
| `kr-live` | `engine/kr-live` | 4,638 | Canonical MessagePack wire codec, RFC 6455 WS+TLS transport, matchmaker client |
| `kr-connect` | `engine/kr-connect` | 1,912 | Live server connection crate and matchmaker integration |
| `kr-patch` | `engine/kr-patch` | 1,039 | Cross-platform binary string patcher (ELF, PE/COFF, Mach-O) |
| `kr-hud` | `engine/kr-hud` | 967 | In-game HUD overlay drawing (reticles, chat, names) |
| `kr-snapshot` | `engine/kr-snapshot` | 918 | Pure-`std` `KRSNAP01` boot-asset snapshot format, reader, builder |
| `kr-console` | `engine/kr-console` | 810 | In-game developer console backed by `kr-ui` (`#krDevConsole`) |
| `kr-launcher` | `engine/kr-launcher` | 56 | Launcher stub entry point |
| `kr-ac` | `engine/kr-ac` | 11 | Anti-cheat stub crate |
| **Total** | `engine/` (27 crates) | **2,062,023** | |

## 3. Boot and process lifecycle

1. **Main entry and single-instance lock** (`engine/kr-app/src/main.rs:52-375`):
   - `sub_7b0a90` (`engine/kr-app/src/main.rs:52`) resolves the default base URL (`KRUNKER_FRONTEND_URL` -> `https://beta.krunk.io/` -> `https://beta.krunker.io/` -> `https://krunker.io/` -> `http://localhost/`; note `beta.krunk.io` DNS was retired on 2026-12-23 in favor of `rust.krunk.io`).
   - `sub_78e6e0` and `sub_78e160` (`engine/kr-app/src/main.rs:80-92`) validate `krunker-beta:` deep links.
   - Single-instance lock (`sub_7aff20`, `engine/kr-app/src/main.rs:156`) coordinates single-instance startup.
2. **Window and `winit` event loop** (`engine/kr-app/src/main.rs:15, 33-51, 342-360`):
   - `EVENT_LOOP_CREATED` (`AtomicBool`) guards event loop creation (`engine/kr-app/src/main.rs:15, 342`).
   - `NativeLaunchConfig` (`engine/kr-app/src/main.rs:33`) holds window dimensions, fullscreen/low-latency/vsync/fps-cap flags, and title `"Krunker Beta"`.
3. **WASM vs. native startup**:
   - Native targets (`linux-x64`, `linux-arm64`, `windows-x64`, `macos-x64`, `macos-arm64`) boot directly via `kr-app/src/main.rs` and `winit` (`ci/README.md:14-20`).
   - The browser client served at `https://rust.krunk.io/pkg-gl/` (`kr_app_bg-7257fffe446c.wasm` + `kr_app_bg.deferred-e82157ba4886.wasm` + `kr_app-879287533908.js`) is still the upstream-derived WASM build. As of commit `276d813`, `kr-app` compiles and links to `wasm32-unknown-unknown` (`cargo build --release -p kr-app --target wasm32-unknown-unknown` -> `target/wasm32-unknown-unknown/release/kr-app.wasm`, 2.8M). Replacing the upstream-derived WASM on `rust.krunk.io` requires exposing the `wasm-bindgen` export surface expected by the worker wrapper: `is_threaded_build`, `loop_tick`, `on_message`, and `start_worker`.
4. **Asset load and first frame**:
   - Boot assets load from `KRUNKER_NATIVE_ASSETS_DIR`, `KRUNKER_BETA_PACK_DIR`, and `KRUNKER_FRONTEND_DIR` (`tools/fetch_assets.rs:52-54`), or from a packed `KRSNAP01` snapshot (`engine/kr-snapshot/src/lib.rs:10`).
   - `kr-render` initializes `wgpu` (`engine/kr-render/src/wgpu_renderer.rs:631`) and `kr-ui` mounts `body.html` + `.kst` style sheets (`engine/kr-console/src/console.rs:1-11`).
5. **Loop coordination (`render`, `io` UI, `network`)**:
   - Frame update and rendering are driven through `engine/kr-app/src/update.rs`, `engine/kr-app/src/runner.rs`, and `engine/kr-app/src/play/flow.rs`.
   - `kr-app/src/play/ioui.rs` and `kr-app/src/play/uisock.rs` bridge in-game UI state (`kr-ui`, `kr-screens`, `kr-hud`) with socket events (`kr-net`, `kr-live`, `kr-connect`).
   - Simulation steps (`kr-sim`) consume `SimInput` frames and produce `EntitySnapshot` / `SimSoundEvent` outputs consumed by `kr-render` and `kr-audio`.

## 4. Data pipeline (`kr-data`, `kr-assets`, `kr-snapshot`)

- **Pinned asset manifest (`meta/krunker-assets.sha256`)**:
  - Contains `75` entries totaling `6,765,572` bytes (`11` entries fetched from the frontend host for `data/*`, `assets/*`, and `i18n/*`; `64` entries routed to `https://assets.krunk.io/` for official maps and assets). Workflows in `.github/workflows/` still reference retired `https://beta.krunk.io`; live snapshot tests in `engine/kr-app/src/live_join.rs:389, 832` use `https://rust.krunk.io`.
- **`kr-data`** (`engine/kr-data/src/lib.rs:4-29`):
  - Parses and exposes static game tables: `classes.rs`, `weapons.rs`, `maps.rs`, `modes.rs`, `items.rs`, `badges.rs`, `effects.rs`, `streaks.rs`, `shop.rs`, `spins.rs`, `settings.rs`, `i18n.rs`, and `game_data.rs`.
  - Honors `KRUNKER_NATIVE_ASSETS_DIR` for resolving external data packs without embedding copyrighted assets in git (`AGENTS.md:92-94`).
- **`kr-assets`** (`engine/kr-assets/src/`):
  - Provides `cache.rs`, `manifest.rs`, `zip.rs`, `map_loader.rs`, `obj_loader.rs`, `tex_loader.rs`, `geometry.rs`, `anim.rs`, and `prefab.rs`.
- **`kr-snapshot`** (`engine/kr-snapshot/src/lib.rs:1-413`):
  - Pure-`std` `KRSNAP01` container format (`MAGIC = *b"KRSNAP01"`, `engine/kr-snapshot/src/lib.rs:10`) with a zero-copy reader (`engine/kr-snapshot/src/lib.rs:86-95`) and atomic file builder (`engine/kr-snapshot/src/lib.rs:260-413`).
  - Tracks live frontend boot paths including `pkg-gl/kr_app_bg-7257fffe446c.wasm` (`engine/kr-snapshot/src/lib.rs:659`).
- **Verification tool** (`tools/fetch_assets.rs:1-172`):
  - Invocation: `rustc -O tools/fetch_assets.rs -o /tmp/fetch_assets && /tmp/fetch_assets`
  - Verifies `KRUNKER_NATIVE_ASSETS_DIR` (`textures`, `models`, `sound`, `img`), `KRUNKER_BETA_PACK_DIR` (`assets`, `assets/data`), and `KRUNKER_FRONTEND_DIR` (`index.html`, `css`), exiting `1` if any required path is missing.

## 5. Simulation layer (`kr-sim`)

`kr-sim` implements the client-side player movement, weapon, and world simulation (`engine/kr-sim/src/real_physics.rs:1-120`), with exact binary struct strides recovered from IDA (`PLAYER_STRUCT_SIZE = 4616`, `WORLD_OBJ_STRIDE = 368`, `WEAPON_DEF_STRIDE = 2696`, `CLASS_DEF_STRIDE = 736`, `SERVER_AI_ENTITY_STRIDE = 832`, `SIM_EVENT_STRIDE = 896`, `DEFAULT_MELEE_WEAPON_ID = 12` at `engine/kr-sim/src/real_physics.rs:25-37`).

- **Yaw, look, and movement conventions**:
  - Movement, jump heading (`procinputs.rs:32`, `IDA 0xff6c60`), weapon fire direction (`0x1002680`), and render yaw use `sincos` on `player.yaw` (`+3544` byte offset, `engine/kr-sim/src/real_physics.rs:65`) in the shipped `(-sin yaw, -cos yaw)` convention (commit `3a38c05`).
  - 8-way `moveDir` (`0..=7`, `-1` idle) maps to `(forward, right)` unit axes (`engine/kr-server/src/protocol.rs:1044`).
- **Physics, wall stop, kill plane, and respawn**:
  - World collision (`player_collides_world`, `engine/kr-server/src/sim.rs:714`, `IDA 0xff8e80`) resolves AABB/grid contacts (including wall stops such as `z = 19.0`).
  - Void fall / kill-plane death triggers below `min_y = -94.50` (commit `c094a81`).
  - Respawn timing is server-authoritative (`DEFAULT_RESPAWN_DELAY_S = 2.8` in `engine/kr-server/src/scoring.rs:38`; client binary has no offline match/respawn engine per `engine/kr-sim/src/real_physics.rs:9-10`, with `RESPAWN_DELAY_MS = 2804` observed live).
- **Weapons and hitscan**:
  - `resolve_hitscan` (`engine/kr-server/src/sim.rs:896`, `IDA 0x100aa70`), `set_player_loadout` (`engine/kr-server/src/sim.rs:990`, `IDA 0x1036050`), and `reset_player_ammo` (`engine/kr-server/src/sim.rs:1026`, `IDA 0x10416b0`), plus `proc_inputs_step` (`engine/kr-server/src/sim.rs:1273`, `IDA 0xfe3030`).
- **World subsystems** (`engine/kr-sim/src/world/` and `engine/kr-sim/src/game/`):

| File | Lines | Role |
| --- | ---: | --- |
| `engine/kr-sim/src/world/manager.rs` | 21,283 | World object manager, spatial queries, prefabs, and lifecycle |
| `engine/kr-sim/src/world/terrain.rs` | 6,105 | Terrain heightfields and mesh/collision generation |
| `engine/kr-sim/src/world/jsv.rs` | 6,056 | `jsv` script-backed world layer |
| `engine/kr-sim/src/world/triggers.rs` | 4,462 | Map trigger volumes and event dispatch |
| `engine/kr-sim/src/world/render_desc.rs` | 3,861 | World render descriptor extraction for `kr-render` |
| `engine/kr-sim/src/world/grid.rs` | 930 | Spatial hash / collision grid (`IDA 0xfd60f0`) |
| `engine/kr-sim/src/world/airdrop.rs` | 757 | Airdrop entity spawning and state |
| `engine/kr-sim/src/world/ai.rs` | 148 | Server AI entity tracking (`IDA 0x103aa40`) |
| `engine/kr-sim/src/game/world.rs` | 428 | Game-level world state wrapper |
| `engine/kr-sim/src/game/srm.rs` | 290 | SRM walljump/dash physics (`IDA 0x1010e10`) |
| `engine/kr-sim/src/game/world_adapter.rs` | 236 | Adapter between game state and `world/manager.rs` |

## 6. Rendering layer (`kr-render`)

- **Backend**: Built on `wgpu = "24"` (`Cargo.toml:45`). `engine/kr-render/src/wgpu_renderer.rs:631` creates the instance with `wgpu::Backends::all()`, and `wgpu_renderer.rs:3051-3055` probes `PRIMARY/hardware`, `PRIMARY/fallback`, `GL/hardware`, `GL/fallback`, and `ALL/fallback`. On Linux/live captures, the `Gl` backend is active.
- **Measured live capture metrics** (see `engine/CLIENT_LAG_UPSTREAM.md` for full breakdown):
  - Worker-loop sample: `backend` `Gl`, `draw_calls` `68`, `tris` `44,857`, `frame_ms` `33.8` to `43.6`, `sim_ms` `0.0` to `3.2`, `prep_ms` `0.4` to `8.0`, `submit_ms` `7.8`.
  - Browser Match Proof (SwiftShader, 12 s): `3.42` FPS mean, `frame_ms` `315.64` (p50 `333.3`, p95/worst `383.3`), `sim_ms` `0.39`, `prep_ms` `3.67`, `submit_ms` `1.82`, `35` draw calls, `34,775` tris; facing a crate: `12.5` to `15.1` FPS (`frame_ms` `51.9` to `89.5`).
- **Asset-to-GPU pipeline**:
  - `kr-assets` loads raw textures (`tex_loader.rs`), OBJ/3D models (`obj_loader.rs`, `geometry.rs`), and map geometry (`map_loader.rs`, `prefab.rs`).
  - `kr-render` (`resources.rs`, `models.rs`, `geom.rs`, `scene.rs`, `shaders.rs`, `pmrem.rs`, `vshadow.rs`, `post.rs`, `wgpu_renderer.rs`) uploads vertex/index buffers, textures, and PMREM/shadow resources to `wgpu` pipelines, reading shared `kr-entity`, `kr-data`, `kr-assets`, and `kr-sim` types (`engine/kr-render/Cargo.toml`).

## 7. UI layer (`kr-ui`, `kr-uijs`, `kr-screens`, `kr-hud`, `kr-console`)

- **`kr-ui` (557,811 lines)**: A full DOM + CSS engine in Rust (`engine/kr-ui/src/`):
  - CSS pipeline (`engine/kr-ui/src/css/`): `token.rs` (tokenizer), `selector.rs` (selector matching), `sheet.rs` (stylesheet parsing), `table.rs` (style/rule tables, `IDA 0x10b7960`), `values.rs`, `mod.rs`.
  - DOM, layout, and rendering: `dom.rs`, `domapi.rs`, `html.rs` (`IDA 0x117c030`), `html_parse.rs`, `kst.rs` (`.kst` stylesheets), `css_layout.rs`, `layout.rs`, `text.rs`, `text_layout.rs`, `fonts.rs` (`fontdue`), `paint.rs`, `render.rs`, `render_pass.rs`, `kr_document.rs`.
- **`kr-uijs` (71,435 lines)** (`engine/kr-uijs/src/`): `dom.rs`, `canvas2d.rs`, `game.rs`, `blob.rs`, `bundle.rs`, `re.rs` bridge JS UI calls into `kr-ui`.
- **`kr-screens` (150,269 lines)** (`engine/kr-screens/src/`): `dom_screens.rs` plus `menu/`, `progression/`, `social/`, `store/`, and `shared/`.
- **`kr-hud` (967 lines)** (`engine/kr-hud/src/`): `hud.rs`, `draw.rs`, `reticles.rs`, `chat.rs`, `names.rs`, `overlay/`, `ui/` draw the in-game HUD.
- **`kr-console` (810 lines)** (`engine/kr-console/src/`): `console.rs`, `commands.rs`, `history.rs` mount `#krDevConsole` inside `body.html`'s `#uiBase` using `.frvr-dev-tools-ui__*` CSS classes (`engine/kr-console/src/console.rs:6-119`), toggled with `Backquote` or `F10` (`engine/kr-console/INTEGRATION.md:9`, commit `a79e716`).

## 8. Network layer (`kr-live`, `kr-connect`, `kr-server/src/protocol.rs`)

- **Wire format**: MessagePack array `[wire_name, ...args]` plus a 2-byte trailer:
  - S2C appends `[0x00, 0x00]` (`engine/kr-server/src/protocol.rs:204-211`).
  - C2S appends a 2-byte `ahNum` anti-replay trailer `[(ah_num >> 4) & 0x0f, ah_num & 0x0f]`, stepping `ah_num = ah_num.wrapping_add(KRUNKER_AHNUM_STEP)` before every send except `"cptR"` (`engine/kr-live/src/protocol.rs:19-20, 53-71`).
- **Timing constants** (`engine/kr-server/src/protocol.rs:23-29`):
  - `HEARTBEAT_INTERVAL_MS = 5_000`
  - `HEARTBEAT_STALE_MS = 10_000`
  - `HEARTBEAT_TIMEOUT_MS = 30_000`
  - `DEFAULT_TICK_RATE_HZ = 20`
- **S2C opcode table** (`S2C_OPCODE_TABLE`, `engine/kr-server/src/protocol.rs:36-198`):
  - Maps `0x00..=0x9A` (`155` slots total: `0x00..=0x07` pre-switch, `0x08..=0x84` 125 slots in `sub_863CA0`, `0x85..=0x9A` post-switch; `0x80` is `RESERVED_0x80`, plus `S2cPacketId::ConsoleLog` `"clog"` in `engine/kr-live/src/protocol.rs:805`).
  - Key entries: `0x00` `"io-init"`, `0x07` `"0"` (`ADD_PLAYERS`, stride 53, sent on spawn/join/load only), `0x09` `"k"` (`UPDATE_PLAYERS`, stride 13, delta + 1 Hz keyframe), `0x0D` `"init"` (`INIT_GAME`, 22 args with `args[11] = {"gor": 1}` at `engine/kr-server/src/replication.rs:106, 121`), `0x0F` `"load"`, `0x11` `"ready"`, `0x12` `"start"` (`START_GAME`, 8 args `[timer, team, spectating, 0, 0, 1, nil, class_index]` at `engine/kr-server/src/replication.rs:163`), `0x18` `"ts"` (`team_score`), `0x19` `"t"` (`UPDATE_TIMER`), `0x1E` `"l"` (`SYNC_PLAYER`, 26/27 vals), `0x1F` `"f"` (`SYNC_FAILED`), `0x28` `"7"` (`UPDATE_LEADERS`), `0x2E` `"h"` (`CHANGE_HEALTH`), `0x31` `"6"` (4-tuple kill medals), `0x44` `"2"` (`REMOVE_PLAYER`), `0x45` `"3"` (`KILL_PLAYER`), `0x54` `"pi"` (`SOCKET_PING`), `0x56` `"frs"` (`ENTER_GAME`), `0x78` `"end"` (`END_GAME`, 8 args `[type, didWin, endData, winTeam, endIndex, reward, bpData, items]`), plus `"rds"` and `"tx"`.
- **C2S packet tags** (`engine/kr-server/src/protocol.rs:313-361, 380-491`; `engine/kr-live/src/protocol.rs:726-768`):
  - `"en"` (`EnterGame`), `"q"` (`Input`, 15-field array), `"v"` (`SyncPong`/`Pong`), `"po"` (`SocketPong`/`Ping`), `"ct"` (`ChatMessage`), `"load"` (`Load`), `"cptR"` (`CaptchaReply`), `"ccr"` (`CheatCheckResponse`), `"int"` (`Interact`), `"intSec"` (`SecondaryInteract`), `"drpw"` (`DropWeapon`), `"spry"` (`Spray`), `"v2k"` (`VoteKick`), `"vote"` (`MapVote`), `"maVote"` (`MatchVote`), `"fp"` (`ForcePing`), `"_0"` (`Rpc`).
- **Client transport**: `kr-live` (`engine/kr-live/src/matchmaker.rs:18-19`) and `kr-connect` implement RFC 6455 WebSocket + TLS and HTTP matchmaker calls (`/ping-list`, `/ping`, `/seek-game`).

## 9. Authoritative server (`kr-server`)

- **Listener, auth, and WebSocket handshake** (`engine/kr-server/src/listener.rs:10, 65-85, 509, 789`):
  - Accepts `/ws?gameId=<id>&clientKey=<uuid>&at=<jwt>&luau=2` (`WsHandshakeParams`, `engine/kr-server/src/protocol.rs:217-269`), `POST /v1/auth/login` (`listener.rs:10, 509`), and serves matchmaker `/game-list` JSON (`engine/kr-server/src/room.rs:990, 1045`).
  - Validates C2S `ahNum` trailers via `AhNumState` when `ServerConfig::strict_ah_num` is enabled (`engine/kr-server/src/listener.rs:72, 85, 789`).
  - Live deployment (built from commit `0051953`): `edge:/opt/abulxt-wisp/kr-server`, `1,290,712` B, sha256 `353e5d7945c37c5cfe95a5d16072e52be07cfca30b81fd81a88747f74bdbf788`, Main PID `1473791` (`kr-server.service`, active since `2026-12-23T16:30:51Z`), backup `/opt/abulxt-wisp/kr-server.prev-20261223T163030Z` (`275a5c42`). Retired beta hosts `beta.krunk.io` and `game.beta.krunk.io` were replaced by `rust.krunk.io` and `game.rust.krunk.io` on `edge:/etc/holywisp/sites-available/beta-krunk-io.conf`.
- **Rooms and round lifecycle** (`engine/kr-server/src/room.rs:27-1060`):
  - `RoomManager` (`room.rs:1004`) manages `Room` instances (`room.rs:41`), `ClientSlot`s (`room.rs:27`), `handle_packet` (`room.rs:167`), and 20 Hz `tick` (`room.rs:694`) with 5,000 ms `"pi"` heartbeats (`room.rs:123, 445, 492, 979`).
  - Handshake flow: `io-init` -> `load` -> waits for C2S `["load"]` -> `init` (`args[11] = {"gor": 1}`, `encode_init_load_round_teams`, `room.rs:499`) -> `ready` (`room.rs:510`) -> on C2S `["en"]` sends `frs` (`room.rs:237`), 8-arg `start` (`room.rs:238`), and broadcasts `"0"` (`ADD_PLAYERS`, stride 53).
  - Match end broadcasts per-viewer 8-arg `"end"` (`encode_end_game_for_player`, `room.rs:788`), `"ts"` (`room.rs:641, 724, 796, 817`), `"tx"` (`room.rs:799`), and `"rds"` (`room.rs:819`). Shutdown notices (`broadcast_shutdown_notice`, `room.rs:1060`) fire only on panic (`listener.rs:126`, `"000001"`) or signal (`listener.rs:145`, `"000002"`).
- **Scoring and modes** (`engine/kr-server/src/scoring.rs:12-751`):
  - Shipped `combat_kill_reward` values: `BASE_KILL_SCORE = 50`, `QUICK_SCOPE_SCORE = 75`, `NO_SCOPE_SCORE = 100`, `HEADSHOT_BONUS = 50`, `FIRST_BLOOD_SCORE = 25`, `REVENGE_SCORE = 25`, `LONGSHOT_SCORE = 25`, `CLOSE_CALL_SCORE = 20`, `COMEBACK_SCORE = 25`, `BUZZKILL_5_SCORE = 10`, `BUZZKILL_10_SCORE = 25`, `DRIFTKILL_SCORE = 50`, `MID_AIR_SCORE = 25`, `TURBO_KILL_SCORE = 25`, `OBJECTIVE_CAPTURE_SCORE = 25`, `GAME_FEED_TIMER_S = 2.0`, `GAME_SCORE_CAP = 13_000`, `MODE_OVERTIME_S = 60.0`, `DEFAULT_RESPAWN_DELAY_S = 2.8`, `DEFAULT_MATCH_DURATION_S = 240.0`, `DEFAULT_SCORE_LIMIT = 0`, `DEFAULT_INTERMISSION_S = 25.0` (`scoring.rs:12-46`).
  - `mode_rules_for` (`scoring.rs:69`) supports modes `0` (FFA), `1` (TDM), `2` (Point), `25` (Dom), and `26` (SDM, `multi_team = 4`); unsupported modes fall back to FFA rules. `pick_team` (`scoring.rs:260`), `win_team` (`scoring.rs:302`), `apply_damage` (`scoring.rs:332`), and `tick` (`scoring.rs:594`) handle teams, best-of rounds, overtime, and `empty_lobby_override` (`didWin = -1`).
- **Replication and delta encoding** (`engine/kr-server/src/replication.rs:23-729`):
  - All `"end"` encoders (`encode_end_game` at `569`, `encode_end_game_full` at `593`, `encode_end_game_for_player` at `604`) share the 8-arg helper `encode_end_game_with_did_win` (`627`).
  - `ReplicationTracker::select_delta` (`replication.rs:698`) compares quantized position/yaw/pitch/health/alive/weapon/crouch/ground/aim signatures against `last_sent`, removes dead players so respawns emit immediately, and forces a full keyframe every 20 ticks (1 Hz at 20 Hz tick rate). `room.rs:962, 969` emits empty 16 B `"k"` frames when unchanged or empty with loaded clients so `Game.servTim` advances at 20 Hz.

## 10. Fidelity gate (`tools/check_fidelity.rs`, `engine/FIDELITY.md`)

- **Invocation**:
  - `rustc -O tools/check_fidelity.rs -o target/check_fidelity && ./target/check_fidelity` (`.holywisp-ci.json:21`)
- **Output fields**:
  - `verify_1to1`: `total`, `PORTED_1TO1`, `PORTED_PARTIAL`, `STUBBED`, `MISSING`, `STUB_TODO`, `THUNK`, `UNMAPPED`, `INVENTED_MODULE_FN`, `strict_failures`.
  - `check_fidelity` (`tools/check_fidelity.rs:794-804`): `locked_total`, `locked_1to1`, `live_1to1`, `stubbed`, `unverified_crates`, `regressions`, `growth_errors`, `stub_violations`.
- **1:1 qualification rules** (`engine/FIDELITY.md:4, 8`):
  - Must pass literal, call, coverage, stub/placeholder, pointer-deref, lookup-table, and statement-ratio (`rust_stmts / c_stmts >= 0.50`) checks.
  - Mechanical transpiles with `_r ^= v` closures, `let _ = ((...));` discarded writes, constant-folded dead branches, commented-out C calls, stripped pointer derefs, or dropped `.rodata` tables are rejected.
- **Current numbers** (authoritative from `origin/main` `3c7c304`):
  - Automated gate (`meta/verify-1to1.tsv`, `check_fidelity`): `total = 2859`, `PORTED_1TO1 = 4`, `PORTED_PARTIAL = 89`, `STUBBED = 2301`, `MISSING = 0`, `STUB_TODO = 442`, `THUNK = 13`, `UNMAPPED = 10`, `INVENTED_MODULE_FN = 1097` (`prod: 1009`), `strict_failures = 2832`, `unverified_crates = 19`, `regressions = 0`, `growth_errors = 0`, `stub_violations = 0`.
  - Honest truth ledger (`meta/verify-1to1.truth.tsv`, `engine/FIDELITY.md:35, 82`): `PORTED_1TO1 = 0` of `2,859` client functions (the 4 automated `PORTED_1TO1` rows are caught by `truth.tsv` as dead-branch, stripped pointer-deref, or dropped `.rodata` table cases).
  - Server tests: `29/29` `kr-server` release tests pass on `0051953` (`kill_plane` 2/0, `loopback` 21/0, `scoring_and_modes` 6/0); `kr-server` ledger (`engine/FIDELITY.md:63, 78`) tracks `2` genuine `PORTED_1TO1` (`0xb08ed0` `percent_decode`, `0xff8e80` `player_collides_world`).

## 11. Building and running

- **Fidelity gate**:
  - `rustc -O tools/check_fidelity.rs -o target/check_fidelity && ./target/check_fidelity`
- **Workspace test suite**:
  - `cargo test --workspace --no-fail-fast`
- **Five CI cross-targets** (`.holywisp-ci.json:8-14`, `ci/README.md:14-20`):
  - `linux-x64` (`x86_64-unknown-linux-gnu` -> `kr-app`)
  - `linux-arm64` (`aarch64-unknown-linux-gnu` -> `kr-app`)
  - `windows-x64` (`x86_64-pc-windows-msvc` -> `kr-app.exe`)
  - `macos-x64` (`x86_64-apple-darwin` -> `kr-app`)
  - `macos-arm64` (`aarch64-apple-darwin` -> `kr-app`)
  - Release build tool: `rustc -O tools/build_release.rs -o target/build_release && ./target/build_release --target linux-x64` (or `--all`).
- **Running the native client**:
  - Stage real assets and set `KRUNKER_NATIVE_ASSETS_DIR`, `KRUNKER_BETA_PACK_DIR`, and `KRUNKER_FRONTEND_DIR` (verified via `rustc -O tools/fetch_assets.rs -o /tmp/fetch_assets && /tmp/fetch_assets`), then run `cargo run --release -p kr-app` (or the packaged `release/<target>/kr-app`).

## 12. Known gaps and divergences

- **19 unverified client crates** (`engine/UNVERIFIED.md:6-26`): `kr-airig`, `kr-app`, `kr-assets`, `kr-audio`, `kr-clipboard`, `kr-data`, `kr-entity`, `kr-hud`, `kr-input`, `kr-net`, `kr-platform`, `kr-protocol`, `kr-render`, `kr-screens`, `kr-script`, `kr-services`, `kr-sim`, `kr-ui`, `kr-uijs`. All 19 have `0` fully honest `PORTED_1TO1` functions (`engine/FIDELITY.md:12, 35`).
- **Remaining `kr-server` divergences vs. shipped game**:
  - `Comeback (+25)` saves `killer_prev_death_streak` before zeroing (diverges from `KrunkNative/shared/src/player.c:3879`). Unsimulated medals: `Wallbang`, `Snatched`, thrown/fists melee (`Bullseye`/`Beatdown`), `Driftkill`, `Humiliation`/`Promotion`, and assists.
  - Unsupported modes fall back to FFA rules (`scoring.rs:69`): CTF (`3`), Bhop (`4`), Hide (`5`), Infected (`6`), Race (`7`), Gun Game (`10`), Prop (`11`), KC (`19`), Defuse (`20`), Raid (`23`), Zombies (`35`), Candy (`37`).
- **Retired `beta.krunk.io` refs**: `.github/workflows/*.yml`, `engine/kr-app/src/main.rs:60`, and `engine/kr-patch/src/string_patch.rs:8` still reference retired `https://beta.krunk.io` pending asset host confirmation.
- **GitHub Actions billing block**: all 4 GitHub-hosted workflows fail at start with `steps: []` due to account payment/spending limit; `holywisp ci` is the active runner.
- **`wasm32-unknown-unknown` browser integration**: `kr-app` compiles and links to `target/wasm32-unknown-unknown/release/kr-app.wasm` (2.8M, commit `276d813`), but still lacks the `wasm-bindgen` export surface (`is_threaded_build`, `loop_tick`, `on_message`, `start_worker`) needed to replace the upstream-derived WASM served on `rust.krunk.io`.
