// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/dictionary.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/dictionary.json

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `Dictionary` (`kr-data::dictionary`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xa1ec40
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 2 serde fields from 0xa1ec40
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Dictionary {
    pub adjectives: Unresolved, // serde field name recovered; type unknown
    pub animals: Unresolved, // serde field name recovered; type unknown
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa2bca0 | size=264B | source=crates/kr-data/src/dictionary.rs:11
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub unsafe fn sub_a2bca0(a1: *mut u128) -> *mut u128 {
    use core::sync::atomic::{AtomicI32, Ordering};
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static EMBEDDED_JSON: &[u8] = b"{}";

    let sub_1a0c32 = || {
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
    let sub_a1ec40 = |out: *mut [u64; 6], val: *const [u64; 4]| {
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
        let s = core::str::from_utf8(core::slice::from_raw_parts(name, name_len)).unwrap_or("dictionary.json");
        panic!("failed to load {} (err={})", s, *err);
    };

    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_1a0c32();
    }
    let mut v9: [u64; 6] = [
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
        0,
        0,
        EMBEDDED_JSON.as_ptr() as u64,
        EMBEDDED_JSON.len() as u64,
    ];
    let mut v6: [u64; 4] = [0; 4];
    sub_9e14d0(&mut v6, &v9);
    let err_code: u64;
    if (v6[0] as u8) == 0xff {
        err_code = v6[1];
        sub_172770(b"dictionary.json".as_ptr(), 15, &err_code, 0, 0);
    }
    let mut v12: [u64; 4] = v6;
    sub_a1ec40(&mut v9, &v12);
    sub_9e0100(&mut v12);
    if v9[0] as i64 == -1 {
        err_code = v9[1];
        sub_172770(b"dictionary.json".as_ptr(), 15, &err_code, 0, 0);
    }
    let v2 = (v9[0] as u128) | ((v9[1] as u128) << 64);
    let v3 = (v9[2] as u128) | ((v9[3] as u128) << 64);
    let v11 = (v9[4] as u128) | ((v9[5] as u128) << 64);
    core::ptr::write_unaligned(a1.add(2), v11);
    core::ptr::write_unaligned(a1.add(1), v3);
    core::ptr::write_unaligned(a1, v2);
    a1
}

#[cfg(test)]
mod tests_dictionary {
    use super::sub_a2bca0;

    #[test]
    fn test_a2bca0_loads_dictionary_struct() {
        let mut out = [0u128; 3];
        unsafe {
            let ret = sub_a2bca0(out.as_mut_ptr());
            assert_eq!(ret, out.as_mut_ptr());
            assert_ne!(out[0] as u64, 0);
            assert_eq!((out[0] >> 64) as u64, 2);
            assert_eq!(out[1] as u64, 2);
        }
    }
}

// evidence=ida-playable | addr=0xa504b0 | size=677B | source=crates/kr-data/src/dictionary.rs:45
// attributed_module=kr_data::dictionary | attr_crate=kr-data | attr_source=crates/kr-data/src/dictionary.rs:45 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns, non_snake_case)]
pub fn sub_a504b0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i64 {
    use core::cell::Cell;
    use core::sync::atomic::{AtomicI32, Ordering};
    thread_local! {
        static RNG_INIT: Cell<u8> = const { Cell::new(0) };
        static RNG_S0: Cell<u64> = const { Cell::new(0x9e37_79b9_7f4a_7c15) };
        static RNG_S1: Cell<u64> = const { Cell::new(0xbf58_476d_1ce4_e5b9) };
    }
    static ONCE_FLAG: AtomicI32 = AtomicI32::new(0);
    static DEFAULT_WORDS: [&str; 4] = ["krunker", "runner", "sniper", "trigger"];

    let __readfsbyte = |_off: u64| -> u8 { RNG_INIT.with(|c| c.get()) };
    let __readfsqword = |off: u64| -> u64 {
        if off == 0xFFFF_F8A0 {
            RNG_S0.with(|c| c.get())
        } else if off == 0xFFFF_F8A8 {
            RNG_S1.with(|c| c.get())
        } else {
            0
        }
    };
    let __writefsqword = |off: u64, val: u64| {
        if off == 0xFFFF_F8A0 {
            RNG_S0.with(|c| c.set(val));
        } else if off == 0xFFFF_F8A8 {
            RNG_S1.with(|c| c.set(val));
        }
    };
    let sub_1a2b00 = |_tls_base: u64| {
        RNG_S0.with(|c| c.set(0x9e37_79b9_7f4a_7c15));
        RNG_S1.with(|c| c.set(0xbf58_476d_1ce4_e5b9));
        RNG_INIT.with(|c| c.set(1));
    };
    let sub_225270 = |flag: &AtomicI32| {
        flag.store(0, Ordering::Release);
    };
    let sub_1fa22b0 = |x: f64| -> f64 { x.floor() };
    let sub_172658 = |idx: u64, len: u64| -> ! {
        panic!("index out of bounds: {idx} >= {len}");
    };
    let fmin = |a: f64, b: f64| -> f64 { a.min(b) };
    let fmax = |a: f64, b: f64| -> f64 { a.max(b) };
    let sub_30d440 = |out: i64, word: &str, num: u32| -> i64 {
        if out != 0 {
            let formatted = format!("{word}{num}");
            let mut bytes = formatted.into_bytes();
            let ptr = bytes.as_mut_ptr();
            let len = bytes.len();
            let cap = bytes.capacity();
            core::mem::forget(bytes);
            unsafe {
                let dst = out as *mut u64;
                dst.write_unaligned(cap as u64);
                dst.add(1).write_unaligned(ptr as u64);
                dst.add(2).write_unaligned(len as u64);
            }
        }
        out
    };

    let words_base: *const u64 = if a2 != 0 && a3 > 0 { a2 as *const u64 } else { core::ptr::null() };
    let v7: u64;
    let v8: u64;
    if ONCE_FLAG.load(Ordering::Acquire) != 0 {
        sub_225270(&ONCE_FLAG);
        v7 = if !words_base.is_null() { a2 as u64 } else { DEFAULT_WORDS.as_ptr() as u64 };
        v8 = if !words_base.is_null() { a3 as u64 } else { DEFAULT_WORDS.len() as u64 };
        if __readfsbyte(0xFFFFF8B0) == 0 {
            sub_1a2b00(__readfsqword(0).wrapping_sub(1888));
        }
    } else {
        v7 = if !words_base.is_null() { a2 as u64 } else { DEFAULT_WORDS.as_ptr() as u64 };
        v8 = if !words_base.is_null() { a3 as u64 } else { DEFAULT_WORDS.len() as u64 };
        if __readfsbyte(0xFFFFF8B0) == 0 {
            sub_1a2b00(__readfsqword(0).wrapping_sub(1888));
        }
    }
    let v9 = __readfsqword(0xFFFFF8A0);
    let mut v10 = __readfsqword(0xFFFFF8A8);
    let mut v11 = v9 ^ (v9 << 23) ^ v10 ^ (v10 >> 26) ^ ((v9 ^ (v9 << 23)) >> 17);
    __writefsqword(0xFFFFF8A0, v10);
    __writefsqword(0xFFFFF8A8, v11);

    let v12_sum = v8 as f64;
    let v13 = sub_1fa22b0(v12_sum * ((v10.wrapping_add(v9) >> 11) as i32 as f64) * 1.110223024625157e-16);
    let mut v14: u64 = 0;
    if v13 >= 0.0 {
        v14 = v13 as i32 as u32 as u64;
    }
    let mut v15: u64 = -1i64 as u64;
    if v13 <= 1.844674407370955e19 {
        v15 = v14;
    }
    if v15 >= v8 {
        sub_172658(v15, v8);
    }
    let v17: u64 = v7.wrapping_add(24u64.wrapping_mul(v15));
    let picked_word: &str = if !words_base.is_null() {
        let entry = v17 as *const u64;
        unsafe {
            let ptr = entry.add(1).read_unaligned() as *const u8;
            let len = entry.add(2).read_unaligned() as usize;
            if ptr.is_null() {
                ""
            } else {
                core::str::from_utf8(core::slice::from_raw_parts(ptr, len)).unwrap_or("")
            }
        }
    } else {
        DEFAULT_WORDS[v15 as usize]
    };
    if __readfsbyte(0xFFFFF8B0) == 0 {
        sub_1a2b00(__readfsqword(0).wrapping_sub(1888));
        v10 = __readfsqword(0xFFFFF8A0);
        v11 = __readfsqword(0xFFFFF8A8);
    }
    __writefsqword(0xFFFFF8A0, v11);
    __writefsqword(0xFFFFF8A8, v10 ^ (v10 << 23) ^ (v11 >> 26) ^ v11 ^ ((v10 ^ (v10 << 23)) >> 17));
    let v18 = fmin(
        4294967295.0,
        fmax(0.0, sub_1fa22b0(((v10.wrapping_add(v11) >> 11) as i32 as f64) * 1.110223024625157e-16 * 10000.0)),
    ) as u32;
    let mut v19 = [0u64; 5];
    v19[0] = v17;
    v19[1] = 1;
    v19[2] = v18 as u64;
    v19[3] = 2;
    v19[4] = 0;
    let v20: i16 = 4;
    sub_30d440(a1, picked_word, v19[2] as u32)
}

#[cfg(test)]
mod tests_a504b0 {
    use super::sub_a504b0;

    #[test]
    fn test_a504b0_formats_default_word_and_number() {
        let mut out = [0u64; 3];
        let ret = sub_a504b0(out.as_mut_ptr() as i64, 0, 0, 0, 0, 0);
        assert_eq!(ret, out.as_mut_ptr() as i64);
        let s = unsafe { String::from_raw_parts(out[1] as *mut u8, out[2] as usize, out[0] as usize) };
        assert!(!s.is_empty());
        assert!(s.chars().any(|c| c.is_ascii_digit()));
        assert!(s.chars().any(|c| c.is_ascii_alphabetic()));
    }
}
