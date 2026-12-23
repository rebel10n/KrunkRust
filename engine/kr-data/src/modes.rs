// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/modes.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/modes.json

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `ModeTable` (`kr-data::modes`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xa217f0
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 2 serde fields from 0xa217f0
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct ModeTable {
    pub names: Unresolved, // serde field name recovered; type unknown
    pub list: Unresolved, // serde field name recovered; type unknown
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa305b0 | size=311B | source=crates/kr-data/src/modes.rs:12
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a305b0(a1: *mut u128) -> *mut u128 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a0dc7 = || {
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
    let sub_a217f0 = |out: *mut [u64; 12], val: *const [u64; 4]| {
        if (*val)[0] as u8 == 0xff {
            (*out)[0] = u64::MAX;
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
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("modes.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a0dc7();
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
        sub_172770(b"modes.json".as_ptr(), 10, &err_code, 0, 0);
    }
    let mut v10: [u64; 4] = v7;
    sub_a217f0(&mut v12, &v10);
    sub_9e0100(&mut v10);
    if v12[0] as i64 == -1 {
        err_code = v12[1];
        sub_172770(b"modes.json".as_ptr(), 10, &err_code, 0, 0);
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

#[cfg(test)]
mod tests_modes {
    use super::sub_a305b0;

    #[test]
    fn test_a305b0_loads_modes_table() {
        let mut out = [0u128; 6];
        unsafe {
            let ret = sub_a305b0(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            assert_ne!(out[0] as u64, 0);
            assert_eq!((out[0] >> 64) as u64, 2);
            assert_eq!(out[1] as u64, 2);
        }
    }
}
