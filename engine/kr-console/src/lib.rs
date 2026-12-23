//! Real in-game developer console backed by `kr-ui`'s real DOM + CSS engine
//! (`body.html`, `ua.kst`, `frvr.kst`, `io.kst`, `main.css`) and the real
//! command set recovered from `krunker-linux` and `_meta/ida-playable/`.

pub mod commands;
pub mod console;
pub mod history;

pub use commands::{CommandKind, CommandOutcome, CommandRegistry, CommandSpec};
pub use console::{
    ConsoleLogLevel, ConsoleLogLine, DevConsole, REAL_CHAT_INPUT_ID, REAL_CHAT_LIST_ID,
    REAL_DEBUG_STATS_ID, REAL_UI_BASE_ID,
};
pub use history::CommandHistory;
