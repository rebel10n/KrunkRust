# Krunker beta workspace dependency graph

RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE.

Inferred from binary crate linkage across the Linux ELF, Windows PE, macOS Mach-O, launcher, and WASM (`kr_ac_bg`) artifacts, plus module layering evidence in `/home/dev/src/krunker-beta/decompile/src/PROTOCOLS.md` and `PANICS.md`.

## Layering

- **Layer 0 (foundational / leaf crates)**: `kr-platform`, `kr-clipboard`, `kr-protocol`, `kr-data`, `kr-entity`, `kr-input`, `kr-uijs`, `kr-airig`, `kr-script`.
- **Layer 1 (core subsystems)**:
  - `kr-assets` -> `kr-data`, `kr-platform` (model/image/zip loaders, manifest, cache)
  - `kr-net` -> `kr-protocol`, `kr-platform` (HTTP, WebSocket, ALTCHA, auth, matchmaker)
  - `kr-ui` -> `kr-uijs`, `kr-platform` (retained DOM, CSS, layout, paint, text, fonts, icons)
  - `kr-audio` -> `kr-assets`, `kr-platform` (audio engine, binaural, output, voice)
  - `kr-render` -> `kr-assets`, `kr-data`, `kr-entity` (wgpu renderer, scene, models, particles, post, vshadow, shader graph)
  - `kr-sim` -> `kr-data`, `kr-entity`, `kr-protocol`, `kr-script` (game simulation, world, map, terrain, triggers, AI)
- **Layer 2 (high-level services and UI)**:
  - `kr-services` -> `kr-net`, `kr-protocol`, `kr-data`, `kr-platform` (account, shop, battlepass, social, matchmaking flows)
  - `kr-hud` -> `kr-ui`, `kr-render`, `kr-data`, `kr-sim` (in-game HUD, chat, reticles, scoreboard, overlay)
  - `kr-screens` -> `kr-ui`, `kr-uijs`, `kr-services`, `kr-data`, `kr-assets`, `kr-render` (menu, store, progression, social, end screen)
- **Layer 3 (application root)**:
  - `kr-app` -> all 18 other native client crates (`kr-airig`, `kr-assets`, `kr-audio`, `kr-clipboard`, `kr-data`, `kr-entity`, `kr-hud`, `kr-input`, `kr-net`, `kr-platform`, `kr-protocol`, `kr-render`, `kr-screens`, `kr-script`, `kr-services`, `kr-sim`, `kr-ui`, `kr-uijs`).
- **Standalone targets**:
  - `kr-launcher`: standalone native launcher binary (`linux-x64-launcher`, `windows-x64-launcher.exe`, `macos-arm64-launcher`, `macos-x64-launcher`). Note: `linux-x64-launcher` also links `kr-clipboard` in the shipped ELF; kept standalone in the skeleton per workspace spec.
  - `kr-ac`: standalone WASM-only anti-cheat crate (`crate-type = ["cdylib"]`, shipped as `kr_ac_bg-*.wasm`).

## Adjacency table

| Crate | Crate Type | Direct Workspace Dependencies |
| --- | --- | --- |
| `kr-ac` | cdylib (wasm-only) | (none) |
| `kr-airig` | rlib | (none) |
| `kr-app` | lib + bin | `kr-airig`, `kr-assets`, `kr-audio`, `kr-clipboard`, `kr-data`, `kr-entity`, `kr-hud`, `kr-input`, `kr-net`, `kr-platform`, `kr-protocol`, `kr-render`, `kr-screens`, `kr-script`, `kr-services`, `kr-sim`, `kr-ui`, `kr-uijs` |
| `kr-assets` | rlib | `kr-data`, `kr-platform` |
| `kr-audio` | rlib | `kr-assets`, `kr-platform` |
| `kr-clipboard` | rlib | (none) |
| `kr-data` | rlib | (none) |
| `kr-entity` | rlib | (none) |
| `kr-hud` | rlib | `kr-data`, `kr-render`, `kr-sim`, `kr-ui` |
| `kr-input` | rlib | (none) |
| `kr-launcher` | rlib | (none) |
| `kr-net` | rlib | `kr-platform`, `kr-protocol` |
| `kr-platform` | rlib | (none) |
| `kr-protocol` | rlib | (none) |
| `kr-render` | rlib | `kr-assets`, `kr-data`, `kr-entity` |
| `kr-screens` | rlib | `kr-assets`, `kr-data`, `kr-render`, `kr-services`, `kr-ui`, `kr-uijs` |
| `kr-script` | rlib | (none) |
| `kr-services` | rlib | `kr-data`, `kr-net`, `kr-platform`, `kr-protocol` |
| `kr-sim` | rlib | `kr-data`, `kr-entity`, `kr-protocol`, `kr-script` |
| `kr-ui` | rlib | `kr-platform`, `kr-uijs` |
| `kr-uijs` | rlib | (none) |

## Binary-exclusive modules

- Linux client only vs Windows client (1): `crates/kr-app/src/play/vdec/linux.rs`
- Windows client only vs Linux client (1): `crates/kr-platform/src/locale.rs`
- macOS client only vs Linux/Windows client (2): `crates/kr-app/src/play/vdec/mac.rs`, `crates/kr-app/src/rawmouse.rs`
- Launcher only (14 files): `crates/kr-launcher/src/*.rs` (`install.rs` is Windows-launcher only)
- WASM only (1 file): `crates/kr-ac/src/lib.rs`
