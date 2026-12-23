# Client-side rendering lag: upstream findings

This document summarizes client-side WebGL2 initialization stalls and steady-state frame costs observed against `kr-server` (commit `3b20001`, live PID `1473358`, `wss://coordinator.krunk.io/ws`). None of the four costs below are controlled by server packets or server-side culling.

## Artifacts and renderer

| Item | Value |
| --- | --- |
| Client WASM | `kr_app_bg-7257fffe446c.wasm` (22,238,225 B, sha256 `7257fffe446c309aec755f6a0b7140270edbcecad66cfdd548187886a03cdda0`) |
| Client JS glue | `kr_app-879287533908.js` (146,773 B, sha256 `879287533908e73a5c2859cac6f63fe2ba1cd41f8ed164c9b5b13256cdc85982`) |
| WebGL2 cache shim | `glcache-3053c1718a54.js` (27,745 B, sha256 `3053c1718a54b1e102f3299b6016c67c98e499ac86859c438229cfe041bb4a4f`) |
| Renderer | ANGLE Vulkan 1.3.0 SwiftShader Device (Subzero), software rendering, no hardware GPU path |
| Test map | Burg (`map_index = 0`, 370 objects, 1,594 render items generated client-side in 83.1 ms) |

## Measured baseline

| Cost item | Measured value | Where it occurs | Primary knob or call site |
| --- | --- | --- | --- |
| 1. WebGL2 world program link | 3,607 ms to 9.6 s | World load behind loading view | `world programs linked behind the loading view in `, `io_class_preview (cap reached, the rest links in game)` |
| 2. Static shadow map bake | 2,855 ms (warm), 18,472 ms (loaded) | Initial world load / shadow build | `toggleShadowMap`, `toggleShadQual`, `highResShad`, `toggleShadowAuto`, settings `shadows`, `softShad`, `highResShad`, `shadowsDynamic` |
| 3. `ReadPixels` init stall | Console stall `"GPU stall due to ReadPixels"` | Init path | `__wbg_readPixels_31e44e70558ac590`, `__wbg_readPixels_3321086a7818a739`, `__wbg_readPixels_eb030cd9976eeca5` via `glcache-3053c1718a54.js` |
| 4. Steady-state render loop (12 s browser sample, Match Proof) | 3.42 FPS mean, `frame_ms` mean 315.64 (p50 333.3, p95 383.3, worst 383.3), `sim_ms` 0.39, `prep_ms` 3.67, `submit_ms` 1.82, 35 draw calls, 34,775 tris; facing a nearby crate: 12.5 to 15.1 FPS (`frame_ms` 51.9 to 89.5) | In-world browser view on SwiftShader (vs 58.03 FPS mean, p95 16.8 ms in lobby) | Client draw batching, frustum/occlusion culling, shadow pass, software renderer resolution scale |
| 4b. Earlier worker-loop sample | 27 to 28 FPS (`frame_ms` 33.8 to 43.6), `sim_ms` 0.0 to 3.2, `prep_ms` 0.4 to 8.0, `submit_ms` 7.8, 68 draw calls, 44,857 tris | In-world worker loop on SwiftShader | Same as item 4 |

## Why `kr-server` cannot fix these costs

`kr-server` does not stream world geometry, render items, shadow flags, or readback hints. In `engine/kr-server/src/replication.rs`, `encode_init_load_round_teams` sends only `map_index = 0`, `custom_map = Nil`, `map_hash = ""`, `args[11] = {"gor": 1}`, and `args[12] = {"snf": 20, "tf": 20, "sf": 20}`. The client generates Burg's 370 objects and 1,594 render items locally from its bundled stock map. Because the server sends no scene geometry, server-side culling cannot reduce the 370 objects or 1,594 render items. Reducing them requires either client-side culling and batching or changing the protocol and client so the server streams room-scoped geometry.

Note on server bandwidth: Commit `5a4d7bb` updates `ReplicationTracker::select_delta` in `engine/kr-server/src/replication.rs` so unchanged players are omitted from `"k"` between 1 Hz keyframes (while still sending 16 B empty `"k"` frames so `Game.servTim` advances at 20 Hz). That trims per-tick replication bandwidth at higher player counts, not client render time (measured `"k"` size at 1 to 2 players was already 30 to 63 B).

## Detailed breakdown and requested client changes

### 1. WebGL2 world program link (3,607 ms to 9.6 s)

- Evidence: The served WASM contains `"world programs linked behind the loading view in "` and `"io_class_preview (cap reached, the rest links in game)"`. Live browser captures logged the world program link completing in 3,607 ms (Match Proof run) to 3,949 ms unloaded, and up to 9.6 s under load.
- Cause: Upfront shader compilation and program linking for world materials run synchronously on SwiftShader during world transition, before gameplay starts.
- Requested change:
  - Defer or cap non-visible material variants (mirroring the existing `io_class_preview` cap), or pre-compile shared uber-shaders with `KHR_parallel_shader_compile` when available so linking does not stall the worker for 3.6 to 9.6 s.
  - Provide a client setting or query/runtime flag to reduce shader permutation count on software renderers (detected via `WEBGL_debug_renderer_info` matching `SwiftShader`).
- Expected gain: Collapses first-load transition stall from 3.6 to 9.6 s to the subset needed for the active spawn view and spreads remaining links across frames.

### 2. Static shadow map bake (2,855 ms warm, 18,472 ms loaded)

- Evidence: The served WASM contains `"kr-shadow sky light map"`, the command knobs `toggleShadowMap`, `toggleShadQual`, `highResShad`, `toggleShadowAuto`, and settings `shadows`, `softShad`, `highResShad`, and `shadowsDynamic`. No server packet carries any shadow flag. Measured bake times are 2,855 ms warm and 18,472 ms on a loaded run.
- Cause: The client bakes static shadow and sky-light maps on load with default shadow settings, even when running on a CPU rasterizer (SwiftShader).
- Requested change:
  - Default `toggleShadowMap` off (and disable `highResShad`, `softShad`, and `shadowsDynamic`) when running on SwiftShader or below a GPU/frame-time threshold, or let `toggleShadowAuto` drop shadow resolution/bake before entering the first match.
  - Alternatively, expose URL/boot config overrides for `toggleShadowMap`, `toggleShadQual`, `highResShad`, `softShad`, and `shadowsDynamic` so automated or low-spec browser sessions can skip the bake cleanly.
- Expected gain: Removes 2.86 s (warm) to 18.47 s (loaded) from initial world load and removes ongoing shadow-map rasterization cost per frame.

### 3. `ReadPixels` init stall

- Evidence: `kr_app-879287533908.js` imports three `readPixels` entry points: `__wbg_readPixels_31e44e70558ac590`, `__wbg_readPixels_3321086a7818a739`, and `__wbg_readPixels_eb030cd9976eeca5`. The WASM contains `readPixels`. `glcache-3053c1718a54.js` intercepts `readPixels` and `readBuffer` to flush `PIXEL_PACK_BUFFER` (`0x88eb`) and the read framebuffer binding before calling the underlying WebGL2 method. Browser logs report `"GPU stall due to ReadPixels"` during init. No server frame requests a pixel readback.
- Cause: Synchronous GPU-to-CPU readback inside the init path forces a full pipeline flush in Chromium/ANGLE SwiftShader.
- Requested change:
  - Identify and remove or defer synchronous `readPixels` calls during init, or use asynchronous `PIXEL_PACK_BUFFER` plus `fenceSync` polling so the pipeline never blocks inside init.
  - Gate any feature-detection or calibration readback behind an opt-in flag when running on software WebGL2.
- Expected gain: Eliminates the synchronous init pipeline flush and the `"GPU stall due to ReadPixels"` warning.

### 4. Steady-state frame cost (3.42 FPS full view, 12.5 to 15.1 FPS near wall, 27 to 28 FPS worker loop)

- Evidence: Lobby renders at 58.03 FPS mean (p95 16.8 ms), so the worker frame loop itself is not capped. In the 12 s Match Proof in-world sample on SwiftShader, the browser rendered 3.42 FPS mean with `frame_ms` mean 315.64 (p50 333.3, p95 383.3, worst 383.3), while `sim_ms_mean` was 0.39, `prep_ms_mean` 3.67, `submit_ms_mean` 1.82, `draw_calls_mean` 35, and `tris_mean` 34,775. Facing a nearby crate cut frame time to 51.9 to 89.5 ms (12.5 to 15.1 FPS). An earlier worker-loop sample measured 27 to 28 FPS (33.8 to 43.6 ms/frame, `sim_ms` 0.0 to 3.2, `prep_ms` 0.4 to 8.0, `submit_ms` 7.8, 68 draw calls, 44,857 tris).
- Cause: Over 300 ms of the 315.64 ms browser frame sits in software rasterization and compositing outside `sim_ms` (0.39 ms), `prep_ms` (3.67 ms), and `submit_ms` (1.82 ms). Turning toward a nearby crate cuts overdraw and immediately quadruples FPS (3.42 to 12.5-15.1 FPS).
- Requested change:
  - Apply client-side frustum/room occlusion culling and static geometry batching so Burg submits fewer draw calls and triangles per frame across open sightlines.
  - Drop dynamic shadows and lower internal render resolution scale when frame time exceeds 16.7 ms on software renderers (via `toggleShadowAuto`, `shadows`, `softShad`, and resolution scale).
- Expected gain: Reduces software rasterization overdraw and compositing time toward the near-wall (12.5 to 15.1 FPS) and lobby (58.03 FPS mean, p95 16.8 ms) baselines.

## Ad-stack A/B delta and site-served graphics config audit (2026-12-23)

Measured on `https://rust.krunk.io/?game=SSS:fyz64` in headless Chromium 1243 (ANGLE Vulkan SwiftShader, 1280x800, 12 s `requestAnimationFrame` sample after `world programs linked` + 2 s settle).

| Metric | Run A: Normal (RevIQ + demo iframes) | Run B: Ad hosts blocked in browser | Delta |
| --- | --- | --- | --- |
| Total requests (CDP) | 169 | 105 | -64 (-37.9%) |
| Total transferred bytes (CDP `encodedDataLength`) | 2,775,432 B | 2,155,484 B | -619,948 B (-22.3%) |
| Ad-stack requests | 58 | 0 | -58 (-100%) |
| Ad-stack bytes | 1,451,923 B | 0 B | -1,451,923 B (-100%) |
| Visible demo iframes | 3 | 0 | -3 |
| HTTP 404s | 0 | 0 | 0 |
| Cold-load long tasks | 14 tasks / 1,358 ms | 2 tasks / 156 ms | -12 tasks / -1,202 ms (-88.5%) |
| Sample-window long tasks (12 s) | 1 task / 147 ms | 0 tasks / 0 ms | -1 task / -147 ms |
| World programs link | 3,370 ms | 3,431 ms | +61 ms (noise) |
| Static shadow map complete | 3,315 ms | 3,390 ms | +75 ms (noise) |
| Main-thread rAF mean (p50 / p95 / worst) | 1.82 FPS, 550.78 ms (16.8 / 1,933.3 / 2,549.8) | 1.75 FPS, 572.82 ms (16.7 / 2,299.8 / 2,366.6) | -0.07 FPS (noise) |

### Conclusion

- Neutralizing RevIQ demo iframes removes 58 ad requests, 1,451,923 B of ad traffic, 3 visible compositor iframes, the `api.rlcdn.com` CORS error, and 1,202 ms (88.5%) of cold-load main-thread long-task blocking.
- It does **not** eliminate the SwiftShader WebGL2 shader-link (3.37 to 3.43 s), static shadow bake (3.32 to 3.39 s), or 1.9 to 2.3 s p95 frame spikes. Those remain client-side WASM/WebGL2 costs.
- Site-served graphics config audit: no JS/JSON config served by the site (`config-66704ce7110a.js`, `frvr-config-0369c0c35b5e.js`, `netpolicy-289d86143f99.js`, `compat-28172927bedd.js`, `main-*.js`) exposes `renderScale`, `pixelRatio`, `shadows`, `softShad`, `highResShad`, `shadowsDynamic`, `drawDistance`, `maxObjects`, `renderLimit`, `lod`, `postfx`, or `bloom`. Only `dist/glcache-3053c1718a54.js` sets WebGL2 context options (`alpha: false`, `stencil: false`, `antialias: false`, `powerPreference: "high-performance"`). Shadow knobs exist only inside the closed WASM (`kr_app_bg-7257fffe446c.wasm`).
