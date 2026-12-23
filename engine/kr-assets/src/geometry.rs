// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Decompiled function: sub_8f4ae0 at 0x8f4ae0 (1808B), crates/kr-assets/src/geometry.rs:108
// Source path: crates/kr-assets/src/geometry.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

/// Owned non-indexed geometry buffers produced by `sub_8f4ae0` from an ELF-pinned `Geometry`.
#[derive(Debug, Clone, PartialEq)]
pub struct NonIndexedGeometryData {
    pub vertices: Vec<GeometryVertex>,
    pub uv2: Option<Vec<[f32; 2]>>,
    pub skin_indices: Option<Vec<[u16; 4]>>,
    pub skin_weights: Option<Vec<[f32; 4]>>,
    pub groups: Vec<DrawGroup>,
    pub raw_bytes: Vec<u8>,
    pub morph_positions: Vec<Vec<[f32; 3]>>,
    pub morph_normals: Vec<Option<Vec<[f32; 3]>>>,
    pub flags: u32,
    pub double_sided: bool,
}

/// Hand-translated from Hex-Rays `sub_8F4AE0` (`0x8f4ae0`, 1808B, `geometry.rs:108`),
/// wired to the ELF-pinned `Geometry`, `GeometryVertex`, `DrawGroup`, and `MorphTarget` layouts.
/// Converts an indexed `Geometry` into non-indexed vertex/attribute buffers by gathering
/// vertices, optional `uv2_opt` (`cap != usize::MAX` niche), optional skinning (`skinning_niche != -1`),
/// and `morph_targets` according to `src_geom.indices`.
pub fn sub_8f4ae0(src_geom: &Geometry) -> Option<NonIndexedGeometryData> {
    let index_count = src_geom.indices.len;
    if index_count == 0 {
        return None;
    }

    // SAFETY: Caller supplies a valid ELF-layout `Geometry` whose `RustVec` fields own valid memory.
    let indices: &[u32] = if !src_geom.indices.ptr.is_null() {
        unsafe { core::slice::from_raw_parts(src_geom.indices.ptr as *const u32, index_count) }
    } else {
        return None;
    };

    let src_vertices: &[GeometryVertex] =
        if !src_geom.vertices.ptr.is_null() && src_geom.vertices.len > 0 {
            unsafe {
                core::slice::from_raw_parts(
                    src_geom.vertices.ptr as *const GeometryVertex,
                    src_geom.vertices.len,
                )
            }
        } else {
            &[]
        };

    let mut vertices = Vec::with_capacity(index_count);
    for &idx in indices {
        vertices.push(src_vertices[idx as usize]);
    }

    let uv2 = if src_geom.uv2_opt.cap != usize::MAX && !src_geom.uv2_opt.ptr.is_null() {
        let uv2_src = unsafe {
            core::slice::from_raw_parts(
                src_geom.uv2_opt.ptr as *const [f32; 2],
                src_geom.uv2_opt.len,
            )
        };
        let mut out = Vec::with_capacity(index_count);
        for &idx in indices {
            out.push(uv2_src[idx as usize]);
        }
        Some(out)
    } else {
        None
    };

    let (skin_indices, skin_weights) = if src_geom.skinning_niche != -1
        && !src_geom.skin_indices_ptr.is_null()
        && !src_geom.skin_weights_ptr.is_null()
    {
        let si_src = unsafe {
            core::slice::from_raw_parts(src_geom.skin_indices_ptr, src_geom.skin_indices_len)
        };
        let sw_src = unsafe {
            core::slice::from_raw_parts(src_geom.skin_weights_ptr, src_geom.skin_weights_len)
        };
        let mut si_out = Vec::with_capacity(index_count);
        let mut sw_out = Vec::with_capacity(index_count);
        for &idx in indices {
            si_out.push(si_src[idx as usize]);
            sw_out.push(sw_src[idx as usize]);
        }
        (Some(si_out), Some(sw_out))
    } else {
        (None, None)
    };

    let groups: Vec<DrawGroup> = if !src_geom.groups.ptr.is_null() && src_geom.groups.len > 0 {
        unsafe {
            core::slice::from_raw_parts(
                src_geom.groups.ptr as *const DrawGroup,
                src_geom.groups.len,
            )
            .to_vec()
        }
    } else {
        Vec::new()
    };

    let raw_bytes: Vec<u8> = if !src_geom.raw_bytes.ptr.is_null() && src_geom.raw_bytes.len > 0 {
        unsafe { core::slice::from_raw_parts(src_geom.raw_bytes.ptr, src_geom.raw_bytes.len).to_vec() }
    } else {
        Vec::new()
    };

    let morph_count = src_geom.morph_targets.len;
    let mut morph_positions = Vec::with_capacity(morph_count);
    let mut morph_normals = Vec::with_capacity(morph_count);
    if !src_geom.morph_targets.ptr.is_null() && morph_count > 0 {
        let targets = unsafe {
            core::slice::from_raw_parts(
                src_geom.morph_targets.ptr as *const MorphTarget,
                morph_count,
            )
        };
        for mt in targets {
            let pos_src = if !mt.positions.ptr.is_null() && mt.positions.len > 0 {
                unsafe {
                    core::slice::from_raw_parts(mt.positions.ptr as *const [f32; 3], mt.positions.len)
                }
            } else {
                &[]
            };
            let mut pos_out = Vec::with_capacity(index_count);
            for &idx in indices {
                pos_out.push(pos_src[idx as usize]);
            }
            morph_positions.push(pos_out);

            let norm_out = if mt.normals_opt.cap != usize::MAX && !mt.normals_opt.ptr.is_null() {
                let n_src = unsafe {
                    core::slice::from_raw_parts(
                        mt.normals_opt.ptr as *const [f32; 3],
                        mt.normals_opt.len,
                    )
                };
                let mut n_vec = Vec::with_capacity(index_count);
                for &idx in indices {
                    n_vec.push(n_src[idx as usize]);
                }
                Some(n_vec)
            } else {
                None
            };
            morph_normals.push(norm_out);
        }
    }

    Some(NonIndexedGeometryData {
        vertices,
        uv2,
        skin_indices,
        skin_weights,
        groups,
        raw_bytes,
        morph_positions,
        morph_normals,
        flags: src_geom.flags,
        double_sided: src_geom.double_sided,
    })
}

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::{RustString, RustVec};

/// Recovered `DrawGroup` (`kr-assets::geometry`, kind: `struct`, confidence: `offset-inferred`, size: 12 bytes).
/// Source: linux-x64 ELF sub_8F4AE0 (crates/kr-assets/src/geometry.rs:108)
/// Notes: 12-byte draw group cloned in 12*n loop in sub_8F4AE0
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawGroup {
    pub start: u32, // +0x0 (0)
    pub count: u32, // +0x4 (4)
    pub material_index: u32, // +0x8 (8)
}
const _: () = assert!(core::mem::size_of::<DrawGroup>() == 12);

/// Recovered `GeometryVertex` (`kr-assets::geometry`, kind: `struct`, confidence: `offset-inferred`, size: 48 bytes).
/// Source: linux-x64 ELF sub_8F4AE0 (crates/kr-assets/src/geometry.rs:108)
/// Notes: 48-byte vertex copied via 3x 16-byte XMM loads/stores in sub_8F4AE0
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeometryVertex {
    pub pos: [f32; 3], // +0x0 (0)
    pub normal: [f32; 3], // +0xc (12)
    pub uv: [f32; 2], // +0x18 (24)
    pub tangent_or_color: [f32; 4], // +0x20 (32)
}
const _: () = assert!(core::mem::size_of::<GeometryVertex>() == 48);

/// Recovered `MorphTarget` (`kr-assets::geometry`, kind: `struct`, confidence: `offset-inferred`, size: 72 bytes).
/// Source: linux-x64 ELF sub_8F4AE0 (crates/kr-assets/src/geometry.rs:108)
/// Notes: 72-byte morph target in Geometry::morph_targets; normals_opt uses cap == -1 niche
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MorphTarget {
    pub name: RustString, // +0x0 (0) | Rust type: String
    pub positions: RustVec, // +0x18 (24) | Rust type: Vec<[f32; 3]>
    pub normals_opt: RustVec, // +0x30 (48) | Rust type: Option<Vec<[f32; 3]>>
}
const _: () = assert!(core::mem::size_of::<MorphTarget>() == core::mem::size_of::<usize>() * 9);

/// Recovered `Geometry` (`kr-assets::geometry`, kind: `struct`, confidence: `offset-inferred`, size: 368 bytes).
/// Source: linux-x64 ELF sub_8F4AE0 (crates/kr-assets/src/geometry.rs:108)
/// Notes: Exact size 0x170 (368 bytes) returned via sret memcpy in sub_8F4AE0 (Geometry::to_non_indexed)
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    pub _pad_0: [u8; 64], // +0x0
    pub skin_indices_cap: usize, // +0x40 (64)
    pub skin_indices_ptr: *mut [u16; 4], // +0x48 (72)
    pub skin_indices_len: usize, // +0x50 (80)
    pub skin_weights_cap: usize, // +0x58 (88)
    pub skin_weights_ptr: *mut [f32; 4], // +0x60 (96)
    pub skin_weights_len: usize, // +0x68 (104)
    pub _pad_1: [u8; 72], // +0x70
    pub skinning_niche: i64, // +0xb8 (184)
    pub _pad_2: [u8; 16], // +0xc0
    pub uv2_opt: RustVec, // +0xd0 (208) | Rust type: Option<Vec<[f32; 2]>>
    pub vertices: RustVec, // +0xe8 (232) | Rust type: Vec<GeometryVertex>
    pub indices: RustVec, // +0x100 (256) | Rust type: Vec<u32>
    pub groups: RustVec, // +0x118 (280) | Rust type: Vec<DrawGroup>
    pub raw_bytes: RustVec, // +0x130 (304) | Rust type: Vec<u8>
    pub morph_targets: RustVec, // +0x148 (328) | Rust type: Vec<MorphTarget>
    pub flags: u32, // +0x160 (352)
    pub double_sided: bool, // +0x164 (356)
    pub _pad_tail: [u8; 11], // +0x165..+0x170
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(core::mem::size_of::<Geometry>() == 368);

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x8f51f0 | source=crates/kr-assets/src/geometry.rs:123 | blocks=70 | chunks=2
#[allow(dead_code)]
struct Locals8F51F0 {
    a1: i64,
    result: u64,
    si128: i128,
    v10: u64,
    v11: i64,
    v12: u64,
    v13: u64,
    v14: u64,
    v15: u64,
    v16: i64,
    v17: i64,
    v18: f32,
    v19: f32,
    v2: u64,
    v20: f32,
    v21: i64,
    v22: f32,
    v23: f32,
    v24: f32,
    v25: f32,
    v26: f32,
    v27: f32,
    v28: f32,
    v29: f32,
    v3: u64,
    v30: f32,
    v31: f32,
    v32: f32,
    v33: f32,
    v34: f32,
    v35: f32,
    v36: f32,
    v37: u64,
    v38: i64,
    v39: u64,
    v4: i64,
    v40: f32,
    v41: f32,
    v42: f32,
    v43: f32,
    v44: f32,
    v45: f32,
    v46: f32,
    v47: f32,
    v48: f32,
    v49: f32,
    v5: i64,
    v50: f32,
    v51: f32,
    v52: u64,
    v53: i64,
    v55: i128,
    v56: i128,
    v57: i128,
    v58: i128,
    v59: i64,
    v6: u64,
    v60: i128,
    v61: i128,
    v62: i128,
    v63: i128,
    v64: i128,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i128,
    v7: i64,
    v70: i128,
    v71: i64,
    v72: f32,
    v73: f32,
    v74: f32,
    v75: f32,
    v76: f32,
    v77: f32,
    v78: i128,
    v79: i32,
    v8: i64,
    v9: u64,
    _ret: u64,
}

// split-helper 1/2 | addr=0x8f51f0 | source=crates/kr-assets/src/geometry.rs:123 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f51f0_part0(l: &mut Locals8F51F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            return Some(if ((l.a1.wrapping_add(352_i64)) != 0_i64) { 1 } else { 3 });
        }
        1 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v2 = ((l.a1.wrapping_add(240_i64)) as u64);
            l.v3 = ((l.a1.wrapping_add(248_i64)) as u64);
            l.v4 = (48_i64.wrapping_mul((l.v3 as i64)));
            return Some(if ((l.v3 as i64) != 0_i64) { 4 } else { 15 });
        }
        4 => {
            return Some(if ((l.v4.wrapping_sub(48_i64)) >= 336_i64) { 5 } else { 11 });
        }
        5 => {
            l.v6 = (((l.v2 as i64).wrapping_add(348_i64)) as u64);
            l.v5 = 0_i64;
            return Some(6);
        }
        6 => {
            let _ = (((l.v6 as i64).wrapping_sub(328_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(336_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(288_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(280_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(240_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(232_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(192_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(184_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(144_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(136_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(96_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(88_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(48_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_sub(40_i64)), 0_i64);
            let _ = (((l.v6 as i64).wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v6 as i64), 0_i64);
            l.v5 = (l.v5 as i64).wrapping_add(8_i64);
            l.v6 = ((l.v6 as i64).wrapping_add(384_i64) as u64);
            return Some(if (((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v4.wrapping_sub(48_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) & 1152921504606846968_i64) != l.v5) { 6 } else { 7 });
        }
        7 => {
            return Some(if (((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v4.wrapping_sub(48_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) & 7_i64) == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(16);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(12);
        }
        11 => {
            l.v5 = 0_i64;
            return Some(12);
        }
        12 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v7 = ((l.v2 as i64).wrapping_add(((48_i64.wrapping_mul(l.v5)).wrapping_add(12_i64))));
            l.v8 = 0_i64;
            return Some(13);
        }
        13 => {
            let _ = ((l.v7.wrapping_add((l.v8.wrapping_add(8_i64)))), 0_i64);
            let _ = ((l.v7.wrapping_add(l.v8)), 0_i64);
            l.v8 = (l.v8 as i64).wrapping_add(48_i64);
            return Some(if ((48_i64.wrapping_mul(((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v4.wrapping_sub(48_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) & 7_i64))) != l.v8) { 13 } else { 14 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v9 = ((l.a1.wrapping_add(272_i64)) as u64);
            return Some(if ((l.v9 as i64) != 0_i64) { 17 } else { 37 });
        }
        17 => {
            l.result = ((-6148914691236517205_i64.wrapping_mul((l.v9 as i64))) as u64);
            l.v10 = ((3_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v9 as i64).wrapping_div(_d) } }))) as u64);
            return Some(if ((l.v10 as i64) != 0_i64) { 18 } else { 36 });
        }
        18 => {
            l.v11 = (l.a1.wrapping_add(264_i64));
            l.v12 = (0_i64 as u64);
            return Some(19);
        }
        19 => {
            return Some(if true { 20 } else { 35 });
        }
        20 => {
            return Some(if (((l.v12 as i64).wrapping_add(1_i64)) >= (l.v9 as i64)) { 21 } else { 22 });
        }
        21 => {
            let _ = sub_172658(&[((l.v12 as i64).wrapping_add(1_i64)), (l.v9 as i64), 0_i64]);
            return Some(22);
        }
        22 => {
            return Some(if (((l.v12 as i64).wrapping_add(2_i64)) >= (l.v9 as i64)) { 23 } else { 24 });
        }
        23 => {
            let _ = sub_172658(&[((l.v12 as i64).wrapping_add(2_i64)), (l.v9 as i64), 0_i64]);
            return Some(24);
        }
        24 => {
            l.v13 = ((l.v11.wrapping_add((4_i64.wrapping_mul((l.v12 as i64))))) as u64);
            return Some(if ((l.v3 as i64) <= (l.v13 as i64)) { 25 } else { 26 });
        }
        25 => {
            let _ = sub_172658(&[(l.v11.wrapping_add((4_i64.wrapping_mul((l.v12 as i64))))), (l.v3 as i64), 0_i64]);
            return Some(26);
        }
        26 => {
            l.v14 = ((l.v11.wrapping_add(((4_i64.wrapping_mul((l.v12 as i64))).wrapping_add(4_i64)))) as u64);
            return Some(if ((l.v3 as i64) <= (l.v14 as i64)) { 27 } else { 29 });
        }
        27 => {
            return Some(50);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v15 = ((l.v11.wrapping_add(((4_i64.wrapping_mul((l.v12 as i64))).wrapping_add(8_i64)))) as u64);
            return Some(if ((l.v3 as i64) <= (l.v15 as i64)) { 30 } else { 31 });
        }
        30 => {
            let _ = sub_172658(&[(l.v11.wrapping_add(((4_i64.wrapping_mul((l.v12 as i64))).wrapping_add(8_i64)))), (l.v3 as i64), 0_i64]);
            return Some(31);
        }
        31 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v16 = ((l.v2 as i64).wrapping_add((48_i64.wrapping_mul((l.v13 as i64)))));
            l.v17 = (48_i64.wrapping_mul((l.v14 as i64)));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v18 = (((l.v2 as i64).wrapping_add(((48_i64.wrapping_mul((l.v14 as i64))).wrapping_add(8_i64)))) as f32);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v19 = (((l.v2 as i64).wrapping_add((48_i64.wrapping_mul((l.v14 as i64))))) as f32);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v20 = (((l.v2 as i64).wrapping_add(((48_i64.wrapping_mul((l.v14 as i64))).wrapping_add(4_i64)))) as f32);
            l.v21 = (48_i64.wrapping_mul((l.v15 as i64)));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v22 = ((((l.v2 as i64).wrapping_add((48_i64.wrapping_mul((l.v15 as i64))))).wrapping_sub((l.v19 as i64))) as f32);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v23 = ((((l.v2 as i64).wrapping_add(((48_i64.wrapping_mul((l.v15 as i64))).wrapping_add(4_i64)))).wrapping_sub((l.v20 as i64))) as f32);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v24 = ((((l.v2 as i64).wrapping_add(((48_i64.wrapping_mul((l.v15 as i64))).wrapping_add(8_i64)))).wrapping_sub((l.v18 as i64))) as f32);
            l.v25 = ((l.v16.wrapping_sub((l.v19 as i64))) as f32);
            l.v26 = (((l.v16.wrapping_add(1_i64)).wrapping_sub((l.v20 as i64))) as f32);
            l.v27 = (((l.v16.wrapping_add(2_i64)).wrapping_sub((l.v18 as i64))) as f32);
            l.v28 = ((((l.v27 as i64).wrapping_mul((l.v23 as i64))).wrapping_sub(((l.v26 as i64).wrapping_mul((l.v24 as i64))))) as f32);
            l.v29 = ((((l.v24 as i64).wrapping_mul((l.v25 as i64))).wrapping_sub(((l.v27 as i64).wrapping_mul((l.v22 as i64))))) as f32);
            l.v30 = ((((l.v26 as i64).wrapping_mul((l.v22 as i64))).wrapping_sub(((l.v25 as i64).wrapping_mul((l.v23 as i64))))) as f32);
            l.v31 = (((l.v16.wrapping_add(5_i64)).wrapping_add((l.v30 as i64))) as f32);
            l.v32 = (((l.v16.wrapping_add(4_i64)).wrapping_add((l.v29 as i64))) as f32);
            let _ = ((l.v16.wrapping_add(3_i64)), ((l.v16.wrapping_add(3_i64)).wrapping_add((l.v28 as i64))));
            let _ = ((l.v16.wrapping_add(4_i64)), (l.v32 as i64));
            let _ = ((l.v16.wrapping_add(5_i64)), (l.v31 as i64));
            l.v33 = ((((l.v2 as i64).wrapping_add((l.v17.wrapping_add(20_i64)))).wrapping_add((l.v30 as i64))) as f32);
            l.v34 = ((((l.v2 as i64).wrapping_add((l.v17.wrapping_add(16_i64)))).wrapping_add((l.v29 as i64))) as f32);
            let _ = (((l.v2 as i64).wrapping_add((l.v17.wrapping_add(12_i64)))), (((l.v2 as i64).wrapping_add((l.v17.wrapping_add(12_i64)))).wrapping_add((l.v28 as i64))));
            let _ = (((l.v2 as i64).wrapping_add((l.v17.wrapping_add(16_i64)))), (l.v34 as i64));
            let _ = (((l.v2 as i64).wrapping_add((l.v17.wrapping_add(20_i64)))), (l.v33 as i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v35 = (((l.v30 as i64).wrapping_add(((l.v2 as i64).wrapping_add(((48_i64.wrapping_mul((l.v15 as i64))).wrapping_add(20_i64)))))) as f32);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v36 = (((l.v29 as i64).wrapping_add(((l.v2 as i64).wrapping_add(((48_i64.wrapping_mul((l.v15 as i64))).wrapping_add(16_i64)))))) as f32);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v2 as i64).wrapping_add((l.v21.wrapping_add(12_i64)))), ((l.v28 as i64).wrapping_add(((l.v2 as i64).wrapping_add(((48_i64.wrapping_mul((l.v15 as i64))).wrapping_add(12_i64)))))));
            let _ = (((l.v2 as i64).wrapping_add((l.v21.wrapping_add(16_i64)))), (l.v36 as i64));
            let _ = (((l.v2 as i64).wrapping_add((l.v21.wrapping_add(20_i64)))), (l.v35 as i64));
            l.v12 = ((l.v12 as i64).wrapping_add(3_i64) as u64);
            return Some(if ((l.v12 as i64) >= (l.v10 as i64)) { 32 } else { 34 });
        }
        32 => {
            return Some(54);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(19);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(52);
        }
        37 => {
            l.result = ((-6148914691236517205_i64.wrapping_mul((l.v3 as i64))) as u64);
            l.v37 = ((3_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v3 as i64).wrapping_div(_d) } }))) as u64);
            return Some(if ((l.v37 as i64) != 0_i64) { 38 } else { 51 });
        }
        38 => {
            l.v38 = ((l.v2 as i64).wrapping_add(116_i64));
            l.v39 = (0_i64 as u64);
            return Some(39);
        }
        39 => {
            return Some(if true { 40 } else { 49 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x8f51f0 | source=crates/kr-assets/src/geometry.rs:123 | blocks=40..70
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f51f0_part1(l: &mut Locals8F51F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpgt_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sqrt_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fsqrt = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            l.v14 = (((l.v39 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v39 as i64).wrapping_add(1_i64)) >= (l.v3 as i64)) { 41 } else { 43 });
        }
        41 => {
            return Some(49);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(if (((l.v39 as i64).wrapping_add(2_i64)) >= (l.v3 as i64)) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_172658(&[((l.v39 as i64).wrapping_add(2_i64)), (l.v3 as i64), 0_i64]);
            return Some(45);
        }
        45 => {
            l.v40 = ((l.v38.wrapping_sub(15_i64)) as f32);
            l.v41 = ((l.v38.wrapping_sub(17_i64)) as f32);
            l.v42 = ((l.v38.wrapping_sub(16_i64)) as f32);
            l.v43 = (((l.v38.wrapping_sub(5_i64)).wrapping_sub((l.v41 as i64))) as f32);
            l.v44 = (((l.v38.wrapping_sub(4_i64)).wrapping_sub((l.v42 as i64))) as f32);
            l.v45 = (((l.v38.wrapping_sub(3_i64)).wrapping_sub((l.v40 as i64))) as f32);
            l.v46 = (((l.v38.wrapping_sub(29_i64)).wrapping_sub((l.v41 as i64))) as f32);
            l.v47 = (((l.v38.wrapping_sub(28_i64)).wrapping_sub((l.v42 as i64))) as f32);
            l.v48 = (((l.v38.wrapping_sub(27_i64)).wrapping_sub((l.v40 as i64))) as f32);
            l.v49 = ((((l.v48 as i64).wrapping_mul((l.v44 as i64))).wrapping_sub(((l.v47 as i64).wrapping_mul((l.v45 as i64))))) as f32);
            l.v50 = ((((l.v45 as i64).wrapping_mul((l.v46 as i64))).wrapping_sub(((l.v48 as i64).wrapping_mul((l.v43 as i64))))) as f32);
            l.v51 = ((((l.v47 as i64).wrapping_mul((l.v43 as i64))).wrapping_sub(((l.v46 as i64).wrapping_mul((l.v44 as i64))))) as f32);
            let _ = ((l.v38.wrapping_sub(26_i64)), (l.v49 as i64));
            let _ = ((l.v38.wrapping_sub(25_i64)), (l.v50 as i64));
            let _ = ((l.v38.wrapping_sub(24_i64)), (l.v51 as i64));
            let _ = ((l.v38.wrapping_sub(14_i64)), (l.v49 as i64));
            let _ = ((l.v38.wrapping_sub(13_i64)), (l.v50 as i64));
            let _ = ((l.v38.wrapping_sub(12_i64)), (l.v51 as i64));
            let _ = ((l.v38.wrapping_sub(2_i64)), (l.v49 as i64));
            let _ = ((l.v38.wrapping_sub(1_i64)), (l.v50 as i64));
            let _ = (l.v38, (l.v51 as i64));
            l.v39 = ((l.v39 as i64).wrapping_add(3_i64) as u64);
            l.v38 = (l.v38 as i64).wrapping_add(36_i64);
            return Some(if ((l.v39 as i64) >= (l.v37 as i64)) { 46 } else { 48 });
        }
        46 => {
            return Some(54);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(39);
        }
        49 => {
            return Some(50);
        }
        50 => {
            let _ = sub_172658(&[(l.v14 as i64), (l.v3 as i64), 0_i64]);
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if ((l.v3 as i64) != 0_i64) { 53 } else { 68 });
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.result = ((l.v2 as i64) as u64);
            return Some(if ((l.v4.wrapping_sub(48_i64)) < 144_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(61);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v52 = ((({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v4.wrapping_sub(48_i64)).wrapping_div(_d) } }).wrapping_add(1_i64)) as u64);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.result = (((l.v2 as i64).wrapping_add((48_i64.wrapping_mul(((l.v52 as i64) & 1152921504606846972_i64))))) as u64);
            l.v53 = ((l.v2 as i64).wrapping_add(12_i64));
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v55 = (_mm_load_si128(&[0_i64]) as i128);
            l.v56 = (_mm_load_si128(&[0_i64]) as i128);
            l.v57 = (_mm_load_si128(&[0_i64]) as i128);
            l.v58 = (_mm_load_si128(&[0_i64]) as i128);
            l.v59 = ((l.v52 as i64) & 1152921504606846972_i64);
            return Some(58);
        }
        58 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v60 = (_mm_movelh_ps(&[_mm_unpacklo_ps(&[l.v53, (l.v53.wrapping_add(12_i64))]), _mm_unpacklo_ps(&[(l.v53.wrapping_add(24_i64)), (l.v53.wrapping_add(36_i64))])]) as i128);
            l.v61 = (_mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v53.wrapping_add(1_i64)), (l.v53.wrapping_add(13_i64))]), _mm_unpacklo_ps(&[(l.v53.wrapping_add(25_i64)), (l.v53.wrapping_add(37_i64))])]) as i128);
            l.v62 = (_mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v53.wrapping_add(2_i64)), (l.v53.wrapping_add(14_i64))]), _mm_unpacklo_ps(&[(l.v53.wrapping_add(26_i64)), (l.v53.wrapping_add(38_i64))])]) as i128);
            l.v63 = (_mm_div_ps(&[0_i64, _mm_sqrt_ps(&[_mm_add_ps(&[_mm_mul_ps(&[(l.v62 as i64), (l.v62 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[(l.v61 as i64), (l.v61 as i64)]), _mm_mul_ps(&[(l.v60 as i64), (l.v60 as i64)])])])])]) as i128);
            l.v64 = (_mm_and_si128(&[_mm_cmpgt_epi32(&[_mm_xor_si128(&[_mm_add_epi32(&[(l.v63 as i64), -1_i64]), (l.v56 as i64)]), (l.v58 as i64)]), _mm_or_si128(&[_mm_cmpgt_epi32(&[_mm_xor_si128(&[_mm_sub_epi32(&[_mm_and_si128(&[(l.v63 as i64), (l.si128 as i64)]), (l.v55 as i64)]), (l.v56 as i64)]), (l.v57 as i64)]), _mm_cmpgt_epi32(&[0_i64, (l.v63 as i64)])])]) as i128);
            l.v65 = (_mm_mul_ps(&[(l.v60 as i64), (l.v63 as i64)]) as i128);
            l.v66 = (_mm_mul_ps(&[(l.v61 as i64), (l.v63 as i64)]) as i128);
            l.v67 = (_mm_mul_ps(&[(l.v63 as i64), (l.v62 as i64)]) as i128);
            l.v68 = (_mm_andnot_si128(&[(l.v64 as i64), (l.v65 as i64)]) as i128);
            l.v69 = (_mm_andnot_si128(&[(l.v64 as i64), (l.v66 as i64)]) as i128);
            l.v70 = (_mm_andnot_si128(&[(l.v64 as i64), (l.v67 as i64)]) as i128);
            let _ = (l.v53, _mm_cvtsi128_si32(&[(l.v68 as i64)]));
            let _ = ((l.v53.wrapping_add(1_i64)), _mm_cvtsi128_si32(&[(l.v69 as i64)]));
            let _ = _mm_storel_ps(&[(l.v53.wrapping_add(6_i64)), _mm_shuffle_ps(&[_mm_shuffle_ps(&[(l.v69 as i64), (l.v68 as i64), 17_i64]), (l.v68 as i64), 226_i64])]);
            let _ = ((l.v53.wrapping_add(12_i64)), (_mm_unpackhi_epi32(&[(l.v68 as i64), (l.v69 as i64)]).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[(l.v53.wrapping_add(18_i64)), _mm_shuffle_ps(&[_mm_shuffle_ps(&[(l.v69 as i64), (l.v68 as i64), 255_i64]), (l.v68 as i64), 226_i64])]);
            let _ = ((l.v53.wrapping_add(2_i64)), _mm_cvtsi128_si32(&[(l.v70 as i64)]));
            let _ = ((l.v53.wrapping_add(14_i64)), _mm_cvtsi128_si32(&[_mm_shuffle_epi32(&[(l.v70 as i64), 85_i64])]));
            let _ = ((l.v53.wrapping_add(26_i64)), _mm_cvtsi128_si32(&[_mm_shuffle_epi32(&[(l.v70 as i64), 238_i64])]));
            let _ = ((l.v53.wrapping_add(38_i64)), _mm_cvtsi128_si32(&[_mm_shuffle_epi32(&[(l.v70 as i64), 255_i64])]));
            l.v53 = (l.v53 as i64).wrapping_add(24_i64);
            l.v59 = (l.v59 as i64).wrapping_sub(4_i64);
            return Some(if (l.v59 != 0_i64) { 58 } else { 59 });
        }
        59 => {
            return Some(if ((l.v52 as i64) != ((l.v52 as i64) & 1152921504606846972_i64)) { 60 } else { 67 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v71 = (l.v4.wrapping_add((l.v2 as i64)));
            return Some(62);
        }
        62 => {
            l.v75 = (((l.result as i64).wrapping_add(12_i64)) as f32);
            l.v76 = (((l.result as i64).wrapping_add(16_i64)) as f32);
            l.v77 = (((l.result as i64).wrapping_add(20_i64)) as f32);
            l.v78 = (1065353216_i64 as i128);
            let _ = ((l.v78 as i64), ({ let _d = fsqrt(&[(((l.v77 as i64).wrapping_mul((l.v77 as i64))).wrapping_add((((l.v76 as i64).wrapping_mul((l.v76 as i64))).wrapping_add(((l.v75 as i64).wrapping_mul((l.v75 as i64)))))))]); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }));
            l.v79 = (_mm_cvtsi128_si32(&[(l.v78 as i64)]) as i32);
            return Some(if ((((l.v79 as i64) >= 0_i64) && ((((l.v79 as i64) & 2147483647_i64).wrapping_sub(8388608_i64)) < 2130706432_i64)) || (((l.v79 as i64).wrapping_sub(1_i64)) < 8388607_i64)) { 63 } else { 64 });
        }
        63 => {
            l.v72 = (((l.v75 as i64).wrapping_mul((l.v78 as i64))) as f32);
            l.v73 = (((l.v76 as i64).wrapping_mul((l.v78 as i64))) as f32);
            l.v74 = (((l.v77 as i64).wrapping_mul((l.v78 as i64))) as f32);
            return Some(65);
        }
        64 => {
            l.v72 = (((0.0_f64).to_bits() as i64) as f32);
            l.v73 = (((0.0_f64).to_bits() as i64) as f32);
            l.v74 = (((0.0_f64).to_bits() as i64) as f32);
            return Some(65);
        }
        65 => {
            let _ = (((l.result as i64).wrapping_add(12_i64)), (l.v72 as i64));
            let _ = (((l.result as i64).wrapping_add(16_i64)), (l.v73 as i64));
            let _ = (((l.result as i64).wrapping_add(20_i64)), (l.v74 as i64));
            l.result = ((l.result as i64).wrapping_add(48_i64) as u64);
            return Some(if ((l.result as i64) != l.v71) { 62 } else { 66 });
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = ((l.a1.wrapping_add(353_i64)), 1_i64);
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        69 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8f51f0 | size=1876B | source=crates/kr-assets/src/geometry.rs:123
// attributed_module=kr_assets::geometry | attr_crate=kr-assets | attr_source=crates/kr-assets/src/geometry.rs:122 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8f51f0(mut a1: i64) -> u64 {
    let mut l = Locals8F51F0 {
        a1,
        result: 0_u64,
        si128: 0_i128,
        v10: 0_u64,
        v11: 0_i64,
        v12: 0_u64,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0.0_f32,
        v19: 0.0_f32,
        v2: 0_u64,
        v20: 0.0_f32,
        v21: 0_i64,
        v22: 0.0_f32,
        v23: 0.0_f32,
        v24: 0.0_f32,
        v25: 0.0_f32,
        v26: 0.0_f32,
        v27: 0.0_f32,
        v28: 0.0_f32,
        v29: 0.0_f32,
        v3: 0_u64,
        v30: 0.0_f32,
        v31: 0.0_f32,
        v32: 0.0_f32,
        v33: 0.0_f32,
        v34: 0.0_f32,
        v35: 0.0_f32,
        v36: 0.0_f32,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_u64,
        v4: 0_i64,
        v40: 0.0_f32,
        v41: 0.0_f32,
        v42: 0.0_f32,
        v43: 0.0_f32,
        v44: 0.0_f32,
        v45: 0.0_f32,
        v46: 0.0_f32,
        v47: 0.0_f32,
        v48: 0.0_f32,
        v49: 0.0_f32,
        v5: 0_i64,
        v50: 0.0_f32,
        v51: 0.0_f32,
        v52: 0_u64,
        v53: 0_i64,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_i64,
        v70: 0_i128,
        v71: 0_i64,
        v72: 0.0_f32,
        v73: 0.0_f32,
        v74: 0.0_f32,
        v75: 0.0_f32,
        v76: 0.0_f32,
        v77: 0.0_f32,
        v78: 0_i128,
        v79: 0_i32,
        v8: 0_i64,
        v9: 0_u64,
        _ret: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_8f51f0_part0(&mut l, _pc),
            1 => sub_8f51f0_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=571 | chunks=15
#[allow(dead_code)]
struct Locals8F7CE0 {
    a1: u64,
    a2: i64,
    a3: i64,
    dest: i64,
    epi16: u32,
    i: u64,
    j: i64,
    k: i64,
    ptr: i64,
    s1: i64,
    s1a: u64,
    si128: i128,
    size: i64,
    src: i64,
    v10: u64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i8,
    v104: i64,
    v106: i64,
    v107: i128,
    v108: i128,
    v11: i64,
    v110: u32,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: u64,
    v115: i64,
    v116: i64,
    v117: f64,
    v118: i64,
    v119: f64,
    v12: i64,
    v120: i64,
    v121: f64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: f64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: f64,
    v131: i64,
    v132: f64,
    v133: i64,
    v134: i64,
    v135: f64,
    v136: i64,
    v137: i64,
    v138: i64,
    v139: f64,
    v14: i64,
    v140: i64,
    v141: f64,
    v142: i64,
    v143: f64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: f64,
    v151: i64,
    v152: f64,
    v153: i64,
    v154: f64,
    v155: i64,
    v156: f64,
    v157: i64,
    v158: i64,
    v159: u64,
    v16: i64,
    v161: i64,
    v162: i64,
    v163: i128,
    v164: i128,
    v166: i64,
    v167: i128,
    v169: i64,
    v17: u64,
    v170: i32,
    v171: bool,
    v172: i64,
    v173: i64,
    v174: f64,
    v175: i64,
    v176: i64,
    v177: f64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: f64,
    v183: i64,
    v184: f64,
    v185: i64,
    v186: u64,
    v187: i64,
    v188: i128,
    v189: i128,
    v19: u64,
    v190: i64,
    v191: i64,
    v192: i128,
    v193: i128,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v20: i128,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: u64,
    v208: i64,
    v209: i64,
    v21: i128,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i32,
    v216: i64,
    v217: i64,
    v218: u64,
    v219: u64,
    v22: f32,
    v220: i128,
    v221: i128,
    v223: i64,
    v224: u64,
    v225: i128,
    v227: i64,
    v228: i32,
    v23: f32,
    v230: i32,
    v231: i8,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: f64,
    v236: i64,
    v237: f64,
    v238: i64,
    v239: f64,
    v24: f32,
    v240: i64,
    v241: u64,
    v242: i64,
    v243: i64,
    v244: f64,
    v245: i64,
    v246: f64,
    v247: i64,
    v248: f64,
    v249: i64,
    v25: f32,
    v250: i64,
    v251: u64,
    v252: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i128,
    v260: i64,
    v261: u64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v267: i128,
    v269: i64,
    v27: i128,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i128,
    v274: i128,
    v275: i128,
    v276: i128,
    v277: u64,
    v278: f32,
    v279: i128,
    v28: i128,
    v280: i128,
    v281: i32,
    v282: i128,
    v283: i128,
    v284: i128,
    v285: u64,
    v286: f32,
    v287: i128,
    v288: f32,
    v289: i128,
    v29: i128,
    v290: f32,
    v291: u64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v30: f32,
    v301: u64,
    v304: i64,
    v305: i64,
    v306: i32,
    v307: i64,
    v308: i64,
    v31: f32,
    v310: i64,
    v311: i64,
    v312: u64,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: f32,
    v320: u64,
    v321: u64,
    v322: u64,
    v323: u64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i128,
    v328: i128,
    v329: i64,
    v33: i128,
    v330: u64,
    v331: i128,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i128,
    v338: i128,
    v339: i128,
    v34: i128,
    v340: i128,
    v341: i128,
    v342: i128,
    v343: i128,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: u64,
    v349: i64,
    v35: i128,
    v350: u64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: u64,
    v355: i64,
    v356: i64,
    v357: i128,
    v358: i64,
    v359: i128,
    v36: i128,
    v360: i64,
    v361: i128,
    v362: i64,
    v364: i64,
    v365: i64,
    v366: i128,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i128,
    v370: i64,
    v371: i128,
    v372: i128,
    v373: i128,
    v374: i64,
    v375: i64,
    v376: i128,
    v377: i64,
    v378: i64,
    v379: i128,
    v38: i128,
    v380: i64,
    v381: i128,
    v382: i64,
    v383: i128,
    v384: i64,
    v385: i128,
    v386: i64,
    v387: i128,
    v388: i128,
    v389: i64,
    v39: i128,
    v390: u64,
    v391: i64,
    v392: i128,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i128,
    v398: i64,
    v399: u64,
    v4: u64,
    v40: i128,
    v400: u64,
    v401: u64,
    v402: u64,
    v403: i64,
    v404: i128,
    v405: i128,
    v406: i128,
    v407: i64,
    v408: i128,
    v409: i64,
    v41: i128,
    v410: i128,
    v411: i64,
    v412: i128,
    v413: i128,
    v414: i128,
    v415: i128,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i128,
    v420: i128,
    v421: i64,
    v422: i128,
    v423: i64,
    v424: i128,
    v425: i64,
    v426: i128,
    v427: i64,
    v428: i128,
    v43: i128,
    v430: i64,
    v431: i64,
    v432: i64,
    v44: i128,
    v45: i64,
    v46: i128,
    v47: i64,
    v48: i64,
    v49: i128,
    v5: u64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: u64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: u64,
    v65: i64,
    v67: i64,
    v68: i64,
    v69: u64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i32,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: u64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: u64,
    v82: i64,
    v83: i64,
    v84: i128,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part0(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1938d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f31d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f5950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f5ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8faba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v367 = (l.a1 as i64);
            l.v5 = ((l.a2.wrapping_add(16_i64)) as u64);
            l.v306 = (l.a3 as i32);
            return Some(if ((l.v5 as i64) <= 1_i64) { 1 } else { 34 });
        }
        1 => {
            return Some(if ((l.v5 as i64) != 1_i64) { 2 } else { 4 });
        }
        2 => {
            l.v72 = (l.a3 as i32);
            l.v355 = 0_i64;
            l.v356 = 0_i64;
            l.v357 = (0_i64 as i128);
            l.v358 = 0_i64;
            l.v359 = (0_i64 as i128);
            l.v360 = 4_i64;
            l.v361 = (0_i64 as i128);
            l.v351 = -1_i64;
            l.v362 = (0_i64.wrapping_add(1_i64));
            let _ = (l.size, 0_i64);
            let _ = (((l.v366 as i64).wrapping_add(0_i64)), 0_i64);
            l.v352 = -1_i64;
            l.v364 = 8_i64;
            l.v365 = 0_i64;
            let _ = (((l.v366 as i64).wrapping_add(4_i64)), 0_i64);
            return Some(150);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.a1 = ((l.a2.wrapping_add(8_i64)) as u64);
            let _ = (0_i64, (l.a2.wrapping_add(40_i64)));
            return Some(if (0_i64 > (l.a1 as i64)) { 5 } else { 32 });
        }
        5 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v67 = (l.a2.wrapping_add(32_i64));
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v68 = (l.v67.wrapping_add((208_i64.wrapping_mul((l.a1 as i64)))));
            return Some(if ((l.v68.wrapping_add(56_i64)) != 0_i64) { 6 } else { 10 });
        }
        6 => {
            l.v69 = ((l.v68.wrapping_add(60_i64)) as u64);
            return Some(if ((l.a2.wrapping_add(64_i64)) > (l.v69 as i64)) { 7 } else { 9 });
        }
        7 => {
            let _ = sub_8f31d0(&[(l.v387 as i64), ((l.a2.wrapping_add(56_i64)).wrapping_add((368_i64.wrapping_mul((l.v69 as i64)))))]);
            let _ = memcpy(&[l.v344, (l.v387 as i64), 368_i64]);
            return Some(149);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(30);
        }
        10 => {
            l.v317 = l.a2;
            l.v73 = (l.v68.wrapping_add(112_i64));
            return Some(if (l.v73 != 0_i64) { 11 } else { 29 });
        }
        11 => {
            let _ = (((l.v387 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v387 as i64).wrapping_add(1_i64)), 16_i64);
            let _ = (((l.v388 as i64).wrapping_add(0_i64)), 0_i64);
            // field: Geometry::skin_weights_len (usize @ +104)
            l.v4 = ((l.v68.wrapping_add(104_i64)) as u64);
            l.v74 = (4_i64.wrapping_mul(l.v73));
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            l.i = (0_i64 as u64);
            l.v75 = 0_i64;
            return Some(12);
        }
        12 => {
            l.v76 = (((l.v4 as i64).wrapping_add(l.v75)) as u64);
            return Some(if (0_i64 <= (l.v76 as i64)) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_172658(&[((l.v4 as i64).wrapping_add(l.v75)), 0_i64, 0_i64]);
            return Some(14);
        }
        14 => {
            return Some(if ((l.v67.wrapping_add(((208_i64.wrapping_mul((l.v76 as i64))).wrapping_add(56_i64)))) != 0_i64) { 15 } else { 20 });
        }
        15 => {
            let _ = sub_8faba0(&[l.v431]);
            return Some(if (l.v432 != -1_i64) { 16 } else { 19 });
        }
        16 => {
            return Some(if ((l.i as i64) == ((l.v387 as i64).wrapping_add(0_i64))) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_1938d0(&[(l.v387 as i64)]);
            let _ = ((l.ptr.wrapping_add(0_i64)), ((l.v387 as i64).wrapping_add(1_i64)));
            return Some(18);
        }
        18 => {
            let _ = memmove(&[((l.ptr.wrapping_add(0_i64)).wrapping_add((368_i64.wrapping_mul(0_i64)))), l.v431, 368_i64]);
            let _ = (((l.v388 as i64).wrapping_add(0_i64)), (l.i as i64));
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v75 = (l.v75 as i64).wrapping_add(4_i64);
            return Some(if (l.v74 != l.v75) { 12 } else { 21 });
        }
        21 => {
            let _ = sub_8f5950(&[l.v344, (l.ptr.wrapping_add(0_i64)), (l.i as i64)]);
            return Some(if ((l.i as i64) != 0_i64) { 22 } else { 25 });
        }
        22 => {
            l.v104 = (l.ptr.wrapping_add(0_i64));
            return Some(23);
        }
        23 => {
            let _ = sub_8f5ec0(&[l.v104]);
            l.v104 = (l.v104 as i64).wrapping_add(368_i64);
            l.i = (l.i as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.i as i64) != 0_i64) { 23 } else { 24 });
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v72 = ((l.v306 as i64) as i32);
            return Some(if (((l.v387 as i64).wrapping_add(0_i64)) != 0_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = free(&[(l.ptr.wrapping_add(0_i64))]);
            return Some(27);
        }
        27 => {
            return Some(150);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v355 = 0_i64;
            l.v356 = 0_i64;
            l.v357 = (0_i64 as i128);
            l.v358 = 0_i64;
            l.v359 = (0_i64 as i128);
            l.v360 = 4_i64;
            l.v361 = (0_i64 as i128);
            l.v351 = -1_i64;
            l.v362 = (0_i64.wrapping_add(1_i64));
            let _ = (l.size, 0_i64);
            let _ = (((l.v366 as i64).wrapping_add(0_i64)), 0_i64);
            l.v352 = -1_i64;
            l.v364 = 8_i64;
            l.v365 = 0_i64;
            let _ = (((l.v366 as i64).wrapping_add(4_i64)), 0_i64);
            return Some(149);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(227);
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = ((l.v370.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v370.wrapping_add(1_i64)), 0_i64);
            let _ = (((l.v371 as i64).wrapping_add(0_i64)), 0_i64);
            l.v6 = (l.a2.wrapping_add(8_i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v308 = (l.a2.wrapping_add(32_i64));
            l.v325 = (l.v6.wrapping_add((4_i64.wrapping_mul((l.v5 as i64)))));
            l.v7 = l.v6;
            l.v4 = ((l.a2.wrapping_add(40_i64)) as u64);
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v323 = ((l.a2.wrapping_add(64_i64)) as u64);
            l.v317 = l.a2;
            l.v312 = ((l.a2.wrapping_add(56_i64)) as u64);
            l.v315 = 0_i64;
            l.v316 = 0_i64;
            l.v318 = (l.v4 as i64);
            return Some(35);
        }
        35 => {
            return Some(if (2_i64 != 0_i64) { 36 } else { 142 });
        }
        36 => {
            l.v311 = l.v7;
            l.v10 = (l.v7 as u64);
            return Some(if ((l.v4 as i64) <= (l.v10 as i64)) { 37 } else { 38 });
        }
        37 => {
            let _ = sub_172658(&[(l.v10 as i64), (l.v4 as i64), 0_i64]);
            return Some(38);
        }
        38 => {
            return Some(if ((((l.v308.wrapping_add(((52_i64.wrapping_mul((l.v10 as i64))).wrapping_add(14_i64)))) as u32) as i64) != 0_i64) { 39 } else { 45 });
        }
        39 => {
            let _ = sub_8faba0(&[l.src]);
            return Some(if (l.v430 != -1_i64) { 40 } else { 43 });
        }
        _ => None,
    }
}

// split-helper 2/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part1(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1938d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f31d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f3800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f5950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f5ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v11 = l.v316;
            return Some(if (l.v316 == (l.v370.wrapping_add(0_i64))) { 41 } else { 42 });
        }
        41 => {
            let _ = sub_1938d0(&[l.v370]);
            l.v11 = l.v316;
            l.v315 = (l.v370.wrapping_add(1_i64));
            return Some(42);
        }
        42 => {
            l.v8 = l.v11;
            let _ = memmove(&[(l.v315.wrapping_add((368_i64.wrapping_mul(l.v11)))), l.src, 368_i64]);
            l.v316 = (l.v8.wrapping_add(1_i64));
            let _ = (((l.v371 as i64).wrapping_add(0_i64)), (l.v8.wrapping_add(1_i64)));
            return Some(43);
        }
        43 => {
            l.v9 = l.v311;
            return Some(137);
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v12 = (l.v308.wrapping_add((52_i64.wrapping_mul((l.v10 as i64)))));
            l.v344 = 0_i64;
            l.v345 = 0_i64;
            l.v346 = 0_i64;
            l.v13 = (l.v12.wrapping_add(14_i64));
            return Some(if (l.v13 == 0_i64) { 46 } else { 53 });
        }
        46 => {
            l.v50 = 0_i64;
            return Some(47);
        }
        47 => {
            l.v9 = l.v311;
            return Some(if (l.v344 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(137);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            let _ = free(&[l.v50]);
            l.v9 = l.v311;
            return Some(137);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v14 = (l.v12.wrapping_add(13_i64));
            l.v15 = (4_i64.wrapping_mul(l.v13));
            l.s1 = 0_i64;
            l.i = (0_i64 as u64);
            l.v314 = 0_i64;
            l.v16 = l.v308;
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v14);
            l.v307 = l.v15;
            return Some(54);
        }
        54 => {
            l.v17 = ((l.v14.wrapping_add((l.i as i64))) as u64);
            return Some(if ((l.v4 as i64) <= (l.v17 as i64)) { 55 } else { 56 });
        }
        55 => {
            let _ = sub_172658(&[(l.v17 as i64), (l.v4 as i64), 0_i64]);
            return Some(56);
        }
        56 => {
            return Some(if ((((l.v16.wrapping_add(((52_i64.wrapping_mul((l.v17 as i64))).wrapping_add(14_i64)))) as u32) as i64) != 0_i64) { 57 } else { 69 });
        }
        57 => {
            l.v18 = (l.v16.wrapping_add((52_i64.wrapping_mul((l.v17 as i64)))));
            l.v19 = ((l.v18.wrapping_add(15_i64)) as u64);
            return Some(if ((l.v323 as i64) > (l.v19 as i64)) { 58 } else { 67 });
        }
        58 => {
            let _ = sub_8f31d0(&[(l.v387 as i64), ((l.v312 as i64).wrapping_add((368_i64.wrapping_mul((l.v19 as i64)))))]);
            return Some(if (((l.v405 as i64).wrapping_add(0_i64)) != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = sub_8f5ec0(&[(l.v387 as i64)]);
            return Some(66);
        }
        60 => {
            l.v20 = ((l.v18.wrapping_add(4_i64)) as i128);
            l.v21 = (_mm_shuffle_ps(&[l.v18, l.v18, 85_i64]) as i128);
            l.v22 = (_mm_unpackhi_pd(&[l.v18, l.v18]) as f32);
            l.v23 = ((_mm_shuffle_ps(&[l.v18, l.v18, 255_i64]).wrapping_add(0_i64)) as f32);
            l.v24 = (((l.v22 as i64).wrapping_add((l.v22 as i64))) as f32);
            l.v25 = ((((l.v18 as u32) as i64).wrapping_mul(((l.v22 as i64).wrapping_add((l.v22 as i64))))) as f32);
            l.v26 = (_mm_add_ps(&[l.v18, l.v18]) as i128);
            l.v27 = (_mm_shuffle_ps(&[(l.v26 as i64), (l.v26 as i64), 85_i64]) as i128);
            l.v28 = (l.v18 as i128);
            let _ = (((l.v28 as i64).wrapping_add(0_i64)), (((l.v18 as u32) as i64).wrapping_mul(((l.v27 as i64).wrapping_add(0_i64)))));
            l.v29 = (_mm_mul_ps(&[l.v18, (l.v26 as i64)]) as i128);
            let _ = (((l.v21 as i64).wrapping_add(0_i64)), (((l.v21 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v22 as i64).wrapping_add((l.v22 as i64))))));
            l.v30 = (((l.v22 as i64).wrapping_mul(((l.v22 as i64).wrapping_add((l.v22 as i64))))) as f32);
            let _ = (((l.v26 as i64).wrapping_add(0_i64)), (((l.v26 as i64).wrapping_add(0_i64)).wrapping_mul((l.v23 as i64))));
            let _ = (((l.v27 as i64).wrapping_add(0_i64)), (((l.v27 as i64).wrapping_add(0_i64)).wrapping_mul((l.v23 as i64))));
            l.v31 = (((l.v24 as i64).wrapping_mul((l.v23 as i64))) as f32);
            l.v32 = ((_mm_shuffle_ps(&[(l.v29 as i64), (l.v29 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v33 = (1065353216_i64 as i128);
            let _ = (((l.v33 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v32 as i64).wrapping_add((l.v30 as i64))))));
            l.v34 = ((l.v28 as i64) as i128);
            let _ = (((l.v34 as i64).wrapping_add(0_i64)), (((l.v28 as i64).wrapping_add(0_i64)).wrapping_add((l.v31 as i64))));
            l.v35 = (0_i64 as i128);
            let _ = (((l.v35 as i64).wrapping_add(0_i64)), ((l.v25 as i64).wrapping_sub(((l.v27 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v28 as i64).wrapping_add(0_i64)), (((l.v28 as i64).wrapping_add(0_i64)).wrapping_sub((l.v31 as i64))));
            l.v36 = (1065353216_i64 as i128);
            let _ = (((l.v36 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v30 as i64).wrapping_add(((l.v29 as i64).wrapping_add(0_i64)))))));
            l.v37 = (_mm_unpacklo_ps(&[(l.v28 as i64), (l.v36 as i64)]) as i128);
            l.v38 = (0_i64 as i128);
            let _ = (((l.v38 as i64).wrapping_add(0_i64)), (((l.v21 as i64).wrapping_add(0_i64)).wrapping_add(((l.v26 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v27 as i64).wrapping_add(0_i64)), (((l.v27 as i64).wrapping_add(0_i64)).wrapping_add((l.v25 as i64))));
            let _ = (((l.v21 as i64).wrapping_add(0_i64)), (((l.v21 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v26 as i64).wrapping_add(0_i64)))));
            l.v39 = (_mm_unpacklo_ps(&[(l.v27 as i64), (l.v21 as i64)]) as i128);
            l.v40 = (0_i64 as i128);
            let _ = (((l.v40 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v32 as i64).wrapping_add(((l.v29 as i64).wrapping_add(0_i64)))))));
            l.v41 = (_mm_movelh_ps(&[(l.v39 as i64), (l.v40 as i64)]) as i128);
            l.v42 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v20 as i64), (l.v20 as i64), 0_i64]), _mm_movelh_ps(&[(l.v37 as i64), (l.v38 as i64)])]) as i128);
            l.v43 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v20 as i64), (l.v20 as i64), 85_i64]), (l.v41 as i64)]) as i128);
            l.v44 = (_mm_shuffle_ps(&[_mm_shuffle_pd(&[(l.v18.wrapping_add(4_i64)), 0_i64, 2_i64]), (l.v18.wrapping_add(5_i64)), 76_i64]) as i128);
            l.v412 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v18.wrapping_add(7_i64)), (l.v18.wrapping_add(7_i64)), 0_i64]), _mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v33 as i64), (l.v34 as i64)]), (l.v35 as i64)])]) as i128);
            l.v413 = ((l.v42 as i64) as i128);
            l.v414 = ((l.v43 as i64) as i128);
            l.v415 = (_mm_shuffle_ps(&[(l.v44 as i64), (l.v44 as i64), 120_i64]) as i128);
            let _ = sub_8f3800(&[(l.v387 as i64), (l.v412 as i64)]);
            let _ = memcpy(&[l.dest, (l.v387 as i64), 328_i64]);
            l.v45 = l.v403;
            l.v46 = (_mm_load_si128(&[(l.v405 as i64)]) as i128);
            l.v412 = (_mm_load_si128(&[(l.v404 as i64)]) as i128);
            l.v413 = ((l.v46 as i64) as i128);
            return Some(if (l.v403 != -1_i64) { 61 } else { 65 });
        }
        61 => {
            l.v388 = ((l.v413 as i64) as i128);
            l.v387 = ((l.v412 as i64) as i128);
            l.v47 = l.v314;
            return Some(if (l.v314 == l.v344) { 62 } else { 63 });
        }
        62 => {
            let _ = sub_1938d0(&[l.v344]);
            l.s1 = l.v345;
            return Some(63);
        }
        63 => {
            l.v48 = (46_i64.wrapping_mul(l.v314));
            let _ = memmove(&[(l.s1.wrapping_add((46_i64.wrapping_mul(l.v314)))), l.dest, 328_i64]);
            let _ = ((l.s1.wrapping_add((l.v48.wrapping_add(41_i64)))), l.v45);
            l.v49 = (_mm_load_si128(&[(l.v388 as i64)]) as i128);
            let _ = ((l.s1.wrapping_add((l.v48.wrapping_add(42_i64)))), _mm_load_si128(&[(l.v387 as i64)]));
            let _ = ((l.s1.wrapping_add((l.v48.wrapping_add(44_i64)))), (l.v49 as i64));
            l.v314 = (l.v47.wrapping_add(1_i64));
            l.v346 = (l.v47.wrapping_add(1_i64));
            l.v4 = (l.v318 as u64);
            l.v14 = (l.ptr.wrapping_add(0_i64));
            l.v15 = l.v307;
            return Some(68);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v14 = (l.ptr.wrapping_add(0_i64));
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v16 = l.v308;
            return Some(69);
        }
        69 => {
            l.i = ((l.i as i64).wrapping_add(4_i64) as u64);
            return Some(if (l.v15 != (l.i as i64)) { 54 } else { 70 });
        }
        70 => {
            l.v50 = l.v345;
            return Some(if (l.v314 == 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(47);
        }
        72 => {
            return Some(73);
        }
        73 => {
            l.v313 = l.v345;
            let _ = sub_8f5950(&[(l.v387 as i64), l.v345, l.v314]);
            l.v51 = ((l.v371 as i64).wrapping_add(0_i64));
            return Some(if (((l.v371 as i64).wrapping_add(0_i64)) == (l.v370.wrapping_add(0_i64))) { 74 } else { 75 });
        }
        74 => {
            l.v64 = ((l.v4 as i64) as u64);
            l.v65 = ((l.v371 as i64).wrapping_add(0_i64));
            let _ = sub_1938d0(&[l.v370]);
            l.v51 = l.v65;
            l.v4 = ((l.v64 as i64) as u64);
            return Some(75);
        }
        75 => {
            l.v315 = (l.v370.wrapping_add(1_i64));
            l.v52 = l.v51;
            let _ = memcpy(&[((l.v370.wrapping_add(1_i64)).wrapping_add((368_i64.wrapping_mul(l.v51)))), (l.v387 as i64), 368_i64]);
            l.v316 = (l.v52.wrapping_add(1_i64));
            let _ = (((l.v371 as i64).wrapping_add(0_i64)), (l.v52.wrapping_add(1_i64)));
            l.i = (0_i64 as u64);
            return Some(76);
        }
        76 => {
            return Some(if ((l.i as i64) != l.v314) { 77 } else { 133 });
        }
        77 => {
            l.v53 = (l.v313.wrapping_add((368_i64.wrapping_mul((l.i as i64)))));
            return Some(if ((l.v53.wrapping_add(29_i64)) != 0_i64) { 79 } else { 80 });
        }
        78 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as u64;
            return Some(76);
        }
        79 => {
            let _ = free(&[(l.v53.wrapping_add(30_i64))]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part2(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.v53.wrapping_add(32_i64)) != 0_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = free(&[(l.v53.wrapping_add(33_i64))]);
            return Some(82);
        }
        82 => {
            return Some(if ((l.v53.wrapping_add(35_i64)) != 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = free(&[(l.v53.wrapping_add(36_i64))]);
            return Some(84);
        }
        84 => {
            l.v310 = (l.v53.wrapping_add(23_i64));
            l.v307 = (l.v313.wrapping_add((368_i64.wrapping_mul((l.i as i64)))));
            return Some(if (l.v310 != -1_i64) { 85 } else { 116 });
        }
        85 => {
            return Some(if ((l.v53.wrapping_add(8_i64)) != 0_i64) { 86 } else { 87 });
        }
        86 => {
            let _ = free(&[(l.v53.wrapping_add(9_i64))]);
            return Some(87);
        }
        87 => {
            return Some(if ((l.v53.wrapping_add(11_i64)) != 0_i64) { 88 } else { 89 });
        }
        88 => {
            let _ = free(&[(l.v53.wrapping_add(12_i64))]);
            return Some(89);
        }
        89 => {
            return Some(if ((l.v53.wrapping_add(14_i64)) != 0_i64) { 90 } else { 91 });
        }
        90 => {
            let _ = free(&[(l.v53.wrapping_add(15_i64))]);
            return Some(91);
        }
        91 => {
            l.v326 = (l.i as i64);
            return Some(if ((l.v53.wrapping_add(17_i64)) != 0_i64) { 92 } else { 93 });
        }
        92 => {
            let _ = free(&[(l.v53.wrapping_add(18_i64))]);
            return Some(93);
        }
        93 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v53.wrapping_add(21_i64)));
            l.s1 = (l.v53.wrapping_add(22_i64));
            return Some(if (l.s1 != 0_i64) { 94 } else { 111 });
        }
        94 => {
            l.j = 0_i64;
            return Some(95);
        }
        95 => {
            return Some(if (l.j != l.s1) { 96 } else { 110 });
        }
        96 => {
            l.v55 = ((l.ptr.wrapping_add(0_i64)).wrapping_add((56_i64.wrapping_mul(l.j))));
            return Some(if (l.v55 != 0_i64) { 98 } else { 99 });
        }
        97 => {
            l.j = (l.j.wrapping_add(1_i64));
            return Some(95);
        }
        98 => {
            let _ = free(&[(l.v55.wrapping_add(1_i64))]);
            return Some(99);
        }
        99 => {
            l.v56 = (l.v55.wrapping_add(4_i64));
            l.v57 = (l.v55.wrapping_add(5_i64));
            return Some(if (l.v57 != 0_i64) { 100 } else { 107 });
        }
        100 => {
            l.v58 = (l.v56.wrapping_add(5_i64));
            return Some(101);
        }
        101 => {
            return Some(if ((l.v58.wrapping_sub(5_i64)) != 0_i64) { 102 } else { 103 });
        }
        102 => {
            let _ = free(&[(l.v58.wrapping_sub(4_i64))]);
            return Some(103);
        }
        103 => {
            return Some(if ((l.v58.wrapping_sub(1_i64)) != 0_i64) { 104 } else { 105 });
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v58 = (l.v58 as i64).wrapping_add(8_i64);
            l.v57 = (l.v57 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v57 != 0_i64) { 101 } else { 106 });
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(if ((l.v55.wrapping_add(3_i64)) != 0_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = free(&[l.v56]);
            return Some(109);
        }
        109 => {
            return Some(95);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v53 = l.v307;
            return Some(if ((l.v307.wrapping_add(20_i64)) != 0_i64) { 112 } else { 113 });
        }
        112 => {
            let _ = free(&[(l.ptr.wrapping_add(0_i64))]);
            return Some(113);
        }
        113 => {
            l.v4 = (l.v318 as u64);
            l.i = (l.v326 as u64);
            return Some(if (l.v310 != 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = free(&[(l.v307.wrapping_add(24_i64))]);
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if ((l.v53.wrapping_add(38_i64)) != 0_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = free(&[(l.v53.wrapping_add(39_i64))]);
            return Some(118);
        }
        118 => {
            l.v59 = l.v53;
            l.v60 = ((l.v4 as i64) as u64);
            return Some(if ((l.v59.wrapping_add(26_i64)) > 0_i64) { 119 } else { 120 });
        }
        119 => {
            let _ = free(&[(l.v59.wrapping_add(27_i64))]);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part3(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f5950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f5ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v61 = (l.v59.wrapping_add(42_i64));
            l.v62 = (l.v59.wrapping_add(43_i64));
            return Some(if (l.v62 != 0_i64) { 121 } else { 130 });
        }
        121 => {
            l.v63 = (l.v61.wrapping_add(7_i64));
            return Some(122);
        }
        122 => {
            return Some(if ((l.v63.wrapping_sub(7_i64)) != 0_i64) { 123 } else { 124 });
        }
        123 => {
            let _ = free(&[(l.v63.wrapping_sub(6_i64))]);
            return Some(124);
        }
        124 => {
            return Some(if ((l.v63.wrapping_sub(4_i64)) != 0_i64) { 125 } else { 126 });
        }
        125 => {
            let _ = free(&[(l.v63.wrapping_sub(3_i64))]);
            return Some(126);
        }
        126 => {
            return Some(if ((l.v63.wrapping_sub(1_i64)) > 0_i64) { 127 } else { 128 });
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v63 = (l.v63 as i64).wrapping_add(9_i64);
            l.v62 = (l.v62 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v62 != 0_i64) { 122 } else { 129 });
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(if ((l.v307.wrapping_add(41_i64)) != 0_i64) { 131 } else { 132 });
        }
        131 => {
            let _ = free(&[l.v61]);
            return Some(132);
        }
        132 => {
            l.v4 = ((l.v60 as i64) as u64);
            return Some(76);
        }
        133 => {
            l.v9 = l.v311;
            l.v50 = l.v313;
            return Some(if (l.v344 != 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(51);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v7 = (l.v9.wrapping_add(4_i64));
            return Some(if (l.v7 != l.v325) { 138 } else { 140 });
        }
        138 => {
            return Some(35);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(142);
        }
        141 => {
            return Some(35);
        }
        142 => {
            l.v70 = (l.v370.wrapping_add(1_i64));
            l.v71 = ((l.v371 as i64).wrapping_add(0_i64));
            let _ = sub_8f5950(&[l.v344, (l.v370.wrapping_add(1_i64)), ((l.v371 as i64).wrapping_add(0_i64))]);
            return Some(if (l.v71 != 0_i64) { 143 } else { 146 });
        }
        143 => {
            l.v4 = (l.v70 as u64);
            return Some(144);
        }
        144 => {
            let _ = sub_8f5ec0(&[(l.v4 as i64)]);
            l.v4 = ((l.v4 as i64).wrapping_add(368_i64) as u64);
            l.v71 = (l.v71 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v71 != 0_i64) { 144 } else { 145 });
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(if ((l.v370.wrapping_add(0_i64)) != 0_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = free(&[l.v70]);
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v72 = ((l.v306 as i64) as i32);
            return Some(150);
        }
        150 => {
            return Some(if ((((l.v72 as i64) & 16777216_i64) == 0_i64) && (((l.v366 as i64).wrapping_add(1_i64)) != 0_i64)) { 151 } else { 160 });
        }
        151 => {
            return Some(if (((l.v72 as i64) & 1_i64) != 0_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(164);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(if (((l.v72 as i64) & 256_i64) != 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(533);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(547);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part4(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi128_si32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8dee30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f4150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f51f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_8f51f0(&[l.v344]);
            return Some(if (((l.v72 as i64) & 1_i64) == 0_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(155);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v312 = ((l.v357 as i64) as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 165 } else { 166 });
        }
        165 => {
            l.v77 = __readfsqword(&[4294967272_i64]);
            let _ = (0_i64, __readfsqword(&[4294967280_i64]));
            return Some(167);
        }
        166 => {
            l.v77 = sub_1846ab0(&[(l.a1 as i64), l.a2, l.a3]);
            let _ = (0_i64, (l.v301 as i64));
            let _ = __writefsqword(&[4294967280_i64, (l.v301 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(167);
        }
        167 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v77.wrapping_add(1_i64))]);
            let _ = sub_8dee30(&[(l.v387 as i64), 32_i64, (l.v312 as i64)]);
            l.v389 = l.v77;
            l.v390 = (0_i64 as u64);
            l.v327 = (_mm_loadu_si128(&[(l.v387 as i64)]) as i128);
            l.v328 = (_mm_loadu_si128(&[(l.v388 as i64)]) as i128);
            l.v329 = l.v77;
            l.v330 = (0_i64 as u64);
            l.v81 = ((l.size.wrapping_add(0_i64)) as u64);
            return Some(if ((l.size.wrapping_add(0_i64)) != 0_i64) { 168 } else { 174 });
        }
        168 => {
            l.v4 = (l.v362 as u64);
            l.v82 = malloc(&[(l.size.wrapping_add(0_i64))]);
            return Some(if (l.v82 == 0_i64) { 169 } else { 173 });
        }
        169 => {
            return Some(170);
        }
        170 => {
            let _ = sub_16c973(&[1_i64, (l.v81 as i64)]);
            return Some(171);
        }
        171 => {
            let _ = sub_16c973(&[8_i64, 0_i64]);
            return Some(172);
        }
        172 => {
            let _ = sub_172658(&[(l.i as i64), (l.v322 as i64), 0_i64]);
            return Some(173);
        }
        173 => {
            let _ = (0_i64, l.v82);
            let _ = memcpy(&[l.v82, (l.v4 as i64), (l.v81 as i64)]);
            return Some(175);
        }
        174 => {
            let _ = (0_i64, 1_i64);
            return Some(175);
        }
        175 => {
            l.v400 = ((l.v81 as i64) as u64);
            l.v401 = (0_i64 as u64);
            l.v402 = ((l.v81 as i64) as u64);
            l.v394 = 0_i64;
            l.v395 = 4_i64;
            let _ = (l.v396, 0_i64);
            let _ = ((l.v396.wrapping_add(16_i64)), 4_i64);
            l.v397 = (0_i64 as i128);
            l.v398 = 0_i64;
            l.v399 = (0_i64 as u64);
            l.v391 = -1_i64;
            l.v311 = (((((l.v311 as i64) >> 8) << 8) | ((((l.v366 as i64).wrapping_add(1_i64)) as u8) as i64)));
            let _ = (l.ptr, _mm_load_si128(&[(l.v366 as i64)]));
            let _ = (((l.v405 as i64).wrapping_add(0_i64)), _mm_cvtsi128_si32(&[l.ptr]));
            let _ = (((l.v392 as i64).wrapping_add(0_i64)), -1_i64);
            l.v403 = 0_i64;
            l.v404 = (0_i64 as i128);
            let _ = (((l.v405 as i64).wrapping_add(4_i64)), ((l.v366 as i64).wrapping_add(4_i64)));
            l.v323 = (l.v352 as u64);
            return Some(if (l.v352 == -1_i64) { 176 } else { 177 });
        }
        176 => {
            l.v83 = -1_i64;
            return Some(178);
        }
        177 => {
            let _ = (((l.v331 as i64).wrapping_add(1_i64)), 4_i64);
            l.v332 = 0_i64;
            l.v83 = 0_i64;
            return Some(178);
        }
        178 => {
            let _ = (((l.v331 as i64).wrapping_add(0_i64)), l.v83);
            l.v318 = l.v351;
            return Some(if (l.v351 == -1_i64) { 179 } else { 180 });
        }
        179 => {
            let _ = (((l.v385 as i64).wrapping_add(0_i64)), -1_i64);
            return Some(185);
        }
        180 => {
            let _ = sub_8f4150(&[(l.v412 as i64), l.v344, l.v78, ((l.v366 as i64).wrapping_add(1_i64)), l.v79, l.v80]);
            l.v305 = l.v421;
            let _ = (l.v304, (l.v420 as i64));
            l.v410 = ((l.v422 as i64) as i128);
            l.v411 = l.v423;
            l.v408 = ((l.v424 as i64) as i128);
            l.v409 = l.v425;
            l.v406 = ((l.v426 as i64) as i128);
            l.v407 = l.v427;
            l.v340 = ((l.v415 as i64) as i128);
            l.v339 = ((l.v414 as i64) as i128);
            l.v338 = ((l.v413 as i64) as i128);
            l.v337 = ((l.v412 as i64) as i128);
            return Some(if (l.v416 != 0_i64) { 181 } else { 182 });
        }
        181 => {
            let _ = free(&[l.v417]);
            return Some(182);
        }
        182 => {
            return Some(if (l.v418 != 0_i64) { 183 } else { 184 });
        }
        183 => {
            let _ = free(&[l.v419]);
            return Some(184);
        }
        184 => {
            l.v84 = (_mm_load_si128(&[(l.v338 as i64)]) as i128);
            let _ = (l.v370, (l.v337 as i64));
            l.v371 = ((l.v84 as i64) as i128);
            l.v372 = ((l.v339 as i64) as i128);
            l.v373 = ((l.v340 as i64) as i128);
            l.v374 = 0_i64;
            l.v375 = 2_i64;
            l.v376 = (0_i64 as i128);
            l.v377 = 4_i64;
            l.v378 = 0_i64;
            l.v379 = (l.v304 as i128);
            l.v380 = l.v305;
            l.v382 = l.v411;
            l.v381 = ((l.v410 as i64) as i128);
            l.v384 = l.v409;
            l.v383 = ((l.v408 as i64) as i128);
            l.v386 = l.v407;
            l.v385 = (_mm_load_si128(&[(l.v406 as i64)]) as i128);
            return Some(185);
        }
        185 => {
            l.v85 = l.v364;
            l.v313 = l.v365;
            l.v314 = (72_i64.wrapping_mul(l.v365));
            return Some(if (l.v365 == 0_i64) { 186 } else { 188 });
        }
        186 => {
            return Some(211);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v86 = l.v364;
            l.v319 = malloc(&[(72_i64.wrapping_mul(l.v365))]);
            return Some(if (l.v319 == 0_i64) { 189 } else { 191 });
        }
        189 => {
            return Some(225);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.i = (48_i64 as u64);
            l.v87 = l.v313;
            l.v88 = l.v86;
            return Some(192);
        }
        192 => {
            l.v81 = ((l.v88.wrapping_add(((l.i as i64).wrapping_sub(32_i64)))) as u64);
            return Some(if ((l.v81 as i64) != 0_i64) { 193 } else { 197 });
        }
        193 => {
            l.v4 = ((l.v88.wrapping_add(((l.i as i64).wrapping_sub(40_i64)))) as u64);
            l.v91 = malloc(&[(l.v88.wrapping_add(((l.i as i64).wrapping_sub(32_i64))))]);
            return Some(if (l.v91 == 0_i64) { 194 } else { 196 });
        }
        194 => {
            return Some(170);
        }
        195 => {
            return Some(196);
        }
        196 => {
            let _ = (0_i64, l.v91);
            let _ = memcpy(&[l.v91, (l.v4 as i64), (l.v81 as i64)]);
            return Some(198);
        }
        197 => {
            let _ = (0_i64, 1_i64);
            return Some(198);
        }
        198 => {
            l.v88 = l.v86;
            l.v89 = ((if ((l.v86.wrapping_add((l.i as i64))) == -1_i64) { 1_i64 } else { 0_i64 }).wrapping_neg());
            l.v90 = l.v319;
            let _ = ((l.v319.wrapping_add(((l.i as i64).wrapping_sub(48_i64)))), (l.v81 as i64));
            let _ = ((l.v90.wrapping_add(((l.i as i64).wrapping_sub(40_i64)))), 0_i64);
            let _ = ((l.v90.wrapping_add(((l.i as i64).wrapping_sub(32_i64)))), (l.v81 as i64));
            let _ = ((l.v90.wrapping_add(((l.i as i64).wrapping_sub(24_i64)))), 0_i64);
            let _ = ((l.v90.wrapping_add(((l.i as i64).wrapping_sub(16_i64)))), 4_i64);
            let _ = ((l.v90.wrapping_add(((l.i as i64).wrapping_sub(8_i64)))), 0_i64);
            let _ = ((l.v90.wrapping_add((l.i as i64))), l.v89);
            let _ = ((l.v90.wrapping_add(((l.i as i64).wrapping_add(8_i64)))), 4_i64);
            let _ = ((l.v90.wrapping_add(((l.i as i64).wrapping_add(16_i64)))), 0_i64);
            l.i = ((l.i as i64).wrapping_add(72_i64) as u64);
            l.v87 = (l.v87 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v87 != 0_i64) { 192 } else { 199 });
        }
        199 => {
            l.v85 = l.v86;
            l.v92 = malloc(&[256_i64]);
            return Some(if (l.v92 != 0_i64) { 200 } else { 216 });
        }
        _ => None,
    }
}

// split-helper 6/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part5(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            return Some(if true { 202 } else { 215 });
        }
        202 => {
            let _ = ((l.v304.wrapping_add(0_i64)), 0_i64);
            l.s1 = l.v92;
            let _ = ((l.v304.wrapping_add(1_i64)), l.v92);
            l.v305 = 0_i64;
            l.v4 = ((l.v359 as i64) as u64);
            let _ = (0_i64, (l.v359 as i64));
            return Some(if ((l.v359 as i64) == 0_i64) { 203 } else { 204 });
        }
        203 => {
            let _ = (0_i64, (l.v312 as i64));
            return Some(204);
        }
        204 => {
            return Some(if (0_i64 == 0_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(215);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v95 = malloc(&[(4_i64.wrapping_mul(0_i64))]);
            return Some(if (l.v95 != 0_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(219);
        }
        209 => {
            return Some(210);
        }
        210 => {
            let _ = sub_16c973(&[4_i64, (4_i64.wrapping_mul(0_i64))]);
            return Some(211);
        }
        211 => {
            l.v319 = 0_i64;
            l.v92 = malloc(&[256_i64]);
            return Some(if (l.v92 == 0_i64) { 212 } else { 214 });
        }
        212 => {
            return Some(217);
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(201);
        }
        215 => {
            return Some(218);
        }
        216 => {
            return Some(217);
        }
        217 => {
            let _ = sub_16c973(&[8_i64, 256_i64]);
            return Some(218);
        }
        218 => {
            l.v95 = 0_i64;
            return Some(219);
        }
        219 => {
            let _ = (((l.v337 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v337 as i64).wrapping_add(1_i64)), l.v95);
            let _ = (((l.v338 as i64).wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v4 as i64) != 0_i64) { 220 } else { 228 });
        }
        220 => {
            l.v96 = l.v358;
            l.v97 = ((4_i64.wrapping_mul((l.v4 as i64))) as u64);
            l.v98 = malloc(&[(l.v97 as i64)]);
            return Some(if (l.v98 != 0_i64) { 221 } else { 223 });
        }
        221 => {
            l.v99 = l.v98;
            let _ = memcpy(&[l.v98, l.v96, (l.v97 as i64)]);
            return Some(245);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            let _ = sub_16c973(&[4_i64, (l.v97 as i64)]);
            return Some(225);
        }
        225 => {
            let _ = sub_16c973(&[8_i64, l.v314]);
            return Some(226);
        }
        226 => {
            let _ = sub_16c973(&[4_i64, 0_i64]);
            return Some(227);
        }
        227 => {
            let _ = sub_172658(&[(l.a1 as i64), 0_i64, 0_i64]);
            return Some(228);
        }
        228 => {
            l.v100 = (l.v312 as i64);
            return Some(if ((l.v312 as i64) == 0_i64) { 229 } else { 231 });
        }
        229 => {
            let _ = (((l.v413 as i64).wrapping_add(0_i64)), ((l.v338 as i64).wrapping_add(0_i64)));
            l.v412 = (_mm_loadu_si128(&[(l.v337 as i64)]) as i128);
            l.v103 = (1_i64 as i8);
            l.v333 = 0_i64;
            return Some(481);
        }
        230 => {
            return Some(231);
        }
        231 => {
            l.v97 = ((4_i64.wrapping_mul((l.v312 as i64))) as u64);
            l.v101 = malloc(&[(l.v97 as i64)]);
            return Some(if (l.v101 == 0_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(224);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v99 = l.v101;
            return Some(if ((l.v312 as i64) < 8_i64) { 235 } else { 237 });
        }
        235 => {
            l.v102 = 0_i64;
            return Some(242);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v102 = ((l.v312 as i64) & 4294967288_i64);
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v106 = 0_i64;
            l.v107 = (_mm_load_si128(&[0_i64]) as i128);
            l.v108 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(238);
        }
        238 => {
            let _ = ((l.v99.wrapping_add(l.v106)), (l.si128 as i64));
            let _ = ((l.v99.wrapping_add((l.v106.wrapping_add(4_i64)))), _mm_add_epi32(&[(l.si128 as i64), (l.v107 as i64)]));
            l.v106 = (l.v106 as i64).wrapping_add(8_i64);
            l.si128 = (_mm_add_epi32(&[(l.si128 as i64), (l.v108 as i64)]) as i128);
            return Some(if (l.v102 != l.v106) { 238 } else { 239 });
        }
        239 => {
            return Some(if (l.v100 != l.v102) { 240 } else { 244 });
        }
        _ => None,
    }
}

// split-helper 7/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part6(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_extract_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_slli_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_srli_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(242);
        }
        242 => {
            let _ = ((l.v99.wrapping_add(l.v102)), l.v102);
            l.v102 = (l.v102 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v100 != l.v102) { 241 } else { 243 });
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            l.v325 = l.v356;
            l.epi16 = (_mm_extract_epi16(&[_mm_load_si128(&[l.ptr]), 1_i64]) as u32);
            l.v110 = (_mm_movemask_epi8(&[_mm_slli_epi16(&[_mm_unpacklo_epi64(&[_mm_unpacklo_epi32(&[_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[((l.epi16 as i64) & 1_i64)]), _mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 2_i64) != 0_i64) { 1_i64 } else { 0_i64 })])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 4_i64) != 0_i64) { 1_i64 } else { 0_i64 })]), _mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 8_i64) != 0_i64) { 1_i64 } else { 0_i64 })])])]), _mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 16_i64) != 0_i64) { 1_i64 } else { 0_i64 })]), _mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 32_i64) != 0_i64) { 1_i64 } else { 0_i64 })])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 64_i64) != 0_i64) { 1_i64 } else { 0_i64 })]), _mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 128_i64) != 0_i64) { 1_i64 } else { 0_i64 })])])])]), _mm_unpacklo_epi32(&[_mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 256_i64) != 0_i64) { 1_i64 } else { 0_i64 })]), _mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 512_i64) != 0_i64) { 1_i64 } else { 0_i64 })])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 1024_i64) != 0_i64) { 1_i64 } else { 0_i64 })]), _mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 2048_i64) != 0_i64) { 1_i64 } else { 0_i64 })])])]), _mm_unpacklo_epi16(&[_mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 4096_i64) != 0_i64) { 1_i64 } else { 0_i64 })]), _mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 8192_i64) != 0_i64) { 1_i64 } else { 0_i64 })])]), _mm_unpacklo_epi8(&[_mm_cvtsi32_si128(&[(if (((l.epi16 as i64) & 16384_i64) != 0_i64) { 1_i64 } else { 0_i64 })]), _mm_srli_epi32(&[_mm_cvtsi32_si128(&[(l.epi16 as i64)]), 15_i64])])])])]), 7_i64])]) as u32);
            l.v317 = (((((l.v317 as i64) >> 8) << 8) | ((((l.v110 as i64) & 1_i64) as u8) as i64)));
            l.v110 = ((l.v110 as i64).wrapping_shr(8_i64 as u32) as u32);
            l.v110 = ((((((l.v110 as i64) >> 8) << 8) | ((((l.v110 as i64) & 1_i64) as u8) as i64))) as u32);
            l.v316 = (((((l.v316 as i64) >> 32) << 32) | (((l.v110 as i64) as u32) as i64)));
            l.v322 = ((l.v354 as i64) as u64);
            l.v336 = l.v353;
            l.v335 = l.v347;
            l.v321 = ((l.v348 as i64) as u64);
            l.v320 = ((l.v350 as i64) as u64);
            l.v334 = l.v349;
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v111 = (l.v85.wrapping_add(64_i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v369 = (l.v319.wrapping_add(48_i64));
            l.v112 = l.v99;
            l.v307 = l.v111;
            l.v333 = l.v99;
            l.v315 = (l.v99.wrapping_add(({ let _d = 4_i64; if _d == 0 { 0_i64 } else { (l.v97 as i64).wrapping_div(_d) } })));
            return Some(246);
        }
        246 => {
            return Some(if (2_i64 != 0_i64) { 247 } else { 478 });
        }
        247 => {
            l.v114 = (l.v112 as u64);
            return Some(if ((l.v312 as i64) <= (l.v114 as i64)) { 248 } else { 249 });
        }
        248 => {
            let _ = sub_172658(&[l.v112, (l.v312 as i64), 0_i64]);
            return Some(249);
        }
        249 => {
            l.v305 = 0_i64;
            l.v326 = l.v112;
            return Some(if ((l.v304.wrapping_add(0_i64)) <= (0_i64.wrapping_add(2_i64))) { 250 } else { 251 });
        }
        250 => {
            let _ = sub_1925a0(&[l.v304, 0_i64, 3_i64, 8_i64, 8_i64]);
            l.s1 = (l.v304.wrapping_add(1_i64));
            l.v115 = l.v305;
            return Some(252);
        }
        251 => {
            l.v115 = 0_i64;
            return Some(252);
        }
        252 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (3_i64.wrapping_mul((l.v114 as i64))));
            l.v116 = (l.v325.wrapping_add((6_i64.wrapping_mul((l.v114 as i64)))));
            l.v117 = (sub_1fa1e30(&[(l.v116.wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v118 = (l.v117 as i64);
            return Some(if ((l.v117 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 253 } else { 254 });
        }
        253 => {
            l.v118 = 9223372036854775807_i64;
            return Some(254);
        }
        254 => {
            let _ = ((l.s1.wrapping_add(l.v115)), l.v118);
            l.v119 = (sub_1fa1e30(&[((l.v116.wrapping_add(1_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v120 = (l.v119 as i64);
            return Some(if ((l.v119 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 255 } else { 256 });
        }
        255 => {
            l.v120 = 9223372036854775807_i64;
            return Some(256);
        }
        256 => {
            let _ = ((l.s1.wrapping_add((l.v115.wrapping_add(1_i64)))), l.v120);
            l.v308 = l.v116;
            l.v121 = (sub_1fa1e30(&[((l.v116.wrapping_add(2_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v122 = (l.v121 as i64);
            return Some(if ((l.v121 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 257 } else { 258 });
        }
        257 => {
            l.v122 = 9223372036854775807_i64;
            return Some(258);
        }
        258 => {
            let _ = ((l.s1.wrapping_add((l.v115.wrapping_add(2_i64)))), l.v122);
            l.v123 = (l.v115.wrapping_add(3_i64));
            l.v124 = l.v123;
            l.v305 = l.v123;
            l.s1a = ((l.v114 as i64) as u64);
            return Some(if (l.v311 != 0_i64) { 259 } else { 288 });
        }
        259 => {
            return Some(if (((l.v304.wrapping_add(0_i64)).wrapping_sub(l.v123)) <= (0_i64.wrapping_add(2_i64))) { 260 } else { 261 });
        }
        260 => {
            let _ = sub_1925a0(&[l.v304, l.v123, 3_i64, 8_i64, 8_i64]);
            l.v124 = l.v305;
            return Some(261);
        }
        261 => {
            l.v125 = (l.v304.wrapping_add(1_i64));
            l.v126 = l.v308;
            l.v127 = (sub_1fa1e30(&[((l.v308.wrapping_add(3_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v128 = (l.v127 as i64);
            return Some(if ((l.v127 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 262 } else { 263 });
        }
        262 => {
            l.v128 = 9223372036854775807_i64;
            return Some(263);
        }
        263 => {
            l.v129 = l.v124;
            let _ = ((l.v125.wrapping_add(l.v124)), l.v128);
            l.v130 = (sub_1fa1e30(&[((l.v126.wrapping_add(4_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v131 = (l.v130 as i64);
            return Some(if ((l.v130 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 264 } else { 265 });
        }
        264 => {
            l.v131 = 9223372036854775807_i64;
            return Some(265);
        }
        265 => {
            let _ = ((l.v125.wrapping_add((l.v124.wrapping_add(1_i64)))), l.v131);
            l.v132 = (sub_1fa1e30(&[((l.v126.wrapping_add(5_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v133 = (l.v132 as i64);
            return Some(if ((l.v132 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 266 } else { 267 });
        }
        266 => {
            l.v133 = 9223372036854775807_i64;
            return Some(267);
        }
        267 => {
            let _ = ((l.v125.wrapping_add((l.v124.wrapping_add(2_i64)))), l.v133);
            l.v124 = (l.v124.wrapping_add(3_i64));
            l.v305 = (l.v129.wrapping_add(3_i64));
            return Some(if (l.v317 == 0_i64) { 268 } else { 287 });
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(if (l.v316 != 0_i64) { 270 } else { 272 });
        }
        270 => {
            return Some(302);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(if ((l.v323 as i64) != -1_i64) { 274 } else { 276 });
        }
        274 => {
            return Some(316);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(277);
        }
        277 => {
            return Some(if (l.v318 != -1_i64) { 278 } else { 280 });
        }
        278 => {
            return Some(329);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part7(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(if (l.v313 != 0_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(349);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(285);
        }
        285 => {
            l.i = ((l.s1a as i64) as u64);
            return Some(376);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(292);
        }
        288 => {
            return Some(if (l.v317 == 0_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(269);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(if (((l.v304.wrapping_add(0_i64)).wrapping_sub(l.v124)) <= (0_i64.wrapping_add(1_i64))) { 293 } else { 294 });
        }
        293 => {
            let _ = sub_1925a0(&[l.v304, l.v124, 2_i64, 8_i64, 8_i64]);
            l.v124 = l.v305;
            return Some(294);
        }
        294 => {
            l.v172 = (l.v304.wrapping_add(1_i64));
            l.v173 = l.v308;
            l.v174 = (sub_1fa1e30(&[((l.v308.wrapping_add(6_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v175 = (l.v174 as i64);
            return Some(if ((l.v174 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 295 } else { 296 });
        }
        295 => {
            l.v175 = 9223372036854775807_i64;
            return Some(296);
        }
        296 => {
            l.v176 = l.v124;
            let _ = ((l.v172.wrapping_add(l.v124)), l.v175);
            l.v177 = (sub_1fa1e30(&[((l.v173.wrapping_add(7_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v178 = (l.v177 as i64);
            return Some(if ((l.v177 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 297 } else { 298 });
        }
        297 => {
            l.v178 = 9223372036854775807_i64;
            return Some(298);
        }
        298 => {
            let _ = ((l.v172.wrapping_add((l.v124.wrapping_add(1_i64)))), l.v178);
            l.v124 = (l.v124.wrapping_add(2_i64));
            l.v305 = (l.v176.wrapping_add(2_i64));
            l.v114 = ((l.s1a as i64) as u64);
            return Some(if (l.v316 == 0_i64) { 299 } else { 301 });
        }
        299 => {
            return Some(273);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(if (((l.v304.wrapping_add(0_i64)).wrapping_sub(l.v124)) <= (0_i64.wrapping_add(3_i64))) { 303 } else { 304 });
        }
        303 => {
            let _ = sub_1925a0(&[l.v304, l.v124, 4_i64, 8_i64, 8_i64]);
            l.v124 = l.v305;
            return Some(304);
        }
        304 => {
            l.v310 = (l.v304.wrapping_add(1_i64));
            l.v134 = l.v308;
            l.v135 = (sub_1fa1e30(&[((l.v308.wrapping_add(8_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v136 = (l.v135 as i64);
            return Some(if ((l.v135 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 305 } else { 306 });
        }
        305 => {
            l.v136 = 9223372036854775807_i64;
            return Some(306);
        }
        306 => {
            l.v137 = l.v124;
            l.v138 = l.v310;
            let _ = ((l.v310.wrapping_add(l.v137)), l.v136);
            l.v139 = (sub_1fa1e30(&[((l.v134.wrapping_add(9_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v140 = (l.v139 as i64);
            return Some(if ((l.v139 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 307 } else { 308 });
        }
        307 => {
            l.v140 = 9223372036854775807_i64;
            return Some(308);
        }
        308 => {
            let _ = ((l.v138.wrapping_add((l.v137.wrapping_add(1_i64)))), l.v140);
            l.v141 = (sub_1fa1e30(&[((l.v134.wrapping_add(10_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v142 = (l.v141 as i64);
            return Some(if ((l.v141 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 309 } else { 310 });
        }
        309 => {
            l.v142 = 9223372036854775807_i64;
            return Some(310);
        }
        310 => {
            let _ = ((l.v138.wrapping_add((l.v137.wrapping_add(2_i64)))), l.v142);
            l.v143 = (sub_1fa1e30(&[((l.v134.wrapping_add(11_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v144 = (l.v143 as i64);
            return Some(if ((l.v143 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 311 } else { 312 });
        }
        311 => {
            l.v144 = 9223372036854775807_i64;
            return Some(312);
        }
        312 => {
            let _ = ((l.v138.wrapping_add((l.v137.wrapping_add(3_i64)))), l.v144);
            l.v124 = (l.v137.wrapping_add(1_i64));
            l.v305 = (l.v137.wrapping_add(1_i64));
            l.v114 = ((l.s1a as i64) as u64);
            return Some(if ((l.v323 as i64) == -1_i64) { 313 } else { 315 });
        }
        313 => {
            return Some(277);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(316);
        }
        316 => {
            return Some(if ((l.v322 as i64) <= (l.v114 as i64)) { 317 } else { 318 });
        }
        317 => {
            let _ = sub_172658(&[(l.v114 as i64), (l.v322 as i64), 0_i64]);
            return Some(318);
        }
        318 => {
            return Some(if (((l.v304.wrapping_add(0_i64)).wrapping_sub(l.v124)) <= (0_i64.wrapping_add(1_i64))) { 319 } else { 320 });
        }
        319 => {
            let _ = sub_1925a0(&[l.v304, l.v124, 2_i64, 8_i64, 8_i64]);
            l.v179 = l.v305;
            return Some(321);
        }
        _ => None,
    }
}

// split-helper 9/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part8(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v179 = l.v124;
            return Some(321);
        }
        321 => {
            l.v180 = (l.v304.wrapping_add(1_i64));
            l.v181 = l.v336;
            l.v182 = (sub_1fa1e30(&[((l.v336.wrapping_add((2_i64.wrapping_mul((l.v114 as i64))))).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v183 = (l.v182 as i64);
            return Some(if ((l.v182 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 322 } else { 323 });
        }
        322 => {
            l.v183 = 9223372036854775807_i64;
            return Some(323);
        }
        323 => {
            let _ = ((l.v180.wrapping_add(l.v179)), l.v183);
            l.v184 = (sub_1fa1e30(&[((l.v181.wrapping_add(((2_i64.wrapping_mul((l.v114 as i64))).wrapping_add(1_i64)))).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v185 = (l.v184 as i64);
            return Some(if ((l.v184 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 324 } else { 325 });
        }
        324 => {
            l.v185 = 9223372036854775807_i64;
            return Some(325);
        }
        325 => {
            let _ = ((l.v180.wrapping_add((l.v179.wrapping_add(1_i64)))), l.v185);
            l.v124 = (l.v179.wrapping_add(2_i64));
            l.v305 = (l.v179.wrapping_add(2_i64));
            l.v111 = l.v307;
            return Some(if (l.v318 == -1_i64) { 326 } else { 328 });
        }
        326 => {
            return Some(281);
        }
        327 => {
            return Some(328);
        }
        328 => {
            return Some(329);
        }
        329 => {
            return Some(if ((l.v321 as i64) <= (l.s1a as i64)) { 330 } else { 331 });
        }
        330 => {
            let _ = sub_172658(&[(l.s1a as i64), (l.v321 as i64), 0_i64]);
            return Some(331);
        }
        331 => {
            return Some(if (((l.v304.wrapping_add(0_i64)).wrapping_sub(l.v124)) <= (0_i64.wrapping_add(3_i64))) { 332 } else { 333 });
        }
        332 => {
            let _ = sub_1925a0(&[l.v304, l.v124, 4_i64, 8_i64, 8_i64]);
            l.v124 = l.v305;
            return Some(333);
        }
        333 => {
            l.v145 = (l.v304.wrapping_add(1_i64));
            l.v146 = l.v335;
            let _ = (((l.v304.wrapping_add(1_i64)).wrapping_add(l.v124)), (l.v335.wrapping_add((8_i64.wrapping_mul((l.s1a as i64))))));
            let _ = ((l.v145.wrapping_add((l.v124.wrapping_add(1_i64)))), (l.v146.wrapping_add(((8_i64.wrapping_mul((l.s1a as i64))).wrapping_add(2_i64)))));
            let _ = ((l.v145.wrapping_add((l.v124.wrapping_add(2_i64)))), (l.v146.wrapping_add(((8_i64.wrapping_mul((l.s1a as i64))).wrapping_add(4_i64)))));
            let _ = ((l.v145.wrapping_add((l.v124.wrapping_add(3_i64)))), (l.v146.wrapping_add(((8_i64.wrapping_mul((l.s1a as i64))).wrapping_add(6_i64)))));
            l.v147 = (l.v124.wrapping_add(1_i64));
            l.v305 = l.v147;
            return Some(if ((l.v320 as i64) <= (l.s1a as i64)) { 334 } else { 335 });
        }
        334 => {
            let _ = sub_172658(&[(l.s1a as i64), (l.v320 as i64), 0_i64]);
            return Some(335);
        }
        335 => {
            l.v148 = l.v147;
            return Some(if (((l.v304.wrapping_add(0_i64)).wrapping_sub(l.v147)) <= (0_i64.wrapping_add(3_i64))) { 336 } else { 337 });
        }
        336 => {
            let _ = sub_1925a0(&[l.v304, l.v147, 4_i64, 8_i64, 8_i64]);
            l.v145 = (l.v304.wrapping_add(1_i64));
            l.v148 = l.v305;
            return Some(337);
        }
        337 => {
            l.v149 = (l.v334.wrapping_add((16_i64.wrapping_mul((l.s1a as i64)))));
            l.v150 = (sub_1fa1e30(&[(l.v149.wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v151 = (l.v150 as i64);
            return Some(if ((l.v150 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 338 } else { 339 });
        }
        338 => {
            l.v151 = 9223372036854775807_i64;
            return Some(339);
        }
        339 => {
            let _ = ((l.v145.wrapping_add(l.v148)), l.v151);
            l.v152 = (sub_1fa1e30(&[((l.v149.wrapping_add(1_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v153 = (l.v152 as i64);
            return Some(if ((l.v152 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 340 } else { 341 });
        }
        340 => {
            l.v153 = 9223372036854775807_i64;
            return Some(341);
        }
        341 => {
            let _ = ((l.v145.wrapping_add((l.v148.wrapping_add(1_i64)))), l.v153);
            l.v154 = (sub_1fa1e30(&[((l.v149.wrapping_add(2_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v155 = (l.v154 as i64);
            return Some(if ((l.v154 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 342 } else { 343 });
        }
        342 => {
            l.v155 = 9223372036854775807_i64;
            return Some(343);
        }
        343 => {
            let _ = ((l.v145.wrapping_add((l.v148.wrapping_add(2_i64)))), l.v155);
            l.v156 = (sub_1fa1e30(&[((l.v149.wrapping_add(3_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v157 = (l.v156 as i64);
            return Some(if ((l.v156 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 344 } else { 345 });
        }
        344 => {
            l.v157 = 9223372036854775807_i64;
            return Some(345);
        }
        345 => {
            let _ = ((l.v145.wrapping_add((l.v148.wrapping_add(3_i64)))), l.v157);
            l.v124 = (l.v148.wrapping_add(1_i64));
            l.v305 = (l.v148.wrapping_add(1_i64));
            return Some(if (l.v313 == 0_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(285);
        }
        347 => {
            return Some(348);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v186 = (0_i64 as u64);
            l.i = ((l.s1a as i64) as u64);
            return Some(350);
        }
        350 => {
            l.v241 = ((l.v111.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v186 as i64).wrapping_div(_d) } }).wrapping_sub(3_i64)))) as u64);
            return Some(if ((l.v241 as i64) <= (l.i as i64)) { 351 } else { 352 });
        }
        351 => {
            let _ = sub_172658(&[(l.i as i64), (l.v241 as i64), 0_i64]);
            return Some(352);
        }
        352 => {
            l.v242 = ((4_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))).wrapping_add((l.v111.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v186 as i64).wrapping_div(_d) } }).wrapping_sub(4_i64))))));
            l.v310 = (4_i64.wrapping_mul((l.ptr.wrapping_add(0_i64))));
            return Some(if (((l.v304.wrapping_add(0_i64)).wrapping_sub(l.v124)) <= (0_i64.wrapping_add(2_i64))) { 353 } else { 354 });
        }
        353 => {
            let _ = sub_1925a0(&[l.v304, l.v124, 3_i64, 8_i64, 8_i64]);
            l.v243 = l.v305;
            return Some(355);
        }
        354 => {
            l.v243 = l.v124;
            return Some(355);
        }
        355 => {
            l.v233 = (l.v304.wrapping_add(1_i64));
            l.v244 = (sub_1fa1e30(&[(l.v242.wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v245 = (l.v244 as i64);
            return Some(if ((l.v244 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 356 } else { 357 });
        }
        356 => {
            l.v245 = 9223372036854775807_i64;
            return Some(357);
        }
        357 => {
            let _ = ((l.v233.wrapping_add(l.v243)), l.v245);
            l.v246 = (sub_1fa1e30(&[((l.v242.wrapping_add(1_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v247 = (l.v246 as i64);
            return Some(if ((l.v246 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 358 } else { 359 });
        }
        358 => {
            l.v247 = 9223372036854775807_i64;
            return Some(359);
        }
        359 => {
            let _ = ((l.v233.wrapping_add((l.v243.wrapping_add(1_i64)))), l.v247);
            l.v248 = (sub_1fa1e30(&[((l.v242.wrapping_add(2_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v249 = (l.v248 as i64);
            return Some(if ((l.v248 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 360 } else { 361 });
        }
        _ => None,
    }
}

// split-helper 10/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part9(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1e30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8defd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v249 = 9223372036854775807_i64;
            return Some(361);
        }
        361 => {
            let _ = ((l.v233.wrapping_add((l.v243.wrapping_add(2_i64)))), l.v249);
            l.v250 = (l.v243.wrapping_add(3_i64));
            l.v124 = l.v250;
            l.v305 = l.v250;
            l.v111 = l.v307;
            return Some(if ((l.v307.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v186 as i64).wrapping_div(_d) } }).wrapping_sub(2_i64)))) != -1_i64) { 362 } else { 374 });
        }
        362 => {
            l.v251 = ((l.v307.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v186 as i64).wrapping_div(_d) } }))) as u64);
            return Some(if ((l.v251 as i64) <= (l.s1a as i64)) { 363 } else { 364 });
        }
        363 => {
            let _ = sub_172658(&[(l.s1a as i64), (l.v251 as i64), 0_i64]);
            return Some(364);
        }
        364 => {
            l.v252 = (l.v310.wrapping_add((l.v307.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v186 as i64).wrapping_div(_d) } }).wrapping_sub(1_i64))))));
            return Some(if (((l.v304.wrapping_add(0_i64)).wrapping_sub(l.v250)) <= (0_i64.wrapping_add(2_i64))) { 365 } else { 366 });
        }
        365 => {
            let _ = sub_1925a0(&[l.v304, l.v250, 3_i64, 8_i64, 8_i64]);
            l.v233 = (l.v304.wrapping_add(1_i64));
            l.v234 = l.v305;
            return Some(367);
        }
        366 => {
            l.v234 = l.v250;
            return Some(367);
        }
        367 => {
            l.v235 = (sub_1fa1e30(&[(l.v252.wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v236 = (l.v235 as i64);
            return Some(if ((l.v235 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 368 } else { 369 });
        }
        368 => {
            l.v236 = 9223372036854775807_i64;
            return Some(369);
        }
        369 => {
            let _ = ((l.v233.wrapping_add(l.v234)), l.v236);
            l.v237 = (sub_1fa1e30(&[((l.v252.wrapping_add(1_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v238 = (l.v237 as i64);
            return Some(if ((l.v237 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 370 } else { 371 });
        }
        370 => {
            l.v238 = 9223372036854775807_i64;
            return Some(371);
        }
        371 => {
            let _ = ((l.v233.wrapping_add((l.v234.wrapping_add(1_i64)))), l.v238);
            l.v239 = (sub_1fa1e30(&[((l.v252.wrapping_add(2_i64)).wrapping_mul(((10000.0_f64).to_bits() as i64)))]) as f64);
            l.v240 = (l.v239 as i64);
            return Some(if ((l.v239 as i64) > ((9.223372036854775e18_f64).to_bits() as i64)) { 372 } else { 373 });
        }
        372 => {
            l.v240 = 9223372036854775807_i64;
            return Some(373);
        }
        373 => {
            let _ = ((l.v233.wrapping_add((l.v234.wrapping_add(2_i64)))), l.v240);
            l.v124 = (l.v234.wrapping_add(3_i64));
            l.v305 = (l.v234.wrapping_add(3_i64));
            l.v111 = l.v307;
            return Some(374);
        }
        374 => {
            l.i = ((l.s1a as i64) as u64);
            l.v186 = ((l.v186 as i64).wrapping_add(72_i64) as u64);
            return Some(if (l.v314 != (l.v186 as i64)) { 350 } else { 375 });
        }
        375 => {
            return Some(376);
        }
        376 => {
            return Some(if (((l.v328 as i64).wrapping_add(1_i64)) != 0_i64) { 377 } else { 395 });
        }
        377 => {
            l.v158 = (l.v304.wrapping_add(1_i64));
            l.v159 = (sub_8defd0(&[l.v329, (l.v330 as i64), (l.v304.wrapping_add(1_i64)), l.v124]) as u64);
            let _ = (0_i64, ((l.v159 as i64).wrapping_shr((57_i64 as u32))));
            l.v161 = ((l.v327 as i64).wrapping_add(1_i64));
            l.v162 = ((l.v327 as i64).wrapping_add(0_i64));
            l.v163 = (_mm_cvtsi32_si128(&[((l.v159 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v164 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v163 as i64), (l.v163 as i64)]), 0_i64]), 68_i64]) as i128);
            l.k = 0_i64;
            return Some(378);
        }
        378 => {
            return Some(if true { 379 } else { 394 });
        }
        379 => {
            l.v166 = (l.v161 & (l.v159 as i64));
            l.v167 = (_mm_loadu_si128(&[(l.v166.wrapping_add(l.v162))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v167 as i64), (l.v164 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 381 } else { 390 });
        }
        380 => {
            l.k = (l.k as i64).wrapping_add(16_i64);
            return Some(378);
        }
        381 => {
            l.v310 = l.v166;
            l.s1 = l.v158;
            l.v343 = ((l.v164 as i64) as i128);
            l.v324 = l.v161;
            let _ = (((l.v342 as i64).wrapping_add(0_i64)), l.k);
            l.v341 = ((l.v167 as i64) as i128);
            return Some(382);
        }
        382 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (32_i64.wrapping_mul((l.v161 & (l.v166.wrapping_add(0_i64))))));
            l.v169 = (l.v162.wrapping_sub(0_i64));
            return Some(if ((l.v124 == (l.v162.wrapping_sub((0_i64.wrapping_sub(16_i64))))) && (bcmp(&[l.s1, (l.v169.wrapping_sub(24_i64)), (8_i64.wrapping_mul(l.v124))]) == 0_i64)) { 383 } else { 388 });
        }
        383 => {
            l.v215 = ((l.v169.wrapping_sub(8_i64)) as i32);
            l.v216 = ((l.v338 as i64).wrapping_add(0_i64));
            l.v111 = l.v307;
            l.v217 = l.v315;
            return Some(if (((l.v338 as i64).wrapping_add(0_i64)) == ((l.v337 as i64).wrapping_add(0_i64))) { 384 } else { 386 });
        }
        384 => {
            return Some(471);
        }
        385 => {
            return Some(386);
        }
        386 => {
            return Some(473);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v170 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v170 = ((((((l.v170 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v171 = ((if ((l.v170 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v170 as i64));
            l.v166 = l.v310;
            l.v158 = l.s1;
            l.v164 = (_mm_load_si128(&[(l.v343 as i64)]) as i128);
            l.v161 = l.v324;
            l.k = ((l.v342 as i64).wrapping_add(0_i64));
            l.v167 = (_mm_load_si128(&[(l.v341 as i64)]) as i128);
            return Some(if (!((l.v171 as i64) != 0_i64)) { 382 } else { 389 });
        }
        389 => {
            return Some(390);
        }
        390 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v167 as i64), -1_i64])]));
            l.v111 = l.v307;
            return Some(if (0_i64 != 0_i64) { 391 } else { 393 });
        }
        391 => {
            return Some(394);
        }
        392 => {
            return Some(393);
        }
        393 => {
            l.v159 = ((l.v166.wrapping_add((l.k.wrapping_add(16_i64)))) as u64);
            return Some(378);
        }
        394 => {
            return Some(395);
        }
        395 => {
            l.v187 = l.v396;
            l.v188 = (l.v308 as i128);
            l.v189 = ((l.v308.wrapping_add(4_i64)) as i128);
            l.v414 = ((l.v308.wrapping_add(8_i64)) as i128);
            l.v413 = ((l.v189 as i64) as i128);
            l.v412 = ((l.v188 as i64) as i128);
            return Some(if (l.v396 == l.v394) { 396 } else { 397 });
        }
        396 => {
            let _ = sub_193520(&[l.v394]);
            return Some(397);
        }
        397 => {
            l.v190 = (48_i64.wrapping_mul(l.v187));
            l.v310 = l.v187;
            l.v191 = l.v395;
            l.v192 = (_mm_load_si128(&[(l.v412 as i64)]) as i128);
            l.v193 = (_mm_load_si128(&[(l.v413 as i64)]) as i128);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v395.wrapping_add((l.v190.wrapping_add(32_i64)))), _mm_load_si128(&[(l.v414 as i64)]));
            let _ = ((l.v191.wrapping_add((l.v190.wrapping_add(16_i64)))), (l.v193 as i64));
            let _ = ((l.v191.wrapping_add(l.v190)), (l.v192 as i64));
            let _ = (l.v396, (l.v187.wrapping_add(1_i64)));
            return Some(if (((l.v323 as i64) != -1_i64) && (((l.v331 as i64).wrapping_add(0_i64)) != -1_i64)) { 398 } else { 404 });
        }
        398 => {
            return Some(if ((l.v322 as i64) <= (l.i as i64)) { 399 } else { 401 });
        }
        399 => {
            return Some(172);
        }
        _ => None,
    }
}

// split-helper 11/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part10(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18dd00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193600 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193670 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1936e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8defd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            l.v194 = (l.v336.wrapping_add((2_i64.wrapping_mul((l.i as i64)))));
            l.v195 = l.v332;
            return Some(if (l.v332 == ((l.v331 as i64).wrapping_add(0_i64))) { 402 } else { 403 });
        }
        402 => {
            let _ = sub_193590(&[(l.v331 as i64)]);
            return Some(403);
        }
        403 => {
            let _ = ((((l.v331 as i64).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v195)))), l.v194);
            l.v332 = (l.v195.wrapping_add(1_i64));
            return Some(404);
        }
        404 => {
            return Some(if ((l.v318 != -1_i64) && (((l.v385 as i64).wrapping_add(0_i64)) != -1_i64)) { 405 } else { 414 });
        }
        405 => {
            return Some(if ((l.v321 as i64) <= (l.i as i64)) { 406 } else { 407 });
        }
        406 => {
            let _ = sub_172658(&[(l.i as i64), (l.v321 as i64), 0_i64]);
            return Some(407);
        }
        407 => {
            l.v196 = (l.v335.wrapping_add((8_i64.wrapping_mul((l.i as i64)))));
            l.v197 = (l.v376 as i64);
            return Some(if ((l.v376 as i64) == l.v374) { 408 } else { 409 });
        }
        408 => {
            let _ = sub_193600(&[l.v374]);
            return Some(409);
        }
        409 => {
            let _ = ((l.v375.wrapping_add((8_i64.wrapping_mul(l.v197)))), l.v196);
            let _ = ((l.v376 as i64), (l.v197.wrapping_add(1_i64)));
            return Some(if ((l.v320 as i64) <= (l.i as i64)) { 410 } else { 411 });
        }
        410 => {
            let _ = sub_172658(&[(l.i as i64), (l.v320 as i64), 0_i64]);
            return Some(411);
        }
        411 => {
            l.v412 = ((l.v334.wrapping_add((16_i64.wrapping_mul((l.i as i64))))) as i128);
            l.v198 = l.v378;
            return Some(if (l.v378 == ((l.v376 as i64).wrapping_add(1_i64))) { 412 } else { 413 });
        }
        412 => {
            let _ = sub_193670(&[((l.v376 as i64).wrapping_add(8_i64))]);
            return Some(413);
        }
        413 => {
            let _ = ((l.v377.wrapping_add((16_i64.wrapping_mul(l.v198)))), _mm_load_si128(&[(l.v412 as i64)]));
            l.v378 = (l.v198.wrapping_add(1_i64));
            return Some(414);
        }
        414 => {
            l.v199 = l.v313;
            l.v200 = l.v369;
            l.v201 = l.v111;
            return Some(if (l.v313 != 0_i64) { 415 } else { 428 });
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v207 = ((l.v201.wrapping_sub(3_i64)) as u64);
            return Some(if ((l.v207 as i64) <= (l.i as i64)) { 417 } else { 418 });
        }
        417 => {
            let _ = sub_172658(&[(l.i as i64), (l.v207 as i64), 0_i64]);
            return Some(418);
        }
        418 => {
            l.v208 = (l.v201.wrapping_sub(4_i64));
            let _ = (((l.v412 as i64).wrapping_add(2_i64)), (l.v208.wrapping_add(((4_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))).wrapping_add(8_i64)))));
            let _ = (((l.v412 as i64).wrapping_add(0_i64)), (l.v208.wrapping_add((4_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))))));
            l.v209 = (l.v200.wrapping_sub(1_i64));
            return Some(if (l.v209 == (l.v200.wrapping_sub(3_i64))) { 419 } else { 420 });
        }
        419 => {
            let _ = sub_1936e0(&[(l.v200.wrapping_sub(3_i64))]);
            return Some(420);
        }
        420 => {
            l.v210 = (l.v200.wrapping_sub(2_i64));
            l.v211 = (3_i64.wrapping_mul(l.v209));
            let _ = ((l.v210.wrapping_add(((4_i64.wrapping_mul(l.v211)).wrapping_add(8_i64)))), ((l.v412 as i64).wrapping_add(2_i64)));
            let _ = ((l.v210.wrapping_add((4_i64.wrapping_mul(l.v211)))), ((l.v412 as i64).wrapping_add(0_i64)));
            let _ = ((l.v200.wrapping_sub(1_i64)), (l.v209.wrapping_add(1_i64)));
            l.v212 = l.v200;
            return Some(if ((l.v200 != -1_i64) && ((l.v201.wrapping_sub(2_i64)) != -1_i64)) { 421 } else { 426 });
        }
        421 => {
            return Some(if (l.v201 <= (l.i as i64)) { 422 } else { 423 });
        }
        422 => {
            let _ = sub_172658(&[(l.i as i64), l.v201, 0_i64]);
            return Some(423);
        }
        423 => {
            l.v213 = (l.v201.wrapping_sub(1_i64));
            let _ = (((l.v412 as i64).wrapping_add(2_i64)), (l.v213.wrapping_add(((4_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))).wrapping_add(8_i64)))));
            let _ = (((l.v412 as i64).wrapping_add(0_i64)), (l.v213.wrapping_add((4_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))))));
            l.v214 = (l.v200.wrapping_add(2_i64));
            return Some(if (l.v214 == l.v212) { 424 } else { 425 });
        }
        424 => {
            let _ = sub_1936e0(&[l.v200]);
            return Some(425);
        }
        425 => {
            l.v205 = (l.v200.wrapping_add(1_i64));
            l.v206 = (3_i64.wrapping_mul(l.v214));
            let _ = ((l.v205.wrapping_add(((4_i64.wrapping_mul(l.v206)).wrapping_add(8_i64)))), ((l.v412 as i64).wrapping_add(2_i64)));
            let _ = ((l.v205.wrapping_add((4_i64.wrapping_mul(l.v206)))), ((l.v412 as i64).wrapping_add(0_i64)));
            let _ = ((l.v200.wrapping_add(2_i64)), (l.v214.wrapping_add(1_i64)));
            return Some(426);
        }
        426 => {
            l.v201 = (l.v201 as i64).wrapping_add(9_i64);
            l.v200 = (l.v200 as i64).wrapping_add(9_i64);
            l.v199 = (l.v199 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v199 != 0_i64) { 416 } else { 427 });
        }
        427 => {
            return Some(428);
        }
        428 => {
            l.v202 = (l.v304.wrapping_add(1_i64));
            let _ = (0_i64, (8_i64.wrapping_mul(l.v124)));
            l.s1 = (l.v304.wrapping_add(1_i64));
            return Some(if (l.v124 != 0_i64) { 429 } else { 433 });
        }
        429 => {
            l.v203 = malloc(&[(8_i64.wrapping_mul(l.v124))]);
            return Some(if (l.v203 == 0_i64) { 430 } else { 432 });
        }
        430 => {
            return Some(171);
        }
        431 => {
            return Some(432);
        }
        432 => {
            l.v204 = l.v203;
            let _ = memcpy(&[l.v203, l.v202, (8_i64.wrapping_mul(l.v124))]);
            l.v308 = l.v124;
            return Some(434);
        }
        433 => {
            l.v204 = 0_i64;
            l.v308 = 0_i64;
            return Some(434);
        }
        434 => {
            l.v218 = (sub_8defd0(&[l.v329, (l.v330 as i64), l.v204, l.v124]) as u64);
            return Some(if (((l.v328 as i64).wrapping_add(0_i64)) == 0_i64) { 435 } else { 436 });
        }
        435 => {
            let _ = sub_18dd00(&[(l.v327 as i64), l.v329]);
            return Some(436);
        }
        436 => {
            l.v94 = ((l.v327 as i64).wrapping_add(1_i64));
            l.v93 = ((l.v327 as i64).wrapping_add(0_i64));
            l.v219 = (((l.v218 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v220 = (_mm_cvtsi32_si128(&[((l.v218 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v221 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v220 as i64), (l.v220 as i64)]), 0_i64]), 68_i64]) as i128);
            let _ = (0_i64, 0_i64);
            l.v223 = 0_i64;
            return Some(437);
        }
        437 => {
            return Some(if (2_i64 != 0_i64) { 438 } else { 458 });
        }
        438 => {
            l.v224 = ((l.v94 & (l.v218 as i64)) as u64);
            l.v225 = (_mm_loadu_si128(&[(l.v93.wrapping_add((l.v224 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v225 as i64), (l.v221 as i64)])]));
            return Some(if (0_i64 == 0_i64) { 439 } else { 456 });
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part11(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f42a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            l.v111 = l.v307;
            return Some(if (0_i64 != 1_i64) { 441 } else { 446 });
        }
        441 => {
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v225 as i64)]));
            return Some(if (0_i64 == 0_i64) { 442 } else { 445 });
        }
        442 => {
            let _ = (0_i64, 0_i64);
            return Some(443);
        }
        443 => {
            l.v218 = ((l.v223.wrapping_add(((l.v224 as i64).wrapping_add(16_i64)))) as u64);
            l.v223 = (l.v223 as i64).wrapping_add(16_i64);
            return Some(437);
        }
        444 => {
            return Some(445);
        }
        445 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v94 & ((l.v224 as i64).wrapping_add(0_i64))));
            return Some(446);
        }
        446 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v225 as i64), -1_i64])]) != 0_i64) { 447 } else { 454 });
        }
        447 => {
            l.v231 = ((l.v93.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v231 as i64) >= 0_i64) { 448 } else { 449 });
        }
        448 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v93])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v231 = ((l.v93.wrapping_add(0_i64)) as i8);
            return Some(449);
        }
        449 => {
            let _ = ((l.v93.wrapping_add(0_i64)), (l.v219 as i64));
            let _ = (((l.v93.wrapping_add(1_i64)).wrapping_add((l.v94 & (0_i64.wrapping_sub(16_i64))))), (l.v219 as i64));
            l.v328 = (_mm_sub_epi64(&[_mm_load_si128(&[(l.v328 as i64)]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v231 as i64) & 1_i64)]), 0_i64, 2_i64])]) as i128);
            l.v232 = (l.v93.wrapping_add((-2_i64.wrapping_mul(0_i64))));
            let _ = (((l.v232.wrapping_add(-2_i64)).wrapping_add(0_i64)), l.v308);
            let _ = (((l.v232.wrapping_add(-2_i64)).wrapping_add(1_i64)), l.v204);
            let _ = (((l.v232.wrapping_add(-1_i64)).wrapping_add(0_i64)), l.v124);
            l.v215 = (l.v310 as i32);
            let _ = (((l.v232.wrapping_add(-1_i64)).wrapping_add(2_i64)), l.v310);
            l.v216 = ((l.v338 as i64).wrapping_add(0_i64));
            l.v217 = l.v315;
            return Some(if (((l.v338 as i64).wrapping_add(0_i64)) != ((l.v337 as i64).wrapping_add(0_i64))) { 450 } else { 452 });
        }
        450 => {
            return Some(473);
        }
        451 => {
            return Some(452);
        }
        452 => {
            return Some(471);
        }
        453 => {
            return Some(454);
        }
        454 => {
            let _ = (0_i64, 1_i64);
            return Some(443);
        }
        455 => {
            return Some(456);
        }
        456 => {
            return Some(458);
        }
        457 => {
            return Some(437);
        }
        458 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v204);
            let _ = (((l.v343 as i64).wrapping_add(0_i64)), l.v93);
            l.v324 = l.v94;
            l.v342 = ((l.v221 as i64) as i128);
            let _ = (((l.v341 as i64).wrapping_add(0_i64)), l.v223);
            l.v368 = 0_i64;
            l.v428 = ((l.v225 as i64) as i128);
            return Some(459);
        }
        459 => {
            return Some(if true { 460 } else { 467 });
        }
        460 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v227 = (l.v93.wrapping_add((-2_i64.wrapping_mul((l.v94 & ((l.v224 as i64).wrapping_add(0_i64)))))));
            return Some(if ((l.v124 == ((l.v227.wrapping_add(-1_i64)).wrapping_add(0_i64))) && (bcmp(&[(l.ptr.wrapping_add(0_i64)), ((l.v227.wrapping_add(-2_i64)).wrapping_add(1_i64)), (8_i64.wrapping_mul(l.v124))]) == 0_i64)) { 461 } else { 463 });
        }
        461 => {
            return Some(467);
        }
        462 => {
            return Some(463);
        }
        463 => {
            l.v228 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v228 = ((((((l.v228 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            l.v171 = ((if ((l.v228 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = (0_i64, (l.v228 as i64));
            l.v204 = (l.ptr.wrapping_add(0_i64));
            l.v93 = ((l.v343 as i64).wrapping_add(0_i64));
            l.v94 = l.v324;
            l.v221 = (_mm_load_si128(&[(l.v342 as i64)]) as i128);
            l.v223 = ((l.v341 as i64).wrapping_add(0_i64));
            let _ = (0_i64, l.v368);
            l.v225 = (_mm_load_si128(&[(l.v428 as i64)]) as i128);
            return Some(if ((l.v171 as i64) != 0_i64) { 464 } else { 466 });
        }
        464 => {
            return Some(440);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(459);
        }
        467 => {
            l.v230 = (l.v310 as i32);
            let _ = (((l.v227.wrapping_add(-1_i64)).wrapping_add(2_i64)), l.v310);
            l.v215 = ((l.v230 as i64) as i32);
            l.v111 = l.v307;
            return Some(if (l.v124 != 0_i64) { 468 } else { 469 });
        }
        468 => {
            let _ = free(&[(l.ptr.wrapping_add(0_i64))]);
            return Some(469);
        }
        469 => {
            l.v216 = ((l.v338 as i64).wrapping_add(0_i64));
            l.v217 = l.v315;
            return Some(if (((l.v338 as i64).wrapping_add(0_i64)) == ((l.v337 as i64).wrapping_add(0_i64))) { 470 } else { 472 });
        }
        470 => {
            return Some(471);
        }
        471 => {
            let _ = sub_44f42a(&[(l.v337 as i64)]);
            return Some(472);
        }
        472 => {
            return Some(473);
        }
        473 => {
            l.v113 = (l.v326.wrapping_add(1_i64));
            let _ = ((((l.v337 as i64).wrapping_add(1_i64)).wrapping_add((4_i64.wrapping_mul(l.v216)))), (l.v215 as i64));
            let _ = (((l.v338 as i64).wrapping_add(0_i64)), (l.v216.wrapping_add(1_i64)));
            l.v112 = l.v113;
            return Some(if (l.v113 != l.v217) { 474 } else { 476 });
        }
        474 => {
            return Some(246);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(478);
        }
        477 => {
            return Some(246);
        }
        478 => {
            let _ = (((l.v413 as i64).wrapping_add(0_i64)), ((l.v338 as i64).wrapping_add(0_i64)));
            l.v412 = ((l.v337 as i64) as i128);
            return Some(if ((l.v396.wrapping_add(8_i64)) != 0_i64) { 479 } else { 480 });
        }
        479 => {
            let _ = free(&[(l.v396.wrapping_add(16_i64))]);
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part12(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f48c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            l.v103 = (0_i64 as i8);
            return Some(481);
        }
        481 => {
            let _ = ((l.v397 as i64), ((l.v413 as i64).wrapping_add(0_i64)));
            let _ = ((l.v396.wrapping_add(8_i64)), (l.v412 as i64));
            return Some(if (((l.v392 as i64).wrapping_add(0_i64)) > 0_i64) { 482 } else { 483 });
        }
        482 => {
            let _ = free(&[((l.v392 as i64).wrapping_add(1_i64))]);
            return Some(483);
        }
        483 => {
            l.v393 = l.v332;
            l.v392 = (_mm_loadu_si128(&[(l.v331 as i64)]) as i128);
            let _ = sub_8f48c0(&[(l.v387 as i64), l.v94, l.v93]);
            let _ = memcpy(&[(l.v387 as i64), l.v370, 208_i64]);
            l.v255 = ((l.v404 as i64).wrapping_add(1_i64));
            l.v254 = ((l.v404 as i64).wrapping_add(0_i64));
            return Some(if (((l.v404 as i64).wrapping_add(1_i64)) != 0_i64) { 484 } else { 493 });
        }
        484 => {
            l.v256 = (((l.v404 as i64).wrapping_add(0_i64)).wrapping_add(56_i64));
            return Some(485);
        }
        485 => {
            return Some(if ((l.v256.wrapping_sub(7_i64)) != 0_i64) { 486 } else { 487 });
        }
        486 => {
            let _ = free(&[(l.v256.wrapping_sub(6_i64))]);
            return Some(487);
        }
        487 => {
            return Some(if ((l.v256.wrapping_sub(4_i64)) != 0_i64) { 488 } else { 489 });
        }
        488 => {
            let _ = free(&[(l.v256.wrapping_sub(3_i64))]);
            return Some(489);
        }
        489 => {
            return Some(if ((l.v256.wrapping_sub(1_i64)) > 0_i64) { 490 } else { 491 });
        }
        490 => {
            return Some(491);
        }
        491 => {
            l.v256 = (l.v256 as i64).wrapping_add(9_i64);
            l.v255 = (l.v255 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v255 != 0_i64) { 485 } else { 492 });
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(if (l.v403 != 0_i64) { 494 } else { 495 });
        }
        494 => {
            let _ = free(&[l.v254]);
            return Some(495);
        }
        495 => {
            l.v403 = l.v313;
            let _ = (((l.v404 as i64).wrapping_add(0_i64)), l.v319);
            let _ = (((l.v404 as i64).wrapping_add(1_i64)), l.v313);
            let _ = (0_i64, (l.v361 as i64));
            return Some(if ((l.v361 as i64) == 0_i64) { 496 } else { 501 });
        }
        496 => {
            l.v259 = 0_i64;
            return Some(if (((l.v397 as i64).wrapping_add(1_i64)) != 0_i64) { 497 } else { 499 });
        }
        497 => {
            return Some(511);
        }
        498 => {
            return Some(499);
        }
        499 => {
            return Some(513);
        }
        500 => {
            return Some(501);
        }
        501 => {
            l.v257 = l.v360;
            l.v97 = ((12_i64.wrapping_mul((l.v361 as i64))) as u64);
            l.v258 = malloc(&[(12_i64.wrapping_mul((l.v361 as i64)))]);
            return Some(if (l.v258 == 0_i64) { 502 } else { 504 });
        }
        502 => {
            return Some(224);
        }
        503 => {
            return Some(504);
        }
        504 => {
            l.v259 = l.v258;
            l.v260 = 0_i64;
            l.v261 = (0_i64 as u64);
            return Some(505);
        }
        505 => {
            return Some(if ((l.v97 as i64) == l.v260) { 506 } else { 508 });
        }
        506 => {
            return Some(509);
        }
        507 => {
            return Some(508);
        }
        508 => {
            let _ = ((l.v259.wrapping_add((l.v260.wrapping_add(8_i64)))), (l.v257.wrapping_add((l.v260.wrapping_add(8_i64)))));
            let _ = ((l.v259.wrapping_add(l.v260)), (l.v257.wrapping_add(l.v260)));
            l.v260 = (l.v260 as i64).wrapping_add(12_i64);
            l.v261 = (l.v261 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v261 as i64) != 0_i64) { 505 } else { 509 });
        }
        509 => {
            return Some(if (((l.v397 as i64).wrapping_add(1_i64)) != 0_i64) { 510 } else { 512 });
        }
        510 => {
            return Some(511);
        }
        511 => {
            let _ = free(&[l.v398]);
            return Some(512);
        }
        512 => {
            return Some(513);
        }
        513 => {
            let _ = (((l.v397 as i64).wrapping_add(1_i64)), 0_i64);
            l.v398 = l.v259;
            l.v399 = (0_i64 as u64);
            let _ = memcpy(&[(l.v412 as i64), (l.v387 as i64), 368_i64]);
            return Some(if ((l.v103 as i64) == 0_i64) { 514 } else { 515 });
        }
        514 => {
            let _ = free(&[l.v333]);
            return Some(515);
        }
        515 => {
            return Some(if ((l.v304.wrapping_add(0_i64)) != 0_i64) { 516 } else { 517 });
        }
        516 => {
            let _ = free(&[l.s1]);
            return Some(517);
        }
        517 => {
            l.v262 = ((l.v327 as i64).wrapping_add(1_i64));
            return Some(if (((l.v327 as i64).wrapping_add(1_i64)) != 0_i64) { 518 } else { 531 });
        }
        518 => {
            l.v263 = ((l.v328 as i64).wrapping_add(1_i64));
            return Some(if (((l.v328 as i64).wrapping_add(1_i64)) != 0_i64) { 519 } else { 528 });
        }
        519 => {
            l.v264 = ((l.v327 as i64).wrapping_add(0_i64));
            l.v265 = (((l.v327 as i64).wrapping_add(0_i64)).wrapping_add(16_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[((l.v327 as i64).wrapping_add(0_i64))])])));
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part13(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmplt_ss = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmaxf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).max(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fminf = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f32::from_bits(x as u32).min(f32::from_bits(y as u32)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f5ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            return Some(if (0_i64 == 0_i64) { 522 } else { 524 });
        }
        522 => {
            l.v267 = (_mm_load_si128(&[l.v265]) as i128);
            l.v264 = (l.v264 as i64).wrapping_sub(512_i64);
            l.v265 = (l.v265 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v267 as i64)]));
            return Some(521);
        }
        523 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(521);
        }
        524 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v269 = (l.v264.wrapping_sub((32_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v269.wrapping_sub(32_i64)) != 0_i64) { 525 } else { 526 });
        }
        525 => {
            let _ = free(&[(l.v269.wrapping_sub(24_i64))]);
            return Some(526);
        }
        526 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v263 = (l.v263 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v263 != 0_i64) { 520 } else { 527 });
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(if ((33_i64.wrapping_mul(l.v262)) != -49_i64) { 529 } else { 530 });
        }
        529 => {
            let _ = free(&[(((l.v327 as i64).wrapping_add(0_i64)).wrapping_sub(((32_i64.wrapping_mul(l.v262)).wrapping_sub(32_i64))))]);
            return Some(530);
        }
        530 => {
            return Some(531);
        }
        531 => {
            let _ = sub_8f5ec0(&[l.v344]);
            let _ = memcpy(&[l.v344, (l.v412 as i64), 368_i64]);
            l.v72 = ((l.v306 as i64) as i32);
            return Some(if (((l.v306 as i64) & 256_i64) != 0_i64) { 532 } else { 546 });
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(if ((l.v357 as i64) != 0_i64) { 534 } else { 545 });
        }
        534 => {
            l.v270 = l.v356;
            l.v271 = (48_i64.wrapping_mul((l.v357 as i64)));
            l.v272 = (l.v356.wrapping_add((6_i64.wrapping_mul((l.v357 as i64)))));
            l.v273 = (0_i64 as i128);
            l.v274 = (0_i64 as i128);
            l.v275 = (4286578688_i64 as i128);
            let _ = (((l.v276 as i64).wrapping_add(0_i64)), 2139095040_i64);
            l.v277 = (0_i64 as u64);
            return Some(535);
        }
        535 => {
            l.v278 = ((l.v356.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v277 as i64).wrapping_div(_d) } }).wrapping_add(1_i64)))) as f32);
            let _ = (((l.v276 as i64).wrapping_add(0_i64)), fminf(&[((l.v276 as i64).wrapping_add(0_i64)), (l.v278 as i64)]));
            l.v279 = ((l.v356.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v277 as i64).wrapping_div(_d) } }))) as i128);
            l.v273 = (_mm_min_ps(&[(l.v273 as i64), (l.v279 as i64)]) as i128);
            l.v274 = (_mm_max_ps(&[(l.v274 as i64), (l.v279 as i64)]) as i128);
            let _ = (((l.v275 as i64).wrapping_add(0_i64)), fmaxf(&[((l.v275 as i64).wrapping_add(0_i64)), (l.v278 as i64)]));
            l.v277 = ((l.v277 as i64).wrapping_add(48_i64) as u64);
            return Some(if (l.v271 != (l.v277 as i64)) { 535 } else { 536 });
        }
        536 => {
            l.v280 = (_mm_cmplt_ps(&[(l.v274 as i64), (l.v273 as i64)]) as i128);
            l.v281 = (_mm_movemask_pd(&[_mm_unpacklo_ps(&[(l.v280 as i64), (l.v280 as i64)])]) as i32);
            l.v282 = (0_i64 as i128);
            return Some(if ((l.v281 as i64) == 0_i64) { 537 } else { 538 });
        }
        537 => {
            l.v283 = (_mm_add_ps(&[(l.v274 as i64), (l.v273 as i64)]) as i128);
            l.v284 = (_mm_shuffle_ps(&[(l.v283 as i64), (l.v283 as i64), 85_i64]) as i128);
            let _ = (((l.v284 as i64).wrapping_add(0_i64)), (((l.v284 as i64).wrapping_add(0_i64)).wrapping_mul(((0.5_f64).to_bits() as i64))));
            l.v282 = (_mm_andnot_ps(&[_mm_cmplt_ss(&[(l.v275 as i64), (l.v276 as i64)]), (l.v284 as i64)]) as i128);
            return Some(538);
        }
        538 => {
            l.v285 = ((l.v271.wrapping_sub(48_i64)) as u64);
            return Some(if ((((-6148914691236517205_i64.wrapping_mul((l.v285 as i64))).wrapping_shr((64_i64 as u32))) & 32_i64) == 0_i64) { 539 } else { 540 });
        }
        539 => {
            l.v286 = (((l.v356.wrapping_add(2_i64)).wrapping_add(((0.0_f64).to_bits() as i64))) as f32);
            let _ = _mm_storel_ps(&[l.v356, _mm_sub_ps(&[l.v356, _mm_unpacklo_ps(&[0_i64, (l.v282 as i64)])])]);
            let _ = ((l.v270.wrapping_add(2_i64)), (l.v286 as i64));
            l.v270 = (l.v270 as i64).wrapping_add(6_i64);
            return Some(540);
        }
        540 => {
            return Some(if ((l.v285 as i64) >= 48_i64) { 541 } else { 544 });
        }
        541 => {
            l.v287 = (_mm_unpacklo_ps(&[0_i64, (l.v282 as i64)]) as i128);
            return Some(542);
        }
        542 => {
            l.v288 = (((l.v270.wrapping_add(2_i64)).wrapping_add(((0.0_f64).to_bits() as i64))) as f32);
            l.v289 = ((l.v270.wrapping_add(6_i64)) as i128);
            let _ = _mm_storel_ps(&[l.v270, _mm_sub_ps(&[l.v270, (l.v287 as i64)])]);
            let _ = ((l.v270.wrapping_add(2_i64)), (l.v288 as i64));
            l.v290 = (((l.v270.wrapping_add(14_i64)).wrapping_add(((0.0_f64).to_bits() as i64))) as f32);
            let _ = _mm_storel_ps(&[(l.v270.wrapping_add(6_i64)), _mm_sub_ps(&[(l.v289 as i64), (l.v287 as i64)])]);
            let _ = ((l.v270.wrapping_add(14_i64)), (l.v290 as i64));
            l.v270 = (l.v270 as i64).wrapping_add(12_i64);
            return Some(if (l.v270 != l.v272) { 542 } else { 543 });
        }
        543 => {
            return Some(544);
        }
        544 => {
            return Some(545);
        }
        545 => {
            return Some(546);
        }
        546 => {
            return Some(547);
        }
        547 => {
            return Some(if (((l.v72 as i64) & 65536_i64) == 0_i64) { 548 } else { 550 });
        }
        548 => {
            l._ret = memcpy(&[l.v367, l.v344, 368_i64]);
            return None;
        }
        549 => {
            return Some(550);
        }
        550 => {
            l.v291 = ((l.v357 as i64) as u64);
            return Some(if ((l.v357 as i64) == 0_i64) { 551 } else { 553 });
        }
        551 => {
            l.v294 = 0_i64;
            return Some(567);
        }
        552 => {
            return Some(553);
        }
        553 => {
            l.v292 = l.v356;
            let _ = (0_i64, (8_i64.wrapping_mul((l.v357 as i64))));
            l.v293 = malloc(&[(8_i64.wrapping_mul((l.v357 as i64)))]);
            return Some(if (l.v293 == 0_i64) { 554 } else { 556 });
        }
        554 => {
            return Some(226);
        }
        555 => {
            return Some(556);
        }
        556 => {
            l.v294 = l.v293;
            return Some(if ((l.v291 as i64) < 4_i64) { 557 } else { 559 });
        }
        557 => {
            l.v295 = 0_i64;
            return Some(563);
        }
        558 => {
            return Some(559);
        }
        559 => {
            l.v296 = (l.v292.wrapping_add(21_i64));
            l.v295 = 0_i64;
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/15 | addr=0x8f7ce0 | source=crates/kr-assets/src/geometry.rs:237 | blocks=560..571
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8f7ce0_part14(l: &mut Locals8F7CE0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            let _ = ((l.v293.wrapping_add((8_i64.wrapping_mul(l.v295)))), (l.v296.wrapping_sub(18_i64)));
            let _ = ((l.v293.wrapping_add(((8_i64.wrapping_mul(l.v295)).wrapping_add(8_i64)))), (l.v296.wrapping_sub(12_i64)));
            let _ = ((l.v293.wrapping_add(((8_i64.wrapping_mul(l.v295)).wrapping_add(16_i64)))), (l.v296.wrapping_sub(6_i64)));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v293.wrapping_add(((8_i64.wrapping_mul(l.v295)).wrapping_add(24_i64)))), l.v296);
            l.v295 = (l.v295 as i64).wrapping_add(4_i64);
            l.v296 = (l.v296 as i64).wrapping_add(24_i64);
            return Some(if (((l.v291 as i64) & -4_i64) != l.v295) { 560 } else { 561 });
        }
        561 => {
            return Some(if (((l.v291 as i64) & 3_i64) != 0_i64) { 562 } else { 566 });
        }
        562 => {
            return Some(563);
        }
        563 => {
            l.v297 = (l.v293.wrapping_add((8_i64.wrapping_mul(l.v295))));
            l.v298 = (l.v292.wrapping_add(((6_i64.wrapping_mul(l.v295)).wrapping_add(3_i64))));
            l.v299 = 0_i64;
            return Some(564);
        }
        564 => {
            let _ = ((l.v297.wrapping_add((8_i64.wrapping_mul(0_i64)))), l.v298);
            l.v298 = (l.v298 as i64).wrapping_add(6_i64);
            return Some(if (((l.v291 as i64) & 3_i64) != l.v299) { 564 } else { 565 });
        }
        565 => {
            return Some(566);
        }
        566 => {
            return Some(567);
        }
        567 => {
            return Some(if (l.v352 > 0_i64) { 568 } else { 569 });
        }
        568 => {
            let _ = free(&[l.v353]);
            return Some(569);
        }
        569 => {
            l.v352 = (l.v291 as i64);
            l.v353 = l.v294;
            l.v354 = ((l.v291 as i64) as u64);
            l._ret = memcpy(&[l.v367, l.v344, 368_i64]);
            return None;
        }
        570 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8f7ce0 | size=11957B | source=crates/kr-assets/src/geometry.rs:237
// attributed_module=kr_assets::geometry | attr_crate=kr-assets | attr_source=crates/kr-assets/src/geometry.rs:217 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8f7ce0(mut a1: u64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = Locals8F7CE0 {
        a1,
        a2,
        a3,
        dest: 0_i64,
        epi16: 0_u32,
        i: 0_u64,
        j: 0_i64,
        k: 0_i64,
        ptr: 0_i64,
        s1: 0_i64,
        s1a: 0_u64,
        si128: 0_i128,
        size: 0_i64,
        src: 0_i64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i8,
        v104: 0_i64,
        v106: 0_i64,
        v107: 0_i128,
        v108: 0_i128,
        v11: 0_i64,
        v110: 0_u32,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_u64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0.0_f64,
        v118: 0_i64,
        v119: 0.0_f64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0.0_f64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0.0_f64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0.0_f64,
        v131: 0_i64,
        v132: 0.0_f64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0.0_f64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0.0_f64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0.0_f64,
        v142: 0_i64,
        v143: 0.0_f64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0.0_f64,
        v151: 0_i64,
        v152: 0.0_f64,
        v153: 0_i64,
        v154: 0.0_f64,
        v155: 0_i64,
        v156: 0.0_f64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_u64,
        v16: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i128,
        v164: 0_i128,
        v166: 0_i64,
        v167: 0_i128,
        v169: 0_i64,
        v17: 0_u64,
        v170: 0_i32,
        v171: false,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0.0_f64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0.0_f64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0.0_f64,
        v183: 0_i64,
        v184: 0.0_f64,
        v185: 0_i64,
        v186: 0_u64,
        v187: 0_i64,
        v188: 0_i128,
        v189: 0_i128,
        v19: 0_u64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i128,
        v193: 0_i128,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i128,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_u64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i128,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i32,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_u64,
        v219: 0_u64,
        v22: 0.0_f32,
        v220: 0_i128,
        v221: 0_i128,
        v223: 0_i64,
        v224: 0_u64,
        v225: 0_i128,
        v227: 0_i64,
        v228: 0_i32,
        v23: 0.0_f32,
        v230: 0_i32,
        v231: 0_i8,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0.0_f64,
        v236: 0_i64,
        v237: 0.0_f64,
        v238: 0_i64,
        v239: 0.0_f64,
        v24: 0.0_f32,
        v240: 0_i64,
        v241: 0_u64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0.0_f64,
        v245: 0_i64,
        v246: 0.0_f64,
        v247: 0_i64,
        v248: 0.0_f64,
        v249: 0_i64,
        v25: 0.0_f32,
        v250: 0_i64,
        v251: 0_u64,
        v252: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i128,
        v260: 0_i64,
        v261: 0_u64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v267: 0_i128,
        v269: 0_i64,
        v27: 0_i128,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i128,
        v274: 0_i128,
        v275: 0_i128,
        v276: 0_i128,
        v277: 0_u64,
        v278: 0.0_f32,
        v279: 0_i128,
        v28: 0_i128,
        v280: 0_i128,
        v281: 0_i32,
        v282: 0_i128,
        v283: 0_i128,
        v284: 0_i128,
        v285: 0_u64,
        v286: 0.0_f32,
        v287: 0_i128,
        v288: 0.0_f32,
        v289: 0_i128,
        v29: 0_i128,
        v290: 0.0_f32,
        v291: 0_u64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0.0_f32,
        v301: 0_u64,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i32,
        v307: 0_i64,
        v308: 0_i64,
        v31: 0.0_f32,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_u64,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0.0_f32,
        v320: 0_u64,
        v321: 0_u64,
        v322: 0_u64,
        v323: 0_u64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i128,
        v328: 0_i128,
        v329: 0_i64,
        v33: 0_i128,
        v330: 0_u64,
        v331: 0_i128,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i128,
        v338: 0_i128,
        v339: 0_i128,
        v34: 0_i128,
        v340: 0_i128,
        v341: 0_i128,
        v342: 0_i128,
        v343: 0_i128,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_u64,
        v349: 0_i64,
        v35: 0_i128,
        v350: 0_u64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_u64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i128,
        v358: 0_i64,
        v359: 0_i128,
        v36: 0_i128,
        v360: 0_i64,
        v361: 0_i128,
        v362: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i128,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i128,
        v370: 0_i64,
        v371: 0_i128,
        v372: 0_i128,
        v373: 0_i128,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i128,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i128,
        v38: 0_i128,
        v380: 0_i64,
        v381: 0_i128,
        v382: 0_i64,
        v383: 0_i128,
        v384: 0_i64,
        v385: 0_i128,
        v386: 0_i64,
        v387: 0_i128,
        v388: 0_i128,
        v389: 0_i64,
        v39: 0_i128,
        v390: 0_u64,
        v391: 0_i64,
        v392: 0_i128,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i128,
        v398: 0_i64,
        v399: 0_u64,
        v4: 0_u64,
        v40: 0_i128,
        v400: 0_u64,
        v401: 0_u64,
        v402: 0_u64,
        v403: 0_i64,
        v404: 0_i128,
        v405: 0_i128,
        v406: 0_i128,
        v407: 0_i64,
        v408: 0_i128,
        v409: 0_i64,
        v41: 0_i128,
        v410: 0_i128,
        v411: 0_i64,
        v412: 0_i128,
        v413: 0_i128,
        v414: 0_i128,
        v415: 0_i128,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i128,
        v420: 0_i128,
        v421: 0_i64,
        v422: 0_i128,
        v423: 0_i64,
        v424: 0_i128,
        v425: 0_i64,
        v426: 0_i128,
        v427: 0_i64,
        v428: 0_i128,
        v43: 0_i128,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v44: 0_i128,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i128,
        v5: 0_u64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_u64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_u64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i32,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_u64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_u64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i128,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_8f7ce0_part0(&mut l, _pc),
            1 => sub_8f7ce0_part1(&mut l, _pc),
            2 => sub_8f7ce0_part2(&mut l, _pc),
            3 => sub_8f7ce0_part3(&mut l, _pc),
            4 => sub_8f7ce0_part4(&mut l, _pc),
            5 => sub_8f7ce0_part5(&mut l, _pc),
            6 => sub_8f7ce0_part6(&mut l, _pc),
            7 => sub_8f7ce0_part7(&mut l, _pc),
            8 => sub_8f7ce0_part8(&mut l, _pc),
            9 => sub_8f7ce0_part9(&mut l, _pc),
            10 => sub_8f7ce0_part10(&mut l, _pc),
            11 => sub_8f7ce0_part11(&mut l, _pc),
            12 => sub_8f7ce0_part12(&mut l, _pc),
            13 => sub_8f7ce0_part13(&mut l, _pc),
            14 => sub_8f7ce0_part14(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x8faba0 | size=551B | source=crates/kr-assets/src/geometry.rs:331
// attributed_module=kr_assets::geometry | attr_crate=kr-assets | attr_source=crates/kr-assets/src/geometry.rs:331 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8faba0(mut dest: i64, mut a2: i64, mut a3: u32) -> u64 {
    let mut result: u64 = 0_u64;
    let mut src: i64 = 0_i64;
    let mut v10: f32 = 0.0_f32;
    let mut v11: i128 = 0_i128;
    let mut v12: f32 = 0.0_f32;
    let mut v13: i128 = 0_i128;
    let mut v14: f32 = 0.0_f32;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: f32 = 0.0_f32;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: f32 = 0.0_f32;
    let mut v21: i128 = 0_i128;
    let mut v22: f32 = 0.0_f32;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_8f31d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f3800 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8f5ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if ((a2.wrapping_add(5_i64)) <= (a3 as i64)) {
        let _ = sub_172658(&[(a3 as i64), (a2.wrapping_add(5_i64)), 0_i64]);
    }
    v3 = (a2.wrapping_add(4_i64));
    result = ((208_i64.wrapping_mul((a3 as i64))) as u64);
    if (((v3.wrapping_add(((result as i64).wrapping_add(56_i64)))) != 0_i64) && ({ let _ = ({ v5 = ((result as i64).wrapping_add(v3)); (v5 as i64) }); ({ let _ = ({ result = ((v5.wrapping_add(15_i64)) as u64); (result as i64) }); ((a2.wrapping_add(8_i64)) > (result as i64)) }) })) {
        let _ = sub_8f31d0(&[src, ((a2.wrapping_add(7_i64)).wrapping_add((368_i64.wrapping_mul((result as i64)))))]);
        if ((src.wrapping_add(352_i64)) != 0_i64) {
            let _ = ((dest.wrapping_add(41_i64)), -1_i64);
            return (sub_8f5ec0(&[src]) as u64);
        } else {
            v7 = ((v5.wrapping_add(4_i64)) as i128);
            v8 = (_mm_shuffle_ps(&[v5, v5, 85_i64]) as i128);
            v9 = (_mm_unpackhi_pd(&[v5, v5]) as i128);
            v10 = ((_mm_shuffle_ps(&[v5, v5, 255_i64]).wrapping_add(0_i64)) as f32);
            v11 = (_mm_add_ps(&[v5, v5]) as i128);
            v12 = ((_mm_shuffle_ps(&[(v11 as i64), (v11 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            v13 = (v5 as i128);
            let _ = (((v13 as i64).wrapping_add(0_i64)), (((v5 as u32) as i64).wrapping_mul((v12 as i64))));
            v14 = (((v12 as i64).wrapping_mul((v10 as i64))) as f32);
            v15 = (_mm_mul_ps(&[v5, (v11 as i64)]) as i128);
            v16 = ((v9 as i64) as i128);
            let _ = (((v16 as i64).wrapping_add(0_i64)), ((v9 as i64).wrapping_add((v9 as i64))));
            v17 = ((((v5 as u32) as i64).wrapping_mul(((v9 as i64).wrapping_add((v9 as i64))))) as f32);
            let _ = (((v8 as i64).wrapping_add(0_i64)), (((v8 as i64).wrapping_add(0_i64)).wrapping_mul(((v9 as i64).wrapping_add((v9 as i64))))));
            let _ = ((v9 as i64), ((v9 as i64).wrapping_mul(((v9 as i64).wrapping_add((v9 as i64))))));
            v18 = ((v15 as i64) as i128);
            let _ = (((v18 as i64).wrapping_add(0_i64)), (((v15 as i64).wrapping_add(0_i64)).wrapping_add((v9 as i64))));
            let _ = (((v16 as i64).wrapping_add(0_i64)), (((v16 as i64).wrapping_add(0_i64)).wrapping_mul((v10 as i64))));
            v19 = ((v13 as i64) as i128);
            let _ = (((v19 as i64).wrapping_add(0_i64)), (((v13 as i64).wrapping_add(0_i64)).wrapping_add(((v16 as i64).wrapping_add(0_i64)))));
            v20 = (((v17 as i64).wrapping_sub((v14 as i64))) as f32);
            v21 = (_mm_sub_ps(&[_mm_shuffle_ps(&[_mm_shuffle_ps(&[0_i64, (v13 as i64), 1_i64]), (v13 as i64), 226_i64]), _mm_unpacklo_ps(&[(v16 as i64), (v18 as i64)])]) as i128);
            v22 = (((v17 as i64).wrapping_add((v14 as i64))) as f32);
            v23 = (_mm_shuffle_ps(&[(v15 as i64), (v15 as i64), 85_i64]) as i128);
            v24 = (1065353216_i64 as i128);
            let _ = (((v24 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((v9 as i64).wrapping_add(((v23 as i64).wrapping_add(0_i64)))))));
            v25 = (0_i64 as i128);
            v26 = (0_i64 as i128);
            let _ = (((v26 as i64).wrapping_add(0_i64)), (v20 as i64));
            let _ = (((v23 as i64).wrapping_add(0_i64)), (((v23 as i64).wrapping_add(0_i64)).wrapping_add(((v15 as i64).wrapping_add(0_i64)))));
            let _ = (((v11 as i64).wrapping_add(0_i64)), (((v11 as i64).wrapping_add(0_i64)).wrapping_mul((v10 as i64))));
            v27 = (_mm_shuffle_ps(&[_mm_shuffle_ps(&[0_i64, (v8 as i64), 1_i64]), (v8 as i64), 226_i64]) as i128);
            let _ = (((v8 as i64).wrapping_add(0_i64)), (((v8 as i64).wrapping_add(0_i64)).wrapping_add(((v11 as i64).wrapping_add(0_i64)))));
            let _ = (((v25 as i64).wrapping_add(0_i64)), (v22 as i64));
            v28 = (_mm_shuffle_ps(&[(v25 as i64), _mm_sub_ps(&[(v27 as i64), _mm_unpacklo_ps(&[(v11 as i64), (v23 as i64)])]), 76_i64]) as i128);
            v29 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(v7 as i64), (v7 as i64), 0_i64]), _mm_shuffle_ps(&[(v21 as i64), _mm_movelh_ps(&[0_i64, (v8 as i64)]), 36_i64])]) as i128);
            v30 = (_mm_shuffle_ps(&[_mm_shuffle_pd(&[(v5.wrapping_add(4_i64)), 0_i64, 2_i64]), (v5.wrapping_add(20_i64)), 76_i64]) as i128);
            let _ = (v31, _mm_mul_ps(&[_mm_shuffle_ps(&[(v5.wrapping_add(7_i64)), (v5.wrapping_add(7_i64)), 0_i64]), _mm_movelh_ps(&[_mm_unpacklo_ps(&[(v24 as i64), (v19 as i64)]), (v26 as i64)])]));
            let _ = ((v31.wrapping_add(2_i64)), (v29 as i64));
            let _ = ((v31.wrapping_add(4_i64)), _mm_mul_ps(&[_mm_shuffle_ps(&[(v7 as i64), (v7 as i64), 85_i64]), _mm_shuffle_ps(&[(v28 as i64), (v28 as i64), 120_i64])]));
            let _ = ((v31.wrapping_add(6_i64)), _mm_shuffle_ps(&[(v30 as i64), (v30 as i64), 120_i64]));
            let _ = sub_8f3800(&[src, v31]);
            return (memcpy(&[dest, src, 368_i64]) as u64);
        }
    } else {
        let _ = ((dest.wrapping_add(41_i64)), -1_i64);
    }
    return ((result as i64) as u64);
    0_u64
}

// split-locals | addr=0xc5f610 | source=crates/kr-assets/src/geometry.rs:416 | blocks=119 | chunks=3
#[allow(dead_code)]
struct LocalsC5F610 {
    a1: i64,
    a2: i64,
    a3: u64,
    result: u64,
    v10: u64,
    v100: f32,
    v101: i128,
    v102: f32,
    v103: f32,
    v104: i128,
    v105: i128,
    v106: i128,
    v107: i128,
    v108: f64,
    v109: i128,
    v11: i64,
    v110: i128,
    v111: i128,
    v112: i128,
    v113: u64,
    v114: i64,
    v115: i64,
    v116: u64,
    v117: u64,
    v118: i64,
    v119: i128,
    v12: i64,
    v120: i128,
    v121: i128,
    v122: i128,
    v123: i128,
    v124: i128,
    v125: i128,
    v126: i128,
    v127: i128,
    v128: i128,
    v129: i128,
    v13: i64,
    v130: i128,
    v131: i128,
    v132: i128,
    v133: i128,
    v134: i128,
    v135: i128,
    v136: i128,
    v137: i128,
    v138: i128,
    v139: i128,
    v14: u64,
    v140: i128,
    v141: i128,
    v142: i128,
    v143: i128,
    v144: i128,
    v145: i128,
    v146: i128,
    v147: i128,
    v148: i128,
    v149: i128,
    v15: i64,
    v150: i128,
    v151: i128,
    v152: i128,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: u64,
    v158: i128,
    v159: i128,
    v16: i64,
    v160: i128,
    v161: i128,
    v162: i128,
    v163: i128,
    v164: i128,
    v165: i128,
    v166: i128,
    v167: i128,
    v168: i64,
    v169: i128,
    v17: i32,
    v170: i128,
    v171: i128,
    v172: i128,
    v173: u64,
    v174: u64,
    v175: i64,
    v176: i128,
    v177: i128,
    v178: i128,
    v179: i128,
    v18: i32,
    v180: i128,
    v181: i64,
    v182: i64,
    v183: u64,
    v184: i64,
    v185: f64,
    v186: i64,
    v187: i128,
    v188: i64,
    v189: i64,
    v19: i32,
    v190: i64,
    v191: u64,
    v192: u64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i128,
    v198: i128,
    v199: i128,
    v20: i64,
    v200: i128,
    v201: i128,
    v202: u64,
    v203: i64,
    v204: i128,
    v205: i64,
    v206: u64,
    v207: i64,
    v208: i32,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i32,
    v212: i128,
    v213: i128,
    v214: i128,
    v215: i128,
    v216: i128,
    v217: i128,
    v218: i128,
    v219: i128,
    v22: i64,
    v220: i128,
    v221: i128,
    v222: i128,
    v223: i64,
    v23: u64,
    v24: i128,
    v25: i128,
    v26: f32,
    v27: f32,
    v28: f32,
    v29: f32,
    v3: i64,
    v30: i128,
    v31: i128,
    v32: i128,
    v33: i128,
    v34: f32,
    v35: f32,
    v36: f32,
    v37: i128,
    v38: i128,
    v39: i128,
    v4: u64,
    v40: i128,
    v41: i128,
    v42: i128,
    v43: i128,
    v44: i128,
    v45: i128,
    v46: i128,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: i64,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: i128,
    v57: i128,
    v58: i128,
    v59: i128,
    v6: i64,
    v60: i128,
    v61: i128,
    v62: i128,
    v63: i128,
    v64: u64,
    v65: u64,
    v66: u64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i32,
    v74: i64,
    v76: i64,
    v77: i64,
    v78: u64,
    v79: i64,
    v8: u64,
    v80: i64,
    v81: u64,
    v82: i64,
    v83: u64,
    v84: i64,
    v85: u64,
    v86: i128,
    v87: i128,
    v88: i128,
    v89: i128,
    v9: i64,
    v90: i64,
    v91: u64,
    v92: u32,
    v93: u64,
    v94: i128,
    v95: i64,
    v96: i128,
    v97: i128,
    v98: i128,
    v99: i128,
    _ret: u64,
}

// split-helper 1/3 | addr=0xc5f610 | source=crates/kr-assets/src/geometry.rs:416 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_c5f610_part0(l: &mut LocalsC5F610, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c608f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v3 = (l.a1.wrapping_add(57_i64));
            let _ = (((l.v198 as i64).wrapping_add(0_i64)), (l.a1.wrapping_add(1_i64)));
            let _ = (((l.v197 as i64).wrapping_add(0_i64)), (l.a1.wrapping_add(2_i64)));
            let _ = ((l.a1.wrapping_add(11_i64)), 0_i64);
            l.v4 = ((l.v3.wrapping_add(56_i64)) as u64);
            l.v186 = l.a1;
            return Some(if ((l.v4 as i64) != 0_i64) { 1 } else { 22 });
        }
        1 => {
            return Some(if ((l.v4 as i64) > (l.a1.wrapping_add(9_i64))) { 2 } else { 3 });
        }
        2 => {
            l.v184 = l.a2;
            let _ = sub_1925a0(&[(0_i64.wrapping_add(9_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.a2 = l.v184;
            l.a1 = l.v186;
            l.v5 = (l.v186.wrapping_add(11_i64));
            return Some(4);
        }
        3 => {
            l.v5 = 0_i64;
            return Some(4);
        }
        4 => {
            l.v6 = ((l.a1.wrapping_add(10_i64)).wrapping_add((l.v5.wrapping_shl((6_i64 as u32)))));
            return Some(if ((l.v4 as i64) != 1_i64) { 5 } else { 16 });
        }
        5 => {
            l.a3 = (((l.v4 as i64).wrapping_sub(1_i64)) as u64);
            l.v7 = (((l.v4 as i64).wrapping_sub(1_i64)) & 3_i64);
            return Some(if (((l.v4 as i64).wrapping_sub(2_i64)) < 3_i64) { 6 } else { 8 });
        }
        6 => {
            return Some(12);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.a3 = (((l.a3 as i64) & -4_i64) as u64);
            return Some(9);
        }
        9 => {
            let _ = (l.v6, 0_i64);
            let _ = ((l.v6.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v6.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v6.wrapping_add(3_i64)), 0_i64);
            l.v6 = (l.v6 as i64).wrapping_add(4_i64);
            l.a3 = ((l.a3 as i64).wrapping_sub(4_i64) as u64);
            return Some(if ((l.a3 as i64) != 0_i64) { 9 } else { 10 });
        }
        10 => {
            return Some(if ((((l.v4 as i64).wrapping_sub(1_i64)) & 3_i64) != 0_i64) { 11 } else { 15 });
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = (0_i64, 0_i64);
            l.v7 = (l.v7 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v7 != 0_i64) { 13 } else { 14 });
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v5 = ((l.v4 as i64).wrapping_add((l.v5.wrapping_sub(1_i64))));
            l.a1 = l.v186;
            return Some(16);
        }
        16 => {
            let _ = (l.v6, 0_i64);
            l.v8 = ((l.v5.wrapping_add(1_i64)) as u64);
            let _ = ((l.a1.wrapping_add(11_i64)), (l.v8 as i64));
            return Some(if ((l.v3.wrapping_add(184_i64)) == 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(26);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v9 = (l.v3.wrapping_add(188_i64));
            l.v10 = (1_i64 as u64);
            return Some(29);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v8 = (0_i64 as u64);
            let _ = ((l.a1.wrapping_add(11_i64)), 0_i64);
            return Some(if ((l.v3.wrapping_add(184_i64)) != 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(20);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v10 = ((l.v3.wrapping_add(32_i64)) as u64);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v9 = (l.v3.wrapping_add(24_i64));
            return Some(if ((l.v10 as i64) > 115292150460684697_i64) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, (l.a3 as i64)]);
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v193 = l.a2;
            return Some(if ((80_i64.wrapping_mul((l.v10 as i64))) != 0_i64) { 30 } else { 64 });
        }
        30 => {
            l.v11 = malloc(&[(0_i64.wrapping_mul((l.v10 as i64)))]);
            l.v12 = (l.v10 as i64);
            return Some(if (l.v11 == 0_i64) { 31 } else { 33 });
        }
        31 => {
            l.v185 = (sub_16c973(&[0_i64, (0_i64.wrapping_mul((l.v10 as i64)))]) as f64);
            l._ret = (sub_c608f0(&[0_i64]) as u64);
            return None;
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(if ((l.v10 as i64) != 0_i64) { 34 } else { 63 });
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v13 = (l.v9.wrapping_add((4_i64.wrapping_mul((l.v10 as i64)))));
            l.v14 = (((4_i64.wrapping_mul((l.v10 as i64))).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v14 as i64) != 0_i64) { 36 } else { 42 });
        }
        36 => {
            l.v15 = (l.v11.wrapping_add(84_i64));
            l.v16 = 0_i64;
            return Some(37);
        }
        37 => {
            l.v17 = ((l.v13.wrapping_sub(4_i64)) as i32);
            let _ = (((l.v196.wrapping_add(1_i64)).wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v15.wrapping_sub(21_i64)), (l.v17 as i64));
            let _ = qmemcpy(&[(l.v15.wrapping_sub(20_i64)), l.v196, 76_i64]);
            l.v18 = ((l.v13.wrapping_sub(8_i64)) as i32);
            l.v13 = (l.v13 as i64).wrapping_sub(8_i64);
            let _ = (((l.v196.wrapping_add(1_i64)).wrapping_add(4_i64)), 0_i64);
            let _ = ((l.v15.wrapping_sub(1_i64)), (l.v18 as i64));
            let _ = qmemcpy(&[l.v15, l.v196, 76_i64]);
            l.v16 = (l.v16 as i64).wrapping_add(2_i64);
            l.v15 = (l.v15 as i64).wrapping_add(40_i64);
            return Some(if (((((l.v14 as i64).wrapping_shr((2_i64 as u32))).wrapping_add(1_i64)) & -2_i64) != l.v16) { 37 } else { 38 });
        }
        38 => {
            return Some(if (((l.v14 as i64) & 4_i64) != 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(44);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xc5f610 | source=crates/kr-assets/src/geometry.rs:416 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_c5f610_part1(l: &mut LocalsC5F610, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1937f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(43);
        }
        42 => {
            l.v16 = 0_i64;
            return Some(43);
        }
        43 => {
            l.v19 = ((l.v13.wrapping_sub(4_i64)) as i32);
            let _ = (((l.v196.wrapping_add(1_i64)).wrapping_add(4_i64)), 0_i64);
            l.v20 = (80_i64.wrapping_mul(l.v16));
            let _ = ((l.v11.wrapping_add(l.v20)), (l.v19 as i64));
            let _ = qmemcpy(&[(l.v11.wrapping_add((l.v20.wrapping_add(4_i64)))), l.v196, 76_i64]);
            l.v16 = (l.v16 as i64).wrapping_add(1_i64) as i64;
            return Some(44);
        }
        44 => {
            let _ = ((l.v196.wrapping_add(0_i64)), l.v12);
            let _ = ((l.v196.wrapping_add(1_i64)), l.v11);
            let _ = (((l.v204 as i64).wrapping_add(0_i64)), (l.v186.wrapping_add(10_i64)));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v21 = (l.v3.wrapping_add(48_i64));
            l.v189 = l.v21;
            l.v191 = ((l.v8 as i64) as u64);
            return Some(45);
        }
        45 => {
            let _ = ((l.v196.wrapping_add(2_i64)), (l.v16.wrapping_sub(1_i64)));
            l.v22 = (80_i64.wrapping_mul((l.v16.wrapping_sub(1_i64))));
            l.v23 = (((l.v196.wrapping_add(1_i64)).wrapping_add(l.v22)) as u64);
            return Some(if (((l.v197 as i64).wrapping_add(0_i64)) <= (l.v23 as i64)) { 46 } else { 47 });
        }
        46 => {
            let _ = sub_172658(&[0_i64, (0_i64.wrapping_add(0_i64)), 0_i64]);
            return Some(47);
        }
        47 => {
            return Some(if ((l.v8 as i64) <= (l.v23 as i64)) { 48 } else { 49 });
        }
        48 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(49);
        }
        49 => {
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v24 = ((((l.v198 as i64).wrapping_add(0_i64)).wrapping_add((48_i64.wrapping_mul((l.v23 as i64))))) as i128);
            l.v25 = (_mm_shuffle_ps(&[(l.v24 as i64), (l.v24 as i64), 85_i64]) as i128);
            l.v26 = (_mm_unpackhi_pd(&[(l.v24 as i64), (l.v24 as i64)]) as f32);
            l.v27 = ((_mm_shuffle_ps(&[(l.v24 as i64), (l.v24 as i64), 255_i64]).wrapping_add(0_i64)) as f32);
            l.v28 = (((l.v26 as i64).wrapping_add((l.v26 as i64))) as f32);
            l.v29 = ((((l.v24 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v26 as i64).wrapping_add((l.v26 as i64))))) as f32);
            l.v30 = (_mm_add_ps(&[(l.v24 as i64), (l.v24 as i64)]) as i128);
            l.v31 = (_mm_shuffle_ps(&[(l.v30 as i64), (l.v30 as i64), 85_i64]) as i128);
            l.v32 = ((l.v24 as i64) as i128);
            let _ = (((l.v32 as i64).wrapping_add(0_i64)), (((l.v24 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v31 as i64).wrapping_add(0_i64)))));
            l.v33 = (_mm_mul_ps(&[(l.v24 as i64), (l.v30 as i64)]) as i128);
            let _ = (((l.v25 as i64).wrapping_add(0_i64)), (((l.v25 as i64).wrapping_add(0_i64)).wrapping_mul(((l.v26 as i64).wrapping_add((l.v26 as i64))))));
            l.v34 = (((l.v26 as i64).wrapping_mul(((l.v26 as i64).wrapping_add((l.v26 as i64))))) as f32);
            let _ = (((l.v30 as i64).wrapping_add(0_i64)), (((l.v30 as i64).wrapping_add(0_i64)).wrapping_mul((l.v27 as i64))));
            let _ = (((l.v31 as i64).wrapping_add(0_i64)), (((l.v31 as i64).wrapping_add(0_i64)).wrapping_mul((l.v27 as i64))));
            l.v35 = (((l.v28 as i64).wrapping_mul((l.v27 as i64))) as f32);
            l.v36 = ((_mm_shuffle_ps(&[(l.v33 as i64), (l.v33 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v37 = (1065353216_i64 as i128);
            let _ = (((l.v37 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v36 as i64).wrapping_add((l.v34 as i64))))));
            l.v38 = ((l.v32 as i64) as i128);
            let _ = (((l.v38 as i64).wrapping_add(0_i64)), (((l.v32 as i64).wrapping_add(0_i64)).wrapping_add((l.v35 as i64))));
            l.v39 = (0_i64 as i128);
            let _ = (((l.v39 as i64).wrapping_add(0_i64)), ((l.v29 as i64).wrapping_sub(((l.v31 as i64).wrapping_add(0_i64)))));
            let _ = (((l.v32 as i64).wrapping_add(0_i64)), (((l.v32 as i64).wrapping_add(0_i64)).wrapping_sub((l.v35 as i64))));
            l.v40 = (1065353216_i64 as i128);
            let _ = (((l.v40 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v34 as i64).wrapping_add(((l.v33 as i64).wrapping_add(0_i64)))))));
            l.v41 = (_mm_unpacklo_ps(&[(l.v32 as i64), (l.v40 as i64)]) as i128);
            l.v42 = (0_i64 as i128);
            let _ = (((l.v42 as i64).wrapping_add(0_i64)), (((l.v25 as i64).wrapping_add(0_i64)).wrapping_add(((l.v30 as i64).wrapping_add(0_i64)))));
            l.v43 = (((l.v196.wrapping_add(1_i64)).wrapping_add((l.v22.wrapping_add(16_i64)))) as i128);
            let _ = (((l.v31 as i64).wrapping_add(0_i64)), (((l.v31 as i64).wrapping_add(0_i64)).wrapping_add((l.v29 as i64))));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v44 = (((l.v196.wrapping_add(1_i64)).wrapping_add((l.v22.wrapping_add(32_i64)))) as i128);
            let _ = (((l.v25 as i64).wrapping_add(0_i64)), (((l.v25 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v30 as i64).wrapping_add(0_i64)))));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v45 = (((l.v196.wrapping_add(1_i64)).wrapping_add((l.v22.wrapping_add(48_i64)))) as i128);
            l.v46 = (_mm_unpacklo_ps(&[(l.v31 as i64), (l.v25 as i64)]) as i128);
            // field: Geometry::skin_indices_cap (usize @ +64)
            l.v47 = (((l.v196.wrapping_add(1_i64)).wrapping_add((l.v22.wrapping_add(64_i64)))) as i128);
            let _ = (((l.v33 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v36 as i64).wrapping_add(((l.v33 as i64).wrapping_add(0_i64)))))));
            l.v48 = (0_i64 as i128);
            let _ = (((l.v48 as i64).wrapping_add(0_i64)), ((l.v33 as i64).wrapping_add(0_i64)));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v49 = ((((l.v198 as i64).wrapping_add(0_i64)).wrapping_add(((48_i64.wrapping_mul((l.v23 as i64))).wrapping_add(32_i64)))) as i128);
            l.v50 = (_mm_movelh_ps(&[(l.v46 as i64), (l.v48 as i64)]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v51 = ((((l.v198 as i64).wrapping_add(0_i64)).wrapping_add(((48_i64.wrapping_mul((l.v23 as i64))).wrapping_add(28_i64)))) as i128);
            l.v52 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v51 as i64), (l.v51 as i64), 0_i64]), _mm_movelh_ps(&[_mm_unpacklo_ps(&[(l.v37 as i64), (l.v38 as i64)]), (l.v39 as i64)])]) as i128);
            l.v53 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v49 as i64), (l.v49 as i64), 0_i64]), _mm_movelh_ps(&[(l.v41 as i64), (l.v42 as i64)])]) as i128);
            l.v54 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v49 as i64), (l.v49 as i64), 85_i64]), (l.v50 as i64)]) as i128);
            l.v55 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v52 as i64), (l.v52 as i64), 255_i64]), (l.v47 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v52 as i64), (l.v52 as i64), 170_i64]), (l.v45 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v52 as i64), (l.v52 as i64), 85_i64]), (l.v44 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v52 as i64), (l.v52 as i64), 0_i64]), (l.v43 as i64)])])])]) as i128);
            l.v56 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v53 as i64), (l.v53 as i64), 255_i64]), (l.v47 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v53 as i64), (l.v53 as i64), 170_i64]), (l.v45 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v53 as i64), (l.v53 as i64), 85_i64]), (l.v44 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v53 as i64), (l.v53 as i64), 0_i64]), (l.v43 as i64)])])])]) as i128);
            l.v57 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v54 as i64), (l.v54 as i64), 255_i64]), (l.v47 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v54 as i64), (l.v54 as i64), 170_i64]), (l.v45 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v54 as i64), (l.v54 as i64), 85_i64]), (l.v44 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v54 as i64), (l.v54 as i64), 0_i64]), (l.v43 as i64)])])])]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v58 = ((((l.v198 as i64).wrapping_add(0_i64)).wrapping_add(((48_i64.wrapping_mul((l.v23 as i64))).wrapping_add(16_i64)))) as i128);
            l.v59 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v58 as i64), (l.v58 as i64), 0_i64]), (l.v43 as i64)]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v60 = ((((l.v198 as i64).wrapping_add(0_i64)).wrapping_add(((48_i64.wrapping_mul((l.v23 as i64))).wrapping_add(20_i64)))) as i128);
            l.v61 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v60 as i64), (l.v60 as i64), 0_i64]), (l.v44 as i64)]), (l.v59 as i64)]) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v62 = ((((l.v198 as i64).wrapping_add(0_i64)).wrapping_add(((48_i64.wrapping_mul((l.v23 as i64))).wrapping_add(24_i64)))) as i128);
            l.v63 = (_mm_add_ps(&[_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v62 as i64), (l.v62 as i64), 0_i64]), (l.v45 as i64)]), (l.v61 as i64)]), (l.v47 as i64)]) as i128);
            l.v64 = (((l.v23 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v65 = (((l.v204 as i64).wrapping_add(0_i64)) as u64);
            let _ = ((((l.v204 as i64).wrapping_add(0_i64)).wrapping_add((l.v64 as i64))), (l.v55 as i64));
            let _ = (((l.v65 as i64).wrapping_add(((l.v64 as i64).wrapping_add(16_i64)))), (l.v56 as i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = (((l.v65 as i64).wrapping_add(((l.v64 as i64).wrapping_add(32_i64)))), (l.v57 as i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = (((l.v65 as i64).wrapping_add(((l.v64 as i64).wrapping_add(48_i64)))), (l.v63 as i64));
            return Some(if ((l.v4 as i64) <= (l.v23 as i64)) { 50 } else { 51 });
        }
        50 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(51);
        }
        51 => {
            l.v66 = ((l.v4 as i64) as u64);
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v67 = (l.v21.wrapping_add(((208_i64.wrapping_mul((l.v23 as i64))).wrapping_add(112_i64))));
            l.v16 = (l.v196.wrapping_add(2_i64));
            return Some(if (l.v67 != 0_i64) { 52 } else { 57 });
        }
        52 => {
            // field: Geometry::uv2_opt (Option<Vec<[f32; 2]>> @ +208)
            l.v68 = (l.v21.wrapping_add(((208_i64.wrapping_mul((l.v23 as i64))).wrapping_add(104_i64))));
            l.v69 = (4_i64.wrapping_mul(l.v67));
            l.v70 = (l.v196.wrapping_add(0_i64));
            l.v71 = ((20_i64.wrapping_mul((l.v196.wrapping_add(2_i64)))).wrapping_add(16_i64));
            l.v201 = ((l.v57 as i64) as i128);
            l.v200 = ((l.v55 as i64) as i128);
            l.v199 = ((l.v56 as i64) as i128);
            l.v187 = ((l.v63 as i64) as i128);
            return Some(53);
        }
        53 => {
            l.v73 = ((l.v68.wrapping_add((l.v69.wrapping_sub(4_i64)))) as i32);
            return Some(if (l.v16 == l.v70) { 54 } else { 55 });
        }
        54 => {
            let _ = sub_1937f0(&[0_i64]);
            l.v63 = ((l.v187 as i64) as i128);
            l.v56 = ((l.v199 as i64) as i128);
            l.v55 = ((l.v200 as i64) as i128);
            l.v57 = ((l.v201 as i64) as i128);
            l.v70 = (l.v196.wrapping_add(0_i64));
            return Some(55);
        }
        55 => {
            l.v72 = (l.v196.wrapping_add(1_i64));
            let _ = (((l.v196.wrapping_add(1_i64)).wrapping_add((l.v71.wrapping_sub(16_i64)))), (l.v73 as i64));
            let _ = ((l.v72.wrapping_add(((4_i64.wrapping_mul(l.v71)).wrapping_sub(48_i64)))), (l.v55 as i64));
            let _ = ((l.v72.wrapping_add(((4_i64.wrapping_mul(l.v71)).wrapping_sub(32_i64)))), (l.v56 as i64));
            let _ = ((l.v72.wrapping_add(((4_i64.wrapping_mul(l.v71)).wrapping_sub(16_i64)))), (l.v57 as i64));
            let _ = ((l.v72.wrapping_add((4_i64.wrapping_mul(l.v71)))), (l.v63 as i64));
            let _ = ((l.v196.wrapping_add(2_i64)), 0_i64);
            l.v71 = (l.v71 as i64).wrapping_add(20_i64);
            l.v69 = (l.v69 as i64).wrapping_sub(4_i64);
            return Some(if (l.v69 != 0_i64) { 53 } else { 56 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v4 = ((l.v66 as i64) as u64);
            l.v8 = ((l.v191 as i64) as u64);
            l.v21 = l.v189;
            return Some(if (l.v16 != 0_i64) { 45 } else { 58 });
        }
        58 => {
            return Some(if ((l.v196.wrapping_add(0_i64)) != 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(70);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(72);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(68);
        }
        64 => {
            l.v11 = 0_i64;
            l.v12 = 0_i64;
            return Some(if ((l.v10 as i64) != 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(35);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = ((l.v196.wrapping_add(1_i64)), l.v11);
            return Some(if (l.v12 != 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(70);
        }
        70 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v74 = l.v186;
            l.result = ((l.v186.wrapping_add(8_i64)) as u64);
            return Some(if ((l.result as i64) != 0_i64) { 73 } else { 117 });
        }
        73 => {
            l.v76 = (l.v186.wrapping_add(7_i64));
            l.v77 = (l.v76.wrapping_add((6_i64.wrapping_mul((l.result as i64)))));
            l.v78 = ((l.v193.wrapping_add(8_i64)) as u64);
            l.v79 = (l.v193.wrapping_add(7_i64));
            l.v80 = (l.v193.wrapping_add(4_i64));
            l.v81 = ((l.v193.wrapping_add(5_i64)) as u64);
            l.v206 = ((l.v78 as i64) as u64);
            l.v190 = l.v79;
            l.v195 = l.v80;
            return Some(74);
        }
        74 => {
            return Some(if true { 75 } else { 100 });
        }
        75 => {
            l.result = (l.v76 as u64);
            l.v85 = ((l.v74.wrapping_add(11_i64)) as u64);
            l.v86 = (0_i64 as i128);
            l.v87 = (0_i64 as i128);
            l.v88 = (0_i64 as i128);
            l.v89 = (1065353216_i64 as i128);
            return Some(if ((l.v85 as i64) > (l.result as i64)) { 76 } else { 77 });
        }
        76 => {
            l.v90 = (l.v186.wrapping_add(10_i64));
            l.result = ((l.result as i64).wrapping_shl(6_i64 as u32) as u64);
            l.v89 = ((l.v90.wrapping_add((l.result as i64))) as i128);
            l.v88 = ((l.v90.wrapping_add(((l.result as i64).wrapping_add(16_i64)))) as i128);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v87 = ((l.v90.wrapping_add(((l.result as i64).wrapping_add(32_i64)))) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v86 = ((l.v90.wrapping_add(((l.result as i64).wrapping_add(48_i64)))) as i128);
            l.v74 = l.v186;
            return Some(77);
        }
        77 => {
            l.v91 = ((l.v76.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v78 as i64) <= (l.v91 as i64)) { 78 } else { 80 });
        }
        78 => {
            return Some(96);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xc5f610 | source=crates/kr-assets/src/geometry.rs:416 | blocks=80..119
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_c5f610_part2(l: &mut LocalsC5F610, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movelh_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_193860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1b97a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c14380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c2a120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.result = ((l.v76.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v79.wrapping_add((4_i64.wrapping_mul((l.v91 as i64))))) != (l.result as i64)) { 81 } else { 83 });
        }
        81 => {
            return Some(96);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(if ((l.v81 as i64) <= (l.v91 as i64)) { 84 } else { 85 });
        }
        84 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(85);
        }
        85 => {
            l.result = ((432_i64.wrapping_mul((l.v91 as i64))) as u64);
            return Some(if ((l.v80.wrapping_add(((432_i64.wrapping_mul((l.v91 as i64))).wrapping_add(416_i64)))) == 1_i64) { 86 } else { 95 });
        }
        86 => {
            l.v92 = ((l.v76.wrapping_add(4_i64)) as u32);
            let _ = (((l.v198 as i64).wrapping_add(0_i64)), (l.v76.wrapping_add(5_i64)));
            l.v188 = (l.v80.wrapping_add((l.result as i64)));
            let _ = (l.v196, (l.v89 as i64));
            let _ = ((l.v196.wrapping_add(2_i64)), (l.v88 as i64));
            let _ = ((l.v196.wrapping_add(4_i64)), (l.v87 as i64));
            let _ = ((l.v196.wrapping_add(6_i64)), (l.v86 as i64));
            l.v192 = ((l.v85 as i64) as u64);
            l.v197 = ((l.v88 as i64) as i128);
            l.v201 = ((l.v89 as i64) as i128);
            l.v93 = ((l.v81 as i64) as u64);
            l.v200 = ((l.v86 as i64) as i128);
            l.v199 = ((l.v87 as i64) as i128);
            let _ = sub_c2a120(&[0_i64, 0_i64]);
            l.v94 = (l.v223 as i128);
            let _ = ((l.v188.wrapping_add(336_i64)), (l.v223.wrapping_add(3_i64)));
            // field: Geometry::morph_targets (Vec<MorphTarget> @ +328)
            let _ = ((l.v188.wrapping_add(328_i64)), (l.v223.wrapping_add(2_i64)));
            let _ = ((l.v188.wrapping_add(176_i64)), (l.v94 as i64));
            l.v95 = (l.v188.wrapping_add(404_i64));
            let _ = (((l.v96 as i64).wrapping_add(1_i64)), ((l.v94 as i64).wrapping_add(1_i64)));
            let _ = ((l.v96 as i64), 1065353216_i64);
            let _ = (((l.v97 as i64).wrapping_add(1_i64)), ((l.v94 as i64).wrapping_add(1_i64)));
            let _ = ((l.v97 as i64), 2147483648_i64);
            l.v98 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v94 as i64), (l.v97 as i64), 36_i64]), _mm_shuffle_ps(&[(l.v94 as i64), (l.v96 as i64), 36_i64])]) as i128);
            l.v99 = (_mm_mul_ps(&[(l.v94 as i64), (l.v98 as i64)]) as i128);
            l.v100 = (_mm_unpackhi_pd(&[(l.v99 as i64), (l.v99 as i64)]) as f32);
            l.v101 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v94 as i64), _mm_shuffle_ps(&[1065353216_i64, (l.v94 as i64), 212_i64]), 47_i64]), (l.v98 as i64)]) as i128);
            l.v102 = ((_mm_unpackhi_pd(&[(l.v98 as i64), (l.v98 as i64)]).wrapping_mul((_mm_shuffle_ps(&[(l.v94 as i64), (l.v94 as i64), 255_i64]).wrapping_add(0_i64)))) as f32);
            l.v103 = ((_mm_shuffle_ps(&[(l.v99 as i64), (l.v99 as i64), 85_i64]).wrapping_add(0_i64)) as f32);
            l.v104 = ((l.v99 as i64) as i128);
            let _ = (((l.v104 as i64).wrapping_add(0_i64)), (((l.v99 as i64).wrapping_add(0_i64)).wrapping_add((l.v103 as i64))));
            let _ = (((l.v99 as i64).wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v100 as i64).wrapping_add(((l.v99 as i64).wrapping_add(0_i64)))))));
            let _ = ((l.v209.wrapping_add(0_i64)), (((1.0_f64).to_bits() as i64).wrapping_sub(((l.v103 as i64).wrapping_add((l.v100 as i64))))));
            l.v105 = (_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v98 as i64), (l.v98 as i64), 233_i64]), _mm_shuffle_ps(&[(l.v94 as i64), (l.v94 as i64), 0_i64])]) as i128);
            let _ = (((l.v94 as i64).wrapping_add(0_i64)), (((l.v105 as i64).wrapping_add(0_i64)).wrapping_add((l.v102 as i64))));
            l.v106 = ((l.v101 as i64) as i128);
            let _ = (((l.v106 as i64).wrapping_add(0_i64)), (l.v102 as i64));
            l.v107 = (_mm_shuffle_ps(&[(l.v105 as i64), (l.v101 as i64), 33_i64]) as i128);
            l.v108 = (_mm_add_ps(&[_mm_shuffle_ps(&[(l.v107 as i64), (l.v101 as i64), 194_i64]), (l.v101 as i64)]) as f64);
            let _ = (((l.v101 as i64).wrapping_add(1_i64)), (_mm_sub_ps(&[(l.v101 as i64), _mm_shuffle_ps(&[(l.v107 as i64), _mm_movelh_ps(&[(l.v104 as i64), (l.v101 as i64)]), 34_i64])]).wrapping_add(1_i64)));
            let _ = ((l.v101 as i64), (l.v108 as i64));
            let _ = ((l.v209.wrapping_add(1_i64)), ((l.v94 as i64).wrapping_add(0_i64)));
            let _ = _mm_storel_ps(&[l.v210, _mm_sub_ps(&[_mm_shuffle_ps(&[(l.v105 as i64), (l.v105 as i64), 225_i64]), _mm_shuffle_ps(&[(l.v106 as i64), (l.v106 as i64), 225_i64])])]);
            l.v211 = (((l.v99 as i64).wrapping_add(0_i64)) as i32);
            l.v212 = ((l.v101 as i64) as i128);
            let _ = sub_c14380(&[0_i64, 0_i64, 0_i64]);
            l.v109 = ((l.v199 as i64) as i128);
            l.v110 = ((l.v200 as i64) as i128);
            l.v81 = ((l.v93 as i64) as u64);
            l.v111 = ((l.v201 as i64) as i128);
            l.v112 = ((l.v197 as i64) as i128);
            l.v113 = ((l.v192 as i64) as u64);
            l.v80 = l.v195;
            l.v79 = l.v190;
            l.v74 = l.v186;
            let _ = ((l.v188.wrapping_add(348_i64)), (l.v208 as i64));
            let _ = ((l.v188.wrapping_add(340_i64)), l.v207);
            let _ = ((l.v188.wrapping_add(360_i64)), ((((l.v223.wrapping_add(4_i64)) as u64) >> 32) as i64));
            l.result = (((l.v223.wrapping_add(3_i64)).wrapping_add(4_i64)) as u64);
            // field: Geometry::flags (u32 @ +352)
            let _ = ((l.v188.wrapping_add(352_i64)), ((l.v223.wrapping_add(3_i64)).wrapping_add(4_i64)));
            let _ = (l.v188, (l.v111 as i64));
            let _ = ((l.v188.wrapping_add(16_i64)), (l.v112 as i64));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v188.wrapping_add(32_i64)), (l.v109 as i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v188.wrapping_add(48_i64)), (l.v110 as i64));
            let _ = ((l.v188.wrapping_add(412_i64)), 1_i64);
            return Some(if ((l.v92 as i64) != 0_i64) { 87 } else { 94 });
        }
        87 => {
            l.v114 = (l.v186.wrapping_add(10_i64));
            l.v115 = (l.v186.wrapping_add(57_i64));
            l.result = ((l.v115.wrapping_add(144_i64)) as u64);
            l.v116 = ((l.v115.wrapping_add(152_i64)) as u64);
            let _ = ((l.v186.wrapping_add(14_i64)), 0_i64);
            return Some(if ((l.v116 as i64) > ((l.v198 as i64).wrapping_add(0_i64))) { 88 } else { 92 });
        }
        88 => {
            l.v117 = ((112_i64.wrapping_mul(((l.v198 as i64).wrapping_add(0_i64)))) as u64);
            // field: Geometry::skin_indices_len (usize @ +80)
            l.v118 = ((l.result as i64).wrapping_add(((112_i64.wrapping_mul(((l.v198 as i64).wrapping_add(0_i64)))).wrapping_add(80_i64))));
            return Some(if (l.v118 != 0_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(100);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            let _ = ((l.v188.wrapping_add(312_i64)), 0_i64);
            l.v82 = (l.v188.wrapping_add(312_i64));
            l.v83 = (0_i64 as u64);
            l.v84 = 0_i64;
            l.v74 = l.v186;
            return Some(93);
        }
        93 => {
            let _ = (l.v82, (l.v84.wrapping_add((l.v83 as i64))));
            l.v78 = ((l.v206 as i64) as u64);
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v76 = (l.v76 as i64).wrapping_add(6_i64);
            return Some(if (l.v76 == l.v77) { 97 } else { 99 });
        }
        97 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(74);
        }
        100 => {
            l.v119 = ((l.v112 as i64) as i128);
            l.v203 = l.v77;
            l.v202 = ((l.v93 as i64) as u64);
            l.v120 = (_mm_shuffle_ps(&[(l.v109 as i64), (l.v112 as i64), 170_i64]) as i128);
            l.v121 = (_mm_shuffle_ps(&[(l.v110 as i64), _mm_shuffle_ps(&[(l.v109 as i64), (l.v110 as i64), 51_i64]), 47_i64]) as i128);
            l.v122 = (_mm_shuffle_ps(&[(l.v110 as i64), _mm_unpackhi_pd(&[(l.v109 as i64), (l.v110 as i64)]), 42_i64]) as i128);
            l.v123 = (_mm_shuffle_ps(&[(l.v109 as i64), (l.v112 as i64), 255_i64]) as i128);
            l.v124 = (_mm_sub_ps(&[_mm_mul_ps(&[(l.v120 as i64), (l.v121 as i64)]), _mm_mul_ps(&[(l.v122 as i64), (l.v123 as i64)])]) as i128);
            l.v125 = (_mm_shuffle_ps(&[(l.v109 as i64), (l.v112 as i64), 85_i64]) as i128);
            l.v126 = (_mm_shuffle_ps(&[(l.v110 as i64), _mm_shuffle_ps(&[(l.v109 as i64), (l.v110 as i64), 17_i64]), 37_i64]) as i128);
            l.v127 = (_mm_sub_ps(&[_mm_mul_ps(&[(l.v125 as i64), (l.v121 as i64)]), _mm_mul_ps(&[(l.v126 as i64), (l.v123 as i64)])]) as i128);
            l.v128 = ((l.v109 as i64) as i128);
            l.v129 = (_mm_shuffle_ps(&[(l.v110 as i64), _mm_movelh_ps(&[(l.v109 as i64), (l.v110 as i64)]), 32_i64]) as i128);
            l.v130 = (_mm_mul_ps(&[(l.v126 as i64), (l.v120 as i64)]) as i128);
            l.v131 = (_mm_mul_ps(&[(l.v123 as i64), (l.v129 as i64)]) as i128);
            l.v132 = (_mm_mul_ps(&[(l.v120 as i64), (l.v129 as i64)]) as i128);
            l.v133 = (_mm_mul_ps(&[(l.v129 as i64), (l.v125 as i64)]) as i128);
            l.v134 = (_mm_sub_ps(&[_mm_mul_ps(&[(l.v125 as i64), (l.v122 as i64)]), (l.v130 as i64)]) as i128);
            l.v135 = (_mm_shuffle_ps(&[(l.v128 as i64), (l.v119 as i64), 0_i64]) as i128);
            l.v136 = (_mm_sub_ps(&[_mm_mul_ps(&[(l.v121 as i64), (l.v135 as i64)]), (l.v131 as i64)]) as i128);
            l.v137 = (_mm_sub_ps(&[_mm_mul_ps(&[(l.v122 as i64), (l.v135 as i64)]), (l.v132 as i64)]) as i128);
            l.v138 = (_mm_sub_ps(&[_mm_mul_ps(&[(l.v135 as i64), (l.v126 as i64)]), (l.v133 as i64)]) as i128);
            l.v139 = (_mm_shuffle_ps(&[_mm_movelh_ps(&[(l.v119 as i64), (l.v111 as i64)]), (l.v111 as i64), 8_i64]) as i128);
            l.v140 = (_mm_shuffle_ps(&[_mm_shuffle_ps(&[(l.v119 as i64), (l.v111 as i64), 17_i64]), (l.v111 as i64), 88_i64]) as i128);
            l.v141 = (_mm_shuffle_ps(&[_mm_unpackhi_pd(&[(l.v119 as i64), (l.v111 as i64)]), (l.v111 as i64), 168_i64]) as i128);
            l.v142 = (_mm_shuffle_ps(&[_mm_shuffle_ps(&[(l.v119 as i64), (l.v111 as i64), 51_i64]), (l.v111 as i64), 248_i64]) as i128);
            l.v143 = ((l.v111 as i64) as i128);
            l.v144 = (_mm_mul_ps(&[_mm_add_ps(&[_mm_mul_ps(&[(l.v142 as i64), (l.v134 as i64)]), _mm_sub_ps(&[_mm_mul_ps(&[(l.v140 as i64), (l.v124 as i64)]), _mm_mul_ps(&[(l.v141 as i64), (l.v127 as i64)])])]), 0_i64]) as i128);
            l.v145 = (_mm_mul_ps(&[_mm_add_ps(&[_mm_mul_ps(&[(l.v142 as i64), (l.v137 as i64)]), _mm_sub_ps(&[_mm_mul_ps(&[(l.v124 as i64), (l.v139 as i64)]), _mm_mul_ps(&[(l.v141 as i64), (l.v136 as i64)])])]), 0_i64]) as i128);
            l.v146 = (_mm_mul_ps(&[_mm_add_ps(&[_mm_mul_ps(&[(l.v142 as i64), (l.v138 as i64)]), _mm_sub_ps(&[_mm_mul_ps(&[(l.v127 as i64), (l.v139 as i64)]), _mm_mul_ps(&[(l.v136 as i64), (l.v140 as i64)])])]), 0_i64]) as i128);
            l.v147 = (_mm_mul_ps(&[_mm_add_ps(&[_mm_mul_ps(&[(l.v141 as i64), (l.v138 as i64)]), _mm_sub_ps(&[_mm_mul_ps(&[(l.v139 as i64), (l.v134 as i64)]), _mm_mul_ps(&[(l.v140 as i64), (l.v137 as i64)])])]), 0_i64]) as i128);
            l.v148 = (_mm_mul_ps(&[_mm_shuffle_ps(&[_mm_movelh_ps(&[(l.v144 as i64), (l.v145 as i64)]), _mm_movelh_ps(&[(l.v146 as i64), (l.v147 as i64)]), 136_i64]), (l.v143 as i64)]) as i128);
            l.v149 = (_mm_add_ps(&[_mm_unpackhi_pd(&[(l.v148 as i64), (l.v148 as i64)]), (l.v148 as i64)]) as i128);
            l.v150 = (1065353216_i64 as i128);
            let _ = (((l.v150 as i64).wrapping_add(0_i64)), ({ let _d = ((_mm_shuffle_ps(&[(l.v149 as i64), (l.v149 as i64), 85_i64]).wrapping_add(0_i64)).wrapping_add(((l.v149 as i64).wrapping_add(0_i64)))); if _d == 0 { 0_i64 } else { ((1.0_f64).to_bits() as i64).wrapping_div(_d) } }));
            l.v151 = (_mm_shuffle_ps(&[(l.v150 as i64), (l.v150 as i64), 0_i64]) as i128);
            l.v198 = (_mm_mul_ps(&[(l.v144 as i64), (l.v151 as i64)]) as i128);
            l.v204 = (_mm_mul_ps(&[(l.v145 as i64), (l.v151 as i64)]) as i128);
            l.v197 = (_mm_mul_ps(&[(l.v146 as i64), (l.v151 as i64)]) as i128);
            l.v152 = (_mm_mul_ps(&[(l.v151 as i64), (l.v147 as i64)]) as i128);
            l.v153 = ((l.result as i64).wrapping_add((l.v117 as i64)));
            // field: Geometry::skin_indices_ptr (*mut [u16; 4] @ +72)
            l.v154 = ((l.result as i64).wrapping_add(((l.v117 as i64).wrapping_add(72_i64))));
            l.v155 = (4_i64.wrapping_mul(l.v118));
            l.v156 = 0_i64;
            l.v157 = (0_i64 as u64);
            l.v74 = l.v186;
            l.v213 = ((l.v152 as i64) as i128);
            l.v205 = l.v154;
            return Some(101);
        }
        101 => {
            l.v169 = (0_i64 as i128);
            l.v170 = (0_i64 as i128);
            l.v171 = (1065353216_i64 as i128);
            l.v172 = (0_i64 as i128);
            return Some(if ((l.v157 as i64) < ((l.v153.wrapping_add(6_i64)).wrapping_add(1_i64))) { 102 } else { 103 });
        }
        102 => {
            l.v173 = (((l.v153.wrapping_add(6_i64)).wrapping_add(0_i64)) as u64);
            l.v171 = (((l.v173 as i64).wrapping_add(l.v156)) as i128);
            l.v170 = (((l.v173 as i64).wrapping_add((l.v156.wrapping_add(16_i64)))) as i128);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v169 = (((l.v173 as i64).wrapping_add((l.v156.wrapping_add(32_i64)))) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v172 = (((l.v173 as i64).wrapping_add((l.v156.wrapping_add(48_i64)))) as i128);
            return Some(103);
        }
        103 => {
            l.v174 = ((l.v154.wrapping_add((4_i64.wrapping_mul((l.v157 as i64))))) as u64);
            return Some(if ((l.v113 as i64) <= (l.v174 as i64)) { 104 } else { 105 });
        }
        104 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(105);
        }
        105 => {
            l.v175 = ((l.v174 as i64).wrapping_shl((6_i64 as u32)));
            l.v176 = ((l.v114.wrapping_add(l.v175)) as i128);
            l.v177 = ((l.v114.wrapping_add((l.v175.wrapping_add(16_i64)))) as i128);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            l.v178 = ((l.v114.wrapping_add((l.v175.wrapping_add(32_i64)))) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            l.v199 = ((l.v114.wrapping_add((l.v175.wrapping_add(48_i64)))) as i128);
            l.v179 = (l.v153 as i128);
            l.v180 = ((l.v153.wrapping_add(1_i64)) as i128);
            l.v201 = ((l.v153.wrapping_add(2_i64)) as i128);
            l.v200 = ((l.v153.wrapping_add(3_i64)) as i128);
            l.v181 = (l.v74.wrapping_add(14_i64));
            return Some(if (l.v181 == (l.v74.wrapping_add(12_i64))) { 106 } else { 107 });
        }
        106 => {
            l.v182 = l.v114;
            l.v194 = l.v155;
            l.v222 = ((l.v172 as i64) as i128);
            l.v221 = ((l.v169 as i64) as i128);
            l.v220 = ((l.v170 as i64) as i128);
            l.v219 = ((l.v171 as i64) as i128);
            l.v218 = ((l.v179 as i64) as i128);
            l.v217 = ((l.v180 as i64) as i128);
            l.v216 = ((l.v178 as i64) as i128);
            l.v215 = ((l.v177 as i64) as i128);
            l.v214 = ((l.v176 as i64) as i128);
            let _ = sub_193860(&[(0_i64.wrapping_add(12_i64))]);
            l.v176 = ((l.v214 as i64) as i128);
            l.v177 = ((l.v215 as i64) as i128);
            l.v178 = ((l.v216 as i64) as i128);
            l.v180 = ((l.v217 as i64) as i128);
            l.v179 = ((l.v218 as i64) as i128);
            l.v171 = ((l.v219 as i64) as i128);
            l.v170 = ((l.v220 as i64) as i128);
            l.v169 = ((l.v221 as i64) as i128);
            l.v172 = ((l.v222 as i64) as i128);
            l.v154 = l.v205;
            l.v152 = ((l.v213 as i64) as i128);
            l.v155 = l.v194;
            l.v114 = l.v182;
            l.v113 = ((l.v192 as i64) as u64);
            l.v80 = l.v195;
            l.v79 = l.v190;
            l.v74 = l.v186;
            return Some(107);
        }
        107 => {
            l.v158 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v176 as i64), (l.v176 as i64), 255_i64]), (l.v152 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v176 as i64), (l.v176 as i64), 170_i64]), (l.v197 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v176 as i64), (l.v176 as i64), 85_i64]), (l.v204 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v176 as i64), (l.v176 as i64), 0_i64]), (l.v198 as i64)])])])]) as i128);
            l.v159 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v177 as i64), (l.v177 as i64), 255_i64]), (l.v152 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v177 as i64), (l.v177 as i64), 170_i64]), (l.v197 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v177 as i64), (l.v177 as i64), 85_i64]), (l.v204 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v177 as i64), (l.v177 as i64), 0_i64]), (l.v198 as i64)])])])]) as i128);
            l.v160 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v178 as i64), (l.v178 as i64), 255_i64]), (l.v152 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v178 as i64), (l.v178 as i64), 170_i64]), (l.v197 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v178 as i64), (l.v178 as i64), 85_i64]), (l.v204 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v178 as i64), (l.v178 as i64), 0_i64]), (l.v198 as i64)])])])]) as i128);
            l.v161 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v199 as i64), (l.v199 as i64), 255_i64]), (l.v152 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v199 as i64), (l.v199 as i64), 170_i64]), (l.v197 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v199 as i64), (l.v199 as i64), 85_i64]), (l.v204 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v199 as i64), (l.v199 as i64), 0_i64]), (l.v198 as i64)])])])]) as i128);
            l.v162 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v171 as i64), (l.v171 as i64), 255_i64]), (l.v161 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v171 as i64), (l.v171 as i64), 170_i64]), (l.v160 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v171 as i64), (l.v171 as i64), 85_i64]), (l.v159 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v171 as i64), (l.v171 as i64), 0_i64]), (l.v158 as i64)])])])]) as i128);
            l.v163 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v170 as i64), (l.v170 as i64), 255_i64]), (l.v161 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v170 as i64), (l.v170 as i64), 170_i64]), (l.v160 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v170 as i64), (l.v170 as i64), 85_i64]), (l.v159 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v170 as i64), (l.v170 as i64), 0_i64]), (l.v158 as i64)])])])]) as i128);
            l.v164 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v169 as i64), (l.v169 as i64), 255_i64]), (l.v161 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v169 as i64), (l.v169 as i64), 170_i64]), (l.v160 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v169 as i64), (l.v169 as i64), 85_i64]), (l.v159 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v169 as i64), (l.v169 as i64), 0_i64]), (l.v158 as i64)])])])]) as i128);
            l.v165 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v172 as i64), (l.v172 as i64), 255_i64]), (l.v161 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v172 as i64), (l.v172 as i64), 170_i64]), (l.v160 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v172 as i64), (l.v172 as i64), 85_i64]), (l.v159 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v172 as i64), (l.v172 as i64), 0_i64]), (l.v158 as i64)])])])]) as i128);
            l.v166 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v201 as i64), (l.v201 as i64), 255_i64]), (l.v165 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v201 as i64), (l.v201 as i64), 170_i64]), (l.v164 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v201 as i64), (l.v201 as i64), 85_i64]), (l.v163 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v201 as i64), (l.v201 as i64), 0_i64]), (l.v162 as i64)])])])]) as i128);
            l.v167 = (_mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v200 as i64), (l.v200 as i64), 255_i64]), (l.v165 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v200 as i64), (l.v200 as i64), 170_i64]), (l.v164 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v200 as i64), (l.v200 as i64), 85_i64]), (l.v163 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v200 as i64), (l.v200 as i64), 0_i64]), (l.v162 as i64)])])])]) as i128);
            l.v168 = (l.v74.wrapping_add(13_i64));
            l.result = ((l.v181.wrapping_shl((6_i64 as u32))) as u64);
            let _ = ((l.v168.wrapping_add((l.result as i64))), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v179 as i64), (l.v179 as i64), 255_i64]), (l.v165 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v179 as i64), (l.v179 as i64), 170_i64]), (l.v164 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v179 as i64), (l.v179 as i64), 85_i64]), (l.v163 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v179 as i64), (l.v179 as i64), 0_i64]), (l.v162 as i64)])])])]));
            let _ = ((l.v168.wrapping_add(((l.result as i64).wrapping_add(16_i64)))), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v180 as i64), (l.v180 as i64), 255_i64]), (l.v165 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v180 as i64), (l.v180 as i64), 170_i64]), (l.v164 as i64)]), _mm_add_ps(&[_mm_mul_ps(&[_mm_shuffle_ps(&[(l.v180 as i64), (l.v180 as i64), 85_i64]), (l.v163 as i64)]), _mm_mul_ps(&[_mm_shuffle_ps(&[(l.v180 as i64), (l.v180 as i64), 0_i64]), (l.v162 as i64)])])])]));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v168.wrapping_add(((l.result as i64).wrapping_add(32_i64)))), (l.v166 as i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v168.wrapping_add(((l.result as i64).wrapping_add(48_i64)))), (l.v167 as i64));
            l.v83 = ((l.v181.wrapping_add(1_i64)) as u64);
            let _ = ((l.v74.wrapping_add(14_i64)), (l.v83 as i64));
            l.v156 = (l.v156 as i64).wrapping_add(64_i64);
            l.v157 = (l.v157 as i64).wrapping_add(1_i64) as u64;
            l.v155 = (l.v155 as i64).wrapping_sub(4_i64);
            return Some(if (l.v155 != 0_i64) { 101 } else { 108 });
        }
        108 => {
            l.v82 = (l.v188.wrapping_add(312_i64));
            let _ = ((l.v188.wrapping_add(312_i64)), 0_i64);
            return Some(if ((l.v83 as i64) > (l.v188.wrapping_add(296_i64))) { 109 } else { 110 });
        }
        109 => {
            let _ = sub_1b97a0(&[(0_i64.wrapping_add(296_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v84 = (l.v188.wrapping_add(312_i64));
            l.v81 = ((l.v202 as i64) as u64);
            return Some(114);
        }
        110 => {
            l.v84 = 0_i64;
            l.v81 = ((l.v202 as i64) as u64);
            return Some(if ((l.v83 as i64) == 0_i64) { 111 } else { 113 });
        }
        111 => {
            l.v83 = (0_i64 as u64);
            l.v84 = 0_i64;
            return Some(115);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v183 = ((l.v81 as i64) as u64);
            // field: Geometry::raw_bytes (Vec<u8> @ +304)
            l.result = (memcpy(&[({ let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v188.wrapping_add(304_i64)).wrapping_add((l.v84.wrapping_shl((6_i64 as u32)))))]); 0_i64 }); ({ let _ = 0_i64; (0_i64.wrapping_shl((6_i64 as u32))) }) })]) as u64);
            l.v81 = ((l.v183 as i64) as u64);
            l.v80 = l.v195;
            l.v79 = l.v190;
            l.v74 = l.v186;
            return Some(115);
        }
        115 => {
            l.v77 = l.v203;
            return Some(93);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l._ret = ((l.result as i64) as u64);
            return None;
        }
        118 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xc5f610 | size=4827B | source=crates/kr-assets/src/geometry.rs:416
// attributed_module=kr_assets::geometry | attr_crate=kr-assets | attr_source=crates/kr-assets/src/geometry.rs:414 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_c5f610(mut a1: i64, mut a2: i64, mut a3: u64) -> u64 {
    let mut l = LocalsC5F610 {
        a1,
        a2,
        a3,
        result: 0_u64,
        v10: 0_u64,
        v100: 0.0_f32,
        v101: 0_i128,
        v102: 0.0_f32,
        v103: 0.0_f32,
        v104: 0_i128,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0.0_f64,
        v109: 0_i128,
        v11: 0_i64,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u64,
        v117: 0_u64,
        v118: 0_i64,
        v119: 0_i128,
        v12: 0_i64,
        v120: 0_i128,
        v121: 0_i128,
        v122: 0_i128,
        v123: 0_i128,
        v124: 0_i128,
        v125: 0_i128,
        v126: 0_i128,
        v127: 0_i128,
        v128: 0_i128,
        v129: 0_i128,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i128,
        v132: 0_i128,
        v133: 0_i128,
        v134: 0_i128,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_u64,
        v140: 0_i128,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i128,
        v144: 0_i128,
        v145: 0_i128,
        v146: 0_i128,
        v147: 0_i128,
        v148: 0_i128,
        v149: 0_i128,
        v15: 0_i64,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_u64,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i128,
        v162: 0_i128,
        v163: 0_i128,
        v164: 0_i128,
        v165: 0_i128,
        v166: 0_i128,
        v167: 0_i128,
        v168: 0_i64,
        v169: 0_i128,
        v17: 0_i32,
        v170: 0_i128,
        v171: 0_i128,
        v172: 0_i128,
        v173: 0_u64,
        v174: 0_u64,
        v175: 0_i64,
        v176: 0_i128,
        v177: 0_i128,
        v178: 0_i128,
        v179: 0_i128,
        v18: 0_i32,
        v180: 0_i128,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_u64,
        v184: 0_i64,
        v185: 0.0_f64,
        v186: 0_i64,
        v187: 0_i128,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i32,
        v190: 0_i64,
        v191: 0_u64,
        v192: 0_u64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i128,
        v198: 0_i128,
        v199: 0_i128,
        v20: 0_i64,
        v200: 0_i128,
        v201: 0_i128,
        v202: 0_u64,
        v203: 0_i64,
        v204: 0_i128,
        v205: 0_i64,
        v206: 0_u64,
        v207: 0_i64,
        v208: 0_i32,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i32,
        v212: 0_i128,
        v213: 0_i128,
        v214: 0_i128,
        v215: 0_i128,
        v216: 0_i128,
        v217: 0_i128,
        v218: 0_i128,
        v219: 0_i128,
        v22: 0_i64,
        v220: 0_i128,
        v221: 0_i128,
        v222: 0_i128,
        v223: 0_i64,
        v23: 0_u64,
        v24: 0_i128,
        v25: 0_i128,
        v26: 0.0_f32,
        v27: 0.0_f32,
        v28: 0.0_f32,
        v29: 0.0_f32,
        v3: 0_i64,
        v30: 0_i128,
        v31: 0_i128,
        v32: 0_i128,
        v33: 0_i128,
        v34: 0.0_f32,
        v35: 0.0_f32,
        v36: 0.0_f32,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_i128,
        v4: 0_u64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i128,
        v43: 0_i128,
        v44: 0_i128,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i128,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i128,
        v61: 0_i128,
        v62: 0_i128,
        v63: 0_i128,
        v64: 0_u64,
        v65: 0_u64,
        v66: 0_u64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i32,
        v74: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_u64,
        v82: 0_i64,
        v83: 0_u64,
        v84: 0_i64,
        v85: 0_u64,
        v86: 0_i128,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_u32,
        v93: 0_u64,
        v94: 0_i128,
        v95: 0_i64,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i128,
        v99: 0_i128,
        _ret: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_c5f610_part0(&mut l, _pc),
            1 => sub_c5f610_part1(&mut l, _pc),
            2 => sub_c5f610_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
