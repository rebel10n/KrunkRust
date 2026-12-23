//! Server-driven simulated players ("lots of servers imulation").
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
//! - **v10 slidehopping**: crouch-landing + jump-chaining along roam and chase paths.
//! - **LOS / wall occlusion**: raycasts against `SpatialWorld` colliders so bots never
//!   fire through solid walls and actively peek around corners when occluded.
//! - **Strafe-dodging & jump-peeking**: dynamic A/D strafing with periodic jump-peeks.
//! - **Lead-prediction aiming**: velocity-led target tracking with capped turn rates.
//! - **Stuck recovery**: detects stalled movement, jumps, sidesteps, and repicks goals.
//! - **Ammo/reload & low-HP retreat**: reloads when dry or safe and retreats when critical.
//! - **Neural blending**: evaluates `BotPolicyNet` every tick and blends its outputs
//!   with the tactical controller; optionally records `.krdemo` frames when
//!   `KR_BOT_RECORD_DIR` is set.

use crate::bot_nn::{global_policy, BotAction, BotObservation, DemoRecorder};
use crate::sim::{
    proc_inputs_step, ray_collider_hitscan, resolve_hitscan_at, set_player_loadout,
    weapon_fire_direction, PlayerInputStep, PlayerSim, SpatialWorld, WeaponDef,
};
use std::f64::consts::PI;
use std::sync::{Mutex, OnceLock};

/// Name prefix for simulated players, so a scoreboard makes the origin obvious.
pub const SIM_NAME_PREFIX: &str = "sim_";

/// Maximum yaw turn rate in radians/second (prevents robotic instant 180-deg snaps).
pub const MAX_AIM_YAW_RATE: f64 = 7.5;
/// Maximum pitch turn rate in radians/second.
pub const MAX_AIM_PITCH_RATE: f64 = 5.5;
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

/// Whether a player is one of the server-driven simulated players.
///
/// The check is on the id range the simulated players live in, not on the name, so a
/// client that renames itself cannot masquerade as a simulated player.
pub fn is_simulated_player(player: &PlayerSim) -> bool {
    player.id >= SIM_PLAYER_ID_BASE
}

/// The lowest simulated player id. Human player ids are allocated from 1 upwards.
pub const SIM_PLAYER_ID_BASE: u32 = 900_000;

/// Behaviour state of one simulated player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimBehavior {
    /// Moving toward a chosen spawn/roam point (slidehopping when clear).
    Roam,
    /// Aiming, strafing, peeking, and firing at a target player.
    Engage,
    /// Reloading (backing off/seeking cover).
    Reload,
    /// Backing off when HP is critical.
    Retreat,
}

/// Per-player simulation control state.
#[derive(Debug, Clone)]
pub struct SimAgent {
    /// Server-side player id this agent drives.
    pub player_id: u32,
    /// Current behaviour.
    pub behavior: SimBehavior,
    /// Target player id when engaging.
    pub target_id: Option<u32>,
    /// Whether the current target had clear LOS on the most recent check.
    pub target_has_los: bool,
    /// World-space point the player is walking toward while roaming.
    pub goal: [f64; 3],
    /// Seconds until the next behaviour re-evaluation.
    pub think_in_s: f64,
    /// Seconds until the next shot.
    pub fire_cooldown_s: f64,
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
    /// Seconds the agent has held crouch during current ground slide.
    pub slide_crouch_s: f64,
    /// Last sampled world position for stuck detection.
    pub last_pos: [f64; 3],
    /// Accumulated seconds spent stalled while attempting to move.
    pub stuck_s: f64,
    /// Remaining seconds in stuck recovery maneuver.
    pub recover_s: f64,
    /// Strafe direction chosen for stuck recovery (`-1.0` or `+1.0`).
    pub recover_strafe: f64,
    /// Last tick's neural-blended shot flag (true only when LOS and cooldown allow).
    pub fired_last_tick: bool,
    /// Previous tick's horizontal speed (diagnostic / test friendly).
    pub last_horiz_speed: f64,
    /// Whether `last_pos` has been initialized.
    pos_initialized: bool,
}

impl SimAgent {
    /// Create an agent for `player_id` with a deterministic seed.
    pub fn new(player_id: u32) -> Self {
        let mut s = Self {
            player_id,
            behavior: SimBehavior::Roam,
            target_id: None,
            target_has_los: false,
            goal: [0.0, 0.0, 0.0],
            think_in_s: 0.0,
            fire_cooldown_s: 0.0,
            rng_state: 0x9E37_79B9_7F4A_7C15u64
                ^ u64::from(player_id).wrapping_mul(0x2545_F491_4F6C_DD1D),
            weapon_slot: 0,
            strafe_dir: 1.0,
            strafe_timer_s: 0.5,
            strafe_phase: 0.0,
            jump_peek_cooldown_s: 1.1,
            slide_crouch_s: 0.0,
            last_pos: [0.0; 3],
            stuck_s: 0.0,
            recover_s: 0.0,
            recover_strafe: 1.0,
            fired_last_tick: false,
            last_horiz_speed: 0.0,
            pos_initialized: false,
        };
        s.strafe_dir = if s.next_rand() >= 0.5 { 1.0 } else { -1.0 };
        s.strafe_phase = s.next_rand() * std::f64::consts::TAU;
        s.jump_peek_cooldown_s = 0.7 + s.next_rand() * 0.9;
        s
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
        out.push((player, SimAgent::new(id)));
    }
    out
}

/// Pick a fresh roam waypoint that differs from the current position when possible.
fn pick_roam_goal(agent: &mut SimAgent, player: &PlayerSim, world: &SpatialWorld) {
    if world.spawns.is_empty() {
        return;
    }
    let len = world.spawns.len();
    if len == 1 {
        agent.goal = world.spawns[0];
        return;
    }
    let start = (agent.next_rand() * len as f64) as usize;
    for offset in 0..len {
        let cand = world.spawns[(start + offset) % len];
        let d = (cand[0] - player.x).hypot(cand[2] - player.z);
        if d > 5.0 {
            agent.goal = cand;
            return;
        }
    }
    agent.goal = world.spawns[start.min(len - 1)];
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

    if let Some((target_id, _)) = best_los {
        agent.target_id = Some(target_id);
        agent.target_has_los = true;
        let hp_ratio = (player.health as f64) / (player.max_health.max(1) as f64);
        if player.reload_timer > 0.0 {
            agent.behavior = SimBehavior::Reload;
        } else if hp_ratio <= LOW_HP_RETREAT_RATIO {
            agent.behavior = SimBehavior::Retreat;
        } else {
            agent.behavior = SimBehavior::Engage;
        }
        return;
    }

    if let Some((target_id, _)) = best_occ {
        agent.target_id = Some(target_id);
        agent.target_has_los = false;
        let hp_ratio = (player.health as f64) / (player.max_health.max(1) as f64);
        if player.reload_timer > 0.0 {
            agent.behavior = SimBehavior::Reload;
        } else if hp_ratio <= LOW_HP_RETREAT_RATIO {
            agent.behavior = SimBehavior::Retreat;
        } else {
            agent.behavior = SimBehavior::Engage;
        }
        return;
    }

    // Nobody nearby: roam to a spawn point far enough to slidehop toward.
    agent.target_id = None;
    agent.target_has_los = false;
    pick_roam_goal(agent, player, world);
    agent.behavior = SimBehavior::Roam;
}

/// Compute lead-predicted aim `(yaw, pitch)` toward `target` from `player`.
fn lead_aim_angles(player: &PlayerSim, target: &PlayerSim) -> (f64, f64, f64) {
    let origin = player.eye_pos();
    let base_dx = target.x - origin[0];
    let base_dz = target.z - origin[2];
    let dist = (base_dx * base_dx + base_dz * base_dz).sqrt().max(0.001);
    let lead_s = (dist / 160.0).clamp(0.02, 0.22);

    let pred_x = target.x + target.vel_x * lead_s;
    let pred_y = target.y + target.adjusted_height() * 0.78 + target.vel_y * lead_s * 0.4;
    let pred_z = target.z + target.vel_z * lead_s;

    let dx = pred_x - origin[0];
    let dy = pred_y - origin[1];
    let dz = pred_z - origin[2];
    let horiz = (dx * dx + dz * dz).sqrt().max(0.001);
    let yaw = (-dx).atan2(-dz);
    let pitch = (dy / horiz).clamp(-0.78, 0.78);
    (yaw, pitch, dist)
}

/// Compute desired v10 slidehop `(jump, crouch)` for momentum building while moving.
fn slidehop_inputs(agent: &mut SimAgent, player: &PlayerSim, wants_speed: bool, dt: f64) -> (bool, bool) {
    if !wants_speed {
        agent.slide_crouch_s = 0.0;
        return (false, false);
    }

    let horiz_speed = player.vel_x.hypot(player.vel_z);
    if player.on_ground {
        if player.slide_timer > 0.0 {
            agent.slide_crouch_s += dt;
            // After a short slide beat (or when already fast), chain-jump out of the slide!
            if agent.slide_crouch_s >= 0.04 || horiz_speed > 20.0 {
                agent.slide_crouch_s = 0.0;
                (true, false)
            } else {
                (false, true)
            }
        } else {
            // Launch into a hop with crouch released so `can_slide` stays true.
            agent.slide_crouch_s = 0.0;
            (true, false)
        }
    } else if player.vel_y <= 0.0 {
        // Descending: hold crouch so crouch-landing fires `PLAYER_SLIDE_VEL_MLT`.
        (false, true)
    } else {
        // Ascending: release crouch so `can_slide` resets before landing.
        (false, false)
    }
}

/// Advance every simulated player by one fixed step.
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
    let dt = dt.clamp(0.0, 0.1);
    let policy = global_policy();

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
            agent.fired_last_tick = false;
            agent.pos_initialized = false;
            continue;
        }

        agent.fired_last_tick = false;
        agent.think_in_s -= dt;
        agent.fire_cooldown_s -= dt;
        agent.strafe_timer_s -= dt;
        agent.jump_peek_cooldown_s -= dt;
        agent.strafe_phase = (agent.strafe_phase + dt * 2.8) % std::f64::consts::TAU;

        if agent.strafe_timer_s <= 0.0 {
            agent.strafe_dir = -agent.strafe_dir;
            agent.strafe_timer_s = 0.35 + agent.next_rand() * 0.55;
        }

        if agent.think_in_s <= 0.0 {
            think(agent, &players[idx], players, world);
            agent.think_in_s = 0.20 + agent.next_rand() * 0.25;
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
                let (aim_yaw, aim_pitch, dist) = lead_aim_angles(&players[idx], t);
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
            let trying_to_move = agent.behavior != SimBehavior::Reload || self_hp_ratio <= LOW_HP_RETREAT_RATIO;
            if trying_to_move && moved < STUCK_MOVE_EPS * (dt / 0.05).max(0.25) {
                agent.stuck_s += dt;
                if agent.stuck_s >= STUCK_TRIGGER_S && agent.recover_s <= 0.0 {
                    agent.recover_s = 0.6;
                    agent.stuck_s = 0.0;
                    // Sidestep toward the clearer lateral ray (index 2=right, index 6=left).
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
        agent.last_pos = [self_x, self_y, self_z];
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

        // Compute goal vector for observation & roaming.
        let gdx = agent.goal[0] - self_x;
        let gdy = agent.goal[1] - self_y;
        let gdz = agent.goal[2] - self_z;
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

        // Build 48-feature observation vector and evaluate the zero-alloc CPU MLP.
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
                .map(|s| [
                    (s.0[0] - self_x) as f32,
                    (s.0[1] - self_y) as f32,
                    (s.0[2] - self_z) as f32,
                ])
                .unwrap_or([0.0; 3]),
            enemy_rel_vel: target_snapshot
                .as_ref()
                .map(|s| [
                    (s.1[0] - self_vx) as f32,
                    (s.1[1] - self_vy) as f32,
                    (s.1[2] - self_vz) as f32,
                ])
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

        match agent.behavior {
            SimBehavior::Roam => {
                if goal_dist < 3.0 {
                    pick_roam_goal(agent, &players[idx], world);
                } else {
                    desired_yaw = goal_yaw;
                    desired_pitch = 0.0;
                    forward = 1.0;
                    // Slidehop while roaming along clear paths.
                    let clear_ahead = rays_8[0] > 0.25;
                    let (sh_jump, sh_crouch) = slidehop_inputs(agent, &players[idx], clear_ahead, dt);
                    jump = sh_jump || (nn_act.jump && clear_ahead);
                    crouch = sh_crouch;
                    if !clear_ahead {
                        right = if rays_8[2] >= rays_8[6] { 1.0 } else { -1.0 };
                    } else {
                        right = (f64::from(nn_act.move_x) * 0.25).clamp(-0.35, 0.35);
                    }
                }
            }
            SimBehavior::Engage => {
                if let Some((_, _, aim_yaw, aim_pitch, dist, los, _)) = target_snapshot {
                    desired_yaw = aim_yaw + f64::from(nn_act.aim_dyaw) * 0.08;
                    desired_pitch = (aim_pitch + f64::from(nn_act.aim_dpitch) * 0.05).clamp(-0.78, 0.78);

                    let yaw_err = wrap_angle_delta(aim_yaw - self_yaw).abs();
                    if los {
                        // Dynamic A/D strafe dodging blended with neural strafe bias.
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
                        right = strafe_sign;

                        // Maintain ideal engagement range with slight forward/back weave.
                        forward = if dist > 32.0 {
                            0.65
                        } else if dist < 10.0 {
                            -0.6
                        } else {
                            (f64::from(nn_act.move_z) * 0.25).clamp(-0.35, 0.35)
                        };

                        // Periodic jump-peeking during gunfights.
                        if self_on_ground && (agent.jump_peek_cooldown_s <= 0.0 || nn_act.jump) {
                            jump = true;
                            agent.jump_peek_cooldown_s = 0.8 + agent.next_rand() * 0.9;
                        } else if !self_on_ground && self_vy <= 0.0 {
                            crouch = true;
                        }

                        // Strict LOS + aim alignment + fire cooldown gate.
                        can_shoot = agent.fire_cooldown_s <= 0.0 && yaw_err < 0.38;
                    } else {
                        // Wall occludes target: do NOT shoot. Actively strafe-peek around corner!
                        let peek_dir = if rays_8[2] >= rays_8[6] { 1.0 } else { -1.0 };
                        right = peek_dir;
                        forward = 0.85;
                        let (sh_jump, sh_crouch) = slidehop_inputs(agent, &players[idx], rays_8[0] > 0.3, dt);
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
                // Strafe and backpedal while reloading so we are harder to hit.
                forward = -0.65;
                right = agent.strafe_dir * 0.9;
                can_shoot = false;
            }
            SimBehavior::Retreat => {
                if let Some((_, _, aim_yaw, aim_pitch, _, los, _)) = target_snapshot {
                    desired_yaw = aim_yaw;
                    desired_pitch = aim_pitch * 0.6;
                    forward = -0.9;
                    right = if rays_8[2] >= rays_8[6] { 0.85 } else { -0.85 };
                    let (sh_jump, sh_crouch) = slidehop_inputs(agent, &players[idx], true, dt);
                    jump = sh_jump;
                    crouch = sh_crouch;
                    // Return defensive fire only with clear LOS and close aim alignment.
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
            jump = self_on_ground;
            right = agent.recover_strafe;
            forward = if rays_8[0] < 0.2 { -0.6 } else { 0.7 };
            if self_air_time > 0.0 && self_vy <= 0.0 {
                crouch = true;
            }
        }

        // Apply angular-velocity-capped human-like aim tracking (no instant 180-deg snaps).
        let yaw = approach_angle(self_yaw, desired_yaw, MAX_AIM_YAW_RATE * dt);
        let pitch = approach_angle(self_pitch, desired_pitch, MAX_AIM_PITCH_RATE * dt).clamp(-0.78, 0.78);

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
        agent.last_horiz_speed = player.vel_x.hypot(player.vel_z);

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
            agent.fire_cooldown_s = weapon.fire_cooldown_s;
            agent.fired_last_tick = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{default_weapon_table, WorldCollider, DEFAULT_DEATH_Y, SPATIAL_CELL_SIZE};
    use std::collections::HashMap;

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
        // Solid wall centered at z = -10 separating bot (0,0,0) from target (0,0,-20).
        // PLAYER_HEIGHT is 11.0, so make the wall 30 units tall.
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
        agent.think_in_s = 10.0; // keep current roam goal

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
        assert_eq!(
            agents[0].target_id,
            Some(1),
            "FFA bot (team=0) must acquire another team=0 target"
        );
        assert_eq!(agents[0].behavior, SimBehavior::Engage);

        // In team modes (team != 0), bots must still skip same-team players.
        let mut team_players = vec![
            PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_t1".into(), 1, [0.0, 0.0, 0.0]),
            PlayerSim::new(2, "ally_t1".into(), 1, [10.0, 0.0, 0.0]),
            PlayerSim::new(3, "enemy_t2".into(), 2, [30.0, 0.0, 0.0]),
        ];
        let mut team_agents = vec![SimAgent::new(SIM_PLAYER_ID_BASE)];
        team_agents[0].think_in_s = 0.0;
        step_simulated_players(&mut team_agents, &mut team_players, &world, &wt, 0.05);
        assert_eq!(
            team_agents[0].target_id,
            Some(3),
            "team=1 bot must skip team=1 ally and target team=2 enemy"
        );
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
        assert!(
            players[0].input_applied_this_tick,
            "step_simulated_players must set input_applied_this_tick = true to avoid double gravity"
        );
    }

    #[test]
    fn bot_slidehop_builds_horizontal_speed() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        let mut p = PlayerSim::new(SIM_PLAYER_ID_BASE, "sim_slide".into(), 0, [0.0, 0.0, 0.0]);
        set_player_loadout(&mut p, &wt, None, false, 0, &[Some(1)]);
        let mut players = vec![p];
        let mut agent = SimAgent::new(SIM_PLAYER_ID_BASE);
        agent.behavior = SimBehavior::Roam;
        agent.goal = [0.0, 0.0, -300.0];
        agent.think_in_s = 100.0;
        let mut agents = vec![agent];

        let mut max_speed = 0.0f64;
        let mut saw_slide_timer = false;
        for _ in 0..80 {
            step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
            let spd = players[0].vel_x.hypot(players[0].vel_z);
            if spd > max_speed {
                max_speed = spd;
            }
            if players[0].slide_timer > 0.0 {
                saw_slide_timer = true;
            }
        }
        assert!(
            saw_slide_timer || max_speed > 20.0,
            "expected v10 slidehop boost/speed build: saw_slide_timer={saw_slide_timer}, max_speed={max_speed:.2}"
        );
        assert!(
            players[0].z < -40.0,
            "expected bot to cover significant ground while slidehopping: z={:.2}",
            players[0].z
        );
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
            assert!(
                !agents[0].target_has_los,
                "solid wall at z=-10 must occlude LOS to target at z=-20"
            );
            assert!(
                !agents[0].fired_last_tick,
                "bot must NEVER fire through a solid wall"
            );
        }
    }

    #[test]
    fn bot_combat_strafes_and_smoothly_turns_aim() {
        let world = flat_test_world();
        let wt = default_weapon_table();
        // Start bot facing opposite direction (yaw = PI) from target at z = -25.
        let mut bot = PlayerSim::new_with_yaw(SIM_PLAYER_ID_BASE, "sim_strafe".into(), 0, [0.0, 0.0, 0.0], PI);
        set_player_loadout(&mut bot, &wt, None, false, 0, &[Some(1)]);
        let target = PlayerSim::new(7, "enemy".into(), 0, [0.0, 0.0, -25.0]);
        let mut players = vec![bot, target];
        let mut agent = SimAgent::new(SIM_PLAYER_ID_BASE);
        agent.target_id = Some(7);
        agent.behavior = SimBehavior::Engage;
        agent.think_in_s = 10.0;
        let mut agents = vec![agent];

        // First tick must NOT snap 180 degrees instantaneously.
        step_simulated_players(&mut agents, &mut players, &world, &wt, 0.05);
        let first_turn = wrap_angle_delta(players[0].yaw - PI).abs();
        assert!(
            first_turn <= MAX_AIM_YAW_RATE * 0.05 + 1e-4,
            "aim turn must be angular-velocity-capped, turned {first_turn:.3} rad on first 50ms tick"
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
    fn bot_stuck_detection_triggers_recovery() {
        let mut world = flat_test_world();
        // Place a tall wall directly in front of the bot at z = -2 so forward movement stalls.
        // PLAYER_HEIGHT is 11.0, so make the blocker 30 units tall so it cannot be jumped over.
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
            "bot must trigger stuck recovery or sidestep around frontal obstacle: x={:.2}, z={:.2}, stuck_s={:.2}",
            players[0].x,
            players[0].z,
            agents[0].stuck_s
        );
    }
}
