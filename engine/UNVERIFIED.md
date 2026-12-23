# Unverified engine crates

Every crate listed below still has functions that are not `PORTED_1TO1`.
`tools/check_fidelity.rs` reads the `Unverified` and `Untracked_sub` baseline columns from this file and exits `1` if any crate grows.

| Crate | Total | PORTED_1TO1 | Unverified | Untracked_sub | PORTED_PARTIAL | MISSING | STUB_TODO | THUNK | UNMAPPED |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `kr-airig` | 14 | 0 | 14 | 0 | 14 | 0 | 0 | 0 | 0 |
| `kr-app` | 301 | 0 | 301 | 3 | 295 | 4 | 0 | 0 | 2 |
| `kr-assets` | 59 | 0 | 59 | 0 | 59 | 0 | 0 | 0 | 0 |
| `kr-audio` | 13 | 0 | 13 | 0 | 13 | 0 | 0 | 0 | 0 |
| `kr-clipboard` | 3 | 0 | 3 | 0 | 3 | 0 | 0 | 0 | 0 |
| `kr-data` | 82 | 0 | 82 | 0 | 82 | 0 | 0 | 0 | 0 |
| `kr-entity` | 37 | 0 | 37 | 0 | 37 | 0 | 0 | 0 | 0 |
| `kr-hud` | 35 | 0 | 35 | 0 | 0 | 0 | 35 | 0 | 0 |
| `kr-input` | 27 | 0 | 27 | 0 | 27 | 0 | 0 | 0 | 0 |
| `kr-net` | 49 | 0 | 49 | 0 | 49 | 0 | 0 | 0 | 0 |
| `kr-platform` | 48 | 0 | 48 | 0 | 48 | 0 | 0 | 0 | 0 |
| `kr-protocol` | 11 | 0 | 11 | 0 | 11 | 0 | 0 | 0 | 0 |
| `kr-render` | 265 | 0 | 265 | 0 | 102 | 0 | 161 | 0 | 2 |
| `kr-screens` | 306 | 0 | 306 | 0 | 215 | 0 | 90 | 0 | 1 |
| `kr-script` | 62 | 0 | 62 | 0 | 62 | 0 | 0 | 0 | 0 |
| `kr-services` | 399 | 4 | 395 | 0 | 395 | 0 | 0 | 0 | 0 |
| `kr-sim` | 95 | 0 | 95 | 0 | 91 | 3 | 0 | 0 | 1 |
| `kr-ui` | 940 | 2 | 938 | 0 | 744 | 0 | 186 | 6 | 2 |
| `kr-uijs` | 111 | 0 | 111 | 0 | 102 | 0 | 0 | 7 | 2 |
