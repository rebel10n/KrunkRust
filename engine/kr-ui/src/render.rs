// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/render.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0x11982c0 | size=778B | source=crates/kr-ui/src/render.rs:279 | panic_locs=1
// attributed_module=kr_ui::render | attr_crate=kr-ui | attr_source=crates/kr-ui/src/render.rs:279 | confidence=low (uncertain)
pub fn sub_11982c0() {
    todo!()
}

// evidence=native-exact | addr=0x119cd60 | size=739B | source=crates/kr-ui/src/render.rs:332 | panic_locs=2
// attributed_module=kr_ui::render | attr_crate=kr-ui | attr_source=crates/kr-ui/src/render.rs:332 | confidence=high
pub fn sub_119cd60() {
    todo!()
}

// evidence=native-exact | addr=0x118e9f0 | size=37449B | source=crates/kr-ui/src/render.rs:1226 | panic_locs=20
// attributed_module=kr_ui::render | attr_crate=kr-ui | attr_source=crates/kr-ui/src/render.rs:211 | confidence=low (uncertain)
pub fn sub_118e9f0() {
    todo!()
}

// evidence=native-exact | addr=0x119aab0 | size=1196B | source=crates/kr-ui/src/render.rs:1374 | panic_locs=4
// attributed_module=kr_ui::render | attr_crate=kr-ui | attr_source=crates/kr-ui/src/render.rs:1364 | confidence=low (uncertain)
pub fn sub_119aab0() {
    todo!()
}

// evidence=native-exact | addr=0x1199de0 | size=3272B | source=crates/kr-ui/src/render.rs:1438 | panic_locs=10
// attributed_module=kr_ui::render | attr_crate=kr-ui | attr_source=crates/kr-ui/src/render.rs:1380 | confidence=high
pub fn sub_1199de0() {
    todo!()
}

// evidence=native-exact | addr=0x119dd80 | size=4570B | source=crates/kr-ui/src/render.rs:1519 | panic_locs=2
// attributed_module=kr_ui::render | attr_crate=kr-ui | attr_source=crates/kr-ui/src/render.rs:1519 | confidence=high
pub fn sub_119dd80() {
    todo!()
}

// evidence=native-neighbor | addr=0x1197c40 | size=225B | source=crates/kr-ui/src/render.rs:? | panic_locs=0
pub fn sub_1197c40() {
    todo!()
}

// evidence=native-neighbor | addr=0x1197d30 | size=608B | source=crates/kr-ui/src/render.rs:? | panic_locs=0
pub fn sub_1197d30() {
    todo!()
}

// evidence=ida-hexrays | addr=0x1197f90 | size=362B | source=crates/kr-ui/src/render.rs:?
pub unsafe fn sub_1197f90(a1: *const u64, a2: *const u16) -> *const u8 {
    if *a1.add(3) == 0 {
        return core::ptr::null();
    }
    let tag = *a2;
    let hash = match tag {
        0 => 0_u64,
        1 | 5 | 6 => {
            let v7 = (*a2.add(1) as u64).wrapping_sub(0x0ECA_8515_D19D_563B_u64.wrapping_mul(tag as u64));
            0xF135_7AEA_2E62_A9C5_u64.wrapping_mul(v7)
        }
        2 | 4 => {
            let f1 = core::ptr::read_unaligned((a2 as *const u8).add(4) as *const u32) as u64;
            let v7 = f1.wrapping_sub(0x0ECA_8515_D19D_563B_u64.wrapping_mul(tag as u64));
            0xF135_7AEA_2E62_A9C5_u64.wrapping_mul(v7)
        }
        3 => {
            let f1 = core::ptr::read_unaligned((a2 as *const u8).add(4) as *const u32) as u64;
            let f2 = core::ptr::read_unaligned((a2 as *const u8).add(8) as *const u32) as u64;
            let f3 = core::ptr::read_unaligned((a2 as *const u8).add(12) as *const u32) as u64;
            let h1 = 0xF135_7AEA_2E62_A9C5_u64
                .wrapping_mul(f1.wrapping_sub(0x0ECA_8515_D19D_563B_u64.wrapping_mul(tag as u64)))
                .wrapping_add(f2);
            let v7 = 0xF135_7AEA_2E62_A9C5_u64.wrapping_mul(h1).wrapping_add(f3);
            0xF135_7AEA_2E62_A9C5_u64.wrapping_mul(v7)
        }
        _ => return core::ptr::null(),
    };
    let mut pos = hash.rotate_left(26);
    let h2 = (hash.rotate_left(26) >> 57) as u8;
    let ctrl_base = *a1 as usize as *const u8;
    let mask = *a1.add(1) as usize;
    let f1 = core::ptr::read_unaligned((a2 as *const u8).add(4) as *const u32);
    let f2 = core::ptr::read_unaligned((a2 as *const u8).add(8) as *const u32);
    let f3 = core::ptr::read_unaligned((a2 as *const u8).add(12) as *const u32);
    let mut stride: usize = 0;
    loop {
        let group = mask & (pos as usize);
        let mut match_mask: u16 = 0;
        let mut has_empty = false;
        for lane in 0..16_usize {
            let b = *ctrl_base.add(group + lane);
            if b == h2 {
                match_mask |= 1_u16 << lane;
            }
            if b == 0xFF {
                has_empty = true;
            }
        }
        while match_mask != 0 {
            let bit = match_mask.trailing_zeros() as usize;
            let idx = mask & (group + bit);
            let entry = ctrl_base.wrapping_sub(208 * idx + 208);
            if core::ptr::read_unaligned(entry as *const u16) == tag {
                let matched = match tag {
                    0 => true,
                    1 | 5 | 6 => core::ptr::read_unaligned(entry.add(2) as *const u16) == *a2.add(1),
                    2 | 4 => core::ptr::read_unaligned(entry.add(4) as *const u32) == f1,
                    3 => {
                        core::ptr::read_unaligned(entry.add(4) as *const u32) == f1
                            && core::ptr::read_unaligned(entry.add(8) as *const u32) == f2
                            && core::ptr::read_unaligned(entry.add(12) as *const u32) == f3
                    }
                    _ => false,
                };
                if matched {
                    return entry.wrapping_add(16);
                }
            }
            match_mask &= match_mask - 1;
        }
        if has_empty {
            return core::ptr::null();
        }
        stride += 16;
        pos = (group + stride + 16) as u64;
    }
}

// evidence=native-neighbor | addr=0x1198100 | size=443B | source=crates/kr-ui/src/render.rs:? | panic_locs=0
pub fn sub_1198100() {
    todo!()
}

// evidence=native-neighbor | addr=0x11985d0 | size=71B | source=crates/kr-ui/src/render.rs:? | panic_locs=0
pub fn sub_11985d0() {
    todo!()
}

// evidence=native-neighbor | addr=0x1198620 | size=500B | source=crates/kr-ui/src/render.rs:? | panic_locs=0
pub fn sub_1198620() {
    todo!()
}

// evidence=native-neighbor | addr=0x1198820 | size=1752B | source=crates/kr-ui/src/render.rs:? | panic_locs=0
pub fn sub_1198820() {
    todo!()
}

// evidence=native-neighbor | addr=0x1198f00 | size=3352B | source=crates/kr-ui/src/render.rs:? | panic_locs=0
// attributed_module=alloc::vec::spec_from_iter_nested | attr_crate=alloc | attr_source=/rustc/58cf8f9c35b355199727627d07ae34a4e2846d67/library/alloc/src/vec/spec_from_iter_nested.rs:57 | confidence=high
pub fn sub_1198f00() {
    todo!()
}

// evidence=native-neighbor | addr=0x1199c20 | size=441B | source=crates/kr-ui/src/render.rs:? | panic_locs=0
pub fn sub_1199c20() {
    todo!()
}

#[cfg(test)]
mod render_lifted_tests {
    use super::*;

    #[test]
    fn test_1197f90_swisstable_lookup() {
        let mut backing = vec![0_u8; 208 * 4 + 64];
        let ctrl_off = 208 * 3;
        for b in &mut backing[ctrl_off..ctrl_off + 32] {
            *b = 0xFF;
        }
        let key: [u16; 8] = [2, 0, 0x3456, 0x0012, 0, 0, 0, 0];
        let f1 = 0x0012_3456_u32;
        let h = 0xF135_7AEA_2E62_A9C5_u64.wrapping_mul(
            (f1 as u64).wrapping_sub(0x0ECA_8515_D19D_563B_u64.wrapping_mul(2)),
        );
        let pos = h.rotate_left(26);
        let h2 = (pos >> 57) as u8;
        let mask = 1_usize;
        let slot = (pos as usize) & mask;
        unsafe {
            let ctrl = backing.as_mut_ptr().add(ctrl_off);
            *ctrl.add(slot) = h2;
            let entry = ctrl.sub(208 * slot + 208);
            core::ptr::write_unaligned(entry as *mut u16, 2);
            core::ptr::write_unaligned(entry.add(4) as *mut u32, f1);
            core::ptr::write_unaligned(entry.add(16) as *mut u64, 0xDEAD_BEEF);
            let table = [ctrl as usize as u64, mask as u64, 0, 1];
            let found = sub_1197f90(table.as_ptr(), key.as_ptr());
            assert_eq!(found, entry.add(16));
            assert_eq!(core::ptr::read_unaligned(found as *const u64), 0xDEAD_BEEF);

            let miss: [u16; 8] = [2, 0, 0x9999, 0x0012, 0, 0, 0, 0];
            assert!(sub_1197f90(table.as_ptr(), miss.as_ptr()).is_null());
        }
    }
}
