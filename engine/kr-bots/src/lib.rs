//! Zero-dependency neural policy runtime for KrunkRust bots.
//!
//! Canonical format (decided 2026-12-24): `KRBOT1` shape (`48 -> 128 -> 64 -> 14`,
//! `15,438` f32 parameters), matching `engine/kr-server/src/bot_nn.rs`.
//! The older `/home/dev/src/krunk-bots/crates/krunk-bot-infer` (`KBW1`, `28 -> 16`)
//! is retained as recovered history only and is not wired into this workspace.
//!
//! Provides:
//! - Canonical 48-feature vector builder (`features`).
//! - Strict JSON MLP weight loader and forward pass (`policy`).
//! - Deterministic seeded human-likeness layer (`humanize`).
//!
//! No trained weights are bundled in this crate. At runtime [`global_policy`] returns
//! `None` until `KR_BOT_POLICY_JSON` (or [`load_global_policy_json`]) supplies a real
//! weights file produced by the trainer.

pub mod features;
pub mod humanize;
pub mod json;
pub mod krbot2;
pub mod policy;

pub use features::{
    build_feature_vector, build_feature_vector_into, BotFeatures, ACT_DIM, FEATURE_NAMES, OBS_DIM,
    OUTPUT_NAMES,
};
pub use humanize::{
    apply_humanizer, ActionContext, HumanizedDecision, HumanizerConfig, HumanizerState,
    ReactionLatencyConfig, ReactionLatencyState, SeededRng,
};
pub use krbot2::{
    global_loaded_policy, reset_unknown_mode_id_fallbacks, sanitize_mode_context,
    set_global_loaded_policy, unknown_mode_id_fallbacks, Krbot2Policy, LoadedPolicy,
    KRBOT2_EMBED_PARAMS, KRBOT2_FILE_BYTES, KRBOT2_HEADER_BYTES, KRBOT2_INPUT_DIM, KRBOT2_MAGIC,
    KRBOT2_MODE_EMBED_DIM, KRBOT2_MODE_OBS_DIM, KRBOT2_NUM_MODES, KRBOT2_TOTAL_PARAMS,
    MODE_FEATURE_NAMES, WEIGHTS_SCHEMA_V2,
};
pub use policy::{
    forward_canonical_v1, global_policy, load_global_policy_json, load_global_policy_krbot,
    set_global_policy, Activation, DecodedAction, DenseLayer, PolicyNet, KRBOT_FILE_BYTES,
    KRBOT_HEADER_BYTES, KRBOT_HIDDEN1, KRBOT_HIDDEN2, KRBOT_MAGIC, KRBOT_TOTAL_PARAMS,
    MAX_ABS_WEIGHT, POLICY_BIN_ENV, POLICY_JSON_ENV, POLICY_LEGACY_ENV, WEIGHTS_SCHEMA_V1,
};
