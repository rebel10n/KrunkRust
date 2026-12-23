# Unverified engine crates

Every crate listed below still has functions that are not `PORTED_1TO1`.
`tools/check_fidelity.rs` reads the `Unverified` and `Untracked_sub` baseline columns from this file and exits `1` if any crate grows.

| Crate | Total | PORTED_1TO1 | Unverified | Untracked_sub | PORTED_PARTIAL | STUBBED | MISSING | STUB_TODO | THUNK | UNMAPPED |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `kr-airig` | 14 | 0 | 14 | 0 | 0 | 14 | 0 | 0 | 0 | 0 |
| `kr-app` | 303 | 0 | 303 | 3 | 4 | 297 | 0 | 0 | 0 | 2 |
| `kr-assets` | 59 | 0 | 59 | 0 | 1 | 58 | 0 | 0 | 0 | 0 |
| `kr-audio` | 13 | 0 | 13 | 0 | 0 | 13 | 0 | 0 | 0 | 0 |
| `kr-clipboard` | 3 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | 0 |
| `kr-data` | 82 | 0 | 82 | 0 | 0 | 82 | 0 | 0 | 0 | 0 |
| `kr-entity` | 37 | 1 | 36 | 0 | 0 | 36 | 0 | 0 | 0 | 0 |
| `kr-hud` | 35 | 0 | 35 | 0 | 0 | 0 | 0 | 35 | 0 | 0 |
| `kr-input` | 27 | 1 | 26 | 0 | 0 | 26 | 0 | 0 | 0 | 0 |
| `kr-net` | 49 | 0 | 49 | 0 | 0 | 49 | 0 | 0 | 0 | 0 |
| `kr-platform` | 48 | 0 | 48 | 0 | 0 | 48 | 0 | 0 | 0 | 0 |
| `kr-protocol` | 11 | 0 | 11 | 0 | 1 | 10 | 0 | 0 | 0 | 0 |
| `kr-render` | 265 | 0 | 265 | 0 | 6 | 126 | 0 | 131 | 0 | 2 |
| `kr-screens` | 306 | 0 | 306 | 0 | 2 | 213 | 0 | 90 | 0 | 1 |
| `kr-script` | 62 | 0 | 62 | 0 | 0 | 62 | 0 | 0 | 0 | 0 |
| `kr-services` | 399 | 1 | 398 | 0 | 1 | 397 | 0 | 0 | 0 | 0 |
| `kr-sim` | 95 | 0 | 95 | 0 | 3 | 91 | 0 | 0 | 0 | 1 |
| `kr-ui` | 940 | 1 | 939 | 0 | 58 | 688 | 0 | 185 | 6 | 2 |
| `kr-uijs` | 111 | 0 | 111 | 0 | 0 | 102 | 0 | 0 | 7 | 2 |
