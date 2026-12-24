//! Zero-dependency dense MLP policy, JSON weight loader, and action decoder.
//!
//! No trained weights are bundled in this crate. At runtime [`global_policy`] returns
//! `None` unless `KR_BOT_POLICY_JSON` points to a valid JSON weights file on disk.

use crate::features::{ACT_DIM, FEATURE_NAMES, OBS_DIM};
use crate::json::{escape_json_string, parse_json, JsonValue, MAX_JSON_BYTES};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

/// Read at most `max_bytes` from `path`, failing cleanly instead of OOMing on oversized files.
pub(crate) fn read_file_bounded(path: &Path, max_bytes: usize) -> Result<Vec<u8>, String> {
    let file = File::open(path)
        .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    let mut buf = Vec::new();
    let limit = (max_bytes as u64).saturating_add(1);
    file.take(limit)
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    if buf.len() > max_bytes {
        return Err(format!(
            "file {} exceeds size limit of {max_bytes} bytes",
            path.display()
        ));
    }
    Ok(buf)
}

/// Default JSON schema tag written and expected by the loader.
pub const WEIGHTS_SCHEMA_V1: &str = "krunkbots-mlp-v1";

/// Environment variable pointing to a trained policy JSON weights file.
pub const POLICY_JSON_ENV: &str = "KR_BOT_POLICY_JSON";

/// Environment variable pointing to a trained policy `.krbot` (`KRBOT1` or `KRBOT2`) binary weights file.
pub const POLICY_BIN_ENV: &str = "KR_BOT_POLICY_BIN";

/// Legacy environment variable retained for backward compatibility with `kr-server::bot_nn`.
pub const POLICY_LEGACY_ENV: &str = "KR_BOT_WEIGHTS";

/// `KRBOT1` binary magic header (8 bytes), matching `engine/kr-server/src/bot_nn.rs`.
pub const KRBOT_MAGIC: [u8; 8] = *b"KRBOT1\0\0";
/// `KRBOT1` header size: 8-byte magic + 4 little-endian `u32` dims `[48, 128, 64, 14]`.
pub const KRBOT_HEADER_BYTES: usize = 8 + 16;
/// Canonical `KRBOT1` hidden widths and exact total file size (61,776 bytes).
pub const KRBOT_HIDDEN1: usize = 128;
pub const KRBOT_HIDDEN2: usize = 64;
/// Maximum allowed absolute weight, bias, or embedding magnitude at load time.
/// Prevents finite extreme floats (for example `1e20`) from overflowing f32 matmuls to Inf/NaN.
pub const MAX_ABS_WEIGHT: f32 = 100.0;
pub const KRBOT_TOTAL_PARAMS: usize = OBS_DIM * KRBOT_HIDDEN1
    + KRBOT_HIDDEN1
    + KRBOT_HIDDEN1 * KRBOT_HIDDEN2
    + KRBOT_HIDDEN2
    + KRBOT_HIDDEN2 * ACT_DIM
    + ACT_DIM;
pub const KRBOT_FILE_BYTES: usize = KRBOT_HEADER_BYTES + KRBOT_TOTAL_PARAMS * 4;

/// Hidden-layer activation function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    Relu,
    Tanh,
    Identity,
}

impl Activation {
    fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "relu" => Ok(Self::Relu),
            "tanh" => Ok(Self::Tanh),
            "identity" | "linear" | "none" => Ok(Self::Identity),
            other => Err(format!("unsupported activation '{other}'")),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Relu => "relu",
            Self::Tanh => "tanh",
            Self::Identity => "identity",
        }
    }

    #[inline(always)]
    fn apply(self, x: f32) -> f32 {
        match self {
            Self::Relu => {
                if x > 0.0 {
                    x
                } else {
                    0.0
                }
            }
            Self::Tanh => x.tanh(),
            Self::Identity => x,
        }
    }
}

/// One row-major dense layer: `y[o] = act(bias[o] + sum_i weight[o * in_dim + i] * x[i])`.
#[derive(Debug, Clone, PartialEq)]
pub struct DenseLayer {
    pub in_dim: usize,
    pub out_dim: usize,
    /// Row-major weights of length `out_dim * in_dim`.
    pub weight: Vec<f32>,
    /// Bias vector of length `out_dim`.
    pub bias: Vec<f32>,
    pub activation: Activation,
}

impl DenseLayer {
    pub fn new(
        in_dim: usize,
        out_dim: usize,
        weight: Vec<f32>,
        bias: Vec<f32>,
        activation: Activation,
    ) -> Result<Self, String> {
        if in_dim == 0 || out_dim == 0 {
            return Err("dense layer dimensions must be non-zero".to_string());
        }
        let expected_w = in_dim
            .checked_mul(out_dim)
            .ok_or_else(|| "dense layer size overflow".to_string())?;
        if weight.len() != expected_w {
            return Err(format!(
                "weight length mismatch: got {}, expected {expected_w} ({out_dim}x{in_dim})",
                weight.len()
            ));
        }
        if bias.len() != out_dim {
            return Err(format!(
                "bias length mismatch: got {}, expected {out_dim}",
                bias.len()
            ));
        }
        if let Some(idx) = weight
            .iter()
            .position(|v| !v.is_finite() || v.abs() > MAX_ABS_WEIGHT)
        {
            return Err(format!(
                "invalid weight at index {idx}: {} (must be finite and |w| <= {MAX_ABS_WEIGHT})",
                weight[idx]
            ));
        }
        if let Some(idx) = bias
            .iter()
            .position(|v| !v.is_finite() || v.abs() > MAX_ABS_WEIGHT)
        {
            return Err(format!(
                "invalid bias at index {idx}: {} (must be finite and |b| <= {MAX_ABS_WEIGHT})",
                bias[idx]
            ));
        }
        Ok(Self {
            in_dim,
            out_dim,
            weight,
            bias,
            activation,
        })
    }

    pub fn param_count(&self) -> usize {
        self.weight.len() + self.bias.len()
    }

    #[inline]
    pub(crate) fn forward_into_scalar(&self, input: &[f32], output: &mut [f32]) {
        debug_assert_eq!(input.len(), self.in_dim);
        debug_assert_eq!(output.len(), self.out_dim);
        for o in 0..self.out_dim {
            let row = &self.weight[o * self.in_dim..(o + 1) * self.in_dim];
            let mut acc = self.bias[o];
            for (&w, &x) in row.iter().zip(input.iter()) {
                acc += w * x;
            }
            output[o] = self.activation.apply(acc);
        }
    }

    /// 4-output-neuron unrolled dense forward pass preserving exact left-to-right IEEE-754
    /// `acc = acc + w * x` summation order per neuron (`0.000e+00` error vs scalar).
    #[inline]
    pub(crate) fn forward_into(&self, input: &[f32], output: &mut [f32]) {
        let in_dim = self.in_dim;
        let out_dim = self.out_dim;
        debug_assert_eq!(input.len(), in_dim);
        debug_assert_eq!(output.len(), out_dim);

        let w = &self.weight;
        let b = &self.bias;
        let mut o = 0usize;
        while o + 4 <= out_dim {
            let r0 = &w[o * in_dim..(o + 1) * in_dim];
            let r1 = &w[(o + 1) * in_dim..(o + 2) * in_dim];
            let r2 = &w[(o + 2) * in_dim..(o + 3) * in_dim];
            let r3 = &w[(o + 3) * in_dim..(o + 4) * in_dim];
            let mut a0 = b[o];
            let mut a1 = b[o + 1];
            let mut a2 = b[o + 2];
            let mut a3 = b[o + 3];
            for i in 0..in_dim {
                let x = input[i];
                a0 += r0[i] * x;
                a1 += r1[i] * x;
                a2 += r2[i] * x;
                a3 += r3[i] * x;
            }
            output[o] = self.activation.apply(a0);
            output[o + 1] = self.activation.apply(a1);
            output[o + 2] = self.activation.apply(a2);
            output[o + 3] = self.activation.apply(a3);
            o += 4;
        }
        while o < out_dim {
            let row = &w[o * in_dim..(o + 1) * in_dim];
            let mut acc = b[o];
            for i in 0..in_dim {
                acc += row[i] * input[i];
            }
            output[o] = self.activation.apply(acc);
            o += 1;
        }
    }

    /// Vertical 8-bot batched dense pass using exact per-lane left-to-right `acc = acc + w * x`.
    /// On x86_64 with AVX2, uses `_mm256_add_ps`/`_mm256_mul_ps` (non-FMA for bit-exact parity).
    #[inline]
    pub(crate) fn forward_batch8_into(&self, input_soa: &[f32], output_soa: &mut [f32]) {
        let Some(min_in) = self.in_dim.checked_mul(8) else {
            return;
        };
        let Some(min_out) = self.out_dim.checked_mul(8) else {
            return;
        };
        let Some(min_w) = self.in_dim.checked_mul(self.out_dim) else {
            return;
        };
        if input_soa.len() < min_in
            || output_soa.len() < min_out
            || self.weight.len() < min_w
            || self.bias.len() < self.out_dim
        {
            return;
        }
        #[cfg(target_arch = "x86_64")]
        {
            if is_x86_feature_detected!("avx2") {
                // SAFETY: runtime check confirms AVX2 support and bounds checks above guarantee
                // input_soa >= in_dim*8, output_soa >= out_dim*8, weight >= in_dim*out_dim, bias >= out_dim.
                unsafe {
                    self.forward_batch8_avx2(input_soa, output_soa);
                }
                return;
            }
        }
        self.forward_batch8_portable(input_soa, output_soa);
    }

    #[inline]
    fn forward_batch8_portable(&self, input_soa: &[f32], output_soa: &mut [f32]) {
        let in_dim = self.in_dim;
        let out_dim = self.out_dim;
        for o in 0..out_dim {
            let row = &self.weight[o * in_dim..(o + 1) * in_dim];
            let mut acc = [self.bias[o]; 8];
            for i in 0..in_dim {
                let w = row[i];
                let xi = &input_soa[i * 8..(i + 1) * 8];
                for lane in 0..8 {
                    acc[lane] += w * xi[lane];
                }
            }
            let dst = &mut output_soa[o * 8..(o + 1) * 8];
            for lane in 0..8 {
                dst[lane] = self.activation.apply(acc[lane]);
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn forward_batch8_avx2(&self, input_soa: &[f32], output_soa: &mut [f32]) {
        use std::arch::x86_64::{
            _mm256_add_ps, _mm256_loadu_ps, _mm256_max_ps, _mm256_mul_ps, _mm256_set1_ps,
            _mm256_setzero_ps, _mm256_storeu_ps,
        };
        let in_dim = self.in_dim;
        let out_dim = self.out_dim;
        let zero = _mm256_setzero_ps();
        let in_ptr = input_soa.as_ptr();
        let out_ptr = output_soa.as_mut_ptr();
        let w_ptr = self.weight.as_ptr();

        let mut o = 0usize;
        while o + 4 <= out_dim {
            let mut a0 = _mm256_set1_ps(self.bias[o]);
            let mut a1 = _mm256_set1_ps(self.bias[o + 1]);
            let mut a2 = _mm256_set1_ps(self.bias[o + 2]);
            let mut a3 = _mm256_set1_ps(self.bias[o + 3]);
            let r0 = w_ptr.add(o * in_dim);
            let r1 = w_ptr.add((o + 1) * in_dim);
            let r2 = w_ptr.add((o + 2) * in_dim);
            let r3 = w_ptr.add((o + 3) * in_dim);
            for i in 0..in_dim {
                let x = _mm256_loadu_ps(in_ptr.add(i * 8));
                a0 = _mm256_add_ps(a0, _mm256_mul_ps(_mm256_set1_ps(*r0.add(i)), x));
                a1 = _mm256_add_ps(a1, _mm256_mul_ps(_mm256_set1_ps(*r1.add(i)), x));
                a2 = _mm256_add_ps(a2, _mm256_mul_ps(_mm256_set1_ps(*r2.add(i)), x));
                a3 = _mm256_add_ps(a3, _mm256_mul_ps(_mm256_set1_ps(*r3.add(i)), x));
            }
            match self.activation {
                Activation::Relu => {
                    a0 = _mm256_max_ps(a0, zero);
                    a1 = _mm256_max_ps(a1, zero);
                    a2 = _mm256_max_ps(a2, zero);
                    a3 = _mm256_max_ps(a3, zero);
                    _mm256_storeu_ps(out_ptr.add(o * 8), a0);
                    _mm256_storeu_ps(out_ptr.add((o + 1) * 8), a1);
                    _mm256_storeu_ps(out_ptr.add((o + 2) * 8), a2);
                    _mm256_storeu_ps(out_ptr.add((o + 3) * 8), a3);
                }
                Activation::Identity => {
                    _mm256_storeu_ps(out_ptr.add(o * 8), a0);
                    _mm256_storeu_ps(out_ptr.add((o + 1) * 8), a1);
                    _mm256_storeu_ps(out_ptr.add((o + 2) * 8), a2);
                    _mm256_storeu_ps(out_ptr.add((o + 3) * 8), a3);
                }
                Activation::Tanh => {
                    let mut t = [0.0f32; 8];
                    for (k, acc) in [a0, a1, a2, a3].into_iter().enumerate() {
                        _mm256_storeu_ps(t.as_mut_ptr(), acc);
                        for v in &mut t {
                            *v = v.tanh();
                        }
                        _mm256_storeu_ps(out_ptr.add((o + k) * 8), _mm256_loadu_ps(t.as_ptr()));
                    }
                }
            }
            o += 4;
        }
        while o < out_dim {
            let mut a = _mm256_set1_ps(self.bias[o]);
            let r = w_ptr.add(o * in_dim);
            for i in 0..in_dim {
                let x = _mm256_loadu_ps(in_ptr.add(i * 8));
                a = _mm256_add_ps(a, _mm256_mul_ps(_mm256_set1_ps(*r.add(i)), x));
            }
            match self.activation {
                Activation::Relu => _mm256_storeu_ps(out_ptr.add(o * 8), _mm256_max_ps(a, zero)),
                Activation::Identity => _mm256_storeu_ps(out_ptr.add(o * 8), a),
                Activation::Tanh => {
                    let mut t = [0.0f32; 8];
                    _mm256_storeu_ps(t.as_mut_ptr(), a);
                    for v in &mut t {
                        *v = v.tanh();
                    }
                    _mm256_storeu_ps(out_ptr.add(o * 8), _mm256_loadu_ps(t.as_ptr()));
                }
            }
            o += 1;
        }
    }
}

/// Multi-layer perceptron policy loaded from JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct PolicyNet {
    pub schema: String,
    pub obs_dim: usize,
    pub act_dim: usize,
    pub layers: Vec<DenseLayer>,
    /// True when loaded from a fixture explicitly tagged as not trained.
    pub is_fixture: bool,
    max_hidden: usize,
}

impl PolicyNet {
    /// Construct a policy from validated layers.
    pub fn from_layers(
        schema: String,
        layers: Vec<DenseLayer>,
        is_fixture: bool,
    ) -> Result<Self, String> {
        if layers.is_empty() {
            return Err("policy must have at least one layer".to_string());
        }
        let obs_dim = layers[0].in_dim;
        let act_dim = layers.last().unwrap().out_dim;
        if obs_dim != OBS_DIM {
            return Err(format!(
                "policy obs_dim mismatch: got {obs_dim}, expected {OBS_DIM}"
            ));
        }
        if act_dim != ACT_DIM {
            return Err(format!(
                "policy act_dim mismatch: got {act_dim}, expected {ACT_DIM}"
            ));
        }
        let mut max_hidden = obs_dim.max(act_dim);
        for pair in layers.windows(2) {
            if pair[0].out_dim != pair[1].in_dim {
                return Err(format!(
                    "layer dimension mismatch: {} -> {}",
                    pair[0].out_dim, pair[1].in_dim
                ));
            }
            max_hidden = max_hidden.max(pair[0].out_dim);
        }
        Ok(Self {
            schema,
            obs_dim,
            act_dim,
            layers,
            is_fixture,
            max_hidden,
        })
    }

    /// Total number of trainable scalar parameters (`sum(w.len() + b.len())`).
    pub fn param_count(&self) -> usize {
        self.layers.iter().map(DenseLayer::param_count).sum()
    }

    /// Maximum buffer width required for intermediate activations.
    pub fn max_buffer_dim(&self) -> usize {
        self.max_hidden
    }

    /// Reference unrolled-free scalar forward pass (`0.000e+00` reference baseline).
    pub fn forward_scalar(&self, obs: &[f32; OBS_DIM]) -> [f32; ACT_DIM] {
        let mut out = [0.0f32; ACT_DIM];
        if self.max_hidden <= 256 {
            let mut buf_a = [0.0f32; 256];
            let mut buf_b = [0.0f32; 256];
            let last_idx = self.layers.len() - 1;
            let mut src_is_obs = true;
            let mut cur_len = OBS_DIM;
            for (li, layer) in self.layers.iter().enumerate() {
                if li == last_idx {
                    if src_is_obs {
                        layer.forward_into_scalar(&obs[..], &mut out[..]);
                    } else if li % 2 == 1 {
                        layer.forward_into_scalar(&buf_a[..cur_len], &mut out[..]);
                    } else {
                        layer.forward_into_scalar(&buf_b[..cur_len], &mut out[..]);
                    }
                } else if li == 0 {
                    layer.forward_into_scalar(&obs[..], &mut buf_a[..layer.out_dim]);
                    cur_len = layer.out_dim;
                    src_is_obs = false;
                } else if li % 2 == 1 {
                    layer.forward_into_scalar(&buf_a[..cur_len], &mut buf_b[..layer.out_dim]);
                    cur_len = layer.out_dim;
                } else {
                    layer.forward_into_scalar(&buf_b[..cur_len], &mut buf_a[..layer.out_dim]);
                    cur_len = layer.out_dim;
                }
            }
            return out;
        }
        let mut cur = obs.to_vec();
        let mut next = Vec::with_capacity(self.max_hidden);
        for layer in &self.layers {
            next.clear();
            next.resize(layer.out_dim, 0.0);
            layer.forward_into_scalar(&cur, &mut next);
            std::mem::swap(&mut cur, &mut next);
        }
        out.copy_from_slice(&cur[..ACT_DIM]);
        out
    }

    /// Checked exact-parity batched evaluation returning `Err` instead of panicking
    /// if `obs.len() != out.len()`.
    pub fn try_forward_batch(
        &self,
        obs: &[[f32; OBS_DIM]],
        out: &mut [[f32; ACT_DIM]],
    ) -> Result<(), String> {
        if obs.len() != out.len() {
            return Err(format!(
                "batch obs/out length mismatch: obs={}, out={}",
                obs.len(),
                out.len()
            ));
        }
        self.forward_batch_inner(obs, out);
        Ok(())
    }

    /// Exact-parity batched evaluation for `obs.len()` bots in one tick.
    /// Processes 8 bots at a time in vertical lane-per-bot SoA layout (AVX2 non-FMA when
    /// available, portable `[f32; 8]` fallback otherwise) with zero heap allocations for
    /// hidden widths `<= 256` and literal `0.000e+00` error vs [`Self::forward_scalar`].
    /// Evaluates `min(obs.len(), out.len())` items without panicking on mismatch.
    pub fn forward_batch(&self, obs: &[[f32; OBS_DIM]], out: &mut [[f32; ACT_DIM]]) {
        let n = obs.len().min(out.len());
        self.forward_batch_inner(&obs[..n], &mut out[..n]);
    }

    fn forward_batch_inner(&self, obs: &[[f32; OBS_DIM]], out: &mut [[f32; ACT_DIM]]) {
        if self.max_hidden > 256 {
            for (i, o) in obs.iter().zip(out.iter_mut()) {
                *o = self.forward(i);
            }
            return;
        }
        let mut buf_a = [0.0f32; 256 * 8];
        let mut buf_b = [0.0f32; 256 * 8];
        let mut idx = 0usize;
        let last_idx = self.layers.len() - 1;
        while idx + 8 <= obs.len() {
            // Transpose 8x48 AoS -> 48x8 SoA.
            for f in 0..OBS_DIM {
                let base = f * 8;
                buf_b[base] = obs[idx][f];
                buf_b[base + 1] = obs[idx + 1][f];
                buf_b[base + 2] = obs[idx + 2][f];
                buf_b[base + 3] = obs[idx + 3][f];
                buf_b[base + 4] = obs[idx + 4][f];
                buf_b[base + 5] = obs[idx + 5][f];
                buf_b[base + 6] = obs[idx + 6][f];
                buf_b[base + 7] = obs[idx + 7][f];
            }
            let mut cur_len = OBS_DIM;
            let mut src_is_b = true;
            for (li, layer) in self.layers.iter().enumerate() {
                if src_is_b {
                    layer.forward_batch8_into(
                        &buf_b[..cur_len * 8],
                        &mut buf_a[..layer.out_dim * 8],
                    );
                } else {
                    layer.forward_batch8_into(
                        &buf_a[..cur_len * 8],
                        &mut buf_b[..layer.out_dim * 8],
                    );
                }
                cur_len = layer.out_dim;
                src_is_b = !src_is_b;
                if li == last_idx {
                    let res = if src_is_b { &buf_b } else { &buf_a };
                    for a in 0..ACT_DIM {
                        let base = a * 8;
                        out[idx][a] = res[base];
                        out[idx + 1][a] = res[base + 1];
                        out[idx + 2][a] = res[base + 2];
                        out[idx + 3][a] = res[base + 3];
                        out[idx + 4][a] = res[base + 4];
                        out[idx + 5][a] = res[base + 5];
                        out[idx + 6][a] = res[base + 6];
                        out[idx + 7][a] = res[base + 7];
                    }
                }
            }
            idx += 8;
        }
        while idx < obs.len() {
            out[idx] = self.forward(&obs[idx]);
            idx += 1;
        }
    }

    /// Deserialize the canonical `KRBOT1` binary format (61,776 bytes: 48->128->64->14).
    pub fn from_krbot_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < KRBOT_HEADER_BYTES {
            return Err(format!(
                "KRBOT1 buffer too short: {} < {KRBOT_HEADER_BYTES}",
                bytes.len()
            ));
        }
        if bytes[..8] != KRBOT_MAGIC {
            return Err("invalid KRBOT1 magic header".to_string());
        }
        let read_u32 = |off: usize| -> u32 {
            u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
        };
        let obs = read_u32(8) as usize;
        let h1 = read_u32(12) as usize;
        let h2 = read_u32(16) as usize;
        let act = read_u32(20) as usize;
        if (obs, h1, h2, act) != (OBS_DIM, KRBOT_HIDDEN1, KRBOT_HIDDEN2, ACT_DIM) {
            return Err(format!(
                "KRBOT1 architecture mismatch: got ({obs}, {h1}, {h2}, {act}), expected ({OBS_DIM}, {KRBOT_HIDDEN1}, {KRBOT_HIDDEN2}, {ACT_DIM})"
            ));
        }
        if bytes.len() != KRBOT_FILE_BYTES {
            return Err(format!(
                "KRBOT1 payload size mismatch: got {}, expected {KRBOT_FILE_BYTES}",
                bytes.len()
            ));
        }

        let mut cursor = KRBOT_HEADER_BYTES;
        let read_vec = |len: usize, cur: &mut usize| -> Result<Vec<f32>, String> {
            let mut v = Vec::with_capacity(len);
            for i in 0..len {
                let raw = [bytes[*cur], bytes[*cur + 1], bytes[*cur + 2], bytes[*cur + 3]];
                let val = f32::from_le_bytes(raw);
                if !val.is_finite() || val.abs() > MAX_ABS_WEIGHT {
                    return Err(format!(
                        "invalid KRBOT1 float at element {i}, offset {}: {val} (must be finite and |w| <= {MAX_ABS_WEIGHT})",
                        *cur
                    ));
                }
                v.push(val);
                *cur += 4;
            }
            Ok(v)
        };

        let w1 = read_vec(OBS_DIM * KRBOT_HIDDEN1, &mut cursor)?;
        let b1 = read_vec(KRBOT_HIDDEN1, &mut cursor)?;
        let w2 = read_vec(KRBOT_HIDDEN1 * KRBOT_HIDDEN2, &mut cursor)?;
        let b2 = read_vec(KRBOT_HIDDEN2, &mut cursor)?;
        let w3 = read_vec(KRBOT_HIDDEN2 * ACT_DIM, &mut cursor)?;
        let b3 = read_vec(ACT_DIM, &mut cursor)?;

        Self::from_layers(
            WEIGHTS_SCHEMA_V1.to_string(),
            vec![
                DenseLayer::new(OBS_DIM, KRBOT_HIDDEN1, w1, b1, Activation::Relu)?,
                DenseLayer::new(KRBOT_HIDDEN1, KRBOT_HIDDEN2, w2, b2, Activation::Relu)?,
                DenseLayer::new(KRBOT_HIDDEN2, ACT_DIM, w3, b3, Activation::Identity)?,
            ],
            false,
        )
    }

    /// Serialize a `48->128->64->14` (`relu`, `relu`, `identity`) policy to `KRBOT1` binary bytes.
    pub fn to_krbot_bytes(&self) -> Result<Vec<u8>, String> {
        if self.layers.len() != 3
            || (self.layers[0].in_dim, self.layers[0].out_dim, self.layers[0].activation)
                != (OBS_DIM, KRBOT_HIDDEN1, Activation::Relu)
            || (self.layers[1].in_dim, self.layers[1].out_dim, self.layers[1].activation)
                != (KRBOT_HIDDEN1, KRBOT_HIDDEN2, Activation::Relu)
            || (self.layers[2].in_dim, self.layers[2].out_dim, self.layers[2].activation)
                != (KRBOT_HIDDEN2, ACT_DIM, Activation::Identity)
        {
            return Err("to_krbot_bytes requires canonical 48->128(relu)->64(relu)->14(identity) shape".to_string());
        }
        let mut buf = Vec::with_capacity(KRBOT_FILE_BYTES);
        buf.extend_from_slice(&KRBOT_MAGIC);
        for dim in [
            OBS_DIM as u32,
            KRBOT_HIDDEN1 as u32,
            KRBOT_HIDDEN2 as u32,
            ACT_DIM as u32,
        ] {
            buf.extend_from_slice(&dim.to_le_bytes());
        }
        for layer in &self.layers {
            for &v in &layer.weight {
                buf.extend_from_slice(&v.to_le_bytes());
            }
            for &v in &layer.bias {
                buf.extend_from_slice(&v.to_le_bytes());
            }
        }
        debug_assert_eq!(buf.len(), KRBOT_FILE_BYTES);
        Ok(buf)
    }

    /// Load a canonical `KRBOT1` binary weights file from disk with a strict size bound.
    pub fn load_krbot_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path_ref = path.as_ref();
        let bytes = read_file_bounded(path_ref, KRBOT_FILE_BYTES)?;
        Self::from_krbot_bytes(&bytes)
    }

    /// Zero-allocation forward pass for networks whose hidden widths fit in `<= 256`.
    /// Falls back to a single temporary allocation only if a layer is wider than 256.
    pub fn forward(&self, obs: &[f32; OBS_DIM]) -> [f32; ACT_DIM] {
        let mut out = [0.0f32; ACT_DIM];
        if self.max_hidden <= 256 {
            let mut buf_a = [0.0f32; 256];
            let mut buf_b = [0.0f32; 256];
            let last_idx = self.layers.len() - 1;
            let mut src_is_obs = true;
            let mut cur_len = OBS_DIM;
            for (li, layer) in self.layers.iter().enumerate() {
                if li == last_idx {
                    if src_is_obs {
                        layer.forward_into(&obs[..], &mut out[..]);
                    } else if li % 2 == 1 {
                        layer.forward_into(&buf_a[..cur_len], &mut out[..]);
                    } else {
                        layer.forward_into(&buf_b[..cur_len], &mut out[..]);
                    }
                } else if li == 0 {
                    layer.forward_into(&obs[..], &mut buf_a[..layer.out_dim]);
                    cur_len = layer.out_dim;
                    src_is_obs = false;
                } else if li % 2 == 1 {
                    layer.forward_into(&buf_a[..cur_len], &mut buf_b[..layer.out_dim]);
                    cur_len = layer.out_dim;
                } else {
                    layer.forward_into(&buf_b[..cur_len], &mut buf_a[..layer.out_dim]);
                    cur_len = layer.out_dim;
                }
            }
            return out;
        }

        let mut cur = obs.to_vec();
        let mut next = Vec::with_capacity(self.max_hidden);
        for layer in &self.layers {
            next.clear();
            next.resize(layer.out_dim, 0.0);
            layer.forward_into(&cur, &mut next);
            std::mem::swap(&mut cur, &mut next);
        }
        out.copy_from_slice(&cur[..ACT_DIM]);
        out
    }

    /// Parse a JSON weights document supporting either:
    /// - `layers`: `[{ "in_dim": N, "out_dim": M, "activation": "relu", "weight": [[...]], "bias": [...] }]`
    ///   (or flat row-major `"weight": [...]`)
    /// - flat `w1`/`b1`/`w2`/`b2`/`w3`/`b3` arrays matching `kr-server::bot_nn` layout.
    pub fn from_json_str(json_text: &str) -> Result<Self, String> {
        let root = parse_json(json_text)?;
        let obj = root
            .as_object()
            .ok_or_else(|| "weights JSON root must be an object".to_string())?;

        let schema = obj
            .get("schema")
            .and_then(JsonValue::as_str)
            .unwrap_or(WEIGHTS_SCHEMA_V1)
            .to_string();

        let is_fixture = obj
            .get("fixture_only_not_trained")
            .and_then(JsonValue::as_bool)
            .unwrap_or(false);

        if let Some(feats) = obj.get("features") {
            let arr = feats
                .as_array()
                .ok_or_else(|| "'features' must be an array of strings".to_string())?;
            if arr.len() != FEATURE_NAMES.len() {
                return Err(format!(
                    "feature count mismatch: got {}, expected {}",
                    arr.len(),
                    FEATURE_NAMES.len()
                ));
            }
            for (i, (got, &expected)) in arr.iter().zip(FEATURE_NAMES.iter()).enumerate() {
                let name = got
                    .as_str()
                    .ok_or_else(|| format!("feature name at index {i} is not a string"))?;
                if name != expected {
                    return Err(format!(
                        "feature name mismatch at index {i}: got '{name}', expected '{expected}'"
                    ));
                }
            }
        }

        if let Some(obs_val) = obj.get("obs_dim") {
            let declared_obs = obs_val
                .as_usize()
                .ok_or_else(|| "declared obs_dim must be a non-negative integer".to_string())?;
            if declared_obs != OBS_DIM {
                return Err(format!(
                    "declared obs_dim mismatch: got {declared_obs}, expected {OBS_DIM}"
                ));
            }
        }
        if let Some(act_val) = obj.get("act_dim") {
            let declared_act = act_val
                .as_usize()
                .ok_or_else(|| "declared act_dim must be a non-negative integer".to_string())?;
            if declared_act != ACT_DIM {
                return Err(format!(
                    "declared act_dim mismatch: got {declared_act}, expected {ACT_DIM}"
                ));
            }
        }

        let layers = if let Some(layers_val) = obj.get("layers") {
            let layer_arr = layers_val
                .as_array()
                .ok_or_else(|| "'layers' must be an array".to_string())?;
            let last_idx = layer_arr.len().saturating_sub(1);
            let default_act = match obj.get("activation").and_then(JsonValue::as_str) {
                Some(raw) => Activation::parse(raw)?,
                None => Activation::Relu,
            };
            let mut parsed = Vec::with_capacity(layer_arr.len());
            for (idx, lv) in layer_arr.iter().enumerate() {
                let lo = lv
                    .as_object()
                    .ok_or_else(|| format!("layer {idx} must be an object"))?;
                let bias = parse_f32_vec(
                    lo.get("bias")
                        .ok_or_else(|| format!("layer {idx} missing 'bias'"))?,
                )?;
                let (weight, inferred_in, inferred_out) = parse_weight_matrix(
                    lo.get("weight")
                        .ok_or_else(|| format!("layer {idx} missing 'weight'"))?,
                    lo.get("in_dim").and_then(JsonValue::as_usize),
                    lo.get("out_dim").and_then(JsonValue::as_usize),
                    bias.len(),
                )?;
                let act = match lo.get("activation").and_then(JsonValue::as_str) {
                    Some(raw) => Activation::parse(raw)?,
                    None if idx == last_idx => Activation::Identity,
                    None => default_act,
                };
                parsed.push(DenseLayer::new(inferred_in, inferred_out, weight, bias, act)?);
            }
            parsed
        } else if obj.contains_key("w1") && obj.contains_key("b1") {
            let default_act = match obj.get("activation").and_then(JsonValue::as_str) {
                Some(raw) => Activation::parse(raw)?,
                None => Activation::Relu,
            };
            let mut parsed = Vec::new();
            let mut prev_dim = OBS_DIM;
            for i in 1..=8 {
                let wk = format!("w{i}");
                let bk = format!("b{i}");
                let (Some(wv), Some(bv)) = (obj.get(&wk), obj.get(&bk)) else {
                    break;
                };
                let bias = parse_f32_vec(bv)?;
                let (weight, in_dim, out_dim) =
                    parse_weight_matrix(wv, Some(prev_dim), Some(bias.len()), bias.len())?;
                let has_next = obj.contains_key(&format!("w{}", i + 1));
                let act = if has_next {
                    default_act
                } else {
                    Activation::Identity
                };
                parsed.push(DenseLayer::new(in_dim, out_dim, weight, bias, act)?);
                prev_dim = out_dim;
            }
            parsed
        } else {
            return Err("weights JSON must contain 'layers' or 'w1'/'b1' fields".to_string());
        };

        Self::from_layers(schema, layers, is_fixture)
    }

    /// Load a policy from a JSON file on disk with a strict size bound.
    pub fn load_json_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path_ref = path.as_ref();
        let bytes = read_file_bounded(path_ref, MAX_JSON_BYTES)?;
        let text = String::from_utf8(bytes)
            .map_err(|e| format!("invalid UTF-8 in {}: {e}", path_ref.display()))?;
        Self::from_json_str(&text)
    }

    /// Serialize the policy to canonical `krunkbots-mlp-v1` JSON.
    pub fn to_json_string(&self) -> String {
        let mut s = String::new();
        s.push('{');
        s.push_str(&format!("\"schema\":{},", escape_json_string(&self.schema)));
        s.push_str(&format!("\"fixture_only_not_trained\":{},", self.is_fixture));
        s.push_str(&format!("\"obs_dim\":{},", self.obs_dim));
        s.push_str(&format!("\"act_dim\":{},", self.act_dim));
        s.push_str("\"features\":[");
        for (i, &name) in FEATURE_NAMES.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&escape_json_string(name));
        }
        s.push_str("],\"layers\":[");
        for (li, layer) in self.layers.iter().enumerate() {
            if li > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"in_dim\":{},\"out_dim\":{},\"activation\":{},\"weight\":[",
                layer.in_dim,
                layer.out_dim,
                escape_json_string(layer.activation.as_str())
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
}

fn parse_f32_vec(val: &JsonValue) -> Result<Vec<f32>, String> {
    let arr = val
        .as_array()
        .ok_or_else(|| "expected numeric array".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for (i, item) in arr.iter().enumerate() {
        let n = item
            .as_f64()
            .ok_or_else(|| format!("non-numeric entry at index {i}"))?;
        let f = n as f32;
        if !f.is_finite() {
            return Err(format!("non-finite f32 entry at index {i}"));
        }
        out.push(f);
    }
    Ok(out)
}

fn parse_weight_matrix(
    val: &JsonValue,
    declared_in: Option<usize>,
    declared_out: Option<usize>,
    bias_len: usize,
) -> Result<(Vec<f32>, usize, usize), String> {
    let arr = val
        .as_array()
        .ok_or_else(|| "weight field must be an array".to_string())?;
    if arr.is_empty() {
        return Err("weight matrix must be non-empty".to_string());
    }
    let out_dim = declared_out.unwrap_or(bias_len);
    if out_dim == 0 {
        return Err("weight matrix out_dim must be non-zero".to_string());
    }
    if out_dim != bias_len {
        return Err(format!(
            "out_dim ({out_dim}) does not match bias length ({bias_len})"
        ));
    }

    if arr[0].as_array().is_some() {
        // 2D nested array: [out_dim][in_dim]
        if arr.len() != out_dim {
            return Err(format!(
                "weight row count ({}) does not match out_dim ({out_dim})",
                arr.len()
            ));
        }
        let first_row = parse_f32_vec(&arr[0])?;
        let in_dim = declared_in.unwrap_or(first_row.len());
        if in_dim == 0 {
            return Err("weight matrix in_dim must be non-zero".to_string());
        }
        if first_row.len() != in_dim {
            return Err(format!(
                "weight col count ({}) does not match in_dim ({in_dim})",
                first_row.len()
            ));
        }
        let expected_flat = out_dim
            .checked_mul(in_dim)
            .ok_or_else(|| "weight matrix dimensions overflow".to_string())?;
        let mut flat = Vec::with_capacity(expected_flat);
        flat.extend_from_slice(&first_row);
        for (r, rv) in arr.iter().enumerate().skip(1) {
            let row = parse_f32_vec(rv)?;
            if row.len() != in_dim {
                return Err(format!(
                    "weight row {r} has {} cols, expected {in_dim}",
                    row.len()
                ));
            }
            flat.extend_from_slice(&row);
        }
        Ok((flat, in_dim, out_dim))
    } else {
        // 1D flat row-major array of length out_dim * in_dim
        let flat = parse_f32_vec(val)?;
        let in_dim = match declared_in {
            Some(d) => d,
            None => {
                if flat.len() % out_dim != 0 {
                    return Err(format!(
                        "flat weight length ({}) not divisible by out_dim ({out_dim})",
                        flat.len()
                    ));
                }
                flat.len() / out_dim
            }
        };
        if in_dim == 0 {
            return Err("weight matrix in_dim must be non-zero".to_string());
        }
        let expected_flat = out_dim
            .checked_mul(in_dim)
            .ok_or_else(|| "weight matrix dimensions overflow".to_string())?;
        if flat.len() != expected_flat {
            return Err(format!(
                "flat weight length ({}) != out_dim*in_dim ({expected_flat})",
                flat.len()
            ));
        }
        Ok((flat, in_dim, out_dim))
    }
}

#[inline(always)]
fn safe_tanh(x: f32) -> f32 {
    if x.is_nan() {
        0.0
    } else {
        x.tanh()
    }
}

#[inline(always)]
fn sigmoid(x: f32) -> f32 {
    if x.is_nan() {
        return 0.0;
    }
    1.0 / (1.0 + (-x.clamp(-12.0, 12.0)).exp())
}

/// Decoded policy action matching `kr-server::bot_nn::BotAction`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DecodedAction {
    pub move_z: f32,
    pub move_x: f32,
    pub jump: bool,
    pub crouch: bool,
    pub fire: bool,
    pub aim_dyaw: f32,
    pub aim_dpitch: f32,
    pub reload: bool,
    pub strafe_bias: f32,
    pub raw: [f32; ACT_DIM],
}

impl DecodedAction {
    /// Convert raw output logits into bounded, finite controls.
    /// Non-finite logits (`NaN` / `Inf`) never propagate as `NaN` actions.
    pub fn from_raw(raw: [f32; ACT_DIM]) -> Self {
        Self {
            move_z: safe_tanh(raw[0]),
            move_x: safe_tanh(raw[1]),
            jump: sigmoid(raw[2]) > 0.5,
            crouch: sigmoid(raw[3]) > 0.5,
            fire: sigmoid(raw[4]) > 0.5,
            aim_dyaw: safe_tanh(raw[5]),
            aim_dpitch: safe_tanh(raw[6]),
            reload: sigmoid(raw[7]) > 0.5,
            strafe_bias: safe_tanh(raw[8]),
            raw,
        }
    }
}

/// Zero-allocation canonical `KRBOT1` (`48 -> 128(relu) -> 64(relu) -> 14(identity)`)
/// forward pass operating directly on borrowed slices.
///
/// Uses the exact same left-to-right IEEE-754 summation and 4-output-neuron unrolling
/// as [`DenseLayer::forward_into`] so callers like `kr-server::bot_nn::BotPolicyNet` can
/// evaluate without allocating `Vec<f32>` clones or duplicating matmul code.
#[inline]
pub fn forward_canonical_v1(
    w1: &[f32; OBS_DIM * KRBOT_HIDDEN1],
    b1: &[f32; KRBOT_HIDDEN1],
    w2: &[f32; KRBOT_HIDDEN1 * KRBOT_HIDDEN2],
    b2: &[f32; KRBOT_HIDDEN2],
    w3: &[f32; KRBOT_HIDDEN2 * ACT_DIM],
    b3: &[f32; ACT_DIM],
    obs: &[f32; OBS_DIM],
) -> [f32; ACT_DIM] {
    #[inline]
    fn dense_slice_into(
        in_dim: usize,
        out_dim: usize,
        w: &[f32],
        b: &[f32],
        act: Activation,
        input: &[f32],
        output: &mut [f32],
    ) {
        let mut o = 0usize;
        while o + 4 <= out_dim {
            let r0 = &w[o * in_dim..(o + 1) * in_dim];
            let r1 = &w[(o + 1) * in_dim..(o + 2) * in_dim];
            let r2 = &w[(o + 2) * in_dim..(o + 3) * in_dim];
            let r3 = &w[(o + 3) * in_dim..(o + 4) * in_dim];
            let mut a0 = b[o];
            let mut a1 = b[o + 1];
            let mut a2 = b[o + 2];
            let mut a3 = b[o + 3];
            for i in 0..in_dim {
                let x = input[i];
                a0 += r0[i] * x;
                a1 += r1[i] * x;
                a2 += r2[i] * x;
                a3 += r3[i] * x;
            }
            output[o] = act.apply(a0);
            output[o + 1] = act.apply(a1);
            output[o + 2] = act.apply(a2);
            output[o + 3] = act.apply(a3);
            o += 4;
        }
        while o < out_dim {
            let row = &w[o * in_dim..(o + 1) * in_dim];
            let mut acc = b[o];
            for i in 0..in_dim {
                acc += row[i] * input[i];
            }
            output[o] = act.apply(acc);
            o += 1;
        }
    }

    let mut h1 = [0.0f32; KRBOT_HIDDEN1];
    let mut h2 = [0.0f32; KRBOT_HIDDEN2];
    let mut out = [0.0f32; ACT_DIM];
    dense_slice_into(OBS_DIM, KRBOT_HIDDEN1, w1, b1, Activation::Relu, obs, &mut h1);
    dense_slice_into(
        KRBOT_HIDDEN1,
        KRBOT_HIDDEN2,
        w2,
        b2,
        Activation::Relu,
        &h1,
        &mut h2,
    );
    dense_slice_into(
        KRBOT_HIDDEN2,
        ACT_DIM,
        w3,
        b3,
        Activation::Identity,
        &h2,
        &mut out,
    );
    out
}

/// Return the currently loaded `KRBOT1` policy, or `None` if unset or if a `KRBOT2` policy is loaded.
/// Returns a cheap cached `Arc` clone (no 62 KB weight copy).
/// Prefer [`crate::krbot2::global_loaded_policy`] to handle both `KRBOT1` and `KRBOT2`.
pub fn global_policy() -> Option<Arc<PolicyNet>> {
    crate::krbot2::global_v1_policy()
}

/// Load and install a trained policy from a `KRBOT1` or `KRBOT2` binary file on disk.
pub fn load_global_policy_krbot(path: impl AsRef<Path>) -> Result<(), String> {
    let loaded = crate::krbot2::LoadedPolicy::load_krbot_file(path)?;
    crate::krbot2::set_global_loaded_policy(Some(Arc::new(loaded)));
    Ok(())
}

/// Load and install a trained policy from a JSON file on disk (`krunkbots-mlp-v1` or `v2`).
pub fn load_global_policy_json(path: impl AsRef<Path>) -> Result<(), String> {
    let bytes = read_file_bounded(path.as_ref(), MAX_JSON_BYTES)?;
    let text = String::from_utf8(bytes)
        .map_err(|e| format!("invalid UTF-8 in {}: {e}", path.as_ref().display()))?;
    let loaded = crate::krbot2::LoadedPolicy::from_json_str(&text)?;
    crate::krbot2::set_global_loaded_policy(Some(Arc::new(loaded)));
    Ok(())
}

/// Replace or clear the global `KRBOT1` policy.
pub fn set_global_policy(policy: Option<Arc<PolicyNet>>) {
    let wrapped = policy.map(|p| Arc::new(crate::krbot2::LoadedPolicy::V1((*p).clone())));
    crate::krbot2::set_global_loaded_policy(wrapped);
}
