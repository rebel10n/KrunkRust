//! Real `kr-ui`-backed developer console mounted into `body.html` + `ua.kst`/`frvr.kst`/`io.kst` + `main.css`.
//!
//! Shipped `ui/body.html` contains NO dedicated dev-console element ID; its real
//! HUD mount points are `uiBase`, `chatHolder`/`chatList`/`chatInput`, and
//! `debugStats`/`fpsDisplay`/`pingDisplay`. The shipped binary's FRVR Dev Tools
//! CSS classes are `.frvr-dev-tools-ui__commands-list`,
//! `.frvr-dev-tools-ui__server-response`, and `.frvr-dev-tools-ui__average-fps`.
//!
//! `DevConsole` mounts a new DOM subtree (`id="krDevConsole"`) inside the real
//! `uiBase` node styled with those real Krunker CSS classes and can optionally
//! mirror console output lines into the real `chatList` node.

use crate::commands::{CommandKind, CommandOutcome, CommandRegistry, ModCommand};
use crate::history::CommandHistory;
use crate::mods::{BhopMode, ModManager};
use kr_ui::css_layout::DomPaintCmd;
use kr_ui::kr_document::KrUiDocument;

/// Real root HUD container ID in shipped `ui/body.html`.
pub const REAL_UI_BASE_ID: &str = "uiBase";
/// Real chat message list container ID in shipped `ui/body.html`.
pub const REAL_CHAT_LIST_ID: &str = "chatList";
/// Real chat input element ID in shipped `ui/body.html`.
pub const REAL_CHAT_INPUT_ID: &str = "chatInput";
/// Real debug stats container ID in shipped `ui/body.html`.
pub const REAL_DEBUG_STATS_ID: &str = "debugStats";

/// Console subtree root ID mounted under `uiBase` (new subtree because `body.html` has no console ID).
pub const CONSOLE_ROOT_ID: &str = "krDevConsole";
pub const CONSOLE_LOG_ID: &str = "krDevConsoleLog";
pub const CONSOLE_HINTS_ID: &str = "krDevConsoleHints";
pub const CONSOLE_INPUT_ID: &str = "krDevConsoleInput";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleLogLevel {
    Info,
    Server,
    Warn,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleLogLine {
    pub level: ConsoleLogLevel,
    pub text: String,
}

/// Live developer console state bound to a `kr_ui::KrUiDocument`.
pub struct DevConsole {
    pub open: bool,
    pub mirror_to_chat: bool,
    pub input_buffer: String,
    pub registry: CommandRegistry,
    pub history: CommandHistory,
    pub mods: ModManager,
    pub logs: Vec<ConsoleLogLine>,
    pub pending_server_actions: Vec<(String, Vec<String>)>,
    pub pending_mod_actions: Vec<ModCommand>,
    pub toggles: Vec<(String, bool)>,
    mounted: bool,
    tab_prefix: String,
    tab_index: usize,
}

impl Default for DevConsole {
    fn default() -> Self {
        Self::new()
    }
}

impl DevConsole {
    pub fn new() -> Self {
        Self {
            open: true,
            mirror_to_chat: false,
            input_buffer: String::new(),
            registry: CommandRegistry::new(),
            history: CommandHistory::default(),
            mods: ModManager::new(),
            logs: Vec::new(),
            pending_server_actions: Vec::new(),
            pending_mod_actions: Vec::new(),
            toggles: Vec::new(),
            mounted: false,
            tab_prefix: String::new(),
            tab_index: 0,
        }
    }

    /// Mount the console DOM subtree onto `kr-ui`'s real `KrUiDocument` (`uiBase`).
    // IDA 0x117c030 (kr-ui/src/html.rs:332) + IDA 0x10b7960 (kr-ui/src/css/table.rs:366)
    pub fn mount(&mut self, ui: &mut KrUiDocument) -> Result<(), String> {
        let base_id = ui
            .doc
            .by_id(REAL_UI_BASE_ID)
            .ok_or_else(|| format!("missing real body.html element #{REAL_UI_BASE_ID}"))?;

        if ui.doc.by_id(CONSOLE_ROOT_ID).is_none() {
            let root = ui.doc.create_element(
                base_id,
                "div",
                vec![
                    ("id".to_string(), CONSOLE_ROOT_ID.to_string()),
                    (
                        "class".to_string(),
                        "frvr-dev-tools-ui__commands-list debugInfo".to_string(),
                    ),
                ],
            );
            ui.doc.set_style(root, "position", "absolute");
            ui.doc.set_style(root, "left", "12px");
            ui.doc.set_style(root, "top", "210px");
            ui.doc.set_style(root, "width", "540px");
            ui.doc.set_style(root, "height", "280px");
            ui.doc.set_style(root, "background", "rgba(20, 20, 24, 0.88)");
            ui.doc.set_style(root, "color", "#ffffff");
            ui.doc.set_style(root, "padding", "8px");
            ui.doc.set_style(root, "text-align", "left");

            let _log_div = ui.doc.create_element(
                root,
                "div",
                vec![
                    ("id".to_string(), CONSOLE_LOG_ID.to_string()),
                    (
                        "class".to_string(),
                        "frvr-dev-tools-ui__server-response".to_string(),
                    ),
                ],
            );

            let _hints_div = ui.doc.create_element(
                root,
                "div",
                vec![
                    ("id".to_string(), CONSOLE_HINTS_ID.to_string()),
                    ("class".to_string(), "debugInfo".to_string()),
                ],
            );

            let _input_div = ui.doc.create_element(
                root,
                "div",
                vec![
                    ("id".to_string(), CONSOLE_INPUT_ID.to_string()),
                    (
                        "class".to_string(),
                        "frvr-dev-tools-ui__average-fps".to_string(),
                    ),
                ],
            );
        }

        self.mounted = true;
        self.log(
            ConsoleLogLevel::Info,
            format!(
                "kr-console mounted on #{REAL_UI_BASE_ID} ({} commands loaded)",
                self.registry.specs().len()
            ),
        );
        self.sync_dom(ui);
        Ok(())
    }

    pub fn is_mounted(&self) -> bool {
        self.mounted
    }

    pub fn toggle(&mut self, ui: &mut KrUiDocument) {
        self.open = !self.open;
        self.sync_dom(ui);
    }

    pub fn log(&mut self, level: ConsoleLogLevel, text: impl Into<String>) {
        let text = text.into();
        if text.is_empty() {
            return;
        }
        self.logs.push(ConsoleLogLine { level, text });
        if self.logs.len() > 200 {
            self.logs.remove(0);
        }
    }

    /// Return sorted command names starting with `prefix`.
    pub fn complete_prefix(&self, prefix: &str) -> Vec<&'static str> {
        self.registry.complete_prefix(prefix)
    }

    /// Return formatted command usage hints matching `prefix`.
    pub fn hints_for_prefix(&self, prefix: &str, max: usize) -> Vec<String> {
        self.registry
            .hints_for_prefix(prefix, max)
            .into_iter()
            .map(|spec| format!("{} - {}", spec.usage, spec.description))
            .collect()
    }

    /// Apply Tab autocomplete to `self.input_buffer`, cycling through matches on repeated presses.
    pub fn apply_tab_completion(&mut self) -> Option<String> {
        let current = self.input_buffer.trim();
        let candidates_for_prev = if !self.tab_prefix.is_empty() {
            self.complete_prefix(&self.tab_prefix)
        } else {
            Vec::new()
        };
        let cycling = !candidates_for_prev.is_empty()
            && candidates_for_prev
                .get(self.tab_index % candidates_for_prev.len())
                .is_some_and(|c| *c == current);

        if cycling {
            self.tab_index = (self.tab_index + 1) % candidates_for_prev.len();
            let chosen = candidates_for_prev[self.tab_index].to_string();
            self.input_buffer = chosen.clone();
            return Some(chosen);
        }

        let candidates = self.complete_prefix(current);
        if candidates.is_empty() {
            return None;
        }
        self.tab_prefix = current.to_string();
        self.tab_index = 0;
        let chosen = candidates[0].to_string();
        self.input_buffer = chosen.clone();
        Some(chosen)
    }

    /// Reset Tab completion cycle state (call when user edits `input_buffer` directly).
    pub fn reset_tab_completion(&mut self) {
        self.tab_prefix.clear();
        self.tab_index = 0;
    }

    /// Intercept a `/cmd ...` chat line if it maps to a client-side `krunk.io` mod command.
    /// Returns `true` when handled locally (caller must not send it as normal chat).
    pub fn handle_chat_command(&mut self, text: &str, ui: &mut KrUiDocument) -> bool {
        let trimmed = text.trim();
        let Some(rest) = trimmed.strip_prefix('/') else {
            return false;
        };
        let first = rest
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let is_local_mod = self
            .registry
            .find(&first)
            .is_some_and(|spec| spec.kind == CommandKind::Mod);
        if !is_local_mod {
            return false;
        }
        let _ = self.submit(rest, ui);
        true
    }

    /// Submit a command line, record it in history, execute it, and sync the DOM.
    pub fn submit(&mut self, line: &str, ui: &mut KrUiDocument) -> CommandOutcome {
        self.reset_tab_completion();
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            self.history.push(trimmed);
            self.log(ConsoleLogLevel::Info, format!("> {trimmed}"));
        }

        let outcome = if trimmed.eq_ignore_ascii_case("history") {
            let dump = self.history.entries().join(" | ");
            CommandOutcome::Output(dump)
        } else {
            self.registry.execute(trimmed)
        };

        match &outcome {
            CommandOutcome::Output(msg) => {
                if !msg.is_empty() {
                    self.log(ConsoleLogLevel::Info, msg.clone());
                }
            }
            CommandOutcome::Clear => {
                self.logs.clear();
            }
            CommandOutcome::ServerAction { command, args } => {
                self.pending_server_actions
                    .push((command.clone(), args.clone()));
                self.log(
                    ConsoleLogLevel::Server,
                    format!("queued server action: {} {}", command, args.join(" ")),
                );
            }
            CommandOutcome::ClientToggle { key, arg } => {
                let state = self.flip_toggle(key, arg.as_deref());
                self.log(ConsoleLogLevel::Info, format!("{key} = {state}"));
            }
            CommandOutcome::ModAction(mod_cmd) => {
                self.apply_mod_command(mod_cmd.clone(), ui);
            }
            CommandOutcome::Unknown(cmd) => {
                self.log(ConsoleLogLevel::Warn, format!("unknown command: {cmd}"));
            }
        }

        self.sync_dom(ui);
        outcome
    }

    /// Submit a command line without requiring a `KrUiDocument` (used by `wasm32`
    /// and headless tests). Uses the exact same `CommandRegistry`, `history`,
    /// `logs`, `mods`, `pending_mod_actions`, and `pending_server_actions`.
    pub fn submit_headless(&mut self, line: &str) -> CommandOutcome {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return CommandOutcome::Output(String::new());
        }
        self.history.push(trimmed);
        self.log(ConsoleLogLevel::Info, format!("> {trimmed}"));
        let outcome = self.registry.execute(trimmed);
        match &outcome {
            CommandOutcome::Output(msg) => {
                if !msg.is_empty() {
                    self.log(ConsoleLogLevel::Info, msg.clone());
                }
            }
            CommandOutcome::Clear => {
                self.logs.clear();
            }
            CommandOutcome::ServerAction { command, args } => {
                self.pending_server_actions
                    .push((command.clone(), args.clone()));
                self.log(
                    ConsoleLogLevel::Server,
                    format!("[queued server action] {command} {}", args.join(" "))
                        .trim()
                        .to_string(),
                );
            }
            CommandOutcome::ClientToggle { key, arg } => {
                let enabled = match arg.as_deref() {
                    Some("0") | Some("off") | Some("false") => false,
                    Some("1") | Some("on") | Some("true") => true,
                    _ => !self
                        .toggles
                        .iter()
                        .find(|(k, _)| k == key)
                        .map(|(_, v)| *v)
                        .unwrap_or(false),
                };
                if let Some(entry) = self.toggles.iter_mut().find(|(k, _)| k == key) {
                    entry.1 = enabled;
                } else {
                    self.toggles.push((key.clone(), enabled));
                }
                self.log(ConsoleLogLevel::Info, format!("{key} = {enabled}"));
            }
            CommandOutcome::ModAction(cmd) => {
                self.apply_mod_command_headless(cmd.clone());
            }
            CommandOutcome::Unknown(name) => {
                self.log(ConsoleLogLevel::Warn, format!("unknown command: {name}"));
            }
        }
        self.input_buffer.clear();
        self.tab_prefix.clear();
        self.tab_index = 0;
        outcome
    }

    fn apply_mod_command_headless(&mut self, cmd: ModCommand) {
        match cmd {
            ModCommand::Bhop(None) => {
                let mode = self.mods.config.bhop_mode;
                self.log(
                    ConsoleLogLevel::Info,
                    format!("Bhop - {} ({})", mode.label(), mode.short_name()),
                );
            }
            ModCommand::Bhop(Some(raw)) => match BhopMode::parse(&raw) {
                Some(mode) => {
                    self.mods.set_bhop_mode(mode);
                    self.log(
                        ConsoleLogLevel::Info,
                        format!("Bhop - {} ({})", mode.label(), mode.short_name()),
                    );
                }
                None => {
                    self.log(
                        ConsoleLogLevel::Warn,
                        format!("invalid bhop mode '{raw}' (expected off|jump|slide|auto)"),
                    );
                }
            },
            ModCommand::CycleMap => {
                self.pending_mod_actions.push(ModCommand::CycleMap);
                self.log(ConsoleLogLevel::Info, "cycling map...");
            }
            ModCommand::Reconnect => {
                self.pending_mod_actions.push(ModCommand::Reconnect);
                self.log(ConsoleLogLevel::Info, "reconnecting...");
            }
            ModCommand::Bind { key: None, .. } => {
                let binds = self.mods.list_binds();
                if binds.is_empty() {
                    self.log(ConsoleLogLevel::Info, "no binds");
                } else {
                    let lines: Vec<String> =
                        binds.iter().map(|(k, v)| format!("{k} = {v}")).collect();
                    self.log(ConsoleLogLevel::Info, lines.join(" | "));
                }
            }
            ModCommand::Bind {
                key: Some(key),
                command: None,
            } => {
                let cur = self.mods.get_bind(&key).unwrap_or("(unbound)").to_string();
                self.log(ConsoleLogLevel::Info, format!("{key} = {cur}"));
            }
            ModCommand::Bind {
                key: Some(key),
                command: Some(command),
            } => {
                self.mods.bind_key(&key, &command);
                self.log(ConsoleLogLevel::Info, format!("bound {key} -> {command}"));
            }
            ModCommand::Unbind { target } => {
                if target.eq_ignore_ascii_case("all") {
                    let count = self.mods.unbind_all();
                    self.log(ConsoleLogLevel::Info, format!("cleared {count} binds"));
                } else if self.mods.unbind_key(&target) {
                    self.log(ConsoleLogLevel::Info, format!("unbound {target}"));
                } else {
                    self.log(ConsoleLogLevel::Warn, format!("{target} is not bound"));
                }
            }
            ModCommand::ResolutionScaleMillis(val) => {
                self.pending_mod_actions
                    .push(ModCommand::ResolutionScaleMillis(val));
                if let Some(m) = val {
                    self.log(
                        ConsoleLogLevel::Info,
                        format!("resolution scale -> {:.2}", m as f32 / 1000.0),
                    );
                } else {
                    self.log(ConsoleLogLevel::Info, "resolution scale query");
                }
            }
            ModCommand::Shadows(val) => {
                self.pending_mod_actions.push(ModCommand::Shadows(val));
                self.log(ConsoleLogLevel::Info, format!("shadows -> {val:?}"));
            }
            ModCommand::ShowFps(val) => {
                self.pending_mod_actions.push(ModCommand::ShowFps(val));
                self.log(ConsoleLogLevel::Info, format!("fps -> {val:?}"));
            }
            ModCommand::ChangeMap(name) => {
                self.pending_mod_actions
                    .push(ModCommand::ChangeMap(name.clone()));
                self.log(ConsoleLogLevel::Info, format!("map -> {name}"));
            }
        }
    }

    /// Build the asset-free `OverlayDrawList` (quads + text) using `kr_console::overlay`.
    pub fn build_overlay_draw_list(
        &self,
        viewport_w: f32,
        viewport_h: f32,
        blink_secs: f32,
    ) -> crate::overlay::OverlayDrawList {
        let cfg = crate::overlay::ConsoleConfig::default();
        let entries: Vec<crate::overlay::LogEntry> =
            self.logs.iter().map(crate::overlay::LogEntry::from).collect();
        let refs: Vec<&crate::overlay::LogEntry> = entries.iter().collect();
        let mut input = crate::overlay::InputLine::new();
        input.set_text(&self.input_buffer);
        crate::overlay::build_draw_list(viewport_w, viewport_h, &cfg, &refs, 0, &input, blink_secs)
    }

    /// Build pure-quad overlay geometry using the embedded 8x8 ASCII bitmap font (`kr_console::font`).
    pub fn build_overlay_bitmap_quads(
        &self,
        viewport_w: f32,
        viewport_h: f32,
        blink_secs: f32,
    ) -> Vec<crate::overlay::OverlayQuad> {
        let cfg = crate::overlay::ConsoleConfig::default();
        let entries: Vec<crate::overlay::LogEntry> =
            self.logs.iter().map(crate::overlay::LogEntry::from).collect();
        let refs: Vec<&crate::overlay::LogEntry> = entries.iter().collect();
        let mut input = crate::overlay::InputLine::new();
        input.set_text(&self.input_buffer);
        crate::overlay::build_bitmap_quads(viewport_w, viewport_h, &cfg, &refs, 0, &input, blink_secs)
    }

    /// Drain queued mod and server actions as `ClientPredictionIntent` values for the frame loop.
    pub fn drain_prediction_intents(&mut self) -> Vec<crate::commands::ClientPredictionIntent> {
        use crate::commands::ClientPredictionIntent;
        let mut out = Vec::new();
        for cmd in self.pending_mod_actions.drain(..) {
            match cmd {
                ModCommand::Bhop(Some(m)) => out.push(ClientPredictionIntent::SetBhopMode(m)),
                ModCommand::Bhop(None) => {}
                ModCommand::CycleMap => out.push(ClientPredictionIntent::CycleMap),
                ModCommand::ChangeMap(m) => out.push(ClientPredictionIntent::ChangeMap(m)),
                ModCommand::ResolutionScaleMillis(v) => {
                    out.push(ClientPredictionIntent::SetResolutionScaleMillis(v))
                }
                ModCommand::Shadows(v) => out.push(ClientPredictionIntent::SetShadows(v)),
                ModCommand::ShowFps(v) => out.push(ClientPredictionIntent::SetShowFps(v)),
                ModCommand::Reconnect => out.push(ClientPredictionIntent::Reconnect),
                ModCommand::Bind { .. } | ModCommand::Unbind { .. } => {}
            }
        }
        for (command, args) in self.pending_server_actions.drain(..) {
            out.push(ClientPredictionIntent::ServerChat { command, args });
        }
        out
    }

    fn apply_mod_command(&mut self, cmd: ModCommand, ui: &mut KrUiDocument) {
        match cmd {
            ModCommand::Bhop(None) => {
                let mode = self.mods.config.bhop_mode;
                self.log(
                    ConsoleLogLevel::Info,
                    format!("Bhop - {} ({})", mode.label(), mode.short_name()),
                );
            }
            ModCommand::Bhop(Some(raw)) => match BhopMode::parse(&raw) {
                Some(mode) => {
                    self.mods.set_bhop_mode(mode);
                    self.mods.sync_settings_dom(ui);
                    self.log(
                        ConsoleLogLevel::Info,
                        format!("Bhop - {} ({})", mode.label(), mode.short_name()),
                    );
                }
                None => {
                    self.log(
                        ConsoleLogLevel::Warn,
                        format!("invalid bhop mode '{raw}' (expected off|jump|slide|auto)"),
                    );
                }
            },
            ModCommand::CycleMap => {
                self.pending_mod_actions.push(ModCommand::CycleMap);
                self.log(ConsoleLogLevel::Info, "cycling map...");
            }
            ModCommand::Reconnect => {
                self.pending_mod_actions.push(ModCommand::Reconnect);
                self.log(ConsoleLogLevel::Info, "reconnecting...");
            }
            ModCommand::Bind { key: None, .. } => {
                let binds = self.mods.list_binds();
                if binds.is_empty() {
                    self.log(ConsoleLogLevel::Info, "no binds");
                } else {
                    let lines: Vec<String> =
                        binds.iter().map(|(k, v)| format!("{k} = {v}")).collect();
                    self.log(ConsoleLogLevel::Info, lines.join(" | "));
                }
            }
            ModCommand::Bind {
                key: Some(key),
                command: None,
            } => {
                let cur = self.mods.get_bind(&key).unwrap_or("(unbound)").to_string();
                self.log(ConsoleLogLevel::Info, format!("{key} = {cur}"));
            }
            ModCommand::Bind {
                key: Some(key),
                command: Some(command),
            } => {
                self.mods.bind_key(&key, &command);
                self.log(ConsoleLogLevel::Info, format!("bound {key} -> {command}"));
            }
            ModCommand::Unbind { target } => {
                if target.eq_ignore_ascii_case("all") {
                    let removed = self.mods.unbind_all();
                    self.log(
                        ConsoleLogLevel::Info,
                        format!("unbound {removed} session bind(s)"),
                    );
                } else if self.mods.unbind_key(&target) {
                    self.log(ConsoleLogLevel::Info, format!("unbound {target}"));
                } else {
                    self.log(ConsoleLogLevel::Warn, format!("{target} was not bound"));
                }
            }
            ModCommand::ResolutionScaleMillis(None) => {
                self.log(
                    ConsoleLogLevel::Info,
                    format!("res = {:.2}", self.mods.config.resolution_scale),
                );
            }
            ModCommand::ResolutionScaleMillis(Some(millis)) => {
                let scale = (millis as f32 / 1000.0).clamp(0.25, 2.0);
                self.mods.config.resolution_scale = scale;
                self.pending_mod_actions
                    .push(ModCommand::ResolutionScaleMillis(Some(millis)));
                self.log(ConsoleLogLevel::Info, format!("res = {scale:.2}"));
            }
            ModCommand::Shadows(None) => {
                self.log(
                    ConsoleLogLevel::Info,
                    format!(
                        "shadows = {}",
                        if self.mods.config.shadows_enabled {
                            "on"
                        } else {
                            "off"
                        }
                    ),
                );
            }
            ModCommand::Shadows(Some(on)) => {
                self.mods.config.shadows_enabled = on;
                self.pending_mod_actions.push(ModCommand::Shadows(Some(on)));
                self.log(
                    ConsoleLogLevel::Info,
                    format!("shadows = {}", if on { "on" } else { "off" }),
                );
            }
            ModCommand::ShowFps(None) => {
                self.log(
                    ConsoleLogLevel::Info,
                    format!(
                        "fps = {}",
                        if self.mods.config.show_fps { "on" } else { "off" }
                    ),
                );
            }
            ModCommand::ShowFps(Some(on)) => {
                self.mods.config.show_fps = on;
                self.pending_mod_actions.push(ModCommand::ShowFps(Some(on)));
                self.log(
                    ConsoleLogLevel::Info,
                    format!("fps = {}", if on { "on" } else { "off" }),
                );
            }
            ModCommand::ChangeMap(name) => {
                self.pending_mod_actions
                    .push(ModCommand::ChangeMap(name.clone()));
                self.log(ConsoleLogLevel::Info, format!("switching map -> {name}"));
            }
        }
    }

    fn flip_toggle(&mut self, key: &str, arg: Option<&str>) -> bool {
        let forced = match arg {
            Some("start") | Some("on") | Some("1") | Some("true") => Some(true),
            Some("stop") | Some("off") | Some("0") | Some("false") => Some(false),
            _ => None,
        };
        if let Some((_, val)) = self.toggles.iter_mut().find(|(k, _)| k == key) {
            *val = forced.unwrap_or(!*val);
            return *val;
        }
        let initial = forced.unwrap_or(true);
        self.toggles.push((key.to_string(), initial));
        initial
    }

    /// Synchronize console visibility, log lines, and input buffer into the real `kr-ui` DOM.
    pub fn sync_dom(&self, ui: &mut KrUiDocument) {
        if !self.mounted {
            return;
        }
        ui.set_id_style(
            CONSOLE_ROOT_ID,
            "display",
            if self.open { "block" } else { "none" },
        );

        let rendered: String = self
            .logs
            .iter()
            .rev()
            .take(16)
            .rev()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        ui.set_id_text(CONSOLE_LOG_ID, &rendered);
        let hints_text = if self.input_buffer.trim().is_empty() {
            String::new()
        } else {
            self.hints_for_prefix(&self.input_buffer, 4).join(" | ")
        };
        ui.set_id_text(CONSOLE_HINTS_ID, &hints_text);
        ui.set_id_text(CONSOLE_INPUT_ID, format!("> {}", self.input_buffer));

        if self.mirror_to_chat {
            if let Some(last) = self.logs.last() {
                ui.set_id_text(REAL_CHAT_LIST_ID, &last.text);
            }
        }
    }

    /// Layout and paint the live `KrUiDocument` containing the mounted console.
    pub fn layout_and_paint(&self, ui: &KrUiDocument, width: f32, height: f32) -> Vec<DomPaintCmd> {
        ui.layout_and_paint(width, height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mounts_on_real_body_html_and_executes_recovered_commands() {
        let required = [
            kr_ui::kr_document::DEFAULT_BODY_HTML_PATH,
            kr_ui::kr_document::DEFAULT_UA_KST_PATH,
            kr_ui::kr_document::DEFAULT_FRVR_KST_PATH,
            kr_ui::kr_document::DEFAULT_IO_KST_PATH,
            kr_ui::kr_document::DEFAULT_MAIN_CSS_PATH,
        ];
        if required.iter().any(|p| !std::path::Path::new(p).exists()) {
            eprintln!("skip: local Krunker UI assets are not present on this runner");
            return;
        }
        let mut ui = KrUiDocument::load_default().expect("load real Krunker body.html + kst");
        assert!(ui.doc.by_id(REAL_UI_BASE_ID).is_some());
        assert!(ui.doc.by_id(REAL_CHAT_LIST_ID).is_some());
        assert!(ui.doc.by_id(REAL_DEBUG_STATS_ID).is_some());

        let mut console = DevConsole::new();
        console.mirror_to_chat = true;
        console.mount(&mut ui).expect("mount console");
        assert!(console.is_mounted());
        assert!(ui.doc.by_id(CONSOLE_ROOT_ID).is_some());

        // Execute real dev-tools command
        let out = console.submit("addbot", &mut ui);
        assert_eq!(
            out,
            CommandOutcome::ServerAction {
                command: "addbot".into(),
                args: vec![]
            }
        );

        // Execute real chat slash command
        let out2 = console.submit("/ping", &mut ui);
        assert_eq!(
            out2,
            CommandOutcome::ServerAction {
                command: "/ping".into(),
                args: vec![]
            }
        );

        // Execute real client toggle
        let out3 = console.submit("debugrender", &mut ui);
        assert_eq!(
            out3,
            CommandOutcome::ClientToggle {
                key: "__frvr-krunker-dev-tools-render-debug".into(),
                arg: None
            }
        );

        // Verify history navigation
        assert_eq!(console.history.prev(), Some("debugrender"));
        assert_eq!(console.history.prev(), Some("/ping"));
        assert_eq!(console.history.prev(), Some("addbot"));
        assert_eq!(console.history.next(), Some("/ping"));

        // Verify layout + paint runs against real KrUiDocument
        let cmds = console.layout_and_paint(&ui, 1280.0, 720.0);
        assert!(!cmds.is_empty(), "expected non-empty paint commands");
    }

    fn minimal_test_ui() -> KrUiDocument {
        let doc = kr_ui::html_parse::DomDocument::parse_html(
            "<div id=\"uiBase\"><div id=\"chatList\"></div><div id=\"menuWindow\"></div></div>",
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
        KrUiDocument { doc, sheet, stats }
    }

    #[test]
    fn tab_completion_hints_and_mod_commands_work() {
        let mut ui = minimal_test_ui();
        let mut console = DevConsole::new();
        console.mount(&mut ui).expect("mount");
        console.mods.mount_settings(&mut ui).expect("mount mods");

        // Prefix completion & hints
        let matches = console.complete_prefix("b");
        assert!(matches.contains(&"bhop"));
        assert!(matches.contains(&"bind"));

        let hints = console.hints_for_prefix("bh", 4);
        assert_eq!(hints.len(), 1);
        assert!(hints[0].contains("bhop [off|jump|slide|auto]"));

        // Tab cycling ("ban" sorts ahead of "bhop" and "bind" with parity commands merged)
        console.input_buffer = "b".to_string();
        let first = console.apply_tab_completion().expect("first tab");
        assert_eq!(first, "ban");
        assert!(matches.contains(&"ban"));
        console.input_buffer = "bh".to_string();
        let bh_match = console.apply_tab_completion().expect("bh tab");
        assert_eq!(bh_match, "bhop");
        console.input_buffer = "bi".to_string();
        let bi_match = console.apply_tab_completion().expect("bi tab");
        assert_eq!(bi_match, "bind");

        // Mod commands
        assert_eq!(
            console.submit("bhop slide", &mut ui),
            CommandOutcome::ModAction(ModCommand::Bhop(Some("slide".to_string())))
        );
        assert_eq!(console.mods.config.bhop_mode, BhopMode::SlideHop);

        console.submit("bind KeyG cycle", &mut ui);
        assert_eq!(console.mods.get_bind("KeyG"), Some("cycle"));

        console.submit("unbind KeyG", &mut ui);
        assert_eq!(console.mods.get_bind("KeyG"), None);

        console.submit("res 1.5", &mut ui);
        assert!((console.mods.config.resolution_scale - 1.5).abs() < 1e-4);

        console.submit("shadows off", &mut ui);
        assert!(!console.mods.config.shadows_enabled);

        console.submit("fps off", &mut ui);
        assert!(!console.mods.config.show_fps);

        console.submit("cycle", &mut ui);
        console.submit("reconnect", &mut ui);
        console.submit("map sandstorm", &mut ui);
        assert!(console.pending_mod_actions.contains(&ModCommand::CycleMap));
        assert!(console.pending_mod_actions.contains(&ModCommand::Reconnect));
        assert!(console
            .pending_mod_actions
            .contains(&ModCommand::ChangeMap("sandstorm".to_string())));

        // /cmd chat-command interception
        assert!(console.handle_chat_command("/bhop auto", &mut ui));
        assert_eq!(console.mods.config.bhop_mode, BhopMode::AutoSlide);
        assert!(!console.handle_chat_command("/ping", &mut ui));
        assert!(!console.handle_chat_command("hello world", &mut ui));
    }

    #[test]
    fn headless_overlay_bitmap_quads_and_prediction_intents_work() {
        let mut console = DevConsole::new();
        assert!(console.registry.specs().len() >= 140);
        console.submit_headless("echo hello krunkrust");
        console.submit_headless("bhop auto");
        console.submit_headless("map burg");
        console.submit_headless("god");

        assert_eq!(console.mods.config.bhop_mode, BhopMode::AutoSlide);
        let draw = console.build_overlay_draw_list(1280.0, 720.0, 0.1);
        assert!(!draw.quads.is_empty());
        assert!(!draw.texts.is_empty());

        let bitmap = console.build_overlay_bitmap_quads(1280.0, 720.0, 0.1);
        assert!(!bitmap.is_empty());

        let intents = console.drain_prediction_intents();
        assert!(intents.len() >= 2);
        assert!(console.drain_prediction_intents().is_empty());
    }
}
