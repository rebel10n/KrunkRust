# KrunkRust 1:1 fidelity ledger

Generated from `meta/verify-1to1.tsv` by `tools/check_fidelity.rs --generate`.
Only functions in the `PORTED_1TO1` list below are confirmed 1:1 engine ports.

## Per-crate summary

| Crate | Total | PORTED_1TO1 | PORTED_PARTIAL | MISSING | STUB_TODO | THUNK | UNMAPPED |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `kr-ac` | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-airig` | 14 | 0 | 14 | 0 | 0 | 0 | 0 |
| `kr-app` | 301 | 0 | 295 | 4 | 0 | 0 | 2 |
| `kr-assets` | 59 | 0 | 59 | 0 | 0 | 0 | 0 |
| `kr-audio` | 13 | 0 | 13 | 0 | 0 | 0 | 0 |
| `kr-clipboard` | 3 | 0 | 3 | 0 | 0 | 0 | 0 |
| `kr-data` | 82 | 0 | 82 | 0 | 0 | 0 | 0 |
| `kr-entity` | 37 | 0 | 37 | 0 | 0 | 0 | 0 |
| `kr-hud` | 35 | 0 | 0 | 0 | 35 | 0 | 0 |
| `kr-input` | 27 | 0 | 27 | 0 | 0 | 0 | 0 |
| `kr-launcher` | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kr-net` | 49 | 0 | 49 | 0 | 0 | 0 | 0 |
| `kr-platform` | 48 | 0 | 48 | 0 | 0 | 0 | 0 |
| `kr-protocol` | 11 | 0 | 11 | 0 | 0 | 0 | 0 |
| `kr-render` | 265 | 0 | 102 | 0 | 161 | 0 | 2 |
| `kr-screens` | 306 | 0 | 215 | 0 | 90 | 0 | 1 |
| `kr-script` | 62 | 0 | 62 | 0 | 0 | 0 | 0 |
| `kr-services` | 399 | 4 | 395 | 0 | 0 | 0 | 0 |
| `kr-sim` | 95 | 0 | 91 | 3 | 0 | 0 | 1 |
| `kr-ui` | 940 | 2 | 744 | 0 | 186 | 6 | 2 |
| `kr-uijs` | 111 | 0 | 102 | 0 | 0 | 7 | 2 |
| **Total** | **2857** | **6** | **2349** | **7** | **472** | **13** | **10** |

## Confirmed PORTED_1TO1 functions (6)

| Addr | Crate | Module | Function | Rust location |
| --- | --- | --- | --- | --- |
| `0xebaf4f` | `kr-services` | `kr_services_rt` | `sub_ebaf4f` | `engine/kr-services/src/rt.rs:22154` |
| `0xeca3c1` | `kr-services` | `kr_services_rt` | `sub_eca3c1` | `engine/kr-services/src/rt.rs:22798` |
| `0xee3b69` | `kr-services` | `kr_services_rt` | `sub_ee3b69` | `engine/kr-services/src/rt.rs:25383` |
| `0xf0e0c4` | `kr-services` | `kr_services_loadout` | `sub_f0e0c4` | `engine/kr-services/src/loadout.rs:189` |
| `0x10e5ff0` | `kr-ui` | `kr_ui_dom` | `sub_10e5ff0` | `engine/kr-ui/src/dom.rs:280028` |
| `0x131f7a0` | `kr-ui` | `kr_ui_builder` | `sub_131f7a0` | `engine/kr-ui/src/builder.rs:60130` |
