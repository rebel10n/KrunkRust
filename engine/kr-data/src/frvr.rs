// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/frvr.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/frvr_ui.json

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `FrvrUi` (`kr-data::frvr`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct FrvrUi {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa58e10 | size=257B | source=crates/kr-data/src/frvr.rs:35
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a58e10(dest: *mut u8) -> *mut u8 {
    use core::sync::atomic::{AtomicI32, Ordering};
    extern "C" {
        fn memcpy(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, n: usize) -> *mut core::ffi::c_void;
    }
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a2c57 = || {
        ONCE_FLAG.store(0, Ordering::Release);
    };
    let sub_9e14d0 = |out: *mut [u64; 4], src: *const [u64; 17]| {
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
    let sub_a1f340 = |out: *mut [u64; 17], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = u64::MAX;
            (*out)[1] = (*val)[1];
            return;
        }
        (*out)[0] = (*val)[2];
        (*out)[1] = (*val)[3];
    };
    let sub_9e0100 = |val: *mut [u64; 4]| {
        (*val)[0] = 0;
    };
    let sub_172770 = |name: *const u8, name_len: usize, err: *const u64, _fmt: u64, _loc: u64| -> ! {
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("frvr_ui.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a2c57();
    }
    let mut src: [u64; 17] = [0; 17];
    src[0] = EMBEDDED_JSON.as_ptr() as u64;
    src[1] = EMBEDDED_JSON.len() as u64;
    src[4] = EMBEDDED_JSON.as_ptr() as u64;
    src[5] = EMBEDDED_JSON.len() as u64;
    let mut v4: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v4, &src);
    let err_code: u64;
    if (v4[0] as u8) == 0xff {
        err_code = v4[1];
        sub_172770(b"frvr_ui.json".as_ptr(), 12, &err_code, 0, 0);
    }
    let mut v7: [u64; 4] = v4;
    sub_a1f340(&mut src, &v7);
    sub_9e0100(&mut v7);
    if src[0] as i64 == -1 {
        err_code = src[1];
        sub_172770(b"frvr_ui.json".as_ptr(), 12, &err_code, 0, 0);
    }
    memcpy(dest as *mut _, src.as_ptr() as *const _, 0x88);
    dest
}

#[cfg(test)]
mod tests_frvr {
    use super::sub_a58e10;

    #[test]
    fn test_a58e10_copies_frvr_ui_struct() {
        let mut out = [0u8; 0x88];
        unsafe {
            let ret = sub_a58e10(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            let ptr = u64::from_ne_bytes(out[0..8].try_into().unwrap());
            let len = u64::from_ne_bytes(out[8..16].try_into().unwrap());
            assert_ne!(ptr, 0);
            assert_eq!(len, 2);
        }
    }
}
