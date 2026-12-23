# KrunkRust 1:1 fidelity ledger

Generated from `meta/verify-1to1.truth.tsv` (honest body classification, commit `5be1085`) and `meta/verify-1to1.tsv` (automated gate) by `tools/check_fidelity.rs --generate`.
Only full-function ports passing literal, call, coverage, stub/placeholder, pointer-deref, lookup-table, and statement-ratio checks qualify as `PORTED_1TO1`.

## What 1:1 means here

A mechanical Hex-Rays transpile is not a port. Translating C syntax into compiling Rust with placeholder callee closures (`|_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r }`), discarded tuple writes (`let _ = ((...));`), `/* unrecovered variant */` branches, empty comment-only bodies (`rust_stmts == 0`), constant-folded dead branches (`(0_i64 & ...)`, `(0_i64 == 0_i64)`), commented-out C calls (`// function_...`, `// sub_...(...)`, `// __asm_...`, `// *(int...`), stripped pointer dereferences, dropped `.rodata` lookup tables replaced with `0_i64`, or partial sub-expression extracts (`rust_stmts / c_stmts < 0.50`) produces `STUBBED`, `EMPTY`, or `PORTED_PARTIAL`, never `PORTED_1TO1`. In the client transpiles under `engine/`, **`PORTED_1TO1 = 0` of `2,857`**.

## Per-crate honest summary (`meta/verify-1to1.truth.tsv`)

**0 of 19 client crates are 100% honest 1:1.** Only 0 crates contain any `PORTED_1TO1` row in `meta/verify-1to1.truth.tsv`: .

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
| `kr-input` | 27 | 0 | 0 | 27 | 0 | 0 | 0 | 0 |
| `kr-net` | 49 | 0 | 0 | 49 | 0 | 0 | 0 | 0 |
| `kr-platform` | 48 | 0 | 0 | 48 | 0 | 0 | 0 | 0 |
| `kr-protocol` | 11 | 0 | 1 | 10 | 0 | 0 | 0 | 0 |
| `kr-render` | 265 | 0 | 4 | 127 | 1 | 131 | 0 | 2 |
| `kr-screens` | 306 | 0 | 2 | 213 | 0 | 90 | 0 | 1 |
| `kr-script` | 62 | 0 | 0 | 62 | 0 | 0 | 0 | 0 |
| `kr-services` | 399 | 0 | 1 | 398 | 0 | 0 | 0 | 0 |
| `kr-sim` | 95 | 0 | 5 | 88 | 1 | 0 | 0 | 1 |
| `kr-ui` | 940 | 0 | 33 | 712 | 1 | 186 | 6 | 2 |
| `kr-uijs` | 111 | 0 | 0 | 102 | 0 | 0 | 7 | 2 |
| **Total** | **2857** | **0** | **53** | **2335** | **4** | **442** | **13** | **10** |

Body classes (`meta/verify-1to1.truth.tsv`): `TRANSPILE_WITH_STUBS=2114`, `DEAD_CODE=221`, `EMPTY=446`, `REAL_PORT=53`, `THUNK=13`, `NOT_PRESENT=10`.
Ledger-indexed markers: `xor_stubs=37119`, `dropped_writes=72737`, `unrecovered=5988`, `dead_branches=9636`, `commented_c=57135`. Repo-wide greps of `engine/`: `37,124` `_r ^= v` hits across `179` files and `59,140` `let _ = ((` hits across `180` files.

Worst offenders: `kr-ui` (940 total, 712 `STUBBED`, 186 `STUB_TODO`, 33 `PORTED_PARTIAL`, 0 `PORTED_1TO1`), `kr-screens` (306 total, 213 `STUBBED`, 90 `STUB_TODO`, 2 `PORTED_PARTIAL`, 0 `PORTED_1TO1`), `kr-render` (265 total, 127 `STUBBED`, 131 `STUB_TODO`, 4 `PORTED_PARTIAL`, 0 `PORTED_1TO1`), `kr-hud` (35 total, all 35 `STUB_TODO`), `kr-app` (301 total, 292 `STUBBED`, 6 `PORTED_PARTIAL`, 1 `EMPTY`, 0 `PORTED_1TO1`), `kr-net` (49 total, all 49 `STUBBED`), `kr-data` (82 total, all 82 `STUBBED`), `kr-services` (399 total, 398 `STUBBED`, 1 `PORTED_PARTIAL`, 0 `PORTED_1TO1`).

Surviving `PORTED_1TO1` rows in `meta/verify-1to1.truth.tsv` (0):
- None (`0 / 2857`). The final 3 rows that survived round 1 were disproved in round 2:
  - `0xb023e0` (`kr-input`, `engine/kr-input/src/binds.rs:29643`): `stripped_ptr_deref(c_derefs=48)` (pointer derefs stripped to integer arithmetic).
  - `0xf0e0c4` (`kr-services`, `engine/kr-services/src/loadout.rs:349`): `dropped_lookup_table(byte_2E8C7A0)` (`.rodata` table replaced with `0_i64`).
  - `0x10e5ff0` (`kr-ui`, `engine/kr-ui/src/dom.rs:280028`): `dropped_lookup_table(byte_2E8CAE0)` (table lookup replaced with `return 0_i64;`).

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

`kr-server` uses behavioral byte-diff testing against the live wire protocol and sim outputs rather than the mechanical C-to-Rust transpiles under `engine/`. In the round-2 full-function audit, a row qualifies as `PORTED_1TO1` only when the Rust body covers the whole C function, not a sub-expression extract. Applying that rule to the 9 previously claimed `kr-server` `PORTED_1TO1` routines yields **2 `PORTED_1TO1`**, **44 `PORTED_PARTIAL`**, and **59 `UNMAPPED`** in `meta/server-snapshot-ledger.tsv` (plus `kr-snapshot`: **31 `UNMAPPED`**).

- Genuine full-function `PORTED_1TO1` (2/9):
  - `0xb08ed0` `percent_decode` (`engine/kr-server/src/protocol.rs:274`, 30 LOC vs 205-line IDA body, 4,808 B; client row `STUBBED`).
  - `0xff8e80` `player_collides_world` (`engine/kr-server/src/sim.rs:379`, 46 LOC vs 108-line IDA body, 3,092 B; client row `PORTED_PARTIAL` 0.4340).
- Downgraded to `PORTED_PARTIAL` (7/9 partial sub-expression extracts):
  - `0x1002680` `weapon_fire_direction` (`sim.rs:507`, 10 LOC vs 3,489-line / 20,228 B IDA function, lines 1700-1701 only).
  - `0xff6c60` `jump_heading` (`sim.rs:426`, 7 LOC vs 868-line IDA function, line 538 only).
  - `0xff7ef0` `slide_step` (`sim.rs:433`, 22 LOC vs 805-line IDA function).
  - `0xfd60f0` `spatial_hash_cell_bounds` (`sim.rs:357`, 21 LOC vs 339-line IDA function).
  - `0x1010e10` `srm_walljump_reflect` (`sim.rs:455`, 51 LOC vs 224-line IDA function).
  - `0x1036050` `set_player_loadout` (`sim.rs:636`, 35 LOC vs 298-line IDA function, omits skin/perk/class/custom-loadout fields).
  - `0x10416b0` `reset_player_ammo` (`sim.rs:672`, 33 LOC vs 164-line IDA function).
- Additional `kr-server` `PORTED_PARTIAL` groups: `0xfe3030` (`proc_inputs_step`), `0x100aa70` (`resolve_hitscan`), `0x10566d0` (`tick_objectives`), `0x1036830` (`objective_pickup_ammo`, present in `meta/ida-playable/MANIFEST.tsv`, 5,370 B in `bodies.tar.gz`), `0xb77720`/`0x863ca0` (protocol), and `replication.rs` (21/22 S2C encoders).
- `kr-server` server-only `UNMAPPED` files: `room.rs`, `scoring.rs`, `listener.rs`, `main.rs`, `lib.rs`, plus `bin/edge_harness.rs`.
- Latest wire ledger and round-7 audit status (in `/home/dev/src/krunker-rs/crates/kr-server/WIRE_LEDGER.md`, awaiting fold into `engine/kr-server`): `2` `PORTED_1TO1` (`0xb08ed0` `percent_decode`, `0xff8e80` `player_collides_world`), `15` `PORTED_PARTIAL`, `6` file-groups `UNMAPPED`, **`23/23` S2C encoders byte-exact**. Verified across **`41/41`** harness checks, **`13/13`** `kr-server` tests, and **`19/19`** `kr-connect` tests; cleared to ship by the 7-round adversarial wire audit (client tree counts remain unchanged at `PORTED_1TO1 = 0` of `2,857`, `2,335 STUBBED`).

## Automated `check_fidelity` gate (`meta/verify-1to1.tsv`)

`tools/verify_1to1.rs` still reports `4` `PORTED_1TO1` rows because its regex-level stub check does not yet detect `(0_i64 == 0_i64)` (`0xa78aa0`), stripped pointer dereferences (`0xb023e0`), or dropped `.rodata` tables (`0xf0e0c4`, `0x10e5ff0`); `meta/verify-1to1.truth.tsv` catches all 4 (`PORTED_1TO1 = 0`). `tools/check_fidelity.rs` fails with exit `1` if any `PORTED_1TO1` row regresses relative to `engine/manifest.lock.tsv`, if any unverified crate grows, or if any row marked `PORTED_1TO1` carries `stub_markers=[`.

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
