// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/settings_apply.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

#[inline]
unsafe fn grow_raw_vec_bytes(vec_hdr: *mut u64, old_len: u64, additional: u64, align: usize, elem_size: usize) {
    let old_cap = *vec_hdr.add(0) as usize;
    let old_ptr = *vec_hdr.add(1) as usize as *mut u8;
    let required = (old_len as usize)
        .checked_add(additional as usize)
        .expect("capacity overflow");
    let min_cap = old_cap.saturating_mul(2).max(required).max(if elem_size == 1 { 8 } else { 4 });
    let new_bytes = min_cap.checked_mul(elem_size).expect("capacity overflow");
    let new_layout = std::alloc::Layout::from_size_align(new_bytes, align)
        .expect("invalid layout");
    let new_ptr = if old_cap == 0 || old_ptr.is_null() {
        std::alloc::alloc(new_layout)
    } else {
        let old_bytes = old_cap.checked_mul(elem_size).expect("capacity overflow");
        let old_layout = std::alloc::Layout::from_size_align(old_bytes, align)
            .expect("invalid layout");
        std::alloc::realloc(old_ptr, old_layout, new_bytes)
    };
    if new_ptr.is_null() {
        std::alloc::handle_alloc_error(new_layout);
    }
    *vec_hdr.add(0) = min_cap as u64;
    *vec_hdr.add(1) = new_ptr as usize as u64;
}

// evidence=ida-playable | addr=0x79a0e0 | size=329B | source=crates/kr-app/src/play/settings_apply.rs:47
// attributed_module=kr_app::play::settings_apply | attr_crate=kr-app | attr_source=crates/kr-app/src/play/settings_apply.rs:47 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_79a0e0(mut a1: i64, mut a2: u64, mut a3: f32) -> i64 {
    #[allow(non_snake_case)]
    let sub_18ae00 = |hdr: *mut u64, len: u64, add: u64, align: usize, elem_size: usize| unsafe {
        grow_raw_vec_bytes(hdr, len, add, align, elem_size);
    };
    #[allow(non_snake_case)]
    let sub_172658 = |idx: u64, len: u64| -> ! {
        panic!("index out of bounds: the len is {} but the index is {}", len, idx);
    };

    let vec_hdr = a1 as usize as *mut u64;
    unsafe {
        let mut v3 = *vec_hdr.add(2);
        let v4 = a2.wrapping_sub(v3);
        if a2 >= v3 {
            let mut v5 = a2.wrapping_add(1_u64);
            let v6 = v5.wrapping_sub(v3);
            if v5 <= v3 {
                *vec_hdr.add(2) = v5;
                v3 = v5;
            } else {
                let mut v7 = *vec_hdr.add(2);
                let cap = *vec_hdr.add(0);
                let v8: *mut u8;
                let mut v9: *mut u32;
                if v6 > cap.wrapping_sub(v3) {
                    sub_18ae00(vec_hdr, *vec_hdr.add(2), v6, 4, 4);
                    v7 = *vec_hdr.add(2);
                    v8 = *vec_hdr.add(1) as usize as *mut u8;
                    v9 = v8.add((v7 as usize).wrapping_mul(4)) as *mut u32;
                } else {
                    v8 = *vec_hdr.add(1) as usize as *mut u8;
                    v9 = v8.add((v3 as usize).wrapping_mul(4)) as *mut u32;
                }
                if v6 >= 2_u64 {
                    let mut v10 = 1_u64;
                    let v11 = v4 & ((-8_i64) as u64);
                    if v4 >= 8_u64 {
                        let nan_block: [u32; 8] = [2143289344_u32; 8];
                        let mut v13 = 0_u64;
                        let v12 = v8.add((v7 as usize).wrapping_mul(4) + 16);
                        while v13 != v11 {
                            let base = v12.add((v13 as usize).wrapping_mul(4));
                            std::ptr::copy_nonoverlapping(nan_block.as_ptr(), base.sub(16) as *mut u32, 4);
                            std::ptr::copy_nonoverlapping(nan_block.as_ptr().add(4), base as *mut u32, 4);
                            v13 = v13.wrapping_add(8_u64);
                        }
                        v9 = v9.add((v4 & ((-8_i64) as u64)) as usize);
                        v10 = (v4 & ((-8_i64) as u64)).wrapping_add(1_u64);
                    }
                    if v4 != v11 {
                        let mut v14 = v3.wrapping_add(v10).wrapping_add(!a2);
                        while v14 != 0_u64 {
                            *v9 = 2143289344_u32;
                            v9 = v9.add(1);
                            v14 = v14.wrapping_add(1_u64);
                        }
                    }
                    v7 = v6.wrapping_add(v7).wrapping_sub(1_u64);
                }
                *v9 = 2143289344_u32;
                v5 = v7.wrapping_add(1_u64);
                *vec_hdr.add(2) = v5;
                v3 = v5;
            }
        }
        if a2 >= v3 {
            sub_172658(a2, v3);
        }
        let result = *vec_hdr.add(1) as usize as *mut f32;
        *result.add(a2 as usize) = a3;
        result as usize as i64
    }
}

// evidence=ida-playable | addr=0x79a230 | size=226B | source=crates/kr-app/src/play/settings_apply.rs:47
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_79a230(mut a1: i64, mut a2: u64, mut a3: i8) -> i64 {
    #[allow(non_snake_case)]
    let sub_18ae00 = |hdr: *mut u64, len: u64, add: u64, align: usize, elem_size: usize| unsafe {
        grow_raw_vec_bytes(hdr, len, add, align, elem_size);
    };
    #[allow(non_snake_case)]
    let memset = |dst: *mut u8, val: u8, count: usize| unsafe {
        std::ptr::write_bytes(dst, val, count);
    };
    #[allow(non_snake_case)]
    let sub_172658 = |idx: u64, len: u64| -> ! {
        panic!("index out of bounds: the len is {} but the index is {}", len, idx);
    };

    let vec_hdr = a1 as usize as *mut u64;
    unsafe {
        let mut v3 = *vec_hdr.add(2);
        if v3 <= a2 {
            let mut v4 = a2.wrapping_add(1_u64);
            let v5 = v4.wrapping_sub(v3);
            if v4 <= v3 {
                *vec_hdr.add(2) = v4;
                v3 = v4;
            } else {
                let cap = *vec_hdr.add(0);
                let v6: *mut u8;
                let mut v7: *mut u8;
                if v5 > cap.wrapping_sub(v3) {
                    sub_18ae00(vec_hdr, *vec_hdr.add(2), v5, 1_usize, 1_usize);
                    v3 = *vec_hdr.add(2);
                    v6 = *vec_hdr.add(1) as usize as *mut u8;
                    v7 = v6.add(v3 as usize);
                } else {
                    v6 = *vec_hdr.add(1) as usize as *mut u8;
                    v7 = v6.add(v3 as usize);
                }
                if v5 >= 2_u64 {
                    memset(v7, 0_u8, v5.wrapping_sub(1_u64) as usize);
                    v3 = v5.wrapping_add(v3).wrapping_sub(1_u64);
                    v7 = v6.add(v3 as usize);
                }
                *v7 = 0_u8;
                v4 = v3.wrapping_add(1_u64);
                *vec_hdr.add(2) = v4;
                v3 = v4;
            }
        }
        if a2 >= v3 {
            sub_172658(a2, v3);
        }
        let result = *vec_hdr.add(1) as usize as *mut u8;
        *result.add(a2 as usize) = a3 as u8;
        result as usize as i64
    }
}

#[cfg(test)]
mod settings_apply_lifted_tests {
    use super::*;

    unsafe fn dealloc_vec_hdr<T>(hdr: [u64; 3], align: usize) {
        if hdr[0] != 0 && hdr[1] != 0 {
            let layout = std::alloc::Layout::from_size_align(
                (hdr[0] as usize) * std::mem::size_of::<T>(),
                align,
            )
            .unwrap();
            std::alloc::dealloc(hdr[1] as usize as *mut u8, layout);
        }
    }

    #[test]
    fn test_0x79a0e0_grow_nan_fill_and_overwrite() {
        let mut hdr = [0_u64; 3];
        let ptr = sub_79a0e0(&mut hdr as *mut [u64; 3] as usize as i64, 11, 3.5_f32);
        assert_eq!(hdr[2], 12);
        assert!(hdr[0] >= 12);
        assert_eq!(ptr as usize, hdr[1] as usize);
        unsafe {
            let slice = std::slice::from_raw_parts(hdr[1] as usize as *const f32, hdr[2] as usize);
            for i in 0..11 {
                assert_eq!(slice[i].to_bits(), 0x7FC0_0000_u32, "slot {i} should be quiet NaN");
            }
            assert_eq!(slice[11], 3.5_f32);

            // Overwrite an existing slot without growing.
            let old_len = hdr[2];
            sub_79a0e0(&mut hdr as *mut [u64; 3] as usize as i64, 2, -9.25_f32);
            assert_eq!(hdr[2], old_len);
            let slice = std::slice::from_raw_parts(hdr[1] as usize as *const f32, hdr[2] as usize);
            assert_eq!(slice[2], -9.25_f32);
            assert_eq!(slice[11], 3.5_f32);

            dealloc_vec_hdr::<f32>(hdr, 4);
        }
    }

    #[test]
    fn test_0x79a230_grow_zero_fill_and_overwrite() {
        let mut hdr = [0_u64; 3];
        let ptr = sub_79a230(&mut hdr as *mut [u64; 3] as usize as i64, 5, 0x7A_i8);
        assert_eq!(hdr[2], 6);
        assert!(hdr[0] >= 6);
        assert_eq!(ptr as usize, hdr[1] as usize);
        unsafe {
            let slice = std::slice::from_raw_parts(hdr[1] as usize as *const u8, hdr[2] as usize);
            assert_eq!(slice, &[0, 0, 0, 0, 0, 0x7A]);

            sub_79a230(&mut hdr as *mut [u64; 3] as usize as i64, 1, 0x22_i8);
            let slice = std::slice::from_raw_parts(hdr[1] as usize as *const u8, hdr[2] as usize);
            assert_eq!(slice, &[0, 0x22, 0, 0, 0, 0x7A]);

            sub_79a230(&mut hdr as *mut [u64; 3] as usize as i64, 6, 0x55_i8);
            assert_eq!(hdr[2], 7);
            let slice = std::slice::from_raw_parts(hdr[1] as usize as *const u8, hdr[2] as usize);
            assert_eq!(slice, &[0, 0x22, 0, 0, 0, 0x7A, 0x55]);

            dealloc_vec_hdr::<u8>(hdr, 1);
        }
    }
}
