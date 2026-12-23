// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/maps.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/maps.json

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `MapObject` (`kr-data::maps`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xa12470
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 1 serde fields from 0xa12470
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct MapObject {
    pub r: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `MapPool` (`kr-data::maps`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct MapPool {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `WeightedMapInfo` (`kr-data::maps`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct WeightedMapInfo {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa302d0 | size=255B | source=crates/kr-data/src/maps.rs:6
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a302d0(a1: *mut u8) -> *mut u8 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a0d76 = || {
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
    let sub_a1da90 = |out: *mut [u64; 6], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = u64::MAX;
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
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("maps.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a0d76();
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
        sub_172770(b"maps.json".as_ptr(), 9, &err_code, 0, 0);
    }
    let mut v10: [u64; 4] = v4;
    sub_a1da90(&mut v7, &v10);
    sub_9e0100(&mut v10);
    if v7[0] as i64 == -1 {
        err_code = v7[1];
        sub_172770(b"maps.json".as_ptr(), 9, &err_code, 0, 0);
    }
    core::ptr::write_unaligned(a1.add(16) as *mut u64, v7[2]);
    core::ptr::write_unaligned(a1 as *mut [u64; 2], [v7[0], v7[1]]);
    a1
}

#[cfg(test)]
mod tests_maps {
    use super::sub_a302d0;

    #[test]
    fn test_a302d0_loads_maps_header() {
        let mut out = [0u8; 24];
        unsafe {
            let ret = sub_a302d0(out.as_mut_ptr());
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
