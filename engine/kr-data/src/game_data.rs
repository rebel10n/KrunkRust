// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Typed loader for real unpacked Krunker beta data under /home/dev/src/krunker-beta/leak/pack/files

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// Default unpacked Krunker beta assets directory on devbox.
pub const DEFAULT_ASSETS_DIR: &str = "/home/dev/src/krunker-beta/leak/pack/files";

/// Error returned while loading Krunker game data from disk.
#[derive(Debug)]
pub enum DataError {
    MissingAssetsDir(PathBuf),
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DataError::MissingAssetsDir(p) => {
                write!(f, "Krunker assets directory not found: {}", p.display())
            }
            DataError::Io { path, source } => {
                write!(f, "I/O error reading {}: {}", path.display(), source)
            }
            DataError::Json { path, source } => {
                write!(f, "JSON parse error in {}: {}", path.display(), source)
            }
        }
    }
}

impl std::error::Error for DataError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DataError::MissingAssetsDir(_) => None,
            DataError::Io { source, .. } => Some(source),
            DataError::Json { source, .. } => Some(source),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponDef {
    pub id: i32,
    pub name: String,
    pub src: String,
    pub icon: String,
    pub sound: String,
    pub damage: f32,
    pub fire_delay_s: f32,
    pub ammo: u32,
    pub reload_s: f32,
    pub spread: f32,
    pub min_spread: f32,
    pub zoom: f32,
    pub recoil: f32,
    pub recoil_r: f32,
    pub recover: f32,
    pub swap_time_s: f32,
    pub aim_speed_s: f32,
    pub speed_mult: f32,
    pub headshot_mult: f32,
    pub legshot_mult: f32,
    pub pierce: f32,
    pub range: f32,
    pub damage_drop: f32,
    pub drop_start: f32,
    pub automatic: bool,
    pub pellets: u32,
    pub is_melee: bool,
    pub is_secondary: bool,
    pub is_equipment: bool,
    pub has_scope: bool,
    pub akimbo: bool,
    pub no_aim: bool,
    pub burst: bool,
    pub burst_count: u32,
    pub burst_rate_s: f32,
    pub is_projectile: bool,
    pub projectile_speed: f32,
    pub projectile_damage: f32,
    pub splash_radius: f32,
    pub splash_damage: f32,
    pub projectile_gravity: f32,
    pub projectile_range: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassDef {
    pub id: usize,
    pub name: String,
    pub health: f32,
    pub speed: f32,
    pub primary_weapon: i32,
    pub secondary_weapon: Option<i32>,
    pub loadout: Vec<i32>,
    pub has_secondary: bool,
    pub model_scale: f32,
    pub colors: Vec<u32>,
    pub regen: f32,
    pub wall_jump: bool,
    pub wall_jump_max: u32,
    pub ground_accel: f32,
    pub ground_decel: f32,
    pub air_accel: f32,
    pub air_decel: f32,
    pub crouch_speed: f32,
    pub slide_time_mult: f32,
    pub slide_accel_mult: f32,
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovementScheme {
    pub name: String,
    #[serde(rename = "sendVals", default)]
    pub send_vals: Vec<String>,
}

/// Krunker movement and physics constants parsed from `data/config.json`,
/// `data/classes.json`, and `data/movement.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovementConfig {
    pub schemes: Vec<MovementScheme>,
    /// Gravity in Krunker units / ms^2 (`config.json`: `gravity`, default `0.00015`).
    pub gravity_per_ms2: f32,
    /// Gravity in Krunker units / s^2 (`gravity_per_ms2 * 1_000_000.0`).
    pub gravity_per_s2: f32,
    /// Per-ms ground deceleration factor (`config.json`: `groundDecel`, default `0.99`).
    pub ground_decel: f32,
    /// Per-ms air deceleration factor (`config.json`: `airDecel`, default `0.9996`).
    pub air_decel: f32,
    /// Default ground acceleration (`classes.json`: `grA`, default `0.042`).
    pub ground_accel: f32,
    /// Default air acceleration (`classes.json`: `arA`, default `0.0047`).
    pub air_accel: f32,
    /// Jump velocity in Krunker units / ms (`config.json`: `jumpVel`, default `0.072`).
    pub jump_vel_per_ms: f32,
    /// Jump velocity in Krunker units / s (`jump_vel_per_ms * 1000.0`).
    pub jump_vel_per_s: f32,
    /// Forward push on jump (`config.json`: `jumpPush`, default `0.1`).
    pub jump_push: f32,
    /// Crouch eye drop distance (`config.json`: `crouchDst`, default `3.0`).
    pub crouch_dst: f32,
    /// Crouch jump factor (`config.json`: `crouchJump`, default `0.25`).
    pub crouch_jump: f32,
    /// Crouch transition speed (`config.json`: `crouchSpd`, default `0.007`).
    pub crouch_spd: f32,
    /// Crouch spread multiplier (`config.json`: `crouchSpread`, default `0.55`).
    pub crouch_spread: f32,
    /// Per-ms slide deceleration (`config.json`: `slideDecel`, default `0.999`).
    pub slide_decel: f32,
    /// Base slide duration in seconds (`config.json`: `slideTime` ms / 1000, default `0.35`).
    pub slide_time_s: f32,
    /// Slide speed boost multiplier (`config.json`: `playerSlideVelMlt`, default `1.2`).
    pub slide_vel_mult: f32,
    /// Standing player height in Krunker units (`config.json`: `playerHeight`, default `11.0`).
    pub player_height: f32,
    /// Player horizontal half-extent / scale (`config.json`: `playerScale`, default `2.45`).
    pub player_scale: f32,
    /// Eye offset from top of head (`config.json`: `cameraHeight`, default `1.5`).
    pub camera_height: f32,
    /// Maximum auto step-up height (`config.json`: `climbHeight`, default `3.0`).
    pub climb_height: f32,
    /// Kill-plane Y coordinate (`config.json`: `deathY`, default `-100.0`).
    pub death_y: f32,
    /// Movement speed multiplier while aiming down sights (`config.json`: `aimSlow`, default `0.55`).
    pub aim_slow: f32,
    /// Default vertical FOV in degrees (`config.json`: `fov`, default `80.0`).
    pub fov: f32,
}

impl Default for MovementConfig {
    fn default() -> Self {
        Self {
            schemes: Vec::new(),
            gravity_per_ms2: 0.00015,
            gravity_per_s2: 150.0,
            ground_decel: 0.99,
            air_decel: 0.9996,
            ground_accel: 0.042,
            air_accel: 0.0047,
            jump_vel_per_ms: 0.072,
            jump_vel_per_s: 72.0,
            jump_push: 0.1,
            crouch_dst: 3.0,
            crouch_jump: 0.25,
            crouch_spd: 0.007,
            crouch_spread: 0.55,
            slide_decel: 0.999,
            slide_time_s: 0.35,
            slide_vel_mult: 1.2,
            player_height: 11.0,
            player_scale: 2.45,
            camera_height: 1.5,
            climb_height: 3.0,
            death_y: -100.0,
            aim_slow: 0.55,
            fov: 80.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapMeta {
    pub name: String,
    #[serde(rename = "fileName", default)]
    pub file_name: String,
    #[serde(default)]
    pub variants: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModeDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub teams: bool,
    #[serde(default)]
    pub description: String,
    #[serde(rename = "gameTime")]
    pub game_time_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    pub game_version: String,
    pub client_version: String,
    pub max_health: f32,
    pub regen_delay_s: f32,
    pub regen_val: f32,
    pub death_delay_s: f32,
    pub head_scale: f32,
    pub leg_height: f32,
    pub hit_box_pad: f32,
    pub server_tick_rate_ms: f32,
    pub raw: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingDef {
    pub key: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub info: Option<String>,
    #[serde(default)]
    pub cat: Option<String>,
    #[serde(default)]
    pub val: serde_json::Value,
    #[serde(rename = "type", default)]
    pub setting_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreakDef {
    #[serde(default)]
    pub index: u32,
    pub name: String,
    #[serde(default)]
    pub desc: Option<String>,
    #[serde(default)]
    pub slot: u32,
    #[serde(default)]
    pub kills: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrefabDef {
    #[serde(default)]
    pub id: i32,
    pub name: String,
    #[serde(default)]
    pub src: Option<String>,
    #[serde(rename = "defaultSize", default)]
    pub default_size: Option<[f32; 3]>,
    #[serde(default)]
    pub scale: Option<f32>,
    #[serde(rename = "isProp", default)]
    pub is_prop: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextureVariant {
    pub name: String,
    pub id: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextureDef {
    pub name: String,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub src: Option<String>,
    #[serde(default)]
    pub variants: Vec<TextureVariant>,
}

/// Complete game data bundle loaded from real unpacked Krunker beta JSON and i18n files.
#[derive(Debug, Clone)]
pub struct GameData {
    pub assets_dir: PathBuf,
    pub weapons: Vec<WeaponDef>,
    pub classes: Vec<ClassDef>,
    pub movement: MovementConfig,
    pub maps: Vec<MapMeta>,
    pub modes: Vec<ModeDef>,
    pub config: GameConfig,
    pub settings: Vec<SettingDef>,
    pub streaks: Vec<StreakDef>,
    pub prefabs: Vec<PrefabDef>,
    pub textures: Vec<TextureDef>,
    pub i18n: HashMap<String, String>,
}

// --- Raw serde wire structs matching the exact JSON schemas in pack/files ---

#[derive(Deserialize)]
struct RawWeaponsFile {
    list: Vec<RawWeapon>,
}

#[derive(Deserialize)]
struct RawWeapon {
    id: i32,
    name: String,
    #[serde(default)]
    src: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    sound: String,
    #[serde(default)]
    dmg: f32,
    #[serde(default = "default_rate_ms")]
    rate: f32,
    #[serde(default)]
    ammo: u32,
    #[serde(default = "default_reload_ms")]
    reload: f32,
    #[serde(default)]
    spread: f32,
    #[serde(rename = "minSpread", default)]
    min_spread: f32,
    #[serde(default = "default_one")]
    zoom: f32,
    #[serde(default)]
    recoil: f32,
    #[serde(rename = "recoilR", default)]
    recoil_r: f32,
    #[serde(default = "default_recover")]
    recover: f32,
    #[serde(rename = "swapTime", default = "default_swap_ms")]
    swap_time: f32,
    #[serde(rename = "aimSpd", default = "default_aim_ms")]
    aim_spd: f32,
    #[serde(rename = "spdMlt", default = "default_one")]
    spd_mlt: f32,
    #[serde(rename = "hsMlt", default = "default_hs_mult")]
    hs_mlt: f32,
    #[serde(rename = "lsMlt", default = "default_ls_mult")]
    ls_mlt: f32,
    #[serde(default)]
    pierce: f32,
    #[serde(default = "default_range")]
    range: f32,
    #[serde(rename = "dmgDrop", default)]
    dmg_drop: f32,
    #[serde(rename = "dropStart", default)]
    drop_start: f32,
    #[serde(rename = "nAuto", default)]
    n_auto: bool,
    #[serde(default)]
    shots: Option<u32>,
    #[serde(default)]
    melee: bool,
    #[serde(default)]
    secondary: bool,
    #[serde(default)]
    equipment: bool,
    #[serde(default)]
    scope: bool,
    #[serde(default)]
    akimbo: bool,
    #[serde(rename = "noAim", default)]
    no_aim: bool,
    #[serde(default)]
    burst: bool,
    #[serde(rename = "burstC", default)]
    burst_c: u32,
    #[serde(rename = "burstR", default)]
    burst_r: f32,
    #[serde(default)]
    projectile: Option<serde_json::Value>,
    #[serde(default)]
    pj_disable: Option<bool>,
    #[serde(default)]
    pj_spd: Option<f32>,
    #[serde(default)]
    pj_dmg: Option<f32>,
    #[serde(default)]
    pj_explode: Option<f32>,
    #[serde(rename = "pj_eDmg", default)]
    pj_e_dmg: Option<f32>,
    #[serde(default)]
    pj_grav: Option<f32>,
    #[serde(default)]
    pj_range: Option<f32>,
}

#[derive(Deserialize)]
struct RawClass {
    name: String,
    #[serde(default = "default_health")]
    health: f32,
    #[serde(default = "default_one")]
    speed: f32,
    #[serde(default)]
    loadout: Vec<i32>,
    #[serde(default)]
    secondary: bool,
    #[serde(rename = "mdlS", default = "default_one")]
    mdl_s: f32,
    #[serde(default)]
    colors: Vec<u32>,
    #[serde(default = "default_regen")]
    regen: f32,
    #[serde(rename = "wallJ", default)]
    wall_j: bool,
    #[serde(rename = "wallJM", default)]
    wall_jm: u32,
    #[serde(rename = "grA", default = "default_gr_a")]
    gr_a: f32,
    #[serde(rename = "grDec", default = "default_gr_dec")]
    gr_dec: f32,
    #[serde(rename = "arA", default = "default_ar_a")]
    ar_a: f32,
    #[serde(rename = "airDec", default = "default_air_dec")]
    air_dec: f32,
    #[serde(rename = "crchSpd", default = "default_crch_spd")]
    crch_spd: f32,
    #[serde(rename = "slT", default = "default_one")]
    sl_t: f32,
    #[serde(rename = "slA", default = "default_one")]
    sl_a: f32,
    #[serde(default)]
    hide: bool,
}

#[derive(Deserialize)]
struct RawModesFile {
    list: Vec<ModeDef>,
}

fn default_rate_ms() -> f32 {
    250.0
}
fn default_reload_ms() -> f32 {
    1500.0
}
fn default_swap_ms() -> f32 {
    300.0
}
fn default_aim_ms() -> f32 {
    120.0
}
fn default_one() -> f32 {
    1.0
}
fn default_recover() -> f32 {
    0.98
}
fn default_hs_mult() -> f32 {
    1.5
}
fn default_ls_mult() -> f32 {
    0.5
}
fn default_range() -> f32 {
    700.0
}
fn default_health() -> f32 {
    100.0
}
fn default_regen() -> f32 {
    0.1
}
fn default_gr_a() -> f32 {
    0.042
}
fn default_gr_dec() -> f32 {
    0.99
}
fn default_ar_a() -> f32 {
    0.0047
}
fn default_air_dec() -> f32 {
    0.9996
}
fn default_crch_spd() -> f32 {
    0.3
}

fn read_text(path: &Path) -> Result<String, DataError> {
    fs::read_to_string(path).map_err(|source| DataError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, DataError> {
    let text = read_text(path)?;
    serde_json::from_str(&text).map_err(|source| DataError::Json {
        path: path.to_path_buf(),
        source,
    })
}

fn json_f32(val: &serde_json::Value, key: &str, default: f32) -> f32 {
    val.get(key)
        .and_then(|v| v.as_f64())
        .map(|v| v as f32)
        .unwrap_or(default)
}

fn json_str(val: &serde_json::Value, key: &str, default: &str) -> String {
    val.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or(default)
        .to_string()
}

fn parse_i18n(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(idx) = trimmed.find(char::is_whitespace) {
            let key = trimmed[..idx].trim();
            let val = trimmed[idx..].trim();
            if !key.is_empty() {
                map.insert(key.to_string(), val.to_string());
            }
        }
    }
    map
}

fn resolve_default_assets_dir(
    assets_env: Option<PathBuf>,
    native_env: Option<PathBuf>,
) -> PathBuf {
    assets_env
        .or_else(|| native_env.filter(|p| p.join("data/weapons.json").is_file()))
        .unwrap_or_else(|| PathBuf::from(DEFAULT_ASSETS_DIR))
}

impl GameData {
    /// Load game data from `KRUNKER_ASSETS_DIR` if set, otherwise `KRUNKER_NATIVE_ASSETS_DIR`
    /// if set and containing `data/weapons.json`, otherwise `DEFAULT_ASSETS_DIR`.
    pub fn load_default() -> Result<Self, DataError> {
        let dir = resolve_default_assets_dir(
            std::env::var_os("KRUNKER_ASSETS_DIR")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from),
            std::env::var_os("KRUNKER_NATIVE_ASSETS_DIR")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from),
        );
        Self::load_from_dir(&dir)
    }

    /// Load all real unpacked Krunker beta JSON and i18n files from `dir`.
    pub fn load_from_dir(dir: &Path) -> Result<Self, DataError> {
        if !dir.is_dir() {
            return Err(DataError::MissingAssetsDir(dir.to_path_buf()));
        }

        let raw_weapons: RawWeaponsFile = read_json(&dir.join("data/weapons.json"))?;
        let weapons: Vec<WeaponDef> = raw_weapons
            .list
            .into_iter()
            .map(|w| {
                let is_projectile = w.projectile.is_some() && !w.pj_disable.unwrap_or(false);
                let pellets = match w.shots {
                    Some(0) => 1,
                    Some(n) => n,
                    None => 1,
                };
                WeaponDef {
                    id: w.id,
                    name: w.name,
                    src: w.src,
                    icon: w.icon,
                    sound: w.sound,
                    damage: w.dmg,
                    fire_delay_s: (w.rate / 1000.0).max(0.03),
                    ammo: w.ammo,
                    reload_s: (w.reload / 1000.0).max(0.2),
                    spread: w.spread,
                    min_spread: w.min_spread,
                    zoom: w.zoom.max(1.0),
                    recoil: w.recoil,
                    recoil_r: w.recoil_r,
                    recover: w.recover,
                    swap_time_s: (w.swap_time / 1000.0).max(0.05),
                    aim_speed_s: (w.aim_spd / 1000.0).max(0.04),
                    speed_mult: w.spd_mlt,
                    headshot_mult: w.hs_mlt,
                    legshot_mult: w.ls_mlt,
                    pierce: w.pierce,
                    range: w.range,
                    damage_drop: w.dmg_drop,
                    drop_start: w.drop_start,
                    automatic: !w.n_auto,
                    pellets,
                    is_melee: w.melee,
                    is_secondary: w.secondary,
                    is_equipment: w.equipment,
                    has_scope: w.scope,
                    akimbo: w.akimbo,
                    no_aim: w.no_aim,
                    burst: w.burst,
                    burst_count: w.burst_c,
                    burst_rate_s: (w.burst_r / 1000.0).max(0.02),
                    is_projectile,
                    projectile_speed: w.pj_spd.unwrap_or(0.0),
                    projectile_damage: w.pj_dmg.unwrap_or(w.dmg),
                    splash_radius: w.pj_explode.unwrap_or(0.0),
                    splash_damage: w.pj_e_dmg.unwrap_or(0.0),
                    projectile_gravity: w.pj_grav.unwrap_or(0.0),
                    projectile_range: w.pj_range.unwrap_or(w.range),
                }
            })
            .collect();

        let raw_classes: Vec<RawClass> = read_json(&dir.join("data/classes.json"))?;
        let classes: Vec<ClassDef> = raw_classes
            .into_iter()
            .enumerate()
            .map(|(id, c)| {
                let primary_weapon = c.loadout.first().copied().unwrap_or(1);
                let secondary_weapon = if c.secondary { Some(2) } else { None };
                ClassDef {
                    id,
                    name: c.name,
                    health: c.health,
                    speed: c.speed,
                    primary_weapon,
                    secondary_weapon,
                    loadout: c.loadout,
                    has_secondary: c.secondary,
                    model_scale: c.mdl_s,
                    colors: c.colors,
                    regen: c.regen,
                    wall_jump: c.wall_j,
                    wall_jump_max: c.wall_jm,
                    ground_accel: c.gr_a,
                    ground_decel: c.gr_dec,
                    air_accel: c.ar_a,
                    air_decel: c.air_dec,
                    crouch_speed: c.crch_spd,
                    slide_time_mult: c.sl_t,
                    slide_accel_mult: c.sl_a,
                    hidden: c.hide,
                }
            })
            .collect();

        let movement_schemes: Vec<MovementScheme> = read_json(&dir.join("data/movement.json"))?;
        let raw_config: serde_json::Value = read_json(&dir.join("data/config.json"))?;

        let gravity_per_ms2 = json_f32(&raw_config, "gravity", 0.00015);
        let jump_vel_per_ms = json_f32(&raw_config, "jumpVel", 0.072);
        let default_gr_a = classes.first().map(|c| c.ground_accel).unwrap_or(0.042);
        let default_ar_a = classes.first().map(|c| c.air_accel).unwrap_or(0.0047);

        let movement = MovementConfig {
            schemes: movement_schemes,
            gravity_per_ms2,
            gravity_per_s2: gravity_per_ms2 * 1_000_000.0,
            ground_decel: json_f32(&raw_config, "groundDecel", 0.99),
            air_decel: json_f32(&raw_config, "airDecel", 0.9996),
            ground_accel: default_gr_a,
            air_accel: default_ar_a,
            jump_vel_per_ms,
            jump_vel_per_s: jump_vel_per_ms * 1000.0,
            jump_push: json_f32(&raw_config, "jumpPush", 0.1),
            crouch_dst: json_f32(&raw_config, "crouchDst", 3.0),
            crouch_jump: json_f32(&raw_config, "crouchJump", 0.25),
            crouch_spd: json_f32(&raw_config, "crouchSpd", 0.007),
            crouch_spread: json_f32(&raw_config, "crouchSpread", 0.55),
            slide_decel: json_f32(&raw_config, "slideDecel", 0.999),
            slide_time_s: json_f32(&raw_config, "slideTime", 350.0) / 1000.0,
            slide_vel_mult: json_f32(&raw_config, "playerSlideVelMlt", 1.2),
            player_height: json_f32(&raw_config, "playerHeight", 11.0),
            player_scale: json_f32(&raw_config, "playerScale", 2.45),
            camera_height: json_f32(&raw_config, "cameraHeight", 1.5),
            climb_height: json_f32(&raw_config, "climbHeight", 3.0),
            death_y: json_f32(&raw_config, "deathY", -100.0),
            aim_slow: json_f32(&raw_config, "aimSlow", 0.55),
            fov: json_f32(&raw_config, "fov", 80.0),
        };

        let config = GameConfig {
            game_version: json_str(&raw_config, "gameVersion", "unknown"),
            client_version: json_str(&raw_config, "clientVersion", "unknown"),
            max_health: json_f32(&raw_config, "maxHealth", 100.0),
            regen_delay_s: json_f32(&raw_config, "regenDelay", 5000.0) / 1000.0,
            regen_val: json_f32(&raw_config, "regenVal", 0.1),
            death_delay_s: json_f32(&raw_config, "deathDelay", 2800.0) / 1000.0,
            head_scale: json_f32(&raw_config, "headScale", 2.0),
            leg_height: json_f32(&raw_config, "legHeight", 4.2),
            hit_box_pad: json_f32(&raw_config, "hitBoxPad", 5.0),
            server_tick_rate_ms: json_f32(&raw_config, "serverTickRate", 33.333332),
            raw: raw_config,
        };

        let maps: Vec<MapMeta> = read_json(&dir.join("data/maps.json"))?;
        let raw_modes: RawModesFile = read_json(&dir.join("data/modes.json"))?;
        let settings: Vec<SettingDef> = read_json(&dir.join("data/settings.json"))?;
        let streaks: Vec<StreakDef> = read_json(&dir.join("data/streaks.json"))?;
        let prefabs: Vec<PrefabDef> = read_json(&dir.join("assets/prefabs.json"))?;
        let textures: Vec<TextureDef> = read_json(&dir.join("assets/textures.json"))?;
        let i18n_text = read_text(&dir.join("i18n/en.txt"))?;
        let i18n = parse_i18n(&i18n_text);

        Ok(Self {
            assets_dir: dir.to_path_buf(),
            weapons,
            classes,
            movement,
            maps,
            modes: raw_modes.list,
            config,
            settings,
            streaks,
            prefabs,
            textures,
            i18n,
        })
    }

    pub fn weapon_by_id(&self, id: i32) -> Option<&WeaponDef> {
        self.weapons.iter().find(|w| w.id == id)
    }

    pub fn weapon_by_name(&self, name: &str) -> Option<&WeaponDef> {
        self.weapons
            .iter()
            .find(|w| w.name.eq_ignore_ascii_case(name))
    }

    pub fn class_by_id(&self, id: usize) -> Option<&ClassDef> {
        self.classes.get(id)
    }

    pub fn class_by_name(&self, name: &str) -> Option<&ClassDef> {
        self.classes
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(name))
    }

    pub fn map_meta_by_name(&self, name: &str) -> Option<&MapMeta> {
        self.maps
            .iter()
            .find(|m| m.name.eq_ignore_ascii_case(name) || m.file_name.eq_ignore_ascii_case(name))
    }

    pub fn mode_by_id(&self, id: &str) -> Option<&ModeDef> {
        self.modes
            .iter()
            .find(|m| m.id.eq_ignore_ascii_case(id) || m.alias.eq_ignore_ascii_case(id))
    }

    pub fn texture_by_name(&self, name: &str) -> Option<&TextureDef> {
        self.textures.iter().find(|t| {
            t.name.eq_ignore_ascii_case(name)
                || t.alias
                    .as_deref()
                    .is_some_and(|a| a.eq_ignore_ascii_case(name))
        })
    }

    /// Translate an i18n key from `i18n/en.txt`, falling back to `key` if missing.
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        self.i18n.get(key).map(String::as_str).unwrap_or(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_default_assets_dir_honors_native_when_data_present() {
        let base = std::env::temp_dir().join(format!("kr-data-env-{}", std::process::id()));
        let with_data = base.join("with-data");
        let without_data = base.join("without-data");
        let explicit = base.join("explicit");
        std::fs::create_dir_all(with_data.join("data")).expect("mkdir with-data");
        std::fs::create_dir_all(&without_data).expect("mkdir without-data");
        std::fs::write(with_data.join("data/weapons.json"), "{}").expect("write marker");

        assert_eq!(
            resolve_default_assets_dir(Some(explicit.clone()), Some(with_data.clone())),
            explicit
        );
        assert_eq!(
            resolve_default_assets_dir(None, Some(with_data.clone())),
            with_data
        );
        assert_eq!(
            resolve_default_assets_dir(None, Some(without_data)),
            PathBuf::from(DEFAULT_ASSETS_DIR)
        );
        assert_eq!(
            resolve_default_assets_dir(None, None),
            PathBuf::from(DEFAULT_ASSETS_DIR)
        );

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn loads_real_unpacked_beta_data() {
        let data = GameData::load_default().expect("failed to load real Krunker beta data");
        println!("GameData loaded from {}", data.assets_dir.display());
        if std::env::var_os("KRUNKER_ASSETS_DIR").is_none_or(|v| v.is_empty()) {
            if let Some(native) = std::env::var_os("KRUNKER_NATIVE_ASSETS_DIR")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .filter(|p| p.join("data/weapons.json").is_file())
            {
                assert_eq!(data.assets_dir, native);
            }
        }

        assert!(!data.weapons.is_empty(), "weapons must be non-empty");
        assert!(!data.classes.is_empty(), "classes must be non-empty");
        assert!(!data.maps.is_empty(), "maps must be non-empty");
        assert!(!data.modes.is_empty(), "modes must be non-empty");
        assert!(!data.settings.is_empty(), "settings must be non-empty");
        assert!(!data.streaks.is_empty(), "streaks must be non-empty");
        assert!(!data.prefabs.is_empty(), "prefabs must be non-empty");
        assert!(!data.textures.is_empty(), "textures must be non-empty");
        assert!(!data.i18n.is_empty(), "i18n must be non-empty");
        assert!(
            !data.movement.schemes.is_empty(),
            "movement schemes must be non-empty"
        );

        // Verify real weapons parsed accurately
        let sniper = data.weapon_by_id(0).expect("Sniper Rifle id 0");
        assert_eq!(sniper.name, "Sniper Rifle");
        assert_eq!(sniper.damage, 100.0);
        assert_eq!(sniper.ammo, 3);
        assert!(!sniper.automatic);
        assert!(sniper.has_scope);

        let ar = data.weapon_by_name("Assault Rifle").expect("Assault Rifle");
        assert_eq!(ar.id, 1);
        assert!(ar.automatic);
        assert_eq!(ar.ammo, 30);

        let shotgun = data.weapon_by_name("Shotgun").expect("Shotgun");
        assert_eq!(shotgun.pellets, 5);

        let rocket = data
            .weapon_by_name("Rocket Launcher")
            .expect("Rocket Launcher");
        assert!(rocket.is_projectile);
        assert!(rocket.splash_radius > 0.0);

        let knife = data.weapon_by_name("Combat Knife").expect("Combat Knife");
        assert!(knife.is_melee);

        // Verify real classes
        let triggerman = data.class_by_id(0).expect("Triggerman");
        assert_eq!(triggerman.name, "Triggerman");
        assert_eq!(triggerman.primary_weapon, 1);
        assert_eq!(triggerman.secondary_weapon, Some(2));
        assert_eq!(triggerman.health, 100.0);

        let hunter = data.class_by_name("Hunter").expect("Hunter");
        assert_eq!(hunter.health, 60.0);
        assert_eq!(hunter.primary_weapon, 0);

        // Verify exact config/movement physics constants
        assert!((data.movement.gravity_per_ms2 - 0.00015).abs() < 1e-7);
        assert!((data.movement.jump_vel_per_ms - 0.072).abs() < 1e-6);
        assert!((data.movement.slide_vel_mult - 1.2).abs() < 1e-6);
        assert!((data.movement.player_height - 11.0).abs() < 1e-6);

        // Verify i18n lookup
        assert_eq!(data.t("menu.btn.settings"), "Settings");
        assert_eq!(data.t("nonexistent.key"), "nonexistent.key");

        println!(
            "LOADED_COUNTS weapons={} classes={} maps={} modes={} settings={} streaks={} prefabs={} textures={} i18n={} schemes={}",
            data.weapons.len(),
            data.classes.len(),
            data.maps.len(),
            data.modes.len(),
            data.settings.len(),
            data.streaks.len(),
            data.prefabs.len(),
            data.textures.len(),
            data.i18n.len(),
            data.movement.schemes.len(),
        );
    }
}
