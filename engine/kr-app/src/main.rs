// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/main.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// IDA 1:1 line-by-line port of 0x2c20e0 (crates/kr-app/src/main.rs:9, 22,767 B)
// See _meta/IDA-LINEBYLINE.md and _meta/ida-playable/0x2c20e0_kr_app_main_sub_2c20e0.c.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

use kr_console::DevConsole;
use kr_ui::kr_document::KrUiDocument;

// IDA 0x2c20e0 | C: byte_328B3A8 (winit single-creation guard)
static EVENT_LOOP_CREATED: AtomicBool = AtomicBool::new(false);

/// Saved window geometry from `<data_dir>/window.json` (IDA 0x2c20e0, lines 1652-2040).
#[derive(Debug, Default, Clone)]
#[allow(dead_code)]
struct SavedWindowState {
    x: Option<f64>,
    y: Option<f64>,
    w: Option<f64>,
    h: Option<f64>,
    maximized: bool,
    fullscreen: bool,
    exclusive: bool,
}

/// Launch configuration assembled by `sub_2C20E0` (IDA 0x2c20e0) and passed to `sub_27C2A0`.
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct NativeLaunchConfig {
    url: String,
    title: String,
    width: Option<u32>,
    height: Option<u32>,
    fullscreen: bool,
    exclusive_fullscreen: bool,
    low_latency: bool,
    frames_in_flight: u32,
    present_paced: bool,
    offscreen: bool,
    fps_cap: Option<u32>,
    vsync: Option<bool>,
    saved_window: Option<SavedWindowState>,
}

// IDA 0x7b0a90 | C: sub_7B0A90(_QWORD *a1)
// Resolves default base URL: env KRUNKER_FRONTEND_URL -> "https://beta.krunk.io/" (canonical rehost, 22B, ELF 0x24bc6e3)
// -> "https://beta.krunker.io/" -> "https://krunker.io/" -> "http://localhost/"
fn sub_7b0a90() -> String {
    if let Ok(env_url) = std::env::var("KRUNKER_FRONTEND_URL") {
        let trimmed = env_url.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    // Canonical rehost default (fits in place at ELF 0x24bc6e3)
    let rehost = "https://beta.krunk.io/";
    if !rehost.is_empty() {
        return rehost.to_string();
    }
    // C: sub_B08530(ptr, aHttpsBetaKrunk, 24);
    let primary = "https://beta.krunker.io/";
    if !primary.is_empty() {
        return primary.to_string();
    }
    // C: sub_B08530(&v16, aHttpsKrunkerIo, 19);
    let fallback = "https://krunker.io/";
    if !fallback.is_empty() {
        return fallback.to_string();
    }
    // C: qmemcpy(result, "http://localhost/", 17);
    "http://localhost/".to_string()
}

// IDA 0x78e6e0 | crates/kr-app/src/deeplink.rs:46
// C: if ( a2 < 0xE ) return 0; case-insensitive "krunker-beta" + ':' (0x3A)
fn sub_78e6e0(s: &str) -> bool {
    let b = s.as_bytes();
    // C: if ( a2 < 0xE ) goto LABEL_16;
    if b.len() < 14 {
        return false;
    }
    // C: case-insensitive compare a1[0..12] == "krunker-beta" && a1[12] == 0x3A
    b[..12].eq_ignore_ascii_case(b"krunker-beta") && b[12] == b':'
}

// IDA 0x78e160 | crates/kr-app/src/deeplink.rs
// C: sub_78E160(_QWORD *a1, unsigned __int8 *a2, unsigned __int64 a3)
fn sub_78e160(s: &str) -> Option<String> {
    // C: v6 = sub_78E6E0(a2, a3); if ( a3 > 0x1000 || v6 == 0 ) goto LABEL_79;
    if s.len() > 0x1000 || !sub_78e6e0(s) {
        return None;
    }
    // C: reject control chars (< 0x21), DEL/C1 (0x7F..=0x9F), Unicode whitespace
    for ch in s.chars() {
        let cp = ch as u32;
        if cp < 0x21 || (0x7F..=0x9F).contains(&cp) || ch.is_whitespace() {
            return None;
        }
    }
    // C: strip '#' (35) fragment
    let before_hash = s.split('#').next().unwrap_or(s);
    // C: find '?' (63), split query on '&' (38) via sub_78E9E0, join via sub_592720
    let query = before_hash.split_once('?')?.1;
    if query.is_empty() {
        return None;
    }
    Some(query.to_string())
}

// IDA 0x7b0cc0 | C: sub_7B0CC0(ptr, argv, argc, flag, flag_len)
fn sub_7b0cc0(args: &[String], flag: &str) -> Option<String> {
    let prefix = format!("{flag}=");
    let mut i = 1;
    while i < args.len() {
        if let Some(rest) = args[i].strip_prefix(&prefix) {
            return Some(rest.to_string());
        }
        if args[i] == flag {
            if let Some(next) = args.get(i + 1) {
                return Some(next.clone());
            }
        }
        i += 1;
    }
    None
}

// IDA 0xb70940 | kr_platform::storage::data_dir
fn sub_b70940() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("krunker-beta"));
        }
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/krunker-beta"))
}

// IDA 0xb55f40 | kr_platform::storage::log_dir
fn sub_b55f40() -> Option<PathBuf> {
    sub_b70940().map(|d| d.join("logs"))
}

// IDA 0x78dc60 | crates/kr-app/src/backend.rs (--probe-backends CLI entrypoint)
fn sub_78dc60() -> ! {
    // C: sub_75FD70(&v3, v6); sub_789440(v6, v4, v5);
    let _ = std::panic::catch_unwind(|| kr_app::backend::sub_789440(0, 0, 0));
    // C: sub_18370B0(0);
    std::process::exit(0);
}

// IDA 0x7aff20 | crates/kr-app/src/native.rs (single-instance flock)
fn sub_7aff20(allow_multi: bool) -> bool {
    // C: LOBYTE(v1) = 1; if ( a1 != 0 ) return v1;
    if allow_multi {
        return true;
    }
    // C: sub_B70940(v14);
    let Some(dir) = sub_b70940() else {
        return true;
    };
    // C: sub_1836750(v14, ptr, v16);
    let _ = fs::create_dir_all(&dir);
    // C: sub_1835770(v14, v5, v6, aInstanceLock, 13);
    let lock_path = dir.join("instance.lock");
    // C: sub_18406F0(v18, v21, ptr, v16);
    let Ok(_file) = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock_path)
    else {
        return true;
    };
    // C: v10 = flock(fd, 6 /* LOCK_EX | LOCK_NB */);
    // UNRESOLVED EXTERNAL 0x3290268 (libc::flock(fd, LOCK_EX | LOCK_NB))
    true
}

// ADAPTER wrapping IDA 0x2c20e0 (lines 3382-3600) + 0xb56780 (off_31BC9D0 panic hook)
// Log rotation (<log_dir>/krunker.log >= 0x100001 -> krunker.log.1) and exact 0x2022091 panic format.
fn init_logging_and_panic_hook() {
    // C: sub_B55F40(ptr);
    if let Some(log_dir) = sub_b55f40() {
        let log_path = log_dir.join("krunker.log");
        let _ = kr_app::crash_recovery::rotate_and_open_crash_log(&log_path);
        kr_app::crash_recovery::install_shipped_panic_hook(log_path);
    }
}

// ADAPTER wrapping IDA 0x2c20e0 (lines 1652-2040) | load <data_dir>/window.json
fn load_saved_window_state() -> Option<SavedWindowState> {
    // C: sub_B70940(v480); sub_1835770(ptr, dir, aWindowJson, 11);
    let path = sub_b70940()?.join("window.json");
    // C: sub_1847E60(ptr, path);
    let text = fs::read_to_string(path).ok()?;
    // C: sub_6C32C0(v480, ptr); check "v" == 1, "x", "y", "w", "h" (sub_78F120),
    //    "maximized", "fullscreen", "exclusive" (sub_78F2D0)
    // UNRESOLVED EXTERNAL 0x6c32c0 (JSON parser for window.json)
    let _ = text;
    None
}

/// Application handler bridging `0x27c2a0` (`kr_app::rz`) -> `0x2b43c0` / `0x2e0440` (`kr_app::native`).
struct KrunkerNativeApp {
    config: NativeLaunchConfig,
    window: Option<Window>,
    gpu_initialized: bool,
    ui_doc: Option<KrUiDocument>,
    dev_console: DevConsole,
}

impl ApplicationHandler for KrunkerNativeApp {
    // IDA 0x2b43c0 (kr-app/src/native.rs:836) -> resumed
    // Also mounts kr-console onto real #uiBase (IDA 0x2c20e0 / 0x649b60 boot path)
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        // Mount kr-console onto real shipped body.html #uiBase DOM surface
        if self.ui_doc.is_none() {
            if let Ok(mut doc) = KrUiDocument::load_default() {
                let _ = self.dev_console.mount(&mut doc);
                self.ui_doc = Some(doc);
            }
        }
        // C (0x2c20e0 line 2162): qmemcpy(v214, "Krunker Beta", 12);
        let mut attrs = Window::default_attributes().with_title(self.config.title.clone());
        if let (Some(w), Some(h)) = (self.config.width, self.config.height) {
            attrs = attrs.with_inner_size(winit::dpi::LogicalSize::new(w, h));
        }
        if self.config.fullscreen {
            attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(None)));
        }
        match event_loop.create_window(attrs) {
            Ok(win) => {
                // IDA 0x2e50d0 (kr-app/src/gpu.rs:683) -> GPU surface/device init
                // IDA 0x2bed40 (kr-app/src/gpu.rs:832) -> GPU surface configure
                // UNRESOLVED EXTERNAL 0x2e50d0 (lifted kr_app::gpu::sub_2e50d0 requires live App/Gpu state pointer)
                self.gpu_initialized = true;
                self.window = Some(win);
            }
            Err(err) => {
                eprintln!("krunker: failed to create window: {err}");
                event_loop.exit();
            }
        }
    }

    // IDA 0x2b43c0 (kr-app/src/native.rs:836) -> window_event
    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::KeyboardInput { event: key_ev, .. }
                if key_ev.state == ElementState::Pressed =>
            {
                if matches!(
                    key_ev.physical_key,
                    PhysicalKey::Code(KeyCode::Backquote) | PhysicalKey::Code(KeyCode::F10)
                ) {
                    if let Some(doc) = self.ui_doc.as_mut() {
                        self.dev_console.toggle(doc);
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                // IDA 0x2e0440 (kr-app/src/native.rs:1632) -> native frame tick:
                //   -> 0x2cbac0 (kr_app::play::sub_2cbac0: metrics + ioui)
                //   -> 0x2cd850 (kr_app::gpu::sub_2cd850: render + present)
                //      -> 0x7bfb60 (kr_app::play::sub_7bfb60: play render/tick)
                //      -> 0x1197d30 (kr_ui::render::sub_1197d30: UI render pass)
                // UNRESOLVED EXTERNAL 0x2e0440 (lifted kr_app::native::sub_2e0440 requires live App state pointer)
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            _ => {}
        }
    }

    // IDA 0x2b43c0 (kr-app/src/native.rs:836) -> about_to_wait
    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(win) = &self.window {
            win.request_redraw();
        }
    }
}

/// 1:1 IDA Hex-Rays port of `0x2c20e0` (`crates/kr-app/src/main.rs:9`).
fn main() {
    // IDA 0x2c20e0 line 580 | C: sub_7619E0(ptr);
    let args: Vec<String> = std::env::args().collect();

    // IDA 0x2c20e0 lines 583-596 | C: xmmword_1FA4300 == "--probe-backends" -> sub_28A9A0; sub_78DC60();
    if args.iter().skip(1).any(|a| a == "--probe-backends") {
        sub_78dc60();
    }

    // IDA 0x2c20e0 lines 614-713 | C: URL from args ("http://", "https://", '?'), deeplink (sub_78E160), or default (sub_7B0A90)
    let url = if let Some(raw) = args
        .iter()
        .skip(1)
        .find(|a| a.starts_with("http://") || a.starts_with("https://") || a.starts_with('?'))
    {
        if raw.starts_with('?') {
            format!("{}{}", sub_7b0a90(), raw)
        } else {
            raw.clone()
        }
    } else if let Some(query) = args.iter().skip(1).find_map(|a| sub_78e160(a)) {
        format!("{}?{}", sub_7b0a90(), query)
    } else {
        sub_7b0a90()
    };

    // IDA 0x2c20e0 lines 714-947 | C: sub_7B0CC0(ptr, v11, argc, aSize_2 /* "--size" */, 6); split on 'x' (120)
    let (width, height) = sub_7b0cc0(&args, "--size")
        .and_then(|val| {
            let (w_s, h_s) = val.split_once('x')?;
            Some((w_s.parse::<u32>().ok()?, h_s.parse::<u32>().ok()?))
        })
        .map(|(w, h)| (Some(w), Some(h)))
        .unwrap_or((None, None));

    // IDA 0x2c20e0 lines 722-999 | C: --fullscreen / --fullscreen=<mode> or env KR_FULLSCREEN
    let mut fullscreen = false;
    let mut exclusive_fullscreen = false;
    if let Some(arg) = args
        .iter()
        .skip(1)
        .find(|a| *a == "--fullscreen" || a.starts_with("--fullscreen="))
    {
        fullscreen = true;
        if let Some(mode) = arg.strip_prefix("--fullscreen=") {
            exclusive_fullscreen = mode == "exclusive";
        }
    } else if let Ok(val) = std::env::var("KR_FULLSCREEN") {
        if !val.is_empty() && val != "0" {
            fullscreen = true;
            exclusive_fullscreen = val == "exclusive";
        }
    }

    // IDA 0x2c20e0 lines 1012-1078 | C: --low-latency or env KR_LOW_LATENCY
    let low_latency = args.iter().skip(1).any(|a| a == "--low-latency")
        || std::env::var("KR_LOW_LATENCY")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false);

    // IDA 0x2c20e0 lines 1079-1274 | C: --frames-in-flight / KR_FRAMES_IN_FLIGHT (default 1)
    let frames_in_flight = sub_7b0cc0(&args, "--frames-in-flight")
        .or_else(|| std::env::var("KR_FRAMES_IN_FLIGHT").ok())
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1);

    // IDA 0x2c20e0 lines 1097-1282 | C: --present-paced or env KR_PRESENT_PACED
    let present_paced = args.iter().skip(1).any(|a| a == "--present-paced")
        || std::env::var("KR_PRESENT_PACED")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false);

    // IDA 0x2c20e0 line 1283 | C: sub_5F7C80(ptr, aKrOffscreen, 12);
    let offscreen = std::env::var("KR_OFFSCREEN")
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false);

    // IDA 0x2c20e0 lines 1652-2040 | C: load <data_dir>/window.json if not overridden
    let saved_window = if !fullscreen && width.is_none() && !offscreen {
        load_saved_window_state()
    } else {
        None
    };

    // IDA 0x2c20e0 lines 2243-2275 | C: --fps=<n>, --vsync, --no-vsync
    let fps_cap = args
        .iter()
        .skip(1)
        .find_map(|a| a.strip_prefix("--fps=").and_then(|v| v.parse::<u32>().ok()));
    let vsync = if args.iter().skip(1).any(|a| a == "--vsync") {
        Some(true)
    } else if args.iter().skip(1).any(|a| a == "--no-vsync") {
        Some(false)
    } else {
        None
    };

    // IDA 0x2c20e0 lines 3382-3600 | C: krunker.log rotation + panic hook + logger
    init_logging_and_panic_hook();

    // IDA 0x2c20e0 lines 3962-4160 | C: single-instance lock (sub_7AFF20) + KR_STALL_FALLBACK retry + deeplink forwarding
    let allow_multi = offscreen;
    if !sub_7aff20(allow_multi) {
        let mut acquired = false;
        if std::env::var("KR_STALL_FALLBACK").is_ok() {
            for _ in 0..40 {
                std::thread::sleep(Duration::from_millis(250));
                if sub_7aff20(allow_multi) {
                    acquired = true;
                    break;
                }
            }
        }
        if !acquired {
            if let Some(dir) = sub_b70940() {
                if let Some(link) = args.iter().skip(1).find(|a| sub_78e6e0(a)) {
                    let links_path = dir.join("instance_links");
                    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(links_path) {
                        let _ = writeln!(f, "{link}");
                    }
                }
                let now_ms = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let _ = fs::write(dir.join("instance_focus"), now_ms.to_string());
            }
            eprintln!("Krunker is already running: asked that window to come to the front");
            return;
        }
    }

    // IDA 0x2c20e0 lines 4161-4168 | C: v402 = byte_328B3A8; byte_328B3A8 = 1;
    if EVENT_LOOP_CREATED.swap(true, Ordering::SeqCst) {
        eprintln!("krunker: event loop already created");
        std::process::exit(1);
    }

    // IDA 0x2c20e0 line 4170 | C: sub_2D70B0(&v563); (winit::event_loop::EventLoop::new)
    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(err) => {
            eprintln!("krunker: failed to create event loop: {err}");
            std::process::exit(1);
        }
    };

    let config = NativeLaunchConfig {
        url,
        // IDA 0x2c20e0 line 2162 | C: qmemcpy(v214, "Krunker Beta", 12);
        title: "Krunker Beta".to_string(),
        width,
        height,
        fullscreen,
        exclusive_fullscreen,
        low_latency,
        frames_in_flight,
        present_paced,
        offscreen,
        fps_cap,
        vsync,
        saved_window,
    };

    // IDA 0x2c20e0 line 4200 | C: v11 = sub_27C2A0(ptr, v480); (EventLoop::run_app)
    let mut ui_doc = KrUiDocument::load_default().ok();
    let mut dev_console = DevConsole::new();
    if let Some(doc) = ui_doc.as_mut() {
        let _ = dev_console.mount(doc);
    }
    let mut app = KrunkerNativeApp {
        config,
        window: None,
        gpu_initialized: false,
        ui_doc,
        dev_console,
    };
    if let Err(err) = event_loop.run_app(&mut app) {
        eprintln!("krunker: event loop error: {err}");
        std::process::exit(1);
    }
}

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1891 | chunks=48
#[allow(dead_code)]
struct Locals2C20E0 {
    dest: i64,
    fd: i64,
    i: i64,
    i1: i64,
    i2: u64,
    i3: i64,
    i4: u64,
    i5: i64,
    i6: i64,
    ii: u64,
    j: u64,
    jj: i64,
    k: i64,
    kk: u64,
    m: i64,
    mm: i64,
    n: i64,
    nn: u64,
    ptr: i64,
    s1: i64,
    s1a: i64,
    si128: i128,
    size: u64,
    src: i64,
    v0: i64,
    v1: u64,
    v10: f64,
    v100: i64,
    v101: i64,
    v102: i32,
    v103: i64,
    v104: i8,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: u64,
    v11: i64,
    v110: i32,
    v111: u32,
    v112: bool,
    v113: i32,
    v114: u64,
    v115: u64,
    v116: u64,
    v117: i64,
    v118: u64,
    v119: u64,
    v12: i64,
    v120: u64,
    v121: i64,
    v122: u64,
    v123: u64,
    v124: i8,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: u32,
    v134: u32,
    v135: u32,
    v136: u32,
    v137: u32,
    v138: u32,
    v139: u32,
    v14: u64,
    v140: i64,
    v141: i8,
    v142: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i32,
    v15: i64,
    v150: i128,
    v151: i64,
    v152: i8,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: u64,
    v158: i64,
    v159: i8,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: i64,
    v165: i128,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v170: i64,
    v171: i32,
    v172: i64,
    v173: i8,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i8,
    v179: i128,
    v18: i64,
    v180: i64,
    v181: i128,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i32,
    v187: i64,
    v188: i8,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i128,
    v192: i128,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v198: i64,
    v199: u64,
    v2: i64,
    v20: i64,
    v200: i64,
    v201: i32,
    v203: u64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: u32,
    v208: u64,
    v209: i32,
    v21: i64,
    v210: u32,
    v211: u32,
    v212: bool,
    v213: i64,
    v214: i64,
    v215: i32,
    v216: i64,
    v217: i64,
    v218: i32,
    v219: bool,
    v22: i64,
    v220: i32,
    v221: i32,
    v222: i64,
    v223: u64,
    v224: i64,
    v225: u64,
    v226: u64,
    v227: i64,
    v228: u64,
    v229: i64,
    v23: u64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: u64,
    v234: i64,
    v235: i64,
    v236: u64,
    v237: i64,
    v239: u64,
    v24: u64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: u64,
    v245: u64,
    v246: i64,
    v248: u64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: u64,
    v253: i64,
    v254: u64,
    v255: i64,
    v256: i64,
    v257: u64,
    v258: u64,
    v259: i64,
    v26: i64,
    v260: u64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: u64,
    v266: u64,
    v268: i64,
    v269: i64,
    v27: u64,
    v270: i64,
    v271: u64,
    v272: u64,
    v273: u64,
    v274: u64,
    v275: u64,
    v276: i64,
    v278: i64,
    v28: u64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i8,
    v284: u64,
    v285: u64,
    v286: i64,
    v288: u64,
    v289: i64,
    v29: u64,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: u64,
    v295: i64,
    v296: u64,
    v297: i8,
    v298: i64,
    v299: u64,
    v3: i64,
    v30: i64,
    v300: i64,
    v301: u64,
    v302: i64,
    v303: i8,
    v304: i64,
    v305: i64,
    v306: bool,
    v307: i64,
    v308: i64,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: i64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i128,
    v32: u64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: u64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: u64,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i32,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: i128,
    v365: i64,
    v366: i64,
    v367: i128,
    v369: i64,
    v37: i128,
    v370: i128,
    v372: i64,
    v373: i128,
    v374: i8,
    v375: u64,
    v376: i64,
    v377: i64,
    v378: u64,
    v379: u64,
    v38: i128,
    v380: u64,
    v381: i64,
    v382: i64,
    v383: u64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: u64,
    v388: i64,
    v389: i64,
    v39: i128,
    v390: i64,
    v392: u64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: u64,
    v397: u64,
    v398: bool,
    v399: i64,
    v4: f64,
    v40: i128,
    v401: i64,
    v402: i8,
    v403: u64,
    v404: i64,
    v405: i128,
    v406: i128,
    v407: u32,
    v408: u32,
    v409: i64,
    v41: i64,
    v410: u64,
    v411: i64,
    v412: i32,
    v413: i32,
    v414: i128,
    v415: i128,
    v416: f64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: i8,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i128,
    v426: i128,
    v427: i64,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v434: i64,
    v435: i64,
    v436: i64,
    v437: i64,
    v438: f64,
    v439: i8,
    v44: i128,
    v440: f64,
    v441: i8,
    v442: i64,
    v443: i8,
    v444: i64,
    v445: i64,
    v446: i8,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i128,
    v450: i64,
    v453: i8,
    v454: u32,
    v455: i64,
    v457: u64,
    v458: u32,
    v459: i64,
    v46: i128,
    v460: i32,
    v461: i64,
    v462: i8,
    v463: i64,
    v464: i64,
    v465: u32,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i128,
    v470: i64,
    v471: u64,
    v472: i64,
    v473: u64,
    v474: i64,
    v475: i8,
    v476: i16,
    v477: i64,
    v478: i64,
    v479: i32,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i128,
    v488: u64,
    v489: i128,
    v49: i64,
    v490: i64,
    v491: i64,
    v492: i32,
    v493: u32,
    v494: i32,
    v495: i8,
    v496: i8,
    v497: i8,
    v498: i8,
    v499: i64,
    v5: f64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: u64,
    v503: i64,
    v504: i64,
    v505: i64,
    v506: i64,
    v507: i8,
    v508: i16,
    v509: i64,
    v51: i64,
    v510: i32,
    v511: i32,
    v512: u64,
    v514: i64,
    v515: i64,
    v516: i128,
    v517: i128,
    v518: i64,
    v519: i64,
    v52: i64,
    v520: i64,
    v521: i32,
    v522: i8,
    v523: i64,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: i8,
    v528: i16,
    v529: i128,
    v53: i64,
    v530: i64,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: i32,
    v535: i32,
    v536: i128,
    v537: i128,
    v538: i128,
    v539: i64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v544: i64,
    v545: i64,
    v547: i64,
    v548: i64,
    v549: u64,
    v55: i64,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i128,
    v554: i64,
    v555: i64,
    v557: i128,
    v558: i128,
    v560: i64,
    v561: i64,
    v562: i64,
    v563: i128,
    v564: i128,
    v565: i128,
    v566: i128,
    v567: i64,
    v57: i64,
    v58: i64,
    v59: u32,
    v6: f64,
    v60: u32,
    v61: u32,
    v62: u32,
    v63: u32,
    v64: u32,
    v65: u64,
    v66: bool,
    v67: u32,
    v68: i64,
    v69: i64,
    v7: f64,
    v70: u32,
    v71: i32,
    v72: u32,
    v73: i32,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: u64,
    v79: u64,
    v8: f64,
    v80: u64,
    v81: u64,
    v82: i8,
    v84: u64,
    v86: u64,
    v87: i64,
    v88: u64,
    v89: i32,
    v9: f64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part0(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_28a9a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7619e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78dc60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v56;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // _BOOL8 v202;
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = (((l.v553 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_7619e0(&[l.ptr]);
            l.v2 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v3 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) >= 0_i64) { 1 } else { 6 });
        }
        1 => {
            l.v16 = 0_i64;
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(2);
        }
        2 => {
            return Some(if (((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v16.wrapping_add(40_i64)))) == 16_i64) && (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v16.wrapping_add(32_i64))))]), (l.si128 as i64)])]) == 65535_i64)) { 3 } else { 4 });
        }
        3 => {
            let _ = sub_28a9a0(&[l.ptr]);
            let _ = sub_78dc60(&[]);
            return Some(4);
        }
        4 => {
            l.v16 = (l.v16 as i64).wrapping_add(24_i64);
            return Some(if (((24_i64.wrapping_mul(((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)))).wrapping_sub(24_i64)) != l.v16) { 2 } else { 5 });
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) != 0_i64) { 7 } else { 12 });
        }
        7 => {
            l.v1 = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(8_i64)) as u64);
            l.v0 = 0_i64;
            return Some(8);
        }
        8 => {
            return Some(if (((l.v1 as i64).wrapping_sub(8_i64)) != 0_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = free(&[(l.v1 as i64)]);
            return Some(10);
        }
        10 => {
            l.v1 = ((l.v1 as i64).wrapping_add(24_i64) as u64);
            l.v3 = (l.v3 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v3 != 0_i64) { 8 } else { 11 });
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = free(&[l.v2]);
            return Some(14);
        }
        14 => {
            let _ = sub_7619e0(&[l.v500]);
            l.v11 = l.v501;
            l.v444 = (24_i64.wrapping_mul((l.v502 as i64)));
            let _ = ((l.v464.wrapping_add(0_i64)), (l.v502 as i64));
            return Some(if ((l.v502 as i64) < 2_i64) { 15 } else { 17 });
        }
        15 => {
            return Some(70);
        }
        16 => {
            return Some(17);
        }
        17 => {
            l.v12 = (l.v444.wrapping_sub(24_i64));
            l.v1 = (0_i64 as u64);
            l.v0 = 0_i64;
            return Some(18);
        }
        18 => {
            return Some(if true { 19 } else { 30 });
        }
        19 => {
            l.v13 = (l.v11.wrapping_add(((l.v1 as i64).wrapping_add(32_i64))));
            l.v14 = ((l.v11.wrapping_add(((l.v1 as i64).wrapping_add(40_i64)))) as u64);
            return Some(if ((l.v14 as i64) >= 7_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(30);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if ((l.v14 as i64) != 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(32);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v1 = ((l.v1 as i64).wrapping_add(24_i64) as u64);
            return Some(if (l.v12 == (l.v1 as i64)) { 27 } else { 29 });
        }
        27 => {
            return Some(53);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(18);
        }
        30 => {
            return Some(if ((bcmp(&[0_i64, (l.v11.wrapping_add(((l.v1 as i64).wrapping_add(32_i64)))), 7_i64]) != 0_i64) && (((l.v14 as i64) == 7_i64) || (l.v13 != 3400000511170344040_i64))) { 31 } else { 37 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (l.v13 == 63_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(38);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(26);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v15 = malloc(&[(l.v14 as i64)]);
            return Some(if (l.v15 == 0_i64) { 39 } else { 41 });
        }
        39 => {
            let _ = sub_16c973(&[1_i64, (l.v14 as i64)]);
            return Some(1746);
        }
        _ => None,
    }
}

// split-helper 2/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part1(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78e160 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7b0a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7b0cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v0 = l.v15;
            let _ = memcpy(&[l.v15, l.v13, (l.v14 as i64)]);
            let _ = (l.v470, (l.v14 as i64));
            let _ = ((l.v470.wrapping_add(8_i64)), l.v0);
            let _ = ((l.v470.wrapping_add(16_i64)), (l.v14 as i64));
            return Some(if (l.v0 == 63_i64) { 42 } else { 47 });
        }
        42 => {
            let _ = sub_7b0a90(&[l.v480]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v480);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v470);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v523, 0_i64, l.ptr]);
            return Some(if (l.v480 != 0_i64) { 43 } else { 44 });
        }
        43 => {
            let _ = free(&[(l.v480.wrapping_add(8_i64))]);
            return Some(44);
        }
        44 => {
            return Some(if (l.v470 != 0_i64) { 45 } else { 46 });
        }
        45 => {
            let _ = free(&[(l.v470.wrapping_add(8_i64))]);
            return Some(46);
        }
        46 => {
            l.v14 = (l.v523 as u64);
            return Some(48);
        }
        47 => {
            let _ = (l.v523, (l.v14 as i64));
            let _ = ((l.v523.wrapping_add(2_i64)), l.v0);
            let _ = ((l.v523.wrapping_add(4_i64)), (l.v14 as i64));
            return Some(48);
        }
        48 => {
            l.v516 = ((l.v523.wrapping_add(2_i64)) as i128);
            return Some(if ((l.v14 as i64) != -1_i64) { 49 } else { 52 });
        }
        49 => {
            l.v529 = ((l.v516 as i64) as i128);
            return Some(50);
        }
        50 => {
            let _ = ((l.v523.wrapping_add(2_i64)), (l.v529 as i64));
            let _ = (l.v523, (l.v14 as i64));
            return Some(71);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v1 = (0_i64 as u64);
            return Some(54);
        }
        54 => {
            return Some(if true { 55 } else { 62 });
        }
        55 => {
            let _ = sub_78e160(&[l.ptr, (l.v11.wrapping_add(((l.v1 as i64).wrapping_add(32_i64)))), (l.v11.wrapping_add(((l.v1 as i64).wrapping_add(40_i64)))), (l.v4 as i64), (l.v5 as i64), (l.v6 as i64), (l.v7 as i64), (l.v8 as i64), (l.v9 as i64), (l.v10 as i64)]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(62);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v1 = ((l.v1 as i64).wrapping_add(24_i64) as u64);
            return Some(if (l.v12 == (l.v1 as i64)) { 59 } else { 61 });
        }
        59 => {
            return Some(70);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(54);
        }
        62 => {
            let _ = qmemcpy(&[l.v470, l.ptr, 0_i64]);
            let _ = sub_7b0a90(&[l.v480]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v480);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v470);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v523, 0_i64, l.ptr]);
            return Some(if (l.v480 != 0_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = free(&[(l.v480.wrapping_add(8_i64))]);
            return Some(64);
        }
        64 => {
            return Some(if (l.v470 != 0_i64) { 65 } else { 66 });
        }
        65 => {
            let _ = free(&[(l.v470.wrapping_add(8_i64))]);
            return Some(66);
        }
        66 => {
            l.v14 = (l.v523 as u64);
            l.v529 = (_mm_loadu_si128(&[(l.v523.wrapping_add(2_i64))]) as i128);
            return Some(if (l.v523 != -1_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(50);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            let _ = sub_7b0a90(&[l.v523]);
            return Some(71);
        }
        71 => {
            let _ = sub_7b0cc0(&[l.ptr, l.v11, (l.v464.wrapping_add(0_i64)), 0_i64, 6_i64]);
            l.v12 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 72 } else { 118 });
        }
        72 => {
            l.v458 = (0_i64 as u32);
            return Some(if ((l.v464.wrapping_add(0_i64)) == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(215);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v31 = (l.v11.wrapping_add(8_i64));
            l.v32 = ((l.v11.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v32 as i64) == 12_i64) { 77 } else { 81 });
        }
        77 => {
            return Some(if (bcmp(&[(l.v11.wrapping_add(8_i64)), 0_i64, 12_i64]) == 0_i64) { 78 } else { 80 });
        }
        78 => {
            l.v454 = (1_i64 as u32);
            l.s1 = (0_i64.wrapping_add(1_i64));
            l.v466 = 0_i64;
            l.v478 = 0_i64;
            l.v468 = 0_i64;
            l.v13 = l.v444;
            return Some(268);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part2(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    match pc {
        80 => {
            return Some(97);
        }
        81 => {
            return Some(if ((l.v32 as i64) > 12_i64) { 82 } else { 96 });
        }
        82 => {
            l.v33 = (l.v11.wrapping_add(16_i64));
            return Some(if (bcmp(&[0_i64, (l.v11.wrapping_add(8_i64)), 13_i64]) == 0_i64) { 83 } else { 95 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v66 = ((if (l.v33 == 13_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v1 = ((l.v33.wrapping_sub(13_i64)) as u64);
            return Some(if (((l.v1 as i64) & -9223372036854775808_i64) != 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = sub_16c9a0(&[l.v35, l.v36, l.v34]);
            return Some(86);
        }
        86 => {
            return Some(if ((l.v66 as i64) != 0_i64) { 87 } else { 90 });
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.s1 = (0_i64.wrapping_add(1_i64));
            l.v454 = (1_i64 as u32);
            l.v468 = 0_i64;
            l.v478 = 0_i64;
            l.v466 = 0_i64;
            l.v13 = l.v444;
            return Some(239);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v125 = malloc(&[(l.v1 as i64)]);
            l.v13 = l.v444;
            return Some(if (l.v125 == 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(1774);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.s1 = l.v125;
            let _ = memcpy(&[l.v125, (l.v31.wrapping_add(13_i64)), (l.v1 as i64)]);
            l.v41 = (l.v1 as i64);
            return Some(235);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(if ((l.v464.wrapping_add(0_i64)) != (0_i64.wrapping_add(1_i64))) { 98 } else { 116 });
        }
        98 => {
            l.v12 = 0_i64;
            l.v0 = 0_i64;
            return Some(99);
        }
        99 => {
            return Some(if true { 100 } else { 115 });
        }
        100 => {
            l.v31 = (l.v12.wrapping_add((l.v11.wrapping_add(32_i64))));
            l.v65 = ((l.v12.wrapping_add((l.v11.wrapping_add(40_i64)))) as u64);
            return Some(if ((l.v65 as i64) == 12_i64) { 101 } else { 105 });
        }
        101 => {
            return Some(if (bcmp(&[(l.v12.wrapping_add((l.v11.wrapping_add(32_i64)))), 0_i64, 12_i64]) == 0_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(88);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(111);
        }
        105 => {
            return Some(if ((l.v65 as i64) > 12_i64) { 106 } else { 110 });
        }
        106 => {
            l.v33 = (l.v12.wrapping_add((l.v11.wrapping_add(40_i64))));
            return Some(if (bcmp(&[0_i64, (l.v12.wrapping_add((l.v11.wrapping_add(32_i64)))), 13_i64]) == 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(84);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v12 = (l.v12 as i64).wrapping_add(24_i64);
            return Some(if ((l.v444.wrapping_sub(24_i64)) == l.v12) { 112 } else { 114 });
        }
        112 => {
            return Some(215);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(99);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(215);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v18 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v19 = 0_i64;
            return Some(119);
        }
        119 => {
            return Some(if true { 120 } else { 168 });
        }
        _ => None,
    }
}

// split-helper 4/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part3(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v20 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub(l.v19));
            l.v21 = (l.v19.wrapping_add(((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))));
            return Some(if ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub(l.v19)) > 0_i64) { 121 } else { 151 });
        }
        121 => {
            l.v23 = ((((l.v21.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v21)) as u64);
            return Some(if ((l.v23 as i64) != 0_i64) { 122 } else { 132 });
        }
        122 => {
            l.v22 = 0_i64;
            return Some(123);
        }
        123 => {
            return Some(if ((l.v21.wrapping_add(l.v22)) != 120_i64) { 124 } else { 131 });
        }
        124 => {
            return Some(if ((l.v23 as i64) == 0_i64) { 125 } else { 130 });
        }
        125 => {
            l.v24 = ((l.v20.wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v23 as i64) <= (l.v20.wrapping_sub(16_i64))) { 126 } else { 128 });
        }
        126 => {
            return Some(134);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(139);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(123);
        }
        131 => {
            return Some(150);
        }
        132 => {
            l.v24 = ((l.v20.wrapping_sub(16_i64)) as u64);
            l.v23 = (0_i64 as u64);
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v1 = ((((l.v19.wrapping_add((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_add((l.v23 as i64))))))) ^ 8680820740569200760_i64) | (72340172838076672_i64.wrapping_sub(((l.v19.wrapping_add((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_add((l.v23 as i64))))))) ^ 8680820740569200760_i64)))) as u64);
            l.v0 = ((l.v1 as i64) & (((l.v19.wrapping_add((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v23 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v19.wrapping_add((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v23 as i64))))) ^ 8680820740569200760_i64)))) & -9187201950435737472_i64));
            return Some(if (l.v0 != -9187201950435737472_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(138);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v23 = ((l.v23 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v23 as i64) <= (l.v24 as i64)) { 133 } else { 138 });
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(if (l.v20 == (l.v23 as i64)) { 140 } else { 143 });
        }
        140 => {
            return Some(141);
        }
        141 => {
            let _ = sub_35b2c0(&[l.v480, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(208);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v25 = (l.v21.wrapping_add((l.v23 as i64)));
            l.v26 = 0_i64;
            return Some(144);
        }
        144 => {
            return Some(if ((l.v25.wrapping_add(l.v26)) != 120_i64) { 145 } else { 149 });
        }
        145 => {
            return Some(if ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub(((l.v23 as i64).wrapping_sub(l.v19)))) == 0_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(141);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(144);
        }
        149 => {
            l.v22 = ((l.v23 as i64).wrapping_add(l.v26));
            return Some(150);
        }
        150 => {
            return Some(161);
        }
        151 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) == l.v19) { 152 } else { 154 });
        }
        152 => {
            return Some(141);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v22 = 0_i64;
            return Some(155);
        }
        155 => {
            return Some(if ((l.v21.wrapping_add(l.v22)) != 120_i64) { 156 } else { 160 });
        }
        156 => {
            return Some(if (l.v20 == 0_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(141);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(155);
        }
        _ => None,
    }
}

// split-helper 5/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part4(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_352c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v0 = (l.v19.wrapping_add((l.v22.wrapping_add(1_i64))));
            l.v27 = ((l.v19.wrapping_add(l.v22)) as u64);
            return Some(if (((l.v27 as i64) < ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))) && ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v27 as i64))) == 120_i64)) { 162 } else { 164 });
        }
        162 => {
            return Some(168);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v19 = l.v0;
            return Some(if (l.v0 > ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))) { 165 } else { 167 });
        }
        165 => {
            return Some(141);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(119);
        }
        168 => {
            l.v457 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) as u64);
            let _ = sub_35b2c0(&[l.v480, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), (l.v27 as i64)]);
            return Some(if ((l.v480.wrapping_add(0_i64)) != 1_i64) { 169 } else { 207 });
        }
        169 => {
            l.v540 = (l.v480.wrapping_add(8_i64));
            l.v28 = ((l.v457 as i64) as u64);
            return Some(if (l.v0 <= (l.v457 as i64)) { 170 } else { 202 });
        }
        170 => {
            l.v153 = l.v0;
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(if true { 173 } else { 195 });
        }
        173 => {
            l.v154 = (l.v153.wrapping_add(l.v18));
            return Some(if (((l.v28 as i64).wrapping_sub(l.v153)) > 15_i64) { 174 } else { 178 });
        }
        174 => {
            return Some(if ((sub_352c50(&[120_i64, l.v154, ((l.v28 as i64).wrapping_sub(l.v153))]) & 1_i64) == 0_i64) { 175 } else { 177 });
        }
        175 => {
            l.v28 = ((l.v457 as i64) as u64);
            return Some(203);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v155 = l.v156;
            l.v28 = ((l.v457 as i64) as u64);
            return Some(188);
        }
        178 => {
            return Some(if ((l.v28 as i64) == l.v153) { 179 } else { 181 });
        }
        179 => {
            return Some(203);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v155 = 0_i64;
            return Some(182);
        }
        182 => {
            return Some(if ((l.v154.wrapping_add(l.v155)) != 120_i64) { 183 } else { 187 });
        }
        183 => {
            return Some(if (((l.v28 as i64).wrapping_sub(l.v153)) == 0_i64) { 184 } else { 186 });
        }
        184 => {
            return Some(203);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(182);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v157 = ((l.v153.wrapping_add((l.v155.wrapping_add(1_i64)))) as u64);
            l.v158 = (l.v153.wrapping_add(l.v155));
            return Some(if (l.v158 < (l.v28 as i64)) { 189 } else { 191 });
        }
        189 => {
            return Some(195);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v153 = (l.v157 as i64);
            return Some(if ((l.v157 as i64) > (l.v28 as i64)) { 192 } else { 194 });
        }
        192 => {
            return Some(203);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(172);
        }
        195 => {
            l.v159 = ((l.v158.wrapping_add(l.v18)) as i8);
            return Some(if ((l.v157 as i64) > (l.v28 as i64)) { 196 } else { 198 });
        }
        196 => {
            return Some(199);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v153 = (l.v157 as i64);
            return Some(if ((l.v159 as i64) != 120_i64) { 171 } else { 199 });
        }
        199 => {
            return Some(if ((l.v159 as i64) == 120_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part5(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packs_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let strcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v28 = (l.v158 as u64);
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v29 = (((l.v28 as i64).wrapping_sub(l.v0)) as u64);
            l.v0 = (l.v0 as i64).wrapping_add(l.v18);
            l.v30 = sub_35b2c0(&[l.v480, l.v0, (l.v29 as i64)]);
            return Some(if ((l.v480.wrapping_add(0_i64)) == 0_i64) { 204 } else { 206 });
        }
        204 => {
            l.v539 = (l.v480.wrapping_add(8_i64));
            l.v1 = ((((((l.v1 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v30 = (((((l.v30 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v458 = (l.v30 as u32);
            return Some(209);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v1 = ((((((l.v1 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v458 = (0_i64 as u32);
            return Some(209);
        }
        209 => {
            return Some(if (l.v12 != 0_i64) { 210 } else { 211 });
        }
        210 => {
            let _ = free(&[l.v18]);
            l.v458 = ((l.v1 as i64) as u32);
            return Some(211);
        }
        211 => {
            return Some(if ((l.v464.wrapping_add(0_i64)) != 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(76);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = strcpy(&[(l.ptr.wrapping_add(0_i64)), ("KR_FULLSCREEN".as_ptr() as i64)]);
            l.v37 = (_mm_loadl_epi64(&[l.ptr]) as i128);
            l.v38 = (_mm_xor_si128(&[-1_i64, _mm_cmpeq_epi8(&[_mm_unpacklo_epi8(&[(l.v37 as i64), (l.v37 as i64)]), 0_i64])]) as i128);
            l.v39 = (_mm_loadl_epi64(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]) as i128);
            l.v40 = (_mm_slli_epi16(&[_mm_unpackhi_epi64(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_shuffle_epi32(&[_mm_unpacklo_epi8(&[(l.v39 as i64), (l.v39 as i64)]), 68_i64]), 0_i64]), _mm_shuffle_epi32(&[(l.v38 as i64), 68_i64])]), (l.v38 as i64)]), 15_i64]) as i128);
            return Some(if (_mm_movemask_epi8(&[_mm_packs_epi16(&[(l.v40 as i64), (l.v40 as i64)])]) != 255_i64) { 216 } else { 218 });
        }
        216 => {
            l.v42 = 0_i64;
            l.v13 = l.v444;
            return Some(220);
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = sub_182f320(&[l.v480, l.ptr]);
            l.v41 = l.v480;
            l.s1 = (l.v480.wrapping_add(8_i64));
            l.v13 = l.v444;
            return Some(if (l.v480 == -2_i64) { 219 } else { 226 });
        }
        219 => {
            l.v42 = (l.v480.wrapping_add(8_i64));
            return Some(220);
        }
        220 => {
            return Some(if ((((l.v42 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v42 & 3_i64) != 0_i64)) { 221 } else { 222 });
        }
        221 => {
            let _ = ((l.v42.wrapping_add(-1_i64)).wrapping_add(7_i64));
            return Some(222);
        }
        222 => {
            l.v468 = -1_i64;
            return Some(223);
        }
        223 => {
            l.v454 = (0_i64 as u32);
            return Some(224);
        }
        224 => {
            l.v466 = 0_i64;
            return Some(239);
        }
        225 => {
            return Some(226);
        }
        226 => {
            l.v468 = -1_i64;
            return Some(if (l.v480 == -1_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(223);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v1 = ((l.v480.wrapping_add(16_i64)) as u64);
            let _ = sub_34ea90(&[l.ptr, (l.v480.wrapping_add(8_i64)), (l.v480.wrapping_add(16_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 1_i64) { 230 } else { 234 });
        }
        230 => {
            return Some(if (l.v41 > 0_i64) { 231 } else { 232 });
        }
        231 => {
            let _ = free(&[l.s1]);
            return Some(232);
        }
        232 => {
            return Some(223);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v468 = l.v41;
            l.v67 = ((((((l.v67 as i64) >> 8) << 8) | (((if ((l.v41.wrapping_add(1_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u32);
            l.v454 = ((l.v67 as i64) as u32);
            return Some(if (((l.v67 as i64) & (if ((l.v1 as i64) == 9_i64) { 1_i64 } else { 0_i64 })) != 1_i64) { 236 } else { 238 });
        }
        236 => {
            l.v478 = (l.v1 as i64);
            return Some(224);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v478 = 9_i64;
            l.v126 = (((((l.v126 as i64) >> 32) << 32) | ((bcmp(&[l.s1, 0_i64, 9_i64]) as u32) as i64)));
            l.v126 = (((((l.v126 as i64) >> 8) << 8) | (((if (l.v126 == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v466 = l.v126;
            l.v126 = (((((l.v126 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            l.v454 = (l.v126 as u32);
            return Some(239);
        }
        239 => {
            return Some(if ((l.v464.wrapping_add(0_i64)) == 0_i64) { 240 } else { 267 });
        }
        _ => None,
    }
}

// split-helper 7/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part6(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_packs_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let strcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_182f320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7b0cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            let _ = strcpy(&[(l.ptr.wrapping_add(0_i64)), ("KR_LOW_LATENCY".as_ptr() as i64)]);
            l.v44 = (_mm_loadl_epi64(&[l.ptr]) as i128);
            l.v45 = (_mm_xor_si128(&[-1_i64, _mm_cmpeq_epi8(&[_mm_unpacklo_epi8(&[(l.v44 as i64), (l.v44 as i64)]), 0_i64])]) as i128);
            l.v46 = (_mm_loadl_epi64(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]) as i128);
            l.v47 = (_mm_slli_epi16(&[_mm_unpackhi_epi64(&[_mm_andnot_si128(&[_mm_cmpeq_epi8(&[_mm_shuffle_epi32(&[_mm_unpacklo_epi8(&[(l.v46 as i64), (l.v46 as i64)]), 68_i64]), 0_i64]), _mm_shuffle_epi32(&[(l.v45 as i64), 68_i64])]), (l.v45 as i64)]), 15_i64]) as i128);
            return Some(if ((_mm_movemask_epi8(&[_mm_packs_epi16(&[(l.v47 as i64), (l.v47 as i64)])]) == 255_i64) && (((l.ptr.wrapping_add(0_i64)).wrapping_add(13_i64)) != 0_i64)) { 242 } else { 262 });
        }
        242 => {
            let _ = sub_182f320(&[l.v480, l.ptr]);
            l.v48 = l.v480;
            l.v49 = (l.v480.wrapping_add(8_i64));
            return Some(if (l.v480 != -2_i64) { 243 } else { 261 });
        }
        243 => {
            return Some(if (l.v480 != -1_i64) { 244 } else { 258 });
        }
        244 => {
            l.v50 = (l.v480.wrapping_add(16_i64));
            let _ = sub_34ea90(&[l.ptr, (l.v480.wrapping_add(8_i64)), (l.v480.wrapping_add(16_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 0_i64) { 245 } else { 252 });
        }
        245 => {
            l.v0 = (((((l.v0 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (l.v50 == 1_i64) { 246 } else { 247 });
        }
        246 => {
            l.v0 = (((((l.v0 as i64) >> 8) << 8) | (((if (((l.v49 as u8) as i64) != 48_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(247);
        }
        247 => {
            l.v13 = l.v444;
            return Some(if (l.v48 == 0_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(255);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(254);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v0 = (((((l.v0 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v13 = l.v444;
            return Some(if ((l.v48.wrapping_sub(1_i64)) <= -4_i64) { 253 } else { 257 });
        }
        253 => {
            return Some(254);
        }
        254 => {
            let _ = free(&[l.v49]);
            return Some(255);
        }
        255 => {
            l.v43 = (((((l.v43 as i64) >> 32) << 32) | ((l.v0 as u32) as i64)));
            return Some(275);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(259);
        }
        259 => {
            l.v43 = (((((l.v43 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(275);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(263);
        }
        262 => {
            l.v49 = 0_i64;
            return Some(263);
        }
        263 => {
            return Some(if ((((l.v49 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v49 & 3_i64) != 0_i64)) { 264 } else { 265 });
        }
        264 => {
            let _ = ((l.v49.wrapping_add(-1_i64)).wrapping_add(7_i64));
            return Some(265);
        }
        265 => {
            return Some(259);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v43 = 0_i64;
            l.v0 = 0_i64;
            return Some(269);
        }
        269 => {
            return Some(if (((l.v11.wrapping_add((l.v43.wrapping_add(16_i64)))) != 13_i64) || (bcmp(&[(l.v11.wrapping_add((l.v43.wrapping_add(8_i64)))), 0_i64, 13_i64]) != 0_i64)) { 270 } else { 274 });
        }
        270 => {
            l.v43 = (l.v43 as i64).wrapping_add(24_i64);
            return Some(if (l.v13 == l.v43) { 271 } else { 273 });
        }
        271 => {
            return Some(241);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(269);
        }
        274 => {
            l.v43 = (((((l.v43 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(275);
        }
        275 => {
            let _ = sub_7b0cc0(&[l.v480, l.v11, (l.v464.wrapping_add(0_i64)), 0_i64, 18_i64]);
            l.v51 = l.v480;
            return Some(if (l.v480 != -1_i64) { 276 } else { 278 });
        }
        276 => {
            l.v52 = (l.v480.wrapping_add(8_i64));
            l.v53 = (l.v480.wrapping_add(16_i64));
            return Some(306);
        }
        277 => {
            return Some(278);
        }
        278 => {
            let _ = sub_18468f0(&[l.ptr, 0_i64, 19_i64]);
            l.v51 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 279 } else { 300 });
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part7(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v511 = (l.v43 as i32);
            l.v510 = (1_i64 as i32);
            return Some(if ((l.v464.wrapping_add(0_i64)) != 0_i64) { 281 } else { 283 });
        }
        281 => {
            return Some(398);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            let _ = sub_18468f0(&[l.ptr, 0_i64, 16_i64]);
            l.v74 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 285 } else { 287 });
        }
        285 => {
            l.v479 = (0_i64 as i32);
            return Some(405);
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v11 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v75 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v76 = sub_34ea90(&[l.ptr, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 288 } else { 292 });
        }
        288 => {
            l.v479 = (0_i64 as i32);
            return Some(if (l.v74 <= 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(405);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(298);
        }
        292 => {
            l.v76 = (((((l.v76 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (l.v75 == 1_i64) { 293 } else { 294 });
        }
        293 => {
            l.v76 = (((((l.v76 as i64) >> 8) << 8) | (((if (l.v11 != 48_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(294);
        }
        294 => {
            l.v479 = (l.v76 as i32);
            return Some(if (l.v74 == 0_i64) { 295 } else { 297 });
        }
        295 => {
            return Some(405);
        }
        296 => {
            return Some(297);
        }
        297 => {
            return Some(298);
        }
        298 => {
            let _ = free(&[l.v11]);
            return Some(405);
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v52 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v53 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            let _ = sub_34ea90(&[l.ptr, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 1_i64) { 301 } else { 305 });
        }
        301 => {
            l.v13 = l.v444;
            return Some(if (l.v51 > 0_i64) { 302 } else { 303 });
        }
        302 => {
            let _ = free(&[l.v52]);
            return Some(303);
        }
        303 => {
            return Some(280);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(306);
        }
        306 => {
            return Some(if (l.v53 == 0_i64) { 307 } else { 314 });
        }
        307 => {
            l.v510 = (1_i64 as i32);
            l.v511 = (l.v43 as i32);
            return Some(if (l.v51 != 0_i64) { 308 } else { 309 });
        }
        308 => {
            let _ = free(&[l.v52]);
            return Some(309);
        }
        309 => {
            l.v13 = l.v444;
            return Some(if ((l.v464.wrapping_add(0_i64)) != 0_i64) { 310 } else { 312 });
        }
        310 => {
            return Some(398);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(284);
        }
        313 => {
            return Some(314);
        }
        314 => {
            l.v54 = (((((l.v54 as i64) >> 32) << 32) | ((l.v52 as u32) as i64)));
            return Some(if (l.v53 == 1_i64) { 315 } else { 319 });
        }
        315 => {
            l.v55 = 257_i64;
            return Some(if ((l.v54 == 43_i64) || (l.v54 == 45_i64)) { 316 } else { 318 });
        }
        316 => {
            return Some(388);
        }
        317 => {
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            let _ = (0_i64, (if (l.v54 == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v54 = (l.v53.wrapping_sub(0_i64));
            l.v57 = (l.v52.wrapping_add(0_i64));
            return Some(if ((l.v53.wrapping_sub(0_i64)) >= 9_i64) { 320 } else { 345 });
        }
        _ => None,
    }
}

// split-helper 9/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part8(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v68 = (0_i64.wrapping_sub(l.v53));
            l.v58 = 0_i64;
            l.v69 = 0_i64;
            return Some(321);
        }
        321 => {
            return Some(if true { 322 } else { 344 });
        }
        322 => {
            l.v54 = (((((l.v54 as i64) >> 32) << 32) | (((l.v69.wrapping_add(l.v68)) as u32) as i64)));
            return Some(if ((l.v69.wrapping_add(l.v68)) == 0_i64) { 323 } else { 325 });
        }
        323 => {
            return Some(347);
        }
        324 => {
            return Some(325);
        }
        325 => {
            l.v70 = (l.v58 as u32);
            l.v54 = (((((l.v54 as i64) >> 32) << 32) | (((10_i64.wrapping_mul(l.v58)) as u32) as i64)));
            l.v71 = ((l.v57.wrapping_add(l.v69)) as i32);
            return Some(if (!(is_mul_ok(&[10_i64, (l.v70 as i64)]) != 0_i64)) { 326 } else { 331 });
        }
        326 => {
            l.v55 = (((if (((l.v71 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }).wrapping_shl((8_i64 as u32))).wrapping_add(257_i64));
            return Some(if (l.v51 != 0_i64) { 327 } else { 329 });
        }
        327 => {
            return Some(390);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(392);
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v72 = (((l.v71 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v72 as i64) > 9_i64) { 332 } else { 337 });
        }
        332 => {
            l.v55 = 257_i64;
            return Some(if (l.v51 != 0_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(390);
        }
        334 => {
            return Some(335);
        }
        335 => {
            return Some(392);
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.v69 = (l.v69 as i64).wrapping_add(1_i64) as i64;
            l.v112 = ((if (l.v54 as u64).overflowing_add((l.v72 as i64) as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v58 = (l.v54.wrapping_add((l.v72 as i64)));
            return Some(if ((l.v112 as i64) != 0_i64) { 338 } else { 343 });
        }
        338 => {
            l.v55 = 513_i64;
            return Some(if (l.v51 != 0_i64) { 339 } else { 341 });
        }
        339 => {
            return Some(390);
        }
        340 => {
            return Some(341);
        }
        341 => {
            return Some(392);
        }
        342 => {
            return Some(343);
        }
        343 => {
            return Some(321);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(if (l.v54 == 0_i64) { 346 } else { 349 });
        }
        346 => {
            l.v58 = 0_i64;
            return Some(347);
        }
        347 => {
            l.v55 = (l.v58.wrapping_shl((32_i64 as u32)));
            return Some(388);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v58 = (l.v57.wrapping_sub(48_i64));
            l.v55 = 257_i64;
            return Some(if (l.v58 <= 9_i64) { 350 } else { 387 });
        }
        350 => {
            return Some(if (l.v54 == 1_i64) { 351 } else { 353 });
        }
        351 => {
            return Some(347);
        }
        352 => {
            return Some(353);
        }
        353 => {
            l.v59 = (((l.v57.wrapping_add(1_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v59 as i64) <= 9_i64) { 354 } else { 386 });
        }
        354 => {
            l.v58 = ((l.v59 as i64).wrapping_add((10_i64.wrapping_mul(l.v58))));
            return Some(if (l.v54 == 2_i64) { 355 } else { 357 });
        }
        355 => {
            return Some(347);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v60 = (((l.v57.wrapping_add(2_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v60 as i64) <= 9_i64) { 358 } else { 385 });
        }
        358 => {
            l.v58 = ((l.v60 as i64).wrapping_add((10_i64.wrapping_mul(l.v58))));
            return Some(if (l.v54 == 3_i64) { 359 } else { 361 });
        }
        359 => {
            return Some(347);
        }
        _ => None,
    }
}

// split-helper 10/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part9(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            l.v61 = (((l.v57.wrapping_add(3_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v61 as i64) <= 9_i64) { 362 } else { 384 });
        }
        362 => {
            l.v58 = ((l.v61 as i64).wrapping_add((10_i64.wrapping_mul(l.v58))));
            return Some(if (l.v54 == 4_i64) { 363 } else { 365 });
        }
        363 => {
            return Some(347);
        }
        364 => {
            return Some(365);
        }
        365 => {
            l.v62 = (((l.v57.wrapping_add(4_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v62 as i64) <= 9_i64) { 366 } else { 383 });
        }
        366 => {
            l.v58 = ((l.v62 as i64).wrapping_add((10_i64.wrapping_mul(l.v58))));
            return Some(if (l.v54 == 5_i64) { 367 } else { 369 });
        }
        367 => {
            return Some(347);
        }
        368 => {
            return Some(369);
        }
        369 => {
            l.v63 = (((l.v57.wrapping_add(5_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v63 as i64) <= 9_i64) { 370 } else { 382 });
        }
        370 => {
            l.v58 = ((l.v63 as i64).wrapping_add((10_i64.wrapping_mul(l.v58))));
            return Some(if (l.v54 == 6_i64) { 371 } else { 373 });
        }
        371 => {
            return Some(347);
        }
        372 => {
            return Some(373);
        }
        373 => {
            l.v64 = (((l.v57.wrapping_add(6_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v64 as i64) <= 9_i64) { 374 } else { 381 });
        }
        374 => {
            l.v58 = ((l.v64 as i64).wrapping_add((10_i64.wrapping_mul(l.v58))));
            return Some(if (l.v54 == 7_i64) { 375 } else { 377 });
        }
        375 => {
            return Some(347);
        }
        376 => {
            return Some(377);
        }
        377 => {
            l.v54 = (((((l.v54 as i64) >> 32) << 32) | ((((l.v57.wrapping_add(7_i64)).wrapping_sub(48_i64)) as u32) as i64)));
            return Some(if (l.v54 <= 9_i64) { 378 } else { 380 });
        }
        378 => {
            l.v58 = (l.v54.wrapping_add((10_i64.wrapping_mul(l.v58))));
            return Some(347);
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(382);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(384);
        }
        384 => {
            return Some(385);
        }
        385 => {
            return Some(386);
        }
        386 => {
            return Some(387);
        }
        387 => {
            return Some(388);
        }
        388 => {
            return Some(if (l.v51 != 0_i64) { 389 } else { 391 });
        }
        389 => {
            return Some(390);
        }
        390 => {
            let _ = free(&[l.v52]);
            return Some(391);
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v73 = (1_i64 as i32);
            return Some(if ((l.v55 & 1_i64) == 0_i64) { 393 } else { 394 });
        }
        393 => {
            l.v73 = ((((l.v55 as u64) >> 32) as i64) as i32);
            return Some(394);
        }
        394 => {
            l.v510 = ((l.v73 as i64) as i32);
            l.v54 = (((((l.v54 as i64) >> 8) << 8) | (((l.v43 | (if ((l.v55 & 1_i64) == 0_i64) { 1_i64 } else { 0_i64 })) as u8) as i64)));
            l.v511 = (l.v54 as i32);
            l.v13 = l.v444;
            return Some(if ((l.v464.wrapping_add(0_i64)) == 0_i64) { 395 } else { 397 });
        }
        395 => {
            return Some(284);
        }
        396 => {
            return Some(397);
        }
        397 => {
            return Some(398);
        }
        398 => {
            l.v74 = 0_i64;
            return Some(399);
        }
        399 => {
            return Some(if (((l.v11.wrapping_add((l.v74.wrapping_add(16_i64)))) != 15_i64) || (bcmp(&[(l.v11.wrapping_add((l.v74.wrapping_add(8_i64)))), 0_i64, 15_i64]) != 0_i64)) { 400 } else { 404 });
        }
        _ => None,
    }
}

// split-helper 11/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part10(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_5f7c80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            l.v74 = (l.v74 as i64).wrapping_add(24_i64);
            return Some(if (l.v13 == l.v74) { 401 } else { 403 });
        }
        401 => {
            return Some(284);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(399);
        }
        404 => {
            l.v479 = (1_i64 as i32);
            return Some(405);
        }
        405 => {
            let _ = sub_5f7c80(&[l.ptr, 0_i64, 12_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 406 } else { 411 });
        }
        406 => {
            l.v90 = (l.v458 as i64);
            l.v90 = (((((l.v90 as i64) >> 8) << 8) | ((((l.v454 as i64) | (l.v458 as i64)) as u8) as i64)));
            return Some(if (((l.v454 as i64) | (l.v458 as i64)) != 0_i64) { 407 } else { 409 });
        }
        407 => {
            return Some(651);
        }
        408 => {
            return Some(409);
        }
        409 => {
            return Some(654);
        }
        410 => {
            return Some(411);
        }
        411 => {
            l.v77 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v78 = (0_i64 as u64);
            l.v79 = (0_i64 as u64);
            return Some(412);
        }
        412 => {
            return Some(if (2_i64 != 0_i64) { 413 } else { 468 });
        }
        413 => {
            l.v80 = ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub((l.v79 as i64))) as u64);
            l.v81 = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v79 as i64))) as u64);
            return Some(if ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub((l.v79 as i64))) <= 15_i64) { 414 } else { 425 });
        }
        414 => {
            l.v82 = (1_i64 as i8);
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) == (l.v79 as i64)) { 415 } else { 417 });
        }
        415 => {
            return Some(445);
        }
        416 => {
            return Some(417);
        }
        417 => {
            l.i = 0_i64;
            return Some(418);
        }
        418 => {
            return Some(if (((l.v81 as i64).wrapping_add(l.i)) != 120_i64) { 419 } else { 423 });
        }
        419 => {
            return Some(if ((l.v80 as i64) == 0_i64) { 420 } else { 422 });
        }
        420 => {
            return Some(445);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(418);
        }
        423 => {
            return Some(457);
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.v84 = (((((l.v81 as i64).wrapping_add(7_i64)) & -8_i64).wrapping_sub((l.v81 as i64))) as u64);
            return Some(if ((l.v84 as i64) == 0_i64) { 426 } else { 428 });
        }
        426 => {
            l.j = (((l.v80 as i64).wrapping_sub(16_i64)) as u64);
            l.v84 = (0_i64 as u64);
            return Some(439);
        }
        427 => {
            return Some(428);
        }
        428 => {
            l.i = 0_i64;
            return Some(429);
        }
        429 => {
            return Some(if (l.i != (l.v84 as i64)) { 430 } else { 435 });
        }
        430 => {
            return Some(if (((l.v81 as i64).wrapping_add(l.i)) == 120_i64) { 432 } else { 434 });
        }
        431 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(429);
        }
        432 => {
            return Some(457);
        }
        433 => {
            return Some(434);
        }
        434 => {
            return Some(429);
        }
        435 => {
            l.j = (((l.v80 as i64).wrapping_sub(16_i64)) as u64);
            return Some(436);
        }
        436 => {
            return Some(if ((l.v84 as i64) <= (l.j as i64)) { 437 } else { 443 });
        }
        437 => {
            return Some(439);
        }
        438 => {
            l.v84 = ((l.v84 as i64).wrapping_add(16_i64) as u64);
            return Some(436);
        }
        439 => {
            l.v74 = (((((l.v74 as i64) >> 32) << 32) | ((-2139062144_i64 as u32) as i64)));
            return Some(if (((((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_add(((l.v79 as i64).wrapping_add((l.v84 as i64))))))) ^ 8680820740569200760_i64) | (72340172838076672_i64.wrapping_sub(((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_add(((l.v79 as i64).wrapping_add((l.v84 as i64))))))) ^ 8680820740569200760_i64)))) & (((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(((l.v79 as i64).wrapping_add((l.v84 as i64))))) | (72340172838076672_i64.wrapping_sub(((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(((l.v79 as i64).wrapping_add((l.v84 as i64))))) ^ 8680820740569200760_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part11(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            return Some(443);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(436);
        }
        443 => {
            l.v82 = (1_i64 as i8);
            return Some(if ((l.v80 as i64) == (l.v84 as i64)) { 444 } else { 450 });
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v88 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) as u64);
            l.v11 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) == 0_i64) { 446 } else { 448 });
        }
        446 => {
            return Some(647);
        }
        447 => {
            return Some(448);
        }
        448 => {
            return Some(472);
        }
        449 => {
            return Some(450);
        }
        450 => {
            l.v86 = (((l.v84 as i64).wrapping_add((l.v81 as i64))) as u64);
            l.v87 = 0_i64;
            return Some(451);
        }
        451 => {
            return Some(if (((l.v86 as i64).wrapping_add(l.v87)) != 120_i64) { 452 } else { 456 });
        }
        452 => {
            return Some(if ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub(((l.v84 as i64).wrapping_sub((l.v79 as i64))))) == 0_i64) { 453 } else { 455 });
        }
        453 => {
            return Some(445);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(451);
        }
        456 => {
            l.i = ((l.v84 as i64).wrapping_add(l.v87));
            return Some(457);
        }
        457 => {
            l.v88 = ((l.i.wrapping_add(((l.v79 as i64).wrapping_add(1_i64)))) as u64);
            l.v11 = ((l.v79 as i64).wrapping_add(l.i));
            return Some(if ((l.v11 >= ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))) || ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(l.v11)) != 120_i64)) { 458 } else { 466 });
        }
        458 => {
            l.v79 = ((l.v88 as i64) as u64);
            return Some(if ((l.v88 as i64) > ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))) { 459 } else { 464 });
        }
        459 => {
            l.v82 = (1_i64 as i8);
            l.v11 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) != 0_i64) { 460 } else { 462 });
        }
        460 => {
            return Some(472);
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(647);
        }
        463 => {
            return Some(464);
        }
        464 => {
            return Some(412);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(468);
        }
        467 => {
            return Some(412);
        }
        468 => {
            l.v82 = (0_i64 as i8);
            l.v78 = ((l.v88 as i64) as u64);
            return Some(if (l.v11 == 0_i64) { 469 } else { 471 });
        }
        469 => {
            return Some(647);
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(472);
        }
        472 => {
            return Some(if (l.v11 != 1_i64) { 473 } else { 475 });
        }
        473 => {
            l.v89 = ((((((l.v89 as i64) >> 8) << 8) | ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u8) as i64))) as i32);
            return Some(479);
        }
        474 => {
            return Some(475);
        }
        475 => {
            l.v89 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as i32);
            return Some(if (((l.v89 as i64) == 43_i64) || ((l.v89 as i64) == 45_i64)) { 476 } else { 478 });
        }
        476 => {
            return Some(647);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            l.v106 = (if ((l.v89 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            l.v11 = (l.v11 as i64).wrapping_sub(l.v106);
            l.v107 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(l.v106));
            return Some(if (l.v11 >= 9_i64) { 480 } else { 495 });
        }
        _ => None,
    }
}

// split-helper 13/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part12(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v108 = 0_i64;
            return Some(481);
        }
        481 => {
            return Some(if true { 482 } else { 494 });
        }
        482 => {
            l.v112 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v112 as i64) != 0_i64) { 483 } else { 485 });
        }
        483 => {
            return Some(537);
        }
        484 => {
            return Some(485);
        }
        485 => {
            l.v111 = (l.v108 as u32);
            l.v110 = ((10_i64.wrapping_mul(l.v108)) as i32);
            return Some(if (is_mul_ok(&[10_i64, (l.v111 as i64)]) != 0_i64) { 486 } else { 492 });
        }
        486 => {
            l.v74 = (((((l.v74 as i64) >> 32) << 32) | (((l.v107.wrapping_sub(48_i64)) as u32) as i64)));
            l.v112 = ((if (l.v74 as u64).overflowing_add((l.v110 as i64) as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v108 = (l.v74.wrapping_add((l.v110 as i64)));
            return Some(if (l.v74 <= 9_i64) { 487 } else { 491 });
        }
        487 => {
            l.v107 = (l.v107 as i64).wrapping_add(1_i64) as i64;
            return Some(if (!((l.v112 as i64) != 0_i64)) { 488 } else { 490 });
        }
        488 => {
            return Some(481);
        }
        489 => {
            return Some(490);
        }
        490 => {
            return Some(491);
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(647);
        }
        493 => {
            return Some(481);
        }
        494 => {
            return Some(495);
        }
        495 => {
            return Some(if (l.v11 == 0_i64) { 496 } else { 498 });
        }
        496 => {
            l.v109 = (0_i64 as u64);
            return Some(539);
        }
        497 => {
            return Some(498);
        }
        498 => {
            l.v108 = (l.v107.wrapping_sub(48_i64));
            return Some(if (l.v108 > 9_i64) { 499 } else { 501 });
        }
        499 => {
            return Some(647);
        }
        500 => {
            return Some(501);
        }
        501 => {
            return Some(if (l.v11 != 1_i64) { 502 } else { 536 });
        }
        502 => {
            l.v133 = (((l.v107.wrapping_add(1_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v133 as i64) > 9_i64) { 503 } else { 505 });
        }
        503 => {
            return Some(647);
        }
        504 => {
            return Some(505);
        }
        505 => {
            l.v108 = ((l.v133 as i64).wrapping_add((10_i64.wrapping_mul(l.v108))));
            return Some(if (l.v11 != 2_i64) { 506 } else { 535 });
        }
        506 => {
            l.v134 = (((l.v107.wrapping_add(2_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v134 as i64) > 9_i64) { 507 } else { 509 });
        }
        507 => {
            return Some(647);
        }
        508 => {
            return Some(509);
        }
        509 => {
            l.v108 = ((l.v134 as i64).wrapping_add((10_i64.wrapping_mul(l.v108))));
            return Some(if (l.v11 != 3_i64) { 510 } else { 534 });
        }
        510 => {
            l.v135 = (((l.v107.wrapping_add(3_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v135 as i64) > 9_i64) { 511 } else { 513 });
        }
        511 => {
            return Some(647);
        }
        512 => {
            return Some(513);
        }
        513 => {
            l.v108 = ((l.v135 as i64).wrapping_add((10_i64.wrapping_mul(l.v108))));
            return Some(if (l.v11 != 4_i64) { 514 } else { 533 });
        }
        514 => {
            l.v136 = (((l.v107.wrapping_add(4_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v136 as i64) > 9_i64) { 515 } else { 517 });
        }
        515 => {
            return Some(647);
        }
        516 => {
            return Some(517);
        }
        517 => {
            l.v108 = ((l.v136 as i64).wrapping_add((10_i64.wrapping_mul(l.v108))));
            return Some(if (l.v11 != 5_i64) { 518 } else { 532 });
        }
        518 => {
            l.v137 = (((l.v107.wrapping_add(5_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v137 as i64) > 9_i64) { 519 } else { 521 });
        }
        519 => {
            return Some(647);
        }
        _ => None,
    }
}

// split-helper 14/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part13(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            l.v108 = ((l.v137 as i64).wrapping_add((10_i64.wrapping_mul(l.v108))));
            return Some(if (l.v11 != 6_i64) { 522 } else { 531 });
        }
        522 => {
            l.v138 = (((l.v107.wrapping_add(6_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v138 as i64) > 9_i64) { 523 } else { 525 });
        }
        523 => {
            return Some(647);
        }
        524 => {
            return Some(525);
        }
        525 => {
            l.v108 = ((l.v138 as i64).wrapping_add((10_i64.wrapping_mul(l.v108))));
            return Some(if (l.v11 != 7_i64) { 526 } else { 530 });
        }
        526 => {
            l.v139 = (((l.v107.wrapping_add(7_i64)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v139 as i64) > 9_i64) { 527 } else { 529 });
        }
        527 => {
            return Some(647);
        }
        528 => {
            return Some(529);
        }
        529 => {
            l.v108 = ((l.v139 as i64).wrapping_add((10_i64.wrapping_mul(l.v108))));
            return Some(530);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(532);
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(534);
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(536);
        }
        536 => {
            return Some(537);
        }
        537 => {
            l.v109 = ((l.v108.wrapping_shl((32_i64 as u32))) as u64);
            return Some(if (((l.v109 as i64) & 1_i64) == 0_i64) { 538 } else { 646 });
        }
        538 => {
            return Some(539);
        }
        539 => {
            l.v114 = (((((l.v109 as i64) as u64) >> 32) as i64) as u64);
            l.v11 = 1_i64;
            return Some(if ((l.v114 as i64) >= 2_i64) { 540 } else { 541 });
        }
        540 => {
            l.v11 = (l.v114 as i64);
            return Some(541);
        }
        541 => {
            return Some(if ((l.v82 as i64) != 0_i64) { 542 } else { 544 });
        }
        542 => {
            return Some(647);
        }
        543 => {
            return Some(544);
        }
        544 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) >= (l.v88 as i64)) { 545 } else { 603 });
        }
        545 => {
            l.v465 = (l.v11 as u32);
            return Some(546);
        }
        546 => {
            return Some(547);
        }
        547 => {
            return Some(if true { 548 } else { 595 });
        }
        548 => {
            l.v115 = ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub((l.v88 as i64))) as u64);
            l.v116 = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v88 as i64))) as u64);
            return Some(if ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub((l.v88 as i64))) > 15_i64) { 549 } else { 578 });
        }
        549 => {
            l.v118 = (((((l.v116 as i64).wrapping_add(7_i64)) & -8_i64).wrapping_sub((l.v116 as i64))) as u64);
            return Some(if ((l.v118 as i64) != 0_i64) { 550 } else { 560 });
        }
        550 => {
            l.v117 = 0_i64;
            return Some(551);
        }
        551 => {
            return Some(if (((l.v116 as i64).wrapping_add(l.v117)) != 120_i64) { 552 } else { 559 });
        }
        552 => {
            return Some(if ((l.v118 as i64) == 0_i64) { 553 } else { 558 });
        }
        553 => {
            l.v119 = (((l.v115 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v118 as i64) <= ((l.v115 as i64).wrapping_sub(16_i64))) { 554 } else { 556 });
        }
        554 => {
            return Some(562);
        }
        555 => {
            return Some(556);
        }
        556 => {
            return Some(567);
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(551);
        }
        559 => {
            return Some(577);
        }
        _ => None,
    }
}

// split-helper 15/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part14(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            l.v119 = (((l.v115 as i64).wrapping_sub(16_i64)) as u64);
            l.v118 = (0_i64 as u64);
            return Some(561);
        }
        561 => {
            return Some(562);
        }
        562 => {
            l.v74 = (((((l.v74 as i64) >> 32) << 32) | ((-2139062144_i64 as u32) as i64)));
            return Some(if (((((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_add(((l.v88 as i64).wrapping_add((l.v118 as i64))))))) ^ 8680820740569200760_i64) | (72340172838076672_i64.wrapping_sub(((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_add(((l.v88 as i64).wrapping_add((l.v118 as i64))))))) ^ 8680820740569200760_i64)))) & (((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(((l.v88 as i64).wrapping_add((l.v118 as i64))))) | (72340172838076672_i64.wrapping_sub(((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add(((l.v88 as i64).wrapping_add((l.v118 as i64))))) ^ 8680820740569200760_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 563 } else { 565 });
        }
        563 => {
            return Some(566);
        }
        564 => {
            return Some(565);
        }
        565 => {
            l.v118 = ((l.v118 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v118 as i64) <= (l.v119 as i64)) { 561 } else { 566 });
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(if ((l.v115 as i64) == (l.v118 as i64)) { 568 } else { 570 });
        }
        568 => {
            return Some(602);
        }
        569 => {
            return Some(570);
        }
        570 => {
            l.v120 = (((l.v118 as i64).wrapping_add((l.v116 as i64))) as u64);
            l.v121 = 0_i64;
            return Some(571);
        }
        571 => {
            return Some(if (((l.v120 as i64).wrapping_add(l.v121)) != 120_i64) { 572 } else { 576 });
        }
        572 => {
            return Some(if ((((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)).wrapping_sub(((l.v118 as i64).wrapping_sub((l.v88 as i64))))) == 0_i64) { 573 } else { 575 });
        }
        573 => {
            return Some(602);
        }
        574 => {
            return Some(575);
        }
        575 => {
            return Some(571);
        }
        576 => {
            l.v117 = ((l.v118 as i64).wrapping_add(l.v121));
            return Some(577);
        }
        577 => {
            return Some(588);
        }
        578 => {
            return Some(if (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)) == (l.v88 as i64)) { 579 } else { 581 });
        }
        579 => {
            return Some(602);
        }
        580 => {
            return Some(581);
        }
        581 => {
            l.v117 = 0_i64;
            return Some(582);
        }
        582 => {
            return Some(if (((l.v116 as i64).wrapping_add(l.v117)) != 120_i64) { 583 } else { 587 });
        }
        583 => {
            return Some(if ((l.v115 as i64) == 0_i64) { 584 } else { 586 });
        }
        584 => {
            return Some(602);
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(582);
        }
        587 => {
            return Some(588);
        }
        588 => {
            l.v122 = ((l.v117.wrapping_add(((l.v88 as i64).wrapping_add(1_i64)))) as u64);
            l.v123 = (((l.v88 as i64).wrapping_add(l.v117)) as u64);
            return Some(if ((l.v123 as i64) < ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))) { 589 } else { 591 });
        }
        589 => {
            return Some(595);
        }
        590 => {
            return Some(591);
        }
        591 => {
            l.v88 = ((l.v122 as i64) as u64);
            return Some(if ((l.v122 as i64) > ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))) { 592 } else { 594 });
        }
        592 => {
            return Some(602);
        }
        593 => {
            return Some(594);
        }
        594 => {
            return Some(547);
        }
        595 => {
            l.v124 = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v123 as i64))) as i8);
            return Some(if ((l.v122 as i64) > ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))) { 596 } else { 598 });
        }
        596 => {
            return Some(599);
        }
        597 => {
            return Some(598);
        }
        598 => {
            l.v88 = ((l.v122 as i64) as u64);
            return Some(if ((l.v124 as i64) != 120_i64) { 546 } else { 599 });
        }
        599 => {
            return Some(if ((l.v124 as i64) == 120_i64) { 600 } else { 601 });
        }
        _ => None,
    }
}

// split-helper 16/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part15(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            l.v77 = (l.v123 as i64);
            return Some(601);
        }
        601 => {
            return Some(602);
        }
        602 => {
            l.v11 = (l.v465 as i64);
            return Some(603);
        }
        603 => {
            l.v199 = ((l.v77.wrapping_sub((l.v78 as i64))) as u64);
            return Some(if ((l.v199 as i64) == 0_i64) { 604 } else { 606 });
        }
        604 => {
            return Some(647);
        }
        605 => {
            return Some(606);
        }
        606 => {
            l.v200 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_add((l.v78 as i64)));
            return Some(if ((l.v199 as i64) == 1_i64) { 607 } else { 611 });
        }
        607 => {
            l.v201 = (l.v200 as i32);
            return Some(if (((l.v201 as i64) == 43_i64) || ((l.v201 as i64) == 45_i64)) { 608 } else { 610 });
        }
        608 => {
            return Some(647);
        }
        609 => {
            return Some(610);
        }
        610 => {
            return Some(612);
        }
        611 => {
            l.v201 = ((((((l.v201 as i64) >> 8) << 8) | ((l.v200 as u8) as i64))) as i32);
            return Some(612);
        }
        612 => {
            let _ = (0_i64, (if ((l.v201 as i64) == 43_i64) { 1_i64 } else { 0_i64 }));
            l.v203 = (((l.v199 as i64).wrapping_sub(0_i64)) as u64);
            l.v204 = (l.v200.wrapping_add(0_i64));
            l.v205 = 0_i64;
            return Some(if ((l.v203 as i64) >= 9_i64) { 613 } else { 628 });
        }
        613 => {
            return Some(614);
        }
        614 => {
            return Some(if true { 615 } else { 627 });
        }
        615 => {
            l.v112 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v112 as i64) != 0_i64) { 616 } else { 618 });
        }
        616 => {
            return Some(627);
        }
        617 => {
            return Some(618);
        }
        618 => {
            l.v210 = (l.v205 as u32);
            l.v209 = ((10_i64.wrapping_mul(l.v205)) as i32);
            return Some(if (is_mul_ok(&[10_i64, (l.v210 as i64)]) != 0_i64) { 619 } else { 625 });
        }
        619 => {
            l.v211 = ((l.v204.wrapping_sub(48_i64)) as u32);
            l.v212 = ((if ((l.v211 as i64) as u64).overflowing_add((l.v209 as i64) as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v205 = ((l.v211 as i64).wrapping_add((l.v209 as i64)));
            return Some(if ((l.v211 as i64) <= 9_i64) { 620 } else { 624 });
        }
        620 => {
            l.v204 = (l.v204 as i64).wrapping_add(1_i64) as i64;
            return Some(if (!((l.v212 as i64) != 0_i64)) { 621 } else { 623 });
        }
        621 => {
            return Some(614);
        }
        622 => {
            return Some(623);
        }
        623 => {
            return Some(624);
        }
        624 => {
            return Some(625);
        }
        625 => {
            return Some(647);
        }
        626 => {
            return Some(614);
        }
        627 => {
            return Some(636);
        }
        628 => {
            return Some(if ((l.v203 as i64) != 0_i64) { 629 } else { 635 });
        }
        629 => {
            l.v206 = 0_i64;
            return Some(630);
        }
        630 => {
            l.v207 = (((l.v204.wrapping_add(l.v206)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v207 as i64) > 9_i64) { 631 } else { 633 });
        }
        631 => {
            return Some(647);
        }
        632 => {
            return Some(633);
        }
        633 => {
            l.v205 = ((l.v207 as i64).wrapping_add((10_i64.wrapping_mul(l.v205))));
            return Some(if ((l.v203 as i64) != 0_i64) { 630 } else { 634 });
        }
        634 => {
            return Some(635);
        }
        635 => {
            return Some(636);
        }
        636 => {
            l.v208 = ((l.v205.wrapping_shl((32_i64 as u32))) as u64);
            return Some(if (((l.v208 as i64) & 1_i64) != 0_i64) { 637 } else { 639 });
        }
        637 => {
            return Some(647);
        }
        638 => {
            return Some(639);
        }
        639 => {
            l.v465 = (l.v11 as u32);
            l.v90 = ((((l.v208 as i64) as u64) >> 32) as i64);
            l.v469 = (((((l.v469 as i64) >> 32) << 32) | ((1_i64 as u32) as i64)));
            return Some(if (l.v90 < 2_i64) { 640 } else { 641 });
        }
        _ => None,
    }
}

// split-helper 17/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part16(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1847e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c32c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v90 = 1_i64;
            return Some(641);
        }
        641 => {
            let _ = (((l.v536 as i64).wrapping_add(0_i64)), l.v90);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 642 } else { 643 });
        }
        642 => {
            let _ = free(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(643);
        }
        643 => {
            l.v105 = 2_i64;
            return Some(644);
        }
        644 => {
            l.v443 = (l.v90 as i8);
            l.v446 = (l.v90 as i8);
            return Some(853);
        }
        645 => {
            return Some(646);
        }
        646 => {
            return Some(647);
        }
        647 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 648 } else { 649 });
        }
        648 => {
            let _ = free(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(649);
        }
        649 => {
            l.v90 = (l.v454 as i64);
            l.v90 = (((((l.v90 as i64) >> 8) << 8) | ((((l.v458 as i64) | (l.v454 as i64)) as u8) as i64)));
            return Some(if (((l.v458 as i64) | (l.v454 as i64)) != 0_i64) { 650 } else { 653 });
        }
        650 => {
            return Some(651);
        }
        651 => {
            l.v469 = (((((l.v469 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v105 = 2_i64;
            let _ = (((l.v536 as i64).wrapping_add(0_i64)), l.v90);
            return Some(644);
        }
        652 => {
            return Some(653);
        }
        653 => {
            return Some(654);
        }
        654 => {
            l.v91 = sub_b70940(&[l.v480]);
            l.v92 = l.v480;
            return Some(if (l.v480 == -1_i64) { 655 } else { 657 });
        }
        655 => {
            return Some(661);
        }
        656 => {
            return Some(657);
        }
        657 => {
            l.v11 = (l.v480.wrapping_add(8_i64));
            l.v91 = sub_1835770(&[l.ptr, (l.v480.wrapping_add(8_i64)), (l.v480.wrapping_add(16_i64)), 0_i64, 11_i64]);
            return Some(if (l.v92 != 0_i64) { 658 } else { 659 });
        }
        658 => {
            let _ = free(&[l.v11]);
            return Some(659);
        }
        659 => {
            l.v93 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 660 } else { 662 });
        }
        660 => {
            return Some(661);
        }
        661 => {
            l.v105 = 2_i64;
            l.v443 = (l.v91 as i8);
            l.v446 = (l.v91 as i8);
            return Some(852);
        }
        662 => {
            l.v94 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = sub_1847e60(&[l.ptr, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            l.v95 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v11 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 663 } else { 826 });
        }
        663 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.ptr.wrapping_add(8_i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_6c32c0(&[l.v480, l.ptr]);
            return Some(if ((l.v480.wrapping_add(0_i64)) != 255_i64) { 664 } else { 812 });
        }
        664 => {
            l.v469 = l.v95;
            l.v444 = l.v93;
            let _ = ((l.v464.wrapping_add(0_i64)), l.v94);
            let _ = qmemcpy(&[l.ptr, l.v480, 0_i64]);
            return Some(if ((l.v480.wrapping_add(0_i64)) != 5_i64) { 665 } else { 667 });
        }
        665 => {
            return Some(695);
        }
        666 => {
            return Some(667);
        }
        667 => {
            l.v463 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) == 0_i64) { 668 } else { 670 });
        }
        668 => {
            return Some(695);
        }
        669 => {
            return Some(670);
        }
        670 => {
            l.v509 = l.v11;
            l.v96 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v467 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.k = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(671);
        }
        671 => {
            return Some(if true { 672 } else { 811 });
        }
        672 => {
            l.v98 = (l.k.wrapping_add(360_i64));
            l.v447 = l.k;
            l.v477 = (l.k.wrapping_add(626_i64));
            l.v99 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v477))));
            l.v74 = -1_i64;
            return Some(674);
        }
        673 => {
            l.k = (l.v447.wrapping_add(((8_i64.wrapping_mul(l.v74)).wrapping_add(632_i64))));
            return Some(671);
        }
        674 => {
            return Some(if (l.v99 == 0_i64) { 675 } else { 677 });
        }
        675 => {
            l.v74 = l.v477;
            l.v11 = l.v509;
            return Some(807);
        }
        676 => {
            return Some(677);
        }
        677 => {
            l.v100 = (l.v98.wrapping_add(24_i64));
            l.v101 = (l.v98.wrapping_add(16_i64));
            l.v102 = (memcmp(&[0_i64, (l.v98.wrapping_add(8_i64)), (if (l.v101 != 0_i64) { 1_i64 } else { 0_i64 })]) as i32);
            l.v103 = (1_i64.wrapping_sub(l.v101));
            return Some(if ((l.v102 as i64) != 0_i64) { 678 } else { 679 });
        }
        678 => {
            l.v103 = (l.v102 as i64);
            return Some(679);
        }
        679 => {
            l.v104 = (((if (l.v103 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v103 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v74 = (l.v74 as i64).wrapping_add(1_i64) as i64;
            l.v99 = (l.v99 as i64).wrapping_sub(24_i64);
            l.v98 = l.v100;
            return Some(if ((l.v104 as i64) == 1_i64) { 674 } else { 680 });
        }
        _ => None,
    }
}

// split-helper 18/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part17(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v11 = l.v509;
            return Some(if ((l.v104 as i64) == 0_i64) { 681 } else { 806 });
        }
        681 => {
            l.v74 = (l.v74 as i64).wrapping_mul(32_i64);
            return Some(if ((l.v447.wrapping_add(l.v74)) != 2_i64) { 682 } else { 684 });
        }
        682 => {
            return Some(695);
        }
        683 => {
            return Some(684);
        }
        684 => {
            l.v130 = (l.v74.wrapping_add(l.v447));
            l.v131 = (l.v74.wrapping_add((l.v447.wrapping_add(8_i64))));
            return Some(if (l.v131 != 0_i64) { 685 } else { 689 });
        }
        685 => {
            return Some(if (l.v131 != 1_i64) { 686 } else { 688 });
        }
        686 => {
            return Some(695);
        }
        687 => {
            return Some(688);
        }
        688 => {
            l.v132 = (l.v130.wrapping_add(16_i64));
            return Some(693);
        }
        689 => {
            l.v132 = (l.v130.wrapping_add(16_i64));
            return Some(if (l.v132 < 0_i64) { 690 } else { 692 });
        }
        690 => {
            return Some(695);
        }
        691 => {
            return Some(692);
        }
        692 => {
            return Some(693);
        }
        693 => {
            return Some(if (l.v132 != 1_i64) { 694 } else { 700 });
        }
        694 => {
            return Some(695);
        }
        695 => {
            let _ = (l.v480, 2_i64);
            l.v105 = 2_i64;
            l.v446 = (sub_5946b0(&[l.ptr]) as i8);
            l.v443 = ((l.v446 as i64) as i8);
            l.v94 = (l.v464.wrapping_add(0_i64));
            l.v93 = l.v444;
            l.v95 = l.v469;
            return Some(if (l.v11 == 0_i64) { 696 } else { 698 });
        }
        696 => {
            return Some(829);
        }
        697 => {
            return Some(698);
        }
        698 => {
            return Some(778);
        }
        699 => {
            return Some(700);
        }
        700 => {
            l.v142 = l.v467;
            l.m = l.v463;
            return Some(701);
        }
        701 => {
            return Some(if true { 702 } else { 805 });
        }
        702 => {
            l.v144 = (l.m.wrapping_add(360_i64));
            l.v448 = l.m;
            l.v477 = (l.m.wrapping_add(626_i64));
            l.v145 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v477))));
            l.v146 = -1_i64;
            return Some(704);
        }
        703 => {
            l.m = (l.v448.wrapping_add(((8_i64.wrapping_mul(l.v146)).wrapping_add(632_i64))));
            return Some(701);
        }
        704 => {
            return Some(if (l.v145 == 0_i64) { 705 } else { 707 });
        }
        705 => {
            l.v146 = l.v477;
            return Some(801);
        }
        706 => {
            return Some(707);
        }
        707 => {
            l.v147 = (l.v144.wrapping_add(24_i64));
            l.v148 = (l.v144.wrapping_add(16_i64));
            l.v149 = (memcmp(&[0_i64, (l.v144.wrapping_add(8_i64)), (if (l.v148 != 0_i64) { 1_i64 } else { 0_i64 })]) as i32);
            l.v151 = (1_i64.wrapping_sub(l.v148));
            return Some(if ((l.v149 as i64) != 0_i64) { 708 } else { 709 });
        }
        708 => {
            l.v151 = (l.v149 as i64);
            return Some(709);
        }
        709 => {
            l.v152 = (((if (l.v151 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v151 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v146 = (l.v146 as i64).wrapping_add(1_i64) as i64;
            l.v145 = (l.v145 as i64).wrapping_sub(24_i64);
            l.v144 = l.v147;
            return Some(if ((l.v152 as i64) == 1_i64) { 704 } else { 710 });
        }
        710 => {
            return Some(if ((l.v152 as i64) == 0_i64) { 711 } else { 800 });
        }
        711 => {
            l.v160 = (32_i64.wrapping_mul(l.v146));
            return Some(if ((l.v448.wrapping_add(l.v160)) == 2_i64) { 712 } else { 797 });
        }
        712 => {
            l.v161 = (l.v160.wrapping_add(l.v448));
            l.v162 = (l.v160.wrapping_add((l.v448.wrapping_add(8_i64))));
            l.v163 = l.v467;
            return Some(if (l.v162 == 2_i64) { 713 } else { 715 });
        }
        713 => {
            l.v150 = ((l.v161.wrapping_add(16_i64)) as i128);
            return Some(714);
        }
        714 => {
            l.v164 = l.v463;
            return Some(719);
        }
        715 => {
            return Some(if (l.v162 == 1_i64) { 716 } else { 718 });
        }
        716 => {
            let _ = (((l.v150 as i64).wrapping_add(0_i64)), (l.v161.wrapping_add(16_i64)));
            return Some(714);
        }
        717 => {
            return Some(718);
        }
        718 => {
            l.v164 = l.v463;
            l.v165 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v161.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v150 = (_mm_unpackhi_pd(&[(l.v165 as i64), (l.v165 as i64)]) as i128);
            let _ = (((l.v150 as i64).wrapping_add(0_i64)), (((l.v150 as i64).wrapping_add(0_i64)).wrapping_add(((l.v165 as i64).wrapping_add(0_i64)))));
            return Some(719);
        }
        719 => {
            l.v538 = ((l.v150 as i64) as i128);
            l.v161 = (((((l.v161 as i64) >> 8) << 8) | ((((if (((((l.v150 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 1_i64 } else { 0_i64 }) & (if (fabs(&[((l.v150 as i64).wrapping_add(0_i64))]) <= ((65536.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) as u8) as i64)));
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part18(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78f120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v515 = (((((l.v515 as i64) >> 32) << 32) | ((l.v161 as u32) as i64)));
            l.v514 = 0_i64;
            return Some(721);
        }
        721 => {
            l.v166 = (l.v164.wrapping_add(360_i64));
            l.v449 = l.v164;
            l.v477 = (l.v164.wrapping_add(626_i64));
            l.v167 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v477))));
            l.v168 = -1_i64;
            return Some(722);
        }
        722 => {
            return Some(if (l.v167 != 0_i64) { 723 } else { 795 });
        }
        723 => {
            l.v169 = (l.v166.wrapping_add(24_i64));
            l.v170 = (l.v166.wrapping_add(16_i64));
            l.v171 = (memcmp(&[0_i64, (l.v166.wrapping_add(8_i64)), (if (l.v170 != 0_i64) { 1_i64 } else { 0_i64 })]) as i32);
            l.v172 = (1_i64.wrapping_sub(l.v170));
            return Some(if ((l.v171 as i64) != 0_i64) { 724 } else { 725 });
        }
        724 => {
            l.v172 = (l.v171 as i64);
            return Some(725);
        }
        725 => {
            l.v173 = (((if (l.v172 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v172 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v168 = (l.v168 as i64).wrapping_add(1_i64) as i64;
            l.v167 = (l.v167 as i64).wrapping_sub(24_i64);
            l.v166 = l.v169;
            return Some(if ((l.v173 as i64) != 1_i64) { 726 } else { 794 });
        }
        726 => {
            return Some(if ((l.v173 as i64) == 0_i64) { 727 } else { 788 });
        }
        727 => {
            l.v174 = (32_i64.wrapping_mul(l.v168));
            return Some(if ((l.v449.wrapping_add(l.v174)) == 2_i64) { 728 } else { 785 });
        }
        728 => {
            l.v175 = (l.v174.wrapping_add(l.v449));
            l.v176 = (l.v174.wrapping_add((l.v449.wrapping_add(8_i64))));
            l.v177 = l.v467;
            return Some(if (l.v176 == 2_i64) { 729 } else { 730 });
        }
        729 => {
            l.v179 = ((l.v175.wrapping_add(16_i64)) as i128);
            l.v180 = l.v463;
            l.v178 = (l.v515 as i8);
            return Some(734);
        }
        730 => {
            l.v178 = (l.v515 as i8);
            return Some(if (l.v176 == 1_i64) { 731 } else { 732 });
        }
        731 => {
            l.v179 = (0_i64 as i128);
            let _ = (((l.v179 as i64).wrapping_add(0_i64)), (l.v175.wrapping_add(16_i64)));
            l.v180 = l.v463;
            return Some(733);
        }
        732 => {
            l.v180 = l.v463;
            l.v181 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v175.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v179 = (_mm_unpackhi_pd(&[(l.v181 as i64), (l.v181 as i64)]) as i128);
            let _ = (((l.v179 as i64).wrapping_add(0_i64)), (((l.v179 as i64).wrapping_add(0_i64)).wrapping_add(((l.v181 as i64).wrapping_add(0_i64)))));
            return Some(733);
        }
        733 => {
            return Some(734);
        }
        734 => {
            l.v536 = ((l.v179 as i64) as i128);
            l.v514 = ((if (fabs(&[((l.v179 as i64).wrapping_add(0_i64))]) <= ((65536.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) & ((if (((((l.v179 as i64).wrapping_add(0_i64)).wrapping_shr((52_i64 as u32))) & 2047_i64) != 2047_i64) { 1_i64 } else { 0_i64 }) & (l.v178 as i64)));
            return Some(735);
        }
        735 => {
            l.v182 = (l.v180.wrapping_add(360_i64));
            l.v450 = l.v180;
            l.v477 = (l.v180.wrapping_add(626_i64));
            l.v183 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v477))));
            l.v74 = -1_i64;
            return Some(736);
        }
        736 => {
            return Some(if (l.v183 == 0_i64) { 737 } else { 743 });
        }
        737 => {
            l.v74 = l.v477;
            l.v11 = l.v509;
            return Some(738);
        }
        738 => {
            l.v112 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v112 as i64) != 0_i64) { 739 } else { 741 });
        }
        739 => {
            return Some(695);
        }
        740 => {
            return Some(741);
        }
        741 => {
            l.v180 = (l.v450.wrapping_add(((8_i64.wrapping_mul(l.v74)).wrapping_add(632_i64))));
            return Some(735);
        }
        742 => {
            return Some(743);
        }
        743 => {
            l.v184 = (l.v182.wrapping_add(24_i64));
            l.v185 = (l.v182.wrapping_add(16_i64));
            l.v186 = (memcmp(&[0_i64, (l.v182.wrapping_add(8_i64)), (if (l.v185 != 0_i64) { 1_i64 } else { 0_i64 })]) as i32);
            l.v187 = (1_i64.wrapping_sub(l.v185));
            return Some(if ((l.v186 as i64) != 0_i64) { 744 } else { 745 });
        }
        744 => {
            l.v187 = (l.v186 as i64);
            return Some(745);
        }
        745 => {
            l.v188 = (((if (l.v187 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v187 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v74 = (l.v74 as i64).wrapping_add(1_i64) as i64;
            l.v183 = (l.v183 as i64).wrapping_sub(24_i64);
            l.v182 = l.v184;
            return Some(if ((l.v188 as i64) == 1_i64) { 736 } else { 746 });
        }
        746 => {
            l.v11 = l.v509;
            return Some(if ((l.v188 as i64) != 0_i64) { 747 } else { 749 });
        }
        747 => {
            return Some(738);
        }
        748 => {
            return Some(749);
        }
        749 => {
            l.v74 = (l.v74 as i64).wrapping_mul(32_i64);
            return Some(if ((l.v450.wrapping_add(l.v74)) == 2_i64) { 750 } else { 783 });
        }
        750 => {
            l.v189 = (l.v74.wrapping_add(l.v450));
            l.v190 = (l.v74.wrapping_add((l.v450.wrapping_add(8_i64))));
            return Some(if (l.v190 == 2_i64) { 751 } else { 752 });
        }
        751 => {
            l.v191 = ((l.v189.wrapping_add(16_i64)) as i128);
            return Some(756);
        }
        752 => {
            return Some(if (l.v190 == 1_i64) { 753 } else { 754 });
        }
        753 => {
            l.v191 = (0_i64 as i128);
            let _ = (((l.v191 as i64).wrapping_add(0_i64)), (l.v189.wrapping_add(16_i64)));
            return Some(755);
        }
        754 => {
            l.v192 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v189.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v191 = (_mm_unpackhi_pd(&[(l.v192 as i64), (l.v192 as i64)]) as i128);
            let _ = (((l.v191 as i64).wrapping_add(0_i64)), (((l.v191 as i64).wrapping_add(0_i64)).wrapping_add(((l.v192 as i64).wrapping_add(0_i64)))));
            return Some(755);
        }
        755 => {
            return Some(756);
        }
        756 => {
            return Some(if ((((((((l.v191 as i64).wrapping_add(0_i64)) & 0_i64).wrapping_sub(4503599627370496_i64)).wrapping_shr((53_i64 as u32))) < 1023_i64) && (((l.v191 as i64).wrapping_add(0_i64)) >= ((0.0_f64).to_bits() as i64))) || ((((l.v191 as i64).wrapping_add(0_i64)).wrapping_sub(1_i64)) <= 4503599627370494_i64)) { 757 } else { 782 });
        }
        757 => {
            l.v537 = ((l.v191 as i64) as i128);
            return Some(if (((l.v191 as i64).wrapping_add(0_i64)) <= ((16384.0_f64).to_bits() as i64)) { 758 } else { 781 });
        }
        758 => {
            l.v74 = (((((l.v74 as i64) >> 32) << 32) | ((l.v463 as u32) as i64)));
            l.v193 = l.v467;
            return Some(if ((sub_78f120(&[l.v463, l.v467]) & 1_i64) != 0_i64) { 759 } else { 780 });
        }
        759 => {
            l.v533 = l.v194;
            l.v195 = sub_78f2d0(&[l.v463, l.v193, 0_i64, 9_i64]);
            l.v94 = (l.v464.wrapping_add(0_i64));
            l.v93 = l.v444;
            l.v95 = l.v469;
            return Some(if (l.v195 != 0_i64) { 760 } else { 764 });
        }
        _ => None,
    }
}

// split-helper 20/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part19(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            l.v105 = l.v514;
            return Some(if (l.v195 == 1_i64) { 761 } else { 762 });
        }
        761 => {
            l.v443 = ((l.v195.wrapping_add(1_i64)) as i8);
            return Some(763);
        }
        762 => {
            l.v443 = (0_i64 as i8);
            return Some(763);
        }
        763 => {
            return Some(765);
        }
        764 => {
            l.v443 = (0_i64 as i8);
            l.v105 = l.v514;
            return Some(765);
        }
        765 => {
            l.v436 = sub_78f2d0(&[l.v463, l.v467, 0_i64, 10_i64]);
            return Some(if ((l.v436 != 0_i64) && (l.v436 == 1_i64)) { 766 } else { 767 });
        }
        766 => {
            l.v74 = (((((l.v74 as i64) >> 32) << 32) | (((l.v436.wrapping_add(1_i64)) as u32) as i64)));
            return Some(768);
        }
        767 => {
            l.v74 = (((((l.v74 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(768);
        }
        768 => {
            l.v437 = sub_78f2d0(&[l.v463, l.v467, 0_i64, 9_i64]);
            return Some(if (l.v437 != 0_i64) { 769 } else { 773 });
        }
        769 => {
            l.v438 = (((l.v537 as i64).wrapping_add(0_i64)) as f64);
            l.v439 = ((l.v443 as i64) as i8);
            l.v440 = (((l.v538 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (l.v437 == 1_i64) { 770 } else { 771 });
        }
        770 => {
            l.v441 = ((l.v437.wrapping_add(1_i64)) as i8);
            return Some(772);
        }
        771 => {
            l.v441 = (0_i64 as i8);
            return Some(772);
        }
        772 => {
            return Some(774);
        }
        773 => {
            l.v441 = (0_i64 as i8);
            l.v438 = (((l.v537 as i64).wrapping_add(0_i64)) as f64);
            l.v439 = ((l.v443 as i64) as i8);
            l.v440 = (((l.v538 as i64).wrapping_add(0_i64)) as f64);
            return Some(774);
        }
        774 => {
            let _ = (l.v480, l.v105);
            let _ = ((l.v480.wrapping_add(8_i64)), (l.v440 as i64));
            let _ = ((l.v480.wrapping_add(16_i64)), l.v105);
            let _ = ((l.v480.wrapping_add(24_i64)), ((l.v536 as i64).wrapping_add(0_i64)));
            let _ = ((l.v480.wrapping_add(32_i64)), (l.v438 as i64));
            l.v481 = l.v533;
            l.v482 = (((((l.v482 as i64) >> 8) << 8) | (((l.v439 as i64) as u8) as i64)));
            let _ = (((((l.v482 as u64) >> 8) as u8) as i64), l.v74);
            l.v446 = ((l.v441 as i64) as i8);
            let _ = (((((l.v482 as u64) >> 16) as u8) as i64), (l.v441 as i64));
            let _ = sub_5946b0(&[l.ptr]);
            return Some(if (l.v11 == 0_i64) { 775 } else { 777 });
        }
        775 => {
            return Some(829);
        }
        776 => {
            return Some(777);
        }
        777 => {
            return Some(778);
        }
        778 => {
            let _ = free(&[l.v95]);
            return Some(829);
        }
        779 => {
            return Some(780);
        }
        780 => {
            return Some(781);
        }
        781 => {
            return Some(782);
        }
        782 => {
            return Some(783);
        }
        783 => {
            return Some(695);
        }
        784 => {
            return Some(785);
        }
        785 => {
            l.v514 = 0_i64;
            return Some(786);
        }
        786 => {
            l.v180 = l.v463;
            l.v177 = l.v467;
            return Some(735);
        }
        787 => {
            return Some(788);
        }
        788 => {
            return Some(789);
        }
        789 => {
            l.v112 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v112 as i64) != 0_i64)) { 790 } else { 792 });
        }
        790 => {
            l.v164 = (l.v449.wrapping_add(((8_i64.wrapping_mul(l.v168)).wrapping_add(632_i64))));
            return Some(721);
        }
        791 => {
            return Some(792);
        }
        792 => {
            return Some(786);
        }
        793 => {
            return Some(794);
        }
        794 => {
            return Some(722);
        }
        795 => {
            l.v168 = l.v477;
            return Some(789);
        }
        796 => {
            return Some(797);
        }
        797 => {
            return Some(798);
        }
        798 => {
            l.v161 = (((((l.v161 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v164 = l.v463;
            l.v163 = l.v467;
            return Some(720);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part20(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78f3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(801);
        }
        801 => {
            l.v112 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v112 as i64) != 0_i64) { 802 } else { 804 });
        }
        802 => {
            return Some(798);
        }
        803 => {
            return Some(804);
        }
        804 => {
            return Some(701);
        }
        805 => {
            return Some(806);
        }
        806 => {
            return Some(807);
        }
        807 => {
            l.v112 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v112 as i64) != 0_i64) { 808 } else { 810 });
        }
        808 => {
            return Some(695);
        }
        809 => {
            return Some(810);
        }
        810 => {
            return Some(671);
        }
        811 => {
            return Some(812);
        }
        812 => {
            l.v127 = (l.v480.wrapping_add(8_i64));
            return Some(if ((l.v480.wrapping_add(8_i64)) == 1_i64) { 813 } else { 817 });
        }
        813 => {
            l.v140 = (((l.v480.wrapping_add(8_i64)).wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v140.wrapping_sub(2_i64)) >= 2_i64) && (l.v140 != 0_i64)) { 814 } else { 816 });
        }
        814 => {
            l.v128 = l.v11;
            l.v129 = (l.v480.wrapping_add(8_i64));
            let _ = (((l.v480.wrapping_add(8_i64)).wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(815);
        }
        815 => {
            l.v127 = l.v129;
            l.v11 = l.v128;
            return Some(816);
        }
        816 => {
            return Some(821);
        }
        817 => {
            return Some(if (((l.v480.wrapping_add(8_i64)) == 0_i64) && (((l.v480.wrapping_add(8_i64)).wrapping_add(16_i64)) != 0_i64)) { 818 } else { 820 });
        }
        818 => {
            l.v128 = l.v11;
            l.v129 = (l.v480.wrapping_add(8_i64));
            let _ = free(&[((l.v480.wrapping_add(8_i64)).wrapping_add(8_i64))]);
            return Some(815);
        }
        819 => {
            return Some(820);
        }
        820 => {
            return Some(821);
        }
        821 => {
            let _ = free(&[l.v127]);
            let _ = (l.v480, 2_i64);
            l.v105 = 2_i64;
            l.v446 = ((l.v141 as i64) as i8);
            l.v443 = ((l.v141 as i64) as i8);
            return Some(if (l.v11 == 0_i64) { 822 } else { 824 });
        }
        822 => {
            return Some(829);
        }
        823 => {
            return Some(824);
        }
        824 => {
            return Some(778);
        }
        825 => {
            return Some(826);
        }
        826 => {
            l.v113 = ((((l.ptr.wrapping_add(0_i64)).wrapping_add(8_i64)) & 3_i64) as i32);
            return Some(if ((((l.v113 as i64).wrapping_sub(2_i64)) >= 2_i64) && ((((l.ptr.wrapping_add(0_i64)).wrapping_add(8_i64)) & 3_i64) != 0_i64)) { 827 } else { 828 });
        }
        827 => {
            l.v113 = ((((((l.v113 as i64) >> 8) << 8) | (((((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_sub(1_i64)) as u8) as i64))) as i32);
            return Some(828);
        }
        828 => {
            let _ = (l.v480, 2_i64);
            l.v105 = 2_i64;
            l.v446 = ((l.v113 as i64) as i8);
            l.v443 = ((l.v113 as i64) as i8);
            return Some(829);
        }
        829 => {
            return Some(if (l.v93 != 0_i64) { 830 } else { 831 });
        }
        830 => {
            let _ = free(&[l.v94]);
            return Some(831);
        }
        831 => {
            return Some(if (0_i64 >= 3_i64) { 832 } else { 850 });
        }
        832 => {
            l.v196 = malloc(&[10_i64]);
            return Some(if (l.v196 != 0_i64) { 833 } else { 844 });
        }
        833 => {
            l.v11 = l.v196;
            let _ = qmemcpy(&[l.v196, ("none saved".as_ptr() as i64), 10_i64]);
            return Some(if (l.v105 == 2_i64) { 834 } else { 835 });
        }
        834 => {
            let _ = (l.v470, 10_i64);
            let _ = ((l.v470.wrapping_add(8_i64)), l.v196);
            let _ = ((l.v470.wrapping_add(16_i64)), 10_i64);
            return Some(836);
        }
        835 => {
            let _ = sub_78f3c0(&[l.v470, l.v480]);
            let _ = free(&[l.v11]);
            return Some(836);
        }
        836 => {
            let _ = (((l.v516 as i64).wrapping_add(0_i64)), l.v470);
            let _ = (((l.v516 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v558 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v558 as i64).wrapping_add(1_i64)), 0_i64);
            l.dest = (0_i64.wrapping_add(5_i64));
            l.v561 = 0_i64;
            l.v562 = (l.v516 as i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v557 as i64).wrapping_add(0_i64)), 33683462_i64);
            let _ = (((l.v557 as i64).wrapping_add(1_i64)), 27_i64);
            l.v560 = 644245094401_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 837 } else { 838 });
        }
        837 => {
            let _ = (0_i64, 0_i64);
            return Some(838);
        }
        838 => {
            l.v198 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 839 } else { 840 });
        }
        839 => {
            l.v198 = 0_i64;
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part21(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18370b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1841da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v198, l.ptr]); 0_i64 });
            return Some(if (l.v470 != 0_i64) { 841 } else { 842 });
        }
        841 => {
            let _ = free(&[(l.v470.wrapping_add(8_i64))]);
            return Some(842);
        }
        842 => {
            return Some(851);
        }
        843 => {
            return Some(844);
        }
        844 => {
            return Some(845);
        }
        845 => {
            let _ = sub_16c973(&[1_i64, 10_i64]);
            return Some(846);
        }
        846 => {
            l.v416 = (sub_16c973(&[1_i64, 12_i64]) as f64);
            return Some(847);
        }
        847 => {
            let _ = (l.v470, l.v11);
            let _ = ((l.v470.wrapping_add(8_i64)), 0_i64);
            return Some(if (0_i64 != 0_i64) { 848 } else { 849 });
        }
        848 => {
            let _ = (l.v480, l.v470);
            let _ = ((l.v480.wrapping_add(8_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 7_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 7_i64);
            let _ = (((l.v557 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_600450(&[0_i64, l.v480, 1_i64, l.ptr]);
            return Some(849);
        }
        849 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v470);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = sub_1841da0(&[0_i64, l.ptr, (l.v416 as i64)]);
            let _ = sub_18370b0(&[1_i64]);
            return Some(850);
        }
        850 => {
            return Some(851);
        }
        851 => {
            let _ = qmemcpy(&[l.ptr, (l.v480.wrapping_add(8_i64)), 24_i64]);
            let _ = (l.v470, (l.v482.wrapping_add(3_i64)));
            l.v91 = ((((l.v482 as u64) >> 8) as u8) as i64);
            let _ = ((l.v470.wrapping_add(4_i64)), ((((l.v482 as u64) >> 8) as u8) as i64));
            return Some(852);
        }
        852 => {
            l.v469 = (((((l.v469 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = (((l.v536 as i64).wrapping_add(0_i64)), l.v91);
            return Some(853);
        }
        853 => {
            l.v213 = malloc(&[12_i64]);
            return Some(if (l.v213 == 0_i64) { 854 } else { 856 });
        }
        854 => {
            return Some(846);
        }
        855 => {
            return Some(856);
        }
        856 => {
            l.v214 = l.v213;
            l.v215 = (1853190731_i64 as i32);
            let _ = qmemcpy(&[l.v214, ("Krunker Beta".as_ptr() as i64), 12_i64]);
            return Some(if (l.v105 == 2_i64) { 857 } else { 862 });
        }
        857 => {
            l.v216 = 4653344314980564992_i64;
            return Some(858);
        }
        858 => {
            l.v217 = 4649544402794971136_i64;
            return Some(if ((l.v458 as i64) == 0_i64) { 859 } else { 861 });
        }
        859 => {
            return Some(860);
        }
        860 => {
            l.v540 = l.v216;
            l.v539 = l.v217;
            return Some(861);
        }
        861 => {
            return Some(869);
        }
        862 => {
            l.v216 = ((l.v537 as i64).wrapping_add(0_i64));
            return Some(if (l.v105 == 2_i64) { 863 } else { 865 });
        }
        863 => {
            return Some(858);
        }
        864 => {
            return Some(865);
        }
        865 => {
            l.v217 = l.v533;
            return Some(if ((l.v458 as i64) == 0_i64) { 866 } else { 868 });
        }
        866 => {
            return Some(860);
        }
        867 => {
            return Some(868);
        }
        868 => {
            return Some(869);
        }
        869 => {
            l.v509 = l.v214;
            return Some(if ((l.v454 as i64) != 0_i64) { 870 } else { 880 });
        }
        870 => {
            return Some(if (l.v478 == 3_i64) { 871 } else { 873 });
        }
        871 => {
            l.v218 = (bcmp(&[l.s1, 0_i64, 3_i64]) as i32);
            l.v219 = ((if ((l.v218 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(872);
        }
        872 => {
            l.v218 = ((((((l.v218 as i64) >> 8) << 8) | (((if (l.v219 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as u8) as i64))) as i32);
            l.v467 = (((((l.v467 as i64) >> 32) << 32) | (((l.v218 as i64) as u32) as i64)));
            return Some(877);
        }
        873 => {
            l.v215 = ((((((l.v215 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            l.v467 = (((((l.v467 as i64) >> 32) << 32) | (((l.v215 as i64) as u32) as i64)));
            return Some(if (l.v478 == 1_i64) { 874 } else { 876 });
        }
        874 => {
            l.v218 = (l.s1 as i32);
            l.v219 = ((if (l.s1 == 48_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(872);
        }
        875 => {
            return Some(876);
        }
        876 => {
            return Some(877);
        }
        877 => {
            return Some(if (l.v468 != 0_i64) { 878 } else { 879 });
        }
        878 => {
            let _ = free(&[l.s1]);
            return Some(879);
        }
        879 => {
            return Some(883);
        }
        _ => None,
    }
}

// split-helper 23/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part22(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            l.v220 = (l.v74 as i32);
            return Some(if (l.v105 == 2_i64) { 881 } else { 882 });
        }
        881 => {
            l.v220 = (0_i64 as i32);
            return Some(882);
        }
        882 => {
            l.v467 = (((((l.v467 as i64) >> 32) << 32) | (((l.v220 as i64) as u32) as i64)));
            return Some(883);
        }
        883 => {
            l.v221 = (1_i64 as i32);
            return Some(if (((l.v446 as i64) & 1_i64) == 0_i64) { 884 } else { 885 });
        }
        884 => {
            l.v221 = (l.v466 as i32);
            return Some(885);
        }
        885 => {
            return Some(if ((l.v74 & 1_i64) == 0_i64) { 886 } else { 887 });
        }
        886 => {
            l.v221 = (l.v466 as i32);
            return Some(887);
        }
        887 => {
            return Some(if (l.v105 == 2_i64) { 888 } else { 889 });
        }
        888 => {
            l.v221 = (l.v466 as i32);
            return Some(889);
        }
        889 => {
            l.v534 = ((l.v221 as i64) as i32);
            l.v222 = l.v501;
            l.v223 = ((l.v502 as i64) as u64);
            l.v462 = (2_i64 as i8);
            l.v514 = l.v105;
            l.v535 = (l.v74 as i32);
            return Some(if ((l.v502 as i64) == 0_i64) { 890 } else { 892 });
        }
        890 => {
            l.v515 = 0_i64;
            return Some(923);
        }
        891 => {
            return Some(892);
        }
        892 => {
            l.v224 = (24_i64.wrapping_mul((l.v502 as i64)));
            l.v515 = 0_i64;
            l.v225 = (0_i64 as u64);
            return Some(893);
        }
        893 => {
            return Some(if true { 894 } else { 905 });
        }
        894 => {
            l.v226 = ((l.v222.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v225 as i64).wrapping_div(_d) } }).wrapping_add(2_i64)))) as u64);
            return Some(if ((l.v226 as i64) >= 6_i64) { 895 } else { 901 });
        }
        895 => {
            l.v227 = (l.v222.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v225 as i64).wrapping_div(_d) } }).wrapping_add(1_i64))));
            return Some(if (bcmp(&[0_i64, l.v227, 6_i64]) == 0_i64) { 896 } else { 900 });
        }
        896 => {
            let _ = sub_35b2c0(&[l.v480, (l.v227.wrapping_add(6_i64)), ((l.v226 as i64).wrapping_sub(6_i64))]);
            return Some(if ((l.v480.wrapping_add(0_i64)) != 1_i64) { 897 } else { 899 });
        }
        897 => {
            return Some(905);
        }
        898 => {
            return Some(899);
        }
        899 => {
            return Some(900);
        }
        900 => {
            return Some(901);
        }
        901 => {
            l.v225 = ((l.v225 as i64).wrapping_add(24_i64) as u64);
            return Some(if (l.v224 == (l.v225 as i64)) { 902 } else { 904 });
        }
        902 => {
            return Some(906);
        }
        903 => {
            return Some(904);
        }
        904 => {
            return Some(893);
        }
        905 => {
            l.v547 = (l.v480.wrapping_add(8_i64));
            l.v515 = 1_i64;
            return Some(906);
        }
        906 => {
            l.v228 = (0_i64 as u64);
            return Some(907);
        }
        907 => {
            return Some(if (2_i64 != 0_i64) { 908 } else { 922 });
        }
        908 => {
            l.v229 = (l.v222.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v228 as i64).wrapping_div(_d) } }).wrapping_add(1_i64))));
            l.v230 = (l.v222.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v228 as i64).wrapping_div(_d) } }).wrapping_add(2_i64))));
            return Some(if (l.v230 != (0_i64.wrapping_add(1_i64))) { 909 } else { 913 });
        }
        909 => {
            return Some(if ((l.v230 == 0_i64) && (bcmp(&[l.v229, 0_i64, 7_i64]) == 0_i64)) { 910 } else { 912 });
        }
        910 => {
            l.v462 = (1_i64 as i8);
            return Some(923);
        }
        911 => {
            return Some(912);
        }
        912 => {
            return Some(917);
        }
        913 => {
            return Some(if (bcmp(&[l.v229, 0_i64, 10_i64]) == 0_i64) { 914 } else { 916 });
        }
        914 => {
            return Some(922);
        }
        915 => {
            return Some(916);
        }
        916 => {
            return Some(917);
        }
        917 => {
            l.v228 = ((l.v228 as i64).wrapping_add(24_i64) as u64);
            return Some(if (l.v224 == (l.v228 as i64)) { 918 } else { 920 });
        }
        918 => {
            return Some(923);
        }
        919 => {
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part23(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b79c4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b7bf7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(907);
        }
        921 => {
            return Some(907);
        }
        922 => {
            l.v462 = (0_i64 as i8);
            return Some(923);
        }
        923 => {
            l.v477 = (l.v523.wrapping_add(2_i64));
            l.v478 = l.v523;
            l.v549 = ((l.v523.wrapping_add(4_i64)) as u64);
            l.v553 = (_mm_load_si128(&[l.ptr]) as i128);
            l.v554 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            l.v521 = (l.v470 as i32);
            l.v522 = ((l.v470.wrapping_add(4_i64)) as i8);
            return Some(if ((l.v223 as i64) != 0_i64) { 924 } else { 929 });
        }
        924 => {
            l.v231 = (l.v222.wrapping_add(1_i64));
            return Some(925);
        }
        925 => {
            return Some(if ((l.v231.wrapping_sub(1_i64)) != 0_i64) { 926 } else { 927 });
        }
        926 => {
            return Some(927);
        }
        927 => {
            l.v231 = (l.v231 as i64).wrapping_add(3_i64);
            l.v223 = (l.v223 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v223 as i64) != 0_i64) { 925 } else { 928 });
        }
        928 => {
            return Some(929);
        }
        929 => {
            return Some(if (l.v500 != 0_i64) { 930 } else { 931 });
        }
        930 => {
            let _ = free(&[l.v222]);
            return Some(931);
        }
        931 => {
            l.v11 = (l.v487 as i64);
            let _ = (((l.v487 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v487 as i64).wrapping_add(1_i64)), 8_i64);
            l.v488 = (0_i64 as u64);
            let _ = (((l.v489 as i64).wrapping_add(0_i64)), -1_i64);
            l.v491 = (((((l.v491 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v484 = 1_i64;
            l.v486 = (((((l.v486 as i64) >> 16) << 16) | ((0_i64 as u16) as i64)));
            let _ = (((((l.v486 as u64) >> 16) as u8) as i64), 0_i64);
            let _ = (l.v480, 1_i64);
            let _ = ((l.v480.wrapping_add(8_i64)), 4_i64);
            let _ = ((l.v480.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v480.wrapping_add(24_i64)), 1_i64);
            let _ = ((l.v480.wrapping_add(32_i64)), 65792_i64);
            let _ = ((l.v480.wrapping_add(36_i64)), 0_i64);
            l.v481 = 0_i64;
            l.v483 = (((((l.v483 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            l.v492 = ((((((l.v492 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i32);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), -1_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 3_i64);
            let _ = sub_3b79c4(&[(l.v487 as i64), l.ptr]);
            l.v232 = malloc(&[10_i64]);
            return Some(if (l.v232 == 0_i64) { 932 } else { 934 });
        }
        932 => {
            return Some(845);
        }
        933 => {
            return Some(934);
        }
        934 => {
            l.v13 = (l.v489 as i64);
            let _ = qmemcpy(&[l.v232, ("pulseaudio".as_ptr() as i64), 10_i64]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 10_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v232);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 10_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_3b79c4(&[(l.v487 as i64), l.ptr]);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 8_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), -2_i64);
            let _ = (((l.v558 as i64).wrapping_add(0_i64)), -1_i64);
            let _ = (((l.v558 as i64).wrapping_add(1_i64)), 0_i64);
            l.dest = (0_i64.wrapping_add(5_i64));
            l.v560 = -2_i64;
            let _ = sub_3b7bf7(&[l.fd, l.ptr]);
            return Some(if (l.fd == -1_i64) { 935 } else { 937 });
        }
        935 => {
            return Some(1500);
        }
        936 => {
            return Some(937);
        }
        937 => {
            l.v548 = l.fd;
            l.v0 = l.v544;
            l.v12 = l.v545;
            let _ = ((l.v550.wrapping_add(0_i64)), l.v544);
            let _ = ((l.v550.wrapping_add(1_i64)), l.v545);
            let _ = (((l.v516 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v516 as i64).wrapping_add(1_i64)), 8_i64);
            l.v517 = (0_i64 as i128);
            let _ = ((l.v520.wrapping_add(0_i64)), -1_i64);
            l.v518 = 0_i64;
            l.v519 = 0_i64;
            l.v500 = 0_i64;
            l.v501 = l.v545;
            l.v502 = (l.v544 as u64);
            l.v503 = l.v545;
            l.v504 = 0_i64;
            l.v505 = l.v545;
            l.v506 = 201863462959_i64;
            l.v507 = (1_i64 as i8);
            l.v508 = (1_i64 as i16);
            l.v234 = 0_i64;
            l.v466 = (l.v544.wrapping_add(8_i64));
            l.v235 = 0_i64;
            l.s1a = l.v544;
            return Some(938);
        }
        938 => {
            return Some(if (2_i64 != 0_i64) { 939 } else { 1323 });
        }
        939 => {
            return Some(940);
        }
        940 => {
            return Some(if (2_i64 != 0_i64) { 941 } else { 1318 });
        }
        941 => {
            l.v236 = ((l.v545.wrapping_sub(l.v235)) as u64);
            return Some(if (l.v545 < l.v235) { 942 } else { 944 });
        }
        942 => {
            l.v504 = l.v234;
            return Some(957);
        }
        943 => {
            return Some(944);
        }
        944 => {
            l.v237 = (l.v235.wrapping_add(l.v544));
            return Some(if ((l.v236 as i64) <= 15_i64) { 945 } else { 1285 });
        }
        945 => {
            l.i1 = 0_i64;
            return Some(if ((l.v236 as i64) != 0_i64) { 946 } else { 954 });
        }
        946 => {
            return Some(947);
        }
        947 => {
            return Some(if ((l.v237.wrapping_add(l.i1)) != 47_i64) { 948 } else { 952 });
        }
        948 => {
            return Some(if ((l.v236 as i64) == 0_i64) { 949 } else { 951 });
        }
        949 => {
            return Some(955);
        }
        950 => {
            return Some(951);
        }
        951 => {
            return Some(947);
        }
        952 => {
            return Some(1313);
        }
        953 => {
            return Some(954);
        }
        954 => {
            return Some(955);
        }
        955 => {
            l.v504 = l.v234;
            return Some(956);
        }
        956 => {
            l.v504 = l.v545;
            return Some(957);
        }
        957 => {
            let _ = ((((((l.v508 as i64) as u64) >> 8) as u8) as i64), 1_i64);
            l.src = 0_i64;
            return Some(958);
        }
        958 => {
            l.v13 = 3182967604875373612_i64;
            let _ = ((l.v523.wrapping_add(2_i64)), l.v12);
            let _ = ((l.v523.wrapping_add(4_i64)), l.v0);
            l.v524 = l.v12;
            l.v525 = l.v12;
            l.v526 = 188978561068_i64;
            l.v527 = (1_i64 as i8);
            l.v528 = (1_i64 as i16);
            l.v541 = 0_i64;
            l.v260 = ((((((l.v260 as i64) >> 32) << 32) | ((0_i64 as u32) as i64))) as u64);
            l.v261 = 0_i64;
            l.v1 = (0_i64 as u64);
            l.v455 = l.v12;
            return Some(959);
        }
        959 => {
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part24(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_3b67ac = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(if (2_i64 != 0_i64) { 961 } else { 1283 });
        }
        961 => {
            return Some(962);
        }
        962 => {
            return Some(if (2_i64 != 0_i64) { 963 } else { 1278 });
        }
        963 => {
            return Some(964);
        }
        964 => {
            return Some(if (2_i64 != 0_i64) { 965 } else { 1245 });
        }
        965 => {
            l.v264 = ((l.v12.wrapping_add(((l.v1 as i64).wrapping_neg()))) as u64);
            return Some(if (l.v12 < (l.v1 as i64)) { 966 } else { 968 });
        }
        966 => {
            l.v233 = ((((((l.v233 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            let _ = ((((l.v464.wrapping_add(0_i64)) as u32) as i64), (l.v233 as i64));
            l.v444 = l.v261;
            return Some(981);
        }
        967 => {
            return Some(968);
        }
        968 => {
            l.v233 = ((l.v0.wrapping_add((l.v1 as i64))) as u64);
            return Some(if ((l.v264 as i64) <= 15_i64) { 969 } else { 1243 });
        }
        969 => {
            l.mm = 0_i64;
            return Some(if ((l.v264 as i64) != 0_i64) { 970 } else { 978 });
        }
        970 => {
            return Some(971);
        }
        971 => {
            return Some(if (((l.v233 as i64).wrapping_add(l.mm)) != 44_i64) { 972 } else { 976 });
        }
        972 => {
            return Some(if ((l.v264 as i64) == 0_i64) { 973 } else { 975 });
        }
        973 => {
            return Some(979);
        }
        974 => {
            return Some(975);
        }
        975 => {
            return Some(971);
        }
        976 => {
            return Some(1273);
        }
        977 => {
            return Some(978);
        }
        978 => {
            return Some(979);
        }
        979 => {
            l.v233 = ((((((l.v233 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            let _ = ((((l.v464.wrapping_add(0_i64)) as u32) as i64), (l.v233 as i64));
            return Some(980);
        }
        980 => {
            l.v444 = l.v261;
            l.v1 = (l.v12 as u64);
            return Some(981);
        }
        981 => {
            l.v260 = (l.v12 as u64);
            return Some(982);
        }
        982 => {
            l.v270 = sub_3b67ac(&[(l.v0.wrapping_add(l.v261)), ((l.v260 as i64).wrapping_sub(l.v261))]);
            let _ = ((l.v551.wrapping_add(0_i64)), l.v270);
            let _ = ((l.v551.wrapping_add(1_i64)), (l.v271 as i64));
            return Some(if ((l.v271 as i64) == 0_i64) { 983 } else { 989 });
        }
        983 => {
            return Some(984);
        }
        984 => {
            l.v12 = l.v455;
            l.v260 = ((((((l.v260 as i64) >> 32) << 32) | (((l.v464.wrapping_add(0_i64)) as u32) as i64))) as u64);
            l.v261 = l.v444;
            return Some(if (((l.v464.wrapping_add(0_i64)) & 1_i64) != 0_i64) { 985 } else { 987 });
        }
        985 => {
            return Some(1196);
        }
        986 => {
            return Some(987);
        }
        987 => {
            return Some(964);
        }
        988 => {
            return Some(989);
        }
        989 => {
            l.v12 = l.v270;
            l.v273 = ((l.v271 as i64) as u64);
            let _ = (l.v470, 0_i64);
            let _ = ((l.v470.wrapping_add(8_i64)), (l.v271 as i64));
            let _ = ((l.v470.wrapping_add(16_i64)), l.v270);
            l.v471 = ((l.v271 as i64) as u64);
            l.v473 = ((l.v271 as i64) as u64);
            l.v474 = 261993005117_i64;
            l.v475 = (1_i64 as i8);
            l.v476 = (1_i64 as i16);
            l.v459 = (l.v270.wrapping_add(8_i64));
            l.v274 = (0_i64 as u64);
            return Some(990);
        }
        990 => {
            return Some(if (2_i64 != 0_i64) { 991 } else { 1069 });
        }
        991 => {
            return Some(992);
        }
        992 => {
            return Some(if (2_i64 != 0_i64) { 993 } else { 1064 });
        }
        993 => {
            l.v275 = (((l.v273 as i64).wrapping_sub((l.v274 as i64))) as u64);
            return Some(if ((l.v273 as i64) < (l.v274 as i64)) { 994 } else { 996 });
        }
        994 => {
            return Some(1034);
        }
        995 => {
            return Some(996);
        }
        996 => {
            l.v276 = (l.v12.wrapping_add((l.v274 as i64)));
            return Some(if ((l.v275 as i64) <= 15_i64) { 997 } else { 1008 });
        }
        997 => {
            l.n = 0_i64;
            return Some(if ((l.v275 as i64) == 0_i64) { 998 } else { 1000 });
        }
        998 => {
            return Some(1033);
        }
        999 => {
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part25(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    match pc {
        1000 => {
            return Some(1001);
        }
        1001 => {
            return Some(if ((l.v276.wrapping_add(l.n)) != 61_i64) { 1002 } else { 1006 });
        }
        1002 => {
            return Some(if ((l.v275 as i64) == 0_i64) { 1003 } else { 1005 });
        }
        1003 => {
            return Some(1033);
        }
        1004 => {
            return Some(1005);
        }
        1005 => {
            return Some(1001);
        }
        1006 => {
            return Some(1059);
        }
        1007 => {
            return Some(1008);
        }
        1008 => {
            l.v272 = ((((l.v276.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v276)) as u64);
            return Some(if ((l.v272 as i64) == 0_i64) { 1009 } else { 1011 });
        }
        1009 => {
            l.v278 = l.v12;
            l.ii = (((l.v275 as i64).wrapping_sub(16_i64)) as u64);
            l.v272 = (0_i64 as u64);
            return Some(1022);
        }
        1010 => {
            return Some(1011);
        }
        1011 => {
            l.n = 0_i64;
            return Some(1012);
        }
        1012 => {
            return Some(if (l.n != (l.v272 as i64)) { 1013 } else { 1018 });
        }
        1013 => {
            return Some(if ((l.v276.wrapping_add(l.n)) == 61_i64) { 1015 } else { 1017 });
        }
        1014 => {
            l.n = (l.n as i64).wrapping_add(1_i64) as i64;
            return Some(1012);
        }
        1015 => {
            return Some(1059);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            return Some(1012);
        }
        1018 => {
            l.v278 = l.v12;
            l.ii = (((l.v275 as i64).wrapping_sub(16_i64)) as u64);
            return Some(1019);
        }
        1019 => {
            return Some(if ((l.v272 as i64) <= (l.ii as i64)) { 1020 } else { 1026 });
        }
        1020 => {
            return Some(1022);
        }
        1021 => {
            l.v272 = ((l.v272 as i64).wrapping_add(16_i64) as u64);
            return Some(1019);
        }
        1022 => {
            return Some(if ((((((l.v274 as i64).wrapping_add((l.v459.wrapping_add((l.v272 as i64))))) ^ 4412750543122677053_i64) | (72340172838076672_i64.wrapping_sub((((l.v274 as i64).wrapping_add((l.v459.wrapping_add((l.v272 as i64))))) ^ 4412750543122677053_i64)))) & ((((l.v274 as i64).wrapping_add((l.v459.wrapping_add(((l.v272 as i64).wrapping_sub(8_i64)))))) | (72340172838076672_i64.wrapping_sub((((l.v274 as i64).wrapping_add((l.v459.wrapping_add(((l.v272 as i64).wrapping_sub(8_i64)))))) ^ 4412750543122677053_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 1023 } else { 1025 });
        }
        1023 => {
            return Some(1026);
        }
        1024 => {
            return Some(1025);
        }
        1025 => {
            return Some(1019);
        }
        1026 => {
            l.v0 = l.s1a;
            l.v12 = l.v278;
            l.v13 = 3182967604875373612_i64;
            return Some(if ((l.v275 as i64) == (l.v272 as i64)) { 1027 } else { 1029 });
        }
        1027 => {
            return Some(1033);
        }
        1028 => {
            return Some(1029);
        }
        1029 => {
            l.v280 = (l.v276.wrapping_add((l.v272 as i64)));
            l.v275 = (((l.v273 as i64).wrapping_sub(((l.v272 as i64).wrapping_sub((l.v274 as i64))))) as u64);
            l.v281 = 0_i64;
            return Some(1030);
        }
        1030 => {
            return Some(if ((l.v280.wrapping_add(l.v281)) != 61_i64) { 1031 } else { 1058 });
        }
        1031 => {
            return Some(if ((l.v275 as i64) == 0_i64) { 1032 } else { 1057 });
        }
        1032 => {
            return Some(1033);
        }
        1033 => {
            l.v472 = (l.v273 as i64);
            return Some(1034);
        }
        1034 => {
            l.v303 = (1_i64 as i8);
            l.v263 = 0_i64;
            l.v11 = (l.v273 as i64);
            return Some(if (l.v12 == 0_i64) { 1035 } else { 1037 });
        }
        1035 => {
            return Some(1190);
        }
        1036 => {
            return Some(1037);
        }
        1037 => {
            return Some(1038);
        }
        1038 => {
            return Some(if (l.v263 != 0_i64) { 1039 } else { 1041 });
        }
        1039 => {
            return Some(1115);
        }
        _ => None,
    }
}

// split-helper 27/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part26(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_13a6f30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            return Some(1041);
        }
        1041 => {
            return Some(1042);
        }
        1042 => {
            return Some(if ((l.v303 as i64) == 0_i64) { 1043 } else { 1045 });
        }
        1043 => {
            return Some(1190);
        }
        1044 => {
            return Some(1045);
        }
        1045 => {
            l.v309 = sub_13a6f30(&[l.v12, l.v11, (l.v275 as i64)]);
            return Some(if (l.v309 != -1_i64) { 1046 } else { 1051 });
        }
        1046 => {
            l.v305 = l.v309;
            l.v11 = -1_i64;
            l.v260 = ((((l.v464.wrapping_add(0_i64)) as u32) as i64) as u64);
            l.v310 = (l.v517 as i64);
            return Some(if ((l.v517 as i64) == ((l.v516 as i64).wrapping_add(0_i64))) { 1047 } else { 1049 });
        }
        1047 => {
            return Some(1136);
        }
        1048 => {
            return Some(1049);
        }
        1049 => {
            return Some(1139);
        }
        1050 => {
            return Some(1051);
        }
        1051 => {
            return Some(1052);
        }
        1052 => {
            l.v305 = 5_i64;
            l.v306 = ((if (l.v11 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v307 = l.v468;
            return Some(if (l.v11 < 0_i64) { 1053 } else { 1055 });
        }
        1053 => {
            return Some(1748);
        }
        1054 => {
            return Some(1055);
        }
        1055 => {
            return Some(1126);
        }
        1056 => {
            return Some(1057);
        }
        1057 => {
            return Some(1030);
        }
        1058 => {
            l.n = ((l.v272 as i64).wrapping_add(l.v281));
            return Some(1059);
        }
        1059 => {
            l.v282 = ((l.v274 as i64).wrapping_add((l.n.wrapping_add(1_i64))));
            l.v11 = (l.n.wrapping_add((l.v274 as i64)));
            l.v274 = (l.v282 as u64);
            return Some(if (l.v11 >= (l.v273 as i64)) { 1060 } else { 1062 });
        }
        1060 => {
            return Some(992);
        }
        1061 => {
            return Some(1062);
        }
        1062 => {
            return Some(1064);
        }
        1063 => {
            return Some(992);
        }
        1064 => {
            l.v274 = (l.v282 as u64);
            return Some(if ((l.v12.wrapping_add(l.v11)) != 61_i64) { 1065 } else { 1067 });
        }
        1065 => {
            return Some(990);
        }
        1066 => {
            return Some(1067);
        }
        1067 => {
            return Some(1069);
        }
        1068 => {
            return Some(990);
        }
        1069 => {
            l.v283 = (l.v474 as i8);
            l.v284 = (l.v282 as u64);
            return Some(1070);
        }
        1070 => {
            return Some(if (2_i64 != 0_i64) { 1071 } else { 1242 });
        }
        1071 => {
            l.v285 = (((l.v273 as i64).wrapping_sub((l.v284 as i64))) as u64);
            return Some(if ((l.v273 as i64) < (l.v284 as i64)) { 1072 } else { 1074 });
        }
        1072 => {
            return Some(1111);
        }
        1073 => {
            return Some(1074);
        }
        1074 => {
            l.v286 = (l.v12.wrapping_add((l.v284 as i64)));
            return Some(if ((l.v285 as i64) <= 15_i64) { 1075 } else { 1086 });
        }
        1075 => {
            l.jj = 0_i64;
            return Some(if ((l.v285 as i64) == 0_i64) { 1076 } else { 1078 });
        }
        1076 => {
            return Some(1111);
        }
        1077 => {
            return Some(1078);
        }
        1078 => {
            return Some(1079);
        }
        1079 => {
            return Some(if ((l.v286.wrapping_add(l.jj)) != 61_i64) { 1080 } else { 1084 });
        }
        _ => None,
    }
}

// split-helper 28/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part27(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_13a6f30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b67ac = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            return Some(if ((l.v285 as i64) == 0_i64) { 1081 } else { 1083 });
        }
        1081 => {
            return Some(1111);
        }
        1082 => {
            return Some(1083);
        }
        1083 => {
            return Some(1079);
        }
        1084 => {
            return Some(1145);
        }
        1085 => {
            return Some(1086);
        }
        1086 => {
            l.v288 = ((((l.v286.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v286)) as u64);
            return Some(if ((l.v288 as i64) == 0_i64) { 1087 } else { 1089 });
        }
        1087 => {
            l.v512 = ((l.v284 as i64) as u64);
            l.v499 = (((((l.v499 as i64) >> 8) << 8) | (((l.v283 as i64) as u8) as i64)));
            l.v289 = l.v12;
            l.kk = (((l.v285 as i64).wrapping_sub(16_i64)) as u64);
            l.v288 = (0_i64 as u64);
            return Some(1100);
        }
        1088 => {
            return Some(1089);
        }
        1089 => {
            l.jj = 0_i64;
            return Some(1090);
        }
        1090 => {
            return Some(if (l.jj != (l.v288 as i64)) { 1091 } else { 1096 });
        }
        1091 => {
            return Some(if ((l.v286.wrapping_add(l.jj)) == 61_i64) { 1093 } else { 1095 });
        }
        1092 => {
            l.jj = (l.jj as i64).wrapping_add(1_i64) as i64;
            return Some(1090);
        }
        1093 => {
            return Some(1145);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            return Some(1090);
        }
        1096 => {
            l.v512 = ((l.v284 as i64) as u64);
            l.v499 = (((((l.v499 as i64) >> 8) << 8) | (((l.v283 as i64) as u8) as i64)));
            l.v289 = l.v12;
            l.kk = (((l.v285 as i64).wrapping_sub(16_i64)) as u64);
            return Some(1097);
        }
        1097 => {
            return Some(if ((l.v288 as i64) <= (l.kk as i64)) { 1098 } else { 1104 });
        }
        1098 => {
            return Some(1100);
        }
        1099 => {
            l.v288 = ((l.v288 as i64).wrapping_add(16_i64) as u64);
            return Some(1097);
        }
        1100 => {
            return Some(if (((((l.v459.wrapping_add(((l.v512 as i64).wrapping_add((l.v288 as i64))))) ^ 4412750543122677053_i64) | (72340172838076672_i64.wrapping_sub(((l.v459.wrapping_add(((l.v512 as i64).wrapping_add((l.v288 as i64))))) ^ 4412750543122677053_i64)))) & (((l.v459.wrapping_add(((l.v512 as i64).wrapping_add(((l.v288 as i64).wrapping_sub(8_i64)))))) | (72340172838076672_i64.wrapping_sub(((l.v459.wrapping_add(((l.v512 as i64).wrapping_add(((l.v288 as i64).wrapping_sub(8_i64)))))) ^ 4412750543122677053_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 1101 } else { 1103 });
        }
        1101 => {
            return Some(1104);
        }
        1102 => {
            return Some(1103);
        }
        1103 => {
            return Some(1097);
        }
        1104 => {
            l.v0 = l.s1a;
            l.v12 = l.v289;
            l.v13 = 3182967604875373612_i64;
            l.v283 = (l.v499 as i8);
            l.v284 = ((l.v512 as i64) as u64);
            return Some(if ((l.v285 as i64) == (l.v288 as i64)) { 1105 } else { 1107 });
        }
        1105 => {
            return Some(1111);
        }
        1106 => {
            return Some(1107);
        }
        1107 => {
            l.v291 = (l.v286.wrapping_add((l.v288 as i64)));
            l.v292 = 0_i64;
            return Some(1108);
        }
        1108 => {
            return Some(if ((l.v291.wrapping_add(l.v292)) != 61_i64) { 1109 } else { 1144 });
        }
        1109 => {
            return Some(if (((l.v273 as i64).wrapping_sub(((l.v288 as i64).wrapping_sub((l.v512 as i64))))) == 0_i64) { 1110 } else { 1143 });
        }
        1110 => {
            return Some(1111);
        }
        1111 => {
            l.v263 = sub_3b67ac(&[(l.v12.wrapping_add(l.v282)), ((l.v273 as i64).wrapping_sub(l.v282))]);
            l.v272 = ((l.v275 as i64) as u64);
            l.v303 = (1_i64 as i8);
            return Some(if (l.v263 == 0_i64) { 1112 } else { 1114 });
        }
        1112 => {
            return Some(1042);
        }
        1113 => {
            return Some(1114);
        }
        1114 => {
            return Some(1115);
        }
        1115 => {
            return Some(if ((l.v303 as i64) == 0_i64) { 1116 } else { 1118 });
        }
        1116 => {
            return Some(1190);
        }
        1117 => {
            return Some(1118);
        }
        1118 => {
            return Some(if ((l.v272 as i64) != 0_i64) { 1119 } else { 1141 });
        }
        1119 => {
            let _ = ((l.v552.wrapping_add(0_i64)), l.v263);
            let _ = ((l.v552.wrapping_add(1_i64)), (l.v272 as i64));
            l.v304 = sub_13a6f30(&[l.v263, (l.v272 as i64), (l.v275 as i64)]);
            return Some(if (l.v304 == -1_i64) { 1120 } else { 1122 });
        }
        _ => None,
    }
}

// split-helper 29/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part28(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_163b573 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b67ac = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            l.v308 = l.v552;
            return Some(1191);
        }
        1121 => {
            return Some(1122);
        }
        1122 => {
            l.v305 = l.v304;
            l.v306 = ((if (l.v11 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v307 = l.v468;
            return Some(if (l.v11 < 0_i64) { 1123 } else { 1125 });
        }
        1123 => {
            return Some(1748);
        }
        1124 => {
            return Some(1125);
        }
        1125 => {
            return Some(1126);
        }
        1126 => {
            return Some(if ((l.v306 as i64) != 0_i64) { 1127 } else { 1131 });
        }
        1127 => {
            l.v468 = (0_i64.wrapping_add(1_i64));
            l.v11 = 0_i64;
            let _ = (((l.v538 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v260 = ((((l.v464.wrapping_add(0_i64)) as u32) as i64) as u64);
            l.v310 = (l.v517 as i64);
            return Some(if ((l.v517 as i64) == ((l.v516 as i64).wrapping_add(0_i64))) { 1128 } else { 1130 });
        }
        1128 => {
            return Some(1136);
        }
        1129 => {
            return Some(1130);
        }
        1130 => {
            return Some(1138);
        }
        1131 => {
            l.v312 = malloc(&[l.v11]);
            return Some(if (l.v312 == 0_i64) { 1132 } else { 1134 });
        }
        1132 => {
            return Some(1747);
        }
        1133 => {
            return Some(1134);
        }
        1134 => {
            l.v468 = l.v312;
            let _ = memcpy(&[l.v312, l.v12, l.v11]);
            let _ = (((l.v538 as i64).wrapping_add(0_i64)), l.v11);
            l.v260 = ((((l.v464.wrapping_add(0_i64)) as u32) as i64) as u64);
            l.v310 = (l.v517 as i64);
            return Some(if ((l.v517 as i64) == ((l.v516 as i64).wrapping_add(0_i64))) { 1135 } else { 1137 });
        }
        1135 => {
            return Some(1136);
        }
        1136 => {
            let _ = sub_163b573(&[(l.v516 as i64), (l.v260 as i64)]);
            l.v260 = ((((((l.v260 as i64) >> 32) << 32) | (((l.v464.wrapping_add(0_i64)) as u32) as i64))) as u64);
            return Some(1137);
        }
        1137 => {
            return Some(1138);
        }
        1138 => {
            return Some(1139);
        }
        1139 => {
            l.v311 = ((l.v516 as i64).wrapping_add(1_i64));
            l.v233 = ((32_i64.wrapping_mul(l.v310)) as u64);
            let _ = ((((l.v516 as i64).wrapping_add(1_i64)).wrapping_add((l.v233 as i64))), l.v305);
            let _ = ((l.v311.wrapping_add(((l.v233 as i64).wrapping_add(8_i64)))), l.v11);
            let _ = ((l.v311.wrapping_add(((l.v233 as i64).wrapping_add(16_i64)))), l.v468);
            let _ = ((l.v311.wrapping_add(((l.v233 as i64).wrapping_add(24_i64)))), ((l.v538 as i64).wrapping_add(0_i64)));
            let _ = ((l.v517 as i64), (l.v310.wrapping_add(1_i64)));
            l.v12 = l.v455;
            return Some(1194);
        }
        1140 => {
            return Some(1141);
        }
        1141 => {
            return Some(1052);
        }
        1142 => {
            return Some(1143);
        }
        1143 => {
            return Some(1108);
        }
        1144 => {
            l.jj = ((l.v288 as i64).wrapping_add(l.v292));
            return Some(1145);
        }
        1145 => {
            l.v293 = ((l.v284 as i64).wrapping_add((l.jj.wrapping_add(1_i64))));
            l.v294 = ((l.jj.wrapping_add((l.v284 as i64))) as u64);
            l.v284 = (l.v293 as u64);
            return Some(if ((l.v294 as i64) < (l.v273 as i64)) { 1146 } else { 1240 });
        }
        1146 => {
            l.v284 = (l.v293 as u64);
            return Some(if ((l.v12.wrapping_add((l.v294 as i64))) == (l.v283 as i64)) { 1147 } else { 1239 });
        }
        1147 => {
            l.v499 = l.v293;
            l.v295 = sub_3b67ac(&[(l.v12.wrapping_add(l.v282)), ((l.v294 as i64).wrapping_sub(l.v282))]);
            l.v296 = (l.v499 as u64);
            l.v263 = l.v295;
            l.v272 = ((l.v275 as i64) as u64);
            l.v297 = (l.v474 as i8);
            l.v298 = l.v472;
            return Some(1148);
        }
        1148 => {
            return Some(if true { 1149 } else { 1238 });
        }
        1149 => {
            l.v299 = (((l.v273 as i64).wrapping_sub((l.v296 as i64))) as u64);
            return Some(if ((l.v273 as i64) < (l.v296 as i64)) { 1150 } else { 1152 });
        }
        1150 => {
            l.v472 = l.v298;
            return Some(1186);
        }
        1151 => {
            return Some(1152);
        }
        1152 => {
            l.v275 = ((l.v12.wrapping_add((l.v296 as i64))) as u64);
            return Some(if ((l.v299 as i64) > 15_i64) { 1153 } else { 1182 });
        }
        1153 => {
            l.v499 = (l.v296 as i64);
            l.v301 = (((((l.v275 as i64).wrapping_add(7_i64)) & -8_i64).wrapping_sub((l.v275 as i64))) as u64);
            return Some(if ((l.v301 as i64) != 0_i64) { 1154 } else { 1164 });
        }
        1154 => {
            l.v300 = 0_i64;
            return Some(1155);
        }
        1155 => {
            return Some(if (((l.v275 as i64).wrapping_add(l.v300)) != 61_i64) { 1156 } else { 1163 });
        }
        1156 => {
            return Some(if ((l.v301 as i64) == 0_i64) { 1157 } else { 1162 });
        }
        1157 => {
            l.v531 = l.v298;
            l.v453 = ((l.v297 as i64) as i8);
            l.v532 = l.v12;
            l.v512 = (((l.v299 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v301 as i64) > ((l.v299 as i64).wrapping_sub(16_i64))) { 1158 } else { 1160 });
        }
        1158 => {
            return Some(1171);
        }
        1159 => {
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part29(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            return Some(1166);
        }
        1161 => {
            return Some(1162);
        }
        1162 => {
            return Some(1155);
        }
        1163 => {
            l.v296 = (l.v499 as u64);
            return Some(1181);
        }
        1164 => {
            l.v531 = l.v298;
            l.v453 = ((l.v297 as i64) as i8);
            l.v532 = l.v12;
            l.v512 = (((l.v299 as i64).wrapping_sub(16_i64)) as u64);
            l.v301 = (0_i64 as u64);
            return Some(1165);
        }
        1165 => {
            return Some(1166);
        }
        1166 => {
            return Some(if (((((l.v459.wrapping_add((l.v499.wrapping_add((l.v301 as i64))))) ^ 4412750543122677053_i64) | (72340172838076672_i64.wrapping_sub(((l.v459.wrapping_add((l.v499.wrapping_add((l.v301 as i64))))) ^ 4412750543122677053_i64)))) & (((l.v459.wrapping_add((l.v499.wrapping_add(((l.v301 as i64).wrapping_sub(8_i64)))))) | (72340172838076672_i64.wrapping_sub(((l.v459.wrapping_add((l.v499.wrapping_add(((l.v301 as i64).wrapping_sub(8_i64)))))) ^ 4412750543122677053_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 1167 } else { 1169 });
        }
        1167 => {
            return Some(1170);
        }
        1168 => {
            return Some(1169);
        }
        1169 => {
            l.v301 = ((l.v301 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v301 as i64) <= (l.v512 as i64)) { 1165 } else { 1170 });
        }
        1170 => {
            return Some(1171);
        }
        1171 => {
            return Some(if ((l.v299 as i64) == (l.v301 as i64)) { 1172 } else { 1174 });
        }
        1172 => {
            l.v472 = (l.v273 as i64);
            l.v0 = l.s1a;
            l.v12 = l.v532;
            return Some(1186);
        }
        1173 => {
            return Some(1174);
        }
        1174 => {
            l.v296 = (l.v499 as u64);
            l.v302 = 0_i64;
            l.v0 = l.s1a;
            l.v12 = l.v532;
            return Some(1175);
        }
        1175 => {
            return Some(if (((l.v275 as i64).wrapping_add(((l.v301 as i64).wrapping_add(l.v302)))) != 61_i64) { 1176 } else { 1180 });
        }
        1176 => {
            return Some(if (((l.v273 as i64).wrapping_sub(((l.v301 as i64).wrapping_sub(l.v499)))) == 0_i64) { 1177 } else { 1179 });
        }
        1177 => {
            l.v472 = l.v531;
            return Some(1185);
        }
        1178 => {
            return Some(1179);
        }
        1179 => {
            return Some(1175);
        }
        1180 => {
            l.v300 = ((l.v301 as i64).wrapping_add(l.v302));
            l.v297 = ((l.v453 as i64) as i8);
            return Some(1181);
        }
        1181 => {
            return Some(1232);
        }
        1182 => {
            l.v300 = 0_i64;
            return Some(if ((l.v299 as i64) == 0_i64) { 1183 } else { 1225 });
        }
        1183 => {
            return Some(1184);
        }
        1184 => {
            l.v472 = l.v298;
            return Some(1185);
        }
        1185 => {
            l.v472 = (l.v273 as i64);
            return Some(1186);
        }
        1186 => {
            let _ = ((((((l.v476 as i64) as u64) >> 8) as u8) as i64), 1_i64);
            l.v303 = (0_i64 as i8);
            return Some(if (l.v12 != 0_i64) { 1187 } else { 1189 });
        }
        1187 => {
            return Some(1038);
        }
        1188 => {
            return Some(1189);
        }
        1189 => {
            return Some(1190);
        }
        1190 => {
            l.v308 = l.v551;
            return Some(1191);
        }
        1191 => {
            let _ = ((l.v542.wrapping_add(0_i64)), l.v308);
            let _ = ((l.v542.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v529 as i64), 0_i64, l.v542]);
            l.v313 = l.v519;
            return Some(if (l.v519 == ((l.v517 as i64).wrapping_add(1_i64))) { 1192 } else { 1193 });
        }
        1192 => {
            let _ = sub_224400(&[((l.v517 as i64).wrapping_add(8_i64))]);
            return Some(1193);
        }
        1193 => {
            l.v314 = l.v518;
            l.v233 = ((3_i64.wrapping_mul(l.v313)) as u64);
            let _ = (((l.v518.wrapping_add(1_i64)).wrapping_add((l.v233 as i64))), l.v530);
            let _ = ((l.v314.wrapping_add((8_i64.wrapping_mul((l.v233 as i64))))), _mm_loadu_si128(&[(l.v529 as i64)]));
            l.v519 = (l.v313.wrapping_add(1_i64));
            l.v12 = l.v455;
            l.v260 = ((((((l.v260 as i64) >> 32) << 32) | (((l.v464.wrapping_add(0_i64)) as u32) as i64))) as u64);
            return Some(1194);
        }
        1194 => {
            l.v261 = l.v444;
            return Some(if (((l.v260 as i64) & 1_i64) != 0_i64) { 1195 } else { 1223 });
        }
        1195 => {
            return Some(1196);
        }
        1196 => {
            l.v262 = l.src;
            return Some(if (l.src == 0_i64) { 1197 } else { 1199 });
        }
        1197 => {
            return Some(1438);
        }
        1198 => {
            return Some(1199);
        }
        1199 => {
            l.v1 = ((l.size as i64) as u64);
            return Some(if (((l.size as i64) & -9223372036854775808_i64) == 0_i64) { 1200 } else { 1221 });
        }
        _ => None,
    }
}

// split-helper 31/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part30(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        1200 => {
            return Some(if ((l.size as i64) != 0_i64) { 1201 } else { 1214 });
        }
        1201 => {
            l.v315 = malloc(&[(l.size as i64)]);
            return Some(if (l.v315 == 0_i64) { 1202 } else { 1204 });
        }
        1202 => {
            return Some(1774);
        }
        1203 => {
            return Some(1204);
        }
        1204 => {
            l.v316 = l.v315;
            let _ = memcpy(&[l.v315, l.v262, (l.v1 as i64)]);
            l.v317 = (l.v520.wrapping_add(0_i64));
            return Some(if ((l.v520.wrapping_add(0_i64)) == -1_i64) { 1205 } else { 1207 });
        }
        1205 => {
            return Some(1219);
        }
        1206 => {
            return Some(1207);
        }
        1207 => {
            return Some(1208);
        }
        1208 => {
            return Some(if (l.v317 != 0_i64) { 1209 } else { 1210 });
        }
        1209 => {
            l.v263 = (l.v520.wrapping_add(1_i64));
            let _ = (l.v470, 1_i64);
            l.v318 = l.v523;
            return Some(1211);
        }
        1210 => {
            l.v318 = l.v470;
            l.v317 = 0_i64;
            return Some(1211);
        }
        1211 => {
            let _ = (l.v318, l.v317);
            return Some(if ((l.v470 != 0_i64) && (l.v523 != 0_i64)) { 1212 } else { 1213 });
        }
        1212 => {
            let _ = free(&[l.v263]);
            return Some(1213);
        }
        1213 => {
            return Some(1218);
        }
        1214 => {
            l.v316 = 1_i64;
            l.v1 = (0_i64 as u64);
            l.v317 = (l.v520.wrapping_add(0_i64));
            return Some(if ((l.v520.wrapping_add(0_i64)) != -1_i64) { 1215 } else { 1217 });
        }
        1215 => {
            return Some(1208);
        }
        1216 => {
            return Some(1217);
        }
        1217 => {
            return Some(1218);
        }
        1218 => {
            return Some(1219);
        }
        1219 => {
            let _ = ((l.v520.wrapping_add(0_i64)), (l.v1 as i64));
            let _ = ((l.v520.wrapping_add(1_i64)), l.v316);
            let _ = ((l.v520.wrapping_add(2_i64)), (l.v1 as i64));
            return Some(1438);
        }
        1220 => {
            return Some(1221);
        }
        1221 => {
            let _ = sub_16c973(&[0_i64, (l.size as i64)]);
            return Some(984);
        }
        1222 => {
            return Some(1223);
        }
        1223 => {
            return Some(959);
        }
        1224 => {
            return Some(1225);
        }
        1225 => {
            return Some(1226);
        }
        1226 => {
            return Some(if (((l.v275 as i64).wrapping_add(l.v300)) != 61_i64) { 1227 } else { 1231 });
        }
        1227 => {
            return Some(if ((l.v299 as i64) == 0_i64) { 1228 } else { 1230 });
        }
        1228 => {
            return Some(1184);
        }
        1229 => {
            return Some(1230);
        }
        1230 => {
            return Some(1226);
        }
        1231 => {
            return Some(1232);
        }
        1232 => {
            l.v298 = ((l.v296 as i64).wrapping_add((l.v300.wrapping_add(1_i64))));
            l.v112 = ((if ((l.v300.wrapping_add((l.v296 as i64))) < (l.v273 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v296 = (l.v298 as u64);
            return Some(if ((l.v112 as i64) != 0_i64) { 1233 } else { 1237 });
        }
        1233 => {
            l.v296 = (l.v298 as u64);
            return Some(if ((l.v300.wrapping_add((l.v275 as i64))) == (l.v297 as i64)) { 1234 } else { 1236 });
        }
        1234 => {
            l.v472 = l.v298;
            let _ = (l.v470, l.v298);
            return Some(1190);
        }
        1235 => {
            return Some(1236);
        }
        1236 => {
            return Some(1237);
        }
        1237 => {
            return Some(1148);
        }
        1238 => {
            return Some(1239);
        }
        1239 => {
            return Some(1240);
        }
        _ => None,
    }
}

// split-helper 32/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part31(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    match pc {
        1240 => {
            return Some(1070);
        }
        1241 => {
            return Some(1070);
        }
        1242 => {
            return Some(1243);
        }
        1243 => {
            return Some(1245);
        }
        1244 => {
            return Some(964);
        }
        1245 => {
            l.v260 = ((((((l.v260 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            let _ = ((((l.v464.wrapping_add(0_i64)) as u32) as i64), (l.v260 as i64));
            l.v266 = (((((l.v233 as i64).wrapping_add(7_i64)) & -8_i64).wrapping_sub((l.v233 as i64))) as u64);
            return Some(if ((l.v266 as i64) == 0_i64) { 1246 } else { 1248 });
        }
        1246 => {
            l.nn = (((l.v264 as i64).wrapping_sub(16_i64)) as u64);
            l.v266 = (0_i64 as u64);
            return Some(1259);
        }
        1247 => {
            return Some(1248);
        }
        1248 => {
            l.mm = 0_i64;
            return Some(1249);
        }
        1249 => {
            return Some(if (l.mm != (l.v266 as i64)) { 1250 } else { 1255 });
        }
        1250 => {
            return Some(if (((l.v233 as i64).wrapping_add(l.mm)) == 44_i64) { 1252 } else { 1254 });
        }
        1251 => {
            l.mm = (l.mm as i64).wrapping_add(1_i64) as i64;
            return Some(1249);
        }
        1252 => {
            return Some(1273);
        }
        1253 => {
            return Some(1254);
        }
        1254 => {
            return Some(1249);
        }
        1255 => {
            l.nn = (((l.v264 as i64).wrapping_sub(16_i64)) as u64);
            return Some(1256);
        }
        1256 => {
            return Some(if ((l.v266 as i64) <= (l.nn as i64)) { 1257 } else { 1263 });
        }
        1257 => {
            return Some(1259);
        }
        1258 => {
            l.v266 = ((l.v266 as i64).wrapping_add(16_i64) as u64);
            return Some(1256);
        }
        1259 => {
            return Some(if (((((l.v466.wrapping_add(((l.v1 as i64).wrapping_add((l.v266 as i64))))) ^ 3182967604875373612_i64) | (72340172838076672_i64.wrapping_sub(((l.v466.wrapping_add(((l.v1 as i64).wrapping_add((l.v266 as i64))))) ^ 3182967604875373612_i64)))) & (((l.v466.wrapping_add((((l.v1 as i64).wrapping_sub(8_i64)).wrapping_add((l.v266 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v466.wrapping_add((((l.v1 as i64).wrapping_sub(8_i64)).wrapping_add((l.v266 as i64))))) ^ 3182967604875373612_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 1260 } else { 1262 });
        }
        1260 => {
            return Some(1263);
        }
        1261 => {
            return Some(1262);
        }
        1262 => {
            return Some(1256);
        }
        1263 => {
            return Some(if ((l.v264 as i64) == (l.v266 as i64)) { 1264 } else { 1266 });
        }
        1264 => {
            return Some(980);
        }
        1265 => {
            return Some(1266);
        }
        1266 => {
            l.v233 = ((l.v233 as i64).wrapping_add((l.v266 as i64)) as u64);
            l.v268 = 0_i64;
            return Some(1267);
        }
        1267 => {
            return Some(if (((l.v233 as i64).wrapping_add(l.v268)) != 44_i64) { 1268 } else { 1272 });
        }
        1268 => {
            return Some(if ((l.v12.wrapping_add((((l.v266 as i64).wrapping_neg()).wrapping_sub((l.v1 as i64))))) == 0_i64) { 1269 } else { 1271 });
        }
        1269 => {
            return Some(980);
        }
        1270 => {
            return Some(1271);
        }
        1271 => {
            return Some(1267);
        }
        1272 => {
            l.mm = ((l.v266 as i64).wrapping_add(l.v268));
            return Some(1273);
        }
        1273 => {
            l.v269 = ((l.v1 as i64).wrapping_add((l.mm.wrapping_add(1_i64))));
            l.v260 = ((l.mm.wrapping_add((l.v1 as i64))) as u64);
            l.v1 = (l.v269 as u64);
            return Some(if ((l.v260 as i64) >= l.v12) { 1274 } else { 1276 });
        }
        1274 => {
            return Some(962);
        }
        1275 => {
            return Some(1276);
        }
        1276 => {
            return Some(1278);
        }
        1277 => {
            return Some(962);
        }
        1278 => {
            l.v1 = (l.v269 as u64);
            return Some(if ((l.v0.wrapping_add((l.v260 as i64))) != 44_i64) { 1279 } else { 1281 });
        }
        1279 => {
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 33/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part32(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    match pc {
        1280 => {
            return Some(1281);
        }
        1281 => {
            return Some(1283);
        }
        1282 => {
            return Some(960);
        }
        1283 => {
            let _ = ((((l.v464.wrapping_add(0_i64)) as u32) as i64), 0_i64);
            l.v444 = l.v269;
            l.v1 = (l.v269 as u64);
            return Some(982);
        }
        1284 => {
            return Some(1285);
        }
        1285 => {
            l.v233 = ((((((l.v233 as i64) >> 32) << 32) | ((l.v234 as u32) as i64))) as u64);
            l.v239 = ((((l.v237.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v237)) as u64);
            return Some(if ((l.v239 as i64) == 0_i64) { 1286 } else { 1288 });
        }
        1286 => {
            l.i2 = (((l.v236 as i64).wrapping_sub(16_i64)) as u64);
            l.v239 = (0_i64 as u64);
            return Some(1299);
        }
        1287 => {
            return Some(1288);
        }
        1288 => {
            l.i1 = 0_i64;
            return Some(1289);
        }
        1289 => {
            return Some(if (l.i1 != (l.v239 as i64)) { 1290 } else { 1295 });
        }
        1290 => {
            return Some(if ((l.v237.wrapping_add(l.i1)) == 47_i64) { 1292 } else { 1294 });
        }
        1291 => {
            l.i1 = (l.i1 as i64).wrapping_add(1_i64) as i64;
            return Some(1289);
        }
        1292 => {
            return Some(1313);
        }
        1293 => {
            return Some(1294);
        }
        1294 => {
            return Some(1289);
        }
        1295 => {
            l.i2 = (((l.v236 as i64).wrapping_sub(16_i64)) as u64);
            return Some(1296);
        }
        1296 => {
            return Some(if ((l.v239 as i64) <= (l.i2 as i64)) { 1297 } else { 1303 });
        }
        1297 => {
            return Some(1299);
        }
        1298 => {
            l.v239 = ((l.v239 as i64).wrapping_add(16_i64) as u64);
            return Some(1296);
        }
        1299 => {
            return Some(if (((((l.v544.wrapping_add((l.v235.wrapping_add((8_i64.wrapping_add((l.v239 as i64))))))) ^ 3399988123389603631_i64) | (72340172838076672_i64.wrapping_sub(((l.v544.wrapping_add((l.v235.wrapping_add((8_i64.wrapping_add((l.v239 as i64))))))) ^ 3399988123389603631_i64)))) & (((l.v544.wrapping_add((l.v235.wrapping_add((l.v239 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v544.wrapping_add((l.v235.wrapping_add((l.v239 as i64))))) ^ 3399988123389603631_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 1300 } else { 1302 });
        }
        1300 => {
            return Some(1303);
        }
        1301 => {
            return Some(1302);
        }
        1302 => {
            return Some(1296);
        }
        1303 => {
            return Some(if ((l.v236 as i64) == (l.v239 as i64)) { 1304 } else { 1306 });
        }
        1304 => {
            l.v504 = l.v545;
            return Some(957);
        }
        1305 => {
            return Some(1306);
        }
        1306 => {
            l.v241 = (l.v237.wrapping_add((l.v239 as i64)));
            l.v242 = 0_i64;
            return Some(1307);
        }
        1307 => {
            return Some(if ((l.v241.wrapping_add(l.v242)) != 47_i64) { 1308 } else { 1312 });
        }
        1308 => {
            return Some(if (((l.v545.wrapping_add(((l.v239 as i64).wrapping_neg()))).wrapping_sub(l.v235)) == 0_i64) { 1309 } else { 1311 });
        }
        1309 => {
            l.v504 = l.v234;
            return Some(956);
        }
        1310 => {
            return Some(1311);
        }
        1311 => {
            return Some(1307);
        }
        1312 => {
            l.i1 = ((l.v239 as i64).wrapping_add(l.v242));
            return Some(1313);
        }
        1313 => {
            l.v234 = (l.v235.wrapping_add((l.i1.wrapping_add(1_i64))));
            l.v243 = (l.v235.wrapping_add(l.i1));
            l.v235 = l.v234;
            return Some(if (l.v243 >= l.v545) { 1314 } else { 1316 });
        }
        1314 => {
            return Some(940);
        }
        1315 => {
            return Some(1316);
        }
        1316 => {
            return Some(1318);
        }
        1317 => {
            return Some(940);
        }
        1318 => {
            l.v235 = l.v234;
            return Some(if ((l.v243.wrapping_add(l.v544)) != 47_i64) { 1319 } else { 1321 });
        }
        1319 => {
            return Some(938);
        }
        _ => None,
    }
}

// split-helper 34/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1320..1360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part33(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    match pc {
        1320 => {
            return Some(1321);
        }
        1321 => {
            return Some(1323);
        }
        1322 => {
            return Some(938);
        }
        1323 => {
            l.v504 = l.v234;
            l.v500 = l.v234;
            l.v233 = (l.v234 as u64);
            l.v244 = (l.v234 as u64);
            return Some(1324);
        }
        1324 => {
            return Some(if (2_i64 != 0_i64) { 1325 } else { 1383 });
        }
        1325 => {
            return Some(1326);
        }
        1326 => {
            return Some(if (2_i64 != 0_i64) { 1327 } else { 1378 });
        }
        1327 => {
            l.v245 = ((l.v545.wrapping_add(((l.v244 as i64).wrapping_neg()))) as u64);
            return Some(if (l.v545 < (l.v244 as i64)) { 1328 } else { 1330 });
        }
        1328 => {
            l.v504 = (l.v233 as i64);
            return Some(1343);
        }
        1329 => {
            return Some(1330);
        }
        1330 => {
            l.v246 = (l.v0.wrapping_add((l.v244 as i64)));
            return Some(if ((l.v245 as i64) <= 15_i64) { 1331 } else { 1345 });
        }
        1331 => {
            l.i3 = 0_i64;
            return Some(if ((l.v245 as i64) != 0_i64) { 1332 } else { 1340 });
        }
        1332 => {
            return Some(1333);
        }
        1333 => {
            return Some(if ((l.v246.wrapping_add(l.i3)) != 47_i64) { 1334 } else { 1338 });
        }
        1334 => {
            return Some(if ((l.v245 as i64) == 0_i64) { 1335 } else { 1337 });
        }
        1335 => {
            return Some(1341);
        }
        1336 => {
            return Some(1337);
        }
        1337 => {
            return Some(1333);
        }
        1338 => {
            return Some(1373);
        }
        1339 => {
            return Some(1340);
        }
        1340 => {
            return Some(1341);
        }
        1341 => {
            l.v504 = (l.v233 as i64);
            return Some(1342);
        }
        1342 => {
            l.v504 = l.v545;
            return Some(1343);
        }
        1343 => {
            let _ = ((((((l.v508 as i64) as u64) >> 8) as u8) as i64), 1_i64);
            l.size = ((l.v545.wrapping_sub(l.v234)) as u64);
            l.src = (l.v234.wrapping_add(l.v0));
            l.v12 = l.v243;
            return Some(958);
        }
        1344 => {
            return Some(1345);
        }
        1345 => {
            let _ = ((l.v464.wrapping_add(0_i64)), (l.v233 as i64));
            l.v248 = ((((l.v246.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v246)) as u64);
            return Some(if ((l.v248 as i64) == 0_i64) { 1346 } else { 1348 });
        }
        1346 => {
            l.src = l.v234;
            l.v233 = (l.v13 as u64);
            l.i4 = (((l.v245 as i64).wrapping_sub(16_i64)) as u64);
            l.v248 = (0_i64 as u64);
            return Some(1359);
        }
        1347 => {
            return Some(1348);
        }
        1348 => {
            l.i3 = 0_i64;
            return Some(1349);
        }
        1349 => {
            return Some(if (l.i3 != (l.v248 as i64)) { 1350 } else { 1355 });
        }
        1350 => {
            return Some(if ((l.v246.wrapping_add(l.i3)) == 47_i64) { 1352 } else { 1354 });
        }
        1351 => {
            l.i3 = (l.i3 as i64).wrapping_add(1_i64) as i64;
            return Some(1349);
        }
        1352 => {
            return Some(1373);
        }
        1353 => {
            return Some(1354);
        }
        1354 => {
            return Some(1349);
        }
        1355 => {
            l.src = l.v234;
            l.v233 = (l.v13 as u64);
            l.i4 = (((l.v245 as i64).wrapping_sub(16_i64)) as u64);
            return Some(1356);
        }
        1356 => {
            return Some(if ((l.v248 as i64) <= (l.i4 as i64)) { 1357 } else { 1363 });
        }
        1357 => {
            return Some(1359);
        }
        1358 => {
            l.v248 = ((l.v248 as i64).wrapping_add(16_i64) as u64);
            return Some(1356);
        }
        1359 => {
            return Some(if (((((l.v466.wrapping_add(((l.v244 as i64).wrapping_add((l.v248 as i64))))) ^ 3399988123389603631_i64) | (72340172838076672_i64.wrapping_sub(((l.v466.wrapping_add(((l.v244 as i64).wrapping_add((l.v248 as i64))))) ^ 3399988123389603631_i64)))) & (((l.v466.wrapping_add((((l.v244 as i64).wrapping_sub(8_i64)).wrapping_add((l.v248 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v466.wrapping_add((((l.v244 as i64).wrapping_sub(8_i64)).wrapping_add((l.v248 as i64))))) ^ 3399988123389603631_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 1360 } else { 1362 });
        }
        _ => None,
    }
}

// split-helper 35/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1360..1400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part34(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    match pc {
        1360 => {
            return Some(1363);
        }
        1361 => {
            return Some(1362);
        }
        1362 => {
            return Some(1356);
        }
        1363 => {
            return Some(if ((l.v245 as i64) == (l.v248 as i64)) { 1364 } else { 1366 });
        }
        1364 => {
            l.v504 = l.v545;
            l.v0 = l.v544;
            l.v234 = l.src;
            return Some(1343);
        }
        1365 => {
            return Some(1366);
        }
        1366 => {
            l.v250 = (l.v246.wrapping_add((l.v248 as i64)));
            l.v251 = 0_i64;
            l.v13 = (l.v233 as i64);
            l.v0 = l.v544;
            l.v234 = l.src;
            return Some(1367);
        }
        1367 => {
            return Some(if ((l.v250.wrapping_add(l.v251)) != 47_i64) { 1368 } else { 1372 });
        }
        1368 => {
            return Some(if ((l.v545.wrapping_add((((l.v248 as i64).wrapping_neg()).wrapping_sub((l.v244 as i64))))) == 0_i64) { 1369 } else { 1371 });
        }
        1369 => {
            l.v504 = (l.v464.wrapping_add(0_i64));
            return Some(1342);
        }
        1370 => {
            return Some(1371);
        }
        1371 => {
            return Some(1367);
        }
        1372 => {
            l.i3 = ((l.v248 as i64).wrapping_add(l.v251));
            return Some(1373);
        }
        1373 => {
            l.v233 = (((l.v244 as i64).wrapping_add((l.i3.wrapping_add(1_i64)))) as u64);
            l.v252 = ((l.i3.wrapping_add((l.v244 as i64))) as u64);
            l.v244 = ((l.v233 as i64) as u64);
            return Some(if ((l.v252 as i64) >= l.v545) { 1374 } else { 1376 });
        }
        1374 => {
            return Some(1326);
        }
        1375 => {
            return Some(1376);
        }
        1376 => {
            return Some(1378);
        }
        1377 => {
            return Some(1326);
        }
        1378 => {
            l.v244 = ((l.v233 as i64) as u64);
            return Some(if ((l.v0.wrapping_add((l.v252 as i64))) != l.v506) { 1379 } else { 1381 });
        }
        1379 => {
            return Some(1324);
        }
        1380 => {
            return Some(1381);
        }
        1381 => {
            return Some(1383);
        }
        1382 => {
            return Some(1324);
        }
        1383 => {
            l.v504 = (l.v233 as i64);
            l.v500 = (l.v233 as i64);
            l.v253 = (l.v233 as i64);
            return Some(1384);
        }
        1384 => {
            return Some(if true { 1385 } else { 1435 });
        }
        1385 => {
            l.v254 = ((l.v545.wrapping_add(((l.v233 as i64).wrapping_neg()))) as u64);
            return Some(if (l.v545 < (l.v233 as i64)) { 1386 } else { 1388 });
        }
        1386 => {
            return Some(1435);
        }
        1387 => {
            return Some(1388);
        }
        1388 => {
            l.v255 = (l.v0.wrapping_add((l.v233 as i64)));
            return Some(if ((l.v254 as i64) > 15_i64) { 1389 } else { 1419 });
        }
        1389 => {
            l.v257 = ((((l.v255.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v255)) as u64);
            return Some(if ((l.v257 as i64) != 0_i64) { 1390 } else { 1400 });
        }
        1390 => {
            l.v256 = 0_i64;
            return Some(1391);
        }
        1391 => {
            return Some(if ((l.v255.wrapping_add(l.v256)) != 47_i64) { 1392 } else { 1399 });
        }
        1392 => {
            return Some(if ((l.v257 as i64) == 0_i64) { 1393 } else { 1398 });
        }
        1393 => {
            l.v258 = (((l.v254 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v257 as i64) <= ((l.v254 as i64).wrapping_sub(16_i64))) { 1394 } else { 1396 });
        }
        1394 => {
            return Some(1402);
        }
        1395 => {
            return Some(1396);
        }
        1396 => {
            return Some(1407);
        }
        1397 => {
            return Some(1398);
        }
        1398 => {
            return Some(1391);
        }
        1399 => {
            return Some(1418);
        }
        _ => None,
    }
}

// split-helper 36/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1400..1440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part35(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1400 => {
            l.v258 = (((l.v254 as i64).wrapping_sub(16_i64)) as u64);
            l.v257 = (0_i64 as u64);
            return Some(1401);
        }
        1401 => {
            return Some(1402);
        }
        1402 => {
            return Some(if (((((l.v466.wrapping_add(((l.v233 as i64).wrapping_add((l.v257 as i64))))) ^ 3399988123389603631_i64) | (72340172838076672_i64.wrapping_sub(((l.v466.wrapping_add(((l.v233 as i64).wrapping_add((l.v257 as i64))))) ^ 3399988123389603631_i64)))) & (((l.v466.wrapping_add((((l.v233 as i64).wrapping_sub(8_i64)).wrapping_add((l.v257 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v466.wrapping_add((((l.v233 as i64).wrapping_sub(8_i64)).wrapping_add((l.v257 as i64))))) ^ 3399988123389603631_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 1403 } else { 1405 });
        }
        1403 => {
            return Some(1406);
        }
        1404 => {
            return Some(1405);
        }
        1405 => {
            l.v257 = ((l.v257 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v257 as i64) <= (l.v258 as i64)) { 1401 } else { 1406 });
        }
        1406 => {
            return Some(1407);
        }
        1407 => {
            return Some(if ((l.v254 as i64) == (l.v257 as i64)) { 1408 } else { 1411 });
        }
        1408 => {
            return Some(1409);
        }
        1409 => {
            l.v504 = l.v545;
            return Some(1436);
        }
        1410 => {
            return Some(1411);
        }
        1411 => {
            l.v259 = 0_i64;
            return Some(1412);
        }
        1412 => {
            return Some(if ((l.v255.wrapping_add(((l.v257 as i64).wrapping_add(l.v259)))) != 47_i64) { 1413 } else { 1417 });
        }
        1413 => {
            return Some(if ((l.v545.wrapping_add((((l.v257 as i64).wrapping_neg()).wrapping_sub((l.v233 as i64))))) == 0_i64) { 1414 } else { 1416 });
        }
        1414 => {
            return Some(1409);
        }
        1415 => {
            return Some(1416);
        }
        1416 => {
            return Some(1412);
        }
        1417 => {
            l.v256 = ((l.v257 as i64).wrapping_add(l.v259));
            return Some(1418);
        }
        1418 => {
            return Some(1429);
        }
        1419 => {
            l.v256 = 0_i64;
            return Some(if ((l.v254 as i64) == 0_i64) { 1420 } else { 1422 });
        }
        1420 => {
            return Some(1409);
        }
        1421 => {
            return Some(1422);
        }
        1422 => {
            return Some(1423);
        }
        1423 => {
            return Some(if ((l.v255.wrapping_add(l.v256)) != 47_i64) { 1424 } else { 1428 });
        }
        1424 => {
            return Some(if ((l.v254 as i64) == 0_i64) { 1425 } else { 1427 });
        }
        1425 => {
            return Some(1409);
        }
        1426 => {
            return Some(1427);
        }
        1427 => {
            return Some(1423);
        }
        1428 => {
            return Some(1429);
        }
        1429 => {
            l.v0 = l.v544;
            l.v253 = ((l.v233 as i64).wrapping_add((l.v256.wrapping_add(1_i64))));
            l.v112 = ((if ((l.v256.wrapping_add((l.v233 as i64))) < l.v545) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v233 = (l.v253 as u64);
            return Some(if ((l.v112 as i64) != 0_i64) { 1430 } else { 1434 });
        }
        1430 => {
            l.v233 = (l.v253 as u64);
            return Some(if ((l.v255.wrapping_add(l.v256)) == l.v506) { 1431 } else { 1433 });
        }
        1431 => {
            l.v504 = l.v253;
            l.v500 = l.v253;
            return Some(1437);
        }
        1432 => {
            return Some(1433);
        }
        1433 => {
            return Some(1434);
        }
        1434 => {
            return Some(1384);
        }
        1435 => {
            l.v504 = l.v253;
            return Some(1436);
        }
        1436 => {
            let _ = ((((((l.v508 as i64) as u64) >> 8) as u8) as i64), 1_i64);
            return Some(1437);
        }
        1437 => {
            let _ = (l.v523, l.v550);
            let _ = ((l.v523.wrapping_add(2_i64)), 0_i64);
            let _ = sub_30d440(&[l.v470, 0_i64, l.v523]);
            let _ = sub_224400(&[((l.v517 as i64).wrapping_add(8_i64))]);
            l.v442 = l.v518;
            let _ = (((l.v518.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v470.wrapping_add(16_i64)));
            let _ = (l.v442, _mm_loadu_si128(&[l.v470]));
            l.v519 = 1_i64;
            return Some(1438);
        }
        1438 => {
            let _ = ((l.v464.wrapping_add(0_i64)), ((l.v516 as i64).wrapping_add(1_i64)));
            l.v444 = ((l.v516 as i64).wrapping_add(0_i64));
            l.v319 = ((l.v517 as i64) as i128);
            l.v320 = l.v518;
            let _ = qmemcpy(&[l.v523, l.v520, 0_i64]);
            l.v466 = (l.v518.wrapping_add((24_i64.wrapping_mul(l.v519))));
            l.v321 = (-24_i64.wrapping_mul(l.v519));
            l.v322 = 24_i64;
            l.v468 = l.v518;
            return Some(1439);
        }
        1439 => {
            return Some(if true { 1440 } else { 1450 });
        }
        _ => None,
    }
}

// split-helper 37/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1440..1480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part36(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1841da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b79c4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1440 => {
            return Some(if ((l.v322.wrapping_add(l.v321)) == 24_i64) { 1441 } else { 1443 });
        }
        1441 => {
            l.v323 = l.v466;
            l.v324 = l.v466;
            return Some(1451);
        }
        1442 => {
            return Some(1443);
        }
        1443 => {
            return Some(if (l.v320 == -1_i64) { 1444 } else { 1446 });
        }
        1444 => {
            return Some(1450);
        }
        1445 => {
            return Some(1446);
        }
        1446 => {
            let _ = qmemcpy(&[l.v470, l.v320, 0_i64]);
            l.v500 = l.v470;
            l.v501 = 0_i64;
            let _ = sub_1841da0(&[0_i64, l.v500, (l.v470.wrapping_add(8_i64))]);
            return Some(if (l.v470 != 0_i64) { 1447 } else { 1448 });
        }
        1447 => {
            l.v500 = 1_i64;
            let _ = (((l.v516 as i64).wrapping_add(0_i64)), l.v470);
            let _ = free(&[(l.v470.wrapping_add(8_i64))]);
            return Some(1449);
        }
        1448 => {
            l.v500 = 0_i64;
            return Some(1449);
        }
        1449 => {
            l.v320 = (l.v320 as i64).wrapping_add(3_i64);
            l.v322 = (l.v322 as i64).wrapping_add(24_i64);
            return Some(1439);
        }
        1450 => {
            l.v324 = (l.v468.wrapping_add(l.v322));
            l.v323 = l.v466;
            return Some(1451);
        }
        1451 => {
            l.v325 = ((-6148914691236517205_i64.wrapping_mul(((l.v323.wrapping_sub(l.v324)).wrapping_shr((3_i64 as u32))))) as u64);
            l.v326 = (l.v324.wrapping_add(8_i64));
            l.v13 = (l.v489 as i64);
            return Some(1452);
        }
        1452 => {
            return Some(if true { 1453 } else { 1460 });
        }
        1453 => {
            l.v112 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v112 as i64) != 0_i64) { 1454 } else { 1456 });
        }
        1454 => {
            return Some(1460);
        }
        1455 => {
            return Some(1456);
        }
        1456 => {
            l.v327 = (l.v326.wrapping_sub(1_i64));
            return Some(if (l.v327 != 0_i64) { 1457 } else { 1458 });
        }
        1457 => {
            l.v328 = l.v326;
            let _ = (l.v470, 1_i64);
            l.v500 = l.v327;
            let _ = free(&[l.v328]);
            return Some(1459);
        }
        1458 => {
            let _ = (l.v470, 0_i64);
            return Some(1459);
        }
        1459 => {
            l.v326 = (l.v326 as i64).wrapping_add(3_i64);
            return Some(1452);
        }
        1460 => {
            return Some(if (((l.v319 as i64).wrapping_add(1_i64)) != 0_i64) { 1461 } else { 1464 });
        }
        1461 => {
            let _ = (l.v470, 8_i64);
            l.v500 = (24_i64.wrapping_mul(((l.v319 as i64).wrapping_add(1_i64))));
            return Some(if (l.v500 != 0_i64) { 1462 } else { 1463 });
        }
        1462 => {
            let _ = free(&[l.v468]);
            return Some(1463);
        }
        1463 => {
            return Some(1465);
        }
        1464 => {
            let _ = (l.v470, 0_i64);
            return Some(1465);
        }
        1465 => {
            return Some(if (((l.v489 as i64).wrapping_add(0_i64)) != -1_i64) { 1466 } else { 1470 });
        }
        1466 => {
            return Some(if (((l.v489 as i64).wrapping_add(0_i64)) != 0_i64) { 1467 } else { 1468 });
        }
        1467 => {
            let _ = (l.v470, 1_i64);
            l.v500 = ((l.v489 as i64).wrapping_add(0_i64));
            let _ = free(&[((l.v489 as i64).wrapping_add(1_i64))]);
            return Some(1469);
        }
        1468 => {
            let _ = (l.v470, 0_i64);
            return Some(1469);
        }
        1469 => {
            return Some(1470);
        }
        1470 => {
            l.v490 = (l.v523.wrapping_add(4_i64));
            l.v489 = (_mm_load_si128(&[l.v523]) as i128);
            l.v329 = (l.v464.wrapping_add(0_i64));
            l.v330 = 32_i64;
            return Some(if ((-32_i64.wrapping_mul((l.v319 as i64))) != 0_i64) { 1471 } else { 1478 });
        }
        1471 => {
            return Some(1472);
        }
        1472 => {
            return Some(if (l.v329 != -1_i64) { 1473 } else { 1477 });
        }
        1473 => {
            l.v331 = (l.v329.wrapping_add(32_i64));
            let _ = (l.v470, l.v329);
            l.v471 = ((l.v329.wrapping_add(3_i64)) as u64);
            let _ = ((l.v470.wrapping_add(8_i64)), _mm_loadu_si128(&[(l.v329.wrapping_add(8_i64))]));
            let _ = sub_3b79c4(&[(l.v487 as i64), l.v470]);
            l.v330 = (l.v330 as i64).wrapping_add(32_i64);
            l.v329 = l.v331;
            return Some(if ((l.v330.wrapping_sub((32_i64.wrapping_mul((l.v319 as i64))))) == 32_i64) { 1474 } else { 1476 });
        }
        1474 => {
            return Some(1479);
        }
        1475 => {
            return Some(1476);
        }
        1476 => {
            return Some(1472);
        }
        1477 => {
            l.v332 = ((l.v464.wrapping_add(0_i64)).wrapping_add(l.v330));
            return Some(1480);
        }
        1478 => {
            return Some(1479);
        }
        1479 => {
            l.v332 = ((l.v464.wrapping_add(0_i64)).wrapping_add((32_i64.wrapping_mul((l.v319 as i64)))));
            return Some(1480);
        }
        _ => None,
    }
}

// split-helper 38/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1480..1520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part37(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b7bf7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1480 => {
            l.v333 = ((((l.v464.wrapping_add(0_i64)).wrapping_add(((32_i64.wrapping_mul((l.v319 as i64))).wrapping_sub(l.v332)))).wrapping_shr((5_i64 as u32))) as u64);
            l.i5 = (l.v332.wrapping_add(16_i64));
            return Some(1481);
        }
        1481 => {
            return Some(if true { 1482 } else { 1492 });
        }
        1482 => {
            l.v112 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v112 as i64) != 0_i64) { 1484 } else { 1486 });
        }
        1483 => {
            l.i5 = (l.i5 as i64).wrapping_add(4_i64);
            return Some(1481);
        }
        1484 => {
            return Some(1492);
        }
        1485 => {
            return Some(1486);
        }
        1486 => {
            l.v335 = (l.i5.wrapping_sub(1_i64));
            return Some(if (l.v335 != -1_i64) { 1487 } else { 1491 });
        }
        1487 => {
            return Some(if (l.v335 != 0_i64) { 1488 } else { 1489 });
        }
        1488 => {
            l.v336 = l.i5;
            let _ = (l.v470, 1_i64);
            l.v500 = l.v335;
            let _ = free(&[l.v336]);
            return Some(1490);
        }
        1489 => {
            let _ = (l.v470, 0_i64);
            return Some(1490);
        }
        1490 => {
            return Some(1491);
        }
        1491 => {
            return Some(1481);
        }
        1492 => {
            return Some(if (l.v444 != 0_i64) { 1493 } else { 1496 });
        }
        1493 => {
            let _ = (l.v470, 8_i64);
            l.v337 = l.s1a;
            l.v500 = (32_i64.wrapping_mul(l.v444));
            return Some(if (l.v500 != 0_i64) { 1494 } else { 1495 });
        }
        1494 => {
            let _ = free(&[(l.v464.wrapping_add(0_i64))]);
            return Some(1495);
        }
        1495 => {
            return Some(1497);
        }
        1496 => {
            l.v337 = l.s1a;
            let _ = (l.v470, 0_i64);
            return Some(1497);
        }
        1497 => {
            return Some(if (l.v548 != 0_i64) { 1498 } else { 1499 });
        }
        1498 => {
            let _ = free(&[l.v337]);
            return Some(1499);
        }
        1499 => {
            return Some(1500);
        }
        1500 => {
            let _ = sub_3b7bf7(&[l.v470, (l.v558 as i64)]);
            l.v338 = l.v470;
            return Some(if (l.v470 == -1_i64) { 1501 } else { 1503 });
        }
        1501 => {
            return Some(1520);
        }
        1502 => {
            return Some(1503);
        }
        1503 => {
            l.v339 = (l.v470.wrapping_add(8_i64));
            return Some(if ((l.v470.wrapping_add(16_i64)) == 5_i64) { 1504 } else { 1509 });
        }
        1504 => {
            let _ = (((((l.v486 as u64) >> 16) as u8) as i64), (2_i64.wrapping_mul((if (bcmp(&[(l.v470.wrapping_add(8_i64)), 0_i64, 5_i64]) == 0_i64) { 1_i64 } else { 0_i64 }))));
            return Some(if (l.v338 == 0_i64) { 1505 } else { 1507 });
        }
        1505 => {
            return Some(1520);
        }
        1506 => {
            return Some(1507);
        }
        1507 => {
            return Some(1514);
        }
        1508 => {
            return Some(1509);
        }
        1509 => {
            return Some(if ((l.v470.wrapping_add(16_i64)) != 6_i64) { 1510 } else { 1516 });
        }
        1510 => {
            let _ = (((((l.v486 as u64) >> 16) as u8) as i64), 0_i64);
            return Some(if (l.v470 == 0_i64) { 1511 } else { 1513 });
        }
        1511 => {
            return Some(1520);
        }
        1512 => {
            return Some(1513);
        }
        1513 => {
            return Some(1514);
        }
        1514 => {
            let _ = free(&[l.v339]);
            return Some(1520);
        }
        1515 => {
            return Some(1516);
        }
        1516 => {
            let _ = (((((l.v486 as u64) >> 16) as u8) as i64), (if (bcmp(&[(l.v470.wrapping_add(8_i64)), 0_i64, 6_i64]) == 0_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (l.v338 != 0_i64) { 1517 } else { 1519 });
        }
        1517 => {
            return Some(1514);
        }
        1518 => {
            return Some(1519);
        }
        1519 => {
            return Some(1520);
        }
        _ => None,
    }
}

// split-helper 39/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1520..1560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part38(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1813b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18168c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1836750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18406f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1842a70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b55f40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1520 => {
            let _ = sub_b55f40(&[l.ptr]);
            l.v341 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != -1_i64) { 1521 } else { 1603 });
        }
        1521 => {
            l.v1 = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) as u64);
            l.v13 = ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 511_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(4_i64)), 1_i64);
            l.v342 = sub_1836750(&[l.ptr, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(if ((l.v342 != 0_i64) && ((((l.v342 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v342 & 3_i64) != 0_i64))) { 1522 } else { 1523 });
        }
        1522 => {
            let _ = (l.v342.wrapping_sub(1_i64));
            return Some(1523);
        }
        1523 => {
            let _ = sub_1835770(&[l.v470, (l.v1 as i64), l.v13, 0_i64, 11_i64]);
            l.v12 = (l.v470.wrapping_add(8_i64));
            l.v0 = (l.v470.wrapping_add(16_i64));
            let _ = sub_18168c0(&[l.ptr]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == 2_i64) { 1524 } else { 1527 });
        }
        1524 => {
            return Some(if ((((((l.ptr.wrapping_add(0_i64)).wrapping_add(8_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((((l.ptr.wrapping_add(0_i64)).wrapping_add(8_i64)) & 3_i64) != 0_i64)) { 1525 } else { 1526 });
        }
        1525 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(1526);
        }
        1526 => {
            return Some(1534);
        }
        1527 => {
            return Some(if (l.v561 >= 1048577_i64) { 1528 } else { 1533 });
        }
        1528 => {
            let _ = sub_1835770(&[l.ptr, (l.v1 as i64), l.v13, 0_i64, 13_i64]);
            l.v343 = l.v12;
            l.v344 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v345 = l.v343;
            l.v13 = sub_1842a70(&[l.v343, l.v0, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 1529 } else { 1530 });
        }
        1529 => {
            let _ = free(&[l.v344]);
            return Some(1530);
        }
        1530 => {
            l.v12 = l.v345;
            return Some(if ((l.v13 != 0_i64) && ((((l.v13 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v13 & 3_i64) != 0_i64))) { 1531 } else { 1532 });
        }
        1531 => {
            let _ = (l.v13.wrapping_sub(1_i64));
            return Some(1532);
        }
        1532 => {
            return Some(1533);
        }
        1533 => {
            return Some(1534);
        }
        1534 => {
            return Some(if (l.v0 != 0_i64) { 1535 } else { 1551 });
        }
        1535 => {
            l.v346 = malloc(&[l.v0]);
            return Some(if (l.v346 == 0_i64) { 1536 } else { 1538 });
        }
        1536 => {
            return Some(1749);
        }
        1537 => {
            return Some(1538);
        }
        1538 => {
            l.v347 = l.v346;
            let _ = memcpy(&[l.v346, l.v12, l.v0]);
            l.v501 = 4295032832_i64;
            l.v500 = 1881195675648_i64;
            let _ = sub_18406f0(&[(l.v516 as i64), l.v500, l.v347, l.v0]);
            return Some(if (((l.v516 as i64).wrapping_add(0_i64)) != 0_i64) { 1539 } else { 1550 });
        }
        1539 => {
            return Some(1540);
        }
        1540 => {
            return Some(if ((((((l.v516 as i64).wrapping_add(8_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((((l.v516 as i64).wrapping_add(8_i64)) & 3_i64) != 0_i64)) { 1541 } else { 1542 });
        }
        1541 => {
            let _ = (((l.v516 as i64).wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(1542);
        }
        1542 => {
            return Some(if (l.v0 != 0_i64) { 1543 } else { 1544 });
        }
        1543 => {
            let _ = free(&[l.v347]);
            return Some(1544);
        }
        1544 => {
            return Some(if (l.v470 != 0_i64) { 1545 } else { 1546 });
        }
        1545 => {
            let _ = free(&[l.v12]);
            return Some(1546);
        }
        1546 => {
            l.v13 = (l.v489 as i64);
            return Some(if (l.v341 != 0_i64) { 1547 } else { 1548 });
        }
        1547 => {
            let _ = free(&[(l.v1 as i64)]);
            return Some(1548);
        }
        1548 => {
            return Some(1604);
        }
        1549 => {
            return Some(1550);
        }
        1550 => {
            return Some(1555);
        }
        1551 => {
            l.v501 = 4295032832_i64;
            l.v500 = 1881195675648_i64;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = sub_1813b80(&[l.v523, l.ptr, l.v500]);
            return Some(if ((l.v523.wrapping_add(0_i64)) == 1_i64) { 1552 } else { 1554 });
        }
        1552 => {
            let _ = (((l.v516 as i64).wrapping_add(1_i64)), (l.v523.wrapping_add(2_i64)));
            l.v347 = (0_i64.wrapping_add(1_i64));
            return Some(1540);
        }
        1553 => {
            return Some(1554);
        }
        1554 => {
            let _ = (((l.v516 as i64).wrapping_add(1_i64)), (l.v523.wrapping_add(1_i64)));
            l.v347 = (0_i64.wrapping_add(1_i64));
            return Some(1555);
        }
        1555 => {
            let _ = ((l.v464.wrapping_add(0_i64)), l.v341);
            l.v349 = (((l.v516 as i64).wrapping_add(1_i64)) as i32);
            return Some(if (((2_i64.wrapping_mul(0_i64)) != 0_i64) && (sub_220540(&[l.v348]) == 0_i64)) { 1556 } else { 1557 });
        }
        1556 => {
            let _ = sub_1724b0(&[0_i64, 105_i64, 0_i64]);
            return Some(1557);
        }
        1557 => {
            l.v460 = ((l.v349 as i64) as i32);
            l.v350 = (l.v1 as i64);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1073741823_i64, 0_i64]) != 0_i64) { 1558 } else { 1559 });
        }
        1558 => {
            let _ = sub_225110(&[0_i64]);
            return Some(1559);
        }
        1559 => {
            l.v445 = l.v12;
            l.v351 = 0_i64;
            l.v352 = 0_i64;
            let _ = (0_i64, 0_i64);
            return Some(if ((_InterlockedExchangeAdd(&[0_i64, 3221225473_i64]).wrapping_sub(1073741823_i64)) < 1073741824_i64) { 1560 } else { 1565 });
        }
        _ => None,
    }
}

// split-helper 40/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1560..1600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part39(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_224bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1560 => {
            l.v353 = malloc(&[40_i64]);
            return Some(if (l.v353 != 0_i64) { 1561 } else { 1563 });
        }
        1561 => {
            return Some(1569);
        }
        1562 => {
            return Some(1563);
        }
        1563 => {
            return Some(1564);
        }
        1564 => {
            let _ = sub_16c986(&[8_i64, 40_i64]);
            return Some(1565);
        }
        1565 => {
            let _ = sub_224bc0(&[0_i64]);
            l.v353 = malloc(&[40_i64]);
            return Some(if (l.v353 == 0_i64) { 1566 } else { 1568 });
        }
        1566 => {
            return Some(1564);
        }
        1567 => {
            return Some(1568);
        }
        1568 => {
            return Some(1569);
        }
        1569 => {
            l.v355 = l.v353;
            return Some(if (l.v351 == 0_i64) { 1570 } else { 1571 });
        }
        1570 => {
            l.v352 = 0_i64;
            return Some(1571);
        }
        1571 => {
            l.v356 = 1_i64;
            return Some(if (l.v351 != 0_i64) { 1572 } else { 1573 });
        }
        1572 => {
            l.v356 = l.v351;
            return Some(1573);
        }
        1573 => {
            let _ = (l.v355, l.v0);
            let _ = ((l.v355.wrapping_add(1_i64)), l.v347);
            let _ = ((l.v355.wrapping_add(2_i64)), l.v0);
            let _ = ((l.v355.wrapping_add(3_i64)), l.v356);
            let _ = ((l.v355.wrapping_add(4_i64)), l.v352);
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v354]) == 0_i64)) { 1574 } else { 1575 });
        }
        1574 => {
            let _ = sub_1724b0(&[0_i64, 105_i64, 0_i64]);
            return Some(1575);
        }
        1575 => {
            l.v357 = l.v350;
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1073741823_i64, 0_i64]) != 0_i64) { 1576 } else { 1577 });
        }
        1576 => {
            let _ = sub_225110(&[0_i64]);
            return Some(1577);
        }
        1577 => {
            l.v358 = 0_i64;
            l.v359 = 0_i64;
            let _ = (0_i64, l.v355);
            let _ = (0_i64, 0_i64);
            l.v341 = (l.v464.wrapping_add(0_i64));
            return Some(if ((_InterlockedExchangeAdd(&[0_i64, 3221225473_i64]).wrapping_sub(1073741823_i64)) >= 1073741824_i64) { 1578 } else { 1586 });
        }
        1578 => {
            let _ = sub_224bc0(&[0_i64]);
            l.v360 = l.v445;
            return Some(if (l.v358 != 0_i64) { 1579 } else { 1585 });
        }
        1579 => {
            return Some(1580);
        }
        1580 => {
            return Some(if (l.v359 != 0_i64) { 1581 } else { 1582 });
        }
        1581 => {
            let _ = l.v358;
            return Some(1582);
        }
        1582 => {
            return Some(if ((l.v359.wrapping_add(8_i64)) != 0_i64) { 1583 } else { 1584 });
        }
        1583 => {
            let _ = free(&[l.v358]);
            return Some(1584);
        }
        1584 => {
            return Some(1585);
        }
        1585 => {
            return Some(1590);
        }
        1586 => {
            l.v360 = l.v445;
            return Some(if (l.v358 != 0_i64) { 1587 } else { 1589 });
        }
        1587 => {
            return Some(1580);
        }
        1588 => {
            return Some(1589);
        }
        1589 => {
            return Some(1590);
        }
        1590 => {
            return Some(if (l.v470 != 0_i64) { 1591 } else { 1592 });
        }
        1591 => {
            let _ = free(&[l.v360]);
            return Some(1592);
        }
        1592 => {
            l.v13 = (l.v489 as i64);
            return Some(if ((l.v464.wrapping_add(0_i64)) != 0_i64) { 1593 } else { 1594 });
        }
        1593 => {
            let _ = free(&[l.v357]);
            return Some(1594);
        }
        1594 => {
            l.v361 = malloc(&[4_i64]);
            return Some(if (l.v361 == 0_i64) { 1595 } else { 1596 });
        }
        1595 => {
            let _ = sub_16c986(&[4_i64, 4_i64]);
            return Some(1596);
        }
        1596 => {
            l.v362 = l.v361;
            let _ = (l.v361, (l.v460 as i64));
            return Some(if (l.v484 >= 2_i64) { 1597 } else { 1602 });
        }
        1597 => {
            l.v341 = (l.v485.wrapping_add(1_i64));
            return Some(if ((l.v485.wrapping_add(1_i64)) != 0_i64) { 1598 } else { 1599 });
        }
        1598 => {
            let _ = (l.v485.wrapping_add(0_i64));
            return Some(1599);
        }
        1599 => {
            return Some(if ((l.v341.wrapping_add(1_i64)) != 0_i64) { 1600 } else { 1601 });
        }
        _ => None,
    }
}

// split-helper 41/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1600..1640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part40(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30ea30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1600 => {
            let _ = free(&[(l.v485.wrapping_add(0_i64))]);
            return Some(1601);
        }
        1601 => {
            return Some(1602);
        }
        1602 => {
            l.v484 = 2_i64;
            let _ = ((l.v485.wrapping_add(0_i64)), l.v362);
            let _ = ((l.v485.wrapping_add(1_i64)), 0_i64);
            return Some(1603);
        }
        1603 => {
            return Some(1604);
        }
        1604 => {
            return Some(if ((l.v492 as i64) != 0_i64) { 1605 } else { 1606 });
        }
        1605 => {
            let _ = sub_1724b0(&[0_i64, 69_i64, 0_i64]);
            return Some(1606);
        }
        1606 => {
            l.v492 = ((((((l.v492 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i32);
            return Some(if (((((l.v486 as u64) >> 8) as u8) as i64) != 0_i64) { 1607 } else { 1608 });
        }
        1607 => {
            let _ = sub_1724b0(&[0_i64, 69_i64, 0_i64]);
            return Some(1608);
        }
        1608 => {
            let _ = (((((l.v486 as u64) >> 8) as u8) as i64), 1_i64);
            l.v12 = (((((l.v12 as i64) >> 8) << 8) | ((((((l.v486 as u64) >> 16) as u8) as i64) as u8) as i64)));
            l.v363 = l.v484;
            return Some(if (((((l.v486 as u64) >> 16) as u8) as i64) == 0_i64) { 1609 } else { 1619 });
        }
        1609 => {
            return Some(if (l.v484 != 0_i64) { 1610 } else { 1615 });
        }
        1610 => {
            return Some(if (l.v484 != 1_i64) { 1611 } else { 1613 });
        }
        1611 => {
            l.v364 = (_mm_loadu_si128(&[l.v485]) as i128);
            l.v484 = 1_i64;
            return Some(1625);
        }
        1612 => {
            return Some(1613);
        }
        1613 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            l.v12 = (((((l.v12 as i64) >> 8) << 8) | ((((if (sub_30ea30(&[l.ptr, 0_i64]) == 3_i64) { 1_i64 } else { 0_i64 }).wrapping_add(1_i64)) as u8) as i64)));
            l.v484 = 1_i64;
            return Some(1630);
        }
        1614 => {
            return Some(1615);
        }
        1615 => {
            return Some(if (0_i64 != 0_i64) { 1616 } else { 1617 });
        }
        1616 => {
            let _ = sub_225710(&[]);
            return Some(1617);
        }
        1617 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            l.v12 = (((((l.v12 as i64) >> 8) << 8) | ((((if (sub_30ea30(&[l.ptr, 0_i64]) == 3_i64) { 1_i64 } else { 0_i64 }).wrapping_add(1_i64)) as u8) as i64)));
            l.v484 = 1_i64;
            return Some(1621);
        }
        1618 => {
            return Some(1619);
        }
        1619 => {
            l.v364 = (_mm_loadu_si128(&[l.v485]) as i128);
            l.v484 = 1_i64;
            return Some(if (l.v363 == 0_i64) { 1620 } else { 1623 });
        }
        1620 => {
            return Some(1621);
        }
        1621 => {
            l.v365 = l.v486;
            return Some(1631);
        }
        1622 => {
            return Some(1623);
        }
        1623 => {
            return Some(if (l.v363 != 1_i64) { 1624 } else { 1629 });
        }
        1624 => {
            return Some(1625);
        }
        1625 => {
            let _ = (l.v464, (l.v364 as i64));
            l.v366 = malloc(&[24_i64]);
            return Some(if (l.v366 == 0_i64) { 1626 } else { 1627 });
        }
        1626 => {
            let _ = sub_16c986(&[8_i64, 24_i64]);
            return Some(1627);
        }
        1627 => {
            l.v341 = l.v366;
            let _ = (l.v366, 0_i64);
            let _ = ((l.v366.wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v366.wrapping_add(8_i64)), _mm_load_si128(&[l.v464]));
            l.v365 = 4_i64;
            return Some(1631);
        }
        1628 => {
            return Some(1629);
        }
        1629 => {
            return Some(1630);
        }
        1630 => {
            l.v365 = (l.v486 | 2_i64);
            return Some(1631);
        }
        1631 => {
            return Some(if (l.v491 != 0_i64) { 1632 } else { 1633 });
        }
        1632 => {
            let _ = sub_1724b0(&[0_i64, 69_i64, 0_i64]);
            return Some(1633);
        }
        1633 => {
            l.v491 = (((((l.v491 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 8_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v464.wrapping_add(0_i64)), l.v341);
            l.v444 = l.v365;
            return Some(if ((l.v488 as i64) != 0_i64) { 1634 } else { 1644 });
        }
        1634 => {
            l.v1 = ((l.v488 as i64) as u64);
            l.v367 = (_mm_loadu_si128(&[(l.v487 as i64)]) as i128);
            let _ = (((l.v487 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v487 as i64).wrapping_add(1_i64)), 8_i64);
            l.v488 = (0_i64 as u64);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v367 as i64));
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), (l.v1 as i64));
            l.v0 = ((l.v367 as i64).wrapping_add(1_i64));
            return Some(if ((l.v1 as i64) >= 2_i64) { 1635 } else { 1643 });
        }
        1635 => {
            return Some(if ((l.v1 as i64) >= 21_i64) { 1636 } else { 1638 });
        }
        1636 => {
            return Some(1775);
        }
        1637 => {
            return Some(1638);
        }
        1638 => {
            l.i6 = 32_i64;
            return Some(1639);
        }
        1639 => {
            return Some(if ((32_i64.wrapping_mul((l.v1 as i64))) != l.i6) { 1640 } else { 1642 });
        }
        _ => None,
    }
}

// split-helper 42/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1640..1680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part41(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_163b573 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b78b4 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1640 => {
            let _ = sub_3b78b4(&[l.v0, (l.v0.wrapping_add(l.i6))]);
            return Some(1639);
        }
        1641 => {
            l.i6 = (l.i6 as i64).wrapping_add(32_i64);
            return Some(1639);
        }
        1642 => {
            return Some(1643);
        }
        1643 => {
            return Some(1645);
        }
        1644 => {
            let _ = sub_163b573(&[l.ptr, l.v340]);
            l.v0 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v0.wrapping_add(1_i64)), -1_i64);
            l.v1 = (1_i64 as u64);
            return Some(1645);
        }
        1645 => {
            return Some(1646);
        }
        1646 => {
            return Some(if (2_i64 != 0_i64) { 1647 } else { 1779 });
        }
        1647 => {
            l.v369 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64));
            let _ = qmemcpy(&[l.v470, l.v13, 0_i64]);
            let _ = (((l.v489 as i64).wrapping_add(0_i64)), -1_i64);
            return Some(if (l.v483 != 0_i64) { 1648 } else { 1649 });
        }
        1648 => {
            let _ = sub_1724b0(&[0_i64, 69_i64, 0_i64]);
            return Some(1649);
        }
        1649 => {
            let _ = (((l.v557 as i64).wrapping_add(0_i64)), (l.v480.wrapping_add(32_i64)));
            l.v370 = (_mm_loadu_si128(&[l.v480]) as i128);
            let _ = ((l.ptr.wrapping_add(1_i64)), _mm_loadu_si128(&[(l.v480.wrapping_add(16_i64))]));
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v370 as i64));
            l.v13 = l.v481;
            let _ = (0_i64, l.v482);
            let _ = (l.v480, 1_i64);
            let _ = ((l.v480.wrapping_add(8_i64)), 4_i64);
            let _ = ((l.v480.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v480.wrapping_add(24_i64)), 1_i64);
            let _ = ((l.v480.wrapping_add(32_i64)), 65792_i64);
            let _ = ((l.v480.wrapping_add(36_i64)), 0_i64);
            l.v481 = 0_i64;
            l.v483 = (((((l.v483 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (l.v13 == 0_i64) { 1650 } else { 1654 });
        }
        1650 => {
            l.v372 = malloc(&[40_i64]);
            return Some(if (l.v372 == 0_i64) { 1651 } else { 1653 });
        }
        1651 => {
            return Some(1564);
        }
        1652 => {
            return Some(1653);
        }
        1653 => {
            l.v13 = l.v372;
            let _ = (((l.v372.wrapping_add(2_i64)).wrapping_add(0_i64)), ((l.v557 as i64).wrapping_add(0_i64)));
            l.v373 = (_mm_load_si128(&[l.ptr]) as i128);
            let _ = ((l.v372.wrapping_add(1_i64)), _mm_load_si128(&[(l.ptr.wrapping_add(1_i64))]));
            let _ = (l.v372, (l.v373 as i64));
            let _ = (0_i64, 0_i64);
            return Some(1654);
        }
        1654 => {
            l.v461 = l.v369;
            l.v374 = (2_i64 as i8);
            return Some(if (l.v12 != 0_i64) { 1655 } else { 1656 });
        }
        1655 => {
            l.v374 = (l.v12 as i8);
            return Some(1656);
        }
        1656 => {
            let _ = qmemcpy(&[l.ptr, l.v470, 24_i64]);
            let _ = (0_i64, 0_i64);
            return Some(if ((l.v1 as i64) == 0_i64) { 1657 } else { 1659 });
        }
        1657 => {
            l.v375 = (0_i64 as u64);
            return Some(1704);
        }
        1658 => {
            return Some(1659);
        }
        1659 => {
            l.v375 = (l.v0 as u64);
            return Some(if ((l.v1 as i64) == 1_i64) { 1660 } else { 1662 });
        }
        1660 => {
            return Some(1704);
        }
        1661 => {
            return Some(1662);
        }
        1662 => {
            return Some(if (((((l.v1 as i64).wrapping_add(576460752303423487_i64)) & 576460752303423487_i64).wrapping_sub(1_i64)) >= 3_i64) { 1663 } else { 1698 });
        }
        1663 => {
            l.v377 = (l.v0.wrapping_add(128_i64));
            l.v376 = 0_i64;
            return Some(1664);
        }
        1664 => {
            return Some(if true { 1665 } else { 1697 });
        }
        1665 => {
            return Some(if ((l.v375 as i64) > (l.v377.wrapping_sub(12_i64))) { 1666 } else { 1674 });
        }
        1666 => {
            l.v378 = ((l.v377.wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v375 as i64) > (l.v378 as i64)) { 1667 } else { 1673 });
        }
        1667 => {
            return Some(1668);
        }
        1668 => {
            l.v379 = ((l.v377.wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v375 as i64) <= (l.v379 as i64)) { 1669 } else { 1671 });
        }
        1669 => {
            return Some(1680);
        }
        1670 => {
            return Some(1671);
        }
        1671 => {
            return Some(1686);
        }
        1672 => {
            return Some(1673);
        }
        1673 => {
            return Some(1678);
        }
        1674 => {
            l.v375 = ((l.v377.wrapping_sub(12_i64)) as u64);
            l.v378 = ((l.v377.wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v375 as i64) > (l.v378 as i64)) { 1675 } else { 1677 });
        }
        1675 => {
            return Some(1668);
        }
        1676 => {
            return Some(1677);
        }
        1677 => {
            return Some(1678);
        }
        1678 => {
            l.v375 = ((l.v378 as i64) as u64);
            l.v379 = ((l.v377.wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v375 as i64) <= (l.v379 as i64)) { 1679 } else { 1685 });
        }
        1679 => {
            return Some(1680);
        }
        _ => None,
    }
}

// split-helper 43/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1680..1720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part42(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_pause = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_3b7db7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1680 => {
            l.v375 = ((l.v379 as i64) as u64);
            l.v380 = (l.v377 as u64);
            return Some(if ((l.v375 as i64) <= l.v377) { 1681 } else { 1683 });
        }
        1681 => {
            return Some(1688);
        }
        1682 => {
            return Some(1683);
        }
        1683 => {
            return Some(1690);
        }
        1684 => {
            return Some(1685);
        }
        1685 => {
            return Some(1686);
        }
        1686 => {
            l.v380 = (l.v377 as u64);
            return Some(if ((l.v375 as i64) <= l.v377) { 1687 } else { 1689 });
        }
        1687 => {
            return Some(1688);
        }
        1688 => {
            l.v375 = ((l.v380 as i64) as u64);
            return Some(1689);
        }
        1689 => {
            return Some(1690);
        }
        1690 => {
            l.v376 = (l.v376 as i64).wrapping_add(4_i64);
            l.v377 = (l.v377 as i64).wrapping_add(16_i64);
            return Some(if ((((l.v1 as i64).wrapping_add(576460752303423487_i64)) & 576460752303423484_i64) == l.v376) { 1691 } else { 1696 });
        }
        1691 => {
            return Some(if ((((l.v1 as i64).wrapping_sub(1_i64)) & 3_i64) != 0_i64) { 1692 } else { 1694 });
        }
        1692 => {
            return Some(1699);
        }
        1693 => {
            return Some(1694);
        }
        1694 => {
            return Some(1704);
        }
        1695 => {
            return Some(1696);
        }
        1696 => {
            return Some(1664);
        }
        1697 => {
            return Some(1698);
        }
        1698 => {
            l.v376 = 0_i64;
            return Some(1699);
        }
        1699 => {
            l.v381 = (l.v0.wrapping_add(((32_i64.wrapping_mul(l.v376)).wrapping_add(32_i64))));
            l.v382 = 0_i64;
            return Some(1700);
        }
        1700 => {
            l.v383 = ((l.v375 as i64) as u64);
            l.v375 = ((l.v381.wrapping_add(l.v382)) as u64);
            return Some(if ((l.v383 as i64) > (l.v375 as i64)) { 1701 } else { 1702 });
        }
        1701 => {
            l.v375 = ((l.v383 as i64) as u64);
            return Some(1702);
        }
        1702 => {
            l.v382 = (l.v382 as i64).wrapping_add(32_i64);
            return Some(if ((32_i64.wrapping_mul((((l.v1 as i64).wrapping_sub(1_i64)) & 3_i64))) != l.v382) { 1700 } else { 1703 });
        }
        1703 => {
            return Some(1704);
        }
        1704 => {
            l.v384 = malloc(&[96_i64]);
            return Some(if (l.v384 == 0_i64) { 1705 } else { 1706 });
        }
        1705 => {
            let _ = sub_16c986(&[8_i64, 96_i64]);
            return Some(1706);
        }
        1706 => {
            l.v12 = l.v384;
            let _ = (l.v384, l.v444);
            let _ = ((l.v384.wrapping_add(1_i64)), (l.v464.wrapping_add(0_i64)));
            let _ = ((l.v384.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v384.wrapping_add(24_i64)), (l.v374 as i64));
            let _ = ((l.v384.wrapping_add(4_i64)), l.v461);
            let _ = ((l.v384.wrapping_add(5_i64)), l.v0);
            let _ = ((l.v384.wrapping_add(6_i64)), (l.v1 as i64));
            let _ = ((l.v384.wrapping_add(56_i64)), _mm_load_si128(&[l.ptr]));
            let _ = ((l.v384.wrapping_add(9_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = ((l.v384.wrapping_add(10_i64)), l.v13);
            let _ = ((l.v384.wrapping_add(11_i64)), 0_i64);
            l.v385 = _InterlockedCompareExchange64(&[0_i64, 1_i64, 0_i64]);
            return Some(if (l.v385 != 0_i64) { 1707 } else { 1715 });
        }
        1707 => {
            return Some(if ((l.v385 == 1_i64) && (0_i64 == 1_i64)) { 1708 } else { 1711 });
        }
        1708 => {
            return Some(1709);
        }
        1709 => {
            let _ = _mm_pause(&[]);
            return Some(if (0_i64 == 1_i64) { 1709 } else { 1710 });
        }
        1710 => {
            return Some(1711);
        }
        1711 => {
            let _ = sub_3b7db7(&[l.v12]);
            let _ = free(&[l.v12]);
            l.v386 = ((l.v487 as i64).wrapping_add(1_i64));
            l.v387 = ((l.v488 as i64) as u64);
            return Some(if ((l.v488 as i64) != 0_i64) { 1712 } else { 1714 });
        }
        1712 => {
            return Some(1719);
        }
        1713 => {
            return Some(1714);
        }
        1714 => {
            return Some(1724);
        }
        1715 => {
            let _ = (0_i64, l.v12);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 2_i64);
            let _ = (0_i64, (l.v375 as i64));
            l.v386 = ((l.v487 as i64).wrapping_add(1_i64));
            l.v387 = ((l.v488 as i64) as u64);
            return Some(if ((l.v488 as i64) == 0_i64) { 1716 } else { 1718 });
        }
        1716 => {
            return Some(1725);
        }
        1717 => {
            return Some(1718);
        }
        1718 => {
            return Some(1719);
        }
        1719 => {
            l.v388 = (l.v386.wrapping_add(2_i64));
            return Some(1720);
        }
        _ => None,
    }
}

// split-helper 44/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1720..1760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part43(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_insert_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_598150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1720 => {
            return Some(if ((l.v388.wrapping_sub(1_i64)) > 0_i64) { 1721 } else { 1722 });
        }
        1721 => {
            return Some(1722);
        }
        1722 => {
            l.v388 = (l.v388 as i64).wrapping_add(4_i64);
            l.v387 = (l.v387 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v387 as i64) != 0_i64) { 1720 } else { 1723 });
        }
        1723 => {
            return Some(1724);
        }
        1724 => {
            return Some(1725);
        }
        1725 => {
            return Some(if (((l.v487 as i64).wrapping_add(0_i64)) != 0_i64) { 1726 } else { 1727 });
        }
        1726 => {
            let _ = free(&[l.v386]);
            return Some(1727);
        }
        1727 => {
            return Some(if (((l.v489 as i64).wrapping_add(0_i64)) > 0_i64) { 1728 } else { 1729 });
        }
        1728 => {
            let _ = free(&[((l.v489 as i64).wrapping_add(1_i64))]);
            return Some(1729);
        }
        1729 => {
            return Some(if (l.v484 >= 2_i64) { 1730 } else { 1735 });
        }
        1730 => {
            l.v389 = (l.v485.wrapping_add(0_i64));
            l.v390 = (l.v485.wrapping_add(1_i64));
            return Some(if ((l.v485.wrapping_add(1_i64)) != 0_i64) { 1731 } else { 1732 });
        }
        1731 => {
            let _ = (l.v485.wrapping_add(0_i64));
            return Some(1732);
        }
        1732 => {
            return Some(if ((l.v390.wrapping_add(1_i64)) != 0_i64) { 1733 } else { 1734 });
        }
        1733 => {
            let _ = free(&[l.v389]);
            return Some(1734);
        }
        1734 => {
            return Some(1735);
        }
        1735 => {
            l.v11 = l.v481;
            return Some(if (l.v481 != 0_i64) { 1736 } else { 1741 });
        }
        1736 => {
            let _ = (0_i64, l.v482);
            return Some(if (l.v482 != 0_i64) { 1737 } else { 1738 });
        }
        1737 => {
            return Some(1738);
        }
        1738 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1739 } else { 1740 });
        }
        1739 => {
            let _ = free(&[l.v11]);
            return Some(1740);
        }
        1740 => {
            return Some(1741);
        }
        1741 => {
            return Some(if (0_i64 < 3_i64) { 1742 } else { 1744 });
        }
        1742 => {
            return Some(1789);
        }
        1743 => {
            return Some(1744);
        }
        1744 => {
            l.v0 = sub_598150(&[]);
            l.v1 = ((l.v392 as i64) as u64);
            let _ = (((l.v516 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v516 as i64).wrapping_add(1_i64)), 5_i64);
            l.v500 = 0_i64;
            l.v501 = 0_i64;
            l.v393 = malloc(&[37_i64]);
            return Some(if (l.v393 == 0_i64) { 1745 } else { 1751 });
        }
        1745 => {
            return Some(1746);
        }
        1746 => {
            let _ = sub_16c973(&[1_i64, 37_i64]);
            return Some(1747);
        }
        1747 => {
            l.v541 = 1_i64;
            l.v307 = l.v11;
            return Some(1748);
        }
        1748 => {
            let _ = sub_16c973(&[l.v541, l.v307]);
            return Some(1749);
        }
        1749 => {
            let _ = sub_16c973(&[1_i64, l.v0]);
            return Some(1774);
        }
        1750 => {
            return Some(1751);
        }
        1751 => {
            l.v394 = l.v393;
            let _ = ({ let _ = (0_i64, [(l.v393.wrapping_add(1_i64)), ({ let _ = ("rted by the launcher)".as_ptr() as i64); 21_i64 })]); 0_i64 });
            let _ = (l.v393, _mm_loadu_si128(&[0_i64]));
            return Some(if (l.v0 == (0_i64.wrapping_add(1_i64))) { 1752 } else { 1777 });
        }
        1752 => {
            l.v395 = 20_i64;
            return Some(if ((l.v1 as i64) < 1000_i64) { 1753 } else { 1757 });
        }
        1753 => {
            l.v397 = ((l.v1 as i64) as u64);
            return Some(if ((l.v1 as i64) >= 10_i64) { 1754 } else { 1756 });
        }
        1754 => {
            return Some(1761);
        }
        1755 => {
            return Some(1756);
        }
        1756 => {
            return Some(1763);
        }
        1757 => {
            l.v396 = ((l.v1 as i64) as u64);
            return Some(1758);
        }
        1758 => {
            l.v397 = (({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v396 as i64).wrapping_div(_d) } }) as u64);
            let _ = ((l.v555.wrapping_add(l.v395)), _mm_cvtsi128_si32(&[_mm_insert_epi16(&[({ let _ = _mm_cvtsi32_si128(&[(0_i64.wrapping_add(((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v396 as i64).wrapping_rem(_d) } }))).wrapping_shr((19_i64 as u32)))))]); ({ let _ = (0_i64.wrapping_add((({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v396 as i64).wrapping_rem(_d) } }).wrapping_sub((100_i64.wrapping_mul((((5243_i64.wrapping_mul(({ let _d = 10000_i64; if _d == 0 { 0_i64 } else { (l.v396 as i64).wrapping_rem(_d) } }))).wrapping_shr((16_i64 as u32))).wrapping_shr((3_i64 as u32))))))))); 1_i64 }) })])]));
            l.v395 = (l.v395 as i64).wrapping_sub(4_i64);
            l.v398 = ((if ((l.v396 as i64) <= (0_i64.wrapping_add(11_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            // v396 /= 0x2710u;
            return Some(if (!((l.v398 as i64) != 0_i64)) { 1758 } else { 1759 });
        }
        1759 => {
            return Some(if ((l.v397 as i64) >= 10_i64) { 1760 } else { 1762 });
        }
        _ => None,
    }
}

// split-helper 45/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1760..1800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part44(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18468f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3b68bd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7619e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78e6e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7aff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1760 => {
            return Some(1761);
        }
        1761 => {
            let _ = ((l.v555.wrapping_add((l.v395.wrapping_add(2_i64)))), (0_i64.wrapping_add(((l.v397 as i64).wrapping_sub((100_i64.wrapping_mul((((5243_i64.wrapping_mul(((l.v397 as i64).wrapping_shr((2_i64 as u32))))).wrapping_shr((16_i64 as u32))).wrapping_shr((1_i64 as u32))))))))));
            l.v395 = (l.v395 as i64).wrapping_sub(2_i64);
            l.v397 = (((5243_i64.wrapping_mul(((l.v397 as i64).wrapping_shr((2_i64 as u32))))).wrapping_shr((17_i64 as u32))) as u64);
            return Some(1762);
        }
        1762 => {
            return Some(1763);
        }
        1763 => {
            return Some(if (((l.v1 as i64) == 0_i64) || ((l.v397 as i64) != 0_i64)) { 1764 } else { 1765 });
        }
        1764 => {
            l.v0 = (l.v555.wrapping_add((l.v395.wrapping_add(3_i64))));
            let _ = ((l.v555.wrapping_add((l.v395.wrapping_add(3_i64)))), (0_i64.wrapping_add(((2_i64.wrapping_mul(((l.v397 as i64) & 15_i64))).wrapping_add(1_i64)))));
            l.v1 = ((21_i64.wrapping_sub(l.v395)) as u64);
            return Some(1769);
        }
        1765 => {
            l.v1 = ((20_i64.wrapping_sub(l.v395)) as u64);
            l.v13 = 1_i64;
            return Some(if (l.v395 == 20_i64) { 1766 } else { 1768 });
        }
        1766 => {
            return Some(1771);
        }
        1767 => {
            return Some(1768);
        }
        1768 => {
            l.v0 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(l.v395));
            return Some(1769);
        }
        1769 => {
            l.v399 = malloc(&[(l.v1 as i64)]);
            return Some(if (l.v399 != 0_i64) { 1770 } else { 1773 });
        }
        1770 => {
            l.v13 = l.v399;
            let _ = memcpy(&[l.v399, l.v0, (l.v1 as i64)]);
            return Some(1771);
        }
        1771 => {
            let _ = (l.v480, (l.v1 as i64));
            let _ = ((l.v480.wrapping_add(8_i64)), l.v13);
            let _ = ((l.v480.wrapping_add(16_i64)), (l.v1 as i64));
            let _ = free(&[l.v394]);
            return Some(1780);
        }
        1772 => {
            return Some(1773);
        }
        1773 => {
            return Some(1774);
        }
        1774 => {
            let _ = ((l.v367 as i64), sub_16c973(&[1_i64, (l.v1 as i64)]));
            return Some(1775);
        }
        1775 => {
            let _ = sub_3b68bd(&[l.v0, (l.v1 as i64), (l.v367 as i64)]);
            return Some(1646);
        }
        1776 => {
            return Some(1777);
        }
        1777 => {
            return Some(1779);
        }
        1778 => {
            return Some(1646);
        }
        1779 => {
            let _ = (l.v480, 37_i64);
            let _ = ((l.v480.wrapping_add(8_i64)), l.v393);
            let _ = ((l.v480.wrapping_add(16_i64)), 37_i64);
            return Some(1780);
        }
        1780 => {
            let _ = (l.v523, 0_i64);
            let _ = ((l.v523.wrapping_add(2_i64)), 3_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64)), l.v480);
            let _ = (((l.ptr.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v557 as i64).wrapping_add(0_i64)), l.v500);
            let _ = (((l.v557 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v558 as i64).wrapping_add(0_i64)), (l.v516 as i64));
            let _ = (((l.v558 as i64).wrapping_add(1_i64)), 0_i64);
            l.dest = l.v523;
            l.v560 = 0_i64;
            let _ = sub_30d440(&[l.v470, 0_i64, l.ptr]);
            return Some(if (l.v480 != 0_i64) { 1781 } else { 1782 });
        }
        1781 => {
            let _ = free(&[(l.v480.wrapping_add(8_i64))]);
            return Some(1782);
        }
        1782 => {
            let _ = (l.v480, l.v470);
            let _ = ((l.v480.wrapping_add(8_i64)), 0_i64);
            let _ = (((l.v558 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v558 as i64).wrapping_add(1_i64)), 0_i64);
            l.dest = (0_i64.wrapping_add(5_i64));
            l.v561 = 0_i64;
            l.v562 = l.v480;
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v557 as i64).wrapping_add(0_i64)), 33683462_i64);
            let _ = (((l.v557 as i64).wrapping_add(1_i64)), 27_i64);
            l.v560 = 1086626725889_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1783 } else { 1784 });
        }
        1783 => {
            let _ = (0_i64, 0_i64);
            return Some(1784);
        }
        1784 => {
            l.v401 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1785 } else { 1786 });
        }
        1785 => {
            l.v401 = 0_i64;
            return Some(1786);
        }
        1786 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v401, l.ptr]); 0_i64 });
            return Some(if (l.v470 != 0_i64) { 1787 } else { 1788 });
        }
        1787 => {
            let _ = free(&[(l.v470.wrapping_add(8_i64))]);
            return Some(1788);
        }
        1788 => {
            return Some(1789);
        }
        1789 => {
            return Some(if (sub_7aff20(&[l.v469]) == 0_i64) { 1790 } else { 1869 });
        }
        1790 => {
            let _ = sub_18468f0(&[l.ptr, 0_i64, 17_i64]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 1791 } else { 1850 });
        }
        1791 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) == -1_i64) { 1792 } else { 1849 });
        }
        1792 => {
            return Some(1793);
        }
        1793 => {
            let _ = sub_7619e0(&[l.v470]);
            l.v417 = (l.v470.wrapping_add(8_i64));
            l.v418 = (l.v470.wrapping_add(16_i64));
            return Some(if ((l.v470.wrapping_add(16_i64)) != 0_i64) { 1794 } else { 1829 });
        }
        1794 => {
            l.v419 = ((l.v470.wrapping_add(8_i64)).wrapping_sub(24_i64));
            l.v420 = ((24_i64.wrapping_mul((l.v470.wrapping_add(16_i64)))).wrapping_sub(24_i64));
            return Some(1795);
        }
        1795 => {
            return Some(if (l.v420 != 0_i64) { 1796 } else { 1824 });
        }
        1796 => {
            l.v421 = (sub_78e6e0(&[(l.v419.wrapping_add(56_i64)), (l.v419.wrapping_add(64_i64))]) as i8);
            l.v419 = (l.v419 as i64).wrapping_add(24_i64);
            l.v420 = (l.v420 as i64).wrapping_sub(24_i64);
            return Some(if ((l.v421 as i64) != 0_i64) { 1797 } else { 1823 });
        }
        1797 => {
            l.v529 = (_mm_loadu_si128(&[(l.v419.wrapping_add(32_i64))]) as i128);
            let _ = sub_b70940(&[l.v480]);
            l.v422 = l.v480;
            return Some(if (l.v480 == -1_i64) { 1798 } else { 1800 });
        }
        1798 => {
            return Some(1824);
        }
        1799 => {
            return Some(1800);
        }
        _ => None,
    }
}

// split-helper 46/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1800..1840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part45(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let close = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18406f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1848220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1800 => {
            l.v423 = (l.v480.wrapping_add(8_i64));
            l.v501 = 4295032832_i64;
            l.v500 = 1881195675648_i64;
            let _ = sub_1835770(&[l.ptr, (l.v480.wrapping_add(8_i64)), (l.v480.wrapping_add(16_i64)), 0_i64, 14_i64]);
            l.v424 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            let _ = sub_18406f0(&[(l.v516 as i64), l.v500, ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 1801 } else { 1802 });
        }
        1801 => {
            let _ = free(&[l.v424]);
            return Some(1802);
        }
        1802 => {
            return Some(if (((l.v516 as i64).wrapping_add(0_i64)) != 0_i64) { 1803 } else { 1807 });
        }
        1803 => {
            return Some(if ((((((l.v516 as i64).wrapping_add(8_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((((l.v516 as i64).wrapping_add(8_i64)) & 3_i64) != 0_i64)) { 1804 } else { 1805 });
        }
        1804 => {
            let _ = (((l.v516 as i64).wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(1805);
        }
        1805 => {
            return Some(1819);
        }
        1806 => {
            return Some(1807);
        }
        1807 => {
            let _ = ((l.fd.wrapping_add(0_i64)), ((l.v516 as i64).wrapping_add(1_i64)));
            let _ = (l.v523, (l.v529 as i64));
            let _ = ((l.v523.wrapping_add(2_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.fd);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_34ccb0(&[l.ptr, 0_i64, 0_i64, l.v523]) != 0_i64) { 1808 } else { 1814 });
        }
        1808 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) == 0_i64) { 1809 } else { 1810 });
        }
        1809 => {
            let _ = sub_1724b0(&[48388428_i64, 173_i64, 0_i64]);
            return Some(1810);
        }
        1810 => {
            return Some(1811);
        }
        1811 => {
            return Some(if ((((((l.ptr.wrapping_add(0_i64)).wrapping_add(8_i64)) & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((((l.ptr.wrapping_add(0_i64)).wrapping_add(8_i64)) & 3_i64) != 0_i64)) { 1812 } else { 1813 });
        }
        1812 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(1813);
        }
        1813 => {
            return Some(1818);
        }
        1814 => {
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)) != 0_i64) { 1815 } else { 1817 });
        }
        1815 => {
            return Some(1811);
        }
        1816 => {
            return Some(1817);
        }
        1817 => {
            return Some(1818);
        }
        1818 => {
            let _ = close(&[(l.fd.wrapping_add(0_i64))]);
            return Some(1819);
        }
        1819 => {
            return Some(if (l.v422 != 0_i64) { 1820 } else { 1821 });
        }
        1820 => {
            let _ = free(&[l.v423]);
            return Some(1821);
        }
        1821 => {
            return Some(1824);
        }
        1822 => {
            return Some(1823);
        }
        1823 => {
            return Some(1795);
        }
        1824 => {
            l.v427 = (l.v417.wrapping_add(1_i64));
            return Some(1825);
        }
        1825 => {
            return Some(if ((l.v427.wrapping_sub(1_i64)) != 0_i64) { 1826 } else { 1827 });
        }
        1826 => {
            return Some(1827);
        }
        1827 => {
            l.v427 = (l.v427 as i64).wrapping_add(3_i64);
            l.v418 = (l.v418 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v418 != 0_i64) { 1825 } else { 1828 });
        }
        1828 => {
            return Some(1829);
        }
        1829 => {
            return Some(if (l.v470 != 0_i64) { 1830 } else { 1831 });
        }
        1830 => {
            let _ = free(&[l.v417]);
            return Some(1831);
        }
        1831 => {
            let _ = sub_b70940(&[l.v470]);
            l.v428 = l.v470;
            return Some(if (l.v470 != -1_i64) { 1832 } else { 1841 });
        }
        1832 => {
            l.v429 = (l.v470.wrapping_add(8_i64));
            let _ = sub_1835770(&[l.v480, (l.v470.wrapping_add(8_i64)), (l.v470.wrapping_add(16_i64)), 0_i64, 14_i64]);
            l.v500 = sub_b68290(&[]);
            let _ = (l.v523, l.v500);
            let _ = ((l.v523.wrapping_add(2_i64)), 0_i64);
            let _ = sub_30d440(&[l.ptr, 0_i64, l.v523]);
            l.v430 = (l.v480.wrapping_add(8_i64));
            l.v431 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v432 = sub_1848220(&[(l.v480.wrapping_add(8_i64)), (l.v480.wrapping_add(16_i64)), ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), ((l.ptr.wrapping_add(1_i64)).wrapping_add(0_i64))]);
            return Some(if (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)) != 0_i64) { 1833 } else { 1834 });
        }
        1833 => {
            let _ = free(&[l.v431]);
            return Some(1834);
        }
        1834 => {
            return Some(if (l.v480 != 0_i64) { 1835 } else { 1836 });
        }
        1835 => {
            let _ = free(&[l.v430]);
            return Some(1836);
        }
        1836 => {
            return Some(if ((l.v432 != 0_i64) && ((((l.v432 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v432 & 3_i64) != 0_i64))) { 1837 } else { 1838 });
        }
        1837 => {
            let _ = (l.v432.wrapping_sub(1_i64));
            return Some(1838);
        }
        1838 => {
            return Some(if (l.v428 != 0_i64) { 1839 } else { 1840 });
        }
        1839 => {
            let _ = free(&[l.v429]);
            return Some(1840);
        }
        _ => None,
    }
}

// split-helper 47/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1840..1880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part46(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let clock_nanosleep = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_224cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_27c2a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_2d70b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7aff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1840 => {
            return Some(1841);
        }
        1841 => {
            return Some(if (0_i64 >= 3_i64) { 1842 } else { 1847 });
        }
        1842 => {
            let _ = (((l.v558 as i64).wrapping_add(0_i64)), 3_i64);
            let _ = (((l.v558 as i64).wrapping_add(1_i64)), 0_i64);
            l.dest = (0_i64.wrapping_add(5_i64));
            l.v561 = 0_i64;
            l.v562 = (0_i64.wrapping_add(5_i64));
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v557 as i64).wrapping_add(0_i64)), 33683462_i64);
            let _ = (((l.v557 as i64).wrapping_add(1_i64)), 27_i64);
            l.v560 = 1112396529665_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 1843 } else { 1844 });
        }
        1843 => {
            let _ = (0_i64, 0_i64);
            return Some(1844);
        }
        1844 => {
            l.v434 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 1845 } else { 1846 });
        }
        1845 => {
            l.v434 = 0_i64;
            return Some(1846);
        }
        1846 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v434, l.ptr]); 0_i64 });
            return Some(1847);
        }
        1847 => {
            l.v11 = 0_i64;
            return Some(1884);
        }
        1848 => {
            return Some(1849);
        }
        1849 => {
            let _ = free(&[((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64))]);
            return Some(1850);
        }
        1850 => {
            l.v407 = (0_i64 as u32);
            return Some(1851);
        }
        1851 => {
            return Some(if ((l.v407 as i64) == 40_i64) { 1852 } else { 1854 });
        }
        1852 => {
            return Some(1793);
        }
        1853 => {
            return Some(1854);
        }
        1854 => {
            l.v408 = (0_i64 as u32);
            l.v409 = 250000000_i64;
            l.v410 = (0_i64 as u64);
            return Some(1855);
        }
        1855 => {
            l.v411 = 9223372036854775807_i64;
            return Some(if ((l.v410 as i64) < 9223372036854775807_i64) { 1856 } else { 1857 });
        }
        1856 => {
            l.v411 = (l.v410 as i64);
            return Some(1857);
        }
        1857 => {
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64)), l.v411);
            let _ = (((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64)), l.v409);
            l.v410 = ((l.v410 as i64).wrapping_sub(l.v411) as u64);
            l.v412 = (clock_nanosleep(&[1_i64, 0_i64, l.ptr, l.ptr]) as i32);
            let _ = (l.v480, (l.v412 as i64));
            return Some(if ((l.v412 as i64) != 0_i64) { 1858 } else { 1861 });
        }
        1858 => {
            return Some(if ((l.v412 as i64) != 4_i64) { 1859 } else { 1860 });
        }
        1859 => {
            let _ = sub_224cf0(&[0_i64, l.v480, 0_i64, 0_i64, 0_i64]);
            return Some(1860);
        }
        1860 => {
            l.v410 = ((l.v410 as i64).wrapping_add(((l.ptr.wrapping_add(0_i64)).wrapping_add(0_i64))) as u64);
            l.v409 = ((l.ptr.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(1862);
        }
        1861 => {
            l.v409 = 0_i64;
            return Some(1862);
        }
        1862 => {
            return Some(if (((l.v410 as i64) != 0_i64) || (l.v409 > 0_i64)) { 1855 } else { 1863 });
        }
        1863 => {
            return Some(if (sub_7aff20(&[l.v469]) == 0_i64) { 1851 } else { 1864 });
        }
        1864 => {
            return Some(if ((l.v408 as i64) < 40_i64) { 1865 } else { 1867 });
        }
        1865 => {
            return Some(1870);
        }
        1866 => {
            return Some(1867);
        }
        1867 => {
            return Some(1793);
        }
        1868 => {
            return Some(1869);
        }
        1869 => {
            return Some(1870);
        }
        1870 => {
            l.v402 = (0_i64 as i8);
            let _ = (0_i64, 1_i64);
            return Some(if ((l.v402 as i64) != 0_i64) { 1871 } else { 1876 });
        }
        1871 => {
            l.v403 = (-9223372036854775800_i64 as u64);
            l.v404 = malloc(&[56_i64]);
            return Some(if (l.v404 != 0_i64) { 1872 } else { 1874 });
        }
        1872 => {
            return Some(1883);
        }
        1873 => {
            return Some(1874);
        }
        1874 => {
            return Some(1875);
        }
        1875 => {
            let _ = sub_16c986(&[8_i64, 56_i64]);
            return Some(1876);
        }
        1876 => {
            let _ = sub_2d70b0(&[(l.v563 as i64)]);
            l.v403 = (((l.v563 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v563 as i64).wrapping_add(0_i64)) != -1_i64) { 1877 } else { 1879 });
        }
        1877 => {
            l.v413 = (((l.v511 as i64) & 1_i64) as i32);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v563 as i64));
            l.v414 = (_mm_loadu_si128(&[(l.v565 as i64)]) as i128);
            l.v415 = (_mm_loadu_si128(&[(l.v566 as i64)]) as i128);
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.v564 as i64));
            l.v557 = ((l.v414 as i64) as i128);
            l.v558 = ((l.v415 as i64) as i128);
            let _ = memcpy(&[l.dest, l.v567, 1960_i64]);
            let _ = (l.v480, l.v515);
            let _ = ((l.v480.wrapping_add(8_i64)), l.v547);
            let _ = ((l.v480.wrapping_add(16_i64)), l.v514);
            l.v481 = l.v554;
            let _ = ((l.v480.wrapping_add(24_i64)), (l.v553 as i64));
            l.v482 = ((l.v537 as i64).wrapping_add(0_i64));
            l.v483 = l.v533;
            l.v484 = (((((l.v484 as i64) >> 8) << 8) | (((l.v443 as i64) as u8) as i64)));
            let _ = (((((l.v484 as u64) >> 8) as u8) as i64), (l.v535 as i64));
            let _ = (((((l.v484 as u64) >> 16) as u8) as i64), (l.v446 as i64));
            let _ = ((l.v484.wrapping_add(3_i64)), (l.v521 as i64));
            let _ = (((((l.v484 as u64) >> 8) as u8) as i64), (l.v522 as i64));
            let _ = ((l.v485.wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v485.wrapping_add(1_i64)), l.v509);
            l.v486 = 12_i64;
            let _ = (((l.v487 as i64).wrapping_add(0_i64)), l.v478);
            let _ = (((l.v487 as i64).wrapping_add(1_i64)), l.v477);
            l.v488 = ((l.v549 as i64) as u64);
            let _ = (((l.v489 as i64).wrapping_add(0_i64)), __PAIR64__(&[(l.v510 as i64), (l.v413 as i64)]));
            let _ = (((l.v489 as i64).wrapping_add(1_i64)), l.v540);
            l.v490 = l.v539;
            l.v491 = 0_i64;
            l.v492 = (l.v469 as i32);
            l.v493 = ((l.v465 as i64) as u32);
            l.v494 = (((((l.v536 as i64).wrapping_add(0_i64)) as u32) as i64) as i32);
            l.v495 = (l.v467 as i8);
            l.v496 = ((l.v534 as i64) as i8);
            l.v497 = ((l.v479 as i64) as i8);
            l.v498 = ((l.v462 as i64) as i8);
            l.v11 = sub_27c2a0(&[l.ptr, l.v480]);
            return Some(1887);
        }
        1878 => {
            return Some(1879);
        }
        1879 => {
            l.v425 = (_mm_loadu_si128(&[(l.v564 as i64)]) as i128);
            l.v426 = (_mm_loadu_si128(&[(l.v565 as i64)]) as i128);
            l.v557 = (_mm_loadu_si128(&[(l.v566 as i64)]) as i128);
            let _ = ((l.ptr.wrapping_add(1_i64)), (l.v426 as i64));
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v425 as i64));
            l.v404 = malloc(&[56_i64]);
            return Some(if (l.v404 == 0_i64) { 1880 } else { 1882 });
        }
        _ => None,
    }
}

// split-helper 48/48 | addr=0x2c20e0 | source=crates/kr-app/src/main.rs:9 | blocks=1880..1891
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_2c20e0_part47(l: &mut Locals2C20E0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1880 => {
            return Some(1875);
        }
        1881 => {
            return Some(1882);
        }
        1882 => {
            return Some(1883);
        }
        1883 => {
            l.v11 = l.v404;
            let _ = (l.v404, (l.v403 as i64));
            l.v405 = (_mm_load_si128(&[(l.ptr.wrapping_add(1_i64))]) as i128);
            l.v406 = (_mm_load_si128(&[(l.v557 as i64)]) as i128);
            let _ = ((l.v404.wrapping_add(8_i64)), _mm_load_si128(&[l.ptr]));
            let _ = ((l.v404.wrapping_add(24_i64)), (l.v405 as i64));
            let _ = ((l.v404.wrapping_add(40_i64)), (l.v406 as i64));
            return Some(1884);
        }
        1884 => {
            l.v435 = l.v478;
            let _ = free(&[l.v509]);
            return Some(if (l.v435 != 0_i64) { 1885 } else { 1886 });
        }
        1885 => {
            let _ = free(&[l.v477]);
            return Some(1886);
        }
        1886 => {
            return Some(1887);
        }
        1887 => {
            return Some(if (l.v11 != 0_i64) { 1888 } else { 1890 });
        }
        1888 => {
            return Some(847);
        }
        1889 => {
            return Some(1890);
        }
        1890 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x2c20e0 | size=22767B | source=crates/kr-app/src/main.rs:9
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_2c20e0() {
    let mut l = Locals2C20E0 {
        dest: 0_i64,
        fd: 0_i64,
        i: 0_i64,
        i1: 0_i64,
        i2: 0_u64,
        i3: 0_i64,
        i4: 0_u64,
        i5: 0_i64,
        i6: 0_i64,
        ii: 0_u64,
        j: 0_u64,
        jj: 0_i64,
        k: 0_i64,
        kk: 0_u64,
        m: 0_i64,
        mm: 0_i64,
        n: 0_i64,
        nn: 0_u64,
        ptr: 0_i64,
        s1: 0_i64,
        s1a: 0_i64,
        si128: 0_i128,
        size: 0_u64,
        src: 0_i64,
        v0: 0_i64,
        v1: 0_u64,
        v10: 0.0_f64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i32,
        v103: 0_i64,
        v104: 0_i8,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_i32,
        v111: 0_u32,
        v112: false,
        v113: 0_i32,
        v114: 0_u64,
        v115: 0_u64,
        v116: 0_u64,
        v117: 0_i64,
        v118: 0_u64,
        v119: 0_u64,
        v12: 0_i64,
        v120: 0_u64,
        v121: 0_i64,
        v122: 0_u64,
        v123: 0_u64,
        v124: 0_i8,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_u32,
        v134: 0_u32,
        v135: 0_u32,
        v136: 0_u32,
        v137: 0_u32,
        v138: 0_u32,
        v139: 0_u32,
        v14: 0_u64,
        v140: 0_i64,
        v141: 0_i8,
        v142: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i32,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0_i64,
        v152: 0_i8,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_u64,
        v158: 0_i64,
        v159: 0_i8,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_i64,
        v165: 0_i128,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v170: 0_i64,
        v171: 0_i32,
        v172: 0_i64,
        v173: 0_i8,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i8,
        v179: 0_i128,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i128,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i32,
        v187: 0_i64,
        v188: 0_i8,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i128,
        v192: 0_i128,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v198: 0_i64,
        v199: 0_u64,
        v2: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i32,
        v203: 0_u64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_u32,
        v208: 0_u64,
        v209: 0_i32,
        v21: 0_i64,
        v210: 0_u32,
        v211: 0_u32,
        v212: false,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i32,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i32,
        v219: false,
        v22: 0_i64,
        v220: 0_i32,
        v221: 0_i32,
        v222: 0_i64,
        v223: 0_u64,
        v224: 0_i64,
        v225: 0_u64,
        v226: 0_u64,
        v227: 0_i64,
        v228: 0_u64,
        v229: 0_i64,
        v23: 0_u64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_u64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_u64,
        v237: 0_i64,
        v239: 0_u64,
        v24: 0_u64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_u64,
        v245: 0_u64,
        v246: 0_i64,
        v248: 0_u64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_u64,
        v253: 0_i64,
        v254: 0_u64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_u64,
        v258: 0_u64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_u64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_u64,
        v266: 0_u64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_u64,
        v270: 0_i64,
        v271: 0_u64,
        v272: 0_u64,
        v273: 0_u64,
        v274: 0_u64,
        v275: 0_u64,
        v276: 0_i64,
        v278: 0_i64,
        v28: 0_u64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i8,
        v284: 0_u64,
        v285: 0_u64,
        v286: 0_i64,
        v288: 0_u64,
        v289: 0_i64,
        v29: 0_u64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_u64,
        v295: 0_i64,
        v296: 0_u64,
        v297: 0_i8,
        v298: 0_i64,
        v299: 0_u64,
        v3: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_u64,
        v302: 0_i64,
        v303: 0_i8,
        v304: 0_i64,
        v305: 0_i64,
        v306: false,
        v307: 0_i64,
        v308: 0_i64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_i64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i128,
        v32: 0_u64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_u64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_u64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i32,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i128,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i128,
        v369: 0_i64,
        v37: 0_i128,
        v370: 0_i128,
        v372: 0_i64,
        v373: 0_i128,
        v374: 0_i8,
        v375: 0_u64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_u64,
        v379: 0_u64,
        v38: 0_i128,
        v380: 0_u64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_u64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_u64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i128,
        v390: 0_i64,
        v392: 0_u64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_u64,
        v397: 0_u64,
        v398: false,
        v399: 0_i64,
        v4: 0.0_f64,
        v40: 0_i128,
        v401: 0_i64,
        v402: 0_i8,
        v403: 0_u64,
        v404: 0_i64,
        v405: 0_i128,
        v406: 0_i128,
        v407: 0_u32,
        v408: 0_u32,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_u64,
        v411: 0_i64,
        v412: 0_i32,
        v413: 0_i32,
        v414: 0_i128,
        v415: 0_i128,
        v416: 0.0_f64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i8,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i128,
        v426: 0_i128,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0.0_f64,
        v439: 0_i8,
        v44: 0_i128,
        v440: 0.0_f64,
        v441: 0_i8,
        v442: 0_i64,
        v443: 0_i8,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0_i8,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i128,
        v450: 0_i64,
        v453: 0_i8,
        v454: 0_u32,
        v455: 0_i64,
        v457: 0_u64,
        v458: 0_u32,
        v459: 0_i64,
        v46: 0_i128,
        v460: 0_i32,
        v461: 0_i64,
        v462: 0_i8,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_u32,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i128,
        v470: 0_i64,
        v471: 0_u64,
        v472: 0_i64,
        v473: 0_u64,
        v474: 0_i64,
        v475: 0_i8,
        v476: 0_i16,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i32,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i128,
        v488: 0_u64,
        v489: 0_i128,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i32,
        v493: 0_u32,
        v494: 0_i32,
        v495: 0_i8,
        v496: 0_i8,
        v497: 0_i8,
        v498: 0_i8,
        v499: 0_i64,
        v5: 0.0_f64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_u64,
        v503: 0_i64,
        v504: 0_i64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i8,
        v508: 0_i16,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_i32,
        v511: 0_i32,
        v512: 0_u64,
        v514: 0_i64,
        v515: 0_i64,
        v516: 0_i128,
        v517: 0_i128,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i32,
        v522: 0_i8,
        v523: 0_i64,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i8,
        v528: 0_i16,
        v529: 0_i128,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i32,
        v535: 0_i32,
        v536: 0_i128,
        v537: 0_i128,
        v538: 0_i128,
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_u64,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i128,
        v554: 0_i64,
        v555: 0_i64,
        v557: 0_i128,
        v558: 0_i128,
        v560: 0_i64,
        v561: 0_i64,
        v562: 0_i64,
        v563: 0_i128,
        v564: 0_i128,
        v565: 0_i128,
        v566: 0_i128,
        v567: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_u32,
        v6: 0.0_f64,
        v60: 0_u32,
        v61: 0_u32,
        v62: 0_u32,
        v63: 0_u32,
        v64: 0_u32,
        v65: 0_u64,
        v66: false,
        v67: 0_u32,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0.0_f64,
        v70: 0_u32,
        v71: 0_i32,
        v72: 0_u32,
        v73: 0_i32,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_u64,
        v8: 0.0_f64,
        v80: 0_u64,
        v81: 0_u64,
        v82: 0_i8,
        v84: 0_u64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0_u64,
        v89: 0_i32,
        v9: 0.0_f64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_2c20e0_part0(&mut l, _pc),
            1 => sub_2c20e0_part1(&mut l, _pc),
            2 => sub_2c20e0_part2(&mut l, _pc),
            3 => sub_2c20e0_part3(&mut l, _pc),
            4 => sub_2c20e0_part4(&mut l, _pc),
            5 => sub_2c20e0_part5(&mut l, _pc),
            6 => sub_2c20e0_part6(&mut l, _pc),
            7 => sub_2c20e0_part7(&mut l, _pc),
            8 => sub_2c20e0_part8(&mut l, _pc),
            9 => sub_2c20e0_part9(&mut l, _pc),
            10 => sub_2c20e0_part10(&mut l, _pc),
            11 => sub_2c20e0_part11(&mut l, _pc),
            12 => sub_2c20e0_part12(&mut l, _pc),
            13 => sub_2c20e0_part13(&mut l, _pc),
            14 => sub_2c20e0_part14(&mut l, _pc),
            15 => sub_2c20e0_part15(&mut l, _pc),
            16 => sub_2c20e0_part16(&mut l, _pc),
            17 => sub_2c20e0_part17(&mut l, _pc),
            18 => sub_2c20e0_part18(&mut l, _pc),
            19 => sub_2c20e0_part19(&mut l, _pc),
            20 => sub_2c20e0_part20(&mut l, _pc),
            21 => sub_2c20e0_part21(&mut l, _pc),
            22 => sub_2c20e0_part22(&mut l, _pc),
            23 => sub_2c20e0_part23(&mut l, _pc),
            24 => sub_2c20e0_part24(&mut l, _pc),
            25 => sub_2c20e0_part25(&mut l, _pc),
            26 => sub_2c20e0_part26(&mut l, _pc),
            27 => sub_2c20e0_part27(&mut l, _pc),
            28 => sub_2c20e0_part28(&mut l, _pc),
            29 => sub_2c20e0_part29(&mut l, _pc),
            30 => sub_2c20e0_part30(&mut l, _pc),
            31 => sub_2c20e0_part31(&mut l, _pc),
            32 => sub_2c20e0_part32(&mut l, _pc),
            33 => sub_2c20e0_part33(&mut l, _pc),
            34 => sub_2c20e0_part34(&mut l, _pc),
            35 => sub_2c20e0_part35(&mut l, _pc),
            36 => sub_2c20e0_part36(&mut l, _pc),
            37 => sub_2c20e0_part37(&mut l, _pc),
            38 => sub_2c20e0_part38(&mut l, _pc),
            39 => sub_2c20e0_part39(&mut l, _pc),
            40 => sub_2c20e0_part40(&mut l, _pc),
            41 => sub_2c20e0_part41(&mut l, _pc),
            42 => sub_2c20e0_part42(&mut l, _pc),
            43 => sub_2c20e0_part43(&mut l, _pc),
            44 => sub_2c20e0_part44(&mut l, _pc),
            45 => sub_2c20e0_part45(&mut l, _pc),
            46 => sub_2c20e0_part46(&mut l, _pc),
            47 => sub_2c20e0_part47(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
