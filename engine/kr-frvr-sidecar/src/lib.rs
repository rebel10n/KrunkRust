//! Lightweight wasm32 sidecar bridge for the live FRVR Krunker page.
//!
//! Runs alongside the closed FRVR wasm bundle and exposes the real `kr-console`
//! command registry, line editor (`InputLine`), 8x8 ASCII bitmap overlay
//! (`overlay::build_bitmap_quads` + `font`), `BhopController`, and
//! `AutoBhopState` over `wasm-bindgen`.

use kr_console::{
    build_bitmap_quads, build_draw_list, BhopConfig, BhopController, BhopFrameInput, BhopGate,
    BhopMode, BhopTriggerMode, CommandOutcome, ConsoleLogLevel, DevConsole, InputLine, LogEntry,
    ModAction, ModCommand, OverlayConfig,
};
use serde::Serialize;

/// Client-side or server-side effect emitted by a submitted console command.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SidecarEffect {
    SetResolution { scale: f32 },
    SetShadows { enabled: bool },
    SetShowFps { enabled: bool },
    SetBhopMode { mode: String },
    ChangeMap { map: String },
    CycleMap,
    Reconnect,
    ClientToggle { key: String, value: bool },
    ServerCommand { command: String, args: Vec<String> },
}

/// Result returned to JS when a command line is submitted.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SubmitReport {
    pub line: String,
    pub outcome: String,
    pub is_server_action: bool,
    pub server_command: Option<String>,
    pub server_args: Vec<String>,
    pub effects: Vec<SidecarEffect>,
    pub intents: Vec<String>,
}

/// Result returned to JS when a keydown event is processed by the sidecar.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KeyReport {
    pub consumed: bool,
    pub open: bool,
    pub input: String,
    pub mod_action: Option<String>,
    pub submitted: Option<SubmitReport>,
}

/// Snapshot of sidecar state for diagnostics and HUD indicators.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SidecarStatus {
    pub open: bool,
    pub command_count: u32,
    pub log_count: u32,
    pub input: String,
    pub bhop_mode: String,
    pub bhop_enabled: bool,
    pub bhop_trigger_mode: String,
    pub hop_count: u64,
    pub font_scale: u32,
}

/// Platform-independent sidecar state so every path is unit-tested on native targets.
pub struct SidecarState {
    pub console: DevConsole,
    pub input: InputLine,
    pub overlay_cfg: OverlayConfig,
    pub bhop_ctrl: BhopController,
    pub scroll_offset: usize,
    pub pending_effects: Vec<SidecarEffect>,
    tab_prefix: String,
    tab_index: usize,
}

impl Default for SidecarState {
    fn default() -> Self {
        Self::new()
    }
}

impl SidecarState {
    pub fn new() -> Self {
        let mut console = DevConsole::new();
        console.open = false;
        let cmd_count = console.registry.specs().len();
        console.log(
            ConsoleLogLevel::Info,
            format!(
                "kr-console sidecar ready ({cmd_count} commands; Backquote/F10 toggle, KeyB bhop, F8 cycle)"
            ),
        );
        let overlay_cfg = OverlayConfig {
            font_scale: 2,
            height_fraction: 0.45,
            ..OverlayConfig::default()
        };
        Self {
            console,
            input: InputLine::new(),
            overlay_cfg,
            bhop_ctrl: BhopController::new(BhopConfig::default()),
            scroll_offset: 0,
            pending_effects: Vec::new(),
            tab_prefix: String::new(),
            tab_index: 0,
        }
    }

    pub fn toggle_console(&mut self) -> bool {
        self.console.open = !self.console.open;
        if !self.console.open {
            self.tab_prefix.clear();
            self.tab_index = 0;
        }
        self.console.open
    }

    pub fn set_open(&mut self, open: bool) -> bool {
        self.console.open = open;
        if !open {
            self.tab_prefix.clear();
            self.tab_index = 0;
        }
        self.console.open
    }

    pub fn set_font_scale(&mut self, scale: u32) -> u32 {
        let clamped = scale.clamp(1, 4);
        self.overlay_cfg.font_scale = clamped;
        clamped
    }

    pub fn sync_bhop_controller(&mut self) {
        let mode = self.console.mods.config.bhop_mode;
        self.bhop_ctrl.config.enabled = mode != BhopMode::Off;
        self.bhop_ctrl.config.mode = match mode {
            BhopMode::Off | BhopMode::AutoJump | BhopMode::AutoSlide => BhopTriggerMode::HoldToHop,
            BhopMode::SlideHop => BhopTriggerMode::PressToHop,
        };
        if !self.bhop_ctrl.config.enabled {
            self.bhop_ctrl.reset();
        }
    }

    pub fn set_bhop_mode(&mut self, raw: &str) -> String {
        match BhopMode::parse(raw) {
            Some(mode) => {
                self.console.mods.set_bhop_mode(mode);
                self.sync_bhop_controller();
                let short = mode.short_name().to_string();
                self.console.log(
                    ConsoleLogLevel::Info,
                    format!("Bhop - {} ({})", mode.label(), short),
                );
                self.pending_effects
                    .push(SidecarEffect::SetBhopMode { mode: short.clone() });
                short
            }
            None => format!("invalid:{raw}"),
        }
    }

    pub fn status(&self) -> SidecarStatus {
        SidecarStatus {
            open: self.console.open,
            command_count: self.console.registry.specs().len() as u32,
            log_count: self.console.logs.len() as u32,
            input: self.input.as_str().to_string(),
            bhop_mode: self.console.mods.config.bhop_mode.short_name().to_string(),
            bhop_enabled: self.bhop_ctrl.config.enabled,
            bhop_trigger_mode: self.bhop_ctrl.config.mode.as_str().to_string(),
            hop_count: self.bhop_ctrl.hop_count(),
            font_scale: self.overlay_cfg.font_scale,
        }
    }

    pub fn drain_effects(&mut self) -> Vec<SidecarEffect> {
        std::mem::take(&mut self.pending_effects)
    }

    pub fn handle_key_down(
        &mut self,
        code: &str,
        key: &str,
        ctrl: bool,
        _shift: bool,
        alt: bool,
        meta: bool,
    ) -> KeyReport {
        if code == "Backquote" || code == "F10" {
            let open = self.toggle_console();
            return KeyReport {
                consumed: true,
                open,
                input: self.input.as_str().to_string(),
                mod_action: Some("ToggleConsole".to_string()),
                submitted: None,
            };
        }

        if !self.console.open {
            if !ctrl && !alt && !meta {
                let action = self.console.mods.on_key_press(code, false, false);
                match action {
                    ModAction::ToggleConsole => {
                        let open = self.toggle_console();
                        return KeyReport {
                            consumed: true,
                            open,
                            input: self.input.as_str().to_string(),
                            mod_action: Some("ToggleConsole".to_string()),
                            submitted: None,
                        };
                    }
                    ModAction::CycleBhop(mode) => {
                        self.sync_bhop_controller();
                        let short = mode.short_name().to_string();
                        self.console.log(
                            ConsoleLogLevel::Info,
                            format!("Bhop - {} ({})", mode.label(), short),
                        );
                        self.pending_effects
                            .push(SidecarEffect::SetBhopMode { mode: short });
                        return KeyReport {
                            consumed: true,
                            open: false,
                            input: self.input.as_str().to_string(),
                            mod_action: Some(format!("CycleBhop({mode:?})")),
                            submitted: None,
                        };
                    }
                    ModAction::CycleMap => {
                        self.pending_effects.push(SidecarEffect::CycleMap);
                        return KeyReport {
                            consumed: true,
                            open: false,
                            input: self.input.as_str().to_string(),
                            mod_action: Some("CycleMap".to_string()),
                            submitted: None,
                        };
                    }
                    ModAction::RunBoundCommand(cmd) => {
                        let report = self.submit_line(&cmd);
                        return KeyReport {
                            consumed: true,
                            open: self.console.open,
                            input: self.input.as_str().to_string(),
                            mod_action: Some(format!("RunBoundCommand({cmd})")),
                            submitted: Some(report),
                        };
                    }
                    _ => {}
                }
            }

            // Console is closed and no sidecar hotkey matched: pass key unchanged to FRVR.
            return KeyReport {
                consumed: false,
                open: false,
                input: self.input.as_str().to_string(),
                mod_action: None,
                submitted: None,
            };
        }

        // Console is open: consume every key event so typing never leaks into the FRVR game.
        let mut submitted = None;
        match code {
            "Escape" => {
                self.set_open(false);
            }
            "Enter" | "NumpadEnter" => {
                let line = self.input.as_str().to_string();
                self.input.clear();
                self.tab_prefix.clear();
                self.tab_index = 0;
                self.scroll_offset = 0;
                if !line.trim().is_empty() {
                    submitted = Some(self.submit_line(&line));
                }
            }
            "Tab" => {
                self.apply_tab_completion();
            }
            "Backspace" => {
                self.input.backspace();
                self.reset_tab_cycle();
            }
            "Delete" => {
                self.input.delete();
                self.reset_tab_cycle();
            }
            "ArrowLeft" => {
                self.input.move_left();
            }
            "ArrowRight" => {
                self.input.move_right();
            }
            "Home" => {
                self.input.move_home();
            }
            "End" => {
                self.input.move_end();
            }
            "ArrowUp" => {
                if let Some(prev) = self.console.history.prev() {
                    let owned = prev.to_string();
                    self.input.set_text(&owned);
                    self.reset_tab_cycle();
                }
            }
            "ArrowDown" => {
                if let Some(next) = self.console.history.next() {
                    let owned = next.to_string();
                    self.input.set_text(&owned);
                } else {
                    self.input.clear();
                }
                self.reset_tab_cycle();
            }
            "PageUp" => {
                let max_scroll = self.console.logs.len().saturating_sub(1);
                self.scroll_offset = (self.scroll_offset + 4).min(max_scroll);
            }
            "PageDown" => {
                self.scroll_offset = self.scroll_offset.saturating_sub(4);
            }
            "KeyL" if ctrl && !alt && !meta => {
                self.console.logs.clear();
                self.scroll_offset = 0;
            }
            "KeyU" if ctrl && !alt && !meta => {
                self.input.clear();
                self.reset_tab_cycle();
            }
            _ => {
                if !ctrl && !alt && !meta {
                    let mut chars = key.chars();
                    if let (Some(ch), None) = (chars.next(), chars.next()) {
                        if !ch.is_control() {
                            self.input.insert_char(ch);
                            self.reset_tab_cycle();
                        }
                    }
                }
            }
        }

        KeyReport {
            consumed: true,
            open: self.console.open,
            input: self.input.as_str().to_string(),
            mod_action: None,
            submitted,
        }
    }

    fn reset_tab_cycle(&mut self) {
        self.tab_prefix.clear();
        self.tab_index = 0;
    }

    fn apply_tab_completion(&mut self) {
        let current = self.input.as_str().trim();
        if current.contains(' ') {
            return;
        }
        if self.tab_prefix.is_empty() || !current.starts_with(&self.tab_prefix) {
            self.tab_prefix = current.to_string();
            self.tab_index = 0;
        }
        let matches = self.console.registry.complete_prefix(&self.tab_prefix);
        if matches.is_empty() {
            return;
        }
        let choice = matches[self.tab_index % matches.len()].to_string();
        self.tab_index = self.tab_index.wrapping_add(1);
        self.input.set_text(&choice);
    }

    pub fn submit_line(&mut self, raw: &str) -> SubmitReport {
        let trimmed = raw.trim();
        let outcome = self.console.submit_headless(trimmed);
        self.sync_bhop_controller();

        let mut effects = Vec::new();
        let mut is_server_action = false;
        let mut server_command = None;
        let mut server_args = Vec::new();

        match &outcome {
            CommandOutcome::ServerAction { command, args } => {
                is_server_action = true;
                server_command = Some(command.clone());
                server_args = args.clone();
                effects.push(SidecarEffect::ServerCommand {
                    command: command.clone(),
                    args: args.clone(),
                });
            }
            CommandOutcome::ClientToggle { key, .. } => {
                let value = self
                    .console
                    .toggles
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| *v)
                    .unwrap_or(true);
                effects.push(SidecarEffect::ClientToggle {
                    key: key.clone(),
                    value,
                });
            }
            CommandOutcome::ModAction(mod_cmd) => match mod_cmd {
                ModCommand::Bhop(_) => {
                    effects.push(SidecarEffect::SetBhopMode {
                        mode: self.console.mods.config.bhop_mode.short_name().to_string(),
                    });
                }
                ModCommand::ResolutionScaleMillis(Some(millis)) => {
                    let scale = *millis as f32 / 1000.0;
                    self.console.mods.config.resolution_scale = scale;
                    effects.push(SidecarEffect::SetResolution { scale });
                }
                ModCommand::Shadows(Some(enabled)) => {
                    self.console.mods.config.shadows_enabled = *enabled;
                    effects.push(SidecarEffect::SetShadows { enabled: *enabled });
                }
                ModCommand::ShowFps(Some(enabled)) => {
                    self.console.mods.config.show_fps = *enabled;
                    effects.push(SidecarEffect::SetShowFps { enabled: *enabled });
                }
                ModCommand::ChangeMap(map) => {
                    effects.push(SidecarEffect::ChangeMap { map: map.clone() });
                }
                ModCommand::CycleMap => {
                    effects.push(SidecarEffect::CycleMap);
                }
                ModCommand::Reconnect => {
                    effects.push(SidecarEffect::Reconnect);
                }
                _ => {}
            },
            _ => {}
        }

        // Drain server/mod queues on DevConsole so they do not grow unbounded.
        self.console.pending_server_actions.clear();
        self.console.pending_mod_actions.clear();

        let intents: Vec<String> = self
            .console
            .drain_prediction_intents()
            .into_iter()
            .map(|i| format!("{i:?}"))
            .collect();

        self.pending_effects.extend(effects.iter().cloned());

        SubmitReport {
            line: trimmed.to_string(),
            outcome: format!("{outcome:?}"),
            is_server_action,
            server_command,
            server_args,
            effects,
            intents,
        }
    }

    fn visible_log_entries(&self) -> Vec<LogEntry> {
        let total = self.console.logs.len();
        let end = total.saturating_sub(self.scroll_offset);
        self.console.logs[..end].iter().map(LogEntry::from).collect()
    }

    /// Build packed `[x, y, w, h, r, g, b, a, ...]` quads from the real
    /// `kr_console::overlay::build_bitmap_quads` + embedded 8x8 ASCII bitmap font.
    pub fn build_bitmap_quads_packed(
        &self,
        viewport_w: f32,
        viewport_h: f32,
        blink_secs: f32,
    ) -> Vec<f32> {
        if !self.console.open {
            return Vec::new();
        }
        let entries = self.visible_log_entries();
        let refs: Vec<&LogEntry> = entries.iter().collect();
        let quads = build_bitmap_quads(
            viewport_w,
            viewport_h,
            &self.overlay_cfg,
            &refs,
            self.scroll_offset,
            &self.input,
            blink_secs,
        );
        let mut out = Vec::with_capacity(quads.len() * 8);
        for q in quads {
            out.push(q.x);
            out.push(q.y);
            out.push(q.w);
            out.push(q.h);
            out.push(q.color[0]);
            out.push(q.color[1]);
            out.push(q.color[2]);
            out.push(q.color[3]);
        }
        out
    }

    /// Build the real `OverlayDrawList` JSON (quads + text runs) for diagnostics or hybrid drawing.
    pub fn build_overlay_json(&self, viewport_w: f32, viewport_h: f32, blink_secs: f32) -> String {
        if !self.console.open {
            return "{\"quads\":[],\"texts\":[]}".to_string();
        }
        let entries = self.visible_log_entries();
        let refs: Vec<&LogEntry> = entries.iter().collect();
        let list = build_draw_list(
            viewport_w,
            viewport_h,
            &self.overlay_cfg,
            &refs,
            self.scroll_offset,
            &self.input,
            blink_secs,
        );
        #[derive(Serialize)]
        struct JsonQuad {
            x: f32,
            y: f32,
            w: f32,
            h: f32,
            c: [f32; 4],
        }
        #[derive(Serialize)]
        struct JsonText {
            x: f32,
            y: f32,
            scale: f32,
            text: String,
            c: [f32; 4],
        }
        #[derive(Serialize)]
        struct JsonOverlay {
            quads: Vec<JsonQuad>,
            texts: Vec<JsonText>,
        }
        let payload = JsonOverlay {
            quads: list
                .quads
                .into_iter()
                .map(|q| JsonQuad {
                    x: q.x,
                    y: q.y,
                    w: q.w,
                    h: q.h,
                    c: q.color,
                })
                .collect(),
            texts: list
                .texts
                .into_iter()
                .map(|t| JsonText {
                    x: t.x,
                    y: t.y,
                    scale: t.scale,
                    text: t.text,
                    c: t.color,
                })
                .collect(),
        };
        serde_json::to_string(&payload).unwrap_or_else(|_| "{\"quads\":[],\"texts\":[]}".to_string())
    }

    /// Advance the real `BhopController` and `AutoBhopState` by one frame.
    ///
    /// Returns a bitmask:
    /// - bit 0 (`1`): `should_jump` (deliver Space key to FRVR)
    /// - bit 1 (`2`): `should_crouch` (deliver Shift key to FRVR in slide/auto mode)
    /// - bit 2 (`4`): `landed_this_frame`
    /// - bit 3 (`8`): `bhop_active`
    #[allow(clippy::too_many_arguments)]
    pub fn bhop_tick(
        &mut self,
        moving: bool,
        grounded: bool,
        vel_y: f32,
        jump_held: bool,
        jump_pressed: bool,
        crouch_held: bool,
        move_left: bool,
        move_right: bool,
        forward: f32,
        alive: bool,
        in_menu: bool,
        spectating: bool,
    ) -> u8 {
        let mode = self.console.mods.config.bhop_mode;
        let gate = BhopGate {
            alive,
            in_menu: in_menu || self.console.open,
            spectating,
            in_cutscene: false,
        };

        if mode == BhopMode::Off || !gate.allows_bhop() {
            let _ = self.bhop_ctrl.step(&BhopFrameInput {
                grounded,
                jump_held: false,
                jump_pressed: false,
                move_left,
                move_right,
                forward,
                gate: BhopGate {
                    alive: false,
                    ..gate
                },
            });
            self.console.mods.bhop.reset();
            return 0;
        }

        // AutoJump and AutoSlide hop continuously while moving, even without holding Space.
        let auto_drive = moving && matches!(mode, BhopMode::AutoJump | BhopMode::AutoSlide);
        let frame = BhopFrameInput {
            grounded,
            jump_held: jump_held || auto_drive,
            jump_pressed,
            move_left,
            move_right,
            forward,
            gate,
        };
        let bhop_out = self.bhop_ctrl.step(&frame);
        let (_, crouch_out) =
            self.console
                .mods
                .bhop
                .tick(moving, grounded, vel_y, jump_held, crouch_held);

        let mut mask = 0u8;
        if bhop_out.jump {
            mask |= 1;
        }
        if crouch_out && matches!(mode, BhopMode::SlideHop | BhopMode::AutoSlide) {
            mask |= 2;
        }
        if bhop_out.landed_this_frame {
            mask |= 4;
        }
        if bhop_out.active {
            mask |= 8;
        }
        mask
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_bindings {
    use super::*;
    use std::cell::RefCell;
    use wasm_bindgen::prelude::*;

    thread_local! {
        static SIDECAR: RefCell<SidecarState> = RefCell::new(SidecarState::new());
    }

    #[wasm_bindgen]
    pub fn console_toggle() -> bool {
        SIDECAR.with(|s| s.borrow_mut().toggle_console())
    }

    #[wasm_bindgen]
    pub fn console_set_open(open: bool) -> bool {
        SIDECAR.with(|s| s.borrow_mut().set_open(open))
    }

    #[wasm_bindgen]
    pub fn console_is_open() -> bool {
        SIDECAR.with(|s| s.borrow().console.open)
    }

    #[wasm_bindgen]
    pub fn console_command_count() -> u32 {
        SIDECAR.with(|s| s.borrow().console.registry.specs().len() as u32)
    }

    #[wasm_bindgen]
    pub fn console_set_font_scale(scale: u32) -> u32 {
        SIDECAR.with(|s| s.borrow_mut().set_font_scale(scale))
    }

    #[wasm_bindgen]
    pub fn console_key_down(
        code: &str,
        key: &str,
        ctrl: bool,
        shift: bool,
        alt: bool,
        meta: bool,
    ) -> String {
        SIDECAR.with(|s| {
            let report = s.borrow_mut().handle_key_down(code, key, ctrl, shift, alt, meta);
            serde_json::to_string(&report).unwrap_or_else(|_| "{\"consumed\":false}".to_string())
        })
    }

    #[wasm_bindgen]
    pub fn console_submit(line: &str) -> String {
        SIDECAR.with(|s| {
            let report = s.borrow_mut().submit_line(line);
            serde_json::to_string(&report).unwrap_or_else(|_| "{}".to_string())
        })
    }

    #[wasm_bindgen]
    pub fn console_complete(prefix: &str) -> String {
        SIDECAR.with(|s| {
            let st = s.borrow();
            let matches: Vec<&str> = st
                .console
                .registry
                .complete_prefix(prefix)
                .into_iter()
                .take(24)
                .collect();
            serde_json::to_string(&matches).unwrap_or_else(|_| "[]".to_string())
        })
    }

    #[wasm_bindgen]
    pub fn console_logs_json() -> String {
        SIDECAR.with(|s| {
            let st = s.borrow();
            #[derive(Serialize)]
            struct Line<'a> {
                level: String,
                text: &'a str,
            }
            let items: Vec<Line<'_>> = st
                .console
                .logs
                .iter()
                .map(|l| Line {
                    level: format!("{:?}", l.level),
                    text: &l.text,
                })
                .collect();
            serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string())
        })
    }

    #[wasm_bindgen]
    pub fn console_overlay_json(width: f32, height: f32, blink_secs: f32) -> String {
        SIDECAR.with(|s| s.borrow().build_overlay_json(width, height, blink_secs))
    }

    #[wasm_bindgen]
    pub fn console_bitmap_quads_f32(width: f32, height: f32, blink_secs: f32) -> Vec<f32> {
        SIDECAR.with(|s| s.borrow().build_bitmap_quads_packed(width, height, blink_secs))
    }

    #[wasm_bindgen]
    pub fn console_bitmap_quad_count(width: f32, height: f32, blink_secs: f32) -> u32 {
        SIDECAR.with(|s| {
            (s.borrow().build_bitmap_quads_packed(width, height, blink_secs).len() / 8) as u32
        })
    }

    #[wasm_bindgen]
    pub fn console_drain_effects_json() -> String {
        SIDECAR.with(|s| {
            let effects = s.borrow_mut().drain_effects();
            serde_json::to_string(&effects).unwrap_or_else(|_| "[]".to_string())
        })
    }

    #[wasm_bindgen]
    pub fn console_log_external(level: &str, text: &str) {
        SIDECAR.with(|s| {
            let lvl = match level {
                "server" | "Server" => ConsoleLogLevel::Server,
                "warn" | "Warn" => ConsoleLogLevel::Warn,
                "error" | "Error" => ConsoleLogLevel::Error,
                _ => ConsoleLogLevel::Info,
            };
            s.borrow_mut().console.log(lvl, text.to_string());
        });
    }

    #[wasm_bindgen]
    pub fn mod_set_bhop(mode: &str) -> String {
        SIDECAR.with(|s| s.borrow_mut().set_bhop_mode(mode))
    }

    #[wasm_bindgen]
    pub fn mod_get_bhop() -> String {
        SIDECAR.with(|s| s.borrow().console.mods.config.bhop_mode.short_name().to_string())
    }

    #[wasm_bindgen]
    #[allow(clippy::too_many_arguments)]
    pub fn mod_bhop_tick(
        moving: bool,
        grounded: bool,
        vel_y: f32,
        jump_held: bool,
        jump_pressed: bool,
        crouch_held: bool,
        move_left: bool,
        move_right: bool,
        forward: f32,
        alive: bool,
        in_menu: bool,
        spectating: bool,
    ) -> u8 {
        SIDECAR.with(|s| {
            s.borrow_mut().bhop_tick(
                moving,
                grounded,
                vel_y,
                jump_held,
                jump_pressed,
                crouch_held,
                move_left,
                move_right,
                forward,
                alive,
                in_menu,
                spectating,
            )
        })
    }

    #[wasm_bindgen]
    pub fn sidecar_status_json() -> String {
        SIDECAR.with(|s| {
            let status = s.borrow().status();
            serde_json::to_string(&status).unwrap_or_else(|_| "{}".to_string())
        })
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm_bindings::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_console_passes_game_keys_and_toggles_on_backquote_or_f10() {
        let mut st = SidecarState::new();
        assert!(!st.console.open);
        assert!(st.status().command_count >= 145);

        let w = st.handle_key_down("KeyW", "w", false, false, false, false);
        assert!(!w.consumed);
        assert!(!w.open);

        let open = st.handle_key_down("Backquote", "`", false, false, false, false);
        assert!(open.consumed);
        assert!(open.open);

        let typed = st.handle_key_down("KeyW", "w", false, false, false, false);
        assert!(typed.consumed);
        assert_eq!(typed.input, "w");

        let close = st.handle_key_down("F10", "F10", false, false, false, false);
        assert!(close.consumed);
        assert!(!close.open);
    }

    #[test]
    fn open_console_edits_completes_and_submits_local_and_server_commands() {
        let mut st = SidecarState::new();
        st.toggle_console();

        for ch in ['b', 'h'] {
            let r = st.handle_key_down(&format!("Key{}", ch.to_ascii_uppercase()), &ch.to_string(), false, false, false, false);
            assert!(r.consumed);
        }
        assert_eq!(st.input.as_str(), "bh");

        let tab = st.handle_key_down("Tab", "Tab", false, false, false, false);
        assert!(tab.consumed);
        assert_eq!(tab.input, "bhop");

        for ch in " auto".chars() {
            st.handle_key_down("Space", &ch.to_string(), false, false, false, false);
        }
        let enter = st.handle_key_down("Enter", "Enter", false, false, false, false);
        assert!(enter.consumed);
        let rep = enter.submitted.expect("submit report");
        assert_eq!(rep.line, "bhop auto");
        assert_eq!(st.console.mods.config.bhop_mode, BhopMode::AutoSlide);
        assert!(st.bhop_ctrl.config.enabled);
        assert!(rep.effects.contains(&SidecarEffect::SetBhopMode {
            mode: "auto".to_string(),
        }));

        let srv = st.submit_line("/ping");
        assert!(srv.is_server_action);
        assert_eq!(srv.server_command.as_deref(), Some("/ping"));
        assert!(srv.effects.contains(&SidecarEffect::ServerCommand {
            command: "/ping".to_string(),
            args: vec![],
        }));
    }

    #[test]
    fn bitmap_quads_use_real_overlay_and_font_when_open_and_empty_when_closed() {
        let mut st = SidecarState::new();
        assert!(st.build_bitmap_quads_packed(1280.0, 720.0, 0.1).is_empty());

        st.toggle_console();
        let packed = st.build_bitmap_quads_packed(1280.0, 720.0, 0.1);
        assert_eq!(packed.len() % 8, 0);
        let quad_count = packed.len() / 8;
        assert!(
            quad_count > 100,
            "expected >100 real chrome + 8x8 bitmap glyph quads, got {quad_count}"
        );
    }

    #[test]
    fn bhop_tick_drives_jump_on_landing_and_respects_console_open_gate() {
        let mut st = SidecarState::new();
        assert_eq!(st.set_bhop_mode("auto"), "auto");

        // Grounded while moving -> jump bit set.
        let m0 = st.bhop_tick(true, true, 0.0, false, false, false, false, false, 1.0, true, false, false);
        assert_ne!(m0 & 1, 0, "expected jump on grounded moving tick");
        assert_ne!(m0 & 8, 0, "expected bhop active bit");

        // Airborne -> no jump, crouch set when falling.
        let m1 = st.bhop_tick(true, false, -0.2, false, false, false, false, false, 1.0, true, false, false);
        assert_eq!(m1 & 1, 0, "must not hold jump in air");
        assert_ne!(m1 & 2, 0, "auto slide should crouch while falling");

        // Landing -> immediate jump on frame 0.
        let m2 = st.bhop_tick(true, true, 0.0, false, false, false, false, false, 1.0, true, false, false);
        assert_ne!(m2 & 1, 0, "expected landing hop");
        assert_ne!(m2 & 4, 0, "expected landed_this_frame bit");
        assert_eq!(st.status().hop_count, 2);

        // Open console gates bhop off completely.
        st.toggle_console();
        let m3 = st.bhop_tick(true, true, 0.0, true, true, false, false, false, 1.0, true, false, false);
        assert_eq!(m3, 0, "open console must block bhop");
    }
}
