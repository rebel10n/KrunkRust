//! Real in-game developer console backed by `kr-ui`'s real DOM + CSS engine
//! (`body.html`, `ua.kst`, `frvr.kst`, `io.kst`, `main.css`) and the real
//! command set recovered from `krunker-linux` and `_meta/ida-playable/`.

pub mod bhop;
pub mod commands;
pub mod console;
pub mod font;
pub mod history;
pub mod mods;
pub mod overlay;

pub use bhop::{
    BhopConfig, BhopController, BhopFrameInput, BhopFrameOutput, BhopGate, BhopTriggerMode,
    JumpDecision, StrafeDirection, BHOP_CONFIG_LOCATION, DEFAULT_BHOP_TOGGLE_KEY,
};
pub use commands::{
    ClientPredictionIntent, CommandKind, CommandOutcome, CommandRegistry, CommandSpec, ModCommand,
};
pub use console::{
    ConsoleLogLevel, ConsoleLogLine, DevConsole, CONSOLE_HINTS_ID, REAL_CHAT_INPUT_ID,
    REAL_CHAT_LIST_ID, REAL_DEBUG_STATS_ID, REAL_UI_BASE_ID,
};
pub use history::CommandHistory;
pub use mods::{
    format_key_bind, AutoBhopState, BhopMode, KeybindSlot, ModAction, ModConfig, ModManager,
    MODS_BHOP_MODE_ROW_ID, MODS_BIND_BHOP_ID, MODS_BIND_CYCLE_ID, MODS_BIND_DEV_CONSOLE_ID,
    MODS_CONTROLS_ROOT_ID, MODS_DEV_CONSOLE_ROW_ID, MODS_FORCE_OFFLINE_ROW_ID,
    MODS_SETTINGS_ROOT_ID,
};
pub use overlay::{
    build_bitmap_quads, build_draw_list, render_rgba8, ConsoleConfig as OverlayConfig, InputLine,
    LogEntry, LogLevel, OverlayDrawList, OverlayLayout, OverlayQuad, OverlayText,
};
