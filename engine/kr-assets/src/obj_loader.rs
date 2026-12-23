// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Pure-Rust Wavefront .obj mesh loader for real Krunker weapons, melee, and body models.

use crate::tex_loader::native_assets_dir;
use glam::Vec3;
use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};

/// Interleaved vertex emitted by the Wavefront `.obj` loader.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjVertex {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    pub normal: [f32; 3],
}

/// Triangulated mesh with cached axis-aligned bounds.
#[derive(Debug, Clone)]
pub struct ObjMesh {
    pub vertices: Vec<ObjVertex>,
    pub indices: Vec<u32>,
    pub min: Vec3,
    pub max: Vec3,
}

#[derive(Debug)]
pub enum ObjError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse(String),
    NotFound(String),
}

impl fmt::Display for ObjError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ObjError::Io { path, source } => {
                write!(f, "failed to read OBJ '{}': {}", path.display(), source)
            }
            ObjError::Parse(msg) => write!(f, "failed to parse OBJ: {}", msg),
            ObjError::NotFound(msg) => write!(f, "OBJ model not found: {}", msg),
        }
    }
}

impl std::error::Error for ObjError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ObjError::Io { source, .. } => Some(source),
            ObjError::Parse(_) | ObjError::NotFound(_) => None,
        }
    }
}

/// Resolve a 1-based positive or negative `.obj` index into a 0-based slice index.
fn resolve_obj_index(raw: isize, len: usize) -> Option<usize> {
    if raw > 0 {
        let idx = (raw - 1) as usize;
        (idx < len).then_some(idx)
    } else if raw < 0 {
        let idx = len as isize + raw;
        if idx >= 0 && (idx as usize) < len {
            Some(idx as usize)
        } else {
            None
        }
    } else {
        None
    }
}

/// Parse a face vertex token (`v`, `v/vt`, `v//vn`, or `v/vt/vn`).
fn parse_face_token(
    token: &str,
    pos_len: usize,
    uv_len: usize,
    norm_len: usize,
) -> Result<(usize, Option<usize>, Option<usize>), ObjError> {
    let mut parts = token.split('/');
    let v_str = parts
        .next()
        .ok_or_else(|| ObjError::Parse(format!("empty face vertex token '{token}'")))?;
    let v_raw: isize = v_str
        .parse()
        .map_err(|_| ObjError::Parse(format!("invalid position index '{v_str}'")))?;
    let v_idx = resolve_obj_index(v_raw, pos_len)
        .ok_or_else(|| ObjError::Parse(format!("position index {v_raw} out of bounds (len {pos_len})")))?;

    let vt_idx = match parts.next() {
        Some(s) if !s.is_empty() => {
            let raw: isize = s
                .parse()
                .map_err(|_| ObjError::Parse(format!("invalid texcoord index '{s}'")))?;
            resolve_obj_index(raw, uv_len)
        }
        _ => None,
    };

    let vn_idx = match parts.next() {
        Some(s) if !s.is_empty() => {
            let raw: isize = s
                .parse()
                .map_err(|_| ObjError::Parse(format!("invalid normal index '{s}'")))?;
            resolve_obj_index(raw, norm_len)
        }
        _ => None,
    };

    Ok((v_idx, vt_idx, vn_idx))
}

/// Load a Wavefront `.obj` file into a triangulated `ObjMesh`.
///
/// Supports `v`, `vt`, `vn`, `f` (triangles, quads, and n-gons via fan triangulation),
/// and negative relative indices. When normals are omitted, area-weighted smooth
/// normals are accumulated per emitted vertex (falling back to flat face normals).
pub fn load_obj(path: &Path) -> Result<ObjMesh, ObjError> {
    let text = std::fs::read_to_string(path).map_err(|source| ObjError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();

    let mut vertices: Vec<ObjVertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut dedup: HashMap<(usize, Option<usize>, Option<usize>), u32> = HashMap::new();
    let mut needs_normals = false;

    for (line_no, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut iter = line.split_whitespace();
        let Some(tag) = iter.next() else {
            continue;
        };

        match tag {
            "v" => {
                let x: f32 = iter
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| ObjError::Parse(format!("line {}: bad v.x", line_no + 1)))?;
                let y: f32 = iter
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| ObjError::Parse(format!("line {}: bad v.y", line_no + 1)))?;
                let z: f32 = iter
                    .next()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| ObjError::Parse(format!("line {}: bad v.z", line_no + 1)))?;
                positions.push([x, y, z]);
            }
            "vt" => {
                let u: f32 = iter.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                let v: f32 = iter.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                uvs.push([u, v]);
            }
            "vn" => {
                let nx: f32 = iter.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                let ny: f32 = iter.next().and_then(|s| s.parse().ok()).unwrap_or(1.0);
                let nz: f32 = iter.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                let n = Vec3::new(nx, ny, nz).normalize_or_zero();
                normals.push(if n.length_squared() > 0.0 {
                    n.to_array()
                } else {
                    [0.0, 1.0, 0.0]
                });
            }
            "f" => {
                let mut face_indices: Vec<u32> = Vec::with_capacity(4);
                for tok in iter {
                    let key = parse_face_token(tok, positions.len(), uvs.len(), normals.len())?;
                    if key.2.is_none() {
                        needs_normals = true;
                    }
                    let out_idx = if let Some(&existing) = dedup.get(&key) {
                        existing
                    } else {
                        let pos = positions[key.0];
                        let uv = key.1.map(|i| uvs[i]).unwrap_or([0.0, 0.0]);
                        let normal = key.2.map(|i| normals[i]).unwrap_or([0.0, 0.0, 0.0]);
                        let idx = vertices.len() as u32;
                        vertices.push(ObjVertex { pos, uv, normal });
                        dedup.insert(key, idx);
                        idx
                    };
                    face_indices.push(out_idx);
                }

                if face_indices.len() >= 3 {
                    let root = face_indices[0];
                    for i in 1..(face_indices.len() - 1) {
                        indices.push(root);
                        indices.push(face_indices[i]);
                        indices.push(face_indices[i + 1]);
                    }
                }
            }
            _ => {}
        }
    }

    if vertices.is_empty() || indices.is_empty() {
        return Err(ObjError::Parse(format!(
            "OBJ '{}' produced no triangles",
            path.display()
        )));
    }

    if needs_normals {
        let mut accum = vec![Vec3::ZERO; vertices.len()];
        for tri in indices.chunks_exact(3) {
            let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            let p0 = Vec3::from_array(vertices[i0].pos);
            let p1 = Vec3::from_array(vertices[i1].pos);
            let p2 = Vec3::from_array(vertices[i2].pos);
            let n = (p1 - p0).cross(p2 - p0);
            if n.length_squared() > 1e-12 {
                accum[i0] += n;
                accum[i1] += n;
                accum[i2] += n;
            }
        }
        for (v, acc) in vertices.iter_mut().zip(accum.iter()) {
            if Vec3::from_array(v.normal).length_squared() < 1e-6 {
                let n = acc.normalize_or_zero();
                v.normal = if n.length_squared() > 0.0 {
                    n.to_array()
                } else {
                    [0.0, 1.0, 0.0]
                };
            }
        }
    }

    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for v in &vertices {
        let p = Vec3::from_array(v.pos);
        min = min.min(p);
        max = max.max(p);
    }

    Ok(ObjMesh {
        vertices,
        indices,
        min,
        max,
    })
}

/// Load a real Krunker weapon `.obj` model by weapon ID (`models/weapons/weapon_<id>.obj`),
/// falling back to `models/melee/melee_0.obj` for melee/knife weapon ID 12 if absent.
pub fn load_weapon_obj(weapon_id: i32) -> Result<ObjMesh, ObjError> {
    let models = native_assets_dir().join("models");
    let primary = models.join("weapons").join(format!("weapon_{weapon_id}.obj"));
    if primary.is_file() {
        return load_obj(&primary);
    }
    if weapon_id == 12 || weapon_id == 0 {
        let melee = models.join("melee").join("melee_0.obj");
        if melee.is_file() {
            return load_obj(&melee);
        }
    }
    Err(ObjError::NotFound(format!(
        "weapon_{weapon_id}.obj under '{}'",
        models.display()
    )))
}

/// Load a real Krunker player body `.obj` model (`models/body/body_<id>.obj`).
pub fn load_body_obj(body_id: u32) -> Result<ObjMesh, ObjError> {
    let path = native_assets_dir()
        .join("models")
        .join("body")
        .join(format!("body_{body_id}.obj"));
    if path.is_file() {
        return load_obj(&path);
    }
    Err(ObjError::NotFound(format!(
        "body_{body_id}.obj at '{}'",
        path.display()
    )))
}
