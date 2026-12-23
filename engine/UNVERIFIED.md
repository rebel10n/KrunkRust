# Unverified engine crates

Every crate listed below still has functions that are not `PORTED_1TO1`.
`tools/check_fidelity.rs` reads the `Unverified` and `Untracked_sub` baseline columns from this file and exits `1` if any crate grows.

| Crate | Total | PORTED_1TO1 | Unverified | Untracked_sub | PORTED_PARTIAL | MISSING | STUB_TODO | THUNK | UNMAPPED |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `kr-airig` | 14 | 9 | 5 | 0 | 5 | 0 | 0 | 0 | 0 |
| `kr-app` | 301 | 176 | 125 | 3 | 123 | 0 | 0 | 0 | 2 |
| `kr-assets` | 59 | 18 | 41 | 0 | 41 | 0 | 0 | 0 | 0 |
| `kr-audio` | 13 | 1 | 12 | 0 | 12 | 0 | 0 | 0 | 0 |
| `kr-clipboard` | 3 | 0 | 3 | 0 | 3 | 0 | 0 | 0 | 0 |
| `kr-data` | 82 | 15 | 67 | 0 | 67 | 0 | 0 | 0 | 0 |
| `kr-entity` | 37 | 11 | 26 | 0 | 26 | 0 | 0 | 0 | 0 |
| `kr-hud` | 35 | 0 | 35 | 0 | 0 | 0 | 35 | 0 | 0 |
| `kr-input` | 27 | 10 | 17 | 0 | 17 | 0 | 0 | 0 | 0 |
| `kr-net` | 49 | 29 | 20 | 0 | 20 | 0 | 0 | 0 | 0 |
| `kr-platform` | 48 | 16 | 32 | 0 | 32 | 0 | 0 | 0 | 0 |
| `kr-protocol` | 11 | 6 | 5 | 0 | 5 | 0 | 0 | 0 | 0 |
| `kr-render` | 265 | 8 | 257 | 0 | 124 | 0 | 131 | 0 | 2 |
| `kr-screens` | 306 | 0 | 306 | 0 | 215 | 0 | 90 | 0 | 1 |
| `kr-script` | 62 | 24 | 38 | 0 | 38 | 0 | 0 | 0 | 0 |
| `kr-services` | 399 | 137 | 262 | 0 | 262 | 0 | 0 | 0 | 0 |
| `kr-sim` | 95 | 26 | 69 | 0 | 68 | 0 | 0 | 0 | 1 |
| `kr-ui` | 940 | 2 | 938 | 0 | 744 | 0 | 186 | 6 | 2 |
| `kr-uijs` | 111 | 33 | 78 | 0 | 69 | 0 | 0 | 7 | 2 |
