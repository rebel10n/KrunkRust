// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/config.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

#[cfg(not(target_arch = "wasm32"))]
extern "C" {
    fn malloc(size: usize) -> *mut core::ffi::c_void;
    fn free(ptr: *mut core::ffi::c_void);
}

#[inline]
unsafe fn c_malloc(size: usize) -> *mut u8 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        malloc(size) as *mut u8
    }
    #[cfg(target_arch = "wasm32")]
    {
        if size == 0 {
            return core::ptr::null_mut();
        }
        let layout = std::alloc::Layout::from_size_align_unchecked(size, 1);
        std::alloc::alloc(layout)
    }
}

#[inline]
unsafe fn c_free(ptr: *mut u8) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        free(ptr as *mut core::ffi::c_void);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = ptr;
    }
}

#[inline]
unsafe fn c_memcpy(dst: *mut u8, src: *const u8, n: usize) {
    if n != 0 {
        core::ptr::copy_nonoverlapping(src, dst, n);
    }
}

#[cold]
#[inline(never)]
fn capacity_overflow_16c9a0(_a1: i64, _a2: i64, _a3: i64) -> ! {
    panic!("capacity overflow");
}

#[cold]
#[inline(never)]
fn handle_alloc_error_16c973(align: usize, size: usize) -> f64 {
    panic!("memory allocation of {size} bytes (align {align}) failed");
}

#[cold]
#[inline(never)]
fn alloc_cleanup_b12790(_p: i64, _v: f64) {}

#[cold]
#[inline(never)]
fn slice_range_panic_172550(start: u64, end: u64, len: u64, _loc: usize) -> ! {
    panic!("range start {start}..{end} out of range for slice of length {len}");
}

unsafe fn vec_grow_one_16cac0(vec_buf: *mut [u64; 3]) {
    let old_cap = (*vec_buf)[0] as usize;
    let old_ptr = (*vec_buf)[1] as *mut u8;
    let len = (*vec_buf)[2] as usize;
    let new_cap = if old_cap == 0 { 4 } else { old_cap.saturating_mul(2) };
    let new_ptr = c_malloc(new_cap);
    if new_ptr.is_null() {
        handle_alloc_error_16c973(1, new_cap);
    }
    if len != 0 && !old_ptr.is_null() && old_ptr as usize != 1 {
        c_memcpy(new_ptr, old_ptr, len);
    }
    if old_cap != 0 && !old_ptr.is_null() && old_ptr as usize != 1 {
        c_free(old_ptr);
    }
    (*vec_buf)[0] = new_cap as u64;
    (*vec_buf)[1] = new_ptr as u64;
}

unsafe fn str_from_utf8_34ea90(out: *mut [u64; 3], ptr: *const u8, len: usize) {
    let bytes = if len == 0 {
        &[]
    } else {
        core::slice::from_raw_parts(ptr, len)
    };
    match core::str::from_utf8(bytes) {
        Ok(s) => {
            (*out)[0] = 0;
            (*out)[1] = s.as_ptr() as u64;
            (*out)[2] = s.len() as u64;
        }
        Err(_) => {
            (*out)[0] = 1;
            (*out)[1] = 0;
            (*out)[2] = 0;
        }
    }
}

unsafe fn string_from_utf8_lossy_30b8b0(out: *mut [u64; 3], ptr: *const u8, len: usize, _scratch: u64) {
    let bytes = if len == 0 {
        &[]
    } else {
        core::slice::from_raw_parts(ptr, len)
    };
    match std::string::String::from_utf8_lossy(bytes) {
        std::borrow::Cow::Borrowed(s) => {
            (*out)[0] = (-1_i64) as u64;
            (*out)[1] = s.as_ptr() as u64;
            (*out)[2] = s.len() as u64;
        }
        std::borrow::Cow::Owned(owned) => {
            let owned_bytes = owned.as_bytes();
            let olen = owned_bytes.len();
            if olen == 0 {
                (*out)[0] = 0;
                (*out)[1] = 1;
                (*out)[2] = 0;
            } else {
                let buf = c_malloc(olen);
                if buf.is_null() {
                    handle_alloc_error_16c973(1, olen);
                }
                c_memcpy(buf, owned_bytes.as_ptr(), olen);
                (*out)[0] = olen as u64;
                (*out)[1] = buf as u64;
                (*out)[2] = olen as u64;
            }
        }
    }
}

// evidence=ida-playable | addr=0xb08ed0 | size=757B | source=crates/kr-net/src/config.rs:371
// attributed_module=kr_net::config | attr_crate=kr-net | attr_source=crates/kr-net/src/config.rs:371 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_b08ed0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64) {
    use self::alloc_cleanup_b12790 as sub_b12790;
    use self::c_free as free;
    use self::c_malloc as malloc;
    use self::c_memcpy as memcpy;
    use self::capacity_overflow_16c9a0 as sub_16c9a0;
    use self::handle_alloc_error_16c973 as sub_16c973;
    use self::slice_range_panic_172550 as sub_172550;
    use self::str_from_utf8_34ea90 as sub_34ea90;
    use self::string_from_utf8_lossy_30b8b0 as sub_30b8b0;
    use self::vec_grow_one_16cac0 as sub_16cac0;

    unsafe {
        if a3 < 0 {
            sub_16c9a0(a1, a2, a3);
        }
        let v4 = a1 as *mut u64;
        let mut vec_buf: [u64; 3] = [0, 1, 0]; // [cap (v26), ptr, len (v28)]
        let mut src: [u64; 3] = [0; 3]; // [tag/cap, ptr, size]
        let v20: *const u8;
        let mut v9: usize;

        if a3 != 0 {
            let v5 = a3 as u64;
            let v7 = malloc(v5 as usize);
            if v7.is_null() {
                let v24 = sub_16c973(1, v5 as usize);
                sub_b12790(160, v24);
                return;
            }
            let mut v8 = v7;
            vec_buf[0] = v5;
            vec_buf[1] = v7 as u64;
            vec_buf[2] = 0;
            v9 = 0;
            let mut v10: u64 = 0;
            let in_ptr = a2 as *const u8;

            loop {
                let mut v11: u32 = *in_ptr.add(v10 as usize) as u32;
                let mut emit_byte = false;

                if v11 != 37 {
                    if v11 == 43 {
                        v11 = (v11 & !0xFF) | 32;
                    }
                    emit_byte = true;
                } else {
                    a4 = v10.wrapping_add(2);
                    if v10.wrapping_add(2) >= v5 {
                        emit_byte = true;
                    }
                }

                if !emit_byte {
                    if v10 > 0xFFFF_FFFF_FFFF_FFFC_u64 || v10.wrapping_add(3) > v5 {
                        sub_172550(v10.wrapping_add(1), v10.wrapping_add(3), v5, 0);
                    }
                    let v32 = v10.wrapping_add(2);
                    sub_34ea90(&mut src, in_ptr.add(v10 as usize + 1), 2);
                    let mut parsed = false;

                    if (src[0] as u32) != 1 {
                        let size = src[2] as usize;
                        a4 = size as u64;
                        if size != 0 {
                            let s_ptr = src[1] as *const u8;
                            let v12: u8 = *s_ptr;
                            let allow = if size != 1 {
                                true
                            } else {
                                v12 != 43 && v12 != 45
                            };
                            if allow {
                                let v13: usize = usize::from(v12 == 43);
                                let v14 = size - v13;
                                let v15 = s_ptr.add(v13);
                                if v14 >= 3 {
                                    let neg_len = (v13 as isize) - (size as isize);
                                    let mut v17: isize = 0;
                                    let mut v18: u8 = 0;
                                    while v18 <= 0xF {
                                        let v19 = *v15.add(v17 as usize) as u32;
                                        let mut d = v19.wrapping_sub(48);
                                        if v19 >= 0x3A {
                                            d = (v19.wrapping_sub(65) & 0xFFFF_FFDF_u32).wrapping_add(10);
                                        }
                                        if d > 0xF {
                                            break;
                                        }
                                        v11 = ((16 * (v18 as u32)) | d) & 0xFF;
                                        v17 += 1;
                                        v18 = v11 as u8;
                                        if v17 + neg_len == 0 {
                                            v10 = v32;
                                            parsed = true;
                                            break;
                                        }
                                    }
                                } else if v14 == 0 {
                                    v11 = 0;
                                    v10 = v32;
                                    parsed = true;
                                } else {
                                    let c0 = *v15 as u32;
                                    a4 = c0 as u64;
                                    let mut d0 = c0.wrapping_sub(48);
                                    if c0 >= 0x3A {
                                        d0 = (c0.wrapping_sub(65) & 0xFFFF_FFDF_u32).wrapping_add(10);
                                    }
                                    if d0 <= 0xF {
                                        v11 = d0;
                                        if v14 == 1 {
                                            v10 = v32;
                                            parsed = true;
                                        } else {
                                            let c1 = *v15.add(1) as u32;
                                            a4 = c1 as u64;
                                            let mut d1 = c1.wrapping_sub(48);
                                            if c1 >= 0x3A {
                                                d1 = (c1.wrapping_sub(65) & 0xFFFF_FFDF_u32).wrapping_add(10);
                                            }
                                            if d1 <= 0xF {
                                                v11 = ((16 * v11) | d1) & 0xFF;
                                                v10 = v32;
                                                parsed = true;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if !parsed {
                        v11 = 37;
                    }
                }

                if v9 == vec_buf[0] as usize {
                    sub_16cac0(&mut vec_buf);
                    v8 = vec_buf[1] as *mut u8;
                }
                *v8.add(v9) = v11 as u8;
                v9 += 1;
                vec_buf[2] = v9 as u64;

                v10 += 1;
                if v10 >= v5 {
                    v20 = vec_buf[1] as *const u8;
                    break;
                }
            }
        } else {
            vec_buf[0] = 0;
            vec_buf[1] = 1;
            v20 = 1 as *const u8;
            v9 = 0;
        }

        sub_30b8b0(&mut src, v20, v9, a4);
        if src[0] == (-1_i64) as u64 {
            let out_len = src[2];
            if (out_len & 0x8000_0000_0000_0000_u64) != 0 {
                sub_16c9a0(a1, a2, a3);
            }
            let v23: u64 = if out_len != 0 {
                let v21 = src[1] as *const u8;
                let v22 = malloc(out_len as usize);
                if v22.is_null() {
                    let v24 = sub_16c973(1, out_len as usize);
                    sub_b12790(160, v24);
                    return;
                }
                memcpy(v22, v21, out_len as usize);
                v22 as u64
            } else {
                1
            };
            *v4 = out_len;
            *v4.add(1) = v23;
            *v4.add(2) = out_len;
        } else {
            *v4 = src[0];
            *v4.add(1) = src[1];
            *v4.add(2) = src[2];
        }

        if vec_buf[0] != 0 {
            free(vec_buf[1] as *mut u8);
        }
    }
}

#[cfg(test)]
mod lifted_config_tests {
    use super::{c_free, sub_b08ed0};

    fn decode_via_b08ed0(input: &[u8]) -> String {
        let mut out: [u64; 3] = [0; 3];
        sub_b08ed0(
            out.as_mut_ptr() as i64,
            input.as_ptr() as i64,
            input.len() as i64,
            0,
        );
        let cap = out[0] as usize;
        let ptr = out[1] as *mut u8;
        let len = out[2] as usize;
        let s = if len == 0 {
            String::new()
        } else {
            unsafe {
                let slice = core::slice::from_raw_parts(ptr, len);
                String::from_utf8(slice.to_vec()).expect("valid utf8")
            }
        };
        if cap != 0 && !ptr.is_null() && ptr as usize != 1 {
            unsafe { c_free(ptr) };
        }
        s
    }

    #[test]
    fn test_b08ed0_empty_and_plain() {
        assert_eq!(decode_via_b08ed0(b""), "");
        assert_eq!(decode_via_b08ed0(b"krunker"), "krunker");
    }

    #[test]
    fn test_b08ed0_plus_and_percent_hex() {
        assert_eq!(decode_via_b08ed0(b"hello+world%21%20%2f%3A"), "hello world! /:");
        assert_eq!(decode_via_b08ed0(b"%41%62%30%ff"), "Ab0\u{FFFD}");
    }

    #[test]
    fn test_b08ed0_malformed_percent_passthrough() {
        assert_eq!(decode_via_b08ed0(b"100%"), "100%");
        assert_eq!(decode_via_b08ed0(b"%2"), "%2");
        assert_eq!(decode_via_b08ed0(b"%ZZok"), "%ZZok");
    }
}
