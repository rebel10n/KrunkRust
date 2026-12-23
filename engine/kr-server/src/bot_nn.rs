//! Zero-allocation pure-Rust CPU neural-network policy for simulated bots (`kr-server`).
//!
//! Architecture: `OBS_DIM (48) -> HIDDEN1 (128) -> HIDDEN2 (64) -> ACT_DIM (14)`.
//! Total trainable parameters: `15,438` `f32` values (`61,752` bytes).
//!
//! Binary weight format (`KRBOT1`):
//! - `[0..8]`: magic `b"KRBOT1\0\0"`
//! - `[8..24]`: little-endian `u32` `[obs_dim, h1, h2, act_dim]`
//! - `[24..]`: contiguous little-endian `f32` layers `[w1, b1, w2, b2, w3, b3]`
//!
//! Compact demo recording format (`.krdemo`):
//! - `[0..8]`: magic `b"KRDEMO1\0"`
//! - `[8..]`: contiguous frames of `(obs: [f32; 48], act: [f32; 14])` = `248` bytes/frame.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// Number of input observation features.
pub const OBS_DIM: usize = 48;
/// Width of first hidden layer.
pub const HIDDEN1: usize = 128;
/// Width of second hidden layer.
pub const HIDDEN2: usize = 64;
/// Number of output action values.
pub const ACT_DIM: usize = 14;

/// `KRBOT1` magic header (8 bytes).
pub const KRBOT_MAGIC: [u8; 8] = *b"KRBOT1\0\0";
/// `KRDEMO1` magic header (8 bytes).
pub const KRDEMO_MAGIC: [u8; 8] = *b"KRDEMO1\0";

pub const W1_LEN: usize = OBS_DIM * HIDDEN1;
pub const B1_LEN: usize = HIDDEN1;
pub const W2_LEN: usize = HIDDEN1 * HIDDEN2;
pub const B2_LEN: usize = HIDDEN2;
pub const W3_LEN: usize = HIDDEN2 * ACT_DIM;
pub const B3_LEN: usize = ACT_DIM;
pub const TOTAL_PARAMS: usize = W1_LEN + B1_LEN + W2_LEN + B2_LEN + W3_LEN + B3_LEN;
pub const KRBOT_HEADER_BYTES: usize = 8 + 16;
pub const KRBOT_FILE_BYTES: usize = KRBOT_HEADER_BYTES + TOTAL_PARAMS * 4;
pub const DEMO_FRAME_FLOATS: usize = OBS_DIM + ACT_DIM;
pub const DEMO_FRAME_BYTES: usize = DEMO_FRAME_FLOATS * 4;

/// Fast SiLU-like smooth activation (`x * sigmoid(x)`), or fast ReLU.
/// Uses branchless ReLU for ultra-low CPU latency in both debug and release builds.
#[inline(always)]
fn relu(x: f32) -> f32 {
    if x > 0.0 {
        x
    } else {
        0.0
    }
}

#[inline(always)]
fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x.clamp(-12.0, 12.0)).exp())
}

/// 3-layer pure-Rust CPU MLP policy with zero per-tick heap allocations.
#[derive(Debug, Clone)]
pub struct BotPolicyNet {
    pub w1: Box<[f32; W1_LEN]>,
    pub b1: Box<[f32; B1_LEN]>,
    pub w2: Box<[f32; W2_LEN]>,
    pub b2: Box<[f32; B2_LEN]>,
    pub w3: Box<[f32; W3_LEN]>,
    pub b3: Box<[f32; B3_LEN]>,
}

impl PartialEq for BotPolicyNet {
    fn eq(&self, other: &Self) -> bool {
        self.w1 == other.w1
            && self.b1 == other.b1
            && self.w2 == other.w2
            && self.b2 == other.b2
            && self.w3 == other.w3
            && self.b3 == other.b3
    }
}

impl BotPolicyNet {
    /// Allocate a zero-initialized network.
    pub fn zeros() -> Self {
        Self {
            w1: vec![0.0; W1_LEN].into_boxed_slice().try_into().unwrap(),
            b1: vec![0.0; B1_LEN].into_boxed_slice().try_into().unwrap(),
            w2: vec![0.0; W2_LEN].into_boxed_slice().try_into().unwrap(),
            b2: vec![0.0; B2_LEN].into_boxed_slice().try_into().unwrap(),
            w3: vec![0.0; W3_LEN].into_boxed_slice().try_into().unwrap(),
            b3: vec![0.0; B3_LEN].into_boxed_slice().try_into().unwrap(),
        }
    }

    /// Deterministic embedded tactical default weights so bots behave coherently
    /// out-of-the-box with zero external weight files.
    pub fn default_tactical() -> Self {
        let mut net = Self::zeros();

        // Small deterministic background weights (xorshift64*) for non-degenerate hidden units.
        let mut rng: u64 = 0x5EED_CAFE_BAAD_F00Du64;
        let mut next_small = |scale: f32| -> f32 {
            rng ^= rng >> 12;
            rng ^= rng << 25;
            rng ^= rng >> 27;
            let v = rng.wrapping_mul(0x2545_F491_4F6C_DD1D);
            let u = ((v >> 11) as f64) / ((1u64 << 53) as f64);
            ((u as f32) * 2.0 - 1.0) * scale
        };

        for w in net.w1.iter_mut() {
            *w = next_small(0.015);
        }
        for w in net.w2.iter_mut() {
            *w = next_small(0.015);
        }
        for w in net.w3.iter_mut() {
            *w = next_small(0.015);
        }

        // Structured linear skip-like pathways through dedicated ReLU +/- neuron pairs:
        // pair (2*k, 2*k+1) encodes a signed feature x via relu(x) - relu(-x) = x.
        // We map key tactical observation features straight through h1 -> h2 -> out.
        let wire_signed = |n: &mut Self, pair: usize, obs_idx: usize, out_idx: usize, gain: f32| {
            let h1_pos = pair * 2;
            let h1_neg = pair * 2 + 1;
            let h2_pos = pair * 2;
            let h2_neg = pair * 2 + 1;
            // Clear background interference on these dedicated tactical neurons.
            for j in 0..OBS_DIM {
                n.w1[h1_pos * OBS_DIM + j] = 0.0;
                n.w1[h1_neg * OBS_DIM + j] = 0.0;
            }
            n.w1[h1_pos * OBS_DIM + obs_idx] = 1.0;
            n.w1[h1_neg * OBS_DIM + obs_idx] = -1.0;
            n.b1[h1_pos] = 0.0;
            n.b1[h1_neg] = 0.0;

            for j in 0..HIDDEN1 {
                n.w2[h2_pos * HIDDEN1 + j] = 0.0;
                n.w2[h2_neg * HIDDEN1 + j] = 0.0;
            }
            n.w2[h2_pos * HIDDEN1 + h1_pos] = 1.0;
            n.w2[h2_neg * HIDDEN1 + h1_neg] = 1.0;
            n.b2[h2_pos] = 0.0;
            n.b2[h2_neg] = 0.0;

            n.w3[out_idx * HIDDEN2 + h2_pos] = gain;
            n.w3[out_idx * HIDDEN2 + h2_neg] = -gain;
        };

        // Pair 0: enemy_yaw_err (obs 26) -> aim_dyaw (act 5)
        wire_signed(&mut net, 0, 26, 5, 1.8);
        // Pair 1: enemy_pitch_err (obs 27) -> aim_dpitch (act 6)
        wire_signed(&mut net, 1, 27, 6, 1.4);
        // Pair 2: strafe_phase.sin() (obs 47) -> move_x (act 1) and strafe_bias (act 8)
        wire_signed(&mut net, 2, 47, 1, 0.9);
        net.w3[8 * HIDDEN2 + 4] = 0.75;
        net.w3[8 * HIDDEN2 + 5] = -0.75;
        // Pair 3: enemy_los (obs 25) -> fire (act 4)
        wire_signed(&mut net, 3, 25, 4, 2.2);
        // Pair 4: ammo_ratio (obs 11) -> reload (act 7) negatively
        wire_signed(&mut net, 4, 11, 7, -2.5);
        // Pair 5: hp_ratio (obs 12) -> move_z (act 0) positively (low HP pulls back)
        wire_signed(&mut net, 5, 12, 0, 1.1);
        // Pair 6: goal_dist (obs 42) -> jump (act 2) (encourage slidehop while moving)
        wire_signed(&mut net, 6, 42, 2, 0.9);
        // Pair 7: air_time (obs 46) -> crouch (act 3) (crouch-land for slidehop boost)
        wire_signed(&mut net, 7, 46, 3, 2.4);
        // Pair 8: stuck_ratio (obs 44) -> jump (act 2) bonus
        wire_signed(&mut net, 8, 44, 2, 1.5);

        // Bias baselines for sensible action activation thresholds.
        net.b3[0] = 0.15; // slight forward drive by default
        net.b3[2] = -0.15; // jump when moving or stuck
        net.b3[3] = -0.35; // crouch primarily while descending
        net.b3[4] = -0.9; // fire only with strong LOS signal
        net.b3[7] = 0.4; // reload when ammo_ratio drops near 0

        net
    }

    /// Zero-allocation forward pass: `obs[48] -> h1[128] -> h2[64] -> out[14]`.
    #[inline]
    pub fn forward(&self, obs: &[f32; OBS_DIM]) -> [f32; ACT_DIM] {
        #[inline(always)]
        fn dot8(a: &[f32], b: &[f32]) -> f32 {
            let mut s0 = 0.0f32;
            let mut s1 = 0.0f32;
            let mut s2 = 0.0f32;
            let mut s3 = 0.0f32;
            let mut s4 = 0.0f32;
            let mut s5 = 0.0f32;
            let mut s6 = 0.0f32;
            let mut s7 = 0.0f32;
            let ac = a.chunks_exact(8);
            let bc = b.chunks_exact(8);
            for (x, y) in ac.zip(bc) {
                s0 += x[0] * y[0];
                s1 += x[1] * y[1];
                s2 += x[2] * y[2];
                s3 += x[3] * y[3];
                s4 += x[4] * y[4];
                s5 += x[5] * y[5];
                s6 += x[6] * y[6];
                s7 += x[7] * y[7];
            }
            ((s0 + s1) + (s2 + s3)) + ((s4 + s5) + (s6 + s7))
        }

        let mut h1 = [0.0f32; HIDDEN1];
        for (i, out_h1) in h1.iter_mut().enumerate() {
            let row = &self.w1[i * OBS_DIM..(i + 1) * OBS_DIM];
            *out_h1 = relu(self.b1[i] + dot8(row, obs));
        }

        let mut h2 = [0.0f32; HIDDEN2];
        for (i, out_h2) in h2.iter_mut().enumerate() {
            let row = &self.w2[i * HIDDEN1..(i + 1) * HIDDEN1];
            *out_h2 = relu(self.b2[i] + dot8(row, &h1));
        }

        let mut out = [0.0f32; ACT_DIM];
        for (i, out_y) in out.iter_mut().enumerate() {
            let row = &self.w3[i * HIDDEN2..(i + 1) * HIDDEN2];
            *out_y = self.b3[i] + dot8(row, &h2);
        }
        out
    }

    /// Serialize weights into the `KRBOT1` little-endian binary format.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(KRBOT_FILE_BYTES);
        buf.extend_from_slice(&KRBOT_MAGIC);
        for dim in [OBS_DIM as u32, HIDDEN1 as u32, HIDDEN2 as u32, ACT_DIM as u32] {
            buf.extend_from_slice(&dim.to_le_bytes());
        }
        for slice in [
            &self.w1[..],
            &self.b1[..],
            &self.w2[..],
            &self.b2[..],
            &self.w3[..],
            &self.b3[..],
        ] {
            for &v in slice {
                buf.extend_from_slice(&v.to_le_bytes());
            }
        }
        buf
    }

    /// Deserialize weights from the `KRBOT1` little-endian binary format.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < KRBOT_HEADER_BYTES {
            return Err(format!(
                "KRBOT1 buffer too short: {} < {}",
                bytes.len(),
                KRBOT_HEADER_BYTES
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
        if (obs, h1, h2, act) != (OBS_DIM, HIDDEN1, HIDDEN2, ACT_DIM) {
            return Err(format!(
                "KRBOT1 architecture mismatch: got ({obs}, {h1}, {h2}, {act}), expected ({OBS_DIM}, {HIDDEN1}, {HIDDEN2}, {ACT_DIM})"
            ));
        }
        if bytes.len() != KRBOT_FILE_BYTES {
            return Err(format!(
                "KRBOT1 payload size mismatch: got {}, expected {}",
                bytes.len(),
                KRBOT_FILE_BYTES
            ));
        }

        let mut net = Self::zeros();
        let mut cursor = KRBOT_HEADER_BYTES;
        let read_slice = |dst: &mut [f32], cur: &mut usize| -> Result<(), String> {
            for slot in dst.iter_mut() {
                let raw = [bytes[*cur], bytes[*cur + 1], bytes[*cur + 2], bytes[*cur + 3]];
                let val = f32::from_le_bytes(raw);
                if !val.is_finite() {
                    return Err(format!("non-finite weight at byte offset {}", *cur));
                }
                *slot = val;
                *cur += 4;
            }
            Ok(())
        };

        read_slice(&mut net.w1[..], &mut cursor)?;
        read_slice(&mut net.b1[..], &mut cursor)?;
        read_slice(&mut net.w2[..], &mut cursor)?;
        read_slice(&mut net.b2[..], &mut cursor)?;
        read_slice(&mut net.w3[..], &mut cursor)?;
        read_slice(&mut net.b3[..], &mut cursor)?;
        Ok(net)
    }

    /// Load weights from a `KRBOT1` file on disk.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path_ref = path.as_ref();
        let bytes = fs::read(path_ref)
            .map_err(|e| format!("failed to read {}: {e}", path_ref.display()))?;
        Self::from_bytes(&bytes)
    }

    /// Save weights to a `KRBOT1` file on disk.
    pub fn save_to_file(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let path_ref = path.as_ref();
        let bytes = self.to_bytes();
        fs::write(path_ref, bytes)
            .map_err(|e| format!("failed to write {}: {e}", path_ref.display()))
    }
}

/// Structured 48-feature observation vector for one bot tick.
#[derive(Debug, Clone, Copy)]
pub struct BotObservation {
    pub self_pos: [f32; 3],
    pub self_vel: [f32; 3],
    pub self_speed: f32,
    pub on_ground: bool,
    pub crouching: bool,
    pub slide_timer: f32,
    pub can_slide: bool,
    pub ammo_ratio: f32,
    pub hp_ratio: f32,
    pub reload_active: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub has_enemy: bool,
    pub enemy_rel_pos: [f32; 3],
    pub enemy_rel_vel: [f32; 3],
    pub enemy_dist: f32,
    pub enemy_los: bool,
    pub enemy_yaw_err: f32,
    pub enemy_pitch_err: f32,
    pub enemy_hp_ratio: f32,
    pub rays_8: [f32; 8],
    pub weapon_class: f32,
    pub weapon_range: f32,
    pub goal_rel_dir: [f32; 3],
    pub goal_dist: f32,
    pub goal_yaw_err: f32,
    pub stuck_ratio: f32,
    pub behavior_code: f32,
    pub air_time: f32,
    pub strafe_phase: f32,
    /// Consecutive slidehop chain count.
    pub bhop_chain: f32,
    /// Predicted jump-arc + slide-run clearance in `[0.0, 1.0]`.
    pub arc_clearance: f32,
    /// Turn angle (radians) at the upcoming nav waypoint corner.
    pub next_turn_angle: f32,
    /// Relative yaw error (radians) toward the most recent damage source.
    pub threat_yaw_err: f32,
}

impl Default for BotObservation {
    fn default() -> Self {
        Self {
            self_pos: [0.0; 3],
            self_vel: [0.0; 3],
            self_speed: 0.0,
            on_ground: true,
            crouching: false,
            slide_timer: 0.0,
            can_slide: true,
            ammo_ratio: 1.0,
            hp_ratio: 1.0,
            reload_active: false,
            yaw: 0.0,
            pitch: 0.0,
            has_enemy: false,
            enemy_rel_pos: [0.0; 3],
            enemy_rel_vel: [0.0; 3],
            enemy_dist: 100.0,
            enemy_los: false,
            enemy_yaw_err: 0.0,
            enemy_pitch_err: 0.0,
            enemy_hp_ratio: 1.0,
            rays_8: [1.0; 8],
            weapon_class: 0.0,
            weapon_range: 100.0,
            goal_rel_dir: [0.0; 3],
            goal_dist: 0.0,
            goal_yaw_err: 0.0,
            stuck_ratio: 0.0,
            behavior_code: 0.0,
            air_time: 0.0,
            strafe_phase: 0.0,
            bhop_chain: 0.0,
            arc_clearance: 1.0,
            next_turn_angle: 0.0,
            threat_yaw_err: 0.0,
        }
    }
}

impl BotObservation {
    /// Pack the observation into a normalized `[f32; OBS_DIM]` array.
    pub fn to_array(&self) -> [f32; OBS_DIM] {
        let mut o = [0.0f32; OBS_DIM];
        o[0] = (self.self_pos[0] / 100.0).clamp(-5.0, 5.0);
        o[1] = (self.self_pos[1] / 100.0).clamp(-5.0, 5.0);
        o[2] = (self.self_pos[2] / 100.0).clamp(-5.0, 5.0);
        o[3] = (self.self_vel[0] / 100.0).clamp(-3.0, 3.0);
        o[4] = (self.self_vel[1] / 100.0).clamp(-3.0, 3.0);
        o[5] = (self.self_vel[2] / 100.0).clamp(-3.0, 3.0);
        o[6] = (self.self_speed / 120.0).clamp(0.0, 3.0);
        o[7] = if self.on_ground { 1.0 } else { 0.0 };
        o[8] = if self.crouching { 1.0 } else { 0.0 };
        o[9] = (self.slide_timer / 0.35).clamp(0.0, 1.0);
        o[10] = if self.can_slide { 1.0 } else { 0.0 };
        o[11] = self.ammo_ratio.clamp(0.0, 1.0);
        o[12] = self.hp_ratio.clamp(0.0, 1.0);
        o[13] = if self.reload_active { 1.0 } else { 0.0 };
        o[14] = self.yaw.sin();
        o[15] = self.yaw.cos();
        o[16] = (self.pitch / std::f32::consts::FRAC_PI_2).clamp(-1.0, 1.0);
        o[17] = if self.has_enemy { 1.0 } else { 0.0 };
        o[18] = (self.enemy_rel_pos[0] / 100.0).clamp(-3.0, 3.0);
        o[19] = (self.enemy_rel_pos[1] / 100.0).clamp(-3.0, 3.0);
        o[20] = (self.enemy_rel_pos[2] / 100.0).clamp(-3.0, 3.0);
        o[21] = (self.enemy_rel_vel[0] / 50.0).clamp(-3.0, 3.0);
        o[22] = (self.enemy_rel_vel[1] / 50.0).clamp(-3.0, 3.0);
        o[23] = (self.enemy_rel_vel[2] / 50.0).clamp(-3.0, 3.0);
        o[24] = (self.enemy_dist / 100.0).clamp(0.0, 3.0);
        o[25] = if self.enemy_los { 1.0 } else { 0.0 };
        o[26] = (self.enemy_yaw_err / std::f32::consts::PI).clamp(-1.0, 1.0);
        o[27] = (self.enemy_pitch_err / std::f32::consts::FRAC_PI_2).clamp(-1.0, 1.0);
        o[28] = self.enemy_hp_ratio.clamp(0.0, 1.0);
        for i in 0..8 {
            o[29 + i] = self.rays_8[i].clamp(0.0, 1.0);
        }
        o[37] = (self.weapon_class / 15.0).clamp(0.0, 1.0);
        o[38] = (self.weapon_range / 200.0).clamp(0.0, 2.0);
        o[39] = (self.bhop_chain / 10.0).clamp(0.0, 2.0);
        o[40] = self.arc_clearance.clamp(0.0, 1.0);
        o[41] = (self.threat_yaw_err / std::f32::consts::PI).clamp(-1.0, 1.0);
        o[42] = (self.goal_dist / 100.0).clamp(0.0, 3.0);
        o[43] = ((self.goal_yaw_err + self.next_turn_angle * 0.25) / std::f32::consts::PI)
            .clamp(-1.0, 1.0);
        o[44] = self.stuck_ratio.clamp(0.0, 1.0);
        o[45] = self.behavior_code.clamp(0.0, 1.0);
        o[46] = (self.air_time / 2.0).clamp(0.0, 1.0);
        o[47] = self.strafe_phase.sin();
        o
    }
}

/// Decoded policy output for one bot tick.
#[derive(Debug, Clone, Copy)]
pub struct BotAction {
    pub move_x: f32,
    pub move_z: f32,
    pub jump: bool,
    pub crouch: bool,
    pub fire: bool,
    pub aim_dyaw: f32,
    pub aim_dpitch: f32,
    pub reload: bool,
    pub strafe_bias: f32,
    pub raw: [f32; ACT_DIM],
}

impl BotAction {
    /// Decode raw MLP output logits into bounded control signals.
    pub fn from_raw(raw: [f32; ACT_DIM]) -> Self {
        Self {
            move_z: raw[0].tanh(),
            move_x: raw[1].tanh(),
            jump: sigmoid(raw[2]) > 0.5,
            crouch: sigmoid(raw[3]) > 0.5,
            fire: sigmoid(raw[4]) > 0.5,
            aim_dyaw: raw[5].tanh(),
            aim_dpitch: raw[6].tanh(),
            reload: sigmoid(raw[7]) > 0.5,
            strafe_bias: raw[8].tanh(),
            raw,
        }
    }
}

/// Compact binary demo recorder writing `(obs[48], act[14])` = 248 bytes/frame.
pub struct DemoRecorder {
    writer: BufWriter<File>,
    path: PathBuf,
    frames_written: u64,
}

impl DemoRecorder {
    /// Create a recorder if `KR_BOT_RECORD_DIR` is set in the environment.
    pub fn open_from_env() -> Option<Self> {
        let dir = std::env::var("KR_BOT_RECORD_DIR").ok()?;
        let trimmed = dir.trim();
        if trimmed.is_empty() {
            return None;
        }
        let dir_path = PathBuf::from(trimmed);
        if let Err(e) = fs::create_dir_all(&dir_path) {
            eprintln!("kr-server bot demo recorder failed to create {}: {e}", dir_path.display());
            return None;
        }
        let ts_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let pid = std::process::id();
        let file_path = dir_path.join(format!("bot_demo_{ts_ms}_{pid}.krdemo"));
        match Self::open_path(&file_path) {
            Ok(rec) => Some(rec),
            Err(e) => {
                eprintln!(
                    "kr-server bot demo recorder failed to open {}: {e}",
                    file_path.display()
                );
                None
            }
        }
    }

    /// Open a `.krdemo` file for writing, emitting the `KRDEMO1\0` header on creation.
    pub fn open_path(path: impl AsRef<Path>) -> io::Result<Self> {
        let path_buf = path.as_ref().to_path_buf();
        let existed_non_empty = path_buf
            .metadata()
            .map(|m| m.len() >= KRDEMO_MAGIC.len() as u64)
            .unwrap_or(false);
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path_buf)?;
        let mut writer = BufWriter::new(file);
        if !existed_non_empty {
            writer.write_all(&KRDEMO_MAGIC)?;
        }
        Ok(Self {
            writer,
            path: path_buf,
            frames_written: 0,
        })
    }

    /// Append one `(obs, act)` frame (`248` bytes).
    pub fn record_frame(&mut self, obs: &[f32; OBS_DIM], act: &[f32; ACT_DIM]) -> io::Result<()> {
        let mut frame = [0u8; DEMO_FRAME_BYTES];
        let mut off = 0;
        for &v in obs.iter().chain(act.iter()) {
            let b = v.to_le_bytes();
            frame[off..off + 4].copy_from_slice(&b);
            off += 4;
        }
        self.writer.write_all(&frame)?;
        self.frames_written += 1;
        Ok(())
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn frames_written(&self) -> u64 {
        self.frames_written
    }

    /// Read all frames back from a `.krdemo` file.
    pub fn read_all_frames(
        path: impl AsRef<Path>,
    ) -> Result<Vec<([f32; OBS_DIM], [f32; ACT_DIM])>, String> {
        let mut file = File::open(path.as_ref())
            .map_err(|e| format!("failed to open demo {}: {e}", path.as_ref().display()))?;
        let mut data = Vec::new();
        file.read_to_end(&mut data)
            .map_err(|e| format!("failed to read demo {}: {e}", path.as_ref().display()))?;
        if data.len() < KRDEMO_MAGIC.len() || data[..8] != KRDEMO_MAGIC {
            return Err("invalid KRDEMO1 magic header".to_string());
        }
        let body = &data[8..];
        if body.len() % DEMO_FRAME_BYTES != 0 {
            return Err(format!(
                "corrupt KRDEMO1 body length {}: not a multiple of {DEMO_FRAME_BYTES}",
                body.len()
            ));
        }
        let count = body.len() / DEMO_FRAME_BYTES;
        let mut out = Vec::with_capacity(count);
        for f in 0..count {
            let base = f * DEMO_FRAME_BYTES;
            let mut obs = [0.0f32; OBS_DIM];
            let mut act = [0.0f32; ACT_DIM];
            for i in 0..OBS_DIM {
                let o = base + i * 4;
                obs[i] = f32::from_le_bytes([body[o], body[o + 1], body[o + 2], body[o + 3]]);
            }
            for i in 0..ACT_DIM {
                let o = base + (OBS_DIM + i) * 4;
                act[i] = f32::from_le_bytes([body[o], body[o + 1], body[o + 2], body[o + 3]]);
            }
            out.push((obs, act));
        }
        Ok(out)
    }
}

static GLOBAL_POLICY: OnceLock<RwLock<Arc<BotPolicyNet>>> = OnceLock::new();

fn global_policy_slot() -> &'static RwLock<Arc<BotPolicyNet>> {
    GLOBAL_POLICY.get_or_init(|| {
        let initial = match std::env::var("KR_BOT_WEIGHTS") {
            Ok(path) if !path.trim().is_empty() => match BotPolicyNet::load_from_file(path.trim()) {
                Ok(net) => {
                    println!("kr-server loaded bot weights from {}", path.trim());
                    net
                }
                Err(e) => {
                    eprintln!(
                        "kr-server failed to load KR_BOT_WEIGHTS ({}), using default_tactical: {e}",
                        path.trim()
                    );
                    BotPolicyNet::default_tactical()
                }
            },
            _ => BotPolicyNet::default_tactical(),
        };
        RwLock::new(Arc::new(initial))
    })
}

/// Return a clone of the process-wide bot policy network.
pub fn global_policy() -> Arc<BotPolicyNet> {
    global_policy_slot()
        .read()
        .expect("global bot policy lock poisoned")
        .clone()
}

/// Replace the process-wide bot policy network from a `KRBOT1` file path.
pub fn init_global_policy_from_path(path: impl AsRef<Path>) -> Result<(), String> {
    let net = BotPolicyNet::load_from_file(path)?;
    let mut guard = global_policy_slot()
        .write()
        .expect("global bot policy lock poisoned");
    *guard = Arc::new(net);
    Ok(())
}

/// Replace the process-wide bot policy network directly.
pub fn set_global_policy(net: Arc<BotPolicyNet>) {
    let mut guard = global_policy_slot()
        .write()
        .expect("global bot policy lock poisoned");
    *guard = net;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn krbot1_binary_roundtrip_is_byte_exact() {
        let net = BotPolicyNet::default_tactical();
        let bytes = net.to_bytes();
        assert_eq!(bytes.len(), KRBOT_FILE_BYTES);
        assert_eq!(&bytes[..8], &KRBOT_MAGIC);

        let loaded = BotPolicyNet::from_bytes(&bytes).expect("KRBOT1 decode failed");
        assert_eq!(net, loaded);
        assert_eq!(bytes, loaded.to_bytes());

        let tmp = std::env::temp_dir().join(format!(
            "krbot1_roundtrip_{}_{}.krbot",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        net.save_to_file(&tmp).expect("save_to_file failed");
        let from_file = BotPolicyNet::load_from_file(&tmp).expect("load_from_file failed");
        let _ = fs::remove_file(&tmp);
        assert_eq!(net, from_file);
    }

    #[test]
    fn cpu_inference_latency_under_50us() {
        let net = BotPolicyNet::default_tactical();
        let obs = BotObservation {
            has_enemy: true,
            enemy_los: true,
            enemy_yaw_err: 0.25,
            enemy_pitch_err: -0.05,
            ammo_ratio: 0.8,
            hp_ratio: 0.9,
            goal_dist: 30.0,
            strafe_phase: 1.2,
            ..Default::default()
        }
        .to_array();

        // Warmup
        let mut sink = 0.0f32;
        for _ in 0..200 {
            let out = net.forward(&obs);
            sink += out[0];
        }

        let iters = 10_000usize;
        let t0 = Instant::now();
        for _ in 0..iters {
            let out = net.forward(&obs);
            sink += out[0];
        }
        let elapsed = t0.elapsed();
        std::hint::black_box(sink);

        let avg_us = (elapsed.as_secs_f64() * 1_000_000.0) / (iters as f64);
        eprintln!("BotPolicyNet::forward measured latency: {avg_us:.2} us/bot ({iters} iters)");
        let budget_us = if cfg!(debug_assertions) {
            500.0
        } else {
            50.0
        };
        assert!(
            avg_us < budget_us,
            "expected average forward pass < {budget_us} us, got {avg_us:.2} us"
        );
    }

    #[test]
    fn demo_recorder_krdemo_roundtrip() {
        let tmp = std::env::temp_dir().join(format!(
            "krbot_demo_roundtrip_{}_{}.krdemo",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut obs1 = [0.0f32; OBS_DIM];
        let mut act1 = [0.0f32; ACT_DIM];
        for i in 0..OBS_DIM {
            obs1[i] = (i as f32) * 0.25 - 3.0;
        }
        for i in 0..ACT_DIM {
            act1[i] = (i as f32) * 0.1 - 0.5;
        }
        let mut obs2 = obs1;
        obs2[0] = 42.5;
        let mut act2 = act1;
        act2[4] = 1.0;

        {
            let mut rec = DemoRecorder::open_path(&tmp).expect("open_path failed");
            rec.record_frame(&obs1, &act1).expect("record frame 1");
            rec.record_frame(&obs2, &act2).expect("record frame 2");
            rec.flush().expect("flush failed");
            assert_eq!(rec.frames_written(), 2);
        }

        let meta = fs::metadata(&tmp).expect("stat failed");
        assert_eq!(meta.len() as usize, 8 + 2 * DEMO_FRAME_BYTES);
        assert_eq!(DEMO_FRAME_BYTES, 248);

        let frames = DemoRecorder::read_all_frames(&tmp).expect("read_all_frames failed");
        let _ = fs::remove_file(&tmp);
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].0, obs1);
        assert_eq!(frames[0].1, act1);
        assert_eq!(frames[1].0, obs2);
        assert_eq!(frames[1].1, act2);
    }
}
