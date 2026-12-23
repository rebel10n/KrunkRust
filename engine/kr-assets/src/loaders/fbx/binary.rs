// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/loaders/fbx/binary.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x970c40 | source=crates/kr-assets/src/loaders/fbx/binary.rs:24 | blocks=245 | chunks=7
#[allow(dead_code)]
struct Locals970C40 {
    a1: i64,
    a2: i64,
    a3: u32,
    ptr: i64,
    v10: u64,
    v11: u64,
    v12: i64,
    v13: u64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: u32,
    v22: i64,
    v23: i64,
    v24: u64,
    v25: i64,
    v26: i64,
    v27: i32,
    v28: i64,
    v29: u64,
    v30: i64,
    v31: i64,
    v32: u64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: i8,
    v37: i64,
    v38: i8,
    v39: u64,
    v40: u64,
    v41: u64,
    v42: bool,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i128,
    v48: u64,
    v49: i64,
    v5: u64,
    v50: u128,
    v51: i128,
    v52: i128,
    v53: u32,
    v55: i64,
    v57: i128,
    v58: i128,
    v59: i64,
    v6: u64,
    v60: u64,
    v61: i64,
    v62: i32,
    v63: u64,
    v64: u128,
    v65: i64,
    v66: i64,
    v67: i128,
    v69: i128,
    v7: u64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i128,
    v75: i128,
    v76: i64,
    v8: i64,
    v9: u64,
}

// split-helper 1/7 | addr=0x970c40 | source=crates/kr-assets/src/loaders/fbx/binary.rs:24 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_970c40_part0(l: &mut Locals970C40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            // __m256i src;
            return Some(if ((l.a3 as i64) <= 7499_i64) { 1 } else { 27 });
        }
        1 => {
            l.v5 = ((l.a2.wrapping_add(1_i64)) as u64);
            l.v6 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v7 = (((l.v6 as i64).wrapping_add(4_i64)) as u64);
            return Some(if (((l.v6 as i64).wrapping_add(4_i64)) <= (l.v5 as i64)) { 2 } else { 19 });
        }
        2 => {
            return Some(if ((l.v6 as i64) >= -4_i64) { 3 } else { 5 });
        }
        3 => {
            return Some(32);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v8 = l.a2;
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v7 as i64));
            l.v9 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(if (((l.v6 as i64).wrapping_add(8_i64)) <= (l.v5 as i64)) { 6 } else { 18 });
        }
        6 => {
            return Some(if ((l.v7 as i64) >= -4_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(38);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v10 = ((l.v8.wrapping_add((l.v6 as i64))) as u64);
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v9 as i64));
            l.v11 = (((l.v6 as i64).wrapping_add(12_i64)) as u64);
            return Some(if (((l.v6 as i64).wrapping_add(12_i64)) <= (l.v5 as i64)) { 10 } else { 17 });
        }
        10 => {
            return Some(if ((l.v9 as i64) >= -4_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(44);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v12 = (l.v8.wrapping_add(((l.v6 as i64).wrapping_add(4_i64))));
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v11 as i64));
            l.v13 = (((l.v6 as i64).wrapping_add(13_i64)) as u64);
            return Some(if (((l.v11 as i64).wrapping_add(1_i64)) <= (l.v5 as i64)) { 14 } else { 16 });
        }
        14 => {
            return Some(49);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v14 = malloc(&[27_i64]);
            return Some(if (l.v14 != 0_i64) { 21 } else { 24 });
        }
        21 => {
            let _ = qmemcpy(&[l.v14, ("FBX: unexpected end of file".as_ptr() as i64), 27_i64]);
            let _ = ((l.a1.wrapping_add(8_i64)), 27_i64);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v14);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.a1.wrapping_add(24_i64)), 27_i64);
            return Some(22);
        }
        22 => {
            let _ = (l.a1, -2_i64);
            return None;
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(25);
        }
        25 => {
            let _ = sub_16c973(&[1_i64, 27_i64]);
            return Some(26);
        }
        26 => {
            let _ = sub_172658(&[(l.v24 as i64), (l.v5 as i64), 0_i64]);
            return Some(27);
        }
        27 => {
            l.v5 = ((l.a2.wrapping_add(1_i64)) as u64);
            l.v6 = ((l.a2.wrapping_add(2_i64)) as u64);
            l.v7 = (((l.v6 as i64).wrapping_add(8_i64)) as u64);
            return Some(if (((l.v6 as i64).wrapping_add(8_i64)) > (l.v5 as i64)) { 28 } else { 30 });
        }
        28 => {
            return Some(20);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(if ((l.v6 as i64) >= -8_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(32);
        }
        32 => {
            let _ = sub_172550(&[(l.v6 as i64), (l.v7 as i64), (l.v5 as i64), 0_i64]);
            return Some(33);
        }
        33 => {
            l.v8 = l.a2;
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v7 as i64));
            l.v9 = (((l.v6 as i64).wrapping_add(16_i64)) as u64);
            return Some(if (((l.v6 as i64).wrapping_add(16_i64)) > (l.v5 as i64)) { 34 } else { 36 });
        }
        34 => {
            return Some(20);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(if ((l.v7 as i64) >= -8_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = sub_172550(&[(l.v7 as i64), (l.v9 as i64), (l.v5 as i64), 0_i64]);
            return Some(39);
        }
        39 => {
            l.v10 = ((l.v8.wrapping_add((l.v6 as i64))) as u64);
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v9 as i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            l.v11 = (((l.v6 as i64).wrapping_add(24_i64)) as u64);
            return Some(if (((l.v6 as i64).wrapping_add(24_i64)) > (l.v5 as i64)) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0x970c40 | source=crates/kr-assets/src/loaders/fbx/binary.rs:24 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_970c40_part1(l: &mut Locals970C40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_4fa770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_971720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(20);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(if ((l.v9 as i64) >= -8_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(44);
        }
        44 => {
            let _ = sub_172550(&[(l.v9 as i64), (l.v11 as i64), (l.v5 as i64), 0_i64]);
            return Some(45);
        }
        45 => {
            l.v12 = (l.v8.wrapping_add(((l.v6 as i64).wrapping_add(8_i64))));
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v11 as i64));
            l.v13 = (((l.v6 as i64).wrapping_add(25_i64)) as u64);
            return Some(if (((l.v11 as i64).wrapping_add(1_i64)) > (l.v5 as i64)) { 46 } else { 48 });
        }
        46 => {
            return Some(20);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v53 = ((l.a3 as i64) as u32);
            return Some(if ((l.v11 as i64) >= (l.v5 as i64)) { 50 } else { 51 });
        }
        50 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v5 as i64), 0_i64]);
            return Some(51);
        }
        51 => {
            l.v15 = (l.v8.wrapping_add((l.v11 as i64)));
            let _ = ((l.a2.wrapping_add(2_i64)), (l.v13 as i64));
            let _ = sub_971720(&[0_i64, l.a2, l.v15]);
            l.v17 = (0_i64.wrapping_add(2_i64));
            l.v16 = (0_i64.wrapping_add(1_i64));
            l.v18 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == 1_i64) { 52 } else { 54 });
        }
        52 => {
            let _ = ((l.a1.wrapping_add(8_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.a1.wrapping_add(16_i64)), l.v17);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.a1.wrapping_add(24_i64)), l.v18);
            return Some(22);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(if ((l.v10 as i64) == 0_i64) { 55 } else { 59 });
        }
        55 => {
            let _ = (l.a1, -1_i64);
            return Some(if (l.v16 != 0_i64) { 56 } else { 57 });
        }
        56 => {
            let _ = free(&[l.v17]);
            return Some(57);
        }
        57 => {
            return None;
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v63 = ((l.v10 as i64) as u64);
            let _ = sub_4fa770(&[0_i64, l.v12, 8_i64, 32_i64]);
            l.v6 = ((0_i64.wrapping_add(1_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 1_i64) { 60 } else { 63 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            let _ = sub_16c973(&[(l.v6 as i64), (0_i64.wrapping_add(2_i64))]);
            return Some(25);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v19 = (0_i64.wrapping_add(2_i64));
            l.v64 = (__PAIR128__(&[l.v17, l.v16]) as u128);
            let _ = (l.v65, l.v18);
            let _ = ((l.v65.wrapping_add(8_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v65.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v65.wrapping_add(40_i64)), 8_i64);
            l.v66 = 0_i64;
            l.v71 = l.v12;
            l.v20 = l.a2;
            l.v21 = ((l.v53 as i64) as u32);
            return Some(if (l.v12 != 0_i64) { 64 } else { 222 });
        }
        64 => {
            l.v22 = 0_i64;
            l.v23 = 0_i64;
            return Some(65);
        }
        65 => {
            return Some(if true { 66 } else { 216 });
        }
        66 => {
            l.v5 = ((l.v20.wrapping_add(1_i64)) as u64);
            l.v24 = ((l.v20.wrapping_add(2_i64)) as u64);
            l.v6 = (((l.v24 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v24 as i64).wrapping_add(1_i64)) > (l.v5 as i64)) { 67 } else { 69 });
        }
        67 => {
            return Some(216);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(if ((l.v24 as i64) >= (l.v5 as i64)) { 70 } else { 72 });
        }
        70 => {
            return Some(26);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v25 = l.v20;
            l.v26 = (((((l.v26 as i64) >> 32) << 32) | (((l.v20.wrapping_add((l.v24 as i64))) as u32) as i64)));
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v6 as i64));
            return Some(match l.v26 {
                0_i64 => 74, /* serde enum PrefabGen::CustomAsset */
                _ => 213, /* unrecovered default arm at 0x970c40 */
            });
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v32 = (((l.v24 as i64).wrapping_add(2_i64)) as u64);
            return Some(if ((l.v32 as i64) > (l.v5 as i64)) { 75 } else { 77 });
        }
        75 => {
            return Some(217);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(if ((l.v6 as i64) >= (l.v5 as i64)) { 78 } else { 79 });
        }
        78 => {
            let _ = sub_172658(&[(l.v6 as i64), (l.v5 as i64), 0_i64]);
            return Some(79);
        }
        79 => {
            l.v36 = ((l.v25.wrapping_add((l.v6 as i64))) as i8);
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v32 as i64));
            l.v17 = (((((l.v17 as i64) >> 8) << 8) | ((((l.v36 as i64) & 1_i64) as u8) as i64)));
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            return Some(206);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0x970c40 | source=crates/kr-assets/src/loaders/fbx/binary.rs:24 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_970c40_part2(l: &mut Locals970C40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_971870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v32 = (((l.v24 as i64).wrapping_add(9_i64)) as u64);
            return Some(if ((l.v32 as i64) > (l.v5 as i64)) { 82 } else { 84 });
        }
        82 => {
            return Some(217);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(if ((l.v6 as i64) >= -8_i64) { 85 } else { 87 });
        }
        85 => {
            return Some(146);
        }
        86 => {
            return Some(87);
        }
        87 => {
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v32 as i64));
            l.v6 = ((l.v25.wrapping_add((l.v6 as i64))) as u64);
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((5_i64 as u8) as i64)));
            return Some(206);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v32 = (((l.v24 as i64).wrapping_add(5_i64)) as u64);
            return Some(if ((l.v32 as i64) > (l.v5 as i64)) { 90 } else { 92 });
        }
        90 => {
            return Some(217);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(if ((l.v6 as i64) >= -4_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(146);
        }
        94 => {
            return Some(95);
        }
        95 => {
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v32 as i64));
            l.v5 = ((l.v25.wrapping_add((l.v6 as i64))) as u64);
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((4_i64 as u8) as i64)));
            return Some(206);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v32 = (((l.v24 as i64).wrapping_add(5_i64)) as u64);
            return Some(if ((l.v32 as i64) > (l.v5 as i64)) { 98 } else { 100 });
        }
        98 => {
            return Some(217);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(if ((l.v6 as i64) >= -4_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(146);
        }
        102 => {
            return Some(103);
        }
        103 => {
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v32 as i64));
            l.v5 = ((l.v25.wrapping_add((l.v6 as i64))) as u64);
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((2_i64 as u8) as i64)));
            return Some(206);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v32 = (((l.v24 as i64).wrapping_add(9_i64)) as u64);
            return Some(if ((l.v32 as i64) > (l.v5 as i64)) { 106 } else { 108 });
        }
        106 => {
            return Some(217);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(if ((l.v6 as i64) >= -8_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(146);
        }
        110 => {
            return Some(111);
        }
        111 => {
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v32 as i64));
            l.v6 = ((l.v25.wrapping_add((l.v6 as i64))) as u64);
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            return Some(206);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v32 = (((l.v24 as i64).wrapping_add(5_i64)) as u64);
            return Some(if ((l.v32 as i64) > (l.v5 as i64)) { 114 } else { 116 });
        }
        114 => {
            return Some(217);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if ((l.v6 as i64) >= -4_i64) { 117 } else { 119 });
        }
        117 => {
            return Some(146);
        }
        118 => {
            return Some(119);
        }
        119 => {
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v32 as i64));
            let _ = sub_971870(&[0_i64, l.v20, (l.v25.wrapping_add((l.v6 as i64)))]);
            l.v5 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v6 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v30 = (0_i64.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0x970c40 | source=crates/kr-assets/src/loaders/fbx/binary.rs:24 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_970c40_part3(l: &mut Locals970C40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4fa770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_971720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(180);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v17 = (0_i64.wrapping_add(2_i64));
            l.v26 = (0_i64.wrapping_add(1_i64));
            let _ = sub_4fa770(&[0_i64, (0_i64.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v6 = ((0_i64.wrapping_add(1_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 1_i64) { 123 } else { 125 });
        }
        123 => {
            return Some(61);
        }
        124 => {
            return Some(125);
        }
        125 => {
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((7_i64 as u8) as i64)));
            l.v55 = (0_i64.wrapping_add(2_i64));
            return Some(if (l.v17 != 0_i64) { 126 } else { 128 });
        }
        126 => {
            l.v35 = (l.v17 as u64);
            l.v17 = (0_i64.wrapping_add(1_i64));
            l.v61 = (l.v35 as i64);
            let _ = memcpy(&[(0_i64.wrapping_add(2_i64)), l.v26, (l.v35 as i64)]);
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((7_i64 as u8) as i64)));
            return Some(203);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v61 = 0_i64;
            return Some(205);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v32 = (((l.v24 as i64).wrapping_add(5_i64)) as u64);
            return Some(if ((l.v32 as i64) > (l.v5 as i64)) { 131 } else { 133 });
        }
        131 => {
            return Some(217);
        }
        132 => {
            return Some(133);
        }
        133 => {
            return Some(if ((l.v6 as i64) >= -4_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(146);
        }
        135 => {
            return Some(136);
        }
        136 => {
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v32 as i64));
            let _ = sub_971720(&[0_i64, l.v20, (l.v25.wrapping_add((l.v6 as i64)))]);
            l.v5 = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v6 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v30 = (0_i64.wrapping_add(3_i64));
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((6_i64 as u8) as i64)));
            return Some(if ((0_i64.wrapping_add(0_i64)) == 1_i64) { 137 } else { 139 });
        }
        137 => {
            return Some(180);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v61 = (0_i64.wrapping_add(3_i64));
            l.v55 = (0_i64.wrapping_add(2_i64));
            return Some(205);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v32 = (((l.v24 as i64).wrapping_add(3_i64)) as u64);
            return Some(if ((l.v32 as i64) > (l.v5 as i64)) { 142 } else { 144 });
        }
        142 => {
            return Some(217);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(if ((l.v6 as i64) >= -2_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(146);
        }
        146 => {
            let _ = sub_172550(&[(l.v6 as i64), (l.v32 as i64), (l.v5 as i64), 0_i64]);
            return Some(147);
        }
        147 => {
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v32 as i64));
            l.v26 = (((((l.v26 as i64) >> 16) << 16) | (((l.v25.wrapping_add((l.v6 as i64))) as u16) as i64)));
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(206);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.v7 = (((l.v24 as i64).wrapping_add(5_i64)) as u64);
            return Some(if (((l.v24 as i64).wrapping_add(5_i64)) > (l.v5 as i64)) { 155 } else { 157 });
        }
        155 => {
            return Some(217);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(if ((l.v6 as i64) >= -4_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(32);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/7 | addr=0x970c40 | source=crates/kr-assets/src/loaders/fbx/binary.rs:24 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_970c40_part4(l: &mut Locals970C40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_13c00c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_945b90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_971870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_971900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_971940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_971a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_971b10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_971c10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_971d10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v7 as i64));
            l.v9 = (((l.v24 as i64).wrapping_add(9_i64)) as u64);
            return Some(if (((l.v24 as i64).wrapping_add(9_i64)) > (l.v5 as i64)) { 161 } else { 163 });
        }
        161 => {
            return Some(217);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(if ((l.v7 as i64) >= -4_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(38);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v17 = (l.v25.wrapping_add(((l.v24 as i64).wrapping_add(1_i64))));
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v9 as i64));
            l.v11 = (((l.v24 as i64).wrapping_add(13_i64)) as u64);
            return Some(if (((l.v24 as i64).wrapping_add(13_i64)) > (l.v5 as i64)) { 167 } else { 169 });
        }
        167 => {
            return Some(217);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(if ((l.v9 as i64) >= -4_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(44);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v27 = ((l.v25.wrapping_add(((l.v24 as i64).wrapping_add(5_i64)))) as i32);
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v11 as i64));
            return Some(if ((l.v27 as i64) != 0_i64) { 173 } else { 184 });
        }
        173 => {
            l.v28 = (l.v25.wrapping_add((l.v9 as i64)));
            l.v29 = (((l.v11 as i64).wrapping_add(l.v28)) as u64);
            return Some(if (((l.v11 as i64).wrapping_add(l.v28)) > (l.v5 as i64)) { 174 } else { 176 });
        }
        174 => {
            return Some(217);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(if ((l.v29 as i64) < (l.v11 as i64)) { 177 } else { 178 });
        }
        177 => {
            let _ = sub_172550(&[(l.v11 as i64), (l.v29 as i64), (l.v5 as i64), 0_i64]);
            return Some(178);
        }
        178 => {
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v29 as i64));
            let _ = sub_13c00c0(&[(l.v67 as i64), ((l.v11 as i64).wrapping_add(l.v25)), l.v28, 1_i64, -1_i64]);
            return Some(if ((l.v67 as i64) != -1_i64) { 179 } else { 183 });
        }
        179 => {
            let _ = ((0_i64.wrapping_add(2_i64)), l.ptr);
            let _ = (0_i64, (l.v67 as i64));
            let _ = sub_971900(&[l.v73, 0_i64]);
            l.v6 = ((l.v73.wrapping_add(0_i64)) as u64);
            l.v5 = ((l.v73.wrapping_add(1_i64)) as u64);
            l.v30 = (l.v73.wrapping_add(2_i64));
            return Some(180);
        }
        180 => {
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v6 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v5 as i64));
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.a1.wrapping_add(24_i64)), l.v30);
            return Some(181);
        }
        181 => {
            let _ = (l.a1, -2_i64);
            let _ = sub_945b90(&[(l.v64 as i64), (l.v32 as i64), (l.v5 as i64), l.v31, l.v30, l.v33]);
            return None;
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v5 = ((l.ptr.wrapping_add(0_i64)) as u64);
            l.v30 = (l.ptr.wrapping_add(1_i64));
            l.v60 = ((((((l.v60 as i64) >> 8) << 8) | (((if (((l.v67 as i64).wrapping_add(1_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(188);
        }
        184 => {
            let _ = sub_971870(&[0_i64, l.v20, (l.v17.wrapping_mul((0_i64.wrapping_add((l.v26.wrapping_sub(98_i64))))))]);
            l.v5 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v6 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v30 = (0_i64.wrapping_add(2_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 185 } else { 187 });
        }
        185 => {
            return Some(180);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v60 = ((((((l.v60 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(188);
        }
        188 => {
            return Some(match l.v26 {
                0_i64 => 190, /* serde enum PrefabGen::CustomAsset */
                _ => 199, /* unrecovered default arm at 0x970c40 */
            });
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v26 = (l.v5 as i64);
            let _ = sub_971a30(&[0_i64, (l.v5 as i64), l.v30, l.v17]);
            l.v55 = (0_i64.wrapping_add(1_i64));
            l.v6 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v34 = (0_i64.wrapping_add(2_i64));
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((8_i64 as u8) as i64)));
            return Some(201);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v26 = (l.v5 as i64);
            let _ = sub_971b10(&[0_i64, (l.v5 as i64), l.v30, l.v17]);
            l.v55 = (0_i64.wrapping_add(1_i64));
            l.v6 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v34 = (0_i64.wrapping_add(2_i64));
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((12_i64 as u8) as i64)));
            return Some(201);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v26 = (l.v5 as i64);
            let _ = sub_971c10(&[0_i64, (l.v5 as i64), l.v30, l.v17]);
            l.v55 = (0_i64.wrapping_add(1_i64));
            l.v6 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v34 = (0_i64.wrapping_add(2_i64));
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((11_i64 as u8) as i64)));
            return Some(201);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v26 = (l.v5 as i64);
            let _ = sub_971d10(&[0_i64, (l.v5 as i64), l.v30, l.v17]);
            l.v55 = (0_i64.wrapping_add(1_i64));
            l.v6 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v34 = (0_i64.wrapping_add(2_i64));
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((9_i64 as u8) as i64)));
            return Some(201);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.v26 = (l.v5 as i64);
            let _ = sub_971940(&[0_i64, (l.v5 as i64), l.v30, l.v17]);
            l.v55 = (0_i64.wrapping_add(1_i64));
            l.v6 = ((0_i64.wrapping_add(0_i64)) as u64);
            l.v34 = (0_i64.wrapping_add(2_i64));
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((10_i64 as u8) as i64)));
            return Some(201);
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0x970c40 | source=crates/kr-assets/src/loaders/fbx/binary.rs:24 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_970c40_part5(l: &mut Locals970C40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_192370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_193b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_970c40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v61 = l.v34;
            return Some(if ((l.v60 as i64) == 0_i64) { 202 } else { 204 });
        }
        202 => {
            l.v17 = (l.v6 as i64);
            l.v37 = l.v26;
            l.v26 = (((((l.v26 as i64) >> 16) << 16) | ((l.v33 as u16) as i64)));
            let _ = free(&[l.v37]);
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | ((l.v26 as u8) as i64)));
            return Some(203);
        }
        203 => {
            l.v6 = (l.v17 as u64);
            return Some(204);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v20 = l.a2;
            l.v21 = ((l.v53 as i64) as u32);
            return Some(206);
        }
        206 => {
            return Some(if (l.v23 == (l.v65.wrapping_add(8_i64))) { 207 } else { 208 });
        }
        207 => {
            l.v60 = ((l.v6 as i64) as u64);
            l.v38 = (l.v33 as i8);
            l.v62 = ((l.v5 as i64) as i32);
            let _ = sub_192370(&[(l.v65.wrapping_add(8_i64)), (l.v32 as i64), (l.v5 as i64), l.v20]);
            l.v5 = ((((((l.v5 as i64) >> 32) << 32) | (((l.v62 as i64) as u32) as i64))) as u64);
            l.v33 = (((((l.v33 as i64) >> 8) << 8) | (((l.v38 as i64) as u8) as i64)));
            l.v6 = ((l.v60 as i64) as u64);
            l.v21 = ((l.v53 as i64) as u32);
            l.v20 = l.a2;
            l.v19 = (l.v65.wrapping_add(16_i64));
            return Some(208);
        }
        208 => {
            l.v23 = (l.v23 as i64).wrapping_add(1_i64) as i64;
            let _ = ((l.v19.wrapping_add(l.v22)), l.v33);
            let _ = ((l.v19.wrapping_add((l.v22.wrapping_add(1_i64)))), l.v17);
            let _ = ((l.v19.wrapping_add((l.v22.wrapping_add(2_i64)))), l.v26);
            let _ = ((l.v19.wrapping_add((l.v22.wrapping_add(4_i64)))), (l.v5 as i64));
            let _ = ((l.v19.wrapping_add((l.v22.wrapping_add(8_i64)))), (l.v6 as i64));
            let _ = ((l.v19.wrapping_add((l.v22.wrapping_add(16_i64)))), l.v55);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v19.wrapping_add((l.v22.wrapping_add(24_i64)))), l.v61);
            let _ = ((l.v65.wrapping_add(24_i64)), l.v23);
            l.v22 = (l.v22 as i64).wrapping_add(32_i64);
            return Some(if (l.v71 == l.v23) { 209 } else { 211 });
        }
        209 => {
            return Some(223);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(215);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v67 = ((((((l.v67 as i64) >> 32) << 32) | ((l.v26 as u32) as i64))) as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v67 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v72, 0_i64, 0_i64]);
            l.v6 = ((l.v72.wrapping_add(0_i64)) as u64);
            l.v5 = ((l.v72.wrapping_add(1_i64)) as u64);
            l.v30 = (l.v72.wrapping_add(2_i64));
            return Some(180);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(65);
        }
        216 => {
            return Some(217);
        }
        217 => {
            l.v49 = malloc(&[27_i64]);
            return Some(if (l.v49 != 0_i64) { 218 } else { 220 });
        }
        218 => {
            l.v5 = (l.v49 as u64);
            let _ = qmemcpy(&[l.v49, ("FBX: unexpected end of file".as_ptr() as i64), 27_i64]);
            l.v30 = (0_i64.wrapping_add(3_i64));
            l.v6 = (27_i64 as u64);
            return Some(180);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(25);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            l.v39 = ((l.v20.wrapping_add(1_i64)) as u64);
            l.v40 = ((l.v20.wrapping_add(2_i64)) as u64);
            l.v41 = ((l.v63 as i64) as u64);
            l.v42 = ((if ((l.v63 as i64) > (l.v40 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.v63 as i64) > (l.v40 as i64)) && ((l.v40 as i64) < (l.v39 as i64))) { 224 } else { 239 });
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(if true { 226 } else { 237 });
        }
        226 => {
            let _ = sub_970c40(&[0_i64, l.v20, (l.v21 as i64)]);
            l.v43 = (0_i64.wrapping_add(0_i64));
            l.v69 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v70 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -2_i64) { 227 } else { 229 });
        }
        227 => {
            return Some(237);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v76 = l.v59;
            l.v75 = ((l.v58 as i64) as i128);
            l.v74 = ((l.v57 as i64) as i128);
            l.v20 = l.a2;
            l.v21 = ((l.v53 as i64) as u32);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 230 } else { 233 });
        }
        230 => {
            l.v44 = l.v66;
            return Some(if (l.v66 == (l.v65.wrapping_add(32_i64))) { 231 } else { 232 });
        }
        231 => {
            let _ = sub_193b00(&[(l.v65.wrapping_add(32_i64)), (l.v32 as i64), (l.v5 as i64), l.a2, (l.v53 as i64)]);
            l.v21 = ((l.v53 as i64) as u32);
            l.v20 = l.a2;
            return Some(232);
        }
        232 => {
            l.v45 = (l.v65.wrapping_add(40_i64));
            l.v46 = (9_i64.wrapping_mul(l.v44));
            let _ = (((l.v65.wrapping_add(40_i64)).wrapping_add((8_i64.wrapping_mul(l.v46)))), l.v43);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v45.wrapping_add(((8_i64.wrapping_mul(l.v46)).wrapping_add(24_i64)))), l.v70);
            let _ = ((l.v45.wrapping_add(((8_i64.wrapping_mul(l.v46)).wrapping_add(8_i64)))), (l.v69 as i64));
            l.v47 = ((l.v75 as i64) as i128);
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.v45.wrapping_add(((8_i64.wrapping_mul(l.v46)).wrapping_add(32_i64)))), (l.v74 as i64));
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.v45.wrapping_add(((8_i64.wrapping_mul(l.v46)).wrapping_add(48_i64)))), (l.v47 as i64));
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.v45.wrapping_add(((8_i64.wrapping_mul(l.v46)).wrapping_add(64_i64)))), l.v76);
            l.v66 = (l.v44.wrapping_add(1_i64));
            l.v41 = ((l.v63 as i64) as u64);
            return Some(233);
        }
        233 => {
            l.v39 = ((l.v20.wrapping_add(1_i64)) as u64);
            l.v48 = ((l.v20.wrapping_add(2_i64)) as u64);
            l.v42 = ((if ((l.v41 as i64) > (l.v48 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.v41 as i64) <= (l.v48 as i64)) || ((l.v48 as i64) >= (l.v39 as i64))) { 234 } else { 236 });
        }
        234 => {
            return Some(240);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(225);
        }
        237 => {
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.a1.wrapping_add(24_i64)), l.v70);
            let _ = ((l.a1.wrapping_add(8_i64)), (l.v69 as i64));
            return Some(181);
        }
        238 => {
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0x970c40 | source=crates/kr-assets/src/loaders/fbx/binary.rs:24 | blocks=240..245
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_970c40_part6(l: &mut Locals970C40, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(if ((l.v42 as i64) != 0_i64) { 241 } else { 244 });
        }
        241 => {
            return Some(if ((l.v39 as i64) < (l.v41 as i64)) { 242 } else { 243 });
        }
        242 => {
            l.v41 = ((l.v39 as i64) as u64);
            return Some(243);
        }
        243 => {
            let _ = ((l.v20.wrapping_add(2_i64)), (l.v41 as i64));
            return Some(244);
        }
        244 => {
            // field: Geometry::skin_indices_cap (usize @ +64)
            let _ = ((l.a1.wrapping_add(64_i64)), l.v66);
            l.v50 = ((l.v64 as i64) as u128);
            l.v51 = (l.v65 as i128);
            l.v52 = ((l.v65.wrapping_add(16_i64)) as i128);
            // field: MorphTarget::normals_opt (Option<Vec<[f32; 3]>> @ +48)
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v65.wrapping_add(32_i64)));
            // field: GeometryVertex::tangent_or_color ([f32; 4] @ +32)
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v52 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v51 as i64));
            let _ = (l.a1, (l.v50 as i64));
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x970c40 | size=2780B | source=crates/kr-assets/src/loaders/fbx/binary.rs:24
// attributed_module=kr_assets::loaders::fbx::binary | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/fbx/binary.rs:17 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_970c40(mut a1: i64, mut a2: i64, mut a3: u32) {
    let mut l = Locals970C40 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        v10: 0_u64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u32,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i32,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i8,
        v37: 0_i64,
        v38: 0_i8,
        v39: 0_u64,
        v40: 0_u64,
        v41: 0_u64,
        v42: false,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i128,
        v48: 0_u64,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_u128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_u32,
        v55: 0_i64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_u64,
        v61: 0_i64,
        v62: 0_i32,
        v63: 0_u64,
        v64: 0_u128,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i128,
        v69: 0_i128,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i64,
        v8: 0_i64,
        v9: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_970c40_part0(&mut l, _pc),
            1 => sub_970c40_part1(&mut l, _pc),
            2 => sub_970c40_part2(&mut l, _pc),
            3 => sub_970c40_part3(&mut l, _pc),
            4 => sub_970c40_part4(&mut l, _pc),
            5 => sub_970c40_part5(&mut l, _pc),
            6 => sub_970c40_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x971720 | size=322B | source=crates/kr-assets/src/loaders/fbx/binary.rs:24
// attributed_module=kr_assets::loaders::fbx::binary | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/fbx/binary.rs:24 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_971720(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut size: u64 = 0_u64;
    let mut src: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: u64 = 0_u64;
    let mut v14: i64 = 0_i64;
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
    let mut v4: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v8: u64 = 0_u64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30b8b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_971870 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v7 = ((a2.wrapping_add(1_i64)) as u64);
                v8 = ((a2.wrapping_add(2_i64)) as u64);
                v9 = (((v8 as i64).wrapping_add(a3)) as u64);
                _pc = if (((v8 as i64).wrapping_add(a3)) <= (v7 as i64)) { 1 } else { 23 };
            }
            1 => {
                _pc = if ((v9 as i64) < (v8 as i64)) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_172550(&[(v8 as i64), ((v8 as i64).wrapping_add(a3)), (v7 as i64), 0_i64]);
                _pc = 3;
            }
            3 => {
                v13 = ((a2.wrapping_add((v8 as i64))) as u64);
                let _ = ((a2.wrapping_add(2_i64)), (v9 as i64));
                v14 = 0_i64;
                _pc = if (a3 != 0_i64) { 4 } else { 11 };
            }
            4 => {
                _pc = 5;
            }
            5 => {
                _pc = if (((v13 as i64).wrapping_add(v14)) != 0_i64) { 6 } else { 10 };
            }
            6 => {
                _pc = if (a3 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                v14 = a3;
                _pc = 10;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = 5;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                let _ = sub_30b8b0(&[v25, (v13 as i64), v14, a4]);
                v10 = v25;
                result = src;
                v4 = ((size as i64) as u64);
                _pc = if (v25 == -1_i64) { 12 } else { 21 };
            }
            12 => {
                _pc = if (((size as i64) & -9223372036854775808_i64) != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = sub_16c9a0(&[v16, v17, v15]);
                _pc = 14;
            }
            14 => {
                _pc = if ((size as i64) != 0_i64) { 15 } else { 19 };
            }
            15 => {
                v18 = src;
                v19 = malloc(&[(size as i64)]);
                _pc = if (v19 == 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 28;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v20 = v18;
                v21 = v19;
                let _ = memcpy(&[v19, v20, (v4 as i64)]);
                v10 = (v4 as i64);
                result = v21;
                _pc = 20;
            }
            19 => {
                result = (0_i64.wrapping_add(1_i64));
                v10 = 0_i64;
                v4 = (0_i64 as u64);
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                v12 = 0_i64;
                _pc = 25;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                v10 = 27_i64;
                result = malloc(&[27_i64]);
                _pc = if (result != 0_i64) { 24 } else { 27 };
            }
            24 => {
                let _ = qmemcpy(&[result, ("FBX: unexpected end of file".as_ptr() as i64), 27_i64]);
                v12 = 1_i64;
                v4 = (27_i64 as u64);
                _pc = 25;
            }
            25 => {
                let _ = ((a1.wrapping_add(1_i64)), v10);
                let _ = ((a1.wrapping_add(2_i64)), result);
                let _ = ((a1.wrapping_add(3_i64)), (v4 as i64));
                let _ = (a1, v12);
                return result;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = sub_16c973(&[1_i64, 27_i64]);
                _pc = 28;
            }
            28 => {
                let _ = sub_16c973(&[1_i64, (v4 as i64)]);
                return sub_971870(&[v23, v24, v22]);
            }
            29 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x971870 | size=141B | source=crates/kr-assets/src/loaders/fbx/binary.rs:24
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub unsafe fn sub_971870(a1: *mut usize, a2: *mut usize, a3: usize) -> *mut core::ffi::c_void {
    extern "C" {
        fn malloc(size: usize) -> *mut core::ffi::c_void;
    }

    let qmemcpy = |dst: *mut core::ffi::c_void, src: &str, n: usize| {
        core::ptr::copy_nonoverlapping(src.as_ptr(), dst as *mut u8, n);
    };
    let sub_172550 = |start: u64, end: u64, len: usize| -> ! {
        panic!("slice index starts at {start} but ends at {end} (len {len})")
    };
    let sub_16c973 = |align: usize, size: usize| -> ! {
        panic!("memory allocation of {size} bytes (align {align}) failed")
    };
    let sub_971900 = |_v9: i64, _v10: i64| -> *mut core::ffi::c_void { unreachable!() };

    let mut result: *mut core::ffi::c_void = *a2.add(1) as *mut core::ffi::c_void;
    let v6: u64 = *a2.add(2) as u64;
    let v7: u64 = v6.wrapping_add(a3 as u64);
    if v6.wrapping_add(a3 as u64) <= result as usize as u64 {
        if v7 < v6 {
            sub_172550(v6, v7, result as usize);
        }
        let v8: u64 = (*a2 as u64).wrapping_add(v6);
        *a2.add(2) = v7 as usize;
        *a1.add(1) = v8 as usize;
        *a1.add(2) = a3;
        *a1 = (-1_isize) as usize;
    } else {
        result = malloc(0x1B_usize);
        if !result.is_null() {
            qmemcpy(result, "FBX: unexpected end of file", 27);
            *a1 = 27;
            *a1.add(1) = result as usize;
            *a1.add(2) = 27;
        } else {
            sub_16c973(1, 27);
            return sub_971900(0, 0);
        }
    }
    result
}

#[cfg(test)]
mod tests_fbx_binary {
    use super::sub_971870;

    extern "C" {
        fn free(ptr: *mut core::ffi::c_void);
    }

    #[test]
    fn test_971870_take_bytes_ok_and_eof() {
        let data = b"Kaydara FBX Binary  \0\x1a\0";
        let mut cursor = [data.as_ptr() as usize, data.len(), 0usize];
        let mut out = [0usize; 3];

        // Ok path: advance by 7 bytes
        unsafe { sub_971870(out.as_mut_ptr(), cursor.as_mut_ptr(), 7) };
        assert_eq!(out[0], (-1_isize) as usize);
        assert_eq!(out[1], data.as_ptr() as usize);
        assert_eq!(out[2], 7);
        assert_eq!(cursor[2], 7);

        // EOF path: requesting 100 more bytes allocates "FBX: unexpected end of file"
        unsafe { sub_971870(out.as_mut_ptr(), cursor.as_mut_ptr(), 100) };
        assert_eq!(out[0], 27);
        assert_eq!(out[2], 27);
        let msg = unsafe { core::slice::from_raw_parts(out[1] as *const u8, out[2]) };
        assert_eq!(msg, b"FBX: unexpected end of file");
        unsafe { free(out[1] as *mut core::ffi::c_void) };
    }
}
