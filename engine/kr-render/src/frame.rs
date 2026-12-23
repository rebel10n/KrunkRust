// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-render/src/frame.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0xc8ef80 | size=7597B | source=crates/kr-render/src/frame.rs:490 | panic_locs=4
pub fn sub_c8ef80() {
    todo!()
}

#[inline(never)]
fn panic_oob_frame(idx: u64, len: u64, _loc: usize) -> ! {
    panic!("frame index out of bounds: the len is {} but the index is {}", len, idx);
}

#[inline]
fn fmax_lhs(a: f32, b: f32) -> f32 {
    if b.is_nan() { a } else { a.max(b) }
}

#[inline]
fn fsqrt_f32(x: f32) -> f32 {
    x.sqrt()
}

// evidence=native-exact | addr=0xc9f720 | size=521B | source=crates/kr-render/src/frame.rs:613 | panic_locs=2
// attributed_module=kr_render::frame | attr_crate=kr-render | attr_source=crates/kr-render/src/frame.rs:613 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_c9f720(a1: *const u64, a2: u64, a3: *mut u8) {
    use self::fmax_lhs as fmaxf;
    use self::fsqrt_f32 as fsqrt;
    use self::panic_oob_frame as sub_172658;

    let v3 = *a1 as *const u64;
    let v4 = (v3 as *const u8).add(112).cast::<u64>().read();
    if a2 >= v4 {
        sub_172658(a2, v4, 0x31BD610);
    }
    let v5 = *(((*v3.add(13)) as *const u8).add((4 * a2) as usize) as *const u32) as u64;
    if *v3.add(5) <= v5 {
        sub_172658(v5, *v3.add(5), 0x31BD628);
    }
    let v6 = (*v3.add(4) as *const u8).add((432 * v5) as usize);
    let v7 = (v6.add(64) as *const [f32; 4]).read_unaligned();
    let v8 = (v6.add(80) as *const [f32; 4]).read_unaligned();
    let v9 = (v6.add(96) as *const [f32; 4]).read_unaligned();
    let s0 = v7[2] * v7[2] + (v7[1] * v7[1] + v7[0] * v7[0]);
    let s1 = v8[2] * v8[2] + (v8[1] * v8[1] + v8[0] * v8[0]);
    let m01 = fmaxf(s0, s1);
    let s2 = v9[2] * v9[2] + (v9[1] * v9[1] + v9[0] * v9[0]);
    let mut radius = fsqrt(fmaxf(m01, s2));
    let v23 = *(v6.add(208) as *const i32);
    let mut pos = (v6.add(112) as *const [f32; 4]).read_unaligned();
    if v23 != 1 {
        if v23 != 2 {
            let w = if v23 == 5 { f32::from_bits(0x4E6E6B28u32) } else { 0.0 };
            (a3 as *mut [f32; 4]).write_unaligned([pos[0], pos[1], pos[2], w]);
            *a3.add(16) = 0;
            return;
        }
        radius *= 0.70710683;
        let v27 = *v6.add(408);
        (a3 as *mut [f32; 4]).write_unaligned([pos[0], pos[1], pos[2], radius]);
        *a3.add(16) = v27;
        return;
    }
    let v28 = *(v6.add(212) as *const u32) as u64;
    if *a1.add(2) <= v28 {
        (a3 as *mut [f32; 4]).write_unaligned([0.0; 4]);
        *a3.add(16) = 0;
        return;
    }
    let v30 = *a1.add(1) as *const u8;
    let v31 = (5 * v28) as usize;
    if *v30.add(4 * v31 + 16) != 1 {
        (a3 as *mut [f32; 4]).write_unaligned([0.0; 4]);
        *a3.add(16) = 0;
        return;
    }
    if *(v6.add(384) as *const i32) == 1 {
        let ox = *(v6.add(388) as *const f32);
        let oy = *(v6.add(392) as *const f32);
        let oz = *(v6.add(396) as *const f32);
        let cx = (oz * v9[0]) + ((oy * v8[0]) + (v7[0] * ox)) + pos[0];
        let cy = (oz * v9[1]) + ((oy * v8[1]) + (v7[1] * ox)) + pos[1];
        let cz = (oz * v9[2]) + ((oy * v8[2]) + (v7[2] * ox)) + pos[2];
        pos = [cx, cy, cz, 0.0];
        radius *= *(v6.add(400) as *const f32);
        let v27 = *v6.add(408);
        (a3 as *mut [f32; 4]).write_unaligned([pos[0], pos[1], pos[2], radius]);
        *a3.add(16) = v27;
        return;
    }
    let v32 = v30.add(4 * v31) as *const f32;
    let cx = (v9[0] * *v32.add(2)) + ((v8[0] * *v32.add(1)) + (v7[0] * *v32)) + pos[0];
    let cy = (v9[1] * *v32.add(2)) + ((v8[1] * *v32.add(1)) + (v7[1] * *v32)) + pos[1];
    let cz = (v9[2] * *v32.add(2)) + ((v8[2] * *v32.add(1)) + (v7[2] * *v32)) + pos[2];
    radius *= *v32.add(3);
    let v34 = *v6.add(408);
    (a3 as *mut [f32; 4]).write_unaligned([cx, cy, cz, radius]);
    *a3.add(16) = v34;
}

#[cfg(test)]
mod frame_lift_tests {
    use super::*;

    #[test]
    fn test_c9f720_bounding_sphere_variants() {
        let mut nodes = vec![0u8; 432];
        let indices: [u32; 1] = [0];
        let mut scene = vec![0u64; 15];
        scene[4] = nodes.as_ptr() as u64;
        scene[5] = 1;
        scene[13] = indices.as_ptr() as u64;
        scene[14] = 1;

        let mut bounds = vec![0u8; 20];
        unsafe {
            // basis scale (2, 3, 4), translation (10, 20, 30)
            *(nodes.as_mut_ptr().add(64) as *mut [f32; 4]) = [2.0, 0.0, 0.0, 0.0];
            *(nodes.as_mut_ptr().add(80) as *mut [f32; 4]) = [0.0, 3.0, 0.0, 0.0];
            *(nodes.as_mut_ptr().add(96) as *mut [f32; 4]) = [0.0, 0.0, 4.0, 0.0];
            *(nodes.as_mut_ptr().add(112) as *mut [f32; 4]) = [10.0, 20.0, 30.0, 1.0];
            nodes[408] = 1;

            // bounds entry 0: center (1, 2, 3), radius 5.0, valid=1
            *(bounds.as_mut_ptr() as *mut [f32; 4]) = [1.0, 2.0, 3.0, 5.0];
            bounds[16] = 1;

            let ctx: [u64; 3] = [scene.as_ptr() as u64, bounds.as_ptr() as u64, 1];
            let mut out = [0u8; 20];

            // kind=1 (mesh with external bounds): center = (12, 26, 42), radius = 4 * 5 = 20
            *(nodes.as_mut_ptr().add(208) as *mut i32) = 1;
            sub_c9f720(ctx.as_ptr(), 0, out.as_mut_ptr());
            let s = (out.as_ptr() as *const [f32; 4]).read_unaligned();
            assert_eq!(s, [12.0, 26.0, 42.0, 20.0]);
            assert_eq!(out[16], 1);

            // kind=2 (light/octahedron): radius = 4 * 0.70710683
            *(nodes.as_mut_ptr().add(208) as *mut i32) = 2;
            sub_c9f720(ctx.as_ptr(), 0, out.as_mut_ptr());
            let s2 = (out.as_ptr() as *const [f32; 4]).read_unaligned();
            assert_eq!(s2[0..3], [10.0, 20.0, 30.0]);
            assert!((s2[3] - 4.0 * 0.70710683).abs() < 1e-5);

            // kind=5 (infinite): radius = 1e9
            *(nodes.as_mut_ptr().add(208) as *mut i32) = 5;
            sub_c9f720(ctx.as_ptr(), 0, out.as_mut_ptr());
            let s5 = (out.as_ptr() as *const [f32; 4]).read_unaligned();
            assert_eq!(s5[3].to_bits(), 0x4E6E6B28u32);
            assert_eq!(out[16], 0);
        }
    }
}
