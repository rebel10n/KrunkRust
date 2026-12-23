//! Zero-overhead cross-platform engine hook registry and `#[repr(C)]` FFI ABI.
//!
//! When no hooks are registered, every dispatch method exits after a single
//! `Ordering::Relaxed` atomic boolean check (`has_hooks`). Both native desktop
//! plugins (Rust closures or `extern "C"` function pointers) and `wasm32`
//! bridges share the exact same `#[repr(C)]` tap structures.

use crate::chams::{ChamsConfig, ChamsMaterialState, ChamsPass};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// Unique handle returned when registering a hook.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct HookId(pub u64);

/// Packet tap direction constant: server -> client.
pub const PACKET_DIR_RECV: u8 = 0;
/// Packet tap direction constant: client -> server.
pub const PACKET_DIR_SEND: u8 = 1;

/// `#[repr(C)]` snapshot of a player entity for ESP, aimbot, triggerbot, bhop, and chams.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct PlayerTapView {
    pub id: i32,
    pub is_local: u8,
    pub is_enemy: u8,
    pub is_alive: u8,
    pub on_ground: u8,
    pub on_wall: u8,
    pub did_jump: u8,
    pub can_see: u8,
    pub class_index: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub height: f32,
    pub crouch_val: f32,
    pub health: f32,
    pub max_health: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub recoil_anim_y: f32,
    pub weapon_index: i32,
    pub weapon_no_aim: u8,
    pub weapon_non_auto: u8,
    pub _pad: [u8; 2],
}

/// `#[repr(C)]` mutable per-tick input vector mirroring Krunker's `iInputs` layout.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct InputTapState {
    pub frame: i32,
    pub delta: f32,
    pub x_dir: f32,
    pub y_dir: f32,
    pub move_dir: i32,
    pub shoot: u8,
    pub scope: u8,
    pub jump: u8,
    pub reload: u8,
    pub crouch: u8,
    pub weapon_scroll: i8,
    pub weapon_swap: i8,
    pub move_lock: u8,
    /// Set to `1` by a hook to block the input packet from being sent.
    pub block_input: u8,
    pub _pad: [u8; 3],
}

/// `#[repr(C)]` per-player render tap combining player kinematics and chams flags.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct RenderPlayerTap {
    pub player: PlayerTapView,
    pub chams: ChamsMaterialState,
    pub hide_mesh: u8,
    pub force_visible: u8,
    pub _pad: [u8; 2],
}

/// `#[repr(C)]` 2D overlay render context for ESP boxes, tracers, healthbars, watermark, and HUD.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct OverlayTapContext {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub fps: f32,
    pub time_sec: f32,
    pub is_in_menu: u8,
    pub is_end_screen: u8,
    pub spectating: u8,
    pub _pad: u8,
    pub player_count: u32,
}

/// `#[repr(C)]` WebSocket / network packet tap view for send and receive interception.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PacketTapView {
    /// `PACKET_DIR_RECV` (0) or `PACKET_DIR_SEND` (1).
    pub direction: u8,
    /// Set to `1` by a hook to swallow/drop the packet.
    pub drop: u8,
    /// Set to `1` by a hook if the payload was mutated in place.
    pub modified: u8,
    pub _pad: u8,
    pub data_ptr: *const u8,
    pub data_len: usize,
}

impl Default for PacketTapView {
    fn default() -> Self {
        Self {
            direction: PACKET_DIR_RECV,
            drop: 0,
            modified: 0,
            _pad: 0,
            data_ptr: core::ptr::null(),
            data_len: 0,
        }
    }
}

/// `#[repr(C)]` per-frame game state tap for nametags, wallbangs, third-person, and cosmetics.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct GameStateTap {
    pub tick: u64,
    pub time_sec: f32,
    pub player_count: u32,
    pub third_person: u8,
    pub nametags_override: u8,
    pub wallbang_override: u8,
    pub skin_hack: u8,
    pub hide_clouds: u8,
    pub no_ads_fov_mlt: u8,
    pub auto_spawn: u8,
    pub _pad: u8,
}

/// `#[repr(C)]` engine settings tap (FPS counter, skybox/sky color, map overrides).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct SettingsTapView {
    pub show_fps: u8,
    pub force_show_fps: u8,
    pub hide_visuals_end_screen: u8,
    pub sky_color_override: u8,
    pub sky_color_rgba: [f32; 4],
    pub map_overrides: u8,
    pub _pad: [u8; 3],
    pub map_overrides_hue: f32,
    pub skybox_hue: f32,
}

/// C ABI callback signatures for native shared-library plugins.
pub type VoidHookFn = extern "C" fn();
pub type GameStateHookFn = extern "C" fn(*mut GameStateTap);
pub type InputHookFn = extern "C" fn(*mut InputTapState);
pub type RenderPlayerHookFn = extern "C" fn(*mut RenderPlayerTap);
pub type OverlayRenderHookFn = extern "C" fn(*mut OverlayTapContext);
pub type PacketHookFn = extern "C" fn(*mut PacketTapView);
pub type SettingsHookFn = extern "C" fn(*mut SettingsTapView);

enum VoidCallback {
    FnPtr(VoidHookFn),
    Closure(Box<dyn FnMut() + Send>),
}

enum TypedCallback<T> {
    FnPtr(extern "C" fn(*mut T)),
    Closure(Box<dyn FnMut(&mut T) + Send>),
}

struct VoidEntry {
    id: HookId,
    cb: VoidCallback,
}

struct TypedEntry<T> {
    id: HookId,
    cb: TypedCallback<T>,
}

/// Zero-overhead hook registry covering every engine lifecycle, input, render,
/// overlay, network, and settings tap point.
pub struct HookRegistry {
    has_hooks: AtomicBool,
    next_id: AtomicU64,
    chams: ChamsPass,
    before_game: Vec<VoidEntry>,
    after_game: Vec<VoidEntry>,
    on_game_state: Vec<TypedEntry<GameStateTap>>,
    on_input: Vec<TypedEntry<InputTapState>>,
    on_render_player: Vec<TypedEntry<RenderPlayerTap>>,
    on_overlay_render: Vec<TypedEntry<OverlayTapContext>>,
    on_packet_send: Vec<TypedEntry<PacketTapView>>,
    on_packet_recv: Vec<TypedEntry<PacketTapView>>,
    on_settings: Vec<TypedEntry<SettingsTapView>>,
}

impl Default for HookRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl HookRegistry {
    pub fn new() -> Self {
        Self {
            has_hooks: AtomicBool::new(false),
            next_id: AtomicU64::new(1),
            chams: ChamsPass::default(),
            before_game: Vec::new(),
            after_game: Vec::new(),
            on_game_state: Vec::new(),
            on_input: Vec::new(),
            on_render_player: Vec::new(),
            on_overlay_render: Vec::new(),
            on_packet_send: Vec::new(),
            on_packet_recv: Vec::new(),
            on_settings: Vec::new(),
        }
    }

    /// Single-instruction fast-path check. Returns `false` when zero hooks are installed.
    #[inline(always)]
    pub fn has_hooks(&self) -> bool {
        self.has_hooks.load(Ordering::Relaxed)
    }

    /// Total number of registered hooks across all tables.
    pub fn hook_count(&self) -> usize {
        self.before_game.len()
            + self.after_game.len()
            + self.on_game_state.len()
            + self.on_input.len()
            + self.on_render_player.len()
            + self.on_overlay_render.len()
            + self.on_packet_send.len()
            + self.on_packet_recv.len()
            + self.on_settings.len()
    }

    #[inline]
    fn alloc_id(&self) -> HookId {
        HookId(self.next_id.fetch_add(1, Ordering::Relaxed))
    }

    #[inline]
    fn sync_has_hooks(&self) {
        let active = self.hook_count() > 0;
        self.has_hooks.store(active, Ordering::Release);
    }

    // --- Chams accessors ---

    #[inline]
    pub fn chams(&self) -> &ChamsPass {
        &self.chams
    }

    #[inline]
    pub fn chams_config(&self) -> ChamsConfig {
        self.chams.config
    }

    #[inline]
    pub fn set_chams_config(&mut self, cfg: ChamsConfig) {
        self.chams.set_config(cfg);
    }

    #[inline]
    pub fn apply_chams(
        &self,
        is_enemy: bool,
        is_visible: bool,
        is_local: bool,
        time_sec: f32,
    ) -> ChamsMaterialState {
        self.chams
            .apply_player_material(is_enemy, is_visible, is_local, time_sec)
    }

    // --- Registration (Rust closures) ---

    pub fn register_before_game<F: FnMut() + Send + 'static>(&mut self, cb: F) -> HookId {
        let id = self.alloc_id();
        self.before_game.push(VoidEntry {
            id,
            cb: VoidCallback::Closure(Box::new(cb)),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_after_game<F: FnMut() + Send + 'static>(&mut self, cb: F) -> HookId {
        let id = self.alloc_id();
        self.after_game.push(VoidEntry {
            id,
            cb: VoidCallback::Closure(Box::new(cb)),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_game_state<F: FnMut(&mut GameStateTap) + Send + 'static>(
        &mut self,
        cb: F,
    ) -> HookId {
        let id = self.alloc_id();
        self.on_game_state.push(TypedEntry {
            id,
            cb: TypedCallback::Closure(Box::new(cb)),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_input<F: FnMut(&mut InputTapState) + Send + 'static>(
        &mut self,
        cb: F,
    ) -> HookId {
        let id = self.alloc_id();
        self.on_input.push(TypedEntry {
            id,
            cb: TypedCallback::Closure(Box::new(cb)),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_render_player<F: FnMut(&mut RenderPlayerTap) + Send + 'static>(
        &mut self,
        cb: F,
    ) -> HookId {
        let id = self.alloc_id();
        self.on_render_player.push(TypedEntry {
            id,
            cb: TypedCallback::Closure(Box::new(cb)),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_overlay_render<F: FnMut(&mut OverlayTapContext) + Send + 'static>(
        &mut self,
        cb: F,
    ) -> HookId {
        let id = self.alloc_id();
        self.on_overlay_render.push(TypedEntry {
            id,
            cb: TypedCallback::Closure(Box::new(cb)),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_packet_send<F: FnMut(&mut PacketTapView) + Send + 'static>(
        &mut self,
        cb: F,
    ) -> HookId {
        let id = self.alloc_id();
        self.on_packet_send.push(TypedEntry {
            id,
            cb: TypedCallback::Closure(Box::new(cb)),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_packet_recv<F: FnMut(&mut PacketTapView) + Send + 'static>(
        &mut self,
        cb: F,
    ) -> HookId {
        let id = self.alloc_id();
        self.on_packet_recv.push(TypedEntry {
            id,
            cb: TypedCallback::Closure(Box::new(cb)),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_settings<F: FnMut(&mut SettingsTapView) + Send + 'static>(
        &mut self,
        cb: F,
    ) -> HookId {
        let id = self.alloc_id();
        self.on_settings.push(TypedEntry {
            id,
            cb: TypedCallback::Closure(Box::new(cb)),
        });
        self.sync_has_hooks();
        id
    }

    // --- Registration (zero-allocation C ABI function pointers) ---

    pub fn register_before_game_fn(&mut self, cb: VoidHookFn) -> HookId {
        let id = self.alloc_id();
        self.before_game.push(VoidEntry {
            id,
            cb: VoidCallback::FnPtr(cb),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_after_game_fn(&mut self, cb: VoidHookFn) -> HookId {
        let id = self.alloc_id();
        self.after_game.push(VoidEntry {
            id,
            cb: VoidCallback::FnPtr(cb),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_game_state_fn(&mut self, cb: GameStateHookFn) -> HookId {
        let id = self.alloc_id();
        self.on_game_state.push(TypedEntry {
            id,
            cb: TypedCallback::FnPtr(cb),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_input_fn(&mut self, cb: InputHookFn) -> HookId {
        let id = self.alloc_id();
        self.on_input.push(TypedEntry {
            id,
            cb: TypedCallback::FnPtr(cb),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_render_player_fn(&mut self, cb: RenderPlayerHookFn) -> HookId {
        let id = self.alloc_id();
        self.on_render_player.push(TypedEntry {
            id,
            cb: TypedCallback::FnPtr(cb),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_overlay_render_fn(&mut self, cb: OverlayRenderHookFn) -> HookId {
        let id = self.alloc_id();
        self.on_overlay_render.push(TypedEntry {
            id,
            cb: TypedCallback::FnPtr(cb),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_packet_send_fn(&mut self, cb: PacketHookFn) -> HookId {
        let id = self.alloc_id();
        self.on_packet_send.push(TypedEntry {
            id,
            cb: TypedCallback::FnPtr(cb),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_packet_recv_fn(&mut self, cb: PacketHookFn) -> HookId {
        let id = self.alloc_id();
        self.on_packet_recv.push(TypedEntry {
            id,
            cb: TypedCallback::FnPtr(cb),
        });
        self.sync_has_hooks();
        id
    }

    pub fn register_settings_fn(&mut self, cb: SettingsHookFn) -> HookId {
        let id = self.alloc_id();
        self.on_settings.push(TypedEntry {
            id,
            cb: TypedCallback::FnPtr(cb),
        });
        self.sync_has_hooks();
        id
    }

    /// Remove a previously registered hook by its `HookId`. Returns `true` if found.
    pub fn unregister(&mut self, id: HookId) -> bool {
        let before = self.hook_count();
        self.before_game.retain(|e| e.id != id);
        self.after_game.retain(|e| e.id != id);
        self.on_game_state.retain(|e| e.id != id);
        self.on_input.retain(|e| e.id != id);
        self.on_render_player.retain(|e| e.id != id);
        self.on_overlay_render.retain(|e| e.id != id);
        self.on_packet_send.retain(|e| e.id != id);
        self.on_packet_recv.retain(|e| e.id != id);
        self.on_settings.retain(|e| e.id != id);
        let removed = self.hook_count() != before;
        if removed {
            self.sync_has_hooks();
        }
        removed
    }

    /// Remove all registered hooks and reset `has_hooks` to `false`.
    pub fn clear(&mut self) {
        self.before_game.clear();
        self.after_game.clear();
        self.on_game_state.clear();
        self.on_input.clear();
        self.on_render_player.clear();
        self.on_overlay_render.clear();
        self.on_packet_send.clear();
        self.on_packet_recv.clear();
        self.on_settings.clear();
        self.has_hooks.store(false, Ordering::Release);
    }

    // --- Hot-path dispatchers (single atomic fast-path when empty) ---

    #[inline]
    pub fn dispatch_before_game(&mut self) {
        if !self.has_hooks() || self.before_game.is_empty() {
            return;
        }
        for entry in &mut self.before_game {
            run_void(&mut entry.cb);
        }
    }

    #[inline]
    pub fn dispatch_after_game(&mut self) {
        if !self.has_hooks() || self.after_game.is_empty() {
            return;
        }
        for entry in &mut self.after_game {
            run_void(&mut entry.cb);
        }
    }

    #[inline]
    pub fn dispatch_game_state(&mut self, state: &mut GameStateTap) {
        if !self.has_hooks() || self.on_game_state.is_empty() {
            return;
        }
        for entry in &mut self.on_game_state {
            run_typed(&mut entry.cb, state);
        }
    }

    #[inline]
    pub fn dispatch_input(&mut self, input: &mut InputTapState) {
        if !self.has_hooks() || self.on_input.is_empty() {
            return;
        }
        for entry in &mut self.on_input {
            run_typed(&mut entry.cb, input);
        }
    }

    #[inline]
    pub fn dispatch_render_player(&mut self, tap: &mut RenderPlayerTap, time_sec: f32) {
        if self.chams.config.enabled {
            tap.chams = self.chams.apply_player_material(
                tap.player.is_enemy != 0,
                tap.player.can_see != 0,
                tap.player.is_local != 0,
                time_sec,
            );
        }
        if !self.has_hooks() || self.on_render_player.is_empty() {
            return;
        }
        for entry in &mut self.on_render_player {
            run_typed(&mut entry.cb, tap);
        }
    }

    #[inline]
    pub fn dispatch_overlay_render(&mut self, ctx: &mut OverlayTapContext) {
        if !self.has_hooks() || self.on_overlay_render.is_empty() {
            return;
        }
        for entry in &mut self.on_overlay_render {
            run_typed(&mut entry.cb, ctx);
        }
    }

    #[inline]
    pub fn dispatch_packet_send(&mut self, pkt: &mut PacketTapView) {
        pkt.direction = PACKET_DIR_SEND;
        if !self.has_hooks() || self.on_packet_send.is_empty() {
            return;
        }
        for entry in &mut self.on_packet_send {
            run_typed(&mut entry.cb, pkt);
            if pkt.drop != 0 {
                return;
            }
        }
    }

    #[inline]
    pub fn dispatch_packet_recv(&mut self, pkt: &mut PacketTapView) {
        pkt.direction = PACKET_DIR_RECV;
        if !self.has_hooks() || self.on_packet_recv.is_empty() {
            return;
        }
        for entry in &mut self.on_packet_recv {
            run_typed(&mut entry.cb, pkt);
            if pkt.drop != 0 {
                return;
            }
        }
    }

    #[inline]
    pub fn dispatch_settings(&mut self, settings: &mut SettingsTapView) {
        if !self.has_hooks() || self.on_settings.is_empty() {
            return;
        }
        for entry in &mut self.on_settings {
            run_typed(&mut entry.cb, settings);
        }
    }
}

#[inline]
fn run_void(cb: &mut VoidCallback) {
    match cb {
        VoidCallback::FnPtr(f) => f(),
        VoidCallback::Closure(f) => f(),
    }
}

#[inline]
fn run_typed<T>(cb: &mut TypedCallback<T>, arg: &mut T) {
    match cb {
        TypedCallback::FnPtr(f) => f(arg as *mut T),
        TypedCallback::Closure(f) => f(arg),
    }
}

static GLOBAL_HAS_HOOKS: AtomicBool = AtomicBool::new(false);
static GLOBAL_REGISTRY: OnceLock<Mutex<HookRegistry>> = OnceLock::new();

/// Access the process-wide `HookRegistry` singleton.
pub fn global_registry() -> &'static Mutex<HookRegistry> {
    GLOBAL_REGISTRY.get_or_init(|| Mutex::new(HookRegistry::new()))
}

/// Lock-free single-instruction check for whether any global hook is active.
#[inline(always)]
pub fn global_has_hooks() -> bool {
    GLOBAL_HAS_HOOKS.load(Ordering::Relaxed)
}

/// Run a closure with mutable access to the global `HookRegistry`, keeping the
/// lock-free `GLOBAL_HAS_HOOKS` flag synchronized.
pub fn with_global_registry<R>(f: impl FnOnce(&mut HookRegistry) -> R) -> R {
    let mut guard = global_registry()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let out = f(&mut guard);
    GLOBAL_HAS_HOOKS.store(guard.has_hooks(), Ordering::Release);
    out
}
