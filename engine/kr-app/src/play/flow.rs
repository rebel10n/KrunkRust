// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/flow.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x89d5f0 | source=crates/kr-app/src/play/flow.rs:529 | blocks=221 | chunks=6
#[allow(dead_code)]
struct Locals89D5F0 {
    a1: i64,
    a2: i64,
    a3: u64,
    i: i64,
    ptr: i64,
    v10: i64,
    v100: i64,
    v101: i128,
    v102: i128,
    v11: u64,
    v12: i64,
    v13: i64,
    v14: u64,
    v15: bool,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: u64,
    v21: i8,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: u64,
    v27: i64,
    v28: i64,
    v29: i32,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v36: i64,
    v37: i128,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i128,
    v48: i8,
    v49: i64,
    v5: i64,
    v50: i32,
    v51: i64,
    v52: u64,
    v53: u8,
    v54: bool,
    v55: i8,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i128,
    v65: i8,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i8,
    v7: i64,
    v70: u64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i8,
    v76: i32,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: i64,
    v80: u64,
    v81: i128,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i128,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i32,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
}

// split-helper 1/6 | addr=0x89d5f0 | source=crates/kr-app/src/play/flow.rs:529 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_89d5f0_part0(l: &mut Locals89D5F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v83;
            l.v4 = (l.a1.wrapping_add(7157_i64));
            l.v80 = ((l.a3 as i64) as u64);
            return Some(if (l.v4 == (l.a3 as i64)) { 1 } else { 3 });
        }
        1 => {
            return None;
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v5 = l.a1;
            l.v78 = (l.a1.wrapping_add(3263_i64));
            l.v6 = (l.a1.wrapping_add(3264_i64));
            l.v79 = l.a1;
            l.v89 = l.v6;
            l.v100 = l.a2;
            l.v92 = l.v4;
            return Some(if (l.v6 != 0_i64) { 4 } else { 91 });
        }
        4 => {
            l.v7 = malloc(&[(24_i64.wrapping_mul(l.v6))]);
            return Some(if (l.v7 == 0_i64) { 5 } else { 7 });
        }
        5 => {
            let _ = sub_16c973(&[8_i64, (24_i64.wrapping_mul(l.v6))]);
            return Some(89);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v3 = l.v6;
            l.v77 = l.v7;
            l.v8 = (l.v7.wrapping_add(2_i64));
            l.v9 = (l.v78.wrapping_add(96_i64));
            return Some(8);
        }
        8 => {
            l.v11 = (l.v9 as u64);
            return Some(if (l.v9 != 0_i64) { 9 } else { 14 });
        }
        9 => {
            l.v12 = (l.v9.wrapping_sub(1_i64));
            l.v13 = malloc(&[l.v9]);
            return Some(if (l.v13 == 0_i64) { 10 } else { 13 });
        }
        10 => {
            return Some(11);
        }
        11 => {
            let _ = sub_16c973(&[1_i64, (l.v11 as i64)]);
            return Some(12);
        }
        12 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v26 as i64), 0_i64]);
            return Some(13);
        }
        13 => {
            l.v10 = l.v13;
            let _ = memcpy(&[l.v13, l.v12, (l.v11 as i64)]);
            return Some(15);
        }
        14 => {
            l.v10 = 1_i64;
            return Some(15);
        }
        15 => {
            let _ = ((l.v8.wrapping_sub(2_i64)), (l.v11 as i64));
            let _ = ((l.v8.wrapping_sub(1_i64)), l.v10);
            let _ = (l.v8, (l.v11 as i64));
            l.v8 = (l.v8 as i64).wrapping_add(3_i64);
            l.v9 = (l.v9 as i64).wrapping_add(63_i64);
            l.v3 = (l.v3 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v3 != 0_i64) { 8 } else { 16 });
        }
        16 => {
            l.v6 = l.v89;
            l.v14 = (l.v77 as u64);
            l.v5 = l.v79;
            l.v4 = l.v92;
            l.v99 = (l.v79.wrapping_add(3262_i64));
            l.v15 = ((if ((l.v80 as i64) == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v80 as i64) < 2_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(95);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if (!((l.v15 as i64) != 0_i64)) { 21 } else { 26 });
        }
        21 => {
            return Some(if ((l.v80 as i64) != 3_i64) { 22 } else { 24 });
        }
        22 => {
            return Some(214);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(95);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v77 = (l.v14 as i64);
            let _ = sub_b70a60(&[0_i64, 0_i64, 13_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 27 } else { 29 });
        }
        27 => {
            l.v27 = (0_i64.wrapping_add(2_i64));
            l.v28 = (0_i64.wrapping_add(1_i64));
            l.v3 = (((((l.v3 as i64) >> 8) << 8) | (((if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            return Some(31);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v27 = 2_i64;
            l.v58 = malloc(&[2_i64]);
            return Some(if (l.v58 != 0_i64) { 30 } else { 88 });
        }
        30 => {
            l.v28 = l.v58;
            let _ = (l.v58, 32123_i64);
            l.v3 = (((((l.v3 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            return Some(31);
        }
        31 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v28);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v27);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v84 = l.v28;
            l.v85 = l.v27;
            let _ = sub_5f3650(&[l.v95, 0_i64]);
            return Some(if ((l.v95.wrapping_add(0_i64)) != 255_i64) { 32 } else { 71 });
        }
        32 => {
            l.v14 = (l.v77 as u64);
            return Some(if ((l.v95.wrapping_add(0_i64)) == 5_i64) { 33 } else { 68 });
        }
        33 => {
            l.v76 = (l.v3 as i32);
            l.v93 = l.v28;
            l.v59 = 0_i64;
            l.v60 = (l.v95.wrapping_add(8_i64));
            return Some(if ((l.v95.wrapping_add(8_i64)) != 0_i64) { 34 } else { 35 });
        }
        34 => {
            l.v60 = l.v96;
            return Some(35);
        }
        35 => {
            l.v59 = (((((l.v59 as i64) >> 8) << 8) | (((if ((l.v95.wrapping_add(8_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            let _ = (0_i64, l.v59);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v95.wrapping_add(8_i64)));
            l.v84 = l.v59;
            l.v85 = 0_i64;
            l.v86 = (l.v95.wrapping_add(8_i64));
            l.v87 = (l.v95.wrapping_add(16_i64));
            l.v88 = l.v60;
            l.v78 = (l.v5.wrapping_add(3265_i64));
            return Some(36);
        }
        36 => {
            return Some(if true { 37 } else { 59 });
        }
        37 => {
            let _ = sub_17772f0(&[(l.v81 as i64), 0_i64]);
            return Some(if ((l.v81 as i64) == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(59);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x89d5f0 | source=crates/kr-app/src/play/flow.rs:529 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_89d5f0_part1(l: &mut Locals89D5F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_594ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a2f070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v61 = ((l.v81 as i64).wrapping_add(((24_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))).wrapping_add(360_i64))));
            return Some(if (l.v61 == -1_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(59);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v62 = ((l.v81 as i64).wrapping_add(((24_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))).wrapping_add(368_i64))));
            l.v63 = ((l.v81 as i64).wrapping_add(((24_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))).wrapping_add(376_i64))));
            l.v64 = (((l.v81 as i64).wrapping_add((32_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))))) as i128);
            l.v102 = (((l.v81 as i64).wrapping_add(((32_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))).wrapping_add(16_i64)))) as i128);
            l.v101 = ((l.v64 as i64) as i128);
            return Some(if (sub_a4a440(&[l.v78, l.v62, l.v63]) != 0_i64) { 44 } else { 56 });
        }
        44 => {
            let _ = sub_a2f070(&[(l.v81 as i64)]);
            let _ = sub_a4a610(&[(l.v90 as i64), l.v99, l.v62, l.v63, (l.v81 as i64), 0_i64, 0_i64, (l.v75 as i64), 0_i64]);
            return Some(if ((l.v90 as i64) != 255_i64) { 45 } else { 55 });
        }
        45 => {
            l.v65 = (((l.v90 as i64).wrapping_sub(6_i64)) as i8);
            return Some(if ((l.v90 as i64) < 6_i64) { 46 } else { 47 });
        }
        46 => {
            l.v65 = (4_i64 as i8);
            return Some(47);
        }
        47 => {
            return Some(if ((l.v65 as i64) >= 3_i64) { 48 } else { 54 });
        }
        48 => {
            return Some(if ((l.v65 as i64) == 3_i64) { 49 } else { 52 });
        }
        49 => {
            return Some(if (((l.v90 as i64).wrapping_add(1_i64)) != 0_i64) { 50 } else { 51 });
        }
        50 => {
            let _ = free(&[l.v91]);
            return Some(51);
        }
        51 => {
            return Some(53);
        }
        52 => {
            let _ = sub_5946b0(&[(l.v90 as i64)]);
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = sub_5946b0(&[(l.v101 as i64)]);
            l.v5 = l.v79;
            return Some(if (l.v61 != 0_i64) { 57 } else { 58 });
        }
        57 => {
            let _ = free(&[l.v62]);
            return Some(58);
        }
        58 => {
            return Some(36);
        }
        59 => {
            l.v14 = (l.v77 as u64);
            return Some(60);
        }
        60 => {
            return Some(if true { 61 } else { 67 });
        }
        61 => {
            let _ = sub_17772f0(&[(l.v81 as i64), 0_i64]);
            return Some(if ((l.v81 as i64) == 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(67);
        }
        63 => {
            return Some(64);
        }
        64 => {
            let _ = ((l.v90 as i64), ((l.v81 as i64).wrapping_add((32_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))))));
            return Some(if (((l.v81 as i64).wrapping_add(((24_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))).wrapping_add(360_i64)))) != 0_i64) { 65 } else { 66 });
        }
        65 => {
            let _ = free(&[((l.v81 as i64).wrapping_add(((24_i64.wrapping_mul((l.ptr.wrapping_add(0_i64)))).wrapping_add(368_i64))))]);
            return Some(66);
        }
        66 => {
            let _ = sub_594ad0(&[(l.v90 as i64)]);
            return Some(60);
        }
        67 => {
            l.v6 = l.v89;
            l.v28 = l.v93;
            l.v3 = (((((l.v3 as i64) >> 8) << 8) | (((l.v76 as i64) as u8) as i64)));
            return Some(69);
        }
        68 => {
            let _ = sub_5946b0(&[l.v95]);
            return Some(69);
        }
        69 => {
            return Some(82);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v66 = (l.v95.wrapping_add(8_i64));
            l.v14 = (l.v77 as u64);
            return Some(if ((l.v95.wrapping_add(8_i64)) == 1_i64) { 72 } else { 76 });
        }
        72 => {
            l.v68 = (((l.v95.wrapping_add(8_i64)).wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v68.wrapping_sub(2_i64)) < 2_i64) || (l.v68 == 0_i64)) { 73 } else { 75 });
        }
        73 => {
            return Some(81);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v67 = (l.v95.wrapping_add(8_i64));
            let _ = (((l.v95.wrapping_add(8_i64)).wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(80);
        }
        76 => {
            return Some(if (((l.v95.wrapping_add(8_i64)) != 0_i64) || (((l.v95.wrapping_add(8_i64)).wrapping_add(16_i64)) == 0_i64)) { 77 } else { 79 });
        }
        77 => {
            return Some(81);
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v67 = (l.v95.wrapping_add(8_i64));
            let _ = free(&[((l.v95.wrapping_add(8_i64)).wrapping_add(8_i64))]);
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x89d5f0 | source=crates/kr-app/src/play/flow.rs:529 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_89d5f0_part2(l: &mut Locals89D5F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89e2b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33020 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_af8940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v66 = l.v67;
            l.v14 = (l.v77 as u64);
            return Some(81);
        }
        81 => {
            let _ = free(&[l.v66]);
            return Some(82);
        }
        82 => {
            l.v69 = (0_i64 as i8);
            return Some(if (((l.v5.wrapping_add(52538_i64)) == 1_i64) && ((l.v5.wrapping_add(52539_i64)) != 0_i64)) { 83 } else { 84 });
        }
        83 => {
            l.v69 = (sub_af8940(&[(l.v5.wrapping_add(6279_i64))]) as i8);
            return Some(84);
        }
        84 => {
            let _ = ((l.v5.wrapping_add(52535_i64)), (l.v69 as i64));
            return Some(if (l.v3 == 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = free(&[l.v28]);
            return Some(86);
        }
        86 => {
            return Some(214);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            let _ = sub_16c973(&[1_i64, 2_i64]);
            let _ = sub_89e2b0(&[l.v73, l.v74]);
            return None;
        }
        90 => {
            return Some(91);
        }
        91 => {
            l.v14 = (8_i64 as u64);
            l.v99 = (l.a1.wrapping_add(3262_i64));
            l.v15 = ((if ((l.v80 as i64) == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v80 as i64) >= 2_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(20);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(95);
        }
        95 => {
            let _ = (l.v95, 0_i64);
            let _ = ((l.v95.wrapping_add(16_i64)), 0_i64);
            l.v16 = l.v78;
            return Some(if (l.v6 == 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(199);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v77 = (l.v14 as i64);
            return Some(if (l.v4 == 2_i64) { 99 } else { 131 });
        }
        99 => {
            l.v17 = (504_i64.wrapping_mul(l.v6));
            l.v18 = (l.v78.wrapping_add(320_i64));
            l.v11 = (0_i64 as u64);
            l.v19 = 0_i64;
            return Some(100);
        }
        100 => {
            return Some(if ((l.v80 as i64) != 0_i64) { 101 } else { 103 });
        }
        101 => {
            return Some(108);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v20 = ((l.v5.wrapping_add(3276_i64)) as u64);
            return Some(if ((l.v11 as i64) >= (l.v20 as i64)) { 104 } else { 106 });
        }
        104 => {
            return Some(111);
        }
        105 => {
            return Some(106);
        }
        106 => {
            let _ = sub_a33020(&[(l.v81 as i64), (l.v19.wrapping_add((l.v5.wrapping_add(3275_i64))))]);
            let _ = sub_a33020(&[0_i64, l.v18]);
            l.v21 = (sub_a33260(&[(l.v81 as i64), 0_i64]) as i8);
            l.v5 = l.v79;
            let _ = sub_9e0100(&[0_i64]);
            let _ = sub_9e0100(&[(l.v81 as i64)]);
            return Some(if ((l.v21 as i64) == 0_i64) { 107 } else { 120 });
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v22 = (l.v18.wrapping_sub(28_i64));
            l.v78 = l.v18;
            return Some(if (l.v22 != 0_i64) { 109 } else { 113 });
        }
        109 => {
            l.v23 = (l.v18.wrapping_sub(29_i64));
            l.v24 = malloc(&[l.v22]);
            return Some(if (l.v24 == 0_i64) { 110 } else { 112 });
        }
        110 => {
            let _ = sub_16c973(&[1_i64, l.v22]);
            return Some(111);
        }
        111 => {
            let _ = sub_172658(&[(l.v11 as i64), (l.v20 as i64), 0_i64]);
            return Some(112);
        }
        112 => {
            l.v25 = l.v24;
            let _ = memcpy(&[l.v24, l.v23, l.v22]);
            return Some(114);
        }
        113 => {
            l.v25 = 1_i64;
            return Some(114);
        }
        114 => {
            let _ = ((l.v90 as i64), l.v22);
            let _ = (((l.v90 as i64).wrapping_add(1_i64)), l.v25);
            l.v91 = l.v22;
            l.v26 = ((l.v79.wrapping_add(3276_i64)) as u64);
            return Some(if ((l.v11 as i64) >= (l.v26 as i64)) { 115 } else { 117 });
        }
        115 => {
            return Some(12);
        }
        116 => {
            return Some(117);
        }
        117 => {
            let _ = sub_a33020(&[0_i64, (l.v19.wrapping_add((l.v79.wrapping_add(3275_i64))))]);
            let _ = sub_5944d0(&[(l.v81 as i64), l.v95, (l.v90 as i64), 0_i64]);
            l.v18 = l.v78;
            return Some(if ((l.v81 as i64) != 255_i64) { 118 } else { 119 });
        }
        118 => {
            let _ = sub_5946b0(&[(l.v81 as i64)]);
            return Some(119);
        }
        119 => {
            l.v5 = l.v79;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x89d5f0 | source=crates/kr-app/src/play/flow.rs:529 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_89d5f0_part3(l: &mut Locals89D5F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a39540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v18 = (l.v18 as i64).wrapping_add(504_i64);
            l.v19 = (l.v19 as i64).wrapping_add(32_i64);
            l.v11 = (l.v11 as i64).wrapping_add(1_i64) as u64;
            l.v17 = (l.v17 as i64).wrapping_sub(504_i64);
            return Some(if (l.v17 != 0_i64) { 100 } else { 121 });
        }
        121 => {
            l.v49 = (l.v5.wrapping_add(3264_i64));
            l.v50 = ((2_i64.wrapping_sub((if ((l.v80 as i64) == 3_i64) { 1_i64 } else { 0_i64 }))) as i32);
            return Some(if ((l.v80 as i64) == 1_i64) { 122 } else { 123 });
        }
        122 => {
            l.v50 = (0_i64 as i32);
            return Some(123);
        }
        123 => {
            l.v76 = ((l.v50 as i64) as i32);
            l.v6 = l.v89;
            l.v14 = (l.v77 as u64);
            l.v4 = l.v92;
            return Some(if (l.v49 == 0_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(199);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v16 = (l.v5.wrapping_add(3263_i64));
            l.v30 = l.v49;
            l.v97 = (56_i64.wrapping_mul(l.v49));
            l.v31 = malloc(&[(56_i64.wrapping_mul(l.v49))]);
            return Some(if (l.v31 == 0_i64) { 127 } else { 130 });
        }
        127 => {
            return Some(128);
        }
        128 => {
            let _ = sub_16c973(&[8_i64, l.v97]);
            return Some(182);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(137);
        }
        131 => {
            l.v29 = ((2_i64.wrapping_sub((if ((l.v80 as i64) == 3_i64) { 1_i64 } else { 0_i64 }))) as i32);
            return Some(if ((l.v80 as i64) == 1_i64) { 132 } else { 133 });
        }
        132 => {
            l.v29 = (0_i64 as i32);
            return Some(133);
        }
        133 => {
            l.v76 = ((l.v29 as i64) as i32);
            l.v30 = l.v6;
            l.v97 = (56_i64.wrapping_mul(l.v6));
            l.v31 = malloc(&[(56_i64.wrapping_mul(l.v6))]);
            return Some(if (l.v31 == 0_i64) { 134 } else { 136 });
        }
        134 => {
            return Some(128);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v98 = l.v31;
            l.v32 = (l.v31.wrapping_add(24_i64));
            l.v78 = l.v16;
            l.v33 = (l.v16.wrapping_add(352_i64));
            l.v34 = 0_i64;
            l.v94 = ((l.v76 as i64) as i32);
            l.i = l.v30;
            return Some(138);
        }
        138 => {
            return Some(if (l.i != 0_i64) { 139 } else { 159 });
        }
        139 => {
            l.v38 = (l.v78.wrapping_add((504_i64.wrapping_mul(l.v34))));
            return Some(if ((l.v76 as i64) == 0_i64) { 141 } else { 147 });
        }
        140 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as i64;
            return Some(138);
        }
        141 => {
            l.v40 = l.v33;
            return Some(if (l.v33 != -1_i64) { 142 } else { 144 });
        }
        142 => {
            return Some(152);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(145);
        }
        145 => {
            l.v39 = (l.v38.wrapping_add(320_i64));
            return Some(151);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(if (((l.v94 as i64) != 1_i64) || ((l.v33.wrapping_add(32_i64)) == -1_i64)) { 148 } else { 150 });
        }
        148 => {
            return Some(145);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v39 = (l.v38.wrapping_add(384_i64));
            return Some(151);
        }
        151 => {
            l.v40 = l.v39;
            return Some(152);
        }
        152 => {
            let _ = sub_a39540(&[0_i64, l.v40]);
            l.v11 = ((l.v33.wrapping_sub(32_i64)) as u64);
            return Some(if ((l.v11 as i64) != 0_i64) { 153 } else { 157 });
        }
        153 => {
            l.v93 = l.v34;
            l.v41 = l.i;
            l.v42 = (l.v33.wrapping_sub(33_i64));
            l.v43 = malloc(&[(l.v11 as i64)]);
            return Some(if (l.v43 == 0_i64) { 154 } else { 156 });
        }
        154 => {
            return Some(11);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v36 = l.v43;
            let _ = memcpy(&[l.v43, l.v42, (l.v11 as i64)]);
            l.i = l.v41;
            l.v34 = l.v93;
            return Some(158);
        }
        157 => {
            l.v36 = 1_i64;
            return Some(158);
        }
        158 => {
            let _ = (l.ptr, (0_i64.wrapping_add(2_i64)));
            l.v81 = (0_i64 as i128);
            let _ = ((l.v32.wrapping_sub(3_i64)), (l.v11 as i64));
            let _ = ((l.v32.wrapping_sub(2_i64)), l.v36);
            let _ = ((l.v32.wrapping_sub(1_i64)), (l.v11 as i64));
            l.v37 = (l.ptr as i128);
            let _ = (l.v32, (l.v81 as i64));
            let _ = ((l.v32.wrapping_add(1_i64)), (l.v37 as i64));
            l.v34 = (l.v34.wrapping_add(1_i64));
            l.v32 = (l.v32.wrapping_add(56_i64));
            l.v33 = (l.v33 as i64).wrapping_add(504_i64);
            return Some(138);
        }
        159 => {
            l.v78 = (l.v98.wrapping_add(l.v97));
            l.v14 = ((l.v97.wrapping_sub(56_i64)) as u64);
            l.v30 = (l.v98.wrapping_add(56_i64));
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x89d5f0 | source=crates/kr-app/src/play/flow.rs:529 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_89d5f0_part4(l: &mut Locals89D5F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if true { 161 } else { 181 });
        }
        161 => {
            l.v44 = (l.v30.wrapping_sub(7_i64));
            return Some(if (l.v44 == -1_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(181);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v45 = (l.v30.wrapping_sub(6_i64));
            l.v46 = (l.v30.wrapping_sub(5_i64));
            l.v47 = ((l.v30.wrapping_sub(2_i64)) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v30.wrapping_sub(1_i64)));
            let _ = (0_i64, (l.v47 as i64));
            let _ = sub_a4a610(&[(l.v81 as i64), l.v99, l.v45, l.v46, 0_i64, 0_i64, 0_i64, (l.v75 as i64), 0_i64]);
            return Some(if ((l.v81 as i64) != 255_i64) { 165 } else { 175 });
        }
        165 => {
            l.v48 = (((l.v81 as i64).wrapping_sub(6_i64)) as i8);
            return Some(if ((l.v81 as i64) < 6_i64) { 166 } else { 167 });
        }
        166 => {
            l.v48 = (4_i64 as i8);
            return Some(167);
        }
        167 => {
            return Some(if ((l.v48 as i64) >= 3_i64) { 168 } else { 174 });
        }
        168 => {
            return Some(if ((l.v48 as i64) == 3_i64) { 169 } else { 172 });
        }
        169 => {
            return Some(if (((l.v81 as i64).wrapping_add(1_i64)) != 0_i64) { 170 } else { 171 });
        }
        170 => {
            let _ = free(&[(l.ptr.wrapping_add(0_i64))]);
            return Some(171);
        }
        171 => {
            return Some(173);
        }
        172 => {
            let _ = sub_9e0100(&[(l.v81 as i64)]);
            return Some(173);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(if (l.v44 != 0_i64) { 176 } else { 177 });
        }
        176 => {
            let _ = free(&[l.v45]);
            return Some(177);
        }
        177 => {
            l.v14 = ((l.v14 as i64).wrapping_sub(56_i64) as u64);
            l.v30 = (l.v30 as i64).wrapping_add(56_i64);
            return Some(if ((l.v14 as i64) == -56_i64) { 178 } else { 180 });
        }
        178 => {
            return Some(198);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(160);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(if (l.v78 != l.v30) { 183 } else { 197 });
        }
        183 => {
            l.v51 = (l.v30.wrapping_add(40_i64));
            l.v52 = (({ let _d = 56_i64; if _d == 0 { 0_i64 } else { (l.v14 as i64).wrapping_div(_d) } }) as u64);
            return Some(184);
        }
        184 => {
            return Some(if ((l.v51.wrapping_sub(5_i64)) != 0_i64) { 185 } else { 186 });
        }
        185 => {
            let _ = free(&[(l.v51.wrapping_sub(4_i64))]);
            return Some(186);
        }
        186 => {
            l.v53 = ((l.v51.wrapping_sub(16_i64)) as u8);
            l.v54 = ((if ((l.v53 as i64) < 6_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v55 = (((l.v53 as i64).wrapping_sub(6_i64)) as i8);
            return Some(if ((l.v54 as i64) != 0_i64) { 187 } else { 188 });
        }
        187 => {
            l.v55 = (4_i64 as i8);
            return Some(188);
        }
        188 => {
            return Some(if ((l.v55 as i64) >= 3_i64) { 189 } else { 195 });
        }
        189 => {
            return Some(if ((l.v55 as i64) == 3_i64) { 190 } else { 193 });
        }
        190 => {
            return Some(if ((l.v51.wrapping_sub(1_i64)) != 0_i64) { 191 } else { 192 });
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(194);
        }
        193 => {
            let _ = sub_9e0100(&[(l.v51.wrapping_sub(2_i64))]);
            return Some(194);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v51 = (l.v51 as i64).wrapping_add(7_i64);
            l.v52 = (l.v52 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v52 as i64) != 0_i64) { 184 } else { 196 });
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(198);
        }
        198 => {
            let _ = free(&[l.v98]);
            l.v6 = l.v89;
            l.v14 = (l.v77 as u64);
            l.v5 = l.v79;
            l.v4 = l.v92;
            return Some(199);
        }
        199 => {
            return Some(if (l.v4 == 2_i64) { 200 } else { 203 });
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x89d5f0 | source=crates/kr-app/src/play/flow.rs:529 | blocks=200..221
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_89d5f0_part5(l: &mut Locals89D5F0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_594a30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a6470 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_656280 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7b6990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v95, 24_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            let _ = ((l.v90 as i64), 0_i64);
            let _ = (((l.v90 as i64).wrapping_add(1_i64)), 1_i64);
            l.v91 = 0_i64;
            let _ = ((l.ptr.wrapping_add(0_i64)), 1610612768_i64);
            let _ = ((l.v81 as i64), (l.v90 as i64));
            let _ = (((l.v81 as i64).wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_17799b0(&[0_i64, (l.v81 as i64)]) != 0_i64) { 201 } else { 202 });
        }
        201 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v75 as i64), 0_i64, 0_i64]);
            return Some(202);
        }
        202 => {
            let _ = ((l.v102 as i64), l.v91);
            l.v101 = ((l.v90 as i64) as i128);
            let _ = sub_5a6470(&[0_i64, 13_i64]);
            let _ = sub_5946b0(&[0_i64]);
            return Some(213);
        }
        203 => {
            return Some(if (l.v95 != 0_i64) { 204 } else { 205 });
        }
        204 => {
            l.v56 = (l.v95.wrapping_add(16_i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v95);
            l.v85 = 0_i64;
            l.v86 = l.v95;
            l.v87 = (l.v95.wrapping_add(8_i64));
            l.v57 = 1_i64;
            return Some(206);
        }
        205 => {
            l.v57 = 0_i64;
            l.v56 = 0_i64;
            return Some(206);
        }
        206 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v57);
            l.v84 = l.v57;
            l.v88 = l.v56;
            return Some(207);
        }
        207 => {
            return Some(if true { 208 } else { 212 });
        }
        208 => {
            let _ = sub_17772f0(&[(l.v81 as i64), 0_i64]);
            return Some(if ((l.v81 as i64) == 0_i64) { 209 } else { 211 });
        }
        209 => {
            return Some(212);
        }
        210 => {
            return Some(211);
        }
        211 => {
            let _ = sub_594a30(&[(l.v81 as i64)]);
            return Some(207);
        }
        212 => {
            l.v5 = l.v79;
            return Some(213);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v70 = ((l.v80 as i64) as u64);
            let _ = ((l.v5.wrapping_add(7157_i64)), (l.v80 as i64));
            let _ = sub_656280(&[0_i64, (l.v70 as i64)]);
            let _ = sub_5a6470(&[0_i64, 8_i64]);
            let _ = ((l.v5.wrapping_add(3208_i64)), 1_i64);
            let _ = ((l.v5.wrapping_add(3209_i64)), (l.v70 as i64));
            let _ = sub_7b6990(&[l.v5, l.v100, (l.v14 as i64)]);
            let _ = ((l.v5.wrapping_add(19728_i64)), 1_i64);
            return Some(if (l.v6 != 0_i64) { 215 } else { 220 });
        }
        215 => {
            l.v71 = (l.v14 as i64);
            l.v72 = ((l.v14 as i64).wrapping_add(8_i64));
            return Some(216);
        }
        216 => {
            return Some(if ((l.v72.wrapping_sub(1_i64)) != 0_i64) { 217 } else { 218 });
        }
        217 => {
            return Some(218);
        }
        218 => {
            l.v72 = (l.v72 as i64).wrapping_add(3_i64);
            l.v6 = (l.v6 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v6 != 0_i64) { 216 } else { 219 });
        }
        219 => {
            let _ = free(&[l.v71]);
            return Some(220);
        }
        220 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x89d5f0 | size=3259B | source=crates/kr-app/src/play/flow.rs:529
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_89d5f0(mut a1: i64, mut a2: i64, mut a3: u64) {
    let mut l = Locals89D5F0 {
        a1,
        a2,
        a3,
        i: 0_i64,
        ptr: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i128,
        v102: 0_i128,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_u64,
        v15: false,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_u64,
        v21: 0_i8,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i32,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i128,
        v48: 0_i8,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i32,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_u8,
        v54: false,
        v55: 0_i8,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i128,
        v65: 0_i8,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i8,
        v7: 0_i64,
        v70: 0_u64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i8,
        v76: 0_i32,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_u64,
        v81: 0_i128,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i128,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i32,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_89d5f0_part0(&mut l, _pc),
            1 => sub_89d5f0_part1(&mut l, _pc),
            2 => sub_89d5f0_part2(&mut l, _pc),
            3 => sub_89d5f0_part3(&mut l, _pc),
            4 => sub_89d5f0_part4(&mut l, _pc),
            5 => sub_89d5f0_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=464 | chunks=12
#[allow(dead_code)]
struct Locals88D590 {
    a1: u64,
    a2: i64,
    a3: i64,
    a4: f64,
    memptr: i64,
    ptr: i64,
    v10: u64,
    v100: u64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: u64,
    v105: u64,
    v106: u64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i128,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: u64,
    v119: u64,
    v12: i64,
    v120: i64,
    v121: i32,
    v122: i8,
    v123: i64,
    v124: i64,
    v125: i8,
    v126: i64,
    v127: f64,
    v128: bool,
    v129: i128,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: u64,
    v136: u64,
    v137: i64,
    v138: i32,
    v139: i8,
    v14: f64,
    v140: i64,
    v141: i64,
    v142: i8,
    v143: i64,
    v144: f64,
    v145: bool,
    v146: i128,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: f64,
    v150: i64,
    v151: i64,
    v152: u64,
    v153: u64,
    v154: i64,
    v155: i32,
    v156: i8,
    v157: i64,
    v158: i64,
    v159: i8,
    v16: i64,
    v160: i64,
    v161: f64,
    v162: bool,
    v163: i128,
    v164: i64,
    v165: i8,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i128,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: u64,
    v177: u64,
    v178: i64,
    v179: i32,
    v18: i64,
    v180: i8,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: f64,
    v186: i128,
    v187: f32,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: f64,
    v191: i64,
    v192: f64,
    v193: f64,
    v194: u64,
    v195: f64,
    v197: f64,
    v198: u64,
    v199: f64,
    v20: i64,
    v200: i64,
    v201: f64,
    v202: f64,
    v203: f64,
    v204: f64,
    v205: i64,
    v206: i8,
    v207: f64,
    v208: u64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: i8,
    v216: f64,
    v217: i64,
    v219: i64,
    v22: i64,
    v221: i64,
    v223: i64,
    v224: i64,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: i64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i64,
    v235: i64,
    v236: i64,
    v237: i64,
    v238: i64,
    v24: f64,
    v25: f64,
    v26: i64,
    v27: u64,
    v29: i64,
    v30: i64,
    v31: f64,
    v32: i64,
    v33: bool,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i128,
    v38: i64,
    v39: i64,
    v4: u64,
    v41: i64,
    v42: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: u64,
    v5: u64,
    v50: u64,
    v51: i64,
    v52: i32,
    v53: i8,
    v54: i64,
    v55: i64,
    v56: i8,
    v57: i32,
    v58: i64,
    v6: u64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i128,
    v68: i8,
    v69: i64,
    v7: f64,
    v70: i64,
    v71: i64,
    v72: u64,
    v73: i64,
    v74: i64,
    v75: i8,
    v76: i32,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: u64,
    v80: i64,
    v81: i32,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: u64,
    v87: i64,
    v88: i64,
    v89: i128,
    v9: u64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: f64,
    v96: u64,
    v97: f64,
    v98: f64,
    v99: f64,
}

// split-helper 1/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part0(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b7f660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v5 = (16_i64 as u64);
            return Some(if ((l.a3 ^ -9223372036854775808_i64) < 33_i64) { 1 } else { 2 });
        }
        1 => {
            l.v5 = ((l.a3 ^ -9223372036854775808_i64) as u64);
            return Some(2);
        }
        2 => {
            l.v6 = ((l.a1 as i64) as u64);
            return Some(match (l.v5 as i64) {
                0_i64 => 4, /* unrecovered variant at 0x88d590 */
                _ => 461, /* unrecovered default arm at 0x88d590 */
            });
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(if (((l.a1 as i64).wrapping_add(84480_i64)) != 1_i64) { 5 } else { 7 });
        }
        5 => {
            return None;
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v7 = ((l.a3.wrapping_add(8_i64)) as f64);
            l.v8 = (0_i64 as u64);
            return Some(if ((l.v7 as i64) >= ((0.0_f64).to_bits() as i64)) { 8 } else { 9 });
        }
        8 => {
            l.v8 = ((l.v7 as i64) as u64);
            return Some(9);
        }
        9 => {
            let _ = (l.v213, (l.a3.wrapping_add(8_i64)));
            l.v9 = (-1_i64 as u64);
            return Some(if ((l.v7 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 10 } else { 11 });
        }
        10 => {
            l.v9 = ((l.v8 as i64) as u64);
            return Some(11);
        }
        11 => {
            return Some(if (0_i64 != 0_i64) { 12 } else { 16 });
        }
        12 => {
            l.v217 = 0_i64;
            l.memptr = l.v217;
            let _ = sub_225270(&[0_i64, 1_i64, l.memptr, 0_i64, 0_i64]);
            l.v10 = (-9223372036854775808_i64 as u64);
            return Some(if ((l.v9 as i64) >= 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(34);
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(20);
        }
        16 => {
            l.v10 = (-9223372036854775808_i64 as u64);
            return Some(if ((l.v9 as i64) >= 0_i64) { 17 } else { 19 });
        }
        17 => {
            return Some(34);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(20);
        }
        20 => {
            l.v10 = (-9223372036854775808_i64 as u64);
            return Some(if ((0_i64.wrapping_add(((736_i64.wrapping_mul((l.v9 as i64))).wrapping_add(712_i64)))) == 1_i64) { 21 } else { 33 });
        }
        21 => {
            let _ = sub_b70a60(&[l.memptr, 0_i64, 12_i64]);
            l.v11 = l.memptr;
            l.v12 = 0_i64;
            return Some(if (l.memptr != -1_i64) { 22 } else { 23 });
        }
        22 => {
            l.v12 = l.v224;
            return Some(23);
        }
        23 => {
            l.v13 = (0_i64.wrapping_add(1_i64));
            return Some(if (l.memptr != -1_i64) { 24 } else { 25 });
        }
        24 => {
            l.v13 = l.v223;
            return Some(25);
        }
        25 => {
            l.v14 = (sub_b7f660(&[l.v13, l.v12]) as f64);
            l.v15 = ((l.v14 as i64) as f64);
            l.v16 = (((l.v14 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64);
            return Some(if (((((l.v14 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) || (({ let _ = ({ l.v98 = ((l.v14 as i64) as f64); (l.v98 as i64) }); ({ let _ = ({ l.v197 = ((l.v14 as i64) as f64); (l.v197 as i64) }); ({ let _ = ({ l.v99 = (sub_1fa2550(&[]) as f64); (l.v99 as i64) }); ({ let _ = ({ l.v15 = ((l.v98 as i64) as f64); (l.v15 as i64) }); ((l.v99 as i64) != (l.v197 as i64)) }) }) }) }) || (fabs(&[(l.v197 as i64)]) > ((9.007199254740991e15_f64).to_bits() as i64)))) { 26 } else { 27 });
        }
        26 => {
            l.v10 = (-9223372036854775804_i64 as u64);
            return Some(30);
        }
        27 => {
            l.v100 = (9223372036854775807_i64 as u64);
            return Some(if ((l.v197 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 28 } else { 29 });
        }
        28 => {
            l.v100 = ((l.v197 as i64) as u64);
            return Some(29);
        }
        29 => {
            l.v16 = (l.v100 as i64);
            let _ = ((l.v15 as i64), ((l.v100 as i64).wrapping_shr((63_i64 as u32))));
            l.v10 = (-9223372036854775806_i64 as u64);
            return Some(30);
        }
        30 => {
            l.v200 = l.v16;
            l.v216 = ((l.v15 as i64) as f64);
            return Some(if (l.v11 > 0_i64) { 31 } else { 32 });
        }
        31 => {
            let _ = free(&[l.v13]);
            return Some(32);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v101 = malloc(&[160_i64]);
            return Some(if (l.v101 == 0_i64) { 35 } else { 36 });
        }
        35 => {
            let _ = sub_16c986(&[8_i64, 160_i64]);
            return Some(36);
        }
        36 => {
            l.v4 = (l.v101 as u64);
            l.v102 = malloc(&[1_i64]);
            return Some(if (l.v102 == 0_i64) { 37 } else { 39 });
        }
        37 => {
            return Some(55);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v103 = l.v102;
            l.v208 = ((l.v10 as i64) as u64);
            l.v198 = ((l.v6 as i64) as u64);
            let _ = (l.v102, 99_i64);
            l.v104 = ((_mm_load_si128(&[l.v213]).wrapping_add(0_i64)) as u64);
            return Some(if (((((l.v104 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) || ((sub_1fa2550(&[]) != l.v213) || (fabs(&[l.v213]) > ((9.007199254740991e15_f64).to_bits() as i64)))) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part1(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_82a3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b47780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b48350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b48550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v105 = (-9223372036854775804_i64 as u64);
            return Some(44);
        }
        41 => {
            l.v106 = (9223372036854775807_i64 as u64);
            return Some(if (l.v213 <= ((9.223372036854775e18_f64).to_bits() as i64)) { 42 } else { 43 });
        }
        42 => {
            l.v106 = (l.v213 as u64);
            return Some(43);
        }
        43 => {
            l.v6 = ((l.v106 as i64) as u64);
            l.v104 = (((l.v106 as i64).wrapping_shr((63_i64 as u32))) as u64);
            l.v105 = (-9223372036854775806_i64 as u64);
            return Some(44);
        }
        44 => {
            l.v107 = malloc(&[1_i64]);
            return Some(if (l.v107 == 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(55);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = (l.v107, 115_i64);
            let _ = ((l.v4 as i64), -1_i64);
            let _ = (((l.v4 as i64).wrapping_add(8_i64)), 1_i64);
            let _ = (((l.v4 as i64).wrapping_add(16_i64)), l.v103);
            let _ = (((l.v4 as i64).wrapping_add(24_i64)), 1_i64);
            let _ = (((l.v4 as i64).wrapping_add(40_i64)), (l.v105 as i64));
            let _ = (((l.v4 as i64).wrapping_add(48_i64)), (l.v104 as i64));
            let _ = (((l.v4 as i64).wrapping_add(56_i64)), (l.v6 as i64));
            let _ = (((l.v4 as i64).wrapping_add(80_i64)), -1_i64);
            let _ = (((l.v4 as i64).wrapping_add(88_i64)), 1_i64);
            let _ = (((l.v4 as i64).wrapping_add(96_i64)), l.v107);
            let _ = (((l.v4 as i64).wrapping_add(104_i64)), 1_i64);
            let _ = (((l.v4 as i64).wrapping_add(120_i64)), (l.v208 as i64));
            let _ = (((l.v4 as i64).wrapping_add(128_i64)), (l.v216 as i64));
            let _ = (((l.v4 as i64).wrapping_add(136_i64)), l.v200);
            l.v108 = malloc(&[80_i64]);
            return Some(if (l.v108 == 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = sub_16c986(&[8_i64, 80_i64]);
            return Some(49);
        }
        49 => {
            l.v109 = l.v108;
            l.v110 = malloc(&[1_i64]);
            return Some(if (l.v110 != 0_i64) { 50 } else { 54 });
        }
        50 => {
            let _ = (l.v110, 99_i64);
            let _ = (l.v109, -1_i64);
            let _ = ((l.v109.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v109.wrapping_add(2_i64)), l.v110);
            let _ = ((l.v109.wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v109.wrapping_add(5_i64)), -9223372036854775800_i64);
            let _ = ((l.v109.wrapping_add(6_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v109.wrapping_add(7_i64)), (l.v4 as i64));
            let _ = ((l.v109.wrapping_add(8_i64)), (0_i64.wrapping_add(2_i64)));
            l.v111 = malloc(&[2_i64]);
            return Some(if (l.v111 != 0_i64) { 51 } else { 53 });
        }
        51 => {
            let _ = (l.v111, 25699_i64);
            l.v226 = (0_i64.wrapping_add(2_i64));
            l.v227 = l.v111;
            l.v228 = 2_i64;
            l.v223 = (0_i64.wrapping_add(2_i64));
            l.v224 = l.v109;
            let _ = (0_i64, (0_i64.wrapping_add(2_i64)));
            l.memptr = (0_i64.wrapping_add(2_i64));
            let _ = sub_b47780(&[((l.v198 as i64).wrapping_add(84064_i64)), l.memptr]);
            return None;
        }
        52 => {
            return Some(53);
        }
        53 => {
            return Some(58);
        }
        54 => {
            return Some(55);
        }
        55 => {
            let _ = sub_16c973(&[1_i64, 1_i64]);
            return Some(56);
        }
        56 => {
            let _ = sub_16c973(&[1_i64, 5_i64]);
            return Some(57);
        }
        57 => {
            let _ = sub_16c973(&[4_i64, 104_i64]);
            return Some(58);
        }
        58 => {
            let _ = sub_16c973(&[1_i64, 2_i64]);
            return Some(343);
        }
        59 => {
            return Some(60);
        }
        60 => {
            let _ = sub_82a3c0(&[(l.a1 as i64)]);
            return None;
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v42 = (l.a3.wrapping_add(16_i64));
            return Some(if ((((l.v6 as i64).wrapping_add(84480_i64)) == 1_i64) && ((((l.v6 as i64).wrapping_add(56144_i64)) == -1_i64) && ((((l.v6 as i64).wrapping_add(57434_i64)) == 0_i64) && ((((l.v6 as i64).wrapping_add(57435_i64)) == 0_i64) && (((l.v6 as i64).wrapping_add(23824_i64)) == 255_i64))))) { 63 } else { 64 });
        }
        63 => {
            let _ = (0_i64, (l.a3.wrapping_add(24_i64)));
            l.v223 = (l.a3.wrapping_add(8_i64));
            l.v224 = l.v42;
            let _ = (0_i64, 0_i64);
            l.memptr = -9223372036854775798_i64;
            let _ = sub_b48550(&[((l.v6 as i64).wrapping_add(84064_i64)), l.memptr]);
            return Some(67);
        }
        64 => {
            return Some(if ((l.a3.wrapping_add(8_i64)) != 0_i64) { 65 } else { 66 });
        }
        65 => {
            let _ = free(&[l.v42]);
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return None;
        }
        68 => {
            return Some(69);
        }
        69 => {
            let _ = (l.v221, (l.a3.wrapping_add(8_i64)));
            return Some(if (0_i64 > 1_i64) { 70 } else { 75 });
        }
        70 => {
            l.v217 = l.v221;
            l.ptr = 0_i64;
            l.v228 = 2_i64;
            l.v229 = 0_i64;
            l.v230 = 18_i64;
            l.v232 = 0_i64;
            l.v233 = l.v217;
            l.memptr = 0_i64;
            l.v223 = 0_i64;
            l.v224 = 0_i64;
            let _ = (0_i64, 0_i64);
            l.v226 = 0_i64;
            l.v227 = 30_i64;
            l.v231 = 3891240370177_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = (0_i64, 0_i64);
            return Some(72);
        }
        72 => {
            l.v41 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 73 } else { 74 });
        }
        73 => {
            l.v41 = 0_i64;
            return Some(74);
        }
        74 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v41, l.memptr]); 0_i64 });
            return Some(75);
        }
        75 => {
            return None;
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(if (((l.a1 as i64).wrapping_add(84480_i64)) != 0_i64) { 78 } else { 79 });
        }
        78 => {
            l.v30 = (0_i64.wrapping_add((l.a1 as i64)));
            l.v233 = (((((l.v233 as i64) >> 32) << 32) | ((sub_b48350(&[((l.a1 as i64).wrapping_add(84384_i64))]) as u32) as i64)));
            l.v223 = -9223372036854775796_i64;
            l.memptr = (0_i64.wrapping_add(2_i64));
            let _ = sub_b47780(&[l.v30, l.memptr]);
            return Some(79);
        }
        79 => {
            return None;
        }
        _ => None,
    }
}

// split-helper 3/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part2(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afdcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = (((l.a1 as i64).wrapping_add(57408_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(19728_i64)), 1_i64);
            let _ = (((l.a1 as i64).wrapping_add(19561_i64)), 0_i64);
            return Some(if ((((l.a1 as i64).wrapping_add(12073_i64)) == 0_i64) && ((((l.a1 as i64).wrapping_add(12075_i64)) == 0_i64) && (((l.a1 as i64).wrapping_add(52517_i64)) != 0_i64))) { 82 } else { 84 });
        }
        82 => {
            let _ = sub_afdcf0(&[((l.a1 as i64).wrapping_add(43712_i64)), 1_i64]);
            return None;
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v68 = (((l.a1 as i64).wrapping_add(84480_i64)) as i8);
            let _ = (((l.a1 as i64).wrapping_add(50992_i64)), (l.v68 as i64));
            return Some(if (((l.a1 as i64).wrapping_add(52514_i64)) != 0_i64) { 85 } else { 86 });
        }
        85 => {
            let _ = (((l.a1 as i64).wrapping_add(52514_i64)), 0_i64);
            return Some(86);
        }
        86 => {
            let _ = (((l.a1 as i64).wrapping_add(52514_i64)), 1_i64);
            return Some(if (((l.v68 as i64) == 0_i64) && (((l.a1 as i64).wrapping_add(50993_i64)) == 0_i64)) { 87 } else { 89 });
        }
        87 => {
            return None;
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v69 = ((l.a1 as i64).wrapping_add(50960_i64));
            return Some(if (l.v69 == ((l.a1 as i64).wrapping_add(50944_i64))) { 90 } else { 94 });
        }
        90 => {
            let _ = sub_21d450(&[((l.a1 as i64).wrapping_add(50944_i64))]);
            l.v70 = ((l.v6 as i64).wrapping_add(50952_i64));
            l.v71 = (l.v69.wrapping_add(1_i64));
            l.v128 = ((if (((l.v6 as i64).wrapping_add(52514_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            let _ = ((l.v70.wrapping_add((32_i64.wrapping_mul(l.v69)))), 262_i64);
            let _ = (((l.v6 as i64).wrapping_add(50960_i64)), (l.v69.wrapping_add(1_i64)));
            return Some(if ((l.v128 as i64) != 0_i64) { 91 } else { 93 });
        }
        91 => {
            return None;
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(95);
        }
        94 => {
            l.v70 = ((l.a1 as i64).wrapping_add(50952_i64));
            let _ = ((l.v70.wrapping_add((32_i64.wrapping_mul(l.v69)))), 262_i64);
            l.v71 = (l.v69.wrapping_add(1_i64));
            let _ = (((l.a1 as i64).wrapping_add(50960_i64)), (l.v69.wrapping_add(1_i64)));
            return Some(95);
        }
        95 => {
            return Some(if (l.v71 == ((l.v6 as i64).wrapping_add(50944_i64))) { 96 } else { 97 });
        }
        96 => {
            let _ = sub_21d450(&[((l.v6 as i64).wrapping_add(50944_i64))]);
            l.v70 = ((l.v6 as i64).wrapping_add(50952_i64));
            return Some(97);
        }
        97 => {
            let _ = ((l.v70.wrapping_add((32_i64.wrapping_mul(l.v71)))), 7_i64);
            let _ = (((l.v6 as i64).wrapping_add(50960_i64)), (l.v69.wrapping_add(2_i64)));
            return None;
        }
        98 => {
            return Some(99);
        }
        99 => {
            l.v236 = (l.a3.wrapping_add(8_i64));
            l.v44 = (l.a3.wrapping_add(16_i64));
            return Some(if ((_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[((l.v6 as i64).wrapping_add(48_i64))]), 0_i64])]) == 65535_i64) || (((l.a3.wrapping_add(8_i64)) != 5_i64) || (l.v44 == 0_i64))) { 100 } else { 102 });
        }
        100 => {
            return Some(282);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v194 = ((l.v6 as i64) as u64);
            l.v216 = ((l.a3.wrapping_add(24_i64)) as f64);
            l.v201 = ((l.v216 as i64) as f64);
            let _ = ((l.v213.wrapping_add(0_i64)), l.v44);
            return Some(103);
        }
        103 => {
            return Some(if (2_i64 != 0_i64) { 104 } else { 142 });
        }
        104 => {
            l.v45 = (l.v44.wrapping_add(180_i64));
            l.v205 = l.v44;
            l.v214 = (l.v44.wrapping_add(313_i64));
            l.v46 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v214))));
            l.v47 = -1_i64;
            return Some(105);
        }
        105 => {
            return Some(if (l.v46 == 0_i64) { 106 } else { 108 });
        }
        106 => {
            l.v47 = l.v214;
            return Some(137);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v48 = (l.v45.wrapping_add(12_i64));
            l.v49 = ((l.v45.wrapping_add(2_i64)) as u64);
            l.v50 = (((l.v49 as i64).wrapping_sub(12_i64)) as u64);
            return Some(if ((l.v49 as i64) >= 12_i64) { 109 } else { 110 });
        }
        109 => {
            l.v49 = (12_i64 as u64);
            return Some(110);
        }
        110 => {
            l.v51 = ((l.v50 as i64).wrapping_neg());
            l.v52 = (memcmp(&[0_i64, (l.v45.wrapping_add(1_i64)), (l.v49 as i64)]) as i32);
            return Some(if ((l.v52 as i64) != 0_i64) { 111 } else { 112 });
        }
        111 => {
            l.v51 = (l.v52 as i64);
            return Some(112);
        }
        112 => {
            l.v53 = (((if (l.v51 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v51 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v47 = (l.v47 as i64).wrapping_add(1_i64) as i64;
            l.v46 = (l.v46 as i64).wrapping_sub(24_i64);
            l.v45 = l.v48;
            return Some(if ((l.v53 as i64) == 1_i64) { 105 } else { 113 });
        }
        113 => {
            return Some(if ((l.v53 as i64) == 0_i64) { 114 } else { 136 });
        }
        114 => {
            l.v73 = (16_i64.wrapping_mul(l.v47));
            l.v74 = (l.v205.wrapping_add(l.v73));
            return Some(match (((l.v205.wrapping_add(l.v73)) as u8) as i64) {
                0_i64 => 116, /* unrecovered variant at 0x88d590 */
                1_i64 => 118, /* unrecovered variant at 0x88d590 */
                2_i64 => 120, /* unrecovered variant at 0x88d590 */
                3_i64 => 128, /* unrecovered variant at 0x88d590 */
                _ => 130, /* unrecovered default arm at 0x88d590 */
            });
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(143);
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v75 = ((l.v74.wrapping_add(1_i64)) as i8);
            return Some(131);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part3(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v94 = (l.v74.wrapping_add(1_i64));
            return Some(if (l.v94 != 0_i64) { 121 } else { 125 });
        }
        121 => {
            return Some(if (l.v94 == 1_i64) { 122 } else { 123 });
        }
        122 => {
            l.v95 = ((l.v74.wrapping_add(2_i64)) as f64);
            return Some(124);
        }
        123 => {
            l.v95 = ((l.v74.wrapping_add(2_i64)) as f64);
            return Some(124);
        }
        124 => {
            return Some(126);
        }
        125 => {
            l.v112 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v74.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v95 = (((_mm_unpackhi_pd(&[(l.v112 as i64), (l.v112 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v112 as i64).wrapping_add(0_i64)))) as f64);
            return Some(126);
        }
        126 => {
            l.v96 = ((l.v194 as i64) as u64);
            l.v75 = ((if ((l.v95 as i64) != ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) as i8);
            return Some(132);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v75 = ((if ((l.v74.wrapping_add(3_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as i8);
            return Some(131);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v75 = (1_i64 as i8);
            return Some(131);
        }
        131 => {
            l.v96 = ((l.v194 as i64) as u64);
            return Some(132);
        }
        132 => {
            let _ = (((l.v96 as i64).wrapping_add(9771_i64)), (l.v75 as i64));
            return Some(134);
        }
        133 => {
            return Some(134);
        }
        134 => {
            return Some(142);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(137);
        }
        137 => {
            return Some(if ((l.v201 as i64) != ((0.0_f64).to_bits() as i64)) { 138 } else { 140 });
        }
        138 => {
            let _ = (((l.v201 as i64).wrapping_neg()).wrapping_neg());
            l.v44 = (l.v205.wrapping_add(((4_i64.wrapping_mul(l.v47)).wrapping_add(316_i64))));
            return Some(103);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(142);
        }
        141 => {
            return Some(103);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v202 = ((l.v216 as i64) as f64);
            l.v113 = (l.v213.wrapping_add(0_i64));
            return Some(144);
        }
        144 => {
            l.v114 = (l.v113.wrapping_add(360_i64));
            l.v209 = l.v113;
            l.v214 = (l.v113.wrapping_add(313_i64));
            l.v115 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v214))));
            l.v116 = -1_i64;
            return Some(145);
        }
        145 => {
            return Some(if (l.v115 == 0_i64) { 146 } else { 152 });
        }
        146 => {
            l.v116 = l.v214;
            return Some(147);
        }
        147 => {
            return Some(if ((l.v202 as i64) == ((0.0_f64).to_bits() as i64)) { 148 } else { 150 });
        }
        148 => {
            return Some(180);
        }
        149 => {
            return Some(150);
        }
        150 => {
            let _ = (((l.v202 as i64).wrapping_neg()).wrapping_neg());
            l.v113 = (l.v209.wrapping_add(((8_i64.wrapping_mul(l.v116)).wrapping_add(632_i64))));
            return Some(144);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v117 = (l.v114.wrapping_add(24_i64));
            l.v118 = ((l.v114.wrapping_add(2_i64)) as u64);
            l.v119 = (((l.v118 as i64).wrapping_sub(14_i64)) as u64);
            return Some(if ((l.v118 as i64) >= 14_i64) { 153 } else { 154 });
        }
        153 => {
            l.v118 = (14_i64 as u64);
            return Some(154);
        }
        154 => {
            l.v120 = ((l.v119 as i64).wrapping_neg());
            l.v121 = (memcmp(&[0_i64, (l.v114.wrapping_add(1_i64)), (l.v118 as i64)]) as i32);
            return Some(if ((l.v121 as i64) != 0_i64) { 155 } else { 156 });
        }
        155 => {
            l.v120 = (l.v121 as i64);
            return Some(156);
        }
        156 => {
            l.v122 = (((if (l.v120 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v120 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v116 = (l.v116 as i64).wrapping_add(1_i64) as i64;
            l.v115 = (l.v115 as i64).wrapping_sub(24_i64);
            l.v114 = l.v117;
            return Some(if ((l.v122 as i64) == 1_i64) { 145 } else { 157 });
        }
        157 => {
            return Some(if ((l.v122 as i64) != 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(147);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part4(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v123 = (32_i64.wrapping_mul(l.v116));
            l.v124 = (l.v209.wrapping_add(l.v123));
            return Some(match (l.v209.wrapping_add(l.v123)) {
                0_i64 => 162, /* unrecovered variant at 0x88d590 */
                1_i64 => 164, /* unrecovered variant at 0x88d590 */
                2_i64 => 166, /* unrecovered variant at 0x88d590 */
                3_i64 => 174, /* unrecovered variant at 0x88d590 */
                _ => 177, /* unrecovered default arm at 0x88d590 */
            });
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(180);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v125 = ((l.v124.wrapping_add(1_i64)) as i8);
            return Some(179);
        }
        165 => {
            return Some(166);
        }
        166 => {
            l.v126 = (l.v124.wrapping_add(1_i64));
            return Some(if (l.v126 != 0_i64) { 167 } else { 171 });
        }
        167 => {
            return Some(if (l.v126 == 1_i64) { 168 } else { 169 });
        }
        168 => {
            l.v127 = ((l.v124.wrapping_add(2_i64)) as f64);
            return Some(170);
        }
        169 => {
            l.v127 = ((l.v124.wrapping_add(2_i64)) as f64);
            return Some(170);
        }
        170 => {
            return Some(172);
        }
        171 => {
            l.v129 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v124.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v127 = (((_mm_unpackhi_pd(&[(l.v129 as i64), (l.v129 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v129 as i64).wrapping_add(0_i64)))) as f64);
            return Some(172);
        }
        172 => {
            l.v128 = ((if ((l.v127 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(175);
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v128 = ((if ((l.v124.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(175);
        }
        175 => {
            l.v125 = ((if (l.v128 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(179);
        }
        176 => {
            return Some(177);
        }
        177 => {
            l.v125 = (1_i64 as i8);
            return Some(179);
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = (((l.v194 as i64).wrapping_add(9770_i64)), (l.v125 as i64));
            return Some(180);
        }
        180 => {
            l.v203 = ((l.v216 as i64) as f64);
            l.v130 = (l.v213.wrapping_add(0_i64));
            return Some(181);
        }
        181 => {
            l.v131 = (l.v130.wrapping_add(360_i64));
            l.v210 = l.v130;
            l.v214 = (l.v130.wrapping_add(313_i64));
            l.v132 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v214))));
            l.v133 = -1_i64;
            return Some(182);
        }
        182 => {
            return Some(if (l.v132 == 0_i64) { 183 } else { 189 });
        }
        183 => {
            l.v133 = l.v214;
            return Some(184);
        }
        184 => {
            return Some(if ((l.v203 as i64) == ((0.0_f64).to_bits() as i64)) { 185 } else { 187 });
        }
        185 => {
            return Some(217);
        }
        186 => {
            return Some(187);
        }
        187 => {
            let _ = (((l.v203 as i64).wrapping_neg()).wrapping_neg());
            l.v130 = (l.v210.wrapping_add(((8_i64.wrapping_mul(l.v133)).wrapping_add(632_i64))));
            return Some(181);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.v134 = (l.v131.wrapping_add(24_i64));
            l.v135 = ((l.v131.wrapping_add(2_i64)) as u64);
            l.v136 = (((l.v135 as i64).wrapping_sub(13_i64)) as u64);
            return Some(if ((l.v135 as i64) >= 13_i64) { 190 } else { 191 });
        }
        190 => {
            l.v135 = (13_i64 as u64);
            return Some(191);
        }
        191 => {
            l.v137 = ((l.v136 as i64).wrapping_neg());
            l.v138 = (memcmp(&[0_i64, (l.v131.wrapping_add(1_i64)), (l.v135 as i64)]) as i32);
            return Some(if ((l.v138 as i64) != 0_i64) { 192 } else { 193 });
        }
        192 => {
            l.v137 = (l.v138 as i64);
            return Some(193);
        }
        193 => {
            l.v139 = (((if (l.v137 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v137 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v133 = (l.v133 as i64).wrapping_add(1_i64) as i64;
            l.v132 = (l.v132 as i64).wrapping_sub(24_i64);
            l.v131 = l.v134;
            return Some(if ((l.v139 as i64) == 1_i64) { 182 } else { 194 });
        }
        194 => {
            return Some(if ((l.v139 as i64) != 0_i64) { 195 } else { 197 });
        }
        195 => {
            return Some(184);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v140 = (32_i64.wrapping_mul(l.v133));
            l.v141 = (l.v210.wrapping_add(l.v140));
            return Some(match (l.v210.wrapping_add(l.v140)) {
                0_i64 => 199, /* unrecovered variant at 0x88d590 */
                1_i64 => 201, /* unrecovered variant at 0x88d590 */
                2_i64 => 203, /* unrecovered variant at 0x88d590 */
                3_i64 => 211, /* unrecovered variant at 0x88d590 */
                _ => 214, /* unrecovered default arm at 0x88d590 */
            });
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(217);
        }
        _ => None,
    }
}

// split-helper 6/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part5(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v142 = ((l.v141.wrapping_add(1_i64)) as i8);
            return Some(216);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v143 = (l.v141.wrapping_add(1_i64));
            return Some(if (l.v143 != 0_i64) { 204 } else { 208 });
        }
        204 => {
            return Some(if (l.v143 == 1_i64) { 205 } else { 206 });
        }
        205 => {
            l.v144 = ((l.v141.wrapping_add(2_i64)) as f64);
            return Some(207);
        }
        206 => {
            l.v144 = ((l.v141.wrapping_add(2_i64)) as f64);
            return Some(207);
        }
        207 => {
            return Some(209);
        }
        208 => {
            l.v146 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v141.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v144 = (((_mm_unpackhi_pd(&[(l.v146 as i64), (l.v146 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v146 as i64).wrapping_add(0_i64)))) as f64);
            return Some(209);
        }
        209 => {
            l.v145 = ((if ((l.v144 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(212);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v145 = ((if ((l.v141.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(212);
        }
        212 => {
            l.v142 = ((if (l.v145 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(216);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v142 = (1_i64 as i8);
            return Some(216);
        }
        215 => {
            return Some(216);
        }
        216 => {
            let _ = (((l.v194 as i64).wrapping_add(9769_i64)), (l.v142 as i64));
            let _ = (((l.v194 as i64).wrapping_add(9774_i64)), (l.v142 as i64));
            return Some(217);
        }
        217 => {
            return Some(if ((l.v213.wrapping_add(0_i64)) != 0_i64) { 218 } else { 281 });
        }
        218 => {
            l.v204 = ((l.v216 as i64) as f64);
            l.v147 = (l.v213.wrapping_add(0_i64));
            return Some(219);
        }
        219 => {
            l.v148 = (l.v147.wrapping_add(360_i64));
            l.v211 = l.v147;
            l.v214 = (l.v147.wrapping_add(313_i64));
            l.v149 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v214))));
            l.v150 = -1_i64;
            return Some(220);
        }
        220 => {
            return Some(if (l.v149 == 0_i64) { 221 } else { 227 });
        }
        221 => {
            l.v150 = l.v214;
            return Some(222);
        }
        222 => {
            return Some(if ((l.v204 as i64) == ((0.0_f64).to_bits() as i64)) { 223 } else { 225 });
        }
        223 => {
            return Some(255);
        }
        224 => {
            return Some(225);
        }
        225 => {
            let _ = (((l.v204 as i64).wrapping_neg()).wrapping_neg());
            l.v147 = (l.v211.wrapping_add(((8_i64.wrapping_mul(l.v150)).wrapping_add(632_i64))));
            return Some(219);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v151 = (l.v148.wrapping_add(24_i64));
            l.v152 = ((l.v148.wrapping_add(2_i64)) as u64);
            l.v153 = (((l.v152 as i64).wrapping_sub(12_i64)) as u64);
            return Some(if ((l.v152 as i64) >= 12_i64) { 228 } else { 229 });
        }
        228 => {
            l.v152 = (12_i64 as u64);
            return Some(229);
        }
        229 => {
            l.v154 = ((l.v153 as i64).wrapping_neg());
            l.v155 = (memcmp(&[0_i64, (l.v148.wrapping_add(1_i64)), (l.v152 as i64)]) as i32);
            return Some(if ((l.v155 as i64) != 0_i64) { 230 } else { 231 });
        }
        230 => {
            l.v154 = (l.v155 as i64);
            return Some(231);
        }
        231 => {
            l.v156 = (((if (l.v154 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v154 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v150 = (l.v150 as i64).wrapping_add(1_i64) as i64;
            l.v149 = (l.v149 as i64).wrapping_sub(24_i64);
            l.v148 = l.v151;
            return Some(if ((l.v156 as i64) == 1_i64) { 220 } else { 232 });
        }
        232 => {
            return Some(if ((l.v156 as i64) != 0_i64) { 233 } else { 235 });
        }
        233 => {
            return Some(222);
        }
        234 => {
            return Some(235);
        }
        235 => {
            l.v157 = (32_i64.wrapping_mul(l.v150));
            l.v158 = (l.v211.wrapping_add(l.v157));
            return Some(match (l.v211.wrapping_add(l.v157)) {
                0_i64 => 237, /* unrecovered variant at 0x88d590 */
                1_i64 => 239, /* unrecovered variant at 0x88d590 */
                2_i64 => 241, /* unrecovered variant at 0x88d590 */
                3_i64 => 249, /* unrecovered variant at 0x88d590 */
                _ => 252, /* unrecovered default arm at 0x88d590 */
            });
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(255);
        }
        238 => {
            return Some(239);
        }
        239 => {
            l.v159 = ((l.v158.wrapping_add(1_i64)) as i8);
            return Some(254);
        }
        _ => None,
    }
}

// split-helper 7/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part6(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            l.v160 = (l.v158.wrapping_add(1_i64));
            return Some(if (l.v160 != 0_i64) { 242 } else { 246 });
        }
        242 => {
            return Some(if (l.v160 == 1_i64) { 243 } else { 244 });
        }
        243 => {
            l.v161 = ((l.v158.wrapping_add(2_i64)) as f64);
            return Some(245);
        }
        244 => {
            l.v161 = ((l.v158.wrapping_add(2_i64)) as f64);
            return Some(245);
        }
        245 => {
            return Some(247);
        }
        246 => {
            l.v170 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v158.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v161 = (((_mm_unpackhi_pd(&[(l.v170 as i64), (l.v170 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v170 as i64).wrapping_add(0_i64)))) as f64);
            return Some(247);
        }
        247 => {
            l.v162 = ((if ((l.v161 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(250);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v162 = ((if ((l.v158.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(250);
        }
        250 => {
            l.v159 = ((if (l.v162 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) as i8);
            return Some(254);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v159 = (1_i64 as i8);
            return Some(254);
        }
        253 => {
            return Some(254);
        }
        254 => {
            let _ = (((l.v194 as i64).wrapping_add(9773_i64)), (l.v159 as i64));
            return Some(255);
        }
        255 => {
            l.v171 = (l.v213.wrapping_add(0_i64));
            return Some(256);
        }
        256 => {
            l.v172 = (l.v171.wrapping_add(180_i64));
            let _ = ((l.v213.wrapping_add(0_i64)), l.v171);
            l.v212 = (l.v171.wrapping_add(313_i64));
            l.v173 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v212))));
            l.v174 = -1_i64;
            return Some(257);
        }
        257 => {
            return Some(if (l.v173 == 0_i64) { 258 } else { 264 });
        }
        258 => {
            l.v174 = l.v212;
            return Some(259);
        }
        259 => {
            return Some(if (0_i64 == 0_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(282);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v171 = ((l.v213.wrapping_add(0_i64)).wrapping_add((l.v174.wrapping_add(79_i64))));
            return Some(256);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.v175 = (l.v172.wrapping_add(12_i64));
            l.v176 = ((l.v172.wrapping_add(2_i64)) as u64);
            l.v177 = (((l.v176 as i64).wrapping_sub(15_i64)) as u64);
            return Some(if ((l.v176 as i64) >= 15_i64) { 265 } else { 266 });
        }
        265 => {
            l.v176 = (15_i64 as u64);
            return Some(266);
        }
        266 => {
            l.v178 = ((l.v177 as i64).wrapping_neg());
            l.v179 = (memcmp(&[0_i64, (l.v172.wrapping_add(1_i64)), (l.v176 as i64)]) as i32);
            return Some(if ((l.v179 as i64) != 0_i64) { 267 } else { 268 });
        }
        267 => {
            l.v178 = (l.v179 as i64);
            return Some(268);
        }
        268 => {
            l.v180 = (((if (l.v178 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v178 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v174 = (l.v174 as i64).wrapping_add(1_i64) as i64;
            l.v173 = (l.v173 as i64).wrapping_sub(24_i64);
            l.v172 = l.v175;
            return Some(if ((l.v180 as i64) == 1_i64) { 257 } else { 269 });
        }
        269 => {
            return Some(if ((l.v180 as i64) != 0_i64) { 270 } else { 272 });
        }
        270 => {
            return Some(259);
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v182 = (32_i64.wrapping_mul(l.v174));
            return Some(if (((l.v213.wrapping_add(0_i64)).wrapping_add(l.v182)) == 2_i64) { 273 } else { 280 });
        }
        273 => {
            l.v183 = ((l.v213.wrapping_add(0_i64)).wrapping_add(l.v182));
            l.v184 = ((l.v213.wrapping_add(0_i64)).wrapping_add((l.v182.wrapping_add(8_i64))));
            return Some(if (l.v184 == 2_i64) { 274 } else { 275 });
        }
        274 => {
            l.v185 = ((l.v183.wrapping_add(2_i64)) as f64);
            return Some(279);
        }
        275 => {
            return Some(if (l.v184 == 1_i64) { 276 } else { 277 });
        }
        276 => {
            l.v185 = ((l.v183.wrapping_add(2_i64)) as f64);
            return Some(278);
        }
        277 => {
            l.v186 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v183.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v185 = (((_mm_unpackhi_pd(&[(l.v186 as i64), (l.v186 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v186 as i64).wrapping_add(0_i64)))) as f64);
            return Some(278);
        }
        278 => {
            return Some(279);
        }
        279 => {
            l.v187 = ((l.v185 as i64) as f32);
            let _ = (((l.v194 as i64).wrapping_add(6340_i64)), ((l.v187 as i64).wrapping_mul(((60.0_f64).to_bits() as i64))));
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part7(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_88f4c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8b6d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4fcc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(282);
        }
        282 => {
            let _ = sub_5946b0(&[l.v236]);
            return None;
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(if ((l.a2.wrapping_add(469_i64)) != 0_i64) { 285 } else { 287 });
        }
        285 => {
            return None;
        }
        286 => {
            return Some(287);
        }
        287 => {
            l.v195 = ((l.a3.wrapping_add(8_i64)) as f64);
            l.v234 = 0_i64;
            l.v235 = 10_i64;
            l.memptr = 0_i64;
            l.v223 = 0_i64;
            l.v224 = l.v234;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v217, 0_i64, l.memptr]);
            l.v54 = l.ptr;
            l.v55 = l.v217;
            let _ = sub_b70a60(&[l.v221, l.ptr, l.v219]);
            return Some(if (l.v55 != 0_i64) { 288 } else { 289 });
        }
        288 => {
            let _ = free(&[l.v54]);
            return Some(289);
        }
        289 => {
            return Some(if ((l.v221.wrapping_add(0_i64)) != -1_i64) { 290 } else { 294 });
        }
        290 => {
            return Some(if ((l.v221.wrapping_add(0_i64)) != 0_i64) { 291 } else { 292 });
        }
        291 => {
            let _ = free(&[(l.v221.wrapping_add(1_i64))]);
            return Some(292);
        }
        292 => {
            return None;
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(if ((l.v195 as i64) == ((0.0_f64).to_bits() as i64)) { 295 } else { 297 });
        }
        295 => {
            return None;
        }
        296 => {
            return Some(297);
        }
        297 => {
            l.v85 = sub_a4a440(&[((l.v6 as i64).wrapping_add(26120_i64)), 0_i64, 10_i64]);
            return Some(if (l.v85 == 0_i64) { 298 } else { 300 });
        }
        298 => {
            return None;
        }
        299 => {
            return Some(300);
        }
        300 => {
            l.v4 = (l.v85 as u64);
            let _ = ((l.v237.wrapping_add(1_i64)), (l.v195 as i64));
            let _ = ((((l.v237.wrapping_add(0_i64)) as u8) as i64), 8_i64);
            l.v86 = (((l.v6 as i64).wrapping_add(26208_i64)) as u64);
            return Some(if ((l.v4 as i64) >= (l.v86 as i64)) { 301 } else { 303 });
        }
        301 => {
            return Some(344);
        }
        302 => {
            return Some(303);
        }
        303 => {
            l.v87 = ((l.v6 as i64).wrapping_add(26200_i64));
            l.v88 = (32_i64.wrapping_mul((l.v4 as i64)));
            let _ = sub_8b6d20(&[(l.v87.wrapping_add(l.v88))]);
            l.v89 = (l.v237 as i128);
            let _ = ((l.v87.wrapping_add((l.v88.wrapping_add(16_i64)))), (l.v237.wrapping_add(2_i64)));
            let _ = ((l.v87.wrapping_add(l.v88)), (l.v89 as i64));
            let _ = sub_a4fcc0(&[((l.v6 as i64).wrapping_add(26096_i64)), 0_i64, 10_i64, l.v237]);
            l.v90 = malloc(&[10_i64]);
            return Some(if (l.v90 != 0_i64) { 304 } else { 307 });
        }
        304 => {
            let _ = qmemcpy(&[l.v90, ("updateRate".as_ptr() as i64), 10_i64]);
            l.v91 = ((l.v6 as i64).wrapping_add(26280_i64));
            return Some(if (l.v91 == ((l.v6 as i64).wrapping_add(26264_i64))) { 305 } else { 306 });
        }
        305 => {
            l.v189 = l.v90;
            let _ = sub_224400(&[((l.v6 as i64).wrapping_add(26264_i64))]);
            l.v90 = l.v189;
            return Some(306);
        }
        306 => {
            l.v92 = ((l.v6 as i64).wrapping_add(26272_i64));
            l.v93 = (3_i64.wrapping_mul(l.v91));
            let _ = ((l.v92.wrapping_add((8_i64.wrapping_mul(l.v93)))), 10_i64);
            let _ = ((l.v92.wrapping_add(((8_i64.wrapping_mul(l.v93)).wrapping_add(8_i64)))), l.v90);
            let _ = ((l.v92.wrapping_add(((8_i64.wrapping_mul(l.v93)).wrapping_add(16_i64)))), 10_i64);
            let _ = (((l.v6 as i64).wrapping_add(26280_i64)), (l.v91.wrapping_add(1_i64)));
            return Some(308);
        }
        307 => {
            l.v190 = (sub_16c973(&[1_i64, 10_i64]) as f64);
            let _ = sub_88f4c0(&[(l.v190 as i64)]);
            return Some(308);
        }
        308 => {
            return None;
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v57 = ((l.a3.wrapping_add(8_i64)) as i32);
            l.v206 = ((l.a3.wrapping_add(9_i64)) as i8);
            l.v58 = (l.a3.wrapping_add(16_i64));
            let _ = ((l.v213.wrapping_add(0_i64)), (l.a3.wrapping_add(24_i64)));
            l.v60 = (l.a3.wrapping_add(32_i64));
            l.v234 = 38460027_i64;
            l.v235 = 23_i64;
            l.memptr = 0_i64;
            l.v223 = 0_i64;
            l.v224 = l.v234;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v217, 0_i64, l.memptr]);
            l.v61 = l.ptr;
            l.v62 = l.v217;
            let _ = sub_b70a60(&[l.v221, l.ptr, l.v219]);
            return Some(if (l.v62 != 0_i64) { 311 } else { 312 });
        }
        311 => {
            let _ = free(&[l.v61]);
            return Some(312);
        }
        312 => {
            l.v63 = (l.a3.wrapping_add(8_i64));
            return Some(if ((l.v221.wrapping_add(0_i64)) == -1_i64) { 313 } else { 351 });
        }
        313 => {
            return Some(match (l.v57 as i64) {
                0_i64 => 315, /* unrecovered variant at 0x88d590 */
                1_i64 => 317, /* unrecovered variant at 0x88d590 */
                2_i64 => 322, /* unrecovered variant at 0x88d590 */
                3_i64 => 333, /* unrecovered variant at 0x88d590 */
                _ => 338, /* unrecovered default arm at 0x88d590 */
            });
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(350);
        }
        316 => {
            return Some(317);
        }
        317 => {
            return Some(if (((l.v206 as i64) & 1_i64) == 0_i64) { 318 } else { 320 });
        }
        318 => {
            return Some(350);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part8(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_224400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_799ec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_888b30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8b6d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a2f070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4fcc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(339);
        }
        321 => {
            return Some(322);
        }
        322 => {
            return Some(if (l.v58 != 0_i64) { 323 } else { 327 });
        }
        323 => {
            return Some(if (l.v58 == 1_i64) { 324 } else { 325 });
        }
        324 => {
            l.v97 = ((((l.v213.wrapping_add(0_i64)) as i32) as i64) as f64);
            return Some(326);
        }
        325 => {
            l.v97 = (l.v213 as f64);
            return Some(326);
        }
        326 => {
            return Some(328);
        }
        327 => {
            l.v163 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v213.wrapping_add(0_i64)), 0_i64]), 0_i64]) as i128);
            l.v97 = (((_mm_unpackhi_pd(&[(l.v163 as i64), (l.v163 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v163 as i64).wrapping_add(0_i64)))) as f64);
            return Some(328);
        }
        328 => {
            return Some(if ((l.v97 as i64) != ((0.0_f64).to_bits() as i64)) { 329 } else { 331 });
        }
        329 => {
            return Some(339);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(350);
        }
        332 => {
            return Some(333);
        }
        333 => {
            return Some(if (l.v60 == 0_i64) { 334 } else { 336 });
        }
        334 => {
            return Some(350);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(339);
        }
        337 => {
            return Some(338);
        }
        338 => {
            return Some(339);
        }
        339 => {
            l.v164 = (l.a3.wrapping_add(8_i64));
            let _ = sub_a2f070(&[l.v238]);
            l.v4 = (((l.a1 as i64).wrapping_add(26096_i64)) as u64);
            let _ = sub_799ec0(&[l.memptr, l.v238]);
            let _ = sub_a4a610(&[l.v217, ((l.a1 as i64).wrapping_add(26096_i64)), 38460027_i64, 23_i64, l.memptr, 0_i64, 1_i64, (l.v215 as i64), 0_i64]);
            l.v165 = (l.v217 as i8);
            let _ = sub_888b30(&[l.v217]);
            return Some(if ((l.v165 as i64) == -1_i64) { 340 } else { 341 });
        }
        340 => {
            let _ = sub_8b6d20(&[l.v238]);
            l.v63 = l.v164;
            return Some(348);
        }
        341 => {
            let _ = sub_a4fcc0(&[(l.v4 as i64), 38460027_i64, 23_i64, l.v238]);
            l.v166 = malloc(&[23_i64]);
            return Some(if (l.v166 == 0_i64) { 342 } else { 345 });
        }
        342 => {
            return Some(343);
        }
        343 => {
            let _ = sub_16c973(&[1_i64, 23_i64]);
            return Some(344);
        }
        344 => {
            let _ = sub_172658(&[(l.v4 as i64), (l.v86 as i64), 0_i64]);
            return Some(345);
        }
        345 => {
            let _ = (l.v166, 38460027_i64);
            let _ = ((l.v166.wrapping_add(15_i64)), 7306086874041379952_i64);
            l.v167 = ((l.a1 as i64).wrapping_add(26280_i64));
            l.v63 = l.v164;
            return Some(if (l.v167 == ((l.a1 as i64).wrapping_add(26264_i64))) { 346 } else { 347 });
        }
        346 => {
            l.v188 = l.v166;
            let _ = sub_224400(&[((l.a1 as i64).wrapping_add(26264_i64))]);
            l.v166 = l.v188;
            l.v63 = l.v164;
            return Some(347);
        }
        347 => {
            l.v168 = ((l.a1 as i64).wrapping_add(26272_i64));
            l.v169 = (3_i64.wrapping_mul(l.v167));
            let _ = ((l.v168.wrapping_add((8_i64.wrapping_mul(l.v169)))), 23_i64);
            let _ = ((l.v168.wrapping_add(((8_i64.wrapping_mul(l.v169)).wrapping_add(8_i64)))), l.v166);
            let _ = ((l.v168.wrapping_add(((8_i64.wrapping_mul(l.v169)).wrapping_add(16_i64)))), 23_i64);
            let _ = (((l.a1 as i64).wrapping_add(26280_i64)), (l.v167.wrapping_add(1_i64)));
            return Some(348);
        }
        348 => {
            return Some(350);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(354);
        }
        351 => {
            return Some(if ((l.v221.wrapping_add(0_i64)) != 0_i64) { 352 } else { 353 });
        }
        352 => {
            let _ = free(&[(l.v221.wrapping_add(1_i64))]);
            l.v63 = (l.a3.wrapping_add(8_i64));
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            let _ = sub_5946b0(&[l.v63]);
            return None;
        }
        355 => {
            return Some(356);
        }
        356 => {
            l.v56 = ((l.a3.wrapping_add(8_i64)) as i8);
            return Some(if ((l.v56 as i64) == 8_i64) { 357 } else { 358 });
        }
        357 => {
            let _ = (((l.a1 as i64).wrapping_add(54328_i64)), 1_i64);
            let _ = (((l.a1 as i64).wrapping_add(54336_i64)), ((l.a4 as i64).wrapping_add(((3000.0_f64).to_bits() as i64))));
            return Some(363);
        }
        358 => {
            let _ = ((((l.v221.wrapping_add(0_i64)) as u8) as i64), (l.a3.wrapping_add(8_i64)));
            return Some(if (((l.v56 as i64).wrapping_sub(3_i64)) <= 1_i64) { 359 } else { 360 });
        }
        359 => {
            let _ = (((l.a1 as i64).wrapping_add(57423_i64)), 1_i64);
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part9(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let COERCE_CONST_CHAR_ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_115c290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6198a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_82a3c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a54710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68290 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f2240a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(if (0_i64 >= 3_i64) { 361 } else { 362 });
        }
        361 => {
            l.v217 = l.v221;
            l.ptr = 0_i64;
            l.memptr = 0_i64;
            l.v223 = 0_i64;
            l.v224 = 0_i64;
            let _ = (0_i64, 0_i64);
            l.v226 = 0_i64;
            let _ = sub_600450(&[0_i64, l.v217, 3_i64, l.memptr]);
            return Some(362);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return None;
        }
        364 => {
            return Some(365);
        }
        365 => {
            let _ = ((l.v221.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v221.wrapping_add(1_i64)), 0_i64);
            return Some(if (0_i64 >= 3_i64) { 366 } else { 371 });
        }
        366 => {
            l.v192 = ((l.a4 as i64) as f64);
            l.v234 = COERCE_CONST_CHAR_(&[sub_b68290(&[])]);
            l.v217 = l.v221;
            l.ptr = 0_i64;
            l.v219 = l.v234;
            let _ = (0_i64, 0_i64);
            l.v228 = 3_i64;
            l.v229 = 0_i64;
            l.v230 = 17_i64;
            l.v232 = 0_i64;
            l.v233 = l.v217;
            l.memptr = 0_i64;
            l.v223 = 0_i64;
            l.v224 = (0_i64.wrapping_add(1_i64));
            let _ = (0_i64, 0_i64);
            l.v226 = 33693927_i64;
            l.v227 = 30_i64;
            l.v231 = 523986010113_i64;
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 367 } else { 368 });
        }
        367 => {
            let _ = (0_i64, 0_i64);
            return Some(368);
        }
        368 => {
            l.v29 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 369 } else { 370 });
        }
        369 => {
            l.v29 = 0_i64;
            return Some(370);
        }
        370 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v29, l.memptr]); 0_i64 });
            l.a4 = ((l.v192 as i64) as f64);
            return Some(371);
        }
        371 => {
            return Some(if (((l.v6 as i64).wrapping_add(57410_i64)) != 0_i64) { 372 } else { 374 });
        }
        372 => {
            return None;
        }
        373 => {
            return Some(374);
        }
        374 => {
            let _ = (((l.v6 as i64).wrapping_add(57410_i64)), 1_i64);
            let _ = (((l.v6 as i64).wrapping_add(57224_i64)), (l.a4 as i64));
            return Some(if (((l.v6 as i64).wrapping_add(12076_i64)) != 0_i64) { 375 } else { 377 });
        }
        375 => {
            let _ = sub_6198a0(&[(l.v6 as i64)]);
            return None;
        }
        376 => {
            return Some(377);
        }
        377 => {
            return Some(if (((l.v6 as i64).wrapping_add(12073_i64)) == 0_i64) { 378 } else { 380 });
        }
        378 => {
            return None;
        }
        379 => {
            return Some(380);
        }
        380 => {
            return Some(if ((((l.v6 as i64).wrapping_add(11584_i64)) == -1_i64) || (((l.v6 as i64).wrapping_add(11600_i64)) == 0_i64)) { 381 } else { 383 });
        }
        381 => {
            return Some(386);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(if (sub_a54710(&[]) != 0_i64) { 384 } else { 388 });
        }
        384 => {
            return Some(if (((l.v6 as i64).wrapping_add(12073_i64)) != 0_i64) { 385 } else { 387 });
        }
        385 => {
            return Some(386);
        }
        386 => {
            l.memptr = -2_i64;
            let _ = sub_f2240a(&[((l.v6 as i64).wrapping_add(19888_i64)), l.memptr]);
            return Some(387);
        }
        387 => {
            return Some(389);
        }
        388 => {
            l.memptr = -2_i64;
            let _ = sub_82a3c0(&[(l.v6 as i64)]);
            return Some(389);
        }
        389 => {
            return None;
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v38 = malloc(&[104_i64]);
            return Some(if (l.v38 == 0_i64) { 392 } else { 394 });
        }
        392 => {
            return Some(57);
        }
        393 => {
            return Some(394);
        }
        394 => {
            l.v39 = l.v38;
            let _ = (l.v38, sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 20_i64]));
            let _ = ((l.v39.wrapping_add(1_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 22_i64]));
            let _ = ((l.v39.wrapping_add(2_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 27_i64]));
            let _ = ((l.v39.wrapping_add(3_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 34_i64]));
            let _ = ((l.v39.wrapping_add(4_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 24_i64]));
            let _ = ((l.v39.wrapping_add(5_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 30_i64]));
            let _ = ((l.v39.wrapping_add(6_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 24_i64]));
            let _ = ((l.v39.wrapping_add(7_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 30_i64]));
            let _ = ((l.v39.wrapping_add(8_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 40_i64]));
            let _ = ((l.v39.wrapping_add(9_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 27_i64]));
            let _ = ((l.v39.wrapping_add(10_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 29_i64]));
            let _ = ((l.v39.wrapping_add(11_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 32_i64]));
            let _ = ((l.v39.wrapping_add(12_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 38_i64]));
            let _ = ((l.v39.wrapping_add(13_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 37_i64]));
            let _ = ((l.v39.wrapping_add(14_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 29_i64]));
            let _ = ((l.v39.wrapping_add(15_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 25_i64]));
            let _ = ((l.v39.wrapping_add(16_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 20_i64]));
            let _ = ((l.v39.wrapping_add(17_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 21_i64]));
            let _ = ((l.v39.wrapping_add(18_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 19_i64]));
            let _ = ((l.v39.wrapping_add(19_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 13_i64]));
            let _ = ((l.v39.wrapping_add(20_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 15_i64]));
            let _ = ((l.v39.wrapping_add(21_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 22_i64]));
            let _ = ((l.v39.wrapping_add(22_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 24_i64]));
            let _ = ((l.v39.wrapping_add(23_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 18_i64]));
            let _ = ((l.v39.wrapping_add(24_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 27_i64]));
            let _ = ((l.v39.wrapping_add(25_i64)), sub_115c290(&[((l.v6 as i64).wrapping_add(12128_i64)), 0_i64, 27_i64]));
            return Some(if (((l.v6 as i64).wrapping_add(55376_i64)) != 0_i64) { 395 } else { 396 });
        }
        395 => {
            let _ = free(&[((l.v6 as i64).wrapping_add(55384_i64))]);
            return Some(396);
        }
        396 => {
            let _ = (((l.v6 as i64).wrapping_add(55376_i64)), 26_i64);
            let _ = (((l.v6 as i64).wrapping_add(55384_i64)), l.v39);
            let _ = (((l.v6 as i64).wrapping_add(55392_i64)), 26_i64);
            return None;
        }
        397 => {
            return Some(398);
        }
        398 => {
            l.v31 = (sub_b68380(&[(l.a1 as i64)]) as f64);
            return Some(if (0_i64 != 2_i64) { 399 } else { 400 });
        }
        399 => {
            l.v199 = ((l.v31 as i64) as f64);
            let _ = sub_1aa8c0(&[]);
            l.v31 = ((l.v199 as i64) as f64);
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part10(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e7af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            l.v32 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v32 == 0_i64) { 401 } else { 402 });
        }
        402 => {
            l.v33 = (__OFSUB__(&[0_i64, 1_i64]) != 0_i64);
            l.v193 = (((l.v31 as i64).wrapping_add(((2000.0_f64).to_bits() as i64))) as f64);
            return Some(if (0_i64 != 1_i64) { 403 } else { 423 });
        }
        403 => {
            l.v64 = 0_i64;
            l.v65 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v65 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v33 as i64)) | (if (l.v65 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 404 } else { 406 });
        }
        404 => {
            return Some(431);
        }
        405 => {
            return Some(406);
        }
        406 => {
            l.v66 = (l.v64.wrapping_add(66_i64));
            return Some(if (l.v66 != 0_i64) { 407 } else { 411 });
        }
        407 => {
            return Some(if (_InterlockedIncrement64(&[l.v66]) <= 0_i64) { 408 } else { 410 });
        }
        408 => {
            return Some(431);
        }
        409 => {
            return Some(410);
        }
        410 => {
            l.v67 = ((l.v64.wrapping_add(33_i64)) as i128);
            return Some(412);
        }
        411 => {
            l.v67 = (0_i64 as i128);
            return Some(412);
        }
        412 => {
            let _ = (l.v213, (l.v67 as i64));
            l.memptr = 0_i64;
            l.v81 = (posix_memalign(&[l.memptr, 128_i64, 256_i64]) as i32);
            l.v77 = 0_i64;
            l.v82 = l.memptr;
            return Some(if ((l.v81 as i64) == 0_i64) { 413 } else { 414 });
        }
        413 => {
            l.v77 = l.memptr;
            return Some(414);
        }
        414 => {
            return Some(if (l.v77 != 0_i64) { 415 } else { 421 });
        }
        415 => {
            let _ = (l.memptr, 204_i64);
            let _ = ((l.v82.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(4_i64)), l.v64);
            let _ = ((l.v82.wrapping_add(5_i64)), l.v32);
            let _ = ((l.v82.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(7_i64)), (l.v193 as i64));
            let _ = ((l.v82.wrapping_add(184_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(26_i64)), 0_i64);
            let _ = ((l.v82.wrapping_add(14_i64)), l.v213);
            l.v83 = sub_5e7af0(&[(l.v64.wrapping_add(39_i64)), l.v82]);
            l.memptr = l.v32;
            l.v84 = (l.v64.wrapping_add(64_i64));
            return Some(if (l.v84 != 0_i64) { 416 } else { 417 });
        }
        416 => {
            let _ = ({ let _ = (l.v84.wrapping_add((((((l.v64.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); l.memptr });
            return Some(417);
        }
        417 => {
            return Some(if (l.v83 != 0_i64) { 418 } else { 419 });
        }
        418 => {
            let _ = sub_19d4920(&[0_i64, l.v83]);
            return Some(419);
        }
        419 => {
            return Some(443);
        }
        420 => {
            return Some(421);
        }
        421 => {
            return Some(422);
        }
        422 => {
            let _ = sub_16c986(&[128_i64, 256_i64]);
            return Some(423);
        }
        423 => {
            l.v34 = 0_i64;
            l.v35 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v35 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v33 as i64)) | (if (l.v35 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 424 } else { 426 });
        }
        424 => {
            return Some(431);
        }
        425 => {
            return Some(426);
        }
        426 => {
            l.v36 = (l.v34.wrapping_add(98_i64));
            return Some(if (l.v36 != 0_i64) { 427 } else { 432 });
        }
        427 => {
            return Some(if (_InterlockedIncrement64(&[l.v36]) > 0_i64) { 428 } else { 430 });
        }
        428 => {
            l.v37 = ((l.v34.wrapping_add(49_i64)) as i128);
            return Some(433);
        }
        429 => {
            return Some(430);
        }
        430 => {
            return Some(431);
        }
        431 => {
            let _ = BUG(&[]);
            return Some(432);
        }
        432 => {
            l.v37 = (0_i64 as i128);
            return Some(433);
        }
        433 => {
            let _ = (l.v213, (l.v37 as i64));
            l.memptr = 0_i64;
            l.v76 = (posix_memalign(&[l.memptr, 128_i64, 256_i64]) as i32);
            l.v77 = 0_i64;
            l.v78 = l.memptr;
            return Some(if ((l.v76 as i64) == 0_i64) { 434 } else { 435 });
        }
        434 => {
            l.v77 = l.memptr;
            return Some(435);
        }
        435 => {
            return Some(if (l.v77 == 0_i64) { 436 } else { 438 });
        }
        436 => {
            return Some(422);
        }
        437 => {
            return Some(438);
        }
        438 => {
            let _ = (l.memptr, 204_i64);
            let _ = ((l.v78.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(4_i64)), l.v34);
            let _ = ((l.v78.wrapping_add(5_i64)), l.v32);
            let _ = ((l.v78.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(7_i64)), (l.v193 as i64));
            let _ = ((l.v78.wrapping_add(184_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(26_i64)), 0_i64);
            let _ = ((l.v78.wrapping_add(14_i64)), l.v213);
            l.v79 = sub_5e7af0(&[(l.v34.wrapping_add(62_i64)), l.v78]);
            l.memptr = l.v32;
            l.v80 = (l.v34.wrapping_add(96_i64));
            return Some(if (l.v80 != 0_i64) { 439 } else { 440 });
        }
        439 => {
            let _ = ({ let _ = (l.v80.wrapping_add((((((l.v34.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); l.memptr });
            return Some(440);
        }
        _ => None,
    }
}

// split-helper 12/12 | addr=0x88d590 | source=crates/kr-app/src/play/flow.rs:880 | blocks=440..464
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_88d590_part11(l: &mut Locals88D590, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fabs = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_19d2530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa2550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a33cc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b47780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(if (l.v79 != 0_i64) { 441 } else { 442 });
        }
        441 => {
            let _ = sub_19d2530(&[(l.v34.wrapping_add(16_i64)), l.v79, 0_i64]);
            return Some(442);
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v77, 132_i64, 204_i64]) != 204_i64) { 444 } else { 445 });
        }
        444 => {
            let _ = l.v77;
            return Some(445);
        }
        445 => {
            return None;
        }
        446 => {
            return Some(447);
        }
        447 => {
            l.v4 = ((l.a1 as i64) as u64);
            l.v191 = (l.a3.wrapping_add(8_i64));
            l.v17 = (l.a3.wrapping_add(16_i64));
            l.v18 = (l.a3.wrapping_add(24_i64));
            l.v19 = malloc(&[5_i64]);
            return Some(if (l.v19 == 0_i64) { 448 } else { 450 });
        }
        448 => {
            return Some(56);
        }
        449 => {
            return Some(450);
        }
        450 => {
            l.v20 = l.v19;
            let _ = ((l.v19.wrapping_add(4_i64)), 109_i64);
            let _ = (l.v19, 1818456162_i64);
            l.v21 = malloc(&[40_i64]);
            return Some(if (l.v21 == 0_i64) { 451 } else { 452 });
        }
        451 => {
            let _ = sub_16c986(&[8_i64, 40_i64]);
            return Some(452);
        }
        452 => {
            l.v22 = l.v21;
            l.v23 = ((l.v4 as i64).wrapping_add(84064_i64));
            let _ = ((l.v213.wrapping_add(0_i64)), l.v17);
            l.v24 = (sub_a33cc0(&[l.v17, l.v18, 10_i64]) as f64);
            l.v25 = ((l.v24 as i64) as f64);
            l.v26 = (((l.v24 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64);
            return Some(if (((((l.v24 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) || (({ let _ = ({ l.v207 = ((l.v24 as i64) as f64); (l.v207 as i64) }); (sub_1fa2550(&[]) != (l.v24 as i64)) }) || (fabs(&[(l.v207 as i64)]) > ((9.007199254740991e15_f64).to_bits() as i64)))) { 453 } else { 454 });
        }
        453 => {
            l.v27 = (-9223372036854775804_i64 as u64);
            return Some(457);
        }
        454 => {
            l.v72 = (9223372036854775807_i64 as u64);
            return Some(if ((l.v207 as i64) <= ((9.223372036854775e18_f64).to_bits() as i64)) { 455 } else { 456 });
        }
        455 => {
            l.v72 = ((l.v207 as i64) as u64);
            return Some(456);
        }
        456 => {
            l.v26 = (l.v72 as i64);
            let _ = ((l.v25 as i64), ((l.v72 as i64).wrapping_shr((63_i64 as u32))));
            l.v27 = (-9223372036854775806_i64 as u64);
            return Some(457);
        }
        457 => {
            let _ = (l.v22, (l.v27 as i64));
            let _ = ((l.v22.wrapping_add(1_i64)), (l.v25 as i64));
            let _ = ((l.v22.wrapping_add(2_i64)), l.v26);
            l.v226 = 0_i64;
            l.v227 = l.v20;
            l.v228 = 5_i64;
            l.v223 = (0_i64.wrapping_add(1_i64));
            l.v224 = l.v22;
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            l.memptr = (0_i64.wrapping_add(2_i64));
            let _ = sub_b47780(&[l.v23, l.memptr]);
            return Some(if (l.v191 != 0_i64) { 458 } else { 459 });
        }
        458 => {
            let _ = free(&[(l.v213.wrapping_add(0_i64))]);
            return Some(459);
        }
        459 => {
            return None;
        }
        460 => {
            return Some(461);
        }
        461 => {
            return None;
        }
        462 => {
            return Some(463);
        }
        463 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x88d590 | size=7977B | source=crates/kr-app/src/play/flow.rs:880
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_88d590(mut a1: u64, mut a2: i64, mut a3: i64, mut a4: f64) {
    let mut l = Locals88D590 {
        a1,
        a2,
        a3,
        a4,
        memptr: 0_i64,
        ptr: 0_i64,
        v10: 0_u64,
        v100: 0_u64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_u64,
        v106: 0_u64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_u64,
        v119: 0_u64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i32,
        v122: 0_i8,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i8,
        v126: 0_i64,
        v127: 0.0_f64,
        v128: false,
        v129: 0_i128,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_u64,
        v136: 0_u64,
        v137: 0_i64,
        v138: 0_i32,
        v139: 0_i8,
        v14: 0.0_f64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i8,
        v143: 0_i64,
        v144: 0.0_f64,
        v145: false,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0.0_f64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_u64,
        v153: 0_u64,
        v154: 0_i64,
        v155: 0_i32,
        v156: 0_i8,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i8,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0.0_f64,
        v162: false,
        v163: 0_i128,
        v164: 0_i64,
        v165: 0_i8,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i128,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_u64,
        v177: 0_u64,
        v178: 0_i64,
        v179: 0_i32,
        v18: 0_i64,
        v180: 0_i8,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0.0_f64,
        v186: 0_i128,
        v187: 0.0_f32,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0.0_f64,
        v191: 0_i64,
        v192: 0.0_f64,
        v193: 0.0_f64,
        v194: 0_u64,
        v195: 0.0_f64,
        v197: 0.0_f64,
        v198: 0_u64,
        v199: 0.0_f64,
        v20: 0_i64,
        v200: 0_i64,
        v201: 0.0_f64,
        v202: 0.0_f64,
        v203: 0.0_f64,
        v204: 0.0_f64,
        v205: 0_i64,
        v206: 0_i8,
        v207: 0.0_f64,
        v208: 0_u64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_i8,
        v216: 0.0_f64,
        v217: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v221: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v237: 0_i64,
        v238: 0_i64,
        v24: 0.0_f64,
        v25: 0.0_f64,
        v26: 0_i64,
        v27: 0_u64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0.0_f64,
        v32: 0_i64,
        v33: false,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i128,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_u64,
        v41: 0_i64,
        v42: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_u64,
        v5: 0_u64,
        v50: 0_u64,
        v51: 0_i64,
        v52: 0_i32,
        v53: 0_i8,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i8,
        v57: 0_i32,
        v58: 0_i64,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i128,
        v68: 0_i8,
        v69: 0_i64,
        v7: 0.0_f64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i8,
        v76: 0_i32,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i32,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i128,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0.0_f64,
        v96: 0_u64,
        v97: 0.0_f64,
        v98: 0.0_f64,
        v99: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_88d590_part0(&mut l, _pc),
            1 => sub_88d590_part1(&mut l, _pc),
            2 => sub_88d590_part2(&mut l, _pc),
            3 => sub_88d590_part3(&mut l, _pc),
            4 => sub_88d590_part4(&mut l, _pc),
            5 => sub_88d590_part5(&mut l, _pc),
            6 => sub_88d590_part6(&mut l, _pc),
            7 => sub_88d590_part7(&mut l, _pc),
            8 => sub_88d590_part8(&mut l, _pc),
            9 => sub_88d590_part9(&mut l, _pc),
            10 => sub_88d590_part10(&mut l, _pc),
            11 => sub_88d590_part11(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=526 | chunks=14
#[allow(dead_code)]
struct Locals810470 {
    a1: i64,
    a2: i64,
    a3: f64,
    a4: f64,
    ptr: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: f64,
    v103: i64,
    v104: u64,
    v105: i64,
    v106: u64,
    v107: u64,
    v108: u64,
    v109: f64,
    v11: f64,
    v110: f64,
    v111: f64,
    v112: f64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: u64,
    v118: f64,
    v119: i64,
    v12: u32,
    v120: i64,
    v121: i64,
    v122: f64,
    v123: f64,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: f64,
    v128: f64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i128,
    v132: f64,
    v133: i128,
    v134: f64,
    v135: i128,
    v136: i128,
    v137: i64,
    v138: i128,
    v139: u64,
    v14: u32,
    v140: f64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: u64,
    v145: f64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: u64,
    v15: i128,
    v150: f64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: u64,
    v155: f64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: i128,
    v160: i64,
    v161: i64,
    v162: i8,
    v163: i8,
    v164: i8,
    v165: i64,
    v166: f64,
    v167: u32,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v174: i64,
    v175: i64,
    v176: i8,
    v177: f64,
    v178: f64,
    v179: f64,
    v18: i64,
    v180: f64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: f64,
    v186: f64,
    v187: f64,
    v188: u64,
    v189: i64,
    v19: i64,
    v190: f64,
    v191: i8,
    v192: i64,
    v193: i64,
    v194: i64,
    v197: i128,
    v198: i64,
    v20: i64,
    v200: i64,
    v202: i64,
    v204: i64,
    v206: i64,
    v208: f64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: f64,
    v212: f64,
    v213: f64,
    v214: f64,
    v215: f64,
    v216: i32,
    v217: f64,
    v218: i64,
    v219: f64,
    v22: i64,
    v221: i128,
    v222: i64,
    v223: f64,
    v224: u64,
    v225: f64,
    v226: i128,
    v23: bool,
    v24: u64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i8,
    v30: i8,
    v31: i64,
    v32: i64,
    v33: i8,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: f64,
    v41: i64,
    v42: i64,
    v43: f64,
    v44: i32,
    v45: i64,
    v46: i32,
    v47: f64,
    v48: i128,
    v49: i32,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: f64,
    v58: f64,
    v59: f64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: u64,
    v65: i64,
    v66: f64,
    v67: f64,
    v68: i64,
    v69: i64,
    v7: i32,
    v70: i64,
    v71: i32,
    v72: f64,
    v73: f64,
    v74: f64,
    v75: bool,
    v76: f64,
    v77: f64,
    v78: i128,
    v79: i64,
    v8: f64,
    v80: i64,
    v81: i64,
    v82: u64,
    v83: f64,
    v84: i128,
    v85: i64,
    v86: u64,
    v87: i64,
    v88: i128,
    v89: i128,
    v90: f64,
    v91: f64,
    v92: f64,
    v93: f64,
    v94: u64,
    v95: u64,
    v96: i64,
    v97: i64,
    v98: u64,
    v99: i64,
}

// split-helper 1/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part0(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5af260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b69900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64, 0_i64, 0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            // __m512i v195;
            // __m512i v199;
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            // __m256i v220;
            l.v7 = (((l.a1.wrapping_add(85268_i64)).wrapping_add(1_i64)) as i32);
            let _ = ((l.a1.wrapping_add(85268_i64)), (l.v7 as i64));
            l.v8 = (((l.a3 as i64).wrapping_sub((0_i64.wrapping_add(l.a1)))) as f64);
            return Some(if ((l.v8 as i64) >= ((500.0_f64).to_bits() as i64)) { 1 } else { 2 });
        }
        1 => {
            let _ = ((l.a1.wrapping_add(85248_i64)), ((l.v7 as i64).wrapping_mul(({ let _d = (l.v8 as i64); if _d == 0 { 0_i64 } else { ((1000.0_f64).to_bits() as i64).wrapping_div(_d) } }))));
            let _ = ((0_i64.wrapping_add(l.a1)), (l.a3 as i64));
            let _ = ((l.a1.wrapping_add(85268_i64)), 0_i64);
            return Some(2);
        }
        2 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_load_si128(&[(l.a1.wrapping_add(48_i64))]), 0_i64])]) != 65535_i64) { 3 } else { 525 });
        }
        3 => {
            l.v178 = ((l.a3 as i64) as f64);
            let _ = sub_b69900(&[0_i64, 6_i64, (l.a1.wrapping_add(11480_i64))]);
            let _ = sub_b69900(&[0_i64, 8_i64, (l.a4 as i64)]);
            let _ = sub_b69900(&[0_i64, 6_i64, (l.a1.wrapping_add(11476_i64))]);
            let _ = sub_b69900(&[0_i64, 5_i64, (l.a1.wrapping_add(11448_i64))]);
            let _ = sub_b69900(&[0_i64, 13_i64, (l.a1.wrapping_add(11488_i64))]);
            let _ = sub_b69900(&[0_i64, 9_i64, (l.a1.wrapping_add(11464_i64))]);
            let _ = sub_b69900(&[0_i64, 9_i64, (l.a1.wrapping_add(11468_i64))]);
            let _ = sub_b69900(&[0_i64, 7_i64, (l.a1.wrapping_add(11472_i64))]);
            let _ = sub_b69900(&[0_i64, 11_i64, (l.a1.wrapping_add(11484_i64))]);
            let _ = sub_b69900(&[0_i64, 13_i64, (l.a1.wrapping_add(11276_i64))]);
            l.v11 = ((l.v178 as i64) as f64);
            let _ = ((l.v16 as i64), (l.a2.wrapping_add(1520_i64)));
            l.v12 = ((l.a1.wrapping_add(11448_i64)) as u32);
            l.v13 = (l.a1.wrapping_add(11440_i64));
            l.v14 = ((l.a1.wrapping_add(11464_i64)) as u32);
            let _ = (0_i64, (l.a4 as i64));
            l.v15 = ((l.a1.wrapping_add(85208_i64)) as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v15 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v16 as i64));
            let _ = (((l.v221 as i64).wrapping_add(1_i64)), __PAIR64__(&[(l.v14 as i64), (l.v12 as i64)]));
            let _ = ((l.v221 as i64), l.v13);
            let _ = ((l.v16 as i64), ((l.v178 as i64).wrapping_sub((l.a1.wrapping_add(85224_i64)))));
            return Some(if ((l.v16 as i64) > ((500.0_f64).to_bits() as i64)) { 4 } else { 11 });
        }
        4 => {
            l.v4 = (0_i64.wrapping_add(2_i64));
            let _ = ((l.a1.wrapping_add(85224_i64)), (l.v178 as i64));
            l.v17 = (l.a1.wrapping_add(84576_i64));
            l.v18 = (l.a1.wrapping_add(84584_i64));
            let _ = (l.v210, (l.a1.wrapping_add(85248_i64)));
            let _ = sub_5af260(&[l.ptr, l.v17, l.v18, 92_i64, 0_i64, 2_i64]);
            l.v19 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_5af260(&[0_i64, (l.ptr.wrapping_add(1_i64)), (l.v197 as i64), 34_i64, 0_i64, 2_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 5 } else { 6 });
        }
        5 => {
            let _ = free(&[l.v19]);
            return Some(6);
        }
        6 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v210);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v197 as i64), 0_i64);
            let _ = (((l.v197 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v198.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v198.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(4_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((l.v198.wrapping_add(5_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.v221 as i64).wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v221 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), ((l.v221 as i64).wrapping_add(12_i64)));
            let _ = ((0_i64.wrapping_add(5_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(6_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(7_i64)), 0_i64);
            let _ = sub_30d440(&[l.v193, 0_i64, l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(8);
        }
        8 => {
            return Some(if ((l.a1.wrapping_add(85088_i64)) > 0_i64) { 9 } else { 10 });
        }
        9 => {
            let _ = free(&[(0_i64.wrapping_add(l.a1))]);
            return Some(10);
        }
        10 => {
            let _ = ((l.a1.wrapping_add(85104_i64)), l.v194);
            let _ = ((l.v16 as i64), (l.v193.wrapping_add(0_i64)));
            let _ = ((l.a1.wrapping_add(85088_i64)), l.v193);
            l.v11 = ((l.v178 as i64) as f64);
            return Some(11);
        }
        11 => {
            return Some(if ((l.a1.wrapping_add(42672_i64)) != 1_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(25);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v20 = ((l.a1.wrapping_add(42656_i64)).wrapping_sub(4616_i64));
            l.v21 = (4616_i64.wrapping_mul((l.a1.wrapping_add(42664_i64))));
            return Some(15);
        }
        15 => {
            return Some(if (l.v21 == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(25);
        }
        17 => {
            return Some(18);
        }
        18 => {
            l.v22 = (l.v20.wrapping_add(4616_i64));
            l.v21 = (l.v21 as i64).wrapping_sub(4616_i64);
            l.v23 = ((if ((l.v20.wrapping_add(9144_i64)) == (l.a1.wrapping_add(42676_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v20 = (l.v20 as i64).wrapping_add(4616_i64);
            return Some(if (!((l.v23 as i64) != 0_i64)) { 15 } else { 19 });
        }
        19 => {
            return Some(if (((l.v22.wrapping_add(4550_i64)) == 1_i64) && ((l.a1.wrapping_add(82224_i64)) == 0_i64)) { 20 } else { 24 });
        }
        20 => {
            let _ = ((l.v16 as i64), ((l.v11 as i64).wrapping_sub((l.a1.wrapping_add(54008_i64)))));
            l.v4 = (((((l.v4 as i64) >> 8) << 8) | ((((l.a1.wrapping_add(54000_i64)) & (if ((l.v16 as i64) > ((1500.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 })) as u8) as i64)));
            l.v24 = (9223372036854775807_i64 as u64);
            return Some(if ((0_i64.wrapping_add(l.a1)) == 2_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(73);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(29);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l.v4 = (((((l.v4 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            l.v24 = (9223372036854775807_i64 as u64);
            return Some(if ((0_i64.wrapping_add(l.a1)) == 2_i64) { 26 } else { 28 });
        }
        26 => {
            return Some(73);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v25 = (l.a1.wrapping_add(84008_i64));
            return Some(if ((l.v4 & (if (l.v25 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 30 } else { 31 });
        }
        30 => {
            let _ = ((l.v16 as i64), sub_b68380(&[l.v10]));
            l.v11 = ((l.v178 as i64) as f64);
            let _ = ((l.a1.wrapping_add(84008_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(l.a1)), (l.v16 as i64));
            return Some(35);
        }
        31 => {
            return Some(if (l.v25 == 0_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(73);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if ((l.a1.wrapping_add(84057_i64)) != 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(73);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(if ((l.a1.wrapping_add(84056_i64)) != 0_i64) { 39 } else { 487 });
        }
        39 => {
            return Some(if ((0_i64.wrapping_add(l.a1)) != 0_i64) { 40 } else { 45 });
        }
        _ => None,
    }
}

// split-helper 2/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part1(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18d620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = ((l.v16 as i64), (0_i64.wrapping_add(0_i64)));
            let _ = ((l.v15 as i64), 0_i64);
            return Some(if (0_i64 > ((0.0_f64).to_bits() as i64)) { 41 } else { 44 });
        }
        41 => {
            l.v26 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v26 == (l.a1.wrapping_add(84024_i64))) { 42 } else { 43 });
        }
        42 => {
            let _ = sub_18d620(&[(l.a1.wrapping_add(84024_i64)), 0_i64, ((0.0_f64).to_bits() as i64), (l.v11 as i64)]);
            return Some(43);
        }
        43 => {
            l.v27 = (l.a1.wrapping_add(84032_i64));
            l.v28 = (48_i64.wrapping_mul(l.v26));
            l.v16 = (0_i64 as i128);
            l.v15 = ((0_i64.wrapping_add(2_i64)) as i128);
            l.v11 = ((l.v221 as i64) as f64);
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(32_i64)))), (l.v221 as i64));
            let _ = ((l.v27.wrapping_add((l.v28.wrapping_add(16_i64)))), (l.v15 as i64));
            let _ = ((l.v27.wrapping_add(l.v28)), (l.v16 as i64));
            let _ = ((0_i64.wrapping_add(l.a1)), (l.v26.wrapping_add(1_i64)));
            return Some(44);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(if ((l.a1 == 0_i64) || (((0_i64.wrapping_add(l.a1)) != 0_i64) && ((l.a1.wrapping_add(84057_i64)) == 0_i64))) { 47 } else { 50 });
        }
        47 => {
            l.v31 = ({ let _ = (l.a1.wrapping_add(43480_i64)); ({ let _ = (l.v16 as i64); ({ let _ = (l.v15 as i64); (l.v11 as i64) }) }) });
            return Some(if (l.v31 != 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = (l.ptr, (l.v31.wrapping_add(2456_i64)));
            l.v197 = ((l.v31.wrapping_add(2472_i64)) as i128);
            let _ = (l.v198, (l.v31.wrapping_add(2488_i64)));
            let _ = sub_613e80(&[0_i64, (0_i64.wrapping_add(l.a1)), l.ptr, (l.v178 as i64)]);
            let _ = ((l.a1.wrapping_add(8_i64)), 0_i64);
            let _ = (l.a1, 1_i64);
            let _ = ((l.v15 as i64), (0_i64.wrapping_add(2_i64)));
            let _ = qmemcpy(&[(l.a1.wrapping_add(16_i64)), 0_i64, 32_i64]);
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v11 = ((l.v178 as i64) as f64);
            return Some(if ((l.a1.wrapping_add(84057_i64)) != 0_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(73);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v56 = (0_i64.wrapping_add(l.a1));
            return Some(if (((if (l.v56 == 0_i64) { 1_i64 } else { 0_i64 }) & (l.a1.wrapping_add(84056_i64))) != 0_i64) { 54 } else { 244 });
        }
        54 => {
            let _ = ((0_i64.wrapping_add(l.a1)), 1_i64);
            let _ = ((l.a1.wrapping_add(84000_i64)), (l.v178 as i64));
            l.v57 = ((l.a1.wrapping_add(84048_i64)) as f64);
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 55 } else { 56 });
        }
        55 => {
            l.v190 = ((l.v57 as i64) as f64);
            let _ = sub_220730(&[0_i64]);
            l.v57 = ((l.v190 as i64) as f64);
            return Some(56);
        }
        56 => {
            l.v186 = (((l.v57 as i64).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 57 } else { 239 });
        }
        57 => {
            l.v164 = (sub_220540(&[l.v10]) as i8);
            l.v166 = (sub_b68380(&[l.v165]) as f64);
            let _ = (0_i64, 1_i64);
            let _ = (0_i64, (l.v166 as i64));
            l.v59 = ((l.v186 as i64) as f64);
            let _ = (0_i64, (l.v186 as i64));
            return Some(if ((l.v164 as i64) == 0_i64) { 58 } else { 238 });
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v11 = ((l.v178 as i64) as f64);
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 60 } else { 64 });
        }
        60 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64, (l.v59 as i64), (l.v15 as i64), (l.v178 as i64)]);
            l.v11 = ((l.v178 as i64) as f64);
            return Some(if (0_i64 <= 2_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(73);
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(68);
        }
        64 => {
            return Some(if (0_i64 <= 2_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(73);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.a1.wrapping_add(84048_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(2_i64)), 3_i64);
            let _ = ((l.v198.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(4_i64)), 19_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            l.v197 = (19_i64 as i128);
            let _ = ((l.v198.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(1_i64)), 31_i64);
            let _ = ((l.v198.wrapping_add(5_i64)), 751619276801_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 69 } else { 70 });
        }
        69 => {
            let _ = (0_i64, 0_i64);
            return Some(70);
        }
        70 => {
            l.v61 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 71 } else { 72 });
        }
        71 => {
            l.v61 = 0_i64;
            return Some(72);
        }
        72 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v61, l.ptr, (l.v59 as i64), (l.v15 as i64), (l.v11 as i64)]); 0_i64 });
            l.v11 = ((l.v178 as i64) as f64);
            return Some(73);
        }
        73 => {
            l.v32 = (l.a1.wrapping_add(83400_i64));
            return Some(if ((l.v32 == -1_i64) || (((l.a1.wrapping_add(83548_i64)) != 0_i64) || ((l.a1.wrapping_add(83549_i64)) != 0_i64))) { 74 } else { 76 });
        }
        74 => {
            return Some(97);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 77 } else { 229 });
        }
        77 => {
            let _ = sub_220730(&[0_i64]);
            l.v11 = ((l.v178 as i64) as f64);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 78 } else { 228 });
        }
        78 => {
            return Some(79);
        }
        79 => {
            l.v33 = (0_i64 as i8);
            return Some(if (0_i64 == 0_i64) { 80 } else { 226 });
        }
        _ => None,
    }
}

// split-helper 3/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part2(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1304840 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            l.v34 = 0_i64;
            let _ = (l.ptr, 0_i64);
            let _ = (0_i64, -1_i64);
            return Some(if (((l.v33 as i64) == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 82 } else { 85 });
        }
        82 => {
            l.v163 = (sub_220540(&[l.v10]) as i8);
            l.v11 = ((l.v178 as i64) as f64);
            return Some(if ((l.v163 as i64) == 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = (0_i64, 1_i64);
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 86 } else { 90 });
        }
        86 => {
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            l.v11 = ((l.v178 as i64) as f64);
            return Some(if (l.v34 != -1_i64) { 87 } else { 89 });
        }
        87 => {
            return Some(92);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(96);
        }
        90 => {
            return Some(if (l.v34 != -1_i64) { 91 } else { 95 });
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(if ((l.a1.wrapping_add(83376_i64)) > 0_i64) { 93 } else { 94 });
        }
        93 => {
            let _ = free(&[(l.a1.wrapping_add(83384_i64))]);
            l.v11 = ((l.v178 as i64) as f64);
            return Some(94);
        }
        94 => {
            let _ = ((l.a1.wrapping_add(83376_i64)), l.v34);
            let _ = ((l.a1.wrapping_add(83384_i64)), l.ptr);
            let _ = ((l.a1.wrapping_add(83548_i64)), 1_i64);
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v32 = (l.a1.wrapping_add(83400_i64));
            return Some(97);
        }
        97 => {
            return Some(if (l.v32 == -1_i64) { 98 } else { 196 });
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(if (((l.a1.wrapping_add(83376_i64)) == -1_i64) || ((l.a1.wrapping_add(83548_i64)) != 0_i64)) { 100 } else { 102 });
        }
        100 => {
            return Some(107);
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v41 = (l.a1.wrapping_add(11632_i64));
            l.v42 = (l.a1.wrapping_add(11704_i64));
            return Some(if (((if (l.v42 == -1_i64) { 1_i64 } else { 0_i64 }) & ((l.a1.wrapping_add(12073_i64)) & (if (l.v41 == -1_i64) { 1_i64 } else { 0_i64 }))) != 0_i64) { 103 } else { 113 });
        }
        103 => {
            l.v43 = (((l.v11 as i64).wrapping_sub((l.a1.wrapping_add(54008_i64)))) as f64);
            return Some(if (((l.a1.wrapping_add(54000_i64)) == 1_i64) && (((((l.a1.wrapping_add(84057_i64)) & 1_i64) | (if ((0_i64.wrapping_add(l.a1)) == 2_i64) { 1_i64 } else { 0_i64 })) != 0_i64) && ((((if ((l.v43 as i64) > ((8000.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) | l.v4) != 0_i64) && ((l.v43 as i64) > ((4000.0_f64).to_bits() as i64))))) { 104 } else { 106 });
        }
        104 => {
            return Some(121);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(if (((l.a1.wrapping_add(83549_i64)) == 1_i64) && ((l.a1.wrapping_add(83400_i64)) == -1_i64)) { 108 } else { 111 });
        }
        108 => {
            let _ = ((l.a2.wrapping_add(1545_i64)), 1_i64);
            l.v51 = (l.a2.wrapping_add(1160_i64));
            return Some(if (l.v51 == (l.a2.wrapping_add(1144_i64))) { 109 } else { 110 });
        }
        109 => {
            let _ = sub_18c310(&[(l.a2.wrapping_add(1144_i64))]);
            return Some(110);
        }
        110 => {
            let _ = (((l.a2.wrapping_add(1152_i64)).wrapping_add((l.v51.wrapping_shl((6_i64 as u32))))), -9223372036854775793_i64);
            let _ = ((l.a2.wrapping_add(1160_i64)), (l.v51.wrapping_add(1_i64)));
            return Some(111);
        }
        111 => {
            return None;
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(if (l.v42 == -1_i64) { 114 } else { 159 });
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(if (l.v41 == -1_i64) { 116 } else { 124 });
        }
        116 => {
            return Some(if (((l.a1.wrapping_add(57410_i64)) == 0_i64) || (((l.v11 as i64).wrapping_sub((l.a1.wrapping_add(57224_i64)))) <= ((3000.0_f64).to_bits() as i64))) { 117 } else { 119 });
        }
        117 => {
            return Some(107);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(if (sub_1304840(&[(l.a1.wrapping_add(12128_i64))]) == 0_i64) { 120 } else { 123 });
        }
        _ => None,
    }
}

// split-helper 4/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part3(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BYTE11 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let WORD6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_add_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_storel_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_11c2ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1304840 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1308180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_844c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_844cb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0652d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_e164ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            let _ = ((l.a1.wrapping_add(83548_i64)), 1_i64);
            return Some(107);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v73 = (((l.v178 as i64).wrapping_sub((l.a1.wrapping_add(57224_i64)))) as f64);
            return Some(154);
        }
        124 => {
            return Some(if ((l.a1.wrapping_add(57411_i64)) == 0_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(107);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v72 = ((if ((l.a1.wrapping_add(57412_i64)) != 0_i64) { (l.a1.wrapping_add(12064_i64)) } else { ((2500.0_f64).to_bits() as i64) }) as f64);
            return Some(if ((l.v72 as i64) > ((l.v11 as i64).wrapping_sub((l.a1.wrapping_add(57232_i64))))) { 128 } else { 130 });
        }
        128 => {
            return Some(107);
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(if ((l.a1.wrapping_add(11680_i64)) != -1_i64) { 131 } else { 150 });
        }
        131 => {
            let _ = sub_30da80(&[l.v193, (l.a1.wrapping_add(11688_i64)), (l.a1.wrapping_add(11696_i64))]);
            return Some(if ((l.a1.wrapping_add(57412_i64)) == 0_i64) { 132 } else { 147 });
        }
        132 => {
            let _ = ((l.a1.wrapping_add(57412_i64)), 1_i64);
            let _ = ((l.a1.wrapping_add(57232_i64)), (l.v178 as i64));
            return Some(if ((sub_d0652d(&[(l.a1.wrapping_add(12080_i64)), (l.v193.wrapping_add(1_i64)), l.v194]) & 1_i64) != 0_i64) { 133 } else { 140 });
        }
        133 => {
            let _ = sub_11c2ea0(&[l.v210, (l.a1.wrapping_add(12080_i64))]);
            return Some(if ((l.v210.wrapping_add(0_i64)) != 0_i64) { 134 } else { 139 });
        }
        134 => {
            l.v209 = l.a2;
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)));
            l.v197 = ((((((l.v197 as i64) >> 16) << 16) | ((1_i64 as u16) as i64))) as i128);
            l.v78 = (_mm_add_ps(&[_mm_mul_ps(&[(l.v210.wrapping_add(12_i64)), 0_i64]), (l.v210.wrapping_add(4_i64))]) as i128);
            let _ = _mm_storel_ps(&[((l.v197 as i64).wrapping_add(4_i64)), (l.v78 as i64)]);
            let _ = (WORD6(&[(l.v197 as i64)]), 0_i64);
            let _ = ((l.v198.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            let _ = _mm_storel_ps(&[(0_i64.wrapping_add(4_i64)), (l.v78 as i64)]);
            let _ = ((0_i64.wrapping_add(6_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v197 as i64).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(4_i64)).wrapping_add(1_i64)), ((l.v197 as i64).wrapping_add(9_i64)));
            let _ = ((0_i64.wrapping_add(11_i64)), BYTE11(&[(l.v197 as i64)]));
            let _ = ((0_i64.wrapping_add(3_i64)), ((((l.v197 as i64) as u64) >> 32) as i64));
            let _ = qmemcpy(&[(0_i64.wrapping_add(2_i64)), l.v198, 48_i64]);
            return Some(if (sub_e164ad(&[(l.a1.wrapping_add(19232_i64)), (l.a1.wrapping_add(12080_i64)), (l.a1.wrapping_add(19888_i64)), 0_i64]) == 0_i64) { 135 } else { 136 });
        }
        135 => {
            let _ = sub_1308180(&[(l.a1.wrapping_add(12080_i64)), 0_i64, (l.v191 as i64)]);
            return Some(136);
        }
        136 => {
            let _ = sub_844c00(&[0_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 2_i64);
            let _ = ((0_i64.wrapping_add(6_i64)), (0_i64.wrapping_add(6_i64)));
            let _ = (((0_i64.wrapping_add(4_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(4_i64)).wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)), ((0_i64.wrapping_add(2_i64)).wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(if (sub_e164ad(&[(l.a1.wrapping_add(19232_i64)), (l.a1.wrapping_add(12080_i64)), (l.a1.wrapping_add(19888_i64)), 0_i64]) == 0_i64) { 137 } else { 138 });
        }
        137 => {
            let _ = sub_1308180(&[(l.a1.wrapping_add(12080_i64)), 0_i64, (l.v191 as i64)]);
            return Some(138);
        }
        138 => {
            let _ = sub_844c00(&[0_i64]);
            let _ = ((l.ptr.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = sub_844cb0(&[l.ptr]);
            l.a2 = l.v209;
            return Some(139);
        }
        139 => {
            return Some(143);
        }
        140 => {
            return Some(if (0_i64 > 1_i64) { 141 } else { 142 });
        }
        141 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v193);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v197 as i64), 0_i64);
            let _ = (((l.v197 as i64).wrapping_add(1_i64)), 18_i64);
            let _ = ((l.v198.wrapping_add(0_i64)), 0_i64);
            let _ = sub_600450(&[0_i64, 0_i64, 2_i64, l.ptr]);
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            return Some(if ((l.v193.wrapping_add(0_i64)) != 0_i64) { 144 } else { 145 });
        }
        144 => {
            let _ = free(&[(l.v193.wrapping_add(1_i64))]);
            return Some(145);
        }
        145 => {
            return Some(107);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(if ((l.v193.wrapping_add(0_i64)) != 0_i64) { 148 } else { 149 });
        }
        148 => {
            let _ = free(&[(l.v193.wrapping_add(1_i64))]);
            return Some(149);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(if (sub_1304840(&[(l.a1.wrapping_add(12128_i64))]) == 0_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(121);
        }
        152 => {
            return Some(153);
        }
        153 => {
            l.v73 = (((l.v178 as i64).wrapping_sub((l.a1.wrapping_add(57232_i64)))) as f64);
            return Some(154);
        }
        154 => {
            return Some(if ((l.v73 as i64) <= ((15000.0_f64).to_bits() as i64)) { 155 } else { 157 });
        }
        155 => {
            return Some(107);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(121);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v24 = ((l.a1.wrapping_add(11720_i64)) as u64);
            return Some(if ((l.v24 as i64) == 0_i64) { 160 } else { 165 });
        }
        _ => None,
    }
}

// split-helper 5/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part4(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v54 = (0_i64.wrapping_add(1_i64));
            l.v55 = (l.a1.wrapping_add(19272_i64));
            return Some(if (l.v55 == 0_i64) { 161 } else { 163 });
        }
        161 => {
            return Some(168);
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(179);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v52 = l.a2;
            l.v37 = (l.a1.wrapping_add(11712_i64));
            l.v53 = malloc(&[(l.a1.wrapping_add(11720_i64))]);
            return Some(if (l.v53 != 0_i64) { 166 } else { 194 });
        }
        166 => {
            l.v54 = l.v53;
            let _ = memcpy(&[l.v53, l.v37, (l.v24 as i64)]);
            l.a2 = l.v52;
            l.v11 = ((l.v178 as i64) as f64);
            l.v55 = (l.a1.wrapping_add(19272_i64));
            return Some(if (l.v55 == 0_i64) { 167 } else { 178 });
        }
        167 => {
            return Some(168);
        }
        168 => {
            let _ = ((l.a1.wrapping_add(57272_i64)), 0_i64);
            return Some(if (((l.a1.wrapping_add(57412_i64)) != 0_i64) || ((l.a1.wrapping_add(11680_i64)) == -1_i64)) { 169 } else { 174 });
        }
        169 => {
            return Some(if ((l.v24 as i64) == 0_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(107);
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v50 = l.v54;
            return Some(214);
        }
        173 => {
            return Some(174);
        }
        174 => {
            return Some(if ((l.v24 as i64) != 0_i64) { 175 } else { 176 });
        }
        175 => {
            let _ = free(&[l.v54]);
            l.v11 = ((l.v178 as i64) as f64);
            l.v41 = (l.a1.wrapping_add(11632_i64));
            return Some(176);
        }
        176 => {
            return Some(115);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v69 = (l.a1.wrapping_add(19264_i64));
            l.v70 = (176_i64.wrapping_mul(l.v55));
            return Some(if ((l.v69.wrapping_add((l.v70.wrapping_sub(8_i64)))) == (l.v24 as i64)) { 180 } else { 192 });
        }
        180 => {
            l.v71 = (bcmp(&[(l.v70.wrapping_add((l.v69.wrapping_sub(16_i64)))), l.v54, (l.v24 as i64)]) as i32);
            l.v11 = ((l.v178 as i64) as f64);
            return Some(if ((l.v71 as i64) == 0_i64) { 181 } else { 191 });
        }
        181 => {
            l.v74 = ((l.a1.wrapping_add(57272_i64)) as f64);
            return Some(if ((l.v74 as i64) == ((0.0_f64).to_bits() as i64)) { 182 } else { 183 });
        }
        182 => {
            let _ = ((l.a1.wrapping_add(57272_i64)), (l.v178 as i64));
            l.v74 = ((l.v178 as i64) as f64);
            return Some(183);
        }
        183 => {
            return Some(if ((l.v24 as i64) != 0_i64) { 184 } else { 185 });
        }
        184 => {
            l.v180 = (((l.v178 as i64).wrapping_sub((l.v74 as i64))) as f64);
            let _ = free(&[l.v54]);
            l.v75 = ((if ((l.v180 as i64) <= ((2500.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(186);
        }
        185 => {
            l.v75 = ((if (((l.v178 as i64).wrapping_sub((l.v74 as i64))) <= ((2500.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(186);
        }
        186 => {
            return Some(if ((l.v75 as i64) != 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(107);
        }
        188 => {
            return Some(189);
        }
        189 => {
            return Some(121);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(168);
        }
        193 => {
            return Some(194);
        }
        194 => {
            return Some(224);
        }
        195 => {
            return Some(196);
        }
        196 => {
            l.v35 = (0_i64.wrapping_add(l.a1));
            return Some(if (l.v35 == 0_i64) { 197 } else { 216 });
        }
        197 => {
            l.v40 = ((l.a1.wrapping_add(83424_i64)) as f64);
            l.v179 = ((l.v40 as i64) as f64);
            l.v39 = (0_i64.wrapping_add(1_i64));
            return Some(198);
        }
        198 => {
            let _ = ((l.v193.wrapping_add(0_i64)), l.v35);
            let _ = ((l.v193.wrapping_add(1_i64)), l.v39);
            l.v194 = l.v35;
            return Some(if ((l.a1.wrapping_add(83549_i64)) != 0_i64) { 199 } else { 202 });
        }
        199 => {
            let _ = ((l.a1.wrapping_add(83548_i64)), 0_i64);
            return Some(if ((l.a1.wrapping_add(83550_i64)) == 1_i64) { 200 } else { 201 });
        }
        _ => None,
    }
}

// split-helper 6/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part5(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18307c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aaed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = ((l.a1.wrapping_add(83550_i64)), 0_i64);
            return Some(201);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(if (0_i64 != 2_i64) { 203 } else { 204 });
        }
        203 => {
            let _ = sub_1aaed0(&[(l.v40 as i64), (l.v15 as i64), (l.v11 as i64)]);
            return Some(204);
        }
        204 => {
            l.v44 = (0_i64 as i32);
            l.v45 = 0_i64;
            let _ = (l.v210, sub_18308d0(&[1_i64]));
            let _ = ((l.v210.wrapping_add(8_i64)), (l.v46 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v45);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v44 as i64));
            let _ = sub_18307c0(&[l.ptr, l.v210, 0_i64]);
            l.v47 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 205 } else { 206 });
        }
        205 => {
            l.v48 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.ptr.wrapping_add(1_i64)), 0_i64]), 0_i64]) as i128);
            l.v47 = (((({ let _d = ((1000000000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v197 as i64).wrapping_div(_d) } }).wrapping_add(((_mm_unpackhi_pd(&[(l.v48 as i64), (l.v48 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v48 as i64).wrapping_add(0_i64)))))).wrapping_mul(((1000.0_f64).to_bits() as i64))) as f64);
            return Some(206);
        }
        206 => {
            return Some(if (((l.a1.wrapping_add(83548_i64)) == 0_i64) && ((l.v47 as i64) >= (0_i64.wrapping_add(l.a1)))) { 207 } else { 210 });
        }
        207 => {
            l.v185 = ((l.v47 as i64) as f64);
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v193);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v197 as i64), (l.a1.wrapping_add(83544_i64)));
            let _ = (((l.v197 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, l.ptr]);
            return Some(if ((l.a1.wrapping_add(83376_i64)) > 0_i64) { 208 } else { 209 });
        }
        208 => {
            let _ = free(&[(l.a1.wrapping_add(83384_i64))]);
            return Some(209);
        }
        209 => {
            let _ = qmemcpy(&[(l.a1.wrapping_add(83376_i64)), 0_i64, 24_i64]);
            l.v49 = (((l.a1.wrapping_add(83544_i64)).wrapping_add(1_i64)) as i32);
            let _ = ((l.a1.wrapping_add(83544_i64)), (l.v49 as i64));
            let _ = (0_i64, (l.v49 as i64));
            let _ = ((0_i64.wrapping_add(l.a1)), ((l.v179 as i64).wrapping_add((l.v185 as i64))));
            let _ = ((l.a1.wrapping_add(83548_i64)), 1_i64);
            l.v35 = (l.v193.wrapping_add(0_i64));
            return Some(210);
        }
        210 => {
            return Some(if (l.v35 == 0_i64) { 211 } else { 213 });
        }
        211 => {
            return Some(107);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v50 = (l.v193.wrapping_add(1_i64));
            return Some(214);
        }
        214 => {
            let _ = free(&[l.v50]);
            return Some(107);
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.v36 = l.a2;
            l.v37 = (l.a1.wrapping_add(83408_i64));
            l.v38 = malloc(&[(0_i64.wrapping_add(l.a1))]);
            return Some(if (l.v38 != 0_i64) { 217 } else { 222 });
        }
        217 => {
            l.v39 = l.v38;
            let _ = memcpy(&[l.v38, l.v37, l.v35]);
            l.a2 = l.v36;
            l.v11 = ((l.v178 as i64) as f64);
            return Some(if (l.v35 != -1_i64) { 218 } else { 220 });
        }
        218 => {
            l.v40 = ((l.a1.wrapping_add(83424_i64)) as f64);
            l.v179 = ((l.v40 as i64) as f64);
            return Some(198);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(99);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            let _ = sub_16c973(&[1_i64, l.v35]);
            return Some(224);
        }
        224 => {
            let _ = sub_16c973(&[1_i64, (l.v24 as i64)]);
            return Some(448);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(227);
        }
        227 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((((l.ptr.wrapping_add(1_i64)) as u8) as i64), (l.v33 as i64));
            let _ = sub_172770(&[0_i64, 43_i64, l.ptr, 0_i64, 0_i64]);
            return Some(228);
        }
        228 => {
            return Some(233);
        }
        229 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 230 } else { 232 });
        }
        230 => {
            return Some(79);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v162 = (sub_220540(&[l.v10]) as i8);
            l.v11 = ((l.v178 as i64) as f64);
            l.v33 = (((l.v162 as i64) ^ 1_i64) as i8);
            return Some(if (0_i64 == 0_i64) { 234 } else { 236 });
        }
        234 => {
            return Some(81);
        }
        235 => {
            return Some(236);
        }
        236 => {
            return Some(227);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(240);
        }
        239 => {
            l.v58 = (sub_b68380(&[l.v10]) as f64);
            let _ = (0_i64, 1_i64);
            let _ = (0_i64, (l.v58 as i64));
            l.v59 = ((l.v186 as i64) as f64);
            let _ = (0_i64, (l.v186 as i64));
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part6(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613e80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(if (((0_i64 & 9223372036854775807_i64) != 0_i64) && (sub_220540(&[l.v10]) == 0_i64)) { 241 } else { 242 });
        }
        241 => {
            let _ = (0_i64, 1_i64);
            return Some(242);
        }
        242 => {
            return Some(59);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(if ((l.v56 & 1_i64) == 0_i64) { 245 } else { 247 });
        }
        245 => {
            return Some(73);
        }
        246 => {
            return Some(247);
        }
        247 => {
            let _ = ((l.v15 as i64), ((l.a1.wrapping_add(84048_i64)).wrapping_mul(((1000.0_f64).to_bits() as i64))));
            return Some(if (((l.v178 as i64).wrapping_sub((l.a1.wrapping_add(84000_i64)))) < (l.v15 as i64)) { 248 } else { 250 });
        }
        248 => {
            return Some(73);
        }
        249 => {
            return Some(250);
        }
        250 => {
            let _ = ((l.a1.wrapping_add(84057_i64)), 1_i64);
            l.v62 = (l.a1.wrapping_add(43480_i64));
            return Some(if (l.v62 != 0_i64) { 251 } else { 252 });
        }
        251 => {
            let _ = (l.ptr, (l.v62.wrapping_add(2456_i64)));
            l.v197 = ((l.v62.wrapping_add(2472_i64)) as i128);
            let _ = (l.v198, (l.v62.wrapping_add(2488_i64)));
            let _ = sub_613e80(&[0_i64, (0_i64.wrapping_add(l.a1)), l.ptr, (l.v178 as i64)]);
            let _ = ((l.a1.wrapping_add(8_i64)), 0_i64);
            let _ = (l.a1, 1_i64);
            let _ = qmemcpy(&[(l.a1.wrapping_add(16_i64)), 0_i64, 32_i64]);
            return Some(252);
        }
        252 => {
            l.v63 = (l.a1.wrapping_add(84576_i64));
            l.v64 = ((0_i64.wrapping_add(l.a1)) as u64);
            l.v65 = (l.a1.wrapping_add(84584_i64));
            l.v66 = (((if ((l.v64 as i64) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add((0_i64.wrapping_add(l.a1)))) as f64);
            l.v209 = l.a2;
            l.v216 = (l.v4 as i32);
            return Some(if ((l.v64 as i64) == 0_i64) { 253 } else { 255 });
        }
        253 => {
            l.v217 = (((0.0_f64).to_bits() as i64) as f64);
            l.v218 = 0_i64;
            l.v219 = (((0.0_f64).to_bits() as i64) as f64);
            l.v76 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v77 = (({ let _d = (l.v66 as i64); if _d == 0 { 0_i64 } else { ((-0.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            l.v211 = (({ let _d = (l.v66 as i64); if _d == 0 { 0_i64 } else { ((-0.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            l.v212 = (({ let _d = (l.v66 as i64); if _d == 0 { 0_i64 } else { ((-0.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            l.v213 = (({ let _d = (l.v66 as i64); if _d == 0 { 0_i64 } else { ((-0.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            l.v214 = (({ let _d = (l.v66 as i64); if _d == 0 { 0_i64 } else { ((-0.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            l.v215 = (({ let _d = (l.v66 as i64); if _d == 0 { 0_i64 } else { ((-0.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            l.v24 = (0_i64 as u64);
            return Some(398);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v222 = l.v65;
            l.v192 = l.v63;
            return Some(if (((l.v64 as i64).wrapping_sub(1_i64)) >= 3_i64) { 256 } else { 482 });
        }
        256 => {
            l.v67 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v68 = 0_i64;
            l.v79 = (l.a1.wrapping_add(84032_i64));
            return Some(257);
        }
        257 => {
            l.v67 = (((l.v67 as i64).wrapping_add((l.v79.wrapping_add(((l.v79.wrapping_add(6_i64)).wrapping_add(((l.v79.wrapping_add(12_i64)).wrapping_add((l.v79.wrapping_add(18_i64)))))))))) as f64);
            l.v68 = (l.v68 as i64).wrapping_add(4_i64);
            l.v79 = (l.v79 as i64).wrapping_add(24_i64);
            return Some(if (((l.v64 as i64) & 288230376151711740_i64) != l.v68) { 257 } else { 258 });
        }
        258 => {
            return Some(if (((l.v64 as i64) & 3_i64) == 0_i64) { 259 } else { 481 });
        }
        259 => {
            return Some(260);
        }
        260 => {
            l.v82 = ((l.a1.wrapping_add(84032_i64)) as u64);
            l.v187 = ((l.v66 as i64) as f64);
            l.v83 = (((0.0_f64).to_bits() as i64) as f64);
            l.v84 = (0_i64 as i128);
            let _ = ((l.v84 as i64), (l.v64 as i64));
            return Some(if ((l.v67 as i64) > ((0.0_f64).to_bits() as i64)) { 261 } else { 262 });
        }
        261 => {
            l.v83 = ((((1000.0_f64).to_bits() as i64).wrapping_mul(({ let _d = (l.v67 as i64); if _d == 0 { 0_i64 } else { (l.v84 as i64).wrapping_div(_d) } }))) as f64);
            return Some(262);
        }
        262 => {
            l.v226 = ((l.v84 as i64) as i128);
            l.v208 = ((l.v67 as i64) as f64);
            l.v217 = ((l.v83 as i64) as f64);
            l.v37 = (8_i64.wrapping_mul((l.v64 as i64)));
            l.v85 = malloc(&[(8_i64.wrapping_mul((l.v64 as i64)))]);
            return Some(if (l.v85 == 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(449);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v24 = (l.v85 as u64);
            l.v93 = ((l.v187 as i64) as f64);
            l.v94 = ((l.v82 as i64) as u64);
            return Some(if (((l.v64 as i64) < 17_i64) || (((l.v82 as i64) < (l.v85.wrapping_add(l.v37))) && (l.v85 < ((l.v82 as i64).wrapping_add(((48_i64.wrapping_mul((l.v64 as i64))).wrapping_sub(40_i64))))))) { 266 } else { 267 });
        }
        266 => {
            l.v95 = (0_i64 as u64);
            return Some(272);
        }
        267 => {
            l.v96 = 4_i64;
            return Some(if (((l.v64 as i64) & 3_i64) != 0_i64) { 268 } else { 269 });
        }
        268 => {
            l.v96 = ((l.v64 as i64) & 3_i64);
            return Some(269);
        }
        269 => {
            l.v95 = (((l.v64 as i64).wrapping_sub(l.v96)) as u64);
            l.v97 = 0_i64;
            l.v86 = ((l.v82 as i64) as u64);
            return Some(270);
        }
        270 => {
            let _ = ((l.v88 as i64), (l.v86 as i64));
            let _ = (((l.v88 as i64).wrapping_add(1_i64)), ((l.v86 as i64).wrapping_add(48_i64)));
            let _ = ((l.v89 as i64), ((l.v86 as i64).wrapping_add(96_i64)));
            let _ = (((l.v89 as i64).wrapping_add(1_i64)), ((l.v86 as i64).wrapping_add(144_i64)));
            let _ = (((l.v24 as i64).wrapping_add((8_i64.wrapping_mul(l.v97)))), (l.v88 as i64));
            let _ = (((l.v24 as i64).wrapping_add(((8_i64.wrapping_mul(l.v97)).wrapping_add(16_i64)))), (l.v89 as i64));
            l.v97 = (l.v97 as i64).wrapping_add(4_i64);
            l.v86 = ((l.v86 as i64).wrapping_add(192_i64) as u64);
            return Some(if ((l.v95 as i64) != l.v97) { 270 } else { 271 });
        }
        271 => {
            return Some(272);
        }
        272 => {
            l.v98 = ((l.v95 as i64) as u64);
            return Some(if ((((l.v64 as i64).wrapping_sub((l.v95 as i64))) & 3_i64) != 0_i64) { 273 } else { 276 });
        }
        273 => {
            l.v86 = (((l.v82 as i64).wrapping_add((48_i64.wrapping_mul((l.v95 as i64))))) as u64);
            l.v99 = 0_i64;
            l.v98 = ((l.v95 as i64) as u64);
            return Some(274);
        }
        274 => {
            let _ = ((l.v88 as i64), ((l.v86 as i64).wrapping_add((8_i64.wrapping_mul(l.v99)))));
            let _ = (((l.v24 as i64).wrapping_add((8_i64.wrapping_mul(0_i64)))), (l.v88 as i64));
            l.v99 = (l.v99 as i64).wrapping_add(6_i64);
            return Some(if ((6_i64.wrapping_mul((((l.v64 as i64).wrapping_sub((l.v95 as i64))) & 3_i64))) != l.v99) { 274 } else { 275 });
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(if (((l.v95 as i64).wrapping_sub((l.v64 as i64))) <= -4_i64) { 277 } else { 280 });
        }
        277 => {
            l.v100 = ((l.v82 as i64).wrapping_add((48_i64.wrapping_mul((l.v98 as i64)))));
            return Some(278);
        }
        278 => {
            let _ = (((l.v24 as i64).wrapping_add((8_i64.wrapping_mul((l.v98 as i64))))), l.v100);
            let _ = (((l.v24 as i64).wrapping_add(((8_i64.wrapping_mul((l.v98 as i64))).wrapping_add(8_i64)))), (l.v100.wrapping_add(6_i64)));
            let _ = (((l.v24 as i64).wrapping_add(((8_i64.wrapping_mul((l.v98 as i64))).wrapping_add(16_i64)))), (l.v100.wrapping_add(12_i64)));
            let _ = ((l.v88 as i64), (l.v100.wrapping_add(18_i64)));
            let _ = (((l.v24 as i64).wrapping_add(((8_i64.wrapping_mul((l.v98 as i64))).wrapping_add(24_i64)))), (l.v88 as i64));
            l.v98 = ((l.v98 as i64).wrapping_add(4_i64) as u64);
            l.v100 = (l.v100 as i64).wrapping_add(24_i64);
            return Some(if ((l.v64 as i64) != (l.v98 as i64)) { 278 } else { 279 });
        }
        279 => {
            return Some(284);
        }
        _ => None,
    }
}

// split-helper 8/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part7(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_5bc7f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(if ((l.v64 as i64) == 1_i64) { 281 } else { 283 });
        }
        281 => {
            return Some(321);
        }
        282 => {
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(if ((l.v64 as i64) >= 21_i64) { 285 } else { 286 });
        }
        285 => {
            let _ = sub_5bc7f0(&[(l.v24 as i64), (l.v64 as i64), (l.v86 as i64), (l.v98 as i64), l.v87, (l.v82 as i64), (l.v88 as i64), (l.v89 as i64), (l.v90 as i64), (l.v91 as i64), (l.v92 as i64), (l.v187 as i64)]);
            l.v94 = ((l.v82 as i64) as u64);
            l.v93 = ((l.v187 as i64) as f64);
            return Some(320);
        }
        286 => {
            l.v101 = ((l.v24 as i64).wrapping_add(8_i64));
            return Some(if (((l.v64 as i64) & 1_i64) != 0_i64) { 287 } else { 288 });
        }
        287 => {
            l.v103 = ((l.v24 as i64).wrapping_add(8_i64));
            l.v101 = (l.v24 as i64);
            return Some(291);
        }
        288 => {
            l.v102 = (((l.v24 as i64).wrapping_add(8_i64)) as f64);
            return Some(if ((l.v24 as i64) > (l.v102 as i64)) { 289 } else { 290 });
        }
        289 => {
            let _ = (((l.v24 as i64).wrapping_add(8_i64)), (l.v24 as i64));
            let _ = ((l.v24 as i64), (l.v102 as i64));
            return Some(290);
        }
        290 => {
            l.v103 = ((l.v24 as i64).wrapping_add(16_i64));
            return Some(291);
        }
        291 => {
            return Some(if ((l.v64 as i64) != 2_i64) { 292 } else { 319 });
        }
        292 => {
            l.v120 = (l.v103.wrapping_add(1_i64));
            return Some(293);
        }
        293 => {
            l.v122 = (l.v103 as f64);
            l.v123 = (l.v101 as f64);
            return Some(if (l.v101 > l.v103) { 294 } else { 305 });
        }
        294 => {
            l.v124 = l.v103;
            return Some(295);
        }
        295 => {
            return Some(if true { 296 } else { 303 });
        }
        296 => {
            let _ = (l.v124, (l.v123 as i64));
            return Some(if (l.v101 == (l.v24 as i64)) { 297 } else { 299 });
        }
        297 => {
            return Some(303);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v125 = (l.v101.wrapping_sub(1_i64));
            l.v123 = ((l.v101.wrapping_sub(1_i64)) as f64);
            l.v124 = 0_i64;
            return Some(if ((l.v123 as i64) <= (l.v122 as i64)) { 300 } else { 302 });
        }
        300 => {
            l.v126 = (l.v125.wrapping_add(1_i64));
            return Some(304);
        }
        301 => {
            return Some(302);
        }
        302 => {
            return Some(295);
        }
        303 => {
            l.v126 = (l.v24 as i64);
            return Some(304);
        }
        304 => {
            let _ = (l.v126, (l.v122 as i64));
            return Some(305);
        }
        305 => {
            l.v127 = (l.v103 as f64);
            l.v128 = ((l.v103.wrapping_add(1_i64)) as f64);
            return Some(if (l.v103 > (l.v128 as i64)) { 306 } else { 317 });
        }
        306 => {
            l.v129 = l.v120;
            return Some(307);
        }
        307 => {
            return Some(if true { 308 } else { 315 });
        }
        308 => {
            l.v121 = (l.v129.wrapping_sub(1_i64));
            let _ = (l.v129, (l.v127 as i64));
            return Some(if ((l.v129.wrapping_sub(1_i64)) == (l.v24 as i64)) { 309 } else { 311 });
        }
        309 => {
            return Some(315);
        }
        310 => {
            return Some(311);
        }
        311 => {
            l.v127 = ((l.v129.wrapping_sub(2_i64)) as f64);
            l.v129 = (l.v129 as i64).wrapping_sub(1_i64) as i64;
            return Some(if ((l.v127 as i64) <= (l.v128 as i64)) { 312 } else { 314 });
        }
        312 => {
            return Some(316);
        }
        313 => {
            return Some(314);
        }
        314 => {
            return Some(307);
        }
        315 => {
            l.v121 = (l.v24 as i64);
            return Some(316);
        }
        316 => {
            let _ = (l.v121, (l.v128 as i64));
            return Some(317);
        }
        317 => {
            l.v101 = (l.v103.wrapping_add(1_i64));
            l.v103 = (l.v103 as i64).wrapping_add(2_i64);
            l.v120 = (l.v120 as i64).wrapping_add(2_i64);
            return Some(if (l.v103 != ((l.v24 as i64).wrapping_add(l.v37))) { 293 } else { 318 });
        }
        318 => {
            return Some(319);
        }
        319 => {
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part8(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v104 = (((l.v226 as i64).wrapping_mul(((0.99_f64).to_bits() as i64))) as u64);
            l.v105 = 0_i64;
            return Some(if (((l.v226 as i64).wrapping_mul(((0.99_f64).to_bits() as i64))) < ((0.0_f64).to_bits() as i64)) { 322 } else { 323 });
        }
        322 => {
            l.v104 = (0_i64 as u64);
            return Some(323);
        }
        323 => {
            l.v106 = (-1_i64 as u64);
            return Some(if (((l.v226 as i64).wrapping_mul(((0.99_f64).to_bits() as i64))) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 324 } else { 325 });
        }
        324 => {
            l.v106 = ((l.v104 as i64) as u64);
            return Some(325);
        }
        325 => {
            l.v107 = (((l.v64 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if (((l.v64 as i64).wrapping_sub(1_i64)) < (l.v106 as i64)) { 326 } else { 327 });
        }
        326 => {
            l.v106 = (((l.v64 as i64).wrapping_sub(1_i64)) as u64);
            return Some(327);
        }
        327 => {
            l.v218 = ((l.v24 as i64).wrapping_add((8_i64.wrapping_mul((l.v106 as i64)))));
            l.v108 = (((if (({ let _d = 100_i64; if _d == 0 { 0_i64 } else { (l.v64 as i64).wrapping_div(_d) } }) == 0_i64) { 1_i64 } else { 0_i64 }).wrapping_add(({ let _d = 100_i64; if _d == 0 { 0_i64 } else { (l.v64 as i64).wrapping_div(_d) } }))) as u64);
            l.v109 = (((-0.0_f64).to_bits() as i64) as f64);
            return Some(328);
        }
        328 => {
            return Some(if ((-8_i64.wrapping_mul((l.v64 as i64))) == l.v105) { 329 } else { 331 });
        }
        329 => {
            return Some(332);
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v109 = (((l.v109 as i64).wrapping_add(((l.v24 as i64).wrapping_add((((8_i64.wrapping_mul((l.v64 as i64))).wrapping_sub(8_i64)).wrapping_add(l.v105)))))) as f64);
            l.v105 = (l.v105 as i64).wrapping_sub(8_i64);
            return Some(if ((l.v105.wrapping_add((8_i64.wrapping_mul((l.v108 as i64))))) != 0_i64) { 328 } else { 332 });
        }
        332 => {
            l.v110 = (({ let _d = (l.v108 as i64); if _d == 0 { 0_i64 } else { (l.v109 as i64).wrapping_div(_d) } }) as f64);
            l.v111 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v110 as i64) > ((0.0_f64).to_bits() as i64)) { 333 } else { 334 });
        }
        333 => {
            l.v111 = (({ let _d = (l.v110 as i64); if _d == 0 { 0_i64 } else { ((1000.0_f64).to_bits() as i64).wrapping_div(_d) } }) as f64);
            return Some(334);
        }
        334 => {
            l.v219 = ((l.v111 as i64) as f64);
            return Some(if ((l.v107 as i64) >= 3_i64) { 335 } else { 341 });
        }
        335 => {
            l.v114 = ((l.v94 as i64).wrapping_add(184_i64));
            l.v112 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v113 = 0_i64;
            return Some(336);
        }
        336 => {
            l.v112 = ((l.v114.wrapping_add(((l.v114.wrapping_sub(12_i64)).wrapping_add(((l.v114.wrapping_sub(24_i64)).wrapping_add(((l.v112 as i64).wrapping_add((l.v114.wrapping_sub(36_i64)))))))))) as f64);
            l.v113 = (l.v113 as i64).wrapping_add(4_i64);
            l.v114 = (l.v114 as i64).wrapping_add(48_i64);
            return Some(if (((l.v64 as i64) & 288230376151711740_i64) != l.v113) { 336 } else { 337 });
        }
        337 => {
            return Some(if (((l.v64 as i64) & 3_i64) == 0_i64) { 338 } else { 340 });
        }
        338 => {
            l.v211 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v112 as i64).wrapping_div(_d) } }) as f64);
            l.v117 = (((l.v64 as i64) & 3_i64) as u64);
            return Some(348);
        }
        339 => {
            return Some(340);
        }
        340 => {
            return Some(342);
        }
        341 => {
            l.v112 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v113 = 0_i64;
            return Some(342);
        }
        342 => {
            l.v115 = ((l.v94 as i64).wrapping_add(((48_i64.wrapping_mul(l.v113)).wrapping_add(40_i64))));
            l.v116 = 0_i64;
            return Some(343);
        }
        343 => {
            l.v112 = (((l.v112 as i64).wrapping_add((l.v115.wrapping_add(l.v116)))) as f64);
            l.v116 = (l.v116 as i64).wrapping_add(48_i64);
            return Some(if ((48_i64.wrapping_mul(((l.v64 as i64) & 3_i64))) != l.v116) { 343 } else { 344 });
        }
        344 => {
            l.v211 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v112 as i64).wrapping_div(_d) } }) as f64);
            l.v117 = (((l.v64 as i64) & 3_i64) as u64);
            return Some(if ((l.v107 as i64) < 3_i64) { 345 } else { 347 });
        }
        345 => {
            l.v118 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v119 = 0_i64;
            return Some(354);
        }
        346 => {
            return Some(347);
        }
        347 => {
            return Some(348);
        }
        348 => {
            l.v130 = ((l.v94 as i64).wrapping_add(176_i64));
            l.v118 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v119 = 0_i64;
            return Some(349);
        }
        349 => {
            l.v131 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v130.wrapping_sub(18_i64)), 0_i64]), 0_i64]) as i128);
            l.v132 = (((l.v118 as i64).wrapping_add(((_mm_unpackhi_pd(&[(l.v131 as i64), (l.v131 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v131 as i64).wrapping_add(0_i64)))))) as f64);
            l.v133 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v130.wrapping_sub(12_i64)), 0_i64]), 0_i64]) as i128);
            l.v134 = (((_mm_unpackhi_pd(&[(l.v133 as i64), (l.v133 as i64)]).wrapping_add(0_i64)).wrapping_add((((l.v133 as i64).wrapping_add(0_i64)).wrapping_add((l.v132 as i64))))) as f64);
            l.v135 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v130.wrapping_sub(6_i64)), 0_i64]), 0_i64]) as i128);
            let _ = (((l.v133 as i64).wrapping_add(0_i64)), ((_mm_unpackhi_pd(&[(l.v135 as i64), (l.v135 as i64)]).wrapping_add(0_i64)).wrapping_add((((l.v135 as i64).wrapping_add(0_i64)).wrapping_add((l.v134 as i64))))));
            l.v136 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[l.v130, 0_i64]), 0_i64]) as i128);
            l.v118 = (((_mm_unpackhi_pd(&[(l.v136 as i64), (l.v136 as i64)]).wrapping_add(0_i64)).wrapping_add((((l.v136 as i64).wrapping_add(0_i64)).wrapping_add(((l.v133 as i64).wrapping_add(0_i64)))))) as f64);
            l.v119 = (l.v119 as i64).wrapping_add(4_i64);
            l.v130 = (l.v130 as i64).wrapping_add(24_i64);
            return Some(if (((l.v64 as i64) & 288230376151711740_i64) != l.v119) { 349 } else { 350 });
        }
        350 => {
            return Some(if ((l.v117 as i64) == 0_i64) { 351 } else { 353 });
        }
        351 => {
            l.v212 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v118 as i64).wrapping_div(_d) } }) as f64);
            l.v139 = (((l.v64 as i64) & 3_i64) as u64);
            return Some(360);
        }
        352 => {
            return Some(353);
        }
        353 => {
            return Some(354);
        }
        354 => {
            l.v137 = ((l.v94 as i64).wrapping_add(((48_i64.wrapping_mul(l.v119)).wrapping_add(32_i64))));
            return Some(355);
        }
        355 => {
            l.v138 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[l.v137, 0_i64]), 0_i64]) as i128);
            l.v118 = (((l.v118 as i64).wrapping_add(((_mm_unpackhi_pd(&[(l.v138 as i64), (l.v138 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v138 as i64).wrapping_add(0_i64)))))) as f64);
            l.v137 = (l.v137 as i64).wrapping_add(6_i64);
            l.v117 = (l.v117 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v117 as i64) != 0_i64) { 355 } else { 356 });
        }
        356 => {
            l.v212 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v118 as i64).wrapping_div(_d) } }) as f64);
            l.v139 = (((l.v64 as i64) & 3_i64) as u64);
            return Some(if ((l.v107 as i64) < 3_i64) { 357 } else { 359 });
        }
        357 => {
            l.v140 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v141 = 0_i64;
            return Some(366);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part9(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5af260 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v142 = ((l.v94 as i64).wrapping_add(188_i64));
            l.v140 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v141 = 0_i64;
            return Some(361);
        }
        361 => {
            l.v140 = ((l.v142.wrapping_add(((l.v142.wrapping_sub(12_i64)).wrapping_add(((l.v142.wrapping_sub(24_i64)).wrapping_add(((l.v140 as i64).wrapping_add((l.v142.wrapping_sub(36_i64)))))))))) as f64);
            l.v141 = (l.v141 as i64).wrapping_add(4_i64);
            l.v142 = (l.v142 as i64).wrapping_add(48_i64);
            return Some(if (((l.v64 as i64) & 288230376151711740_i64) != l.v141) { 361 } else { 362 });
        }
        362 => {
            return Some(if ((l.v139 as i64) == 0_i64) { 363 } else { 365 });
        }
        363 => {
            l.v213 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v140 as i64).wrapping_div(_d) } }) as f64);
            l.v144 = (((l.v64 as i64) & 3_i64) as u64);
            return Some(372);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(366);
        }
        366 => {
            l.v143 = ((l.v94 as i64).wrapping_add(((48_i64.wrapping_mul(l.v141)).wrapping_add(44_i64))));
            return Some(367);
        }
        367 => {
            l.v140 = (((l.v140 as i64).wrapping_add(l.v143)) as f64);
            l.v143 = (l.v143 as i64).wrapping_add(12_i64);
            l.v139 = (l.v139 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v139 as i64) != 0_i64) { 367 } else { 368 });
        }
        368 => {
            l.v213 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v140 as i64).wrapping_div(_d) } }) as f64);
            l.v144 = (((l.v64 as i64) & 3_i64) as u64);
            return Some(if ((l.v107 as i64) < 3_i64) { 369 } else { 371 });
        }
        369 => {
            l.v145 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v146 = 0_i64;
            l.v76 = ((l.v208 as i64) as f64);
            return Some(378);
        }
        370 => {
            return Some(371);
        }
        371 => {
            return Some(372);
        }
        372 => {
            l.v76 = ((l.v208 as i64) as f64);
            l.v147 = ((l.v94 as i64).wrapping_add(152_i64));
            l.v145 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v146 = 0_i64;
            return Some(373);
        }
        373 => {
            l.v145 = (((l.v145 as i64).wrapping_add(((l.v147.wrapping_sub(18_i64)).wrapping_add(((l.v147.wrapping_sub(12_i64)).wrapping_add(((l.v147.wrapping_sub(6_i64)).wrapping_add(l.v147)))))))) as f64);
            l.v146 = (l.v146 as i64).wrapping_add(4_i64);
            l.v147 = (l.v147 as i64).wrapping_add(24_i64);
            return Some(if (((l.v64 as i64) & 288230376151711740_i64) != l.v146) { 373 } else { 374 });
        }
        374 => {
            return Some(if ((l.v144 as i64) == 0_i64) { 375 } else { 377 });
        }
        375 => {
            l.v214 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v145 as i64).wrapping_div(_d) } }) as f64);
            l.v149 = (((l.v64 as i64) & 3_i64) as u64);
            return Some(384);
        }
        376 => {
            return Some(377);
        }
        377 => {
            return Some(378);
        }
        378 => {
            l.v148 = ((l.v94 as i64).wrapping_add(((48_i64.wrapping_mul(l.v146)).wrapping_add(8_i64))));
            return Some(379);
        }
        379 => {
            l.v145 = (((l.v145 as i64).wrapping_add(l.v148)) as f64);
            l.v148 = (l.v148 as i64).wrapping_add(6_i64);
            l.v144 = (l.v144 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v144 as i64) != 0_i64) { 379 } else { 380 });
        }
        380 => {
            l.v214 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v145 as i64).wrapping_div(_d) } }) as f64);
            l.v149 = (((l.v64 as i64) & 3_i64) as u64);
            return Some(if ((l.v107 as i64) < 3_i64) { 381 } else { 383 });
        }
        381 => {
            l.v150 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v151 = 0_i64;
            return Some(390);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(384);
        }
        384 => {
            l.v152 = ((l.v94 as i64).wrapping_add(160_i64));
            l.v150 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v151 = 0_i64;
            return Some(385);
        }
        385 => {
            l.v150 = (((l.v150 as i64).wrapping_add(((l.v152.wrapping_sub(18_i64)).wrapping_add(((l.v152.wrapping_sub(12_i64)).wrapping_add(((l.v152.wrapping_sub(6_i64)).wrapping_add(l.v152)))))))) as f64);
            l.v151 = (l.v151 as i64).wrapping_add(4_i64);
            l.v152 = (l.v152 as i64).wrapping_add(24_i64);
            return Some(if (((l.v64 as i64) & 288230376151711740_i64) != l.v151) { 385 } else { 386 });
        }
        386 => {
            return Some(if ((l.v149 as i64) == 0_i64) { 387 } else { 389 });
        }
        387 => {
            l.v215 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v150 as i64).wrapping_div(_d) } }) as f64);
            l.v154 = (((l.v64 as i64) & 3_i64) as u64);
            return Some(474);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(390);
        }
        390 => {
            l.v153 = ((l.v94 as i64).wrapping_add(((48_i64.wrapping_mul(l.v151)).wrapping_add(16_i64))));
            return Some(391);
        }
        391 => {
            l.v150 = (((l.v150 as i64).wrapping_add(l.v153)) as f64);
            l.v153 = (l.v153 as i64).wrapping_add(6_i64);
            l.v149 = (l.v149 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v149 as i64) != 0_i64) { 391 } else { 392 });
        }
        392 => {
            l.v215 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v150 as i64).wrapping_div(_d) } }) as f64);
            l.v154 = (((l.v64 as i64) & 3_i64) as u64);
            return Some(if ((l.v107 as i64) < 3_i64) { 393 } else { 473 });
        }
        393 => {
            l.v155 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v156 = 0_i64;
            return Some(394);
        }
        394 => {
            l.v158 = ((l.v94 as i64).wrapping_add(((48_i64.wrapping_mul(l.v156)).wrapping_add(24_i64))));
            return Some(395);
        }
        395 => {
            l.v155 = (((l.v155 as i64).wrapping_add(l.v158)) as f64);
            l.v158 = (l.v158 as i64).wrapping_add(6_i64);
            l.v154 = (l.v154 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v154 as i64) != 0_i64) { 395 } else { 396 });
        }
        396 => {
            return Some(397);
        }
        397 => {
            l.v77 = (({ let _d = (l.v93 as i64); if _d == 0 { 0_i64 } else { (l.v155 as i64).wrapping_div(_d) } }) as f64);
            l.v63 = l.v192;
            l.v65 = l.v222;
            return Some(398);
        }
        398 => {
            l.v223 = ((l.v77 as i64) as f64);
            l.v224 = ((l.v64 as i64) as u64);
            l.v225 = (({ let _d = ((1000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v76 as i64).wrapping_div(_d) } }) as f64);
            let _ = sub_5af260(&[l.ptr, l.v63, l.v65, 92_i64, 0_i64, 2_i64]);
            l.v159 = (l.ptr.wrapping_add(1_i64));
            let _ = sub_5af260(&[l.v193, (l.ptr.wrapping_add(1_i64)), (l.v197 as i64), 34_i64, 0_i64, 2_i64]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 399 } else { 400 });
        }
        399 => {
            let _ = free(&[l.v159]);
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part10(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1841720 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 401 } else { 464 });
        }
        401 => {
            let _ = sub_220730(&[0_i64]);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 402 } else { 463 });
        }
        402 => {
            return Some(403);
        }
        403 => {
            l.v37 = 0_i64;
            l.v188 = ((l.v64 as i64) as u64);
            return Some(if (0_i64 != 0_i64) { 404 } else { 411 });
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v161 = 0_i64;
            return Some(if ((l.v37 == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 406 } else { 409 });
        }
        406 => {
            return Some(if (sub_220540(&[l.v160]) == 0_i64) { 407 } else { 408 });
        }
        407 => {
            let _ = (0_i64, 1_i64);
            return Some(408);
        }
        408 => {
            l.v161 = 0_i64;
            return Some(409);
        }
        409 => {
            return Some(459);
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v35 = 0_i64;
            return Some(if (0_i64 != 0_i64) { 413 } else { 417 });
        }
        413 => {
            l.v168 = (0_i64.wrapping_add(1_i64));
            l.v169 = malloc(&[0_i64]);
            return Some(if (l.v169 == 0_i64) { 414 } else { 416 });
        }
        414 => {
            return Some(223);
        }
        415 => {
            return Some(416);
        }
        416 => {
            l.v170 = l.v168;
            l.v171 = l.v169;
            let _ = memcpy(&[l.v169, l.v170, l.v35]);
            l.v161 = l.v171;
            return Some(418);
        }
        417 => {
            l.v161 = (0_i64.wrapping_add(1_i64));
            return Some(418);
        }
        418 => {
            return Some(if ((l.v37 == 0_i64) && ((0_i64 & 9223372036854775807_i64) != 0_i64)) { 419 } else { 422 });
        }
        419 => {
            l.v175 = l.v161;
            l.v176 = (sub_220540(&[l.v160]) as i8);
            l.v161 = l.v175;
            return Some(if ((l.v176 as i64) == 0_i64) { 420 } else { 421 });
        }
        420 => {
            let _ = (0_i64, 1_i64);
            return Some(421);
        }
        421 => {
            return Some(422);
        }
        422 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 423 } else { 454 });
        }
        423 => {
            l.v172 = l.v161;
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            l.v161 = l.v172;
            return Some(if (l.v35 != -1_i64) { 424 } else { 453 });
        }
        424 => {
            return Some(425);
        }
        425 => {
            return Some(if (l.v35 != 0_i64) { 426 } else { 445 });
        }
        426 => {
            return Some(427);
        }
        427 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v35);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v161);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v35);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v217 as i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v197 as i64), (l.v219 as i64));
            let _ = (((l.v197 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(0_i64)), l.v218);
            let _ = ((l.v198.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(2_i64)), (l.v211 as i64));
            let _ = ((l.v198.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(4_i64)), (l.v212 as i64));
            let _ = ((l.v198.wrapping_add(5_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v213 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v214 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(4_i64)), (l.v215 as i64));
            let _ = ((0_i64.wrapping_add(5_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(6_i64)), (l.v223 as i64));
            let _ = ((0_i64.wrapping_add(7_i64)), 0_i64);
            l.v200 = (l.v224 as i64);
            let _ = (0_i64, 0_i64);
            l.v202 = (l.v225 as i64);
            let _ = (0_i64, 0_i64);
            l.v204 = l.v193;
            let _ = (0_i64, 0_i64);
            l.v206 = 0_i64;
            let _ = (0_i64, 0_i64);
            let _ = sub_30d440(&[l.v210, 0_i64, l.ptr]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 428 } else { 429 });
        }
        428 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(429);
        }
        429 => {
            return Some(if ((l.v193.wrapping_add(0_i64)) != 0_i64) { 430 } else { 431 });
        }
        430 => {
            let _ = free(&[(l.v193.wrapping_add(1_i64))]);
            return Some(431);
        }
        431 => {
            return Some(if ((l.v188 as i64) != 0_i64) { 432 } else { 433 });
        }
        432 => {
            let _ = free(&[(l.v24 as i64)]);
            return Some(433);
        }
        433 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v210);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_1841720(&[0_i64, l.ptr]);
            return Some(if (0_i64 >= 3_i64) { 434 } else { 439 });
        }
        434 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v210);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(2_i64)), 3_i64);
            let _ = ((l.v198.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v198.wrapping_add(4_i64)), 12_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            l.v197 = (12_i64 as i128);
            let _ = ((l.v198.wrapping_add(0_i64)), 33671385_i64);
            let _ = ((l.v198.wrapping_add(1_i64)), 29_i64);
            let _ = ((l.v198.wrapping_add(5_i64)), 6193342840833_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 435 } else { 436 });
        }
        435 => {
            let _ = (0_i64, 0_i64);
            return Some(436);
        }
        436 => {
            l.v174 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 437 } else { 438 });
        }
        437 => {
            l.v174 = 0_i64;
            return Some(438);
        }
        438 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [l.v174, l.ptr]); 0_i64 });
            return Some(439);
        }
        439 => {
            let _ = ((l.v197 as i64), (l.v210.wrapping_add(16_i64)));
            let _ = (l.ptr, l.v210);
            l.v24 = (9223372036854775807_i64 as u64);
            return Some(if ((l.a1.wrapping_add(85112_i64)) > 0_i64) { 440 } else { 441 });
        }
        _ => None,
    }
}

// split-helper 12/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part11(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_604110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8129a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            let _ = free(&[(0_i64.wrapping_add(l.a1))]);
            return Some(441);
        }
        441 => {
            let _ = ((l.a1.wrapping_add(85128_i64)), (l.v197 as i64));
            let _ = ((l.a1.wrapping_add(85112_i64)), l.ptr);
            l.a2 = l.v209;
            return Some(if ((l.a1.wrapping_add(83376_i64)) == -1_i64) { 442 } else { 443 });
        }
        442 => {
            let _ = sub_604110(&[l.v209]);
            return Some(443);
        }
        443 => {
            l.v11 = ((l.v178 as i64) as f64);
            l.v4 = (((((l.v4 as i64) >> 8) << 8) | (((l.v216 as i64) as u8) as i64)));
            return Some(73);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(446);
        }
        446 => {
            l.v35 = 0_i64;
            l.v161 = malloc(&[4_i64]);
            return Some(if (l.v161 == 0_i64) { 447 } else { 451 });
        }
        447 => {
            return Some(448);
        }
        448 => {
            let _ = sub_16c973(&[1_i64, 4_i64]);
            return Some(449);
        }
        449 => {
            l.v177 = (sub_16c973(&[8_i64, l.v37]) as f64);
            let _ = sub_8129a0(&[(l.v177 as i64)]);
            return None;
        }
        450 => {
            return Some(451);
        }
        451 => {
            let _ = (l.v161, 1819047278_i64);
            return Some(427);
        }
        452 => {
            return Some(453);
        }
        453 => {
            return Some(458);
        }
        454 => {
            return Some(if (l.v35 != -1_i64) { 455 } else { 457 });
        }
        455 => {
            return Some(425);
        }
        456 => {
            return Some(457);
        }
        457 => {
            return Some(458);
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(if (_InterlockedExchange(&[l.v161, 0_i64]) == 2_i64) { 460 } else { 461 });
        }
        460 => {
            let _ = syscall(&[202_i64, l.v161, 129_i64, 1_i64]);
            return Some(461);
        }
        461 => {
            return Some(446);
        }
        462 => {
            return Some(463);
        }
        463 => {
            return Some(468);
        }
        464 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 465 } else { 467 });
        }
        465 => {
            return Some(403);
        }
        466 => {
            return Some(467);
        }
        467 => {
            return Some(468);
        }
        468 => {
            l.v167 = (sub_220540(&[l.v160]) as u32);
            l.v37 = (l.v167 as i64);
            l.v37 = (((((l.v37 as i64) >> 8) << 8) | ((((l.v167 as i64) ^ 1_i64) as u8) as i64)));
            l.v188 = ((l.v64 as i64) as u64);
            return Some(if (0_i64 != 0_i64) { 469 } else { 471 });
        }
        469 => {
            return Some(405);
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(412);
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(474);
        }
        474 => {
            l.v157 = ((l.v94 as i64).wrapping_add(168_i64));
            l.v155 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v156 = 0_i64;
            return Some(475);
        }
        475 => {
            l.v155 = (((l.v155 as i64).wrapping_add(((l.v157.wrapping_sub(18_i64)).wrapping_add(((l.v157.wrapping_sub(12_i64)).wrapping_add(((l.v157.wrapping_sub(6_i64)).wrapping_add(l.v157)))))))) as f64);
            l.v156 = (l.v156 as i64).wrapping_add(4_i64);
            l.v157 = (l.v157 as i64).wrapping_add(24_i64);
            return Some(if (((l.v64 as i64) & 288230376151711740_i64) != l.v156) { 475 } else { 476 });
        }
        476 => {
            return Some(if ((l.v154 as i64) == 0_i64) { 477 } else { 479 });
        }
        477 => {
            return Some(397);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(394);
        }
        _ => None,
    }
}

// split-helper 13/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part12(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchange = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68380 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let syscall = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            return Some(483);
        }
        482 => {
            l.v67 = (((-0.0_f64).to_bits() as i64) as f64);
            l.v68 = 0_i64;
            return Some(483);
        }
        483 => {
            l.v80 = ((l.a1.wrapping_add(84032_i64)).wrapping_add((48_i64.wrapping_mul(l.v68))));
            l.v81 = 0_i64;
            return Some(484);
        }
        484 => {
            l.v67 = (((l.v67 as i64).wrapping_add((l.v80.wrapping_add(l.v81)))) as f64);
            l.v81 = (l.v81 as i64).wrapping_add(48_i64);
            return Some(if ((48_i64.wrapping_mul(((l.v64 as i64) & 3_i64))) != l.v81) { 484 } else { 485 });
        }
        485 => {
            return Some(260);
        }
        486 => {
            return Some(487);
        }
        487 => {
            let _ = ((l.v16 as i64), (sub_b68380(&[l.v10]).wrapping_sub((0_i64.wrapping_add(l.a1)))));
            return Some(if (_InterlockedCompareExchange(&[0_i64, 1_i64, 0_i64]) != 0_i64) { 488 } else { 492 });
        }
        488 => {
            l.v182 = (l.v16 as i64);
            let _ = sub_220730(&[0_i64]);
            let _ = ((l.v16 as i64), l.v182);
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 489 } else { 491 });
        }
        489 => {
            return Some(494);
        }
        490 => {
            return Some(491);
        }
        491 => {
            return Some(520);
        }
        492 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) == 0_i64) { 493 } else { 519 });
        }
        493 => {
            return Some(494);
        }
        494 => {
            l.v29 = (0_i64 as i8);
            let _ = ((l.v15 as i64), 0_i64);
            return Some(495);
        }
        495 => {
            return Some(if ((0_i64 & 9223372036854775807_i64) != 0_i64) { 496 } else { 499 });
        }
        496 => {
            l.v192 = (l.v15 as i64);
            l.v189 = (l.v16 as i64);
            return Some(if (sub_220540(&[l.v10]) == 0_i64) { 497 } else { 498 });
        }
        497 => {
            let _ = (0_i64, 1_i64);
            return Some(498);
        }
        498 => {
            l.v24 = (9223372036854775807_i64 as u64);
            let _ = ((l.v16 as i64), l.v189);
            let _ = ((l.v15 as i64), l.v192);
            return Some(499);
        }
        499 => {
            return Some(500);
        }
        500 => {
            return Some(if (_InterlockedExchange(&[0_i64, 0_i64]) == 2_i64) { 501 } else { 510 });
        }
        501 => {
            l.v184 = (l.v16 as i64);
            l.v192 = (l.v15 as i64);
            let _ = syscall(&[202_i64, 0_i64, 129_i64, 1_i64]);
            let _ = ((l.v15 as i64), l.v192);
            let _ = ((l.v16 as i64), l.v184);
            return Some(if (((l.v29 as i64) & 1_i64) == 0_i64) { 502 } else { 509 });
        }
        502 => {
            return Some(503);
        }
        503 => {
            let _ = ((l.v15 as i64), 0_i64);
            return Some(if ((l.v16 as i64) < ((0.0_f64).to_bits() as i64)) { 504 } else { 506 });
        }
        504 => {
            return Some(46);
        }
        505 => {
            return Some(506);
        }
        506 => {
            return Some(507);
        }
        507 => {
            let _ = ((l.a1.wrapping_add(84056_i64)), 1_i64);
            return Some(46);
        }
        508 => {
            return Some(509);
        }
        509 => {
            return Some(514);
        }
        510 => {
            return Some(if (((l.v29 as i64) & 1_i64) == 0_i64) { 511 } else { 513 });
        }
        511 => {
            return Some(503);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(514);
        }
        514 => {
            return Some(if ((l.v16 as i64) < (l.v15 as i64)) { 515 } else { 517 });
        }
        515 => {
            return Some(46);
        }
        516 => {
            return Some(517);
        }
        517 => {
            return Some(507);
        }
        518 => {
            return Some(519);
        }
        519 => {
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/14 | addr=0x810470 | source=crates/kr-app/src/play/flow.rs:1233 | blocks=520..526
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_810470_part13(l: &mut Locals810470, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_220540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v183 = (l.v16 as i64);
            l.v30 = (sub_220540(&[l.v10]) as i8);
            let _ = ((l.v16 as i64), l.v183);
            l.v29 = (0_i64 as i8);
            let _ = ((l.v15 as i64), 0_i64);
            return Some(if ((l.v30 as i64) == 0_i64) { 521 } else { 523 });
        }
        521 => {
            return Some(500);
        }
        522 => {
            return Some(523);
        }
        523 => {
            return Some(495);
        }
        524 => {
            return Some(525);
        }
        525 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x810470 | size=9508B | source=crates/kr-app/src/play/flow.rs:1233
// attributed_module=kr_app::play::bench | attr_crate=kr-app | attr_source=crates/kr-app/src/play/bench.rs:248 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_810470(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: f64) {
    let mut l = Locals810470 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0.0_f64,
        v103: 0_i64,
        v104: 0_u64,
        v105: 0_i64,
        v106: 0_u64,
        v107: 0_u64,
        v108: 0_u64,
        v109: 0.0_f64,
        v11: 0.0_f64,
        v110: 0.0_f64,
        v111: 0.0_f64,
        v112: 0.0_f64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_u64,
        v118: 0.0_f64,
        v119: 0_i64,
        v12: 0_u32,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0.0_f64,
        v123: 0.0_f64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0.0_f64,
        v128: 0.0_f64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i128,
        v132: 0.0_f64,
        v133: 0_i128,
        v134: 0.0_f64,
        v135: 0_i128,
        v136: 0_i128,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_u64,
        v14: 0_u32,
        v140: 0.0_f64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_u64,
        v145: 0.0_f64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_u64,
        v15: 0_i128,
        v150: 0.0_f64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_u64,
        v155: 0.0_f64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_i128,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i8,
        v163: 0_i8,
        v164: 0_i8,
        v165: 0_i64,
        v166: 0.0_f64,
        v167: 0_u32,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i8,
        v177: 0.0_f64,
        v178: 0.0_f64,
        v179: 0.0_f64,
        v18: 0_i64,
        v180: 0.0_f64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0.0_f64,
        v186: 0.0_f64,
        v187: 0.0_f64,
        v188: 0_u64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0.0_f64,
        v191: 0_i8,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v197: 0_i128,
        v198: 0_i64,
        v20: 0_i64,
        v200: 0_i64,
        v202: 0_i64,
        v204: 0_i64,
        v206: 0_i64,
        v208: 0.0_f64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0.0_f64,
        v212: 0.0_f64,
        v213: 0.0_f64,
        v214: 0.0_f64,
        v215: 0.0_f64,
        v216: 0_i32,
        v217: 0.0_f64,
        v218: 0_i64,
        v219: 0.0_f64,
        v22: 0_i64,
        v221: 0_i128,
        v222: 0_i64,
        v223: 0.0_f64,
        v224: 0_u64,
        v225: 0.0_f64,
        v226: 0_i128,
        v23: false,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i8,
        v30: 0_i8,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i8,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0.0_f64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0.0_f64,
        v44: 0_i32,
        v45: 0_i64,
        v46: 0_i32,
        v47: 0.0_f64,
        v48: 0_i128,
        v49: 0_i32,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0.0_f64,
        v58: 0.0_f64,
        v59: 0.0_f64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_i64,
        v66: 0.0_f64,
        v67: 0.0_f64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i32,
        v70: 0_i64,
        v71: 0_i32,
        v72: 0.0_f64,
        v73: 0.0_f64,
        v74: 0.0_f64,
        v75: false,
        v76: 0.0_f64,
        v77: 0.0_f64,
        v78: 0_i128,
        v79: 0_i64,
        v8: 0.0_f64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_u64,
        v83: 0.0_f64,
        v84: 0_i128,
        v85: 0_i64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0_i128,
        v89: 0_i128,
        v90: 0.0_f64,
        v91: 0.0_f64,
        v92: 0.0_f64,
        v93: 0.0_f64,
        v94: 0_u64,
        v95: 0_u64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_810470_part0(&mut l, _pc),
            1 => sub_810470_part1(&mut l, _pc),
            2 => sub_810470_part2(&mut l, _pc),
            3 => sub_810470_part3(&mut l, _pc),
            4 => sub_810470_part4(&mut l, _pc),
            5 => sub_810470_part5(&mut l, _pc),
            6 => sub_810470_part6(&mut l, _pc),
            7 => sub_810470_part7(&mut l, _pc),
            8 => sub_810470_part8(&mut l, _pc),
            9 => sub_810470_part9(&mut l, _pc),
            10 => sub_810470_part10(&mut l, _pc),
            11 => sub_810470_part11(&mut l, _pc),
            12 => sub_810470_part12(&mut l, _pc),
            13 => sub_810470_part13(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=1152 | chunks=29
#[allow(dead_code)]
struct Locals898E40 {
    a1: u64,
    a2: i64,
    a3: u64,
    a4: f64,
    i: u64,
    ii: i64,
    j: i64,
    jj: i64,
    k: i64,
    kk: u64,
    m: i64,
    n: i64,
    size: u64,
    src: i64,
    srca: i64,
    srcb: i64,
    srcc: i64,
    srcd: i64,
    srce: i64,
    srcf: i64,
    srcg: i64,
    srch: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i8,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: i64,
    v110: i8,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: u64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: u64,
    v130: i64,
    v131: u64,
    v132: i64,
    v133: i32,
    v134: i8,
    v135: i64,
    v136: u64,
    v137: u64,
    v138: i64,
    v139: i8,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v146: i128,
    v147: i64,
    v148: i32,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i32,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i32,
    v159: i64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: u64,
    v164: i64,
    v165: u8,
    v166: u64,
    v167: u64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: u64,
    v174: u64,
    v175: i64,
    v176: i32,
    v177: i8,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: i8,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: i64,
    v19: i64,
    v190: i64,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: u64,
    v197: u64,
    v198: i64,
    v199: i32,
    v20: i64,
    v200: i8,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: i64,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i8,
    v214: i64,
    v215: f64,
    v216: i64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: u64,
    v221: u64,
    v222: i64,
    v223: i32,
    v224: i8,
    v225: i64,
    v226: i64,
    v227: i64,
    v228: i64,
    v229: i64,
    v23: u64,
    v230: i64,
    v231: i64,
    v232: i64,
    v233: i64,
    v234: i128,
    v235: i64,
    v236: i64,
    v238: i64,
    v239: i64,
    v24: i64,
    v240: i64,
    v241: i64,
    v242: u64,
    v243: u64,
    v244: i64,
    v245: i32,
    v246: u8,
    v247: i64,
    v248: i64,
    v25: i64,
    v250: i64,
    v251: f64,
    v252: bool,
    v253: i128,
    v254: i64,
    v255: i64,
    v256: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: u64,
    v263: u64,
    v264: i64,
    v265: i32,
    v266: u8,
    v267: i64,
    v268: i64,
    v269: f64,
    v27: i64,
    v270: i128,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i8,
    v277: i64,
    v278: i64,
    v279: u64,
    v28: i128,
    v280: u64,
    v281: i64,
    v282: i64,
    v283: i8,
    v284: i64,
    v285: u64,
    v286: i64,
    v287: i64,
    v288: i64,
    v289: i64,
    v29: i64,
    v290: i8,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i8,
    v296: i64,
    v297: i64,
    v298: i64,
    v299: i64,
    v30: u64,
    v300: i64,
    v301: i128,
    v302: u64,
    v303: i64,
    v304: i128,
    v305: u64,
    v306: i64,
    v307: i128,
    v308: u64,
    v309: i64,
    v31: i64,
    v310: i128,
    v311: u64,
    v312: i64,
    v313: i128,
    v314: u64,
    v315: i64,
    v316: i64,
    v317: i64,
    v318: i64,
    v319: i64,
    v32: u64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: i64,
    v331: i64,
    v332: i64,
    v333: i64,
    v334: i64,
    v335: i64,
    v336: i64,
    v337: i64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v349: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v357: i64,
    v358: i64,
    v359: i64,
    v360: i64,
    v361: i64,
    v362: i64,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i64,
    v370: i64,
    v371: i64,
    v372: i64,
    v373: i64,
    v374: i64,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: i64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: i64,
    v386: i64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: i8,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: u64,
    v397: u64,
    v398: i8,
    v399: i64,
    v4: i64,
    v40: bool,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: i64,
    v404: i64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: i64,
    v410: i64,
    v411: i64,
    v412: u64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v419: i64,
    v42: i64,
    v420: i64,
    v43: i64,
    v430: i64,
    v431: i64,
    v434: i128,
    v435: i128,
    v436: i64,
    v437: u64,
    v438: i8,
    v439: i64,
    v44: i128,
    v440: i64,
    v441: i64,
    v443: i64,
    v444: i64,
    v445: i64,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i64,
    v451: i128,
    v452: i128,
    v453: i64,
    v454: i64,
    v456: i64,
    v457: i64,
    v458: i64,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i128,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i128,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: u64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: i64,
    v49: i64,
    v5: u64,
    v50: i64,
    v51: i64,
    v52: u64,
    v53: i64,
    v54: i64,
    v55: i128,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: u64,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: u64,
    v68: i64,
    v69: i64,
    v7: u64,
    v70: i64,
    v71: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: i64,
    v8: u64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: f64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i128,
    v95: u64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: u64,
}

// split-helper 1/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part0(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_604170 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afdcf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b05990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            // __m256i v432;
            // __m256i v433;
            // __m256i v442;
            // __m256i ptr;
            l.v7 = (-9223372036854775808_i64 as u64);
            l.v8 = (11_i64 as u64);
            return Some(if ((l.a3 as i64) < 0_i64) { 1 } else { 2 });
        }
        1 => {
            l.v8 = (((l.a3 as i64) ^ -9223372036854775808_i64) as u64);
            return Some(2);
        }
        2 => {
            l.v9 = (l.a1 as i64);
            return Some(match (l.v8 as i64) {
                0_i64 => 4, /* unrecovered variant at 0x898e40 */
                _ => 1151, /* unrecovered default arm at 0x898e40 */
            });
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v66 = (((l.a1 as i64).wrapping_add(43712_i64)) as u64);
            return Some(if (((l.v9.wrapping_add(12073_i64)) != 0_i64) || (((l.v9.wrapping_add(12075_i64)) != 0_i64) || ((l.v9.wrapping_add(52517_i64)) == 0_i64))) { 5 } else { 8 });
        }
        5 => {
            let _ = ((l.v9.wrapping_add(50992_i64)), (l.v9.wrapping_add(84480_i64)));
            return Some(if ((l.v9.wrapping_add(52514_i64)) != 0_i64) { 6 } else { 7 });
        }
        6 => {
            let _ = ((l.v9.wrapping_add(52514_i64)), 0_i64);
            return Some(7);
        }
        7 => {
            let _ = sub_b05990(&[(l.v66 as i64), 1_i64]);
            return Some(9);
        }
        8 => {
            let _ = sub_afdcf0(&[(l.v66 as i64), 1_i64]);
            return Some(9);
        }
        9 => {
            return None;
        }
        10 => {
            return Some(11);
        }
        11 => {
            let _ = (((l.a1 as i64).wrapping_add(57408_i64)), ((l.a3 as i64).wrapping_add(8_i64)));
            return None;
        }
        12 => {
            return Some(13);
        }
        13 => {
            return None;
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v10 = (l.a2.wrapping_add(1160_i64));
            return Some(if (l.v10 == (l.a2.wrapping_add(1144_i64))) { 16 } else { 17 });
        }
        16 => {
            l.v207 = l.a2;
            let _ = sub_18c310(&[(l.a2.wrapping_add(1144_i64))]);
            l.a2 = l.v207;
            return Some(17);
        }
        17 => {
            l.v64 = (l.a2.wrapping_add(1152_i64));
            l.v65 = (l.v10.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v64.wrapping_add(l.v65)), -9223372036854775808_i64);
            let _ = ((l.v64.wrapping_add((l.v65.wrapping_add(8_i64)))), 1_i64);
            return Some(1051);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v10 = (l.a2.wrapping_add(1160_i64));
            return Some(if (l.v10 == (l.a2.wrapping_add(1144_i64))) { 20 } else { 21 });
        }
        20 => {
            l.v205 = l.a2;
            let _ = sub_18c310(&[(l.a2.wrapping_add(1144_i64))]);
            l.a2 = l.v205;
            return Some(21);
        }
        21 => {
            l.v48 = (l.a2.wrapping_add(1152_i64));
            l.v49 = (l.v10.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v48.wrapping_add(l.v49)), -9223372036854775808_i64);
            let _ = ((l.v48.wrapping_add((l.v49.wrapping_add(8_i64)))), 0_i64);
            return Some(1051);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v10 = (l.a2.wrapping_add(1160_i64));
            return Some(if (l.v10 == (l.a2.wrapping_add(1144_i64))) { 25 } else { 26 });
        }
        25 => {
            l.v185 = l.a2;
            let _ = sub_18c310(&[(l.a2.wrapping_add(1144_i64))]);
            l.a2 = l.v185;
            return Some(26);
        }
        26 => {
            l.v11 = (l.a2.wrapping_add(1152_i64));
            l.v12 = (l.v10.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v11.wrapping_add(l.v12)), -9223372036854775807_i64);
            let _ = ((l.v11.wrapping_add((l.v12.wrapping_add(8_i64)))), 1_i64);
            return Some(1051);
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v10 = (l.a2.wrapping_add(1160_i64));
            return Some(if (l.v10 == (l.a2.wrapping_add(1144_i64))) { 29 } else { 30 });
        }
        29 => {
            l.v206 = l.a2;
            let _ = sub_18c310(&[(l.a2.wrapping_add(1144_i64))]);
            l.a2 = l.v206;
            return Some(30);
        }
        30 => {
            l.v59 = (l.a2.wrapping_add(1152_i64));
            l.v60 = (l.v10.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v59.wrapping_add(l.v60)), -9223372036854775807_i64);
            let _ = ((l.v59.wrapping_add((l.v60.wrapping_add(8_i64)))), 0_i64);
            return Some(1051);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v73 = ((l.a3 as i64).wrapping_add(16_i64));
            l.v74 = ((l.a3 as i64).wrapping_add(8_i64));
            let _ = sub_604170(&[l.a2, l.v73, ((l.a3 as i64).wrapping_add(24_i64)), 0_i64]);
            return Some(if (l.v74 != 0_i64) { 33 } else { 34 });
        }
        33 => {
            let _ = free(&[l.v73]);
            return Some(34);
        }
        34 => {
            return None;
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v45 = ((l.a3 as i64).wrapping_add(8_i64));
            l.v10 = (l.a2.wrapping_add(1160_i64));
            return Some(if (l.v10 == (l.a2.wrapping_add(1144_i64))) { 37 } else { 38 });
        }
        37 => {
            l.v203 = l.a2;
            l.v204 = l.v45;
            let _ = sub_18c310(&[(l.a2.wrapping_add(1144_i64))]);
            l.v45 = l.v204;
            l.a2 = l.v203;
            return Some(38);
        }
        38 => {
            l.v46 = (l.a2.wrapping_add(1152_i64));
            l.v47 = (l.v10.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v46.wrapping_add(l.v47)), -9223372036854775799_i64);
            let _ = ((l.v46.wrapping_add((l.v47.wrapping_add(8_i64)))), _mm_loadu_si128(&[l.v45]));
            let _ = ((l.v46.wrapping_add((l.v47.wrapping_add(24_i64)))), ((l.v45.wrapping_add(1_i64)).wrapping_add(0_i64)));
            return Some(1051);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part1(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1aa8c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_220520 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e7af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_88c190 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f24cb2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f384e2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_f24cb2(&[((l.a1 as i64).wrapping_add(19888_i64))]);
            return None;
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = sub_f384e2(&[((l.a1 as i64).wrapping_add(19888_i64)), (l.a3 as i64), ((l.a3 as i64).wrapping_add(24_i64)), ((l.a3 as i64).wrapping_add(48_i64))]);
            return None;
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v31 = ((l.a1 as i64).wrapping_add(20824_i64));
            let _ = (((l.a1 as i64).wrapping_add(20824_i64)), (l.v31.wrapping_add(1_i64)));
            l.v32 = ((l.a1 as i64) as u64);
            l.v33 = sub_88c190(&[((l.a1 as i64).wrapping_add(20728_i64)), l.v31, 1_i64, 0_i64]);
            return Some(if (l.v33 != 0_i64) { 45 } else { 50 });
        }
        45 => {
            l.v35 = l.v33;
            let _ = (0_i64, l.v34);
            return Some(if (l.v34 != 0_i64) { 46 } else { 47 });
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 48 } else { 49 });
        }
        48 => {
            let _ = free(&[l.v35]);
            return Some(49);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v37 = ((l.v32 as i64).wrapping_add(20640_i64));
            l.v38 = ((l.v32 as i64).wrapping_add(20648_i64));
            return Some(if (l.v37 != 0_i64) { 51 } else { 61 });
        }
        51 => {
            return Some(if (l.v37 == 1_i64) { 52 } else { 57 });
        }
        52 => {
            return Some(if (_InterlockedIncrement64(&[(l.v38.wrapping_add(48_i64))]) > 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(66);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = sub_220520(&[]);
            return Some(57);
        }
        57 => {
            l.v117 = _InterlockedIncrement64(&[(l.v38.wrapping_add(14_i64))]);
            return Some(if ((((if (l.v117 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[l.v37, 1_i64])) | (if (l.v117 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 58 } else { 60 });
        }
        58 => {
            return Some(56);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(65);
        }
        61 => {
            return Some(if (_InterlockedIncrement64(&[(l.v38.wrapping_add(64_i64))]) <= 0_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(56);
        }
        63 => {
            return Some(64);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(if (0_i64 != 2_i64) { 67 } else { 68 });
        }
        67 => {
            let _ = sub_1aa8c0(&[]);
            return Some(68);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v39 = _InterlockedExchangeAdd64(&[0_i64, 1_i64]);
            return Some(if (l.v39 == 0_i64) { 69 } else { 70 });
        }
        70 => {
            l.v40 = (__OFSUB__(&[0_i64, 1_i64]) != 0_i64);
            return Some(if (0_i64 == 1_i64) { 71 } else { 94 });
        }
        71 => {
            l.v41 = 0_i64;
            l.v42 = _InterlockedIncrement64(&[0_i64]);
            return Some(if (!((((if (l.v42 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v40 as i64)) | (if (l.v42 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 72 } else { 92 });
        }
        72 => {
            l.v43 = (l.v41.wrapping_add(98_i64));
            return Some(if (l.v43 == 0_i64) { 73 } else { 88 });
        }
        73 => {
            l.v44 = (0_i64 as i128);
            return Some(74);
        }
        74 => {
            let _ = (l.v430, (l.v44 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v148 = (posix_memalign(&[0_i64, 128_i64, 4352_i64]) as i32);
            l.v149 = 0_i64;
            l.v150 = (0_i64.wrapping_add(0_i64));
            return Some(if ((l.v148 as i64) == 0_i64) { 75 } else { 76 });
        }
        75 => {
            l.v149 = (0_i64.wrapping_add(0_i64));
            return Some(76);
        }
        76 => {
            return Some(if (l.v149 != 0_i64) { 77 } else { 86 });
        }
        77 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 204_i64);
            let _ = ((l.v150.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v150.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v150.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v150.wrapping_add(32_i64)), l.v41);
            let _ = ((l.v150.wrapping_add(40_i64)), l.v39);
            let _ = ((l.v150.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v150.wrapping_add(56_i64)), l.v37);
            let _ = ((l.v150.wrapping_add(64_i64)), l.v38);
            let _ = ((l.v150.wrapping_add(2128_i64)), 0_i64);
            let _ = ((l.v150.wrapping_add(2136_i64)), l.v31);
            let _ = ((l.v150.wrapping_add(4208_i64)), 0_i64);
            let _ = ((l.v150.wrapping_add(4216_i64)), 0_i64);
            let _ = ((l.v150.wrapping_add(4232_i64)), 0_i64);
            let _ = ((l.v150.wrapping_add(4248_i64)), _mm_load_si128(&[l.v430]));
            l.v151 = sub_5e7af0(&[(l.v41.wrapping_add(62_i64)), l.v150]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v39);
            l.v152 = (l.v41.wrapping_add(96_i64));
            return Some(if (l.v152 != 0_i64) { 78 } else { 79 });
        }
        78 => {
            let _ = ({ let _ = (l.v152.wrapping_add((((((l.v41.wrapping_add(97_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(79);
        }
        79 => {
            return Some(if (l.v151 != 0_i64) { 80 } else { 81 });
        }
        _ => None,
    }
}

// split-helper 3/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part2(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let posix_memalign = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_19d2530 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d4920 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e7af0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b48550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eef81c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_f37436 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_19d2530(&[(l.v41.wrapping_add(16_i64)), l.v151, 0_i64]);
            return Some(81);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(if (_InterlockedCompareExchange64(&[l.v149, 132_i64, 204_i64]) != 204_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = l.v149;
            return Some(84);
        }
        84 => {
            return None;
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(113);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(if (_InterlockedIncrement64(&[l.v43]) > 0_i64) { 89 } else { 91 });
        }
        89 => {
            l.v44 = ((l.v41.wrapping_add(49_i64)) as i128);
            return Some(74);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            return Some(93);
        }
        93 => {
            let _ = BUG(&[]);
            return Some(94);
        }
        94 => {
            l.v91 = 0_i64;
            l.v92 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v92 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v40 as i64)) | (if (l.v92 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(93);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v93 = (l.v91.wrapping_add(66_i64));
            return Some(if (l.v93 != 0_i64) { 98 } else { 102 });
        }
        98 => {
            return Some(if (_InterlockedIncrement64(&[l.v93]) <= 0_i64) { 99 } else { 101 });
        }
        99 => {
            return Some(93);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v94 = ((l.v91.wrapping_add(33_i64)) as i128);
            return Some(103);
        }
        102 => {
            l.v94 = (0_i64 as i128);
            return Some(103);
        }
        103 => {
            let _ = (l.v430, (l.v94 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v153 = (posix_memalign(&[0_i64, 128_i64, 4352_i64]) as i32);
            l.v149 = 0_i64;
            l.v154 = (0_i64.wrapping_add(0_i64));
            return Some(if ((l.v153 as i64) == 0_i64) { 104 } else { 105 });
        }
        104 => {
            l.v149 = (0_i64.wrapping_add(0_i64));
            return Some(105);
        }
        105 => {
            return Some(if (l.v149 != 0_i64) { 106 } else { 112 });
        }
        106 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 204_i64);
            let _ = ((l.v154.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v154.wrapping_add(16_i64)), 0_i64);
            let _ = ((l.v154.wrapping_add(24_i64)), 0_i64);
            let _ = ((l.v154.wrapping_add(32_i64)), l.v91);
            let _ = ((l.v154.wrapping_add(40_i64)), l.v39);
            let _ = ((l.v154.wrapping_add(48_i64)), 0_i64);
            let _ = ((l.v154.wrapping_add(56_i64)), l.v37);
            let _ = ((l.v154.wrapping_add(64_i64)), l.v38);
            let _ = ((l.v154.wrapping_add(2128_i64)), 0_i64);
            let _ = ((l.v154.wrapping_add(2136_i64)), l.v31);
            let _ = ((l.v154.wrapping_add(4208_i64)), 0_i64);
            let _ = ((l.v154.wrapping_add(4216_i64)), 0_i64);
            let _ = ((l.v154.wrapping_add(4232_i64)), 0_i64);
            let _ = ((l.v154.wrapping_add(4248_i64)), _mm_load_si128(&[l.v430]));
            l.v155 = sub_5e7af0(&[(l.v91.wrapping_add(39_i64)), l.v154]);
            let _ = ((0_i64.wrapping_add(0_i64)), l.v39);
            l.v156 = (l.v91.wrapping_add(64_i64));
            return Some(if (l.v156 != 0_i64) { 107 } else { 108 });
        }
        107 => {
            let _ = ({ let _ = (l.v156.wrapping_add((((((l.v91.wrapping_add(65_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); 0_i64 });
            return Some(108);
        }
        108 => {
            return Some(if (l.v155 != 0_i64) { 109 } else { 110 });
        }
        109 => {
            let _ = sub_19d4920(&[0_i64, l.v155]);
            return Some(110);
        }
        110 => {
            return Some(82);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            let _ = sub_16c986(&[128_i64, 4352_i64]);
            return Some(114);
        }
        114 => {
            let _ = ((l.a1 as i64).wrapping_add(25504_i64));
            let _ = sub_f37436(&[(l.v9.wrapping_add(19888_i64))]);
            return Some(if ((l.v9.wrapping_add(23824_i64)) != 255_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = sub_cd6a26(&[(l.v9.wrapping_add(23824_i64))]);
            return Some(116);
        }
        116 => {
            let _ = ((l.v9.wrapping_add(23824_i64)), -1_i64);
            let _ = ((l.v9.wrapping_add(23856_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775806_i64);
            let _ = sub_eef81c(&[(l.v9.wrapping_add(19888_i64)), 0_i64]);
            return Some(if ((l.v9.wrapping_add(84480_i64)) != 0_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -9223372036854775796_i64);
            let _ = sub_b48550(&[(l.v9.wrapping_add(84064_i64)), 0_i64]);
            return Some(118);
        }
        118 => {
            return None;
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part3(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18bb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1930 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1c85650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4fec0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50030 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a501d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a592c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v10 = (l.a2.wrapping_add(1160_i64));
            return Some(if (l.v10 == (l.a2.wrapping_add(1144_i64))) { 121 } else { 122 });
        }
        121 => {
            l.v202 = l.a2;
            let _ = sub_18c310(&[(l.a2.wrapping_add(1144_i64))]);
            l.a2 = l.v202;
            return Some(122);
        }
        122 => {
            l.v21 = (l.a2.wrapping_add(1152_i64));
            l.v22 = (l.v10.wrapping_shl((6_i64 as u32)));
            l.v23 = (-9223372036854775795_i64 as u64);
            return Some(1050);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v50 = ((l.a3 as i64).wrapping_add(8_i64));
            l.v51 = ((l.a3 as i64).wrapping_add(16_i64));
            l.v52 = (((l.a3 as i64).wrapping_add(24_i64)) as u64);
            return Some(if (0_i64 != 0_i64) { 125 } else { 129 });
        }
        125 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v279 = ((l.v52 as i64) as u64);
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            l.v52 = ((l.v279 as i64) as u64);
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) == 0_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(134);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(133);
        }
        129 => {
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) == 0_i64) { 130 } else { 132 });
        }
        130 => {
            return Some(134);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v280 = ((l.v52 as i64) as u64);
            let _ = sub_1a1930(&[0_i64]);
            l.v52 = ((l.v280 as i64) as u64);
            return Some(134);
        }
        134 => {
            let _ = sub_a4fec0(&[l.v51, (l.v52 as i64)]);
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -8_i64]) & 1_i64) != 0_i64) { 135 } else { 139 });
        }
        135 => {
            let _ = sub_18bb40(&[0_i64]);
            return Some(if (0_i64 == 0_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(144);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(143);
        }
        139 => {
            return Some(if (0_i64 == 0_i64) { 140 } else { 142 });
        }
        140 => {
            return Some(144);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = sub_225270(&[0_i64, 1_i64, 0_i64, 0_i64, 0_i64]);
            return Some(144);
        }
        144 => {
            return Some(if (_InterlockedCompareExchange64(&[0_i64, 8_i64, 0_i64]) != 0_i64) { 145 } else { 149 });
        }
        145 => {
            let _ = sub_1a1930(&[0_i64]);
            l.v53 = sub_a50030(&[]);
            return Some(if (l.v53 == 0_i64) { 146 } else { 148 });
        }
        146 => {
            return Some(160);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(153);
        }
        149 => {
            l.v53 = sub_a50030(&[]);
            return Some(if (l.v53 == 0_i64) { 150 } else { 152 });
        }
        150 => {
            return Some(160);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            let _ = ((l.v430.wrapping_add(0_i64)), l.v51);
            l.v54 = l.v50;
            let _ = sub_1c85650(&[0_i64, l.v53]);
            l.v55 = (0_i64 as i128);
            l.v56 = (0_i64.wrapping_add(2_i64));
            let _ = sub_a592c0(&[0_i64]);
            l.v57 = (0_i64.wrapping_add(1_i64));
            l.v58 = sub_a501d0(&[(0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), ((l.v55 as i64).wrapping_add(1_i64)), l.v56]);
            return Some(if ((l.v58 != 0_i64) && ((((l.v58 & 3_i64).wrapping_sub(2_i64)) >= 2_i64) && ((l.v58 & 3_i64) != 0_i64))) { 154 } else { 155 });
        }
        154 => {
            let _ = (l.v58.wrapping_sub(1_i64));
            return Some(155);
        }
        155 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 156 } else { 157 });
        }
        156 => {
            let _ = free(&[l.v57]);
            return Some(157);
        }
        157 => {
            l.v50 = l.v54;
            l.v51 = (l.v430.wrapping_add(0_i64));
            return Some(if ((l.v55 as i64) != 0_i64) { 158 } else { 159 });
        }
        158 => {
            let _ = free(&[((l.v55 as i64).wrapping_add(1_i64))]);
            return Some(159);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part4(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18bb40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9c9ac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -8_i64]) & 1_i64) != 0_i64) { 161 } else { 165 });
        }
        161 => {
            let _ = sub_18bb40(&[0_i64]);
            let _ = ((l.v9.wrapping_add(19728_i64)), 1_i64);
            return Some(if (l.v50 == 0_i64) { 162 } else { 164 });
        }
        162 => {
            return None;
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(169);
        }
        165 => {
            let _ = ((l.v9.wrapping_add(19728_i64)), 1_i64);
            return Some(if (l.v50 == 0_i64) { 166 } else { 168 });
        }
        166 => {
            return None;
        }
        167 => {
            return Some(168);
        }
        168 => {
            return Some(169);
        }
        169 => {
            let _ = free(&[l.v51]);
            return None;
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(if ((0_i64.wrapping_add((l.a1 as i64))) != -1_i64) { 172 } else { 173 });
        }
        172 => {
            let _ = sub_9c9ac0(&[0_i64, ((l.a1 as i64).wrapping_add(84616_i64)), ((l.a3 as i64).wrapping_add(8_i64)), ((l.a3 as i64).wrapping_add(16_i64)), 0_i64, 0_i64, _mm_cvtsi32_si128(&[((l.a3 as i64).wrapping_add(24_i64))]), ((1.0_f64).to_bits() as i64)]);
            return Some(173);
        }
        173 => {
            return None;
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v63 = (((l.a3 as i64).wrapping_add(48_i64)) as u64);
            return Some(if ((l.v63 as i64) >= 230584300921369396_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(564);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v420 = (l.a1 as i64);
            l.v95 = (((l.a3 as i64).wrapping_add(8_i64)) as u64);
            l.v96 = ((l.a3 as i64).wrapping_add(16_i64));
            l.v97 = ((l.a3 as i64).wrapping_add(24_i64));
            l.v98 = ((l.a3 as i64).wrapping_add(32_i64));
            l.v437 = ((l.a3 as i64) as u64);
            let _ = ((l.v430.wrapping_add(0_i64)), ((l.a3 as i64).wrapping_add(40_i64)));
            l.v9 = (40_i64.wrapping_mul((l.v63 as i64)));
            l.src = l.v96;
            l.v412 = ((l.v95 as i64) as u64);
            l.v441 = l.v98;
            l.v431 = l.v97;
            return Some(if ((40_i64.wrapping_mul((l.v63 as i64))) != 0_i64) { 179 } else { 583 });
        }
        179 => {
            l.v4 = sub_308640(&[(40_i64.wrapping_mul((l.v63 as i64))), 8_i64]);
            l.v440 = (l.v63 as i64);
            return Some(if (l.v4 == 0_i64) { 180 } else { 582 });
        }
        180 => {
            let _ = sub_16c973(&[8_i64, (40_i64.wrapping_mul((l.v63 as i64)))]);
            return Some(181);
        }
        181 => {
            return Some(if true { 182 } else { 581 });
        }
        182 => {
            l.a2 = l.v4;
            l.a3 = ((l.v412 as i64) as u64);
            return Some(183);
        }
        183 => {
            return Some(if (0_i64 == 51_i64) { 184 } else { 540 });
        }
        184 => {
            l.v443 = l.a2;
            let _ = ((l.v462 as i64), 0_i64);
            let _ = (((l.v462 as i64).wrapping_add(1_i64)), 7_i64);
            l.v463 = (((((l.v463 as i64) >> 32) << 32) | ((0_i64 as u32) as i64)));
            let _ = ((l.v463.wrapping_add(3_i64)), 100992003_i64);
            l.v459 = (l.v9.wrapping_add(50384_i64));
            l.v458 = (l.v9.wrapping_add(50392_i64));
            l.v457 = (l.v9.wrapping_add(50360_i64));
            l.v439 = (l.v9.wrapping_add(50368_i64));
            l.v448 = (l.v9.wrapping_add(50336_i64));
            l.v477 = (l.v9.wrapping_add(50344_i64));
            l.v476 = (l.v9.wrapping_add(50688_i64));
            l.v475 = (l.v9.wrapping_add(50312_i64));
            l.v474 = (l.v9.wrapping_add(50320_i64));
            l.v473 = (l.v9.wrapping_add(50288_i64));
            l.v472 = (l.v9.wrapping_add(50296_i64));
            l.v209 = (l.v9.wrapping_add(50264_i64));
            l.v7 = (1_i64 as u64);
            l.v210 = (l.v9.wrapping_add(50272_i64));
            l.v211 = 0_i64;
            l.v212 = 6_i64;
            l.v460 = l.v210;
            l.v461 = l.v209;
            l.v417 = l.v209;
            return Some(match 0_i64 {
                0_i64 => 186, /* unrecovered variant at 0x898e40 */
                _ => 205, /* unrecovered default arm at 0x898e40 */
            });
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(210);
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(537);
        }
        189 => {
            return Some(190);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v212 = 12_i64;
            l.v211 = 0_i64;
            l.v210 = l.v474;
            l.v379 = l.v475;
            return Some(538);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v212 = 4_i64;
            l.v211 = 0_i64;
            l.v210 = 4_i64;
            l.v379 = l.v476;
            return Some(538);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v211 = 0_i64;
            l.v210 = l.v477;
            l.v379 = l.v448;
            return Some(538);
        }
        198 => {
            return Some(199);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part5(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afad50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afaf30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afb910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v212 = 7_i64;
            l.v211 = 0_i64;
            l.v210 = l.v439;
            l.v379 = l.v457;
            return Some(538);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(203);
        }
        203 => {
            l.v212 = 7_i64;
            l.v211 = 0_i64;
            l.v210 = l.v458;
            l.v379 = l.v459;
            return Some(538);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(206);
        }
        206 => {
            return Some(if true { 207 } else { 539 });
        }
        207 => {
            return Some(208);
        }
        208 => {
            return Some(if true { 209 } else { 276 });
        }
        209 => {
            return Some(210);
        }
        210 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v211);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v212);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = (l.v454, 0_i64);
            l.size = ((0_i64.wrapping_add(2_i64)) as u64);
            let _ = ((l.v445.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v445.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v445.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v444.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v444.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v444.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v430.wrapping_add(0_i64)), l.v4);
            return Some(if (l.v210 == 0_i64) { 211 } else { 213 });
        }
        211 => {
            return Some(251);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v449 = (l.v7 as i64);
            l.v440 = (56_i64.wrapping_mul(l.v210));
            l.v447 = 0_i64;
            l.v446 = 0_i64;
            l.v380 = 0_i64;
            l.v381 = 0_i64;
            l.v437 = (0_i64 as u64);
            l.v382 = 0_i64;
            l.v383 = l.v431;
            l.v384 = l.src;
            l.v4 = l.v417;
            return Some(214);
        }
        214 => {
            l.v385 = (l.v382.wrapping_add(1_i64));
            return Some(if ((l.v4.wrapping_add((l.v381.wrapping_add(40_i64)))) != (l.v4.wrapping_add((l.v381.wrapping_add(32_i64))))) { 215 } else { 224 });
        }
        215 => {
            l.v441 = (l.v5 as i64);
            l.srcg = l.v384;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v430.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v383);
            let _ = sub_afb910(&[l.v445, l.v385, 0_i64]);
            l.v437 = ((l.v445.wrapping_add(2_i64)) as u64);
            l.v431 = l.v382;
            return Some(if (l.v382 >= (l.v445.wrapping_add(2_i64))) { 216 } else { 217 });
        }
        216 => {
            let _ = sub_172658(&[l.v431, (l.v437 as i64), 0_i64]);
            return Some(217);
        }
        217 => {
            l.v387 = (l.v4.wrapping_add((l.v381.wrapping_add(40_i64))));
            l.v388 = (l.v4.wrapping_add((l.v381.wrapping_add(40_i64))));
            return Some(if (l.v387 < 0_i64) { 218 } else { 219 });
        }
        218 => {
            l.v388 = (l.v4.wrapping_add((l.v381.wrapping_add(40_i64))));
            return Some(219);
        }
        219 => {
            return Some(if (l.v387 != -2147483648_i64) { 220 } else { 221 });
        }
        220 => {
            l.v383 = l.v388;
            return Some(221);
        }
        221 => {
            l.v389 = (l.v430.wrapping_add(0_i64));
            return Some(if (l.v387 != -2147483648_i64) { 222 } else { 223 });
        }
        222 => {
            l.v389 = (l.v387.wrapping_shr((31_i64 as u32)));
            return Some(223);
        }
        223 => {
            l.v390 = ((2_i64.wrapping_mul((if (l.v387 != -2147483648_i64) { 1_i64 } else { 0_i64 }))) as i8);
            let _ = ((l.v430.wrapping_add(0_i64)), l.v389);
            l.v391 = (l.v445.wrapping_add(1_i64));
            let _ = sub_afaf30(&[((l.v445.wrapping_add(1_i64)).wrapping_add(l.v380)), l.v386, ({ let _ = (l.v387.wrapping_shr((31_i64 as u32))); l.v388 })]);
            let _ = ((l.v391.wrapping_add(l.v380)), (l.v390 as i64));
            let _ = ((l.v391.wrapping_add((l.v380.wrapping_add(8_i64)))), l.v389);
            let _ = ((l.v391.wrapping_add((l.v380.wrapping_add(16_i64)))), l.v383);
            l.v4 = l.v417;
            l.v384 = l.srcg;
            l.v5 = (l.v441 as u64);
            l.v382 = l.v431;
            l.v385 = (l.v431.wrapping_add(1_i64));
            return Some(224);
        }
        224 => {
            return Some(if ((l.v4.wrapping_add((l.v381.wrapping_add(44_i64)))) != (l.v4.wrapping_add((l.v381.wrapping_add(36_i64))))) { 225 } else { 232 });
        }
        225 => {
            l.v431 = l.v383;
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v384);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v5 as i64));
            l.srch = l.v385;
            l.v392 = l.v382;
            l.v393 = l.v384;
            let _ = sub_afb910(&[l.v444, l.v385, 0_i64]);
            l.v446 = (l.v444.wrapping_add(2_i64));
            return Some(if (l.v392 >= (l.v444.wrapping_add(2_i64))) { 226 } else { 227 });
        }
        226 => {
            let _ = sub_172658(&[l.v392, l.v446, 0_i64]);
            return Some(227);
        }
        227 => {
            l.v395 = (l.v417.wrapping_add((l.v381.wrapping_add(44_i64))));
            l.v396 = ((l.v417.wrapping_add((l.v381.wrapping_add(44_i64)))) as u64);
            return Some(if (l.v395 < 0_i64) { 228 } else { 229 });
        }
        228 => {
            l.v396 = ((l.v417.wrapping_add((l.v381.wrapping_add(44_i64)))) as u64);
            return Some(229);
        }
        229 => {
            return Some(if (l.v395 != -2147483648_i64) { 230 } else { 231 });
        }
        230 => {
            l.v5 = ((l.v396 as i64) as u64);
            l.v393 = (l.v395.wrapping_shr((31_i64 as u32)));
            return Some(231);
        }
        231 => {
            l.v397 = ((l.v5 as i64) as u64);
            l.v398 = ((2_i64.wrapping_mul((if (l.v395 != -2147483648_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v399 = (l.v444.wrapping_add(1_i64));
            let _ = sub_afaf30(&[((l.v444.wrapping_add(1_i64)).wrapping_add(l.v380)), l.v394, ({ let _ = (l.v395.wrapping_shr((31_i64 as u32))); (l.v396 as i64) })]);
            let _ = ((l.v399.wrapping_add(l.v380)), (l.v398 as i64));
            l.v5 = ((l.v397 as i64) as u64);
            let _ = ((l.v399.wrapping_add((l.v380.wrapping_add(8_i64)))), l.v393);
            l.v447 = l.v399;
            let _ = ((l.v399.wrapping_add((l.v380.wrapping_add(16_i64)))), (l.v397 as i64));
            l.v4 = l.v417;
            l.v383 = l.v431;
            l.v385 = l.srch;
            l.v384 = l.v393;
            return Some(232);
        }
        232 => {
            l.v381 = (l.v381 as i64).wrapping_add(56_i64);
            l.v380 = (l.v380 as i64).wrapping_add(32_i64);
            l.v382 = l.v385;
            return Some(if (l.v440 != l.v381) { 214 } else { 233 });
        }
        233 => {
            l.src = l.v384;
            l.v7 = (l.v449 as u64);
            return Some(if ((l.v437 as i64) != 0_i64) { 234 } else { 242 });
        }
        234 => {
            l.v400 = l.v383;
            l.v83 = (l.size as i64);
            l.v401 = 1_i64;
            return Some(if ((l.size as i64) != 0_i64) { 235 } else { 239 });
        }
        235 => {
            l.v4 = (l.v454.wrapping_add(1_i64));
            l.v402 = malloc(&[(l.size as i64)]);
            return Some(if (l.v402 == 0_i64) { 236 } else { 238 });
        }
        236 => {
            return Some(570);
        }
        237 => {
            return Some(238);
        }
        238 => {
            l.v401 = l.v402;
            let _ = memcpy(&[l.v402, l.v4, l.v83]);
            return Some(239);
        }
        239 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v83);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v401);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v83);
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v445, 24_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = sub_afad50(&[0_i64, l.v456, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part6(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afad50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afaf30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = sub_afaf30(&[0_i64, l.v405, l.v403, l.v404]);
            return Some(241);
        }
        241 => {
            l.v383 = l.v400;
            return Some(242);
        }
        242 => {
            return Some(if (l.v446 != 0_i64) { 243 } else { 246 });
        }
        243 => {
            l.v431 = l.v383;
            let _ = ((0_i64.wrapping_add(0_i64)), l.v454);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v444, 24_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = sub_afad50(&[0_i64, l.v456, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 244 } else { 245 });
        }
        244 => {
            let _ = sub_afaf30(&[0_i64, l.v408, l.v406, l.v407]);
            return Some(245);
        }
        245 => {
            return Some(249);
        }
        246 => {
            l.v431 = l.v383;
            return Some(if ((l.v444.wrapping_add(0_i64)) != 0_i64) { 247 } else { 248 });
        }
        247 => {
            let _ = free(&[l.v447]);
            return Some(248);
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(if ((l.v437 as i64) == 0_i64) { 250 } else { 254 });
        }
        250 => {
            return Some(251);
        }
        251 => {
            return Some(if ((l.v445.wrapping_add(0_i64)) != 0_i64) { 252 } else { 253 });
        }
        252 => {
            let _ = free(&[(l.v445.wrapping_add(1_i64))]);
            return Some(253);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(if ((l.v454.wrapping_add(0_i64)) != 0_i64) { 255 } else { 256 });
        }
        255 => {
            let _ = free(&[(l.v454.wrapping_add(1_i64))]);
            return Some(256);
        }
        256 => {
            return Some(if ((l.v7 as i64) == 7_i64) { 257 } else { 259 });
        }
        257 => {
            return Some(276);
        }
        258 => {
            return Some(259);
        }
        259 => {
            l.v4 = (l.v430.wrapping_add(0_i64));
            l.v7 = (l.v7 as i64).wrapping_add(1_i64) as u64;
            l.v211 = 0_i64;
            l.v212 = 6_i64;
            l.v210 = l.v460;
            l.v417 = l.v461;
            return Some(match 0_i64 {
                0_i64 => 261, /* unrecovered variant at 0x898e40 */
                _ => 275, /* unrecovered default arm at 0x898e40 */
            });
        }
        260 => {
            return Some(261);
        }
        261 => {
            return Some(208);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(537);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(191);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(194);
        }
        268 => {
            return Some(269);
        }
        269 => {
            return Some(197);
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(200);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(203);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(208);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v281 = malloc(&[192_i64]);
            return Some(if (l.v281 == 0_i64) { 278 } else { 280 });
        }
        278 => {
            return Some(327);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part7(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v282 = l.v281;
            l.v283 = (2_i64 as i8);
            l.v4 = 1_i64;
            l.v284 = -1_i64;
            return Some(if ((l.v420.wrapping_add(50544_i64)) == -1_i64) { 281 } else { 282 });
        }
        281 => {
            l.v287 = -1_i64;
            l.v285 = (1_i64 as u64);
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as u64);
            return Some(289);
        }
        282 => {
            l.v285 = ((l.v420.wrapping_add(50560_i64)) as u64);
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((3_i64 as u8) as i64))) as u64);
            return Some(if ((l.v285 as i64) != 0_i64) { 283 } else { 287 });
        }
        283 => {
            let _ = ((l.v430.wrapping_add(0_i64)), (l.v420.wrapping_add(50552_i64)));
            l.v286 = malloc(&[(l.v285 as i64)]);
            return Some(if (l.v286 == 0_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(325);
        }
        285 => {
            return Some(286);
        }
        286 => {
            l.v287 = l.v286;
            let _ = memcpy(&[l.v286, (l.v430.wrapping_add(0_i64)), (l.v285 as i64)]);
            l.v283 = (2_i64 as i8);
            return Some(288);
        }
        287 => {
            l.v287 = 1_i64;
            l.v285 = (0_i64 as u64);
            return Some(288);
        }
        288 => {
            return Some(289);
        }
        289 => {
            let _ = (l.v282, (l.v5 as i64));
            let _ = ((l.v282.wrapping_add(1_i64)), (l.v285 as i64));
            let _ = ((l.v282.wrapping_add(2_i64)), l.v287);
            let _ = ((l.v282.wrapping_add(3_i64)), (l.v285 as i64));
            l.v288 = l.v420;
            return Some(if ((l.v420.wrapping_add(50568_i64)) != -1_i64) { 290 } else { 297 });
        }
        290 => {
            l.v285 = ((l.v420.wrapping_add(50584_i64)) as u64);
            l.v283 = (3_i64 as i8);
            return Some(if ((l.v285 as i64) != 0_i64) { 291 } else { 295 });
        }
        291 => {
            l.v7 = ((l.v420.wrapping_add(50576_i64)) as u64);
            l.v289 = malloc(&[(l.v420.wrapping_add(50584_i64))]);
            return Some(if (l.v289 == 0_i64) { 292 } else { 294 });
        }
        292 => {
            return Some(325);
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v284 = l.v289;
            let _ = memcpy(&[l.v289, (l.v7 as i64), (l.v285 as i64)]);
            l.v4 = (l.v285 as i64);
            l.v288 = l.v420;
            l.v283 = (3_i64 as i8);
            return Some(296);
        }
        295 => {
            l.v284 = 1_i64;
            l.v285 = (0_i64 as u64);
            l.v4 = 0_i64;
            return Some(296);
        }
        296 => {
            return Some(297);
        }
        297 => {
            let _ = ((l.v282.wrapping_add(32_i64)), (l.v283 as i64));
            let _ = ((l.v282.wrapping_add(5_i64)), l.v4);
            let _ = ((l.v282.wrapping_add(6_i64)), l.v284);
            let _ = ((l.v282.wrapping_add(7_i64)), (l.v285 as i64));
            l.v290 = (2_i64 as i8);
            l.v4 = 1_i64;
            l.v291 = -1_i64;
            l.v7 = (-1_i64 as u64);
            l.v292 = 1_i64;
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as u64);
            return Some(if ((l.v288.wrapping_add(50592_i64)) != -1_i64) { 298 } else { 305 });
        }
        298 => {
            l.v285 = ((l.v288.wrapping_add(50608_i64)) as u64);
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((3_i64 as u8) as i64))) as u64);
            return Some(if ((l.v285 as i64) != 0_i64) { 299 } else { 303 });
        }
        299 => {
            let _ = ((l.v430.wrapping_add(0_i64)), (l.v288.wrapping_add(50600_i64)));
            l.v293 = malloc(&[(l.v285 as i64)]);
            return Some(if (l.v293 == 0_i64) { 300 } else { 302 });
        }
        300 => {
            return Some(325);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v7 = (l.v293 as u64);
            let _ = memcpy(&[l.v293, (l.v430.wrapping_add(0_i64)), (l.v285 as i64)]);
            l.v292 = (l.v285 as i64);
            l.v288 = l.v420;
            l.v290 = (2_i64 as i8);
            return Some(304);
        }
        303 => {
            l.v7 = (1_i64 as u64);
            l.v285 = (0_i64 as u64);
            l.v292 = 0_i64;
            return Some(304);
        }
        304 => {
            return Some(305);
        }
        305 => {
            let _ = ((l.v282.wrapping_add(64_i64)), (l.v5 as i64));
            let _ = ((l.v282.wrapping_add(9_i64)), l.v292);
            let _ = ((l.v282.wrapping_add(10_i64)), (l.v7 as i64));
            let _ = ((l.v282.wrapping_add(11_i64)), (l.v285 as i64));
            return Some(if ((l.v288.wrapping_add(50616_i64)) != -1_i64) { 306 } else { 313 });
        }
        306 => {
            l.v285 = ((l.v288.wrapping_add(50632_i64)) as u64);
            l.v290 = (3_i64 as i8);
            return Some(if ((l.v285 as i64) != 0_i64) { 307 } else { 311 });
        }
        307 => {
            l.v7 = ((l.v288.wrapping_add(50624_i64)) as u64);
            l.v294 = malloc(&[(l.v288.wrapping_add(50632_i64))]);
            return Some(if (l.v294 == 0_i64) { 308 } else { 310 });
        }
        308 => {
            return Some(325);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v291 = l.v294;
            let _ = memcpy(&[l.v294, (l.v7 as i64), (l.v285 as i64)]);
            l.v4 = (l.v285 as i64);
            l.v288 = l.v420;
            l.v290 = (3_i64 as i8);
            return Some(312);
        }
        311 => {
            l.v291 = 1_i64;
            l.v285 = (0_i64 as u64);
            l.v4 = 0_i64;
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            let _ = ((l.v282.wrapping_add(96_i64)), (l.v290 as i64));
            let _ = ((l.v282.wrapping_add(13_i64)), l.v4);
            let _ = ((l.v282.wrapping_add(14_i64)), l.v291);
            let _ = ((l.v282.wrapping_add(15_i64)), (l.v285 as i64));
            l.v295 = (2_i64 as i8);
            l.v4 = 1_i64;
            l.v296 = -1_i64;
            l.v7 = (-1_i64 as u64);
            l.v297 = 1_i64;
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((2_i64 as u8) as i64))) as u64);
            return Some(if ((l.v288.wrapping_add(50640_i64)) != -1_i64) { 314 } else { 321 });
        }
        314 => {
            l.v285 = ((l.v288.wrapping_add(50656_i64)) as u64);
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((3_i64 as u8) as i64))) as u64);
            return Some(if ((l.v285 as i64) != 0_i64) { 315 } else { 319 });
        }
        315 => {
            let _ = ((l.v430.wrapping_add(0_i64)), (l.v288.wrapping_add(50648_i64)));
            l.v298 = malloc(&[(l.v285 as i64)]);
            return Some(if (l.v298 == 0_i64) { 316 } else { 318 });
        }
        316 => {
            return Some(325);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v7 = (l.v298 as u64);
            let _ = memcpy(&[l.v298, (l.v430.wrapping_add(0_i64)), (l.v285 as i64)]);
            l.v297 = (l.v285 as i64);
            l.v288 = l.v420;
            l.v295 = (2_i64 as i8);
            return Some(320);
        }
        319 => {
            l.v7 = (1_i64 as u64);
            l.v285 = (0_i64 as u64);
            l.v297 = 0_i64;
            return Some(320);
        }
        _ => None,
    }
}

// split-helper 9/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part8(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1a6b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afb170 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            let _ = ((l.v282.wrapping_add(128_i64)), (l.v5 as i64));
            let _ = ((l.v282.wrapping_add(17_i64)), l.v297);
            let _ = ((l.v282.wrapping_add(18_i64)), (l.v7 as i64));
            let _ = ((l.v282.wrapping_add(19_i64)), (l.v285 as i64));
            return Some(if ((l.v288.wrapping_add(50664_i64)) != -1_i64) { 322 } else { 334 });
        }
        322 => {
            l.v285 = ((l.v420.wrapping_add(50680_i64)) as u64);
            l.v295 = (3_i64 as i8);
            return Some(if ((l.v285 as i64) != 0_i64) { 323 } else { 332 });
        }
        323 => {
            l.v7 = ((l.v420.wrapping_add(50672_i64)) as u64);
            l.v299 = malloc(&[(l.v420.wrapping_add(50680_i64))]);
            return Some(if (l.v299 == 0_i64) { 324 } else { 331 });
        }
        324 => {
            return Some(325);
        }
        325 => {
            let _ = sub_16c973(&[1_i64, (l.v285 as i64)]);
            return Some(326);
        }
        326 => {
            let _ = sub_16c973(&[1_i64, (l.v7 as i64)]);
            return Some(327);
        }
        327 => {
            let _ = sub_16c973(&[8_i64, 192_i64]);
            return Some(328);
        }
        328 => {
            let _ = sub_16c973(&[1_i64, 12_i64]);
            return Some(329);
        }
        329 => {
            let _ = sub_16c973(&[1_i64, 10_i64]);
            return Some(536);
        }
        330 => {
            return Some(331);
        }
        331 => {
            l.v296 = l.v299;
            let _ = memcpy(&[l.v299, (l.v7 as i64), (l.v285 as i64)]);
            l.v4 = (l.v285 as i64);
            l.v295 = (3_i64 as i8);
            return Some(333);
        }
        332 => {
            l.v296 = 1_i64;
            l.v285 = (0_i64 as u64);
            l.v4 = 0_i64;
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            let _ = ((l.v430.wrapping_add(0_i64)), (l.v282.wrapping_add(160_i64)));
            let _ = ((l.v282.wrapping_add(160_i64)), (l.v295 as i64));
            let _ = ((l.v282.wrapping_add(21_i64)), l.v4);
            let _ = ((l.v282.wrapping_add(22_i64)), l.v296);
            let _ = ((l.v282.wrapping_add(23_i64)), (l.v285 as i64));
            let _ = sub_afb170(&[0_i64, l.v282]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 335 } else { 337 });
        }
        335 => {
            l.v315 = (0_i64.wrapping_add(1_i64));
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as u64);
            l.v419 = 0_i64;
            l.v7 = ((l.v430.wrapping_add(0_i64)) as u64);
            return Some(391);
        }
        336 => {
            return Some(337);
        }
        337 => {
            let _ = (0_i64, 0_i64);
            l.v300 = (0_i64.wrapping_add(2_i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = sub_afb170(&[0_i64, (l.v282.wrapping_add(32_i64))]);
            l.v301 = (0_i64 as i128);
            l.v302 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(2_i64)) > ((0_i64.wrapping_add(0_i64)).wrapping_sub(l.v300))) { 338 } else { 339 });
        }
        338 => {
            let _ = sub_1a6b20(&[0_i64, l.v300, (0_i64.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v300 = (0_i64.wrapping_add(2_i64));
            l.v7 = ((l.v430.wrapping_add(0_i64)) as u64);
            return Some(343);
        }
        339 => {
            l.v7 = ((l.v430.wrapping_add(0_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(2_i64)) == 0_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(344);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            let _ = memcpy(&[(l.v300.wrapping_add((0_i64.wrapping_add(1_i64)))), ((l.v301 as i64).wrapping_add(1_i64)), (l.v302 as i64)]);
            return Some(344);
        }
        344 => {
            l.v303 = ((l.v302 as i64).wrapping_add(l.v300));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v303);
            return Some(if ((l.v301 as i64) != 0_i64) { 345 } else { 346 });
        }
        345 => {
            let _ = free(&[((l.v301 as i64).wrapping_add(1_i64))]);
            return Some(346);
        }
        346 => {
            let _ = sub_afb170(&[0_i64, (l.v282.wrapping_add(64_i64))]);
            l.v304 = (0_i64 as i128);
            l.v305 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(2_i64)) > ((0_i64.wrapping_add(0_i64)).wrapping_sub(l.v303))) { 347 } else { 348 });
        }
        347 => {
            let _ = sub_1a6b20(&[0_i64, l.v303, (0_i64.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v303 = (0_i64.wrapping_add(2_i64));
            return Some(352);
        }
        348 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) == 0_i64) { 349 } else { 351 });
        }
        349 => {
            return Some(353);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            let _ = memcpy(&[(l.v303.wrapping_add((0_i64.wrapping_add(1_i64)))), ((l.v304 as i64).wrapping_add(1_i64)), (l.v305 as i64)]);
            return Some(353);
        }
        353 => {
            l.v306 = ((l.v305 as i64).wrapping_add(l.v303));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v306);
            return Some(if ((l.v304 as i64) != 0_i64) { 354 } else { 355 });
        }
        354 => {
            let _ = free(&[((l.v304 as i64).wrapping_add(1_i64))]);
            return Some(355);
        }
        355 => {
            let _ = sub_afb170(&[0_i64, (l.v282.wrapping_add(96_i64))]);
            l.v307 = (0_i64 as i128);
            l.v308 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(2_i64)) > ((0_i64.wrapping_add(0_i64)).wrapping_sub(l.v306))) { 356 } else { 357 });
        }
        356 => {
            let _ = sub_1a6b20(&[0_i64, l.v306, (0_i64.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v306 = (0_i64.wrapping_add(2_i64));
            return Some(361);
        }
        357 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) == 0_i64) { 358 } else { 360 });
        }
        358 => {
            return Some(362);
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part9(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a6b20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afad50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afaf30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afb170 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afb660 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            let _ = memcpy(&[(l.v306.wrapping_add((0_i64.wrapping_add(1_i64)))), ((l.v307 as i64).wrapping_add(1_i64)), (l.v308 as i64)]);
            return Some(362);
        }
        362 => {
            l.v309 = ((l.v308 as i64).wrapping_add(l.v306));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v309);
            return Some(if ((l.v307 as i64) != 0_i64) { 363 } else { 364 });
        }
        363 => {
            let _ = free(&[((l.v307 as i64).wrapping_add(1_i64))]);
            return Some(364);
        }
        364 => {
            let _ = sub_afb170(&[0_i64, (l.v282.wrapping_add(128_i64))]);
            l.v310 = (0_i64 as i128);
            l.v311 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(2_i64)) > ((0_i64.wrapping_add(0_i64)).wrapping_sub(l.v309))) { 365 } else { 366 });
        }
        365 => {
            let _ = sub_1a6b20(&[0_i64, l.v309, (0_i64.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v309 = (0_i64.wrapping_add(2_i64));
            return Some(370);
        }
        366 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) == 0_i64) { 367 } else { 369 });
        }
        367 => {
            return Some(371);
        }
        368 => {
            return Some(369);
        }
        369 => {
            return Some(370);
        }
        370 => {
            let _ = memcpy(&[(l.v309.wrapping_add((0_i64.wrapping_add(1_i64)))), ((l.v310 as i64).wrapping_add(1_i64)), (l.v311 as i64)]);
            return Some(371);
        }
        371 => {
            l.v312 = ((l.v311 as i64).wrapping_add(l.v309));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v312);
            return Some(if ((l.v310 as i64) != 0_i64) { 372 } else { 373 });
        }
        372 => {
            let _ = free(&[((l.v310 as i64).wrapping_add(1_i64))]);
            return Some(373);
        }
        373 => {
            let _ = sub_afb170(&[0_i64, (l.v7 as i64)]);
            l.v313 = (0_i64 as i128);
            l.v314 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(2_i64)) > ((0_i64.wrapping_add(0_i64)).wrapping_sub(l.v312))) { 374 } else { 375 });
        }
        374 => {
            let _ = sub_1a6b20(&[0_i64, l.v312, (0_i64.wrapping_add(2_i64)), 1_i64, 1_i64]);
            l.v312 = (0_i64.wrapping_add(2_i64));
            return Some(379);
        }
        375 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) == 0_i64) { 376 } else { 378 });
        }
        376 => {
            return Some(380);
        }
        377 => {
            return Some(378);
        }
        378 => {
            return Some(379);
        }
        379 => {
            let _ = memcpy(&[(l.v312.wrapping_add((0_i64.wrapping_add(1_i64)))), ((l.v313 as i64).wrapping_add(1_i64)), (l.v314 as i64)]);
            return Some(380);
        }
        380 => {
            l.v5 = (((l.v314 as i64).wrapping_add(l.v312)) as u64);
            return Some(if ((l.v313 as i64) != 0_i64) { 381 } else { 382 });
        }
        381 => {
            let _ = free(&[((l.v313 as i64).wrapping_add(1_i64))]);
            return Some(382);
        }
        382 => {
            l.v315 = (0_i64.wrapping_add(1_i64));
            l.v4 = (0_i64.wrapping_add(0_i64));
            l.v419 = (0_i64.wrapping_add(0_i64));
            return Some(if ((l.v5 as i64) != 0_i64) { 383 } else { 389 });
        }
        383 => {
            l.v316 = malloc(&[10_i64]);
            return Some(if (l.v316 == 0_i64) { 384 } else { 386 });
        }
        384 => {
            return Some(329);
        }
        385 => {
            return Some(386);
        }
        386 => {
            let _ = qmemcpy(&[l.v316, ("toggleSets".as_ptr() as i64), 10_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 10_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v316);
            let _ = ((0_i64.wrapping_add(2_i64)), 10_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 6_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v282);
            let _ = ((0_i64.wrapping_add(3_i64)), 6_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = sub_afad50(&[0_i64, l.v456, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 387 } else { 388 });
        }
        387 => {
            let _ = sub_afaf30(&[0_i64, l.v319, l.v317, l.v318]);
            return Some(388);
        }
        388 => {
            l.v5 = (0_i64 as u64);
            return Some(390);
        }
        389 => {
            l.v5 = (1_i64 as u64);
            return Some(390);
        }
        390 => {
            return Some(391);
        }
        391 => {
            let _ = sub_afb660(&[0_i64, (l.v420.wrapping_add(50400_i64)), 6_i64, 1_i64, 0_i64]);
            l.v323 = (0_i64.wrapping_add(1_i64));
            l.v4 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 392 } else { 431 });
        }
        392 => {
            l.src = (0_i64.wrapping_add(1_i64));
            l.v324 = malloc(&[12_i64]);
            return Some(if (l.v324 == 0_i64) { 393 } else { 395 });
        }
        393 => {
            return Some(328);
        }
        394 => {
            return Some(395);
        }
        395 => {
            l.v440 = (((((l.v440 as i64) >> 32) << 32) | (((l.v5 as i64) as u32) as i64)));
            l.v431 = l.v315;
            let _ = qmemcpy(&[l.v324, ("chatMessages".as_ptr() as i64), 12_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 12_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v324);
            let _ = ((0_i64.wrapping_add(2_i64)), 12_i64);
            l.v325 = malloc(&[192_i64]);
            return Some(if (l.v325 == 0_i64) { 396 } else { 398 });
        }
        396 => {
            return Some(327);
        }
        397 => {
            return Some(398);
        }
        398 => {
            l.v326 = l.v325;
            l.v327 = l.v420;
            l.v7 = ((l.v420.wrapping_add(50416_i64)) as u64);
            l.v328 = 1_i64;
            l.v5 = (1_i64 as u64);
            return Some(if ((l.v7 as i64) != 0_i64) { 399 } else { 403 });
        }
        399 => {
            l.v441 = (l.v420.wrapping_add(50408_i64));
            l.v329 = malloc(&[(l.v7 as i64)]);
            return Some(if (l.v329 == 0_i64) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part10(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afad50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afaf30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(326);
        }
        401 => {
            return Some(402);
        }
        402 => {
            l.v5 = (l.v329 as u64);
            let _ = memcpy(&[l.v329, l.v441, (l.v7 as i64)]);
            l.v327 = l.v420;
            return Some(403);
        }
        403 => {
            let _ = (l.v326, 3_i64);
            let _ = ((l.v326.wrapping_add(8_i64)), (l.v7 as i64));
            let _ = ((l.v326.wrapping_add(16_i64)), (l.v5 as i64));
            let _ = ((l.v326.wrapping_add(24_i64)), (l.v7 as i64));
            l.v7 = ((l.v327.wrapping_add(50440_i64)) as u64);
            return Some(if ((l.v7 as i64) != 0_i64) { 404 } else { 408 });
        }
        404 => {
            l.v5 = ((l.v327.wrapping_add(50432_i64)) as u64);
            l.v330 = malloc(&[(l.v327.wrapping_add(50440_i64))]);
            return Some(if (l.v330 == 0_i64) { 405 } else { 407 });
        }
        405 => {
            return Some(326);
        }
        406 => {
            return Some(407);
        }
        407 => {
            l.v328 = l.v330;
            let _ = memcpy(&[l.v330, (l.v5 as i64), (l.v7 as i64)]);
            l.v327 = l.v420;
            return Some(408);
        }
        408 => {
            let _ = ((l.v326.wrapping_add(32_i64)), 3_i64);
            let _ = ((l.v326.wrapping_add(40_i64)), (l.v7 as i64));
            let _ = ((l.v326.wrapping_add(48_i64)), l.v328);
            let _ = ((l.v326.wrapping_add(56_i64)), (l.v7 as i64));
            l.v7 = ((l.v327.wrapping_add(50464_i64)) as u64);
            l.v331 = 1_i64;
            l.v5 = (1_i64 as u64);
            return Some(if ((l.v7 as i64) != 0_i64) { 409 } else { 413 });
        }
        409 => {
            l.v441 = (l.v327.wrapping_add(50456_i64));
            l.v332 = malloc(&[(l.v7 as i64)]);
            return Some(if (l.v332 == 0_i64) { 410 } else { 412 });
        }
        410 => {
            return Some(326);
        }
        411 => {
            return Some(412);
        }
        412 => {
            l.v5 = (l.v332 as u64);
            let _ = memcpy(&[l.v332, l.v441, (l.v7 as i64)]);
            l.v327 = l.v420;
            return Some(413);
        }
        413 => {
            let _ = ((l.v326.wrapping_add(64_i64)), 3_i64);
            let _ = ((l.v326.wrapping_add(72_i64)), (l.v7 as i64));
            let _ = ((l.v326.wrapping_add(80_i64)), (l.v5 as i64));
            let _ = ((l.v326.wrapping_add(88_i64)), (l.v7 as i64));
            l.v7 = ((l.v327.wrapping_add(50488_i64)) as u64);
            return Some(if ((l.v7 as i64) != 0_i64) { 414 } else { 418 });
        }
        414 => {
            l.v5 = ((l.v327.wrapping_add(50480_i64)) as u64);
            l.v333 = malloc(&[(l.v327.wrapping_add(50488_i64))]);
            return Some(if (l.v333 == 0_i64) { 415 } else { 417 });
        }
        415 => {
            return Some(326);
        }
        416 => {
            return Some(417);
        }
        417 => {
            l.v331 = l.v333;
            let _ = memcpy(&[l.v333, (l.v5 as i64), (l.v7 as i64)]);
            l.v327 = l.v420;
            return Some(418);
        }
        418 => {
            let _ = ((l.v326.wrapping_add(96_i64)), 3_i64);
            let _ = ((l.v326.wrapping_add(104_i64)), (l.v7 as i64));
            let _ = ((l.v326.wrapping_add(112_i64)), l.v331);
            let _ = ((l.v326.wrapping_add(120_i64)), (l.v7 as i64));
            l.v7 = ((l.v327.wrapping_add(50512_i64)) as u64);
            l.v334 = 1_i64;
            l.v5 = (1_i64 as u64);
            return Some(if ((l.v7 as i64) != 0_i64) { 419 } else { 423 });
        }
        419 => {
            l.v441 = (l.v327.wrapping_add(50504_i64));
            l.v335 = malloc(&[(l.v7 as i64)]);
            return Some(if (l.v335 == 0_i64) { 420 } else { 422 });
        }
        420 => {
            return Some(326);
        }
        421 => {
            return Some(422);
        }
        422 => {
            l.v5 = (l.v335 as u64);
            let _ = memcpy(&[l.v335, l.v441, (l.v7 as i64)]);
            l.v327 = l.v420;
            return Some(423);
        }
        423 => {
            let _ = ((l.v326.wrapping_add(128_i64)), 3_i64);
            let _ = ((l.v326.wrapping_add(136_i64)), (l.v7 as i64));
            let _ = ((l.v326.wrapping_add(144_i64)), (l.v5 as i64));
            let _ = ((l.v326.wrapping_add(152_i64)), (l.v7 as i64));
            l.v7 = ((l.v327.wrapping_add(50536_i64)) as u64);
            return Some(if ((l.v7 as i64) != 0_i64) { 424 } else { 428 });
        }
        424 => {
            l.v5 = ((l.v420.wrapping_add(50528_i64)) as u64);
            l.v336 = malloc(&[(l.v7 as i64)]);
            return Some(if (l.v336 == 0_i64) { 425 } else { 427 });
        }
        425 => {
            return Some(326);
        }
        426 => {
            return Some(427);
        }
        427 => {
            l.v334 = l.v336;
            let _ = memcpy(&[l.v336, (l.v5 as i64), (l.v7 as i64)]);
            return Some(428);
        }
        428 => {
            let _ = ((l.v326.wrapping_add(160_i64)), 3_i64);
            let _ = ((l.v326.wrapping_add(168_i64)), (l.v7 as i64));
            let _ = ((l.v326.wrapping_add(176_i64)), l.v334);
            let _ = ((l.v326.wrapping_add(184_i64)), (l.v7 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 6_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v326);
            let _ = ((0_i64.wrapping_add(3_i64)), 6_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = sub_afad50(&[0_i64, l.v456, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 429 } else { 430 });
        }
        429 => {
            let _ = sub_afaf30(&[0_i64, l.v322, l.v320, l.v321]);
            return Some(430);
        }
        430 => {
            l.v7 = ((l.v430.wrapping_add(0_i64)) as u64);
            l.v315 = l.v431;
            l.v5 = (l.v440 as u64);
            l.v323 = l.src;
            return Some(431);
        }
        431 => {
            let _ = qmemcpy(&[l.v445, l.v456, 24_i64]);
            return Some(if (l.v4 != 0_i64) { 432 } else { 433 });
        }
        432 => {
            let _ = free(&[l.v323]);
            return Some(433);
        }
        433 => {
            return Some(if (l.v419 != 0_i64) { 434 } else { 435 });
        }
        434 => {
            let _ = free(&[l.v315]);
            return Some(435);
        }
        435 => {
            return Some(if ((l.v5 as i64) != 0_i64) { 436 } else { 437 });
        }
        436 => {
            let _ = sub_afaf30(&[l.v282, l.v322, l.v320, l.v321]);
            let _ = sub_afaf30(&[(l.v282.wrapping_add(32_i64)), l.v339, l.v337, l.v338]);
            let _ = sub_afaf30(&[(l.v282.wrapping_add(64_i64)), l.v342, l.v340, l.v341]);
            let _ = sub_afaf30(&[(l.v282.wrapping_add(96_i64)), l.v345, l.v343, l.v344]);
            let _ = sub_afaf30(&[(l.v282.wrapping_add(128_i64)), l.v348, l.v346, l.v347]);
            let _ = sub_afaf30(&[(l.v7 as i64), l.v351, l.v349, l.v350]);
            let _ = free(&[l.v282]);
            return Some(437);
        }
        437 => {
            let _ = ((l.v444.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v444.wrapping_add(2_i64)), 0_i64);
            l.v4 = (0_i64.wrapping_add(2_i64));
            let _ = sub_b70a60(&[0_i64, 0_i64, 11_i64]);
            l.v352 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 438 } else { 459 });
        }
        438 => {
            l.v353 = (0_i64.wrapping_add(1_i64));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v451 = ((0_i64.wrapping_add(1_i64)) as i128);
            let _ = sub_5f3650(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 439 } else { 440 });
        }
        439 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = sub_5f3760(&[0_i64]);
            return Some(441);
        }
        _ => None,
    }
}

// split-helper 12/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part11(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            let _ = (0_i64, 0_i64);
            return Some(441);
        }
        441 => {
            return Some(if (l.v352 != 0_i64) { 442 } else { 443 });
        }
        442 => {
            let _ = free(&[l.v353]);
            return Some(443);
        }
        443 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 255_i64) { 444 } else { 458 });
        }
        444 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 445 } else { 456 });
        }
        445 => {
            l.v354 = (0_i64.wrapping_add(2_i64));
            l.v7 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v355 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 446 } else { 452 });
        }
        446 => {
            l.v83 = 8_i64;
            l.v356 = malloc(&[8_i64]);
            return Some(if (l.v356 == 0_i64) { 447 } else { 449 });
        }
        447 => {
            return Some(570);
        }
        448 => {
            return Some(449);
        }
        449 => {
            let _ = (l.v356, 8315171461236286834_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v356);
            let _ = ((0_i64.wrapping_add(2_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR128__(&[l.v354, (l.v7 as i64)]));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v355);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = sub_5944d0(&[0_i64, l.v444, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 450 } else { 451 });
        }
        450 => {
            let _ = sub_5946b0(&[0_i64]);
            return Some(451);
        }
        451 => {
            return Some(455);
        }
        452 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 453 } else { 454 });
        }
        453 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(454);
        }
        454 => {
            return Some(455);
        }
        455 => {
            return Some(457);
        }
        456 => {
            let _ = sub_5946b0(&[0_i64]);
            return Some(457);
        }
        457 => {
            return Some(458);
        }
        458 => {
            return Some(459);
        }
        459 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 12_i64]);
            l.v357 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 460 } else { 481 });
        }
        460 => {
            l.v358 = (0_i64.wrapping_add(1_i64));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v451 = ((0_i64.wrapping_add(1_i64)) as i128);
            let _ = sub_5f3650(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 461 } else { 462 });
        }
        461 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = sub_5f3760(&[0_i64]);
            return Some(463);
        }
        462 => {
            let _ = (0_i64, 0_i64);
            return Some(463);
        }
        463 => {
            return Some(if (l.v357 != 0_i64) { 464 } else { 465 });
        }
        464 => {
            let _ = free(&[l.v358]);
            return Some(465);
        }
        465 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 255_i64) { 466 } else { 480 });
        }
        466 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 467 } else { 478 });
        }
        467 => {
            l.v359 = (0_i64.wrapping_add(2_i64));
            l.v7 = ((0_i64.wrapping_add(1_i64)) as u64);
            l.v360 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 468 } else { 474 });
        }
        468 => {
            l.v83 = 6_i64;
            l.v361 = malloc(&[6_i64]);
            return Some(if (l.v361 == 0_i64) { 469 } else { 471 });
        }
        469 => {
            return Some(570);
        }
        470 => {
            return Some(471);
        }
        471 => {
            let _ = ((l.v361.wrapping_add(2_i64)), 29541_i64);
            let _ = (l.v361, 1886348147_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 6_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v361);
            let _ = ((0_i64.wrapping_add(2_i64)), 6_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR128__(&[l.v359, (l.v7 as i64)]));
            let _ = ((0_i64.wrapping_add(3_i64)), l.v360);
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = sub_5944d0(&[0_i64, l.v444, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 472 } else { 473 });
        }
        472 => {
            let _ = sub_5946b0(&[0_i64]);
            return Some(473);
        }
        473 => {
            return Some(477);
        }
        474 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 475 } else { 476 });
        }
        475 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(476);
        }
        476 => {
            return Some(477);
        }
        477 => {
            return Some(479);
        }
        478 => {
            let _ = sub_5946b0(&[0_i64]);
            return Some(479);
        }
        479 => {
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part12(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5944d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5948f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5f3760 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6ba900 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70a60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(481);
        }
        481 => {
            let _ = sub_b70a60(&[0_i64, 0_i64, 12_i64]);
            l.v362 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 482 } else { 483 });
        }
        482 => {
            l.v364 = l.v443;
            return Some(504);
        }
        483 => {
            l.v363 = (0_i64.wrapping_add(1_i64));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            l.v451 = ((0_i64.wrapping_add(1_i64)) as i128);
            let _ = sub_5f3650(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 484 } else { 485 });
        }
        484 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            let _ = sub_5f3760(&[0_i64]);
            return Some(486);
        }
        485 => {
            let _ = (0_i64, 0_i64);
            return Some(486);
        }
        486 => {
            return Some(if (l.v362 != 0_i64) { 487 } else { 488 });
        }
        487 => {
            let _ = free(&[l.v363]);
            return Some(488);
        }
        488 => {
            l.v364 = l.v443;
            return Some(if ((0_i64.wrapping_add(0_i64)) != 255_i64) { 489 } else { 503 });
        }
        489 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 4_i64) { 490 } else { 501 });
        }
        490 => {
            l.v365 = (0_i64.wrapping_add(2_i64));
            l.v4 = (0_i64.wrapping_add(1_i64));
            l.v7 = ((0_i64.wrapping_add(3_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 491 } else { 497 });
        }
        491 => {
            l.v83 = 6_i64;
            l.v366 = malloc(&[6_i64]);
            return Some(if (l.v366 == 0_i64) { 492 } else { 494 });
        }
        492 => {
            return Some(570);
        }
        493 => {
            return Some(494);
        }
        494 => {
            let _ = ((l.v366.wrapping_add(2_i64)), 29541_i64);
            let _ = (l.v366, 1734438249_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 6_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v366);
            let _ = ((0_i64.wrapping_add(2_i64)), 6_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), __PAIR128__(&[l.v365, l.v4]));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v7 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 4_i64);
            let _ = sub_5944d0(&[0_i64, l.v444, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 495 } else { 496 });
        }
        495 => {
            let _ = sub_5946b0(&[0_i64]);
            return Some(496);
        }
        496 => {
            l.v364 = l.v443;
            return Some(500);
        }
        497 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 498 } else { 499 });
        }
        498 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(499);
        }
        499 => {
            return Some(500);
        }
        500 => {
            return Some(502);
        }
        501 => {
            let _ = sub_5946b0(&[0_i64]);
            return Some(502);
        }
        502 => {
            return Some(503);
        }
        503 => {
            return Some(504);
        }
        504 => {
            let _ = sub_b70a60(&[l.v478, 0_i64, 12_i64]);
            return Some(if ((l.v478.wrapping_add(0_i64)) == -1_i64) { 505 } else { 507 });
        }
        505 => {
            return Some(521);
        }
        506 => {
            return Some(507);
        }
        507 => {
            let _ = sub_6ba900(&[0_i64, l.v478]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 255_i64) { 508 } else { 510 });
        }
        508 => {
            return Some(521);
        }
        509 => {
            return Some(510);
        }
        510 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) != 5_i64) { 511 } else { 513 });
        }
        511 => {
            let _ = sub_5946b0(&[0_i64]);
            return Some(521);
        }
        512 => {
            return Some(513);
        }
        513 => {
            return Some(if ((0_i64.wrapping_add(3_i64)) == 0_i64) { 514 } else { 516 });
        }
        514 => {
            let _ = sub_5948f0(&[(0_i64.wrapping_add(1_i64))]);
            return Some(520);
        }
        515 => {
            return Some(516);
        }
        516 => {
            l.v367 = malloc(&[8_i64]);
            return Some(if (l.v367 != 0_i64) { 517 } else { 535 });
        }
        517 => {
            let _ = (l.v367, 8319403532946075500_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v367);
            let _ = ((0_i64.wrapping_add(2_i64)), 8_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), (0_i64.wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 5_i64);
            let _ = sub_5944d0(&[0_i64, l.v444, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 518 } else { 519 });
        }
        518 => {
            let _ = sub_5946b0(&[0_i64]);
            return Some(519);
        }
        519 => {
            return Some(520);
        }
        _ => None,
    }
}

// split-helper 14/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part13(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5948f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4f750 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afad50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afaf30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v364 = l.v443;
            return Some(521);
        }
        521 => {
            l.v368 = (l.v445.wrapping_add(2_i64));
            return Some(if ((l.v445.wrapping_add(2_i64)) != 0_i64) { 522 } else { 523 });
        }
        522 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v445, 24_i64]);
            l.v369 = 1_i64;
            return Some(524);
        }
        523 => {
            l.v369 = 0_i64;
            return Some(524);
        }
        524 => {
            l.v370 = (l.v420.wrapping_add(26096_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), l.v369);
            return Some(if ((l.v444.wrapping_add(2_i64)) != 0_i64) { 525 } else { 528 });
        }
        525 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v444, 24_i64]);
            let _ = ((0_i64.wrapping_add(0_i64)), 1_i64);
            let _ = sub_a4f750(&[0_i64, l.v370, 0_i64, 0_i64]);
            l.v371 = l.v364;
            l.v372 = (l.v364.wrapping_add(145_i64));
            return Some(if (l.v372 == (l.v371.wrapping_add(143_i64))) { 526 } else { 527 });
        }
        526 => {
            let _ = sub_18c310(&[(l.v371.wrapping_add(143_i64))]);
            return Some(527);
        }
        527 => {
            l.v373 = (l.v371.wrapping_add(144_i64));
            l.v374 = (l.v372.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v373.wrapping_add(l.v374)), -9223372036854775799_i64);
            let _ = ((l.v373.wrapping_add((l.v374.wrapping_add(8_i64)))), _mm_loadu_si128(&[0_i64]));
            let _ = ((l.v373.wrapping_add((l.v374.wrapping_add(24_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v371.wrapping_add(145_i64)), (l.v372.wrapping_add(1_i64)));
            return Some(531);
        }
        528 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = sub_a4f750(&[0_i64, l.v370, 0_i64, 0_i64]);
            l.v375 = l.v364;
            l.v376 = (l.v364.wrapping_add(145_i64));
            return Some(if (l.v376 == (l.v375.wrapping_add(143_i64))) { 529 } else { 530 });
        }
        529 => {
            let _ = sub_18c310(&[(l.v375.wrapping_add(143_i64))]);
            return Some(530);
        }
        530 => {
            l.v377 = (l.v375.wrapping_add(144_i64));
            l.v378 = (l.v376.wrapping_shl((6_i64 as u32)));
            let _ = ((l.v377.wrapping_add(l.v378)), -9223372036854775799_i64);
            let _ = ((l.v377.wrapping_add((l.v378.wrapping_add(8_i64)))), _mm_loadu_si128(&[0_i64]));
            let _ = ((l.v377.wrapping_add((l.v378.wrapping_add(24_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v375.wrapping_add(145_i64)), (l.v376.wrapping_add(1_i64)));
            let _ = sub_5948f0(&[l.v444]);
            return Some(531);
        }
        531 => {
            return Some(if (l.v368 == 0_i64) { 532 } else { 533 });
        }
        532 => {
            let _ = sub_5948f0(&[l.v445]);
            return Some(533);
        }
        533 => {
            return None;
        }
        534 => {
            return Some(535);
        }
        535 => {
            return Some(536);
        }
        536 => {
            let _ = sub_16c973(&[1_i64, 8_i64]);
            return Some(537);
        }
        537 => {
            l.v212 = 5_i64;
            l.v211 = 0_i64;
            l.v210 = l.v472;
            l.v379 = l.v473;
            return Some(538);
        }
        538 => {
            l.v417 = l.v379;
            return Some(206);
        }
        539 => {
            return Some(540);
        }
        540 => {
            return Some(541);
        }
        541 => {
            l.a1 = ((l.v6.wrapping_add((l.v5 as i64))) as u64);
            return Some(if ((l.v430.wrapping_add(0_i64)) <= (l.a1 as i64)) { 542 } else { 543 });
        }
        542 => {
            let _ = sub_172658(&[(l.a1 as i64), (l.v430.wrapping_add(0_i64)), 0_i64]);
            return Some(543);
        }
        543 => {
            l.v99 = (((l.a3 as i64).wrapping_add((56_i64.wrapping_mul((l.a1 as i64))))) as u64);
            l.v100 = (((((l.v100 as i64) >> 32) << 32) | ((((l.v99 as i64).wrapping_add(40_i64)) as u32) as i64)));
            return Some(if (l.v100 != ((l.v99 as i64).wrapping_add(32_i64))) { 544 } else { 561 });
        }
        544 => {
            l.v83 = ((l.v99 as i64).wrapping_add(8_i64));
            return Some(if (l.v83 < 0_i64) { 545 } else { 547 });
        }
        545 => {
            return Some(564);
        }
        546 => {
            return Some(547);
        }
        547 => {
            l.v4 = l.a2;
            return Some(if (l.v83 != 0_i64) { 548 } else { 552 });
        }
        548 => {
            l.src = (l.v99 as i64);
            l.v101 = malloc(&[l.v83]);
            return Some(if (l.v101 == 0_i64) { 549 } else { 551 });
        }
        549 => {
            return Some(570);
        }
        550 => {
            return Some(551);
        }
        551 => {
            l.v102 = l.v101;
            let _ = memcpy(&[l.v101, l.src, l.v83]);
            l.v100 = (((((l.v100 as i64) >> 32) << 32) | ((((l.v99 as i64).wrapping_add(40_i64)) as u32) as i64)));
            return Some(553);
        }
        552 => {
            l.v102 = 1_i64;
            return Some(553);
        }
        553 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v83);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v102);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v83);
            return Some(if (__OFSUB__(&[(l.v100.wrapping_neg()), 1_i64]) != 0_i64) { 554 } else { 555 });
        }
        554 => {
            l.v103 = (0_i64 as i8);
            return Some(558);
        }
        555 => {
            l.v100 = l.v100;
            return Some(if (l.v100 < 0_i64) { 556 } else { 557 });
        }
        556 => {
            l.v100 = l.v100;
            return Some(557);
        }
        557 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v100.wrapping_shr((31_i64 as u32))));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v100);
            l.v103 = (2_i64 as i8);
            return Some(558);
        }
        558 => {
            l.v9 = l.v420;
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v103 as i64));
            let _ = sub_afad50(&[0_i64, l.v456, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 559 } else { 560 });
        }
        559 => {
            let _ = sub_afaf30(&[0_i64, l.v106, l.v104, l.v105]);
            return Some(560);
        }
        _ => None,
    }
}

// split-helper 15/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part14(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7c9060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89d5f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afad50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afaf30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b47780 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            l.a2 = l.v4;
            l.a3 = ((l.v412 as i64) as u64);
            return Some(561);
        }
        561 => {
            l.v107 = (((((l.v107 as i64) >> 32) << 32) | ((((l.v99 as i64).wrapping_add(44_i64)) as u32) as i64)));
            return Some(if (l.v107 == ((l.v99 as i64).wrapping_add(36_i64))) { 183 } else { 562 });
        }
        562 => {
            l.v83 = ((l.v99 as i64).wrapping_add(24_i64));
            return Some(if (l.v83 < 0_i64) { 563 } else { 565 });
        }
        563 => {
            return Some(564);
        }
        564 => {
            let _ = sub_16c9a0(&[(l.a1 as i64), l.a2, (l.a3 as i64)]);
            return Some(565);
        }
        565 => {
            l.v4 = l.a2;
            return Some(if (l.v83 != 0_i64) { 566 } else { 572 });
        }
        566 => {
            l.src = ((l.v99 as i64).wrapping_add(16_i64));
            l.v108 = malloc(&[l.v83]);
            return Some(if (l.v108 != 0_i64) { 567 } else { 569 });
        }
        567 => {
            l.v109 = l.v108;
            let _ = memcpy(&[l.v108, l.src, l.v83]);
            l.v107 = (((((l.v107 as i64) >> 32) << 32) | ((((l.v99 as i64).wrapping_add(44_i64)) as u32) as i64)));
            return Some(573);
        }
        568 => {
            return Some(569);
        }
        569 => {
            return Some(570);
        }
        570 => {
            let _ = sub_16c973(&[1_i64, l.v83]);
            let _ = sub_89d5f0(&[l.v410, l.v411, l.v409]);
            return None;
        }
        571 => {
            return Some(572);
        }
        572 => {
            l.v109 = 1_i64;
            return Some(573);
        }
        573 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v83);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v109);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v83);
            return Some(if (__OFSUB__(&[(l.v107.wrapping_neg()), 1_i64]) != 0_i64) { 574 } else { 575 });
        }
        574 => {
            l.v110 = (0_i64 as i8);
            return Some(578);
        }
        575 => {
            l.v107 = l.v107;
            return Some(if (l.v107 < 0_i64) { 576 } else { 577 });
        }
        576 => {
            l.v107 = l.v107;
            return Some(577);
        }
        577 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v107.wrapping_shr((31_i64 as u32))));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v107);
            l.v110 = (2_i64 as i8);
            return Some(578);
        }
        578 => {
            l.v9 = l.v420;
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v110 as i64));
            let _ = sub_afad50(&[0_i64, l.v456, 0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 579 } else { 580 });
        }
        579 => {
            let _ = sub_afaf30(&[0_i64, l.v113, l.v111, l.v112]);
            return Some(580);
        }
        580 => {
            return Some(181);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(584);
        }
        583 => {
            l.v4 = 8_i64;
            l.v440 = 0_i64;
            return Some(584);
        }
        584 => {
            return Some(if ((l.v63 as i64) != 0_i64) { 585 } else { 590 });
        }
        585 => {
            l.v143 = (l.v430.wrapping_add(0_i64));
            l.v144 = l.v4;
            l.i = ((l.v63 as i64) as u64);
            return Some(586);
        }
        586 => {
            return Some(if ((l.i as i64) != 0_i64) { 587 } else { 589 });
        }
        587 => {
            let _ = sub_7c9060(&[0_i64, l.v143]);
            let _ = ((l.v144.wrapping_add(32_i64)), (l.v451 as i64));
            l.v146 = (0_i64 as i128);
            let _ = ((l.v144.wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v144, (l.v146 as i64));
            l.v144 = (l.v144 as i64).wrapping_add(40_i64);
            l.v143 = (l.v143 as i64).wrapping_add(32_i64);
            return Some(586);
        }
        588 => {
            l.i = (l.i as i64).wrapping_sub(1_i64) as u64;
            return Some(586);
        }
        589 => {
            return Some(590);
        }
        590 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v440);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v4);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v63 as i64));
            l.v75 = l.src;
            return Some(if ((l.v431 != 2_i64) || (l.src != 25190_i64)) { 591 } else { 599 });
        }
        591 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v451 as i64), (l.v412 as i64));
            let _ = (((l.v451 as i64).wrapping_add(1_i64)), l.src);
            let _ = ((l.v452 as i64), l.v431);
            let _ = ((0_i64.wrapping_add(0_i64)), 22_i64);
            let _ = sub_b47780(&[(l.v420.wrapping_add(84064_i64)), 0_i64]);
            return Some(if ((l.v63 as i64) != 0_i64) { 592 } else { 595 });
        }
        592 => {
            l.v147 = (l.v430.wrapping_add(0_i64));
            return Some(593);
        }
        593 => {
            let _ = sub_5946b0(&[l.v147]);
            l.v147 = (l.v147 as i64).wrapping_add(32_i64);
            l.v63 = (l.v63 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v63 as i64) != 0_i64) { 593 } else { 594 });
        }
        594 => {
            return Some(595);
        }
        595 => {
            return Some(if (l.v441 != 0_i64) { 596 } else { 597 });
        }
        596 => {
            let _ = free(&[(l.v430.wrapping_add(0_i64))]);
            return Some(597);
        }
        597 => {
            return None;
        }
        598 => {
            return Some(599);
        }
        599 => {
            l.v437 = ((l.v437 as i64).wrapping_add(32_i64) as u64);
            return Some(if (0_i64 >= 2_i64) { 600 } else { 601 });
        }
        _ => None,
    }
}

// split-helper 16/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part15(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5949d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_609f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89d5f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e14d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 18_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 18_i64);
            let _ = ((l.v451 as i64), 0_i64);
            let _ = sub_600450(&[0_i64, 0_i64, 2_i64, 0_i64]);
            return Some(601);
        }
        601 => {
            let _ = sub_609f90(&[0_i64]);
            let _ = sub_5949d0(&[(l.v437 as i64)]);
            return Some(if ((l.v412 as i64) != 0_i64) { 602 } else { 604 });
        }
        602 => {
            return Some(882);
        }
        603 => {
            return Some(604);
        }
        604 => {
            return None;
        }
        605 => {
            return Some(606);
        }
        606 => {
            let _ = sub_89d5f0(&[(l.a1 as i64), l.a2, ((l.a3 as i64).wrapping_add(8_i64))]);
            return None;
        }
        607 => {
            return Some(608);
        }
        608 => {
            l.v457 = ((l.a3 as i64).wrapping_add(8_i64));
            l.v75 = ((l.a3 as i64).wrapping_add(16_i64));
            l.v76 = ((l.a3 as i64).wrapping_add(24_i64));
            return Some(if (l.v76 == 0_i64) { 609 } else { 611 });
        }
        609 => {
            l.v465 = 0_i64;
            l.v468 = 0_i64;
            return Some(875);
        }
        610 => {
            return Some(611);
        }
        611 => {
            l.v77 = l.a2;
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.a3 as i64).wrapping_add(16_i64)));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v76);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v451 as i64), l.v75);
            let _ = (((l.v451 as i64).wrapping_add(1_i64)), l.v76);
            let _ = sub_9e14d0(&[0_i64, 0_i64]);
            l.v5 = ((0_i64.wrapping_add(0_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 612 } else { 941 });
        }
        612 => {
            l.v439 = l.v75;
            l.v446 = (l.v9.wrapping_add(26096_i64));
            let _ = qmemcpy(&[l.v444, (0_i64.wrapping_add(1_i64)), 31_i64]);
            let _ = qmemcpy(&[l.v445, (0_i64.wrapping_add(1_i64)), 31_i64]);
            let _ = (0_i64, 0_i64);
            l.v4 = (l.v9.wrapping_add(26112_i64));
            l.v420 = l.v9;
            l.v443 = l.v77;
            return Some(if (l.v4 == 0_i64) { 613 } else { 615 });
        }
        613 => {
            return Some(638);
        }
        614 => {
            return Some(615);
        }
        615 => {
            l.v447 = (((((l.v447 as i64) >> 8) << 8) | (((0_i64.wrapping_add(0_i64)) as u8) as i64)));
            l.v78 = (l.v9.wrapping_add(26104_i64));
            l.v437 = ((24_i64.wrapping_mul(l.v4)) as u64);
            l.v79 = malloc(&[(24_i64.wrapping_mul(l.v4))]);
            return Some(if (l.v79 == 0_i64) { 616 } else { 619 });
        }
        616 => {
            return Some(617);
        }
        617 => {
            let _ = sub_16c973(&[8_i64, (l.v437 as i64)]);
            return Some(277);
        }
        618 => {
            return Some(619);
        }
        619 => {
            l.v448 = l.v79;
            l.v80 = (l.v79.wrapping_add(2_i64));
            l.v81 = (l.v78.wrapping_add(96_i64));
            return Some(620);
        }
        620 => {
            l.v83 = l.v81;
            return Some(if (l.v81 != 0_i64) { 621 } else { 625 });
        }
        621 => {
            l.v84 = (l.v81.wrapping_sub(1_i64));
            l.v85 = malloc(&[l.v81]);
            return Some(if (l.v85 == 0_i64) { 622 } else { 624 });
        }
        622 => {
            return Some(570);
        }
        623 => {
            return Some(624);
        }
        624 => {
            l.v82 = l.v85;
            let _ = memcpy(&[l.v85, l.v84, l.v83]);
            return Some(626);
        }
        625 => {
            l.v82 = 1_i64;
            return Some(626);
        }
        626 => {
            let _ = ((l.v80.wrapping_sub(2_i64)), l.v83);
            let _ = ((l.v80.wrapping_sub(1_i64)), l.v82);
            let _ = (l.v80, l.v83);
            l.v80 = (l.v80 as i64).wrapping_add(3_i64);
            l.v81 = (l.v81 as i64).wrapping_add(63_i64);
            l.v4 = (l.v4 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v4 != 0_i64) { 620 } else { 627 });
        }
        627 => {
            l.v449 = (l.v448.wrapping_add((l.v437 as i64)));
            l.v9 = l.v420;
            l.v460 = (l.v420.wrapping_add(26120_i64));
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((l.v447 as u8) as i64))) as u64);
            l.v458 = (0_i64.wrapping_add(2_i64));
            l.v459 = (0_i64.wrapping_add(1_i64));
            l.v461 = (((((l.v461 as i64) >> 8) << 8) | (((if ((l.v447 != 5_i64) || ((0_i64.wrapping_add(1_i64)) == 0_i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v437 = ((l.v437 as i64).wrapping_sub(24_i64) as u64);
            l.v123 = (l.v448.wrapping_add(32_i64));
            l.v124 = l.v448;
            return Some(628);
        }
        628 => {
            return Some(if true { 629 } else { 940 });
        }
        629 => {
            return Some(if (l.v124 == -1_i64) { 630 } else { 890 });
        }
        630 => {
            return Some(if (l.v449 != (l.v124.wrapping_add(3_i64))) { 631 } else { 636 });
        }
        631 => {
            l.v167 = (({ let _d = 24_i64; if _d == 0 { 0_i64 } else { (l.v437 as i64).wrapping_div(_d) } }) as u64);
            return Some(632);
        }
        632 => {
            return Some(if ((l.v123.wrapping_sub(1_i64)) != 0_i64) { 633 } else { 634 });
        }
        633 => {
            return Some(634);
        }
        634 => {
            l.v123 = (l.v123 as i64).wrapping_add(3_i64);
            l.v167 = (l.v167 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v167 as i64) != 0_i64) { 632 } else { 635 });
        }
        635 => {
            return Some(636);
        }
        636 => {
            return Some(637);
        }
        637 => {
            let _ = free(&[l.v448]);
            return Some(638);
        }
        638 => {
            return Some(if (((l.v5 as i64) == 5_i64) && ((0_i64.wrapping_add(1_i64)) != 0_i64)) { 639 } else { 700 });
        }
        639 => {
            l.srcb = (0_i64.wrapping_add(2_i64));
            let _ = ((l.v430.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.j = (0_i64.wrapping_add(1_i64));
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part16(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(if true { 641 } else { 659 });
        }
        641 => {
            l.v169 = (l.j.wrapping_add(360_i64));
            l.v415 = l.j;
            l.v431 = (l.j.wrapping_add(626_i64));
            l.v170 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v431))));
            l.v171 = -1_i64;
            return Some(643);
        }
        642 => {
            l.j = (l.v415.wrapping_add(((8_i64.wrapping_mul(l.v171)).wrapping_add(632_i64))));
            return Some(640);
        }
        643 => {
            return Some(if (l.v170 == 0_i64) { 644 } else { 646 });
        }
        644 => {
            l.v171 = l.v431;
            return Some(655);
        }
        645 => {
            return Some(646);
        }
        646 => {
            l.v172 = (l.v169.wrapping_add(24_i64));
            l.v173 = ((l.v169.wrapping_add(16_i64)) as u64);
            l.v174 = (((l.v173 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v173 as i64) >= 8_i64) { 647 } else { 648 });
        }
        647 => {
            l.v173 = (8_i64 as u64);
            return Some(648);
        }
        648 => {
            l.v175 = ((l.v174 as i64).wrapping_neg());
            l.v176 = (memcmp(&[0_i64, (l.v169.wrapping_add(8_i64)), (l.v173 as i64)]) as i32);
            return Some(if ((l.v176 as i64) != 0_i64) { 649 } else { 650 });
        }
        649 => {
            l.v175 = (l.v176 as i64);
            return Some(650);
        }
        650 => {
            l.v177 = (((if (l.v175 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v175 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v171 = (l.v171 as i64).wrapping_add(1_i64) as i64;
            l.v170 = (l.v170 as i64).wrapping_sub(24_i64);
            l.v169 = l.v172;
            return Some(if ((l.v177 as i64) == 1_i64) { 643 } else { 651 });
        }
        651 => {
            return Some(if ((l.v177 as i64) == 0_i64) { 652 } else { 654 });
        }
        652 => {
            return Some(659);
        }
        653 => {
            return Some(654);
        }
        654 => {
            return Some(655);
        }
        655 => {
            l.v178 = (l.v430.wrapping_add(0_i64));
            return Some(if (l.srcb == 0_i64) { 656 } else { 658 });
        }
        656 => {
            l.v189 = 0_i64;
            return Some(669);
        }
        657 => {
            return Some(658);
        }
        658 => {
            l.srcb = (l.srcb as i64).wrapping_sub(1_i64) as i64;
            return Some(640);
        }
        659 => {
            l.v186 = (32_i64.wrapping_mul(l.v171));
            l.v178 = (l.v430.wrapping_add(0_i64));
            return Some(if ((l.v415.wrapping_add(l.v186)) != 5_i64) { 660 } else { 662 });
        }
        660 => {
            l.v189 = 0_i64;
            return Some(669);
        }
        661 => {
            return Some(662);
        }
        662 => {
            l.v187 = (l.v186.wrapping_add(l.v415));
            return Some(if ((l.v186.wrapping_add((l.v415.wrapping_add(24_i64)))) == 0_i64) { 663 } else { 665 });
        }
        663 => {
            let _ = ((l.v462 as i64), 0_i64);
            l.v463 = 0_i64;
            l.v189 = 1_i64;
            return Some(669);
        }
        664 => {
            return Some(665);
        }
        665 => {
            l.v188 = (l.v187.wrapping_add(8_i64));
            return Some(if (l.v188 == 0_i64) { 666 } else { 668 });
        }
        666 => {
            return Some(697);
        }
        667 => {
            return Some(668);
        }
        668 => {
            let _ = sub_a1bef0(&[(l.v462 as i64), l.v188, (l.v187.wrapping_add(16_i64))]);
            l.v189 = 1_i64;
            return Some(669);
        }
        669 => {
            l.v431 = l.v189;
            l.k = (0_i64.wrapping_add(2_i64));
            return Some(670);
        }
        670 => {
            return Some(if true { 671 } else { 689 });
        }
        671 => {
            l.v216 = (l.v178.wrapping_add(180_i64));
            let _ = ((l.v430.wrapping_add(0_i64)), l.v178);
            l.srcd = (l.v178.wrapping_add(313_i64));
            l.v217 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.srcd))));
            l.v218 = -1_i64;
            return Some(673);
        }
        672 => {
            l.k = (l.k as i64).wrapping_sub(1_i64) as i64;
            return Some(670);
        }
        673 => {
            return Some(if (l.v217 == 0_i64) { 674 } else { 676 });
        }
        674 => {
            l.v218 = l.srcd;
            return Some(685);
        }
        675 => {
            return Some(676);
        }
        676 => {
            l.v219 = (l.v216.wrapping_add(12_i64));
            l.v220 = ((l.v216.wrapping_add(2_i64)) as u64);
            l.v221 = (((l.v220 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v220 as i64) >= 9_i64) { 677 } else { 678 });
        }
        677 => {
            l.v220 = (9_i64 as u64);
            return Some(678);
        }
        678 => {
            l.v222 = ((l.v221 as i64).wrapping_neg());
            l.v223 = (memcmp(&[0_i64, (l.v216.wrapping_add(1_i64)), (l.v220 as i64)]) as i32);
            return Some(if ((l.v223 as i64) != 0_i64) { 679 } else { 680 });
        }
        679 => {
            l.v222 = (l.v223 as i64);
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part17(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5948f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89f7f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a1bef0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_af8940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            l.v224 = (((if (l.v222 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v222 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v218 = (l.v218 as i64).wrapping_add(1_i64) as i64;
            l.v217 = (l.v217 as i64).wrapping_sub(24_i64);
            l.v216 = l.v219;
            return Some(if ((l.v224 as i64) == 1_i64) { 673 } else { 681 });
        }
        681 => {
            return Some(if ((l.v224 as i64) == 0_i64) { 682 } else { 684 });
        }
        682 => {
            return Some(689);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(685);
        }
        685 => {
            l.v180 = 0_i64;
            return Some(if (l.k == 0_i64) { 686 } else { 688 });
        }
        686 => {
            return Some(699);
        }
        687 => {
            return Some(688);
        }
        688 => {
            l.v178 = ((l.v430.wrapping_add(0_i64)).wrapping_add((l.v218.wrapping_add(79_i64))));
            return Some(670);
        }
        689 => {
            l.v225 = (32_i64.wrapping_mul(l.v218));
            return Some(if (((l.v430.wrapping_add(0_i64)).wrapping_add(l.v225)) == 5_i64) { 690 } else { 698 });
        }
        690 => {
            l.v226 = ((l.v430.wrapping_add(0_i64)).wrapping_add(l.v225));
            l.v75 = l.v439;
            l.v179 = l.v431;
            return Some(if (((l.v430.wrapping_add(0_i64)).wrapping_add((l.v225.wrapping_add(24_i64)))) == 0_i64) { 691 } else { 693 });
        }
        691 => {
            let _ = ((l.v454.wrapping_add(0_i64)), 0_i64);
            l.size = (0_i64 as u64);
            l.v180 = 1_i64;
            l.v9 = l.v420;
            return Some(702);
        }
        692 => {
            return Some(693);
        }
        693 => {
            l.v227 = (l.v226.wrapping_add(1_i64));
            l.v9 = l.v420;
            return Some(if (l.v227 != 0_i64) { 694 } else { 696 });
        }
        694 => {
            let _ = sub_a1bef0(&[l.v454, l.v227, (l.v226.wrapping_add(2_i64))]);
            l.v180 = 1_i64;
            return Some(702);
        }
        695 => {
            return Some(696);
        }
        696 => {
            return Some(697);
        }
        697 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(698);
        }
        698 => {
            l.v180 = 0_i64;
            return Some(699);
        }
        699 => {
            l.v9 = l.v420;
            l.v75 = l.v439;
            l.v179 = l.v431;
            return Some(701);
        }
        700 => {
            l.v179 = 0_i64;
            l.v180 = 0_i64;
            l.v75 = l.v439;
            return Some(701);
        }
        701 => {
            return Some(702);
        }
        702 => {
            l.v467 = l.v463;
            l.v466 = ((l.v462 as i64) as i128);
            l.v465 = l.v179;
            l.v468 = l.v180;
            l.v469 = (l.v454.wrapping_add(0_i64));
            l.v470 = (l.v454.wrapping_add(1_i64));
            l.v471 = ((l.size as i64) as u64);
            let _ = sub_9e0100(&[0_i64]);
            return Some(if (l.v179 != 0_i64) { 703 } else { 709 });
        }
        703 => {
            l.v181 = l.v9;
            l.v182 = (l.v9.wrapping_add(50232_i64));
            let _ = sub_89f7f0(&[l.v182, (l.v466 as i64), l.v446]);
            l.v183 = (0_i64 as i8);
            return Some(if ((l.v181.wrapping_add(52538_i64)) == 1_i64) { 704 } else { 707 });
        }
        704 => {
            l.v184 = l.v181;
            return Some(if ((l.v181.wrapping_add(52539_i64)) != 0_i64) { 705 } else { 706 });
        }
        705 => {
            l.v183 = (sub_af8940(&[l.v182]) as i8);
            return Some(706);
        }
        706 => {
            return Some(708);
        }
        707 => {
            l.v184 = l.v181;
            return Some(708);
        }
        708 => {
            l.v9 = l.v184;
            let _ = ((l.v184.wrapping_add(52535_i64)), (l.v183 as i64));
            let _ = sub_5948f0(&[(l.v466 as i64)]);
            l.v75 = l.v439;
            return Some(709);
        }
        709 => {
            l.a2 = l.v443;
            return Some(if (l.v180 == 0_i64) { 710 } else { 712 });
        }
        710 => {
            return Some(875);
        }
        711 => {
            return Some(712);
        }
        712 => {
            l.v416 = l.v470;
            let _ = ((l.v430.wrapping_add(0_i64)), l.v469);
            return Some(if (l.v469 == 0_i64) { 713 } else { 715 });
        }
        713 => {
            return Some(870);
        }
        714 => {
            return Some(715);
        }
        715 => {
            l.v431 = l.v470;
            l.m = (l.v430.wrapping_add(0_i64));
            return Some(716);
        }
        716 => {
            return Some(if true { 717 } else { 735 });
        }
        717 => {
            l.v192 = (l.m.wrapping_add(360_i64));
            l.srcc = l.m;
            l.v440 = (l.m.wrapping_add(313_i64));
            l.v193 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v440))));
            l.v194 = -1_i64;
            return Some(719);
        }
        718 => {
            l.m = (l.srcc.wrapping_add((l.v194.wrapping_add(79_i64))));
            return Some(716);
        }
        719 => {
            return Some(if (l.v193 == 0_i64) { 720 } else { 722 });
        }
        _ => None,
    }
}

// split-helper 19/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part18(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v194 = l.v440;
            return Some(731);
        }
        721 => {
            return Some(722);
        }
        722 => {
            l.v195 = (l.v192.wrapping_add(24_i64));
            l.v196 = ((l.v192.wrapping_add(2_i64)) as u64);
            l.v197 = (((l.v196 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v196 as i64) >= 8_i64) { 723 } else { 724 });
        }
        723 => {
            l.v196 = (8_i64 as u64);
            return Some(724);
        }
        724 => {
            l.v198 = ((l.v197 as i64).wrapping_neg());
            l.v199 = (memcmp(&[0_i64, (l.v192.wrapping_add(1_i64)), (l.v196 as i64)]) as i32);
            return Some(if ((l.v199 as i64) != 0_i64) { 725 } else { 726 });
        }
        725 => {
            l.v198 = (l.v199 as i64);
            return Some(726);
        }
        726 => {
            l.v200 = (((if (l.v198 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v198 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v194 = (l.v194 as i64).wrapping_add(1_i64) as i64;
            l.v193 = (l.v193 as i64).wrapping_sub(24_i64);
            l.v192 = l.v195;
            return Some(if ((l.v200 as i64) == 1_i64) { 719 } else { 727 });
        }
        727 => {
            return Some(if ((l.v200 as i64) == 0_i64) { 728 } else { 730 });
        }
        728 => {
            return Some(735);
        }
        729 => {
            return Some(730);
        }
        730 => {
            return Some(731);
        }
        731 => {
            return Some(if (l.v431 == 0_i64) { 732 } else { 734 });
        }
        732 => {
            return Some(769);
        }
        733 => {
            return Some(734);
        }
        734 => {
            l.v431 = (l.v431 as i64).wrapping_sub(1_i64) as i64;
            return Some(716);
        }
        735 => {
            l.v201 = (l.srcc.wrapping_add((4_i64.wrapping_mul(l.v194))));
            return Some(match l.v201 {
                0_i64 => 737, /* unrecovered variant at 0x898e40 */
                1_i64 => 739, /* unrecovered variant at 0x898e40 */
                2_i64 => 744, /* unrecovered variant at 0x898e40 */
                3_i64 => 755, /* unrecovered variant at 0x898e40 */
                _ => 760, /* unrecovered default arm at 0x898e40 */
            });
        }
        736 => {
            return Some(737);
        }
        737 => {
            return Some(768);
        }
        738 => {
            return Some(739);
        }
        739 => {
            return Some(if ((l.v201.wrapping_add(1_i64)) != 0_i64) { 740 } else { 742 });
        }
        740 => {
            return Some(761);
        }
        741 => {
            return Some(742);
        }
        742 => {
            return Some(768);
        }
        743 => {
            return Some(744);
        }
        744 => {
            l.v214 = (l.v201.wrapping_add(1_i64));
            return Some(if (l.v214 != 0_i64) { 745 } else { 749 });
        }
        745 => {
            return Some(if (l.v214 == 1_i64) { 746 } else { 747 });
        }
        746 => {
            l.v215 = ((l.v201.wrapping_add(2_i64)) as f64);
            return Some(748);
        }
        747 => {
            l.v215 = ((l.v201.wrapping_add(2_i64)) as f64);
            return Some(748);
        }
        748 => {
            return Some(750);
        }
        749 => {
            l.v234 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v201.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v215 = (((_mm_unpackhi_pd(&[(l.v234 as i64), (l.v234 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v234 as i64).wrapping_add(0_i64)))) as f64);
            return Some(750);
        }
        750 => {
            return Some(if ((l.v215 as i64) != ((0.0_f64).to_bits() as i64)) { 751 } else { 753 });
        }
        751 => {
            return Some(761);
        }
        752 => {
            return Some(753);
        }
        753 => {
            return Some(768);
        }
        754 => {
            return Some(755);
        }
        755 => {
            return Some(if ((l.v201.wrapping_add(3_i64)) != 0_i64) { 756 } else { 758 });
        }
        756 => {
            return Some(761);
        }
        757 => {
            return Some(758);
        }
        758 => {
            return Some(768);
        }
        759 => {
            return Some(760);
        }
        _ => None,
    }
}

// split-helper 20/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part19(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f5a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_17799b0(&[l.v201, 0_i64]) != 0_i64) { 762 } else { 764 });
        }
        762 => {
            return Some(763);
        }
        763 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v438 as i64), 0_i64, 0_i64]);
            return Some(764);
        }
        764 => {
            l.v235 = (0_i64.wrapping_add(1_i64));
            l.v236 = (0_i64.wrapping_add(0_i64));
            let _ = sub_a6f5a0(&[0_i64, 11_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v236 != 0_i64) { 765 } else { 766 });
        }
        765 => {
            let _ = free(&[l.v235]);
            return Some(766);
        }
        766 => {
            return Some(768);
        }
        767 => {
            return Some(768);
        }
        768 => {
            return Some(769);
        }
        769 => {
            l.v431 = l.v416;
            l.n = (l.v430.wrapping_add(0_i64));
            return Some(770);
        }
        770 => {
            return Some(if true { 771 } else { 789 });
        }
        771 => {
            l.v238 = (l.n.wrapping_add(360_i64));
            l.srce = l.n;
            l.v440 = (l.n.wrapping_add(313_i64));
            l.v239 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v440))));
            l.v240 = -1_i64;
            return Some(773);
        }
        772 => {
            l.n = (l.srce.wrapping_add((l.v240.wrapping_add(79_i64))));
            return Some(770);
        }
        773 => {
            return Some(if (l.v239 == 0_i64) { 774 } else { 776 });
        }
        774 => {
            l.v240 = l.v440;
            return Some(785);
        }
        775 => {
            return Some(776);
        }
        776 => {
            l.v241 = (l.v238.wrapping_add(24_i64));
            l.v242 = ((l.v238.wrapping_add(2_i64)) as u64);
            l.v243 = (((l.v242 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v242 as i64) >= 6_i64) { 777 } else { 778 });
        }
        777 => {
            l.v242 = (6_i64 as u64);
            return Some(778);
        }
        778 => {
            l.v244 = ((l.v243 as i64).wrapping_neg());
            l.v245 = (memcmp(&[0_i64, (l.v238.wrapping_add(1_i64)), (l.v242 as i64)]) as i32);
            return Some(if ((l.v245 as i64) != 0_i64) { 779 } else { 780 });
        }
        779 => {
            l.v244 = (l.v245 as i64);
            return Some(780);
        }
        780 => {
            l.v246 = (((if (l.v244 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v244 < 0_i64) { 1_i64 } else { 0_i64 }))) as u8);
            l.v240 = (l.v240 as i64).wrapping_add(1_i64) as i64;
            l.v239 = (l.v239 as i64).wrapping_sub(24_i64);
            l.v238 = l.v241;
            return Some(if ((l.v246 as i64) == 1_i64) { 773 } else { 781 });
        }
        781 => {
            return Some(if ((l.v246 as i64) != 255_i64) { 782 } else { 784 });
        }
        782 => {
            return Some(789);
        }
        783 => {
            return Some(784);
        }
        784 => {
            return Some(785);
        }
        785 => {
            return Some(if (l.v431 == 0_i64) { 786 } else { 788 });
        }
        786 => {
            return Some(822);
        }
        787 => {
            return Some(788);
        }
        788 => {
            l.v431 = (l.v431 as i64).wrapping_sub(1_i64) as i64;
            return Some(770);
        }
        789 => {
            l.v247 = (l.srce.wrapping_add((4_i64.wrapping_mul(l.v240))));
            return Some(match l.v247 {
                0_i64 => 791, /* unrecovered variant at 0x898e40 */
                1_i64 => 793, /* unrecovered variant at 0x898e40 */
                2_i64 => 798, /* unrecovered variant at 0x898e40 */
                3_i64 => 806, /* unrecovered variant at 0x898e40 */
                _ => 812, /* unrecovered default arm at 0x898e40 */
            });
        }
        790 => {
            return Some(791);
        }
        791 => {
            return Some(821);
        }
        792 => {
            return Some(793);
        }
        793 => {
            l.v248 = l.v416;
            l.ii = (l.v430.wrapping_add(0_i64));
            return Some(if ((l.v247.wrapping_add(1_i64)) == 1_i64) { 794 } else { 796 });
        }
        794 => {
            return Some(813);
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(826);
        }
        797 => {
            return Some(798);
        }
        798 => {
            l.v250 = (l.v247.wrapping_add(1_i64));
            return Some(if (l.v250 != 0_i64) { 799 } else { 803 });
        }
        799 => {
            return Some(if (l.v250 == 1_i64) { 800 } else { 801 });
        }
        _ => None,
    }
}

// split-helper 21/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part20(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f5a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v251 = ((l.v247.wrapping_add(2_i64)) as f64);
            return Some(802);
        }
        801 => {
            l.v251 = ((l.v247.wrapping_add(2_i64)) as f64);
            return Some(802);
        }
        802 => {
            return Some(804);
        }
        803 => {
            l.v253 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v247.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v251 = (((_mm_unpackhi_pd(&[(l.v253 as i64), (l.v253 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v253 as i64).wrapping_add(0_i64)))) as f64);
            return Some(804);
        }
        804 => {
            l.v252 = ((if ((l.v251 as i64) == ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(807);
        }
        805 => {
            return Some(806);
        }
        806 => {
            l.v252 = ((if ((l.v247.wrapping_add(3_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(807);
        }
        807 => {
            l.v248 = l.v416;
            l.ii = (l.v430.wrapping_add(0_i64));
            return Some(if (!((l.v252 as i64) != 0_i64)) { 808 } else { 810 });
        }
        808 => {
            return Some(813);
        }
        809 => {
            return Some(810);
        }
        810 => {
            return Some(826);
        }
        811 => {
            return Some(812);
        }
        812 => {
            return Some(813);
        }
        813 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_17799b0(&[l.v247, 0_i64]) != 0_i64) { 814 } else { 816 });
        }
        814 => {
            return Some(763);
        }
        815 => {
            return Some(816);
        }
        816 => {
            l.v254 = (0_i64.wrapping_add(1_i64));
            l.v255 = (0_i64.wrapping_add(0_i64));
            let _ = sub_a6f5a0(&[0_i64, 12_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            l.v248 = l.v416;
            l.ii = (l.v430.wrapping_add(0_i64));
            return Some(if (l.v255 == 0_i64) { 817 } else { 819 });
        }
        817 => {
            return Some(826);
        }
        818 => {
            return Some(819);
        }
        819 => {
            let _ = free(&[l.v254]);
            return Some(821);
        }
        820 => {
            return Some(821);
        }
        821 => {
            return Some(822);
        }
        822 => {
            l.v248 = l.v416;
            l.ii = (l.v430.wrapping_add(0_i64));
            return Some(823);
        }
        823 => {
            return Some(if true { 824 } else { 889 });
        }
        824 => {
            return Some(826);
        }
        825 => {
            l.ii = (l.ii.wrapping_add((l.v256.wrapping_add(79_i64))));
            return Some(823);
        }
        826 => {
            l.v258 = (l.ii.wrapping_add(45_i64));
            l.srcf = (l.ii.wrapping_add(313_i64));
            l.v259 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.srcf))));
            l.v256 = -1_i64;
            return Some(827);
        }
        827 => {
            return Some(if (l.v259 == 0_i64) { 828 } else { 830 });
        }
        828 => {
            l.v256 = l.srcf;
            return Some(885);
        }
        829 => {
            return Some(830);
        }
        830 => {
            l.v260 = (l.v258.wrapping_add(24_i64));
            l.v261 = (l.v258.wrapping_add(1_i64));
            l.v262 = ((l.v258.wrapping_add(2_i64)) as u64);
            l.v263 = (6_i64 as u64);
            return Some(if ((l.v262 as i64) < 6_i64) { 831 } else { 832 });
        }
        831 => {
            l.v263 = ((l.v262 as i64) as u64);
            return Some(832);
        }
        832 => {
            l.v264 = (6_i64.wrapping_sub((l.v262 as i64)));
            l.v265 = (memcmp(&[0_i64, l.v261, (l.v263 as i64)]) as i32);
            return Some(if ((l.v265 as i64) != 0_i64) { 833 } else { 834 });
        }
        833 => {
            l.v264 = (l.v265 as i64);
            return Some(834);
        }
        834 => {
            l.v266 = (((if (l.v264 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v264 < 0_i64) { 1_i64 } else { 0_i64 }))) as u8);
            l.v256 = (l.v256 as i64).wrapping_add(1_i64) as i64;
            l.v259 = (l.v259 as i64).wrapping_sub(24_i64);
            l.v258 = l.v260;
            return Some(if ((l.v266 as i64) == 1_i64) { 827 } else { 835 });
        }
        835 => {
            return Some(if ((l.v266 as i64) != 255_i64) { 836 } else { 884 });
        }
        836 => {
            l.v267 = (l.ii.wrapping_add((4_i64.wrapping_mul(l.v256))));
            return Some(match l.v267 {
                0_i64 => 838, /* unrecovered variant at 0x898e40 */
                1_i64 => 840, /* unrecovered variant at 0x898e40 */
                2_i64 => 845, /* unrecovered variant at 0x898e40 */
                3_i64 => 856, /* unrecovered variant at 0x898e40 */
                _ => 861, /* unrecovered default arm at 0x898e40 */
            });
        }
        837 => {
            return Some(838);
        }
        838 => {
            return Some(869);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part21(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17799b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5948f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_78f2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7b6990 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7b7370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_887a00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8a0a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a6f5a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_af8940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(if ((l.v267.wrapping_add(1_i64)) != 1_i64) { 841 } else { 843 });
        }
        841 => {
            return Some(869);
        }
        842 => {
            return Some(843);
        }
        843 => {
            return Some(862);
        }
        844 => {
            return Some(845);
        }
        845 => {
            l.v268 = (l.v267.wrapping_add(1_i64));
            return Some(if (l.v268 != 0_i64) { 846 } else { 850 });
        }
        846 => {
            return Some(if (l.v268 == 1_i64) { 847 } else { 848 });
        }
        847 => {
            l.v269 = ((l.v267.wrapping_add(2_i64)) as f64);
            return Some(849);
        }
        848 => {
            l.v269 = ((l.v267.wrapping_add(2_i64)) as f64);
            return Some(849);
        }
        849 => {
            return Some(851);
        }
        850 => {
            l.v270 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v267.wrapping_add(2_i64)), 0_i64]), 0_i64]) as i128);
            l.v269 = (((_mm_unpackhi_pd(&[(l.v270 as i64), (l.v270 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v270 as i64).wrapping_add(0_i64)))) as f64);
            return Some(851);
        }
        851 => {
            return Some(if ((l.v269 as i64) != ((0.0_f64).to_bits() as i64)) { 852 } else { 854 });
        }
        852 => {
            return Some(862);
        }
        853 => {
            return Some(854);
        }
        854 => {
            return Some(869);
        }
        855 => {
            return Some(856);
        }
        856 => {
            return Some(if ((l.v267.wrapping_add(3_i64)) == 0_i64) { 857 } else { 859 });
        }
        857 => {
            return Some(869);
        }
        858 => {
            return Some(859);
        }
        859 => {
            return Some(862);
        }
        860 => {
            return Some(861);
        }
        861 => {
            return Some(862);
        }
        862 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            return Some(if (sub_17799b0(&[l.v267, 0_i64]) != 0_i64) { 863 } else { 865 });
        }
        863 => {
            return Some(763);
        }
        864 => {
            return Some(865);
        }
        865 => {
            l.v271 = (0_i64.wrapping_add(1_i64));
            l.v272 = (0_i64.wrapping_add(0_i64));
            let _ = sub_a6f5a0(&[0_i64, 12_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if (l.v272 != 0_i64) { 866 } else { 867 });
        }
        866 => {
            let _ = free(&[l.v271]);
            return Some(867);
        }
        867 => {
            return Some(869);
        }
        868 => {
            return Some(869);
        }
        869 => {
            return Some(870);
        }
        870 => {
            l.v273 = sub_78f2d0(&[(l.v430.wrapping_add(0_i64)), l.v416, 0_i64, 8_i64]);
            l.v274 = sub_8a0a40(&[l.v273]);
            l.v75 = l.v439;
            return Some(if (l.v274 != 0_i64) { 871 } else { 874 });
        }
        871 => {
            let _ = sub_887a00(&[0_i64, l.v274]);
            l.v275 = (0_i64.wrapping_add(1_i64));
            let _ = sub_a6f5a0(&[0_i64, 12_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 872 } else { 873 });
        }
        872 => {
            let _ = free(&[l.v275]);
            return Some(873);
        }
        873 => {
            return Some(874);
        }
        874 => {
            l.v9 = l.v420;
            let _ = sub_7b7370(&[l.v420]);
            let _ = sub_5948f0(&[l.v469]);
            l.a2 = l.v443;
            return Some(875);
        }
        875 => {
            l.v276 = (0_i64 as i8);
            return Some(if (((l.v9.wrapping_add(52538_i64)) == 1_i64) && ((l.v9.wrapping_add(52539_i64)) != 0_i64)) { 876 } else { 877 });
        }
        876 => {
            l.v277 = l.v75;
            l.v278 = l.a2;
            l.v276 = (sub_af8940(&[(l.v9.wrapping_add(50232_i64))]) as i8);
            l.a2 = l.v278;
            l.v75 = l.v277;
            return Some(877);
        }
        877 => {
            let _ = ((l.v9.wrapping_add(52535_i64)), (l.v276 as i64));
            let _ = sub_7b6990(&[l.v9, l.a2, 0_i64]);
            return Some(878);
        }
        878 => {
            return Some(if (l.v457 == 0_i64) { 879 } else { 881 });
        }
        879 => {
            return None;
        }
        _ => None,
    }
}

// split-helper 23/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part22(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_a4a440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(881);
        }
        881 => {
            return Some(882);
        }
        882 => {
            let _ = free(&[l.v75]);
            return None;
        }
        883 => {
            return Some(884);
        }
        884 => {
            return Some(885);
        }
        885 => {
            return Some(if (0_i64 == 0_i64) { 886 } else { 888 });
        }
        886 => {
            return Some(870);
        }
        887 => {
            return Some(888);
        }
        888 => {
            return Some(823);
        }
        889 => {
            return Some(890);
        }
        890 => {
            l.v440 = l.v124;
            l.v431 = (l.v124.wrapping_add(3_i64));
            l.srca = l.v123;
            l.v125 = (l.v124.wrapping_add(1_i64));
            l.v5 = ((l.v124.wrapping_add(2_i64)) as u64);
            return Some(if (l.v461 != 0_i64) { 891 } else { 893 });
        }
        891 => {
            return Some(915);
        }
        892 => {
            return Some(893);
        }
        893 => {
            l.v414 = l.v458;
            l.jj = l.v459;
            return Some(894);
        }
        894 => {
            return Some(if true { 895 } else { 913 });
        }
        895 => {
            l.v127 = (l.jj.wrapping_add(180_i64));
            let _ = ((l.v430.wrapping_add(0_i64)), l.jj);
            l.v441 = (l.jj.wrapping_add(313_i64));
            l.v128 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v441))));
            l.v129 = -1_i64;
            return Some(897);
        }
        896 => {
            l.jj = ((l.v430.wrapping_add(0_i64)).wrapping_add((l.v129.wrapping_add(79_i64))));
            return Some(894);
        }
        897 => {
            return Some(if (l.v128 == 0_i64) { 898 } else { 900 });
        }
        898 => {
            l.v129 = l.v441;
            return Some(909);
        }
        899 => {
            return Some(900);
        }
        900 => {
            l.v130 = (l.v127.wrapping_add(12_i64));
            l.v131 = ((l.v127.wrapping_add(2_i64)) as u64);
            l.v132 = ((l.v5 as i64).wrapping_sub((l.v131 as i64)));
            return Some(if ((l.v5 as i64) < (l.v131 as i64)) { 901 } else { 902 });
        }
        901 => {
            l.v131 = ((l.v5 as i64) as u64);
            return Some(902);
        }
        902 => {
            l.v133 = (memcmp(&[l.v125, (l.v127.wrapping_add(1_i64)), (l.v131 as i64)]) as i32);
            return Some(if ((l.v133 as i64) != 0_i64) { 903 } else { 904 });
        }
        903 => {
            l.v132 = (l.v133 as i64);
            return Some(904);
        }
        904 => {
            l.v134 = (((if (l.v132 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v132 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v129 = (l.v129 as i64).wrapping_add(1_i64) as i64;
            l.v128 = (l.v128 as i64).wrapping_sub(24_i64);
            l.v127 = l.v130;
            return Some(if ((l.v134 as i64) == 1_i64) { 897 } else { 905 });
        }
        905 => {
            return Some(if ((l.v134 as i64) == 0_i64) { 906 } else { 908 });
        }
        906 => {
            return Some(913);
        }
        907 => {
            return Some(908);
        }
        908 => {
            return Some(909);
        }
        909 => {
            return Some(if (l.v414 == 0_i64) { 910 } else { 912 });
        }
        910 => {
            return Some(915);
        }
        911 => {
            return Some(912);
        }
        912 => {
            l.v414 = (l.v414 as i64).wrapping_sub(1_i64) as i64;
            return Some(894);
        }
        913 => {
            return Some(if (((l.v430.wrapping_add(0_i64)).wrapping_add((32_i64.wrapping_mul(l.v129)))) == 0_i64) { 914 } else { 921 });
        }
        914 => {
            return Some(915);
        }
        915 => {
            l.v135 = sub_a4a440(&[l.v460, l.v125, (l.v5 as i64)]);
            return Some(if (l.v135 == 0_i64) { 916 } else { 918 });
        }
        916 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 6_i64);
            l.v138 = l.srca;
            return Some(923);
        }
        917 => {
            return Some(918);
        }
        918 => {
            l.v136 = (l.v135 as u64);
            l.v137 = ((l.v420.wrapping_add(26112_i64)) as u64);
            return Some(if (l.v135 >= (l.v137 as i64)) { 919 } else { 920 });
        }
        919 => {
            let _ = sub_172658(&[(l.v136 as i64), (l.v137 as i64), 0_i64]);
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part23(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89d5f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89e2b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89f710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a2f070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a39540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a4a610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b712c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            let _ = sub_a39540(&[0_i64, ((l.v420.wrapping_add(26104_i64)).wrapping_add(((504_i64.wrapping_mul((l.v136 as i64))).wrapping_add(320_i64))))]);
            return Some(922);
        }
        921 => {
            let _ = sub_a2f070(&[0_i64]);
            return Some(922);
        }
        922 => {
            l.v138 = l.srca;
            return Some(923);
        }
        923 => {
            let _ = sub_a4a610(&[0_i64, l.v446, l.v125, (l.v5 as i64), 0_i64, 1_i64, 0_i64, (l.v438 as i64), 0_i64]);
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((l.v447 as u8) as i64))) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 924 } else { 934 });
        }
        924 => {
            l.v139 = (((0_i64.wrapping_add(0_i64)).wrapping_sub(6_i64)) as i8);
            return Some(if ((0_i64.wrapping_add(0_i64)) < 6_i64) { 925 } else { 926 });
        }
        925 => {
            l.v139 = (4_i64 as i8);
            return Some(926);
        }
        926 => {
            return Some(if ((l.v139 as i64) >= 3_i64) { 927 } else { 933 });
        }
        927 => {
            return Some(if ((l.v139 as i64) == 3_i64) { 928 } else { 931 });
        }
        928 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 929 } else { 930 });
        }
        929 => {
            let _ = free(&[(0_i64.wrapping_add(2_i64))]);
            return Some(930);
        }
        930 => {
            return Some(932);
        }
        931 => {
            let _ = sub_9e0100(&[0_i64]);
            return Some(932);
        }
        932 => {
            return Some(933);
        }
        933 => {
            return Some(934);
        }
        934 => {
            return Some(if (l.v440 != 0_i64) { 935 } else { 936 });
        }
        935 => {
            let _ = free(&[l.v125]);
            return Some(936);
        }
        936 => {
            l.v437 = ((l.v437 as i64).wrapping_sub(24_i64) as u64);
            l.v123 = (l.v138.wrapping_add(3_i64));
            l.v124 = l.v431;
            l.v9 = l.v420;
            return Some(if (l.v431 == l.v449) { 937 } else { 939 });
        }
        937 => {
            return Some(637);
        }
        938 => {
            return Some(939);
        }
        939 => {
            return Some(628);
        }
        940 => {
            return Some(941);
        }
        941 => {
            l.v464 = (0_i64.wrapping_add(1_i64));
            let _ = ((l.v456.wrapping_add(0_i64)), l.v464);
            let _ = ((l.v456.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, l.v456]);
            l.v140 = l.v464;
            return Some(if (l.v464 == 1_i64) { 942 } else { 946 });
        }
        942 => {
            l.v190 = ((l.v464.wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v190.wrapping_sub(2_i64)) < 2_i64) || (l.v190 == 0_i64)) { 943 } else { 945 });
        }
        943 => {
            return Some(951);
        }
        944 => {
            return Some(945);
        }
        945 => {
            l.v141 = l.v75;
            l.v142 = l.v464;
            let _ = ((l.v464.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(950);
        }
        946 => {
            return Some(if ((l.v464 != 0_i64) || ((l.v464.wrapping_add(2_i64)) == 0_i64)) { 947 } else { 949 });
        }
        947 => {
            return Some(951);
        }
        948 => {
            return Some(949);
        }
        949 => {
            l.v141 = l.v75;
            l.v142 = l.v464;
            let _ = free(&[(l.v464.wrapping_add(1_i64))]);
            return Some(950);
        }
        950 => {
            l.v140 = l.v142;
            l.v75 = l.v141;
            return Some(951);
        }
        951 => {
            let _ = free(&[l.v140]);
            let _ = (((l.v444.wrapping_add(2_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v444.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.v445.wrapping_add(7_i64)), 0_i64);
            l.v466 = (0_i64 as i128);
            l.v467 = (0_i64.wrapping_add(2_i64));
            l.v465 = 2_i64;
            let _ = sub_89f710(&[(l.v9.wrapping_add(19888_i64)), (l.v466 as i64)]);
            return Some(878);
        }
        952 => {
            return Some(953);
        }
        953 => {
            let _ = ((l.v456.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v456.wrapping_add(2_i64)), 0_i64);
            l.a3 = (((l.a1 as i64).wrapping_add(50240_i64)) as u64);
            let _ = ((l.v430.wrapping_add(0_i64)), ((l.a1 as i64).wrapping_add(50248_i64)));
            l.v6 = 0_i64;
            l.v5 = (("".as_ptr() as i64) as u64);
            l.v420 = (l.a1 as i64);
            l.v412 = ((l.a3 as i64) as u64);
            return Some(541);
        }
        954 => {
            return Some(955);
        }
        955 => {
            let _ = sub_89d5f0(&[(l.a1 as i64), l.a2, 0_i64]);
            let _ = sub_b712c0(&[l.v445]);
            l.v67 = (0_i64 as u64);
            l.v68 = (l.v445.wrapping_add(0_i64));
            return Some(if ((l.v445.wrapping_add(0_i64)) != 0_i64) { 956 } else { 957 });
        }
        956 => {
            l.v68 = (l.v445.wrapping_add(2_i64));
            return Some(957);
        }
        957 => {
            l.v420 = l.v9;
            l.v67 = ((((((l.v67 as i64) >> 8) << 8) | (((if ((l.v445.wrapping_add(0_i64)) != 0_i64) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            let _ = (0_i64, (l.v67 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v445);
            l.v434 = ((l.v67 as i64) as i128);
            l.v435 = (l.v445 as i128);
            l.v436 = l.v68;
            let _ = sub_89e2b0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 958 } else { 960 });
        }
        958 => {
            return Some(993);
        }
        959 => {
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part24(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5a5cf0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89e2b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b70d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            l.v69 = malloc(&[96_i64]);
            return Some(if (l.v69 == 0_i64) { 961 } else { 963 });
        }
        961 => {
            let _ = sub_16c973(&[8_i64, 96_i64]);
            return Some(617);
        }
        962 => {
            return Some(963);
        }
        963 => {
            l.v70 = l.v69;
            let _ = ((l.v69.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (l.v69, 0_i64);
            let _ = ((l.v444.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v444.wrapping_add(1_i64)), l.v69);
            let _ = ((l.v444.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            l.v453 = l.v436;
            l.v452 = ((l.v435 as i64) as i128);
            l.v451 = ((l.v434 as i64) as i128);
            let _ = (0_i64, 0_i64);
            l.v71 = 1_i64;
            l.kk = (0_i64 as u64);
            return Some(964);
        }
        964 => {
            return Some(if true { 965 } else { 972 });
        }
        965 => {
            let _ = sub_89e2b0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 967 } else { 969 });
        }
        966 => {
            l.kk = ((l.kk as i64).wrapping_add(24_i64) as u64);
            return Some(964);
        }
        967 => {
            return Some(972);
        }
        968 => {
            return Some(969);
        }
        969 => {
            return Some(if (l.v71 == (l.v444.wrapping_add(0_i64))) { 970 } else { 971 });
        }
        970 => {
            let _ = sub_18ae00(&[l.v444, l.v71, 1_i64, 8_i64, 24_i64]);
            l.v70 = (l.v444.wrapping_add(1_i64));
            return Some(971);
        }
        971 => {
            let _ = ((l.v70.wrapping_add(((l.kk as i64).wrapping_add(40_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v70.wrapping_add(((l.kk as i64).wrapping_add(24_i64)))), 0_i64);
            let _ = ((l.v444.wrapping_add(2_i64)), 0_i64);
            return Some(964);
        }
        972 => {
            let _ = ((l.v430.wrapping_add(0_i64)), (l.v444.wrapping_add(0_i64)));
            l.v87 = (l.v444.wrapping_add(1_i64));
            l.v413 = ((l.v444.wrapping_add(1_i64)).wrapping_add((24_i64.wrapping_mul(l.v71))));
            l.v88 = ((l.v444.wrapping_add(1_i64)).wrapping_add(32_i64));
            return Some(973);
        }
        973 => {
            return Some(if true { 974 } else { 983 });
        }
        974 => {
            l.v89 = (l.v88.wrapping_sub(4_i64));
            return Some(if (l.v89 == -1_i64) { 975 } else { 977 });
        }
        975 => {
            return Some(983);
        }
        976 => {
            return Some(977);
        }
        977 => {
            l.v90 = (l.v88.wrapping_sub(3_i64));
            let _ = sub_b70d20(&[l.v90, (l.v88.wrapping_sub(2_i64))]);
            return Some(if (l.v89 != 0_i64) { 978 } else { 979 });
        }
        978 => {
            let _ = free(&[l.v90]);
            return Some(979);
        }
        979 => {
            l.kk = ((l.kk as i64).wrapping_sub(24_i64) as u64);
            l.v88 = (l.v88 as i64).wrapping_add(3_i64);
            return Some(if ((l.kk as i64) == -24_i64) { 980 } else { 982 });
        }
        980 => {
            return Some(990);
        }
        981 => {
            return Some(982);
        }
        982 => {
            return Some(973);
        }
        983 => {
            return Some(if (l.v413 != (l.v88.wrapping_sub(1_i64))) { 984 } else { 989 });
        }
        984 => {
            l.v118 = (({ let _d = 24_i64; if _d == 0 { 0_i64 } else { (l.kk as i64).wrapping_div(_d) } }) as u64);
            return Some(985);
        }
        985 => {
            return Some(if ((l.v88.wrapping_sub(1_i64)) != 0_i64) { 986 } else { 987 });
        }
        986 => {
            return Some(987);
        }
        987 => {
            l.v88 = (l.v88 as i64).wrapping_add(3_i64);
            l.v118 = (l.v118 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v118 as i64) != 0_i64) { 985 } else { 988 });
        }
        988 => {
            return Some(989);
        }
        989 => {
            return Some(990);
        }
        990 => {
            return Some(if ((l.v430.wrapping_add(0_i64)) != 0_i64) { 991 } else { 992 });
        }
        991 => {
            let _ = free(&[l.v87]);
            return Some(992);
        }
        992 => {
            return Some(993);
        }
        993 => {
            return Some(if ((l.v445.wrapping_add(0_i64)) != 0_i64) { 994 } else { 995 });
        }
        994 => {
            l.v119 = (l.v445.wrapping_add(2_i64));
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), l.v445);
            let _ = (((l.v451 as i64).wrapping_add(1_i64)), 0_i64);
            l.v452 = (l.v445 as i128);
            l.v120 = 1_i64;
            return Some(996);
        }
        995 => {
            l.v120 = 0_i64;
            l.v119 = 0_i64;
            return Some(996);
        }
        996 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v120);
            let _ = ((l.v451 as i64), l.v120);
            l.v453 = l.v119;
            return Some(997);
        }
        997 => {
            return Some(if true { 998 } else { 1006 });
        }
        998 => {
            let _ = sub_5a5cf0(&[0_i64, 0_i64]);
            l.v121 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 999 } else { 1001 });
        }
        999 => {
            return Some(1006);
        }
        _ => None,
    }
}

// split-helper 26/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part25(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7fe540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_990c00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a376e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_afe320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b07630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(1001);
        }
        1001 => {
            l.v122 = (3_i64.wrapping_mul((0_i64.wrapping_add(2_i64))));
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_add(((24_i64.wrapping_mul((0_i64.wrapping_add(2_i64)))).wrapping_add(8_i64)))) != 0_i64) { 1002 } else { 1003 });
        }
        1002 => {
            let _ = free(&[((0_i64.wrapping_add(0_i64)).wrapping_add(((24_i64.wrapping_mul((0_i64.wrapping_add(2_i64)))).wrapping_add(16_i64))))]);
            return Some(1003);
        }
        1003 => {
            return Some(if ((l.v121.wrapping_add(((8_i64.wrapping_mul(l.v122)).wrapping_add(272_i64)))) != 0_i64) { 1004 } else { 1005 });
        }
        1004 => {
            let _ = free(&[(l.v121.wrapping_add(((8_i64.wrapping_mul(l.v122)).wrapping_add(280_i64))))]);
            return Some(1005);
        }
        1005 => {
            return Some(997);
        }
        1006 => {
            let _ = sub_afe320(&[(l.v420.wrapping_add(43712_i64))]);
            return None;
        }
        1007 => {
            return Some(1008);
        }
        1008 => {
            let _ = sub_afe320(&[((l.a1 as i64).wrapping_add(43712_i64))]);
            return None;
        }
        1009 => {
            return Some(1010);
        }
        1010 => {
            return Some(if (((l.a1 as i64).wrapping_add(49200_i64)) != 2_i64) { 1011 } else { 1012 });
        }
        1011 => {
            let _ = sub_b07630(&[((l.a1 as i64).wrapping_add(49304_i64))]);
            let _ = ((l.v9.wrapping_add(49888_i64)), -1_i64);
            return Some(1012);
        }
        1012 => {
            return None;
        }
        1013 => {
            return Some(1014);
        }
        1014 => {
            return Some(if (((l.a1 as i64).wrapping_add(49200_i64)) != 2_i64) { 1015 } else { 1016 });
        }
        1015 => {
            let _ = (((l.a1 as i64).wrapping_add(49740_i64)), 1_i64);
            let _ = (((l.a1 as i64).wrapping_add(49888_i64)), -1_i64);
            return Some(1016);
        }
        1016 => {
            return None;
        }
        1017 => {
            return Some(1018);
        }
        1018 => {
            return Some(if (((l.a1 as i64).wrapping_add(49200_i64)) != 2_i64) { 1019 } else { 1020 });
        }
        1019 => {
            let _ = (((l.a1 as i64).wrapping_add(49740_i64)), 0_i64);
            let _ = (((l.a1 as i64).wrapping_add(49888_i64)), -1_i64);
            return Some(1020);
        }
        1020 => {
            return None;
        }
        1021 => {
            return Some(1022);
        }
        1022 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.a3 as i64).wrapping_add(8_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), 8_i64);
            let _ = sub_7fe540(&[(l.a1 as i64), 0_i64, 7_i64, 0_i64]);
            return None;
        }
        1023 => {
            return Some(1024);
        }
        1024 => {
            l.v13 = ((l.a1 as i64) as u64);
            l.v14 = ((l.a3 as i64).wrapping_add(8_i64));
            l.v15 = ((l.a3 as i64).wrapping_add(16_i64));
            l.v16 = ((l.a3 as i64).wrapping_add(24_i64));
            l.v17 = 0_i64;
            let _ = ((l.v430.wrapping_add(0_i64)), l.v15);
            return Some(if (l.v14 != -1_i64) { 1025 } else { 1026 });
        }
        1025 => {
            l.v17 = l.v15;
            return Some(1026);
        }
        1026 => {
            return Some(if (l.v17 != 0_i64) { 1027 } else { 1030 });
        }
        1027 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v17);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v16);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v18 = (0_i64.wrapping_add(1_i64));
            l.v19 = (0_i64.wrapping_add(0_i64));
            let _ = sub_a376e0(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64)), 0_i64, 2_i64]);
            return Some(if (l.v19 != 0_i64) { 1028 } else { 1029 });
        }
        1028 => {
            let _ = free(&[l.v18]);
            return Some(1029);
        }
        1029 => {
            l.v20 = (0_i64.wrapping_add(0_i64));
            return Some(1031);
        }
        1030 => {
            l.v20 = -1_i64;
            return Some(1031);
        }
        1031 => {
            return Some(if (((l.v13 as i64).wrapping_add(33976_i64)) > 0_i64) { 1032 } else { 1033 });
        }
        1032 => {
            let _ = free(&[((l.v13 as i64).wrapping_add(33984_i64))]);
            return Some(1033);
        }
        1033 => {
            let _ = (((l.v13 as i64).wrapping_add(33976_i64)), l.v20);
            let _ = (((l.v13 as i64).wrapping_add(33984_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (((l.v13 as i64).wrapping_add(34000_i64)), 4607182418800017408_i64);
            let _ = (((l.v13 as i64).wrapping_add(36441_i64)), 1_i64);
            l.v114 = ((l.v13 as i64).wrapping_add(19784_i64));
            l.v252 = ((if (0_i64 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v252 as i64) != 0_i64) { 1034 } else { 1036 });
        }
        1034 => {
            return Some(93);
        }
        1035 => {
            return Some(1036);
        }
        1036 => {
            return Some(if (l.v17 != 0_i64) { 1037 } else { 1038 });
        }
        1037 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v17);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v16);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = sub_cd549c(&[0_i64, 0_i64, 0_i64]);
            l.v115 = (0_i64.wrapping_add(1_i64));
            let _ = sub_990c00(&[0_i64, (0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(2_i64))]);
            let _ = sub_3f795d(&[(0_i64.wrapping_add(0_i64)), l.v115]);
            return Some(1039);
        }
        1038 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            return Some(1039);
        }
        1039 => {
            l.v116 = ((l.v13 as i64).wrapping_add(19464_i64));
            return Some(if (l.v116 != -1_i64) { 1040 } else { 1041 });
        }
        _ => None,
    }
}

// split-helper 27/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part26(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18c310 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_763b00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_890f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89e570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d0350c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            let _ = sub_3f795d(&[l.v116, ((l.v13 as i64).wrapping_add(19472_i64))]);
            return Some(1041);
        }
        1041 => {
            let _ = (((l.v13 as i64).wrapping_add(19480_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (((l.v13 as i64).wrapping_add(19464_i64)), _mm_loadu_si128(&[0_i64]));
            let _ = (((l.v13 as i64).wrapping_add(19488_i64)), 1065353216_i64);
            let _ = (((l.v13 as i64).wrapping_add(19728_i64)), 1_i64);
            let _ = (((l.v13 as i64).wrapping_add(19216_i64)), 1_i64);
            l.v252 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v252 as i64) != 0_i64) { 1042 } else { 1043 });
        }
        1042 => {
            let _ = sub_d0350c(&[l.v114]);
            return Some(1043);
        }
        1043 => {
            return Some(if ((l.v14.wrapping_sub(1_i64)) <= -3_i64) { 1044 } else { 1045 });
        }
        1044 => {
            let _ = free(&[(l.v430.wrapping_add(0_i64))]);
            return Some(1045);
        }
        1045 => {
            return None;
        }
        1046 => {
            return Some(1047);
        }
        1047 => {
            let _ = ((l.a2.wrapping_add(1545_i64)), 1_i64);
            l.v10 = (l.a2.wrapping_add(1160_i64));
            return Some(if (l.v10 == (l.a2.wrapping_add(1144_i64))) { 1048 } else { 1049 });
        }
        1048 => {
            l.v208 = l.a2;
            let _ = sub_18c310(&[(l.a2.wrapping_add(1144_i64))]);
            l.a2 = l.v208;
            return Some(1049);
        }
        1049 => {
            l.v21 = (l.a2.wrapping_add(1152_i64));
            l.v22 = (l.v10.wrapping_shl((6_i64 as u32)));
            l.v23 = (-9223372036854775793_i64 as u64);
            return Some(1050);
        }
        1050 => {
            let _ = ((l.v21.wrapping_add(l.v22)), (l.v23 as i64));
            return Some(1051);
        }
        1051 => {
            let _ = ((l.a2.wrapping_add(1160_i64)), (l.v10.wrapping_add(1_i64)));
            return None;
        }
        1052 => {
            return Some(1053);
        }
        1053 => {
            let _ = ((0_i64.wrapping_add(0_i64)), ((l.a3 as i64).wrapping_add(8_i64)));
            l.v86 = ((0_i64.wrapping_add(0_i64)) as f64);
            let _ = (((l.a1 as i64).wrapping_add(54672_i64)), 1_i64);
            let _ = (((l.a1 as i64).wrapping_add(54680_i64)), (l.v86 as i64));
            return Some(if (0_i64 <= 1_i64) { 1054 } else { 1056 });
        }
        1054 => {
            return None;
        }
        1055 => {
            return Some(1056);
        }
        1056 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 18_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 18_i64);
            let _ = ((l.v451 as i64), 0_i64);
            l.v61 = 0_i64;
            l.v62 = 0_i64;
            return Some(1064);
        }
        1057 => {
            return Some(1058);
        }
        1058 => {
            let _ = ((l.a1 as i64).wrapping_add(25504_i64));
            return None;
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            return Some(if (0_i64 <= 1_i64) { 1061 } else { 1063 });
        }
        1061 => {
            return None;
        }
        1062 => {
            return Some(1063);
        }
        1063 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 18_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 18_i64);
            let _ = ((l.v451 as i64), 0_i64);
            l.v61 = 0_i64;
            l.v62 = (0_i64.wrapping_add(1_i64));
            return Some(1064);
        }
        1064 => {
            let _ = sub_600450(&[l.v61, l.v62, 2_i64, 0_i64]);
            return None;
        }
        1065 => {
            return Some(1066);
        }
        1066 => {
            let _ = sub_89e570(&[(l.a1 as i64), l.a2, 0_i64, 0_i64, 9_i64]);
            return None;
        }
        1067 => {
            return Some(1068);
        }
        1068 => {
            l.v24 = (l.a1 as i64);
            l.v25 = ((l.a3 as i64).wrapping_add(8_i64));
            l.v26 = ((l.a3 as i64).wrapping_add(16_i64));
            l.v27 = ((l.a3 as i64).wrapping_add(24_i64));
            l.v28 = (((l.a3 as i64).wrapping_add(32_i64)) as i128);
            let _ = ((0_i64.wrapping_add(2_i64)), ((l.a3 as i64).wrapping_add(48_i64)));
            let _ = (0_i64, (l.v28 as i64));
            l.v29 = l.a2;
            l.v30 = (((l.a3 as i64).wrapping_add(32_i64)) as u64);
            return Some(match l.v27 {
                16_i64 => 1070, /* unrecovered variant at 0x898e40 */
                17_i64 => 1075, /* unrecovered variant at 0x898e40 */
                18_i64 => 1083, /* unrecovered variant at 0x898e40 */
                21_i64 => 1090, /* unrecovered variant at 0x898e40 */
                23_i64 => 1105, /* unrecovered variant at 0x898e40 */
                26_i64 => 1123, /* unrecovered variant at 0x898e40 */
                _ => 1148, /* unrecovered default arm at 0x898e40 */
            });
        }
        1069 => {
            return Some(1070);
        }
        1070 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[l.v26]), 0_i64])]) != 65535_i64) { 1071 } else { 1073 });
        }
        1071 => {
            return Some(1126);
        }
        1072 => {
            return Some(1073);
        }
        1073 => {
            let _ = sub_763b00(&[(l.a1 as i64), l.a2, (l.v30 as i64)]);
            return Some(1112);
        }
        1074 => {
            return Some(1075);
        }
        1075 => {
            l.v163 = ((l.v30 as i64) as u64);
            return Some(if (bcmp(&[l.v26, 0_i64, 17_i64]) != 0_i64) { 1076 } else { 1078 });
        }
        1076 => {
            return Some(1126);
        }
        1077 => {
            return Some(1078);
        }
        1078 => {
            let _ = sub_890f50(&[l.v24, (l.v163 as i64)]);
            return Some(if (l.v25 == 0_i64) { 1079 } else { 1081 });
        }
        1079 => {
            return None;
        }
        _ => None,
    }
}

// split-helper 28/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part27(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_604110 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7644a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_890ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89e570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8a0ad0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_8a32c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d68ab8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            return Some(1081);
        }
        1081 => {
            return Some(1121);
        }
        1082 => {
            return Some(1083);
        }
        1083 => {
            return Some(if (bcmp(&[l.v26, 0_i64, 18_i64]) != 0_i64) { 1084 } else { 1086 });
        }
        1084 => {
            return Some(1126);
        }
        1085 => {
            return Some(1086);
        }
        1086 => {
            return Some(if (sub_7644a0(&[]) != 0_i64) { 1087 } else { 1088 });
        }
        1087 => {
            let _ = sub_604110(&[l.v29]);
            return Some(1088);
        }
        1088 => {
            return Some(1112);
        }
        1089 => {
            return Some(1090);
        }
        1090 => {
            return Some(if (bcmp(&[l.v26, 0_i64, 21_i64]) == 0_i64) { 1091 } else { 1093 });
        }
        1091 => {
            return Some(1112);
        }
        1092 => {
            return Some(1093);
        }
        1093 => {
            return Some(if (bcmp(&[l.v26, 0_i64, 21_i64]) != 0_i64) { 1094 } else { 1096 });
        }
        1094 => {
            return Some(1126);
        }
        1095 => {
            return Some(1096);
        }
        1096 => {
            l.v164 = sub_177ccd0(&[0_i64, 11_i64]);
            return Some(if (l.v164 != 0_i64) { 1097 } else { 1098 });
        }
        1097 => {
            l.v165 = (l.v164 as u8);
            return Some(1099);
        }
        1098 => {
            l.v165 = (0_i64 as u8);
            return Some(1099);
        }
        1099 => {
            l.v228 = sub_177ccd0(&[0_i64, 6_i64]);
            l.v229 = 9_i64;
            l.v230 = 0_i64;
            return Some(if ((l.v228 != 0_i64) && (l.v228 == 3_i64)) { 1100 } else { 1103 });
        }
        1100 => {
            let _ = sub_d68ab8(&[l.v479, (l.v228.wrapping_add(16_i64)), (l.v228.wrapping_add(24_i64)), 0_i64, 9_i64]);
            l.v230 = 0_i64;
            l.v229 = 9_i64;
            return Some(if ((l.v479.wrapping_add(0_i64)) != -1_i64) { 1101 } else { 1102 });
        }
        1101 => {
            l.v230 = sub_8a32c0(&[l.v479, l.v232, l.v231, 0_i64, 9_i64]);
            l.v229 = l.v233;
            return Some(1102);
        }
        1102 => {
            return Some(1103);
        }
        1103 => {
            let _ = sub_89e570(&[l.v24, l.v29, (l.v165 as i64), l.v230, l.v229]);
            return Some(1112);
        }
        1104 => {
            return Some(1105);
        }
        1105 => {
            let _ = ((l.v430.wrapping_add(0_i64)), (l.a4 as i64));
            l.v166 = ((l.v30 as i64) as u64);
            return Some(if (bcmp(&[l.v26, 0_i64, 23_i64]) != 0_i64) { 1106 } else { 1116 });
        }
        1106 => {
            return Some(if (bcmp(&[l.v26, 0_i64, 23_i64]) != 0_i64) { 1107 } else { 1109 });
        }
        1107 => {
            return Some(1126);
        }
        1108 => {
            return Some(1109);
        }
        1109 => {
            l.v213 = ((l.v24.wrapping_add(56624_i64)) as i8);
            let _ = ((l.v24.wrapping_add(56624_i64)), -1_i64);
            return Some(if ((l.v213 as i64) != -1_i64) { 1110 } else { 1111 });
        }
        1110 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v213 as i64));
            let _ = memcpy(&[(0_i64.wrapping_add(1_i64)), (l.v24.wrapping_add(56625_i64)), 407_i64]);
            let _ = sub_8a0ad0(&[l.v24, l.v29, 0_i64, l.v430]);
            return Some(1111);
        }
        1111 => {
            return Some(1112);
        }
        1112 => {
            let _ = sub_5946b0(&[0_i64]);
            return Some(if (l.v25 == 0_i64) { 1113 } else { 1115 });
        }
        1113 => {
            return None;
        }
        1114 => {
            return Some(1115);
        }
        1115 => {
            return Some(1120);
        }
        1116 => {
            let _ = sub_890ea0(&[l.v24, (l.v166 as i64)]);
            return Some(if (l.v25 == 0_i64) { 1117 } else { 1119 });
        }
        1117 => {
            return None;
        }
        1118 => {
            return Some(1119);
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/29 | addr=0x898e40 | source=crates/kr-app/src/play/flow.rs:1393 | blocks=1120..1152
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_898e40_part28(l: &mut Locals898E40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_600450 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_89e570 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1121);
        }
        1121 => {
            let _ = free(&[l.v26]);
            return None;
        }
        1122 => {
            return Some(1123);
        }
        1123 => {
            return Some(if (bcmp(&[l.v26, 0_i64, 26_i64]) != 0_i64) { 1124 } else { 1145 });
        }
        1124 => {
            return Some(if (bcmp(&[l.v26, 0_i64, 26_i64]) != 0_i64) { 1125 } else { 1129 });
        }
        1125 => {
            return Some(1126);
        }
        1126 => {
            let _ = ((0_i64.wrapping_add(0_i64)), l.v26);
            let _ = ((0_i64.wrapping_add(1_i64)), l.v27);
            return Some(if (0_i64 > 2_i64) { 1127 } else { 1128 });
        }
        1127 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 18_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(3_i64)), 18_i64);
            let _ = ((l.v451 as i64), 0_i64);
            let _ = sub_600450(&[0_i64, 0_i64, 3_i64, 0_i64]);
            return Some(1128);
        }
        1128 => {
            return Some(1144);
        }
        1129 => {
            return Some(if ((l.v24.wrapping_add(49200_i64)) != 2_i64) { 1130 } else { 1143 });
        }
        1130 => {
            let _ = ((l.v24.wrapping_add(49736_i64)), 0_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 5_i64) { 1131 } else { 1142 });
        }
        1131 => {
            l.v157 = sub_177ccd0(&[0_i64, 6_i64]);
            return Some(if ((l.v157 == 0_i64) || ({ let _ = ({ l.v158 = (0_i64 as i32); (l.v158 as i64) }); (l.v157 == 0_i64) })) { 1132 } else { 1133 });
        }
        1132 => {
            let _ = ((l.v24.wrapping_add(49736_i64)), 4_i64);
            l.v158 = (4_i64 as i32);
            return Some(1133);
        }
        1133 => {
            l.v159 = sub_177ccd0(&[0_i64, 5_i64]);
            return Some(if ((l.v159 == 0_i64) || (l.v159 == 0_i64)) { 1134 } else { 1135 });
        }
        1134 => {
            l.v158 = (((l.v158 as i64) | 8_i64) as i32);
            let _ = ((l.v24.wrapping_add(49736_i64)), (l.v158 as i64));
            return Some(1135);
        }
        1135 => {
            l.v160 = sub_177ccd0(&[0_i64, 4_i64]);
            return Some(if ((l.v160 == 0_i64) || (l.v160 == 0_i64)) { 1136 } else { 1137 });
        }
        1136 => {
            l.v158 = (((l.v158 as i64) | 16_i64) as i32);
            let _ = ((l.v24.wrapping_add(49736_i64)), (l.v158 as i64));
            return Some(1137);
        }
        1137 => {
            l.v161 = sub_177ccd0(&[("aimJoyStickbackToMenutapToJumpcont_overflow when adding durationsplayerListvoiceChatshoulder_to\" \"p_leftshoulder_top_rightshoulder_bottom_leftshoulder_bottom_rightstick_button_leftstick_button_\" \"rightd_pad_downd_pad_leftd_pad_right".as_ptr() as i64), 11_i64]);
            return Some(if ((l.v161 == 0_i64) || (l.v161 == 0_i64)) { 1138 } else { 1139 });
        }
        1138 => {
            l.v158 = (((l.v158 as i64) | 256_i64) as i32);
            let _ = ((l.v24.wrapping_add(49736_i64)), (l.v158 as i64));
            return Some(1139);
        }
        1139 => {
            l.v162 = sub_177ccd0(&[0_i64, 4_i64]);
            return Some(if ((l.v162 == 0_i64) || (l.v162 == 0_i64)) { 1140 } else { 1141 });
        }
        1140 => {
            let _ = ((l.v24.wrapping_add(49736_i64)), ((l.v158 as i64) | 512_i64));
            return Some(1141);
        }
        1141 => {
            return Some(1142);
        }
        1142 => {
            return Some(1143);
        }
        1143 => {
            return Some(1144);
        }
        1144 => {
            return Some(1146);
        }
        1145 => {
            let _ = sub_89e570(&[l.v24, l.v29, 1_i64, 0_i64, 9_i64]);
            return Some(1146);
        }
        1146 => {
            return Some(1112);
        }
        1147 => {
            return Some(1148);
        }
        1148 => {
            return Some(1126);
        }
        1149 => {
            return Some(1150);
        }
        1150 => {
            return Some(1151);
        }
        1151 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x898e40 | size=18340B | source=crates/kr-app/src/play/flow.rs:1393
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_898e40(mut a1: u64, mut a2: i64, mut a3: u64, mut a4: f64) {
    let mut l = Locals898E40 {
        a1,
        a2,
        a3,
        a4,
        i: 0_u64,
        ii: 0_i64,
        j: 0_i64,
        jj: 0_i64,
        k: 0_i64,
        kk: 0_u64,
        m: 0_i64,
        n: 0_i64,
        size: 0_u64,
        src: 0_i64,
        srca: 0_i64,
        srcb: 0_i64,
        srcc: 0_i64,
        srcd: 0_i64,
        srce: 0_i64,
        srcf: 0_i64,
        srcg: 0_i64,
        srch: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i8,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i8,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_u64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0_u64,
        v132: 0_i64,
        v133: 0_i32,
        v134: 0_i8,
        v135: 0_i64,
        v136: 0_u64,
        v137: 0_u64,
        v138: 0_i64,
        v139: 0_i8,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v146: 0_i128,
        v147: 0_i64,
        v148: 0_i32,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i32,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i32,
        v159: 0_i64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_u64,
        v164: 0_i64,
        v165: 0_u8,
        v166: 0_u64,
        v167: 0_u64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_u64,
        v174: 0_u64,
        v175: 0_i64,
        v176: 0_i32,
        v177: 0_i8,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i8,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_i64,
        v19: 0_i64,
        v190: 0_i64,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_u64,
        v197: 0_u64,
        v198: 0_i64,
        v199: 0_i32,
        v20: 0_i64,
        v200: 0_i8,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: 0_i64,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i8,
        v214: 0_i64,
        v215: 0.0_f64,
        v216: 0_i64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_u64,
        v221: 0_u64,
        v222: 0_i64,
        v223: 0_i32,
        v224: 0_i8,
        v225: 0_i64,
        v226: 0_i64,
        v227: 0_i64,
        v228: 0_i64,
        v229: 0_i64,
        v23: 0_u64,
        v230: 0_i64,
        v231: 0_i64,
        v232: 0_i64,
        v233: 0_i64,
        v234: 0_i128,
        v235: 0_i64,
        v236: 0_i64,
        v238: 0_i64,
        v239: 0_i64,
        v24: 0_i64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_u64,
        v243: 0_u64,
        v244: 0_i64,
        v245: 0_i32,
        v246: 0_u8,
        v247: 0_i64,
        v248: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0.0_f64,
        v252: false,
        v253: 0_i128,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_u64,
        v263: 0_u64,
        v264: 0_i64,
        v265: 0_i32,
        v266: 0_u8,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0.0_f64,
        v27: 0_i64,
        v270: 0_i128,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i8,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_u64,
        v28: 0_i128,
        v280: 0_u64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i8,
        v284: 0_i64,
        v285: 0_u64,
        v286: 0_i64,
        v287: 0_i64,
        v288: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i8,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i8,
        v296: 0_i64,
        v297: 0_i64,
        v298: 0_i64,
        v299: 0_i64,
        v30: 0_u64,
        v300: 0_i64,
        v301: 0_i128,
        v302: 0_u64,
        v303: 0_i64,
        v304: 0_i128,
        v305: 0_u64,
        v306: 0_i64,
        v307: 0_i128,
        v308: 0_u64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i128,
        v311: 0_u64,
        v312: 0_i64,
        v313: 0_i128,
        v314: 0_u64,
        v315: 0_i64,
        v316: 0_i64,
        v317: 0_i64,
        v318: 0_i64,
        v319: 0_i64,
        v32: 0_u64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_i64,
        v331: 0_i64,
        v332: 0_i64,
        v333: 0_i64,
        v334: 0_i64,
        v335: 0_i64,
        v336: 0_i64,
        v337: 0_i64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v349: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v357: 0_i64,
        v358: 0_i64,
        v359: 0_i64,
        v360: 0_i64,
        v361: 0_i64,
        v362: 0_i64,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_i64,
        v371: 0_i64,
        v372: 0_i64,
        v373: 0_i64,
        v374: 0_i64,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0_i64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_i64,
        v386: 0_i64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_i8,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_u64,
        v397: 0_u64,
        v398: 0_i8,
        v399: 0_i64,
        v4: 0_i64,
        v40: false,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_i64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_u64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v419: 0_i64,
        v42: 0_i64,
        v420: 0_i64,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v434: 0_i128,
        v435: 0_i128,
        v436: 0_i64,
        v437: 0_u64,
        v438: 0_i8,
        v439: 0_i64,
        v44: 0_i128,
        v440: 0_i64,
        v441: 0_i64,
        v443: 0_i64,
        v444: 0_i64,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i64,
        v451: 0_i128,
        v452: 0_i128,
        v453: 0_i64,
        v454: 0_i64,
        v456: 0_i64,
        v457: 0_i64,
        v458: 0_i64,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i128,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i128,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_u64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i128,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0_u64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0.0_f64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i128,
        v95: 0_u64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_898e40_part0(&mut l, _pc),
            1 => sub_898e40_part1(&mut l, _pc),
            2 => sub_898e40_part2(&mut l, _pc),
            3 => sub_898e40_part3(&mut l, _pc),
            4 => sub_898e40_part4(&mut l, _pc),
            5 => sub_898e40_part5(&mut l, _pc),
            6 => sub_898e40_part6(&mut l, _pc),
            7 => sub_898e40_part7(&mut l, _pc),
            8 => sub_898e40_part8(&mut l, _pc),
            9 => sub_898e40_part9(&mut l, _pc),
            10 => sub_898e40_part10(&mut l, _pc),
            11 => sub_898e40_part11(&mut l, _pc),
            12 => sub_898e40_part12(&mut l, _pc),
            13 => sub_898e40_part13(&mut l, _pc),
            14 => sub_898e40_part14(&mut l, _pc),
            15 => sub_898e40_part15(&mut l, _pc),
            16 => sub_898e40_part16(&mut l, _pc),
            17 => sub_898e40_part17(&mut l, _pc),
            18 => sub_898e40_part18(&mut l, _pc),
            19 => sub_898e40_part19(&mut l, _pc),
            20 => sub_898e40_part20(&mut l, _pc),
            21 => sub_898e40_part21(&mut l, _pc),
            22 => sub_898e40_part22(&mut l, _pc),
            23 => sub_898e40_part23(&mut l, _pc),
            24 => sub_898e40_part24(&mut l, _pc),
            25 => sub_898e40_part25(&mut l, _pc),
            26 => sub_898e40_part26(&mut l, _pc),
            27 => sub_898e40_part27(&mut l, _pc),
            28 => sub_898e40_part28(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
