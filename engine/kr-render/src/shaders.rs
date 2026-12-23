// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/shaders.rs

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---

/// Recovered `Material` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: unknown).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub color: [f32; 4], // +0x0 (0)
    pub emissive: [f32; 4], // +0x10 (16)
    pub uv0: [f32; 4], // +0x20 (32)
    pub uv1: [f32; 4], // +0x30 (48)
    pub specular: [f32; 4], // +0x40 (64)
    pub pbr: [f32; 4], // +0x50 (80)
    pub extra: [f32; 4], // +0x60 (96)
    pub wave: [f32; 4], // +0x70 (112)
    pub grad0: [f32; 4], // +0x80 (128)
    pub grad1: [f32; 4], // +0x90 (144)
    pub grad2: [f32; 4], // +0xa0 (160)
    pub flags: [u32; 4], // +0xb0 (176)
    pub cp: *const [f32; 4], // +0xc0 (192) | WGSL runtime-sized Vec<vec4<f32>
}

/// Recovered `VAttr` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 64 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VAttr {
    pub pos: [f32; 3], // +0x0 (0)
    pub _pad_0: [u8; 4], // +0xc
    pub normal: [f32; 3], // +0x10 (16)
    pub _pad_1: [u8; 4], // +0x1c
    pub uv: [f32; 2], // +0x20 (32)
    pub _pad_2: [u8; 8], // +0x28
    pub color: [f32; 4], // +0x30 (48)
}
const _: () = assert!(core::mem::size_of::<VAttr>() == 64);

/// Recovered `VIn` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 160 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VIn {
    pub pos: [f32; 3], // +0x0 (0)
    pub _pad_0: [u8; 4], // +0xc
    pub normal: [f32; 3], // +0x10 (16)
    pub _pad_1: [u8; 4], // +0x1c
    pub uv: [f32; 2], // +0x20 (32)
    pub _pad_2: [u8; 8], // +0x28
    pub color: [f32; 4], // +0x30 (48)
    pub m0: [f32; 4], // +0x40 (64)
    pub m1: [f32; 4], // +0x50 (80)
    pub m2: [f32; 4], // +0x60 (96)
    pub m3: [f32; 4], // +0x70 (112)
    pub icolor: [f32; 4], // +0x80 (128)
    pub iparams: [f32; 4], // +0x90 (144)
}
const _: () = assert!(core::mem::size_of::<VIn>() == 160);

/// Recovered `VOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 160 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VOut {
    pub clip: [f32; 4], // +0x0 (0)
    pub world: [f32; 3], // +0x10 (16)
    pub _pad_0: [u8; 4], // +0x1c
    pub normal: [f32; 3], // +0x20 (32)
    pub _pad_1: [u8; 4], // +0x2c
    pub uv: [f32; 2], // +0x30 (48)
    pub _pad_2: [u8; 8], // +0x38
    pub color: [f32; 4], // +0x40 (64)
    pub view_depth: f32, // +0x50 (80)
    pub _pad_3: [u8; 12], // +0x54
    pub shadow: [f32; 4], // +0x60 (96)
    pub icolor: [f32; 4], // +0x70 (112)
    pub proj_uv: [f32; 4], // +0x80 (128)
    pub iparams: [f32; 4], // +0x90 (144)
}
const _: () = assert!(core::mem::size_of::<VOut>() == 160);

/// Recovered `Joints` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: unknown).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Joints {
    pub m: *const [[f32; 4]; 4], // +0x0 (0) | WGSL runtime-sized Vec<mat4x4<f32>
}

/// Recovered `ShadowOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 32 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowOut {
    pub clip: [f32; 4], // +0x0 (0)
    pub uv: [f32; 2], // +0x10 (16)
    pub _pad_tail: [u8; 8], // +0x18..+0x20
}
const _: () = assert!(core::mem::size_of::<ShadowOut>() == 32);

/// Recovered `LightAcc` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 32 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightAcc {
    pub diffuse: [f32; 3], // +0x0 (0)
    pub _pad_0: [u8; 4], // +0xc
    pub specular: [f32; 3], // +0x10 (16)
    pub _pad_tail: [u8; 4], // +0x1c..+0x20
}
const _: () = assert!(core::mem::size_of::<LightAcc>() == 32);

/// Recovered `PVOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 64 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PVOut {
    pub clip: [f32; 4], // +0x0 (0)
    pub uv: [f32; 2], // +0x10 (16)
    pub _pad_0: [u8; 8], // +0x18
    pub color: [f32; 4], // +0x20 (32)
    pub depth: f32, // +0x30 (48)
    pub mode: f32, // +0x34 (52)
    pub _pad_tail: [u8; 8], // +0x38..+0x40
}
const _: () = assert!(core::mem::size_of::<PVOut>() == 64);

/// Recovered `PtOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 48 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PtOut {
    pub clip: [f32; 4], // +0x0 (0)
    pub uv: [f32; 2], // +0x10 (16)
    pub _pad_0: [u8; 8], // +0x18
    pub color: [f32; 4], // +0x20 (32)
}
const _: () = assert!(core::mem::size_of::<PtOut>() == 48);

/// Recovered `PaintOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 32 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaintOut {
    pub diffuse: [f32; 3], // +0x0 (0)
    pub _pad_0: [u8; 4], // +0xc
    pub glow: [f32; 3], // +0x10 (16)
    pub _pad_tail: [u8; 4], // +0x1c..+0x20
}
const _: () = assert!(core::mem::size_of::<PaintOut>() == 32);

/// Recovered `CVert` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 144 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CVert {
    pub pos: [f32; 3], // +0x0 (0)
    pub _pad_0: [u8; 4], // +0xc
    pub normal: [f32; 3], // +0x10 (16)
    pub _pad_1: [u8; 4], // +0x1c
    pub uv: [f32; 2], // +0x20 (32)
    pub _pad_2: [u8; 8], // +0x28
    pub color: [f32; 4], // +0x30 (48)
    pub model: [[f32; 4]; 4], // +0x40 (64)
    pub vi: u32, // +0x80 (128)
    pub ii: u32, // +0x84 (132)
    pub _pad_tail: [u8; 8], // +0x88..+0x90
}
const _: () = assert!(core::mem::size_of::<CVert>() == 144);

/// Recovered `CSurf` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 48 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CSurf {
    pub color: [f32; 3], // +0x0 (0)
    pub alpha: f32, // +0xc (12)
    pub emissive: [f32; 3], // +0x10 (16)
    pub _pad_0: [u8; 4], // +0x1c
    pub normal: [f32; 3], // +0x20 (32)
    pub has_normal: u32, // +0x2c (44) | WGSL bool (4 bytes)
}
const _: () = assert!(core::mem::size_of::<CSurf>() == 48);

/// Recovered `PostU` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: unknown).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PostU {
    pub res: [f32; 2], // +0x0 (0)
    pub time: f32, // +0x8 (8)
    pub pad: f32, // +0xc (12)
    pub p: *const [f32; 4], // +0x10 (16) | WGSL runtime-sized Vec<vec4<f32>
}

/// Recovered `PostOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 32 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PostOut {
    pub clip: [f32; 4], // +0x0 (0)
    pub uv: [f32; 2], // +0x10 (16)
    pub _pad_tail: [u8; 8], // +0x18..+0x20
}
const _: () = assert!(core::mem::size_of::<PostOut>() == 32);

/// Recovered `PmremU` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 48 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PmremU {
    pub region: [f32; 4], // +0x0 (0)
    pub params: [f32; 4], // +0x10 (16)
    pub atlas: [f32; 4], // +0x20 (32)
}
const _: () = assert!(core::mem::size_of::<PmremU>() == 48);

/// Recovered `Light` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 80 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub pos: [f32; 4], // +0x0 (0)
    pub color: [f32; 4], // +0x10 (16)
    pub dir: [f32; 4], // +0x20 (32)
    pub p1: [f32; 4], // +0x30 (48)
    pub p2: [f32; 4], // +0x40 (64)
}
const _: () = assert!(core::mem::size_of::<Light>() == 80);

/// Recovered `Frame` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: unknown).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub view: [[f32; 4]; 4], // +0x0 (0)
    pub proj: [[f32; 4]; 4], // +0x40 (64)
    pub view_proj: [[f32; 4]; 4], // +0x80 (128)
    pub shadow_mat: [[f32; 4]; 4], // +0xc0 (192)
    pub cam_pos: [f32; 4], // +0x100 (256)
    pub fog_color: [f32; 4], // +0x110 (272)
    pub fog: [f32; 4], // +0x120 (288)
    pub ambient: [f32; 4], // +0x130 (304)
    pub sun_dir: [f32; 4], // +0x140 (320)
    pub sun_color: [f32; 4], // +0x150 (336)
    pub shadow: [f32; 4], // +0x160 (352)
    pub clip: [f32; 4], // +0x170 (368)
    pub misc: [f32; 4], // +0x180 (384)
    pub misc2: [f32; 4], // +0x190 (400)
    pub hemi_sky: [f32; 4], // +0x1a0 (416)
    pub hemi_ground: [f32; 4], // +0x1b0 (432)
    pub viewport: [f32; 4], // +0x1c0 (448)
    pub casc: *const [f32; 4], // +0x1d0 (464) | WGSL runtime-sized Vec<vec4<f32>
    pub vsh: [f32; 4], // +0x1d0 (464)
    pub lights: u32, // +0x1e0 (480) | WGSL array<Light
}

/// Recovered `Inst` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 128 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inst {
    pub m: [[f32; 4]; 4], // +0x0 (0)
    pub color: [f32; 4], // +0x40 (64)
    pub params: [f32; 4], // +0x50 (80)
    pub pad0: [f32; 4], // +0x60 (96)
    pub pad1: [f32; 4], // +0x70 (112)
}
const _: () = assert!(core::mem::size_of::<Inst>() == 128);

/// Recovered `Insts` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 4 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Insts {
    pub i: u32, // +0x0 (0) | WGSL array<Inst
}
const _: () = assert!(core::mem::size_of::<Insts>() == 4);

/// Recovered `CFrag` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 320 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CFrag {
    pub uv: [f32; 2], // +0x0 (0)
    pub _pad_0: [u8; 8], // +0x8
    pub lpos: [f32; 3], // +0x10 (16)
    pub _pad_1: [u8; 4], // +0x1c
    pub lnorm: [f32; 3], // +0x20 (32)
    pub _pad_2: [u8; 4], // +0x2c
    pub world: [f32; 3], // +0x30 (48)
    pub _pad_3: [u8; 4], // +0x3c
    pub vpos: [f32; 3], // +0x40 (64)
    pub _pad_4: [u8; 4], // +0x4c
    pub n: [f32; 3], // +0x50 (80)
    pub _pad_5: [u8; 4], // +0x5c
    pub ngeo: [f32; 3], // +0x60 (96)
    pub _pad_6: [u8; 4], // +0x6c
    pub nview: [f32; 3], // +0x70 (112)
    pub _pad_7: [u8; 4], // +0x7c
    pub vdir: [f32; 3], // +0x80 (128)
    pub _pad_8: [u8; 4], // +0x8c
    pub tworld: [f32; 3], // +0x90 (144)
    pub _pad_9: [u8; 4], // +0x9c
    pub bworld: [f32; 3], // +0xa0 (160)
    pub _pad_10: [u8; 4], // +0xac
    pub frag: [f32; 4], // +0xb0 (176)
    pub front: u32, // +0xc0 (192) | WGSL bool (4 bytes)
    pub _pad_11: [u8; 12], // +0xc4
    pub base: [f32; 3], // +0xd0 (208)
    pub _pad_12: [u8; 4], // +0xdc
    pub vcolor: [f32; 4], // +0xe0 (224)
    pub mpos: [f32; 3], // +0xf0 (240)
    pub _pad_13: [u8; 4], // +0xfc
    pub mscale: [f32; 3], // +0x100 (256)
    pub _pad_14: [u8; 4], // +0x10c
    pub mdir: [f32; 3], // +0x110 (272)
    pub _pad_15: [u8; 4], // +0x11c
    pub pwd: [f32; 3], // +0x120 (288)
    pub vi: u32, // +0x12c (300)
    pub ii: u32, // +0x130 (304)
    pub lin_depth: f32, // +0x134 (308)
    pub _pad_tail: [u8; 8], // +0x138..+0x140
}
const _: () = assert!(core::mem::size_of::<CFrag>() == 320);

/// Recovered `PFrag` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 32 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PFrag {
    pub uv: [f32; 2], // +0x0 (0)
    pub _pad_0: [u8; 8], // +0x8
    pub base: [f32; 3], // +0x10 (16)
    pub _pad_tail: [u8; 4], // +0x1c..+0x20
}
const _: () = assert!(core::mem::size_of::<PFrag>() == 32);

/// Recovered `TIn` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 64 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TIn {
    pub pos: [f32; 3], // +0x0 (0)
    pub _pad_0: [u8; 4], // +0xc
    pub normal: [f32; 3], // +0x10 (16)
    pub _pad_1: [u8; 4], // +0x1c
    pub uv: [f32; 2], // +0x20 (32)
    pub _pad_2: [u8; 8], // +0x28
    pub color: [f32; 4], // +0x30 (48)
}
const _: () = assert!(core::mem::size_of::<TIn>() == 64);

/// Recovered `TOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 48 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TOut {
    pub clip: [f32; 4], // +0x0 (0)
    pub uv: [f32; 2], // +0x10 (16)
    pub _pad_0: [u8; 8], // +0x18
    pub world: [f32; 3], // +0x20 (32)
    pub _pad_tail: [u8; 4], // +0x2c..+0x30
}
const _: () = assert!(core::mem::size_of::<TOut>() == 48);

/// Recovered `OceanU` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 128 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OceanU {
    pub tex_mat: [[f32; 4]; 4], // +0x0 (0)
    pub sun_color: [f32; 4], // +0x40 (64)
    pub sun_dir: [f32; 4], // +0x50 (80)
    pub water_color: [f32; 4], // +0x60 (96)
    pub params: [f32; 4], // +0x70 (112)
}
const _: () = assert!(core::mem::size_of::<OceanU>() == 128);

/// Recovered `OVOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 64 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OVOut {
    pub clip: [f32; 4], // +0x0 (0)
    pub world: [f32; 3], // +0x10 (16)
    pub _pad_0: [u8; 4], // +0x1c
    pub mirror: [f32; 4], // +0x20 (32)
    pub depth: f32, // +0x30 (48)
    pub _pad_tail: [u8; 12], // +0x34..+0x40
}
const _: () = assert!(core::mem::size_of::<OVOut>() == 64);

/// Recovered `BlitOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 32 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlitOut {
    pub clip: [f32; 4], // +0x0 (0)
    pub uv: [f32; 2], // +0x10 (16)
    pub _pad_tail: [u8; 8], // +0x18..+0x20
}
const _: () = assert!(core::mem::size_of::<BlitOut>() == 32);

/// Recovered `QFrag` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 16 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QFrag {
    pub uv: [f32; 2], // +0x0 (0)
    pub res: [f32; 2], // +0x8 (8)
}
const _: () = assert!(core::mem::size_of::<QFrag>() == 16);

/// Recovered `ShadowOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 48 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
/// Disambiguated from duplicate WGSL/type name `ShadowOut`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowOut2 {
    pub clip: [f32; 4], // +0x0 (0)
    pub uv: [f32; 2], // +0x10 (16)
    pub _pad_0: [u8; 8], // +0x18
    pub pm: [u32; 4], // +0x20 (32)
}
const _: () = assert!(core::mem::size_of::<ShadowOut2>() == 48);

/// Recovered `Pulled` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 96 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pulled {
    pub pos: [f32; 3], // +0x0 (0)
    pub _pad_0: [u8; 4], // +0xc
    pub normal: [f32; 3], // +0x10 (16)
    pub _pad_1: [u8; 4], // +0x1c
    pub uv: [f32; 2], // +0x20 (32)
    pub _pad_2: [u8; 8], // +0x28
    pub color: [f32; 4], // +0x30 (48)
    pub inst: u32, // +0x40 (64)
    pub idx: u32, // +0x44 (68)
    pub _pad_3: [u8; 8], // +0x48
    pub pm: [u32; 4], // +0x50 (80)
}
const _: () = assert!(core::mem::size_of::<Pulled>() == 96);

/// Recovered `O` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 32 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct O {
    pub p: [f32; 4], // +0x0 (0)
    pub uv: [f32; 2], // +0x10 (16)
    pub _pad_tail: [u8; 8], // +0x18..+0x20
}
const _: () = assert!(core::mem::size_of::<O>() == 32);

/// Recovered `Globals` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 32 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Globals {
    pub viewport: [f32; 4], // +0x0 (0)
    pub offset: [f32; 4], // +0x10 (16)
}
const _: () = assert!(core::mem::size_of::<Globals>() == 32);

/// Recovered `Inst` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 240 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
/// Disambiguated from duplicate WGSL/type name `Inst`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inst2 {
    pub m: [f32; 4], // +0x0 (0)
    pub t_half: [f32; 4], // +0x10 (16)
    pub quad: [f32; 4], // +0x20 (32)
    pub uv: [f32; 4], // +0x30 (48)
    pub radii: [u32; 4], // +0x40 (64)
    pub p0: [f32; 4], // +0x50 (80)
    pub p1: [f32; 4], // +0x60 (96)
    pub grad: [f32; 4], // +0x70 (112)
    pub clip: [f32; 4], // +0x80 (128)
    pub mask_m: [f32; 4], // +0x90 (144)
    pub mask_t: [f32; 4], // +0xa0 (160)
    pub colors: [u32; 4], // +0xb0 (176)
    pub fx0: [f32; 4], // +0xc0 (192)
    pub fx1: [f32; 4], // +0xd0 (208)
    pub fx2: [f32; 4], // +0xe0 (224)
}
const _: () = assert!(core::mem::size_of::<Inst2>() == 240);

/// Recovered `VOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 240 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
/// Disambiguated from duplicate WGSL/type name `VOut`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VOut2 {
    pub pos: [f32; 4], // +0x0 (0)
    pub local_uv: [f32; 4], // +0x10 (16)
    pub phys_mask: [f32; 4], // +0x20 (32)
    pub half_glocal: [f32; 4], // +0x30 (48)
    pub radii: [u32; 4], // +0x40 (64)
    pub p0: [f32; 4], // +0x50 (80)
    pub p1: [f32; 4], // +0x60 (96)
    pub grad: [f32; 4], // +0x70 (112)
    pub clip: [f32; 4], // +0x80 (128)
    pub misc: [f32; 4], // +0x90 (144)
    pub colors: [u32; 4], // +0xa0 (160)
    pub extra: [f32; 4], // +0xb0 (176)
    pub fxa: [f32; 4], // +0xc0 (192)
    pub fxb: [f32; 4], // +0xd0 (208)
    pub fxc: [f32; 4], // +0xe0 (224)
}
const _: () = assert!(core::mem::size_of::<VOut2>() == 240);

/// Recovered `MeshIn` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 112 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshIn {
    pub pos: [f32; 2], // +0x0 (0)
    pub uv: [f32; 2], // +0x8 (8)
    pub color: u32, // +0x10 (16)
    pub flags: u32, // +0x14 (20)
    pub _pad_0: [u8; 8], // +0x18
    pub clip: [f32; 4], // +0x20 (32)
    pub muv: [f32; 2], // +0x30 (48)
    pub _pad_1: [u8; 8], // +0x38
    pub gp: [f32; 4], // +0x40 (64)
    pub gr: [f32; 4], // +0x50 (80)
    pub clip_r: f32, // +0x60 (96)
    pub cov: f32, // +0x64 (100)
    pub _pad_tail: [u8; 8], // +0x68..+0x70
}
const _: () = assert!(core::mem::size_of::<MeshIn>() == 112);

/// Recovered `MeshOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 112 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshOut {
    pub pos: [f32; 4], // +0x0 (0)
    pub uv_muv: [f32; 4], // +0x10 (16)
    pub color: u32, // +0x20 (32)
    pub flags: u32, // +0x24 (36)
    pub _pad_0: [u8; 8], // +0x28
    pub clip: [f32; 4], // +0x30 (48)
    pub gp: [f32; 4], // +0x40 (64)
    pub gr: [f32; 4], // +0x50 (80)
    pub clip_r: f32, // +0x60 (96)
    pub cov: f32, // +0x64 (100)
    pub _pad_tail: [u8; 8], // +0x68..+0x70
}
const _: () = assert!(core::mem::size_of::<MeshOut>() == 112);

/// Recovered `FullOut` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 16 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FullOut {
    pub pos: [f32; 4], // +0x0 (0)
}
const _: () = assert!(core::mem::size_of::<FullOut>() == 16);

/// Recovered `ImmediateData` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 8 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImmediateData {
    pub timestamp_offset: u32, // +0x0 (0)
    pub timestamp_count: u32, // +0x4 (4)
}
const _: () = assert!(core::mem::size_of::<ImmediateData>() == 8);

/// Recovered `OffsetPc` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 4 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OffsetPc {
    pub inner: u32, // +0x0 (0)
}
const _: () = assert!(core::mem::size_of::<OffsetPc>() == 4);

/// Recovered `MetadataEntry` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 8 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetadataEntry {
    pub vertex_or_index_limit: u32, // +0x0 (0)
    pub instance_limit: u32, // +0x4 (4)
}
const _: () = assert!(core::mem::size_of::<MetadataEntry>() == 8);

/// Recovered `MetadataRange` (`kr-render::shaders`, kind: `wgsl_struct`, confidence: `exact`, size: 8 bytes).
/// Source: kr_app_bg WASM embedded WGSL
/// Notes: WGSL GPU uniform/storage/vertex struct extracted from embedded shader
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetadataRange {
    pub start: u32, // +0x0 (0)
    pub count: u32, // +0x4 (4)
}
const _: () = assert!(core::mem::size_of::<MetadataRange>() == 8);

// --- GENERATED TYPES END ---
