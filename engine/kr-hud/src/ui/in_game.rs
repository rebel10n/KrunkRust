// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-hud/src/ui/in_game.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

extern "C" {
    fn malloc(size: usize) -> *mut u8;
}

#[inline]
unsafe fn heap_malloc(size: usize) -> *mut u8 {
    malloc(size)
}

#[inline]
unsafe fn copy_bytes(dst: *mut u8, src: *const u8, len: usize) {
    core::ptr::copy_nonoverlapping(src, dst, len);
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

// evidence=native-exact | addr=0xabbc30 | size=132B | source=crates/kr-hud/src/ui/in_game.rs:528 | panic_locs=1
// attributed_module=kr_hud::ui::in_game | attr_crate=kr-hud | attr_source=crates/kr-hud/src/ui/in_game.rs:528 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abbc30(a1: *mut *mut u64, mut a2: *mut u8) {
    use self::panic_borrow_mut as sub_1726d0;
    use crate::chat::raw_vec_grow_32 as sub_21b8e0;
    use crate::chat::sub_abb0e0;

    let mut v2 = *a1;
    if *v2.add(2) != 0 {
        sub_1726d0(0x31B7228);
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
    *(data.add((32 * v3) as usize) as *mut u64) = 0x8000000000000000_u64;
    *v2.add(5) = v3 + 1;
    *v2.add(2) = (*v2.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    let prev = *v2;
    *v2 = prev.wrapping_sub(1);
    if prev == 1 {
        sub_abb0e0(v2);
    }
}

// evidence=native-exact | addr=0xabbcc0 | size=108B | source=crates/kr-hud/src/ui/in_game.rs:528 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abbcc0(a1: *mut *mut u64, mut a2: *mut u8) -> u64 {
    use self::panic_borrow_mut as sub_1726d0;
    use crate::chat::raw_vec_grow_32 as sub_21b8e0;

    let v2 = *a1;
    if *((v2 as *const u8).add(16) as *const u64) != 0 {
        sub_1726d0(0x31B7228);
    }
    *v2.add(2) = (-1_i64) as u64;
    let v3 = *v2.add(5);
    if v3 == *v2.add(3) {
        let v5 = a2;
        sub_21b8e0(v2.add(3));
        a2 = v5;
    }
    let result = *v2.add(4);
    *((result as *mut u8).add((32 * v3) as usize) as *mut u64) = 0x8000000000000000_u64;
    *v2.add(5) = v3 + 1;
    *v2.add(2) = (*v2.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    result
}

// evidence=native-exact | addr=0xabb910 | size=252B | source=crates/kr-hud/src/ui/in_game.rs:549 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abb910(a1: *const u64, mut a2: *mut u8, a3: *const u8, a4: i64) {
    use self::copy_bytes as memcpy;
    use self::heap_malloc as malloc;
    use self::panic_alloc_error as sub_16c973;
    use self::panic_borrow_mut as sub_1726d0;
    use self::panic_capacity_overflow as sub_16c9a0;
    use crate::chat::raw_vec_grow_32 as sub_21b8e0;
    use crate::chat::sub_abb0e0;

    let v4 = *a1 as *mut u64;
    if *((v4 as *const u8).add(16) as *const u64) != 0 {
        sub_1726d0(0x31B7590);
    }
    let v6 = *a1.add(1);
    *v4.add(2) = (-1_i64) as u64;
    if a4 < 0 {
        sub_16c9a0(a1 as usize, a2 as usize, a3 as usize);
    }
    let v10: u64;
    let v11: u64;
    if a4 == 0 {
        v10 = 1;
        v11 = *v4.add(5);
        if v11 == *v4.add(3) {
            let v15 = a2;
            sub_21b8e0(v4.add(3));
            a2 = v15;
        }
    } else {
        let v8 = a2;
        let v9 = malloc(a4 as usize);
        if v9.is_null() {
            sub_16c973(1, a4 as usize);
            sub_abba10(a1, a2, a3, a4);
            return;
        }
        v10 = v9 as u64;
        memcpy(v9, a3, a4 as usize);
        a2 = v8;
        v11 = *v4.add(5);
        if v11 == *v4.add(3) {
            let v15 = a2;
            sub_21b8e0(v4.add(3));
            a2 = v15;
        }
    }
    let v12 = *v4.add(4) as *mut u8;
    let v13 = (32 * v11) as usize;
    *(v12.add(v13) as *mut i64) = a4;
    *(v12.add(v13 + 8) as *mut u64) = v10;
    *(v12.add(v13 + 16) as *mut i64) = a4;
    *(v12.add(v13 + 24) as *mut u64) = v6;
    *v4.add(5) = v11 + 1;
    *v4.add(2) = (*v4.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    let prev = *v4;
    *v4 = prev.wrapping_sub(1);
    if prev == 1 {
        sub_abb0e0(v4);
    }
}

// evidence=native-exact | addr=0xabba10 | size=235B | source=crates/kr-hud/src/ui/in_game.rs:549 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abba10(a1: *const u64, mut a2: *mut u8, a3: *const u8, a4: i64) {
    use self::copy_bytes as memcpy;
    use self::heap_malloc as malloc;
    use self::panic_alloc_error as sub_16c973;
    use self::panic_borrow_mut as sub_1726d0;
    use self::panic_capacity_overflow as sub_16c9a0;
    use crate::chat::raw_vec_grow_32 as sub_21b8e0;
    use crate::chat::sub_abb0e0;

    let v4 = *a1 as *mut u64;
    if *((v4 as *const u8).add(16) as *const u64) != 0 {
        sub_1726d0(0x31B7590);
    }
    *v4.add(2) = (-1_i64) as u64;
    if a4 < 0 {
        sub_16c9a0(a1 as usize, a2 as usize, a3 as usize);
    }
    let v6 = *a1.add(1);
    let v10: u64;
    let v11: u64;
    if a4 == 0 {
        v10 = 1;
        v11 = *v4.add(5);
        if v11 == *v4.add(3) {
            let v14 = a2;
            sub_21b8e0(v4.add(3));
            a2 = v14;
        }
    } else {
        let v8 = a2;
        let v9 = malloc(a4 as usize);
        if v9.is_null() {
            sub_16c973(1, a4 as usize);
            let prev = *v4;
            *v4 = prev.wrapping_sub(1);
            if prev == 1 {
                sub_abb0e0(v4);
            }
            return;
        }
        v10 = v9 as u64;
        memcpy(v9, a3, a4 as usize);
        a2 = v8;
        v11 = *v4.add(5);
        if v11 == *v4.add(3) {
            let v14 = a2;
            sub_21b8e0(v4.add(3));
            a2 = v14;
        }
    }
    let v12 = *v4.add(4) as *mut u8;
    let v13 = (32 * v11) as usize;
    *(v12.add(v13) as *mut i64) = a4;
    *(v12.add(v13 + 8) as *mut u64) = v10;
    *(v12.add(v13 + 16) as *mut i64) = a4;
    *(v12.add(v13 + 24) as *mut u64) = v6;
    *v4.add(5) = v11 + 1;
    *v4.add(2) = (*v4.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
}

// evidence=native-exact | addr=0xabbb10 | size=159B | source=crates/kr-hud/src/ui/in_game.rs:566 | panic_locs=1
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abbb10(a1: *const u64, mut a2: *mut u8) {
    use self::panic_borrow_mut as sub_1726d0;
    use crate::chat::raw_vec_grow_32 as sub_21b8e0;
    use crate::chat::sub_abb0e0;

    let mut v3 = *a1 as *mut u64;
    if *v3.add(2) != 0 {
        sub_1726d0(0x31B71E0);
    }
    let v4 = *((a1 as *const u8).add(8) as *const u64);
    *v3.add(2) = (-1_i64) as u64;
    let v5 = *v3.add(5);
    if v5 == *v3.add(3) {
        let v9 = v3;
        let v10 = a2;
        sub_21b8e0(v3.add(3));
        a2 = v10;
        v3 = v9;
    }
    let v6 = *v3.add(4) as *mut u8;
    let v7 = (32 * v5) as usize;
    *(v6.add(v7) as *mut u64) = 0x8000000000000002_u64;
    *(v6.add(v7 + 8) as *mut u64) = v4;
    *v3.add(5) = v5 + 1;
    *v3.add(2) = (*v3.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    let prev = *v3;
    *v3 = prev.wrapping_sub(1);
    if prev == 1 {
        sub_abb0e0(v3);
    }
}

// evidence=native-exact | addr=0xabbbb0 | size=126B | source=crates/kr-hud/src/ui/in_game.rs:566 | panic_locs=1
// attributed_module=kr_hud::ui::in_game | attr_crate=kr-hud | attr_source=crates/kr-hud/src/ui/in_game.rs:566 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abbbb0(a1: *const u64, mut a2: *mut u8) -> u64 {
    use self::panic_borrow_mut as sub_1726d0;
    use crate::chat::raw_vec_grow_32 as sub_21b8e0;

    let v2 = *a1 as *mut u64;
    if *((v2 as *const u8).add(16) as *const u64) != 0 {
        sub_1726d0(0x31B71E0);
    }
    *v2.add(2) = (-1_i64) as u64;
    let v3 = *a1.add(1);
    let v4 = *v2.add(5);
    if v4 == *v2.add(3) {
        let v7 = a2;
        sub_21b8e0(v2.add(3));
        a2 = v7;
    }
    let result = *v2.add(4);
    let v6 = (32 * v4) as usize;
    *((result as *mut u8).add(v6) as *mut u64) = 0x8000000000000002_u64;
    *((result as *mut u8).add(v6 + 8) as *mut u64) = v3;
    *v2.add(5) = v4 + 1;
    *v2.add(2) = (*v2.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
    result
}

// evidence=native-neighbor | addr=0xabbb00 | size=13B | source=crates/kr-hud/src/ui/in_game.rs:? | panic_locs=0
// Note: IDA decompiles the enclosing 0xabba10-0xabbb0d function body for tail chunk 0xabbb00.
#[allow(unused_variables, unused_assignments, unused_mut)]
pub unsafe fn sub_abbb00(a1: *const u64, mut a2: *mut u8, a3: *const u8, a4: i64) {
    use self::copy_bytes as memcpy;
    use self::heap_malloc as malloc;
    use self::panic_alloc_error as sub_16c973;
    use self::panic_borrow_mut as sub_1726d0;
    use self::panic_capacity_overflow as sub_16c9a0;
    use crate::chat::raw_vec_grow_32 as sub_21b8e0;
    use crate::chat::sub_abb0e0;

    let v4 = *a1 as *mut u64;
    if *((v4 as *const u8).add(16) as *const u64) != 0 {
        sub_1726d0(0x31B7590);
    }
    *v4.add(2) = (-1_i64) as u64;
    if a4 < 0 {
        sub_16c9a0(a1 as usize, a2 as usize, a3 as usize);
    }
    let v6 = *a1.add(1);
    let v10: u64;
    let v11: u64;
    if a4 == 0 {
        v10 = 1;
        v11 = *v4.add(5);
        if v11 == *v4.add(3) {
            let v14 = a2;
            sub_21b8e0(v4.add(3));
            a2 = v14;
        }
    } else {
        let v8 = a2;
        let v9 = malloc(a4 as usize);
        if v9.is_null() {
            sub_16c973(1, a4 as usize);
            let prev = *v4;
            *v4 = prev.wrapping_sub(1);
            if prev == 1 {
                sub_abb0e0(v4);
            }
            return;
        }
        v10 = v9 as u64;
        memcpy(v9, a3, a4 as usize);
        a2 = v8;
        v11 = *v4.add(5);
        if v11 == *v4.add(3) {
            let v14 = a2;
            sub_21b8e0(v4.add(3));
            a2 = v14;
        }
    }
    let v12 = *v4.add(4) as *mut u8;
    let v13 = (32 * v11) as usize;
    *(v12.add(v13) as *mut i64) = a4;
    *(v12.add(v13 + 8) as *mut u64) = v10;
    *(v12.add(v13 + 16) as *mut i64) = a4;
    *(v12.add(v13 + 24) as *mut u64) = v6;
    *v4.add(5) = v11 + 1;
    *v4.add(2) = (*v4.add(2)).wrapping_add(1);
    *a2.add(44) = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn alloc_rc_queue(strong: u64, weak: u64) -> *mut u64 {
        let p = malloc(48) as *mut u64;
        *p.add(0) = strong;
        *p.add(1) = weak;
        *p.add(2) = 0;
        *p.add(3) = 0;
        *p.add(4) = 0;
        *p.add(5) = 0;
        p
    }

    #[test]
    fn test_abbc30_abbcc0_abbb10_abbbb0_push_and_drop() {
        unsafe {
            let mut rc = alloc_rc_queue(2, 1);
            let mut ev = [1u8; 64];

            let data = sub_abbcc0(&mut rc, ev.as_mut_ptr());
            assert_ne!(data, 0);
            assert_eq!(ev[44], 0);
            assert_eq!(*rc.add(5), 1);
            assert_eq!(*(data as *const u64), 0x8000000000000000_u64);

            let pair = [rc as u64, 42u64];
            ev[44] = 1;
            let _ = sub_abbbb0(pair.as_ptr(), ev.as_mut_ptr());
            assert_eq!(ev[44], 0);
            assert_eq!(*rc.add(5), 2);
            let e1 = (*rc.add(4) as *const u8).add(32);
            assert_eq!(*(e1 as *const u64), 0x8000000000000002_u64);
            assert_eq!(*(e1.add(8) as *const u64), 42u64);

            // Drop strong 2 -> 1
            sub_abbb10(pair.as_ptr(), ev.as_mut_ptr());
            assert_eq!(*rc, 1);
            assert_eq!(*rc.add(5), 3);

            // Drop strong 1 -> 0 (frees Vec + RcBox)
            sub_abbc30(&mut rc, ev.as_mut_ptr());
        }
    }

    #[test]
    fn test_abb910_abba10_abbb00_push_owned_string_and_drop() {
        unsafe {
            let rc = alloc_rc_queue(1, 1);
            let pair = [rc as u64, 7u64];
            let mut ev = [1u8; 64];
            let msg = b"spawn";

            sub_abba10(pair.as_ptr(), ev.as_mut_ptr(), msg.as_ptr(), msg.len() as i64);
            assert_eq!(ev[44], 0);
            assert_eq!(*rc.add(5), 1);
            let e0 = *rc.add(4) as *const u64;
            assert_eq!(*e0, 5);
            assert_eq!(core::slice::from_raw_parts(*e0.add(1) as *const u8, 5), b"spawn");
            assert_eq!(*e0.add(3), 7);

            sub_abbb00(pair.as_ptr(), ev.as_mut_ptr(), b"".as_ptr(), 0);
            assert_eq!(*rc.add(5), 2);
            let e1 = (*rc.add(4) as *const u64).add(4);
            assert_eq!(*e1, 0);
            assert_eq!(*e1.add(1), 1);

            // Final call decrements strong 1 -> 0 and frees all owned strings + Vec + RcBox
            sub_abb910(pair.as_ptr(), ev.as_mut_ptr(), msg.as_ptr(), msg.len() as i64);
        }
    }
}
