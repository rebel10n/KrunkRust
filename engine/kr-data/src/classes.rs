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
pub fn sub_a307f0(mut a1: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a0e18 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1b020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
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
                let _ = sub_1a0e18(&[]);
                _pc = 2;
            }
            2 => {
                v7 = (0_i64 as i128);
                v8 = (0_i64 as i128);
                v9 = (0_i64 as i128);
                let _ = sub_9e14d0(&[0_i64, 0_i64]);
                _pc = if (v4 == 255_i64) { 3 } else { 5 };
            }
            3 => {
                v3 = v5;
                _pc = 7;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                let _ = ((v10.wrapping_add(0_i64)), v4);
                v11 = ((v6 as i64) as i128);
                let _ = ((v10.wrapping_add(1_i64)), v5);
                let _ = sub_a1b020(&[0_i64, 0_i64]);
                let _ = sub_9e0100(&[0_i64]);
                _pc = if ((v7 as i64) == -1_i64) { 6 } else { 8 };
            }
            6 => {
                v3 = ((v7 as i64).wrapping_add(1_i64));
                _pc = 7;
            }
            7 => {
                v4 = v3;
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                let _ = ((a1.wrapping_add(16_i64)), (v8 as i64));
                let _ = (a1, (v7 as i64));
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

// evidence=ida-playable | addr=0xa6fd90 | size=486B | source=crates/kr-data/src/classes.rs:30
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a6fd90(mut a1: i64) -> i64 {
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v13: f64 = 0.0_f64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a329d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a25b08 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6ff80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v14;
                // __m256i v15;
                _pc = if (0_i64 != 0_i64) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_1a329d(&[]);
                _pc = 2;
            }
            2 => {
                let _ = (0_i64, 0_i64);
                let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
                v16 = (0_i64 as i128);
                let _ = sub_9e14d0(&[0_i64, 0_i64]);
                _pc = if (((0_i64.wrapping_add(0_i64)) == -1_i64) || ({ let _ = ({ let _ = (v17.wrapping_add(0_i64)); 0_i64 }); ({ let _ = sub_a25b08(&[0_i64, 0_i64]); ({ let _ = sub_9e0100(&[0_i64]); ((0_i64.wrapping_add(0_i64)) == -1_i64) }) }) })) { 3 } else { 4 };
            }
            3 => {
                let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 4;
            }
            4 => {
                let _ = (0_i64, 0_i64);
                v2 = 8_i64;
                _pc = if (((0_i64.wrapping_add(0_i64)) != 4_i64) || ({ let _ = ({ v3 = (0_i64.wrapping_add(3_i64)); (v3 as i64) }); ((0_i64.wrapping_add(3_i64)) == 0_i64) })) { 5 } else { 8 };
            }
            5 => {
                v3 = 0_i64;
                _pc = 6;
            }
            6 => {
                let _ = (a1, v3);
                let _ = ((a1.wrapping_add(1_i64)), v2);
                let _ = ((a1.wrapping_add(2_i64)), v3);
                let _ = sub_9e0100(&[0_i64]);
                return a1;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v4 = (0_i64.wrapping_add(2_i64));
                v5 = malloc(&[(0_i64.wrapping_mul((0_i64.wrapping_add(3_i64))))]);
                _pc = if (v5 != 0_i64) { 9 } else { 18 };
            }
            9 => {
                v2 = v5;
                v6 = (v5.wrapping_add(8_i64));
                v7 = (v4.wrapping_add(24_i64));
                v8 = 0_i64;
                _pc = 10;
            }
            10 => {
                v10 = (0_i64 as i128);
                _pc = if (((v7.wrapping_sub(24_i64)) == 5_i64) && (v7 != 0_i64)) { 11 } else { 14 };
            }
            11 => {
                v11 = (v7.wrapping_sub(2_i64));
                _pc = if (v11 == 0_i64) { 12 } else { 13 };
            }
            12 => {
                let _ = sub_1726b0(&[0_i64]);
                _pc = 13;
            }
            13 => {
                let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (0_i64, [(v7.wrapping_sub(1_i64))]); 0_i64 })]);
                v9 = (0_i64.wrapping_add(0_i64));
                v10 = ((0_i64.wrapping_add(1_i64)) as i128);
                _pc = 15;
            }
            14 => {
                v9 = 0_i64;
                _pc = 15;
            }
            15 => {
                let _ = ((v6.wrapping_sub(1_i64)), v9);
                let _ = (v6, (v10 as i64));
                v8 = (v8 as i64).wrapping_add(1_i64) as i64;
                v6 = (v6.wrapping_add(24_i64));
                v7 = (v7 as i64).wrapping_add(4_i64);
                _pc = if (v3 != v8) { 10 } else { 16 };
            }
            16 => {
                _pc = 6;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v13 = (sub_16c973(&[0_i64, (0_i64.wrapping_mul(v3))]) as f64);
                return sub_a6ff80(&[0_i64]);
            }
            19 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
