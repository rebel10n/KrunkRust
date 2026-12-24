//! Canonical 48-element observation feature vector and normalization constants.
//!
//! Because `/home/dev/src/krunkbots/docs/feature_spec.md` did not exist on 2026-12-24,
//! the ordered feature list and normalization constants below match
//! `engine/kr-server/src/bot_nn.rs::BotObservation::to_array()` bit for bit so that
//! runtime observations and `.krdemo` recordings agree with the Python trainer.

/// Number of input features.
pub const OBS_DIM: usize = 48;
/// Number of output logits.
pub const ACT_DIM: usize = 14;

/// Ordered feature names matching index `0..48` of the observation vector.
pub const FEATURE_NAMES: [&str; OBS_DIM] = [
    "self_pos_x",
    "self_pos_y",
    "self_pos_z",
    "self_vel_x",
    "self_vel_y",
    "self_vel_z",
    "self_speed",
    "on_ground",
    "crouching",
    "slide_timer",
    "can_slide",
    "ammo_ratio",
    "hp_ratio",
    "reload_active",
    "yaw_sin",
    "yaw_cos",
    "pitch",
    "has_enemy",
    "enemy_rel_pos_x",
    "enemy_rel_pos_y",
    "enemy_rel_pos_z",
    "enemy_rel_vel_x",
    "enemy_rel_vel_y",
    "enemy_rel_vel_z",
    "enemy_dist",
    "enemy_los",
    "enemy_yaw_err",
    "enemy_pitch_err",
    "enemy_hp_ratio",
    "ray_0_fwd",
    "ray_1_fwd_right",
    "ray_2_right",
    "ray_3_back_right",
    "ray_4_back",
    "ray_5_back_left",
    "ray_6_left",
    "ray_7_fwd_left",
    "weapon_class",
    "weapon_range",
    "bhop_chain",
    "arc_clearance",
    "threat_yaw_err",
    "goal_dist",
    "goal_yaw_err_with_turn",
    "stuck_ratio",
    "behavior_code",
    "air_time",
    "strafe_phase_sin",
];

/// Ordered output names matching index `0..14` of the action vector.
pub const OUTPUT_NAMES: [&str; ACT_DIM] = [
    "move_z",
    "move_x",
    "jump",
    "crouch",
    "fire",
    "aim_dyaw",
    "aim_dpitch",
    "reload",
    "strafe_bias",
    "reserved_9",
    "reserved_10",
    "reserved_11",
    "reserved_12",
    "reserved_13",
];

// Normalization divisors matching `kr-server::bot_nn::BotObservation::to_array()`.
pub const POS_SCALE: f32 = 100.0;
pub const VEL_SCALE: f32 = 100.0;
pub const SPEED_SCALE: f32 = 120.0;
pub const SLIDE_TIMER_SCALE: f32 = 0.35;
pub const PITCH_SCALE: f32 = std::f32::consts::FRAC_PI_2;
pub const ENEMY_REL_POS_SCALE: f32 = 100.0;
pub const ENEMY_REL_VEL_SCALE: f32 = 50.0;
pub const ENEMY_DIST_SCALE: f32 = 100.0;
pub const ENEMY_YAW_ERR_SCALE: f32 = std::f32::consts::PI;
pub const ENEMY_PITCH_ERR_SCALE: f32 = std::f32::consts::FRAC_PI_2;
pub const WEAPON_CLASS_SCALE: f32 = 15.0;
pub const WEAPON_RANGE_SCALE: f32 = 200.0;
pub const BHOP_CHAIN_SCALE: f32 = 10.0;
pub const THREAT_YAW_ERR_SCALE: f32 = std::f32::consts::PI;
pub const GOAL_DIST_SCALE: f32 = 100.0;
pub const GOAL_YAW_ERR_SCALE: f32 = std::f32::consts::PI;
pub const NEXT_TURN_WEIGHT: f32 = 0.25;
pub const AIR_TIME_SCALE: f32 = 2.0;

/// Raw per-tick bot observation before normalization.
#[derive(Debug, Clone, Copy)]
pub struct BotFeatures {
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
    pub bhop_chain: f32,
    pub arc_clearance: f32,
    pub threat_yaw_err: f32,
    pub goal_dist: f32,
    pub goal_yaw_err: f32,
    pub next_turn_angle: f32,
    pub stuck_ratio: f32,
    pub behavior_code: f32,
    pub air_time: f32,
    pub strafe_phase: f32,
}

impl Default for BotFeatures {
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
            bhop_chain: 0.0,
            arc_clearance: 1.0,
            threat_yaw_err: 0.0,
            goal_dist: 0.0,
            goal_yaw_err: 0.0,
            next_turn_angle: 0.0,
            stuck_ratio: 0.0,
            behavior_code: 0.0,
            air_time: 0.0,
            strafe_phase: 0.0,
        }
    }
}

#[inline(always)]
fn clamp_finite(x: f32, min: f32, max: f32) -> f32 {
    if x.is_finite() {
        x.clamp(min, max)
    } else {
        0.0
    }
}

/// Build the normalized `[f32; OBS_DIM]` feature vector matching Python and `kr-server`.
#[inline]
pub fn build_feature_vector(f: &BotFeatures) -> [f32; OBS_DIM] {
    let mut o = [0.0f32; OBS_DIM];
    build_feature_vector_into(f, &mut o);
    o
}

/// Write the normalized feature vector directly into a caller-owned buffer.
#[inline]
pub fn build_feature_vector_into(f: &BotFeatures, o: &mut [f32; OBS_DIM]) {
    let (yaw_sin, yaw_cos) = if f.yaw.is_finite() {
        f.yaw.sin_cos()
    } else {
        (0.0, 1.0)
    };
    o[0] = clamp_finite(f.self_pos[0] / POS_SCALE, -5.0, 5.0);
    o[1] = clamp_finite(f.self_pos[1] / POS_SCALE, -5.0, 5.0);
    o[2] = clamp_finite(f.self_pos[2] / POS_SCALE, -5.0, 5.0);
    o[3] = clamp_finite(f.self_vel[0] / VEL_SCALE, -3.0, 3.0);
    o[4] = clamp_finite(f.self_vel[1] / VEL_SCALE, -3.0, 3.0);
    o[5] = clamp_finite(f.self_vel[2] / VEL_SCALE, -3.0, 3.0);
    o[6] = clamp_finite(f.self_speed / SPEED_SCALE, 0.0, 3.0);
    o[7] = if f.on_ground { 1.0 } else { 0.0 };
    o[8] = if f.crouching { 1.0 } else { 0.0 };
    o[9] = clamp_finite(f.slide_timer / SLIDE_TIMER_SCALE, 0.0, 1.0);
    o[10] = if f.can_slide { 1.0 } else { 0.0 };
    o[11] = clamp_finite(f.ammo_ratio, 0.0, 1.0);
    o[12] = clamp_finite(f.hp_ratio, 0.0, 1.0);
    o[13] = if f.reload_active { 1.0 } else { 0.0 };
    o[14] = yaw_sin;
    o[15] = yaw_cos;
    o[16] = clamp_finite(f.pitch / PITCH_SCALE, -1.0, 1.0);
    o[17] = if f.has_enemy { 1.0 } else { 0.0 };
    o[18] = clamp_finite(f.enemy_rel_pos[0] / ENEMY_REL_POS_SCALE, -3.0, 3.0);
    o[19] = clamp_finite(f.enemy_rel_pos[1] / ENEMY_REL_POS_SCALE, -3.0, 3.0);
    o[20] = clamp_finite(f.enemy_rel_pos[2] / ENEMY_REL_POS_SCALE, -3.0, 3.0);
    o[21] = clamp_finite(f.enemy_rel_vel[0] / ENEMY_REL_VEL_SCALE, -3.0, 3.0);
    o[22] = clamp_finite(f.enemy_rel_vel[1] / ENEMY_REL_VEL_SCALE, -3.0, 3.0);
    o[23] = clamp_finite(f.enemy_rel_vel[2] / ENEMY_REL_VEL_SCALE, -3.0, 3.0);
    o[24] = clamp_finite(f.enemy_dist / ENEMY_DIST_SCALE, 0.0, 3.0);
    o[25] = if f.enemy_los { 1.0 } else { 0.0 };
    o[26] = clamp_finite(f.enemy_yaw_err / ENEMY_YAW_ERR_SCALE, -1.0, 1.0);
    o[27] = clamp_finite(f.enemy_pitch_err / ENEMY_PITCH_ERR_SCALE, -1.0, 1.0);
    o[28] = clamp_finite(f.enemy_hp_ratio, 0.0, 1.0);
    for i in 0..8 {
        o[29 + i] = clamp_finite(f.rays_8[i], 0.0, 1.0);
    }
    o[37] = clamp_finite(f.weapon_class / WEAPON_CLASS_SCALE, 0.0, 1.0);
    o[38] = clamp_finite(f.weapon_range / WEAPON_RANGE_SCALE, 0.0, 2.0);
    o[39] = clamp_finite(f.bhop_chain / BHOP_CHAIN_SCALE, 0.0, 2.0);
    o[40] = clamp_finite(f.arc_clearance, 0.0, 1.0);
    o[41] = clamp_finite(f.threat_yaw_err / THREAT_YAW_ERR_SCALE, -1.0, 1.0);
    o[42] = clamp_finite(f.goal_dist / GOAL_DIST_SCALE, 0.0, 3.0);
    o[43] = clamp_finite(
        (f.goal_yaw_err + f.next_turn_angle * NEXT_TURN_WEIGHT) / GOAL_YAW_ERR_SCALE,
        -1.0,
        1.0,
    );
    o[44] = clamp_finite(f.stuck_ratio, 0.0, 1.0);
    o[45] = clamp_finite(f.behavior_code, 0.0, 1.0);
    o[46] = clamp_finite(f.air_time / AIR_TIME_SCALE, 0.0, 1.0);
    o[47] = if f.strafe_phase.is_finite() {
        f.strafe_phase.sin()
    } else {
        0.0
    };
}
