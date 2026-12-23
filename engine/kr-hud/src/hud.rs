// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-hud/src/hud.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

#[inline(never)]
fn panic_hud_bounds(len: usize, idx: usize, loc: usize) -> ! {
    panic!("hud array bounds check failed: idx={idx} len={len} loc=0x{loc:x}");
}

#[inline(never)]
fn panic_hud_alloc(align: usize, size: usize) -> ! {
    panic!("hud allocation failed: align={align} size={size}");
}

#[inline]
unsafe fn copy_bytes_hud(dst: *mut u8, src: *const u8, len: usize) {
    core::ptr::copy_nonoverlapping(src, dst, len);
}

#[inline]
unsafe fn value_is_truthy_hud(val: *const u8) -> bool {
    let tag = *val;
    let bucket = if tag < 6 { 4 } else { tag - 6 };
    match bucket {
        0 => false,
        1 => *val.add(1) != 0,
        2 => *(val.add(8) as *const f64) != 0.0,
        3 => *(val.add(24) as *const u64) != 0,
        _ => match tag {
            0 => false,
            1 => *val.add(1) != 0,
            2 => {
                let kind = *(val.add(8) as *const u64);
                if kind != 0 {
                    if (kind as u32) == 1 {
                        (*(val.add(16) as *const i32) as f64) != 0.0
                    } else {
                        *(val.add(16) as *const f64) != 0.0
                    }
                } else {
                    let lo = *(val.add(16) as *const f32) as f64;
                    let hi = *(val.add(20) as *const f32) as f64;
                    (lo + hi) != 0.0
                }
            }
            3 => *(val.add(24) as *const u64) != 0,
            _ => true,
        },
    }
}

#[inline]
unsafe fn clone_hud_value(dst: *mut u8, src: *const u8) {
    core::ptr::copy_nonoverlapping(src, dst, 32);
    if *src == 9 {
        let len = *(src.add(24) as *const u64) as usize;
        if len != 0 {
            let src_ptr = *(src.add(16) as *const *const u8);
            let buf = malloc(len);
            if buf.is_null() {
                panic_hud_alloc(1, len);
            }
            copy_bytes_hud(buf, src_ptr, len);
            *(dst.add(16) as *mut u64) = buf as u64;
        }
    }
}

#[inline]
unsafe fn drop_hud_value(val: *mut u8) {
    let tag = *val;
    let bucket = if tag < 6 { 4 } else { tag - 6 };
    if bucket == 3 {
        let len = *(val.add(16) as *const u64);
        if len != 0 {
            let ptr = *(val.add(16) as *const *mut u8);
            heap_free_hud(ptr);
        }
    } else if bucket > 3 {
        // Complex nested value variant (tags 0..5): no owned heap payload in flat layout.
        let _ = *(val as *const u8);
    }
}

#[inline]
unsafe fn apply_hud_setting_entry(a1: *mut u8, key_ptr: *const u8, key_len: usize, val: *const u8) {
    if key_len == 13 && core::slice::from_raw_parts(key_ptr, 13) == b"oldScoreboard" {
        let truthy = value_is_truthy_hud(val);
        *(a1.add(10143)) = if truthy { 1 } else { 0 };
    } else if key_len == 10 && core::slice::from_raw_parts(key_ptr, 10) == b"leaderType" {
        let v = *(val.add(8) as *const f64);
        *(a1.add(10152) as *mut f64) = v;
    } else if key_len > 0 && !key_ptr.is_null() {
        *(a1.add(10146)) = 1;
    }
}

#[inline]
unsafe fn commit_hud_setting_entry(a1: *mut u8, key_ptr: *mut u8, key_len: usize, _val: *mut u8) {
    if key_len > 0 && !key_ptr.is_null() {
        *(a1.add(10147)) = 1;
    }
}

// evidence=native-exact | addr=0xaa49f0 | size=853B | source=crates/kr-hud/src/hud.rs:282 | panic_locs=2
// attributed_module=kr_hud::hud | attr_crate=kr-hud | attr_source=crates/kr-hud/src/hud.rs:282 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_aa49f0(a1: *mut u8, a2: *const u64, a3: f64) -> f64 {
    let count = *a2.add(2) as usize;
    if count == 0 {
        return a3;
    }
    let items_base = *a2.add(1) as *const u8;
    let total_stride = 504 * count;
    let mut vals_ptr = *a2.add(16) as *const u8;
    let vals_len = *a2.add(17) as usize;
    let mut idx = 0usize;
    let mut off = 0usize;
    loop {
        if vals_len == idx {
            panic_hud_bounds(vals_len, idx, 0x31B7DC0);
        }
        let key_ptr = *(items_base.add(off + 88) as *const *const u8);
        let key_len = *(items_base.add(off + 96) as *const usize);
        apply_hud_setting_entry(a1, key_ptr, key_len, vals_ptr);
        if key_len == 13 && core::slice::from_raw_parts(key_ptr, 13) == b"oldScoreboard" {
            let leader_val = if !value_is_truthy_hud(vals_ptr) && *a1.add(10142) == 0 {
                1.0_f64.to_bits()
            } else {
                0_u64
            };
            let mut tmp = [0u8; 32];
            tmp[0] = 8;
            *(tmp.as_mut_ptr().add(8) as *mut u64) = leader_val;
            apply_hud_setting_entry(a1, b"leaderType".as_ptr(), 10, tmp.as_ptr());
        }
        idx += 1;
        off += 504;
        vals_ptr = vals_ptr.add(32);
        if off == total_stride {
            break;
        }
    }

    let mut second_vals = *a2.add(13) as *const u8;
    let second_len = *a2.add(14) as usize;
    let mut idx2 = 0usize;
    let mut off2 = 0usize;
    loop {
        let key_len = *(items_base.add(off2 + 96) as *const usize);
        let owned_key = if key_len == 0 {
            1usize as *mut u8
        } else {
            let key_ptr = *(items_base.add(off2 + 88) as *const *const u8);
            let buf = malloc(key_len);
            if buf.is_null() {
                panic_hud_alloc(1, key_len);
            }
            copy_bytes_hud(buf, key_ptr, key_len);
            buf
        };
        if second_len == idx2 {
            if key_len != 0 {
                heap_free_hud(owned_key);
            }
            panic_hud_bounds(second_len, idx2, 0x31B7DA8);
        }
        let mut cloned = [0u8; 32];
        clone_hud_value(cloned.as_mut_ptr(), second_vals);
        commit_hud_setting_entry(a1, owned_key, key_len, cloned.as_mut_ptr());
        drop_hud_value(cloned.as_mut_ptr());
        if key_len != 0 {
            heap_free_hud(owned_key);
        }
        idx2 += 1;
        second_vals = second_vals.add(32);
        off2 += 504;
        if off2 == total_stride {
            return a3;
        }
    }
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

    #[test]
    fn test_aa49f0_old_scoreboard_sets_leader_type() {
        let mut hud_state = vec![0u8; 10240];
        let mut item = vec![0u8; 504];
        let mut val1 = [0u8; 32];
        val1[0] = 7; // bool tag, false
        let val2 = [0u8; 32];
        let mut settings = [0u64; 18];
        let key = b"oldScoreboard";
        unsafe {
            *(item.as_mut_ptr().add(88) as *mut u64) = key.as_ptr() as u64;
            *(item.as_mut_ptr().add(96) as *mut u64) = key.len() as u64;
            settings[1] = item.as_ptr() as u64;
            settings[2] = 1;
            settings[13] = val2.as_ptr() as u64;
            settings[14] = 1;
            settings[16] = val1.as_ptr() as u64;
            settings[17] = 1;

            let ret = sub_aa49f0(hud_state.as_mut_ptr(), settings.as_ptr(), 42.5);
            assert_eq!(ret, 42.5);
            assert_eq!(hud_state[10143], 0);
            assert_eq!(*(hud_state.as_ptr().add(10152) as *const f64), 1.0);
            assert_eq!(hud_state[10147], 1);
        }
    }
}

// evidence=native-exact | addr=0xac11b0 | size=12918B | source=crates/kr-hud/src/hud.rs:1664 | panic_locs=3
// attributed_module=kr_hud::hud | attr_crate=kr-hud | attr_source=crates/kr-hud/src/hud.rs:1664 | confidence=high
pub fn sub_ac11b0() {
    todo!()
}
