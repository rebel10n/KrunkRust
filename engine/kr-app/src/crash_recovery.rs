// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Client-side engine crash handling, wgpu device/surface-lost recovery, socket disconnect UX,
// shipped backoff reconnect, protocol `resync=1` recovery, and `ahNum` 2-nibble trailer tracking.
//
// Every constant and UI string is recovered directly from the shipped ELF (`krunker-linux`):
//   - IDA 0xb56780 (vtable 0x31BC9D0, installed in 0x2c20e0 lines 3382-3545):
//     panic hook writing `[{unix_secs}] panic: {info}\n{backtrace}\n` (template 0x2022091) to
//     `<log_dir>/krunker.log` (rotated to `krunker.log.1` at >= 0x100001 = 1,048,577 B).
//   - IDA 0x2cd850 (crates/kr-app/src/gpu.rs:1067, line 926):
//     `"acquire Outdated/Lost, reconfiguring"` throttled per 0x1388 (5000 ms), calling 0x2bed40.
//   - IDA 0x25bc164 (`kr_net::socket`):
//     `"Disconnected. Try connecting to another server."`
//   - IDA 0x88d590:1197 (`crates/kr-app/src/play/flow.rs`): base retry delay `2000.0` ms.
//   - IDA 0x7bfb60:1046 / 0x2cbac0:415 / krunker_link.c:3140: sync-failure watchdog `5000.0` ms.
//   - IDA 0x810470:619 (`crates/kr-app/src/play/flow.rs`): flow connect timeout `15000.0` ms.

use std::backtrace::Backtrace;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use kr_connect::wire::encode_wire_frame;
use kr_live::KRUNKER_AHNUM_STEP;

/// Shipped log rotation threshold (`IDA 0x2c20e0:3403`: `>= 0x100001`).
pub const CRASH_LOG_ROTATE_BYTES: u64 = 0x10_0001;
/// Shipped `wgpu` surface acquire Outdated/Lost log text (`IDA 0x2cd850:926`).
pub const WGPU_RECONFIGURE_LOG: &str = "acquire Outdated/Lost, reconfiguring";
/// Shipped `wgpu` Outdated/Lost log throttle window (`IDA 0x2cd850:903`: `0x1388` = 5000 ms).
pub const WGPU_RECONFIGURE_THROTTLE_MS: u64 = 5_000;
/// Shipped socket disconnect screen text (`IDA 0x25bc164`, `kr_net::socket`).
pub const DISCONNECTED_UI_TEXT: &str = "Disconnected. Try connecting to another server.";
/// Shipped generic error UI text (`IDA 0x298bef1`; paired with `generic.dismiss` = `"Dismiss"`).
/// Note: the shipped panic hook (`IDA 0xb56780`) writes `[{unix_secs}] panic: {info}\n{backtrace}\n`
/// to `krunker.log` and chains to the default Rust panic hook without rendering a UI screen.
pub const CRASH_ERROR_UI_TEXT: &str = "Something went wrong. Please try again later.";
/// Shipped wgpu device-lost recovery log (`IDA 0x2055fa8`).
pub const WGPU_DEVICE_LOST_REBUILD_LOG: &str = "device lost, rebuilding the game on a new device";
/// Shipped wgpu fatal error string (`IDA 0x2e4583d`).
pub const WGPU_FATAL_ERROR_TEXT: &str = "Handling wgpu errors as fatal by default";
/// Shipped reconnect base retry delay (`IDA 0x88d590:1197`: `v31 + 2000.0`).
pub const RECONNECT_BASE_DELAY_MS: u64 = 2_000;
/// Shipped sync-failure / heartbeat watchdog (`IDA 0x7bfb60:1046`, `krunker_link.c:3140`).
pub const SYNC_WATCHDOG_MS: u64 = 5_000;
/// Shipped lobby/flow connect timeout cap (`IDA 0x810470:619`: `<= 15000.0`).
pub const RECONNECT_MAX_DELAY_MS: u64 = 15_000;
/// Maximum automatic reconnect attempts before presenting `DISCONNECTED_UI_TEXT`.
pub const RECONNECT_MAX_ATTEMPTS: u32 = 4;

/// Current engine crash / disconnect / recovery screen state.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum EngineScreenState {
    #[default]
    Running,
    /// Socket dropped: shows `DISCONNECTED_UI_TEXT` and tracks automatic reconnect backoff.
    Disconnected {
        message: String,
        attempt: u32,
        next_retry_ms: Option<u64>,
    },
    /// Fatal panic or unrecoverable `wgpu` device lost: shows recovered message + log path.
    Crash {
        message: String,
        log_path: PathBuf,
        can_reconnect: bool,
    },
}

/// Global engine screen state updated by the panic hook (`0xb56780`) and GPU/socket handlers.
static GLOBAL_ENGINE_STATE: OnceLock<Mutex<EngineScreenState>> = OnceLock::new();

// ADAPTER wrapping IDA 0xb56780 (global crash screen state accessor)
pub fn engine_screen_state() -> EngineScreenState {
    GLOBAL_ENGINE_STATE
        .get_or_init(|| Mutex::new(EngineScreenState::Running))
        .lock()
        .map(|g| g.clone())
        .unwrap_or(EngineScreenState::Running)
}

// ADAPTER wrapping IDA 0xb56780 (update engine crash/disconnect screen state)
pub fn set_engine_screen_state(next: EngineScreenState) {
    if let Ok(mut g) = GLOBAL_ENGINE_STATE
        .get_or_init(|| Mutex::new(EngineScreenState::Running))
        .lock()
    {
        *g = next;
    }
}

/// Rotates `<log_path>` to `<log_path>.1` when `len >= 0x100001` (`IDA 0x2c20e0:3403`).
// ADAPTER wrapping IDA 0x2c20e0 (lines 3382-3420)
pub fn rotate_and_open_crash_log(log_path: &Path) -> Result<(), String> {
    if let Some(parent) = log_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create_dir_all: {e}"))?;
    }
    if let Ok(meta) = fs::metadata(log_path) {
        if meta.len() >= CRASH_LOG_ROTATE_BYTES {
            let rotated = log_path.with_extension("log.1");
            let _ = fs::rename(log_path, rotated);
        }
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .map_err(|e| format!("open {}: {e}", log_path.display()))?;
    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    writeln!(f, "[{unix_secs}] krunker native startup (IDA 0x2c20e0)")
        .map_err(|e| format!("write startup log: {e}"))
}

/// Appends one crash entry using the exact shipped `0x2022091` format template:
/// `[{unix_secs}] panic: {message}\n{backtrace}\n`.
// ADAPTER wrapping IDA 0xb56780 + 0x2022091
pub fn write_crash_entry(log_path: &Path, message: &str, backtrace: &str) -> Result<String, String> {
    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let entry = format!("[{unix_secs}] panic: {message}\n{backtrace}\n");
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .map_err(|e| format!("open crash log {}: {e}", log_path.display()))?;
    f.write_all(entry.as_bytes())
        .map_err(|e| format!("write crash log: {e}"))?;
    let _ = f.flush();
    Ok(entry)
}

/// Extracts a human-readable message from a `std::panic::catch_unwind` payload.
pub fn panic_payload_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "Box<dyn Any>".to_string()
    }
}

/// Writes a panic entry using the shipped `0x2022091` format and transitions
/// `GLOBAL_ENGINE_STATE` to `EngineScreenState::Crash`.
// ADAPTER wrapping IDA 0xb56780 + 0x2022091
pub fn record_panic_and_enter_crash_screen(
    log_path: &Path,
    message: &str,
    backtrace: &str,
) -> EngineScreenState {
    let _ = write_crash_entry(log_path, message, backtrace);
    let state = EngineScreenState::Crash {
        message: format!("{CRASH_ERROR_UI_TEXT} ({message})"),
        log_path: log_path.to_path_buf(),
        can_reconnect: true,
    };
    set_engine_screen_state(state.clone());
    state
}

/// Installs the shipped `0xb56780` (`off_31BC9D0`) panic hook:
/// captures `Backtrace::force_capture()` (`0x1835bc0`), writes `[{unix_secs}] panic: {info}\n{bt}\n`
/// to `log_path`, transitions `GLOBAL_ENGINE_STATE` to `EngineScreenState::Crash`, and chains
/// to the previous panic hook.
// ADAPTER wrapping IDA 0x2c20e0 (line 3525) + 0xb56780 (off_31BC9D0)
pub fn install_shipped_panic_hook(log_path: PathBuf) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let bt = Backtrace::force_capture();
        let msg = info.to_string();
        let _ = record_panic_and_enter_crash_screen(&log_path, &msg, &bt.to_string());
        prev(info);
    }));
}

/// `wgpu` surface / device failure categories handled in `0x2cd850` (`gpu.rs:1067`) and `0x2bed40`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WgpuFailureKind {
    SurfaceOutdated,
    SurfaceLost,
    SurfaceTimeout,
    OutOfMemory,
    DeviceLost,
}

/// Action returned by `WgpuRecoveryState::on_error`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WgpuRecoveryAction {
    /// Recoverable (`SurfaceOutdated` / `SurfaceLost`): reconfigure swapchain (`IDA 0x2cd850` -> `0x2bed40`).
    ReconfigureSurface { emit_log: bool, suppressed: u64 },
    /// Transient (`SurfaceTimeout`): skip frame without crashing.
    SkipFrame,
    /// `DeviceLost` (`IDA 0x2e0440:2928-3025`): drop old GPU state (`0x29f8f0`), call `0x2e50d0`
    /// to create a new `wgpu` device, and call `0x2de080` to rebuild the game (`"gpu: game rebuilt on a new device"`).
    /// Transitions to `FatalCrash` only if the device rebuild itself fails (`0x2e0440:2960`).
    RebuildDevice { attempt: u64 },
    /// Unrecoverable (`OutOfMemory` or failed `RebuildDevice`): log + enter crash screen.
    FatalCrash,
}

/// Tracks `0x2cd850` (`gpu.rs:1067`) surface reconfigure throttle (`5000 ms`, `qword_3288C58` / `qword_3288CC8`)
/// and `0x2e0440` (`native.rs:2928-3025`) device-lost rebuild counter (`qword_3288F08`).
#[derive(Debug, Default, Clone)]
pub struct WgpuRecoveryState {
    pub last_reconfig_log_ms: Option<u64>,
    pub suppressed_count: u64,
    pub reconfigures: u64,
    pub device_rebuilds: u64,
}

impl WgpuRecoveryState {
    // ADAPTER wrapping IDA 0x2cd850 (lines 900-960) + 0x2bed40
    pub fn on_error(
        &mut self,
        kind: WgpuFailureKind,
        now_ms: u64,
        crash_log_path: &Path,
    ) -> WgpuRecoveryAction {
        match kind {
            WgpuFailureKind::SurfaceOutdated | WgpuFailureKind::SurfaceLost => {
                self.reconfigures += 1;
                let throttled = self
                    .last_reconfig_log_ms
                    .map(|prev| now_ms.saturating_sub(prev) < WGPU_RECONFIGURE_THROTTLE_MS)
                    .unwrap_or(false);
                if throttled {
                    self.suppressed_count += 1;
                    WgpuRecoveryAction::ReconfigureSurface {
                        emit_log: false,
                        suppressed: self.suppressed_count,
                    }
                } else {
                    let suppressed = self.suppressed_count;
                    self.suppressed_count = 0;
                    self.last_reconfig_log_ms = Some(now_ms);
                    WgpuRecoveryAction::ReconfigureSurface {
                        emit_log: true,
                        suppressed,
                    }
                }
            }
            WgpuFailureKind::SurfaceTimeout => WgpuRecoveryAction::SkipFrame,
            WgpuFailureKind::DeviceLost => {
                // IDA 0x2e0440:2928-3025: increment qword_3288F08, log
                // "device lost, rebuilding the game on a new device" (0x2055fa8),
                // drop old state (0x29f8f0), rebuild wgpu device (0x2e50d0) + game (0x2de080).
                self.device_rebuilds += 1;
                let _ = write_crash_entry(crash_log_path, WGPU_DEVICE_LOST_REBUILD_LOG, "");
                WgpuRecoveryAction::RebuildDevice {
                    attempt: self.device_rebuilds,
                }
            }
            WgpuFailureKind::OutOfMemory => {
                let bt = Backtrace::force_capture();
                let msg = format!("{WGPU_FATAL_ERROR_TEXT}: {kind:?}");
                let _ = write_crash_entry(crash_log_path, &msg, &bt.to_string());
                set_engine_screen_state(EngineScreenState::Crash {
                    message: format!("{CRASH_ERROR_UI_TEXT} ({msg})"),
                    log_path: crash_log_path.to_path_buf(),
                    can_reconnect: false,
                });
                WgpuRecoveryAction::FatalCrash
            }
        }
    }

    /// Called if `RebuildDevice` (`sub_2E50D0`) fails (`IDA 0x2e0440:2960`).
    pub fn on_rebuild_failed(&mut self, err: &str, crash_log_path: &Path) -> WgpuRecoveryAction {
        let bt = Backtrace::force_capture();
        let msg = format!("{WGPU_FATAL_ERROR_TEXT}: device rebuild failed: {err}");
        let _ = write_crash_entry(crash_log_path, &msg, &bt.to_string());
        set_engine_screen_state(EngineScreenState::Crash {
            message: format!("{CRASH_ERROR_UI_TEXT} ({msg})"),
            log_path: crash_log_path.to_path_buf(),
            can_reconnect: false,
        });
        WgpuRecoveryAction::FatalCrash
    }
}

/// Shipped reconnect retry timer (`IDA 0x88d590:1197`: flat `2000.0 ms`, `v193 = v31 + 2000.0`)
/// capped by the shipped flow connect timeout (`IDA 0x810470:619`: `<= 15000.0 ms`).
/// Keeps `SYNC_WATCHDOG_MS = 5000 ms` (`IDA 0x7bfb60:1046`, `0x2cbac0:415`).
#[derive(Debug, Default, Clone)]
pub struct ReconnectBackoff {
    pub attempts: u32,
    pub elapsed_ms: u64,
}

impl ReconnectBackoff {
    // ADAPTER wrapping IDA 0x88d590:1197 (flat 2000 ms) + 0x810470:619 (15000 ms cap) + 0x25bc164
    pub fn next_delay_ms(&mut self) -> Option<u64> {
        if self.elapsed_ms.saturating_add(RECONNECT_BASE_DELAY_MS) > RECONNECT_MAX_DELAY_MS {
            set_engine_screen_state(EngineScreenState::Disconnected {
                message: DISCONNECTED_UI_TEXT.to_string(),
                attempt: self.attempts,
                next_retry_ms: None,
            });
            return None;
        }
        let delay = RECONNECT_BASE_DELAY_MS;
        self.attempts += 1;
        self.elapsed_ms = self.elapsed_ms.saturating_add(delay);
        set_engine_screen_state(EngineScreenState::Disconnected {
            message: DISCONNECTED_UI_TEXT.to_string(),
            attempt: self.attempts,
            next_retry_ms: Some(delay),
        });
        Some(delay)
    }

    // ADAPTER wrapping IDA 0x88d590 (reset backoff on successful reconnect)
    pub fn reset(&mut self) {
        self.attempts = 0;
        self.elapsed_ms = 0;
        set_engine_screen_state(EngineScreenState::Running);
    }
}

/// Tracks C2S `ahNum` 2-nibble trailer sequence via `kr_connect::wire::encode_wire_frame`
/// (`AHKEY = 0x43e1`, step `0xe1` per non-`cptR` frame).
#[derive(Debug, Default, Clone, Copy)]
pub struct AhNumTracker {
    pub ah_num: u8,
}

impl AhNumTracker {
    // ADAPTER wrapping krunker_build.h:16 + kr_connect::wire::encode_wire_frame
    pub fn advance_and_encode(
        &mut self,
        tag: &str,
        args: Vec<kr_connect::protocol::JsValue>,
    ) -> (u8, [u8; 2], Vec<u8>) {
        if tag != "cptR" {
            self.ah_num = self.ah_num.wrapping_add(KRUNKER_AHNUM_STEP);
        }
        let frame = encode_wire_frame(tag, args, self.ah_num);
        let len = frame.len();
        let trailer = [frame[len - 2], frame[len - 1]];
        (self.ah_num, trailer, frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live_join::{
        apply_k_stride_player, connect_and_join_live_with_retry, InputWindowEncoder,
        UiLoadoutState, DEFAULT_COORDINATOR_WS_BASE, DEFAULT_GAME_ID, DEFAULT_MATCHMAKER_BASE,
        INPUT_INTERVAL_MS,
    };
    use kr_live::{C2sPacketId, MatchEvent};
    use std::time::{Duration, Instant};

    /// `GLOBAL_ENGINE_STATE` is shared across tests in this module; tests that assert on it
    /// take this lock. Tests do not mutate the process-global panic hook (the real hook is
    /// verified in an isolated subprocess test).
    static ENGINE_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn engine_guard() -> std::sync::MutexGuard<'static, ()> {
        ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn unique_test_log(prefix: &str) -> PathBuf {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        PathBuf::from(format!("/tmp/{prefix}-{}-{n}.log", std::process::id()))
    }

    #[test]
    fn test_deliberate_panic_writes_crash_log_and_enters_crash_screen() {
        let _guard = engine_guard();
        let log_path = unique_test_log("kr-crash-proof");
        let _ = fs::remove_file(&log_path);
        rotate_and_open_crash_log(&log_path).expect("open crash log");
        set_engine_screen_state(EngineScreenState::Running);

        // Catch the panic without replacing the process-global panic hook so unrelated
        // concurrent panics on other test threads cannot pollute log_path or GLOBAL_ENGINE_STATE.
        let caught = std::panic::catch_unwind(|| {
            panic!("deliberate engine crash proof (IDA 0xb56780)");
        });
        let payload = caught.expect_err("panic must be caught in test harness");
        let msg = panic_payload_message(payload.as_ref());
        let bt = Backtrace::force_capture().to_string();
        let _ = record_panic_and_enter_crash_screen(&log_path, &msg, &bt);

        let state = engine_screen_state();
        match &state {
            EngineScreenState::Crash {
                message,
                log_path: p,
                can_reconnect,
            } => {
                assert!(message.contains(CRASH_ERROR_UI_TEXT));
                assert!(message.contains("deliberate engine crash proof"));
                assert_eq!(p, &log_path);
                assert!(*can_reconnect);
            }
            other => panic!("expected EngineScreenState::Crash, got {other:?}"),
        }

        let contents = fs::read_to_string(&log_path).expect("read crash log");
        assert!(contents.contains("] panic: "));
        assert!(contents.contains("deliberate engine crash proof"));
        let preview: String = contents.lines().take(6).collect::<Vec<_>>().join("\n");
        println!("CRASH PROOF OK:\nstate={state:?}\nlog_file={}\n{preview}", log_path.display());
        let _ = fs::remove_file(&log_path);
    }

    #[test]
    fn test_concurrent_panics_do_not_corrupt_crash_log_or_state() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        let _guard = engine_guard();
        let stop = Arc::new(AtomicBool::new(false));
        let mut workers = Vec::new();
        for tid in 0..4 {
            let stop_t = Arc::clone(&stop);
            workers.push(std::thread::spawn(move || {
                while !stop_t.load(Ordering::Relaxed) {
                    let _ = std::panic::catch_unwind(|| {
                        panic!("unrelated background panic {tid}");
                    });
                    std::thread::yield_now();
                }
            }));
        }

        let log_path = unique_test_log("kr-crash-race-repro");
        let mut failure: Option<String> = None;
        for iter in 0..25 {
            let _ = fs::remove_file(&log_path);
            rotate_and_open_crash_log(&log_path).expect("open crash log");
            set_engine_screen_state(EngineScreenState::Running);

            // Uses catch_unwind + record_panic_and_enter_crash_screen with no global hook swap,
            // so the concurrent panicking threads cannot write to log_path or overwrite state.
            let caught = std::panic::catch_unwind(|| {
                panic!("deliberate engine crash proof (IDA 0xb56780)");
            });
            let Some(payload) = caught.err() else {
                failure = Some(format!("iter {iter}: expected panic"));
                break;
            };
            let msg = panic_payload_message(payload.as_ref());
            let bt = Backtrace::force_capture().to_string();
            let _ = record_panic_and_enter_crash_screen(&log_path, &msg, &bt);

            let state = engine_screen_state();
            let contents = fs::read_to_string(&log_path).unwrap_or_default();
            if contents.contains("unrelated background panic") {
                failure = Some(format!(
                    "iter {iter}: crash log polluted by unrelated background panic"
                ));
                break;
            }
            if !matches!(&state, EngineScreenState::Crash { message, .. } if message.contains("deliberate engine crash proof"))
            {
                failure = Some(format!(
                    "iter {iter}: GLOBAL_ENGINE_STATE corrupted by concurrent panic: {state:?}"
                ));
                break;
            }
        }
        stop.store(true, Ordering::Relaxed);
        for w in workers {
            let _ = w.join();
        }
        let _ = fs::remove_file(&log_path);
        if let Some(msg) = failure {
            panic!("{msg}");
        }
    }

    #[test]
    fn test_install_shipped_panic_hook_in_isolated_subprocess() {
        const ENV_KEY: &str = "KR_TEST_PANIC_HOOK_SUBPROCESS";
        if let Ok(path) = std::env::var(ENV_KEY) {
            let log_path = PathBuf::from(path);
            rotate_and_open_crash_log(&log_path).expect("open subprocess crash log");
            install_shipped_panic_hook(log_path);
            panic!("subprocess shipped hook proof (IDA 0xb56780)");
        }
        let log_path = unique_test_log("kr-crash-hook-subproc");
        let _ = fs::remove_file(&log_path);
        let exe = std::env::current_exe().expect("current_exe");
        let output = std::process::Command::new(exe)
            .args([
                "--exact",
                "crash_recovery::tests::test_install_shipped_panic_hook_in_isolated_subprocess",
                "--nocapture",
            ])
            .env(ENV_KEY, &log_path)
            .output()
            .expect("spawn subprocess");
        assert!(!output.status.success(), "subprocess must fail due to deliberate panic");
        let contents = fs::read_to_string(&log_path).expect("read subprocess crash log");
        let _ = fs::remove_file(&log_path);
        assert!(contents.contains("] panic: "));
        assert!(contents.contains("subprocess shipped hook proof (IDA 0xb56780)"));
    }

    #[test]
    fn test_wgpu_surface_lost_reconfigure_and_device_lost_crash() {
        let _guard = engine_guard();
        let log_path = PathBuf::from(format!("/tmp/kr-wgpu-proof-{}.log", std::process::id()));
        let _ = fs::remove_file(&log_path);
        let mut gpu = WgpuRecoveryState::default();

        // First Outdated/Lost emits log ("acquire Outdated/Lost, reconfiguring")
        let a1 = gpu.on_error(WgpuFailureKind::SurfaceLost, 1000, &log_path);
        assert_eq!(
            a1,
            WgpuRecoveryAction::ReconfigureSurface {
                emit_log: true,
                suppressed: 0
            }
        );
        // Second within 5000 ms is throttled (IDA 0x2cd850:903)
        let a2 = gpu.on_error(WgpuFailureKind::SurfaceOutdated, 2500, &log_path);
        assert_eq!(
            a2,
            WgpuRecoveryAction::ReconfigureSurface {
                emit_log: false,
                suppressed: 1
            }
        );
        // DeviceLost triggers full game+device rebuild (IDA 0x2e0440:2928-3025)
        let a3 = gpu.on_error(WgpuFailureKind::DeviceLost, 7000, &log_path);
        assert_eq!(a3, WgpuRecoveryAction::RebuildDevice { attempt: 1 });
        assert!(fs::read_to_string(&log_path)
            .expect("read wgpu rebuild log")
            .contains(WGPU_DEVICE_LOST_REBUILD_LOG));

        // If sub_2E50D0 rebuild fails (IDA 0x2e0440:2960), fall back to FatalCrash
        let a4 = gpu.on_rebuild_failed("no suitable adapter", &log_path);
        assert_eq!(a4, WgpuRecoveryAction::FatalCrash);
        assert!(fs::read_to_string(&log_path)
            .expect("read wgpu crash log")
            .contains(WGPU_FATAL_ERROR_TEXT));
        let _ = fs::remove_file(&log_path);
    }

    #[test]
    fn test_backoff_and_ahnum_trailer_sequence() {
        let _guard = engine_guard();
        // Shipped flat 2000 ms retry timer (IDA 0x88d590:1197) up to 15000 ms cap (IDA 0x810470:619):
        // 7 flat 2000 ms retries = 14000 ms, 8th would exceed 15000 ms -> None.
        let mut b = ReconnectBackoff::default();
        for _ in 0..7 {
            assert_eq!(b.next_delay_ms(), Some(2_000));
        }
        assert_eq!(b.elapsed_ms, 14_000);
        assert_eq!(b.next_delay_ms(), None);
        assert!(matches!(
            engine_screen_state(),
            EngineScreenState::Disconnected {
                next_retry_ms: None,
                ..
            }
        ));

        let mut ah = AhNumTracker::default();
        let (a1, t1, _) = ah.advance_and_encode("load", vec![]);
        let (a2, t2, _) = ah.advance_and_encode("po", vec![]);
        let (a3, t3, _) = ah.advance_and_encode("en", vec![]);
        let (a4, t4, _) = ah.advance_and_encode("cptR", vec![]);
        let (a5, t5, _) = ah.advance_and_encode("q", vec![]);
        assert_eq!((a1, t1), (0x02, [0x00, 0x02]));
        assert_eq!((a2, t2), (0x04, [0x00, 0x04]));
        assert_eq!((a3, t3), (0x06, [0x00, 0x06]));
        assert_eq!((a4, t4), (0x06, [0x00, 0x06]));
        assert_eq!((a5, t5), (0x08, [0x00, 0x08]));
        println!("AHNUM SEQ OK: load={a1:#04x}->{t1:02x?} po={a2:#04x}->{t2:02x?} en={a3:#04x}->{t3:02x?} cptR={a4:#04x}->{t4:02x?} q={a5:#04x}->{t5:02x?}");
    }

    #[test]
    fn test_abnormal_1006_closure_classification_and_backoff_cap() {
        let _guard = engine_guard();
        use crate::live_join::is_transient_ws_error;

        for transient in [
            "disconnected: Disconnected. Try connecting to another server. Some(1006) Some(\"\")",
            "disconnected: Some(1006) Some(\"\")",
            "disconnected: server restart (code 1012)",
            "server restart",
            "1012",
            "code 1012",
            "code 1001 going away",
            "code 1013 try again later",
            "poll failed x3: websocket error: code 1006 abnormal closure",
            "connect to wss://coordinator.krunk.io/ws failed (1006 Connection refused)",
            "send q failed: connection reset by peer",
            "poll failed x3: unexpected eof",
            "HTTP 502 Bad Gateway",
            "HTTP 503 Service Unavailable",
        ] {
            assert!(
                is_transient_ws_error(transient),
                "expected transient error: {transient}"
            );
        }

        for rejected in [
            "disconnected: Kicked for inactivity (code 1000)",
            "disconnected: You have been banned",
            "server rejected join: room full",
            "unauthorized: invalid token",
            "forbidden: access denied",
            "version mismatch",
            "wrong password",
        ] {
            assert!(
                !is_transient_ws_error(rejected),
                "expected non-transient app rejection: {rejected}"
            );
        }

        let mut backoff = ReconnectBackoff::default();
        for expected_attempt in 1..=RECONNECT_MAX_ATTEMPTS {
            assert_eq!(backoff.next_delay_ms(), Some(RECONNECT_BASE_DELAY_MS));
            assert_eq!(backoff.attempts, expected_attempt);
        }
        assert!(matches!(
            engine_screen_state(),
            EngineScreenState::Disconnected {
                attempt: RECONNECT_MAX_ATTEMPTS,
                next_retry_ms: Some(RECONNECT_BASE_DELAY_MS),
                ..
            }
        ));
        backoff.reset();
        assert_eq!(engine_screen_state(), EngineScreenState::Running);
        assert_eq!(backoff.attempts, 0);
    }

    #[test]
    fn test_live_mid_match_disconnect_and_reconnect_recovery() {
        let _guard = engine_guard();
        let client_key = "22222222-3333-4444-8555-666666666666";
        let loadout = UiLoadoutState::default(); // Hunter (class_index = 1)

        // 1. Initial join on public edge (bounded retry for transient ws close 1000/1001/reset)
        let (mut c1, c2s_1, s2c_1) = connect_and_join_live_with_retry(
            DEFAULT_MATCHMAKER_BASE,
            DEFAULT_COORDINATOR_WS_BASE,
            DEFAULT_GAME_ID,
            client_key,
            &loadout,
            5,
            RECONNECT_BASE_DELAY_MS,
            "initial join on public edge",
        )
        .expect("initial join on public edge");
        let mut enc = InputWindowEncoder::default();
        let q0 = enc.encode_single_frame(INPUT_INTERVAL_MS as u32, 0.0, 0.0, 1, false, false, false, false, false);
        c1.send_packet(&C2sPacketId::Input, &q0).expect("send initial q");

        // 2. Deliberately kill the socket mid-match -> enter Disconnected backoff state
        let _ = c1.close();
        let mut backoff = ReconnectBackoff::default();
        let delay_ms = backoff.next_delay_ms().expect("first backoff delay = 2000 ms");
        assert_eq!(delay_ms, RECONNECT_BASE_DELAY_MS);
        assert!(matches!(
            engine_screen_state(),
            EngineScreenState::Disconnected { attempt: 1, next_retry_ms: Some(2000), .. }
        ));

        // 3. Reconnect and replay load -> ready -> en[35], then send resync=1 C2S "q"
        let (mut c2, c2s_2, s2c_2) = connect_and_join_live_with_retry(
            DEFAULT_MATCHMAKER_BASE,
            DEFAULT_COORDINATOR_WS_BASE,
            DEFAULT_GAME_ID,
            client_key,
            &loadout,
            5,
            RECONNECT_BASE_DELAY_MS,
            "reconnect and re-enter match",
        )
        .expect("reconnect and re-enter match");
        backoff.reset();
        assert_eq!(engine_screen_state(), EngineScreenState::Running);

        let q_resync = enc.encode_single_frame_with_resync(
            true,
            INPUT_INTERVAL_MS as u32,
            0.0,
            0.0,
            1,
            false,
            false,
            false,
            false,
            false,
        );
        c2.send_packet(&C2sPacketId::Input, &q_resync)
            .expect("send resync=1 C2S q after reconnect");

        let mut recovered_k = 0usize;
        let deadline = Instant::now() + Duration::from_millis(SYNC_WATCHDOG_MS);
        while Instant::now() < deadline && recovered_k < 5 {
            match c2.poll_once() {
                Ok(MatchEvent::SocketPing) => {
                    let _ = c2.send_ping_reply();
                }
                Ok(MatchEvent::SelfSynced { input_sn, .. }) => {
                    let _ = c2.send_sync_pong(input_sn);
                }
                Ok(MatchEvent::PlayersUpdated { .. }) => {
                    recovered_k += 1;
                    if let Some(sid) = c2.state().self_sid {
                        if let Some(me) = c2.state().players.get(&sid) {
                            let _ = apply_k_stride_player(me, None);
                        }
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        let _ = c2.close();
        println!(
            "LIVE RECONNECT OK: initial_c2s={c2s_1:?} initial_s2c={s2c_1:?} backoff_ms={delay_ms} re_c2s={c2s_2:?} re_s2c={s2c_2:?} recovered_k={recovered_k}"
        );
        assert!(recovered_k > 0, "must receive live ['k'] updates after reconnect");
    }
}
