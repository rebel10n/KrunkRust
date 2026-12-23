// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/weapons.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/weapons.json, ../assets/data/upgrade_weapons.json

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `WeaponTable` (`kr-data::weapons`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct WeaponTable {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0xa309f0 | size=311B | source=crates/kr-data/src/weapons.rs:19
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a309f0(mut a1: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v4: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a0e69 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a23f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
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
                let _ = sub_1a0e69(&[]);
                _pc = 2;
            }
            2 => {
                v12 = (0_i64 as i128);
                v13 = (0_i64 as i128);
                v14 = (0_i64 as i128);
                let _ = sub_9e14d0(&[0_i64, 0_i64]);
                _pc = if (v7 == 255_i64) { 3 } else { 5 };
            }
            3 => {
                v6 = v8;
                _pc = 7;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                let _ = ((v10.wrapping_add(0_i64)), v7);
                v11 = ((v9 as i64) as i128);
                let _ = ((v10.wrapping_add(1_i64)), v8);
                let _ = sub_a23f60(&[0_i64, 0_i64]);
                let _ = sub_9e0100(&[0_i64]);
                _pc = if ((v12 as i64) == -1_i64) { 6 } else { 8 };
            }
            6 => {
                v6 = ((v12 as i64).wrapping_add(1_i64));
                _pc = 7;
            }
            7 => {
                v7 = v6;
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                let _ = ((a1.wrapping_add(5_i64)), (v17 as i64));
                let _ = ((a1.wrapping_add(4_i64)), (v16 as i64));
                v2 = ((v12 as i64) as i128);
                v3 = ((v13 as i64) as i128);
                v4 = ((v14 as i64) as i128);
                let _ = ((a1.wrapping_add(3_i64)), (v15 as i64));
                let _ = ((a1.wrapping_add(2_i64)), (v4 as i64));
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

// evidence=ida-playable | addr=0xa701f0 | size=311B | source=crates/kr-data/src/weapons.rs:20
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a701f0(mut a1: i64) -> i64 {
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v2: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v4: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a333f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a23f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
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
                let _ = sub_1a333f(&[]);
                _pc = 2;
            }
            2 => {
                v12 = (0_i64 as i128);
                v13 = (0_i64 as i128);
                v14 = (0_i64 as i128);
                let _ = sub_9e14d0(&[0_i64, 0_i64]);
                _pc = if (v7 == 255_i64) { 3 } else { 5 };
            }
            3 => {
                v6 = v8;
                _pc = 7;
            }
            4 => {
                _pc = 5;
            }
            5 => {
                let _ = ((v10.wrapping_add(0_i64)), v7);
                v11 = ((v9 as i64) as i128);
                let _ = ((v10.wrapping_add(1_i64)), v8);
                let _ = sub_a23f60(&[0_i64, 0_i64]);
                let _ = sub_9e0100(&[0_i64]);
                _pc = if ((v12 as i64) == -1_i64) { 6 } else { 8 };
            }
            6 => {
                v6 = ((v12 as i64).wrapping_add(1_i64));
                _pc = 7;
            }
            7 => {
                v7 = v6;
                let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
                _pc = 8;
            }
            8 => {
                let _ = ((a1.wrapping_add(5_i64)), (v17 as i64));
                let _ = ((a1.wrapping_add(4_i64)), (v16 as i64));
                v2 = ((v12 as i64) as i128);
                v3 = ((v13 as i64) as i128);
                v4 = ((v14 as i64) as i128);
                let _ = ((a1.wrapping_add(3_i64)), (v15 as i64));
                let _ = ((a1.wrapping_add(2_i64)), (v4 as i64));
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

// split-locals | addr=0xa70a30 | source=crates/kr-data/src/weapons.rs:95 | blocks=82 | chunks=3
#[allow(dead_code)]
struct LocalsA70A30 {
    a1: i64,
    v10: i64,
    v11: i32,
    v12: i8,
    v13: i64,
    v14: i64,
    v15: i64,
    v17: i64,
    v18: i8,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i128,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v33: i128,
    v34: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v5: i64,
    v6: i64,
    v7: i64,
    v8: u64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xa70a30 | source=crates/kr-data/src/weapons.rs:95 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70a30_part0(l: &mut LocalsA70A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a33e1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a25b08 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v32;
            // __m256i v35;
            // __m256i v36;
            return Some(if (0_i64 != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_1a33e1(&[]);
            return Some(2);
        }
        2 => {
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v33 = (0_i64 as i128);
            let _ = sub_9e14d0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 3 } else { 5 });
        }
        3 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(8);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v39 = l.a1;
            let _ = (0_i64, 0_i64);
            let _ = sub_a25b08(&[0_i64, 0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 6 } else { 9 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(8);
        }
        8 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v31);
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(9);
        }
        9 => {
            let _ = (0_i64, 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 10 } else { 77 });
        }
        10 => {
            l.v2 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 11 } else { 76 });
        }
        11 => {
            l.v37 = (0_i64.wrapping_add(2_i64));
            l.v3 = 0_i64;
            return Some(12);
        }
        12 => {
            l.v4 = (l.v2.wrapping_add(360_i64));
            l.v34 = l.v2;
            l.v38 = (l.v2.wrapping_add(626_i64));
            l.v5 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v38))));
            l.v6 = -1_i64;
            return Some(13);
        }
        13 => {
            return Some(if (l.v5 == 0_i64) { 14 } else { 20 });
        }
        14 => {
            l.v6 = l.v38;
            return Some(15);
        }
        15 => {
            return Some(if (l.v37 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(78);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v37 = (l.v37 as i64).wrapping_sub(1_i64) as i64;
            l.v2 = (l.v34.wrapping_add(((8_i64.wrapping_mul(l.v6)).wrapping_add(632_i64))));
            return Some(12);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v7 = (l.v4.wrapping_add(24_i64));
            l.v8 = ((l.v4.wrapping_add(16_i64)) as u64);
            l.v9 = (((l.v8 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v8 as i64) >= 4_i64) { 21 } else { 22 });
        }
        21 => {
            l.v8 = (4_i64 as u64);
            return Some(22);
        }
        22 => {
            l.v10 = ((l.v9 as i64).wrapping_neg());
            l.v11 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v4.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v11 as i64) != 0_i64) { 23 } else { 24 });
        }
        23 => {
            l.v10 = (l.v11 as i64);
            return Some(24);
        }
        24 => {
            l.v12 = (((if (l.v10 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v10 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v6 = (l.v6 as i64).wrapping_add(1_i64) as i64;
            l.v5 = (l.v5 as i64).wrapping_sub(24_i64);
            l.v4 = l.v7;
            return Some(if ((l.v12 as i64) == 1_i64) { 13 } else { 25 });
        }
        25 => {
            return Some(if ((l.v12 as i64) != 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(15);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v17 = (l.v34.wrapping_add((32_i64.wrapping_mul(l.v6))));
            l.v18 = (l.v17 as i8);
            return Some(match l.v17 {
                0_i64 => 30, /* unrecovered variant at 0xa70a30 */
                1_i64 => 32, /* unrecovered variant at 0xa70a30 */
                2_i64 => 35, /* unrecovered variant at 0xa70a30 */
                3_i64 => 37, /* unrecovered variant at 0xa70a30 */
                4_i64 => 47, /* unrecovered variant at 0xa70a30 */
                5_i64 => 66, /* unrecovered variant at 0xa70a30 */
                _ => 74, /* unrecovered default arm at 0xa70a30 */
            });
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v17.wrapping_add(1_i64)));
            return Some(33);
        }
        33 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v17.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v3 = (l.v17.wrapping_add(24_i64));
            return Some(if (l.v3 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            l.v29 = 1_i64;
            return Some(42);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xa70a30 | source=crates/kr-data/src/weapons.rs:95 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70a30_part1(l: &mut LocalsA70A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v27 = (l.v17.wrapping_add(16_i64));
            l.v28 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(if (l.v28 != 0_i64) { 41 } else { 44 });
        }
        41 => {
            l.v29 = l.v28;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(42);
        }
        42 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v3);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v29);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v3);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(74);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_a1bcf0(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(24_i64))]); 0_i64 })]);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            l.v14 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(79);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v19 = (0_i64.wrapping_add(2_i64));
            l.v20 = malloc(&[(0_i64.wrapping_mul((0_i64.wrapping_add(3_i64))))]);
            return Some(if (l.v20 != 0_i64) { 51 } else { 64 });
        }
        51 => {
            l.v13 = l.v20;
            l.v21 = (l.v20.wrapping_add(8_i64));
            l.v22 = (l.v19.wrapping_add(24_i64));
            l.v23 = 0_i64;
            return Some(52);
        }
        52 => {
            return Some(if true { 53 } else { 63 });
        }
        53 => {
            l.v25 = (0_i64 as i128);
            return Some(if (((l.v22.wrapping_sub(24_i64)) == 5_i64) && (l.v22 != 0_i64)) { 54 } else { 58 });
        }
        54 => {
            l.v26 = (l.v22.wrapping_sub(2_i64));
            return Some(if (l.v26 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(69);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (0_i64, [(l.v22.wrapping_sub(1_i64))]); 0_i64 })]);
            l.v24 = (0_i64.wrapping_add(0_i64));
            l.v25 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(59);
        }
        58 => {
            l.v24 = 0_i64;
            return Some(59);
        }
        59 => {
            let _ = ((l.v21.wrapping_sub(1_i64)), l.v24);
            let _ = (l.v21, (l.v25 as i64));
            l.v23 = (l.v23 as i64).wrapping_add(1_i64) as i64;
            l.v21 = (l.v21.wrapping_add(24_i64));
            l.v22 = (l.v22 as i64).wrapping_add(4_i64);
            return Some(if (l.v14 == l.v23) { 60 } else { 62 });
        }
        60 => {
            return Some(80);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(52);
        }
        63 => {
            return Some(64);
        }
        64 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul(l.v14))]);
            return Some(45);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if ((l.v17.wrapping_add(24_i64)) != 0_i64) { 67 } else { 71 });
        }
        67 => {
            l.v30 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v30 == 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(70);
        }
        70 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(16_i64))]); 0_i64 })]);
            return Some(72);
        }
        71 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(72);
        }
        72 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(7);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(79);
        }
        79 => {
            l.v13 = 8_i64;
            l.v14 = 0_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xa70a30 | source=crates/kr-data/src/weapons.rs:95 | blocks=80..82
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70a30_part2(l: &mut LocalsA70A30, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v15 = l.v39;
            let _ = (l.v39, l.v14);
            let _ = ((l.v15.wrapping_add(1_i64)), l.v13);
            let _ = ((l.v15.wrapping_add(2_i64)), l.v14);
            let _ = sub_9e0100(&[0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            l._ret = l.v15;
            return None;
        }
        81 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa70a30 | size=1063B | source=crates/kr-data/src/weapons.rs:95
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a70a30(mut a1: i64) -> i64 {
    let mut l = LocalsA70A30 {
        a1,
        v10: 0_i64,
        v11: 0_i32,
        v12: 0_i8,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v17: 0_i64,
        v18: 0_i8,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i128,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_u64,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a70a30_part0(&mut l, _pc),
            1 => sub_a70a30_part1(&mut l, _pc),
            2 => sub_a70a30_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xa70600 | source=crates/kr-data/src/weapons.rs:96 | blocks=82 | chunks=3
#[allow(dead_code)]
struct LocalsA70600 {
    a1: i64,
    v10: i64,
    v11: i32,
    v12: i8,
    v13: i64,
    v14: i64,
    v15: i64,
    v17: i64,
    v18: i8,
    v19: i64,
    v2: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i128,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v33: i128,
    v34: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v5: i64,
    v6: i64,
    v7: i64,
    v8: u64,
    v9: u64,
    _ret: i64,
}

// split-helper 1/3 | addr=0xa70600 | source=crates/kr-data/src/weapons.rs:96 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70600_part0(l: &mut LocalsA70600, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a3390 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a25b08 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v32;
            // __m256i v35;
            // __m256i v36;
            return Some(if (0_i64 != 0_i64) { 1 } else { 2 });
        }
        1 => {
            let _ = sub_1a3390(&[]);
            return Some(2);
        }
        2 => {
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v33 = (0_i64 as i128);
            let _ = sub_9e14d0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 3 } else { 5 });
        }
        3 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(8);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v39 = l.a1;
            let _ = (0_i64, 0_i64);
            let _ = sub_a25b08(&[0_i64, 0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 6 } else { 9 });
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v31 = (0_i64.wrapping_add(1_i64));
            return Some(8);
        }
        8 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v31);
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(9);
        }
        9 => {
            let _ = (0_i64, 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 10 } else { 77 });
        }
        10 => {
            l.v2 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 11 } else { 76 });
        }
        11 => {
            l.v37 = (0_i64.wrapping_add(2_i64));
            l.v3 = 0_i64;
            return Some(12);
        }
        12 => {
            l.v4 = (l.v2.wrapping_add(360_i64));
            l.v34 = l.v2;
            l.v38 = (l.v2.wrapping_add(626_i64));
            l.v5 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v38))));
            l.v6 = -1_i64;
            return Some(13);
        }
        13 => {
            return Some(if (l.v5 == 0_i64) { 14 } else { 20 });
        }
        14 => {
            l.v6 = l.v38;
            return Some(15);
        }
        15 => {
            return Some(if (l.v37 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(78);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v37 = (l.v37 as i64).wrapping_sub(1_i64) as i64;
            l.v2 = (l.v34.wrapping_add(((8_i64.wrapping_mul(l.v6)).wrapping_add(632_i64))));
            return Some(12);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v7 = (l.v4.wrapping_add(24_i64));
            l.v8 = ((l.v4.wrapping_add(16_i64)) as u64);
            l.v9 = (((l.v8 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v8 as i64) >= 4_i64) { 21 } else { 22 });
        }
        21 => {
            l.v8 = (4_i64 as u64);
            return Some(22);
        }
        22 => {
            l.v10 = ((l.v9 as i64).wrapping_neg());
            l.v11 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v4.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v11 as i64) != 0_i64) { 23 } else { 24 });
        }
        23 => {
            l.v10 = (l.v11 as i64);
            return Some(24);
        }
        24 => {
            l.v12 = (((if (l.v10 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v10 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v6 = (l.v6 as i64).wrapping_add(1_i64) as i64;
            l.v5 = (l.v5 as i64).wrapping_sub(24_i64);
            l.v4 = l.v7;
            return Some(if ((l.v12 as i64) == 1_i64) { 13 } else { 25 });
        }
        25 => {
            return Some(if ((l.v12 as i64) != 0_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(15);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v17 = (l.v34.wrapping_add((32_i64.wrapping_mul(l.v6))));
            l.v18 = (l.v17 as i8);
            return Some(match l.v17 {
                0_i64 => 30, /* unrecovered variant at 0xa70600 */
                1_i64 => 32, /* unrecovered variant at 0xa70600 */
                2_i64 => 35, /* unrecovered variant at 0xa70600 */
                3_i64 => 37, /* unrecovered variant at 0xa70600 */
                4_i64 => 47, /* unrecovered variant at 0xa70600 */
                5_i64 => 66, /* unrecovered variant at 0xa70600 */
                _ => 74, /* unrecovered default arm at 0xa70600 */
            });
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(33);
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v17.wrapping_add(1_i64)));
            return Some(33);
        }
        33 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v17.wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v3 = (l.v17.wrapping_add(24_i64));
            return Some(if (l.v3 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            l.v29 = 1_i64;
            return Some(42);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/3 | addr=0xa70600 | source=crates/kr-data/src/weapons.rs:96 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70600_part1(l: &mut LocalsA70600, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v27 = (l.v17.wrapping_add(16_i64));
            l.v28 = malloc(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(if (l.v28 != 0_i64) { 41 } else { 44 });
        }
        41 => {
            l.v29 = l.v28;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(42);
        }
        42 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v3);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v29);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v3);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(74);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = sub_a1bcf0(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(24_i64))]); 0_i64 })]);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            l.v14 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(79);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v19 = (0_i64.wrapping_add(2_i64));
            l.v20 = malloc(&[(0_i64.wrapping_mul((0_i64.wrapping_add(3_i64))))]);
            return Some(if (l.v20 != 0_i64) { 51 } else { 64 });
        }
        51 => {
            l.v13 = l.v20;
            l.v21 = (l.v20.wrapping_add(8_i64));
            l.v22 = (l.v19.wrapping_add(24_i64));
            l.v23 = 0_i64;
            return Some(52);
        }
        52 => {
            return Some(if true { 53 } else { 63 });
        }
        53 => {
            l.v25 = (0_i64 as i128);
            return Some(if (((l.v22.wrapping_sub(24_i64)) == 5_i64) && (l.v22 != 0_i64)) { 54 } else { 58 });
        }
        54 => {
            l.v26 = (l.v22.wrapping_sub(2_i64));
            return Some(if (l.v26 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(69);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (0_i64, [(l.v22.wrapping_sub(1_i64))]); 0_i64 })]);
            l.v24 = (0_i64.wrapping_add(0_i64));
            l.v25 = ((0_i64.wrapping_add(1_i64)) as i128);
            return Some(59);
        }
        58 => {
            l.v24 = 0_i64;
            return Some(59);
        }
        59 => {
            let _ = ((l.v21.wrapping_sub(1_i64)), l.v24);
            let _ = (l.v21, (l.v25 as i64));
            l.v23 = (l.v23 as i64).wrapping_add(1_i64) as i64;
            l.v21 = (l.v21.wrapping_add(24_i64));
            l.v22 = (l.v22 as i64).wrapping_add(4_i64);
            return Some(if (l.v14 == l.v23) { 60 } else { 62 });
        }
        60 => {
            return Some(80);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(52);
        }
        63 => {
            return Some(64);
        }
        64 => {
            let _ = sub_16c973(&[0_i64, (0_i64.wrapping_mul(l.v14))]);
            return Some(45);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if ((l.v17.wrapping_add(24_i64)) != 0_i64) { 67 } else { 71 });
        }
        67 => {
            l.v30 = (l.v17.wrapping_add(8_i64));
            return Some(if (l.v30 == 0_i64) { 68 } else { 70 });
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(70);
        }
        70 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v17.wrapping_add(16_i64))]); 0_i64 })]);
            return Some(72);
        }
        71 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(72);
        }
        72 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v18 as i64));
            return Some(79);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(7);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(78);
        }
        78 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            return Some(79);
        }
        79 => {
            l.v13 = 8_i64;
            l.v14 = 0_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/3 | addr=0xa70600 | source=crates/kr-data/src/weapons.rs:96 | blocks=80..82
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a70600_part2(l: &mut LocalsA70600, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v15 = l.v39;
            let _ = (l.v39, l.v14);
            let _ = ((l.v15.wrapping_add(1_i64)), l.v13);
            let _ = ((l.v15.wrapping_add(2_i64)), l.v14);
            let _ = sub_9e0100(&[0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            l._ret = l.v15;
            return None;
        }
        81 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa70600 | size=1063B | source=crates/kr-data/src/weapons.rs:96
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a70600(mut a1: i64) -> i64 {
    let mut l = LocalsA70600 {
        a1,
        v10: 0_i64,
        v11: 0_i32,
        v12: 0_i8,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v17: 0_i64,
        v18: 0_i8,
        v19: 0_i64,
        v2: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i128,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_u64,
        v9: 0_u64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a70600_part0(&mut l, _pc),
            1 => sub_a70600_part1(&mut l, _pc),
            2 => sub_a70600_part2(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xa70330 | size=127B | source=crates/kr-data/src/weapons.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a70330(mut a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b5ad10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v1 = a1;
    let _ = (a1, 0_i64);
    if (v1 == 0_i64) {
        let _ = sub_1726b0(&[0_i64]);
    }
    v2 = sub_b5ad10(&[0_i64, 25_i64, 0_i64, 29_i64, 0_i64, 35_i64]);
    let _ = sub_34ea90(&[v6, v2, v3]);
    result = 0_i64;
    if ((v6.wrapping_add(0_i64)) == 0_i64) {
        result = v8;
    }
    v5 = 1_i64;
    if ((v6.wrapping_add(0_i64)) == 0_i64) {
        v5 = v7;
    }
    let _ = (v1, v5);
    let _ = ((v1.wrapping_add(1_i64)), result);
    return result;
    0_i64
}

// evidence=ida-playable | addr=0xa703b0 | size=127B | source=crates/kr-data/src/weapons.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a703b0(mut a1: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v1: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ea90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b5ad10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v1 = a1;
    let _ = (a1, 0_i64);
    if (v1 == 0_i64) {
        let _ = sub_1726b0(&[0_i64]);
    }
    v2 = sub_b5ad10(&[0_i64, 25_i64, 0_i64, 29_i64, 0_i64, 35_i64]);
    let _ = sub_34ea90(&[v6, v2, v3]);
    result = 0_i64;
    if ((v6.wrapping_add(0_i64)) == 0_i64) {
        result = v8;
    }
    v5 = 1_i64;
    if ((v6.wrapping_add(0_i64)) == 0_i64) {
        v5 = v7;
    }
    let _ = (v1, v5);
    let _ = ((v1.wrapping_add(1_i64)), result);
    return result;
    0_i64
}

// evidence=ida-playable | addr=0xa70430 | size=459B | source=crates/kr-data/src/weapons.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a70430(mut a1: u64, mut a2: i32) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i32 = 0_i32;
    let mut v14: i8 = 0_i8;
    let mut v15: i64 = 0_i64;
    let mut v17: u64 = 0_u64;
    let mut v2: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
                let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
                _pc = if ((a2 as i64) != 0_i64) { 1 } else { 5 };
            }
            1 => {
                v2 = 0_i64;
                v3 = 0_i64;
                _pc = if (0_i64 != 0_i64) { 2 } else { 4 };
            }
            2 => {
                let _ = (0_i64, 0_i64);
                let _ = (0_i64, 0_i64);
                v4 = 0_i64;
                _pc = 7;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = 13;
            }
            5 => {
                v2 = 0_i64;
                v3 = 0_i64;
                _pc = if (0_i64 != 0_i64) { 6 } else { 12 };
            }
            6 => {
                let _ = (0_i64, 0_i64);
                let _ = (0_i64, 0_i64);
                v4 = 0_i64;
                _pc = 7;
            }
            7 => {
                v17 = ((a1 as i64) as u64);
                let _ = sub_225270(&[v4, 1_i64, 0_i64, 0_i64, 0_i64]);
                a1 = ((v17 as i64) as u64);
                _pc = if ((v17 as i64) >= v2) { 8 } else { 10 };
            }
            8 => {
                return 0_i64;
            }
            9 => {
                _pc = 10;
            }
            10 => {
                _pc = 17;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                _pc = if ((a1 as i64) >= v2) { 14 } else { 16 };
            }
            14 => {
                return 0_i64;
            }
            15 => {
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                v5 = (v3.wrapping_add((24_i64.wrapping_mul((a1 as i64)))));
                _pc = if (v5 == 0_i64) { 18 } else { 20 };
            }
            18 => {
                return 0_i64;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v20 = (v3.wrapping_add(((24_i64.wrapping_mul((a1 as i64))).wrapping_add(8_i64))));
                _pc = 21;
            }
            21 => {
                v6 = (v5.wrapping_add(360_i64));
                v21 = v5;
                v22 = (v5.wrapping_add(626_i64));
                v7 = (3_i64.wrapping_mul((8_i64.wrapping_mul(v22))));
                v8 = -1_i64;
                _pc = 22;
            }
            22 => {
                _pc = if (v7 == 0_i64) { 23 } else { 29 };
            }
            23 => {
                v8 = v22;
                _pc = 24;
            }
            24 => {
                _pc = if (v20 == 0_i64) { 25 } else { 27 };
            }
            25 => {
                return 0_i64;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v20 = (v20 as i64).wrapping_sub(1_i64) as i64;
                v5 = (v21.wrapping_add(((8_i64.wrapping_mul(v8)).wrapping_add(632_i64))));
                _pc = 21;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                v9 = (v6.wrapping_add(24_i64));
                v10 = ((v6.wrapping_add(16_i64)) as u64);
                v11 = (((v10 as i64).wrapping_sub(7_i64)) as u64);
                _pc = if ((v10 as i64) >= 7_i64) { 30 } else { 31 };
            }
            30 => {
                v10 = (7_i64 as u64);
                _pc = 31;
            }
            31 => {
                v12 = ((v11 as i64).wrapping_neg());
                v13 = (memcmp(&[0_i64, (v6.wrapping_add(8_i64)), (v10 as i64)]) as i32);
                _pc = if ((v13 as i64) != 0_i64) { 32 } else { 33 };
            }
            32 => {
                v12 = (v13 as i64);
                _pc = 33;
            }
            33 => {
                v14 = (((if (v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
                v8 = (v8 as i64).wrapping_add(1_i64) as i64;
                v7 = (v7 as i64).wrapping_sub(24_i64);
                v6 = v9;
                _pc = if ((v14 as i64) == 1_i64) { 22 } else { 34 };
            }
            34 => {
                _pc = if ((v14 as i64) != 0_i64) { 35 } else { 37 };
            }
            35 => {
                _pc = 24;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                v15 = (32_i64.wrapping_mul(v8));
                result = 0_i64;
                _pc = if ((v21.wrapping_add(v15)) == 5_i64) { 38 } else { 40 };
            }
            38 => {
                return (v21.wrapping_add((v15.wrapping_add(8_i64))));
            }
            39 => {
                _pc = 40;
            }
            40 => {
                return result;
            }
            41 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}
