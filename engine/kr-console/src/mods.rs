//! Pure-Rust port of the `krunk.io` mod suite (Developer Console toggle, Auto Bhop,
//! Cycle Map, keybind capture, session binds, and Settings / Change Controls DOM rows).
//!
//! Zero JavaScript injection: `AutoBhopState` ticks on real movement/grounded/air state
//! and produces real `(jump, crouch)` inputs for `kr-sim`, and `ModManager` mounts
//! native DOM rows directly into `kr-ui`'s `KrUiDocument`.

use kr_ui::kr_document::KrUiDocument;

/// Default real settings/controls modal container in shipped `ui/body.html`.
pub const REAL_MENU_WINDOW_ID: &str = "menuWindow";
/// Fallback HUD root container in shipped `ui/body.html`.
pub const REAL_MODS_FALLBACK_ROOT_ID: &str = "uiBase";

/// DOM IDs for the mounted Settings and Change Controls mod rows.
pub const MODS_SETTINGS_ROOT_ID: &str = "krModsSettings";
pub const MODS_FORCE_OFFLINE_ROW_ID: &str = "krModForceOffline";
pub const MODS_DEV_CONSOLE_ROW_ID: &str = "krModDevConsoleEnabled";
pub const MODS_BHOP_MODE_ROW_ID: &str = "krModBhopMode";
pub const MODS_CONTROLS_ROOT_ID: &str = "krModsControls";
pub const MODS_BIND_DEV_CONSOLE_ID: &str = "krModBindDevConsole";
pub const MODS_BIND_BHOP_ID: &str = "krModBindBhop";
pub const MODS_BIND_CYCLE_ID: &str = "krModBindCycle";

/// Auto Bhop operating modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BhopMode {
    #[default]
    Off,
    AutoJump,
    SlideHop,
    AutoSlide,
}

impl BhopMode {
    /// Cycle to the next Bhop mode in order: Off -> AutoJump -> SlideHop -> AutoSlide -> Off.
    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::AutoJump,
            Self::AutoJump => Self::SlideHop,
            Self::SlideHop => Self::AutoSlide,
            Self::AutoSlide => Self::Off,
        }
    }

    /// Parse a mode name or numeric index from console/chat commands.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" | "0" | "disabled" | "false" | "none" => Some(Self::Off),
            "jump" | "1" | "autojump" | "auto_jump" | "always" => Some(Self::AutoJump),
            "slide" | "2" | "slidehop" | "slide_hop" => Some(Self::SlideHop),
            "auto" | "3" | "autoslide" | "auto_slide" | "hold" => Some(Self::AutoSlide),
            _ => None,
        }
    }

    /// Human-readable label shown in Settings and notifications.
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::AutoJump => "Auto Jump",
            Self::SlideHop => "Slide Hop",
            Self::AutoSlide => "Auto Slide",
        }
    }

    /// Short CLI/console token for this mode.
    pub fn short_name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::AutoJump => "jump",
            Self::SlideHop => "slide",
            Self::AutoSlide => "auto",
        }
    }
}

/// Real-time Auto Bhop input state machine driving `(jump, crouch)` for `kr-sim`.
#[derive(Debug, Clone)]
pub struct AutoBhopState {
    pub mode: BhopMode,
    jump_pulse: bool,
    did_crouch: bool,
    air_ticks: u32,
    fall_threshold: f32,
}

impl Default for AutoBhopState {
    fn default() -> Self {
        Self::new(BhopMode::Off)
    }
}

impl AutoBhopState {
    pub fn new(mode: BhopMode) -> Self {
        Self {
            mode,
            jump_pulse: false,
            did_crouch: false,
            air_ticks: 0,
            fall_threshold: -0.01,
        }
    }

    pub fn reset(&mut self) {
        self.jump_pulse = false;
        self.did_crouch = false;
        self.air_ticks = 0;
    }

    pub fn set_mode(&mut self, mode: BhopMode) {
        self.mode = mode;
        if mode == BhopMode::Off {
            self.reset();
        }
    }

    pub fn cycle_mode(&mut self) -> BhopMode {
        let next = self.mode.cycle();
        self.set_mode(next);
        next
    }

    /// Advance one fixed-timestep simulation tick and return `(jump, crouch)` for `SimInput`.
    ///
    /// - `moving`: true when directional movement keys are pressed.
    /// - `on_ground`: true when the local player is supported on ground.
    /// - `vel_y`: vertical velocity from `kr-sim` (negative while falling).
    /// - `jump_held`: raw player jump input.
    /// - `crouch_held`: raw player crouch input.
    pub fn tick(
        &mut self,
        moving: bool,
        on_ground: bool,
        vel_y: f32,
        jump_held: bool,
        crouch_held: bool,
    ) -> (bool, bool) {
        if self.mode == BhopMode::Off {
            self.reset();
            return (jump_held, crouch_held);
        }

        let active_hop = moving || jump_held;
        let jump = if active_hop {
            if on_ground {
                if self.air_ticks > 0 {
                    // Immediate rising-edge hop on the landing frame.
                    self.air_ticks = 0;
                    self.jump_pulse = true;
                } else {
                    self.jump_pulse = !self.jump_pulse;
                }
                self.jump_pulse
            } else {
                self.air_ticks = self.air_ticks.saturating_add(1);
                self.jump_pulse = false;
                false
            }
        } else {
            self.jump_pulse = false;
            if on_ground {
                self.air_ticks = 0;
            }
            false
        };

        let crouch = match self.mode {
            BhopMode::Off => crouch_held,
            BhopMode::AutoJump => {
                self.did_crouch = false;
                crouch_held
            }
            BhopMode::SlideHop => {
                if on_ground && !jump && crouch_held {
                    self.did_crouch = true;
                    true
                } else {
                    let will_crouch = !on_ground && vel_y < self.fall_threshold;
                    self.did_crouch = will_crouch;
                    will_crouch
                }
            }
            BhopMode::AutoSlide => {
                if moving {
                    if on_ground && !jump {
                        self.did_crouch = true;
                        true
                    } else if !on_ground && vel_y < self.fall_threshold {
                        self.did_crouch = true;
                        true
                    } else {
                        self.did_crouch = false;
                        false
                    }
                } else {
                    self.did_crouch = false;
                    crouch_held
                }
            }
        };

        (jump, crouch)
    }
}

/// Configurable mod settings matching `ui_mods.c` defaults.
#[derive(Debug, Clone, PartialEq)]
pub struct ModConfig {
    pub dev_console_enabled: bool,
    pub force_offline: bool,
    pub dev_console_key: String,
    pub bhop_key: String,
    pub cycle_key: String,
    pub bhop_mode: BhopMode,
    pub resolution_scale: f32,
    pub shadows_enabled: bool,
    pub show_fps: bool,
}

impl Default for ModConfig {
    fn default() -> Self {
        Self {
            dev_console_enabled: true,
            force_offline: true,
            dev_console_key: "Backquote".to_string(),
            bhop_key: "KeyB".to_string(),
            cycle_key: "F8".to_string(),
            bhop_mode: BhopMode::Off,
            resolution_scale: 1.0,
            shadows_enabled: true,
            show_fps: true,
        }
    }
}

/// Mod keybind slots that support interactive "Press any Key" capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeybindSlot {
    DevConsole,
    BhopMode,
    CycleMap,
}

/// High-level action produced when `ModManager` processes a key press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModAction {
    None,
    CapturedBind { slot: KeybindSlot, code: String },
    CaptureCancelled,
    ToggleConsole,
    CycleBhop(BhopMode),
    CycleMap,
    RunBoundCommand(String),
}

/// Format a Web `KeyboardEvent.code` string for the Change Controls UI (ports `ui_mods_format_key_bind`).
pub fn format_key_bind(code: &str) -> String {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return "Unbound".to_string();
    }
    match trimmed {
        "Backquote" => return "`".to_string(),
        "Minus" => return "-".to_string(),
        "Equal" => return "=".to_string(),
        "BracketLeft" => return "[".to_string(),
        "BracketRight" => return "]".to_string(),
        "Backslash" => return "\\".to_string(),
        "Semicolon" => return ";".to_string(),
        "Quote" => return "'".to_string(),
        "Comma" => return ",".to_string(),
        "Period" => return ".".to_string(),
        "Slash" => return "/".to_string(),
        "Space" => return "Space".to_string(),
        "Escape" => return "Esc".to_string(),
        "ArrowUp" => return "Up".to_string(),
        "ArrowDown" => return "Down".to_string(),
        "ArrowLeft" => return "Left".to_string(),
        "ArrowRight" => return "Right".to_string(),
        _ => {}
    }
    if let Some(rest) = trimmed.strip_prefix("Key") {
        if rest.len() == 1 && rest.as_bytes()[0].is_ascii_uppercase() {
            return rest.to_string();
        }
    }
    if let Some(rest) = trimmed.strip_prefix("Digit") {
        if rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit() {
            return rest.to_string();
        }
    }
    if let Some(rest) = trimmed.strip_prefix("Numpad") {
        if rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit() {
            return format!("Num {rest}");
        }
    }
    let mut out = String::with_capacity(trimmed.len() + 4);
    let bytes = trimmed.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && b.is_ascii_uppercase() {
            let prev = bytes[i - 1];
            if prev.is_ascii_lowercase() || prev.is_ascii_digit() {
                out.push(' ');
            }
        }
        out.push(b as char);
    }
    out
}

/// Manages `krunk.io` mod configuration, Auto Bhop, keybind capture, session binds,
/// and Settings / Change Controls DOM rows inside `KrUiDocument`.
#[derive(Debug, Clone)]
pub struct ModManager {
    pub config: ModConfig,
    pub bhop: AutoBhopState,
    pub session_binds: Vec<(String, String)>,
    capturing: Option<KeybindSlot>,
    settings_mounted: bool,
}

impl Default for ModManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ModManager {
    pub fn new() -> Self {
        let config = ModConfig::default();
        let bhop = AutoBhopState::new(config.bhop_mode);
        Self {
            config,
            bhop,
            session_binds: Vec::new(),
            capturing: None,
            settings_mounted: false,
        }
    }

    pub fn is_settings_mounted(&self) -> bool {
        self.settings_mounted
    }

    pub fn is_capturing(&self) -> bool {
        self.capturing.is_some()
    }

    pub fn capturing_slot(&self) -> Option<KeybindSlot> {
        self.capturing
    }

    pub fn begin_capture(&mut self, slot: KeybindSlot) {
        if self.capturing.is_none() {
            self.capturing = Some(slot);
        }
    }

    pub fn cancel_capture(&mut self) {
        self.capturing = None;
    }

    pub fn set_slot_bind(&mut self, slot: KeybindSlot, code: &str) {
        let val = code.trim().to_string();
        match slot {
            KeybindSlot::DevConsole => self.config.dev_console_key = val,
            KeybindSlot::BhopMode => self.config.bhop_key = val,
            KeybindSlot::CycleMap => self.config.cycle_key = val,
        }
    }

    pub fn unbind_slot(&mut self, slot: KeybindSlot) {
        self.set_slot_bind(slot, "");
    }

    pub fn slot_bind(&self, slot: KeybindSlot) -> &str {
        match slot {
            KeybindSlot::DevConsole => &self.config.dev_console_key,
            KeybindSlot::BhopMode => &self.config.bhop_key,
            KeybindSlot::CycleMap => &self.config.cycle_key,
        }
    }

    pub fn set_bhop_mode(&mut self, mode: BhopMode) {
        self.config.bhop_mode = mode;
        self.bhop.set_mode(mode);
    }

    pub fn cycle_bhop_mode(&mut self) -> BhopMode {
        let next = self.bhop.cycle_mode();
        self.config.bhop_mode = next;
        next
    }

    pub fn bind_key(&mut self, key: &str, command: &str) {
        let key_clean = key.trim();
        let cmd_clean = command.trim();
        if key_clean.is_empty() || cmd_clean.is_empty() {
            return;
        }
        if let Some(entry) = self
            .session_binds
            .iter_mut()
            .find(|(k, _)| k.eq_ignore_ascii_case(key_clean))
        {
            entry.1 = cmd_clean.to_string();
        } else {
            self.session_binds
                .push((key_clean.to_string(), cmd_clean.to_string()));
        }
    }

    pub fn get_bind(&self, key: &str) -> Option<&str> {
        let key_clean = key.trim();
        if key_clean.is_empty() {
            return None;
        }
        self.session_binds
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key_clean))
            .map(|(_, v)| v.as_str())
    }

    pub fn unbind_key(&mut self, key: &str) -> bool {
        let key_clean = key.trim();
        let before = self.session_binds.len();
        self.session_binds
            .retain(|(k, _)| !k.eq_ignore_ascii_case(key_clean));
        self.session_binds.len() < before
    }

    pub fn unbind_all(&mut self) -> usize {
        let count = self.session_binds.len();
        self.session_binds.clear();
        count
    }

    pub fn list_binds(&self) -> &[(String, String)] {
        &self.session_binds
    }

    /// Process a non-repeat key press (`KeyboardEvent.code`) and return any triggered mod action.
    pub fn on_key_press(&mut self, code: &str, console_open: bool, typing: bool) -> ModAction {
        if code.is_empty() {
            return ModAction::None;
        }

        if let Some(slot) = self.capturing.take() {
            if code.eq_ignore_ascii_case("Escape") {
                return ModAction::CaptureCancelled;
            }
            self.set_slot_bind(slot, code);
            return ModAction::CapturedBind {
                slot,
                code: code.to_string(),
            };
        }

        if self.config.dev_console_enabled
            && !self.config.dev_console_key.is_empty()
            && code.eq_ignore_ascii_case(&self.config.dev_console_key)
            && (!typing || console_open)
        {
            return ModAction::ToggleConsole;
        }

        if typing || console_open {
            return ModAction::None;
        }

        if !self.config.cycle_key.is_empty() && code.eq_ignore_ascii_case(&self.config.cycle_key) {
            return ModAction::CycleMap;
        }

        if !self.config.bhop_key.is_empty() && code.eq_ignore_ascii_case(&self.config.bhop_key) {
            let mode = self.cycle_bhop_mode();
            return ModAction::CycleBhop(mode);
        }

        if let Some(cmd) = self.get_bind(code) {
            return ModAction::RunBoundCommand(cmd.to_string());
        }

        ModAction::None
    }

    /// Mount Settings and Change Controls mod rows directly into `KrUiDocument`.
    pub fn mount_settings(&mut self, ui: &mut KrUiDocument) -> Result<(), String> {
        let parent_id = ui
            .doc
            .by_id(REAL_MENU_WINDOW_ID)
            .or_else(|| ui.doc.by_id(REAL_MODS_FALLBACK_ROOT_ID))
            .ok_or_else(|| {
                format!(
                    "missing settings container #{REAL_MENU_WINDOW_ID} and fallback #{REAL_MODS_FALLBACK_ROOT_ID}"
                )
            })?;

        if ui.doc.by_id(MODS_SETTINGS_ROOT_ID).is_none() {
            let settings_root = ui.doc.create_element(
                parent_id,
                "div",
                vec![
                    ("id".to_string(), MODS_SETTINGS_ROOT_ID.to_string()),
                    ("class".to_string(), "setBodH".to_string()),
                ],
            );

            ui.doc.create_element(
                settings_root,
                "div",
                vec![
                    ("id".to_string(), MODS_FORCE_OFFLINE_ROW_ID.to_string()),
                    ("class".to_string(), "settName".to_string()),
                    ("data-force-offline-setting".to_string(), "1".to_string()),
                ],
            );

            ui.doc.create_element(
                settings_root,
                "div",
                vec![
                    ("id".to_string(), MODS_DEV_CONSOLE_ROW_ID.to_string()),
                    ("class".to_string(), "settName".to_string()),
                    ("data-dev-console-setting".to_string(), "1".to_string()),
                ],
            );

            ui.doc.create_element(
                settings_root,
                "div",
                vec![
                    ("id".to_string(), MODS_BHOP_MODE_ROW_ID.to_string()),
                    ("class".to_string(), "settName".to_string()),
                    ("data-bhop-mode-setting".to_string(), "1".to_string()),
                ],
            );
        }

        if ui.doc.by_id(MODS_CONTROLS_ROOT_ID).is_none() {
            let controls_root = ui.doc.create_element(
                parent_id,
                "div",
                vec![
                    ("id".to_string(), MODS_CONTROLS_ROOT_ID.to_string()),
                    ("class".to_string(), "setBodH".to_string()),
                    ("data-dev-console-bind-head".to_string(), "1".to_string()),
                ],
            );

            ui.doc.create_element(
                controls_root,
                "div",
                vec![
                    ("id".to_string(), MODS_BIND_DEV_CONSOLE_ID.to_string()),
                    ("class".to_string(), "settName".to_string()),
                    ("data-dev-console-bind".to_string(), "1".to_string()),
                ],
            );

            ui.doc.create_element(
                controls_root,
                "div",
                vec![
                    ("id".to_string(), MODS_BIND_BHOP_ID.to_string()),
                    ("class".to_string(), "settName".to_string()),
                    ("data-bhop-mode-bind".to_string(), "1".to_string()),
                ],
            );

            ui.doc.create_element(
                controls_root,
                "div",
                vec![
                    ("id".to_string(), MODS_BIND_CYCLE_ID.to_string()),
                    ("class".to_string(), "settName".to_string()),
                    ("data-cycle-command-bind".to_string(), "1".to_string()),
                ],
            );
        }

        self.settings_mounted = true;
        self.sync_settings_dom(ui);
        Ok(())
    }

    /// Synchronize current mod settings and keybind labels into `KrUiDocument`.
    pub fn sync_settings_dom(&self, ui: &mut KrUiDocument) {
        if !self.settings_mounted {
            return;
        }
        ui.set_id_text(
            MODS_FORCE_OFFLINE_ROW_ID,
            format!(
                "Force Offline Mode: {}",
                if self.config.force_offline { "ON" } else { "OFF" }
            ),
        );
        ui.set_id_text(
            MODS_DEV_CONSOLE_ROW_ID,
            format!(
                "Enable Developer Console (`): {}",
                if self.config.dev_console_enabled {
                    "ON"
                } else {
                    "OFF"
                }
            ),
        );
        ui.set_id_text(
            MODS_BHOP_MODE_ROW_ID,
            format!("Bhop Mode: {}", self.config.bhop_mode.label()),
        );

        let dev_bind_label = if self.capturing == Some(KeybindSlot::DevConsole) {
            "Press any Key".to_string()
        } else {
            format_key_bind(&self.config.dev_console_key)
        };
        let bhop_bind_label = if self.capturing == Some(KeybindSlot::BhopMode) {
            "Press any Key".to_string()
        } else {
            format_key_bind(&self.config.bhop_key)
        };
        let cycle_bind_label = if self.capturing == Some(KeybindSlot::CycleMap) {
            "Press any Key".to_string()
        } else {
            format_key_bind(&self.config.cycle_key)
        };

        ui.set_id_text(
            MODS_BIND_DEV_CONSOLE_ID,
            format!("Developer Console: {dev_bind_label}"),
        );
        ui.set_id_text(MODS_BIND_BHOP_ID, format!("Bhop Mode: {bhop_bind_label}"));
        ui.set_id_text(
            MODS_BIND_CYCLE_ID,
            format!("Cycle Map (/cycle): {cycle_bind_label}"),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bhop_mode_cycle_and_parse() {
        assert_eq!(BhopMode::Off.cycle(), BhopMode::AutoJump);
        assert_eq!(BhopMode::AutoJump.cycle(), BhopMode::SlideHop);
        assert_eq!(BhopMode::SlideHop.cycle(), BhopMode::AutoSlide);
        assert_eq!(BhopMode::AutoSlide.cycle(), BhopMode::Off);

        assert_eq!(BhopMode::parse("off"), Some(BhopMode::Off));
        assert_eq!(BhopMode::parse("jump"), Some(BhopMode::AutoJump));
        assert_eq!(BhopMode::parse("slide"), Some(BhopMode::SlideHop));
        assert_eq!(BhopMode::parse("auto"), Some(BhopMode::AutoSlide));
        assert_eq!(BhopMode::parse("invalid"), None);

        assert_eq!(BhopMode::SlideHop.short_name(), "slide");
        assert_eq!(BhopMode::AutoSlide.label(), "Auto Slide");
    }

    #[test]
    fn auto_bhop_state_outputs_jump_and_crouch() {
        let mut bhop = AutoBhopState::new(BhopMode::Off);
        assert_eq!(bhop.tick(true, true, 0.0, false, false), (false, false));
        assert_eq!(bhop.tick(true, true, 0.0, true, true), (true, true));

        // AutoJump: pulses jump on ground when moving, never forces crouch.
        bhop.set_mode(BhopMode::AutoJump);
        assert_eq!(bhop.tick(true, true, 0.0, false, false), (true, false));
        assert_eq!(bhop.tick(true, false, 3.0, false, false), (false, false));
        assert_eq!(bhop.tick(true, false, -2.0, false, false), (false, false));
        // Landing triggers immediate hop.
        assert_eq!(bhop.tick(true, true, 0.0, false, false), (true, false));

        // SlideHop: crouches while falling in air, releases crouch on jump.
        bhop.set_mode(BhopMode::SlideHop);
        assert_eq!(bhop.tick(true, false, 2.0, false, false), (false, false));
        assert_eq!(bhop.tick(true, false, -1.5, false, false), (false, true));
        assert_eq!(bhop.tick(true, true, 0.0, false, false), (true, false));

        // AutoSlide: auto-crouches both while falling and on grounded non-jump ticks while moving.
        bhop.set_mode(BhopMode::AutoSlide);
        bhop.reset();
        assert_eq!(bhop.tick(true, true, 0.0, false, false), (true, false));
        assert_eq!(bhop.tick(true, true, 0.0, false, false), (false, true));
        assert_eq!(bhop.tick(true, false, -0.5, false, false), (false, true));
        assert_eq!(bhop.tick(false, true, 0.0, false, false), (false, false));
    }

    #[test]
    fn format_key_bind_matches_krunk_mod_labels() {
        assert_eq!(format_key_bind(""), "Unbound");
        assert_eq!(format_key_bind("Backquote"), "`");
        assert_eq!(format_key_bind("KeyB"), "B");
        assert_eq!(format_key_bind("Digit5"), "5");
        assert_eq!(format_key_bind("F8"), "F8");
        assert_eq!(format_key_bind("Numpad3"), "Num 3");
        assert_eq!(format_key_bind("ShiftLeft"), "Shift Left");
        assert_eq!(format_key_bind("ArrowUp"), "Up");
    }

    #[test]
    fn mod_manager_keybinds_capture_and_session_binds() {
        let mut mgr = ModManager::new();
        assert_eq!(
            mgr.on_key_press("Backquote", false, false),
            ModAction::ToggleConsole
        );
        assert_eq!(
            mgr.on_key_press("KeyB", false, false),
            ModAction::CycleBhop(BhopMode::AutoJump)
        );
        assert_eq!(mgr.on_key_press("F8", false, false), ModAction::CycleMap);

        // Session bind fires only when console is closed and not typing.
        mgr.bind_key("KeyK", "bhop slide");
        assert_eq!(
            mgr.on_key_press("KeyK", false, false),
            ModAction::RunBoundCommand("bhop slide".to_string())
        );
        assert_eq!(mgr.on_key_press("KeyK", true, false), ModAction::None);
        assert!(mgr.unbind_key("KeyK"));
        assert_eq!(mgr.on_key_press("KeyK", false, false), ModAction::None);

        // Keybind capture: Escape cancels, other key rebinds.
        mgr.begin_capture(KeybindSlot::CycleMap);
        assert!(mgr.is_capturing());
        assert_eq!(
            mgr.on_key_press("Escape", false, false),
            ModAction::CaptureCancelled
        );
        assert_eq!(mgr.config.cycle_key, "F8");

        mgr.begin_capture(KeybindSlot::CycleMap);
        assert_eq!(
            mgr.on_key_press("F9", false, false),
            ModAction::CapturedBind {
                slot: KeybindSlot::CycleMap,
                code: "F9".to_string()
            }
        );
        assert_eq!(mgr.config.cycle_key, "F9");
        assert_eq!(mgr.on_key_press("F9", false, false), ModAction::CycleMap);
    }

    #[test]
    fn mod_manager_mounts_settings_and_controls_in_kr_ui_document() {
        let doc = kr_ui::html_parse::DomDocument::parse_html(
            "<div id=\"uiBase\"><div id=\"menuWindow\"></div></div>",
        );
        let sheet = kr_ui::css_layout::CssStylesheet::new();
        let stats = kr_ui::kr_document::KstLoadStats {
            ua_strings: 0,
            ua_rules: 0,
            frvr_strings: 0,
            frvr_rules: 0,
            io_strings: 0,
            io_rules: 0,
            main_css_rules: 0,
        };
        let mut ui = KrUiDocument { doc, sheet, stats };

        let mut mgr = ModManager::new();
        mgr.mount_settings(&mut ui).expect("mount mod settings");
        assert!(mgr.is_settings_mounted());

        for id in [
            MODS_SETTINGS_ROOT_ID,
            MODS_FORCE_OFFLINE_ROW_ID,
            MODS_DEV_CONSOLE_ROW_ID,
            MODS_BHOP_MODE_ROW_ID,
            MODS_CONTROLS_ROOT_ID,
            MODS_BIND_DEV_CONSOLE_ID,
            MODS_BIND_BHOP_ID,
            MODS_BIND_CYCLE_ID,
        ] {
            assert!(ui.doc.by_id(id).is_some(), "missing mounted row #{id}");
        }

        mgr.set_bhop_mode(BhopMode::SlideHop);
        mgr.begin_capture(KeybindSlot::BhopMode);
        mgr.sync_settings_dom(&mut ui);

        let bhop_row = ui.doc.by_id(MODS_BHOP_MODE_ROW_ID).unwrap();
        assert_eq!(ui.doc.text_content(bhop_row), "Bhop Mode: Slide Hop");
        let bind_row = ui.doc.by_id(MODS_BIND_BHOP_ID).unwrap();
        assert_eq!(ui.doc.text_content(bind_row), "Bhop Mode: Press any Key");
    }
}
