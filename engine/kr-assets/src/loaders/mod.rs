// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/loaders/mod.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

pub mod fbx;
pub mod gltf;
pub mod gltf_pre;
pub mod image;
pub mod obj;

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x905e70 | source=crates/kr-assets/src/loaders/mod.rs:14 | blocks=207 | chunks=6
#[allow(dead_code)]
struct Locals905E70 {
    a1: i64,
    a2: i64,
    a3: u64,
    i: i64,
    ptr: i64,
    v10: u64,
    v11: i64,
    v13: u64,
    v14: i64,
    v15: u64,
    v16: i64,
    v17: i64,
    v18: u64,
    v19: u64,
    v20: i8,
    v21: u64,
    v22: bool,
    v23: u64,
    v24: i64,
    v25: u64,
    v26: u64,
    v27: i64,
    v28: u64,
    v29: u64,
    v30: u64,
    v31: i64,
    v32: i8,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: bool,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: u32,
    v43: i32,
    v44: i32,
    v45: i32,
    v46: u8,
    v48: u64,
    v49: u32,
    v50: u8,
    v51: i8,
    v52: u32,
    v53: i8,
    v54: u32,
    v55: i64,
    v56: i64,
    v57: i32,
    v58: i8,
    v59: i8,
    v6: f64,
    v60: i8,
    v61: i64,
    v62: i32,
    v63: i32,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: u64,
    v69: i64,
    v7: u64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i128,
    v74: i64,
    v75: i64,
    v76: i64,
    v78: i128,
    v79: i64,
    v8: i64,
    v9: u64,
}

// split-helper 1/6 | addr=0x905e70 | source=crates/kr-assets/src/loaders/mod.rs:14 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_905e70_part0(l: &mut Locals905E70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v47;
            return Some(if (((l.a3 as i64) < 5_i64) || (bcmp(&[0_i64, l.a2, 5_i64]) != 0_i64)) { 1 } else { 3 });
        }
        1 => {
            let _ = (l.a1, -1_i64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v71 = l.a1;
            l.v7 = (((l.a3 as i64).wrapping_sub(5_i64)) as u64);
            l.v8 = (l.a2.wrapping_add(5_i64));
            l.v69 = l.a2;
            l.v76 = (l.a2.wrapping_add(13_i64));
            l.v9 = (0_i64 as u64);
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 54 });
        }
        6 => {
            l.v10 = (((l.v7 as i64).wrapping_sub((l.v9 as i64))) as u64);
            l.v11 = (l.v8.wrapping_add((l.v9 as i64)));
            return Some(if (((l.v7 as i64).wrapping_sub((l.v9 as i64))) <= 15_i64) { 7 } else { 18 });
        }
        7 => {
            return Some(if ((l.v7 as i64) == (l.v9 as i64)) { 8 } else { 10 });
        }
        8 => {
            return Some(60);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.i = 0_i64;
            return Some(11);
        }
        11 => {
            return Some(if ((l.v11.wrapping_add(l.i)) != 44_i64) { 12 } else { 16 });
        }
        12 => {
            return Some(if ((l.v10 as i64) == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(60);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(11);
        }
        16 => {
            return Some(47);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v13 = ((((l.v11.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v11)) as u64);
            return Some(if ((l.v13 as i64) != 0_i64) { 19 } else { 30 });
        }
        19 => {
            l.i = 0_i64;
            return Some(20);
        }
        20 => {
            return Some(if (l.i != (l.v13 as i64)) { 21 } else { 26 });
        }
        21 => {
            return Some(if ((l.v11.wrapping_add(l.i)) == 44_i64) { 23 } else { 25 });
        }
        22 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(20);
        }
        23 => {
            return Some(47);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(20);
        }
        26 => {
            l.v14 = l.v8;
            l.v15 = (((l.v10 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v13 as i64) > ((l.v10 as i64).wrapping_sub(16_i64))) { 27 } else { 29 });
        }
        27 => {
            return Some(37);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(31);
        }
        30 => {
            l.v14 = l.v8;
            l.v15 = (((l.v10 as i64).wrapping_sub(16_i64)) as u64);
            l.v13 = (0_i64 as u64);
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            return Some(if (((((l.v76.wrapping_add(((l.v9 as i64).wrapping_add((l.v13 as i64))))) ^ 3182967604875373612_i64) | (72340172838076672_i64.wrapping_sub(((l.v76.wrapping_add(((l.v9 as i64).wrapping_add((l.v13 as i64))))) ^ 3182967604875373612_i64)))) & (((l.v76.wrapping_add((((l.v9 as i64).wrapping_sub(8_i64)).wrapping_add((l.v13 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v76.wrapping_add((((l.v9 as i64).wrapping_sub(8_i64)).wrapping_add((l.v13 as i64))))) ^ 3182967604875373612_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(36);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v13 = ((l.v13 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v13 as i64) <= (l.v15 as i64)) { 32 } else { 36 });
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(if ((l.v10 as i64) == (l.v13 as i64)) { 38 } else { 40 });
        }
        38 => {
            return Some(60);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x905e70 | source=crates/kr-assets/src/loaders/mod.rs:14 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_905e70_part1(l: &mut Locals905E70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_352c50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v8 = l.v14;
            l.v16 = (l.v11.wrapping_add((l.v13 as i64)));
            l.v17 = 0_i64;
            return Some(41);
        }
        41 => {
            return Some(if ((l.v16.wrapping_add(l.v17)) != 44_i64) { 42 } else { 46 });
        }
        42 => {
            return Some(if (((l.v7 as i64).wrapping_sub(((l.v13 as i64).wrapping_sub((l.v9 as i64))))) == 0_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(60);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(41);
        }
        46 => {
            l.i = ((l.v13 as i64).wrapping_add(l.v17));
            return Some(47);
        }
        47 => {
            l.v18 = ((l.i.wrapping_add(((l.v9 as i64).wrapping_add(1_i64)))) as u64);
            l.v19 = (((l.v9 as i64).wrapping_add(l.i)) as u64);
            return Some(if ((l.v19 as i64) < (l.v7 as i64)) { 48 } else { 50 });
        }
        48 => {
            return Some(54);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v9 = ((l.v18 as i64) as u64);
            return Some(if ((l.v18 as i64) > (l.v7 as i64)) { 51 } else { 53 });
        }
        51 => {
            return Some(60);
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(5);
        }
        54 => {
            l.v20 = ((l.v8.wrapping_add((l.v19 as i64))) as i8);
            return Some(if ((l.v18 as i64) > (l.v7 as i64)) { 55 } else { 57 });
        }
        55 => {
            return Some(58);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v9 = ((l.v18 as i64) as u64);
            return Some(if ((l.v20 as i64) != 44_i64) { 4 } else { 58 });
        }
        58 => {
            return Some(if ((l.v20 as i64) != 44_i64) { 59 } else { 62 });
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = (l.a1, -1_i64);
            return None;
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v21 = (((l.v19 as i64).wrapping_add(1_i64)) as u64);
            l.v22 = ((if ((l.v7 as i64) <= ((l.v19 as i64).wrapping_add(1_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v23 = (((l.v7 as i64).wrapping_sub(((l.v19 as i64).wrapping_add(1_i64)))) as u64);
            return Some(if ((!((l.v22 as i64) != 0_i64)) && ((l.v8.wrapping_add((l.v21 as i64))) < -64_i64)) { 63 } else { 64 });
        }
        63 => {
            let _ = sub_1726a0(&[l.v8, ((l.a3 as i64).wrapping_sub(5_i64)), ((l.v19 as i64).wrapping_add(1_i64)), ((l.a3 as i64).wrapping_sub(5_i64)), 0_i64, (l.v6 as i64)]);
            return Some(64);
        }
        64 => {
            l.v76 = (l.v8.wrapping_add((l.v19 as i64)));
            l.v24 = (l.v8.wrapping_add((l.v21 as i64)));
            l.v25 = (0_i64 as u64);
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if true { 67 } else { 90 });
        }
        67 => {
            l.v26 = (((l.v19 as i64).wrapping_sub((l.v25 as i64))) as u64);
            l.v27 = (l.v8.wrapping_add((l.v25 as i64)));
            return Some(if (((l.v19 as i64).wrapping_sub((l.v25 as i64))) > 15_i64) { 68 } else { 73 });
        }
        68 => {
            l.v29 = ((l.v25 as i64) as u64);
            return Some(if ((sub_352c50(&[59_i64, l.v27, (l.v26 as i64)]) & 1_i64) == 0_i64) { 69 } else { 72 });
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v31 = (l.v19 as i64);
            return Some(97);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v28 = ((l.v26 as i64) as u64);
            l.v25 = ((l.v29 as i64) as u64);
            return Some(83);
        }
        73 => {
            return Some(if ((l.v19 as i64) == (l.v25 as i64)) { 74 } else { 76 });
        }
        74 => {
            return Some(70);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v28 = (0_i64 as u64);
            return Some(77);
        }
        77 => {
            return Some(if ((l.v27.wrapping_add((l.v28 as i64))) != 59_i64) { 78 } else { 82 });
        }
        78 => {
            return Some(if ((l.v26 as i64) == 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(70);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x905e70 | source=crates/kr-assets/src/loaders/mod.rs:14 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_905e70_part2(l: &mut Locals905E70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_910d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(77);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v30 = (((l.v25 as i64).wrapping_add(((l.v28 as i64).wrapping_add(1_i64)))) as u64);
            l.v31 = ((l.v28 as i64).wrapping_add((l.v25 as i64)));
            return Some(if (((l.v28 as i64).wrapping_add((l.v25 as i64))) < (l.v19 as i64)) { 84 } else { 86 });
        }
        84 => {
            return Some(90);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v25 = ((l.v25 as i64).wrapping_add(((l.v28 as i64).wrapping_add(1_i64))) as u64);
            return Some(if ((l.v30 as i64) > (l.v19 as i64)) { 87 } else { 89 });
        }
        87 => {
            return Some(70);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(66);
        }
        90 => {
            l.v32 = ((l.v8.wrapping_add(l.v31)) as i8);
            return Some(if ((l.v32 as i64) == 59_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(94);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v25 = ((l.v30 as i64) as u64);
            return Some(if ((l.v30 as i64) <= (l.v19 as i64)) { 65 } else { 94 });
        }
        94 => {
            return Some(if ((l.v32 as i64) != 59_i64) { 95 } else { 96 });
        }
        95 => {
            l.v31 = (l.v19 as i64);
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(if (l.v31 < 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = sub_16c9a0(&[(l.v25 as i64), l.v27, (l.v26 as i64)]);
            return Some(99);
        }
        99 => {
            l.v72 = l.v24;
            return Some(if (l.v31 != 0_i64) { 100 } else { 104 });
        }
        100 => {
            l.v33 = l.v8;
            l.v34 = sub_308640(&[l.v31, 1_i64]);
            return Some(if (l.v34 == 0_i64) { 101 } else { 103 });
        }
        101 => {
            let _ = sub_16c973(&[1_i64, l.v31]);
            let _ = sub_906540(&[l.v67, (l.v68 as i64), l.v66]);
            return None;
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v35 = l.v34;
            let _ = memcpy(&[l.v34, l.v33, l.v31]);
            return Some(105);
        }
        104 => {
            l.v35 = (0_i64.wrapping_add(1_i64));
            return Some(105);
        }
        105 => {
            return Some(if (((l.v19 as i64) < 7_i64) || (bcmp(&[(0_i64.wrapping_add(5_i64)), (l.v76.wrapping_sub(7_i64)), 7_i64]) != 0_i64)) { 106 } else { 108 });
        }
        106 => {
            let _ = sub_910d10(&[(l.v71.wrapping_add(3_i64)), l.v72, (l.v23 as i64)]);
            let _ = (l.v71, l.v31);
            let _ = ((l.v71.wrapping_add(1_i64)), l.v35);
            let _ = ((l.v71.wrapping_add(2_i64)), l.v31);
            return None;
        }
        107 => {
            return Some(108);
        }
        108 => {
            let _ = ((l.v73 as i64), 0_i64);
            let _ = (((l.v73 as i64).wrapping_add(1_i64)), 1_i64);
            l.v74 = 0_i64;
            l.v75 = l.v31;
            l.ptr = l.v35;
            return Some(if (((l.v19 as i64).wrapping_add(6_i64)) == (l.a3 as i64)) { 109 } else { 111 });
        }
        109 => {
            l.v36 = (1_i64 != 0_i64);
            l.v37 = (0_i64.wrapping_add(1_i64));
            l.v38 = 0_i64;
            return Some(176);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v39 = (l.v69.wrapping_add((l.a3 as i64)));
            l.v40 = 1_i64;
            l.v38 = 0_i64;
            l.v70 = l.v39;
            l.v41 = l.v72;
            return Some(112);
        }
        112 => {
            return Some(if (2_i64 != 0_i64) { 113 } else { 175 });
        }
        113 => {
            l.v42 = (l.v41 as u32);
            return Some(if (((l.v42 as i64) & 128_i64) != 0_i64) { 114 } else { 121 });
        }
        114 => {
            l.v43 = (((l.v42 as i64) & 31_i64) as i32);
            l.v44 = (((l.v41.wrapping_add(1_i64)) & 63_i64) as i32);
            return Some(if ((l.v42 as i64) <= 223_i64) { 115 } else { 116 });
        }
        115 => {
            l.v41 = (l.v41 as i64).wrapping_add(2_i64);
            l.v42 = (((l.v44 as i64) | ((l.v43 as i64).wrapping_shl((6_i64 as u32)))) as u32);
            return Some(120);
        }
        116 => {
            l.v45 = ((((l.v44 as i64).wrapping_shl((6_i64 as u32))) | ((l.v41.wrapping_add(2_i64)) & 63_i64)) as i32);
            return Some(if ((l.v42 as i64) < 240_i64) { 117 } else { 118 });
        }
        117 => {
            l.v41 = (l.v41 as i64).wrapping_add(3_i64);
            l.v42 = ((((l.v43 as i64).wrapping_shl((12_i64 as u32))) | (l.v45 as i64)) as u32);
            return Some(119);
        }
        118 => {
            l.v46 = ((l.v41.wrapping_add(3_i64)) as u8);
            l.v41 = (l.v41 as i64).wrapping_add(4_i64);
            l.v42 = (((((l.v43 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v45 as i64).wrapping_shl((6_i64 as u32))) | ((l.v46 as i64) & 63_i64))) as u32);
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x905e70 | source=crates/kr-assets/src/loaders/mod.rs:14 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_905e70_part3(l: &mut Locals905E70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(122);
        }
        121 => {
            l.v41 = (l.v41 as i64).wrapping_add(1_i64) as i64;
            return Some(122);
        }
        122 => {
            return Some(if ((((l.v42 as i64).wrapping_sub(9_i64)) < 5_i64) || ((l.v42 as i64) == 32_i64)) { 123 } else { 125 });
        }
        123 => {
            return Some(167);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(if ((l.v42 as i64) < 133_i64) { 126 } else { 128 });
        }
        126 => {
            let _ = (0_i64, (if ((l.v42 as i64) < 128_i64) { 1_i64 } else { 0_i64 }));
            l.v48 = ((2_i64.wrapping_sub(0_i64)) as u64);
            return Some(152);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v49 = (((l.v42 as i64).wrapping_shr((8_i64 as u32))) as u32);
            return Some(if (((l.v42 as i64).wrapping_shr((8_i64 as u32))) > 31_i64) { 129 } else { 137 });
        }
        129 => {
            return Some(if ((l.v49 as i64) == 32_i64) { 130 } else { 131 });
        }
        130 => {
            l.v50 = (((0_i64.wrapping_add((l.v42 as i64))).wrapping_shr((1_i64 as u32))) as u8);
            return Some(135);
        }
        131 => {
            return Some(if ((l.v49 as i64) != 48_i64) { 132 } else { 134 });
        }
        132 => {
            return Some(148);
        }
        133 => {
            return Some(134);
        }
        134 => {
            l.v50 = ((if ((l.v42 as i64) == 12288_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(135);
        }
        135 => {
            return Some(139);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(if ((l.v49 as i64) == 0_i64) { 138 } else { 144 });
        }
        138 => {
            l.v50 = ((0_i64.wrapping_add((l.v42 as i64))) as u8);
            return Some(139);
        }
        139 => {
            return Some(if (((l.v50 as i64) & 1_i64) == 0_i64) { 140 } else { 142 });
        }
        140 => {
            return Some(148);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v39 = l.v70;
            return Some(167);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(if ((l.v49 as i64) == 22_i64) { 145 } else { 147 });
        }
        145 => {
            l.v50 = ((if ((l.v42 as i64) == 5760_i64) { 1_i64 } else { 0_i64 }) as u8);
            return Some(139);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(if ((l.v42 as i64) >= 2048_i64) { 149 } else { 150 });
        }
        149 => {
            l.v48 = ((4_i64.wrapping_sub((if ((l.v42 as i64) < 0_i64) { 1_i64 } else { 0_i64 }))) as u64);
            return Some(151);
        }
        150 => {
            l.v48 = (2_i64 as u64);
            return Some(151);
        }
        151 => {
            let _ = (((0_i64 as u8) as i64), 0_i64);
            l.v39 = l.v70;
            return Some(152);
        }
        152 => {
            return Some(if ((l.v48 as i64) > ((l.v73 as i64).wrapping_sub(l.v38))) { 153 } else { 157 });
        }
        153 => {
            let _ = sub_1925a0(&[(l.v73 as i64), l.v38, (l.v48 as i64), 1_i64, 1_i64]);
            l.v40 = ((l.v73 as i64).wrapping_add(1_i64));
            return Some(if (!(0_i64 != 0_i64)) { 154 } else { 156 });
        }
        154 => {
            return Some(159);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(173);
        }
        157 => {
            return Some(if (!(0_i64 != 0_i64)) { 158 } else { 172 });
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v51 = ((((l.v42 as i64) & 63_i64) | 128_i64) as i8);
            l.v52 = (((l.v42 as i64).wrapping_shr((6_i64 as u32))) as u32);
            return Some(if ((l.v42 as i64) >= 2048_i64) { 160 } else { 164 });
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x905e70 | source=crates/kr-assets/src/loaders/mod.rs:14 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_905e70_part4(l: &mut Locals905E70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_8f70a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v53 = ((((l.v52 as i64) & 63_i64) | 128_i64) as i8);
            l.v54 = (((l.v42 as i64).wrapping_shr((12_i64 as u32))) as u32);
            return Some(if ((l.v42 as i64) > 65535_i64) { 161 } else { 162 });
        }
        161 => {
            let _ = ((l.v40.wrapping_add(l.v38)), (((l.v42 as i64).wrapping_shr((18_i64 as u32))) | 240_i64));
            let _ = ((l.v40.wrapping_add((l.v38.wrapping_add(1_i64)))), (((l.v54 as i64) & 63_i64) | 128_i64));
            let _ = ((l.v40.wrapping_add((l.v38.wrapping_add(2_i64)))), (l.v53 as i64));
            let _ = ((l.v40.wrapping_add((l.v38.wrapping_add(3_i64)))), (l.v51 as i64));
            return Some(163);
        }
        162 => {
            let _ = ((l.v40.wrapping_add(l.v38)), ((l.v54 as i64) | 224_i64));
            let _ = ((l.v40.wrapping_add((l.v38.wrapping_add(1_i64)))), (l.v53 as i64));
            let _ = ((l.v40.wrapping_add((l.v38.wrapping_add(2_i64)))), (l.v51 as i64));
            return Some(163);
        }
        163 => {
            return Some(165);
        }
        164 => {
            let _ = ((l.v40.wrapping_add(l.v38)), ((l.v52 as i64) | 192_i64));
            let _ = ((l.v40.wrapping_add((l.v38.wrapping_add(1_i64)))), (l.v51 as i64));
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v38 = (l.v38 as i64).wrapping_add((l.v48 as i64));
            l.v74 = l.v38;
            return Some(167);
        }
        167 => {
            return Some(if (l.v41 != l.v39) { 168 } else { 170 });
        }
        168 => {
            return Some(112);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(175);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            let _ = ((l.v40.wrapping_add(l.v38)), (l.v42 as i64));
            return Some(166);
        }
        174 => {
            return Some(112);
        }
        175 => {
            l.v37 = ((l.v73 as i64).wrapping_add(1_i64));
            l.v36 = ((if ((l.v73 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(176);
        }
        176 => {
            let _ = sub_8f70a0(&[(l.v73 as i64), 0_i64, l.v37, l.v38]);
            return Some(if ((l.v73 as i64) == -1_i64) { 177 } else { 198 });
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(if (l.v38 != 0_i64) { 179 } else { 196 });
        }
        179 => {
            l.v55 = l.v38;
            l.v56 = (l.v37.wrapping_add(l.v38));
            l.v57 = ((l.v56.wrapping_sub(1_i64)) as i32);
            return Some(if ((l.v57 as i64) >= 0_i64) { 180 } else { 184 });
        }
        180 => {
            l.v38 = (l.v56.wrapping_sub((1_i64.wrapping_sub(l.v37))));
            return Some(if ((l.v57 as i64) != 61_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(192);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(195);
        }
        184 => {
            l.v58 = ((l.v56.wrapping_sub(2_i64)) as i8);
            return Some(if ((l.v58 as i64) >= -64_i64) { 185 } else { 186 });
        }
        185 => {
            l.v61 = (l.v56.wrapping_sub(2_i64));
            l.v63 = (((l.v58 as i64) & 31_i64) as i32);
            return Some(190);
        }
        186 => {
            l.v59 = ((l.v56.wrapping_sub(3_i64)) as i8);
            return Some(if ((l.v59 as i64) >= -64_i64) { 187 } else { 188 });
        }
        187 => {
            l.v61 = (l.v56.wrapping_sub(3_i64));
            l.v62 = (((l.v59 as i64) & 15_i64) as i32);
            return Some(189);
        }
        188 => {
            l.v60 = ((l.v56.wrapping_sub(4_i64)) as i8);
            l.v61 = (l.v56.wrapping_sub(4_i64));
            l.v62 = (((((l.v60 as i64) & 7_i64).wrapping_shl((6_i64 as u32))) | ((l.v59 as i64) & 63_i64)) as i32);
            return Some(189);
        }
        189 => {
            l.v63 = ((((l.v62 as i64).wrapping_shl((6_i64 as u32))) | ((l.v58 as i64) & 63_i64)) as i32);
            return Some(190);
        }
        190 => {
            l.v38 = (l.v61.wrapping_sub(l.v37));
            return Some(if ((((l.v63 as i64).wrapping_shl((6_i64 as u32))) | ((l.v57 as i64) & 63_i64)) != 61_i64) { 191 } else { 194 });
        }
        191 => {
            return Some(192);
        }
        192 => {
            l.v64 = l.v37;
            return Some(197);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(178);
        }
        196 => {
            l.v64 = l.v37;
            l.v55 = 0_i64;
            return Some(197);
        }
        197 => {
            let _ = sub_8f70a0(&[(l.v78 as i64), 0_i64, l.v64, l.v55]);
            return Some(199);
        }
        198 => {
            l.v79 = l.v74;
            l.v78 = ((l.v73 as i64) as i128);
            return Some(199);
        }
        199 => {
            l.v65 = l.v75;
            return Some(if ((l.v78 as i64) == -1_i64) { 200 } else { 203 });
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x905e70 | source=crates/kr-assets/src/loaders/mod.rs:14 | blocks=200..207
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_905e70_part5(l: &mut Locals905E70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = (l.v71, -1_i64);
            return Some(if (l.v65 != 0_i64) { 201 } else { 202 });
        }
        201 => {
            let _ = free(&[l.ptr]);
            return Some(202);
        }
        202 => {
            return Some(204);
        }
        203 => {
            let _ = ((l.v71.wrapping_add(5_i64)), l.v79);
            let _ = ((l.v71.wrapping_add(3_i64)), (l.v78 as i64));
            let _ = (l.v71, l.v65);
            let _ = ((l.v71.wrapping_add(1_i64)), l.ptr);
            let _ = ((l.v71.wrapping_add(2_i64)), l.v65);
            return Some(204);
        }
        204 => {
            return Some(if (!((l.v36 as i64) != 0_i64)) { 205 } else { 206 });
        }
        205 => {
            let _ = free(&[l.v37]);
            return Some(206);
        }
        206 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x905e70 | size=1742B | source=crates/kr-assets/src/loaders/mod.rs:14
// attributed_module=kr_assets::loaders | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/mod.rs:14 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_905e70(mut a1: i64, mut a2: i64, mut a3: u64) {
    let mut l = Locals905E70 {
        a1,
        a2,
        a3,
        i: 0_i64,
        ptr: 0_i64,
        v10: 0_u64,
        v11: 0_i64,
        v13: 0_u64,
        v14: 0_i64,
        v15: 0_u64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_u64,
        v20: 0_i8,
        v21: 0_u64,
        v22: false,
        v23: 0_u64,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_u64,
        v29: 0_u64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i8,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: false,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_u32,
        v43: 0_i32,
        v44: 0_i32,
        v45: 0_i32,
        v46: 0_u8,
        v48: 0_u64,
        v49: 0_u32,
        v50: 0_u8,
        v51: 0_i8,
        v52: 0_u32,
        v53: 0_i8,
        v54: 0_u32,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i32,
        v58: 0_i8,
        v59: 0_i8,
        v6: 0.0_f64,
        v60: 0_i8,
        v61: 0_i64,
        v62: 0_i32,
        v63: 0_i32,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i128,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v78: 0_i128,
        v79: 0_i64,
        v8: 0_i64,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_905e70_part0(&mut l, _pc),
            1 => sub_905e70_part1(&mut l, _pc),
            2 => sub_905e70_part2(&mut l, _pc),
            3 => sub_905e70_part3(&mut l, _pc),
            4 => sub_905e70_part4(&mut l, _pc),
            5 => sub_905e70_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x910d10 | source=crates/kr-assets/src/loaders/mod.rs:34 | blocks=70 | chunks=2
#[allow(dead_code)]
struct Locals910D10 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    ptr: i64,
    size: u64,
    src: i64,
    v10: i64,
    v11: i8,
    v12: u64,
    v13: u64,
    v14: i8,
    v15: i64,
    v16: i64,
    v17: u32,
    v18: u32,
    v19: u32,
    v20: u32,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: f64,
    v26: u64,
    v28: i64,
    v29: i64,
    v30: i64,
    v4: i64,
    v5: u64,
    v6: i64,
    v7: f64,
    v8: i64,
    v9: u64,
}

// split-helper 1/2 | addr=0x910d10 | source=crates/kr-assets/src/loaders/mod.rs:34 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_910d10_part0(l: &mut Locals910D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_16cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (l.a3 < 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, l.a3]);
            return Some(3);
        }
        3 => {
            l.v4 = l.a1;
            return Some(if (l.a3 != 0_i64) { 4 } else { 49 });
        }
        4 => {
            l.v5 = (l.a3 as u64);
            l.v29 = l.a2;
            l.v30 = l.a1;
            l.v6 = malloc(&[l.a3]);
            return Some(if (l.v6 != 0_i64) { 5 } else { 47 });
        }
        5 => {
            l.v26 = ((l.v5 as i64) as u64);
            l.ptr = l.v6;
            l.v28 = 0_i64;
            l.v8 = 0_i64;
            l.v9 = (0_i64 as u64);
            l.v10 = l.v29;
            return Some(6);
        }
        6 => {
            return Some(if true { 7 } else { 46 });
        }
        7 => {
            l.v11 = ((l.v10.wrapping_add((l.v9 as i64))) as i8);
            return Some(if (((l.v11 as i64) != 37_i64) || (((l.v9 as i64).wrapping_add(2_i64)) >= (l.v5 as i64))) { 8 } else { 10 });
        }
        8 => {
            return Some(38);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v12 = (((l.v9 as i64).wrapping_add(1_i64)) as u64);
            l.v13 = (((l.v9 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v9 as i64) > -4_i64) || ((l.v13 as i64) > (l.v5 as i64))) { 11 } else { 13 });
        }
        11 => {
            return Some(12);
        }
        12 => {
            let _ = sub_1726a0(&[l.v10, (l.v5 as i64), (l.v12 as i64), ((l.v9 as i64).wrapping_add(3_i64)), 0_i64, (l.v7 as i64)]);
            return Some(13);
        }
        13 => {
            return Some(if ((l.v12 as i64) == (l.v5 as i64)) { 14 } else { 15 });
        }
        14 => {
            l.v14 = ((l.v10.wrapping_add((l.v5 as i64))) as i8);
            return Some(19);
        }
        15 => {
            l.v14 = ((l.v10.wrapping_add((l.v12 as i64))) as i8);
            return Some(if (((l.v14 as i64) <= -65_i64) || (((l.v13 as i64) != (l.v5 as i64)) && ((l.v10.wrapping_add((l.v13 as i64))) <= -65_i64))) { 16 } else { 18 });
        }
        16 => {
            return Some(12);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v15 = (l.v10.wrapping_add((l.v12 as i64)));
            l.v16 = (if ((l.v14 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            l.v17 = ((l.v16.wrapping_add(l.v15)) as u32);
            l.v18 = (((l.v17 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v17 as i64) >= 58_i64) { 20 } else { 21 });
        }
        20 => {
            l.v18 = (((((l.v17 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(21);
        }
        21 => {
            return Some(if ((l.v18 as i64) > 15_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(38);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if ((l.v14 as i64) == 43_i64) { 25 } else { 32 });
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(if (l.v8 == (l.v26 as i64)) { 27 } else { 28 });
        }
        27 => {
            let _ = sub_16cac0(&[(l.v26 as i64)]);
            l.v10 = l.v29;
            l.v6 = l.ptr;
            return Some(28);
        }
        28 => {
            let _ = ((l.v6.wrapping_add(l.v8)), (l.v18 as i64));
            l.a4 = (l.v8.wrapping_add(1_i64));
            l.v28 = (l.v8.wrapping_add(1_i64));
            l.v9 = ((l.v9 as i64).wrapping_add(3_i64) as u64);
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v13 as i64) >= (l.v5 as i64)) { 29 } else { 31 });
        }
        29 => {
            return Some(42);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(45);
        }
        32 => {
            l.v19 = ((l.v15.wrapping_add((l.v16.wrapping_add(1_i64)))) as u32);
            l.v20 = (((l.v19 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v19 as i64) >= 58_i64) { 33 } else { 34 });
        }
        33 => {
            l.v20 = (((((l.v19 as i64).wrapping_sub(65_i64)) & 4294967263_i64).wrapping_add(10_i64)) as u32);
            return Some(34);
        }
        34 => {
            return Some(if ((l.v20 as i64) <= 15_i64) { 35 } else { 37 });
        }
        35 => {
            l.v18 = ((((((l.v18 as i64) >> 8) << 8) | ((((16_i64.wrapping_mul((l.v18 as i64))) | (l.v20 as i64)) as u8) as i64))) as u32);
            return Some(26);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if (l.v8 == (l.v26 as i64)) { 39 } else { 40 });
        }
        39 => {
            let _ = sub_16cac0(&[(l.v26 as i64)]);
            l.v10 = l.v29;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x910d10 | source=crates/kr-assets/src/loaders/mod.rs:34 | blocks=40..70
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_910d10_part1(l: &mut Locals910D10, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_30b8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_910fa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v6 = l.ptr;
            let _ = ((l.ptr.wrapping_add(l.v8)), (l.v11 as i64));
            l.a4 = (l.v8.wrapping_add(1_i64));
            l.v28 = (l.v8.wrapping_add(1_i64));
            l.v9 = (l.v9 as i64).wrapping_add(1_i64) as u64;
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            return Some(if ((l.v9 as i64) >= (l.v5 as i64)) { 41 } else { 44 });
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v21 = l.ptr;
            l.v4 = l.v30;
            return Some(50);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(6);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(57);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v26 = (0_i64 as u64);
            l.ptr = (0_i64.wrapping_add(1_i64));
            l.v21 = (0_i64.wrapping_add(1_i64));
            l.v8 = 0_i64;
            return Some(50);
        }
        50 => {
            let _ = sub_30b8b0(&[l.src, l.v21, l.v8, l.a4]);
            return Some(if ((l.src.wrapping_add(0_i64)) == -1_i64) { 51 } else { 65 });
        }
        51 => {
            l.v5 = ((l.size as i64) as u64);
            return Some(if (((l.size as i64) & -9223372036854775808_i64) != 0_i64) { 52 } else { 54 });
        }
        52 => {
            return Some(2);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(if ((l.size as i64) != 0_i64) { 55 } else { 60 });
        }
        55 => {
            l.v22 = (l.src.wrapping_add(1_i64));
            l.v23 = malloc(&[(l.size as i64)]);
            return Some(if (l.v23 == 0_i64) { 56 } else { 59 });
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v25 = (sub_16c973(&[1_i64, (l.v5 as i64)]) as f64);
            let _ = sub_910fa0(&[(l.v25 as i64)]);
            return None;
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v24 = l.v23;
            let _ = memcpy(&[l.v23, l.v22, (l.v5 as i64)]);
            return Some(61);
        }
        60 => {
            l.v24 = 1_i64;
            return Some(61);
        }
        61 => {
            let _ = (l.v4, (l.v5 as i64));
            let _ = ((l.v4.wrapping_add(1_i64)), l.v24);
            let _ = ((l.v4.wrapping_add(2_i64)), (l.v5 as i64));
            return Some(if ((l.v26 as i64) != 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(63);
        }
        63 => {
            let _ = free(&[l.ptr]);
            return Some(64);
        }
        64 => {
            return Some(69);
        }
        65 => {
            let _ = ((l.v4.wrapping_add(2_i64)), (l.size as i64));
            let _ = (l.v4, l.src);
            return Some(if ((l.v26 as i64) != 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(63);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x910d10 | size=650B | source=crates/kr-assets/src/loaders/mod.rs:34
// attributed_module=kr_assets::loaders | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/mod.rs:34 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_910d10(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) {
    let mut l = Locals910D10 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        size: 0_u64,
        src: 0_i64,
        v10: 0_i64,
        v11: 0_i8,
        v12: 0_u64,
        v13: 0_u64,
        v14: 0_i8,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_u32,
        v18: 0_u32,
        v19: 0_u32,
        v20: 0_u32,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0.0_f64,
        v26: 0_u64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v4: 0_i64,
        v5: 0_u64,
        v6: 0_i64,
        v7: 0.0_f64,
        v8: 0_i64,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_910d10_part0(&mut l, _pc),
            1 => sub_910d10_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x917180 | source=crates/kr-assets/src/loaders/mod.rs:104 | blocks=141 | chunks=4
#[allow(dead_code)]
struct Locals917180 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: u64,
    i: i64,
    v10: f64,
    v11: u64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: u64,
    v17: i64,
    v18: u64,
    v19: i64,
    v20: u64,
    v21: i64,
    v22: u64,
    v23: u64,
    v24: i64,
    v26: u64,
    v27: u64,
    v28: i64,
    v29: i64,
    v30: u64,
    v31: u64,
    v32: i8,
    v33: u64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: u64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v44: i64,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: i16,
    v50: i64,
    v51: i64,
}

// split-helper 1/4 | addr=0x917180 | source=crates/kr-assets/src/loaders/mod.rs:104 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917180_part0(l: &mut Locals917180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4b67e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ((l.v41.wrapping_add(0_i64)), l.a2);
            let _ = ((l.v41.wrapping_add(1_i64)), (l.a3 as i64));
            let _ = ((l.v50.wrapping_add(0_i64)), l.a4);
            let _ = ((l.v50.wrapping_add(1_i64)), (l.a5 as i64));
            return Some(if ((l.a3 as i64) == 0_i64) { 1 } else { 3 });
        }
        1 => {
            let _ = (l.a1, 0_i64);
            let _ = ((l.a1.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(2_i64)), 0_i64);
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if ((l.a3 as i64) >= 7_i64) { 4 } else { 9 });
        }
        4 => {
            return Some(if ((bcmp(&[0_i64, l.a2, 7_i64]) == 0_i64) || (((l.a3 as i64) != 7_i64) && (l.a2 == 3400000511170344040_i64))) { 5 } else { 7 });
        }
        5 => {
            return Some(22);
        }
        6 => {
            return Some(7);
        }
        7 => {
            return Some(11);
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(if ((l.a3 as i64) >= 5_i64) { 10 } else { 16 });
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(if ((bcmp(&[0_i64, l.a2, 5_i64]) == 0_i64) || (bcmp(&[0_i64, l.a2, 5_i64]) == 0_i64)) { 12 } else { 14 });
        }
        12 => {
            return Some(22);
        }
        13 => {
            return Some(14);
        }
        14 => {
            return Some(18);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(if ((l.a3 as i64) != 1_i64) { 17 } else { 44 });
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(if (l.a2 != 12079_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(45);
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if (l.a2 != 12079_i64) { 23 } else { 30 });
        }
        23 => {
            return Some(if (((l.a3 as i64) & -9223372036854775808_i64) != 0_i64) { 24 } else { 25 });
        }
        24 => {
            let _ = sub_16c9a0(&[l.a1, l.a2, (l.a3 as i64)]);
            return Some(25);
        }
        25 => {
            l.v17 = malloc(&[(l.a3 as i64)]);
            return Some(if (l.v17 != 0_i64) { 26 } else { 28 });
        }
        26 => {
            l.v18 = (l.v17 as u64);
            let _ = memcpy(&[l.v17, l.a2, (l.a3 as i64)]);
            let _ = (l.a1, (l.a3 as i64));
            let _ = ((l.a1.wrapping_add(1_i64)), (l.v18 as i64));
            let _ = ((l.a1.wrapping_add(2_i64)), (l.a3 as i64));
            return None;
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v10 = (sub_16c973(&[1_i64, (l.a3 as i64)]) as f64);
            return Some(29);
        }
        29 => {
            let _ = sub_1726a0(&[l.a4, (l.a5 as i64), 0_i64, (l.v33 as i64), 0_i64, (l.v10 as i64)]);
            return Some(30);
        }
        30 => {
            let _ = ((l.v51.wrapping_add(0_i64)), (l.a2.wrapping_add(2_i64)));
            let _ = ((l.v51.wrapping_add(1_i64)), ((l.a3 as i64).wrapping_sub(2_i64)));
            let _ = sub_351dc0(&[l.v42, l.a4, (l.a5 as i64), 0_i64, 3_i64]);
            l.v47 = 0_i64;
            l.v48 = ((l.a5 as i64) as u64);
            l.v49 = (1_i64 as i16);
            l.v12 = l.v46;
            let _ = sub_4b67e0(&[l.v34, l.v42]);
            return Some(if (l.v34 == 1_i64) { 31 } else { 32 });
        }
        31 => {
            l.v13 = (l.v35.wrapping_sub(l.v47));
            l.v14 = (l.v47.wrapping_add(l.v12));
            return Some(41);
        }
        32 => {
            l.v13 = 5_i64;
            l.v14 = 0_i64;
            return Some(if ((((((l.v49 as i64) as u64) >> 8) as u8) as i64) == 0_i64) { 33 } else { 40 });
        }
        33 => {
            return Some(if ((l.v49 as i64) == 1_i64) { 34 } else { 35 });
        }
        34 => {
            l.v15 = l.v47;
            l.v16 = ((l.v48 as i64) as u64);
            return Some(39);
        }
        35 => {
            l.v15 = l.v47;
            l.v16 = ((l.v48 as i64) as u64);
            return Some(if ((l.v48 as i64) == l.v47) { 36 } else { 38 });
        }
        36 => {
            return Some(42);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v14 = (l.v46.wrapping_add(l.v15));
            l.v13 = ((l.v16 as i64).wrapping_sub(l.v15));
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x917180 | source=crates/kr-assets/src/loaders/mod.rs:104 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917180_part1(l: &mut Locals917180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4b67e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v34 = l.v14;
            l.v35 = l.v13;
            l.v42 = l.v34;
            let _ = (0_i64, 0_i64);
            l.v44 = l.v51;
            let _ = (0_i64, 0_i64);
            l.v19 = 0_i64;
            return Some(140);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(if ((l.a2 != 47_i64) || ({ let _ = sub_351dc0(&[l.v42, l.a4, (l.a5 as i64), 0_i64, 3_i64]); ({ let _ = sub_4b67e0(&[l.v34, l.v42]); (l.v34 != 1_i64) }) })) { 46 } else { 48 });
        }
        46 => {
            l.v42 = l.v50;
            return Some(139);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v11 = ((l.v35.wrapping_add(3_i64)) as u64);
            return Some(if (l.v35 != -3_i64) { 49 } else { 59 });
        }
        49 => {
            return Some(if ((l.a5 as i64) <= (l.v11 as i64)) { 50 } else { 54 });
        }
        50 => {
            return Some(if ((l.a5 as i64) != (l.v11 as i64)) { 51 } else { 53 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            let _ = sub_1726a0(&[l.a4, (l.a5 as i64), (l.v11 as i64), (l.a5 as i64), 0_i64, (l.v10 as i64)]);
            return Some(53);
        }
        53 => {
            return Some(58);
        }
        54 => {
            return Some(if ((l.a4.wrapping_add((l.v11 as i64))) < -64_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(52);
        }
        56 => {
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v20 = (((l.a5 as i64).wrapping_sub((l.v11 as i64))) as u64);
            l.v38 = (l.v35.wrapping_add(3_i64));
            l.v21 = (l.a4.wrapping_add((l.v11 as i64)));
            l.v39 = (l.a4.wrapping_add((l.v35.wrapping_add(11_i64))));
            l.v40 = ((l.a5 as i64).wrapping_sub((l.v35.wrapping_sub(3_i64))));
            l.v22 = (0_i64 as u64);
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(if true { 62 } else { 128 });
        }
        62 => {
            l.v23 = (((l.v20 as i64).wrapping_sub((l.v22 as i64))) as u64);
            l.v24 = (l.v21.wrapping_add((l.v22 as i64)));
            return Some(if (((l.v20 as i64).wrapping_sub((l.v22 as i64))) <= 15_i64) { 63 } else { 74 });
        }
        63 => {
            return Some(if ((l.v20 as i64) == (l.v22 as i64)) { 64 } else { 66 });
        }
        64 => {
            return Some(122);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.i = 0_i64;
            return Some(67);
        }
        67 => {
            return Some(if ((l.v24.wrapping_add(l.i)) != 47_i64) { 68 } else { 72 });
        }
        68 => {
            return Some(if ((l.v23 as i64) == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(122);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(67);
        }
        72 => {
            return Some(117);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v26 = ((((l.v24.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v24)) as u64);
            return Some(if ((l.v26 as i64) != 0_i64) { 75 } else { 86 });
        }
        75 => {
            l.i = 0_i64;
            return Some(76);
        }
        76 => {
            return Some(if (l.i != (l.v26 as i64)) { 77 } else { 82 });
        }
        77 => {
            return Some(if ((l.v24.wrapping_add(l.i)) == 47_i64) { 79 } else { 81 });
        }
        78 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(76);
        }
        79 => {
            return Some(117);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x917180 | source=crates/kr-assets/src/loaders/mod.rs:104 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917180_part2(l: &mut Locals917180, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(76);
        }
        82 => {
            l.v36 = l.v21;
            l.v37 = ((l.v20 as i64) as u64);
            l.v27 = (((l.v23 as i64).wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v26 as i64) > ((l.v23 as i64).wrapping_sub(16_i64))) { 83 } else { 85 });
        }
        83 => {
            return Some(93);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(87);
        }
        86 => {
            l.v36 = l.v21;
            l.v37 = ((l.v20 as i64) as u64);
            l.v27 = (((l.v23 as i64).wrapping_sub(16_i64)) as u64);
            l.v26 = (0_i64 as u64);
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(if (((((l.v39.wrapping_add(((l.v22 as i64).wrapping_add((l.v26 as i64))))) ^ 3399988123389603631_i64) | (72340172838076672_i64.wrapping_sub(((l.v39.wrapping_add(((l.v22 as i64).wrapping_add((l.v26 as i64))))) ^ 3399988123389603631_i64)))) & (((l.v39.wrapping_add(((l.v22 as i64).wrapping_add(((l.v26 as i64).wrapping_sub(8_i64)))))) | (72340172838076672_i64.wrapping_sub(((l.v39.wrapping_add(((l.v22 as i64).wrapping_add(((l.v26 as i64).wrapping_sub(8_i64)))))) ^ 3399988123389603631_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(92);
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v26 = ((l.v26 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v26 as i64) <= (l.v27 as i64)) { 88 } else { 92 });
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(if ((l.v23 as i64) == (l.v26 as i64)) { 94 } else { 110 });
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v33 = ((l.a5 as i64) as u64);
            return Some(if ((l.a5 as i64) == 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(138);
        }
        97 => {
            return Some(98);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if ((l.v33 as i64) >= (l.a5 as i64)) { 100 } else { 104 });
        }
        100 => {
            return Some(if ((l.v33 as i64) == (l.a5 as i64)) { 101 } else { 103 });
        }
        101 => {
            return Some(138);
        }
        102 => {
            return Some(103);
        }
        103 => {
            return Some(108);
        }
        104 => {
            return Some(if ((l.a4.wrapping_add((l.v33 as i64))) > -65_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(138);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(29);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v28 = (l.v24.wrapping_add((l.v26 as i64)));
            l.v29 = 0_i64;
            l.v20 = ((l.v37 as i64) as u64);
            l.v21 = l.v36;
            return Some(111);
        }
        111 => {
            return Some(if ((l.v28.wrapping_add(l.v29)) != 47_i64) { 112 } else { 116 });
        }
        112 => {
            return Some(if ((l.v40.wrapping_sub(((l.v26 as i64).wrapping_sub((l.v22 as i64))))) == 0_i64) { 113 } else { 115 });
        }
        113 => {
            return Some(95);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(111);
        }
        116 => {
            l.i = ((l.v26 as i64).wrapping_add(l.v29));
            return Some(117);
        }
        117 => {
            l.v30 = ((l.i.wrapping_add(((l.v22 as i64).wrapping_add(1_i64)))) as u64);
            l.v31 = (((l.v22 as i64).wrapping_add(l.i)) as u64);
            return Some(if ((l.v31 as i64) < (l.v20 as i64)) { 118 } else { 120 });
        }
        118 => {
            return Some(128);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x917180 | source=crates/kr-assets/src/loaders/mod.rs:104 | blocks=120..141
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_917180_part3(l: &mut Locals917180, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v22 = ((l.v30 as i64) as u64);
            return Some(if ((l.v30 as i64) > (l.v20 as i64)) { 121 } else { 127 });
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v33 = ((l.a5 as i64) as u64);
            return Some(if ((l.a5 as i64) == 0_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(138);
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(99);
        }
        126 => {
            return Some(127);
        }
        127 => {
            return Some(61);
        }
        128 => {
            l.v32 = ((l.v21.wrapping_add((l.v31 as i64))) as i8);
            return Some(if ((l.v30 as i64) > (l.v20 as i64)) { 129 } else { 131 });
        }
        129 => {
            return Some(132);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v22 = ((l.v30 as i64) as u64);
            return Some(if ((l.v32 as i64) != 47_i64) { 60 } else { 132 });
        }
        132 => {
            l.v33 = ((l.v38.wrapping_add((l.v31 as i64))) as u64);
            return Some(if ((l.v32 as i64) != 47_i64) { 133 } else { 134 });
        }
        133 => {
            l.v33 = ((l.a5 as i64) as u64);
            return Some(134);
        }
        134 => {
            return Some(if ((l.v33 as i64) != 0_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(99);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v34 = l.a4;
            l.v35 = (l.v33 as i64);
            l.v42 = l.v34;
            return Some(139);
        }
        139 => {
            let _ = (0_i64, 0_i64);
            l.v44 = l.v41;
            let _ = (0_i64, 0_i64);
            l.v19 = 0_i64;
            return Some(140);
        }
        140 => {
            let _ = sub_30d440(&[l.a1, l.v19, l.v42]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x917180 | size=1327B | source=crates/kr-assets/src/loaders/mod.rs:104
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_917180(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: u64) {
    let mut l = Locals917180 {
        a1,
        a2,
        a3,
        a4,
        a5,
        i: 0_i64,
        v10: 0.0_f64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_i64,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_u64,
        v23: 0_u64,
        v24: 0_i64,
        v26: 0_u64,
        v27: 0_u64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_u64,
        v31: 0_u64,
        v32: 0_i8,
        v33: 0_u64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_u64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v44: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_i16,
        v50: 0_i64,
        v51: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_917180_part0(&mut l, _pc),
            1 => sub_917180_part1(&mut l, _pc),
            2 => sub_917180_part2(&mut l, _pc),
            3 => sub_917180_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
