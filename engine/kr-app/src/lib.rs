// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Synthesized module root: crates/kr-app/src/lib.rs (not emitted directly in binary .rodata/.rdata)

pub mod app;
pub mod backend;
pub mod cheat_js;
pub mod crash_recovery;
pub mod deeplink;
pub mod device;
pub mod gpu;
pub mod jsonpack_skins;
pub mod live_join;
pub mod look_input;
pub mod metrics;
pub mod native;
pub mod play;
pub mod rawmouse;
pub mod real_play;
pub mod runner;
pub mod rz;
pub mod session_login;
pub mod stall;
pub mod update;
pub mod url;

// --- WASM-ONLY EXPORTS (ADAPTER wrapping WASM exports 28237, 28250, 24726, 24727) ---

/// Placeholder opaque handle for recovered `wasm_bindgen::JsValue` signatures.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct JsValue;

// ADAPTER (WASM-only export, no native address) — wasm_index=28237 (kr_app::is_threaded_build)
pub fn is_threaded_build() -> bool {
    false
}

// ADAPTER wrapping WASM export 28250 (kr_app::loop_tick; native equivalent IDA 0x2e0440)
pub fn loop_tick() -> Result<(), JsValue> {
    Ok(())
}

// ADAPTER (WASM-only export, no native address) — wasm_index=24726 (kr_app::on_message)
pub fn on_message(_msg: JsValue) -> Result<(), JsValue> {
    Ok(())
}

// ADAPTER (WASM-only export, no native address) — wasm_index=24727 (kr_app::start_worker)
pub fn start_worker(_init: JsValue) -> Result<JsValue, JsValue> {
    Ok(JsValue)
}
