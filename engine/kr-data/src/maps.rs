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
pub fn sub_a302d0(mut a1: i64) -> i64 {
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
    #[allow(non_snake_case)] let sub_1a0d76 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1da90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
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
                let _ = sub_1a0d76(&[]);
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
                let _ = sub_a1da90(&[0_i64, 0_i64]);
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
