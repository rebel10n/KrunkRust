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
pub const CROUCH_HEIGHT: f64 = 8.0;
pub const CROUCH_EYE_HEIGHT: f64 = 6.5;
pub const SPATIAL_CELL_SIZE: f64 = 64.0;
pub const GRAVITY: f64 = 150.0;
pub const JUMP_VELOCITY: f64 = 72.0;
pub const JUMP_PUSH: f64 = 0.1;
pub const CROUCH_JUMP: f64 = 0.25;
pub const JUMP_AIM_SLOW: f64 = 0.85;
pub const VERTICAL_DECEL: f64 = 0.9993;
pub const MOVE_SPEED: f64 = 65.0;
pub const GROUND_ACCEL: f64 = 420.0;
pub const AIR_ACCEL: f64 = 47.0;
pub const GROUND_DECEL: f64 = 0.99;
pub const AIR_DECEL: f64 = 0.9996;
pub const SLIDE_DECEL: f64 = 0.999;
pub const SLIDE_TIME: f64 = 0.35;
pub const SLIDE_LOCK_TIME: f64 = 0.1;
pub const PLAYER_SLIDE_VEL_MLT: f64 = 1.2;
pub const MIN_DECEL_VEL: f64 = 0.1;
pub const CROUCH_SPEED: f64 = 7.0;
pub const CROUCH_DISTANCE: f64 = 3.0;
pub const CROUCH_SPEED_MULT: f64 = 0.3;
pub const AIM_SLOW: f64 = 0.55;
pub const CLIMB_HEIGHT: f64 = 3.0;
pub const DEFAULT_DEATH_Y: f64 = -100.0;

/// Real v10 class speed multiplier (`classes.json` `speed` field).
pub fn class_speed_mlt(class_index: i64) -> f64 {
    match class_index {
        0 => 1.05,  // Triggerman
        1 => 1.0,   // Hunter
        2 => 1.18,  // Run N Gun
        3 => 0.9,   // Spray N Pray
        4 => 1.05,  // Vince
        5 => 1.05,  // Detective
        6 => 1.0,   // Marksman
        7 => 0.95,  // Rocketeer
        8 => 1.05,  // Agent
        9 => 1.1,   // Runner
        10 => 1.0,  // Deagler
        11 => 1.05, // Bowman
        12 => 1.0,  // Commando
        13 => 1.0,  // Trooper
        14 => 1.05, // Infiltrator
        _ => 1.0,
    }
}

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
    /// Shipped `weapon.spdMlt` movement speed multiplier.
    pub speed_mlt: f64,
}

/// Canonical Krunker weapon table matching `KrunkNative/shared/tests/data/v10/weapons.json` (`list[0..15]`).
/// Note: Rocket Launcher (`id=8`) has `range: null` in JSON; `800.0` is retained for hitscan fallback.
pub fn default_weapon_table() -> Vec<WeaponDef> {
    vec![
        WeaponDef { id: 0, name: "Sniper Rifle", ammo: Some(3.0), reserve_mult: Some(4.0), damage: 100, headshot_mult: 1.5, range: 1000.0, fire_cooldown_s: 1.000, reload_time_s: 1.900, is_projectile: false, kill_score: 0, scope: true, melee: false, aim_speed_s: 0.120, speed_mlt: 0.95 },
        WeaponDef { id: 1, name: "Assault Rifle", ammo: Some(30.0), reserve_mult: Some(3.0), damage: 23, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.115, reload_time_s: 1.500, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.130, speed_mlt: 0.95 },
        WeaponDef { id: 2, name: "Pistol", ammo: Some(10.0), reserve_mult: Some(3.0), damage: 20, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.150, reload_time_s: 0.700, is_projectile: false, kill_score: 75, scope: false, melee: false, aim_speed_s: 0.110, speed_mlt: 1.05 },
        WeaponDef { id: 3, name: "Submachine Gun", ammo: Some(24.0), reserve_mult: Some(3.0), damage: 18, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.095, reload_time_s: 1.000, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.110, speed_mlt: 1.04 },
        WeaponDef { id: 4, name: "Revolver", ammo: Some(6.0), reserve_mult: Some(4.0), damage: 66, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.450, reload_time_s: 0.900, is_projectile: false, kill_score: 50, scope: false, melee: false, aim_speed_s: 0.110, speed_mlt: 1.04 },
        WeaponDef { id: 5, name: "Shotgun", ammo: Some(2.0), reserve_mult: Some(5.0), damage: 50, headshot_mult: 1.25, range: 160.0, fire_cooldown_s: 0.450, reload_time_s: 1.100, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.120, speed_mlt: 1.0 },
        WeaponDef { id: 6, name: "Machine Gun", ammo: Some(60.0), reserve_mult: Some(2.0), damage: 17, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.130, reload_time_s: 3.300, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.200, speed_mlt: 0.79 },
        WeaponDef { id: 7, name: "Semi Auto", ammo: Some(8.0), reserve_mult: Some(4.0), damage: 35, headshot_mult: 1.5, range: 1000.0, fire_cooldown_s: 0.150, reload_time_s: 1.200, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.120, speed_mlt: 1.0 },
        WeaponDef { id: 8, name: "Rocket Launcher", ammo: Some(3.0), reserve_mult: Some(4.0), damage: 25, headshot_mult: 1.0, range: 800.0, fire_cooldown_s: 0.320, reload_time_s: 1.500, is_projectile: true, kill_score: 75, scope: false, melee: false, aim_speed_s: 0.200, speed_mlt: 0.9 },
        WeaponDef { id: 9, name: "Akimbo Uzi", ammo: Some(32.0), reserve_mult: Some(3.0), damage: 16, headshot_mult: 1.5, range: 500.0, fire_cooldown_s: 0.070, reload_time_s: 1.200, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.120, speed_mlt: 1.04 },
        WeaponDef { id: 10, name: "Desert Eagle", ammo: Some(7.0), reserve_mult: Some(4.0), damage: 45, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.450, reload_time_s: 1.000, is_projectile: false, kill_score: 50, scope: false, melee: false, aim_speed_s: 0.110, speed_mlt: 1.0 },
        WeaponDef { id: 11, name: "Alien Blaster", ammo: Some(4.0), reserve_mult: Some(4.0), damage: 45, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.170, reload_time_s: 1.500, is_projectile: false, kill_score: 50, scope: false, melee: false, aim_speed_s: 0.120, speed_mlt: 1.0 },
        WeaponDef { id: 12, name: "Combat Knife", ammo: None, reserve_mult: None, damage: 50, headshot_mult: 1.0, range: 15.0, fire_cooldown_s: 0.250, reload_time_s: 0.0, is_projectile: false, kill_score: 0, scope: false, melee: true, aim_speed_s: 0.100, speed_mlt: 1.1 },
        WeaponDef { id: 13, name: "Crossbow", ammo: Some(1.0), reserve_mult: Some(6.0), damage: 100, headshot_mult: 1.5, range: 700.0, fire_cooldown_s: 0.150, reload_time_s: 0.900, is_projectile: true, kill_score: 75, scope: false, melee: false, aim_speed_s: 0.120, speed_mlt: 1.0 },
        WeaponDef { id: 14, name: "Famas", ammo: Some(24.0), reserve_mult: Some(3.0), damage: 28, headshot_mult: 1.5, range: 900.0, fire_cooldown_s: 0.330, reload_time_s: 1.500, is_projectile: false, kill_score: 0, scope: false, melee: false, aim_speed_s: 0.130, speed_mlt: 0.95 },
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
    // +704/+712/+720: weapon_extras: Vec<i64> (cleared on loadout rebuild; IDA 0x1036050 line 56)
    pub weapon_extras: Vec<i64>,
    // +752/+760/+768: ammos: Vec<f64> (IDA 0x10416b0)
    pub ammos: Vec<f64>,
    // +776/+784/+792: max_ammos: Vec<f64> (IDA 0x10416b0)
    pub max_ammos: Vec<f64>,
    // +800/+808/+816: reloads: Vec<f64> (IDA 0x10416b0)
    pub reloads: Vec<f64>,
    // +992/+1000/+1008: loadout_weapons: Vec<i64> (cloned from weapons at end of IDA 0x1036050 lines 271-294)
    pub loadout_weapons: Vec<i64>,
    // +1528..+1552: secondary_weapon: Option<i64> (tagged Value::Int set on slot 1; IDA 0x1036050 lines 91-94)
    pub secondary_weapon: Option<i64>,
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
    /// True when the player can initiate a slide on the next crouch-landing.
    pub can_slide: bool,
    /// Seconds remaining on slide re-arm lock (`canSlideT`, `player.c:684`, 100 ms).
    pub can_slide_timer: f64,
    /// Smooth crouch progress `0.0..=1.0` (`crouchVal`, ramps at `7.0 / s`).
    pub crouch_val: f64,
    // +3896, +3912, +3920, +3928, +3936: SRM walljump/dash state (IDA 0x1010e10)
    pub srm_timer: f64,
    pub srm_boost: f64,
    pub srm_vel_x: f64,
    pub srm_vel_y: f64,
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
    /// Invulnerability flag toggled by `/god` (`game.deob.js:194733`, `202325`, `202381`).
    pub god_mode: bool,
    /// Collision-free 3D flight flag toggled by `/noclip` (`game.deob.js:194720`, `18664`, `196062`).
    pub noclip: bool,
    /// Equipped `[primary_skin_id, secondary_skin_id]` encoded in S2C `"0"` slot 12 (`KRUNKER_ADD_SKINS`).
    pub skins: [i32; 2],
    pub respawn_timer: f64,
    pub last_input_seq: u32,
    /// Walk-cycle phase emitted in `"k"` slot 6 (`stepVal`, `krunker_link.c:607-608`).
    pub step_val: f64,
    /// Set when `proc_inputs_step` ran since the previous `Room::tick` to prevent double gravity.
    pub input_applied_this_tick: bool,
    /// Wall-clock timestamp (ms) of the last C2S input packet applied to this player.
    pub last_input_at_ms: u64,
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
        Self::new_with_yaw(id, name, team, spawn, 0.0)
    }

    pub fn new_with_yaw(id: u32, name: String, team: u8, spawn: [f64; 3], yaw: f64) -> Self {
        Self {
            id,
            name,
            team,
            weapons: Vec::new(),
            weapon_extras: Vec::new(),
            ammos: Vec::new(),
            max_ammos: Vec::new(),
            reloads: Vec::new(),
            loadout_weapons: Vec::new(),
            secondary_weapon: None,
            class_index: 0,
            x: spawn[0],
            y: spawn[1],
            z: spawn[2],
            spawn_pos: spawn,
            ground_y: spawn[1],
            vel_x: 0.0,
            vel_y: 0.0,
            vel_z: 0.0,
            yaw: wrap_yaw(yaw),
            pitch: 0.0,
            height: PLAYER_HEIGHT,
            head_mlt: 1.0,
            mode_head_mlt: 1.0,
            radius_offset: 0.0,
            slide_timer: 0.0,
            can_slide: true,
            can_slide_timer: 0.0,
            crouch_val: 0.0,
            srm_timer: 0.0,
            srm_boost: 0.0,
            srm_vel_x: 0.0,
            srm_vel_y: 0.0,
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
            god_mode: false,
            noclip: false,
            skins: [-1, -1],
            respawn_timer: 0.0,
            last_input_seq: 0,
            step_val: 0.0,
            input_applied_this_tick: false,
            last_input_at_ms: 0,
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
    /// Three.js XYZ Euler rotation in radians (`[rx, ry, rz]`).
    pub rot: [f64; 3],
}

impl WorldCollider {
    pub fn has_rotation(&self) -> bool {
        self.rot[0].abs() > 1e-6 || self.rot[1].abs() > 1e-6 || self.rot[2].abs() > 1e-6
    }

    /// 3x3 rotation matrix `R = Rx(rx) * Ry(ry) * Rz(rz)` matching Three.js `Euler('XYZ')`.
    pub fn rotation_matrix(&self) -> [[f64; 3]; 3] {
        let (sx, cx) = self.rot[0].sin_cos();
        let (sy, cy) = self.rot[1].sin_cos();
        let (sz, cz) = self.rot[2].sin_cos();
        [
            [cy * cz, -cy * sz, sy],
            [cx * sz + sx * sy * cz, cx * cz - sx * sy * sz, -sx * cy],
            [sx * sz - cx * sy * cz, sx * cz + cx * sy * sz, cx * cy],
        ]
    }

    /// World-space enclosing AABB half-extents for spatial hashing and broadphase checks.
    pub fn world_aabb_half_extents(&self) -> [f64; 3] {
        let hy = if self.col_half_y == 0.0 {
            self.half_y
        } else {
            self.col_half_y
        };
        if !self.has_rotation() {
            return [self.half_x, hy, self.half_z];
        }
        let r = self.rotation_matrix();
        [
            r[0][0].abs() * self.half_x + r[0][1].abs() * hy + r[0][2].abs() * self.half_z,
            r[1][0].abs() * self.half_x + r[1][1].abs() * hy + r[1][2].abs() * self.half_z,
            r[2][0].abs() * self.half_x + r[2][1].abs() * hy + r[2][2].abs() * self.half_z,
        ]
    }
}

/// Per-spawn eligibility metadata (`KrunkNative/shared/src/map.c:1275-1284`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SpawnMeta {
    pub team: u8,
    pub comp: bool,
    pub team_only: bool,
    pub yaw: f64,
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
    /// `v38 - 72`: owner tag (`a5`, non-zero when an owner is assigned; IDA `0x1036830`).
    pub owner_tag: u64,
    /// `v38 - 64`: owner player ID (`a6`; IDA `0x1036830`).
    pub owner_player: Option<u32>,
    pub capture_progress: f64,
    /// `v38 - 88/-80`: pickup weapon ID (`a3`/`a4`; IDA `0x1036830`).
    pub pickup_weapon_id: Option<i64>,
    /// `v38 - 16`: resolved pickup ammo (`a7` or `weapon_table[wid].ammo`; IDA `0x1036830`).
    pub pickup_ammo: f64,
    /// `v38 - 8`: active/pickup flag (`a8`; IDA `0x1036830`).
    pub active: bool,
    /// `v38 - 56..-24`: optional position override (`a9`; IDA `0x1036830`).
    pub pos_override: Option<[f64; 3]>,
}

/// Event emitted at the end of `0x1036830` (`*(result + 896 * v46) = 80; *(result + 896 * v46 + 8) = a2`).
pub const OBJECTIVE_UPDATE_EVENT_TYPE: u64 = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectiveZoneEvent {
    pub event_type: u64,
    pub zone_id: u32,
}

/// Hook/event trace returned by `update_objective_zone` (`IDA 0x1036830`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectiveZoneUpdateResult {
    pub resolved_ammo: f64,
    pub created_entry: bool,
    pub pos_hook_called: bool,
    pub ammo_hook_called: bool,
    pub state_hook_called: bool,
    pub event: ObjectiveZoneEvent,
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
                    owner_tag: 0,
                    owner_player: None,
                    capture_progress: 0.0,
                    pickup_weapon_id: Some(1),
                    pickup_ammo: f64::NAN,
                    active: true,
                    pos_override: None,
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
                rot: [b.rot[0] as f64, b.rot[1] as f64, b.rot[2] as f64],
            };
            let idx = colliders.len();
            colliders.push(col);
            let _ = insert_collider_into_grid_raw(&colliders, &mut grid, idx, SPATIAL_CELL_SIZE);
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
                yaw: s.yaw as f64,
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
        self.spawn_with_yaw_for_index(index).0
    }

    pub fn spawn_with_yaw_for_index(&self, index: usize) -> ([f64; 3], f64) {
        if self.spawns.is_empty() {
            ([0.0, 0.0, 0.0], 0.0)
        } else {
            let idx = index % self.spawns.len();
            let yaw = self.spawn_meta.get(idx).map(|m| m.yaw).unwrap_or(0.0);
            (self.spawns[idx], yaw)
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
            if ray_collider_hitscan(origin, dir, col, dist).is_some() {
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
        self.select_spawn_point_with_yaw(player_id, player_team, players, use_comp, tie_pick)
            .0
    }

    /// Like [`Self::select_spawn_point`], also returning the spawn's initial yaw in radians.
    pub fn select_spawn_point_with_yaw(
        &self,
        player_id: u32,
        player_team: u8,
        players: &[PlayerSim],
        use_comp: bool,
        tie_pick: usize,
    ) -> ([f64; 3], f64) {
        if self.spawns.is_empty() {
            return ([0.0, 0.0, 0.0], 0.0);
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
                let yaw = self.spawn_meta.get(pick).map(|m| m.yaw).unwrap_or(0.0);
                return (self.spawns[pick], yaw);
            }
        }
        let yaw = self.spawn_meta.first().map(|m| m.yaw).unwrap_or(0.0);
        (self.spawns[0], yaw)
    }
    /// IDA 0xfd60f0 | crates/kr-sim/src/game/world.rs:237 (`sub_FD60F0`)
    /// Full-function 1:1 port: bounds-checks `collider_idx`, computes clamped 3D spatial-hash
    /// cell bounds `(min_x..=max_x, min_y..=max_y, min_z..=max_z)`, guards non-empty ranges,
    /// and inserts `collider_idx` into every overlapping cell in `self.grid` using overflow-safe
    /// inclusive `i32` iteration.
    pub fn insert_collider_into_grid(&mut self, collider_idx: usize, cell_size: f64) -> usize {
        insert_collider_into_grid_raw(&self.colliders, &mut self.grid, collider_idx, cell_size)
    }
}

/// IDA 0xfd60f0 | crates/kr-sim/src/game/world.rs:237 (`sub_FD60F0`)
/// Core spatial-hash cell insertion loop operating on `(colliders, grid)`.
fn insert_collider_into_grid_raw(
    colliders: &[WorldCollider],
    grid: &mut HashMap<(i32, i32, i32), Vec<usize>>,
    collider_idx: usize,
    cell_size: f64,
) -> usize {
    // C lines 125-127: if ( v8 <= v7 ) sub_172658(v7, v8, &stru_31EB298);
    assert!(
        collider_idx < colliders.len(),
        "collider index {collider_idx} out of bounds (len {})",
        colliders.len()
    );
    let obj = &colliders[collider_idx];
    let (min_x, min_y, min_z, max_x, max_y, max_z) = spatial_hash_cell_bounds(obj, cell_size);
    // C line 176: if ( v11 <= (int)v9 && v109 <= v121 && v123 <= v45 )
    if min_x > max_x || min_y > max_y || min_z > max_z {
        return 0;
    }
    // C lines 178-337: overflow-safe inclusive triple loop inserting (0, a2) into HashMap<(i32, i32, i32), Vec<_>>
    let mut inserted = 0usize;
    for gx in min_x..=max_x {
        for gy in min_y..=max_y {
            for gz in min_z..=max_z {
                grid.entry((gx, gy, gz)).or_default().push(collider_idx);
                inserted += 1;
            }
        }
    }
    inserted
}

/// IDA 0xfd60f0 | crates/kr-sim/src/game/world.rs:237 (`sub_FD60F0`, lines 128-174)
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
    // C: (v111 - v113 + -6.0 - v124) / cell_size, mirrored for max_x / min_z / max_z and Y bounds
    let [hx, hy, hz] = if obj.has_rotation() {
        obj.world_aabb_half_extents()
    } else {
        [obj.half_x, obj.half_y, obj.half_z]
    };
    let min_x = clamp_cell(obj.x - hx - 6.0 - obj.spatial_margin);
    let min_y = clamp_cell(obj.y - hy - 6.0 - obj.spatial_margin);
    let min_z = clamp_cell(obj.z - hz - 6.0 - obj.spatial_margin);
    let max_x = clamp_cell(obj.x + hx + 6.0 + obj.spatial_margin);
    let max_y = clamp_cell(obj.y + hy + 6.0 + obj.spatial_margin);
    let max_z = clamp_cell(obj.z + hz + 6.0 + obj.spatial_margin);
    (min_x, min_y, min_z, max_x, max_y, max_z)
}

/// IDA 0xff8e80 | crates/kr-sim/src/game/procinputs.rs
/// 1:1 port of player cylinder & AABB collision test (`sub_FF8E80`), extended with OBB
/// intersection for rotated map colliders (`WorldCollider::rot`).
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

    if obj.has_rotation() {
        let rm = obj.rotation_matrix();
        let py_total = player.height + class_height_pad;
        let py_half = py_total * 0.5;
        let pc = [player.x, player.y + py_half, player.z];
        let oc = [obj.x, obj.y + extra_top * 0.5, obj.z];
        let local_h = [obj.half_x + margin, eff_half_y + extra_top * 0.5, obj.half_z + margin];
        let world_h = [
            rm[0][0].abs() * local_h[0] + rm[0][1].abs() * local_h[1] + rm[0][2].abs() * local_h[2],
            rm[1][0].abs() * local_h[0] + rm[1][1].abs() * local_h[1] + rm[1][2].abs() * local_h[2],
            rm[2][0].abs() * local_h[0] + rm[2][1].abs() * local_h[1] + rm[2][2].abs() * local_h[2],
        ];
        let rel = [pc[0] - oc[0], pc[1] - oc[1], pc[2] - oc[2]];
        // World-axis SAT checks
        if rel[0].abs() >= world_h[0] + r
            || rel[1].abs() > world_h[1] + py_half
            || rel[2].abs() >= world_h[2] + r
        {
            return false;
        }
        // OBB local-axis SAT checks (project rel and player AABB onto each OBB column axis)
        for k in 0..3 {
            let proj_rel = (rel[0] * rm[0][k] + rel[1] * rm[1][k] + rel[2] * rm[2][k]).abs();
            let proj_player =
                rm[0][k].abs() * r + rm[1][k].abs() * py_half + rm[2][k].abs() * r;
            if proj_rel >= local_h[k] + proj_player {
                return false;
            }
        }
        return true;
    }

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

/// IDA 0x1010e10 | crates/kr-sim/src/game/srm.rs:223 (`sub_1010E10`)
/// Full result of SRM walljump/dash reflection, jump trigger, vertical impulse, and `sub_10112C0`
/// impulse vector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SrmReflectResult {
    pub dir: [f64; 3],
    pub speed: f64,
    pub impulse: (f64, f64, f64),
    pub did_jump: bool,
    pub vert_vel: f64,
}

/// IDA 0x1010e10 | crates/kr-sim/src/game/srm.rs:223 (`sub_1010E10`, 224 lines)
/// Full-function 1:1 port of SRM walljump / dash velocity reflection, normalization,
/// `sub_FF6C60` jump flag (`a6` / `a8`), IEEE-754 `fmax(base_speed, prev_speed)` preservation,
/// velocity/SRM vertical-component writes (`+3520/+3528/+3536`, `+3920/+3928/+3936`),
/// and impulse vector passed to `sub_10112C0(a1, &dir, speed, 1000.0)`.
#[allow(clippy::too_many_arguments)]
pub fn srm_walljump_reflect_full(
    player: &mut PlayerSim,
    dt_scale: f64,
    move_angle: f64,
    is_walljump: bool,
    force_jump: bool,
    has_move_input: bool,
    damped: bool,
    tls_move_active: bool,
) -> SrmReflectResult {
    let (v51, dir_x, dir_y, dir_z, divisor, prev_x, prev_z) = if is_walljump {
        // C lines 58-60: v18 = *(DWORD *)(a1 + 4536) - 1; if ((unsigned int)v18 >= 4) sub_172658(...)
        let v18 = player.wall_dir_index.wrapping_sub(1);
        assert!(
            v18 < 4,
            "SRM wall_dir_index {} out of bounds (expected 1..=4)",
            player.wall_dir_index
        );
        let [nx, ny, nz] = SRM_WALL_NORMALS[v18 as usize];
        // C lines 65-69: reflect (srm_vel_x, srm_vel_z) across wall normal
        let dot2 = 2.0 * (player.srm_vel_z * nz + player.srm_vel_x * nx);
        let rx = player.srm_vel_x - nx * dot2;
        let rz = player.srm_vel_z - nz * dot2;
        // C lines 70-77: |srm_vel_z| > 0.0075 || |srm_vel_x| > 0.0075 || has_move_input
        let over_thresh =
            player.srm_vel_z.abs() > 0.0075 || player.srm_vel_x.abs() > 0.0075 || has_move_input;
        // C lines 78-87: damp by 0.7 when a8 != 0, update srm_vel_x/z, srm_timer=0, srm_boost=1150.0
        let damp = if damped { 0.7 } else { 1.0 };
        let v27 = rx * damp;
        let v28 = rz * damp;
        player.srm_vel_x = v27;
        player.srm_vel_z = v28;
        player.srm_timer = 0.0;
        player.srm_boost = 1150.0;
        let (dx, dy, dz) = if over_thresh {
            (v27, 0.0, v28)
        } else {
            (nx, ny, nz)
        };
        (0.07000000000000001_f64, dx, dy, dz, 25000.0_f64, v27, v28)
    } else {
        // C lines 103-126: dash branch (a5 == 0)
        player.srm_timer = 0.0;
        let prev_x = player.srm_vel_x;
        let prev_z = player.srm_vel_z;
        let (dx, dz) = if !has_move_input || !tls_move_active {
            let (s, c) = player.yaw.sin_cos();
            (-s, -c)
        } else {
            let (s, c) = (move_angle - player.yaw).sin_cos();
            (c, s)
        };
        (0.035_f64, dx, 0.0, dz, 1500.0_f64, prev_x, prev_z)
    };

    // C lines 128-142: normalize (dir_x, dir_y, dir_z)
    let len_sq = dir_z * dir_z + dir_y * dir_y + dir_x * dir_x;
    let inv_len = if len_sq > 0.0 {
        1.0 / len_sq.sqrt()
    } else {
        1.0
    };
    let dir = [dir_x * inv_len, dir_y * inv_len, dir_z * inv_len];

    // C lines 143-186: jump trigger (sub_FF6C60) and vertical velocity v35 (0.07 / 0.035 / NaN)
    let (did_jump, vert_vel) = if !force_jump {
        if damped {
            player.did_jump = true;
            (true, f64::NAN)
        } else {
            (false, v51)
        }
    } else {
        player.did_jump = true;
        (true, if damped { f64::NAN } else { v51 })
    };

    // C lines 187-219: speed = fmax(dt_scale / divisor + base_speed, sqrt(prev_z^2 + prev_x^2))
    // with exact IEEE-754 NaN propagation matching _mm_cmpunord_sd / _mm_cmpgt_sd
    let base_const = if is_walljump {
        0.0525_f64
    } else {
        0.09999500000000001_f64
    };
    let base_speed = dt_scale / divisor + base_const;
    let prev_speed_sq = prev_z * prev_z + prev_x * prev_x;
    let prev_speed = prev_speed_sq.sqrt();
    let final_speed = if base_speed.is_nan() || prev_speed_sq < 0.0 {
        f64::NAN
    } else if prev_speed.is_nan() {
        base_speed
    } else {
        base_speed.max(prev_speed)
    };

    // C lines 207-211: write velocity (+3520/+3528/+3536) and SRM velocity (+3920/+3928/+3936)
    player.vel_x = 0.0;
    player.vel_y = vert_vel;
    player.vel_z = 0.0;
    player.srm_vel_x = 0.0;
    player.srm_vel_y = vert_vel;
    player.srm_vel_z = 0.0;

    // C lines 212-222: sub_10112C0(a1, &dir, final_speed, 1000.0)
    let impulse = (
        dir[0] * final_speed,
        dir[1] * final_speed,
        dir[2] * final_speed,
    );
    SrmReflectResult {
        dir,
        speed: final_speed,
        impulse,
        did_jump,
        vert_vel,
    }
}

/// IDA 0x1010e10 | crates/kr-sim/src/game/srm.rs:223
/// Walljump / dash velocity reflection and normalization (`sub_1010E10`).
pub fn srm_walljump_reflect(
    player: &mut PlayerSim,
    dt_scale: f64,
    move_angle: f64,
    is_walljump: bool,
    has_move_input: bool,
    damped: bool,
) -> (f64, f64, f64) {
    if is_walljump && (player.wall_dir_index == 0 || player.wall_dir_index > 4) {
        player.wall_dir_index = player.wall_dir_index.clamp(1, 4);
    }
    srm_walljump_reflect_full(
        player,
        dt_scale,
        move_angle,
        is_walljump,
        false,
        has_move_input,
        damped,
        true,
    )
    .impulse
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

/// Ray intersection against a `WorldCollider` (supports rotated OBBs).
pub fn ray_collider_hitscan(
    origin: [f64; 3],
    dir: [f64; 3],
    col: &WorldCollider,
    max_dist: f64,
) -> Option<f64> {
    let eff_half_y = if col.col_half_y == 0.0 {
        col.half_y
    } else {
        col.col_half_y
    };
    if !col.has_rotation() {
        let min = [col.x - col.half_x, col.y - eff_half_y, col.z - col.half_z];
        let max = [col.x + col.half_x, col.y + eff_half_y, col.z + col.half_z];
        return ray_aabb_hitscan(origin, dir, min, max, max_dist);
    }
    let rm = col.rotation_matrix();
    let rel = [origin[0] - col.x, origin[1] - col.y, origin[2] - col.z];
    let local_o = [
        rel[0] * rm[0][0] + rel[1] * rm[1][0] + rel[2] * rm[2][0],
        rel[0] * rm[0][1] + rel[1] * rm[1][1] + rel[2] * rm[2][1],
        rel[0] * rm[0][2] + rel[1] * rm[1][2] + rel[2] * rm[2][2],
    ];
    let local_d = [
        dir[0] * rm[0][0] + dir[1] * rm[1][0] + dir[2] * rm[2][0],
        dir[0] * rm[0][1] + dir[1] * rm[1][1] + dir[2] * rm[2][1],
        dir[0] * rm[0][2] + dir[1] * rm[1][2] + dir[2] * rm[2][2],
    ];
    let min = [-col.half_x, -eff_half_y, -col.half_z];
    let max = [col.half_x, eff_half_y, col.half_z];
    ray_aabb_hitscan(local_o, local_d, min, max, max_dist)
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
        if let Some(t) = ray_collider_hitscan(origin, dir, col, best_dist) {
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

/// IDA 0x1036050 | crates/kr-sim/src/game/player.rs:1021 (`sub_1036050`, 298 lines)
/// Full-function 1:1 port of `Player::set_loadout`:
/// - clears `weapon_extras` (`+720`), `reloads` (`+816`), `ammos` (`+768`), `max_ammos` (`+792`), `weapons` (`+696`)
/// - sets `loadout_id` (`+3944`) and `loadout_dirty = true` (`+4592`)
/// - pushes slot 0 (defaulting to `-1` when absent/None), slot 1 (also updating `secondary_weapon` `+1528`),
///   slot 2, slot 3
/// - appends default melee ID `12` unless already present, `no_melee` (`a11 != 0`), or `config_disable_melee` (`*(a3 + 1844) == 1`)
/// - resolves per-weapon `reloads`/`ammos`/`max_ammos` with config `ammo_override` (`+464/+472`) and
///   per-slot finite `custom_ammos` (`a7/a8`) and `custom_max_ammos` (`a9/a10`) overrides
/// - clones `weapons` into `loadout_weapons` (`+992/+1000/+1008`)
#[allow(clippy::too_many_arguments)]
pub fn set_player_loadout_full(
    player: &mut PlayerSim,
    weapon_table: &[WeaponDef],
    ammo_override: Option<f64>,
    config_disable_melee: bool,
    no_melee: bool,
    loadout_id: i64,
    slots: &[Option<i64>],
    custom_ammos: Option<&[Option<f64>]>,
    custom_max_ammos: Option<&[Option<f64>]>,
) {
    // C lines 56-61: clear +720, set +3944, clear +816, +768, +792, +696
    player.weapon_extras.clear();
    player.loadout_id = loadout_id;
    player.reloads.clear();
    player.ammos.clear();
    player.max_ammos.clear();
    player.weapons.clear();

    // C lines 62-76: v13 = -1; if (a6 != 0 && *a5 == 1) v13 = *(a5 + 8); push v13; +4592 = 1
    let primary = slots.first().and_then(|&w| w).unwrap_or(-1);
    player.weapons.push(primary);
    player.loadout_dirty = true;

    // C lines 78-137: slots 1..=3; slot 1 also writes tagged secondary_weapon at +1528..+1552
    if slots.len() >= 2 {
        if let Some(sec_wid) = slots[1] {
            player.weapons.push(sec_wid);
            player.secondary_weapon = Some(sec_wid);
        }
        if slots.len() != 2 {
            if let Some(wid2) = slots[2] {
                player.weapons.push(wid2);
            }
            if slots.len() > 3 {
                if let Some(wid3) = slots[3] {
                    player.weapons.push(wid3);
                }
            }
        }
    }

    // C lines 138-171: append default melee weapon ID 12 if absent, !no_melee, and *(a3 + 1844) != 1
    if !player.weapons.contains(&DEFAULT_MELEE_WEAPON_ID) && !no_melee && !config_disable_melee {
        player.weapons.push(DEFAULT_MELEE_WEAPON_ID);
    }

    // C lines 172-270: per-weapon reloads, ammos, max_ammos with per-slot custom overrides
    for (idx, &wid) in player.weapons.iter().enumerate() {
        player.reloads.push(0.0);
        let mut ammo = f64::NAN;
        let mut max_ammo = f64::NAN;
        if wid >= 0 {
            if let Some(entry) = weapon_table.get(wid as usize) {
                if let Some(base) = entry.ammo {
                    ammo = ammo_override.unwrap_or(base);
                }
                max_ammo = match entry.reserve_mult {
                    Some(mult) => mult * ammo,
                    None => ammo,
                };
            }
        }
        // C lines 224-230: custom_ammos[idx] when finite (IEEE-754 exponent != 0x7FF)
        if let Some(Some(custom_a)) = custom_ammos.and_then(|s| s.get(idx)).copied() {
            if custom_a.is_finite() {
                ammo = custom_a;
            }
        }
        player.ammos.push(ammo);
        // C lines 248-254: custom_max_ammos[idx] when finite (IEEE-754 exponent != 0x7FF)
        if let Some(Some(custom_m)) = custom_max_ammos.and_then(|s| s.get(idx)).copied() {
            if custom_m.is_finite() {
                max_ammo = custom_m;
            }
        }
        player.max_ammos.push(max_ammo);
    }

    // C lines 271-294: clone weapons (+680/+688/+696) into loadout_weapons (+992/+1000/+1008)
    player.loadout_weapons.clear();
    player.loadout_weapons.extend_from_slice(&player.weapons);
}

/// IDA 0x1036050 | crates/kr-sim/src/game/player.rs:1021 (`Player::set_loadout`)
/// Rebuilds `weapons`, `ammos`, `max_ammos`, `reloads`, and `loadout_weapons`, appending default melee ID `12`.
pub fn set_player_loadout(
    player: &mut PlayerSim,
    weapon_table: &[WeaponDef],
    ammo_override: Option<f64>,
    no_melee: bool,
    loadout_id: i64,
    slots: &[Option<i64>],
) {
    set_player_loadout_full(
        player,
        weapon_table,
        ammo_override,
        false,
        no_melee,
        loadout_id,
        slots,
        None,
        None,
    );
}

/// IDA 0x10416b0 | crates/kr-sim/src/game/player.rs:968 (`sub_10416B0`, 164 lines)
/// Full-function 1:1 port of `Player::reset_ammo`:
/// - clears `reloads` (`+800/+808/+816`), `ammos` (`+752/+760/+768`), `max_ammos` (`+776/+784/+792`)
/// - zeroes 16-byte `reload_state` (`+3960`)
/// - for each weapon ID in `weapons` (`+680/+688/+696`), pushes `0.0` to `reloads`, resolves
///   `WeaponDef` (`stride 2696`, `+160/+168` base ammo with config `+464/+472` `ammo_override`,
///   `+720/+728` `reserve_mult`), or pushes `f64::NAN` (`0x7FF8000000000000`) when `wid < 0` or OOB.
pub fn reset_player_ammo(
    player: &mut PlayerSim,
    weapon_table: &[WeaponDef],
    ammo_override: Option<f64>,
) {
    // C lines 76-79: clear reloads/ammos/max_ammos and zero 16-byte reload_state (+3960)
    player.reloads.clear();
    player.ammos.clear();
    player.max_ammos.clear();
    player.reload_state = 0;

    // C lines 80-157: iterate 0..weapons.len()
    for &wid in &player.weapons {
        player.reloads.push(0.0);
        if wid >= 0 {
            if let Some(entry) = weapon_table.get(wid as usize) {
                // C lines 113-119: if *(v22 + 160) == 1 { use override (+464/+472) if present else *(v22 + 168) } else NAN
                let ammo = match entry.ammo {
                    Some(base) => ammo_override.unwrap_or(base),
                    None => f64::NAN,
                };
                player.ammos.push(ammo);
                // C lines 129-130: if *(v22 + 720) == 1 { v17 = v17 * *(v22 + 728) }
                let max_ammo = match entry.reserve_mult {
                    Some(mult) => ammo * mult,
                    None => ammo,
                };
                player.max_ammos.push(max_ammo);
                continue;
            }
        }
        // C lines 142-155: out-of-range or negative wid -> NAN (0x7FF8000000000000)
        player.ammos.push(f64::NAN);
        player.max_ammos.push(f64::NAN);
    }
}

/// IDA 0x1036830 | crates/kr-sim/src/game/objectives.rs:476 (`sub_1036830`, 216 lines)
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

/// IDA 0x1036830 | crates/kr-sim/src/game/objectives.rs:476 (`sub_1036830`, 216 lines)
/// Full-function 1:1 port of objective pickup/zone update:
/// - looks up `zone_id` in `world.objectives`; if missing and `mode_flag != 1`, returns `None`
///   (if `mode_flag == 1`, creates a new entry)
/// - resolves pickup ammo (`explicit_ammo` or `weapon_table[weapon_id.unwrap_or(0)].ammo` or `NaN`)
///   and writes `zone.pickup_ammo` (`v38 - 16`)
/// - applies `(mode_flag & 1)` position-override (`v38 - 56..-24`) and owner (`v38 - 72/-64`) branches
/// - writes `zone.pickup_weapon_id` (`v38 - 88/-80`) and `zone.active` (`v38 - 8`)
/// - emits `ObjectiveZoneEvent { event_type: 80, zone_id }` (`a1[569..572]`, stride 896 B)
#[allow(clippy::too_many_arguments)]
pub fn update_objective_zone(
    world: &mut SpatialWorld,
    weapon_table: &[WeaponDef],
    mode_flag: u32,
    zone_id: u32,
    weapon_id: Option<i64>,
    owner: Option<(u64, u32)>,
    explicit_ammo: Option<f64>,
    active: bool,
    pos_override: Option<[f64; 3]>,
) -> Option<ObjectiveZoneUpdateResult> {
    // C lines 55-126: lookup zone_id; if missing and mode_flag != 1 return early; if mode_flag == 1 create
    let (idx, created_entry) = match world.objectives.iter().position(|z| z.id == zone_id) {
        Some(i) => (i, false),
        None => {
            if mode_flag != 1 {
                return None;
            }
            let new_pos = pos_override.unwrap_or([0.0, 0.0, 0.0]);
            world.objectives.push(ObjectiveZone {
                id: zone_id,
                x: new_pos[0],
                y: new_pos[1],
                z: new_pos[2],
                radius: 1.0,
                owner_tag: 0,
                owner_player: None,
                capture_progress: 0.0,
                pickup_weapon_id: None,
                pickup_ammo: f64::NAN,
                active: false,
                pos_override: None,
            });
            (world.objectives.len() - 1, true)
        }
    };

    // C lines 128-148: resolve pickup ammo and write *(v38 - 16)
    let resolved_ammo = objective_pickup_ammo(weapon_table, weapon_id, explicit_ammo);
    let zone = &mut world.objectives[idx];
    zone.pickup_ammo = resolved_ammo;

    // C lines 149-189: mode_flag bit 0 controls pos_override / ammo hooks and owner writes
    let mut pos_hook_called = false;
    let mut ammo_hook_called = false;
    if (mode_flag & 1) != 0 {
        if let Some(pos) = pos_override {
            pos_hook_called = true;
            zone.pos_override = Some(pos);
            if let Some((tag, owner_id)) = owner {
                if tag != 0 {
                    zone.owner_tag = tag;
                    zone.owner_player = Some(owner_id);
                }
            }
        } else if let Some((tag, owner_id)) = owner {
            if tag != 0 {
                ammo_hook_called = true;
                zone.pos_override = None;
                zone.owner_tag = tag;
                zone.owner_player = Some(owner_id);
            }
        }
    } else if let Some((tag, owner_id)) = owner {
        if tag != 0 {
            zone.owner_tag = tag;
            zone.owner_player = Some(owner_id);
        }
    }

    // C lines 190-192: write weapon_id (-88/-80) and active flag (-8)
    zone.pickup_weapon_id = weapon_id;
    zone.active = active;

    // C lines 193-214: state hook + enqueue event (type 80, zone_id)
    Some(ObjectiveZoneUpdateResult {
        resolved_ammo,
        created_entry,
        pos_hook_called,
        ammo_hook_called,
        state_hook_called: true,
        event: ObjectiveZoneEvent {
            event_type: OBJECTIVE_UPDATE_EVENT_TYPE,
            zone_id,
        },
    })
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

fn collider_footprint_overlaps(c: &WorldCollider, x: f64, z: f64, r: f64) -> bool {
    if c.is_cylinder {
        return ((c.x - x).powi(2) + (c.z - z).powi(2)).sqrt() < c.half_x + r;
    }
    if !c.has_rotation() {
        return (c.x - x).abs() < c.half_x + r && (c.z - z).abs() < c.half_z + r;
    }
    let world_h = c.world_aabb_half_extents();
    if (c.x - x).abs() >= world_h[0] + r || (c.z - z).abs() >= world_h[2] + r {
        return false;
    }
    if c.rot[0].abs() <= 1e-6 && c.rot[2].abs() <= 1e-6 {
        let (sy, cy) = c.rot[1].sin_cos();
        let dx = x - c.x;
        let dz = z - c.z;
        let lx = dx * cy - dz * sy;
        let lz = dx * sy + dz * cy;
        let px = cy.abs() * r + sy.abs() * r;
        let pz = sy.abs() * r + cy.abs() * r;
        return lx.abs() < c.half_x + px && lz.abs() < c.half_z + pz;
    }
    true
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
        let half_y = if c.has_rotation() {
            c.world_aabb_half_extents()[1]
        } else if c.col_half_y == 0.0 {
            c.half_y
        } else {
            c.col_half_y
        };
        let top = c.y + half_y;
        if collider_footprint_overlaps(c, x, z, r) {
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
        let half_y = if c.has_rotation() {
            c.world_aabb_half_extents()[1]
        } else if c.col_half_y == 0.0 {
            c.half_y
        } else {
            c.col_half_y
        };
        let bottom = c.y - half_y;
        if collider_footprint_overlaps(c, p.x, p.z, r)
            && bottom >= head_now - 1e-9
            && bottom <= head_next
            && best.is_none_or(|b| bottom < b)
        {
            best = Some(bottom);
        }
    }
    best
}

/// Shared vertical integration (gravity, step-up/landing on boxes and ramps, ceiling clamp, kill plane check).
/// Returns `true` when `player.y <= world.death_y` so the caller executes `player_kill`
/// (`KrunkNative/shared/src/game.c:1126-1129`) instead of silently teleporting.
pub fn step_vertical(player: &mut PlayerSim, world: &SpatialWorld, dt: f64) -> bool {
    step_vertical_inner(player, world, dt, true)
}

fn step_vertical_inner(
    player: &mut PlayerSim,
    world: &SpatialWorld,
    dt: f64,
    apply_gravity: bool,
) -> bool {
    let reach = if player.on_ground { CLIMB_HEIGHT } else { 0.01 };
    let support = support_top(world, player, player.x, player.z, player.y + reach);
    if apply_gravity && !player.on_ground {
        player.vel_y -= GRAVITY * dt;
    }
    let dt_ms = dt * 1000.0;
    let dy = if player.vel_y != 0.0 && dt_ms > 0.0 {
        let v_new = player.vel_y * VERTICAL_DECEL.powf(dt_ms);
        let ln_decel_s = VERTICAL_DECEL.ln() * 1000.0;
        let disp = (v_new - player.vel_y) / ln_decel_s;
        player.vel_y = v_new;
        disp
    } else {
        0.0
    };
    let mut new_y = player.y + dy;
    match support {
        Some(top) if new_y <= top + 1e-9 && (player.on_ground || player.vel_y <= 0.0) => {
            new_y = top;
            player.vel_y = 0.0;
            player.on_ground = true;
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
    let prev_yaw = player.yaw;
    player.yaw = wrap_yaw(input.yaw as f64);
    let yaw_delta = ((player.yaw - prev_yaw + std::f64::consts::PI)
        .rem_euclid(std::f64::consts::TAU))
        - std::f64::consts::PI;
    player.pitch = (input.pitch as f64).clamp(-FRAC_PI_2, FRAC_PI_2);
    player.crouching = input.crouch;
    if player.crouching {
        player.crouch_val = (player.crouch_val + CROUCH_SPEED * dt).min(1.0);
    } else {
        player.crouch_val = (player.crouch_val - CROUCH_SPEED * dt).max(0.0);
    }
    player.height = PLAYER_HEIGHT - CROUCH_DISTANCE * player.crouch_val;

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

    // Real v10 horizontal & vertical kinematics (`player.c:2513-2648`, `kr-sim` `0xfe3030`):
    // compute accel/decel -> slide -> jump -> gravity -> horizontal accel -> airStrf -> fixMov integral.
    let was_on_ground = player.on_ground;
    let prev_y = player.y;

    let (sin_y, cos_y) = jump_heading(player);
    let mut move_x = -sin_y * (input.forward as f64) + cos_y * (input.right as f64);
    let mut move_z = -cos_y * (input.forward as f64) - sin_y * (input.right as f64);
    let move_len = move_x.hypot(move_z);
    if move_len > 1.0 {
        move_x /= move_len;
        move_z /= move_len;
    }

    let slow_mult = (1.0 - input.slowdown.clamp(0.0, 0.9)).max(0.1);
    let class_spd = class_speed_mlt(player.class_index);
    let weapon_spd = if player.weapons.is_empty() {
        1.0
    } else {
        weapon_table
            .get(player.active_weapon_id().max(0) as usize)
            .map(|w| w.speed_mlt)
            .unwrap_or(1.0)
    };
    let mut accel = if player.on_ground {
        GROUND_ACCEL * class_spd
    } else {
        AIR_ACCEL
    };
    // Shipped `player.c:2516`: only slow when fully aimed (`aim_val == 0.0` in kr-server's inverted scale).
    if player.aim_val <= 0.0 {
        accel *= AIM_SLOW;
    }
    if player.crouch_val > 0.0 {
        accel *= CROUCH_SPEED_MULT;
    }
    accel *= weapon_spd * slow_mult * dt;

    let mut decel = if player.on_ground {
        GROUND_DECEL
    } else {
        AIR_DECEL
    };

    if player.can_slide_timer > 0.0 {
        player.can_slide_timer = (player.can_slide_timer - dt).max(0.0);
    }
    if player.crouch_val <= 0.5 {
        player.can_slide = true;
    }
    if !player.on_ground || player.crouch_val <= 0.0 {
        player.slide_timer = 0.0;
    }

    if player.slide_timer > 0.0 {
        player.slide_timer = (player.slide_timer - dt).max(0.0);
        if player.slide_timer > 0.0 {
            accel *= 0.25;
            decel = SLIDE_DECEL;
            let spd = player.vel_x.hypot(player.vel_z);
            player.vel_x = -sin_y * spd;
            player.vel_z = -cos_y * spd;
        }
    }

    // Real v10 jump BEFORE gravity and integration (`player.c:1457-1510`, `2553-2568`).
    if player.did_jump && !input.jump {
        player.did_jump = false;
    }
    if !player.did_jump && input.jump && player.on_ground {
        let is_ads = player.aim_val <= 0.0;
        let up = (JUMP_VELOCITY - JUMP_VELOCITY * (CROUCH_JUMP * player.crouch_val))
            * weapon_spd
            * if is_ads { JUMP_AIM_SLOW } else { 1.0 };
        player.vel_y += up;
        player.on_ground = false;
        player.did_jump = true;
        player.slide_timer = 0.0;
        let vel = player.vel_x.hypot(player.vel_z);
        player.vel_x -= JUMP_PUSH * vel * sin_y;
        player.vel_z -= JUMP_PUSH * vel * cos_y;
    }

    // Real v10 (`player.c:2559`): gravity checks `contact` (`was_on_ground`), so the jump tick itself
    // does not subtract gravity before vertical integration (exact v10 apex ~14.25u).
    if player.noclip {
        // Upstream noclip (`game.deob.js:18664-18710, 196062-196158`): 2x accel, no gravity,
        // pitch-aligned vertical flight, and collision bypass.
        accel *= 2.0;
        let mut move_y = (input.forward as f64) * player.pitch.sin();
        if input.jump {
            move_y += 1.0;
        }
        if input.crouch {
            move_y -= 1.0;
        }
        player.vel_x += move_x * accel;
        player.vel_y += move_y * accel;
        player.vel_z += move_z * accel;

        let dt_ms = dt * 1000.0;
        let decay = GROUND_DECEL.powf(dt_ms);
        let ln_decel_s = GROUND_DECEL.ln() * 1000.0;
        let integrate_noclip = |v0: f64| -> (f64, f64) {
            if v0 == 0.0 || dt_ms <= 0.0 {
                return (0.0, v0);
            }
            let v_new = v0 * decay;
            let disp = if ln_decel_s.abs() > 1e-12 {
                (v_new - v0) / ln_decel_s
            } else {
                v0 * dt
            };
            let cropped = if v_new.abs() < MIN_DECEL_VEL {
                0.0
            } else {
                v_new
            };
            (disp, cropped)
        };
        let (dx, next_vx) = integrate_noclip(player.vel_x);
        let (dy, next_vy) = integrate_noclip(player.vel_y);
        let (dz, next_vz) = integrate_noclip(player.vel_z);
        player.x += dx;
        player.y += dy;
        player.z += dz;
        player.vel_x = next_vx;
        player.vel_y = next_vy;
        player.vel_z = next_vz;
        player.ground_y = player.y;
        player.on_ground = true;
        player.air_time = 0.0;
        if player.fire_cooldown > 0.0 {
            player.fire_cooldown = (player.fire_cooldown - dt).max(0.0);
        }
        return;
    }

    if !was_on_ground {
        player.vel_y -= GRAVITY * dt;
    }

    player.vel_x += move_x * accel;
    player.vel_z += move_z * accel;

    // Real v10 airStrf (`player.c:2619-2626`): rotate horizontal air velocity by yaw_delta
    // while holding right/forward-right (turning right) or left/forward-left (turning left).
    if !player.on_ground && yaw_delta != 0.0 {
        let strafe_right = input.right > 0.1 && input.forward >= -0.1 && yaw_delta > 0.0;
        let strafe_left = input.right < -0.1 && input.forward >= -0.1 && yaw_delta < 0.0;
        if strafe_right || strafe_left {
            let vel = player.vel_x.hypot(player.vel_z);
            let dir = (-player.vel_z).atan2(-player.vel_x) + yaw_delta;
            player.vel_x = vel * (dir + std::f64::consts::PI).cos();
            player.vel_z = vel * (dir + std::f64::consts::PI).sin();
        }
    }

    // Axis-separated horizontal move using exact exponential decay integral (`fixMov`)
    // so speed is tickrate-independent and walls slide cleanly.
    let dt_ms = dt * 1000.0;
    let decay = decel.powf(dt_ms);
    let ln_decel_s = decel.ln() * 1000.0;
    let integrate_axis = |v0: f64| -> (f64, f64) {
        if v0 == 0.0 || dt_ms <= 0.0 {
            return (0.0, v0);
        }
        let v_new = v0 * decay;
        let disp = if ln_decel_s.abs() > 1e-12 {
            (v_new - v0) / ln_decel_s
        } else {
            v0 * dt
        };
        let cropped = if v_new.abs() < MIN_DECEL_VEL {
            0.0
        } else {
            v_new
        };
        (disp, cropped)
    };

    let (dx, next_vx) = integrate_axis(player.vel_x);
    let nx = player.x + dx;
    if !blocked_horizontally(world, player, nx, player.z, CLIMB_HEIGHT) {
        player.x = nx;
        player.vel_x = next_vx;
    } else {
        player.vel_x = 0.0;
    }

    let (dz, next_vz) = integrate_axis(player.vel_z);
    let nz = player.z + dz;
    if !blocked_horizontally(world, player, player.x, nz, CLIMB_HEIGHT) {
        player.z = nz;
        player.vel_z = next_vz;
    } else {
        player.vel_z = 0.0;
    }

    if step_vertical_inner(player, world, dt, false) {
        return;
    }

    // Trigger slidehop boost on crouch-landing (`player_reset_step` in `player.c:969-984`).
    if !was_on_ground
        && player.on_ground
        && prev_y > player.y
        && player.crouch_val > 0.0
        && player.can_slide
        && player.can_slide_timer <= 0.0
    {
        player.can_slide = false;
        player.can_slide_timer = SLIDE_LOCK_TIME;
        player.slide_timer = SLIDE_TIME * player.crouch_val;
        player.vel_x *= PLAYER_SLIDE_VEL_MLT;
        player.vel_z *= PLAYER_SLIDE_VEL_MLT;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_world() -> SpatialWorld {
        SpatialWorld {
            map_index: 0,
            map_name: "test".to_string(),
            colliders: Vec::new(),
            ramps: Vec::new(),
            grid: HashMap::new(),
            spawns: Vec::new(),
            spawn_meta: Vec::new(),
            objectives: Vec::new(),
            death_y: DEFAULT_DEATH_Y,
        }
    }

    // --- 0x10416b0: reset_player_ammo ---

    #[test]
    fn reset_player_ammo_covers_all_ida_branches() {
        let mut table = default_weapon_table();
        // Add a custom weapon with ammo: Some(15.0) and reserve_mult: None
        let mut no_mult = table[1];
        no_mult.id = table.len() as i64;
        no_mult.ammo = Some(15.0);
        no_mult.reserve_mult = None;
        let no_mult_id = no_mult.id;
        table.push(no_mult);

        let mut p = PlayerSim::new(1, "p1".into(), 0, [0.0; 3]);
        p.reload_state = 0xDEAD_BEEF;
        p.reloads = vec![9.0, 8.0];
        p.ammos = vec![1.0];
        p.max_ammos = vec![2.0];
        // Weapons: [AR(1), Knife(12, ammo=None), no_mult, negative(-1), OOB(999)]
        p.weapons = vec![1, DEFAULT_MELEE_WEAPON_ID, no_mult_id, -1, 999];

        reset_player_ammo(&mut p, &table, None);
        assert_eq!(p.reload_state, 0);
        assert_eq!(p.reloads, vec![0.0; 5]);
        assert_eq!(p.ammos[0], 30.0);
        assert_eq!(p.max_ammos[0], 90.0);
        assert!(p.ammos[1].is_nan());
        assert!(p.max_ammos[1].is_nan());
        assert_eq!(p.ammos[2], 15.0);
        assert_eq!(p.max_ammos[2], 15.0);
        assert!(p.ammos[3].is_nan());
        assert!(p.max_ammos[3].is_nan());
        assert!(p.ammos[4].is_nan());
        assert!(p.max_ammos[4].is_nan());

        // With ammo_override: applies to weapons with Some(ammo), NOT to ammo: None (melee)
        reset_player_ammo(&mut p, &table, Some(7.0));
        assert_eq!(p.ammos[0], 7.0);
        assert_eq!(p.max_ammos[0], 21.0);
        assert!(p.ammos[1].is_nan());
        assert!(p.max_ammos[1].is_nan());
        assert_eq!(p.ammos[2], 7.0);
        assert_eq!(p.max_ammos[2], 7.0);
    }

    #[test]
    fn reset_player_ammo_empty_weapons() {
        let table = default_weapon_table();
        let mut p = PlayerSim::new(1, "p1".into(), 0, [0.0; 3]);
        p.reload_state = 42;
        p.reloads = vec![1.0];
        p.ammos = vec![1.0];
        p.max_ammos = vec![1.0];
        reset_player_ammo(&mut p, &table, None);
        assert_eq!(p.reload_state, 0);
        assert!(p.reloads.is_empty());
        assert!(p.ammos.is_empty());
        assert!(p.max_ammos.is_empty());
    }

    // --- 0x1036050: set_player_loadout / set_player_loadout_full ---

    #[test]
    fn set_player_loadout_full_covers_all_ida_branches() {
        let table = default_weapon_table();
        let mut p = PlayerSim::new(1, "p1".into(), 0, [0.0; 3]);
        p.weapon_extras = vec![10, 20];
        p.reload_state = 0xCAFE; // 0x1036050 does NOT zero reload_state

        // 4 slots, with custom_ammos (including NaN & +Inf fallbacks) and custom_max_ammos
        set_player_loadout_full(
            &mut p,
            &table,
            None,
            false,
            false,
            7,
            &[Some(1), Some(2), Some(4), Some(0)],
            Some(&[Some(12.0), Some(f64::NAN), Some(f64::INFINITY), None]),
            Some(&[Some(48.0), Some(f64::NEG_INFINITY), Some(99.0), None]),
        );
        assert_eq!(p.loadout_id, 7);
        assert!(p.loadout_dirty);
        assert!(p.weapon_extras.is_empty());
        assert_eq!(p.reload_state, 0xCAFE);
        assert_eq!(p.secondary_weapon, Some(2));
        // Melee 12 appended as 5th weapon
        assert_eq!(p.weapons, vec![1, 2, 4, 0, DEFAULT_MELEE_WEAPON_ID]);
        assert_eq!(p.loadout_weapons, p.weapons);
        assert_eq!(p.reloads, vec![0.0; 5]);
        // Slot 0: custom ammo 12.0, custom max 48.0
        assert_eq!(p.ammos[0], 12.0);
        assert_eq!(p.max_ammos[0], 48.0);
        // Slot 1 (Pistol 10 / 30): NaN custom ammo -> base 10.0; -Inf custom max -> base 30.0
        assert_eq!(p.ammos[1], 10.0);
        assert_eq!(p.max_ammos[1], 30.0);
        // Slot 2 (Revolver 6 / 24): +Inf custom ammo -> base 6.0; custom max 99.0
        assert_eq!(p.ammos[2], 6.0);
        assert_eq!(p.max_ammos[2], 99.0);
        // Slot 3 (Sniper 3 / 12): default
        assert_eq!(p.ammos[3], 3.0);
        assert_eq!(p.max_ammos[3], 12.0);
        // Slot 4 (Knife): NaN
        assert!(p.ammos[4].is_nan());
        assert!(p.max_ammos[4].is_nan());
    }

    #[test]
    fn set_player_loadout_empty_slot0_and_melee_flags() {
        let table = default_weapon_table();
        let mut p = PlayerSim::new(1, "p1".into(), 0, [0.0; 3]);

        // Empty slots -> primary defaults to -1 (IDA line 62: v13 = -1), melee suppressed by config_disable_melee
        set_player_loadout_full(&mut p, &table, None, true, false, 3, &[], None, None);
        assert_eq!(p.weapons, vec![-1]);
        assert_eq!(p.loadout_weapons, vec![-1]);
        assert!(p.ammos[0].is_nan());
        assert!(p.max_ammos[0].is_nan());

        // Already contains melee 12 -> not duplicated
        set_player_loadout_full(
            &mut p,
            &table,
            None,
            false,
            false,
            4,
            &[Some(DEFAULT_MELEE_WEAPON_ID)],
            None,
            None,
        );
        assert_eq!(p.weapons, vec![DEFAULT_MELEE_WEAPON_ID]);
    }

    // --- 0x1010e10: srm_walljump_reflect_full ---

    #[test]
    fn srm_walljump_reflect_full_walljump_and_speed_preservation() {
        let mut p = PlayerSim::new(1, "p1".into(), 0, [0.0; 3]);
        p.wall_dir_index = 1; // normal = [1, 0, 0]
        p.srm_vel_x = -0.2;
        p.srm_vel_z = 0.0;
        p.srm_timer = 5.0;

        // Over threshold, undamped, force_jump=false -> reflects to +x, preserves prev speed 0.2 > 0.0525
        let res = srm_walljump_reflect_full(&mut p, 0.0, 0.0, true, false, false, false, true);
        assert!(!res.did_jump);
        assert!((res.vert_vel - 0.07).abs() < 1e-12);
        assert!((p.vel_y - 0.07).abs() < 1e-12);
        assert!((p.srm_vel_y - 0.07).abs() < 1e-12);
        assert_eq!(p.srm_vel_x, 0.0);
        assert_eq!(p.srm_vel_z, 0.0);
        assert_eq!(p.srm_timer, 0.0);
        assert_eq!(p.srm_boost, 1150.0);
        assert!((res.dir[0] - 1.0).abs() < 1e-12);
        assert!((res.speed - 0.2).abs() < 1e-12);
        assert!((res.impulse.0 - 0.2).abs() < 1e-12);

        // Below threshold + damped -> falls back to wall normal, did_jump=true, vert_vel=NaN
        p.wall_dir_index = 4; // normal = [0, 0, -1]
        p.srm_vel_x = 0.001;
        p.srm_vel_z = 0.001;
        let res2 = srm_walljump_reflect_full(&mut p, 2500.0, 0.0, true, false, false, true, true);
        assert!(res2.did_jump);
        assert!(res2.vert_vel.is_nan());
        assert!(p.vel_y.is_nan());
        assert!(p.srm_vel_y.is_nan());
        assert!((res2.dir[2] - (-1.0)).abs() < 1e-12);
        assert!((res2.speed - (2500.0 / 25000.0 + 0.0525)).abs() < 1e-12);
    }

    #[test]
    fn srm_walljump_reflect_full_dash_and_nan_propagation() {
        let mut p = PlayerSim::new(1, "p1".into(), 0, [0.0; 3]);
        p.yaw = 0.0;
        p.srm_vel_x = 0.0;
        p.srm_vel_z = 0.0;

        // Dash with force_jump=true, damped=false, tls_move_active=false -> (-sin(0), 0, -cos(0)) = (0, 0, -1)
        let res = srm_walljump_reflect_full(&mut p, 150.0, 1.0, false, true, true, false, false);
        assert!(res.did_jump);
        assert!((res.vert_vel - 0.035).abs() < 1e-12);
        assert!((res.dir[2] - (-1.0)).abs() < 1e-12);
        assert!((res.speed - (150.0 / 1500.0 + 0.099995)).abs() < 1e-12);

        // Dash with move input active -> (cos(move_angle - yaw), 0, sin(move_angle - yaw))
        let res_move = srm_walljump_reflect_full(&mut p, 0.0, 0.0, false, false, true, false, true);
        assert!((res_move.dir[0] - 1.0).abs() < 1e-12);
        assert!(res_move.dir[2].abs() < 1e-12);

        // NaN dt_scale propagates NaN speed (IDA _mm_cmpunord_sd)
        let res_nan = srm_walljump_reflect_full(&mut p, f64::NAN, 0.0, false, false, false, false, false);
        assert!(res_nan.speed.is_nan());
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn srm_walljump_reflect_full_panics_on_invalid_wall_dir() {
        let mut p = PlayerSim::new(1, "p1".into(), 0, [0.0; 3]);
        p.wall_dir_index = 0;
        let _ = srm_walljump_reflect_full(&mut p, 0.0, 0.0, true, false, false, false, true);
    }

    // --- 0xfd60f0: spatial_hash_cell_bounds & insert_collider_into_grid ---

    #[test]
    fn insert_collider_into_grid_inserts_all_cells_and_handles_empty_bounds() {
        let mut w = empty_world();
        w.colliders.push(WorldCollider {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            half_x: 10.0,
            half_y: 10.0,
            half_z: 10.0,
            spatial_margin: 2.0,
            ..Default::default()
        });
        // (-18..18) / 64 -> cells -1..=0 on all 3 axes -> 2*2*2 = 8 cells
        let count = w.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
        assert_eq!(count, 8);
        assert_eq!(w.grid.len(), 8);
        for gx in -1..=0 {
            for gy in -1..=0 {
                for gz in -1..=0 {
                    assert_eq!(w.grid.get(&(gx, gy, gz)), Some(&vec![0]));
                }
            }
        }

        // Inverted bounds (min > max) -> 0 insertions
        w.colliders.push(WorldCollider {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            half_x: -100.0,
            half_y: 1.0,
            half_z: 1.0,
            ..Default::default()
        });
        assert_eq!(w.insert_collider_into_grid(1, SPATIAL_CELL_SIZE), 0);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn insert_collider_into_grid_panics_on_oob() {
        let mut w = empty_world();
        w.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
    }

    // --- 0x1036830: objective_pickup_ammo & update_objective_zone ---

    #[test]
    fn update_objective_zone_covers_all_ida_branches() {
        let table = default_weapon_table();
        let mut w = empty_world();

        // Missing zone with mode_flag != 1 -> early return None
        assert!(update_objective_zone(&mut w, &table, 0, 99, Some(1), None, None, true, None).is_none());
        assert!(w.objectives.is_empty());

        // Missing zone with mode_flag == 1 -> creates zone, resolves AR ammo (30.0), sets pos_override & owner
        let r1 = update_objective_zone(
            &mut w,
            &table,
            1,
            99,
            Some(1),
            Some((1, 42)),
            None,
            true,
            Some([10.0, 20.0, 30.0]),
        )
        .expect("mode_flag==1 creates zone");
        assert!(r1.created_entry);
        assert!(r1.pos_hook_called);
        assert!(!r1.ammo_hook_called);
        assert!(r1.state_hook_called);
        assert_eq!(r1.resolved_ammo, 30.0);
        assert_eq!(r1.event, ObjectiveZoneEvent { event_type: 80, zone_id: 99 });
        assert_eq!(w.objectives[0].pos_override, Some([10.0, 20.0, 30.0]));
        assert_eq!(w.objectives[0].owner_player, Some(42));
        assert!(w.objectives[0].active);

        // Existing zone with mode_flag=1, pos_override=None, owner=Some((2, 77)), explicit_ammo=Some(12.5)
        // -> clears pos_override, triggers ammo_hook
        let r2 = update_objective_zone(
            &mut w,
            &table,
            1,
            99,
            Some(0),
            Some((2, 77)),
            Some(12.5),
            false,
            None,
        )
        .expect("existing zone updated");
        assert!(!r2.created_entry);
        assert!(!r2.pos_hook_called);
        assert!(r2.ammo_hook_called);
        assert_eq!(r2.resolved_ammo, 12.5);
        assert_eq!(w.objectives[0].pos_override, None);
        assert_eq!(w.objectives[0].owner_tag, 2);
        assert_eq!(w.objectives[0].owner_player, Some(77));
        assert!(!w.objectives[0].active);

        // Existing zone with mode_flag=0 (bit 0 clear) -> updates owner without pos/ammo hooks; weapon_id=None -> wid 0 (Sniper ammo 3.0)
        let r3 = update_objective_zone(
            &mut w,
            &table,
            0,
            99,
            None,
            Some((3, 88)),
            None,
            true,
            Some([1.0, 2.0, 3.0]),
        )
        .expect("existing zone updated with mode_flag=0");
        assert!(!r3.pos_hook_called);
        assert!(!r3.ammo_hook_called);
        assert_eq!(r3.resolved_ammo, 3.0);
        assert_eq!(w.objectives[0].owner_player, Some(88));
        assert_eq!(w.objectives[0].pickup_weapon_id, None);
    }

    #[test]
    fn v10_jump_apex_and_constants() {
        assert_eq!(GRAVITY, 150.0);
        assert_eq!(JUMP_VELOCITY, 72.0);
        assert_eq!(CROUCH_HEIGHT, 8.0);

        let mut w = empty_world();
        w.colliders.push(WorldCollider {
            x: 0.0,
            y: -1.0,
            z: 0.0,
            half_x: 100.0,
            half_y: 1.0,
            half_z: 100.0,
            ..Default::default()
        });
        w.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
        let wt = default_weapon_table();
        let mut p = PlayerSim::new(1, "jumper".into(), 0, [0.0, 0.0, 0.0]);

        let dt = 1.0 / 60.0;
        let mut max_y = 0.0_f64;
        for tick in 0..80 {
            let input = PlayerInputStep {
                jump: tick == 0,
                ..Default::default()
            };
            proc_inputs_step(&mut p, &input, &w, &wt, dt);
            max_y = max_y.max(p.y);
        }
        assert!(
            (14.0..=14.8).contains(&max_y),
            "expected v10 jump apex ~14.63u with fixMov VERTICAL_DECEL=0.9993, got {max_y}"
        );
        assert!(p.on_ground && p.y.abs() < 1e-6);
    }

    #[test]
    fn v10_rotated_collider_obb_collision() {
        // Thin wall: 20u wide along local X, 2u thick along local Z, rotated 90 deg around Y.
        // In world space it spans X: [-1, 1], Z: [-10, 10] (NOT X: [-10, 10], Z: [-1, 1]).
        let wall = WorldCollider {
            x: 0.0,
            y: 5.0,
            z: 0.0,
            half_x: 10.0,
            half_y: 5.0,
            half_z: 1.0,
            rot: [0.0, std::f64::consts::FRAC_PI_2, 0.0],
            ..Default::default()
        };

        // Player at (0, 0, 8) is inside the rotated wall -> must collide.
        let p_hit = PlayerSim::new(1, "hit".into(), 0, [0.0, 0.0, 8.0]);
        assert!(
            player_collides_world(&p_hit, PLAYER_RADIUS, 0.0, true, &wall, 0.0),
            "rotated wall must block along its real rotated Z extent"
        );

        // Player at (8, 0, 0) is outside the rotated wall (would have hit an unrotated phantom wall).
        let p_clear = PlayerSim::new(2, "clear".into(), 0, [8.0, 0.0, 0.0]);
        assert!(
            !player_collides_world(&p_clear, PLAYER_RADIUS, 0.0, true, &wall, 0.0),
            "rotated wall must NOT create a phantom wall along its unrotated X extent"
        );
    }

    #[test]
    fn v10_slidehop_boosts_horizontal_velocity() {
        let mut w = empty_world();
        w.colliders.push(WorldCollider {
            x: 0.0,
            y: -1.0,
            z: 0.0,
            half_x: 500.0,
            half_y: 1.0,
            half_z: 500.0,
            ..Default::default()
        });
        w.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
        let wt = default_weapon_table();
        let mut p = PlayerSim::new(1, "slider".into(), 0, [0.0, 0.0, 0.0]);
        let dt = 1.0 / 60.0;

        // Build horizontal speed on the ground, then jump, then crouch into landing.
        for _ in 0..30 {
            proc_inputs_step(
                &mut p,
                &PlayerInputStep {
                    forward: 1.0,
                    ..Default::default()
                },
                &w,
                &wt,
                dt,
            );
        }
        proc_inputs_step(
            &mut p,
            &PlayerInputStep {
                forward: 1.0,
                jump: true,
                ..Default::default()
            },
            &w,
            &wt,
            dt,
        );
        assert!(!p.on_ground);
        let pre_land_speed = p.vel_x.hypot(p.vel_z);
        let mut slid = false;
        for _ in 0..90 {
            let was_air = !p.on_ground;
            let falling = p.vel_y < 0.0;
            proc_inputs_step(
                &mut p,
                &PlayerInputStep {
                    forward: 1.0,
                    crouch: falling,
                    ..Default::default()
                },
                &w,
                &wt,
                dt,
            );
            if was_air && p.on_ground {
                let post_land_speed = p.vel_x.hypot(p.vel_z);
                assert!(p.slide_timer > 0.3, "expected slide_timer set on crouch landing, got {}", p.slide_timer);
                assert!(
                    post_land_speed > pre_land_speed * 1.05,
                    "expected slidehop boost: pre={pre_land_speed}, post={post_land_speed}"
                );
                slid = true;
                break;
            }
        }
        assert!(slid, "player should land and trigger slidehop");
    }

    #[test]
    fn v10_class_and_weapon_speed_multipliers() {
        let mut w = empty_world();
        w.colliders.push(WorldCollider {
            x: 0.0,
            y: -1.0,
            z: 0.0,
            half_x: 500.0,
            half_y: 1.0,
            half_z: 500.0,
            ..Default::default()
        });
        w.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
        let wt = default_weapon_table();

        let mut fast = PlayerSim::new(1, "rng".into(), 0, [0.0, 0.0, 0.0]);
        set_player_loadout(&mut fast, &wt, None, false, 2, &[Some(3)]);
        fast.class_index = 2; // Run N Gun (1.18) + SMG (1.04)

        let mut slow = PlayerSim::new(2, "snp".into(), 0, [0.0, 0.0, 0.0]);
        set_player_loadout(&mut slow, &wt, None, false, 3, &[Some(6)]);
        slow.class_index = 3; // Spray N Pray (0.9) + LMG (0.79)

        let step = PlayerInputStep {
            forward: 1.0,
            ..Default::default()
        };
        for _ in 0..20 {
            proc_inputs_step(&mut fast, &step, &w, &wt, 0.05);
            proc_inputs_step(&mut slow, &step, &w, &wt, 0.05);
        }
        assert!(
            fast.vel_z.abs() > slow.vel_z.abs() * 1.5,
            "Run N Gun + SMG ({}) must be significantly faster than Spray N Pray + LMG ({})",
            fast.vel_z.abs(),
            slow.vel_z.abs()
        );
    }

    #[test]
    fn air_strafe_rotates_air_velocity_on_turning() {
        let w = empty_world();
        let wt = default_weapon_table();
        let mut p = PlayerSim::new(1, "strafer".into(), 0, [0.0, 20.0, 0.0]);
        p.on_ground = false;
        p.vel_x = 0.0;
        p.vel_z = -50.0;
        p.yaw = 0.0;

        let yaw_step = 0.25_f32;
        proc_inputs_step(
            &mut p,
            &PlayerInputStep {
                forward: std::f32::consts::FRAC_1_SQRT_2,
                right: std::f32::consts::FRAC_1_SQRT_2,
                yaw: yaw_step,
                ..Default::default()
            },
            &w,
            &wt,
            1.0 / 60.0,
        );

        assert!(
            p.vel_x.abs() > 10.0,
            "expected airStrf to rotate air velocity into X, got vel=({}, {})",
            p.vel_x,
            p.vel_z
        );
    }

    #[test]
    fn jump_push_boosts_horizontal_speed_on_jump() {
        let mut w = empty_world();
        w.colliders.push(WorldCollider {
            x: 0.0,
            y: -1.0,
            z: 0.0,
            half_x: 500.0,
            half_y: 1.0,
            half_z: 500.0,
            ..Default::default()
        });
        w.insert_collider_into_grid(0, SPATIAL_CELL_SIZE);
        let wt = default_weapon_table();
        let mut p = PlayerSim::new(1, "jumper".into(), 0, [0.0, 0.0, 0.0]);
        let dt = 1.0 / 60.0;

        for _ in 0..20 {
            proc_inputs_step(
                &mut p,
                &PlayerInputStep {
                    forward: 1.0,
                    ..Default::default()
                },
                &w,
                &wt,
                dt,
            );
        }
        let speed_before = p.vel_x.hypot(p.vel_z);
        proc_inputs_step(
            &mut p,
            &PlayerInputStep {
                forward: 1.0,
                jump: true,
                ..Default::default()
            },
            &w,
            &wt,
            dt,
        );
        let speed_after = p.vel_x.hypot(p.vel_z);
        assert!(
            speed_after > speed_before * 1.05,
            "expected jump_push to boost horizontal speed: before={speed_before}, after={speed_after}"
        );
    }

    #[test]
    fn spawn_on_burg_and_walk_60_frames_moves_freely() {
        let w = SpatialWorld::load_default_burg();
        let wt = default_weapon_table();
        let (spawn, yaw) = w.spawn_with_yaw_for_index(0);
        let mut p = PlayerSim::new_with_yaw(1, "walker".into(), 0, spawn, yaw);
        let start = [p.x, p.y, p.z];
        let dt = 1.0 / 60.0;

        for seq in 1..=60 {
            proc_inputs_step(
                &mut p,
                &PlayerInputStep {
                    seq,
                    forward: 1.0,
                    yaw: yaw as f32,
                    ..Default::default()
                },
                &w,
                &wt,
                dt,
            );
        }
        let dist = ((p.x - start[0]).powi(2) + (p.z - start[2]).powi(2)).sqrt();
        assert!(
            dist > 10.0,
            "expected player on Burg to walk > 10.0u in 60 frames, got {dist:.3} (start={start:?}, end=({}, {}, {}))",
            p.x,
            p.y,
            p.z
        );
    }
}
