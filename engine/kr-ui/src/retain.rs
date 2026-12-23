// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-ui/src/retain.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=native-exact | addr=0x10f1170 | size=3574B | source=crates/kr-ui/src/retain.rs:85 | panic_locs=8
// attributed_module=kr_ui::retain | attr_crate=kr-ui | attr_source=crates/kr-ui/src/retain.rs:85 | confidence=high
pub fn sub_10f1170() {
    todo!()
}

// evidence=native-exact | addr=0x10efae0 | size=4259B | source=crates/kr-ui/src/retain.rs:163 | panic_locs=2
// attributed_module=kr_ui::retain | attr_crate=kr-ui | attr_source=crates/kr-ui/src/retain.rs:163 | confidence=high
pub fn sub_10efae0() {
    todo!()
}

// evidence=native-exact | addr=0x10e78a0 | size=3515B | source=crates/kr-ui/src/retain.rs:1857 | panic_locs=6
// attributed_module=kr_ui::retain | attr_crate=kr-ui | attr_source=crates/kr-ui/src/retain.rs:131 | confidence=high
pub fn sub_10e78a0() {
    todo!()
}

// Genuine RawVec::grow_amortized helper matching Rust alloc layout [cap, ptr, len].
unsafe fn grow_raw_vec_inner(
    vec: *mut u64,
    len: usize,
    additional: usize,
    align: usize,
    elem_size: usize,
) {
    use std::alloc::{alloc, handle_alloc_error, realloc, Layout};
    let old_cap = *vec as usize;
    let required = len.checked_add(additional).expect("capacity overflow");
    let min_cap = if elem_size == 1 {
        8
    } else if elem_size <= 1024 {
        4
    } else {
        1
    };
    let new_cap = old_cap.saturating_mul(2).max(required).max(min_cap);
    let new_size = new_cap.checked_mul(elem_size).expect("capacity overflow");
    let new_layout = Layout::from_size_align(new_size, align).expect("capacity overflow");
    let new_ptr = if old_cap == 0 {
        alloc(new_layout)
    } else {
        let old_size = old_cap.checked_mul(elem_size).expect("capacity overflow");
        let old_layout = Layout::from_size_align(old_size, align).expect("capacity overflow");
        let old_ptr = *vec.add(1) as usize as *mut u8;
        realloc(old_ptr, old_layout, new_size)
    };
    if new_ptr.is_null() {
        handle_alloc_error(new_layout);
    }
    *vec = new_cap as u64;
    *vec.add(1) = new_ptr as usize as u64;
}

// evidence=ida-hexrays | addr=0x10f0b90 | size=119B | source=crates/kr-ui/src/retain.rs:?
pub unsafe fn sub_10f0b90(a1: *mut u64, a2: *const u8, a3: u64) -> *mut u8 {
    extern "C" {
        fn memcpy(
            dest: *mut core::ffi::c_void,
            src: *const core::ffi::c_void,
            n: usize,
        ) -> *mut core::ffi::c_void;
    }
    #[allow(non_snake_case)]
    let sub_1dc630 = |vec: *mut u64, len: u64, add: u64, align: usize, size: usize| {
        grow_raw_vec_inner(vec, len as usize, add as usize, align, size);
    };
    let mut v5: u64 = *a1.add(2);
    let avail: u64 = (*a1).wrapping_sub(v5);
    let result: *mut u8;
    if a3 > avail {
        let v7 = a2;
        sub_1dc630(a1, *a1.add(2), a3, 16, 80);
        v5 = *a1.add(2);
        let dst = (*a1.add(1) as usize as *mut u8).add(80 * v5 as usize);
        result = memcpy(
            dst as *mut core::ffi::c_void,
            v7 as *const core::ffi::c_void,
            (80 * a3) as usize,
        ) as *mut u8;
    } else if a3 == 0 {
        result = avail as usize as *mut u8;
    } else {
        let dst = (*a1.add(1) as usize as *mut u8).add(80 * v5 as usize);
        result = memcpy(
            dst as *mut core::ffi::c_void,
            a2 as *const core::ffi::c_void,
            (80 * a3) as usize,
        ) as *mut u8;
    }
    *a1.add(2) = a3.wrapping_add(v5);
    result
}

// evidence=ida-hexrays | addr=0x10f0c10 | size=114B | source=crates/kr-ui/src/retain.rs:?
pub unsafe fn sub_10f0c10(a1: *mut u64, a2: *const u8, a3: u64) -> *mut u8 {
    extern "C" {
        fn memcpy(
            dest: *mut core::ffi::c_void,
            src: *const core::ffi::c_void,
            n: usize,
        ) -> *mut core::ffi::c_void;
    }
    #[allow(non_snake_case)]
    let sub_1dc630 = |vec: *mut u64, len: u64, add: u64, align: usize, size: usize| {
        grow_raw_vec_inner(vec, len as usize, add as usize, align, size);
    };
    let mut v5: u64 = *a1.add(2);
    let avail: u64 = (*a1).wrapping_sub(v5);
    let result: *mut u8;
    if a3 > avail {
        let v7 = a2;
        sub_1dc630(a1, *a1.add(2), a3, 16, 64);
        v5 = *a1.add(2);
        let dst = (*a1.add(1) as usize as *mut u8).add((v5 << 6) as usize);
        result = memcpy(
            dst as *mut core::ffi::c_void,
            v7 as *const core::ffi::c_void,
            (a3 << 6) as usize,
        ) as *mut u8;
    } else if a3 == 0 {
        result = avail as usize as *mut u8;
    } else {
        let dst = (*a1.add(1) as usize as *mut u8).add((v5 << 6) as usize);
        result = memcpy(
            dst as *mut core::ffi::c_void,
            a2 as *const core::ffi::c_void,
            (a3 << 6) as usize,
        ) as *mut u8;
    }
    *a1.add(2) = a3.wrapping_add(v5);
    result
}

// evidence=native-neighbor | addr=0x10f0c90 | size=560B | source=crates/kr-ui/src/retain.rs:? | panic_locs=0
pub fn sub_10f0c90() {
    todo!()
}

// evidence=native-neighbor | addr=0x10f0ec0 | size=542B | source=crates/kr-ui/src/retain.rs:? | panic_locs=0
pub fn sub_10f0ec0() {
    todo!()
}

// evidence=native-neighbor | addr=0x10f10e0 | size=134B | source=crates/kr-ui/src/retain.rs:? | panic_locs=0
pub fn sub_10f10e0() {
    todo!()
}

#[cfg(test)]
mod retain_lifted_tests {
    use super::*;

    #[test]
    fn test_10f0b90_and_10f0c10_grow_and_append() {
        use std::alloc::{dealloc, Layout};
        let mut v80 = [0_u64; 3];
        let src80: Vec<u8> = (0_u8..160).collect();
        unsafe {
            // Zero-length append is a no-op
            sub_10f0b90(v80.as_mut_ptr(), src80.as_ptr(), 0);
            assert_eq!(v80[2], 0);
            // Grow and copy 2 x 80-byte elements
            sub_10f0b90(v80.as_mut_ptr(), src80.as_ptr(), 2);
            assert!(v80[0] >= 2);
            assert_eq!(v80[2], 2);
            let out = core::slice::from_raw_parts(v80[1] as usize as *const u8, 160);
            assert_eq!(out, &src80[..]);
            dealloc(
                v80[1] as usize as *mut u8,
                Layout::from_size_align(v80[0] as usize * 80, 16).unwrap(),
            );
        }

        let mut v64 = [0_u64; 3];
        let src64: Vec<u8> = (0_u8..192).collect();
        unsafe {
            sub_10f0c10(v64.as_mut_ptr(), src64.as_ptr(), 1);
            sub_10f0c10(v64.as_mut_ptr(), src64.as_ptr().add(64), 2);
            assert!(v64[0] >= 3);
            assert_eq!(v64[2], 3);
            let out = core::slice::from_raw_parts(v64[1] as usize as *const u8, 192);
            assert_eq!(out, &src64[..]);
            dealloc(
                v64[1] as usize as *mut u8,
                Layout::from_size_align(v64[0] as usize * 64, 16).unwrap(),
            );
        }
    }
}
