//! In-house authoritative Krunker game + matchmaker server (`kr-server`).
//!
//! Speaks the real Krunker MessagePack-over-WebSocket wire protocol (`kr_live::protocol`),
//! implements the full `matchmaker.beta.krunker.io` REST contract (`/generate-token`,
//! `/ping-list`, `/ping`, `/seek-game`, `/game-list`), and runs IDA-ported authoritative
//! simulation (`0xfe3030`, `0xff6c60`, `0xff7ef0`, `0xff8e80`, `0xfd60f0`, `0x1002680`,
//! `0x100aa70`, `0x1010e10`, `0x1036050`, `0x10416b0`, `0x10566d0`).

pub mod bot_nn;
pub mod commands;
pub mod human_trace;
pub mod listener;
pub mod protocol;
pub mod replication;
pub mod room;
pub mod scoring;
pub mod session;
pub mod sim;
pub mod simbots;

pub use bot_nn::{
    global_policy, init_global_policy_from_path, BotAction, BotObservation, BotPolicyNet,
    DemoRecorder, ACT_DIM, HIDDEN1, HIDDEN2, OBS_DIM,
};

pub use listener::{
    generate_validation_token, KrServer, NoTlsAcceptor, ServerConfig, ServerStream, TlsAcceptor,
    DEFAULT_DATA_QUERY_VERSION,
};
pub use protocol::{
    axes_from_move_dir, encode_s2c_with_trailer, parse_client_packet, s2c_opcode_to_wire,
    ClientPacket, WsHandshakeParams, DEFAULT_LUAU_VERSION, DEFAULT_SEND_FREQUENCY_HZ,
    DEFAULT_TICK_RATE_HZ, HEARTBEAT_INTERVAL_MS, HEARTBEAT_STALE_MS, HEARTBEAT_TIMEOUT_MS,
    S2C_OPCODE_TABLE,
};
pub use commands::{ClientToggleState, CommandResult, ServerCommand};
pub use human_trace::{HumanTraceRecorder, PreStepState, TraceDamageEvent, TRACE_SCHEMA_VERSION};
pub use room::{Room, RoomManager};
pub use scoring::{KillRecord, MatchEndSummary, MatchPhase, ScoringState};
pub use session::{AccountSession, SessionStore};
pub use sim::{PlayerInputStep, PlayerSim, SpatialWorld, WeaponDef, WorldCollider};
pub use simbots::{BotControlFlags, SimAgent, SimBehavior, SimConfig};
