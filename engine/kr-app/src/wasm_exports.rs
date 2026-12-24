//! `wasm-bindgen` worker export surface for `worker-3ed3e10c3baf.js`.
//!
//! Keeps state tracking and message dispatch platform-independent so they can
//! be unit tested on native targets, and exposes the four `wasm-bindgen`
//! entrypoints (`is_threaded_build`, `start_worker`, `loop_tick`, `on_message`)
//! on `wasm32-unknown-unknown`.

use glam::Vec3;
use kr_assets::map_loader::{ArenaMap, MapBox, MapRamp, MaterialKind, SpawnPoint};
use kr_console::{ClientPredictionIntent, ConsoleLogLevel, DevConsole, ModAction};
use kr_data::game_data::{ClassDef, GameConfig, GameData, MovementConfig, WeaponDef};
use kr_entity::world_types::{GameMode, SimInput};
use kr_render::ui_types::{UiDrawList, UiFont, UiQuad, UiText};
use kr_sim::engine::SimEngine;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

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

/// Build an embedded `GameData` bundle with real Krunker movement, class, and weapon
/// constants so `SimEngine` runs on `wasm32` without filesystem access.
pub fn wasm_default_game_data() -> Arc<GameData> {
    let assault_rifle = WeaponDef {
        id: 2,
        name: "Assault Rifle".to_string(),
        src: "weapon_2".to_string(),
        icon: "weapon_2".to_string(),
        sound: "weapon_2".to_string(),
        damage: 23.0,
        fire_delay_s: 0.11,
        ammo: 30,
        reload_s: 1.2,
        spread: 100.0,
        min_spread: 0.0,
        zoom: 1.6,
        recoil: 0.003,
        recoil_r: 0.015,
        recover: 0.95,
        swap_time_s: 0.3,
        aim_speed_s: 0.13,
        speed_mult: 0.95,
        headshot_mult: 1.5,
        legshot_mult: 0.5,
        pierce: 1.0,
        range: 700.0,
        damage_drop: 10.0,
        drop_start: 100.0,
        automatic: true,
        pellets: 1,
        is_melee: false,
        is_secondary: false,
        is_equipment: false,
        has_scope: false,
        akimbo: false,
        no_aim: false,
        burst: false,
        burst_count: 1,
        burst_rate_s: 0.0,
        is_projectile: false,
        projectile_speed: 0.0,
        projectile_damage: 0.0,
        splash_radius: 0.0,
        splash_damage: 0.0,
        projectile_gravity: 0.0,
        projectile_range: 0.0,
    };
    let sniper = WeaponDef {
        id: 1,
        name: "Sniper Rifle".to_string(),
        src: "weapon_1".to_string(),
        icon: "weapon_1".to_string(),
        sound: "weapon_1".to_string(),
        damage: 100.0,
        fire_delay_s: 0.9,
        ammo: 3,
        reload_s: 1.5,
        spread: 260.0,
        zoom: 2.7,
        recoil: 0.009,
        aim_speed_s: 0.12,
        speed_mult: 0.95,
        automatic: false,
        has_scope: true,
        ..assault_rifle.clone()
    };
    let pistol = WeaponDef {
        id: 9,
        name: "Pistol".to_string(),
        src: "weapon_9".to_string(),
        icon: "weapon_9".to_string(),
        sound: "weapon_9".to_string(),
        damage: 20.0,
        fire_delay_s: 0.15,
        ammo: 10,
        reload_s: 0.7,
        automatic: false,
        is_secondary: true,
        ..assault_rifle.clone()
    };
    let triggerman = ClassDef {
        id: 0,
        name: "Triggerman".to_string(),
        health: 100.0,
        speed: 1.05,
        primary_weapon: 2,
        secondary_weapon: Some(9),
        loadout: vec![2, 9],
        has_secondary: true,
        model_scale: 1.0,
        colors: vec![0x3a6ea5],
        regen: 1.0,
        wall_jump: false,
        wall_jump_max: 0,
        ground_accel: 0.042,
        ground_decel: 0.99,
        air_accel: 0.0047,
        air_decel: 0.9996,
        crouch_speed: 0.007,
        slide_time_mult: 1.0,
        slide_accel_mult: 1.0,
        hidden: false,
    };
    let hunter = ClassDef {
        id: 1,
        name: "Hunter".to_string(),
        health: 60.0,
        speed: 1.05,
        primary_weapon: 1,
        secondary_weapon: Some(9),
        loadout: vec![1, 9],
        ..triggerman.clone()
    };
    Arc::new(GameData {
        assets_dir: PathBuf::new(),
        weapons: vec![sniper, assault_rifle, pistol],
        classes: vec![triggerman, hunter],
        movement: MovementConfig::default(),
        maps: Vec::new(),
        modes: Vec::new(),
        config: GameConfig {
            game_version: "7.0.0".to_string(),
            client_version: BUILD_VERSION.to_string(),
            max_health: 100.0,
            regen_delay_s: 5.0,
            regen_val: 10.0,
            death_delay_s: 2.0,
            head_scale: 2.0,
            leg_height: 4.5,
            hit_box_pad: 0.4,
            server_tick_rate_ms: 16.666,
            raw: serde_json::Value::Null,
        },
        settings: Vec::new(),
        streaks: Vec::new(),
        prefabs: Vec::new(),
        textures: Vec::new(),
        i18n: HashMap::new(),
    })
}

/// Build an asset-free playable 3D Krunker arena (`burg`, `sandstorm`, `littletown`)
/// with real floor, walls, cover crates, ramps, lighting, and spawn points.
pub fn wasm_arena_map(name: &str) -> ArenaMap {
    let key = name.trim().to_ascii_lowercase();
    let (resolved, sky_top, sky_horizon, wall_mat, floor_mat) = match key.as_str() {
        "sandstorm" => (
            "sandstorm",
            [0.24, 0.50, 0.82],
            [0.88, 0.78, 0.62],
            MaterialKind::Sand,
            MaterialKind::Sand,
        ),
        "littletown" => (
            "littletown",
            [0.20, 0.48, 0.84],
            [0.74, 0.84, 0.94],
            MaterialKind::WallBrick,
            MaterialKind::Grass,
        ),
        _ => (
            "burg",
            [0.22, 0.48, 0.84],
            [0.72, 0.82, 0.92],
            MaterialKind::Concrete,
            MaterialKind::Concrete,
        ),
    };

    let mut boxes = vec![
        // Ground slab
        MapBox::new(Vec3::new(-160.0, -4.0, -160.0), Vec3::new(160.0, 0.0, 160.0), floor_mat, true),
        // Perimeter walls
        MapBox::new(Vec3::new(-160.0, 0.0, -160.0), Vec3::new(160.0, 34.0, -152.0), wall_mat, true),
        MapBox::new(Vec3::new(-160.0, 0.0, 152.0), Vec3::new(160.0, 34.0, 160.0), wall_mat, true),
        MapBox::new(Vec3::new(-160.0, 0.0, -152.0), Vec3::new(-152.0, 34.0, 152.0), wall_mat, true),
        MapBox::new(Vec3::new(152.0, 0.0, -152.0), Vec3::new(160.0, 34.0, 152.0), wall_mat, true),
        // Central courtyard cover and tower
        MapBox::new(Vec3::new(-18.0, 0.0, -56.0), Vec3::new(18.0, 16.0, -36.0), MaterialKind::WallBrick, true),
        MapBox::new(Vec3::new(-54.0, 0.0, -32.0), Vec3::new(-38.0, 12.0, -16.0), MaterialKind::Crate, true),
        MapBox::new(Vec3::new(38.0, 0.0, -44.0), Vec3::new(56.0, 14.0, -26.0), MaterialKind::Crate, true),
        MapBox::new(Vec3::new(-24.0, 0.0, -110.0), Vec3::new(24.0, 26.0, -90.0), MaterialKind::Roof, true),
        MapBox::new(Vec3::new(48.0, 0.0, -100.0), Vec3::new(82.0, 20.0, -76.0), MaterialKind::Wood, true),
        MapBox::new(Vec3::new(-86.0, 0.0, -98.0), Vec3::new(-52.0, 18.0, -72.0), MaterialKind::Metal, true),
    ];
    for (i, b) in boxes.iter_mut().enumerate() {
        b.tex_id = (i as u32) % 8;
    }

    let ramps = vec![
        MapRamp::new(
            Vec3::new(-18.0, 0.0, -36.0),
            Vec3::new(18.0, 16.0, -10.0),
            Vec3::NEG_Z,
            MaterialKind::Ramp,
        ),
        MapRamp::new(
            Vec3::new(56.0, 0.0, -76.0),
            Vec3::new(82.0, 20.0, -44.0),
            Vec3::NEG_Z,
            MaterialKind::Ramp,
        ),
    ];

    let spawns = vec![
        SpawnPoint {
            pos: Vec3::new(0.0, 0.1, 48.0),
            yaw: 0.0,
            team: 0,
            comp: false,
            team_only: false,
        },
        SpawnPoint {
            pos: Vec3::new(-64.0, 0.1, 44.0),
            yaw: -0.35,
            team: 1,
            comp: false,
            team_only: false,
        },
        SpawnPoint {
            pos: Vec3::new(64.0, 0.1, -64.0),
            yaw: 2.6,
            team: 2,
            comp: false,
            team_only: false,
        },
    ];

    ArenaMap {
        name: resolved.to_string(),
        sky_top,
        sky_horizon,
        ambient_color: [0.58, 0.62, 0.68],
        light_color: [1.0, 0.96, 0.88],
        fog_color: sky_horizon,
        fog_dist: 640.0,
        sun_dir: Vec3::new(0.45, 0.82, 0.35).normalize(),
        boxes,
        ramps,
        spawns,
        waypoints: vec![Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, -68.0)],
        bounds_min: Vec3::new(-160.0, -4.0, -160.0),
        bounds_max: Vec3::new(160.0, 64.0, 160.0),
        death_y: -100.0,
    }
}

/// Append `DevConsole`'s overlay quads and texts directly into `KrRenderer`'s `UiDrawList`.
pub fn append_console_overlay_to_ui(
    ui: &mut UiDrawList,
    console: &DevConsole,
    width: f32,
    height: f32,
    elapsed_secs: f32,
) {
    if !console.open {
        return;
    }
    let overlay = console.build_overlay_draw_list(width, height, elapsed_secs);
    for q in overlay.quads {
        ui.quads.push(UiQuad {
            x: q.x,
            y: q.y,
            w: q.w,
            h: q.h,
            color: q.color,
        });
    }
    for t in overlay.texts {
        ui.texts.push(UiText {
            x: t.x,
            y: t.y,
            scale: t.scale,
            text: t.text,
            color: t.color,
            shadow: t.shadow,
            font_kind: UiFont::ChakraPetch,
        });
    }
}

/// Build the per-frame `UiDrawList` for the 3D wasm32 game world (HUD + crosshair +
/// bhop status + `DevConsole` overlay when open).
#[allow(clippy::too_many_arguments)]
pub fn build_wasm_hud_ui(
    sim: &SimEngine,
    console: &DevConsole,
    width: f32,
    height: f32,
    fps: f32,
    elapsed_secs: f32,
    show_fps: bool,
    net_seq: u32,
) -> UiDrawList {
    let mut ui = UiDrawList::new();
    let local = sim.local_player();
    let horiz_speed = (local.vel.x * local.vel.x + local.vel.z * local.vel.z).sqrt();
    let bhop_short = console.mods.config.bhop_mode.short_name();

    // Crosshair at viewport center
    let cx = width * 0.5;
    let cy = height * 0.5;
    let ch_col = [0.95, 0.98, 1.0, 0.90];
    ui.push_rect(cx - 8.0, cy - 1.0, 6.0, 2.0, ch_col);
    ui.push_rect(cx + 2.0, cy - 1.0, 6.0, 2.0, ch_col);
    ui.push_rect(cx - 1.0, cy - 8.0, 2.0, 6.0, ch_col);
    ui.push_rect(cx - 1.0, cy + 2.0, 2.0, 6.0, ch_col);

    // Top-left status bar (map, bhop mode, speed, optional FPS + net_seq)
    let hud_bg = [0.05, 0.06, 0.09, 0.74];
    let hud_h = if show_fps { 52.0 } else { 36.0 };
    ui.push_rect(12.0, 12.0, 320.0, hud_h, hud_bg);
    ui.push_rect_outline(12.0, 12.0, 320.0, hud_h, 1.0, [0.30, 0.36, 0.46, 0.85]);
    ui.push_text_shadowed(
        20.0,
        18.0,
        1.25,
        format!("MAP: {}  BHOP: {}", sim.map().name.to_ascii_uppercase(), bhop_short.to_ascii_uppercase()),
        if bhop_short == "off" {
            [0.86, 0.90, 0.96, 1.0]
        } else {
            [0.45, 0.95, 0.65, 1.0]
        },
        UiFont::ChakraPetch,
    );
    if show_fps {
        ui.push_text_shadowed(
            20.0,
            36.0,
            1.1,
            format!("FPS: {:.0}  SPD: {:.1}  SEQ: {}", fps, horiz_speed, net_seq),
            [0.74, 0.84, 0.96, 1.0],
            UiFont::ChakraPetch,
        );
    }

    // Bottom-left HP card
    let hp_frac = (local.health / local.max_health.max(1.0)).clamp(0.0, 1.0);
    let hp_y = (height - 54.0).max(60.0);
    ui.push_rect(12.0, hp_y, 200.0, 42.0, hud_bg);
    ui.push_rect(20.0, hp_y + 24.0, 184.0, 10.0, [0.16, 0.18, 0.22, 0.95]);
    ui.push_rect(20.0, hp_y + 24.0, 184.0 * hp_frac, 10.0, [0.35, 0.86, 0.45, 0.95]);
    ui.push_text_shadowed(
        20.0,
        hp_y + 6.0,
        1.2,
        format!("HP {:.0}/{:.0}", local.health, local.max_health),
        [0.95, 0.97, 1.0, 1.0],
        UiFont::ChakraPetch,
    );

    // Bottom-right ammo + hint card
    let ammo_x = (width - 212.0).max(220.0);
    ui.push_rect(ammo_x, hp_y, 200.0, 42.0, hud_bg);
    ui.push_text_shadowed(
        ammo_x + 10.0,
        hp_y + 6.0,
        1.2,
        format!("AMMO {}/{}", local.ammo, local.max_ammo),
        [0.98, 0.88, 0.45, 1.0],
        UiFont::ChakraPetch,
    );
    ui.push_text_shadowed(
        ammo_x + 10.0,
        hp_y + 24.0,
        1.0,
        "[`] CONSOLE  [B] BHOP",
        [0.68, 0.76, 0.88, 1.0],
        UiFont::ChakraPetch,
    );

    // Console overlay drawn into the exact same UiDrawList when open
    append_console_overlay_to_ui(&mut ui, console, width, height, elapsed_secs);
    ui
}

/// Unified client simulation, keyboard dispatch, bhop, and client prediction runtime
/// shared between native tests and the `wasm32` `KrRenderer` frame loop.
pub struct WasmClientRuntime {
    pub sim: SimEngine,
    pub map_name: String,
    pub held_forward: bool,
    pub held_back: bool,
    pub held_left: bool,
    pub held_right: bool,
    pub held_jump: bool,
    pub held_crouch: bool,
    pub held_shoot: bool,
    pub held_aim: bool,
    pub held_reload: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub last_player_y: f32,
    pub last_on_ground: bool,
    pub last_sim_input: SimInput,
    pub net_seq: u32,
    pub predicted_packets_sent: u64,
    pub pending_server_chats: VecDeque<String>,
    pub last_applied_intents: Vec<String>,
    pub shadows: bool,
    pub show_fps: bool,
    pub resolution_scale_millis: Option<u32>,
    pub reconnect_count: u32,
    pub lobby_mode: bool,
    pub lobby_angle: f32,
    pub last_ui_quads: usize,
    pub last_ui_texts: usize,
}

impl Default for WasmClientRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl WasmClientRuntime {
    pub fn new() -> Self {
        let data = wasm_default_game_data();
        let map = wasm_arena_map("burg");
        let map_name = map.name.clone();
        let sim = SimEngine::new(data, map, GameMode::Ffa, 0, 0);
        let local = sim.local_player();
        Self {
            sim,
            map_name,
            held_forward: false,
            held_back: false,
            held_left: false,
            held_right: false,
            held_jump: false,
            held_crouch: false,
            held_shoot: false,
            held_aim: false,
            held_reload: false,
            yaw: local.yaw,
            pitch: local.pitch,
            last_player_y: local.pos.y,
            last_on_ground: true,
            last_sim_input: SimInput::default(),
            net_seq: 0,
            predicted_packets_sent: 0,
            pending_server_chats: VecDeque::new(),
            last_applied_intents: Vec::new(),
            shadows: true,
            show_fps: true,
            resolution_scale_millis: None,
            reconnect_count: 0,
            lobby_mode: false,
            lobby_angle: 0.4,
            last_ui_quads: 0,
            last_ui_texts: 0,
        }
    }

    fn cycle_map(&mut self) {
        let next = match self.map_name.as_str() {
            "burg" => "sandstorm",
            "sandstorm" => "littletown",
            _ => "burg",
        };
        self.change_map(next);
    }

    fn change_map(&mut self, name: &str) {
        let map = wasm_arena_map(name);
        self.map_name = map.name.clone();
        self.sim.set_map(map);
        let local = self.sim.local_player();
        self.yaw = local.yaw;
        self.pitch = local.pitch;
        self.last_player_y = local.pos.y;
    }

    /// Drain queued `ClientPredictionIntent` entries from `DevConsole` and apply them
    /// to `SimEngine`, `ModManager`, `WorkerState`, and the `sync_network` prediction queue.
    pub fn drain_and_apply_intents(
        &mut self,
        console: &mut DevConsole,
        worker: &mut WorkerState,
    ) -> Vec<ClientPredictionIntent> {
        let intents = console.drain_prediction_intents();
        if !intents.is_empty() {
            self.last_applied_intents.clear();
        }
        for intent in &intents {
            self.last_applied_intents.push(format!("{intent:?}"));
            match intent {
                ClientPredictionIntent::SetBhopMode(mode_str) => {
                    if let Some(m) = kr_console::BhopMode::parse(mode_str) {
                        console.mods.set_bhop_mode(m);
                    }
                }
                ClientPredictionIntent::ToggleConsole => {
                    console.open = !console.open;
                }
                ClientPredictionIntent::CycleMap => {
                    self.cycle_map();
                }
                ClientPredictionIntent::ChangeMap(name) => {
                    self.change_map(name);
                }
                ClientPredictionIntent::SetResolutionScaleMillis(val) => {
                    self.resolution_scale_millis = *val;
                    if let Some(ms) = val {
                        let scale = (*ms as f64 / 1000.0)
                            .clamp(MIN_RESOLUTION_SCALE, MAX_RESOLUTION_SCALE);
                        worker.storage.insert(
                            RESOLUTION_SETTING_KEY.to_string(),
                            format!("{scale:.3}"),
                        );
                    }
                }
                ClientPredictionIntent::SetShadows(v) => {
                    self.shadows = v.unwrap_or(!self.shadows);
                }
                ClientPredictionIntent::SetShowFps(v) => {
                    self.show_fps = v.unwrap_or(!self.show_fps);
                }
                ClientPredictionIntent::Reconnect => {
                    self.reconnect_count = self.reconnect_count.saturating_add(1);
                    let cur = self.map_name.clone();
                    self.change_map(&cur);
                }
                ClientPredictionIntent::ServerChat { command, args } => {
                    let line = if args.is_empty() {
                        command.clone()
                    } else {
                        format!("{command} {}", args.join(" "))
                    };
                    if self.pending_server_chats.len() >= 64 {
                        self.pending_server_chats.pop_front();
                    }
                    self.pending_server_chats.push_back(line);
                }
            }
        }
        intents
    }

    /// Route DOM keyboard events into `ModManager`, `DevConsole`, and `SimEngine` movement keys.
    pub fn handle_key_event(
        &mut self,
        console: &mut DevConsole,
        worker: &mut WorkerState,
        code: &str,
        key: &str,
        down: bool,
    ) -> String {
        if down {
            if code == "Backquote" || code == "F10" {
                console.open = !console.open;
                if console.open {
                    self.clear_held_movement();
                }
                return "ToggleConsole".to_string();
            }
            let open = console.open;
            let action = console.mods.on_key_press(code, open, open);
            match &action {
                ModAction::ToggleConsole => {
                    console.open = !console.open;
                    if console.open {
                        self.clear_held_movement();
                    }
                    return format!("{action:?}");
                }
                ModAction::CycleBhop(mode) => {
                    console.log(
                        ConsoleLogLevel::Info,
                        format!("Bhop - {} ({})", mode.label(), mode.short_name()),
                    );
                    return format!("{action:?}");
                }
                ModAction::RunBoundCommand(cmd) => {
                    let _ = console.submit_headless(cmd);
                    let _ = self.drain_and_apply_intents(console, worker);
                    return format!("{action:?}");
                }
                ModAction::CycleMap => {
                    self.cycle_map();
                    return format!("{action:?}");
                }
                ModAction::None | ModAction::CapturedBind { .. } | ModAction::CaptureCancelled => {}
            }

            if console.open {
                match code {
                    "Escape" => {
                        console.open = false;
                        return "ConsoleClose".to_string();
                    }
                    "Enter" => {
                        let line = std::mem::take(&mut console.input_buffer);
                        let outcome = console.submit_headless(&line);
                        let _ = self.drain_and_apply_intents(console, worker);
                        return format!("ConsoleSubmit({outcome:?})");
                    }
                    "Backspace" => {
                        console.input_buffer.pop();
                        return "ConsoleBackspace".to_string();
                    }
                    "Tab" => {
                        let _ = console.apply_tab_completion();
                        return "ConsoleTab".to_string();
                    }
                    _ => {
                        let mut chars = key.chars();
                        if let (Some(ch), None) = (chars.next(), chars.next()) {
                            if !ch.is_control() && ch != '`' && ch != '~' {
                                console.input_buffer.push(ch);
                                return "ConsoleChar".to_string();
                            }
                        }
                        return "ConsoleConsumed".to_string();
                    }
                }
            }
        }

        // Update live player movement keys (always allow keyup so keys never stick).
        if !console.open || !down {
            match code {
                "KeyW" | "ArrowUp" => self.held_forward = down,
                "KeyS" | "ArrowDown" => self.held_back = down,
                "KeyA" | "ArrowLeft" => self.held_left = down,
                "KeyD" | "ArrowRight" => self.held_right = down,
                "Space" => self.held_jump = down,
                "ShiftLeft" | "ShiftRight" | "KeyC" => self.held_crouch = down,
                "KeyR" => self.held_reload = down,
                _ => {}
            }
        }
        if down {
            format!("GameKeyDown({code})")
        } else {
            format!("GameKeyUp({code})")
        }
    }

    pub fn clear_held_movement(&mut self) {
        self.held_forward = false;
        self.held_back = false;
        self.held_left = false;
        self.held_right = false;
        self.held_jump = false;
        self.held_crouch = false;
        self.held_shoot = false;
        self.held_aim = false;
        self.held_reload = false;
    }

    /// Drain `ClientPredictionIntent`s, apply `AutoBhopState::tick`, step `SimEngine`,
    /// and advance `sync_network` client prediction state.
    pub fn step_sim_and_predict(
        &mut self,
        dt_sec: f32,
        console: &mut DevConsole,
        worker: &mut WorkerState,
    ) {
        let _ = self.drain_and_apply_intents(console, worker);
        if self.lobby_mode {
            self.lobby_angle += dt_sec * 0.22;
            self.sim.step(dt_sec, &SimInput::default());
            return;
        }

        let forward = (self.held_forward as i32 - self.held_back as i32) as f32;
        let right = (self.held_right as i32 - self.held_left as i32) as f32;
        let mut sim_input = SimInput {
            forward,
            right,
            yaw: self.yaw,
            pitch: self.pitch,
            jump: self.held_jump,
            crouch: self.held_crouch,
            shoot: self.held_shoot,
            aim: self.held_aim,
            reload: self.held_reload,
            weapon_slot: None,
            cycle_class: false,
        };

        let local = self.sim.local_player();
        let on_ground =
            local.vel.y.abs() < 0.01 && (local.pos.y - self.last_player_y).abs() < 0.01;
        let moving = sim_input.forward.abs() > 0.05 || sim_input.right.abs() > 0.05;
        let (bhop_jump, bhop_crouch) = console.mods.bhop.tick(
            moving,
            on_ground,
            local.vel.y,
            sim_input.jump,
            sim_input.crouch,
        );
        sim_input.jump = bhop_jump;
        sim_input.crouch = bhop_crouch;
        self.last_on_ground = on_ground;
        self.last_player_y = local.pos.y;

        self.sim.step(dt_sec, &sim_input);
        self.sync_network_predict(&sim_input);
    }

    /// Client prediction sync path mirroring `InteractiveApp::sync_network` (`ClientPacket::Input`).
    fn sync_network_predict(&mut self, sim_input: &SimInput) {
        self.net_seq = self.net_seq.wrapping_add(1);
        self.predicted_packets_sent = self.predicted_packets_sent.saturating_add(1);
        self.last_sim_input = *sim_input;
    }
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
        static CLIENT_RUNTIME: RefCell<WasmClientRuntime> = RefCell::new(WasmClientRuntime::new());
        static RENDERER_STATE: RefCell<Option<kr_render::KrRenderer>> = RefCell::new(None);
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

    /// Attach the real `kr_render::KrRenderer` (wgpu WebGPU/WebGL2) to `<canvas id="canvas_id">`.
    #[wasm_bindgen]
    pub async fn init_3d_renderer(canvas_id: &str) -> Result<JsValue, JsValue> {
        use wasm_bindgen::JsCast;
        let window = web_sys::window()
            .ok_or_else(|| JsValue::from_str("window is unavailable"))?;
        let doc = window
            .document()
            .ok_or_else(|| JsValue::from_str("document is unavailable"))?;
        let el = doc
            .get_element_by_id(canvas_id)
            .ok_or_else(|| JsValue::from_str(&format!("canvas element '#{canvas_id}' not found")))?;
        let canvas: web_sys::HtmlCanvasElement = el
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .map_err(|_| JsValue::from_str(&format!("element '#{canvas_id}' is not a canvas")))?;

        let width = canvas.width().max(1);
        let height = canvas.height().max(1);
        // Probe WebGPU adapter availability BEFORE calling create_surface(Canvas),
        // because canvas.getContext("webgpu") permanently locks the HTMLCanvasElement
        // and prevents a subsequent WebGL2 getContext("webgl2") fallback.
        let webgpu_probe = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::BROWSER_WEBGPU,
            ..Default::default()
        });
        let has_webgpu_adapter = webgpu_probe
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
            })
            .await
            .is_some();

        let backends = if has_webgpu_adapter {
            wgpu::Backends::BROWSER_WEBGPU
        } else {
            log("[kr-app] no WebGPU adapter available; using WebGL2 (GL) backend");
            wgpu::Backends::GL
        };
        let renderer = kr_render::KrRenderer::new_with_target_backends_async(
            wgpu::SurfaceTarget::Canvas(canvas),
            backends,
            width,
            height,
        )
        .await
        .map_err(|e| JsValue::from_str(&format!("KrRenderer init failed ({backends:?}): {e}")))?;

        let info = renderer.adapter_info().clone();
        let has_ttf = renderer.has_ttf_font();
        let (rw, rh) = renderer.size();

        RENDERER_STATE.with(|r| {
            *r.borrow_mut() = Some(renderer);
        });
        WORKER_STATE.with(|state| {
            let mut st = state.borrow_mut();
            if !st.initialized {
                let hooks_installed = st.hooks_installed;
                st.start(WorkerInit {
                    width: rw,
                    height: rh,
                    dpr: 1.0,
                    base_url: None,
                    hooks_installed,
                });
            } else {
                st.width = rw;
                st.height = rh;
            }
        });
        CONSOLE_STATE.with(|c| {
            c.borrow_mut().log(
                ConsoleLogLevel::Info,
                format!(
                    "KrRenderer attached ({:?}, {}, {}x{}, ttf={})",
                    info.backend, info.name, rw, rh, has_ttf
                ),
            );
        });

        let _ = render_3d_frame(FIXED_STEP_DT_SEC);

        let result = Object::new();
        set_prop(&result, "backend", JsValue::from_str(&format!("{:?}", info.backend)));
        set_prop(&result, "adapterName", JsValue::from_str(&info.name));
        set_prop(&result, "width", JsValue::from_f64(rw as f64));
        set_prop(&result, "height", JsValue::from_f64(rh as f64));
        set_prop(&result, "hasTtfFont", JsValue::from_bool(has_ttf));
        Ok(result.into())
    }

    /// Step `SimEngine` (with `ClientPredictionIntent` drain + `AutoBhopState` + `sync_network`
    /// prediction) and render the 3D world + HUD + `DevConsole` overlay through `KrRenderer`.
    #[wasm_bindgen]
    pub fn render_3d_frame(dt_sec: f64) -> bool {
        let clamped_dt = clamp_dt_sec(dt_sec);
        let (elapsed_sec, width, height) = WORKER_STATE.with(|ws| {
            let mut st = ws.borrow_mut();
            if !st.initialized {
                st.start(WorkerInit::default());
            }
            let _ = st.step_tick_dt(clamped_dt);
            let (sw, sh) = st.scaled_canvas_size();
            (st.elapsed_sec as f32, sw, sh)
        });

        let fps = (1.0 / clamped_dt as f32).clamp(1.0, 999.0);
        let ui_and_render = CONSOLE_STATE.with(|c| {
            let mut con = c.borrow_mut();
            WORKER_STATE.with(|ws| {
                let mut worker = ws.borrow_mut();
                CLIENT_RUNTIME.with(|rt_cell| {
                    let mut rt = rt_cell.borrow_mut();
                    rt.step_sim_and_predict(clamped_dt as f32, &mut con, &mut worker);

                    RENDERER_STATE.with(|r_cell| {
                        let mut r_opt = r_cell.borrow_mut();
                        let Some(renderer) = r_opt.as_mut() else {
                            let ui = build_wasm_hud_ui(
                                &rt.sim,
                                &con,
                                width as f32,
                                height as f32,
                                fps,
                                elapsed_sec,
                                rt.show_fps,
                                rt.net_seq,
                            );
                            rt.last_ui_quads = ui.quads.len();
                            rt.last_ui_texts = ui.texts.len();
                            return false;
                        };
                        let (rw, rh) = renderer.size();
                        let ui = build_wasm_hud_ui(
                            &rt.sim,
                            &con,
                            rw as f32,
                            rh as f32,
                            fps,
                            elapsed_sec,
                            rt.show_fps,
                            rt.net_seq,
                        );
                        rt.last_ui_quads = ui.quads.len();
                        rt.last_ui_texts = ui.texts.len();
                        match renderer.render_frame_to_surface(
                            &rt.sim,
                            &ui,
                            rt.lobby_mode,
                            rt.lobby_angle,
                        ) {
                            Ok(()) => true,
                            Err(err) => {
                                warn(&format!("[kr-app] render_frame_to_surface error: {err}"));
                                false
                            }
                        }
                    })
                })
            })
        });
        ui_and_render
    }

    /// Dispatch a DOM keyboard event (`code`, `key`, `down`) through the unified app keyboard
    /// path (`ModManager` -> `DevConsole` -> `SimEngine`).
    #[wasm_bindgen]
    pub fn wasm_key_event(code: &str, key: &str, down: bool) -> String {
        CONSOLE_STATE.with(|c| {
            let mut con = c.borrow_mut();
            WORKER_STATE.with(|ws| {
                let mut worker = ws.borrow_mut();
                CLIENT_RUNTIME.with(|rt_cell| {
                    rt_cell
                        .borrow_mut()
                        .handle_key_event(&mut con, &mut worker, code, key, down)
                })
            })
        })
    }

    /// Return live JSON state of `KrRenderer`, `SimEngine`, `DevConsole`, `AutoBhopState`,
    /// and `sync_network` client prediction.
    #[wasm_bindgen]
    pub fn sim_state_json() -> String {
        let (renderer_ready, has_ttf, rw, rh) = RENDERER_STATE.with(|r| {
            if let Some(ren) = r.borrow().as_ref() {
                let (w, h) = ren.size();
                (true, ren.has_ttf_font(), w, h)
            } else {
                (false, false, 0, 0)
            }
        });
        let (console_open, bhop_mode) = CONSOLE_STATE.with(|c| {
            let con = c.borrow();
            (con.open, con.mods.config.bhop_mode.short_name().to_string())
        });
        CLIENT_RUNTIME.with(|rt_cell| {
            let rt = rt_cell.borrow();
            let p = rt.sim.local_player();
            let chats: Vec<String> = rt
                .pending_server_chats
                .iter()
                .map(|s| format!("\"{}\"", json_escape(s)))
                .collect();
            let intents: Vec<String> = rt
                .last_applied_intents
                .iter()
                .map(|s| format!("\"{}\"", json_escape(s)))
                .collect();
            format!(
                "{{\"rendererReady\":{},\"hasTtfFont\":{},\"renderSize\":[{},{}],\"consoleOpen\":{},\"bhopMode\":\"{}\",\"map\":\"{}\",\"pos\":[{:.3},{:.3},{:.3}],\"vel\":[{:.3},{:.3},{:.3}],\"onGround\":{},\"jump\":{},\"crouch\":{},\"netSeq\":{},\"predictedPackets\":{},\"uiQuads\":{},\"uiTexts\":{},\"shadows\":{},\"showFps\":{},\"pendingServerChats\":[{}],\"lastAppliedIntents\":[{}]}}",
                renderer_ready,
                has_ttf,
                rw,
                rh,
                console_open,
                json_escape(&bhop_mode),
                json_escape(&rt.map_name),
                p.pos.x,
                p.pos.y,
                p.pos.z,
                p.vel.x,
                p.vel.y,
                p.vel.z,
                rt.last_on_ground,
                rt.last_sim_input.jump,
                rt.last_sim_input.crouch,
                rt.net_seq,
                rt.predicted_packets_sent,
                rt.last_ui_quads,
                rt.last_ui_texts,
                rt.shadows,
                rt.show_fps,
                chats.join(","),
                intents.join(","),
            )
        })
    }

    /// Advance the fixed-step worker tick state, step `SimEngine` + `KrRenderer`,
    /// and emit `worker:tick` hook events.
    #[wasm_bindgen]
    pub fn loop_tick() {
        let rendered = render_3d_frame(FIXED_STEP_DT_SEC);
        let emit_payload = WORKER_STATE.with(|state| {
            let st = state.borrow();
            if !st.initialized || !st.running || st.paused || st.hidden || !st.hooks_installed {
                return None;
            }
            let payload = Object::new();
            set_prop(&payload, "tick", JsValue::from_f64(st.tick_count as f64));
            set_prop(&payload, "frame", JsValue::from_f64(st.frame_count as f64));
            set_prop(&payload, "dt", JsValue::from_f64(st.last_dt_sec));
            set_prop(&payload, "elapsed", JsValue::from_f64(st.elapsed_sec));
            set_prop(&payload, "rendered3d", JsValue::from_bool(rendered));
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
        if let WorkerMessage::Input {
            ref kind,
            ref key,
            down,
            ..
        } = parsed
        {
            if kind == "keydown" || kind == "keyup" {
                if let Some(code_str) = key.as_deref() {
                    let _ = wasm_key_event(code_str, code_str, down);
                }
            }
        }
        let hook_event = WORKER_STATE.with(|state| {
            let mut st = state.borrow_mut();
            st.enqueue_message(parsed);
            let outcomes = st.drain_messages();
            for outcome in &outcomes {
                if let DispatchOutcome::Resized { .. } = outcome {
                    let (scaled_w, scaled_h) = st.scaled_canvas_size();
                    RENDERER_STATE.with(|r| {
                        if let Some(ren) = r.borrow_mut().as_mut() {
                            ren.resize(scaled_w, scaled_h);
                        }
                    });
                }
            }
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
    init_3d_renderer, is_threaded_build, loop_tick, mod_bhop_tick, mod_get_bhop, mod_key_press,
    mod_set_bhop, on_message, render_3d_frame, sim_state_json, start_worker, wasm_key_event,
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

    #[test]
    fn runtime_keyboard_console_overlay_and_prediction_intent_drain() {
        let mut rt = WasmClientRuntime::new();
        let mut con = DevConsole::new();
        con.open = false;
        let mut worker = WorkerState::new();
        worker.start(WorkerInit::default());

        assert!(!con.open);
        let ui_closed = build_wasm_hud_ui(&rt.sim, &con, 1280.0, 720.0, 60.0, 0.1, true, rt.net_seq);
        let res_open = rt.handle_key_event(&mut con, &mut worker, "Backquote", "`", true);
        assert_eq!(res_open, "ToggleConsole");
        assert!(con.open);

        let ui_open = build_wasm_hud_ui(&rt.sim, &con, 1280.0, 720.0, 60.0, 0.1, true, rt.net_seq);
        assert!(ui_open.quads.len() > ui_closed.quads.len());
        assert!(ui_open.texts.len() > ui_closed.texts.len());

        // Close with F10, enable bhop via console command, and verify SimEngine + sync_network prediction
        let res_close = rt.handle_key_event(&mut con, &mut worker, "F10", "F10", true);
        assert_eq!(res_close, "ToggleConsole");
        assert!(!con.open);

        let _ = con.submit_headless("bhop auto");
        let _ = con.submit_headless("map sandstorm");
        let _ = rt.handle_key_event(&mut con, &mut worker, "KeyW", "w", true);
        let _ = rt.handle_key_event(&mut con, &mut worker, "Space", " ", true);
        for _ in 0..6 {
            rt.step_sim_and_predict(FIXED_STEP_DT_SEC as f32, &mut con, &mut worker);
        }

        assert_eq!(rt.map_name, "sandstorm");
        assert_eq!(con.mods.config.bhop_mode.short_name(), "auto");
        assert_eq!(rt.net_seq, 6);
        assert_eq!(rt.predicted_packets_sent, 6);
        assert!(rt.sim.local_player().pos.y > 0.1 || rt.sim.local_player().vel.y > 0.0);
    }
}
