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

use crate::commands::{CommandOutcome, CommandRegistry};
use crate::history::CommandHistory;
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
    pub logs: Vec<ConsoleLogLine>,
    pub pending_server_actions: Vec<(String, Vec<String>)>,
    pub toggles: Vec<(String, bool)>,
    mounted: bool,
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
            logs: Vec::new(),
            pending_server_actions: Vec::new(),
            toggles: Vec::new(),
            mounted: false,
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

    /// Submit a command line, record it in history, execute it, and sync the DOM.
    pub fn submit(&mut self, line: &str, ui: &mut KrUiDocument) -> CommandOutcome {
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
            CommandOutcome::Unknown(cmd) => {
                self.log(ConsoleLogLevel::Warn, format!("unknown command: {cmd}"));
            }
        }

        self.sync_dom(ui);
        outcome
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
}
