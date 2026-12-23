// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/serde_types.rs

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `Accessor` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x404d90
/// Notes: Serde deserialized struct (12 fields declared in invalid_length error); native field offsets unknown; IDA recovered 6 serde fields from 0x404d90
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Accessor {
    pub componentType: Unresolved, // serde field name recovered; type unknown
    pub r#type: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub sparse: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
    pub normalized: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `AlphaCutofftuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct AlphaCutofftuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Animation` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct (5 fields declared in invalid_length error); native field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Animation {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Asset` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x409b50
/// Notes: Serde deserialized struct (6 fields declared in invalid_length error); native field offsets unknown; IDA recovered 3 serde fields from 0x409b50
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Asset {
    pub version: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub generator: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Buffer` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x40ad60
/// Notes: Serde deserialized struct (5 fields declared in invalid_length error); native field offsets unknown; IDA recovered 4 serde fields from 0x40ad60
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Buffer {
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub byteLength: Unresolved, // serde field name recovered; type unknown
    pub name: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `CString` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct CString {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Camera` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x4101b0
/// Notes: Serde deserialized struct (6 fields declared in invalid_length error); native field offsets unknown; IDA recovered 2 serde fields from 0x4101b0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Camera {
    pub r#type: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Channel` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x443dd0
/// Notes: Serde deserialized struct (4 fields declared in invalid_length error); native field offsets unknown; IDA recovered 4 serde fields from 0x443dd0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Channel {
    pub sampler: Unresolved, // serde field name recovered; type unknown
    pub target: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `EmissiveFactortuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct EmissiveFactortuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `EmissiveStrength` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x437390
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 2 serde fields from 0x437390
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct EmissiveStrength {
    pub emissiveStrength: Unresolved, // serde field name recovered; type unknown
    pub KHR_materials_unlit: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `EmissiveStrengthFactor` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct EmissiveStrengthFactor {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Header` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct (2 fields declared in invalid_length error); native field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Header {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Image` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x4124a0
/// Notes: Serde deserialized struct (6 fields declared in invalid_length error); native field offsets unknown; IDA recovered 3 serde fields from 0x4124a0
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Image {
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub bufferView: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Indices` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x449fe0
/// Notes: Serde deserialized struct (5 fields declared in invalid_length error); native field offsets unknown; IDA recovered 4 serde fields from 0x449fe0
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Indices {
    pub bufferView: Unresolved, // serde field name recovered; type unknown
    pub componentType: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Info` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct (4 fields declared in invalid_length error); native field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Info {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Material` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x413ff0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 4 serde fields from 0x413ff0
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Material {
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub alphaCutoff: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
    pub doubleSided: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Mesh` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x417470
/// Notes: Serde deserialized struct (5 fields declared in invalid_length error); native field offsets unknown; IDA recovered 3 serde fields from 0x417470
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Mesh {
    pub primitives: Unresolved, // serde field name recovered; type unknown
    pub weights: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Meta` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x907360
/// Notes: Serde deserialized struct (4 fields declared in invalid_length error); native field offsets unknown; IDA recovered 4 serde fields from 0x907360
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Meta {
    pub fresh_until: Unresolved, // serde field name recovered; type unknown
    pub url: Unresolved, // serde field name recovered; type unknown
    pub etag: Unresolved, // serde field name recovered; type unknown
    pub last_modified: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `MimeTypetuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct MimeTypetuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `MissionProgressResponse` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xed8370
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 2 serde fields from 0xed8370
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct MissionProgressResponse {
    pub playerMissions: Unresolved, // serde field name recovered; type unknown
    pub rewards: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `ModeTablechat` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xa217f0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 2 serde fields from 0xa217f0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct ModeTablechat {
    pub names: Unresolved, // serde field name recovered; type unknown
    pub list: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `MorphTarget` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x430ad0
/// Notes: Serde deserialized struct (3 fields declared in invalid_length error); native field offsets unknown; IDA recovered 1 serde fields from 0x430ad0
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct MorphTarget {
    pub TANGENT: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Node` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x418f50
/// Notes: Serde deserialized struct (12 fields declared in invalid_length error); native field offsets unknown; IDA recovered 4 serde fields from 0x418f50
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Node {
    pub weights: Unresolved, // serde field name recovered; type unknown
    pub camera: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub skin: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `NormalTexture` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x433d00
/// Notes: Serde deserialized struct (5 fields declared in invalid_length error); native field offsets unknown; IDA recovered 3 serde fields from 0x433d00
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct NormalTexture {
    pub index: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub scale: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `OcclusionTexture` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x435160
/// Notes: Serde deserialized struct (5 fields declared in invalid_length error); native field offsets unknown; IDA recovered 4 serde fields from 0x435160
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct OcclusionTexture {
    pub index: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub texCoord: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Orthographic` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x43cda0
/// Notes: Serde deserialized struct (6 fields declared in invalid_length error); native field offsets unknown; IDA recovered 3 serde fields from 0x43cda0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Orthographic {
    pub znear: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub zfar: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `PbrBaseColorFactortuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct PbrBaseColorFactortuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `PbrMetallicRoughness` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x431ee0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 4 serde fields from 0x431ee0
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct PbrMetallicRoughness {
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
    pub metallicRoughnessTexture: Unresolved, // serde field name recovered; type unknown
    pub roughnessFactor: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Perspective` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x43df60
/// Notes: Serde deserialized struct (6 fields declared in invalid_length error); native field offsets unknown; IDA recovered 4 serde fields from 0x43df60
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Perspective {
    pub znear: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub zfar: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `PrefabDef` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct PrefabDef {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `PrefabDefkr_audio` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(non_camel_case_types)]
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct PrefabDefkr_audio {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Prefabassertion` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xf3da80
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xf3da80
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Prefabassertion {
    pub complex: Unresolved, // serde field name recovered; type unknown
    pub variants: Unresolved, // serde field name recovered; type unknown
    pub frameT: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `PrimaryHeader` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct (6 fields declared in invalid_length error); native field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct PrimaryHeader {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Primitive` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x42c940
/// Notes: Serde deserialized struct (7 fields declared in invalid_length error); native field offsets unknown; IDA recovered 6 serde fields from 0x42c940
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Primitive {
    pub attributes: Unresolved, // serde field name recovered; type unknown
    pub indices: Unresolved, // serde field name recovered; type unknown
    pub material: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub targets: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `RawSettingbodyYtorsoXbobholdLeidtoo` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xa168d0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 7 serde fields from 0xa168d0 (wire renames: $pre->_pre, $discord->_discord, $mobile->_mobile, $tmp->_tmp)
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct RawSettingbodyYtorsoXbobholdLeidtoo {
    pub key: Unresolved, // serde field name recovered; type unknown
    pub style: Unresolved, // serde field name recovered; type unknown
    pub _pre: Unresolved, // serde field name recovered; type unknown
    pub _discord: Unresolved, // serde field name recovered; type unknown
    pub _mobile: Unresolved, // serde field name recovered; type unknown
    pub _tmp: Unresolved, // serde field name recovered; type unknown
    pub perf: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Root` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x400e90
/// Notes: Serde deserialized struct (19 fields declared in invalid_length error); native field offsets unknown; IDA recovered 4 serde fields from 0x400e90
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Root {
    pub asset: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub textures: Unresolved, // serde field name recovered; type unknown
    pub scenes: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Sampler` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x41b4b0
/// Notes: Serde deserialized struct (5 fields declared in invalid_length error); native field offsets unknown; IDA recovered 3 serde fields from 0x41b4b0
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Sampler {
    pub magFilter: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub minFilter: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Scene` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x41cb50
/// Notes: Serde deserialized struct (4 fields declared in invalid_length error); native field offsets unknown; IDA recovered 3 serde fields from 0x41cb50
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Scene {
    pub nodes: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Skin` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x41e1b0
/// Notes: Serde deserialized struct (6 fields declared in invalid_length error); native field offsets unknown; IDA recovered 3 serde fields from 0x41e1b0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Skin {
    pub joints: Unresolved, // serde field name recovered; type unknown
    pub name: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Sparse` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x448e20
/// Notes: Serde deserialized struct (5 fields declared in invalid_length error); native field offsets unknown; IDA recovered 4 serde fields from 0x448e20
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Sparse {
    pub count: Unresolved, // serde field name recovered; type unknown
    pub indices: Unresolved, // serde field name recovered; type unknown
    pub values: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `StrengthFactortuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct StrengthFactortuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Stridetuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Stridetuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Target` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x4466e0
/// Notes: Serde deserialized struct (4 fields declared in invalid_length error); native field offsets unknown; IDA recovered 3 serde fields from 0x4466e0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Target {
    pub node: Unresolved, // serde field name recovered; type unknown
    pub path: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Texture` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x8df6f0
/// Notes: Serde deserialized struct (5 fields declared in invalid_length error); native field offsets unknown; IDA recovered 5 serde fields from 0x8df6f0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Texture {
    pub name: Unresolved, // serde field name recovered; type unknown
    pub variants: Unresolved, // serde field name recovered; type unknown
    pub src: Unresolved, // serde field name recovered; type unknown
    pub alias: Unresolved, // serde field name recovered; type unknown
    pub trans: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `TextureDef` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x8df6f0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 5 serde fields from 0x8df6f0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct TextureDef {
    pub name: Unresolved, // serde field name recovered; type unknown
    pub variants: Unresolved, // serde field name recovered; type unknown
    pub src: Unresolved, // serde field name recovered; type unknown
    pub alias: Unresolved, // serde field name recovered; type unknown
    pub trans: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `TextureDefFailedCannotMakeProgress` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct TextureDefFailedCannotMakeProgress {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `TextureTransform` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x438910
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0x438910
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct TextureTransform {
    pub texCoord: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub KHR_texture_transform: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `TextureTransformOffsettuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct TextureTransformOffsettuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `TextureTransformRotationtuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct TextureTransformRotationtuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `TextureTransformScaletuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct TextureTransformScaletuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `USize64tuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct USize64tuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `UnitQuaterniontuple` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct UnitQuaterniontuple {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Unlit` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Unlit {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Values` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x44ac80
/// Notes: Serde deserialized struct (4 fields declared in invalid_length error); native field offsets unknown; IDA recovered 3 serde fields from 0x44ac80
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Values {
    pub bufferView: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `ValuesIndex` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x44ac80
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0x44ac80
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct ValuesIndex {
    pub bufferView: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Valuesan` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Valuesan {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `Variant` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x8e0370
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 2 serde fields from 0x8e0370
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Variant {
    pub name: Unresolved, // serde field name recovered; type unknown
    pub id: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `View` (`kr-data::unknown`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0x40c560
/// Notes: Serde deserialized struct (8 fields declared in invalid_length error); native field offsets unknown; IDA recovered 4 serde fields from 0x40c560
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct View {
    pub buffer: Unresolved, // serde field name recovered; type unknown
    pub byteLength: Unresolved, // serde field name recovered; type unknown
    pub extras: Unresolved, // serde field name recovered; type unknown
    pub extensions: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `PrefabGencrates` (`kr-data::unknown`, kind: `enum`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde internally tagged enum from WASM/ELF rodata; discriminant layout unknown; IDA check: 0x1fc0b40 is 'internally tagged enum PrefabGen' immediately followed by 'crates/kr-assets/src/manifest.rs'; duplicate of PrefabGen (which already has variants)
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrefabGencrates {
    /// No variant names recovered from WASM/ELF rodata yet.
    Unknown = 0,
}

// --- GENERATED TYPES END ---
