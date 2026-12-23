// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-hud/src/hud.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0xaa49f0 | size=853B | source=crates/kr-hud/src/hud.rs:282 | panic_locs=2
// attributed_module=kr_hud::hud | attr_crate=kr-hud | attr_source=crates/kr-hud/src/hud.rs:282 | confidence=high
pub fn sub_aa49f0() {
    todo!()
}

extern "C" {
    fn malloc(size: usize) -> *mut u8;
    fn free(ptr: *mut u8);
    fn realloc(ptr: *mut u8, size: usize) -> *mut u8;
}

#[inline]
unsafe fn heap_free_hud(ptr: *mut u8) {
    if !ptr.is_null() {
        free(ptr);
    }
}

#[inline]
unsafe fn move_bytes_hud(dst: *mut u8, src: *const u8, len: usize) {
    core::ptr::copy(src, dst, len);
}

#[inline(never)]
fn panic_killfeed_drop(_a1: usize, _a2: u64, _loc: usize) -> ! {
    panic!("invalid killfeed entry during shift");
}

unsafe fn raw_vec_grow_112(vec_hdr: *mut u64) {
    let old_cap = *vec_hdr as usize;
    let old_ptr = *vec_hdr.add(1) as *mut u8;
    let new_cap = if old_cap == 0 { 4 } else { old_cap * 2 };
    let new_bytes = new_cap * 112;
    let new_ptr = if old_cap == 0 || old_ptr.is_null() {
        malloc(new_bytes)
    } else {
        realloc(old_ptr, new_bytes)
    };
    if new_ptr.is_null() {
        panic!("allocation failed");
    }
    *vec_hdr = new_cap as u64;
    *vec_hdr.add(1) = new_ptr as u64;
}

// evidence=native-exact | addr=0xaa0840 | size=372B | source=crates/kr-hud/src/hud.rs:728 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_aa0840(a1: *mut u8, a2: *mut u128) -> u64 {
    use self::heap_free_hud as free;
    use self::move_bytes_hud as memmove;
    use self::panic_killfeed_drop as sub_16cbb7;
    use self::raw_vec_grow_112 as sub_1a6540;

    let mut v4 = *(a1.add(7400) as *const u64);
    if v4 >= 3 {
        let v5 = *(a1.add(7392) as *const *mut i64);
        let v6 = *v5;
        let v18 = *v5.add(1) as *mut u8;
        let v7 = *v5.add(3);
        let ptr = *v5.add(4) as *mut u8;
        let v8 = *v5.add(6);
        let v17 = *v5.add(7) as *mut u8;
        let move_len = (112 * v4 - 112) as usize;
        v4 -= 1;
        memmove(v5 as *mut u8, v5.add(14) as *const u8, move_len);
        *(a1.add(7400) as *mut u64) = v4;
        if v6 == -1 {
            sub_16cbb7(0, v4, 0x31B7D90);
        }
        if v7 > 0 {
            free(ptr);
        }
        if v8 > 0 {
            free(v17);
        }
        if v6 != 0 {
            free(v18);
        }
    }
    let v9 = *(a1.add(9912) as *const i64) + 1;
    *(a1.add(9912) as *mut i64) = v9;
    let v10 = *(a1.add(10016) as *const f64) + 10000.0;
    *(a2 as *mut i64).add(11) = v9;
    *(a2 as *mut f64).add(12) = v10;
    if v4 == *(a1.add(7384) as *const u64) {
        sub_1a6540(a1.add(7384) as *mut u64);
    }
    let result = *(a1.add(7392) as *const u64);
    let v12 = (112 * v4) as usize;
    let dst = result as *mut u8;
    (dst.add(v12 + 96) as *mut u128).write_unaligned(a2.add(6).read_unaligned());
    (dst.add(v12 + 80) as *mut u128).write_unaligned(a2.add(5).read_unaligned());
    (dst.add(v12 + 64) as *mut u128).write_unaligned(a2.add(4).read_unaligned());
    let v13 = a2.read_unaligned();
    let v14 = a2.add(1).read_unaligned();
    let v15 = a2.add(2).read_unaligned();
    (dst.add(v12 + 48) as *mut u128).write_unaligned(a2.add(3).read_unaligned());
    (dst.add(v12 + 32) as *mut u128).write_unaligned(v15);
    (dst.add(v12 + 16) as *mut u128).write_unaligned(v14);
    (dst.add(v12) as *mut u128).write_unaligned(v13);
    *(a1.add(7400) as *mut u64) = v4 + 1;
    *(a1.add(9928) as *mut u64) = (*(a1.add(9928) as *const u64)).wrapping_add(1);
    *a1.add(10146) = 1;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aa0840_killfeed_push_and_evict() {
        let mut hud_state = vec![0u8; 10240];
        unsafe {
            *(hud_state.as_mut_ptr().add(10016) as *mut f64) = 500.0;
            for i in 0..4u64 {
                let mut entry = [0u128; 7];
                // Leave string capacities 0 so eviction frees nothing unallocated
                let entry_u64 = entry.as_mut_ptr() as *mut u64;
                *entry_u64.add(2) = i;
                let res = sub_aa0840(hud_state.as_mut_ptr(), entry.as_mut_ptr());
                assert_ne!(res, 0);
            }
            // Capped at 3 entries after 4 pushes
            assert_eq!(*(hud_state.as_ptr().add(7400) as *const u64), 3);
            assert_eq!(*(hud_state.as_ptr().add(9912) as *const u64), 4);
            assert_eq!(*(hud_state.as_ptr().add(9928) as *const u64), 4);
            assert_eq!(hud_state[10146], 1);
            let data = *(hud_state.as_ptr().add(7392) as *const *const u8);
            // Oldest remaining entry has sequence id 2 (entry #1 evicted entry #0)
            assert_eq!(*(data.add(11 * 8) as *const u64), 2);
            assert_eq!(*(data.add(12 * 8) as *const f64), 10500.0);
            // Free the Vec buffer allocated by raw_vec_grow_112
            free(data as *mut u8);
        }
    }
}

// evidence=native-exact | addr=0xac11b0 | size=12918B | source=crates/kr-hud/src/hud.rs:1664 | panic_locs=3
// attributed_module=kr_hud::hud | attr_crate=kr-hud | attr_source=crates/kr-hud/src/hud.rs:1664 | confidence=high
pub fn sub_ac11b0() {
    todo!()
}
