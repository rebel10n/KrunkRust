//! `wasm-bindgen` worker export surface for `worker-3ed3e10c3baf.js`.
//!
//! Keeps state tracking and message dispatch platform-independent so they can
//! be unit tested on native targets, and exposes the four `wasm-bindgen`
//! entrypoints (`is_threaded_build`, `start_worker`, `loop_tick`, `on_message`)
//! on `wasm32-unknown-unknown`.

use std::collections::BTreeMap;

/// Fixed simulation step duration in seconds (60 Hz).
pub const FIXED_STEP_DT_SEC: f64 = 1.0 / 60.0;

/// Default canvas width when `start_worker` omits one.
pub const DEFAULT_WIDTH: u32 = 1280;

/// Default canvas height when `start_worker` omits one.
pub const DEFAULT_HEIGHT: u32 = 720;

/// Default device pixel ratio when `start_worker` omits one.
pub const DEFAULT_DPR: f64 = 1.0;

/// Build version reported by `start_worker`.
pub const BUILD_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Single-threaded WASM build indicator (always `false` here).
pub const THREADED_BUILD: bool = false;

/// Initial configuration parsed from the `start_worker(init)` payload.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkerInit {
    pub width: u32,
    pub height: u32,
    pub dpr: f64,
    pub base_url: Option<String>,
    pub hooks_installed: bool,
}

impl Default for WorkerInit {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            dpr: DEFAULT_DPR,
            base_url: None,
            hooks_installed: false,
        }
    }
}

/// Normalized worker messages dispatched by `on_message`.
#[derive(Debug, Clone, PartialEq)]
pub enum WorkerMessage {
    Resize {
        width: u32,
        height: u32,
        dpr: f64,
    },
    Input {
        kind: String,
        key: Option<String>,
        code: Option<u32>,
        x: f64,
        y: f64,
        buttons: u32,
        down: bool,
    },
    Storage {
        key: String,
        value: Option<String>,
    },
    Visibility {
        hidden: bool,
    },
    Focus {
        focused: bool,
    },
    Pause,
    Resume,
    Shutdown,
    Unknown {
        kind: String,
    },
}

/// Result returned when applying a `WorkerMessage` to `WorkerState`.
#[derive(Debug, Clone, PartialEq)]
pub enum DispatchOutcome {
    Handled,
    Resized { width: u32, height: u32, dpr: f64 },
    StorageUpdated { key: String },
    LifecycleChanged { running: bool, paused: bool },
    Ignored,
}

/// Runtime state held by the single-threaded WASM worker.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkerState {
    pub initialized: bool,
    pub running: bool,
    pub paused: bool,
    pub hidden: bool,
    pub focused: bool,
    pub hooks_installed: bool,
    pub tick_count: u64,
    pub elapsed_sec: f64,
    pub width: u32,
    pub height: u32,
    pub dpr: f64,
    pub base_url: Option<String>,
    pub input_events: u64,
    pub last_input_kind: Option<String>,
    pub last_key: Option<String>,
    pub pointer_x: f64,
    pub pointer_y: f64,
    pub pointer_buttons: u32,
    pub storage: BTreeMap<String, String>,
    pub unknown_messages: u64,
}

impl Default for WorkerState {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkerState {
    pub fn new() -> Self {
        Self {
            initialized: false,
            running: false,
            paused: false,
            hidden: false,
            focused: true,
            hooks_installed: false,
            tick_count: 0,
            elapsed_sec: 0.0,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            dpr: DEFAULT_DPR,
            base_url: None,
            input_events: 0,
            last_input_kind: None,
            last_key: None,
            pointer_x: 0.0,
            pointer_y: 0.0,
            pointer_buttons: 0,
            storage: BTreeMap::new(),
            unknown_messages: 0,
        }
    }

    /// Initialize or re-initialize the worker state from `WorkerInit`.
    pub fn start(&mut self, init: WorkerInit) {
        self.width = sanitize_dimension(init.width, DEFAULT_WIDTH);
        self.height = sanitize_dimension(init.height, DEFAULT_HEIGHT);
        self.dpr = sanitize_dpr(init.dpr);
        self.base_url = init.base_url;
        self.hooks_installed = init.hooks_installed;
        self.initialized = true;
        self.running = true;
        self.paused = false;
        self.hidden = false;
    }

    /// Advance the fixed-step simulation counter by one tick when active.
    pub fn step_tick(&mut self) -> bool {
        if !self.initialized || !self.running || self.paused || self.hidden {
            return false;
        }
        self.tick_count = self.tick_count.saturating_add(1);
        self.elapsed_sec += FIXED_STEP_DT_SEC;
        true
    }

    /// Apply a normalized message without panicking.
    pub fn apply_message(&mut self, msg: WorkerMessage) -> DispatchOutcome {
        match msg {
            WorkerMessage::Resize { width, height, dpr } => {
                self.width = sanitize_dimension(width, self.width);
                self.height = sanitize_dimension(height, self.height);
                self.dpr = sanitize_dpr(dpr);
                DispatchOutcome::Resized {
                    width: self.width,
                    height: self.height,
                    dpr: self.dpr,
                }
            }
            WorkerMessage::Input {
                kind,
                key,
                code: _,
                x,
                y,
                buttons,
                down: _,
            } => {
                self.input_events = self.input_events.saturating_add(1);
                self.last_input_kind = Some(kind);
                if key.is_some() {
                    self.last_key = key;
                }
                if x.is_finite() {
                    self.pointer_x = x;
                }
                if y.is_finite() {
                    self.pointer_y = y;
                }
                self.pointer_buttons = buttons;
                DispatchOutcome::Handled
            }
            WorkerMessage::Storage { key, value } => {
                if key.is_empty() {
                    return DispatchOutcome::Ignored;
                }
                match value {
                    Some(v) => {
                        self.storage.insert(key.clone(), v);
                    }
                    None => {
                        self.storage.remove(&key);
                    }
                }
                DispatchOutcome::StorageUpdated { key }
            }
            WorkerMessage::Visibility { hidden } => {
                self.hidden = hidden;
                DispatchOutcome::LifecycleChanged {
                    running: self.running,
                    paused: self.paused,
                }
            }
            WorkerMessage::Focus { focused } => {
                self.focused = focused;
                DispatchOutcome::Handled
            }
            WorkerMessage::Pause => {
                self.paused = true;
                DispatchOutcome::LifecycleChanged {
                    running: self.running,
                    paused: self.paused,
                }
            }
            WorkerMessage::Resume => {
                if self.initialized && self.running {
                    self.paused = false;
                }
                DispatchOutcome::LifecycleChanged {
                    running: self.running,
                    paused: self.paused,
                }
            }
            WorkerMessage::Shutdown => {
                self.running = false;
                self.paused = true;
                DispatchOutcome::LifecycleChanged {
                    running: self.running,
                    paused: self.paused,
                }
            }
            WorkerMessage::Unknown { kind: _ } => {
                self.unknown_messages = self.unknown_messages.saturating_add(1);
                DispatchOutcome::Ignored
            }
        }
    }
}

fn sanitize_dimension(value: u32, fallback: u32) -> u32 {
    if value == 0 {
        fallback.max(1)
    } else {
        value.min(16_384)
    }
}

fn sanitize_dpr(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value.clamp(0.25, 8.0)
    } else {
        DEFAULT_DPR
    }
}

/// Parse a JSON init payload into `WorkerInit` without panicking.
pub fn parse_init_json(raw: &str) -> WorkerInit {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return WorkerInit::default();
    };
    let width = val
        .get("width")
        .and_then(|v| v.as_u64())
        .map(|v| v.min(u32::MAX as u64) as u32)
        .unwrap_or(DEFAULT_WIDTH);
    let height = val
        .get("height")
        .and_then(|v| v.as_u64())
        .map(|v| v.min(u32::MAX as u64) as u32)
        .unwrap_or(DEFAULT_HEIGHT);
    let dpr = val
        .get("dpr")
        .or_else(|| val.get("devicePixelRatio"))
        .and_then(|v| v.as_f64())
        .unwrap_or(DEFAULT_DPR);
    let base_url = val
        .get("baseUrl")
        .or_else(|| val.get("base_url"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_owned());

    WorkerInit {
        width: sanitize_dimension(width, DEFAULT_WIDTH),
        height: sanitize_dimension(height, DEFAULT_HEIGHT),
        dpr: sanitize_dpr(dpr),
        base_url,
        hooks_installed: false,
    }
}

/// Parse a JSON message payload into `WorkerMessage` without panicking.
pub fn parse_message_json(raw: &str) -> Result<WorkerMessage, String> {
    let val: serde_json::Value = serde_json::from_str(raw).map_err(|err| err.to_string())?;
    let kind = val
        .get("type")
        .or_else(|| val.get("kind"))
        .or_else(|| val.get("cmd"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown");

    let msg = match kind {
        "resize" => WorkerMessage::Resize {
            width: val
                .get("width")
                .and_then(|v| v.as_u64())
                .map(|v| v.min(u32::MAX as u64) as u32)
                .unwrap_or(0),
            height: val
                .get("height")
                .and_then(|v| v.as_u64())
                .map(|v| v.min(u32::MAX as u64) as u32)
                .unwrap_or(0),
            dpr: val
                .get("dpr")
                .or_else(|| val.get("devicePixelRatio"))
                .and_then(|v| v.as_f64())
                .unwrap_or(DEFAULT_DPR),
        },
        "input" | "keydown" | "keyup" | "mousemove" | "mousedown" | "mouseup" | "pointermove"
        | "pointerdown" | "pointerup" => WorkerMessage::Input {
            kind: kind.to_owned(),
            key: val
                .get("key")
                .and_then(|v| v.as_str())
                .map(|s| s.to_owned()),
            code: val
                .get("code")
                .or_else(|| val.get("keyCode"))
                .and_then(|v| v.as_u64())
                .map(|v| v.min(u32::MAX as u64) as u32),
            x: val.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0),
            y: val.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0),
            buttons: val
                .get("buttons")
                .and_then(|v| v.as_u64())
                .map(|v| v.min(u32::MAX as u64) as u32)
                .unwrap_or(0),
            down: val
                .get("down")
                .and_then(|v| v.as_bool())
                .unwrap_or_else(|| kind.ends_with("down")),
        },
        "storage" | "setStorage" | "removeStorage" => WorkerMessage::Storage {
            key: val
                .get("key")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_owned(),
            value: if kind == "removeStorage" {
                None
            } else {
                val.get("value")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_owned())
            },
        },
        "visibility" | "visibilitychange" => WorkerMessage::Visibility {
            hidden: val
                .get("hidden")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
        },
        "focus" => WorkerMessage::Focus { focused: true },
        "blur" => WorkerMessage::Focus { focused: false },
        "pause" => WorkerMessage::Pause,
        "resume" => WorkerMessage::Resume,
        "shutdown" | "stop" | "dispose" => WorkerMessage::Shutdown,
        other => WorkerMessage::Unknown {
            kind: other.to_owned(),
        },
    };
    Ok(msg)
}

#[cfg(target_arch = "wasm32")]
mod wasm_bindings {
    use super::*;
    use js_sys::Reflect;
    use std::cell::RefCell;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        fn log(s: &str);
        #[wasm_bindgen(js_namespace = console)]
        fn warn(s: &str);
    }

    thread_local! {
        static WORKER_STATE: RefCell<WorkerState> = RefCell::new(WorkerState::new());
    }

    fn read_prop(obj: &JsValue, key: &str) -> Option<JsValue> {
        if !obj.is_object() || obj.is_null() {
            return None;
        }
        Reflect::get(obj, &JsValue::from_str(key))
            .ok()
            .filter(|v| !v.is_undefined() && !v.is_null())
    }

    fn read_str(obj: &JsValue, key: &str) -> Option<String> {
        read_prop(obj, key).and_then(|v| v.as_string())
    }

    fn read_u32(obj: &JsValue, key: &str) -> Option<u32> {
        read_prop(obj, key)
            .and_then(|v| v.as_f64())
            .filter(|v| v.is_finite() && *v >= 0.0)
            .map(|v| v.min(u32::MAX as f64) as u32)
    }

    fn read_f64(obj: &JsValue, key: &str) -> Option<f64> {
        read_prop(obj, key)
            .and_then(|v| v.as_f64())
            .filter(|v| v.is_finite())
    }

    fn read_bool(obj: &JsValue, key: &str) -> Option<bool> {
        read_prop(obj, key).and_then(|v| v.as_bool())
    }

    fn parse_js_init(init: &JsValue) -> WorkerInit {
        if let Some(raw) = init.as_string() {
            return parse_init_json(&raw);
        }
        let width = read_u32(init, "width").unwrap_or(DEFAULT_WIDTH);
        let height = read_u32(init, "height").unwrap_or(DEFAULT_HEIGHT);
        let dpr = read_f64(init, "dpr")
            .or_else(|| read_f64(init, "devicePixelRatio"))
            .unwrap_or(DEFAULT_DPR);
        let base_url = read_str(init, "baseUrl").or_else(|| read_str(init, "base_url"));
        WorkerInit {
            width: sanitize_dimension(width, DEFAULT_WIDTH),
            height: sanitize_dimension(height, DEFAULT_HEIGHT),
            dpr: sanitize_dpr(dpr),
            base_url,
            hooks_installed: false,
        }
    }

    fn parse_js_message(msg: &JsValue) -> WorkerMessage {
        if let Some(raw) = msg.as_string() {
            return parse_message_json(&raw).unwrap_or(WorkerMessage::Unknown { kind: raw });
        }
        let kind = read_str(msg, "type")
            .or_else(|| read_str(msg, "kind"))
            .or_else(|| read_str(msg, "cmd"))
            .unwrap_or_else(|| "unknown".to_owned());

        match kind.as_str() {
            "resize" => WorkerMessage::Resize {
                width: read_u32(msg, "width").unwrap_or(0),
                height: read_u32(msg, "height").unwrap_or(0),
                dpr: read_f64(msg, "dpr")
                    .or_else(|| read_f64(msg, "devicePixelRatio"))
                    .unwrap_or(DEFAULT_DPR),
            },
            "input" | "keydown" | "keyup" | "mousemove" | "mousedown" | "mouseup"
            | "pointermove" | "pointerdown" | "pointerup" => {
                let default_down = kind.ends_with("down");
                WorkerMessage::Input {
                    kind,
                    key: read_str(msg, "key"),
                    code: read_u32(msg, "code").or_else(|| read_u32(msg, "keyCode")),
                    x: read_f64(msg, "x").unwrap_or(0.0),
                    y: read_f64(msg, "y").unwrap_or(0.0),
                    buttons: read_u32(msg, "buttons").unwrap_or(0),
                    down: read_bool(msg, "down").unwrap_or(default_down),
                }
            }
            "storage" | "setStorage" | "removeStorage" => WorkerMessage::Storage {
                key: read_str(msg, "key").unwrap_or_default(),
                value: if kind == "removeStorage" {
                    None
                } else {
                    read_str(msg, "value")
                },
            },
            "visibility" | "visibilitychange" => WorkerMessage::Visibility {
                hidden: read_bool(msg, "hidden").unwrap_or(false),
            },
            "focus" => WorkerMessage::Focus { focused: true },
            "blur" => WorkerMessage::Focus { focused: false },
            "pause" => WorkerMessage::Pause,
            "resume" => WorkerMessage::Resume,
            "shutdown" | "stop" | "dispose" => WorkerMessage::Shutdown,
            _ => WorkerMessage::Unknown { kind },
        }
    }

    /// Returns `false` for the single-threaded `wasm32-unknown-unknown` build.
    #[wasm_bindgen]
    pub fn is_threaded_build() -> bool {
        THREADED_BUILD
    }

    /// Initialize worker state and install `window.__krRustHooks` via `kr-patch`.
    #[wasm_bindgen]
    pub fn start_worker(init: JsValue) -> Result<(), JsValue> {
        let mut parsed = parse_js_init(&init);
        match kr_patch::wasm_bridge::install_wasm_bridge() {
            Ok(_) => {
                parsed.hooks_installed = true;
            }
            Err(err) => {
                warn(&format!(
                    "[kr-app] install_wasm_bridge failed: {:?}",
                    err
                ));
                parsed.hooks_installed = false;
            }
        }

        let summary = format!(
            "[kr-app] start_worker v{} threaded={} size={}x{} dpr={} hooks={}",
            BUILD_VERSION,
            THREADED_BUILD,
            parsed.width,
            parsed.height,
            parsed.dpr,
            parsed.hooks_installed
        );
        WORKER_STATE.with(|state| {
            state.borrow_mut().start(parsed);
        });
        log(&summary);
        Ok(())
    }

    /// Advance the fixed-step worker tick state cleanly.
    #[wasm_bindgen]
    pub fn loop_tick() {
        WORKER_STATE.with(|state| {
            state.borrow_mut().step_tick();
        });
    }

    /// Handle input, resize, storage, and lifecycle messages without panicking.
    #[wasm_bindgen]
    pub fn on_message(msg: JsValue) {
        let parsed = parse_js_message(&msg);
        WORKER_STATE.with(|state| {
            let _ = state.borrow_mut().apply_message(parsed);
        });
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm_bindings::{is_threaded_build, loop_tick, on_message, start_worker};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threaded_flag_is_false() {
        assert!(!THREADED_BUILD);
    }

    #[test]
    fn start_and_step_tick_advances_state() {
        let mut state = WorkerState::new();
        assert!(!state.step_tick());

        state.start(WorkerInit {
            width: 1920,
            height: 1080,
            dpr: 2.0,
            base_url: Some("https://rust.krunk.io/".to_owned()),
            hooks_installed: true,
        });

        assert!(state.initialized);
        assert!(state.running);
        assert!(!state.paused);
        assert!(state.hooks_installed);
        assert_eq!(state.width, 1920);
        assert_eq!(state.height, 1080);
        assert_eq!(state.dpr, 2.0);
        assert_eq!(state.base_url.as_deref(), Some("https://rust.krunk.io/"));

        assert!(state.step_tick());
        assert!(state.step_tick());
        assert_eq!(state.tick_count, 2);
        assert!((state.elapsed_sec - 2.0 * FIXED_STEP_DT_SEC).abs() < 1e-12);
    }

    #[test]
    fn dispatch_resize_clamps_invalid_dimensions() {
        let mut state = WorkerState::new();
        state.start(WorkerInit::default());

        let outcome = state.apply_message(WorkerMessage::Resize {
            width: 0,
            height: 99_999,
            dpr: f64::NAN,
        });
        assert_eq!(
            outcome,
            DispatchOutcome::Resized {
                width: DEFAULT_WIDTH,
                height: 16_384,
                dpr: DEFAULT_DPR,
            }
        );
    }

    #[test]
    fn dispatch_input_and_storage_and_lifecycle() {
        let mut state = WorkerState::new();
        state.start(WorkerInit::default());

        let input_res = state.apply_message(WorkerMessage::Input {
            kind: "keydown".to_owned(),
            key: Some("KeyW".to_owned()),
            code: Some(87),
            x: 120.5,
            y: 340.25,
            buttons: 1,
            down: true,
        });
        assert_eq!(input_res, DispatchOutcome::Handled);
        assert_eq!(state.input_events, 1);
        assert_eq!(state.last_key.as_deref(), Some("KeyW"));
        assert_eq!(state.pointer_x, 120.5);
        assert_eq!(state.pointer_y, 340.25);
        assert_eq!(state.pointer_buttons, 1);

        let set_res = state.apply_message(WorkerMessage::Storage {
            key: "sens".to_owned(),
            value: Some("0.5".to_owned()),
        });
        assert_eq!(
            set_res,
            DispatchOutcome::StorageUpdated {
                key: "sens".to_owned(),
            }
        );
        assert_eq!(state.storage.get("sens").map(String::as_str), Some("0.5"));

        let del_res = state.apply_message(WorkerMessage::Storage {
            key: "sens".to_owned(),
            value: None,
        });
        assert_eq!(
            del_res,
            DispatchOutcome::StorageUpdated {
                key: "sens".to_owned(),
            }
        );
        assert!(state.storage.is_empty());

        let _ = state.apply_message(WorkerMessage::Visibility { hidden: true });
        assert!(!state.step_tick());
        let _ = state.apply_message(WorkerMessage::Visibility { hidden: false });
        assert!(state.step_tick());

        let _ = state.apply_message(WorkerMessage::Pause);
        assert!(!state.step_tick());
        let _ = state.apply_message(WorkerMessage::Resume);
        assert!(state.step_tick());

        let _ = state.apply_message(WorkerMessage::Shutdown);
        assert!(!state.running);
        assert!(!state.step_tick());
    }

    #[test]
    fn parse_json_payloads_and_unknown_messages() {
        let init = parse_init_json(r#"{"width":800,"height":600,"dpr":1.5,"baseUrl":"https://rust.krunk.io/"}"#);
        assert_eq!(init.width, 800);
        assert_eq!(init.height, 600);
        assert_eq!(init.dpr, 1.5);
        assert_eq!(init.base_url.as_deref(), Some("https://rust.krunk.io/"));

        let bad_init = parse_init_json("not-json");
        assert_eq!(bad_init, WorkerInit::default());

        let msg = parse_message_json(r#"{"type":"resize","width":1024,"height":768,"dpr":2}"#).unwrap();
        assert_eq!(
            msg,
            WorkerMessage::Resize {
                width: 1024,
                height: 768,
                dpr: 2.0,
            }
        );

        let unknown = parse_message_json(r#"{"type":"custom_ping"}"#).unwrap();
        assert_eq!(
            unknown,
            WorkerMessage::Unknown {
                kind: "custom_ping".to_owned(),
            }
        );

        let mut state = WorkerState::new();
        assert_eq!(state.apply_message(unknown), DispatchOutcome::Ignored);
        assert_eq!(state.unknown_messages, 1);
    }
}
