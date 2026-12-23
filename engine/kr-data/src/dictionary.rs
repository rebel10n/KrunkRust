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
pub fn sub_a2bca0(mut a1: i64) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a0c32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1ec40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (0_i64 != 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_1a0c32(&[]);
                _pc = 2;
            }
            2 => {
                v9 = (0_i64 as i128);
                v10 = (0_i64 as i128);
                v11 = (0_i64 as i128);
                let _ = sub_9e14d0(&[0_i64, 0_i64]);
                _pc = if (v6 == 255_i64) { 3 } else { 5 };
            }
            3 => {
                v5 = v7;
                _pc = 7;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                let _ = ((v12.wrapping_add(0_i64)), v6);
                v13 = ((v8 as i64) as i128);
                let _ = ((v12.wrapping_add(1_i64)), v7);
                let _ = sub_a1ec40(&[0_i64, 0_i64]);
                let _ = sub_9e0100(&[0_i64]);
                _pc = if ((v9 as i64) == -1_i64) { 6 } else { 8 };
            }
            6 => {
                v5 = ((v9 as i64).wrapping_add(1_i64));
                _pc = 7;
            }
            7 => {
                v6 = v5;
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                v2 = ((v9 as i64) as i128);
                v3 = ((v10 as i64) as i128);
                let _ = ((a1.wrapping_add(2_i64)), (v11 as i64));
                let _ = ((a1.wrapping_add(1_i64)), (v3 as i64));
                let _ = (a1, (v2 as i64));
                return a1;
            }
            9 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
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
