// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-assets/src/loaders/fbx/ascii.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=397 | chunks=10
#[allow(dead_code)]
struct Locals9368D0 {
    a1: i64,
    a2: i64,
    a3: u64,
    ptr: i64,
    src: i64,
    v10: u64,
    v100: i64,
    v11: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i32,
    v16: i64,
    v17: i32,
    v18: u32,
    v19: u8,
    v20: i64,
    v21: i32,
    v22: u64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: u32,
    v29: i32,
    v30: i32,
    v31: u32,
    v32: bool,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: u64,
    v37: u64,
    v38: u32,
    v39: i64,
    v40: u64,
    v41: u64,
    v42: u64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: u8,
    v47: u64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: u64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: f64,
    v60: i64,
    v61: u32,
    v62: i64,
    v63: u64,
    v64: u32,
    v65: i64,
    v66: u64,
    v67: u32,
    v68: bool,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: u64,
    v72: u32,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: bool,
    v82: i64,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i64,
    v87: i64,
    v88: u32,
    v89: f64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v94: i64,
    v95: i32,
    v97: i128,
    v98: i128,
}

// split-helper 1/10 | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9368d0_part0(l: &mut Locals9368D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_351dc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4b67e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_906540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_937570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_c44bd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v99;
            return Some(if ((sub_906540(&[0_i64, 18_i64, l.a2]) == 0_i64) && ((sub_906540(&[0_i64, 10_i64, l.a2]) == 0_i64) && (sub_906540(&[0_i64, 8_i64, l.a2]) == 0_i64))) { 1 } else { 7 });
        }
        1 => {
            l.v23 = malloc(&[20_i64]);
            return Some(if (l.v23 != 0_i64) { 2 } else { 5 });
        }
        2 => {
            let _ = qmemcpy(&[l.v23, ("FBX: Unknown format.".as_ptr() as i64), 20_i64]);
            let _ = ((l.a1.wrapping_add(1_i64)), 20_i64);
            let _ = ((l.a1.wrapping_add(2_i64)), l.v23);
            let _ = ((l.a1.wrapping_add(3_i64)), 20_i64);
            return Some(3);
        }
        3 => {
            let _ = (l.a1, -1_i64);
            return None;
        }
        4 => {
            return Some(5);
        }
        5 => {
            return Some(27);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = sub_351dc0(&[l.ptr, l.a2, (l.a3 as i64), 0_i64, 11_i64]);
            let _ = sub_4b67e0(&[l.v90, l.ptr]);
            return Some(if (l.v90 != 1_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(23);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v7 = (l.v91.wrapping_add(11_i64));
            return Some(if (l.v91 != -11_i64) { 11 } else { 21 });
        }
        11 => {
            return Some(if ((l.a3 as i64) <= l.v7) { 12 } else { 16 });
        }
        12 => {
            return Some(if ((l.a3 as i64) != l.v7) { 13 } else { 15 });
        }
        13 => {
            return Some(14);
        }
        14 => {
            let _ = sub_1726a0(&[l.a2, (l.a3 as i64), l.v7, (l.a3 as i64), 0_i64, (l.v6 as i64)]);
            return Some(15);
        }
        15 => {
            return Some(20);
        }
        16 => {
            return Some(if ((l.v7.wrapping_add(l.a2)) < -64_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(14);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v8 = sub_c44bd0(&[(l.v7.wrapping_add(l.a2)), ((l.a3 as i64).wrapping_sub(l.v7))]);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            return Some(if (l.v9 == 0_i64) { 22 } else { 30 });
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v33 = malloc(&[55_i64]);
            return Some(if (l.v33 != 0_i64) { 24 } else { 26 });
        }
        24 => {
            let _ = qmemcpy(&[l.v33, ("FBX: Cannot find the version number for the file given.".as_ptr() as i64), 55_i64]);
            let _ = ((l.a1.wrapping_add(1_i64)), 55_i64);
            let _ = ((l.a1.wrapping_add(2_i64)), l.v33);
            let _ = ((l.a1.wrapping_add(3_i64)), 55_i64);
            return Some(3);
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = sub_16c973(&[1_i64, 55_i64]);
            return Some(27);
        }
        27 => {
            let _ = sub_16c973(&[1_i64, 20_i64]);
            return Some(28);
        }
        28 => {
            l.v89 = (sub_16c973(&[1_i64, l.a1]) as f64);
            let _ = sub_937570(&[(l.v89 as i64)]);
            return None;
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v94 = l.a1;
            l.v12 = (l.v8.wrapping_add(l.v9));
            l.v13 = 1_i64;
            l.v14 = 0_i64;
            return Some(31);
        }
        31 => {
            l.v15 = (l.v8 as i32);
            return Some(if (((l.v15 as i64) & 128_i64) != 0_i64) { 32 } else { 48 });
        }
        32 => {
            l.v17 = (((l.v15 as i64) & 31_i64) as i32);
            l.v10 = (((l.v8.wrapping_add(1_i64)) & 63_i64) as u64);
            return Some(if ((l.v15 as i64) <= 223_i64) { 33 } else { 37 });
        }
        33 => {
            l.v8 = (l.v8 as i64).wrapping_add(2_i64);
            l.v15 = (((l.v10 as i64) | ((l.v17 as i64).wrapping_shl((6_i64 as u32)))) as i32);
            l.v16 = (l.ptr.wrapping_add(0_i64));
            return Some(if (((l.v15 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 34 } else { 36 });
        }
        34 => {
            return Some(56);
        }
        35 => {
            return Some(36);
        }
        36 => {
            return Some(47);
        }
        37 => {
            l.v10 = (((l.v10 as i64).wrapping_shl((6_i64 as u32))) as u64);
            l.v18 = (((l.v10 as i64) | ((l.v8.wrapping_add(2_i64)) & 63_i64)) as u32);
            return Some(if ((l.v15 as i64) < 240_i64) { 38 } else { 42 });
        }
        38 => {
            l.v8 = (l.v8 as i64).wrapping_add(3_i64);
            l.v15 = ((((l.v17 as i64).wrapping_shl((12_i64 as u32))) | (l.v18 as i64)) as i32);
            l.v16 = (l.ptr.wrapping_add(0_i64));
            return Some(if (((l.v15 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 39 } else { 41 });
        }
        39 => {
            return Some(56);
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9368d0_part1(l: &mut Locals9368D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1925a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(46);
        }
        42 => {
            l.v19 = ((l.v8.wrapping_add(3_i64)) as u8);
            l.v8 = (l.v8 as i64).wrapping_add(4_i64);
            l.v15 = (((((l.v17 as i64) & 7_i64).wrapping_shl((18_i64 as u32))) | (((l.v18 as i64).wrapping_shl((6_i64 as u32))) | ((l.v19 as i64) & 63_i64))) as i32);
            l.v16 = (l.ptr.wrapping_add(0_i64));
            return Some(if (((l.v15 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 43 } else { 45 });
        }
        43 => {
            return Some(56);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(52);
        }
        48 => {
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            l.v16 = (l.ptr.wrapping_add(0_i64));
            return Some(if (((l.v15 as i64).wrapping_sub(58_i64)) < 4294967286_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(56);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(if (l.v14 == l.v16) { 53 } else { 54 });
        }
        53 => {
            l.src = l.v12;
            l.v20 = l.v8;
            let _ = sub_1925a0(&[l.ptr, l.v14, 1_i64, 1_i64, 1_i64]);
            l.v12 = l.src;
            l.v8 = l.v20;
            l.v13 = (l.ptr.wrapping_add(1_i64));
            return Some(54);
        }
        54 => {
            let _ = ((0_i64.wrapping_add(l.v13)), (l.v15 as i64));
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v14);
            return Some(if (l.v8 != l.v12) { 31 } else { 55 });
        }
        55 => {
            l.v16 = (l.ptr.wrapping_add(0_i64));
            return Some(56);
        }
        56 => {
            l.a1 = l.v94;
            return Some(if (l.v14 == 0_i64) { 57 } else { 59 });
        }
        57 => {
            l.v22 = (1_i64 as u64);
            return Some(132);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if (l.v14 == (0_i64.wrapping_add(1_i64))) { 60 } else { 64 });
        }
        60 => {
            l.v21 = ((l.ptr.wrapping_add(1_i64)) as i32);
            l.v22 = (257_i64 as u64);
            return Some(if (((l.v21 as i64) == 43_i64) || ((l.v21 as i64) == 45_i64)) { 61 } else { 63 });
        }
        61 => {
            return Some(132);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(65);
        }
        64 => {
            l.v21 = ((((((l.v21 as i64) >> 8) << 8) | (((l.ptr.wrapping_add(1_i64)) as u8) as i64))) as i32);
            return Some(65);
        }
        65 => {
            l.v12 = (if ((l.v21 as i64) == 43_i64) { 1_i64 } else { 0_i64 });
            l.v24 = (l.v14.wrapping_add((l.v12.wrapping_neg())));
            l.v10 = (((l.ptr.wrapping_add(1_i64)).wrapping_add(l.v12)) as u64);
            return Some(if ((l.v14.wrapping_add((l.v12.wrapping_neg()))) >= 9_i64) { 66 } else { 80 });
        }
        66 => {
            l.v12 = (l.v12.wrapping_neg());
            l.v26 = ((l.v14.wrapping_add(l.v12)).wrapping_neg());
            l.v25 = 0_i64;
            l.v27 = 0_i64;
            return Some(67);
        }
        67 => {
            return Some(if ((l.v27.wrapping_add(l.v26)) != 0_i64) { 68 } else { 78 });
        }
        68 => {
            l.v28 = (l.v25 as u32);
            l.v12 = (((((l.v12 as i64) >> 32) << 32) | ((((10_i64.wrapping_mul(l.v25)).wrapping_shr((32_i64 as u32))) as u32) as i64)));
            l.v29 = ((10_i64.wrapping_mul(l.v25)) as i32);
            l.v30 = (((l.v10 as i64).wrapping_add(l.v27)) as i32);
            return Some(if (!(is_mul_ok(&[10_i64, (l.v28 as i64)]) != 0_i64)) { 69 } else { 71 });
        }
        69 => {
            l.v22 = ((((if (((l.v30 as i64).wrapping_sub(48_i64)) < 10_i64) { 1_i64 } else { 0_i64 }).wrapping_shl((8_i64 as u32))).wrapping_add(257_i64)) as u64);
            return Some(132);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v31 = (((l.v30 as i64).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v31 as i64) > 9_i64) { 72 } else { 74 });
        }
        72 => {
            l.v22 = (257_i64 as u64);
            return Some(132);
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v27 = (l.v27 as i64).wrapping_add(1_i64) as i64;
            l.v32 = ((if ((l.v29 as i64) as u64).overflowing_add((l.v31 as i64) as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v25 = ((l.v29 as i64).wrapping_add((l.v31 as i64)));
            return Some(if ((l.v32 as i64) != 0_i64) { 75 } else { 77 });
        }
        75 => {
            l.v22 = (513_i64 as u64);
            return Some(132);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(67);
        }
        78 => {
            return Some(113);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9368d0_part2(l: &mut Locals9368D0, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            return Some(if (l.v24 == 0_i64) { 81 } else { 83 });
        }
        81 => {
            l.v25 = 0_i64;
            return Some(113);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v25 = ((l.v10 as i64).wrapping_sub(48_i64));
            l.v22 = (257_i64 as u64);
            return Some(if (l.v25 > 9_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(132);
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(if (l.v24 == (0_i64.wrapping_add(1_i64))) { 87 } else { 89 });
        }
        87 => {
            return Some(113);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v12 = (((l.v10 as i64).wrapping_add(1_i64)).wrapping_sub(48_i64));
            return Some(if (l.v12 > 9_i64) { 90 } else { 92 });
        }
        90 => {
            return Some(132);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v25 = (l.v12.wrapping_add((10_i64.wrapping_mul(l.v25))));
            return Some(if (l.v24 == (0_i64.wrapping_add(2_i64))) { 93 } else { 95 });
        }
        93 => {
            return Some(113);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v12 = (((l.v10 as i64).wrapping_add(2_i64)).wrapping_sub(48_i64));
            return Some(if (l.v12 > 9_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(132);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v25 = (l.v12.wrapping_add((10_i64.wrapping_mul(l.v25))));
            return Some(if (l.v24 == (0_i64.wrapping_add(3_i64))) { 99 } else { 101 });
        }
        99 => {
            return Some(113);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v12 = (((l.v10 as i64).wrapping_add(3_i64)).wrapping_sub(48_i64));
            return Some(if (l.v12 > 9_i64) { 102 } else { 104 });
        }
        102 => {
            return Some(132);
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v25 = (l.v12.wrapping_add((10_i64.wrapping_mul(l.v25))));
            return Some(if (l.v24 == 0_i64) { 105 } else { 107 });
        }
        105 => {
            return Some(113);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v12 = (((l.v10 as i64).wrapping_add(4_i64)).wrapping_sub(48_i64));
            return Some(if (l.v12 > 9_i64) { 108 } else { 110 });
        }
        108 => {
            return Some(132);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v25 = (l.v12.wrapping_add((10_i64.wrapping_mul(l.v25))));
            return Some(if (l.v24 == 0_i64) { 111 } else { 115 });
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.a1 = l.v94;
            return Some(113);
        }
        113 => {
            l.v22 = ((l.v25.wrapping_shl((32_i64 as u32))) as u64);
            return Some(132);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v12 = (((l.v10 as i64).wrapping_add(5_i64)).wrapping_sub(48_i64));
            return Some(if (l.v12 > 9_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(123);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v25 = (l.v12.wrapping_add((10_i64.wrapping_mul(l.v25))));
            return Some(if (l.v24 == 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(112);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9368d0_part3(l: &mut Locals9368D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            l.v12 = (((l.v10 as i64).wrapping_add(6_i64)).wrapping_sub(48_i64));
            return Some(if (l.v12 > 9_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.a1 = l.v94;
            return Some(131);
        }
        124 => {
            l.v25 = (l.v12.wrapping_add((10_i64.wrapping_mul(l.v25))));
            return Some(if (l.v24 == 0_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(112);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v88 = ((((l.v10 as i64).wrapping_add(7_i64)).wrapping_sub(48_i64)) as u32);
            l.a1 = l.v94;
            return Some(if ((l.v88 as i64) <= 9_i64) { 128 } else { 130 });
        }
        128 => {
            l.v25 = ((l.v88 as i64).wrapping_add((10_i64.wrapping_mul(l.v25))));
            return Some(113);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(if (l.v16 != 0_i64) { 133 } else { 134 });
        }
        133 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(134);
        }
        134 => {
            return Some(if (((l.v22 as i64) & 1_i64) != 0_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(23);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v95 = (((((l.v22 as i64) as u64) >> 32) as i64) as i32);
            return Some(if (((l.v22 as i64).wrapping_shr((35_i64 as u32))) < 875_i64) { 138 } else { 140 });
        }
        138 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v95 as i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[(l.a1.wrapping_add(1_i64)), 0_i64, l.ptr]);
            return Some(3);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v90 = 0_i64;
            l.v91 = 0_i64;
            l.v92 = 0_i64;
            return Some(if ((l.a3 as i64) != 0_i64) { 141 } else { 387 });
        }
        141 => {
            l.v34 = 0_i64;
            l.v35 = 0_i64;
            l.v36 = (0_i64 as u64);
            return Some(142);
        }
        142 => {
            return Some(if (2_i64 != 0_i64) { 143 } else { 386 });
        }
        143 => {
            l.v38 = ((l.a2.wrapping_add((l.v36 as i64))) as u32);
            l.v39 = ((l.v38 as i64).wrapping_sub(9_i64));
            return Some(match (l.a2.wrapping_add((l.v36 as i64))) {
                9_i64 => 145, /* unrecovered variant at 0x9368d0 */
                10_i64 => 146, /* unrecovered variant at 0x9368d0 */
                12_i64 => 147, /* unrecovered variant at 0x9368d0 */
                13_i64 => 148, /* unrecovered variant at 0x9368d0 */
                32_i64 => 149, /* unrecovered variant at 0x9368d0 */
                11_i64 => 151, /* unrecovered variant at 0x9368d0 */
                14_i64 => 152, /* unrecovered variant at 0x9368d0 */
                15_i64 => 153, /* unrecovered variant at 0x9368d0 */
                16_i64 => 154, /* unrecovered variant at 0x9368d0 */
                17_i64 => 155, /* unrecovered variant at 0x9368d0 */
                18_i64 => 156, /* unrecovered variant at 0x9368d0 */
                19_i64 => 157, /* unrecovered variant at 0x9368d0 */
                20_i64 => 158, /* unrecovered variant at 0x9368d0 */
                21_i64 => 159, /* unrecovered variant at 0x9368d0 */
                22_i64 => 160, /* unrecovered variant at 0x9368d0 */
                23_i64 => 161, /* unrecovered variant at 0x9368d0 */
                24_i64 => 162, /* unrecovered variant at 0x9368d0 */
                25_i64 => 163, /* unrecovered variant at 0x9368d0 */
                26_i64 => 164, /* unrecovered variant at 0x9368d0 */
                27_i64 => 165, /* unrecovered variant at 0x9368d0 */
                28_i64 => 166, /* unrecovered variant at 0x9368d0 */
                29_i64 => 167, /* unrecovered variant at 0x9368d0 */
                30_i64 => 168, /* unrecovered variant at 0x9368d0 */
                31_i64 => 169, /* unrecovered variant at 0x9368d0 */
                33_i64 => 170, /* unrecovered variant at 0x9368d0 */
                35_i64 => 171, /* unrecovered variant at 0x9368d0 */
                36_i64 => 172, /* unrecovered variant at 0x9368d0 */
                37_i64 => 173, /* unrecovered variant at 0x9368d0 */
                38_i64 => 174, /* unrecovered variant at 0x9368d0 */
                39_i64 => 175, /* unrecovered variant at 0x9368d0 */
                40_i64 => 176, /* unrecovered variant at 0x9368d0 */
                41_i64 => 177, /* unrecovered variant at 0x9368d0 */
                43_i64 => 178, /* unrecovered variant at 0x9368d0 */
                45_i64 => 179, /* unrecovered variant at 0x9368d0 */
                46_i64 => 180, /* unrecovered variant at 0x9368d0 */
                47_i64 => 181, /* unrecovered variant at 0x9368d0 */
                48_i64 => 182, /* unrecovered variant at 0x9368d0 */
                49_i64 => 183, /* unrecovered variant at 0x9368d0 */
                50_i64 => 184, /* unrecovered variant at 0x9368d0 */
                51_i64 => 185, /* unrecovered variant at 0x9368d0 */
                52_i64 => 186, /* unrecovered variant at 0x9368d0 */
                53_i64 => 187, /* unrecovered variant at 0x9368d0 */
                54_i64 => 188, /* unrecovered variant at 0x9368d0 */
                55_i64 => 189, /* unrecovered variant at 0x9368d0 */
                56_i64 => 190, /* unrecovered variant at 0x9368d0 */
                57_i64 => 191, /* unrecovered variant at 0x9368d0 */
                58_i64 => 192, /* unrecovered variant at 0x9368d0 */
                34_i64 => 194, /* unrecovered variant at 0x9368d0 */
                42_i64 => 210, /* unrecovered variant at 0x9368d0 */
                44_i64 => 220, /* unrecovered variant at 0x9368d0 */
                59_i64 => 224, /* unrecovered variant at 0x9368d0 */
                _ => 235, /* unrecovered default arm at 0x9368d0 */
            });
        }
        144 => {
            return Some(145);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            return Some(240);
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
            return Some(155);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(159);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9368d0_part4(l: &mut Locals9368D0, pc: usize) -> Option<usize> {
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(249);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v40 = (((l.v36 as i64).wrapping_add(1_i64)) as u64);
            l.v41 = (((l.v36 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v36 as i64).wrapping_add(1_i64)) < (l.a3 as i64)) { 195 } else { 202 });
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(if ((l.a2.wrapping_add((l.v41 as i64))) != 34_i64) { 197 } else { 201 });
        }
        197 => {
            return Some(if ((l.a3 as i64) == 0_i64) { 198 } else { 200 });
        }
        198 => {
            l.v41 = ((l.a3 as i64) as u64);
            return Some(201);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9368d0_part5(l: &mut Locals9368D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_192370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_972030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(196);
        }
        201 => {
            return Some(202);
        }
        202 => {
            l.v42 = ((l.v41 as i64) as u64);
            return Some(if ((l.a3 as i64) < (l.v41 as i64)) { 203 } else { 204 });
        }
        203 => {
            l.v42 = ((l.a3 as i64) as u64);
            return Some(204);
        }
        204 => {
            return Some(if (((l.v36 as i64) >= (l.v42 as i64)) || (({ let _ = ({ l.v43 = l.v34; (l.v43 as i64) }); ((l.v40 as i64) != (l.a3 as i64)) }) && (((l.a2.wrapping_add((l.v40 as i64))) <= -65_i64) || (((l.a3 as i64) > (l.v41 as i64)) && ((l.a2.wrapping_add((l.v42 as i64))) <= -65_i64))))) { 205 } else { 206 });
        }
        205 => {
            let _ = sub_1726a0(&[l.a2, (l.a3 as i64), (l.v40 as i64), (l.v42 as i64), 0_i64, l.v11]);
            return Some(206);
        }
        206 => {
            let _ = sub_972030(&[l.ptr, (l.a2.wrapping_add((l.v40 as i64))), ((l.v42 as i64).wrapping_sub((l.v40 as i64))), 0_i64, 6_i64, 0_i64, 1_i64]);
            l.v34 = l.v43;
            return Some(if (l.v35 == l.v90) { 207 } else { 208 });
        }
        207 => {
            let _ = sub_192370(&[l.v90, l.v16, l.v12, l.v44]);
            l.v34 = l.v91;
            return Some(208);
        }
        208 => {
            l.v45 = (32_i64.wrapping_mul(l.v35));
            let _ = ((l.v34.wrapping_add(l.v45)), 1_i64);
            l.v11 = (l.ptr.wrapping_add(0_i64));
            let _ = qmemcpy(&[(l.v34.wrapping_add((l.v45.wrapping_add(8_i64)))), l.ptr, 24_i64]);
            l.v92 = 0_i64;
            l.v37 = (((l.v41 as i64).wrapping_add(1_i64)) as u64);
            l.v10 = (0_i64 as u64);
            return Some(378);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(if true { 212 } else { 219 });
        }
        212 => {
            l.v37 = (((l.v36 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v36 as i64).wrapping_add(1_i64)) >= (l.a3 as i64)) { 213 } else { 215 });
        }
        213 => {
            return Some(382);
        }
        214 => {
            return Some(215);
        }
        215 => {
            l.v46 = (((l.a2.wrapping_add(0_i64)).wrapping_sub(48_i64)) as u8);
            return Some(if ((l.v46 as i64) >= 10_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(378);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(211);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(if (l.v35 == l.v90) { 221 } else { 222 });
        }
        221 => {
            l.v74 = (l.v10 as i64);
            let _ = sub_192370(&[l.v90, l.v16, l.v12, l.v39]);
            l.v10 = (l.v74 as u64);
            return Some(222);
        }
        222 => {
            l.v34 = l.v91;
            let _ = ((l.v91.wrapping_add((4_i64.wrapping_mul(l.v35)))), 7_i64);
            return Some(239);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(if ((l.v36 as i64) >= (l.a3 as i64)) { 225 } else { 227 });
        }
        225 => {
            return Some(241);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v37 = ((l.v36 as i64) as u64);
            return Some(228);
        }
        228 => {
            return Some(if ((l.a2.wrapping_add((l.v37 as i64))) != 10_i64) { 229 } else { 233 });
        }
        229 => {
            return Some(if ((l.a3 as i64) == 0_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(382);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(228);
        }
        233 => {
            return Some(378);
        }
        234 => {
            return Some(235);
        }
        235 => {
            return Some(if ((l.v38 as i64) == 123_i64) { 236 } else { 243 });
        }
        236 => {
            return Some(if (l.v35 == l.v90) { 237 } else { 238 });
        }
        237 => {
            l.v77 = (l.v10 as i64);
            let _ = sub_192370(&[l.v90, l.v16, l.v12, l.v39]);
            l.v10 = (l.v77 as u64);
            return Some(238);
        }
        238 => {
            l.v34 = l.v91;
            let _ = ((l.v91.wrapping_add((4_i64.wrapping_mul(l.v35)))), 5_i64);
            return Some(239);
        }
        239 => {
            l.v92 = 0_i64;
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9368d0_part6(l: &mut Locals9368D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_192370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v36 = (l.v36 as i64).wrapping_add(1_i64) as u64;
            return Some(241);
        }
        241 => {
            l.v37 = ((l.v36 as i64) as u64);
            return Some(378);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(if ((l.v38 as i64) == 125_i64) { 244 } else { 248 });
        }
        244 => {
            return Some(if (l.v35 == l.v90) { 245 } else { 246 });
        }
        245 => {
            l.v76 = (l.v10 as i64);
            let _ = sub_192370(&[l.v90, l.v16, l.v12, l.v39]);
            l.v10 = (l.v76 as u64);
            return Some(246);
        }
        246 => {
            l.v34 = l.v91;
            let _ = ((l.v91.wrapping_add((4_i64.wrapping_mul(l.v35)))), 6_i64);
            return Some(239);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v37 = ((l.v36 as i64) as u64);
            return Some(if ((l.v36 as i64) >= (l.a3 as i64)) { 250 } else { 251 });
        }
        250 => {
            l.v47 = (0_i64 as u64);
            l.v37 = ((l.v36 as i64) as u64);
            return Some(266);
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(if true { 253 } else { 265 });
        }
        253 => {
            l.v47 = ((l.a2.wrapping_add((l.v37 as i64))) as u64);
            return Some(if ((l.v47 as i64) <= 59_i64) { 254 } else { 258 });
        }
        254 => {
            l.v12 = 864708742116029952_i64;
            return Some(if (_bittest64(&[l.v12, (l.v47 as i64)]) != 0_i64) { 255 } else { 257 });
        }
        255 => {
            return Some(265);
        }
        256 => {
            return Some(257);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(if (((l.v47 as i64) == 123_i64) || ((l.v47 as i64) == 125_i64)) { 259 } else { 261 });
        }
        259 => {
            return Some(265);
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(if ((l.a3 as i64) == 0_i64) { 262 } else { 264 });
        }
        262 => {
            l.v47 = (0_i64 as u64);
            l.v37 = ((l.a3 as i64) as u64);
            return Some(267);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(252);
        }
        265 => {
            l.v47 = ((((((l.v47 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            return Some(266);
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v48 = ((l.v37 as i64).wrapping_sub((l.v36 as i64)));
            return Some(if (((l.v37 as i64) < (l.v36 as i64)) || (((l.v37 as i64) > (l.a3 as i64)) || (({ let _ = ({ let _ = ((l.v12 as u8) as i64); (if ((l.v36 as i64) != 0_i64) { 1_i64 } else { 0_i64 }) }); (((l.v38 as i64) < -64_i64) && ((l.v36 as i64) != 0_i64)) }) || (((l.v37 as i64) != (l.a3 as i64)) && ((l.a2.wrapping_add((l.v37 as i64))) <= -65_i64))))) { 268 } else { 269 });
        }
        268 => {
            let _ = sub_1726a0(&[l.a2, (l.a3 as i64), (l.v36 as i64), (l.v37 as i64), 0_i64, l.v11]);
            return Some(269);
        }
        269 => {
            l.v16 = (l.a2.wrapping_add((l.v36 as i64)));
            return Some(if (((l.v47 as i64) != 0_i64) && ((l.a2.wrapping_add((l.v37 as i64))) == 58_i64)) { 270 } else { 283 });
        }
        270 => {
            return Some(if (l.v48 < 0_i64) { 271 } else { 273 });
        }
        271 => {
            return Some(371);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(if (l.v48 != 0_i64) { 274 } else { 278 });
        }
        274 => {
            l.src = (l.a2.wrapping_add((l.v36 as i64)));
            l.a1 = ((l.v37 as i64).wrapping_sub((l.v36 as i64)));
            l.v49 = sub_308640(&[((l.v37 as i64).wrapping_sub((l.v36 as i64))), 1_i64]);
            return Some(if (l.v49 == 0_i64) { 275 } else { 277 });
        }
        275 => {
            return Some(28);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v50 = l.v49;
            let _ = memcpy(&[l.v49, l.src, l.a1]);
            l.v10 = (0_i64 as u64);
            l.v48 = l.a1;
            return Some(279);
        }
        278 => {
            l.v50 = 1_i64;
            return Some(279);
        }
        279 => {
            return Some(if (l.v35 == l.v90) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9368d0_part7(l: &mut Locals9368D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_192370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v79 = l.v48;
            let _ = sub_192370(&[l.v90, l.v16, l.v12, (l.v47 as i64)]);
            l.v48 = l.v79;
            l.v10 = (0_i64 as u64);
            return Some(281);
        }
        281 => {
            l.v34 = l.v91;
            l.v75 = (32_i64.wrapping_mul(l.v35));
            let _ = ((l.v91.wrapping_add(l.v75)), 0_i64);
            let _ = ((l.v34.wrapping_add((l.v75.wrapping_add(8_i64)))), l.v48);
            let _ = ((l.v34.wrapping_add((l.v75.wrapping_add(16_i64)))), l.v50);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v34.wrapping_add((l.v75.wrapping_add(24_i64)))), l.v48);
            l.v92 = 0_i64;
            l.v37 = (l.v37 as i64).wrapping_add(1_i64) as u64;
            return Some(378);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(if (l.v48 == 0_i64) { 284 } else { 286 });
        }
        284 => {
            l.v37 = (l.v37 as i64).wrapping_add(1_i64) as u64;
            return Some(378);
        }
        285 => {
            return Some(286);
        }
        286 => {
            l.v51 = (((l.v38 as i64).wrapping_sub(48_i64)) as u64);
            return Some(if (((l.v38 as i64).wrapping_sub(48_i64)) >= 10_i64) { 287 } else { 294 });
        }
        287 => {
            return Some(if ((l.v38 as i64) > 46_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(369);
        }
        289 => {
            return Some(290);
        }
        290 => {
            l.v51 = ((l.a2.wrapping_add((l.v36 as i64))) as u64);
            l.v12 = 114349209288704_i64;
            return Some(if (!(_bittest64(&[l.v12, (l.v51 as i64)]) != 0_i64)) { 291 } else { 293 });
        }
        291 => {
            return Some(369);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(if (l.v48 == 1_i64) { 295 } else { 312 });
        }
        295 => {
            return Some(if ((l.v38 as i64) == 43_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(362);
        }
        297 => {
            return Some(298);
        }
        298 => {
            l.v51 = (1_i64 as u64);
            l.v12 = (l.a2.wrapping_add((l.v36 as i64)));
            return Some(if ((l.v38 as i64) == 45_i64) { 299 } else { 301 });
        }
        299 => {
            return Some(362);
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v59 = 0_i64;
            l.v60 = 0_i64;
            return Some(303);
        }
        303 => {
            return Some(if true { 304 } else { 311 });
        }
        304 => {
            l.v61 = (((l.v12.wrapping_add(l.v59)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v61 as i64) > 9_i64) { 305 } else { 307 });
        }
        305 => {
            return Some(362);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v60 = ((l.v61 as i64).wrapping_add((10_i64.wrapping_mul(l.v60))));
            return Some(if ((l.v51 as i64) == 0_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(326);
        }
        309 => {
            return Some(310);
        }
        310 => {
            return Some(303);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(if ((l.v38 as i64) == 45_i64) { 313 } else { 340 });
        }
        313 => {
            l.v63 = (((l.v36 as i64).wrapping_add(1_i64)) as u64);
            l.v60 = 0_i64;
            return Some(if (l.v48 >= 17_i64) { 314 } else { 330 });
        }
        314 => {
            return Some(315);
        }
        315 => {
            l.v66 = (l.v60 as u64);
            l.v65 = (10_i64.wrapping_mul(l.v60));
            return Some(if (!(is_mul_ok(&[10_i64, (l.v66 as i64)]) != 0_i64)) { 316 } else { 318 });
        }
        316 => {
            return Some(362);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v67 = (((l.a2.wrapping_add((l.v63 as i64))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v67 as i64) > 9_i64) { 319 } else { 321 });
        }
        319 => {
            return Some(362);
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9368d0_part8(l: &mut Locals9368D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let is_mul_ok = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_192370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v68 = (__OFSUB__(&[l.v65, (l.v67 as i64)]) != 0_i64);
            l.v60 = (l.v65.wrapping_sub((l.v67 as i64)));
            return Some(if ((l.v68 as i64) != 0_i64) { 322 } else { 324 });
        }
        322 => {
            return Some(362);
        }
        323 => {
            return Some(324);
        }
        324 => {
            l.v63 = (l.v63 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v37 as i64) != (l.v63 as i64)) { 315 } else { 325 });
        }
        325 => {
            return Some(326);
        }
        326 => {
            return Some(if (l.v35 == l.v90) { 327 } else { 328 });
        }
        327 => {
            l.v78 = (l.v10 as i64);
            let _ = sub_192370(&[l.v90, l.v16, l.v12, (l.v51 as i64)]);
            l.v10 = (l.v78 as u64);
            return Some(328);
        }
        328 => {
            l.v34 = l.v91;
            l.v73 = (32_i64.wrapping_mul(l.v35));
            let _ = ((l.v91.wrapping_add(l.v73)), 2_i64);
            let _ = ((l.v34.wrapping_add((l.v73.wrapping_add(8_i64)))), l.v60);
            return Some(366);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(if true { 332 } else { 339 });
        }
        332 => {
            l.v64 = (((l.a2.wrapping_add((l.v63 as i64))).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v64 as i64) > 9_i64) { 333 } else { 335 });
        }
        333 => {
            return Some(339);
        }
        334 => {
            return Some(335);
        }
        335 => {
            l.v60 = ((10_i64.wrapping_mul(l.v60)).wrapping_sub((l.v64 as i64)));
            return Some(if ((l.v37 as i64) == 0_i64) { 336 } else { 338 });
        }
        336 => {
            return Some(326);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(331);
        }
        339 => {
            return Some(361);
        }
        340 => {
            l.v51 = (((l.v37 as i64).wrapping_sub((l.v36 as i64))) as u64);
            l.v12 = (l.a2.wrapping_add((l.v36 as i64)));
            return Some(if ((l.v38 as i64) == 43_i64) { 341 } else { 342 });
        }
        341 => {
            l.v12 = (l.v16.wrapping_add(1_i64));
            l.v51 = ((l.v48.wrapping_sub(1_i64)) as u64);
            return Some(342);
        }
        342 => {
            return Some(if ((l.v51 as i64) < 16_i64) { 343 } else { 345 });
        }
        343 => {
            return Some(302);
        }
        344 => {
            return Some(345);
        }
        345 => {
            l.v69 = 0_i64;
            l.v60 = 0_i64;
            return Some(346);
        }
        346 => {
            return Some(if true { 347 } else { 360 });
        }
        347 => {
            l.v71 = (l.v60 as u64);
            l.v70 = (10_i64.wrapping_mul(l.v60));
            return Some(if (!(is_mul_ok(&[10_i64, (l.v71 as i64)]) != 0_i64)) { 348 } else { 350 });
        }
        348 => {
            return Some(360);
        }
        349 => {
            return Some(350);
        }
        350 => {
            l.v72 = (((l.v12.wrapping_add(l.v69)).wrapping_sub(48_i64)) as u32);
            return Some(if ((l.v72 as i64) > 9_i64) { 351 } else { 353 });
        }
        351 => {
            return Some(360);
        }
        352 => {
            return Some(353);
        }
        353 => {
            l.v68 = ((if ((l.v72 as i64)).overflowing_add(l.v70).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v60 = ((l.v72 as i64).wrapping_add(l.v70));
            return Some(if ((l.v68 as i64) != 0_i64) { 354 } else { 356 });
        }
        354 => {
            return Some(360);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(if ((l.v51 as i64) == 0_i64) { 357 } else { 359 });
        }
        357 => {
            return Some(326);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(346);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0x9368d0 | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137 | blocks=360..397
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_9368d0_part9(l: &mut Locals9368D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_192370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35b2c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_972220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(362);
        }
        362 => {
            l.v52 = (l.v10 as i64);
            l.src = l.v16;
            l.v53 = l.v48;
            let _ = sub_35b2c0(&[l.ptr, l.v16, l.v48]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 363 } else { 368 });
        }
        363 => {
            l.v11 = (l.ptr.wrapping_add(1_i64));
            l.v10 = (l.v52 as u64);
            return Some(if (l.v35 == l.v90) { 364 } else { 365 });
        }
        364 => {
            l.src = (l.ptr.wrapping_add(1_i64));
            let _ = sub_192370(&[l.v90, l.v16, l.v12, l.v54]);
            l.v11 = l.src;
            l.v10 = (l.v52 as u64);
            return Some(365);
        }
        365 => {
            l.v34 = l.v91;
            l.v62 = (32_i64.wrapping_mul(l.v35));
            let _ = ((l.v91.wrapping_add(l.v62)), 3_i64);
            let _ = ((l.v34.wrapping_add((l.v62.wrapping_add(8_i64)))), l.v11);
            return Some(366);
        }
        366 => {
            l.v92 = 0_i64;
            return Some(378);
        }
        367 => {
            return Some(368);
        }
        368 => {
            l.v48 = l.v53;
            l.v16 = l.src;
            return Some(369);
        }
        369 => {
            return Some(if (l.v48 < 0_i64) { 370 } else { 372 });
        }
        370 => {
            return Some(371);
        }
        371 => {
            let _ = sub_16c9a0(&[l.v34, l.v16, l.v12]);
            return Some(372);
        }
        372 => {
            l.src = l.v16;
            l.a1 = l.v48;
            l.v55 = malloc(&[l.v48]);
            return Some(if (l.v55 == 0_i64) { 373 } else { 375 });
        }
        373 => {
            return Some(28);
        }
        374 => {
            return Some(375);
        }
        375 => {
            l.v56 = l.v55;
            let _ = memcpy(&[l.v55, l.src, l.a1]);
            return Some(if (l.v35 == l.v90) { 376 } else { 377 });
        }
        376 => {
            let _ = sub_192370(&[l.v90, l.v16, l.v12, l.v57]);
            return Some(377);
        }
        377 => {
            l.v34 = l.v91;
            l.v58 = (32_i64.wrapping_mul(l.v35));
            let _ = ((l.v91.wrapping_add(l.v58)), 4_i64);
            let _ = ((l.v34.wrapping_add((l.v58.wrapping_add(8_i64)))), l.a1);
            let _ = ((l.v34.wrapping_add((l.v58.wrapping_add(16_i64)))), l.v56);
            // field: GeometryVertex::uv ([f32; 2] @ +24)
            let _ = ((l.v34.wrapping_add((l.v58.wrapping_add(24_i64)))), l.a1);
            l.v92 = 0_i64;
            l.v10 = (0_i64 as u64);
            return Some(378);
        }
        378 => {
            l.v36 = ((l.v37 as i64) as u64);
            return Some(if ((l.v37 as i64) < (l.a3 as i64)) { 379 } else { 381 });
        }
        379 => {
            return Some(142);
        }
        380 => {
            return Some(381);
        }
        381 => {
            return Some(382);
        }
        382 => {
            l.v80 = l.v91;
            l.v81 = ((if (l.v90 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(384);
        }
        383 => {
            return Some(384);
        }
        384 => {
            return Some(386);
        }
        385 => {
            return Some(142);
        }
        386 => {
            return Some(388);
        }
        387 => {
            l.v81 = (1_i64 != 0_i64);
            l.v80 = 0_i64;
            l.v35 = 0_i64;
            return Some(388);
        }
        388 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v97 as i64), 0_i64);
            let _ = (((l.v97 as i64).wrapping_add(1_i64)), 1_i64);
            l.v98 = (0_i64 as i128);
            let _ = ((0_i64.wrapping_add(0_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 8_i64);
            l.v100 = 0_i64;
            let _ = sub_972220(&[l.v80, l.v35, l.ptr, (0_i64.wrapping_add(2_i64))]);
            l.v82 = l.v94;
            let _ = ((l.v94.wrapping_add(8_i64)), l.v100);
            l.v83 = ((l.v97 as i64) as i128);
            l.v84 = ((l.v98 as i64) as i128);
            l.v85 = (0_i64 as i128);
            let _ = ((l.v82.wrapping_add(3_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v82.wrapping_add(2_i64)), (l.v85 as i64));
            let _ = ((l.v82.wrapping_add(1_i64)), (l.v84 as i64));
            let _ = (l.v82, (l.v83 as i64));
            return Some(if (l.v35 != 0_i64) { 389 } else { 394 });
        }
        389 => {
            l.v86 = (l.v80.wrapping_add(2_i64));
            return Some(390);
        }
        390 => {
            l.v87 = (l.v86.wrapping_sub(2_i64));
            return Some(if (((l.v87 == 0_i64) || ((l.v87 == 1_i64) || (l.v87 == 4_i64))) && ((l.v86.wrapping_sub(1_i64)) != 0_i64)) { 391 } else { 392 });
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v86 = (l.v86 as i64).wrapping_add(4_i64);
            l.v35 = (l.v35 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v35 != 0_i64) { 390 } else { 393 });
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(if (!((l.v81 as i64) != 0_i64)) { 395 } else { 396 });
        }
        395 => {
            let _ = free(&[l.v80]);
            return Some(396);
        }
        396 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x9368d0 | size=3227B | source=crates/kr-assets/src/loaders/fbx/ascii.rs:137
// attributed_module=kr_assets::loaders::fbx::ascii | attr_crate=kr-assets | attr_source=crates/kr-assets/src/loaders/fbx/ascii.rs:64 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_9368d0(mut a1: i64, mut a2: i64, mut a3: u64) {
    let mut l = Locals9368D0 {
        a1,
        a2,
        a3,
        ptr: 0_i64,
        src: 0_i64,
        v10: 0_u64,
        v100: 0_i64,
        v11: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i32,
        v16: 0_i64,
        v17: 0_i32,
        v18: 0_u32,
        v19: 0_u8,
        v20: 0_i64,
        v21: 0_i32,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_u32,
        v29: 0_i32,
        v30: 0_i32,
        v31: 0_u32,
        v32: false,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_u64,
        v37: 0_u64,
        v38: 0_u32,
        v39: 0_i64,
        v40: 0_u64,
        v41: 0_u64,
        v42: 0_u64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_u8,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0.0_f64,
        v60: 0_i64,
        v61: 0_u32,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_u32,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_u32,
        v68: false,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_u32,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: false,
        v82: 0_i64,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_u32,
        v89: 0.0_f64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v94: 0_i64,
        v95: 0_i32,
        v97: 0_i128,
        v98: 0_i128,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_9368d0_part0(&mut l, _pc),
            1 => sub_9368d0_part1(&mut l, _pc),
            2 => sub_9368d0_part2(&mut l, _pc),
            3 => sub_9368d0_part3(&mut l, _pc),
            4 => sub_9368d0_part4(&mut l, _pc),
            5 => sub_9368d0_part5(&mut l, _pc),
            6 => sub_9368d0_part6(&mut l, _pc),
            7 => sub_9368d0_part7(&mut l, _pc),
            8 => sub_9368d0_part8(&mut l, _pc),
            9 => sub_9368d0_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
