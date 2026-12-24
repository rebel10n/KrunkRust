//! Seeded human-likeness post-processing layer for policy actions.
//!
//! All variance is driven by [`SeededRng`] so runs are deterministic for a fixed seed.
//! Default parameters are conservative placeholders and are NOT yet fitted against
//! empirical human reference distributions from the Colab Training Seat.

use crate::policy::DecodedAction;

/// Deterministic `xorshift64*` PRNG for reproducible bot variance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeededRng {
    state: u64,
}

impl SeededRng {
    /// Create a generator from `seed` (zero is remapped to a non-zero split constant).
    pub fn new(seed: u64) -> Self {
        let state = if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        };
        Self { state }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform `f32` in `[0.0, 1.0)`.
    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        let v = self.next_u64() >> 40;
        (v as f32) / ((1u32 << 24) as f32)
    }

    /// Symmetric uniform `f32` in `[-1.0, 1.0)`.
    #[inline]
    pub fn next_signed(&mut self) -> f32 {
        self.next_f32() * 2.0 - 1.0
    }

    /// Lightweight clamped Gaussian approximation (Irwin-Hall, 4 uniform samples) in `[-2, 2]`.
    #[inline]
    pub fn next_normal_approx(&mut self) -> f32 {
        let sum = self.next_f32() + self.next_f32() + self.next_f32() + self.next_f32();
        (sum - 2.0) * 1.732_050_8
    }
}

/// Parameterized shifted log-normal human reaction latency configuration.
///
/// Each new target acquisition draws a fresh stochastic delay:
/// `delay_s = clamp(base_s + exp(log_mu + log_sigma * Z), min_s, max_s)`
/// Defaults give median ~215 ms, p10 ~186 ms, p90 ~258 ms, floor 150 ms (AC-02).
/// Never uses a constant delay.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReactionLatencyConfig {
    pub enabled: bool,
    pub base_s: f32,
    pub log_mu: f32,
    pub log_sigma: f32,
    pub min_s: f32,
    pub max_s: f32,
    pub reacquire_grace_s: f32,
}

impl Default for ReactionLatencyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            base_s: 0.130,
            log_mu: 0.085_f32.ln(),
            log_sigma: 0.32,
            min_s: 0.150,
            max_s: 0.420,
            reacquire_grace_s: 0.250,
        }
    }
}

impl ReactionLatencyConfig {
    /// Draw one deterministic seeded human reaction delay in seconds.
    pub fn sample_delay_s(&self, rng: &mut SeededRng) -> f32 {
        if !self.enabled {
            return 0.0;
        }
        let min_s = clamp_finite(self.min_s, 0.0, 2.0);
        let max_s = clamp_finite(self.max_s, min_s, 2.0);
        let base_s = clamp_finite(self.base_s, 0.0, max_s);
        let log_sigma = clamp_finite(self.log_sigma, 0.0, 1.5);
        // Box-Muller transform for a standard normal sample.
        let u1 = rng.next_f32().max(1e-7);
        let u2 = rng.next_f32();
        let z = ((-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos()).clamp(-3.0, 3.0);
        let exponent = clamp_finite(self.log_mu + log_sigma * z, -6.0, 2.0);
        clamp_finite(base_s + exponent.exp(), min_s, max_s)
    }
}

/// Per-bot mutable state for the target-acquisition reaction latency gate.
#[derive(Debug, Clone, Copy, Default)]
pub struct ReactionLatencyState {
    pub active_has_target: bool,
    pub last_target_id: Option<u32>,
    pub lost_target_elapsed_s: f32,
    pub reaction_remaining_s: f32,
    pub last_drawn_delay_s: f32,
    pub draws: u32,
}

impl ReactionLatencyState {
    /// Reset transient reaction timer state on death/respawn.
    pub fn reset_for_death(&mut self) {
        self.active_has_target = false;
        self.last_target_id = None;
        self.lost_target_elapsed_s = 0.0;
        self.reaction_remaining_s = 0.0;
    }

    /// Advance the reaction timer and return `true` only once the bot has reacted.
    pub fn update(
        &mut self,
        has_los_target: bool,
        target_id: Option<u32>,
        dt: f32,
        cfg: &ReactionLatencyConfig,
        rng: &mut SeededRng,
    ) -> bool {
        if !cfg.enabled {
            return has_los_target;
        }
        let dt = clamp_finite(dt, 0.0, 0.1);
        let grace = clamp_finite(cfg.reacquire_grace_s, 0.0, 2.0);
        if !has_los_target {
            if self.active_has_target {
                self.lost_target_elapsed_s = (self.lost_target_elapsed_s + dt).min(10.0);
                if self.lost_target_elapsed_s > grace {
                    self.active_has_target = false;
                    self.last_target_id = None;
                    self.reaction_remaining_s = 0.0;
                }
            }
            return false;
        }

        let switched = match (self.last_target_id, target_id) {
            (Some(prev), Some(curr)) => prev != curr,
            _ => false,
        };
        if !self.active_has_target || switched {
            let delay = cfg.sample_delay_s(rng);
            self.reaction_remaining_s = delay;
            self.last_drawn_delay_s = delay;
            self.draws = self.draws.saturating_add(1);
            self.active_has_target = true;
            self.last_target_id = target_id;
            self.lost_target_elapsed_s = 0.0;
            return self.reaction_remaining_s <= 0.0;
        }

        self.lost_target_elapsed_s = 0.0;
        if target_id.is_some() {
            self.last_target_id = target_id;
        }
        self.reaction_remaining_s = (self.reaction_remaining_s - dt).max(0.0);
        self.reaction_remaining_s <= 0.0
    }
}

/// Configuration for the human-likeness layer.
///
/// NOTE: Values below are untuned placeholder defaults pending empirical human reference
/// stats (ground-wait timing, miss rate, aim jitter, corner turn lag) from training logs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HumanizerConfig {
    /// Probability of delaying a hop attempt on a fresh landing.
    pub skip_bhop_prob: f32,
    /// Minimum ground-wait delay before jumping on a landing (seconds).
    pub jump_delay_min_s: f32,
    /// Maximum ground-wait delay before jumping on a landing (seconds).
    pub jump_delay_max_s: f32,
    /// Probability of skipping the crouch-slide while descending.
    pub forget_slide_prob: f32,
    /// Probability of a brief hesitation tick when initiating a shot or hop.
    pub hesitation_prob: f32,
    /// Standard deviation of yaw delta noise (normalized `[-1, 1]` action space).
    pub aim_yaw_jitter: f32,
    /// Standard deviation of pitch delta noise (normalized `[-1, 1]` action space).
    pub aim_pitch_jitter: f32,
    /// Damping applied to sharp corner turns to avoid frame-perfect snaps (`0..=1`).
    pub corner_turn_lag: f32,
    /// Minimum strafe magnitude preserved when switching sides while moving.
    pub strafe_speed_preserve_min: f32,
}

impl Default for HumanizerConfig {
    fn default() -> Self {
        Self {
            skip_bhop_prob: 0.08,
            jump_delay_min_s: 0.0,
            jump_delay_max_s: 0.06,
            forget_slide_prob: 0.12,
            hesitation_prob: 0.04,
            aim_yaw_jitter: 0.03,
            aim_pitch_jitter: 0.02,
            corner_turn_lag: 0.15,
            strafe_speed_preserve_min: 0.25,
        }
    }
}

/// Per-bot mutable state for the human-likeness layer.
#[derive(Debug, Clone, Copy)]
pub struct HumanizerState {
    pub rng: SeededRng,
    last_grounded: bool,
    ground_wait_elapsed_s: f32,
    ground_wait_target_s: f32,
    landing_rolled: bool,
    skip_this_landing: bool,
    forget_this_slide: bool,
    last_strafe_sign: f32,
}

impl HumanizerState {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: SeededRng::new(seed),
            last_grounded: false,
            ground_wait_elapsed_s: 0.0,
            ground_wait_target_s: 0.0,
            landing_rolled: false,
            skip_this_landing: false,
            forget_this_slide: false,
            last_strafe_sign: 1.0,
        }
    }

    /// Clear transient ground/landing/hesitation state on death or respawn
    /// without resetting the deterministic RNG stream.
    pub fn reset_for_death(&mut self) {
        self.last_grounded = false;
        self.ground_wait_elapsed_s = 0.0;
        self.ground_wait_target_s = 0.0;
        self.landing_rolled = false;
        self.skip_this_landing = false;
        self.forget_this_slide = false;
    }
}

/// Real game state constraints enforced unconditionally on the output decision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActionContext {
    pub alive: bool,
    pub on_ground: bool,
    pub did_jump: bool,
    pub can_slide: bool,
    pub vel_y: f32,
    pub has_los: bool,
    pub ammo_ratio: f32,
    pub horiz_speed: f32,
}

/// Final post-processed decision fed into `PlayerInputStep`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HumanizedDecision {
    pub move_z: f32,
    pub move_x: f32,
    pub jump: bool,
    pub crouch: bool,
    pub fire: bool,
    pub aim_dyaw: f32,
    pub aim_dpitch: f32,
    pub reload: bool,
    pub strafe_bias: f32,
    pub hesitated: bool,
}

#[inline(always)]
fn clamp_finite(x: f32, lo: f32, hi: f32) -> f32 {
    if x.is_finite() {
        x.clamp(lo, hi)
    } else {
        0.0
    }
}

/// Transform a raw policy proposal into a constrained, human-like decision.
///
/// Hard invariants enforced regardless of policy output or RNG:
/// - When `!ctx.alive`, all movement, jump, crouch, fire, and reload outputs are zero/false.
/// - `jump` is `true` ONLY when `ctx.on_ground && !ctx.did_jump && ctx.alive`.
/// - `fire` is `true` ONLY when `ctx.alive && ctx.has_los && ctx.ammo_ratio > 0.0`.
/// - `move_z`, `move_x`, `aim_dyaw`, `aim_dpitch`, and `strafe_bias` are guaranteed finite and clamped to `[-1, 1]`.
pub fn apply_humanizer(
    proposed: &DecodedAction,
    ctx: &ActionContext,
    cfg: &HumanizerConfig,
    state: &mut HumanizerState,
    dt: f32,
) -> HumanizedDecision {
    if !ctx.alive {
        state.last_grounded = false;
        state.landing_rolled = false;
        state.ground_wait_elapsed_s = 0.0;
        return HumanizedDecision {
            move_z: 0.0,
            move_x: 0.0,
            jump: false,
            crouch: false,
            fire: false,
            aim_dyaw: 0.0,
            aim_dpitch: 0.0,
            reload: false,
            strafe_bias: 0.0,
            hesitated: false,
        };
    }

    let dt = clamp_finite(dt, 0.0, 0.1);
    let landed = ctx.on_ground && !state.last_grounded;
    let mut hesitated = false;

    let skip_bhop_prob = clamp_finite(cfg.skip_bhop_prob, 0.0, 1.0);
    let forget_slide_prob = clamp_finite(cfg.forget_slide_prob, 0.0, 1.0);
    let hesitation_prob = clamp_finite(cfg.hesitation_prob, 0.0, 1.0);
    let delay_min_s = clamp_finite(cfg.jump_delay_min_s, 0.0, 5.0);
    let delay_max_s = clamp_finite(cfg.jump_delay_max_s, delay_min_s, 5.0);

    if ctx.on_ground {
        if landed || !state.landing_rolled {
            state.landing_rolled = true;
            state.ground_wait_elapsed_s = 0.0;
            let span = (delay_max_s - delay_min_s).max(0.0);
            state.ground_wait_target_s = delay_min_s + state.rng.next_f32() * span;
            state.skip_this_landing = state.rng.next_f32() < skip_bhop_prob;
            state.forget_this_slide = state.rng.next_f32() < forget_slide_prob;
        }
        // Clamp elapsed dwell time so multi-hour grounded bots never lose f32 precision.
        state.ground_wait_elapsed_s = (state.ground_wait_elapsed_s + dt).min(10.0);
    } else {
        state.landing_rolled = false;
        state.ground_wait_elapsed_s = 0.0;
    }

    // Jump gate: never emit jump while airborne or while `did_jump` has not cleared.
    // Fractional `skip_this_landing` only suppresses the fresh-landing bhop window (0.25 s)
    // so a missed hop roll does not permanently lock a grounded bot from jumping later.
    // `skip_bhop_prob >= 1.0` explicitly disables hopping on ground (e.g. Novice tier).
    let mut jump = false;
    if proposed.jump && ctx.on_ground && !ctx.did_jump {
        let skip_active = if skip_bhop_prob >= 1.0 {
            true
        } else {
            state.skip_this_landing && state.ground_wait_elapsed_s < 0.25
        };
        if skip_active || state.ground_wait_elapsed_s < state.ground_wait_target_s {
            hesitated = true;
        } else if state.rng.next_f32() < hesitation_prob {
            hesitated = true;
        } else {
            jump = true;
            state.landing_rolled = false;
            state.ground_wait_elapsed_s = 0.0;
        }
    }

    // Crouch-slide choice while descending (occasionally missed to feel human).
    let crouch = if jump {
        false
    } else if !ctx.on_ground && ctx.vel_y < 0.0 && ctx.can_slide {
        proposed.crouch && !state.forget_this_slide
    } else {
        proposed.crouch && ctx.on_ground
    };

    // Imperfect corner timing + aim jitter (guaranteed finite).
    let lag = 1.0 - clamp_finite(cfg.corner_turn_lag, 0.0, 0.9);
    let yaw_noise = state.rng.next_normal_approx() * clamp_finite(cfg.aim_yaw_jitter, 0.0, 1.0);
    let pitch_noise = state.rng.next_normal_approx() * clamp_finite(cfg.aim_pitch_jitter, 0.0, 1.0);
    let aim_dyaw = clamp_finite(clamp_finite(proposed.aim_dyaw, -1.0, 1.0) * lag + yaw_noise, -1.0, 1.0);
    let aim_dpitch = clamp_finite(clamp_finite(proposed.aim_dpitch, -1.0, 1.0) * lag + pitch_noise, -1.0, 1.0);

    // Speed-preserving strafe choice: avoid zeroing lateral input when already moving fast.
    let mut move_x = clamp_finite(proposed.move_x, -1.0, 1.0);
    let preserve_min = clamp_finite(cfg.strafe_speed_preserve_min, 0.0, 1.0);
    let horiz_speed = if ctx.horiz_speed.is_finite() { ctx.horiz_speed } else { 0.0 };
    if horiz_speed > 25.0 && move_x.abs() > 0.05 {
        let sign = move_x.signum();
        if move_x.abs() < preserve_min {
            move_x = sign * preserve_min;
        }
        state.last_strafe_sign = sign;
    } else if move_x.abs() > 0.2 {
        state.last_strafe_sign = move_x.signum();
    }

    let move_z = clamp_finite(proposed.move_z, -1.0, 1.0);
    let strafe_bias = clamp_finite(proposed.strafe_bias, -1.0, 1.0);

    // Fire gate: never shoot without LOS or ammo; allow rare hesitation.
    let has_ammo = ctx.ammo_ratio.is_finite() && ctx.ammo_ratio > 0.0;
    let fire = if proposed.fire && ctx.has_los && has_ammo {
        if state.rng.next_f32() < hesitation_prob {
            hesitated = true;
            false
        } else {
            true
        }
    } else {
        false
    };

    let reload = proposed.reload && ctx.ammo_ratio.is_finite() && ctx.ammo_ratio < 1.0;

    state.last_grounded = ctx.on_ground;

    HumanizedDecision {
        move_z,
        move_x,
        jump,
        crouch,
        fire,
        aim_dyaw,
        aim_dpitch,
        reload,
        strafe_bias,
        hesitated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::ACT_DIM;

    fn jump_proposal() -> DecodedAction {
        let mut raw = [0.0f32; ACT_DIM];
        raw[2] = 8.0;
        DecodedAction::from_raw(raw)
    }

    #[test]
    fn fractional_skip_bhop_does_not_permanently_lock_grounded_bot() {
        let ctx = ActionContext {
            alive: true,
            on_ground: true,
            did_jump: false,
            can_slide: true,
            vel_y: 0.0,
            has_los: false,
            ammo_ratio: 1.0,
            horiz_speed: 30.0,
        };
        let cfg = HumanizerConfig {
            skip_bhop_prob: 0.5,
            jump_delay_min_s: 0.0,
            jump_delay_max_s: 0.0,
            hesitation_prob: 0.0,
            ..HumanizerConfig::default()
        };
        let mut state = HumanizerState::new(42);
        // Advance past the fresh-landing 0.25 s window without leaving ground.
        state.landing_rolled = true;
        state.last_grounded = true;
        state.skip_this_landing = true;
        state.ground_wait_elapsed_s = 0.30;
        let out = apply_humanizer(&jump_proposal(), &ctx, &cfg, &mut state, 1.0 / 60.0);
        assert!(out.jump, "fractional skip_this_landing must expire after 0.25 s");
    }

    #[test]
    fn skip_bhop_prob_one_always_suppresses_jump() {
        let ctx = ActionContext {
            alive: true,
            on_ground: true,
            did_jump: false,
            can_slide: true,
            vel_y: 0.0,
            has_los: false,
            ammo_ratio: 1.0,
            horiz_speed: 30.0,
        };
        let cfg = HumanizerConfig {
            skip_bhop_prob: 1.0,
            hesitation_prob: 0.0,
            ..HumanizerConfig::default()
        };
        let mut state = HumanizerState::new(7);
        state.landing_rolled = true;
        state.last_grounded = true;
        state.skip_this_landing = true;
        state.ground_wait_elapsed_s = 5.0;
        let out = apply_humanizer(&jump_proposal(), &ctx, &cfg, &mut state, 1.0 / 60.0);
        assert!(!out.jump, "skip_bhop_prob=1.0 must keep jump suppressed");
    }

    #[test]
    fn nan_humanizer_config_never_produces_non_finite_output() {
        let ctx = ActionContext {
            alive: true,
            on_ground: true,
            did_jump: false,
            can_slide: true,
            vel_y: 0.0,
            has_los: true,
            ammo_ratio: 1.0,
            horiz_speed: 50.0,
        };
        let cfg = HumanizerConfig {
            skip_bhop_prob: f32::NAN,
            jump_delay_min_s: f32::NAN,
            jump_delay_max_s: f32::NAN,
            forget_slide_prob: f32::NAN,
            hesitation_prob: f32::NAN,
            aim_yaw_jitter: f32::NAN,
            aim_pitch_jitter: f32::NAN,
            corner_turn_lag: f32::NAN,
            strafe_speed_preserve_min: f32::NAN,
        };
        let mut state = HumanizerState::new(99);
        let out = apply_humanizer(&jump_proposal(), &ctx, &cfg, &mut state, f32::NAN);
        assert!(out.move_x.is_finite());
        assert!(out.move_z.is_finite());
        assert!(out.aim_dyaw.is_finite());
        assert!(out.aim_dpitch.is_finite());
        assert!(out.strafe_bias.is_finite());
    }

    #[test]
    fn reaction_latency_is_stochastic_and_above_human_floor() {
        let cfg = ReactionLatencyConfig::default();
        let mut rng = SeededRng::new(20261224);
        let mut samples = Vec::with_capacity(500);
        for _ in 0..500 {
            let d = cfg.sample_delay_s(&mut rng);
            assert!(d.is_finite());
            assert!(d >= cfg.min_s && d <= cfg.max_s);
            samples.push(d);
        }
        samples.sort_by(|a, b| a.total_cmp(b));
        let median = samples[samples.len() / 2];
        assert!(median >= 0.150, "median {median} below AC-02 150 ms floor");
        let mean = samples.iter().sum::<f32>() / samples.len() as f32;
        let var = samples.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / samples.len() as f32;
        let std = var.sqrt();
        assert!(std >= 0.010, "reaction delay looks constant (std={std})");
    }

    #[test]
    fn reaction_state_blocks_fire_until_delay_elapses_and_respects_grace() {
        let cfg = ReactionLatencyConfig::default();
        let mut rng = SeededRng::new(77);
        let mut st = ReactionLatencyState::default();
        let dt = 1.0 / 30.0;
        assert!(!st.update(true, Some(10), dt, &cfg, &mut rng));
        assert!(st.last_drawn_delay_s >= 0.150);
        for _ in 0..20 {
            st.update(true, Some(10), dt, &cfg, &mut rng);
        }
        assert!(st.update(true, Some(10), dt, &cfg, &mut rng));
        // Brief occlusion under reacquire_grace_s must not re-trigger delay.
        assert!(!st.update(false, None, 0.10, &cfg, &mut rng));
        assert!(st.update(true, Some(10), dt, &cfg, &mut rng));
        // Long occlusion past grace must draw a new delay.
        let prev_draws = st.draws;
        for _ in 0..10 {
            st.update(false, None, 0.05, &cfg, &mut rng);
        }
        assert!(!st.update(true, Some(10), dt, &cfg, &mut rng));
        assert_eq!(st.draws, prev_draws + 1);
    }
}
