# KrunkRust 1:1 fidelity ledger

Generated from `meta/verify-1to1.truth.tsv` (honest body classification, commit `2a81463`) and `meta/verify-1to1.tsv` (automated gate) by `tools/check_fidelity.rs --generate`.
Only functions passing literal, call, coverage, and stub/placeholder checks appear under `PORTED_1TO1`.

## What 1:1 means here

A mechanical Hex-Rays transpile is not a port. Translating C syntax into compiling Rust with placeholder callee closures (`|_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r }`), discarded tuple writes (`let _ = ((...));`), `/* unrecovered variant */` branches, empty comment-only bodies (`rust_stmts == 0`), constant-folded dead branches (`(0_i64 & ...)`, `(0_i64 == 0_i64)`), or commented-out C calls (`// function_...`, `// sub_...(...)`, `// __asm_...`, `// *(int...`) produces a `STUBBED` or `EMPTY` row, never `PORTED_1TO1`. A row is `PORTED_1TO1` only when its Rust body is a real port with none of those markers and passes literal, call, and >=90% statement coverage checks. Even that automated gate checks structural match rather than runtime equivalence: **`0` hand-verified executable 1:1 ports** are confirmed in the client transpiles.

## Per-crate honest summary (`meta/verify-1to1.truth.tsv`)

**0 of 19 client crates are 100% honest 1:1.** Only 3 crates contain any `PORTED_1TO1` row in `meta/verify-1to1.truth.tsv`: `kr-input` (1), `kr-services` (1), `kr-ui` (1).

| Crate | Total | PORTED_1TO1 | PORTED_PARTIAL | STUBBED | EMPTY | STUB_TODO | THUNK | UNMAPPED |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `kr-airig` | 14 | 0 | 0 | 14 | 0 | 0 | 0 | 0 |
| `kr-app` | 301 | 0 | 6 | 292 | 1 | 0 | 0 | 2 |
| `kr-assets` | 59 | 0 | 1 | 58 | 0 | 0 | 0 | 0 |
| `kr-audio` | 13 | 0 | 0 | 13 | 0 | 0 | 0 | 0 |
| `kr-clipboard` | 3 | 0 | 0 | 3 | 0 | 0 | 0 | 0 |
| `kr-data` | 82 | 0 | 0 | 82 | 0 | 0 | 0 | 0 |
| `kr-entity` | 37 | 0 | 0 | 37 | 0 | 0 | 0 | 0 |
| `kr-hud` | 35 | 0 | 0 | 0 | 0 | 35 | 0 | 0 |
| `kr-input` | 27 | 1 | 0 | 26 | 0 | 0 | 0 | 0 |
| `kr-net` | 49 | 0 | 0 | 49 | 0 | 0 | 0 | 0 |
| `kr-platform` | 48 | 0 | 0 | 48 | 0 | 0 | 0 | 0 |
| `kr-protocol` | 11 | 0 | 1 | 10 | 0 | 0 | 0 | 0 |
| `kr-render` | 265 | 0 | 6 | 125 | 1 | 131 | 0 | 2 |
| `kr-screens` | 306 | 0 | 2 | 213 | 0 | 90 | 0 | 1 |
| `kr-script` | 62 | 0 | 0 | 62 | 0 | 0 | 0 | 0 |
| `kr-services` | 399 | 1 | 1 | 397 | 0 | 0 | 0 | 0 |
| `kr-sim` | 95 | 0 | 5 | 88 | 1 | 0 | 0 | 1 |
| `kr-ui` | 940 | 1 | 38 | 706 | 1 | 186 | 6 | 2 |
| `kr-uijs` | 111 | 0 | 0 | 102 | 0 | 0 | 7 | 2 |
| **Total** | **2857** | **3** | **60** | **2325** | **4** | **442** | **13** | **10** |

Body classes (`meta/verify-1to1.truth.tsv`): `TRANSPILE_WITH_STUBS=1395`, `DEAD_CODE=930`, `EMPTY=446`, `REAL_PORT=63`, `THUNK=13`, `NOT_PRESENT=10`.
Ledger-indexed markers: `xor_stubs=37119`, `dropped_writes=72737`, `unrecovered=5988`, `dead_branches=9636`, `commented_c=57135`. Repo-wide greps of `engine/`: `37,124` `_r ^= v` hits across `179` files and `59,140` `let _ = ((` hits across `180` files.

Worst offenders: `kr-ui` (940 total, 706 `STUBBED`, 186 `STUB_TODO`, 38 `PORTED_PARTIAL`, 1 `PORTED_1TO1` returning `0_i64`), `kr-screens` (306 total, 213 `STUBBED`, 90 `STUB_TODO`, 0 `PORTED_1TO1`), `kr-render` (265 total, 125 `STUBBED`, 131 `STUB_TODO`, 6 `PORTED_PARTIAL`, 0 `PORTED_1TO1`), `kr-hud` (35 total, all 35 `STUB_TODO`), `kr-app` (301 total, 292 `STUBBED`, 6 `PORTED_PARTIAL`, 1 `EMPTY`, 0 `PORTED_1TO1`), `kr-net` (49 total, all 49 `STUBBED`), `kr-data` (82 total, all 82 `STUBBED`), `kr-services` (399 total, 397 `STUBBED`, 1 `PORTED_PARTIAL`, 1 `PORTED_1TO1`).

Surviving `PORTED_1TO1` rows in `meta/verify-1to1.truth.tsv` (3):
- `0xb023e0` (`kr-input` `sub_b023e0` at `engine/kr-input/src/binds.rs:29643`)
- `0xf0e0c4` (`kr-services` `sub_f0e0c4` at `engine/kr-services/src/loadout.rs:349`)
- `0x10e5ff0` (`kr-ui` `sub_10e5ff0` at `engine/kr-ui/src/dom.rs:280028`)

## Worked examples: 8 downgraded rows

| Addr | New status | Body class | Evidence (`meta/verify-1to1.truth.tsv`) |
| --- | --- | --- | --- |
| `0xb3fd30` | `STUBBED` | `TRANSPILE_WITH_STUBS` | `engine/kr-net/src/auth.rs:10` (1 `xor_stub`: `sub_1728f0`), `:14` (3 dropped writes) |
| `0x83a8d0` | `STUBBED` | `TRANSPILE_WITH_STUBS` | `engine/kr-net/src/client_manager.rs:1476` (3 `xor_stubs`: `JUMPOUT`, `memcpy`, `sub_b70a60`), `:1481` (10 unrecovered variants), `:1482` (1 dropped write) |
| `0xf3aa40` | `STUBBED` | `TRANSPILE_WITH_STUBS` | `engine/kr-services/src/native_auth.rs:1982` (3 `xor_stubs`: `sub_3f795d`, `sub_eb7660`, `sub_f3646b`) |
| `0xb781b0` | `STUBBED` | `TRANSPILE_WITH_STUBS` | `engine/kr-protocol/src/read.rs:15` (1 `xor_stub`: `sub_172550`), `:18` (4 dropped writes) |
| `0xb76c10` | `STUBBED` | `TRANSPILE_WITH_STUBS` | `engine/kr-protocol/src/js.rs:49` (10 `xor_stubs`), `:53` (1 `synth_closure`: `sub_16c973`), `:59` (26 dropped writes) |
| `0x68c570` | `EMPTY` | `EMPTY` | `engine/kr-app/src/play/avatars.rs:8905` (2,130 C statements, 0 Rust statements) |
| `0x121fcd0` | `STUBBED` | `DEAD_CODE` | `engine/kr-ui/src/dom.rs:294772` (constant-folded dead branch `if (0 & 5) == 1`) |
| `0xd19efb` | `STUBBED` | `DEAD_CODE` | `engine/kr-ui/src/lib.rs:638` (5 commented-out C statements) |

## Server ledger (`kr-server` and `kr-snapshot`)

`kr-server` uses a different kind of evidence from the mechanical client transpiles: behavioral byte-diff testing against the live wire protocol and sim outputs (Subagent K reports `25/25` byte-diff harness pass, stored outside this automated C-AST checker). Because that harness is not wired into `tools/check_fidelity.rs`, `meta/server-snapshot-ledger.tsv` conservatively keeps `kr-server` at `46` `PORTED_PARTIAL`, `59` `UNMAPPED`, `0` `PORTED_1TO1` and `kr-snapshot` at `31` `UNMAPPED`.

- `kr-server` `WIRE_LEDGER.md` byte-diff `PORTED_1TO1` (9 cited routines): `0xfd60f0` (`spatial_hash_cell_bounds`), `0xff8e80` (`player_collides_world`), `0xff6c60` (`jump_heading`), `0xff7ef0` (`slide_step`), `0x1010e10` (`srm_walljump_reflect`), `0x1002680` (`weapon_fire_direction`), `0x1036050` (`set_player_loadout`), `0x10416b0` (`reset_player_ammo`), `0xb08ed0` (`percent_decode`). Note: `WIRE_LEDGER.md` table also marks `0x1036830` (`objective_pickup_ammo`) and `0x863ca0` (`S2C_OPCODE_TABLE`) as `PORTED_1TO1` despite its summary line saying `9`; and in the client transpiles (`kr-sim`/`kr-net`), all 9 cited addresses remain `STUBBED` or `PORTED_PARTIAL` (`0xff6c60` has `coverage=0.3201`).
- `kr-server` `PORTED_PARTIAL` (6 groups): `0xfe3030` (`proc_inputs_step`), `0x100aa70` (`resolve_hitscan`), `0x10566d0` (`tick_objectives`), `0x1036830` (`objective_pickup_ammo`, which IS present in `meta/ida-playable/MANIFEST.tsv`, `5,370` B in `bodies.tar.gz`), `0xb77720`/`0x863ca0` (protocol), and `replication.rs` (21/22 S2C encoders).
- `kr-server` server-only `UNMAPPED` files (5 core files + harness): `room.rs`, `scoring.rs`, `listener.rs`, `main.rs`, `lib.rs`, plus `bin/edge_harness.rs`.

## Automated `check_fidelity` gate (`meta/verify-1to1.tsv`)

`tools/verify_1to1.rs` classifies `0xa78aa0` (`engine/kr-entity/src/sys.rs:20568`, `_pc = if (0_i64 == 0_i64) { 6 } else { 8 };`) as `PORTED_1TO1` because its dead-branch check only matched `(0_i64 & `; `meta/verify-1to1.truth.tsv` catches it as `DEAD_CODE`/`STUBBED`, explaining the `4` vs `3` difference. `tools/check_fidelity.rs` fails with exit `1` if any `PORTED_1TO1` row regresses relative to `engine/manifest.lock.tsv`, if any unverified crate grows, or if any row marked `PORTED_1TO1` carries `stub_markers=[`.

| Crate | Total | PORTED_1TO1 | PORTED_PARTIAL | STUBBED | MISSING | STUB_TODO | THUNK | UNMAPPED |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `kr-ac` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-airig` | 14 | 0 | 0 | 14 | 0 | 0 | 0 | 0 |
| `kr-app` | 301 | 0 | 2 | 297 | 0 | 0 | 0 | 2 |
| `kr-assets` | 59 | 0 | 1 | 58 | 0 | 0 | 0 | 0 |
| `kr-audio` | 13 | 0 | 0 | 13 | 0 | 0 | 0 | 0 |
| `kr-clipboard` | 3 | 0 | 0 | 3 | 0 | 0 | 0 | 0 |
| `kr-connect` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-console` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-data` | 82 | 0 | 0 | 82 | 0 | 0 | 0 | 0 |
| `kr-entity` | 37 | 1 | 0 | 36 | 0 | 0 | 0 | 0 |
| `kr-hud` | 35 | 0 | 0 | 0 | 0 | 35 | 0 | 0 |
| `kr-input` | 27 | 1 | 0 | 26 | 0 | 0 | 0 | 0 |
| `kr-launcher` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-live` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-net` | 49 | 0 | 0 | 49 | 0 | 0 | 0 | 0 |
| `kr-patch` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-platform` | 48 | 0 | 0 | 48 | 0 | 0 | 0 | 0 |
| `kr-protocol` | 11 | 0 | 1 | 10 | 0 | 0 | 0 | 0 |
| `kr-render` | 265 | 0 | 6 | 126 | 0 | 131 | 0 | 2 |
| `kr-screens` | 306 | 0 | 2 | 213 | 0 | 90 | 0 | 1 |
| `kr-script` | 62 | 0 | 0 | 62 | 0 | 0 | 0 | 0 |
| `kr-server` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-services` | 399 | 1 | 1 | 397 | 0 | 0 | 0 | 0 |
| `kr-sim` | 95 | 0 | 3 | 91 | 0 | 0 | 0 | 1 |
| `kr-snapshot` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-ui` | 940 | 1 | 71 | 674 | 0 | 186 | 6 | 2 |
| `kr-uijs` | 111 | 0 | 0 | 102 | 0 | 0 | 7 | 2 |
| **Total** | **2857** | **4** | **87** | **2301** | **0** | **442** | **13** | **10** |

## Automated gate PORTED_1TO1 list (4)

| Addr | Crate | Module | Function | Rust location |
| --- | --- | --- | --- | --- |
| `0xa78aa0` | `kr-entity` | `kr_entity_sys` | `sub_a78aa0` | `engine/kr-entity/src/sys.rs:20537` |
| `0xb023e0` | `kr-input` | `kr_input_binds` | `sub_b023e0` | `engine/kr-input/src/binds.rs:29643` |
| `0xf0e0c4` | `kr-services` | `kr_services_loadout` | `sub_f0e0c4` | `engine/kr-services/src/loadout.rs:349` |
| `0x10e5ff0` | `kr-ui` | `kr_ui_dom` | `sub_10e5ff0` | `engine/kr-ui/src/dom.rs:280028` |
