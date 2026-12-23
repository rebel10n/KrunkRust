// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Synthesized module root: crates/kr-sim/src/lib.rs (not emitted directly in binary .rodata/.rdata)

pub mod real_physics;

/// Thin compatibility re-export for `kr-hud`, `kr-screens`, `kr-render`, and `kr-app`
/// after deleting the invented `crates/kr-sim/src/engine.rs`.
pub mod engine {
    pub use crate::real_physics::{look_direction, SimEngine};
}

pub mod game;
pub mod script;
pub mod script_client;
pub mod world;
