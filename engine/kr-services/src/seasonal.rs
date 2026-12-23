// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-services/src/seasonal.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `AmbienceEffects` (`kr-services::seasonal`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct AmbienceEffects {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `EventImages` (`kr-services::seasonal`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct EventImages {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `EventInstance` (`kr-services::seasonal`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct EventInstance {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `SeasonalBooster` (`kr-services::seasonal`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct SeasonalBooster {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `SeasonalColorCode` (`kr-services::seasonal`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct SeasonalColorCode {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `SeasonalEventClaimResult` (`kr-services::seasonal`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xed96ae
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 8 serde fields from 0xed96ae
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct SeasonalEventClaimResult {
    pub progression: Unresolved, // serde field name recovered; type unknown
    pub claimedSpecialRewards: Unresolved, // serde field name recovered; type unknown
    pub eventId: Unresolved, // serde field name recovered; type unknown
    pub claimedRewards: Unresolved, // serde field name recovered; type unknown
    pub progressionUpdatedAt: Unresolved, // serde field name recovered; type unknown
    pub _id: Unresolved, // serde field name recovered; type unknown
    pub rewards: Unresolved, // serde field name recovered; type unknown
    pub unlocked: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `SeasonalEventProgression` (`kr-services::seasonal`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct SeasonalEventProgression {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `SeasonalMarket` (`kr-services::seasonal`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct SeasonalMarket {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `SeasonalStore` (`kr-services::seasonal`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct SeasonalStore {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

/// Recovered `TokenGains` (`kr-services::seasonal`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct TokenGains {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xf28393 | size=1159B | source=crates/kr-services/src/seasonal.rs:78
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f28393(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: f64 = 0.0_f64;
    let mut v11: f64 = 0.0_f64;
    let mut v12: i8 = 0_i8;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v9: f64 = 0.0_f64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cebbd7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf6ddb = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d051e8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaf5da = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eefba8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef6286 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f08412 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2881a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v32;
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[0_i64]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v6 = (a3.wrapping_add(8_i64));
                _pc = if ((a3 & 1_i64) != 0_i64) { 4 } else { 8 };
            }
            4 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                v29 = ((a3.wrapping_add(24_i64)) as i128);
                v28 = (_mm_loadu_si128(&[v6]) as i128);
                _pc = if (0_i64 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = ((v35.wrapping_add(0_i64)), (v28 as i64));
                let _ = ((v35.wrapping_add(1_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 21_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(3_i64)), 21_i64);
                let _ = ((v33 as i64), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 6;
            }
            6 => {
                let _ = sub_cd545e(&[0_i64]);
                _pc = 28;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v7 = (v6 as i128);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v30.wrapping_add(2_i64)), (a3.wrapping_add(24_i64)));
                let _ = (v30, (v7 as i64));
                v8 = sub_177ccd0(&[0_i64, 0_i64]);
                _pc = if ((v8 == 0_i64) || ({ let _ = ({ v11 = (sub_d051e8(&[0_i64, 0_i64, 0_i64]) as f64); (v11 as i64) }); (((v12 as i64) & 1_i64) == 0_i64) })) { 9 } else { 10 };
            }
            9 => {
                v11 = (0_i64 as f64);
                _pc = 10;
            }
            10 => {
                v27 = ((v11 as i64) as f64);
                let _ = sub_f2881a(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_f2881a(&[(0_i64.wrapping_add(3_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_eab610(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(2688_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(2696_i64))]); 0_i64 })]);
                let _ = sub_eab610(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(2712_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(2720_i64))]); 0_i64 })]);
                v13 = (0_i64 as i128);
                v14 = ((0_i64.wrapping_add(2_i64)) as i128);
                let _ = ((a2.wrapping_add(2720_i64)), (v33 as i64));
                let _ = ((a2.wrapping_add(2704_i64)), (v14 as i64));
                let _ = ((a2.wrapping_add(2688_i64)), (v13 as i64));
                let _ = ((a2.wrapping_add(2736_i64)), (v27 as i64));
                v15 = sub_177ccd0(&[0_i64, 0_i64]);
                _pc = if ((v15 != 0_i64) && (sub_cf6ddb(&[0_i64]) != 0_i64)) { 11 } else { 26 };
            }
            11 => {
                v16 = sub_177ccd0(&[0_i64, 0_i64]);
                let _ = sub_ef6286(&[0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
                let _ = sub_cebbd7(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((sub_177ccd0(&[0_i64, 0_i64]) != 0_i64) && (({ v17 = sub_177ccd0(&[0_i64, 0_i64]); (v17 as i64) }) != 0_i64)) { 12 } else { 15 };
            }
            12 => {
                v18 = 0_i64;
                _pc = if (v17 != 0_i64) { 13 } else { 14 };
            }
            13 => {
                v18 = v17;
                _pc = 14;
            }
            14 => {
                _pc = 16;
            }
            15 => {
                v18 = 0_i64;
                _pc = 16;
            }
            16 => {
                let _ = sub_ef6286(&[0_i64, 0_i64]);
                let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
                let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
                let _ = sub_cebbd7(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((a2.wrapping_add(3936_i64)) == 5_i64) { 17 } else { 24 };
            }
            17 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(3944_i64)), 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = sub_f08412(&[0_i64, (0_i64.wrapping_add(3944_i64))]);
                _pc = if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 18 } else { 19 };
            }
            18 => {
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v19 = ((0_i64.wrapping_add(1_i64)).wrapping_add((32_i64.wrapping_mul((0_i64.wrapping_add(3_i64))))));
                _pc = 20;
            }
            19 => {
                let _ = ((v35.wrapping_add(1_i64)), 0_i64);
                let _ = ((v35.wrapping_add(3_i64)), 0_i64);
                let _ = ((((v35.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = sub_eaf5da(&[0_i64, 0_i64, 0_i64]);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                v19 = (((v28 as i64).wrapping_add(0_i64)).wrapping_add((32_i64.wrapping_mul((v29 as i64)))));
                _pc = 20;
            }
            20 => {
                _pc = if (v19 == 5_i64) { 21 } else { 23 };
            }
            21 => {
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eadb57(&[0_i64, (0_i64.wrapping_add(8_i64)), 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                _pc = 27;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                v20 = v31;
                _pc = 25;
            }
            24 => {
                let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775808_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                let _ = sub_cd6a26(&[0_i64]);
                v20 = v34;
                _pc = 25;
            }
            25 => {
                let _ = sub_cd6a26(&[0_i64]);
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = sub_cd6a26(&[0_i64]);
                _pc = 28;
            }
            28 => {
                let _ = ((a2.wrapping_add(2848_i64)), 0_i64);
                let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775799_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                v21 = (a2.wrapping_add(2744_i64));
                v22 = (a2.wrapping_add(2752_i64));
                v23 = (a2.wrapping_add(2760_i64));
                let _ = ((a2.wrapping_add(2744_i64)), 0_i64);
                let _ = ((a2.wrapping_add(2752_i64)), 8_i64);
                let _ = ((a2.wrapping_add(2760_i64)), 0_i64);
                v24 = (2_i64.wrapping_mul(v23));
                v25 = (v22.wrapping_add(v24));
                let _ = ((0_i64.wrapping_add(0_i64)), v22);
                let _ = ((0_i64.wrapping_add(2_i64)), v21);
                let _ = ((0_i64.wrapping_add(3_i64)), (v22.wrapping_add(v24)));
                _pc = 29;
            }
            29 => {
                _pc = if (v24 != 0_i64) { 30 } else { 31 };
            }
            30 => {
                v26 = (v22.wrapping_add(2_i64));
                let _ = sub_ee893f(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                v24 = (v24 as i64).wrapping_sub(2_i64);
                v22 = v26;
                _pc = 29;
            }
            31 => {
                let _ = ((0_i64.wrapping_add(1_i64)), v25);
                let _ = sub_eefba8(&[]);
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf22b15 | size=839B | source=crates/kr-services/src/seasonal.rs:116
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f22b15(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: u32 = 0_u32;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: bool = false;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: bool = false;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i128 = 0_i128;
    let mut v35: i64 = 0_i64;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1629a97 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c3a5a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0ebc8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eefba8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // core::panic::Location *v40;
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(v37 as i64)]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_3f795d(&[0_i64, (0_i64.wrapping_add(1_i64))]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v32 = a1;
                v31 = (a1.wrapping_add(1_i64));
                v7 = a3;
                v36 = (_mm_loadu_si128(&[(a3.wrapping_add(1_i64))]) as i128);
                _pc = if (v7 != -1_i64) { 4 } else { 23 };
            }
            4 => {
                v35 = (a1.wrapping_add(2_i64));
                v34 = (a1 as i128);
                v8 = (sub_1629a97(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(2824_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(2832_i64))]); 0_i64 }), (0_i64.wrapping_add(1_i64)), 0_i64]) as u64);
                v33 = (v34 as i64);
                _pc = if ((a2.wrapping_add(2808_i64)) == 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_1c3a5a(&[(0_i64.wrapping_add(2792_i64)), (0_i64.wrapping_add(2824_i64))]);
                _pc = 6;
            }
            6 => {
                let _ = (((v37 as i64).wrapping_add(0_i64)), v33);
                let _ = (((v37 as i64).wrapping_add(1_i64)), (a2.wrapping_add(2792_i64)));
                v9 = sub_d0ebc8(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(2792_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(2800_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                v11 = (a2.wrapping_add(2792_i64));
                _pc = if (v9 == 1_i64) { 7 } else { 8 };
            }
            7 => {
                v38 = v35;
                v37 = ((v34 as i64) as i128);
                v12 = (((v8 as i64).wrapping_shr((57_i64 as u32))) as u64);
                v13 = (((v11.wrapping_add(v10)) & 1_i64) as u32);
                v14 = ((a2.wrapping_add(2800_i64)) & (v10.wrapping_sub(16_i64)));
                let _ = ((v11.wrapping_add(v10)), (v12 as i64));
                let _ = ((v11.wrapping_add((v14.wrapping_add(16_i64)))), (v12 as i64));
                let _ = ((a2.wrapping_add(2808_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(a2.wrapping_add(2808_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[(v13 as i64)]), 0_i64, 2_i64])]));
                v15 = (-48_i64.wrapping_mul(v10));
                let _ = ((v11.wrapping_add((v15.wrapping_sub(32_i64)))), v38);
                let _ = ((v11.wrapping_add((v15.wrapping_sub(48_i64)))), (v37 as i64));
                let _ = ((v11.wrapping_add((v15.wrapping_sub(24_i64)))), v7);
                let _ = ((v11.wrapping_add((v15.wrapping_sub(16_i64)))), _mm_load_si128(&[(v36 as i64)]));
                let _ = (((v37 as i64).wrapping_add(0_i64)), -1_i64);
                _pc = 9;
            }
            8 => {
                v20 = (-48_i64.wrapping_mul(v10));
                v38 = (v11.wrapping_sub(((48_i64.wrapping_mul(v10)).wrapping_sub(8_i64))));
                v37 = ((v11.wrapping_sub(((48_i64.wrapping_mul(v10)).wrapping_sub(24_i64)))) as i128);
                let _ = ((v11.wrapping_add((v20.wrapping_sub(24_i64)))), v7);
                let _ = ((v11.wrapping_add((v20.wrapping_sub(16_i64)))), _mm_load_si128(&[(v36 as i64)]));
                let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
                _pc = 9;
            }
            9 => {
                let _ = sub_ea9a73(&[0_i64]);
                v21 = (a2.wrapping_add(2840_i64));
                v22 = 0_i64;
                v23 = ((if (v21 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v24 = (v21.wrapping_sub(1_i64));
                _pc = if (!((v23 as i64) != 0_i64)) { 10 } else { 11 };
            }
            10 => {
                v22 = v24;
                _pc = 11;
            }
            11 => {
                let _ = ((a2.wrapping_add(2840_i64)), v22);
                _pc = if ((!((v23 as i64) != 0_i64)) && (v24 != 0_i64)) { 12 } else { 14 };
            }
            12 => {
                _pc = 32;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                let _ = (((v37 as i64).wrapping_add(0_i64)), -9223372036854775799_i64);
                let _ = sub_eef81c(&[0_i64, 0_i64]);
                v25 = (a2.wrapping_add(2768_i64));
                v26 = (a2.wrapping_add(2776_i64));
                v27 = (a2.wrapping_add(2784_i64));
                let _ = ((a2.wrapping_add(2768_i64)), 0_i64);
                let _ = ((a2.wrapping_add(2776_i64)), 8_i64);
                let _ = ((a2.wrapping_add(2784_i64)), 0_i64);
                v28 = (2_i64.wrapping_mul(v27));
                v29 = (v26.wrapping_add(v28));
                let _ = (((v37 as i64).wrapping_add(0_i64)), v26);
                v38 = v25;
                v39 = (v26.wrapping_add(v28));
                _pc = 16;
            }
            16 => {
                _pc = if (v28 != 0_i64) { 17 } else { 18 };
            }
            17 => {
                v30 = (v26.wrapping_add(2_i64));
                let _ = sub_ee893f(&[0_i64, (0_i64.wrapping_add(1_i64)), 0_i64]);
                v28 = (v28 as i64).wrapping_sub(2_i64);
                v26 = v30;
                _pc = 16;
            }
            18 => {
                let _ = (((v37 as i64).wrapping_add(1_i64)), v29);
                let _ = sub_eefba8(&[]);
                _pc = if (v7 != -1_i64) { 19 } else { 21 };
            }
            19 => {
                _pc = 32;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 31;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = if (0_i64 > 1_i64) { 24 } else { 25 };
            }
            24 => {
                let _ = (((v37 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = (((v37 as i64).wrapping_add(1_i64)), 21_i64);
                v38 = 0_i64;
                v39 = 21_i64;
                let _ = (0_i64, 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 25;
            }
            25 => {
                v16 = (a2.wrapping_add(2840_i64));
                v17 = 0_i64;
                v18 = ((if (v16 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                v19 = (v16.wrapping_sub(1_i64));
                _pc = if (!((v18 as i64) != 0_i64)) { 26 } else { 27 };
            }
            26 => {
                v17 = v19;
                _pc = 27;
            }
            27 => {
                let _ = ((a2.wrapping_add(2840_i64)), v17);
                _pc = if (((v18 as i64) != 0_i64) || (v19 == 0_i64)) { 28 } else { 30 };
            }
            28 => {
                _pc = 15;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                _pc = 32;
            }
            32 => {
                let _ = free(&[0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xf28c72 | size=804B | source=crates/kr-services/src/seasonal.rs:275
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f28c72(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut si128: i128 = 0_i128;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i8 = 0_i8;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab653 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed9655 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee893f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efcb4f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f28f96 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v6 = a1;
    v7 = (a1.wrapping_add(1_i64));
    let _ = ((v17.wrapping_add(0_i64)), a1);
    let _ = ((v17.wrapping_add(1_i64)), v7);
    // field: EntrypointRequest::payload_tag (u8 @ +24)
    let _ = ({ let _ = 0_i64; 0_i64 });
    if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v19]), 0_i64])]) == 65535_i64) {
        v8 = a3;
        v9 = (a3.wrapping_add(8_i64));
        // field: EntrypointRequest::payload_tag (u8 @ +24)
        let _ = ((v18.wrapping_add(1_i64)), (a3.wrapping_add(24_i64)));
        let _ = ((v18.wrapping_add(0_i64)), (a3.wrapping_add(8_i64)));
        if (v8 == -1_i64) {
            v15 = (_mm_loadu_si128(&[v9]) as i128);
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            si128 = ((a3.wrapping_add(24_i64)) as i128);
            v24 = ((v15 as i64) as i128);
            if (0_i64 != 0_i64) {
                let _ = ((v23.wrapping_add(0_i64)), (v24 as i64));
                let _ = ((v23.wrapping_add(1_i64)), 0_i64);
                v19 = 0_i64;
                let _ = (((v20 as i64).wrapping_add(0_i64)), 21_i64);
                let _ = (((v20 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = ((v21 as i64), 21_i64);
                let _ = (((v21 as i64).wrapping_add(1_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
            }
            let _ = sub_ee893f(&[0_i64, 0_i64, 0_i64]);
            let _ = sub_cd545e(&[0_i64]);
        } else {
            v16 = v8;
            v19 = v8;
            // field: EntrypointRequest::payload_tag (u8 @ +24)
            v10 = ((a3.wrapping_add(24_i64)) as i128);
            v20 = (v9 as i128);
            v21 = ((v10 as i64) as i128);
            let _ = qmemcpy(&[v22, (a3.wrapping_add(40_i64)), 0_i64]);
            if (((v22.wrapping_add(0_i64)) != 0_i64) || (((v22.wrapping_add(3_i64)) != 0_i64) || (((v22.wrapping_add(6_i64)) != 0_i64) || ((v22.wrapping_add(9_i64)) != 0_i64)))) {
                let _ = sub_f28f96(&[0_i64, (0_i64.wrapping_add(5_i64)), (0_i64.wrapping_add(6_i64))]);
                let _ = sub_eab610(&[(0_i64.wrapping_add(336_i64)), (0_i64.wrapping_add(337_i64))]);
                let _ = ((a2.wrapping_add(338_i64)), ((si128 as i64).wrapping_add(0_i64)));
                let _ = ((a2.wrapping_add(168_i64)), (v24 as i64));
                let _ = sub_f28f96(&[0_i64, (0_i64.wrapping_add(8_i64)), (0_i64.wrapping_add(9_i64))]);
                let _ = sub_eab610(&[(0_i64.wrapping_add(339_i64)), (0_i64.wrapping_add(340_i64))]);
                let _ = ((a2.wrapping_add(341_i64)), ((si128 as i64).wrapping_add(0_i64)));
                let _ = ((a2.wrapping_add(339_i64)), (v24 as i64));
            }
            let _ = sub_efcb4f(&[0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)), 0_i64, 0_i64]);
            let _ = (((v24 as i64).wrapping_add(0_i64)), -9223372036854775799_i64);
            let _ = sub_eef81c(&[0_i64, 0_i64]);
            si128 = (_mm_load_si128(&[v18]) as i128);
            v11 = (a2.wrapping_add(117_i64));
            let _ = ((a2.wrapping_add(117_i64)), (v11.wrapping_add(1_i64)));
            v12 = sub_ea9107(&[0_i64, 0_i64]);
            let _ = (v12, v6);
            let _ = ((v12.wrapping_add(1_i64)), v7);
            v13 = sub_ee5a44(&[(0_i64.wrapping_add(111_i64)), 0_i64, 0_i64, 0_i64]);
            let _ = sub_ee5b51(&[0_i64, 0_i64]);
            v26 = v11;
            let _ = (((v24 as i64).wrapping_add(0_i64)), 3588_i64);
            let _ = (((v24 as i64).wrapping_add(2_i64)), 0_i64);
            let _ = (((v24 as i64).wrapping_add(1_i64)), v16);
            v27 = (1_i64 as i8);
            let _ = sub_ee8961(&[(0_i64.wrapping_add(101_i64))]);
            let _ = sub_ed9655(&[0_i64]);
            let _ = sub_eab653(&[(0_i64.wrapping_add(20_i64))]);
        }
        let _ = free(&[0_i64]);
    } else {
        let _ = sub_cfd355(&[0_i64]);
        let _ = sub_ee675e(&[0_i64]);
    }
}

// evidence=ida-playable | addr=0xefe12b | size=1789B | source=crates/kr-services/src/seasonal.rs:324
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efe12b(mut a1: i64, mut a2: i64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut srca: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v60: i128 = 0_i128;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: i64 = 0_i64;
    let mut v66: i64 = 0_i64;
    let mut v67: i64 = 0_i64;
    let mut v68: i64 = 0_i64;
    let mut v69: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v70: i64 = 0_i64;
    let mut v71: i64 = 0_i64;
    let mut v72: i128 = 0_i128;
    let mut v73: i64 = 0_i64;
    let mut v74: i128 = 0_i128;
    let mut v75: i128 = 0_i128;
    let mut v76: i64 = 0_i64;
    let mut v77: i128 = 0_i128;
    let mut v78: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc719 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_176e864 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a47303 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b56ba0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd279b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cec77a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee675e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efdc23 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_efe828 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0043d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f0267e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f02736 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f02757 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = a1;
                v3 = (a1.wrapping_add(1_i64));
                let _ = ((v71.wrapping_add(0_i64)), a1);
                let _ = ((v71.wrapping_add(1_i64)), v3);
                _pc = if ((a2.wrapping_add(2849_i64)) != 0_i64) { 1 } else { 5 };
            }
            1 => {
                _pc = if (0_i64 != 0_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = ((v78.wrapping_add(0_i64)), 0_i64);
                let _ = ((v78.wrapping_add(1_i64)), 21_i64);
                let _ = ((v78.wrapping_add(2_i64)), 0_i64);
                let _ = ((v78.wrapping_add(3_i64)), 21_i64);
                let _ = ((v78.wrapping_add(4_i64)), 0_i64);
                let _ = sub_176e864(&[0_i64, 0_i64, 0_i64]);
                _pc = 3;
            }
            3 => {
                return sub_ee675e(&[0_i64]);
            }
            4 => {
                _pc = 5;
            }
            5 => {
                v65 = v3;
                v56 = v2;
                let _ = sub_efdc23(&[0_i64]);
                v6 = ((v60 as i64).wrapping_add(1_i64));
                v7 = v61;
                let _ = ((v8 as i64), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
                v72 = ((v8 as i64) as i128);
                v73 = 0_i64;
                let _ = sub_f02736(&[0_i64, 0_i64]);
                v9 = v73;
                _pc = if (v7 != 0_i64) { 6 } else { 9 };
            }
            6 => {
                v48 = v73;
                v10 = (((v72 as i64).wrapping_add(1_i64)).wrapping_add((352_i64.wrapping_mul(v73))));
                v11 = (v7.wrapping_neg());
                v12 = 0_i64;
                _pc = 7;
            }
            7 => {
                let _ = sub_f02757(&[0_i64, 0_i64]);
                let _ = ((((v78.wrapping_add(43_i64)) as u8) as i64), 2_i64);
                let _ = qmemcpy(&[v10, v78, 352_i64]);
                v12 = (v12 as i64).wrapping_sub(1_i64) as i64;
                v10 = (v10 as i64).wrapping_add(352_i64);
                v6 = (v6 as i64).wrapping_add(48_i64);
                _pc = if (v11 != v12) { 7 } else { 8 };
            }
            8 => {
                v9 = (v48.wrapping_sub(v12));
                _pc = 9;
            }
            9 => {
                v73 = v9;
                let _ = sub_cec77a(&[0_i64]);
                v53 = a2;
                let _ = sub_efe828(&[0_i64, a2]);
                v13 = ((v75 as i64).wrapping_add(1_i64));
                v14 = v76;
                v59 = 8_i64;
                let _ = ((v15 as i64), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
                v60 = ((v15 as i64) as i128);
                v61 = 0_i64;
                let _ = sub_f02736(&[0_i64, 0_i64]);
                v16 = v61;
                v49 = v9;
                src = ((v60 as i64).wrapping_add(1_i64));
                _pc = if (v14 != 0_i64) { 10 } else { 13 };
            }
            10 => {
                v17 = (((v60 as i64).wrapping_add(1_i64)).wrapping_add((352_i64.wrapping_mul(v61))));
                v18 = (v14.wrapping_neg());
                v19 = 0_i64;
                _pc = 11;
            }
            11 => {
                let _ = sub_f02757(&[0_i64, 0_i64]);
                let _ = ((((v78.wrapping_add(43_i64)) as u8) as i64), 2_i64);
                let _ = qmemcpy(&[v17, v78, 352_i64]);
                v19 = (v19 as i64).wrapping_sub(1_i64) as i64;
                v17 = (v17 as i64).wrapping_add(352_i64);
                v13 = (v13 as i64).wrapping_add(72_i64);
                _pc = if (v18 != v19) { 11 } else { 12 };
            }
            12 => {
                v16 = (v16 as i64).wrapping_sub(v19);
                v9 = v49;
                _pc = 13;
            }
            13 => {
                v20 = (v60 as i64);
                v69 = ((v72 as i64) as i128);
                v70 = v9;
                let _ = sub_f02736(&[0_i64, 0_i64]);
                v21 = v70;
                v22 = v53;
                v23 = ((v69 as i64).wrapping_add(1_i64));
                _pc = if (v16 != 0_i64) { 14 } else { 15 };
            }
            14 => {
                let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(((v69 as i64).wrapping_add(1_i64)).wrapping_add((352_i64.wrapping_mul(v70))))]); 0_i64 }), src, (0_i64.wrapping_mul(v16))]);
                _pc = 15;
            }
            15 => {
                v24 = (v16.wrapping_add(v21));
                v70 = v24;
                let _ = sub_f0043d(&[0_i64, 0_i64]);
                v25 = (v69 as i64);
                let _ = ((v74 as i64), v23);
                let _ = (((v74 as i64).wrapping_add(1_i64)), (v23.wrapping_add((352_i64.wrapping_mul(v24)))));
                let _ = sub_f0267e(&[0_i64]);
                _pc = if ((v60 as i64) == -1_i64) { 16 } else { 17 };
            }
            16 => {
                srca = 0_i64;
                v26 = 0_i64;
                _pc = 27;
            }
            17 => {
                v62 = v25;
                v63 = v23;
                v64 = v24;
                v26 = 1_i64;
                v27 = sub_ea9142(&[0_i64, 0_i64, 0_i64]);
                v29 = v28;
                let _ = (v28, (v60 as i64));
                let _ = ((v28.wrapping_add(16_i64)), v61);
                v66 = v27;
                v67 = v28;
                v68 = 1_i64;
                v77 = ((v74 as i64) as i128);
                i = 0_i64;
                _pc = 18;
            }
            18 => {
                _pc = if true { 19 } else { 26 };
            }
            19 => {
                let _ = sub_f0267e(&[0_i64]);
                _pc = if ((v78.wrapping_add(0_i64)) == -1_i64) { 21 } else { 23 };
            }
            20 => {
                i = (i as i64).wrapping_add(24_i64);
                _pc = 18;
            }
            21 => {
                _pc = 26;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = if (v26 == v66) { 24 } else { 25 };
            }
            24 => {
                let _ = sub_1a47303(&[0_i64, 0_i64]);
                v29 = v67;
                _pc = 25;
            }
            25 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = qmemcpy(&[(i.wrapping_add((v29.wrapping_add(24_i64)))), v78, 24_i64]);
                v68 = 0_i64;
                _pc = 18;
            }
            26 => {
                srca = v66;
                v59 = v67;
                v22 = v53;
                v24 = v64;
                v23 = v63;
                v25 = v62;
                _pc = 27;
            }
            27 => {
                v31 = (v22.wrapping_add(117_i64));
                let _ = ((v22.wrapping_add(117_i64)), (v31.wrapping_add(1_i64)));
                v32 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v32, v25);
                let _ = ((v32.wrapping_add(8_i64)), v23);
                let _ = ((v32.wrapping_add(16_i64)), v24);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v32.wrapping_add(24_i64)), (v75 as i64));
                let _ = ((v32.wrapping_add(40_i64)), v76);
                let _ = ((v32.wrapping_add(48_i64)), v56);
                let _ = ((v32.wrapping_add(56_i64)), v65);
                let _ = ((v32.wrapping_add(64_i64)), v49);
                v33 = sub_ee5a44(&[(0_i64.wrapping_add(105_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v35 = sub_ee5b80(&[(0_i64.wrapping_add(94_i64)), (0_i64.wrapping_add(95_i64))]);
                v50 = v36;
                let _ = sub_b56ba0(&[]);
                v37 = 0_i64;
                v38 = 0_i64;
                _pc = 28;
            }
            28 => {
                v39 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v39 == 0_i64) { 28 } else { 29 };
            }
            29 => {
                v40 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
                _pc = if (v37 != 1_i64) { 30 } else { 39 };
            }
            30 => {
                _pc = if (v40 >= 0_i64) { 31 } else { 37 };
            }
            31 => {
                v55 = sub_cd279b(&[0_i64]);
                v58 = v45;
                v42 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v42, 204_i64);
                let _ = ((v42.wrapping_add(8_i64)), 0_i64);
                let _ = ((v42.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v42.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v42.wrapping_add(32_i64)), v38);
                let _ = ((v42.wrapping_add(40_i64)), v39);
                let _ = ((v42.wrapping_add(48_i64)), 0_i64);
                let _ = ((v42.wrapping_add(56_i64)), v35);
                let _ = ((v42.wrapping_add(64_i64)), v50);
                let _ = ((v42.wrapping_add(72_i64)), srca);
                let _ = ((v42.wrapping_add(80_i64)), v59);
                let _ = ((v42.wrapping_add(88_i64)), v26);
                let _ = ((v42.wrapping_add(2648_i64)), 0_i64);
                let _ = ((v42.wrapping_add(2656_i64)), v31);
                let _ = ((v42.wrapping_add(5248_i64)), 0_i64);
                let _ = ((v42.wrapping_add(5272_i64)), 0_i64);
                let _ = ((v42.wrapping_add(5256_i64)), 0_i64);
                let _ = ((v42.wrapping_add(5288_i64)), v55);
                let _ = ((v42.wrapping_add(5296_i64)), v58);
                v46 = sub_15fc719(&[(0_i64.wrapping_add(39_i64)), 0_i64, 0_i64]);
                let _ = ((v78.wrapping_add(0_i64)), v39);
                v47 = (v38.wrapping_add(64_i64));
                _pc = if (v47 != 0_i64) { 32 } else { 33 };
            }
            32 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v38.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 33;
            }
            33 => {
                _pc = if (v46 != 0_i64) { 34 } else { 35 };
            }
            34 => {
                let _ = sub_19d4920(&[0_i64, 0_i64]);
                _pc = 35;
            }
            35 => {
                _pc = 45;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                let _ = BUG(&[]);
                _pc = 39;
            }
            39 => {
                _pc = if (v40 < 0_i64) { 40 } else { 42 };
            }
            40 => {
                _pc = 38;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                v54 = sub_cd6176(&[0_i64]);
                v57 = v41;
                v42 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v42, 204_i64);
                let _ = ((v42.wrapping_add(8_i64)), 0_i64);
                let _ = ((v42.wrapping_add(16_i64)), 0_i64);
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ((v42.wrapping_add(24_i64)), 0_i64);
                // field: EntrypointRequest::payload_arg (u64 @ +32)
                let _ = ((v42.wrapping_add(32_i64)), v38);
                let _ = ((v42.wrapping_add(40_i64)), v39);
                let _ = ((v42.wrapping_add(48_i64)), 0_i64);
                let _ = ((v42.wrapping_add(56_i64)), v35);
                let _ = ((v42.wrapping_add(64_i64)), v50);
                let _ = ((v42.wrapping_add(72_i64)), srca);
                let _ = ((v42.wrapping_add(80_i64)), v59);
                let _ = ((v42.wrapping_add(88_i64)), v26);
                let _ = ((v42.wrapping_add(2648_i64)), 0_i64);
                let _ = ((v42.wrapping_add(2656_i64)), v31);
                let _ = ((v42.wrapping_add(5248_i64)), 0_i64);
                let _ = ((v42.wrapping_add(5272_i64)), 0_i64);
                let _ = ((v42.wrapping_add(5256_i64)), 0_i64);
                let _ = ((v42.wrapping_add(5288_i64)), v54);
                let _ = ((v42.wrapping_add(5296_i64)), v57);
                v43 = sub_15fc719(&[(0_i64.wrapping_add(62_i64)), 0_i64, 0_i64]);
                let _ = ((v78.wrapping_add(0_i64)), v39);
                v44 = (v38.wrapping_add(96_i64));
                _pc = if (v44 != 0_i64) { 43 } else { 44 };
            }
            43 => {
                let _ = ({ let _ = (0_i64.wrapping_add((((((v38.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
                _pc = 44;
            }
            44 => {
                let _ = sub_19d2520(&[(0_i64.wrapping_add(16_i64)), 0_i64]);
                _pc = 45;
            }
            45 => {
                result = _InterlockedCompareExchange64(&[v42, 132_i64, 204_i64]);
                _pc = if (result != 204_i64) { 46 } else { 48 };
            }
            46 => {
                return 0_i64;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                return result;
            }
            49 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0xefe88d | size=2723B | source=crates/kr-services/src/seasonal.rs:369
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efe88d(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut i: i64 = 0_i64;
    let mut ptr: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: u64 = 0_u64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: i8 = 0_i8;
    let mut v24: i8 = 0_i8;
    let mut v25: i64 = 0_i64;
    let mut v26: i32 = 0_i32;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i128 = 0_i128;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: u64 = 0_u64;
    let mut v38: u64 = 0_u64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: u64 = 0_u64;
    let mut v42: f64 = 0.0_f64;
    let mut v43: i64 = 0_i64;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: f64 = 0.0_f64;
    let mut v49: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i64 = 0_i64;
    let mut v55: i64 = 0_i64;
    let mut v56: u64 = 0_u64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v60: u64 = 0_u64;
    let mut v61: i64 = 0_i64;
    let mut v62: i64 = 0_i64;
    let mut v63: i64 = 0_i64;
    let mut v64: i64 = 0_i64;
    let mut v65: u64 = 0_u64;
    let mut v66: i64 = 0_i64;
    let mut v68: i128 = 0_i128;
    let mut v69: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v70: i128 = 0_i128;
    let mut v71: i128 = 0_i128;
    let mut v72: i64 = 0_i64;
    let mut v73: i128 = 0_i128;
    let mut v74: i64 = 0_i64;
    let mut v75: i64 = 0_i64;
    let mut v76: i128 = 0_i128;
    let mut v77: i64 = 0_i64;
    let mut v78: i64 = 0_i64;
    let mut v79: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v80: i64 = 0_i64;
    let mut v81: i128 = 0_i128;
    let mut v82: i64 = 0_i64;
    let mut v83: i64 = 0_i64;
    let mut v84: i64 = 0_i64;
    let mut v85: i64 = 0_i64;
    let mut v86: i8 = 0_i8;
    let mut v87: i64 = 0_i64;
    let mut v88: i64 = 0_i64;
    let mut v89: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a343d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5e770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6905 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5215 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfd355 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cfea45 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9107 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5a44 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee5b51 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ee8961 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eebc18 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eff330 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eff7e3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eff8c5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eff93f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_effaf3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_effb60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_effd31 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_effd46 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_effd9b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f000ba = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f00371 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f00397 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f003a2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f003f5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f01a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f01aaf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f01b58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f01b77 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[v89]), 0_i64])]) != 65535_i64) { 1 } else { 3 };
            }
            1 => {
                let _ = sub_cfd355(&[0_i64]);
                let _ = sub_f003f5(&[a1]);
                return;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v62 = a1;
                let _ = qmemcpy(&[v87, a1, 0_i64]);
                v77 = (a3.wrapping_add(2_i64));
                ptr = a3;
                v76 = (a3 as i128);
                v61 = a2;
                v75 = a2;
                v7 = (v87.wrapping_add(1_i64));
                v8 = (v87.wrapping_add(2_i64));
                let _ = ((v9 as i64), sub_ea9142(&[(0_i64.wrapping_add(2_i64)), 0_i64, 0_i64]));
                let _ = (v84, (v9 as i64));
                let _ = ((v84.wrapping_add(2_i64)), 0_i64);
                let _ = sub_f01b58(&[0_i64, 0_i64]);
                v10 = (v84.wrapping_add(1_i64));
                v11 = ((v84.wrapping_add(2_i64)) as u64);
                v58 = (v84.wrapping_add(1_i64));
                _pc = if (v8 == 0_i64) { 4 } else { 6 };
            }
            4 => {
                _pc = 25;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v59 = (v84.wrapping_add(2_i64));
                v12 = (((v84.wrapping_add(2_i64)).wrapping_shl((6_i64 as u32))).wrapping_add(((v84.wrapping_add(1_i64)).wrapping_add(57_i64))));
                v55 = (v8.wrapping_neg());
                v13 = 0_i64;
                _pc = 7;
            }
            7 => {
                v14 = sub_cd54ad(&[(0_i64.wrapping_add(224_i64))]);
                _pc = if (v14 != 0_i64) { 8 } else { 9 };
            }
            8 => {
                v17 = v14;
                v18 = ((v15 as i64) as u64);
                let _ = sub_a5e770(&[0_i64]);
                v19 = sub_a343d0(&[0_i64, 0_i64]);
                _pc = 10;
            }
            9 => {
                v19 = 0_i64;
                _pc = 10;
            }
            10 => {
                let _ = ((v68 as i64), v19);
                v20 = (v7.wrapping_add(208_i64));
                v21 = (v7.wrapping_add(216_i64));
                _pc = if (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) != 0_i64) { 11 } else { 15 };
            }
            11 => {
                v22 = v55;
                _pc = if (v19 == 0_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 17;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 20;
            }
            15 => {
                v23 = (sub_cf5215(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
                v22 = v55;
                _pc = if ((v19 == 0_i64) && ((v23 as i64) != 0_i64)) { 16 } else { 19 };
            }
            16 => {
                _pc = 17;
            }
            17 => {
                v24 = (sub_cd7a40(&[0_i64]) as i8);
                v25 = -2_i64;
                _pc = 23;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v24 = (sub_f01b77(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
                v25 = ((v89.wrapping_add(0_i64)).wrapping_add(0_i64));
                _pc = if (((v89.wrapping_add(0_i64)).wrapping_add(0_i64)) != -2_i64) { 21 } else { 22 };
            }
            21 => {
                let _ = ((v64.wrapping_add(3_i64)), ((v89.wrapping_add(3_i64)).wrapping_add(3_i64)));
                let _ = ((((v64.wrapping_add(0_i64)) as u32) as i64), (((v89.wrapping_add(3_i64)).wrapping_add(2_i64)).wrapping_add(1_i64)));
                v24 = ((v7.wrapping_add(344_i64)) as i8);
                let _ = qmemcpy(&[v88, ((v89.wrapping_add(0_i64)).wrapping_add(1_i64)), 48_i64]);
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                let _ = ((v12.wrapping_sub(57_i64)), v25);
                let _ = qmemcpy(&[(v12.wrapping_sub(49_i64)), v88, 48_i64]);
                let _ = ((v12.wrapping_sub(1_i64)), (v24 as i64));
                v26 = ((v64.wrapping_add(3_i64)) as i32);
                let _ = (v12, (v64.wrapping_add(0_i64)));
                let _ = ((v12.wrapping_add(3_i64)), (v26 as i64));
                v13 = (v13 as i64).wrapping_sub(1_i64) as i64;
                v12 = (v12 as i64).wrapping_add(16_i64);
                v7 = (v7 as i64).wrapping_add(352_i64);
                _pc = if (v22 != v13) { 7 } else { 24 };
            }
            24 => {
                v11 = ((v59.wrapping_sub(v13)) as u64);
                v10 = v58;
                _pc = 25;
            }
            25 => {
                v66 = (v84.wrapping_add(0_i64));
                // field: EntrypointRequest::payload_tag (u8 @ +24)
                v27 = ((v62.wrapping_add(24_i64)) as i128);
                v28 = ((v62.wrapping_add(40_i64)) as i128);
                v70 = ((v62.wrapping_add(56_i64)) as i128);
                v69 = ((v28 as i64) as i128);
                v68 = ((v27 as i64) as i128);
                v65 = ((v10.wrapping_add(((v11 as i64).wrapping_shl((6_i64 as u32))))) as u64);
                v60 = ((v11 as i64) as u64);
                v56 = (((v70 as i64).wrapping_add(1_i64)) as u64);
                _pc = if (((v70 as i64).wrapping_add(1_i64)) < (v11 as i64)) { 26 } else { 27 };
            }
            26 => {
                v11 = (((v70 as i64).wrapping_add(1_i64)) as u64);
                _pc = 27;
            }
            27 => {
                let _ = (((v29 as i64).wrapping_add(0_i64)), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
                v71 = ((v29 as i64) as i128);
                v72 = 0_i64;
                let _ = sub_f01a90(&[0_i64, 0_i64]);
                v30 = v10;
                v63 = v72;
                v31 = (((v71 as i64).wrapping_add(1_i64)).wrapping_add((96_i64.wrapping_mul(v72))));
                i = 0_i64;
                _pc = 28;
            }
            28 => {
                _pc = if ((v11 as i64) != i) { 29 } else { 31 };
            }
            29 => {
                let _ = sub_f01aaf(&[((0_i64.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64]);
                let _ = (((v89.wrapping_add(5_i64)).wrapping_add(1_i64)), i);
                let _ = (((v89.wrapping_add(0_i64)).wrapping_add(0_i64)), -1_i64);
                let _ = qmemcpy(&[v31, v89, 96_i64]);
                v31 = (v31 as i64).wrapping_add(6_i64);
                v30 = (v30 as i64).wrapping_add(64_i64);
                _pc = 28;
            }
            30 => {
                i = (i as i64).wrapping_add(1_i64) as i64;
                _pc = 28;
            }
            31 => {
                v72 = (i.wrapping_add(v63));
                v33 = 0_i64;
                _pc = if ((v60 as i64) >= (v56 as i64)) { 32 } else { 33 };
            }
            32 => {
                v33 = ((v60 as i64).wrapping_sub((v56 as i64)));
                _pc = 33;
            }
            33 => {
                let _ = (((v34 as i64).wrapping_add(0_i64)), sub_ea9142(&[0_i64, 0_i64, 0_i64]));
                v73 = ((v34 as i64) as i128);
                v74 = 0_i64;
                let _ = sub_f01a90(&[0_i64, 0_i64]);
                v35 = v74;
                v36 = v58;
                _pc = if ((v56 as i64) != 0_i64) { 34 } else { 38 };
            }
            34 => {
                _pc = if (((v56 as i64).wrapping_sub(1_i64)) < (v60 as i64)) { 35 } else { 37 };
            }
            35 => {
                v36 = (v58.wrapping_add(((((v56 as i64).wrapping_sub(1_i64)).wrapping_shl((6_i64 as u32))).wrapping_add(64_i64))));
                _pc = 39;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                _pc = 47;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                _pc = if (v36 != (v65 as i64)) { 40 } else { 46 };
            }
            40 => {
                v37 = ((((v65 as i64).wrapping_sub(v36)).wrapping_shr((6_i64 as u32))) as u64);
                v38 = ((v69 as i64) as u64);
                v57 = v74;
                v39 = ((96_i64.wrapping_mul(v74)).wrapping_add(((v73 as i64).wrapping_add(1_i64))));
                v40 = (((v68 as i64).wrapping_add(1_i64)).wrapping_add(64_i64));
                v41 = (0_i64 as u64);
                _pc = 41;
            }
            41 => {
                let _ = sub_f01aaf(&[0_i64, 0_i64]);
                _pc = if ((v41 as i64) >= (v38 as i64)) { 42 } else { 43 };
            }
            42 => {
                let _ = ((v84.wrapping_add(0_i64)), -1_i64);
                _pc = 44;
            }
            43 => {
                let _ = sub_30da80(&[0_i64, ({ let _ = (0_i64, [(v40.wrapping_sub(1_i64))]); 0_i64 }), 0_i64]);
                _pc = 44;
            }
            44 => {
                let _ = qmemcpy(&[((v89.wrapping_add(1_i64)).wrapping_add(1_i64)), v88, 64_i64]);
                let _ = qmemcpy(&[v89, v84, 24_i64]);
                let _ = qmemcpy(&[v39, v89, 88_i64]);
                let _ = (((v39.wrapping_add(5_i64)).wrapping_add(1_i64)), 0_i64);
                v39 = (v39 as i64).wrapping_add(6_i64);
                v40 = (v40 as i64).wrapping_add(9_i64);
                v36 = (v36 as i64).wrapping_add(64_i64);
                _pc = if ((v37 as i64) != (v41 as i64)) { 41 } else { 45 };
            }
            45 => {
                v35 = ((v41 as i64).wrapping_add(v57));
                _pc = 46;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                v74 = v35;
                _pc = if (((v61.wrapping_add(960_i64)) == 2_i64) || ({ let _ = sub_eff330(&[0_i64, (0_i64.wrapping_add(960_i64))]); (((v89.wrapping_add(0_i64)).wrapping_add(0_i64)) == 2_i64) })) { 48 } else { 49 };
            }
            48 => {
                let _ = sub_eff7e3(&[0_i64]);
                _pc = 50;
            }
            49 => {
                let _ = qmemcpy(&[v88, v89, 0_i64]);
                _pc = 50;
            }
            50 => {
                let _ = sub_eff8c5(&[0_i64, 0_i64]);
                _pc = if ((v61.wrapping_add(960_i64)) == 2_i64) { 51 } else { 52 };
            }
            51 => {
                let _ = ((v64.wrapping_add(0_i64)), -1_i64);
                _pc = 53;
            }
            52 => {
                let _ = sub_30da80(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v61.wrapping_add(1288_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v61.wrapping_add(1296_i64))]); 0_i64 })]);
                _pc = 53;
            }
            53 => {
                let _ = sub_eff93f(&[0_i64, 0_i64, (0_i64.wrapping_add(50_i64)), (0_i64.wrapping_add(51_i64))]);
                let _ = sub_effaf3(&[((0_i64.wrapping_add(1_i64)).wrapping_add(1_i64)), 0_i64]);
                let _ = sub_effb60(&[((0_i64.wrapping_add(19_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(53_i64)), (0_i64.wrapping_add(54_i64))]);
                let _ = sub_eff93f(&[0_i64, 0_i64, (0_i64.wrapping_add(62_i64)), (0_i64.wrapping_add(63_i64))]);
                let _ = sub_effaf3(&[(0_i64.wrapping_add(3_i64)), 0_i64]);
                let _ = sub_eff93f(&[0_i64, 0_i64, (0_i64.wrapping_add(65_i64)), (0_i64.wrapping_add(66_i64))]);
                let _ = sub_effaf3(&[((0_i64.wrapping_add(4_i64)).wrapping_add(1_i64)), 0_i64]);
                let _ = sub_effd31(&[(0_i64.wrapping_add(9_i64)), (0_i64.wrapping_add(71_i64)), (0_i64.wrapping_add(72_i64)), 0_i64, 0_i64]);
                let _ = sub_effd31(&[((0_i64.wrapping_add(10_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(74_i64)), (0_i64.wrapping_add(75_i64)), 0_i64, 0_i64]);
                let _ = sub_effb60(&[((0_i64.wrapping_add(21_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(98_i64)), (0_i64.wrapping_add(99_i64))]);
                let _ = sub_30da80(&[(0_i64.wrapping_add(12_i64)), (0_i64.wrapping_add(77_i64)), (0_i64.wrapping_add(78_i64))]);
                let _ = sub_effb60(&[((0_i64.wrapping_add(23_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(116_i64)), (0_i64.wrapping_add(117_i64))]);
                let _ = sub_effd31(&[((0_i64.wrapping_add(13_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(80_i64)), (0_i64.wrapping_add(81_i64)), 0_i64, 0_i64]);
                let _ = sub_effd31(&[(0_i64.wrapping_add(15_i64)), (0_i64.wrapping_add(83_i64)), (0_i64.wrapping_add(84_i64)), 0_i64, 0_i64]);
                let _ = sub_effd31(&[((0_i64.wrapping_add(16_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(86_i64)), (0_i64.wrapping_add(87_i64)), 0_i64, 0_i64]);
                let _ = sub_effb60(&[((0_i64.wrapping_add(25_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(89_i64)), (0_i64.wrapping_add(90_i64))]);
                let _ = sub_effb60(&[((0_i64.wrapping_add(27_i64)).wrapping_add(1_i64)), (0_i64.wrapping_add(107_i64)), (0_i64.wrapping_add(108_i64))]);
                v42 = (sub_effd46(&[0_i64]) as f64);
                let _ = qmemcpy(&[v89, v83, 24_i64]);
                let _ = qmemcpy(&[(v89.wrapping_add(18_i64)), v64, 24_i64]);
                let _ = (((v89.wrapping_add(29_i64)).wrapping_add(1_i64)), 0_i64);
                let _ = (((v89.wrapping_add(30_i64)).wrapping_add(0_i64)), 51_i64);
                let _ = ((v89.wrapping_add(6_i64)), (v71 as i64));
                let _ = (((v89.wrapping_add(7_i64)).wrapping_add(0_i64)), v72);
                let _ = (((v89.wrapping_add(7_i64)).wrapping_add(8_i64)), (v73 as i64));
                let _ = (((v89.wrapping_add(8_i64)).wrapping_add(1_i64)), v74);
                let _ = (((v89.wrapping_add(30_i64)).wrapping_add(1_i64)), (v42 as i64));
                let _ = sub_30da80(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
                let _ = ((v81 as i64), 0_i64);
                v82 = 0_i64;
                let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
                let _ = sub_eba294(&[0_i64, 0_i64, 0_i64]);
                _pc = if ((((v84.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 54 } else { 55 };
            }
            54 => {
                let _ = ((v64.wrapping_add(0_i64)), (v84.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 55;
            }
            55 => {
                let _ = qmemcpy(&[v64, v84, 0_i64]);
                let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_cd7806(&[0_i64]);
                let _ = ((v84.wrapping_add(1_i64)), (v81 as i64));
                let _ = ((v84.wrapping_add(3_i64)), v82);
                let _ = ((((v84.wrapping_add(0_i64)) as u8) as i64), 5_i64);
                let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v61.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v61.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
                let _ = ((v64.wrapping_add(0_i64)), v78);
                let _ = ((v64.wrapping_add(1_i64)), 0_i64);
                let _ = sub_eacd58(&[0_i64, 0_i64]);
                v43 = (v84.wrapping_add(1_i64));
                v44 = (v84.wrapping_add(2_i64));
                v49 = sub_eebc18(&[0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_effd9b(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
                v50 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[v50, v89, 496_i64]);
                v51 = (v61.wrapping_add(936_i64));
                let _ = ((v61.wrapping_add(936_i64)), (v51.wrapping_add(1_i64)));
                v52 = sub_ea9107(&[0_i64, 0_i64]);
                let _ = (v52, _mm_loadu_si128(&[((v69 as i64).wrapping_add(8_i64))]));
                v53 = sub_ee5a44(&[(0_i64.wrapping_add(888_i64)), 0_i64, 0_i64, 0_i64]);
                let _ = sub_ee5b51(&[0_i64, 0_i64]);
                v85 = v51;
                let _ = ((((v84.wrapping_add(0_i64)) as u8) as i64), 11_i64);
                let _ = ((v84.wrapping_add(1_i64)), v50);
                v86 = (1_i64 as i8);
                let _ = sub_ee8961(&[(0_i64.wrapping_add(808_i64))]);
                let _ = sub_3f795d(&[0_i64, 0_i64]);
                let _ = sub_f000ba(&[0_i64]);
                let _ = sub_f00371(&[0_i64, 0_i64]);
                let _ = sub_f00397(&[0_i64, 0_i64]);
                let _ = sub_f003a2(&[0_i64]);
                let _ = sub_cd6905(&[0_i64]);
                let _ = sub_cfea45(&[0_i64]);
                let _ = free(&[ptr]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0xcf9dc1 | size=292B | source=crates/kr-services/src/seasonal.rs:379
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cf9dc1(mut a1: i64, mut a2: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7806 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eadb57 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba294 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ef8e70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eff8c5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v7;
    // field: EntrypointRequest::payload_arg (u64 @ +32)
    v2 = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a2.wrapping_add(8_i64))]); 0_i64 });
    let _ = sub_eff8c5(&[0_i64, 0_i64]);
    let _ = ((v5 as i64), 0_i64);
    v6 = 0_i64;
    let _ = sub_ea90c1(&[0_i64, 0_i64, 0_i64]);
    v3 = (v8.wrapping_add(1_i64));
    let _ = sub_eba294(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
    if ((0_i64.wrapping_add(0_i64)) == -1_i64) {
        let _ = (((v10.wrapping_add(0_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
        let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
    }
    let _ = ((v10.wrapping_add(0_i64)), 0_i64);
    let _ = sub_eadb57(&[0_i64, 0_i64, 0_i64, 0_i64]);
    let _ = sub_cd7806(&[0_i64]);
    let _ = ((0_i64.wrapping_add(1_i64)), (v5 as i64));
    let _ = ((0_i64.wrapping_add(3_i64)), v6);
    let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
    let _ = sub_ef8e70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v2.wrapping_add(5616_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v2.wrapping_add(5624_i64))]); 0_i64 }), 0_i64, 0_i64, 0_i64]);
    return sub_3f795d(&[(0_i64.wrapping_add(0_i64)), 0_i64]);
    0_i64
}

// evidence=ida-playable | addr=0xefe828 | size=96B | source=crates/kr-services/src/seasonal.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efe828(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v4: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_f00f9a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if (((a2.wrapping_add(960_i64)) == 2_i64) || ({ let _ = ({ result = sub_f00f9a(&[(v4 as i64), (a2.wrapping_add(1960_i64)), (a2.wrapping_add(1968_i64))]); (result as i64) }); ((v4 as i64) == -1_i64) })) {
        let _ = (a1, 0_i64);
        let _ = ((a1.wrapping_add(1_i64)), 8_i64);
        let _ = ((a1.wrapping_add(2_i64)), 0_i64);
    } else {
        result = v5;
        let _ = ((a1.wrapping_add(2_i64)), v5);
        let _ = (a1, (v4 as i64));
    }
    return result;
    0_i64
}

// evidence=ida-playable | addr=0xefe888 | size=5B | source=crates/kr-services/src/seasonal.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_efe888() -> i64 {
    #[allow(non_snake_case)] let sub_f003f5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    return sub_f003f5(&[]);
    0_i64
}
