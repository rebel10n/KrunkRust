# KrunkRust 1:1 fidelity ledger

Generated from `meta/verify-1to1.tsv` by `tools/check_fidelity.rs --generate`.
Only functions in the `PORTED_1TO1` list below pass literal, call, coverage, and stub/placeholder checks.

## What 1:1 means here

A mechanical Hex-Rays transpile translates C syntax into compiling Rust with placeholder callee closures (`|_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r }`), discarded tuple writes (`let _ = ((...));`), `/* unrecovered variant */` branches, empty comment-only bodies (`rust_stmts == 0`), constant-folded dead branches (`(0_i64 & ...)`), or commented-out C calls (`// function_...`, `// sub_...(...)`, `// __asm_...`, `// *(int...`). Those rows are classified `STUBBED` and rejected from `PORTED_1TO1` by `tools/verify_1to1.rs` and `tools/check_fidelity.rs`.
A row is `PORTED_1TO1` only when it contains none of those placeholder markers and matches the C body literals, calls, and >=90% statement coverage. Even that automated gate checks structural match rather than runtime equivalence: `3` of the `4` remaining `PORTED_1TO1` rows (`0xa78aa0` via `(0_i64 == 0_i64)` at `engine/kr-entity/src/sys.rs:20568`, `0xb023e0`, `0x10e5ff0`) are mechanical arithmetic, dead-branch, or `return 0_i64;` bodies, leaving only `0xf0e0c4` (`loadout.rs:349`, pure range check) as plausibly real logic and **`0` hand-verified executable 1:1 ports** confirmed against the shipped binary. Independent classification in `meta/verify-1to1.truth.tsv` (final idempotent run `2a81463`) reports `PORTED_1TO1=3`, `PORTED_PARTIAL=60`, `STUBBED=2325` (`1395 TRANSPILE_WITH_STUBS` + `930 DEAD_CODE`), `EMPTY=4` (`0x68c570`, `0x71c020`, `0xf65920`, `0xdaacbb`, folded into `STUBBED` below), `STUB_TODO=442`, `THUNK=13`, `UNMAPPED=10`, with `xor_stubs=37119`, `dropped_writes=72737`, `unrecovered=5988`, `dead_branches=9636`, and `commented_c=57135`. In-house `kr-server` (`46` `PORTED_PARTIAL`, `59` `UNMAPPED`) and `kr-snapshot` (`31` `UNMAPPED`) routines are tracked in `meta/server-snapshot-ledger.tsv` (`PORTED_1TO1 = 0`).

## Per-crate summary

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

## Confirmed PORTED_1TO1 functions (4)

| Addr | Crate | Module | Function | Rust location |
| --- | --- | --- | --- | --- |
| `0xa78aa0` | `kr-entity` | `kr_entity_sys` | `sub_a78aa0` | `engine/kr-entity/src/sys.rs:20537` |
| `0xb023e0` | `kr-input` | `kr_input_binds` | `sub_b023e0` | `engine/kr-input/src/binds.rs:29643` |
| `0xf0e0c4` | `kr-services` | `kr_services_loadout` | `sub_f0e0c4` | `engine/kr-services/src/loadout.rs:349` |
| `0x10e5ff0` | `kr-ui` | `kr_ui_dom` | `sub_10e5ff0` | `engine/kr-ui/src/dom.rs:280028` |
