// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/match_service.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED TYPES BEGIN (from _meta/rust-types.json) ---
use kr_platform::abi::Unresolved;

/// Recovered `BeginnerServerFeature` (`kr-net::match_service`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata; IDA visit_map 0xef38ed
/// Notes: Serde deserialized struct from WASM/ELF rodata; native Rust field offsets unknown; IDA recovered 4 serde fields from 0xef38ed
#[allow(dead_code, non_snake_case)]
#[derive(Debug, Default, Clone)]
pub struct BeginnerServerFeature {
    pub chanceOfAllocation: Option<f64>, // serde field recovered from IDA visit_map
    pub maxLevel: Option<f64>, // serde field recovered from IDA visit_map
    pub forcedMaxLevel: Option<f64>, // serde field recovered from IDA visit_map
    pub enabled: bool, // serde field recovered from IDA visit_map
}

/// Recovered `SeekResponse` (`kr-net::match_service`, kind: `struct`, confidence: `name-only`, size: unknown).
/// Source: kr_app_bg WASM + linux-x64 ELF .rodata
/// Notes: Serde deserialized struct (6 fields declared in invalid_length error); native field offsets unknown
#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub struct SeekResponse {
    /// Unresolved serde fields (not yet linked from ELF .data.rel.ro / WASM field tables).
    pub _unresolved: Unresolved,
}

// --- GENERATED TYPES END ---

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x61d710 | source=crates/kr-net/src/match_service.rs:193 | blocks=178 | chunks=5
#[allow(dead_code)]
struct Locals61D710 {
    a1: i64,
    a2: i64,
    a3: u64,
    ptr: i64,
    result: i8,
    src: i64,
    v10: u64,
    v11: u64,
    v12: i64,
    v13: i8,
    v14: u64,
    v15: i64,
    v16: u64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: f64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: u64,
    v27: i64,
    v28: i64,
    v29: u64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: u64,
    v34: u64,
    v35: i8,
    v36: bool,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i128,
    v47: i128,
    v48: i64,
    v49: u64,
    v51: i64,
    v52: u64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: u64,
    v57: i64,
    v58: u64,
    v59: i64,
    v6: i64,
    v60: i128,
    v63: i128,
    v64: i64,
    v65: i64,
    v66: i128,
    v67: i64,
    v68: i64,
    v7: u64,
    v8: i64,
    v9: i8,
    _ret: i8,
}

// split-helper 1/5 | addr=0x61d710 | source=crates/kr-net/src/match_service.rs:193 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_61d710_part0(l: &mut Locals61D710, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c3f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v61;
            l.v4 = l.a1;
            return Some(if ((l.a2.wrapping_add(216_i64)) != 0_i64) { 1 } else { 8 });
        }
        1 => {
            return Some(if ((l.a2.wrapping_add(216_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            let _ = ({ let _ = l.ptr; (l.a2.wrapping_add(200_i64)) });
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -2_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(169);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(166);
        }
        7 => {
            return Some(8);
        }
        8 => {
            l.v58 = ((l.a3 as i64) as u64);
            l.v6 = (l.a2.wrapping_add(48_i64));
            l.v7 = ((l.a2.wrapping_add(56_i64)) as u64);
            let _ = ((l.a2.wrapping_add(64_i64)), l.a2);
            let _ = ((l.a2.wrapping_add(80_i64)), (l.a2.wrapping_add(16_i64)));
            let _ = ((l.a2.wrapping_add(88_i64)), (l.a2.wrapping_add(24_i64)));
            let _ = ((l.a2.wrapping_add(104_i64)), (l.a2.wrapping_add(40_i64)));
            l.src = l.v6;
            l.v49 = ((l.v7 as i64) as u64);
            return Some(if (0_i64 != 2_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = sub_18c3f0(&[]);
            l.v7 = ((l.v49 as i64) as u64);
            l.v6 = l.src;
            return Some(10);
        }
        10 => {
            l.a3 = ((((((l.a3 as i64) >> 8) << 8) | (((if (((0_i64 & 8_i64) != 0_i64) || (0_i64 >= -16_i64)) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(if (((l.a3 as i64) != 0_i64) || (({ l.v8 = 0_i64; (l.v8 as i64) }) != _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64]))) { 11 } else { 12 });
        }
        11 => {
            let _ = sub_1a1370(&[0_i64]);
            l.v7 = ((l.v49 as i64) as u64);
            l.v6 = l.src;
            return Some(12);
        }
        12 => {
            l.v9 = (0_i64 as i8);
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 13 } else { 14 });
        }
        13 => {
            let _ = sub_1a1100(&[0_i64]);
            l.v7 = ((l.v49 as i64) as u64);
            l.v6 = l.src;
            return Some(14);
        }
        14 => {
            let _ = ((l.a2.wrapping_add(217_i64)), (if ((l.v9 as i64) == 3_i64) { 1_i64 } else { 0_i64 }));
            l.v57 = (l.v6.wrapping_add(8_i64));
            l.v52 = (0_i64 as u64);
            l.v10 = (0_i64 as u64);
            return Some(15);
        }
        15 => {
            return Some(if true { 16 } else { 36 });
        }
        16 => {
            l.v11 = (((l.v7 as i64).wrapping_sub((l.v10 as i64))) as u64);
            l.v12 = (l.v6.wrapping_add((l.v10 as i64)));
            return Some(if (((l.v7 as i64).wrapping_sub((l.v10 as i64))) > 15_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(36);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v13 = (1_i64 as i8);
            return Some(if ((l.v7 as i64) == (l.v10 as i64)) { 20 } else { 22 });
        }
        20 => {
            return Some(65);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.a1 = 0_i64;
            return Some(23);
        }
        23 => {
            return Some(if ((l.a1.wrapping_add(l.v12)) != 58_i64) { 24 } else { 28 });
        }
        24 => {
            return Some(if ((l.v11 as i64) == 0_i64) { 25 } else { 27 });
        }
        25 => {
            return Some(65);
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(23);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v16 = ((l.a1.wrapping_add(((l.v10 as i64).wrapping_add(1_i64)))) as u64);
            l.v17 = (l.a1.wrapping_add((l.v10 as i64)));
            return Some(if ((l.v17 < (l.v7 as i64)) && ((l.v6.wrapping_add(l.v17)) == 58_i64)) { 30 } else { 32 });
        }
        30 => {
            l.v13 = (0_i64 as i8);
            l.v52 = ((l.v16 as i64) as u64);
            return Some(67);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v10 = ((l.v16 as i64) as u64);
            return Some(if ((l.v16 as i64) > (l.v7 as i64)) { 33 } else { 35 });
        }
        33 => {
            l.v13 = (1_i64 as i8);
            return Some(66);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(15);
        }
        36 => {
            l.a3 = ((((l.v12.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v12)) as u64);
            return Some(if ((l.a3 as i64) != 0_i64) { 37 } else { 48 });
        }
        37 => {
            l.a1 = 0_i64;
            return Some(38);
        }
        38 => {
            return Some(if ((l.a1.wrapping_add(l.v12)) != 58_i64) { 39 } else { 46 });
        }
        39 => {
            return Some(if ((l.a3 as i64) == 0_i64) { 40 } else { 45 });
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x61d710 | source=crates/kr-net/src/match_service.rs:193 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_61d710_part1(l: &mut Locals61D710, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    match pc {
        40 => {
            l.v14 = (((l.v11 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.a3 as i64) <= ((l.v11 as i64).wrapping_sub(16_i64))) { 41 } else { 43 });
        }
        41 => {
            return Some(49);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(55);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(38);
        }
        46 => {
            return Some(29);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v14 = (((l.v11 as i64).wrapping_sub(16_i64)) as u64);
            l.a3 = (0_i64 as u64);
            return Some(49);
        }
        49 => {
            l.a1 = (l.v6.wrapping_add(((l.v10 as i64).wrapping_add(8_i64))));
            return Some(50);
        }
        50 => {
            return Some(if (((((l.a1.wrapping_add((l.a3 as i64))) ^ 4195730024608447034_i64) | (72340172838076672_i64.wrapping_sub(((l.a1.wrapping_add((l.a3 as i64))) ^ 4195730024608447034_i64)))) & (((l.v6.wrapping_add(((l.v10 as i64).wrapping_add((l.a3 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v6.wrapping_add(((l.v10 as i64).wrapping_add((l.a3 as i64))))) ^ 4195730024608447034_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(54);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.a3 = ((l.a3 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.a3 as i64) <= (l.v14 as i64)) { 50 } else { 54 });
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v13 = (1_i64 as i8);
            return Some(if ((l.v11 as i64) != (l.a3 as i64)) { 56 } else { 64 });
        }
        56 => {
            l.v15 = (l.v12.wrapping_add((l.a3 as i64)));
            l.v7 = ((l.v49 as i64) as u64);
            l.a1 = 0_i64;
            return Some(57);
        }
        57 => {
            return Some(if ((l.a1.wrapping_add(l.v15)) != 58_i64) { 58 } else { 62 });
        }
        58 => {
            return Some(if (((l.v49 as i64).wrapping_sub(((l.a3 as i64).wrapping_sub((l.v10 as i64))))) == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(65);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(57);
        }
        62 => {
            l.a1 = (l.a1 as i64).wrapping_add((l.a3 as i64));
            return Some(29);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v7 = ((l.v49 as i64) as u64);
            return Some(65);
        }
        65 => {
            l.v16 = ((l.v7 as i64) as u64);
            return Some(66);
        }
        66 => {
            l.v17 = (l.v7 as i64);
            return Some(67);
        }
        67 => {
            return Some(if (l.v17 < 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = sub_16c9a0(&[l.a1, (l.v7 as i64), (l.a3 as i64)]);
            return Some(69);
        }
        69 => {
            return Some(if (l.v17 == 0_i64) { 70 } else { 79 });
        }
        70 => {
            l.v51 = 1_i64;
            return Some(if ((l.v13 as i64) == 0_i64) { 71 } else { 73 });
        }
        71 => {
            return Some(87);
        }
        72 => {
            return Some(73);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v19 = malloc(&[4_i64]);
            return Some(if (l.v19 != 0_i64) { 75 } else { 77 });
        }
        75 => {
            let _ = (l.v19, 808464435_i64);
            l.v53 = 4_i64;
            l.v54 = l.v19;
            l.v55 = 4_i64;
            return Some(148);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(81);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v56 = ((l.v16 as i64) as u64);
            l.v18 = malloc(&[l.v17]);
            return Some(if (l.v18 == 0_i64) { 80 } else { 83 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x61d710 | source=crates/kr-net/src/match_service.rs:193 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_61d710_part2(l: &mut Locals61D710, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_61dfc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_16c973(&[1_i64, l.v17]);
            return Some(81);
        }
        81 => {
            let _ = sub_16c973(&[1_i64, 4_i64]);
            l._ret = (sub_61dfc0(&[l.v48]) as i8);
            return None;
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v51 = l.v18;
            let _ = memcpy(&[l.v18, l.src, l.v17]);
            l.v7 = ((l.v49 as i64) as u64);
            l.v16 = ((l.v56 as i64) as u64);
            return Some(if ((l.v13 as i64) != 0_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(74);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(if ((l.v7 as i64) >= (l.v16 as i64)) { 88 } else { 145 });
        }
        88 => {
            l.v20 = l.src;
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            return Some(if true { 91 } else { 138 });
        }
        91 => {
            l.v26 = (((l.v7 as i64).wrapping_sub((l.v16 as i64))) as u64);
            l.v27 = (l.src.wrapping_add((l.v16 as i64)));
            return Some(if (((l.v7 as i64).wrapping_sub((l.v16 as i64))) > 15_i64) { 92 } else { 121 });
        }
        92 => {
            l.v29 = ((((l.v27.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v27)) as u64);
            return Some(if ((l.v29 as i64) != 0_i64) { 93 } else { 103 });
        }
        93 => {
            l.v28 = 0_i64;
            return Some(94);
        }
        94 => {
            return Some(if ((l.v27.wrapping_add(l.v28)) != 58_i64) { 95 } else { 102 });
        }
        95 => {
            return Some(if ((l.v29 as i64) == 0_i64) { 96 } else { 101 });
        }
        96 => {
            l.v30 = (((l.v26 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v29 as i64) <= ((l.v26 as i64).wrapping_sub(16_i64))) { 97 } else { 99 });
        }
        97 => {
            return Some(105);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(110);
        }
        100 => {
            return Some(101);
        }
        101 => {
            return Some(94);
        }
        102 => {
            return Some(120);
        }
        103 => {
            l.v30 = (((l.v26 as i64).wrapping_sub(16_i64)) as u64);
            l.v29 = (0_i64 as u64);
            return Some(104);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(if (((((l.v57.wrapping_add(((l.v16 as i64).wrapping_add((l.v29 as i64))))) ^ 4195730024608447034_i64) | (72340172838076672_i64.wrapping_sub(((l.v57.wrapping_add(((l.v16 as i64).wrapping_add((l.v29 as i64))))) ^ 4195730024608447034_i64)))) & (((l.v57.wrapping_add((((l.v16 as i64).wrapping_sub(8_i64)).wrapping_add((l.v29 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v57.wrapping_add((((l.v16 as i64).wrapping_sub(8_i64)).wrapping_add((l.v29 as i64))))) ^ 4195730024608447034_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 106 } else { 108 });
        }
        106 => {
            return Some(109);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v29 = ((l.v29 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v29 as i64) <= (l.v30 as i64)) { 104 } else { 109 });
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(if ((l.v26 as i64) == (l.v29 as i64)) { 111 } else { 113 });
        }
        111 => {
            l.v7 = ((l.v49 as i64) as u64);
            return Some(147);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v31 = (l.v27.wrapping_add((l.v29 as i64)));
            l.v7 = ((l.v49 as i64) as u64);
            l.v32 = 0_i64;
            return Some(114);
        }
        114 => {
            return Some(if ((l.v31.wrapping_add(l.v32)) != 58_i64) { 115 } else { 119 });
        }
        115 => {
            return Some(if (((l.v49 as i64).wrapping_sub(((l.v29 as i64).wrapping_sub((l.v16 as i64))))) == 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(147);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(114);
        }
        119 => {
            l.v28 = ((l.v29 as i64).wrapping_add(l.v32));
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x61d710 | source=crates/kr-net/src/match_service.rs:193 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_61d710_part3(l: &mut Locals61D710, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b76c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(131);
        }
        121 => {
            return Some(if ((l.v7 as i64) == (l.v16 as i64)) { 122 } else { 124 });
        }
        122 => {
            return Some(147);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v28 = 0_i64;
            return Some(125);
        }
        125 => {
            return Some(if ((l.v27.wrapping_add(l.v28)) != 58_i64) { 126 } else { 130 });
        }
        126 => {
            return Some(if ((l.v26 as i64) == 0_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(147);
        }
        128 => {
            return Some(129);
        }
        129 => {
            return Some(125);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v33 = (((l.v16 as i64).wrapping_add((l.v28.wrapping_add(1_i64)))) as u64);
            l.v34 = ((l.v28.wrapping_add((l.v16 as i64))) as u64);
            return Some(if ((l.v28.wrapping_add((l.v16 as i64))) < (l.v7 as i64)) { 132 } else { 134 });
        }
        132 => {
            return Some(138);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v16 = ((l.v16 as i64).wrapping_add((l.v28.wrapping_add(1_i64))) as u64);
            return Some(if ((l.v33 as i64) > (l.v7 as i64)) { 135 } else { 137 });
        }
        135 => {
            return Some(147);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(90);
        }
        138 => {
            l.v35 = ((l.src.wrapping_add((l.v34 as i64))) as i8);
            return Some(if ((l.v35 as i64) == 58_i64) { 139 } else { 141 });
        }
        139 => {
            return Some(142);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v16 = ((l.v16 as i64).wrapping_add((l.v28.wrapping_add(1_i64))) as u64);
            return Some(if ((l.v33 as i64) <= (l.v7 as i64)) { 89 } else { 142 });
        }
        142 => {
            return Some(if ((l.v35 as i64) == 58_i64) { 143 } else { 144 });
        }
        143 => {
            l.v7 = ((l.v34 as i64) as u64);
            return Some(144);
        }
        144 => {
            return Some(146);
        }
        145 => {
            l.v20 = l.src;
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            l.v21 = (sub_b7f660(&[(l.v20.wrapping_add((l.v52 as i64))), ((l.v7 as i64).wrapping_sub((l.v52 as i64)))]) as f64);
            let _ = sub_b76c10(&[l.v53, (l.v21 as i64)]);
            return Some(148);
        }
        148 => {
            let _ = ((l.a2.wrapping_add(112_i64)), l.v17);
            let _ = ((l.a2.wrapping_add(120_i64)), l.v51);
            let _ = ((l.a2.wrapping_add(128_i64)), l.v17);
            let _ = ((l.a2.wrapping_add(136_i64)), l.v53);
            let _ = ((l.a2.wrapping_add(144_i64)), l.v54);
            let _ = ((l.a2.wrapping_add(152_i64)), l.v55);
            let _ = sub_b70a60(&[l.ptr, 0_i64, 7_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -1_i64) { 149 } else { 155 });
        }
        149 => {
            l.v24 = (l.ptr.wrapping_add(1_i64));
            l.v23 = (l.ptr.wrapping_add(2_i64));
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 150 } else { 152 });
        }
        150 => {
            let _ = ((l.a2.wrapping_add(160_i64)), (l.ptr.wrapping_add(0_i64)));
            let _ = ((l.a2.wrapping_add(168_i64)), l.v24);
            let _ = ((l.a2.wrapping_add(176_i64)), l.v23);
            let _ = sub_b70d20(&[0_i64, 7_i64]);
            return Some(156);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 153 } else { 154 });
        }
        153 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(154);
        }
        154 => {
            return Some(155);
        }
        155 => {
            let _ = ((l.a2.wrapping_add(160_i64)), -1_i64);
            return Some(156);
        }
        156 => {
            return Some(if (0_i64 != 2_i64) { 157 } else { 158 });
        }
        157 => {
            let _ = sub_1a8e10(&[l.v24, l.v25, l.v22, l.v23]);
            return Some(158);
        }
        158 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || ({ let _ = ({ l.v38 = 0_i64; (l.v38 as i64) }); ({ let _ = ({ l.v37 = _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64]); (l.v37 as i64) }); ({ let _ = ({ l.v36 = (__OFSUB__(&[l.v38, l.v37]) != 0_i64); (l.v36 as i64) }); (l.v38 != l.v37) }) }) }))) { 159 } else { 160 });
        }
        159 => {
            let _ = sub_1a1370(&[0_i64]);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x61d710 | source=crates/kr-net/src/match_service.rs:193 | blocks=160..178
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_61d710_part4(l: &mut Locals61D710, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_61dfc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4ccf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v39 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v39 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v36 as i64)) | (if (l.v39 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 161 } else { 162 });
        }
        161 => {
            let _ = BUG(&[]);
            return Some(162);
        }
        162 => {
            l.v40 = 0_i64;
            l.v41 = 0_i64;
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 163 } else { 164 });
        }
        163 => {
            let _ = sub_1a1100(&[0_i64]);
            return Some(164);
        }
        164 => {
            let _ = ((l.a2.wrapping_add(184_i64)), l.v40);
            let _ = ((l.a2.wrapping_add(192_i64)), l.v41);
            l.v42 = (l.v40.wrapping_add(((((l.v41.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64))));
            let _ = ((l.a2.wrapping_add(200_i64)), l.v42);
            let _ = ((l.a2.wrapping_add(208_i64)), l.v43);
            let _ = ({ let _ = l.ptr; ({ let _ = l.v42; (l.v58 as i64) }) });
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -2_i64) { 165 } else { 168 });
        }
        165 => {
            return Some(166);
        }
        166 => {
            let _ = (l.v4, -1_i64);
            l.result = (3_i64 as i8);
            return Some(176);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            let _ = qmemcpy(&[l.v59, l.ptr, 24_i64]);
            l.v44 = (l.a2.wrapping_add(200_i64));
            l.v45 = (l.a2.wrapping_add(208_i64));
            return Some(if (l.v45 != 0_i64) { 170 } else { 171 });
        }
        170 => {
            let _ = (l.a2.wrapping_add(200_i64));
            return Some(171);
        }
        171 => {
            return Some(if ((l.v45.wrapping_add(8_i64)) != 0_i64) { 172 } else { 173 });
        }
        172 => {
            let _ = free(&[l.v44]);
            return Some(173);
        }
        173 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(184_i64))]) == 0_i64) { 174 } else { 175 });
        }
        174 => {
            let _ = sub_19bff20(&[(l.a2.wrapping_add(184_i64))]);
            return Some(175);
        }
        175 => {
            l.v64 = (l.a2.wrapping_add(176_i64));
            l.v63 = ((l.a2.wrapping_add(160_i64)) as i128);
            l.v66 = ((l.a2.wrapping_add(64_i64)) as i128);
            l.v67 = (l.a2.wrapping_add(80_i64));
            let _ = ((l.v68.wrapping_add(3_i64)), (l.a2.wrapping_add(88_i64)));
            let _ = ((l.v68.wrapping_add(5_i64)), (l.a2.wrapping_add(104_i64)));
            let _ = ((l.ptr.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.ptr.wrapping_add(3_i64)), -1_i64);
            l.v65 = -1_i64;
            let _ = qmemcpy(&[l.v68, l.v59, 24_i64]);
            let _ = sub_b4ccf0(&[(l.v4.wrapping_add(72_i64)), (l.a2.wrapping_add(120_i64)), (l.a2.wrapping_add(128_i64)), (l.a2.wrapping_add(144_i64)), (l.a2.wrapping_add(152_i64)), l.ptr, (l.a2.wrapping_add(217_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a2.wrapping_add(128_i64)));
            l.v60 = ((l.a2.wrapping_add(112_i64)) as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.a2.wrapping_add(136_i64)));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.a2.wrapping_add(152_i64)));
            let _ = sub_61dfc0(&[l.ptr]);
            l.v46 = ((l.v60 as i64) as i128);
            l.v47 = (0_i64 as i128);
            let _ = ((l.v4.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v4.wrapping_add(1_i64)), (l.v47 as i64));
            let _ = (l.v4, (l.v46 as i64));
            let _ = ((l.v4.wrapping_add(6_i64)), -1_i64);
            let _ = ((l.v4.wrapping_add(12_i64)), -1_i64);
            let _ = ((l.v4.wrapping_add(120_i64)), -1_i64);
            let _ = ((l.v4.wrapping_add(152_i64)), 2_i64);
            let _ = ((l.v4.wrapping_add(160_i64)), 0_i64);
            l.result = (1_i64 as i8);
            return Some(176);
        }
        176 => {
            let _ = ((l.a2.wrapping_add(216_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        177 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x61d710 | size=2209B | source=crates/kr-net/src/match_service.rs:193
// attributed_module=kr_net::match_service | attr_crate=kr-net | attr_source=crates/kr-net/src/match_service.rs:193 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_61d710(mut a1: i64, mut a2: i64, mut a3: u64) -> i8 {
    let mut l = Locals61D710 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        result: 0_i8,
        src: 0_i64,
        v10: 0_u64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i8,
        v14: 0_u64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0.0_f64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_u64,
        v34: 0_u64,
        v35: 0_i8,
        v36: false,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i64,
        v49: 0_u64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i128,
        v63: 0_i128,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i128,
        v67: 0_i64,
        v68: 0_i64,
        v7: 0_u64,
        v8: 0_i64,
        v9: 0_i8,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_61d710_part0(&mut l, _pc),
            1 => sub_61d710_part1(&mut l, _pc),
            2 => sub_61d710_part2(&mut l, _pc),
            3 => sub_61d710_part3(&mut l, _pc),
            4 => sub_61d710_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xf31f8e | source=crates/kr-net/src/match_service.rs:228 | blocks=73 | chunks=2
#[allow(dead_code)]
struct LocalsF31F8E {
    a1: i64,
    a2: i64,
    a3: i64,
    ptr: i64,
    src: i64,
    v10: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v40: i64,
    v42: i64,
    v43: i64,
    v44: i32,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v5: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
    _ret: i64,
}

// split-helper 1/2 | addr=0xf31f8e | source=crates/kr-net/src/match_service.rs:228 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f31f8e_part0(l: &mut LocalsF31F8E, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1a71d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f7e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = sub_351dc0(&[0_i64, l.a2, l.a3, 0_i64, 0_i64]);
            let _ = ((l.v47.wrapping_add(13_i64)), 0_i64);
            let _ = ((l.v47.wrapping_add(14_i64)), l.a3);
            let _ = ((((l.v47.wrapping_add(15_i64)) as u16) as i64), 1_i64);
            l.v5 = (l.v47.wrapping_add(9_i64));
            let _ = sub_5f7e90(&[0_i64, 0_i64]);
            return Some(if ((((l.v42.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 1 } else { 2 });
        }
        1 => {
            l.v6 = ((l.v42.wrapping_add(1_i64)).wrapping_sub((l.v47.wrapping_add(13_i64))));
            l.v7 = ((l.v47.wrapping_add(13_i64)).wrapping_add(l.v5));
            let _ = ((l.v47.wrapping_add(13_i64)), (l.v42.wrapping_add(2_i64)));
            return Some(12);
        }
        2 => {
            return Some(if ((((((l.v47.wrapping_add(15_i64)) as u64) >> 8) as u8) as i64) != 0_i64) { 3 } else { 5 });
        }
        3 => {
            return Some(14);
        }
        4 => {
            return Some(5);
        }
        5 => {
            let _ = ((((((l.v47.wrapping_add(15_i64)) as u64) >> 8) as u8) as i64), 1_i64);
            return Some(if ((((l.v47.wrapping_add(15_i64)) as u8) as i64) == 1_i64) { 6 } else { 7 });
        }
        6 => {
            l.v8 = (l.v47.wrapping_add(13_i64));
            l.v9 = (l.v47.wrapping_add(14_i64));
            return Some(11);
        }
        7 => {
            l.v8 = (l.v47.wrapping_add(13_i64));
            l.v9 = (l.v47.wrapping_add(14_i64));
            return Some(if ((l.v47.wrapping_add(14_i64)) == (l.v47.wrapping_add(13_i64))) { 8 } else { 10 });
        }
        8 => {
            return Some(14);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v6 = (l.v9.wrapping_sub(l.v8));
            l.v7 = ((l.v47.wrapping_add(9_i64)).wrapping_add(l.v8));
            return Some(12);
        }
        12 => {
            l.v10 = malloc(&[0_i64]);
            return Some(if (l.v10 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(14);
        }
        14 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(15);
        }
        15 => {
            l.v12 = l.v10;
            l.v37 = l.a1;
            let _ = (l.v10, l.v7);
            let _ = ((l.v10.wrapping_add(1_i64)), l.v6);
            l.v38 = 4_i64;
            l.ptr = l.v10;
            l.v40 = 1_i64;
            let _ = qmemcpy(&[l.v42, l.v47, 0_i64]);
            l.v14 = l.v48;
            l.v13 = l.v43;
            return Some(if ((((((l.v47.wrapping_add(15_i64)) as u64) >> 8) as u8) as i64) != 0_i64) { 16 } else { 17 });
        }
        16 => {
            l.v15 = 1_i64;
            return Some(34);
        }
        17 => {
            l.v15 = 1_i64;
            l.v22 = 24_i64;
            return Some(18);
        }
        18 => {
            l.v23 = (l.v42.wrapping_add(9_i64));
            let _ = sub_5f7e90(&[0_i64, 0_i64]);
            return Some(if ((l.v44 as i64) == 1_i64) { 19 } else { 20 });
        }
        19 => {
            l.v24 = (l.v45.wrapping_sub((l.v42.wrapping_add(13_i64))));
            l.v25 = ((l.v42.wrapping_add(13_i64)).wrapping_add(l.v23));
            let _ = ((l.v42.wrapping_add(13_i64)), l.v46);
            return Some(30);
        }
        20 => {
            return Some(if ((((((l.v42.wrapping_add(15_i64)) as u64) >> 8) as u8) as i64) != 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(33);
        }
        22 => {
            return Some(23);
        }
        23 => {
            let _ = ((((((l.v42.wrapping_add(15_i64)) as u64) >> 8) as u8) as i64), 1_i64);
            return Some(if ((((l.v42.wrapping_add(15_i64)) as u8) as i64) == 1_i64) { 24 } else { 25 });
        }
        24 => {
            l.v26 = (l.v42.wrapping_add(13_i64));
            l.v27 = (l.v42.wrapping_add(14_i64));
            return Some(29);
        }
        25 => {
            l.v26 = (l.v42.wrapping_add(13_i64));
            l.v27 = (l.v42.wrapping_add(14_i64));
            return Some(if ((l.v42.wrapping_add(14_i64)) == (l.v42.wrapping_add(13_i64))) { 26 } else { 28 });
        }
        26 => {
            return Some(33);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v24 = (l.v27.wrapping_sub(l.v26));
            l.v25 = ((l.v42.wrapping_add(9_i64)).wrapping_add(l.v26));
            return Some(30);
        }
        30 => {
            return Some(if (l.v15 == l.v38) { 31 } else { 32 });
        }
        31 => {
            let _ = sub_1a71d0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v12 = l.ptr;
            return Some(32);
        }
        32 => {
            let _ = ((l.v12.wrapping_add((l.v22.wrapping_sub(8_i64)))), l.v25);
            let _ = ((l.v12.wrapping_add(l.v22)), l.v24);
            l.v40 = 0_i64;
            l.v22 = (l.v22 as i64).wrapping_add(16_i64);
            return Some(if ((((((l.v42.wrapping_add(15_i64)) as u64) >> 8) as u8) as i64) != 1_i64) { 18 } else { 33 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v16 = l.v38;
            l.v17 = l.ptr;
            l.v18 = l.ptr;
            l.v19 = (l.ptr.wrapping_add(1_i64));
            return Some(if (l.v15 >= 2_i64) { 35 } else { 59 });
        }
        35 => {
            return Some(if (l.v19 < 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(45);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if (l.v19 == 0_i64) { 39 } else { 41 });
        }
        39 => {
            l.v21 = 1_i64;
            return Some(43);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0xf31f8e | source=crates/kr-net/src/match_service.rs:228 | blocks=40..73
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_f31f8e_part1(l: &mut LocalsF31F8E, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_f2240a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f32344 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v20 = malloc(&[({ let _ = (0_i64, [(l.ptr.wrapping_add(1_i64))]); 0_i64 })]);
            return Some(if (l.v20 != 0_i64) { 42 } else { 56 });
        }
        42 => {
            l.v21 = l.v20;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(43);
        }
        43 => {
            l.v15 = (l.v17.wrapping_add(3_i64));
            return Some(if (l.v15 < 0_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(46);
        }
        46 => {
            return Some(if (l.v15 == 0_i64) { 47 } else { 49 });
        }
        47 => {
            l.v31 = 1_i64;
            return Some(51);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.src = (l.v17.wrapping_add(2_i64));
            l.v30 = malloc(&[0_i64]);
            return Some(if (l.v30 != 0_i64) { 50 } else { 53 });
        }
        50 => {
            l.v31 = l.v30;
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            return Some(51);
        }
        51 => {
            let _ = ((l.v42.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.v42.wrapping_add(3_i64)), -1_i64);
            let _ = ((((l.v42.wrapping_add(12_i64)) as u8) as i64), -1_i64);
            let _ = ((l.v42.wrapping_add(6_i64)), l.v19);
            let _ = ((l.v42.wrapping_add(7_i64)), l.v21);
            let _ = ((l.v42.wrapping_add(8_i64)), l.v19);
            let _ = ((l.v42.wrapping_add(9_i64)), l.v15);
            let _ = ((l.v42.wrapping_add(10_i64)), l.v31);
            let _ = ((l.v42.wrapping_add(11_i64)), l.v15);
            return Some(69);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            l._ret = sub_f32344(&[0_i64, 0_i64, 0_i64, 0_i64]);
            return None;
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(57);
        }
        57 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(54);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if (l.v19 < 0_i64) { 60 } else { 62 });
        }
        60 => {
            return Some(45);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if (l.v19 != 0_i64) { 63 } else { 67 });
        }
        63 => {
            l.v28 = malloc(&[({ let _ = (0_i64, [(l.ptr.wrapping_add(1_i64))]); 0_i64 })]);
            return Some(if (l.v28 == 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(57);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v29 = l.v28;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(68);
        }
        67 => {
            l.v29 = 1_i64;
            return Some(68);
        }
        68 => {
            let _ = ((l.v42.wrapping_add(0_i64)), -1_i64);
            let _ = ((l.v42.wrapping_add(6_i64)), -1_i64);
            let _ = ((((l.v42.wrapping_add(12_i64)) as u8) as i64), -1_i64);
            let _ = ((l.v42.wrapping_add(3_i64)), l.v19);
            let _ = ((l.v42.wrapping_add(4_i64)), l.v29);
            let _ = ((l.v42.wrapping_add(5_i64)), l.v19);
            return Some(69);
        }
        69 => {
            let _ = ((l.v43.wrapping_add(32_i64)), 2_i64);
            let _ = ((l.v43.wrapping_add(0_i64)), -1_i64);
            return Some(if (l.v16 != 0_i64) { 70 } else { 71 });
        }
        70 => {
            let _ = free(&[0_i64]);
            return Some(71);
        }
        71 => {
            l._ret = sub_f2240a(&[0_i64, 0_i64]);
            return None;
        }
        72 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xf31f8e | size=950B | source=crates/kr-net/src/match_service.rs:228
// attributed_module=kr_net::match_service | attr_crate=kr-net | attr_source=crates/kr-net/src/match_service.rs:228 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_f31f8e(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = LocalsF31F8E {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v40: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i32,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v5: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_f31f8e_part0(&mut l, _pc),
            1 => sub_f31f8e_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
