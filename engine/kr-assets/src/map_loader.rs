// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Real Krunker map JSON parser ported from KrunkNative/shared/src/map.c.
// Loads shipped 311_*.json maps directly from KRUNKER_NATIVE_ASSETS_DIR or /home/dev/src/KrunkNative/assets.

use crate::tex_loader::native_assets_dir;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::f32::consts::{FRAC_PI_2, PI};
use std::fmt;
use std::path::PathBuf;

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
pub const PREFAB_WEAPON_PICKUP: u32 = 26;
pub const PREFAB_TRIGGER: u32 = 29;
pub const PREFAB_SIGN: u32 = 30;
pub const PREFAB_LIGHT_CONE: u32 = 32;
pub const PREFAB_CAMERA: u32 = 33;
pub const PREFAB_PLACEHOLDER: u32 = 35;
pub const PREFAB_LIQUID: u32 = 38;
pub const PREFAB_SOUND_EMITTER: u32 = 39;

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

/// Names of the real Krunker `311_*.json` maps shipped in `KrunkNative/assets/maps/`.
pub fn available_maps() -> &'static [&'static str] {
    REAL_MAPS
}

/// Resolve a map slug (e.g. `"burg"`, `"sandstorm_v3"` -> `"311_sandstorm.json"`).
fn map_json_path(name: &str) -> Option<PathBuf> {
    let key = match name.trim().to_ascii_lowercase().as_str() {
        "sandstorm_v3" => "sandstorm".to_string(),
        other => other.to_string(),
    };
    let maps_dir = native_assets_dir().join("maps");
    let candidate = maps_dir.join(format!("311_{key}.json"));
    if candidate.is_file() {
        return Some(candidate);
    }
    let fallback_152 = maps_dir.join(format!("152_{key}.json"));
    if fallback_152.is_file() {
        return Some(fallback_152);
    }
    None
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

/// True for Krunker prefabs that are non-solid volumes, markers, or decorations.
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
            | PREFAB_WEAPON_PICKUP
            | PREFAB_TRIGGER
            | PREFAB_SIGN
            | PREFAB_LIGHT_CONE
            | PREFAB_CAMERA
            | PREFAB_PLACEHOLDER
            | PREFAB_LIQUID
            | PREFAB_SOUND_EMITTER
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

/// Parse a real Krunker map JSON (`311_*.json`, `152_*.json`, or custom map JSON).
pub fn load_custom_map_json(json: &str) -> Result<ArenaMap, MapError> {
    let root: Value = serde_json::from_str(json).map_err(MapError::InvalidJson)?;
    let map_obj = root
        .as_object()
        .ok_or_else(|| MapError::InvalidGeometry("map JSON root is not an object".to_string()))?;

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

    let objects = map_obj
        .get("objects")
        .and_then(Value::as_array)
        .ok_or_else(|| MapError::InvalidGeometry("map JSON missing 'objects' array".to_string()))?;

    let mut boxes = Vec::new();
    let mut ramps = Vec::new();

    for raw in objects {
        let Some(obj) = raw.as_object() else {
            continue;
        };
        let (Some(p_arr), Some(s_arr)) = (
            obj.get("p").and_then(Value::as_array),
            obj.get("s").and_then(Value::as_array),
        ) else {
            continue;
        };
        if p_arr.len() < 3 || s_arr.len() < 3 {
            continue;
        }

        let pos = Vec3::new(
            round2(value_as_f32(p_arr.first(), 0.0).clamp(-500_000.0, 500_000.0)),
            round2(value_as_f32(p_arr.get(1), 0.0).clamp(-500_000.0, 500_000.0)),
            round2(value_as_f32(p_arr.get(2), 0.0).clamp(-500_000.0, 500_000.0)),
        );
        let size = Vec3::new(
            round2(value_as_f32(s_arr.first(), 0.0)),
            round2(value_as_f32(s_arr.get(1), 0.0)),
            round2(value_as_f32(s_arr.get(2), 0.0)),
        );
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

        let obj_type = parse_prefab_id(obj);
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
                    let yaw = if (raw_dir - raw_dir.round()).abs() < 1e-4
                        && (0.0..=3.0).contains(&raw_dir)
                    {
                        (raw_dir as i32).rem_euclid(4) as f32 * FRAC_PI_2
                    } else {
                        raw_dir
                    };
                    spawns.push(SpawnPoint { pos, yaw, team });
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
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::obj_loader::{load_body_obj, load_weapon_obj};
    use crate::tex_loader::{load_class_icon, load_map_texture, load_ui_icon};

    #[test]
    fn loads_real_krunker_311_maps() {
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
}
