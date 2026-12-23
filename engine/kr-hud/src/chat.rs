// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-hud/src/chat.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

extern "C" {
    fn malloc(size: usize) -> *mut u8;
    fn free(ptr: *mut u8);
    fn realloc(ptr: *mut u8, size: usize) -> *mut u8;
}

#[inline]
unsafe fn heap_malloc(size: usize) -> *mut u8 {
    malloc(size)
}

#[inline]
unsafe fn heap_free(ptr: *mut u8) {
    if !ptr.is_null() {
        free(ptr);
    }
}

#[inline]
unsafe fn copy_bytes(dst: *mut u8, src: *const u8, len: usize) {
    core::ptr::copy_nonoverlapping(src, dst, len);
}

#[inline]
unsafe fn cmp_bytes(a: *const u8, b: *const u8, len: usize) -> i32 {
    let sa = core::slice::from_raw_parts(a, len);
    let sb = core::slice::from_raw_parts(b, len);
    if sa == sb { 0 } else { 1 }
}

#[inline]
fn test_bit64(mask: &i64, bit: u64) -> bool {
    ((*mask as u64) >> (bit & 63)) & 1 != 0
}

#[inline(never)]
fn panic_borrow_mut(_loc: usize) -> ! {
    panic!("RefCell already borrowed mutably");
}

#[inline(never)]
fn panic_capacity_overflow(_a1: usize, _a2: usize, _a3: usize) -> ! {
    panic!("capacity overflow");
}

#[inline(never)]
fn panic_alloc_error(align: usize, size: usize) -> ! {
    panic!("memory allocation of {} bytes (align {}) failed", size, align);
}

/// Grow a raw `Vec<[u64; 4]>` (32-byte element stride) laid out as `[cap, ptr, len]`.
pub(crate) unsafe fn raw_vec_grow_32(vec_hdr: *mut u64) {
    let old_cap = *vec_hdr as usize;
    let old_ptr = *vec_hdr.add(1) as *mut u8;
    let new_cap = if old_cap == 0 { 4 } else { old_cap * 2 };
    let new_bytes = new_cap * 32;
    let new_ptr = if old_cap == 0 || old_ptr.is_null() {
        malloc(new_bytes)
    } else {
        realloc(old_ptr, new_bytes)
    };
    if new_ptr.is_null() {
        panic_alloc_error(8, new_bytes);
    }
    *vec_hdr = new_cap as u64;
    *vec_hdr.add(1) = new_ptr as u64;
}

// evidence=native-exact | addr=0xabb6c0 | size=132B | source=crates/kr-hud/src/chat.rs:187 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb6c0(a1: *mut *mut u64, mut a2: *mut u8) {
    use self::panic_borrow_mut as sub_1726d0;
    use self::raw_vec_grow_32 as sub_21b8e0;

    let mut v2 = *a1;
    if *v2.add(2) != 0 {
        sub_1726d0(0x31B71B0);
    }
    *v2.add(2) = (-1_i64) as u64;
    let v3 = *v2.add(5);
    if v3 == *v2.add(3) {
        let v5 = v2;
        let v6 = a2;
        sub_21b8e0(v2.add(3));
        a2 = v6;
        v2 = v5;
    }
    let data = *v2.add(4) as *mut u8;
    *(data.add((32 * v3) as usize) as *mut u64) = 0x8000000000000008_u64;
    *v2.add(5) = v3 + 1;
    *v2.add(2) = (*v2.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    let prev = *v2;
    *v2 = prev.wrapping_sub(1);
    if prev == 1 {
        sub_abb0e0(v2);
    }
}

// evidence=native-exact | addr=0xabb750 | size=108B | source=crates/kr-hud/src/chat.rs:187 | panic_locs=1
// attributed_module=kr_hud::chat | attr_crate=kr-hud | attr_source=crates/kr-hud/src/chat.rs:187 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb750(a1: *mut *mut u64, mut a2: *mut u8) -> u64 {
    use self::panic_borrow_mut as sub_1726d0;
    use self::raw_vec_grow_32 as sub_21b8e0;

    let v2 = *a1;
    if *((v2 as *const u8).add(16) as *const u64) != 0 {
        sub_1726d0(0x31B71B0);
    }
    *v2.add(2) = (-1_i64) as u64;
    let v3 = *v2.add(5);
    if v3 == *v2.add(3) {
        let v5 = a2;
        sub_21b8e0(v2.add(3));
        a2 = v5;
    }
    let result = *v2.add(4);
    *((result as *mut u8).add((32 * v3) as usize) as *mut u64) = 0x8000000000000008_u64;
    *v2.add(5) = v3 + 1;
    *v2.add(2) = (*v2.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    result
}

// evidence=native-exact | addr=0xabb4b0 | size=270B | source=crates/kr-hud/src/chat.rs:204 | panic_locs=1
// attributed_module=kr_hud::chat | attr_crate=kr-hud | attr_source=crates/kr-hud/src/chat.rs:204 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb4b0(a1: *mut *mut u64, a2: *const u8) {
    use self::copy_bytes as memcpy;
    use self::heap_malloc as malloc;
    use self::panic_alloc_error as sub_16c973;
    use self::panic_borrow_mut as sub_1726d0;
    use self::panic_capacity_overflow as sub_16c9a0;
    use self::raw_vec_grow_32 as sub_21b8e0;

    let v2 = *(a2.add(24) as *const *const u8);
    let mut v3 = v2.add(80);
    let v4 = *v2.add(103);
    let v5 = v4.wrapping_add(64);
    let mut v6: u8 = 24;
    if v5 < 0x18 {
        v6 = v4.wrapping_add(64);
    }
    if v4 >= 0xD8 {
        v3 = *(v2.add(80) as *const *const u8);
    }
    let mut v7: i64 = v6 as i64;
    if v4 >= 0xD8 {
        v7 = *(v2.add(88) as *const i64);
    }
    if v7 < 0 {
        sub_16c9a0(a1 as usize, v6 as usize, v5 as usize);
    }
    let v8 = *a1;
    let v10: u64 = if v7 == 0 {
        if *v8.add(2) != 0 {
            sub_1726d0(0x31B7168);
        }
        1
    } else {
        let v9 = malloc(v7 as usize);
        if v9.is_null() {
            sub_16c973(1, v7 as usize);
        }
        memcpy(v9, v3, v7 as usize);
        if *v8.add(2) != 0 {
            sub_1726d0(0x31B7168);
        }
        v9 as u64
    };
    *v8.add(2) = (-1_i64) as u64;
    let v11 = *v8.add(5);
    if v11 == *v8.add(3) {
        sub_21b8e0(v8.add(3));
    }
    let v12 = *v8.add(4) as *mut u8;
    let v13 = (32 * v11) as usize;
    *(v12.add(v13) as *mut u64) = 0x8000000000000009_u64;
    *(v12.add(v13 + 8) as *mut i64) = v7;
    *(v12.add(v13 + 16) as *mut u64) = v10;
    *(v12.add(v13 + 24) as *mut i64) = v7;
    *v8.add(5) = v11 + 1;
    *v8.add(2) = (*v8.add(2)).wrapping_add(1);
    let prev = *v8;
    *v8 = prev.wrapping_sub(1);
    if prev == 1 {
        sub_abb0e0(v8);
    }
    if false {
        sub_abb5c0(a1, a2);
    }
}

// evidence=native-exact | addr=0xabb5c0 | size=255B | source=crates/kr-hud/src/chat.rs:204 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb5c0(a1: *mut *mut u64, a2: *const u8) -> u64 {
    use self::copy_bytes as memcpy;
    use self::heap_malloc as malloc;
    use self::panic_alloc_error as sub_16c973;
    use self::panic_borrow_mut as sub_1726d0;
    use self::panic_capacity_overflow as sub_16c9a0;
    use self::raw_vec_grow_32 as sub_21b8e0;

    let v2 = *(a2.add(24) as *const *const u8);
    let mut v3 = v2.add(80);
    let v4 = *v2.add(103);
    let v5 = v4.wrapping_add(64);
    let mut v6: u8 = 24;
    if v5 < 0x18 {
        v6 = v4.wrapping_add(64);
    }
    if v4 >= 0xD8 {
        v3 = *(v2.add(80) as *const *const u8);
    }
    let mut v7: i64 = v6 as i64;
    if v4 >= 0xD8 {
        v7 = *(v2.add(88) as *const i64);
    }
    if v7 < 0 {
        sub_16c9a0(a1 as usize, v6 as usize, v5 as usize);
    }
    let v11 = *a1;
    let v10: u64 = if v7 == 0 {
        if *((v11 as *const u8).add(16) as *const u64) != 0 {
            sub_1726d0(0x31B7168);
        }
        1
    } else {
        let v9 = malloc(v7 as usize);
        if v9.is_null() {
            sub_16c973(1, v7 as usize);
        }
        memcpy(v9, v3, v7 as usize);
        if *((v11 as *const u8).add(16) as *const u64) != 0 {
            sub_1726d0(0x31B7168);
        }
        v9 as u64
    };
    *v11.add(2) = (-1_i64) as u64;
    let v12 = *v11.add(5);
    if v12 == *v11.add(3) {
        sub_21b8e0(v11.add(3));
    }
    let result = *v11.add(4);
    let v14 = (32 * v12) as usize;
    *((result as *mut u8).add(v14) as *mut u64) = 0x8000000000000009_u64;
    *((result as *mut u8).add(v14 + 8) as *mut i64) = v7;
    *((result as *mut u8).add(v14 + 16) as *mut u64) = v10;
    *((result as *mut u8).add(v14 + 24) as *mut i64) = v7;
    *v11.add(5) = v12 + 1;
    *v11.add(2) = (*v11.add(2)).wrapping_add(1);
    if false {
        sub_abb6c0(a1, a2 as *mut u8);
    }
    result
}

// evidence=native-exact | addr=0xabb310 | size=399B | source=crates/kr-hud/src/chat.rs:217 | panic_locs=1
// attributed_module=kr_hud::chat | attr_crate=kr-hud | attr_source=crates/kr-hud/src/chat.rs:217 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb310(a1: *mut *mut u64, a2: *mut u8) {
    use self::cmp_bytes as bcmp;
    use self::copy_bytes as memcpy;
    use self::heap_free as free;
    use self::heap_malloc as malloc;
    use self::panic_alloc_error as sub_16c973;
    use self::panic_borrow_mut as sub_1726d0;
    use self::panic_capacity_overflow as sub_16c9a0;
    use self::raw_vec_grow_32 as sub_21b8e0;

    *a2.add(41) = 1;
    let v3 = *(a2.add(24) as *const *const u8);
    let mut v4 = v3.add(32);
    let v5 = *v3.add(55);
    let v6 = v5.wrapping_add(64);
    let mut v7: u8 = 24;
    if v6 < 0x18 {
        v7 = v5.wrapping_add(64);
    }
    if v5 >= 0xD8 {
        v4 = *(v3.add(32) as *const *const u8);
    }
    let mut v8: i64 = v7 as i64;
    if v5 >= 0xD8 {
        v8 = *(v3.add(40) as *const i64);
    }
    if v8 < 0 {
        sub_16c9a0(a1 as usize, a2 as usize, v6 as usize);
    }
    if v8 != 0 {
        let v11 = malloc(v8 as usize);
        if !v11.is_null() {
            let v12 = v11;
            memcpy(v11, v4, v8 as usize);
            let mut matched = false;
            let mut v13: u64 = 0;
            let mut v2: u8 = 0;
            if v8 == 3 {
                if bcmp(v12, b"Tab".as_ptr(), 3) == 0 {
                    v13 = 0x8000000000000008_u64;
                    matched = true;
                }
            } else if v8 == 6 {
                if bcmp(v12, b"Escape".as_ptr(), 6) == 0 {
                    v13 = 0x8000000000000007_u64;
                    v2 = 0;
                    matched = true;
                }
            } else if v8 == 5 && bcmp(v12, b"Enter".as_ptr(), 5) == 0 {
                v13 = 0x8000000000000007_u64;
                v2 = 1;
                matched = true;
            }
            if matched {
                *a2.add(43) = 1;
                let v14 = *a1;
                if *((v14 as *const u8).add(16) as *const u64) != 0 {
                    sub_1726d0(0x31B7180);
                }
                *v14.add(2) = (-1_i64) as u64;
                let v15 = *v14.add(5);
                if v15 == *v14.add(3) {
                    sub_21b8e0(v14.add(3));
                }
                let v16 = *v14.add(4) as *mut u8;
                let v17 = (32 * v15) as usize;
                *(v16.add(v17) as *mut u64) = v13;
                *v16.add(v17 + 8) = v2;
                *v14.add(5) = v15 + 1;
                *v14.add(2) = (*v14.add(2)).wrapping_add(1);
            }
            free(v12);
            return;
        }
        sub_16c973(1, v8 as usize);
        let v19 = *a1;
        let prev = *v19;
        *v19 = prev.wrapping_sub(1);
        if prev == 1 {
            sub_abb0e0(v19);
        }
    }
}

// evidence=native-exact | addr=0xabb1d0 | size=137B | source=crates/kr-hud/src/chat.rs:230 | panic_locs=1
// attributed_module=kr_hud::chat | attr_crate=kr-hud | attr_source=crates/kr-hud/src/chat.rs:230 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb1d0(a1: *mut *mut u64, mut a2: *mut u8) {
    use self::panic_borrow_mut as sub_1726d0;
    use self::raw_vec_grow_32 as sub_21b8e0;

    let mut v2 = *a1;
    if *v2.add(2) != 0 {
        sub_1726d0(0x31B7198);
    }
    *v2.add(2) = (-1_i64) as u64;
    let v3 = *v2.add(5);
    if v3 == *v2.add(3) {
        let v7 = v2;
        let v8 = a2;
        sub_21b8e0(v2.add(3));
        a2 = v8;
        v2 = v7;
    }
    let v4 = *v2.add(4) as *mut u8;
    let v5 = (32 * v3) as usize;
    *(v4.add(v5) as *mut u64) = 0x8000000000000007_u64;
    *v4.add(v5 + 8) = 1;
    *v2.add(5) = v3 + 1;
    *v2.add(2) = (*v2.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    let prev = *v2;
    *v2 = prev.wrapping_sub(1);
    if prev == 1 {
        sub_abb0e0(v2);
    }
}

// evidence=native-exact | addr=0xabb260 | size=113B | source=crates/kr-hud/src/chat.rs:230 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb260(a1: *mut *mut u64, mut a2: *mut u8) -> u64 {
    use self::panic_borrow_mut as sub_1726d0;
    use self::raw_vec_grow_32 as sub_21b8e0;

    let v2 = *a1;
    if *((v2 as *const u8).add(16) as *const u64) != 0 {
        sub_1726d0(0x31B7198);
    }
    *v2.add(2) = (-1_i64) as u64;
    let v3 = *v2.add(5);
    if v3 == *v2.add(3) {
        let v6 = a2;
        sub_21b8e0(v2.add(3));
        a2 = v6;
    }
    let result = *v2.add(4);
    let v5 = (32 * v3) as usize;
    *((result as *mut u8).add(v5) as *mut u64) = 0x8000000000000007_u64;
    *(result as *mut u8).add(v5 + 8) = 1;
    *v2.add(5) = v3 + 1;
    *v2.add(2) = (*v2.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    result
}

// evidence=native-exact | addr=0xabafe0 | size=132B | source=crates/kr-hud/src/chat.rs:243 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abafe0(a1: *mut *mut u64, mut a2: *mut u8) -> u64 {
    use self::panic_borrow_mut as sub_1726d0;
    use self::raw_vec_grow_32 as sub_21b8e0;

    let mut v2 = *a1;
    if *v2.add(2) != 0 {
        sub_1726d0(0x31B71C8);
    }
    *v2.add(2) = (-1_i64) as u64;
    let v3 = *v2.add(5);
    if v3 == *v2.add(3) {
        let v6 = v2;
        let v7 = a2;
        sub_21b8e0(v2.add(3));
        a2 = v7;
        v2 = v6;
    }
    let result = *v2.add(4);
    *((result as *mut u8).add((32 * v3) as usize) as *mut u64) = 0x8000000000000006_u64;
    *v2.add(5) = v3 + 1;
    *v2.add(2) = (*v2.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    let prev = *v2;
    *v2 = prev.wrapping_sub(1);
    if prev == 1 {
        sub_abb0e0(v2);
        return 0;
    }
    result
}

// evidence=native-exact | addr=0xabb070 | size=108B | source=crates/kr-hud/src/chat.rs:243 | panic_locs=1
// attributed_module=kr_hud::chat | attr_crate=kr-hud | attr_source=crates/kr-hud/src/chat.rs:243 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb070(a1: *mut *mut u64, mut a2: *mut u8) -> u64 {
    use self::panic_borrow_mut as sub_1726d0;
    use self::raw_vec_grow_32 as sub_21b8e0;

    let v2 = *a1;
    if *((v2 as *const u8).add(16) as *const u64) != 0 {
        sub_1726d0(0x31B71C8);
    }
    *v2.add(2) = (-1_i64) as u64;
    let v3 = *v2.add(5);
    if v3 == *v2.add(3) {
        let v5 = a2;
        sub_21b8e0(v2.add(3));
        a2 = v5;
    }
    let result = *v2.add(4);
    *((result as *mut u8).add((32 * v3) as usize) as *mut u64) = 0x8000000000000006_u64;
    *v2.add(5) = v3 + 1;
    *v2.add(2) = (*v2.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    result
}

// evidence=native-neighbor | addr=0xabb0e0 | size=219B | source=crates/kr-hud/src/chat.rs:? | panic_locs=0
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb0e0(ptr: *mut u64) {
    use self::heap_free as free;
    use self::test_bit64 as _bittest64;

    let ptra = *ptr.add(4) as *mut u64;
    let mut v2 = *ptr.add(5);
    if v2 != 0 {
        let mut v3 = ptra.add(1);
        let v4: i64 = 501;
        loop {
            let v6 = *v3.sub(1) as i64;
            let mut v7 = (v6 as u64) ^ 0x8000000000000000_u64;
            if v6 >= 0 {
                v7 = 1;
            }
            let mut do_free = false;
            let mut v5: usize = 2;
            if v7 <= 8 {
                if _bittest64(&v4, v7) {
                    // unit / copy variant, nothing to free
                } else if v7 == 1 {
                    v5 = 1;
                    if v6 != 0 {
                        do_free = true;
                    }
                } else if *v3 != 0 {
                    do_free = true;
                }
            } else if *v3 != 0 {
                do_free = true;
            }
            if do_free {
                free(*v3.add(v5 - 1) as *mut u8);
            }
            v3 = v3.add(4);
            v2 -= 1;
            if v2 == 0 {
                break;
            }
        }
    }
    if *ptr.add(3) != 0 {
        free(ptra as *mut u8);
    }
    if ptr != (-1_isize) as *mut u64 {
        let prev = *ptr.add(1);
        *ptr.add(1) = prev.wrapping_sub(1);
        if prev == 1 {
            free(ptr as *mut u8);
        }
    }
}

// evidence=native-neighbor | addr=0xabb1c0 | size=5B | source=crates/kr-hud/src/chat.rs:? | panic_locs=0
pub unsafe fn sub_abb1c0(_a1: usize, a2: *mut u8) {
    *a2.add(41) = 1;
}

// evidence=native-neighbor | addr=0xabb1c8 | size=5B | source=crates/kr-hud/src/chat.rs:? | panic_locs=0
pub unsafe fn sub_abb1c8(_a1: usize, a2: *mut u8) {
    *a2.add(41) = 1;
}

// evidence=native-neighbor | addr=0xabb2e0 | size=47B | source=crates/kr-hud/src/chat.rs:? | panic_locs=0
pub unsafe fn sub_abb2e0(a1: *mut *mut u64, a2: *mut u8) {
    let mut v3 = *a1;
    let v1 = v3;
    sub_abb310(&mut v3 as *mut *mut u64, a2);
    let prev = *v1;
    *v1 = prev.wrapping_sub(1);
    if prev == 1 {
        sub_abb0e0(v1);
    }
}

// evidence=native-neighbor | addr=0xabb4a0 | size=13B | source=crates/kr-hud/src/chat.rs:? | panic_locs=0
// Note: IDA decompiles the enclosing 0xabb310-0xabb4ad function body for tail chunk 0xabb4a0.
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb4a0(a1: *mut *mut u64, a2: *mut u8) {
    use self::cmp_bytes as bcmp;
    use self::copy_bytes as memcpy;
    use self::heap_free as free;
    use self::heap_malloc as malloc;
    use self::panic_alloc_error as sub_16c973;
    use self::panic_borrow_mut as sub_1726d0;
    use self::panic_capacity_overflow as sub_16c9a0;
    use self::raw_vec_grow_32 as sub_21b8e0;

    *a2.add(41) = 1;
    let v3 = *(a2.add(24) as *const *const u8);
    let mut v4 = v3.add(32);
    let v5 = *v3.add(55);
    let v6 = v5.wrapping_add(64);
    let mut v7: u8 = 24;
    if v6 < 0x18 {
        v7 = v5.wrapping_add(64);
    }
    if v5 >= 0xD8 {
        v4 = *(v3.add(32) as *const *const u8);
    }
    let mut v8: i64 = v7 as i64;
    if v5 >= 0xD8 {
        v8 = *(v3.add(40) as *const i64);
    }
    if v8 < 0 {
        sub_16c9a0(a1 as usize, a2 as usize, v6 as usize);
    }
    if v8 != 0 {
        let v11 = malloc(v8 as usize);
        if !v11.is_null() {
            let v12 = v11;
            memcpy(v11, v4, v8 as usize);
            let mut matched = false;
            let mut v13: u64 = 0;
            let mut v2: u8 = 0;
            if v8 == 3 {
                if bcmp(v12, b"Tab".as_ptr(), 3) == 0 {
                    v13 = 0x8000000000000008_u64;
                    matched = true;
                }
            } else if v8 == 6 {
                if bcmp(v12, b"Escape".as_ptr(), 6) == 0 {
                    v13 = 0x8000000000000007_u64;
                    v2 = 0;
                    matched = true;
                }
            } else if v8 == 5 && bcmp(v12, b"Enter".as_ptr(), 5) == 0 {
                v13 = 0x8000000000000007_u64;
                v2 = 1;
                matched = true;
            }
            if matched {
                *a2.add(43) = 1;
                let v14 = *a1;
                if *((v14 as *const u8).add(16) as *const u64) != 0 {
                    sub_1726d0(0x31B7180);
                }
                *v14.add(2) = (-1_i64) as u64;
                let v15 = *v14.add(5);
                if v15 == *v14.add(3) {
                    sub_21b8e0(v14.add(3));
                }
                let v16 = *v14.add(4) as *mut u8;
                let v17 = (32 * v15) as usize;
                *(v16.add(v17) as *mut u64) = v13;
                *v16.add(v17 + 8) = v2;
                *v14.add(5) = v15 + 1;
                *v14.add(2) = (*v14.add(2)).wrapping_add(1);
            }
            free(v12);
            return;
        }
        sub_16c973(1, v8 as usize);
        let v19 = *a1;
        let prev = *v19;
        *v19 = prev.wrapping_sub(1);
        if prev == 1 {
            sub_abb0e0(v19);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn alloc_rc_action_queue(strong: u64, weak: u64) -> *mut u64 {
        let p = malloc(48) as *mut u64;
        *p.add(0) = strong;
        *p.add(1) = weak;
        *p.add(2) = 0; // RefCell borrow = 0
        *p.add(3) = 0; // cap = 0
        *p.add(4) = 0; // data = null
        *p.add(5) = 0; // len = 0
        p
    }

    #[test]
    fn test_abb1c0_and_abb1c8_set_event_flag() {
        let mut ev = [0u8; 64];
        unsafe {
            sub_abb1c0(0, ev.as_mut_ptr());
            assert_eq!(ev[41], 1);
            ev[41] = 0;
            sub_abb1c8(0, ev.as_mut_ptr());
            assert_eq!(ev[41], 1);
        }
    }

    #[test]
    fn test_abafe0_abb070_abb1d0_abb260_abb6c0_abb750_and_abb0e0_drop() {
        unsafe {
            let mut rc = alloc_rc_action_queue(4, 1);
            let mut ev = [1u8; 64];

            let data0 = sub_abb070(&mut rc, ev.as_mut_ptr());
            assert_ne!(data0, 0);
            assert_eq!(ev[44], 0);
            assert_eq!(*rc.add(5), 1);
            assert_eq!(*(data0 as *const u64), 0x8000000000000006_u64);

            ev[44] = 1;
            let _ = sub_abb260(&mut rc, ev.as_mut_ptr());
            assert_eq!(ev[44], 0);
            assert_eq!(*rc.add(5), 2);
            let e1 = (*rc.add(4) as *const u8).add(32);
            assert_eq!(*(e1 as *const u64), 0x8000000000000007_u64);
            assert_eq!(*e1.add(8), 1);

            ev[44] = 1;
            let _ = sub_abb750(&mut rc, ev.as_mut_ptr());
            assert_eq!(ev[44], 0);
            assert_eq!(*rc.add(5), 3);
            let e2 = (*rc.add(4) as *const u8).add(64);
            assert_eq!(*(e2 as *const u64), 0x8000000000000008_u64);

            // Now test the strong-decrement variants (strong: 4 -> 3 -> 2 -> 1 -> 0 & drop)
            sub_abb6c0(&mut rc, ev.as_mut_ptr());
            assert_eq!(*rc, 3);
            assert_eq!(*rc.add(5), 4);

            sub_abb1d0(&mut rc, ev.as_mut_ptr());
            assert_eq!(*rc, 2);
            assert_eq!(*rc.add(5), 5);

            // Drop strong from 2 -> 1
            let _ = sub_abafe0(&mut rc, ev.as_mut_ptr());
            assert_eq!(*rc, 1);
            assert_eq!(*rc.add(5), 6);

            // Final call drops strong 1 -> 0 and calls sub_abb0e0 to free Vec + RcBox
            let r = sub_abafe0(&mut rc, ev.as_mut_ptr());
            assert_eq!(r, 0);
        }
    }

    #[test]
    fn test_abb4b0_and_abb5c0_push_text_action_and_drop() {
        unsafe {
            let mut rc = alloc_rc_action_queue(2, 1);
            // Build inline CompactString at payload+80..104: len=5 -> tag byte at +103 is (5 - 64) as u8 = 197 (0xC5 < 0xD8)
            let mut payload = [0u8; 128];
            payload[80..85].copy_from_slice(b"hello");
            payload[103] = 5u8.wrapping_sub(64);
            let mut ev = [0u8; 64];
            *(ev.as_mut_ptr().add(24) as *mut *const u8) = payload.as_ptr();

            let data = sub_abb5c0(&mut rc, ev.as_ptr());
            assert_ne!(data, 0);
            assert_eq!(*rc.add(5), 1);
            let elem = data as *const u64;
            assert_eq!(*elem, 0x8000000000000009_u64);
            assert_eq!(*elem.add(1), 5);
            let s_ptr = *elem.add(2) as *const u8;
            assert_eq!(core::slice::from_raw_parts(s_ptr, 5), b"hello");

            // Drop strong 2 -> 1
            sub_abb4b0(&mut rc, ev.as_ptr());
            assert_eq!(*rc, 1);
            assert_eq!(*rc.add(5), 2);
            // Drop strong 1 -> 0 (frees both copied strings, Vec buffer, and RcBox)
            sub_abb4b0(&mut rc, ev.as_ptr());
        }
    }

    #[test]
    fn test_abb310_abb2e0_and_abb4a0_key_dispatch() {
        unsafe {
            let mut rc = alloc_rc_action_queue(2, 1);
            let mut payload = [0u8; 64];
            let mut ev = [0u8; 64];
            *(ev.as_mut_ptr().add(24) as *mut *const u8) = payload.as_ptr();

            // Key "Tab" (len 3)
            payload[32..35].copy_from_slice(b"Tab");
            payload[55] = 3u8.wrapping_sub(64);
            sub_abb310(&mut rc, ev.as_mut_ptr());
            assert_eq!(ev[41], 1);
            assert_eq!(ev[43], 1);
            assert_eq!(*rc.add(5), 1);
            assert_eq!(*(*rc.add(4) as *const u64), 0x8000000000000008_u64);

            // Key "Escape" (len 6) via sub_abb4a0
            ev[43] = 0;
            payload[32..38].copy_from_slice(b"Escape");
            payload[55] = 6u8.wrapping_sub(64);
            sub_abb4a0(&mut rc, ev.as_mut_ptr());
            assert_eq!(ev[43], 1);
            assert_eq!(*rc.add(5), 2);
            let e1 = (*rc.add(4) as *const u8).add(32);
            assert_eq!(*(e1 as *const u64), 0x8000000000000007_u64);
            assert_eq!(*e1.add(8), 0);

            // Key "Enter" (len 5) via sub_abb2e0 (decrements strong 2 -> 1)
            ev[43] = 0;
            payload[32..37].copy_from_slice(b"Enter");
            payload[55] = 5u8.wrapping_sub(64);
            sub_abb2e0(&mut rc, ev.as_mut_ptr());
            assert_eq!(*rc, 1);
            assert_eq!(*rc.add(5), 3);
            let e2 = (*rc.add(4) as *const u8).add(64);
            assert_eq!(*(e2 as *const u64), 0x8000000000000007_u64);
            assert_eq!(*e2.add(8), 1);

            // Final drop via sub_abb2e0 (strong 1 -> 0)
            sub_abb2e0(&mut rc, ev.as_mut_ptr());
        }
    }
}
