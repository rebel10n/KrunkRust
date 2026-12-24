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
                // --- KrunkNative parity commands (from shared/src/chat_commands.c & client/src/ui/ui_console.c) ---
                CommandSpec {
                    name: "cls",
                    usage: "cls",
                    description: "alias for clear",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "echo",
                    usage: "echo",
                    description: "print text to console",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "print",
                    usage: "print",
                    description: "alias for echo",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "resetbinds",
                    usage: "resetbinds",
                    description: "reset all key binds",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "reset_binds",
                    usage: "reset_binds",
                    description: "alias for resetbinds",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "alias",
                    usage: "alias",
                    description: "define a session command alias",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "exec",
                    usage: "exec",
                    description: "run multiple commands separated by ;",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "connect",
                    usage: "connect",
                    description: "seek and connect through a matchmaker hostname or host:port",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "disconnect",
                    usage: "disconnect",
                    description: "disconnect and reset to default endpoints",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "reload",
                    usage: "reload",
                    description: "full reload in place (settings, binds, assets, menu, rejoin)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "quit",
                    usage: "quit",
                    description: "close the window",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "logout",
                    usage: "logout",
                    description: "log out of your account (the menu's Logout)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "console_reset",
                    usage: "console_reset",
                    description: "put the console back at its default place and size",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "ahk",
                    usage: "ahk",
                    description: "show current antihack key",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "version",
                    usage: "version",
                    description: "show current client version",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "build",
                    usage: "build",
                    description: "alias for version",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "verison",
                    usage: "verison",
                    description: "alias for version (historical typo compatibility)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "serverinfo",
                    usage: "serverinfo",
                    description: "alias for status",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "netinfo",
                    usage: "netinfo",
                    description: "show the game transport (WebRTC/WebSocket, UDP/TCP) and its state",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "toggle",
                    usage: "toggle",
                    description: "toggle a server boolean command (god, noclip, ...)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "update",
                    usage: "update",
                    description: "check for a newer client (check), install (now), or download",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "editor",
                    usage: "editor",
                    description: "open the current map in the map editor (an unsaved copy)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "tool_snap",
                    usage: "tool_snap",
                    description: "the Tool Gun's grid step in units (0.1 to 100), or off",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "show_navmeshes",
                    usage: "show_navmeshes",
                    description: "visualize generated source-style nav meshes in 3D (off to clear)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "ent_bbox",
                    usage: "ent_bbox",
                    description: "draw player and object movement boxes in 3D (no arg toggles)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "rt_debug",
                    usage: "rt_debug",
                    description: "overlay a ray tracing intermediate pass (off to clear)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "rt_materials_reload",
                    usage: "rt_materials_reload",
                    description: "re-read assets/materials/rt_materials.json",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "rt_mode",
                    usage: "rt_mode",
                    description: "show or set Ray Tracing mode (0 off, 1 shadows, 2 + AO, 3 + refl)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "strike_reward",
                    usage: "strike_reward",
                    description: "preview a Krunker Strike reward screen (battlepass)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "pos",
                    usage: "pos",
                    description: "show local player position",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "position",
                    usage: "position",
                    description: "alias for pos",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "rot",
                    usage: "rot",
                    description: "show local player rotation",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "rotation",
                    usage: "rotation",
                    description: "alias for rot",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "firstperson",
                    usage: "firstperson",
                    description: "back to the first-person camera",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "thirdperson",
                    usage: "thirdperson",
                    description: "over-the-shoulder camera (offline, devs, custom games that allow it)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "third",
                    usage: "third",
                    description: "alias for thirdperson",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "tpmesh",
                    usage: "tpmesh",
                    description: "alias for thirdperson",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "tp",
                    usage: "tp",
                    description: "teleport yourself to x y z or to a player",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bring",
                    usage: "bring",
                    description: "bring a player (or all/selector) to you or to x y z",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "give",
                    usage: "give",
                    description: "give a weapon (extra loadout slot) or an item",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "drop",
                    usage: "drop",
                    description: "drop the weapon in your hand in front of you",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "spawn",
                    usage: "spawn",
                    description: "spawn an Object Manager object, entity, or NPC at your crosshair",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "class",
                    usage: "class",
                    description: "switch your class now (dev): loadout, health, and optional secondary",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "classes",
                    usage: "classes",
                    description: "list classes and primary weapons",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "team",
                    usage: "team",
                    description: "switch teams (red|blue)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "kill",
                    usage: "kill",
                    description: "kill yourself or matching player/AI targets",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "ungod",
                    usage: "ungod",
                    description: "turn god mode off (self, target, or selector)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "smite",
                    usage: "smite",
                    description: "toggle smite-on-hit (self, target, or selector)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "notarget",
                    usage: "notarget",
                    description: "toggle notarget so bots and AIs ignore you",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "forcehide",
                    usage: "forcehide",
                    description: "toggle forcehide (self, target, or selector)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "unlimitedammo",
                    usage: "unlimitedammo",
                    description: "toggle unlimited ammo (self, target, or selector)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "score",
                    usage: "score",
                    description: "add score (default +100)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "xp",
                    usage: "xp",
                    description: "add XP to your own account (developer accounts)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "kr",
                    usage: "kr",
                    description: "add KR to your own account (developer accounts)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "say",
                    usage: "say",
                    description: "say something in chat",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "offline",
                    usage: "offline",
                    description: "switch to offline mode on an optional map",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "sandbox",
                    usage: "sandbox",
                    description: "play offline on the sandbox (editor test) map",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "c",
                    usage: "c",
                    description: "show connected players and menu count",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "server",
                    usage: "server",
                    description: "show current map/mode/player/tick info",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "players",
                    usage: "players",
                    description: "list connected players (id, name, team)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "ais",
                    usage: "ais",
                    description: "list active AI entities (sid, name)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "teams",
                    usage: "teams",
                    description: "list teams and players",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "end",
                    usage: "end",
                    description: "set match timer to 3 seconds",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "endless",
                    usage: "endless",
                    description: "toggle endless match timer",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "time",
                    usage: "time",
                    description: "set the match (round) timer (MM:SS)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "endtime",
                    usage: "endtime",
                    description: "set the end-screen timer (MM:SS)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "endvote",
                    usage: "endvote",
                    description: "force the end vote now",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "maps",
                    usage: "maps",
                    description: "list available maps",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "mode",
                    usage: "mode",
                    description: "switch game mode (no arg shows current)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "modes",
                    usage: "modes",
                    description: "list game modes",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "borders",
                    usage: "borders",
                    description: "toggle invisible map barriers",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "forcecol",
                    usage: "forcecol",
                    description: "toggle force collide on map objects",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "freezeothers",
                    usage: "freezeothers",
                    description: "freeze every other player where they stand, or let them go",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "build_fill",
                    usage: "build_fill",
                    description: "place count player builds in a stack beside you (load test)",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "summon",
                    usage: "summon",
                    description: "spawn a Soul Sanctum AI by name (no arg lists summonable names)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "ff",
                    usage: "ff",
                    description: "vote to forfeit the match with your team (ranked)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "forfeit",
                    usage: "forfeit",
                    description: "alias for /ff (vote to forfeit with your team)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "kick",
                    usage: "kick",
                    description: "kick a player (or selector)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "ban",
                    usage: "ban",
                    description: "ban a player account (or selector)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "unban",
                    usage: "unban",
                    description: "unban an account",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bans",
                    usage: "bans",
                    description: "list banned account ids",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "kpd",
                    usage: "kpd",
                    description: "grant or revoke K.P.D officer (on|off), or list applications (apps)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "ip",
                    usage: "ip",
                    description: "show a player's IP",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "banip",
                    usage: "banip",
                    description: "ban an IP in this lobby",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "unbanip",
                    usage: "unbanip",
                    description: "unban an IP",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "ipbans",
                    usage: "ipbans",
                    description: "list banned IPs",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "game",
                    usage: "game",
                    description: "send a game command",
                    kind: CommandKind::Allowlist,
                    ida_addr: "kn:ui_console.c",
                },
                CommandSpec {
                    name: "bot",
                    usage: "bot",
                    description: "spawn player-targeting auto-respawn bots",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_add",
                    usage: "bot_add",
                    description: "alias for bot",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_type",
                    usage: "bot_type",
                    description: "show or switch bot AI (nextbot or tfue)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_place",
                    usage: "bot_place",
                    description: "spawn a bot at your current position",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_kick",
                    usage: "bot_kick",
                    description: "remove bots by name, index, or all",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_kill",
                    usage: "bot_kill",
                    description: "kill bots by name, index, or all",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_list",
                    usage: "bot_list",
                    description: "list spawned bots",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_nav",
                    usage: "bot_nav",
                    description: "bot navigation counters and routes",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_config",
                    usage: "bot_config",
                    description: "show or update default bot options",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_mimic",
                    usage: "bot_mimic",
                    description: "bots copy one dev's inputs (on takes control, off releases)",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_stop",
                    usage: "bot_stop",
                    description: "toggle bot movement and attacking",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_start",
                    usage: "bot_start",
                    description: "resume bots after bot_stop",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_resume",
                    usage: "bot_resume",
                    description: "alias for bot_start",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_difficulty",
                    usage: "bot_difficulty",
                    description: "set bot difficulty: easy, normal, hard, max, or a number",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "bot_diff",
                    usage: "bot_diff",
                    description: "alias for bot_difficulty",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
                },
                CommandSpec {
                    name: "autofill",
                    usage: "autofill",
                    description: "turn bot lobby autofill on, off, or set target player count",
                    kind: CommandKind::ChatSlash,
                    ida_addr: "kn:chat_commands.c",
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
            "clear" | "cls" => CommandOutcome::Clear,
            "echo" | "print" => CommandOutcome::Output(args.join(" ")),
            "version" | "verison" => CommandOutcome::Output(format!(
                "kr-console {} ({} registered commands)",
                env!("CARGO_PKG_VERSION"),
                self.specs.len()
            )),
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

/// Intent emitted by client-side console/mod commands for the frame loop to
/// drain into `SimEngine::step` and `sync_network` client prediction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientPredictionIntent {
    SetBhopMode(String),
    ToggleConsole,
    CycleMap,
    ChangeMap(String),
    SetResolutionScaleMillis(Option<u32>),
    SetShadows(Option<bool>),
    SetShowFps(Option<bool>),
    Reconnect,
    ServerChat { command: String, args: Vec<String> },
}
