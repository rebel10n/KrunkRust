// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/vshadow.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

#[inline(never)]
fn panic_oob_vshadow(idx: u64, len: u64, _loc: usize) -> ! {
    panic!("vshadow index out of bounds: the len is {} but the index is {}", len, idx);
}

// evidence=retdec-exact | addr=0xcc1c60 | size=348B | source=crates/kr-render/src/vshadow.rs:189
// attributed_module=kr_render::vshadow | attr_crate=kr-render | attr_source=crates/kr-render/src/vshadow.rs:189 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_cc1c60(a1: *mut f64, a2: *const u64, a3: u32) {
    use self::panic_oob_vshadow as sub_172658;

    let v7 = a3 as u64;
    let a2_b = a2 as *const u8;
    let cache = *(a2_b as *const u64) as *const u8;
    if *(cache.add(16) as *const u64) <= v7 {
        sub_172658(v7, *(cache.add(16) as *const u64), 0x31BD658);
    }
    let v8 = *(cache.add(8) as *const u64) as *mut u8;
    let v9 = v8.add((32 * v7) as usize);
    let a1_b = a1 as *mut u8;
    if *v8.add((32 * v7) as usize) != 0 {
        *(a1_b.add(16) as *mut u64) = *(v9.add(24) as *const u64);
        (a1_b as *mut u128).write_unaligned((v9.add(8) as *const u128).read_unaligned());
    } else {
        let v10 = *(*(a2_b.add(8) as *const u64) as *const u64) as *const u8;
        if *(v10.add(264) as *const u64) <= v7 {
            sub_172658(v7, *(v10.add(264) as *const u64), 0x31BD670);
        }
        let v11 = *(v10.add(256) as *const u64) as *const u8;
        let v12 = (48 * v7) as usize;
        let v13 = *(v11.add(v12) as *const f32);
        let v14_bits = *(v11.add(v12 + 4) as *const u32);
        let v15 = *(v11.add(v12 + 8) as *const f32);
        let v16 = *(a2_b.add(16) as *const u64) as *const u8;
        let mut a7 = [0.0f64; 2];
        a7[0] = v13 as f64;
        let mut v14 = [0.0f64; 2];
        v14[0] = f32::from_bits(v14_bits) as f64;
        let mut v17 = [0.0f64; 2];
        v17[0] = v15 as f64;
        let mut v18 = [*(v16.add(88) as *const f64), 0.0];
        v18[0] = v18[0] * v15 as f64
            + *(v16.add(56) as *const f64) * v14[0]
            + *(v16.add(24) as *const f64) * a7[0]
            + *(v16.add(120) as *const f64);
        let out_z = (*(v16.add(80) as *const f64) * v15 as f64
            + *(v16.add(48) as *const f64) * v14[0]
            + *(v16.add(16) as *const f64) * a7[0]
            + *(v16.add(112) as *const f64))
            / v18[0];
        let c0 = *(v16 as *const [f64; 2]);
        let c1 = *(v16.add(32) as *const [f64; 2]);
        let c2 = *(v16.add(64) as *const [f64; 2]);
        let c3 = *(v16.add(96) as *const [f64; 2]);
        let xy: [f64; 2] = [
            ((c2[0] * v17[0]) + ((c1[0] * v14[0]) + (c0[0] * a7[0])) + c3[0]) / v18[0],
            ((c2[1] * v17[0]) + ((c1[1] * v14[0]) + (c0[1] * a7[0])) + c3[1]) / v18[0],
        ];
        *(a1_b as *mut [f64; 2]) = xy;
        *(a1_b.add(16) as *mut f64) = out_z;
        *(v9 as *mut u64) = 1;
        (v9.add(8) as *mut u128).write_unaligned((a1_b as *const u128).read_unaligned());
        *(v9.add(24) as *mut u64) = *(a1_b.add(16) as *const u64);
    }
}

#[cfg(test)]
mod vshadow_lift_tests {
    use super::*;

    #[test]
    fn test_cc1c60_project_and_cache() {
        let mut cache_entries = vec![0u8; 32];
        let cache_hdr: [u64; 3] = [0, cache_entries.as_mut_ptr() as u64, 1];

        let mut verts = vec![0u8; 48];
        unsafe {
            *(verts.as_mut_ptr() as *mut f32) = 2.0;
            *(verts.as_mut_ptr().add(4) as *mut f32) = 4.0;
            *(verts.as_mut_ptr().add(8) as *mut f32) = 6.0;
        }
        let mut mesh = vec![0u64; 34];
        mesh[32] = verts.as_ptr() as u64;
        mesh[33] = 1;
        let mesh_ptr = mesh.as_ptr() as u64;

        // Column-major matrix: scale x,y,z by 2, translate by (1, 2, 3), w = 2.0
        let mat: [f64; 16] = [
            2.0, 0.0, 0.0, 0.0,
            0.0, 2.0, 0.0, 0.0,
            0.0, 0.0, 2.0, 0.0,
            1.0, 2.0, 3.0, 2.0,
        ];
        let ctx: [u64; 3] = [cache_hdr.as_ptr() as u64, &mesh_ptr as *const u64 as u64, mat.as_ptr() as u64];
        let mut out = [0.0f64; 3];
        unsafe {
            sub_cc1c60(out.as_mut_ptr(), ctx.as_ptr(), 0);
            assert_eq!(out, [2.5, 5.0, 7.5]);
            assert_eq!(*(cache_entries.as_ptr() as *const u64), 1);

            // Second call hits cache even with modified vertex
            *(verts.as_mut_ptr() as *mut f32) = 999.0;
            let mut out2 = [0.0f64; 3];
            sub_cc1c60(out2.as_mut_ptr(), ctx.as_ptr(), 0);
            assert_eq!(out2, [2.5, 5.0, 7.5]);
        }
    }
}

// evidence=native-exact | addr=0xcab320 | size=24202B | source=crates/kr-render/src/vshadow.rs:456 | panic_locs=20
// attributed_module=kr_render::vshadow | attr_crate=kr-render | attr_source=crates/kr-render/src/vshadow.rs:142 | confidence=high
pub fn sub_cab320() {
    todo!()
}
