# IDA 1:1 line-by-line reconstruction: playable path

Date: 2026-12-23
Source of truth: IDA Pro 9.4 Hex-Rays decompilation of `/home/dev/src/krunker-beta/decompile/types/krunker-types.i64` (binary: `krunker-10.0.11-b37160-linux-x64/krunker`, `rustc 1.99.1`, read-only `save=False`).
Saved Hex-Rays C bodies: `/home/dev/src/krunker-rs/_meta/ida-playable/`.

## Playable-path function table

| Address | Real `crate::module::fn` | Source `file:line` | Size (B) | Role | Saved `.c` file |
| --- | --- | --- | ---: | --- | --- |
| `0x2c20e0` | `kr_app::main::sub_2c20e0` (inlines `kr_app::native::run`) | `crates/kr-app/src/main.rs:9` | 22,767 | Real `main()` entry: CLI/env parsing, `window.json`, logging, panic hook, single-instance lock, `EventLoop::new`, `EventLoop::run_app` | `0x2c20e0_kr_app_main_sub_2c20e0.c` |
| `0x78dc60` | `kr_app::backend::sub_78dc60` | `crates/kr-app/src/backend.rs` | 150 | `--probe-backends` CLI handler; calls `0x789440`, writes report to stdout, exits 0 | `0x78dc60_kr_app_backend_sub_78dc60.c` |
| `0x789440` | `kr_app::backend::sub_789440` | `crates/kr-app/src/backend.rs:201` | 8,108 | GPU/wgpu backend prober | `0x789440_kr_app_backend_sub_789440.c` |
| `0x7b0a90` | `kr_app::native::sub_7b0a90` | `crates/kr-app/src/native.rs` | 560 | Default URL resolver (`https://beta.krunker.io/` -> `https://krunker.io/` -> `http://localhost/`) | `0x7b0a90_kr_app_native_sub_7b0a90.c` |
| `0x78e6e0` | `kr_app::deeplink::sub_78e6e0` | `crates/kr-app/src/deeplink.rs:46` | 737 | Case-insensitive `krunker-beta:` scheme check (`len >= 14`) | `0x78e6e0_kr_app_deeplink_sub_78e6e0.c` |
| `0x78e160` | `kr_app::deeplink::sub_78e160` | `crates/kr-app/src/deeplink.rs` | 1,408 | Deeplink URL validator (`<= 4096` bytes, no control/whitespace, strips `#`, splits `?` query on `&`) | `0x78e160_kr_app_deeplink_sub_78e160.c` |
| `0x7aff20` | `kr_app::native::sub_7aff20` | `crates/kr-app/src/native.rs` | 528 | Single-instance `flock(fd, LOCK_EX | LOCK_NB)` on `<data_dir>/instance.lock` | `0x7aff20_kr_app_native_sub_7aff20.c` |
| `0x2d70b0` | `winit::event_loop::EventLoop::new` | `winit-0.30.13/.../x11/ime/input_method.rs:215` | 25,248 | `winit::event_loop::EventLoop::new()` (called from `0x2c20e0`) | (third-party `winit` crate) |
| `0x27c2a0` | `kr_app::rz::sub_27c2a0` | `crates/kr-app/src/rz.rs:145` | 45,691 | `EventLoop::run_app(&mut App)`; dispatches to `0x2b43c0` (`native.rs:836`) | `0x27c2a0_kr_app_rz_sub_27c2a0.c` |
| `0x2b43c0` | `kr_app::native::sub_2b43c0` | `crates/kr-app/src/native.rs:836` | 34,561 | `ApplicationHandler` event dispatcher (`resumed`, `window_event`, `about_to_wait`); calls `0x2e0440` at `0x2b95b9` and `0x2bb9b3` | `0x2b43c0_kr_app_native_sub_2b43c0.c` |
| `0x2e0440` | `kr_app::native::sub_2e0440` | `crates/kr-app/src/native.rs:1632` | 19,591 | Native frame/lifecycle tick: calls `0x2e50d0` (GPU init), `0x2cd850` (GPU render/present), `0x2cbac0` (play tick), `0x5ffb00` (`look_input`), `0x2d1b50` (`collector`), `kr-platform::hitch` | `0x2e0440_kr_app_native_sub_2e0440.c` |
| `0x2e50d0` | `kr_app::gpu::sub_2e50d0` | `crates/kr-app/src/gpu.rs:683` | 19,953 | `wgpu` device/surface initialization; calls `0x2bed40` and `0x1197d30` (`kr-ui::render`) | `0x2e50d0_kr_app_gpu_sub_2e50d0.c` |
| `0x2bed40` | `kr_app::gpu::sub_2bed40` | `crates/kr-app/src/gpu.rs:832` | 11,215 | `wgpu` surface/swapchain configuration | `0x2bed40_kr_app_gpu_sub_2bed40.c` |
| `0x2cd850` | `kr_app::gpu::sub_2cd850` | `crates/kr-app/src/gpu.rs:1067` | 17,147 | Frame render & swapchain present; calls `0x7bfb60` (`play/mod.rs:2199`) and `0x1197d30` (`kr-ui::render`) | `0x2cd850_kr_app_gpu_sub_2cd850.c` |
| `0x2cbac0` | `kr_app::play::sub_2cbac0` | `crates/kr-app/src/play/mod.rs:2118` | 2,611 | Per-frame play tick: metrics (`0x735c70`, `0x735e80`), `ioui` (`0x82ce70`), time (`0xb68380`) | `0x2cbac0_kr_app_play_sub_2cbac0.c` |
| `0x7bfb60` | `kr_app::play::sub_7bfb60` | `crates/kr-app/src/play/mod.rs:2199` | 19,571 | Main play render & tick (called by `0x2cd850`) | `0x7bfb60_kr_app_play_sub_7bfb60.c` |
| `0x5c6690` | `kr_app::play::sub_5c6690` | `crates/kr-app/src/play/mod.rs:301` | 52,914 | `Play` bootstrap: input binds (`0xb042e0`, `0xb054e0`), storage (`0xb70a60`), sim entities (`0xfca120`) | `0x5c6690_kr_app_play_sub_5c6690.c` |
| `0x7f3ae0` | `kr_app::play::sub_7f3ae0` | `crates/kr-app/src/play/mod.rs:617` | 15,996 | Play session/state update | `0x7f3ae0_kr_app_play_sub_7f3ae0.c` |
| `0x8379a0` | `kr_app::play::flow::sub_8379a0` | `crates/kr-app/src/play/flow.rs:1029` | 9,872 | Match flow & network connect orchestration | `0x8379a0_kr_app_play_flow_sub_8379a0.c` |
| `0x6c87d0` | `kr_net::client_manager::sub_6c87d0` | `crates/kr-net/src/client_manager.rs` | 5,204 | Network client manager init/dispatch | `0x6c87d0_kr_net_client_manager_sub_6c87d0.c` |
| `0x197f90` | `kr_audio::output::sub_197f90` | `crates/kr-audio/src/output.rs:164` | 592 | `cpal` audio output device watcher/init loop | `0x197f90_kr_audio_output_sub_197f90.c` |
| `0x9a5d50` | `kr_audio::engine::sub_9a5d50` | `crates/kr-audio/src/engine.rs:173` | 11,963 | Audio engine init (spawned via `0x31a8b40`) | `0x9a5d50_kr_audio_engine_sub_9a5d50.c` |
| `0x1197d30` | `kr_ui::render::sub_1197d30` | `crates/kr-ui/src/render.rs` | 1,100 | UI render pass (called by `0x2e50d0` and `0x2cd850`) | `0x1197d30_kr_ui_render_sub_1197d30.c` |

---

## 1. `0x2c20e0` — `kr_app::main::sub_2c20e0` (`crates/kr-app/src/main.rs:9`, 22,767 B)

Full Hex-Rays C body: `_meta/ida-playable/0x2c20e0_kr_app_main_sub_2c20e0.c` (4,205 lines).

### Key Hex-Rays C blocks and 1:1 Rust port

#### Block A: `--probe-backends` early dispatch (C lines 580-613)
```c
// IDA 0x2c20e0
sub_7619E0(ptr); // std::env::args().collect::<Vec<String>>()
if ( ptr[1].m128i_i64[0] >= 2uLL ) {
  // xmmword_1FA4300 = "--probe-backends" (16 bytes)
  if ( arg.len == 16 && memcmp(arg.ptr, "--probe-backends", 16) == 0 ) {
    sub_28A9A0(ptr);
    sub_78DC60(); // probe backends, print to stdout, exit(0)
  }
}
```
Rust port:
```rust
// IDA 0x2c20e0
// C: sub_7619E0(ptr);
let args: Vec<String> = std::env::args().collect();
// C: if ( ptr[1].m128i_i64[0] >= 2uLL ) { ... xmmword_1FA4300 == "--probe-backends" ... sub_78DC60(); }
if args.iter().skip(1).any(|a| a == "--probe-backends") {
    // C: sub_28A9A0(ptr); sub_78DC60();
    probe_backends_and_exit();
}
```

#### Block B: Initial URL resolution from CLI args or deeplink (C lines 614-713)
```c
// IDA 0x2c20e0
// Scan args[1..] for prefix "http://" (unk_24BCAD4, 7 B), "https://" (0x2F2F3A7370747468), or '?' (63).
// If starts with '?', prepend sub_7B0A90() (default URL).
// Else scan args[1..] with sub_78E160 (deeplink krunker-beta: query extractor) and append to sub_7B0A90().
// Else fallback to sub_7B0A90().
```
Rust port:
```rust
// IDA 0x2c20e0
// C: bcmp(&unk_24BCAD4, arg, 7) == 0 || *arg == 0x2F2F3A7370747468 || *arg == 63
let initial_url: String = if let Some(raw) = args.iter().skip(1).find(|a| {
    a.starts_with("http://") || a.starts_with("https://") || a.starts_with('?')
}) {
    if raw.starts_with('?') {
        // C: sub_7B0A90(v480); sub_30D440(v523, &unk_201FAE7, ptr);
        format!("{}{}", default_base_url(), raw)
    } else {
        raw.clone()
    }
} else if let Some(query) = args.iter().skip(1).find_map(|a| extract_deeplink_query(a)) {
    // C: sub_78E160(ptr, arg); sub_7B0A90(v480); sub_30D440(v523, &unk_201CB43, ptr);
    format!("{}?{}", default_base_url(), query)
} else {
    // C: sub_7B0A90(v523);
    default_base_url()
};
```

#### Block C: CLI flags & environment variables (C lines 714-1290, 2162-2350)
```c
// IDA 0x2c20e0
sub_7B0CC0(ptr, v11, argc, aSize_2 /* "--size" */, 6); // parse WxH via 'x' (120) + sub_35B2C0
// --fullscreen / --fullscreen=<mode> (aFullscreen, unk_2105539) or env KR_FULLSCREEN
// --low-latency (unk_2105546) or env KR_LOW_LATENCY
// --frames-in-flight (aFramesInFlight) or env KR_FRAMES_IN_FLIGHT (default 1)
// --present-paced (unk_2105553) or env KR_PRESENT_PACED
// env KR_OFFSCREEN (sub_5F7C80)
// title = "Krunker Beta"
// --fps=<n> (unk_210556E), --vsync (unk_2105574), --no-vsync (unk_210557B)
// audio env "pulseaudio"
```
Rust port maps each CLI flag and environment variable 1:1 into `LaunchConfig`.

#### Block D: `window.json` persistence load (C lines 1652-2040)
```c
// IDA 0x2c20e0
sub_B70940(v480); // data_dir
sub_1835770(ptr, dir, aWindowJson, 11); // <data_dir>/window.json
sub_1847E60(ptr, path); // std::fs::read_to_string
sub_6C32C0(v480, ptr); // JSON parse: v==1, x/y (|val|<=65536.0), w (0..=16384.0), h (sub_78F120),
                       // maximized (aMaximized), fullscreen (aFullscreen_0), exclusive (aExclusive)
```

#### Block E: Log rotation & panic hook (C lines 3382-3600)
```c
// IDA 0x2c20e0
sub_B55F40(ptr); // log_dir
sub_1836750(ptr, dir); // create_dir_all
sub_1835770(v470, dir, aKrunkerLog, 11); // <log_dir>/krunker.log
// if metadata.len >= 0x100001 (1 MiB + 1): rename krunker.log -> krunker.log.1 (sub_1842A70)
// open krunker.log append (sub_18406F0), install panic hook (dword_328B2A0 / off_31BC9D0)
```

#### Block F: Single-instance lock & deeplink forwarding (C lines 3960-4160)
```c
// IDA 0x2c20e0
if ( (unsigned __int8)sub_7AFF20((unsigned int)v469) == 0 ) {
  // check env KR_STALL_FALLBACK; retry up to 40 x 250ms (clock_nanosleep)
  // if still locked: scan args with sub_78E6E0, append deeplink to <data_dir>/instance_links,
  // write timestamp (sub_B68290) to <data_dir>/instance_focus,
  // log "Krunker is already running: asked that window to come to the front", return.
}
```

#### Block G: `winit::EventLoop::new` and `EventLoop::run_app` (C lines 4161-4204)
```c
// IDA 0x2c20e0
v402 = byte_328B3A8;
byte_328B3A8 = 1;
if ( v402 != 0 ) { /* EventLoopError::RecreationAttempt */ }
sub_2D70B0(&v563); // winit::event_loop::EventLoop::new()
if ( v563.m128i_i64[0] != -1 ) {
  // pack LaunchConfig / App state into v480
  v11 = sub_27C2A0(ptr, v480); // kr_app::rz::sub_27c2a0 (EventLoop::run_app)
}
```

### Externals called by `0x2c20e0` (62 total: 5 external libc/CRT + 57 internal; **57/57 internal resolved, 0 unresolved**)

#### External libc/CRT imports (5)
| Address | Import | Role in `0x2c20e0` |
| --- | --- | --- |
| `0x327f700` | `free_ptr` | Heap deallocation |
| `0x327f890` | `malloc_ptr` | Heap allocation |
| `0x327f328` | `memcpy_ptr` | Buffer copy |
| `0x327f5b0` | `bcmp_ptr` | Byte-slice equality |
| `0x327ef10` | `memcmp_ptr` | Byte-slice ordering |
| `0x327ff88` | `close_ptr` | Close `instance_links` fd (6th external slot; 57 internal + 5/6 CRT) |

#### Resolved internals (57/57 — 29 initial + 28 newly decompiled in `krunker-types.i64`)
| Address | Resolution | Evidence |
| --- | --- | --- |
| `0x27c2a0` | `kr_app::rz::sub_27c2a0` (`EventLoop::run_app`) | `FUNCTION-MANIFEST.json` (`crates/kr-app/src/rz.rs:145`), `ida-bulk-index.tsv` |
| `0x2d70b0` | `winit::event_loop::EventLoop::new` | `crate-attribution.tsv` (`winit-0.30.13`), guarded by `byte_328B3A8` |
| `0x78dc60` | `kr_app::backend::sub_78dc60` (`--probe-backends`) | Decompiled in `krunker-types.i64`; calls `0x789440` (`backend.rs:201`) |
| `0x78e6e0` | `kr_app::deeplink::sub_78e6e0` (`krunker-beta:` check) | `crate-attribution.tsv` (`crates/kr-app/src/deeplink.rs:46`), decompiled |
| `0x78e160` | `kr_app::deeplink::sub_78e160` (deeplink query parse) | Decompiled in `krunker-types.i64`; calls `0x78e6e0` |
| `0x7b0a90` | `kr_app::native::sub_7b0a90` (default base URL) | Decompiled in `krunker-types.i64` (`https://beta.krunker.io/`) |
| `0x7b0cc0` | `kr_app::native::cli_flag_value` | Decompiled: scans `argv` for `--flag <val>` or `--flag=<val>` |
| `0x7aff20` | `kr_app::native::sub_7aff20` (single-instance `flock`) | Decompiled in `krunker-types.i64` (`instance.lock`, `flock(fd, 6)`) |
| `0x5f7c80` | `kr_app::native::local_only_env_var` | Decompiled: checks `KR_LOCAL_ONLY == "1"` + `byte_3283E98 == 1`, reads `KR_OFFSCREEN` |
| `0x598150` | `kr_app::native::launched_by_launcher` | Decompiled: reads `KR_BUILD` env var and checks valid integer |
| `0x78f120` | `kr_app::native::window_json_get_h` | Decompiled: `BTreeMap` lookup for `"h"`, validates `0.0 <= h <= 16384.0` |
| `0x78f2d0` | `alloc::collections::btree::map::BTreeMap::<String, Value>::get::<str>` | Decompiled: B-tree key search used for `maximized`, `fullscreen`, `exclusive` |
| `0x78f3c0` | `kr_app::native::serialize_window_json` | Decompiled: builds `serde_json::Map` (`"v": 1`, `"w"`, `"h"`, `"x"`, `"y"`) |
| `0x6c32c0` | `serde_json::from_str::<serde_json::Value>` | Decompiled: parses JSON + checks trailing whitespace `0x100002600` |
| `0x5946b0` | `core::ptr::drop_in_place::<serde_json::Value>` | Decompiled: recursive drop for JSON String/Array/Object |
| `0x600450` | `log::__private_api::log` | Decompiled: dispatches to global `LOGGER` vtable `off_32859D8[4]` |
| `0x13a6f30` | `log::LevelFilter::from_str` | Decompiled: parses `"off"`(0), `"error"`(1), `"warn"`(2), `"info"`(3), `"debug"`(4), `"trace"`(5) |
| `0x3b79c4` | `env_filter::Builder::filter` | Decompiled: inserts or updates `Directive` in `Vec<Directive>` |
| `0x3b7bf7` | `env_logger::Env::get_filter` | Decompiled: reads `RUST_LOG` or fallback default filter |
| `0x3b67ac` | `core::str::trim` | Decompiled: trims leading & trailing Unicode whitespace |
| `0x3b68bd` | `core::slice::sort::stable::drift::sort` | Decompiled: sorts `env_filter` directives |
| `0x3b78b4` | `core::slice::sort::shared::smallsort::insert_tail` | Decompiled: insertion sort step for `Directive`s |
| `0x3b7db7` | `core::ptr::drop_in_place::<env_logger::Logger>` | Decompiled: frees logger target/filter/format closures |
| `0x30ea30` | `anstream::auto::choice` / `concolor_query` | Decompiled: checks `NO_COLOR`/`CLICOLOR`/`TERM`/`CI` + TTY callback |
| `0x28a9a0` | `core::ptr::drop_in_place::<Vec<String>>` | Decompiled: drops `Vec<String>` elements then buffer |
| `0x35b2c0` | `core::num::dec2flt::dec2flt::<f64>` | Decompiled: float parser (`INF`/`NAN`/`INFINITY` + Eisel-Lemire) |
| `0x352c50` | `core::slice::memchr::memchr` | Decompiled: SWAR 16-byte chunk byte search (`'x'`) |
| `0x34ea90` | `core::str::converts::from_utf8` | Decompiled: UTF-8 validation with ASCII fast path |
| `0x34ccb0` | `core::fmt::write` | Decompiled: walks compressed `fmt::Arguments` template bytecode |
| `0x7619e0` | `std::env::args` collector | `crate-attribution.tsv` (`std/src/env.rs:878`) |
| `0x30d440` | `alloc::fmt::format` | `crate-attribution.tsv` (`alloc/src/fmt.rs:657`) |
| `0x16c9a0` | `alloc::raw_vec::capacity_overflow` | `crate-attribution.tsv` (`alloc/src/raw_vec/mod.rs:28`) |
| `0x16c973` | `alloc::alloc::handle_alloc_error` (cold) | Call pattern `(align, size)` on `malloc == nullptr` |
| `0x16c986` | `alloc::alloc::handle_alloc_error` (cold) | Call pattern `(align, size)` on `malloc == nullptr` |
| `0x163b573` | `alloc::raw_vec::RawVec::<Directive>::grow_one` | Decompiled: elem size 32, align 8 |
| `0x224400` | `alloc::raw_vec::RawVec::<String>::grow_one` | Decompiled: elem size 24, align 8, min cap 4 |
| `0x224bc0` | `std::sys::sync::rwlock::futex::wake` | `crate-attribution.tsv` (`std/src/sys/sync/rwlock/futex.rs:270`) |
| `0x225110` | `std::sys::sync::rwlock::futex::write_contended` | Paired with `0x224bc0` on `&dword_328B2A0` |
| `0x224cf0` | `std::panicking::panic_fmt` / `unwrap_failed` | Called on `clock_nanosleep` non-EINTR error |
| `0x220540` | `std::panicking::panic_count::is_zero` | Decompiled: `__readfsqword(0xFFFFFFA0) == 0` |
| `0x225710` | `std::sync::once_lock::OnceLock::<Stdout>::initialize` | Decompiled: initializes `dword_3285CC0` / `qword_3285C88` |
| `0x182f320` | `std::env::var_os` | Called with `"KR_FULLSCREEN"`, `"KR_LOW_LATENCY"` |
| `0x18468f0` | `std::env::var` | Called with `aKrFramesInFlig`, `aKrPresentPaced`, `aKrStallFallbac` |
| `0x1835770` | `std::path::PathBuf::join` | Called with `aWindowJson`, `aKrunkerLog`, `aKrunkerLog1`, `aInstanceLinks`, `aInstanceFocus` |
| `0x1836750` | `std::fs::create_dir_all` | Called on log dir and data dir with mode `0777` |
| `0x18406f0` | `std::fs::OpenOptions::open` | Called with `0x1B6` (`0666`) mode for `krunker.log`, `instance_links`, `instance.lock` |
| `0x1813b80` | `std::sys::fs::unix::File::open_c` | Decompiled: `open64` with `O_CLOEXEC`, validates read/write/append/create/truncate |
| `0x1842a70` | `std::fs::rename` | Called to rotate `krunker.log` -> `krunker.log.1` |
| `0x1847e60` | `std::fs::read_to_string` | Called on `<data_dir>/window.json` |
| `0x1848220` | `std::fs::write` | Called on `<data_dir>/instance_focus` |
| `0x18168c0` | `std::fs::metadata` | Called on `<log_dir>/krunker.log` before size `>= 0x100001` check |
| `0x18370b0` | `std::process::exit` | Called with `1` (error) and `0` (from `0x78dc60`) |
| `0x1841da0` | `std::io::stdio::_eprint` | `crate-attribution.tsv` (`std/src/io/stdio.rs:1168`) |
| `0x1724b0` | `core::panicking::panic` | Called with `&unk_20908FD` (`"attempt to re-use consumed builder"`) |
| `0xb70940` | `kr_platform::storage::data_dir` | Returns `<data_dir>` joined with `window.json`, `instance.lock`, `instance_links`, `instance_focus` |
| `0xb55f40` | `kr_platform::storage::log_dir` | Decompiled: walks up to 6 parent dirs from `current_exe()` looking for `launcher.log`, else `sub_B53B70` |
| `0xb68290` | `kr_platform::time::now_ms` | Timestamp written to `instance_focus` |

---

## 2. App-level playable-path callees

### `0x78dc60` — `kr_app::backend::sub_78dc60` (`crates/kr-app/src/backend.rs`)
- Saved C: `_meta/ida-playable/0x78dc60_kr_app_backend_sub_78dc60.c` (25 lines)
- Calls `sub_75FD70` (probe options), `sub_789440` (`kr_app::backend::sub_789440` at `crates/kr-app/src/backend.rs:201`), `sub_78DD00` (drop), `sub_1841D90` (stdout lock), `sub_78DD70` (write report), `sub_184AD90` (flush), `sub_18370B0(0)` (`std::process::exit(0)`).

### `0x7b0a90` — `kr_app::native::sub_7b0a90` (`crates/kr-app/src/native.rs`)
- Saved C: `_meta/ida-playable/0x7b0a90_kr_app_native_sub_7b0a90.c` (83 lines)
- Parses `"https://beta.krunker.io/"` via `sub_B08530` (URL parser); falls back to `"https://krunker.io/"`; falls back to `"http://localhost/"`.

### `0x78e6e0` — `kr_app::deeplink::sub_78e6e0` (`crates/kr-app/src/deeplink.rs:46`, 737 B)
- Saved C: `_meta/ida-playable/0x78e6e0_kr_app_deeplink_sub_78e6e0.c` (66 lines)
- Line-by-line Rust port:
```rust
// IDA 0x78e6e0 | crates/kr-app/src/deeplink.rs:46
// C: if ( a2 < 0xE ) return 0;
// C: case-insensitive compare a1[0..12] == "krunker-beta" && a1[12] == ':' (0x3A)
pub fn is_krunker_deeplink(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 14 && b[..12].eq_ignore_ascii_case(b"krunker-beta") && b[12] == b':'
}
```

### `0x78e160` — `kr_app::deeplink::sub_78e160` (`crates/kr-app/src/deeplink.rs`, 1,408 B)
- Saved C: `_meta/ida-playable/0x78e160_kr_app_deeplink_sub_78e160.c` (328 lines)
- Calls `sub_78E6E0`; rejects `len > 4096` (`0x1000`), control chars `< 0x21`, DEL/C1 `0x7F..=0x9F`, or Unicode whitespace (`U+1680`, `U+2000..`, `U+3000`); strips `#` (`35`) fragment; finds `?` (`63`), splits query on `&` (`38`, `sub_78E9E0`), and joins sanitized params with `&` (`sub_592720`).

### `0x7aff20` — `kr_app::native::sub_7aff20` (`crates/kr-app/src/native.rs`, 528 B)
- Saved C: `_meta/ida-playable/0x7aff20_kr_app_native_sub_7aff20.c` (86 lines)
- If `allow_multi != 0`, returns `true`. Otherwise gets `<data_dir>` (`sub_B70940`), creates dir (`sub_1836750`), opens `<data_dir>/instance.lock` (`sub_18406F0`), calls `flock(fd, LOCK_EX | LOCK_NB /* 6 */)`. Returns `false` if `flock == -1` and `ErrorKind::WouldBlock` (`13`); otherwise stores fd and returns `true`.

### `0x27c2a0` — `kr_app::rz::sub_27c2a0` (`crates/kr-app/src/rz.rs:145`, 45,691 B)
- Saved C: `_meta/ida-playable/0x27c2a0_kr_app_rz_sub_27c2a0.c`
- `winit::event_loop::EventLoop::run_app` monomorphization; dispatches native events into `0x2b43c0` (`kr_app::native::sub_2b43c0`) and reads storage via `0xb53f00` (`kr_platform::storage`).

### `0x2b43c0` — `kr_app::native::sub_2b43c0` (`crates/kr-app/src/native.rs:836`, 34,561 B)
- Saved C: `_meta/ida-playable/0x2b43c0_kr_app_native_sub_2b43c0.c`
- `ApplicationHandler` implementation (`resumed`, `window_event`, `about_to_wait`); calls `0x2e0440` (`kr_app::native::sub_2e0440`) at `0x2b95b9` and `0x2bb9b3`, plus `kr-platform::storage` (`0x2cc500`, `0xb53f00`) and `kr-platform::time` (`0xb68380`).

### `0x2e0440` — `kr_app::native::sub_2e0440` (`crates/kr-app/src/native.rs:1632`, 19,591 B)
- Saved C: `_meta/ida-playable/0x2e0440_kr_app_native_sub_2e0440.c`
- Main native frame/lifecycle tick:
  - GPU init/reconfigure: `0x2e50d0` (`crates/kr-app/src/gpu.rs:683`)
  - GPU render/present: `0x2cd850` (`crates/kr-app/src/gpu.rs:1067`)
  - Play tick: `0x2cbac0` (`crates/kr-app/src/play/mod.rs:2118`)
  - Look input: `0x5ffb00` (`crates/kr-app/src/look_input.rs`)
  - Collector: `0x2d1b50` (`crates/kr-app/src/play/collector.rs`)
  - URL handling: `0x737680`, `0x75f530` (`crates/kr-app/src/url.rs`)
  - Hitch telemetry & time: `0xb69900`, `0xb6ad00`, `0xb6adf0` (`kr-platform::hitch`), `0xb68380` (`kr-platform::time`)

### `0x2e50d0`, `0x2bed40`, `0x2cd850` — `kr_app::gpu` (`crates/kr-app/src/gpu.rs:683,832,1067`)
- Saved C: `0x2e50d0_kr_app_gpu_sub_2e50d0.c`, `0x2bed40_kr_app_gpu_sub_2bed40.c`, `0x2cd850_kr_app_gpu_sub_2cd850.c`
- `0x2e50d0` initializes `wgpu` surface/device, calls `0x2bed40` (surface configuration) and `0x1197d30` (`kr-ui::render`).
- `0x2cd850` executes the per-frame render & present pass, calling `0x7bfb60` (`kr-app/src/play/mod.rs:2199`) and `0x1197d30` (`kr-ui::render`).

### `0x2cbac0`, `0x7bfb60`, `0x5c6690`, `0x7f3ae0` — `kr_app::play` (`crates/kr-app/src/play/mod.rs:2118,2199,301,617`)
- Saved C: `0x2cbac0_kr_app_play_sub_2cbac0.c`, `0x7bfb60_kr_app_play_sub_7bfb60.c`, `0x5c6690_kr_app_play_sub_5c6690.c`, `0x7f3ae0_kr_app_play_sub_7f3ae0.c`
- `0x5c6690` (`play/mod.rs:301`, 52,914 B) bootstraps `Play`: input binds (`0xb042e0`, `0xb054e0`), storage (`0xb70a60`), sim entities (`0xfca120`).
- `0x2cbac0` (`play/mod.rs:2118`, 2,611 B) drives metrics (`0x735c70`, `0x735e80`) and `ioui` (`0x82ce70`).
- `0x7bfb60` (`play/mod.rs:2199`, 19,571 B) runs the main render/tick called from `0x2cd850`.
- `0x7f3ae0` (`play/mod.rs:617`, 15,996 B) runs match/session update.

### `0x8379a0` & `0x6c87d0` — Net / Match Flow (`crates/kr-app/src/play/flow.rs:1029`, `crates/kr-net/src/client_manager.rs`)
- Saved C: `0x8379a0_kr_app_play_flow_sub_8379a0.c`, `0x6c87d0_kr_net_client_manager_sub_6c87d0.c`

### `0x197f90` & `0x9a5d50` — Audio Init (`crates/kr-audio/src/output.rs:164`, `crates/kr-audio/src/engine.rs:173`)
- Saved C: `0x197f90_kr_audio_output_sub_197f90.c`, `0x9a5d50_kr_audio_engine_sub_9a5d50.c`
- `0x197f90` runs the `cpal` audio output device watcher/init loop (polls every 2s via `sub_1846510(2, 0)`).
- `0x9a5d50` initializes the audio engine thread (referenced from data table `0x31a8b40`).

---

## 3. Physics, movement, slide-hopping, collision & weapon-fire core (`kr-sim` + `kr-data`)

### Call chain from play tick into simulation
`0x2e0440` (`native.rs:1632`) -> `0x2cbac0` (`play/mod.rs:2118`) / `0x2cd850` (`gpu.rs:1067`) -> `0x7bfb60` (`play/mod.rs:2199`) / `0x5c6690` (`play/mod.rs:301`) -> `0x7f3ae0` (`play/mod.rs:617`) -> `0x1020320` (`kr-sim/src/game/client.rs:1888`) -> `0xfe3030` (`kr-sim/src/game/procinputs.rs:520`, 70,468 B).

### Decompiled movement & weapon-fire functions (saved to `_meta/ida-playable/`)

| Address | Real `crate::module::fn` | Source `file:line` | Size (B) | Role | Saved `.c` file |
| --- | --- | --- | ---: | --- | --- |
| `0xfe3030` | `kr_sim::game::procinputs::sub_fe3030` | `crates/kr-sim/src/game/procinputs.rs:520` | 70,468 | Top-level `procInputs` physics orchestrator (exceeds Hex-Rays 64 KB `MAX_FUNCSIZE`; 89 callees mapped via IDA `callees`, dispatching to jump, slide, collision, ADS, swap, fire, reload) | (callees mapped; helpers saved below) |
| `0xff6c60` | `kr_sim::game::procinputs::sub_ff6c60` | `crates/kr-sim/src/game/procinputs.rs` | ~4,800 | **Jump / multi-jump / wall-jump**: checks `jumps`, `jumpVel`, `rooted`, applies `sincos(yaw)` velocity | `0xff6c60_kr_sim_procinputs_jump_sub_ff6c60.c` |
| `0xff7ef0` | `kr_sim::game::procinputs::sub_ff7ef0` | `crates/kr-sim/src/game/procinputs.rs` | ~4,000 | **Slide / crouch / slide-hop**: checks grounded/air state (`y < ground_y`), crouch flag (`+4546`), `slide_0` sound, scales vertical/horizontal velocity (`+3520`) | `0xff7ef0_kr_sim_procinputs_slide_sub_ff7ef0.c` |
| `0xff8e80` | `kr_sim::game::procinputs::sub_ff8e80` | `crates/kr-sim/src/game/procinputs.rs` | ~750 | **Player cylinder & AABB collision test**: cylinder (`sqrt(dx^2 + dz^2) <= r_player + r_obj`) and AABB bounds check with height (`+3576`) and radius (`+3624`) | `0xff8e80_kr_sim_procinputs_collision_sub_ff8e80.c` |
| `0xff5d90` | `kr_sim::game::procinputs::sub_ff5d90` | `crates/kr-sim/src/game/procinputs.rs` | ~3,100 | **ADS / aiming**: handles `aim_0`, `aim_1`, `noScope`, weapon scope state | (decompiled in `krunker-types.i64`) |
| `0xff4380` | `kr_sim::game::procinputs::sub_ff4380` | `crates/kr-sim/src/game/procinputs.rs` | ~5,500 | **Weapon swap**: handles `swapAnimations`, `customSwapSound`, `equipAnim`, `flipAnim`, `melee_equip`, `swapSndVol` | (decompiled in `krunker-types.i64`) |
| `0xffb3d0` | `kr_sim::game::procinputs::sub_ffb3d0` | `crates/kr-sim/src/game/procinputs.rs` | ~2,300 | **Footstep / landing state & RNG**: xorshift128+ TLS RNG (`fs:0xFFFFF8A0`/`0xFFFFF8A8`), landing sound/state | (decompiled in `krunker-types.i64`) |
| `0x1002680` | `kr_sim::game::actions::sub_1002680` | `crates/kr-sim/src/game/actions.rs:1360` | 20,228 | **Weapon fire / shoot**: ammo decrement, spread/recoil, `onShoot` trigger (`sub_1008A40`), `sincos(yaw + PI)`, `sincos(pitch)`, calls `0x100aa70` hitscan raycast | `0x1002680_kr_sim_game_actions_sub_1002680.c` |
| `0x100aa70` | `kr_sim::game::actions::sub_100aa70` | `crates/kr-sim/src/game/actions.rs:875` | 6,455 | **Hitscan raycast / bullet trace**: world & player intersection query called by `0x1002680` and `0xffc420` | `0x100aa70_kr_sim_game_actions_sub_100aa70.c` |
| `0xffc420` | `kr_sim::game::actions::sub_ffc420` | `crates/kr-sim/src/game/actions.rs:946` | 2,522 | **Secondary / melee / reload action** called by `0xfe3030` | `0xffc420_kr_sim_game_actions_sub_ffc420.c` |
| `0xffce00` | `kr_sim::game::actions::sub_ffce00` | `crates/kr-sim/src/game/actions.rs` | 14,652 | **Projectile / grenade / special action** called by `0xfe3030` | `0xffce00_kr_sim_game_actions_sub_ffce00.c` |
| `0x1010540` | `kr_sim::game::actions::sub_1010540` | `crates/kr-sim/src/game/actions.rs:479` | 1,275 | **Action helper** called by `0xff7ef0` and `0xffb3d0` | `0x1010540_kr_sim_game_actions_sub_1010540.c` |
| `0xa70ee0` | `kr_data::movement::sub_a70ee0` | `crates/kr-data/src/movement.rs:10` | 255 | **Movement config loader**: parses `movement.json` (`aMovementJson`) | `0xa70ee0_kr_data_movement_sub_a70ee0.c` |

### Player struct field offsets recovered from IDA (`0xff6c60`, `0xff7ef0`, `0xff8e80`, `0x1002680`)
- `+3200` (`0xc80`): `class_index: i64` (indexes class table stride 736 B)
- `+3472` (`0xd90`): `x: f64`
- `+3480` (`0xd98`): `y: f64`
- `+3488` (`0xda0`): `z: f64`
- `+3504` (`0xdb0`): `ground_y / prev_y: f64`
- `+3512` (`0xdb8`): `vel_x: f64`
- `+3520` (`0xdc0`): `vel_y: f64`
- `+3528` (`0xdc8`): `vel_z: f64`
- `+3544` (`0xdd8`, `*((double*)p + 443)`): `yaw / y_dir: f64` (`sincos(yaw)` in `0xff6c60`, `sincos(yaw + PI)` in `0x1002680`)
- `+3576` (`0xdf8`): `height: f64`
- `+3624` (`0xe28`): `radius_offset: f64`
- `+3656` (`0xe48`): `slide_timer / air_time: f64`
- `+4546` (`0x11c2`): `crouching / can_slide: bool`
- `+4569` (`0x11d9`): `on_ground: bool`

### UI, Net, and Audio callee chains (from IDA `callees`)
- **`kr_ui::render` (`0x1197d30`)**: 11 internal callees (`0x1b0bee0`, `0x1f33b0`, `0x1724b0`, `0x20aef0`, `0x1abd520`, `0x224d21`, `0x20a940`, `0x209890`, `0x2095e0`, `0x1b07aa0`, `0x1a6b7b0`) — `wgpu` UI pipeline render pass submission (UI/DOM owned by Subagent B).
- **`kr_net::client_manager` (`0x6c87d0`)**: leaf/self-contained init/state function (0 direct callees); sibling functions in `crates/kr-net/src/client_manager.rs` are `0x6c9eb0`, `0x83a030`, `0x83a530`, `0x83a8d0`, `0x840660`, `0x8407b0`, with matchmaker at `0x61d710` (`match_service.rs`) and native WebSocket at `0xb228e0` (`socket/native.rs`).
- **`kr_audio::engine` (`0x9a5d50`)**: 56 callees including audio mixer/DSP helpers (`0x9a8c10`, `0x9a8ed0`, `0x9a91b0`, `0x9a96b0`, `0x9adc10`, `0x9ae950`, `0x9aecd0`, `0x9aed40`, `0x9af0d0`, `0x9af390`, `0x9af5b0`, `0x9af6c0`, `0x9af9f0`), `cpal`/output hooks (`0x197dd0`, `0x1996b0`, `0x199720`, `0x197f90`), and thread/alloc primitives (`pthread_detach`, `posix_memalign`, `sched_yield`).

---

## 4. `kr-sim` game loop, player/world/objectives structs & Bot AI verdict

### Bot AI verdict (explicit, proven from IDA + `FUNCTION-MANIFEST.json`)
**NO offline bot AI exists in the shipped Krunker beta client binary.**
- There is no bot pathfinding, bot decision tree, or bot aim/shoot AI anywhere in `kr-sim`, `kr-app`, or any other crate in `krunker-10.0.11-b37160-linux-x64/krunker`.
- `crates/kr-sim/src/world/ai.rs` (`0x103aa40`, `0xfdf910`) is strictly a **server-driven custom-map AI entity state receiver/interpolator** (`stride = 832 B` per entity): `0xfdf910` decodes server wire fields (`"n"`, `"t"`, `"x"`, `"y"`, `"z"`, `"d"`, `"s"`, `"yo"`, `"r"`) and drives `kr-airig` (`0x57b740`, `0x585a20`) GLB character rigs; `0x103aa40` removes an AI entity by matching `*(double*)(ent + 568) == id`.
- Match timer, scoring, killfeed, rounds, and respawn are **server-authoritative** (`kr-sim` has zero `match.rs`, `score.rs`, `kill.rs`, `round.rs`, `timer.rs`, or `respawn.rs` modules). The client receives server state updates in `kr-sim/src/game/client.rs` (`0x1013960`, `0x1020320`, `0x1035430`) and `kr-sim/src/game/objectives.rs` (`0x1036830`), and renders killfeed/leaderboard via `kr-app/src/play/iokill.rs`, `kr-app/src/play/ioleaders.rs` (`0x6f7d10`), and `kr-app/src/play/simev.rs` (`0x846980`).

### Additional decompiled `kr-sim` functions (saved to `_meta/ida-playable/`)

| Address | Real `crate::module::fn` | Source `file:line` | Size (B) | Role | Saved `.c` file |
| --- | --- | --- | ---: | --- | --- |
| `0x1020320` | `kr_sim::game::client::sub_1020320` | `crates/kr-sim/src/game/client.rs:1888` | 43,254 | Main `kr-sim` client frame/tick update | `0x1020320_kr_sim_game_client_sub_1020320.c` |
| `0x1013960` | `kr_sim::game::client::sub_1013960` | `crates/kr-sim/src/game/client.rs:520` | 28,668 | Client packet/state dispatch & player/world sync | `0x1013960_kr_sim_game_client_sub_1013960.c` |
| `0x1035430` | `kr_sim::game::client::sub_1035430` | `crates/kr-sim/src/game/client.rs:789` | 344 | `Client::upsert_player`: lookup via `0xfd6780`, allocate 4,616-byte `Player` via `0x1042510`, update via `0x1043420` | `0x1035430_kr_sim_game_client_upsert_player_sub_1035430.c` |
| `0x1038ce0` | `kr_sim::game::client::sub_1038ce0` | `crates/kr-sim/src/game/client.rs:1636` | 232 | `Vec::<Player>::remove(idx)` (stride `4616` = `0x1208` B) | (decompiled in `krunker-types.i64`) |
| `0x1034580` | `kr_sim::game::client::sub_1034580` | `crates/kr-sim/src/game/client.rs:568` | 2,205 | Dynamic entity `"remove"` handler (entity stride `104 B` at `client + 595*8`) | (decompiled in `krunker-types.i64`) |
| `0x10474d0` | `kr_sim::game::client::sub_10474d0` | `crates/kr-sim/src/game/client.rs:613` | 3,143 | Dynamic entity transform/mesh sync (`client + 595*8`, SwissTable lookup `client + 631*8`) | (decompiled in `krunker-types.i64`) |
| `0x1036050` | `kr_sim::game::player::sub_1036050` | `crates/kr-sim/src/game/player.rs:1021` | 1,558 | `Player::set_loadout`: populates weapon IDs (`+688`), appends default melee ID `12`, initializes ammo/reload vectors | (decompiled in `krunker-types.i64`) |
| `0x10416b0` | `kr_sim::game::player::sub_10416b0` | `crates/kr-sim/src/game/player.rs:968` | 1,083 | `Player::reset_ammo`: rebuilds `ammos` (`+760`), `max_ammos` (`+784`), `reloads` (`+808`) from weapon table (stride `2696 B`, mag at `+168`, multiplier at `+728`) | `0x10416b0_kr_sim_game_player_reset_ammo_sub_10416b0.c` |
| `0xfd60f0` | `kr_sim::game::world::sub_fd60f0` | `crates/kr-sim/src/game/world.rs:237` | 1,672 | World spatial hash grid insert (object stride `368 B`, pos `+112/+120/+128`, half-extents `+136/+144/+152`, cell size `world + 272`, SwissTable `world + 216`) | (decompiled in `krunker-types.i64`) |
| `0x1036830` | `kr_sim::game::objectives::sub_1036830` | `crates/kr-sim/src/game/objectives.rs:476` | 938 | Objective state update (hash map `client + 41*8`, entry stride `96 B`, vtable `client[630]`) | (decompiled in `krunker-types.i64`) |
| `0x103aa40` | `kr_sim::world::ai::sub_103aa40` | `crates/kr-sim/src/world/ai.rs:626` | 525 | Remove server-driven custom-map AI entity by ID (`stride = 832 B`, id at `+568`) | `0x103aa40_kr_sim_world_ai_sub_103aa40.c` |
| `0xfdf910` | `kr_sim::world::ai::sub_fdf910` | `crates/kr-sim/src/world/ai.rs:365` / `client.rs:2218` | 9,507 | Server-driven custom-map AI entity packet decoder & `kr-airig` rig update | (decompiled in `krunker-types.i64`) |
| `0x1010e10` | `kr_sim::game::srm::sub_1010e10` | `crates/kr-sim/src/game/srm.rs:223` | 1,188 | Server reconciliation / state replay helper | `0x1010e10_kr_sim_game_srm_sub_1010e10.c` |

### Additional recovered struct layouts (IDA-verified)
- **`Client` (`kr_sim::game::client`)**:
  - `+328` (`41*8`): objectives SwissTable (entry stride `96 B`)
  - `+4072` (`509*8`): weapons table pointer (entry stride `2696 B`)
  - `+4200/+4208/+4216`: `players: Vec<Player>` (cap, ptr, len; `Player` stride = `4616 B` = `0x1208`)
  - `+4760/+4768` (`595*8`/`596*8`): dynamic entities `Vec` (entry stride `104 B`)
  - `+5032/+5040` (`629*8`/`630*8`): renderer callback trait object `(data, vtable)`
- **`Player` (`4616 B` = `0x1208`)**:
  - `+680/+688/+696`: `weapons: Vec<i64>` (cap, ptr, len; default melee ID `12`)
  - `+752/+760/+768`: `ammos: Vec<f64>`
  - `+776/+784/+792`: `max_ammos: Vec<f64>`
  - `+800/+808/+816`: `reloads: Vec<f64>`
  - `+3200`: `class_index: i64` (class table stride `736 B`)
  - `+3472/+3480/+3488`: `x, y, z: f64`
  - `+3504`: `ground_y: f64`
  - `+3512/+3520/+3528`: `vel_x, vel_y, vel_z: f64`
  - `+3544`: `yaw: f64`
  - `+3576`: `height: f64`
  - `+3624`: `radius_offset: f64`
  - `+3656`: `slide_timer: f64`
  - `+3944`: `loadout_id: i64`
  - `+3960`: `reload_state: u128`
  - `+4546`: `crouching / can_slide: bool`
  - `+4569`: `on_ground: bool`
  - `+4592`: `loadout_dirty: bool`
- **`WorldObj` (`368 B`)**:
  - `+112/+120/+128`: `x, y, z: f64`
  - `+136/+144/+152`: `half_x, half_z, half_y: f64`
  - `+160`: `collision_half_y: f64` (falls back to `+152` if `0.0`)
  - `+176`: `spatial_margin: f64`
  - `+348`: `is_cylinder: bool`
  - `+350`: `tall_bounds: bool` (adds `500.0` height when `a2 == 0`)
- **`WeaponDef` (`2696 B`)**:
  - `+160/+168`: `Option<f64>` magazine size (`ammo`)
  - `+720/+728`: `Option<f64>` reserve/max ammo multiplier

---

## 5. Server-authoritative match layer, `kr-hud` painters & `kr-ui` DOM/HTML/CSS/layout/paint entry points

### Server-authoritative match layer (`kr-app/src/play/` + `kr-sim/src/game/`)
| Address | Real `crate::module::fn` | Source `file:line` | Size (B) | Role | Saved `.c` file |
| --- | --- | --- | ---: | --- | --- |
| `0x6f7d10` | `kr_app::play::ioleaders::sub_6f7d10` | `crates/kr-app/src/play/ioleaders.rs:22` | 24,793 | Main leaderboard update/DOM writer (plus helpers `0x5c3000`, `0x5c3910`, `0x5c4b00`, `0x5c4dd0`, `0x5c4ff0`, `0x6f4a60`, `0x6ffda0`) | `0x6f7d10_kr_app_play_ioleaders_sub_6f7d10.c` |
| `0x846980` | `kr_app::play::simev::sub_846980` | `crates/kr-app/src/play/simev.rs:93` | 8,750 | Simulation event bridge (routes server/sim events to HUD, audio, killfeed) | `0x846980_kr_app_play_simev_sub_846980.c` |
| (inlined) | `kr_app::play::iokill` | `crates/kr-app/src/play/iokill.rs` | — | 0 standalone panic-mapped functions (inlined into `play/mod.rs` / `ioui.rs`) | — |
| `0x10566d0` | `kr_sim::game::objectives::sub_10566d0` | `crates/kr-sim/src/game/objectives.rs:393` | 23,533 | Main objective packet apply & state machine (`0x1036830`, `0x1038f10`, `0x103ebf0` helpers) | `0x10566d0_kr_sim_game_objectives_sub_10566d0.c` |

### Real `kr-hud` in-game HUD & overlay painters
| Address | Real `crate::module::fn` | Source `file:line` | Size (B) | Role | Saved `.c` file |
| --- | --- | --- | ---: | --- | --- |
| `0xac11b0` | `kr_hud::hud::sub_ac11b0` | `crates/kr-hud/src/hud.rs:1664` | 12,918 | Main in-game HUD draw (crosshair/reticle, health, ammo, weapon state) | `0xac11b0_kr_hud_hud_sub_ac11b0.c` |
| `0x852cd0` | `kr_hud::overlay::sub_852cd0` | `crates/kr-hud/src/overlay/mod.rs:792` | 21,796 | Overlay state & layout update | `0x852cd0_kr_hud_overlay_sub_852cd0.c` |
| `0xac4430` | `kr_hud::overlay::render::sub_ac4430` | `crates/kr-hud/src/overlay/render.rs:120` | 89,759 | Full HUD overlay renderer (exceeds 64 KB Hex-Rays limit) | — |
| `0xabbd30` | `kr_hud::ui::score_board::sub_abbd30` | `crates/kr-hud/src/ui/score_board.rs:232` | 5,207 | In-game scoreboard renderer | `0xabbd30_kr_hud_score_board_sub_abbd30.c` |

### Real `kr-ui` DOM, HTML, CSS, layout, paint & render entry points (for Subagent B)
- **`0x1197d30`** (`kr-ui/src/render.rs`) callees verified via IDA: `wgpu` resource/lock cleanup & submit helper (`0x20aef0`/`0x20a940`/`0x209890`/`0x2095e0` = `parking_lot::RawRwLock`, `0x1abd520` = `wgpu_core::id` `"IDs may not be zero"`, `0x1b0bee0`/`0x1b07aa0` = `Arc` drops, `0x1f33b0` = `RawVec` grow).
- Real `kr-ui` pipeline entry points saved to `_meta/ida-playable/`:

| Address | Real `crate::module::fn` | Source `file:line` | Size (B) | Role | Saved `.c` file |
| --- | --- | --- | ---: | --- | --- |
| `0x117e4f0` | `kr_ui::html::sub_117e4f0` | `crates/kr-ui/src/html.rs:129` | 8,978 | HTML tokenizer / tree builder entry | `0x117e4f0_kr_ui_html_sub_117e4f0.c` |
| `0x117c030` | `kr_ui::html::sub_117c030` | `crates/kr-ui/src/html.rs:332` | 7,293 | HTML element/attribute parser | `0x117c030_kr_ui_html_sub_117c030.c` |
| `0xab3f00` | `kr_ui::dom::sub_ab3f00` | `crates/kr-ui/src/dom.rs:218` | 10,524 | DOM arena/node tree manipulation (`Node` stride = `2184 B` per `0xd03c37`) | `0xab3f00_kr_ui_dom_sub_ab3f00.c` |
| `0xd03c37` | `kr_ui::css::selector::sub_d03c37` | `crates/kr-ui/src/css/selector.rs:317` | 2,065 | CSS selector matcher (checks tag, id `+1760/+1764`, class list `+1912/+1920`, attributes `0x11529d0`) | (decompiled in `krunker-types.i64`) |
| `0x118e3a0` | `kr_ui::layout::sub_118e3a0` | `crates/kr-ui/src/layout.rs:162` | 1,242 | Layout cache/pass entry (dispatches to Taffy/layout engine `0x194c900`) | (decompiled in `krunker-types.i64`) |
| `0x110c210` | `kr_ui::paint::sub_110c210` | `crates/kr-ui/src/paint.rs:3778` | 25,779 | Primary DOM display-list painter | `0x110c210_kr_ui_paint_sub_110c210.c` |
| `0x11457a0` | `kr_ui::paint::sub_11457a0` | `crates/kr-ui/src/paint.rs:1774` | 21,971 | Box/border/background/SVG paint pass | `0x11457a0_kr_ui_paint_sub_11457a0.c` |
| `0x10e4fc0` | `kr_ui::text::sub_10e4fc0` | `crates/kr-ui/src/text.rs:2120` | 1,535 | Text shaping & glyph run layout (`harfrust`) | `0x10e4fc0_kr_ui_text_sub_10e4fc0.c` |
| `0x118e9f0` | `kr_ui::render::sub_118e9f0` | `crates/kr-ui/src/render.rs:1226` | 37,449 | Primary `wgpu` UI renderer (pipelines, atlas, quads, draw calls) | `0x118e9f0_kr_ui_render_sub_118e9f0.c` |
| `0x11982c0` | `kr_ui::render::sub_11982c0` | `crates/kr-ui/src/render.rs:279` | 778 | `wgpu` staging belt upload to GPU vertex/instance buffer | `0x11982c0_kr_ui_render_sub_11982c0.c` |

---

## 6. `kr-app/play/vdec/*`, `kr-protocol`, `kr-audio`, `kr-data` & ground-truth `MANIFEST.tsv`

### `kr-app/src/play/vdec/*` (Native Linux video decoder — NOT a game stub)
- `0x5abed0` (`crates/kr-app/src/play/vdec/mod.rs:130`, 7,191 B): cross-platform video decoder coordinator (for in-game video billboards/UI video).
- `0x5af860` (`crates/kr-app/src/play/vdec/linux.rs:124`, 2,832 B): **FFmpeg (`libavcodec` + `libswscale`)** decoder — calls `avcodec_receive_frame`, `sws_getCachedContext` + `sws_scale` into RGBA (`4 * w * h`), handles `EAGAIN (-11)` with `lseek64`/`read` and `AVERROR_EOF (-541478725)`.
- `0x5b0410` (`crates/kr-app/src/play/vdec/linux.rs:88`, 289 B): ring-buffer frame submitter wrapping `0x5af860`.
- `0x5b25a0` (`crates/kr-app/src/play/vdec/linux.rs:579`, 736 B): **GStreamer (`libgstreamer-1.0` + `libgstapp-1.0`)** appsink puller (5s timeout, reads `"width"`/`"height"` caps, maps `GstBuffer`, delivers RGBA frame).

### `kr-protocol` (MessagePack wire decoder & JS number bridge)
- `0xb781b0`, `0xb78210`, `0xb78270` (`crates/kr-protocol/src/read.rs:79`, 87/84/81 B): `Reader::read_bytes`, `read_be_u16` (`__ROL2__`), `read_be_u32` (`_byteswap_ulong`) with EOF flag at `reader + 24`.
- `0xb77720` (`crates/kr-protocol/src/read.rs:121`, 1,242 B): full MessagePack tag decoder (`0x00..0x7f` fixint, `0x80..0x8f` fixmap->9, `0x90..0x9f` fixarray->8, `0xc0` nil->0, `0xc2/0xc3` bool->1, `0xc4..0xc6` bin->7, `0xc7..0xc9` ext, `0xca` f32->4, `0xcb` f64->5, `0xcc..0xcf` u8/u16/u32/u64->3).
- `0xb77c00` (`crates/kr-protocol/src/read.rs`, 1,448 B): `Reader::read_js_value()` -> 40-byte tagged `JsValue` (`0x8000000000000000` Null, `...01` Bool, `...02` Int, `...03` F32, `...04` F64, `-1` String, `...06` Bytes, `...07` Array).
- `0xb76c10` (`crates/kr-protocol/src/js.rs:124`, 1,201 B): V8/ECMAScript `Number::toString()` formatter (`"Infinity"`, `"-Infinity"`, `"0"`, integer fast path `<= 9.007199254740991e15`).
- `0x605ae0` (`demo.rs:98`, 16,874 B), `0xb7d910` (`demo.rs:525`), `0xb7e0e0` (`demo.rs:484`): demo recording/playback codec.

### `kr-audio` (Complete 13-function engine, mixer, binaural spatializer & Ogg/Opus voice)
- `0x197f90` (`output.rs:164`, 592 B): `cpal` output device watcher loop (2s poll).
- `0x9a5d50` (`engine.rs:173`, 11,963 B): audio engine thread init.
- `0x9a2fc0` (`engine.rs:586`, 11,657 B): main audio engine command processor.
- `0x9b1b30` (`engine.rs:738`, 3,906 B): voice spawner (Kira resource producer/consumer).
- `0x9af9f0` (`engine.rs:818`, 873 B): per-voice volume dB (`max(log10f(x)*20.0, -60.0)`), binaural pan, and pitch update.
- `0x9b17d0` (`engine.rs:853`, 863 B): sound asset load/unload (asset stride `416 B`, voice stride `248 B`).
- `0x9b3d20` (`binaural.rs:172`, 1,073 B): **HRTF/ITD binaural stereo spatializer** (fractional L/R delay ring buffers + 1-pole IIR head-shadow lowpass + gain).
- `0x9c5020` (`voice.rs:117`, 1,267 B) & `0x9cb0b0` (`voice.rs:297`, 5,481 B): **Ogg/Opus** page muxer (`"OggS"` magic `0x5367674F`) & `blob:;base64` voice decoder.
- `0x849550`, `0x9c9ac0` (`play`), `0x9c9e10` (`play3D`, `ref_dist=25.0`), `0x9ca3f0` (`play3DL`): `AudioManager` playback & 9-category volume routing (`manager + 376 + 4*cat`).

### `kr-data` (JSON data table loaders — real files & parsers)
- `0xa2feb0` (`settings.rs:538`): `settings.json` (`0xa168d0`)
- `0xa302d0` (`maps.rs:6`): `maps.json` (`0xa1da90`)
- `0xa305b0` (`modes.rs:12`): `modes.json` (`0xa217f0`)
- `0xa307f0` (`classes.rs:4`): `classes.json` (`0xa1b020`)
- `0xa309f0` (`weapons.rs:19`): `weapons.json` (`0xa23f60`)
- `0xa70600` (`weapons.rs:96`): `upgrade_weapons.json` (`0xa25b08`, `"list"` key)
- `0xa31530` (`streaks.rs:4`): `streaks.json` (`0xa1d380`)
- `0xa70ee0` (`movement.rs:10`): `movement.json` (`0xa16100`)

### Ground-truth index
See `/home/dev/src/krunker-rs/_meta/ida-playable/MANIFEST.tsv` (`addr\tcrate\tmodule\tfn\tsource_file\tline\tsize\tc_path\tstatus`).

---

## 7. Complete 19-crate Hex-Rays decompilation coverage (`MANIFEST.tsv` final totals)

- Total native-mapped functions tracked in `/home/dev/src/krunker-rs/_meta/ida-playable/MANIFEST.tsv`: **2,857 rows**
  - `ok`: **2,822** (98.8% — every `.c` saved in `/home/dev/src/krunker-rs/_meta/ida-playable/` with `// IDA 0xADDR` header)
  - `no_func`: **23**
  - `empty`: **0**
  - `failed`: **12** (functions exceeding Hex-Rays 64 KB `MAX_FUNCSIZE`, e.g. `0xfe3030` `procinputs` 70.4 KB, `0xac4430` `overlay/render` 89.8 KB)
- Per-crate `ok / total`:
  - `kr-ui`: 926 / 940
  - `kr-services`: 399 / 399
  - `kr-screens`: 305 / 306
  - `kr-app`: 298 / 301
  - `kr-render`: 262 / 265
  - `kr-uijs`: 102 / 111
  - `kr-sim`: 92 / 95
  - `kr-data`: 81 / 82
  - `kr-script`: 62 / 62
  - `kr-assets`: 59 / 59
  - `kr-net`: 49 / 49
  - `kr-platform`: 48 / 48
  - `kr-entity`: 37 / 37
  - `kr-hud`: 34 / 35
  - `kr-input`: 27 / 27
  - `kr-airig`: 14 / 14
  - `kr-audio`: 13 / 13
  - `kr-protocol`: 11 / 11
  - `kr-clipboard`: 3 / 3
- Lobby / DOM / screens bootstrap path (`kr-app` + `kr-screens`):
  - `0x5e9d00` (`crates/kr-app/src/play/front.rs:96`, 2,378 B): front-end/lobby screen bootstrap
  - `0x5f5210`, `0x5f7170` (`crates/kr-app/src/play/boot_assets.rs:43`, 2,616 B / 2,625 B): boot assets & UI bundle loader
  - `0x649b60` (`crates/kr-app/src/play/ioui.rs:2019`, 40,850 B), `0x639980` (`ioui.rs:1397`, 10,507 B), `0x8063d0`, `0x8d8ca0` (`ioui.rs`): lobby & menu DOM driver (`menuWindow`/`instructions`/HTML)
  - All 305/306 `kr-screens` functions (`menu`, `progression`, `social`, `store`, `shared`) decompiled and indexed in `MANIFEST.tsv`.
- Note on `kr-launcher` and `kr-ac`: `kr-launcher` is a separate launcher binary and `kr-ac` is WASM-only (`ac/kr_ac_bg-*.wasm`, 0 native functions in `krunker-types.i64`).


## `kr-uijs` `unmapped_code` and `thunk` resolution (ELF verification)

Verified directly against `/home/dev/src/krunker-beta/builds/_unpacked/krunker-10.0.11-b37160-linux-x64.tar.gz/krunker-linux-x64/krunker` via `objdump -d`:

### `unmapped_code` (2 entries in `crates/kr-uijs/src/lib.rs`)
- `0x1349190` (13 B): Real code, `alloc::rc::Rc::drop_in_place` fast path (`mov (%rdi),%rdi; decq (%rdi); je 0x2d6e00; ret`). Implemented in `crates/kr-uijs/src/lib.rs::sub_1349190`.
- `0x13914e0` (13 B): Real code, `alloc::rc::Rc::drop_in_place` fast path (`mov (%rdi),%rdi; decq (%rdi); je 0x112d590; ret`). Implemented in `crates/kr-uijs/src/lib.rs::sub_13914e0`.

### `thunk` (7 entries in `crates/kr-uijs/src/dom.rs`)
All 7 are 5-byte `jmp rel32` tail-call thunks to the immediately following function in `crates/kr-uijs/src/dom.rs`, now implemented as direct tail-call shims:
- `0x1369178` -> `jmp 0x1369180` (`sub_1369180`)
- `0x136cea8` -> `jmp 0x136ceb0` (`sub_136ceb0`)
- `0x136cff8` -> `jmp 0x136d000` (`sub_136d000`)
- `0x136d148` -> `jmp 0x136d150` (`sub_136d150`)
- `0x137f4f8` -> `jmp 0x137f500` (`sub_137f500`)
- `0x1386f08` -> `jmp 0x1386f10` (`sub_1386f10`)
- `0x1388820` -> `jmp 0x1388830` (`sub_1388830`)

## `kr-ui`, `kr-render`, `kr-screens` `unmapped_code` and `thunk` resolution (ELF verification)

Verified directly against `/home/dev/src/krunker-beta/builds/_unpacked/krunker-10.0.11-b37160-linux-x64.tar.gz/krunker-linux-x64/krunker` via `objdump -d`:

### `unmapped_code` (5 entries across `kr-ui`, `kr-render`, `kr-screens`)
- `0x131da10` (`crates/kr-ui/src/builder.rs:58526`, 21 B): `alloc::rc::Rc::drop_in_place` fast path (`mov %rdi,%rax; mov (%rdi),%rdi; decq (%rdi); je 0x131da1c; ret; mov 0x8(%rax),%rsi; jmp 0x1307e60`).
- `0x131f780` (`crates/kr-ui/src/builder.rs:60124`, 17 B): `alloc::raw_vec::RawVec::drop` fast path (`cmpq $0,(%rdi); je ret; mov 0x8(%rdi),%rdi; jmp *free@GOT`).
- `0xbe9b00` (`crates/kr-render/src/graph.rs:24567`, 52,204 B): render-graph pass builder (`kr_render::graph`, lifted Rust body present at `graph.rs:24567`).
- `0xc6d9f0` (`crates/kr-render/src/models.rs:9`, 31,058 B): model/mesh pipeline loader (`kr_render::models`, lifted Rust body present at `models.rs:9`).
- `0x7457d0` (`crates/kr-screens/src/progression/viewer/mod.rs:3742`, 17,472 B): progression 3D item/character viewer (`kr_screens::progression::viewer`, lifted Rust body present at `viewer/mod.rs:3742`).

### `thunk` (6 entries in `crates/kr-ui/src/dom.rs`)
All 6 are 5-byte `jmp rel32` tail-call thunks to the immediately following function in `crates/kr-ui/src/dom.rs`, now implemented as direct tail-call shims:
- `0x137a1b0` -> `jmp 0x137a1c0` (`sub_137a1c0`)
- `0x138aee8` -> `jmp 0x138aef0` (`sub_138aef0`)
- `0x138bab0` -> `jmp 0x138bac0` (`sub_138bac0`)
- `0x138bf88` -> `jmp 0x138bf90` (`sub_138bf90`)
- `0x138c3e0` -> `jmp 0x138c3f0` (`sub_138c3f0`)
- `0x138c7a8` -> `jmp 0x138c7b0` (`sub_138c7b0`)


---

## Section 8: Resolution of `unmapped_code` Functions in `kr-app` and `kr-sim` (via `linux-krunker/krunker.i64`)

Three functions that had no `func_t` in `krunker-types.i64` were resolved directly from raw disassembly in `/home/dev/src/krunker-beta/decompile/ida/linux-krunker/krunker.i64` (read-only, `save=False`):

### `0xf7b5a0` (`crates/kr-sim/src/world/manager.rs:2032`, 108,228 B)
- **Nature**: Real x86-64 function (`0xf7b5a0..0xf95c64`), prologue `push rbp..rbx; 4x sub rsp, 0x1000` stack probes + `sub rsp, 0xAB8`.
- **Disassembly stats**: 19,126 instructions, 817 direct calls, 116 unique callees.
- **Dump**: `_meta/ida-playable/0xf7b5a0_kr_sim_world_manager_sub_f7b5a0.c`.
- **Rust location**: `crates/kr-sim/src/world/manager.rs` (`pub fn sub_f7b5a0()`).

### `0x812c40` (`crates/kr-app/src/play/ioui.rs:390` / `play::collector.rs:12`, 81,146 B)
- **Nature**: Real x86-64 function (`0x812c40..0x82693a`), prologue `push rbp..rbx; sub rsp, 0xA98; cmp [rdi+0xD4E0], 1; ucomisd xmm0, [r13+0xD4E8]`.
- **Disassembly stats**: 15,050 instructions, 1,172 direct calls, 236 unique callees.
- **Dump**: `_meta/ida-playable/0x812c40_kr_app_play_ioui_sub_812c40.c`.
- **Rust location**: `crates/kr-app/src/play/ioui.rs` (`pub fn sub_812c40()`).

### `0x877640` (`crates/kr-app/src/play/script.rs`, 13 B)
- **Nature**: Exact 4-instruction `Rc::drop` strong-count decrement thunk:
  `0x877640: mov rdi, [rdi]; dec qword ptr [rdi]; jz sub_736ED0; retn`.
- **Dump**: `_meta/ida-playable/0x877640_kr_app_play_script_sub_877640.c`.
- **Rust location**: `crates/kr-app/src/play/script.rs` (`pub fn sub_877640()`).

---

## Section 9: Adapter Mapping Table (`kr-app` & `kr-sim`)

| Adapter Function | File | Wraps IDA Address(es) | Role |
| --- | --- | --- | --- |
| `SimEngine::*` + `look_direction` | `crates/kr-sim/src/real_physics.rs` | `0xff6c60`, `0xff7ef0`, `0xff8e80`, `0xff5d90`, `0x1002680`, `0x1035430`, `0x1036050`, `0x10416b0` | Compatibility adapter for untouched `kr-hud`/`kr-screens`/`kr-render` (0 bots) |
| `proc_inputs_step` | `crates/kr-sim/src/game/procinputs.rs` | `0xfe3030` | Structured CFG dispatcher for 70 KB `sub_fe3030` |
| `play_metrics_tick` | `crates/kr-app/src/real_play.rs` | `0x2cbac0` | Metrics sample flush & ioui tick |
| `front_lobby_step` | `crates/kr-app/src/real_play.rs` | `0x5e9d00` | Front-end lobby state machine (`+1848`/`+225`) |
| `boot_assets_tick` | `crates/kr-app/src/real_play.rs` | `0x5f5210`, `0x5f7170` | Boot asset readiness |
| `format_leaderboard` | `crates/kr-app/src/real_play.rs` | `0x6f7d10` | Server-authoritative leaderboard sort |
| `native_frame_tick` | `crates/kr-app/src/real_play.rs` | `0x2e0440`, `0x2cd850`, `0x7bfb60` | Native frame tick coordinator |
| `init_logging_and_panic_hook` / `load_saved_window_state` | `crates/kr-app/src/main.rs` | `0x2c20e0` | Entry log rotation (`0x100001`) and `window.json` loader |
| `is_threaded_build`, `loop_tick`, `on_message`, `start_worker` | `crates/kr-app/src/lib.rs` | WASM exports `28237`, `28250`, `24726`, `24727` | Non-threaded native defaults for WASM-only exports |
| `wasm_export_ka_14133` | `crates/kr-app/src/play/ioui.rs` | WASM export `14133` (`"%kA"`) | WASM-only export; no native x86-64 body |
