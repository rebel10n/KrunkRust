// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// 1:1 IDA Pro 9.4 Hex-Rays port of kr-sim physics, actions, player, world, srm, objectives, and client core.
// Source bodies: _meta/ida-playable/
//   0xff6c60 (procinputs::jump), 0xff7ef0 (procinputs::slide), 0xff8e80 (procinputs::collision),
//   0x1002680 (actions::shoot), 0x100aa70 (actions::hitscan), 0x1010e10 (srm::walljump),
//   0x1035430 (client::upsert_player), 0x1036050 (player::set_loadout), 0x10416b0 (player::reset_ammo),
//   0xfd60f0 (world::spatial_hash), 0x1036830 (objectives::pickup), 0x103aa40 (world::ai::remove).
//
// NOTE: The shipped Krunker beta binary contains NO offline bot AI and NO local match/score/kill/timer/respawn
// engine (all match state is server-authoritative). Do not invent them.

use glam::Vec3;
use kr_assets::map_loader::{ArenaMap, PREFAB_CYLINDER};
use kr_data::game_data::GameData;
use kr_entity::world_types::{
    EntitySnapshot, GameMode, HitMarker, KillFeedEntry, Projectile, SimInput, SimSoundEvent, Team,
    Tracer, CROUCH_EYE_HEIGHT, PLAYER_EYE_HEIGHT, PLAYER_HEIGHT, PLAYER_RADIUS,
};
use kr_protocol::wire::ServerPacket;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

/// Exact binary Player struct size (IDA 0x1035430: `4616 * v7`, `memcpy(..., 0x1208u)`).
pub const PLAYER_STRUCT_SIZE: usize = 4616;
/// Exact binary WorldObj struct stride (IDA 0xfd60f0: `368 * v7`).
pub const WORLD_OBJ_STRIDE: usize = 368;
/// Exact binary WeaponDef struct stride (IDA 0x10416b0, 0x1036050: `2696 * v19`).
pub const WEAPON_DEF_STRIDE: usize = 2696;
/// Exact binary ClassDef struct stride (IDA 0xff8e80: `736 * class_index`).
pub const CLASS_DEF_STRIDE: usize = 736;
/// Exact binary Server AI entity stride (IDA 0x103aa40: `832 * v2`).
pub const SERVER_AI_ENTITY_STRIDE: usize = 832;
/// Exact binary SimEvent slot stride (IDA 0xff6a10: `896` bytes).
pub const SIM_EVENT_STRIDE: usize = 896;
/// Default melee weapon ID appended by `set_player_loadout` (IDA 0x1036050: `v21[v15++] = 12`).
pub const DEFAULT_MELEE_WEAPON_ID: i64 = 12;
/// Seconds the muzzle flash stays visible after a shot.
pub const MUZZLE_FLASH_SECONDS: f64 = 0.2;

/// Player simulation state with exact IDA-recovered field offsets (`4,616 B = 0x1208`).
#[derive(Debug, Clone)]
pub struct RealPlayerState {
    pub id: u32,
    pub name: String,
    pub team: Team,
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
    // +3504: ground_y / prev_y (IDA 0xff7ef0 line 130)
    pub ground_y: f64,
    // +3512, +3520, +3528: velocity vector (IDA 0xff7ef0 lines 132, 802)
    pub vel_x: f64,
    pub vel_y: f64,
    pub vel_z: f64,
    // +3544 (*((double*)p + 443)): yaw / y_dir in radians (IDA 0xff6c60 line 538, 0x1002680 line 1700)
    pub yaw: f64,
    // pitch in radians (IDA 0x1002680 line 1701)
    pub pitch: f64,
    // +3576: player height (IDA 0xff8e80)
    pub height: f64,
    // +3624: player radius offset (IDA 0xff8e80)
    pub radius_offset: f64,
    // +3656: slide_timer (IDA 0xff7ef0 line 133)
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
    // +4546: crouching / can_slide (IDA 0xff7ef0 line 134)
    pub crouching: bool,
    // +4569: on_ground (IDA 0xff7ef0 line 130)
    pub on_ground: bool,
    // +4592: loadout_dirty (IDA 0x1036050)
    pub loadout_dirty: bool,
    // ADS progress (0.0..=1.0; IDA 0xff5d90)
    pub ads_progress: f64,
    // Active weapon slot index (0..weapons.len())
    pub weapon_slot: u8,
    // Server-reconciled vitals
    pub health: f64,
    pub max_health: f64,
    pub alive: bool,
    // Firing model state (client-side prediction).
    pub prev_shoot: bool,
    pub fire_cooldown: f64,
    pub reload_timer: f64,
    pub muzzle_flash: f64,
}

// ADAPTER wrapping IDA 0x1035430 (4616 B Player struct default zero-init)
impl Default for RealPlayerState {
    // ADAPTER wrapping IDA 0x1035430
    fn default() -> Self {
        Self {
            id: 0,
            name: String::new(),
            team: Team::None,
            weapons: Vec::new(),
            ammos: Vec::new(),
            max_ammos: Vec::new(),
            reloads: Vec::new(),
            class_index: 0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            ground_y: 0.0,
            vel_x: 0.0,
            vel_y: 0.0,
            vel_z: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            height: 0.0,
            radius_offset: 0.0,
            slide_timer: 0.0,
            srm_timer: 0.0,
            srm_boost: 0.0,
            srm_vel_x: 0.0,
            srm_vel_z: 0.0,
            loadout_id: 0,
            reload_state: 0,
            wall_dir_index: 0,
            crouching: false,
            on_ground: false,
            loadout_dirty: false,
            ads_progress: 0.0,
            weapon_slot: 0,
            health: 0.0,
            max_health: 0.0,
            alive: false,
            prev_shoot: false,
            fire_cooldown: 0.0,
            reload_timer: 0.0,
            muzzle_flash: 0.0,
        }
    }
}

/// World collision volume with exact IDA-recovered field offsets (`WorldObj` stride = 368 B; IDA 0xff8e80, 0xfd60f0).
#[derive(Debug, Clone, Default)]
pub struct WorldCollider {
    // +112, +120, +128: center position
    pub x: f64,
    pub y: f64,
    pub z: f64,
    // +136, +144, +152: half extents
    pub half_x: f64,
    pub half_z: f64,
    pub half_y: f64,
    // +160: optional collision half_y override (falls back to half_y if 0.0)
    pub col_half_y: f64,
    // +176: spatial hash padding margin (IDA 0xfd60f0)
    pub spatial_margin: f64,
    // +348: cylinder flag
    pub is_cylinder: bool,
    // +350: tall bounds flag (+500.0 height when a2 == 0)
    pub tall_bounds: bool,
}

/// Weapon table entry with exact IDA-recovered offsets (`WeaponDef` stride = 2696 B; IDA 0x1036050, 0x10416b0).
#[derive(Debug, Clone, Copy, Default)]
pub struct WeaponTableEntry {
    // +160/+168: Option<f64> base magazine ammo
    pub ammo: Option<f64>,
    // +720/+728: Option<f64> reserve ammo multiplier
    pub reserve_mult: Option<f64>,
}

/// Server-driven custom-map AI entity state (stride 832 B; IDA 0x103aa40, 0xfdf910).
/// NOTE: Strictly server-replicated; the shipped binary has NO offline bot AI.
#[derive(Debug, Clone, Default)]
pub struct ServerAiEntity {
    // +48: state tag (2 = inactive/removed)
    pub state: u64,
    // +568: entity ID
    pub id: f64,
    // +820: active flag
    pub active: bool,
}

/// IDA 0xff8e80 | crates/kr-sim/src/game/procinputs.rs
/// 1:1 port of player cylinder & AABB collision test (`sub_FF8E80`).
pub fn sub_ff8e80(
    player: &RealPlayerState,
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
        // C: v8 = *(double *)(a1 + 3480); v9 = *(double *)(a4 + 152);
        // C: if ( *(double *)(a4 + 120) + v9 < v8 || v8 + *(double *)(a1 + 3576) < *(double *)(a4 + 120) - v9 ) return false;
        if obj.y + obj.half_y < player.y || player.y + player.height < obj.y - obj.half_y {
            return false;
        }
        // C: v10 = *(double *)(a4 + 112) - *(double *)(a1 + 3472);
        // C: v11 = v7 + *(double *)(a4 + 136) < sqrt(dz*dz + dx*dx); return !v11;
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
    // C: v17 = (!a2 && obj.tall_bounds) ? 500.0 : 0.0;
    let extra_top = if !a2_exact_height && obj.tall_bounds {
        500.0
    } else {
        0.0
    };

    // C: v19 = *(double *)(a4 + 136) + a5;
    // C: if ( v18 + v19 > player.x - v7 && player.x + v7 > v18 - v19 )
    let ex = obj.half_x + margin;
    if obj.x + ex > player.x - r && player.x + r > obj.x - ex {
        // C: v20 = a5 + *(double *)(a4 + 144);
        let ez = obj.half_z + margin;
        if obj.z + ez > player.z - r && player.z + r > obj.z - ez {
            // C: if ( v17 + v16 + obj.y >= player.y )
            if extra_top + eff_half_y + obj.y >= player.y {
                // C: return !(player.y + class_height_pad + player.height < obj.y - eff_half_y);
                return player.y + class_height_pad + player.height >= obj.y - eff_half_y;
            }
        }
    }
    false
}

/// IDA 0x1002680 (lines 1700-1701) | crates/kr-sim/src/game/actions.rs:1360
/// Computes unit aim ray direction from IDA `sincos(yaw + PI)` and `sincos(pitch)`.
pub fn weapon_fire_direction(player: &RealPlayerState) -> (f64, f64, f64) {
    // C: sincos(*(double *)(v519 + 3544) + 3.141592653589793, &v630, &v629);
    let (sin_yaw, cos_yaw) = (player.yaw + std::f64::consts::PI).sin_cos();
    // C: sincos(v608, &v632, &v631);
    let (sin_pitch, cos_pitch) = player.pitch.sin_cos();
    (sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch)
}

/// IDA 0xff6c60 (line 538) | crates/kr-sim/src/game/procinputs.rs
/// Computes horizontal jump direction vector from `sincos(player.yaw)`.
pub fn sub_ff6c60(player: &RealPlayerState) -> (f64, f64) {
    // C: sincos(x: *((double *)v7 + 443), &sinx, &cosx);
    player.yaw.sin_cos()
}

/// IDA 0xff7ef0 (lines 130-134, 802) | crates/kr-sim/src/game/procinputs.rs
/// Applies slide velocity guard & vertical scale from `sub_FF7EF0`.
pub fn sub_ff7ef0(player: &mut RealPlayerState, vel_y_scale: f64) -> bool {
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

/// IDA 0x1036050 | crates/kr-sim/src/game/player.rs:1021 (`Player::set_loadout`)
/// Clears and rebuilds `weapons`, `ammos`, `max_ammos`, and `reloads`, appending default melee ID `12`.
pub fn set_player_loadout(
    player: &mut RealPlayerState,
    weapon_table: &[WeaponTableEntry],
    ammo_override_config: Option<f64>,
    no_melee_config: bool,
    loadout_id: i64,
    slots: &[Option<i64>],
    explicit_ammos: &[Option<f64>],
    explicit_max_ammos: &[Option<f64>],
    suppress_default_melee: bool,
) {
    // C: *(_QWORD *)(a1 + 3944) = a4; clear reloads (+816), ammos (+768), max_ammos (+792), weapons (+696)
    player.loadout_id = loadout_id;
    player.reloads.clear();
    player.ammos.clear();
    player.max_ammos.clear();
    player.weapons.clear();

    // C: v13 = -1; if ( a6 != 0 && *(_DWORD *)a5 == 1 ) v13 = *(_QWORD *)(a5 + 8);
    let primary = slots.first().and_then(|&w| w).unwrap_or(-1);
    player.weapons.push(primary);
    // C: *(_BYTE *)(a1 + 4592) = 1;
    player.loadout_dirty = true;

    // C: push optional slots 1, 2, 3
    for &slot in slots.iter().skip(1).take(3) {
        if let Some(wid) = slot {
            player.weapons.push(wid);
        }
    }

    // C: if (!weapons.contains(&12) && !a11 && *(_BYTE *)(a3 + 1844) != 1) weapons.push(12);
    if !player.weapons.contains(&DEFAULT_MELEE_WEAPON_ID)
        && !suppress_default_melee
        && !no_melee_config
    {
        player.weapons.push(DEFAULT_MELEE_WEAPON_ID);
    }

    // C: loop over weapons: push reload=0.0, compute ammo (+160/+168) and max_ammo (+720/+728)
    for (idx, &wid) in player.weapons.iter().enumerate() {
        player.reloads.push(0.0);
        let (mut ammo, mut max_ammo) = (f64::NAN, f64::NAN);
        if wid >= 0 {
            if let Some(entry) = weapon_table.get(wid as usize) {
                if let Some(base_ammo) = entry.ammo {
                    // C: if ( (*(_BYTE *)(a3 + 464) & 1) != 0 ) v34 = (double *)(a3 + 472);
                    ammo = ammo_override_config.unwrap_or(base_ammo);
                }
                // C: if ( *(_DWORD *)(v33 + 720) == 1 ) v27 = *(double *)(v33 + 728) * v32; else v27 = v32;
                max_ammo = match entry.reserve_mult {
                    Some(mult) => mult * ammo,
                    None => ammo,
                };
            }
        }
        // C: if ( ((bits >> 52) & 0x7FF) == 0x7FF ) keep default (reject NaN/Inf)
        if let Some(Some(exp_ammo)) = explicit_ammos.get(idx) {
            if exp_ammo.is_finite() {
                ammo = *exp_ammo;
            }
        }
        player.ammos.push(ammo);

        if let Some(Some(exp_max)) = explicit_max_ammos.get(idx) {
            if exp_max.is_finite() {
                max_ammo = *exp_max;
            }
        }
        player.max_ammos.push(max_ammo);
    }
}

/// IDA 0x10416b0 | crates/kr-sim/src/game/player.rs:968 (`Player::reset_ammo`)
/// Resets `reloads`, `ammos`, `max_ammos`, and `reload_state` (`+3960`) from `weapon_table` (stride `2696 B`).
pub fn reset_player_ammo(
    player: &mut RealPlayerState,
    weapon_table: &[WeaponTableEntry],
    ammo_override_config: Option<f64>,
) {
    // C: *(_QWORD *)(a1 + 816) = 0; *(_QWORD *)(a1 + 768) = 0; *(_QWORD *)(a1 + 792) = 0;
    // C: *(_OWORD *)(a1 + 3960) = 0;
    player.reloads.clear();
    player.ammos.clear();
    player.max_ammos.clear();
    player.reload_state = 0;

    // C: for ( i = 0; i != v14; ++i )
    for &wid in &player.weapons {
        player.reloads.push(0.0);
        if wid >= 0 {
            if let Some(entry) = weapon_table.get(wid as usize) {
                let ammo = match entry.ammo {
                    Some(base) => ammo_override_config.unwrap_or(base),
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
        // C: *(_QWORD *)(*(_QWORD *)(a1 + 760) + 8 * v25) = 0x7FF8000000000000LL; (NaN)
        player.ammos.push(f64::NAN);
        player.max_ammos.push(f64::NAN);
    }
}

/// IDA 0xfd60f0 | crates/kr-sim/src/game/world.rs
/// Computes spatial-hash grid cell bounds `(min_x, min_y, min_z, max_x, max_y, max_z)` for a `WorldCollider`.
pub fn spatial_hash_cell_bounds(obj: &WorldCollider, cell_size: f64) -> (i32, i32, i32, i32, i32, i32) {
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

/// IDA 0x1010e10 | crates/kr-sim/src/game/srm.rs
/// Walljump / dash velocity reflection and normalization (`sub_1010E10`).
/// Wall normals `dbl_25A07F0` indexed by `wall_dir_index - 1` (0..4).
const SRM_WALL_NORMALS: [[f64; 3]; 4] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

/// IDA 0x1010e10 | crates/kr-sim/src/game/srm.rs
pub fn srm_walljump_reflect(
    player: &mut RealPlayerState,
    dt_scale: f64,
    move_angle: f64,
    is_walljump: bool,
    has_move_input: bool,
    damped: bool,
) -> (f64, f64, f64) {
    let (dir_x, dir_y, dir_z, divisor) = if is_walljump {
        // C: v18 = *(_DWORD *)(a1 + 4536) - 1; (0..4)
        let idx = player.wall_dir_index.saturating_sub(1).min(3) as usize;
        let [nx, ny, nz] = SRM_WALL_NORMALS[idx];
        // C: v21 = vel_z * nz + vel_x * nx; v22 = 2 * v21;
        let dot2 = 2.0 * (player.srm_vel_z * nz + player.srm_vel_x * nx);
        let rx = player.srm_vel_x - nx * dot2;
        let rz = player.srm_vel_z - nz * dot2;
        // C: threshold 0x3F7EB851EB851EB8 = 0.0075
        let over_thresh =
            player.srm_vel_z.abs() > 0.0075 || player.srm_vel_x.abs() > 0.0075 || has_move_input;
        // C: if ( a8 != 0 ) v26 = 0.7; else v26 = 1.0;
        let damp = if damped { 0.7 } else { 1.0 };
        player.srm_vel_x = rx * damp;
        player.srm_vel_z = rz * damp;
        // C: *(_QWORD *)(a1 + 3896) = 0; *(_QWORD *)(a1 + 3912) = 0x4091F80000000000LL (1150.0);
        player.srm_timer = 0.0;
        player.srm_boost = 1150.0;
        if over_thresh {
            (player.srm_vel_x, 0.0, player.srm_vel_z, 25000.0)
        } else {
            (nx, ny, nz, 25000.0)
        }
    } else if !has_move_input {
        // C: sincos(yaw, &sinx, &cosx); v14 = -sinx; v15 = -cosx; v16 = 1500.0;
        let (s, c) = player.yaw.sin_cos();
        (-s, 0.0, -c, 1500.0)
    } else {
        // C: sincos(a3 - yaw, &v55, &v54); v14 = v54; v15 = v55; v16 = 1500.0;
        let (s, c) = (move_angle - player.yaw).sin_cos();
        (c, 0.0, s, 1500.0)
    };

    // C: v30 = v15*v15 + v17*v17 + v14*v14; inv_len = v30 > 0.0 ? 1.0 / sqrt(v30) : 1.0;
    let len_sq = dir_x * dir_x + dir_y * dir_y + dir_z * dir_z;
    let inv_len = if len_sq > 0.0 {
        1.0 / len_sq.sqrt()
    } else {
        1.0
    };
    // C: *(_QWORD *)(a1 + 3520) = 0;
    player.vel_y = 0.0;
    // C: v37 = is_walljump ? 0.0525 : 0.099995; speed = dt_scale / divisor + v37;
    let base_speed = if is_walljump { 0.0525 } else { 0.099995 };
    let speed = dt_scale / divisor + base_speed;
    (dir_x * inv_len * speed, dir_y * inv_len * speed, dir_z * inv_len * speed)
}

/// IDA 0x103aa40 | crates/kr-sim/src/world/ai.rs:626
/// Removes server-driven AI entities matching `target_id` (reverse scan, stride `832 B`).
pub fn remove_server_ai_entity(
    entities: &mut Vec<ServerAiEntity>,
    removed_ids: &mut Vec<f64>,
    target_id: f64,
) {
    // C: reverse loop from v2 - 1 down to 0 checking *(double *)(entity + 568) == a2
    let mut i = entities.len();
    while i > 0 {
        i -= 1;
        if entities[i].id == target_id {
            entities[i].state = 2;
            entities[i].active = false;
            entities.remove(i);
            removed_ids.push(target_id);
        }
    }
}

/// IDA 0x1035430 | crates/kr-sim/src/game/client.rs:789 (`Client::upsert_player`)
/// Finds or inserts a player by ID in the client's `players` list (`Player` stride `4616 B`).
pub fn upsert_client_player(players: &mut Vec<RealPlayerState>, id: u32) -> &mut RealPlayerState {
    if let Some(idx) = players.iter().position(|p| p.id == id) {
        return &mut players[idx];
    }
    players.push(RealPlayerState {
        id,
        alive: true,
        height: PLAYER_HEIGHT as f64,
        ..RealPlayerState::default()
    });
    players.last_mut().expect("pushed player")
}

/// IDA 0x1036830 | crates/kr-sim/src/game/objectives.rs:476
/// Resolves objective pickup ammo from `weapon_table` (`+160/+168`) when `explicit_ammo` is `None`.
pub fn objective_ammo_override(
    weapon_table: &[WeaponTableEntry],
    weapon_id: Option<i64>,
    explicit_ammo: Option<f64>,
) -> f64 {
    if let Some(a) = explicit_ammo {
        return a;
    }
    // C: v40 = 0; if (a3 & 1) v40 = a4; default NaN (0x7FF8000000000000)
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

/// IDA 0x100aa70 | crates/kr-sim/src/game/actions.rs
/// Ray-AABB slab intersection used by hitscan world checks.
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

// ADAPTER wrapping IDA 0xff6c60, 0xff7ef0, 0xff8e80, 0xff5d90, 0x1002680, 0x1035430, 0x1036050, 0x10416b0
// Replaces the deleted invented `crates/kr-sim/src/engine.rs` (1,818 lines) so untouched
// `kr-hud`, `kr-screens`, and `kr-render` compile against real IDA-ported `kr-sim` functions
// with ZERO offline bots and ZERO invented match/score/kill/timer/respawn state.

// ADAPTER wrapping IDA 0x1002680 (0x1005c48..0x1005d5d: sincos(yaw + PI), sincos(pitch))
/// Unit forward look direction for `(yaw, pitch)` in right-handed Y-up coordinates:
/// `(-sin yaw * cos pitch, sin pitch, -cos yaw * cos pitch)`.
pub fn look_direction(yaw: f32, pitch: f32) -> Vec3 {
    let cp = pitch.cos();
    Vec3::new(-yaw.sin() * cp, pitch.sin(), -yaw.cos() * cp).normalize_or_zero()
}

pub struct SimEngine {
    data: Arc<GameData>,
    weapon_table: Vec<WeaponTableEntry>,
    map: ArenaMap,
    mode: GameMode,
    colliders: Vec<WorldCollider>,
    spatial_hash: HashMap<(i32, i32, i32), Vec<usize>>,
    collider_scratch: Vec<usize>,
    players: Vec<RealPlayerState>,
    local_player_id: u32,
    tracers: Vec<Tracer>,
    projectiles: Vec<Projectile>,
    killfeed: Vec<KillFeedEntry>,
    sound_events: Vec<SimSoundEvent>,
    time_left_s: f32,
}

const SPATIAL_CELL_SIZE: f64 = 64.0;
/// Player move speed in units/s. Same constant the deployed `kr-server` simulation integrates
/// (`crates/kr-server/src/sim.rs` `MOVE_SPEED`), so client prediction and server agree.
pub const MOVE_SPEED: f64 = 65.0;
/// Crouch speed multiplier (`kr-server` `sim.rs`: `MOVE_SPEED * 0.6`).
pub const CROUCH_SPEED_MULT: f64 = 0.6;
/// Gravity in units/s^2 (`kr-server` `sim.rs` `GRAVITY`).
pub const GRAVITY: f64 = 180.0;
/// Jump launch speed in units/s (`kr-server` `sim.rs` `JUMP_VELOCITY`).
pub const JUMP_VELOCITY: f64 = 52.0;
/// Crouched player height (`kr-server` `sim.rs` `CROUCH_HEIGHT`).
pub const CROUCH_HEIGHT: f64 = 7.5;

/// Collider indices whose spatial-hash cells overlap the player footprint (radius `r`) between
/// heights `y_lo..=y_hi`, written into the reusable `out` buffer.
fn nearby_colliders<'a>(
    grid: &HashMap<(i32, i32, i32), Vec<usize>>,
    x: f64,
    z: f64,
    r: f64,
    y_lo: f64,
    y_hi: f64,
    out: &'a mut Vec<usize>,
) -> &'a [usize] {
    let cell = |v: f64| (v / SPATIAL_CELL_SIZE).floor() as i32;
    out.clear();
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
    out.as_slice()
}

/// True when moving the player to `(x, z)` would put the part of its body above the step-up
/// height inside a collider (`sub_ff8e80` with the feet raised by `step_h`).
fn blocked_horizontally(
    grid: &HashMap<(i32, i32, i32), Vec<usize>>,
    cols: &[WorldCollider],
    p: &mut RealPlayerState,
    x: f64,
    z: f64,
    step_h: f64,
    scratch: &mut Vec<usize>,
) -> bool {
    let r = PLAYER_RADIUS as f64;
    let (ox, oz, oy, oh) = (p.x, p.z, p.y, p.height);
    let idx = nearby_colliders(grid, x, z, r, oy, oy + oh, scratch);
    p.x = x;
    p.z = z;
    p.y = oy + step_h;
    p.height = (oh - step_h).max(0.1);
    let hit = idx.iter().any(|&i| sub_ff8e80(p, r, 0.0, true, &cols[i], 0.0));
    p.x = ox;
    p.z = oz;
    p.y = oy;
    p.height = oh;
    hit
}

/// Highest walkable surface under the footprint at `(x, z)` whose top is at or below `max_top`:
/// collider tops (boxes and cylinders) and map ramp surfaces.
fn support_top(
    grid: &HashMap<(i32, i32, i32), Vec<usize>>,
    cols: &[WorldCollider],
    map: &ArenaMap,
    p: &RealPlayerState,
    x: f64,
    z: f64,
    max_top: f64,
    scratch: &mut Vec<usize>,
) -> Option<f64> {
    let r = PLAYER_RADIUS as f64;
    let mut best: Option<f64> = None;
    let mut take = |top: f64| {
        if top <= max_top + 1e-9 && best.is_none_or(|b| top > b) {
            best = Some(top);
        }
    };
    for &i in nearby_colliders(grid, x, z, r, p.y - 64.0, max_top, scratch) {
        let c = &cols[i];
        let half_y = if c.col_half_y == 0.0 { c.half_y } else { c.col_half_y };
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
    for ramp in &map.ramps {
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
fn ceiling_bottom(
    grid: &HashMap<(i32, i32, i32), Vec<usize>>,
    cols: &[WorldCollider],
    p: &RealPlayerState,
    head_now: f64,
    head_next: f64,
    scratch: &mut Vec<usize>,
) -> Option<f64> {
    let r = PLAYER_RADIUS as f64;
    let mut best: Option<f64> = None;
    for &i in nearby_colliders(grid, p.x, p.z, r, head_now, head_next, scratch) {
        let c = &cols[i];
        let half_y = if c.col_half_y == 0.0 { c.half_y } else { c.col_half_y };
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


// ADAPTER wrapping IDA 0xfd60f0 (builds spatial hash grid from map AABBs)
fn build_map_spatial_hash(map: &ArenaMap) -> (Vec<WorldCollider>, HashMap<(i32, i32, i32), Vec<usize>>) {
    let mut colliders = Vec::with_capacity(map.boxes.len());
    let mut grid: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
    for (idx, b) in map.boxes.iter().enumerate() {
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
        let (min_x, min_y, min_z, max_x, max_y, max_z) =
            spatial_hash_cell_bounds(&col, SPATIAL_CELL_SIZE);
        // Decorative (non-collidable) boxes stay in `colliders` so indices line up with
        // `map.boxes`, but never enter the spatial hash that movement queries.
        if b.collidable {
            for gx in min_x..=max_x {
                for gy in min_y..=max_y {
                    for gz in min_z..=max_z {
                        grid.entry((gx, gy, gz)).or_default().push(idx);
                    }
                }
            }
        }
        colliders.push(col);
    }
    (colliders, grid)
}

impl SimEngine {
    /// Creates a client simulation state backed by real IDA-ported `kr-sim` functions.
    /// `_bot_count` is intentionally ignored: the shipped Krunker binary has NO offline bot AI.
    // ADAPTER wrapping IDA 0x1035430, 0x1036050, 0x10416b0
    pub fn new(
        data: Arc<GameData>,
        map: ArenaMap,
        mode: GameMode,
        _bot_count: usize,
        local_class_index: usize,
    ) -> Self {
        let weapon_table: Vec<WeaponTableEntry> = data
            .weapons
            .iter()
            .map(|w| WeaponTableEntry {
                ammo: if w.ammo > 0 { Some(w.ammo as f64) } else { None },
                reserve_mult: None,
            })
            .collect();

        let local_cls = if local_class_index < data.classes.len() {
            local_class_index
        } else {
            0
        };
        let local_team = match mode {
            GameMode::Ffa => Team::None,
            GameMode::Tdm => Team::Blue,
        };
        let spawn = map
            .spawns
            .first()
            .map(|s| s.pos)
            .unwrap_or(Vec3::new(0.0, 0.0, 0.0));

        let (colliders, spatial_hash) = build_map_spatial_hash(&map);
        let mut engine = Self {
            data,
            weapon_table,
            map,
            mode,
            colliders,
            spatial_hash,
            collider_scratch: Vec::with_capacity(64),
            players: Vec::new(),
            local_player_id: 1,
            tracers: Vec::new(),
            projectiles: Vec::new(),
            killfeed: Vec::new(),
            sound_events: Vec::new(),
            time_left_s: 0.0,
        };

        let local = upsert_client_player(&mut engine.players, 1);
        local.name = "Player".to_string();
        local.team = local_team;
        local.class_index = local_cls as i64;
        local.x = spawn.x as f64;
        local.y = spawn.y as f64;
        local.z = spawn.z as f64;
        local.ground_y = spawn.y as f64;
        local.height = PLAYER_HEIGHT as f64;
        local.on_ground = true;
        local.alive = true;
        engine.apply_class_loadout(0, local_cls);
        engine
    }

    // ADAPTER wrapping IDA 0x1036050, 0x10416b0
    fn apply_class_loadout(&mut self, player_idx: usize, class_idx: usize) {
        let (max_hp, primary_id) = self
            .data
            .classes
            .get(class_idx)
            .map(|c| (c.health.max(1.0) as f64, c.loadout.first().copied().unwrap_or(-1) as i64))
            .unwrap_or((100.0, -1));
        let p = &mut self.players[player_idx];
        p.class_index = class_idx as i64;
        p.max_health = max_hp;
        p.health = max_hp;
        p.weapon_slot = 0;
        let slots = [Some(primary_id)];
        set_player_loadout(
            p,
            &self.weapon_table,
            None,
            false,
            class_idx as i64,
            &slots,
            &[],
            &[],
            false,
        );
        reset_player_ammo(p, &self.weapon_table, None);
    }

    /// Advances local player state using IDA-ported `0xfd60f0` spatial hash + `0xff6c60`/`0xff7ef0`/`0xff8e80`/`0xff5d90`.
    pub fn step(&mut self, dt: f32, local_input: &SimInput) {
        let dt = dt.clamp(0.0, 0.05) as f64;
        if self.players.is_empty() {
            return;
        }

        let step_h = self.data.movement.climb_height as f64;
        let aim_slow = self.data.movement.aim_slow as f64;
        let death_y = self.map.death_y as f64;
        let respawn = self.map.spawns.first().map(|s| s.pos);
        let p = &mut self.players[0];
        p.yaw = local_input.yaw as f64;
        p.pitch = (local_input.pitch as f64).clamp(-(FRAC_PI_2 as f64), FRAC_PI_2 as f64);
        p.crouching = local_input.crouch;
        p.height = if p.crouching { CROUCH_HEIGHT } else { PLAYER_HEIGHT as f64 };

        // IDA 0xfe3030 (Default.mov, 0xfe886d..0xfe88d1) & player.c:1811-1812:
        // forward = (-sin yaw, -cos yaw), right = (+cos yaw, -sin yaw).
        let (sin_y, cos_y) = sub_ff6c60(p);
        let dir_x = -sin_y * (local_input.forward as f64) + cos_y * (local_input.right as f64);
        let dir_z = -cos_y * (local_input.forward as f64) - sin_y * (local_input.right as f64);
        let mut speed = MOVE_SPEED;
        if p.crouching {
            speed *= CROUCH_SPEED_MULT;
        }
        if local_input.aim {
            speed *= aim_slow;
        }
        p.vel_x = dir_x * speed;
        p.vel_z = dir_z * speed;

        // Horizontal move, one axis at a time so a wall slides instead of stopping dead.
        // IDA 0xfd60f0 + 0xff8e80: spatial hash lookup -> cylinder/AABB collision test. Only the
        // part of a collider above the step-up height (`climbHeight`) blocks horizontally; the
        // floor the player stands on (top == feet) and low steps are not walls.
        let nx = p.x + p.vel_x * dt;
        if !blocked_horizontally(
            &self.spatial_hash,
            &self.colliders,
            p,
            nx,
            p.z,
            step_h,
            &mut self.collider_scratch,
        ) {
            p.x = nx;
        } else {
            p.vel_x = 0.0;
        }
        let nz = p.z + p.vel_z * dt;
        if !blocked_horizontally(
            &self.spatial_hash,
            &self.colliders,
            p,
            p.x,
            nz,
            step_h,
            &mut self.collider_scratch,
        ) {
            p.z = nz;
        } else {
            p.vel_z = 0.0;
        }

        // Vertical: jump, gravity, step-up and landing against the highest support below.
        if local_input.jump && p.on_ground {
            p.vel_y = JUMP_VELOCITY;
            p.on_ground = false;
        }
        let reach = if p.on_ground { step_h } else { 0.01 };
        let support = support_top(
            &self.spatial_hash,
            &self.colliders,
            &self.map,
            p,
            p.x,
            p.z,
            p.y + reach,
            &mut self.collider_scratch,
        );
        if !p.on_ground {
            p.vel_y -= GRAVITY * dt;
        }
        let mut new_y = p.y + p.vel_y * dt;
        match support {
            Some(top) if new_y <= top + 1e-9 && (p.on_ground || p.vel_y <= 0.0) => {
                new_y = top;
                p.vel_y = 0.0;
                p.on_ground = true;
            }
            _ => p.on_ground = false,
        }
        if p.vel_y > 0.0 {
            let head = new_y + p.height;
            if let Some(bottom) = ceiling_bottom(
                &self.spatial_hash,
                &self.colliders,
                p,
                p.y + p.height,
                head,
                &mut self.collider_scratch,
            ) {
                new_y = bottom - p.height;
                p.vel_y = 0.0;
            }
        }
        p.y = new_y;
        p.ground_y = support.unwrap_or(p.ground_y);
        if p.y < death_y {
            if let Some(s) = respawn {
                p.x = s.x as f64;
                p.y = s.y as f64;
                p.z = s.z as f64;
                p.vel_y = 0.0;
            }
        }

        // IDA 0xff7ef0: slide vertical guard
        if p.crouching {
            let _ = sub_ff7ef0(p, 0.95);
        }

        // IDA 0xff5d90: ADS progress step
        let ads_rate = 10.0 * dt;
        if local_input.aim {
            p.ads_progress = (p.ads_progress + ads_rate).min(1.0);
        } else {
            p.ads_progress = (p.ads_progress - ads_rate).max(0.0);
        }

        // Firing model (shipped semantics): one round leaves the magazine per shot,
        // `fire_delay_s` gates the next shot, an empty magazine starts a reload,
        // and the reload input refills the magazine after `reload_s`.
        let fresh_press = local_input.shoot && !p.prev_shoot;
        p.prev_shoot = local_input.shoot;
        p.fire_cooldown = (p.fire_cooldown - dt).max(0.0);
        p.muzzle_flash = (p.muzzle_flash - dt / MUZZLE_FLASH_SECONDS).max(0.0);
        let slot = (p.weapon_slot as usize).min(p.weapons.len().saturating_sub(1));
        let wid = p.weapons.get(slot).copied().unwrap_or(DEFAULT_MELEE_WEAPON_ID);
        let wdef = self.data.weapons.iter().find(|w| w.id as i64 == wid);
        let mag_finite = p.ammos.get(slot).is_some_and(|a| a.is_finite());
        if p.alive && mag_finite {
            let cap = p.max_ammos.get(slot).copied().filter(|v| v.is_finite()).unwrap_or(0.0);
            let reload_s = wdef.map(|w| w.reload_s as f64).unwrap_or(1.0);
            if p.reload_state != 0 {
                p.reload_timer -= dt;
                if p.reload_timer <= 0.0 {
                    p.ammos[slot] = cap;
                    p.reload_state = 0;
                    p.reload_timer = 0.0;
                }
            } else if (local_input.reload && p.ammos[slot] < cap)
                || (local_input.shoot && p.ammos[slot] < 1.0)
            {
                p.reload_state = 1;
                p.reload_timer = reload_s;
                self.sound_events.push(SimSoundEvent::Reload);
            } else if local_input.shoot
                && p.fire_cooldown <= 0.0
                && p.ammos[slot] >= 1.0
                && (fresh_press || wdef.is_some_and(|w| w.automatic))
            {
                p.ammos[slot] -= 1.0;
                p.fire_cooldown = wdef.map(|w| w.fire_delay_s as f64).unwrap_or(0.1);
                p.muzzle_flash = 1.0;
                self.sound_events.push(SimSoundEvent::Shot {
                    weapon_id: wid as i32,
                    is_local: true,
                });
            }
        }

        if let Some(slot) = local_input.weapon_slot {
            if (slot as usize) < p.weapons.len() {
                p.weapon_slot = slot;
            }
        }
    }

    // ADAPTER wrapping IDA 0x1035430
    fn snapshot_of(&self, p: &RealPlayerState) -> EntitySnapshot {
        let slot = (p.weapon_slot as usize).min(p.weapons.len().saturating_sub(1));
        let wid = p.weapons.get(slot).copied().unwrap_or(DEFAULT_MELEE_WEAPON_ID) as i32;
        let ammo = p
            .ammos
            .get(slot)
            .copied()
            .filter(|v| v.is_finite() && *v >= 0.0)
            .unwrap_or(0.0) as u32;
        let max_ammo = p
            .max_ammos
            .get(slot)
            .copied()
            .filter(|v| v.is_finite() && *v >= 0.0)
            .unwrap_or(0.0) as u32;
        EntitySnapshot {
            id: p.id,
            name: p.name.clone(),
            is_bot: false,
            team: p.team,
            class_index: p.class_index.max(0) as usize,
            pos: Vec3::new(p.x as f32, p.y as f32, p.z as f32),
            vel: Vec3::new(p.vel_x as f32, p.vel_y as f32, p.vel_z as f32),
            yaw: p.yaw as f32,
            pitch: p.pitch as f32,
            eye_height: if p.crouching {
                CROUCH_EYE_HEIGHT
            } else {
                PLAYER_EYE_HEIGHT
            },
            crouch: p.crouching,
            slide: p.slide_timer > 0.0,
            alive: p.alive,
            health: p.health as f32,
            max_health: p.max_health as f32,
            weapon_slot: p.weapon_slot,
            weapon_id: wid,
            ammo,
            max_ammo,
            reloading: p.reload_state != 0,
            reload_progress: if p.reload_state != 0 { 0.5 } else { 0.0 },
            ads_progress: p.ads_progress as f32,
            recoil_pitch: 0.0,
            walk_phase: 0.0,
            muzzle_flash: p.muzzle_flash as f32,
            kills: 0,
            deaths: 0,
            score: 0,
            streak: 0,
            hit_flash: 0.0,
            invuln_timer: 0.0,
        }
    }

    // ADAPTER wrapping IDA 0x1035430
    pub fn local_player(&self) -> EntitySnapshot {
        let p = self
            .players
            .iter()
            .find(|p| p.id == self.local_player_id)
            .unwrap_or(&self.players[0]);
        self.snapshot_of(p)
    }

    // ADAPTER wrapping IDA 0x1035430
    pub fn players(&self) -> Vec<EntitySnapshot> {
        self.players.iter().map(|p| self.snapshot_of(p)).collect()
    }

    // ADAPTER wrapping IDA 0x100aa70
    pub fn tracers(&self) -> &[Tracer] {
        &self.tracers
    }

    // ADAPTER wrapping IDA 0xffce00
    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    // ADAPTER wrapping IDA 0x1020320
    pub fn killfeed(&self) -> &[KillFeedEntry] {
        &self.killfeed
    }

    // ADAPTER wrapping IDA 0x1020320
    pub fn hitmarker(&self) -> Option<HitMarker> {
        None
    }

    // ADAPTER wrapping IDA 0xff6a10
    pub fn drain_sound_events(&mut self) -> Vec<SimSoundEvent> {
        std::mem::take(&mut self.sound_events)
    }

    // ADAPTER wrapping IDA 0x1020320 (server-authoritative match timer)
    pub fn time_left_s(&self) -> f32 {
        self.time_left_s
    }

    // ADAPTER wrapping IDA 0x1020320
    pub fn mode(&self) -> GameMode {
        self.mode
    }

    // ADAPTER wrapping IDA 0xfd60f0
    pub fn map(&self) -> &ArenaMap {
        &self.map
    }

    // ADAPTER wrapping IDA 0xfd7110
    pub fn data(&self) -> &GameData {
        &self.data
    }

    // ADAPTER wrapping IDA 0x1036050
    pub fn set_class(&mut self, class_index: usize) {
        if class_index < self.data.classes.len() && !self.players.is_empty() {
            self.apply_class_loadout(0, class_index);
        }
    }

    // ADAPTER wrapping IDA 0x1036050
    pub fn cycle_class(&mut self) {
        if self.data.classes.is_empty() || self.players.is_empty() {
            return;
        }
        let next = (self.players[0].class_index.max(0) as usize + 1) % self.data.classes.len();
        self.set_class(next);
    }

    // ADAPTER wrapping IDA 0xfd60f0
    pub fn set_map(&mut self, map: ArenaMap) {
        let (colliders, spatial_hash) = build_map_spatial_hash(&map);
        self.colliders = colliders;
        self.spatial_hash = spatial_hash;
        self.map = map;
        if let Some(spawn) = self.map.spawns.first() {
            if let Some(p) = self.players.first_mut() {
                p.x = spawn.pos.x as f64;
                p.y = spawn.pos.y as f64;
                p.z = spawn.pos.z as f64;
                p.ground_y = spawn.pos.y as f64;
            }
        }
    }

    // ADAPTER wrapping IDA 0x1013960, 0x1020320, 0x1035430
    /// Applies a real server-authoritative `kr_protocol::wire::ServerPacket` snapshot.
    pub fn apply_server_packet(&mut self, pkt: &ServerPacket) {
        match pkt {
            ServerPacket::Init { player_id, .. } => {
                self.local_player_id = *player_id;
            }
            ServerPacket::WorldState {
                time_left_s,
                players,
                ..
            } => {
                self.time_left_s = *time_left_s;
                for np in players {
                    let p = upsert_client_player(&mut self.players, np.id);
                    p.name = np.name.clone();
                    p.team = match np.team {
                        1 => Team::Blue,
                        2 => Team::Red,
                        _ => Team::None,
                    };
                    p.x = np.pos[0] as f64;
                    p.y = np.pos[1] as f64;
                    p.z = np.pos[2] as f64;
                    p.vel_x = np.vel[0] as f64;
                    p.vel_y = np.vel[1] as f64;
                    p.vel_z = np.vel[2] as f64;
                    p.yaw = np.yaw as f64;
                    p.pitch = (np.pitch as f64).clamp(-(FRAC_PI_2 as f64), FRAC_PI_2 as f64);
                    p.max_health = (np.max_health.max(1)) as f64;
                    p.health = (np.health.max(0) as f64).min(p.max_health);
                    p.weapon_slot = np.weapon;
                    p.crouching = np.crouch;
                    p.alive = np.alive;
                }
            }
            ServerPacket::KillFeed {
                killer,
                victim,
                weapon,
                headshot,
            } => {
                self.killfeed.push(KillFeedEntry {
                    killer: killer.clone(),
                    victim: victim.clone(),
                    weapon: weapon.clone(),
                    headshot: *headshot,
                    age: 0.0,
                });
            }
            ServerPacket::Chat { .. } | ServerPacket::Pong { .. } => {}
        }
    }

    /// Reconcile a remote entity's transform and health from a server snapshot (IDA 0x1035430).
    pub fn apply_network_state(
        &mut self,
        id: u32,
        pos: Vec3,
        vel: Vec3,
        yaw: f32,
        pitch: f32,
        health: f32,
    ) {
        let p = upsert_client_player(&mut self.players, id);
        p.x = pos.x as f64;
        p.y = pos.y as f64;
        p.z = pos.z as f64;
        p.vel_x = vel.x as f64;
        p.vel_y = vel.y as f64;
        p.vel_z = vel.z as f64;
        p.yaw = yaw as f64;
        p.pitch = (pitch as f64).clamp(-(FRAC_PI_2 as f64), FRAC_PI_2 as f64);
        p.health = (health as f64).clamp(0.0, p.max_health.max(100.0));
        p.alive = p.health > 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_collider_aabb_and_cylinder() {
        let p = RealPlayerState {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            height: 11.0,
            radius_offset: 0.0,
            ..RealPlayerState::default()
        };
        let box_hit = WorldCollider {
            x: 0.0,
            y: 5.0,
            z: 0.0,
            half_x: 5.0,
            half_y: 5.0,
            half_z: 5.0,
            ..WorldCollider::default()
        };
        assert!(sub_ff8e80(&p, 3.0, 0.0, true, &box_hit, 0.0));

        let cyl_miss = WorldCollider {
            x: 20.0,
            y: 5.0,
            z: 0.0,
            half_x: 2.0,
            half_y: 5.0,
            half_z: 2.0,
            is_cylinder: true,
            ..WorldCollider::default()
        };
        assert!(!sub_ff8e80(&p, 3.0, 0.0, true, &cyl_miss, 0.0));
    }

    #[test]
    fn test_loadout_appends_melee_12_and_resets_ammo() {
        let table = vec![
            WeaponTableEntry {
                ammo: Some(30.0),
                reserve_mult: Some(2.0),
            };
            16
        ];
        let mut p = RealPlayerState::default();
        set_player_loadout(&mut p, &table, None, false, 1, &[Some(2)], &[], &[], false);
        assert_eq!(p.weapons, vec![2, DEFAULT_MELEE_WEAPON_ID]);
        assert_eq!(p.ammos, vec![30.0, 30.0]);
        assert_eq!(p.max_ammos, vec![60.0, 60.0]);
        assert!(p.loadout_dirty);

        p.ammos[0] = 5.0;
        p.reload_state = 1;
        reset_player_ammo(&mut p, &table, None);
        assert_eq!(p.ammos[0], 30.0);
        assert_eq!(p.reload_state, 0);
    }

    #[test]
    fn test_remove_server_ai_entity_no_offline_bots() {
        let mut ents = vec![
            ServerAiEntity {
                state: 1,
                id: 7.0,
                active: true,
            },
            ServerAiEntity {
                state: 1,
                id: 9.0,
                active: true,
            },
        ];
        let mut removed = Vec::new();
        remove_server_ai_entity(&mut ents, &mut removed, 7.0);
        assert_eq!(ents.len(), 1);
        assert_eq!(ents[0].id, 9.0);
        assert_eq!(removed, vec![7.0]);
    }

    #[test]
    fn look_direction_matches_weapon_fire_direction_all_quadrants() {
        use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

        let yaws = [
            0.0,
            FRAC_PI_4,
            FRAC_PI_2,
            3.0 * FRAC_PI_4,
            PI,
            -FRAC_PI_4,
            -FRAC_PI_2,
            -3.0 * FRAC_PI_4,
        ];
        let pitches = [0.0, -FRAC_PI_2];

        for &pitch in &pitches {
            for &yaw in &yaws {
                let p = RealPlayerState {
                    yaw,
                    pitch,
                    ..RealPlayerState::default()
                };
                let (fx, fy, fz) = weapon_fire_direction(&p);
                let l = look_direction(yaw as f32, pitch as f32);
                assert!(
                    (f64::from(l.x) - fx).abs() < 1e-6
                        && (f64::from(l.y) - fy).abs() < 1e-6
                        && (f64::from(l.z) - fz).abs() < 1e-6,
                    "yaw={yaw} pitch={pitch}: look=({},{},{}) fire=({fx},{fy},{fz})",
                    l.x,
                    l.y,
                    l.z
                );
                if fx.abs() > 1e-6 {
                    assert_eq!(f64::from(l.x).signum(), fx.signum(), "x sign yaw={yaw}");
                }
                if fy.abs() > 1e-6 {
                    assert_eq!(f64::from(l.y).signum(), fy.signum(), "y sign pitch={pitch}");
                }
                if fz.abs() > 1e-6 {
                    assert_eq!(f64::from(l.z).signum(), fz.signum(), "z sign yaw={yaw}");
                }
            }
        }

        // Exact cardinal checks matching shipped 0x1002680 (sincos(yaw + PI)):
        let check = |yaw: f32, pitch: f32, ex: f32, ey: f32, ez: f32| {
            let l = look_direction(yaw, pitch);
            assert!(
                (l.x - ex).abs() < 1e-6 && (l.y - ey).abs() < 1e-6 && (l.z - ez).abs() < 1e-6,
                "look_direction({yaw}, {pitch}) = {l:?}, expected ({ex}, {ey}, {ez})"
            );
        };
        check(0.0, 0.0, 0.0, 0.0, -1.0);
        check(std::f32::consts::FRAC_PI_2, 0.0, -1.0, 0.0, 0.0);
        check(std::f32::consts::PI, 0.0, 0.0, 0.0, 1.0);
        check(-std::f32::consts::FRAC_PI_2, 0.0, 1.0, 0.0, 0.0);
        check(0.0, -std::f32::consts::FRAC_PI_2, 0.0, -1.0, 0.0);
    }

    #[test]
    fn client_step_movement_matches_shipped_default_mov_sign() {
        let burg_path = kr_assets::tex_loader::native_assets_dir()
            .join("maps")
            .join("official")
            .join("00_burg.json");
        if !burg_path.is_file() {
            eprintln!(
                "skip: official map 0 (00_burg.json) missing at {}",
                burg_path.display()
            );
            return;
        }
        let data = Arc::new(GameData::load_default().expect("game data"));
        let mut map = kr_assets::map_loader::try_load_map_by_index(0).expect("burg");
        map.boxes.clear();
        map.ramps.clear();
        let mut engine = SimEngine::new(data, map, GameMode::Ffa, 0, 0);
        let yaw = std::f32::consts::FRAC_PI_2;
        engine.step(
            0.05,
            &SimInput {
                forward: 1.0,
                yaw,
                ..SimInput::default()
            },
        );
        let p = engine.local_player();
        assert!((p.vel.x - (-MOVE_SPEED as f32)).abs() < 1e-4, "fwd vel.x={}", p.vel.x);
        assert!(p.vel.z.abs() < 1e-4, "fwd vel.z={}", p.vel.z);

        engine.step(
            0.05,
            &SimInput {
                right: 1.0,
                yaw,
                ..SimInput::default()
            },
        );
        let p = engine.local_player();
        assert!(p.vel.x.abs() < 1e-4, "right vel.x={}", p.vel.x);
        assert!((p.vel.z - (-MOVE_SPEED as f32)).abs() < 1e-4, "right vel.z={}", p.vel.z);
    }
}
