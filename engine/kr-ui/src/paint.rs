// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/paint.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0x10e6a80 | size=2533B | source=crates/kr-ui/src/paint.rs:317 | panic_locs=6
// attributed_module=kr_ui::paint | attr_crate=kr-ui | attr_source=crates/kr-ui/src/paint.rs:1621 | confidence=high
pub fn sub_10e6a80() {
    todo!()
}

// evidence=native-exact | addr=0x10f2d20 | size=19624B | source=crates/kr-ui/src/paint.rs:317 | panic_locs=3
// attributed_module=kr_ui::paint | attr_crate=kr-ui | attr_source=crates/kr-ui/src/paint.rs:739 | confidence=high
pub fn sub_10f2d20() {
    todo!()
}

// evidence=native-exact | addr=0x11340b0 | size=2326B | source=crates/kr-ui/src/paint.rs:529 | panic_locs=3
pub fn sub_11340b0() {
    todo!()
}

// evidence=native-exact | addr=0x10e7470 | size=1057B | source=crates/kr-ui/src/paint.rs:853 | panic_locs=2
// attributed_module=kr_ui::paint | attr_crate=kr-ui | attr_source=crates/kr-ui/src/paint.rs:853 | confidence=high
pub fn sub_10e7470() {
    todo!()
}

// evidence=native-exact | addr=0x10ebfe0 | size=10621B | source=crates/kr-ui/src/paint.rs:942 | panic_locs=7
// attributed_module=kr_ui::paint | attr_crate=kr-ui | attr_source=crates/kr-ui/src/paint.rs:878 | confidence=high
pub fn sub_10ebfe0() {
    todo!()
}

// evidence=native-exact | addr=0x10eb8c0 | size=1819B | source=crates/kr-ui/src/paint.rs:1369 | panic_locs=2
// attributed_module=kr_ui::paint | attr_crate=kr-ui | attr_source=crates/kr-ui/src/paint.rs:1369 | confidence=high
pub fn sub_10eb8c0() {
    todo!()
}

// evidence=native-exact | addr=0x10eb3c0 | size=1064B | source=crates/kr-ui/src/paint.rs:1571 | panic_locs=1
// attributed_module=kr_ui::paint | attr_crate=kr-ui | attr_source=crates/kr-ui/src/paint.rs:1571 | confidence=high
pub fn sub_10eb3c0() {
    todo!()
}

// evidence=native-exact | addr=0x11457a0 | size=21971B | source=crates/kr-ui/src/paint.rs:1774 | panic_locs=20
pub fn sub_11457a0() {
    todo!()
}

// evidence=native-exact | addr=0x1134c20 | size=3068B | source=crates/kr-ui/src/paint.rs:2791 | panic_locs=1
pub fn sub_1134c20() {
    todo!()
}

// evidence=native-exact | addr=0x110a760 | size=6817B | source=crates/kr-ui/src/paint.rs:2993 | panic_locs=7
// attributed_module=kr_ui::draw | attr_crate=kr-ui | attr_source=crates/kr-ui/src/draw.rs:702 | confidence=high
pub fn sub_110a760() {
    todo!()
}

// evidence=ida-hexrays | addr=0x11452e0 | size=590B | source=crates/kr-ui/src/paint.rs:2993
pub unsafe fn sub_11452e0(a1: *mut u64, a2: *const u64, a3: *mut u64) -> u64 {
    let mut v3 = *a3;
    let v4 = *a3.add(1);
    if v3 >= v4 {
        *a1 = 0;
        return 0;
    }
    let v5 = *a3.add(2);
    let v6 = v5.wrapping_add(1);
    let p_meta = *a2 as *const u8;
    let p_x = *a2.add(1) as *const f32;
    let p_y = *a2.add(2) as *const f32;
    if v6 > 3 {
        let v9 = if v3 >= 4 { *a3 } else { 3 };
        let v10 = v9.wrapping_add(1);
        let mut v11 = v3.wrapping_add(1);
        loop {
            if v11.wrapping_sub(v9) == 1 {
                *a3 = v10;
                panic!("index out of bounds: the len is 4 but the index is {}", v10);
            }
            if *p_x.add(v11 as usize) - *p_x.add(v11 as usize - 1) > 0.0099999998_f32 {
                *a3 = v11;
                panic!("index out of bounds: the len is 4 but the index is {}", v6);
            }
            let v13 = v11.wrapping_sub(v4).wrapping_add(1);
            v11 = v11.wrapping_add(1);
            if v13 == 1 {
                *a3 = v4;
                *a1 = 0;
                return 0;
            }
        }
    }
    if v5 >= 4 {
        let v14 = if v3 >= 4 { *a3 } else { 3 };
        let v10 = v14.wrapping_add(1);
        let mut v15 = v3.wrapping_add(1);
        loop {
            if v15.wrapping_sub(v14) == 1 {
                *a3 = v10;
                panic!("index out of bounds: the len is 4 but the index is {}", v10);
            }
            if *p_x.add(v15 as usize) - *p_x.add(v15 as usize - 1) > 0.0099999998_f32 {
                *a3 = v15;
                panic!("index out of bounds: the len is 4 but the index is {}", v5);
            }
            let v17 = v15.wrapping_sub(v4).wrapping_add(1);
            v15 = v15.wrapping_add(1);
            if v17 == 1 {
                *a3 = v4;
                *a1 = 0;
                return 0;
            }
        }
    }
    let v7: u64;
    let v8: u64;
    if v5 == 1 {
        loop {
            let cur = v3;
            v3 = v3.wrapping_add(1);
            let mut skip = false;
            if cur == 1 {
                if *p_meta.add(121) != 1 {
                    skip = true;
                }
            } else if cur >= 3 {
                let v10 = cur.wrapping_add(1);
                *a3 = v10;
                panic!("index out of bounds: the len is 4 but the index is {}", v10);
            }
            if !skip
                && *p_x.add(v3 as usize) - *p_x.add(cur as usize) > 0.0099999998_f32
                && *p_y.add(2) - *p_y.add(1) > 0.0099999998_f32
            {
                v7 = cur;
                v8 = cur.wrapping_add(1);
                break;
            }
            if v4 == v3 {
                *a3 = v4;
                *a1 = 0;
                return 0;
            }
        }
    } else {
        let v19 = if v3 >= 4 { *a3 } else { 3 };
        let v10 = v19.wrapping_add(1);
        loop {
            if v19 == v3 {
                *a3 = v10;
                panic!("index out of bounds: the len is 4 but the index is {}", v10);
            }
            let v20 = v3.wrapping_add(1);
            if *p_x.add(v20 as usize) - *p_x.add(v3 as usize) > 0.0099999998_f32
                && *p_y.add(v5 as usize + 1) - *p_y.add(v5 as usize) > 0.0099999998_f32
            {
                v7 = v3;
                v8 = v3.wrapping_add(1);
                break;
            }
            v3 = v20;
            if v4 == v20 {
                *a3 = v4;
                *a1 = 0;
                return 0;
            }
        }
    }
    *a3 = v8;
    *a1.add(1) = v5;
    *a1.add(2) = v7;
    *a1 = 1;
    1
}

// evidence=native-exact | addr=0x110c210 | size=25779B | source=crates/kr-ui/src/paint.rs:3778 | panic_locs=8
// attributed_module=kr_ui::paint | attr_crate=kr-ui | attr_source=crates/kr-ui/src/paint.rs:3264 | confidence=high
pub fn sub_110c210() {
    todo!()
}

// evidence=native-neighbor | addr=0x10eb7f0 | size=22B | source=crates/kr-ui/src/paint.rs:? | panic_locs=0
pub fn sub_10eb7f0() {
    todo!()
}

// evidence=native-neighbor | addr=0x10eb810 | size=176B | source=crates/kr-ui/src/paint.rs:? | panic_locs=0
pub fn sub_10eb810() {
    todo!()
}

// evidence=native-neighbor | addr=0x11349d0 | size=302B | source=crates/kr-ui/src/paint.rs:? | panic_locs=0
pub fn sub_11349d0() {
    todo!()
}

// evidence=native-neighbor | addr=0x1134b00 | size=273B | source=crates/kr-ui/src/paint.rs:? | panic_locs=0
pub fn sub_1134b00() {
    todo!()
}

// evidence=native-neighbor | addr=0x1145530 | size=619B | source=crates/kr-ui/src/paint.rs:? | panic_locs=0
pub fn sub_1145530() {
    todo!()
}

#[cfg(test)]
mod paint_lifted_tests {
    use super::*;

    #[test]
    fn test_11452e0_yields_nonzero_grid_cell() {
        let mut meta = [0_u8; 128];
        let x = [0.0_f32, 0.0, 10.0, 20.0];
        let y = [0.0_f32, 5.0, 10.0, 20.0];
        let ctx = [meta.as_ptr() as u64, x.as_ptr() as u64, y.as_ptr() as u64];
        let mut state = [0_u64, 3, 0];
        let mut out = [0_u64; 3];
        unsafe {
            assert_eq!(sub_11452e0(out.as_mut_ptr(), ctx.as_ptr(), state.as_mut_ptr()), 1);
            assert_eq!(out, [1, 0, 1]);
            assert_eq!(state[0], 2);

            // Row 1 skips col 1 when meta[121] != 1.
            let mut state_r1 = [0_u64, 3, 1];
            assert_eq!(sub_11452e0(out.as_mut_ptr(), ctx.as_ptr(), state_r1.as_mut_ptr()), 1);
            assert_eq!(out, [1, 1, 2]);
            meta[121] = 1;
            let mut state_r1b = [0_u64, 3, 1];
            assert_eq!(sub_11452e0(out.as_mut_ptr(), ctx.as_ptr(), state_r1b.as_mut_ptr()), 1);
            assert_eq!(out, [1, 1, 1]);

            // Empty range returns 0.
            let mut empty = [3_u64, 3, 0];
            assert_eq!(sub_11452e0(out.as_mut_ptr(), ctx.as_ptr(), empty.as_mut_ptr()), 0);
            assert_eq!(out[0], 0);
        }
    }
}
