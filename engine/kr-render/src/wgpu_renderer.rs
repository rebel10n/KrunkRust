// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Real 1:1 wgpu renderer for Krunker.rs using shipped Krunker assets directly:
// - Real PNG texture array (wall_0.png, floor_0.png, crate_0.png, etc.) with face_mask culling
// - Real TTF fonts (OdeToIdleGaming.ttf, ChakraPetch-Bold.ttf) baked via fontdue with 2px drop shadows
// - Real textured 2D UI sprite pipeline (logo_10.webp.png, timer.png, hp_0.png, ammo_0.png, skull_0.png, blood.png, class/weapon icons)
// - Real Wavefront .obj GPU meshes (body_0.obj, weapon_<id>.obj) for viewmodels, third-person players, and lobby preview

use crate::ui_types::{UiDrawList, UiFont, UiImage, UiTextureId};
use bytemuck::{Pod, Zeroable};
use fontdue::{Font, FontSettings};
use glam::{Mat4, Vec3};
use kr_assets::map_loader::{ArenaMap, MapBox, MapRamp};
use kr_assets::obj_loader::{load_weapon_obj, ObjMesh};
use kr_assets::tex_loader::{load_class_icon, load_map_texture, load_ui_icon, load_weapon_texture, RgbaImageData};
use kr_entity::world_types::{EntitySnapshot, Team, PLAYER_HEIGHT};
use kr_sim::engine::{look_direction, SimEngine};
use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

const MAP_TEX_SIZE: u32 = 128;
const MAP_TEX_LAYERS: u32 = 20;

const FONT_ATLAS_SIZE: u32 = 1024;
#[cfg(not(target_arch = "wasm32"))]
const DEFAULT_ODE_FONT_PATH: &str = "/home/dev/src/krunker-beta/leak/pack/files/fonts/OdeToIdleGaming.ttf";
#[cfg(not(target_arch = "wasm32"))]
const DEFAULT_CHAKRA_FONT_PATH: &str = "/home/dev/src/krunker-beta/leak/pack/files/fonts/ChakraPetch-Bold.ttf";

/// Font path from env var `var` (`ODE_FONT_PATH` / `CHAKRA_FONT_PATH`), else the devbox default.
#[cfg(not(target_arch = "wasm32"))]
fn font_path_from_env(var: &str, default: &str) -> String {
    std::env::var(var)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_string())
}
const ODE_BASE_PX: f32 = 48.0;
const CHAKRA_BASE_PX: f32 = 40.0;

const MAP_LAYER_FILES: [&str; MAP_TEX_LAYERS as usize] = [
    "wall_0.png",
    "dirt_0.png",
    "floor_0.png",
    "grid_0.png",
    "grey_0.png",
    "wall_0_1.png",
    "roof_0.png",
    "crate_0.png",
    "grass_0.png",
    "crate_0_1.png",
    "floor_0_1.png",
    "brick_0.png",
    "wall_0_2.png",
    "crate_0_2.png",
    "brick_0_1.png",
    "floor_0_2.png",
    "tile_0.png",
    "metal_0.png",
    "sand_0.png",
    "wall_0_3.png",
];

/// Errors produced by `KrRenderer`.
#[derive(Debug)]
pub enum RenderError {
    NoAdapter(String),
    DeviceRequest(String),
    SurfaceCreation(String),
    SurfaceTexture(String),
    NoSurface,
    BufferMap(String),
    PngEncode(String),
    Io(std::io::Error),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenderError::NoAdapter(msg) => write!(f, "no compatible wgpu adapter found: {}", msg),
            RenderError::DeviceRequest(msg) => write!(f, "wgpu device request failed: {}", msg),
            RenderError::SurfaceCreation(msg) => write!(f, "wgpu surface creation failed: {}", msg),
            RenderError::SurfaceTexture(msg) => {
                write!(f, "wgpu surface texture acquire failed: {}", msg)
            }
            RenderError::NoSurface => write!(f, "renderer was created headless without a surface"),
            RenderError::BufferMap(msg) => write!(f, "GPU readback buffer map failed: {}", msg),
            RenderError::PngEncode(msg) => write!(f, "PNG encode failed: {}", msg),
            RenderError::Io(e) => write!(f, "I/O error: {}", e),
        }
    }
}

impl std::error::Error for RenderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RenderError::Io(e) => Some(e),
            _ => None,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkyUniform {
    top_color: [f32; 4],
    horizon_color: [f32; 4],
    sun_dir: [f32; 4],
    cam_forward: [f32; 4],
    cam_right: [f32; 4],
    cam_up: [f32; 4],
    params: [f32; 4], // x = tan_half_fov, y = aspect
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct WorldUniform {
    view_proj: [[f32; 4]; 4],
    sun_dir: [f32; 4],
    ambient_color: [f32; 4],
    light_color: [f32; 4],
    fog_color: [f32; 4],
    cam_pos: [f32; 4],
    fog_params: [f32; 4], // x = fog_start, y = fog_end, z = fog_enabled, w = layer_count
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct WorldVertex {
    pos: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
    color: [f32; 4],
    layer_index: f32,
}

impl WorldVertex {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<WorldVertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x3,
            },
            wgpu::VertexAttribute {
                offset: 12,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x3,
            },
            wgpu::VertexAttribute {
                offset: 24,
                shader_location: 2,
                format: wgpu::VertexFormat::Float32x2,
            },
            wgpu::VertexAttribute {
                offset: 32,
                shader_location: 3,
                format: wgpu::VertexFormat::Float32x4,
            },
            wgpu::VertexAttribute {
                offset: 48,
                shader_location: 4,
                format: wgpu::VertexFormat::Float32,
            },
        ],
    };
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ObjVertex {
    pos: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
}

impl ObjVertex {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<ObjVertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x3,
            },
            wgpu::VertexAttribute {
                offset: 12,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x3,
            },
            wgpu::VertexAttribute {
                offset: 24,
                shader_location: 2,
                format: wgpu::VertexFormat::Float32x2,
            },
        ],
    };
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ObjUniform {
    view_proj: [[f32; 4]; 4],
    model: [[f32; 4]; 4],
    sun_dir: [f32; 4],
    ambient_color: [f32; 4],
    light_color: [f32; 4],
    fog_color: [f32; 4],
    cam_pos: [f32; 4],
    tint: [f32; 4],
    params: [f32; 4], // x = fog_start, y = fog_end, z = fog_enabled, w = has_texture
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct UiVertex {
    pos_ndc: [f32; 2],
    color: [f32; 4],
}

impl UiVertex {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<UiVertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x2,
            },
            wgpu::VertexAttribute {
                offset: 8,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x4,
            },
        ],
    };
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct UiTexVertex {
    pos_ndc: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
}

impl UiTexVertex {
    const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<UiTexVertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x2,
            },
            wgpu::VertexAttribute {
                offset: 8,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x2,
            },
            wgpu::VertexAttribute {
                offset: 16,
                shader_location: 2,
                format: wgpu::VertexFormat::Float32x4,
            },
        ],
    };
}

const SKY_WGSL: &str = r#"
struct SkyUniform {
    top_color: vec4<f32>,
    horizon_color: vec4<f32>,
    sun_dir: vec4<f32>,
    cam_forward: vec4<f32>,
    cam_right: vec4<f32>,
    cam_up: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> sky: SkyUniform;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -3.0),
        vec2<f32>(3.0, 1.0),
        vec2<f32>(-1.0, 1.0),
    );
    let p = positions[vid];
    var out: VsOut;
    out.pos = vec4<f32>(p, 0.9999, 1.0);
    out.ndc = p;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let tan_half = sky.params.x;
    let aspect = sky.params.y;
    let ray = normalize(
        sky.cam_forward.xyz
        + sky.cam_right.xyz * (in.ndc.x * aspect * tan_half)
        + sky.cam_up.xyz * (in.ndc.y * tan_half)
    );
    let t = clamp(pow(max(ray.y, 0.0), 0.52), 0.0, 1.0);
    var col = mix(sky.horizon_color.rgb, sky.top_color.rgb, t);
    if (ray.y < 0.0) {
        let ground = sky.horizon_color.rgb * 0.62;
        col = mix(sky.horizon_color.rgb, ground, clamp(-ray.y * 3.0, 0.0, 1.0));
    }
    let sun_dot = max(dot(ray, normalize(sky.sun_dir.xyz)), 0.0);
    let sun_glow = pow(sun_dot, 20.0) * 0.28;
    let sun_disc = smoothstep(0.9968, 0.9988, sun_dot) * 1.1;
    col = col + vec3<f32>(1.0, 0.95, 0.84) * (sun_glow + sun_disc);
    return vec4<f32>(col, 1.0);
}
"#;

const WORLD_WGSL: &str = r#"
struct WorldUniform {
    view_proj: mat4x4<f32>,
    sun_dir: vec4<f32>,
    ambient_color: vec4<f32>,
    light_color: vec4<f32>,
    fog_color: vec4<f32>,
    cam_pos: vec4<f32>,
    fog_params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: WorldUniform;
@group(0) @binding(1) var map_tex: texture_2d_array<f32>;
@group(0) @binding(2) var map_samp: sampler;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) layer_index: f32,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) layer_index: f32,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    out.clip_pos = u.view_proj * vec4<f32>(in.pos, 1.0);
    out.world_pos = in.pos;
    out.normal = in.normal;
    out.uv = in.uv;
    out.color = in.color;
    out.layer_index = in.layer_index;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let layer = i32(clamp(floor(in.layer_index + 0.5), 0.0, max(u.fog_params.w - 1.0, 0.0)));
    var texel = vec3<f32>(1.0);
    if (in.layer_index >= 0.0) {
        texel = textureSample(map_tex, map_samp, in.uv, layer).rgb;
    }

    let n = normalize(in.normal);
    let sun = normalize(u.sun_dir.xyz);
    let ndl = max(dot(n, sun), 0.0);
    let hemi = n.y * 0.5 + 0.5;
    let amb = u.ambient_color.rgb * mix(0.42, 0.72, hemi);
    let diff = u.light_color.rgb * (ndl * 0.65);

    var lit = (in.color.rgb * texel) * (amb + diff);
    if (in.layer_index < 0.0) {
        // Unlit/emissive ribbons & health bars
        lit = in.color.rgb;
    } else if (u.fog_params.z > 0.5) {
        let dist = length(in.world_pos - u.cam_pos.xyz);
        let fog_t = clamp((dist - u.fog_params.x) / max(u.fog_params.y - u.fog_params.x, 1.0), 0.0, 0.72);
        lit = mix(lit, u.fog_color.rgb, fog_t);
    }

    return vec4<f32>(lit, in.color.a);
}
"#;

const OBJ_WGSL: &str = r#"
struct ObjUniform {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    sun_dir: vec4<f32>,
    ambient_color: vec4<f32>,
    light_color: vec4<f32>,
    fog_color: vec4<f32>,
    cam_pos: vec4<f32>,
    tint: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: ObjUniform;
@group(0) @binding(1) var obj_tex: texture_2d<f32>;
@group(0) @binding(2) var obj_samp: sampler;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    let wp = u.model * vec4<f32>(in.pos, 1.0);
    let wn = (u.model * vec4<f32>(in.normal, 0.0)).xyz;
    var out: VsOut;
    out.clip_pos = u.view_proj * wp;
    out.world_pos = wp.xyz;
    out.normal = wn;
    out.uv = vec2<f32>(in.uv.x, 1.0 - in.uv.y);
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    var base = u.tint.rgb;
    var alpha = u.tint.a;
    if (u.params.w > 0.5) {
        let s = textureSample(obj_tex, obj_samp, in.uv);
        base = base * s.rgb;
        alpha = alpha * s.a;
    }

    let n = normalize(in.normal);
    let sun = normalize(u.sun_dir.xyz);
    let ndl = max(dot(n, sun), 0.0);
    let rim = pow(1.0 - max(dot(n, normalize(u.cam_pos.xyz - in.world_pos)), 0.0), 3.0) * 0.16;
    let amb = u.ambient_color.rgb * mix(0.45, 0.78, n.y * 0.5 + 0.5);
    let diff = u.light_color.rgb * (ndl * 0.72 + rim);
    var lit = base * (amb + diff);

    if (u.params.z > 0.5) {
        let dist = length(in.world_pos - u.cam_pos.xyz);
        let fog_t = clamp((dist - u.params.x) / max(u.params.y - u.params.x, 1.0), 0.0, 0.72);
        lit = mix(lit, u.fog_color.rgb, fog_t);
    }

    return vec4<f32>(lit, alpha);
}
"#;

const UI_WGSL: &str = r#"
struct VsIn {
    @location(0) pos_ndc: vec2<f32>,
    @location(1) color: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    out.clip_pos = vec4<f32>(in.pos_ndc, 0.0, 1.0);
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return in.color;
}
"#;

const UI_TEX_WGSL: &str = r#"
@group(0) @binding(0) var ui_tex: texture_2d<f32>;
@group(0) @binding(1) var ui_samp: sampler;

struct VsIn {
    @location(0) pos_ndc: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    out.clip_pos = vec4<f32>(in.pos_ndc, 0.0, 1.0);
    out.uv = in.uv;
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    return textureSample(ui_tex, ui_samp, in.uv) * in.color;
}
"#;

#[derive(Clone, Copy)]
struct BakedGlyph {
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    xmin: f32,
    ymin: f32,
    width: f32,
    height: f32,
    advance: f32,
}

struct FontAtlas {
    bind_group: wgpu::BindGroup,
    ode_glyphs: HashMap<char, BakedGlyph>,
    chakra_glyphs: HashMap<char, BakedGlyph>,
    ode_ascent: f32,
    chakra_ascent: f32,
    has_ttf: bool,
}

struct GpuObjMesh {
    vb: wgpu::Buffer,
    ib: wgpu::Buffer,
    index_count: u32,
    min: Vec3,
    max: Vec3,
    has_tex: bool,
    tex_view: wgpu::TextureView,
}

struct ObjDrawCmd {
    mesh_key: ObjKey,
    model: Mat4,
    tint: [f32; 4],
    is_viewmodel: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum ObjKey {
    Weapon(i32),
}

struct TexDrawBatch {
    tex_id: UiTextureId,
    start_vert: u32,
    vert_count: u32,
}

struct ObjUniformSlot {
    buf: wgpu::Buffer,
    bg: wgpu::BindGroup,
    bound_key: Option<ObjKey>,
    bound_has_tex: bool,
}

fn static_map_cache_key(map: &ArenaMap) -> (usize, usize, u64) {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    map.name.hash(&mut h);
    map.boxes.len().hash(&mut h);
    map.ramps.len().hash(&mut h);
    let len = map.boxes.len();
    for idx in [0usize, len / 2, len.saturating_sub(1)] {
        if let Some(b) = map.boxes.get(idx) {
            b.min.x.to_bits().hash(&mut h);
            b.min.y.to_bits().hash(&mut h);
            b.min.z.to_bits().hash(&mut h);
            b.max.x.to_bits().hash(&mut h);
            b.max.y.to_bits().hash(&mut h);
            b.max.z.to_bits().hash(&mut h);
            b.tex_id.hash(&mut h);
            b.face_mask.hash(&mut h);
        }
    }
    let rlen = map.ramps.len();
    for idx in [0usize, rlen.saturating_sub(1)] {
        if let Some(r) = map.ramps.get(idx) {
            r.min.x.to_bits().hash(&mut h);
            r.min.y.to_bits().hash(&mut h);
            r.min.z.to_bits().hash(&mut h);
            r.max.x.to_bits().hash(&mut h);
            r.max.y.to_bits().hash(&mut h);
            r.max.z.to_bits().hash(&mut h);
            r.tex_id.hash(&mut h);
        }
    }
    (len, rlen, h.finish())
}

/// Hardware or software wgpu 3D renderer for Krunker.rs backed by real shipped assets.
pub struct KrRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter_info: wgpu::AdapterInfo,
    surface: Option<wgpu::Surface<'static>>,
    surface_config: Option<wgpu::SurfaceConfiguration>,
    color_format: wgpu::TextureFormat,
    width: u32,
    height: u32,
    depth_view: wgpu::TextureView,
    sky_pipeline: wgpu::RenderPipeline,
    sky_uniform_buf: wgpu::Buffer,
    sky_bind_group: wgpu::BindGroup,
    world_pipeline: wgpu::RenderPipeline,
    world_uniform_buf: wgpu::Buffer,
    world_bind_group: wgpu::BindGroup,
    obj_pipeline: wgpu::RenderPipeline,
    obj_bgl: wgpu::BindGroupLayout,
    obj_sampler: wgpu::Sampler,
    white_tex_view: wgpu::TextureView,
    obj_uniform_slots: Vec<ObjUniformSlot>,
    obj_cache: HashMap<ObjKey, Option<GpuObjMesh>>,
    ui_pipeline: wgpu::RenderPipeline,
    ui_tex_pipeline: wgpu::RenderPipeline,
    ui_tex_bgl: wgpu::BindGroupLayout,
    ui_sampler: wgpu::Sampler,
    ui_textures: HashMap<UiTextureId, Option<wgpu::BindGroup>>,
    font_atlas: FontAtlas,
    static_world_vb: wgpu::Buffer,
    static_world_vb_cap: usize,
    static_world_vert_count: usize,
    static_map_key: Option<(usize, usize, u64)>,
    world_vb: wgpu::Buffer,
    world_vb_cap: usize,
    ui_vb: wgpu::Buffer,
    ui_vb_cap: usize,
    ui_bg_tex_vb: wgpu::Buffer,
    ui_bg_tex_vb_cap: usize,
    ui_fg_tex_vb: wgpu::Buffer,
    ui_fg_tex_vb_cap: usize,
    font_vb: wgpu::Buffer,
    font_vb_cap: usize,
    world_verts: Vec<WorldVertex>,
    ui_verts: Vec<UiVertex>,
    ui_bg_tex_verts: Vec<UiTexVertex>,
    ui_fg_tex_verts: Vec<UiTexVertex>,
    font_verts: Vec<UiTexVertex>,
    bg_tex_batches: Vec<TexDrawBatch>,
    fg_tex_batches: Vec<TexDrawBatch>,
}

impl KrRenderer {
    pub fn new_headless(width: u32, height: u32) -> Result<Self, RenderError> {
        let width = width.max(1);
        let height = height.max(1);
        let (adapter, _instance) = request_best_adapter(None)?;
        Self::init_with_adapter(adapter, None, width, height)
    }

    pub fn new_with_target(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let width = width.max(1);
        let height = height.max(1);
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        let surface = instance
            .create_surface(target)
            .map_err(|e| RenderError::SurfaceCreation(e.to_string()))?;

        let adapter = request_adapter_for_instance(&instance, Some(&surface))?;
        Self::init_with_adapter(adapter, Some(surface), width, height)
    }

    /// Async surface-backed constructor for `wasm32` (WebGPU / WebGL2) and native async callers.
    pub async fn new_with_target_async(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        #[cfg(target_arch = "wasm32")]
        let backends = wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL;
        #[cfg(not(target_arch = "wasm32"))]
        let backends = wgpu::Backends::all();
        Self::new_with_target_backends_async(target, backends, width, height).await
    }

    /// Async surface-backed constructor with explicit `wgpu::Backends` selection
    /// (allows `wasm32` callers to try `BROWSER_WEBGPU` first and fall back to `GL` / WebGL2).
    pub async fn new_with_target_backends_async(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        backends: wgpu::Backends,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let width = width.max(1);
        let height = height.max(1);
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends,
            ..Default::default()
        });
        let surface = instance
            .create_surface(target)
            .map_err(|e| RenderError::SurfaceCreation(e.to_string()))?;

        let adapter = request_adapter_for_instance_async(&instance, Some(&surface)).await?;
        Self::init_with_adapter_async(adapter, Some(surface), width, height).await
    }

    /// Returns `true` when TTF font assets (`OdeToIdleGaming.ttf`, `ChakraPetch-Bold.ttf`)
    /// are loaded in `FontAtlas`, or `false` when using the embedded 8x8 ASCII bitmap fallback.
    pub fn has_ttf_font(&self) -> bool {
        self.font_atlas.has_ttf
    }

    /// Upgrade `FontAtlas` at runtime from in-memory TTF bytes (e.g. fetched over HTTP on wasm32).
    pub fn load_ttf_fonts_from_bytes(
        &mut self,
        ode_bytes: &[u8],
        chakra_bytes: &[u8],
    ) -> Result<(), RenderError> {
        let atlas = build_font_atlas_from_bytes(
            &self.device,
            &self.queue,
            &self.ui_tex_bgl,
            &self.ui_sampler,
            ode_bytes,
            chakra_bytes,
        )
        .ok_or_else(|| RenderError::DeviceRequest("failed to parse TTF font bytes".to_string()))?;
        self.font_atlas = atlas;
        Ok(())
    }

    pub fn adapter_info(&self) -> &wgpu::AdapterInfo {
        &self.adapter_info
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let width = width.max(1);
        let height = height.max(1);
        if self.width == width && self.height == height {
            return;
        }
        self.width = width;
        self.height = height;
        self.depth_view = create_depth_view(&self.device, width, height);
        if let (Some(surface), Some(cfg)) = (&self.surface, &mut self.surface_config) {
            cfg.width = width;
            cfg.height = height;
            surface.configure(&self.device, cfg);
        }
    }

    pub fn render_frame_to_surface(
        &mut self,
        sim: &SimEngine,
        ui: &UiDrawList,
        lobby_mode: bool,
        lobby_angle: f32,
    ) -> Result<(), RenderError> {
        let surface_tex = {
            let surface = self.surface.as_ref().ok_or(RenderError::NoSurface)?;
            match surface.get_current_texture() {
                Ok(tex) => tex,
                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                    if let Some(cfg) = &self.surface_config {
                        surface.configure(&self.device, cfg);
                    }
                    surface
                        .get_current_texture()
                        .map_err(|e| RenderError::SurfaceTexture(e.to_string()))?
                }
                Err(e) => return Err(RenderError::SurfaceTexture(e.to_string())),
            }
        };

        let view = surface_tex
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        self.encode_frame(&view, sim, ui, lobby_mode, lobby_angle);
        surface_tex.present();
        Ok(())
    }

    pub fn render_frame_to_rgba8(
        &mut self,
        sim: &SimEngine,
        ui: &UiDrawList,
        lobby_mode: bool,
        lobby_angle: f32,
    ) -> Result<Vec<u8>, RenderError> {
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kr_offscreen_color"),
            size: wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.color_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());

        self.encode_frame(&view, sim, ui, lobby_mode, lobby_angle);

        let bpp = 4u32;
        let unpadded_bytes_per_row = self.width * bpp;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bytes_per_row = unpadded_bytes_per_row.div_ceil(align) * align;
        let buffer_size = (padded_bytes_per_row * self.height) as u64;

        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kr_readback_staging"),
            size: buffer_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kr_readback_encoder"),
            });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv()
            .map_err(|e| RenderError::BufferMap(e.to_string()))?
            .map_err(|e| RenderError::BufferMap(e.to_string()))?;

        let mapped = slice.get_mapped_range();
        let is_bgra = matches!(
            self.color_format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        let mut rgba = Vec::with_capacity((self.width * self.height * 4) as usize);
        for row in 0..self.height as usize {
            let start = row * padded_bytes_per_row as usize;
            let end = start + unpadded_bytes_per_row as usize;
            if is_bgra {
                for px in mapped[start..end].chunks_exact(4) {
                    rgba.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
                }
            } else {
                rgba.extend_from_slice(&mapped[start..end]);
            }
        }
        drop(mapped);
        staging.unmap();
        Ok(rgba)
    }

    pub fn save_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), RenderError> {
        let expected = (width as usize) * (height as usize) * 4;
        if rgba.len() < expected {
            return Err(RenderError::PngEncode(format!(
                "buffer too small: got {} bytes, expected {}",
                rgba.len(),
                expected
            )));
        }
        let file = File::create(path).map_err(RenderError::Io)?;
        let writer = BufWriter::new(file);
        let mut encoder = png::Encoder::new(writer, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut png_writer = encoder
            .write_header()
            .map_err(|e| RenderError::PngEncode(e.to_string()))?;
        png_writer
            .write_image_data(&rgba[..expected])
            .map_err(|e| RenderError::PngEncode(e.to_string()))?;
        Ok(())
    }

    fn init_with_adapter(
        adapter: wgpu::Adapter,
        surface: Option<wgpu::Surface<'static>>,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        pollster::block_on(Self::init_with_adapter_async(adapter, surface, width, height))
    }

    async fn init_with_adapter_async(
        adapter: wgpu::Adapter,
        surface: Option<wgpu::Surface<'static>>,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let adapter_info = adapter.get_info();
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("kr_wgpu_device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::downlevel_webgl2_defaults()
                        .using_resolution(adapter.limits()),
                    memory_hints: wgpu::MemoryHints::Performance,
                },
                None,
            )
            .await
            .map_err(|e| RenderError::DeviceRequest(e.to_string()))?;

        let (color_format, surface_config) = if let Some(ref surf) = surface {
            let caps = surf.get_capabilities(&adapter);
            let format = caps
                .formats
                .iter()
                .copied()
                .find(|f| f.is_srgb())
                .unwrap_or_else(|| {
                    caps.formats
                        .first()
                        .copied()
                        .unwrap_or(wgpu::TextureFormat::Bgra8UnormSrgb)
                });
            let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
                wgpu::PresentMode::Mailbox
            } else {
                caps.present_modes
                    .first()
                    .copied()
                    .unwrap_or(wgpu::PresentMode::Fifo)
            };
            let cfg = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width,
                height,
                present_mode,
                alpha_mode: caps
                    .alpha_modes
                    .first()
                    .copied()
                    .unwrap_or(wgpu::CompositeAlphaMode::Opaque),
                view_formats: vec![],
                desired_maximum_frame_latency: 2,
            };
            surf.configure(&device, &cfg);
            (format, Some(cfg))
        } else {
            (wgpu::TextureFormat::Rgba8UnormSrgb, None)
        };

        let depth_view = create_depth_view(&device, width, height);

        // 1. Real Krunker map texture array (20 layers x 128x128 RGBA8)
        let map_tex_view = create_real_map_texture_array(&device, &queue);
        let map_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("kr_map_sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        // 1x1 white fallback texture for untextured OBJ meshes
        let white_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kr_white_1x1"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &white_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255u8, 255, 255, 255],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let white_tex_view = white_tex.create_view(&wgpu::TextureViewDescriptor::default());

        // 2. Sky pipeline
        let sky_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kr_sky_shader"),
            source: wgpu::ShaderSource::Wgsl(SKY_WGSL.into()),
        });
        let sky_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kr_sky_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let sky_uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kr_sky_uniform"),
            size: std::mem::size_of::<SkyUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sky_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kr_sky_bg"),
            layout: &sky_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: sky_uniform_buf.as_entire_binding(),
            }],
        });
        let sky_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kr_sky_pl"),
            bind_group_layouts: &[&sky_bgl],
            push_constant_ranges: &[],
        });
        let sky_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kr_sky_pipeline"),
            layout: Some(&sky_pl),
            vertex: wgpu::VertexState {
                module: &sky_shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &sky_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 3. World pipeline (D2Array of real Krunker PNG textures)
        let world_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kr_world_shader"),
            source: wgpu::ShaderSource::Wgsl(WORLD_WGSL.into()),
        });
        let world_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kr_world_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let world_uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kr_world_uniform"),
            size: std::mem::size_of::<WorldUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let world_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kr_world_bg"),
            layout: &world_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: world_uniform_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&map_tex_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&map_sampler),
                },
            ],
        });
        let world_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kr_world_pl"),
            bind_group_layouts: &[&world_bgl],
            push_constant_ranges: &[],
        });
        let world_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kr_world_pipeline"),
            layout: Some(&world_pl),
            vertex: wgpu::VertexState {
                module: &world_shader,
                entry_point: Some("vs_main"),
                buffers: &[WorldVertex::LAYOUT],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &world_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 4. Real OBJ mesh pipeline
        let obj_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kr_obj_shader"),
            source: wgpu::ShaderSource::Wgsl(OBJ_WGSL.into()),
        });
        let obj_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kr_obj_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let obj_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("kr_obj_sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let obj_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kr_obj_pl"),
            bind_group_layouts: &[&obj_bgl],
            push_constant_ranges: &[],
        });
        let obj_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kr_obj_pipeline"),
            layout: Some(&obj_pl),
            vertex: wgpu::VertexState {
                module: &obj_shader,
                entry_point: Some("vs_main"),
                buffers: &[ObjVertex::LAYOUT],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &obj_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None, // Real Krunker OBJs include some single-sided/mixed-winding parts
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 5. 2D UI solid rect pipeline
        let ui_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kr_ui_shader"),
            source: wgpu::ShaderSource::Wgsl(UI_WGSL.into()),
        });
        let ui_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kr_ui_pl"),
            bind_group_layouts: &[],
            push_constant_ranges: &[],
        });
        let ui_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kr_ui_pipeline"),
            layout: Some(&ui_pl),
            vertex: wgpu::VertexState {
                module: &ui_shader,
                entry_point: Some("vs_main"),
                buffers: &[UiVertex::LAYOUT],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &ui_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 6. 2D textured UI sprite & TTF glyph atlas pipeline
        let ui_tex_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kr_ui_tex_shader"),
            source: wgpu::ShaderSource::Wgsl(UI_TEX_WGSL.into()),
        });
        let ui_tex_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kr_ui_tex_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let ui_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("kr_ui_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let ui_tex_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kr_ui_tex_pl"),
            bind_group_layouts: &[&ui_tex_bgl],
            push_constant_ranges: &[],
        });
        let ui_tex_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kr_ui_tex_pipeline"),
            layout: Some(&ui_tex_pl),
            vertex: wgpu::VertexState {
                module: &ui_tex_shader,
                entry_point: Some("vs_main"),
                buffers: &[UiTexVertex::LAYOUT],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &ui_tex_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // 7. Bake real Krunker TTF font atlas (OdeToIdleGaming + ChakraPetch-Bold)
        let font_atlas = build_font_atlas(&device, &queue, &ui_tex_bgl, &ui_sampler);

        // 8. Preload core UI textures
        let mut ui_textures = HashMap::new();
        for tid in [
            UiTextureId::Logo,
            UiTextureId::Timer,
            UiTextureId::Hp,
            UiTextureId::Ammo,
            UiTextureId::Skull,
            UiTextureId::Blood,
            UiTextureId::MuzFlash,
        ] {
            let bg = load_ui_texture_bind_group(&device, &queue, &ui_tex_bgl, &ui_sampler, tid);
            ui_textures.insert(tid, bg);
        }

        let init_static_world_cap = 32768usize;
        let init_world_cap = 4096usize;
        let init_ui_cap = 4096usize;
        let init_tex_cap = 512usize;
        let init_font_cap = 16384usize;

        let static_world_vb = create_vertex_buffer(
            &device,
            "kr_static_world_vb",
            init_static_world_cap,
            std::mem::size_of::<WorldVertex>(),
        );
        let world_vb = create_vertex_buffer(
            &device,
            "kr_world_vb",
            init_world_cap,
            std::mem::size_of::<WorldVertex>(),
        );
        let ui_vb = create_vertex_buffer(
            &device,
            "kr_ui_vb",
            init_ui_cap,
            std::mem::size_of::<UiVertex>(),
        );
        let ui_bg_tex_vb = create_vertex_buffer(
            &device,
            "kr_ui_bg_tex_vb",
            init_tex_cap,
            std::mem::size_of::<UiTexVertex>(),
        );
        let ui_fg_tex_vb = create_vertex_buffer(
            &device,
            "kr_ui_fg_tex_vb",
            init_tex_cap,
            std::mem::size_of::<UiTexVertex>(),
        );
        let font_vb = create_vertex_buffer(
            &device,
            "kr_font_vb",
            init_font_cap,
            std::mem::size_of::<UiTexVertex>(),
        );

        Ok(Self {
            device,
            queue,
            adapter_info,
            surface,
            surface_config,
            color_format,
            width,
            height,
            depth_view,
            sky_pipeline,
            sky_uniform_buf,
            sky_bind_group,
            world_pipeline,
            world_uniform_buf,
            world_bind_group,
            obj_pipeline,
            obj_bgl,
            obj_sampler,
            white_tex_view,
            obj_uniform_slots: Vec::new(),
            obj_cache: HashMap::new(),
            ui_pipeline,
            ui_tex_pipeline,
            ui_tex_bgl,
            ui_sampler,
            ui_textures,
            font_atlas,
            static_world_vb,
            static_world_vb_cap: init_static_world_cap,
            static_world_vert_count: 0,
            static_map_key: None,
            world_vb,
            world_vb_cap: init_world_cap,
            ui_vb,
            ui_vb_cap: init_ui_cap,
            ui_bg_tex_vb,
            ui_bg_tex_vb_cap: init_tex_cap,
            ui_fg_tex_vb,
            ui_fg_tex_vb_cap: init_tex_cap,
            font_vb,
            font_vb_cap: init_font_cap,
            world_verts: Vec::with_capacity(init_world_cap),
            ui_verts: Vec::with_capacity(init_ui_cap),
            ui_bg_tex_verts: Vec::with_capacity(init_tex_cap),
            ui_fg_tex_verts: Vec::with_capacity(init_tex_cap),
            font_verts: Vec::with_capacity(init_font_cap),
            bg_tex_batches: Vec::new(),
            fg_tex_batches: Vec::new(),
        })
    }

    fn ensure_ui_texture(&mut self, tid: UiTextureId) -> bool {
        if let Some(entry) = self.ui_textures.get(&tid) {
            return entry.is_some();
        }
        let bg = load_ui_texture_bind_group(
            &self.device,
            &self.queue,
            &self.ui_tex_bgl,
            &self.ui_sampler,
            tid,
        );
        let ok = bg.is_some();
        self.ui_textures.insert(tid, bg);
        ok
    }

    fn ensure_obj_mesh(&mut self, key: ObjKey) -> bool {
        if let Some(entry) = self.obj_cache.get(&key) {
            return entry.is_some();
        }
        // Real Krunker weapon OBJ files are weapon_1.obj..weapon_31.obj;
        // prefer exact src number from GameData/weapons.json when passed.
        let loaded = match key {
            ObjKey::Weapon(wid) => {
                let mesh = load_weapon_obj(wid)
                    .or_else(|_| load_weapon_obj(2))
                    .ok();
                mesh.map(|m| {
                    let tex = load_weapon_texture(wid)
                        .or_else(|_| load_weapon_texture(2))
                        .ok();
                    (m, tex)
                })
            }
        };

        let gpu = loaded.map(|(mesh, tex_opt)| upload_obj_mesh(&self.device, &self.queue, &mesh, tex_opt.as_ref(), &self.white_tex_view));
        let ok = gpu.is_some();
        self.obj_cache.insert(key, gpu);
        ok
    }

    fn encode_frame(
        &mut self,
        color_view: &wgpu::TextureView,
        sim: &SimEngine,
        ui: &UiDrawList,
        lobby_mode: bool,
        lobby_angle: f32,
    ) {
        let aspect = (self.width as f32) / (self.height.max(1) as f32);
        let map = sim.map();
        let local = sim.local_player();
        let weapon = sim.data().weapon_by_id(local.weapon_id);

        // Camera setup: in lobby mode, frame the real map courtyard from an elevated angle
        // looking across the arena architecture with the character standing in front.
        let mut lobby_preview_pos = Vec3::ZERO;
        let (cam_pos, cam_forward, fov_deg) = if lobby_mode {
            // Orbit the character standing on the first spawn point (always open floor), at
            // roughly eye height, and aim at the chest. The old camera orbited a point derived
            // from the whole 867x886 map bounds at radius 48, which put it against walls and
            // floor. The orbit radius is pulled in when a collidable box blocks the line of
            // sight, and the aim is shifted so the character sits right of the centre text.
            let spawn0 = map.spawns.first().map(|s| s.pos).unwrap_or(Vec3::ZERO);
            lobby_preview_pos = spawn0;
            let chest = spawn0 + Vec3::new(0.0, 5.5, 0.0);
            // Start from the requested orbit angle and step away from it until a camera
            // position has a mostly clear line of sight (a crate or wall at the requested
            // angle would otherwise bury the character).
            let mut best = (f32::MIN, Vec3::ZERO, 0.0f32);
            for step in 0..13 {
                let off = ((step + 1) / 2) as f32 * 0.5 * if step % 2 == 0 { 1.0 } else { -1.0 };
                let a = lobby_angle + off;
                let want = Vec3::new(
                    spawn0.x + a.cos() * LOBBY_ORBIT_RADIUS,
                    spawn0.y + LOBBY_ORBIT_HEIGHT,
                    spawn0.z + a.sin() * LOBBY_ORBIT_RADIUS,
                );
                let to_want = want - chest;
                let dist = to_want.length().max(0.001);
                let dir = to_want / dist;
                let clear = lobby_ray_clearance(map, chest, dir, dist);
                if clear > best.0 {
                    best = (clear, dir, dist);
                }
                if clear >= dist * 0.85 {
                    best = (clear, dir, dist);
                    break;
                }
            }
            let (clear, dir, dist) = best;
            let pos = chest + dir * clear.max(LOBBY_MIN_RADIUS).min(dist);
            let fwd0 = (chest - pos).normalize_or_zero();
            let right0 = fwd0.cross(Vec3::Y).normalize_or_zero();
            let aim = chest - right0 * 5.0;
            let fwd = (aim - pos).normalize_or_zero();
            (pos, fwd, 60.0)
        } else {
            let base_fov = sim.data().movement.fov.clamp(60.0, 110.0);
            let zoom = weapon.map(|w| w.zoom).unwrap_or(1.4).max(1.0);
            let zoomed_fov = (base_fov / zoom).clamp(18.0, base_fov);
            let fov = base_fov + (zoomed_fov - base_fov) * local.ads_progress;
            let eye = Vec3::new(local.pos.x, local.pos.y + local.eye_height, local.pos.z);
            let fwd = look_direction(local.yaw, (local.pitch + local.recoil_pitch).clamp(-1.48, 1.48));
            (eye, fwd, fov)
        };

        let cam_right = cam_forward.cross(Vec3::Y).normalize_or_zero();
        let cam_right = if cam_right.length_squared() < 0.01 {
            Vec3::X
        } else {
            cam_right
        };
        let cam_up = cam_right.cross(cam_forward).normalize_or_zero();

        let fov_rad = fov_deg.to_radians();
        let view = Mat4::look_to_rh(cam_pos, cam_forward, Vec3::Y);
        let proj = Mat4::perspective_rh(fov_rad, aspect, 0.25, 1600.0);
        let view_proj = proj * view;

        // Sky uniform
        let sky_u = SkyUniform {
            top_color: [map.sky_top[0], map.sky_top[1], map.sky_top[2], 1.0],
            horizon_color: [map.sky_horizon[0], map.sky_horizon[1], map.sky_horizon[2], 1.0],
            sun_dir: [map.sun_dir.x, map.sun_dir.y, map.sun_dir.z, 0.0],
            cam_forward: [cam_forward.x, cam_forward.y, cam_forward.z, 0.0],
            cam_right: [cam_right.x, cam_right.y, cam_right.z, 0.0],
            cam_up: [cam_up.x, cam_up.y, cam_up.z, 0.0],
            params: [(fov_rad * 0.5).tan(), aspect, 0.0, 0.0],
        };
        self.queue.write_buffer(&self.sky_uniform_buf, 0, bytemuck::bytes_of(&sky_u));

        // World uniform respecting real map ambient, light, fog color & fog distance
        let fog_end = map.fog_dist.clamp(420.0, 1600.0);
        let fog_start = (fog_end * 0.45).max(160.0).min(fog_end - 120.0);
        let world_u = WorldUniform {
            view_proj: view_proj.to_cols_array_2d(),
            sun_dir: [map.sun_dir.x, map.sun_dir.y, map.sun_dir.z, 0.0],
            ambient_color: [map.ambient_color[0], map.ambient_color[1], map.ambient_color[2], 1.0],
            light_color: [map.light_color[0], map.light_color[1], map.light_color[2], 1.0],
            fog_color: [map.fog_color[0], map.fog_color[1], map.fog_color[2], 1.0],
            cam_pos: [cam_pos.x, cam_pos.y, cam_pos.z, 1.0],
            fog_params: [fog_start, fog_end, 1.0, MAP_TEX_LAYERS as f32],
        };
        self.queue
            .write_buffer(&self.world_uniform_buf, 0, bytemuck::bytes_of(&world_u));

        // Cache static arena geometry in `static_world_vb`; rebuild only when the map changes.
        let map_key = static_map_cache_key(map);
        if self.static_map_key != Some(map_key) {
            self.world_verts.clear();
            build_arena_geometry(map, &mut self.world_verts);
            self.static_world_vert_count = self.world_verts.len();
            ensure_and_write_vb(
                &self.device,
                &self.queue,
                &mut self.static_world_vb,
                &mut self.static_world_vb_cap,
                "kr_static_world_vb",
                &self.world_verts,
            );
            self.static_map_key = Some(map_key);
        }

        // Dynamic world geometry only (players, lobby preview, tracers, projectiles, HP bars).
        self.world_verts.clear();

        // Collect OBJ draw commands (third-person players, lobby preview character, first-person weapon)
        let mut obj_draws: Vec<ObjDrawCmd> = Vec::new();
        let all_players = sim.players();
        for p in &all_players {
            if !p.alive {
                continue;
            }
            if !lobby_mode && p.id == local.id {
                continue;
            }
            let is_enemy = lobby_mode
                || local.team == Team::None
                || p.team == Team::None
                || p.team != local.team;
            let body_tint = player_tint(p, is_enemy);
            let squat = if p.crouch || p.slide { 0.78 } else { 1.0 };

            push_articulated_player(&mut self.world_verts, p, body_tint, squat);

            let wep_obj_id = resolve_weapon_obj_id(
                sim.data()
                    .weapon_by_id(p.weapon_id)
                    .map(|w| w.name.as_str())
                    .unwrap_or("Assault Rifle"),
            );
            let wep_key = ObjKey::Weapon(wep_obj_id);
            if self.ensure_obj_mesh(wep_key) {
                if let Some(Some(gpu_wep)) = self.obj_cache.get(&wep_key) {
                    let ext = (gpu_wep.max - gpu_wep.min).max_element().max(0.01);
                    let scale = 6.2 / ext;
                    let center = (gpu_wep.min + gpu_wep.max) * 0.5;
                    let hand_world = p.pos
                        + Mat4::from_rotation_y(p.yaw).transform_point3(Vec3::new(
                            1.8,
                            PLAYER_HEIGHT * 0.58 * squat,
                            -2.2,
                        ));
                    let model = Mat4::from_translation(hand_world)
                        * Mat4::from_rotation_y(p.yaw + std::f32::consts::FRAC_PI_2)
                        * Mat4::from_rotation_x(p.pitch * 0.5)
                        * Mat4::from_scale(Vec3::splat(scale))
                        * Mat4::from_translation(-center);
                    obj_draws.push(ObjDrawCmd {
                        mesh_key: wep_key,
                        model,
                        tint: [0.32, 0.34, 0.38, 1.0],
                        is_viewmodel: false,
                    });
                }
            }

            // Floating HP bar above enemies
            if is_enemy && !lobby_mode {
                push_floating_hp_bar(&mut self.world_verts, p, cam_right, squat);
            }
        }

        // Foreground lobby character preview standing directly in front of the lobby camera
        if lobby_mode {
            let preview_pos = lobby_preview_pos;
            let yaw_face = (cam_pos.x - preview_pos.x).atan2(cam_pos.z - preview_pos.z) + 0.32;
            let mut preview_snap = local.clone();
            preview_snap.pos = preview_pos;
            preview_snap.yaw = -yaw_face + std::f32::consts::PI;
            preview_snap.pitch = 0.0;
            preview_snap.crouch = false;
            preview_snap.slide = false;
            preview_snap.walk_phase = 0.0;
            preview_snap.hit_flash = 0.0;
            push_articulated_player(&mut self.world_verts, &preview_snap, [0.84, 0.28, 0.24, 1.0], 1.0);

            let wep_obj_id = resolve_weapon_obj_id(
                weapon.map(|w| w.name.as_str()).unwrap_or("Assault Rifle"),
            );
            let wep_key = ObjKey::Weapon(wep_obj_id);
            if self.ensure_obj_mesh(wep_key) {
                if let Some(Some(gpu_wep)) = self.obj_cache.get(&wep_key) {
                    let ext = (gpu_wep.max - gpu_wep.min).max_element().max(0.01);
                    let wscale = 7.2 / ext;
                    let wcenter = (gpu_wep.min + gpu_wep.max) * 0.5;
                    let hand_local = Vec3::new(1.8, 6.2, 2.0);
                    let wmodel = Mat4::from_translation(preview_pos)
                        * Mat4::from_rotation_y(yaw_face)
                        * Mat4::from_translation(hand_local)
                        * Mat4::from_rotation_y(-std::f32::consts::FRAC_PI_2 + 0.18)
                        * Mat4::from_scale(Vec3::splat(wscale))
                        * Mat4::from_translation(-wcenter);
                    obj_draws.push(ObjDrawCmd {
                        mesh_key: wep_key,
                        model: wmodel,
                        tint: [0.30, 0.32, 0.37, 1.0],
                        is_viewmodel: false,
                    });
                }
            }
        }

        // 3D bullet tracer ribbons
        for tr in sim.tracers() {
            let alpha = (tr.ttl / 0.085).clamp(0.15, 1.0);
            push_tracer_ribbon(
                &mut self.world_verts,
                tr.start,
                tr.end,
                cam_pos,
                0.045,
                [tr.color[0], tr.color[1], tr.color[2], alpha],
            );
        }

        // 3D projectiles
        for proj in sim.projectiles() {
            push_unlit_box(
                &mut self.world_verts,
                proj.pos,
                Vec3::splat(0.75),
                [1.0, 0.48, 0.14, 1.0],
            );
        }

        // First-person real weapon OBJ viewmodel
        let scoped_in = weapon.is_some_and(|w| w.has_scope) && local.ads_progress > 0.72;
        let vm_proj = Mat4::perspective_rh(62.0f32.to_radians(), aspect, 0.05, 25.0);
        let mut draw_muzzle_flash = false;
        if !lobby_mode && local.alive && !scoped_in {
            let wep_obj_id = resolve_weapon_obj_id(
                weapon.map(|w| w.name.as_str()).unwrap_or("Assault Rifle"),
            );
            let wep_key = ObjKey::Weapon(wep_obj_id);
            if self.ensure_obj_mesh(wep_key) {
                if let Some(Some(gpu_wep)) = self.obj_cache.get(&wep_key) {
                    let ads = local.ads_progress.clamp(0.0, 1.0);
                    let bob_x = local.walk_phase.cos() * 0.032 * (1.0 - ads * 0.75);
                    let bob_y = local.walk_phase.sin().abs() * 0.028 * (1.0 - ads * 0.75);
                    let kick_z = local.recoil_pitch.abs() * 0.9;
                    let kick_pitch = local.recoil_pitch * 1.8;
                    let reload_tilt = if local.reloading {
                        (local.reload_progress * std::f32::consts::PI).sin() * 0.65
                    } else {
                        0.0
                    };

                    let hip_offset = Vec3::new(0.30, -0.26, -0.68);
                    let ads_offset = Vec3::new(0.0, -0.17, -0.56);
                    let pos = hip_offset.lerp(ads_offset, ads)
                        + Vec3::new(bob_x, -bob_y - reload_tilt * 0.14, kick_z);

                    let ext = (gpu_wep.max - gpu_wep.min).max_element().max(0.01);
                    let scale = 0.96 / ext;
                    let center = (gpu_wep.min + gpu_wep.max) * 0.5;

                    let model = Mat4::from_translation(pos)
                        * Mat4::from_rotation_x(kick_pitch - reload_tilt * 0.5)
                        * Mat4::from_rotation_z(reload_tilt * 0.7)
                        * Mat4::from_rotation_y(-std::f32::consts::FRAC_PI_2)
                        * Mat4::from_scale(Vec3::splat(scale))
                        * Mat4::from_translation(-center);

                    obj_draws.push(ObjDrawCmd {
                        mesh_key: wep_key,
                        model,
                        tint: [0.36, 0.39, 0.44, 1.0],
                        is_viewmodel: true,
                    });

                    if local.muzzle_flash > 0.05 {
                        draw_muzzle_flash = true;
                    }
                }
            }
        }

        // While scoped the viewmodel is hidden, but the shot still blooms at the muzzle line of sight.
        if !lobby_mode && local.alive && scoped_in && local.muzzle_flash > 0.05 {
            draw_muzzle_flash = true;
        }

        // Write OBJ uniforms for every queued OBJ draw
        for (slot, cmd) in obj_draws.iter().enumerate() {
            let Some(Some(gpu_mesh)) = self.obj_cache.get(&cmd.mesh_key) else {
                continue;
            };
            let tex_view = if gpu_mesh.has_tex {
                &gpu_mesh.tex_view
            } else {
                &self.white_tex_view
            };
            if slot >= self.obj_uniform_slots.len() {
                let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("kr_obj_uniform"),
                    size: std::mem::size_of::<ObjUniform>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("kr_obj_bg"),
                    layout: &self.obj_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: buf.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(tex_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&self.obj_sampler),
                        },
                    ],
                });
                self.obj_uniform_slots.push(ObjUniformSlot {
                    buf,
                    bg,
                    bound_key: Some(cmd.mesh_key),
                    bound_has_tex: gpu_mesh.has_tex,
                });
            } else if self.obj_uniform_slots[slot].bound_key != Some(cmd.mesh_key)
                || self.obj_uniform_slots[slot].bound_has_tex != gpu_mesh.has_tex
            {
                let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("kr_obj_bg"),
                    layout: &self.obj_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: self.obj_uniform_slots[slot].buf.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(tex_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&self.obj_sampler),
                        },
                    ],
                });
                self.obj_uniform_slots[slot].bg = bg;
                self.obj_uniform_slots[slot].bound_key = Some(cmd.mesh_key);
                self.obj_uniform_slots[slot].bound_has_tex = gpu_mesh.has_tex;
            }
            let uniform = if cmd.is_viewmodel {
                ObjUniform {
                    view_proj: vm_proj.to_cols_array_2d(),
                    model: cmd.model.to_cols_array_2d(),
                    sun_dir: [0.35, 0.80, 0.48, 0.0],
                    ambient_color: [0.68, 0.72, 0.78, 1.0],
                    light_color: [1.0, 0.96, 0.90, 1.0],
                    fog_color: [0.0, 0.0, 0.0, 1.0],
                    cam_pos: [0.0, 0.0, 0.0, 1.0],
                    tint: cmd.tint,
                    params: [0.0, 1.0, 0.0, if gpu_mesh.has_tex { 1.0 } else { 0.0 }],
                }
            } else {
                ObjUniform {
                    view_proj: view_proj.to_cols_array_2d(),
                    model: cmd.model.to_cols_array_2d(),
                    sun_dir: [map.sun_dir.x, map.sun_dir.y, map.sun_dir.z, 0.0],
                    ambient_color: [map.ambient_color[0], map.ambient_color[1], map.ambient_color[2], 1.0],
                    light_color: [map.light_color[0], map.light_color[1], map.light_color[2], 1.0],
                    fog_color: [map.fog_color[0], map.fog_color[1], map.fog_color[2], 1.0],
                    cam_pos: [cam_pos.x, cam_pos.y, cam_pos.z, 1.0],
                    tint: cmd.tint,
                    params: [fog_start, fog_end, 1.0, if gpu_mesh.has_tex { 1.0 } else { 0.0 }],
                }
            };
            self.queue.write_buffer(&self.obj_uniform_slots[slot].buf, 0, bytemuck::bytes_of(&uniform));
        }

        // Preload any lazy class/weapon icons referenced by UI
        for img in &ui.images {
            self.ensure_ui_texture(img.tex);
        }

        // Build 2D UI buffers
        self.ui_verts.clear();
        self.ui_bg_tex_verts.clear();
        self.ui_fg_tex_verts.clear();
        self.bg_tex_batches.clear();
        self.fg_tex_batches.clear();
        self.font_verts.clear();

        let w = self.width as f32;
        let h = self.height as f32;
        let inv_w = 2.0 / w.max(1.0);
        let inv_h = 2.0 / h.max(1.0);

        for q in &ui.quads {
            push_ui_rect(&mut self.ui_verts, q.x, q.y, q.w, q.h, q.color, inv_w, inv_h);
        }

        for img in &ui.images {
            if !self.ui_textures.get(&img.tex).is_some_and(|v| v.is_some()) {
                continue;
            }
            if matches!(img.tex, UiTextureId::Blood) {
                let start = self.ui_bg_tex_verts.len() as u32;
                push_ui_tex_quad(&mut self.ui_bg_tex_verts, img, inv_w, inv_h);
                self.bg_tex_batches.push(TexDrawBatch {
                    tex_id: img.tex,
                    start_vert: start,
                    vert_count: 6,
                });
            } else {
                let start = self.ui_fg_tex_verts.len() as u32;
                push_ui_tex_quad(&mut self.ui_fg_tex_verts, img, inv_w, inv_h);
                self.fg_tex_batches.push(TexDrawBatch {
                    tex_id: img.tex,
                    start_vert: start,
                    vert_count: 6,
                });
            }
        }

        // Real muzflash.png sprite right over the weapon muzzle when firing
        if draw_muzzle_flash && self.ui_textures.get(&UiTextureId::MuzFlash).is_some_and(|v| v.is_some()) {
            let ads = local.ads_progress.clamp(0.0, 1.0);
            let fx = (w * 0.62).lerp_to(w * 0.5, ads);
            let fy = (h * 0.64).lerp_to(h * 0.56, ads);
            let size = (110.0 + local.muzzle_flash * 70.0) * (1.0 - ads * 0.35);
            let start = self.ui_fg_tex_verts.len() as u32;
            let flash_img = UiImage {
                x: fx - size * 0.5,
                y: fy - size * 0.5,
                w: size,
                h: size,
                tex: UiTextureId::MuzFlash,
                tint: [1.0, 0.96, 0.85, local.muzzle_flash.clamp(0.0, 1.0)],
            };
            push_ui_tex_quad(&mut self.ui_fg_tex_verts, &flash_img, inv_w, inv_h);
            self.fg_tex_batches.push(TexDrawBatch {
                tex_id: UiTextureId::MuzFlash,
                start_vert: start,
                vert_count: 6,
            });
        }

        // Real fontdue glyph quads when TTF assets are present, or embedded 8x8 ASCII
        // bitmap font quads from `kr_console::font` as the zero-asset fallback.
        if self.font_atlas.has_ttf {
            for t in &ui.texts {
                let (glyphs, base_px, ascent) = match t.font_kind {
                    UiFont::OdeToIdleGaming => (&self.font_atlas.ode_glyphs, ODE_BASE_PX, self.font_atlas.ode_ascent),
                    UiFont::ChakraPetch => (&self.font_atlas.chakra_glyphs, CHAKRA_BASE_PX, self.font_atlas.chakra_ascent),
                };
                let px_size = (t.scale * 8.5).max(8.0);
                let ratio = px_size / base_px;
                if t.shadow {
                    let shadow_col = [0.0, 0.0, 0.0, (t.color[3] * 0.88).clamp(0.0, 1.0)];
                    push_font_text(
                        &mut self.font_verts,
                        glyphs,
                        ascent,
                        ratio,
                        t.x + 2.0,
                        t.y + 2.0,
                        &t.text,
                        shadow_col,
                        inv_w,
                        inv_h,
                    );
                }
                push_font_text(
                    &mut self.font_verts,
                    glyphs,
                    ascent,
                    ratio,
                    t.x,
                    t.y,
                    &t.text,
                    t.color,
                    inv_w,
                    inv_h,
                );
            }
        } else {
            let mut bitmap_quads = Vec::new();
            for t in &ui.texts {
                let scale = t.scale.max(1.0);
                if t.shadow {
                    let shadow_col = [0.0, 0.0, 0.0, (t.color[3] * 0.88).clamp(0.0, 1.0)];
                    bitmap_quads.clear();
                    kr_console::font::emit_text_quads(
                        &t.text,
                        t.x + 1.0,
                        t.y + 1.0,
                        scale,
                        shadow_col,
                        &mut bitmap_quads,
                    );
                    for q in &bitmap_quads {
                        push_ui_rect(&mut self.ui_verts, q.x, q.y, q.w, q.h, q.color, inv_w, inv_h);
                    }
                }
                bitmap_quads.clear();
                kr_console::font::emit_text_quads(
                    &t.text,
                    t.x,
                    t.y,
                    scale,
                    t.color,
                    &mut bitmap_quads,
                );
                for q in &bitmap_quads {
                    push_ui_rect(&mut self.ui_verts, q.x, q.y, q.w, q.h, q.color, inv_w, inv_h);
                }
            }
        }

        // Ensure vertex buffers fit and upload
        ensure_and_write_vb(
            &self.device,
            &self.queue,
            &mut self.world_vb,
            &mut self.world_vb_cap,
            "kr_world_vb",
            &self.world_verts,
        );
        ensure_and_write_vb(
            &self.device,
            &self.queue,
            &mut self.ui_vb,
            &mut self.ui_vb_cap,
            "kr_ui_vb",
            &self.ui_verts,
        );
        ensure_and_write_vb(
            &self.device,
            &self.queue,
            &mut self.ui_bg_tex_vb,
            &mut self.ui_bg_tex_vb_cap,
            "kr_ui_bg_tex_vb",
            &self.ui_bg_tex_verts,
        );
        ensure_and_write_vb(
            &self.device,
            &self.queue,
            &mut self.ui_fg_tex_vb,
            &mut self.ui_fg_tex_vb_cap,
            "kr_ui_fg_tex_vb",
            &self.ui_fg_tex_verts,
        );
        ensure_and_write_vb(
            &self.device,
            &self.queue,
            &mut self.font_vb,
            &mut self.font_vb_cap,
            "kr_font_vb",
            &self.font_verts,
        );

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kr_frame_encoder"),
            });

        // Pass 1: Sky background
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kr_sky_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: map.sky_horizon[0] as f64,
                            g: map.sky_horizon[1] as f64,
                            b: map.sky_horizon[2] as f64,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.sky_pipeline);
            pass.set_bind_group(0, &self.sky_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        // Pass 2: 3D World (cached static arena geometry + dynamic entities/tracers/HP bars)
        if self.static_world_vert_count > 0 || !self.world_verts.is_empty() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kr_world_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.world_pipeline);
            pass.set_bind_group(0, &self.world_bind_group, &[]);
            if self.static_world_vert_count > 0 {
                pass.set_vertex_buffer(0, self.static_world_vb.slice(..));
                pass.draw(0..self.static_world_vert_count as u32, 0..1);
            }
            if !self.world_verts.is_empty() {
                pass.set_vertex_buffer(0, self.world_vb.slice(..));
                pass.draw(0..self.world_verts.len() as u32, 0..1);
            }
        }

        // Pass 3: World-space real OBJ meshes (third-person players + lobby character preview)
        let has_world_objs = obj_draws.iter().any(|c| !c.is_viewmodel);
        if has_world_objs {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kr_obj_world_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.obj_pipeline);
            for (slot, cmd) in obj_draws.iter().enumerate() {
                if cmd.is_viewmodel {
                    continue;
                }
                if let Some(Some(gpu_mesh)) = self.obj_cache.get(&cmd.mesh_key) {
                    pass.set_bind_group(0, &self.obj_uniform_slots[slot].bg, &[]);
                    pass.set_vertex_buffer(0, gpu_mesh.vb.slice(..));
                    pass.set_index_buffer(gpu_mesh.ib.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..gpu_mesh.index_count, 0, 0..1);
                }
            }
        }

        // Pass 4: First-person weapon OBJ viewmodel (cleared depth so weapon never clips walls)
        let has_vm_objs = obj_draws.iter().any(|c| c.is_viewmodel);
        if has_vm_objs {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kr_obj_vm_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.obj_pipeline);
            for (slot, cmd) in obj_draws.iter().enumerate() {
                if !cmd.is_viewmodel {
                    continue;
                }
                if let Some(Some(gpu_mesh)) = self.obj_cache.get(&cmd.mesh_key) {
                    pass.set_bind_group(0, &self.obj_uniform_slots[slot].bg, &[]);
                    pass.set_vertex_buffer(0, gpu_mesh.vb.slice(..));
                    pass.set_index_buffer(gpu_mesh.ib.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..gpu_mesh.index_count, 0, 0..1);
                }
            }
        }

        // Pass 5: 2D UI (blood vignette -> solid rects -> UI sprites/logo/icons -> TTF font atlas)
        if !self.bg_tex_batches.is_empty()
            || !self.ui_verts.is_empty()
            || !self.fg_tex_batches.is_empty()
            || !self.font_verts.is_empty()
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kr_ui_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            if !self.bg_tex_batches.is_empty() {
                pass.set_pipeline(&self.ui_tex_pipeline);
                pass.set_vertex_buffer(0, self.ui_bg_tex_vb.slice(..));
                for b in &self.bg_tex_batches {
                    if let Some(Some(bg)) = self.ui_textures.get(&b.tex_id) {
                        pass.set_bind_group(0, bg, &[]);
                        pass.draw(b.start_vert..(b.start_vert + b.vert_count), 0..1);
                    }
                }
            }

            if !self.ui_verts.is_empty() {
                pass.set_pipeline(&self.ui_pipeline);
                pass.set_vertex_buffer(0, self.ui_vb.slice(..));
                pass.draw(0..self.ui_verts.len() as u32, 0..1);
            }

            if !self.fg_tex_batches.is_empty() {
                pass.set_pipeline(&self.ui_tex_pipeline);
                pass.set_vertex_buffer(0, self.ui_fg_tex_vb.slice(..));
                for b in &self.fg_tex_batches {
                    if let Some(Some(bg)) = self.ui_textures.get(&b.tex_id) {
                        pass.set_bind_group(0, bg, &[]);
                        pass.draw(b.start_vert..(b.start_vert + b.vert_count), 0..1);
                    }
                }
            }

            if !self.font_verts.is_empty() {
                pass.set_pipeline(&self.ui_tex_pipeline);
                pass.set_bind_group(0, &self.font_atlas.bind_group, &[]);
                pass.set_vertex_buffer(0, self.font_vb.slice(..));
                pass.draw(0..self.font_verts.len() as u32, 0..1);
            }
        }

        self.queue.submit(Some(encoder.finish()));
    }
}

trait FloatLerp {
    fn lerp_to(self, other: f32, t: f32) -> f32;
}
impl FloatLerp for f32 {
    fn lerp_to(self, other: f32, t: f32) -> f32 {
        self + (other - self) * t
    }
}

fn create_real_map_texture_array(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    let fallback = load_map_texture("wall_0.png")
        .map(|img| resize_rgba_bilinear(&img, MAP_TEX_SIZE, MAP_TEX_SIZE))
        .unwrap_or_else(|_| vec![220u8; (MAP_TEX_SIZE * MAP_TEX_SIZE * 4) as usize]);

    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kr_real_map_tex_array"),
        size: wgpu::Extent3d {
            width: MAP_TEX_SIZE,
            height: MAP_TEX_SIZE,
            depth_or_array_layers: MAP_TEX_LAYERS,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });

    for (layer, name) in MAP_LAYER_FILES.iter().enumerate() {
        let pixels = load_map_texture(name)
            .map(|img| resize_rgba_bilinear(&img, MAP_TEX_SIZE, MAP_TEX_SIZE))
            .unwrap_or_else(|_| fallback.clone());
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer as u32,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(MAP_TEX_SIZE * 4),
                rows_per_image: Some(MAP_TEX_SIZE),
            },
            wgpu::Extent3d {
                width: MAP_TEX_SIZE,
                height: MAP_TEX_SIZE,
                depth_or_array_layers: 1,
            },
        );
    }

    tex.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    })
}

fn resize_rgba_bilinear(src: &RgbaImageData, dst_w: u32, dst_h: u32) -> Vec<u8> {
    if src.width == dst_w && src.height == dst_h {
        return src.rgba.clone();
    }
    let mut out = vec![255u8; (dst_w * dst_h * 4) as usize];
    let sw = src.width.max(1) as f32;
    let sh = src.height.max(1) as f32;
    for y in 0..dst_h {
        let sy = ((y as f32 + 0.5) * sh / dst_h as f32 - 0.5).clamp(0.0, sw.max(sh) - 1.0);
        let y0 = sy.floor() as u32;
        let y1 = (y0 + 1).min(src.height - 1);
        let fy = sy - y0 as f32;
        for x in 0..dst_w {
            let sx = ((x as f32 + 0.5) * sw / dst_w as f32 - 0.5).clamp(0.0, sw - 1.0);
            let x0 = sx.floor() as u32;
            let x1 = (x0 + 1).min(src.width - 1);
            let fx = sx - x0 as f32;

            let dst_idx = ((y * dst_w + x) * 4) as usize;
            let i00 = ((y0 * src.width + x0) * 4) as usize;
            let i10 = ((y0 * src.width + x1) * 4) as usize;
            let i01 = ((y1 * src.width + x0) * 4) as usize;
            let i11 = ((y1 * src.width + x1) * 4) as usize;
            for c in 0..4 {
                let top = src.rgba[i00 + c] as f32 * (1.0 - fx) + src.rgba[i10 + c] as f32 * fx;
                let bot = src.rgba[i01 + c] as f32 * (1.0 - fx) + src.rgba[i11 + c] as f32 * fx;
                out[dst_idx + c] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

fn load_ui_texture_bind_group(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    bgl: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    tid: UiTextureId,
) -> Option<wgpu::BindGroup> {
    let img = match tid {
        UiTextureId::Logo => load_ui_icon("logo_10.webp.png"),
        UiTextureId::Timer => load_ui_icon("timer.png"),
        UiTextureId::Hp => load_ui_icon("hp_0.png"),
        UiTextureId::Ammo => load_ui_icon("ammo_0.png"),
        UiTextureId::Skull => load_ui_icon("skull_0.png"),
        UiTextureId::Blood => load_ui_icon("blood.png"),
        UiTextureId::MuzFlash => load_ui_icon("muzflash.png"),
        UiTextureId::ClassIcon(id) => load_class_icon(id as i32),
        UiTextureId::WeaponIcon(id) => load_weapon_texture(id as i32),
    }
    .ok()?;

    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kr_ui_sprite_tex"),
        size: wgpu::Extent3d {
            width: img.width,
            height: img.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &img.rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(img.width * 4),
            rows_per_image: Some(img.height),
        },
        wgpu::Extent3d {
            width: img.width,
            height: img.height,
            depth_or_array_layers: 1,
        },
    );
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("kr_ui_sprite_bg"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    }))
}

fn build_font_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    bgl: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
) -> FontAtlas {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let ode_res = std::fs::read(font_path_from_env("ODE_FONT_PATH", DEFAULT_ODE_FONT_PATH));
        let chakra_res = std::fs::read(font_path_from_env("CHAKRA_FONT_PATH", DEFAULT_CHAKRA_FONT_PATH));
        if let (Ok(ode_bytes), Ok(chakra_bytes)) = (ode_res, chakra_res) {
            if let Some(atlas) = build_font_atlas_from_bytes(
                device,
                queue,
                bgl,
                sampler,
                &ode_bytes,
                &chakra_bytes,
            ) {
                return atlas;
            }
        }
    }
    build_empty_font_atlas(device, queue, bgl, sampler)
}

fn build_empty_font_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    bgl: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
) -> FontAtlas {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kr_font_atlas_fallback"),
        size: wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &[0u8, 0, 0, 0],
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4),
            rows_per_image: Some(1),
        },
        wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("kr_font_atlas_fallback_bg"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    });
    FontAtlas {
        bind_group,
        ode_glyphs: HashMap::new(),
        chakra_glyphs: HashMap::new(),
        ode_ascent: ODE_BASE_PX * 0.8,
        chakra_ascent: CHAKRA_BASE_PX * 0.8,
        has_ttf: false,
    }
}

fn build_font_atlas_from_bytes(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    bgl: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    ode_bytes: &[u8],
    chakra_bytes: &[u8],
) -> Option<FontAtlas> {
    let ode_font = Font::from_bytes(ode_bytes, FontSettings::default()).ok()?;
    let chakra_font = Font::from_bytes(chakra_bytes, FontSettings::default()).ok()?;

    let mut atlas = vec![0u8; (FONT_ATLAS_SIZE * FONT_ATLAS_SIZE * 4) as usize];
    let mut pen_x = 2u32;
    let mut pen_y = 2u32;
    let mut row_h = 0u32;

    let mut ode_glyphs = HashMap::new();
    pack_font_glyphs(
        &ode_font,
        ODE_BASE_PX,
        &mut atlas,
        &mut pen_x,
        &mut pen_y,
        &mut row_h,
        &mut ode_glyphs,
    );

    let mut chakra_glyphs = HashMap::new();
    pack_font_glyphs(
        &chakra_font,
        CHAKRA_BASE_PX,
        &mut atlas,
        &mut pen_x,
        &mut pen_y,
        &mut row_h,
        &mut chakra_glyphs,
    );

    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kr_font_atlas"),
        size: wgpu::Extent3d {
            width: FONT_ATLAS_SIZE,
            height: FONT_ATLAS_SIZE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &atlas,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(FONT_ATLAS_SIZE * 4),
            rows_per_image: Some(FONT_ATLAS_SIZE),
        },
        wgpu::Extent3d {
            width: FONT_ATLAS_SIZE,
            height: FONT_ATLAS_SIZE,
            depth_or_array_layers: 1,
        },
    );
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("kr_font_atlas_bg"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    });

    let ode_ascent = ode_font
        .horizontal_line_metrics(ODE_BASE_PX)
        .map(|m| m.ascent)
        .unwrap_or(ODE_BASE_PX * 0.8);
    let chakra_ascent = chakra_font
        .horizontal_line_metrics(CHAKRA_BASE_PX)
        .map(|m| m.ascent)
        .unwrap_or(CHAKRA_BASE_PX * 0.8);

    Some(FontAtlas {
        bind_group,
        ode_glyphs,
        chakra_glyphs,
        ode_ascent,
        chakra_ascent,
        has_ttf: true,
    })
}

fn pack_font_glyphs(
    font: &Font,
    px: f32,
    atlas: &mut [u8],
    pen_x: &mut u32,
    pen_y: &mut u32,
    row_h: &mut u32,
    out: &mut HashMap<char, BakedGlyph>,
) {
    let inv = 1.0 / (FONT_ATLAS_SIZE as f32);
    for byte in 32u8..=126u8 {
        let ch = byte as char;
        let (metrics, bitmap) = font.rasterize(ch, px);
        let gw = metrics.width as u32;
        let gh = metrics.height as u32;

        if gw > 0 && gh > 0 {
            if *pen_x + gw + 2 >= FONT_ATLAS_SIZE {
                *pen_x = 2;
                *pen_y += *row_h + 2;
                *row_h = 0;
            }
            if *pen_y + gh + 2 >= FONT_ATLAS_SIZE {
                break;
            }
            for row in 0..gh {
                for col in 0..gw {
                    let a = bitmap[(row * gw + col) as usize];
                    let idx = (((*pen_y + row) * FONT_ATLAS_SIZE + (*pen_x + col)) * 4) as usize;
                    atlas[idx] = 255;
                    atlas[idx + 1] = 255;
                    atlas[idx + 2] = 255;
                    atlas[idx + 3] = a;
                }
            }
            out.insert(
                ch,
                BakedGlyph {
                    uv_min: [*pen_x as f32 * inv, *pen_y as f32 * inv],
                    uv_max: [(*pen_x + gw) as f32 * inv, (*pen_y + gh) as f32 * inv],
                    xmin: metrics.xmin as f32,
                    ymin: metrics.ymin as f32,
                    width: gw as f32,
                    height: gh as f32,
                    advance: metrics.advance_width,
                },
            );
            *pen_x += gw + 2;
            if gh > *row_h {
                *row_h = gh;
            }
        } else {
            out.insert(
                ch,
                BakedGlyph {
                    uv_min: [0.0, 0.0],
                    uv_max: [0.0, 0.0],
                    xmin: 0.0,
                    ymin: 0.0,
                    width: 0.0,
                    height: 0.0,
                    advance: metrics.advance_width,
                },
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn push_font_text(
    out: &mut Vec<UiTexVertex>,
    glyphs: &HashMap<char, BakedGlyph>,
    ascent: f32,
    ratio: f32,
    x: f32,
    y: f32,
    text: &str,
    color: [f32; 4],
    inv_w: f32,
    inv_h: f32,
) {
    let mut pen_x = x;
    let baseline_y = y + ascent * ratio;
    for ch in text.chars() {
        let Some(g) = glyphs.get(&ch).or_else(|| glyphs.get(&ch.to_ascii_uppercase())) else {
            pen_x += 12.0 * ratio;
            continue;
        };
        if g.width > 0.0 && g.height > 0.0 {
            let gx = pen_x + g.xmin * ratio;
            let gy = baseline_y - (g.ymin + g.height) * ratio;
            let gw = g.width * ratio;
            let gh = g.height * ratio;
            let x0 = gx * inv_w - 1.0;
            let x1 = (gx + gw) * inv_w - 1.0;
            let y0 = 1.0 - gy * inv_h;
            let y1 = 1.0 - (gy + gh) * inv_h;
            let [u0, v0] = g.uv_min;
            let [u1, v1] = g.uv_max;
            out.extend_from_slice(&[
                UiTexVertex { pos_ndc: [x0, y0], uv: [u0, v0], color },
                UiTexVertex { pos_ndc: [x0, y1], uv: [u0, v1], color },
                UiTexVertex { pos_ndc: [x1, y1], uv: [u1, v1], color },
                UiTexVertex { pos_ndc: [x0, y0], uv: [u0, v0], color },
                UiTexVertex { pos_ndc: [x1, y1], uv: [u1, v1], color },
                UiTexVertex { pos_ndc: [x1, y0], uv: [u1, v0], color },
            ]);
        }
        pen_x += g.advance * ratio;
    }
}

fn push_ui_rect(
    out: &mut Vec<UiVertex>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: [f32; 4],
    inv_w: f32,
    inv_h: f32,
) {
    let x0 = x * inv_w - 1.0;
    let x1 = (x + w) * inv_w - 1.0;
    let y0 = 1.0 - y * inv_h;
    let y1 = 1.0 - (y + h) * inv_h;
    out.extend_from_slice(&[
        UiVertex { pos_ndc: [x0, y0], color },
        UiVertex { pos_ndc: [x0, y1], color },
        UiVertex { pos_ndc: [x1, y1], color },
        UiVertex { pos_ndc: [x0, y0], color },
        UiVertex { pos_ndc: [x1, y1], color },
        UiVertex { pos_ndc: [x1, y0], color },
    ]);
}

fn push_ui_tex_quad(out: &mut Vec<UiTexVertex>, img: &UiImage, inv_w: f32, inv_h: f32) {
    let x0 = img.x * inv_w - 1.0;
    let x1 = (img.x + img.w) * inv_w - 1.0;
    let y0 = 1.0 - img.y * inv_h;
    let y1 = 1.0 - (img.y + img.h) * inv_h;
    let color = img.tint;
    out.extend_from_slice(&[
        UiTexVertex { pos_ndc: [x0, y0], uv: [0.0, 0.0], color },
        UiTexVertex { pos_ndc: [x0, y1], uv: [0.0, 1.0], color },
        UiTexVertex { pos_ndc: [x1, y1], uv: [1.0, 1.0], color },
        UiTexVertex { pos_ndc: [x0, y0], uv: [0.0, 0.0], color },
        UiTexVertex { pos_ndc: [x1, y1], uv: [1.0, 1.0], color },
        UiTexVertex { pos_ndc: [x1, y0], uv: [1.0, 0.0], color },
    ]);
}

fn upload_obj_mesh(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mesh: &ObjMesh,
    tex_opt: Option<&RgbaImageData>,
    fallback_view: &wgpu::TextureView,
) -> GpuObjMesh {
    let verts: Vec<ObjVertex> = mesh
        .vertices
        .iter()
        .map(|v| ObjVertex {
            pos: v.pos,
            normal: v.normal,
            uv: v.uv,
        })
        .collect();
    let vb = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("kr_obj_vb"),
        size: (verts.len() * std::mem::size_of::<ObjVertex>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&vb, 0, bytemuck::cast_slice(&verts));

    let ib = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("kr_obj_ib"),
        size: (mesh.indices.len() * std::mem::size_of::<u32>()) as u64,
        usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&ib, 0, bytemuck::cast_slice(&mesh.indices));

    let (has_tex, tex_view) = if let Some(img) = tex_opt {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kr_obj_tex"),
            size: wgpu::Extent3d {
                width: img.width,
                height: img.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &img.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(img.width * 4),
                rows_per_image: Some(img.height),
            },
            wgpu::Extent3d {
                width: img.width,
                height: img.height,
                depth_or_array_layers: 1,
            },
        );
        (true, tex.create_view(&wgpu::TextureViewDescriptor::default()))
    } else {
        (false, fallback_view.clone())
    };

    GpuObjMesh {
        vb,
        ib,
        index_count: mesh.indices.len() as u32,
        min: mesh.min,
        max: mesh.max,
        has_tex,
        tex_view,
    }
}

fn player_tint(p: &EntitySnapshot, is_enemy: bool) -> [f32; 4] {
    let flash = p.hit_flash.clamp(0.0, 1.0);
    let base = match p.team {
        Team::Blue => [0.28, 0.56, 0.94],
        Team::Red => [0.92, 0.28, 0.28],
        Team::None => {
            if is_enemy {
                let palette = [
                    [0.90, 0.34, 0.28],
                    [0.30, 0.76, 0.50],
                    [0.86, 0.54, 0.22],
                    [0.62, 0.38, 0.88],
                ];
                palette[p.class_index % palette.len()]
            } else {
                [0.28, 0.62, 0.96]
            }
        }
    };
    [
        base[0] + (1.0 - base[0]) * flash,
        base[1] + (0.9 - base[1]) * flash,
        base[2] + (0.9 - base[2]) * flash,
        1.0,
    ]
}

const LOBBY_ORBIT_RADIUS: f32 = 24.0;
const LOBBY_ORBIT_HEIGHT: f32 = 9.0;
const LOBBY_MIN_RADIUS: f32 = 6.0;

/// Distance along `dir` (unit) from `origin`, up to `max_dist`, before a collidable map box
/// blocks the ray, minus a 1.5 unit margin. Returns `max_dist` when the ray is clear.
fn lobby_ray_clearance(map: &ArenaMap, origin: Vec3, dir: Vec3, max_dist: f32) -> f32 {
    let mut nearest = max_dist + 1.5;
    for b in map.boxes.iter().filter(|b| b.collidable) {
        let mut t0 = 0.0f32;
        let mut t1 = nearest;
        let mut hit = true;
        for axis in 0..3 {
            let (o, d, lo, hi) = (origin[axis], dir[axis], b.min[axis], b.max[axis]);
            if d.abs() < 1e-6 {
                if o < lo || o > hi {
                    hit = false;
                    break;
                }
            } else {
                let (ta, tb) = ((lo - o) / d, (hi - o) / d);
                t0 = t0.max(ta.min(tb));
                t1 = t1.min(ta.max(tb));
                if t0 > t1 {
                    hit = false;
                    break;
                }
            }
        }
        if hit && t0 > 0.0 {
            nearest = nearest.min(t0);
        }
    }
    (nearest - 1.5).min(max_dist)
}

fn build_arena_geometry(map: &ArenaMap, out: &mut Vec<WorldVertex>) {
    for b in &map.boxes {
        push_map_box(out, b);
    }
    for r in &map.ramps {
        push_map_ramp(out, r);
    }
}

fn tex_id_to_layer(tex_id: u32) -> f32 {
    (tex_id % MAP_TEX_LAYERS) as f32
}

fn push_map_box(out: &mut Vec<WorldVertex>, b: &MapBox) {
    let layer = tex_id_to_layer(b.tex_id);
    let uv_scale = 1.0 / 24.0;
    let col = [b.color[0], b.color[1], b.color[2], 1.0];
    let min = b.min;
    let max = b.max;
    let dx = (max.x - min.x).abs();
    let dy = (max.y - min.y).abs();
    let dz = (max.z - min.z).abs();
    let fm = b.face_mask;

    // Bit 0: +X, Bit 1: -X, Bit 2: +Y, Bit 3: -Y, Bit 4: +Z, Bit 5: -Z
    if (fm & (1 << 2)) != 0 {
        push_quad(
            out,
            Vec3::new(min.x, max.y, max.z),
            Vec3::new(max.x, max.y, max.z),
            Vec3::new(max.x, max.y, min.z),
            Vec3::new(min.x, max.y, min.z),
            Vec3::Y,
            [dx * uv_scale, dz * uv_scale],
            col,
            layer,
        );
    }
    if (fm & (1 << 3)) != 0 {
        push_quad(
            out,
            Vec3::new(min.x, min.y, min.z),
            Vec3::new(max.x, min.y, min.z),
            Vec3::new(max.x, min.y, max.z),
            Vec3::new(min.x, min.y, max.z),
            Vec3::NEG_Y,
            [dx * uv_scale, dz * uv_scale],
            col,
            layer,
        );
    }
    if (fm & (1 << 4)) != 0 {
        push_quad(
            out,
            Vec3::new(min.x, min.y, max.z),
            Vec3::new(max.x, min.y, max.z),
            Vec3::new(max.x, max.y, max.z),
            Vec3::new(min.x, max.y, max.z),
            Vec3::Z,
            [dx * uv_scale, dy * uv_scale],
            col,
            layer,
        );
    }
    if (fm & (1 << 5)) != 0 {
        push_quad(
            out,
            Vec3::new(max.x, min.y, min.z),
            Vec3::new(min.x, min.y, min.z),
            Vec3::new(min.x, max.y, min.z),
            Vec3::new(max.x, max.y, min.z),
            Vec3::NEG_Z,
            [dx * uv_scale, dy * uv_scale],
            col,
            layer,
        );
    }
    if (fm & (1 << 0)) != 0 {
        push_quad(
            out,
            Vec3::new(max.x, min.y, max.z),
            Vec3::new(max.x, min.y, min.z),
            Vec3::new(max.x, max.y, min.z),
            Vec3::new(max.x, max.y, max.z),
            Vec3::X,
            [dz * uv_scale, dy * uv_scale],
            col,
            layer,
        );
    }
    if (fm & (1 << 1)) != 0 {
        push_quad(
            out,
            Vec3::new(min.x, min.y, min.z),
            Vec3::new(min.x, min.y, max.z),
            Vec3::new(min.x, max.y, max.z),
            Vec3::new(min.x, max.y, min.z),
            Vec3::NEG_X,
            [dz * uv_scale, dy * uv_scale],
            col,
            layer,
        );
    }
}

fn push_map_ramp(out: &mut Vec<WorldVertex>, r: &MapRamp) {
    let layer = tex_id_to_layer(r.tex_id);
    let col = [r.color[0], r.color[1], r.color[2], 1.0];
    let uv_scale = 1.0 / 24.0;
    let min = r.min;
    let max = r.max;

    let (lo0, lo1, hi0, hi1, back0, back1) = if r.high_dir.x.abs() >= r.high_dir.z.abs() {
        if r.high_dir.x >= 0.0 {
            (
                Vec3::new(min.x, min.y, min.z),
                Vec3::new(min.x, min.y, max.z),
                Vec3::new(max.x, max.y, min.z),
                Vec3::new(max.x, max.y, max.z),
                Vec3::new(max.x, min.y, min.z),
                Vec3::new(max.x, min.y, max.z),
            )
        } else {
            (
                Vec3::new(max.x, min.y, max.z),
                Vec3::new(max.x, min.y, min.z),
                Vec3::new(min.x, max.y, max.z),
                Vec3::new(min.x, max.y, min.z),
                Vec3::new(min.x, min.y, max.z),
                Vec3::new(min.x, min.y, min.z),
            )
        }
    } else if r.high_dir.z >= 0.0 {
        (
            Vec3::new(max.x, min.y, min.z),
            Vec3::new(min.x, min.y, min.z),
            Vec3::new(max.x, max.y, max.z),
            Vec3::new(min.x, max.y, max.z),
            Vec3::new(max.x, min.y, max.z),
            Vec3::new(min.x, min.y, max.z),
        )
    } else {
        (
            Vec3::new(min.x, min.y, max.z),
            Vec3::new(max.x, min.y, max.z),
            Vec3::new(min.x, max.y, min.z),
            Vec3::new(max.x, max.y, min.z),
            Vec3::new(min.x, min.y, min.z),
            Vec3::new(max.x, min.y, min.z),
        )
    };

    let slope_len = (hi0 - lo0).length() * uv_scale;
    let width_len = (lo1 - lo0).length() * uv_scale;
    let height_len = (max.y - min.y).abs() * uv_scale;

    let mut slope_n = (lo1 - lo0).cross(hi0 - lo0).normalize_or_zero();
    if slope_n.y < 0.0 {
        slope_n = -slope_n;
        push_quad(out, lo0, hi0, hi1, lo1, slope_n, [slope_len, width_len], col, layer);
    } else {
        push_quad(out, lo0, lo1, hi1, hi0, slope_n, [width_len, slope_len], col, layer);
    }

    let back_n = (hi0 - back0).cross(back1 - back0).normalize_or_zero();
    push_quad(out, back0, hi0, hi1, back1, back_n, [height_len, width_len], col, layer);
    push_tri_auto_normal(out, lo0, back0, hi0, col, layer);
    push_tri_auto_normal(out, lo1, hi1, back1, col, layer);
}

fn resolve_weapon_obj_id(weapon_name: &str) -> i32 {
    let lc = weapon_name.to_ascii_lowercase();
    if lc.contains("sniper") {
        1
    } else if lc.contains("assault") {
        2
    } else if lc.contains("pistol") {
        3
    } else if lc.contains("smg") {
        4
    } else if lc.contains("revolver") {
        5
    } else if lc.contains("shotgun") {
        6
    } else if lc.contains("lmg") || lc.contains("machine gun") {
        7
    } else if lc.contains("semi") {
        8
    } else if lc.contains("rocket") {
        9
    } else if lc.contains("uzi") {
        10
    } else if lc.contains("deagle") || lc.contains("desert") {
        11
    } else if lc.contains("blaster") {
        12
    } else if lc.contains("knife") || lc.contains("fists") {
        13
    } else {
        2
    }
}

fn push_articulated_box(
    out: &mut Vec<WorldVertex>,
    model: Mat4,
    half: Vec3,
    color: [f32; 4],
) {
    let faces: [([Vec3; 4], Vec3); 6] = [
        ([Vec3::new(-half.x, half.y, half.z), Vec3::new(half.x, half.y, half.z), Vec3::new(half.x, half.y, -half.z), Vec3::new(-half.x, half.y, -half.z)], Vec3::Y),
        ([Vec3::new(-half.x, -half.y, -half.z), Vec3::new(half.x, -half.y, -half.z), Vec3::new(half.x, -half.y, half.z), Vec3::new(-half.x, -half.y, half.z)], Vec3::NEG_Y),
        ([Vec3::new(-half.x, -half.y, half.z), Vec3::new(half.x, -half.y, half.z), Vec3::new(half.x, half.y, half.z), Vec3::new(-half.x, half.y, half.z)], Vec3::Z),
        ([Vec3::new(half.x, -half.y, -half.z), Vec3::new(-half.x, -half.y, -half.z), Vec3::new(-half.x, half.y, -half.z), Vec3::new(half.x, half.y, -half.z)], Vec3::NEG_Z),
        ([Vec3::new(half.x, -half.y, half.z), Vec3::new(half.x, -half.y, -half.z), Vec3::new(half.x, half.y, -half.z), Vec3::new(half.x, half.y, half.z)], Vec3::X),
        ([Vec3::new(-half.x, -half.y, -half.z), Vec3::new(-half.x, -half.y, half.z), Vec3::new(-half.x, half.y, half.z), Vec3::new(-half.x, half.y, -half.z)], Vec3::NEG_X),
    ];
    for (corners, n) in faces {
        let p0 = model.transform_point3(corners[0]);
        let p1 = model.transform_point3(corners[1]);
        let p2 = model.transform_point3(corners[2]);
        let p3 = model.transform_point3(corners[3]);
        let wn = model.transform_vector3(n).normalize_or_zero();
        // Use layer 0.0 (lit) with flat color modulated smoothly by scene sun & ambient
        let shade = (wn.y * 0.16 + wn.dot(Vec3::new(0.4, 0.7, 0.5)).max(0.0) * 0.34 + 0.62).clamp(0.42, 1.15);
        let shaded = [
            (color[0] * shade).clamp(0.0, 1.0),
            (color[1] * shade).clamp(0.0, 1.0),
            (color[2] * shade).clamp(0.0, 1.0),
            color[3],
        ];
        push_quad(out, p0, p1, p2, p3, wn, [1.0, 1.0], shaded, -1.0);
    }
}

fn push_articulated_player(
    out: &mut Vec<WorldVertex>,
    p: &EntitySnapshot,
    torso_col: [f32; 4],
    squat: f32,
) {
    let root = Mat4::from_translation(p.pos) * Mat4::from_rotation_y(p.yaw);
    let leg_h = 4.2 * squat;
    let torso_h = 3.8 * squat;
    let head_y = leg_h + torso_h + 1.45;
    let swing = p.walk_phase.sin() * 0.48;
    let head_col = [0.92, 0.76, 0.60, 1.0];
    let visor_col = [0.12, 0.14, 0.18, 1.0];
    let leg_col = [0.20, 0.22, 0.28, 1.0];

    let left_leg = root * Mat4::from_translation(Vec3::new(-0.75, leg_h, 0.0)) * Mat4::from_rotation_x(swing) * Mat4::from_translation(Vec3::new(0.0, -leg_h * 0.5, 0.0));
    push_articulated_box(out, left_leg, Vec3::new(0.58, leg_h * 0.5, 0.65), leg_col);
    let right_leg = root * Mat4::from_translation(Vec3::new(0.75, leg_h, 0.0)) * Mat4::from_rotation_x(-swing) * Mat4::from_translation(Vec3::new(0.0, -leg_h * 0.5, 0.0));
    push_articulated_box(out, right_leg, Vec3::new(0.58, leg_h * 0.5, 0.65), leg_col);
    let torso = root * Mat4::from_translation(Vec3::new(0.0, leg_h + torso_h * 0.5, 0.0));
    push_articulated_box(out, torso, Vec3::new(1.5, torso_h * 0.5, 0.85), torso_col);
    let head = root * Mat4::from_translation(Vec3::new(0.0, head_y, 0.0)) * Mat4::from_rotation_x(p.pitch * 0.45);
    push_articulated_box(out, head, Vec3::new(1.35, 1.35, 1.35), head_col);
    let visor = head * Mat4::from_translation(Vec3::new(0.0, 0.25, -1.25));
    push_articulated_box(out, visor, Vec3::new(1.1, 0.32, 0.20), visor_col);
    let left_arm = root * Mat4::from_translation(Vec3::new(-1.95, leg_h + torso_h - 0.5, 0.0)) * Mat4::from_rotation_x(-swing * 0.5) * Mat4::from_translation(Vec3::new(0.0, -1.2, 0.0));
    push_articulated_box(out, left_arm, Vec3::new(0.45, 1.45, 0.50), torso_col);
    let right_arm = root * Mat4::from_translation(Vec3::new(1.95, leg_h + torso_h - 0.5, -0.5)) * Mat4::from_rotation_x(0.75 + p.pitch * 0.5) * Mat4::from_translation(Vec3::new(0.0, -1.1, 0.0));
    push_articulated_box(out, right_arm, Vec3::new(0.45, 1.45, 0.50), torso_col);
}

fn push_unlit_box(out: &mut Vec<WorldVertex>, center: Vec3, half: Vec3, color: [f32; 4]) {
    let min = center - half;
    let max = center + half;
    push_quad(out, Vec3::new(min.x, max.y, max.z), Vec3::new(max.x, max.y, max.z), Vec3::new(max.x, max.y, min.z), Vec3::new(min.x, max.y, min.z), Vec3::Y, [1.0, 1.0], color, -1.0);
    push_quad(out, Vec3::new(min.x, min.y, min.z), Vec3::new(max.x, min.y, min.z), Vec3::new(max.x, min.y, max.z), Vec3::new(min.x, min.y, max.z), Vec3::NEG_Y, [1.0, 1.0], color, -1.0);
    push_quad(out, Vec3::new(min.x, min.y, max.z), Vec3::new(max.x, min.y, max.z), Vec3::new(max.x, max.y, max.z), Vec3::new(min.x, max.y, max.z), Vec3::Z, [1.0, 1.0], color, -1.0);
    push_quad(out, Vec3::new(max.x, min.y, min.z), Vec3::new(min.x, min.y, min.z), Vec3::new(min.x, max.y, min.z), Vec3::new(max.x, max.y, min.z), Vec3::NEG_Z, [1.0, 1.0], color, -1.0);
    push_quad(out, Vec3::new(max.x, min.y, max.z), Vec3::new(max.x, min.y, min.z), Vec3::new(max.x, max.y, min.z), Vec3::new(max.x, max.y, max.z), Vec3::X, [1.0, 1.0], color, -1.0);
    push_quad(out, Vec3::new(min.x, min.y, min.z), Vec3::new(min.x, min.y, max.z), Vec3::new(min.x, max.y, max.z), Vec3::new(min.x, max.y, min.z), Vec3::NEG_X, [1.0, 1.0], color, -1.0);
}

fn push_floating_hp_bar(
    out: &mut Vec<WorldVertex>,
    p: &EntitySnapshot,
    cam_right: Vec3,
    squat: f32,
) {
    let hp_ratio = if p.max_health > 0.0 {
        (p.health / p.max_health).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let bar_y = p.pos.y + PLAYER_HEIGHT * squat + 2.4;
    let bar_center = Vec3::new(p.pos.x, bar_y, p.pos.z);
    let right = cam_right * 2.6;
    let up = Vec3::Y * 0.34;
    let bg = [0.06, 0.06, 0.08, 0.88];
    push_quad(out, bar_center - right - up, bar_center + right - up, bar_center + right + up, bar_center - right + up, Vec3::Y, [1.0, 1.0], bg, -1.0);
    push_quad(out, bar_center + right - up, bar_center - right - up, bar_center - right + up, bar_center + right + up, Vec3::Y, [1.0, 1.0], bg, -1.0);

    let fill_col = if hp_ratio > 0.5 {
        [0.62, 0.92, 0.34, 0.98]
    } else {
        [0.92, 0.34, 0.34, 0.98]
    };
    let fill_end = bar_center - right + right * (2.0 * hp_ratio);
    let fill_up = Vec3::Y * 0.24;
    push_quad(out, bar_center - right - fill_up, fill_end - fill_up, fill_end + fill_up, bar_center - right + fill_up, Vec3::Y, [1.0, 1.0], fill_col, -1.0);
    push_quad(out, fill_end - fill_up, bar_center - right - fill_up, bar_center - right + fill_up, fill_end + fill_up, Vec3::Y, [1.0, 1.0], fill_col, -1.0);
}

#[allow(clippy::too_many_arguments)]
fn push_quad(
    out: &mut Vec<WorldVertex>,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    p3: Vec3,
    normal: Vec3,
    uv_max: [f32; 2],
    color: [f32; 4],
    layer_index: f32,
) {
    let n = normal.to_array();
    let v0 = WorldVertex { pos: p0.to_array(), normal: n, uv: [0.0, 0.0], color, layer_index };
    let v1 = WorldVertex { pos: p1.to_array(), normal: n, uv: [uv_max[0], 0.0], color, layer_index };
    let v2 = WorldVertex { pos: p2.to_array(), normal: n, uv: [uv_max[0], uv_max[1]], color, layer_index };
    let v3 = WorldVertex { pos: p3.to_array(), normal: n, uv: [0.0, uv_max[1]], color, layer_index };
    out.extend_from_slice(&[v0, v1, v2, v0, v2, v3]);
}

fn push_tri_auto_normal(
    out: &mut Vec<WorldVertex>,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    color: [f32; 4],
    layer_index: f32,
) {
    let n = (p1 - p0).cross(p2 - p0).normalize_or_zero().to_array();
    out.extend_from_slice(&[
        WorldVertex { pos: p0.to_array(), normal: n, uv: [0.0, 0.0], color, layer_index },
        WorldVertex { pos: p1.to_array(), normal: n, uv: [1.0, 0.0], color, layer_index },
        WorldVertex { pos: p2.to_array(), normal: n, uv: [1.0, 1.0], color, layer_index },
    ]);
}

fn push_tracer_ribbon(
    out: &mut Vec<WorldVertex>,
    start: Vec3,
    end: Vec3,
    cam_pos: Vec3,
    half_width: f32,
    color: [f32; 4],
) {
    let seg = end - start;
    if seg.length_squared() < 1e-4 {
        return;
    }
    let mid = (start + end) * 0.5;
    let to_cam = (cam_pos - mid).normalize_or_zero();
    let side = seg.normalize().cross(to_cam).normalize_or_zero() * half_width;
    let side = if side.length_squared() < 1e-6 { Vec3::Y * half_width } else { side };
    push_quad(out, start - side, end - side, end + side, start + side, to_cam, [1.0, 1.0], color, -1.0);
    push_quad(out, end - side, start - side, start + side, end + side, -to_cam, [1.0, 1.0], color, -1.0);
}

fn create_depth_view(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kr_depth_texture"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    tex.create_view(&wgpu::TextureViewDescriptor::default())
}

fn create_vertex_buffer(
    device: &wgpu::Device,
    label: &str,
    cap_verts: usize,
    stride: usize,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: (cap_verts.max(64) * stride) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn ensure_and_write_vb<T: Pod>(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    vb: &mut wgpu::Buffer,
    cap: &mut usize,
    label: &str,
    verts: &[T],
) {
    if verts.is_empty() {
        return;
    }
    if verts.len() > *cap {
        *cap = verts.len().next_power_of_two();
        *vb = create_vertex_buffer(device, label, *cap, std::mem::size_of::<T>());
    }
    queue.write_buffer(vb, 0, bytemuck::cast_slice(verts));
}

fn request_best_adapter(
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<(wgpu::Adapter, wgpu::Instance), RenderError> {
    let attempts = [
        (wgpu::Backends::PRIMARY, false, "PRIMARY/hardware"),
        (wgpu::Backends::PRIMARY, true, "PRIMARY/fallback"),
        (wgpu::Backends::GL, false, "GL/hardware"),
        (wgpu::Backends::GL, true, "GL/fallback"),
        (wgpu::Backends::all(), true, "ALL/fallback"),
    ];
    let mut notes = Vec::new();
    for (backends, fallback, label) in attempts {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends,
            ..Default::default()
        });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface,
            force_fallback_adapter: fallback,
        }));
        if let Some(a) = adapter {
            return Ok((a, instance));
        }
        notes.push(label);
    }
    Err(RenderError::NoAdapter(format!("tried {}", notes.join(", "))))
}

fn request_adapter_for_instance(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, RenderError> {
    pollster::block_on(request_adapter_for_instance_async(instance, surface))
}

async fn request_adapter_for_instance_async(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, RenderError> {
    for fallback in [false, true] {
        if let Some(a) = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: surface,
                force_fallback_adapter: fallback,
            })
            .await
        {
            return Ok(a);
        }
    }
    Err(RenderError::NoAdapter(
        "no adapter compatible with window surface".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kr_assets::map_loader::load_map_by_name;
    use kr_data::game_data::GameData;
    use kr_entity::world_types::{GameMode, SimInput};
    use std::collections::HashSet;
    use std::sync::Arc;

    #[test]
    fn headless_wgpu_renders_non_black_varied_3d_frame_with_real_assets() {
        let mut renderer = match KrRenderer::new_headless(640, 360) {
            Ok(r) => r,
            Err(RenderError::NoAdapter(msg)) => {
                eprintln!("[kr-render test] SKIPPED: no wgpu adapter available ({})", msg);
                return;
            }
            Err(e) => panic!("unexpected renderer init error: {}", e),
        };

        let info = renderer.adapter_info();
        eprintln!(
            "[kr-render test] adapter='{}' backend={:?} device_type={:?}",
            info.name, info.backend, info.device_type
        );

        let data = Arc::new(GameData::load_default().expect("load game data"));
        let map = load_map_by_name("burg");
        let mut sim = SimEngine::new(data, map, GameMode::Ffa, 4, 0);
        sim.step(
            1.0 / 60.0,
            &SimInput {
                forward: 1.0,
                shoot: true,
                ..Default::default()
            },
        );

        let mut ui = UiDrawList::new();
        ui.push_rect(12.0, 12.0, 260.0, 48.0, [0.08, 0.10, 0.14, 0.80]);
        ui.push_image(20.0, 20.0, 32.0, 32.0, UiTextureId::Timer, [1.0, 1.0, 1.0, 1.0]);
        ui.push_text_shadowed(60.0, 22.0, 2.5, "3:59 BURG", [1.0, 0.80, 0.20, 1.0], UiFont::OdeToIdleGaming);

        let rgba = renderer
            .render_frame_to_rgba8(&sim, &ui, false, 0.0)
            .expect("render gameplay frame");
        assert_eq!(rgba.len(), 640 * 360 * 4);

        let mut non_black = 0usize;
        let mut quantized_colors: HashSet<(u8, u8, u8)> = HashSet::new();
        for px in rgba.chunks_exact(4) {
            if px[0] > 8 || px[1] > 8 || px[2] > 8 {
                non_black += 1;
            }
            quantized_colors.insert((px[0] >> 4, px[1] >> 4, px[2] >> 4));
        }

        assert!(
            non_black > (640 * 360) / 2,
            "expected mostly non-black pixels, got only {}",
            non_black
        );
        assert!(
            quantized_colors.len() >= 12,
            "expected varied 3D scene + HUD colors, got only {} distinct quantized colors",
            quantized_colors.len()
        );

        let lobby_rgba = renderer
            .render_frame_to_rgba8(&sim, &ui, true, 0.55)
            .expect("render lobby frame");
        assert_eq!(lobby_rgba.len(), 640 * 360 * 4);
        let tmp_png = std::env::temp_dir().join("kr_render_real_assets_test.png");
        KrRenderer::save_png(&tmp_png, 640, 360, &lobby_rgba).expect("save_png");
        let meta = std::fs::metadata(&tmp_png).expect("png file metadata");
        assert!(meta.len() > 1000, "PNG output unexpectedly tiny: {} bytes", meta.len());
        let _ = std::fs::remove_file(&tmp_png);
    }
}
