//! Mode-conditioned `KRBOT2` (`krunkbots-mlp-v2`) policy runtime.
//!
//! Layout:
//! - Core observation `[0..48]`: exact `KRBOT1` `FEATURE_NAMES`.
//! - Mode context `[48..64]`: `16` normalized mode-specific features (`MODE_FEATURE_NAMES`).
//! - Learned mode embedding `mode_embed[38][8]` (`304` `f32` params; `mode_id >= 38` falls back to row `0`).
//! - Concatenated input `48 + 16 + 8 = 72 -> 128 (relu) -> 64 (relu) -> 14 (identity)`.
//! - Total params: `18,814` `f32` values (`75,256` B payload + `36` B header = `75,292` B binary).
//!
//! `KRBOT1` stays the default path and is never altered by this module.

use crate::features::{ACT_DIM, FEATURE_NAMES, OBS_DIM};
use crate::json::{escape_json_string, parse_json, JsonValue, MAX_JSON_BYTES};
use crate::policy::{
    read_file_bounded, Activation, DenseLayer, PolicyNet, KRBOT_HIDDEN1, KRBOT_HIDDEN2,
    MAX_ABS_WEIGHT, POLICY_BIN_ENV, POLICY_JSON_ENV, POLICY_LEGACY_ENV,
};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, RwLock};

static UNKNOWN_MODE_ID_FALLBACKS: AtomicU64 = AtomicU64::new(0);
static WARNED_UNKNOWN_MODE: AtomicBool = AtomicBool::new(false);

/// Count of out-of-range `mode_id >= 38` calls that fell back to row `0` in `forward()`.
pub fn unknown_mode_id_fallbacks() -> u64 {
    UNKNOWN_MODE_ID_FALLBACKS.load(Ordering::Relaxed)
}

/// Reset the unknown `mode_id` fallback counter (intended for tests/metrics collection).
pub fn reset_unknown_mode_id_fallbacks() {
    UNKNOWN_MODE_ID_FALLBACKS.store(0, Ordering::Relaxed);
}

struct GlobalPolicyEntry {
    loaded: Arc<LoadedPolicy>,
    v1_cached: Option<Arc<PolicyNet>>,
}

static GLOBAL_LOADED_POLICY: OnceLock<RwLock<Option<GlobalPolicyEntry>>> = OnceLock::new();

fn build_global_entry(policy: Option<Arc<LoadedPolicy>>) -> Option<GlobalPolicyEntry> {
    policy.map(|loaded| {
        let v1_cached = match loaded.as_ref() {
            LoadedPolicy::V1(v1) => Some(Arc::new(v1.clone())),
            LoadedPolicy::V2(_) => None,
        };
        GlobalPolicyEntry { loaded, v1_cached }
    })
}

fn global_loaded_slot() -> &'static RwLock<Option<GlobalPolicyEntry>> {
    GLOBAL_LOADED_POLICY.get_or_init(|| {
        let try_load = |env_name: &str| -> Option<Arc<LoadedPolicy>> {
            let path = std::env::var(env_name).ok()?;
            let trimmed = path.trim();
            if trimmed.is_empty() {
                return None;
            }
            let res = if env_name == POLICY_JSON_ENV {
                read_file_bounded(Path::new(trimmed), MAX_JSON_BYTES)
                    .and_then(|b| {
                        String::from_utf8(b)
                            .map_err(|e| format!("invalid UTF-8 in {trimmed}: {e}"))
                    })
                    .and_then(|txt| LoadedPolicy::from_json_str(&txt))
            } else {
                LoadedPolicy::load_krbot_file(trimmed)
            };
            match res {
                Ok(policy) => Some(Arc::new(policy)),
                Err(e) => {
                    eprintln!("kr-bots failed to load {env_name} ({trimmed}): {e}");
                    None
                }
            }
        };
        let initial = try_load(POLICY_BIN_ENV)
            .or_else(|| try_load(POLICY_JSON_ENV))
            .or_else(|| try_load(POLICY_LEGACY_ENV));
        RwLock::new(build_global_entry(initial))
    })
}

/// Return the process-wide loaded policy (`KRBOT1` or `KRBOT2`), checking
/// `KR_BOT_POLICY_BIN`, then `KR_BOT_POLICY_JSON`, then legacy `KR_BOT_WEIGHTS`.
pub fn global_loaded_policy() -> Option<Arc<LoadedPolicy>> {
    global_loaded_slot()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|entry| Arc::clone(&entry.loaded))
}

/// Return a cached `Arc<PolicyNet>` clone for the loaded `KRBOT1` policy without
/// deep-cloning weights on every call (returns `None` if unset or `KRBOT2`).
pub fn global_v1_policy() -> Option<Arc<PolicyNet>> {
    global_loaded_slot()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|entry| entry.v1_cached.as_ref().map(Arc::clone))
}

/// Replace or clear the process-wide loaded policy (`KRBOT1` or `KRBOT2`) atomically.
pub fn set_global_loaded_policy(policy: Option<Arc<LoadedPolicy>>) {
    let entry = build_global_entry(policy);
    let mut guard = global_loaded_slot()
        .write()
        .unwrap_or_else(|e| e.into_inner());
    *guard = entry;
}

pub const WEIGHTS_SCHEMA_V2: &str = "krunkbots-mlp-v2";
pub const KRBOT2_MAGIC: [u8; 8] = *b"KRBOT2\0\0";
pub const KRBOT2_MODE_OBS_DIM: usize = 16;
pub const KRBOT2_NUM_MODES: usize = 38;
pub const KRBOT2_MODE_EMBED_DIM: usize = 8;
pub const KRBOT2_INPUT_DIM: usize = OBS_DIM + KRBOT2_MODE_OBS_DIM + KRBOT2_MODE_EMBED_DIM; // 72
pub const KRBOT2_EMBED_PARAMS: usize = KRBOT2_NUM_MODES * KRBOT2_MODE_EMBED_DIM; // 304
pub const KRBOT2_HEADER_BYTES: usize = 8 + 7 * 4; // 36
pub const KRBOT2_TOTAL_PARAMS: usize = KRBOT2_EMBED_PARAMS
    + (KRBOT2_INPUT_DIM * KRBOT_HIDDEN1 + KRBOT_HIDDEN1)
    + (KRBOT_HIDDEN1 * KRBOT_HIDDEN2 + KRBOT_HIDDEN2)
    + (KRBOT_HIDDEN2 * ACT_DIM + ACT_DIM); // 18,814
pub const KRBOT2_FILE_BYTES: usize = KRBOT2_HEADER_BYTES + KRBOT2_TOTAL_PARAMS * 4; // 75,292

/// Ordered mode-context feature names occupying concatenated slots `[48..64]`.
pub const MODE_FEATURE_NAMES: [&str; KRBOT2_MODE_OBS_DIM] = [
    "time_remaining_ratio",
    "score_diff_ratio",
    "lives_remaining_ratio",
    "is_team_mode",
    "obj_active",
    "obj_rel_x",
    "obj_rel_y",
    "obj_rel_z",
    "obj_dist",
    "obj_yaw_err",
    "obj_owner_state",
    "obj_progress_or_timer",
    "carry_or_role_state",
    "ally_flag_or_site_at_risk",
    "mode_resource_ratio",
    "ally_nearest_dist",
];

#[inline(always)]
fn clamp_finite(x: f32, min: f32, max: f32) -> f32 {
    if x.is_finite() {
        x.clamp(min, max)
    } else {
        0.0
    }
}

/// Sanitize a 16-element mode context array so NaN/Inf cannot poison the forward pass.
#[inline]
pub fn sanitize_mode_context(raw: &[f32; KRBOT2_MODE_OBS_DIM]) -> [f32; KRBOT2_MODE_OBS_DIM] {
    let mut out = [0.0f32; KRBOT2_MODE_OBS_DIM];
    for i in 0..KRBOT2_MODE_OBS_DIM {
        out[i] = clamp_finite(raw[i], -10.0, 10.0);
    }
    out
}

/// Mode-conditioned `KRBOT2` MLP policy (`72 -> 128 -> 64 -> 14` with `38x8` mode embedding).
#[derive(Debug, Clone, PartialEq)]
pub struct Krbot2Policy {
    pub schema: String,
    pub mode_embed: Vec<f32>, // [38][8] row-major = 304
    pub fc1: DenseLayer,      // 72 -> 128 (relu)
    pub fc2: DenseLayer,      // 128 -> 64 (relu)
    pub fc3: DenseLayer,      // 64 -> 14 (identity)
    pub is_fixture: bool,
}

/// Auto-dispatched loaded policy preserving `KRBOT1` as the default format.
#[derive(Debug, Clone, PartialEq)]
pub enum LoadedPolicy {
    V1(PolicyNet),
    V2(Krbot2Policy),
}

impl LoadedPolicy {
    /// Auto-detect `KRBOT1\0\0` vs `KRBOT2\0\0` magic header from binary bytes.
    pub fn from_krbot_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 8 {
            return Err("KRBOT buffer shorter than 8-byte magic header".to_string());
        }
        if bytes[..8] == crate::policy::KRBOT_MAGIC {
            PolicyNet::from_krbot_bytes(bytes).map(Self::V1)
        } else if bytes[..8] == KRBOT2_MAGIC {
            Krbot2Policy::from_krbot_bytes(bytes).map(Self::V2)
        } else {
            Err("unrecognized KRBOT magic header (expected KRBOT1 or KRBOT2)".to_string())
        }
    }

    /// Auto-detect `"krunkbots-mlp-v1"` vs `"krunkbots-mlp-v2"` from JSON text.
    /// Documents without a schema tag default to `KRBOT1`.
    pub fn from_json_str(json_text: &str) -> Result<Self, String> {
        let root = parse_json(json_text)?;
        let schema = root
            .as_object()
            .and_then(|o| o.get("schema"))
            .and_then(JsonValue::as_str)
            .unwrap_or(crate::policy::WEIGHTS_SCHEMA_V1);
        if schema == WEIGHTS_SCHEMA_V2 {
            Krbot2Policy::from_json_str(json_text).map(Self::V2)
        } else {
            PolicyNet::from_json_str(json_text).map(Self::V1)
        }
    }

    pub fn load_krbot_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path_ref = path.as_ref();
        let bytes = read_file_bounded(path_ref, KRBOT2_FILE_BYTES)?;
        Self::from_krbot_bytes(&bytes)
    }
}

impl Krbot2Policy {
    pub fn new(
        mode_embed: Vec<f32>,
        fc1: DenseLayer,
        fc2: DenseLayer,
        fc3: DenseLayer,
        is_fixture: bool,
    ) -> Result<Self, String> {
        if mode_embed.len() != KRBOT2_EMBED_PARAMS {
            return Err(format!(
                "mode_embed length mismatch: got {}, expected {KRBOT2_EMBED_PARAMS}",
                mode_embed.len()
            ));
        }
        if let Some(idx) = mode_embed
            .iter()
            .position(|v| !v.is_finite() || v.abs() > MAX_ABS_WEIGHT)
        {
            return Err(format!(
                "invalid mode_embed float at index {idx}: {} (must be finite and |w| <= {MAX_ABS_WEIGHT})",
                mode_embed[idx]
            ));
        }
        if (fc1.in_dim, fc1.out_dim, fc1.activation)
            != (KRBOT2_INPUT_DIM, KRBOT_HIDDEN1, Activation::Relu)
        {
            return Err("KRBOT2 fc1 must be 72 -> 128 (relu)".to_string());
        }
        if (fc2.in_dim, fc2.out_dim, fc2.activation)
            != (KRBOT_HIDDEN1, KRBOT_HIDDEN2, Activation::Relu)
        {
            return Err("KRBOT2 fc2 must be 128 -> 64 (relu)".to_string());
        }
        if (fc3.in_dim, fc3.out_dim, fc3.activation)
            != (KRBOT_HIDDEN2, ACT_DIM, Activation::Identity)
        {
            return Err("KRBOT2 fc3 must be 64 -> 14 (identity)".to_string());
        }
        Ok(Self {
            schema: WEIGHTS_SCHEMA_V2.to_string(),
            mode_embed,
            fc1,
            fc2,
            fc3,
            is_fixture,
        })
    }

    /// Exact parameter count (`18,814`).
    pub fn param_count(&self) -> usize {
        self.mode_embed.len() + self.fc1.param_count() + self.fc2.param_count() + self.fc3.param_count()
    }

    /// Warm-start a `KRBOT2` policy from a canonical `KRBOT1` (`48->128->64->14`) policy.
    /// Copies `fc1[:, 0..48]`, `b1`, `fc2`, `fc3` and zero-initializes `fc1[:, 48..72]` while
    /// seeding `mode_embed` with a deterministic non-zero distinct pattern across all 38 modes.
    /// Step-0 output stays bit-exact `0.000e+00` vs `KRBOT1` (since `0.0 * embed == 0.0`), and
    /// step-0 gradient wrt `fc1[:, 64..72]` is non-zero and distinct per mode (no symmetry deadlock).
    pub fn warm_start_from_krbot1(v1: &PolicyNet) -> Result<Self, String> {
        if v1.layers.len() != 3
            || (v1.layers[0].in_dim, v1.layers[0].out_dim, v1.layers[0].activation)
                != (OBS_DIM, KRBOT_HIDDEN1, Activation::Relu)
            || (v1.layers[1].in_dim, v1.layers[1].out_dim, v1.layers[1].activation)
                != (KRBOT_HIDDEN1, KRBOT_HIDDEN2, Activation::Relu)
            || (v1.layers[2].in_dim, v1.layers[2].out_dim, v1.layers[2].activation)
                != (KRBOT_HIDDEN2, ACT_DIM, Activation::Identity)
        {
            return Err("warm_start_from_krbot1 requires canonical 48->128->64->14 KRBOT1".to_string());
        }
        let mut w1 = vec![0.0f32; KRBOT_HIDDEN1 * KRBOT2_INPUT_DIM];
        for o in 0..KRBOT_HIDDEN1 {
            let src = &v1.layers[0].weight[o * OBS_DIM..(o + 1) * OBS_DIM];
            let dst = &mut w1[o * KRBOT2_INPUT_DIM..o * KRBOT2_INPUT_DIM + OBS_DIM];
            dst.copy_from_slice(src);
        }
        let fc1 = DenseLayer::new(
            KRBOT2_INPUT_DIM,
            KRBOT_HIDDEN1,
            w1,
            v1.layers[0].bias.clone(),
            Activation::Relu,
        )?;
        let mut mode_embed = vec![0.0f32; KRBOT2_EMBED_PARAMS];
        for m in 0..KRBOT2_NUM_MODES {
            for d in 0..KRBOT2_MODE_EMBED_DIM {
                let angle = ((m * KRBOT2_MODE_EMBED_DIM + d + 1) as f32) * 0.713_19_f32
                    + (m as f32) * 1.137_f32;
                let v = angle.sin() * 0.1;
                // Avoid exact zeros so every mode/dim receives gradient at step 0.
                mode_embed[m * KRBOT2_MODE_EMBED_DIM + d] = if v.abs() < 1e-3 {
                    if (m + d) % 2 == 0 { 0.01 } else { -0.01 }
                } else {
                    v
                };
            }
        }
        Self::new(
            mode_embed,
            fc1,
            v1.layers[1].clone(),
            v1.layers[2].clone(),
            v1.is_fixture,
        )
    }

    #[inline]
    fn build_input(
        &self,
        core: &[f32; OBS_DIM],
        mode_ctx: &[f32; KRBOT2_MODE_OBS_DIM],
        mode_id: u32,
    ) -> [f32; KRBOT2_INPUT_DIM] {
        let mut input = [0.0f32; KRBOT2_INPUT_DIM];
        for i in 0..OBS_DIM {
            input[i] = clamp_finite(core[i], -10.0, 10.0);
        }
        for i in 0..KRBOT2_MODE_OBS_DIM {
            input[OBS_DIM + i] = clamp_finite(mode_ctx[i], -10.0, 10.0);
        }
        let mid = if (mode_id as usize) < KRBOT2_NUM_MODES {
            mode_id as usize
        } else {
            UNKNOWN_MODE_ID_FALLBACKS.fetch_add(1, Ordering::Relaxed);
            if !WARNED_UNKNOWN_MODE.swap(true, Ordering::Relaxed) {
                eprintln!(
                    "kr-bots KRBOT2 warning: out-of-range mode_id={mode_id} (expected 0..{KRBOT2_NUM_MODES}); falling back to row 0"
                );
            }
            0
        };
        let emb_off = mid * KRBOT2_MODE_EMBED_DIM;
        input[OBS_DIM + KRBOT2_MODE_OBS_DIM..].copy_from_slice(
            &self.mode_embed[emb_off..emb_off + KRBOT2_MODE_EMBED_DIM],
        );
        input
    }

    /// Checked forward pass that returns `Err` for out-of-range `mode_id >= 38`
    /// instead of falling back to row `0`.
    pub fn checked_forward(
        &self,
        core: &[f32; OBS_DIM],
        mode_ctx: &[f32; KRBOT2_MODE_OBS_DIM],
        mode_id: u32,
    ) -> Result<[f32; ACT_DIM], String> {
        if (mode_id as usize) >= KRBOT2_NUM_MODES {
            return Err(format!(
                "KRBOT2 mode_id out of range: got {mode_id}, expected 0..{}",
                KRBOT2_NUM_MODES
            ));
        }
        Ok(self.forward(core, mode_ctx, mode_id))
    }

    /// Reference unrolled-free scalar forward pass (`0.000e+00` baseline).
    pub fn forward_scalar(
        &self,
        core: &[f32; OBS_DIM],
        mode_ctx: &[f32; KRBOT2_MODE_OBS_DIM],
        mode_id: u32,
    ) -> [f32; ACT_DIM] {
        let input = self.build_input(core, mode_ctx, mode_id);
        let mut h1 = [0.0f32; KRBOT_HIDDEN1];
        let mut h2 = [0.0f32; KRBOT_HIDDEN2];
        let mut out = [0.0f32; ACT_DIM];
        self.fc1.forward_into_scalar(&input, &mut h1);
        self.fc2.forward_into_scalar(&h1, &mut h2);
        self.fc3.forward_into_scalar(&h2, &mut out);
        out
    }

    /// Zero-allocation 4x-unrolled forward pass preserving exact `0.000e+00` parity vs scalar.
    pub fn forward(
        &self,
        core: &[f32; OBS_DIM],
        mode_ctx: &[f32; KRBOT2_MODE_OBS_DIM],
        mode_id: u32,
    ) -> [f32; ACT_DIM] {
        let input = self.build_input(core, mode_ctx, mode_id);
        let mut h1 = [0.0f32; KRBOT_HIDDEN1];
        let mut h2 = [0.0f32; KRBOT_HIDDEN2];
        let mut out = [0.0f32; ACT_DIM];
        self.fc1.forward_into(&input, &mut h1);
        self.fc2.forward_into(&h1, &mut h2);
        self.fc3.forward_into(&h2, &mut out);
        out
    }

    /// Checked 8-wide vertical batched forward pass returning `Err` on slice length mismatch.
    pub fn try_forward_batch(
        &self,
        cores: &[[f32; OBS_DIM]],
        mode_ctxs: &[[f32; KRBOT2_MODE_OBS_DIM]],
        mode_ids: &[u32],
        out: &mut [[f32; ACT_DIM]],
    ) -> Result<(), String> {
        let n = cores.len();
        if mode_ctxs.len() != n || mode_ids.len() != n || out.len() != n {
            return Err(format!(
                "KRBOT2 batch length mismatch: cores={n}, mode_ctxs={}, mode_ids={}, out={}",
                mode_ctxs.len(),
                mode_ids.len(),
                out.len()
            ));
        }
        self.forward_batch_inner(cores, mode_ctxs, mode_ids, out);
        Ok(())
    }

    /// Exact-parity 8-wide vertical batched forward pass (AVX2 non-FMA when available).
    /// Evaluates `min` of all slice lengths without panicking on mismatch.
    pub fn forward_batch(
        &self,
        cores: &[[f32; OBS_DIM]],
        mode_ctxs: &[[f32; KRBOT2_MODE_OBS_DIM]],
        mode_ids: &[u32],
        out: &mut [[f32; ACT_DIM]],
    ) {
        let n = cores.len().min(mode_ctxs.len()).min(mode_ids.len()).min(out.len());
        self.forward_batch_inner(&cores[..n], &mode_ctxs[..n], &mode_ids[..n], &mut out[..n]);
    }

    fn forward_batch_inner(
        &self,
        cores: &[[f32; OBS_DIM]],
        mode_ctxs: &[[f32; KRBOT2_MODE_OBS_DIM]],
        mode_ids: &[u32],
        out: &mut [[f32; ACT_DIM]],
    ) {
        let n = cores.len();

        let mut soa_in = [0.0f32; KRBOT2_INPUT_DIM * 8];
        let mut soa_h1 = [0.0f32; KRBOT_HIDDEN1 * 8];
        let mut soa_h2 = [0.0f32; KRBOT_HIDDEN2 * 8];
        let mut soa_out = [0.0f32; ACT_DIM * 8];

        let mut idx = 0usize;
        while idx + 8 <= n {
            // Transpose 8 concatenated inputs into 72x8 SoA layout.
            for lane in 0..8 {
                let x = self.build_input(&cores[idx + lane], &mode_ctxs[idx + lane], mode_ids[idx + lane]);
                for f in 0..KRBOT2_INPUT_DIM {
                    soa_in[f * 8 + lane] = x[f];
                }
            }
            self.fc1.forward_batch8_into(&soa_in, &mut soa_h1);
            self.fc2.forward_batch8_into(&soa_h1, &mut soa_h2);
            self.fc3.forward_batch8_into(&soa_h2, &mut soa_out);
            for a in 0..ACT_DIM {
                let base = a * 8;
                for lane in 0..8 {
                    out[idx + lane][a] = soa_out[base + lane];
                }
            }
            idx += 8;
        }
        while idx < n {
            out[idx] = self.forward(&cores[idx], &mode_ctxs[idx], mode_ids[idx]);
            idx += 1;
        }
    }

    /// Serialize to canonical `KRBOT2` binary format (75,292 bytes).
    pub fn to_krbot_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(KRBOT2_FILE_BYTES);
        buf.extend_from_slice(&KRBOT2_MAGIC);
        for dim in [
            OBS_DIM as u32,
            KRBOT2_MODE_OBS_DIM as u32,
            KRBOT2_NUM_MODES as u32,
            KRBOT2_MODE_EMBED_DIM as u32,
            KRBOT_HIDDEN1 as u32,
            KRBOT_HIDDEN2 as u32,
            ACT_DIM as u32,
        ] {
            buf.extend_from_slice(&dim.to_le_bytes());
        }
        for &v in &self.mode_embed {
            buf.extend_from_slice(&v.to_le_bytes());
        }
        for layer in [&self.fc1, &self.fc2, &self.fc3] {
            for &v in &layer.weight {
                buf.extend_from_slice(&v.to_le_bytes());
            }
            for &v in &layer.bias {
                buf.extend_from_slice(&v.to_le_bytes());
            }
        }
        debug_assert_eq!(buf.len(), KRBOT2_FILE_BYTES);
        buf
    }

    /// Deserialize from canonical `KRBOT2` binary format (75,292 bytes).
    pub fn from_krbot_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < KRBOT2_HEADER_BYTES {
            return Err(format!(
                "KRBOT2 buffer too short: {} < {KRBOT2_HEADER_BYTES}",
                bytes.len()
            ));
        }
        if bytes[..8] != KRBOT2_MAGIC {
            return Err("invalid KRBOT2 magic header".to_string());
        }
        let read_u32 = |off: usize| -> u32 {
            u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
        };
        let dims = (
            read_u32(8) as usize,
            read_u32(12) as usize,
            read_u32(16) as usize,
            read_u32(20) as usize,
            read_u32(24) as usize,
            read_u32(28) as usize,
            read_u32(32) as usize,
        );
        let expected_dims = (
            OBS_DIM,
            KRBOT2_MODE_OBS_DIM,
            KRBOT2_NUM_MODES,
            KRBOT2_MODE_EMBED_DIM,
            KRBOT_HIDDEN1,
            KRBOT_HIDDEN2,
            ACT_DIM,
        );
        if dims != expected_dims {
            return Err(format!(
                "KRBOT2 architecture mismatch: got {dims:?}, expected {expected_dims:?}"
            ));
        }
        if bytes.len() != KRBOT2_FILE_BYTES {
            return Err(format!(
                "KRBOT2 payload size mismatch: got {}, expected {KRBOT2_FILE_BYTES}",
                bytes.len()
            ));
        }
        let mut cur = KRBOT2_HEADER_BYTES;
        let read_vec = |len: usize, cursor: &mut usize| -> Result<Vec<f32>, String> {
            let mut v = Vec::with_capacity(len);
            for i in 0..len {
                let raw = [
                    bytes[*cursor],
                    bytes[*cursor + 1],
                    bytes[*cursor + 2],
                    bytes[*cursor + 3],
                ];
                let val = f32::from_le_bytes(raw);
                if !val.is_finite() || val.abs() > MAX_ABS_WEIGHT {
                    return Err(format!(
                        "invalid KRBOT2 float at element {i}, offset {}: {val} (must be finite and |w| <= {MAX_ABS_WEIGHT})",
                        *cursor
                    ));
                }
                v.push(val);
                *cursor += 4;
            }
            Ok(v)
        };
        let mode_embed = read_vec(KRBOT2_EMBED_PARAMS, &mut cur)?;
        let w1 = read_vec(KRBOT2_INPUT_DIM * KRBOT_HIDDEN1, &mut cur)?;
        let b1 = read_vec(KRBOT_HIDDEN1, &mut cur)?;
        let w2 = read_vec(KRBOT_HIDDEN1 * KRBOT_HIDDEN2, &mut cur)?;
        let b2 = read_vec(KRBOT_HIDDEN2, &mut cur)?;
        let w3 = read_vec(KRBOT_HIDDEN2 * ACT_DIM, &mut cur)?;
        let b3 = read_vec(ACT_DIM, &mut cur)?;
        Self::new(
            mode_embed,
            DenseLayer::new(KRBOT2_INPUT_DIM, KRBOT_HIDDEN1, w1, b1, Activation::Relu)?,
            DenseLayer::new(KRBOT_HIDDEN1, KRBOT_HIDDEN2, w2, b2, Activation::Relu)?,
            DenseLayer::new(KRBOT_HIDDEN2, ACT_DIM, w3, b3, Activation::Identity)?,
            false,
        )
    }

    pub fn load_krbot_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path_ref = path.as_ref();
        let bytes = read_file_bounded(path_ref, KRBOT2_FILE_BYTES)?;
        Self::from_krbot_bytes(&bytes)
    }

    /// Serialize to canonical `krunkbots-mlp-v2` JSON.
    pub fn to_json_string(&self) -> String {
        let mut s = String::new();
        s.push('{');
        s.push_str(&format!("\"schema\":{},", escape_json_string(&self.schema)));
        s.push_str(&format!("\"fixture_only_not_trained\":{},", self.is_fixture));
        s.push_str(&format!("\"core_obs_dim\":{OBS_DIM},"));
        s.push_str(&format!("\"mode_obs_dim\":{KRBOT2_MODE_OBS_DIM},"));
        s.push_str(&format!("\"num_modes\":{KRBOT2_NUM_MODES},"));
        s.push_str(&format!("\"mode_embed_dim\":{KRBOT2_MODE_EMBED_DIM},"));
        s.push_str(&format!("\"obs_dim\":{KRBOT2_INPUT_DIM},"));
        s.push_str(&format!("\"act_dim\":{ACT_DIM},"));
        s.push_str("\"features\":[");
        for (i, &name) in FEATURE_NAMES.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&escape_json_string(name));
        }
        s.push_str("],\"mode_features\":[");
        for (i, &name) in MODE_FEATURE_NAMES.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&escape_json_string(name));
        }
        s.push_str("],\"mode_embed\":[");
        for m in 0..KRBOT2_NUM_MODES {
            if m > 0 {
                s.push(',');
            }
            s.push('[');
            let row = &self.mode_embed[m * KRBOT2_MODE_EMBED_DIM..(m + 1) * KRBOT2_MODE_EMBED_DIM];
            for (i, &v) in row.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&format!("{v}"));
            }
            s.push(']');
        }
        s.push_str("],\"layers\":[");
        for (li, layer) in [&self.fc1, &self.fc2, &self.fc3].into_iter().enumerate() {
            if li > 0 {
                s.push(',');
            }
            let act_str = match layer.activation {
                Activation::Relu => "relu",
                Activation::Tanh => "tanh",
                Activation::Identity => "identity",
            };
            s.push_str(&format!(
                "{{\"in_dim\":{},\"out_dim\":{},\"activation\":{},\"weight\":[",
                layer.in_dim,
                layer.out_dim,
                escape_json_string(act_str)
            ));
            for o in 0..layer.out_dim {
                if o > 0 {
                    s.push(',');
                }
                s.push('[');
                let row = &layer.weight[o * layer.in_dim..(o + 1) * layer.in_dim];
                for (i, &v) in row.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    s.push_str(&format!("{v}"));
                }
                s.push(']');
            }
            s.push_str("],\"bias\":[");
            for (i, &v) in layer.bias.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(&format!("{v}"));
            }
            s.push_str("]}");
        }
        s.push_str("]}");
        s
    }

    /// Parse canonical `krunkbots-mlp-v2` JSON.
    pub fn from_json_str(json_text: &str) -> Result<Self, String> {
        let root = parse_json(json_text)?;
        let obj = root
            .as_object()
            .ok_or_else(|| "KRBOT2 JSON root must be an object".to_string())?;
        let schema = obj
            .get("schema")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| "KRBOT2 JSON missing 'schema'".to_string())?;
        if schema != WEIGHTS_SCHEMA_V2 {
            return Err(format!(
                "KRBOT2 schema mismatch: got '{schema}', expected '{WEIGHTS_SCHEMA_V2}'"
            ));
        }
        let is_fixture = obj
            .get("fixture_only_not_trained")
            .and_then(JsonValue::as_bool)
            .unwrap_or(false);

        let check_dim = |key: &str, expected: usize| -> Result<(), String> {
            if let Some(val) = obj.get(key) {
                let got = val
                    .as_usize()
                    .ok_or_else(|| format!("KRBOT2 '{key}' must be a non-negative integer"))?;
                if got != expected {
                    return Err(format!("KRBOT2 '{key}' mismatch: got {got}, expected {expected}"));
                }
            }
            Ok(())
        };
        check_dim("core_obs_dim", OBS_DIM)?;
        check_dim("mode_obs_dim", KRBOT2_MODE_OBS_DIM)?;
        check_dim("num_modes", KRBOT2_NUM_MODES)?;
        check_dim("mode_embed_dim", KRBOT2_MODE_EMBED_DIM)?;
        check_dim("obs_dim", KRBOT2_INPUT_DIM)?;
        check_dim("act_dim", ACT_DIM)?;

        if let Some(mf) = obj.get("mode_features") {
            let arr = mf
                .as_array()
                .ok_or_else(|| "'mode_features' must be an array".to_string())?;
            if arr.len() != KRBOT2_MODE_OBS_DIM {
                return Err(format!(
                    "mode_features count mismatch: got {}, expected {KRBOT2_MODE_OBS_DIM}",
                    arr.len()
                ));
            }
            for (i, (got, &expected)) in arr.iter().zip(MODE_FEATURE_NAMES.iter()).enumerate() {
                let name = got
                    .as_str()
                    .ok_or_else(|| format!("mode_features[{i}] is not a string"))?;
                if name != expected {
                    return Err(format!(
                        "mode_features[{i}] mismatch: got '{name}', expected '{expected}'"
                    ));
                }
            }
        }

        let emb_arr = obj
            .get("mode_embed")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| "KRBOT2 JSON missing 'mode_embed'".to_string())?;
        if emb_arr.len() != KRBOT2_NUM_MODES {
            return Err(format!(
                "mode_embed rows mismatch: got {}, expected {KRBOT2_NUM_MODES}",
                emb_arr.len()
            ));
        }
        let mut mode_embed = Vec::with_capacity(KRBOT2_EMBED_PARAMS);
        for (m, row_v) in emb_arr.iter().enumerate() {
            let row = row_v
                .as_array()
                .ok_or_else(|| format!("mode_embed[{m}] must be an array"))?;
            if row.len() != KRBOT2_MODE_EMBED_DIM {
                return Err(format!(
                    "mode_embed[{m}] cols mismatch: got {}, expected {KRBOT2_MODE_EMBED_DIM}",
                    row.len()
                ));
            }
            for v in row {
                let f = v
                    .as_f64()
                    .ok_or_else(|| format!("non-numeric entry in mode_embed[{m}]"))?
                    as f32;
                if !f.is_finite() {
                    return Err(format!("non-finite entry in mode_embed[{m}]"));
                }
                mode_embed.push(f);
            }
        }

        let layers_arr = obj
            .get("layers")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| "KRBOT2 JSON missing 'layers'".to_string())?;
        if layers_arr.len() != 3 {
            return Err(format!("KRBOT2 expects 3 layers, got {}", layers_arr.len()));
        }
        let parse_layer = |idx: usize, in_d: usize, out_d: usize, act: Activation| -> Result<DenseLayer, String> {
            let lo = layers_arr[idx]
                .as_object()
                .ok_or_else(|| format!("KRBOT2 layer {idx} must be an object"))?;
            let w_rows = lo
                .get("weight")
                .and_then(JsonValue::as_array)
                .ok_or_else(|| format!("KRBOT2 layer {idx} missing 'weight'"))?;
            if w_rows.len() != out_d {
                return Err(format!("KRBOT2 layer {idx} weight rows mismatch"));
            }
            let mut w = Vec::with_capacity(out_d * in_d);
            for (r, rv) in w_rows.iter().enumerate() {
                let row = rv
                    .as_array()
                    .ok_or_else(|| format!("KRBOT2 layer {idx} weight row {r} must be an array"))?;
                if row.len() != in_d {
                    return Err(format!("KRBOT2 layer {idx} weight row {r} col mismatch"));
                }
                for item in row {
                    let f = item
                        .as_f64()
                        .ok_or_else(|| format!("KRBOT2 layer {idx} non-numeric weight"))?
                        as f32;
                    if !f.is_finite() {
                        return Err(format!("KRBOT2 layer {idx} non-finite weight"));
                    }
                    w.push(f);
                }
            }
            let b_arr = lo
                .get("bias")
                .and_then(JsonValue::as_array)
                .ok_or_else(|| format!("KRBOT2 layer {idx} missing 'bias'"))?;
            if b_arr.len() != out_d {
                return Err(format!("KRBOT2 layer {idx} bias length mismatch"));
            }
            let mut b = Vec::with_capacity(out_d);
            for item in b_arr {
                let f = item
                    .as_f64()
                    .ok_or_else(|| format!("KRBOT2 layer {idx} non-numeric bias"))?
                    as f32;
                if !f.is_finite() {
                    return Err(format!("KRBOT2 layer {idx} non-finite bias"));
                }
                b.push(f);
            }
            DenseLayer::new(in_d, out_d, w, b, act)
        };

        let fc1 = parse_layer(0, KRBOT2_INPUT_DIM, KRBOT_HIDDEN1, Activation::Relu)?;
        let fc2 = parse_layer(1, KRBOT_HIDDEN1, KRBOT_HIDDEN2, Activation::Relu)?;
        let fc3 = parse_layer(2, KRBOT_HIDDEN2, ACT_DIM, Activation::Identity)?;
        Self::new(mode_embed, fc1, fc2, fc3, is_fixture)
    }

    pub fn load_json_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path_ref = path.as_ref();
        let bytes = read_file_bounded(path_ref, MAX_JSON_BYTES)?;
        let text = String::from_utf8(bytes)
            .map_err(|e| format!("invalid UTF-8 in {}: {e}", path_ref.display()))?;
        Self::from_json_str(&text)
    }
}
