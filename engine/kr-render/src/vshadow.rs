// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/vshadow.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=retdec-exact | addr=0xcc1c60 | size=348B | source=crates/kr-render/src/vshadow.rs:189
// attributed_module=kr_render::vshadow | attr_crate=kr-render | attr_source=crates/kr-render/src/vshadow.rs:189 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens)]
pub fn sub_cc1c60(a1: i64, a2: i64, a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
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
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i128 = 0_i128;
    let mut v4: u64 = 0_u64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    v1 = a1;
    v2 = (0_i64 as u64);
    // field: Material::emissive ([f32; 4] @ +16)
    v3 = (a2.wrapping_add(16_i64));
    v4 = (0_i64 as u64);
    if ((v4 as i64) <= (v2 as i64)) {
        panic!("index out of bounds");
        v5 = (v4 as i64);
        panic!("index out of bounds");
    }
    v7 = 0_i64;
    // field: Material::uv0 ([f32; 4] @ +32)
    v8 = 0_i64;
    if (0_i64 != 0_i64) {
        // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)(a1 + 16) = *(int64_t *)(v8 + 24);
        // __asm_movups_94(*(int128_t *)&v1, __asm_movups(*(int128_t *)(v8 + 8)));
        return result;
    }
    v9 = 0_i64;
    v10 = (0_i64 as u64);
    if ((v10 as i64) <= (v2 as i64)) {
        v5 = (v10 as i64);
        panic!("index out of bounds");
    }
    // field: Frame::cam_pos ([f32; 4] @ +256)
    v11 = 0_i64;
    v12 = (0_i64 as i128);
    v13 = (0_i64 as i128);
    v14 = (0_i64 as i128);
    v15 = 0_i64;
    v16 = (0_i64 as i128);
    v17 = (0_i64 as i128);
    // __asm_xorps(v12, v12);
    v18 = (0_i64 as i128);
    // field: Material::emissive ([f32; 4] @ +16)
    v19 = (0_i64 as i128);
    // field: SceneSlot::nodes (Vec<SceneNode> @ +24)
    v20 = (0_i64 as i128);
    // field: SceneSlot::generations (Vec<u32> @ +48)
    v21 = (0_i64 as i128);
    v22 = (0_i64 as i128);
    // field: Material::pbr ([f32; 4] @ +80)
    v23 = (0_i64 as i128);
    v24 = (0_i64 as i128);
    // field: Material::wave ([f32; 4] @ +112)
    v25 = (0_i64 as i128);
    v26 = (0_i64 as i128);
    v27 = (0_i64 as i128);
    v28 = (0_i64 as i128);
    // field: Material::uv0 ([f32; 4] @ +32)
    v29 = (0_i64 as i128);
    // field: Material::specular ([f32; 4] @ +64)
    v30 = (0_i64 as i128);
    // field: Material::extra ([f32; 4] @ +96)
    v31 = (0_i64 as i128);
    v32 = (0_i64 as i128);
    v33 = (0_i64 as i128);
    v34 = (0_i64 as i128);
    v35 = (0_i64 as i128);
    // __asm_movupd_105(v35, v34);
    // field: Material::emissive ([f32; 4] @ +16) | *(int64_t *)((int64_t)v35 + 16) = __asm_movsd_103(v27);
    // *(int64_t *)v8 = 1;
    v36 = (0_i64 as i128);
    // __asm_movups_94(*(int128_t *)(v8 + 8), __asm_movups(v36));
    // field: SceneSlot::nodes (Vec<SceneNode> @ +24) | *(int64_t *)(v8 + 24) = *(int64_t *)((int64_t)v36 + 16);
    return result;
    0_i64
}

// evidence=native-exact | addr=0xcab320 | size=24202B | source=crates/kr-render/src/vshadow.rs:456 | panic_locs=20
// attributed_module=kr_render::vshadow | attr_crate=kr-render | attr_source=crates/kr-render/src/vshadow.rs:142 | confidence=high
pub fn sub_cab320() {
    todo!()
}
