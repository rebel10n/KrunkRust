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
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a504b0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i64 {
    let mut v10: u64 = 0_u64;
    let mut v11: u64 = 0_u64;
    let mut v12: i128 = 0_i128;
    let mut v13: f64 = 0.0_f64;
    let mut v14: u64 = 0_u64;
    let mut v15: u64 = 0_u64;
    let mut v17: u64 = 0_u64;
    let mut v18: i32 = 0_i32;
    let mut v19: i64 = 0_i64;
    let mut v20: i16 = 0_i16;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1a2b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa22b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (0_i64 != 0_i64) { 1 } else { 5 };
            }
            1 => {
                let _ = ((v19.wrapping_add(0_i64)), (v17 as i64));
                let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, a6, 0_i64]);
                v7 = 0_i64;
                v8 = (0_i64 as u64);
                _pc = if (__readfsbyte(&[4294965424_i64]) != 0_i64) { 2 } else { 4 };
            }
            2 => {
                _pc = 10;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = 9;
            }
            5 => {
                v7 = 0_i64;
                v8 = (0_i64 as u64);
                _pc = if (__readfsbyte(&[4294965424_i64]) != 0_i64) { 6 } else { 8 };
            }
            6 => {
                _pc = 10;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                let _ = sub_1a2b00(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(1888_i64))]);
                _pc = 10;
            }
            10 => {
                v9 = (__readfsqword(&[4294965408_i64]) as u64);
                v10 = (__readfsqword(&[4294965416_i64]) as u64);
                v11 = (((v9 as i64) ^ (((v9 as i64).wrapping_shl((23_i64 as u32))) ^ ((v10 as i64) ^ (((v10 as i64).wrapping_shr((26_i64 as u32))) ^ (((v9 as i64) ^ ((v9 as i64).wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32))))))) as u64);
                let _ = __writefsqword(&[4294965408_i64, (v10 as i64)]);
                let _ = __writefsqword(&[4294965416_i64, (v11 as i64)]);
                v12 = (_mm_sub_pd(&[_mm_unpacklo_epi32(&[(v8 as i64), 0_i64]), 0_i64]) as i128);
                v13 = (sub_1fa22b0(&[(({ let _ = (0_i64, [((_mm_unpackhi_pd(&[(v12 as i64), (v12 as i64)]).wrapping_add(0_i64)).wrapping_add(((v12 as i64).wrapping_add(0_i64))))]); 0_i64 }).wrapping_mul(((((v10 as i64).wrapping_add((v9 as i64))).wrapping_shr((11_i64 as u32))).wrapping_mul(((1.110223024625157e-16_f64).to_bits() as i64)))))]) as f64);
                v14 = (0_i64 as u64);
                _pc = if ((v13 as i64) >= ((0.0_f64).to_bits() as i64)) { 11 } else { 12 };
            }
            11 => {
                v14 = ((v13 as i64) as u64);
                _pc = 12;
            }
            12 => {
                v15 = (-1_i64 as u64);
                _pc = if ((v13 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 13 } else { 14 };
            }
            13 => {
                v15 = ((v14 as i64) as u64);
                _pc = 14;
            }
            14 => {
                _pc = if ((v15 as i64) >= (v8 as i64)) { 15 } else { 16 };
            }
            15 => {
                let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
                _pc = 16;
            }
            16 => {
                v17 = ((v7.wrapping_add((24_i64.wrapping_mul((v15 as i64))))) as u64);
                _pc = if (__readfsbyte(&[4294965424_i64]) == 0_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = sub_1a2b00(&[(({ let _ = (0_i64, [0_i64]); 0_i64 }).wrapping_sub(1888_i64))]);
                v10 = (__readfsqword(&[4294965408_i64]) as u64);
                v11 = (__readfsqword(&[4294965416_i64]) as u64);
                _pc = 18;
            }
            18 => {
                let _ = __writefsqword(&[4294965408_i64, (v11 as i64)]);
                let _ = __writefsqword(&[4294965416_i64, ((v10 as i64) ^ (((v10 as i64).wrapping_shl((23_i64 as u32))) ^ (((v11 as i64).wrapping_shr((26_i64 as u32))) ^ ((v11 as i64) ^ (((v10 as i64) ^ ((v10 as i64).wrapping_shl((23_i64 as u32)))).wrapping_shr((17_i64 as u32)))))))]);
                v18 = (fmin(&[((4294967295.0_f64).to_bits() as i64), fmax(&[((0.0_f64).to_bits() as i64), sub_1fa22b0(&[(({ let _ = (({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [0_i64]); 0_i64 }), [(((v10 as i64).wrapping_add((v11 as i64))).wrapping_shr((11_i64 as u32)))]); 0_i64 }).wrapping_mul((((1.110223024625157e-16_f64).to_bits() as i64).wrapping_mul(((10000.0_f64).to_bits() as i64)))))])])]) as i32);
                let _ = ((v19.wrapping_add(0_i64)), (v17 as i64));
                let _ = ((v19.wrapping_add(1_i64)), 0_i64);
                let _ = ((v19.wrapping_add(2_i64)), (v18 as i64));
                let _ = ((v19.wrapping_add(3_i64)), 0_i64);
                let _ = ((v19.wrapping_add(4_i64)), 0_i64);
                v20 = (4_i64 as i16);
                return sub_30d440(&[a1, 0_i64, 0_i64]);
            }
            19 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
