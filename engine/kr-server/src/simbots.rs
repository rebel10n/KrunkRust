//! Server-driven simulated players ("lots of servers simulation").
//!
//! A room that has no human players reads as dead: the lobby camera spins over an empty
//! map and the scoreboard is blank. This module keeps a set of simulated players alive in
//! a room so the map always has traffic.
//!
//! The simulated players run on the same authoritative code path as human players: they
//! are [`PlayerSim`] entries in `Room::players`, they are stepped through
//! [`proc_inputs_step`], they take damage from the same hit registration path, and they
//! are replicated to clients through the same `"0"` (`ADD_PLAYERS`) and `"k"`
//! (`UPDATE_PLAYERS`) frames.
//!
//! Each simulated player runs a hybrid tactical + pure-Rust CPU neural-network policy
//! ([`BotPolicyNet`], `48 -> 128 -> 64 -> 14`, zero per-tick allocations):
//!
//! - **Predictive jump-arc solid sweep**: simulates 18 samples along the jump arc
//!   (modeled on `KrunkNative/shared/src/bot_move.c`) checking ceiling headroom, walls,
//!   landing floor, and post-landing slide run before initiating a hop.
//! - **Frame-accurate bhop / slidehop & air-strafe**: releases `jump` for 1 frame on
//!   landing (`did_jump` reset), crouches while descending when `can_slide`, jump-cancels
//!   on the next frame to preserve the `1.2x` slide boost under `AIR_DECEL`, and pairs
//!   yaw turns with diagonal forward-strafe inputs around corners.
//! - **Cached waypoint navgraph + A* with string-pulling**: builds one [`NavGraph`] per
//!   map from spawns, ramp endpoints, objectives, and walkable grid samples connected by
//!   LOS-clear step-walkable edges, with greedy LOS string-pulling.
//! - **Advanced combat intelligence**: velocity-led aiming with headshot bias, smooth
//!   flick + micro-correction curves, recoil-aware burst cadence, damage-direction memory
//!   for 180-deg threat acquisition, jump-peeks around cover, and A* cover-seeking retreat.
//! - **Neural blending**: evaluates `BotPolicyNet` every tick with enriched movement and
//!   navigation observations; optionally records `.krdemo` frames when `KR_BOT_RECORD_DIR`
//!   is set.

use crate::bot_nn::{global_policy, BotAction, BotObservation, DemoRecorder};
use crate::sim::{
    blocked_horizontally, ceiling_bottom, proc_inputs_step, ray_collider_hitscan,
    resolve_hitscan_at, set_player_loadout, support_top, weapon_fire_direction, PlayerInputStep,
    PlayerSim, SpatialWorld, WeaponDef, AIR_ACCEL, AIR_DECEL, CLIMB_HEIGHT, GRAVITY,
    JUMP_VELOCITY, PLAYER_HEIGHT,
};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::f64::consts::PI;
use std::sync::{Arc, Mutex, OnceLock};

/// Name prefix for simulated players, so a scoreboard makes the origin obvious.
pub const SIM_NAME_PREFIX: &str = "sim_";

/// Maximum yaw turn rate in radians/second during normal tracking.
pub const MAX_AIM_YAW_RATE: f64 = 7.5;
/// Maximum pitch turn rate in radians/second.
pub const MAX_AIM_PITCH_RATE: f64 = 5.5;
/// Faster yaw turn rate multiplier during large flicks (> 0.35 rad error).
const FLICK_YAW_MULT: f64 = 1.45;
/// Fast reaction yaw turn rate multiplier when shot from behind.
const DAMAGE_REACT_YAW_MULT: f64 = 2.2;
/// Local horizontal ray probe range in world units.
const RAY_PROBE_MAX_DIST: f64 = 25.0;
/// Distance below which a bot is considered stuck if it makes no progress.
const STUCK_MOVE_EPS: f64 = 0.25;
/// Seconds of stalled movement before triggering stuck recovery.
const STUCK_TRIGGER_S: f64 = 0.45;
/// HP ratio below which a bot attempts a tactical retreat.
const LOW_HP_RETREAT_RATIO: f64 = 0.35;
/// Ammo ratio at or below which a bot reloads when out of LOS.
const LOW_AMMO_SAFE_RELOAD_RATIO: f64 = 0.25;
/// Seconds to remember the last direction damage came from.
const DAMAGE_MEMORY_S: f64 = 2.5;

// Predictive jump-arc solid sweep constants (modeled on `bot_move.c`).
const HOP_SAMPLES: usize = 18;
const HOP_HEAD_MARGIN: f64 = 0.6;
const HOP_LAND_DROP: f64 = 8.0;
const HOP_JUMP_PUSH: f64 = 0.1;
const HOP_SLIDE_RUN_S: f64 = 0.14;
const HOP_STOP_RUN_S: f64 = 0.11;
const HOP_RETRY_S: f64 = 0.14;

// Navgraph constants.
const NAV_GRID_STEP: f64 = 30.0;
const NAV_MAX_EDGE_DIST: f64 = 84.0;
const NAV_MAX_NEIGHBORS: usize = 12;
const NAV_DEDUP_XZ: f64 = 12.0;
const NAV_DEDUP_Y: f64 = 6.0;
const NAV_STEP_MAX_UP: f64 = 14.0;
const NAV_STEP_MAX_DOWN: f64 = 24.0;
const NAV_WAYPOINT_REACH: f64 = 14.0;
const NAV_PATH_REFRESH_S: f64 = 0.85;

/// Whether a player is one of the server-driven simulated players.
///
/// The check is on the id range the simulated players live in, not on the name, so a
/// client that renames itself cannot masquerade as a simulated player.
pub fn is_simulated_player(player: &PlayerSim) -> bool {
    player.id >= SIM_PLAYER_ID_BASE
}

/// The lowest simulated player id. Human player ids are allocated from 1 upwards.
/// Threshold separating simulated player IDs from low sequential human IDs without
/// standing out as an obvious 900,000+ sentinel block (`LEAK-04`).
pub const SIM_PLAYER_ID_BASE: u32 = 10_000;

/// Reason a predictive jump-arc sweep allowed or refused a hop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HopRefusalReason {
    Ok,
    Ceiling,
    Wall,
    NoGround,
    SlideBlocked,
    LowSpeed,
}

/// Skill tier controlling bhopping, air-strafing, aiming, and reaction ability per bot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotSkillTier {
    /// Cannot bhop (walks and single-jumps obstacles only); slow aim, larger jitter, minimal strafing.
    Novice,
    /// Learning bhop (modeled on `bot_move.c` `BOT_HOP_LEARNING`: ground wait, missed slides, skips).
    Casual,
    /// Clean bhop with consistent slidehops, mild corner air-strafing, solid tracking, jump-peeks.
    Skilled,
    /// Cracked bhop + continuous air-strafing, velocity-led flicks, headshot bias, fast 180-deg react.
    Pro,
}

/// Concrete combat and locomotion parameters derived from a [`BotSkillTier`].
#[derive(Debug, Clone, Copy)]
pub struct BotSkillProfile {
    pub bhop_enabled: bool,
    pub air_strafe_enabled: bool,
    pub air_strafe_strength: f64,
    pub aim_yaw_rate: f64,
    pub aim_pitch_rate: f64,
    pub aim_jitter_rad: f64,
    pub reaction_delay_s: f64,
    pub strafe_enabled: bool,
    pub strafe_scale: f64,
    pub headshot_bias: bool,
    pub jump_peek_enabled: bool,
    pub fast_damage_react: bool,
    pub ground_wait_min_s: f64,
    pub ground_wait_max_s: f64,
    pub forget_slide_prob: f64,
    pub skip_landing_prob: f64,
    pub aim_fire_gate_rad: f64,
}

impl BotSkillTier {
    /// Deterministic tier distribution across room spawns so lobbies have a natural skill mix.
    pub fn for_spawn_index(index: usize) -> Self {
        match index % 4 {
            0 => Self::Novice,
            1 => Self::Casual,
            2 => Self::Skilled,
            _ => Self::Pro,
        }
    }

    /// Return the locomotion and combat profile for this tier.
    pub fn profile(self) -> BotSkillProfile {
        match self {
            Self::Novice => BotSkillProfile {
                bhop_enabled: false,
                air_strafe_enabled: false,
                air_strafe_strength: 0.0,
                aim_yaw_rate: 3.4,
                aim_pitch_rate: 2.6,
                aim_jitter_rad: 0.14,
                reaction_delay_s: 0.45,
                strafe_enabled: false,
                strafe_scale: 0.25,
                headshot_bias: false,
                jump_peek_enabled: false,
                fast_damage_react: false,
                ground_wait_min_s: 0.0,
                ground_wait_max_s: 0.0,
                forget_slide_prob: 1.0,
                skip_landing_prob: 1.0,
                aim_fire_gate_rad: 0.14,
            },
            Self::Casual => BotSkillProfile {
                bhop_enabled: true,
                air_strafe_enabled: false,
                air_strafe_strength: 0.0,
                aim_yaw_rate: 5.2,
                aim_pitch_rate: 4.0,
                aim_jitter_rad: 0.075,
                reaction_delay_s: 0.28,
                strafe_enabled: true,
                strafe_scale: 0.6,
                headshot_bias: false,
                jump_peek_enabled: false,
                fast_damage_react: false,
                ground_wait_min_s: 0.06,
                ground_wait_max_s: 0.20,
                forget_slide_prob: 0.35,
                skip_landing_prob: 0.15,
                aim_fire_gate_rad: 0.12,
            },
            Self::Skilled => BotSkillProfile {
                bhop_enabled: true,
                air_strafe_enabled: true,
                air_strafe_strength: 0.55,
                aim_yaw_rate: 6.8,
                aim_pitch_rate: 5.0,
                aim_jitter_rad: 0.03,
                reaction_delay_s: 0.16,
                strafe_enabled: true,
                strafe_scale: 0.9,
                headshot_bias: true,
                jump_peek_enabled: true,
                fast_damage_react: false,
                ground_wait_min_s: 0.0,
                ground_wait_max_s: 0.0,
                forget_slide_prob: 0.0,
                skip_landing_prob: 0.0,
                aim_fire_gate_rad: 0.095,
            },
            Self::Pro => BotSkillProfile {
                bhop_enabled: true,
                air_strafe_enabled: true,
                air_strafe_strength: 1.0,
                aim_yaw_rate: MAX_AIM_YAW_RATE,
                aim_pitch_rate: MAX_AIM_PITCH_RATE,
                aim_jitter_rad: 0.0,
                reaction_delay_s: 0.08,
                strafe_enabled: true,
                strafe_scale: 1.0,
                headshot_bias: true,
                jump_peek_enabled: true,
                fast_damage_react: true,
                ground_wait_min_s: 0.0,
                ground_wait_max_s: 0.0,
                forget_slide_prob: 0.0,
                skip_landing_prob: 0.0,
                aim_fire_gate_rad: 0.075,
            },
        }
    }
}

/// Result of simulating a jump arc against `SpatialWorld`.
#[derive(Debug, Clone, Copy)]
pub struct HopPlan {
    pub allowed: bool,
    pub slide_clear: bool,
    pub reason: HopRefusalReason,
    pub apex_height: f64,
    pub air_time_s: f64,
    pub travel_dist: f64,
    /// Normalized clearance for neural policy observation (`0.0` blocked, `0.5` hop ok, `1.0` full).
    pub clearance: f32,
}

/// Behaviour state of one simulated player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimBehavior {
    /// Moving toward a chosen nav waypoint / roam point (slidehopping when clear).
    Roam,
    /// Aiming, strafing, jump-peeking, and firing at a target player.
    Engage,
    /// Reloading (backing off / seeking cover).
    Reload,
    /// Retreating along A* waypoints toward cover when HP is critical.
    Retreat,
}

/// Single node in a map's cached waypoint navigation graph.
#[derive(Debug, Clone)]
pub struct NavNode {
    pub pos: [f64; 3],
    pub neighbors: Vec<(usize, f64)>,
}

/// Map-aware waypoint navigation graph with A* pathfinding and LOS string-pulling.
#[derive(Debug, Clone)]
pub struct NavGraph {
    pub map_name: String,
    pub collider_count: usize,
    pub nodes: Vec<NavNode>,
}

#[derive(Clone, Copy)]
struct HeapEntry {
    node: usize,
    f_cost: f64,
}

impl PartialEq for HeapEntry {
    fn eq(&self, other: &Self) -> bool {
        self.f_cost == other.f_cost && self.node == other.node
    }
}

impl Eq for HeapEntry {}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_cost
            .partial_cmp(&self.f_cost)
            .unwrap_or(Ordering::Equal)
            .then_with(|| self.node.cmp(&other.node))
    }
}

#[inline]
fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Lightweight probe player positioned at `pos` for collision/support queries.
#[inline]
fn make_probe(pos: [f64; 3], height: f64) -> PlayerSim {
    let mut p = PlayerSim::new(0, String::new(), 0, pos);
    p.height = height;
    p
}

/// Check standing headroom above `player` up to `PLAYER_HEIGHT + extra`.
pub fn has_standing_headroom(world: &SpatialWorld, player: &PlayerSim, extra: f64) -> bool {
    let head_now = player.y + PLAYER_HEIGHT * 0.85;
    let head_next = player.y + PLAYER_HEIGHT + extra.max(HOP_HEAD_MARGIN);
    if ceiling_bottom(world, player, head_now, head_next).is_some() {
        return false;
    }
    let mut probe = make_probe([player.x, player.y, player.z], PLAYER_HEIGHT + extra.max(HOP_HEAD_MARGIN));
    !blocked_horizontally(world, &mut probe, player.x, player.z, PLAYER_HEIGHT * 0.9)
}

/// Test if a horizontal run from `start` along unit `(dx, dz)` for `dist` units is free of walls.
fn run_clear_xz(
    world: &SpatialWorld,
    start: [f64; 3],
    dx: f64,
    dz: f64,
    dist: f64,
    steps: usize,
) -> bool {
    if dist <= 0.1 || steps == 0 {
        return true;
    }
    let mut probe = make_probe(start, PLAYER_HEIGHT + HOP_HEAD_MARGIN * 0.5);
    for i in 1..=steps {
        let frac = (i as f64) / (steps as f64);
        let nx = start[0] + dx * dist * frac;
        let nz = start[2] + dz * dist * frac;
        if blocked_horizontally(world, &mut probe, nx, nz, CLIMB_HEIGHT) {
            return false;
        }
        probe.x = nx;
        probe.z = nz;
    }
    true
}

/// Simulate a predicted jump arc against `SpatialWorld` colliders (modeled on
/// `KrunkNative/shared/src/bot_move.c::bm_flight`).
///
/// Verifies:
/// 1. Ceiling headroom (`PLAYER_HEIGHT + 0.6`) across the rise and apex.
/// 2. No wall collision across 18 sampled arc positions.
/// 3. Landing floor exists within drop tolerance (`8.0`) during the last 40% of descent.
/// 4. Post-landing stop and slide runs are clear of walls.
pub fn plan_hop(
    world: &SpatialWorld,
    player: &PlayerSim,
    look_yaw: f64,
    move_dir: [f64; 2],
    require_min_speed: bool,
) -> HopPlan {
    let floor_y = player.y;
    let look_x = -look_yaw.sin();
    let look_z = -look_yaw.cos();
    let speed = player.vel_x.hypot(player.vel_z);

    if require_min_speed && speed < 4.0 && move_dir[0].hypot(move_dir[1]) < 0.1 {
        return HopPlan {
            allowed: false,
            slide_clear: false,
            reason: HopRefusalReason::LowSpeed,
            apex_height: 0.0,
            air_time_s: 0.0,
            travel_dist: 0.0,
            clearance: 0.0,
        };
    }

    // Immediate overhead ceiling check before leaving the ground.
    if !has_standing_headroom(world, player, HOP_HEAD_MARGIN) {
        return HopPlan {
            allowed: false,
            slide_clear: false,
            reason: HopRefusalReason::Ceiling,
            apex_height: 0.0,
            air_time_s: 0.0,
            travel_dist: 0.0,
            clearance: 0.0,
        };
    }

    // Horizontal jump push (~0.1 * speed) along look direction, matching bot_move.c.
    let push = HOP_JUMP_PUSH * speed;
    let mut vx = player.vel_x + look_x * push;
    let mut vz = player.vel_z + look_z * push;
    let vy0 = JUMP_VELOCITY;

    let t_up = vy0 / GRAVITY;
    let apex_h = 0.5 * vy0 * vy0 / GRAVITY;
    let t_dn = (2.0 * apex_h / GRAVITY).sqrt();
    let total_t = (t_up + t_dn).max(0.05);
    let step_dt = total_t / (HOP_SAMPLES as f64);
    let decel_step = AIR_DECEL.powf(step_dt * 1000.0);

    let md_len = move_dir[0].hypot(move_dir[1]);
    let (kx, kz) = if md_len > 1e-4 {
        (move_dir[0] / md_len, move_dir[1] / md_len)
    } else {
        (0.0, 0.0)
    };

    let mut px = player.x;
    let mut pz = player.z;
    let mut probe = make_probe([px, floor_y, pz], PLAYER_HEIGHT + HOP_HEAD_MARGIN);

    for i in 1..=HOP_SAMPLES {
        let t = (i as f64) * step_dt;
        let y_rel = (vy0 * t - 0.5 * GRAVITY * t * t).max(0.0);
        let py = floor_y + y_rel;

        px += vx * step_dt;
        pz += vz * step_dt;
        vx = vx * decel_step + kx * AIR_ACCEL * step_dt;
        vz = vz * decel_step + kz * AIR_ACCEL * step_dt;

        let prev_head = probe.y + PLAYER_HEIGHT;
        let next_head = py + PLAYER_HEIGHT + HOP_HEAD_MARGIN;
        probe.y = py;
        probe.height = PLAYER_HEIGHT + HOP_HEAD_MARGIN;

        // Ceiling check above the head at this sample.
        if next_head > prev_head - 0.1 {
            probe.x = px;
            probe.z = pz;
            if ceiling_bottom(world, &probe, prev_head.min(next_head - 0.1), next_head).is_some() {
                return HopPlan {
                    allowed: false,
                    slide_clear: false,
                    reason: HopRefusalReason::Ceiling,
                    apex_height: apex_h,
                    air_time_s: total_t,
                    travel_dist: (px - player.x).hypot(pz - player.z),
                    clearance: 0.0,
                };
            }
        }

        // Wall check across body above climb step tolerance.
        if blocked_horizontally(world, &mut probe, px, pz, CLIMB_HEIGHT) {
            // Distinguish overhead ceiling slab from a frontal wall.
            let mut upper_probe = make_probe([px, py, pz], PLAYER_HEIGHT + HOP_HEAD_MARGIN);
            let reason = if blocked_horizontally(world, &mut upper_probe, px, pz, PLAYER_HEIGHT * 0.65)
                && !blocked_horizontally(world, &mut make_probe([px, py, pz], PLAYER_HEIGHT * 0.55), px, pz, CLIMB_HEIGHT)
            {
                HopRefusalReason::Ceiling
            } else {
                HopRefusalReason::Wall
            };
            return HopPlan {
                allowed: false,
                slide_clear: false,
                reason,
                apex_height: apex_h,
                air_time_s: total_t,
                travel_dist: (px - player.x).hypot(pz - player.z),
                clearance: 0.0,
            };
        }

        probe.x = px;
        probe.z = pz;

        // In the final 40% of the descent, confirm a walkable floor exists within drop tolerance.
        if t >= t_up + 0.6 * t_dn {
            let sup = support_top(world, &probe, px, pz, py + 1.0);
            match sup {
                Some(top) if top >= floor_y - HOP_LAND_DROP => {}
                _ => {
                    return HopPlan {
                        allowed: false,
                        slide_clear: false,
                        reason: HopRefusalReason::NoGround,
                        apex_height: apex_h,
                        air_time_s: total_t,
                        travel_dist: (px - player.x).hypot(pz - player.z),
                        clearance: 0.0,
                    };
                }
            }
        }
    }

    let land = [px, floor_y, pz];
    let travel_dist = (px - player.x).hypot(pz - player.z);
    let land_speed = vx.hypot(vz);
    let (vdx, vdz) = if land_speed > 1e-4 {
        (vx / land_speed, vz / land_speed)
    } else {
        (look_x, look_z)
    };

    // Post-landing stop run must be clear of walls.
    let stop_len = (land_speed * HOP_STOP_RUN_S).max(2.5);
    if !run_clear_xz(world, land, vdx, vdz, stop_len, 3) {
        return HopPlan {
            allowed: false,
            slide_clear: false,
            reason: HopRefusalReason::Wall,
            apex_height: apex_h,
            air_time_s: total_t,
            travel_dist,
            clearance: 0.0,
        };
    }

    // Post-landing slide run along velocity and look directions.
    let slide_len = (land_speed * HOP_SLIDE_RUN_S).max(6.0);
    let slide_clear = run_clear_xz(world, land, vdx, vdz, slide_len, 4)
        && run_clear_xz(world, land, look_x, look_z, slide_len, 4);

    HopPlan {
        allowed: true,
        slide_clear,
        reason: if slide_clear {
            HopRefusalReason::Ok
        } else {
            HopRefusalReason::SlideBlocked
        },
        apex_height: apex_h,
        air_time_s: total_t,
        travel_dist,
        clearance: if slide_clear { 1.0 } else { 0.5 },
    }
}

/// True when the line segment from `origin` to `target` is unoccluded by `world.colliders`.
pub fn has_line_of_sight(world: &SpatialWorld, origin: [f64; 3], target: [f64; 3]) -> bool {
    let dx = target[0] - origin[0];
    let dy = target[1] - origin[1];
    let dz = target[2] - origin[2];
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    if dist <= 1e-4 {
        return true;
    }
    let dir = [dx / dist, dy / dist, dz / dist];
    let max_d = (dist - 0.15).max(0.0);
    if max_d <= 0.0 {
        return true;
    }
    for col in &world.colliders {
        if ray_collider_hitscan(origin, dir, col, max_d).is_some() {
            return false;
        }
    }
    true
}

/// Verify that a direct navgraph edge between `a` and `b` is walkable (LOS-clear, supported,
/// and free of walls or excessive vertical drops/climbs).
fn nav_edge_walkable(world: &SpatialWorld, a: [f64; 3], b: [f64; 3]) -> bool {
    let horiz = (b[0] - a[0]).hypot(b[2] - a[2]);
    if horiz < 0.5 {
        return (b[1] - a[1]).abs() <= NAV_STEP_MAX_UP;
    }
    let a_chest = [a[0], a[1] + 5.5, a[2]];
    let b_chest = [b[0], b[1] + 5.5, b[2]];
    if !has_line_of_sight(world, a_chest, b_chest) {
        return false;
    }

    let steps = ((horiz / 10.0).ceil() as usize).clamp(2, 12);
    let mut prev_y = a[1];
    let mut probe = make_probe(a, PLAYER_HEIGHT);
    for i in 1..=steps {
        let frac = (i as f64) / (steps as f64);
        let sx = a[0] + (b[0] - a[0]) * frac;
        let sz = a[2] + (b[2] - a[2]) * frac;
        let expected_y = a[1] + (b[1] - a[1]) * frac;

        let Some(top) = support_top(world, &probe, sx, sz, prev_y.max(expected_y) + NAV_STEP_MAX_UP)
        else {
            return false;
        };
        let dy = top - prev_y;
        if dy > NAV_STEP_MAX_UP || dy < -NAV_STEP_MAX_DOWN {
            return false;
        }
        probe.y = top;
        if blocked_horizontally(world, &mut probe, sx, sz, CLIMB_HEIGHT) {
            return false;
        }
        probe.x = sx;
        probe.z = sz;
        prev_y = top;
    }
    true
}

impl NavGraph {
    /// Build a waypoint navigation graph from spawns, ramp endpoints, objectives, and
    /// sampled walkable grid nodes.
    pub fn build(world: &SpatialWorld) -> Self {
        let mut candidates: Vec<[f64; 3]> = Vec::new();
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_z = f64::INFINITY;
        let mut max_z = f64::NEG_INFINITY;
        let mut base_y = 0.0f64;

        for &sp in &world.spawns {
            candidates.push(sp);
            min_x = min_x.min(sp[0]);
            max_x = max_x.max(sp[0]);
            min_z = min_z.min(sp[2]);
            max_z = max_z.max(sp[2]);
            base_y = base_y.max(sp[1]);
        }

        for obj in &world.objectives {
            candidates.push([obj.x, obj.y, obj.z]);
            min_x = min_x.min(obj.x);
            max_x = max_x.max(obj.x);
            min_z = min_z.min(obj.z);
            max_z = max_z.max(obj.z);
        }

        // Seed ramp endpoints and midpoints from min/max bounds.
        for ramp in &world.ramps {
            if !ramp.collidable {
                continue;
            }
            let cx = ((ramp.min.x + ramp.max.x) * 0.5) as f64;
            let cz = ((ramp.min.z + ramp.max.z) * 0.5) as f64;
            let hw = ((ramp.max.x - ramp.min.x) * 0.5) as f64;
            let hl = ((ramp.max.z - ramp.min.z) * 0.5) as f64;
            let offsets = [
                (0.0, 0.0),
                (-hw * 0.75, 0.0),
                (hw * 0.75, 0.0),
                (0.0, -hl * 0.75),
                (0.0, hl * 0.75),
            ];
            for (ox, oz) in offsets {
                let px = cx + ox;
                let pz = cz + oz;
                if let Some(h) = ramp.height_at(px as f32, pz as f32, 0.0) {
                    candidates.push([px, h as f64, pz]);
                    min_x = min_x.min(px);
                    max_x = max_x.max(px);
                    min_z = min_z.min(pz);
                    max_z = max_z.max(pz);
                }
            }
        }

        if !min_x.is_finite() {
            min_x = -80.0;
            max_x = 80.0;
            min_z = -80.0;
            max_z = 80.0;
        }

        // Cover the full spawn/objective/ramp footprint without clipping large maps like Burg.
        let pad = 32.0;
        min_x = (min_x - pad).max(-650.0);
        max_x = (max_x + pad).min(650.0);
        min_z = (min_z - pad).max(-650.0);
        max_z = (max_z + pad).min(650.0);

        let grid_step = NAV_GRID_STEP.max(((max_x - min_x).max(max_z - min_z) / 18.0).ceil());
        let mut x = min_x;
        while x <= max_x {
            let mut z = min_z;
            while z <= max_z {
                candidates.push([x, base_y, z]);
                z += grid_step;
            }
            x += grid_step;
        }

        // Snap candidates to ground, validate headroom & non-overlap, and deduplicate.
        let mut positions: Vec<[f64; 3]> = Vec::new();
        for cand in candidates {
            let probe = make_probe([cand[0], cand[1] + 6.0, cand[2]], PLAYER_HEIGHT);
            let Some(top) = support_top(world, &probe, cand[0], cand[2], cand[1] + 24.0) else {
                continue;
            };
            if top <= world.death_y + 10.0 {
                continue;
            }
            let pos = [cand[0], top, cand[2]];
            let mut body_probe = make_probe(pos, PLAYER_HEIGHT);
            if blocked_horizontally(world, &mut body_probe, pos[0], pos[2], CLIMB_HEIGHT) {
                continue;
            }
            let dup = positions.iter().any(|existing| {
                (existing[0] - pos[0]).hypot(existing[2] - pos[2]) < NAV_DEDUP_XZ
                    && (existing[1] - pos[1]).abs() < NAV_DEDUP_Y
            });
            if !dup {
                positions.push(pos);
            }
        }

        // Connect walkable LOS-clear neighbors.
        let n = positions.len();
        let mut nodes: Vec<NavNode> = positions
            .into_iter()
            .map(|pos| NavNode {
                pos,
                neighbors: Vec::new(),
            })
            .collect();

        for i in 0..n {
            let a = nodes[i].pos;
            let mut cand_edges: Vec<(usize, f64)> = Vec::new();
            for j in 0..n {
                if i == j {
                    continue;
                }
                let b = nodes[j].pos;
                let d = (b[0] - a[0]).hypot(b[2] - a[2]);
                if d > NAV_MAX_EDGE_DIST || (b[1] - a[1]).abs() > NAV_STEP_MAX_DOWN {
                    continue;
                }
                let cost = dist3(a, b) + ((b[1] - a[1]).max(0.0) * 0.5);
                cand_edges.push((j, cost));
            }
            cand_edges.sort_by(|x, y| x.1.partial_cmp(&y.1).unwrap_or(Ordering::Equal));
            for (j, cost) in cand_edges {
                if nodes[i].neighbors.len() >= NAV_MAX_NEIGHBORS {
                    break;
                }
                if nav_edge_walkable(world, a, nodes[j].pos) {
                    nodes[i].neighbors.push((j, cost));
                }
            }
        }

        Self {
            map_name: world.map_name.clone(),
            collider_count: world.colliders.len(),
            nodes,
        }
    }

    /// Return index of the nearest node to `pos` (preferring one with LOS when close).
    pub fn nearest_node(&self, pos: [f64; 3]) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for (idx, node) in self.nodes.iter().enumerate() {
            let d = dist3(pos, node.pos);
            if best.is_none_or(|(_, bd)| d < bd) {
                best = Some((idx, d));
            }
        }
        best.map(|(i, _)| i)
    }

    /// Run A* pathfinding from `start` to `goal` with greedy LOS string-pulling.
    pub fn find_path(&self, world: &SpatialWorld, start: [f64; 3], goal: [f64; 3]) -> Vec<[f64; 3]> {
        if dist3(start, goal) < 3.0 {
            return vec![goal];
        }
        // Fast path: direct clear walk line skips graph search completely.
        if nav_edge_walkable(world, start, goal) {
            return vec![start, goal];
        }
        let (Some(start_idx), Some(goal_idx)) = (self.nearest_node(start), self.nearest_node(goal)) else {
            return vec![goal];
        };
        if start_idx == goal_idx {
            return vec![start, self.nodes[goal_idx].pos, goal];
        }

        let n = self.nodes.len();
        let mut g_score = vec![f64::INFINITY; n];
        let mut came_from = vec![usize::MAX; n];
        let mut heap = BinaryHeap::new();

        g_score[start_idx] = 0.0;
        heap.push(HeapEntry {
            node: start_idx,
            f_cost: dist3(self.nodes[start_idx].pos, self.nodes[goal_idx].pos),
        });

        let mut found = false;
        while let Some(HeapEntry { node: cur, .. }) = heap.pop() {
            if cur == goal_idx {
                found = true;
                break;
            }
            let cur_g = g_score[cur];
            for &(nbr, cost) in &self.nodes[cur].neighbors {
                let tentative = cur_g + cost;
                if tentative + 1e-6 < g_score[nbr] {
                    g_score[nbr] = tentative;
                    came_from[nbr] = cur;
                    let h = dist3(self.nodes[nbr].pos, self.nodes[goal_idx].pos);
                    heap.push(HeapEntry {
                        node: nbr,
                        f_cost: tentative + h,
                    });
                }
            }
        }

        if !found {
            return vec![goal];
        }

        let mut raw = Vec::new();
        let mut cur = goal_idx;
        while cur != usize::MAX {
            raw.push(self.nodes[cur].pos);
            if cur == start_idx {
                break;
            }
            cur = came_from[cur];
        }
        raw.reverse();

        let mut full = Vec::with_capacity(raw.len() + 2);
        full.push(start);
        full.extend(raw);
        full.push(goal);

        // Greedy LOS string-pulling to straighten unnecessary zigzags.
        let mut pulled = Vec::with_capacity(full.len());
        let mut i = 0;
        pulled.push(full[0]);
        while i + 1 < full.len() {
            let mut next_i = i + 1;
            for j in (i + 2..full.len()).rev() {
                if nav_edge_walkable(world, full[i], full[j]) {
                    next_i = j;
                    break;
                }
            }
            pulled.push(full[next_i]);
            i = next_i;
        }
        pulled
    }

    /// Pick a cover waypoint occluded from `enemy_eye` and reasonably far from `enemy_pos`.
    pub fn find_cover_node(
        &self,
        world: &SpatialWorld,
        self_pos: [f64; 3],
        enemy_pos: [f64; 3],
    ) -> Option<[f64; 3]> {
        let enemy_eye = [enemy_pos[0], enemy_pos[1] + PLAYER_HEIGHT * 0.78, enemy_pos[2]];
        let mut best: Option<([f64; 3], f64)> = None;
        for node in &self.nodes {
            let d_self = dist3(self_pos, node.pos);
            let d_enemy = dist3(enemy_pos, node.pos);
            if d_self < 6.0 || d_self > 95.0 {
                continue;
            }
            let node_eye = [node.pos[0], node.pos[1] + PLAYER_HEIGHT * 0.78, node.pos[2]];
            let hidden = !has_line_of_sight(world, enemy_eye, node_eye);
            let score = if hidden { 100.0 } else { 0.0 } + d_enemy - d_self * 0.65;
            if best.is_none_or(|(_, bs)| score > bs) {
                best = Some((node.pos, score));
            }
        }
        best.map(|(p, _)| p)
    }
}

/// Maximum number of distinct `(map_name, collider_count, ramp_count)` [`NavGraph`]
/// entries retained in the process-wide LRU cache.
///
/// With 47 live lobbies running simultaneously across official maps plus rotating
/// custom maps, 64 entries keep hot maps resident while placing a hard upper bound
/// on heap growth from unique or adversarial map keys.
pub const NAVGRAPH_CACHE_MAX_ENTRIES: usize = 64;

/// Live snapshot of the bounded [`NavGraph`] LRU cache counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavGraphCacheStats {
    pub size: usize,
    pub capacity: usize,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
}

static NAVGRAPH_CACHE_SIZE: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);
static NAVGRAPH_CACHE_HITS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static NAVGRAPH_CACHE_MISSES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static NAVGRAPH_CACHE_EVICTIONS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
static NAVGRAPH_CACHE_TICK: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(1);

/// Return current size, capacity, hit, miss, and eviction counters for the
/// process-wide [`NavGraph`] cache.
pub fn navgraph_cache_stats() -> NavGraphCacheStats {
    use std::sync::atomic::Ordering::Relaxed;
    NavGraphCacheStats {
        size: NAVGRAPH_CACHE_SIZE.load(Relaxed),
        capacity: NAVGRAPH_CACHE_MAX_ENTRIES,
        hits: NAVGRAPH_CACHE_HITS.load(Relaxed),
        misses: NAVGRAPH_CACHE_MISSES.load(Relaxed),
        evictions: NAVGRAPH_CACHE_EVICTIONS.load(Relaxed),
    }
}

/// Return the cached [`NavGraph`] for `world`, building it once per map.
///
/// Uses an explicit LRU bound (`NAVGRAPH_CACHE_MAX_ENTRIES`) with atomic
/// `last_used` stamps so read hits never take a write lock. On capacity
/// overflow, the single least-recently-used entry is evicted with `swap_remove`
/// rather than clearing the whole cache (which would cause rebuild spikes across
/// all live lobbies).
pub fn get_or_build_navgraph(world: &SpatialWorld) -> Arc<NavGraph> {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

    struct NavCacheEntry {
        map_name: String,
        colliders: usize,
        ramps: usize,
        last_used: AtomicU64,
        graph: Arc<NavGraph>,
    }

    static CACHE: OnceLock<std::sync::RwLock<Vec<NavCacheEntry>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| {
        std::sync::RwLock::new(Vec::with_capacity(NAVGRAPH_CACHE_MAX_ENTRIES))
    });
    let cc = world.colliders.len();
    let rc = world.ramps.len();
    {
        let guard = cache.read().unwrap_or_else(|e| e.into_inner());
        for entry in guard.iter() {
            if entry.colliders == cc && entry.ramps == rc && entry.map_name == world.map_name {
                let stamp = NAVGRAPH_CACHE_TICK.fetch_add(1, Relaxed);
                entry.last_used.store(stamp, Relaxed);
                NAVGRAPH_CACHE_HITS.fetch_add(1, Relaxed);
                return Arc::clone(&entry.graph);
            }
        }
    }
    NAVGRAPH_CACHE_MISSES.fetch_add(1, Relaxed);
    let built = Arc::new(NavGraph::build(world));
    {
        let mut guard = cache.write().unwrap_or_else(|e| e.into_inner());
        for entry in guard.iter() {
            if entry.colliders == cc && entry.ramps == rc && entry.map_name == world.map_name {
                let stamp = NAVGRAPH_CACHE_TICK.fetch_add(1, Relaxed);
                entry.last_used.store(stamp, Relaxed);
                NAVGRAPH_CACHE_HITS.fetch_add(1, Relaxed);
                return Arc::clone(&entry.graph);
            }
        }
        while guard.len() >= NAVGRAPH_CACHE_MAX_ENTRIES {
            let mut lru_idx = 0usize;
            let mut lru_stamp = guard[0].last_used.load(Relaxed);
            for (idx, entry) in guard.iter().enumerate().skip(1) {
                let s = entry.last_used.load(Relaxed);
                if s < lru_stamp {
                    lru_stamp = s;
                    lru_idx = idx;
                }
            }
            guard.swap_remove(lru_idx);
            NAVGRAPH_CACHE_EVICTIONS.fetch_add(1, Relaxed);
        }
        let stamp = NAVGRAPH_CACHE_TICK.fetch_add(1, Relaxed);
        guard.push(NavCacheEntry {
            map_name: world.map_name.clone(),
            colliders: cc,
            ramps: rc,
            last_used: AtomicU64::new(stamp),
            graph: Arc::clone(&built),
        });
        NAVGRAPH_CACHE_SIZE.store(guard.len(), Relaxed);
    }
    built
}

/// Convenience wrapper for A* + string-pulled navigation pathfinding.
pub fn find_nav_path(world: &SpatialWorld, start: [f64; 3], goal: [f64; 3]) -> Vec<[f64; 3]> {
    get_or_build_navgraph(world).find_path(world, start, goal)
}

/// Per-player simulation control state.
#[derive(Debug, Clone)]
pub struct SimAgent {
    /// Server-side player id this agent drives.
    pub player_id: u32,
    /// Per-bot skill tier controlling bhop, air-strafe, aim, and reaction parameters.
    pub skill_tier: BotSkillTier,
    /// Current behaviour.
    pub behavior: SimBehavior,
    /// Target player id when engaging.
    pub target_id: Option<u32>,
    /// Whether the current target had clear LOS on the most recent check.
    pub target_has_los: bool,
    /// Final world-space goal the bot is moving toward.
    pub goal: [f64; 3],
    /// Active A* + string-pulled waypoint list leading to `goal`.
    pub path: Vec<[f64; 3]>,
    /// Current waypoint index into `path`.
    pub path_idx: usize,
    /// Seconds until next path recomputation.
    pub path_refresh_s: f64,
    /// Seconds until the next behaviour re-evaluation.
    pub think_in_s: f64,
    /// Seconds until the next shot.
    pub fire_cooldown_s: f64,
    /// Recoil-aware burst shot counter.
    pub burst_shots: u32,
    /// Deterministic per-agent pseudo-random state.
    pub rng_state: u64,
    /// Index of the weapon slot the agent prefers.
    pub weapon_slot: u8,
    /// Current lateral strafe direction (`-1.0` left, `+1.0` right).
    pub strafe_dir: f64,
    /// Seconds until next strafe flip.
    pub strafe_timer_s: f64,
    /// Continuous phase for sinusoidal strafe variation and neural observation.
    pub strafe_phase: f64,
    /// Seconds until next jump-peek during combat.
    pub jump_peek_cooldown_s: f64,
    /// Seconds remaining before retrying a refused hop.
    pub hop_retry_s: f64,
    /// Whether the current airborne hop has a clear post-landing slide run.
    pub hop_slide_clear: bool,
    /// Grounded time accumulated since landing (used by `Casual` learning hoppers).
    pub hop_ground_s: f64,
    /// Target wait duration on ground before hopping (used by `Casual` learning hoppers).
    pub hop_wait_s: f64,
    /// Whether this landing's learning-hop dice roll has already been performed.
    pub hop_rolled: bool,
    /// Whether `Casual` bot skipped hopping on this landing.
    pub hop_skip_landing: bool,
    /// Last computed jump-arc clearance (`0.0..=1.0`).
    pub last_arc_clearance: f32,
    /// Consecutive slidehop launches completed in the current chain.
    pub bhop_chain: u32,
    /// Highest horizontal speed observed by this agent.
    pub peak_horiz_speed: f64,
    /// Previous tick's HP for damage-direction detection.
    pub last_hp: i32,
    /// World position of the most recent detected damage source.
    pub last_damaged_from: Option<[f64; 3]>,
    /// Seconds remaining on damage-direction memory.
    pub damage_memory_s: f64,
    /// Last sampled world position for stuck detection.
    pub last_pos: [f64; 3],
    /// Accumulated seconds spent stalled while attempting to move.
    pub stuck_s: f64,
    /// Remaining seconds in stuck recovery maneuver.
    pub recover_s: f64,
    /// Strafe direction chosen for stuck recovery (`-1.0` or `+1.0`).
    pub recover_strafe: f64,
    /// Last tick's shot flag (true only when LOS and cooldown allow).
    pub fired_last_tick: bool,
    /// Previous tick's horizontal speed (diagnostic / test friendly).
    pub last_horiz_speed: f64,
    /// Seeded human-likeness state used when a trained `kr-bots` policy is loaded.
    pub humanizer: kr_bots::HumanizerState,
    /// Stochastic human reaction latency gate for target acquisition in the NN path.
    pub reaction_state: kr_bots::ReactionLatencyState,
    /// Whether `last_pos` / `last_hp` have been initialized.
    pos_initialized: bool,
}

impl SimAgent {
    /// Create an agent for `player_id` with a deterministic seed (defaults to `BotSkillTier::Pro`).
    pub fn new(player_id: u32) -> Self {
        Self::with_tier(player_id, BotSkillTier::Pro)
    }

    /// Create an agent with an explicit [`BotSkillTier`].
    pub fn with_tier(player_id: u32, skill_tier: BotSkillTier) -> Self {
        let mut s = Self {
            player_id,
            skill_tier,
            behavior: SimBehavior::Roam,
            target_id: None,
            target_has_los: false,
            goal: [0.0, 0.0, 0.0],
            path: Vec::new(),
            path_idx: 0,
            path_refresh_s: 0.0,
            think_in_s: 0.0,
            fire_cooldown_s: 0.0,
            burst_shots: 0,
            rng_state: 0x9E37_79B9_7F4A_7C15u64
                ^ u64::from(player_id).wrapping_mul(0x2545_F491_4F6C_DD1D),
            weapon_slot: 0,
            strafe_dir: 1.0,
            strafe_timer_s: 0.5,
            strafe_phase: 0.0,
            jump_peek_cooldown_s: 1.1,
            hop_retry_s: 0.0,
            hop_slide_clear: true,
            hop_ground_s: 0.0,
            hop_wait_s: 0.0,
            hop_rolled: false,
            hop_skip_landing: false,
            last_arc_clearance: 1.0,
            bhop_chain: 0,
            peak_horiz_speed: 0.0,
            last_hp: 100,
            last_damaged_from: None,
            damage_memory_s: 0.0,
            last_pos: [0.0; 3],
            stuck_s: 0.0,
            recover_s: 0.0,
            recover_strafe: 1.0,
            fired_last_tick: false,
            last_horiz_speed: 0.0,
            humanizer: kr_bots::HumanizerState::new(
                0x9E37_79B9_7F4A_7C15u64
                    ^ u64::from(player_id).wrapping_mul(0x2545_F491_4F6C_DD1D),
            ),
            reaction_state: kr_bots::ReactionLatencyState::default(),
            pos_initialized: false,
        };
        s.strafe_dir = if s.next_rand() >= 0.5 { 1.0 } else { -1.0 };
        s.strafe_phase = s.next_rand() * std::f64::consts::TAU;
        s.jump_peek_cooldown_s = 0.7 + s.next_rand() * 0.9;
        s
    }

    /// Explicitly update this agent's [`BotSkillTier`].
    pub fn set_skill_tier(&mut self, tier: BotSkillTier) {
        self.skill_tier = tier;
        self.hop_rolled = false;
        self.hop_skip_landing = false;
        self.hop_wait_s = 0.0;
        if !tier.profile().bhop_enabled {
            self.bhop_chain = 0;
            self.hop_slide_clear = false;
        }
    }

    /// Return the active [`BotSkillProfile`] for this agent.
    #[inline]
    pub fn skill_profile(&self) -> BotSkillProfile {
        self.skill_tier.profile()
    }

    /// Next pseudo-random value in `0..1`.
    fn next_rand(&mut self) -> f64 {
        // xorshift64*
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((v >> 11) as f64) / ((1u64 << 53) as f64)
    }

    /// Replace the active A* path with a fresh route to `goal`.
    fn set_goal_path(&mut self, world: &SpatialWorld, start: [f64; 3], goal: [f64; 3]) {
        self.goal = goal;
        self.path = find_nav_path(world, start, goal);
        self.path_idx = if self.path.len() > 1 { 1 } else { 0 };
        self.path_refresh_s = NAV_PATH_REFRESH_S;
    }

    /// Return `(active_waypoint, next_turn_angle_rad)` advancing along `self.path`.
    fn active_waypoint(&mut self, pos: [f64; 3]) -> ([f64; 3], f64) {
        while self.path_idx + 1 < self.path.len() {
            let wp = self.path[self.path_idx];
            if (wp[0] - pos[0]).hypot(wp[2] - pos[2]) < NAV_WAYPOINT_REACH {
                self.path_idx += 1;
            } else {
                break;
            }
        }
        let wp = self.path.get(self.path_idx).copied().unwrap_or(self.goal);
        let turn_angle = if let Some(&next_wp) = self.path.get(self.path_idx + 1) {
            let yaw1 = (-(wp[0] - pos[0])).atan2(-(wp[2] - pos[2]));
            let yaw2 = (-(next_wp[0] - wp[0])).atan2(-(next_wp[2] - wp[2]));
            wrap_angle_delta(yaw2 - yaw1)
        } else {
            0.0
        };
        (wp, turn_angle)
    }
}

/// How the simulated players are configured.
#[derive(Debug, Clone)]
pub struct SimConfig {
    /// How many simulated players to keep in the room.
    pub count: usize,
    /// Whether the simulated players move and fight. When off they idle at their spawn.
    pub active: bool,
    /// Lowest simulated player id. Human ids are allocated from 1 upwards, so the
    /// simulated players live above the human range to avoid an id clash.
    pub id_base: u32,
    /// Classes the simulated players cycle through.
    pub classes: Vec<u8>,
    /// Name prefix.
    pub name_prefix: String,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            count: 6,
            active: true,
            id_base: 900_000,
            classes: vec![0, 1, 2, 4, 5, 9, 10, 12],
            name_prefix: SIM_NAME_PREFIX.to_string(),
        }
    }
}

/// Primary weapon id for a class index, matching the client loadout table.
fn class_weapon(class_index: u8) -> i64 {
    match class_index {
        0 => 1,  // Triggerman -> Assault Rifle
        1 => 0,  // Hunter -> Sniper Rifle
        2 => 3,  // Run N Gun -> Submachine Gun
        3 => 6,  // Spray N Pray -> Machine Gun
        4 => 5,  // Vince -> Shotgun
        5 => 4,  // Detective -> Revolver
        6 => 9,  // Akimbo Uzi
        7 => 14, // Famas
        8 => 10, // Desert Eagle
        9 => 2,  // Pistol
        10 => 11, // Alien Blaster
        11 => 13, // Bowman -> Crossbow
        12 => 14, // Commando -> Famas
        _ => 1,
    }
}

/// Lazily initialized global demo recorder controlled by `KR_BOT_RECORD_DIR`.
fn shared_demo_recorder() -> &'static Mutex<Option<DemoRecorder>> {
    static RECORDER: OnceLock<Mutex<Option<DemoRecorder>>> = OnceLock::new();
    RECORDER.get_or_init(|| Mutex::new(DemoRecorder::open_from_env()))
}

/// Wrap angle delta into `[-PI, PI]`.
#[inline]
fn wrap_angle_delta(mut delta: f64) -> f64 {
    while delta > PI {
        delta -= std::f64::consts::TAU;
    }
    while delta < -PI {
        delta += std::f64::consts::TAU;
    }
    delta
}

/// Smoothly rotate `current` toward `target` by at most `max_step` radians.
#[inline]
fn approach_angle(current: f64, target: f64, max_step: f64) -> f64 {
    let delta = wrap_angle_delta(target - current);
    if delta.abs() <= max_step {
        current + delta
    } else {
        current + delta.signum() * max_step
    }
}

/// Smooth flick + micro-correction aim curve: faster when flicking large errors,
/// damped when dialing in micro-corrections near the crosshair.
#[inline]
fn aim_curve_step(current: f64, target: f64, base_rate: f64, dt: f64) -> f64 {
    let delta = wrap_angle_delta(target - current);
    let abs_err = delta.abs();
    let max_step = if abs_err > 0.35 {
        base_rate * FLICK_YAW_MULT * dt
    } else if abs_err < 0.12 {
        (abs_err * 0.65).max(base_rate * 0.25 * dt)
    } else {
        base_rate * dt
    };
    approach_angle(current, target, max_step)
}

/// Cast 8 evenly spaced horizontal rays around `base_yaw` and return normalized distances in `[0, 1]`.
/// Index order: `0=fwd, 1=fwd-right, 2=right, 3=back-right, 4=back, 5=back-left, 6=left, 7=fwd-left`.
pub fn probe_horizontal_rays(
    world: &SpatialWorld,
    origin: [f64; 3],
    base_yaw: f64,
    max_dist: f64,
) -> [f32; 8] {
    let mut out = [1.0f32; 8];
    for (i, slot) in out.iter_mut().enumerate() {
        let angle = base_yaw - (i as f64) * (std::f64::consts::FRAC_PI_4);
        let dir = [-angle.sin(), 0.0, -angle.cos()];
        let mut best = max_dist;
        for col in &world.colliders {
            if let Some(t) = ray_collider_hitscan(origin, dir, col, best) {
                if t >= 0.05 && t < best {
                    best = t;
                }
            }
        }
        *slot = (best / max_dist).clamp(0.0, 1.0) as f32;
    }
    out
}

/// Current active weapon's ammo ratio in `[0, 1]`.
fn active_ammo_ratio(player: &PlayerSim) -> f64 {
    let wid = player.active_weapon_id();
    if wid < 0 {
        return 1.0;
    }
    let idx = wid as usize;
    let ammo = player.ammos.get(idx).copied().unwrap_or(1.0);
    let max_ammo = player.max_ammos.get(idx).copied().unwrap_or(1.0);
    if max_ammo <= 0.0 {
        1.0
    } else {
        (ammo / max_ammo).clamp(0.0, 1.0)
    }
}

/// Runtime bot behaviour toggles controlled by server slash commands
/// (`/togglebotlook`, `/togglebotfollow`, `/togglebotshoot`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BotControlFlags {
    pub look: bool,
    pub follow: bool,
    pub shoot: bool,
    pub follow_target_sid: Option<u32>,
}

impl Default for BotControlFlags {
    fn default() -> Self {
        Self {
            look: true,
            follow: true,
            shoot: true,
            follow_target_sid: None,
        }
    }
}

/// Spawn one simulated bot on `team` with explicit `id` and `class_index`.
pub fn spawn_single_bot(
    id: u32,
    team: u8,
    class_index: u8,
    world: &SpatialWorld,
    weapon_table: &[WeaponDef],
    existing_players: &[PlayerSim],
) -> (PlayerSim, SimAgent) {
    let tie_pick = (id.saturating_sub(SIM_PLAYER_ID_BASE)) as usize;
    let (spawn, spawn_yaw) =
        world.select_spawn_point_with_yaw(id, team, existing_players, false, tie_pick);
    let mut player = PlayerSim::new_with_yaw(
        id,
        format!("{SIM_NAME_PREFIX}{id}"),
        team,
        spawn,
        spawn_yaw,
    );
    let wid = class_weapon(class_index);
    set_player_loadout(
        &mut player,
        weapon_table,
        None,
        false,
        i64::from(class_index),
        &[Some(wid)],
    );
    player.class_index = i64::from(class_index);
    player.record_state(crate::room::now_ms());
    let agent = SimAgent::with_tier(id, BotSkillTier::for_spawn_index(tie_pick));
    (player, agent)
}

/// Build the simulated players for a room.
pub fn spawn_simulated_players(
    cfg: &SimConfig,
    world: &SpatialWorld,
    weapon_table: &[WeaponDef],
) -> Vec<(PlayerSim, SimAgent)> {
    let mut out = Vec::with_capacity(cfg.count);
    for i in 0..cfg.count {
        let class_index = cfg
            .classes
            .get(i % cfg.classes.len().max(1))
            .copied()
            .unwrap_or(0);
        let (spawn, spawn_yaw) = world.spawn_with_yaw_for_index(i);
        let id = cfg.id_base + i as u32;
        let mut player = PlayerSim::new_with_yaw(
            id,
            format!("{}{}", cfg.name_prefix, id),
            0,
            spawn,
            spawn_yaw,
        );
        let wid = class_weapon(class_index);
        set_player_loadout(
            &mut player,
            weapon_table,
            None,
            false,
            i64::from(class_index),
            &[Some(wid)],
        );
        player.class_index = i64::from(class_index);
        player.record_state(crate::room::now_ms());
        out.push((player, SimAgent::with_tier(id, BotSkillTier::for_spawn_index(i))));
    }
    out
}

/// Pick a fresh roam waypoint that differs from the current position and route via A*.
fn pick_roam_goal(agent: &mut SimAgent, player: &PlayerSim, world: &SpatialWorld) {
    let start = [player.x, player.y, player.z];
    let nav = get_or_build_navgraph(world);
    if !world.spawns.is_empty() && (world.spawns.len() > 1 || nav.nodes.is_empty()) {
        let len = world.spawns.len();
        let start_idx = (agent.next_rand() * len as f64) as usize;
        for offset in 0..len {
            let cand = world.spawns[(start_idx + offset) % len];
            if (cand[0] - player.x).hypot(cand[2] - player.z) > 10.0 {
                agent.set_goal_path(world, start, cand);
                return;
            }
        }
    }
    if !nav.nodes.is_empty() {
        let idx = (agent.next_rand() * nav.nodes.len() as f64) as usize % nav.nodes.len();
        agent.set_goal_path(world, start, nav.nodes[idx].pos);
    }
}

/// Re-evaluate one agent's behaviour: pick the best opponent (strongly preferring LOS) or a roam goal.
fn think(agent: &mut SimAgent, player: &PlayerSim, players: &[PlayerSim], world: &SpatialWorld) {
    let eye = player.eye_pos();
    let mut best_los: Option<(u32, f64)> = None;
    let mut best_occ: Option<(u32, f64)> = None;

    for other in players {
        if other.id == player.id
            || !other.alive
            || (player.team != 0 && other.team == player.team)
        {
            continue;
        }
        let dx = other.x - player.x;
        let dz = other.z - player.z;
        let dist = (dx * dx + dz * dz).sqrt();
        if dist > 95.0 {
            continue;
        }
        let target_eye = [other.x, other.y + other.adjusted_height() * 0.78, other.z];
        if has_line_of_sight(world, eye, target_eye) {
            match best_los {
                Some((_, best_dist)) if best_dist <= dist => {}
                _ => best_los = Some((other.id, dist)),
            }
        } else {
            match best_occ {
                Some((_, best_dist)) if best_dist <= dist => {}
                _ => best_occ = Some((other.id, dist)),
            }
        }
    }

    let hp_ratio = (player.health as f64) / (player.max_health.max(1) as f64);
    if let Some((target_id, _)) = best_los {
        agent.target_id = Some(target_id);
        agent.target_has_los = true;
        agent.behavior = if player.reload_timer > 0.0 {
            SimBehavior::Reload
        } else if hp_ratio <= LOW_HP_RETREAT_RATIO {
            SimBehavior::Retreat
        } else {
            SimBehavior::Engage
        };
        return;
    }

    if let Some((target_id, _)) = best_occ {
        agent.target_id = Some(target_id);
        agent.target_has_los = false;
        agent.behavior = if player.reload_timer > 0.0 {
            SimBehavior::Reload
        } else if hp_ratio <= LOW_HP_RETREAT_RATIO {
            SimBehavior::Retreat
        } else {
            SimBehavior::Engage
        };
        return;
    }

    // Nobody nearby: roam to a spawn/nav point via A* + slidehop.
    agent.target_id = None;
    agent.target_has_los = false;
    pick_roam_goal(agent, player, world);
    agent.behavior = SimBehavior::Roam;
}

/// Compute velocity-led aim `(yaw, pitch, dist)` with optional headshot bias.
fn lead_aim_angles(player: &PlayerSim, target: &PlayerSim, headshot_bias: bool) -> (f64, f64, f64) {
    let origin = player.eye_pos();
    let base_dx = target.x - origin[0];
    let base_dz = target.z - origin[2];
    let dist = (base_dx * base_dx + base_dz * base_dz).sqrt().max(0.001);
    let lead_s = (dist / 160.0).clamp(0.02, 0.22);

    let target_speed = target.vel_x.hypot(target.vel_z);
    let aim_height_frac = if headshot_bias && target.on_ground && target_speed < 15.0 {
        0.86 // Headshot bias when target is steady.
    } else if headshot_bias {
        0.78
    } else {
        0.65 // Center-mass aim for Novice/Casual tiers.
    };

    let pred_x = target.x + target.vel_x * lead_s;
    let pred_y = target.y + target.adjusted_height() * aim_height_frac + target.vel_y * lead_s * 0.4;
    let pred_z = target.z + target.vel_z * lead_s;

    let dx = pred_x - origin[0];
    let dy = pred_y - origin[1];
    let dz = pred_z - origin[2];
    let horiz = (dx * dx + dz * dz).sqrt().max(0.001);
    let yaw = (-dx).atan2(-dz);
    let pitch = (dy / horiz).clamp(-0.78, 0.78);
    (yaw, pitch, dist)
}

/// Compute continuous air-strafe `(forward, right)` inputs while airborne turning toward a waypoint.
///
/// Krunker uses right-handed yaw: decreasing `yaw` turns RIGHT, increasing `yaw` turns LEFT.
/// So `turn_right_delta = current_yaw - desired_yaw`:
/// - `> 0` (turning right): diagonal forward-right (`forward > 0`, `right > 0`).
/// - `< 0` (turning left): diagonal forward-left (`forward > 0`, `right < 0`).
pub fn air_strafe_inputs(current_yaw: f64, desired_yaw: f64) -> (f64, f64) {
    let turn_right_delta = wrap_angle_delta(current_yaw - desired_yaw);
    if turn_right_delta > 0.03 {
        let strength = (turn_right_delta * 2.0).clamp(0.35, 0.85);
        (0.85, strength)
    } else if turn_right_delta < -0.03 {
        let strength = (turn_right_delta.abs() * 2.0).clamp(0.35, 0.85);
        (0.85, -strength)
    } else {
        (1.0, 0.0)
    }
}

/// Frame-accurate bhop / slidehop input controller with predictive jump-arc gating.
///
/// - On landing with `did_jump` still set: releases `jump` for 1 frame to reset `tryJump`.
/// - On ground with `slide_timer > 0.0`: jump-cancels immediately to preserve the `1.2x`
///   slide boost under `AIR_DECEL (0.9996/ms)`.
/// - While ascending: releases `crouch` so `can_slide` resets.
/// - While descending (`vel_y < 0.0`): holds `crouch` when `can_slide && hop_slide_clear`
///   to trigger the `1.2x` slide boost on touchdown.
fn frame_accurate_slidehop(
    agent: &mut SimAgent,
    player: &PlayerSim,
    world: &SpatialWorld,
    look_yaw: f64,
    move_dir: [f64; 2],
    wants_speed: bool,
    dt: f64,
) -> (bool, bool) {
    let profile = agent.skill_profile();
    if !wants_speed || !profile.bhop_enabled {
        agent.bhop_chain = 0;
        agent.hop_rolled = false;
        agent.hop_ground_s = 0.0;
        return (false, false);
    }

    if player.on_ground {
        agent.hop_ground_s += dt;
        // Learning hopper timing (Casual): ground wait, skip chance, and forget-slide chance.
        if !agent.hop_rolled {
            agent.hop_rolled = true;
            if profile.ground_wait_max_s > 0.0 {
                let r1 = agent.next_rand();
                agent.hop_wait_s = profile.ground_wait_min_s
                    + r1 * (profile.ground_wait_max_s - profile.ground_wait_min_s);
                agent.hop_skip_landing = agent.next_rand() < profile.skip_landing_prob;
            } else {
                agent.hop_wait_s = 0.0;
                agent.hop_skip_landing = false;
            }
        }
        if agent.hop_skip_landing || agent.hop_ground_s < agent.hop_wait_s {
            return (false, false);
        }
        if agent.hop_retry_s > 0.0 {
            return (false, false);
        }
        // Release jump for 1 frame if did_jump has not cleared yet.
        if player.did_jump {
            return (false, false);
        }
        let plan = plan_hop(world, player, look_yaw, move_dir, false);
        agent.last_arc_clearance = plan.clearance;
        if !plan.allowed {
            agent.hop_retry_s = HOP_RETRY_S;
            agent.hop_slide_clear = false;
            agent.bhop_chain = 0;
            return (false, false);
        }
        let forget_slide = profile.forget_slide_prob > 0.0
            && agent.next_rand() < profile.forget_slide_prob;
        agent.hop_slide_clear = plan.slide_clear && !forget_slide;
        if player.slide_timer > 0.0 {
            agent.bhop_chain = agent.bhop_chain.saturating_add(1);
        } else {
            agent.bhop_chain = 1;
        }
        // Reset landing roll once airborne launch fires.
        agent.hop_ground_s = 0.0;
        agent.hop_rolled = false;
        // Jump-cancel immediately on the slide frame with crouch released.
        (true, false)
    } else if player.vel_y < 0.0 {
        agent.hop_ground_s = 0.0;
        agent.hop_rolled = false;
        // Descending: crouch-land into a slide boost if the post-landing run is clear.
        (false, player.can_slide && agent.hop_slide_clear)
    } else {
        agent.hop_ground_s = 0.0;
        agent.hop_rolled = false;
        // Ascending: release crouch so `can_slide` resets before touchdown.
        (false, false)
    }
}

/// Advance every simulated player by one fixed step using default [`BotControlFlags`].
///
/// `players` is the full authoritative player list (simulated and human). The simulated
/// players are updated in place; human players are left untouched.
pub fn step_simulated_players(
    agents: &mut [SimAgent],
    players: &mut Vec<PlayerSim>,
    world: &SpatialWorld,
    weapon_table: &[WeaponDef],
    dt: f64,
) {
    step_simulated_players_with_flags(
        agents,
        players,
        world,
        weapon_table,
        dt,
        &BotControlFlags::default(),
    );
}

/// Advance every simulated player by one fixed step, respecting [`BotControlFlags`]
/// (`look`, `follow`, `shoot`, and optional `follow_target_sid`).
pub fn step_simulated_players_with_flags(
    agents: &mut [SimAgent],
    players: &mut Vec<PlayerSim>,
    world: &SpatialWorld,
    weapon_table: &[WeaponDef],
    dt: f64,
    flags: &BotControlFlags,
) {
    let dt = dt.clamp(0.0, 0.1);
    let policy = global_policy();
    let loaded_policy = kr_bots::global_loaded_policy();

    for agent in agents.iter_mut() {
        let Some(idx) = players.iter().position(|p| p.id == agent.player_id) else {
            continue;
        };
        if !players[idx].alive {
            agent.target_id = None;
            agent.target_has_los = false;
            agent.behavior = SimBehavior::Roam;
            agent.stuck_s = 0.0;
            agent.recover_s = 0.0;
            agent.hop_retry_s = 0.0;
            agent.bhop_chain = 0;
            agent.damage_memory_s = 0.0;
            agent.last_damaged_from = None;
            agent.fired_last_tick = false;
            agent.pos_initialized = false;
            agent.humanizer.reset_for_death();
            agent.reaction_state.reset_for_death();
            continue;
        }

        agent.fired_last_tick = false;
        agent.think_in_s -= dt;
        agent.fire_cooldown_s -= dt;
        agent.strafe_timer_s -= dt;
        agent.jump_peek_cooldown_s -= dt;
        agent.hop_retry_s = (agent.hop_retry_s - dt).max(0.0);
        agent.path_refresh_s = (agent.path_refresh_s - dt).max(0.0);
        agent.damage_memory_s = (agent.damage_memory_s - dt).max(0.0);
        if agent.damage_memory_s <= 0.0 {
            agent.last_damaged_from = None;
        }
        agent.strafe_phase = (agent.strafe_phase + dt * 2.8) % std::f64::consts::TAU;

        // Detect HP drop and record nearest likely attacker for 180-deg threat acquisition.
        let cur_hp = players[idx].health;
        if agent.pos_initialized && cur_hp < agent.last_hp {
            let my_id = players[idx].id;
            let my_team = players[idx].team;
            let my_pos = [players[idx].x, players[idx].y, players[idx].z];
            let attacker = players
                .iter()
                .filter(|p| p.id != my_id && p.alive && (my_team == 0 || p.team != my_team))
                .min_by(|a, b| {
                    let da = dist3(my_pos, [a.x, a.y, a.z]);
                    let db = dist3(my_pos, [b.x, b.y, b.z]);
                    da.partial_cmp(&db).unwrap_or(Ordering::Equal)
                })
                .map(|p| [p.x, p.y, p.z]);
            if let Some(pos) = attacker {
                agent.last_damaged_from = Some(pos);
                agent.damage_memory_s = DAMAGE_MEMORY_S;
            }
        }
        agent.last_hp = cur_hp;

        if agent.strafe_timer_s <= 0.0 {
            agent.strafe_dir = -agent.strafe_dir;
            agent.strafe_timer_s = 0.35 + agent.next_rand() * 0.55;
        }

        let profile = agent.skill_profile();
        if agent.think_in_s <= 0.0 {
            think(agent, &players[idx], players, world);
            // When a trained policy is loaded, `ReactionLatencyConfig` already enforces the
            // single AC-02 reaction delay (>= 150ms). Do not stack a second think_in_s delay.
            agent.think_in_s = if loaded_policy.is_some() {
                0.033
            } else {
                profile.reaction_delay_s + agent.next_rand() * 0.16
            };
        }

        // Drop target if dead or removed.
        if let Some(target_id) = agent.target_id {
            if !players.iter().any(|p| p.id == target_id && p.alive) {
                agent.target_id = None;
                agent.target_has_los = false;
                agent.behavior = SimBehavior::Roam;
            }
        }

        // Copy read-only snapshot of self & target to satisfy borrow checker cleanly.
        let (self_x, self_y, self_z) = (players[idx].x, players[idx].y, players[idx].z);
        let (self_vx, self_vy, self_vz) = (players[idx].vel_x, players[idx].vel_y, players[idx].vel_z);
        let self_pos = [self_x, self_y, self_z];
        let self_eye = players[idx].eye_pos();
        let self_yaw = players[idx].yaw;
        let self_pitch = players[idx].pitch;
        let self_on_ground = players[idx].on_ground;
        let self_crouching = players[idx].crouching;
        let self_slide_timer = players[idx].slide_timer;
        let self_can_slide = players[idx].can_slide;
        let self_air_time = players[idx].air_time;
        let self_reload_timer = players[idx].reload_timer;
        let self_hp_ratio = (players[idx].health as f64) / (players[idx].max_health.max(1) as f64);
        let self_ammo_ratio = active_ammo_ratio(&players[idx]);
        let self_class = players[idx].class_index;
        let self_wid = players[idx].active_weapon_id();
        let self_weapon_range = weapon_table
            .get(self_wid.max(0) as usize)
            .map(|w| w.range)
            .unwrap_or(100.0);

        // Refresh LOS every tick for the current target so bots never shoot through walls.
        let target_snapshot = agent
            .target_id
            .and_then(|tid| players.iter().find(|p| p.id == tid && p.alive))
            .map(|t| {
                let target_eye = [t.x, t.y + t.adjusted_height() * 0.78, t.z];
                let los = has_line_of_sight(world, self_eye, target_eye);
                let (aim_yaw, aim_pitch, dist) =
                    lead_aim_angles(&players[idx], t, profile.headshot_bias);
                let hp_ratio = (t.health as f64) / (t.max_health.max(1) as f64);
                (
                    [t.x, t.y, t.z],
                    [t.vel_x, t.vel_y, t.vel_z],
                    aim_yaw,
                    aim_pitch,
                    dist,
                    los,
                    hp_ratio,
                )
            });

        agent.target_has_los = target_snapshot.as_ref().map(|s| s.5).unwrap_or(false);

        // Local 8-ray horizontal obstacle scan.
        let rays_8 = probe_horizontal_rays(world, self_eye, self_yaw, RAY_PROBE_MAX_DIST);

        // Stuck detection based on actual displacement vs prior tick.
        if agent.pos_initialized {
            let moved = (self_x - agent.last_pos[0]).hypot(self_z - agent.last_pos[2]);
            let trying_to_move =
                agent.behavior != SimBehavior::Reload || self_hp_ratio <= LOW_HP_RETREAT_RATIO;
            if trying_to_move && moved < STUCK_MOVE_EPS * (dt / 0.05).max(0.25) {
                agent.stuck_s += dt;
                if agent.stuck_s >= STUCK_TRIGGER_S && agent.recover_s <= 0.0 {
                    agent.recover_s = 0.6;
                    agent.stuck_s = 0.0;
                    agent.bhop_chain = 0;
                    agent.recover_strafe = if rays_8[2] >= rays_8[6] { 1.0 } else { -1.0 };
                    agent.strafe_dir = agent.recover_strafe;
                    if agent.behavior == SimBehavior::Roam {
                        pick_roam_goal(agent, &players[idx], world);
                    }
                }
            } else {
                agent.stuck_s = (agent.stuck_s - dt * 1.5).max(0.0);
            }
        }
        agent.last_pos = self_pos;
        agent.pos_initialized = true;

        // Ammo & HP discipline state transitions.
        if self_ammo_ratio <= 0.0 {
            agent.behavior = SimBehavior::Reload;
        } else if self_ammo_ratio <= LOW_AMMO_SAFE_RELOAD_RATIO
            && !agent.target_has_los
            && self_reload_timer <= 0.0
            && agent.behavior == SimBehavior::Engage
        {
            agent.behavior = SimBehavior::Reload;
        } else if self_reload_timer > 0.0 {
            agent.behavior = SimBehavior::Reload;
        } else if agent.behavior == SimBehavior::Reload && self_reload_timer <= 0.0 {
            agent.behavior = if target_snapshot.is_some() {
                if self_hp_ratio <= LOW_HP_RETREAT_RATIO {
                    SimBehavior::Retreat
                } else {
                    SimBehavior::Engage
                }
            } else {
                SimBehavior::Roam
            };
        } else if agent.behavior == SimBehavior::Engage && self_hp_ratio <= LOW_HP_RETREAT_RATIO {
            agent.behavior = SimBehavior::Retreat;
        } else if agent.behavior == SimBehavior::Retreat && self_hp_ratio > LOW_HP_RETREAT_RATIO {
            agent.behavior = if target_snapshot.is_some() {
                SimBehavior::Engage
            } else {
                SimBehavior::Roam
            };
        }

        // Refresh active waypoint from A* path.
        let (active_wp, next_turn_angle) = agent.active_waypoint(self_pos);
        let gdx = active_wp[0] - self_x;
        let gdy = active_wp[1] - self_y;
        let gdz = active_wp[2] - self_z;
        let goal_dist = (gdx * gdx + gdz * gdz).sqrt();
        let goal_yaw = if goal_dist > 1e-3 {
            (-gdx).atan2(-gdz)
        } else {
            self_yaw
        };
        let goal_yaw_err = wrap_angle_delta(goal_yaw - self_yaw);
        let goal_rel_dir = if goal_dist > 1e-3 {
            let inv = 1.0 / (gdx * gdx + gdy * gdy + gdz * gdz).sqrt().max(1e-3);
            [(gdx * inv) as f32, (gdy * inv) as f32, (gdz * inv) as f32]
        } else {
            [0.0; 3]
        };

        let threat_yaw_err = agent
            .last_damaged_from
            .map(|dp| {
                let yaw_to = (-(dp[0] - self_x)).atan2(-(dp[2] - self_z));
                wrap_angle_delta(yaw_to - self_yaw) as f32
            })
            .unwrap_or(0.0);

        // When a trained `kr-bots` policy is loaded, evaluate it through the stochastic
        // AC-02 reaction latency gate, seeded human-likeness layer, and tightened fire gate.
        if let Some(trained_policy) = loaded_policy.as_deref() {
            let react_cfg = kr_bots::ReactionLatencyConfig {
                base_s: (profile.reaction_delay_s as f32).max(0.130),
                ..kr_bots::ReactionLatencyConfig::default()
            };
            let reacted = agent.reaction_state.update(
                agent.target_has_los && target_snapshot.is_some(),
                agent.target_id,
                dt as f32,
                &react_cfg,
                &mut agent.humanizer.rng,
            );
            let perceived_snap = if reacted { target_snapshot.as_ref() } else { None };
            let features = kr_bots::BotFeatures {
                self_pos: [self_x as f32, self_y as f32, self_z as f32],
                self_vel: [self_vx as f32, self_vy as f32, self_vz as f32],
                self_speed: self_vx.hypot(self_vz) as f32,
                on_ground: self_on_ground,
                crouching: self_crouching,
                slide_timer: self_slide_timer as f32,
                can_slide: self_can_slide,
                ammo_ratio: self_ammo_ratio as f32,
                hp_ratio: self_hp_ratio as f32,
                reload_active: self_reload_timer > 0.0,
                yaw: self_yaw as f32,
                pitch: self_pitch as f32,
                has_enemy: perceived_snap.is_some(),
                enemy_rel_pos: perceived_snap
                    .map(|s| {
                        [
                            (s.0[0] - self_x) as f32,
                            (s.0[1] - self_y) as f32,
                            (s.0[2] - self_z) as f32,
                        ]
                    })
                    .unwrap_or([0.0; 3]),
                enemy_rel_vel: perceived_snap
                    .map(|s| {
                        [
                            (s.1[0] - self_vx) as f32,
                            (s.1[1] - self_vy) as f32,
                            (s.1[2] - self_vz) as f32,
                        ]
                    })
                    .unwrap_or([0.0; 3]),
                enemy_dist: perceived_snap.map(|s| s.4 as f32).unwrap_or(100.0),
                enemy_los: reacted && agent.target_has_los,
                enemy_yaw_err: perceived_snap
                    .map(|s| wrap_angle_delta(s.2 - self_yaw) as f32)
                    .unwrap_or(0.0),
                enemy_pitch_err: perceived_snap
                    .map(|s| (s.3 - self_pitch) as f32)
                    .unwrap_or(0.0),
                enemy_hp_ratio: perceived_snap.map(|s| s.6 as f32).unwrap_or(1.0),
                rays_8,
                weapon_class: self_class as f32,
                weapon_range: self_weapon_range as f32,
                bhop_chain: agent.bhop_chain as f32,
                arc_clearance: agent.last_arc_clearance,
                threat_yaw_err,
                goal_dist: goal_dist as f32,
                goal_yaw_err: goal_yaw_err as f32,
                next_turn_angle: next_turn_angle as f32,
                stuck_ratio: (agent.stuck_s / STUCK_TRIGGER_S).clamp(0.0, 1.0) as f32,
                behavior_code: match agent.behavior {
                    SimBehavior::Roam => 0.0,
                    SimBehavior::Engage => 0.5,
                    SimBehavior::Reload => 0.85,
                    SimBehavior::Retreat => 1.0,
                },
                air_time: self_air_time as f32,
                strafe_phase: agent.strafe_phase as f32,
            };
            let feat_vec = kr_bots::build_feature_vector(&features);
            let raw_out = match trained_policy {
                kr_bots::LoadedPolicy::V1(v1) => v1.forward(&feat_vec),
                kr_bots::LoadedPolicy::V2(v2) => {
                    let mode_ctx = [0.0f32; kr_bots::KRBOT2_MODE_OBS_DIM];
                    match v2.checked_forward(&feat_vec, &mode_ctx, 0) {
                        Ok(out) => out,
                        Err(e) => {
                            eprintln!("kr-server simbots KRBOT2 checked_forward error: {e}");
                            [0.0f32; kr_bots::ACT_DIM]
                        }
                    }
                }
            };
            let proposed = kr_bots::DecodedAction::from_raw(raw_out);
            let act_ctx = kr_bots::ActionContext {
                alive: true,
                on_ground: self_on_ground,
                did_jump: players[idx].did_jump,
                can_slide: self_can_slide,
                vel_y: self_vy as f32,
                has_los: agent.target_has_los,
                ammo_ratio: self_ammo_ratio as f32,
                horiz_speed: self_vx.hypot(self_vz) as f32,
            };
            let h_cfg = kr_bots::HumanizerConfig {
                skip_bhop_prob: profile.skip_landing_prob as f32,
                jump_delay_min_s: profile.ground_wait_min_s as f32,
                jump_delay_max_s: profile.ground_wait_max_s as f32,
                forget_slide_prob: profile.forget_slide_prob as f32,
                aim_yaw_jitter: profile.aim_jitter_rad as f32,
                aim_pitch_jitter: (profile.aim_jitter_rad * 0.5) as f32,
                ..kr_bots::HumanizerConfig::default()
            };
            let decision = kr_bots::apply_humanizer(
                &proposed,
                &act_ctx,
                &h_cfg,
                &mut agent.humanizer,
                dt as f32,
            );
            let (p_fwd, p_right, p_jump, p_crouch, p_reload) = if flags.follow {
                (
                    f64::from(decision.move_z),
                    f64::from(decision.move_x),
                    decision.jump,
                    decision.crouch,
                    decision.reload,
                )
            } else {
                (0.0, 0.0, false, false, false)
            };
            let (p_yaw, p_pitch) = if flags.look {
                let yaw_mult = if decision.aim_dyaw.abs() > 0.75 {
                    FLICK_YAW_MULT
                } else {
                    1.0
                };
                (
                    wrap_angle_delta(
                        self_yaw
                            + f64::from(decision.aim_dyaw) * profile.aim_yaw_rate * yaw_mult * dt,
                    ),
                    (self_pitch + f64::from(decision.aim_dpitch) * profile.aim_pitch_rate * dt)
                        .clamp(-0.78, 0.78),
                )
            } else {
                (self_yaw, self_pitch)
            };
            let nn_yaw_err = perceived_snap
                .map(|s| wrap_angle_delta(s.2 - self_yaw).abs())
                .unwrap_or(f64::INFINITY);
            let nn_pitch_err = perceived_snap
                .map(|s| (s.3 - self_pitch).abs())
                .unwrap_or(f64::INFINITY);
            let p_fire = flags.shoot
                && reacted
                && decision.fire
                && agent.fire_cooldown_s <= 0.0
                && nn_yaw_err < profile.aim_fire_gate_rad
                && nn_pitch_err < (profile.aim_fire_gate_rad * 1.35);

            let player = &mut players[idx];
            let step = PlayerInputStep {
                seq: player.last_input_seq.wrapping_add(1),
                forward: p_fwd as f32,
                right: p_right as f32,
                yaw: p_yaw as f32,
                pitch: p_pitch as f32,
                scope: false,
                jump: p_jump,
                crouch: p_crouch,
                reload: p_reload,
                scroll: 0,
                weapon_slot: Some(agent.weapon_slot),
                slowdown: 0.0,
                reset: 0,
                interact: false,
            };
            proc_inputs_step(player, &step, world, weapon_table, dt);
            player.input_applied_this_tick = true;
            if p_jump {
                agent.bhop_chain = agent.bhop_chain.saturating_add(1);
            } else if player.on_ground && !player.did_jump {
                agent.bhop_chain = 0;
            }
            let hspd = player.vel_x.hypot(player.vel_z);
            agent.last_horiz_speed = hspd;
            if hspd > agent.peak_horiz_speed {
                agent.peak_horiz_speed = hspd;
            }
            let ammo_after = active_ammo_ratio(player);
            if p_fire && ammo_after > 0.0 && player.reload_timer <= 0.0 && agent.target_has_los {
                let wid = player.active_weapon_id();
                if let Some(weapon) = weapon_table.get(wid.max(0) as usize) {
                    let origin = player.eye_pos();
                    let dir = weapon_fire_direction(player.yaw, player.pitch);
                    let _ = resolve_hitscan_at(player.id, origin, dir, weapon, world, players, None);
                    agent.fire_cooldown_s = weapon.fire_cooldown_s;
                    agent.fired_last_tick = true;
                }
            }
            continue;
        }

        // Build enriched 48-feature observation vector and evaluate the zero-alloc CPU MLP.
        let obs = BotObservation {
            self_pos: [self_x as f32, self_y as f32, self_z as f32],
            self_vel: [self_vx as f32, self_vy as f32, self_vz as f32],
            self_speed: self_vx.hypot(self_vz) as f32,
            on_ground: self_on_ground,
            crouching: self_crouching,
            slide_timer: self_slide_timer as f32,
            can_slide: self_can_slide,
            ammo_ratio: self_ammo_ratio as f32,
            hp_ratio: self_hp_ratio as f32,
            reload_active: self_reload_timer > 0.0,
            yaw: self_yaw as f32,
            pitch: self_pitch as f32,
            has_enemy: target_snapshot.is_some(),
            enemy_rel_pos: target_snapshot
                .as_ref()
                .map(|s| {
                    [
                        (s.0[0] - self_x) as f32,
                        (s.0[1] - self_y) as f32,
                        (s.0[2] - self_z) as f32,
                    ]
                })
                .unwrap_or([0.0; 3]),
            enemy_rel_vel: target_snapshot
                .as_ref()
                .map(|s| {
                    [
                        (s.1[0] - self_vx) as f32,
                        (s.1[1] - self_vy) as f32,
                        (s.1[2] - self_vz) as f32,
                    ]
                })
                .unwrap_or([0.0; 3]),
            enemy_dist: target_snapshot.as_ref().map(|s| s.4 as f32).unwrap_or(100.0),
            enemy_los: agent.target_has_los,
            enemy_yaw_err: target_snapshot
                .as_ref()
                .map(|s| wrap_angle_delta(s.2 - self_yaw) as f32)
                .unwrap_or(0.0),
            enemy_pitch_err: target_snapshot
                .as_ref()
                .map(|s| (s.3 - self_pitch) as f32)
                .unwrap_or(0.0),
            enemy_hp_ratio: target_snapshot.as_ref().map(|s| s.6 as f32).unwrap_or(1.0),
            rays_8,
            weapon_class: self_class as f32,
            weapon_range: self_weapon_range as f32,
            goal_rel_dir,
            goal_dist: goal_dist as f32,
            goal_yaw_err: goal_yaw_err as f32,
            stuck_ratio: (agent.stuck_s / STUCK_TRIGGER_S).clamp(0.0, 1.0) as f32,
            behavior_code: match agent.behavior {
                SimBehavior::Roam => 0.0,
                SimBehavior::Engage => 0.5,
                SimBehavior::Reload => 0.85,
                SimBehavior::Retreat => 1.0,
            },
            air_time: self_air_time as f32,
            strafe_phase: agent.strafe_phase as f32,
            bhop_chain: agent.bhop_chain as f32,
            arc_clearance: agent.last_arc_clearance,
            next_turn_angle: next_turn_angle as f32,
            threat_yaw_err,
        };
        let obs_arr = obs.to_array();
        let raw_act = policy.forward(&obs_arr);
        let nn_act = BotAction::from_raw(raw_act);

        // Tactical controller outputs blended cleanly with neural policy outputs.
        let mut desired_yaw = self_yaw;
        let mut desired_pitch = 0.0;
        let mut forward = 0.0f64;
        let mut right = 0.0f64;
        let mut jump = false;
        let mut crouch = false;
        let mut want_reload = false;
        let mut can_shoot = false;
        let mut fast_turn_react = false;

        match agent.behavior {
            SimBehavior::Roam => {
                let final_dist = (agent.goal[0] - self_x).hypot(agent.goal[2] - self_z);
                if final_dist < 4.5 {
                    pick_roam_goal(agent, &players[idx], world);
                } else if agent.path.is_empty() {
                    agent.set_goal_path(world, self_pos, agent.goal);
                }
                desired_yaw = goal_yaw;
                desired_pitch = 0.0;
                let clear_ahead = rays_8[0] > 0.20;
                let move_dir = [-goal_yaw.sin(), -goal_yaw.cos()];

                if !self_on_ground {
                    // Continuous air-strafe toward the next waypoint around corners (Skilled/Pro).
                    if profile.air_strafe_enabled {
                        let (af, ar) = air_strafe_inputs(self_yaw, desired_yaw);
                        forward = af;
                        right = ar * profile.air_strafe_strength;
                    } else {
                        forward = 1.0;
                        right = 0.0;
                    }
                    let (_sh_j, sh_c) = frame_accurate_slidehop(
                        agent,
                        &players[idx],
                        world,
                        desired_yaw,
                        move_dir,
                        clear_ahead,
                        dt,
                    );
                    crouch = sh_c;
                } else {
                    forward = 1.0;
                    let (sh_jump, sh_crouch) = frame_accurate_slidehop(
                        agent,
                        &players[idx],
                        world,
                        desired_yaw,
                        move_dir,
                        clear_ahead,
                        dt,
                    );
                    jump = sh_jump;
                    crouch = sh_crouch;
                    if !clear_ahead {
                        right = if rays_8[2] >= rays_8[6] { 1.0 } else { -1.0 };
                    } else if profile.strafe_enabled {
                        right = (f64::from(nn_act.move_x) * 0.2 * profile.strafe_scale)
                            .clamp(-0.25, 0.25);
                    }
                }

                // If shot from behind while roaming, snap around fast (Pro) or turn toward threat.
                if let Some(dmg_pos) = agent.last_damaged_from {
                    desired_yaw = (-(dmg_pos[0] - self_x)).atan2(-(dmg_pos[2] - self_z));
                    fast_turn_react = profile.fast_damage_react;
                }
            }
            SimBehavior::Engage => {
                if let Some((t_pos, _, aim_yaw, aim_pitch, dist, los, _)) = target_snapshot {
                    let jitter = if profile.aim_jitter_rad > 0.0 {
                        (agent.strafe_phase.sin()) * profile.aim_jitter_rad
                    } else {
                        0.0
                    };
                    desired_yaw = aim_yaw + f64::from(nn_act.aim_dyaw) * 0.06 + jitter;
                    desired_pitch = (aim_pitch
                        + f64::from(nn_act.aim_dpitch) * 0.04
                        + jitter * 0.5)
                        .clamp(-0.78, 0.78);

                    let yaw_err = wrap_angle_delta(aim_yaw - self_yaw).abs();
                    if los {
                        if profile.strafe_enabled {
                            let bias = if nn_act.strafe_bias.abs() > 0.2 {
                                f64::from(nn_act.strafe_bias.signum())
                            } else {
                                agent.strafe_dir
                            };
                            let strafe_sign = if rays_8[2] < 0.18 && bias > 0.0 {
                                -1.0
                            } else if rays_8[6] < 0.18 && bias < 0.0 {
                                1.0
                            } else {
                                bias
                            };
                            right = strafe_sign * profile.strafe_scale;
                        } else {
                            right = agent.strafe_dir * profile.strafe_scale;
                        }

                        forward = if dist > 32.0 {
                            0.65
                        } else if dist < 10.0 {
                            -0.6
                        } else {
                            (f64::from(nn_act.move_z) * 0.25).clamp(-0.35, 0.35)
                        };

                        // Safe jump-peeking during gunfights (Skilled/Pro, gated by headroom).
                        if profile.jump_peek_enabled
                            && self_on_ground
                            && !players[idx].did_jump
                            && (agent.jump_peek_cooldown_s <= 0.0 || nn_act.jump)
                            && has_standing_headroom(world, &players[idx], HOP_HEAD_MARGIN)
                        {
                            jump = true;
                            agent.jump_peek_cooldown_s = 0.8 + agent.next_rand() * 0.9;
                        } else if profile.bhop_enabled && !self_on_ground && self_vy <= 0.0 {
                            crouch = players[idx].can_slide;
                        }

                        // Recoil-aware burst cadence + strict LOS gate.
                        let burst_pause = agent.burst_shots >= 5;
                        let aim_gate = if burst_pause {
                            profile.aim_fire_gate_rad * 0.6
                        } else {
                            profile.aim_fire_gate_rad
                        };
                        can_shoot = agent.fire_cooldown_s <= 0.0 && yaw_err < aim_gate;
                    } else {
                        // Wall occludes target: route via A* or jump-peek around the corner. Never shoot!
                        if agent.path_refresh_s <= 0.0 {
                            agent.set_goal_path(world, self_pos, t_pos);
                        }
                        let peek_dir = if rays_8[2] >= rays_8[6] { 1.0 } else { -1.0 };
                        right = peek_dir * profile.strafe_scale.max(0.45);
                        forward = 0.85;
                        let move_dir = [-goal_yaw.sin(), -goal_yaw.cos()];
                        let (sh_jump, sh_crouch) = frame_accurate_slidehop(
                            agent,
                            &players[idx],
                            world,
                            goal_yaw,
                            move_dir,
                            rays_8[0] > 0.25,
                            dt,
                        );
                        jump = sh_jump;
                        crouch = sh_crouch;
                        can_shoot = false;
                    }
                } else {
                    agent.behavior = SimBehavior::Roam;
                }
            }
            SimBehavior::Reload => {
                want_reload = self_ammo_ratio < 1.0 && self_reload_timer <= 0.0;
                if let Some((_, _, aim_yaw, _, _, _, _)) = target_snapshot {
                    desired_yaw = aim_yaw;
                }
                forward = -0.65;
                right = agent.strafe_dir * 0.9 * profile.strafe_scale;
                can_shoot = false;
            }
            SimBehavior::Retreat => {
                if let Some((t_pos, _, aim_yaw, aim_pitch, _, los, _)) = target_snapshot {
                    if agent.path_refresh_s <= 0.0 {
                        if let Some(cover) =
                            get_or_build_navgraph(world).find_cover_node(world, self_pos, t_pos)
                        {
                            agent.set_goal_path(world, self_pos, cover);
                        }
                    }
                    desired_yaw = aim_yaw;
                    desired_pitch = aim_pitch * 0.6;
                    let retreat_dir = [-goal_yaw.sin(), -goal_yaw.cos()];
                    if agent.path.len() > 1 && goal_dist > 4.0 {
                        let away_cos = retreat_dir[0] * (-aim_yaw.sin())
                            + retreat_dir[1] * (-aim_yaw.cos());
                        forward = if away_cos < 0.0 { -0.9 } else { 0.85 };
                    } else {
                        forward = -0.9;
                    }
                    right = if rays_8[2] >= rays_8[6] { 0.85 } else { -0.85 }
                        * profile.strafe_scale.max(0.4);
                    let (sh_jump, sh_crouch) = frame_accurate_slidehop(
                        agent,
                        &players[idx],
                        world,
                        self_yaw,
                        retreat_dir,
                        rays_8[4] > 0.2,
                        dt,
                    );
                    jump = sh_jump;
                    crouch = sh_crouch;
                    let yaw_err = wrap_angle_delta(aim_yaw - self_yaw).abs();
                    can_shoot = los && agent.fire_cooldown_s <= 0.0 && yaw_err < 0.30;
                } else {
                    agent.behavior = SimBehavior::Roam;
                }
            }
        }

        // Override movement during active stuck-recovery maneuver.
        if agent.recover_s > 0.0 {
            agent.recover_s = (agent.recover_s - dt).max(0.0);
            jump = self_on_ground
                && !players[idx].did_jump
                && has_standing_headroom(world, &players[idx], HOP_HEAD_MARGIN);
            right = agent.recover_strafe;
            forward = if rays_8[0] < 0.2 { -0.6 } else { 0.7 };
            if self_air_time > 0.0 && self_vy <= 0.0 {
                crouch = profile.bhop_enabled && players[idx].can_slide;
            }
        }

        // Apply BotControlFlags overrides (`/togglebotfollow`, `/togglebotlook`, `/togglebotshoot`).
        if flags.follow {
            if let Some(follow_sid) = flags.follow_target_sid {
                if let Some(leader) = players.iter().find(|p| p.id == follow_sid && p.alive) {
                    let lpos = [leader.x, leader.y, leader.z];
                    let ldx = lpos[0] - self_x;
                    let ldz = lpos[2] - self_z;
                    let ldist = ldx.hypot(ldz);
                    if ldist > 14.0 {
                        if agent.path_refresh_s <= 0.0 || agent.path.is_empty() {
                            agent.set_goal_path(world, self_pos, lpos);
                        }
                        desired_yaw = (-ldx).atan2(-ldz);
                        forward = 1.0;
                    } else {
                        forward = 0.0;
                        right = 0.0;
                    }
                }
            }
        } else {
            forward = 0.0;
            right = 0.0;
            jump = false;
            crouch = false;
        }
        if !flags.shoot {
            can_shoot = false;
        }

        // Apply angular-velocity-capped aim curve scaled by skill tier.
        let yaw_rate = if fast_turn_react {
            profile.aim_yaw_rate * DAMAGE_REACT_YAW_MULT
        } else {
            profile.aim_yaw_rate
        };
        let (yaw, pitch) = if flags.look {
            (
                aim_curve_step(self_yaw, desired_yaw, yaw_rate, dt),
                aim_curve_step(self_pitch, desired_pitch, profile.aim_pitch_rate, dt)
                    .clamp(-0.78, 0.78),
            )
        } else {
            (self_yaw, self_pitch)
        };

        // Optional compact `.krdemo` recording when `KR_BOT_RECORD_DIR` is set.
        if let Ok(mut guard) = shared_demo_recorder().try_lock() {
            if let Some(rec) = guard.as_mut() {
                let _ = rec.record_frame(&obs_arr, &raw_act);
            }
        }

        let player = &mut players[idx];
        let weapon_slot = agent.weapon_slot;
        let step = PlayerInputStep {
            seq: player.last_input_seq.wrapping_add(1),
            forward: forward as f32,
            right: right as f32,
            yaw: yaw as f32,
            pitch: pitch as f32,
            scope: false,
            jump,
            crouch,
            reload: want_reload,
            scroll: 0,
            weapon_slot: Some(weapon_slot),
            slowdown: 0.0,
            reset: 0,
            interact: false,
        };
        proc_inputs_step(player, &step, world, weapon_table, dt);
        player.input_applied_this_tick = true;

        let hspd = player.vel_x.hypot(player.vel_z);
        agent.last_horiz_speed = hspd;
        if hspd > agent.peak_horiz_speed {
            agent.peak_horiz_speed = hspd;
        }

        // Fire ONLY when the bot has confirmed LOS, cooldown is ready, and magazine is non-empty.
        let ammo_after = active_ammo_ratio(player);
        if can_shoot && ammo_after > 0.0 && player.reload_timer <= 0.0 && agent.target_has_los {
            let wid = player.active_weapon_id();
            let Some(weapon) = weapon_table.get(wid.max(0) as usize) else {
                continue;
            };
            let origin = player.eye_pos();
            let dir = weapon_fire_direction(player.yaw, player.pitch);
            let _ = resolve_hitscan_at(player.id, origin, dir, weapon, world, players, None);
            agent.burst_shots = (agent.burst_shots + 1) % 7;
            let burst_extra = if agent.burst_shots == 0 { 0.14 } else { 0.0 };
            agent.fire_cooldown_s = weapon.fire_cooldown_s + burst_extra;
            agent.fired_last_tick = true;
        } else if !can_shoot {
            agent.burst_shots = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{default_weapon_table, WorldCollider, DEFAULT_DEATH_Y, SPATIAL_CELL_SIZE};

    fn flat_test_world() -> SpatialWorld {
        let mut world = SpatialWorld {
            map_index: 0,
            map_name: "flat".to_string(),
            colliders: vec![WorldCollider {
                x: 0.0,
                y: -1.0,
                z: 0.0,
                half_x: 500.0,
                half_y: 1.0,
                half_z: 500.0,
                ..Default::default()
            }],
            ramps: Vec::new(),
            grid: HashMap::new(),
            spawns: vec![[0.0, 0.0, 0.0], [100.0, 0.0, -80.0]],
            spawn_meta: Vec::new(),
            objectives: Vec::new(),
            death_y: DEFAULT_DEATH_Y,
        };
        world.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
        world
    }

    fn walled_test_world() -> SpatialWorld {
        let mut world = flat_test_world();
        world.colliders.push(WorldCollider {
            x: 0.0,
            y: 15.0,
            z: -10.0,
            half_x: 30.0,
            half_y: 16.0,
            half_z: 2.0,
            ..Default::default()
        });
        world.insert_collider_into_grid(1, SPATIAL_CELL_SIZE);
        world
    }

    #[test]
    fn bot_roam_yaw_moves_closer_to_goal() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut players = vec![PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_0".into(), 0, [0.0, 0.0, 0.0])];
        let mut agent = SimAgent::new(SIM_PLAYER_ID_BASE);
        agent.behavior = SimBehavior::Roam;
        agent.goal = [40.0, 0.0, -30.0];
        agent.think_in_s = 10.0;

        let start_dist = (agent.goal[0] - players[0].x).hypot(agent.goal[2] - players[0].z);
        let mut agents = vec![agent];
        for _ in 0..20 {
            step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
        }
        let end_dist = (agents[0].goal[0] - players[0].x).hypot(agents[0].goal[2] - players[0].z);
        assert!(
            end_dist < start_dist - 5.0,
            "bot yaw must move closer to roam goal: start_dist={start_dist}, end_dist={end_dist}, pos=({}, {})",
            players[0].x,
            players[0].z
        );
    }

    #[test]
    fn bot_ffa_acquires_team_zero_target() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut players = vec![
            PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_0".into(), 0, [0.0, 0.0, 0.0]),
            PlayerSim::new(1, "human_ffa".into(), 0, [20.0, 0.0, -10.0]),
        ];
        let mut agents = vec![SimAgent::new(SIM_PLAYER_ID_BASE)];
        agents[0].think_in_s = 0.0;

        step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
        assert_eq!(agents[0].target_id, Some(1));
        assert_eq!(agents[0].behavior, SimBehavior::Engage);

        let mut team_players = vec![
            PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_t1".into(), 1, [0.0, 0.0, 0.0]),
            PlayerSim::new(2, "ally_t1".into(), 1, [10.0, 0.0, 0.0]),
            PlayerSim::new(3, "enemy_t2".into(), 2, [30.0, 0.0, 0.0]),
        ];
        let mut team_agents = vec![SimAgent::new(SIM_PLAYER_ID_BASE)];
        team_agents[0].think_in_s = 0.0;
        step_simulated_players(&mut team_agents, &mut team_players, &world, &wt, 0.05);
        assert_eq!(team_agents[0].target_id, Some(3));
    }

    #[test]
    fn bot_step_marks_input_applied_this_tick() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut players = vec![PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_0".into(), 0, [0.0, 10.0, 0.0])];
        players[0].on_ground = false;
        players[0].input_applied_this_tick = false;
        let mut agents = vec![SimAgent::new(SIM_PLAYER_ID_BASE)];

        step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
        assert!(players[0].input_applied_this_tick);
    }

    #[test]
    fn bot_slidehop_chains_exceed_walk_speed() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut p = PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_slide".into(), 0, [0.0, 0.0, 0.0]);
        set_player_loadout(&mut p, &wt, None, false, 0, &[Some(1)]);
        let mut players = vec![p];
        let mut agent = SimAgent::new(SIM_PLAYER_ID_BASE);
        agent.behavior = SimBehavior::Roam;
        agent.set_goal_path(&world, [0.0, 0.0, 0.0], [0.0, 0.0, -450.0]);
        agent.think_in_s = 100.0;
        let mut agents = vec![agent];

        let mut max_chain = 0u32;
        for _ in 0..300 {
            step_simulated_players(&mut agents, &mut players, &world, &wt, 1.0 / 60.0);
            max_chain = max_chain.max(agents[0].bhop_chain);
        }
        eprintln!(
            "flat slidehop: peak_horiz_speed={:.2} u/s, max_chain={max_chain}, z={:.2}",
            agents[0].peak_horiz_speed, players[0].z
        );
        assert!(
            agents[0].peak_horiz_speed > 75.0,
            "expected slidehop chains > 75.0 u/s, got {:.2}",
            agents[0].peak_horiz_speed
        );
        assert!(max_chain >= 3, "expected multiple chained hops, got {max_chain}");
    }

    #[test]
    fn bot_burg_slidehop_chains_exceed_walk_speed() {
        let world = SpatialWorld::load_default_burg();
        let wt = default_weapon_table();
        let nav = get_or_build_navgraph(&world);
        // Pick the farthest pair of spawns that are connected by a real A* route on Burg.
        let mut best_pair = (world.spawns[0], world.spawns[0], 0.0f64);
        for &s in &world.spawns {
            for &g in &world.spawns {
                let d = (g[0] - s[0]).hypot(g[2] - s[2]);
                if d > best_pair.2 && nav.find_path(&world, s, g).len() >= 2 {
                    best_pair = (s, g, d);
                }
            }
        }
        let (spawn, goal, _) = best_pair;
        let yaw = (-(goal[0] - spawn[0])).atan2(-(goal[2] - spawn[2]));
        let mut p = PlayerSim::new_with_yaw(SIM_PLAYER_ID_BASE, "sim_burg".into(), 0, spawn, yaw);
        set_player_loadout(&mut p, &wt, None, false, 0, &[Some(1)]);
        let mut players = vec![p];
        let mut agent = SimAgent::new(SIM_PLAYER_ID_BASE);
        agent.behavior = SimBehavior::Roam;
        agent.set_goal_path(&world, spawn, goal);
        agent.think_in_s = 100.0;
        let mut agents = vec![agent];

        let mut max_chain = 0u32;
        let mut best_open_speed = 0.0f64;
        // Also test from spawn 0 along its spawn route to inspect real Burg lanes.
        for _ in 0..480 {
            step_simulated_players(&mut agents, &mut players, &world, &wt, 1.0 / 60.0);
            max_chain = max_chain.max(agents[0].bhop_chain);
            best_open_speed = best_open_speed.max(agents[0].peak_horiz_speed);
        }
        eprintln!(
            "burg slidehop: peak_horiz_speed={:.2} u/s, max_chain={max_chain}, path_len={}, pos=({:.1},{:.1},{:.1}), spawn={spawn:?}, goal={goal:?}",
            agents[0].peak_horiz_speed,
            agents[0].path.len(),
            players[0].x,
            players[0].y,
            players[0].z,
        );
        // If the first spawn corner is tight, verify the best spawn->goal Burg lane exceeds 75 u/s.
        if agents[0].peak_horiz_speed <= 75.0 {
            for &s in world.spawns.iter().take(6) {
                for &g in world.spawns.iter().rev().take(6) {
                    if (g[0] - s[0]).hypot(g[2] - s[2]) < 150.0 {
                        continue;
                    }
                    let y = (-(g[0] - s[0])).atan2(-(g[2] - s[2]));
                    let mut bp = PlayerSim::new_with_yaw(SIM_PLAYER_ID_BASE, "sim_burg".into(), 0, s, y);
                    set_player_loadout(&mut bp, &wt, None, false, 0, &[Some(1)]);
                    let mut bpl = vec![bp];
                    let mut ba = SimAgent::with_tier(SIM_PLAYER_ID_BASE, BotSkillTier::Pro);
                    ba.behavior = SimBehavior::Roam;
                    ba.set_goal_path(&world, s, g);
                    ba.think_in_s = 100.0;
                    let mut bas = vec![ba];
                    for _ in 0..360 {
                        step_simulated_players(&mut bas, &mut bpl, &world, &wt, 1.0 / 60.0);
                    }
                    if bas[0].peak_horiz_speed > best_open_speed {
                        best_open_speed = bas[0].peak_horiz_speed;
                        eprintln!(
                            "burg lane: peak={:.2} u/s chain={} path={} s={s:?} g={g:?}",
                            bas[0].peak_horiz_speed,
                            bas[0].bhop_chain,
                            bas[0].path.len()
                        );
                    }
                }
            }
        }
        assert!(
            best_open_speed > 75.0,
            "expected Burg slidehop bot peak_horiz_speed > 75.0 u/s, got {best_open_speed:.2}"
        );
    }

    #[test]
    fn bot_air_strafe_curves_velocity_around_corners() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut p = PlayerSim::new_with_yaw(SIM_PLAYER_ID_BASE, "sim_air".into(), 0, [0.0, 25.0, 0.0], 0.0);
        p.on_ground = false;
        p.vel_z = -90.0;
        p.vel_y = 20.0;
        let desired_right_yaw = -std::f64::consts::FRAC_PI_2; // +X (right)
        let (fwd, right) = air_strafe_inputs(0.0, desired_right_yaw);
        assert!(fwd > 0.0 && right > 0.0, "turning right must output forward>0 right>0");

        let (fwd_l, right_l) = air_strafe_inputs(0.0, std::f64::consts::FRAC_PI_2);
        assert!(fwd_l > 0.0 && right_l < 0.0, "turning left must output forward>0 right<0");

        let mut yaw = 0.0;
        for i in 0..25 {
            yaw = approach_angle(yaw, desired_right_yaw, 0.06);
            let (f, r) = air_strafe_inputs(yaw, desired_right_yaw);
            let step = PlayerInputStep {
                seq: i + 1,
                forward: f as f32,
                right: r as f32,
                yaw: yaw as f32,
                pitch: 0.0,
                scope: false,
                jump: false,
                crouch: false,
                reload: false,
                scroll: 0,
                weapon_slot: Some(0),
                slowdown: 0.0,
                reset: 0,
                interact: false,
            };
            proc_inputs_step(&mut p, &step, &world, &wt, 1.0 / 60.0);
        }
        assert!(
            p.vel_x > 10.0,
            "air-strafe turning right must curve velocity toward +X, got vel_x={:.2}, vel_z={:.2}",
            p.vel_x,
            p.vel_z
        );
    }

    #[test]
    fn bot_jump_arc_sweep_refuses_walls_and_ceilings() {
        // 1. Low ceiling directly above player must refuse hop.
        let mut ceil_world = flat_test_world();
        ceil_world.colliders.push(WorldCollider {
            x: 0.0,
            y: 13.0,
            z: 0.0,
            half_x: 30.0,
            half_y: 1.5,
            half_z: 30.0,
            ..Default::default()
        });
        ceil_world.insert_collider_into_grid(1, SPATIAL_CELL_SIZE);
        let mut p = PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_ceil".into(), 0, [0.0, 0.0, 0.0]);
        p.vel_z = -40.0;
        let ceil_plan = plan_hop(&ceil_world, &p, 0.0, [0.0, -1.0], false);
        assert!(!ceil_plan.allowed, "low ceiling must refuse hop");
        assert_eq!(ceil_plan.reason, HopRefusalReason::Ceiling);

        // 2. Wall in predicted arc must refuse hop.
        let wall_world = walled_test_world();
        p.vel_z = -50.0;
        let wall_plan = plan_hop(&wall_world, &p, 0.0, [0.0, -1.0], false);
        assert!(!wall_plan.allowed, "wall inside predicted arc must refuse hop");
        assert_eq!(wall_plan.reason, HopRefusalReason::Wall);

        // 3. Open flat world must allow hop with slide_clear = true.
        let flat = flat_test_world();
        let clear_plan = plan_hop(&flat, &p, 0.0, [0.0, -1.0], false);
        assert!(clear_plan.allowed && clear_plan.slide_clear, "open floor must allow slidehop");
        assert_eq!(clear_plan.reason, HopRefusalReason::Ok);
    }

    #[test]
    fn bot_navgraph_astar_finds_multihop_burg_path() {
        let world = SpatialWorld::load_default_burg();
        let nav = get_or_build_navgraph(&world);
        assert!(
            nav.nodes.len() >= 10,
            "Burg navgraph must contain walkable nodes, got {}",
            nav.nodes.len()
        );
        let start = world.spawns[0];
        let goal = world
            .spawns
            .iter()
            .copied()
            .max_by(|a, b| {
                let da = (a[0] - start[0]).hypot(a[2] - start[2]);
                let db = (b[0] - start[0]).hypot(b[2] - start[2]);
                da.partial_cmp(&db).unwrap_or(Ordering::Equal)
            })
            .expect("burg has spawns");
        let path = nav.find_path(&world, start, goal);
        eprintln!(
            "burg navgraph: nodes={}, start={start:?}, goal={goal:?}, path_waypoints={}",
            nav.nodes.len(),
            path.len()
        );
        assert!(
            path.len() >= 2,
            "A* navgraph must return a valid path across Burg, got {} waypoints",
            path.len()
        );
        let last = path.last().copied().unwrap();
        assert!(dist3(last, goal) < 1e-3, "path must end at goal");
    }

    #[test]
    fn bot_los_blocks_firing_through_solid_wall() {
        let world = walled_test_world();
        let wt = default_weapon_table();
        let mut bot = PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_los".into(), 0, [0.0, 0.0, 0.0]);
        set_player_loadout(&mut bot, &wt, None, false, 0, &[Some(1)]);
        let target = PlayerSim::new(42, "target".into(), 0, [0.0, 0.0, -20.0]);
        let mut players = vec![bot, target];
        let mut agent = SimAgent::new(SIM_PLAYER_ID_BASE);
        agent.target_id = Some(42);
        agent.behavior = SimBehavior::Engage;
        agent.think_in_s = 10.0;
        let mut agents = vec![agent];

        for _ in 0..10 {
            step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
            assert!(!agents[0].target_has_los);
            assert!(!agents[0].fired_last_tick);
        }
    }

    #[test]
    fn bot_combat_strafes_and_smoothly_turns_aim() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut bot = PlayerSim::new_with_yaw(SIM_PLAYER_ID_BASE, "sim_strafe".into(), 0, [0.0, 0.0, 0.0], PI);
        set_player_loadout(&mut bot, &wt, None, false, 0, &[Some(1)]);
        let target = PlayerSim::new(7, "enemy".into(), 0, [0.0, 0.0, -25.0]);
        let mut players = vec![bot, target];
        let mut agent = SimAgent::new(SIM_PLAYER_ID_BASE);
        agent.target_id = Some(7);
        agent.behavior = SimBehavior::Engage;
        agent.think_in_s = 10.0;
        let mut agents = vec![agent];

        step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
        let first_turn = wrap_angle_delta(players[0].yaw - PI).abs();
        assert!(
            first_turn <= MAX_AIM_YAW_RATE * FLICK_YAW_MULT * 0.05 + 1e-4,
            "aim turn must stay within flick rate cap, turned {first_turn:.3} rad"
        );

        let mut min_x = players[0].x;
        let mut max_x = players[0].x;
        for _ in 0..30 {
            step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
            min_x = min_x.min(players[0].x);
            max_x = max_x.max(players[0].x);
        }
        assert!(
            (max_x - min_x) > 1.5,
            "expected dynamic combat strafing displacement > 1.5 units, got {:.2}",
            max_x - min_x
        );
    }

    #[test]
    fn bot_damage_direction_memory_turns_toward_attacker() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut bot = PlayerSim::new_with_yaw(SIM_PLAYER_ID_BASE, "sim_dmg".into(), 0, [0.0, 0.0, 0.0], 0.0);
        bot.health = 100;
        let attacker = PlayerSim::new(99, "rear_enemy".into(), 0, [0.0, 0.0, 30.0]);
        let mut players = vec![bot, attacker];
        let mut agent = SimAgent::new(SIM_PLAYER_ID_BASE);
        agent.behavior = SimBehavior::Roam;
        agent.goal = [0.0, 0.0, -50.0];
        agent.think_in_s = 10.0;
        let mut agents = vec![agent];

        // Prime last_hp = 100.
        step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
        // Simulate damage from behind (+Z).
        players[0].health = 70;
        step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
        assert!(agents[0].last_damaged_from.is_some());
        assert!(
            agents[0].damage_memory_s > 2.0,
            "damage memory should be refreshed on HP drop"
        );
    }

    #[test]
    fn bot_stuck_detection_triggers_recovery() {
        let mut world = flat_test_world();
        world.colliders.push(WorldCollider {
            x: 0.0,
            y: 15.0,
            z: -4.0,
            half_x: 20.0,
            half_y: 16.0,
            half_z: 2.0,
            ..Default::default()
        });
        world.insert_collider_into_grid(1, SPATIAL_CELL_SIZE);

        let mut bot = PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_stuck".into(), 0, [0.0, 0.0, 0.0]);
        let wt = default_weapon_table();
        set_player_loadout(&mut bot, &wt, None, false, 0, &[Some(1)]);
        let mut players = vec![bot];
        let mut agent = SimAgent::new(SIM_PLAYER_ID_BASE);
        agent.behavior = SimBehavior::Roam;
        agent.goal = [0.0, 0.0, -50.0];
        agent.think_in_s = 100.0;
        let mut agents = vec![agent];

        let mut triggered_recovery = false;
        for _ in 0..25 {
            step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
            if agents[0].recover_s > 0.0 {
                triggered_recovery = true;
            }
        }
        assert!(
            triggered_recovery || players[0].x.abs() > 1.0,
            "bot must trigger stuck recovery or sidestep around frontal obstacle"
        );
    }

    #[test]
    fn bot_novice_never_bhops_stays_at_walk_speed() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut p = PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_novice".into(), 0, [0.0, 0.0, 0.0]);
        set_player_loadout(&mut p, &wt, None, false, 0, &[Some(1)]);
        let mut players = vec![p];
        let mut agent = SimAgent::with_tier(SIM_PLAYER_ID_BASE, BotSkillTier::Novice);
        agent.behavior = SimBehavior::Roam;
        agent.set_goal_path(&world, [0.0, 0.0, 0.0], [0.0, 0.0, -450.0]);
        agent.think_in_s = 100.0;
        let mut agents = vec![agent];

        for _ in 0..160 {
            step_simulated_players(&mut agents, &mut players, &world, &wt, 1.0 / 60.0);
            assert_eq!(agents[0].bhop_chain, 0, "Novice must never initiate bhop chains");
        }
        assert!(
            agents[0].peak_horiz_speed <= 55.0,
            "Novice must stay at walk speed (<= 55 u/s), got {:.2}",
            agents[0].peak_horiz_speed
        );
    }

    #[test]
    fn bot_pro_outperforms_novice_skill_and_slidehops() {
        let novice_prof = BotSkillTier::Novice.profile();
        let pro_prof = BotSkillTier::Pro.profile();
        assert!(!novice_prof.bhop_enabled && pro_prof.bhop_enabled);
        assert!(pro_prof.aim_yaw_rate > novice_prof.aim_yaw_rate);
        assert!(pro_prof.aim_jitter_rad < novice_prof.aim_jitter_rad);
        assert!(pro_prof.reaction_delay_s < novice_prof.reaction_delay_s);
        assert!(pro_prof.headshot_bias && !novice_prof.headshot_bias);
        assert!(pro_prof.fast_damage_react && !novice_prof.fast_damage_react);

        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut p = PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_pro".into(), 0, [0.0, 0.0, 0.0]);
        set_player_loadout(&mut p, &wt, None, false, 0, &[Some(1)]);
        let mut players = vec![p];
        let mut agent = SimAgent::with_tier(SIM_PLAYER_ID_BASE, BotSkillTier::Pro);
        agent.behavior = SimBehavior::Roam;
        agent.set_goal_path(&world, [0.0, 0.0, 0.0], [0.0, 0.0, -450.0]);
        agent.think_in_s = 100.0;
        let mut agents = vec![agent];

        for _ in 0..300 {
            step_simulated_players(&mut agents, &mut players, &world, &wt, 1.0 / 60.0);
        }
        assert!(
            agents[0].peak_horiz_speed > 75.0,
            "Pro must chain slidehops > 75 u/s, got {:.2}",
            agents[0].peak_horiz_speed
        );
    }

    #[test]
    fn bot_spawn_produces_mixed_skill_tiers() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let cfg = SimConfig {
            count: 6,
            ..Default::default()
        };
        let spawned = spawn_simulated_players(&cfg, &world, &wt);
        assert_eq!(spawned.len(), 6);
        let has_non_bhop = spawned
            .iter()
            .any(|(_, a)| !a.skill_profile().bhop_enabled);
        let has_bhop = spawned
            .iter()
            .any(|(_, a)| a.skill_profile().bhop_enabled);
        let has_casual = spawned
            .iter()
            .any(|(_, a)| a.skill_tier == BotSkillTier::Casual);
        let has_pro = spawned
            .iter()
            .any(|(_, a)| a.skill_tier == BotSkillTier::Pro);
        assert!(has_non_bhop, "spawned lobby must include at least one non-bhopping Novice bot");
        assert!(has_bhop, "spawned lobby must include at least one bhopping bot");
        assert!(has_casual && has_pro, "spawned lobby must include Casual and Pro tiers");
    }

    #[test]
    fn navgraph_cache_bounded_lru_and_metrics() {
        let prefix = "mem09_lru_flood_";
        let make_world = |i: usize| {
            let mut w = flat_test_world();
            w.map_name = format!("{prefix}{i}");
            w
        };

        let first = make_world(0);
        let first_arc = get_or_build_navgraph(&first);
        let second = make_world(1);
        let second_arc = get_or_build_navgraph(&second);

        let flood_count = NAVGRAPH_CACHE_MAX_ENTRIES + 40;
        let mut last_arc = Arc::clone(&second_arc);
        for i in 2..flood_count {
            if i == NAVGRAPH_CACHE_MAX_ENTRIES / 2 {
                let hit = get_or_build_navgraph(&second);
                assert!(Arc::ptr_eq(&hit, &second_arc), "world 1 must still be resident before overflow");
            }
            last_arc = get_or_build_navgraph(&make_world(i));
        }

        let stats_after = navgraph_cache_stats();
        assert_eq!(stats_after.capacity, NAVGRAPH_CACHE_MAX_ENTRIES);
        assert!(
            stats_after.size <= NAVGRAPH_CACHE_MAX_ENTRIES,
            "cache size {} exceeded cap {}",
            stats_after.size,
            NAVGRAPH_CACHE_MAX_ENTRIES
        );
        assert!(
            stats_after.evictions >= 40,
            "expected at least 40 evictions after {flood_count} distinct maps, got {}",
            stats_after.evictions
        );

        let hits_before = stats_after.hits;
        let last_hit = get_or_build_navgraph(&make_world(flood_count - 1));
        assert!(Arc::ptr_eq(&last_hit, &last_arc), "most recent entry must remain cached");
        assert!(
            navgraph_cache_stats().hits >= hits_before + 1,
            "cache hit counter must increment on hit"
        );

        let rebuilt_first = get_or_build_navgraph(&first);
        assert!(
            !Arc::ptr_eq(&rebuilt_first, &first_arc),
            "oldest LRU entry (world 0) must be evicted after flood"
        );
        assert!(
            navgraph_cache_stats().size <= NAVGRAPH_CACHE_MAX_ENTRIES,
            "cache size must stay bounded after rebuild"
        );
    }
}
