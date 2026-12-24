// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Real Krunker map JSON parser ported from KrunkNative/shared/src/map.c and map_catalog.c.
// Canonical source: official maps under `<assets>/maps/official/<NN>_<slug>.json`
// (identical to `krunker-frontend/gapi-static/mapdata/<index>` unwrapped from `{"data":...}`),
// with fallback to `311_*.json` / `152_*.json`. Supports pooled `xyz`/`si` sizes.

use crate::tex_loader::native_assets_dir;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::f32::consts::{FRAC_PI_2, PI};
use std::fmt;
use std::path::{Path, PathBuf};

/// Surface material category mapped to `assets/textures.json` / `g_prefab_textures` names and base RGB colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MaterialKind {
    WallBrick,
    Concrete,
    Crate,
    Wood,
    Metal,
    Sand,
    Grass,
    Trim,
    Roof,
    SpawnPad,
    Ramp,
}

impl MaterialKind {
    /// Linear-ish sRGB base color `[r, g, b]` in `0.0..=1.0`.
    pub fn base_color(self) -> [f32; 3] {
        match self {
            MaterialKind::WallBrick => [0.68, 0.42, 0.34],
            MaterialKind::Concrete => [0.64, 0.66, 0.68],
            MaterialKind::Crate => [0.62, 0.45, 0.27],
            MaterialKind::Wood => [0.55, 0.39, 0.24],
            MaterialKind::Metal => [0.46, 0.50, 0.55],
            MaterialKind::Sand => [0.84, 0.74, 0.55],
            MaterialKind::Grass => [0.34, 0.56, 0.28],
            MaterialKind::Trim => [0.36, 0.38, 0.42],
            MaterialKind::Roof => [0.48, 0.30, 0.26],
            MaterialKind::SpawnPad => [0.28, 0.52, 0.78],
            MaterialKind::Ramp => [0.58, 0.56, 0.52],
        }
    }

    /// Texture key corresponding to `g_prefab_textures` (`name`).
    pub fn texture_tag(self) -> &'static str {
        match self {
            MaterialKind::WallBrick => "BRICK",
            MaterialKind::Concrete => "WALL",
            MaterialKind::Crate => "CRATE",
            MaterialKind::Wood => "FLOOR",
            MaterialKind::Metal => "METAL",
            MaterialKind::Sand => "SAND",
            MaterialKind::Grass => "GRASS",
            MaterialKind::Trim => "STONE",
            MaterialKind::Roof => "ROOF",
            MaterialKind::SpawnPad => "GRID",
            MaterialKind::Ramp => "STONE",
        }
    }
}

/// Krunker prefab IDs from `KrunkNative/shared/include/shared.h`.
pub const PREFAB_CUBE: u32 = 0;
pub const PREFAB_CRATE: u32 = 1;
pub const PREFAB_BARREL: u32 = 2;
pub const PREFAB_LADDER: u32 = 3;
pub const PREFAB_PLANE: u32 = 4;
pub const PREFAB_SPAWN_POINT: u32 = 5;
pub const PREFAB_CAMERA_POSITION: u32 = 6;
pub const PREFAB_VEHICLE: u32 = 7;
pub const PREFAB_STACK: u32 = 8;
pub const PREFAB_RAMP: u32 = 9;
pub const PREFAB_SCORE_ZONE: u32 = 10;
pub const PREFAB_BILLBOARD: u32 = 11;
pub const PREFAB_DEATH_ZONE: u32 = 12;
pub const PREFAB_PARTICLES: u32 = 13;
pub const PREFAB_OBJECTIVE: u32 = 14;
pub const PREFAB_GRASS: u32 = 18;
pub const PREFAB_FLAG: u32 = 23;
pub const PREFAB_CHECK_POINT: u32 = 25;
pub const PREFAB_WEAPON_PICKUP: u32 = 26;
pub const PREFAB_TELEPORTER: u32 = 27;
pub const PREFAB_TRIGGER: u32 = 29;
pub const PREFAB_SIGN: u32 = 30;
pub const PREFAB_LIGHT_CONE: u32 = 32;
pub const PREFAB_CAMERA: u32 = 33;
pub const PREFAB_SPHERE: u32 = 34;
pub const PREFAB_PLACEHOLDER: u32 = 35;
pub const PREFAB_LIQUID: u32 = 38;
pub const PREFAB_SOUND_EMITTER: u32 = 39;
pub const PREFAB_BOT_PATH_NODE: u32 = 41;
pub const PREFAB_PREMIUM_ZONE: u32 = 42;
pub const PREFAB_VERIFIED_ZONE: u32 = 43;
pub const PREFAB_BOMB_SITE: u32 = 45;
pub const PREFAB_TEAM_ZONE: u32 = 47;
pub const PREFAB_CYLINDER: u32 = 48;
pub const PREFAB_SHOWCASE: u32 = 52;
pub const PREFAB_POINT_LIGHT: u32 = 53;
pub const PREFAB_AI_SPAWNER: u32 = 55;
pub const PREFAB_LIGHT_BAR: u32 = 63;
pub const PREFAB_PATH_NODE: u32 = 64;
pub const PREFAB_DIRECTIONAL_LIGHT: u32 = 65;
pub const PREFAB_RECTAREA_LIGHT: u32 = 66;
pub const PREFAB_SPOT_LIGHT: u32 = 67;
pub const PREFAB_PRIZE_WHEEL: u32 = 68;
pub const PREFAB_KR_ZONE: u32 = 69;
pub const PREFAB_NOPVP_ZONE: u32 = 70;
pub const PREFAB_PVP_ZONE: u32 = 71;
pub const PREFAB_LEADERBOARD: u32 = 72;
pub const PREFAB_PARTNER_ZONE: u32 = 75;
pub const PREFAB_SPRITE: u32 = 76;
pub const PREFAB_DOMINATION_ZONE: u32 = 77;
pub const PREFAB_ENVIRONMENT_ZONE: u32 = 79;
pub const PREFAB_KPD_ZONE: u32 = 80;
pub const PREFAB_SERVER_NODE: u32 = 82;
pub const PREFAB_SPRAY: u32 = 89;
pub const PREFAB_AI_REDIRECTION: u32 = 93;
pub const PREFAB_BOT_SPAWNER: u32 = 95;
pub const PREFAB_MAP_ANCHOR: u32 = 96;
pub const PREFAB_ENTITY: u32 = 98;
pub const PREFAB_COLLISION_MESH: u32 = 99;

/// Axis-aligned solid or decorative box in Krunker world coordinates.
/// Matches `map.c`: `min = [p.x - s.x/2, p.y, p.z - s.z/2]`, `max = [p.x + s.x/2, p.y + s.y, p.z + s.z/2]`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapBox {
    pub min: Vec3,
    pub max: Vec3,
    pub color: [f32; 3],
    pub material: MaterialKind,
    pub collidable: bool,
    pub tex_id: u32,
    pub face_mask: u8,
    pub obj_type: u32,
    pub rot: [f32; 3],
}

impl MapBox {
    pub fn new(min: Vec3, max: Vec3, material: MaterialKind, collidable: bool) -> Self {
        Self {
            min,
            max,
            color: material.base_color(),
            material,
            collidable,
            tex_id: 0,
            face_mask: 0x3f,
            obj_type: PREFAB_CUBE,
            rot: [0.0; 3],
        }
    }

    pub fn with_color(mut self, color: [f32; 3]) -> Self {
        self.color = color;
        self
    }

    /// Construct from Krunker editor bottom-center `pos` and full `size`.
    pub fn from_krunker_box(
        pos: Vec3,
        size: Vec3,
        color: [f32; 3],
        material: MaterialKind,
        collidable: bool,
    ) -> Self {
        let half_x = size.x.abs() * 0.5;
        let half_z = size.z.abs() * 0.5;
        let min = Vec3::new(pos.x - half_x, pos.y, pos.z - half_z);
        let max = Vec3::new(pos.x + half_x, pos.y + size.y.abs(), pos.z + half_z);
        Self {
            min,
            max,
            color,
            material,
            collidable,
            tex_id: 0,
            face_mask: 0x3f,
            obj_type: PREFAB_CUBE,
            rot: [0.0; 3],
        }
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }
}

/// Axis-aligned slope / ramp for smooth height interpolation and rendering.
/// `high_dir` is a horizontal unit cardinal vector (`+X`, `-X`, `+Z`, or `-Z`)
/// pointing toward the high end (`max.y`) of the ramp.
///
/// Exact mapping from `KrunkNative/shared/src/map.c:1090-1103`:
/// - `d == 0`: rises from `p.x - s.x/2` to `p.x + s.x/2` (`+X`)
/// - `d == 1`: rises from `p.z - s.z/2` to `p.z + s.z/2` (`+Z`)
/// - `d == 2`: rises from `p.x + s.x/2` to `p.x - s.x/2` (`-X`)
/// - `d == 3`: rises from `p.z + s.z/2` to `p.z - s.z/2` (`-Z`)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapRamp {
    pub min: Vec3,
    pub max: Vec3,
    pub high_dir: Vec3,
    pub color: [f32; 3],
    pub material: MaterialKind,
    pub collidable: bool,
    pub tex_id: u32,
    pub rot: [f32; 3],
}

impl MapRamp {
    pub fn new(min: Vec3, max: Vec3, high_dir: Vec3, material: MaterialKind) -> Self {
        let dir = Vec3::new(high_dir.x, 0.0, high_dir.z).normalize_or_zero();
        let high_dir = if dir.length_squared() < 0.5 {
            Vec3::X
        } else {
            dir
        };
        Self {
            min,
            max,
            high_dir,
            color: material.base_color(),
            material,
            collidable: true,
            tex_id: 0,
            rot: [0.0; 3],
        }
    }

    pub fn with_color(mut self, color: [f32; 3]) -> Self {
        self.color = color;
        self
    }

    /// Returns the surface height at horizontal `(x, z)` if `(x, z)` lies within
    /// the ramp footprint (expanded by `pad` for player radius).
    pub fn height_at(&self, x: f32, z: f32, pad: f32) -> Option<f32> {
        if x < self.min.x - pad
            || x > self.max.x + pad
            || z < self.min.z - pad
            || z > self.max.z + pad
        {
            return None;
        }
        let t = if self.high_dir.x.abs() >= self.high_dir.z.abs() {
            let span = (self.max.x - self.min.x).max(0.001);
            let u = ((x - self.min.x) / span).clamp(0.0, 1.0);
            if self.high_dir.x >= 0.0 {
                u
            } else {
                1.0 - u
            }
        } else {
            let span = (self.max.z - self.min.z).max(0.001);
            let u = ((z - self.min.z) / span).clamp(0.0, 1.0);
            if self.high_dir.z >= 0.0 {
                u
            } else {
                1.0 - u
            }
        };
        Some(self.min.y + (self.max.y - self.min.y) * t)
    }
}

/// Player or bot spawn location (`team`: `0` = FFA/any, `1` = Blue, `2` = Red).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpawnPoint {
    pub pos: Vec3,
    pub yaw: f32,
    pub team: u8,
    /// Competitive-only spawn (`spawn[5]` in `KrunkNative/shared/src/map.c:1278`).
    #[serde(default)]
    pub comp: bool,
    /// Team-restricted spawn (`spawn[6]` in `KrunkNative/shared/src/map.c:1284`).
    #[serde(default)]
    pub team_only: bool,
}

/// Playable 3D Krunker arena map loaded from real `311_*.json` or custom JSON.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArenaMap {
    pub name: String,
    pub sky_top: [f32; 3],
    pub sky_horizon: [f32; 3],
    pub ambient_color: [f32; 3],
    pub light_color: [f32; 3],
    pub fog_color: [f32; 3],
    pub fog_dist: f32,
    pub sun_dir: Vec3,
    pub boxes: Vec<MapBox>,
    pub ramps: Vec<MapRamp>,
    pub spawns: Vec<SpawnPoint>,
    pub waypoints: Vec<Vec3>,
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
    /// Kill-plane Y coordinate (`dthY`, default `-100.0` matching `data/config.json`).
    pub death_y: f32,
}

#[derive(Debug)]
pub enum MapError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    UnknownMap(String),
    InvalidJson(serde_json::Error),
    InvalidGeometry(String),
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MapError::Io { path, source } => {
                write!(f, "failed to read map '{}': {}", path.display(), source)
            }
            MapError::UnknownMap(name) => write!(f, "unknown map '{}'", name),
            MapError::InvalidJson(e) => write!(f, "invalid map JSON: {}", e),
            MapError::InvalidGeometry(msg) => write!(f, "invalid map geometry: {}", msg),
        }
    }
}

impl std::error::Error for MapError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            MapError::Io { source, .. } => Some(source),
            MapError::InvalidJson(e) => Some(e),
            MapError::UnknownMap(_) | MapError::InvalidGeometry(_) => None,
        }
    }
}

/// Official Krunker map catalog (`mapIndex 0..=50`) matching shipped `data/maps.json`.
/// Tuple: `(map_index, slug, file_stem)`.
pub const OFFICIAL_MAPS: &[(u32, &str, &str)] = &[
    (0, "burg", "00_burg"),
    (1, "littletown", "01_littletown"),
    (2, "sandstorm", "02_sandstorm"),
    (3, "subzero", "03_subzero"),
    (4, "undergrowth", "04_undergrowth"),
    (5, "shipment", "05_shipment"),
    (6, "freight", "06_freight"),
    (7, "lostworld", "07_lostworld"),
    (8, "citadel", "08_citadel"),
    (9, "oasis", "09_oasis"),
    (10, "kanji", "10_kanji"),
    (11, "industry", "11_industry"),
    (12, "lumber", "12_lumber"),
    (13, "evacuation", "13_evacuation"),
    (14, "site", "14_site"),
    (15, "skytemple", "15_skytemple"),
    (16, "lagoon", "16_lagoon"),
    (17, "bureau", "17_bureau"),
    (18, "tortuga", "18_tortuga"),
    (19, "tropicano", "19_tropicano"),
    (20, "krunk_plaza", "20_krunk_plaza"),
    (21, "arena", "21_arena"),
    (22, "habitat", "22_habitat"),
    (23, "atomic", "23_atomic"),
    (24, "old_burg", "24_old_burg"),
    (25, "throwback", "25_throwback"),
    (26, "stockade", "26_stockade"),
    (27, "facility", "27_facility"),
    (28, "clockwork", "28_clockwork"),
    (29, "laboratory", "29_laboratory"),
    (30, "shipyard", "30_shipyard"),
    (31, "soul_sanctum", "31_soul_sanctum"),
    (32, "bazaar", "32_bazaar"),
    (33, "erupt", "33_erupt"),
    (34, "hq", "34_hq"),
    (35, "khepri", "35_khepri"),
    (36, "lush", "36_lush"),
    (37, "vivo", "37_vivo"),
    (38, "slide_moonlight", "38_slide_moonlight"),
    (39, "eterno_simulator", "39_eterno_simulator"),
    (40, "stalk_factory", "40_stalk_factory"),
    (41, "eterno_jump", "41_eterno_jump"),
    (42, "frontier", "42_frontier"),
    (43, "bastion", "43_bastion"),
    (44, "piazza", "44_piazza"),
    (45, "barnyard", "45_barnyard"),
    (46, "candy_heist", "46_candy_heist"),
    (47, "forever_cold", "47_forever_cold"),
    (48, "mini_industry_tutorial", "48_mini_industry_tutorial"),
    (49, "luau_lab", "49_luau_lab"),
    (50, "kart_cup", "50_kart_cup"),
];

const REAL_MAPS: &[&str] = &[
    "burg",
    "sandstorm",
    "littletown",
    "subzero",
    "freight",
    "undergrowth",
    "kanji",
    "oasis",
    "shipyard",
];

/// Names of the core Krunker maps resolvable from `KrunkNative/assets/maps/official/`.
pub fn available_maps() -> &'static [&'static str] {
    REAL_MAPS
}

/// Resolve an official map slug, `map_catalog.c` key alias, display name, or numeric index to its `mapIndex` (`0..=50`).
pub fn official_map_index(name: &str) -> Option<u32> {
    let key = name.trim().to_ascii_lowercase().replace(' ', "_");
    if let Ok(idx) = key.parse::<u32>() {
        if OFFICIAL_MAPS.iter().any(|(i, _, _)| *i == idx) {
            return Some(idx);
        }
    }
    let canonical = match key.as_str() {
        "burg_new" => "burg",
        "sandstorm_v3" => "sandstorm",
        "subzero_new" => "subzero",
        "lostworld_s6" => "lostworld",
        "oasis_v3" => "oasis",
        "skytemple_v2" => "skytemple",
        "shipwrecked" => "tortuga",
        "krunk_plaza_v2" => "krunk_plaza",
        "habitat_v2" => "habitat",
        "burg_2018" => "old_burg",
        "throwback_2018" => "throwback",
        "stockade_2018" => "stockade",
        "sanctum" => "soul_sanctum",
        "slide_moonlight_v10" => "slide_moonlight",
        "eterno_jump_v10" => "eterno_jump",
        other => other,
    };
    OFFICIAL_MAPS
        .iter()
        .find(|(_, slug, stem)| *slug == canonical || *stem == canonical)
        .map(|(idx, _, _)| *idx)
}

/// Return the canonical slug (e.g. `"burg"`, `"sandstorm"`) for an official `mapIndex`.
pub fn official_map_name(index: u32) -> Option<&'static str> {
    OFFICIAL_MAPS
        .iter()
        .find(|(idx, _, _)| *idx == index)
        .map(|(_, slug, _)| *slug)
}

/// Return the file stem under `maps/official/` (e.g. `"00_burg"`, `"02_sandstorm"`) for an official `mapIndex`.
pub fn official_map_stem(index: u32) -> Option<&'static str> {
    OFFICIAL_MAPS
        .iter()
        .find(|(idx, _, _)| *idx == index)
        .map(|(_, _, stem)| *stem)
}

/// Resolve a map slug, alias, explicit legacy key (`311_*` / `152_*`), or numeric index to disk.
/// Prefers `maps/official/<NN>_<slug>.json` (identical to shipped `gapi-static/mapdata/<index>`).
fn map_json_path(name: &str) -> Option<PathBuf> {
    let key = name.trim().to_ascii_lowercase();
    let maps_dir = native_assets_dir().join("maps");
    if key.starts_with("311_") || key.starts_with("152_") {
        let explicit = maps_dir.join(format!("{key}.json"));
        if explicit.is_file() {
            return Some(explicit);
        }
    }
    if let Some(idx) = official_map_index(&key) {
        if let Some(stem) = official_map_stem(idx) {
            let official = maps_dir.join("official").join(format!("{stem}.json"));
            if official.is_file() {
                return Some(official);
            }
        }
    }
    let normalized = match key.as_str() {
        "sandstorm_v3" => "sandstorm".to_string(),
        other => other.to_string(),
    };
    let candidate = maps_dir.join(format!("311_{normalized}.json"));
    if candidate.is_file() {
        return Some(candidate);
    }
    let fallback_152 = maps_dir.join(format!("152_{normalized}.json"));
    if fallback_152.is_file() {
        return Some(fallback_152);
    }
    None
}

/// Load an official Krunker map by numeric `mapIndex` (`0..=50`) from an explicit asset root.
pub fn try_load_map_by_index_from(assets_dir: &Path, index: u32) -> Result<ArenaMap, MapError> {
    let stem = official_map_stem(index).ok_or_else(|| {
        MapError::UnknownMap(format!("official map index {index} out of range"))
    })?;
    let path = assets_dir
        .join("maps")
        .join("official")
        .join(format!("{stem}.json"));
    let text = std::fs::read_to_string(&path).map_err(|source| MapError::Io {
        path: path.clone(),
        source,
    })?;
    load_custom_map_json(&text)
}

/// Load an official Krunker map by numeric `mapIndex` (`0..=50`).
pub fn try_load_map_by_index(index: u32) -> Result<ArenaMap, MapError> {
    try_load_map_by_index_from(&native_assets_dir(), index)
}

/// Load an official Krunker map by numeric `mapIndex`, panicking if missing or invalid.
pub fn load_map_by_index(index: u32) -> ArenaMap {
    try_load_map_by_index(index)
        .unwrap_or_else(|e| panic!("failed to load official map index {index}: {e}"))
}

/// Load a real Krunker map JSON file by name, returning an error if missing or malformed.
pub fn try_load_map_by_name(name: &str) -> Result<ArenaMap, MapError> {
    let path = map_json_path(name).ok_or_else(|| {
        MapError::UnknownMap(format!(
            "{} (not found under '{}')",
            name,
            native_assets_dir().join("maps").display()
        ))
    })?;
    let text = std::fs::read_to_string(&path).map_err(|source| MapError::Io {
        path: path.clone(),
        source,
    })?;
    load_custom_map_json(&text)
}

/// Load a real Krunker map JSON file by name. Panics loudly if the real map file is missing.
pub fn load_map_by_name(name: &str) -> ArenaMap {
    try_load_map_by_name(name).unwrap_or_else(|e| panic!("failed to load real map '{name}': {e}"))
}

/// JS truthiness matching `map.c:map_truthy`.
fn is_truthy(item: Option<&Value>) -> bool {
    match item {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Bool(true)) => true,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|v| v != 0.0 && !v.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

fn value_as_f32(item: Option<&Value>, fallback: f32) -> f32 {
    match item {
        Some(Value::Number(n)) => n.as_f64().map(|v| v as f32).unwrap_or(fallback),
        Some(Value::String(s)) => s.trim().parse::<f32>().unwrap_or(fallback),
        _ => fallback,
    }
}

fn value_as_u32(item: Option<&Value>, fallback: u32) -> u32 {
    match item {
        Some(Value::Number(n)) => {
            if let Some(u) = n.as_u64() {
                u as u32
            } else if let Some(i) = n.as_i64() {
                i.max(0) as u32
            } else if let Some(f) = n.as_f64() {
                f.max(0.0) as u32
            } else {
                fallback
            }
        }
        Some(Value::String(s)) => s.trim().parse::<u32>().unwrap_or(fallback),
        _ => fallback,
    }
}

fn value_as_i32(item: Option<&Value>, fallback: i32) -> i32 {
    match item {
        Some(Value::Number(n)) => n
            .as_i64()
            .map(|v| v as i32)
            .or_else(|| n.as_f64().map(|v| v as i32))
            .unwrap_or(fallback),
        Some(Value::String(s)) => s.trim().parse::<i32>().unwrap_or(fallback),
        _ => fallback,
    }
}

/// Round to 2 decimal places matching `map_round(val, 100.0)` in `map.c`.
fn round2(v: f32) -> f32 {
    (v * 100.0).round() / 100.0
}

/// Parse a `#rgb`, `#rrggbb`, or 24-bit integer color (e.g. `8220268` in `311_burg.json`).
fn parse_color_value(item: Option<&Value>) -> Option<[f32; 3]> {
    match item? {
        Value::String(s) => parse_hex_color(s),
        Value::Number(n) => {
            let v = n.as_u64().or_else(|| n.as_f64().map(|f| f.max(0.0) as u64))?;
            let r = ((v >> 16) & 0xff) as f32 / 255.0;
            let g = ((v >> 8) & 0xff) as f32 / 255.0;
            let b = (v & 0xff) as f32 / 255.0;
            Some([r, g, b])
        }
        _ => None,
    }
}

fn parse_hex_color(hex: &str) -> Option<[f32; 3]> {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some([r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0])
    } else if s.len() == 3 {
        let r = u8::from_str_radix(&s[0..1], 16).ok()?;
        let g = u8::from_str_radix(&s[1..2], 16).ok()?;
        let b = u8::from_str_radix(&s[2..3], 16).ok()?;
        Some([
            (r * 17) as f32 / 255.0,
            (g * 17) as f32 / 255.0,
            (b * 17) as f32 / 255.0,
        ])
    } else {
        None
    }
}

/// Port of `map_face_mask` from `KrunkNative/shared/src/map.c:83-106`.
/// Bit `i` is Krunker face `i`: `0:+X, 1:-X, 2:+Y(top), 3:-Y(bottom), 4:+Z, 5:-Z`.
fn parse_face_mask(raw_faces: Option<&Value>) -> u8 {
    match raw_faces {
        Some(Value::String(s)) => {
            if s.is_empty() {
                return 0x3f;
            }
            let Ok(bits) = u64::from_str_radix(s.trim(), 16) else {
                return 0x3f;
            };
            let mut length = 6usize;
            while length < 64 && (bits >> length) != 0 {
                length += 1;
            }
            let mut mask = 0u8;
            for i in 0..6 {
                if ((bits >> (length - 1 - i)) & 1) != 0 {
                    mask |= 1 << i;
                }
            }
            mask
        }
        Some(Value::Array(arr)) => {
            let mut mask = 0u8;
            for i in 0..6 {
                let item = arr.get(i);
                if item.is_none() || matches!(item, Some(Value::Null)) || is_truthy(item) {
                    mask |= 1 << i;
                }
            }
            mask
        }
        _ => 0x3f,
    }
}

/// Port of `map_raw_object_prefab` (`i || id || 0`) from `map.c:108-115`.
fn parse_prefab_id(obj: &serde_json::Map<String, Value>) -> u32 {
    let pick = if is_truthy(obj.get("i")) {
        obj.get("i")
    } else if is_truthy(obj.get("id")) {
        obj.get("id")
    } else {
        None
    };
    value_as_u32(pick, PREFAB_CUBE)
}

/// Map `g_prefab_textures` index (`0..=19`) and prefab type to a `MaterialKind`.
fn material_from_tex_and_prefab(tex_id: u32, obj_type: u32) -> MaterialKind {
    match obj_type {
        PREFAB_CRATE | PREFAB_STACK => return MaterialKind::Crate,
        PREFAB_BARREL => return MaterialKind::Metal,
        PREFAB_RAMP => return MaterialKind::Ramp,
        PREFAB_GRASS => return MaterialKind::Grass,
        _ => {}
    }
    match tex_id {
        0 => MaterialKind::Concrete,  // WALL (Stone)
        1 => MaterialKind::Sand,      // DIRT
        2 => MaterialKind::Wood,      // FLOOR (Wood)
        3 => MaterialKind::SpawnPad,  // GRID
        4 => MaterialKind::Trim,      // GREY
        5 => MaterialKind::Concrete,  // DEFAULT (None)
        6 => MaterialKind::Roof,      // ROOF
        8 => MaterialKind::Grass,     // GRASS
        11 => MaterialKind::WallBrick, // BRICK
        16 => MaterialKind::Trim,     // TILE
        17 => MaterialKind::Metal,    // METAL
        18 => MaterialKind::Sand,     // SAND
        _ => MaterialKind::Concrete,
    }
}

/// True for Krunker prefabs that are non-solid volumes, markers, lights, or decorations.
/// Matches `PREFAB_COL_NONE` and pass-through trigger/zone entries in `KrunkNative/shared/src/prefabs.c`.
fn prefab_is_non_solid(obj_type: u32) -> bool {
    matches!(
        obj_type,
        PREFAB_LADDER
            | PREFAB_PLANE
            | PREFAB_SPAWN_POINT
            | PREFAB_CAMERA_POSITION
            | PREFAB_SCORE_ZONE
            | PREFAB_BILLBOARD
            | PREFAB_DEATH_ZONE
            | PREFAB_PARTICLES
            | PREFAB_OBJECTIVE
            | PREFAB_GRASS
            | PREFAB_FLAG
            | PREFAB_CHECK_POINT
            | PREFAB_WEAPON_PICKUP
            | PREFAB_TELEPORTER
            | PREFAB_TRIGGER
            | PREFAB_SIGN
            | PREFAB_LIGHT_CONE
            | PREFAB_CAMERA
            | PREFAB_SPHERE
            | PREFAB_PLACEHOLDER
            | PREFAB_LIQUID
            | PREFAB_SOUND_EMITTER
            | PREFAB_BOT_PATH_NODE
            | PREFAB_PREMIUM_ZONE
            | PREFAB_VERIFIED_ZONE
            | PREFAB_BOMB_SITE
            | PREFAB_TEAM_ZONE
            | PREFAB_SHOWCASE
            | PREFAB_POINT_LIGHT
            | PREFAB_AI_SPAWNER
            | PREFAB_LIGHT_BAR
            | PREFAB_PATH_NODE
            | PREFAB_DIRECTIONAL_LIGHT
            | PREFAB_RECTAREA_LIGHT
            | PREFAB_SPOT_LIGHT
            | PREFAB_PRIZE_WHEEL
            | PREFAB_KR_ZONE
            | PREFAB_NOPVP_ZONE
            | PREFAB_PVP_ZONE
            | PREFAB_LEADERBOARD
            | PREFAB_PARTNER_ZONE
            | PREFAB_SPRITE
            | PREFAB_DOMINATION_ZONE
            | PREFAB_ENVIRONMENT_ZONE
            | PREFAB_KPD_ZONE
            | PREFAB_SERVER_NODE
            | PREFAB_SPRAY
            | PREFAB_AI_REDIRECTION
            | PREFAB_BOT_SPAWNER
            | PREFAB_MAP_ANCHOR
            | PREFAB_ENTITY
            | PREFAB_COLLISION_MESH
    )
}

/// Build navigation waypoints from real spawn points plus clear floor/platform tops.
fn build_waypoints(spawns: &[SpawnPoint], boxes: &[MapBox]) -> Vec<Vec3> {
    let mut waypoints: Vec<Vec3> = spawns.iter().map(|s| s.pos).collect();
    let min_spacing_sq = 48.0 * 48.0;

    for b in boxes {
        if !b.collidable {
            continue;
        }
        let sz = b.size();
        // Flat walkable platforms/floors large enough for a bot to traverse
        if sz.x < 36.0 || sz.z < 36.0 || sz.y > 16.0 {
            continue;
        }
        let top_y = b.max.y;
        let candidate = Vec3::new((b.min.x + b.max.x) * 0.5, top_y, (b.min.z + b.max.z) * 0.5);

        // Skip if a solid wall/box occupies the player volume above this point
        let blocked = boxes.iter().any(|other| {
            other.collidable
                && other.min.y < top_y + 11.0
                && other.max.y > top_y + 1.5
                && candidate.x >= other.min.x - 2.0
                && candidate.x <= other.max.x + 2.0
                && candidate.z >= other.min.z - 2.0
                && candidate.z <= other.max.z + 2.0
        });
        if blocked {
            continue;
        }
        let too_close = waypoints
            .iter()
            .any(|wp| (*wp - candidate).length_squared() < min_spacing_sq);
        if !too_close {
            waypoints.push(candidate);
        }
        if waypoints.len() >= 32 {
            break;
        }
    }

    waypoints
}

/// Read the top-level `"xyz"` size pool once (`KrunkNative/shared/src/map_catalog.c:495-507`).
/// `None` marks a non-numeric or non-finite pool slot.
fn read_size_pool(map_obj: &serde_json::Map<String, Value>) -> Option<Vec<Option<f32>>> {
    let xyz = map_obj.get("xyz")?.as_array()?;
    Some(
        xyz.iter()
            .map(|item| {
                item.as_f64()
                    .filter(|v| v.is_finite())
                    .map(|v| v as f32)
            })
            .collect(),
    )
}

/// Expand `"si"` against the `"xyz"` pool: `s = [xyz[si*3], xyz[si*3+1], xyz[si*3+2]]`
/// (`KrunkNative/shared/src/map_catalog.c:510-521` `size_from_pool`).
fn size_from_pool(obj: &serde_json::Map<String, Value>, pool: &[Option<f32>]) -> Option<[f32; 3]> {
    let si = obj.get("si")?.as_f64()?;
    if !si.is_finite() {
        return None;
    }
    let idx = si as isize;
    let base = idx.checked_mul(3)?;
    if base < 0 {
        return None;
    }
    let b = base as usize;
    let sx = (*pool.get(b)?)?;
    let sy = (*pool.get(b + 1)?)?;
    let sz = (*pool.get(b + 2)?)?;
    Some([sx, sy, sz])
}

/// Parse a real Krunker map JSON (official `xyz`/`si`-pooled, `gapi-static/mapdata/*` wrapped
/// in `{"data":...}`, `311_*.json`, `152_*.json`, or custom map JSON).
pub fn load_custom_map_json(json: &str) -> Result<ArenaMap, MapError> {
    let root: Value = serde_json::from_str(json).map_err(MapError::InvalidJson)?;
    let root_obj = root
        .as_object()
        .ok_or_else(|| MapError::InvalidGeometry("map JSON root is not an object".to_string()))?;
    // Unwrap gapi-static/mapdata/<index> `{"data":{...}}` envelope when present.
    let map_obj = if root_obj.contains_key("objects") {
        root_obj
    } else if let Some(inner) = root_obj.get("data").and_then(Value::as_object) {
        if inner.contains_key("objects") {
            inner
        } else {
            root_obj
        }
    } else {
        root_obj
    };

    let palette: Vec<[f32; 3]> = map_obj
        .get("colors")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|v| parse_color_value(Some(v)).unwrap_or([1.0, 1.0, 1.0]))
                .collect()
        })
        .unwrap_or_default();

    let ambient_color = parse_color_value(map_obj.get("ambient"))
        .unwrap_or([0x97 as f32 / 255.0, 0xa0 as f32 / 255.0, 0xa8 as f32 / 255.0]);
    let light_color = parse_color_value(map_obj.get("light"))
        .unwrap_or([0xf2 as f32 / 255.0, 0xf8 as f32 / 255.0, 0xfc as f32 / 255.0]);
    let sky_top = parse_color_value(map_obj.get("sky"))
        .unwrap_or([0xdc as f32 / 255.0, 0xe8 as f32 / 255.0, 0xed as f32 / 255.0]);
    let fog_color = parse_color_value(map_obj.get("fog"))
        .unwrap_or([0x8d as f32 / 255.0, 0x9a as f32 / 255.0, 0xa0 as f32 / 255.0]);
    let fog_dist = value_as_f32(map_obj.get("fogD"), 2000.0).max(50.0);
    let death_y = value_as_f32(map_obj.get("dthY"), -100.0);

    let objects = map_obj
        .get("objects")
        .and_then(Value::as_array)
        .ok_or_else(|| MapError::InvalidGeometry("map JSON missing 'objects' array".to_string()))?;

    let mut size_pool: Option<Option<Vec<Option<f32>>>> = None;
    let mut boxes = Vec::new();
    let mut ramps = Vec::new();

    for raw in objects {
        let Some(obj) = raw.as_object() else {
            continue;
        };
        let Some(p_arr) = obj.get("p").and_then(Value::as_array) else {
            continue;
        };
        if p_arr.len() < 3 {
            continue;
        }
        let obj_type = parse_prefab_id(obj);
        // map_catalog.c:533: ENTITY (98) builds no map object and has no size.
        if obj_type == PREFAB_ENTITY {
            continue;
        }

        let raw_size = if let Some(s_arr) = obj.get("s").and_then(Value::as_array) {
            if s_arr.len() >= 3 {
                Some([
                    value_as_f32(s_arr.first(), 0.0),
                    value_as_f32(s_arr.get(1), 0.0),
                    value_as_f32(s_arr.get(2), 0.0),
                ])
            } else {
                None
            }
        } else {
            None
        };
        let raw_size = match raw_size {
            Some(s) => s,
            None => {
                let pool = size_pool.get_or_insert_with(|| read_size_pool(map_obj));
                match pool.as_deref().and_then(|p| size_from_pool(obj, p)) {
                    Some(s) => s,
                    None => continue,
                }
            }
        };

        let pos = Vec3::new(
            round2(value_as_f32(p_arr.first(), 0.0).clamp(-500_000.0, 500_000.0)),
            round2(value_as_f32(p_arr.get(1), 0.0).clamp(-500_000.0, 500_000.0)),
            round2(value_as_f32(p_arr.get(2), 0.0).clamp(-500_000.0, 500_000.0)),
        );
        let size = Vec3::new(round2(raw_size[0]), round2(raw_size[1]), round2(raw_size[2]));
        if size.x.abs() < 1e-4 || size.y.abs() < 1e-4 || size.z.abs() < 1e-4 {
            continue;
        }

        let rot = if let Some(r_arr) = obj.get("r").and_then(Value::as_array) {
            [
                value_as_f32(r_arr.first(), 0.0),
                value_as_f32(r_arr.get(1), 0.0),
                value_as_f32(r_arr.get(2), 0.0),
            ]
        } else {
            [0.0; 3]
        };

        let tex_id = value_as_u32(obj.get("t"), 0);
        let face_mask = parse_face_mask(obj.get("f"));
        let material = material_from_tex_and_prefab(tex_id, obj_type);

        // Color resolution: `ci` (palette index) -> `c` (hex string or palette index) -> material base color
        let color = obj
            .get("ci")
            .and_then(|ci| palette.get(value_as_u32(Some(ci), usize::MAX as u32) as usize).copied())
            .or_else(|| match obj.get("c") {
                Some(Value::String(s)) => parse_hex_color(s),
                Some(Value::Number(_)) => {
                    let idx = value_as_u32(obj.get("c"), usize::MAX as u32) as usize;
                    palette.get(idx).copied()
                }
                _ => None,
            })
            .unwrap_or_else(|| material.base_color());

        let no_col = is_truthy(obj.get("l")) || is_truthy(obj.get("col"));
        let collidable = !no_col && !prefab_is_non_solid(obj_type);

        if obj_type == PREFAB_RAMP {
            let half_x = size.x.abs() * 0.5;
            let half_z = size.z.abs() * 0.5;
            let min = Vec3::new(pos.x - half_x, pos.y, pos.z - half_z);
            let max = Vec3::new(pos.x + half_x, pos.y + size.y.abs(), pos.z + half_z);
            let dir = value_as_i32(obj.get("d"), 0).rem_euclid(4);
            let high_dir = match dir {
                0 => Vec3::X,
                1 => Vec3::Z,
                2 => -Vec3::X,
                _ => -Vec3::Z,
            };
            ramps.push(MapRamp {
                min,
                max,
                high_dir,
                color,
                material: MaterialKind::Ramp,
                collidable: !no_col,
                tex_id,
                rot,
            });
        } else {
            let mut b = MapBox::from_krunker_box(pos, size, color, material, collidable);
            b.tex_id = tex_id;
            b.face_mask = face_mask;
            b.obj_type = obj_type;
            b.rot = rot;
            boxes.push(b);
        }
    }

    if boxes.is_empty() && ramps.is_empty() {
        return Err(MapError::InvalidGeometry(
            "map contains no valid objects".to_string(),
        ));
    }

    let mut spawns = Vec::new();
    if let Some(raw_spawns) = map_obj.get("spawns").and_then(Value::as_array) {
        for sp in raw_spawns {
            if let Some(arr) = sp.as_array() {
                if arr.len() >= 3 {
                    let pos = Vec3::new(
                        value_as_f32(arr.first(), 0.0),
                        value_as_f32(arr.get(1), 0.0),
                        value_as_f32(arr.get(2), 0.0),
                    );
                    let team = value_as_u32(arr.get(3), 0).min(2) as u8;
                    let raw_dir = value_as_f32(arr.get(4), 0.0);
                    let comp = arr.get(5).is_some_and(|v| {
                        v.as_bool()
                            .unwrap_or_else(|| value_as_f32(Some(v), 0.0) != 0.0)
                    });
                    let team_only = arr.get(6).is_some_and(|v| {
                        v.as_bool()
                            .unwrap_or_else(|| value_as_f32(Some(v), 0.0) != 0.0)
                    });
                    let yaw = if (raw_dir - raw_dir.round()).abs() < 1e-4
                        && (0.0..=3.0).contains(&raw_dir)
                    {
                        (raw_dir as i32).rem_euclid(4) as f32 * FRAC_PI_2
                    } else {
                        raw_dir
                    };
                    spawns.push(SpawnPoint {
                        pos,
                        yaw,
                        team,
                        comp,
                        team_only,
                    });
                }
            } else if let Some(obj) = sp.as_object() {
                if let Some(p_arr) = obj.get("p").and_then(Value::as_array) {
                    if p_arr.len() >= 3 {
                        let pos = Vec3::new(
                            value_as_f32(p_arr.first(), 0.0),
                            value_as_f32(p_arr.get(1), 0.0),
                            value_as_f32(p_arr.get(2), 0.0),
                        );
                        let team = value_as_u32(obj.get("team").or_else(|| obj.get("tm")), 0)
                            .min(2) as u8;
                        let dir = value_as_i32(obj.get("dir").or_else(|| obj.get("d")), 0)
                            .rem_euclid(4);
                        spawns.push(SpawnPoint {
                            pos,
                            yaw: dir as f32 * FRAC_PI_2,
                            team,
                            comp: obj
                                .get("comp")
                                .and_then(Value::as_bool)
                                .unwrap_or(false),
                            team_only: obj
                                .get("teamOnly")
                                .and_then(Value::as_bool)
                                .unwrap_or(false),
                        });
                    }
                }
            }
        }
    }
    if spawns.is_empty() {
        spawns.push(SpawnPoint {
            pos: Vec3::new(0.0, 2.0, 0.0),
            yaw: 0.0,
            team: 0,
            comp: false,
            team_only: false,
        });
    }

    // Playable arena bounds from collidable geometry + spawns (excludes distant sky clouds).
    let mut bounds_min = Vec3::splat(f32::INFINITY);
    let mut bounds_max = Vec3::splat(f32::NEG_INFINITY);
    for b in boxes.iter().filter(|b| b.collidable) {
        bounds_min = bounds_min.min(b.min);
        bounds_max = bounds_max.max(b.max);
    }
    for r in &ramps {
        bounds_min = bounds_min.min(r.min);
        bounds_max = bounds_max.max(r.max);
    }
    for sp in &spawns {
        bounds_min = bounds_min.min(sp.pos - Vec3::new(16.0, 2.0, 16.0));
        bounds_max = bounds_max.max(sp.pos + Vec3::new(16.0, 16.0, 16.0));
    }
    if !bounds_min.x.is_finite() {
        bounds_min = Vec3::splat(-200.0);
        bounds_max = Vec3::splat(200.0);
    }

    let waypoints = build_waypoints(&spawns, &boxes);
    let sun_ang_x = value_as_f32(map_obj.get("sunAngX"), 90.0) * PI / 180.0;
    let sun_ang_y = value_as_f32(map_obj.get("sunAngY"), 54.0) * PI / 180.0;
    let sun_dir = Vec3::new(
        sun_ang_y.cos() * sun_ang_x.cos(),
        sun_ang_y.sin(),
        sun_ang_y.cos() * sun_ang_x.sin(),
    )
    .normalize_or_zero();
    let sun_dir = if sun_dir.length_squared() > 0.1 {
        sun_dir
    } else {
        Vec3::new(0.42, 0.78, 0.46).normalize()
    };

    let name = map_obj
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("Custom")
        .to_string();

    Ok(ArenaMap {
        name,
        sky_top,
        sky_horizon: fog_color,
        ambient_color,
        light_color,
        fog_color,
        fog_dist,
        sun_dir,
        boxes,
        ramps,
        spawns,
        waypoints,
        bounds_min,
        bounds_max,
        death_y,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::obj_loader::{load_body_obj, load_weapon_obj};
    use crate::tex_loader::{load_class_icon, load_map_texture, load_ui_icon};

    #[test]
    fn loads_real_krunker_311_maps() {
        if ["burg", "sandstorm", "littletown"]
            .iter()
            .any(|name| map_json_path(name).is_none())
        {
            eprintln!(
                "skip: local Krunker map assets missing under {}",
                native_assets_dir().join("maps").display()
            );
            return;
        }
        for name in ["burg", "sandstorm", "littletown"] {
            let map = load_map_by_name(name);
            assert!(!map.boxes.is_empty(), "{name} should have real boxes");
            assert!(!map.ramps.is_empty(), "{name} should have real ramps");
            assert!(!map.spawns.is_empty(), "{name} should have real spawns");
            assert!(!map.waypoints.is_empty(), "{name} should have waypoints");
            assert!(map.bounds_max.x > map.bounds_min.x);
            assert!(map.bounds_max.z > map.bounds_min.z);
            println!(
                "real map '{}' -> boxes={}, ramps={}, spawns={}, waypoints={}, fogD={}, bounds=({:.0},{:.0},{:.0})..({:.0},{:.0},{:.0})",
                map.name,
                map.boxes.len(),
                map.ramps.len(),
                map.spawns.len(),
                map.waypoints.len(),
                map.fog_dist,
                map.bounds_min.x,
                map.bounds_min.y,
                map.bounds_min.z,
                map.bounds_max.x,
                map.bounds_max.y,
                map.bounds_max.z
            );
        }

        // Confirm every listed map resolves on disk
        for &name in available_maps() {
            let m = try_load_map_by_name(name).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(m.boxes.len() > 20, "{name} should be a full real map");
        }
    }

    #[test]
    fn face_mask_matches_map_c_spec() {
        assert_eq!(parse_face_mask(None), 0x3f);
        assert_eq!(parse_face_mask(Some(&Value::String("".into()))), 0x3f);
        // "3b" = 0b111011 (face 2 top off? No: MSB-first digit 0=+X:1, 1=-X:1, 2=top:1, 3=bot:0, 4=+Z:1, 5=-Z:1)
        let mask_3b = parse_face_mask(Some(&Value::String("3b".into())));
        assert_eq!(mask_3b, 0b110111); // bit0=1, bit1=1, bit2=1, bit3=0, bit4=1, bit5=1
        // "8" = 0b001000 -> only face 2 (top) is on
        let mask_8 = parse_face_mask(Some(&Value::String("8".into())));
        assert_eq!(mask_8, 1 << 2);
        // Array [1, 1, 0, 1, 0, 1]
        let arr = serde_json::json!([1, 1, 0, 1, 0, 1]);
        assert_eq!(parse_face_mask(Some(&arr)), 0b101011);
    }

    #[test]
    fn imports_krunker_custom_map_json() {
        let json = r##"{
            "name": "TestArena",
            "sky": "#dce8ed",
            "fog": "#8d9aa0",
            "fogD": 1500,
            "ambient": 8220268,
            "colors": ["#cfcfcf", "#ff0000"],
            "objects": [
                {"p": [0, -10, 0], "s": [100, 10, 100], "ci": 0, "f": "3b"},
                {"p": [20, 0, 0], "s": [20, 12, 16], "i": 9, "d": 2, "c": 1}
            ],
            "spawns": [[0, 0, 0, 1, 0, 0], [30, 0, 30, 2, 3.14, 0]]
        }"##;
        let map = load_custom_map_json(json).expect("custom map JSON should parse");
        assert_eq!(map.name, "TestArena");
        assert_eq!(map.boxes.len(), 1);
        assert_eq!(map.boxes[0].face_mask, 0b110111);
        assert_eq!(map.ramps.len(), 1);
        assert_eq!(map.ramps[0].high_dir, -Vec3::X);
        assert_eq!(map.ramps[0].color, [1.0, 0.0, 0.0]);
        assert_eq!(map.spawns.len(), 2);
        assert_eq!(map.spawns[0].team, 1);
        assert_eq!(map.spawns[1].team, 2);
        assert_eq!(map.fog_dist, 1500.0);
    }

    #[test]
    fn loads_real_obj_models_and_png_textures() {
        let assets = native_assets_dir();
        if !assets.join("models").join("weapons").join("weapon_2.obj").is_file()
            || !assets.join("textures").join("wall_0.png").is_file()
        {
            eprintln!(
                "skip: local KrunkNative model/texture assets missing under {}",
                assets.display()
            );
            return;
        }
        let wep2 = load_weapon_obj(2).expect("load real weapon_2.obj");
        assert!(!wep2.vertices.is_empty());
        assert!(wep2.indices.len() >= 3 && wep2.indices.len() % 3 == 0);
        println!(
            "weapon_2.obj -> verts={}, tris={}",
            wep2.vertices.len(),
            wep2.indices.len() / 3
        );

        let body0 = load_body_obj(0).expect("load real body_0.obj");
        assert!(!body0.vertices.is_empty());
        assert!(body0.indices.len() >= 3 && body0.indices.len() % 3 == 0);
        println!(
            "body_0.obj -> verts={}, tris={}",
            body0.vertices.len(),
            body0.indices.len() / 3
        );

        for tex in ["wall_0.png", "floor_0.png", "crate_0.png"] {
            let img = load_map_texture(tex).unwrap_or_else(|e| panic!("{tex}: {e}"));
            assert!(img.width > 0 && img.height > 0);
            assert_eq!(img.rgba.len(), (img.width * img.height * 4) as usize);
            println!("tex '{tex}' -> {}x{}", img.width, img.height);
        }

        let icon0 = load_class_icon(0).expect("load icon_0.png");
        assert!(icon0.width > 0 && icon0.height > 0);
        println!("class icon_0.png -> {}x{}", icon0.width, icon0.height);

        for ui in [
            "ui/img/logo_10.webp.png",
            "img/timer.png",
            "img/hp_0.png",
            "textures/ammo_0.png",
        ] {
            let img = load_ui_icon(ui).unwrap_or_else(|e| panic!("{ui}: {e}"));
            assert!(img.width > 0 && img.height > 0);
            println!("ui '{ui}' -> {}x{}", img.width, img.height);
        }
    }

    #[test]
    fn official_burg_and_sandstorm_expand_xyz_si_matching_gapi_mapdata() {
        let official_dir = native_assets_dir().join("maps").join("official");
        if !official_dir.join("00_burg.json").is_file()
            || !official_dir.join("02_sandstorm.json").is_file()
        {
            eprintln!(
                "skip: official map JSON assets missing under {}",
                official_dir.display()
            );
            return;
        }
        let burg = try_load_map_by_index(0).expect("load official 00_burg.json");
        let sand = try_load_map_by_index(2).expect("load official 02_sandstorm.json");
        assert_eq!(burg.name, "Burg");
        assert_eq!(sand.name, "Sandstorm");
        assert_eq!(official_map_index("burg"), Some(0));
        assert_eq!(official_map_index("sandstorm"), Some(2));
        assert_eq!(official_map_index("sandstorm_v3"), Some(2));

        let gapi_burg = "/home/dev/src/krunker-frontend/gapi-static/mapdata/0";
        let gapi_sand = "/home/dev/src/krunker-frontend/gapi-static/mapdata/2";
        if std::path::Path::new(gapi_burg).is_file() {
            let wrapped = std::fs::read_to_string(gapi_burg).expect("read gapi mapdata/0");
            let from_gapi = load_custom_map_json(&wrapped).expect("parse wrapped mapdata/0");
            assert_eq!(from_gapi.boxes.len(), burg.boxes.len());
            assert_eq!(from_gapi.ramps.len(), burg.ramps.len());
            assert_eq!(from_gapi.spawns.len(), burg.spawns.len());
            assert_eq!(from_gapi.spawns[0].pos, burg.spawns[0].pos);
            assert_eq!(from_gapi.death_y, burg.death_y);
        }
        if std::path::Path::new(gapi_sand).is_file() {
            let wrapped = std::fs::read_to_string(gapi_sand).expect("read gapi mapdata/2");
            let from_gapi = load_custom_map_json(&wrapped).expect("parse wrapped mapdata/2");
            assert_eq!(from_gapi.boxes.len(), sand.boxes.len());
            assert_eq!(from_gapi.ramps.len(), sand.ramps.len());
            assert_eq!(from_gapi.spawns.len(), sand.spawns.len());
            assert_eq!(from_gapi.spawns[0].pos, sand.spawns[0].pos);
        }

        let burg_col = burg.boxes.iter().filter(|b| b.collidable).count();
        let sand_col = sand.boxes.iter().filter(|b| b.collidable).count();
        let burg_col_ramps = burg.ramps.iter().filter(|r| r.collidable).count();
        let sand_col_ramps = sand.ramps.iter().filter(|r| r.collidable).count();
        assert_eq!(burg.boxes.len(), 1606);
        assert_eq!(burg_col, 327);
        assert_eq!(burg.ramps.len(), 19);
        assert_eq!(burg_col_ramps, 19);
        assert_eq!(burg.spawns.len(), 9);
        assert_eq!(burg.death_y, -100.0);
        // box[0]: p=[-108,12,136] xyz[0..3]=[286,2,86] -> min=(-251,12,93) max=(35,14,179)
        assert_eq!(burg.boxes[0].min, Vec3::new(-251.0, 12.0, 93.0));
        assert_eq!(burg.boxes[0].max, Vec3::new(35.0, 14.0, 179.0));
        assert!(burg.boxes[0].collidable);
        // box[1]: p=[49,-2,36] xyz[3..6]=[382,2,259] -> min=(-142,-2,-93.5) max=(240,0,165.5)
        assert_eq!(burg.boxes[1].min, Vec3::new(-142.0, -2.0, -93.5));
        assert_eq!(burg.boxes[1].max, Vec3::new(240.0, 0.0, 165.5));
        assert!(burg.boxes[1].collidable);
        // ramp[0]: d=1 (+Z), ramp[2]: d=0 (+X) rising from y=11 to y=14
        assert_eq!(burg.ramps[0].min, Vec3::new(-176.5, 5.5, -401.5));
        assert_eq!(burg.ramps[0].max, Vec3::new(-145.5, 14.5, -394.5));
        assert_eq!(burg.ramps[0].high_dir, Vec3::Z);
        assert!(burg.ramps[0].collidable);
        assert_eq!(burg.ramps[2].min, Vec3::new(-172.0, 11.0, -41.5));
        assert_eq!(burg.ramps[2].max, Vec3::new(-162.0, 14.0, 1.5));
        assert_eq!(burg.ramps[2].high_dir, Vec3::X);
        assert!(burg.ramps[2].collidable);
        assert_eq!(burg.spawns[0].pos, Vec3::new(-84.0, 14.0, 58.0));

        assert_eq!(sand.boxes.len(), 1348);
        assert_eq!(sand_col, 290);
        assert_eq!(sand.ramps.len(), 14);
        assert_eq!(sand_col_ramps, 13);
        assert_eq!(sand.spawns.len(), 9);
        assert_eq!(sand.death_y, -100.0);
        assert_eq!(sand.boxes[0].min, Vec3::new(-82.5, 12.0, -22.0));
        assert_eq!(sand.boxes[0].max, Vec3::new(42.5, 13.0, 14.0));
        assert_eq!(sand.ramps[0].min, Vec3::new(42.0, 13.0, -22.0));
        assert_eq!(sand.ramps[0].max, Vec3::new(86.0, 33.0, 14.0));
        assert_eq!(sand.ramps[0].high_dir, Vec3::X);
        assert!(sand.ramps[0].collidable);
        assert_eq!(sand.spawns[0].pos, Vec3::new(0.0, 13.0, -3.0));
    }

    #[test]
    fn test_official_maps_51_map_coverage() {
        assert_eq!(OFFICIAL_MAPS.len(), 51);
        for idx in 0..=50u32 {
            assert_eq!(
                OFFICIAL_MAPS[idx as usize].0, idx,
                "map index mismatch at slot {idx}"
            );
            let slug = official_map_name(idx).expect("official map name present");
            let stem = official_map_stem(idx).expect("official map stem present");
            assert!(
                stem.starts_with(&format!("{idx:02}_")),
                "expected stem '{stem}' to start with '{idx:02}_'"
            );
            assert_eq!(official_map_index(slug), Some(idx));
            assert_eq!(official_map_index(&idx.to_string()), Some(idx));
        }
        assert_eq!(official_map_index("Forever Cold"), Some(47));
        assert_eq!(official_map_index("Mini Industry Tutorial"), Some(48));
        assert_eq!(official_map_index("Luau Lab"), Some(49));
        assert_eq!(official_map_index("Kart Cup"), Some(50));
        assert_eq!(official_map_name(51), None);
    }

    #[test]
    fn test_try_load_map_by_index_from_custom_temp_dir() {
        let tmp_root = std::env::temp_dir().join(format!(
            "kr_assets_override_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let official_dir = tmp_root.join("maps").join("official");
        std::fs::create_dir_all(&official_dir).expect("create temp official maps dir");
        let map_json = r#"{
            "name": "TempBurg",
            "spawns": [[10, 5, -12, 0, 0]],
            "objects": [{"p": [0, 0, 0], "s": [100, 2, 100]}]
        }"#;
        std::fs::write(official_dir.join("00_burg.json"), map_json)
            .expect("write temp map json");

        let loaded = try_load_map_by_index_from(&tmp_root, 0).expect("load map from temp dir");
        assert_eq!(loaded.name, "TempBurg");
        assert_eq!(loaded.spawns.len(), 1);
        assert_eq!(loaded.spawns[0].pos, Vec3::new(10.0, 5.0, -12.0));
        assert_eq!(loaded.boxes.len(), 1);

        let _ = std::fs::remove_dir_all(&tmp_root);
    }
}
