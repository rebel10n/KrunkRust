// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Decompiled function: sub_6846c0 at 0x6846c0 (2549B), crates/kr-render/src/scene.rs:723
// Source path: crates/kr-render/src/scene.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

use std::mem;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderObjectKind {
    Standard,
    Skinned,
    FastPath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeHandle {
    pub index: u32,
    pub generation: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct ObjectPart {
    pub node_index: u32,
}

#[derive(Debug, Clone)]
pub struct RenderObject {
    pub kind: RenderObjectKind,
    pub parts: Vec<ObjectPart>,
    pub active_part_index: usize,
    pub root_handle: NodeHandle,
}

/// Hand-translated from Hex-Rays `sub_6846C0` (`0x6846c0`, 2549B, `scene.rs:723`),
/// wired to the ELF-pinned `RenderSceneState`, `SceneSlot`, `SceneNode`, and `RustVec` layouts.
/// Instantiates or updates `object` inside `state.scenes[scene_id]` with isolated
/// default weight/flag stacks, updates per-part visibility, and runs an iterative DFS
/// dirty-flag propagation (`dirty_flags |= 1`) across the root subtree.
pub fn sub_6846c0<FFast, FAlloc, FBuild>(
    object: &RenderObject,
    state: &mut RenderSceneState,
    scene_id: u32,
    mut fast_path: FFast,
    mut alloc_root: FAlloc,
    mut build_subtree: FBuild,
) -> u32
where
    FFast: FnMut(&RenderObject, &mut RenderSceneState) -> u32,
    FAlloc: FnMut(&mut RenderSceneState, u32) -> u32,
    FBuild: FnMut(&mut RenderSceneState, &RenderObject),
{
    if object.kind == RenderObjectKind::FastPath {
        return fast_path(object, state);
    }

    let prev_valid = state.active_scene_valid;
    let prev_id = state.active_scene_id;
    state.active_scene_valid = 1;
    state.active_scene_id = scene_id;
    let root_id = alloc_root(state, scene_id);

    // Swap in fresh single-element default stacks (8x [1.0f32], 1x [0u32], 1x [1u8]).
    let mut w_bufs: [[f32; 1]; 8] = [[1.0]; 8];
    let mut z_buf: [u32; 1] = [0];
    let mut f_buf: [u8; 1] = [1];
    let make_vec = |ptr: *mut u8| RustVec { cap: 1, ptr, len: 1 };

    let saved_w0 = mem::replace(&mut state.default_weights_0, make_vec(w_bufs[0].as_mut_ptr() as *mut u8));
    let saved_w1 = mem::replace(&mut state.default_weights_1, make_vec(w_bufs[1].as_mut_ptr() as *mut u8));
    let saved_w2 = mem::replace(&mut state.default_weights_2, make_vec(w_bufs[2].as_mut_ptr() as *mut u8));
    let saved_w3 = mem::replace(&mut state.default_weights_3, make_vec(w_bufs[3].as_mut_ptr() as *mut u8));
    let saved_w4 = mem::replace(&mut state.default_weights_4, make_vec(w_bufs[4].as_mut_ptr() as *mut u8));
    let saved_w5 = mem::replace(&mut state.default_weights_5, make_vec(w_bufs[5].as_mut_ptr() as *mut u8));
    let saved_w6 = mem::replace(&mut state.default_weights_6, make_vec(w_bufs[6].as_mut_ptr() as *mut u8));
    let saved_w7 = mem::replace(&mut state.default_weights_7, make_vec(w_bufs[7].as_mut_ptr() as *mut u8));
    let saved_z = mem::replace(&mut state.default_zeros_u32, make_vec(z_buf.as_mut_ptr() as *mut u8));
    let saved_f = mem::replace(&mut state.default_flags_u8, make_vec(f_buf.as_mut_ptr()));

    build_subtree(state, object);

    // Restore original stacks.
    state.default_weights_0 = saved_w0;
    state.default_weights_1 = saved_w1;
    state.default_weights_2 = saved_w2;
    state.default_weights_3 = saved_w3;
    state.default_weights_4 = saved_w4;
    state.default_weights_5 = saved_w5;
    state.default_weights_6 = saved_w6;
    state.default_weights_7 = saved_w7;
    state.default_zeros_u32 = saved_z;
    state.default_flags_u8 = saved_f;

    let slot_idx = if state.active_scene_valid != 0 {
        state.active_scene_id as usize
    } else {
        0
    };

    if !state.scenes.ptr.is_null() && slot_idx < state.scenes.len {
        // SAFETY: `slot_idx < state.scenes.len` checked above.
        let slot = unsafe { &mut *(state.scenes.ptr as *mut SceneSlot).add(slot_idx) };
        if slot.occupied_niche != -1 && !slot.nodes.ptr.is_null() {
            let nodes = unsafe {
                core::slice::from_raw_parts_mut(slot.nodes.ptr as *mut SceneNode, slot.nodes.len)
            };
            for (part_idx, part) in object.parts.iter().enumerate() {
                let nidx = part.node_index as usize;
                if nidx < nodes.len() {
                    nodes[nidx].visible = part_idx == object.active_part_index;
                }
            }

            let gens = if !slot.generations.ptr.is_null() {
                unsafe {
                    core::slice::from_raw_parts(
                        slot.generations.ptr as *const u32,
                        slot.generations.len,
                    )
                }
            } else {
                &[]
            };

            let root_idx = object.root_handle.index as usize;
            if root_idx < gens.len()
                && root_idx < nodes.len()
                && gens[root_idx] == object.root_handle.generation
                && nodes[root_idx].has_children
            {
                let mut stack = vec![root_idx];
                while let Some(node_idx) = stack.pop() {
                    nodes[node_idx].dirty_flags |= 1;
                    let mut child = nodes[node_idx].first_child;
                    while child >= 0 {
                        let c = child as usize;
                        if c >= nodes.len() {
                            break;
                        }
                        stack.push(c);
                        child = nodes[c].next_sibling;
                    }
                }
            }
        }
    }

    state.last_built_handle = root_id;
    state.active_scene_valid = prev_valid;
    state.active_scene_id = prev_id;
    root_id
}

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::RustVec;

/// Recovered `SceneNode` (`kr-render::scene`, kind: `struct`, confidence: `offset-inferred`, size: 432 bytes).
/// Source: linux-x64 ELF sub_6846C0 (crates/kr-render/src/scene.rs:723)
/// Notes: 432-byte scene graph node traversed via first_child/next_sibling (-1 sentinel) in sub_6846C0
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneNode {
    pub _pad_0: [u8; 320], // +0x0
    pub dirty_flags: u8, // +0x140 (320)
    pub _pad_1: [u8; 51], // +0x141
    pub first_child: i32, // +0x174 (372)
    pub _pad_2: [u8; 4], // +0x178
    pub next_sibling: i32, // +0x17c (380)
    pub _pad_3: [u8; 21], // +0x180
    pub visible: bool, // +0x195 (405)
    pub _pad_4: [u8; 10], // +0x196
    pub has_children: bool, // +0x1a0 (416)
    pub _pad_tail: [u8; 15], // +0x1a1..+0x1b0
}
const _: () = assert!(core::mem::size_of::<SceneNode>() == 432);

/// Recovered `SceneSlot` (`kr-render::scene`, kind: `struct`, confidence: `offset-inferred`, size: 296 bytes).
/// Source: linux-x64 ELF sub_6846C0 (crates/kr-render/src/scene.rs:723)
/// Notes: 296-byte scene slot in RenderSceneState::scenes; occupied_niche == -1 means empty slot
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneSlot {
    pub occupied_niche: i64, // +0x0 (0)
    pub _pad_0: [u8; 16], // +0x8
    pub nodes: RustVec, // +0x18 (24) | Rust type: Vec<SceneNode>
    pub generations: RustVec, // +0x30 (48) | Rust type: Vec<u32>
    pub _pad_tail: [u8; 224], // +0x48..+0x128
}
const _: () = assert!(core::mem::size_of::<SceneSlot>() == 248 + core::mem::size_of::<usize>() * 6);

/// Recovered `RenderSceneState` (`kr-render::scene`, kind: `struct`, confidence: `offset-inferred`, size: 11504 bytes).
/// Source: linux-x64 ELF sub_6846C0 (crates/kr-render/src/scene.rs:723)
/// Notes: Second argument (a2) to sub_6846C0; swaps 8 Vec<f32>=[1.0], Vec<u32>=[0], Vec<u8>=[1] during scene build
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderSceneState {
    pub _pad_0: [u8; 3824], // +0x0
    pub default_weights_0: RustVec, // +0xef0 (3824) | Rust type: Vec<f32>
    pub default_weights_1: RustVec, // +0xf08 (3848) | Rust type: Vec<f32>
    pub default_weights_2: RustVec, // +0xf20 (3872) | Rust type: Vec<f32>
    pub default_weights_3: RustVec, // +0xf38 (3896) | Rust type: Vec<f32>
    pub default_weights_4: RustVec, // +0xf50 (3920) | Rust type: Vec<f32>
    pub default_weights_5: RustVec, // +0xf68 (3944) | Rust type: Vec<f32>
    pub default_weights_6: RustVec, // +0xf80 (3968) | Rust type: Vec<f32>
    pub default_weights_7: RustVec, // +0xf98 (3992) | Rust type: Vec<f32>
    pub default_zeros_u32: RustVec, // +0xfb0 (4016) | Rust type: Vec<u32>
    pub _pad_1: [u8; 24], // +0xfc8
    pub default_flags_u8: RustVec, // +0xfe0 (4064) | Rust type: Vec<u8>
    pub _pad_2: [u8; 7160], // +0xff8
    pub scenes: RustVec, // +0x2bf0 (11248) | Rust type: Vec<SceneSlot>
    pub _pad_3: [u8; 104], // +0x2c08
    pub active_scene_valid: u32, // +0x2c70 (11376)
    pub active_scene_id: u32, // +0x2c74 (11380)
    pub _pad_4: [u8; 116], // +0x2c78
    pub last_built_handle: u32, // +0x2cec (11500)
}
const _: () = assert!(core::mem::size_of::<RenderSceneState>() == 11240 + core::mem::size_of::<usize>() * 33);

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x7a1200 | size=138B | source=crates/kr-render/src/scene.rs:38
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_7a1200(a1: *mut i32, a2: *const u8) -> u64 {
    use self::panic_oob_scene as sub_172658;

    let mut result = *(a2.add(208) as *const u32) as u64;
    let v3: i32;
    let v4: *const u32;
    let v5: *const i32;
    if result as u32 == 3 {
        let v6 = *(a2.add(216) as *const *const u8);
        v4 = v6.add(32) as *const u32;
        v5 = v6.add(36) as *const i32;
        let v7 = *v5;
        result = *v4 as u64;
        *a1.add(1) = result as i32;
        *a1.add(2) = v7;
        v3 = 1;
    } else if result as u32 == 2 {
        v4 = a2.add(212) as *const u32;
        v5 = a2.add(216) as *const i32;
        let v7 = *v5;
        result = *v4 as u64;
        *a1.add(1) = result as i32;
        *a1.add(2) = v7;
        v3 = 1;
    } else if result as u32 == 1 {
        if *(a2.add(224) as *const i64) == -1 {
            v4 = a2.add(232) as *const u32;
            v5 = a2.add(236) as *const i32;
        } else {
            if *(a2.add(240) as *const u64) == 0 {
                sub_172658(0, 0, 0x31BE320);
            }
            v4 = *(a2.add(232) as *const *const u32);
            v5 = v4.add(1) as *const i32;
        }
        let v7 = *v5;
        result = *v4 as u64;
        *a1.add(1) = result as i32;
        *a1.add(2) = v7;
        v3 = 1;
    } else {
        v3 = 0;
    }
    *a1 = v3;
    result
}

// split-locals | addr=0xc2b8d0 | source=crates/kr-render/src/scene.rs:325 | blocks=200 | chunks=5
#[allow(dead_code)]
struct LocalsC2B8D0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    mem: i64,
    result: i64,
    result2: i64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i128,
    v124: i32,
    v125: i64,
    v126: u64,
    v127: i64,
    v128: u64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: u32,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i128,
    v142: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i32,
    v19: i64,
    v2: u16,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i32,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i32,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: u64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: u32,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i32,
    v72: i32,
    v73: i64,
    v74: i32,
    v75: i32,
    v76: i64,
    v77: i32,
    v78: i32,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i32,
    v82: i32,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i32,
    v91: i32,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/5 | addr=0xc2b8d0 | source=crates/kr-render/src/scene.rs:325 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2b8d0_part0(l: &mut LocalsC2B8D0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = 0_i64;
            l.v2 = (0_i64 as u16);
            l.v3 = (l.v2 as i64);
            l.v4 = 0_i64;
            l.v5 = (0_i64 as u64);
            return Some(if ((l.v5 as i64) > l.v3) { 1 } else { 11 });
        }
        1 => {
            l.v12 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(46);
        }
        3 => {
            return Some(10);
        }
        4 => {
            l.v10 = l.v12;
            l.v6 = l.v12;
            l.v8 = l.a6;
            return Some(if (0_i64 != (l.v2 as i64)) { 5 } else { 7 });
        }
        5 => {
            return Some(46);
        }
        6 => {
            return Some(9);
        }
        7 => {
            return Some(91);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(17);
        }
        11 => {
            l.v11 = l.v3;
            l.v7 = l.a5;
            l.v9 = l.a6;
            return Some(if ((l.v5 as i64) == 0_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(81);
        }
        13 => {
            return Some(16);
        }
        14 => {
            return Some(46);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v14 = (l.v13.wrapping_sub(1_i64));
            l.v16 = l.v15;
            // field: SceneNode::first_child (i32 @ +372)
            l.v18 = (0_i64 as i32);
            l.v20 = l.v19;
            l.v21 = l.v14;
            l.v22 = l.v19;
            l.v24 = l.v23;
            l.v25 = ((l.v18 as i64) as i32);
            l.v26 = l.v14;
            return Some(if ((l.v18 as i64) != -1_i64) { 19 } else { 33 });
        }
        19 => {
            l.v41 = l.v22;
            return Some(if (l.v26 == l.v22) { 20 } else { 21 });
        }
        20 => {
            // function_178920(&v35, a2, v39, v24);
            l.v41 = l.v35;
            return Some(21);
        }
        21 => {
            l.v42 = (l.v25 as i64);
            // *(int32_t *)(4 * v26 + v39) = v25;
            l.v36 = l.v37;
            l.v33 = l.v39;
            l.v34 = l.v42;
            l.v30 = l.v29;
            l.v32 = l.v31;
            l.v27 = l.v38;
            l.v28 = l.v16;
            return Some(if (l.v38 <= l.v42) { 22 } else { 24 });
        }
        22 => {
            return Some(86);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v43 = (l.v26.wrapping_add(1_i64));
            l.v44 = 0_i64;
            l.v45 = (0_i64 as i32);
            l.v20 = l.v41;
            l.v21 = l.v43;
            l.v22 = l.v41;
            l.v24 = l.v44;
            l.v25 = ((l.v45 as i64) as i32);
            l.v26 = l.v43;
            return Some(25);
        }
        25 => {
            return Some(if ((l.v45 as i64) != -1_i64) { 26 } else { 32 });
        }
        26 => {
            l.v41 = l.v22;
            return Some(if (l.v26 == l.v22) { 27 } else { 28 });
        }
        27 => {
            // function_178920(&v35, a2, v39, v24);
            l.v41 = l.v35;
            return Some(28);
        }
        28 => {
            l.v42 = (l.v25 as i64);
            // *(int32_t *)(4 * v26 + v39) = v25;
            l.v36 = l.v37;
            l.v33 = l.v39;
            l.v34 = l.v42;
            l.v30 = l.v29;
            l.v32 = l.v31;
            l.v27 = l.v38;
            l.v28 = l.v16;
            return Some(if (l.v38 <= l.v42) { 29 } else { 31 });
        }
        29 => {
            return Some(86);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v43 = (l.v26.wrapping_add(1_i64));
            l.v44 = 0_i64;
            l.v45 = (0_i64 as i32);
            l.v20 = l.v41;
            l.v21 = l.v43;
            l.v22 = l.v41;
            l.v24 = l.v44;
            l.v25 = ((l.v45 as i64) as i32);
            l.v26 = l.v43;
            return Some(25);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v46 = l.v20;
            l.v47 = l.v46;
            l.v48 = l.v21;
            l.v49 = l.v16;
            return Some(if (l.v21 == 0_i64) { 34 } else { 40 });
        }
        34 => {
            return Some(if (l.v46 == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(165);
        }
        36 => {
            return Some(39);
        }
        37 => {
            // free(mem);
            return Some(165);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xc2b8d0 | source=crates/kr-render/src/scene.rs:325 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2b8d0_part1(l: &mut LocalsC2B8D0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(108);
        }
        41 => {
            return Some(42);
        }
        42 => {
            // function_1bafc0(&v1);
            l.v70 = l.v76;
            l.v71 = ((l.v77 as i64) as i32);
            l.v72 = ((l.v78 as i64) as i32);
            return Some(44);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v92 = 0_i64;
            // *(int32_t *)(v92 | 4) = v72;
            // *(int32_t *)(v92 + 8) = v71;
            l.v19 = l.v35;
            l.v23 = l.v70;
            l.v15 = (l.v50.wrapping_add(1_i64));
            return Some(18);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v93 = 0_i64;
            l.v94 = 0_i64;
            l.v95 = 0_i64;
            l.v96 = (l.v94.wrapping_add(l.v4));
            return Some(if (0_i64 != -1_i64) { 47 } else { 59 });
        }
        47 => {
            return Some(if (0_i64 == (l.v2 as i64)) { 48 } else { 58 });
        }
        48 => {
            l.v99 = l.v95;
            l.v98 = l.v95;
            return Some(if (l.v95 >= (l.v5 as i64)) { 49 } else { 51 });
        }
        49 => {
            return Some(84);
        }
        50 => {
            return Some(57);
        }
        51 => {
            l.v97 = 0_i64;
            l.v10 = l.v97;
            l.v6 = l.v95;
            l.v8 = l.v93;
            return Some(if (0_i64 == -1_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(84);
        }
        53 => {
            return Some(56);
        }
        54 => {
            return Some(91);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v100 = (l.v95.wrapping_add(1_i64));
            l.v101 = (l.v94.wrapping_add(296_i64));
            return Some(60);
        }
        60 => {
            return Some(if (l.v93 != l.v101) { 61 } else { 75 });
        }
        61 => {
            l.v94 = l.v101;
            l.v95 = l.v100;
            l.v96 = (l.v94.wrapping_add(l.v4));
            return Some(if (0_i64 != -1_i64) { 62 } else { 74 });
        }
        62 => {
            return Some(if (0_i64 == (l.v2 as i64)) { 63 } else { 73 });
        }
        63 => {
            l.v99 = l.v95;
            l.v98 = l.v95;
            return Some(if (l.v95 >= (l.v5 as i64)) { 64 } else { 66 });
        }
        64 => {
            return Some(84);
        }
        65 => {
            return Some(72);
        }
        66 => {
            l.v97 = 0_i64;
            l.v10 = l.v97;
            l.v6 = l.v95;
            l.v8 = l.v93;
            return Some(if (0_i64 == -1_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(84);
        }
        68 => {
            return Some(71);
        }
        69 => {
            return Some(91);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v100 = (l.v95.wrapping_add(1_i64));
            l.v101 = (l.v94.wrapping_add(296_i64));
            return Some(60);
        }
        75 => {
            l.v99 = l.v3;
            l.v98 = l.v100;
            l.v11 = l.v3;
            l.v7 = l.v100;
            l.v9 = 0_i64;
            return Some(if ((l.v5 as i64) == 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(81);
        }
        77 => {
            return Some(80);
        }
        78 => {
            return Some(84);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xc2b8d0 | source=crates/kr-render/src/scene.rs:325 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2b8d0_part2(l: &mut LocalsC2B8D0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            panic!("index out of bounds");
            l.v83 = l.v11;
            l.v84 = l.v7;
            l.v85 = l.v9;
            l.v86 = l.v102;
            l.v87 = l.v103;
            return Some(82);
        }
        82 => {
            panic!("index out of bounds");
            l.v105 = 0_i64;
            l.v106 = l.v104;
            l.v107 = l.v83;
            l.v108 = l.v84;
            l.v109 = l.v85;
            l.v110 = l.v86;
            l.v111 = l.v87;
            return Some(156);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v136 = l.v98;
            l.v10 = l.v4;
            l.v6 = l.v136;
            l.v8 = l.v93;
            return Some(if (0_i64 == -1_i64) { 85 } else { 88 });
        }
        85 => {
            panic!("runtime panic");
            l.v33 = l.v99;
            l.v34 = 0_i64;
            l.v30 = l.v136;
            l.v32 = l.v93;
            return Some(86);
        }
        86 => {
            panic!("index out of bounds");
            l.v117 = l.v36;
            l.v118 = l.v33;
            l.v119 = l.v30;
            l.v120 = l.v32;
            l.v121 = l.v27;
            l.v122 = l.v28;
            return Some(160);
        }
        87 => {
            return Some(90);
        }
        88 => {
            return Some(91);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v137 = 0_i64;
            // field: Material::specular ([f32; 4] @ +64)
            l.v37 = 0_i64;
            return Some(if (l.v37 <= l.v137) { 92 } else { 94 });
        }
        92 => {
            l._ret = l.result2;
            return None;
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v138 = (0_i64 as u32);
            l.result2 = l.v10;
            return Some(if (0_i64 != (l.v138 as i64)) { 95 } else { 97 });
        }
        95 => {
            l._ret = l.result2;
            return None;
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v31 = l.v8;
            l.v29 = l.v6;
            l.v139 = (l.v138 as i64);
            l.v38 = 0_i64;
            l.v112 = l.v139;
            l.v113 = l.v29;
            l.v114 = l.v31;
            l.v115 = l.v38;
            l.v116 = l.v137;
            return Some(if (l.v38 > l.v137) { 98 } else { 153 });
        }
        98 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v66 = 0_i64;
            l.v140 = 0_i64;
            l.result2 = l.v140;
            return Some(if (0_i64 != 1_i64) { 99 } else { 102 });
        }
        99 => {
            return Some(100);
        }
        100 => {
            l._ret = l.result2;
            return None;
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v142 = 0_i64;
            l.mem = 0_i64;
            l.v117 = l.v37;
            l.v118 = l.v139;
            l.v119 = l.v29;
            l.v120 = l.v31;
            l.v121 = l.v38;
            l.v122 = l.v137;
            return Some(if (l.mem == 0_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(160);
        }
        104 => {
            return Some(152);
        }
        105 => {
            l.v124 = (l.v142 as i32);
            l.v39 = l.mem;
            // *(int32_t *)mem = (int32_t)a2;
            l.v35 = 1_i64;
            // field: SceneNode::next_sibling (i32 @ +380)
            l.v40 = (l.v66.wrapping_add(380_i64));
            l.v47 = 1_i64;
            l.v48 = 1_i64;
            l.v49 = 0_i64;
            return Some(106);
        }
        106 => {
            return Some(if true { 107 } else { 150 });
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v50 = l.v49;
            l.v13 = l.v48;
            l.v51 = 0_i64;
            l.v52 = l.v37;
            l.v53 = l.v13;
            l.v54 = l.v51;
            l.v55 = l.v29;
            l.v56 = l.v31;
            l.v57 = l.v38;
            l.v58 = l.v50;
            return Some(if (l.v37 <= l.v51) { 109 } else { 111 });
        }
        109 => {
            return Some(150);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v59 = l.v37;
            l.v60 = l.v13;
            l.v61 = l.v51;
            l.v62 = l.v29;
            l.v63 = l.v31;
            l.v64 = l.v38;
            l.v65 = l.v50;
            return Some(if (l.v38 <= l.v51) { 112 } else { 114 });
        }
        112 => {
            return Some(161);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v17 = 0_i64;
            // field: CFrag::base ([f32; 3] @ +208)
            l.v67 = (0_i64 as u32);
            return Some(match (l.v67 as i64) {
                _ => 149, /* unrecovered default arm at 0xc2b8d0 */
            });
        }
        115 => {
            l.v68 = 0_i64;
            // field: MeshOut::flags (u32 @ +36)
            l.v69 = (l.v68.wrapping_add(36_i64));
            l.v70 = l.v69;
            l.v71 = (0_i64 as i32);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v72 = (0_i64 as i32);
            return Some(if (l.v50 == l.v1) { 116 } else { 118 });
        }
        116 => {
            return Some(42);
        }
        117 => {
            return Some(120);
        }
        118 => {
            return Some(44);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xc2b8d0 | source=crates/kr-render/src/scene.rs:325 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2b8d0_part3(l: &mut LocalsC2B8D0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v73 = (l.v17.wrapping_add(216_i64));
            l.v74 = (0_i64 as i32);
            l.v75 = (0_i64 as i32);
            l.v70 = l.v73;
            l.v71 = ((l.v74 as i64) as i32);
            l.v72 = ((l.v75 as i64) as i32);
            l.v76 = l.v73;
            l.v77 = ((l.v74 as i64) as i32);
            l.v78 = ((l.v75 as i64) as i32);
            return Some(if (l.v50 != l.v1) { 122 } else { 124 });
        }
        122 => {
            return Some(44);
        }
        123 => {
            return Some(126);
        }
        124 => {
            return Some(42);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v79 = (l.v67 as i64);
            l.v19 = l.v47;
            l.v23 = l.v79;
            l.v15 = l.v50;
            return Some(if ((l.v67 as i64) != 1_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(18);
        }
        129 => {
            return Some(147);
        }
        130 => {
            return Some(if (0_i64 == -1_i64) { 131 } else { 137 });
        }
        131 => {
            l.v80 = (l.v17.wrapping_add(236_i64));
            l.v81 = (0_i64 as i32);
            l.v82 = (0_i64 as i32);
            l.v70 = l.v80;
            l.v71 = ((l.v81 as i64) as i32);
            l.v72 = ((l.v82 as i64) as i32);
            l.v76 = l.v80;
            l.v77 = ((l.v81 as i64) as i32);
            l.v78 = ((l.v82 as i64) as i32);
            return Some(if (l.v50 != l.v1) { 132 } else { 134 });
        }
        132 => {
            return Some(44);
        }
        133 => {
            return Some(136);
        }
        134 => {
            return Some(42);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(146);
        }
        137 => {
            l.v83 = l.v79;
            l.v84 = l.v29;
            l.v85 = l.v31;
            l.v86 = l.v38;
            l.v87 = l.v50;
            return Some(if (0_i64 == 0_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(82);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v88 = 0_i64;
            l.v89 = (l.v88.wrapping_add(4_i64));
            l.v90 = (0_i64 as i32);
            l.v91 = (0_i64 as i32);
            l.v70 = l.v89;
            l.v71 = ((l.v90 as i64) as i32);
            l.v72 = ((l.v91 as i64) as i32);
            l.v76 = l.v89;
            l.v77 = ((l.v90 as i64) as i32);
            l.v78 = ((l.v91 as i64) as i32);
            return Some(if (l.v50 != l.v1) { 141 } else { 143 });
        }
        141 => {
            return Some(44);
        }
        142 => {
            return Some(145);
        }
        143 => {
            return Some(42);
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(106);
        }
        150 => {
            return Some(163);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(155);
        }
        153 => {
            return Some(158);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            panic!("index out of bounds");
            l.v112 = l.v107;
            l.v113 = l.v108;
            l.v114 = l.v109;
            l.v115 = l.v110;
            l.v116 = l.v111;
            return Some(158);
        }
        157 => {
            return Some(158);
        }
        158 => {
            panic!("index out of bounds");
            l._ret = l.result;
            return None;
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xc2b8d0 | source=crates/kr-render/src/scene.rs:325 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c2b8d0_part4(l: &mut LocalsC2B8D0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            panic!("allocation failed");
            l.v59 = l.v117;
            l.v60 = l.v118;
            l.v61 = 4_i64;
            l.v62 = l.v119;
            l.v63 = l.v120;
            l.v64 = l.v121;
            l.v65 = l.v122;
            return Some(161);
        }
        161 => {
            panic!("index out of bounds");
            l.v52 = l.v59;
            l.v53 = l.v60;
            l.v54 = l.v61;
            l.v55 = l.v62;
            l.v56 = l.v63;
            l.v57 = l.v64;
            l.v58 = l.v65;
            return Some(163);
        }
        162 => {
            return Some(163);
        }
        163 => {
            panic!("index out of bounds");
            l.v11 = l.v53;
            l.v7 = l.v55;
            l.v9 = l.v56;
            l.v102 = l.v57;
            l.v103 = l.v58;
            return Some(81);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v123 = (0_i64 as i128);
            return Some(if (l.v16 == 0_i64) { 166 } else { 168 });
        }
        166 => {
            return Some(171);
        }
        167 => {
            return Some(170);
        }
        168 => {
            l.v126 = (0_i64 as u64);
            l.v127 = 0_i64;
            // __asm_ucomiss(__asm_movss(0x3f800000), v123);
            l.v128 = (0_i64 as u64);
            l.v125 = 4_i64;
            return Some(176);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.result2 = l.v129;
            return Some(if (l.v1 != 0_i64) { 172 } else { 174 });
        }
        172 => {
            // free((int64_t *)4);
            l._ret = 0_i64;
            return None;
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(100);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v130 = l.v125;
            l.v131 = 0_i64;
            l.v132 = l.v131;
            return Some(if ((l.v126 as i64) > l.v131) { 177 } else { 191 });
        }
        177 => {
            l.v132 = l.v131;
            return Some(if (0_i64 != 0_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(194);
        }
        179 => {
            return Some(190);
        }
        180 => {
            l.v105 = (l.v128 as i64);
            l.v106 = l.v131;
            l.v107 = l.v1;
            l.v108 = (l.v126 as i64);
            l.v109 = l.v127;
            l.v110 = l.v38;
            l.v111 = l.v16;
            return Some(if ((l.v128 as i64) > l.v131) { 181 } else { 187 });
        }
        181 => {
            l.v133 = 0_i64;
            l.v134 = 0_i64;
            l.v132 = l.v133;
            return Some(if (0_i64 == 2_i64) { 182 } else { 184 });
        }
        182 => {
            return Some(194);
        }
        183 => {
            return Some(186);
        }
        184 => {
            // *(char *)(v134 + 284) = 1;
            // *(int32_t *)(v134 + 608) = (int32_t)__asm_movss_94(v123);
            // *(char *)(v134 + (int64_t)"/ld-linux-x86-64.so.2") = 1;
            l.v132 = l.v134;
            return Some(194);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(189);
        }
        187 => {
            return Some(156);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(193);
        }
        191 => {
            return Some(194);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v135 = (l.v130.wrapping_add(8_i64));
            l.v125 = l.v135;
            l.v129 = l.v132;
            return Some(if (l.v135 == 0_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(171);
        }
        196 => {
            return Some(199);
        }
        197 => {
            return Some(176);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc2b8d0 | size=1122B | source=crates/kr-render/src/scene.rs:325
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c2b8d0(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let mut l = LocalsC2B8D0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        mem: 0_i64,
        result: 0_i64,
        result2: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i128,
        v124: 0_i32,
        v125: 0_i64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_u64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: 0_u32,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i32,
        v19: 0_i64,
        v2: 0_u16,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i32,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i32,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_u32,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i32,
        v72: 0_i32,
        v73: 0_i64,
        v74: 0_i32,
        v75: 0_i32,
        v76: 0_i64,
        v77: 0_i32,
        v78: 0_i32,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i32,
        v82: 0_i32,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i32,
        v91: 0_i32,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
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
            0 => sub_c2b8d0_part0(&mut l, _pc),
            1 => sub_c2b8d0_part1(&mut l, _pc),
            2 => sub_c2b8d0_part2(&mut l, _pc),
            3 => sub_c2b8d0_part3(&mut l, _pc),
            4 => sub_c2b8d0_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xc243e0 | size=716B | source=crates/kr-render/src/scene.rs:331
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c243e0(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: u16 = 0_u16;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: u64 = 0_u64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: u64 = 0_u64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v50: u64 = 0_u64;
    let mut v51: u64 = 0_u64;
    let mut v52: i64 = 0_i64;
    let mut v53: u64 = 0_u64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: u32 = 0_u32;
    let mut v58: i64 = 0_i64;
    let mut v59: u32 = 0_u32;
    let mut v6: i64 = 0_i64;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i128 = 0_i128;
    let mut v64: i128 = 0_i128;
    let mut v65: i128 = 0_i128;
    let mut v66: i128 = 0_i128;
    let mut v67: i128 = 0_i128;
    let mut v68: i128 = 0_i128;
    let mut v69: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v70: i128 = 0_i128;
    let mut v71: i128 = 0_i128;
    let mut v72: i128 = 0_i128;
    let mut v73: i128 = 0_i128;
    let mut v74: i128 = 0_i128;
    let mut v75: i128 = 0_i128;
    let mut v76: i128 = 0_i128;
    let mut v77: i128 = 0_i128;
    let mut v78: i128 = 0_i128;
    let mut v79: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v80: i128 = 0_i128;
    let mut v81: i128 = 0_i128;
    let mut v82: i128 = 0_i128;
    let mut v83: i128 = 0_i128;
    let mut v84: i128 = 0_i128;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labc2443b,
        Labc24679,
        Labc24473,
        Labc244bd,
        Labc2468b,
        Labc2465e,
        Labc2469a,
        Labc2466d,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = (0_i64 as u64);
                v4 = (0_i64 as i128);
                v5 = ((v4 as i64) as i128);
                if (0_i64 > (v3 as i64)) {
                    v10 = 0_i64;
                    v5 = ((v4 as i64) as i128);
                    if (0_i64 != a4) {
                        { _block = CfgBlock::Labc2443b; continue; }
                    } else {
                        v11 = (0_i64 as u64);
                        v8 = (v3 as i64);
                        v9 = (v11 as i64);
                        v6 = a5;
                        v7 = a6;
                        if ((v11 as i64) > (v3 as i64)) {
                            v12 = 0_i64;
                            v5 = ((v4 as i64) as i128);
                            if (0_i64 != -1_i64) {
                                v13 = (0_i64 as i128);
                                v5 = (0_i64 as i128);
                            }
                            { _block = CfgBlock::Labc2443b; continue; }
                        } else {
                            { _block = CfgBlock::Labc24679; continue; }
                        }
                    }
                } else {
                    { _block = CfgBlock::Labc2443b; continue; }
                }
                _block = CfgBlock::Labc2443b;
                continue;
            }
            CfgBlock::Labc2443b => {
                v14 = (0_i64 as u16);
                v15 = (v14 as i64);
                v16 = 0_i64;
                v17 = (0_i64 as u64);
                if ((v17 as i64) > v15) {
                    v21 = 0_i64;
                    if (0_i64 == -1_i64) {
                        { _block = CfgBlock::Labc24473; continue; }
                    } else {
                        v20 = v15;
                        v18 = a5;
                        v19 = a6;
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 != (v14 as i64)) {
                            { _block = CfgBlock::Labc24473; continue; }
                        } else {
                            { _block = CfgBlock::Labc244bd; continue; }
                        }
                    }
                } else {
                    v20 = -1_i64;
                    v18 = a5;
                    v19 = a6;
                    if ((v17 as i64) == 0_i64) {
                        { _block = CfgBlock::Labc244bd; continue; }
                    } else {
                        { _block = CfgBlock::Labc24473; continue; }
                    }
                }
                _block = CfgBlock::Labc24679;
                continue;
            }
            CfgBlock::Labc24679 => {
                v22 = v9;
                panic!("index out of bounds");
                v24 = v23;
                v25 = v22;
                v26 = v8;
                v27 = v6;
                v28 = v7;
                { _block = CfgBlock::Labc2468b; continue; }
                _block = CfgBlock::Labc24473;
                continue;
            }
            CfgBlock::Labc24473 => {
                v41 = 0_i64;
                v42 = 0_i64;
                v43 = (v42.wrapping_add(v16));
                if (0_i64 != -1_i64) {
                    // field: Frame::fog ([f32; 4] @ +288)
                    if (0_i64 == (v14 as i64)) {
                        break;
                    }
                }
                v44 = (v42.wrapping_add(296_i64));
                v45 = 1_i64;
                v20 = -1_i64;
                v18 = v41;
                v19 = v41;
                while (v41 != v44) {
                    v42 = v44;
                    v46 = v45;
                    v43 = (v42.wrapping_add(v16));
                    if (0_i64 != -1_i64) {
                        v20 = v46;
                        v18 = v41;
                        v19 = v42;
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 == (v14 as i64)) {
                            break;
                        }
                    }
                    v44 = (v42.wrapping_add(296_i64));
                    v45 = (v46.wrapping_add(1_i64));
                    v20 = -1_i64;
                    v18 = v41;
                    v19 = v41;
                }
                { _block = CfgBlock::Labc244bd; continue; }
                _block = CfgBlock::Labc244bd;
                continue;
            }
            CfgBlock::Labc244bd => {
                v47 = (v20 as u64);
                v40 = 0_i64;
                if (v40 >= (v17 as i64)) {
                    { _block = CfgBlock::Labc2465e; continue; }
                } else {
                    v48 = 0_i64;
                    if (0_i64 == -1_i64) {
                        panic!("runtime panic");
                        { _block = CfgBlock::Labc2465e; continue; }
                    } else {
                        v50 = (0_i64 as u64);
                        // field: Material::specular ([f32; 4] @ +64)
                        v51 = (0_i64 as u64);
                        if ((v51 as i64) <= (v50 as i64)) {
                            return result;
                        }
                        v52 = 0_i64;
                        if (0_i64 != 0_i64) {
                            return result;
                        }
                        v53 = (0_i64 as u64);
                        v36 = (v53 as i64);
                        v37 = v48;
                        v35 = (v50 as i64);
                        v38 = v52;
                        v39 = v19;
                        if ((v53 as i64) > (v50 as i64)) {
                            // field: Material::uv0 ([f32; 4] @ +32)
                            v54 = 0_i64;
                            v55 = 0_i64;
                            // field: SceneNode::has_children (bool @ +416)
                            v56 = (v54.wrapping_add(416_i64));
                            if (0_i64 != 1_i64) {
                                return result;
                            }
                            v57 = (0_i64 as u32);
                            if ((v57 as i64) == -1_i64) {
                                return result;
                            }
                            v58 = (v57 as i64);
                            v24 = (v51 as i64);
                            v25 = v48;
                            v26 = v58;
                            v27 = v52;
                            v28 = 4294967295_i64;
                            if ((v51 as i64) > v58) {
                                v59 = (0_i64 as u32);
                                v60 = (v59 as i64);
                                v30 = (v51 as i64);
                                v31 = v60;
                                v32 = v52;
                                v33 = 4294967295_i64;
                                if ((v51 as i64) > v60) {
                                    if ((v57 as i64) == (v59 as i64)) {
                                        if (0_i64 == 0_i64) {
                                            return result;
                                        }
                                    }
                                    v36 = (v53 as i64);
                                    v37 = v60;
                                    v35 = v58;
                                    v38 = v52;
                                    v39 = 4294967295_i64;
                                    if ((v53 as i64) > v58) {
                                        v61 = 0_i64;
                                        if (0_i64 == 1_i64) {
                                            v62 = (v61.wrapping_add(v54));
                                            v63 = (0_i64 as i128);
                                            // field: Material::flags ([u32; 4] @ +176)
                                            v64 = (0_i64 as i128);
                                            v65 = (0_i64 as i128);
                                            v66 = (0_i64 as i128);
                                            v67 = (0_i64 as i128);
                                            v68 = (0_i64 as i128);
                                            v69 = (0_i64 as i128);
                                            v70 = (0_i64 as i128);
                                            v71 = (0_i64 as i128);
                                            v72 = (0_i64 as i128);
                                            v73 = (0_i64 as i128);
                                            v74 = (0_i64 as i128);
                                            v75 = (0_i64 as i128);
                                            v76 = (0_i64 as i128);
                                            v77 = (0_i64 as i128);
                                            v78 = (0_i64 as i128);
                                            v79 = (0_i64 as i128);
                                            v80 = (0_i64 as i128);
                                            v81 = (0_i64 as i128);
                                            v82 = (0_i64 as i128);
                                            v83 = (0_i64 as i128);
                                            v84 = (0_i64 as i128);
                                            v85 = (v62.wrapping_add(328_i64));
                                            // __asm_movlps(*v85, __asm_addps(__asm_movsd(*v85), v84));
                                            // field: Frame::sun_color ([f32; 4] @ +336)
                                            v86 = (v62.wrapping_add(336_i64));
                                            // *v86 = (int32_t)__asm_movss_96(__asm_addss_106(v83, *v86));
                                            // *(char *)(v62 + 412) = 1;
                                        }
                                        return result;
                                    }
                                    { _block = CfgBlock::Labc2466d; continue; }
                                } else {
                                    { _block = CfgBlock::Labc2469a; continue; }
                                }
                            } else {
                                { _block = CfgBlock::Labc2468b; continue; }
                            }
                        } else {
                            { _block = CfgBlock::Labc2466d; continue; }
                        }
                    }
                }
                _block = CfgBlock::Labc2468b;
                continue;
            }
            CfgBlock::Labc2468b => {
                panic!("index out of bounds");
                v30 = v29;
                v31 = v25;
                v32 = v27;
                v33 = v28;
                { _block = CfgBlock::Labc2469a; continue; }
                _block = CfgBlock::Labc2465e;
                continue;
            }
            CfgBlock::Labc2465e => {
                panic!("index out of bounds");
                v36 = (v17 as i64);
                v37 = v16;
                v35 = v40;
                v38 = v18;
                v39 = v19;
                { _block = CfgBlock::Labc2466d; continue; }
                _block = CfgBlock::Labc2469a;
                continue;
            }
            CfgBlock::Labc2469a => {
                v34 = v31;
                panic!("index out of bounds");
                _block = CfgBlock::Labc2466d;
                continue;
            }
            CfgBlock::Labc2466d => {
                panic!("index out of bounds");
                v9 = v37;
                v6 = v38;
                v7 = v39;
                { _block = CfgBlock::Labc24679; continue; }
                break;
            }
        }
    }
    0_i64
}

// evidence=native-exact | addr=0xc84a30 | size=5333B | source=crates/kr-render/src/scene.rs:331 | panic_locs=5
pub fn sub_c84a30() {
    todo!()
}

// evidence=ida-playable | addr=0x619150 | size=1214B | source=crates/kr-render/src/scene.rs:345
// attributed_module=kr_render::renderer | attr_crate=kr-render | attr_source=crates/kr-render/src/renderer.rs:345 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_619150(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) {
    let mut i: i64 = 0_i64;
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i32 = 0_i32;
    let mut v25: i64 = 0_i64;
    let mut v26: u64 = 0_u64;
    let mut v27: i64 = 0_i64;
    let mut v28: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v30: u32 = 0_u32;
    let mut v31: i16 = 0_i16;
    let mut v32: i64 = 0_i64;
    let mut v33: u32 = 0_u32;
    let mut v34: i32 = 0_i32;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: bool = false;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i16 = 0_i16;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i32 = 0_i32;
    let mut v51: i64 = 0_i64;
    let mut v52: u64 = 0_u64;
    let mut v53: i64 = 0_i64;
    let mut v54: u64 = 0_u64;
    let mut v55: i32 = 0_i32;
    let mut v56: i64 = 0_i64;
    let mut v57: i32 = 0_i32;
    let mut v58: i128 = 0_i128;
    let mut v59: i128 = 0_i128;
    let mut v60: i128 = 0_i128;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_619610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c18e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a3.wrapping_add(11376_i64)) == 1_i64) { 1 } else { 2 };
            }
            1 => {
                // field: RenderSceneState::active_scene_id (u32 @ +11380)
                v7 = ((a3.wrapping_add(11380_i64)) as u64);
                _pc = 3;
            }
            2 => {
                v7 = (0_i64 as u64);
                _pc = 3;
            }
            3 => {
                v8 = ((a3.wrapping_add(11264_i64)) as u64);
                _pc = if ((v8 as i64) <= (v7 as i64)) { 4 } else { 5 };
            }
            4 => {
                let _ = sub_172658(&[(v7 as i64), (v8 as i64), 0_i64]);
                _pc = 5;
            }
            5 => {
                v9 = (a3.wrapping_add(11256_i64));
                _pc = if ((v9.wrapping_add((296_i64.wrapping_mul((v7 as i64))))) == -1_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = sub_172730(&[0_i64, 5_i64, 0_i64, a4, a5, a6]);
                _pc = 7;
            }
            7 => {
                v10 = ((296_i64.wrapping_mul((v7 as i64))).wrapping_add(v9));
                _pc = if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 8 } else { 9 };
            }
            8 => {
                let _ = ((v11 as i64), __readfsqword(&[4294967272_i64]));
                let _ = (((v11 as i64).wrapping_add(1_i64)), __readfsqword(&[4294967280_i64]));
                _pc = 10;
            }
            9 => {
                v40 = a4;
                v41 = a2;
                let _ = ((v11 as i64), sub_1846ab0(&[(v7 as i64), a2, a3]));
                a2 = v41;
                a4 = v40;
                let _ = __writefsqword(&[4294967280_i64, ((v11 as i64).wrapping_add(1_i64))]);
                let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
                _pc = 10;
            }
            10 => {
                let _ = __writefsqword(&[4294967272_i64, ((v11 as i64).wrapping_add(1_i64))]);
                v58 = (0_i64 as i128);
                v59 = ((0_i64.wrapping_add(1_i64)) as i128);
                v60 = ((v11 as i64) as i128);
                let _ = ((v12 as i64), (a2.wrapping_add(1_i64)));
                // field: SceneSlot::generations (Vec<u32> @ +48)
                let _ = (((v12 as i64).wrapping_add(1_i64)), ((v12 as i64).wrapping_add((48_i64.wrapping_mul((a2.wrapping_add(2_i64)))))));
                v13 = (a2.wrapping_add(4_i64));
                v14 = (16_i64.wrapping_mul((a2.wrapping_add(5_i64))));
                let _ = ((v62.wrapping_add(0_i64)), 0_i64);
                let _ = ((v62.wrapping_add(2_i64)), 0_i64);
                let _ = ((v62.wrapping_add(4_i64)), v13);
                let _ = ((v62.wrapping_add(5_i64)), (v13.wrapping_add(v14)));
                let _ = ((v62.wrapping_add(6_i64)), (v12 as i64));
                let _ = ((v62.wrapping_add(8_i64)), a4);
                let _ = ((v62.wrapping_add(9_i64)), v10);
                let _ = sub_619610(&[(v55 as i64), v62]);
                _pc = if ((v55 as i64) == 1_i64) { 11 } else { 48 };
            }
            11 => {
                v45 = v10;
                v51 = a1;
                v15 = malloc(&[48_i64]);
                _pc = if (v15 != 0_i64) { 12 } else { 46 };
            }
            12 => {
                v16 = v15;
                let _ = ((v15.wrapping_add(2_i64)), (v57 as i64));
                let _ = (v15, v56);
                v46 = 4_i64;
                ptr = v15;
                v48 = 1_i64;
                let _ = qmemcpy(&[v63, v62, 80_i64]);
                v17 = 1_i64;
                i = 0_i64;
                _pc = 13;
            }
            13 => {
                _pc = if true { 14 } else { 21 };
            }
            14 => {
                let _ = sub_619610(&[v61, v63]);
                _pc = if ((v61.wrapping_add(0_i64)) != 1_i64) { 16 } else { 18 };
            }
            15 => {
                i = (i as i64).wrapping_add(12_i64);
                _pc = 13;
            }
            16 => {
                _pc = 21;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = if (v17 == v46) { 19 } else { 20 };
            }
            19 => {
                let _ = sub_18ae00(&[v46, v17, 1_i64, 4_i64, 12_i64]);
                v16 = ptr;
                _pc = 20;
            }
            20 => {
                // field: MeshIn::flags (u32 @ +20)
                let _ = ((v16.wrapping_add((i.wrapping_add(20_i64)))), (v61.wrapping_add(3_i64)));
                let _ = ((v16.wrapping_add((i.wrapping_add(12_i64)))), (v61.wrapping_add(1_i64)));
                v48 = 0_i64;
                _pc = 13;
            }
            21 => {
                v21 = ptr;
                v22 = v10;
                _pc = 22;
            }
            22 => {
                v23 = (v17.wrapping_sub(1_i64));
                v48 = (v17.wrapping_sub(1_i64));
                v24 = ((v21.wrapping_add(((3_i64.wrapping_mul(v17)).wrapping_sub(1_i64)))) as i32);
                v25 = (v21.wrapping_add(((3_i64.wrapping_mul(v17)).wrapping_sub(3_i64))));
                v49 = v25;
                v50 = ((v24 as i64) as i32);
                _pc = if (sub_c18e80(&[(v58 as i64), v49]) == 0_i64) { 23 } else { 42 };
            }
            23 => {
                v26 = ((v22.wrapping_add(8_i64)) as u64);
                _pc = if ((v26 as i64) > v25) { 24 } else { 41 };
            }
            24 => {
                v27 = (v22.wrapping_add(7_i64));
                _pc = if ((v27.wrapping_add((4_i64.wrapping_mul(v25)))) == (((v25 as u64) >> 32) as i64)) { 25 } else { 40 };
            }
            25 => {
                v28 = ((v22.wrapping_add(5_i64)) as u64);
                _pc = if ((v28 as i64) <= v25) { 26 } else { 27 };
            }
            26 => {
                let _ = sub_172658(&[v25, (v22.wrapping_add(5_i64)), 0_i64]);
                _pc = 27;
            }
            27 => {
                v29 = (v22.wrapping_add(4_i64));
                _pc = if ((v29.wrapping_add(((432_i64.wrapping_mul(v25)).wrapping_add(416_i64)))) == 1_i64) { 28 } else { 39 };
            }
            28 => {
                // field: Frame::hemi_ground ([f32; 4] @ +432)
                v30 = ((v29.wrapping_add(((432_i64.wrapping_mul(v25)).wrapping_add(368_i64)))) as u32);
                _pc = if ((v30 as i64) != -1_i64) { 29 } else { 38 };
            }
            29 => {
                // field: Material::grad1 ([f32; 4] @ +144)
                v31 = ((v45.wrapping_add(144_i64)) as i16);
                v32 = ((12_i64.wrapping_mul(v17)).wrapping_sub(4_i64));
                v54 = ((v26 as i64) as u64);
                v53 = v27;
                v52 = ((v28 as i64) as u64);
                v44 = ((v31 as i64) as i16);
                _pc = 30;
            }
            30 => {
                _pc = if ((v28 as i64) <= (v30 as i64)) { 31 } else { 32 };
            }
            31 => {
                let _ = sub_172658(&[(v30 as i64), (v28 as i64), 0_i64]);
                _pc = 32;
            }
            32 => {
                _pc = if ((v26 as i64) <= (v30 as i64)) { 33 } else { 34 };
            }
            33 => {
                let _ = sub_172658(&[(v30 as i64), (v26 as i64), 0_i64]);
                _pc = 34;
            }
            34 => {
                // field: Frame::hemi_ground ([f32; 4] @ +432)
                v33 = ((v29.wrapping_add(((432_i64.wrapping_mul((v30 as i64))).wrapping_add(376_i64)))) as u32);
                v34 = ((v27.wrapping_add((4_i64.wrapping_mul((v30 as i64))))) as i32);
                _pc = if ((v17.wrapping_sub(1_i64)) == v46) { 35 } else { 36 };
            }
            35 => {
                v35 = v29;
                let _ = sub_18ae00(&[v46, (v17.wrapping_sub(1_i64)), 1_i64, 4_i64, 12_i64]);
                v31 = ((v44 as i64) as i16);
                v29 = v35;
                v27 = v53;
                v28 = ((v52 as i64) as u64);
                v26 = ((v54 as i64) as u64);
                v21 = ptr;
                _pc = 36;
            }
            36 => {
                let _ = ((v21.wrapping_add((v32.wrapping_sub(8_i64)))), (v30 as i64));
                let _ = ((v21.wrapping_add((v32.wrapping_sub(4_i64)))), (v34 as i64));
                let _ = ((v21.wrapping_add(v32)), (v31 as i64));
                v48 = 0_i64;
                v32 = (v32 as i64).wrapping_add(12_i64);
                v30 = ((v33 as i64) as u32);
                _pc = if ((v33 as i64) != -1_i64) { 30 } else { 37 };
            }
            37 => {
                v23 = (v17.wrapping_sub(1_i64));
                _pc = 38;
            }
            38 => {
                v22 = v45;
                _pc = 39;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = 41;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                v17 = v23;
                _pc = if (v23 != 0_i64) { 22 } else { 43 };
            }
            43 => {
                v36 = ((v58 as i64) as i128);
                v37 = ((v59 as i64) as i128);
                v38 = ((if (v46 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v39 = v51;
                let _ = ((v51.wrapping_add(2_i64)), (v60 as i64));
                let _ = ((v39.wrapping_add(1_i64)), (v37 as i64));
                let _ = (v39, (v36 as i64));
                _pc = if (!((v38 as i64) != 0_i64)) { 44 } else { 45 };
            }
            44 => {
                let _ = free(&[ptr]);
                _pc = 45;
            }
            45 => {
                _pc = 47;
            }
            46 => {
                let _ = sub_16c973(&[4_i64, 48_i64]);
                let _ = sub_619610(&[v42, v43]);
                _pc = 47;
            }
            47 => {
                _pc = 49;
            }
            48 => {
                v19 = ((v58 as i64) as i128);
                v20 = ((v59 as i64) as i128);
                let _ = ((a1.wrapping_add(2_i64)), (v60 as i64));
                let _ = ((a1.wrapping_add(1_i64)), (v20 as i64));
                let _ = (a1, (v19 as i64));
                _pc = 49;
            }
            49 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=600 | chunks=15
#[allow(dead_code)]
struct LocalsCC23D0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    a7: i8,
    a8: i16,
    mem: i64,
    mem2: Vec<u8>,
    mem3: i64,
    mem4: Vec<u8>,
    mem5: Vec<u8>,
    result: i64,
    result2: i64,
    result3: i64,
    size: i32,
    v1: i64,
    v10: u32,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i8,
    v105: i8,
    v106: i8,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i8,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: u32,
    v115: i32,
    v116: i64,
    v117: i64,
    v118: i8,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: u32,
    v126: i64,
    v127: i64,
    v128: u32,
    v129: i64,
    v13: u64,
    v130: i64,
    v131: i64,
    v132: i32,
    v133: u64,
    v134: i64,
    v135: u16,
    v136: i64,
    v137: u64,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i128,
    v144: i128,
    v145: i64,
    v146: i128,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: bool,
    v155: i64,
    v156: u32,
    v157: i64,
    v158: i64,
    v159: i128,
    v16: i64,
    v160: i64,
    v161: i8,
    v162: i64,
    v163: i8,
    v164: i64,
    v165: i8,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: u32,
    v18: i64,
    v180: i32,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: u64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v191: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i128,
    v197: i64,
    v198: i128,
    v199: i64,
    v2: i32,
    v20: i64,
    v200: i64,
    v201: i64,
    v202: i128,
    v203: i64,
    v204: i128,
    v205: i128,
    v206: i32,
    v207: i128,
    v208: i128,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i128,
    v216: i32,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: u64,
    v221: i128,
    v222: i128,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: i128,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: u64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i32,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: u64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i128,
    v257: i64,
    v258: i128,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i128,
    v262: i64,
    v263: i128,
    v264: i128,
    v265: i32,
    v266: i128,
    v267: i128,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i128,
    v271: i128,
    v272: i32,
    v273: i64,
    v274: i64,
    v275: u64,
    v276: i128,
    v277: i128,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i8,
    v283: i8,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: u32,
    v296: u32,
    v297: i64,
    v298: i64,
    v299: i64,
    v3: u32,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v303: i8,
    v304: i64,
    v305: i64,
    v306: i64,
    v307: i8,
    v308: i8,
    v309: i8,
    v31: i64,
    v310: i8,
    v311: i8,
    v312: bool,
    v313: i64,
    v314: i64,
    v315: i64,
    v316: i64,
    v317: i128,
    v318: i128,
    v319: i64,
    v32: i64,
    v320: i64,
    v321: i8,
    v322: i8,
    v323: i8,
    v324: i8,
    v325: i128,
    v326: i64,
    v327: i64,
    v328: i128,
    v329: i8,
    v33: i64,
    v330: i8,
    v331: i8,
    v332: i128,
    v333: i32,
    v334: u64,
    v335: i128,
    v336: i128,
    v337: i8,
    v338: i8,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i32,
    v342: i32,
    v343: u32,
    v344: u32,
    v345: bool,
    v346: i64,
    v347: i32,
    v348: i64,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: u64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i64,
    v374: i64,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i128,
    v391: i64,
    v392: i128,
    v393: i64,
    v394: i128,
    v395: i64,
    v396: i128,
    v397: i128,
    v398: i32,
    v399: i128,
    v4: i64,
    v40: i64,
    v400: i128,
    v401: i64,
    v402: i64,
    v403: i128,
    v404: i128,
    v405: i32,
    v406: i64,
    v407: i64,
    v408: u64,
    v409: i128,
    v41: i64,
    v410: i128,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: i64,
    v426: i64,
    v427: i64,
    v428: i64,
    v429: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i128,
    v436: i64,
    v437: i128,
    v438: i64,
    v439: i128,
    v44: i64,
    v440: i64,
    v441: i128,
    v442: i128,
    v443: i32,
    v444: i128,
    v445: i128,
    v446: i64,
    v447: i64,
    v448: i128,
    v449: i128,
    v45: i64,
    v450: i32,
    v451: i64,
    v452: i64,
    v453: u64,
    v454: i64,
    v455: i128,
    v456: i64,
    v457: i128,
    v458: i128,
    v459: i64,
    v46: i64,
    v460: i128,
    v461: i128,
    v462: i64,
    v463: u32,
    v464: i32,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i64,
    v483: i64,
    v484: i128,
    v485: i64,
    v486: i128,
    v487: i64,
    v488: i128,
    v489: i64,
    v49: i64,
    v490: i128,
    v491: i128,
    v492: i32,
    v493: i128,
    v494: i128,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: i8,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: u64,
    v503: i64,
    v504: i128,
    v505: i64,
    v506: i64,
    v507: i128,
    v508: i64,
    v509: i64,
    v51: i64,
    v510: i128,
    v511: i64,
    v512: i128,
    v513: i64,
    v514: i64,
    v515: i128,
    v516: i128,
    v517: i32,
    v518: i64,
    v519: i32,
    v52: i64,
    v520: i16,
    v521: i16,
    v522: i16,
    v523: i32,
    v524: i8,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: i8,
    v529: i8,
    v53: i64,
    v530: i8,
    v531: i8,
    v532: i128,
    v533: i128,
    v534: i64,
    v535: i64,
    v536: i64,
    v537: i64,
    v538: i64,
    v539: i64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i128,
    v544: i8,
    v545: i8,
    v546: i64,
    v547: i64,
    v548: u32,
    v549: u32,
    v55: i64,
    v550: i64,
    v551: i8,
    v552: u32,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i64,
    v557: i128,
    v558: i64,
    v559: i64,
    v56: i64,
    v560: i64,
    v561: i64,
    v562: bool,
    v563: i64,
    v564: i64,
    v565: i64,
    v566: i64,
    v567: i64,
    v568: i64,
    v569: i64,
    v57: i64,
    v570: i64,
    v571: i64,
    v572: i64,
    v573: i64,
    v574: i64,
    v575: i64,
    v576: i64,
    v577: i64,
    v578: i64,
    v579: i64,
    v58: i64,
    v580: u32,
    v581: i64,
    v582: i64,
    v583: i8,
    v584: i8,
    v585: i64,
    v586: i64,
    v587: i8,
    v588: i64,
    v589: i64,
    v59: i64,
    v590: i64,
    v591: i64,
    v592: i64,
    v593: i64,
    v594: i64,
    v595: i8,
    v596: u32,
    v597: u64,
    v598: u32,
    v599: i64,
    v60: i64,
    v600: i64,
    v601: i64,
    v602: i64,
    v603: i8,
    v604: i64,
    v605: u16,
    v606: i64,
    v607: i64,
    v608: i64,
    v609: i32,
    v61: i64,
    v610: i64,
    v611: i64,
    v612: i64,
    v613: i32,
    v614: i64,
    v615: i64,
    v616: i64,
    v617: i64,
    v618: i64,
    v619: i64,
    v62: i64,
    v620: u32,
    v621: i64,
    v622: i8,
    v623: i64,
    v624: i64,
    v625: i64,
    v626: i64,
    v627: i64,
    v628: i8,
    v629: i64,
    v63: i64,
    v630: i64,
    v631: i64,
    v632: i64,
    v633: i64,
    v634: i64,
    v635: i8,
    v636: i64,
    v637: i64,
    v638: i64,
    v639: u32,
    v64: i64,
    v640: i64,
    v641: i64,
    v642: i64,
    v643: i64,
    v644: i64,
    v645: u32,
    v646: i64,
    v647: i64,
    v648: i64,
    v649: i64,
    v65: i64,
    v650: i64,
    v651: i64,
    v652: i64,
    v653: i64,
    v654: i64,
    v655: i64,
    v656: u32,
    v657: i64,
    v658: i64,
    v659: i64,
    v66: i64,
    v660: i64,
    v661: i64,
    v662: i64,
    v663: i64,
    v664: i32,
    v665: u64,
    v666: u32,
    v667: u32,
    v668: i64,
    v669: i64,
    v67: i64,
    v670: i64,
    v671: i64,
    v672: i64,
    v673: i64,
    v674: i64,
    v675: i64,
    v676: bool,
    v677: i64,
    v678: i64,
    v679: u32,
    v68: i64,
    v680: i64,
    v681: i64,
    v682: i64,
    v683: u32,
    v684: i64,
    v69: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i32,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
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
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part0(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a2;
            l.v3 = ((l.v2 as i64) as u32);
            return Some(if (0_i64 != 0_i64) { 1 } else { 2 });
        }
        1 => {
            // function_1bc3e3();
            return Some(2);
        }
        2 => {
            l.v4 = 0_i64;
            l.v5 = (0_i64 as i8);
            // unsigned char v6 = (v5 ^ 1) & *(char *)(a1 + (int64_t)&g691);
            // unsigned char v7 = (g565 ^ 1) & v6;
            return Some(if (0_i64 == 0_i64) { 3 } else { 5 });
        }
        3 => {
            l._ret = 0_i64;
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v8 = 0_i64;
            l.v9 = 0_i64;
            l.v10 = (0_i64 as u32);
            l.v11 = (0_i64 as i8);
            l.v12 = 0_i64;
            l.v13 = (0_i64 as u64);
            l.v14 = (l.v13 as i64);
            l.v15 = 0_i64;
            l.v16 = l.v12;
            l.v17 = l.a1;
            l.v18 = l.v8;
            return Some(if ((l.v13 as i64) > l.v12) { 6 } else { 113 });
        }
        6 => {
            l.v123 = 0_i64;
            l.v124 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 7 } else { 11 });
        }
        7 => {
            panic!("runtime panic");
            l.v84 = l.v123;
            l.v95 = 0_i64;
            l.v65 = l.v8;
            return Some(8);
        }
        8 => {
            panic!("index out of bounds");
            l.v85 = l.v84;
            l.v56 = l.a1;
            l.v67 = l.v65;
            l.v31 = l.v30;
            l.v33 = l.v32;
            l.v49 = l.v46;
            return Some(9);
        }
        9 => {
            panic!("allocation failed");
            l.v86 = l.v85;
            l.v57 = l.v56;
            l.v68 = l.v67;
            l.v21 = l.v31;
            l.v34 = l.v33;
            l.v50 = l.v49;
            return Some(374);
        }
        10 => {
            return Some(112);
        }
        11 => {
            l.v125 = (0_i64 as u32);
            l.v126 = (l.v125 as i64);
            // field: Material::specular ([f32; 4] @ +64)
            l.v127 = 0_i64;
            l.v103 = 0_i64;
            l.v44 = l.v127;
            l.v45 = 0_i64;
            return Some(if (l.v127 > l.v126) { 12 } else { 109 });
        }
        12 => {
            l.v128 = (0_i64 as u32);
            l.v103 = 0_i64;
            l.v44 = l.v127;
            l.v45 = 0_i64;
            return Some(if (0_i64 != (l.v128 as i64)) { 13 } else { 15 });
        }
        13 => {
            return Some(378);
        }
        14 => {
            return Some(108);
        }
        15 => {
            l.v129 = (l.v128 as i64);
            l.v121 = 0_i64;
            l.v92 = l.v129;
            l.v63 = l.a1;
            l.v74 = l.v8;
            l.v27 = l.v126;
            l.v42 = l.v127;
            l.v47 = l.v121;
            return Some(if (l.v121 > l.v126) { 16 } else { 105 });
        }
        16 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v122 = 0_i64;
            l.v103 = 0_i64;
            l.v44 = l.v127;
            l.v45 = 0_i64;
            return Some(if (0_i64 != 1_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(378);
        }
        18 => {
            return Some(104);
        }
        19 => {
            l.mem = 0_i64;
            l.v86 = l.v129;
            l.v57 = l.a1;
            l.v68 = l.v8;
            l.v21 = l.v126;
            l.v34 = l.v127;
            l.v50 = l.v121;
            return Some(if (l.mem == 0_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(374);
        }
        21 => {
            return Some(103);
        }
        22 => {
            l.v107 = l.mem;
            // *(int32_t *)mem = v125;
            l.v100 = 1_i64;
            l.v108 = 0_i64;
            l.v109 = 0_i64;
            l.v110 = 0_i64;
            l.v111 = 0_i64;
            l.v101 = 0_i64;
            l.v104 = (0_i64 as i8);
            l.v80 = 1_i64;
            l.v77 = 1_i64;
            l.v66 = l.v8;
            l.v28 = l.v126;
            l.v37 = l.v127;
            return Some(23);
        }
        23 => {
            return Some(if true { 24 } else { 101 });
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v38 = l.v37;
            l.v130 = l.v28;
            l.v131 = 0_i64;
            l.v89 = l.v107;
            l.v97 = l.v131;
            l.v60 = l.a1;
            l.v71 = l.v66;
            l.v24 = l.v130;
            l.v39 = l.v38;
            l.v53 = l.v121;
            return Some(if (l.v38 <= l.v131) { 26 } else { 28 });
        }
        26 => {
            return Some(101);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v88 = l.v107;
            l.v96 = l.v131;
            l.v59 = l.a1;
            l.v70 = l.v66;
            l.v23 = l.v130;
            l.v36 = l.v38;
            l.v52 = l.v121;
            return Some(if (l.v121 <= l.v131) { 29 } else { 31 });
        }
        29 => {
            return Some(376);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v81 = l.v80;
            l.v105 = ((l.v104 as i64) as i8);
            l.v102 = l.v101;
            l.v112 = (l.v77.wrapping_sub(1_i64));
            l.v113 = 0_i64;
            // field: CFrag::base ([f32; 3] @ +208)
            l.v132 = (0_i64 as i32);
            return Some(if ((l.v132 as i64) == 2_i64) { 32 } else { 61 });
        }
        32 => {
            l.v114 = (0_i64 as u32);
            l.v133 = ((l.v114 as i64) as u64);
            l.v106 = ((l.v105 as i64) as i8);
            l.v94 = l.v107;
            l.v82 = l.v81;
            return Some(if (0_i64 > (l.v133 as i64)) { 33 } else { 58 });
        }
        33 => {
            l.v115 = (0_i64 as i32);
            l.v106 = ((l.v105 as i64) as i8);
            l.v94 = l.v107;
            l.v82 = l.v81;
            return Some(if (0_i64 != (l.v115 as i64)) { 34 } else { 36 });
        }
        34 => {
            return Some(276);
        }
        35 => {
            return Some(57);
        }
        36 => {
            l.v116 = 0_i64;
            l.v1 = l.v116;
            l.v19 = l.v116;
            l.v90 = l.v107;
            l.v61 = l.a1;
            l.v72 = l.v113;
            l.v25 = l.v38;
            l.v40 = (l.v133 as i64);
            l.v54 = l.v121;
            return Some(if (l.v116 <= (l.v133 as i64)) { 37 } else { 39 });
        }
        37 => {
            return Some(367);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v134 = 0_i64;
            l.v117 = 0_i64;
            l.v106 = ((l.v105 as i64) as i8);
            l.v94 = l.v134;
            l.v82 = l.v81;
            return Some(if (0_i64 == 2_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part1(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(276);
        }
        41 => {
            return Some(56);
        }
        42 => {
            l.v118 = (0_i64 as i8);
            l.v78 = l.v112;
            return Some(if (0_i64 != 2_i64) { 43 } else { 53 });
        }
        43 => {
            l.v135 = (0_i64 as u16);
            l.v78 = 0_i64;
            return Some(if ((l.v135 as i64) == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(312);
        }
        45 => {
            return Some(52);
        }
        46 => {
            l.v136 = (l.v135 as i64);
            l.v78 = l.v136;
            l.v76 = (11_i64 as i32);
            l.v99 = 0_i64;
            l.v79 = l.v136;
            return Some(if ((l.v118 as i64) >= 4_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(312);
        }
        48 => {
            return Some(51);
        }
        49 => {
            return Some(323);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(55);
        }
        53 => {
            return Some(312);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(60);
        }
        58 => {
            return Some(276);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(100);
        }
        61 => {
            l.v106 = ((l.v105 as i64) as i8);
            l.v94 = l.v107;
            l.v82 = l.v81;
            return Some(if ((l.v132 as i64) != 1_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(276);
        }
        63 => {
            return Some(99);
        }
        64 => {
            l.v137 = (0_i64 as u64);
            l.v83 = l.v107;
            return Some(if (0_i64 > (l.v137 as i64)) { 65 } else { 96 });
        }
        65 => {
            l.v138 = 0_i64;
            l.v83 = l.v138;
            return Some(if (0_i64 != 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(306);
        }
        67 => {
            return Some(95);
        }
        68 => {
            l.v139 = 0_i64;
            l.v1 = l.v139;
            l.v20 = l.v139;
            l.v91 = l.v138;
            l.v98 = (l.v137 as i64);
            l.v62 = l.a1;
            l.v73 = l.v113;
            l.v26 = l.v130;
            l.v41 = l.v38;
            l.v55 = l.v121;
            return Some(if (l.v139 <= (l.v137 as i64)) { 69 } else { 71 });
        }
        69 => {
            return Some(368);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v119 = 0_i64;
            l.v140 = 0_i64;
            l.v83 = l.v119;
            return Some(if (0_i64 == -1_i64) { 72 } else { 74 });
        }
        72 => {
            return Some(306);
        }
        73 => {
            return Some(94);
        }
        74 => {
            l.v83 = l.v119;
            return Some(if (0_i64 == 0_i64) { 75 } else { 77 });
        }
        75 => {
            return Some(306);
        }
        76 => {
            return Some(93);
        }
        77 => {
            l.v120 = 0_i64;
            return Some(if (0_i64 == -1_i64) { 78 } else { 83 });
        }
        78 => {
            l.mem2 = vec![0u8; (8_i64 as usize).min(65536)];
            l.v87 = l.v119;
            l.v58 = l.a1;
            l.v69 = l.v113;
            l.v22 = l.v130;
            l.v35 = l.v38;
            l.v51 = l.v121;
            return Some(if l.mem2.is_empty() { 79 } else { 81 });
        }
        79 => {
            return Some(375);
        }
        _ => None,
    }
}

// split-helper 3/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part2(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            // *mem2 = *(int64_t *)(v113 + 232);
            l.v29 = 1_i64;
            l.mem3 = (l.mem2.len() as i64);
            return Some(327);
        }
        82 => {
            return Some(92);
        }
        83 => {
            // field: CFrag::mpos ([f32; 3] @ +240)
            l.v141 = 0_i64;
            l.v106 = ((l.v105 as i64) as i8);
            l.v94 = l.v119;
            l.v82 = l.v81;
            return Some(if (l.v141 == 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(276);
        }
        85 => {
            return Some(91);
        }
        86 => {
            l.v142 = 0_i64;
            l.size = (l.v142 as i32);
            l.mem3 = 0_i64;
            l.v93 = l.v119;
            l.v64 = l.a1;
            l.v75 = l.v113;
            l.v43 = l.v142;
            l.v48 = l.v121;
            return Some(if (l.mem3 == 0_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(371);
        }
        88 => {
            return Some(89);
        }
        89 => {
            // memcpy: memcpy(mem3, (int64_t *)*(int64_t *)(v113 + 232), size);
            l.v29 = l.v141;
            return Some(327);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            return Some(98);
        }
        96 => {
            return Some(306);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(23);
        }
        101 => {
            return Some(593);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(107);
        }
        105 => {
            return Some(370);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(111);
        }
        109 => {
            return Some(378);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(115);
        }
        113 => {
            return Some(366);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v144 = (0_i64 as i128);
            // *(int128_t *)(v145 + 12) = (int128_t)__asm_movdqu_98(__asm_movdqu(v146));
            // *(int128_t *)v145 = (int128_t)__asm_movdqu_98(v144);
            // *v147 = v148 + 1;
            l.result3 = l.v149;
            l.v151 = l.v150;
            return Some(if (l.v150 == l.v152) { 117 } else { 119 });
        }
        117 => {
            return Some(588);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(391);
        }
        _ => None,
    }
}

// split-helper 4/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part3(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v316 = l.v315;
            // memmove((int64_t *)(v316 + 28), (int64_t *)v316, (int32_t)v281);
            l.v145 = l.v316;
            return Some(116);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v318 = ((l.v317 as i64) as i128);
            l.v320 = (l.v319.wrapping_add(1_i64));
            l.v322 = ((l.v321 as i64) as i8);
            l.v324 = ((l.v323 as i64) as i8);
            l.v325 = ((l.v318 as i64) as i128);
            l.v326 = l.v320;
            return Some(if (l.v320 == l.v327) { 124 } else { 126 });
        }
        124 => {
            return Some(254);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(147);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v512 = ((l.v507 as i64) as i128);
            l.v513 = 0_i64;
            l.v514 = 0_i64;
            l.v515 = (0_i64 as i128);
            l.v516 = (0_i64 as i128);
            l.v517 = (0_i64 as i32);
            l.v518 = (l.v513.wrapping_add(l.v482));
            l.v519 = (0_i64 as i32);
            l.v520 = ((l.v517 as i64) as i16);
            l.v522 = (0_i64 as i16);
            l.v523 = (0_i64 as i32);
            l.v1 = l.a1;
            l.v524 = (-128_i64 as i8);
            return Some(if (0_i64 < 16_i64) { 129 } else { 131 });
        }
        129 => {
            // *v525 = *v525 + 1;
            l.v524 = (-1_i64 as i8);
            return Some(596);
        }
        130 => {
            return Some(133);
        }
        131 => {
            return Some(596);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v527 = (l.v526.wrapping_add(12_i64));
            l.v529 = ((l.v528 as i64) as i8);
            l.v531 = ((l.v530 as i64) as i8);
            l.v533 = ((l.v532 as i64) as i128);
            l.v535 = l.v534;
            l.v536 = l.v527;
            l.v538 = l.v537;
            l.v540 = l.v539;
            l.result3 = l.v534;
            return Some(if (l.v527 == l.v152) { 135 } else { 137 });
        }
        135 => {
            return Some(588);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(536);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.mem5 = vec![0u8; (1_i64 as usize).min(65536)];
            l.v85 = l.v563;
            l.v56 = l.v556;
            l.v67 = l.v542;
            l.v31 = l.v556;
            l.v33 = l.v541;
            l.v49 = l.v553;
            return Some(if l.mem5.is_empty() { 140 } else { 142 });
        }
        140 => {
            return Some(9);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v576 = (l.mem5.len() as i64);
            l.v577 = 1_i64;
            return Some(144);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v335 = (l.v558 as i128);
            l.v336 = (l.v560 as i128);
            l.v578 = l.v576;
            l.v579 = l.v578;
            l.v1 = l.a1;
            l.v327 = (l.v577.wrapping_add(l.v579));
            l.v580 = (0_i64 as u32);
            l.v344 = (0_i64 as u32);
            l.v363 = (0_i64 as u64);
            l.v369 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v580 as i64).wrapping_rem(_d) } });
            l.v371 = 0_i64;
            l.v378 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v344 as i64).wrapping_rem(_d) } });
            l.v380 = (l.v333 as i64);
            l.v322 = ((l.v545 as i64) as i8);
            l.v324 = ((l.v544 as i64) as i8);
            l.v325 = ((l.v543 as i64) as i128);
            l.v326 = l.v579;
            return Some(145);
        }
        145 => {
            return Some(if true { 146 } else { 253 });
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v319 = l.v326;
            l.v328 = ((l.v325 as i64) as i128);
            l.v329 = ((l.v324 as i64) as i8);
            l.v330 = ((l.v322 as i64) as i8);
            l.v331 = (0_i64 as i8);
            l.v332 = ((l.v333 as i64) as i128);
            l.v334 = (0_i64 as u64);
            // __asm_movq((int64_t)v161, __asm_movdqa(v336));
            l.v337 = ((l.v330 as i64) as i8);
            l.v338 = ((l.v329 as i64) as i8);
            l.v339 = l.v340;
            l.v341 = ((l.v342 as i64) as i32);
            return Some(if (0_i64 == 1_i64) { 148 } else { 149 });
        }
        148 => {
            l.v337 = (0_i64 as i8);
            l.v338 = (0_i64 as i8);
            l.v339 = l.v346;
            l.v341 = ((l.v347 as i64) as i32);
            return Some(149);
        }
        149 => {
            l.v348 = 0_i64;
            l.v349 = l.v339;
            l.v323 = ((l.v338 as i64) as i8);
            l.v321 = ((l.v337 as i64) as i8);
            l.v350 = (l.v341 as i64);
            l.v351 = l.v1;
            l.v352 = l.v351;
            return Some(if (0_i64 != 0_i64) { 150 } else { 184 });
        }
        150 => {
            l.v353 = l.v354;
            l.v355 = l.v356;
            return Some(match (l.v3 as i64) {
                _ => 158, /* unrecovered default arm at 0xcc23d0 */
            });
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            l.v353 = l.v357;
            l.v355 = l.v358;
            return Some(158);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v359 = 0_i64;
            l.v361 = 0_i64;
            l.v362 = 0_i64;
            l.v364 = 0_i64;
            l.v366 = 0_i64;
            l.v368 = 0_i64;
            l.v370 = 0_i64;
            l.v372 = 0_i64;
            l.v374 = 0_i64;
            l.v375 = 0_i64;
            l.v377 = 0_i64;
            l.v379 = 0_i64;
            l.v381 = 0_i64;
            l.v383 = 0_i64;
            l.v384 = 0_i64;
            l.v386 = 0_i64;
            l.v388 = 0_i64;
            l.v389 = 0_i64;
            l.v390 = (0_i64 as i128);
            l.v391 = (l.v388.wrapping_sub(40_i64));
            l.v392 = (0_i64 as i128);
            l.v393 = 0_i64;
            l.v394 = ((l.v392 as i64) as i128);
            l.v395 = 0_i64;
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i128);
            l.v398 = (0_i64 as i32);
            l.v399 = ((l.v394 as i64) as i128);
            l.v400 = ((l.v396 as i64) as i128);
            l.v401 = l.v393;
            return Some(if ((l.v398 as i64) != 0_i64) { 159 } else { 169 });
        }
        159 => {
            l.v403 = (0_i64 as i128);
            l.v404 = (0_i64 as i128);
            l.v402 = (l.v398 as i64);
            l.v405 = (0_i64 as i32);
            l.v406 = 0_i64;
            l.v1 = l.a1;
            l.v317 = ((l.v328 as i64) as i128);
            l.v411 = l.v348;
            return Some(if (l.v406 != 0_i64) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part4(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(123);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v407 = (l.v402.wrapping_add(4294967295_i64));
            l.v408 = (0_i64 as u64);
            l.v409 = (0_i64 as i128);
            l.v410 = (0_i64 as i128);
            return Some(163);
        }
        163 => {
            return Some(if ((l.v408 as i64) != 0_i64) { 164 } else { 168 });
        }
        164 => {
            l.v402 = 0_i64;
            l.v405 = (0_i64 as i32);
            l.v406 = 0_i64;
            l.v1 = l.a1;
            l.v317 = ((l.v328 as i64) as i128);
            l.v411 = l.v348;
            return Some(if (l.v406 != 0_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(123);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v407 = (l.v402.wrapping_add(4294967295_i64));
            l.v408 = (0_i64 as u64);
            l.v409 = (0_i64 as i128);
            l.v410 = (0_i64 as i128);
            return Some(163);
        }
        168 => {
            l.v399 = ((l.v409 as i64) as i128);
            l.v400 = ((l.v410 as i64) as i128);
            l.v401 = 0_i64;
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(if (0_i64 == 0_i64) { 171 } else { 183 });
        }
        171 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v412 = (l.v401.wrapping_add(16_i64));
            l.v393 = l.v412;
            l.v394 = ((l.v399 as i64) as i128);
            l.v395 = 0_i64;
            l.v396 = (0_i64 as i128);
            l.v397 = (0_i64 as i128);
            l.v398 = (0_i64 as i32);
            l.v399 = ((l.v394 as i64) as i128);
            l.v400 = ((l.v396 as i64) as i128);
            l.v401 = l.v393;
            return Some(if ((l.v398 as i64) != 0_i64) { 172 } else { 182 });
        }
        172 => {
            l.v403 = (0_i64 as i128);
            l.v404 = (0_i64 as i128);
            l.v402 = (l.v398 as i64);
            l.v405 = (0_i64 as i32);
            l.v406 = 0_i64;
            l.v1 = l.a1;
            l.v317 = ((l.v328 as i64) as i128);
            l.v411 = l.v348;
            return Some(if (l.v406 != 0_i64) { 173 } else { 175 });
        }
        173 => {
            return Some(123);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v407 = (l.v402.wrapping_add(4294967295_i64));
            l.v408 = (0_i64 as u64);
            l.v409 = (0_i64 as i128);
            l.v410 = (0_i64 as i128);
            return Some(176);
        }
        176 => {
            return Some(if ((l.v408 as i64) != 0_i64) { 177 } else { 181 });
        }
        177 => {
            l.v402 = 0_i64;
            l.v405 = (0_i64 as i32);
            l.v406 = 0_i64;
            l.v1 = l.a1;
            l.v317 = ((l.v328 as i64) as i128);
            l.v411 = l.v348;
            return Some(if (l.v406 != 0_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(123);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v407 = (l.v402.wrapping_add(4294967295_i64));
            l.v408 = (0_i64 as u64);
            l.v409 = (0_i64 as i128);
            l.v410 = (0_i64 as i128);
            return Some(176);
        }
        181 => {
            l.v399 = ((l.v409 as i64) as i128);
            l.v400 = ((l.v410 as i64) as i128);
            l.v401 = 0_i64;
            return Some(182);
        }
        182 => {
            return Some(170);
        }
        183 => {
            l.v352 = l.v1;
            return Some(184);
        }
        184 => {
            l.v413 = l.v352;
            l.v414 = l.v348;
            return Some(if (0_i64 != 0_i64) { 185 } else { 219 });
        }
        185 => {
            l.v415 = l.v354;
            l.v416 = l.v356;
            return Some(match (l.v3 as i64) {
                _ => 193, /* unrecovered default arm at 0xcc23d0 */
            });
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v415 = l.v357;
            l.v416 = l.v358;
            return Some(193);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v417 = 0_i64;
            l.v418 = 0_i64;
            l.v419 = 0_i64;
            l.v420 = 0_i64;
            l.v421 = 0_i64;
            l.v422 = 0_i64;
            l.v423 = 0_i64;
            l.v424 = 0_i64;
            l.v425 = 0_i64;
            l.v426 = 0_i64;
            l.v427 = 0_i64;
            l.v428 = 0_i64;
            l.v429 = 0_i64;
            l.v430 = 0_i64;
            l.v431 = 0_i64;
            l.v432 = 0_i64;
            l.v433 = 0_i64;
            l.v434 = 0_i64;
            l.v435 = (0_i64 as i128);
            l.v436 = (l.v433.wrapping_sub(28_i64));
            l.v437 = (0_i64 as i128);
            l.v438 = 0_i64;
            l.v439 = ((l.v437 as i64) as i128);
            l.v440 = 0_i64;
            l.v441 = (0_i64 as i128);
            l.v442 = (0_i64 as i128);
            l.v443 = (0_i64 as i32);
            l.v444 = ((l.v439 as i64) as i128);
            l.v445 = ((l.v441 as i64) as i128);
            l.v446 = 0_i64;
            return Some(if ((l.v443 as i64) != 0_i64) { 194 } else { 204 });
        }
        194 => {
            l.v448 = (0_i64 as i128);
            l.v449 = (0_i64 as i128);
            l.v447 = (l.v443 as i64);
            l.v450 = (0_i64 as i32);
            l.v451 = 0_i64;
            l.v1 = l.a1;
            l.v317 = ((l.v328 as i64) as i128);
            l.v411 = l.v447;
            return Some(if (l.v451 != 0_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(123);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v452 = (l.v447.wrapping_add(4294967295_i64));
            l.v453 = (0_i64 as u64);
            l.v454 = 0_i64;
            l.v444 = (0_i64 as i128);
            l.v445 = (0_i64 as i128);
            l.v446 = l.v454;
            return Some(198);
        }
        198 => {
            return Some(if ((l.v453 as i64) != 0_i64) { 199 } else { 203 });
        }
        199 => {
            l.v447 = l.v454;
            l.v450 = (0_i64 as i32);
            l.v451 = 0_i64;
            l.v1 = l.a1;
            l.v317 = ((l.v328 as i64) as i128);
            l.v411 = l.v447;
            return Some(if (l.v451 != 0_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part5(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(123);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v452 = (l.v447.wrapping_add(4294967295_i64));
            l.v453 = (0_i64 as u64);
            l.v454 = 0_i64;
            l.v444 = (0_i64 as i128);
            l.v445 = (0_i64 as i128);
            l.v446 = l.v454;
            return Some(198);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v455 = (0_i64 as i128);
            l.v414 = l.v446;
            return Some(205);
        }
        205 => {
            return Some(if (0_i64 == 0_i64) { 206 } else { 218 });
        }
        206 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v456 = (l.v438.wrapping_add(16_i64));
            l.v438 = l.v456;
            l.v439 = ((l.v444 as i64) as i128);
            l.v440 = 0_i64;
            l.v441 = (0_i64 as i128);
            l.v442 = (0_i64 as i128);
            l.v443 = (0_i64 as i32);
            l.v444 = ((l.v439 as i64) as i128);
            l.v445 = ((l.v441 as i64) as i128);
            l.v446 = 0_i64;
            return Some(if ((l.v443 as i64) != 0_i64) { 207 } else { 217 });
        }
        207 => {
            l.v448 = (0_i64 as i128);
            l.v449 = (0_i64 as i128);
            l.v447 = (l.v443 as i64);
            l.v450 = (0_i64 as i32);
            l.v451 = 0_i64;
            l.v1 = l.a1;
            l.v317 = ((l.v328 as i64) as i128);
            l.v411 = l.v447;
            return Some(if (l.v451 != 0_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(123);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v452 = (l.v447.wrapping_add(4294967295_i64));
            l.v453 = (0_i64 as u64);
            l.v454 = 0_i64;
            l.v444 = (0_i64 as i128);
            l.v445 = (0_i64 as i128);
            l.v446 = l.v454;
            return Some(211);
        }
        211 => {
            return Some(if ((l.v453 as i64) != 0_i64) { 212 } else { 216 });
        }
        212 => {
            l.v447 = l.v454;
            l.v450 = (0_i64 as i32);
            l.v451 = 0_i64;
            l.v1 = l.a1;
            l.v317 = ((l.v328 as i64) as i128);
            l.v411 = l.v447;
            return Some(if (l.v451 != 0_i64) { 213 } else { 215 });
        }
        213 => {
            return Some(123);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v452 = (l.v447.wrapping_add(4294967295_i64));
            l.v453 = (0_i64 as u64);
            l.v454 = 0_i64;
            l.v444 = (0_i64 as i128);
            l.v445 = (0_i64 as i128);
            l.v446 = l.v454;
            return Some(211);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v455 = (0_i64 as i128);
            l.v414 = l.v446;
            return Some(205);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v457 = ((l.v334 as i64) as i128);
            l.v458 = (0_i64 as i128);
            // __asm_movups_94(v328, __asm_movups(v457));
            l.v100 = 0_i64;
            // function_c38180(v459, &v100);
            return Some(if (0_i64 != 0_i64) { 220 } else { 221 });
        }
        220 => {
            l.v100 = 0_i64;
            return Some(221);
        }
        221 => {
            l.v460 = (0_i64 as i128);
            l.v461 = (0_i64 as i128);
            l.v100 = 0_i64;
            l.v462 = 0_i64;
            l.v1 = l.a1;
            l.v317 = ((l.v461 as i64) as i128);
            l.v411 = l.v414;
            return Some(if (l.v462 == 0_i64) { 222 } else { 251 });
        }
        222 => {
            return Some(if ((l.v463 as i64) < 10_i64) { 223 } else { 225 });
        }
        223 => {
            l.v464 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v465 = 0_i64;
            l.v467 = 0_i64;
            l.v468 = 0_i64;
            l.v469 = 0_i64;
            l.v470 = 0_i64;
            l.v471 = 0_i64;
            l.v472 = 0_i64;
            l.v473 = 0_i64;
            l.v474 = 0_i64;
            l.v475 = 0_i64;
            l.v476 = 0_i64;
            l.v477 = 0_i64;
            l.v479 = 0_i64;
            l.v480 = 0_i64;
            l.v481 = 0_i64;
            l.v482 = 0_i64;
            l.v483 = 0_i64;
            l.v484 = (0_i64 as i128);
            l.v485 = (l.v482.wrapping_sub(28_i64));
            l.v486 = (0_i64 as i128);
            l.v487 = 0_i64;
            l.v488 = ((l.v486 as i64) as i128);
            l.v489 = 0_i64;
            l.v490 = (0_i64 as i128);
            l.v491 = (0_i64 as i128);
            l.v492 = (0_i64 as i32);
            l.v493 = ((l.v488 as i64) as i128);
            l.v494 = ((l.v490 as i64) as i128);
            l.v495 = 0_i64;
            return Some(if ((l.v492 as i64) != 0_i64) { 226 } else { 236 });
        }
        226 => {
            l.v496 = (l.v492 as i64);
            l.v497 = 0_i64;
            l.v498 = 0_i64;
            l.v499 = 0_i64;
            l.v500 = 0_i64;
            l.v507 = ((l.v488 as i64) as i128);
            l.v508 = l.v496;
            l.v509 = l.v499;
            return Some(if (l.v500 != 0_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(128);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v501 = (l.v496.wrapping_add(4294967295_i64));
            l.v502 = (0_i64 as u64);
            l.v503 = 0_i64;
            l.v1 = l.a1;
            l.v504 = (0_i64 as i128);
            l.v493 = ((l.v504 as i64) as i128);
            l.v494 = (0_i64 as i128);
            l.v495 = l.v503;
            return Some(230);
        }
        230 => {
            return Some(if ((l.v502 as i64) != 0_i64) { 231 } else { 235 });
        }
        231 => {
            l.v505 = 0_i64;
            l.v506 = 0_i64;
            l.v507 = ((l.v504 as i64) as i128);
            l.v508 = l.v503;
            l.v509 = l.v505;
            return Some(if (l.v506 != 0_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(128);
        }
        233 => {
            return Some(234);
        }
        234 => {
            l.v501 = (l.v503.wrapping_add(4294967295_i64));
            l.v502 = (0_i64 as u64);
            l.v503 = 0_i64;
            l.v1 = l.a1;
            l.v504 = (0_i64 as i128);
            l.v493 = ((l.v504 as i64) as i128);
            l.v494 = (0_i64 as i128);
            l.v495 = l.v503;
            return Some(230);
        }
        235 => {
            return Some(236);
        }
        236 => {
            l.v510 = (0_i64 as i128);
            l.v317 = ((l.v461 as i64) as i128);
            l.v411 = l.v495;
            return Some(237);
        }
        237 => {
            return Some(if (0_i64 == 0_i64) { 238 } else { 250 });
        }
        238 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v511 = (l.v487.wrapping_add(16_i64));
            l.v487 = l.v511;
            l.v488 = ((l.v493 as i64) as i128);
            l.v489 = 0_i64;
            l.v490 = (0_i64 as i128);
            l.v491 = (0_i64 as i128);
            l.v492 = (0_i64 as i32);
            l.v493 = ((l.v488 as i64) as i128);
            l.v494 = ((l.v490 as i64) as i128);
            l.v495 = 0_i64;
            return Some(if ((l.v492 as i64) != 0_i64) { 239 } else { 249 });
        }
        239 => {
            l.v496 = (l.v492 as i64);
            l.v497 = 0_i64;
            l.v498 = 0_i64;
            l.v499 = 0_i64;
            l.v500 = 0_i64;
            l.v507 = ((l.v488 as i64) as i128);
            l.v508 = l.v496;
            l.v509 = l.v499;
            return Some(if (l.v500 != 0_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part6(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(128);
        }
        241 => {
            return Some(242);
        }
        242 => {
            l.v501 = (l.v496.wrapping_add(4294967295_i64));
            l.v502 = (0_i64 as u64);
            l.v503 = 0_i64;
            l.v1 = l.a1;
            l.v504 = (0_i64 as i128);
            l.v493 = ((l.v504 as i64) as i128);
            l.v494 = (0_i64 as i128);
            l.v495 = l.v503;
            return Some(243);
        }
        243 => {
            return Some(if ((l.v502 as i64) != 0_i64) { 244 } else { 248 });
        }
        244 => {
            l.v505 = 0_i64;
            l.v506 = 0_i64;
            l.v507 = ((l.v504 as i64) as i128);
            l.v508 = l.v503;
            l.v509 = l.v505;
            return Some(if (l.v506 != 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(128);
        }
        246 => {
            return Some(247);
        }
        247 => {
            l.v501 = (l.v503.wrapping_add(4294967295_i64));
            l.v502 = (0_i64 as u64);
            l.v503 = 0_i64;
            l.v1 = l.a1;
            l.v504 = (0_i64 as i128);
            l.v493 = ((l.v504 as i64) as i128);
            l.v494 = (0_i64 as i128);
            l.v495 = l.v503;
            return Some(243);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v510 = (0_i64 as i128);
            l.v317 = ((l.v461 as i64) as i128);
            l.v411 = l.v495;
            return Some(237);
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(123);
        }
        252 => {
            return Some(145);
        }
        253 => {
            return Some(254);
        }
        254 => {
            // free(v578);
            l.v528 = ((l.v321 as i64) as i8);
            l.v530 = ((l.v323 as i64) as i8);
            l.v532 = ((l.v318 as i64) as i128);
            l.v537 = l.v349;
            l.v539 = l.v411;
            return Some(134);
        }
        255 => {
            return Some(256);
        }
        256 => {
            l.v582 = l.v581;
            l.v584 = ((l.v583 as i64) as i8);
            l.v586 = (l.v585.wrapping_add(8_i64));
            l.v587 = ((l.v584 as i64) as i8);
            l.v588 = l.v582;
            l.v590 = l.v589;
            l.v591 = l.v586;
            return Some(if (l.v586 == l.v592) { 257 } else { 259 });
        }
        257 => {
            return Some(360);
        }
        258 => {
            return Some(259);
        }
        259 => {
            return Some(330);
        }
        260 => {
            return Some(261);
        }
        261 => {
            l.v607 = l.v604;
            l.v608 = l.v607;
            l.v609 = (0_i64 as i32);
            l.v610 = 2_i64;
            return Some(match (l.v603 as i64) {
                _ => 271, /* unrecovered default arm at 0xcc23d0 */
            });
        }
        262 => {
            return Some(272);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v608 = l.v607;
            l.v609 = (0_i64 as i32);
            l.v610 = 3_i64;
            return Some(272);
        }
        265 => {
            return Some(266);
        }
        266 => {
            l.v608 = l.v607;
            l.v609 = (0_i64 as i32);
            l.v610 = l.v600;
            return Some(if ((l.v603 as i64) == 6_i64) { 267 } else { 268 });
        }
        267 => {
            l.v612 = 0_i64;
            l.v1 = l.v612;
            l.v608 = l.v612;
            l.v609 = (0_i64 as i32);
            l.v610 = l.v611;
            return Some(268);
        }
        268 => {
            return Some(272);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v613 = ((l.v609 as i64) as i32);
            l.v614 = l.v608;
            l.v615 = (l.v595 as i64);
            l.v616 = l.v614;
            return Some(if (l.v9 == l.v615) { 273 } else { 274 });
        }
        273 => {
            // function_1ba550(&v9, v614, (int64_t)v598, v603, v615, v600, v613, v615);
            l.v617 = 0_i64;
            l.v1 = l.v617;
            l.v616 = l.v617;
            return Some(274);
        }
        274 => {
            l.v618 = 0_i64;
            // *(int32_t *)(v618 + 4) = v596;
            // *(int32_t *)(v618 + 8) = v598;
            // *(int32_t *)(v618 + 12) = 0x10000 * (int32_t)v616 + v613 | (int32_t)v610;
            l.v619 = (l.v615.wrapping_add(1_i64));
            l.v583 = (l.v619 as i8);
            l.v581 = 4_i64;
            l.v589 = l.v619;
            return Some(256);
        }
        275 => {
            return Some(276);
        }
        276 => {
            // field: SceneNode::first_child (i32 @ +372)
            l.v620 = (0_i64 as u32);
            l.v621 = l.v102;
            l.v622 = ((l.v106 as i64) as i8);
            l.v623 = l.v82;
            l.v624 = l.v112;
            l.v625 = 4294967295_i64;
            l.v626 = l.v38;
            l.v627 = l.v102;
            l.v628 = ((l.v106 as i64) as i8);
            l.v629 = l.v94;
            l.v630 = l.v82;
            l.v631 = (l.v620 as i64);
            l.v632 = l.v38;
            return Some(if ((l.v620 as i64) == -1_i64) { 277 } else { 279 });
        }
        277 => {
            return Some(282);
        }
        278 => {
            return Some(281);
        }
        279 => {
            return Some(291);
        }
        _ => None,
    }
}

// split-helper 8/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part7(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v633 = l.v626;
            l.v634 = l.v623;
            l.v635 = ((l.v622 as i64) as i8);
            l.v636 = l.v621;
            l.v101 = l.v636;
            l.v104 = ((l.v635 as i64) as i8);
            l.v80 = l.v634;
            l.v77 = l.v624;
            l.v66 = l.v113;
            l.v28 = l.v625;
            l.v37 = l.v633;
            return Some(if (l.v624 == 0_i64) { 283 } else { 289 });
        }
        283 => {
            return Some(if (l.v634 == 0_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(598);
        }
        285 => {
            return Some(288);
        }
        286 => {
            // free(mem);
            return Some(598);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(25);
        }
        290 => {
            return Some(291);
        }
        291 => {
            l.v637 = l.v630;
            return Some(if (l.v112 == l.v630) { 292 } else { 293 });
        }
        292 => {
            // function_178920(&v100);
            l.v637 = l.v100;
            return Some(293);
        }
        293 => {
            // *(int32_t *)(4 * v112 + v107) = (int32_t)v631;
            l.v84 = l.v629;
            l.v95 = l.v631;
            l.v65 = l.v113;
            l.v30 = l.v631;
            l.v32 = l.v632;
            l.v46 = l.v121;
            return Some(if (l.v121 <= l.v631) { 294 } else { 296 });
        }
        294 => {
            return Some(8);
        }
        295 => {
            return Some(296);
        }
        296 => {
            l.v638 = (l.v112.wrapping_add(1_i64));
            // field: SceneNode::next_sibling (i32 @ +380)
            l.v639 = (0_i64 as u32);
            l.v640 = (l.v639 as i64);
            l.v621 = l.v627;
            l.v622 = ((l.v628 as i64) as i8);
            l.v623 = l.v637;
            l.v624 = l.v638;
            l.v625 = l.v640;
            l.v626 = l.v632;
            l.v641 = l.v637;
            l.v642 = l.v638;
            l.v643 = l.v640;
            return Some(297);
        }
        297 => {
            return Some(if ((l.v639 as i64) != -1_i64) { 298 } else { 304 });
        }
        298 => {
            l.v637 = l.v641;
            return Some(if (l.v642 == l.v641) { 299 } else { 300 });
        }
        299 => {
            // function_178920(&v100);
            l.v637 = l.v100;
            return Some(300);
        }
        300 => {
            // *(int32_t *)(4 * v642 + v107) = (int32_t)v643;
            l.v84 = l.v629;
            l.v95 = l.v643;
            l.v65 = l.v113;
            l.v30 = l.v643;
            l.v32 = l.v632;
            l.v46 = l.v121;
            return Some(if (l.v121 <= l.v643) { 301 } else { 303 });
        }
        301 => {
            return Some(8);
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v638 = (l.v642.wrapping_add(1_i64));
            // field: SceneNode::next_sibling (i32 @ +380)
            l.v639 = (0_i64 as u32);
            l.v640 = (l.v639 as i64);
            l.v621 = l.v627;
            l.v622 = ((l.v628 as i64) as i8);
            l.v623 = l.v637;
            l.v624 = l.v638;
            l.v625 = l.v640;
            l.v626 = l.v632;
            l.v641 = l.v637;
            l.v642 = l.v638;
            l.v643 = l.v640;
            return Some(297);
        }
        304 => {
            return Some(282);
        }
        305 => {
            return Some(306);
        }
        306 => {
            l.v644 = (l.v102.wrapping_add(1_i64));
            // field: SceneNode::first_child (i32 @ +372)
            l.v645 = (0_i64 as u32);
            l.v646 = (l.v645 as i64);
            l.v621 = l.v644;
            l.v622 = ((l.v105 as i64) as i8);
            l.v623 = l.v81;
            l.v624 = l.v112;
            l.v625 = l.v646;
            l.v626 = l.v38;
            l.v627 = l.v644;
            l.v628 = ((l.v105 as i64) as i8);
            l.v629 = l.v83;
            l.v630 = l.v81;
            l.v631 = l.v646;
            l.v632 = l.v38;
            return Some(if ((l.v645 as i64) != -1_i64) { 307 } else { 309 });
        }
        307 => {
            return Some(291);
        }
        308 => {
            return Some(311);
        }
        309 => {
            return Some(282);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(312);
        }
        312 => {
            l.v647 = l.v78;
            l.v76 = (2_i64 as i32);
            l.v99 = 0_i64;
            l.v79 = l.v647;
            return Some(match (l.v118 as i64) {
                _ => 322, /* unrecovered default arm at 0xcc23d0 */
            });
        }
        313 => {
            return Some(323);
        }
        314 => {
            return Some(315);
        }
        315 => {
            l.v76 = (3_i64 as i32);
            l.v99 = 0_i64;
            l.v79 = l.v647;
            return Some(323);
        }
        316 => {
            return Some(317);
        }
        317 => {
            l.v76 = (0_i64 as i32);
            l.v99 = 0_i64;
            l.v79 = l.v647;
            return Some(if ((l.v118 as i64) == 6_i64) { 318 } else { 319 });
        }
        318 => {
            l.v76 = (9_i64 as i32);
            l.v99 = 0_i64;
            l.v79 = 0_i64;
            return Some(319);
        }
        319 => {
            return Some(323);
        }
        _ => None,
    }
}

// split-helper 9/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part8(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(323);
        }
        323 => {
            l.v648 = l.v99;
            l.v649 = (l.v105 as i64);
            l.v650 = l.v648;
            return Some(if (l.v9 == l.v649) { 324 } else { 325 });
        }
        324 => {
            l.v651 = 0_i64;
            // function_1ba550(&v9, v116, v648, v118, a1, v113, (int32_t)v651, (int64_t)&g849);
            l.v650 = 0_i64;
            return Some(325);
        }
        325 => {
            l.v652 = 0_i64;
            // *(int32_t *)(v652 + 4) = v114;
            // *(int32_t *)(v652 + 8) = v115;
            // *(int32_t *)(v652 + 12) = 0x10000 * (int32_t)v79 | v76 | (int32_t)v650;
            l.v106 = (((l.v105 as i64).wrapping_add(1_i64)) as i8);
            l.v94 = 4_i64;
            l.v82 = l.v100;
            return Some(276);
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v653 = l.mem3;
            l.v654 = l.v653;
            l.v600 = 0_i64;
            l.v592 = 0_i64;
            l.v611 = 0_i64;
            l.v587 = ((l.v105 as i64) as i8);
            l.v588 = l.v119;
            l.v590 = l.a1;
            l.v591 = l.v654;
            return Some(328);
        }
        328 => {
            return Some(if true { 329 } else { 359 });
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v585 = l.v591;
            l.v593 = l.v590;
            l.v594 = l.v588;
            l.v595 = ((l.v587 as i64) as i8);
            l.v596 = (0_i64 as u32);
            l.v597 = ((l.v596 as i64) as u64);
            l.v583 = ((l.v595 as i64) as i8);
            l.v581 = l.v594;
            l.v589 = l.v593;
            return Some(if (0_i64 > (l.v597 as i64)) { 331 } else { 356 });
        }
        331 => {
            l.v598 = (0_i64 as u32);
            l.v583 = ((l.v595 as i64) as i8);
            l.v581 = l.v594;
            l.v589 = l.v593;
            return Some(if (0_i64 != (l.v598 as i64)) { 332 } else { 334 });
        }
        332 => {
            return Some(256);
        }
        333 => {
            return Some(355);
        }
        334 => {
            l.v599 = 0_i64;
            l.v1 = l.v599;
            l.v19 = l.v599;
            l.v90 = l.v594;
            l.v61 = l.v593;
            l.v72 = l.v600;
            l.v25 = l.v585;
            l.v40 = (l.v597 as i64);
            l.v54 = l.v121;
            return Some(if (l.v599 <= (l.v597 as i64)) { 335 } else { 337 });
        }
        335 => {
            return Some(367);
        }
        336 => {
            return Some(337);
        }
        337 => {
            l.v601 = 0_i64;
            l.v602 = 0_i64;
            l.v583 = ((l.v595 as i64) as i8);
            l.v581 = l.v601;
            l.v589 = l.v593;
            return Some(if (0_i64 == 2_i64) { 338 } else { 340 });
        }
        338 => {
            return Some(256);
        }
        339 => {
            return Some(354);
        }
        340 => {
            l.v603 = (0_i64 as i8);
            l.v604 = l.v599;
            return Some(if (0_i64 != 2_i64) { 341 } else { 351 });
        }
        341 => {
            l.v605 = (0_i64 as u16);
            l.v604 = l.v599;
            return Some(if ((l.v605 as i64) == 0_i64) { 342 } else { 344 });
        }
        342 => {
            return Some(261);
        }
        343 => {
            return Some(350);
        }
        344 => {
            l.v606 = (l.v605 as i64);
            l.v1 = l.v606;
            l.v604 = l.v606;
            return Some(if ((l.v603 as i64) < 4_i64) { 345 } else { 347 });
        }
        345 => {
            return Some(272);
        }
        346 => {
            return Some(349);
        }
        347 => {
            return Some(261);
        }
        348 => {
            return Some(349);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(353);
        }
        351 => {
            return Some(261);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(355);
        }
        355 => {
            return Some(358);
        }
        356 => {
            return Some(256);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(328);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part9(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            // free(v653);
            l.v655 = 0_i64;
            // field: SceneNode::first_child (i32 @ +372)
            l.v656 = (0_i64 as u32);
            l.v657 = (l.v656 as i64);
            l.v621 = l.v102;
            l.v622 = ((l.v584 as i64) as i8);
            l.v623 = l.v81;
            l.v624 = l.v112;
            l.v625 = l.v657;
            l.v626 = l.v655;
            l.v627 = l.v102;
            l.v628 = ((l.v584 as i64) as i8);
            l.v629 = l.v582;
            l.v630 = l.v81;
            l.v631 = l.v657;
            l.v632 = l.v655;
            return Some(if ((l.v656 as i64) != -1_i64) { 361 } else { 363 });
        }
        361 => {
            return Some(291);
        }
        362 => {
            return Some(365);
        }
        363 => {
            return Some(282);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v1 = l.v14;
            panic!("index out of bounds");
            l.v19 = l.v1;
            l.v90 = l.v15;
            l.v61 = l.v17;
            l.v72 = l.v18;
            l.v25 = l.v658;
            l.v40 = l.v659;
            l.v54 = l.v660;
            return Some(367);
        }
        367 => {
            panic!("index out of bounds");
            l.v20 = l.v1;
            l.v91 = l.v90;
            l.v98 = l.v40;
            l.v62 = l.v61;
            l.v73 = l.v72;
            l.v26 = l.v25;
            l.v41 = l.v40;
            l.v55 = l.v54;
            return Some(368);
        }
        368 => {
            panic!("index out of bounds");
            l.v92 = l.v91;
            l.v63 = l.v62;
            l.v74 = l.v73;
            l.v27 = l.v26;
            l.v42 = l.v41;
            l.v47 = l.v55;
            return Some(370);
        }
        369 => {
            return Some(370);
        }
        370 => {
            panic!("index out of bounds");
            l.v93 = l.v92;
            l.v64 = l.v63;
            l.v75 = l.v74;
            l.v43 = l.v42;
            l.v48 = l.v47;
            return Some(371);
        }
        371 => {
            l.v1 = l.v43;
            panic!("allocation failed");
            l.v566 = l.v1;
            l.v567 = l.v93;
            l.v568 = l.v64;
            l.v569 = l.v75;
            l.v570 = l.v48;
            return Some(372);
        }
        372 => {
            panic!("index out of bounds");
        }
        373 => {
            return Some(374);
        }
        374 => {
            panic!("allocation failed");
            l.v87 = l.v86;
            l.v58 = l.v57;
            l.v69 = l.v68;
            l.v22 = l.v21;
            l.v35 = l.v34;
            l.v51 = l.v50;
            return Some(375);
        }
        375 => {
            panic!("allocation failed");
            l.v88 = l.v87;
            l.v96 = 4_i64;
            l.v59 = l.v58;
            l.v70 = l.v69;
            l.v23 = l.v22;
            l.v36 = l.v35;
            l.v52 = l.v51;
            return Some(376);
        }
        376 => {
            panic!("index out of bounds");
            l.v89 = l.v88;
            l.v97 = l.v96;
            l.v60 = l.v59;
            l.v71 = l.v70;
            l.v24 = l.v23;
            l.v39 = l.v36;
            l.v53 = l.v52;
            return Some(593);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v662 = l.v45;
            l.v663 = l.v103;
            l.v664 = (0_i64 as i32);
            l.v665 = (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { l.v8.wrapping_rem(_d) } }) as u64);
            return Some(if (0_i64 == 0_i64) { 379 } else { 384 });
        }
        379 => {
            l.result = (l.v662.wrapping_add(l.v663));
            return Some(if (l.v9 == 0_i64) { 380 } else { 382 });
        }
        380 => {
            l._ret = l.result;
            return None;
        }
        381 => {
            return Some(382);
        }
        382 => {
            // free((int64_t *)4);
            l._ret = l.result;
            return None;
        }
        383 => {
            return Some(384);
        }
        384 => {
            l.result3 = l.v663;
            return Some(if (l.v662 != 0_i64) { 385 } else { 587 });
        }
        385 => {
            l.v152 = 0_i64;
            return Some(if ((l.v665 as i64) == 0_i64) { 386 } else { 533 });
        }
        386 => {
            l.v295 = (0_i64 as u32);
            l.v666 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v2 as i64).wrapping_rem(_d) } }) as u32);
            l.v172 = (l.v666 as i64);
            l.v667 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v2 as i64).wrapping_rem(_d) } }) as u32);
            l.v166 = (l.v667 as i64);
            l.v169 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v2 as i64).wrapping_rem(_d) } });
            l.v165 = (0_i64 as i8);
            l.v178 = (l.v2 as i64);
            l.v174 = 0_i64;
            l.v296 = (0_i64 as u32);
            l.v668 = (l.v172 ^ 9102791416354202809_i64);
            l.v179 = (((l.v666 as i64).wrapping_sub(3_i64)) as u32);
            l.v669 = 0_i64;
            l.v670 = 0_i64;
            l.v671 = 0_i64;
            l.v672 = 0_i64;
            l.v286 = (l.v161 as i64);
            l.v673 = 0_i64;
            l.v241 = 0_i64;
            l.v674 = (l.v241 ^ l.v174);
            l.v243 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v146 as i64).wrapping_rem(_d) } }) as u64);
            l.v675 = 0_i64;
            l.v245 = (l.v161 as i64);
            l.v182 = 0_i64;
            l.v184 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v146 as i64).wrapping_rem(_d) } }) as u64);
            l.v186 = (l.v161 as i64);
            l.v189 = 0_i64;
            l.v193 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v296 as i64).wrapping_rem(_d) } });
            l.v280 = 0_i64;
            l.v147 = 0_i64;
            l.v313 = 0_i64;
            l.v676 = (0_i64 != 0_i64);
            l.v167 = 0_i64;
            l.v170 = 0_i64;
            l.v677 = l.v663;
            l.v678 = 4_i64;
            return Some(387);
        }
        387 => {
            return Some(if true { 388 } else { 532 });
        }
        388 => {
            l.v149 = l.v677;
            l.v151 = l.v678;
            return Some(389);
        }
        389 => {
            return Some(if true { 390 } else { 526 });
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v153 = l.v151;
            return Some(392);
        }
        392 => {
            return Some(if true { 393 } else { 511 });
        }
        393 => {
            l.v156 = (0_i64 as u32);
            l.result3 = l.v149;
            return Some(if ((l.v156 as i64) == -1_i64) { 394 } else { 396 });
        }
        394 => {
            return Some(588);
        }
        395 => {
            return Some(396);
        }
        396 => {
            l.v150 = (l.v153.wrapping_add(12_i64));
            l.v157 = 0_i64;
            l.v158 = 0_i64;
            return Some(if (0_i64 != 1_i64) { 397 } else { 399 });
        }
        397 => {
            return Some(527);
        }
        398 => {
            return Some(399);
        }
        399 => {
            // function_cbed10((int64_t *)&v159, a1, v157, v158, (int64_t)v156);
            l.v160 = l.v149;
            return Some(if ((l.v161 as i64) == 2_i64) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part10(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        400 => {
            return Some(528);
        }
        401 => {
            return Some(402);
        }
        402 => {
            l.v162 = 0_i64;
            l.v163 = (0_i64 as i8);
            l.v164 = 0_i64;
            l.v168 = 0_i64;
            l.v143 = (0_i64 as i128);
            l.v171 = 0_i64;
            l.v173 = l.v174;
            l.v175 = l.v164;
            l.v176 = l.v168;
            l.v177 = l.v178;
            return Some(if (0_i64 != 0_i64) { 403 } else { 432 });
        }
        403 => {
            return Some(if ((l.v179 as i64) < 10_i64) { 404 } else { 406 });
        }
        404 => {
            l.v180 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        405 => {
            return Some(406);
        }
        406 => {
            l.v181 = 0_i64;
            l.v183 = 0_i64;
            l.v185 = 0_i64;
            l.v187 = 0_i64;
            l.v188 = 0_i64;
            l.v190 = 0_i64;
            l.v191 = 0_i64;
            l.v192 = 0_i64;
            l.v194 = 0_i64;
            l.v195 = 0_i64;
            l.v196 = (0_i64 as i128);
            l.v197 = (l.v194.wrapping_sub(40_i64));
            l.v198 = (0_i64 as i128);
            l.v199 = 0_i64;
            l.v200 = l.v168;
            l.v201 = l.v164;
            l.v202 = ((l.v198 as i64) as i128);
            l.v203 = 0_i64;
            l.v204 = (0_i64 as i128);
            l.v205 = (0_i64 as i128);
            l.v206 = (0_i64 as i32);
            l.v207 = ((l.v202 as i64) as i128);
            l.v208 = ((l.v204 as i64) as i128);
            l.v209 = l.v174;
            l.v210 = l.v201;
            l.v211 = l.v200;
            l.v212 = l.v178;
            return Some(if ((l.v206 as i64) != 0_i64) { 407 } else { 417 });
        }
        407 => {
            // __asm_movdqa_93(v202);
            l.v215 = (0_i64 as i128);
            l.v213 = l.v201;
            l.v214 = (l.v206 as i64);
            l.v216 = (0_i64 as i32);
            l.v217 = 0_i64;
            return Some(if (l.v217 != 0_i64) { 408 } else { 410 });
        }
        408 => {
            return Some(507);
        }
        409 => {
            return Some(410);
        }
        410 => {
            l.v218 = 0_i64;
            l.v219 = (l.v214.wrapping_add(4294967295_i64));
            l.v220 = (0_i64 as u64);
            l.v221 = (0_i64 as i128);
            l.v222 = (0_i64 as i128);
            l.v213 = l.v218;
            return Some(411);
        }
        411 => {
            return Some(if ((l.v220 as i64) != 0_i64) { 412 } else { 416 });
        }
        412 => {
            l.v214 = 0_i64;
            l.v216 = (0_i64 as i32);
            l.v217 = 0_i64;
            return Some(if (l.v217 != 0_i64) { 413 } else { 415 });
        }
        413 => {
            return Some(507);
        }
        414 => {
            return Some(415);
        }
        415 => {
            l.v218 = 0_i64;
            l.v219 = (l.v214.wrapping_add(4294967295_i64));
            l.v220 = (0_i64 as u64);
            l.v221 = (0_i64 as i128);
            l.v222 = (0_i64 as i128);
            l.v213 = l.v218;
            return Some(411);
        }
        416 => {
            l.v207 = ((l.v221 as i64) as i128);
            l.v208 = ((l.v222 as i64) as i128);
            l.v209 = 0_i64;
            l.v210 = l.v218;
            l.v211 = 0_i64;
            l.v212 = 0_i64;
            return Some(417);
        }
        417 => {
            l.v223 = l.v212;
            l.v224 = l.v211;
            l.v225 = l.v210;
            l.v226 = l.v209;
            l.v227 = (0_i64 as i128);
            l.v173 = l.v226;
            l.v175 = l.v225;
            l.v176 = l.v224;
            l.v177 = l.v223;
            return Some(418);
        }
        418 => {
            return Some(if (0_i64 == 0_i64) { 419 } else { 431 });
        }
        419 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v228 = (l.v199.wrapping_add(16_i64));
            l.v199 = l.v228;
            l.v229 = l.v223;
            l.v200 = l.v224;
            l.v201 = l.v225;
            l.v230 = l.v226;
            l.v202 = ((l.v207 as i64) as i128);
            l.v203 = 0_i64;
            l.v204 = (0_i64 as i128);
            l.v205 = (0_i64 as i128);
            l.v206 = (0_i64 as i32);
            l.v207 = ((l.v202 as i64) as i128);
            l.v208 = ((l.v204 as i64) as i128);
            l.v209 = l.v230;
            l.v210 = l.v201;
            l.v211 = l.v200;
            l.v212 = l.v229;
            return Some(if ((l.v206 as i64) != 0_i64) { 420 } else { 430 });
        }
        420 => {
            // __asm_movdqa_93(v202);
            l.v215 = (0_i64 as i128);
            l.v213 = l.v201;
            l.v214 = (l.v206 as i64);
            l.v216 = (0_i64 as i32);
            l.v217 = 0_i64;
            return Some(if (l.v217 != 0_i64) { 421 } else { 423 });
        }
        421 => {
            return Some(507);
        }
        422 => {
            return Some(423);
        }
        423 => {
            l.v218 = 0_i64;
            l.v219 = (l.v214.wrapping_add(4294967295_i64));
            l.v220 = (0_i64 as u64);
            l.v221 = (0_i64 as i128);
            l.v222 = (0_i64 as i128);
            l.v213 = l.v218;
            return Some(424);
        }
        424 => {
            return Some(if ((l.v220 as i64) != 0_i64) { 425 } else { 429 });
        }
        425 => {
            l.v214 = 0_i64;
            l.v216 = (0_i64 as i32);
            l.v217 = 0_i64;
            return Some(if (l.v217 != 0_i64) { 426 } else { 428 });
        }
        426 => {
            return Some(507);
        }
        427 => {
            return Some(428);
        }
        428 => {
            l.v218 = 0_i64;
            l.v219 = (l.v214.wrapping_add(4294967295_i64));
            l.v220 = (0_i64 as u64);
            l.v221 = (0_i64 as i128);
            l.v222 = (0_i64 as i128);
            l.v213 = l.v218;
            return Some(424);
        }
        429 => {
            l.v207 = ((l.v221 as i64) as i128);
            l.v208 = ((l.v222 as i64) as i128);
            l.v209 = 0_i64;
            l.v210 = l.v218;
            l.v211 = 0_i64;
            l.v212 = 0_i64;
            return Some(430);
        }
        430 => {
            l.v223 = l.v212;
            l.v224 = l.v211;
            l.v225 = l.v210;
            l.v226 = l.v209;
            l.v227 = (0_i64 as i128);
            l.v173 = l.v226;
            l.v175 = l.v225;
            l.v176 = l.v224;
            l.v177 = l.v223;
            return Some(418);
        }
        431 => {
            return Some(432);
        }
        432 => {
            l.v231 = (l.v177 as u64);
            l.v232 = l.v176;
            l.v233 = l.v175;
            l.v234 = l.v173;
            l.v235 = l.v234;
            l.v236 = l.v233;
            l.v237 = l.v232;
            return Some(if (0_i64 != 0_i64) { 433 } else { 462 });
        }
        433 => {
            return Some(if ((l.v179 as i64) < 10_i64) { 434 } else { 436 });
        }
        434 => {
            l.v238 = (0_i64 as i32);
            l._ret = 0_i64;
            return None;
        }
        435 => {
            return Some(436);
        }
        436 => {
            l.v239 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v233.wrapping_rem(_d) } });
            l.v240 = 0_i64;
            l.v242 = 0_i64;
            l.v244 = 0_i64;
            l.v246 = 0_i64;
            l.v247 = 0_i64;
            l.v248 = 0_i64;
            l.v249 = 0_i64;
            l.v250 = 0_i64;
            l.v251 = 0_i64;
            l.v252 = 0_i64;
            l.v253 = 0_i64;
            l.v254 = 0_i64;
            l.v255 = 0_i64;
            l.v256 = (0_i64 as i128);
            l.v257 = (l.v254.wrapping_sub(28_i64));
            l.v258 = (0_i64 as i128);
            l.v259 = 0_i64;
            l.v260 = l.v234;
            l.v261 = ((l.v258 as i64) as i128);
            l.v262 = 0_i64;
            l.v263 = (0_i64 as i128);
            l.v264 = (0_i64 as i128);
            l.v265 = (0_i64 as i32);
            l.v266 = ((l.v261 as i64) as i128);
            l.v267 = ((l.v263 as i64) as i128);
            l.v268 = l.v260;
            return Some(if ((l.v265 as i64) != 0_i64) { 437 } else { 447 });
        }
        437 => {
            l.v270 = (0_i64 as i128);
            l.v271 = (0_i64 as i128);
            l.v269 = (l.v265 as i64);
            l.v272 = (0_i64 as i32);
            l.v273 = 0_i64;
            return Some(if (l.v273 != 0_i64) { 438 } else { 440 });
        }
        438 => {
            return Some(507);
        }
        439 => {
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part11(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        440 => {
            l.v274 = (l.v269.wrapping_add(4294967295_i64));
            l.v275 = (0_i64 as u64);
            l.v276 = (0_i64 as i128);
            l.v277 = (0_i64 as i128);
            return Some(441);
        }
        441 => {
            return Some(if ((l.v275 as i64) != 0_i64) { 442 } else { 446 });
        }
        442 => {
            l.v269 = 0_i64;
            l.v272 = (0_i64 as i32);
            l.v273 = 0_i64;
            return Some(if (l.v273 != 0_i64) { 443 } else { 445 });
        }
        443 => {
            return Some(507);
        }
        444 => {
            return Some(445);
        }
        445 => {
            l.v274 = (l.v269.wrapping_add(4294967295_i64));
            l.v275 = (0_i64 as u64);
            l.v276 = (0_i64 as i128);
            l.v277 = (0_i64 as i128);
            return Some(441);
        }
        446 => {
            l.v266 = ((l.v276 as i64) as i128);
            l.v267 = ((l.v277 as i64) as i128);
            l.v268 = 0_i64;
            return Some(447);
        }
        447 => {
            l.v278 = l.v268;
            return Some(448);
        }
        448 => {
            return Some(if (0_i64 == 0_i64) { 449 } else { 461 });
        }
        449 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v279 = (l.v259.wrapping_add(16_i64));
            l.v259 = l.v279;
            l.v260 = l.v278;
            l.v261 = ((l.v266 as i64) as i128);
            l.v262 = 0_i64;
            l.v263 = (0_i64 as i128);
            l.v264 = (0_i64 as i128);
            l.v265 = (0_i64 as i32);
            l.v266 = ((l.v261 as i64) as i128);
            l.v267 = ((l.v263 as i64) as i128);
            l.v268 = l.v260;
            return Some(if ((l.v265 as i64) != 0_i64) { 450 } else { 460 });
        }
        450 => {
            l.v270 = (0_i64 as i128);
            l.v271 = (0_i64 as i128);
            l.v269 = (l.v265 as i64);
            l.v272 = (0_i64 as i32);
            l.v273 = 0_i64;
            return Some(if (l.v273 != 0_i64) { 451 } else { 453 });
        }
        451 => {
            return Some(507);
        }
        452 => {
            return Some(453);
        }
        453 => {
            l.v274 = (l.v269.wrapping_add(4294967295_i64));
            l.v275 = (0_i64 as u64);
            l.v276 = (0_i64 as i128);
            l.v277 = (0_i64 as i128);
            return Some(454);
        }
        454 => {
            return Some(if ((l.v275 as i64) != 0_i64) { 455 } else { 459 });
        }
        455 => {
            l.v269 = 0_i64;
            l.v272 = (0_i64 as i32);
            l.v273 = 0_i64;
            return Some(if (l.v273 != 0_i64) { 456 } else { 458 });
        }
        456 => {
            return Some(507);
        }
        457 => {
            return Some(458);
        }
        458 => {
            l.v274 = (l.v269.wrapping_add(4294967295_i64));
            l.v275 = (0_i64 as u64);
            l.v276 = (0_i64 as i128);
            l.v277 = (0_i64 as i128);
            return Some(454);
        }
        459 => {
            l.v266 = ((l.v276 as i64) as i128);
            l.v267 = ((l.v277 as i64) as i128);
            l.v268 = 0_i64;
            return Some(460);
        }
        460 => {
            l.v278 = l.v268;
            return Some(448);
        }
        461 => {
            l.v235 = l.v278;
            l.v236 = l.v239;
            l.v237 = 0_i64;
            return Some(462);
        }
        462 => {
            l.v155 = 0_i64;
            l.v148 = 0_i64;
            l.v281 = 0_i64;
            l.v154 = (1_i64 != 0_i64);
            return Some(if (l.v148 == 0_i64) { 463 } else { 465 });
        }
        463 => {
            return Some(511);
        }
        464 => {
            return Some(465);
        }
        465 => {
            l.v1 = l.v245;
            l.v282 = (l.v235 as i8);
            l.v283 = ((l.v231 as i64) as i8);
            l.v284 = l.v245;
            l.v285 = l.v286;
            l.v287 = l.v236;
            l.v288 = l.v237;
            l.v289 = 0_i64;
            return Some(466);
        }
        466 => {
            return Some(if true { 467 } else { 506 });
        }
        467 => {
            l.v290 = l.v288;
            l.v291 = l.v287;
            l.v292 = l.v285;
            l.v293 = l.v284;
            l.v294 = (l.v289.wrapping_add(l.v155));
            return Some(if (0_i64 == (l.v2 as i64)) { 468 } else { 502 });
        }
        468 => {
            return Some(if (0_i64 == (l.v161 as i64)) { 469 } else { 501 });
        }
        469 => {
            return Some(if (0_i64 == l.v292) { 470 } else { 500 });
        }
        470 => {
            return Some(if (0_i64 == (l.v282 as i64)) { 471 } else { 499 });
        }
        471 => {
            return Some(if (0_i64 == l.v293) { 472 } else { 498 });
        }
        472 => {
            return Some(if (0_i64 == l.v291) { 473 } else { 497 });
        }
        473 => {
            return Some(if (0_i64 == (l.v146 as i64)) { 474 } else { 496 });
        }
        474 => {
            return Some(if (0_i64 == (l.v161 as i64)) { 475 } else { 495 });
        }
        475 => {
            return Some(if (0_i64 == (l.v159 as i64)) { 476 } else { 494 });
        }
        476 => {
            return Some(if (0_i64 == (l.v295 as i64)) { 477 } else { 493 });
        }
        477 => {
            return Some(if (0_i64 == l.v290) { 478 } else { 492 });
        }
        478 => {
            return Some(if (0_i64 == (l.v283 as i64)) { 479 } else { 491 });
        }
        479 => {
            return Some(if (0_i64 == (l.v296 as i64)) { 480 } else { 490 });
        }
        _ => None,
    }
}

// split-helper 13/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part12(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        480 => {
            l.v297 = 0_i64;
            l.v298 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v293.wrapping_rem(_d) } });
            l.v1 = l.v298;
            l.v299 = l.v298;
            l.v300 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v292.wrapping_rem(_d) } });
            l.v301 = ({ let _d = 256_i64; if _d == 0 { 0_i64 } else { l.v291.wrapping_rem(_d) } });
            l.v302 = 0_i64;
            return Some(if (l.v297 != 0_i64) { 481 } else { 489 });
        }
        481 => {
            l.v303 = (0_i64 as i8);
            l.v299 = l.v298;
            l.v300 = l.v304;
            l.v301 = l.v305;
            l.v302 = l.v306;
            return Some(if ((l.v303 as i64) == (l.v307 as i64)) { 482 } else { 488 });
        }
        482 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v308 = (0_i64 as i8);
            l.v299 = l.v298;
            l.v300 = l.v304;
            l.v301 = l.v305;
            l.v302 = l.v306;
            return Some(if ((l.v308 as i64) == (l.v309 as i64)) { 483 } else { 487 });
        }
        483 => {
            l.v310 = (0_i64 as i8);
            l.v299 = l.v298;
            l.v300 = l.v304;
            l.v301 = l.v305;
            l.v302 = l.v306;
            return Some(if ((l.v310 as i64) == (l.v311 as i64)) { 484 } else { 486 });
        }
        484 => {
            return Some(506);
        }
        485 => {
            return Some(486);
        }
        486 => {
            return Some(487);
        }
        487 => {
            return Some(488);
        }
        488 => {
            return Some(489);
        }
        489 => {
            return Some(490);
        }
        490 => {
            return Some(491);
        }
        491 => {
            return Some(492);
        }
        492 => {
            return Some(493);
        }
        493 => {
            return Some(494);
        }
        494 => {
            return Some(495);
        }
        495 => {
            return Some(496);
        }
        496 => {
            return Some(497);
        }
        497 => {
            return Some(498);
        }
        498 => {
            return Some(499);
        }
        499 => {
            return Some(500);
        }
        500 => {
            return Some(501);
        }
        501 => {
            return Some(502);
        }
        502 => {
            l.v284 = l.v293;
            // v289 += 28;
            l.v285 = l.v292;
            l.v287 = l.v291;
            l.v288 = l.v290;
            l.v154 = (0_i64 != 0_i64);
            return Some(if (l.v281 == l.v289) { 503 } else { 505 });
        }
        503 => {
            return Some(512);
        }
        504 => {
            return Some(505);
        }
        505 => {
            return Some(466);
        }
        506 => {
            return Some(507);
        }
        507 => {
            l.result3 = l.v149;
            l.v153 = l.v150;
            return Some(if (l.v152 == l.v150) { 508 } else { 510 });
        }
        508 => {
            return Some(588);
        }
        509 => {
            return Some(510);
        }
        510 => {
            return Some(392);
        }
        511 => {
            return Some(512);
        }
        512 => {
            l.v312 = ((l.v154 as i64) != 0_i64);
            return Some(if (l.v148 == 0_i64) { 513 } else { 519 });
        }
        513 => {
            // function_1ba900(v313);
            l.v314 = 0_i64;
            l.v315 = l.v314;
            l.v145 = l.v314;
            return Some(if ((l.v312 as i64) != 0_i64) { 514 } else { 516 });
        }
        514 => {
            return Some(116);
        }
        515 => {
            return Some(518);
        }
        516 => {
            return Some(121);
        }
        517 => {
            return Some(518);
        }
        518 => {
            return Some(525);
        }
        519 => {
            l.v315 = l.v155;
            l.v145 = l.v155;
            return Some(if (0_i64 != 0_i64) { 520 } else { 522 });
        }
        _ => None,
    }
}

// split-helper 14/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part13(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        520 => {
            return Some(121);
        }
        521 => {
            return Some(524);
        }
        522 => {
            return Some(116);
        }
        523 => {
            return Some(524);
        }
        524 => {
            return Some(525);
        }
        525 => {
            return Some(389);
        }
        526 => {
            return Some(527);
        }
        527 => {
            l.v160 = (l.v149.wrapping_add(1_i64));
            return Some(528);
        }
        528 => {
            l.v677 = l.v160;
            l.result3 = l.v677;
            l.v678 = l.v150;
            return Some(if (l.v150 == l.v152) { 529 } else { 531 });
        }
        529 => {
            return Some(532);
        }
        530 => {
            return Some(531);
        }
        531 => {
            return Some(387);
        }
        532 => {
            return Some(586);
        }
        533 => {
            l.v459 = (l.a1.wrapping_add(688_i64));
            l.v360 = (l.v161 as i64);
            l.v343 = (0_i64 as u32);
            l.v562 = ((0_i64 | 0_i64) != 0_i64);
            l.v342 = ((l.v161 as i64) as i32);
            l.v679 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { (l.v3 as i64).wrapping_rem(_d) } }) as u32);
            l.v680 = ((l.v679 as i64) ^ 9102791416354202809_i64);
            l.v356 = 0_i64;
            l.v354 = 0_i64;
            l.v681 = 0_i64;
            l.v376 = (l.v161 as i64);
            l.v385 = (l.v161 as i64);
            l.v340 = (l.v161 as i64);
            l.v365 = (l.v161 as i64);
            l.v367 = (l.v161 as i64);
            l.v373 = (l.v161 as i64);
            l.v478 = (l.v343 as i64);
            l.v382 = 0_i64;
            l.v387 = (l.v161 as i64);
            l.v463 = (((l.v679 as i64).wrapping_sub(3_i64)) as u32);
            l.v466 = 0_i64;
            l.v521 = (0_i64 as i16);
            l.v525 = (l.a1.wrapping_add(704_i64));
            l.v345 = (0_i64 != 0_i64);
            l.v346 = 0_i64;
            l.v347 = (0_i64 as i32);
            l.v683 = (({ let _d = 256_i64; if _d == 0 { 0_i64 } else { 0_i64.wrapping_rem(_d) } }) as u32);
            l.v358 = 0_i64;
            l.v357 = 0_i64;
            l.v535 = l.v663;
            l.v536 = 4_i64;
            l.v538 = l.v8;
            l.v540 = l.v44;
            return Some(534);
        }
        534 => {
            return Some(if true { 535 } else { 585 });
        }
        535 => {
            return Some(536);
        }
        536 => {
            l.v541 = l.v540;
            l.v542 = l.v538;
            l.v543 = ((l.v533 as i64) as i128);
            l.v544 = ((l.v531 as i64) as i8);
            l.v545 = ((l.v529 as i64) as i8);
            l.v546 = l.v535;
            l.v547 = l.v536;
            return Some(537);
        }
        537 => {
            return Some(if true { 538 } else { 553 });
        }
        538 => {
            l.v526 = l.v547;
            l.v534 = l.v546;
            l.v548 = (0_i64 as u32);
            l.v551 = ((l.v548 as i64) as i8);
            l.result3 = l.v534;
            return Some(if ((l.v551 as i64) == -1_i64) { 539 } else { 541 });
        }
        539 => {
            return Some(588);
        }
        540 => {
            return Some(541);
        }
        541 => {
            l.v552 = (0_i64 as u32);
            l.v553 = (l.v552 as i64);
            l.v549 = (0_i64 as u32);
            l.v550 = (l.v549 as i64);
            return Some(if (0_i64 != 1_i64) { 542 } else { 543 });
        }
        542 => {
            l.v554 = (l.v534.wrapping_add(1_i64));
            return Some(549);
        }
        543 => {
            l.v554 = l.v534;
            return Some(if ((l.v551 as i64) < 13_i64) { 544 } else { 548 });
        }
        544 => {
            l.v100 = (l.v552 as i64);
            l.v555 = 0_i64;
            l.v554 = l.v534;
            return Some(if (l.v555 == 0_i64) { 545 } else { 547 });
        }
        545 => {
            return Some(553);
        }
        546 => {
            return Some(547);
        }
        547 => {
            return Some(548);
        }
        548 => {
            return Some(549);
        }
        549 => {
            l.v546 = l.v554;
            l.v547 = (l.v526.wrapping_add(12_i64));
            l.result3 = l.v546;
            return Some(if (l.v547 == l.v152) { 550 } else { 552 });
        }
        550 => {
            return Some(588);
        }
        551 => {
            return Some(552);
        }
        552 => {
            return Some(537);
        }
        553 => {
            l.v556 = (l.v548 as i64);
            // function_cbed10((int64_t *)&v333, a1, v553, v550, v556);
            l.v528 = ((l.v545 as i64) as i8);
            l.v530 = ((l.v544 as i64) as i8);
            l.v532 = ((l.v543 as i64) as i128);
            l.v537 = l.v542;
            l.v539 = l.v541;
            return Some(if ((l.v161 as i64) == 2_i64) { 554 } else { 556 });
        }
        554 => {
            return Some(134);
        }
        555 => {
            return Some(584);
        }
        556 => {
            l.v557 = (0_i64 as i128);
            l.v558 = 0_i64;
            // __asm_movaps_92(v557);
            l.v560 = 0_i64;
            l.v561 = 0_i64;
            l.v563 = l.v561;
            return Some(if ((l.v562 as i64) != 0_i64) { 557 } else { 559 });
        }
        557 => {
            return Some(139);
        }
        558 => {
            return Some(583);
        }
        559 => {
            l.v563 = l.v561;
            return Some(if (0_i64 > l.v553) { 560 } else { 580 });
        }
        _ => None,
    }
}

// split-helper 15/15 | addr=0xcc23d0 | source=crates/kr-render/src/scene.rs:345 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cc23d0_part14(l: &mut LocalsCC23D0, pc: usize) -> Option<usize> {
    match pc {
        560 => {
            l.v564 = 0_i64;
            l.v563 = l.v561;
            return Some(if (0_i64 != (l.v549 as i64)) { 561 } else { 563 });
        }
        561 => {
            return Some(139);
        }
        562 => {
            return Some(579);
        }
        563 => {
            l.v565 = 0_i64;
            l.v1 = l.v565;
            l.v566 = l.v565;
            l.v567 = l.v561;
            l.v568 = l.v556;
            l.v569 = l.v542;
            l.v570 = l.v553;
            return Some(if (l.v565 <= l.v553) { 564 } else { 566 });
        }
        564 => {
            return Some(372);
        }
        565 => {
            return Some(566);
        }
        566 => {
            l.v571 = 0_i64;
            l.v572 = 0_i64;
            l.v563 = l.v571;
            return Some(if (0_i64 == 2_i64) { 567 } else { 569 });
        }
        567 => {
            return Some(139);
        }
        568 => {
            return Some(578);
        }
        569 => {
            l.v563 = l.v571;
            return Some(if (0_i64 == 0_i64) { 570 } else { 575 });
        }
        570 => {
            l.mem4 = vec![0u8; (2_i64 as usize).min(65536)];
            l.v15 = l.v571;
            l.v17 = l.v556;
            l.v18 = l.v542;
            l.v573 = l.v556;
            l.v574 = l.v541;
            l.v575 = l.v553;
            return Some(if l.mem4.is_empty() { 571 } else { 573 });
        }
        571 => {
            return Some(594);
        }
        572 => {
            return Some(573);
        }
        573 => {
            // *(int16_t *)mem4 = 1;
            l.v576 = (l.mem4.len() as i64);
            l.v577 = 2_i64;
            return Some(144);
        }
        574 => {
            return Some(577);
        }
        575 => {
            return Some(139);
        }
        576 => {
            return Some(577);
        }
        577 => {
            return Some(578);
        }
        578 => {
            return Some(579);
        }
        579 => {
            return Some(582);
        }
        580 => {
            return Some(139);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(583);
        }
        583 => {
            return Some(584);
        }
        584 => {
            return Some(534);
        }
        585 => {
            return Some(586);
        }
        586 => {
            return Some(587);
        }
        587 => {
            return Some(588);
        }
        588 => {
            return Some(if (l.v9 == 0_i64) { 589 } else { 591 });
        }
        589 => {
            l.result2 = l.v684;
            l._ret = l.result2;
            return None;
        }
        590 => {
            return Some(591);
        }
        591 => {
            // free((int64_t *)4);
            l._ret = l.result3;
            return None;
        }
        592 => {
            return Some(593);
        }
        593 => {
            panic!("index out of bounds");
            l.v15 = l.v89;
            l.v17 = l.v60;
            l.v18 = l.v71;
            l.v573 = l.v24;
            l.v574 = l.v39;
            l.v575 = l.v53;
            return Some(594);
        }
        594 => {
            panic!("allocation failed");
            l.v16 = 1_i64;
            l.v658 = l.v573;
            l.v659 = l.v574;
            l.v660 = l.v575;
            return Some(366);
        }
        595 => {
            return Some(596);
        }
        596 => {
            // *(char *)v518 = v524;
            // field: Material::emissive ([f32; 4] @ +16) | *(char *)(v514 + 16) = v524;
            l.v661 = (l.v1.wrapping_add(712_i64));
            // *v661 = *v661 - 1;
            l.v317 = ((l.v461 as i64) as i128);
            l.v411 = l.v508;
            return Some(123);
        }
        597 => {
            return Some(598);
        }
        598 => {
            l.v103 = l.v636;
            l.v44 = l.v633;
            l.v45 = (l.v635 as i64);
            return Some(378);
        }
        599 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xcc23d0 | size=8075B | source=crates/kr-render/src/scene.rs:345
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cc23d0(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i8, a8: i16) -> i64 {
    let mut l = LocalsCC23D0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        mem: 0_i64,
        mem2: Vec::new(),
        mem3: 0_i64,
        mem4: Vec::new(),
        mem5: Vec::new(),
        result: 0_i64,
        result2: 0_i64,
        result3: 0_i64,
        size: 0_i32,
        v1: 0_i64,
        v10: 0_u32,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i8,
        v105: 0_i8,
        v106: 0_i8,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i8,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_u32,
        v115: 0_i32,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i8,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_u32,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_u32,
        v129: 0_i64,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i32,
        v133: 0_u64,
        v134: 0_i64,
        v135: 0_u16,
        v136: 0_i64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i128,
        v144: 0_i128,
        v145: 0_i64,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: false,
        v155: 0_i64,
        v156: 0_u32,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i8,
        v162: 0_i64,
        v163: 0_i8,
        v164: 0_i64,
        v165: 0_i8,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_u32,
        v18: 0_i64,
        v180: 0_i32,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_u64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v191: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i128,
        v197: 0_i64,
        v198: 0_i128,
        v199: 0_i64,
        v2: 0_i32,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i128,
        v203: 0_i64,
        v204: 0_i128,
        v205: 0_i128,
        v206: 0_i32,
        v207: 0_i128,
        v208: 0_i128,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i128,
        v216: 0_i32,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_u64,
        v221: 0_i128,
        v222: 0_i128,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i128,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_u64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i32,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_u64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i128,
        v257: 0_i64,
        v258: 0_i128,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i128,
        v262: 0_i64,
        v263: 0_i128,
        v264: 0_i128,
        v265: 0_i32,
        v266: 0_i128,
        v267: 0_i128,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i128,
        v271: 0_i128,
        v272: 0_i32,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_u64,
        v276: 0_i128,
        v277: 0_i128,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i8,
        v283: 0_i8,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_u32,
        v296: 0_u32,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v3: 0_u32,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v303: 0_i8,
        v304: 0_i64,
        v305: 0_i64,
        v306: 0_i64,
        v307: 0_i8,
        v308: 0_i8,
        v309: 0_i8,
        v31: 0_i64,
        v310: 0_i8,
        v311: 0_i8,
        v312: false,
        v313: 0_i64,
        v314: 0_i64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i128,
        v318: 0_i128,
        v319: 0_i64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i8,
        v322: 0_i8,
        v323: 0_i8,
        v324: 0_i8,
        v325: 0_i128,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i128,
        v329: 0_i8,
        v33: 0_i64,
        v330: 0_i8,
        v331: 0_i8,
        v332: 0_i128,
        v333: 0_i32,
        v334: 0_u64,
        v335: 0_i128,
        v336: 0_i128,
        v337: 0_i8,
        v338: 0_i8,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i32,
        v342: 0_i32,
        v343: 0_u32,
        v344: 0_u32,
        v345: false,
        v346: 0_i64,
        v347: 0_i32,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_u64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i128,
        v391: 0_i64,
        v392: 0_i128,
        v393: 0_i64,
        v394: 0_i128,
        v395: 0_i64,
        v396: 0_i128,
        v397: 0_i128,
        v398: 0_i32,
        v399: 0_i128,
        v4: 0_i64,
        v40: 0_i64,
        v400: 0_i128,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i128,
        v404: 0_i128,
        v405: 0_i32,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_u64,
        v409: 0_i128,
        v41: 0_i64,
        v410: 0_i128,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_i64,
        v426: 0_i64,
        v427: 0_i64,
        v428: 0_i64,
        v429: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i128,
        v436: 0_i64,
        v437: 0_i128,
        v438: 0_i64,
        v439: 0_i128,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i128,
        v442: 0_i128,
        v443: 0_i32,
        v444: 0_i128,
        v445: 0_i128,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i128,
        v449: 0_i128,
        v45: 0_i64,
        v450: 0_i32,
        v451: 0_i64,
        v452: 0_i64,
        v453: 0_u64,
        v454: 0_i64,
        v455: 0_i128,
        v456: 0_i64,
        v457: 0_i128,
        v458: 0_i128,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i128,
        v461: 0_i128,
        v462: 0_i64,
        v463: 0_u32,
        v464: 0_i32,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i128,
        v485: 0_i64,
        v486: 0_i128,
        v487: 0_i64,
        v488: 0_i128,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i128,
        v491: 0_i128,
        v492: 0_i32,
        v493: 0_i128,
        v494: 0_i128,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i8,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_u64,
        v503: 0_i64,
        v504: 0_i128,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i128,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_i64,
        v510: 0_i128,
        v511: 0_i64,
        v512: 0_i128,
        v513: 0_i64,
        v514: 0_i64,
        v515: 0_i128,
        v516: 0_i128,
        v517: 0_i32,
        v518: 0_i64,
        v519: 0_i32,
        v52: 0_i64,
        v520: 0_i16,
        v521: 0_i16,
        v522: 0_i16,
        v523: 0_i32,
        v524: 0_i8,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i8,
        v529: 0_i8,
        v53: 0_i64,
        v530: 0_i8,
        v531: 0_i8,
        v532: 0_i128,
        v533: 0_i128,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i128,
        v544: 0_i8,
        v545: 0_i8,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_u32,
        v549: 0_u32,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i8,
        v552: 0_u32,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i128,
        v558: 0_i64,
        v559: 0_i64,
        v56: 0_i64,
        v560: 0_i64,
        v561: 0_i64,
        v562: false,
        v563: 0_i64,
        v564: 0_i64,
        v565: 0_i64,
        v566: 0_i64,
        v567: 0_i64,
        v568: 0_i64,
        v569: 0_i64,
        v57: 0_i64,
        v570: 0_i64,
        v571: 0_i64,
        v572: 0_i64,
        v573: 0_i64,
        v574: 0_i64,
        v575: 0_i64,
        v576: 0_i64,
        v577: 0_i64,
        v578: 0_i64,
        v579: 0_i64,
        v58: 0_i64,
        v580: 0_u32,
        v581: 0_i64,
        v582: 0_i64,
        v583: 0_i8,
        v584: 0_i8,
        v585: 0_i64,
        v586: 0_i64,
        v587: 0_i8,
        v588: 0_i64,
        v589: 0_i64,
        v59: 0_i64,
        v590: 0_i64,
        v591: 0_i64,
        v592: 0_i64,
        v593: 0_i64,
        v594: 0_i64,
        v595: 0_i8,
        v596: 0_u32,
        v597: 0_u64,
        v598: 0_u32,
        v599: 0_i64,
        v60: 0_i64,
        v600: 0_i64,
        v601: 0_i64,
        v602: 0_i64,
        v603: 0_i8,
        v604: 0_i64,
        v605: 0_u16,
        v606: 0_i64,
        v607: 0_i64,
        v608: 0_i64,
        v609: 0_i32,
        v61: 0_i64,
        v610: 0_i64,
        v611: 0_i64,
        v612: 0_i64,
        v613: 0_i32,
        v614: 0_i64,
        v615: 0_i64,
        v616: 0_i64,
        v617: 0_i64,
        v618: 0_i64,
        v619: 0_i64,
        v62: 0_i64,
        v620: 0_u32,
        v621: 0_i64,
        v622: 0_i8,
        v623: 0_i64,
        v624: 0_i64,
        v625: 0_i64,
        v626: 0_i64,
        v627: 0_i64,
        v628: 0_i8,
        v629: 0_i64,
        v63: 0_i64,
        v630: 0_i64,
        v631: 0_i64,
        v632: 0_i64,
        v633: 0_i64,
        v634: 0_i64,
        v635: 0_i8,
        v636: 0_i64,
        v637: 0_i64,
        v638: 0_i64,
        v639: 0_u32,
        v64: 0_i64,
        v640: 0_i64,
        v641: 0_i64,
        v642: 0_i64,
        v643: 0_i64,
        v644: 0_i64,
        v645: 0_u32,
        v646: 0_i64,
        v647: 0_i64,
        v648: 0_i64,
        v649: 0_i64,
        v65: 0_i64,
        v650: 0_i64,
        v651: 0_i64,
        v652: 0_i64,
        v653: 0_i64,
        v654: 0_i64,
        v655: 0_i64,
        v656: 0_u32,
        v657: 0_i64,
        v658: 0_i64,
        v659: 0_i64,
        v66: 0_i64,
        v660: 0_i64,
        v661: 0_i64,
        v662: 0_i64,
        v663: 0_i64,
        v664: 0_i32,
        v665: 0_u64,
        v666: 0_u32,
        v667: 0_u32,
        v668: 0_i64,
        v669: 0_i64,
        v67: 0_i64,
        v670: 0_i64,
        v671: 0_i64,
        v672: 0_i64,
        v673: 0_i64,
        v674: 0_i64,
        v675: 0_i64,
        v676: false,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0_u32,
        v68: 0_i64,
        v680: 0_i64,
        v681: 0_i64,
        v682: 0_i64,
        v683: 0_u32,
        v684: 0_i64,
        v69: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i32,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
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
        v97: 0_i64,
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
            0 => sub_cc23d0_part0(&mut l, _pc),
            1 => sub_cc23d0_part1(&mut l, _pc),
            2 => sub_cc23d0_part2(&mut l, _pc),
            3 => sub_cc23d0_part3(&mut l, _pc),
            4 => sub_cc23d0_part4(&mut l, _pc),
            5 => sub_cc23d0_part5(&mut l, _pc),
            6 => sub_cc23d0_part6(&mut l, _pc),
            7 => sub_cc23d0_part7(&mut l, _pc),
            8 => sub_cc23d0_part8(&mut l, _pc),
            9 => sub_cc23d0_part9(&mut l, _pc),
            10 => sub_cc23d0_part10(&mut l, _pc),
            11 => sub_cc23d0_part11(&mut l, _pc),
            12 => sub_cc23d0_part12(&mut l, _pc),
            13 => sub_cc23d0_part13(&mut l, _pc),
            14 => sub_cc23d0_part14(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-exact | addr=0xc540d0 | size=5036B | source=crates/kr-render/src/scene.rs:349 | panic_locs=12
pub fn sub_c540d0() {
    todo!()
}

// evidence=native-exact | addr=0xc7cc60 | size=783B | source=crates/kr-render/src/scene.rs:407 | panic_locs=1
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:407 | confidence=high
pub fn sub_c7cc60() {
    todo!()
}

// evidence=retdec-exact | addr=0xc0f240 | size=381B | source=crates/kr-render/src/scene.rs:413
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:413 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c0f240(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: i64 = 0_i64;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: u64 = 0_u64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v1 = (a2.wrapping_add(88_i64));
    v2 = 0_i64;
    if (v2 == 0_i64) {
        v4 = (a2.wrapping_add(40_i64));
        v5 = 0_i64;
        // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
        v6 = (a2.wrapping_add(24_i64));
        if (v5 == 0_i64) {
            // function_1ba400(v6);
        }
        // memcpy: memcpy((int64_t *)(*(int64_t *)(a2 + 32) + 432 * v5), (int64_t *)a3, 432);
        v7 = (v5.wrapping_add(1_i64));
        // *v4 = v7;
        // field: Material::specular ([f32; 4] @ +64)
        v8 = (a2.wrapping_add(64_i64));
        v9 = 0_i64;
        // field: SceneSlot::generations (Vec<u32> @ +48)
        v10 = (a2.wrapping_add(48_i64));
        v11 = v7;
        if (v9 == 0_i64) {
            // function_178920(v10);
            v11 = 0_i64;
        }
        // *(int32_t *)(*(int64_t *)(a2 + 56) + 4 * v9) = 0;
        // *v8 = v9 + 1;
        v3 = 0_i64;
        result = 0_i64;
    } else {
        // *v1 = v2 - 1;
        v12 = (0_i64 as u64);
        // field: Material::pbr ([f32; 4] @ +80)
        v13 = 0_i64;
        v14 = (0_i64 as u64);
        if ((v12 as i64) <= (v14 as i64)) {
            panic!("index out of bounds");
            panic!("index out of bounds");
        }
        v16 = 0_i64;
        // field: Material::uv0 ([f32; 4] @ +32)
        v17 = 0_i64;
        // field: Material::grad0 ([f32; 4] @ +128)
        v18 = 0_i64;
        if (v18 != 0_i64) {
            if (0_i64 != 0_i64) {
                // free((int64_t *)v18);
            }
        }
        // field: CFrag::base ([f32; 3] @ +208) | function_bba460(v17 + 208);
        // field: Material::grad2 ([f32; 4] @ +160)
        v19 = 0_i64;
        if (v19 != 0_i64) {
            if (0_i64 != 0_i64) {
                // free((int64_t *)v19);
            }
        }
        // function_bba330(*(int64_t *)(v17 + 200));
        if (0_i64 != 0_i64) {
            // free((int64_t *)*(int64_t *)(v17 + 304));
        }
        // memcpy: memcpy((int64_t *)v17, (int64_t *)a3, 432);
        // field: Material::specular ([f32; 4] @ +64)
        v20 = (0_i64 as u64);
        if ((v20 as i64) <= (v14 as i64)) {
            panic!("index out of bounds");
        }
        v3 = (v14 as i64);
        result = 0_i64;
    }
    // *(int32_t *)a1 = (int32_t)v3;
    // *(int32_t *)(a1 + 4) = (int32_t)result;
    // field: Frame::fog ([f32; 4] @ +288) | *(int16_t *)(a1 + 8) = *(int16_t *)(a2 + 288);
    return result;
    0_i64
}

// evidence=ida-playable | addr=0x7113d0 | size=362B | source=crates/kr-render/src/scene.rs:442
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_7113d0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i32 = 0_i32;
    let mut v13: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: u64 = 0_u64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v20: i32 = 0_i32;
    let mut v21: i64 = 0_i64;
    let mut v22: i16 = 0_i16;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bba200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bc5da0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (a2 != 0_i64) {
        v7 = (12_i64.wrapping_mul(a2));
        // field: RenderSceneState::active_scene_id (u32 @ +11380)
        v8 = ((a3.wrapping_add(11380_i64)) as u64);
        v9 = 0_i64;
        // field: RenderSceneState::active_scene_valid (u32 @ +11376)
        if ((a3.wrapping_add(11376_i64)) == 0_i64) {
            v8 = (0_i64 as u64);
        }
        v10 = ((a3.wrapping_add(11264_i64)) as u64);
        v11 = ((a3.wrapping_add(11256_i64)).wrapping_add((296_i64.wrapping_mul((v8 as i64)))));
        loop {
            if ((v10 as i64) <= (v8 as i64)) {
                let _ = sub_172658(&[(v8 as i64), (v10 as i64), 0_i64]);
            }
            if (v11 == -1_i64) {
                break;
            }
            a4 = (a1.wrapping_add(v9));
            v19 = a4;
            result = (a1.wrapping_add((v9.wrapping_add(8_i64))));
            v20 = ((a1.wrapping_add((v9.wrapping_add(8_i64)))) as i32);
            v15 = a4;
            // field: Material::specular ([f32; 4] @ +64)
            if ((v11.wrapping_add(64_i64)) > a4) {
                result = (v11.wrapping_add(56_i64));
                if ((result.wrapping_add((4_i64.wrapping_mul(a4)))) == (((v19 as u64) >> 32) as i64)) {
                    if ((v11.wrapping_add(40_i64)) <= a4) {
                        let _ = sub_172658(&[a4, (v11.wrapping_add(40_i64)), 0_i64]);
                    }
                    // field: Material::uv0 ([f32; 4] @ +32)
                    result = (v11.wrapping_add(32_i64));
                    a4 = (432_i64.wrapping_mul(a4));
                    // field: Frame::hemi_ground ([f32; 4] @ +432)
                    if ((result.wrapping_add(((432_i64.wrapping_mul(v15)).wrapping_add(416_i64)))) != 0_i64) {
                        v16 = (sub_bba200(&[v11, v15, (((v19 as u64) >> 32) as i64)]) as f64);
                        if (v11 == -1_i64) {
                            break;
                        }
                        v17 = ((v11.wrapping_add(284_i64)) as u64);
                        // field: Material::specular ([f32; 4] @ +64)
                        v18 = ((v11.wrapping_add(64_i64)) as u64);
                        if ((v18 as i64) <= (v17 as i64)) {
                            let _ = sub_172658(&[(v17 as i64), (v18 as i64), 0_i64]);
                        }
                        v12 = (((v11.wrapping_add(56_i64)).wrapping_add((4_i64.wrapping_mul((v17 as i64))))) as i32);
                        // field: Frame::fog ([f32; 4] @ +288)
                        v13 = (v11.wrapping_add(288_i64));
                        let _ = ((v21.wrapping_add(0_i64)), (v11.wrapping_add(284_i64)));
                        let _ = ((v21.wrapping_add(1_i64)), (v12 as i64));
                        v22 = (v13 as i16);
                        result = sub_bc5da0(&[v11, v21, v19, v13, a5, (v16 as i64)]);
                    }
                }
            }
            v9 = (v9 as i64).wrapping_add(12_i64);
            if (v7 == v9) {
                return result;
            }
        }
        let _ = sub_172730(&[0_i64, 5_i64, 0_i64, a4, a5, a6]);
    }
    return result;
    0_i64
}

// evidence=native-exact | addr=0xc7c3a0 | size=79B | source=crates/kr-render/src/scene.rs:442 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c7c3a0(a1: *mut u64, a2: *const u32) -> u64 {
    use self::panic_oob_scene as sub_172658;

    let base = a1 as *const u8;
    let v3 = *(base.add(284) as *const u32) as u64;
    let v4 = *(base.add(64) as *const u64);
    if v4 <= v3 {
        sub_172658(*(base.add(284) as *const u32) as u64, v4, 0x31BD550);
    }
    let v5 = *((*(base.add(56) as *const *const u8)).add((4 * v3) as usize) as *const u32);
    let v6 = *(base.add(288) as *const i16);
    let mut v8 = [0u32; 2];
    let v9 = v6;
    v8[0] = *(base.add(284) as *const u32);
    v8[1] = v5;
    let mut handle = [0u8; 12];
    *(handle.as_mut_ptr() as *mut u32) = v8[0];
    *(handle.as_mut_ptr().add(4) as *mut u32) = v8[1];
    *(handle.as_mut_ptr().add(8) as *mut i16) = v9;
    sub_bc5da0(a1, handle.as_ptr() as *const u32, a2)
}

// split-locals | addr=0x619610 | source=crates/kr-render/src/scene.rs:470 | blocks=66 | chunks=2
#[allow(dead_code)]
struct Locals619610 {
    a1: i64,
    a2: i64,
    i: i64,
    result: i64,
    v10: u64,
    v11: i32,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: u64,
    v17: i128,
    v19: i64,
    v20: i64,
    v22: u64,
    v24: i64,
    v25: u64,
    v26: i32,
    v27: i32,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i32,
    v32: u64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i128,
    v37: i128,
    v38: u64,
    v39: i32,
    v4: i64,
    v40: i64,
    v41: i64,
    v5: i64,
    v6: i64,
    v7: i64,
    v8: u64,
    v9: i32,
    _ret: i64,
}

// split-helper 1/2 | addr=0x619610 | source=crates/kr-render/src/scene.rs:470 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_619610_part0(l: &mut Locals619610, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_b9e990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (l.a2 != 2_i64) { 1 } else { 19 });
        }
        1 => {
            l.result = (l.a2.wrapping_add(4_i64));
            return Some(if (l.result != 0_i64) { 2 } else { 18 });
        }
        2 => {
            l.v4 = (l.a2.wrapping_add(5_i64));
            return Some(if (l.result != l.v4) { 3 } else { 17 });
        }
        3 => {
            l.v5 = l.a1;
            l.v6 = (l.a2.wrapping_add(9_i64));
            return Some(4);
        }
        4 => {
            l.v7 = l.result;
            l.result = (l.result as i64).wrapping_add(16_i64);
            return Some(if (l.v7 == 1_i64) { 5 } else { 15 });
        }
        5 => {
            l.v8 = ((l.v7.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v6.wrapping_add(8_i64)) > (l.v8 as i64)) { 6 } else { 14 });
        }
        6 => {
            l.v9 = ((l.v7.wrapping_add(2_i64)) as i32);
            return Some(if (((l.v6.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v8 as i64))))) == (l.v9 as i64)) { 7 } else { 13 });
        }
        7 => {
            l.v10 = ((l.v6.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v10 as i64) <= (l.v8 as i64)) { 8 } else { 9 });
        }
        8 => {
            let _ = ((l.a2.wrapping_add(4_i64)), l.result);
            let _ = sub_172658(&[(l.v8 as i64), (l.v10 as i64), 0_i64]);
            return Some(9);
        }
        9 => {
            return Some(if (((l.v6.wrapping_add(4_i64)).wrapping_add(((432_i64.wrapping_mul((l.v8 as i64))).wrapping_add(416_i64)))) != 0_i64) { 10 } else { 12 });
        }
        10 => {
            l.v11 = ((l.v7.wrapping_add(3_i64)) as i32);
            let _ = ((l.a2.wrapping_add(4_i64)), l.result);
            let _ = (l.v5, 1_i64);
            let _ = ((l.v5.wrapping_add(1_i64)), (l.v8 as i64));
            let _ = ((l.v5.wrapping_add(2_i64)), (l.v9 as i64));
            let _ = ((l.v5.wrapping_add(3_i64)), (l.v11 as i64));
            l._ret = l.result;
            return None;
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(if (l.result != l.v4) { 4 } else { 16 });
        }
        16 => {
            let _ = ((l.a2.wrapping_add(4_i64)), l.result);
            l.a1 = l.v5;
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            let _ = (l.a2, 2_i64);
            return Some(19);
        }
        19 => {
            l.v12 = (l.a2.wrapping_add(6_i64));
            l.result = 0_i64;
            return Some(if (l.v12 != 0_i64) { 20 } else { 64 });
        }
        20 => {
            l.v13 = (l.a2.wrapping_add(7_i64));
            return Some(if (l.v12 != l.v13) { 21 } else { 63 });
        }
        21 => {
            l.v40 = l.a1;
            l.v14 = (l.a2.wrapping_add(9_i64));
            l.v15 = (l.a2.wrapping_add(8_i64));
            l.v41 = l.v15;
            return Some(22);
        }
        22 => {
            return Some(if true { 23 } else { 62 });
        }
        23 => {
            l.v24 = l.v12;
            l.v12 = (l.v12 as i64).wrapping_add(48_i64);
            let _ = ((l.a2.wrapping_add(6_i64)), l.v12);
            return Some(if (l.v24 == -1_i64) { 24 } else { 58 });
        }
        24 => {
            l.v25 = ((l.v24.wrapping_add(8_i64)) as u64);
            l.v26 = ((l.v24.wrapping_add(12_i64)) as i32);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v27 = ((l.v24.wrapping_add(16_i64)) as i32);
            return Some(if ((l.v15.wrapping_add(3_i64)) != 0_i64) { 25 } else { 48 });
        }
        25 => {
            l.v28 = (l.v15.wrapping_add(4_i64));
            l.v29 = (l.v15.wrapping_add(5_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v39 = ((l.v24.wrapping_add(16_i64)) as i32);
            l.v30 = l.v14;
            l.v31 = ((l.v24.wrapping_add(12_i64)) as i32);
            l.v32 = ((l.v24.wrapping_add(8_i64)) as u64);
            l.v33 = l.v13;
            l.v22 = (sub_b9e990(&[l.v28, l.v29]) as u64);
            l.v13 = l.v33;
            l.v25 = ((l.v32 as i64) as u64);
            l.v15 = l.v41;
            l.v26 = ((l.v31 as i64) as i32);
            l.v14 = l.v30;
            l.v27 = ((l.v39 as i64) as i32);
            l.v34 = l.v41;
            l.v35 = (l.v41.wrapping_add(1_i64));
            l.v36 = (_mm_cvtsi32_si128(&[((l.v22 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v37 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v36 as i64), (l.v36 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(26);
        }
        26 => {
            return Some(if true { 27 } else { 36 });
        }
        27 => {
            l.v16 = ((l.v35 & (l.v22 as i64)) as u64);
            l.v17 = (_mm_loadu_si128(&[(l.v34.wrapping_add((l.v16 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v17 as i64), (l.v37 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 29 } else { 31 });
        }
        28 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(26);
        }
        29 => {
            return Some(36);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v17 as i64), -1_i64])]) != 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(49);
        }
        34 => {
            return Some(35);
        }
        35 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v22 = ((l.i.wrapping_add(((l.v16 as i64).wrapping_add(16_i64)))) as u64);
            return Some(26);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if true { 38 } else { 47 });
        }
        38 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v19 = (-3_i64.wrapping_mul((l.v35 & ((l.v16 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.v25 as i64) == (l.v34.wrapping_add(((4_i64.wrapping_mul(l.v19)).wrapping_sub(12_i64))))) { 39 } else { 43 });
        }
        39 => {
            l.v20 = (l.v34.wrapping_add((4_i64.wrapping_mul(l.v19))));
            return Some(if (((l.v31 as i64) == (l.v20.wrapping_sub(8_i64))) && ((l.v20.wrapping_sub(4_i64)) == (l.v39 as i64))) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x619610 | source=crates/kr-render/src/scene.rs:470 | blocks=40..66
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_619610_part1(l: &mut Locals619610, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            return Some(47);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(32);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(37);
        }
        47 => {
            return Some(57);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(if (((l.v14.wrapping_add(8_i64)) > (l.v25 as i64)) && (((l.v14.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v25 as i64))))) == (l.v26 as i64))) { 50 } else { 56 });
        }
        50 => {
            l.v38 = ((l.v14.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v38 as i64) <= (l.v25 as i64)) { 51 } else { 52 });
        }
        51 => {
            let _ = sub_172658(&[(l.v25 as i64), (l.v38 as i64), 0_i64]);
            return Some(52);
        }
        52 => {
            return Some(if (((l.v14.wrapping_add(4_i64)).wrapping_add(((432_i64.wrapping_mul((l.v25 as i64))).wrapping_add(416_i64)))) != 0_i64) { 53 } else { 55 });
        }
        53 => {
            l.a1 = l.v40;
            let _ = ((l.v40.wrapping_add(1_i64)), (l.v25 as i64));
            let _ = ((l.v40.wrapping_add(2_i64)), (l.v26 as i64));
            let _ = ((l.v40.wrapping_add(3_i64)), (l.v27 as i64));
            l.result = 1_i64;
            return Some(62);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(if (l.v12 == l.v13) { 59 } else { 61 });
        }
        59 => {
            l.result = 0_i64;
            l.a1 = l.v40;
            return Some(62);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(22);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            let _ = (l.a1, l.result);
            l._ret = l.result;
            return None;
        }
        65 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x619610 | size=648B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_619610(mut a1: i64, mut a2: i64) -> i64 {
    let mut l = Locals619610 {
        a1,
        a2,
        i: 0_i64,
        result: 0_i64,
        v10: 0_u64,
        v11: 0_i32,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i128,
        v19: 0_i64,
        v20: 0_i64,
        v22: 0_u64,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_i32,
        v27: 0_i32,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i32,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_u64,
        v39: 0_i32,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_u64,
        v9: 0_i32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_619610_part0(&mut l, _pc),
            1 => sub_619610_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-exact | addr=0xbc5da0 | size=326B | source=crates/kr-render/src/scene.rs:470 | panic_locs=2
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:594 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_bc5da0(a1: *mut u64, a2: *const u32, a3: *const u32) -> u64 {
    use self::panic_oob_scene as sub_172658;

    let v3 = *a2 as u64;
    let mut result = *a1.add(8);
    if result > v3 {
        let v5 = *a2.add(1);
        let v6 = *a1.add(7) as *const u8;
        if *(v6.add((4 * v3) as usize) as *const u32) == v5 {
            let v7 = *a1.add(5);
            if v7 <= v3 {
                sub_172658(*a2 as u64, v7, 0x31BED80);
            }
            let v8 = *a1.add(4) as *mut u8;
            if *v8.add((432 * v3 + 416) as usize) == 1 {
                let v9 = *a3 as u64;
                if result > v9 {
                    result = *a3.add(1) as u64;
                    if *(v6.add((4 * v9) as usize) as *const u32) == result as u32 {
                        if v7 <= v9 {
                            sub_172658(v9, v7, 0x31BED80);
                        }
                        if *v8.add((432 * v9 + 416) as usize) == 1
                            && (((v9 as u32 ^ v3 as u32) | (result as u32 ^ v5)) != 0
                                || *(a2 as *const u16).add(4) != *(a3 as *const u16).add(4))
                        {
                            let v10 = v8.add((432 * v3) as usize);
                            let v11 = v8.add((432 * v9) as usize);
                            sub_bba200(a1, v9 as u32, result as i32);
                            let v12 = *(v10.add(372) as *const u32) as u64;
                            result = 0xFFFFFFFF;
                            *(v11.add(364) as *mut u32) = v3 as u32;
                            *(v11.add(380) as *mut u32) = v12 as u32;
                            *(v11.add(376) as *mut i32) = -1;
                            *v11.add(413) = 1;
                            if v12 == 0xFFFFFFFF {
                                *(v10.add(368) as *mut u32) = v9 as u32;
                            } else {
                                if v7 <= v12 {
                                    sub_172658(v12, v7, 0x31BEC78);
                                }
                                result = 432 * v12;
                                *(v8.add((432 * v12) as usize + 376) as *mut u32) = v9 as u32;
                            }
                            *(v10.add(372) as *mut u32) = v9 as u32;
                        }
                    }
                }
            }
        }
    }
    result
}

// evidence=retdec-exact | addr=0xc23ca0 | size=501B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c23ca0(a1: i64, a2: u64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64, a8: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut result3: i64 = 0_i64;
    let mut result4: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i32 = 0_i32;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v2: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v4: u16 = 0_u16;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labc23cda,
        Labc23ccd,
        Labc23d27,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = ((v1 as i64) as i128);
                v4 = (0_i64 as u16);
                result = (v4 as i64);
                if (result < (a2 as i64)) {
                    v8 = 0_i64;
                    if (0_i64 == -1_i64) {
                        { _block = CfgBlock::Labc23cda; continue; }
                    } else {
                        v7 = a6;
                        v6 = v8;
                        v5 = v8;
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 != (v4 as i64)) {
                            { _block = CfgBlock::Labc23cda; continue; }
                        } else {
                            { _block = CfgBlock::Labc23d27; continue; }
                        }
                    }
                } else {
                    if ((a2 as i64) == 0_i64) {
                        return result;
                    }
                    { _block = CfgBlock::Labc23cda; continue; }
                }
                _block = CfgBlock::Labc23cda;
                continue;
            }
            CfgBlock::Labc23cda => {
                v9 = 0_i64;
                v10 = 0_i64;
                v11 = 0_i64;
                v12 = (v10.wrapping_add(a1));
                if (0_i64 != -1_i64) {
                    // field: Frame::fog ([f32; 4] @ +288)
                    if (0_i64 == (v4 as i64)) {
                        result2 = v11;
                        if (v11 >= (a2 as i64)) {
                            return result2;
                        } else {
                            v13 = 0_i64;
                            v14 = (v13.wrapping_add(a1));
                            result2 = v13;
                            v7 = v9;
                            v6 = v11;
                            v5 = v14;
                            if (0_i64 == -1_i64) {
                                return result2;
                            } else {
                                { _block = CfgBlock::Labc23d27; continue; }
                            }
                        }
                    }
                }
                v15 = (v10.wrapping_add(296_i64));
                result2 = result;
                v16 = (v11.wrapping_add(1_i64));
                v10 = v15;
                while (v9 != v15) {
                    v11 = v16;
                    v12 = (v10.wrapping_add(a1));
                    if (0_i64 != -1_i64) {
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 == (v4 as i64)) {
                            result2 = v11;
                            if (v11 >= (a2 as i64)) {
                                return result2;
                            } else {
                                v13 = 0_i64;
                                v14 = (v13.wrapping_add(a1));
                                result2 = v13;
                                v7 = v9;
                                v6 = v11;
                                v5 = v14;
                                if (0_i64 == -1_i64) {
                                    return result2;
                                } else {
                                    { _block = CfgBlock::Labc23d27; continue; }
                                }
                            }
                        }
                    }
                    v15 = (v10.wrapping_add(296_i64));
                    result2 = result;
                    v16 = (v11.wrapping_add(1_i64));
                    v10 = v15;
                }
                _block = CfgBlock::Labc23ccd;
                continue;
            }
            CfgBlock::Labc23ccd => {
                return result2;
                _block = CfgBlock::Labc23d27;
                continue;
            }
            CfgBlock::Labc23d27 => {
                result3 = 0_i64;
                // field: Material::specular ([f32; 4] @ +64)
                if (0_i64 <= result3) {
                    return result3;
                }
                v17 = (0_i64 as i32);
                if ((v17 as i64) != 0_i64) {
                    return result3;
                }
                v18 = (0_i64 as u64);
                if ((v18 as i64) <= result3) {
                    panic!("index out of bounds");
                }
                result4 = 0_i64;
                // field: Material::uv0 ([f32; 4] @ +32)
                v19 = 0_i64;
                // field: SceneNode::has_children (bool @ +416)
                if (0_i64 != 1_i64) {
                    return result4;
                }
                v20 = (0_i64 as i128);
                if (a4 != 0_i64) {
                    // __asm_movss(*(int32_t *)(a4 + 8));
                    // __asm_movss(*(int32_t *)(a4 + 12));
                    return 0_i64;
                }
                // *(int32_t *)(v19 + 340) = 0;
                // __asm_movlps(*(int64_t *)(v19 + 344), __asm_movss_97(__asm_xorps(v3, v3), v20));
                // sincosf(&v21, &v22, __asm_mulss(v20, 0x3f000000));
                v23 = (0_i64 as i128);
                v24 = (0_i64 as i128);
                v25 = (0_i64 as i128);
                v26 = (0_i64 as i128);
                v27 = (0_i64 as i128);
                // __asm_mulss_103(__asm_movaps_93(v26), v25);
                // __asm_mulss_103(v25, v27);
                return 0_i64;
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xc23ea0 | size=594B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c23ea0(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i32 = 0_i32;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: u16 = 0_u16;
    let mut v2: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: u64 = 0_u64;
    let mut v22: i128 = 0_i128;
    let mut v23: u64 = 0_u64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: u64 = 0_u64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i128 = 0_i128;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i32 = 0_i32;
    let mut v50: i64 = 0_i64;
    let mut v51: i128 = 0_i128;
    let mut v52: i64 = 0_i64;
    let mut v53: u64 = 0_u64;
    let mut v54: i64 = 0_i64;
    let mut v55: u64 = 0_u64;
    let mut v56: i64 = 0_i64;
    let mut v57: i32 = 0_i32;
    let mut v58: i64 = 0_i64;
    let mut v59: i128 = 0_i128;
    let mut v60: i64 = 0_i64;
    let mut v61: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i32 = 0_i32;
    let mut v9: u32 = 0_u32;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labc2400c,
        Labc2400f,
        Labc23f71,
        Labc2409c,
        Labc2401f,
        Labc23fac,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                v3 = ((v1 as i64) as i128);
                v4 = a3;
                v5 = (0_i64 as i32);
                if ((v5 as i64) != 0_i64) {
                    return result;
                }
                // unsigned char v6 = llvm_ctpop_i8((char)v5);
                v7 = (0_i64 as i128);
                // __asm_ucomiss(v7, __asm_xorps(v3, v3));
                if ((v5 as i64) == 0_i64) {
                    return result;
                }
                v8 = (0_i64 as i32);
                // field: Frame::lights (array<Light @ +480)
                if (0_i64 != 0_i64) {
                    v8 = (0_i64 as i32);
                }
                v9 = (0_i64 as u32);
                v10 = 0_i64;
                v11 = (0_i64 as i128);
                v12 = (v10 as i32);
                if ((v8 as i64) == 0_i64) {
                    v15 = 0_i64;
                    { _block = CfgBlock::Labc2400c; continue; }
                } else {
                    // field: Material::uv0 ([f32; 4] @ +32)
                    v17 = (0_i64.wrapping_add(32_i64));
                    v18 = 0_i64;
                    v19 = (0_i64 as u16);
                    v23 = ((v19 as i64) as u64);
                    v20 = 0_i64;
                    v21 = (0_i64 as u64);
                    if ((v21 as i64) > (v23 as i64)) {
                        v24 = 0_i64;
                        v25 = v24;
                        if (0_i64 == -1_i64) {
                            { _block = CfgBlock::Labc23f71; continue; }
                        } else {
                            // field: Frame::fog ([f32; 4] @ +288)
                            if (0_i64 != (v19 as i64)) {
                                { _block = CfgBlock::Labc23f71; continue; }
                            } else {
                                v13 = v25;
                                v14 = v24;
                                v22 = (0_i64 as i128);
                                v16 = a6;
                                { _block = CfgBlock::Labc23fac; continue; }
                            }
                        }
                    } else {
                        v15 = v18;
                        if ((v21 as i64) == 0_i64) {
                            { _block = CfgBlock::Labc2400c; continue; }
                        } else {
                            { _block = CfgBlock::Labc23f71; continue; }
                        }
                    }
                }
                _block = CfgBlock::Labc2400c;
                continue;
            }
            CfgBlock::Labc2400c => {
                v26 = (0_i64 as i128);
                v27 = v15;
                { _block = CfgBlock::Labc2400f; continue; }
                _block = CfgBlock::Labc2400f;
                continue;
            }
            CfgBlock::Labc2400f => {
                v28 = 0_i64;
                v29 = 0_i64;
                v30 = v28;
                v31 = ((v11 as i64) as i128);
                v32 = ((v7 as i64) as i128);
                v33 = ((v26 as i64) as i128);
                v34 = v27;
                v35 = v29;
                v36 = v28;
                v37 = ((v26 as i64) as i128);
                v38 = v27;
                v39 = v29;
                if (v29 == 0_i64) {
                    { _block = CfgBlock::Labc2409c; continue; }
                } else {
                    { _block = CfgBlock::Labc2401f; continue; }
                }
                _block = CfgBlock::Labc23f71;
                continue;
            }
            CfgBlock::Labc23f71 => {
                v40 = 0_i64;
                v41 = 0_i64;
                v42 = (0_i64 as u64);
                v43 = (v41.wrapping_add(v20));
                if (0_i64 != -1_i64) {
                    // field: Frame::fog ([f32; 4] @ +288)
                    if (0_i64 == (v19 as i64)) {
                        v45 = (0_i64 as i128);
                        v26 = ((v45 as i64) as i128);
                        v27 = v18;
                        if ((v42 as i64) >= (v21 as i64)) {
                            { _block = CfgBlock::Labc2400f; continue; }
                        } else {
                            v44 = 0_i64;
                            v13 = v44;
                            v14 = v44;
                            v22 = ((v45 as i64) as i128);
                            v16 = v40;
                            { _block = CfgBlock::Labc23fac; continue; }
                        }
                    }
                }
                v46 = (v41.wrapping_add(296_i64));
                v47 = ((v42 as i64).wrapping_add(1_i64));
                v41 = v46;
                v15 = v18;
                while (v40 != v46) {
                    v42 = (v47 as u64);
                    v43 = (v41.wrapping_add(v20));
                    if (0_i64 != -1_i64) {
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 == (v19 as i64)) {
                            v45 = (0_i64 as i128);
                            v26 = ((v45 as i64) as i128);
                            v27 = v18;
                            if ((v42 as i64) >= (v21 as i64)) {
                                { _block = CfgBlock::Labc2400f; continue; }
                            } else {
                                v44 = 0_i64;
                                v13 = v44;
                                v14 = v44;
                                v22 = ((v45 as i64) as i128);
                                v16 = v40;
                                { _block = CfgBlock::Labc23fac; continue; }
                            }
                        }
                    }
                    v46 = (v41.wrapping_add(296_i64));
                    v47 = ((v42 as i64).wrapping_add(1_i64));
                    v41 = v46;
                    v15 = v18;
                }
                { _block = CfgBlock::Labc2400c; continue; }
                _block = CfgBlock::Labc2409c;
                continue;
            }
            CfgBlock::Labc2409c => {
                v48 = 0_i64;
                v49 = 0_i64;
                v50 = 0_i64;
                // function_1ba4e0();
                v51 = (0_i64 as i128);
                v30 = v36;
                v31 = (0_i64 as i128);
                v32 = (0_i64 as i128);
                v33 = ((v51 as i64) as i128);
                v34 = v38;
                v35 = v39;
                { _block = CfgBlock::Labc2401f; continue; }
                _block = CfgBlock::Labc2401f;
                continue;
            }
            CfgBlock::Labc2401f => {
                result2 = 0_i64;
                v52 = 0_i64;
                // *(int32_t *)v52 = *(int32_t *)(v4 + 488);
                // *(int32_t *)(v52 + 4) = (int32_t)__asm_movss_96(v31);
                // *(int32_t *)(v52 + 8) = (int32_t)v34;
                // *(int64_t *)(v52 + 12) = a2;
                // field: MeshIn::flags (u32 @ +20) | *(int32_t *)(v52 + 20) = *(int32_t *)(a2 + 8);
                // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int32_t *)(v52 + 24) = (int32_t)__asm_movss_96(v32);
                // *(int32_t *)(v52 + 28) = v8;
                // field: Material::uv0 ([f32; 4] @ +32) | *(int32_t *)(v52 + 32) = (int32_t)__asm_movss_96(v33);
                // field: MeshOut::flags (u32 @ +36) | *(int32_t *)(v52 + 36) = 0;
                // *v30 = v35 + 1;
                return result2;
                _block = CfgBlock::Labc23fac;
                continue;
            }
            CfgBlock::Labc23fac => {
                v26 = ((v22 as i64) as i128);
                v27 = v18;
                if (0_i64 == -1_i64) {
                    { _block = CfgBlock::Labc2400f; continue; }
                } else {
                    v53 = (0_i64 as u64);
                    v26 = ((v22 as i64) as i128);
                    v27 = v18;
                    // field: Material::specular ([f32; 4] @ +64)
                    if (0_i64 > (v53 as i64)) {
                        v54 = 0_i64;
                        v26 = ((v22 as i64) as i128);
                        v27 = v18;
                        if (0_i64 != 0_i64) {
                            { _block = CfgBlock::Labc2400f; continue; }
                        } else {
                            v55 = (0_i64 as u64);
                            if ((v55 as i64) <= (v53 as i64)) {
                                panic!("index out of bounds");
                            }
                            // field: Material::uv0 ([f32; 4] @ +32)
                            v56 = 0_i64;
                            v26 = ((v22 as i64) as i128);
                            v27 = v18;
                            // field: SceneNode::has_children (bool @ +416)
                            if (0_i64 == 0_i64) {
                                { _block = CfgBlock::Labc2400f; continue; }
                            } else {
                                v57 = (v17 as i32);
                                if ((v57 as i64) == 122_i64) {
                                    // field: Frame::sun_color ([f32; 4] @ +336)
                                    v58 = (v56.wrapping_add(336_i64));
                                } else {
                                    if ((v57 as i64) != 120_i64) {
                                        v58 = (v56.wrapping_add(332_i64));
                                    } else {
                                        v58 = (v56.wrapping_add(328_i64));
                                    }
                                }
                                v59 = (0_i64 as i128);
                                v60 = 0_i64;
                                v61 = 0_i64;
                                v30 = v60;
                                v31 = ((v11 as i64) as i128);
                                v32 = ((v7 as i64) as i128);
                                v33 = ((v59 as i64) as i128);
                                v34 = v18;
                                v35 = v61;
                                v36 = v60;
                                v37 = ((v59 as i64) as i128);
                                v38 = v18;
                                v39 = v61;
                                if (v61 != 0_i64) {
                                    { _block = CfgBlock::Labc2401f; continue; }
                                } else {
                                    { _block = CfgBlock::Labc2409c; continue; }
                                }
                            }
                        }
                    } else {
                        { _block = CfgBlock::Labc2400f; continue; }
                    }
                }
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xc29570 | size=1187B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c29570(a1: i64, a2: i64, a3: i64, a4: i64, a5: i32) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut result3: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: bool = false;
    let mut v13: bool = false;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: u32 = 0_u32;
    let mut v18: i32 = 0_i32;
    let mut v19: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v20: i32 = 0_i32;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: u64 = 0_u64;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v4: i64 = 0_i64;
    let mut v40: i128 = 0_i128;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v45: i128 = 0_i128;
    let mut v46: i128 = 0_i128;
    let mut v47: i128 = 0_i128;
    let mut v48: i128 = 0_i128;
    let mut v49: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    let mut v52: i128 = 0_i128;
    let mut v53: i128 = 0_i128;
    let mut v54: u32 = 0_u32;
    let mut v55: i128 = 0_i128;
    let mut v56: i64 = 0_i64;
    let mut v57: i128 = 0_i128;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i128 = 0_i128;
    let mut v61: i128 = 0_i128;
    let mut v62: i128 = 0_i128;
    let mut v63: i128 = 0_i128;
    let mut v64: i128 = 0_i128;
    let mut v65: i128 = 0_i128;
    let mut v66: i128 = 0_i128;
    let mut v67: i128 = 0_i128;
    let mut v68: i128 = 0_i128;
    let mut v69: i128 = 0_i128;
    let mut v7: u64 = 0_u64;
    let mut v70: i128 = 0_i128;
    let mut v71: i128 = 0_i128;
    let mut v72: i128 = 0_i128;
    let mut v73: i128 = 0_i128;
    let mut v74: i128 = 0_i128;
    let mut v75: i128 = 0_i128;
    let mut v76: i128 = 0_i128;
    let mut v77: i128 = 0_i128;
    let mut v78: i128 = 0_i128;
    let mut v79: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v80: i128 = 0_i128;
    let mut v81: i128 = 0_i128;
    let mut v82: i128 = 0_i128;
    let mut v83: i128 = 0_i128;
    let mut v84: i128 = 0_i128;
    let mut v85: i128 = 0_i128;
    let mut v86: i128 = 0_i128;
    let mut v87: i128 = 0_i128;
    let mut v88: i128 = 0_i128;
    let mut v89: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    let mut v90: i128 = 0_i128;
    let mut v91: i128 = 0_i128;
    let mut v92: i128 = 0_i128;
    let mut v93: i128 = 0_i128;
    let mut v94: i128 = 0_i128;
    let mut v95: i128 = 0_i128;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labc2960e,
        Labc29634,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v2 = ((v1 as i64) as i128);
                // field: Material::specular ([f32; 4] @ +64)
                v3 = (0_i64 as u64);
                result = 0_i64;
                if ((v3 as i64) <= result) {
                    return result;
                }
                v4 = 0_i64;
                if (0_i64 != a3) {
                    return result;
                }
                v5 = (a5 as i64);
                v6 = 0_i64;
                v7 = (0_i64 as u64);
                if ((v7 as i64) <= result) {
                    panic!("index out of bounds");
                    panic!("index out of bounds");
                }
                result2 = 0_i64;
                // field: Material::uv0 ([f32; 4] @ +32)
                v9 = 0_i64;
                // field: SceneNode::has_children (bool @ +416)
                if (0_i64 != 1_i64) {
                    return result2;
                }
                // function_c29a20(&v10, a1, result, v6);
                v11 = (0_i64 as i128);
                // __asm_movlps(v8, v11);
                // __asm_movss_96(__asm_movhlps(v11, v11));
                v12 = (0_i64 != 0_i64);
                if ((a5 as i64) != 0_i64) {
                    { _block = CfgBlock::Labc2960e; continue; }
                } else {
                    // field: CFrag::base ([f32; 3] @ +208)
                    v17 = (0_i64 as u32);
                    v12 = (0_i64 != 0_i64);
                    if ((v17 as i64) != 4_i64) {
                        v13 = (0_i64 != 0_i64);
                        v14 = 0_i64;
                        v15 = a4;
                        { _block = CfgBlock::Labc29634; continue; }
                    } else {
                        { _block = CfgBlock::Labc2960e; continue; }
                    }
                }
                _block = CfgBlock::Labc2960e;
                continue;
            }
            CfgBlock::Labc2960e => {
                v13 = ((v12 as i64) != 0_i64);
                v14 = a4;
                v15 = 0_i64;
                { _block = CfgBlock::Labc29634; continue; }
                _block = CfgBlock::Labc29634;
                continue;
            }
            CfgBlock::Labc29634 => {
                // function_c29f00((int64_t *)&v18, v15, (int64_t *)v14, &g186);
                v19 = (0_i64 as i128);
                v21 = (0_i64 as i128);
                v22 = (0_i64 as i128);
                v23 = (0_i64 as i128);
                v24 = (0_i64 as i128);
                v25 = (0_i64 as i128);
                v26 = (0_i64 as i128);
                v27 = (0_i64 as i128);
                v28 = (0_i64 as i128);
                v29 = (0_i64 as i128);
                // __asm_ucomiss(v29, v28);
                if (0_i64 != 0_i64) {
                    v34 = (0_i64 as i128);
                    v35 = (0_i64 as i128);
                    // __asm_ucomiss(v29, v34);
                    v36 = (0_i64 as i128);
                    // __asm_xorps(v29, v29);
                    v37 = (0_i64 as i128);
                    v38 = (0_i64 as i128);
                    v39 = (0_i64 as i128);
                    v40 = (0_i64 as i128);
                    v41 = (0_i64 as i128);
                    v42 = (0_i64 as i128);
                    v43 = (0_i64 as i128);
                    v30 = (0_i64 as i128);
                    v31 = ((v43 as i64) as i128);
                    v32 = ((v41 as i64) as i128);
                    v33 = ((v42 as i64) as i128);
                } else {
                    v44 = (0_i64 as i128);
                    v45 = (0_i64 as i128);
                    // __asm_ucomiss(v29, v44);
                    v46 = (0_i64 as i128);
                    // __asm_xorps(v24, v24);
                    v47 = (0_i64 as i128);
                    v48 = (0_i64 as i128);
                    v49 = (0_i64 as i128);
                    v30 = (0_i64 as i128);
                    v31 = ((v49 as i64) as i128);
                    v32 = (0_i64 as i128);
                    v33 = ((v48 as i64) as i128);
                }
                v50 = (0_i64 as i128);
                v51 = (0_i64 as i128);
                v52 = (0_i64 as i128);
                v53 = (0_i64 as i128);
                v54 = (0_i64 as u32);
                if ((v54 as i64) == -1_i64) {
                    v57 = ((v53 as i64) as i128);
                } else {
                    v58 = (v54 as i64);
                    v59 = 0_i64;
                    if ((v3 as i64) <= v58) {
                        panic!("index out of bounds");
                    }
                    // function_c29a20(&v56, a1, v58, (int64_t)*(int32_t *)(4 * v58 + v4));
                    // function_c2a120((int64_t *)&v55, &v56);
                    v60 = (0_i64 as i128);
                    v61 = (0_i64 as i128);
                    v62 = (0_i64 as i128);
                    v63 = (0_i64 as i128);
                    v64 = (0_i64 as i128);
                    v65 = (0_i64 as i128);
                    v66 = (0_i64 as i128);
                    v67 = (0_i64 as i128);
                    v68 = (0_i64 as i128);
                    v69 = (0_i64 as i128);
                    v70 = (0_i64 as i128);
                    v71 = (0_i64 as i128);
                    v72 = (0_i64 as i128);
                    v73 = (0_i64 as i128);
                    v57 = (0_i64 as i128);
                }
                v74 = ((v57 as i64) as i128);
                // field: Material::flags ([u32; 4] @ +176) | *(int128_t *)(v9 + 176) = (int128_t)__asm_movaps(v74);
                v75 = (0_i64 as i128);
                v76 = (0_i64 as i128);
                v77 = (0_i64 as i128);
                v78 = (0_i64 as i128);
                v79 = (0_i64 as i128);
                v80 = (0_i64 as i128);
                v81 = (0_i64 as i128);
                v82 = (0_i64 as i128);
                v83 = (0_i64 as i128);
                v84 = (0_i64 as i128);
                v85 = (0_i64 as i128);
                v86 = (0_i64 as i128);
                v87 = (0_i64 as i128);
                v88 = (0_i64 as i128);
                v56 = 0_i64;
                v89 = (0_i64 as i128);
                v90 = (0_i64 as i128);
                v91 = (0_i64 as i128);
                v92 = (0_i64 as i128);
                v93 = (0_i64 as i128);
                v94 = (0_i64 as i128);
                v95 = (0_i64 as i128);
                // __asm_movss_96(v90);
                // __asm_movlps(v8, __asm_subps(__asm_shufps(v89, v89, -31), __asm_shufps(v91, v91, -31)));
                // __asm_movss_96(v88);
                // __asm_movupd_100(v1, v95);
                // function_c14380((int64_t *)&v55, (int32_t *)&v56);
                result3 = (v55 as i64);
                // *(int64_t *)(v9 + 340) = result3;
                // *(char *)(v9 + 412) = 1;
                return result3;
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xc2a710 | size=228B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c2a710(a1: u64, a2: u64, a3: *const u32, a4: *const u8) {
    use self::panic_oob_scene as sub_172658;

    let mut v4: u64 = *((a3 as *const u16).add(4)) as u64;
    let mut found = false;
    if a2 <= v4 {
        if a2 == 0 {
            return;
        }
    } else if *((a1 as *const u8).add((296 * v4) as usize) as *const i64) != -1
        && *((a1 as *const u8).add((296 * v4 + 288) as usize) as *const u16) == v4 as u16
    {
        if v4 >= a2 {
            return;
        }
        found = true;
    }
    if !found {
        let mut v5: u64;
        let mut v6: u64;
        v5 = 0;
        v6 = 0;
        while *((a1 as *const u8).add(v6 as usize) as *const i64) == -1
            || *((a1 as *const u8).add(v6 as usize + 288) as *const u16) != v4 as u16
        {
            v5 += 1;
            v6 += 296;
            if 296 * a2 == v6 {
                return;
            }
        }
        v4 = v5;
        if v5 >= a2 {
            return;
        }
    }
    let v7 = 296 * v4;
    if *((a1 as *const u8).add(v7 as usize) as *const i64) != -1 {
        let v8 = (v7 + a1) as *const u64;
        let v9 = *a3 as u64;
        if *v8.add(8) > v9
            && *(((*v8.add(7) as *const u8).add((4 * v9) as usize)) as *const u32) == *a3.add(1)
        {
            let v10 = *v8.add(5);
            if v10 <= v9 {
                sub_172658(v9, v10, 0x31BED80);
            }
            let v11 = *v8.add(4) as *mut u8;
            let v12 = (432 * v9) as usize;
            if *v11.add(v12 + 416) == 1 {
                let v13 = v11.add(v12);
                if *(v13.add(208) as *const i32) == 4 {
                    *(v13.add(252) as *mut u32) = *(a4.add(8) as *const u32);
                    (v13.add(244) as *mut u64).write_unaligned((a4 as *const u64).read_unaligned());
                }
            }
        }
    }
}

// evidence=retdec-exact | addr=0xc2bd40 | size=295B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c2bd40(a1: *const u8, a2: *const u8, a3: i32, a4: f32) {
    use self::panic_oob_scene as sub_172658;

    if *(a1.add(2400) as *const i32) != 1 {
        return;
    }
    let v5 = *(a1.add(2404) as *const u32) as u64;
    let v6 = *(a1.add(2408) as *const i32);
    let mut v7 = *(a1.add(2412) as *const u16) as u64;
    let v8 = *(a1.add(11256) as *const u64) as *const u8;
    let v9 = *(a1.add(11264) as *const u64);
    let mut found = false;
    if v9 <= v7 {
        if v9 == 0 {
            return;
        }
    } else if *(v8.add((296 * v7) as usize) as *const i64) != -1
        && *(v8.add((296 * v7 + 288) as usize) as *const u16) == v7 as u16
    {
        if v7 >= v9 {
            return;
        }
        found = true;
    }
    if !found {
        let mut v10: u64;
        let mut v11: u64;
        v10 = 0;
        v11 = 0;
        while *(v8.add(v11 as usize) as *const i64) == -1
            || *(v8.add(v11 as usize + 288) as *const u16) != v7 as u16
        {
            v10 += 1;
            v11 += 296;
            if 296 * v9 == v11 {
                return;
            }
        }
        v7 = v10;
        if v10 >= v9 {
            return;
        }
    }
    let v12 = 296 * v7;
    if *(v8.add(v12 as usize) as *const i64) != -1 {
        let v13 = v8.add(v12 as usize) as *const u64;
        if *v13.add(8) > v5
            && *(((*v13.add(7) as *const u8).add((4 * v5) as usize)) as *const i32) == v6
        {
            if *v13.add(5) <= v5 {
                sub_172658(v5, *v13.add(5), 0x31BED80);
            }
            let v14 = *v13.add(4) as *mut u8;
            if *v14.add((432 * v5 + 416) as usize) == 1 {
                let v15 = v14.add((432 * v5) as usize);
                if *(v15.add(208) as *const i32) == 4 {
                    if *(a2 as *const i32) == 1 {
                        *(v15.add(252) as *mut u32) = *(a2.add(12) as *const u32);
                        (v15.add(244) as *mut u64).write_unaligned((a2.add(4) as *const u64).read_unaligned());
                    }
                    if a3 == 1 {
                        *(v15.add(256) as *mut f32) = a4;
                    }
                }
            }
        }
    }
}

// evidence=retdec-exact | addr=0xc2be70 | size=259B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c2be70(a1: u64, a2: u64, a3: *const u32, a4: f32) {
    use self::panic_oob_scene as sub_172658;

    let mut v4: u64 = *((a3 as *const u16).add(4)) as u64;
    let mut found = false;
    if a2 <= v4 {
        if a2 == 0 {
            return;
        }
    } else if *((a1 as *const u8).add((296 * v4) as usize) as *const i64) != -1
        && *((a1 as *const u8).add((296 * v4 + 288) as usize) as *const u16) == v4 as u16
    {
        if v4 >= a2 {
            return;
        }
        found = true;
    }
    if !found {
        let mut v5: u64;
        let mut v6: u64;
        v5 = 0;
        v6 = 0;
        while *((a1 as *const u8).add(v6 as usize) as *const i64) == -1
            || *((a1 as *const u8).add(v6 as usize + 288) as *const u16) != v4 as u16
        {
            v5 += 1;
            v6 += 296;
            if 296 * a2 == v6 {
                return;
            }
        }
        v4 = v5;
        if v5 >= a2 {
            return;
        }
    }
    let v7 = 296 * v4;
    if *((a1 as *const u8).add(v7 as usize) as *const i64) != -1 {
        let v8 = (v7 + a1) as *const u64;
        let v9 = *a3 as u64;
        if *v8.add(8) > v9
            && *(((*v8.add(7) as *const u8).add((4 * v9) as usize)) as *const u32) == *a3.add(1)
        {
            let v10 = *v8.add(5);
            if v10 <= v9 {
                sub_172658(v9, v10, 0x31BED80);
            }
            let v11 = *v8.add(4) as *mut u8;
            let v12 = (432 * v9) as usize;
            if *v11.add(v12 + 416) == 1 {
                let v13 = v11.add(v12);
                if *(v13.add(208) as *const i32) == 4 {
                    let v14 = *(v13.add(212) as *const i32);
                    if v14 == 3 {
                        *(v13.add(216) as *mut f32) = a4;
                    } else if v14 == 4 {
                        *(v13.add(228) as *mut f32) = a4;
                    }
                }
            }
        }
    }
}

// evidence=retdec-exact | addr=0xc2bf80 | size=217B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c2bf80(a1: u64, a2: u64, a3: *const u32, a4: f32) {
    use self::panic_oob_scene as sub_172658;

    let mut v4: u64 = *((a3 as *const u16).add(4)) as u64;
    let mut found = false;
    if a2 <= v4 {
        if a2 == 0 {
            return;
        }
    } else if *((a1 as *const u8).add((296 * v4) as usize) as *const i64) != -1
        && *((a1 as *const u8).add((296 * v4 + 288) as usize) as *const u16) == v4 as u16
    {
        if v4 >= a2 {
            return;
        }
        found = true;
    }
    if !found {
        let mut v5: u64;
        let mut v6: u64;
        v5 = 0;
        v6 = 0;
        while *((a1 as *const u8).add(v6 as usize) as *const i64) == -1
            || *((a1 as *const u8).add(v6 as usize + 288) as *const u16) != v4 as u16
        {
            v5 += 1;
            v6 += 296;
            if 296 * a2 == v6 {
                return;
            }
        }
        v4 = v5;
        if v5 >= a2 {
            return;
        }
    }
    let v7 = 296 * v4;
    if *((a1 as *const u8).add(v7 as usize) as *const i64) != -1 {
        let v8 = (v7 + a1) as *const u64;
        let v9 = *a3 as u64;
        if *v8.add(8) > v9
            && *(((*v8.add(7) as *const u8).add((4 * v9) as usize)) as *const u32) == *a3.add(1)
        {
            let v10 = *v8.add(5);
            if v10 <= v9 {
                sub_172658(v9, v10, 0x31BED80);
            }
            let v11 = *v8.add(4) as *mut u8;
            let v12 = (432 * v9) as usize;
            if *v11.add(v12 + 416) == 1 {
                let v13 = v11.add(v12);
                if *(v13.add(208) as *const i32) == 4 {
                    *(v13.add(256) as *mut f32) = a4;
                }
            }
        }
    }
}

// evidence=retdec-exact | addr=0xc2c060 | size=1357B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c2c060(a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: u64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut result2: i64 = 0_i64;
    let mut result3: i64 = 0_i64;
    let mut v1: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v100: i64 = 0_i64;
    let mut v101: i64 = 0_i64;
    let mut v102: i64 = 0_i64;
    let mut v103: u64 = 0_u64;
    let mut v104: i64 = 0_i64;
    let mut v105: i64 = 0_i64;
    let mut v106: u64 = 0_u64;
    let mut v107: i64 = 0_i64;
    let mut v108: i64 = 0_i64;
    let mut v109: u64 = 0_u64;
    let mut v11: i128 = 0_i128;
    let mut v110: i64 = 0_i64;
    let mut v111: i64 = 0_i64;
    let mut v112: i64 = 0_i64;
    let mut v113: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: u64 = 0_u64;
    let mut v16: u64 = 0_u64;
    let mut v17: i32 = 0_i32;
    let mut v18: u32 = 0_u32;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i32 = 0_i32;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i64 = 0_i64;
    let mut v29: u64 = 0_u64;
    let mut v3: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i32 = 0_i32;
    let mut v45: i128 = 0_i128;
    let mut v46: u64 = 0_u64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v50: u64 = 0_u64;
    let mut v51: u64 = 0_u64;
    let mut v52: i8 = 0_i8;
    let mut v53: i32 = 0_i32;
    let mut v54: i128 = 0_i128;
    let mut v55: i32 = 0_i32;
    let mut v56: i128 = 0_i128;
    let mut v57: i32 = 0_i32;
    let mut v58: i128 = 0_i128;
    let mut v59: i128 = 0_i128;
    let mut v6: i128 = 0_i128;
    let mut v60: i128 = 0_i128;
    let mut v61: i128 = 0_i128;
    let mut v62: i128 = 0_i128;
    let mut v63: i128 = 0_i128;
    let mut v64: i128 = 0_i128;
    let mut v65: i128 = 0_i128;
    let mut v66: i128 = 0_i128;
    let mut v67: i128 = 0_i128;
    let mut v68: i64 = 0_i64;
    let mut v69: i128 = 0_i128;
    let mut v7: u16 = 0_u16;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i64 = 0_i64;
    let mut v73: i128 = 0_i128;
    let mut v74: i128 = 0_i128;
    let mut v75: i128 = 0_i128;
    let mut v76: i128 = 0_i128;
    let mut v77: i128 = 0_i128;
    let mut v78: i32 = 0_i32;
    let mut v79: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v80: i128 = 0_i128;
    let mut v81: i128 = 0_i128;
    let mut v82: i128 = 0_i128;
    let mut v83: i128 = 0_i128;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v86: i64 = 0_i64;
    let mut v87: i64 = 0_i64;
    let mut v88: i32 = 0_i32;
    let mut v89: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    let mut v90: i64 = 0_i64;
    let mut v91: i64 = 0_i64;
    let mut v92: i64 = 0_i64;
    let mut v93: i64 = 0_i64;
    let mut v94: i64 = 0_i64;
    let mut v95: i64 = 0_i64;
    let mut v96: i64 = 0_i64;
    let mut v97: i64 = 0_i64;
    let mut v98: i64 = 0_i64;
    let mut v99: u64 = 0_u64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labc2c205,
        Labc2c315,
        Labc2c1c5,
        Labc2c4b9,
        Labc2c2a6,
        Labc2c4c8,
        Labc2c2d4,
        Labc2c384,
        Labc2c3ce,
        Labc2c423,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                if (0_i64 != 1_i64) {
                    return result;
                }
                v2 = 0_i64;
                v3 = (0_i64 as i128);
                v4 = (0_i64 as i128);
                v5 = (0_i64 as i128);
                v6 = (0_i64 as i128);
                v7 = (0_i64 as u16);
                v8 = (0_i64 as i128);
                v9 = (0_i64 as i128);
                v10 = (0_i64 as i128);
                v11 = (0_i64 as i128);
                v12 = (0_i64 as i128);
                v13 = 0_i64;
                if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (a6 as i64).wrapping_rem(_d) } }) == 0_i64) {
                    v14 = (0_i64 as i128);
                }
                v15 = (0_i64 as u64);
                v16 = ((v7 as i64) as u64);
                v17 = (0_i64 as i32);
                v18 = (0_i64 as u32);
                // sincosf(&v19, &v20, v12);
                v21 = (0_i64 as i32);
                v22 = 0_i64;
                // sincosf(&v23, &v24, __asm_movaps((int128_t)v13));
                v25 = (0_i64 as i128);
                v26 = (0_i64 as i128);
                v27 = (0_i64 as i128);
                v28 = 0_i64;
                v29 = (0_i64 as u64);
                if ((v29 as i64) > (v16 as i64)) {
                    v35 = 0_i64;
                    v32 = (0_i64 as i128);
                    v33 = ((v32 as i64) as i128);
                    if (0_i64 == -1_i64) {
                        { _block = CfgBlock::Labc2c1c5; continue; }
                    } else {
                        v33 = ((v32 as i64) as i128);
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 != (v7 as i64)) {
                            { _block = CfgBlock::Labc2c1c5; continue; }
                        } else {
                            { _block = CfgBlock::Labc2c205; continue; }
                        }
                    }
                } else {
                    v36 = (0_i64 as i128);
                    v33 = ((v36 as i64) as i128);
                    v34 = ((v36 as i64) as i128);
                    v30 = 0_i64;
                    v31 = 0_i64;
                    if ((v29 as i64) == 0_i64) {
                        { _block = CfgBlock::Labc2c4b9; continue; }
                    } else {
                        { _block = CfgBlock::Labc2c1c5; continue; }
                    }
                }
                _block = CfgBlock::Labc2c205;
                continue;
            }
            CfgBlock::Labc2c205 => {
                v37 = ((v32 as i64) as i128);
                v38 = 0_i64;
                if ((v16 as i64) < (v29 as i64)) {
                    v42 = 0_i64;
                    v37 = ((v32 as i64) as i128);
                    v38 = 0_i64;
                    if (0_i64 != -1_i64) {
                        v37 = ((v32 as i64) as i128);
                        v38 = 0_i64;
                        // field: Material::specular ([f32; 4] @ +64)
                        if (0_i64 > (v15 as i64)) {
                            v43 = 0_i64;
                            v44 = (0_i64 as i32);
                            v37 = ((v45 as i64) as i128);
                            v38 = 0_i64;
                            if ((v44 as i64) == (v18 as i64)) {
                                v46 = (0_i64 as u64);
                                v39 = (v46 as i64);
                                v41 = v28;
                                v40 = a5;
                                if ((v46 as i64) <= (v15 as i64)) {
                                    v47 = v40;
                                    v48 = v41;
                                    v49 = v39;
                                    panic!("index out of bounds");
                                    return result2;
                                }
                                // field: Material::uv0 ([f32; 4] @ +32)
                                v50 = (0_i64 as u64);
                                // field: Frame::hemi_ground ([f32; 4] @ +432)
                                v51 = (0_i64 as u64);
                                // field: SceneNode::has_children (bool @ +416)
                                v52 = (0_i64 as i8);
                                v37 = ((v45 as i64) as i128);
                                v38 = 0_i64;
                                if ((v52 as i64) != 0_i64) {
                                    v53 = (0_i64 as i32);
                                    v54 = (0_i64 as i128);
                                    v55 = (0_i64 as i32);
                                    v56 = (0_i64 as i128);
                                    // field: Frame::sun_color ([f32; 4] @ +336)
                                    v57 = (0_i64 as i32);
                                    v58 = (0_i64 as i128);
                                    v59 = (0_i64 as i128);
                                    v60 = (0_i64 as i128);
                                    v61 = (0_i64 as i128);
                                    v62 = (0_i64 as i128);
                                    v63 = (0_i64 as i128);
                                    v64 = (0_i64 as i128);
                                    v65 = (0_i64 as i128);
                                    v66 = (0_i64 as i128);
                                    v67 = (0_i64 as i128);
                                    // __asm_ucomiss_97(__asm_addss(v67, v66), 0x3c23d70a);
                                    v37 = ((v45 as i64) as i128);
                                    v38 = 0_i64;
                                }
                            }
                        }
                    }
                }
                { _block = CfgBlock::Labc2c2a6; continue; }
                _block = CfgBlock::Labc2c315;
                continue;
            }
            CfgBlock::Labc2c315 => {
                v105 = v72;
                v106 = (v71 as u64);
                v94 = v105;
                if ((v106 as i64) < (v29 as i64)) {
                    v107 = 0_i64;
                    v94 = v105;
                    if (0_i64 != -1_i64) {
                        v94 = v105;
                        // field: Material::specular ([f32; 4] @ +64)
                        if (0_i64 > (v15 as i64)) {
                            v108 = (v18 as i64);
                            v94 = v108;
                            if (0_i64 == (v18 as i64)) {
                                v109 = (0_i64 as u64);
                                v39 = (v109 as i64);
                                v40 = v108;
                                if ((v109 as i64) <= (v15 as i64)) {
                                    panic!("index out of bounds");
                                }
                                // field: Material::uv0 ([f32; 4] @ +32)
                                v110 = 0_i64;
                                v94 = v108;
                                // field: SceneNode::has_children (bool @ +416)
                                if (0_i64 == 1_i64) {
                                    // *(int32_t *)(v110 + 328) = (int32_t)__asm_movss_94(v69);
                                    // *(int32_t *)(v110 + 332) = (int32_t)__asm_movss_94(v26);
                                    // field: Frame::sun_color ([f32; 4] @ +336) | *(int32_t *)(v110 + 336) = (int32_t)__asm_movss_94(v27);
                                    // *(char *)(v110 + 412) = 1;
                                    v94 = v108;
                                }
                            }
                        }
                    }
                }
                { _block = CfgBlock::Labc2c384; continue; }
                _block = CfgBlock::Labc2c1c5;
                continue;
            }
            CfgBlock::Labc2c1c5 => {
                v111 = 0_i64;
                v112 = 0_i64;
                if (0_i64 != -1_i64) {
                    // field: Frame::fog ([f32; 4] @ +288)
                    if (0_i64 == (v7 as i64)) {
                        { _block = CfgBlock::Labc2c205; continue; }
                    }
                }
                v113 = (v112.wrapping_add(296_i64));
                // v111++;
                v37 = ((v33 as i64) as i128);
                v38 = 0_i64;
                while (0_i64 != v113) {
                    v112 = v113;
                    if (0_i64 != -1_i64) {
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 == (v7 as i64)) {
                            { _block = CfgBlock::Labc2c205; continue; }
                        }
                    }
                    v113 = (v112.wrapping_add(296_i64));
                    // v111++;
                    v37 = ((v33 as i64) as i128);
                    v38 = 0_i64;
                }
                { _block = CfgBlock::Labc2c2a6; continue; }
                _block = CfgBlock::Labc2c4b9;
                continue;
            }
            CfgBlock::Labc2c4b9 => {
                v87 = 0_i64;
                v88 = (0_i64 as i32);
                v74 = ((v34 as i64) as i128);
                result3 = v30;
                { _block = CfgBlock::Labc2c4c8; continue; }
                _block = CfgBlock::Labc2c2a6;
                continue;
            }
            CfgBlock::Labc2c2a6 => {
                v68 = v38;
                v69 = ((v37 as i64) as i128);
                if ((v29 as i64) > (v16 as i64)) {
                    v70 = 0_i64;
                    if (0_i64 == -1_i64) {
                        { _block = CfgBlock::Labc2c2d4; continue; }
                    } else {
                        v71 = (v16 as i64);
                        v72 = a5;
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 != (v7 as i64)) {
                            { _block = CfgBlock::Labc2c2d4; continue; }
                        } else {
                            { _block = CfgBlock::Labc2c315; continue; }
                        }
                    }
                } else {
                    v34 = ((v69 as i64) as i128);
                    v30 = v68;
                    v31 = 0_i64;
                    if ((v29 as i64) == 0_i64) {
                        { _block = CfgBlock::Labc2c4b9; continue; }
                    } else {
                        { _block = CfgBlock::Labc2c2d4; continue; }
                    }
                }
                _block = CfgBlock::Labc2c4c8;
                continue;
            }
            CfgBlock::Labc2c4c8 => {
                v73 = ((v74 as i64) as i128);
                v75 = (0_i64 as i128);
                v76 = (0_i64 as i128);
                // __asm_xorps(v75, v75);
                v77 = (0_i64 as i128);
                v78 = (0_i64 as i32);
                if (0_i64 == ({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (v78 as i64).wrapping_rem(_d) } })) {
                    v82 = (0_i64 as i128);
                    v80 = (0_i64 as i128);
                    v81 = ((v82 as i64) as i128);
                    v79 = (0_i64 as i128);
                } else {
                    v83 = (0_i64 as i128);
                    v80 = (0_i64 as i128);
                    v81 = ((v83 as i64) as i128);
                    v79 = (0_i64 as i128);
                }
                // *(int32_t *)(a1 + (int64_t)&g44) = 1;
                v84 = 0_i64;
                // *(int32_t *)(a1 + (int64_t)&g45) = (int32_t)v84;
                v85 = 0_i64;
                // *(int32_t *)(a1 + (int64_t)&g46) = (int32_t)v85;
                v86 = 0_i64;
                // *(int32_t *)(a1 + (int64_t)&g47) = (int32_t)v86;
                // *(int64_t *)(a1 + (int64_t)&g48) = v87;
                // *(int32_t *)(a1 + (int64_t)&g49) = v88;
                if (result3 != 0_i64) {
                    if (0_i64 != 0_i64) {
                        // *(char *)(a1 + (int64_t)&g51) = 1;
                    }
                }
                return result3;
                _block = CfgBlock::Labc2c2d4;
                continue;
            }
            CfgBlock::Labc2c2d4 => {
                v89 = 0_i64;
                v90 = 0_i64;
                v91 = 0_i64;
                if (0_i64 != -1_i64) {
                    v71 = v91;
                    v72 = v90;
                    // field: Frame::fog ([f32; 4] @ +288)
                    if (0_i64 == (v7 as i64)) {
                        { _block = CfgBlock::Labc2c315; continue; }
                    }
                }
                v92 = (v90.wrapping_add(296_i64));
                v93 = (v91.wrapping_add(1_i64));
                v94 = v89;
                while (v89 != v92) {
                    v90 = v92;
                    v91 = v93;
                    if (0_i64 != -1_i64) {
                        v71 = v91;
                        v72 = v90;
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 == (v7 as i64)) {
                            { _block = CfgBlock::Labc2c315; continue; }
                        }
                    }
                    v92 = (v90.wrapping_add(296_i64));
                    v93 = (v91.wrapping_add(1_i64));
                    v94 = v89;
                }
                { _block = CfgBlock::Labc2c384; continue; }
                _block = CfgBlock::Labc2c384;
                continue;
            }
            CfgBlock::Labc2c384 => {
                if ((v29 as i64) > (v16 as i64)) {
                    v97 = 0_i64;
                    if (0_i64 == -1_i64) {
                        { _block = CfgBlock::Labc2c3ce; continue; }
                    } else {
                        v96 = v94;
                        v95 = v97;
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 != (v7 as i64)) {
                            { _block = CfgBlock::Labc2c3ce; continue; }
                        } else {
                            { _block = CfgBlock::Labc2c423; continue; }
                        }
                    }
                } else {
                    v87 = 4575657222473777152_i64;
                    v88 = (1065353216_i64 as i32);
                    v74 = ((v69 as i64) as i128);
                    result3 = v68;
                    if ((v29 as i64) == 0_i64) {
                        { _block = CfgBlock::Labc2c4c8; continue; }
                    } else {
                        { _block = CfgBlock::Labc2c3ce; continue; }
                    }
                }
                _block = CfgBlock::Labc2c3ce;
                continue;
            }
            CfgBlock::Labc2c3ce => {
                v98 = 0_i64;
                v99 = (0_i64 as u64);
                if (0_i64 != -1_i64) {
                    // field: Frame::fog ([f32; 4] @ +288)
                    if (0_i64 == (v7 as i64)) {
                        v87 = 4575657222473777152_i64;
                        v88 = (1065353216_i64 as i32);
                        v74 = ((v69 as i64) as i128);
                        result3 = v68;
                        if ((v99 as i64) >= (v29 as i64)) {
                            { _block = CfgBlock::Labc2c4c8; continue; }
                        } else {
                            v100 = 0_i64;
                            v96 = v98;
                            v95 = v100;
                            v87 = 4575657222473777152_i64;
                            v88 = (1065353216_i64 as i32);
                            v74 = ((v69 as i64) as i128);
                            result3 = v68;
                            if (0_i64 == -1_i64) {
                                { _block = CfgBlock::Labc2c4c8; continue; }
                            } else {
                                { _block = CfgBlock::Labc2c423; continue; }
                            }
                        }
                    }
                }
                v101 = (v98.wrapping_add(296_i64));
                v102 = ((v99 as i64).wrapping_add(1_i64));
                v87 = 4575657222473777152_i64;
                v88 = (1065353216_i64 as i32);
                v74 = ((v69 as i64) as i128);
                result3 = v68;
                while (0_i64 != v101) {
                    v98 = v101;
                    v99 = (v102 as u64);
                    if (0_i64 != -1_i64) {
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 == (v7 as i64)) {
                            v87 = 4575657222473777152_i64;
                            v88 = (1065353216_i64 as i32);
                            v74 = ((v69 as i64) as i128);
                            result3 = v68;
                            if ((v99 as i64) >= (v29 as i64)) {
                                { _block = CfgBlock::Labc2c4c8; continue; }
                            } else {
                                v100 = 0_i64;
                                v96 = v98;
                                v95 = v100;
                                v87 = 4575657222473777152_i64;
                                v88 = (1065353216_i64 as i32);
                                v74 = ((v69 as i64) as i128);
                                result3 = v68;
                                if (0_i64 == -1_i64) {
                                    { _block = CfgBlock::Labc2c4c8; continue; }
                                } else {
                                    { _block = CfgBlock::Labc2c423; continue; }
                                }
                            }
                        }
                    }
                    v101 = (v98.wrapping_add(296_i64));
                    v102 = ((v99 as i64).wrapping_add(1_i64));
                    v87 = 4575657222473777152_i64;
                    v88 = (1065353216_i64 as i32);
                    v74 = ((v69 as i64) as i128);
                    result3 = v68;
                }
                { _block = CfgBlock::Labc2c4c8; continue; }
                _block = CfgBlock::Labc2c423;
                continue;
            }
            CfgBlock::Labc2c423 => {
                v87 = 4575657222473777152_i64;
                v88 = (1065353216_i64 as i32);
                v74 = ((v69 as i64) as i128);
                result3 = v68;
                // field: Material::specular ([f32; 4] @ +64)
                if (0_i64 > (v15 as i64)) {
                    v87 = 4575657222473777152_i64;
                    v88 = (1065353216_i64 as i32);
                    v74 = ((v69 as i64) as i128);
                    result3 = v68;
                    if (0_i64 != (v18 as i64)) {
                        { _block = CfgBlock::Labc2c4c8; continue; }
                    } else {
                        v103 = (0_i64 as u64);
                        v39 = (v103 as i64);
                        v41 = v95;
                        v40 = v96;
                        if ((v103 as i64) <= (v15 as i64)) {
                            panic!("index out of bounds");
                        }
                        // field: Material::uv0 ([f32; 4] @ +32)
                        v104 = 0_i64;
                        v87 = 4575657222473777152_i64;
                        v88 = (1065353216_i64 as i32);
                        v74 = ((v69 as i64) as i128);
                        result3 = v68;
                        // field: SceneNode::has_children (bool @ +416)
                        if (0_i64 != 1_i64) {
                            { _block = CfgBlock::Labc2c4c8; continue; }
                        } else {
                            v87 = 4575657222473777152_i64;
                            v88 = (1065353216_i64 as i32);
                            v74 = ((v69 as i64) as i128);
                            result3 = v68;
                            // field: CFrag::base ([f32; 3] @ +208)
                            if (0_i64 != 4_i64) {
                                { _block = CfgBlock::Labc2c4c8; continue; }
                            } else {
                                if ((v103 as i64) != 0_i64) {
                                    // *(int32_t *)(v104 + 252) = *(int32_t *)(a2 + 12);
                                    // *(int64_t *)(v104 + 244) = *(int64_t *)(a2 + 4);
                                }
                                if (a3 == 1_i64) {
                                    // field: Frame::cam_pos ([f32; 4] @ +256) | *(int32_t *)(v104 + 256) = (int32_t)__asm_movss_94(__asm_movss((int32_t)v2));
                                }
                                v34 = ((v69 as i64) as i128);
                                v30 = v68;
                                v31 = (v104.wrapping_add(244_i64));
                                { _block = CfgBlock::Labc2c4b9; continue; }
                            }
                        }
                    }
                } else {
                    { _block = CfgBlock::Labc2c4c8; continue; }
                }
                break;
            }
        }
    }
    0_i64
}

// evidence=retdec-exact | addr=0xc2c5b0 | size=215B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c2c5b0(a1: u64, a2: u64, a3: *const u32, a4: u8) {
    use self::panic_oob_scene as sub_172658;

    let mut v4: u64 = *((a3 as *const u16).add(4)) as u64;
    let mut found = false;
    if a2 <= v4 {
        if a2 == 0 {
            return;
        }
    } else if *((a1 as *const u8).add((296 * v4) as usize) as *const i64) != -1
        && *((a1 as *const u8).add((296 * v4 + 288) as usize) as *const u16) == v4 as u16
    {
        if v4 >= a2 {
            return;
        }
        found = true;
    }
    if !found {
        let mut v5: u64;
        let mut v6: u64;
        v5 = 0;
        v6 = 0;
        while *((a1 as *const u8).add(v6 as usize) as *const i64) == -1
            || *((a1 as *const u8).add(v6 as usize + 288) as *const u16) != v4 as u16
        {
            v5 += 1;
            v6 += 296;
            if 296 * a2 == v6 {
                return;
            }
        }
        v4 = v5;
        if v5 >= a2 {
            return;
        }
    }
    let v7 = 296 * v4;
    if *((a1 as *const u8).add(v7 as usize) as *const i64) != -1 {
        let v8 = (v7 + a1) as *const u64;
        let v9 = *a3 as u64;
        if *v8.add(8) > v9
            && *(((*v8.add(7) as *const u8).add((4 * v9) as usize)) as *const u32) == *a3.add(1)
        {
            let v10 = *v8.add(5);
            if v10 <= v9 {
                sub_172658(v9, v10, 0x31BED80);
            }
            let v11 = *v8.add(4) as *mut u8;
            let v12 = (432 * v9) as usize;
            if *v11.add(v12 + 416) == 1 {
                let v13 = v11.add(v12);
                if *(v13.add(208) as *const i32) == 4 {
                    *v13.add(292) = a4;
                }
            }
        }
    }
}

#[inline]
unsafe fn grow_raw_handle12_vec(hdr: *mut u64) {
    let old_cap = *hdr as usize;
    let old_ptr = *hdr.add(1) as *mut u8;
    let new_cap = if old_cap == 0 {
        4
    } else {
        old_cap.checked_mul(2).expect("capacity overflow")
    };
    let new_bytes = new_cap.checked_mul(12).expect("capacity overflow");
    let new_layout = std::alloc::Layout::from_size_align(new_bytes, 4).expect("invalid layout");
    let new_ptr = if old_cap == 0 {
        std::alloc::alloc(new_layout)
    } else {
        let old_bytes = old_cap.checked_mul(12).expect("capacity overflow");
        let old_layout = std::alloc::Layout::from_size_align(old_bytes, 4).expect("invalid layout");
        std::alloc::realloc(old_ptr, old_layout, new_bytes)
    };
    if new_ptr.is_null() {
        panic_oom_scene(4, new_bytes);
    }
    *hdr = new_cap as u64;
    *hdr.add(1) = new_ptr as u64;
}

#[inline]
unsafe fn raw_free_handle12(ptr: *mut u8, cap: usize) {
    if cap == 0 || ptr.is_null() {
        return;
    }
    let bytes = cap.checked_mul(12).expect("capacity overflow");
    let layout = std::alloc::Layout::from_size_align(bytes, 4).expect("invalid layout");
    std::alloc::dealloc(ptr, layout);
}

// evidence=retdec-exact | addr=0xc4a720 | size=574B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c4a720(a1: *mut u8, a2: *const i32) {
    use self::grow_raw_handle12_vec as sub_1ba550;
    use self::panic_oob_scene as sub_172658;
    use self::raw_free_handle12 as free;

    let mut hdr: [u64; 3] = [0, 4, 0];
    let v2 = *(a1.add(2144) as *const u64);
    if v2 != 0 {
        let v3 = a1;
        let mut v4 = *(a1.add(2136) as *const *mut u8);
        let v5 = v4.add((80 * v2) as usize);
        let v6 = *a2;
        let v7 = *a2.add(1);
        let v8 = *(a2 as *const i16).add(4);
        let mut v9 = 4usize as *mut u32;
        let mut v10: usize = 0;
        'outer: loop {
            v4 = v4.add(80);
            while *(v4.sub(32) as *const i32) != v6
                || *(v4.sub(28) as *const i32) != v7
                || *(v4.sub(24) as *const i16) != v8
            {
                let done = v4 == v5;
                v4 = v4.add(80);
                if done {
                    break 'outer;
                }
            }
            *v4.sub(80).add(72) = 1;
            let v32 = *(v4.sub(80).add(68) as *const i32);
            let v31 = core::ptr::read_unaligned(v4.sub(80).add(60) as *const i64);
            if v10 == hdr[0] as usize {
                sub_1ba550(hdr.as_mut_ptr());
                v9 = hdr[1] as *mut u32;
            }
            let v12 = 3 * v10;
            *v9.add(v12 + 2) = v32 as u32;
            core::ptr::write_unaligned(v9.add(v12) as *mut i64, v31);
            v10 += 1;
            hdr[2] = v10 as u64;
            if v4 == v5 {
                break;
            }
        }
        let v13 = hdr[0] as usize;
        let v14 = hdr[1] as *mut u8;
        if v10 != 0 {
            let v15 = *(v3.add(11264) as *const u64);
            if v15 != 0 {
                let v16 = v14.add(12 * v10);
                let v17 = *(v3.add(11256) as *const *mut u8);
                let mut v18 = v14;
                while v18 != v16 {
                    let v19 = *(v18 as *const u32) as u64;
                    let mut v20 = *(v18 as *const u16).add(4) as u64;
                    let mut found = true;
                    if v15 <= v20
                        || *(v17.add((296 * v20) as usize) as *const i64) == -1
                        || *(v17.add((296 * v20 + 288) as usize) as *const u16) != v20 as u16
                    {
                        let mut v21: u64 = 0;
                        let mut v22: u64 = 0;
                        found = false;
                        while v21 != 296 * v15 {
                            if *(v17.add(v21 as usize) as *const i64) != -1
                                && *(v17.add(v21 as usize + 288) as *const u16) == v20 as u16
                            {
                                v20 = v22;
                                found = true;
                                break;
                            }
                            v22 += 1;
                            v21 += 296;
                        }
                    }
                    if found && v20 < v15 {
                        let v23 = 296 * v20;
                        if *(v17.add(v23 as usize) as *const i64) != -1 {
                            let v24 = v17.add(v23 as usize) as *const u64;
                            if *v24.add(8) > v19
                                && *((*v24.add(7) as *const u8).add((4 * v19) as usize)
                                    as *const i32)
                                    == *(v18.add(4) as *const i32)
                            {
                                let v25 = *v24.add(5);
                                if v25 <= v19 {
                                    sub_172658(v19, v25, 0x31BED80);
                                }
                                let v26 = *v24.add(4) as *mut u8;
                                let v27 = 432 * v19;
                                if *v26.add((v27 + 416) as usize) != 0 {
                                    *v26.add((v27 + 405) as usize) = 1;
                                }
                            }
                        }
                    }
                    v18 = v18.add(12);
                }
            }
        }
        if v13 != 0 {
            free(v14, v13);
        }
    }
}

// evidence=retdec-exact | addr=0xc4b490 | size=227B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c4b490(a1: u64, a2: u64, a3: *const u32, a4: f32, a5: f32, a6: f32) {
    use self::panic_oob_scene as sub_172658;

    let mut v6: u64 = *((a3 as *const u16).add(4)) as u64;
    let mut found = false;
    if a2 <= v6 {
        if a2 == 0 {
            return;
        }
    } else if *((a1 as *const u8).add((296 * v6) as usize) as *const i64) != -1
        && *((a1 as *const u8).add((296 * v6 + 288) as usize) as *const u16) == v6 as u16
    {
        if v6 >= a2 {
            return;
        }
        found = true;
    }
    if !found {
        let mut v7: u64;
        let mut v8: u64;
        v7 = 0;
        v8 = 0;
        while *((a1 as *const u8).add(v8 as usize) as *const i64) == -1
            || *((a1 as *const u8).add(v8 as usize + 288) as *const u16) != v6 as u16
        {
            v7 += 1;
            v8 += 296;
            if 296 * a2 == v8 {
                return;
            }
        }
        v6 = v7;
        if v7 >= a2 {
            return;
        }
    }
    let v9 = 296 * v6;
    if *((a1 as *const u8).add(v9 as usize) as *const i64) != -1 {
        let v10 = (v9 + a1) as *const u64;
        let v11 = *a3 as u64;
        if *v10.add(8) > v11
            && *(((*v10.add(7) as *const u8).add((4 * v11) as usize)) as *const u32) == *a3.add(1)
        {
            let v12 = *v10.add(5);
            if v12 <= v11 {
                sub_172658(v11, v12, 0x31BED80);
            }
            let v13 = *v10.add(4) as *mut u8;
            let v14 = (432 * v11) as usize;
            if *v13.add(v14 + 416) == 1 {
                let v15 = v13.add(v14);
                *(v15.add(352) as *mut f32) = a4;
                *(v15.add(356) as *mut f32) = a5;
                *(v15.add(360) as *mut f32) = a6;
                *v15.add(412) = 1;
            }
        }
    }
}

// evidence=retdec-exact | addr=0xc4b580 | size=271B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c4b580(a1: i64, a2: u64, a3: i64, a4: u64, a5: u64, a6: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: u16 = 0_u16;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: i32 = 0_i32;
    let mut v14: u64 = 0_u64;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v2: u64 = 0_u64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[derive(Copy, Clone)]
    enum CfgBlock {
        Entry,
        Labc4b5b8,
        Labc4b607,
        Labc4b64d,
        Labc4b66c,
    }
    let mut _block = CfgBlock::Entry;
    let mut _steps: u32 = 0;
    loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break; }
        match _block {
            CfgBlock::Entry => {
                v1 = (0_i64 as u16);
                v2 = ((v1 as i64) as u64);
                if ((v2 as i64) < (a2 as i64)) {
                    v5 = 0_i64;
                    if (0_i64 == -1_i64) {
                        { _block = CfgBlock::Labc4b5b8; continue; }
                    } else {
                        v4 = v5;
                        v3 = v5;
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 != (v1 as i64)) {
                            { _block = CfgBlock::Labc4b5b8; continue; }
                        } else {
                            { _block = CfgBlock::Labc4b607; continue; }
                        }
                    }
                } else {
                    if ((a2 as i64) == 0_i64) {
                        return result;
                    }
                    { _block = CfgBlock::Labc4b5b8; continue; }
                }
                _block = CfgBlock::Labc4b5b8;
                continue;
            }
            CfgBlock::Labc4b5b8 => {
                v6 = 0_i64;
                v7 = 0_i64;
                v8 = (v6.wrapping_add(a1));
                if (0_i64 != -1_i64) {
                    // field: Frame::fog ([f32; 4] @ +288)
                    if (0_i64 == (v1 as i64)) {
                        if (v7 >= (a2 as i64)) {
                            return result;
                        }
                        v9 = 0_i64;
                        v4 = v7;
                        v3 = v9;
                        if (0_i64 == -1_i64) {
                            return result;
                        }
                        { _block = CfgBlock::Labc4b607; continue; }
                    }
                }
                v10 = (v6.wrapping_add(296_i64));
                v11 = (v7.wrapping_add(1_i64));
                v6 = v10;
                while (0_i64 != v10) {
                    v7 = v11;
                    v8 = (v6.wrapping_add(a1));
                    if (0_i64 != -1_i64) {
                        // field: Frame::fog ([f32; 4] @ +288)
                        if (0_i64 == (v1 as i64)) {
                            if (v7 >= (a2 as i64)) {
                                return result;
                            }
                            v9 = 0_i64;
                            v4 = v7;
                            v3 = v9;
                            if (0_i64 == -1_i64) {
                                return result;
                            }
                            { _block = CfgBlock::Labc4b607; continue; }
                        }
                    }
                    v10 = (v6.wrapping_add(296_i64));
                    v11 = (v7.wrapping_add(1_i64));
                    v6 = v10;
                }
                return result;
                _block = CfgBlock::Labc4b607;
                continue;
            }
            CfgBlock::Labc4b607 => {
                v12 = (0_i64 as u64);
                // field: Material::specular ([f32; 4] @ +64)
                if (0_i64 <= (v12 as i64)) {
                    return result;
                }
                v13 = (0_i64 as i32);
                if ((v13 as i64) != 0_i64) {
                    return result;
                }
                v14 = (0_i64 as u64);
                if ((v14 as i64) <= (v12 as i64)) {
                    panic!("index out of bounds");
                }
                // field: Material::uv0 ([f32; 4] @ +32)
                v15 = 0_i64;
                // field: SceneNode::has_children (bool @ +416)
                if (0_i64 != 1_i64) {
                    return result;
                }
                if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (a4 as i64).wrapping_rem(_d) } }) == 0_i64) {
                    v21 = (0_i64 as i128);
                    v22 = (0_i64 as i128);
                    v17 = ((v21 as i64) as i128);
                    v19 = ((v22 as i64) as i128);
                    v18 = ((v21 as i64) as i128);
                    v20 = ((v22 as i64) as i128);
                    if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (a5 as i64).wrapping_rem(_d) } }) != 0_i64) {
                        { _block = CfgBlock::Labc4b64d; continue; }
                    } else {
                        { _block = CfgBlock::Labc4b66c; continue; }
                    }
                } else {
                    v23 = (0_i64 as i128);
                    v19 = ((v23 as i64) as i128);
                    v20 = ((v23 as i64) as i128);
                    if (({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (a5 as i64).wrapping_rem(_d) } }) == 0_i64) {
                        { _block = CfgBlock::Labc4b66c; continue; }
                    } else {
                        { _block = CfgBlock::Labc4b64d; continue; }
                    }
                }
                _block = CfgBlock::Labc4b64d;
                continue;
            }
            CfgBlock::Labc4b64d => {
                // __asm_movaps(v17);
                // __asm_movaps(v19);
                return 0_i64;
                _block = CfgBlock::Labc4b66c;
                continue;
            }
            CfgBlock::Labc4b66c => {
                // __asm_movss(*(int32_t *)(v15 + 348));
                // __asm_movaps(v18);
                // __asm_movaps(v20);
                return 0_i64;
                break;
            }
        }
    }
    0_i64
}

// evidence=native-exact | addr=0xc52250 | size=7138B | source=crates/kr-render/src/scene.rs:470 | panic_locs=1
pub fn sub_c52250() {
    todo!()
}

// evidence=native-exact | addr=0xc53e40 | size=372B | source=crates/kr-render/src/scene.rs:470 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c53e40(a1: *mut u8, a2: *mut u64) -> u64 {
    use self::panic_oob_scene as sub_172658;

    let mut result: u64 = 0;
    let a2_bytes = a2 as *const u8;
    let v5 = *a2.add(5) as *const *const u64;
    let mut v6 = *a2.add(4);
    let mut v7 = *a2 as *const u8;
    let mut v8 = *(a2_bytes.add(8) as *const *const u8);
    let mut ebx = *((a2_bytes.add(24)) as *const u16) as u32;
    let mut v10: i32 = 0;
    while v6 != 0 {
        if (ebx as u16) == 0 {
            loop {
                let mut mask: u32 = 0;
                for lane in 0..16usize {
                    let b = *v8.add(lane);
                    if (b & 0x80) != 0 {
                        mask |= 1u32 << lane;
                    }
                }
                v7 = v7.sub(768);
                v8 = v8.add(16);
                ebx = (!mask) & 0xFFFF;
                if (ebx as u16) != 0 {
                    break;
                }
            }
            *a2.add(1) = v8 as u64;
            *a2 = v7 as u64;
        }
        let rcx = (ebx as u16).trailing_zeros() as usize;
        ebx &= ebx - 1;
        *((a2 as *mut u8).add(24) as *mut u16) = ebx as u16;
        let v12 = v7.sub(48 * rcx);
        v6 -= 1;
        *a2.add(4) = v6;
        let v5_ptr = *v5 as *const u8;
        let v13 = *(v5_ptr.add(8) as *const *const u8);
        let v14 = *(v5_ptr.add(16) as *const u64);
        let mut v15 = *(v12.sub(16) as *const u16) as u64;
        let mut found = true;
        if v14 <= v15
            || *(v13.add((296 * v15) as usize) as *const i64) == -1
            || *(v13.add((296 * v15 + 288) as usize) as *const u16) != v15 as u16
        {
            if v14 == 0 {
                found = false;
            } else {
                let mut v16: u64 = 0;
                let mut v17: u64 = 0;
                found = false;
                while v16 != 296 * v14 {
                    if *(v13.add(v16 as usize) as *const i64) != -1
                        && *(v13.add(v16 as usize + 288) as *const u16) == v15 as u16
                    {
                        v15 = v17;
                        found = true;
                        break;
                    }
                    v17 += 1;
                    v16 += 296;
                }
            }
        }
        if found && v15 < v14 {
            let v18 = 296 * v15;
            if *(v13.add(v18 as usize) as *const i64) != -1 {
                let v19 = v13.add(v18 as usize) as *const u64;
                let v20 = *(v12.sub(24) as *const u32) as u64;
                if *v19.add(8) > v20
                    && *((*v19.add(7) as *const u8).add((4 * v20) as usize) as *const i32)
                        == *(v12.sub(20) as *const i32)
                {
                    if *v19.add(5) <= v20 {
                        sub_172658(v20, *v19.add(5), 0x31BED80);
                    }
                    let base = *v19.add(4) as *const u8;
                    result = 432 * v20;
                    if *base.add((result + 416) as usize) != 0 {
                        continue;
                    }
                }
            }
        }
        result = core::ptr::read_unaligned(v12.sub(12) as *const u64);
        core::ptr::write_unaligned(a1.add(4) as *mut u64, result);
        v10 = 1;
        break;
    }
    *(a1 as *mut i32) = v10;
    result
}

// evidence=native-exact | addr=0xc62960 | size=318B | source=crates/kr-render/src/scene.rs:470 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c62960(a1: *mut u8, a2: *const u32, a3: f32, a4: f32, a5: f32) {
    use self::panic_oob_scene as sub_172658;

    let v5 = *a2 as u64;
    let v6 = *a2.add(1);
    let mut v7 = *((a2 as *const u16).add(4)) as u64;
    let v8 = *(a1.add(11256) as *const u64) as *const u8;
    let v9 = *(a1.add(11264) as *const u64);
    let mut found = false;
    if v9 <= v7 {
        if v9 == 0 {
            return;
        }
    } else if *(v8.add((296 * v7) as usize) as *const i64) != -1
        && *(v8.add((296 * v7 + 288) as usize) as *const u16) == v7 as u16
    {
        if v7 >= v9 {
            return;
        }
        found = true;
    }
    if !found {
        let mut v10: u64;
        let mut v11: u64;
        v10 = 0;
        v11 = 0;
        while *(v8.add(v11 as usize) as *const i64) == -1
            || *(v8.add(v11 as usize + 288) as *const u16) != v7 as u16
        {
            v10 += 1;
            v11 += 296;
            if 296 * v9 == v11 {
                return;
            }
        }
        v7 = v10;
        if v10 >= v9 {
            return;
        }
    }
    let v12 = 296 * v7;
    if *(v8.add(v12 as usize) as *const i64) != -1 {
        let v13 = v8.add(v12 as usize) as *const u64;
        if *v13.add(8) > v5
            && *((*v13.add(7) as *const u8).add((4 * v5) as usize) as *const u32) == v6
        {
            let v14 = *v13.add(5);
            if v14 <= v5 {
                sub_172658(v5, v14, 0x31BED80);
            }
            let v15 = *v13.add(4) as *mut u8;
            if *v15.add((432 * v5 + 416) as usize) == 1 {
                let v16 = v15.add((432 * v5) as usize);
                let v17 = *v16.add(410);
                if v17 == 1 {
                    *v16.add(410) = 0;
                }
                *v16.add(412) = 1;
                *(v16.add(328) as *mut f32) = a3;
                *(v16.add(332) as *mut f32) = a4;
                *(v16.add(336) as *mut f32) = a5;
                if v17 != 0
                    && *(a1.add(256) as *const u64) > v5
                    && *((*((a1.add(248)) as *const *const u8)).add(v5 as usize)) == 1
                {
                    *a1.add(6474) = 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod batch_scene_lift_tests_2 {
    use super::*;

    #[test]
    fn test_c62960_sets_node_pos_and_dirty_flags() {
        let mut scenes = vec![0u8; 296];
        let mut nodes = vec![0u8; 432];
        let gens: [u32; 1] = [17];
        let watch: [u8; 1] = [1];
        nodes[416] = 1;
        nodes[410] = 1;
        unsafe {
            let s0_q = scenes.as_mut_ptr() as *mut u64;
            *s0_q.add(4) = nodes.as_mut_ptr() as u64;
            *s0_q.add(5) = 1;
            *s0_q.add(7) = gens.as_ptr() as u64;
            *s0_q.add(8) = 1;

            let mut r = vec![0u8; 11272];
            *(r.as_mut_ptr().add(248) as *mut u64) = watch.as_ptr() as u64;
            *(r.as_mut_ptr().add(256) as *mut u64) = 1;
            *(r.as_mut_ptr().add(11256) as *mut u64) = scenes.as_ptr() as u64;
            *(r.as_mut_ptr().add(11264) as *mut u64) = 1;

            #[repr(C)]
            struct Handle {
                idx: u32,
                gen_id: u32,
                scene_id: u16,
                _pad: u16,
            }
            let h = Handle { idx: 0, gen_id: 17, scene_id: 0, _pad: 0 };
            sub_c62960(r.as_mut_ptr(), &h as *const Handle as *const u32, 1.0, 2.0, 3.0);
            assert_eq!(nodes[410], 0);
            assert_eq!(nodes[412], 1);
            assert_eq!(*(nodes.as_ptr().add(328) as *const f32), 1.0);
            assert_eq!(*(nodes.as_ptr().add(332) as *const f32), 2.0);
            assert_eq!(*(nodes.as_ptr().add(336) as *const f32), 3.0);
            assert_eq!(r[6474], 1);
        }
    }
}

#[inline(never)]
fn panic_oob_scene(idx: u64, len: u64, _loc: usize) -> ! {
    panic!("scene index out of bounds: the len is {} but the index is {}", len, idx);
}

const IDENTITY_MAT4_F32: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0,
    0.0, 0.0, 0.0, 1.0,
];

// evidence=native-exact | addr=0xc7cb40 | size=145B | source=crates/kr-render/src/scene.rs:470 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c7cb40(a1: *mut [f32; 16], a2: *const u64, a3: u32, a4: i32) -> u64 {
    use self::panic_oob_scene as sub_172658;

    let mut result: u64 = a3 as u64;
    if *a2.add(8) <= a3 as u64
        || *(((*a2.add(7) as *const u8).add((4 * (a3 as u64)) as usize)) as *const i32) != a4
    {
        a1.write_unaligned(IDENTITY_MAT4_F32);
        return result;
    }
    let v5 = *a2.add(5);
    if v5 <= a3 as u64 {
        sub_172658(a3 as u64, v5, 0x31BED80);
    }
    let v6 = *a2.add(4) as *const u8;
    result = 432 * (a3 as u64);
    if *v6.add(result as usize + 416) == 1 {
        let v7 = v6.add(result as usize) as *const u128;
        let v8 = v7.add(4).read_unaligned();
        let v9 = v7.add(5).read_unaligned();
        let v10 = v7.add(6).read_unaligned();
        let out_f32 = a1 as *mut f32;
        (out_f32.add(12) as *mut u128).write_unaligned(v7.add(7).read_unaligned());
        (out_f32.add(8) as *mut u128).write_unaligned(v10);
        (out_f32.add(4) as *mut u128).write_unaligned(v9);
        (out_f32 as *mut u128).write_unaligned(v8);
    } else {
        a1.write_unaligned(IDENTITY_MAT4_F32);
    }
    result
}

// evidence=native-exact | addr=0xc7cc10 | size=75B | source=crates/kr-render/src/scene.rs:470 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c7cc10(a1: *const u64, a2: u32, a3: i32) -> u64 {
    use self::panic_oob_scene as sub_172658;

    let v4 = a2 as u64;
    if *a1.add(8) <= a2 as u64
        || *(((*a1.add(7) as *const u8).add((4 * (a2 as u64)) as usize)) as *const i32) != a3
    {
        return 0;
    }
    let v5 = *a1.add(5);
    if v5 <= v4 {
        sub_172658(v4, v5, 0x31BED80);
    }
    let v6 = *a1.add(4);
    let result: u64 = 0;
    if *((v6 as *const u8).add((432 * v4 + 416) as usize)) != 0 {
        return v6 + 432 * v4;
    }
    result
}

// evidence=native-exact | addr=0xc7cf70 | size=1099B | source=crates/kr-render/src/scene.rs:470 | panic_locs=1
pub fn sub_c7cf70() {
    todo!()
}

// evidence=native-exact | addr=0xc7d3c0 | size=147B | source=crates/kr-render/src/scene.rs:470 | panic_locs=2
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c7d3c0(a1: *mut u8, a2: *const u8, a3: u32, a4: i32) {
    use self::panic_oob_scene as sub_172658;

    let v4 = *(a2.add(64) as *const u64);
    let v5 = a3 as u64;
    let mut v6: i32;
    v6 = 0;
    if v4 > v5 {
        let v7 = *(a2.add(56) as *const *const u8);
        if *(v7.add((4 * v5) as usize) as *const i32) == a4 {
            if *(a2.add(40) as *const u64) <= v5 {
                sub_172658(v5, *(a2.add(40) as *const u64), 0x31BED80);
            }
            let v8 = *(a2.add(32) as *const *const u8);
            let v9 = (432 * v5) as usize;
            if *v8.add(v9 + 416) == 1 {
                let v10 = *(v8.add(v9 + 364) as *const u32) as u64;
                if v10 != 0xFFFFFFFF {
                    if v4 <= v10 {
                        sub_172658(v10, *(a2.add(64) as *const u64), 0x31D38D0);
                    }
                    let v11 = *(v7.add((4 * v10) as usize) as *const i32);
                    let v12 = *(a2.add(288) as *const i16);
                    *(a1.add(4) as *mut u32) = v10 as u32;
                    *(a1.add(8) as *mut i32) = v11;
                    *(a1.add(12) as *mut i16) = v12;
                    v6 = 1;
                }
            }
        }
    }
    *(a1 as *mut i32) = v6;
}

// evidence=native-exact | addr=0xc7d460 | size=83B | source=crates/kr-render/src/scene.rs:470 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c7d460(a1: *const u64, a2: u32, a3: i32) -> *const u64 {
    use self::panic_oob_scene as sub_172658;

    let v3 = a2 as u64;
    if *a1.add(8) > a2 as u64
        && *(((*a1.add(7) as *const u8).add((4 * (a2 as u64)) as usize)) as *const i32) == a3
    {
        let v4 = *a1.add(5);
        if v4 <= v3 {
            sub_172658(v3, v4, 0x31BED80);
        }
    }
    a1
}

#[cfg(test)]
mod scene_node_tests {
    use super::*;

    #[test]
    fn test_c7cb40_c7cc10_c7d3c0_c7d460_node_lookups() {
        let mut nodes = vec![0u8; 432 * 2];
        let gens: [i32; 2] = [7, 11];
        // Mark node 0 active, parent = 1, matrix at +64..+128
        nodes[416] = 1;
        unsafe {
            *(nodes.as_mut_ptr().add(364) as *mut u32) = 1;
            let mat_ptr = nodes.as_mut_ptr().add(64) as *mut f32;
            for i in 0..16 {
                *mat_ptr.add(i) = (i + 1) as f32;
            }
        }
        let mut scene = [0u64; 40];
        scene[4] = nodes.as_ptr() as u64;
        scene[5] = 2;
        scene[7] = gens.as_ptr() as u64;
        scene[8] = 2;
        unsafe {
            *(scene.as_mut_ptr() as *mut u8).add(288) = 9;
            // sub_c7d460 validates generation and returns scene ptr
            assert_eq!(sub_c7d460(scene.as_ptr(), 0, 7), scene.as_ptr());

            // sub_c7cc10 returns pointer to active node 0, 0 for wrong gen
            assert_eq!(sub_c7cc10(scene.as_ptr(), 0, 7), nodes.as_ptr() as u64);
            assert_eq!(sub_c7cc10(scene.as_ptr(), 0, 99), 0);

            // sub_c7cb40 copies mat4 for active node, identity for inactive node 1
            let mut out_mat = [0.0f32; 16];
            sub_c7cb40(&mut out_mat, scene.as_ptr(), 0, 7);
            assert_eq!(out_mat[0], 1.0);
            assert_eq!(out_mat[15], 16.0);
            sub_c7cb40(&mut out_mat, scene.as_ptr(), 1, 11);
            assert_eq!(out_mat, IDENTITY_MAT4_F32);

            // sub_c7d3c0 resolves parent handle (idx=1, gen=11, scene_id=9)
            let mut parent_out = [0u8; 16];
            sub_c7d3c0(parent_out.as_mut_ptr(), scene.as_ptr() as *const u8, 0, 7);
            assert_eq!(*(parent_out.as_ptr() as *const i32), 1);
            assert_eq!(*(parent_out.as_ptr().add(4) as *const u32), 1);
            assert_eq!(*(parent_out.as_ptr().add(8) as *const i32), 11);
            assert_eq!(*(parent_out.as_ptr().add(12) as *const i16), 9);
        }
    }
}

// evidence=retdec-exact | addr=0xccf430 | size=217B | source=crates/kr-render/src/scene.rs:470
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_ccf430(a1: u64, a2: u64, a3: *const u32) -> u64 {
    use self::panic_oob_scene as sub_172658;

    let mut v3: u64 = *((a3 as *const u16).add(4)) as u64;
    let mut found = false;
    if a2 <= v3 {
        if a2 == 0 {
            return 0;
        }
    } else if *((a1 as *const u8).add((296 * v3) as usize) as *const i64) != -1
        && *((a1 as *const u8).add((296 * v3 + 288) as usize) as *const u16) == v3 as u16
    {
        if v3 < a2 {
            found = true;
        } else {
            return 0;
        }
    }
    let mut result: u64;
    if !found {
        result = 0;
        let mut v5: u64;
        let mut v6: u64;
        v5 = 0;
        v6 = 0;
        while *((a1 as *const u8).add(v5 as usize) as *const i64) == -1
            || *((a1 as *const u8).add(v5 as usize + 288) as *const u16) != v3 as u16
        {
            v6 += 1;
            v5 += 296;
            if 296 * a2 == v5 {
                return result;
            }
        }
        v3 = v6;
        if v6 >= a2 {
            return 0;
        }
    }
    if *((a1 as *const u8).add((296 * v3) as usize) as *const i64) == -1 {
        return 0;
    }
    let v7 = (296 * v3 + a1) as *const u64;
    let v8 = *a3 as u64;
    if *v7.add(8) <= v8
        || *(((*v7.add(7) as *const u8).add((4 * v8) as usize)) as *const u32) != *a3.add(1)
    {
        return 0;
    }
    let v9 = *v7.add(5);
    if v9 <= v8 {
        sub_172658(v8, v9, 0x31BED80);
    }
    let v10 = *v7.add(4);
    let v11 = 432 * v8;
    result = 0;
    if *((v10 as *const u8).add((v11 + 416) as usize)) != 0 {
        return v10 + v11;
    }
    result
}

#[cfg(test)]
mod scene_handle_tests {
    use super::*;

    #[test]
    fn test_ccf430_c2bf80_c2c5b0_scene_handle_ops() {
        let mut scenes = vec![0u8; 296 * 2];
        let mut nodes = vec![0u8; 432];
        let gens: [u32; 1] = [13];
        nodes[416] = 1;
        unsafe {
            *(nodes.as_mut_ptr().add(208) as *mut i32) = 4;
            let s1 = scenes.as_mut_ptr().add(296);
            *(s1.add(288) as *mut u16) = 1;
            let s1_q = s1 as *mut u64;
            *s1_q.add(4) = nodes.as_mut_ptr() as u64;
            *s1_q.add(5) = 1;
            *s1_q.add(7) = gens.as_ptr() as u64;
            *s1_q.add(8) = 1;

            #[repr(C)]
            struct Handle {
                idx: u32,
                gen_id: u32,
                scene_id: u16,
                _pad: u16,
            }
            let h = Handle { idx: 0, gen_id: 13, scene_id: 1, _pad: 0 };
            let ptr = sub_ccf430(scenes.as_ptr() as u64, 2, &h as *const Handle as *const u32);
            assert_eq!(ptr, nodes.as_ptr() as u64);

            sub_c2bf80(scenes.as_ptr() as u64, 2, &h as *const Handle as *const u32, 75.5);
            assert_eq!(*(nodes.as_ptr().add(256) as *const f32), 75.5);

            sub_c2c5b0(scenes.as_ptr() as u64, 2, &h as *const Handle as *const u32, 1);
            assert_eq!(nodes[292], 1);
        }
    }
}

// split-locals | addr=0xcbfc80 | source=crates/kr-render/src/scene.rs:490 | blocks=193 | chunks=5
#[allow(dead_code)]
struct LocalsCBFC80 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    result: i64,
    v1: i64,
    v10: u64,
    v11: i64,
    v12: u64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i128,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: u64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: u32,
    v35: i64,
    v36: u32,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i128,
    v41: i128,
    v42: i64,
    v43: i64,
    v44: i128,
    v45: i128,
    v46: i32,
    v47: i128,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: u64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i128,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i128,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i128,
    v66: i64,
    v67: i64,
    v68: i32,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i128,
    v82: i128,
    v83: i64,
    v84: i128,
    v85: i128,
    v86: i128,
    v87: i64,
    v88: i64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/5 | addr=0xcbfc80 | source=crates/kr-render/src/scene.rs:490 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cbfc80_part0(l: &mut LocalsCBFC80, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a1;
            l.v2 = (0_i64 as i128);
            return Some(if (0_i64 != 1_i64) { 1 } else { 2 });
        }
        1 => {
            l.v4 = 0_i64;
            l.v1 = l.a1;
            // __writefsqword(-16, a3);
            // __writefsbyte(-8, 1);
            l.v3 = l.v4;
            return Some(3);
        }
        2 => {
            l.v5 = 0_i64;
            // __readfsqword(-16);
            l.v3 = l.v5;
            return Some(3);
        }
        3 => {
            // __writefsqword(-24, v3 + 1);
            // __asm_movaps_92(__asm_movaps(g558));
            l.v6 = (0_i64 as i128);
            // field: Material::wave ([f32; 4] @ +112)
            l.v7 = 0_i64;
            return Some(if (l.v7 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(a1 + 16) = 0;
            // __asm_movups_94(*(int128_t *)&v1, __asm_movups(0));
            l._ret = 0_i64;
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v8 = 0_i64;
            l.v9 = (0_i64 as u64);
            // field: Material::specular ([f32; 4] @ +64)
            l.v10 = (0_i64 as u64);
            l.v11 = 0_i64;
            l.v12 = (0_i64 as u64);
            // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
            l.v13 = 0_i64;
            l.v14 = 0_i64;
            l.v15 = 0_i64;
            l.v16 = 0_i64;
            l.v17 = 0_i64;
            l.v18 = l.v8;
            return Some(7);
        }
        7 => {
            return Some(if true { 8 } else { 128 });
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v21 = l.v20;
            l.v28 = (0_i64 as u64);
            return Some(if ((l.v9 as i64) <= (l.v28 as i64)) { 10 } else { 12 });
        }
        10 => {
            return Some(128);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v27 = l.v17;
            l.v26 = l.v16;
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v29 = 0_i64;
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = l.v21;
            return Some(if (0_i64 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(130);
        }
        14 => {
            return Some(127);
        }
        15 => {
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = l.v21;
            return Some(if (0_i64 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(130);
        }
        17 => {
            return Some(126);
        }
        18 => {
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = l.v21;
            return Some(if (0_i64 != 1_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(130);
        }
        20 => {
            return Some(125);
        }
        21 => {
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = l.v21;
            return Some(if (0_i64 != 1_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(130);
        }
        23 => {
            return Some(124);
        }
        24 => {
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = l.v21;
            return Some(if (0_i64 != 1_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(130);
        }
        26 => {
            return Some(123);
        }
        27 => {
            l.v30 = (l.v29.wrapping_add(212_i64));
            l.v31 = l.v30;
            l.v34 = (0_i64 as u32);
            l.v35 = (l.v34 as i64);
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = l.v35;
            return Some(if ((l.v10 as i64) > l.v35) { 28 } else { 120 });
        }
        28 => {
            l.v32 = (l.v29.wrapping_add(216_i64));
            l.v36 = (0_i64 as u32);
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = l.v35;
            return Some(if (0_i64 != (l.v36 as i64)) { 29 } else { 31 });
        }
        29 => {
            return Some(130);
        }
        30 => {
            return Some(119);
        }
        31 => {
            l.v24 = l.v35;
            return Some(if ((l.v12 as i64) <= l.v35) { 32 } else { 34 });
        }
        32 => {
            panic!("index out of bounds");
        }
        33 => {
            return Some(34);
        }
        34 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v37 = 0_i64;
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = l.v35;
            return Some(if (0_i64 == -1_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(130);
        }
        36 => {
            return Some(118);
        }
        37 => {
            l.v33 = l.v1;
            l.v38 = (l.v36 as i64);
            return Some(if (l.v13 != 0_i64) { 38 } else { 104 });
        }
        38 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v39 = 0_i64;
            l.v40 = (0_i64 as i128);
            l.v41 = (0_i64 as i128);
            l.v42 = 0_i64;
            l.v43 = 0_i64;
            l.v1 = l.a4;
            l.v44 = (0_i64 as i128);
            l.v45 = (0_i64 as i128);
            l.v46 = (0_i64 as i32);
            l.v47 = (0_i64 as i128);
            return Some(if ((l.v46 as i64) != 0_i64) { 39 } else { 69 });
        }
        39 => {
            l.v48 = (l.v46 as i64);
            l.v49 = 0_i64;
            l.v1 = l.v33;
            return Some(if (0_i64 == (l.v34 as i64)) { 40 } else { 52 });
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xcbfc80 | source=crates/kr-render/src/scene.rs:490 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cbfc80_part1(l: &mut LocalsCBFC80, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(if (0_i64 == (l.v36 as i64)) { 41 } else { 51 });
        }
        41 => {
            l.v52 = (l.v49.wrapping_sub(16_i64));
            l.v53 = 0_i64;
            l.v54 = 0_i64;
            // *v53 = v54;
            l.result = l.v49;
            return Some(if (l.v54 < 1_i64) { 42 } else { 44 });
        }
        42 => {
            l._ret = l.result;
            return None;
        }
        43 => {
            return Some(50);
        }
        44 => {
            l.v55 = 0_i64;
            l.v22 = l.v55;
            l.v23 = l.v55;
            return Some(if (0_i64 != 1_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(185);
        }
        46 => {
            return Some(49);
        }
        47 => {
            return Some(143);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v50 = 0_i64;
            l.v51 = (0_i64 as u64);
            l.v1 = l.a4;
            return Some(53);
        }
        53 => {
            return Some(if ((l.v51 as i64) != 0_i64) { 54 } else { 68 });
        }
        54 => {
            l.v48 = 0_i64;
            l.v49 = 0_i64;
            l.v1 = l.v33;
            return Some(if (0_i64 == (l.v34 as i64)) { 55 } else { 67 });
        }
        55 => {
            return Some(if (0_i64 == (l.v36 as i64)) { 56 } else { 66 });
        }
        56 => {
            l.v52 = (l.v49.wrapping_sub(16_i64));
            l.v53 = 0_i64;
            l.v54 = 0_i64;
            // *v53 = v54;
            l.result = l.v49;
            return Some(if (l.v54 < 1_i64) { 57 } else { 59 });
        }
        57 => {
            l._ret = l.result;
            return None;
        }
        58 => {
            return Some(65);
        }
        59 => {
            l.v55 = 0_i64;
            l.v22 = l.v55;
            l.v23 = l.v55;
            return Some(if (0_i64 != 1_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(185);
        }
        61 => {
            return Some(64);
        }
        62 => {
            return Some(143);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v50 = 0_i64;
            l.v51 = (0_i64 as u64);
            l.v1 = l.a4;
            return Some(53);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v56 = (0_i64 as i128);
            l.v1 = l.v33;
            l.v38 = l.v43;
            return Some(70);
        }
        70 => {
            return Some(if (0_i64 == 0_i64) { 71 } else { 103 });
        }
        71 => {
            // field: Material::emissive ([f32; 4] @ +16)
            l.v57 = (l.v42.wrapping_add(16_i64));
            l.v42 = l.v57;
            l.v43 = 0_i64;
            l.v1 = l.a4;
            l.v44 = (0_i64 as i128);
            l.v45 = (0_i64 as i128);
            l.v46 = (0_i64 as i32);
            l.v47 = (0_i64 as i128);
            return Some(if ((l.v46 as i64) != 0_i64) { 72 } else { 102 });
        }
        72 => {
            l.v48 = (l.v46 as i64);
            l.v49 = 0_i64;
            l.v1 = l.v33;
            return Some(if (0_i64 == (l.v34 as i64)) { 73 } else { 85 });
        }
        73 => {
            return Some(if (0_i64 == (l.v36 as i64)) { 74 } else { 84 });
        }
        74 => {
            l.v52 = (l.v49.wrapping_sub(16_i64));
            l.v53 = 0_i64;
            l.v54 = 0_i64;
            // *v53 = v54;
            l.result = l.v49;
            return Some(if (l.v54 < 1_i64) { 75 } else { 77 });
        }
        75 => {
            l._ret = l.result;
            return None;
        }
        76 => {
            return Some(83);
        }
        77 => {
            l.v55 = 0_i64;
            l.v22 = l.v55;
            l.v23 = l.v55;
            return Some(if (0_i64 != 1_i64) { 78 } else { 80 });
        }
        78 => {
            return Some(185);
        }
        79 => {
            return Some(82);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xcbfc80 | source=crates/kr-render/src/scene.rs:490 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cbfc80_part2(l: &mut LocalsCBFC80, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(143);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v50 = 0_i64;
            l.v51 = (0_i64 as u64);
            l.v1 = l.a4;
            return Some(86);
        }
        86 => {
            return Some(if ((l.v51 as i64) != 0_i64) { 87 } else { 101 });
        }
        87 => {
            l.v48 = 0_i64;
            l.v49 = 0_i64;
            l.v1 = l.v33;
            return Some(if (0_i64 == (l.v34 as i64)) { 88 } else { 100 });
        }
        88 => {
            return Some(if (0_i64 == (l.v36 as i64)) { 89 } else { 99 });
        }
        89 => {
            l.v52 = (l.v49.wrapping_sub(16_i64));
            l.v53 = 0_i64;
            l.v54 = 0_i64;
            // *v53 = v54;
            l.result = l.v49;
            return Some(if (l.v54 < 1_i64) { 90 } else { 92 });
        }
        90 => {
            l._ret = l.result;
            return None;
        }
        91 => {
            return Some(98);
        }
        92 => {
            l.v55 = 0_i64;
            l.v22 = l.v55;
            l.v23 = l.v55;
            return Some(if (0_i64 != 1_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(185);
        }
        94 => {
            return Some(97);
        }
        95 => {
            return Some(143);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v50 = 0_i64;
            l.v51 = (0_i64 as u64);
            l.v1 = l.a4;
            return Some(86);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v56 = (0_i64 as i128);
            l.v1 = l.v33;
            l.v38 = l.v43;
            return Some(70);
        }
        103 => {
            return Some(104);
        }
        104 => {
            // field: CFrag::base ([f32; 3] @ +208)
            l.v58 = 0_i64;
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = 0_i64;
            return Some(if (l.v58 == 0_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(130);
        }
        106 => {
            return Some(117);
        }
        107 => {
            l.v59 = l.v58;
            l.v60 = 0_i64;
            // *v59 = v60;
            l.result = l.v38;
            return Some(if (l.v60 < 1_i64) { 108 } else { 111 });
        }
        108 => {
            return Some(109);
        }
        109 => {
            l._ret = l.result;
            return None;
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v22 = l.v58;
            l.v23 = l.v58;
            return Some(if (0_i64 == 1_i64) { 112 } else { 114 });
        }
        112 => {
            return Some(143);
        }
        113 => {
            return Some(116);
        }
        114 => {
            return Some(185);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(122);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xcbfc80 | source=crates/kr-render/src/scene.rs:490 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cbfc80_part3(l: &mut LocalsCBFC80, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            return Some(130);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(7);
        }
        128 => {
            panic!("index out of bounds");
            l.v24 = l.v21;
            l.v12 = ((l.v9 as i64) as u64);
            panic!("index out of bounds");
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v16 = l.v25;
            // v18 += 4;
            l.v20 = l.v19;
            return Some(if (l.v18 == 0_i64) { 131 } else { 141 });
        }
        131 => {
            l.v61 = (l.v6 as i64);
            // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(v1 + 16) = v16;
            // __asm_movups_94(*(int128_t *)v1, __asm_movups(0));
            l.result = l.v61;
            return Some(if (l.v62 == 0_i64) { 132 } else { 134 });
        }
        132 => {
            l._ret = l.result;
            return None;
        }
        133 => {
            return Some(140);
        }
        134 => {
            l.v63 = 0_i64;
            l.result = l.v61;
            return Some(if ((l.v63.wrapping_add(l.v62)) == -33_i64) { 135 } else { 137 });
        }
        135 => {
            l._ret = l.result;
            return None;
        }
        136 => {
            return Some(139);
        }
        137 => {
            // free((int64_t *)(-16 - v63 + v61));
            l.result = 0_i64;
            l._ret = l.result;
            return None;
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            return Some(9);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v64 = l.v22;
            l.v23 = l.v64;
            return Some(if (0_i64 != 0_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(185);
        }
        145 => {
            return Some(184);
        }
        146 => {
            l.v23 = l.v64;
            return Some(if (0_i64 != 0_i64) { 147 } else { 149 });
        }
        147 => {
            return Some(185);
        }
        148 => {
            return Some(183);
        }
        149 => {
            l.v23 = l.v64;
            return Some(if (0_i64 != -1_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(185);
        }
        151 => {
            return Some(182);
        }
        152 => {
            l.v23 = l.v64;
            return Some(if (0_i64 != -1_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(185);
        }
        154 => {
            return Some(181);
        }
        155 => {
            l.v23 = l.v64;
            return Some(if (0_i64 < 6148914691236517206_i64) { 156 } else { 178 });
        }
        156 => {
            l.v66 = 0_i64;
            l.v1 = l.v33;
            l.v23 = l.v64;
            return Some(if (l.v66 != 0_i64) { 157 } else { 159 });
        }
        157 => {
            return Some(185);
        }
        158 => {
            return Some(177);
        }
        159 => {
            l.v67 = (l.v29.wrapping_add(232_i64));
            return Some(if (0_i64 == -1_i64) { 160 } else { 170 });
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xcbfc80 | source=crates/kr-render/src/scene.rs:490 | blocks=160..193
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_cbfc80_part4(l: &mut LocalsCBFC80, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            l.v68 = (0_i64 as i32);
            l.v69 = 0_i64;
            l.v1 = l.v33;
            l.v23 = l.v64;
            return Some(if (l.v69 == 0_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(185);
        }
        162 => {
            return Some(169);
        }
        163 => {
            l.v23 = l.v64;
            return Some(if (0_i64 == 0_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(189);
        }
        165 => {
            return Some(168);
        }
        166 => {
            return Some(185);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(176);
        }
        170 => {
            l.v65 = (0_i64 as i128);
            l.v70 = 0_i64;
            l.v1 = l.v33;
            l.v23 = l.v64;
            return Some(if (l.v70 == 0_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(189);
        }
        172 => {
            return Some(175);
        }
        173 => {
            return Some(185);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(180);
        }
        178 => {
            return Some(185);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v71 = l.v23;
            l.v72 = l.v71;
            l.v73 = 0_i64;
            // *v72 = v73;
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = l.v71;
            return Some(if (l.v73 == 0_i64) { 186 } else { 187 });
        }
        186 => {
            // function_98dec0(v71);
            l.v1 = l.v33;
            l.v25 = l.v26;
            l.v17 = l.v27;
            l.v19 = l.v13;
            return Some(187);
        }
        187 => {
            return Some(130);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v74 = 0_i64;
            // field: Material::specular ([f32; 4] @ +64)
            l.v75 = (0_i64 as i128);
            // field: Material::pbr ([f32; 4] @ +80)
            l.v76 = (0_i64 as i128);
            // field: Material::extra ([f32; 4] @ +96)
            l.v77 = (0_i64 as i128);
            // field: Material::wave ([f32; 4] @ +112)
            l.v78 = 0_i64;
            l.v79 = 0_i64;
            l.v80 = 0_i64;
            l.v81 = (0_i64 as i128);
            l.v65 = ((l.v81 as i64) as i128);
            l.v82 = ((l.v81 as i64) as i128);
            return Some(if (l.v27 == (l.v2 as i64)) { 190 } else { 191 });
        }
        190 => {
            // function_1bb260((int64_t *)&v2);
            l.v82 = ((l.v65 as i64) as i128);
            return Some(191);
        }
        191 => {
            l.v83 = 0_i64;
            l.v84 = (0_i64 as i128);
            l.v85 = (0_i64 as i128);
            l.v86 = (0_i64 as i128);
            l.v87 = 0_i64;
            // field: Material::specular ([f32; 4] @ +64) | *(int128_t *)(v83 + 64) = (int128_t)v87;
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int128_t *)(v83 + 48) = (int128_t)__asm_movdqa_93(v86);
            // field: Material::uv0 ([f32; 4] @ +32) | *(int128_t *)(v83 + 32) = (int128_t)__asm_movdqa_93(v85);
            // field: Material::emissive ([f32; 4] @ +16) | *(int128_t *)(v83 + 16) = (int128_t)__asm_movaps_92(v84);
            // field: Material::pbr ([f32; 4] @ +80) | __asm_movq(*(int64_t *)(v83 + 80), __asm_movdqa((int128_t)v74));
            // *(int64_t *)(v83 + 88) = v64;
            l.v88 = (l.v27.wrapping_add(1_i64));
            l.v1 = l.v33;
            l.v25 = l.v88;
            l.v17 = l.v88;
            l.v19 = l.v64;
            return Some(130);
        }
        192 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xcbfc80 | size=1706B | source=crates/kr-render/src/scene.rs:490
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cbfc80(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut l = LocalsCBFC80 {
        a1,
        a2,
        a3,
        a4,
        result: 0_i64,
        v1: 0_i64,
        v10: 0_u64,
        v11: 0_i64,
        v12: 0_u64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_u32,
        v35: 0_i64,
        v36: 0_u32,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0_i128,
        v46: 0_i32,
        v47: 0_i128,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i128,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i128,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i128,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i32,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i64,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i64,
        v88: 0_i64,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_cbfc80_part0(&mut l, _pc),
            1 => sub_cbfc80_part1(&mut l, _pc),
            2 => sub_cbfc80_part2(&mut l, _pc),
            3 => sub_cbfc80_part3(&mut l, _pc),
            4 => sub_cbfc80_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=retdec-exact | addr=0xc51fa0 | size=511B | source=crates/kr-render/src/scene.rs:498
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c51fa0(result: i64, a2: i64, a3: i64) -> i64 {
    let mut mem: Vec<u8> = Vec::new();
    let mut result2: i64 = 0_i64;
    let mut v1: i32 = 0_i32;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i32 = 0_i32;
    let mut v15: i16 = 0_i16;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: u32 = 0_u32;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i32 = 0_i32;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v1 = (a3 as i32);
                _pc = if ((v1 as i64) == -1_i64) { 1 } else { 3 };
            }
            1 => {
                // *(int64_t *)result = 0;
                // *(int64_t *)(result + 8) = 4;
                // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(result + 16) = 0;
                return result;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v2 = 0_i64;
                v3 = 0_i64;
                v4 = v3;
                v5 = (v2 as u64);
                _pc = if (v3 > v2) { 4 } else { 28 };
            }
            4 => {
                // field: Material::specular ([f32; 4] @ +64)
                v10 = 0_i64;
                v9 = v10;
                v6 = v3;
                v7 = v2;
                _pc = if (v10 > v2) { 5 } else { 25 };
            }
            5 => {
                // field: Material::uv0 ([f32; 4] @ +32)
                v12 = 0_i64;
                v13 = (v12.wrapping_add(376_i64));
                // field: Frame::hemi_ground ([f32; 4] @ +432)
                v14 = (0_i64 as i32);
                v11 = 0_i64;
                // field: Frame::fog ([f32; 4] @ +288)
                v15 = (0_i64 as i16);
                mem = vec![0u8; (48_i64 as usize).min(65536)];
                _pc = if mem.is_empty() { 6 } else { 8 };
            }
            6 => {
                panic!("allocation failed");
            }
            7 => {
                _pc = 8;
            }
            8 => {
                result2 = (mem.len() as i64);
                // *(int32_t *)mem = v1;
                // *(int32_t *)(result2 + 4) = *(int32_t *)(v11 + 4 * v2);
                // *(int16_t *)(result2 + 8) = v15;
                v16 = 4_i64;
                v17 = 1_i64;
                v18 = 20_i64;
                v19 = 1_i64;
                _pc = if ((v14 as i64) == -1_i64) { 9 } else { 12 };
            }
            9 => {
                _pc = 10;
            }
            10 => {
                // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(result + 16) = v19;
                // *(int64_t *)result = v16;
                // *(int64_t *)(result + 8) = result2;
                return result2;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v20 = ((v14 as i64) as u32);
                v4 = v12;
                v5 = ((v20 as i64) as u64);
                v8 = v3;
                _pc = 13;
            }
            13 => {
                _pc = if (v3 > (v5 as i64)) { 14 } else { 23 };
            }
            14 => {
                _pc = if (v10 <= (v5 as i64)) { 15 } else { 17 };
            }
            15 => {
                panic!("index out of bounds");
                v8 = v10;
                _pc = 35;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                v21 = v17;
                v22 = 0_i64;
                v23 = (0_i64 as i32);
                v24 = v22;
                _pc = if (v21 == v16) { 18 } else { 19 };
            }
            18 => {
                // function_1b97a0(&v16, v21, 1, 4, 12, v11);
                v24 = 4_i64;
                _pc = 19;
            }
            19 => {
                v25 = (v18.wrapping_add(result2));
                // *(int32_t *)(v25 - 8) = v20;
                // *(int32_t *)(v25 - 4) = *(int32_t *)(4 * v5 + v11);
                // *(int16_t *)v25 = v15;
                v17 = (v21.wrapping_add(1_i64));
                // v18 += 12;
                v19 = v17;
                _pc = if ((v23 as i64) == -1_i64) { 20 } else { 22 };
            }
            20 => {
                _pc = 10;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                v20 = ((v23 as i64) as u32);
                v4 = v24;
                v5 = ((v20 as i64) as u64);
                v8 = v3;
                _pc = 13;
            }
            23 => {
                _pc = 35;
            }
            24 => {
                _pc = 27;
            }
            25 => {
                _pc = 33;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 30;
            }
            28 => {
                _pc = 31;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                v26 = v4;
                panic!("index out of bounds");
                v9 = v29;
                v6 = v26;
                v7 = (v5 as i64);
                v30 = v27;
                v31 = v28;
                _pc = 33;
            }
            32 => {
                _pc = 33;
            }
            33 => {
                panic!("index out of bounds");
                panic!("allocation failed");
            }
            34 => {
                _pc = 35;
            }
            35 => {
                panic!("index out of bounds");
                v29 = v10;
                v27 = v10;
                v28 = v11;
                _pc = 31;
            }
            36 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xbba200 | size=300B | source=crates/kr-render/src/scene.rs:567
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:470 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_bba200(a1: *mut u64, a2: u32, a3: i32) {
    use self::panic_oob_scene as sub_172658;

    let v4 = a2 as u64;
    if *a1.add(8) > a2 as u64
        && *(((*a1.add(7) as *const u8).add((4 * a2 as u64) as usize)) as *const i32) == a3
    {
        let v5 = *a1.add(5);
        if v5 <= v4 {
            sub_172658(v4, v5, 0x31BED80);
        }
        let v6 = *a1.add(4) as *mut u8;
        if *v6.add((432 * v4 + 416) as usize) != 0 {
            let v7 = v6.add((432 * v4) as usize);
            let v8 = *(v7.add(364) as *const u32) as u64;
            if v8 != 0xFFFFFFFF {
                let mut v9 = *(v7.add(376) as *const u32) as u64;
                let v10 = *(v7.add(380) as *const u32) as u64;
                let v11: usize;
                if v10 as i32 == -1 {
                    if v5 <= v8 {
                        sub_172658(v8, v5, 0x31BECC0);
                    }
                    *(v6.add((432 * v8 + 368) as usize) as *mut u32) = v9 as u32;
                    if v9 as i32 != -1 {
                        v11 = 380;
                        if v5 <= v9 {
                            sub_172658(v9, v5, 0x31BED08);
                        }
                    } else {
                        v11 = 372;
                        if v5 <= v8 {
                            sub_172658(v8, v5, 0x31BECF0);
                        }
                        v9 = v8;
                    }
                } else {
                    if v5 <= v10 {
                        sub_172658(v10, v5, 0x31BECD8);
                    }
                    *(v6.add((432 * v10 + 376) as usize) as *mut u32) = v9 as u32;
                    if v9 as i32 != -1 {
                        v11 = 380;
                        if v5 <= v9 {
                            sub_172658(v9, v5, 0x31BED08);
                        }
                    } else {
                        v11 = 372;
                        if v5 <= v8 {
                            sub_172658(v8, v5, 0x31BECF0);
                        }
                        v9 = v8;
                    }
                }
                *(v6.add((432 * v9) as usize + v11) as *mut u32) = v10 as u32;
                *(v7.add(364) as *mut i32) = -1;
                *(v7.add(376) as *mut i64) = -1;
                *v7.add(413) = 1;
            }
        }
    }
}

// split-locals | addr=0xbb9f10 | source=crates/kr-render/src/scene.rs:629 | blocks=64 | chunks=2
#[allow(dead_code)]
struct LocalsBB9F10 {
    a1: i64,
    a2: i64,
    a3: i64,
    ptr: i64,
    v10: u64,
    v11: i64,
    v12: u32,
    v13: i64,
    v14: i64,
    v15: u64,
    v16: i64,
    v17: u64,
    v18: i64,
    v19: i64,
    v20: u64,
    v21: i64,
    v22: u64,
    v23: u64,
    v24: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v3: i64,
    v4: i32,
    v5: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: u64,
}

// split-helper 1/2 | addr=0xbb9f10 | source=crates/kr-render/src/scene.rs:629 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_bb9f10_part0(l: &mut LocalsBB9F10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_178920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bba200 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bba330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_bba460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v3 = l.a1;
            return Some(if (((l.a1.wrapping_add(64_i64)) <= l.a2) || (((l.a1.wrapping_add(56_i64)).wrapping_add((4_i64.wrapping_mul(l.a2)))) != l.a3)) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if ((l.a1.wrapping_add(40_i64)) <= l.a2) { 4 } else { 5 });
        }
        4 => {
            let _ = sub_172658(&[l.a2, (l.a1.wrapping_add(40_i64)), 0_i64]);
            return Some(5);
        }
        5 => {
            return Some(if ((((l.a1.wrapping_add(32_i64)).wrapping_add(((432_i64.wrapping_mul(l.a2)).wrapping_add(416_i64)))) != 1_i64) || (l.a2 == (l.a1.wrapping_add(284_i64)))) { 6 } else { 8 });
        }
        6 => {
            return None;
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v4 = (l.a2 as i32);
            let _ = sub_bba200(&[l.a1, l.a2, l.a3]);
            l.v5 = malloc(&[4_i64]);
            return Some(if (l.v5 == 0_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = sub_16c986(&[4_i64, 4_i64]);
            return Some(10);
        }
        10 => {
            let _ = (l.v5, (l.v4 as i64));
            l.v24 = 1_i64;
            l.ptr = l.v5;
            l.v6 = 1_i64;
            l.v27 = (l.v3.wrapping_add(9_i64));
            l.v28 = l.v3;
            return Some(11);
        }
        11 => {
            l.v7 = 0_i64;
            l.v26 = l.v6;
            l.v8 = l.ptr;
            l.v9 = ((l.ptr.wrapping_add((l.v7.wrapping_sub(1_i64)))) as u64);
            l.v10 = ((l.v3.wrapping_add(5_i64)) as u64);
            return Some(if ((l.v10 as i64) <= (l.v9 as i64)) { 12 } else { 13 });
        }
        12 => {
            let _ = sub_172658(&[(l.ptr.wrapping_add((l.v7.wrapping_sub(1_i64)))), (l.v3.wrapping_add(5_i64)), 0_i64]);
            return Some(13);
        }
        13 => {
            l.v11 = (l.v3.wrapping_add(4_i64));
            // field: Frame::hemi_ground ([f32; 4] @ +432)
            l.v12 = ((l.v11.wrapping_add(((432_i64.wrapping_mul((l.v9 as i64))).wrapping_add(368_i64)))) as u32);
            return Some(if ((l.v12 as i64) != -1_i64) { 14 } else { 21 });
        }
        14 => {
            l.v13 = l.v24;
            return Some(15);
        }
        15 => {
            return Some(if (l.v6 == l.v13) { 16 } else { 17 });
        }
        16 => {
            let _ = sub_178920(&[l.v24]);
            l.v13 = l.v24;
            l.v8 = l.ptr;
            return Some(17);
        }
        17 => {
            let _ = ((l.v8.wrapping_add(0_i64)), (l.v12 as i64));
            l.v26 = l.v6;
            return Some(if ((l.v10 as i64) <= (l.v12 as i64)) { 18 } else { 19 });
        }
        18 => {
            let _ = sub_172658(&[(l.v12 as i64), (l.v10 as i64), 0_i64]);
            return Some(19);
        }
        19 => {
            // field: Frame::hemi_ground ([f32; 4] @ +432)
            l.v12 = ((l.v11.wrapping_add(((432_i64.wrapping_mul((l.v12 as i64))).wrapping_add(376_i64)))) as u32);
            return Some(if ((l.v12 as i64) != -1_i64) { 15 } else { 20 });
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v14 = ((432_i64.wrapping_mul((l.v9 as i64))).wrapping_add(l.v11));
            // field: SceneNode::has_children (bool @ +416)
            let _ = ((l.v14.wrapping_add(416_i64)), 0_i64);
            let _ = sub_bba330(&[(l.v14.wrapping_add(200_i64))]);
            let _ = ((l.v14.wrapping_add(200_i64)), 0_i64);
            // field: CFrag::base ([f32; 3] @ +208)
            let _ = sub_bba460(&[(l.v14.wrapping_add(208_i64))]);
            // field: CFrag::base ([f32; 3] @ +208)
            let _ = ((l.v14.wrapping_add(208_i64)), 0_i64);
            let _ = ((l.v14.wrapping_add(364_i64)), -1_i64);
            // field: SceneNode::next_sibling (i32 @ +380)
            let _ = ((l.v14.wrapping_add(380_i64)), -1_i64);
            l.v3 = l.v28;
            l.v15 = ((l.v28.wrapping_add(8_i64)) as u64);
            return Some(if ((l.v15 as i64) <= (l.v9 as i64)) { 22 } else { 23 });
        }
        22 => {
            let _ = sub_172658(&[(l.v9 as i64), (l.v15 as i64), 0_i64]);
            return Some(23);
        }
        23 => {
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v28.wrapping_add(7_i64)).wrapping_add((4_i64.wrapping_mul((l.v9 as i64)))))]); 0_i64 });
            l.v16 = (l.v3.wrapping_add(11_i64));
            return Some(if (l.v16 == (l.v3.wrapping_add(9_i64))) { 24 } else { 25 });
        }
        24 => {
            let _ = sub_178920(&[l.v27]);
            return Some(25);
        }
        25 => {
            let _ = (((l.v3.wrapping_add(10_i64)).wrapping_add((4_i64.wrapping_mul(l.v16)))), (l.v9 as i64));
            let _ = ((l.v3.wrapping_add(11_i64)), (l.v16.wrapping_add(1_i64)));
            return Some(if (l.v6 != 0_i64) { 11 } else { 26 });
        }
        26 => {
            l.v17 = ((l.v3.wrapping_add(29_i64)) as u64);
            return Some(if ((l.v17 as i64) == 0_i64) { 27 } else { 33 });
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(if (l.v24 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return None;
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(62);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v18 = (l.v3.wrapping_add(28_i64));
            l.v19 = (l.v3.wrapping_add(4_i64));
            l.v20 = ((l.v3.wrapping_add(5_i64)) as u64);
            l.v21 = 0_i64;
            return Some(34);
        }
        34 => {
            return Some(if true { 35 } else { 45 });
        }
        35 => {
            l.v22 = ((l.v18.wrapping_add((4_i64.wrapping_mul(l.v21)))) as u64);
            return Some(if ((l.v20 as i64) <= (l.v22 as i64)) { 36 } else { 38 });
        }
        36 => {
            return Some(58);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v23 = ((l.v21.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v19.wrapping_add(((432_i64.wrapping_mul((l.v22 as i64))).wrapping_add(416_i64)))) == 0_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(45);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xbb9f10 | source=crates/kr-render/src/scene.rs:629 | blocks=40..64
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_bb9f10_part1(l: &mut LocalsBB9F10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v21 = (l.v21 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v17 as i64) == (l.v23 as i64)) { 42 } else { 44 });
        }
        42 => {
            return Some(28);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(34);
        }
        45 => {
            return Some(if ((l.v23 as i64) < (l.v17 as i64)) { 46 } else { 59 });
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if true { 48 } else { 57 });
        }
        48 => {
            l.v22 = ((l.v18.wrapping_add((4_i64.wrapping_mul((l.v23 as i64))))) as u64);
            return Some(if ((l.v20 as i64) <= (l.v22 as i64)) { 49 } else { 51 });
        }
        49 => {
            return Some(57);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if ((l.v19.wrapping_add(((432_i64.wrapping_mul((l.v22 as i64))).wrapping_add(416_i64)))) == 1_i64) { 52 } else { 53 });
        }
        52 => {
            let _ = ((l.v18.wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v22 as i64));
            return Some(53);
        }
        53 => {
            return Some(if ((l.v17 as i64) == 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(60);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(47);
        }
        57 => {
            return Some(58);
        }
        58 => {
            let _ = sub_172658(&[(l.v22 as i64), (l.v20 as i64), 0_i64]);
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = ((l.v3.wrapping_add(29_i64)), l.v21);
            return Some(if (l.v24 != 0_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(62);
        }
        62 => {
            let _ = free(&[l.ptr]);
            return Some(63);
        }
        63 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xbb9f10 | size=742B | source=crates/kr-render/src/scene.rs:629
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:626 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_bb9f10(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut l = LocalsBB9F10 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        v10: 0_u64,
        v11: 0_i64,
        v12: 0_u32,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_u64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_u64,
        v24: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v3: 0_i64,
        v4: 0_i32,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_bb9f10_part0(&mut l, _pc),
            1 => sub_bb9f10_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=native-exact | addr=0xc58e80 | size=857B | source=crates/kr-render/src/scene.rs:679 | panic_locs=8
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:673 | confidence=high
pub fn sub_c58e80() {
    todo!()
}

// evidence=native-exact | addr=0xc591e0 | size=435B | source=crates/kr-render/src/scene.rs:696 | panic_locs=3
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:689 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c591e0(a1: *mut u32, a2: *const u8, a3: *const u64) {
    use self::grow_raw_u32_vec as sub_178920;
    use self::panic_oob_scene as sub_172658;
    use self::panic_oom_scene as sub_16c986;
    use self::raw_free_u32 as free;
    use self::raw_malloc_u32 as malloc;

    let mut v6 = malloc(4);
    if v6.is_null() {
        sub_16c986(4, 4);
    }
    *v6 = *(a2.add(284) as *const u32);
    let mut hdr: [u64; 3] = [1, v6 as u64, 1];
    let v7 = *(a2.add(32) as *const *const u8);
    let v8 = *(a2.add(40) as *const u64);
    let mut v9: usize = 1;
    let found_idx: u64;
    loop {
        let v10 = v9;
        v9 -= 1;
        hdr[2] = v9 as u64;
        let v11 = *v6.add(v10 - 1) as u64;
        if v8 <= v11 {
            sub_172658(v11, v8, 0x31BEB70);
        }
        let mut v12 = hdr[0] as usize;
        let v13 = v7.add((432 * v11) as usize);
        let v14 = *(v13.add(128) as *const *const u64);
        if !v14.is_null() && *(v13.add(136) as *const u64) == 8 && *v14 == *a3 {
            found_idx = v11;
            break;
        }
        let mut i = *(v13.add(368) as *const u32);
        while i as i32 != -1 {
            if v9 == v12 {
                sub_178920(hdr.as_mut_ptr());
                v12 = hdr[0] as usize;
                v6 = hdr[1] as *mut u32;
            }
            *v6.add(v9) = i;
            v9 += 1;
            hdr[2] = v9 as u64;
            let iu = i as u64;
            if v8 <= iu {
                sub_172658(iu, v8, 0x31BEB88);
            }
            i = *(v7.add((432 * iu + 376) as usize) as *const u32);
        }
        if v9 == 0 {
            *a1 = 0;
            if hdr[0] != 0 {
                free(hdr[1] as *mut u32, hdr[0] as usize);
            }
            return;
        }
    }
    let v16 = *(a2.add(64) as *const u64);
    if v16 <= found_idx {
        sub_172658(found_idx, v16, 0x31D38D0);
    }
    let v17 = *((*(a2.add(56) as *const *const u8)).add((4 * found_idx) as usize) as *const u32);
    let v18 = *(a2.add(288) as *const u16);
    *a1.add(1) = found_idx as u32;
    *a1.add(2) = v17;
    *(a1 as *mut u16).add(6) = v18;
    *a1 = 1;
    free(hdr[1] as *mut u32, hdr[0] as usize);
}

#[inline]
unsafe fn raw_malloc_u32(bytes: usize) -> *mut u32 {
    if bytes == 0 {
        return std::ptr::null_mut();
    }
    let layout = std::alloc::Layout::from_size_align(bytes, 4).expect("invalid u32 layout");
    std::alloc::alloc(layout) as *mut u32
}

#[inline]
unsafe fn raw_free_u32(ptr: *mut u32, cap: usize) {
    if cap == 0 || ptr.is_null() {
        return;
    }
    let layout = std::alloc::Layout::from_size_align(cap * 4, 4).expect("invalid u32 layout");
    std::alloc::dealloc(ptr as *mut u8, layout);
}

#[inline]
fn panic_oom_scene(align: usize, size: usize) -> ! {
    panic!("allocation failed: align={align} size={size}");
}

#[inline]
unsafe fn grow_raw_u32_vec(hdr: *mut u64) {
    let old_cap = *hdr as usize;
    let old_ptr = *hdr.add(1) as *mut u32;
    let new_cap = if old_cap == 0 { 4 } else { old_cap.checked_mul(2).expect("capacity overflow") };
    let new_layout = std::alloc::Layout::from_size_align(new_cap * 4, 4).expect("invalid u32 layout");
    let new_ptr = if old_cap == 0 {
        std::alloc::alloc(new_layout) as *mut u32
    } else {
        let old_layout = std::alloc::Layout::from_size_align(old_cap * 4, 4).expect("invalid u32 layout");
        std::alloc::realloc(old_ptr as *mut u8, old_layout, new_cap * 4) as *mut u32
    };
    if new_ptr.is_null() {
        panic_oom_scene(4, new_cap * 4);
    }
    *hdr = new_cap as u64;
    *hdr.add(1) = new_ptr as u64;
}

// evidence=native-exact | addr=0xc75ba0 | size=382B | source=crates/kr-render/src/scene.rs:727 | panic_locs=3
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:723 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c75ba0(a1: *const u64, a2: u32, a3: i32, a4: i8) {
    use self::grow_raw_u32_vec as sub_178920;
    use self::panic_oob_scene as sub_172658;
    use self::panic_oom_scene as sub_16c986;
    use self::raw_free_u32 as free;
    use self::raw_malloc_u32 as malloc;

    if *a1.add(8) > a2 as u64
        && *(((*a1.add(7) as *const u8).add((4 * a2 as u64) as usize)) as *const i32) == a3
    {
        let v4 = *a1.add(5);
        if v4 <= a2 as u64 {
            sub_172658(a2 as u64, *a1.add(5), 0x31BED80);
        }
        let v5 = *a1.add(4) as *mut u8;
        if *v5.add((432 * a2 as u64 + 416) as usize) == 1 {
            let mut v8 = malloc(4);
            if v8.is_null() {
                sub_16c986(4, 4);
            }
            *v8 = a2;
            let v9 = 1i32 << (a4 as u32 & 31);
            let mut hdr: [u64; 3] = [1, v8 as u64, 1];
            let mut v10: usize = 1;
            loop {
                let v11 = v10;
                v10 -= 1;
                hdr[2] = v10 as u64;
                let v12 = *v8.add(v11 - 1) as u64;
                if v4 <= v12 {
                    sub_172658(v12, v4, 0x31BD238);
                }
                let mut v13 = hdr[0] as usize;
                *(v5.add((432 * v12 + 320) as usize) as *mut i32) = v9;
                let mut i = *(v5.add((432 * v12 + 372) as usize) as *const u32);
                while i as i32 != -1 {
                    if v10 == v13 {
                        sub_178920(hdr.as_mut_ptr());
                        v13 = hdr[0] as usize;
                        v8 = hdr[1] as *mut u32;
                    }
                    *v8.add(v10) = i;
                    v10 += 1;
                    hdr[2] = v10 as u64;
                    let iu = i as u64;
                    if v4 <= iu {
                        sub_172658(iu, v4, 0x31BD250);
                    }
                    i = *(v5.add((432 * iu + 380) as usize) as *const u32);
                }
                if v10 == 0 {
                    break;
                }
            }
            if hdr[0] != 0 {
                free(hdr[1] as *mut u32, hdr[0] as usize);
            }
        }
    }
}

// split-locals | addr=0xc29a20 | source=crates/kr-render/src/scene.rs:744 | blocks=67 | chunks=2
#[allow(dead_code)]
struct LocalsC29A20 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    result: i64,
    v1: i64,
    v10: i64,
    v100: i128,
    v101: i128,
    v102: i128,
    v103: i128,
    v104: i128,
    v105: i128,
    v106: i128,
    v107: i128,
    v108: i128,
    v109: i128,
    v11: u64,
    v110: i128,
    v111: i128,
    v112: i128,
    v113: i128,
    v114: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i128,
    v18: i128,
    v19: i128,
    v2: i64,
    v20: i128,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: u32,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i128,
    v34: i128,
    v35: i128,
    v36: i64,
    v37: i64,
    v38: i128,
    v39: i128,
    v4: i64,
    v40: i128,
    v41: i128,
    v42: i64,
    v43: i64,
    v44: i128,
    v45: i128,
    v46: i128,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: i64,
    v50: i128,
    v51: i64,
    v52: i128,
    v53: i64,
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
    v64: i128,
    v65: i128,
    v66: i128,
    v67: i128,
    v68: i128,
    v69: i128,
    v7: i64,
    v70: i128,
    v71: i128,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i128,
    v77: i128,
    v78: i128,
    v79: i128,
    v8: i64,
    v80: i128,
    v81: i128,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i128,
    v87: i128,
    v88: i128,
    v89: i128,
    v9: i64,
    v90: i128,
    v91: i128,
    v92: i128,
    v93: i128,
    v94: i128,
    v95: i128,
    v96: i128,
    v97: i128,
    v98: i128,
    v99: i128,
    _ret: i64,
}

// split-helper 1/2 | addr=0xc29a20 | source=crates/kr-render/src/scene.rs:744 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c29a20_part0(l: &mut LocalsC29A20, pc: usize) -> Option<usize> {
    match pc {
        0 => {
            l.v1 = l.a1;
            l.v2 = 0_i64;
            l.result = l.v2;
            return Some(if (0_i64 > l.v2) { 1 } else { 40 });
        }
        1 => {
            l.v16 = 0_i64;
            l.result = l.v2;
            return Some(if (0_i64 != l.a4) { 2 } else { 4 });
        }
        2 => {
            return Some(43);
        }
        3 => {
            return Some(39);
        }
        4 => {
            l.v11 = (0_i64 as u64);
            return Some(if ((l.v11 as i64) <= l.v2) { 5 } else { 7 });
        }
        5 => {
            panic!("index out of bounds");
        }
        6 => {
            return Some(7);
        }
        7 => {
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v12 = 0_i64;
            l.v21 = 0_i64;
            l.result = l.v21;
            return Some(if (0_i64 == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(43);
        }
        9 => {
            return Some(38);
        }
        10 => {
            l.v9 = 0_i64;
            return Some(if (l.a3 == -1_i64) { 11 } else { 18 });
        }
        11 => {
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int128_t *)(v1 + 48) = (int128_t)__asm_movaps_92(__asm_movaps(g221));
            // field: Material::uv0 ([f32; 4] @ +32) | *(int128_t *)(v1 + 32) = (int128_t)__asm_movaps_92(__asm_movaps(g220));
            // field: Material::emissive ([f32; 4] @ +16) | *(int128_t *)(v1 + 16) = (int128_t)__asm_movaps_92(__asm_movaps(g219));
            // *(int128_t *)a1 = (int128_t)__asm_movaps_92(__asm_movaps(g218));
            // *(int128_t *)a1 = (int128_t)__asm_movaps_92(__asm_movss(0x3f800000));
            return Some(if (l.v9 == 0_i64) { 12 } else { 15 });
        }
        12 => {
            return Some(13);
        }
        13 => {
            l._ret = 4_i64;
            return None;
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            // free((int64_t *)4);
            l._ret = 0_i64;
            return None;
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v22 = 0_i64;
            l.v23 = 0_i64;
            l.v24 = 0_i64;
            l.v25 = l.a3;
            l.v26 = l.v24;
            return Some(if (l.v22 == l.v24) { 19 } else { 20 });
        }
        19 => {
            // function_178920(&v9, v24, a3, 4);
            l.v26 = l.v9;
            l.v25 = 0_i64;
            return Some(20);
        }
        20 => {
            // *(int32_t *)(4 * v22 + 4) = (int32_t)v25;
            l.v27 = 0_i64;
            return Some(21);
        }
        21 => {
            return Some(if ((l.v11 as i64) > l.v27) { 22 } else { 36 });
        }
        22 => {
            l.v28 = (l.v22.wrapping_add(1_i64));
            // field: Frame::hemi_ground ([f32; 4] @ +432)
            l.v29 = (0_i64 as u32);
            l.v22 = l.v28;
            return Some(if ((l.v29 as i64) == -1_i64) { 23 } else { 33 });
        }
        23 => {
            l.v30 = 0_i64;
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v13 = (l.v1.wrapping_add(48_i64));
            // *v13 = (int128_t)v30;
            l.v31 = 0_i64;
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v14 = (l.v1.wrapping_add(32_i64));
            // *v14 = (int128_t)v31;
            l.v32 = 0_i64;
            // field: Material::emissive ([f32; 4] @ +16)
            l.v15 = (l.v1.wrapping_add(16_i64));
            // *v15 = (int128_t)v32;
            // *(int128_t *)a1 = (int128_t)__asm_movaps_92(__asm_movaps(g218));
            return Some(if (l.v28 == 0_i64) { 24 } else { 30 });
        }
        24 => {
            // *(int128_t *)a1 = (int128_t)__asm_movaps_92(__asm_movss(0x3f800000));
            return Some(if (l.v9 == 0_i64) { 25 } else { 27 });
        }
        25 => {
            l._ret = 4_i64;
            return None;
        }
        26 => {
            return Some(29);
        }
        27 => {
            return Some(16);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(32);
        }
        30 => {
            l.v33 = (0_i64 as i128);
            l.v34 = (0_i64 as i128);
            l.v35 = (0_i64 as i128);
            l.v17 = (0_i64 as i128);
            l.v18 = ((l.v35 as i64) as i128);
            l.v19 = ((l.v34 as i64) as i128);
            l.v20 = ((l.v33 as i64) as i128);
            l.v6 = (4_i64.wrapping_sub(l.v23));
            return Some(47);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            // v23 -= 4;
            l.v24 = l.v26;
            l.v36 = (l.v29 as i64);
            l.v25 = l.v36;
            l.v26 = l.v24;
            return Some(if (l.v22 == l.v24) { 34 } else { 35 });
        }
        34 => {
            // function_178920(&v9, v24, v36, 4);
            l.v26 = l.v9;
            l.v25 = 0_i64;
            return Some(35);
        }
        35 => {
            // *(int32_t *)(4 * v22 + 4) = (int32_t)v25;
            l.v27 = 0_i64;
            return Some(21);
        }
        36 => {
            panic!("index out of bounds");
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v5 = (l.v27.wrapping_add(48_i64));
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v4 = (l.v27.wrapping_add(32_i64));
            // field: Material::emissive ([f32; 4] @ +16)
            l.v3 = (l.v27.wrapping_add(16_i64));
            l.v7 = 4_i64;
            l.v8 = l.v27;
            return Some(45);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(42);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xc29a20 | source=crates/kr-render/src/scene.rs:744 | blocks=40..67
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
fn sub_c29a20_part1(l: &mut LocalsC29A20, pc: usize) -> Option<usize> {
    match pc {
        40 => {
            return Some(43);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int128_t *)(v1 + 48) = (int128_t)__asm_movaps_92(__asm_movaps(g221));
            // field: Material::uv0 ([f32; 4] @ +32) | *(int128_t *)(v1 + 32) = (int128_t)__asm_movaps_92(__asm_movaps(g220));
            // field: Material::emissive ([f32; 4] @ +16) | *(int128_t *)(v1 + 16) = (int128_t)__asm_movaps_92(__asm_movaps(g219));
            // *(int128_t *)a1 = (int128_t)__asm_movaps_92(__asm_movaps(g218));
            l._ret = l.result;
            return None;
        }
        44 => {
            return Some(45);
        }
        45 => {
            l.v37 = l.v7;
            // *v3 = (int128_t)__asm_movaps_92(v38);
            // *v4 = (int128_t)__asm_movaps_92(v39);
            // *v5 = (int128_t)__asm_movaps_92(v40);
            // *(int128_t *)v8 = (int128_t)__asm_movaps_92(v41);
            panic!("index out of bounds");
            panic!("index out of bounds");
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v43 = 0_i64;
            l.v5 = l.v13;
            l.v4 = l.v14;
            l.v3 = l.v15;
            l.v40 = ((l.v17 as i64) as i128);
            l.v39 = ((l.v18 as i64) as i128);
            l.v38 = ((l.v19 as i64) as i128);
            l.v41 = ((l.v20 as i64) as i128);
            l.v7 = l.v43;
            l.v8 = l.v1;
            return Some(if ((l.v11 as i64) > l.v43) { 48 } else { 54 });
        }
        48 => {
            l.v50 = ((l.v45 as i64) as i128);
            l.v51 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 49 } else { 51 });
        }
        49 => {
            // field: Material::flags ([u32; 4] @ +176)
            l.v52 = (0_i64 as i128);
            l.v53 = 0_i64;
            l.v54 = (0_i64 as i128);
            l.v55 = (0_i64 as i128);
            l.v56 = (0_i64 as i128);
            l.v57 = (0_i64 as i128);
            l.v58 = (0_i64 as i128);
            l.v59 = (0_i64 as i128);
            l.v60 = (0_i64 as i128);
            l.v61 = (0_i64 as i128);
            l.v62 = (0_i64 as i128);
            l.v63 = (0_i64 as i128);
            l.v64 = (0_i64 as i128);
            l.v65 = (0_i64 as i128);
            l.v66 = (0_i64 as i128);
            l.v67 = (0_i64 as i128);
            l.v68 = (0_i64 as i128);
            l.v69 = (0_i64 as i128);
            l.v70 = (0_i64 as i128);
            l.v71 = (0_i64 as i128);
            l.v72 = (0_i64 as i128);
            l.v73 = (0_i64 as i128);
            l.v74 = (0_i64 as i128);
            l.v75 = (0_i64 as i128);
            l.v76 = (0_i64 as i128);
            l.v77 = (0_i64 as i128);
            l.v78 = (0_i64 as i128);
            l.v79 = (0_i64 as i128);
            l.v80 = (0_i64 as i128);
            l.v81 = (0_i64 as i128);
            // field: Frame::shadow ([f32; 4] @ +352)
            l.v82 = (0_i64 as i128);
            l.v83 = (0_i64 as i128);
            l.v84 = (0_i64 as i128);
            l.v85 = (0_i64 as i128);
            l.v86 = (0_i64 as i128);
            l.v87 = (0_i64 as i128);
            l.v88 = (0_i64 as i128);
            l.v89 = (0_i64 as i128);
            l.v90 = (0_i64 as i128);
            // *(int128_t *)v51 = (int128_t)__asm_movaps_92(v83);
            // field: Material::emissive ([f32; 4] @ +16) | *(int128_t *)(v51 + 16) = (int128_t)__asm_movaps_92(v85);
            // field: Material::uv0 ([f32; 4] @ +32) | *(int128_t *)(v51 + 32) = (int128_t)__asm_movaps_92(v87);
            // field: SceneSlot::generations (Vec<u32> @ +48) | *(int128_t *)(v51 + 48) = (int128_t)__asm_movaps_92(v90);
            l.v46 = ((l.v83 as i64) as i128);
            l.v47 = ((l.v85 as i64) as i128);
            l.v48 = ((l.v87 as i64) as i128);
            l.v49 = ((l.v90 as i64) as i128);
            l.v44 = ((l.v77 as i64) as i128);
            return Some(57);
        }
        50 => {
            return Some(53);
        }
        51 => {
            l.v91 = (0_i64 as i128);
            // field: Material::emissive ([f32; 4] @ +16)
            l.v92 = (0_i64 as i128);
            // field: Material::uv0 ([f32; 4] @ +32)
            l.v93 = (0_i64 as i128);
            l.v46 = ((l.v91 as i64) as i128);
            l.v47 = ((l.v92 as i64) as i128);
            l.v48 = ((l.v93 as i64) as i128);
            // field: SceneSlot::generations (Vec<u32> @ +48)
            l.v49 = (0_i64 as i128);
            l.v44 = ((l.v50 as i64) as i128);
            return Some(57);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(56);
        }
        54 => {
            return Some(45);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v94 = ((l.v49 as i64) as i128);
            l.v95 = ((l.v48 as i64) as i128);
            l.v96 = ((l.v47 as i64) as i128);
            l.v97 = ((l.v46 as i64) as i128);
            l.v98 = (0_i64 as i128);
            l.v99 = (0_i64 as i128);
            l.v100 = (0_i64 as i128);
            l.v101 = (0_i64 as i128);
            l.v102 = (0_i64 as i128);
            l.v103 = (0_i64 as i128);
            l.v104 = (0_i64 as i128);
            l.v105 = (0_i64 as i128);
            l.v106 = (0_i64 as i128);
            l.v107 = (0_i64 as i128);
            l.v108 = (0_i64 as i128);
            l.v109 = (0_i64 as i128);
            l.v110 = (0_i64 as i128);
            l.v111 = (0_i64 as i128);
            l.v112 = (0_i64 as i128);
            l.v113 = (0_i64 as i128);
            l.v114 = (l.v6.wrapping_sub(4_i64));
            l.v17 = ((l.v113 as i64) as i128);
            l.v18 = (0_i64 as i128);
            l.v19 = (0_i64 as i128);
            l.v20 = (0_i64 as i128);
            l.v45 = ((l.v44 as i64) as i128);
            l.v6 = l.v114;
            return Some(if (l.v114 == 0_i64) { 58 } else { 64 });
        }
        58 => {
            // *v15 = (int128_t)__asm_movaps_92(v105);
            // *v14 = (int128_t)__asm_movaps_92(v109);
            // *v13 = (int128_t)__asm_movaps_92(v113);
            // *(int128_t *)a1 = (int128_t)__asm_movaps_92(v101);
            return Some(if (l.v9 != 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(16);
        }
        60 => {
            return Some(63);
        }
        61 => {
            l._ret = 4_i64;
            return None;
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(66);
        }
        64 => {
            return Some(47);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return None;
        }
        _ => None,
    }
}

// evidence=retdec-exact | addr=0xc29a20 | size=1247B | source=crates/kr-render/src/scene.rs:744
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:744 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_c29a20(a1: i64, a2: i64, a3: i64, a4: i64) -> i64 {
    let mut l = LocalsC29A20 {
        a1,
        a2,
        a3,
        a4,
        result: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i128,
        v101: 0_i128,
        v102: 0_i128,
        v103: 0_i128,
        v104: 0_i128,
        v105: 0_i128,
        v106: 0_i128,
        v107: 0_i128,
        v108: 0_i128,
        v109: 0_i128,
        v11: 0_u64,
        v110: 0_i128,
        v111: 0_i128,
        v112: 0_i128,
        v113: 0_i128,
        v114: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i128,
        v18: 0_i128,
        v19: 0_i128,
        v2: 0_i64,
        v20: 0_i128,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_u32,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i128,
        v34: 0_i128,
        v35: 0_i128,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i128,
        v39: 0_i128,
        v4: 0_i64,
        v40: 0_i128,
        v41: 0_i128,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i128,
        v45: 0_i128,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_i64,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i64,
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
        v64: 0_i128,
        v65: 0_i128,
        v66: 0_i128,
        v67: 0_i128,
        v68: 0_i128,
        v69: 0_i128,
        v7: 0_i64,
        v70: 0_i128,
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v77: 0_i128,
        v78: 0_i128,
        v79: 0_i128,
        v8: 0_i64,
        v80: 0_i128,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i128,
        v88: 0_i128,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i128,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_i128,
        v95: 0_i128,
        v96: 0_i128,
        v97: 0_i128,
        v98: 0_i128,
        v99: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_c29a20_part0(&mut l, _pc),
            1 => sub_c29a20_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=native-exact | addr=0xc7c4a0 | size=1695B | source=crates/kr-render/src/scene.rs:843 | panic_locs=3
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:810 | confidence=high
pub fn sub_c7c4a0() {
    todo!()
}

#[inline]
unsafe fn reserve_aligned64_vec(hdr: *mut u64, _used: usize, additional: usize, align: usize, elem_size: usize) {
    let old_cap = *hdr as usize;
    let old_ptr = *hdr.add(1) as *mut u8;
    let cur_len = *hdr.add(2) as usize;
    let needed = cur_len.checked_add(additional).expect("capacity overflow");
    if needed <= old_cap {
        return;
    }
    let new_cap = needed.max(old_cap.saturating_mul(2)).max(4);
    let new_bytes = new_cap.checked_mul(elem_size).expect("capacity overflow");
    let new_layout = std::alloc::Layout::from_size_align(new_bytes, align).expect("invalid layout");
    let new_ptr = if old_cap == 0 {
        std::alloc::alloc(new_layout)
    } else {
        let old_bytes = old_cap.checked_mul(elem_size).expect("capacity overflow");
        let old_layout = std::alloc::Layout::from_size_align(old_bytes, align).expect("invalid layout");
        std::alloc::realloc(old_ptr, old_layout, new_bytes)
    };
    if new_ptr.is_null() {
        panic_oom_scene(align, new_bytes);
    }
    *hdr = new_cap as u64;
    *hdr.add(1) = new_ptr as u64;
}

#[inline]
unsafe fn raw_memcpy_scene(dest: *mut u8, src: *const u8, n: usize) {
    core::ptr::copy_nonoverlapping(src, dest, n);
}

// evidence=native-exact | addr=0xc8ee30 | size=332B | source=crates/kr-render/src/scene.rs:851 | panic_locs=2
// attributed_module=kr_render::renderer | attr_crate=kr-render | attr_source=crates/kr-render/src/renderer.rs:396 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c8ee30(a1: *const u8, a2: u64, a3: u32) -> u64 {
    use self::panic_oob_scene as sub_172658;
    use self::raw_memcpy_scene as memcpy;
    use self::reserve_aligned64_vec as sub_1b97a0;

    if a2 <= a3 as u64 {
        sub_172658(a3 as u64, a2, 0x31BFA20);
    }
    let mut result = 296 * a3 as u64;
    if *(a1.add(result as usize) as *const i64) != -1 {
        let v4 = a1.add(result as usize) as *const u64;
        let v5 = *v4.add(20);
        if v5 != 0 {
            let v6 = *v4.add(19) as *const u8;
            let v7 = *v4.add(4) as *mut u8;
            let v8 = *v4.add(5);
            let mut v9: u64 = 0;
            loop {
                let v14 = *(v6.add((4 * v9) as usize) as *const u32) as u64;
                if v8 <= v14 {
                    sub_172658(v14, v8, 0x31BEC60);
                }
                result = *(v7.add((432 * v14 + 200) as usize) as *const u64);
                if result != 0 {
                    let v15 = v7.add((432 * v14) as usize) as *mut u64;
                    *v15.add(39) = 0;
                    let r_ptr = result as *const u8;
                    let v11_ptr = *(r_ptr.add(64) as *const *const u8);
                    let v16 = *(r_ptr.add(72) as *const u64);
                    let v12: u64;
                    let v13: u64;
                    if v16 > *v15.add(37) {
                        let v10 = *(r_ptr.add(64) as *const *const u8);
                        sub_1b97a0(v15.add(37), 0, *(r_ptr.add(72) as *const u64) as usize, 16, 64);
                        v12 = *v15.add(39);
                        v13 = v12;
                        memcpy((*v15.add(38) as *mut u8).add((v12 << 6) as usize), v10, (v16 << 6) as usize);
                    } else {
                        v12 = 0;
                        v13 = 0;
                        if v16 != 0 {
                            memcpy((*v15.add(38) as *mut u8).add((v12 << 6) as usize), v11_ptr, (v16 << 6) as usize);
                        }
                    }
                    result = v16 + v13;
                    *v15.add(39) = result;
                }
                v9 += 1;
                if v5 == v9 {
                    break;
                }
            }
        }
    }
    result
}

// evidence=retdec-exact | addr=0xd2a5d6 | size=125B | source=crates/kr-render/src/scene.rs:900
// attributed_module=kr_render::scene | attr_crate=kr-render | attr_source=crates/kr-render/src/scene.rs:900 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_d2a5d6(a1: *mut u8, a2: *mut u32) {
    use self::panic_oob_scene as sub_172658;

    let v2 = *a2.add(2) as u64;
    let v7: i32;
    if v2 == 0xFFFFFFFF {
        v7 = 0;
    } else {
        let v3 = *(a2 as *const u64) as *const u8;
        if *(v3.add(40) as *const u64) <= v2 {
            sub_172658(*a2.add(2) as u64, *(v3.add(40) as *const u64), 0x31D38B8);
        }
        *a2.add(2) = *((*(v3.add(32) as *const u64) as *const u8).add((432 * v2 + 376) as usize) as *const u32);
        let v4 = *(v3.add(64) as *const u64);
        if v4 <= v2 {
            sub_172658(v2, v4, 0x31D38D0);
        }
        let v5 = *((*(v3.add(56) as *const u64) as *const u8).add((4 * v2) as usize) as *const i32);
        let v6 = *(v3.add(288) as *const i16);
        *(a1.add(4) as *mut u32) = v2 as u32;
        *(a1.add(8) as *mut i32) = v5;
        *(a1.add(12) as *mut i16) = v6;
        v7 = 1;
    }
    *(a1 as *mut i32) = v7;
}

#[cfg(test)]
mod batch_scene_lift_tests {
    use super::*;

    #[repr(C)]
    struct TestHandle {
        idx: u32,
        gen_id: u32,
        scene_id: u16,
        _pad: u16,
    }

    #[test]
    fn test_c2a710_c2be70_c4b490_c2bd40_d2a5d6_scene_ops() {
        let mut scenes = vec![0u8; 296 * 2];
        let mut nodes = vec![0u8; 432];
        let gens: [u32; 1] = [19];
        nodes[416] = 1;
        unsafe {
            *(nodes.as_mut_ptr().add(208) as *mut i32) = 4;
            *(nodes.as_mut_ptr().add(212) as *mut i32) = 3;
            *(nodes.as_mut_ptr().add(376) as *mut u32) = 0xFFFFFFFF;
            let s1 = scenes.as_mut_ptr().add(296);
            *(s1.add(288) as *mut u16) = 1;
            let s1_q = s1 as *mut u64;
            *s1_q.add(4) = nodes.as_mut_ptr() as u64;
            *s1_q.add(5) = 1;
            *s1_q.add(7) = gens.as_ptr() as u64;
            *s1_q.add(8) = 1;

            let h = TestHandle { idx: 0, gen_id: 19, scene_id: 1, _pad: 0 };
            let hp = &h as *const TestHandle as *const u32;

            // sub_c2a710: writes 12 bytes from a4 to node+244..+256
            let src12: [u32; 3] = [11, 22, 33];
            sub_c2a710(scenes.as_ptr() as u64, 2, hp, src12.as_ptr() as *const u8);
            assert_eq!((nodes.as_ptr().add(244) as *const u64).read_unaligned(), 11 | (22u64 << 32));
            assert_eq!(*(nodes.as_ptr().add(252) as *const u32), 33);

            // sub_c2be70: mode 3 writes +216, mode 4 writes +228
            sub_c2be70(scenes.as_ptr() as u64, 2, hp, 1.5);
            assert_eq!(*(nodes.as_ptr().add(216) as *const f32), 1.5);
            *(nodes.as_mut_ptr().add(212) as *mut i32) = 4;
            sub_c2be70(scenes.as_ptr() as u64, 2, hp, 2.75);
            assert_eq!(*(nodes.as_ptr().add(228) as *const f32), 2.75);

            // sub_c4b490: writes vec3 at +352..+364 and dirty flag at +412
            sub_c4b490(scenes.as_ptr() as u64, 2, hp, 3.0, 4.0, 5.0);
            assert_eq!(*(nodes.as_ptr().add(352) as *const f32), 3.0);
            assert_eq!(*(nodes.as_ptr().add(356) as *const f32), 4.0);
            assert_eq!(*(nodes.as_ptr().add(360) as *const f32), 5.0);
            assert_eq!(nodes[412], 1);

            // sub_c2bd40: updates active camera node from renderer struct
            let mut r = vec![0u8; 11272];
            *(r.as_mut_ptr().add(2400) as *mut i32) = 1;
            *(r.as_mut_ptr().add(2404) as *mut u32) = 0;
            *(r.as_mut_ptr().add(2408) as *mut i32) = 19;
            *(r.as_mut_ptr().add(2412) as *mut u16) = 1;
            *(r.as_mut_ptr().add(11256) as *mut u64) = scenes.as_ptr() as u64;
            *(r.as_mut_ptr().add(11264) as *mut u64) = 2;
            let cfg: [u32; 4] = [1, 44, 55, 66];
            sub_c2bd40(r.as_ptr(), cfg.as_ptr() as *const u8, 1, 90.0);
            assert_eq!((nodes.as_ptr().add(244) as *const u64).read_unaligned(), 44 | (55u64 << 32));
            assert_eq!(*(nodes.as_ptr().add(252) as *const u32), 66);
            assert_eq!(*(nodes.as_ptr().add(256) as *const f32), 90.0);

            // sub_d2a5d6: advances linked-list iterator over scene nodes
            let mut iter: [u32; 4] = [0; 4];
            *(iter.as_mut_ptr() as *mut u64) = s1 as u64;
            iter[2] = 0;
            let mut out = [0u8; 16];
            sub_d2a5d6(out.as_mut_ptr(), iter.as_mut_ptr());
            assert_eq!(*(out.as_ptr() as *const i32), 1);
            assert_eq!(*(out.as_ptr().add(4) as *const u32), 0);
            assert_eq!(*(out.as_ptr().add(8) as *const i32), 19);
            assert_eq!(*(out.as_ptr().add(12) as *const i16), 1);
            assert_eq!(iter[2], 0xFFFFFFFF);
            sub_d2a5d6(out.as_mut_ptr(), iter.as_mut_ptr());
            assert_eq!(*(out.as_ptr() as *const i32), 0);
        }
    }
}

// evidence=native-exact | addr=0xc55620 | size=2698B | source=crates/kr-render/src/scene.rs:2405 | panic_locs=8
pub fn sub_c55620() {
    todo!()
}

// evidence=native-neighbor | addr=0xc24100 | size=725B | source=crates/kr-render/src/scene.rs:? | panic_locs=0
pub fn sub_c24100() {
    todo!()
}

// evidence=native-neighbor | addr=0xc4a960 | size=2859B | source=crates/kr-render/src/scene.rs:? | panic_locs=0
pub fn sub_c4a960() {
    todo!()
}

// evidence=native-neighbor | addr=0xc7c3f0 | size=51B | source=crates/kr-render/src/scene.rs:? | panic_locs=0
pub fn sub_c7c3f0() {
    todo!()
}

// evidence=native-neighbor | addr=0xc7c430 | size=24B | source=crates/kr-render/src/scene.rs:? | panic_locs=0
pub fn sub_c7c430() {
    todo!()
}

// evidence=native-neighbor | addr=0xc7c450 | size=75B | source=crates/kr-render/src/scene.rs:? | panic_locs=0
pub fn sub_c7c450() {
    todo!()
}

// evidence=native-neighbor | addr=0xc7cbe0 | size=38B | source=crates/kr-render/src/scene.rs:? | panic_locs=0
pub fn sub_c7cbe0() {
    todo!()
}

#[cfg(test)]
mod scene_lifted_batch_tests {
    use super::*;

    fn make_world(nodes: &mut [u8], gens: &mut [i32], count: usize, root: u32, world_id: i16) -> [u64; 40] {
        let mut world = [0u64; 40];
        world[4] = nodes.as_mut_ptr() as u64;
        world[5] = count as u64;
        world[7] = gens.as_mut_ptr() as u64;
        world[8] = count as u64;
        unsafe {
            let b = world.as_mut_ptr() as *mut u8;
            *(b.add(284) as *mut u32) = root;
            *(b.add(288) as *mut i16) = world_id;
        }
        world
    }

    unsafe fn init_node(nodes: &mut [u8], idx: usize, parent: i32, first_child: i32, last_child: i32, prev_sib: i32, next_sib: i32) {
        let p = nodes.as_mut_ptr().add(idx * 432);
        *(p.add(364) as *mut i32) = parent;
        *(p.add(368) as *mut i32) = last_child;
        *(p.add(372) as *mut i32) = first_child;
        *(p.add(376) as *mut i32) = prev_sib;
        *(p.add(380) as *mut i32) = next_sib;
        *p.add(416) = 1;
    }

    #[test]
    fn test_7a1200_extract_pair() {
        let mut src_buf = [0u64; 32];
        let src = unsafe { core::slice::from_raw_parts_mut(src_buf.as_mut_ptr() as *mut u8, 256) };
        let mut out = [0i32; 3];
        unsafe {
            *(src.as_mut_ptr().add(208) as *mut u32) = 2;
            *(src.as_mut_ptr().add(212) as *mut u32) = 42;
            *(src.as_mut_ptr().add(216) as *mut i32) = -7;
            sub_7a1200(out.as_mut_ptr(), src.as_ptr());
            assert_eq!(out, [1, 42, -7]);

            let mut inner_buf = [0u64; 5];
            let inner = core::slice::from_raw_parts_mut(inner_buf.as_mut_ptr() as *mut u8, 40);
            *(inner.as_mut_ptr().add(32) as *mut u32) = 99;
            *(inner.as_mut_ptr().add(36) as *mut i32) = 13;
            *(src.as_mut_ptr().add(208) as *mut u32) = 3;
            *(src.as_mut_ptr().add(216) as *mut *const u8) = inner.as_ptr();
            out = [0; 3];
            sub_7a1200(out.as_mut_ptr(), src.as_ptr());
            assert_eq!(out, [1, 99, 13]);

            *(src.as_mut_ptr().add(208) as *mut u32) = 0;
            out = [9; 3];
            sub_7a1200(out.as_mut_ptr(), src.as_ptr());
            assert_eq!(out[0], 0);
        }
    }

    #[test]
    fn test_bba200_bc5da0_c7c3a0_tree_links() {
        let mut nodes = vec![0u8; 432 * 3];
        let mut gens = [1i32, 2, 3];
        unsafe {
            init_node(&mut nodes, 0, -1, -1, -1, -1, -1);
            init_node(&mut nodes, 1, -1, -1, -1, -1, -1);
            init_node(&mut nodes, 2, -1, -1, -1, -1, -1);
            let mut world = make_world(&mut nodes, &mut gens, 3, 0, 0);

            let mut handle_a = [0u8; 12];
            *(handle_a.as_mut_ptr() as *mut u32) = 1;
            *(handle_a.as_mut_ptr().add(4) as *mut u32) = 2;
            let mut handle_b = [0u8; 12];
            *(handle_b.as_mut_ptr() as *mut u32) = 2;
            *(handle_b.as_mut_ptr().add(4) as *mut u32) = 3;

            sub_c7c3a0(world.as_mut_ptr(), handle_a.as_ptr() as *const u32);
            let n0 = nodes.as_ptr();
            let n1 = nodes.as_ptr().add(432);
            assert_eq!(*(n0.add(372) as *const i32), 1);
            assert_eq!(*(n1.add(364) as *const i32), 0);

            sub_bc5da0(
                world.as_mut_ptr(),
                handle_a.as_ptr() as *const u32,
                handle_b.as_ptr() as *const u32,
            );
            let n2 = nodes.as_ptr().add(432 * 2);
            assert_eq!(*(n1.add(372) as *const i32), 2);
            assert_eq!(*(n2.add(364) as *const i32), 1);

            sub_bba200(world.as_mut_ptr(), 2, 3);
            assert_eq!(*(n2.add(364) as *const i32), -1);
            assert_eq!(*(n1.add(372) as *const i32), -1);
            assert_eq!(*(n1.add(368) as *const i32), -1);
            assert_eq!(*n2.add(413), 1);
        }
    }

    #[test]
    fn test_c75ba0_set_layer_mask_subtree() {
        let mut nodes = vec![0u8; 432 * 2];
        let mut gens = [5i32, 6];
        unsafe {
            init_node(&mut nodes, 0, -1, 1, 1, -1, -1);
            init_node(&mut nodes, 1, 0, -1, -1, -1, -1);
            let world = make_world(&mut nodes, &mut gens, 2, 0, 0);
            sub_c75ba0(world.as_ptr(), 0, 5, 3);
            assert_eq!(*(nodes.as_ptr().add(320) as *const i32), 1 << 3);
            assert_eq!(*(nodes.as_ptr().add(432 + 320) as *const i32), 1 << 3);
        }
    }

    #[test]
    fn test_c591e0_find_node_by_name8() {
        let mut nodes = vec![0u8; 432 * 2];
        let mut gens = [4i32, 9];
        let target_name = u64::from_le_bytes(*b"hero1234");
        let name_bytes = b"hero1234";
        unsafe {
            init_node(&mut nodes, 0, -1, 1, 1, -1, -1);
            init_node(&mut nodes, 1, 0, -1, -1, -1, -1);
            let p1 = nodes.as_mut_ptr().add(432);
            *(p1.add(128) as *mut *const u8) = name_bytes.as_ptr();
            *(p1.add(136) as *mut u64) = 8;
            let world = make_world(&mut nodes, &mut gens, 2, 0, 7);
            let mut out = [0u32; 4];
            sub_c591e0(out.as_mut_ptr(), world.as_ptr() as *const u8, &target_name);
            assert_eq!(out[0], 1);
            assert_eq!(out[1], 1);
            assert_eq!(out[2], 9);
            assert_eq!(*(out.as_ptr() as *const u16).add(6), 7);

            let missing_name = u64::from_le_bytes(*b"nope0000");
            sub_c591e0(out.as_mut_ptr(), world.as_ptr() as *const u8, &missing_name);
            assert_eq!(out[0], 0);
        }
    }

    #[test]
    fn test_c4a720_mark_matching_dirty() {
        let mut nodes = vec![0u8; 432];
        let mut gens = [11i32];
        let mut world = make_world(&mut nodes, &mut gens, 1, 0, 0);
        unsafe {
            init_node(&mut nodes, 0, -1, -1, -1, -1, -1);
            let mut entry = [0u8; 80];
            *(entry.as_mut_ptr().add(48) as *mut i32) = 5;
            *(entry.as_mut_ptr().add(52) as *mut i32) = 6;
            *(entry.as_mut_ptr().add(56) as *mut i16) = 2;
            *(entry.as_mut_ptr().add(60) as *mut u32) = 0;
            *(entry.as_mut_ptr().add(64) as *mut i32) = 11;
            *(entry.as_mut_ptr().add(68) as *mut u16) = 0;

            let mut host = vec![0u8; 11272];
            *(host.as_mut_ptr().add(2136) as *mut *mut u8) = entry.as_mut_ptr();
            *(host.as_mut_ptr().add(2144) as *mut u64) = 1;
            *(host.as_mut_ptr().add(11256) as *mut *mut u8) = world.as_mut_ptr() as *mut u8;
            *(host.as_mut_ptr().add(11264) as *mut u64) = 1;

            let mut key = [0u8; 12];
            *(key.as_mut_ptr() as *mut i32) = 5;
            *(key.as_mut_ptr().add(4) as *mut i32) = 6;
            *(key.as_mut_ptr().add(8) as *mut i16) = 2;
            sub_c4a720(host.as_mut_ptr(), key.as_ptr() as *const i32);
            assert_eq!(entry[72], 1);
            assert_eq!(nodes[405], 1);
        }
    }

    #[test]
    fn test_c53e40_iter_dead_nodes() {
        let mut nodes = vec![0u8; 432];
        let mut gens = [1i32];
        let mut world = make_world(&mut nodes, &mut gens, 1, 0, 0);
        unsafe {
            let mut slot_owner = [0u64; 3];
            slot_owner[1] = world.as_mut_ptr() as u64;
            slot_owner[2] = 1;
            let slot_owner_ptr: *const u64 = slot_owner.as_ptr();

            let mut item = [0u8; 48];
            *(item.as_mut_ptr().add(24) as *mut u32) = 0;
            *(item.as_mut_ptr().add(28) as *mut i32) = 1;
            *(item.as_mut_ptr().add(32) as *mut u16) = 0;
            core::ptr::write_unaligned(item.as_mut_ptr().add(36) as *mut u64, 0xDEADBEEF);

            let ctrl = [0xFFu8; 16];
            let mut iter = [0u64; 6];
            iter[0] = item.as_ptr().add(48) as u64;
            iter[1] = ctrl.as_ptr() as u64;
            *((iter.as_mut_ptr() as *mut u8).add(24) as *mut u16) = 1;
            iter[4] = 1;
            iter[5] = &slot_owner_ptr as *const *const u64 as u64;

            let mut out = [0u8; 16];
            sub_c53e40(out.as_mut_ptr(), iter.as_mut_ptr());
            assert_eq!(*(out.as_ptr() as *const i32), 1);
            assert_eq!(core::ptr::read_unaligned(out.as_ptr().add(4) as *const u64), 0xDEADBEEF);
        }
    }

    #[test]
    fn test_c8ee30_copy_node_matrices() {
        let mut nodes = vec![0u8; 432];
        let mut gens = [1i32];
        let mut dst_buf = vec![0u8; 64 * 2];
        let src_buf = vec![0xABu8; 64];
        let mut skin = [0u8; 80];
        let list: [u32; 1] = [0];
        unsafe {
            *(skin.as_mut_ptr().add(64) as *mut *const u8) = src_buf.as_ptr();
            *(skin.as_mut_ptr().add(72) as *mut u64) = 1;
            *(nodes.as_mut_ptr().add(200) as *mut *const u8) = skin.as_ptr();
            *(nodes.as_mut_ptr().add(37 * 8) as *mut u64) = 2;
            *(nodes.as_mut_ptr().add(38 * 8) as *mut *mut u8) = dst_buf.as_mut_ptr();

            let mut world = make_world(&mut nodes, &mut gens, 1, 0, 0);
            world[19] = list.as_ptr() as u64;
            world[20] = 1;
            let ret = sub_c8ee30(world.as_ptr() as *const u8, 1, 0);
            assert_eq!(ret, 1);
            assert_eq!(*(nodes.as_ptr().add(39 * 8) as *const u64), 1);
            assert_eq!(&dst_buf[..64], &src_buf[..]);
        }
    }
}
