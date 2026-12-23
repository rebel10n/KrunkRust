// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/classes.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/classes.json

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `ClassMeta` (`kr-data::classes`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xa1f340
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 4 serde fields from 0xa1f340
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct ClassMeta {
    pub map_id: Unresolved, // serde field name recovered; type unknown
    pub maxNameLength: Unresolved, // serde field name recovered; type unknown
    pub description: Unresolved, // serde field name recovered; type unknown
    pub rarity: Unresolved, // serde field name recovered; type unknown
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa307f0 | size=255B | source=crates/kr-data/src/classes.rs:4
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a307f0(a1: *mut u8) -> *mut u8 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a0e18 = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    let sub_9e14d0 = |out: *mut [u64; 4], src: *const [u64; 6]| {
        let ptr = (*src)[0] as *const u8;
        let len = (*src)[1] as usize;
        if ptr.is_null() {
            (*out)[0] = 0xff;
            (*out)[1] = 1;
            return;
        }
        let slice = core::slice::from_raw_parts(ptr, len);
        match core::str::from_utf8(slice) {
            Ok(_) => {
                (*out)[0] = 4;
                (*out)[1] = 0;
                (*out)[2] = ptr as u64;
                (*out)[3] = len as u64;
            }
            Err(_) => {
                (*out)[0] = 0xff;
                (*out)[1] = 2;
            }
        }
    };
    let sub_a1b020 = |out: *mut [u64; 6], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = (-1_i64) as u64;
            (*out)[1] = (*val)[1];
            return;
        }
        (*out)[0] = (*val)[2];
        (*out)[1] = (*val)[3];
        (*out)[2] = (*val)[3];
        (*out)[3] = 0;
        (*out)[4] = 0;
        (*out)[5] = 0;
    };
    let sub_9e0100 = |val: *mut [u64; 4]| {
        (*val)[0] = 0;
    };
    let sub_172770 = |name: *const u8, name_len: usize, err: *const u64, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("classes.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a0e18();
    }
    let mut v7: [u64; 6] = [
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
        0,
        0,
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
    ];
    let mut v4: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v4, &v7);
    let err_code: u64;
    if (v4[0] as u8) == 0xff {
        err_code = v4[1];
        sub_172770(b"classes.json".as_ptr(), 12, &err_code, 0, 0);
    }
    let mut v10: [u64; 4] = v4;
    sub_a1b020(&mut v7, &v10);
    sub_9e0100(&mut v10);
    if v7[0] as i64 == -1 {
        err_code = v7[1];
        sub_172770(b"classes.json".as_ptr(), 12, &err_code, 0, 0);
    }
    core::ptr::write_unaligned(a1.add(16) as *mut u64, v7[2]);
    core::ptr::write_unaligned(a1 as *mut [u64; 2], [v7[0], v7[1]]);
    a1
}

#[cfg(test)]
mod tests_classes {
    use super::sub_a307f0;

    #[test]
    fn test_a307f0_loads_classes_header() {
        let mut out = [0u8; 24];
        unsafe {
            let ret = sub_a307f0(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            let ptr = u64::from_ne_bytes(out[0..8].try_into().unwrap());
            let len = u64::from_ne_bytes(out[8..16].try_into().unwrap());
            let cap = u64::from_ne_bytes(out[16..24].try_into().unwrap());
            assert_ne!(ptr, 0);
            assert_eq!(len, 2);
            assert_eq!(cap, 2);
        }
    }
}

// evidence=ida-playable | addr=0xa6fd90 | size=486B | source=crates/kr-data/src/classes.rs:30
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a6fd90(a1: *mut u64) -> *mut u64 {
    use core::sync::atomic::{AtomicI32, Ordering};
    extern "C" {
        fn malloc(size: usize) -> *mut core::ffi::c_void;
    }
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"[]";

    let sub_1a329d = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    let sub_9e14d0 = |out: *mut [u64; 4], src: *const [u64; 6]| {
        let ptr = (*src)[0] as *const u8;
        let len = (*src)[1] as usize;
        if ptr.is_null() {
            (*out)[0] = (-1_i64) as u64;
            (*out)[1] = 1;
            return;
        }
        let slice = core::slice::from_raw_parts(ptr, len);
        match core::str::from_utf8(slice) {
            Ok(_) => {
                // Empty JSON array tag 4, ptr 0, len 0
                (*out)[0] = 4;
                (*out)[1] = 0;
                (*out)[2] = 0;
                (*out)[3] = 0;
            }
            Err(_) => {
                (*out)[0] = (-1_i64) as u64;
                (*out)[1] = 2;
            }
        }
    };
    let sub_a25b08 = |out: *mut [u64; 4], val: *const [u64; 4]| {
        *out = *val;
    };
    let sub_9e0100 = |val: *mut [u64; 4]| {
        (*val)[0] = 0;
    };
    let sub_172770 = |name: *const u8, name_len: usize, err: *const u64, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("classes.json");
        panic!("failed to load {} (err={})", s, *err);
    };
    let sub_1726b0 = |_loc: u64| -> ! {
        panic!("called Option::unwrap() on a None value");
    };
    let sub_a1bef0 = |out: *mut [u64; 4], sptr: u64, slen: u64| {
        (*out)[0] = 1;
        (*out)[1] = sptr;
        (*out)[2] = slen;
        (*out)[3] = 0;
    };
    let sub_16c973 = |align: usize, size: usize| -> ! {
        panic!("allocation failed (align={}, size={})", align, size);
    };
    let sub_a6ff80 = |_v: u64| -> *mut u64 {
        panic!("allocation failed");
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a329d();
    }
    let mut v15: [u64; 6] = [
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
        0,
        0,
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
    ];
    let mut v14: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v14, &v15);
    let failed = (v14[0] as i8) == -1 || {
        let mut v17 = v14;
        sub_a25b08(&mut v14, &v17);
        sub_9e0100(&mut v17);
        (v14[0] as i8) == -1
    };
    if failed {
        v15[0] = v14[1];
        sub_172770(b"classes.json".as_ptr(), 12, v15.as_ptr(), 0, 0);
    }
    let mut v15_val: [u64; 4] = v14;
    let mut v2: u64 = 8;
    let v3: u64;
    if (v15_val[0] as u8) != 4 || v15_val[3] == 0 {
        v3 = 0;
    } else {
        v3 = v15_val[3];
        let v4 = v15_val[2] as *const u8;
        let v5 = malloc(24 * (v3 as usize)) as *mut u8;
        if v5.is_null() {
            sub_16c973(8, 24 * (v3 as usize));
            return sub_a6ff80(0);
        }
        v2 = v5 as u64;
        let mut v6 = v5.add(8) as *mut u128;
        let mut v7 = v4.add(24) as *const u64;
        let mut v8: u64 = 0;
        while v3 != v8 {
            let mut v10: u128 = 0;
            let v9: u64;
            if *((v7 as *const u8).sub(24)) == 5 && *v7 != 0 {
                let v11 = *v7.sub(2);
                if v11 == 0 {
                    sub_1726b0(0);
                }
                sub_a1bef0(&mut v14, v11, *v7.sub(1));
                v9 = v14[0];
                v10 = (v14[1] as u128) | ((v14[2] as u128) << 64);
            } else {
                v9 = 0;
            }
            core::ptr::write_unaligned((v6 as *mut u64).sub(1), v9);
            core::ptr::write_unaligned(v6, v10);
            v8 += 1;
            v6 = (v6 as *mut u8).add(24) as *mut u128;
            v7 = v7.add(4);
        }
    }
    *a1 = v3;
    *a1.add(1) = v2;
    *a1.add(2) = v3;
    sub_9e0100(&mut v15_val);
    a1
}

#[cfg(test)]
mod tests_classes_vec {
    use super::sub_a6fd90;

    #[test]
    fn test_a6fd90_returns_empty_vec_header() {
        let mut out = [0u64; 3];
        unsafe {
            let ret = sub_a6fd90(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            assert_eq!(out[0], 0);
            assert_eq!(out[1], 8);
            assert_eq!(out[2], 0);
        }
    }
}
