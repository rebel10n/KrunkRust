// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-hud/src/ui/score_board.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0xadb2a0 | size=10277B | source=crates/kr-hud/src/ui/score_board.rs:172 | panic_locs=2
// attributed_module=kr_hud::ui::score_board | attr_crate=kr-hud | attr_source=crates/kr-hud/src/ui/score_board.rs:172 | confidence=high
pub fn sub_adb2a0() {
    todo!()
}

extern "C" {
    fn malloc(size: usize) -> *mut u8;
}

#[inline]
unsafe fn heap_malloc_sb(size: usize) -> *mut u8 {
    malloc(size)
}

#[inline]
unsafe fn copy_bytes_sb(dst: *mut u8, src: *const u8, len: usize) {
    core::ptr::copy_nonoverlapping(src, dst, len);
}

#[inline]
unsafe fn cmp_bytes_sb(a: *const u8, b: *const u8, len: usize) -> i32 {
    let sa = core::slice::from_raw_parts(a, len);
    let sb = core::slice::from_raw_parts(b, len);
    if sa == sb { 0 } else { 1 }
}

#[inline(never)]
fn panic_alloc_sb(align: usize, size: usize) -> ! {
    panic!("allocation of {} bytes (align {}) failed", size, align);
}

#[inline(never)]
fn panic_oob_sb(idx: u64, len: u64, _loc: usize) -> ! {
    panic!("index out of bounds: the len is {} but the index is {}", len, idx);
}

#[inline(never)]
fn panic_oom_tail_sb(_a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize) -> *mut u8 {
    panic!("scoreboard stat string allocation failed");
}

/// Format an f64 into a heap-allocated `[cap, ptr, len]` string triple (mirrors `sub_A07480`).
unsafe fn format_f64_into_raw_string(out_cap_ptr: *mut u128, out_len: *mut *mut u8, val: f64) {
    let s = if val.fract() == 0.0 && val.abs() < 1e15 {
        format!("{}", val as i64)
    } else {
        format!("{}", val)
    };
    let bytes = s.as_bytes();
    let buf = malloc(bytes.len());
    if buf.is_null() {
        panic_alloc_sb(1, bytes.len());
    }
    core::ptr::copy_nonoverlapping(bytes.as_ptr(), buf, bytes.len());
    let out_u64 = out_cap_ptr as *mut u64;
    *out_u64 = bytes.len() as u64;
    *out_u64.add(1) = buf as u64;
    *out_len = bytes.len() as *mut u8;
}

// evidence=native-exact | addr=0xade8f0 | size=404B | source=crates/kr-hud/src/ui/score_board.rs:184 | panic_locs=1
// attributed_module=kr_hud::ui::score_board | attr_crate=kr-hud | attr_source=crates/kr-hud/src/ui/score_board.rs:184 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_ade8f0(
    a1: *mut u8,
    a2: *const u8,
    a3: u64,
    a4: *const u8,
    a5: *const u8,
    a6: usize,
) -> *mut u8 {
    use self::cmp_bytes_sb as bcmp;
    use self::copy_bytes_sb as memcpy;
    use self::format_f64_into_raw_string as sub_a07480;
    use self::heap_malloc_sb as malloc;
    use self::panic_alloc_sb as sub_16c973;
    use self::panic_oob_sb as sub_172658;
    use self::panic_oom_tail_sb as sub_adea90;

    let mut fallback_zero = true;
    let mut found_idx: u64 = 0;

    if a3 != 0 {
        let v10 = 24 * a3;
        let mut v6: u64 = 0;
        let mut v11: u64 = 0;
        while *(a2.add(v11 as usize + 16) as *const usize) != a6
            || bcmp(*(a2.add(v11 as usize + 8) as *const *const u8), a5, a6) != 0
        {
            v6 += 1;
            v11 += 24;
            if v10 == v11 {
                v6 = u64::MAX;
                break;
            }
        }
        if v6 != u64::MAX && !a4.is_null() {
            found_idx = v6;
            fallback_zero = false;
        }
    }

    if !fallback_zero {
        let v6 = found_idx;
        let v12 = *(a4.add(16) as *const u64);
        if v6 >= v12 {
            sub_172658(v6, v12, 0x31B7788);
        }
        let v13 = (*(a4.add(8) as *const *const u8)).add((24 * v6) as usize);
        if *(v13 as *const i64) == -1 {
            let v19 = *(v13.add(8) as *const f64);
            if v19 != 0.0 {
                let mut v27: u128 = 0;
                let v27_u64 = &mut v27 as *mut u128 as *mut u64;
                *v27_u64 = 0;
                *v27_u64.add(1) = 1;
                let mut v28: *mut u8 = core::ptr::null_mut();
                sub_a07480(&mut v27, &mut v28, v19);
                let result = v28;
                *(a1.add(16) as *mut *mut u8) = v28;
                (a1 as *mut u128).write_unaligned(v27);
                return result;
            }
        } else {
            let v14 = *(v13.add(16) as *const usize);
            if v14 != 0 {
                let v15 = *(v13.add(8) as *const *const u8);
                let v16 = malloc(*(v13.add(16) as *const usize));
                if !v16.is_null() {
                    let v17 = v16;
                    memcpy(v16, v15, v14);
                    *(a1 as *mut usize) = v14;
                    *(a1.add(8) as *mut *mut u8) = v17;
                    *(a1.add(16) as *mut usize) = v14;
                    return a1;
                } else {
                    sub_16c973(1, v14);
                    return sub_adea90(0, 0, 0, 0, 0);
                }
            }
        }
    }

    let result = malloc(1);
    if !result.is_null() {
        *result = 48;
        *(a1 as *mut u64) = 1;
        *(a1.add(8) as *mut *mut u8) = result;
        *(a1.add(16) as *mut u64) = 1;
        return result;
    }
    sub_16c973(1, 1);
    sub_172658(0, 0, 0x31B7788);
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "C" {
        fn free(ptr: *mut u8);
    }

    #[test]
    fn test_ade8f0_lookup_string_number_and_fallback_zero() {
        unsafe {
            let k0 = b"kills";
            let k1 = b"score";
            let keys: [[u64; 3]; 2] = [
                [k0.len() as u64, k0.as_ptr() as u64, k0.len() as u64],
                [k1.len() as u64, k1.as_ptr() as u64, k1.len() as u64],
            ];
            let v0_str = b"12";
            let vals: [[u64; 3]; 2] = [
                [v0_str.len() as u64, v0_str.as_ptr() as u64, v0_str.len() as u64],
                [(-1_i64) as u64, 420.0_f64.to_bits(), 0],
            ];
            let val_vec: [u64; 3] = [2, vals.as_ptr() as u64, 2];
            let mut out = [0u64; 3];

            // String lookup
            sub_ade8f0(
                out.as_mut_ptr() as *mut u8,
                keys.as_ptr() as *const u8,
                2,
                val_vec.as_ptr() as *const u8,
                b"kills".as_ptr(),
                5,
            );
            assert_eq!(out[2], 2);
            assert_eq!(core::slice::from_raw_parts(out[1] as *const u8, 2), b"12");
            free(out[1] as *mut u8);

            // Numeric lookup
            sub_ade8f0(
                out.as_mut_ptr() as *mut u8,
                keys.as_ptr() as *const u8,
                2,
                val_vec.as_ptr() as *const u8,
                b"score".as_ptr(),
                5,
            );
            assert_eq!(out[2], 3);
            assert_eq!(core::slice::from_raw_parts(out[1] as *const u8, 3), b"420");
            free(out[1] as *mut u8);

            // Missing key -> "0"
            sub_ade8f0(
                out.as_mut_ptr() as *mut u8,
                keys.as_ptr() as *const u8,
                2,
                val_vec.as_ptr() as *const u8,
                b"deaths".as_ptr(),
                6,
            );
            assert_eq!(out[2], 1);
            assert_eq!(core::slice::from_raw_parts(out[1] as *const u8, 1), b"0");
            free(out[1] as *mut u8);
        }
    }
}

// evidence=native-exact | addr=0xabbd30 | size=5207B | source=crates/kr-hud/src/ui/score_board.rs:232 | panic_locs=3
// attributed_module=kr_hud::ui::score_board | attr_crate=kr-hud | attr_source=crates/kr-hud/src/ui/score_board.rs:210 | confidence=high
pub fn sub_abbd30() {
    todo!()
}
