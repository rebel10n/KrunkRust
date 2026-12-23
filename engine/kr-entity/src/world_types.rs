// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Shared simulation snapshot, input, and event types used across kr-sim, kr-render, and kr-hud.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Canonical Krunker player dimensions in Krunker world units.
/// `PLAYER_RADIUS` matches the shipped `krunker-10.0.11-b37160-linux-x64` binary (`krunker.i64`:
/// `sub_1042510` `0x1042c81` sets `Player+3624 = 0x400399999999999A = 2.45`, `sub_1063020`
/// `0x106418b` uses `2.45` for hitscan player AABB, `sub_F55A40` `0xf55a74` expands spatial hash
/// by `2.45 + 0.1`), `data/config.json` (`"playerScale": 2.45`), and `sys.rs:13478`.
pub const PLAYER_HEIGHT: f32 = 11.0;
pub const PLAYER_EYE_HEIGHT: f32 = 9.5;
pub const CROUCH_EYE_HEIGHT: f32 = 6.5;
pub const PLAYER_RADIUS: f32 = 2.45;
pub const HEAD_MIN_Y_OFFSET: f32 = 7.6;
pub const HEAD_RADIUS: f32 = 2.1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameMode {
    Ffa,
    Tdm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Team {
    None,
    Blue,
    Red,
}

impl Team {
    pub fn from_spawn_team(code: u8) -> Self {
        match code {
            1 => Team::Blue,
            2 => Team::Red,
            _ => Team::None,
        }
    }
}

/// Read-only per-player snapshot consumed by `kr-render` and `kr-hud`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntitySnapshot {
    pub id: u32,
    pub name: String,
    pub is_bot: bool,
    pub team: Team,
    pub class_index: usize,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub eye_height: f32,
    pub crouch: bool,
    pub slide: bool,
    pub alive: bool,
    pub health: f32,
    pub max_health: f32,
    pub weapon_slot: u8,
    pub weapon_id: i32,
    pub ammo: u32,
    pub max_ammo: u32,
    pub reloading: bool,
    pub reload_progress: f32,
    pub ads_progress: f32,
    pub recoil_pitch: f32,
    pub walk_phase: f32,
    pub muzzle_flash: f32,
    pub kills: u32,
    pub deaths: u32,
    pub score: u32,
    pub streak: u32,
    pub hit_flash: f32,
    pub invuln_timer: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tracer {
    pub start: Vec3,
    pub end: Vec3,
    pub ttl: f32,
    pub color: [f32; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Projectile {
    pub id: u32,
    pub owner_id: u32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub gravity: f32,
    pub damage: f32,
    pub splash_radius: f32,
    pub splash_damage: f32,
    pub weapon_name: String,
    pub ttl: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KillFeedEntry {
    pub killer: String,
    pub victim: String,
    pub weapon: String,
    pub headshot: bool,
    pub age: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HitMarker {
    pub ttl: f32,
    pub headshot: bool,
}

/// Per-tick input frame for the local player.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct SimInput {
    /// Forward/backward axis in `-1.0..=1.0` (`+1.0` = forward).
    pub forward: f32,
    /// Right/left strafe axis in `-1.0..=1.0` (`+1.0` = right).
    pub right: f32,
    /// Horizontal look angle in radians.
    pub yaw: f32,
    /// Vertical look angle in radians (clamped to `[-1.48, 1.48]`).
    pub pitch: f32,
    pub jump: bool,
    pub crouch: bool,
    pub shoot: bool,
    pub aim: bool,
    pub reload: bool,
    /// Optional explicit weapon slot selection (`Some(0)` primary, `Some(1)` secondary, `Some(2)` knife).
    pub weapon_slot: Option<u8>,
    pub cycle_class: bool,
}

/// Audio/feedback events emitted by `SimEngine` and drained by `kr-audio`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimSoundEvent {
    Shot { weapon_id: i32, is_local: bool },
    Reload,
    Hit { headshot: bool },
    Kill,
    Jump,
    Slide,
    SwitchWeapon,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_input_and_team_mapping() {
        let input = SimInput::default();
        assert_eq!(input.forward, 0.0);
        assert_eq!(input.right, 0.0);
        assert!(!input.shoot);
        assert_eq!(Team::from_spawn_team(0), Team::None);
        assert_eq!(Team::from_spawn_team(1), Team::Blue);
        assert_eq!(Team::from_spawn_team(2), Team::Red);
        assert!(PLAYER_EYE_HEIGHT > CROUCH_EYE_HEIGHT);
    }
}
