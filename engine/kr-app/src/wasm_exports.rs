//! `wasm-bindgen` worker export surface for `worker-3ed3e10c3baf.js`.
//!
//! Keeps state tracking and message dispatch platform-independent so they can
//! be unit tested on native targets, and exposes the four `wasm-bindgen`
//! entrypoints (`is_threaded_build`, `start_worker`, `loop_tick`, `on_message`)
//! on `wasm32-unknown-unknown`.

use std::collections::{BTreeMap, VecDeque};

/// Fixed simulation step duration in seconds (60 Hz).
pub const FIXED_STEP_DT_SEC: f64 = 1.0 / 60.0;

/// Minimum allowed frame delta passed into `step_tick_dt` (seconds).
pub const MIN_DT_SEC: f64 = 0.001;

/// Maximum allowed frame delta passed into `step_tick_dt` (seconds).
pub const MAX_DT_SEC: f64 = 0.033;

/// Default canvas width when `start_worker` omits one.
pub const DEFAULT_WIDTH: u32 = 1280;

/// Default canvas height when `start_worker` omits one.
pub const DEFAULT_HEIGHT: u32 = 720;

/// Default device pixel ratio when `start_worker` omits one.
pub const DEFAULT_DPR: f64 = 1.0;

/// LocalStorage key used by Krunker for canvas resolution scaling.
pub const RESOLUTION_SETTING_KEY: &str = "kro_setngss_resolution";

/// Minimum canvas resolution scale multiplier.
pub const MIN_RESOLUTION_SCALE: f64 = 0.25;

/// Maximum canvas resolution scale multiplier.
pub const MAX_RESOLUTION_SCALE: f64 = 2.0;

/// Default canvas resolution scale multiplier when unset or invalid.
pub const DEFAULT_RESOLUTION_SCALE: f64 = 1.0;

/// Maximum queued worker messages retained before dropping the oldest entry.
pub const MAX_PENDING_MESSAGES: usize = 256;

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
    Init(WorkerInit),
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
    Kick {
        reason: Option<String>,
    },
    Shutdown,
    Unknown {
        kind: String,
    },
}

/// Result returned when applying a `WorkerMessage` to `WorkerState`.
#[derive(Debug, Clone, PartialEq)]
pub enum DispatchOutcome {
    Handled,
    Initialized { width: u32, height: u32, dpr: f64 },
    Resized { width: u32, height: u32, dpr: f64 },
    StorageUpdated { key: String },
    LifecycleChanged { running: bool, paused: bool },
    Kicked { reason: Option<String> },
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
    pub frame_count: u64,
    pub last_dt_sec: f64,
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
    pub kick_count: u64,
    pub last_kick_reason: Option<String>,
    pub pending_messages: VecDeque<WorkerMessage>,
    pub dropped_messages: u64,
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
            frame_count: 0,
            last_dt_sec: 0.0,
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
            kick_count: 0,
            last_kick_reason: None,
            pending_messages: VecDeque::new(),
            dropped_messages: 0,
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
        self.last_kick_reason = None;
    }

    /// Query `kro_setngss_resolution` from worker storage as a clamped canvas scale factor.
    pub fn resolution_scale(&self) -> f64 {
        resolve_canvas_scale(&self.storage)
    }

    /// Compute scaled canvas backing dimensions from `width`, `height`, `dpr`, and `kro_setngss_resolution`.
    pub fn scaled_canvas_size(&self) -> (u32, u32) {
        scaled_canvas_size(self.width, self.height, self.dpr, self.resolution_scale())
    }

    /// Push a message into the bounded FIFO worker queue.
    /// Drops the oldest entry when the queue reaches `MAX_PENDING_MESSAGES`.
    pub fn enqueue_message(&mut self, msg: WorkerMessage) {
        if self.pending_messages.len() >= MAX_PENDING_MESSAGES {
            self.pending_messages.pop_front();
            self.dropped_messages = self.dropped_messages.saturating_add(1);
        }
        self.pending_messages.push_back(msg);
    }

    /// Drain all queued messages in FIFO order, applying each without panicking.
    pub fn drain_messages(&mut self) -> Vec<DispatchOutcome> {
        let mut outcomes = Vec::with_capacity(self.pending_messages.len());
        while let Some(msg) = self.pending_messages.pop_front() {
            outcomes.push(self.apply_message(msg));
        }
        outcomes
    }

    /// Advance the fixed-step simulation and frame counters by one tick when active.
    pub fn step_tick(&mut self) -> bool {
        self.step_tick_dt(FIXED_STEP_DT_SEC)
    }

    /// Drain queued messages and advance tick/frame counters using a clamped delta (`0.001..=0.033`).
    pub fn step_tick_dt(&mut self, dt_sec: f64) -> bool {
        let _ = self.drain_messages();
        if !self.initialized || !self.running || self.paused || self.hidden {
            return false;
        }
        let clamped_dt = clamp_dt_sec(dt_sec);
        self.last_dt_sec = clamped_dt;
        self.tick_count = self.tick_count.saturating_add(1);
        self.frame_count = self.frame_count.saturating_add(1);
        self.elapsed_sec += clamped_dt;
        true
    }

    /// Apply a normalized message without panicking.
    pub fn apply_message(&mut self, msg: WorkerMessage) -> DispatchOutcome {
        match msg {
            WorkerMessage::Init(mut init) => {
                if !init.hooks_installed && self.hooks_installed {
                    init.hooks_installed = true;
                }
                self.start(init);
                DispatchOutcome::Initialized {
                    width: self.width,
                    height: self.height,
                    dpr: self.dpr,
                }
            }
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
            WorkerMessage::Kick { reason } => {
                self.kick_count = self.kick_count.saturating_add(1);
                self.last_kick_reason = reason.clone();
                self.running = false;
                self.paused = true;
                DispatchOutcome::Kicked { reason }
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

/// Clamp a raw frame delta in seconds into `MIN_DT_SEC..=MAX_DT_SEC` (`0.001..=0.033`).
/// Non-finite or non-positive values fall back to `FIXED_STEP_DT_SEC`.
pub fn clamp_dt_sec(dt_sec: f64) -> f64 {
    if !dt_sec.is_finite() || dt_sec <= 0.0 {
        FIXED_STEP_DT_SEC.clamp(MIN_DT_SEC, MAX_DT_SEC)
    } else {
        dt_sec.clamp(MIN_DT_SEC, MAX_DT_SEC)
    }
}

/// Resolve the `kro_setngss_resolution` canvas scale multiplier from worker storage.
pub fn resolve_canvas_scale(storage: &BTreeMap<String, String>) -> f64 {
    let raw = storage
        .get(RESOLUTION_SETTING_KEY)
        .or_else(|| storage.get("resolution"));
    let Some(raw) = raw else {
        return DEFAULT_RESOLUTION_SCALE;
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return DEFAULT_RESOLUTION_SCALE;
    }
    match trimmed.parse::<f64>() {
        Ok(scale) if scale.is_finite() && scale > 0.0 => {
            scale.clamp(MIN_RESOLUTION_SCALE, MAX_RESOLUTION_SCALE)
        }
        _ => DEFAULT_RESOLUTION_SCALE,
    }
}

/// Compute clamped backing canvas dimensions after applying DPR and resolution scaling.
pub fn scaled_canvas_size(width: u32, height: u32, dpr: f64, resolution_scale: f64) -> (u32, u32) {
    let safe_w = sanitize_dimension(width, DEFAULT_WIDTH) as f64;
    let safe_h = sanitize_dimension(height, DEFAULT_HEIGHT) as f64;
    let safe_dpr = sanitize_dpr(dpr);
    let safe_scale = if resolution_scale.is_finite() && resolution_scale > 0.0 {
        resolution_scale.clamp(MIN_RESOLUTION_SCALE, MAX_RESOLUTION_SCALE)
    } else {
        DEFAULT_RESOLUTION_SCALE
    };
    let factor = safe_dpr * safe_scale;
    let out_w = (safe_w * factor).round().clamp(1.0, 16_384.0) as u32;
    let out_h = (safe_h * factor).round().clamp(1.0, 16_384.0) as u32;
    (out_w, out_h)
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
        "init" => WorkerMessage::Init(WorkerInit {
            width: sanitize_dimension(
                val.get("width")
                    .and_then(|v| v.as_u64())
                    .map(|v| v.min(u32::MAX as u64) as u32)
                    .unwrap_or(DEFAULT_WIDTH),
                DEFAULT_WIDTH,
            ),
            height: sanitize_dimension(
                val.get("height")
                    .and_then(|v| v.as_u64())
                    .map(|v| v.min(u32::MAX as u64) as u32)
                    .unwrap_or(DEFAULT_HEIGHT),
                DEFAULT_HEIGHT,
            ),
            dpr: sanitize_dpr(
                val.get("dpr")
                    .or_else(|| val.get("devicePixelRatio"))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(DEFAULT_DPR),
            ),
            base_url: val
                .get("baseUrl")
                .or_else(|| val.get("base_url"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_owned()),
            hooks_installed: false,
        }),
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
        "kick" => WorkerMessage::Kick {
            reason: val
                .get("reason")
                .or_else(|| val.get("message"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_owned()),
        },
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
    use js_sys::{Object, Reflect};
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

    fn set_prop(obj: &Object, key: &str, value: JsValue) {
        let _ = Reflect::set(obj, &JsValue::from_str(key), &value);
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
            "init" => WorkerMessage::Init(parse_js_init(msg)),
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
            "kick" => WorkerMessage::Kick {
                reason: read_str(msg, "reason").or_else(|| read_str(msg, "message")),
            },
            "shutdown" | "stop" | "dispose" => WorkerMessage::Shutdown,
            _ => WorkerMessage::Unknown { kind },
        }
    }

    thread_local! {
        static CONSOLE_STATE: RefCell<kr_console::DevConsole> = RefCell::new({
            let mut c = kr_console::DevConsole::new();
            c.open = false;
            c.log(
                kr_console::ConsoleLogLevel::Info,
                format!(
                    "kr-console ready ({} commands; Backquote/F10 toggle, KeyB bhop, F8 cycle)",
                    c.registry.specs().len()
                ),
            );
            c
        });
    }

    fn json_escape(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => out.push(' '),
                c => out.push(c),
            }
        }
        out
    }

    /// Toggle the native `kr-console` `DevConsole` open state and return the new state.
    #[wasm_bindgen]
    pub fn console_toggle() -> bool {
        CONSOLE_STATE.with(|c| {
            let mut con = c.borrow_mut();
            con.open = !con.open;
            con.open
        })
    }

    /// Return whether `DevConsole` is currently open.
    #[wasm_bindgen]
    pub fn console_is_open() -> bool {
        CONSOLE_STATE.with(|c| c.borrow().open)
    }

    /// Return the total number of registered commands in `kr_console::CommandRegistry`.
    #[wasm_bindgen]
    pub fn console_command_count() -> u32 {
        CONSOLE_STATE.with(|c| c.borrow().registry.specs().len() as u32)
    }

    /// Submit a command line through `DevConsole::submit_headless` and return the outcome summary.
    #[wasm_bindgen]
    pub fn console_submit(line: &str) -> String {
        CONSOLE_STATE.with(|c| {
            let mut con = c.borrow_mut();
            let outcome = con.submit_headless(line);
            format!("{outcome:?}")
        })
    }

    /// Return JSON array of tab-completion matches from `CommandRegistry::complete_prefix`.
    #[wasm_bindgen]
    pub fn console_complete(prefix: &str) -> String {
        CONSOLE_STATE.with(|c| {
            let con = c.borrow();
            let matches = con.registry.complete_prefix(prefix);
            let items: Vec<String> = matches
                .iter()
                .take(24)
                .map(|m| format!("\"{}\"", json_escape(m)))
                .collect();
            format!("[{}]", items.join(","))
        })
    }

    /// Return JSON array of `ConsoleLogLine` entries currently in `DevConsole`.
    #[wasm_bindgen]
    pub fn console_logs_json() -> String {
        CONSOLE_STATE.with(|c| {
            let con = c.borrow();
            let items: Vec<String> = con
                .logs
                .iter()
                .map(|l| {
                    format!(
                        "{{\"level\":\"{:?}\",\"text\":\"{}\"}}",
                        l.level,
                        json_escape(&l.text)
                    )
                })
                .collect();
            format!("[{}]", items.join(","))
        })
    }

    /// Build the real `kr_console::overlay::OverlayDrawList` as JSON for canvas rendering.
    #[wasm_bindgen]
    pub fn console_overlay_json(width: f32, height: f32, blink_secs: f32) -> String {
        CONSOLE_STATE.with(|c| {
            let con = c.borrow();
            let list = con.build_overlay_draw_list(width, height, blink_secs);
            let quads: Vec<String> = list
                .quads
                .iter()
                .map(|q| {
                    format!(
                        "{{\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"c\":[{:.3},{:.3},{:.3},{:.3}]}}",
                        q.x, q.y, q.w, q.h, q.color[0], q.color[1], q.color[2], q.color[3]
                    )
                })
                .collect();
            let texts: Vec<String> = list
                .texts
                .iter()
                .map(|t| {
                    format!(
                        "{{\"x\":{:.1},\"y\":{:.1},\"scale\":{:.2},\"text\":\"{}\",\"c\":[{:.3},{:.3},{:.3},{:.3}]}}",
                        t.x, t.y, t.scale, json_escape(&t.text), t.color[0], t.color[1], t.color[2], t.color[3]
                    )
                })
                .collect();
            format!(
                "{{\"quads\":[{}],\"texts\":[{}]}}",
                quads.join(","),
                texts.join(",")
            )
        })
    }

    /// Count pure bitmap quads produced by `kr_console::font` + `kr_console::overlay`.
    #[wasm_bindgen]
    pub fn console_bitmap_quad_count(width: f32, height: f32, blink_secs: f32) -> u32 {
        CONSOLE_STATE.with(|c| {
            let con = c.borrow();
            con.build_overlay_bitmap_quads(width, height, blink_secs)
                .len() as u32
        })
    }

    /// Drain queued `ClientPredictionIntent` entries as a JSON array of debug strings.
    #[wasm_bindgen]
    pub fn console_drain_intents_json() -> String {
        CONSOLE_STATE.with(|c| {
            let mut con = c.borrow_mut();
            let items: Vec<String> = con
                .drain_prediction_intents()
                .into_iter()
                .map(|i| format!("\"{}\"", json_escape(&format!("{i:?}"))))
                .collect();
            format!("[{}]", items.join(","))
        })
    }

    /// Set the active `BhopMode` (`off|jump|slide|auto`) on `ModManager`.
    #[wasm_bindgen]
    pub fn mod_set_bhop(mode: &str) -> String {
        CONSOLE_STATE.with(|c| {
            let mut con = c.borrow_mut();
            match kr_console::BhopMode::parse(mode) {
                Some(m) => {
                    con.mods.set_bhop_mode(m);
                    con.log(
                        kr_console::ConsoleLogLevel::Info,
                        format!("Bhop - {} ({})", m.label(), m.short_name()),
                    );
                    m.short_name().to_string()
                }
                None => format!("invalid:{mode}"),
            }
        })
    }

    /// Return the current `BhopMode` short name (`off|jump|slide|auto`).
    #[wasm_bindgen]
    pub fn mod_get_bhop() -> String {
        CONSOLE_STATE.with(|c| c.borrow().mods.config.bhop_mode.short_name().to_string())
    }

    /// Tick `AutoBhopState` and return bitmask: bit 0 = jump, bit 1 = crouch.
    #[wasm_bindgen]
    pub fn mod_bhop_tick(
        moving: bool,
        on_ground: bool,
        vel_y: f32,
        jump_held: bool,
        crouch_held: bool,
    ) -> u8 {
        CONSOLE_STATE.with(|c| {
            let mut con = c.borrow_mut();
            let (j, cr) = con
                .mods
                .bhop
                .tick(moving, on_ground, vel_y, jump_held, crouch_held);
            (j as u8) | ((cr as u8) << 1)
        })
    }

    /// Dispatch a DOM `KeyboardEvent.code` through `ModManager::on_key_press`.
    #[wasm_bindgen]
    pub fn mod_key_press(code: &str) -> String {
        CONSOLE_STATE.with(|c| {
            let mut con = c.borrow_mut();
            let open = con.open;
            let action = con.mods.on_key_press(code, open, open);
            match &action {
                kr_console::ModAction::ToggleConsole => {
                    con.open = !con.open;
                }
                kr_console::ModAction::CycleBhop(mode) => {
                    con.log(
                        kr_console::ConsoleLogLevel::Info,
                        format!("Bhop - {} ({})", mode.label(), mode.short_name()),
                    );
                }
                kr_console::ModAction::RunBoundCommand(cmd) => {
                    let _ = con.submit_headless(cmd);
                }
                _ => {}
            }
            format!("{action:?}")
        })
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

        let (summary, hook_payload, hooks_installed) = WORKER_STATE.with(|state| {
            let mut st = state.borrow_mut();
            st.start(parsed);
            let scale = st.resolution_scale();
            let (scaled_w, scaled_h) = st.scaled_canvas_size();
            let payload = Object::new();
            set_prop(&payload, "version", JsValue::from_str(BUILD_VERSION));
            set_prop(&payload, "threaded", JsValue::from_bool(THREADED_BUILD));
            set_prop(&payload, "width", JsValue::from_f64(st.width as f64));
            set_prop(&payload, "height", JsValue::from_f64(st.height as f64));
            set_prop(&payload, "dpr", JsValue::from_f64(st.dpr));
            set_prop(&payload, "resolutionScale", JsValue::from_f64(scale));
            set_prop(&payload, "scaledWidth", JsValue::from_f64(scaled_w as f64));
            set_prop(&payload, "scaledHeight", JsValue::from_f64(scaled_h as f64));
            set_prop(
                &payload,
                "hooksInstalled",
                JsValue::from_bool(st.hooks_installed),
            );
            let text = format!(
                "[kr-app] start_worker v{} threaded={} size={}x{} dpr={} scale={} scaled={}x{} hooks={}",
                BUILD_VERSION,
                THREADED_BUILD,
                st.width,
                st.height,
                st.dpr,
                scale,
                scaled_w,
                scaled_h,
                st.hooks_installed
            );
            (text, payload, st.hooks_installed)
        });
        if hooks_installed {
            let _ = kr_patch::wasm_bridge::emit_js_hook("worker:start", &hook_payload.into());
        }
        log(&summary);
        Ok(())
    }

    /// Advance the fixed-step worker tick state and emit `worker:tick` hook events.
    #[wasm_bindgen]
    pub fn loop_tick() {
        let emit_payload = WORKER_STATE.with(|state| {
            let mut st = state.borrow_mut();
            if !st.step_tick() || !st.hooks_installed {
                return None;
            }
            let payload = Object::new();
            set_prop(&payload, "tick", JsValue::from_f64(st.tick_count as f64));
            set_prop(&payload, "frame", JsValue::from_f64(st.frame_count as f64));
            set_prop(&payload, "dt", JsValue::from_f64(st.last_dt_sec));
            set_prop(&payload, "elapsed", JsValue::from_f64(st.elapsed_sec));
            set_prop(
                &payload,
                "resolutionScale",
                JsValue::from_f64(st.resolution_scale()),
            );
            Some(payload)
        });
        if let Some(payload) = emit_payload {
            let _ = kr_patch::wasm_bridge::emit_js_hook("worker:tick", &payload.into());
        }
    }

    /// Handle `init`, `resize`, `input`, `storage`, `kick`, and lifecycle messages without panicking.
    #[wasm_bindgen]
    pub fn on_message(msg: JsValue) {
        let parsed = parse_js_message(&msg);
        let hook_event = WORKER_STATE.with(|state| {
            let mut st = state.borrow_mut();
            st.enqueue_message(parsed);
            let outcomes = st.drain_messages();
            if !st.hooks_installed {
                return None;
            }
            for outcome in outcomes {
                match outcome {
                    DispatchOutcome::Initialized { width, height, dpr } => {
                        let (scaled_w, scaled_h) = st.scaled_canvas_size();
                        let payload = Object::new();
                        set_prop(&payload, "type", JsValue::from_str("init"));
                        set_prop(&payload, "width", JsValue::from_f64(width as f64));
                        set_prop(&payload, "height", JsValue::from_f64(height as f64));
                        set_prop(&payload, "dpr", JsValue::from_f64(dpr));
                        set_prop(&payload, "scaledWidth", JsValue::from_f64(scaled_w as f64));
                        set_prop(&payload, "scaledHeight", JsValue::from_f64(scaled_h as f64));
                        return Some(("worker:init", payload));
                    }
                    DispatchOutcome::Resized { width, height, dpr } => {
                        let (scaled_w, scaled_h) = st.scaled_canvas_size();
                        let payload = Object::new();
                        set_prop(&payload, "type", JsValue::from_str("resize"));
                        set_prop(&payload, "width", JsValue::from_f64(width as f64));
                        set_prop(&payload, "height", JsValue::from_f64(height as f64));
                        set_prop(&payload, "dpr", JsValue::from_f64(dpr));
                        set_prop(&payload, "scaledWidth", JsValue::from_f64(scaled_w as f64));
                        set_prop(&payload, "scaledHeight", JsValue::from_f64(scaled_h as f64));
                        return Some(("worker:resize", payload));
                    }
                    DispatchOutcome::Kicked { reason } => {
                        let payload = Object::new();
                        set_prop(&payload, "type", JsValue::from_str("kick"));
                        if let Some(reason) = reason {
                            set_prop(&payload, "reason", JsValue::from_str(&reason));
                        }
                        set_prop(&payload, "kickCount", JsValue::from_f64(st.kick_count as f64));
                        return Some(("worker:kick", payload));
                    }
                    _ => {}
                }
            }
            None
        });
        if let Some((event, payload)) = hook_event {
            let _ = kr_patch::wasm_bridge::emit_js_hook(event, &payload.into());
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm_bindings::{
    console_bitmap_quad_count, console_command_count, console_complete, console_drain_intents_json,
    console_is_open, console_logs_json, console_overlay_json, console_submit, console_toggle,
    is_threaded_build, loop_tick, mod_bhop_tick, mod_get_bhop, mod_key_press, mod_set_bhop,
    on_message, start_worker,
};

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

    #[test]
    fn dt_clamp_and_frame_counter_transitions() {
        assert!((clamp_dt_sec(0.0001) - MIN_DT_SEC).abs() < 1e-12);
        assert!((clamp_dt_sec(0.5) - MAX_DT_SEC).abs() < 1e-12);
        assert!((clamp_dt_sec(f64::NAN) - FIXED_STEP_DT_SEC).abs() < 1e-12);
        assert!((clamp_dt_sec(-1.0) - FIXED_STEP_DT_SEC).abs() < 1e-12);
        assert!((clamp_dt_sec(0.02) - 0.02).abs() < 1e-12);

        let mut state = WorkerState::new();
        state.start(WorkerInit::default());

        assert!(state.step_tick_dt(0.0001));
        assert_eq!(state.tick_count, 1);
        assert_eq!(state.frame_count, 1);
        assert!((state.last_dt_sec - MIN_DT_SEC).abs() < 1e-12);

        assert!(state.step_tick_dt(0.25));
        assert_eq!(state.tick_count, 2);
        assert_eq!(state.frame_count, 2);
        assert!((state.last_dt_sec - MAX_DT_SEC).abs() < 1e-12);
        assert!((state.elapsed_sec - (MIN_DT_SEC + MAX_DT_SEC)).abs() < 1e-12);
    }

    #[test]
    fn resolution_setting_scales_canvas_size() {
        let mut state = WorkerState::new();
        state.start(WorkerInit {
            width: 1000,
            height: 500,
            dpr: 1.5,
            base_url: None,
            hooks_installed: false,
        });

        assert!((state.resolution_scale() - DEFAULT_RESOLUTION_SCALE).abs() < 1e-12);
        assert_eq!(state.scaled_canvas_size(), (1500, 750));

        let _ = state.apply_message(WorkerMessage::Storage {
            key: RESOLUTION_SETTING_KEY.to_owned(),
            value: Some("0.5".to_owned()),
        });
        assert!((state.resolution_scale() - 0.5).abs() < 1e-12);
        assert_eq!(state.scaled_canvas_size(), (750, 375));

        let _ = state.apply_message(WorkerMessage::Storage {
            key: RESOLUTION_SETTING_KEY.to_owned(),
            value: Some("9.0".to_owned()),
        });
        assert!((state.resolution_scale() - MAX_RESOLUTION_SCALE).abs() < 1e-12);
        assert_eq!(state.scaled_canvas_size(), (3000, 1500));

        let _ = state.apply_message(WorkerMessage::Storage {
            key: RESOLUTION_SETTING_KEY.to_owned(),
            value: Some("invalid".to_owned()),
        });
        assert!((state.resolution_scale() - DEFAULT_RESOLUTION_SCALE).abs() < 1e-12);
    }

    #[test]
    fn init_kick_and_bounded_message_queue() {
        let mut state = WorkerState::new();
        state.hooks_installed = true;

        let init_msg = parse_message_json(r#"{"type":"init","width":960,"height":540,"dpr":2}"#).unwrap();
        let kick_msg = parse_message_json(r#"{"type":"kick","reason":"idle timeout"}"#).unwrap();
        let resize_msg = parse_message_json(r#"{"type":"resize","width":1280,"height":720,"dpr":1}"#).unwrap();
        let input_msg = parse_message_json(r#"{"type":"keydown","key":"Space","code":32,"down":true}"#).unwrap();

        state.enqueue_message(init_msg);
        state.enqueue_message(resize_msg);
        state.enqueue_message(input_msg);
        assert_eq!(state.pending_messages.len(), 3);

        assert!(state.step_tick_dt(0.016));
        assert!(state.pending_messages.is_empty());
        assert!(state.hooks_installed);
        assert_eq!(state.width, 1280);
        assert_eq!(state.height, 720);
        assert_eq!(state.input_events, 1);
        assert_eq!(state.last_key.as_deref(), Some("Space"));

        assert_eq!(
            state.apply_message(kick_msg),
            DispatchOutcome::Kicked {
                reason: Some("idle timeout".to_owned()),
            }
        );
        assert_eq!(state.kick_count, 1);
        assert_eq!(state.last_kick_reason.as_deref(), Some("idle timeout"));
        assert!(!state.running);
        assert!(state.paused);
        assert!(!state.step_tick_dt(0.016));

        for idx in 0..(MAX_PENDING_MESSAGES + 5) {
            state.enqueue_message(WorkerMessage::Unknown {
                kind: format!("ev_{idx}"),
            });
        }
        assert_eq!(state.pending_messages.len(), MAX_PENDING_MESSAGES);
        assert_eq!(state.dropped_messages, 5);
    }
}
