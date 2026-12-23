// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/i18n.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/i18n/en.txt

// evidence=ida-playable | addr=0xa39240 | size=766B | source=crates/kr-data/src/i18n.rs:65
// attributed_module=kr_data::i18n | attr_crate=kr-data | attr_source=crates/kr-data/src/i18n.rs:65 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns, non_snake_case)]
pub fn sub_a39240(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: u64) -> i64 {
    let malloc = |size: usize| -> *mut u8 {
        if size == 0 {
            return 1usize as *mut u8;
        }
        let layout = std::alloc::Layout::from_size_align(size, 1).expect("invalid layout");
        unsafe { std::alloc::alloc(layout) }
    };
    let memcpy = |dest: *mut u8, src: *const u8, n: usize| {
        if n != 0 {
            unsafe { core::ptr::copy_nonoverlapping(src, dest, n); }
        }
    };
    let sub_16c9a0 = || -> ! { panic!("capacity overflow") };
    let sub_16c973 = |align: usize, size: usize| -> ! { panic!("allocation failed (align={align}, size={size})") };
    let sub_172658 = |idx: usize, len: usize| -> ! { panic!("index out of bounds: {idx} >= {len}") };
    let sub_1726a0 = |start: usize, end: usize| -> ! { panic!("byte index not char boundary: {start}..{end}") };
    let sub_19a930 = |cap: &mut usize, ptr: &mut *mut u8, len: usize, add: usize, elem_size: usize, align: usize| {
        let needed = len.checked_add(add).unwrap_or_else(|| sub_16c9a0());
        let new_cap = needed.max((*cap).saturating_mul(2)).max(8);
        let new_ptr = if *cap == 0 {
            malloc(new_cap * elem_size)
        } else {
            let old_layout = std::alloc::Layout::from_size_align(*cap * elem_size, align).expect("invalid layout");
            unsafe { std::alloc::realloc(*ptr, old_layout, new_cap * elem_size) }
        };
        if new_ptr.is_null() {
            sub_16c973(align, new_cap);
        }
        *ptr = new_ptr;
        *cap = new_cap;
    };

    if (a3 & 0x8000_0000_0000_0000u64) != 0 {
        sub_16c9a0();
    }
    let out_triple = a1 as *mut u64;
    let src_ptr = a2 as *const u8;
    let src_len = a3 as usize;
    let args_ptr = a4 as *const u64;
    let args_len = a5 as usize;

    let mut v34: usize = 0;
    let mut v35: *mut u8 = 1usize as *mut u8;
    let mut v36: usize = 0;
    let mut v14: usize = 0;
    let mut v16: usize = 0;

    if src_len == 0 {
        v34 = 0;
        v35 = 1usize as *mut u8;
        v16 = 0;
        v14 = 0;
    } else {
        let mut v10 = malloc(src_len);
        if v10.is_null() {
            sub_16c973(1, src_len);
        }
        v34 = src_len;
        v35 = v10;
        v36 = 0;
        let mut v17: usize = 0;
        if src_len >= 3 {
            let mut v13: usize = 2;
            let mut v15: usize = 0;
            let mut v5: usize = 0;
            let src = unsafe { core::slice::from_raw_parts(src_ptr, src_len) };
            while v15 + 2 < src_len {
                if v15 >= src_len {
                    sub_172658(v15, src_len);
                }
                let mut v22 = v15 + 1;
                if src[v15] == 123 {
                    if v22 >= src_len {
                        sub_172658(v22, src_len);
                    }
                    let v23 = src[v22].wrapping_sub(48);
                    if v23 < 10 && src[v13] == 125 {
                        let v24 = v15 - v5;
                        if v15 < v5 || (v5 != 0 && (src[v5] as i8) <= -65) {
                            sub_1726a0(v5, v15);
                        }
                        if v24 > v34 - v14 {
                            sub_19a930(&mut v34, &mut v35, v14, v15 - v5, 1, 1);
                            v10 = v35;
                            v14 = v36;
                        }
                        if v15 != v5 {
                            memcpy(unsafe { v10.add(v14) }, unsafe { src_ptr.add(v5) }, v24);
                        }
                        v14 += v24;
                        v36 = v14;
                        let idx = v23 as usize;
                        if args_len > idx && !args_ptr.is_null() {
                            let v29 = 16usize * idx;
                            let arg_bytes = args_ptr as *const u8;
                            let v19 = unsafe { (arg_bytes.add(v29) as *const *const u8).read_unaligned() };
                            let v30 = unsafe { (arg_bytes.add(v29 + 8) as *const u64).read_unaligned() as usize };
                            if v30 > v34 - v14 {
                                sub_19a930(&mut v34, &mut v35, v14, v30, 1, 1);
                                v10 = v35;
                                v14 = v36;
                            }
                            if v30 != 0 {
                                memcpy(unsafe { v10.add(v14) }, v19, v30);
                            }
                            v14 += v30;
                            v36 = v14;
                        }
                        v5 = v15 + 3;
                        v22 = v15 + 3;
                    }
                }
                v13 = v22 + 2;
                v15 = v22;
            }
            if v5 != 0 {
                if v5 < src_len {
                    if (src[v5] as i8) <= -65 {
                        sub_1726a0(v5, src_len);
                    }
                    v17 = v5;
                } else {
                    if v5 != src_len {
                        sub_1726a0(v5, src_len);
                    }
                    v17 = src_len;
                }
            }
        }
        v16 = src_len - v17;
        if v16 > v34 - v14 {
            sub_19a930(&mut v34, &mut v35, v14, v16, 1, 1);
            v10 = v35;
            v14 = v36;
        }
        if src_len != v17 {
            memcpy(unsafe { v10.add(v14) }, unsafe { src_ptr.add(v17) }, v16);
        }
    }

    v36 = v14 + v16;
    if !out_triple.is_null() {
        unsafe {
            out_triple.write_unaligned(v34 as u64);
            out_triple.add(1).write_unaligned(v35 as u64);
            out_triple.add(2).write_unaligned(v36 as u64);
        }
    }
    let _min_tmpl_len = 3usize;
    v35 as i64
}

#[cfg(test)]
mod tests_a39240 {
    use super::sub_a39240;

    #[test]
    fn test_a39240_interpolates_placeholders() {
        let tmpl = b"Hello {0}, you got {1} kills and {9}!";
        let arg0 = b"vida";
        let arg1 = b"42";
        let args: [u64; 4] = [
            arg0.as_ptr() as u64,
            arg0.len() as u64,
            arg1.as_ptr() as u64,
            arg1.len() as u64,
        ];
        let mut out = [0u64; 3];
        let ret = sub_a39240(out.as_mut_ptr() as i64, tmpl.as_ptr() as i64, tmpl.len() as u64, args.as_ptr() as i64, 2);
        assert_eq!(ret, out[1] as i64);
        let s = unsafe { String::from_raw_parts(out[1] as *mut u8, out[2] as usize, out[0] as usize) };
        assert_eq!(s, "Hello vida, you got 42 kills and !");
    }

    #[test]
    fn test_a39240_empty_and_short() {
        let mut out = [0u64; 3];
        sub_a39240(out.as_mut_ptr() as i64, b"".as_ptr() as i64, 0, 0, 0);
        assert_eq!(out[2], 0);
        assert_eq!(out[0], 0);
        let mut out2 = [0u64; 3];
        let s = b"ok";
        sub_a39240(out2.as_mut_ptr() as i64, s.as_ptr() as i64, 2, 0, 0);
        let res = unsafe { String::from_raw_parts(out2[1] as *mut u8, out2[2] as usize, out2[0] as usize) };
        assert_eq!(res, "ok");
    }
}

#[cfg(test)]
mod tests_i18n {
    use super::sub_a39240;

    #[test]
    fn test_a39240_interpolates_placeholders() {
        let tmpl = b"Hello {0}, you got {1} kills and {9}!";
        let arg0 = b"vida";
        let arg1 = b"42";
        let args: [u64; 4] = [
            arg0.as_ptr() as u64,
            arg0.len() as u64,
            arg1.as_ptr() as u64,
            arg1.len() as u64,
        ];
        let mut out = [0u64; 3];
        let ret = sub_a39240(
            out.as_mut_ptr() as i64,
            tmpl.as_ptr() as i64,
            tmpl.len() as u64,
            args.as_ptr() as i64,
            2,
        );
        assert_eq!(ret, out[1] as i64);
        let s = unsafe { String::from_raw_parts(out[1] as *mut u8, out[2] as usize, out[0] as usize) };
        assert_eq!(s, "Hello vida, you got 42 kills and !");
    }

    #[test]
    fn test_a39240_empty_and_short_strings() {
        let mut out = [0u64; 3];
        sub_a39240(out.as_mut_ptr() as i64, b"".as_ptr() as i64, 0, 0, 0);
        assert_eq!(out[2], 0);
        assert_eq!(out[0], 0);
        let mut out2 = [0u64; 3];
        let s = b"ok";
        sub_a39240(out2.as_mut_ptr() as i64, s.as_ptr() as i64, 2, 0, 0);
        let res = unsafe { String::from_raw_parts(out2[1] as *mut u8, out2[2] as usize, out2[0] as usize) };
        assert_eq!(res, "ok");
    }
}
