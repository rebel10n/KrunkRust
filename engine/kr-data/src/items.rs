// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/items.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe
// Note: upstream embeds binary/data asset(s) via include_str!/include_bytes!: ../assets/data/items.json

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `InstancedItem` (`kr-data::items`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xec21fc
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 9 serde fields from 0xec21fc
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct InstancedItem {
    pub _id: Unresolved, // serde field name recovered; type unknown
    pub itemId: Unresolved, // serde field name recovered; type unknown
    pub classId: Unresolved, // serde field name recovered; type unknown
    pub amount: Unresolved, // serde field name recovered; type unknown
    pub currency: Unresolved, // serde field name recovered; type unknown
    pub itemDefId: Unresolved, // serde field name recovered; type unknown
    pub discountValue: Unresolved, // serde field name recovered; type unknown
    pub feature: Unresolved, // serde field name recovered; type unknown
    pub updatedAt: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `Item` (`kr-data::items`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xeacd69
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 2 serde fields from 0xeacd69
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct Item {
    pub itemId: Unresolved, // serde field name recovered; type unknown
    pub _id: Unresolved, // serde field name recovered; type unknown
}

/// Recovered `ItemDef` (`kr-data::items`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xeb63a7
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 6 serde fields from 0xeb63a7
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct ItemDef {
    pub id: Unresolved, // serde field name recovered; type unknown
    pub _id: Unresolved, // serde field name recovered; type unknown
    pub data: Unresolved, // serde field name recovered; type unknown
    pub creator: Unresolved, // serde field name recovered; type unknown
    pub creators: Unresolved, // serde field name recovered; type unknown
    pub weapon: Unresolved, // serde field name recovered; type unknown
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xa5caf0 | source=crates/kr-data/src/items.rs:548 | blocks=230 | chunks=6
#[allow(dead_code)]
struct LocalsA5CAF0 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i128,
    v10: u64,
    v11: u64,
    v12: i64,
    v13: i32,
    v14: i8,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i128,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: u64,
    v26: i64,
    v27: i32,
    v28: i8,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: u64,
    v37: u64,
    v38: i64,
    v39: i32,
    v40: i8,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i8,
    v48: i8,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i128,
    v53: i128,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: u64,
    v59: u64,
    v6: i64,
    v60: i64,
    v61: i32,
    v62: i8,
    v64: i64,
    v65: i8,
    v66: i64,
    v67: f64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i128,
    v71: i64,
    v72: i128,
    v73: i64,
    v74: i64,
    v75: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v89: i128,
    v9: i64,
    v90: i64,
    _ret: f32,
}

// split-helper 1/6 | addr=0xa5caf0 | source=crates/kr-data/src/items.rs:548 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a5caf0_part0(l: &mut LocalsA5CAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v77;
            // __m256i v80;
            // __m256i v88;
            l.v86 = l.a4;
            l.v87 = l.a3;
            l.v84 = l.a1;
            l.v78 = l.a2;
            return Some(if (l.a2 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(228);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v81 = l.v87;
            l.v5 = l.v78;
            return Some(4);
        }
        4 => {
            l.v6 = (l.v5.wrapping_add(360_i64));
            l.v79 = l.v5;
            l.v82 = (l.v5.wrapping_add(626_i64));
            l.v7 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v82))));
            l.v8 = -1_i64;
            return Some(5);
        }
        5 => {
            return Some(if (l.v7 == 0_i64) { 6 } else { 12 });
        }
        6 => {
            l.v8 = l.v82;
            return Some(7);
        }
        7 => {
            return Some(if (l.v81 == 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(228);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v81 = (l.v81 as i64).wrapping_sub(1_i64) as i64;
            l.v5 = (l.v79.wrapping_add(((8_i64.wrapping_mul(l.v8)).wrapping_add(632_i64))));
            return Some(4);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v9 = (l.v6.wrapping_add(24_i64));
            l.v10 = ((l.v6.wrapping_add(16_i64)) as u64);
            l.v11 = (((l.v10 as i64).wrapping_sub(12_i64)) as u64);
            return Some(if ((l.v10 as i64) >= 12_i64) { 13 } else { 14 });
        }
        13 => {
            l.v10 = (12_i64 as u64);
            return Some(14);
        }
        14 => {
            l.v12 = ((l.v11 as i64).wrapping_neg());
            l.v13 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v6.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v13 as i64) != 0_i64) { 15 } else { 16 });
        }
        15 => {
            l.v12 = (l.v13 as i64);
            return Some(16);
        }
        16 => {
            l.v14 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            l.v7 = (l.v7 as i64).wrapping_sub(24_i64);
            l.v6 = l.v9;
            return Some(if ((l.v14 as i64) == 1_i64) { 5 } else { 17 });
        }
        17 => {
            return Some(if ((l.v14 as i64) != 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(7);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v15 = (32_i64.wrapping_mul(l.v8));
            l.v16 = (l.v79.wrapping_add(l.v15));
            return Some(match (l.v79.wrapping_add(l.v15)) {
                0_i64 => 22, /* unrecovered variant at 0xa5caf0 */
                1_i64 => 24, /* unrecovered variant at 0xa5caf0 */
                2_i64 => 29, /* unrecovered variant at 0xa5caf0 */
                3_i64 => 56, /* unrecovered variant at 0xa5caf0 */
                _ => 61, /* unrecovered default arm at 0xa5caf0 */
            });
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(228);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if ((l.v16.wrapping_add(1_i64)) == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(228);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(45);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v17 = (l.v16.wrapping_add(8_i64));
            return Some(if (l.v17 != 0_i64) { 30 } else { 40 });
        }
        30 => {
            return Some(if (l.v17 == 1_i64) { 31 } else { 35 });
        }
        31 => {
            let _ = ((l.a5 as i64), (l.v16.wrapping_add(16_i64)));
            return Some(if ((l.a5 as i64) == ((0.0_f64).to_bits() as i64)) { 32 } else { 34 });
        }
        32 => {
            return Some(228);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(39);
        }
        35 => {
            let _ = (((l.a5 as i64).wrapping_add(0_i64)), (l.v16.wrapping_add(16_i64)));
            return Some(if ((l.a5 as i64) == ((0.0_f64).to_bits() as i64)) { 36 } else { 38 });
        }
        36 => {
            return Some(228);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            return Some(44);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0xa5caf0 | source=crates/kr-data/src/items.rs:548 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a5caf0_part1(l: &mut LocalsA5CAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v18 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v16.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            let _ = ((l.a5 as i64), ((_mm_unpackhi_pd(&[(l.v18 as i64), (l.v18 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v18 as i64).wrapping_add(0_i64)))));
            return Some(if ((l.a5 as i64) == ((0.0_f64).to_bits() as i64)) { 41 } else { 43 });
        }
        41 => {
            return Some(228);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if (l.v86 == 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(228);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if (l.v86 != 5_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(228);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v19 = (l.v86.wrapping_add(8_i64));
            return Some(if (l.v19 == 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(228);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v85 = (l.v79.wrapping_add(l.v15));
            l.v82 = (l.v86.wrapping_add(16_i64));
            l.v81 = l.v19;
            return Some(63);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(if ((l.v16.wrapping_add(24_i64)) == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(228);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(45);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(45);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(if (2_i64 != 0_i64) { 65 } else { 85 });
        }
        65 => {
            l.v20 = (l.v19.wrapping_add(360_i64));
            l.v79 = l.v19;
            l.v83 = (l.v19.wrapping_add(626_i64));
            l.v21 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v83))));
            l.v22 = -1_i64;
            return Some(66);
        }
        66 => {
            return Some(if (l.v21 == 0_i64) { 67 } else { 69 });
        }
        67 => {
            l.v22 = l.v83;
            return Some(80);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v23 = (l.v20.wrapping_add(24_i64));
            l.v24 = ((l.v20.wrapping_add(16_i64)) as u64);
            l.v25 = (((l.v24 as i64).wrapping_sub(11_i64)) as u64);
            return Some(if ((l.v24 as i64) >= 11_i64) { 70 } else { 71 });
        }
        70 => {
            l.v24 = (11_i64 as u64);
            return Some(71);
        }
        71 => {
            l.v26 = ((l.v25 as i64).wrapping_neg());
            l.v27 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v20.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v27 as i64) != 0_i64) { 72 } else { 73 });
        }
        72 => {
            l.v26 = (l.v27 as i64);
            return Some(73);
        }
        73 => {
            l.v28 = (((if (l.v26 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v26 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v22 = (l.v22 as i64).wrapping_add(1_i64) as i64;
            l.v21 = (l.v21 as i64).wrapping_sub(24_i64);
            l.v20 = l.v23;
            return Some(if ((l.v28 as i64) == 1_i64) { 66 } else { 74 });
        }
        74 => {
            return Some(if ((l.v28 as i64) == 0_i64) { 75 } else { 79 });
        }
        75 => {
            l.v29 = (32_i64.wrapping_mul(l.v22));
            l.v30 = 0_i64;
            return Some(if ((l.v79.wrapping_add(l.v29)) == 2_i64) { 76 } else { 77 });
        }
        76 => {
            l.v30 = (l.v79.wrapping_add(l.v29));
            return Some(77);
        }
        77 => {
            l.v31 = l.v81;
            return Some(86);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0xa5caf0 | source=crates/kr-data/src/items.rs:548 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a5caf0_part2(l: &mut LocalsA5CAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e05c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a3cfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5d550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if (l.v82 != 0_i64) { 81 } else { 83 });
        }
        81 => {
            l.v82 = (l.v82 as i64).wrapping_sub(1_i64) as i64;
            l.v19 = (l.v79.wrapping_add(((8_i64.wrapping_mul(l.v22)).wrapping_add(632_i64))));
            return Some(64);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(85);
        }
        84 => {
            return Some(64);
        }
        85 => {
            l.v30 = 0_i64;
            l.v31 = l.v81;
            return Some(86);
        }
        86 => {
            l.v83 = l.v30;
            l.v79 = (l.v86.wrapping_add(16_i64));
            return Some(87);
        }
        87 => {
            return Some(if true { 88 } else { 224 });
        }
        88 => {
            l.v32 = (l.v31.wrapping_add(360_i64));
            l.v81 = l.v31;
            l.v82 = (l.v31.wrapping_add(626_i64));
            l.v33 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v82))));
            l.v34 = -1_i64;
            return Some(89);
        }
        89 => {
            return Some(if (l.v33 == 0_i64) { 90 } else { 92 });
        }
        90 => {
            l.v34 = l.v82;
            return Some(220);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v35 = (l.v32.wrapping_add(24_i64));
            l.v36 = ((l.v32.wrapping_add(16_i64)) as u64);
            l.v37 = (((l.v36 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v36 as i64) >= 5_i64) { 93 } else { 94 });
        }
        93 => {
            l.v36 = (5_i64 as u64);
            return Some(94);
        }
        94 => {
            l.v38 = ((l.v37 as i64).wrapping_neg());
            l.v39 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v32.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v39 as i64) != 0_i64) { 95 } else { 96 });
        }
        95 => {
            l.v38 = (l.v39 as i64);
            return Some(96);
        }
        96 => {
            l.v40 = (((if (l.v38 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v38 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v34 = (l.v34 as i64).wrapping_add(1_i64) as i64;
            l.v33 = (l.v33 as i64).wrapping_sub(24_i64);
            l.v32 = l.v35;
            return Some(if ((l.v40 as i64) == 1_i64) { 89 } else { 97 });
        }
        97 => {
            return Some(if ((l.v40 as i64) == 0_i64) { 98 } else { 219 });
        }
        98 => {
            l.v41 = (32_i64.wrapping_mul(l.v34));
            l.v42 = 0_i64;
            return Some(if ((l.v81.wrapping_add(l.v41)) != 0_i64) { 99 } else { 100 });
        }
        99 => {
            l.v42 = (l.v81.wrapping_add(l.v41));
            return Some(100);
        }
        100 => {
            l.v43 = l.v78;
            l.v44 = l.v85;
            l.v45 = l.v83;
            return Some(if ((l.v42 | l.v83) == 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(228);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(104);
        }
        104 => {
            let _ = ((l.v89 as i64), 0_i64);
            l.v90 = 0_i64;
            l.v46 = malloc(&[0_i64]);
            return Some(if (l.v46 == 0_i64) { 105 } else { 107 });
        }
        105 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            let _ = (((l.a5 as i64).wrapping_add(0_i64)), sub_a5d550(&[0_i64, 0_i64]));
            l._ret = (((l.a5 as i64).wrapping_add(0_i64)) as f32);
            return None;
        }
        106 => {
            return Some(107);
        }
        107 => {
            let _ = ((l.v46.wrapping_add(3_i64)), 1937007975_i64);
            let _ = (l.v46, 1735549300_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 7_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v46);
            let _ = ((0_i64.wrapping_add(2_i64)), 7_i64);
            let _ = sub_a3cfd0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(109);
        }
        109 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_9e05c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 110 } else { 111 });
        }
        110 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(111);
        }
        111 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v89 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v90);
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            return Some(if (l.v45 != 0_i64) { 112 } else { 134 });
        }
        112 => {
            l.v47 = (l.v45 as i8);
            return Some(match l.v45 {
                0_i64 => 114, /* unrecovered variant at 0xa5caf0 */
                1_i64 => 116, /* unrecovered variant at 0xa5caf0 */
                2_i64 => 118, /* unrecovered variant at 0xa5caf0 */
                3_i64 => 120, /* unrecovered variant at 0xa5caf0 */
                4_i64 => 122, /* unrecovered variant at 0xa5caf0 */
                5_i64 => 124, /* unrecovered variant at 0xa5caf0 */
                _ => 133, /* unrecovered default arm at 0xa5caf0 */
            });
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(131);
        }
        115 => {
            return Some(116);
        }
        116 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v45.wrapping_add(1_i64)));
            return Some(131);
        }
        117 => {
            return Some(118);
        }
        118 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v45.wrapping_add(8_i64)));
            return Some(131);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0xa5caf0 | source=crates/kr-data/src/items.rs:548 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a5caf0_part3(l: &mut LocalsA5CAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_30da80(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v45.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v45.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(131);
        }
        121 => {
            return Some(122);
        }
        122 => {
            let _ = sub_a1bcf0(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v45.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v45.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(131);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(if ((l.v45.wrapping_add(24_i64)) != 0_i64) { 125 } else { 129 });
        }
        125 => {
            l.v49 = (l.v45.wrapping_add(8_i64));
            return Some(if (l.v49 == 0_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(218);
        }
        127 => {
            return Some(128);
        }
        128 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v45.wrapping_add(16_i64))]); 0_i64 })]);
            return Some(130);
        }
        129 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(130);
        }
        130 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(131);
        }
        131 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v47 as i64));
            l.v51 = sub_1778620(&[0_i64, 0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            l.v52 = (0_i64 as i128);
            l.v53 = ((0_i64.wrapping_add(2_i64)) as i128);
            return Some(133);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(159);
        }
        134 => {
            return Some(if (l.v42 != 0_i64) { 135 } else { 157 });
        }
        135 => {
            l.v48 = (l.v42 as i8);
            return Some(match l.v42 {
                0_i64 => 137, /* unrecovered variant at 0xa5caf0 */
                1_i64 => 139, /* unrecovered variant at 0xa5caf0 */
                2_i64 => 141, /* unrecovered variant at 0xa5caf0 */
                3_i64 => 143, /* unrecovered variant at 0xa5caf0 */
                4_i64 => 145, /* unrecovered variant at 0xa5caf0 */
                5_i64 => 147, /* unrecovered variant at 0xa5caf0 */
                _ => 156, /* unrecovered default arm at 0xa5caf0 */
            });
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(154);
        }
        138 => {
            return Some(139);
        }
        139 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v42.wrapping_add(1_i64)));
            return Some(154);
        }
        140 => {
            return Some(141);
        }
        141 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v42.wrapping_add(8_i64)));
            return Some(154);
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = sub_30da80(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v42.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v42.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(154);
        }
        144 => {
            return Some(145);
        }
        145 => {
            let _ = sub_a1bcf0(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v42.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v42.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(154);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(if ((l.v42.wrapping_add(24_i64)) != 0_i64) { 148 } else { 152 });
        }
        148 => {
            l.v50 = (l.v42.wrapping_add(8_i64));
            return Some(if (l.v50 == 0_i64) { 149 } else { 151 });
        }
        149 => {
            return Some(218);
        }
        150 => {
            return Some(151);
        }
        151 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v42.wrapping_add(16_i64))]); 0_i64 })]);
            return Some(153);
        }
        152 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(153);
        }
        153 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(154);
        }
        154 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v48 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = sub_9e0100(&[0_i64]);
            return Some(156);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(158);
        }
        157 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(6_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(6_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(15_i64)), (0_i64.wrapping_add(15_i64)));
            return Some(158);
        }
        158 => {
            l.v51 = sub_1778620(&[0_i64, 0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            l.v52 = (0_i64 as i128);
            l.v53 = ((0_i64.wrapping_add(2_i64)) as i128);
            return Some(159);
        }
        159 => {
            let _ = ((l.v51.wrapping_add(1_i64)), (l.v53 as i64));
            let _ = (l.v51, (l.v52 as i64));
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0xa5caf0 | source=crates/kr-data/src/items.rs:548 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a5caf0_part4(l: &mut LocalsA5CAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if true { 161 } else { 178 });
        }
        161 => {
            l.v54 = (l.v43.wrapping_add(360_i64));
            l.v78 = l.v43;
            l.v79 = (l.v43.wrapping_add(626_i64));
            l.v55 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v79))));
            l.v56 = -1_i64;
            return Some(162);
        }
        162 => {
            return Some(if (l.v55 == 0_i64) { 163 } else { 165 });
        }
        163 => {
            l.v56 = l.v79;
            return Some(174);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v57 = (l.v54.wrapping_add(24_i64));
            l.v58 = ((l.v54.wrapping_add(16_i64)) as u64);
            l.v59 = (((l.v58 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v58 as i64) >= 9_i64) { 166 } else { 167 });
        }
        166 => {
            l.v58 = (9_i64 as u64);
            return Some(167);
        }
        167 => {
            l.v60 = ((l.v59 as i64).wrapping_neg());
            l.v61 = (memcmp(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v54.wrapping_add(8_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v61 as i64) != 0_i64) { 168 } else { 169 });
        }
        168 => {
            l.v60 = (l.v61 as i64);
            return Some(169);
        }
        169 => {
            l.v62 = (((if (l.v60 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v60 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v56 = (l.v56 as i64).wrapping_add(1_i64) as i64;
            l.v55 = (l.v55 as i64).wrapping_sub(24_i64);
            l.v54 = l.v57;
            return Some(if ((l.v62 as i64) == 1_i64) { 162 } else { 170 });
        }
        170 => {
            return Some(if ((l.v62 as i64) == 0_i64) { 171 } else { 173 });
        }
        171 => {
            return Some(178);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(if (0_i64 == 0_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(213);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v43 = (l.v78.wrapping_add(((8_i64.wrapping_mul(l.v56)).wrapping_add(632_i64))));
            return Some(160);
        }
        178 => {
            l.v64 = (l.v78.wrapping_add((32_i64.wrapping_mul(l.v56))));
            return Some(match l.v64 {
                0_i64 => 180, /* unrecovered variant at 0xa5caf0 */
                1_i64 => 182, /* unrecovered variant at 0xa5caf0 */
                2_i64 => 187, /* unrecovered variant at 0xa5caf0 */
                3_i64 => 198, /* unrecovered variant at 0xa5caf0 */
                _ => 203, /* unrecovered default arm at 0xa5caf0 */
            });
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(213);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(if ((l.v64.wrapping_add(1_i64)) != 1_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(213);
        }
        184 => {
            return Some(185);
        }
        185 => {
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            l.v65 = (1_i64 as i8);
            return Some(212);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v66 = (l.v64.wrapping_add(8_i64));
            return Some(if (l.v66 != 0_i64) { 188 } else { 192 });
        }
        188 => {
            return Some(if (l.v66 == 1_i64) { 189 } else { 190 });
        }
        189 => {
            l.v67 = ((l.v64.wrapping_add(16_i64)) as f64);
            return Some(191);
        }
        190 => {
            l.v67 = ((l.v64.wrapping_add(16_i64)) as f64);
            return Some(191);
        }
        191 => {
            return Some(193);
        }
        192 => {
            l.v70 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v64.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v67 = (((_mm_unpackhi_pd(&[(l.v70 as i64), (l.v70 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v70 as i64).wrapping_add(0_i64)))) as f64);
            return Some(193);
        }
        193 => {
            return Some(if ((l.v67 as i64) == ((0.0_f64).to_bits() as i64)) { 194 } else { 196 });
        }
        194 => {
            return Some(213);
        }
        195 => {
            return Some(196);
        }
        196 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v64.wrapping_add(8_i64)));
            l.v65 = (2_i64 as i8);
            return Some(212);
        }
        197 => {
            return Some(198);
        }
        198 => {
            l.v68 = (l.v64.wrapping_add(24_i64));
            return Some(if (l.v68 == 0_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(213);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0xa5caf0 | source=crates/kr-data/src/items.rs:548 | blocks=200..230
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a5caf0_part5(l: &mut LocalsA5CAF0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            let _ = sub_30da80(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v64.wrapping_add(16_i64))]); 0_i64 }), 0_i64]);
            l.v65 = (3_i64 as i8);
            return Some(212);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(if (l.v64 != 5_i64) { 204 } else { 206 });
        }
        204 => {
            let _ = sub_a1bcf0(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v64.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v64.wrapping_add(24_i64))]); 0_i64 })]);
            l.v65 = (4_i64 as i8);
            return Some(212);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(if ((l.v64.wrapping_add(24_i64)) == 0_i64) { 207 } else { 209 });
        }
        207 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(211);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v69 = (l.v64.wrapping_add(8_i64));
            return Some(if (l.v69 != 0_i64) { 210 } else { 215 });
        }
        210 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v64.wrapping_add(16_i64))]); 0_i64 })]);
            return Some(211);
        }
        211 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            l.v65 = (5_i64 as i8);
            return Some(212);
        }
        212 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v65 as i64));
            l.v71 = sub_1778620(&[0_i64, 0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            l.v72 = (0_i64 as i128);
            let _ = ((l.v71.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v71, (l.v72 as i64));
            return Some(213);
        }
        213 => {
            l.a5 = (0_i64 as i128);
            l.v73 = l.v84;
            let _ = ((l.v84.wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v73, (l.a5 as i64));
            l._ret = (((l.a5 as i64).wrapping_add(0_i64)) as f32);
            return None;
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(217);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(219);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if (l.v79 == 0_i64) { 221 } else { 223 });
        }
        221 => {
            return Some(224);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v79 = (l.v79 as i64).wrapping_sub(1_i64) as i64;
            l.v31 = (l.v81.wrapping_add(((8_i64.wrapping_mul(l.v34)).wrapping_add(632_i64))));
            return Some(87);
        }
        224 => {
            l.v43 = l.v78;
            l.v44 = l.v85;
            l.v45 = l.v83;
            l.v42 = 0_i64;
            return Some(if (l.v83 != 0_i64) { 225 } else { 227 });
        }
        225 => {
            return Some(104);
        }
        226 => {
            return Some(227);
        }
        227 => {
            return Some(228);
        }
        228 => {
            let _ = (l.v84, -1_i64);
            l._ret = (((l.a5 as i64).wrapping_add(0_i64)) as f32);
            return None;
        }
        229 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa5caf0 | size=2648B | source=crates/kr-data/src/items.rs:548
// attributed_module=kr_data::items | attr_crate=kr-data | attr_source=crates/kr-data/src/items.rs:548 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a5caf0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i128) -> f32 {
    let mut l = LocalsA5CAF0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        v10: 0_u64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i32,
        v14: 0_i8,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i128,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i32,
        v28: 0_i8,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_i32,
        v40: 0_i8,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i8,
        v48: 0_i8,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_u64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i32,
        v62: 0_i8,
        v64: 0_i64,
        v65: 0_i8,
        v66: 0_i64,
        v67: 0.0_f64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i128,
        v71: 0_i64,
        v72: 0_i128,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v89: 0_i128,
        v9: 0_i64,
        v90: 0_i64,
        _ret: 0.0_f32,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a5caf0_part0(&mut l, _pc),
            1 => sub_a5caf0_part1(&mut l, _pc),
            2 => sub_a5caf0_part2(&mut l, _pc),
            3 => sub_a5caf0_part3(&mut l, _pc),
            4 => sub_a5caf0_part4(&mut l, _pc),
            5 => sub_a5caf0_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xa5f090 | source=crates/kr-data/src/items.rs:568 | blocks=61 | chunks=2
#[allow(dead_code)]
struct LocalsA5F090 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    src: i64,
    v10: i8,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i128,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: f64,
    v27: i128,
    v28: i64,
    v29: i64,
    v30: i128,
    v31: i64,
    v33: i128,
    v34: i64,
    v4: i64,
    v9: i64,
}

// split-helper 1/2 | addr=0xa5f090 | source=crates/kr-data/src/items.rs:568 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a5f090_part0(l: &mut LocalsA5F090, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1778620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e05c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a3cfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v25;
            // __m256i v26;
            let _ = ((l.v27 as i64), 0_i64);
            l.v28 = 0_i64;
            l.v9 = malloc(&[0_i64]);
            return Some(if (l.v9 == 0_i64) { 1 } else { 4 });
        }
        1 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(2);
        }
        2 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(52);
        }
        3 => {
            return Some(4);
        }
        4 => {
            let _ = ((l.v9.wrapping_add(4_i64)), 108_i64);
            let _ = (l.v9, 1702258028_i64);
            l.v29 = 5_i64;
            let _ = ((l.v30 as i64), l.v9);
            let _ = (((l.v30 as i64).wrapping_add(1_i64)), 5_i64);
            let _ = sub_a3cfd0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(6);
        }
        6 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_9e05c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(8);
        }
        8 => {
            l.v30 = ((l.v27 as i64) as i128);
            l.v31 = l.v28;
            l.v29 = (((((l.v29 as i64) >> 8) << 8) | ((5_i64 as u8) as i64)));
            return Some(if (l.a4 != 0_i64) { 9 } else { 36 });
        }
        9 => {
            l.v10 = (l.a4 as i8);
            return Some(if (l.a4 != 0_i64) { 10 } else { 35 });
        }
        10 => {
            return Some(match l.a4 {
                1_i64 => 12, /* unrecovered variant at 0xa5f090 */
                2_i64 => 14, /* unrecovered variant at 0xa5f090 */
                3_i64 => 16, /* unrecovered variant at 0xa5f090 */
                4_i64 => 25, /* unrecovered variant at 0xa5f090 */
                5_i64 => 27, /* unrecovered variant at 0xa5f090 */
                _ => 34, /* unrecovered default arm at 0xa5f090 */
            });
        }
        11 => {
            return Some(12);
        }
        12 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.a4.wrapping_add(1_i64)));
            return Some(23);
        }
        13 => {
            return Some(14);
        }
        14 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.a4.wrapping_add(8_i64)));
            return Some(23);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v4 = (l.a4.wrapping_add(24_i64));
            return Some(if (l.v4 != 0_i64) { 17 } else { 21 });
        }
        17 => {
            l.src = (l.a4.wrapping_add(16_i64));
            l.v12 = malloc(&[0_i64]);
            return Some(if (l.v12 == 0_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(44);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v13 = l.v12;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            return Some(22);
        }
        21 => {
            l.v13 = 1_i64;
            return Some(22);
        }
        22 => {
            let _ = ((0_i64.wrapping_add(1_i64)), l.v4);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v13);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v4);
            return Some(23);
        }
        23 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v10 as i64));
            l.v14 = sub_1778620(&[0_i64, 0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            l.v15 = (0_i64 as i128);
            let _ = ((l.v14.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v14, (l.v15 as i64));
            return Some(34);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = sub_a1bcf0(&[(0_i64.wrapping_add(1_i64)), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a4.wrapping_add(16_i64))]); 0_i64 }), ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a4.wrapping_add(24_i64))]); 0_i64 })]);
            return Some(23);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if ((l.a4.wrapping_add(24_i64)) != 0_i64) { 28 } else { 31 });
        }
        28 => {
            l.v11 = (l.a4.wrapping_add(8_i64));
            return Some(if (l.v11 == 0_i64) { 29 } else { 30 });
        }
        29 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(30);
        }
        30 => {
            let _ = sub_a1bef0(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a4.wrapping_add(16_i64))]); 0_i64 })]);
            return Some(32);
        }
        31 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(32);
        }
        32 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(23);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(36);
        }
        36 => {
            let _ = ((l.v33 as i64), 0_i64);
            l.v34 = 0_i64;
            l.v16 = malloc(&[0_i64]);
            return Some(if (l.v16 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(2);
        }
        38 => {
            return Some(39);
        }
        39 => {
            let _ = ((l.v16.wrapping_add(2_i64)), 99_i64);
            let _ = (l.v16, 29299_i64);
            let _ = ((l.v27 as i64), 3_i64);
            let _ = (((l.v27 as i64).wrapping_add(1_i64)), l.v16);
            l.v28 = 3_i64;
            l.v4 = (l.a2.wrapping_add(2_i64));
            return Some(if (l.v4 < 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xa5f090 | source=crates/kr-data/src/items.rs:568 | blocks=40..61
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_a5f090_part1(l: &mut LocalsA5F090, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e05c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a3cfd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a5f4e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(41);
        }
        41 => {
            l.v20 = (l.a2.wrapping_add(1_i64));
            return Some(if (l.v4 != 0_i64) { 42 } else { 47 });
        }
        42 => {
            l.v21 = malloc(&[(0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v21 == 0_i64) { 43 } else { 46 });
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v24 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_a5f4e0(&[0_i64]);
            return None;
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v22 = l.v21;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(48);
        }
        47 => {
            l.v22 = 1_i64;
            return Some(48);
        }
        48 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 3_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v4);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v22);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v4);
            let _ = sub_9e05c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 49 } else { 50 });
        }
        49 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(50);
        }
        50 => {
            l.v23 = malloc(&[0_i64]);
            return Some(if (l.v23 == 0_i64) { 51 } else { 54 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(44);
        }
        53 => {
            return Some(54);
        }
        54 => {
            let _ = (l.v23, 1635017060_i64);
            let _ = ((l.v27 as i64), 4_i64);
            let _ = (((l.v27 as i64).wrapping_add(1_i64)), l.v23);
            l.v28 = 4_i64;
            let _ = sub_a3cfd0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 55 } else { 56 });
        }
        55 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(56);
        }
        56 => {
            let _ = (0_i64, 0_i64);
            let _ = sub_9e05c0(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 57 } else { 58 });
        }
        57 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(58);
        }
        58 => {
            let _ = ((l.a1.wrapping_add(24_i64)), l.v34);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v33 as i64));
            let _ = (l.a1, 5_i64);
            let _ = sub_9e0100(&[0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            return Some(if (l.a2 != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = free(&[0_i64]);
            return Some(60);
        }
        60 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xa5f090 | size=1102B | source=crates/kr-data/src/items.rs:568
// attributed_module=kr_data::items | attr_crate=kr-data | attr_source=crates/kr-data/src/items.rs:568 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_a5f090(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut l = LocalsA5F090 {
        a1,
        a2,
        a3,
        a4,
        src: 0_i64,
        v10: 0_i8,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i128,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0.0_f64,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i128,
        v31: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v4: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_a5f090_part0(&mut l, _pc),
            1 => sub_a5f090_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
