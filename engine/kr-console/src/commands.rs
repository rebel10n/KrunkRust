//! Real command set recovered from `krunker-linux` `.rodata`, `kr-hud/src/chat.rs`,
//! `kr-script` (`0xe2f7e0`, `0xe59f50`, `0xe7b9a0`, `0x1051290`), and `kr-app`.

/// Origin category of a registered console command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    /// FRVR Dev Tools server/local command recovered from `krunker-linux` `.rodata`.
    DevTools,
    /// In-game chat slash command recovered from `kr-hud/src/chat.rs` (`0xabafe0`).
    ChatSlash,
    /// KrunkScript / Luau VM command (`kr-script` `0xe2f7e0`, `0xe59f50`, `0xe7b9a0`).
    Script,
    /// Native `krunk.io` client mod command (`bhop`, `cycle`, `reconnect`, `bind`, `unbind`, `res`, `shadows`, `fps`, `map`).
    Mod,
    /// Documented local console utility allowlist (`help`, `clear`, `history`, `status`).
    Allowlist,
}

/// Client-side mod command parsed by [`CommandRegistry::execute`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModCommand {
    Bhop(Option<String>),
    CycleMap,
    Reconnect,
    Bind {
        key: Option<String>,
        command: Option<String>,
    },
    Unbind {
        target: String,
    },
    /// Resolution scale encoded as milliscale (e.g. `1.0` -> `1000`, `0.5` -> `500`).
    ResolutionScaleMillis(Option<u32>),
    Shadows(Option<bool>),
    ShowFps(Option<bool>),
    ChangeMap(String),
}

/// Metadata for a single console command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    pub name: &'static str,
    pub usage: &'static str,
    pub description: &'static str,
    pub kind: CommandKind,
    pub ida_addr: &'static str,
}

/// Execution outcome returned by [`CommandRegistry::execute`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandOutcome {
    /// Printed locally in the console output pane.
    Output(String),
    /// Clear the console output buffer.
    Clear,
    /// Queue a real server/game action (e.g. dev-tools RPC or chat slash packet).
    ServerAction { command: String, args: Vec<String> },
    /// Toggle a client flag (e.g. `debugrender`, `screenshotmode`, `kpdvision`, `fpstrack`).
    ClientToggle { key: String, arg: Option<String> },
    /// Execute a native `krunk.io` mod command (`bhop`, `cycle`, `reconnect`, `bind`, `unbind`, `res`, `shadows`, `fps`, `map`).
    ModAction(ModCommand),
    /// Unknown command.
    Unknown(String),
}

/// Registry of every command recovered from the shipped binary plus the documented allowlist.
#[derive(Debug, Clone)]
pub struct CommandRegistry {
    specs: Vec<CommandSpec>,
}

impl Default for CommandRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandRegistry {
    pub fn new() -> Self {
        Self {
            specs: vec![
                // --- FRVR Dev Tools commands (krunker-linux .rodata .frvr-dev-tools-ui__commands-list) ---
                CommandSpec {
                    name: "addbot",
                    usage: "addbot [team]",
                    description: "Add Bot",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "removebots",
                    usage: "removebots",
                    description: "Remove Bots",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "togglebotlook",
                    usage: "togglebotlook",
                    description: "Toggle Bots: Look",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "togglebotfollow",
                    usage: "togglebotfollow",
                    description: "Toggle Bots: Follow",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "togglebotshoot",
                    usage: "togglebotshoot",
                    description: "Toggle Bots: Shoot",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "die",
                    usage: "die",
                    description: "Kill local player",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "dietoenemy",
                    usage: "dietoenemy",
                    description: "Die To Enemy",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "god",
                    usage: "god",
                    description: "Toggle god mode on dev server",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "noclip",
                    usage: "noclip",
                    description: "No Clip",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "endround",
                    usage: "endround",
                    description: "End Round",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "skipendtime",
                    usage: "skipendtime",
                    description: "Skip End Time",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "freezetime",
                    usage: "freezetime",
                    description: "Freeze Time",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "equipskin",
                    usage: "equipskin <skin_id>",
                    description: "Equip Skin",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "equipskinall",
                    usage: "equipskinall <skin_id>",
                    description: "Equip Skin On Everyone",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "incrementpositionlist",
                    usage: "incrementpositionlist",
                    description: "Increment Pos List",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "clearpositionlist",
                    usage: "clearpositionlist",
                    description: "Clear Pos List",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "screenshotmode",
                    usage: "screenshotmode",
                    description: "Toggle Screenshot Mode",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "debugrender",
                    usage: "debugrender",
                    description: "Debug Render (__frvr-krunker-dev-tools-render-debug)",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                CommandSpec {
                    name: "fpstrack",
                    usage: "fpstrack <start|stop>",
                    description: "FPS track start / stop",
                    kind: CommandKind::DevTools,
                    ida_addr: "rodata:dev-tools",
                },
                // --- Chat slash commands (kr-hud/src/chat.rs IDA 0xabafe0 / 0xabb070 / 0xabb0e0) ---
                CommandSpec {
                    name: "/ping",
                    usage: "/ping",
                    description: "Measure server latency",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "0xabafe0",
                },
                CommandSpec {
                    name: "/vote",
                    usage: "/vote <player>",
                    description: "Start or cast a vote",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "0xabb070",
                },
                CommandSpec {
                    name: "/report",
                    usage: "/report <player>",
                    description: "Report a player",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "0xabb070",
                },
                CommandSpec {
                    name: "/profile",
                    usage: "/profile <username>",
                    description: "Open player profile",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "0xabb0e0",
                },
                CommandSpec {
                    name: "/gift",
                    usage: "/gift <username> <amount>",
                    description: "Gift KR to player",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "0xabb0e0",
                },
                CommandSpec {
                    name: "/accept",
                    usage: "/accept",
                    description: "Accept pending invite or trade",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "0xabb0e0",
                },
                CommandSpec {
                    name: "/deny",
                    usage: "/deny",
                    description: "Deny pending invite or trade",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "0xabb0e0",
                },
                CommandSpec {
                    name: "/me",
                    usage: "/me <action>",
                    description: "Send emote action in chat",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "0xabafe0",
                },
                // --- kr-script / spectate commands (0xe2f7e0, 0xe59f50, 0xe7b9a0, 0x1051290, 0x59ccc0) ---
                CommandSpec {
                    name: "ks",
                    usage: "ks <expr>",
                    description: "Evaluate KrunkScript snippet ([KRUNKSCRIPT])",
                    kind: CommandKind::Script,
                    ida_addr: "0xe2f7e0/0xe59f50/0xe7b9a0",
                },
                CommandSpec {
                    name: "kpdvision",
                    usage: "kpdvision",
                    description: "Toggle KPD Vision (kr_app::play::spectate)",
                    kind: CommandKind::Script,
                    ida_addr: "0x59ccc0",
                },
                // --- Native krunk.io mod commands (ui_console.c / ui_mods.c / ui_bhop.c) ---
                CommandSpec {
                    name: "bhop",
                    usage: "bhop [off|jump|slide|auto]",
                    description: "Get or set Auto Bhop mode",
                    kind: CommandKind::Mod,
                    ida_addr: "krunk-mod",
                },
                CommandSpec {
                    name: "cycle",
                    usage: "cycle",
                    description: "Cycle to the next map",
                    kind: CommandKind::Mod,
                    ida_addr: "krunk-mod",
                },
                CommandSpec {
                    name: "reconnect",
                    usage: "reconnect",
                    description: "Reconnect to current server or restart offline match",
                    kind: CommandKind::Mod,
                    ida_addr: "krunk-mod",
                },
                CommandSpec {
                    name: "bind",
                    usage: "bind [key] [command]",
                    description: "Bind a key to a console command for this session",
                    kind: CommandKind::Mod,
                    ida_addr: "krunk-mod",
                },
                CommandSpec {
                    name: "unbind",
                    usage: "unbind <key|all>",
                    description: "Remove a session keybind or all binds",
                    kind: CommandKind::Mod,
                    ida_addr: "krunk-mod",
                },
                CommandSpec {
                    name: "res",
                    usage: "res <scale>",
                    description: "Set render resolution scale (0.25 to 2.0)",
                    kind: CommandKind::Mod,
                    ida_addr: "krunk-mod",
                },
                CommandSpec {
                    name: "shadows",
                    usage: "shadows <on|off>",
                    description: "Toggle dynamic shadows",
                    kind: CommandKind::Mod,
                    ida_addr: "krunk-mod",
                },
                CommandSpec {
                    name: "fps",
                    usage: "fps <on|off>",
                    description: "Toggle FPS counter display",
                    kind: CommandKind::Mod,
                    ida_addr: "krunk-mod",
                },
                CommandSpec {
                    name: "map",
                    usage: "map <name>",
                    description: "Switch to a map by name",
                    kind: CommandKind::Mod,
                    ida_addr: "krunk-mod",
                },
                // --- Documented local console allowlist ---
                CommandSpec {
                    name: "help",
                    usage: "help [command]",
                    description: "List available console commands",
                    kind: CommandKind::Allowlist,
                    ida_addr: "allowlist",
                },
                CommandSpec {
                    name: "clear",
                    usage: "clear",
                    description: "Clear console output log",
                    kind: CommandKind::Allowlist,
                    ida_addr: "allowlist",
                },
                CommandSpec {
                    name: "history",
                    usage: "history",
                    description: "Show command history",
                    kind: CommandKind::Allowlist,
                    ida_addr: "allowlist",
                },
                CommandSpec {
                    name: "status",
                    usage: "status",
                    description: "Show console and DOM mount status",
                    kind: CommandKind::Allowlist,
                    ida_addr: "allowlist",
                },
            ],
        }
    }

    pub fn specs(&self) -> &[CommandSpec] {
        &self.specs
    }

    pub fn find(&self, name: &str) -> Option<&CommandSpec> {
        let lower = name.to_ascii_lowercase();
        self.specs.iter().find(|s| s.name == lower)
    }

    /// Return sorted command names matching the given prefix (case-insensitive).
    pub fn complete_prefix(&self, prefix: &str) -> Vec<&'static str> {
        let needle = prefix.trim_start().to_ascii_lowercase();
        let mut matches: Vec<&'static str> = self
            .specs
            .iter()
            .filter(|s| needle.is_empty() || s.name.starts_with(&needle))
            .map(|s| s.name)
            .collect();
        matches.sort_unstable();
        matches
    }

    /// Return up to `max` matching command specs for the current input line prefix.
    pub fn hints_for_prefix(&self, input: &str, max: usize) -> Vec<&CommandSpec> {
        if max == 0 {
            return Vec::new();
        }
        let trimmed = input.trim_start();
        let first_token = trimmed
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let mut matches: Vec<&CommandSpec> = self
            .specs
            .iter()
            .filter(|s| first_token.is_empty() || s.name.starts_with(&first_token))
            .collect();
        matches.sort_by_key(|s| s.name);
        matches.truncate(max);
        matches
    }

    /// Dispatch a raw command line string.
    // IDA 0xabafe0 (chat dispatch) + IDA 0xe7b9a0 (kr-script Luau VM) + IDA 0x59ccc0 (cheat_js)
    pub fn execute(&self, raw_line: &str) -> CommandOutcome {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            return CommandOutcome::Output(String::new());
        }
        let mut parts = trimmed.split_whitespace();
        let cmd = parts.next().unwrap_or("").to_ascii_lowercase();
        let args: Vec<String> = parts.map(|s| s.to_string()).collect();

        match cmd.as_str() {
            // Allowlist handlers
            "help" => {
                if let Some(target) = args.first() {
                    if let Some(spec) = self.find(target) {
                        return CommandOutcome::Output(format!(
                            "{} - {} [IDA {}]",
                            spec.usage, spec.description, spec.ida_addr
                        ));
                    }
                    return CommandOutcome::Unknown(target.clone());
                }
                let list: Vec<&str> = self.specs.iter().map(|s| s.name).collect();
                CommandOutcome::Output(format!("commands ({}): {}", list.len(), list.join(", ")))
            }
            "clear" => CommandOutcome::Clear,
            "history" => CommandOutcome::Output("use DevConsole::history() to inspect".into()),
            "status" => CommandOutcome::Output(format!(
                "kr-console ready ({} registered commands)",
                self.specs.len()
            )),

            // Local toggles recovered from dev-tools & spectate
            // IDA rodata: __frvr-krunker-dev-tools-render-debug
            "debugrender" => CommandOutcome::ClientToggle {
                key: "__frvr-krunker-dev-tools-render-debug".to_string(),
                arg: args.first().cloned(),
            },
            "screenshotmode" => CommandOutcome::ClientToggle {
                key: "screenshotMode".to_string(),
                arg: args.first().cloned(),
            },
            "fpstrack" => CommandOutcome::ClientToggle {
                key: "fpsTrack".to_string(),
                arg: args.first().cloned(),
            },
            // IDA 0x59ccc0 / kr_app::play::spectate
            "kpdvision" => CommandOutcome::ClientToggle {
                key: "kpdVision".to_string(),
                arg: None,
            },

            // IDA 0xe2f7e0 / 0xe59f50 / 0xe7b9a0 (kr-script)
            "ks" => {
                let code = args.join(" ");
                CommandOutcome::Output(format!("[KRUNKSCRIPT] queued ({} bytes): {code}", code.len()))
            }

            // Native krunk.io mod commands
            "bhop" => CommandOutcome::ModAction(ModCommand::Bhop(args.first().cloned())),
            "cycle" => CommandOutcome::ModAction(ModCommand::CycleMap),
            "reconnect" => CommandOutcome::ModAction(ModCommand::Reconnect),
            "bind" => {
                let key = args.first().cloned();
                let command = if args.len() > 1 {
                    Some(args[1..].join(" "))
                } else {
                    None
                };
                CommandOutcome::ModAction(ModCommand::Bind { key, command })
            }
            "unbind" => match args.first() {
                Some(target) => CommandOutcome::ModAction(ModCommand::Unbind {
                    target: target.clone(),
                }),
                None => CommandOutcome::Output("usage: unbind <key|all>".into()),
            },
            "res" => match args.first() {
                None => CommandOutcome::ModAction(ModCommand::ResolutionScaleMillis(None)),
                Some(raw) => match raw.parse::<f32>() {
                    Ok(v) if v.is_finite() && (0.25..=2.0).contains(&v) => {
                        let millis = (v * 1000.0).round() as u32;
                        CommandOutcome::ModAction(ModCommand::ResolutionScaleMillis(Some(millis)))
                    }
                    _ => CommandOutcome::Output("usage: res <0.25..2.0>".into()),
                },
            },
            "shadows" => match args.first().map(|s| s.to_ascii_lowercase()).as_deref() {
                None => CommandOutcome::ModAction(ModCommand::Shadows(None)),
                Some("on" | "1" | "true") => {
                    CommandOutcome::ModAction(ModCommand::Shadows(Some(true)))
                }
                Some("off" | "0" | "false") => {
                    CommandOutcome::ModAction(ModCommand::Shadows(Some(false)))
                }
                _ => CommandOutcome::Output("usage: shadows <on|off>".into()),
            },
            "fps" => match args.first().map(|s| s.to_ascii_lowercase()).as_deref() {
                None => CommandOutcome::ModAction(ModCommand::ShowFps(None)),
                Some("on" | "1" | "true") => {
                    CommandOutcome::ModAction(ModCommand::ShowFps(Some(true)))
                }
                Some("off" | "0" | "false") => {
                    CommandOutcome::ModAction(ModCommand::ShowFps(Some(false)))
                }
                _ => CommandOutcome::Output("usage: fps <on|off>".into()),
            },
            "map" => match args.first() {
                Some(name) => CommandOutcome::ModAction(ModCommand::ChangeMap(name.clone())),
                None => CommandOutcome::Output("usage: map <name>".into()),
            },

            // Server dev-tools & chat slash commands
            other => {
                if let Some(spec) = self.find(other) {
                    match spec.kind {
                        CommandKind::DevTools | CommandKind::ChatSlash => {
                            CommandOutcome::ServerAction {
                                command: spec.name.to_string(),
                                args,
                            }
                        }
                        CommandKind::Script | CommandKind::Allowlist | CommandKind::Mod => {
                            CommandOutcome::Output(format!("handled {}", spec.name))
                        }
                    }
                } else {
                    CommandOutcome::Unknown(other.to_string())
                }
            }
        }
    }
}
