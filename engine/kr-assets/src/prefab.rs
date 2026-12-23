// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/prefab.rs

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `Prefab` (`kr-assets::prefab`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xf3da80
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xf3da80
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Prefab {
    pub complex: Unresolved, // serde field name recovered; type unknown
    pub variants: Unresolved, // serde field name recovered; type unknown
    pub frameT: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `PrefabVariant` (`kr-assets::prefab`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xf3da80
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xf3da80
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct PrefabVariant {
    pub complex: Unresolved, // serde field name recovered; type unknown
    pub variants: Unresolved, // serde field name recovered; type unknown
    pub frameT: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `TexturePrefab` (`kr-assets::prefab`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xf3c7f0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xf3c7f0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct TexturePrefab {
    pub id: Unresolved, // serde field name recovered; type unknown
    pub src: Unresolved, // serde field name recovered; type unknown
    pub variants: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `TextureVariant` (`kr-assets::prefab`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xf3c7f0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 3 serde fields from 0xf3c7f0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct TextureVariant {
    pub id: Unresolved, // serde field name recovered; type unknown
    pub src: Unresolved, // serde field name recovered; type unknown
    pub variants: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `PrefabGen` (`kr-assets::prefab`, kind: `enum`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde internally tagged enum from WASM/ELF rodata; discriminant layout unknown
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrefabGen {
    CustomAsset = 0,
    Geo = 1,
    LoadObj = 2,
    Sprite = 3,
    Unknown = 4,
}

// --- GENERATED TYPES END ---
