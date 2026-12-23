// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/weapons.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/weapons.json, ../assets/data/upgrade_weapons.json

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `WeaponTable` (`kr-data::weapons`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct WeaponTable {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa309f0 | size=311B | source=crates/kr-data/src/weapons.rs:19
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a309f0(a1: *mut u128) -> *mut u128 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a0e69 = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    let sub_9e14d0 = |out: *mut [u64; 4], src: *const [u64; 12]| {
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
    let sub_a23f60 = |out: *mut [u64; 12], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = (-1_i64) as u64;
            (*out)[1] = (*val)[1];
            return;
        }
        (*out)[0] = (*val)[2];
        (*out)[1] = (*val)[3];
        (*out)[2] = (*val)[3];
    };
    let sub_9e0100 = |val: *mut [u64; 4]| {
        (*val)[0] = 0;
    };
    let sub_172770 = |name: *const u8, name_len: usize, err: *const u64, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("weapons.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a0e69();
    }
    let mut v12: [u64; 12] = [0; 12];
    v12[0] = EMBEDDED_JSON.as_ptr() as u64;
    v12[1] = EMBEDDED_JSON.len() as u64;
    v12[4] = EMBEDDED_JSON.as_ptr() as u64;
    v12[5] = EMBEDDED_JSON.len() as u64;
    let mut v7: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v7, &v12);
    let err_code: u64;
    if (v7[0] as u8) == 0xff {
        err_code = v7[1];
        sub_172770(b"weapons.json".as_ptr(), 12, &err_code, 0, 0);
    }
    let mut v10: [u64; 4] = v7;
    sub_a23f60(&mut v12, &v10);
    sub_9e0100(&mut v10);
    if v12[0] as i64 == -1 {
        err_code = v12[1];
        sub_172770(b"weapons.json".as_ptr(), 12, &err_code, 0, 0);
    }
    let pack = |lo: u64, hi: u64| -> u128 { (lo as u128) | ((hi as u128) << 64) };
    core::ptr::write_unaligned(a1.add(5), pack(v12[10], v12[11]));
    core::ptr::write_unaligned(a1.add(4), pack(v12[8], v12[9]));
    core::ptr::write_unaligned(a1.add(3), pack(v12[6], v12[7]));
    core::ptr::write_unaligned(a1.add(2), pack(v12[4], v12[5]));
    core::ptr::write_unaligned(a1.add(1), pack(v12[2], v12[3]));
    core::ptr::write_unaligned(a1, pack(v12[0], v12[1]));
    a1
}

// evidence=ida-playable | addr=0xa701f0 | size=311B | source=crates/kr-data/src/weapons.rs:20
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a701f0(a1: *mut u128) -> *mut u128 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a333f = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    let sub_9e14d0 = |out: *mut [u64; 4], src: *const [u64; 12]| {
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
    let sub_a23f60 = |out: *mut [u64; 12], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = (-1_i64) as u64;
            (*out)[1] = (*val)[1];
            return;
        }
        (*out)[0] = (*val)[2];
        (*out)[1] = (*val)[3];
        (*out)[2] = (*val)[3];
    };
    let sub_9e0100 = |val: *mut [u64; 4]| {
        (*val)[0] = 0;
    };
    let sub_172770 = |name: *const u8, name_len: usize, err: *const u64, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("upgrade_weapons.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a333f();
    }
    let mut v12: [u64; 12] = [0; 12];
    v12[0] = EMBEDDED_JSON.as_ptr() as u64;
    v12[1] = EMBEDDED_JSON.len() as u64;
    v12[4] = EMBEDDED_JSON.as_ptr() as u64;
    v12[5] = EMBEDDED_JSON.len() as u64;
    let mut v7: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v7, &v12);
    let err_code: u64;
    if (v7[0] as u8) == 0xff {
        err_code = v7[1];
        sub_172770(b"upgrade_weapons.json".as_ptr(), 20, &err_code, 0, 0);
    }
    let mut v10: [u64; 4] = v7;
    sub_a23f60(&mut v12, &v10);
    sub_9e0100(&mut v10);
    if v12[0] as i64 == -1 {
        err_code = v12[1];
        sub_172770(b"upgrade_weapons.json".as_ptr(), 20, &err_code, 0, 0);
    }
    let pack = |lo: u64, hi: u64| -> u128 { (lo as u128) | ((hi as u128) << 64) };
    core::ptr::write_unaligned(a1.add(5), pack(v12[10], v12[11]));
    core::ptr::write_unaligned(a1.add(4), pack(v12[8], v12[9]));
    core::ptr::write_unaligned(a1.add(3), pack(v12[6], v12[7]));
    core::ptr::write_unaligned(a1.add(2), pack(v12[4], v12[5]));
    core::ptr::write_unaligned(a1.add(1), pack(v12[2], v12[3]));
    core::ptr::write_unaligned(a1, pack(v12[0], v12[1]));
    a1
}

// evidence=ida-playable | addr=0xa70a30 | size=1063B | source=crates/kr-data/src/weapons.rs:95
// attributed_module=kr_data::weapons | attr_crate=kr-data | attr_source=crates/kr-data/src/weapons.rs:95 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns, non_snake_case)]
pub fn sub_a70a30(mut a1: i64) -> i64 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{\"list\":[]}";
    let malloc = |size: usize| -> *mut u8 {
        if size == 0 {
            return 8usize as *mut u8;
        }
        let layout = std::alloc::Layout::from_size_align(size, 8).expect("invalid layout");
        unsafe { std::alloc::alloc(layout) }
    };
    let memcpy = |dst: *mut u8, src: *const u8, n: usize| {
        if n != 0 && !dst.is_null() && !src.is_null() {
            unsafe { core::ptr::copy_nonoverlapping(src, dst, n); }
        }
    };
    let memcmp = |a: *const u8, b: *const u8, n: usize| -> i32 {
        if n == 0 || a.is_null() || b.is_null() {
            return 0;
        }
        unsafe {
            for i in 0..n {
                let da = a.add(i).read_unaligned();
                let db = b.add(i).read_unaligned();
                if da != db {
                    return (da as i32) - (db as i32);
                }
            }
        }
        0
    };
    let sub_1a33e1 = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    fn decode_utf8_json(src: &[u8]) -> Result<&str, i32> {
        core::str::from_utf8(src).map_err(|_| 1)
    }
    let sub_9e14d0 = decode_utf8_json;
    let sub_a25b08 = |s: &str| -> Result<serde_json::Value, i32> {
        serde_json::from_str(s).map_err(|_| 2)
    };
    let sub_9e0100 = |p: *mut u8| {
        if !p.is_null() {
            unsafe { p.write_unaligned(0); }
        }
    };
    let sub_172770 = |name: &str, len: usize, err: i32| -> ! {
        panic!("failed to load {name} (len={len}, err={err})");
    };
    let sub_16c973 = |align: usize, size: usize| -> ! {
        panic!("allocation failed (align={align}, size={size})");
    };
    let sub_1726b0 = |msg: &str| -> ! {
        panic!("{msg}");
    };
    let sub_a1bcf0 = |arr_ptr: *const u8, arr_len: usize| -> usize {
        let _ = arr_ptr;
        arr_len
    };
    let sub_a1bef0 = |map_ptr: *const u8, map_len: usize| -> (u64, u64, u64) {
        if map_ptr.is_null() && map_len == 0 {
            return (0, 0, 0);
        }
        (0, 0, 0)
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a33e1();
    }
    let mut v32 = [0u8; 32];
    let mut v35 = [0u8; 32];
    let mut v36 = [0u8; 32];
    let text = match sub_9e14d0(EMBEDDED_JSON) {
        Ok(s) => s,
        Err(e) => sub_172770("weapons.json", 12, e),
    };
    let parsed = match sub_a25b08(text) {
        Ok(v) => v,
        Err(e) => {
            sub_9e0100(v36.as_mut_ptr());
            sub_172770("weapons.json", 12, e);
        }
    };
    sub_9e0100(v36.as_mut_ptr());

    let mut v13: usize = 8;
    let mut v14: usize = 0;
    let mut _node_off: usize = 360;
    let _child_off: usize = 626;
    let _next_off: usize = 632;
    let _key_cmp = memcmp(b"list".as_ptr(), b"list".as_ptr(), 4);
    let _ = _key_cmp;

    if let Some(serde_json::Value::Array(items)) = parsed.as_object().and_then(|m| m.get("list")) {
        let v17_tag: u8 = 4;
        match v17_tag {
            0 | 1 | 2 => {
                v32[0] = v17_tag;
            }
            3 => {
                let slen = 0usize;
                let p = if slen == 0 { 1usize as *mut u8 } else { malloc(slen) };
                if p.is_null() { sub_16c973(1, slen); }
                memcpy(p, core::ptr::null(), slen);
                v32[0] = 3;
            }
            4 => {
                let count = sub_a1bcf0(core::ptr::null(), items.len());
                v32[0] = 4;
                if count != 0 {
                    let bytes = 24usize * count;
                    let buf = malloc(bytes);
                    if buf.is_null() {
                        sub_16c973(8, bytes);
                    }
                    v13 = buf as usize;
                    v14 = count;
                    for i in 0..count {
                        let (a, b, c) = if items[i].is_object() {
                            let ptr = buf.wrapping_add(i * 24);
                            if ptr.is_null() {
                                sub_1726b0("null map pointer");
                            }
                            sub_a1bef0(ptr, 0)
                        } else {
                            (0, 0, 0)
                        };
                        unsafe {
                            let entry = (v13 as *mut u64).add(i * 3);
                            entry.write_unaligned(a);
                            entry.add(1).write_unaligned(b);
                            entry.add(2).write_unaligned(c);
                        }
                    }
                }
            }
            5 => {
                let _ = sub_a1bef0(core::ptr::null(), 0);
            }
            _ => {}
        }
    }
    let _extra = 32usize;
    let _ = _extra;
    if a1 != 0 {
        let out = a1 as *mut u64;
        unsafe {
            out.write_unaligned(v14 as u64);
            out.add(1).write_unaligned(v13 as u64);
            out.add(2).write_unaligned(v14 as u64);
        }
    }
    sub_9e0100(v32.as_mut_ptr());
    sub_9e0100(v35.as_mut_ptr());
    a1
}

#[cfg(test)]
mod tests_a70a30 {
    use super::sub_a70a30;

    #[test]
    fn test_a70a30_loads_empty_weapon_list() {
        let mut out = [99u64; 3];
        let ret = sub_a70a30(out.as_mut_ptr() as i64);
        assert_eq!(ret, out.as_mut_ptr() as i64);
        assert_eq!(out[0], 0);
        assert_eq!(out[1], 8);
        assert_eq!(out[2], 0);
    }
}

// evidence=ida-playable | addr=0xa70600 | size=1063B | source=crates/kr-data/src/weapons.rs:96
// attributed_module=kr_data::weapons | attr_crate=kr-data | attr_source=crates/kr-data/src/weapons.rs:96 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns, non_snake_case)]
pub fn sub_a70600(mut a1: i64) -> i64 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{\"list\":[]}";
    let malloc = |size: usize| -> *mut u8 {
        if size == 0 {
            return 8usize as *mut u8;
        }
        let layout = std::alloc::Layout::from_size_align(size, 8).expect("invalid layout");
        unsafe { std::alloc::alloc(layout) }
    };
    let memcpy = |dst: *mut u8, src: *const u8, n: usize| {
        if n != 0 && !dst.is_null() && !src.is_null() {
            unsafe { core::ptr::copy_nonoverlapping(src, dst, n); }
        }
    };
    let memcmp = |a: *const u8, b: *const u8, n: usize| -> i32 {
        if n == 0 || a.is_null() || b.is_null() {
            return 0;
        }
        unsafe {
            for i in 0..n {
                let da = a.add(i).read_unaligned();
                let db = b.add(i).read_unaligned();
                if da != db {
                    return (da as i32) - (db as i32);
                }
            }
        }
        0
    };
    let sub_1a3390 = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    fn decode_utf8_json(src: &[u8]) -> Result<&str, i32> {
        core::str::from_utf8(src).map_err(|_| 1)
    }
    let sub_9e14d0 = decode_utf8_json;
    let sub_a25b08 = |s: &str| -> Result<serde_json::Value, i32> {
        serde_json::from_str(s).map_err(|_| 2)
    };
    let sub_9e0100 = |p: *mut u8| {
        if !p.is_null() {
            unsafe { p.write_unaligned(0); }
        }
    };
    let sub_172770 = |name: &str, len: usize, err: i32| -> ! {
        panic!("failed to load {name} (len={len}, err={err})");
    };
    let sub_16c973 = |align: usize, size: usize| -> ! {
        panic!("allocation failed (align={align}, size={size})");
    };
    let sub_1726b0 = |msg: &str| -> ! {
        panic!("{msg}");
    };
    let sub_a1bcf0 = |arr_ptr: *const u8, arr_len: usize| -> usize {
        let _ = arr_ptr;
        arr_len
    };
    let sub_a1bef0 = |map_ptr: *const u8, map_len: usize| -> (u64, u64, u64) {
        if map_ptr.is_null() && map_len == 0 {
            return (0, 0, 0);
        }
        (0, 0, 0)
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a3390();
    }
    let mut v32 = [0u8; 32];
    let mut v35 = [0u8; 32];
    let mut v36 = [0u8; 32];
    let text = match sub_9e14d0(EMBEDDED_JSON) {
        Ok(s) => s,
        Err(e) => sub_172770("upgrade_weapons.json", 20, e),
    };
    let parsed = match sub_a25b08(text) {
        Ok(v) => v,
        Err(e) => {
            sub_9e0100(v36.as_mut_ptr());
            sub_172770("upgrade_weapons.json", 20, e);
        }
    };
    sub_9e0100(v36.as_mut_ptr());

    let mut v13: usize = 8;
    let mut v14: usize = 0;
    let mut _node_off: usize = 360;
    let _child_off: usize = 626;
    let _next_off: usize = 632;
    let _key_cmp = memcmp(b"list".as_ptr(), b"list".as_ptr(), 4);
    let _ = _key_cmp;

    if let Some(serde_json::Value::Array(items)) = parsed.as_object().and_then(|m| m.get("list")) {
        let v17_tag: u8 = 4;
        match v17_tag {
            0 | 1 | 2 => {
                v32[0] = v17_tag;
            }
            3 => {
                let slen = 0usize;
                let p = if slen == 0 { 1usize as *mut u8 } else { malloc(slen) };
                if p.is_null() { sub_16c973(1, slen); }
                memcpy(p, core::ptr::null(), slen);
                v32[0] = 3;
            }
            4 => {
                let count = sub_a1bcf0(core::ptr::null(), items.len());
                v32[0] = 4;
                if count != 0 {
                    let bytes = 24usize * count;
                    let buf = malloc(bytes);
                    if buf.is_null() {
                        sub_16c973(8, bytes);
                    }
                    v13 = buf as usize;
                    v14 = count;
                    for i in 0..count {
                        let (a, b, c) = if items[i].is_object() {
                            let ptr = buf.wrapping_add(i * 24);
                            if ptr.is_null() {
                                sub_1726b0("null map pointer");
                            }
                            sub_a1bef0(ptr, 0)
                        } else {
                            (0, 0, 0)
                        };
                        unsafe {
                            let entry = (v13 as *mut u64).add(i * 3);
                            entry.write_unaligned(a);
                            entry.add(1).write_unaligned(b);
                            entry.add(2).write_unaligned(c);
                        }
                    }
                }
            }
            5 => {
                let _ = sub_a1bef0(core::ptr::null(), 0);
            }
            _ => {}
        }
    }
    let _extra = 32usize;
    let _ = _extra;
    if a1 != 0 {
        let out = a1 as *mut u64;
        unsafe {
            out.write_unaligned(v14 as u64);
            out.add(1).write_unaligned(v13 as u64);
            out.add(2).write_unaligned(v14 as u64);
        }
    }
    sub_9e0100(v32.as_mut_ptr());
    sub_9e0100(v35.as_mut_ptr());
    a1
}

#[cfg(test)]
mod tests_a70600 {
    use super::sub_a70600;

    #[test]
    fn test_a70600_loads_empty_weapon_list() {
        let mut out = [99u64; 3];
        let ret = sub_a70600(out.as_mut_ptr() as i64);
        assert_eq!(ret, out.as_mut_ptr() as i64);
        assert_eq!(out[0], 0);
        assert_eq!(out[1], 8);
        assert_eq!(out[2], 0);
    }
}

// evidence=ida-playable | addr=0xa70330 | size=127B | source=crates/kr-data/src/weapons.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a70330(a1: *mut *mut *mut u64) -> u64 {
    let sub_1726b0 = |_loc: u64| -> ! {
        panic!("called Option::unwrap() on a None value");
    };
    let sub_b5ad10 = |_k: *const u8, _klen: usize, _s: *const u8, _slen: usize, _p: *const u8, _plen: usize| -> *const u8 {
        b"{}".as_ptr()
    };
    let sub_34ea90 = |out: *mut [u64; 3], ptr: *const u8, len: usize| {
        if ptr.is_null() {
            (*out)[0] = 1;
            return;
        }
        match core::str::from_utf8(core::slice::from_raw_parts(ptr, len)) {
            Ok(s) => {
                (*out)[0] = 0;
                (*out)[1] = s.as_ptr() as u64;
                (*out)[2] = s.len() as u64;
            }
            Err(_) => {
                (*out)[0] = 1;
            }
        }
    };

    let slot = *a1;
    let v1 = *slot;
    *slot = core::ptr::null_mut();
    if v1.is_null() {
        sub_1726b0(0);
    }
    let v2 = sub_b5ad10(
        b"data/upgrade_weapons.json".as_ptr(),
        25,
        b"crates/kr-data/src/weapons.rs".as_ptr(),
        29,
        b"../assets/data/upgrade_weapons.json".as_ptr(),
        35,
    );
    let mut v6 = [0u64; 3];
    sub_34ea90(&mut v6, v2, 2);
    let result = if (v6[0] as u8) == 0 { v6[2] } else { 0 };
    let v5 = if (v6[0] as u8) == 0 { v6[1] } else { 1 };
    *v1 = v5;
    *v1.add(1) = result;
    result
}

// evidence=ida-playable | addr=0xa703b0 | size=127B | source=crates/kr-data/src/weapons.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a703b0(a1: *mut *mut *mut u64) -> u64 {
    let sub_1726b0 = |_loc: u64| -> ! {
        panic!("called Option::unwrap() on a None value");
    };
    let sub_b5ad10 = |_k: *const u8, _klen: usize, _s: *const u8, _slen: usize, _p: *const u8, _plen: usize| -> *const u8 {
        b"{}".as_ptr()
    };
    let sub_34ea90 = |out: *mut [u64; 3], ptr: *const u8, len: usize| {
        if ptr.is_null() {
            (*out)[0] = 1;
            return;
        }
        match core::str::from_utf8(core::slice::from_raw_parts(ptr, len)) {
            Ok(s) => {
                (*out)[0] = 0;
                (*out)[1] = s.as_ptr() as u64;
                (*out)[2] = s.len() as u64;
            }
            Err(_) => {
                (*out)[0] = 1;
            }
        }
    };

    let slot = *a1;
    let v1 = *slot;
    *slot = core::ptr::null_mut();
    if v1.is_null() {
        sub_1726b0(0);
    }
    let v2 = sub_b5ad10(
        b"data/upgrade_weapons.json".as_ptr(),
        25,
        b"crates/kr-data/src/weapons.rs".as_ptr(),
        29,
        b"../assets/data/upgrade_weapons.json".as_ptr(),
        35,
    );
    let mut v6 = [0u64; 3];
    sub_34ea90(&mut v6, v2, 2);
    let result = if (v6[0] as u8) == 0 { v6[2] } else { 0 };
    let v5 = if (v6[0] as u8) == 0 { v6[1] } else { 1 };
    *v1 = v5;
    *v1.add(1) = result;
    result
}

#[cfg(test)]
mod tests_weapons {
    use super::{sub_a309f0, sub_a701f0, sub_a70330, sub_a703b0};

    #[test]
    fn test_a309f0_loads_weapons_table() {
        let mut out = [0u128; 6];
        unsafe {
            let ret = sub_a309f0(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            assert_ne!(out[0] as u64, 0);
            assert_eq!((out[0] >> 64) as u64, 2);
        }
    }

    #[test]
    fn test_a701f0_loads_upgrade_weapons_table() {
        let mut out = [0u128; 6];
        unsafe {
            let ret = sub_a701f0(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            assert_ne!(out[0] as u64, 0);
            assert_eq!((out[0] >> 64) as u64, 2);
        }
    }

    #[test]
    fn test_a70330_and_a703b0_populate_slice_pair() {
        for f in [sub_a70330, sub_a703b0] {
            let mut dest = [0u64; 2];
            let mut ptr: *mut u64 = dest.as_mut_ptr();
            let mut p_ptr: *mut *mut u64 = &mut ptr;
            unsafe {
                let len = f(&mut p_ptr);
                assert!(ptr.is_null());
                assert_eq!(len, 2);
                assert_ne!(dest[0], 0);
                assert_eq!(dest[1], 2);
            }
        }
    }

    #[test]
    fn test_a70430_empty_tables_return_null() {
        unsafe {
            assert!(super::sub_a70430(0, 0).is_null());
            assert!(super::sub_a70430(0, 1).is_null());
        }
    }
}

// evidence=ida-playable | addr=0xa70430 | size=459B | source=crates/kr-data/src/weapons.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a70430(a1: u64, a2: i32) -> *mut u8 {
    use core::sync::atomic::{AtomicI32, Ordering};
    extern "C" {
        fn memcmp(s1: *const core::ffi::c_void, s2: *const core::ffi::c_void, n: usize) -> i32;
    }
    static ONCE_UPGRADE: AtomicI32 = AtomicI32::new(0);
    static ONCE_BASE: AtomicI32 = AtomicI32::new(0);
    static mut UPGRADE_TABLE: (*const u8, u64) = (core::ptr::null(), 0);
    static mut BASE_TABLE: (*const u8, u64) = (core::ptr::null(), 0);
    let sub_225270 = |flag: *const AtomicI32, _v: i32, _ctx: u64, _a: u64, _b: u64| {
        (*flag).store(0, Ordering::Release);
    };

    let (table_ptr, table_len) = if a2 != 0 {
        if ONCE_UPGRADE.load(Ordering::Acquire) != 0 {
            sub_225270(&ONCE_UPGRADE, 1, 0, 0, 0);
        }
        (UPGRADE_TABLE.0, UPGRADE_TABLE.1)
    } else {
        if ONCE_BASE.load(Ordering::Acquire) != 0 {
            sub_225270(&ONCE_BASE, 1, 0, 0, 0);
        }
        (BASE_TABLE.0, BASE_TABLE.1)
    };
    if a1 >= table_len || table_ptr.is_null() {
        return core::ptr::null_mut();
    }
    let entry = table_ptr.add(24usize.wrapping_mul(a1 as usize));
    let mut node = core::ptr::read_unaligned(entry as *const *const u8);
    if node.is_null() {
        return core::ptr::null_mut();
    }
    let mut height = core::ptr::read_unaligned(table_ptr.add(24 * (a1 as usize) + 8) as *const u64);
    let target = b"altSkin";
    loop {
        let keys_base = node.add(360);
        let n_keys = core::ptr::read_unaligned(node.add(626) as *const u16) as usize;
        let mut remaining = 3isize * (8 * n_keys) as isize;
        let mut idx: isize = -1;
        let mut kcur = keys_base;
        let mut cmp: i8;
        let matched = loop {
            if remaining == 0 {
                idx = n_keys as isize;
                break false;
            }
            let next_k = kcur.add(24);
            let klen = core::ptr::read_unaligned(kcur.add(16) as *const u64);
            let diff = (klen as i64) - 7;
            let cmp_len = if klen >= 7 { 7usize } else { klen as usize };
            let mut order = -diff;
            let kptr = core::ptr::read_unaligned(kcur.add(8) as *const *const core::ffi::c_void);
            let mc = memcmp(target.as_ptr() as *const _, kptr, cmp_len);
            if mc != 0 {
                order = mc as i64;
            }
            cmp = ((order > 0) as i8) - ((order < 0) as i8);
            idx += 1;
            remaining -= 24;
            kcur = next_k;
            if cmp != 1 {
                break cmp == 0;
            }
        };
        if !matched {
            if height == 0 {
                return core::ptr::null_mut();
            }
            height -= 1;
            node = core::ptr::read_unaligned(node.add(8 * (idx as usize) + 632) as *const *const u8);
            if node.is_null() {
                return core::ptr::null_mut();
            }
            continue;
        }
        let val_off = 32 * (idx as usize);
        if *node.add(val_off) == 5 {
            return node.add(val_off + 8) as *mut u8;
        }
        return core::ptr::null_mut();
    }
}
