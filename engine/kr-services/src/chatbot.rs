// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/chatbot.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `Chatbot` (`kr-services::chatbot`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct Chatbot {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `ChatbotEntrypoint` (`kr-services::chatbot`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct ChatbotEntrypoint {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `ChatbotSubscription` (`kr-services::chatbot`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct ChatbotSubscription {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `SubscriptionInfo` (`kr-services::chatbot`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xed290b
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 2 serde fields from 0xed290b
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct SubscriptionInfo {
    pub hasClaimedSubscriptionReward: Unresolved, // serde field name recovered; type unknown
    pub isSubscribed: Unresolved, // serde field name recovered; type unknown
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xefd6f1 | size=1128B | source=crates/kr-services/src/chatbot.rs:90
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efd6f1(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: f64 = 0.0_f64;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i32 = 0_i32;
    let mut v16: i64 = 0_i64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: u64 = 0_u64;
    let mut v22: u64 = 0_u64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i128 = 0_i128;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i8 = 0_i8;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_335ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdea8a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eec73d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efca63 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v37;
                // core::panic::Location *v38;
                v6 = a1;
                v7 = (a1.wrapping_add(1_i64));
                let _ = ((v32.wrapping_add(0_i64)), a1);
                let _ = ((v32.wrapping_add(1_i64)), v7);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; a3 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) == 65535_i64) { 1 } else { 30 };
            }
            1 => {
                v8 = (a3.wrapping_add(8_i64));
                _pc = if ((a3 & 1_i64) != 0_i64) { 2 } else { 5 };
            }
            2 => {
                v9 = (v8 as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                v31 = ((a3.wrapping_add(24_i64)) as i128);
                v30 = ((v9 as i64) as i128);
                _pc = if (0_i64 != 0_i64) { 3 } else { 4 };
            }
            3 => {
                let _ = ((v33.wrapping_add(0_i64)), (v30 as i64));
                let _ = ((v33.wrapping_add(1_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 20_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 20_i64);
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, v33, 1_i64]);
                _pc = 4;
            }
            4 => {
                v10 = (sub_ee893f(&[v6, v7, a2]) as f64);
                let _ = sub_cd545e(&[(v30 as i64), (v10 as i64)]);
                _pc = 29;
            }
            5 => {
                v28 = v6;
                v29 = v7;
                v11 = (v8 as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                v31 = ((a3.wrapping_add(24_i64)) as i128);
                v30 = ((v11 as i64) as i128);
                let _ = sub_efca63(&[(v34 as i64)]);
                let _ = ((0_i64.wrapping_add(0_i64)), (a2.wrapping_add(512_i64)));
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = sub_eacd58(&[v36, 0_i64]);
                v27 = (v36.wrapping_add(1_i64));
                let _ = sub_efcb4f(&[a2, ((v34 as i64).wrapping_add(1_i64)), v35, (v36.wrapping_add(1_i64)), (v36.wrapping_add(2_i64))]);
                v12 = (a2.wrapping_add(513_i64));
                v13 = (a2.wrapping_add(514_i64));
                let _ = ((0_i64.wrapping_add(0_i64)), v12);
                let _ = ((0_i64.wrapping_add(1_i64)), v13);
                let _ = ((0_i64.wrapping_add(2_i64)), v12);
                let _ = ((0_i64.wrapping_add(3_i64)), (v13.wrapping_add(v12)));
                let _ = (0_i64, 0_i64);
                _pc = 6;
            }
            6 => {
                _pc = if true { 7 } else { 14 };
            }
            7 => {
                v14 = sub_335ea0(&[(0_i64.wrapping_add(2_i64))]);
                _pc = if ((v15 as i64) == -1_i64) { 8 } else { 10 };
            }
            8 => {
                _pc = 14;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = if (((v15 as i64).wrapping_sub(48_i64)) <= 9_i64) { 11 } else { 13 };
            }
            11 => {
                _pc = 15;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = 6;
            }
            14 => {
                v14 = v13;
                _pc = 15;
            }
            15 => {
                let _ = sub_ea90c1(&[0_i64, (v14.wrapping_add(v12)), (v13.wrapping_sub(v14))]);
                v16 = (0_i64.wrapping_add(1_i64));
                v17 = (sub_a33cc0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 10_i64]) as f64);
                v18 = 200010_i64;
                v19 = 0_i64;
                v20 = 32_i64;
                _pc = if (((v17 as i64) >= ((0.0_f64).to_bits() as i64)) && ((v17 as i64) < ((5.0_f64).to_bits() as i64))) { 16 } else { 23 };
            }
            16 => {
                v21 = (0_i64 as u64);
                _pc = if ((v17 as i64) >= ((0.0_f64).to_bits() as i64)) { 17 } else { 18 };
            }
            17 => {
                v21 = ((v17 as i64) as u64);
                _pc = 18;
            }
            18 => {
                v22 = (-1_i64 as u64);
                _pc = if ((v17 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 19 } else { 20 };
            }
            19 => {
                v22 = ((v21 as i64) as u64);
                _pc = 20;
            }
            20 => {
                _pc = if ((v22 as i64) > 4_i64) { 21 } else { 22 };
            }
            21 => {
                let _ = sub_172658(&[(v22 as i64), 5_i64, 0_i64]);
                _pc = 22;
            }
            22 => {
                v18 = (0_i64.wrapping_add((3_i64.wrapping_mul((v22 as i64)))));
                v19 = (0_i64.wrapping_add(((3_i64.wrapping_mul((v22 as i64))).wrapping_add(1_i64))));
                v20 = (0_i64.wrapping_add(((3_i64.wrapping_mul((v22 as i64))).wrapping_add(2_i64))));
                _pc = 23;
            }
            23 => {
                let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), v16]);
                _pc = if (v19 != 0_i64) { 24 } else { 25 };
            }
            24 => {
                let _ = ({ let _ = (a2.wrapping_add(702_i64)); ({ let _ = v18; ({ let _ = v19; v20 }) }) });
                let _ = sub_eec73d(&[(a2.wrapping_add(702_i64)), (a2.wrapping_add(703_i64)), 108_i64]);
                let _ = ((a2.wrapping_add(514_i64)), 0_i64);
                let _ = (((v33.wrapping_add(2_i64)).wrapping_add(5_i64)), v35);
                let _ = ((v33.wrapping_add(5_i64)), (v34 as i64));
                v23 = (a2.wrapping_add(117_i64));
                let _ = ((a2.wrapping_add(117_i64)), (v23.wrapping_add(1_i64)));
                v24 = sub_ea9107(&[8_i64, 16_i64]);
                let _ = (v24, v28);
                let _ = ((v24.wrapping_add(1_i64)), v29);
                v25 = sub_ee5a44(&[(a2.wrapping_add(111_i64)), v23, v24, 0_i64]);
                let _ = sub_ee5b51(&[v25, v26]);
                v39 = v23;
                let _ = ((0_i64.wrapping_add(0_i64)), 3076_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
                let _ = qmemcpy(&[(0_i64.wrapping_add(3_i64)), v33, 29_i64]);
                v40 = (1_i64 as i8);
                let _ = sub_ee8961(&[(a2.wrapping_add(101_i64)), 0_i64]);
                let _ = sub_3f795d(&[(v36.wrapping_add(0_i64)), v27]);
                _pc = 28;
            }
            25 => {
                _pc = if (0_i64 != 0_i64) { 26 } else { 27 };
            }
            26 => {
                let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 20_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 20_i64);
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 123_i64, 1_i64]);
                _pc = 27;
            }
            27 => {
                let _ = sub_ee893f(&[v28, v29, a2]);
                let _ = sub_3f795d(&[(v36.wrapping_add(0_i64)), v27]);
                let _ = sub_cdea8a(&[(v34 as i64)]);
                _pc = 28;
            }
            28 => {
                let _ = sub_cd6a26(&[(v30 as i64)]);
                _pc = 29;
            }
            29 => {
                let _ = free(&[a3]);
                _pc = 31;
            }
            30 => {
                let _ = sub_cfd355(&[a3]);
                let _ = sub_ee675e(&[v32]);
                _pc = 31;
            }
            31 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf262b4 | size=397B | source=crates/kr-services/src/chatbot.rs:134
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f262b4(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i8 = 0_i8;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = a1;
                v7 = (a1.wrapping_add(1_i64));
                let _ = ((v12.wrapping_add(0_i64)), a1);
                let _ = ((v12.wrapping_add(1_i64)), v7);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v13]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_ee675e(&[0_i64]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v8 = ((a3.wrapping_add(16_i64)) as i128);
                let _ = (v14, _mm_loadu_si128(&[a3]));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v15 = (a3.wrapping_add(32_i64));
                let _ = ((v14.wrapping_add(2_i64)), (v8 as i64));
                v13 = a2;
                v9 = ((v14.wrapping_add(0_i64)) as i8);
                _pc = if ((((v14.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 4 } else { 8 };
            }
            4 => {
                v10 = (_mm_loadu_si128(&[(a3.wrapping_add(8_i64))]) as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v16.wrapping_add(2_i64)), (a3.wrapping_add(24_i64)));
                let _ = (v16, (v10 as i64));
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v17.wrapping_add(0_i64)), v16);
                let _ = ((v17.wrapping_add(1_i64)), 0_i64);
                let _ = ((v18.wrapping_add(0_i64)), 0_i64);
                let _ = ((v18.wrapping_add(1_i64)), 20_i64);
                let _ = ((v18.wrapping_add(2_i64)), 0_i64);
                let _ = ((v18.wrapping_add(3_i64)), 20_i64);
                let _ = ((v18.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_cd545e(&[0_i64]);
                _pc = 10;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = if (sub_cf6ddb(&[(0_i64.wrapping_add(1_i64))]) == 0_i64) { 9 } else { 14 };
            }
            9 => {
                _pc = 10;
            }
            10 => {
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v9 as i64) == 0_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_cd6a26(&[(0_i64.wrapping_add(1_i64))]);
                _pc = 12;
            }
            12 => {
                _pc = 15;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v11 = (_mm_loadu_si128(&[(a3.wrapping_add(8_i64))]) as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v18.wrapping_add(2_i64)), (a3.wrapping_add(24_i64)));
                let _ = (v18, (v11 as i64));
                let _ = ((a2.wrapping_add(4120_i64)), 1_i64);
                let _ = sub_cd6a26(&[0_i64]);
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                _pc = 15;
            }
            15 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf26441 | size=397B | source=crates/kr-services/src/chatbot.rs:150
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f26441(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i8 = 0_i8;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = a1;
                v7 = (a1.wrapping_add(1_i64));
                let _ = ((v12.wrapping_add(0_i64)), a1);
                let _ = ((v12.wrapping_add(1_i64)), v7);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v13]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_ee675e(&[0_i64]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v8 = ((a3.wrapping_add(16_i64)) as i128);
                let _ = (v14, _mm_loadu_si128(&[a3]));
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v15 = (a3.wrapping_add(32_i64));
                let _ = ((v14.wrapping_add(2_i64)), (v8 as i64));
                v13 = a2;
                v9 = ((v14.wrapping_add(0_i64)) as i8);
                _pc = if ((((v14.wrapping_add(0_i64)) as u8) as i64) != 0_i64) { 4 } else { 8 };
            }
            4 => {
                v10 = (_mm_loadu_si128(&[(a3.wrapping_add(8_i64))]) as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v16.wrapping_add(2_i64)), (a3.wrapping_add(24_i64)));
                let _ = (v16, (v10 as i64));
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v17.wrapping_add(0_i64)), v16);
                let _ = ((v17.wrapping_add(1_i64)), 0_i64);
                let _ = ((v18.wrapping_add(0_i64)), 0_i64);
                let _ = ((v18.wrapping_add(1_i64)), 20_i64);
                let _ = ((v18.wrapping_add(2_i64)), 0_i64);
                let _ = ((v18.wrapping_add(3_i64)), 20_i64);
                let _ = ((v18.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_cd545e(&[0_i64]);
                _pc = 10;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = if (sub_cf6ddb(&[(0_i64.wrapping_add(1_i64))]) == 0_i64) { 9 } else { 14 };
            }
            9 => {
                _pc = 10;
            }
            10 => {
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((v9 as i64) == 0_i64) { 11 } else { 12 };
            }
            11 => {
                let _ = sub_cd6a26(&[(0_i64.wrapping_add(1_i64))]);
                _pc = 12;
            }
            12 => {
                _pc = 15;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v11 = (_mm_loadu_si128(&[(a3.wrapping_add(8_i64))]) as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v18.wrapping_add(2_i64)), (a3.wrapping_add(24_i64)));
                let _ = (v18, (v11 as i64));
                let _ = ((a2.wrapping_add(4120_i64)), 0_i64);
                let _ = sub_cd6a26(&[0_i64]);
                let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
                _pc = 15;
            }
            15 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}
