//! Authoritative server-side Krunker simulation ported 1:1 from `kr-sim` IDA bodies:
//! - `0xfe3030`: `proc_inputs_step` (movement, gravity, crouch, weapon fire)
//! - `0xff6c60`: `jump_heading` (`sincos(yaw)`)
//! - `0xff7ef0`: `slide_step` (slide vertical guard & timer)
//! - `0xff8e80`: `player_collides_world` (cylinder & AABB collision)
//! - `0xfd60f0`: `spatial_hash_cell_bounds` (spatial hash grid, `WorldObj` stride 368 B)
//! - `0x1002680`: `weapon_fire_direction` (`sincos(yaw + PI)`, `sincos(pitch)`)
//! - `0x100aa70`: `ray_aabb_hitscan` + player hitbox intersection
//! - `0x1010e10`: `srm_walljump_reflect` (SRM walljump/dash velocity reflection)
//! - `0x1036050`: `set_player_loadout` (weapons/ammos/reloads, default melee ID 12)
//! - `0x10416b0`: `reset_player_ammo` (`WeaponDef` stride 2696 B)
//! - `0x10566d0` / `0x1036830`: `ObjectiveZone` capture & ammo pickup

use kr_assets::map_loader::{
    load_custom_map_json, official_map_name, official_map_stem, try_load_map_by_index,
    try_load_map_by_name, official_map_index, ArenaMap, MapError, MapRamp, PREFAB_CYLINDER,
    PREFAB_OBJECTIVE,
};
use std::collections::{HashMap, VecDeque};
use std::f64::consts::FRAC_PI_2;

/// Maximum lag-compensation rewind window (`KrunkNative/shared/src/player.c:2993`: `GAME_STATE_HISTORY = 500 ms`).
pub const STATE_HISTORY_WINDOW_MS: u64 = 500;

/// Head band scale used by `combat_adjusted_height` (`KrunkNative/shared/src/player.c:33`:
/// `#define COMBAT_HEAD_SCALE 2.0f`; `player.c:3126-3130`: `height - COMBAT_HEAD_SCALE + COMBAT_HEAD_SCALE * head_mlt`).
pub const COMBAT_HEAD_SCALE: f64 = 2.0;

/// One timestamped player pose stored in `PlayerSim::state_history` (`player.c:3146` `player_store_state`,
/// `shared.h:1184-1194`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StoredPlayerState {
    pub time_ms: u64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub height: f64,
    pub adjusted_height: f64,
}

/// Exact binary Player struct size (`IDA 0x1035430`: `4616 * v7`).
pub const PLAYER_STRUCT_SIZE: usize = 4616;
/// Exact binary WorldObj struct stride (`IDA 0xfd60f0`: `368 * v7`).
pub const WORLD_OBJ_STRIDE: usize = 368;
/// Exact binary WeaponDef struct stride (`IDA 0x10416b0`, `0x1036050`: `2696 * v19`).
pub const WEAPON_DEF_STRIDE: usize = 2696;
/// Exact binary ClassDef struct stride (`IDA 0xff8e80`: `736 * class_index`).
pub const CLASS_DEF_STRIDE: usize = 736;
/// Default melee weapon ID appended by `set_player_loadout` (`IDA 0x1036050`: `v21[v15++] = 12`).
pub const DEFAULT_MELEE_WEAPON_ID: i64 = 12;

pub const PLAYER_RADIUS: f64 = kr_entity::world_types::PLAYER_RADIUS as f64;
pub const PLAYER_SCALE: f64 = 2.45;
pub const SPAWN_OCCUPIED_RADIUS: f64 = 2.0 * PLAYER_SCALE;
pub const PLAYER_HEIGHT: f64 = 11.0;
pub const PLAYER_EYE_HEIGHT: f64 = 9.5;
pub const CROUCH_HEIGHT: f64 = 7.5;
pub const CROUCH_EYE_HEIGHT: f64 = 6.5;
pub const SPATIAL_CELL_SIZE: f64 = 64.0;
pub const GRAVITY: f64 = 180.0;
pub const JUMP_VELOCITY: f64 = 52.0;
pub const MOVE_SPEED: f64 = 65.0;
pub const CROUCH_SPEED_MULT: f64 = 0.6;
pub const AIM_SLOW: f64 = 0.55;
pub const CLIMB_HEIGHT: f64 = 3.0;
pub const DEFAULT_DEATH_Y: f64 = -100.0;

/// Weapon table entry with exact IDA-recovered offsets (`WeaponDef` stride = 2696 B; `IDA 0x1036050`, `0x10416b0`)
/// and real ground-truth stats from `KrunkNative/shared/tests/data/v10/weapons.json`.
#[derive(Debug, Clone, Copy)]
pub struct WeaponDef {
    pub id: i64,
    pub name: &'static str,
    /// +160/+168: base magazine ammo
    pub ammo: Option<f64>,
    /// +720/+728: reserve ammo multiplier
    pub reserve_mult: Option<f64>,
    pub damage: i32,
    pub headshot_mult: f64,
    pub range: f64,
    pub fire_cooldown_s: f64,
    pub reload_time_s: f64,
    pub is_projectile: bool,
    /// Shipped `weapon.kill = ["", N]` base score override (`0` = default 50).
    pub kill_score: i32,
    /// Shipped `weapon.scope` (enables No Scope / Quick Scope rewards).
    pub scope: bool,
    /// Shipped `weapon.melee` (Execution 150 + Headshot 25).
    pub melee: bool,
    /// Shipped `weapon.aimSpd / 1000.0` seconds to transition hip <-> ADS.
    pub aim_speed_s: f64,
}

/// Canonical Krunker weapon table matching `KrunkNative/shared/tests/data/v10/weapons.json` (`list[0..15]`).
/// Note: Rocket Launcher (`id=8`) has `range: null` in JSON; `800.0` is retained for hitscan fallback.
pub fn default_weapon_table() -> Vec<WeaponDef> {
    vec![
        WeaponDef { id: 0, name: "Sniper Rifle", ammo: Some(3.0), reserve_mult: Some(4.0), damage: 100, headshot_mult: 1.5, range: 1000.0, fire_cooldown_s: 1.000, reload_time_s: 1.900, is_projectile: false, kill_score: 0, scope: true, melee: false, aim_speed_s: 0.120 },
        WeaponDef { id: 1, name: "Assault Rifle", ammo: Some(30.0), reserve_mult: Some(3.0), damage: 23, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.115, reload_time_s: 1.500, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.130 },
        WeaponDef { id: 2, name: "Pistol", ammo: Some(10.0), reserve_mult: Some(3.0), damage: 20, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.150, reload_time_s: 0.700, is_projectile: false, kill_score: 75, scope: false, melee: false, aim_speed_s: 0.110 },
        WeaponDef { id: 3, name: "Submachine Gun", ammo: Some(24.0), reserve_mult: Some(3.0), damage: 18, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.095, reload_time_s: 1.000, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.110 },
        WeaponDef { id: 4, name: "Revolver", ammo: Some(6.0), reserve_mult: Some(4.0), damage: 66, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.450, reload_time_s: 0.900, is_projectile: false, kill_score: 50, scope: false, melee: false, aim_speed_s: 0.110 },
        WeaponDef { id: 5, name: "Shotgun", ammo: Some(2.0), reserve_mult: Some(5.0), damage: 50, headshot_mult: 1.25, range: 160.0, fire_cooldown_s: 0.450, reload_time_s: 1.100, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.120 },
        WeaponDef { id: 6, name: "Machine Gun", ammo: Some(60.0), reserve_mult: Some(2.0), damage: 17, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.130, reload_time_s: 3.300, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.200 },
        WeaponDef { id: 7, name: "Semi Auto", ammo: Some(8.0), reserve_mult: Some(4.0), damage: 35, headshot_mult: 1.5, range: 1000.0, fire_cooldown_s: 0.150, reload_time_s: 1.200, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.120 },
        WeaponDef { id: 8, name: "Rocket Launcher", ammo: Some(3.0), reserve_mult: Some(4.0), damage: 25, headshot_mult: 1.0, range: 800.0, fire_cooldown_s: 0.320, reload_time_s: 1.500, is_projectile: true, kill_score: 75, scope: false, melee: false, aim_speed_s: 0.200 },
        WeaponDef { id: 9, name: "Akimbo Uzi", ammo: Some(32.0), reserve_mult: Some(3.0), damage: 16, headshot_mult: 1.5, range: 500.0, fire_cooldown_s: 0.070, reload_time_s: 1.200, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.120 },
        WeaponDef { id: 10, name: "Desert Eagle", ammo: Some(7.0), reserve_mult: Some(4.0), damage: 45, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.450, reload_time_s: 1.000, is_projectile: false, kill_score: 50, scope: false, melee: false, aim_speed_s: 0.110 },
        WeaponDef { id: 11, name: "Alien Blaster", ammo: Some(4.0), reserve_mult: Some(4.0), damage: 45, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.170, reload_time_s: 1.500, is_projectile: false, kill_score: 50, scope: false, melee: false, aim_speed_s: 0.120 },
        WeaponDef { id: 12, name: "Combat Knife", ammo: None, reserve_mult: None, damage: 50, headshot_mult: 1.0, range: 15.0, fire_cooldown_s: 0.250, reload_time_s: 0.0, is_projectile: false, kill_score: 0, scope: false, melee: true, aim_speed_s: 0.100 },
        WeaponDef { id: 13, name: "Crossbow", ammo: Some(1.0), reserve_mult: Some(6.0), damage: 100, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.150, reload_time_s: 0.900, is_projectile: true, kill_score: 75, scope: false, melee: false, aim_speed_s: 0.120 },
        WeaponDef { id: 14, name: "Famas", ammo: Some(24.0), reserve_mult: Some(3.0), damage: 28, headshot_mult: 1.5, range: 900.0, fire_cooldown_s: 0.330, reload_time_s: 1.500, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.130 },
    ]
}

/// Authoritative server player state with exact IDA-recovered field offsets (`4,616 B = 0x1208`).
#[derive(Debug, Clone)]
pub struct PlayerSim {
    pub id: u32,
    pub name: String,
    pub team: u8,
    // +680/+688/+696: weapons: Vec<i64> (default melee ID 12; IDA 0x1036050)
    pub weapons: Vec<i64>,
    // +752/+760/+768: ammos: Vec<f64> (IDA 0x10416b0)
    pub ammos: Vec<f64>,
    // +776/+784/+792: max_ammos: Vec<f64> (IDA 0x10416b0)
    pub max_ammos: Vec<f64>,
    // +800/+808/+816: reloads: Vec<f64> (IDA 0x10416b0)
    pub reloads: Vec<f64>,
    // +3200: class_index: i64 (class table stride 736 B; IDA 0xff8e80)
    pub class_index: i64,
    // +3472, +3480, +3488: world position (IDA 0xff8e80, 0x1002680)
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Last spawn position assigned to this player (used by explicit input reset).
    pub spawn_pos: [f64; 3],
    // +3504: ground_y / prev_y (IDA 0xff7ef0 line 130)
    pub ground_y: f64,
    // +3512, +3520, +3528: velocity vector (IDA 0xff7ef0 lines 132, 802)
    pub vel_x: f64,
    pub vel_y: f64,
    pub vel_z: f64,
    // +3544: yaw in radians (IDA 0xff6c60, 0x1002680)
    pub yaw: f64,
    // pitch in radians (IDA 0x1002680)
    pub pitch: f64,
    // +3576: player height (IDA 0xff8e80)
    pub height: f64,
    /// Spawn head scale multiplier (`player->head_mlt`, `player.c:3129`; default `1.0`).
    pub head_mlt: f64,
    /// Mode head scale multiplier (`mode_head_mlt(player)`, `player.c:3129`; `1.0` in standard FFA, `> 1.0` in Bighead FFA).
    pub mode_head_mlt: f64,
    // +3624: player radius offset (IDA 0xff8e80)
    pub radius_offset: f64,
    // +3656: slide_timer (IDA 0xff7ef0)
    pub slide_timer: f64,
    // +3896, +3912, +3920, +3936: SRM walljump/dash state (IDA 0x1010e10)
    pub srm_timer: f64,
    pub srm_boost: f64,
    pub srm_vel_x: f64,
    pub srm_vel_z: f64,
    // +3944: loadout_id (IDA 0x1036050)
    pub loadout_id: i64,
    // +3960: reload_state: u128 (IDA 0x10416b0)
    pub reload_state: u128,
    // +4536: wall_dir_index (1..=4; IDA 0x1010e10)
    pub wall_dir_index: u32,
    pub wall_jump_count: u32,
    pub did_jump: bool,
    // +4546: crouching (IDA 0xff7ef0)
    pub crouching: bool,
    // +4569: on_ground (IDA 0xff7ef0)
    pub on_ground: bool,
    // +4592: loadout_dirty (IDA 0x1036050)
    pub loadout_dirty: bool,
    pub weapon_slot: u8,
    /// Krunker convention: `1.0` = hip, `0.0` = fully aimed (ADS).
    pub aim_val: f64,
    /// Seconds spent fully aimed (`aim_val == 0.0`); `> 0.18` disables Quick Scope (`player.c:3624`).
    pub aim_time: f64,
    /// `0` = aiming in / steady, `1` = releasing aim (`player.c:2411-2420`).
    pub aim_dir: u8,
    /// Seconds spent airborne since leaving ground (`>= 0.4` grants Mid Air medal).
    pub air_time: f64,
    pub reload_timer: f64,
    pub fire_cooldown: f64,
    pub health: i32,
    pub max_health: i32,
    pub alive: bool,
    pub respawn_timer: f64,
    pub last_input_seq: u32,
    /// Walk-cycle phase emitted in `"k"` slot 6 (`stepVal`, `krunker_link.c:607-608`).
    pub step_val: f64,
    /// Set when `proc_inputs_step` ran since the previous `Room::tick` to prevent double gravity.
    pub input_applied_this_tick: bool,
    pub score: i32,
    pub kills: u32,
    pub deaths: u32,
    /// Multi-kill feed counter reset after `GAME_FEED_TIMER` (2.0 s).
    pub streak: u32,
    /// Consecutive kills in current life (for Buzzkill).
    pub kill_streak: u32,
    /// Consecutive deaths without a kill (for Comeback).
    pub death_streak: u32,
    /// Last player sid that killed this player (`0` = none, cleared on Revenge).
    pub last_killer_id: u32,
    /// Match clock timestamp (s) of this player's previous kill.
    pub last_kill_time_s: f64,
    /// 500 ms lag-compensation position history ring (`KrunkNative/shared/src/player.c:3146`).
    pub state_history: VecDeque<StoredPlayerState>,
}

impl PlayerSim {
    pub fn new(id: u32, name: String, team: u8, spawn: [f64; 3]) -> Self {
        Self {
            id,
            name,
            team,
            weapons: Vec::new(),
            ammos: Vec::new(),
            max_ammos: Vec::new(),
            reloads: Vec::new(),
            class_index: 0,
            x: spawn[0],
            y: spawn[1],
            z: spawn[2],
            spawn_pos: spawn,
            ground_y: spawn[1],
            vel_x: 0.0,
            vel_y: 0.0,
            vel_z: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            height: PLAYER_HEIGHT,
            head_mlt: 1.0,
            mode_head_mlt: 1.0,
            radius_offset: 0.0,
            slide_timer: 0.0,
            srm_timer: 0.0,
            srm_boost: 0.0,
            srm_vel_x: 0.0,
            srm_vel_z: 0.0,
            loadout_id: 0,
            reload_state: 0,
            wall_dir_index: 0,
            wall_jump_count: 0,
            did_jump: false,
            crouching: false,
            on_ground: true,
            loadout_dirty: false,
            weapon_slot: 0,
            aim_val: 1.0,
            aim_time: 0.0,
            aim_dir: 0,
            air_time: 0.0,
            reload_timer: 0.0,
            fire_cooldown: 0.0,
            health: 100,
            max_health: 100,
            alive: true,
            respawn_timer: 0.0,
            last_input_seq: 0,
            step_val: 0.0,
            input_applied_this_tick: false,
            score: 0,
            kills: 0,
            deaths: 0,
            streak: 0,
            kill_streak: 0,
            death_streak: 0,
            last_killer_id: 0,
            last_kill_time_s: -10.0,
            state_history: VecDeque::with_capacity(32),
        }
    }

    /// Shipped `combat_adjusted_height` (`KrunkNative/shared/src/player.c:3126-3130`):
    /// `const float head_mlt = (player->head_mlt > 0.0f ? player->head_mlt : 1.0f) * mode_head_mlt(player);`
    /// `return player->height - COMBAT_HEAD_SCALE + COMBAT_HEAD_SCALE * head_mlt;`
    pub fn adjusted_height(&self) -> f64 {
        let spawn_mlt = if self.head_mlt > 0.0 { self.head_mlt } else { 1.0 };
        let mode_mlt = if self.mode_head_mlt > 0.0 { self.mode_head_mlt } else { 1.0 };
        let eff_head_mlt = spawn_mlt * mode_mlt;
        self.height - COMBAT_HEAD_SCALE + COMBAT_HEAD_SCALE * eff_head_mlt
    }

    /// Record the player's authoritative pose at `time_ms` and prune entries older than `500 ms`
    /// (`KrunkNative/shared/src/player.c:3146-3159` `player_store_state`).
    pub fn record_state(&mut self, time_ms: u64) {
        let adjusted_height = self.adjusted_height();
        self.state_history.push_back(StoredPlayerState {
            time_ms,
            x: self.x,
            y: self.y,
            z: self.z,
            height: self.height,
            adjusted_height,
        });
        while let Some(front) = self.state_history.front() {
            if time_ms.saturating_sub(front.time_ms) > STATE_HISTORY_WINDOW_MS {
                self.state_history.pop_front();
            } else {
                break;
            }
        }
    }

    /// Rewind `(x, y, z, adjusted_height)` to `target_ms` using the 500 ms `state_history` buffer with
    /// linear interpolation between bracketing samples (reimplementation assumption: shipped
    /// `players_fetch_state` at `player.c:3202-3209` uses step-lookup; here we linearly interpolate
    /// using client `syncTimes` `servTim - prg * span`).
    pub fn rewind_pose(&self, target_ms: f64) -> (f64, f64, f64, f64) {
        if self.state_history.is_empty() {
            return (self.x, self.y, self.z, self.adjusted_height());
        }
        let first = self.state_history.front().unwrap();
        if target_ms <= first.time_ms as f64 {
            return (first.x, first.y, first.z, first.adjusted_height);
        }
        let last = self.state_history.back().unwrap();
        if target_ms >= last.time_ms as f64 {
            return (last.x, last.y, last.z, last.adjusted_height);
        }
        for i in 1..self.state_history.len() {
            let prev = &self.state_history[i - 1];
            let next = &self.state_history[i];
            if target_ms <= next.time_ms as f64 {
                let span = (next.time_ms as f64) - (prev.time_ms as f64);
                let alpha = if span > 0.0 {
                    ((target_ms - prev.time_ms as f64) / span).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                return (
                    prev.x + (next.x - prev.x) * alpha,
                    prev.y + (next.y - prev.y) * alpha,
                    prev.z + (next.z - prev.z) * alpha,
                    prev.adjusted_height + (next.adjusted_height - prev.adjusted_height) * alpha,
                );
            }
        }
        (last.x, last.y, last.z, last.adjusted_height)
    }

    pub fn eye_pos(&self) -> [f64; 3] {
        let eye_h = if self.crouching {
            CROUCH_EYE_HEIGHT
        } else {
            PLAYER_EYE_HEIGHT
        };
        [self.x, self.y + eye_h, self.z]
    }

    pub fn active_weapon_id(&self) -> i64 {
        self.weapons
            .get(self.weapon_slot as usize)
            .copied()
            .unwrap_or(DEFAULT_MELEE_WEAPON_ID)
    }
}

/// World collision volume (`WorldObj` stride = 368 B; `IDA 0xff8e80`, `0xfd60f0`).
#[derive(Debug, Clone, Default)]
pub struct WorldCollider {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub half_x: f64,
    pub half_y: f64,
    pub half_z: f64,
    pub col_half_y: f64,
    pub spatial_margin: f64,
    pub is_cylinder: bool,
    pub tall_bounds: bool,
}

/// Per-spawn eligibility metadata (`KrunkNative/shared/src/map.c:1275-1284`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpawnMeta {
    pub team: u8,
    pub comp: bool,
    pub team_only: bool,
}

/// Spatial hash grid accelerating collision and ray queries (`IDA 0xfd60f0`).
#[derive(Debug, Clone)]
pub struct SpatialWorld {
    pub map_index: u32,
    pub map_name: String,
    pub colliders: Vec<WorldCollider>,
    pub ramps: Vec<MapRamp>,
    pub grid: HashMap<(i32, i32, i32), Vec<usize>>,
    pub spawns: Vec<[f64; 3]>,
    pub spawn_meta: Vec<SpawnMeta>,
    pub objectives: Vec<ObjectiveZone>,
    pub death_y: f64,
}

/// Objective point / hardpoint / flag zone (`IDA 0x10566d0`, `0x1036830`).
#[derive(Debug, Clone)]
pub struct ObjectiveZone {
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub radius: f64,
    pub owner_player: Option<u32>,
    pub capture_progress: f64,
    pub pickup_weapon_id: Option<i64>,
}

impl SpatialWorld {
    /// Build an authoritative server collision world directly from the shared `kr_assets` `ArenaMap`.
    /// Only collidable boxes and collidable ramps enter physics and hitscan queries.
    pub fn from_arena_map(map_index: u32, map: &ArenaMap) -> Self {
        let mut colliders = Vec::new();
        let mut grid: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
        let mut objectives = Vec::new();
        let mut next_obj_id = 1u32;

        for b in &map.boxes {
            if b.obj_type == PREFAB_OBJECTIVE {
                let c = b.center();
                let sz = b.size();
                objectives.push(ObjectiveZone {
                    id: next_obj_id,
                    x: c.x as f64,
                    y: b.min.y as f64,
                    z: c.z as f64,
                    radius: (sz.x.max(sz.z) * 0.5).max(1.0) as f64,
                    owner_player: None,
                    capture_progress: 0.0,
                    pickup_weapon_id: Some(1),
                });
                next_obj_id = next_obj_id.wrapping_add(1);
            }
            if !b.collidable {
                continue;
            }
            let c = (b.min + b.max) * 0.5;
            let h = (b.max - b.min) * 0.5;
            let is_cylinder = b.obj_type == PREFAB_CYLINDER;
            let (half_x, half_z) = if is_cylinder {
                let rad = h.x.min(h.z) as f64;
                (rad, rad)
            } else {
                (h.x as f64, h.z as f64)
            };
            let col = WorldCollider {
                x: c.x as f64,
                y: c.y as f64,
                z: c.z as f64,
                half_x,
                half_y: h.y as f64,
                half_z,
                col_half_y: 0.0,
                spatial_margin: 0.0,
                is_cylinder,
                tall_bounds: false,
            };
            let idx = colliders.len();
            let (min_x, min_y, min_z, max_x, max_y, max_z) =
                spatial_hash_cell_bounds(&col, SPATIAL_CELL_SIZE);
            for gx in min_x..=max_x {
                for gy in min_y..=max_y {
                    for gz in min_z..=max_z {
                        grid.entry((gx, gy, gz)).or_default().push(idx);
                    }
                }
            }
            colliders.push(col);
        }

        let ramps: Vec<MapRamp> = map.ramps.iter().filter(|r| r.collidable).cloned().collect();
        let spawns: Vec<[f64; 3]> = map
            .spawns
            .iter()
            .map(|s| [s.pos.x as f64, s.pos.y as f64, s.pos.z as f64])
            .collect();
        let spawn_meta: Vec<SpawnMeta> = map
            .spawns
            .iter()
            .map(|s| SpawnMeta {
                team: s.team,
                comp: s.comp,
                team_only: s.team_only,
            })
            .collect();
        let death_y = if map.death_y.is_finite() {
            map.death_y as f64
        } else {
            DEFAULT_DEATH_Y
        };

        Self {
            map_index,
            map_name: map.name.clone(),
            colliders,
            ramps,
            grid,
            spawns,
            spawn_meta,
            objectives,
            death_y,
        }
    }

    /// Load an official map by `mapIndex` (`0..=46`) via the shared `kr_assets::map_loader`.
    /// Falls back to `<exe_dir>/assets/maps/official/<stem>.json` when `KRUNKER_NATIVE_ASSETS_DIR`
    /// is unset on deployed hosts such as `edge:/opt/abulxt-wisp`.
    pub fn load_official(map_index: u32) -> Result<Self, MapError> {
        match try_load_map_by_index(map_index) {
            Ok(map) => Ok(Self::from_arena_map(map_index, &map)),
            Err(primary_err) => {
                if std::env::var_os("KRUNKER_NATIVE_ASSETS_DIR").is_some() {
                    return Err(primary_err);
                }
                let stem = official_map_stem(map_index).ok_or(primary_err)?;
                let exe_dir = std::env::current_exe()
                    .ok()
                    .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                    .ok_or_else(|| {
                        MapError::UnknownMap(format!(
                            "official map {map_index} ({stem}) not found and exe dir unavailable"
                        ))
                    })?;
                let path = exe_dir
                    .join("assets")
                    .join("maps")
                    .join("official")
                    .join(format!("{stem}.json"));
                let text = std::fs::read_to_string(&path).map_err(|source| MapError::Io {
                    path: path.clone(),
                    source,
                })?;
                let map = load_custom_map_json(&text)?;
                Ok(Self::from_arena_map(map_index, &map))
            }
        }
    }

    /// Load a map by official index or name through the shared `kr_assets::map_loader`.
    pub fn load_map(name_or_index: &str) -> Result<Self, MapError> {
        if let Some(idx) = official_map_index(name_or_index) {
            return Self::load_official(idx);
        }
        let map = try_load_map_by_name(name_or_index)?;
        let idx = official_map_index(&map.name).unwrap_or(0);
        Ok(Self::from_arena_map(idx, &map))
    }

    /// Resolve the map for a room. `None` is the documented default (official Burg, index 0).
    /// A hint must name an official map (slug, alias, or numeric index); anything else is an
    /// error, never a silent Burg, so the client (which loads `init[0]` from the same
    /// `maps/official` tree) cannot be handed a different map than the server simulates.
    pub fn load_for_hint(hint: Option<&str>) -> Result<Self, MapError> {
        match hint {
            None => Self::load_official(0),
            Some(h) => {
                let idx = official_map_index(h).ok_or_else(|| {
                    MapError::UnknownMap(format!("{h} (not an official map slug, alias or index)"))
                })?;
                Self::load_official(idx)
            }
        }
    }

    /// Load official Burg (`mapIndex = 0`, `maps/official/00_burg.json`). Panics if missing or malformed.
    pub fn load_default_burg() -> Self {
        let name = official_map_name(0).unwrap_or("burg");
        Self::load_official(0)
            .unwrap_or_else(|e| panic!("failed to load official map 0 ({name}): {e}"))
    }

    pub fn spawn_for_index(&self, index: usize) -> [f64; 3] {
        if self.spawns.is_empty() {
            [0.0, 0.0, 0.0]
        } else {
            self.spawns[index % self.spawns.len()]
        }
    }

    /// True when any active player other than `exclude_id` occupies `spawn`
    /// (`KrunkNative/shared/src/modes/mode_round.c:697-706`).
    pub fn spawn_occupied(&self, spawn: [f64; 3], exclude_id: u32, players: &[PlayerSim]) -> bool {
        let r_sq = SPAWN_OCCUPIED_RADIUS * SPAWN_OCCUPIED_RADIUS;
        for other in players {
            if !other.alive || other.id == exclude_id {
                continue;
            }
            let dx = other.x - spawn[0];
            let dz = other.z - spawn[2];
            if dx * dx + dz * dz < r_sq && (other.y - spawn[1]).abs() < PLAYER_HEIGHT {
                return true;
            }
        }
        false
    }

    fn spawn_visible_from(&self, viewer: &PlayerSim, spawn: [f64; 3]) -> bool {
        let origin = viewer.eye_pos();
        let target = [spawn[0], spawn[1] + PLAYER_HEIGHT, spawn[2]];
        let dx = target[0] - origin[0];
        let dy = target[1] - origin[1];
        let dz = target[2] - origin[2];
        let dist = (dx * dx + dy * dy + dz * dz).sqrt();
        if dist <= 1e-6 {
            return true;
        }
        let dir = [dx / dist, dy / dist, dz / dist];
        for col in &self.colliders {
            let min = [col.x - col.half_x, col.y - col.half_y, col.z - col.half_z];
            let max = [col.x + col.half_x, col.y + col.half_y, col.z + col.half_z];
            if ray_aabb_hitscan(origin, dir, min, max, dist).is_some() {
                return false;
            }
        }
        true
    }

    /// Shipped `game_get_spawn_point` (`KrunkNative/shared/src/modes/mode_round.c:711-851`):
    /// - tier 0: eligible (`!comp || use_comp`, team filter) and unoccupied
    /// - tier 1: eligible, occupied allowed
    /// - tier 2: any spawn fallback
    /// Within the first non-empty tier, picks spawns seen by the fewest active counted players,
    /// then largest summed 3D distance to them, then breaks ties using `tie_pick`.
    pub fn select_spawn_point(
        &self,
        player_id: u32,
        player_team: u8,
        players: &[PlayerSim],
        use_comp: bool,
        tie_pick: usize,
    ) -> [f64; 3] {
        if self.spawns.is_empty() {
            return [0.0, 0.0, 0.0];
        }
        let counted: Vec<&PlayerSim> = players
            .iter()
            .filter(|other| {
                other.alive
                    && other.id != player_id
                    && (player_team == 0 || other.team != player_team)
            })
            .collect();

        for tier in 0..3 {
            let mut candidates: Vec<(usize, usize)> = Vec::new();
            let mut min_sight = usize::MAX;
            for (s, &spawn) in self.spawns.iter().enumerate() {
                let meta = self.spawn_meta.get(s).copied().unwrap_or_default();
                let eligible = if tier >= 2 {
                    true
                } else {
                    (!meta.comp || use_comp)
                        && (!meta.team_only || meta.team == player_team)
                        && (meta.team == 0 || meta.team == player_team)
                        && (tier == 1 || !self.spawn_occupied(spawn, player_id, players))
                };
                if !eligible {
                    continue;
                }
                let mut seen = 0usize;
                for viewer in &counted {
                    if self.spawn_visible_from(viewer, spawn) {
                        seen += 1;
                        if seen > min_sight {
                            break;
                        }
                    }
                }
                if seen < min_sight {
                    min_sight = seen;
                }
                candidates.push((s, seen));
            }
            if candidates.is_empty() {
                continue;
            }
            let mut best_dist = -1.0_f64;
            let mut best_indices: Vec<usize> = Vec::new();
            for (s, seen) in candidates {
                if seen != min_sight {
                    continue;
                }
                let spawn = self.spawns[s];
                let mut dist_sum = 0.0_f64;
                for other in &counted {
                    let dx = spawn[0] - other.x;
                    let dy = spawn[1] - other.y;
                    let dz = spawn[2] - other.z;
                    dist_sum += (dx * dx + dy * dy + dz * dz).sqrt();
                }
                if dist_sum > best_dist + 1e-3 {
                    best_dist = dist_sum;
                    best_indices.clear();
                    best_indices.push(s);
                } else if (dist_sum - best_dist).abs() <= 1e-3 {
                    best_indices.push(s);
                }
            }
            if !best_indices.is_empty() {
                let pick = best_indices[tie_pick % best_indices.len()];
                return self.spawns[pick];
            }
        }
        self.spawns[0]
    }
}

/// IDA 0xfd60f0 | crates/kr-sim/src/game/world.rs
/// Computes spatial-hash grid cell bounds `(min_x, min_y, min_z, max_x, max_y, max_z)`.
pub fn spatial_hash_cell_bounds(
    obj: &WorldCollider,
    cell_size: f64,
) -> (i32, i32, i32, i32, i32, i32) {
    let clamp_cell = |v: f64| -> i32 {
        // C: (int)fmin(fmax(floor(v / cell_size), -2147483648.0), 2147483647.0)
        (v / cell_size)
            .floor()
            .clamp(i32::MIN as f64, i32::MAX as f64) as i32
    };
    // C: (v111 - v113 + -6.0 - v124) / cell_size
    let min_x = clamp_cell(obj.x - obj.half_x - 6.0 - obj.spatial_margin);
    let min_y = clamp_cell(obj.y - obj.half_y - 6.0 - obj.spatial_margin);
    let min_z = clamp_cell(obj.z - obj.half_z - 6.0 - obj.spatial_margin);
    let max_x = clamp_cell(obj.x + obj.half_x + 6.0 + obj.spatial_margin);
    let max_y = clamp_cell(obj.y + obj.half_y + 6.0 + obj.spatial_margin);
    let max_z = clamp_cell(obj.z + obj.half_z + 6.0 + obj.spatial_margin);
    (min_x, min_y, min_z, max_x, max_y, max_z)
}

/// IDA 0xff8e80 | crates/kr-sim/src/game/procinputs.rs
/// 1:1 port of player cylinder & AABB collision test (`sub_FF8E80`).
pub fn player_collides_world(
    player: &PlayerSim,
    class_radius: f64,
    class_height_pad: f64,
    a2_exact_height: bool,
    obj: &WorldCollider,
    margin: f64,
) -> bool {
    // C: v7 = *(double *)(a1 + 3624) + *((double *)v6 + 77);
    let r = player.radius_offset + class_radius;

    // C: if ( *(_BYTE *)(a4 + 348) != 0 ) goto LABEL_7;
    if obj.is_cylinder {
        if obj.y + obj.half_y < player.y || player.y + player.height < obj.y - obj.half_y {
            return false;
        }
        let dx = obj.x - player.x;
        let dz = obj.z - player.z;
        return r + obj.half_x >= (dz * dz + dx * dx).sqrt();
    }

    // C: v16 = *(double *)(a4 + 160); if ( v16 == 0.0 ) v16 = *(double *)(a4 + 152);
    let eff_half_y = if obj.col_half_y == 0.0 {
        obj.half_y
    } else {
        obj.col_half_y
    };
    let extra_top = if !a2_exact_height && obj.tall_bounds {
        500.0
    } else {
        0.0
    };

    let ex = obj.half_x + margin;
    if obj.x + ex > player.x - r && player.x + r > obj.x - ex {
        let ez = obj.half_z + margin;
        if obj.z + ez > player.z - r && player.z + r > obj.z - ez {
            if extra_top + eff_half_y + obj.y >= player.y {
                return player.y + class_height_pad + player.height >= obj.y - eff_half_y;
            }
        }
    }
    false
}

/// IDA 0xff6c60 (line 538) | crates/kr-sim/src/game/procinputs.rs
/// Computes horizontal jump direction vector from `sincos(player.yaw)`.
pub fn jump_heading(player: &PlayerSim) -> (f64, f64) {
    // C: sincos(x: *((double *)v7 + 443), &sinx, &cosx);
    player.yaw.sin_cos()
}

/// IDA 0xff7ef0 (lines 130-134, 802) | crates/kr-sim/src/game/procinputs.rs
/// Applies slide velocity guard & vertical scale from `sub_FF7EF0`.
pub fn slide_step(player: &mut PlayerSim, vel_y_scale: f64) -> bool {
    // C: if ( *(_BYTE *)(a1 + 4569) != 0 || *(double *)(a1 + 3480) >= *(double *)(a1 + 3504) ) return;
    if player.on_ground || player.y >= player.ground_y {
        return false;
    }
    // C: *(_QWORD *)(a1 + 3656) = 0;
    player.slide_timer = 0.0;
    // C: *(double *)(a1 + 3520) = *(double *)(a1 + 3520) * v73;
    player.vel_y *= vel_y_scale;
    true
}

/// IDA 0x1010e10 | crates/kr-sim/src/game/srm.rs
const SRM_WALL_NORMALS: [[f64; 3]; 4] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

/// IDA 0x1010e10 | crates/kr-sim/src/game/srm.rs
/// Walljump / dash velocity reflection and normalization (`sub_1010E10`).
pub fn srm_walljump_reflect(
    player: &mut PlayerSim,
    dt_scale: f64,
    move_angle: f64,
    is_walljump: bool,
    has_move_input: bool,
    damped: bool,
) -> (f64, f64, f64) {
    let (dir_x, dir_y, dir_z, divisor) = if is_walljump {
        let idx = player.wall_dir_index.saturating_sub(1).min(3) as usize;
        let [nx, ny, nz] = SRM_WALL_NORMALS[idx];
        let dot2 = 2.0 * (player.srm_vel_z * nz + player.srm_vel_x * nx);
        let rx = player.srm_vel_x - nx * dot2;
        let rz = player.srm_vel_z - nz * dot2;
        let over_thresh =
            player.srm_vel_z.abs() > 0.0075 || player.srm_vel_x.abs() > 0.0075 || has_move_input;
        let damp = if damped { 0.7 } else { 1.0 };
        player.srm_vel_x = rx * damp;
        player.srm_vel_z = rz * damp;
        player.srm_timer = 0.0;
        player.srm_boost = 1150.0;
        if over_thresh {
            (player.srm_vel_x, 0.0, player.srm_vel_z, 25000.0)
        } else {
            (nx, ny, nz, 25000.0)
        }
    } else if !has_move_input {
        let (s, c) = player.yaw.sin_cos();
        (-s, 0.0, -c, 1500.0)
    } else {
        let (s, c) = (move_angle - player.yaw).sin_cos();
        (c, 0.0, s, 1500.0)
    };

    let len_sq = dir_x * dir_x + dir_y * dir_y + dir_z * dir_z;
    let inv_len = if len_sq > 0.0 {
        1.0 / len_sq.sqrt()
    } else {
        1.0
    };
    player.vel_y = 0.0;
    let base_speed = if is_walljump { 0.0525 } else { 0.099995 };
    let speed = dt_scale / divisor + base_speed;
    (
        dir_x * inv_len * speed,
        dir_y * inv_len * speed,
        dir_z * inv_len * speed,
    )
}

/// IDA 0x1002680 (lines 1700-1701) | crates/kr-sim/src/game/actions.rs:1360
/// Computes unit aim ray direction from IDA `sincos(yaw + PI)` and `sincos(pitch)`.
pub fn weapon_fire_direction(yaw: f64, pitch: f64) -> [f64; 3] {
    // C: sincos(*(double *)(v519 + 3544) + 3.141592653589793, &v630, &v629);
    let (sin_yaw, cos_yaw) = (yaw + std::f64::consts::PI).sin_cos();
    // C: sincos(v608, &v632, &v631);
    let (sin_pitch, cos_pitch) = pitch.sin_cos();
    [sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch]
}

/// IDA 0x100aa70 | crates/kr-sim/src/game/actions.rs
/// Ray-AABB slab intersection used by authoritative hitscan checks.
pub fn ray_aabb_hitscan(
    origin: [f64; 3],
    dir: [f64; 3],
    min: [f64; 3],
    max: [f64; 3],
    max_dist: f64,
) -> Option<f64> {
    let mut tmin = 0.0_f64;
    let mut tmax = max_dist;
    for axis in 0..3 {
        let o = origin[axis];
        let d = dir[axis];
        if d.abs() < 1e-9 {
            if o < min[axis] || o > max[axis] {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (min[axis] - o) * inv;
            let mut t2 = (max[axis] - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    Some(tmin)
}

/// Result of an authoritative hitscan shot (`IDA 0x1002680` + `0x100aa70`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitscanResult {
    pub target_id: u32,
    pub distance: f64,
    pub headshot: bool,
    pub damage: i32,
}

/// Perform authoritative hitscan against world colliders and living enemy players at present time.
// IDA 0x1002680 + IDA 0x100aa70
pub fn resolve_hitscan(
    shooter_id: u32,
    origin: [f64; 3],
    dir: [f64; 3],
    weapon: &WeaponDef,
    world: &SpatialWorld,
    players: &[PlayerSim],
) -> Option<HitscanResult> {
    resolve_hitscan_at(shooter_id, origin, dir, weapon, world, players, None)
}

/// Perform lag-compensated authoritative hitscan at optional `rewind_ms` (`syncTimes` `servTim + prg * tick_ms`,
/// bounded to `STATE_HISTORY_WINDOW_MS = 500 ms` per `player.c:2993`).
// IDA 0x1002680 + IDA 0x100aa70
pub fn resolve_hitscan_at(
    shooter_id: u32,
    origin: [f64; 3],
    dir: [f64; 3],
    weapon: &WeaponDef,
    world: &SpatialWorld,
    players: &[PlayerSim],
    rewind_ms: Option<f64>,
) -> Option<HitscanResult> {
    let mut best_dist = weapon.range;

    // Occlude against world geometry
    for col in &world.colliders {
        let min = [col.x - col.half_x, col.y - col.half_y, col.z - col.half_z];
        let max = [col.x + col.half_x, col.y + col.half_y, col.z + col.half_z];
        if let Some(t) = ray_aabb_hitscan(origin, dir, min, max, best_dist) {
            if t < best_dist {
                best_dist = t;
            }
        }
    }

    let shooter_team = players
        .iter()
        .find(|p| p.id == shooter_id)
        .map(|p| p.team)
        .unwrap_or(0);
    let mut hit: Option<HitscanResult> = None;
    for target in players {
        if target.id == shooter_id || !target.alive {
            continue;
        }
        if shooter_team != 0 && target.team == shooter_team {
            continue;
        }
        let (tx, ty, tz, th) = match rewind_ms {
            Some(ts) => target.rewind_pose(ts),
            None => (target.x, target.y, target.z, target.adjusted_height()),
        };
        // Head hitbox (top 25% of player height)
        let head_min = [
            tx - PLAYER_RADIUS * 0.75,
            ty + th * 0.75,
            tz - PLAYER_RADIUS * 0.75,
        ];
        let head_max = [
            tx + PLAYER_RADIUS * 0.75,
            ty + th + 0.5,
            tz + PLAYER_RADIUS * 0.75,
        ];
        if let Some(t) = ray_aabb_hitscan(origin, dir, head_min, head_max, best_dist) {
            best_dist = t;
            hit = Some(HitscanResult {
                target_id: target.id,
                distance: t,
                headshot: true,
                damage: ((weapon.damage as f64) * weapon.headshot_mult).round() as i32,
            });
            continue;
        }

        // Body hitbox
        let body_min = [tx - PLAYER_RADIUS, ty, tz - PLAYER_RADIUS];
        let body_max = [tx + PLAYER_RADIUS, ty + th, tz + PLAYER_RADIUS];
        if let Some(t) = ray_aabb_hitscan(origin, dir, body_min, body_max, best_dist) {
            best_dist = t;
            hit = Some(HitscanResult {
                target_id: target.id,
                distance: t,
                headshot: false,
                damage: weapon.damage,
            });
        }
    }

    hit
}

/// IDA 0x1036050 | crates/kr-sim/src/game/player.rs:1021 (`Player::set_loadout`)
/// Rebuilds `weapons`, `ammos`, `max_ammos`, and `reloads`, appending default melee ID `12`.
pub fn set_player_loadout(
    player: &mut PlayerSim,
    weapon_table: &[WeaponDef],
    ammo_override: Option<f64>,
    no_melee: bool,
    loadout_id: i64,
    slots: &[Option<i64>],
) {
    // C: *(_QWORD *)(a1 + 3944) = a4; clear reloads, ammos, max_ammos, weapons
    player.loadout_id = loadout_id;
    player.reloads.clear();
    player.ammos.clear();
    player.max_ammos.clear();
    player.weapons.clear();

    let primary = slots.first().and_then(|&w| w).unwrap_or(1);
    player.weapons.push(primary);
    // C: *(_BYTE *)(a1 + 4592) = 1;
    player.loadout_dirty = true;

    for &slot in slots.iter().skip(1).take(3) {
        if let Some(wid) = slot {
            player.weapons.push(wid);
        }
    }

    // C: append default melee weapon ID 12 if absent
    if !player.weapons.contains(&DEFAULT_MELEE_WEAPON_ID) && !no_melee {
        player.weapons.push(DEFAULT_MELEE_WEAPON_ID);
    }

    reset_player_ammo(player, weapon_table, ammo_override);
}

/// IDA 0x10416b0 | crates/kr-sim/src/game/player.rs:968 (`Player::reset_ammo`)
/// Resets `reloads`, `ammos`, `max_ammos`, and `reload_state` (`+3960`) from `weapon_table`.
pub fn reset_player_ammo(
    player: &mut PlayerSim,
    weapon_table: &[WeaponDef],
    ammo_override: Option<f64>,
) {
    player.reloads.clear();
    player.ammos.clear();
    player.max_ammos.clear();
    player.reload_state = 0;

    for &wid in &player.weapons {
        player.reloads.push(0.0);
        if wid >= 0 {
            if let Some(entry) = weapon_table.get(wid as usize) {
                let ammo = match entry.ammo {
                    Some(base) => ammo_override.unwrap_or(base),
                    None => f64::NAN,
                };
                player.ammos.push(ammo);
                let max_ammo = match entry.reserve_mult {
                    Some(mult) => ammo * mult,
                    None => ammo,
                };
                player.max_ammos.push(max_ammo);
                continue;
            }
        }
        player.ammos.push(f64::NAN);
        player.max_ammos.push(f64::NAN);
    }
}

/// IDA 0x1036830 | crates/kr-sim/src/game/objectives.rs:476
/// Resolves objective pickup ammo from `weapon_table` when `explicit_ammo` is `None`.
pub fn objective_pickup_ammo(
    weapon_table: &[WeaponDef],
    weapon_id: Option<i64>,
    explicit_ammo: Option<f64>,
) -> f64 {
    if let Some(a) = explicit_ammo {
        return a;
    }
    let wid = weapon_id.unwrap_or(0);
    if wid >= 0 {
        if let Some(entry) = weapon_table.get(wid as usize) {
            if let Some(a) = entry.ammo {
                return a;
            }
        }
    }
    f64::NAN
}

/// Input command for one authoritative simulation step (`IDA 0xfe3030`).
#[derive(Debug, Clone, Copy, Default)]
pub struct PlayerInputStep {
    pub seq: u32,
    pub forward: f32,
    pub right: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub scope: bool,
    pub jump: bool,
    pub crouch: bool,
    pub reload: bool,
    pub scroll: i64,
    pub weapon_slot: Option<u8>,
    pub slowdown: f64,
    pub reset: i64,
    pub interact: bool,
}

/// Collider indices whose spatial-hash cells overlap the player footprint (radius `r`) between
/// heights `y_lo..=y_hi`. Matches `crates/kr-sim/src/real_physics.rs:nearby_colliders`.
pub fn nearby_colliders(
    grid: &HashMap<(i32, i32, i32), Vec<usize>>,
    x: f64,
    z: f64,
    r: f64,
    y_lo: f64,
    y_hi: f64,
) -> Vec<usize> {
    let cell = |v: f64| (v / SPATIAL_CELL_SIZE).floor() as i32;
    let mut out: Vec<usize> = Vec::new();
    for gx in cell(x - r)..=cell(x + r) {
        for gy in cell(y_lo)..=cell(y_hi) {
            for gz in cell(z - r)..=cell(z + r) {
                if let Some(v) = grid.get(&(gx, gy, gz)) {
                    out.extend_from_slice(v);
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// True when moving the player to `(x, z)` puts the part of its body above `step_h` (`CLIMB_HEIGHT`)
/// inside a collider. Matches `crates/kr-sim/src/real_physics.rs:blocked_horizontally`.
pub fn blocked_horizontally(
    world: &SpatialWorld,
    p: &mut PlayerSim,
    x: f64,
    z: f64,
    step_h: f64,
) -> bool {
    let r = PLAYER_RADIUS;
    let (ox, oz, oy, oh) = (p.x, p.z, p.y, p.height);
    let idx = nearby_colliders(&world.grid, x, z, r, oy, oy + oh);
    p.x = x;
    p.z = z;
    p.y = oy + step_h;
    p.height = (oh - step_h).max(0.1);
    let hit = idx
        .iter()
        .any(|&i| player_collides_world(p, r, 0.0, true, &world.colliders[i], 0.0));
    p.x = ox;
    p.z = oz;
    p.y = oy;
    p.height = oh;
    hit
}

/// Highest walkable surface under the footprint at `(x, z)` whose top is at or below `max_top`:
/// collider tops (boxes and cylinders) and collidable map ramp surfaces.
/// Matches `crates/kr-sim/src/real_physics.rs:support_top`.
pub fn support_top(
    world: &SpatialWorld,
    p: &PlayerSim,
    x: f64,
    z: f64,
    max_top: f64,
) -> Option<f64> {
    let r = PLAYER_RADIUS;
    let mut best: Option<f64> = None;
    let mut take = |top: f64| {
        if top <= max_top + 1e-9 && best.is_none_or(|b| top > b) {
            best = Some(top);
        }
    };
    for i in nearby_colliders(&world.grid, x, z, r, p.y - 64.0, max_top) {
        let c = &world.colliders[i];
        let half_y = if c.col_half_y == 0.0 {
            c.half_y
        } else {
            c.col_half_y
        };
        let top = c.y + half_y;
        let over = if c.is_cylinder {
            ((c.x - x).powi(2) + (c.z - z).powi(2)).sqrt() < c.half_x + r
        } else {
            (c.x - x).abs() < c.half_x + r && (c.z - z).abs() < c.half_z + r
        };
        if over {
            take(top);
        }
    }
    for ramp in &world.ramps {
        if !ramp.collidable {
            continue;
        }
        if let Some(h) = ramp.height_at(x as f32, z as f32, 0.0) {
            take(h as f64);
        }
    }
    best
}

/// Bottom of the lowest collider above the head (between `head_now` and `head_next`).
/// Matches `crates/kr-sim/src/real_physics.rs:ceiling_bottom`.
pub fn ceiling_bottom(
    world: &SpatialWorld,
    p: &PlayerSim,
    head_now: f64,
    head_next: f64,
) -> Option<f64> {
    let r = PLAYER_RADIUS;
    let mut best: Option<f64> = None;
    for i in nearby_colliders(&world.grid, p.x, p.z, r, head_now, head_next) {
        let c = &world.colliders[i];
        let half_y = if c.col_half_y == 0.0 {
            c.half_y
        } else {
            c.col_half_y
        };
        let bottom = c.y - half_y;
        let over = if c.is_cylinder {
            ((c.x - p.x).powi(2) + (c.z - p.z).powi(2)).sqrt() < c.half_x + r
        } else {
            (c.x - p.x).abs() < c.half_x + r && (c.z - p.z).abs() < c.half_z + r
        };
        if over && bottom >= head_now - 1e-9 && bottom <= head_next && best.is_none_or(|b| bottom < b) {
            best = Some(bottom);
        }
    }
    best
}

/// Shared vertical integration (gravity, step-up/landing on boxes and ramps, ceiling clamp, kill plane check).
/// Returns `true` when `player.y <= world.death_y` so the caller executes `player_kill`
/// (`KrunkNative/shared/src/game.c:1126-1129`) instead of silently teleporting.
pub fn step_vertical(player: &mut PlayerSim, world: &SpatialWorld, dt: f64) -> bool {
    let reach = if player.on_ground { CLIMB_HEIGHT } else { 0.01 };
    let support = support_top(world, player, player.x, player.z, player.y + reach);
    if !player.on_ground {
        player.vel_y -= GRAVITY * dt;
    }
    let mut new_y = player.y + player.vel_y * dt;
    match support {
        Some(top) if new_y <= top + 1e-9 && (player.on_ground || player.vel_y <= 0.0) => {
            new_y = top;
            player.vel_y = 0.0;
            player.on_ground = true;
            player.did_jump = false;
        }
        _ => player.on_ground = false,
    }
    if player.vel_y > 0.0 {
        let head = new_y + player.height;
        if let Some(bottom) = ceiling_bottom(world, player, player.y + player.height, head) {
            new_y = bottom - player.height;
            player.vel_y = 0.0;
        }
    }
    player.y = new_y;
    player.ground_y = support.unwrap_or(player.ground_y);
    player.y <= world.death_y
}

/// Wrap yaw into `(-2pi, 2pi)` keeping the dividend's sign, matching shipped `player_wrap_yaw`
/// (`KrunkNative/shared/src/player.c:2225-2228`, `controls.js`: `xDr = object.rotation.y % Math.PI2`).
/// Non-finite inputs return `0.0`.
pub fn wrap_yaw(yaw: f64) -> f64 {
    if !yaw.is_finite() {
        return 0.0;
    }
    if yaw > -std::f64::consts::TAU && yaw < std::f64::consts::TAU {
        return yaw;
    }
    yaw % std::f64::consts::TAU
}

/// IDA 0xfe3030 | crates/kr-sim/src/game/procinputs.rs (`proc_inputs_step`)
/// Advances one player by `dt` seconds using IDA-ported movement, jump (`0xff6c60`),
/// slide (`0xff7ef0`), spatial hash (`0xfd60f0`), and collision (`0xff8e80`) matching
/// `crates/kr-sim/src/real_physics.rs`.
pub fn proc_inputs_step(
    player: &mut PlayerSim,
    input: &PlayerInputStep,
    world: &SpatialWorld,
    weapon_table: &[WeaponDef],
    dt: f64,
) {
    if !player.alive {
        return;
    }
    let dt = dt.clamp(0.0, 0.1);
    player.last_input_seq = input.seq;
    player.yaw = wrap_yaw(input.yaw as f64);
    player.pitch = (input.pitch as f64).clamp(-FRAC_PI_2, FRAC_PI_2);
    player.crouching = input.crouch;
    player.height = if player.crouching {
        CROUCH_HEIGHT
    } else {
        PLAYER_HEIGHT
    };

    if let Some(slot) = input.weapon_slot {
        if (slot as usize) < player.weapons.len() {
            player.weapon_slot = slot;
        }
    } else if input.scroll != 0 && !player.weapons.is_empty() {
        let len = player.weapons.len() as i64;
        let next = ((player.weapon_slot as i64 + input.scroll).rem_euclid(len)) as u8;
        player.weapon_slot = next;
    }
    if input.reload {
        let wid = player.active_weapon_id();
        let reload_s = weapon_table
            .get(wid.max(0) as usize)
            .map(|w| w.reload_time_s)
            .unwrap_or(1.5);
        player.reload_timer = reload_s;
        reset_player_ammo(player, weapon_table, None);
    }
    if player.reload_timer > 0.0 {
        player.reload_timer = (player.reload_timer - dt).max(0.0);
    }
    // Shipped ADS progression (`player.c:2409-2434`), inverted for kr-server aim_val (1.0=hip, 0.0=ADS).
    let aim_speed_s = weapon_table
        .get(player.active_weapon_id().max(0) as usize)
        .map(|w| w.aim_speed_s)
        .unwrap_or(0.12)
        .max(0.01);
    let can_scope = player.reload_timer <= 0.0;
    if input.scope && can_scope {
        if player.aim_val > 0.0 {
            player.aim_dir = 0;
            player.aim_val = (player.aim_val - dt / aim_speed_s).max(0.0);
        }
    } else if player.aim_val < 1.0 {
        player.aim_dir = 1;
        player.aim_val = (player.aim_val + dt / aim_speed_s).min(1.0);
    }
    if player.aim_val == 0.0 {
        player.aim_time += dt;
    } else {
        player.aim_time = 0.0;
    }
    if input.reset > 0 {
        let spawn = player.spawn_pos;
        player.x = spawn[0];
        player.y = spawn[1];
        player.z = spawn[2];
        player.ground_y = spawn[1];
        player.vel_x = 0.0;
        player.vel_y = 0.0;
        player.vel_z = 0.0;
        player.on_ground = true;
        player.did_jump = false;
        player.air_time = 0.0;
    }
    if input.interact {
        for zone in &world.objectives {
            let dx = player.x - zone.x;
            let dz = player.z - zone.z;
            if dx * dx + dz * dz <= zone.radius * zone.radius {
                if let Some(wid) = zone.pickup_weapon_id {
                    let ammo = objective_pickup_ammo(weapon_table, Some(wid), None);
                    if !player.ammos.is_empty() && ammo.is_finite() {
                        player.ammos[0] = ammo;
                    }
                }
            }
        }
    }

    // IDA 0xfe3030 (Default.mov, 0xfe886d..0xfe88d1) & player.c:1811-1812:
    // vel += accel * (cos(move_dir - yaw), sin(move_dir - yaw)).
    // Forward (move_dir = -PI/2): (-sin yaw, -cos yaw); right (move_dir = 0): (+cos yaw, -sin yaw).
    let (sin_y, cos_y) = jump_heading(player);
    let move_x = -sin_y * (input.forward as f64) + cos_y * (input.right as f64);
    let move_z = -cos_y * (input.forward as f64) - sin_y * (input.right as f64);
    let slow_mult = (1.0 - input.slowdown.clamp(0.0, 0.9)).max(0.1);
    let mut speed = MOVE_SPEED * slow_mult;
    if player.crouching {
        speed *= CROUCH_SPEED_MULT;
    }
    if input.scope {
        speed *= AIM_SLOW;
    }
    player.vel_x = move_x * speed;
    player.vel_z = move_z * speed;

    // Axis-separated horizontal move so walls slide instead of stopping dead; only the part
    // of a collider above CLIMB_HEIGHT blocks horizontally (real_physics.rs:899-912).
    let nx = player.x + player.vel_x * dt;
    if !blocked_horizontally(world, player, nx, player.z, CLIMB_HEIGHT) {
        player.x = nx;
    } else {
        player.vel_x = 0.0;
    }
    let nz = player.z + player.vel_z * dt;
    if !blocked_horizontally(world, player, player.x, nz, CLIMB_HEIGHT) {
        player.z = nz;
    } else {
        player.vel_z = 0.0;
    }

    if input.jump && player.on_ground {
        player.vel_y = JUMP_VELOCITY;
        player.on_ground = false;
        player.did_jump = true;
    }

    if step_vertical(player, world, dt) {
        return;
    }
    if player.on_ground {
        player.air_time = 0.0;
        let horiz_speed = (player.vel_x * player.vel_x + player.vel_z * player.vel_z).sqrt();
        if horiz_speed > 0.1 {
            player.step_val = (player.step_val + horiz_speed * dt * 0.075) % std::f64::consts::TAU;
        }
    } else {
        player.air_time += dt;
    }

    // IDA 0xff7ef0: slide vertical guard
    if player.crouching {
        let _ = slide_step(player, 0.95);
    }

    if player.fire_cooldown > 0.0 {
        player.fire_cooldown = (player.fire_cooldown - dt).max(0.0);
    }
}

/// IDA 0x10566d0 | crates/kr-sim/src/game/objectives.rs
/// Updates objective zone capture progress; returns `Some(player_id)` when a capture completes.
pub fn tick_objectives(world: &mut SpatialWorld, players: &[PlayerSim], dt: f64) -> Vec<u32> {
    let mut captured_by = Vec::new();
    for zone in &mut world.objectives {
        let mut inside: Option<u32> = None;
        let mut contested = false;
        for p in players {
            if !p.alive {
                continue;
            }
            let dx = p.x - zone.x;
            let dz = p.z - zone.z;
            if dx * dx + dz * dz <= zone.radius * zone.radius {
                if inside.is_none() {
                    inside = Some(p.id);
                } else {
                    contested = true;
                }
            }
        }
        if !contested {
            if let Some(pid) = inside {
                if zone.owner_player != Some(pid) {
                    zone.capture_progress += dt;
                    if zone.capture_progress >= 3.0 {
                        zone.owner_player = Some(pid);
                        zone.capture_progress = 0.0;
                        captured_by.push(pid);
                    }
                }
            } else {
                zone.capture_progress = (zone.capture_progress - dt * 0.5).max(0.0);
            }
        }
    }
    captured_by
}
